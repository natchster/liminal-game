# Visual playtest: the shared painted steel, work wood and murky water and the Building's steel, seed 4242 levels 1–3 and seed 7 level 5 (2026-12-26)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,2,3 --out target/xtask/playtest/s3-4242`
and `cargo xtask playtest visual --seeds 7 --levels 5 --out target/xtask/playtest/s3-7`
in a clean worktree at `2f295126` with the stage-3 materials pass: the
shared painted steel (`painted_steel.jpg`, ambientCG Metal016 under the
enamel's roller laps, blotches, scratches, rubbed rim, foot grime, bolt rust
runs and peeled flakes), the shared work wood (`work_wood.jpg`, ambientCG
Wood051 under wandering grain lines, figure bands, saw cross arcs and hand
grime) and the shared murky tank water (`murky_water.jpg`, the Commons
Wasser1 photograph's glint-free crop quilted 5 x 5 into a seamless tile
under soft ripple arcs and dust), built by `assets/src/textures/build.py`
and decoded once by `crates/game/src/visuals/photo.rs`
(`painted_steel_tex`, `work_wood_tex`, `murky_water_tex`), each graded to
the mean colour of the canvas it replaces; and the Building's steel surface
(`steel.jpg`, 1024 px) refreshed from its painted canvas to Metal016's
colour map, graded to the old map's mean, the Commons `painted_steel`
high-pass `steel_grain` detail kept over it. Every stand was rendered for
the detectors; 180 views a floor for the eyes. The tour ran in 352 s for
levels 1, 2 and 3 of seed 4242 and 120 s for level 5 of seed 7.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 the Well | 6978 of 6978 (180 for the eyes) | 323 | 0 | 30 | 0 | 0 | 0 | 245 | 156 / 1093 |
| 4242 | 2 the Stair Halls | 7518 of 7518 (180 for the eyes) | 1255 | 0 | 29 | 0 | 0 | 0 | 156 | 83 / 439 |
| 4242 | 3 the Works | 6912 of 6912 (180 for the eyes) | 1308 | 0 | 7 | 0 | 0 | 0 | 457 | 220 / 439 |
| 7 | 5 the Poolrooms | 9766 of 9765 (181 for the eyes) | 61 | 40 | 13 | 18 | 2 | 1 | 15 | 75 / 330 |

Against the last records: level 1 is identical on every count to the
2026-12-25 materials-and-reflections tour (`2026-12-25-legacy-materials.md`:
323 background, 30 flicker, 245 plain, 156 / 1093 coplanar); seed 7 level 5
is identical on every count to stage 2's tour
(`2026-12-26-lobby-surfaces.md`: 40 gaps, 13 flicker, 18 clip, 2 body, 1
door, 15 plain, 75 / 330 coplanar); levels 2 and 3 were last toured on
2026-12-13 (`2026-12-13-building-mcode.md`), before the renderer swap of
2026-12-25 and the material passes, and their plain and coplanar counts are
unchanged from it (156, 83 / 439; 457, 220 / 439), with gaps 0, clip 0, body
0 and doors 0 as then. Their flicker fell from 86 to 29 and from 48 to 7
views, and their background moved from 1249 to 1255 and from 1372 to 1308:
the flicker drop is the same residual-edge change the renderer swap measured
on level 1 (58 -> 30 flagged views with FXAA); stage 3 moved only 14 of the
77 golden frames, all by a tiny amount (at most a 0.038 normalized mean, on
`4242_L3_works`), and touches no solid.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the Building's steel reads as the photographed painted plate under its grain in the lamp pools and in the dark, the stair halls' granite and the Well's concrete carry their detail, the poolrooms' tile and water read cleanly; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s3-4242/s4242/L1/sheet_all_01.png`, `target/xtask/playtest/s3-4242/s4242/L2/sheet_all_01.png`, `target/xtask/playtest/s3-4242/s4242/L3/sheet_all_01.png`, `target/xtask/playtest/s3-7/s7/L5/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **Levels 2 and 3's flicker (29 and 7) and background (1255 and 1308)
  against 2026-12-13**: the 2026-12-13 tour predates the renderer swap
  (2026-12-25, FXAA in place of 4x MSAA) and the material passes since;
  level 1's identical counts against 2026-12-25 and the unchanged plain and
  coplanar counts show the floors' geometry families moved not at all in
  this round.
- **The plain and coplanar flags on all three Building floors and the
  Poolrooms' gaps, flicker, clip, body, door and plain counts**: the floors'
  known families from the earlier records, the same counts as then.

## For a person

Whether the photographed painted steel and hardwood read as a real place
rather than as CG, and whether the shared materials' wear sits right under
the rooms' light, is for people; no one has played with these materials
yet. The look anchors and set medians hold (`cargo xtask shots`: 51 frames
re-accepted with the reason — 7 changed by stage 3, the rest re-accepting
the wallpaper paper wear already in HEAD — no look anchor moved, the set's
median colourfulness -0.02 within its band). The Poolrooms' golden views do
not see the tank water; its image was looked at in the texture contact
sheet and a 3 x 3 tiling preview (seamless).

## What will be fixed and what will not

Nothing found in this round. The stage-3 materials pass stands as
implemented (`assets/src/textures/build.py`, `crates/game/src/visuals/photo.rs`,
`crates/game/src/visuals/textures.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Seed 4242 levels 4–13 and seed 7's other floors were not toured this round
(they share the steel and wood textures and their waterless rooms were
unchanged in the golden comparison); one seed for the Poolrooms; the eyes'
180 views per floor were read by the agent in the contact sheets, not sent
to an independent inspector; nothing was seen in motion.
