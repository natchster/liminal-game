# Visual playtest: the Station's and a vault's runs, seed 4242 levels 7 and 12 (2026-11-21)

## The run

`cargo xtask playtest visual --seeds 4242 --levels L --area x0,z0,x1,z1 --no-build` with the
facility's F11 (3) (`docs/plan/FACILITY.md`: the Electrical Station's runs along its walls,
`world::station_runs`; a vault's pipe run under its springing, `world::vault_runs`), each area
against the same tour before F11 (3) (F11 (2)'s build).

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| 4242 L7, the Station's corridors (-92,-60 to -50,-4), before | 2004 of 2004; 180 | 0 | 0 | 2 | 5 | 0 | 0 | 3 / 20 |
| 4242 L7, the same, after | 2004 of 2004; 180 | 0 | 0 | 2 | 5 | 0 | 0 | 3 / 98 |
| 4242 L12, a vault (0,-44 to 56,-28), before | 603 of 603; 177 | 0 | 0 | 0 | 0 | 0 | 3 | 5 / 2 |
| 4242 L12, the same, after | 603 of 603; 177 | 0 | 0 | 0 | 0 | 0 | 3 | 6 / 56 |

## What it found

- **F1, one pair on the vault's main** (0.013 m², one view, `L12_0095_right`): the 6 in main
  and a mapped band on it (a legend or a rust bloom) listed as one face. Rendered from close
  (`--shots-at` at the point, from below and beside) nothing fights; the band stands 3.8 mm off
  the main now (`BAND_OFF`, more on a big pipe: a band's flat facets come nearer a big pipe's),
  and the pair is still listed, so it is left as a flag not reproduced.

## Not faults

- The flicker (a door's edge in a brick wall), the clip (a payphone's parts in its wall) and the
  coplanar pairs of a wheelchair, a robot vacuum, cardboard stacks and chairs are the floors'
  own, the same before.
- The pairs listed and not flagged are the runs' parts of one material meeting (conduits in
  their couplings, a tray's pieces, a bank's posts and arms), as meant.

## What the reviews found before the tours

- The Station: the placement question (first round) read a tray or a bank stopping where its
  wall stops as cut off; runs now go on across side openings, trays run wall to wall, banks end
  in pull boxes; the blind review then saw a bank of five bent into a pier (a bank is never
  taller than its box now).
- The vault: the blind review and the placement question read a reversed legend upside down
  (a band turned end for end); each legend is painted upright on both its sides now, its arrow
  before or after its words. The placement question read pipes over a papered wall as two
  stories; a run keeps to a side the moss has not papered, else none.

## Again, with the Station's brick photographed and the pipes' dust (F11 (4))

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| 4242 L7, the Station's corridors, F11 (4) | 2004 of 2004; 180 | 0 | 0 | 2 | 5 | 0 | 0 | 3 / 98 |

Nothing new: a texture moves no edge. The blind reviews' findings (a grey plinth on a pier seen
head-on, a streak and a dark line repeating every 1.5 m) were the brick's picture, fixed in it.

## A dry drop's rails, after the code review (seed 7, level 6, -78,-62 to -58,-46)

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| F11 (4) | 180 of 180; 180 | 24 | 0 | 0 | 0 | 0 | 0 | 3 / 26 |
| rust kept to its rails, corner posts once | 180 of 180; 180 | 24 | 0 | 0 | 0 | 0 | 0 | 2 / 20 |

The pair gone was two rust sleeves meeting at a corner (each centred on its post, one past its
rail's end); the two left are a book stack's own, as before. The six alike pairs gone were each
corner's post laid twice.

## A floor named for the pit halls (F12), seed 7, level 21 whole

| Tour | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|
| a halls floor (before F12) | 20241 of 20241; 180 | 216 | 146 | 66 | 16 | 7 | 31 | 45 / 1224 |
| named for the pit halls | 23631 of 23631; 180 | 1017 | 821 | 37 | 12 | 2 | 39 | 59 / 893 |

The gaps: 604 of the 821 stand in the pit halls, each a thin band at eye height far across the
tanks, where the sight line runs past the far plane (the camera's far plane is the fog's reach).
Rendered (`--shots-at "a:-86.36,1.62,-52,-2.79,0"`), it is the fog's colour with the columns
dark against it: the floor's depth, not a hole. The rest of the columns' flags are the floors'
own kinds (barricades, a robot vacuum, book stacks).
