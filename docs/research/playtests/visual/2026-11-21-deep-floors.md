# Visual playtest: the deep floors whole, seeds 4242, 7, 303, levels 9, 13, 21 (2026-11-21)

## The run

`cargo xtask playtest visual --seeds 4242,7,303 --levels 9,13,21 --no-build` (F14, the facility's
review: every floor whole, the facility's places among the rooms'; level 21 a floor named for the
pit halls, F12). Read by a fresh `visual-inspector` (its report's lines below, abridged).

| Seed | Level | Views (detected of all; eyes) | Background | Gaps | Flicker | Clip | Body | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|
| 4242 | 9 | 11313 of 11313; 180 | 347 | 283 | 9 | 15 | 3 | 18 | 42 / 294 |
| 4242 | 13 | 17082 of 17082; 180 | 965 | 866 | 17 | 20 | 3 | 89 | 54 / 599 |
| 4242 | 21 | 20919 of 20919; 180 | 2312 | 2186 | 53 | 13 | 2 | 278 | 48 / 610 |
| 7 | 9 | 16851 of 16851; 180 | 370 | 308 | 47 | 13 | 4 | 21 | 51 / 943 |
| 7 | 13 | 14574 of 14574; 180 | 826 | 684 | 63 | 13 | 3 | 22 | 54 / 720 |
| 7 | 21 | 23631 of 23631; 180 | 1017 | 821 | 36 | 12 | 2 | 39 | 59 / 893 |
| 303 | 9 | 14880 of 14880; 180 | 249 | 151 | 50 | 12 | 3 | 29 | 63 / 427 |
| 303 | 13 | 23253 of 23253; 180 | 645 | 554 | 18 | 13 | 3 | 8 | 59 / 1302 |
| 303 | 21 | 19167 of 19167; 180 | 284 | 215 | 22 | 10 | 3 | 135 | 53 / 723 |

## What it found

- **F1, the end of the drawn view as a glowing slot** (the gaps, severity 2 in dark halls): every
  gap flagged is the far plane at the end of a long sight line, never a hole (a far doorway half
  past the detector's 40 m and half within it). In a lit pit hall it reads as haze; at the end
  of a dark hall it was a flat cream slot with hard edges, far brighter than the dark round it:
  the background's fog was the light map's under the camera, so a lamp over you laid lit fog at
  the end of a dark hall. **Fixed**: the background's fog is now the darker of the light where
  the views end (the light map at the far plane's reach across the view,
  `light_where_views_end`) and the light where you stand. Blind, two rounds (fresh
  `art-critic`s, the inspector's nine cameras, both orders): the far light alone, after 5,
  before 2, tie 2 (the two: a lit hall far down a dark passage, its flat fill read as a
  backdrop); the darker of the two, after 5, before 0, tie 4 (the four unchanged).
- **F2, a payphone, filing cabinets, a CRT, lockers and cardboard stacks clipped by the eye**
  (severity 3 for the payphone, on all nine floors): the body collides only with the walls'
  solids, never with props, so standing at a payphone puts the camera's near plane inside it and
  it vanishes. Not this work's (the rooms' core props); whether props should stop the body is a
  question for the developer.
- **F3, walls fighting in one plane** (severity 2-3): two wall pieces of different finishes in one
  plane (7 L13_0355, 303 L13_2339, 4242 L21_0888, L21_2280; smaller seams elsewhere), and a
  pillar's face split down its middle (4242 L21_0796). The rooms' walls, not the facility's: left
  for the rooms' own work.
- **F4, moiré on a window's blind** (4242 L9_1846-1847): the blind's pattern aliasing. The rooms'.

## Not faults

- The plain flags on 4242 L21 (278) and 303 L21 (135): every part of two furniture barricades
  counted (drawers, handles, slats); they read as piled furniture in the dark.
- Flicker on far thin railings and on creatures' fine detail; the body flags (only the wall and the
  lamp's disc in the frame); the unlit flags (the broken lift's red strip, a vent's backing).
