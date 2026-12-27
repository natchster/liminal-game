# Visual playtest: the facility's runs remade from photographs, seed 4242 level 7 and seed 7 level 6 (2026-12-27)

## The run

`cargo xtask playtest visual --no-build --seeds 4242 --levels 7 --out target/xtask/playtest/s8-4242-l7`
and
`cargo xtask playtest visual --no-build --seeds 7 --levels 6 --out target/xtask/playtest/s8-7-l6`
in a clean worktree whose working tree is `6114e5fe` (stage 7) plus the
stage-8 materials pass: the five surfaces of the facility's runs built from
CC0 photographs and procedural work at the old sizes and clamps — the
hall runs' duct face (`plant_galv.jpg` and the decayed
`plant_galv_rust.jpg`, 1024 x 256, ambientCG Metal037: the zinc's spangle
crystals across the face, a seamless 256 px tile laid four times across
with toroidal shifts and quarter turns, under the old painter's dull
clouds, white rust streaks, darker slip joints and corners, with rust chips
along the joints and stains running from them on the rusted one), the cable
tray's expanded-metal strands (`plant_mesh.jpg`, 1024 x 256, Metal039 cut
to a strip: the photograph is the strands' colour only, the 50 x 25 mm
diamond lattice cut out of its alpha and the old dust and rust specks drawn
in the engine by `photo::plant_mesh_tex` from the same SplitMix64 stream)
and the Electrical Station's grey enamel boxes (`station_enamel.jpg` and
`station_enamel_worn.jpg`, 256 x 256, Metal031: smooth steel under the old
mottle, dust toward the top and darker edges, with edge and corner chips
and rust runs on the worn one) — built by `assets/src/textures/build.py`
and decoded once by `crates/game/src/visuals/photo.rs`
(`photo::plant_galv_tex`, `plant_mesh_tex`, `station_enamel_tex`), each
graded to the mean colour of the canvas it replaces (within 0.05 sRGB level
at build time: duct (120.68, 122.36, 118.75), rusted duct (120.56, 122.03,
118.32), tray strands (123.25, 125.19, 121.16), enamel (98.67, 101.91,
96.85), worn enamel (98.69, 101.33, 95.98)). The three canvas painters are
removed; their draws ran on `canvas_tex`'s own painter stream, so no level
or native draw moved; no fixture names these textures; no solid, prop or
lamp moved, and the runs' other parts (the plant's steel struts and tray
steel, the station's galvanised steel, sheathing and black cable) are
unchanged flat colours. Seed 4242 level 7 carries 76 station wall runs
(along its Electrical Station's brick corridors: ladder trays on brackets,
banks of conduits, pull boxes and switches) and 2 hall runs; seed 7 level 6
carries 2 hall runs (the duct and the cable tray hung mid-bay in its hall).
Every stand was rendered
for the detectors; 180 views a floor for the eyes. The tour ran in 249 s
for seed 4242 level 7 and 147 s for seed 7 level 6.

| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |
|---|---|---|---|---|---|---|---|---|---|---|
| 4242 | 7 | 19702 of 19701 (181 for the eyes) | 166 | 70 | 15 | 13 | 2 | 1 | 16 | 57 / 835 |
| 7 | 6 | 11544 of 11544 (180 for the eyes) | 67 | 43 | 5 | 11 | 5 | 0 | 26 | 66 / 686 |

Seed 4242 level 7's `findings.tsv` is byte-identical to the stage-7 tour of
the same floor (`2026-12-27-barricades.md`: 19702 views, 166 background, 70
gaps, 15 flicker, 13 clip, 2 body, 1 door, 16 plain, 57 / 835 coplanar;
md5 1306da922ecea0cb981d8afd5eae1722), so the materials change moved no
flagged finding there; one view changed under the threshold (`L7_0205_right`
at (38.8, 1.62, -78.78): gap pixels 5 to 4, background 14 to 13, neither
flagged at 12 px). Seed 7 level 6 has no line-for-line baseline: its last
whole-floor tour was `2026-11-18-drops.md` (F7: 11403 views, 553
background, 380 gaps, 9 flicker, 11 clip, 5 body, 31 plain, 59 / 579
coplanar), months and a renderer swap away, and the 2026-11-21 run tours
were of areas (`2026-11-21-hall-runs.md` on seed 4242 and 303 level 5;
`2026-11-21-station-vault-runs.md` on 4242 level 7's Station corridors
(-92,-60 to -50,-4): 2004 views, 0 background, 0 gaps, 2 flicker, 5 clip, 0
body, 0 plain, 3 / 98 coplanar, its alike pairs the runs' own parts). No
flagged finding on either floor names a plant run, its duct or cable tray,
or a station box; the deep floors' known families stand as before.

## The findings

| Id | Kind | The thing | Seen in (camera) | Severity | Confirmed by | Status |
|---|---|---|---|---|---|---|
| — | none | No materials-round fault in the sheets: the deep floors' concrete, brick, painted lining, ceiling tiles and carpet and the facility's duct faces, cable-tray strands and enamel boxes read cleanly; no banding, repeated spangle crystal, repeat across the duct face, seam or tiling artefact appeared in the contact sheets (`target/xtask/playtest/s8-4242-l7/s4242/L7/sheet_all_01.png` to `sheet_all_04.png`, `sheet_things_01.png`, `sheet_things_02.png`, `target/xtask/playtest/s8-7-l6/s7/L6/sheet_all_01.png` to `sheet_all_04.png`, `sheet_things_01.png`, `sheet_things_02.png`) | — | — | the record's sheets and the detector counts above | none needed |

## Not faults

- **Seed 4242 level 7's gaps (70), flicker (15), clip (13), body (2), door
  (1), plain (16) and coplanar (57 / 835)**: the deep floors' known geometry
  and prop families (the payphone, locker, filing cabinet, CRT television,
  broken lift, vending machine, suitcase and graffiti self-contacts; the
  level's own wall and floor contacts), byte-identical to the stage-7 tour's
  findings; none names a station run or a hall run.
- **Seed 7 level 6's gaps (43), flicker (5), clip (11), body (5), plain
  (26) and coplanar (66 / 686), with zero doors**: the deep floors' known
  kinds — the cardboard stacks (body and clip), the payphone, filing
  cabinet, CRT television and locker (clip), the vending machine and the
  level's own boxes (plain), the potted plant, book stack, cabinet doors,
  exit door leaf and frame, broken elevator and graffiti (coplanar); the
  level's wall and floor pairs. None names a plant run, its duct, its cable
  tray or a station box.
- **The gaps and flicker sheets of seed 4242 level 7**: the same flagged
  views as the stage-7 tour (`2026-12-27-barricades.md`), its findings file
  unchanged.

## For a person

Whether the photographed zinc spangle of the hall runs' ducts, the
Metal039 strands showing behind the engine cut diamond lattice of the
cable trays and the smooth grey-green of the Electrical Station's enamel
boxes read as real galvanised steel and painted metal under the halls' and
corridors' lamps, and whether the rust chips along the duct joints and the
worn boxes' edge chips and rust runs look right, is for people; no one has
played with these surfaces yet. The look anchors and set medians hold
(`cargo xtask shots`).

## What will be fixed and what will not

Nothing found in this round. The facility's five run surfaces stand as
implemented (`assets/src/textures/build.py`,
`crates/game/src/visuals/photo.rs`, `crates/game/src/world/plant_runs.rs`,
`crates/game/src/world/station_runs.rs`). The flat-colour steel of the
runs' other parts (the plant's steel struts and tray steel and its PVC, the
station's galvanised steel, sheathing and black cable) and the vault runs'
painted legends (`steel_paint`) are left for a later stage
(`../room-material-remake.md`, What is open).

## The tour again

Not run after this record: nothing was changed after the tour.

## Not checked

Other floors with runs were not toured whole this round (seed 4242 level 5
carries 5 hall runs, seed 7 level 13 carries 15 hall runs and 11 station
runs, and the other floors carry more); the runs were also checked by headless cameras on seed 4242 level 5
(six shots of the hall duct and the cable tray) and seed 4242 level 7 (six
shots along the Station's corridors and four close-ups of the enamel boxes
and the ladder tray), and the six goldens that changed were looked at
(`4242_L13_service_tunnels`, `4242_L7_living_quarters`,
`4242_L7_service_tunnels`, `4242_L7_storage_hall`, `7_L6_spawn`,
`7_L6_storage_hall`: mean 0.0004 to 0.0035, p99 0.078 to 0.146, max 6 to
12 levels, the diffs on the ducts, trays and enamel boxes); the eyes' 180
views a floor were read in the contact sheets named above, not sent to an
independent inspector; nothing was seen in motion.
