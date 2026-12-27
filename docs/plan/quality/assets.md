# Assets

Grade: **B** (held by gates, not yet confirmed by people). The grades' meanings and the history of
their moves are in [`../QUALITY.md`](../QUALITY.md); a grade moves only with an
entry there saying why. The drift sweep writes nothing here: the evidence and
what is open are the session's and people's, this file the subsystem's own
(`docs/plan/CONCURRENCY.md`, C2).

## Evidence

prop sources in Marmor (`assets/src/marmor/`, the pilot moved; `docs/plan/PROPS.md`, *The Marmor migration*) and Blender (`assets/src/blender/`) under `assets/src/`; `cargo xtask assets props` rebuilds 2,423 of 2,546 prop parts exactly (repeatable since noise3 and seeding); the Building's nine photographed textures rebuilt from their CC0 photographs by `cargo xtask assets textures` (each source checked by its SHA-1); `crates/game/assets/manifest/` (sources, licence, generator, fingerprint) checked for meshes and textures; mesh lint over every part and the parts table

## Open

123 frozen prop parts keep shapes from an unrepeatable build; the two extinguisher lever parts are 68% slivers (`DEGENERATE_EXCEPTIONS`); the old creatures (`creature_meshes.bin`: the shadows' body, the Stairwell's face) are kept as stored, no build here makes them (their scripts need rig dumps nothing here writes); their replacements' bodies (`bodies.bin`) rebuild here byte for byte (`cargo xtask assets creatures`), so far only the test body
