# The wear of the rooms' surfaces, 2026-12-26: a triage at four grime levels, before and after

**The run.** Not the tour's detectors (gaps, flicker, clip, plain,
coplanar) but a triage of one thing: whether the surfaces wear as a real
room does. Eleven places on the rooms' floors, each shot at the wall, at
the floor and at the ceiling from its zone view (`--dump-level --views
--shots-at`, 640×400, as a player sees it, the flashlight lit where the
place is dark), once at the level's natural grime and then with every
region forced to grime 0, 1, 2 and 3 (`--flags grime=N`, added for this:
the regions keep their own light, so the surfaces are compared under the
same lamps). The sheets are five rows (natural, 0, 1, 2, 3) by three
columns; read by MiniMax-M4 at low effort with eight fixed questions (Q1
one surface aging or a brightness slider, and when a new kind of mark
appears; Q2 dirt at the floor line, marks without a cause; Q3 recesses
dirty first; Q4 rims or ellipses; Q5 repetition; Q6 failure at the ruined
level, crushed or blown; Q7 is the kept level kept, the aged another
kind; Q8 a real old building or a dirty texture, and the one thing most
responsible). Commit `3e20658d` (the materials remake's stage 4, the
surfaces as the materials pass left them) for the *before*; the wear
commit for the *after*. The sheets and the answers are under
`target/scratch/wear/` (`tri/` the before, `tri5/` and `tri/mcode_final`
the after, `review/` the pairs): working files, not kept.

| Place | Seed, level | Zone | Natural grime | Surfaces |
|---|---|---|---|---|
| `lobby_living_g2` | 4242, 4 | living quarters | 2 | wallpaper, carpet, tiled ceiling |
| `lobby_empty_g0` | 4242, 4 | empty | 0 | wallpaper, carpet, tiled ceiling |
| `office_g0` | 4242, 7 | office wing | 0 | the Station's brick, concrete floor, slab |
| `office_dark_g2` | 4242, 7 | office wing (dark) | 2 | drywall, carpet tiles, tiles (by the lamp) |
| `living_g0` | 4242, 7 | living quarters | 0 | wallpaper, carpet, tiles |
| `tunnels_g0` | 4242, 7 | service tunnels | 0 | concrete walls and floor, slab |
| `storage_g0` | 4242, 7 | storage hall | 0 | two-tone concrete, concrete floor, slab |
| `showroom_g0` | 4242, 10 | showroom | 0 | drywall, concrete floor, slab |
| `pool_g0` | 4242, 7 | pool hall | 0 | glazed tile, plaster ceiling |
| `play_g0` | 4242, 7 | play area | 0 | wallpaper, carpet, tiles |
| `atrium_moss` | 4242, 7 | overgrown atrium | 3 (moss) | moss wallpaper, moss carpet and ceiling |

A second instrument, since the zone views stand 3–6 m from their walls:
four Lobby walls from 1.6 m with the flashlight lit (the tour's `at` views
of seed 4242 level 4), at grime 0..3; and the 40 room textures and the
Lobby's as contact sheets, four levels side by side.

## The findings, before

Read on the 40 textures as a sheet and on the eleven places' frames;
every severity is the readers' and mine together.

| Id | Kind | The thing | Where | Severity |
|---|---|---|---|---|
| W1 | one surface | The four levels were a brightness ramp: the same soft blobs darker, and the base's mottling re-rolled at every level (another seed per grime), so the four were four walls, not one aging. "Stain layouts change between levels and read as overlay swaps" (every reader, every place) | all 40 textures; all places, Q1 | 3 |
| W2 | the foot | No damp band, splash zone or tide line above the skirting on any wall at any level (Q2, every place); the drywall's and the paint's drips hung from the top edge of the texture and stopped a third of the way down: a run from nowhere, the lower two thirds clean at the ruined level | drywall, paint, concrete walls; the Lobby's paper | 3 |
| W3 | recesses | Grime fell on tiles and grout alike, on bricks and mortar alike; the joints, tie holes and the skirting's top edge never darkened first (Q3) | tile, brick, concrete, the ceiling grid | 2 |
| W4 | stains | Soft ellipses with no rim, no origin, no direction; on the ceilings ghost circles and one pale swirl repeated at every level (Q4) | floors, ceilings, the carpet | 3 |
| W5 | failure | At the ruined level nothing had failed: no flaked paint, no crack grown from a cause, no tear, no backing through the pile; only darker (Q6) | all kinds | 2 |
| W6 | crushed | The office carpet tiles and the floor concrete at the ruined level crushed toward black, the pile and the pores gone (the albedo's darkening and the light's failing together) | `floor_office_3`, `floor_concrete_3`; storage, office | 3 |
| W7 | repetition | The drywall's repeat was 3.1 m up and the Showroom's drywall walls run to a 4.4–4.9 m slab: a faint band and a skirting again at two thirds of their height | `4242_L10_showroom` | 2 |
| W8 | kept | Grime 0 already mottled and stained: the kept level did not read as kept, the aged as another kind (Q7) | most places | 2 |

Severity sum 127 over the eleven sheets, 16 findings at 3.

## Not faults

The pale ellipse on a dark floor was the flashlight's pool (the lamp lit
in dark regions); the black rectangle in a tiled ceiling is a missing tile,
meant since R5; the floor changing along a straight line from one carpet to
another is a region's boundary (two surfaces), not wear. The readers were
told so for the *after*.

## What was made of it

The research ([`../../wear.md`](../../wear.md)) named the rules: every
mark has a cause, a path and a stop; dirt is a deposit, not a tint; water
from the ground dries at a tide mark with salt under it; water from above
dries at its rim (the coffee ring); paint and paper fail from the foot and
the joints; a carpet wears in its pile's direction as much as its colour;
recesses hold dirt and handled edges lose it; one surface, one history.
What was done (`../plan/STYLE.md` M5):

- **One surface aging in place** (W1): every kind's base from one fixed
  stream, the same at every level, and its wear from another whose marks are
  laid in a fixed order and number, so a dirtier level holds every mark of
  the cleaner one (`assets/src/textures/wear.py`; the Lobby's paper in
  `make_wallpaper`, its carpet and the ceiling tiles in `build.py`).
- **The foot** (W2): a damp band from the floor fading upward, a ragged
  tide line with a salt bloom in the pores under it (concrete, plaster,
  the paper), and runs from a cause (a board seam, a tie hole, the ceiling
  line), never from an edge; the drywall's and the paint's repeat is 5 m
  up, taller than any room's wall (W7).
- **Recesses first** (W3): the seams, tie holes, grout (under the tiles'
  lower edges), mortar and the skirting's top edge dirty from the aged
  level, before the faces.
- **Stains with rims** (W4): a lobed outline, the rim darkest where the
  last water dried, older rims inside, a drip point on the ceilings.
- **Failure at the ruined level** (W5): paint flaked to paler plaster
  above the tide and along a seam, a concrete skin spalled to its
  aggregate, a branched crack from a joint or a hole, the paper torn along
  its seams and at its foot with its backing and the lifted edge's shadow,
  the carpet worn through to its backing, a burn, a missing ceiling tile
  and holes, a tile cracked and a corner chipped.
- **Not crushed** (W6): the dirty and ruined levels keep three quarters and
  65% of the old canvas's darkening of the albedo (`wear.KEEP`), the place's
  light failing with its grime as before, a film of years over the marks
  (`film`), so the pile and the pores stay readable; at half and 40% the
  deep floors (L13 maintenance, spawn) read renovated: the second look.
- **Kept is kept** (W8): the clean level has its seams and a scuff and no
  stain; the aged adds yellowing, dust and the first stain with its rim.

## The triage again

The same eleven sheets, the same questions, the same reader.

- On the textures and from near (1.6 m, the lamp lit): the Lobby's four
  walls read as one wall getting dirtier in three of four places ("clean →
  faint mottling → seam/run → ring, run and tear"; "column 2 reads
  ruined"); the skirting's sequence "one of the more convincing"; the tide
  line visible at the dirty and ruined levels in the texture and at the
  foot brightened.
- From the zone views (3–6 m, 640×400): little moved. Severity sum 118
  (from 127), 14 at 3 (from 16); four places fewer findings, two more. Q8
  still "a dirty texture" on ten of eleven. The readers' standing
  reasons: the darkening (the albedo's and the light's) dominates at that
  distance and that size; the foot's band and line are under the frame's
  resolution; the rims are soft; the torn paper a chip; the carpet's pile
  patches read as stains. The zone views are the wrong instrument for a
  surface's wear: a wall 4 m away is 150 px tall in a 640×400 frame, and a
  3 cm tide line is a pixel.

| Id | After | What is left |
|---|---|---|
| W1 | partly | the base and the marks stay in place; at the zone views the levels still read as a brightness slider (the albedo still darkens, by half; the light by design) |
| W2 | in the textures and near | the band and the line are drawn and seen at 1.6 m; from 4 m they are a pixel |
| W3 | yes, near | the grid, grout and seams darken first; at the zone views "the ceiling grid darkens much faster than the faces" was read as an overlay (lobby_empty) |
| W4 | partly | rims are there but soft at a distance; the ceiling's rings "too clean and concentric" (one reader) |
| W5 | yes | flakes, spalls, tears, the backing, a missing tile: read at the ruined level near ("a ring stain, vertical run, and torn-paper patch"); the torn patch "a hard-edged slab or sticker" |
| W6 | yes | nothing crushed at the ruined level in the after sheets; the albedo keeps three quarters and 65% of the old darkening (half and 40% read renovated) |
| W7 | yes | no band or skirting mid-wall in `4242_L10_showroom` |
| W8 | partly | the kept level cleaner; "the wall mottling is already slightly noisy", "the ceiling at grime 0 already speckled" (the photographed tile faces) |

## For a person

Whether the ruined rooms now read as rotted rather than as dim, and the
kept ones as kept rather than as new, walking through a floor with the
flashlight; whether the salt bloom under a tide line is too white on the
concrete (a reader did not flag it; it is the strongest mark the research
asked for); whether the Lobby's torn paper reads as paper at all, or
should be left to the props.

## Not checked

The Building's floors (1–3), the facility's and the pools' photographed
surfaces (not the rooms'), the props' wear (P4), the Station's brick
(the other session's; a reader found "a pale wavy scuff that ignores the
brick pattern" on an office wall at `4242_L7_office_wing`: its
efflorescence, F11, not this work's). No blind A/B pairs were made: the
change is a surfaces' remaking like the materials pass, and its verdict
is the near views' until people play it.
