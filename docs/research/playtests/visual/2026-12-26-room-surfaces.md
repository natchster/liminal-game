# Visual playtest: the rooms' surfaces remade from photographs, seed 4242 levels 4 and 5 and seed 7 level 5 (2026-12-26)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 4,5 --out target/xtask/playtest/room-surfaces-4242`
and `cargo xtask playtest visual --seeds 7 --levels 5 --out target/xtask/playtest/room-surfaces-7`
at `b99c162c` with the working tree's rooms surfaces pass: the 40 room
surfaces (drywall, paint, poured concrete, brick, wall tile, concrete floor,
office carpet tiles, floor tile, slab ceiling, plaster ceiling; grime 0..3
each) are CC0 ambientCG photographs under the procedural work of their kind in
linear light, built by `assets/src/textures/build.py` into
`crates/game/assets/textures/<kind>_<grime>.jpg` and decoded on first use
(`crates/game/src/visuals/photo.rs`, `visuals::surfaces`), graded to the mean
colour of the canvas surfaces they replace. Every stand was rendered for the
detectors; 180 views a floor for the eyes. The tour ran in 216 s for levels 4
and 5 of seed 4242 and 174 s for level 5 of seed 7.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 4 rooms | 3966 of 3966 (180 for the eyes) | 62 | 50 | 14 | 14 | 1 | 0 | 3 | 33 / 50 |
| 4242 | 5 rooms | 7983 of 7983 (180 for the eyes) | 66 | 48 | 18 | 6 | 0 | 0 | 7 | 52 / 152 |
| 7 | 5 the Poolrooms | 9766 of 9765 (181 for the eyes) | 61 | 40 | 13 | 18 | 2 | 1 | 15 | 75 / 330 |

Against the materials and reflections record
(`docs/research/playtests/visual/2026-12-25-legacy-materials.md`) the counts on
the same seed and levels are identical on every one of the three floors:
level 4 3966 views with 50 gaps, 14 flicker, 14 clip, 1 body, 3 plain and 33 / 50
coplanar; level 5 7983 views with 48 gaps, 18 flicker, 6 clip, 7 plain and
52 / 152; seed 7 level 5 9766 views with 40 gaps, 13 flicker, 18 clip, 2 body,
1 door, 15 plain and 75 / 330. The surface change moves no solid, places no prop
and adds no detector flag.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the drywall, painted walls and concrete read with their photographed grain under the lamp and fog, the office carpet tiles with their pile and seams, the tiled ceilings with their tile faces and grid, the pool tile and water as in the tour before; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/room-surfaces-4242/s4242/L4/sheet_all_01.png`, `target/xtask/playtest/room-surfaces-4242/s4242/L5/sheet_all_01.png`, `target/xtask/playtest/room-surfaces-7/s7/L5/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

The detector counts on all three floors are the floors' known families
(`docs/research/playtests/visual/2026-12-08-near-field.md`,
`docs/research/playtests/visual/2026-12-25-legacy-materials.md`): unchanged from
the tour before, and the new surfaces add no gap, flicker, clip, body, plain,
door or coplanar finding.

## Not faults

- **Seed 4242 level 4's gaps (50), clips (14) and body (1)** and **level 5's
  gaps (48), clips (6) and plain (7)**: the rooms' older families, the same
  counts as the tour before.
- **Seed 7 level 5's door (1), body (2) and clip (18)**: level geometry and the
  payphone's props, unchanged by this pass and the same as the tour before.
- **The flicker views** (level 4 14, level 5 18, seed 7 level 5 13): the lit
  panes, grilles and tile edges the earlier records describe, the same views as
  the tour before.

## For a person

Whether the photographed surfaces read as a real place rather than as CG, and
whether the brick, wall tile, concrete form marks and office carpet tiles look
right in play, is for people; no one has played with these surfaces yet. The
look anchors and set medians hold (`cargo xtask shots`).

## What will be fixed and what will not

Nothing found in this round. The surfaces pass stands as implemented
(`assets/src/textures/build.py`, `crates/game/src/visuals/photo.rs`,
`crates/game/src/visuals/surfaces.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Seed 4242 levels 1, 2, 3 and 6–13 and seed 7's other floors were not toured this
round (the Building's levels and the lobby's carpet, ceilings and wallpaper are
the next stage's work); one seed for the Poolrooms; the eyes' 180 views per
floor were read by the agent in the contact sheets, not sent to an independent
inspector; nothing was seen in motion.
