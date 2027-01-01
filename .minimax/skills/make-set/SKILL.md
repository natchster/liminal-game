---
name: make-set
description: Make a set for The Backrooms on the engine's gfx layer, apart from the game (lab/<set>) - a place built from the game's prop parts and painted or photographed surfaces - its brief, blockout, dressing from tables, light from the place, motion that is seen, the contact sheet read in one or two passes, a navigable window and a headless walk, determinism - ending in the lab's README and the gates. Use for a new set (a lobby, a facility, the Poolrooms) or a change to one; never for a level the game generates (add-zone) or a prop (make-asset).
---

# Make a set

> **MiniMax Code.** Generated from `.agents/skills/` by
> `.minimax/sync-skills.py`: edit the original, run the script, commit both.
> Nothing runs the stop check here: run `cargo xtask check --fast` yourself
> before you say you are done. The edit hooks (`.minimax/hooks.json`) act
> only where the user has enabled them in Settings, and `.agents/rules/*.md`
> do not load by path: read the rule your change touches.
>
> Start a reviewer with `task` (`agent_name`: `lore-keeper`, `art-critic`,
> `placement-critic`, `visual-inspector`, `code-reviewer`, `level-analyst`,
> `audio-analyst`; `.minimax/install-agents.sh` registers the names), told
> only what the step names; when `task` does not know a name, give a
> `verifier` child `.minimax/agents/<name>/agent.md` as its brief.

A **set** is a place built by hand on `engine::gfx`, apart from the game: a
room, its light and what moves in it, made to be looked at through stills and
walked in a window (`lab/README.md`). The game's four are in
`lab/engine-demo/src/sets.rs`; the first set made by this skill is the
Poolrooms (`lab/poolrooms/`), and what it taught is in its section of the
lab's README. The method is nanolize's (NVlabs/nanolize,
`nano-code2video`): the fewest files that render, one table of shots, one
factory per family of things, everything a function of a seed and a time,
and a contact sheet read in one or two passes. A set is never a level the
game generates (`add-zone`) and never a prop (`make-asset`).

1. **Brief** (the set's first lines in its `set.rs`): the place as a person
   would name it (a public bath's hall, an office lobby), who used it and
   when, what the camera looks at (each shot has one thing it is about), and
   what moves. Keep the style's rules (`docs/design/STYLE.md`: realistic
   albedo, light from the place, a thing worn where hands and water touch).
   Write down the toy-like faults to avoid: things in rows at right angles,
   colours too well matched, edges too clean, every light even, nothing
   moving.
2. **Where it lives**: a crate in `lab/` (its own workspace, never built by
   the game), depending only on `engine` and `game` (read-only: the prop
   part meshes and the photographed surfaces) and on the demo's kit
   (`lab/engine-demo/src/lib.rs`: `meshes`, `kit`, `textures`, `rng`,
   `sheet`). Topology: `set.rs` (the place, its shots), `main.rs` (the
   render path and the modes), `window.rs` (the walk: the only file that may
   touch `objc2-metal`), and a surface file when the place needs a painted
   surface (`tile.rs` for the Poolrooms). Add it to `lab/Cargo.toml` and
   `lab/README.md`.
3. **Blockout first**: floor, ceiling, walls, the pool or the corridor, and
   the shots' cameras as one table (`SHOTS: [(name, note, eye, target, fov)]`),
   each camera where a person would stand (eye 1.5–1.7 m). Render
   (`cargo run --release -p <set> -- --shots`) and read the contact sheet:
   the room's proportions, where the shots look, what is empty. Fix it here;
   nothing is dressed before it reads. Build the quads with `meshes::face_at`,
   whose UVs continue the world's grid, or every part of a floor gets a tile
   grid of its own. A quad's normal is u x v: a wall with its edge vector
   reversed is back-face culled into a hole that reads, once dressed, as a
   blown window (the Poolrooms' left wall, for six rounds of looking). In the
   blockout, turn the fog off and look for the background's colour: it shows
   through every hole.
4. **Dress from tables**: repeated things (columns, panels, steps, lights,
   boxes) are one tuple table and a loop, placed by the seeded `Rng` so that
   no two stand in line: a jitter of a few centimetres and a few degrees,
   one of a kind turned or set back. The game's parts come from
   `crates/game/assets/parts.tsv` (name, frame, bounds): a part modelled in
   its prop's frame is placed by its bounds (the exit door's at the floor,
   the lockers' at their middle); a part modelled about its own centre (the
   rubber duck's, the mop bucket's) is assembled by hand, its offsets read
   from the Blender family that made it. A painting of your own (a sign's
   face) goes on quads of your own with UVs from zero (`meshes::face`): a
   prop part's plane takes metre UVs and repeats the painting four times. A
   place is full where it was used and bare where it was not: rich where the
   camera looks, air around the subject, and the place going on beyond the
   frame (a door, a corridor, a grating). A painted surface is measured, not
   guessed: a CC0 photograph of the real material (ambientCG) gives the
   albedo, the tile-to-tile spread (three per cent), the lippage (half a
   degree, a degree at most), the gloss of a glaze against its grout, and the
   photographs of the place worn give what time does to it (a scum line, a
   chalky band above it, dirt in the grout, a chip). Write the maps out
   (`--tiles`) and measure them before a scene reads them: a flat map is
   caught by its numbers, not by a render. A map's placement is proven with a
   stripe test — the rows above a line white, below black — before its
   feature is looked for. **Built, not low-poly**: a judge that says "low-poly"
   means sharp boxes and flat faces — chamfer every box (the `Ctx::bx` of the
   Poolrooms: `meshes::chamfer_box`, a tile's thickness, the meshes kept by
   their dimensions), give a column a tile bead at each corner and a trim cap,
   a wall a cobalt course a tile tall at the hand's height and a shelf niche
   with something left in it, a ceiling its coffers and a shadowed soffit
   under each beam, and the place's small hardware (vents, sprinklers, a
   conduit with its drops and flanges, a hose on a bracket with volume, a
   clock, a rules board, a drain in its recess with grit). **Vibrant is
   contrast, not saturation**: a cool white room with one warm thing (a
   wooden bench, two folded towels, yellow kickboards), a cobalt band and a
   scattered accent tile to carry the eye, a lane rope's floats and a duck
   with its ducklings for scale and a smile; the sun's pools the brightest
   thing in the frame and the foreground's shaded face lifted by the water's
   bounce. A prop that reads at a distance is a metre across or coloured
   against its ground; a coil of hose smaller than a fist is a squiggle.
   **Calibrate against the best of the genre before tuning**: fetch the
   screenshots of the game or renders the set is measured by (the Poolrooms'
   canon, Level 37; *POOLS*, Jared Pike's Dream Pools), put them to the same
   judge, and take their recipe as numbers and words — *POOLS*: warm cream
   tile with a warm grout, dark teal water, the light blown to white through
   the openings, the hall mirrored in the water and streaked by the ripples,
   one loud accent a view (a teal door, a red ring). **A mirror on the
   water**: `FrameSettings::planar = Some([a, b, c, d])` (the water's plane)
   gives the water pass the scene mirrored about it (half resolution); judge
   reflections on a crop of the water, not a whole frame — a judge shown a
   wide frame calls the water "a tinted surface with streaks" while a crop
   reads "the column inverted beneath itself". Materials repeat where a map
   does: a 16-tile map over 2.4 m, a macro detail, an accent course and a
   scattered accent tile by the tile's place in the grid; wear in zones
   (where feet and water go), not sprinkled evenly. **Props carry the
   walls' standard**: no flat `paint` on a thing a viewer can name —
   `paint_kind` (the kit's) by what it is (chrome, brushed, enamel,
   galvanized, rubber, foam, plastic, glass), the colour under a slow
   mottling, dirt pooled in the relief's broad recesses (the height
   smoothed, or it speckles), a gloss that answers the room's probe
   (`FrameSettings::probe`, baked from the hall's heart); a rail 4 cm
   through, a hand's grip. **Nothing is zero-thickness**: a sign is a box,
   a clock a case with its dial proud, a board a plate, a band a course with
   its return, an opening a reveal showing the wall's depth in the wall's
   own tile, a depth marker a tile 4 mm proud, flotsam a body; the shell may
   be planes (it is closed) but every edge a viewer can see is a face. Judge
   props on a before/after crop: "flat coloured blocks" before, "painted
   metal, bevels catching a rim" after. **Fluids are always moving, always
   interactive, and nothing is drawn on them**: a water surface's mesh
   carries its waves in two parts (`Material::water_wave`, the Poolrooms'
   `water_mesh`), blended in the vertex stage by the frame's phase
   (`FrameSettings::water_phase`) so it moves every frame — never a mesh a
   phase, which steps; everything that floats rides the analytic height
   (`water_height`), a third of its body under, tilted by the slope; a ripple
   is the water's own surface (`FrameSettings::ripples`: a ring wave bent
   into the normal, its first crest at the hull), never a ring mesh or a
   quad, which reads as a decal. **A wave material goes only on a wave
   mesh**: a flat sheet with it glitches its floor (give the still sheet its
   own material). **What wanders needs clear water**: a box inside the basin
   away from columns, ladders, lane ropes, treads and walls, its path
   sampled over a period against the solids (a duckling on its mother's back
   is a lag without a step behind). **"Strange rectangles" triage**: boxes
   hovering over the water (make them leaves on the surface), square ring
   quads (the ring wave), the planar mirror's crisp skylight reflections
   (capillaries and a planar bend of a fifth fragment them), a sheet with a
   wave material. **A waterline lands once**: the map is as tall as its
   surface (16 tiles, 2.4 m, for a wall from the basin's floor), its origin
   the height where the surface's v is zero (a wall's foot, a box's base:
   `waterline(spec, seed, water_y, v_origin, clamp_v)`), a shaft taller than
   the map clamping the map upward (`TextureAddress::RepeatClampV`) — a 1.2 m
   map on a 5.8 m shaft stacked the line above the water, a wrong origin put
   it under; the floor under the water takes the plain tile (a line in its
   map crosses it as a stripe). **The planar mirror is one plane**: a still
   sheet above it must not take it (the surface's height gates the mirror in
   the water pass), or it renders as a white slab with dark steps. **Verify a
   waterline by numbers**: a vertical luminance profile of the shaft (one
   dark band at the water, none a map's height above), for a judge on a
   downscaled crop calls a 2 cm tide mark absent. **A rust patch copies the
   tile the world's grid shows where it lies** (not the map's first tile) and
   sits a millimetre and a half proud, under the fitting: the map's first
   tile broke every joint, and 6 mm floated it as a decal. **Metals**: no
   orange peel from two sinusoids (a leaf of steel wore a moiré); a per-pixel
   jitter on a roughness map is speckle, not wear — brush with correlated
   streaks, smudge chrome broadly, spangle galvanized in 6 cm cells with a
   gentle edge; a chrome tube 4 cm through mirrors the room (the probe at a
   gain that keeps its walls at the room's radiance), a galvanized sheet
   scatters, a door leaf glosses at grazing angles. **A feature reaches every
   pass that reads it**: the room probe was bound to the mirrored lighting
   pass and not the main one, and for a round nothing mirrored the room while
   the shader was right — when a look depends on a binding, dump what the pass
   reads (`OC_PLANAR_DUMP`, `OC_RG_DUMP`: raw RGBA16F at half resolution, read
   with numpy) before tuning the look; a new uniform row hung a set's probe
   bake while the game rendered on — grow into a free slot, and run the set's
   bake first after a uniform changes. **Photorealism's levers here**: the
   room's coloured bounce (the probe's diffuse at three quarters; the
   hemisphere's ground the bright half where a ceiling hangs over a sunlit
   floor), glazed tiles (0.22, the grout matte), still water that mirrors (a
   BRIGHT column mirrors bright — a dark one mirrors into the dark body unseen;
   the body dark with absorption; the mirror's highlights knee-rolled, or a
   sunlit edge is a one-pixel line that never bends), the water's bounce as
   spots from the surface outward (point lights at the surface light the
   water's own bottom instead), a camera low enough that the water stays in
   the frame under the thing it mirrors. **Judge at native resolution**: a
   judge shown an upscaled crop reads the resampling as a corrupted photograph.
   **Tiles from photographed faces** (`engine_demo::atlas`, `TileSpec::faces`):
   each tile cut from a delit photograph of a real glaze (ambientCG Tiles132B
   and Tiles141 by the game's `pool_faces`/`tile_faces`), the spec's colour
   over the face's mean and the face's lightness as the relief; where the CDNs
   do not answer, procedural faces with a photograph's statistics stand in —
   never a per-pixel jitter, which reads as render grain. **Faces from
   photographs**: Commons' seamless tile textures, cut inside their grout and
   delighted (`assets/src/textures/faces.py`, the game's `pool_faces`
   method) — a judge on the crops: "per-tile tone shifts, mottled clouding;
   could plausibly pass", where the procedural faces read "closer to CG than
   kiln-fired". **A ceiling mirrored in water must hold structure**: a flat
   bright field mirrored reads as paint; white beams on a mid-grey plaster
   mirror as a grid, and the water reads as a room's. **Water at grazing is
   a Fresnel mirror** (F = 0.22 + 0.78 (1−N·V)³): the columns' streaks run
   toward the camera; a swell (the map at a fifth, slow) under the ripples;
   lap rings at every pier. **A saturated red on a wet deck bleeds a red
   pool** (its mirror): a sun-faded, matte vermilion instead. **A bath's
   bottom under clear water is nearly as bright as its deck**: dump the lit
   frame the water refracts (`OC_SCENE_DUMP`) and measure the pool against
   the deck (0.15 against 0.4 read as an opaque plane); light the basin with
   the sky through each opening. **Refraction on the broad normal only**: the
   capillaries jitter the bent ray per pixel and the bottom becomes a noise
   texture; the sheen keeps the full normal. **Water's own Fresnel** (F0
   0.06, the fifth power): a raised base hides the bottom at a walk's angle.
   **Steps under water need a nosing band** (a stair of the floor's own tile
   is no stair), the coping a wet hand's width, the wall a meniscus fillet.
   **A waterline is the surface's material** (`Material::waterline(level, band,
   seed)`): painted in the G-buffer at the world's height where the surface
   meets the water — a graded tide, a chalk crust, a bead above the crests.
   Rings of geometry read as a decal; a map's line alone no judge resolved at
   a distance. **A uniform field reaches a draw only through the path's own
   packer** (`MaterialU::new` is the PBR path's; `from_material` another's):
   a line added to the wrong one changed nothing, and a red test found it.
   **A quad's uv is its world coordinate** (`face_at`): a map that carries an
   event at a height (a waterline) is set at its origin by the material's v
   offset, never by assuming v counts metres from a surface's foot — the
   Poolrooms' lines sat a metre above the water for a round of judges, and
   no one saw a waterline on any wall. Verify by a luminance profile across
   the line (dry, chalk, damp, scum, submerged: five numbers in order).
   **Before tuning what a judge does not see, prove it is in the frame**: a
   wet coping ring tinted red showed nine pixels at the frame's edge — the
   camera stood over it; the meniscus quads were there all along. **Caustics
   as a faint web** (0.25 of the strength a judge first asked for): at 1.6
   they smothered the treads they were meant to light. **Water reads by its mirror**: dark teal (an absorption
   that takes the bottom down over a metre and a half) so what it mirrors
   shows; a capillary layer over the ripples; the hall mirrored about the
   plane. **No prop of solid colour**: every named thing `paint_kind`;
   decals only for stains, films and foam; a fake shadow box never (the
   occlusion grounds it).
5. **Light from the place**: every light from a fixture a viewer could name
   (a skylight, a tube, a sign), never from nowhere; a key with shadows (at
   most four spots cast), a fill, a rim; fog the colour of the place's air
   with a density that shows a shaft but keeps the far wall; the post
   (exposure, bloom on what glows, SSAO, SSR on water and wet tile,
   vignette). Emissives go on what is a light, nothing else. A bright room
   (white tile, daylight) has no contrast unless the sun is angled and
   narrow and the hemisphere ambient is held low: the Poolrooms' first stills
   were a milky 160–230 everywhere. The sun's spot hangs under the ceiling,
   never inside a skylight's well (it lit the well's walls to paper white,
   which read as blown windows). The volumetric fog marches 16 steps over
   `fog_max_distance`: keep that near the room's far wall or a shaft becomes
   a blob. Water is `Material::water(WaterSettings)`: a surface seen through,
   the bottom's tiles bent and absorbed by depth, the web thrown on the
   bottom, a sheen of what the screen holds — and it needs a basin a bent ray
   can reach (a pool whose floor lies under the room's floor has nothing to
   show through it). Ripples a third of a metre across bend the bottom
   tightly; long swells smear it. The game's pipeline has the same water
   (`Patch::Water`); `poolrooms --legacy` renders a set through it, side by
   side with the deferred path.
6. **Motion that is seen**: each moving thing a pure function of `time` and
   a seed (the particles: `ParticleSystem::dust` in a shaft, `steam` over
   water; a light's intensity, a fan's turn or a wave's mesh written from
   `time` on the scene's own `lights` and `instances`), never in step with
   each other. Five things move in the wide shot, three in a close one, and
   together they take a tenth of the frame or more: dust in the light, water
   that ripples (a grid mesh a phase of a period, its material a phase of a
   drift), a hanging lamp's sway, a fan, a sign that flickers. Water is sold
   by its depth tint, its waves, its webs of light and its sheen at grazing
   angles: screen-space reflections in this engine are faint (Fresnel at 4 %,
   a 22-step march) and fall where the camera is, not where you would like
   them. A frame in which nothing moves is a photograph of a model.
7. **Look-dev, one or two passes**: the contact sheet (`--shots`, 2 columns
   of 640x360) is read once with vision (`image_analysis` on a copy scaled to
   ~1000 px: the full sheet times out) and by its numbers (the share of a
   frame clipped above 250 or below 40: a milky frame has neither); the
   faults named (framing, occlusion, tiling, flatness, blown highlights, a
   dark frame hiding a fault), fixed, and the sheet read once more. A detail
   in a map reads only where light falls on it: the Poolrooms' waterline was
   in its maps for three rounds and read as absent until a sun pool was moved
   onto the column and the shot set on its lit face — aim a shot at what it
   is about, lit, and check a face's pixels by its numbers (a face in shade
   turns a chalky band and a dark film into two greys). A frame that looks
   wrong is triaged in seconds (`triage-shot`), a round is judged by the
   `art-critic` (`visual-review`), never by its author's eye alone. Calibrate
   the judge against the canon before it judges the set: the genre's
   reference images, put the same question, score what they score (the four
   Poolrooms references 5–7 under the same pass, with the tells a set can
   beat and the strengths to build on: warm sun against cool shadow, arches
   fading to dark, a camera exposing for a bright room from a dark frame);
   then match their tonality by numbers (mean luminance, the share of dark
   pixels) before a frame is argued over. Judge from angles, not from one:
   the floor, the ceiling, the space, the water, each its own shot (a detail
   where a key lands — the drain in the sun's pool, the sockets at the
   coping — and a frame within a frame: the dark corridor into the lit hall).
   The judge is not one voice: the same still scored 4 to 6 from round to
   round; record the spread, not the best.
8. **Walk it**: the window (`cargo run --release -p <set>`) is first person:
   WASD, the mouse when the pointer is locked (click), eye 1.65 m over the
   ground (a height function: the deck, the steps, the basin), collision
   against the walls and the columns (push-out, never a pass-through), Esc
   to quit. The frame loop is the engine's (`engine::app`); the set is drawn
   into the window's drawable by the gfx layer (`render_to_native`), and the
   facade renderer is given an empty frame on an 8x8 scratch target only so
   the loop presents. The headless proof is `--walk`: frames every few steps
   along a scripted path (in at the door, down the steps, along the water),
   written as a sheet; read it for clipping, the ground under the feet, the
   far room closing the view.
9. **Determinism and the gates**: the same seed and time give the same
   pixels (render twice, compare the SHA-256 of the PNGs; another seed must
   differ); no clock, no foreign randomness, the engine's `dmath` for every
   transcendental (`clippy.toml`). Build every binary that shares the kit
   (`cargo build --release -p engine-demo --bins` in `lab/`): a set depends
   on the demo's library alone, so a moved helper breaks the demo's binary
   where no set is looking. `cargo test -p engine --test gfx_backend_boundary`
   (the set's files stay platform-neutral; only `window.rs` touches Metal),
   `cargo xtask check --fast` for the repository (the structure test: the
   paths a doc names exist).
10. **Record**: `lab/README.md` (what the set shows, its commands, its
    keys, what the engine gave and what it did not), a line in
    `docs/engineering/ARCHITECTURE.md` where it lists the demo, the contact
    sheet and the walk sheet under `target/scratch/<set>/` (untracked). The
    lab is apart from the game: no ledger entry, no fixture, no golden.
    Commit with pathspecs (`git commit -m … -- <the set's files>`): several
    sessions share one checkout and one index, and a plain `git commit` takes
    whatever another session has staged (a commit of the Poolrooms' once
    carried sixty files of the materials remake under its message; it was
    unpushed, undone with `reset --soft` and made again with its paths). The
    `pre-bash` hook refuses such a commit now; a worktree of the set's own
    (`cargo xtask session start <set>`) has an index of its own.
