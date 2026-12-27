---
name: add-prop
description: Add or change a prop placer in The Backrooms. Covers theme and purpose, realistic materials, the Blender part, the look settle, the material lint, golden frames and the ledger.
---

# Add or change a prop

> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.

1. **Where it belongs.** Pick its theme (the theme crates' `RUN`, written
   into `PLACER_THEME` in `crates/game/src/world/placer_tables.rs`) from the purposes that would have left
   it behind (`docs/design/STYLE.md`, Purposes). Quote the pillar rule it serves;
   the Lobby and `empty` zones stay sparse.
2. **Real reference.** Look up what the object is made of and its real
   albedo (physicallybased.info, or the values in `docs/design/STYLE.md`). Author
   colours as the real material, not as a toy: the look settle
   (`visuals/prop_look.rs`) mutes chroma above 0.3 and keeps albedo in
   0.02–0.8, but start realistic.
3. **Build it.** Follow `docs/engineering/DEVELOPMENT.md`, *Adding a placer*: a
   `place_things(g, dist)` in its own module of its theme's crate
   (`crates/placers/placers_<theme>/src/things.rs`), registered in its
   `register()`, added to `THEMED_ORDER` and `PLACER_THEME`. Finer parts come
   from the prop meshes (`pg("Name__part", …)`, `assets/props.rs`); adding
   a new part means rebuilding `prop_meshes.bin` from its script: a Marmor
   family in its theme's folder (`assets/src/marmor/props/<theme>/`: one it
   belongs with, or a new one named for what it holds; the contract
   `assets/src/marmor/props/README.md`, the worked example the pilot), its
   notes in `docs/research/props-remodelling/<family>.md`.
   Noise, canvas fills, tile picks and parts put on a group are in
   `placers_kit` (`noise`, `paint`, `place`, `geometry`): use them; a copy
   pasted from another placer is what that crate was made to end.
4. **Determinism.** A new placer adds random draws: every later placer
   shifts. Re-record the reference levels and fixtures (`regen-fixtures`)
   and say so in the commit.
5. **Gates.**
   - `cargo test -p placers_<theme>` (smoke: 12 seeds × 24 runs).
   - `cargo test --release -p placers --test fingerprints`: a new placer's
     prints recorded with `REGEN=place_things` (it refuses if another
     placer's changed).
   - `cargo test --release -p backrooms --test materials -- --nocapture`
     (albedo, saturation, clear maps); never add an `EXEMPT` entry without
     a reason a person would accept.
   - `cargo xtask shots`; look at changed frames and their error maps
     before accepting.
   - The visual playtest where the prop stands (`visual-playtest`: an area
     round a few of them, `--area`): is it plain among photographs, does a
     body walk into it at an edge, does it fight a wall it stands against.
   - `cargo xtask range` (prop density and themes per zone move by design;
     say so when accepting).
6. **Evidence.** A zone view that shows the prop where it belongs
   (`--fresh --dump-level … --views`), and a blind review (`visual-review`)
   when it changes the look of a place.
7. **A prop you look into** (a moment that takes the camera, as a broken
   lift's shaft): `add-cutscene`, its anchor read from the prop after
   settling.
8. **Ledger.** The theme's `props/<theme>` entry in `docs/plan/content/`
   (its placer count in the name); open issues in `docs/plan/quality/assets.md`.
