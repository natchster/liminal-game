# Visual playtest: the Building's windows made real and its doors made solid, levels 1–3, seeds 4242 and 7 (2026-11-19)

## The run

`cargo xtask playtest visual --seeds 4242,7 --levels 1,2,3 --out target/xtask/playtest/<dir>`, every stand
detected (about 7,000 views a floor), 180 views a floor for the eyes. The change: the Well's windows real
openings (`world::facade`, `docs/plan/MEGASTRUCTURE.md`, the windows), the cells' leaves solid
(`docs/plan/DOORS.md` D7), and the tour's new *door* check (`game::debug::doors`,
`docs/plan/VISUAL_PLAYTEST.md` VP11). Two tours: the first on the change's draft (`windows-doors`), the second on
the change as it stands (`windows-doors-final`), uncommitted on `da3a045`.

The draft:

| Seed | Level | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 | 6,978 of 6,978; 180 | 324 | 0 | 352 | 0 | 0 | 0 | 227 | 175 / 990 |
| 4242 | 2 | 7,506 of 7,506; 180 | 1,249 | 0 | 148 | 18 | 0 | 0 | 275 | 78 / 462 |
| 4242 | 3 | 6,900 of 6,900; 180 | 1,373 | 0 | 26 | 7 | 0 | 0 | 2,168 | 144 / 413 |
| 7 | 1 | 7,080 of 7,080; 180 | 1,039 | 0 | 912 | 0 | 0 | 0 | 193 | 200 / 798 |
| 7 | 2 | 7,479 of 7,479; 180 | 1,290 | 0 | 74 | 15 | 0 | 0 | 319 | 83 / 452 |
| 7 | 3 | 7,389 of 7,389; 180 | 1,206 | 0 | 20 | 6 | 0 | 0 | 2,431 | 249 / 454 |

The change as it stands:

| Seed | Level | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 1 | 6,978 of 6,978; 180 | 324 | 0 | 16 | 0 | 0 | 0 | 227 | 175 / 1,037 |
| 4242 | 2 | 7,506 of 7,506; 180 | 1,249 | 0 | 74 | 18 | 0 | 0 | 275 | 78 / 462 |
| 4242 | 3 | 6,900 of 6,900; 180 | 1,373 | 0 | 2 | 7 | 0 | 0 | 2,168 | 144 / 413 |
| 7 | 1 | 7,080 of 7,080; 180 | 1,039 | 0 | 17 | 0 | 0 | 0 | 193 | 200 / 833 |
| 7 | 2 | 7,479 of 7,479; 180 | 1,290 | 0 | 44 | 15 | 0 | 0 | 319 | 83 / 452 |
| 7 | 3 | 7,389 of 7,389; 180 | 1,206 | 0 | 6 | 6 | 0 | 0 | 2,431 | 249 / 454 |

(The last record of these floors, `2026-11-13-building-1-3.md`, after its fixes: flicker 20 and 63 on the Well,
clip 18, 7, 15 and 6 on the Stair Halls and the Works.)

## The findings

| Id | Kind | Thing | View, camera | Severity | Found by | Fixed |
|---|---|---|---|---|---|---|
| F1 | door | A cell's hermetic leaf swung open into its cell (`buffer 0.29x2.06x1.23 #ffffff map`, `HermeticDoor__leaf`) stopped nothing: a body walked through it, the eye 8.8 cm into it; every cell of every floor (43 of 43 on seed 4242's three floors, from about 145 places a body can stand within reach of each). Turned shut from inside, it swept through where you stand to turn its wheel | `s4242 L1 --shots-at "cell:-25.0500,7.6200,-42.6500,2.35619,0.00000"` (the door check's camera on the change's code with the leaf's collision taken out); the developer's report | 3 | the developer; the door check (`game::debug::doors`, written for it: no stand of the tour was ever near an open leaf, which is no edge) | the leaf stops a body wherever it stands; swinging, it moves you aside 15 cm a frame at most, or waits (D7). The door check finds no door a body gets into on any floor of the two tours |
| F2 | flicker | The far windows' rooms (`room_*`, the interior quad) 4 mm before the drawn-back mass fought it for depth across the well: windows flickering by the hundred | the draft's `s4242 L1_0735_right:-14.0000,-7.3800,20.3600,-1.22173,0.00000` (2,964 px), 352 views on 4242 L1 and 912 on 7 L1 | 2 | flicker; the code review | the room 3 cm before the mass: 16 and 17 views, the worst 82 px |
| F3 | flicker | The distant grilles' rays and the lit windows' bars, a pixel or less, shimmering as the eye turns (aliasing, not a fight) | `s4242 L1_0490_at:0.8000,-10.3800,-3.6400,0.00000,0.00000` and its neighbours on the draft | 1 | flicker; me (the masks) | no grille across the void (its rays unreadable there); a lit tower window seen only across the void without its bars. What is left: the lit windows' bright bars, 12–82 px, kept |
| F4 | out of place | Washing lines ending in the air 12 cm before a window's glass (tied 2.15 m over a storey's line, the opening's head at 2.26) | found by the code review on the draft; `tests/facade.rs` could not see a line (longer than a sized part) | 2 | the code review | tied at 2.35 m, over the head; the test asks thin parts of any length (and fails with the old height) |
| F5 | out of place | Her marks and the secrets' signs placed on a face's middle, 0.9–1.6 m up: where a window is now | the code review | 2 | the code review | `over_window` in `mark_wall`: never on a window's opening or within 25 cm of it |
| F6 | out of place | A face over a lower block beside it (a booth) had no skin, and with the photograph's windows taken out it was a blank strip of panels up to the top | the code review (2 faces on 4242's Well, 7 on 1999's, up to 140 m of a face each) | 2 | the code review | skinned from the lower block's roof up, its mass drawn back from there |
| F7 | out of place | The panels along a flight blank (every window from 0.3 m under its foot to 2.6 m over its head shut) | the blind review's `well7_zone00` | 2 | the first blind review | only a window its steps would cross is shut (its floor where it meets the face, under the opening) |

**The inspector** (a fresh `visual-inspector`, the change's tour of seed 4242's Well, its sheets, its 16 flicker
views and about 40 views at full size, told nothing of the change): "the facades hold up well near and far:
panel joints, varied frames, curtains, grilles, a few lit windows". Its findings of the change's own:

| Id | Kind | Thing | View, camera | Severity | Found by | Fixed |
|---|---|---|---|---|---|---|
| F8 | out of place | Two windows one over the other with the same room behind their glass | `s4242 L1_0744_at:-6.0000,-5.8800,23.6400,-3.14159,0.00000` | 1 | the inspector | a window never has the room of the window under it (no draw) |
| F9 | out of place | The patterned glass of one photographed window (`interior.jpg`, three cells of eight) a coarse grey speckle, blurred close up | `s4242 L1_0380_right:-51.6400,-7.9800,-8.8000,0.34907,0.00000`, `L1_0778_left` | 2 | the inspector | kept: the panels' photographs hold 128 px a metre; a sharper source is for a person to choose |

Its other findings are the Building's own, open before this change: the photographs blurred at body distance
(the last record's F5, `docs/plan/MILESTONES.md` 17), the wall lamp a lit cube with no housing, the grey void
through the slots between the towers, the walks' soffits in the yard's cracked concrete, the cells' number plates
in flat paint (F4, `MILESTONES.md` 16). It found all 16 flicker flags false (hard edges of lit windows and lamps, a
pixel or two, no fight) and the coplanar flags it could see without a fight.

## Not faults

- **Coplanar on the Well** (175 and 200 flagged, both tours alike): the gallery doors' red crosses and tape 1 mm
  on their leaves' faces (`box 0.95x1.27x0.00 #7a2a22` with the leaf and its wheel), and slabs on parapets, as the
  doors' remake left them (`docs/plan/DOORS.md` D3). Nothing of the facade's (none labelled `facade` is flagged on
  any floor).
- **Clip on the Stair Halls and the Works** (18, 7, 15, 6, both tours): the lamp posts a body walks through, the
  last record's F7 (`docs/plan/MILESTONES.md` 15), unchanged.
- **Plain**: the counts of the draft and the change alike; the facade's frames and drips wear (`wear`), its rooms
  and reveal are photographs, its glass is `Patch::Glass`.

## The blind reviews

Four rounds, a fresh `art-critic` each, both orders, 15 cameras of the Well, its tower and the other floors'
towers (`tests/review/verdicts.jsonl`; `docs/plan/MEGASTRUCTURE.md`, the windows): after 6 / before 8 / tie 1,
then 4 / 8 / 3, then 13 / 1 / 1 with each round's reasons fixed, then (six cameras) 3 / 3. The new windows won
wherever the old facade was broken (a door over a window, the tower's flat mint quads) and close up; the
photographs won head-on at middle distance.

## For a person

- Whether the frames look made or painted on: head-on at middle distance the last reviewer took them for "a flat,
  clean colour with no wear", a game's, against a photograph's peeling paint (they wear by the shader's noise
  only; a picture of their own, a painted wood or a plastic photographed, would be the next step).
- The steep look straight up a narrow well (the figure's screen), where reveals and frames are seen edge-on.
- The column of the door's tower's lit windows, "game-like" to every reviewer, old and new alike.

## What will be fixed and what will not

F1–F8 are fixed in the change. The lit windows' bright bars (F3's rest) are kept: they are a window's bars against
its light, a pixel wide far off (the inspector found every such flag false). F9 is kept for a person. The coplanar crosses and the lamp posts are the doors' and the Building's own,
queued already.

## Not checked

Gaps further than 40 m and beyond the far plane; a fight thinner than a patch; coplanar faces of one material;
the light, by eye only; seeds other than 4242 and 7 (the booths' faces were found on 1999 by a count, not a tour).
