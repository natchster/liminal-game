# Open milestones

The queues are one file a stream, under [`queue/`](queue/): each stream's
milestones in the order they are being done, and its *Done* table, a
milestone moving there with its commit. Each is done in its own commit,
pushed, with the production build made (`cargo xtask bundle`); after every
fifth commit a code review, and what it finds made better and faster. The
design behind each stays in its own doc. A new stream is a new file there
and a row below; a session edits its own stream's file, never another's, so
two sessions never meet in one queue (`docs/plan/CONCURRENCY.md`, C2). A
reference to `MILESTONES.md N` anywhere in the repository is to the stream's
queue below, row N.

Complete and not repeated here: the creatures (`ENTITIES.md` E0–E10), her
story (`GAMEPLAY.md` G0–G8), the Building's first pass (`MEGASTRUCTURE.md`
B0–B9), the rooms up close (`ROOMS.md` R1–R6), the secrets (`SECRETS.md`
S0–S4), the screens (`UI.md` U0–U8), the vending machine (`VENDING.md`
V0–V5), the windows (`WINDOWS.md` W0–W4), the voices (`VOICES.md` V0–V9),
the tooling (`TOOLING_ROADMAP.md` M1–M13).

Left out on purpose: the tooling roadmap's optional items (3.3 Blender MCP,
3.4 generated meshes, 3.5 LODs, 3.6 reference sounds), which wait on a
licence policy or a need; the second voice persona (`VOICES.md`, *Next
after the first*), not yet a milestone.

| Queue | Holds |
|---|---|
| [`queue/building.md`](queue/building.md) | the Building's findings 1–17, its second pass's rows and the fourth pass X1–X25 (`MEGASTRUCTURE.md`) |
| [`queue/way-in.md`](queue/way-in.md) | W8–W25, the way in again (`WAY_IN.md`) |
| [`queue/research-reading.md`](queue/research-reading.md) | I1–I23, the five from the research reading |
| [`queue/facility.md`](queue/facility.md) | F1–F10, the facility (`FACILITY.md`) |
| [`queue/replays.md`](queue/replays.md) | R0–R6, S1–S3, replays and saves (`REPLAYS.md`, `SAVES.md`) |
| [`queue/structure.md`](queue/structure.md) | O1–O8 and 18–28, the repository's structure and what issue #2 left |
| [`queue/toolchain.md`](queue/toolchain.md) | T1–T4, the toolchain made current |
| [`queue/visual-playtest.md`](queue/visual-playtest.md) | VP0–VP7, the visual playtest and its findings (`VISUAL_PLAYTEST.md`) |
| [`queue/cutscenes.md`](queue/cutscenes.md) | C0–C8, the cutscenes (`CUTSCENES.md`) |
| [`queue/asides.md`](queue/asides.md) | A1–A10, your asides (`VOICES.md`) |
| [`queue/marmor.md`](queue/marmor.md) | MM0–MM7, the prop families in Marmor (`PROPS.md`) |
| [`queue/concurrency.md`](queue/concurrency.md) | C1–C7, several sessions at once (`CONCURRENCY.md`) |

The engine's water and light (`STYLE.md`, *The photograph test at eight*),
gathered on 2026-12-27: what the vision pass still asks of the Poolrooms is
the engine's — water seen through, caustics on the bottom, a shadow's edge,
a broken repeat, bounced colour — built into both pipelines on the set as
the test bed, then the game's water on them. Each step is its own commit; the
gate is the same judge at eight of ten.

| # | Milestone |
|---|---|
| R15 | Water seen through: screen-space refraction, absorption by thickness, caustics on the bottom, in both pipelines (`STYLE.md`) |
| R16 | Hard light: a shadow's softness per frame; bounced colour as placed lights (`STYLE.md`) |
| R17 | The detail map: a second base-colour map at another scale, breaking a repeat (`STYLE.md`) |
| R18 | The photograph test at eight: the Poolrooms judged, what it still names recorded (`STYLE.md`) |
| R20 | The pool's basin cut for it, then its water seen through; the blind review and the goldens (`STYLE.md`) |
| R22 | The close floor: grime in the grout at a metre, bevels in a raking key, dust on the upward faces (`STYLE.md`) |
| R24 | Built, not low-poly; vibrant as contrast: chamfers, beads, a cobalt course, niches, a lane rope, the one warm thing (`STYLE.md`) |
| R26 | The props to the walls' standard (paint_kind everywhere, dirt in the recesses, gloss that answers the room); nothing zero-thickness: boxes, cases, courses, reveals (`STYLE.md`) |
| R28 | The waterline: the submerged part tinted, the crest at the hull, the thing's reflection touching it; judged to 6 (`STYLE.md`) |
| R29 | Metals and debris to the walls' standard; the waterline lands once; the mirror gated to its plane (`STYLE.md`) |
| R30 | The probe reaches the main pass (diffuse colour bleeding); the face atlas; the water's mirror made legible (`STYLE.md`) |
| R31 | Photographed faces from Commons; the ceiling's grid mirrored in the water; the swell and the lap; the stills supersampled (`STYLE.md`) |
| R32 | The water seen into: the basin lit, water's own Fresnel, the refraction on the broad normal, nosing bands, a wet coping and a meniscus (`STYLE.md`) |
| R31 | The photographed faces when ambientCG answers; the refraction's grid softened; the tide mark legible at two metres (`STYLE.md`) |

