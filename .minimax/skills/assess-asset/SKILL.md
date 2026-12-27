---
name: assess-asset
description: Assess a modelled asset as the thing it is meant to be, from all sides, before any scene-level review - read the shipped binary (the ground truth, not the modeller's scene), audit every part's placement mechanically (a part baked without its transform lands at the origin), render a nine-view sheet of exactly what the game loads, and only then read it with vision. Made after the cars: their wheels sat at the origin inside the body for weeks while single-frame triage called the night frames only 'suspect'.
---

# Assess an asset from all sides

> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.

A scene hides what it does not light. A dark night frame can hold a
fatal fault — wheels buried at a car's middle, a part at the origin,
glass sunk into a recess — and read only as `suspect`, because the one
thing a frame triage can judge is the picture, and the picture is dark.
So an asset that is more than one part, or whose parts may be
misplaced, is assessed as itself before any scene-level review: the
shipped file, every part, every side.

1. **When.** After building or importing a modelled asset, before its
   first blind review or golden; whenever a scene of it looks wrong in
   a way single frames cannot name; and once after any change to its
   build pipeline (a bake, an export, a format bump) — the cars' wheels
   were lost by exactly such a change and no scene frame ever said so.
2. **The shipped file is the truth.** Read the binary the game loads
   (the `.bin`, the embedded mesh — not the modeller's Blender scene,
   which still holds the parts correctly placed). A tiny parser in the
   session's python is an hour and stays: `assets/src/jahamun/
   assess_cars.py` is the pattern — read the format's magic, its
   version, its parts, each part's vertices and triangles.
3. **The bounds audit, before any eye.** For every part print its
   bounds in the game's frame. Then read them as a model of the thing:
   - a part that should sit at a corner (a wheel) has its bounds at the
     corner, not at the origin — `x/y/z` all about zero is a part whose
     object transform was never baked into its vertices, the commonest
     import-and-bake fault;
   - nothing that touches the ground goes below it (a body at
     `y -0.12` is sunk into the road);
   - widths and lengths land at the real thing's (a sedan 1.8 m across,
     not 1.64 or 2.28 — the subsurf can shrink or bloat a cage, so the
     drawn size, not the cage's, is what the audit reports);
   - the parts count what the model meant (four wheels, a glasshouse, a
     body — the audit says how many of each).
   A fault here is fixed before a single render: the eye cannot unsee a
   part it was never shown, and no renderer is needed to find it.
4. **The nine-view sheet, from the shipped file.** Render the parsed
   parts (the local Blender or the session's own raster: the pattern in
   `assess_cars.py`) at three elevations — from below, level, from
   above — and three angles — front quarter, side, rear quarter — a 3x3
   sheet, the parts in flat colours that say what landed where (the
   body grey, the glass dark, the tyres black, the rims silver). Compose
   the cells in the session's python (Blender's has no PIL) and label
   the rows honestly — an inverted row is a small fault that misleads
   the read.
5. **The read.** One vision call a sheet, the prompt asking for the
   thing the model is meant to be (a real sedan, from every angle):
   where the wheels are, whether the glass is flush, whether the ends
   are sculpted or blank, proportions, artifacts. Take the answer as
   the issues list, in the reviewer's own words, grouped by view —
   front, side, rear — and keep the sheets; they are the evidence.
6. **What this is not.** It is not the record round: no score, no
   ledger, nothing blind. Its output is the issues list the record
   rounds and the maker work from — and the maker's fixes are
   re-assessed here, from all sides, before anything goes back to the
   scene.
7. **After.** The issues list goes to the asset's plan row (or its
   dossier) as what stands between the model and the thing it means to
   be; the fixes, when they are made, end with this assessment passing —
   every part at its place, every side reading as the thing — and only
   then the scene-level ladder: `triage-shot` in the loop, the fast
   pass, the blind round, the playtest.
