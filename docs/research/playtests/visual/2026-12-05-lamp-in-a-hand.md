# Visual playtest: the lamp in a hand, seed 4242, levels 1–4 (2026-12-05)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,2,3,4 --budget 120 --out target/xtask/playtest/visual-i1`
on `096c602` with the change of this commit (the flashlight held in a hand; 400 s), read against the
same seed and floors on the parent build `096c602`, toured in full by hand
(`--tour target/xtask/playtest/visual-i1-before-full/s4242 --seed 4242 --levels 1,2,3,4 --tour-budget 120 --width 640 --height 400 --tour-all`).
The tour was for what the change touches: where the beam falls, on the Building's floors (1–3) and on a
floor of the rooms (4).

| Seed | Level | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 | 6,978 of 6,978; 120 | 324 | 0 | 25 | 0 | 0 | 0 | 211 | 155 / 1,052 |
| 4242 | 2 | 7,506 of 7,506; 120 | 1,249 | 0 | 74 | 18 | 0 | 0 | 268 | 78 / 462 |
| 4242 | 3 | 6,900 of 6,900; 120 | 1,373 | 0 | 2 | 7 | 0 | 0 | 2,411 | 220 / 425 |
| 4242 | 4 | 3,966 of 3,966; 120 | 61 | 50 | 13 | 14 | 1 | 0 | 3 | 33 / 51 |

**Against the parent build.** All 25,350 view rows are the same on both builds but two on level 4
(`L4_0414_left` flicker 0 → 8 px, `L4_0415c_at` 0 → 6 px, both under the 12 px flag), and every row of
`findings.tsv` is the same on all four floors (1,462, 909, 3,149 and 204 rows). The pictures are
byte-identical on levels 1–3 (177, 384 and 174). On level 4, 134 of 272 are identical; the 138 that
differ are the 63 lamp-lit eye views and the sheets and detail pictures of flagged views that hold them.

In the full tour the lamp is lit in no eye view of the Building: every stand is in a lit place. A
quicker run of the parent build that keeps only the eyes' views, and whose stands come before the
floors' lights have faded in, has it on in more of them: 111 of the 480 eye views differ from the hand
build's (9, 15, 8 and 79 a floor). Those 111 pairs were measured pixel by pixel.

| Floor | Lamp-lit eye views | Most changed: pixels over 8 levels | over 24 | Mean of the views' mean differences |
|---|---|---|---|---|
| 1 | 9 | 70.3 % (`L1_0399c_at`) | 2.7 % | 1.31 |
| 2 | 15 | 9.2 % (`L2_1092_left`) | 3.5 % | 0.57 |
| 3 | 8 | 0.8 % (`L3_0921_left`) | 0.3 % | 0.37 |
| 4 | 79 | 63.0 % (`L4_0494_up`) | 56.5 % (`L4_0322_at`) | 16.89 |

On the Building the beam's new place is a slight change of falloff: the surfaces are metres away. On
the rooms' floor, where the lamp is the light, the change is large at arm's length: 48 of the 79 views
have a tenth of their pixels or more moved by more than 24 levels. It is the hand's offset. The beam's
middle lies 0.28 m right and 0.22 m below the view's line and meets it at 6 m, so at 35 cm from a wall
it has left the frame to the lower right and the wall in front is lit by the place alone
(`L4_0322_at`, `L4_0494_at`, `L4_0312_at`).

Two `visual-inspector`s looked at the 111 lamp-lit eye views, one at the 32 of levels 1–3 and one at
the 79 of level 4.

## The findings

| Id | Kind | Thing | View and camera | Pictures | Severity | Confirmed by |
|---|---|---|---|---|---|---|
| F1 | flicker | a potted plant's thin leaves under the beam: 8 px where the parent build's full tour has none | `L4_0414_left:-13.6600,1.6200,8.0000,2.79253,0.00000` (4242 L4) | `L4_0414_left_flicker.png` on both builds | 0 | the detector (8 px, blob 2, under the 12 px flag); you: the pixels sit on leaf edges, a hard edge crossing a pixel between the two jittered renders. The same camera alone on both builds (`--tour-at`): lamp forced, 8 px on the hand build and 0 on the parent; lamp off, 7 px on both. The count moves with the run as well as with the lamp |
| F2 | flicker | 6 px in the hand build's full tour, none in the parent's | `L4_0415c_at:-13.6600,1.6200,8.0400,2.35619,0.00000` (4242 L4) | none kept | 0 | the detector; not reproduced: the camera alone gives 0 px on both builds, lamp on and off |

### What the inspectors found on the floors, not from this change

Neither inspector found anything in the lamp's placement. What they found is on both builds alike;
the pairs looked at are `L1_0778_at`, `L2_1092_at`, `L2_0700_at`, `L2_1053c_down`, `L4_0402c_at`,
`L4_0567c_at` and `L4_0504_down`.

**Levels 1–3** (severity | confidence):

- `L1_0778_at`, `L1_0545_down`: a flat, untextured olive-brown fill (2 | high).
- `L1_0042_right`: a crack network running over the edges of steps (2 | medium).
- `L1_0620_right`, `L1_0889_right`: the same crack motif on ceiling and floor (1 | low).
- `L2_1092_at/up/down`, `L2_0486_right`, `L1_0889_crouch`, `L1_0399c_at`, `L1_0042_right`: surfaces
  magnified past the photograph's resolution at 35 cm (2 | high).
- `L2_0700_at/right`, `L2_0829_left`: a column of near-white dashes on a dark wall, ending at an
  orange lamp (2 | medium).
- `L2_0700_at/right`, `L2_0829_left/right`, `L2_1124_at/right`, `L2_1053c_at`, `L2_1092_left`: small
  rounded block masonry, one photograph tiled (2 | high).
- `L2_1053c_down`: a symmetric chevron seam in the floor (2 | medium).
- `L2_1092_down`: a hard horizontal split between soft stone and sharp granite (1 | low).
- `L3_0745_at/crouch/left`: hair-like dark strokes on concrete (1 | low).

**Level 4** (61 of the views show nothing wrong, by the inspector's count):

- `L4_0402c_at/up/down`: a flat teal ribbon beside the salmon column (2 | high; the detectors' `plain`
  flag agrees).
- `L4_0504_at/down/crouch`: the wheelchair's flat saturated brick-red seat, its clean white frame
  (2 | medium).
- `L4_0567c_at/up/down`: the mannequin's smooth glossy cream vinyl, its dark seam lines (2 | medium).
- `L4_0339_left/right`: a flat grey-olive downstand beam (1 | low).
- `L4_0339_down`, `L4_0501_down`: a traffic cone, smooth, leaning, over a pale-salmon base plate
  (1 | low).
- `L4_0690_left`: a clean flat door architrave with a small grey box at its head (1 | low; the
  detectors' `clip` on the same box).
- `L4_0157c_at/down`: smooth spheres on the navy rug (1 | low).
- `L4_0504_at/up/right`, `L4_0619_left`: a thin dark squiggle on the ceiling tiles (1 | low; the
  detectors' `gap`; in `L4_0414_left` on both builds).

## Not faults

- **The beam's new place at arm's length.** The 48 views that change most are the hand's offset, as
  designed. The blind review preferred the hand's frames on the three wall views (35, 60 and 150 cm),
  in both orders.
- **The 138 pictures that differ on level 4** are views with the lamp on, and the sheets that hold
  them; with the lamp off the two builds' pictures are identical.

## For a person

- **The lamp at 35 cm from a wall**: the beam's middle leaves the frame to the lower right, and the
  wall in front is lit by the place alone. A blind reviewer preferred it to the beam from the eye on
  all three wall views. Whether a player reads that as a hand or as a lamp that has stopped working is
  for a person; the alternative, aiming the beam at whatever the view's line meets, would put the light
  back in the middle and leave only the lag and the sway.
- **Level 4's palette**: saturated teal and salmon against `STYLE.md`'s "faded toward yellow-grey",
  "nothing is saturated".
- `L3_0179c_at`, `L3_0824_at`: a flat pale blue-grey field (the void, or the fog?).
- `L2_0829_left/right`: three stones side by side; `L1_0492_left`: distant blocks.

## What will be fixed and what will not

Nothing of the hand's own. F1 and F2 are under the flag, in the known family of a hard edge crossing a
pixel (`docs/engineering/VISUAL_PLAYTEST.md`), and F2 was not reproduced. I2 eases the lamp down in the
near field, so that a wall at 35 cm keeps its texture, and will change the same close views again.

The floors' own faults are queued: the Building's as `MILESTONES.md` 28 (each first reproduced on the
parent build from its own camera), the rooms' under `MILESTONES.md` 23, the rooms' playtest, which has
not yet run. The look questions above go to a person.

## The tour again

Not run: nothing of the hand's own to fix. I2 changes the near field and tours again.

## Not checked

- The detectors' flagged pictures (gaps, flicker, clip, coplanar): the inspectors' scope was the
  lamp-lit eye views. Their rows are the same as the parent build's row for row, and its pictures are
  byte-identical on levels 1–3.
- The hand in motion: the tour's views are stills. The lag, the sway and the snap are tested
  (`crates/game/tests/player.rs`) and held by a bot recording of level 4 with the lamp on
  (`target/playtests/i1/bot_4242_L4.ocreplay`, 3,985 frames, `--replay-verify`), whose frames were
  rendered every second on both builds: identical with the lamp off, different where it is on.
- The Stairwell and the Loop rigs: `crates/game/tests/modes_glue.rs` recomputes the lamp from the
  recorded camera and bob (7 tests); not seen.
- The creatures under the hand's beam were judged in the blind review (2, 4 and 8 m), not by an
  inspector on this tour.
- A person's eyes.
