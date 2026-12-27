# acp-ask

`AskUserQuestion` for an ACP agent: the tool the model sees, answered through
the client's own form UI in Zed — no system dialog.

The mapping is the one Zed's own `claude-code-acp` adapter performs for Claude
Code's `AskUserQuestion`: the
questions become an ACP **form elicitation** (`elicitation/create`, stable
since 2026-07-24), which Zed renders inline in the Agent Panel, and the
client's answer is folded back into the tool call's result.

## Wiring it into an agent

One question round, on the agent's ACP connection:

1. **The model calls the tool.** Advertise [`tool::tool_definition`] alongside
   your other tools; parse the call's arguments with [`tool::Input`] and check
   [`tool::Input::validate`]. Report the call as a `session/update` `tool_call`
   in `pending` (title = the question's `header`, kind `other`, `rawInput` =
   the arguments).
2. **Ask the client.**
   - If `initialize` advertised `clientCapabilities.elicitation.form`
     ([`elicitation::form_supported`]), send [`elicitation::ELICITATION_CREATE`]
     with [`elicitation::elicitation_params`]. Zed shows the inline card:
     dropdowns / checkboxes from `oneOf`/`anyOf`, descriptions, a per-question
     "Other" box, Submit and Decline.
   - Else, if there is exactly one single-select question, fall back to
     [`permission::permission_params`] (`session/request_permission`): the
     options render as inline buttons. No descriptions, no `Other`, no
     multi-select.
   - Otherwise end the turn and ask in plain text.
3. **Fold the answer.** [`elicitation::apply`] turns the client's response
   into an [`elicitation::Outcome`]:
   - `Answered` — complete the tool call with
     [`Outcome::to_raw_output`](elicitation::Outcome::to_raw_output) as the
     `rawOutput` of the `tool_call_update` (`{"answers": {question: label}}`,
     plus `annotations` for notes and skipped questions).
   - `Cancelled` — the user dismissed the form; abort the tool call (as
     Claude Code, whose tool this mirrors, does).

`cargo test` covers the full round trip.
