# Code health

Grade: **B** (held by gates, not yet confirmed by people). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

fmt and clippy `-D warnings`; structural tests (layering, determinism (now over `story/` too), sizes, docs, ledger)

## Open

`ui/draw.rs` is 1,692 lines (cap 2,400); the placer registry is repeated in nine older test files and `main.rs` (newer tests share `tests/common`); `ambient.rs`'s `weather_sounds_come_from_their_places` failed once in a full suite run (unseeded, counts only each step's last log entry; 30 of 30 alone)
