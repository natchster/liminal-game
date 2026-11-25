# Visual playtest: the rooms' plain things made surfaces, seed 4242, levels 7 and 21 (2026-11-25)

## The run

`cargo xtask playtest visual --seeds 4242 --levels 7,21` (P9, the painted
steel and corrugated kraft; read against the same floors as they were).
The plain detector flags a lit material with no map, no vertex colours
and no wear, when the mesh holds two parts in a thousand of a frame — it
measures projection, not occlusion, so a drawer box inside a closed
cabinet flags as plainly as a cabinet's face.

| Floor | Plain before | Plain after | Gaps | Flicker | Clip | Body |
|---|---|---|---|---|---|---|
| 4242 L7 (office) | 18 | 13 | 99 (the wall-edge family, unchanged) | 26 | 12 | 2 |
| 4242 L21 (pit halls) | 157 | 35 | 0 | 90 | 12 | 2 |

## What it found

- **The metal reads as painted, not plastic.** The cabinets' coat —
  brush, blotches, scratches, the grime at the foot, the drawer fronts'
  hand-smudge — reads at the game's light as aged office furniture
  (the eye's verdict on a close view); the boxes read as worn cardboard,
  the flute's ribs faint on the lit faces, the flap interiors dark with
  the flute's rows.
- **What remains flagged** is small: the barricade piles' thin wood
  battens and flaps, the drawers' label cards, and her camp's smallest
  things (a pencil, a match, a strap — each a few centimetres, most
  under the detector's own threshold), and the occluded drawer boxes of
  the cabinets standing in the barricade piles, which flag by projection
  though no eye reaches them until a drawer is pulled.
- **Nothing new**: no gap, no flicker, no clip that was not there before
  (L7's 99 gap views the wall-edge far-plane family, L21's 90 flicker
  the waterlines — both as they were).

## Performance

One canvas, one material a tint: the draw calls held at 1470 on the
tunnel view, the creature pack at 1.9/2.1 ms GPU against its budget of
8, the builds within budget, and the only bench failure left is the
creatures' own L1 step from before this work. The first pass had
painted a canvas per prop and paid for it (the creature pack stepped to
18.8 under load); the shared canvas and the material registry brought
it back.

## Verdict

The rooms' plain things are surfaces now, and the tour says so: 157 to
35 on the worst floor, 18 to 13 on the office. What is left wants a
blind review by a fresh reviewer, and people's eyes.
