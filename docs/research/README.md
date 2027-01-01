# Research: what the design rests on

The outside sources and what the design took from them
([`SOURCES.md`](SOURCES.md)); the research notes below, each answering a
brief; the props' census ([`props-census.md`](props-census.md)) and how
each family of props was remodelled ([`props-remodelling/`](props-remodelling/README.md)); and what
people and the tools found playing it: the playtest session script
([`PLAYTEST.md`](PLAYTEST.md)) and its records
([`playtests/`](playtests/TEMPLATE.md), the visual playtest's in
[`playtests/visual/`](playtests/visual/README.md)).

## The photoreal references

The reference batch for the photoreal program
([`photoreal-references.md`](photoreal-references.md), 2026-11-25): what
each material family of the game looks like in photographs of the real
thing, where the photographs can be had free, and what detail each
family holds that a flat colour does not — concrete, painted and rusted
steel, wood, water, cloth, skin, the night outside the windows.

## The creatures

Five research notes gathered on 2026-10-28 for the creatures' redesign
([`../design/ENTITIES.md`](../design/ENTITIES.md)), each answering [the brief](brief.md).
Every claim links its source; each note says what it could not verify and
gives the licence of every design it describes. They were written by
research agents and are kept whole, as the record of what was found;
[`SOURCES.md`](SOURCES.md) section 11 sums up what the design took
from them and where it shows up. Read a source before relying on one of its
details.

| Note | What it covers |
|---|---|
| [`backrooms-and-samosbor.md`](backrooms-and-samosbor.md) | 22 entities of the Backrooms wikis (look, picture, rule, habitat, licence, what is overdone), how the games implement them; the Samosbor's rules, beings, liquidators and pictures; which fit our canon; eight concepts |
| [`scp.md`](scp.md) | SCP rule-monsters (173, 096, 106, 939, 513, 1499, 2316, ...) and why the rules frighten; *SCP – Containment Breach* read from its source code (the blink meter, the checks, the numbers), *Secret Laboratory*; what players found frightening or annoying; nine concepts and their credits |
| [`folklore-and-imaging.md`](folklore-and-imaging.md) | Creepypasta, analog horror, sleep-paralysis figures, Japanese and Slavic folklore (34 entities); how entities are pictured so they frighten (Mori, MacDorman, Carroll, Fisher; scale, faces, eyeshine, stillness, cloth); ten imaging principles; what not to copy |
| [`creature-ai-and-fear.md`](creature-ai-and-fear.md) | Creature AI in horror games (Alien: Isolation, Left 4 Dead, The Last of Us, Amnesia, Resident Evil 2, Silent Hill, Dead by Daylight, Lethal Company, Phasmophobia, FNAF, stealth AI); principles (tells, roles, senses, memory, visible learning, fairness, testing with bots); the psychology of fear; an architecture and a test plan for us |
| [`modelling.md`](modelling.md) | CC0 base meshes (MakeHuman, Blender's Human Base Meshes) and textures, with their licence lines; emaciation, cloth, hair, eyeshine, wet skin and readability by script; public-domain reference; a pipeline, budgets and risks |

Two more notes were gathered on 2026-10-29 for the vending machine
([`../design/VENDING.md`](../design/VENDING.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 12:

| Note | What it covers |
|---|---|
| [`vending-machines.md`](vending-machines.md) | Real glass-front snack and lit-panel drink machines from their factory manuals (AP Snackshop 113/123/133, Crane National 167, Dixie-Narco 501E): sizes, the glass, trays and spirals (counts, depths, how a product sits and sticks), price rolls and codes, keypads and display messages, money and the delivery bin, feet and the lean, the one tube inside; how they age (photographs and their licences); their sounds; stuck snacks, drop sensors, tipping deaths; CC0 surfaces; what looks fake |
| [`vending-horror.md`](vending-horror.md) | Uncanny vending machines: SCP-261, 294, 8733 and others; the Backrooms wikis' machines and the Backrooms games'; Japanese legends, creepypasta, Ohashi's *Roadside Lights*, the CPSC's tipping deaths; machines in games (BioShock, Half-Life, Lethal Company's counter, Control, Fallout, RE4, Yume Nikki); why a mundane machine turns uncanny, what players will try, design lessons; eight concepts and three picks |

Two more were gathered on 2026-10-30 for the windows
([`../design/WINDOWS.md`](../design/WINDOWS.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 13:

| Note | What it covers |
|---|---|
| [`windows-real.md`](windows-real.md) | Real windows of the buildings the rooms imitate (wood double-hung sash, rolled-steel hoppers, aluminium, office storefront framing): their sizes, sills, reveals and trim, hardware, finishes, how they age (NPS briefs, manufacturers' manuals, a tower survey), blinds and curtains (a contract mini blind's cut sheet); how glass looks (Fresnel, the night mirror, double glazing, tint, old glass, dirt and veiling glare, smears); how games show a view beyond a window (skybox, ground-projected panoramas, interior mapping, parallax-corrected cubemaps, layered planes, portals) and what holds up; seventeen CC0 panoramas; what looks fake; window types, sizes and glass for this game |
| [`window-horror.md`](window-horror.md) | Windows that look back: fifteen SCP articles (SCP-965, 1148, 2885, 508, 3052, L682 and others, with the Japanese and Chinese branches'), the Backrooms' Windows (Entity 2) and Level 188, Kunekune and Yamanoke, creepypasta, Soviet children's horror and Russian window taboos; public-domain literature (*Wuthering Heights*, *Dracula*, M. R. James, *Viy*, Poe, Wells, Lovecraft) and folk custom; games and films; why window horror works; how it must differ from the canon's gaze rules; seven concepts and three picks |

Two more were gathered on 2026-10-30 for the marks and the secrets
([`../design/SECRETS.md`](../design/SECRETS.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 14:

| Note | What it covers |
|---|---|
| [`wayfinding-and-secrets.md`](wayfinding-and-secrets.md) | Real route marks (the Appalachian Trail's blazes and the offset double blaze, cairns and the scouts' stone signs, cavers' tape and soot, divers' line arrows and personal cookies, FEMA's search marks, Berlin's shelter arrows, Hansel's pebbles); how games guide without arrows (wienies, light, the yellow paint debate, runner vision, *Left 4 Dead*'s walls, *Half-Life 2*'s lambdas, the Souls' messages) and how faint a mark can be; secrets in level design (*Doom*, *Quake*, *Rayman Legends*, *Link's Awakening*'s hollow clank; the rules designers state; how many a level); real hiding places and dead drops (Penkovsky's radiator, Ames's chalk line, Hanssen's tape); a vocabulary of her marks, twelve hiding places, a dead-drop sign, counts and tests |
| [`secret-items.md`](secret-items.md) | Alice's DRINK ME, EAT ME and the mushroom, read for design; the other world's food (Persephone, Izanami, Thomas the Rhymer, *Goblin Market*, the Lotus-eaters, fairy ointment, the Samosbor's ration); SCP objects that change the one who takes them (330, the first 1162, 427, 268, 714, 207, 178, 1916, 832, 362); the Backrooms wikis' objects (Almond Water's kinds, Cashew Water, Liquid Pain, Royal Rations, Liquid Silence, Moth Jelly); creepypasta and charms (the Midnight Game's salt, omamori and the ladanka, the red envelope, found coins); games with hidden-effect consumables (Isaac, NetHack, Darkest Dungeon, Pathologic, STALKER, Brogue; Harris's rules); how small an effect can be felt; fourteen candidates |

Three more were gathered on 2026-10-31 for the props
([`../design/PROPS.md`](../design/PROPS.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 15:

| Note | What it covers |
|---|---|
| [`props-census.md`](props-census.md) | Every kind of placed prop framed on 272 floors (`--prop-census`) and graded by seven fresh reviewers against `STYLE.md` (their reviews and every grade in [`props-census/`](props-census/)): 213 of 652 kinds read as toys, why (primitive bodies, icons for pictures and print, toy primaries, cloth as slabs, hard-edged decals, glow, proportions), how often each is placed, what is broken, the placers never placed |
| [`assets-census.md`](assets-census.md) | Every kind of prop on the same 272 floors, framed as placed and judged by five fresh reviewers for whether it belongs, whether it says anything and how it is made (their notes, answers and every kind's grades and decision in [`assets-census/`](assets-census/)); how often each is placed, counted by its draws too (what the instancing hides); the thirty placers that never place; the specks, the rare themes, the duplicates; what is broken in what stays; the rule that chose the 30% to remove (issue #13) |
| [`assets-samples.md`](assets-samples.md) | The pipeline's first two assets researched: a plain 500 ml PET still-water bottle (its dimensions, PCO-1881 neck, HDPE cap, PET's optics) and an alkaline D cell (its datasheet envelope, construction, film label, leaks), each reference with its licence class, a sourced palette, where such things are kept and never kept (issue #13) |
| [`doors.md`](doors.md) | Every door in a wall researched for its remake (`../plan/DOORS.md`): an office floor's flush veneered exit door with its pressed-steel frame, lever, closer, kick plate and lit exit sign; a hollow-metal stair door with its push bar, hinges and engraved plaque; then the hermetic door, the lift's landing doors and the moulded interior door; each reference with its licence class, measurements from makers' sheets and standards, a photo-sampled palette, and what could not be verified |
| [`facility.md`](facility.md) | Real underground facilities of 1940-1980 for the deeper floors' remake (`../plan/FACILITY.md`): bunkers and command centres, missile silos, underground powerhouses, mines and salt mines, underground factories, water tunnels and cisterns, accelerator tunnels; their measurements (a scale ladder from 2.9 m cableways to 18-24 m machine halls 34-45 m high, shafts, blast doors, OSHA railings, stairs, ladders and grating), materials and decay (shotcrete, rock bolts, liner plate, efflorescence, calcite straws, rust), the lamps of the era with their colour and rendering, the safety and pipe colour codes, and free photographs and CC0 surfaces |
| [`barricades.md`](barricades.md) | How the barricades are chosen, built and collide; how much of an opening they fill (measured: half stand in open floor; a pile fills a third of a corridor's width); how real ones are built (FEMA's board-up procedure, construction hoarding, furniture piles; lumber, plywood, desks, cabinets, pallets, shelving, mattresses, doors at their real sizes); what the canon says; five kinds by purpose, the code (collision, sight, paths, the sweep, the draws kept) and the Blender parts |
| [`props-interactions.md`](props-interactions.md) | Every verb the game has, where and how often; the interactions that break the canon now; the rules a new one must keep, each with its source; the props on every floor with no verb; fifteen proposals ranked, each with its verb, what it gives, its sound, the lines of `LORE.md` it touches and its cost; what not to do |


One more was gathered on 2026-11-08 for the voices
([`../design/VOICES.md`](../design/VOICES.md)):

| Note | What it covers |
|---|---|
| [`voice-tts.md`](voice-tts.md) | Text-to-speech models that run on a 64 GB Apple Silicon Mac, each with its code and weights licence (the gate: what it makes may be sold), size, Mac support and speed, emotion and intensity control, nonverbals, voice design and cloning; the excluded ones and why (non-commercial weights, Llama terms, an audible disclaimer); the independent evidence (and its absence for emotion); English pronunciation; the evaluation stack (speech recognition, emotion recognition, AudioSet's nonverbal labels, speaker similarity, prosody); the Python environments; the risks |

One more was gathered on 2026-11-10 for your asides
([`../design/VOICES.md`](../design/VOICES.md), *Your asides*), summed up in
[`SOURCES.md`](SOURCES.md) section 16:

| Note | What it covers |
|---|---|
| [`inner-voice.md`](inner-voice.md) | How a game chooses a character's line and keeps it from repeating (Valve's dynamic dialog, Ruskin GDC 2012, read in full: facts, rules, the most specific match, memory written back by what was said, nothing as an answer); bark managers in practice (priorities, dropping the stale, cooldowns and per-line fatigue); the little found on voicing the player in horror; what this game's canon lets a voice of yours say |

One more was gathered on 2026-11-11 for the cutscenes
([`../design/CUTSCENES.md`](../design/CUTSCENES.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 17:

| Note | What it covers |
|---|---|
| [`cutscenes.md`](cutscenes.md) | How sequencers store a cutscene (Unreal's tracks and *When Finished*, Unity Timeline's wrap modes and signals, Cinemachine's blend against the live camera, Valve's VCD scenes, Frictional's HPL2 primitives); first-person games that never take the camera (Half-Life 2, SOMA) and title screens that lead straight into play; telling the player their hands are taken (hidden HUD, input locks, letterbox and its complaints, hold to skip, Xbox and Game Accessibility Guidelines); motion comfort (Forsyth, Meta, XAG 117); death in first-person horror (Grip, Red Barrels, The Callisto Protocol, Alien: Isolation); testing by time, golden frames, skip as the end state; twelve design rules |


One more was gathered on 2026-11-11 for the visual playtest
([`../engineering/VISUAL_PLAYTEST.md`](../engineering/VISUAL_PLAYTEST.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 18:

| Note | What it covers |
|---|---|
| [`visual-qa.md`](visual-qa.md) | How studios automate visual QA (Frostbite's cameras per level and strict thresholds, Unreal's screenshot actors, Unity's golden images, flythroughs, bots); z-fighting (its cause, polygon offset, depth precision and reversed-Z, an image-based coplanarity detector, geometric tests); holes and leaks (the hall of mirrors, T-junctions, watertightness, the winding number, thin walls); the near plane and the camera inside geometry (cast its face, not a ray); out-of-place assets (EA SEED's texture classifier and its white-placeholder lesson, texel density, albedo validation); triage tools and what vision models can and cannot find (GlitchBench, VideoGameQA-Bench); ten rules |

One more was gathered on 2026-11-14 for the agents' trust
([`../engineering/TRUST.md`](../engineering/TRUST.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 19:

| Note | What it covers |
|---|---|
| [`agent-trust.md`](agent-trust.md) | Whether any issue-implementing skill or integration acts only on maintainers' words and on others' once approved: Claude Code skills and plugins, claude-code-action (what it reads, who triggers, its edit freeze and sanitizer, agent mode), the GitHub MCP server's lockdown mode, gh-aw's integrity filter, endorsements that go stale on edit and protected files, Copilot, OpenCode, Gemini CLI, OpenHands; GitHub's mechanics a gate needs (`pull_request_target` and its default block from 2026-12-02, commit statuses as required checks, roles, edit times, rulesets) |

One more was gathered on 2026-11-14 for the replays and saves
([`../plan/REPLAYS.md`](../plan/REPLAYS.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 20:

| Note | What it covers |
|---|---|
| [`replays.md`](replays.md) | How games record and replay: input demos over a deterministic simulation (Doom, Quake's network demos, StarCraft, Age of Empires, Supreme Commander, Factorio, Halo, Trackmania, osu!, Celeste's TAS files) against state streams (Quake III, Unreal, Rocket League, Overwatch) and keyframes with inputs (MotoGP, Photon Quantum); starting anywhere (simulating from a checkpoint, snapshots, a save as a replay's start); determinism (the time step, random streams, iteration order, threads, and floating point across builds and systems: libm, FMA, fast-math, `powi`, the `libm` and CORE-MATH libraries); file size (inputs quantized where they enter, varints, deflate; sizes a minute); desync checks and binding a replay to its build; recording, browsing and playback in the menus; what this game does today, read from its code; twelve recommendations and a file layout |

One more was gathered on 2026-11-15 for the writing on the walls (GitHub
issue #11, [`../plan/PROPS.md`](../plan/PROPS.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 21:

| Note | What it covers |
|---|---|
| [`graffiti.md`](graffiti.md) | Writing on walls by people in distress (prison cells, asylums, Hiroshima, trapped miners and sailors) and what reads as fake in games and film; the media an office offers and their colours (pencil, ballpoints, marker, lipstick, blood as it browns, correction fluid, scratches); how marks sit on a surface and take its light; handwriting under stress and fatigue; the game's writing beside it; twelve rules for drawing it |


Two more were gathered on 2026-11-18 for the lab (creature motion and
plants, apart from the game: [`../../lab/README.md`](../../lab/README.md)):

| Note | What it covers |
|---|---|
| [`character-motion.md`](character-motion.md) | Realistic human motion from open models on a 64 GB Apple Silicon Mac: NVIDIA's Kimodo (its motion frame, the SOMA skeleton, the LLM2Vec text encoder, every checkpoint and its licence: the SEED one for a sold game), its ports (kimodo-mlx, MIT, used and extended; kimodo-turbo, no licence; kimodo.cpp), what was measured here, the others considered (ARDY, HY-Motion, the HumanML3D family and AMASS's terms), why the creature's wrongness is laid on the mocap and not asked of it, the risks; and NVIDIA's MotionBricks (2026-11-21: the motion between two clips, its licence, its MLX port, its rotations against Kimodo's, what joining it to the game's clips found) |
| [`plant-modeling.md`](plant-modeling.md) | Realistic plants from open tools on the same Mac: procedural and botanical generators (Infinigen's plant factories, Sapling, L-Py, ez-tree, proctree; *The Algorithmic Beauty of Plants*, space colonization; 2025–2026 research), generative 3D models (TRELLIS and its Mac ports, Hunyuan3D's territories, Stable Fast 3D, TripoSR/SG, Step1X-3D) and why none fits a reproducible, sold build; CC0 leaves and scanned references; what neglect does to a plant; the generator the lab built |

One more was gathered on 2026-11-19 for the Hound's remake
([`../design/ENTITIES.md`](../design/ENTITIES.md), the Hound):

| Note | What it covers |
|---|---|
| [`hound-references.md`](hound-references.md) | What Wikidot's Entity 8 says of the Hound; how people move on hands and feet (lateral sequence, limb phase, duty factor, speeds from the lab to the 100 m record, hands palm down on the wrist, straight limbs, rump high; the proportions that slope the back, and the arm extensions that make an ape); where starvation and age show (the malnutrition exam's sites, skin folds, kyphosis, calluses, the kneeler's knee); old skin's colour and purpura, matted hair; knitted underwear and its wear; foot drop, antalgic gait, turning the head to a sound, the dog's cocked head; craft notes; every source's licence; what it suggests for the body and the motion |

And one for E14, when both bodies still read as dolls
([`../design/ENTITIES.md`](../design/ENTITIES.md), the Hound and the Smiler):

| Note | What it covers |
|---|---|
| [`creature-horror-references.md`](creature-horror-references.md) | Why a creature reads as a doll or a mannequin and not a monster (one smooth gloss, clean colour, symmetry; what films and games changed to fix it: filth, mottling, the skeleton first); the Hound's and the Smiler's references in horror film and games (what each shows, what to take, what not to copy); skin, tar and dust as a renderer sees them (roughness and shininess, albedo floors, specular at normal incidence); triangles and levels of detail in shipped games; what it asks of each body |

One more was gathered on 2026-12-23 for the next engine phase (the step up
in lighting, textures, procedural sets, complex assets, soundscapes and
particles):

| Note | What it covers |
|---|---|
| [`rust-engine-options.md`](rust-engine-options.md) | Rust engines and libraries as of December 2026 (Bevy 0.20.1, Fyrox 1.0.1, Hanabi, Kira, wgpu), what each can and cannot do for a Mac-only procedural horror game; the audited baseline of this engine; Bevy switch versus in-place custom engine upgrade, pros, contras and a 1–5 head-to-head; the recommended 8-step custom upgrade plan (render graph, PBR and compressed textures, clustered shadows, indirect light and atmosphere, GPU particles, soundscape v2, set pieces and complex assets, hardening) with an initial go/no-go spike, risks and triggers that would reopen the engine choice; sources and what stayed unverified |

And one more was gathered on 2026-12-25 to 2026-12-26 for the material remake
(every surface the eye rests on rebuilt from a new CC0 photograph with
procedural work over it, planned in [`../plan/STYLE.md`](../plan/STYLE.md)):

| Note | What it covers |
|---|---|
| [`room-material-remake.md`](room-material-remake.md) | The new references (ambientCG PaintedPlaster017, Concrete028, Concrete036, Concrete042A, Bricks097, Tiles141, Carpet012, Fabric028, Wallpaper002A, Metal016, Wood051, Tiles132B, Cardboard004, Metal032, Metal033, Metal009, Metal010, Plastic013B, Plastic010, PaintedMetal013, PaintedMetal014, Metal020, Rubber004, Rust010, Planks021, Wood098, Fabric019, Wood088; Poly Haven red_oak_veneer; the Commons ussr_ceiling and Wasser1, Metal037, Metal039, Metal031), what each is used for, how a surface is made (photograph delighted and resized, procedural seams, grids, scuffs, cracks, stains and grime in linear light, graded to the old canvas mean within 1 sRGB level, JPEG 4:2:0), stage 2's lobby carpet, acoustic ceiling tiles and wallpaper paper substrate (Fabric028, Wallpaper002A, the Commons ussr_ceiling photograph, means within 0.31), stage 3's shared painted steel, work wood and murky water plus the Building's steel refreshed to Metal016 (means exact; the removed canvas painters shifted no stream), stage 4's pool room tiles (Tiles132B's 120 clean faces on the bottom and walls, Tiles141's on the curb; means within 0.05, only 2 golden frames changed along the pool's rim) shared cardboard (Cardboard004 under its flute ribs, tape ghost and grime), stage 5's ten door surfaces (red_oak_veneer's exit door, Metal032's frame, steel doors and closer, Metal033's shelter door, Metal009's hairline stainless, Metal010's lift panel, Plastic013B's interior paint and Plastic010's thermostat, at twice the old sizes; means within 0.1, 6 golden frames changed along the doors), stage 6's five blast door surfaces (PaintedMetal013's chipped pale green leaf field and PaintedMetal014's frame coat graded to the old Titan II green, Metal020's mottled bare steel, Rubber004's seal rubber grain and Rust010's flaking rust over the old near-white maps; means within 0.1, 1 golden frame changed at the storage hall's blast door), stage 7's five barricade surfaces (Planks021's pale pine on the 1x6 board, Wood098's knotty pine on the pallet's pine and the 2x4 stud, Fabric019's woven cloth on the mattress ticking, Wood088's fine straight grain on the sheathing plywood, their old painters' marks over the photographs; means within 0.05, 1 golden frame changed at the service tunnel's board barricade), stage 8's five facility-run surfaces (Metal037's galvanised steel on the hall runs' duct faces and its rusted variant, Metal039's scratched zinc under the engine-drawn diamond lattice and dust of the cable tray's strands, Metal031's smooth steel under the mottling, dust, edges, chips and rust runs of the Electrical Station's enamel boxes; means within 0.05, 6 golden frames changed on the ducts, trays and enamel boxes), what was found (texel density, brick and tile real sizes, the carpet softened, stage-3, stage-4, stage-5, stage-6, stage-7 and stage-8 frames changed only where their materials show) and what is open (no person has played them; the remaining painted canvases) |

One more was gathered on 2026-12-26 for the way in's corridor, the passage
behind the Jahamun door ([`../design/WAY_IN.md`](../design/WAY_IN.md), *The
corridor*; [`../plan/WAY_IN.md`](../plan/WAY_IN.md) W23):

| Note | What it covers |
|---|---|
| [`jahamun-corridor.md`](jahamun-corridor.md) | What a Korean road tunnel keeps behind its escape door: the 피난연결통로 (the emergency connecting passage between twin bores, every 250–300 m in tunnels of length grade 3 or more), its doors' least sizes, its emergency lighting and guide light, the lighting's zones, the hydrant's pressure and flow, the plant's labels; what the corridor took (a real passage gone on too long, the plant's own words, the way-out sign into the Building) and what could not be verified (the Jahamun's own passages' finish: no photograph found) |

One more was gathered on 2026-12-26 for the wear of the rooms' surfaces
([`../design/ROOMS.md`](../design/ROOMS.md); the materials remake's M6 in
[`../plan/STYLE.md`](../plan/STYLE.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 24:

| Note | What it covers |
|---|---|
| [`wear.md`](wear.md) | How real rooms age: rising damp and its tide mark with the salt bloom under it, the ring a drying leak leaves (the coffee ring), paint and plaster flaked by moisture and salt, carpet traffic lanes (soil and crushed pile, pile reversal), where dirt collects (recesses, the foot of a wall, under a leak) and where it is rubbed away; what the game's four grime levels had and lacked read on the 40 textures; what each level should show; what could not be verified |

One more was gathered on 2026-12-27 for the cars on the road
([`../design/WAY_IN.md`](../design/WAY_IN.md); W26 in
[`../plan/WAY_IN.md`](../plan/WAY_IN.md)), summed up in
[`SOURCES.md`](SOURCES.md) section 25:

| Note | What it covers |
|---|---|
| [`jahamun-cars.md`](jahamun-cars.md) | The Kia K5 DL3's six launch colours and the Sportage R's nine (their names, which grey is which, the engine-bound blues, the paint codes), Seoul's taxi colours (the orange of 2010, the white and silver allowed since 2021, the black deluxe taxis), Korea's colour shares (Axalta 2024: white 33, grey 26, black 14, the chromatic 24), and the game's palettes, their shares and hexes |

And one more was gathered on 2027-01-01 on the film engine behind Blood
([`bloodshot-engine.md`](bloodshot-engine.md)), as a reference for set quality;
it follows up [`rust-engine-options.md`](rust-engine-options.md) (what Blood and
Bloodshot's engine are; how they model geometry, OpenPBR materials, MetalRT
transport, reconstruction, volumes, AgX finish and verification; where this
engine stands today; ten upgrades in the order worth building — an offline
ray-traced reference and bake path first, then OpenPBR-lite materials, a float
filmic transform, sampling, shaped lights, physical water and caustics, volumes,
SDF set geometry and reference-graded QA; and the session's sample renders in a
worktree):

| Note | What it covers |
|---|---|
| [`bloodshot-engine.md`](bloodshot-engine.md) | Blood (the language, blood-lang.org) and Bloodshot (anomalyco/bloodshot, MIT, v0.1.0): a code-first film studio written in Blood — SDF sculpting and booleans to 1024³, OpenPBR (coat, thin-film, dispersion, wetness, subsurface, anisotropy), MetalRT path tracing with ReSTIR-style reservoirs, a probe grid, photon caustics, SVGF-style reprojection and OIDN, Air3D heterogeneous extinction, AgX/OCIO in a deep RGBA16F chain with halation/dispersion/grain, thin-lens DOF and shutter, deterministic simulation, a CPU frame lint and measure/qa/pick tools; "Bloodlust" explained (no matching project; Bloodshot taken as the reference); this engine's baseline (deferred PBR and legacy styles, clustered lights, shadow maps, SSAO, SSR, planar reflection, water pass, half-res fog, ACES/S-curve, FXAA, one room probe); the gaps and the suggested upgrades with where each lands, what not to do (do not path trace the frame), using Bloodshot as a look-dev bench, the session's sample renders (the game's rooms and the Poolrooms set) and what could not be verified |
