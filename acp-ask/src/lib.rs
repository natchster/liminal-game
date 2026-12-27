//! `AskUserQuestion` for an ACP agent: the tool as Claude Code defines it for
//! the model, answered through the form UI Zed gives it — no system dialog.
//!
//! One question round is three steps on the agent's connection (see the
//! crate's README for the messages):
//!
//! 1. The model calls the tool. Parse with [`Input`], check
//!    [`Input::validate`], report the call as a `session/update` `tool_call`
//!    in `pending`.
//! 2. Ask the client: [`elicitation::elicitation_params`] when
//!    [`elicitation::form_supported`] says the client advertised form-mode
//!    elicitation; otherwise [`permission::permission_params`] when the
//!    questions fit one button row; otherwise plain text.
//! 3. Fold the client's response with [`elicitation::apply`] and complete the
//!    tool call, [`elicitation::Outcome::to_raw_output`] as its `rawOutput` —
//!    or abort it on [`elicitation::Outcome::Cancelled`].

pub mod elicitation;
pub mod permission;
pub mod tool;

pub use elicitation::{Action, ELICITATION_CREATE, Outcome, Response as ElicitationResponse, apply, elicitation_params, form_supported};
pub use permission::{PermissionOutcome, PermissionResponse, SESSION_REQUEST_PERMISSION, answer as permission_answer, permission_params};
pub use tool::{Choice, Input, Question, TOOL_NAME, tool_definition};
