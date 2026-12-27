# Style

The art bible: how the Backrooms look, written so that most of it can be
checked. The canon is [`LORE.md`](LORE.md) and the pillars it serves are
[`PILLARS.md`](PILLARS.md) (2, *familiar but wrong*, above all). The numbers at
the end are read by `cargo xtask shots`: a zone view whose look leaves its
purpose's band fails, so this file and the gate cannot disagree.

## The work

How the look was changed (the brief, the analysis, milestones, progress): [`../plan/STYLE.md`](../plan/STYLE.md).

## The look in one paragraph

Real buildings, abandoned, as a photograph shows them (not a bad camera's
recording of them: GitHub issue #14): worn materials under weak fluorescent
light, colour that has faded toward yellow-grey, grime gathering near the
floor, and real darkness between the lit parts. Nothing is clean, nothing is
saturated, nothing is lit from the player. A place is lit by its own fixtures
(the light map) and goes dark where they have died.

## Rules for every surface

- **Albedo** (linear, brightest channel) between 0.008 and 0.87 for
  non-metals; aim for 0.03–0.8 when authoring (black plastic ≈ 0.02, fresh
  concrete ≈ 0.5, fresh snow ≈ 0.81). Metals are dark in diffuse and carry
  their colour in the highlight. *Gate:* `tests/materials.rs`.
- **Saturation** at most 0.985 ((max − min) / max of the effective albedo);
  props pass through the look settle (`visuals/prop_look.rs`), which mutes
  chroma above 0.3 and keeps albedo in 0.02–0.8. Red paint and safety yellow
  are allowed to be strong; toy primaries are not.
- **Wear:** untextured lit surfaces get the shader's wear; grime gathers
  near the floor. Every prop wears by use (`PROPS.md` P4): dust on what
  faces up, the floor's grime at its foot up to a mop's tide line, its
  convex edges rubbed and chipped, more on what is handled (furniture) than
  on what hangs out of reach (a frame: dusted, never chipped). How much is
  the thing's own, never its material's, and the low bands are measured
  from the floor under it (a thing on an upper storey has them too).
  The rooms' surfaces wear as one surface aging in place
  ([`ROOMS.md`](ROOMS.md), [`../research/wear.md`](../research/wear.md)):
  each grime level keeps the last one's marks and adds a kind of dirt, dirt
  goes where water, gravity and hands put it (the foot of a wall, the
  recesses, under a leak) and never starts from nowhere, a stain has the rim
  where its water dried, and the ruined level shows failure (flaked paint, a
  spall, a tear) rather than only darkness; each level's albedo is graded to
  the old canvas surface's mean, so a place keeps its light.
- **Photographs** (the Building's surfaces, `visuals/photo.rs`): real
  Soviet-era places, CC0 only, made seamless and taken off their slow
  light (the relief keeps its own shading), each graded to the mean colour
  of the canvas surface it replaced, so a floor keeps its light. Their
  sources and how each was made: `assets/src/textures/`, `SOURCES.md`
  section 10. The facility's surfaces below the rooms' entrance are
  photographs too (`docs/plan/FACILITY.md`), graded to the rooms' concrete
  and laid with a photographed grain: the Utility Halls' sprayed concrete
  (ambientCG Concrete037, CC0). The rooms' own surfaces
  (`visuals::surfaces`) are photographs and procedural work together: CC0
  photographs (ambientCG; `room-material-remake.md`) under the seams,
  grids, scuffs, cracks, stains and grime of each kind in linear light, one
  image for every kind and grime level, decoded lazily
  (`photo::ROOM_SURFACES`), graded to the old painted surfaces' mean
  colours; the details (`detail_for`) stay over the matte kinds. The
  lobby carpet and the acoustic ceiling tiles are prebuilt images the same
  way (Fabric028 under worn paths, stains and torn patches; the Commons
  Soviet dropped-ceiling photograph under a 6 x 6 T-bar grid with stains,
  cracks, holes and moss), and every wallpaper lays the photographic
  woodchip paper (Wallpaper002A) under its painted palette, motifs, grime
  and moss. The props' and facilities' shared materials are prebuilt the
  same way (`photo::painted_steel_tex`, `photo::work_wood_tex`,
  `photo::murky_water_tex`): Metal016's painted steel under the enamel's
  roller laps, scratches, bolt rust runs and peeled flakes, Wood051's
  hardwood under its grain lines and hand grime, and the Commons Wasser1
  water quilted into a seamless tile under ripple arcs and dust; the
  Building's steel surface is Metal016's photograph itself (1024 px,
  graded to the old canvas's mean, the Commons `painted_steel` high-pass
  `steel_grain` still laid over it). The pool room's tiled bottom, side
  walls and curb are prebuilt the same way (`photo::pool_bottom_tex`,
  `pool_wall_tex`, `pool_curb_tex`): Tiles132B's glazed aqua faces laid
  4 x 4 a repeat in a dark grout bed (glaze pits, grout dirt and algae,
  mould at some crossings, limescale on the walls, the "3 FT" stencil on
  the bottom), Tiles141's pale faces on the curb in a warm grout bed with
  puddle-wet stains; the cardboard boxes' shared board
  (`textures::corrugated_kraft`, `photo::corrugated_kraft_tex`) is
  Cardboard004's kraft paper under the flute's fine ribs, the ghost of
  torn tape's glue, scuffs and the foot's grime. The doors' painted
  surfaces are prebuilt the same way (`photo::door_veneer_tex`,
  `door_frame_tex`, `door_enamel_push_tex`, `door_enamel_pull_tex`,
  `door_hermetic_tex`, `door_hairline_tex`, `door_lift_panel_tex`,
  `door_interior_tex`, `door_thermo_tex`, `door_spray_tex`): Poly Haven's
  plain-sliced red oak under the exit door's amber lacquer, open pores and
  hand wear, ambientCG Metal032 under the steel doors' grey enamel, the
  frame's warm grey and the closer's sprayed aluminium, Metal033 under the
  shelter door's grey-green enamel with its mottled coats and rust runs,
  Metal009's brushed grain under hairline stainless, Metal010's under the
  lift panels, Plastic013B under the interior door's paint and Plastic010
  under the sign housing; the blast doors' five surfaces the same way
  (`photo::blast_field_tex`, `blast_coat_tex`, `blast_steel_tex`,
  `blast_rubber_tex`, `blast_rust_tex`): PaintedMetal013's chipped pale
  green paint on the leaf, PaintedMetal014 on the frame, Metal020's
  mottled steel on the rim and levers, Rubber004's grain on the seal and
  Rust010's flaking rust on the block; all are clamped to the face and
  graded to the old canvases' mean colours, the exit sign's face and the
  spill under the Works' door still painted canvases. The barricades' five
  surfaces the same way (`photo::barricade_board_tex`,
  `barricade_pallet_tex`, `barricade_mattress_tex`,
  `barricade_plywood_tex`, `barricade_stud_tex`): Planks021 on the
  1x6 board, Wood098 on the pallet's pine and the 2x4 stud, Fabric019 on
  the mattress ticking and Wood088 on the sheathing plywood, their old
  painters' marks laid over the photographs and graded to the old
  canvases' mean colours, and the facility's runs the same way
  (`photo::plant_galv_tex`, `plant_mesh_tex`, `station_enamel_tex`):
  Metal037's zinc spangle under the old painter's clouds, white rust
  streaks and slip joints for the hall runs' duct faces (rust chips and
  runs on the decayed ones), Metal039's scratched zinc under the
  engine-drawn diamond lattice and dust for the cable tray's expanded-metal
  floor, and Metal031's smooth steel under mottling, dust and darker edges
  for the Electrical Station's grey enamel boxes (chipped and rust-run when
  decayed).
- **Light** comes from places: panels, tubes, lamps. Never ambient tied to
  the camera, never a lamp cone that follows the player except the
  flashlight itself. It is held in a hand: 0.28 m right of and 0.22 m
  below the eye, its beam's middle meeting the view's middle 6 m ahead, a
  beat (0.1 s) behind a turn and at once when the eye jumps (a cut, a
  floor's start, a mode's door), swaying with the step. So the near field
  is lit from the lower right and not along the eye, and what the beam
  falls on is judged from the hand's pose, at a creature's face (a hound's
  is low, and up close the beam passes over it). The lamp eases down as its
  beam's middle comes to a surface nearer than 2 m, so that the surface is
  lit as one at 2 m would be: at arm's length the beam was a flat white disc
  with no texture in it.
- **Each lamp is its kind** (`world::lamps`; `docs/plan/FACILITY.md` F3):
  fluorescent tubes are the rooms' light; the Habitable Zone's tall halls
  hang enclosed mercury high-bays, phosphor-coated and so a cool white; the
  Utility Halls have a vapour-tight jar on the crown, a filament's warm
  white. Its colour is its lamp's (its pool and its glass) and dies with it;
  no lamp takes the canon's colours (the door's and the Loop's green, the
  window's orange, the broken lift's red). Each fails its way: a tube
  stutters, a high-bay's arc drops out and restrikes, warming up from dim, a
  filament dims and comes back, never blinking.
- **Toward the floor** walls and the sides of things lose up to 45% of
  their indirect light, at their foot, gone by 0.45 m up: the floor under
  them, on whatever storey (the light map holds each place's floor: the
  Building's from about −18 m to +21 m, a pool's under the rooms'). Where
  there is none (over the void, under a walk) nothing darkens; beside a
  walk's end a wall's foot is the walk's own floor, fading out over the
  void's first quarter metre. A thing (a prop, a door, a railing) stands
  on its own floor, the one its wear is measured from, or in a pool on
  the pool's.
- **The camera:** a mild grade and lens vignette, and nothing of a camera's
  own over the place: no film grain or other noise (the screen draws no
  number a frame: `tests/hud.rs`, `the_screen_lays_no_noise`), no colour
  fringes, no colour drifting as on a worn tape, no interference. No bloom,
  no lens flares. A failing nerve shows as the world's colour going and the
  dark closing in at the edges, never as the camera failing (the overlay's
  fringes: `the_nerves_overlay_keeps_its_light_and_lays_no_colour`; the
  vignette never filtered, drifting or kicked: `tests/entities_smoke.rs`).

## Type (the screen's three voices)

What the screen says is set in one of three voices, each with a reason
(`crates/game/src/ui/faces.rs`, `docs/design/UI.md`):

- **The building:** Helvetica Neue, in mixed case, small, left-aligned.
  Menus, prompts, cards. Institutional type makes the uncanny routine.
- **M.:** her hand (Noteworthy Light), on her notebook pages and her
  thread line.
- **Typed paper:** Courier New, for the torn notes and the debug panel, and
  nowhere else.

Capitals only for a label of one to three words; no letter-spaced
sentences; no boxes, borders or glows around text. *Gate:*
`tests/faces.rs` (every face is the one asked for; a laid-out line is as
wide as CoreText draws it).

## Archetypes (the building)

| Archetype | Materials | Ceiling | Motif | Allowed deviation |
|---|---|---|---|---|
| Lobby | mono-yellow wallpaper, wet carpet | 2.7–3.05 m, tubes over every other tile | thin partitions full of gaps, lone pillars | the odd step in the ceiling |
| Pillar Field | lobby wallpaper | 3.2–3.7 m | a lattice of columns | none: monotony is the point |
| Abandoned Office | drywall, carpet tiles | 2.5–2.75 m | small rooms, one door each, chest-high cubicles | debris, a toppled chair |
| The Maze | 4 m walls | varies | braided corridors | collected things: toys, portraits, candles |
| Utility Halls | sprayed concrete, walls and crown; a haunch rounding each corner into the crown, a row of bolts along it | 2.35–2.65 m, a jar lamp on the crown | shoulder-wide corridors, walls that bulge in; along the crown a cable tray and a pair of pipes on trapeze hangers, turning up through it where a straight run ends | industrial debris; each pipe banded by its contents in words and the arrow of its flow (ASA A13.1-1956's colours, dulled), rust at its couplings and clamps; a corridor left empty keeps its run, bare of bands and rust |
| Electrical Station | old brick, photographed, dark with grime and wear, its mortar raked; rising damp's white bloom (efflorescence), dry and matte, from its foot to a ragged line wandering 0.3–0.84 m up, under her pencil's band (never wet or glossy: the pit halls' wet band is theirs), a faint run down from a joint here and there above 1.15 m | low | tight, tangled, wiring behind every wall: along its corridors under the slab a ladder tray of cables on wall brackets from wall to wall, one tier or two, and banks of black-enamelled conduit clamped to the same posts, out of the brick and back into it, across the mouths of side passages; a grey pull box where a wall ends, now and then a conduit down to an enclosed switch (its boxes bare of rust and no switch in a corridor left empty; none where the moss has papered it) | sparks, dead panels |
| Habitable Zone | poured concrete painted two-tone, a dark band 0.8 m high and pale grey above; the slab bare, cast against steel forms; puddles | 5.4–7.6 m, a flat slab with drop panels, high-bays on rods | wide column grid, each column flared at its head; down the middle of some bays a galvanised duct and a cable tray hung from the slab, higher than the high-bays (bare of rust in a hall left empty); here and there a railed pit cut into the floor (the Works' railing), a catwalk of grating across some | long reverb, wet floors; no windows |
| The Vaults | bare concrete walls; the arch bare concrete or corrugated liner plate, bolted at its laps | 6.4–7 m at the crown, a segmental arch over 8 or 12 m; high-bays on long cords down the crown, lit end to end | one long arched chamber with blind ends, a lower passage or two off its side; in most, along one wall under the springing, a 6 in main and a 3 in line on wall brackets from end wall to end wall, lettered and rusted at their couplings (bare in a vault left empty) | everything that hangs leans toward a blind end, never a door |
| The Pit Halls | bare concrete walls, slab, tanks and columns; dark murky water | 6.4–7.6 m, a flat slab; high-bays hung over the floor between the tanks, never dark | open tanks in rows, 12 m (8 m where the hall leaves less), the floor 4 m wide between them and round them, railed (the Works' railing), a catwalk of grating across some; square columns rising out of the water to the slab | every tank's walls and columns wet a hand or more above its water, nothing draining; no windows, no puddles |
| Poolrooms | white tile everywhere | varies | too many pillars | water that is too still |
| Blackout | whatever was there | — | dead lights | only the flashlight |
| The Well (the Building, level 1) | precast panels, a window in every panel, each its own (wood or PVC frames, net curtains, a grille); cracked, patched yard concrete; whitewashed parapets, the lime flaking | none: galleries over galleries, the void | walks round a well, sealed doors, a few lit windows | laundry across the void, a red-marked door |
| The Stair Halls (the Building, level 2) | rock-faced granite in courses; dark speckled granite slabs | none: the dark | piers, flights at every height, bridges | chains out of the dark, flights nobody reaches |
| The Works (the Building, level 3) | bare concrete cast against steel forms, their seams and tie holes; a factory slab saw-cut every 4 m, oil-stained; ribbed precast slabs; steel | a slab far up, its fittings dead | terraces stepping down past shafts, machine housings | gantries, pipes |

## Purposes (what the place was for)

Each area's purpose decides what is left in it. Its props tell one story;
the purpose's band (below) holds how bright and how colourful its view is.

| Purpose | What is left | Wayfinding | Threat |
|---|---|---|---|
| empty | nothing: the emptiness is the content | the lights, the exit sign | yes |
| office wing | desks, chairs, paper, screens | cubicle rows, corridors | yes |
| living quarters | beds, couches, kitchens, personal things | doors left open | yes |
| play area | toys, small furniture, drawings | colour, scattered toys | yes, sparingly |
| parlour | old furniture, frames, clocks | carpets, lamps | yes |
| washrooms | tile, stalls, sinks, mirrors | the tile, the drip | yes |
| overgrown atrium | plants grown through the building | green, light from above | yes, sparingly |
| maintenance | pipes, tools, machines | pipes and arrows | yes |
| shrine | candles, offerings, symbols | candlelight | the place itself is the threat |
| party room | balloons, streamers, a cake nobody ate | the mess | yes |
| storage hall | racking, boxes, pallets | aisles | yes |
| service tunnels | cables, pipes, maintenance doors | the hum (under the Utility Halls' jar lamps only a filament's faint sing) | yes |
| pool hall | water, tile, ladders | the water | no creature needed (Pools has none) |
| showroom | room-sets, price tags, trolleys | floor arrows (lit only) | the staff, by night |

## Creatures

- **At a distance** a creature is a silhouette and its eyes; at 8 m it must
  read as *something standing there*, not as a model.
- **Close up** the detail is for horror: skin, teeth, the wrong joints.
- **Eyes** catch the light the way eyes do (eyeshine), never glow like
  lamps, except where the canon says so.
- *Gate:* the creature goldens at 2, 4 and 8 m and their death scenes.

## The numbers

Bands per purpose for its zone views (colourfulness on the Hasler–Süsstrunk
scale, mean luminance 0–1), a colourfulness ceiling for every frame and a
luminance ceiling for every level view (creature close-ups, such as the
Watcher's sheet filling the frame, may be brighter).

They are measured, not guessed: `cargo xtask range --look` rendered 631 zone
views (four runs, levels 1–6) and each band is the 2nd to 98th percentile of
its purpose's views, widened by 2 (colourfulness) and 0.02 (luminance). A
purpose with fewer than 12 views of its own takes the band of all views.
The range measures two deep levels too (9 and 13), and every purpose kept
its band over them (93-100% of its views inside; the showroom's 73%).
`cargo xtask shots` holds the golden zone views to them, and
`cargo xtask range --look` fails a purpose when fewer than 70% of its views
lie inside. One thing the measurement showed: **how dark a view is depends on
its region's light far more than on its purpose** (an office wing runs from
0.05 to 0.35); the purposes differ in colour and clutter, not in brightness,
except the showroom (always lit) and storage halls (mostly dark). Change the
bands only when the look of a purpose is meant to change, re-measure, and say
why in the commit. (The luminance floors were re-measured on 2026-10-27, by
the same rule rounded outward, when the HUD went to rest (`docs/design/UI.md` U5):
its always-on bars and capitals had lifted every view's mean by about 0.01.)
The Building's three places (`docs/design/MEGASTRUCTURE.md`) were measured by the
same rule when they came in (16 views each, B3; again when their lamps,
railings and own air came in, B4): far darker than the rooms
(their light is lamps and windows over a void, not fixtures on every other
tile), and greyer.

<!-- style-bands:begin -->
```json
{
  "all": {
    "colourfulness_max": 30
  },
  "levels": {
    "luminance_max": 0.42
  },
  "purposes": {
    "empty": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.33
      ],
      "views": 220,
      "from": "own views"
    },
    "living quarters": {
      "colourfulness_max": 27,
      "luminance": [
        0.02,
        0.32
      ],
      "views": 59,
      "from": "own views"
    },
    "maintenance": {
      "colourfulness_max": 25,
      "luminance": [
        0.05,
        0.33
      ],
      "views": 25,
      "from": "own views"
    },
    "office wing": {
      "colourfulness_max": 25,
      "luminance": [
        0.04,
        0.35
      ],
      "views": 106,
      "from": "own views"
    },
    "overgrown atrium": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.34
      ],
      "views": 10,
      "from": "all views (too few of its own)"
    },
    "parlour": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.34
      ],
      "views": 3,
      "from": "all views (too few of its own)"
    },
    "party room": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.34
      ],
      "views": 6,
      "from": "all views (too few of its own)"
    },
    "play area": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.34
      ],
      "views": 7,
      "from": "all views (too few of its own)"
    },
    "pool hall": {
      "colourfulness_max": 22,
      "luminance": [
        0.09,
        0.42
      ],
      "views": 24,
      "from": "own views"
    },
    "service tunnels": {
      "colourfulness_max": 23,
      "luminance": [
        0.02,
        0.29
      ],
      "views": 74,
      "from": "own views"
    },
    "showroom": {
      "colourfulness_max": 19,
      "luminance": [
        0.19,
        0.27
      ],
      "views": 40,
      "from": "own views"
    },
    "shrine": {
      "colourfulness_max": 26,
      "luminance": [
        0.03,
        0.34
      ],
      "views": 1,
      "from": "all views (too few of its own)"
    },
    "stair halls": {
      "colourfulness_max": 13,
      "luminance": [
        0.06,
        0.19
      ],
      "views": 16,
      "from": "own views"
    },
    "storage hall": {
      "colourfulness_max": 21,
      "luminance": [
        0.02,
        0.26
      ],
      "views": 38,
      "from": "own views"
    },
    "washrooms": {
      "colourfulness_max": 25,
      "luminance": [
        0.05,
        0.33
      ],
      "views": 18,
      "from": "own views"
    },
    "well": {
      "colourfulness_max": 12,
      "luminance": [
        0.06,
        0.17
      ],
      "views": 16,
      "from": "own views"
    },
    "works": {
      "colourfulness_max": 12,
      "luminance": [
        0.07,
        0.16
      ],
      "views": 16,
      "from": "own views"
    }
  }
}
```
<!-- style-bands:end -->
