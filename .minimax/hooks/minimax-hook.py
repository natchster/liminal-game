#!/usr/bin/env python3
"""MiniMax Code's edit hooks: `target/debug/xtask hook pre-edit|post-edit`.

`.minimax/hooks.json` runs this for PreToolUse and PostToolUse on the `edit`
and `write` tools. The work is the same `cargo xtask hook` every harness's
wiring runs (`.agents/hooks/xtask-hook.sh`, `xtask/src/hook.rs`); this only
speaks MiniMax Code's hook protocol around it:

- the `write` tool names its file `tool_input.path` and xtask reads
  `tool_input.file_path`, so the one is copied to the other;
- xtask refuses an edit by printing the hook protocol's JSON answer on
  stdout (`hookSpecificOutput.permissionDecision: deny`).
  MiniMax Code takes a refusal from the exit status 2 with the reason on
  stderr, so the reason is moved there and stdout stays empty;
- after an edit, xtask's exit status 2 ("rustfmt could not format ...") is
  MiniMax Code's "allow, and tell the agent": the edit stands and the
  message reaches the agent.

The binary is never built here: MiniMax Code stops a hook after 10 seconds.
A missing `target/debug/xtask` refuses the edit and says how to build it.
"""
import json
import subprocess
import sys
from pathlib import Path


def deny_reason(answer):
    """Why xtask refused the edit, from its hook-protocol answer; None if it did not."""
    try:
        parsed = json.loads(answer)
    except ValueError:
        return None
    specific = parsed.get("hookSpecificOutput") if isinstance(parsed, dict) else None
    if isinstance(specific, dict) and specific.get("permissionDecision") == "deny":
        return str(specific.get("permissionDecisionReason") or "The edit hook refused this edit.")
    return None


def main(argv):
    if len(argv) != 3 or argv[2] not in ("pre-edit", "post-edit"):
        print("usage: minimax-hook.py ROOT pre-edit|post-edit", file=sys.stderr)
        return 1
    root, event = Path(argv[1]), argv[2]
    binary = root / "target" / "debug" / "xtask"
    if not binary.is_file():
        print(
            f"The edit hook has no {binary}: run `cargo build --package xtask` "
            f"(or any `cargo xtask` command) in {root}, then try again.",
            file=sys.stderr,
        )
        return 2
    payload = sys.stdin.read()
    try:
        hook = json.loads(payload)
    except ValueError:
        hook = None
    if isinstance(hook, dict):
        tool_input = hook.get("tool_input")
        if isinstance(tool_input, dict) and "file_path" not in tool_input and isinstance(tool_input.get("path"), str):
            tool_input["file_path"] = tool_input["path"]
        payload = json.dumps(hook)
    try:
        done = subprocess.run([str(binary), "hook", event], input=payload, capture_output=True, text=True, cwd=root)
    except OSError as error:
        print(f"The edit hook could not run {binary}: {error}", file=sys.stderr)
        return 2
    if event in ("pre-edit", "pre-bash"):
        reason = deny_reason(done.stdout)
        if reason is not None:
            print(reason, file=sys.stderr)
            return 2
        if done.returncode != 0:
            # the guard itself failed: say so, and let the edit through
            sys.stderr.write(done.stderr)
            return done.returncode
        return 0
    # after the edit nothing is refused: a failure is told to the agent
    if done.returncode != 0 and done.stderr.strip():
        sys.stderr.write(done.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
