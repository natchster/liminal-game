# Architecture

## Crates

```
engine  ←  jahamun  ←  game  ←  placers_kit  ←  placers_<theme> (10)  ←  placers
   ↖                     ↖                                      ↙
                 backrooms (the executable)                     xtask (automation)
```

* **`engine`** knows nothing about the game. It provides:
  * `math`: vectors, quaternions, Euler angles, matrices, colours (linear
    RGB with sRGB conversion), boxes and spheres;
  * `scene`: the scene graph. `Obj` is a shared handle to a node (group,
    mesh, instanced or skinned mesh, points, line, sprite, light, camera,
    bone) with position / rotation / quaternion / scale, children, user data
    and world matrices;
  * `geometry`: `Geo` buffers and generators (box, plane, circle, cylinder,
    cone, sphere, torus, ring, lathe, capsule, polyhedra, extruded shapes via
    `earcut`), normals, bounding volumes, morph targets, skin weights;
  * `material` / `texture`: Lambert, Phong, unlit, points, sprite and line
    materials with blending, sides, alpha test and the game's shader patches;
    image and canvas textures with wrapping, repeat, offset, filtering;
    a canvas texture painted when its pixels are first read, or at once
    (`paint_on_demand`: the game's executable paints at once);
  * `canvas` (on `cg`, CoreGraphics / CoreText): a 2D drawing API with paths,
    arcs, gradients, text, shadows, compositing and pixel access, used for
    procedural textures and the HUD, and JPEG decoding (`from_jpeg`) for the
    photographed ones; `css` parses colour and font strings;
  * `audio`: an audio node graph (gain, oscillator, biquad, buffer source,
    stereo and 3D panners, wave shaper, convolver, delay, compressor,
    constant source) with sample-accurate parameter automation, rendered on
    CoreAudio through cpal, or offline on demand
    (`AudioContext::new_offline`, `render_offline`; `wav` writes the result;
    the convolver is `audio/convolver.rs`);
  * `render`: the renderer facade the game calls (below): `Renderer`,
    scene/light collection, caches and frame statistics; it translates the
    scene graph, lights, materials and overlays into a `gfx` frame and draws it
    through the backend;
  * `app`: the winit window, the CAMetalLayer, raw mouse input and pointer
    capture; `png`: PNG encoding; `disk`: how much of a disk is free
    (`statvfs`), for the recordings (`REPLAYS.md`, *Room on the disk*);
  * `gfx`: the graphics layer and the renderer (below): `backend::Backend`,
    the platform seam (offscreen targets, `render`, `render_native`,
    `read_target`, `retain_resources`); a platform-neutral scene and frame
    model (`scene`: PBR materials, meshes, lights, particle fields; `frame`:
    camera, environment, `FrameStyle` (`Pbr` or the game's `Legacy` style),
    post settings, frustum culling, light packing up to `MAX_LOCAL_LIGHTS`
    (1024) local lights and 4 suns, up to 4 spot shadow slots, tile grid and
    particle lists); the `Renderer` front-end; and the platform-selected
    default backend. Only `gfx/metal/**` (Metal, `objc2`, MSL shaders) names a
    platform API — `tests/gfx_backend_boundary.rs` holds that rule
    mechanically, and it also checks that `lab/engine-demo` stays neutral.
    The game renders through this layer via the compatibility facade in
    `render`; there is no second renderer.
* **`game`** is the game itself, with no platform code: it runs headless,
  which is how every test drives it.
* **`placers_<theme>`** hold the ~440 decoration placers (`place_*`
  functions that add props to a level), a crate per theme of
  `world::tables::PLACER_THEME` (bathroom, core, domestic, industrial,
  nature, occult, office, party, toys, victorian) and a module per placer,
  named as it is registered (`place_ashtrays` in
  `placers_domestic/src/ashtrays.rs`), with the helpers only it uses; a
  theme's `shared` module holds what several of its placers use. They are
  plain functions over `&mut Game`, registered by name; ten crates compile
  in parallel. `tests/structure.rs` holds the layout
  (`placers_live_by_theme_a_module_each`).
* **`placers_kit`** holds the helpers they share, each once: noise (a
  lattice hash, value noise, fractal sums, smooth steps), painting a
  canvas (per-pixel fills, soft blots, colours, decals), placing (open and
  wall tiles, picks, shuffles, salts from a place) and building (geometry
  from triangles, the prop parts (Marmor's and Blender's) and their
  frames). They had been
  copied from crate to crate, up to a hundred times under ten names; a
  placer calls each by its kit name (an alias is left only in the few
  modules where a local of that name would hide it). Some painters are
  still copied between themes (merging them would repaint: queued). It also
  holds what placers of more than one theme share: the wall candidates and
  how a thing is mounted or scattered (`place`), and the families of
  things placed by several themes, each a module (`baking`, `garden`,
  `glass`, `wall_plates`, `wet_floor`, `mirror_frame`, `on_wall`).
* **`placers`** (`crates/placers/` itself) registers them all
  (`register_all`): the one list the executable and every test that
  builds a level use. Its `tests/fingerprints.rs` hashes what each placer
  makes (nodes, geometry, materials with their shader patches and
  uniforms, texture pixels, interactables, sound anchors, the draws it took
  from the level's stream; before and after use) on the smoke levels, four
  runs each, against `tests/fixtures/fingerprints.tsv`, compared placer by
  placer; it also runs each placer's first placement on a fresh thread
  (it must make the same: nothing hangs on what was built before) and
  fails on a per-frame draw during a build.
* **`jahamun`** is a place made apart from the levels: the Jahamun
  Tunnel in Seoul at night (the approach to its portal, the long stairs,
  the walkway inside behind the glass), built in Blender from numbers with
  its light baked by Cycles (`assets/src/jahamun/`), its set file and CC0
  photographs embedded. It reads only `engine` (no window, no device, no
  random draw, no clock); the game takes it as the run's way in, laid as
  a ring with no end (`modes::tunnel`, `docs/design/WAY_IN.md`); its own
  binary walks it as it is, 485 m to the far gate, or renders its views
  headless (`cargo run --release -p jahamun`; its
  [`README.md`](../../crates/jahamun/README.md)).
* **`backrooms`** is the executable: it registers the placers (`placers::register_all`), reads
  its command line (`args/`: a tool family a module, each holding the fields
  its flags set and their parsing; every option in [`BUILD.md`](BUILD.md)),
  runs the window loop, turns the game's state into render calls, and has
  the headless modes (`--screenshot`, `--dump-level`) and the whole-game tests.
* **`xtask`** is the project's automation (`cargo xtask …`: the checks,
  the goldens, the bench, the asset pipelines, the voices, the
  cutscenes, the visual playtest, the bundle, the agents' hook).

Beside the crates: `assets/src/` holds the sources the asset pipelines
build from (the Marmor and Blender scripts of the props, the Blender
scripts of the bodies, the CC0
photographs' sources and how they are prepared, the Jahamun Tunnel's
bake, the cutscenes, the
voices' personas and lines; `assets/README.md`),
`tools/voice/` the voice pipeline's Python tools ([`VOICES.md`](VOICES.md)),
`perf/` the bench's history ([`PERF.md`](PERF.md)), `packaging/` the app's
`Info.plist` and icon, and `docs/` the docs, sorted by kind
([`../README.md`](../README.md)).

## The game crate

| Module | Responsibility |
|---|---|
| `base` | `Game` (all state in one struct), constants (`config`), the random streams (`rng`), numeric helpers, shared record types, per-weather tables, the prop position registry |
| `level` | `archgen`: the zoned layout of a level (archetypes, walls, partitions, rooms, ceiling heights, solids for collision and sight; the ground a tile stands on where floors have height: a floor, a void, a stair, a mass); `building`: the Building's floors (levels 1–3): a lattice of platforms, walks, flights and voids, its cells and door, and the navigation measures; `scp`: which anomaly appears on which level of a run |

| `world` | Grid and collision queries, the partitions that lean (`angled`), zone purposes (`purpose`), regions, and the world build (`build`): floors, panels, core props, the themed placer passes, settling, placement, walls and ceilings, the lamps by kind (`lamps`), the facility's architecture (`lining`: the Utility Halls' sprayed lining, haunches and runs, and which surface each zone is drawn in; `halls`: the Habitable Zone's capitals; `drops`: the railed drops cut into some halls' floors, wall tiles whose solid is a void; `vaults`: the facility's vaults, an archetype of its own (`level::archgen::FACILITY_ARCHETYPES`, picked by a zone's shape on the facility's deep floors), their arches, lamps on cords and the draught they lean in; `pits`: the pit halls' tanks, drops of their own with their water, wet bands and columns; `sunken`: the rooms’ sunken bays, a floor’s one height below 0 reached by its concrete stair (F15); `plant_runs`: a plant's runs where they are not the Utility Halls', a duct and a cable tray mid-bay in the Habitable Zone's halls, from the floor as it stands on a stream of its own; `station_runs`: the Electrical Station's, along its corridors' straight walls (found through the solids: one face from a switch's foot to the slab, the run's room clear), a ladder tray on brackets and a bank of conduits on the same posts, into the brick at their ends, pull boxes and switches, on a stream of its own; `vault_runs`: a vault's pipe run along a wall under its springing, on brackets hung from posts, lettered by `steel_paint`, laid with its arch (its cobwebs on that side cut short at the pipes); `steel_paint`: the paint on the facility's steel, each pipe's legend in the era's scheme (its band, words and arrow, painted once a thread from a seed of its own) and the rust come through where forms meet, at pipes' joints and clamps and at rail posts' feet and joints, on a stream of its own), freezing static objects, instancing, culling; the Building's floors as built (`building`: slabs, flights, parapets, masses, lamps, the door, pickups) and dressed (`building_dress`: cells and their hermetic doors, each leaf stopping a body wherever it stands and moving you aside as it swings, sealed doors, the galleries above and below, which windows are lit, storey numbers, loudspeakers, the Well's lift cage, each place's own); its faces with their windows (`facade`: the Well's block a skin of panels a panel deep over its masses, drawn that far back, each panel's opening with its reveal, a Soviet window, glass, a drip and a room behind, a storey's place a door's or a window's, never both; the door's stair tower's windows on every floor; instanced, its frames as detailed as a walk is near); a knock at the Well's sealed doors (`knock`: who answers and what is pushed out, the wrong door's knock back and the siren it calls, planned after the build on a stream of its own); the self-assembly (`assembly`) and the figure across the void (`far_figures`: its body, one piece of `bodies.bin`'s "far_figure", its perches, where it can be seen from, and its standing, turning and going, on a stream of its own) |
| `assets` | The embedded prop and creature meshes (`assets/*.bin`), fitted to each placer's size; the creatures' bodies (`assets::bodies`: skeletons and the meshes bound to them, `bodies.bin`) |
| `placers` | The kit placers build with (`canvas_tex`, `pg`, joints, shared materials and tables) |
| `core_props` | The props every level needs: the exit, pickups, notes, switches, the pool, the vacuum, the safe room, elevators, holes, barricades, the blast doors (`blast_door`: in the facility's doorways after the barricades, on a stream of their own, a shut one a barricade, an open one's wall and leaf stopping a body and a look; their concrete laid with the architecture), weather extras; the vending machine (`core_props/vending/`: its body from the Blender parts merged by material, its goods and what is printed on it, its rules; `docs/design/VENDING.md`); the windows (`core_props/window/`: chosen in the build, finished on the final walls with their openings cut out of the drawn walls, built from the Blender parts, and what they look out on, its lamp and the light it throws in; `docs/design/WINDOWS.md`) |
| `entities` | The creatures: rigs, skinning, animation, AI, voices, and the pacing director (`director`); a body built from `bodies.bin` and posed by aiming bones (`body`); the brain every creature of the redesign shares (`brain`: modes, percepts, awareness, memory, orders; `docs/design/ENTITIES.md`) |
| `anomalies` | The Showroom (a store that closes at night), the Borrowed House, the human rig they share |
| `modes` | The Stairwell and the Loop: self-contained spaces with their own movement, entered from a level |
| `world::corridor` | The way in's corridor on the Building's first floor: built from the set's photographs, its light and plant, the two fronts; its beats in `audio::asides` |
| `player` | Movement, stamina, sanity, flashlight, items and actions |
| `audio` | Sound effects and persistent beds (`sys`), the spatial soundscape, the ambient event driver |
| `visuals` | Lighting (the place-based light map, pooled lights, fog; `occlusion`: the level's shape in it, for the corners), the rooms' painted surfaces (`textures`: the wallpaper canvases over a photographed woodchip paper substrate, their patterns and palettes; `surfaces`: one JPEG for every kind and grime, loaded by `photo::ROOM_SURFACES`), the photographed materials (`photo`: the Building's kinds and what is behind its windows, the Lobby's carpet and ceiling tiles, the shared painted steel, wood, water and kraft, the pool room's tile, the doors', the blast doors' and the barricades' surfaces, the facility's runs and the details laid over the matte kinds; the module's own words list them, so this row does not), sprites, the props' material pass (`prop_look`: muted colours, real highlights instead of glowing "shine", wear), the small things' contact shadows (`contact`), the low-sanity colour filter |
| `ui` | The HUD and menus: an element model with CSS-like styles and classes (`model`), the HUD logic (`hud`), the journal's lore (`lore`), the three typefaces and their CoreText metrics (`faces`), the menus and their painter (`menu`, `screens`), the HUD at rest (`rest`: what shows when, and the building's sentence case), the notebook as paper (`paper`), and the painter that turns elements into composited layers (`draw`) |
| `cutscene` | Cutscenes as data (`docs/design/CUTSCENES.md`): the library, compiled from `assets/src/cutscenes/*.toml` by `cargo xtask cutscene write` into one bundle (`assets/cutscenes.json`, every field written out) and parsed strictly; the rules a cutscene keeps whatever the game around it (`shape_problems`, also run by `backrooms --cutscene-check`); the camera's curves (eased keys, a centripetal Catmull-Rom spline, angles the short way round, a sway with no random draw); the player (`play`: one at a time on a clock of its own, anchors, the blend envelope over the gameplay camera, hands taken, live and held worlds, break-off, skip) and what a cutscene may name (`cues`: sounds played from places, events, asides) |
| `session` | Start-up (`boot`), the per-frame update, input handling (`input`: the one binding table, held keys firing once, the crouch latch, the spent-run lockout, the early-E buffer; `settings`: what the player set, kept apart from the save, and the keys as rebound; `docs/design/UI.md`), and the game flow: levels, saves, death, the menu; `anchor`: a floor's start, the one way play enters a floor and the state a replay starts it from |
| `story` | M.'s descent: where her camp is on each floor, the walk she took and the trails that are not hers (`plan_story`, pure), her camp and her sheets (`dress`), her notebook (`notebook`), and the end of her story on level 13 (`ending`) |
| `replay` | Recording and replaying play (`docs/engineering/REPLAYS.md`): the input events, the recorder (a segment at each floor entered, from its anchor in `session::anchor`), the player that checks the state as it goes, the `OCREPLAY` file, the state hash |
| `debug` | Level dumps for tools and tests, test helpers, the cutscene test engine, and the visual playtest (`tour`, `sight`, `things`, and `doors`: every door walked up to from every side, a body or an eye that gets into one a finding: `docs/engineering/VISUAL_PLAYTEST.md`) |

### One frame

`backrooms` calls `Game::frame(dt)` (`session::frame`), which runs the
scheduled callbacks and then the update in a fixed order: player, entities,
the pacing director, anomaly, prop culling, lights, HUD (which also runs the
prop animators), dust, the sanity's overlays, reality glitches, the flicker wave, ghost
footsteps, guide arrows, the vacuum and the broken elevator, sanity effects,
ambient sound and the soundscape. Inside the Stairwell or the Loop the mode's update replaces
most of that. A cutscene (`cutscene::play`, `docs/design/CUTSCENES.md`) wraps play's
update: `cutscene_pre` puts back the gameplay camera of the frame before
(the player's update eases its roll and field of view from the camera as
it was), play draws its camera, and `cutscene_post`, after the director
and your asides, mixes the cutscene's camera over it and runs its cues;
one that holds the world runs only your body (still), the prop cull, the
lights, the HUD, dust, the overlays and the place's sound. The app then asks for the render globals (background, fog, the
light map, the colour filter) and the HUD layers, and renders.

### Building a level

`init_level(n)` (`session::flow`) draws everything a level is made of from
one random stream seeded with `seed_for_level(run_seed, n)`. Levels 1–3 are
the Building's floors (`level::building::generate_building`, then
`world::building`; the dressing draws from a salted stream of its own, and
nothing walks there); on the first floor of a run that came through the
way in, the generator pads a block of building onto the arrival's back and
cuts the way in's corridor into it (`level::building::CorridorPlan`),
which `world::corridor` builds (the set's photographs lit by the engine,
its plant, its signs, the shut door) and the floor keeps as its own; from
level 4 the rooms are built as below, their
layout, rot and creatures counted by `rooms_depth(n)` (the Lobby is depth 1):

1. `generate_layout` (`level::archgen`): zones, walls, rooms, ceiling
   heights (neighbouring zones of one archetype share theirs). Its solids
   are then given the partitions that lean (`world::angled`, rooms R4):
   now and then a straight run of thin partition with a free end turns a
   few degrees about the corner or wall it starts from, inside its own wall
   tiles, on a salted stream of its own per run; in the solids a staircase
   of short boxes inside the drawn wall (`BOX_ANGLED`) stands in for it, so
   collision, sight, sound and the light map read it as any wall.
2. `build_world` (`world::build`): zone purposes (`world::purpose`: zones of
   one archetype that open into each other form an *area*, and each area is
   given one purpose — a primary prop theme weighted by what its archetype
   welcomes, sometimes a compatible second theme, whether the building's own
   fittings are there, or nothing at all), regions and their lighting and
   grime (one per area, a big lone zone split in two along an inner wall, so
   wallpaper, grime and darkness change at walls between places), floor and
   ceiling panels, the core props (each kind in the zones it belongs in,
   some in rows), the store or house if this is their level, the themed
   placer passes in a fixed order (each placer only sees the zones whose
   purpose welcomes its theme), settling props on what is below them and
   onto the walls' real faces (turned with a partition that leans),
   then her camp and her trail (`story`: once settling has made the walls
   final, so its sight lines hold; on a salted stream of its own, so no
   checkpoint moves), resolving overlaps (`world::placement`), walls (a seam wall between two
   regions drawn in two halves, one per side; a leaning run as its boxes
   turned) and ceilings, the lamps by kind (`world::lamps`: tubes, a tall
   hall's high-bays, the tunnels' jar lamps), the facility's architecture
   from the walls as built (`world::lining`: the Utility Halls' haunches,
   bolts and the runs on their crown; `world::halls`: the Habitable Zone's
   capitals; `world::drops`: the drops cut into some halls' floors, planned
   before the floor is built and drawn here; `world::vaults`: the vaults'
   arches and the cobwebs in their corners, planned with the layout (the
   passages' low ceilings, the draught's way) and their lamps hung on cords
   in `lay_panels`; `world::pits`: the pit halls' tanks, planned with the
   drops and drawn by `lay_drops`: their water, the band of their walls
   wet above it, their columns), then freezing
   static objects, merging repeated meshes into instanced meshes
   (`world::instancing`) and building the cull list.
3. Spawning the creatures.
4. Fitting the level to the run's progress, outside the seeded stream: the
   build ran as a new run would (with nothing read), so a retry or a
   Continue is the same place; then the notes already read are swapped for
   unread ones on a salted stream of their own (`fit_lore_notes`).

The build records a checkpoint (label + draws so far) after every phase and
placer pass when tracing is on; the reference-level test compares these.

## Creatures and pacing

The creatures (`docs/design/ENTITIES.md`: the Hound, the Smiler, the Watcher, the
one in the corner and the Reader) run one brain (`entities::creature`,
`entities::brain`; `entities::ai` keeps only the shared steering, the
update loop and the screen's pressure, and the anomalies' staff and
shadows, which keep their own rules on the procedural human rig; since
E9 the staff's body is made for that rig, `anomalies::rig::bind_figure`,
`assets/src/creatures/figure.py`, and the shadows keep their old
body): one
`Mode` at a time (idle, roam, alert, search, stalk, hunt, strike, withdraw,
...), changed only by a rule of the kind and logged with its reason;
percepts computed once a frame (hearing along the way it would walk to you,
`path_distance`, not through walls); awareness that fills from the senses
(from 0.3 the tell, at 1 sure); the director's wishes as orders. Fairness is
shared code no kind can skip: a strike needs two tells you could perceive
in the last 20 s, not the level's first 30 s, and not the 2 s after any
notice; the first contact of a kind in a run knocks you down and sends it
away for 45 s (a second in the same peak, or one on a spent nerve, kills);
a spent nerve is the creatures' doing alone (a dark zone takes it no lower
than `player::DARK_FLOOR`, 40, and gives it back up to that);
chases are capped below your sprint, bursts at 7 m/s over 4 m. A kind is
its data and its own `think`, `animate` (on a body from `bodies.bin`) and
`voice` (`entities::hound`, which hears; `entities::smiler`, which sees
your lamp and loses you in the dark; `entities::watcher`, which moves only
unseen, its poses morphs of one sheet, among furniture under the same
sheets; `entities::corner`, placed after the build and never sent, woken by
your eyes on its face; `entities::reader`, placed beside paper lying about,
which sees you over its page and must stop to read any sheet on the floor
near it, in a mode of its own, `Read`). What a placed creature does far
from you draws nothing from the per-frame stream (its making on a seeded
stream of its own, its choices on its own `SplitMix64`).

A kind's body moves by **clips** (`entities::motion`): its library
(`assets/motion/<kind>.motion`, embedded; made in the lab by
`lab/motion/motion.py bake` and copied in by `install`) holds a person's
motion as NVIDIA's 30 SOMA joints in the creature's frame, the root's path
and six contacts (each foot's heel and toe, each hand; on all fours the
knee stands for its foot). `motion::retarget` lays a frame on a body as each
segment's turn away from the library's neutral stance (the stance the body
is bound in), then solves the legs (and on all fours the arms) onto where
their ends stand. `motion::anim::Anim`, kept in the creature, plays what
its kind's `pose` picks (`Pick`: a clip, how much of each part takes the
mocap, whether it travels, holds, is scrubbed by a rule's clock): blended
from the last, played to the speed it is measured moving at (a pace and a
stride shared by `cadence`), held and snapped (the body lags its root while
held, nothing of it reaches the world), each foot locked to the floor while
the clip says it bears weight and stepped when it lets go or is stretched. A kind sets its posture (`Retarget::upright`: each
bone of its trunk turned part of the way from its bound stoop to the
vertical) and its weight (`Anim::mass`: each footfall sinks the pelvis,
critically damped).
`<kind>::animate` reads the game (`motion::with_anim`: the mode, your eye,
over your body or not, and anything of its own, its page, its window) and
calls `<kind>::pose`, which the lab (`lab/viewer`) calls too: the lab shows
exactly what the game does. A pose is a function of that and the
creature's own seed (from where it first stood): no game stream, no clock.
What its rule reads of its body stays in the game (the one in the corner's
head turn, `corner::head_turn`; the Hound's footfalls, from its locks, each
burst's noise from a point of its own, `Soundscape::burst_from`, so how
many fall draws nothing from the per-frame stream).

Who lives on a level is its **ecology** (`Game::ecology`, by its places,
no draws): one on the Lobby, two at depth 2, three deeper; the Smiler
where it is dark, the Watcher among furnished rooms, the Reader beside
paper, the Hound anywhere, each put in its own kind of place
(`spawn_entities`; the Reader after the build, `reader::place`; the one behind the glass behind a window, `glass::place`). **What
they learn** (`creature::LEARNS`): a run counts your habits with each kind
(`creature_habit`); at its count a kind learns one new behaviour, at most
one kind a level, shown the first time where you can see it
(`creature_may_show`); the ledger (`RunMemory`) is saved with the run.

Above them, the **director** (`entities::director`) shapes each level into a
cycle, after the AI director designs of horror games (a menace gauge that
backs the threat off after a peak; build-up, peak and relax phases):

| Phase | What happens |
|---|---|
| Calm | Nothing is sent after you (45–80 s on the first floors of the rooms, shorter deeper down; 110–150 s for the first on level 4, the Lobby, while M.'s camp is there to find). Taking her page cuts it to 4–9 s (`director_wake`). Nothing walks the Building's floors (levels 1–3) |
| Build | One creature is sent (the nearest of the Smiler, the Hound, the Reader, now and then the Watcher; not the one sent last time when another can go; sent from further than 60 m along the level, it is first moved, out of your sight, to 30–45 m: `bring_nearer`). It is steered toward your part of the level, to tiles you cannot see in a circle round you that tightens as the build-up goes on (16 m out at first, 3–8 m at the end). Its sounds far off, then the lights over it stuttering, then quiet as it closes in (its signs only within 40 m). If the time runs out it is told where you are (`Order::Seek`, taken as a hint every few seconds) and gets a last stretch of up to 25 s to come and look. Three in ten build-ups end in nothing: one sign, six seconds of quiet, and it goes its way (never one her page or a false trail called) |
| Peak | Something hunts you, or searches close by. The menace gauge fills with closeness and sight; once it is full and you have broken away (nothing hunting you within 8 m or in sight) for a few seconds, or it is half full again and the hunter is not on top of you, everything after you is sent away: each withdraws as soon as it no longer has you (a chase stays its own until its rule loses you), and one sent away, finishing its chase, starts no new peak |
| Relax | The creatures keep away and hear less for 25–45 s |

On the Building's floors nothing walks: the director runs the
**self-assembly** there instead (`world::assembly`), in the same phases,
so the log reads alike: calm (the quiet), build (the siren from the
loudspeakers, the fog rising from far below toward the lowest walk in 21
s), peak (the fog among the walks at 1.2 m/s, then at its crest for
7.5–11 s), relax (it sinks at 2.4 m/s; the all-clear), and calm again for
37–58 s (the first quiet on a floor 47–65 s, on the first floor 60–80 s
while her camp is there to find). Out in it the mind drains and you die (`assembly`);
sealed in a cell (its hermetic door shut by its wheel) you are safe. The
lamps under its surface go out, and with your eyes under it the fog is
what you see (the camera is in that place). Her page sounds the siren.

The Watcher keeps the rhythm too: unless it is the one sent, it stands
where it is, among its furniture. Sent, it closes the gap while you look
away (and after a while unseen it is simply nearer); its touch (a blow to
your nerve) is that build-up's climax, after which it falls back. Its touch
kills only a mind already spent (`creature::SPENT`), and never at a
first meeting.

The director publishes `tension` (how close the threat feels: the drone, the
heartbeat, the breath and the vignette follow it) and `hush` (how quiet the ambience
should be), and plays the sting the first time you lay eyes on each kind of
creature on a level. It runs on the native random stream, so it never
affects a level's build.

## Determinism

* Everything a level is made of comes from the seeded stream (`rnd()`,
  `rand1`, `rand2`, `irand`, `choice` in `base::rng`) inside `with_seed`.
* Per-frame randomness (flicker, AI wobble, sound variation) draws from the
  native stream, so it can never shift a level's draws. Anything cached
  across levels (the canvas inside `canvas_tex`, the textures and surfaces
  painted with it) draws from a stream of its own (`with_own_stream`), so
  it shifts neither the level's draws nor the frames after it, and comes
  out the same whenever it is made.
* Numbers are `f64`; buffers the GPU reads (positions, instance data) are
  `f32`. Helpers whose exact result matters are in `base::numeric`
  (round-half-up, NaN-propagating min / max, a compensated hypotenuse, exact
  fixed-point formatting).

## Rendering

`Renderer::render(scene, camera, globals, overlays, target)` in
`crates/engine/src/render.rs` is a compatibility facade over `engine::gfx`
(`FrameStyle::Legacy`): it keeps the game's scene traversal, caches and frame
statistics, translates the scene graph, lights, materials and overlay layers
into a `gfx` frame and renders it synchronously through the backend.

1. **Collect:** a traversal of what is drawn, with frustum culling
   (bounding spheres; instanced meshes use the union of their instances'
   spheres), opaque and transparent lists sorted by render order, depth and
   material. A node is drawn when it and every parent are `visible` (the
   game's: a pickup taken is hidden) and not `culled` (the prop cull's, a
   few times a second, by draw distance): two flags, so the cull never
   shows what the game hid (GitHub issue #12: with one, every pickup taken
   came back within a fifth of a second). A mesh with a level of detail
   (`Node::lod`, a band of distance from the camera to its origin) is drawn
   only inside its band: a creature's near meshes and its far ones
   (`entities::body`, `LOD_FAR`) share an origin, so exactly one of each
   pair is drawn at any distance.
2. **Lights:** ambient and hemisphere light become the frame environment;
   local point and spot lights (up to `MAX_LOCAL_LIGHTS` = 1024) and up to 4
   directional suns are packed once per frame. Opaque deferred surfaces use
   the tile-clustered grid (16×16 px tiles, up to 96 lights per tile); forward
   Lambert and Phong draws keep the old per-draw list: the nearest 96 local
   lights whose reach touches the draw's bounding sphere (point lights first,
   then spots), so a scene with hundreds of lights never loops over all of
   them per pixel.
3. **Shading:** the old uber-shader's surface model, split between the
   deferred pipeline (`legacy_gbuf_fs` prepares opaque surfaces into a
   single-sample G-buffer and `legacy_lighting_fs` lights them) and the
   forward shader for transparents, sprites, points and lines; material
   kind, maps, vertex colours, instancing, skinning, morph targets, fog, the
   light map, patches and wear all keep their formulas. Lambert and Phong are
   lit per pixel; lit surfaces lose indirect light toward the floor under them
   (the light map's A: each place's floor height, so on any storey; none
   over the void; on the Building B says which places have a floor, and A
   over B is the floor of the part of a filtered sample that has one; a
   thing that takes wear by use stands on its own) and, in the rooms, in
   corners where walls meet each
   other, the floor and the ceiling (its G and B; all three
   `visuals::occlusion`, read from the sample its indirect light already
   takes, no texture read of their own), and roll
   their highlights off with a soft shoulder; materials with `wear` (the
   props, see `visuals::prop_look`) get value-noise mottling and grime near
   the floor, and with `wear_use` wear by use, from what the shader already
   has (no texture read): dust on what faces up, the floor's grime at the
   foot, scuffs, and convex edges (the normal's change over a pixel)
   rubbed and chipped. How much a thing is handled and chipped, and the
   height of the floor its low bands are measured from, are the object's
   own (`scene::UseWear` on the node, set by `settle_prop_looks`; in the
   object uniform, or per instance in vertex buffer 15 when instancing
   merged different things), handed flat from the vertex to the fragment:
   a material is shared by many things, and some across levels. Fog is
   exponential-squared and applied after the sRGB encode. A small thing
   on the floor that never moves has a contact shadow
   (`visuals::contact`): a soft dark shape laid on the floor round the
   outline of its foot (at most 16 corners), unlit black with its alpha in
   its vertex colours, one mesh a 10 x 10 tile chunk, made once a level
   from where the things settled (no texture read, no random draw); past a
   thing's draw distance, or once the game hides it (a note picked up),
   the prop cull draws its chunk without it.
4. **Patches** (`material::Patch`): the place-based light map (RGBA, 8
   texels a tile: the light, how open each place is, its ceiling or on
   the Building whether it has a floor, its floor; all but the light made
   once a level, `occlusion::LightShape`, so a lamp switched off only
   repacks the light),
   world-space architecture UVs with a photographed detail over them
   (`ArchDetail`, the rooms' surfaces: `visuals::photo::arch_detail`), skin detail, the smiler's eyes, the watcher's sheet,
   the shadows' smoke edge, the stairwell face; a window's view
   (`WindowView`: a panorama traced per pixel onto a ground disc and a
   dome round a point outside the glass, its lamp's pool and halo) and its
   glass (`Glass`: Fresnel, dirt, milk, mist). A material may also be drawn
   *beyond a window* (`Material::portal`, the `PORTAL` constant): what lies
   past the window's plane is slid along each eye ray onto a thin slab in
   front of the view, clipped to the opening and lit by the view's sky, so
   real geometry stands out there and is hidden by what is before the glass.
5. **Composite and overlays:** the lit scene (RGBA8, single-sampled) is
   edge-resolved by a light FXAA and graded by `legacy_composite_fs` (a
   little less saturation, a gentle S-curve, the lens vignette) with the CSS
   colour filter matrices applied afterwards, then each HUD layer is drawn by `overlay.metal` (image, fill,
   radial gradient, aberration) with its blend mode computed exactly in the
   fragment shader (Apple GPUs read the framebuffer there). The whole frame
   is one command buffer; mipmap chains for newly uploaded textures are
   generated together in one blit command buffer committed before it.

GPU resources are cached by id and version and released through weak
references when the scene drops them (the facade sweeps its tables every 120
frames and prunes the backend with `retain_resources`; the instance buffer
cache is keyed by `InstanceData::version`). CPU morphing and skinning are
baked into mesh vertex buffers in the old order.

The legacy-compatible backend is single-sampled rather than the old 4× MSAA
(a light FXAA edge resolve in the composite stands in for multisampling, so
golden frames differ only in subpixel edge aliasing), and selects opaque
lights per tile instead of per draw. `FrameDone::commit`/`waitUntilCompleted` are
no-ops (the facade waits synchronously); `FrameDone::seconds` and
`FrameStats::gpu_ms` report Metal's real command-buffer GPU time, falling back
to wall time when unavailable, while `RenderInfo::frame_ms` stays wall time.

### The gfx layer and the Metal backend

`engine::gfx` is the renderer, built behind a narrow platform seam so that a
future backend (a wgpu port, another OS) does not require rewriting the scene
or frame code. `crates/engine/src/render.rs` is a compatibility facade over
it; there is no second renderer path.

- `crates/engine/src/gfx/backend.rs` — the object-safe `Backend` trait:
  `create_target`, `render`, `render_overlays`, `render_native` (draw into a
  caller-owned platform texture: the window drawable or an offscreen target)
  and `read_target` as sRGB RGBA8, plus `retain_resources`.
  `crates/engine/src/gfx/mod.rs` owns render targets and prepares frames
  (`Scene::prepare` in `crates/engine/src/gfx/frame.rs`: camera matrices,
  world-space frustum culling, draw bounds spheres, deterministic draw order,
  light packing up to `MAX_LOCAL_LIGHTS` (1024) local lights and 4 suns, up to
  4 spot shadow slots, tile grid and particle lists).
  `crates/engine/src/gfx/scene.rs` is the platform-neutral scene model (PBR
  and legacy material fields, meshes, batches, lights, particles) and
  `crates/engine/src/gfx/overlay.rs` the overlay operation list. Nothing
  outside `gfx/metal/**` names Metal or `objc2`;
  `crates/engine/tests/gfx_backend_boundary.rs` holds that rule mechanically
  and also checks that `lab/engine-demo` stays neutral.
- `crates/engine/src/gfx/metal/` — the macOS backend: one MSL source
  concatenated from `crates/engine/src/gfx/metal/shaders/common.metal`,
  `gbuffer.metal`, `tile.metal`, `ssao.metal`, `lighting.metal`, `ssr.metal`,
  `water.metal`, `particles.metal`, `fog.metal`, `post.metal`, `legacy_common.metal`,
  `legacy.metal` and `overlay.metal` (compiled with fast math off), with two
  frame styles sharing caches for meshes, textures, samplers, targets, passes,
  materials and instance buffers (newly uploaded mipmaps are generated together
  in one blit command buffer committed before the frame's command buffer):
  - **PBR** (`FrameStyle::Pbr`, the demo and `gfx` tests): shadow maps, a
    G-buffer with three RGBA16Float targets + Depth32Float, tile light
    culling compute, SSAO and bilateral blur compute, deferred lighting, SSR,
    a water pass (`water.metal`: the lit frame and the opaque depth are
    copied, and every `Material` with `WaterSettings` — a forward-list
    surface — is drawn over the frame from the copies: the scene behind it is
    read where a ray bent by its ripples' normal meets the bottom's plane and
    absorbed along that path per channel, the caustic web thrown on the
    bottom, a Fresnel sheen from a mirror ray walked through the opaque depth
    and the hemisphere where it leaves the screen, the tile grid's lights
    glinting on the ripples; it writes the surface's depth and clears the
    pixel's SSR so the combine adds none of the bottom's; a material's detail
    map, if it has one, is a fifth G-buffer map multiplying the albedo at
    another scale; `FrameSettings::shadow_softness` is the shadow filter's
    spread), stateless compute
    particles drawn as additive billboards with soft depth
    fade, half-resolution volumetric fog raymarch with shadow shafts,
    combine, bloom extract/blur, composite with ACES tonemap and
    contrast/saturation/temperature/vignette. A planar reflection when
    `FrameSettings.planar` names a water plane (its equation, `a b c d`;
    the game sets none): the scene mirrored about it — the camera under the
    plane, nothing below it drawn — into a G-buffer at half resolution, lit
    into the planar texture, which the water pass samples along the reflected
    view, bent by the ripples and softened at the frame's edge (the mirrored
    frame misses what the camera's own holds; and only a surface on the plane
    takes it: the plane's height is in the frame, and the water pass compares
    the surface's). The room probe is bound to the main lighting pass as well
    as the mirrored one (it had reached only the mirror: no metal mirrored the
    room until it did), and a diffuse face takes the room's light from it too,
    read coarse along its normal at three quarters — the water's teal from
    below, the cream walls round, the panels above. `OC_PLANAR_DUMP=<path>`
    and `OC_RG_DUMP=<path>` write the mirror's lit frame and the mirrored
    G-buffer's albedo as raw RGBA16F at half resolution, to see what the water
    is given to mirror. A surface whose mesh carries
    its waves in two parts (`Material::water_wave`: the heights' cosine part
    in `position.y`, the sine part in `normal.x`, the slopes in `normal.yz`
    and `uv`) is blended in the G-buffer's vertex stage by the frame's water
    phase (`FrameSettings::water_phase`), so it moves every frame from one
    mesh; `FrameSettings::ripples` (eight: x, z, age, amplitude) are ring
    waves bent into the water's normal in the water pass, the first crest at
    a hull. A mesh with per-vertex colours (`Mesh::with_colors`,
    `Material::vertex_colors`) multiplies the albedo: a thing modelled of
    coloured parts. A light with `caustics`
    (`Light::with_caustics`) lays its web over what it reaches in the
    lighting pass: the map at the lit point's world xz over its repeat, on
    upward faces only, the grey leaving the light as it is (at most four a
    frame, their maps at textures 9–12, their repeats in `caustic_rep`).
  - **Legacy-compatible** (`FrameStyle::Legacy`, the game; in
    `crates/engine/src/gfx/metal/legacy.rs`): a single-sample deferred pass —
    `legacy_gbuf_fs` writes five RGBA16Float targets (albedo + alpha, world
    normal, emissive + lit flag, specular + shininess, aux = material slot,
    floor height, specular strength, beyond distance) plus Depth32Float, with
    micro relief from a colour map's luminance added to the normal for opaque
    mapped surfaces; `tile_cull` builds a 16×16 px tile grid in compute (8×8
    threads sampling 4×4 depth samples, up to 96 lights per tile,
    `TILE_STRIDE` = 97 shared with `gfx/frame.rs`); when SSAO is on,
    `ssao_main` and `ssao_blur` darken the indirect diffuse light (the
    geometric normal for the light map, hemisphere and corner occlusion is
    reconstructed from depth, so the micro relief never shifts those samples);
    `legacy_lighting_fs` evaluates the tile grid's lights (Lambert diffuse,
    energy-normalized GGX specular for Phong, ambient specular from the
    hemisphere/light map along the reflected view), glass, the film shoulder,
    portal haze and fog after the sRGB encode into `legacy_lit` (RGBA8);
    `legacy_ssr_fs` traces glossy opaque Phong pixels (glazed tile, wet floors,
    paint, chrome, props) through the depth buffer and blends the reflection
    from `legacy_lit` into `legacy_scene` when SSR is on; a forward pass draws
    transparents, sprites, points and lines over that scene with depth testing
    against the opaque depth, Lambert/Phong draws reading their per-draw light
    list from buffer 6 and translucent Phong surfaces (the pool's water) taking
    the same screen-space reflection; a material with `WaterSettings` (the
    facade's `Patch::Water`) is water seen through in that pass — the lit
    scene behind it read where a ray bent by its normal meets the bottom's
    plane (the opaque depth behind), absorbed along the path per channel, the
    blend adjusted by what it would otherwise keep so it lands the bent
    sample, a grazing ray unbent (the legacy lighting does not read a light's
    caustic web); `legacy_composite_fs` applies an FXAA
    edge resolve, the grade and CSS colour filter; mipmapped linear textures
    are sampled with at least 8× anisotropy;
    `overlay.metal` draws the HUD layers with per-op blend modes computed in
    the fragment shader (overlay images are uploaded and cached by id and
    version). The facade's scene preparation, surface formulas, patches, light
    map, fog, grade and overlay blend math keep their formulas in
    `legacy_common.metal`/`legacy.metal`.
  Read-back uses `getBytes`; `FrameStats` reports draw calls, triangles,
  points, lines, lights, shadow maps, particles, passes, wall `frame_ms` and
  GPU execution time `gpu_ms` (Metal command-buffer start/end timestamps).
- **Determinism:** scene preparation, particle generation, CPU morph/skinning
  and all post math are pure functions of the scene, camera, frame settings
  and `time`; the same inputs produce pixel-identical targets (asserted by
  `crates/engine/tests/gfx_metal.rs`, which runs a small lit scene offscreen
  and skips when no Metal device is present).
- **Demo:** `lab/engine-demo` (a separate lab workspace crate, never built by
  the game's check or bundled) builds four sets — a lobby, a facility, a
  material showroom and a seeded gallery — from the game's own prop part
  meshes and photographed surfaces, renders thirteen stills offscreen and
  writes PNGs, a contact sheet and a manifest to the untracked
  `target/scratch/engine-demo/`:

  ```sh
  cd lab
  cargo run --release -p engine-demo                  # all four sets, 1600x900
  cargo run --release -p engine-demo -- --set gallery --seed 7
  cargo run --release -p engine-demo -- --list
  ```

  The demo depends only on `engine` and `game` (no `objc2`, no windowing
  crate) and reads the game's asset files as data. Its library is the kit a
  set is built with (geometry and prop parts, poses, surfaces and map makers,
  the seeded generator, the contact sheet), and the Poolrooms
  (`lab/poolrooms/`, made by the `make-set` skill) is the first set on it:
  painted tile and water on the same layer, as stills, a headless walk and a
  window to walk in (`lab/README.md`). The game renders through
  `engine::render`, a compatibility facade over this backend's
  legacy-compatible style.

## UI

The HUD is an element model (`ui::model::UiModel`): text, classes, inline
styles in CSS syntax (`background`, `opacity`, `filter`, `transform`, …) and
display state, changed by game code exactly like any other state. `ui::draw`
lays the elements out, paints each one into its own cached canvas (repainted
only when its content changes), runs style transitions and keyframe
animations, and hands the app a list of `HudLayer`s (canvases, fills and
radial gradients with blend modes) for the compositor. Clicks are answered
by `hud_hit_test`.

## Audio

`game::audio::sys::AudioSys` owns the persistent beds (drone, hum, room
tone, the breath, rain) and every sound effect (`sfx_*`), all
synthesized. `audio::soundscape` handles spatial voices, zone reverbs and
footsteps; `audio::ambient` schedules the ambient events of each weather,
plays each prop sound from the nearest prop in earshot (level by distance,
pan by direction, muffled without line of sight), gives every level a few
signature sounds anchored to fixed spots on rhythms of their own (stable
per run seed and level), lets the exit door call from where it stands (a
draught and the sign's relay every 8–10 s, heard from up to 40 m: with the
door's light in the light map, it is how the door is found, since there is
no compass), and starts every cadence part-way through its
interval so a level never opens with everything at once. A signature carries
as far as it would: a slam, a scream or footsteps from 20–55 m, a phone or a
radio from the next rooms, a drip or paper only from close by; each lands
some 6–14 dB over the room's bed (measured by `tests/listen/`). The
weather's own sounds come from places too: each level puts a draught (the
wind, the echoing whisper), a duct (the clatter), a dying fan (the grinder)
and an occupied room (whispers, steps) somewhere of its own, and the
electric crackle and surges come from the nearest light fitting. The rare
events (a knock, a door, a voice, a reality shift…) belong to the run: their
countdowns carry from level to level. The pacing director sets
`Game::amb_hush` to quiet all of it while something comes: the one-shots
soften and hold, the room tone and the lights' own hum sink away, and the
reality glitch and the flicker wave wait. The engine renders the graph in
128-frame quanta on CoreAudio's thread; the game talks to it through a
command queue. A convolver whose input has been silent longer than its
whole response sleeps: its stages are skipped, and nothing is cleared when
it wakes, because by then its buffers are exactly zero and what it gives
is the zero it would have given. An oscillator with no detune skips its
`powf`, and a gain whose parameter is idle and unmodulated multiplies by a
scalar.

The one kind of sound that is not synthesized is a spoken line
(`audio::voice`, `docs/design/VOICES.md`): WAVs made outside the game by
text-to-speech models from a persona's designed voice (`cargo xtask voice`,
`tools/voice/`), embedded with an index of what each line is for
(`assets/voice/lines.tsv`). Your cry for help (`say_cry`) is one of your
lines, chosen by the level and how often you have cried from a stream of
its own, decoded into a buffer once and played into the soundscape's
`world` bus (centred, in the place's reverb); the formant cry `sfx_cry` is
its fallback. Your asides, what you say to yourself under your breath, are
chosen by a director of their own (`audio::asides`, `docs/design/VOICES.md`,
*Your asides*): the game posts an event (`Game::aside`: a use, a subject),
weighed once for its scope (a run, a floor, or every time past a
cooldown) by the run's seed on a stream of its own; an answered one waits
for its moment (`update_asides`, after the pacing director each frame, and
in the Stairwell and the Loop), held while you hold your breath (which the
pacing director answers, `holding_breath`: your cry just gone, something
hunting you or searching near, the stalker close, the place hushed), and
owed to the next event like it if its moment passes; its line is dealt by
the run from the subject's and the use's lines, never one said before in
the run. Its times are a clock of its own, time played. What was said is
kept with the run and saved as each line is said (the save's `asides`).
Both voices play through `play_voice_line`, which draws nothing; a line of
yours is faded out when you begin to hold your breath (`cut_voice_line`).
The breath you hear (`update_breath` → `Game::breath_step`) is the body's
own layer: tired under 30% stamina, afraid with the director's tension (ten
times the tired level), held while `holding_breath` stands, let out as one
exhale in the relief; it draws nothing (`docs/design/VOICES.md`, *The breath
you hear*). The body's own answers (`audio::body`) are made from the noise
loop and plain oscillators — a catch of breath and the swallow after it for
a startle, a swallow or the long exhale for the aftermath — under the same
director's rules as a line (a startle's catch alone is a reflex: it cuts in
over a line of yours and keeps no gap; the aftermath's breath keeps no gap
either, but waits for a line to end), and draw nothing
(`docs/design/VOICES.md`, *The body speaks*).

## Saves

`Game::storage_get / storage_set` keep a small key-value store in
`~/Library/Application Support/Backrooms/storage.txt`; the run (seed, level,
items, lore found, medals) is saved on every level change.
