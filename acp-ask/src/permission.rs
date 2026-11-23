//! The fallback for clients that predate elicitation: a permission request's
//! options render as inline buttons in Zed. Single question, single select —
//! no descriptions, no "Other", no multi-select; the mapping returns `None`
//! for anything richer, and the caller asks in plain text instead.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::tool::Input;

pub const SESSION_REQUEST_PERMISSION: &str = "session/request_permission";

/// The `session/request_permission` params for the questions, or `None` when
/// they cannot be shown as one button row. The question's options become
/// `allow_once` buttons; the question text becomes the tool call's title.
pub fn permission_params(input: &Input, session_id: &str, tool_call_id: &str) -> Option<Value> {
    let question = input.questions.first()?;
    if input.questions.len() != 1 || question.multi_select {
        return None;
    }
    let options = question
        .options
        .iter()
        .map(|choice| {
            json!({
                "optionId": choice.label,
                "name": choice.label,
                "kind": "allow_once",
            })
        })
        .collect::<Vec<_>>();
    Some(json!({
        "sessionId": session_id,
        "toolCall": {
            "toolCallId": tool_call_id,
            "title": question.question,
            "kind": "other",
        },
        "options": options,
    }))
}

/// The client's answer to a `session/request_permission`.
#[derive(Debug, Clone, Deserialize)]
pub struct PermissionResponse {
    pub outcome: PermissionOutcome,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "outcome", rename_all = "lowercase")]
pub enum PermissionOutcome {
    #[serde(rename_all = "camelCase")]
    Selected {
        option_id: String,
    },
    Cancelled,
}

/// The label the user picked, to fold into `answers` under the question text.
/// `None` when the turn was cancelled — the caller aborts the tool call.
pub fn answer(input: &Input, response: &PermissionResponse) -> Option<String> {
    let question = input.questions.first()?;
    match &response.outcome {
        PermissionOutcome::Cancelled => None,
        PermissionOutcome::Selected { option_id } => {
            question.options.iter().find(|choice| choice.label == *option_id).map(|choice| choice.label.clone())
        }
    }
}
