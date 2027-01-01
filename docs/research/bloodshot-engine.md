# Blood's film engine (Bloodshot), and the renderer upgrades it suggests here (2027-01-01)

**The brief.** Research "Blood / Bloodlust" as a reference for making 3D sets and
quality visuals, look into its engine, and say which upgrades would bring this
game's renderer toward the same quality and realism. This is a follow-up to
[`rust-engine-options.md`](rust-engine-options.md) (2026-12-23), which chose
upgrading the custom engine over a Bevy switch; since then `engine::gfx` grew its
deferred PBR style (shadow maps, SSAO, SSR, volumetric fog, bloom, ACES) and the
lab's sets (the Poolrooms) are built on it ([`../../lab/README.md`](../../lab/README.md)).
This note reads the reference engine and lists what it does that ours does not,
in the order it is worth building.

## What "Blood" and "Bloodlust" are

- **Blood** is a programming language ([blood-lang.org](https://blood-lang.org),
  [anomalyco/blood](https://github.com/anomalyco/blood), MIT, ~34k stars as of
  2027-01-01): refinement types, an effect system, zero-unsafe, native and
  WebAssembly targets, built by Anomaly (the same org as OpenCode and SST).
- **Bloodshot** ([anomalyco/bloodshot](https://github.com/anomalyco/bloodshot),
  MIT, v0.1.0 targeting Blood 0.0.30, ~8.8k stars) is "a code-first film studio
  written in Blood": an offline filmmaking engine — 3D modelling, MetalRT path
  tracing, simulation, 2D motion graphics, compositing, editing and audio in one
  deterministically rendered native binary (~5 MB).
- **No anomalyco project named "Bloodlust" exists.** Nearest hits are unrelated
  (`koralexxvi/bloodlustEngine`, an abandoned 2D SDL3 engine; game-jam entries;
  "Bloodlust" portfolio pieces). Bloodshot is taken as the reference; if another
  "Bloodlust" was meant, this note covers the Blood ecosystem's graphics engine
  anyway.
- **What it is not:** a game engine. It renders frames a shot at a time from a
  pure function of the timestamp (`Scene(t_ns) -> frame`); it has no gameplay
  loop, no streaming, no shipping runtime. The borrowable value is its *techniques
  and data layout*, not its runtime; no code is copied (MIT either way).

## Its engine, subsystem by subsystem

Read from its [README](https://github.com/anomalyco/bloodshot) and
[ARCHITECTURE.md](https://raw.githubusercontent.com/anomalyco/bloodshot/dev/ARCHITECTURE.md)
(kept as found, 2027-01-01; not run here).

| Layer | What Bloodshot does |
|---|---|
| **Geometry** | Meshes in code: lathes, sweeps, lofts, splines, subdivision; parallel sparse **SDF sculpting and booleans up to 1024³** then meshing; procedural noise fields; SVG paths; glTF/GLB import and export |
| **Materials** | **OpenPBR**: dielectric substrate/coat IOR ratio, slope roughening, internal-reflection series, two-way `coat_color`, thin-film interference (thickness and sigma), Cauchy dispersion (`abbe = 20/d`), Beer absorption, solid-volume scattering (`sigma_t`), mapped anisotropic GGX with a VNDF/Smith LUT (Turquin energy compensation), clearcoat, sheen, mineral staining, **thin-film wetness** (a separate specular water ray split off the wet substrate), hair fibers, subsurface |
| **Textures** | 16-bit procedural PBR bakes; full mip chains for 2048 sources in one argument buffer; **16× anisotropic samplers driven by projected camera ray differentials**, widening the cone on indirect rays |
| **Transport** | **MetalRT path tracing** on Apple Silicon (hardware BLAS/TLAS, a motion TLAS for the shutter, PSOs keyed by feature set); Owen-scrambled Sobol sampling with a 128² light-proposal tile; ReSTIR-style reservoir seeding; an optional **probe grid** (six irradiance faces + two distance moments rebuilt from the TLAS for diffuse bounce); **photon-mapped caustics**; exact environment CDF; finite emitters, projector apertures, IES; daylight metering from an HDRI against a grey-card exposure |
| **Reconstruction** | Demodulated diffuse/glossy filtering with albedo restored once; glossy taps bounded by the GGX cone; **temporal accumulation up to 12 exposures**; SVGF-style reprojection (unfold mirror hits, carry Snell displacement for glass); 3×3-cell direct-light probe; firefly clamp; optional OIDN |
| **Volumes** | Exact extinction for heterogeneous air: rotated equidistant density samples, affine endpoint-trend removal, sampled-pivot U-statistic correction (Air3D); a half-res scatter pass; plume volumes |
| **Film finish** | **AgX** (with OCIO film-stock grading); a **deep float RGBA16F canvas** through layers, lens, shutter and grade, rounded once with sub-code/TPDF dither; bloom as a Dual-Kawase pyramid in linear light, red emulsion, **halation, diffraction, dispersion**, vignette, grain; 16-bit PNG/EXR, ProRes 4444, HEVC |
| **Camera** | Thin-lens depth of field; shutter as Hann-weighted sub-exposures integrated in RGBA32F; a 64-tap linear bokeh MacroLens |
| **Simulation** | Fluids, shallow water and wet films, FFT ocean, splashes, fire/smoke plumes, cloth (XPBD/AVBD), soft and rigid bodies, fracture, hair (implicit Cosserat), trees and foliage, particles, arcs, rigging with lip-sync — all deterministic functions of the clock, so they can be *pre-baked* as set dressing |
| **Verification** | A CPU frame lint (pops, jumps, stray pixels, geometry overlap, screen-space clearance) in milliseconds per frame before any GPU work; `measure`, `qa`, `--pick`, `catalog`; deterministic proof slices; typed units (`EvenPx`, `Fps`, `ShutterDeg`) and `@budget(max_heap_allocs: 0)` |
| **Language** | Blood: a compile-time DAG of batches (no backward edges), ownership/affine types, refinement types, an effect system, zero unsafe — the machinery that makes "one film = one ~5 MB executable" work |

## Where this engine stands today (2027-01-01)

From [`../engineering/ARCHITECTURE.md`](../engineering/ARCHITECTURE.md), *Rendering*,
and the code in `crates/engine/src/gfx`:

| Area | Today | Gap against Bloodshot |
|---|---|---|
| Styles | `FrameStyle::Pbr` (lab sets, gfx tests) and `FrameStyle::Legacy` (the game) | two material models to keep in step; the game's is Lambert/Phong + patches |
| Direct light | tile-clustered (16×16 px, 96/tile, 1024 local lights, 4 suns), shadow maps (4 spot slots) | no area/rect lights, no IES, no photometric calibration; hard-ish shadow filtering |
| Indirect light | place-based RGBA light map (light, openness, ceiling/floor), one **room probe** (a lat-long map baked from the renderer's own frames, PBR style only), contact shadows, corner occlusion from the light map | no ray-traced bounce; probe is rasterized; the game's style does not read the probe at all |
| Shading | GGX (PBR style), energy-normalized GGX specular for Phong (legacy), SSR, planar reflection (off in the game), water pass with bent refraction and a caustic web (4 lights), glass/portal windows, wear and wear-by-use, micro relief from luminance | no coat/clearcoat, sheen, anisotropy, dispersion, thin-film, subsurface, thickness-based absorption; wet is a shader property, not a water ray; caustics are a scrolling greyscale web, not traced |
| Volumes | half-res fog raymarch with shadow shafts, particles, HDR ceiling dust | extinction is homogeneous/approximate; no plumes; no depth-aware denoise |
| Post | ACES tonemap in the PBR composite; legacy: FXAA, S-curve, saturation, vignette, CSS filter, film grain (R30); 8-bit RGBA8 composite in legacy | no AgX, no float composite chain in the game, no halation/dispersion/dither, no exposure metering |
| Sampling | single-sampled + FXAA edge resolve; MSAA scene target in the old renderer | no temporal accumulation, no denoiser, no cone-bounded glossy filtering, no firefly clamp |
| Geometry | Blender-modelled prop parts (`.bin`), procedural canvases and photographs; no SDF, no subdivision, no GLB runtime | no SDF sculpting/booleans, no bevels from curvature, no lathe/loft/subdivision |
| Verification | golden frames, look statistics, visual playtest (gaps, flicker, clipping, flat, coplanar), blind A/B, `cargo xtask range --look` | no path-traced reference to grade against; per-frame CPU lint is partial (no overlap/pop check before rendering) |
| Assets/pipeline | deterministic `(seed, level)` build; lab kit (`engine-demo`) + sets (`poolrooms`) | sets and the game build differently; no shared GLB/PBR map interchange with an outside studio |

## Suggested upgrades, in the order worth building

Each row: what Bloodshot has that we lack, what to build, where it lands, and the
risk. Nothing here touches the `(run_seed, level)` purity rule; the bakes below are
functions of the level build.

1. **An offline ray-traced reference and bake path (MetalRT, lab/xtask only).**
   Bloodshot's whole realism floor comes from path-traced transport: bounce, soft
   area shadows, traced caustics, and an irradiance probe grid. We can have most of
   that *without path tracing the frame*: (a) a **reference renderer** that path
   traces a `gfx::Scene` at high spp (the scene/material/light data in
   `crates/engine/src/gfx/scene.rs` and `frame.rs` are already platform-neutral) and
   writes a still or an error map to grade the raster styles against; (b) **baked
   GI**: replace the light map's ambient and the room probe with ray-traced
   irradiance — a directional light map / small irradiance volume per place, a
   proper reflection probe, and traced caustic maps — stored with the level, keyed
   by seed. The engine already has the delivery slots (`FrameSettings.probe`,
   `Patch::Caustics`, the light-map patch). Lands: a new `gfx/rt` bake tool in
   `lab/` or `xtask`, plus inputs in `frame.rs`. Determinism: bake from the level
   build with a fixed sample sequence and a seed derived from `(run_seed, level)`.
   Risk: MetalRT needs macOS 15+ Apple Silicon; keep a CPU path for CI.
2. **OpenPBR-lite materials.** Add to `gfx::Material` the lobes this game's
   surfaces actually need: coat/coat-roughness (glazed tile, varnished paint,
   lacquer), sheen (cloth, carpet, paper), anisotropy (brushed steel, wood,
   extruded plastic), thin-film wetness as a *second specular ray over the wet
   substrate* (the Poolrooms' deck, corridor floors), dispersion + thin-film for
   glass and the water sheen, and subsurface for skin/ears/paper/plaster. Add a
   Bevel-normal term from mesh curvature so prop edges catch highlights (wear on
   convex edges already exists — this is the optical counterpart). Lands:
   `gfx/scene.rs`, `metal/uniforms.rs`, `lighting.metal`/`gbuf*.metal`. Keep the
   legacy surface model intact until the game switches styles.
3. **A filmic transform that holds highlight hue, in float.** Move the game's
   composite off the S-curve to AgX (or at least the ACES the PBR style already
   uses) applied in linear RGBA16F, rounded once with TPDF/sub-code dither; add
   halation and a touch of dispersion/bloom in linear light; meter exposure per
   place from a grey card instead of a fixed scale. Lands: `legacy_metal`
   composite + `post.metal` + the composite texture format. This is the cheapest
   visible jump: the game frame evidence below reads flat partly because the
   legacy grade never sees HDR.
4. **Sampling and reconstruction.** For headless stills/goldens, a deterministic
   fixed-pattern supersample (rotated grid, N fixed taps, no temporal state) buys
   clean edges without breaking replay/golden exactness; for the water pass, SSR
   and fog, borrow Bloodshot's demodulated diffuse/glossy filter + GGX-cone glossy
   taps + firefly clamp (a fixed, deterministic spatial denoise; no temporal
   history in the game). Lands: `ssr.metal`, `water.metal`, `fog.metal`, the
   composite chain.
5. **Lights with shape and photometry.** Rect/area lights with shape-aware
   sampling (emit from the fixture, not a point), IES profiles for the sodium and
   tube fixtures, and soft shadow filtering (penumbra growing with distance).
   Lands: `gfx/scene.rs` `Light`, `metal/lighting.rs`, `shadows` pass.
6. **Water and caustics made physical.** Beer absorption by depth/thickness in the
   water pass (the game's pool alone today), caustics from the bake (item 1) or a
   small photon pass in the lab, wet-film as a material lobe (item 2), and a
   shallow-water/ripple solver for sets and pre-baked set motion (Bloodshot's
   iWave/FFT/shallow-water are deterministic functions of time). Lands:
   `water.metal` + the lab's set kit.
7. **Volumes that hold at any depth.** Bloodshot's Air3D extinction (rotated
   equidistant density samples, endpoint-trend removal, U-statistic correction)
   replaces the homogeneous approximation; pre-baked vent steam/dust plumes as
   volumes, the steam column the demo already draws. Lands: `fog.metal`, particles.
8. **Set geometry from SDF and procedural surfaces.** SDF sculpting/booleans for
   chips, cracks, eroded tile and grout recesses, and lathe/loft/spline/subdivision
   factories in the `lab/engine-demo` kit (`lab/engine-demo/src/lib.rs`); export a
   `.bin` for the game as the prop pipeline already does. Lands: `assets/src`, the
   lab kit, `xtask assets props`.
9. **Reference-graded QA.** Add Bloodshot's `measure`/`qa`/`--pick` habit to the
   gate: a path-traced reference vs raster error map per material family (item 1),
   numeric bands on the set stills (contrast, tiling/flatness already exist; add
   clipping and noise), and a cheap CPU pre-render lint for geometry overlap and
   pops (the visual playtest catches these after the fact). Keep every rule named
   (a slug), as the playtest and look stats already do.
10. **What not to do.** Do not path trace the frame: [`../engineering/PERF.md`](../engineering/PERF.md)
    holds a 60 fps class budget and the game is headless-deterministic down to
    native stream draws. Do not adopt Blood or Bloodshot's build as a runtime
    dependency; borrow techniques and data layout only. Do not let an offline bake
    read the clock or a save: it is a function of `(run_seed, level)` like the
    level itself.

## Using Bloodshot directly as a look-dev bench (optional)

For a set or a material before shader work: author the reference set and camera in
Bloodshot (`bloodshot` CLI, macOS arm64 — Blood toolchain pinned by its
`scripts/install-toolchain.sh`), export glTF/GLB plus 16-bit PBR maps, import into
the lab's kit, render the same camera through `FrameStyle::Pbr`, and compare against
Bloodshot's still. It is early software (v0.1.0, breaking changes before 1.0), so
treat it as a reference renderer, not a pipeline. Remember its licence: MIT (Blood
too); no assets or code shipped from it without the licence line.

## Evidence from this session

In a worktree of its own (`.agents/worktrees/bloodshot-ref`, branch `bloodshot-ref`,
from `4a351fe5`; its `target/` cloned in 11 s, the game binary built in 30 s):

- `target/scratch/bloodshot-ref/level4_seed4242.png` — the rooms through the game's
  legacy style (level 4, seed 4242, 120 frames): walls and ceiling read flat, no
  bounce and almost no corner occlusion; 310 draws, 64,639 triangles, 28 lights.
- `target/scratch/bloodshot-ref/level1_seed4242.png` — the Building approach
  (`--level 1 --seed 4242 --play --frames 90`): 641 draws, 1,036,069 triangles.
- `target/scratch/poolrooms/` — the Poolrooms set through the PBR style
  (`cd lab && cargo run --release -p poolrooms -- --shots`): 18 stills at 1600×900,
  contact sheet and manifest, 7.9 s total, 26 passes, 28 lights, 4 shadow maps,
  12–27 ms a frame. The set reads close to a photograph where the game's frame does
  not — which is exactly the gap items 1–4 are aimed at (baked bounce, filmic
  highlight roll-off in float, clean sampling).

## What landed on this branch (`bloodshot-ref`)

- **U3 — AgX, selectable.** `PostSettings::tone` (`ToneCurve::Aces` default, `ToneCurve::AgX`):
  Sobotka's inset/log2/sigmoid/outset curve in `post.metal`, in the free `style.w` slot;
  display-linear out so the existing grade and sRGB encode follow. The Poolrooms and the
  engine-demo sets take it with their grade re-tuned (contrast/saturation/exposure). The
  game's legacy composite (S-curve) is unchanged; adopting it there wants a blind A/B and
  a golden re-record. Evidence: `target/scratch/bloodshot-ref/02_*`.
- **U2 (part) — clearcoat.** `Material::clearcoat(amount, roughness)` plus a fourth
  RGBA16F G-buffer target (main and planar passes), a dielectric lobe in `lighting_fs` for
  every local light and sun, its mirror of the probe/hemisphere, and the base dimmed by
  what the coat reflects. Legacy materials leave it zero. The Poolrooms' glazed tile
  takes 0.55 at roughness 0.14. Evidence: `03_coat_pool_*` against `02_after_agx_grade_*`.
- **U4 (part) — a still's supersample.** `ImageRgba::box_downsample(n)` (linear-light
  average, dmath) and `--ss` (default 2) in the Poolrooms and the engine-demo stills:
  fixed-pattern, deterministic, no history. Evidence: `04_ss1/` against `04_ss2_pool_*`
  and the 1:1 crop `04_ss_compare_crop.png`.

Remaining from the list above: U1 (offline MetalRT reference and bake — the largest and
the first in value), the rest of U2 (sheen, anisotropy, wet-film as a split specular ray,
dispersion/thin-film, subsurface, bevel normals), U5 (area lights, IES, penumbra), U6
(traced or baked caustics, wet film), U7 (Air3D-style extinction, plumes), U8 (SDF
geometry, lathe/loft/subdivision factories), U9 (reference-graded QA, pre-render lint).

## What could not be verified

- Bloodshot was not installed or run here (it needs the Blood 0.0.30 toolchain):
  every claim about it comes from its README and ARCHITECTURE.md as of 2027-01-01.
- "Bloodlust": no matching project in the Blood ecosystem was found; the nearest
  names are unrelated (see above).
- Whether MetalRT is available on this Mac was not tested (macOS 15+ Apple Silicon;
  the lab's backend already runs Metal, not ray tracing).
