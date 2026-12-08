# Visual playtest: the lamp's near field, seed 4242, levels 1–4 (2026-12-08)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 1,2,3,4 --budget 120 --out target/xtask/playtest/visual-i2`
on `da62ab0` with the change of this commit (the lamp eased down where its beam's middle meets a surface
nearer than 2 m; 378 s), read against the same seed and floors on the I1 build `da62ab0`
(`target/xtask/playtest/visual-i1`, the record of [2026-12-05](2026-12-05-lamp-in-a-hand.md)). The tour
was for what the change touches: where the beam falls at arm's length, on the Building's floors (1–3)
and on a floor of the rooms (4).

| Seed | Level | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 | 6,978 of 6,978; 120 | 324 | 0 | 25 | 0 | 0 | 0 | 211 | 155 / 1,052 |
| 4242 | 2 | 7,506 of 7,506; 120 | 1,249 | 0 | 74 | 18 | 0 | 0 | 268 | 78 / 462 |
| 4242 | 3 | 6,900 of 6,900; 120 | 1,373 | 0 | 2 | 7 | 0 | 0 | 2,411 | 220 / 425 |
| 4242 | 4 | 3,966 of 3,966; 120 | 61 | 50 | 14 | 14 | 1 | 0 | 3 | 33 / 51 |

**Against the I1 tour.** All 25,350 view rows are the same on both tours but four on level 4, every one
a flicker count in a lamp-lit view of a dark room: `L4_0386_right` 0 → 17 px (blob 4; the only one over
the 12 px flag), `L4_0414_left` 8 → 7, `L4_0415c_at` 6 → 7 (blob 2 → 1), `L4_0458_right` 20 → 15. Every
row of `findings.tsv` is the same on all four floors (1,462, 909, 3,149 and 204 rows). The pictures are
byte-identical on levels 1–3 (177, 384 and 174). On level 4, 151 of 272 are identical; the 121 that
differ are lamp-lit eye views whose beam's middle meets a surface within 2 m, and the sheets and detail
pictures of flagged views that hold them; two more exist only in this tour (the look and the mask of
`L4_0386_right`, newly flagged).

**The control.** Level 4 alone, the same build with the reach set to zero (`NEAR_REACH = 0.0`, a
temporary edit, reverted; `--tour target/scratch/i2/tour_nonear --seed 4242 --levels 4 --tour-budget 120
--width 640 --height 400 --tour-all`): 13 flicker views flagged, `L4_0386_right` at 0 px, and the other
three at the I1 tour's counts. The control is not the I1 tour itself: without levels 1–3 before it the
game's clock and the lamp's eased level differ, and 69 of its pictures differ from the I1 tour's in
views this change does not touch.

## The wall at arm's length

Eight cameras on one wall of seed 4242 level 4 (the wall at z = −66; the eye 35, 60 and 150 cm from it,
straight on, turned 26° each way, and looking 29° down), rendered on the I1 build and on this one from
the same cameras (`--dump-level … --seed 4242 --levels 4 --screenshot … --shots-at "wall35:-64,1.62,-65.65,0,0;…"
--lamp`) and measured pixel by pixel (`target/scratch/i2/measure.py`). The patch is where the I1 frame is
bright (≥ 200); the texture's contrast is how far each pixel stands from the mean of its four
neighbours, as a share of the patch's brightness.

| View | Near-white in the frame | The patch's mean | ≥ 240 in the patch | Texture contrast in the patch | The place-lit wall round it |
|---|---|---|---|---|---|
| wall35 | 3.52% → 0.00% | 228 → 194 | 24.4% → 0.0% | 0.09% → 0.29% | 0.51% |
| wall60 | 15.07% → 0.04% | 237 → 207 | 49.2% → 0.1% | 0.14% → 0.54% | 0.87% |
| wall150 | 0.40% → 0.00% | 223 → 209 | 1.5% → 0.0% | 0.58% → 0.72% | 1.09% |
| wall35_l | 0.40% → 0.00% | 224 → 176 | 3.7% → 0.0% | 0.12% → 0.32% | 0.91% |
| wall35_r | 8.61% → 0.01% | 235 → 196 | 42.7% → 0.0% | 0.13% → 0.62% | 0.70% |
| wall35_down | 5.68% → 0.00% | 232 → 187 | 35.8% → 0.0% | 0.10% → 0.64% | 0.76% |
| wall60_l | 14.56% → 0.00% | 235 → 199 | 45.0% → 0.0% | 0.18% → 0.58% | 1.18% |
| wall60_r | 12.60% → 0.04% | 236 → 200 | 47.1% → 0.1% | 0.30% → 0.86% | 0.94% |

**The blind review** (`art-critic`; 16 pairs, each view in both orders, the key kept outside the folder):
**after 14, before 2, tie 0**. Every view at 35 and 60 cm went to the new frames in both orders. The two
against are `wall150` in both orders: "the amber beam's bright core is hazier, the mottling soft and
low-contrast" (the new frame), "the brighter cream beam keeps clearly resolved mottling across the lit
patch" (the old). The reviewer called the three pairs 10–12 subtle and judged them on the grain in the
beam's core, not on brightness.

**In the tour's own views.** Sixteen of the 121 changed pictures on level 4, side by side
(`target/scratch/i2/tour_before.png`, `tour_after.png`): the flat white discs of `L4_0312_at`,
`L4_0368c_at`, `L4_0392c_at`, `L4_0419c_at` and `L4_0459c_at` are gone and the wallpaper's stains read
where they were; the wheelchair's seat in `L4_0504_crouch` keeps its red.

## The findings

| Id | Kind | Thing | View and camera | Pictures | Severity | Confirmed by |
|---|---|---|---|---|---|---|
| F1 | flicker | a potted plant's thin leaves under the beam: 17 px (blob 4) where the I1 tour has none | `L4_0386_right:-8.0000,1.6200,5.6400,-4.36332,0.00000` (4242 L4) | `L4_0386_right.png`, `L4_0386_right_flicker.png` | 0 | the detector; me: the pixels sit on the leaves of a potted plant about 7 m away, in a dark room lit by the lamp. In that view the beam's middle meets the right-hand wall about 1.6 m ahead, so the lamp is at about 79%, and the detector's relative threshold (30% of the brightest render at the pixel, `sight::FLICKER_REL`) lets a few more leaf edges through. The control tour has 0 px there. The family of the I1 record's F1, "the count moves with the run as well as with the lamp" |

The other three counts that moved are under the flag or already the I1 record's own: `L4_0414_left` 8 → 7
and `L4_0415c_at` 6 → 7 (its F1 and F2), `L4_0458_right` 20 → 15 (flagged in both tours).

## Not faults

- **The 121 pictures that differ on level 4** are views with the lamp on whose beam's middle meets a
  surface within 2 m, and the sheets that hold them. That is the change.
- **The wall at 150 cm is 6% dimmer** (mean 223 → 209) and the blind reviewer preferred the brighter
  frame there, though the measured texture contrast is higher (0.58% → 0.72%). A shorter reach, tuned
  to that one cream wall, would leave the paler surfaces the fault was measured on (pale tile,
  concrete) clipped between 60 and 150 cm.

## For a person

- Whether a wall at arm's length should go on brightening as you come closer, as a lamp does, or hold
  the level of 2 m, as the eye adapts, is for a person. The rule is one number (`NEAR_REACH`).
- The rooms' own faults the I1 inspectors found (the flat teal ribbon, the wheelchair's seat, the
  mannequin) are unchanged by this and stay queued (`MILESTONES.md` 23, 28).

## What will be fixed and what will not

Nothing of the near field's own. F1 is thin leaves losing a sample between two renders a tenth of a
pixel apart, in a dark room, at 17 px; it is under the lamp's level, not a fight between faces. The
reach stays at 2 m for the reason in "Not faults".

## The tour again

Not run: nothing of the near field's own to fix. The next change that touches the lamp's light tours
again.

## Not checked

- The flagged pictures other than F1's (gaps, flicker, clip, coplanar): their rows are the same as the
  I1 tour's row for row, and its pictures are byte-identical on levels 1–3.
- The lamp in motion: the tour's views are stills. The easing (10 per second) and the snap are tested
  (`crates/game/tests/player.rs`); the ray's 5 cm steps move the wanted level in small steps inside
  2 m, which the easing turns into a ramp of about a tenth of a second.
- Paler surfaces than this wall: the rule holds the level of 2 m whatever the surface, but tile and
  concrete were not rendered at arm's length in this step.
- The Stairwell and the Loop, where the lamp is left as it is (their walls are not the level's):
  `crates/game/tests/modes_glue.rs` passes, not seen.
- A person's eyes.
