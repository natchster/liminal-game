# Visual playtest: the blast doors' five surfaces remade from photographs, seed 7 levels 7 and 13 (2026-12-27)

## The run

`cargo xtask playtest visual --seeds 7 --levels 7,13 --out target/xtask/playtest/s6-7`
in a clean worktree whose working tree is `d1129e8a` (stage 5) plus the
stage-6 materials pass: the five surfaces of
`crates/game/src/core_props/blast_door.rs` built from CC0 photographs and
procedural wear — the leaf's painted field from ambientCG PaintedMetal013
(`blast_field.jpg`, 512 x 1024: chipped pale green paint graded to the old
Titan II green, under the coats' blots, chips to the primer and the steel,
hands' wear round the levers, edge grime, low scuffs and rust at the foot),
the frame's coat (`blast_coat.jpg`, 512 x 1024, twice the old 256 x 512,
PaintedMetal014: the coats' blots and chips), the bare steel of the rim,
levers, sill and pins (`blast_steel.jpg`, 512 x 512, twice the old 256,
Metal020 graded to the old near-white map: soft dark and light blotches,
bright scratches, rust freckles), the seal's rubber (`blast_rubber.jpg`,
256 x 256, twice the old 128, Rubber004's luminance grain laid over the old
near-white map under the dashes and soft dark blotches) and the rusted block
(`blast_rust.jpg`, 256 x 256, twice the old 128, Rust010's flaking detail
over the old near-white map under dark pits and pale orange blooms) — built
by `assets/src/textures/build.py` and decoded once by
`crates/game/src/visuals/photo.rs` (`photo::blast_*_tex`), each graded to
the mean colour of the canvas it replaces (within 0.1 sRGB level). No fixture
names the blast doors and no solid, prop or lamp moved. Every stand was
rendered for the detectors; 180 views a floor for the eyes. The tour ran in
653 s for levels 7 and 13 of seed 7 (the range look check ran after it).

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 7 | 7 | 19092 of 19092 (180 for the eyes) | 22 | 5 | 28 | 22 | 5 | 0 | 69 | 82 / 1858 |
| 7 | 13 | 15099 of 15099 (180 for the eyes) | 810 | 0 | 67 | 4 | 1 | 0 | 5 | 49 / 777 |

These floors were last toured before the renderer swap and the months of
level, prop and material changes since (`2026-11-16-assets.md` for seed 7
level 7, 18,960 views then; `2026-11-23-bays.md` for seed 7 level 13: 15099
views, 857 background, 0 gaps, 45 flicker, 4 clip, 1 body, 0 doors, 11
plain, 49 / 777 coplanar), so their counts are not the stage's baseline
line for line: the swap raised flicker across the set (level 1 58 against 30,
`2026-12-25-renderer-swap.md`), which explains level 13's 67 against 45;
level 13's gaps (0), clip (4), body (1), doors (0) and coplanar (49 / 777)
are identical. No flagged finding names a blast door: the only blast-door
rows in the findings are the unflagged `coplanar_alike` pairs of the frame's
own parts (0.0883 m², listed only: `L7_2101_right`, `L7_2825_right`,
`L7_2122_at`, `L13_2270c_at`, `L13_1222_right`, `L13_1047_at`), and the
only flag near a blast door is the plain entry for a cardboard stack and a
CRT television, not the door.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the deep floors' concrete, brick, tile, painted walls and the blast doors read cleanly; no banding, repeated blotch, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s6-7/s7/L7/sheet_all_01.png`, `sheet_all_02.png`, `target/xtask/playtest/s6-7/s7/L13/sheet_all_01.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **Seed 7 level 7's gaps (5), clips (22), body (5), plain (69) and level
  13's flicker (67), clip (4), body (1) and plain (5)**: the deep floors'
  known geometry and prop families (the same kinds of finding as the older
  tours); none names a blast door.
- **The six `coplanar_alike` rows for `core_blast_door`**: the frame's own
  parts share faces (0.0883 m²), listed only, flagged false; the surfaces'
  change moves no geometry.
- **Level 13's flicker (67 against 45 on 2026-11-23)**: the renderer swap's
  residual edge flicker after FXAA across the set.

## For a person

Whether the photographed blast doors read as real painted steel rather than
as CG, and whether the flaking paint, rust patches, primer chips and dark
hardware look right under the deep floors' lamps, is for people; no one has
played with these surfaces yet. The look anchors and set medians hold
(`cargo xtask shots`).

## What will be fixed and what will not

Nothing found in this round. The blast doors pass stands as implemented
(`assets/src/textures/build.py`, `crates/game/src/visuals/photo.rs`,
`crates/game/src/core_props/blast_door.rs`).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Other seeds and levels with blast doors (seed 4242 levels 6, 7 and 13; seed 7
levels 9 and 11; seed 303 level 7; seed 1999 level 6) were not toured this
round; the blast doors were checked by headless close-up cameras on seed 7
levels 7 and 13 (shut and open leaves, frames, doorways, a leaf swung back);
the eyes' 180 views a floor were read in the contact sheets named above, not
sent to an independent inspector; nothing was seen in motion.
