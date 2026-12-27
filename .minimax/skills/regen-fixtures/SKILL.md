---
name: regen-fixtures
description: The only sanctioned way to re-record The Backrooms' reference data (fixtures, reference levels, goldens, look anchors, loudness and range baselines) after an intended change, with the diff reviewed and the reason recorded. Only the user starts it; never choose it yourself.
---

# Re-record reference data

> **MiniMax Code.** Generated from `.claude/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.claude/rules/*.md`
> do not load by path: read the rule your change touches.
>
> MiniMax Code cannot mark a skill as the user's alone, so this is the rule:
> run it only when the user asks for it by name. When a recording fails
> after a change of your own, do not run this: say which recording failed
> and why it follows from the change, and ask.

Recorded data is how the game notices it changed. Re-recording it without
looking turns every regression into the new truth. Do this only for a
change that was **meant** to change what the data records.

1. **Name the change and its reason** in one sentence. If you cannot, stop.
2. **See what fails first.** Run `cargo xtask check` (full) and list exactly
   which recordings fail. Each must follow from the change; anything else is
   a regression to fix, not to re-record.
3. **Re-record only those**:
   - creatures: `REGEN=1 cargo test --release -p game --test entities`;
   - level generation: `cargo test --release -p game --test archgen --test world_queries --test world_build -- --ignored rerecord`;
   - reference levels: `cargo test --release -p backrooms --test reference_levels -- --ignored rerecord`;
   - what each placer makes (its fingerprints): `REGEN=place_a,place_b cargo test --release -p placers --test fingerprints`
     records only those (it names the placers that changed, and refuses others); `REGEN=1` records any; the
     file names the machine it was recorded on, and off that machine the comparison is advisory, as the goldens';
   - core props: `cargo test --release -p game --test core_props_head -- --ignored rerecord`,
     and their second half: `cargo test --release -p game --test core_props_tail -- --ignored rerecord`;
   - the Stairwell's doors (its recording is the old game's otherwise):
     `cargo test --release -p game --test stairwell -- --ignored rerecord_doors`;
   - frames: look at `target/xtask/shots/<name>.png` and `<name>-diff.png`
     first, then `cargo xtask shots --accept NAME,… --reason "…"`;
   - look anchors (rarely): `cargo xtask shots --accept-look NAME,… --reason "…"`;
   - loudness, after a person has listened: `cargo test --release -p backrooms --test loudness -- --ignored rerecord`;
   - range, after reading the report: `cargo xtask range --accept --reason "…"`.
4. **Review the data diff**: `git diff --stat` and a look at the changed
   values. They must match the change in size and place.
5. **Run `cargo xtask check` again**; it must pass.
6. **Commit** the code and the data together, the reason in the message
   (the goldens and range baselines also log it in their `ACCEPTED/`
   folders, a file an acceptance).
