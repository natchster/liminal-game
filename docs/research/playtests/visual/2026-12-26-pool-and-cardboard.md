# Visual playtest: the pool room's tiles and the shared cardboard, seed 4242 levels 1–3 and seed 7 level 5 (2026-12-26)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,2,3 --out target/xtask/playtest/s4-4242`
and `cargo xtask playtest visual --seeds 7 --levels 5 --out target/xtask/playtest/s4-7`
in a clean worktree whose working tree is `952ce186` (stage 3) plus the
stage-4 materials pass: the pool room's tiled bottom (`pool_bottom.jpg`,
512 px, 1.5 m a repeat, 4 x 4: ambientCG Tiles132B's 120 clean glazed aqua
faces — the 24 cracked and rusted ones dropped — in a dark grout bed with
glaze pits, grout dirt and algae, soft mould and the "3 FT" stencil redrawn
at the old canvas's place), its side walls (`pool_wall.jpg`, 256 px, 0.7 m
a repeat, 4 x 4: the same faces with limescale clouds) and its perimeter
curb (`pool_curb.jpg`, 128 px, 0.3 m a repeat, 4 x 4: Tiles141's pale faces
in a warm grout bed with puddle-wet stains), and the shared corrugated
cardboard (`corrugated_kraft.jpg`, 512 px, clamped: ambientCG Cardboard004
under the flute's fine ribs, the ghost of torn tape, scuffs and the foot's
grime), built by `assets/src/textures/build.py` and decoded once by
`crates/game/src/visuals/photo.rs` (`pool_bottom_tex`, `pool_wall_tex`,
`pool_curb_tex`, `corrugated_kraft_tex`), each graded to the mean colour of
the canvas it replaces (within 0.05 sRGB level). The three pool canvases
kept their grids, sizes and UV repeats; the cardboard moved from a 128 px
canvas to the 512 px shared image. Every stand was rendered for the
detectors; 180 views a floor for the eyes. The tour ran in 355 s for levels
1, 2 and 3 of seed 4242 and 118 s for level 5 of seed 7.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 the Well | 6978 of 6978 (180 for the eyes) | 323 | 0 | 30 | 0 | 0 | 0 | 245 | 156 / 1093 |
| 4242 | 2 the Stair Halls | 7518 of 7518 (180 for the eyes) | 1255 | 0 | 29 | 0 | 0 | 0 | 156 | 83 / 439 |
| 4242 | 3 the Works | 6912 of 6912 (180 for the eyes) | 1308 | 0 | 7 | 0 | 0 | 0 | 457 | 220 / 439 |
| 7 | 5 the Poolrooms | 9766 of 9765 (181 for the eyes) | 61 | 40 | 13 | 18 | 2 | 1 | 15 | 75 / 330 |

Every count is identical to stage 3's tour
(`2026-12-26-shared-materials.md`) on all four floors: seed 4242 levels
1–3 and seed 7 level 5 are line for line the same (levels 1–3 as in the
2026-12-13 Building tour after the renderer swap; seed 7 level 5 as in
stage 2's tour, `2026-12-26-lobby-surfaces.md`: 40 gaps, 13 flicker, 18
clip, 2 body, 1 door, 15 plain, 75 / 330 coplanar). Stage 4 moved only 2 of
the 77 golden frames, both by a tiny amount (at most a 0.0007 normalized
mean, along the pool's rim, where the water hides the bottom and walls),
and touches no solid: the pool's tiles keep the old canvases' grids, sizes
and UV repeats, and the boxes' cardboard is clamped to the face.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the stair halls' rock and masonry and the works' concrete carry their photographed detail, the poolroom's tiled curb and the cardboard boxes read cleanly; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s4-4242/s4242/L1/sheet_all_01.png`, `target/xtask/playtest/s4-4242/s4242/L2/sheet_all_01.png`, `target/xtask/playtest/s4-4242/s4242/L3/sheet_all_01.png`, `target/xtask/playtest/s4-7/s7/L5/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **The plain and coplanar flags on the Building floors and the Poolrooms'
  gaps, flicker, clip, body, door and plain counts**: the floors' known
  families from the earlier records, the same counts as then; this round
  moved no geometry, light or detector count.

## For a person

Whether the photographed pool tile and the kraft board read as a real
place rather than as CG, and whether the "3 FT" depth mark sits right on
the bottom under the water, is for people; no one has played with these
materials yet. The look anchors and set medians hold (`cargo xtask shots`:
2 frames re-accepted with the reason — `4242_L7_spawn` mean 0.0007 and
`4242_L13_living_quarters` mean 0.0003, the change along the pool's rim
only — 77 shots match, no look anchor moved, the set's median
colourfulness -0.02 within its band). The murky water (opacity 0.62 over a
0.55 dark tint) hides the pool bottom and walls in play: they were looked
at by headless cameras under the water line (`--shots-at` at the pool
level) and the curb above it, and the cardboard by a storage-room camera
(`target/scratch/s4/evidence/census/`), the old-canvas-versus-new
comparison sheet and 3 x 3 tiling previews (seamless), and the texture
contact sheet.

## What will be fixed and what will not

Nothing found in this round. The stage-4 materials pass stands as
implemented (`assets/src/textures/build.py`,
`crates/game/src/visuals/photo.rs`,
`crates/game/src/visuals/textures.rs`,
`crates/game/src/core_props/tail.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Seed 4242 levels 4–13 and seed 7's other floors were not toured this round
(the golden comparison moved nothing on them; the boxes share the
cardboard on every floor it stands on); one seed's Poolrooms floor toured
(seed 7 level 5), the seed-4242 pool-side views seen only through their
two goldens; the eyes' 180 views per floor were read by the agent in the
contact sheets, not sent to an independent inspector; nothing was seen in
motion; the tour's stands are above the water line, so the pool bottom and
walls were checked only by headless cameras, not by the tour's detectors.
