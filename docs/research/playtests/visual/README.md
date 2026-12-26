# Visual playtests

What the visual playtest (`docs/engineering/VISUAL_PLAYTEST.md`; the `visual-playtest`
skill) found, one file a playtest: `YYYY-MM-DD-<scope>.md`, the scope a
few words (`building-1-3`, `stair-halls-area`, `rooms-pool`). The play
sessions with people are a folder up (`docs/research/playtests/`, from their
`TEMPLATE.md`); these are the machine's tours and what was made of them.

A record holds, in this order:

1. **The run**: the command (seeds, levels, area, budget), the commit, and
   the table from the report, its coverage with it (views detected, for the
   eyes, of all; `--quick` is not a record).
2. **The findings**, one row each: an id (F1, F2, …); the kind (gap,
   flicker, clip, body, plain, coplanar, or out of place for what the eye
   found); the thing (as the report names it); the view and its camera
   (`--shots-at` or `--tour-at`); the pictures looked at; the severity (3
   breaks the illusion at a glance, 2 noticed when looking, 1 only when
   hunting, 0 not a fault); who confirmed it (the detector, the
   `visual-inspector`, you, a person) and where you disagreed.
3. **Not faults**: each flag found false and what the detector mistook (a
   detector's false flag repeated is a detector to tune, against a known
   answer).
4. **For a person**: what is a question of taste or canon, not a fault
   (two docs that disagree, a look that may be meant).
5. **What will be fixed and what will not**, and why; where in the code.
6. **The tour again**: the same command after the fixes, the counts before
   and after, each finding gone or not, anything new; the commits.
7. **Not checked**: what the detectors cannot see on this scope.

| Date | Scope | Findings | Fixed |
|---|---|---|---|
| 2026-11-13 | [the Building, levels 1–3, seeds 4242 and 7](2026-11-13-building-1-3.md) | F1 door frames fight the piers; F2, F3's clip (withdrawn: the tour's body); F3, F4 the metalwork and the exit door flat; F5 the photographs at corners; F6 the rail posts; F7 the lamp posts walked through; F8 a flight's steps through its parapet | F1, F6, F8 (and the gaps detector); F4 tried, not preferred; F7, F4, F5 queued (`MILESTONES.md` 15–17) |
| 2026-11-15 | [the writing on the rooms' walls, levels 5, 7, 9, seed 4242](2026-11-15-rooms-writing.md) | none in the writing (three coplanar patches that do not fight); the rooms' own gaps and flicker found, not from it | queued (`MILESTONES.md` 23) |
| 2026-11-16 | [the assets (almond water, the battery), levels 5, 7, 12, seeds 4242 and 7](2026-11-16-assets.md) | none in the pickups; F1, the eye in a bottle on a filing cabinet, is the tour's body inside the cabinet (the rooms' body finding); the rooms' own gaps, flicker, clip; for a person: the brick, the flashlight at 35 cm, the wallpaper's shapes, edges bowing | queued (`MILESTONES.md` 23) |
| 2026-11-17 | [the doors: six areas of seeds 4242 and 7, one a kind of door](2026-11-17-doors.md) | F1-F3 coplanar faces in the exit door and its sign, F4 the broken lift's panel flickering on its frame, F5 its writing across the gap on the air; the inspector's own: the rooms' and the Building's faults, not the doors' | F1-F5 fixed; the rest kept, why in the record |
| 2026-11-17 | [the lamps of the facility, seed 7 level 6: a hall and a tunnel](2026-11-17-lamps.md) | F1 the jar lamp's guard fighting its glass; F2 its cast fitting plain | F1 fixed; F2 kept, why in the record |
| 2026-11-17 | [the Utility Halls remade, seed 7 level 6: the whole floor against its tour before](2026-11-17-utility-halls.md) | F1 the haunch tangent to its wall flickering; F2 the runs and bolts in flat paint; F3, F4 a haunch's open end and a coupling on a clamp coplanar; F5 the far runs' thin parts shimmering; F6 the haunch's photograph stretched round its arc; F7 haunches crossing at inside corners | F1-F4, F6, F7 fixed; F5 kept, why in the record |
| 2026-11-17 | [the Habitable Zone remade, seed 4242 level 5: the whole floor against its tour before](2026-11-17-habitable-zone.md) | F1 a neighbouring zone's wall fighting the hall's, the floor's own, more visible on paler paint | F1 kept for `MILESTONES.md` 23; nothing of F6's own |
| 2026-11-18 | [drops in the halls, seed 7 levels 6 and 13, 4242 level 13: each floor against its tour before](2026-11-18-drops.md) | F1 the catwalk's stringers fighting its deck; F2 the grating shimmering from afar; F3 a rail run into a pier at a drop's corner | F1-F3 fixed; the railing's wear to F11 |
| 2026-11-18 | [the vaults, seed 7 and 4242 level 12: each floor against its tour before](2026-11-18-vaults.md) | nothing of F8's own: in the vaults no flicker, two gaps, kinds the floors had | none needed |
| 2026-11-18 | [the pit halls, seed 7 and 4242 level 13: each floor against its tour before](2026-11-18-pit-halls.md) | F1 the pit hall with no walls (its far end's lit openings); F2 the void over a low wall past a taller one's end (every floor); F3 flicker in 4242's pit hall | F1, F2 fixed (F2 on every floor), F3 gone with F1 |
| 2026-11-19 | [the Building's windows made real and its doors solid, levels 1–3, seeds 4242 and 7: the draft and the change](2026-11-19-windows-doors.md) | F1 every cell's open leaf walked through (the new door check); F2 the far rooms fighting the mass; F3 far grilles and lit bars shimmering; F4–F7 lines, marks and signs before windows, blank faces over booths and along flights; F8 a room twice in a column, F9 patterned glass blurred close up | F1, F2, F4–F8 fixed; F3 the far grilles taken out, the lit bars kept; F9 for a person |

| 2026-11-19 | [the blast doors, four areas of seeds 4242 and 303: two shut, two open, against the tours before](2026-11-19-blast-doors.md) | F1 the leaf's seal 2 mm off its back; F2 its bare steel, rubber and rust plain; F3 its maker's plate 2 mm off the leaf's face | F1-F3 fixed |
| 2026-11-20 | [the pipes' legends and the steel's rust, seeds 4242 and 7 levels 6 and 13: two areas against their tours before](2026-11-20-pipe-marks.md) | nothing of F11's own in the tours; the blind review's F1 dark flecks at the pipes' outlines (a rust sleeve's dark flakes seen edge-on), F2 a rail joint's rust like a stamp | F1 flakes pale and pits on the underside; F2 its rust ragged |
| 2026-11-21 | [the halls' runs, two whole halls of seeds 4242 and 303 level 5, against their tours before](2026-11-21-hall-runs.md) | F1 the duct's underside in one face with its trapezes' tops | F1 the trapezes 3 mm under it |
| 2026-11-21 | [the Station's and a vault's runs, seed 4242 levels 7 and 12, against their tours before](2026-11-21-station-vault-runs.md) | F1 one pair on the vault's main, not reproduced | none needed (the band 3.8 mm off a 6 in pipe) |
| 2026-11-21 | [the deep floors whole, seeds 4242, 7, 303, levels 9, 13, 21 (F14)](2026-11-21-deep-floors.md) | F1 the far plane a glowing slot at a dark hall's end; F2 props clipped by the eye (the body passes through props); F3 walls fighting in one plane; F4 a blind's moiré | F1 the background's fog the light's where views end; F2-F4 the rooms', left |
| 2026-11-25 | [the rooms' plain things made surfaces, seed 4242, levels 7 and 21 (P9)](2026-11-25-painted-steel.md) | the plain flags 157 to 35 on L21, 18 to 13 on L7; the metal reads as painted, the cardboard as board; nothing new of any other kind | a blind review of the paint, and people's eyes |
| 2026-11-23 | [the bays' floors whole, seeds 4242, 7, 303, levels 9, 13, 21, against F14's own; then 16, 19, 22, 17, 11, 14](2026-11-23-bays.md) | nothing of the bays' own on sixteen floors of five seeds: no gap at a rim, no flicker on a rail or flight; the glowing slot gone (F14's fix), the payphone's clips mostly stopped by the furniture; what remains the rooms' older families | the rail's air-end beside a ring column not reproduced |
| 2026-12-05 | [the lamp in a hand, seed 4242, levels 1–4, against the parent build's tour](2026-12-05-lamp-in-a-hand.md) | F1, F2 flicker of 8 and 6 px, under the flag, in the hand's full tour only; the inspectors' own: the Building's surfaces at 35 cm and from afar, the rooms' plain things on level 4 | none needed; the floors' faults queued (`MILESTONES.md` 23, 28) |
| 2026-12-08 | [the lamp's near field, seed 4242, levels 1–4, against the I1 tour](2026-12-08-near-field.md) | F1 flicker of 17 px on a potted plant's leaves in a lamp-lit room (0 px with the reach at zero); three more flicker counts moved by a pixel or two, all under the flag or the I1 record's own | none needed; the cost at 150 cm recorded |
| 2026-12-13 | [the Building, levels 1–3, seed 4242: the mcode critic's record round](2026-12-13-building-mcode.md) | F1 the landing doors' flat enamel, F2 the number plates pasted (no contact shadow), F3 the lightless lamp post (24,564 px of one RGB), F4 the arm's-length blur (X17 same day, corners still soft), F5 the far walls' blotch lattice, F6 the flat handrail, F7 the teal door heads; every flicker flag false (lamp glass, lit windows, grilles); no gaps, clip, body or doors | nothing fixed (a record round): F1 the doors' track, F2/F3/F6/F7 16's family, F4/F5 17's family |
| 2026-12-25 | [the renderer swap, seed 4242 levels 1 and 4](2026-12-25-renderer-swap.md) | F1 residual edge flicker after FXAA: level 1 58 tagged views vs 30, level 4 17 vs 13–14; no gaps, clip, body, doors, plain or coplanar changes | accepted: the single-sampled deferred pipeline plus FXAA stands in for the old 4× MSAA; not revisited |
| 2026-12-25 | [the materials and reflections, seed 4242 levels 1, 4, 5 and seed 7 level 5](2026-12-25-legacy-materials.md) | none of the materials round: GGX specular, ambient sheen, micro relief, SSAO, screen-space reflections, anisotropic filtering, glazed poolroom tile and Phong pool water; level 1 flicker 30 (was 58), level 4 flicker 14 (was 17) with every other count the same, seed 7 level 5's door/body/clip its own older geometry | none needed; the sheets' pool tile and water read cleanly; a person's eye pending |
| 2026-12-26 | [the rooms' surfaces remade from photographs, seed 4242 levels 4 and 5 and seed 7 level 5](2026-12-26-room-surfaces.md) | none of the materials round: drywall, paint, concrete, brick, tile, concrete and office carpet floors, slab and plaster ceilings from CC0 photographs with procedural work; every detector count identical to the 2026-12-25 tour on all three floors (level 4 50/14/14/1/3, level 5 48/18/6/7, seed 7 level 5 40/13/18/2/1/15) | none needed; the surfaces' goldens re-accepted; look anchors hold; a person's eye pending |
| 2026-12-26 | [the lobby carpet, acoustic ceiling tiles and wallpaper paper, seed 4242 levels 4 and 5 and seed 7 level 5](2026-12-26-lobby-surfaces.md) | none of the materials round: the lobby carpet and acoustic ceilings from photographs under procedural wear, every wallpaper over the photographic woodchip paper; counts identical to the stage-1 tour except two views crossing the 12 px detector threshold (level 4 flicker 14→13, level 5 gaps 48→49); seed 7 level 5 identical (40/13/18/2/1/15) | none needed; 51 goldens re-accepted; look anchors hold; a person's eye pending |
