# Visual playtest: the barricades' five surfaces remade from photographs, seed 4242 level 7 and seed 7 level 13 (2026-12-27)

## The run

`cargo xtask playtest visual --no-build --seeds 4242 --levels 7 --out target/xtask/playtest/s7-4242-l7`
and
`cargo xtask playtest visual --no-build --seeds 7 --levels 13 --out target/xtask/playtest/s7-7l13`
in a clean worktree whose working tree is `c341610a` (stage 6) plus the
stage-7 materials pass: the five surfaces of
`crates/game/src/core_props/barricade.rs` built from CC0 photographs and
procedural work at the old sizes and clamps — the board
(`barricade_board.jpg`, 512 x 32, ambientCG Planks021: the old painter's
weather bars, nail ring and nail head over the grain), the pallet
(`barricade_pallet.jpg`, 256 x 256, Wood098: the knots and straight grain
under the old painter's damp blobs), the mattress (`barricade_mattress.jpg`,
256 x 512, Fabric019 under the damask arch, quilt lines every 48 px, stains
and top and bottom grime; also the bunk mattress and bed pillow of
`crates/game/src/story/dress.rs`), the plywood (`barricade_plywood.jpg`,
256 x 512, Wood088 under the grain lines, nested arches, patches, grey wash,
bottom dirt ramp, tide line, blotches and nails) and the stud
(`barricade_stud.jpg`, 512 x 64, Wood098's second crop under the
"SPF S-DRY STUD" stamp and end dirt) — built by
`assets/src/textures/build.py` and decoded once by
`crates/game/src/visuals/photo.rs` (`photo::barricade_*_tex`), each graded
to the mean colour of the canvas it replaces (within 0.05 sRGB level). The
five canvas painters are removed; their draws ran on `canvas_tex`'s own
painter stream, so no level or native draw moved; no fixture names the
barricade textures (`core_props_tail` passes unchanged) and no solid, prop
or lamp moved. Every stand was rendered for the detectors; 180 views a floor
for the eyes. The tour ran in 252 s for seed 4242 level 7 and 207 s for
seed 7 level 13.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 7 | 19702 of 19701 (181 for the eyes) | 166 | 70 | 15 | 13 | 2 | 1 | 16 | 57 / 835 |
| 7 | 13 | 15099 of 15099 (180 for the eyes) | 810 | 0 | 67 | 4 | 1 | 0 | 5 | 49 / 777 |

Seed 7 level 13 holds three barricades (at (84.036, 80), (-24, -68) and
(-80, 96.036)); every one of its counts is identical to the stage-6 tour of the same floor
(`2026-12-27-blast-doors.md`: 15099 views, 810 background, 0 gaps, 67
flicker, 4 clip, 1 body, 0 doors, 5 plain, 49 / 777 coplanar), so the
materials change moved no detector count there. Seed 4242 level 7 was last
toured in `2026-11-16-assets.md` (19,650 views: 546 background, 348 gaps,
21 flicker, 20 clip, 2 body, 17 plain, 53 / 116 coplanar), months and a
renderer swap away, not a line-for-line baseline. No flagged finding names
a barricade surface: the only barricade rows in either floor's findings are
four `core_barricades + core_barricades` self-contacts in seed 4242 level 7
— two flagged `coplanar` pairs of 0.0010 m² (one view each) and two
unflagged `coplanar_alike` pairs (0.0031 m² and 0.0020 m², listed only) —
the barricade's own parts (a board or sheet a stud or nail sits in) sharing
a face by a millimetre; the materials pass moves no geometry.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the deep floors' concrete, brick, tile, painted walls and the five barricade surfaces read cleanly; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s7-4242-l7/s4242/L7/sheet_all_01.png`, `sheet_all_02.png`, `sheet_all_03.png`, `sheet_all_04.png`, `target/xtask/playtest/s7-7l13/s7/L13/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **The four `core_barricades` self-contacts in seed 4242 level 7**: two
  flagged `coplanar` pairs of 0.0010 m² in one view each — `L7_2407_left`
  at (51.977, 0.624, 36.006), a board 0.02 x 2.44 x 1.06 against a
  0.01 x 0.04 x 0.04 part; and `L7_3234_crouch` at (-58.465, 0.559,
  75.977), a sheet 0.99 x 2.44 x 0.02 against a 0.04 x 0.04 x 0.01 part —
  and the two `coplanar_alike` pairs (0.0031 m², `L7_2861_right` at
  (72.005, 2.447, 61.239); 0.0020 m², `L7_1937_at` at (-5.085, 2.447,
  19.981)). The barricade's parts touch at a millimetre; geometry is
  unchanged by this stage and no texture can move a face.
- **Seed 4242 level 7's gaps (70), flicker (15), clip (13), body (2), door
  (1), plain (16) and coplanar (57)**: the deep floors' known geometry and
  prop families (the payphone, locker, filing cabinet, CRT television,
  broken lift, vending machine, suitcase and graffiti self-contacts; the
  level's own wall and floor contacts); none names a barricade material.
- **Seed 7 level 13's flicker (67 against 45 on 2026-11-23) and its other
  counts (810 background, 0 gaps, 4 clip, 1 body, 0 doors, 5 plain, 49 /
  777 coplanar)**: the renderer swap's residual edge flicker after FXAA
  across the set; the rest identical to the stage-6 tour.

## For a person

Whether the photographed boards, pallets, mattresses, plywood sheets and
studs read as real lumber and ticking rather than as CG, and whether the
painted weather bars, damask, quilt lines, nested saw-arcs, nail heads and
the "SPF S-DRY STUD" stamp look right under the deep floors' lamps, is for
people; no one has played with these surfaces yet. The look anchors and set
medians hold (`cargo xtask shots`).

## What will be fixed and what will not

Nothing found in this round. The barricades' five surfaces stand as
implemented (`assets/src/textures/build.py`,
`crates/game/src/visuals/photo.rs`,
`crates/game/src/core_props/barricade.rs`). The four barricade self-contact
`coplanar` rows are geometry, the barricade's parts meeting by a
millimetre, unchanged by the materials pass and left for a geometry pass
when the barricades are next touched; at 0.001 m² in one view each they are
severity 0 for this round.

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Other levels with barricades (seed 4242 levels 4, 6 and 13; seed 7 levels 6
and 7; seed 77 levels 8, 10 and 13) were not toured this round; the
barricades were also checked by headless close-up cameras on those floors
(boards, plywood sheets, studs, pallets, mattresses), and the one golden
that changed was looked at (`4242_L7_service_tunnels`, the board
barricade closing the doorway at the end of the service tunnel: mean
0.0022, p99 0.113, max 10 levels); the eyes' 180 views a floor were read in
the contact sheets named above, not sent to an independent inspector;
nothing was seen in motion.
