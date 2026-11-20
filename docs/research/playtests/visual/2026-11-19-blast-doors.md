# Visual playtest: the blast doors, four areas of seeds 4242 and 303 (2026-11-19)

## The run

`cargo xtask playtest visual --seeds S --levels L --area x0,z0,x1,z1 --budget 120 --no-build`
with the facility's F10 (`docs/plan/FACILITY.md`: the blast door, `core_props::blast_door`),
four areas round a door each: two shut and two open, in a Habitable Zone hall, a vault
and the Electrical Station's brick; the first two against the same tour of the floor
before F10 (`1718a5b` built as it was).

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| 4242 L9, a hall's shut door, before F10 | 66 of 66; 66 | 7 | 7 | 0 | 0 | 0 | 0 | 0 / 1 |
| 4242 L9, a hall's shut door, first | 54 of 54; 54 | 2 | 2 | 0 | 0 | 0 | 0 | 1 / 0 |
| 4242 L9, a hall's shut door, again | 54 of 54; 54 | 2 | 2 | 0 | 0 | 0 | 0 | 0 / 1 |
| 4242 L9, a vault's open door, before F10 | 228 of 228; 120 | 18 | 17 | 0 | 0 | 0 | 1 | 1 / 0 |
| 4242 L9, a vault's open door, first | 249 of 249; 117 | 11 | 10 | 0 | 0 | 0 | 7 | 1 / 1 |
| 4242 L9, a vault's open door, again | 249 of 249; 117 | 12 | 11 | 0 | 0 | 0 | 1 | 1 / 1 |
| 303 L7, brick, an open door, first | 207 of 207; 117 | 0 | 0 | 0 | 0 | 0 | 6 | 0 / 2 |
| 303 L7, brick, an open door, again | 207 of 207; 117 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 2 |
| 303 L7, brick, a shut door, first | 273 of 273; 117 | 0 | 0 | 0 | 0 | 0 | 5 | 3 / 3 |
| 303 L7, brick, a shut door, again | 273 of 273; 117 | 0 | 0 | 0 | 0 | 0 | 0 | 2 / 4 |

## What it found

- **F1, the leaf's seal 2 mm off its back**: the seal ring and the leaf's back read as
  one face. The seal is set 8 mm into the leaf and stands 8 mm proud of it.
- **F2, the bare steel, the rubber and the rust plain**: the rim, the levers, the sill
  and the pins in flat colour, the seal flat black, the block flat brown. Each has a
  surface painted from its palette now (steel mottled, scratched and freckled with
  rust; rubber dusty; rust flaking), on streams of their own.
- **F3, the maker's plate 2 mm off the leaf's face** (the second tour, the shut hall
  door; the rim's edge band was as near the leaf's edges): each is set into the leaf
  3-5 mm and stands as far proud.

## Not faults

- The gaps are the floors' own, at wall edges far down dark corridors: the same views
  had them before F10, more of them (7 and 17 where the doors' walls now stand across
  some of those sightlines: 2 and 11).
- The other coplanar and plain things are the floors' (two walls of the level, a pile
  on the floor, a robot vacuum's light, a plain block of the level's).

## For a person

- Whether a door in a dark room reads as lit by itself: its pale paint is the palest
  thing there (the placement playtest, round 2). Its paint was taken two shades down
  and grimed toward its edges; the light is the room's.
- Whether a door between an office's or a home's rooms and the facility reads as a
  strongroom's or a shelter's (the placement playtest's "could be"), or as pasted on.

## The tour again

Every finding fixed, the tours again on that build (the "again" rows, after the full
check widened the opening to 1.06 m and set the hinges' axis 14 cm out): no plain or
coplanar thing of the door's own (the vault's plain block and its robot vacuum's light are
the floor's; the brick shut door's two coplanar pairs are the level's walls and a pile on
the floor).

## The final set (2026-11-20)

A fresh blind review of that build found three of its four losses a door's bare wall in a
finished room, and the developer's answer took doors out of every seam with a finished
room (`docs/plan/FACILITY.md`, *No blast door at a finished room*): of the four doors
toured above only the brick open one still stands (303 L7), so the tours were made again
round four doors of the final set, two against the same floors before F10 (`9a45fe7`).

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| 303 L7, brick, an open door | 198 of 198; 120 | 0 | 0 | 0 | 0 | 0 | 0 | 0 / 2 |
| 4242 L13, a hall's shut door into the tunnels, before F10 | 276 of 276; 120 | 28 | 24 | 0 | 0 | 0 | 0 | 1 / 4 |
| 4242 L13, a hall's shut door into the tunnels | 276 of 276; 120 | 15 | 15 | 0 | 0 | 0 | 0 | 1 / 5 |
| 7 L9, a vault's shut door into the brick | 231 of 231; 117 | 0 | 0 | 0 | 0 | 0 | 0 | 1 / 3 |
| 7 L13, a hall's door into the pit halls, swung back 158°, before F10 | 174 of 174; 120 | 6 | 4 | 1 | 0 | 0 | 0 | 1 / 13 |
| 7 L13, a hall's door into the pit halls, swung back 158° | 192 of 192; 120 | 5 | 3 | 1 | 0 | 0 | 0 | 1 / 14 |

Nothing of the door's own: the gaps are the floors' at wall edges far down dark halls,
fewer than before F10 (the doors' walls stand across some of those sightlines); the
flicker is the pit hall's, before as after; the coplanar things are the level's walls
(seen from no stand) and a suitcase's two parts.
