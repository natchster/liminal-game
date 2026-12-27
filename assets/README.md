# Asset sources

The game embeds three mesh files, `crates/game/assets/prop_meshes.bin`,
`crates/game/assets/creature_meshes.bin` and
`crates/game/assets/bodies.bin`, and the Building's photographed surfaces,
`crates/game/assets/textures/*.jpg`. This folder holds what they are built
from: Blender (bpy) scripts and Marmor-Pipe scripts, no binary models;
and the scripts that make textures of CC0 photographs, no images. No generative model is used (see
`crates/game/assets/manifest/`).

| Path | What |
|---|---|
| `src/marmor/props/<theme>/<family>.marmor` | the prop parts modelled in Marmor (the families moved from Blender, the pilot first; `docs/plan/PROPS.md`, *The Marmor migration*): a folder per theme of the placers and `game/` for what the game places itself (`zz_selftest.marmor` is a test batch) |
| `src/marmor/props/README.md` | the modelling contract in Marmor: the frame (Z-up, the game's +Y up), frames as `__frame_` parts, joins and unions, noise, the workflow; the index of what has moved |
| `src/marmor/kit.marmor` | the shape kit the Marmor families use (the game's coordinates as `gmove`/`grot`, the frames, `rbox`, `gcyl`, `screw_head`), prepended to every family by the build |
| `src/marmor/noise.py` | the Marmor families' noise pass: a part whose last op is `noisy(…)` is displaced by propkit's own `noisy` (Blender's Perlin) and finished, run once per build in Blender headless |
| `src/blender/props.py` | builds the prop parts still in Blender: runs each family in `src/blender/props/<theme>/`, a folder per theme of the placers and `game/` for what the game places itself (`zz_selftest.py` is a test batch) |
| `src/blender/propkit.py` | the shape kit the families use (boxes, lathes, sweeps, noise, booleans, the `finish` step that bakes normals) and the triangle budgets |
| `src/blender/props/README.md` | the modelling contract, and the index of the families by theme; each family's notes (what each part is, what was left and why) are in `docs/research/props-remodelling/` |
| `src/blender/creatures.py`, `skinned.py`, `skin_*.py`, `SKINNED.md` | the old creatures (`creature_meshes.bin`, kept as stored): rigid parts, and skinned bodies built over rest-pose rig dumps |
| `src/creatures/build.py`, `kit.py`, `hm08.py`, `body_*.py`, `sources.json` | the creatures' bodies (`bodies.bin`): skeletons, MakeHuman CC0 bodies and their targets, bone-heat weights |
| `src/textures/sources.json` | the photographs the Building's surfaces are made of: where each is, its author, licence (CC0) and SHA-1 |
| `src/textures/build.py`, `texlib.py` | fetch and check the photographs, and make each texture: rectify, cut along joints, quilt (Efros and Freeman), wrap along least-error seams, take off the slow light, grade to the surface it replaced |
| `src/textures/recipes/` | a family's recipes, a module a family (`from build import *`, `TEXTURES.update`): the engine and the families not yet moved stay in `build.py`; a new family is a new file here |
| `src/jahamun/set.py`, `textures.py`, `sources.json` | the Jahamun Tunnel (`crates/jahamun`): the place built in Blender from numbers and its light baked by Cycles (`set.bin`), its surfaces from CC0 photographs checked by SHA-1; how to run them: `crates/jahamun/README.md` |

## Rebuilding

**Props** (reproducible here):

```sh
cargo xtask assets props                 # build every family (Marmor, then Blender headless), compare part by part
cargo xtask assets props --batch toys,showroom   # a theme's families, or one family (compare only)
cargo xtask assets props --blend         # also a .blend per theme to open in Blender
cargo xtask assets props --write         # a full build replaces prop_meshes.bin (unchanged parts keep their bytes)
REGEN=1 cargo test --release -p game --test asset_lint   # then refresh the parts table, and review its diff
```

Blender is found as `$BLENDER`, else `blender` on the path, else
`/Applications/Blender.app`; Marmor as `$MARMOR`, else `marmor` on the path,
else `target/marmor/bin/marmor`, which the first build makes once from its
pinned tag (`docs/engineering/BUILD.md`). Every part's randomness is seeded
from its name, and noise vectors come from scalar Perlin samples
(`propkit.noise3`; `mathutils.noise.noise_vector` gives different values in
every Blender process; a Marmor family's `noisy` runs through the same
`propkit.noisy` in Blender), so two builds are identical and a rebuild
matches the committed file exactly.

**The props in Blender.** `--blend` also writes
`target/xtask/assets/props/blend/<theme>.blend`, one per theme (and
`game.blend`): a collection per family, each part an object named as the
game names it (`AbandonedLaptops__base`), laid out a row per family, in
Blender's frame (the game's +Y up is Blender's +Z). Every part is an
asset, catalogued by theme and family and tagged with its prop, and the
folder holds the catalogue file (`blender_assets.cats.txt`): add the folder
as an asset library (Preferences > File Paths > Asset Libraries) to browse
every prop in Blender's Asset Browser. They are made from the finished
meshes after everything is packed, so they change nothing the game gets
(the compare stays the same); they are a view of the props, not their
source.

**Creatures** (reproducible here; the redesign of `docs/design/ENTITIES.md`):

```sh
cargo xtask assets creatures                  # build every body in Blender headless, compare body by body
cargo xtask assets creatures --only hound     # some (compare only)
cargo xtask assets creatures --write          # a full build replaces bodies.bin and records its fingerprint
```

`src/creatures/build.py` runs every `body_<name>.py` beside it in an empty
scene. A body script builds a skeleton (`kit.Skel`: bones with a parent, a
head and a tail, in the game's frame), its meshes (MakeHuman's base body
with its targets (`hm08.py`), or metaballs, then voxel remesh,
displacement, decimation and vertex paint), and binds them with Blender's
bone heat (`kit.Body.skinned`, four bones a vertex) or to one bone
(`kit.Body.rigid`). Posing (`human.pose`) records which bone each vertex
follows (`posed.owner`); `anatomy.carry_values` carries it, or any mask,
through a remesh or decimation, so wasting a limb (`anatomy.waste`) thins
the arm's own skin and not the chest beside it, and `anatomy.relax_offsets`
smooths the offsets so no part steps against its neighbour. Faces are
sculpted in the head bone's rest frame, where MakeHuman's landmarks are
(the Smiler's orbits, cheeks and rictus: `body_smiler.sculpt_face`), and
teeth are built one by one along a dental arch fitted to MakeHuman's
(`anatomy.Arch`, `anatomy.teeth_row`: incisors, canines, premolars and
molars, each a little different). Cloth is draped by Blender's own solver
(`cloth.py`): a sheet laid over a hidden body or furniture, pinned where it
rests, settled at 4 cm, then made fine by a cubic B-spline over its grid
(`cloth.refine`) for detail the solver cannot hold (a face pressed into it);
the game's mesh is that drape thinned, its vertices keeping their places on
the flat cloth (UVs), so every other drape of the same grid, another pose,
is read off at the same places (`cloth.sample`) and kept as a morph (the
Watcher, `body_watcher.py`; the furniture under sheets, `sheeted.py`, in
the same linen, `linen.py`). The solver gives every vertex the same mass,
so a grid denser in one place drapes heavier there: simulate on an even
grid and refine after. The xtask packs what it wrote (int16 positions, int8
normals, sRGB bytes, bone slots and weights, morph offsets; see
`crates/game/src/assets/bodies.rs`) into `crates/game/assets/bodies.bin`.
Workbench previews of every body are written beside its JSON in
`target/xtask/assets/creatures/`; judge a body in the game, under the lamp,
not there. MakeHuman's files (CC0 1.0 since September 2020; its
`LICENSE.md`, section C) are listed in `src/creatures/sources.json` with
their SHA-1s and fetched once into `target/creature-sources/`. Noise is
`kit.noise3` (hashed value noise in NumPy), so the build repeats byte for
byte.

The **old creatures** (`creature_meshes.bin`) are kept as stored. Their
scripts (`creatures.py`, then `skinned.py` per type) build over a dump of
each rig's rest pose (`.cache/rigs/<type>.json`: every bone's name, parent,
matrix, head and tail), which nothing here writes, so no command rebuilds
the file; `SKINNED.md` records how they were made. Two of its parts are
still used: the Borrowed House's shadows' body (`shBody`, which blind
reviews preferred to a new one) and the Stairwell's face (`stairFace`); the
file goes when they move to new bodies.

## Gates

- `crates/game/tests/asset_lint.rs` — mesh lint (indices, bounds, normals,
  degenerate triangles, distance from the modelling frame, triangle budgets,
  skin weights) and the parts table `crates/game/assets/parts.tsv`.
- `crates/backrooms/tests/structure.rs` — the manifest covers every embedded
  file, its fingerprint matches, and its licence and generator are allowed.

**Textures** (reproducible here; Python with Pillow, NumPy and SciPy):

```sh
cargo xtask assets textures              # fetch the photographs once (target/texture-sources/), build, compare
cargo xtask assets textures --write      # replace crates/game/assets/textures/ and record the fingerprints
PYTHON=path/to/venv/bin/python cargo xtask assets textures   # a Python that has them
```

Each photograph is checked against its SHA-1 (Commons publishes one; the
Panelka files are checked inside the pack's zip) before anything is built.
Every step is seeded, so a rebuild with the same libraries gives the same
pixels; a different Pillow, NumPy or SciPy can move a texture by a level or
two, which the compare reports. The builds write a 3x3 tiled preview of each
texture to `target/textures/` beside it: look at it for seams.

