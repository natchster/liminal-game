# Prop parts in Marmor: the modelling contract

The prop pipeline has two toolchains, and a family lives in one of them:
Blender's `propkit` (`assets/src/blender/props/README.md`) and Marmor, here.
Both build parts the same way for the game (`cargo xtask assets props` packs
them into `crates/game/assets/prop_meshes.bin`, compared part by part), and
both hold the same contract: a part replaces a primitive of a placer, built in
that primitive's frame at its canonical size, one material, within its
triangle budget, the real thing at arm's length. The difference is the
modeller: Marmor is a pure-Rust solid-modelling engine with a declarative
pipe language (`Marmor-Pipe`), built for coding agents; it is fast (a family in
about 0.2 s against Blender's 0.6 s startup), strict (every part a closed,
watertight solid unless it is a surface) and deterministic (byte-identical
across runs). Why it was chosen over Blender for the props, with the
measurements, is in `docs/engineering/DEVELOPMENT.md`, *Assets*.

Families move here one at a time (`docs/plan/PROPS.md`, *The Marmor
migration*); a family's `.py` is deleted when its `.marmor` builds the same
parts. The pilot is `core/radiators_and_overturned_chairs.marmor`, the worked
example. `zz_selftest.marmor` builds every shape of the kit once (`--batch
zz_selftest`; a full build leaves it out). The old notes of a family
(`docs/research/props-remodelling/<family>.md`) stay with it: what each part
is, its sources and sizes, what was left and why.

## Files per family

| File | What |
|---|---|
| `<theme>/<family>.marmor` | The parts, Marmor-Pipe (the kit's defs prepended by the build); a family's file name is its batch name (`--batch`) and is unique across both toolchains |
| `docs/research/props-remodelling/<family>.md` | Its notes, as before |

## The frame

Marmor-Pipe is built Z-up, in metres; the game is +Y up, +X right, +Z toward
the viewer. The build exports glTF, which is Y-up: the game's own frame, so
nothing is converted by hand. The mapping is

    game (x, y, z)  =  Marmor (x, z, -y)

so **up is +Z**, and the game's "toward the viewer" (+Z) is Marmor's **-Y**.
The kit's `gmove(x, y, z)` and `grot(x, y, z)` take the game's coordinates (a
`grot` is for one axis at a time: about X stays X, about Y (up) is about Z,
about Z is about -Y); a primitive's own axes are Marmor's (a `cyl` stands on
+Z, a `revolve` turns about +Z, a `torus` lies in XY). The frames are written
in the game's dimensions: `f_box(w, h, d)` is w along x, h up, d along z.

## A part

```
Radiators__body__frame_box = f_box(0.70, 0.50, 0.10)
Radiators__body = rbox(0.0574, 0.44, 0.086, r=0.014, segs=2) | gmove(-0.315, 0, 0) | array(10, step=(0.07, 0, 0), union=false)
  | add(rbox(0.70, 0.05, 0.06, r=0.012, segs=2) | gmove(0, 0.215, 0))
```

- **Name:** `<PlacerNameWithoutPlace>__<role>` in CamelCase, as before. Names
  starting with `_` are local (helpers), never exported.
- **Frame:** every part has a `<part>__frame_<kind>` part beside it, `kind`
  one of `box`, `cyl`, `sphere`, `torus`, `plane`, `other`, built with the
  kit's `f_box`, `f_cyl`, `f_cone`, `f_capsule`, `f_sphere`, `f_torus`,
  `f_bounds(lo, hi)` (any other primitive: its bounds). Its bounds are the
  frame's; the game derives the part's texture convention from the kind and
  fits the part to its primitive's bounds. **The part must fill its frame**
  (error above 35 %, warning above 10 %; a thin axis may bow by a quarter of
  the part's size). The frame parts are not packed.
- **Budget:** `budget_for(frame)` as `propkit`'s (about 100 triangles for a key
  to 1800 for big furniture); over is a warning, over 125 % an error.
  `# budget=N` on the part's lines raises it, with the reason in a comment.
- **Shading:** every part is shaded as `propkit.finish` shades it, `smooth(35)`
  with Blender's weighted normals (`average_normals(face_area, 50)`: flat
  faces flat, bevels soft); the build appends it. `# shade=flat` for a faceted
  look, `# smooth=180` for a soft thing, on the part's lines.
- **Comments:** `#` to the end of the line. An indented comment line belongs to
  the part above it; a line that starts with `Name =` begins a part, and its
  continuation lines start with `|`.

## Solids, joins and booleans

Marmor's parts are **closed solids** by default, and it refuses two shells in
one part that overlap or share a wall (no z-fighting). propkit joined
overlapping shells freely (`+`); here:

- **`join(b)`** when the shells stand apart or touch only along an edge or a
  point: free, the triangle count stays (an `array(…, union=false)` of parts
  that do not touch is the same).
- **`add(b)`** where they overlap: a true union, watertight, no hidden faces,
  but intersection curves add triangles (the radiator's body: 2712 against
  propkit's 1384 for 14 shells inside each other, 19 % of its surface hidden).
  Try `join` first; where Marmor refuses, union (and raise the budget with a
  reason) or leave a hairline gap (under 0.5 mm) where the union would cost
  too many.
- **`cut(b, at=[…])`**, **`intersect(b)`**: exact booleans; `at=` places
  several copies of one cutter.
- **Open surfaces** (a sheet of paper, a decal) only by `plane`, `circle`,
  `grid`, `sheet`; `thicken(t)` makes one solid. Every other part is checked
  watertight by `marmor eval --strict`, and a part that cannot close fails
  the build with the reason.

## Noise: propkit's Perlin, through Blender

`| noisy(amount, scale=20, seed=0, axis=None)` as the **last op of a part**
displaces every vertex by propkit's own `noisy` (Blender's Perlin, the values
the Blender families get), so a ported part keeps its crumple. It must be the
last op: the build takes it out, exports the clean part, and
`assets/src/marmor/noise.py` runs once per build in Blender headless to
displace and finish every noisy part with `propkit.noisy` and
`propkit.finish` (the same normals). An op after `noisy` is an error; where
propkit had one (11 parts of 183), move the noise last and say so in the
header: the bevel or cut then runs on the clean shape and is crumpled with
the rest. `axis=(x, y, z)` is in the game's frame. A bespoke warp
(propkit's `bend`, `taper`, a dish) is `set_position("(…x y z…)")` with the
formula in Marmor's frame (`zz_selftest.marmor`, T_bend).

## Workflow

```sh
B=radiators_and_overturned_chairs   # a family, or a theme: B=core
# 1. build it: strict checks, frames, budgets, and each part compared with
#    crates/game/assets/prop_meshes.bin
cargo xtask assets props --batch $B
# 2. a full build writes prop_meshes.bin (unchanged parts keep their bytes),
#    then refresh the parts table and review its diff
cargo xtask assets props --write
REGEN=1 cargo test --release -p game --test asset_lint
# 3. in the game: the prop on real levels, framed by a camera (add-prop, step 5)
```

Marmor is found as `$MARMOR`, else `marmor` on the path, else
`target/marmor/bin/marmor`; when that is missing the build makes it once from
its pinned tag (`cargo install --git`, a pure-Rust workspace, a few minutes;
`docs/engineering/BUILD.md`). A preview while modelling, without the game:

```sh
marmor eval --scene --render preview.png --out /tmp/parts.glb target/xtask/assets/props/<family>.marmor
marmor render --view iso --out iso.png target/xtask/assets/props/<family>.marmor
```

(the script the build wrote: the kit, the family, the shading).

## Kit reference (`assets/src/marmor/kit.marmor`)

| Build | |
|---|---|
| `rbox(w,h,d,r=0.005,segs=2)`, `chamfer(w,h,d,r)` | a box with rounded (segs ≥ 2) or chamfered edges, in the game's dimensions |
| `gcyl(rt, rb, h, segs=32)` | a cylinder or frustum standing on +Y, centred (propkit's `cyl`) |
| `screw_head(r, h)` | a slotted dome head lying on +Y |
| `gmove(x,y,z)`, `grot(x,y,z)` | the game's move and rotation (one axis at a time) |
| `f_box`, `f_cyl`, `f_cone`, `f_capsule`, `f_sphere`, `f_torus`, `f_bounds` | the frames |

The rest is Marmor's own (`marmor spec`, about 1,150 tokens; `marmor spec
--topic bevel|deform|curves|…`): `box`, `cyl`, `cone`, `sphere`, `torus`,
`pipe`, `revolve` (propkit's `lathe` and `vessel`: a profile `[(r, z), …]`
bottom to top), `extrude2d` (its `prism`), `tube` and `sweep` (its `tube`),
`text3d`, `thread`, `gear`, `bevel`, `fillet`, `subsurf`, `solidify`,
`deform`, `displace`, `decimate`, `pattern_*`. propkit's `slab` is
`grid(w, h, nx, ny) | solidify(t, offset=0)`; its `lathe` a `revolve`; its
`prism(outline, depth)` an `extrude2d(outline, -depth/2, depth/2) | rot(90, 0, 0)`.

Tips:

- A `revolve` profile goes bottom to top; a point with r = 0 closes the end.
- Build a cutter slightly bigger than the depth you want, and poke it through.
- `noisy` on a coarse grid does nothing useful: a finer grid first.
- Check in the census shots that normals are not inverted; a part built with
  a negative scale flips them (Marmor refuses a reflected part rather than
  ship one inside out).
