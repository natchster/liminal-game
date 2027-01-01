# The lab: creature motion, plants and the engine demo

A workspace of its own for **the creatures' motion** (an open motion model on
this Mac, retargeted onto their bodies), **generated plants** (the
office's potted plants, alive, dying and dead) and **the engine demo**
(`engine::gfx`, the neutral graphics layer, shown on four sets built from
the game's assets, and the kit the Poolrooms set is built with), each made
and looked at here first. The creatures'
motion has gone into the game: the clips the pipeline makes are copied into
`crates/game/assets/motion/` and the game plays them
(`entities::motion`, `docs/design/ENTITIES.md` §6); the lab's viewer calls the
game's own code, so what it shows is what the game does. The plants are
still the lab's alone, and the engine demo is the proving ground for the new
renderer (`docs/engineering/ARCHITECTURE.md`, *The gfx layer and the deferred
Metal backend*). The game's build, its check and its fixtures never
read this folder; the lab reads the game's crates and changes nothing in them.

The research behind it: [`../docs/research/character-motion.md`](../docs/research/character-motion.md)
(the motion models, Kimodo and its MLX ports, their licences) and
[`../docs/research/plant-modeling.md`](../docs/research/plant-modeling.md)
(plant generators and 3D models, what neglect does to a plant).

| Path | What |
|---|---|
| `motion/briefs/<kind>.toml` | each creature's moves, one brief a clip, in plain words about a person |
| `motion/` | the pipeline (Python, uv): briefs → NVIDIA Kimodo on MLX → each creature's clip library |
| `motion/clips/` | what it made: `<kind>.motion` (the clips) and `<kind>.md` (each clip's candidates and scores) |
| `viewer/` | `creature-lab` (Rust, the game's Metal renderer): every creature moved by the game's code, the old animation beside it, the plants; a window, or frames offscreen |
| `engine-demo/` | `engine-demo` (Rust, `engine::gfx`): four sets built from the game's prop parts and photographed surfaces, rendered offscreen through the platform-neutral gfx layer and its Metal backend; its library is the kit a set is built with |
| `poolrooms/` | `poolrooms` (Rust, `engine::gfx`): the Poolrooms, a set made by the `make-set` skill on that kit — painted tile and water, the game's prop parts — as stills, a headless walk and a window to walk in |

## The viewer

```sh
cd lab
cargo run --release                                    # the window
cargo run --release -- --scene ../target/lab/scene     # every creature's scene, the old animation | the new: frames, sheets, strips, a video
cargo run --release -- --scene DIR --creature listener --view eye --lamp   # one, from where you stand, by your lamp
cargo run --release -- --lineup ../target/lab          # all six through their scenes, side by side
cargo run --release -- --clips ../target/lab/clips     # every clip on its body, in place
cargo run --release -- --metrics ../target/lab         # the numbers, the old animation against the new, beat by beat
cargo run --release -- --motion motion/clips …         # a bake not yet installed in the game
cargo run --release -- --scene DIR --motion motion/clips --against DIR2   # beside it the same creature on DIR2's libraries (one bake against another)
cargo run --release -- --plants ../target/lab/plants   # the plant gallery
cargo test --release                                   # the plants repeat and stay in budget
```

The window (keys in `viewer/src/window.rs`): **1–6** pick the Smiler, the
Listener, the Watcher, the one in the corner, the Reader, the one behind the
glass; **0** shows all six side by side. **Tab** goes from its scene (its
modes, as its brain and the director would take it toward you) to driving
it by hand (**[ ]** its mode, **- =** its speed round the stage from still
to 7 m/s, **K** over your body; it watches the camera) to its clips one by
one (**← →**) to the plants. **O** puts the game's animation from before
its clips beside it on the same path (`viewer/src/legacy.rs`, copied from
1718a5b); **W** lays all, half or none of its wrongness on the mocap; **L**
a study light or a dim room and one lamp; Space pauses, `.` steps; drag and
the wheel turn and come nearer.

`LAB_BRIDGES=1` with `--metrics` prints each bridge a scene plays (its
beat, when). `LAB_TRACE=kind:beat` prints each frame of a beat (its clip, pace, stride,
each foot's lock and where it is); `LAB_POSE=kind` the bones its first
second turns furthest from rest; `LAB_REST=1` with `--metrics` the bones
that move while it stands.

## The engine demo

`engine-demo` shows what the new `engine::gfx` layer can do, on assets
taken from the game itself: its Blender-modelled prop parts (the lockers
and their handles, exit and blast doors, CRT, table lamps, radiator, trash
cans, the vending machine and its hardware) and its photographed
surfaces (`crates/game/assets/textures/`, turned into PBR base colour plus
derived normal and ORM maps). It depends only on `engine` and `game` — no
platform API, no windowing crate — and renders stills offscreen:

```sh
cd lab
cargo run --release -p engine-demo                  # every set, 1600x900
cargo run --release -p engine-demo -- --set gallery --seed 7
cargo run --release -p engine-demo -- --set facility --width 1280 --height 720
cargo run --release -p engine-demo -- --list
```

| Set | What it shows |
|---|---|
| `lobby` | twotone walls and carpet, ceiling panels, table lamp and CRT (glow, contact shadows), lockers, exit door and green sign, radiator, boxes; a shadowed spot over the table and dust in the air |
| `facility` | wet concrete with SSR puddles, blast door in a brick wall, ceiling pipe runs and a red valve wheel, high-bay sodium spot with volumetric shaft, red emergency spot, generator vents with embers, steam column, barrels |
| `materials` | six PBR spheres (clay, gloss dielectric, gold, textured steel, copper, emissive) on a plinth, eight surface panels (carpet, plaster, twotone, concrete, brick, steel, panel, paper), shadowed key and rim spots and floor reflections |
| `gallery` | a seeded dressing of the same props: lockers (count and colours from the seed), the vending machine assembled from its parts, two tables with lamps and CRTs, exit door, side table and vase, boxes, radiator, trash cans, ceiling panels and a seeded accent light colour |

Every run writes `<shot>.png`, `contact_sheet.png` and `manifest.txt` to
`../target/scratch/engine-demo/` (untracked; `--out DIR` chooses another
folder) and prints each shot's draw calls, triangles, lights, shadow maps,
particles, passes and frame time. Rendering is deterministic: the same seed
and options reproduce the same pixels, and the gallery's layout, locker
counts and colours, ceiling jitter, box placement and accent light colour all
come from `--seed`.

The demo is also a library, the kit a set is built with (`engine-demo/src/lib.rs`):
its geometry factories and prop part cache (`meshes`: faces, boxes,
cylinders, the game's parts; a quad whose UVs continue the world's grid, so
tiles line up across a floor built in parts), its poses, camera, frame
settings and paints (`kit`), its photographed surfaces and the map makers a
painted surface reuses (`textures`: a normal map and an ORM map from a height
field), the seeded generator (`rng`) and the contact sheet (`sheet`). The
Poolrooms below is the first set built on it.

## The Poolrooms

`poolrooms` is a set made by the `make-set` skill
(`.agents/skills/make-set/SKILL.md`): a public bath's main hall, left to
itself — white glazed tile to the ceiling in a grid of fifteen centimetres,
a basin of turquoise water sunk into the deck with a wide stair of three
treads into it at one end and a steel ladder at the other, square columns in
two rows (two of them standing in the water), a coffered ceiling with three
skylights whose shafts cross the humid air, an exit door under a tired
fluorescent tube, a dark corridor in the back wall, and what somebody left:
a mop bucket, a wet floor sign, two drains, a rubber duck. It is apart from
the game as the demo is: it depends only on `engine`, `game` (read-only) and
the demo's kit, and the window is the one file that touches Metal.

```sh
cd lab
cargo run --release -p poolrooms                       # the window: walk it
cargo run --release -p poolrooms -- --shots            # fifteen stills, 1600x900, a contact sheet, a manifest
cargo run --release -p poolrooms -- --walk --every 0.8 # headless: a frame every 0.8 s along the scripted walk
cargo run --release -p poolrooms -- --tiles            # the painted maps themselves, and a sheet of them
cargo run --release -p poolrooms -- --shots --legacy    # the same stills through the game's legacy pipeline (its water pass)
cargo run --release -p poolrooms -- --list             # the shots
```

| Key | Does |
|---|---|
| W A S D | walk (1.6 m/s); `ShiftLeft` runs (3.6 m/s) |
| click | lock the pointer; the mouse then turns the view |
| F2 | a screenshot of the frame, to the output folder |
| R | back to where you came in |
| Esc | quit |

The eye is 1.65 m over the ground — the deck, a tread, the basin's floor,
eased as it changes — and the walls and the columns stop a body. The stills
(`--shots`) go to `../target/scratch/poolrooms/` with `contact_sheet.png` and
`manifest.txt`; `--walk` follows a scripted path (`window.rs`: in by the
door, along the deck, down the stair, along the basin with the water at eye
level, back up, round to the ladder) and writes its frames under `walk/`
with `walk_sheet.png`. The same seed and time give the same pixels (checked:
run after run, the same SHA-256 for every PNG), with one run in five
differing in a few dozen pixels of a hazy frame, where many particles of the
haze overlap: the particle pass is not bit-exact there.

**How it is built** (`set.rs`, `tile.rs`, `window.rs`, `main.rs`): one table of
shots, one factory a family of things (a column, a skylight, a drain, the
ladder), repeated things from tables, every placement a function of the seed.
The surfaces are painted, not photographed (`tile.rs`; the next section says
from what). The water is a grid of 25 cm whose vertices ride four waves, a
mesh a phase of a 12 s period, its material a phase of a web of focused light
drifting over the bottom, in three depths (lighter over the stair, darker at
the deep end). What moves is a function of `time`: the water's phases, the
duck's bob (two sines that never meet in step), the tube's flicker (a step
function of time), dust in the shafts and haze over the water.

**The surfaces, and the bar they were held to** (2026-12-26, the second
sitting). The bar asked for was the set quality of Astra 6.3 — its frames
were not at hand, so it was taken as this: a frame that reads as a photograph
of a real, slightly worn bath at a glance, judged by the same vision pass and
by numbers. Nothing in the set is a photograph; each layer of a map is
measured from one. The references: ambientCG's CC0 tile sets (Tiles012, a
glazed wall tile: near-white #ECE9E4, a spread of about three per cent from
tile to tile and almost no hue change; Tiles006, a ceramic mosaic whose
displacement map shows every tile set proud or shallow of its neighbours —
the lippage that makes a tiled wall wavy in reflection), and what the
photographs of closed baths show at a waterline: a dark scum line at the
water, a chalky zone of limescale above it climbing in runs, a greenish film
below, grout darkened by dirt, damp patches spanning tiles, a few tiles
chipped at a corner. The maps (`--tiles` writes them and a sheet) hold to
those measurements: the tile-to-tile brightness spread is 2.8 per cent, the
per-tile tilt a standard deviation of 0.55° and at most 1.1°, the glaze's
roughness 0.39 against the grout's 0.69, the grout dirtied patchily over
centimetres, damp patches and mop strokes dried into the deck's roughness,
chips with the matte bisque showing, each glaze a little duller or brighter
than its neighbours (a per-tile gloss of 0.35, spread 0.06); the waterline's
scum is 2–4 cm tall, broken where the tile was wiped, the limescale thins
over 30 cm above it in runs. The water's bottom is the basin's grid seen through a surface that
bends it, more where it is deep, and three webs of focused light on the
edges of a jittered lattice, drifting a phase at a time.

What it taught: a map's placement is proven with a stripe test (the rows above
the line white, below black: the band landed at the water and repeated 1.2 m
up the shaft, so the sampler's v is zero at the image's first row); a map's
feature is invisible without light on it — the waterline was in the maps for
three rounds of looking and read as "absent" until the first skylight's pool
was moved onto the water column and the shot set on its lit face (a face in
shade turns a 213 chalky band and a 112 film into 90 and 85); a foam ring 3 cm
above the water hid the scum line under it (it lies 6 mm over the surface
now); boxes painted as a wet band over the shaft covered the very map they
meant to help. The limescale and the scum read now ("a crisp dark line at the
water, a pale chalky band just above it, matte, desaturated: a tide mark").
What is still open: the basin walls stand in shade, so their waterline shows
only where the sun reaches; the chalky band's contrast against aqua tile is
mild under ambient light; the caustic web repeats over 4.8 m.

**The water seen through** (2026-12-27, `plan/STYLE.md` R15): the engine grew
a water pass (`Material::water`, `WaterSettings`: index of refraction,
absorption per metre, the scattered colour, a caustic map) and the set's
water is on it — its painted bottom and webs are gone; the basin behind the
surface is taken from a copy of the lit frame where the bent ray meets the
bottom's plane, absorbed along the path (the deep end darker because the ray
is longer), with the web thrown on the bottom and the columns mirrored in the
surface. The look asked for two changes in the set's light: a wide,
shadowless sky light through each skylight (the basin was dark under the
narrow suns, and the water showed only its own colour) and the hemisphere
ambient at 0.26. The vision pass on the water alone: 3 before, then 4 to 6 from round to
round on the same stills (the judge is not one voice: it asks a still to
move). What the last rounds added: the web denser (four lattices, the finer
fainter), a meniscus line where the water climbs the walls, flotsam from the
seed, leak stains round the skylights, the glint's roughness 0.28. The photograph test
of the whole set (`plan/STYLE.md` R18): 6 of 10 on the contact sheet — "the
macro shot is the strongest frame: grout wear, chips, tonal variation all
convince" — with what it still names written there: a planar mirror and
light-focused caustics (the engine's next), decals of decay (the set's
next), and a lens, which the look refuses.

**The POOLS recipe and a mirror** (2026-12-27, later). The look the judge
kept asking for — "WOW HDR vibrant, spacious, well-lit, worn" — is the game
*POOLS*' (Jared Pike's Dream Pools descended): its screenshots, judged by
the same pass, name it: warm cream tile with a warm grout, dark teal water,
light blown to white through the openings, the hall mirrored in the water
and streaked by the ripples, one loud accent a view. The set took it (cream
tile 16 tiles a side, a teal door and a red ring on the cream, glass-block
light, blown skylight panels, a lounger) and the engine gained the mirror:
`FrameSettings::planar`, the scene mirrored about the water's plane into a
half-resolution G-buffer and lit, sampled by the water pass along the
reflected view. A crop of the water then read "convincingly as a mirror of
the hall in water: the teal column inverted beneath itself, the skylight
patch mirrored, streaked by ripples." The judge on the halves after: **6.5
overall** ("mostly HDR-vibrant"), the ladder-and-waterline shot **8** ("the
strongest: rust waterline stains, blue floats, genuine ripple-streaked
mirror reflections"), the arch and the dark corridor 7. What it still names:
the columns' rhythm and the accent scatter without zones, floors too clean,
the reflections reading only where the water is near.

**The props to the walls' standard, and nothing zero-thickness**
(2026-12-27, later still). "The props on floor, walls and ceiling keep the
old look": they had flat colours where the walls had maps. Every prop is
`paint_kind` now — the kit's chrome, brushed, enamel, galvanized, rubber,
foam, plastic — with the colour under a slow mottling, dirt pooled in the
relief's broad recesses and a gloss that answers the room's probe; the rails
a hand's grip, 4 cm through. And thickness everywhere it shows: the sign's
sheets 8 mm, the clock a case with its dial proud, the rules board a plate,
the depth markers tiles set proud, the cobalt course a projecting box, the
arch's trim a course with its return, both arches a 25 cm reveal in the
wall's own tile. Judged on before/after crops: the arch "clearly better — a
wall with real thickness", the sign "a folded plastic sheet with an edge,
where two paper faces were", the ceiling "the skylight frames and mullions
read as painted metal". The rules are the skill's (`make-set`, step 4).

**Moving water, a modelled duck, nothing drawn on the water** (2026-12-27,
night). The water stepped (a mesh a phase, four a second); it moves every
frame now: the mesh carries its waves in two parts and the vertex stage
blends them by the frame's phase (`Material::water_wave`,
`FrameSettings::water_phase`), the ripples drift, and only the caustic web's
sequence steps. Darker, POOLS' teal, so the mirror shows; a capillary layer
and a planar bend fragment the light. The duck is modelled of ellipsoids in
one mesh, colours per vertex — a broad flat bill, eyes, wings, an upturned
tail — with three ducklings trailing her on the waves, sunk a third, tilted
by the slope; their ripples are ring waves in the water's own surface
(`FrameSettings::ripples`). What the freshest screenshot named: ducks
clipping through the lane rope (a clear box of water now), the floor behind
the arch glitching (the still sheet had the wave material), props of solid
colour (kinds; a fake shadow box gone), rectangles on the water (flotsam
boxes hovering, square ring quads, crisp mirrored skylights). Judged: the
water 6.5 ("genuine depth and a believable mirror") and 5 ("the light
patches continuous bands"), the ducks' read good but their waterline 3 ("dry
on top") — R28. The skill carries the rules: fluids always moving and
interactive, nothing drawn on them, a wave material only on a wave mesh,
wanderers in clear water, the rectangles' triage.

**Metals, debris, and the waterline that repeated** (2026-12-27, last). The
metals were flat colour with per-pixel roughness noise — "speckled plastic",
and a moiré on the door leaf from an orange peel of two sinusoids. Now:
brushed with correlated streaks, chrome smudged broadly and 0.05 rough,
galvanized in 6 cm cells, enamel on steel glossed; the rails 4 cm through;
the rust a growth from the seed with drips and a damp halo, different one
from another; the drain brushed with grit in its slots; the probe read back
at 7 so a chrome tube mirrors the room. Judged on four crops: the sockets
and rails 8 ("the best metal read of the four: the rails mirror the room;
the rust has direction and history"), the ladder and the door 7 ("the leaf
clean enamel, no moiré"), the drain 6 — from 5, 5, 4, 3. The waterline
repeated because a 1.2 m map covered a 5.8 m shaft (the line stacked above
the water), its origin was wrong on the stairs (under the water), and the
basin floor's map carried a line (a stripe across the floor): a map as tall
as its surface, the origin where its v is zero, a taller shaft clamping the
map upward, the floor plain — verified by a vertical profile of the shaft
(one dark band at the water, none a map's height above). The floor behind
the arch still glitched: the still sheet took the planar mirror of the plane
25 cm below it; the mirror is gated by the surface's height and judged
clean. The rules are the skill's.

**The probe reaches the main pass; a face atlas; the mirror made legible**
(2026-12-30). Research first: the poolrooms renders (Jared Pike's Dream Pools,
Cinema 4D and Redshift; the Blender tutorials) are a path tracer's global
illumination — coloured bounce, a ceiling lit by the floor — photographed PBR
tiles with bevels, still water that mirrors. The engine's lever: the room
probe now reaches the MAIN lighting pass (it had reached only the mirrored
one — the binding was missing, and no metal mirrored the room while the
shader was right; `OC_PLANAR_DUMP` and `OC_RG_DUMP` write what a pass reads),
and a diffuse face takes the room's light from it. The set: the hemisphere's
ground the bright half, the walls glazed at 0.22, the water's bounce as spots
from the surface outward, the water columns in the wall's cream (a bright
column mirrors bright; the aqua one mirrored into the dark body unseen), the
mirror's highlights knee-rolled, the tide mark a finger's width above the
level. The kit gained a face atlas (`engine_demo::atlas`) and the tiles
compose from it; ambientCG's and Poly Haven's CDNs time out from this network,
so the atlases hold procedural faces with a photograph's statistics until the
photographs can be fetched. A film grain (0.035), the ambient to 0.17 so the darks hold colour, the water's bottom a mip down; two crashes on the way, both in DEVELOPMENT.md (a new uniform row hung the probe bake — the grain rides in a free slot now; a buffer written from an empty slice). Judged: the wide 4–5 ("the palette right; the light even, the surfaces matte, the water's mirror missed at a distance"), the water 3–5 from frame to
frame, the column's mirror shot 5–6 ("an inverted, wobbled reflection beneath
the base"); a judge on an upscaled crop reads resampling as corruption.

**Photographed faces, the ceiling's grid in the water, the swell and the lap**
(2027-01-01). The atlases hold photographs now — faces cut from Wikimedia
Commons textures (an aqua pool mosaic, a white glazed brick, a grey flecked
stone tile), each its own light divided out by `assets/src/textures/faces.py`
(the game's `pool_faces` method). A judge on four crops: the wall 7
("per-tile tone shifts, mottled clouding, waterline staining; could
plausibly pass"), the ladder 6.5, the stair 5.5, the deck 5 — "roughly 6 as a
photograph: at a glance yes". The ceiling's plaster a mid grey between white
beams, so its mirror in the water is a grid and not a flat field; the water a
Fresnel mirror at grazing (6.5: "the column's inverted streak toward the
camera, the ladder's rail-glints, light patches shattered by the ripples"),
a slow swell under the ripples, lapping rings at the piers; the sign
weathered with a sheen, the ring a matte vermilion; the stills supersampled
×2 (`--ssaa`). Still named: the even key, the glaze's specular at a
distance, the rings the judge does not see.

**The photograph test.** The vision pass, asked to judge the stills as a
photograph of a real abandoned bath on a scale of ten, gives the wide shot a
5 after this sitting (a 4 before the camera was lowered to 1.15 m so the
water fills the frame): "the scale, composition and liminal mood are right;
inspection kills it." What it asks for and the engine has: per-tile gloss
(the signature of glazed ceramic — in the ORM now), the water's bounce (a dim
turquoise light low over the basin, on the columns' feet), four tubes on the
ceiling so the back half is lit, the hemisphere's ground term raised so the
ceiling is not murky. What it asks for and the engine has not: refraction
through the water (its surface is opaque; the bottom is painted into the base
map, bent by hand), caustics thrown on the walls, reflections of the columns
on the surface at these angles (screen-space reflections are faint), hard
shadow edges, colour bounce, grain. The tile maps repeat every 1.2 m, which
a close shot shows. Those are the next sitting's work, in the engine or in a
larger map.

**The angles** (2026-12-27, judged from the floor, the ceiling and the space,
against the canon). The four Level 37 images score 7, 5, 6 and 6.5 under the
same judge; numerically they are darker and smoother than the set was (mean
luminance 56–82, a quarter to a third of their pixels under 30), so the set
was keyed down toward them (its means now 59–169, most 60–120). Built: the
hall's second time (an arch to a taller sunlit hall and a further arch into
the dark; cylinder columns; a bench; the ceiling's and the deck's hardware; a
fourth skylight over the near deck; rust under the fittings; a 2048 px deck
for the close views), and in the engine `Light::with_caustics`, a web laid
over what a light reaches (the suns over the water throw a faint one on the
rim; at strength 6 it was a blown white web over every tile). Three angles
added: the deck drain in the sun's pool, the ladder's rusted sockets, the
columns receding. The judge: the sockets 8 ("the closest to a real
photograph in the set"), the dark corridor into the lit hall 7, the space 7,
the arch, the drain, the ceiling and the water 6, the floor 4 and the light
5 where only ambient reaches — still a clean pool by its count, for the
grout takes no grime at a metre. Then one key: the ambient to 0.16 (from 0.3 at the round's start),
the suns to 88, the fills to 5, the wide camera moved off the column that
blocked the pool — the wide 6 ("one soft key from above against a dim cold
fill; the mood a deliberate stop under"). What the close views still lack is
the map's density (128 px a tile is two and a half millimetres a texel: soft
at half a metre) and a mirror on the water; the first is queued
(`docs/plan/STYLE.md` R22), the second is the engine's to gain.

**Built, not low-poly** (2026-12-27, the judge's word). Every box is
chamfered a tile's thickness (`Ctx::bx`), the columns carry a tile bead at
each corner, the walls a cobalt course at the hand's height and a scattered
accent tile, two shelf niches hold a ball each, a lane rope of floats
crosses the water, the duck has three ducklings, a wooden bench with two
folded towels stands on the near deck (the one warm thing in a cool room),
kickboards lean by the wall. The judge: the wide 5 ("built: round columns,
plinths, coping, courses; the turquoise pops"), the deck 5 ("mostly built;
the cobalt band and the accent tiles carry the scheme; the yellow kickboards
pop"). The rules are the skill's (`make-set`, step 4).

**What the engine gives, and what it does not** (learned over eight rounds of
reading the contact sheet, 2026-12-26): a place with white tile and a bright
haze has no contrast unless the sun is angled and the ambient is held low —
the first stills were a milky 160–230 everywhere with no black anywhere; the
spots through the skylights were made narrow and oblique, the hemisphere
ambient brought down to a quarter of the lobby's, the fog's colour kept below
the lit tile so the shafts show (16 steps over 22 m: a longer view makes the
shafts a blob). A spot placed inside a skylight's well lit its walls to paper
white, which read as blown windows: it hangs under the ceiling now.
Screen-space reflections in this engine are faint by design (Fresnel at 4 %,
a 22-step march): a column's reflection falls on the deck, not the water,
from these cameras, and what sells the water is the depth tint, the waves,
the webs and the sheen at grazing angles — not a mirror. A wall built with
its edge vector the wrong way round is back-face culled into a hole that
reads as a blown window (the left wall, for six rounds): the normal of a quad
is u x v, and a hole is checked by turning the fog off and asking what is
behind. The `WET FLOOR` sign is painted on quads of its own with UVs from
zero (the prop part's plane took four copies of the painting). What is still
open: the far water's reflections are weak at every angle; the ceiling is lit
by the ground term of the hemisphere alone and reads murky from below.

## The motion pipeline

```sh
cd lab/motion
uv sync                              # Python 3.12, MLX, kimodo-mlx and natchster/motionbricks-mlx at their pinned commits
.venv/bin/python motion.py fetch     # the models of models.toml into the Hugging Face cache (10 GB)
.venv/bin/python motion.py doctor    # there, at their revisions and hashes; MotionBricks' backend
.venv/bin/python motion.py gen [--creature listener]    # every brief, its candidate seeds (cached)
.venv/bin/python motion.py bake [--creature listener]   # → clips/<kind>.motion, clips/<kind>.md
.venv/bin/python motion.py install   # → crates/game/assets/motion/ (the game embeds them)
```

**Where it runs.** On **Apple Silicon** all of it: Kimodo on MLX
(kimodo-mlx) and MotionBricks on MLX, its port
[natchster/motionbricks-mlx](https://github.com/natchster/motionbricks-mlx)
(checked here against NVIDIA's ONNX graph: the same durations chosen, the
joints within 6 µm). On **Linux with an NVIDIA GPU** the bake and its bridges
run on NVIDIA's own MotionBricks graph
([NVlabs/motionbricks](https://github.com/NVlabs/motionbricks) v0.2.0's
ONNX, on ONNX Runtime's TensorRT or CUDA provider):

```sh
cd lab/motion
uv sync --group cuda                 # ONNX Runtime with CUDA (MOTIONBRICKS_BACKEND=cuda is the default on Linux)
.venv/bin/python motion.py fetch     # Kimodo's checkpoint, and NVIDIA's graph and rig (758 MB, pinned by SHA-256)
.venv/bin/python motion.py doctor
.venv/bin/python motion.py bake [--creature listener]   # given Kimodo's samples (target/lab/motion/raw/)
```

Sampling new clips (`gen`) runs Kimodo on MLX, so it is made on a Mac (or
by NVIDIA's own Kimodo, outside this pipeline); the bake needs only the
samples and Kimodo's checkpoint, no MLX. `MOTIONBRICKS_BACKEND=mlx|cuda`
chooses the backend; `MOTIONBRICKS_MLX=DIR` (a clone of the port) or
`MOTIONBRICKS_ONNX=FILE` (a copy of the graph) use a checkout of your own,
read only. Each library and report names what made its bridges.

1. **Briefs** (`motion/briefs/<kind>.toml`): a clip for each thing a
   creature's modes need (`../docs/design/ENTITIES.md`), each in plain words
   about a person ("A person walks slowly forward while reading a sheet of
   paper held with both hands in front of their face."), how long, whether
   it loops, the speed its rule needs. One brief is its **neutral**: a
   person standing as the body is bound (upright; stooped over a page; on
   hands and feet), since every clip is laid on the body as its turn away
   from it. Two creatures with the same brief share its samples (the
   Smiler's `stand` serves the corner's and the glass one's).
2. **Generation** (`motion/kimodo_lab.py`): NVIDIA's Kimodo, the SOMA
   checkpoint trained on the public BONES-SEED mocap, on the GPU through
   kimodo-mlx (MIT). The prompt's embedding comes from the LLM2Vec Llama-3
   encoder in LocalAI's Q8_0 GGUF, a layer at a time (cached by prompt);
   every candidate seed of a brief is denoised in one batch with two rows of
   guidance. Each sample is cached by everything that decides it.
3. **The bake** (`motion/motion.py`): every candidate decoded and scored
   (its speed against the brief, how far a foot slides while it touches,
   jitter, the floor; `min_hips`: on its feet; `fours`: the head low and
   the hands on the floor), the best kept, its feet planted, a loop cut
   where the pose and its velocity best repeat and cross-faded, every frame
   turned into the creature's own frame (+Y up, +Z ahead, its left at +X).
   Six contacts a frame: each foot's heel and toe, each hand. **On all
   fours** (a brief that binds its body so) BONES-SEED crawls on its knees:
   the knee is what meets the floor in step, so the knees are planted and
   stand for the feet.
4. **Bridges** (`motion/bricks.py`, after the clips in the same bake;
   `bake --no-bridges` leaves them out): NVIDIA MotionBricks (SOMA, the
   NVIDIA Open Model Agreement; on MLX on Apple Silicon, on NVIDIA's ONNX
   graph on CUDA on Linux: above) makes the motion from each clip into each its creature
   goes to (`[[bridge]]` in the briefs: `from`, `to`, `at` where in `to` it
   lands): given the four frames of the one that lead to where it leaves
   and the four of the other from where it lands, placed where the game's
   root would be after 0.7 s (it starts and stops in a tenth of a second),
   lined up by the clips' own facing. Bridges leave a travelling clip every
   0.25 s, a standing one every 0.6 s; their ends are moved onto the frames
   they join (what they plant takes one correction while it touches), and
   one whose body missed its poses by more than 8 cm is left to the blend.
   Each kind's report (`clips/<kind>.md`) lists them; in the library they
   are 16-bit steps, deflated (the five libraries 3.7 MB, 1.4 without).
5. **In the game** (`crates/game/src/entities/motion/`): the retarget lays a
   frame on the body by segment deltas from the neutral (no rotation
   convention of the source matters; a body bound in a stoop keeps it), the
   legs (on all fours the arms too) solved onto their ends, scaled by its
   legs over the mocap's. `Anim` plays what the kind's `pose` picks: reached
   by its bridge where there is one (moving on, it waits at most 0.3 s for
   the next to leave, which starts on its very frame; stopped, it leaves at
   once from the nearest, blended in over 0.15 s), else blended;
   played to the speed the creature moves at (a pace and a stride, shared
   by the pick's `cadence`), held and snapped, its feet locked to the floor
   while they bear weight and stepped when they let go. The kind's `pose`
   lays its wrongness on top (`smiler.rs`, `listener.rs`, `corner.rs`,
   `reader.rs`, `glass.rs`); `tests/motion.rs` holds the rest, every mode's
   clip, the straight legs under a garment, planted feet, and a pose as a
   function of its inputs.

## What each creature asks for

| Kind | Neutral | Clips | Its own on top |
|---|---|---|---|
| the Smiler | `stand` | idle, look, creep, listen, stalk, run, lunge, stand_over | tall, a little of its stoop kept; held frames searching; the head first in snaps; dead arms; the jaw, the fingers |
| the Listener | `stand` (palms bound over its ears) | stand, walk, creep, hurry, run, listen, search, lunge, stand_over | the palms kept flat over its ears while it roams and gropes along, taken off when it stops to listen (the tell); the bowed head lifted and cocked in snaps; the shout's head thrown back; the left foot dragging; the jaw hanging open |
| the one in the corner | `stand` | hold, run, grab, walk_back | none of a person's sway at rest, straight legs under the nightshirt; its head further than a neck goes (its rule's); dead arms; the scream |
| the Reader | `reading` (stooped over a page) | read_walk, read_still, pick_up, hurry, tear | the page before its face; the stoop and the tear scrubbed by its rule's clock; the eyes along the lines; the look up; the sheet lowered |
| the one behind the glass | `stand` | still, walk, reach_walk, climb | a walk too even (no rise and fall, arms still, quick short steps); its hands flat on the glass; facing you walking back |
| the Watcher | (none) | (none) | never seen to move: its poses are its sheet's morphs (`watcher::POSES`), shown in the lab as you would catch it, a little nearer each time |

## Results (2026-11-19)

**Generation.** Five libraries, 31 clips, 1.4 MB in the game. The first
Smiler run (ten briefs, forty candidates) took 251 s at 12.8 GB peak (M4
Pro, 64 GB); each new creature's briefs 2–4 minutes (15–50 s a brief).

**Measured** (`--metrics`: each creature's scene, the same path, the same
body; the old is the game's animation before clips):

| | foot slide while it touches, old → new | joints turning, old → new |
|---|---|---|
| the Smiler | 0.092 → 0.033 m/s | 0.18 → 0.71 rad/s |
| the Hound | 0.256 → 0.010 m/s | 1.09 → 1.65 rad/s |
| the one in the corner | 0.003 → 0.022 m/s | 0.15 → 0.68 rad/s |
| the Reader | 0.131 → 0.026 m/s | 0.26 → 1.01 rad/s |
| the one behind the glass | 0.195 → 0.032 m/s | 0.25 → 0.90 rad/s |

The bodies move three to six times as much, and their feet slide a sixth to a
twenty-fifth as much; only the one in the corner's old feet slid less, since
they barely moved. Jerk rose for all but the Smiler (more of the body moves,
and faster). At rest the Smiler, the corner one and the glass one turn
0.02–0.04 rad/s against 0.00–0.01: a breath and a shift of weight.

**The blind review** (`cargo xtask ab`, a strip a beat, a frame every 0.2 s,
both orders, a fresh `art-critic` asked which side moves like a real body
with weight while still reading as the wrong, predatory thing it is): the
new preferred on 15 of 20 beats, the old on one (the corner one's walk back
to its corner: its small stiff steps under the nightshirt read as standing
still), four ties (its head turning, which is stillness by design; the
Hound's search and spring; the climb through the window). The Reader's
stoop lost the first round (the clip's end held the page high over its
head) and won the second once its page came back to its face. Logged to
`crates/backrooms/tests/review/verdicts.jsonl`.

**What the work taught** (each now held by the code or a test):

- A clip that never holds must end a hold begun before it, or the next clip
  starts frozen and its feet are dragged (the Smiler's stalk slid 0.58 m/s).
- A body moving off its heading is turning, not walking backward: only a
  kind that faces you as it goes (`Pick::backs`) plays a clip back to front.
- A re-planting step lands where the foot will be wanted, and is quicker
  the faster it goes.
- A pole on a nearly straight limb is noise: the knee's bend toward it is
  scaled by how bent the limb is.
- A body bound with straight legs is never dropped below its own rest for
  the margin a bent one is given; under a long garment its legs take none
  of the mocap standing (a knee bent 18° creased the nightshirt at the
  knees and lifted its hem).
- A foot is planted only when down and still; the test counts it skating
  only on the floor (a foot lifting away is not skating).
- A reach test from the hip at rest fired late in every fast stance and
  cascaded into tiny steps (the Reader's hurry slid 3 m/s): reverted; the
  Hound's trouble was its mocap's knees, not reach.

**Heavy and upright (2026-11-19, the developer's direction: weigh more,
stand more upright, uncanny but not cartoonish).** Each body stands part of
the way out of the stoop it is bound in (`Retarget::upright`, per kind: the
Smiler 0.55, the Reader 0.4 with its head still bowed to its page, the one
in the corner 0.35, the one behind the glass 0.3, the Hound 0.08: its chest
a little higher, never reared), its legs straightening as it stands taller.
Its weight: the briefs ask for a heavy person, upright, placing each foot
down heavily; each footfall sinks the pelvis on its legs, critically damped
(it settles, never springs back: `Anim::mass`); strides lengthen more than
steps quicken (`cadence` 0.42); nothing is played much past twice its pace
(the Hound's crawl 3.3); a held frame's lurch takes 0.22 s (80 ms was a film
skipping), a head goes to its target quickly, never in a jump. Measured
(each scene): feet slide 0.032 (the Smiler), 0.024 (the Hound), 0.024 (the
one in the corner), 0.031 (the Reader), 0.017 m/s (the one behind the
glass). Blind review against the version before (a fresh `art-critic` each
round, asked which side moves like a heavy, upright body, uncanny without
being cartoonish): the first round preferred the old on five beats, and
its evidence named why (the heavy run and lunge kicked the back foot up as
if running, "long steps" flung the corner one's legs out of its
nightshirt, the Hound's crawl capped at twice its pace sprawled flat
between arches, a footfall's dip rebounded like a hop); those briefs went
back to their first words, the dip was damped, the Hound's crawl played
faster; the second round preferred the new on five of eight, two ties, the
old on the Reader walking away (its hunched neutral made an upright walk a
lean back on top of its posture: it takes half the mocap's lean now).
What the heavy briefs did to the Hound: its knees no longer met the floor
in step (0.2 m/s of slide), so it keeps its first crawl and gets its weight
from the game.

**What is left.** The Hound's charge (6 m/s) and spring (7 m/s) are far past
any person's crawl (the fastest found, 0.59 m/s): played as a scrabble,
quicker more than longer, and still a little short of the ground. The
design's lunge is not a person's motion either. Kimodo's constraints (a
root path, end-effector targets) would let a clip be asked for exactly;
kimodo-mlx does not have them yet. The garments are linearly skinned, so a
long stride still pushes a leg through the nightshirt (as the old one did).
The licences: read [`../docs/research/character-motion.md`](../docs/research/character-motion.md)
*Risks* before a release ships with these clips.
