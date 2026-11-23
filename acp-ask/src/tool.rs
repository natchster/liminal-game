//! The tool as the model sees it: Claude Code's `AskUserQuestion` definition.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const TOOL_NAME: &str = "AskUserQuestion";

/// The tool's `description` and `inputSchema`, the shape Claude Code itself
/// advertises: 1-4 questions of 2-4 options, an "Other" free-text answer the
/// client adds (never an option of the model's), `multiSelect` required per
/// question.
pub fn tool_definition() -> Value {
    json!({
        "name": TOOL_NAME,
        "description": "Ask the user a question to gather additional information or clarify \
            context. Use this tool to: gather user preferences or requirements, clarify \
            ambiguous instructions, get decisions on implementation choices as you work, or \
            offer choices to the user about what direction to take. Each option must be a \
            distinct, mutually exclusive choice unless multiSelect is enabled. Do not include \
            an \"Other\" option: the interface adds one automatically, with free-text input. \
            Use multiSelect: true to allow multiple answers to a single question.",
        "inputSchema": {
            "type": "object",
            "required": ["questions"],
            "additionalProperties": false,
            "properties": {
                "questions": {
                    "type": "array",
                    "minItems": 1,
                    "maxItems": 4,
                    "description": "Questions to ask the user (1-4).",
                    "items": {
                        "type": "object",
                        "required": ["question", "header", "options", "multiSelect"],
                        "additionalProperties": false,
                        "properties": {
                            "question": {
                                "type": "string",
                                "description": "The complete question to ask the user. Should \
                                    be clear, specific, and end with a question mark. If \
                                    multiSelect is true, phrase it accordingly, e.g. \"Which \
                                    features do you want to enable?\""
                            },
                            "header": {
                                "type": "string",
                                "description": "Very short label displayed as a chip/tag (max \
                                    12 chars). Examples: \"Auth method\", \"Library\", \
                                    \"Approach\"."
                            },
                            "multiSelect": {
                                "type": "boolean",
                                "description": "Set true to allow the user to select multiple \
                                    options instead of just one. Use when the choices are not \
                                    mutually exclusive."
                            },
                            "options": {
                                "type": "array",
                                "minItems": 2,
                                "maxItems": 4,
                                "description": "The available choices for this question. Each \
                                    option should be a distinct, mutually exclusive choice \
                                    (unless multiSelect is enabled). There should be no 'Other' \
                                    option, that will be provided automatically.",
                                "items": {
                                    "type": "object",
                                    "required": ["label", "description"],
                                    "additionalProperties": false,
                                    "properties": {
                                        "label": {
                                            "type": "string",
                                            "description": "The display text for this option. \
                                                Should be concise (1-5 words) and clearly \
                                                describe the choice."
                                        },
                                        "description": {
                                            "type": "string",
                                            "description": "Explanation of what this option \
                                                means or what will happen if chosen. Useful for \
                                                providing context about trade-offs or \
                                                implications."
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

/// The tool call's arguments.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Input {
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Question {
    pub question: String,
    pub header: String,
    pub multi_select: bool,
    pub options: Vec<Choice>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub label: String,
    pub description: String,
}

impl Input {
    /// The bounds the schema states, checked again at this boundary: the model
    /// may call with more than the schema allows, and the elicitation form
    /// cannot show it.
    pub fn validate(&self) -> Result<(), String> {
        let count = self.questions.len();
        if !(1..=4).contains(&count) {
            return Err(format!("questions: expected 1-4, got {count}"));
        }
        for (i, question) in self.questions.iter().enumerate() {
            if question.question.trim().is_empty() {
                return Err(format!("questions[{i}].question is empty"));
            }
            if question.header.trim().is_empty() {
                return Err(format!("questions[{i}].header is empty"));
            }
            let count = question.options.len();
            if !(2..=4).contains(&count) {
                return Err(format!("questions[{i}].options: expected 2-4, got {count}"));
            }
            for (j, choice) in question.options.iter().enumerate() {
                if choice.label.trim().is_empty() {
                    return Err(format!("questions[{i}].options[{j}].label is empty"));
                }
            }
        }
        Ok(())
    }
}
