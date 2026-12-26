# The work on the look

The plan behind [`../design/STYLE.md`](../design/STYLE.md), which says what the game looks like and why: the brief,
the analysis, milestones, progress. What is still open is queued in [`MILESTONES.md`](MILESTONES.md).

## The brief (2026-11-16): the noise taken out

GitHub issue #14, *Remove noise* (a maintainer's): "Change look & feel from noisy/grained to more photorealistic.
Do not change light level outside the environment lighting. Focus on visual feeling more photorealistically
abandoned than bad-camera-recording".

Read as: take out what makes the screen a bad camera's recording of the place (noise over it, a camera's colour
faults) and leave every light level as it was: the grade, the lens's falloff, the vignettes, the fades and
flashes, the nerve's darkening. Only the place's own lighting (the light map, its fixtures) may change how light
it is. The gate for the light: each frame's mean luminance as before, within what the noise itself moved it.

## The analysis

Read from the code (`ui/hud.rs`, `ui/draw.rs`, `visuals/scene_fx.rs`, `entities/ai.rs`,
`crates/engine/src/gfx/metal/shaders/legacy.metal`) and from frames rendered before and after.

| What | Where | A camera's? | Its light |
|---|---|---|---|
| The film grain: a 480×300 canvas of random greys (each row mixed 30% with the one above) stretched over the view, overlay-blended at 0.08 + 0.28 × the nerve lost, repainted every 55 ms (144,000 draws from the frame stream each time) | `update_grain`, the `#grain` layer, `Settings::grain` | yes: the issue's "noisy/grained" | none: overlay over a mean grey of one half keeps each pixel's mean |
| The aberration layer: two colour blotches (red at 68% 58%, cyan at 32% 42%, multiply) and a red edge, eased in as the nerve goes (at most 0.95), spiked by a whisper (0.98) and a glitch (0.85) | `update_grain` (its opacity), `#aberration` | its fringes, named for a lens's | the red edge darkens (the nerve's) |
| The nerve's hue drift: below 20%, hue-rotate swinging with a 4.4 s period on the vignette layer | `entities/ai.rs` | a tape's colour drifting | none |
| The static's punch: saturation and contrast kicked for 0.35 s when the static crackles | `entities/ai.rs`, `audio/ambient/weather.rs` | an interference | contrast |
| The grade: a little less saturation, a gentle S-curve over lifted blacks, the lens's falloff | `legacy.metal` `legacy_grade` | a photograph's too | is the light level: kept |
| The material wear (value noise at the rest-pose position) | `legacy.metal` | no: the surfaces' own, fixed to them | kept |
| The scene's sanity filter (saturation down, a little contrast) | `visuals/scene_fx.rs` | no: colour going out of the world | kept |

## Milestones

| # | Commit | What |
|---|---|---|
| N1 | `d73a01a` | The film grain taken out: its layer, canvas and refresh (and its 144,000 draws a refresh from the frame stream), the *Film grain* setting (a store that has it still loads), the anchor's two fields (a save that has them still continues). `update_grain` is `update_overlays`: the aberration layer's eased opacity and the sanity filter's classes, now every frame (they were swapped only on the grain's refreshes). The light: each frame's mean luminance the same within 0.0001 (seed 4242, levels 2, 5, 7: 0.0146, 0.0769, 0.0665 before; 0.0146, 0.0769, 0.0664 after), the neighbouring pixels' mean difference down 4% (level 2, dark), 29% (5) and 35% (7). `the_screen_lays_no_noise` (`tests/hud.rs`): at the lowest nerve the overlays draw nothing and two frames at rest are the same, pixel for pixel |
| N2 | `eb41d48` | The camera's colour faults taken out. The aberration layer's red and cyan blotches (a lens's fringes) are gone, and the light they took is laid evenly (`NERVE_DIM`, a black fill at 0.016 × the layer's opacity, painted as `nerve`: the notebook's test reads a `fill` as a list's dim): at the lowest nerve over the HUD test's flat stand-in the mean luma 0.26051 with them, 0.26070 without (0.07% lighter; at 0.020 it was 0.4% darker), and the three points where they were and the middle alike, (105, 93, 51), where they were (97, 91, 51), (104, 91, 51), (106, 85, 48). The nerve's hue drift below 20% (hue-rotate swinging by up to 80° about a bias of up to 90°, on the vignette layer) and the static's saturation and contrast punch are gone with their tables (`sanity_hue_by_weather`, `static_chrom_by_weather`, `static_chromatic_t`): they coloured only the vignette's inset glows (a chime's flash, the electric surge's tint), which keep their colour now. Nothing of it drew a number: the frame stream is as N1 left it. `--screen nerve` (your nerve at 5, the overlay eased in): seed 4242 level 5's frame, mean luminance 0.0419 with the blotches (built with them put back), 0.0420 without; the cyan cast on the left wall and the pink on the right gone. `the_nerves_overlay_keeps_its_light_and_lays_no_colour` (fails on the parent: the cast) |
| N3 | `b35a662` | The review. **Blind** (`visual-review`; a fresh reviewer given only the pairs and the question "Which of the two looks more like a photograph of a real place, abandoned, and less like a picture made by a camera or a screen?", not `STYLE.md`, which now names the grain): the goldens at 480×300 and full-nerve crops at the screen's own pixels hardly differ by the pairs' measure (no pixel moved by 12 levels: the grain at full nerve was 0.08), so the pairs were seed 4242's levels 5, 7 and 11 at the lowest nerve (`--screen nerve`, the parent of N1 built with only that screen added, against N2) and levels 5 and 7 cropped at full nerve: the new preferred 5 of 5, both orders agreeing ("sensor-style noise… a property of the camera or screen rather than of the surfaces"; at full nerve "a milder grain… still reads as camera noise"). At the lowest nerve the neighbouring pixels' mean difference fell 55–70% (4.17 → 1.41, 3.56 → 1.08, 2.73 → 1.22), the mean luma held (51.94 → 51.92, 45.68 → 45.64, 29.62 → 29.46 of 255), and the linear luminance fell 1.6–2.7% (strong noise's bright specks carry more light than its dark ones take: the grain had lifted it). Seen on both sides, so older: a near-black skirting band, a doorway's black sliver, the pool's water flat with no reflection. **Code** (a fresh `code-reviewer` on `d73a01a` and `eb41d48`): no bug; the every-frame class swap, the saves and anchors with old fields, the settings rows by id, the layer names and the goldens' untouched by N2 held. Fixed: eight stale lines (`SAVES.md`'s settings keys, `VISUAL_PLAYTEST.md`'s look render, the game loop's diagram, `CLAUDE.md`'s example of what a draw shifts, the `visual-playtest` and `visual-review` skills, the loudness reason's true peaks, `update_entity_pressure`'s doc); `the_screen_lays_no_noise` compared two frames between the grain's repaints (it would have passed with the grain back: now eight in a row, the draws counted over the layers' painting too); nothing ran the hue drift's code at a low nerve (`tests/entities_smoke.rs` now holds the vignette unfiltered on every frame, its nerve at 12 from frame 1500) |

## The photoreal brief (2026-11-25): the surfaces of a real abandoned place

Issue #14's second half. The noise and the camera's faults are out (N1–N3);
the place is still, in the reviewers' words, "a picture made by a camera or
a screen" wherever a surface is one colour, one sheen, one scale. The
program: every material the eye rests on — concrete, wood, metal, water,
cloth, skin, the landscape outside the windows — gets the detail a
photograph of the real thing holds, from batches of references kept as
found, in the engine's own idiom (canvas textures painted from streams of
their own, photographs where the pipeline already takes them, the wear
shader's per-use detail), and the soundscape and the entities follow the
same law. The light never changes but by the place's own lighting.

The cadence, held by the plan itself: every milestone is tested before it
is called done, the `.app` rebuilt and pushed; every five, a code review
and the bench (the game stays inside its budgets, a stable frame rate);
every ten, the tests' own running time is looked at and cut; at the end,
the full playtest, judged.

## The photoreal milestones

| # | Commit | What |
|---|---|---|
| R1 | (this commit) | **The reference batches**: photographs of the real things, CC0 or licensed for sale, kept as found (`docs/research/photoreal-references.md`): concrete (poured, shotcrete, terrazzo), painted and rusted steel, wood (boards, plywood, veneer), water (pools, tanks, damp), cloth and paper, creature-adjacent skin and hair, the night outside a window — each family with its sources linked and what a photograph holds that a flat colour does not |
| R2 | (this commit) | **Concrete as it pours**: the rooms' concrete surfaces (the bays' sides, the vaults', the floors' mottle) take the reference batch's pores, trowel passes, aggregate sparkle and formwork tie-holes — painted, on the canvas streams, no draw of a level moved. Done: the
concrete floors and walls take the second scale of mottling (broad
low-contrast patches, metres across), power-trowel passes as bands
across the floor, and aggregate glints where the fines washed out
(`visuals::surfaces`, both concrete canvases); the bays' sides already
wear the formwork photograph, its seams and tie-holes in it. The levels'
dumps unchanged (the canvases paint on their own streams); the eye's
verdict on a lit view: "a genuinely poured surface... the new detail
remaining low-contrast enough that it enriches rather than brightens";
18 goldens accepted with the reason, no look anchor moved (median
colourfulness -0.27, the light held) |
| R3 | (this commit) | **Wood as it grew**: the boards, plywood and veneers take figure and knots, raised filler and the saw's marks, per-plank variation.
Done: the boards take per-plank tints, knots with their ringed figure,
the raised grain of the earlywood washed out, the saw's arcs, the seam's
dirt and nail heads ringed with their shadow (`barricade`'s `board_mat`,
one canvas a barricade so no two piles' boards match); the shared work
wood a tight grain with the saw's sheen (`work_wood`, one material, the
draws held). The levels' dumps unchanged, no golden covers the wood (the
eye's read on a barricade at the game's light: the seams, tints and
nails read, the figure lives where the light catches it), and no
artifact |
| R4 | (this commit) | **Metal beyond its paint**: the enamel's sheen varies with the thing under it (an anisotropic hint on brushed parts, orange-peel on sprayed, the dull run of a spun housing), the chrome's smudges.
Done: the shared steel canvas takes rust runs that begin at a fastening
and run down-hill (the batch's law), and the coat peels at the low
edges in bright flakes with a dark rim - every painted-steel thing at
once, one canvas, the draws and the batches held. The eye's read at the
game's dark: the runs and flakes live where the light catches them, as
the photographs' do under a raking lamp; the grime and the finish carry
the age meanwhile. No golden moved |
| R5 | (this commit) | **Review and bench**: the code review of R1–R4 and the bench held to its budgets (a stable frame rate). Done: the review found the new canvas passes painting on the frames' path (the concrete's gradients especially) — they are softened now (soft ellipses for the metre-scale mottle, plain bands for the trowel) and the concrete canvases paint eagerly in the build, off the frame path; the per-barricade board canvaces held (a canvas a pile, the draws and the batches fine); the levels dump-identical. The bench, the honest read: the machine itself stepped between the 25th and today — the P9 state (`927693d`, which benched clean at 2.77/4.23 on the 25th) re-benched today in a worktree shows the same steps (the creature pack 32.7, the tunnel 34.97) — and the code-relative comparison on the same day: HEAD's p50 held or bettered, and the review's fix brought the tunnel's p99 from 57 to 40 against that 35 baseline. The budgets are to be re-judged on a quiet machine, as the queue already holds; nineteen goldens accepted with the reason |
| R6 | (this commit) | **Water and reflection**: the pool's water and the tanks' take a Fresnel sheen, moving normals and the lamps' reflections; wet floors glaze. Done: the tanks' murky water
wears its ripples (`murky_water`, painted once and wrapped to repeat)
and drifts on the clock — the shared texture's offset alone, an
animator, no draw of any stream; the pool's bottom holds the reference
batch's caustic nets, two crossing layers of another scale and speed
(the eye's first read found the single layer's tiling; the second hid
it), additive and faint, drifting with the waves above. The eye's
verdict: "reads convincingly as liquid... the caustics stay dim and
gray-gold... weak light struggling through murky water". Fourteen
reference levels re-recorded (the animators and the caustics mesh are
new things on them — one almond keeps clear of the caustics plane, as
it would of anything at the pool), two goldens accepted with the
reason, no look anchor moved |
| R7 | (this commit) | **The landscape outside**: the windows' field in fog and the way in's night take the layers a photograph holds (depth in the fog, the streetlamp's halo, the wet road). Done: the lamp outside the
windows took its bloom — a soft sodium glow round the lens (a bright
warm core, the mist's scatter, a faint haze ring, additive and fogless,
moving with the head when the lamp is dropped) — the eye's verdict: "a
photographed sodium light rather than a flat disc... the warm bloom
acting as a single melancholy accent... no artifacts". The view's depth
in the fog and the pool under the lamp were already the photograph's
and the patch shader's; the wet road's doubling waits for the shader
pass (R11). Three goldens accepted with the reason (the glass views at
0, 8 and 32 m), no look anchor moved |
| R8 | (this commit) | **The rooms' own voices**: the soundscape's surfaces — footsteps by what is underfoot, the prop impacts, each place's reverb — synthesized richer, no new assets. Done: the floor underfoot is wet
whatever it is made of — a grimy or mossy floor, or wet weather, now
steps as wet concrete, wet tile or wet office (a thin splash bandpass
over the step, the heel dulled, the glaze duller) as carpet always had
wet of its own; and standing in the pool's water steps as water: the
slap, the water flattened, and three droplets falling back at random
delays and heights. Every recipe smoke-tested (`audio_smoke` walks the
surfaces) and loudness-held (`listen`'s 20). The footsteps were already
per-surface and rich (the heel click, the squelch, the glaze ring, the
grating on its stringers); the drawers already clank |
| R9 | (this commit) | **The entities' surfaces**: the creatures' skins take pore and crease detail at the census distances, the eyes' wetness; the far figure reads. Done: the census's finding — the Hound's hair
read as rope-like strands, not hair — answered with a hair bump of its
own (`hair_detail_tex`: long wavering grooves one to a strand, pale
ridges beside them, locks clumped in broader bands, flyaway hairs
crossing the grain, matted places pinched into felt), `with_hair` laying
it as the skin's patch lays its own. The eye's verdict at two metres:
"reads as strands rather than rope or cloth... the pale highlights
segmented rather than a single continuous band". The skin's pores,
creases and breaking sheen, and the eyes' wet specular dots, were
already E14's; the far figure reads by its silhouette. Two goldens
accepted with the reason, no look anchor moved |
| R9b | (this commit) | **The shared coats stay level-local**: the one steel canvas stays shared, but `painted_steel` and `painted_steel_phong` make a fresh material each call, so a floor's settle cannot change the next floor's; the architecture's hanger rods get their own material each level rather than cloning the run's shared one. The Explorer's short path lookahead now chooses only a waypoint reachable without crossing a body-blocking corner (`personas::Grid::aim`): the 77 L8 stall was 27 s and is now none, coverage 16% → 19%, the threshold unchanged. The core-prop, world-build and Stairwell fixtures were re-recorded through their test commands for the intended P9/R4/R6 material and caustics changes they had not recorded; their normal comparisons pass; 684 tests pass in the full gate. Two recorded runs on this commit hold every absolute budget, the second with no slowdown in the history. One storage-hall golden moved only in its batching's small numeric noise and was accepted after its frame and error map were looked at, with the reason kept. No level layout or draw of a seeded stream changed |
| R10 | | **The tests' own time**: the suites profiled, the slowest made fast (the check's whole run shorter) |
| R11 | | **The shared relief**: a bump from the maps' luminance in the one shader, wear-adjacent, bench-gated, the light unchanged |
| R12 | | **The modelled detail where it counts**: the asset pipeline's passes for what the eye rests on near (the census's worst readers) |
| R13 | | **The full playtest**: every family of floor toured and judged, the blind reviews of the program's pairs |
| R14 | | **The judgement**: the ledger and the grades (`QUALITY.md`, `STYLE.md`) updated with the evidence; the program closed or its remainder queued |

## The player's body (2026-12-05): the lamp in a hand

**Why.** The flashlight is the one light that follows the player (the stated
exception to "light belongs to places", `../design/STYLE.md`), and it sits
exactly at the eye: `player.rs` puts it at the camera every frame. The
research is against that. "Under a flashlight held at the eye, relief casts
almost no visible shadow"; "Our flashlight sits at the camera… Relief shows
only as N·L darkening at grazing angles"; "Relief disappears under a coaxial
flashlight… Judge every creature in-engine under the flashlight"
([`../research/modelling.md`](../research/modelling.md)). The visual playtest
measured the near field three times: "The flashlight at 35 cm from pale tile
or concrete washes the frame to a flat white disc, its texture gone"
([`2026-11-16-assets.md`](../research/playtests/visual/2026-11-16-assets.md);
again in [`2026-11-17-doors.md`](../research/playtests/visual/2026-11-17-doors.md)
and [`2026-11-17-utility-halls.md`](../research/playtests/visual/2026-11-17-utility-halls.md)).
The lamp is as strong as a ceiling panel's spotlight (14.0).

**What is known.** The engine casts no shadows
([`what_a_floors_weather_leaves.md`](../research/props-remodelling/what_a_floors_weather_leaves.md)),
so the gain is in shading and in the near field, not in cast shadows. Eyeshine
wants the light "roughly coaxial with the viewer"
([`../research/modelling.md`](../research/modelling.md)), which a hand-held
lamp still is beyond a couple of metres; it is checked at 8 m. The breath and
the body's own sounds are the other half of the body, in
[`VOICES.md`](VOICES.md).

| # | Step | Done when |
|---|---|---|
| I1 | **The lamp in a hand**: held about 0.28 m right and 0.22 m below the eye, aimed so the beam's centre meets the view centre at about 6 m; the hand lags the eye by about 0.1 s and sways with the step, both from the game's clock and the player's input, so a replay holds (the hand's state is derived from what the anchor keeps: the eye, the camera, the clock and the step) | a test of the hand's pose (its offset, its aim's convergence at 6 m, its lag, at rest and walking); a bot recording with the lamp on replays exactly; creature frames at 2, 4 and 8 m and a wall at 35 cm before and after; a blind review, both orders; the creature goldens re-accepted with the reason; frames in lit places unchanged. **Done** (`477075d`): `tests/player.rs` holds the pose, the aim, the lag, the snap, the walking and what perceives the lamp (the last two pinned in review 1: the sway with the step, and near range judged at a creature's face); the bot recording of level 4 with the lamp on replays exactly (3,985 frames); the blind review of 18 pairs: **after 3, before 0, tie 6**; no golden moved; lit places byte-identical in the tour (`../research/playtests/visual/2026-12-05-lamp-in-a-hand.md`) |
| I2 | **The near field**: the lamp eased down as the middle of its beam comes to a surface nearer than 2 m, so that the surface is lit as one at 2 m would be (the plan's "about 0.8 m" was a guess the frames corrected: the disc was still flat at 60 cm and cream at 150 cm) | a wall at 35 cm keeps its texture (frames before and after from the same cameras); the blind review of I1's pairs repeated on them; the goldens it moves re-accepted with the reason. **Done (this commit)**: eight wall views on seed 4242 level 4, before and after from the same cameras: near-white pixels in the beam's patch 24–49% → at most 0.1% at 35 and 60 cm, the texture's local contrast 0.09–0.30% → 0.29–0.86% (the place-lit wall round it 0.51–1.18%); the blind review of 16 pairs, both orders: **after 14, before 2, tie 0** — the two against are the wall at 150 cm, which the rule dims by 6% (its measured contrast is higher, 0.58% → 0.72%, but the reviewer found it hazier); kept, because a shorter reach tuned to that one cream wall would leave pale tile and concrete clipped between 60 and 150 cm; no golden moved (the shots' report is line for line the one before); the creatures' and the room's frames pixel-identical to I1's (`../research/playtests/visual/2026-12-08-near-field.md`) |
| I5 | **Evidence and the ledger** (with [`VOICES.md`](VOICES.md)): the review's verdict, `QUALITY.md`, `content.json`, the design doc's word for the lamp | the full check passes; the bench within budget |

## The materials remake (2026-12-25)

The developer's brief: remake the materials from scratch — find new
references, use a mix of real textures and procedural generation to make
every material more realistic, commit and push regularly, keep tracking
performance. The references kept for it: [`../research/room-material-remake.md`](../research/room-material-remake.md).
Each surface becomes a new CC0 photograph with procedural work over it in
linear light, graded to the mean colour of the surface it replaces so no
floor loses its light, and world-mapped at real sizes.

| # | Commit | What |
|---|---|---|
| M1 | (this commit) | **The rooms' surfaces**: the 40 room surfaces (drywall, paint, poured concrete, brick, wall tile, concrete floor, office carpet tiles, floor tile, slab ceiling, plaster ceiling; grime 0..3 each) are CC0 ambientCG photographs (PaintedPlaster017, Concrete028, Concrete036, Concrete042A, Bricks097, Tiles141, Carpet012) under procedural seams, grids, scuffs, cracks, stains, tile faces and grime (`assets/src/textures/build.py` `room_*`; `visuals::surfaces`; `photo::ROOM_SURFACES`), graded to the old painted surfaces' mean colours (`ROOM_TARGET`, within 1 sRGB level; worst 0.97), 1024 px (brick 1024 x 512) in 4:2:0 JPEG for level-build decode time; world repeats hold real sizes (brick 0.25 x 0.075 m, wall tile 15 cm, floor tile 50 cm, carpet tiles 0.5 m, form panels 1.6 m on a 0.8 m tie-hole grid, saw-cuts 4 m, ceiling form sheets 1.33 x 2.4 m). Removed: the canvas painters of those ten kinds (the surfaces draw nothing from any stream; `make_surfaces` keeps its argument for its callers). Done: `test:game/textures` (sizes, sampling, cache count 40, brick scale [3.6, 1.2]); 32 golden frames re-accepted with the reason and 15 more for the 4:2:0 chroma difference (77 shots match, look anchors hold, set median within bands); headless frames of seed 4242 levels 1-9 and 1:1 crops looked at (concrete, slab, brick, drywall, carpet, tile); the tile faces checked indistinguishable at 1:1 between 4:4:4 and 4:2:0; `cargo xtask range --look` holds; the visual playtest of the rooms' levels recorded (`../research/playtests/visual/2026-12-26-room-surfaces.md`: every detector count identical to the 2026-12-25 tour on seed 4242 levels 4 and 5 and seed 7 level 5); the bench run recorded in `perf/history.csv` (2026-12-26, with stage 2's rows: within budget, no step flagged). |
| M2 | (this commit) | **The lobby carpet, the acoustic ceiling tiles, the wallpaper substrate**: the lobby carpet (`make_carpet`, Fabric028) and the acoustic ceiling tiles (`make_ceiling_variants`, three mineral-fibre faces cut from the Commons `ussr_ceiling` photograph, turned and toned 6 x 6 on the T-bar grid under procedural stains, tide rings, cracks, a missing tile on a pipe, holes and moss) are prebuilt photograph-and-procedural images 1024 px, 4 m a repeat, grime 0..3 and moss 4; every wallpaper keeps its procedural palettes, motifs, grime and moss over a photographic woodchip paper substrate (`wallpaper.jpg`, Wallpaper002A's high-passed relief as a neutral grey tile, drawn with overlay at 0.55); all means within 0.31 sRGB level of the old canvases (`CARPET_TARGET`, `CEIL_TARGET`, `CEIL_GRID`; `assets/src/textures/build.py` `carpet_tex`, `ceiling_faces`, `ceiling_tex`, `wallpaper_paper`); decoded by `photo::carpet_tex`, `photo::ceiling_tex`, `photo::with_wallpaper_paper`; the `CeilingOpts` / `make_ceiling` / `make_moss_ceiling` / `ceiling_grid` painters removed, ceilings drop the `acoustic` detail (their tiles, grid and grime are in the image), the carpet keeps its pile detail. Done: `test:game/textures` (1024 px, repeat, sRGB, anisotropy 8); 51 golden frames re-accepted with the reason, no look anchor moved, set median within bands; headless frames of seed 4242 levels 4, 5, 6, 7, 10 and 13 and seed 7 level 6 looked at; the visual playtest recorded (`../research/playtests/visual/2026-12-26-lobby-surfaces.md`: counts identical to stage 1's tour except two views crossing the 12 px detector threshold — level 4 flicker 14 -> 13, level 5 gaps 48 -> 49 — seed 7 level 5 identical); `cargo xtask bench` within budget, no step flagged (`perf/history.csv`, `creatures.csv`, `replays.csv`, `tunnel.csv` 2026-12-26); `cargo xtask range --look` holds. No person has played it yet; blind A/B pairs pending. |
| M3 | (this commit) | **The shared materials and the Building's steel**: the props' and facilities' shared materials are prebuilt photograph-and-procedural images 512 px — painted steel (`painted_steel`, ambientCG Metal016 under the enamel's roller laps, blotches, scratches, rubbed rim, foot grime, bolt rust runs and peeled flakes), work wood (`work_wood`, ambientCG Wood051 under wandering grain lines, figure bands, saw cross arcs and hand grime) and murky tank water (`murky_water`, the Commons Wasser1 photograph's glint-free crop quilted 5 x 5 into a seamless repeating tile under soft ripple arcs and dust) — each graded to the old canvas's mean colours within 0.35 sRGB level (`PAINTED_STEEL_TARGET`, `WORK_WOOD_TARGET`, `MURKY_WATER_TARGET`; `assets/src/textures/build.py` `painted_steel`, `work_wood`, `murky_water`); the Building's steel surface (`steel`, 1024 px) refreshed from its painted canvas to Metal016's colour map, graded to the old map's mean within 1.1 levels with its spread doubled (std 9.25 against 4.38), the Commons `painted_steel` high-pass `steel_grain` detail kept over it; decoded lazily once by `photo::painted_steel_tex`, `photo::work_wood_tex`, `photo::murky_water_tex`; the three canvas painters (`steel_canvas_paint`, the `work_wood` and `murky_water` closures) removed, no draw shifted (they ran on `canvas_tex`'s own stream); `build.py`'s stage-2 block and `wear.py` restored (rebuilding the committed stage-1 and stage-2 images at 0.00 level difference). Done: `test:game/textures` (512 px, wrap, sRGB, anisotropy 4, one shared id per material, contact sheet); the `core_props_head` reference fixtures re-recorded (only each material map's width and height, 128 -> 512: 328 and 1108 fields, nothing of geometry, draws or placement moved); 51 golden frames re-accepted with the reason (7 changed by this stage at most a 0.038 normalized mean; the rest re-accept the wallpaper paper wear already in HEAD from stage 2's tree), all 77 shots match, no look anchor moved, set median within bands; headless frames and contact sheets of the Building's steel looked at; the visual playtest recorded (`../research/playtests/visual/2026-12-26-shared-materials.md`: seed 4242 levels 1-3 gaps 0, clip 0, body 0, doors 0, plain and coplanar identical to the 2026-12-13 Building tour, level 1 identical to the 2026-12-25 tour, levels 2-3 flicker 29 and 7 against 86 and 48 at 2026-12-13 before the renderer swap; seed 7 level 5 identical on every count to stage 2's tour); `cargo xtask bench` within budget, no step flagged (`perf/history.csv`, `creatures.csv`, `replays.csv`, `tunnel.csv` 2026-12-26); `cargo xtask range --look` holds. No person has played it yet; blind A/B pairs pending. |
| M4 | (this commit) | **The pool room's tiles and the shared cardboard**: the pool bottom (`pool_bottom`, 512 px, 1.5 m a repeat, 4 x 4), side walls (`pool_wall`, 256 px, 0.7 m a repeat, 4 x 4) and perimeter curb (`pool_curb`, 128 px, 0.3 m a repeat, 4 x 4) keep the old canvases' grids, tile sizes and UV repeats; ambientCG Tiles132B's 120 clean glazed aqua faces (24 cracked or rusted dropped) in a dark grout bed with glaze pits, grout dirt and algae, mould patches, limescale clouds (walls) and the "3 FT" stencil redrawn at the old place (bottom), Tiles141's pale faces on the curb in a warm grout bed with puddle-wet stains; the shared cardboard (`corrugated_kraft`, 512 px, clamped) is ambientCG Cardboard004 under the flute's fine ribs, the ghost of torn tape, scuffs and the foot's grime; means within 0.05 sRGB level (`POOL_BOTTOM_TARGET`, `POOL_WALL_TARGET`, `POOL_CURB_TARGET`, `CORRUGATED_KRAFT_TARGET`; `build.py` `pool_faces`, `_stencil_3ft`, `_pool_tiles`, `pool_bottom`, `pool_wall`, `pool_curb`, `corrugated_kraft`); decoded once by `photo::pool_bottom_tex`, `pool_wall_tex`, `pool_curb_tex`, `corrugated_kraft_tex`; the four canvas painters removed, no seeded or native draw shifted. Done: `test:game/textures` (sizes, wrap, sRGB, anisotropy 4, shared kraft id, contact sheet); the `core_props` reference fixtures re-recorded (only the cardboard map's width and height, 128 -> 512: 30 builders maps, 121 head maps, 90 tail maps); 2 golden frames re-accepted with the reason (only the two pool-side views changed, along the pool's rim: `4242_L7_spawn` mean 0.0007, `4242_L13_living_quarters` mean 0.0003), 77 shots match, no look anchor moved, set median within bands; headless frames of the pool room above and below the water line and of a cardboard stack looked at, old-versus-new comparison sheet and 3 x 3 tilings looked at; the visual playtest recorded (`../research/playtests/visual/2026-12-26-pool-and-cardboard.md`: every detector count identical to stage 3's tour on seed 4242 levels 1-3 and seed 7 level 5); `cargo xtask bench` all steps within budget and no slower than stage 3 (7 L5 first_frame 43.92 against 45.06; perf CSVs 2026-12-26), the history's step detector still flags the earlier 7 L5 first_frame step at `1313b729+` (18.25 baseline, 27-30 from the renderer swap `2cf86d1d+`, 51.62 at `1313b729+`, 45.06 stage 3, 43.92 here: pre-existing, not this change); `cargo xtask range --look` holds. No person has played it yet; blind A/B pairs pending. |
| M5 | (this commit) | **The doors' painted surfaces**: the ten door surfaces of `crates/game/src/core_props/doors.rs` are CC0 photographs and procedural wear — the exit door's leaf (`door_veneer`, 512 x 1024, Poly Haven `red_oak_veneer`: turned so the grain runs up the leaf, three slip-matched leaves, open pores, the lacquer deeper at the foot, hands and feet wear), the pressed-steel frame (`door_frame`, 512 x 1024, ambientCG Metal032: warm grey enamel, strike chips, jamb-foot rust), the steel doors' blue-grey enamel (`door_enamel_push`, `door_enamel_pull`, Metal032: lock chips, foot rust, the cart's dent, mirrored for the pulling side), the shelter door (`door_hermetic`, 512 x 1024, Metal033: mottled grey-green, worn edge chips, hub wear, hinge rust runs), hairline stainless (`door_hairline`, 512 x 1024, Metal009 turned), the lift panel (`door_lift_panel`, 512 x 1024, Metal010 turned: broken grain runs, wipe runs, key scratches, foot grime), the interior door's paint (`door_interior`, 512 x 1024, Plastic013B), the thermostat (`door_thermo`, 256 x 256, Plastic010) and the closer (`door_spray`, 256 x 256, Metal032); the eight door faces at twice the old 256 x 512 sizes, means within 0.1 sRGB level (`DOOR_*_TARGET`; `build.py` `_door_photo`, `door_veneer`, `door_frame`, `_door_enamel`, `door_enamel_push`, `door_enamel_pull`, `door_hermetic`, `door_hairline`, `door_lift_panel`, `door_interior`, `door_thermo`, `door_spray`); decoded once by `photo::door_veneer_tex` … `photo::door_spray_tex`; the ten canvas painters removed (the exit sign's face and the spill under the Works' door remain canvases), no seeded or native draw shifted. Done: `test:game/textures` (sizes, clamp, sRGB, anisotropy 4, contact sheet); the `core_props` reference fixtures re-recorded (only the faces' width and height: 36 builders maps 256 -> 512, 46 head maps — 29 256 -> 512, 17 128 -> 256 — 30 tail maps 256 -> 512); 6 golden frames re-accepted with the reason (along the doors: `4242_L1_spawn` mean 0.0018, `4242_L1_well` 0.0015, `4242_L2_spawn` 0.0002, `4242_L3_works` 0.0006, `shaft_eyes` 0.0053, `way_in_mid` 0.0005), 71 shots match, no look anchor moved, set median within bands; headless frames of the doors close up looked at (exit door, frame, sign housing, lift panel, shelter door, a steel door under full lamp beam, an interior door), old-versus-new comparison sheets and 3 x 3 tiling previews looked at; the visual playtest recorded (`../research/playtests/visual/2026-12-26-doors.md`: every detector count identical to stage 4's tour on seed 4242 levels 1-3 and seed 7 level 5); `cargo xtask bench` all steps within budget and reported no slowdown in the history (7 L5 build 484.06 ms of 600, first frame 45.14 ms of 100, worst gpu_p99 5.07 ms of 6; creature pack 2.87 / 3.91; replays 22.90 us; the way in 6.47 / 8.06; perf CSVs 2026-12-26); the earlier 7 L5 first_frame step at `1313b729+` recorded in stage 4 remains in `perf/history.csv` (not flagged this run); `cargo xtask range --look` holds (energy distance 0.0121, p = 1.000). No person has played it yet; blind A/B pairs pending. |
| M6 | (this commit) | **The rooms' wear**: the surfaces wear as one surface aging in place (`../design/ROOMS.md`, [`../research/wear.md`](../research/wear.md)): each kind's base from one fixed stream and its wear from another whose marks are laid in a fixed order and number, so grime `g` holds every mark of `g - 1` and adds a kind of dirt (`assets/src/textures/wear.py` for the ten photographed kinds, `build.py` `carpet_tex` and `ceiling_tex` for the Lobby's carpet and the ceiling tiles, `make_wallpaper`'s `paper_wear` from streams of its own for the paper; no draw of any level's stream moves). Kept: the seams and a scuff. Aged: yellowed unevenly, the recesses dirty first (seams, tie holes, grout under the tiles' lower edges, mortar, the skirting's top edge, the ceiling grid), dust along the skirting, the first stain with its rim. Dirty: a damp foot with a ragged tide line and a salt bloom in the pores, runs from a seam, a tie hole or the ceiling line, stains with rims and older rims inside, mould in the damp, a crack from a hole, limescale on tile faces. Ruined: a higher tide, paint flaked to paler plaster above it, a concrete skin spalled to its aggregate, a branched crack, the paper torn along its seams and at its foot (backing, shadow, fringe), the carpet worn through to its backing, a burn, a missing ceiling tile and holes, a tile cracked and a corner chipped. The dirty and ruined albedos keep three quarters and 65% of the old canvas's darkening (`wear.KEEP`): the light fails with the grime as before, the film of years (`film`) stays over the marks and the carpet tiles and the floor concrete no longer crush (at half and 40% the deep floors read renovated). The drywall's and the paint's repeat is 4 x 5 m (`SURFACE_SCALE`), taller than any room's wall: the Showroom's 4.4–4.9 m drywall walls showed a band and a skirting again at 3.1 m. `--flags grime=N` wears a level at one level with its regions' light unchanged (`docs/engineering/BUILD.md`), to see one place at each. The triage: eleven places at the natural grime and forced 0–3, eight questions to MiniMax-M4 (`../research/playtests/visual/2026-12-26-rooms-wear.md`): on the textures and from 1.6 m with the lamp the Lobby's walls read as one wall getting dirtier in three of four places, the skirting's sequence convincing, nothing crushed, no repeat mid-wall; from the zone views (3–6 m, 640×400) little moved (severity 127 to 118): at that distance the darkening dominates and a tide line is a pixel. The 50 images rebuilt (`cargo xtask assets textures --write` on the rooms' and the Lobby's: 0.00 level difference on a rebuild) and the manifest's fingerprints, descriptions and sources (`wear.py`) updated; 77 shots match the goldens the materials pass re-recorded with an earlier state of these textures (the Lobby frames differ by a mean of 1.7 levels, under the tolerance; no look anchor moved); the bench recorded 2026-12-26 within budget. No person has played it; blind A/B pairs pending. |
