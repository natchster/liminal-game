---
name: add-anomaly
description: Add or change an anomaly level in The Backrooms (the Stairwell, Showroom, Borrowed House, Loop or a new one): canon and attribution, the run rules, its own notes, tests, goldens and the ledger.
---

# Add or change an anomaly

> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.
>
> Start a reviewer with `task` (`agent_name`: `lore-keeper`, `art-critic`,
> `placement-critic`, `visual-inspector`, `code-reviewer`, `level-analyst`,
> `audio-analyst`; `.minimax/install-agents.sh` registers the names), told
> only what the step names; when `task` does not know a name, give a
> `verifier` child `.minimax/agents/<name>/agent.md` as its brief.

1. **Canon.** Write it into `docs/design/LORE.md` (*Anomalies*, its own section,
   *Attribution and licensing* when it is inspired by an SCP article: CC
   BY-SA 3.0, author and link). Ask `lore-keeper` to check it. It reaches
   the player only through the allowed channels: one arrival line giving the
   kind of place, its own torn notes, the place itself.
2. **The run rules** (`crates/game/src/level/scp.rs`): at most one anomaly
   per level, none on levels 1–4 (the Building's floors and the Lobby), each once per run, never on two levels in a
   row, planned from the run seed. Add its key to `SCP_KEYS` and its entry.
3. **Build it**: a mode (`crates/game/src/modes/`) or an anomaly in
   `crates/game/src/anomalies/`, deterministic like any level build.
4. **Tests.** A fixture or behaviour test in `crates/game/tests/` (see
   `stairwell.rs`, `store.rs`, `loop_rooms.rs`, `anomalies.rs`); the level
   sweep must stay green on its levels (add a fixed case to `ALWAYS` in
   `tests/level_sweep.rs` if it is special).
5. **Goldens.** If one of the `LEVELS` in `xtask/src/shots.rs` does not show
   it, add a `(seed, level)` that does (find one with `--dump-level`: the
   JSON names the `scp`). Look, then accept with a reason.
6. **A moment that takes the camera** (a look into something, a death of
   its own) is a cutscene: `add-cutscene`. The Stairwell and the Loop have
   their own camera and refuse one.
7. **Gates.** `cargo xtask check` (full), `cargo xtask range`, and the
   visual playtest of its level (`visual-playtest`; one that writes the
   camera itself, the Stairwell and the Loop, is toured by its stands
   only).
8. **Ledger.** An `anomaly/<key>` entry in `docs/plan/content/` (the
   structure test requires one per `SCP_KEYS` entry); open issues in
   its ledger entry's notes (`docs/plan/content/anomaly/<key>.json`).
