# Cutscenes

Grade: **C** (partly covered). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

`docs/design/CUTSCENES.md`: a data-driven engine (TOML sources compiled into one bundle, a strict parse, the game's rules run by `cargo xtask cutscene check`); a player that blends from the camera as it was and back into play's camera exactly (a twin run without it draws the same camera and the same random numbers), hands taken and said so (bars, the HUD gone, Hold E to skip), no harm while it plays, break-off in danger, pause, skip; a contract every cutscene keeps on each of its stages (`tests/cutscenes.rs`: played, skipped early and late, paused, broken off, at 30, 60 and 120 frames a second; known answers for each check); five cutscenes (the way in, the shaft, three deaths) and their goldens

## Open

Nobody has watched one: whether the bars read as hands taken, the way in as one shot, the shaft as frightening, and a death as a fall are playtest questions (`PLAYTEST.md`). No actor track (a figure posed over time): the shaft's eyeshine is made by events. A cue's sound draws from the native stream, so a skip shifts the stream after it (deaths keep their sounds in `on_death`). A held world's clock still moves the level's graces. A line shown during one times out unseen. How often a short form has played is not saved. No subtitles anywhere in the game (XAG 104), cutscenes included
