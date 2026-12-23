# Rust engine options for the next phase (2026-12-23)

**Recommendation: upgrade the custom engine in place. Do not switch engines now.**

Keep the deterministic `game` core, the placer generator, the custom audio graph and the headless test/replay/golden machine. Replace the rendering layer in stages (render graph, PBR materials and compressed textures, clustered lighting and shadows, screen-space and volumetric passes, baked/probe indirect light, GPU particles), and extend audio and procedural sets as engine features. Revisit Bevy only through the triggers in *What would change this decision*.

This rests on three findings.

1. **Only Bevy is a credible "more advanced" Rust engine today, and its macOS lighting story is not turnkey.** Bevy 0.20.1 (28 October 2026) has the strongest Rust rendering stack: PBR, clustered lights, point/spot/cascaded shadows, contact shadows, SSAO, SSR, volumetric fog, decals, atmosphere, light probes and light maps, compressed textures with mips, mesh shaders, and GPU particles through Hanabi. But Bevy's real-time path tracer, Solari, does **not yet support point, spot or rect lights** (directional, emissive, atmosphere and environment lights only) and has **no built-in denoiser on macOS**; its denoiser path is DLSS-RR, and MetalFX Ray Reconstruction for macOS is future work. Bevy's built-in light maps cannot be baked by Bevy: they come from an external tool, which is awkward for procedurally generated levels. Bevy's built-in audio is basic playback and spatial listening through rodio; complex soundscapes need Kira or our own graph. Particle support is not first-party, and Hanabi describes itself as under heavy development.
2. **The migration cost is mostly not the engine.** Our custom engine is 12,982 lines of Rust in 19 files. The code written against its scene, material, canvas and audio APIs is roughly 100,000 lines in `game` plus 61,784 lines in `placers` (473 source files), covered by 87 Rust files under tests directories plus golden frames, reference levels, placer fingerprints, recorded replays, offline audio tests, a custom HUD compositor, a cutscene engine and a synthesis graph. A Bevy switch replaces the presentation of all of that. The custom upgrade changes mainly the 13,000-line engine and keeps the rest.
3. **The six asks are engine features, not evidence that the game architecture is wrong.** The direct Metal renderer already holds the expensive-to-recreate pieces: deterministic headless rendering, procedural materials, the light map, contact shadows, window/portal shading and the 4× MSAA composite. Upgrading it on Apple Silicon keeps direct control of tile memory, argument buffers, compute, function constants, shader precompilation, MetalFX and hardware ray tracing where useful, with no wgpu layer in between. The price is that we own the graphics engineering. The plan therefore starts with a short, hard-gated spike.

Planning ranges, not quotes: **custom upgrade about 28–42 engineer-weeks (roughly 7–10 months for one senior graphics engineer, less with parallel help on assets and audio)**; **full Bevy switch about 60–120+ engineer-weeks (roughly 14–28+ months for one engineer, or 9–18 months with a small team) with a content, golden and replay reset.** Assumptions are stated in each option.

## Baseline: what we have today

Audited on 2026-12-23 from the repository (uncommitted edits already present in the working tree were left untouched).

| Area | Today | Evidence |
|---|---|---|
| Platform | macOS on Apple Silicon; windowing through winit; rendering is direct Metal through `objc2-metal`, with no wgpu layer | `Cargo.toml`, `crates/engine/Cargo.toml`, [ARCHITECTURE.md](../engineering/ARCHITECTURE.md) |
| Renderer | A forward renderer: frustum culling, opaque/transparent ordering, ambient/hemisphere/point/spot/directional lights per draw, Lambert and Phong shading, fog, 4× MSAA scene target, colour grade and HUD compositing | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md), *Rendering*; `crates/engine/src/render.rs`, `shaders.metal`, `composite.metal` |
| Lighting extras | Place-based RGBA light map (light, openness, ceiling/floor data) with occlusion read from the same sample; window/glass/portal patches; contact shadows for small static floor objects; wear and wear-by-use in the shader; flicker and pooled lights | `crates/engine/src/material.rs`, `crates/game/src/visuals/lighting.rs` |
| Not in the renderer | PBR metallic-roughness shading, normal/roughness/metal/AO/emissive maps, shadow maps, SSAO, SSR, volumetric fog/light shafts, bloom/exposure, decals as a pass, reflection probes, a light-map baker beyond the 2D level map, GPU particles | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md); no such passes or material inputs appear in `material.rs` / `shaders.metal` |
| Textures | Procedural canvases painted through CoreGraphics/CoreText, JPEG photo decoding, wrapping/repeat/offset/filtering; custom in-memory textures | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md); `crates/engine/src/texture.rs`, `canvas.rs` |
| Scene and geometry | Shared-handle scene graph (group, mesh, instanced mesh, skinned mesh, points, line, sprite, light, camera, bone), morph targets, skinning, LOD bands, one Metal uber-shader specialised by function constants | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md); `crates/engine/src/scene.rs`, `geometry.rs`, `material.rs` |
| Assets | Embedded custom `.bin` prop and creature meshes built by Blender scripts; per-material parts merged; no glTF runtime, no automatic LOD generation, no multi-material PBR pipeline | `crates/game/src/assets`, `assets/src`; [ASSETS.md](../design/ASSETS.md) |
| Level generation | Pure function of `(run_seed, level)` with seeded streams and salted sub-streams; zoned layout, building floors, core props, ~440 themed placers in ten crates, settling, overlap resolution, instancing, cull list, test checkpoints and per-placer fingerprints | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md), *Building a level*; `crates/placers/tests/fingerprints.rs` |
| Audio | Custom CoreAudio node graph rendered through cpal: gain, oscillator, biquad, buffer source, stereo/3D panners, wave shaper, convolver, delay, compressor, constant source, sample-accurate automation, offline rendering; synthesized beds and effects; spatial voices, zone reverbs, place-based ambient events and signatures; WAV voice lines | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md), *Audio*; `crates/engine/src/audio.rs`, `crates/game/src/audio` |
| Audio not listed today | HRTF/binaural listener, portal-aware acoustic zones, a master limiter/loudness bus, a dedicated effects-bus/ducking mixer | [ARCHITECTURE.md](../engineering/ARCHITECTURE.md), *Audio* (the node list names a compressor and panners, not these) |
| Particles | No general particle engine; dust motes are one CPU-updated point cloud, weather effects (rain, ripples, splashes, smoke edges) are bespoke sprites/meshes | `crates/game/src/visuals/lighting.rs` lines 221–241, 268, 311 |
| Verification | 87 Rust files under `crates/**/tests`; headless PNG renders; golden frames; reference levels; replay state hashes; offline audio loudness/listening tests; `cargo xtask bench` over 12 level runs at 1280×800 (level build, load + first frame where pipeline compiles land, 240 frames along a path; update and GPU times; draw calls and triangles); visual playtest and blind A/B tools | [PERF.md](../engineering/PERF.md), [VISUAL_PLAYTEST.md](../engineering/VISUAL_PLAYTEST.md), [REPLAYS.md](../engineering/REPLAYS.md); `crates/backrooms/tests` |
| Size | `engine` 12,982 Rust lines (19 source files); `game` 100,215; `placers` 61,784 (473 source files); `backrooms` 3,332; `jahamun` 2,954 | Raw line counts of `*.rs` under `crates/…/src` on this checkout |

The engine crate is about 7% of the game's Rust source and is the only crate a rendering upgrade needs to rewrite. The other 93% assumes the existing scene, material, canvas and audio API.

## What the next phase asks for

| Requirement | What good looks like for this game | Gap today |
|---|---|---|
| Better lighting | Physically based metal/rough materials, many local lights without per-draw limits, hard and soft shadows with flicker, contact occlusion, screen-space AO, roughness-aware reflections on wet floors and glass, volumetric fog and light shafts in dusty halls, emissive fixtures, readable bounce in corners, exposure/tonemap/bloom, stable 60 fps class frame time on Apple Silicon | No PBR, shadow maps, SSAO, SSR, volumetrics, probes/3D GI, bloom or exposure. The 2D light map gives place-based ambient and occlusion but cannot shadow a moving flashlight or bounced light |
| Better textures | Base colour, normal, roughness, metalness, AO, height/parallax, emissive and opacity channels; mips and anisotropy; GPU-compressed formats; texture arrays/bindless access; decals; streaming and memory caps; close-up detail that survives the 35 cm views the visual playtests already test | Procedural canvas painting and JPEG photographs with filtering, but no PBR channel set, no compressed mipmapped pipeline, no normal/roughness maps, no decal pass |
| Procedural generation of sets | Multi-cell set pieces: curated assemblies with entry/exit sockets, footprint and constraints, theme weights, variants, embedded lights, decals, sound anchors and particle volumes; chosen deterministically on salted streams; composable with existing placers; checked for overlap, reachability and fingerprints | Strong per-prop procedural placement, settling and overlap resolution, but no set-piece/prefab construct, no sockets or constraint solver, and no multi-prop authored assemblies |
| More complex assets | Multi-material meshes; Blender/glTF-friendly authoring; LOD generation and per-LOD materials; animation clips with blending; sockets/attachments; collision proxies and metadata for lights, sound, particles; fast deterministic loading | Custom `.bin` meshes from Blender scripts, one uber-shader, LOD distance bands, skinning and morph targets; no multi-material PBR slots, no LOD generation, no runtime glTF path, no animation graph |
| More complex soundscapes | Everything today, plus buses and mastering (ducking, limiter, loudness), acoustic zones and portals, occlusion filtering, optional HRTF/binaural rendering, a larger IR library, layered and randomized synthesis, tighter coupling to particle and set-piece events; still offline-renderable and loudness-tested | Synthesis graph, zone reverbs, spatial voices, convolver and offline render already exist; missing the acoustic model, HRTF, master bus/limiter and richer layered voices |
| Better particle systems | GPU-simulated particles in large counts; sprites and meshes; soft depth fade; depth-correct transparency (sorting or OIT); force fields and collisions; sub-emitters and trails; lighting from clustered lights and the light map; fog participation; deterministic seeds for headless tests; authoring hooks in asset/set metadata | Only dust points and weather sprites/meshes; no particle simulation, rendering or authoring system |

## The Rust engine landscape, December 2026

Versions and dates were checked against crates.io, GitHub releases and official announcements on 2026-12-23.

| Project | Latest checked | What it is | Verdict for this game |
|---|---|---|---|
| **Bevy** | 0.20.1 (2026-10-28); 0.20.0 (2026-10-08), 0.19 (2026-06-19), 0.18 (2026-01-13) | Full ECS engine on wgpu (Metal on macOS), MIT OR Apache-2.0 | The only credible switch target; not a free win for macOS interior lighting |
| **Fyrox** | 1.0.1 on crates.io (1.0.0 released 2026-03-29); 2.0.0-rc.1 in development | Full scene-graph engine with editor, MIT; OpenGL backend in 1.x, wgpu backend merged for 2.0 | Not suitable now: OpenGL on macOS and no stable wgpu release; would still require a full game rewrite |
| **bevy_hanabi** | 0.20.0 (2026-11-01), matches Bevy 0.20 | GPU compute particle plugin for Bevy, MIT OR Apache-2.0 | Good for Bevy; not usable from our direct-Metal engine |
| **Kira** | 0.12.6 (2026-10-28), MIT OR Apache-2.0 | Backend-agnostic audio library: tweens, mixer tracks and effects, clocks, spatial audio | Useful reference or optional component; not a reason to switch engines |
| **bevy_kira_audio** | 0.27.1 (2026-10-13), MIT OR Apache-2.0 | Bevy plugin exposing Kira | The realistic audio upgrade path *if* Bevy were chosen |
| **wgpu** | 31.0.1 | Cross-platform GPU abstraction (Vulkan/Metal/DX12/WebGPU) behind Bevy | Only worth adopting if cross-platform becomes a requirement; no feature gain on this Mac-only game today |
| macroquad, ggez, Piston | — | 2D-first frameworks (macroquad/ggez) or modular low-level framework (Piston) | Not contenders for a PBR, shadowed, volumetric, GPU-particle 3D horror game |

### Bevy 0.20.1

What is relevant and verified:

- **Release highlights.** Bevy 0.20 added Solari running on macOS via Metal, DLSS-RR 4.5 support through `dlss_wgpu`, WESL as the shader language, mesh shaders integrated with the pipeline cache, a rewritten BCn/ASTC texture compressor with automatic mipmap generation, BSN syntax improvements and more Feathers UI widgets. Bevy 0.19 added BSN scenes, contact shadows and faster large-scene rendering. Bevy 0.18 added atmosphere occlusion/PBR shading, generalised scattering media (fog/atmosphere), Solari specular/reflections and fullscreen materials.
- **Standard renderer breadth.** In Bevy 0.20.1, `bevy_pbr` contains modules for atmosphere, light clustering, contact shadows, clustered decals, deferred lighting, fog, light probes, light maps, parallax mapping, SSAO, SSR, transmission, volumetric fog and experimental GPU-driven meshlets (`MeshletPlugin` is under an `experimental` module with an explicit bugs/missing-features warning). `bevy_core_pipeline` adds tonemapping, upscaling, skybox, order-independent transparency and mip generation. This is genuinely far ahead of our current feature list.
- **Lighting caveats.** Solari is experimental. The official 0.20 notes say it supports directional lights, emissive meshes, atmosphere and environment-map lights and that point, spot and rect light support is still to come; on macOS there is **no built-in denoiser**, with MetalFX Ray Reconstruction suggested only as possible future work. The light-map module's own documentation says Bevy currently provides no way to bake light maps and points to external tools such as Blender add-ons or `bevy-baked-gi`. Bevy's own light maps and probes are consumers, not a baking pipeline. For a game whose levels are generated from seeds, that leaves the indirect-lighting pipeline to us even after a switch.
- **Audio.** `bevy_audio` is a thin layer over rodio: `AudioPlayer`, `AudioSink`, `SpatialListener` and `SpatialAudioSink`, with volume and pitch. There are no mixer tracks, effect chains, HRTF, or a node-graph synth comparable to `engine::audio`. Kira through `bevy_kira_audio` adds a mixer, effects, tweens, clocks and spatial audio, but not our oscillator/biquad/convolver graph or the game's offline-ear tests for free.
- **Particles.** Bevy has no first-party general particle system in this release. `bevy_hanabi` 0.20.0 is a capable GPU compute particle plugin (2D/3D cameras, Bevy 0.20-compatible), but its README says it is under heavy development and still lacks features and performance/usability polish; it is recommended there for moderate-size effects. Using it means accepting a third-party, fast-moving dependency for a core visual system.
- **Editor and stability.** As of 0.20 there is no stable Bevy editor release yet; 0.19's BSN work is explicitly groundwork for the "upcoming Bevy Editor", and 0.20 continues that line. Releases arrive several times a year with breaking migration guides: 0.18 (January), 0.19 (June), 0.20 (October 2026), 0.20.1 (28 October). Pinning a version works, but every upgrade is a real migration.
- **Determinism and headless testing.** Bevy can run headless and render to an image target, and a fixed-step, single-threaded, ordered schedule can be deterministic in principle. But Bevy's default scheduler is parallel, its transform and simulation math are `f32`, rendering uses temporal and GPU-driven techniques (TAA-style accumulation, Solari, GPU culling), and golden-frame stability across driver/engine versions is not a Bevy guarantee. Our replays rely on `f64` simulation with CORE-MATH, fixed draw order and exact state hashes; goldens rely on a headless Metal path that exists today. Porting the simulation to Bevy ECS or keeping the simulation outside and rendering through a bridge are both new engineering.

**Summary.** Bevy wins clearly on standard-renderer features, asset processing, texture compression, glTF/BSN tooling, mesh shaders and ecosystem. It does not hand us the hardest macOS lighting capability (shadowed, point/spot-heavy, physically based interiors with global illumination and a denoiser), and it weakens audio and the deterministic test pipeline unless those are rebuilt.

### Fyrox 1.0.1

- Stable 1.0.0 was released on 2026-03-29 after seven years; 1.0.1 is the current crates.io release. It has a real editor, prefabs, animation and ABSM editors, navmesh, HRTF audio, deterministic particle systems (per the 2.0 changelog history), and a featureful renderer: PBR, point/spot shadow maps, cascaded shadow maps, SSAO, light scatter, FXAA, parallax mapping, occlusion culling and HDR (visible in the 1.0.1 `QualitySettings` fields).
- **The blocker is the backend.** Fyrox 1.x renders through OpenGL (`fyrox-graphics-gl` 1.0.1, "OpenGL-based graphics server for Fyrox Game Engine"). On macOS, OpenGL is deprecated and capped at 4.1, which predates compute shaders and the modern GPU path needed for clustered lighting and compute particles. The wgpu graphics server was merged to `master` in August 2026 (PR #927) and "Wgpu support" appears in the unreleased `2.0.0-rc.1` changelog, so there is no stable wgpu Fyrox to adopt as of 23 December 2026.
- Even after 2.0 ships, the game would need a full scene-graph rewrite against a smaller rendering ecosystem than Bevy's, with no path-tracer-scale feature and a much smaller set of maintained plugins. Fyrox's editor and prefab workflow are attractive for editor-authored games; this game is code- and seed-generated, so that value is low.

**Summary.** Fyrox is not a candidate for the rendering future of this game on macOS now. Re-check only if Fyrox 2.0 ships a stable wgpu backend with macOS parity and a real reason to move to editor-authored scenes appears.

### The library layer

- **Kira 0.12.6** is a healthy, permissively licensed audio library with tweens, a track/effect mixer, clocked events and spatial audio. It is a good reference for API design and a reasonable optional helper, but replacing the existing `engine::audio` node graph with it would not improve synthesis capability; the node graph and offline renderer are already the more specialized tool.
- **wgpu 31.0.1** is what Bevy (and Fyrox 2.0) use. Moving our renderer from Metal to wgpu would add a layer, require translating all Metal shaders to WGSL/WESL, and gain no feature on this Mac-only game. It becomes interesting only if Windows/Linux support enters scope.
- **bevy_hanabi** and other Bevy plugins are excellent reasons to choose Bevy, not components we can drop into the custom engine.

## Option A — Switch to Bevy

Two forms exist. A **full switch** rewrites game presentation and tests on Bevy ECS, Bevy render, Bevy UI/text or a custom UI backend, and Kira/our audio. A **hybrid** keeps `game` and `engine::scene` and adds a Bevy-based renderer behind the existing API. The hybrid sounds cheaper than it is: Bevy's renderer is ECS-coupled, so every material patch, light-map shader, wear shader, window portal, canvas HUD layer and custom compositor would need a Bevy extraction path and WESL/material implementation; it fights two abstractions at once. It is not recommended as a programme.

**Pros**

- **Rendering breadth on day one.** PBR `StandardMaterial`, clustered lights, point/spot/directional shadows, contact shadows, SSAO, SSR, volumetric fog, decals, light probes, light maps, atmosphere, transmission, bloom/tonemap, OIT and experimental meshlets/mesh shaders are already built or in-tree. Our renderer would start years behind and would need each of these built.
- **Textures and assets.** Bevy 0.20's asset processor compresses images to BCn/ASTC (BC4/BC5/BC6H/BC7 as appropriate) with automatic mip chains and optional Basis/UASTC; glTF loading, scenes (BSN), reflection, hot reload and material assets exist. Complex assets and multi-material meshes fit naturally.
- **Particles.** `bevy_hanabi` 0.20.0 provides GPU compute particles compatible with Bevy 0.20, with a maintained plugin ecosystem.
- **Ecosystem and people.** Larger contributor base, more documentation, more third-party plugins, and easier hiring for developers who already know Bevy. Upstream work on GI, texture compression, mesh shaders and the editor benefits us directly if we are on Bevy.
- **Cross-platform option.** wgpu gives Metal today and a route to Windows/Linux/WebGPU later, which direct Metal does not.

**Contras**

- **Migration is a rewrite of the presentation and test layers.** 100,215 `game` lines and 61,784 `placers` lines call `engine` types (scene nodes, materials and patches, canvas textures, HUD layers, audio graph, geometry). All ~440 placers would have to emit Bevy scenes/materials/assets instead of our scene graph, or be wrapped by a compatibility layer that essentially reimplements our engine on top of Bevy. The HUD is an HTML/CSS-like element model painted into cached CoreGraphics canvases and composited with custom blend modes; Bevy UI (Feathers or otherwise) is not a drop-in replacement. Cutscenes, the journal, death/pause screens, the notebook paper UI and the compositor all depend on it.
- **The test and determinism budget is at risk.** 87 test-source files, golden frames, reference levels, placer fingerprints, recorded replays and offline audio tests are all calibrated to the current engine. Replays depend on `f64` simulation math, deterministic streams and exact state hashes; Bevy uses `f32` transforms and a parallel ECS schedule. Keeping `Game` unchanged inside Bevy is possible, but then Bevy is only a renderer (the hybrid problem). Moving simulation into Bevy means recreating the determinism guarantees, fixed ordering and golden tolerances. Every golden, look anchor, fingerprint and possibly every reference level/fixture would need review and re-recording.
- **Lighting is not finished by switching.** Solari on macOS in 0.20 has no point/spot/rect lights and no built-in macOS denoiser. Standard Bevy gives direct lighting, shadows and screen-space effects, plus light-map/light-probe consumers, but no light-map baker; procedural levels would still need a bake/probe pipeline (or rely on Solari once it matures). Our bespoke look features — place-based RGBA light map, occlusion packed in the sample, window view and glass, portal geometry beyond windows, wear by use, contact shadows, the autumn/winter tint and filter — would be reimplemented as WESL shaders/materials and re-validated against goldens.
- **Audio would regress unless we keep our engine.** `bevy_audio` is basic rodio playback/spatial; Kira adds mixer/effects but not our synth graph, convolver/loudness offline pipeline, nor the game's audio directors. Keeping `engine::audio` inside a Bevy app is possible, but then the "full engine" is only a renderer plus ECS.
- **Release churn and build weight.** Three minor releases in 2026 with breaking migration guides; no stable editor yet; the full Bevy dependency graph and compile times are larger than a 13k-line engine. Pinning one version avoids churn but freezes the benefit of upstream work; following releases costs migration time each cycle.
- **Time to first visible win is poor.** A full switch shows nothing playable until scene/materials/UI/audio are bridged; the first months are plumbing, not lighting.

**Indicative cost.** A small team doing a faithful full switch (renderer + 440 placers + UI/cutscenes + audio + tests/fixtures) should budget at least 60–120 engineer-weeks, probably more once golden/replay recalibration is counted: roughly 14–28+ months for one engineer, or 9–18 months with a small team, before parity. A heavy AI-agent workflow can compress porting mechanics, but the golden/replay re-validation and shader/look parity still need human review time.

**When Option A wins.** Cross-platform becomes a product requirement; the project gains a graphics/engine team; editor-authored (not procedurally generated) content becomes central; and Bevy ships Solari with point/spot/rect lights, a macOS denoiser, a usable light-baking path and a stable editor — or the game's UI/audio layers are rewritten anyway for other reasons.

## Option B — Upgrade the custom engine in place

**Pros**

- **Keeps the crown jewels.** Deterministic `(run_seed, level)` builds, `f64`/CORE-MATH simulation, replacing replays and state hashes, 87 test-source files, fingerprints, reference levels, headless PNG tooling, cutscene engine, HUD compositor and audio graph stay intact. Rendering is a consumer of the frame; it does not have to redefine the game.
- **Targets the six asks directly.** Each capability becomes an engine module with its own tests and performance budget, and can ship behind a flag without waiting for a big-bang parity milestone. Texture compression, PBR, shadows, particles and audio improvements can land one at a time.
- **Best control on Apple Silicon.** Direct Metal lets us use tile memory and memoryless attachments, argument buffers/bindless textures, compute for light culling and particles, indirect draws, function constants, binary archives/precompiled pipelines, MetalFX upscaling and hardware ray tracing on GPUs that expose it. There is no wgpu abstraction or translation layer, and no cross-platform feature floor to respect.
- **Audio stays ahead.** The existing node graph, sample-accurate automation, offline render and listening/loudness tests are a better base for complex soundscapes than Bevy's built-in audio. Adding buses, HRTF, acoustic portals and mastering is incremental; Kira or other crates can inform or supplement rather than replace it.
- **Procedural generation is our strength, not a porting liability.** The placer system, seeded streams, fingerprints and build checkpoints are already a rare asset. Extending them with set pieces/prefabs, sockets and constraints is cheaper than recreating the generation stack in another engine's scene model.
- **Small dependency surface.** The engine has no ECS/wgpu/plugin framework churn. There is no 0.x breaking release every few months, no waiting for an upstream path tracer to support spot lights, and no upstream editor to keep in sync.

**Contras**

- **We own the graphics engineering.** Clustered lighting, shadow maps/atlases and filtering, PBR, SSAO, SSR, volumetric fog, light probes/baking, GPU particles, OIT/sorting, texture compression and pipeline tooling are substantial work. A 2–3 week spike will not build them; it only proves the foundation and the budget. If nobody on the project can own a modern Metal renderer (hiring or contracting included), this option carries real execution risk.
- **Renderer rewrite risk.** Replacing the look pipeline can regress the art direction that was tuned by hand: light-map falloff, corner occlusion, window portals, wear shaders and the colour grade. Everything must be evaluated with blind A/B review and visual playtests, and goldens/look anchors will need deliberate re-recording. The existing legacy renderer needs to remain selectable during the transition to bound that risk.
- **Lighting ceiling is bounded by physics and time.** Light maps/probes plus screen-space AO/reflections plus volumetrics deliver a large current-generation jump, but not free path-traced bounce everywhere. Full hardware-ray-traced GI with denoising is research-grade work and is only recommended as an optional quality tier on capable Apple GPUs, with a probe/light-map fallback. The plan must commit to a target (for example, "strong current-generation interior lighting on all levels, with path-traced highlights on supported hardware"), not an open-ended "UE5 quality" goal.
- **Asset tooling stays bespoke.** No editor, no free glTF scene runtime, no built-in animation graph, no automatic hot reload. The Blender/Python pipeline, asset formatting, LOD generation, metadata and authoring docs must be built or extended in `xtask`/`assets/src`.
- **macOS-only lock-in.** Direct Metal means no Windows or Linux build without a later wgpu/Metal abstraction. The game is already macOS/Apple Silicon only, so this is acceptable today, but it becomes a strategic liability if cross-platform distribution is planned. Keeping rendering behind a narrow "frame data in, frame out" boundary preserves a future port option without paying for it now.

**Indicative cost.** With one senior graphics engineer on rendering/particles and existing tooling or a second engineer/agent support on audio, set pieces and asset pipeline, the eight steps below total about 28–42 engineer-weeks. Some tracks (audio, set pieces/assets, pipeline scripting) can run in parallel after the foundation step. Step 1 is deliberately a gate: if the spike misses its budget or no graphics owner exists, stop and reconsider Option A rather than drifting.

### What the upgraded engine looks like

| Axis | Design direction | Borrowed from the ecosystem |
|---|---|---|
| Renderer | Split `engine::render` into passes: visibility and clusters, shadow atlas, PBR forward+ (or tile-deferred where it helps on TBDR), SSAO, SSR, volumetrics, particles, composite. Transient and memoryless attachments, GPU timing per pass, pipeline precompile/binary archive, keep the 4× MSAA/custom grade path | Metal feature set; Bevy's pass/module decomposition as a checklist, not code |
| Materials and textures | `MaterialV2`: metallic-roughness PBR with base colour, normal, packed ORM, height/parallax, emissive, opacity; detail mapping and wear retained; bindless/argument-buffer textures; decals. Offline build step: PBR source maps → BCn/ASTC + full mips + anisotropy → engine container; procedural canvas/JPEG sources continue as inputs | Evaluate `ctt` (the compressor Bevy 0.20 adopted) or equivalents offline; `gltf` crate for build-time import; `meshopt` for LOD/simplification |
| Lighting | Clustered Forward+ light grid (compute, zero per-draw light limit), spot/point shadow atlas with PCF/PCSS, directional/window shadows where needed, SSAO plus current contact shadows, half-res SSR and reflection probes, froxel/ray-marched volumetric fog and light shafts, bloom/auto exposure/filmic tonemap. Indirect light: upgrade the 2D light map to surface light maps plus irradiance probes/volumes baked deterministically with the level (or offline for fixed fixtures); keep emissives and the window/portal patches. Optional Metal ray-traced GI branch on supported Apple GPUs behind a quality tier, using the probe/light-map result as fallback | Bevy's module list (light probes/light maps/SSR/SSAO/volumetric fog) as a requirements checklist; read its open-source implementations/algorithms under MIT/Apache with attribution |
| Particles | `engine::particles`: compute simulation into GPU buffers, indirect instanced billboard and mesh draws, sprite sheets, forces, collision against depth and level solids, sub-emitters/trails, soft depth fade, sort or OIT for blending, lighting from clustered lights/light map/fog, deterministic seed + fixed step for tests. First effects: dust, rain, splashes, drips, sparks, steam, embers, paper dust, smoke wisps | Metal compute; algorithms documented by Hanabi and other open engines (MIT/Apache); no runtime dependency on Bevy/Hanabi |
| Audio | Keep `engine::audio` graph and offline renderer. Add buses (world, voice, body, UI) with director-driven ducking, limiter and loudness target; zone/portal acoustic model (reverb sends, occlusion low-pass, connected-space rules); HRTF/binaural option; IR library; layered/randomized synthesis macros; event hooks from set pieces, particles and doors; extend `tests/listen` and loudness tests | Kira 0.12 as API/reference for clocks, tweens and mixer ergonomics; keep the synth graph ours |
| Procedural sets and assets | New `SetPiece`/`Prefab` layer on top of existing placers: sockets (door, corridor, wall, floor), footprint and clearance, constraints, theme weights, variant selection, embedded lights/decals/sound anchors/particle volumes, prop and placer references. A deterministic "set director" runs after layout/room planning and before or alongside placers on salted streams. Complex asset metadata: material slots, LOD tiers, collision proxies, sockets, animation clips, light/audio/particle hooks. Blender templates export glTF; build-time import bakes engine `.bin` + metadata deterministically | `gltf` + `meshopt` at build time; BSN/glTF prefab ideas as design input; no runtime dependency on Bevy |
| Testing and tools | Every step adds benchmark numbers, visual evidence (headless PNG/contact sheet, A/B, visual playtest), golden/look-anchor updates through sanctioned commands only, and structure tests for new documentation and assets. Keep level build pure; new draws go on salted streams and are fingerprinted; renderer-only randomness stays on the native stream; fixed-order GPU particles for deterministic tests | Existing `xtask`, bench, shots, ab, visual playtest, drift and regen skills |

## Head-to-head

Ratings are 1–5, judged from the evidence above (5 = strongest fit for this game). They are a communication device, not a measurement.

| Criterion | Bevy switch | Custom upgrade | Why |
|---|---|---|---|
| Lighting ceiling on macOS today | 4 | 3 | Bevy has more passes now; Solari's missing point/spot/rect lights and macOS denoiser, and missing baker, mean neither path gives turnkey GI in procedural interiors |
| Lighting ceiling after the plan | 4.5 | 4.5 | Both need a bake/probe pipeline and custom look shaders; custom adds an optional hardware-RT tier |
| Textures, compression and asset pipeline | 5 | 3 | Bevy 0.20 ships BCn/ASTC compression with mips and asset processing; custom must build the offline pipeline and containers |
| Complex assets and animation | 4 | 3 | Bevy has glTF, scenes, animation infrastructure; custom has a good Blender pipeline but must extend format, LODs, material slots and blending |
| Particles | 4.5 | 2 today, 4 after Step 5 | Hanabi is ready-made but self-described as heavily developed; a Metal compute particle engine is a bounded, well-understood build |
| Soundscape capability and continuity | 2 | 5 | Bevy audio is basic; Kira adds mixing but not our synth graph/offline tests. Our audio is already a strength |
| Procedural generation continuity | 2 | 5 | 440 placers + fingerprints + seeded build must be ported for Bevy, extended in place for custom |
| Determinism, replays, headless goldens | 2 | 5 | f64 sim, exact hashes, 87 test-source files and goldens already work; Bevy would require re-engineering schedules/math and recalibrating fixtures |
| Migration and regression risk | 1 | 4 | Engine is 13k lines vs ~162k lines built on it; custom can keep legacy renderer selectable and ship stepwise |
| Time to first visible win | 2 | 5 | A custom spike can show PBR + shadowed lights in weeks; Bevy shows nothing playable until scene/UI/audio bridging works |
| macOS performance control and ceiling | 4 | 5 | Direct Metal + TBDR control vs wgpu; Bevy's Solari on macOS is not yet denoised |
| Ecosystem, hiring and upstream leverage | 5 | 2 | Bevy has the community, plugins and upstream R&D; custom relies on the project's own small team |
| Cross-platform option | 5 | 1 (3 if wgpu later) | wgpu gives Windows/Linux; direct Metal does not |

**Reading the table.** Bevy wins on asset/texture tooling, complex-asset infrastructure, particles-as-a-plugin and ecosystem. The custom upgrade wins on continuity, determinism, audio, procedural generation, schedule risk and direct Apple Silicon control. Lighting — the first ask — is closer than the headline counts suggest: Bevy's most advanced macOS path is still missing the light types an interior horror game uses most and lacks a macOS denoiser and a light-map baker, so a switch would still leave custom lighting engineering, on top of a multi-quarter port (roughly 60–120+ engineer-weeks). Particles are the one place Bevy offers a real shortcut, but a custom compute particle system is a few weeks and integrates directly with our light map, grid and tests.

**Weighted for this game (Mac-only, procedural, deterministic, audio-heavy, content-rich), the custom upgrade is the better return and the lower-risk path — conditional on Step 1's spike passing and a graphics owner being available.**

## Recommended plan: custom engine upgrade

**Progress on branch `engine-upgrade` (2026-12-23).** A first vertical slice of
this plan is implemented behind the existing game, not yet wired into it:

- **Step 2/3/4/5 foundations (R1, `5f2abc02`):** `engine::gfx` — a
  platform-neutral scene/frame layer and `Backend` trait with the macOS
  implementation confined to `crates/engine/src/gfx/metal/**` (the boundary
  is enforced by `crates/engine/tests/gfx_backend_boundary.rs`). The Metal
  backend is a new deferred pipeline: PBR G-buffer (albedo/roughness, world
  normal/metalness, emissive/occlusion), tile light culling, SSAO + bilateral
  blur, GGX/Lambert deferred lighting with hemisphere ambient, up to 4 spot
  shadow maps with 3×3 PCF, screen-space reflections, stateless compute
  particles (dust, embers, steam, sparks), half-resolution volumetric fog
  with shadow shafts, bloom, and ACES composite. An offscreen Metal test
  checks the pipeline and pixel-level determinism.
- **Demo app and visual evidence (R2):** `lab/engine-demo` (a separate lab
  workspace crate depending only on `engine` + `game`) builds four sets from
  the game's prop part meshes and photographed surfaces (flattened to
  PBR-friendly base colour plus derived normal and ORM maps) — a lobby, a
  wet facility, a material showroom and a seeded gallery — and renders
  thirteen stills plus a contact sheet to untracked
  `target/scratch/engine-demo/`. Same seed → byte-identical PNGs.
- **Not done yet:** the game still runs `engine::render`; there is no
  compressed/ASTC texture pipeline or `MaterialV2` in the game, no baked
  indirect lighting/reflection probes, no audio v2, no set-piece generation
  model, no wgpu backend, and no budgets measured for the new path. Steps
  6–8 remain as planned below, and the legacy renderer cannot retire until
  the new path reaches parity on the game's levels.

The order is deliberate: prove the foundation, build the asset/material substrate, then lighting, then the features that depend on lighting, then content tooling, then harden. Steps 5–7 can partly overlap after Step 2. Effort ranges are indicative for one senior graphics engineer with existing tooling/agent support; each step ends in evidence and a repository gate, and no step may change level-generation streams silently.

### Step 1 — Baseline, budgets and a hard-gated rendering spike (2–3 weeks)

- Record the current baseline on a quiet machine with `cargo xtask bench` (12 runs); capture the current golden frames/look anchors with `cargo xtask shots`; write down the budgets this programme must meet: GPU ms per frame at 1280×800 and at the shipping window size, load + first-frame pipeline-compile time, CPU update time, memory, level build time, and the target Apple Silicon tier(s).
- Build a throwaway, feature-flagged Metal spike on one representative room and one Building corridor: PBR material with base-colour/normal/roughness maps, one shadowed spot light, clustered point/spot lights, SSAO, HDR/bloom/tonemap and the existing grade. Capture GPU timings with Metal tools.
- **Exit evidence:** a measured comparison against today's frame and a written go/no-go decision. Go if the spike fits the agreed GPU/frame and load-time envelopes with at least one convincing A/B frame pair, and a named owner for graphics work exists. No-go sends the decision back to Option A with real numbers.
- **Risks checked:** pipeline-compile cost (Invariant 6), Apple TBDR behaviour, whether the engine's function-constant uber-shader can be split without multiplying compile time.

### Step 2 — Render foundation, PBR materials and texture/asset pipeline (4–6 weeks)

- Refactor `engine::render` into an explicit pass graph with transient/memoryless resources, per-pass GPU timing and pipeline caching/precompilation. Keep the legacy renderer selectable behind an internal switch until the new path passes goldens and benchmarks.
- Introduce `MaterialV2` (base colour, normal, packed ORM, height/parallax, emissive, opacity, detail/wear inputs) and texture arrays/argument-buffer access. Implement the offline texture pipeline: source maps from Blender/CC0/procedural canvases → BCn/ASTC compression (format chosen from the Apple Metal feature tables) + complete mip chains + anisotropy → a versioned engine container. Update `cargo xtask assets textures` and the content ledger.
- Extend build-time asset import: evaluate `gltf` for Blender-exported multi-material meshes, `meshopt` for LOD generation, sockets/collision/animation metadata, and keep the baked engine `.bin` as the runtime format for deterministic fast loads.
- **Exit evidence:** one fixture level renders PBR props and architecture from compressed, mipmapped textures with the new material path; legacy remains green; a new look anchor/golden is accepted through the sanctioned command and inspected; `cargo xtask bench` shows no legacy regression; pipeline compile time is within budget.

### Step 3 — Lighting I: clustered direct light and shadows (4–6 weeks)

- Add a compute-built light grid for clustered Forward+ punctual lights so rooms can have many lights without per-draw limits. Add a shadow atlas for spot and point lights with stable cascades/PCF (PCSS where affordable); keep the existing place-based light map for ambient/indirect, and keep contact shadows.
- Add SSAO (e.g. GTAO-style) and a decal pass; ensure emissive fixtures contribute correctly; keep flicker, pooled lights and the existing light-map patches working. Migrate lights from pooled/hand-tuned approximations to the new model level by level, behind the quality governor.
- **Exit evidence:** a representative set (rooms level, Building floor, facility level) shows shadowed local lamps and flashlight with stable flicker; `cargo xtask bench` is inside the agreed tier budget; blind A/B (`cargo xtask ab prepare` / `score`) and visual playtest findings are recorded; look anchors re-recorded with a reason.

### Step 4 — Lighting II: indirect light, atmosphere and post (4–6 weeks)

- Replace the single 2D light map's role with a 3D-aware indirect pipeline: world-space surface light maps for architecture plus irradiance probes/volumes, baked deterministically during the level build from the same seeded layout (or offline for fixed fixtures), including emissive and occlusion. Keep the bake off the level's gameplay draw streams and test it against reference levels.
- Add half-resolution roughness-aware SSR and reflection probes (wet floors, glass, metal), froxel/ray-marched volumetric fog with shadowed light shafts (dusty halls, night windows), bloom, auto-exposure and a filmic tonemap tuned to the existing palette. Explore an optional hardware-ray-traced GI tier on Apple GPUs that support it, always falling back to probes/light maps.
- **Exit evidence:** measurable bounce read in corners and under fixtures, visible light shafts and wet-floor reflections in headless frames; GPU and memory numbers recorded in `PERF.md`; visual playtest on every touched level type; A/B pairs reviewed.

### Step 5 — GPU particle system (3–4 weeks)

- Build `engine::particles` on Metal compute: emitters, GPU particle buffers, forces, collisions against depth and level solids, sprite-sheet and mesh rendering, indirect draws, soft depth fade, sort or OIT, lighting from clustered lights/light map/fog, sub-emitters and deterministic seeded fixed-step mode for tests.
- Move dust, rain, ripples, splashes and sparks onto it, then add the first new effects tied to places and set pieces (drips, steam, embers, paper dust, smoke wisps, window light-shaft motes). Particle parameters live in asset/set metadata.
- **Exit evidence:** a benchmark row for particle counts vs GPU time; deterministic smoke test (same seed and step → same result); headless frames/contact sheet inspected; no CPU update regression; `cargo xtask bench` and golden tests pass.

### Step 6 — Soundscape v2 (3–5 weeks)

- Keep the existing synth graph and offline renderer. Add explicit buses (world, voice, body, UI) with director-driven ducking (reusing the existing hush/tension signals), a master limiter and a loudness target; add an acoustic model over zones and portals (reverb sends, occlusion/low-pass, connection rules); add an HRTF/binaural listener option and an impulse-response library; extend synthesis with layered/randomized macros; wire events from set pieces, doors, particles and window/weather systems.
- **Exit evidence:** `tests/listen` WAV/PNG plus EBU R128 loudness measurements and no clipping; `pacing`/`personas`/`asides` behavior unchanged; offline renders deterministic; spatialization demonstrated with a listener test; any new IR/asset licence recorded before use.

### Step 7 — Set-piece generation and complex asset pipeline (5–8 weeks)

- Add a `SetPiece`/`Prefab` model and a deterministic set director inside `world::build`: sockets (doors, corridor ends, walls), footprint/clearance checks, constraints, theme weights, variants, embedded lights/decals/sound anchors/particle volumes and placer hooks. Draw only from salted streams, record build checkpoints and extend placer/set fingerprints so moving code does not change results.
- Ship the first families of multi-cell sets (for example room clusters, facility plant/vault sets, Building walk pieces) while keeping existing placers as the dressing layer. Extend complex asset metadata and Blender authoring templates (multi-material, LODs, sockets, collision, animation hooks) with validation in `xtask` and entries in the content ledger.
- **Exit evidence:** set pieces generated across several level types with overlap/reachability tests; fingerprints and reference-level diffs reviewed and re-recorded only through the sanctioned regen path; a fresh visual playtest plus a "why could this be here?" placement review of new assets; documentation and skills updated.

### Step 8 — Harden, recalibrate and retire the legacy renderer (3–4 weeks)

- Finish the quality governor (GPU families, resolution scaling, memory caps, SSR/volumetric/RT fallbacks), pipeline-compile and frame-time budgets, and performance history. Run the full visual playtest on every touched level, blind A/B reviews, and `cargo xtask check`; regenerate goldens/look anchors and any fixtures only with the sanctioned `--accept` / `--accept-look` / rerecord path and a written reason; update `PERF.md`, `ARCHITECTURE.md`, `STYLE.md`, `QUALITY.md`, `content.json`, `MILESTONES.md` and relevant skills. Remove the legacy renderer once every gate is green.
- **Exit evidence:** full `cargo xtask check` passes; `cargo xtask bench` budgets and history pass; visual playtests recorded in `docs/research/playtests/visual/`; the ledger and quality scorecard updated; no stray files under `target/` (`cargo xtask clean`).

**Timeline.** Steps 1–4 are the rendering spine (about 14–21 weeks). Steps 5–7 can run partly in parallel after Step 2 (particles, audio and set pieces touch mostly separate engine/game modules), bringing the programme to roughly 7–10 months for one graphics engineer plus support, or about 6–8 months with a second engineer/agent-heavy pipeline. Step 8 is not optional; it is where the new look becomes the only look.

### Cross-cutting risks and mitigations

| Risk | Mitigation |
|---|---|
| No one can own modern Metal renderer work | Treat Step 1 as a hiring/contracting gate; borrow open-source algorithms under MIT/Apache with attribution; keep changes small and reviewed; use the project's code-review/art-critic/visual-inspector workflow |
| Shader and pipeline compile time blows up load + first frame | Keep function constants, precompile pipelines/binary archives, measure load + first frame in every bench, split hot variants only when measured |
| The new look regresses the art direction | Keep the legacy path selectable until parity; use blind A/B (`xtask ab`), look anchors and visual playtests; re-record goldens only deliberately |
| Lighting goals expand to "path tracing everywhere" | Define the target as strong current-generation lighting on every level with an optional hardware-RT tier; gate optional work behind Step 4 evidence and budgets |
| Golden, fingerprint or replay churn | Level builds remain pure; renderer-only randomness uses the native stream; never hand-edit fixtures; use regen skills and review every diff |
| Bus factor and documentation drift | Every step updates ARCHITECTURE/PERF/QUALITY/content ledger and adds or adjusts a skill/rule; docs structure tests enforce links and placement |
| macOS-only becomes a problem later | Keep the renderer behind a narrow frame-data boundary; if cross-platform enters scope, run a wgpu port spike rather than assuming Metal can be wrapped for free |

## What would change this decision

- **Cross-platform becomes a requirement (Windows/Linux).** Direct Metal is then the wrong foundation; re-open wgpu (and therefore Bevy or a wgpu renderer) before investing further.
- **Step 1 fails its budget gate, or no graphics owner can be secured.** Switch to Option A with measured evidence rather than committing to a plan the team cannot execute.
- **Bevy ships Solari with point/spot/rect lights and a macOS denoiser, plus a usable light-map/probe baking pipeline and a stable editor; and the project can fund a 60–120+ engineer-week port.** At that point Bevy's ecosystem advantage may outweigh the continuity cost — especially if the HUD/audio layers are being rewritten anyway.
- **Bevy reaches a stable 1.0/LTS cadence and first-party audio/particles mature.** The biggest Bevy risks (API churn, third-party particles, basic audio) shrink.
- **Fyrox 2.0 ships a stable wgpu backend with macOS parity and the game pivots toward editor-authored scenes.** Unlikely given the procedural direction, but the trigger is explicit.
- **The game's priorities change** from "keep shipping procedural content and a deterministic horror game" to "editor-authored 3D showcase" or "cross-platform engine tech demo". Engine choice should follow that change, not lead it.

## Sources

Primary sources checked on 2026-12-23:

- Bevy 0.20 release notes (2026-10-08): https://bevy.org/news/bevy-0-20/
- Bevy 0.19 release notes (2026-06-19): https://bevy.org/news/bevy-0-19/
- Bevy 0.18 release notes (2026-01-13): https://bevy.org/news/bevy-0-18/
- Bevy releases (v0.20.1, 2026-10-28): https://github.com/bevyengine/bevy/releases
- JMS55, "Realtime Raytracing in Bevy 0.20 (Solari)" (2026-09-18): https://jms55.github.io/posts/2026-09-18-solari-bevy-0-20
- `bevy_pbr` module list, Bevy v0.20.1: https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_pbr/src/lib.rs
- Bevy lightmap module documentation (no built-in baker), v0.20.1: https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_pbr/src/lightmap/mod.rs
- Bevy light probe module, v0.20.1: https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_pbr/src/light_probe/mod.rs
- `bevy_audio` (rodio-based playback and spatial listener), v0.20.1: https://github.com/bevyengine/bevy/blob/v0.20.1/crates/bevy_audio/src/lib.rs
- `bevy_hanabi` repository and README (Bevy 0.20 compatibility, under heavy development): https://github.com/djeedai/bevy_hanabi
- `bevy_hanabi` 0.20.0 on crates.io (2026-11-01): https://crates.io/crates/bevy_hanabi
- `bevy_kira_audio` 0.27.1 documentation: https://docs.rs/bevy_kira_audio/latest/bevy_kira_audio/
- Kira 0.12.6 documentation and crate metadata: https://docs.rs/kira/latest/kira/ , https://crates.io/crates/kira
- Fyrox 1.0.0 release announcement (2026-03-29): https://fyrox.rs/blog/post/fyrox-game-engine-1-0-0/
- Fyrox crate (1.0.1 current): https://crates.io/crates/fyrox
- Fyrox changelog, 2.0.0-rc.1 WIP ("Wgpu support"; particle determinism/lighting history): https://github.com/FyroxEngine/Fyrox/blob/master/CHANGELOG.md
- Fyrox PR #927 "Add wgpu graphics server" (merged August 2026): https://github.com/FyroxEngine/Fyrox/pull/927
- `fyrox-graphics-gl` 1.0.1 (OpenGL graphics server): https://crates.io/crates/fyrox-graphics-gl
- Fyrox 1.0.1 `QualitySettings` (shadow maps, SSAO, light scatter, FXAA, parallax, occlusion culling, HDR): https://docs.rs/fyrox/1.0.1/fyrox/renderer/struct.QualitySettings.html
- Fyrox Book, engine features, prefabs, lighting, particles, HRTF, animation, navmesh: https://fyrox-book.github.io/introduction/introduction.html
- wgpu 31.0.1 documentation: https://docs.rs/wgpu/latest/wgpu/

Repository sources:

- `docs/engineering/ARCHITECTURE.md` (crates, one frame, building a level, rendering, UI, audio)
- `docs/engineering/PERF.md` (bench method and budgets)
- `docs/engineering/REPLAYS.md`, `docs/engineering/VISUAL_PLAYTEST.md`
- `crates/engine/Cargo.toml`, `crates/engine/src/render.rs`, `shaders.metal`, `composite.metal`, `material.rs`, `scene.rs`, `audio.rs`, `canvas.rs`, `texture.rs`
- `crates/game/src/visuals/lighting.rs`, `crates/game/src/audio`
- `crates/backrooms/tests/structure.rs`

Unverified or deliberately not claimed:

- No public benchmark establishes that a full Bevy port of this specific codebase would take exactly 60–120 engineer-weeks; that is a planning estimate from the measured LOC, test surface and feature list.
- Bevy's headless/pixel-exact determinism and Solari's future macOS denoising/light-type support were not tested on this machine; only published capabilities and limits were read.
- Fyrox 2.0's release date and macOS rendering parity are unknown; only the unreleased 2.0.0-rc.1 changelog and the merged wgpu PR were verified.
- `ctt`, `gltf` and `meshopt` integration effort in our custom pipeline was not prototyped; they are candidates to evaluate in Step 2.
