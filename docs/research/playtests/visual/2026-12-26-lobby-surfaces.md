# Visual playtest: the lobby carpet, acoustic ceiling tiles and wallpaper paper, seed 4242 levels 4 and 5 and seed 7 level 5 (2026-12-26)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 4,5 --out target/xtask/playtest/s2-4242`
and `cargo xtask playtest visual --seeds 7 --levels 5 --out target/xtask/playtest/s2-7`
in a clean worktree at `1313b729` with the stage-2 materials pass: the lobby
carpet (`carpet_0..4`, ambientCG Fabric028 under matted paths, damp stains,
dark splotches, torn patches and moss), the acoustic ceiling tiles
(`ceiling_0..4`, three mineral-fibre faces cut from the Commons
`ussr_ceiling` photograph, turned and toned 6 x 6 under a procedural T-bar
grid with stains, tide rings, cracks, a missing tile on a pipe, holes and
moss) and the wallpaper paper substrate (ambientCG Wallpaper002A's woodchip
relief, a neutral grey tile laid over every wallpaper's paint with overlay),
built by `assets/src/textures/build.py` and decoded by
`crates/game/src/visuals/photo.rs` (`carpet_tex`, `ceiling_tex`,
`with_wallpaper_paper`), each graded to the mean colour of the canvas it
replaces. Every stand was rendered for the detectors; 180 views a floor for
the eyes. The tour ran in 234 s for levels 4 and 5 of seed 4242 and 124 s for
level 5 of seed 7.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 4 rooms | 3966 of 3966 (180 for the eyes) | 62 | 50 | 13 | 14 | 1 | 0 | 3 | 33 / 50 |
| 4242 | 5 rooms | 7983 of 7983 (180 for the eyes) | 66 | 49 | 18 | 6 | 0 | 0 | 7 | 52 / 152 |
| 7 | 5 the Poolrooms | 9766 of 9765 (181 for the eyes) | 61 | 40 | 13 | 18 | 2 | 1 | 15 | 75 / 330 |

Against the rooms-surfaces record
(`docs/research/playtests/visual/2026-12-26-room-surfaces.md`) the counts on
the same seed and levels are identical except two views that cross the
detector's 12 px threshold with the new texture edges: seed 4242 level 4's
`L4_0202_left` falls from 13 to 0 flicker pixels (flicker 14 -> 13 views), and
seed 4242 level 5's `L5_0277_right` rises from 9 to 13 gap pixels (gaps
48 -> 49 views); seed 7 level 5 is identical on every count and every view.
The surface change moves no solid, places no prop and adds no new kind of
finding.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the wallpapers carry the woodchip paper grain under their palettes, grime and motifs; the lobby carpet reads as woven pile with its worn paths and stains; the acoustic ceilings read as mineral-fibre tiles on their T-bar grid with stains, cracks and missing tiles; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s2-4242/s4242/L4/sheet_all_01.png`, `target/xtask/playtest/s2-4242/s4242/L5/sheet_all_01.png`, `target/xtask/playtest/s2-7/s7/L5/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **Seed 4242 level 4's flicker 13 (was 14) and level 5's gaps 49 (was 48)**:
  one view on each floor sits at the 12 px detector threshold and the new
  texture edges move its pixel count across it (`L4_0202_left` 13 -> 0 px,
  `L5_0277_right` 9 -> 13 px); the remaining views are the floors' known
  families from the earlier records, and the same stands and findings appear
  in `views.tsv` and `findings.tsv`.
- **Seed 4242 level 4's gaps (50), clips (14) and body (1)**, **level 5's
  clips (6) and plain (7)** and **seed 7 level 5's door (1), body (2),
  clip (18), plain (15) and coplanar (75 / 330)**: the rooms' older
  families, the same counts as the tour before.

## For a person

Whether the paper grain, the woven carpet and the photographed ceiling tiles
read as a real place rather than as CG, and whether the wallpapers' overlay
looks right in play, is for people; no one has played with these surfaces
yet. The look anchors and set medians hold (`cargo xtask shots`: 51 frames
re-accepted with the reason, no look anchor moved, the set's median
colourfulness -0.36 within its band).

## What will be fixed and what will not

Nothing found in this round. The stage-2 surfaces pass stands as implemented
(`assets/src/textures/build.py`, `crates/game/src/visuals/photo.rs`,
`crates/game/src/visuals/textures.rs`, `crates/game/src/world/arch.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Seed 4242 levels 1, 2, 3 and 6-13 and seed 7's other floors were not toured
this round (the Building's levels were untouched); one seed for the
Poolrooms; the eyes' 180 views per floor were read by the agent in the
contact sheets, not sent to an independent inspector; nothing was seen in
motion.
