use serde_json::json;

use acp_ask::elicitation::{apply, elicitation_params, form_supported};
use acp_ask::permission::{PermissionResponse, answer as permission_answer, permission_params};
use acp_ask::tool::{Input, tool_definition};
use acp_ask::{Action, ElicitationResponse, Outcome, TOOL_NAME};

fn one_question() -> Input {
    serde_json::from_value(json!({
        "questions": [{
            "question": "Which library should we use for date formatting?",
            "header": "Library",
            "multiSelect": false,
            "options": [
                { "label": "chrono", "description": "The de facto standard." },
                { "label": "time", "description": "Lighter, no timezone database." }
            ]
        }]
    }))
    .unwrap()
}

fn multi_select() -> Input {
    serde_json::from_value(json!({
        "questions": [{
            "question": "Which features do you want to enable?",
            "header": "Features",
            "multiSelect": true,
            "options": [
                { "label": "replays", "description": "Record and replay runs." },
                { "label": "shots", "description": "Golden frames." },
                { "label": "bench", "description": "Performance budgets." }
            ]
        }]
    }))
    .unwrap()
}

#[test]
fn tool_definition_matches_claudes() {
    let definition = tool_definition();
    assert_eq!(definition["name"], TOOL_NAME);
    let questions = &definition["inputSchema"]["properties"]["questions"];
    assert_eq!(questions["minItems"], 1);
    assert_eq!(questions["maxItems"], 4);
    assert_eq!(questions["items"]["properties"]["options"]["minItems"], 2);
    assert_eq!(questions["items"]["properties"]["options"]["maxItems"], 4);
    assert_eq!(questions["items"]["required"], json!(["question", "header", "options", "multiSelect"]));
    assert_eq!(questions["items"]["properties"]["options"]["items"]["required"], json!(["label", "description"]));
}

#[test]
fn input_parses_and_validates() {
    one_question().validate().unwrap();
    multi_select().validate().unwrap();

    let too_many_questions = json!({
        "questions": (0..5).map(|i| json!({
            "question": format!("Question {i}?"),
            "header": format!("Q{i}"),
            "multiSelect": false,
            "options": [
                { "label": "a", "description": "" },
                { "label": "b", "description": "" }
            ]
        })).collect::<Vec<_>>()
    });
    let input: Input = serde_json::from_value(too_many_questions).unwrap();
    assert_eq!(input.validate(), Err("questions: expected 1-4, got 5".to_owned()));

    let one_option = json!({
        "questions": [{
            "question": "Only one choice?",
            "header": "Choice",
            "multiSelect": false,
            "options": [{ "label": "a", "description": "" }]
        }]
    });
    let input: Input = serde_json::from_value(one_option).unwrap();
    assert_eq!(input.validate(), Err("questions[0].options: expected 2-4, got 1".to_owned()));
}

#[test]
fn single_question_becomes_one_titled_enum() {
    let params = elicitation_params(&one_question(), "session", Some("tool"));
    assert_eq!(params["mode"], "form");
    assert_eq!(params["sessionId"], "session");
    assert_eq!(params["toolCallId"], "tool");
    assert_eq!(params["message"], "Which library should we use for date formatting?");

    let properties = &params["requestedSchema"]["properties"];
    let field = &properties["question_0"];
    assert_eq!(field["type"], "string");
    assert_eq!(field["title"], "Library");
    // the prompt is carried by `message`, not repeated in the field
    assert!(field.get("description").is_none());
    let one_of = field["oneOf"].as_array().unwrap();
    assert_eq!(one_of.len(), 2);
    assert_eq!(one_of[0]["const"], "chrono");
    assert_eq!(one_of[0]["title"], "chrono");
    assert_eq!(one_of[0]["description"], "The de facto standard.");

    let custom = &properties["question_0_custom"];
    assert_eq!(custom["type"], "string");
    assert_eq!(custom["title"], "Other");
    assert_eq!(custom["description"], "Type your own answer, or add a note to the option you chose above (optional).");
    // nothing is required: the user may skip
    assert!(params["requestedSchema"].get("required").is_none());
}

#[test]
fn several_questions_carry_their_text_per_field() {
    let input: Input = serde_json::from_value(json!({
        "questions": [
            {
                "question": "First question?",
                "header": "First",
                "multiSelect": false,
                "options": [
                    { "label": "a", "description": "The a." },
                    { "label": "b", "description": "The b." }
                ]
            },
            {
                "question": "Second question?",
                "header": "Second",
                "multiSelect": false,
                "options": [
                    { "label": "c", "description": "The c." },
                    { "label": "d", "description": "The d." }
                ]
            }
        ]
    }))
    .unwrap();
    let params = elicitation_params(&input, "session", None);
    assert_eq!(params["message"], "Please answer the following questions.");
    let properties = &params["requestedSchema"]["properties"];
    assert_eq!(properties["question_0"]["description"], "First question?");
    assert_eq!(properties["question_1"]["description"], "Second question?");
    assert!(params.get("toolCallId").is_none());
}

#[test]
fn multi_select_becomes_an_array_field() {
    let params = elicitation_params(&multi_select(), "session", None);
    let field = &params["requestedSchema"]["properties"]["question_0"];
    assert_eq!(field["type"], "array");
    let any_of = field["items"]["anyOf"].as_array().unwrap();
    assert_eq!(any_of.len(), 3);
    assert_eq!(any_of[2]["const"], "bench");
    let custom = &params["requestedSchema"]["properties"]["question_0_custom"];
    assert_eq!(custom["description"], "Type your own answer to add to your selection above (optional).");
}

#[test]
fn accept_folds_picks_into_answers() {
    let response: ElicitationResponse =
        serde_json::from_value(json!({ "action": "accept", "content": { "question_0": "chrono" } })).unwrap();
    let outcome = apply(&one_question(), &response, false);
    let Outcome::Answered(answered) = &outcome else {
        panic!("expected an answer");
    };
    assert_eq!(
        answered.answers,
        [("Which library should we use for date formatting?".to_owned(), "chrono".to_owned())].into_iter().collect()
    );
    assert!(answered.annotations.is_empty());
    assert_eq!(outcome.to_raw_output(), r#"{"answers":{"Which library should we use for date formatting?":"chrono"}}"#);
}

#[test]
fn typed_text_is_the_answer_or_rides_as_notes() {
    // nothing picked: the typed text is the answer
    let response: ElicitationResponse = serde_json::from_value(json!({
        "action": "accept",
        "content": { "question_0_custom": "  hifitime  " }
    }))
    .unwrap();
    let outcome = apply(&one_question(), &response, false);
    let Outcome::Answered(answered) = outcome else {
        panic!("expected an answer");
    };
    assert_eq!(answered.answers["Which library should we use for date formatting?"], "hifitime");

    // a pick as well: the pick stays the answer, the text becomes notes
    let response: ElicitationResponse = serde_json::from_value(json!({
        "action": "accept",
        "content": { "question_0": "time", "question_0_custom": "if it stays light" }
    }))
    .unwrap();
    let Outcome::Answered(answered) = apply(&one_question(), &response, false) else {
        panic!("expected an answer");
    };
    assert_eq!(answered.answers["Which library should we use for date formatting?"], "time");
    assert_eq!(answered.annotations["Which library should we use for date formatting?"], json!({ "notes": "if it stays light" }));
}

#[test]
fn multi_select_joins_and_quotes_typed_answers() {
    let response: ElicitationResponse = serde_json::from_value(json!({
        "action": "accept",
        "content": {
            "question_0": ["replays", "bench"],
            "question_0_custom": "Redis, not Memcached"
        }
    }))
    .unwrap();
    let Outcome::Answered(answered) = apply(&multi_select(), &response, false) else {
        panic!("expected an answer");
    };
    // the typed answer contains the separator, so it is JSON-quoted: one item
    assert_eq!(answered.answers["Which features do you want to enable?"], r#"replays, bench, "Redis, not Memcached""#);
}

#[test]
fn non_scalar_picks_are_dropped() {
    let response: ElicitationResponse = serde_json::from_value(json!({
        "action": "accept",
        "content": {
            "question_0": [{ "bad": 1 }, "chrono", 7, true],
            "question_0_custom": ""
        }
    }))
    .unwrap();
    let Outcome::Answered(answered) = apply(&one_question(), &response, false) else {
        panic!("expected an answer");
    };
    assert_eq!(answered.answers["Which library should we use for date formatting?"], "chrono, 7, true");
}

#[test]
fn decline_means_skipped_and_cancel_aborts() {
    let decline: ElicitationResponse = serde_json::from_value(json!({ "action": "decline" })).unwrap();
    let Outcome::Answered(answered) = apply(&one_question(), &decline, false) else {
        panic!("expected an answer");
    };
    assert!(answered.answers.is_empty());

    let Outcome::Answered(answered) = apply(&one_question(), &decline, true) else {
        panic!("expected an answer");
    };
    assert_eq!(answered.annotations["Which library should we use for date formatting?"], json!({ "unanswered": "dismissed" }));

    let cancel: ElicitationResponse = serde_json::from_value(json!({ "action": "cancel" })).unwrap();
    assert_eq!(apply(&one_question(), &cancel, false), Outcome::Cancelled);
    assert_eq!(Outcome::Cancelled.to_raw_output(), "The user dismissed the question without answering.");
}

#[test]
fn skipped_questions_are_reported_when_asked_to() {
    let response: ElicitationResponse = serde_json::from_value(json!({
        "action": "accept",
        "content": { "question_0": "chrono", "question_0_custom": "" }
    }))
    .unwrap();
    let Outcome::Answered(answered) = apply(&one_question(), &response, true) else {
        panic!("expected an answer");
    };
    // the one question was answered: no annotation
    assert!(answered.annotations.is_empty());

    let blank: ElicitationResponse = serde_json::from_value(json!({ "action": "accept", "content": {} })).unwrap();
    let Outcome::Answered(answered) = apply(&one_question(), &blank, true) else {
        panic!("expected an answer");
    };
    assert_eq!(answered.annotations["Which library should we use for date formatting?"], json!({ "unanswered": "skipped" }));
}

#[test]
fn form_support_requires_an_explicit_non_null_form() {
    assert!(form_supported(&json!({ "elicitation": { "form": {} } })));
    assert!(form_supported(&json!({ "elicitation": { "form": {}, "url": null } })));
    assert!(!form_supported(&json!({ "elicitation": { "form": null } })));
    assert!(!form_supported(&json!({ "elicitation": { "url": {} } })));
    assert!(!form_supported(&json!({ "elicitation": {} })));
    assert!(!form_supported(&json!({})));
}

#[test]
fn permission_fallback_only_fits_one_single_select() {
    let params = permission_params(&one_question(), "session", "tool").unwrap();
    assert_eq!(params["sessionId"], "session");
    assert_eq!(params["toolCall"]["toolCallId"], "tool");
    assert_eq!(params["toolCall"]["title"], "Which library should we use for date formatting?");
    assert_eq!(params["toolCall"]["kind"], "other");
    let options = params["options"].as_array().unwrap();
    assert_eq!(options.len(), 2);
    assert_eq!(options[0]["optionId"], "chrono");
    assert_eq!(options[0]["name"], "chrono");
    assert_eq!(options[0]["kind"], "allow_once");

    assert!(permission_params(&multi_select(), "session", "tool").is_none());

    let two_questions: Input = serde_json::from_value(json!({
        "questions": [
            {
                "question": "First?",
                "header": "First",
                "multiSelect": false,
                "options": [
                    { "label": "a", "description": "" },
                    { "label": "b", "description": "" }
                ]
            },
            {
                "question": "Second?",
                "header": "Second",
                "multiSelect": false,
                "options": [
                    { "label": "c", "description": "" },
                    { "label": "d", "description": "" }
                ]
            }
        ]
    }))
    .unwrap();
    assert!(permission_params(&two_questions, "session", "tool").is_none());
}

#[test]
fn permission_answer_maps_the_picked_option() {
    let selected: PermissionResponse = serde_json::from_value(json!({
        "outcome": { "outcome": "selected", "optionId": "chrono" }
    }))
    .unwrap();
    assert_eq!(permission_answer(&one_question(), &selected), Some("chrono".to_owned()));

    let unknown: PermissionResponse = serde_json::from_value(json!({
        "outcome": { "outcome": "selected", "optionId": "nope" }
    }))
    .unwrap();
    assert_eq!(permission_answer(&one_question(), &unknown), None);

    let cancelled: PermissionResponse = serde_json::from_value(json!({ "outcome": { "outcome": "cancelled" } })).unwrap();
    assert_eq!(permission_answer(&one_question(), &cancelled), None);
}

#[test]
fn action_parses_lowercase() {
    let response: ElicitationResponse = serde_json::from_value(json!({ "action": "accept" })).unwrap();
    assert_eq!(response.action, Action::Accept);
    assert!(response.content.is_none());
}
