# The agent tooling for MiniMax Code

The skills, reviewers and edit hooks of `.agents/`, in MiniMax Code's
formats. `.agents/` is not touched and stays the source: `skills/` here is
generated from it, and the reviewers are copied from here to the machine.

| Here | What | Kept in step by |
|---|---|---|
| `skills/<name>/SKILL.md` | the 20 skills. MiniMax Code reads this folder in preference to `.agents/skills/` (same names, the higher-priority root) | `python3 .minimax/sync-skills.py` copies each skill and rewrites the few steps that call a reviewer into MiniMax Code's `task`; `--check` exits 1 when a copy is stale |
| `agents/<name>/agent.md` | the seven reviewers, read-only | `sh .minimax/install-agents.sh` copies them to `~/.minimax/agents/<name>/agent.md` (`MINIMAX_DATA_DIR` overrides the data directory). MiniMax Code has no project agents, so this is once a machine |
| `hooks.json`, `hooks/` | the two edit hooks | the user enables them in Settings → Hooks → Project; they run `cargo xtask hook pre-edit` and `post-edit` through `hooks/minimax-hook.sh` |

A session's skills and agents are fixed when it starts: after syncing or
installing, start a new session.

## What is not ported

- **The stop check.** `cargo xtask hook stop` runs `cargo xtask check
  --fast` when the session's own edits are uncommitted, where a harness's
  Stop hook allows minutes. MiniMax Code stops
  a hook after 10 seconds and the check takes minutes, so a session runs it
  itself before saying it is done.
- **The re-injection after compaction** (`SessionStart`, matcher `compact`):
  MiniMax Code's SessionStart has no such matcher.
- **The rules** (`.agents/rules/*.md`): MiniMax Code does not load them by
  path. Read the rule your change touches; the skills name them.
- **The git permissions** (`git add`, `git commit`, `git push` without a
  prompt, where a harness's settings allow them): MiniMax Code's own
  permission settings.

## The edit hooks

Both hooks are on the `edit` and `write` tools, and both are off until the
user enables them in Settings → Hooks → Project.

| Hook | Event | What it does |
|---|---|---|
| `backrooms-edit-guard` | PreToolUse | runs `target/debug/xtask hook pre-edit`: refuses an edit outside this repository, a hand edit of recorded reference data, and (while the trust tool's task marker stands) an edit of a protected path. A refusal is the exit status 2 with the reason on stderr, which is how MiniMax Code reads one |
| `backrooms-edit-format` | PostToolUse | runs `target/debug/xtask hook post-edit`: rustfmt on the edited `.rs` file; a file rustfmt cannot parse is reported to the agent (the exit status 2, which after an edit means "allowed, and tell the agent") |

`hooks/minimax-hook.sh` finds `python3` and runs `hooks/minimax-hook.py`,
which hands the hook's JSON to xtask: it copies the `write` tool's
`tool_input.path` to `file_path` (xtask reads the latter) and turns xtask's
hook-protocol answer (the JSON `hookSpecificOutput` a `permissionDecision` is
read from) into MiniMax Code's exit status and stderr.

The hooks never build xtask (a build does not fit in 10 seconds): they run
`target/debug/xtask`, which any `cargo xtask …` command builds. Without it
the guard refuses the edit and says so.

## Checking it by hand

```sh
# the guard: refused (exit 2), the reason on stderr, nothing on stdout
printf '{"hook_event_name":"PreToolUse","session_id":"probe","cwd":"%s","tool_name":"write","tool_input":{"path":"/tmp/outside.txt","content":"x"}}' "$PWD" \
  | sh .minimax/hooks/minimax-hook.sh pre-edit; echo "exit $?"

# an edit inside the repository: allowed (exit 0)
printf '{"hook_event_name":"PreToolUse","session_id":"probe","cwd":"%s","tool_name":"edit","tool_input":{"file_path":"crates/game/src/lib.rs"}}' "$PWD" \
  | sh .minimax/hooks/minimax-hook.sh pre-edit; echo "exit $?"

python3 .minimax/sync-skills.py --check   # the skills in step with .agents/skills
sh .minimax/install-agents.sh             # the reviewers registered
```

The skills and the reviewers can only be seen by a session that starts
after they are in place: `skill` and `task` read a catalogue fixed at the
session's start.
