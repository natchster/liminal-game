//! The client side: the questions become an ACP form elicitation, and the
//! client's answer is folded back into the tool's result — the same mapping
//! Zed's `claude-code-acp` adapter performs for Claude Code, so Zed renders
//! the same inline question card.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::tool::{Input, Question};

pub const ELICITATION_CREATE: &str = "elicitation/create";

/// Whether the client advertised form-mode elicitation. An absent or null
/// `clientCapabilities.elicitation` (or its `form`) means unsupported, and a
/// request for an unadvertised mode is rejected with JSON-RPC `-32602`.
pub fn form_supported(client_capabilities: &Value) -> bool {
    client_capabilities.get("elicitation").and_then(|elicitation| elicitation.get("form")).is_some_and(|form| !form.is_null())
}

/// The `elicitation/create` params for the questions.
///
/// Each question is one field keyed `question_<n>` — single-select a titled
/// `oneOf` enum, multi-select an array with a titled `anyOf` item enum, the
/// enum `const` always the option's label, since that is what the tool
/// records as the answer. Each is followed by its own optional free-text
/// "Other" field (`question_<n>_custom`), mirroring the CLI's per-question
/// "Other" box. Nothing is required, so the user can also just skip.
pub fn elicitation_params(input: &Input, session_id: &str, tool_call_id: Option<&str>) -> Value {
    let single = input.questions.len() == 1;
    let mut properties = Map::new();
    for (index, question) in input.questions.iter().enumerate() {
        let options = enum_options(question);
        let mut field = Map::new();
        field.insert("type".into(), json!(if question.multi_select { "array" } else { "string" }));
        if !question.header.is_empty() {
            field.insert("title".into(), json!(question.header));
        }
        // For a single question the prompt is carried by `message`, so it is
        // not repeated in the field; with several, each field needs its own.
        if !single {
            field.insert("description".into(), json!(question.question));
        }
        if question.multi_select {
            field.insert("items".into(), json!({ "anyOf": options }));
        } else {
            field.insert("oneOf".into(), Value::Array(options));
        }
        properties.insert(format!("question_{index}"), Value::Object(field));

        properties.insert(
            format!("question_{index}_custom"),
            json!({
                "type": "string",
                "title": "Other",
                "description": if question.multi_select {
                    "Type your own answer to add to your selection above (optional)."
                } else {
                    "Type your own answer, or add a note to the option you chose above (optional)."
                },
            }),
        );
    }

    let mut params = Map::new();
    params.insert("mode".into(), json!("form"));
    params.insert("sessionId".into(), json!(session_id));
    if let Some(tool_call_id) = tool_call_id {
        params.insert("toolCallId".into(), json!(tool_call_id));
    }
    params.insert(
        "message".into(),
        json!(if single { input.questions[0].question.clone() } else { "Please answer the following questions.".to_owned() }),
    );
    params.insert("requestedSchema".into(), json!({ "type": "object", "properties": properties }));
    Value::Object(params)
}

fn enum_options(question: &Question) -> Vec<Value> {
    question
        .options
        .iter()
        .map(|choice| {
            let mut option = Map::new();
            option.insert("const".into(), json!(choice.label));
            option.insert("title".into(), json!(choice.label));
            if !choice.description.is_empty() {
                option.insert("description".into(), json!(choice.description));
            }
            Value::Object(option)
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Accept,
    Decline,
    Cancel,
}

/// The client's answer to an `elicitation/create`: the action it took, and —
/// on `accept` — the submitted form, keyed by the schema's property names.
#[derive(Debug, Clone, Deserialize)]
pub struct Response {
    pub action: Action,
    #[serde(default)]
    pub content: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Answered {
    /// Each question text -> the picked label(s), comma-joined for a
    /// multi-select, or the user's typed text when nothing was picked.
    pub answers: BTreeMap<String, String>,
    /// Per-question annotations: `notes` is free text beside a pick;
    /// `unanswered` marks a question left blank (see `apply`).
    pub annotations: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Answered(Answered),
    /// The user dismissed the form without choosing: abort the tool call
    /// here, as Claude Code does for the same tool.
    Cancelled,
}

impl Outcome {
    /// What completes the tool call: the answers as JSON, or — for a
    /// dismissed form — the message that tells the model so.
    pub fn to_raw_output(&self) -> String {
        match self {
            Outcome::Answered(answered) => {
                let mut object = json!({ "answers": answered.answers });
                if !answered.annotations.is_empty() {
                    object["annotations"] = json!(answered.annotations);
                }
                serde_json::to_string(&object).expect("answers serialize")
            }
            Outcome::Cancelled => "The user dismissed the question without answering.".to_owned(),
        }
    }
}

/// Fold the client's response into the tool's answer.
///
/// `decline` yields empty answers — the model is told the user skipped, the
/// turn does not abort. A multi-select's typed "Other" joins its picks; a
/// single-select's typed text is the answer when nothing was picked and
/// otherwise rides along as `notes`, so a client that presents the box as a
/// notes field cannot make the selection disappear. With `report_unanswered`
/// set, each question left without an answer also gets an `unanswered`
/// annotation: `"dismissed"` when the user declined the form, `"skipped"` for
/// a question left blank in an accepted one.
pub fn apply(input: &Input, response: &Response, report_unanswered: bool) -> Outcome {
    let mut answered = Answered::default();
    match response.action {
        Action::Decline => {
            if report_unanswered {
                for question in &input.questions {
                    answered.annotations.insert(question.question.clone(), json!({ "unanswered": "dismissed" }));
                }
            }
            return Outcome::Answered(answered);
        }
        Action::Cancel => return Outcome::Cancelled,
        Action::Accept => {}
    }

    let content = response.content.as_ref();
    for (index, question) in input.questions.iter().enumerate() {
        let custom = content
            .and_then(|content| content.get(&format!("question_{index}_custom")))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        let picks = scalar_strings(content.and_then(|content| content.get(&format!("question_{index}"))));

        if question.multi_select {
            let mut items = picks;
            if let Some(custom) = custom {
                items.push(custom);
            }
            if !items.is_empty() {
                answered.answers.insert(question.question.clone(), join_multi_select(&items));
            }
        } else {
            let picked = picks.join(", ");
            if picked.is_empty() {
                if let Some(custom) = custom {
                    answered.answers.insert(question.question.clone(), custom);
                }
            } else {
                answered.answers.insert(question.question.clone(), picked);
                if let Some(custom) = custom {
                    answered.annotations.insert(question.question.clone(), json!({ "notes": custom }));
                }
            }
        }
    }

    if report_unanswered {
        for question in &input.questions {
            if !answered.answers.contains_key(&question.question) {
                answered.annotations.insert(question.question.clone(), json!({ "unanswered": "skipped" }));
            }
        }
    }
    Outcome::Answered(answered)
}

/// A pick is a string, number, or boolean; other values, such as an object a
/// client may send, are dropped instead of read as garbage. An array holds a
/// multi-select's picks; a bare value is a single pick.
fn scalar_strings(value: Option<&Value>) -> Vec<String> {
    let Some(value) = value else {
        return Vec::new();
    };
    let values = match value {
        Value::Array(items) => items.iter().collect(),
        value => vec![value],
    };
    values
        .into_iter()
        .filter_map(|value| match value {
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => None,
        })
        .filter(|text| !text.is_empty())
        .collect()
}

/// Multi-select answers are comma-joined the way the CLI's own UI does it: an
/// item that itself contains the separator (or a double quote) is
/// JSON-quoted, so a typed answer like `Redis, not Memcached` stays one item
/// instead of reading as two more picks.
fn join_multi_select(items: &[String]) -> String {
    items
        .iter()
        .map(|item| {
            if item.contains(", ") || item.contains('"') { serde_json::to_string(item).expect("a string serializes") } else { item.clone() }
        })
        .collect::<Vec<_>>()
        .join(", ")
}
