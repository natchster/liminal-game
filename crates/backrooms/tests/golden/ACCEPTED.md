# Accepted goldens

Every change to a golden frame or a look anchor, newest last. Written by
`cargo xtask shots --accept / --accept-look`; the reason is the author's.

- 2026-10-25, on top of 338b254: frames: 31 shots. look anchors: 31 shots. Reason: First goldens: the look after the realism, creature and lighting pass (0590585), reviewed on contact sheets

- 2026-10-26, on top of f16bd4b: frames: 31 shots. Reason: Gameplay G2: the HUD compass and the objective line are gone (PILLARS 4, the way down is found, not shown); dropping the objective's random pick shifts the native stream, which moves film grain, canvas-texture noise and creature animation phases in every frame. Looked at the error maps of 7_L6_spawn and hound_2m: the compass, the objective line, grain and texture noise; the set-wide look shift is within its bands.

- 2026-10-26, on top of b4bd003: frames: 31 shots. Reason: Gameplay G3: M.'s first sheets lie near the arrival (spawn and creature frames), and each headless view now runs the props' distance cull for its own camera; before, every view kept the spawn's cull and small props far from the spawn (store signs, boards, trinkets) were missing from the zone frames. Looked at 4242_L4_showroom and L1_office_wing error maps: distant signs and props now drawn. Set-wide look shift within bands.

- 2026-10-27, on top of 5f08292: frames: 31 shots. Reason: UI U5, the HUD at rest: the always-on LEVEL label, seed, SANITY/STAMINA/FLASHLIGHT bars and labels are gone until they have something to say, and toasts are sentence-case Helvetica Neue; the diff maps are HUD-only (the scene is unchanged), and the whole set moved the same way (colourfulness -2.0, contrast -0.023) because the HUD's capitals and bars no longer count in the look

- 2026-10-27, on top of 5f08292: look anchors: 31 shots. Reason: UI U5, the HUD at rest: the always-on LEVEL label, seed, SANITY/STAMINA/FLASHLIGHT bars and labels are gone until they have something to say, and toasts are sentence-case Helvetica Neue; the diff maps are HUD-only (the scene is unchanged), and the whole set moved the same way (colourfulness -2.0, contrast -0.023) because the HUD's capitals and bars no longer count in the look

- 2026-10-27, on top of aa66055: frames: 33 shots. Reason: Megastructure B3: the descent begins in the Building (levels 1-3: the Well, the Stair Halls, the Works); the rooms from level 4, so every level view is a new floor (the golden levels add the Building's three and 4242's Showroom, now on L10) and the creature showcases moved to level 4, the Lobby; frames looked at

- 2026-10-27, on top of aa66055: look anchors: 33 shots. Reason: Megastructure B3: the descent begins in the Building (levels 1-3: the Well, the Stair Halls, the Works); the rooms from level 4, so every level view is a new floor (the golden levels add the Building's three and 4242's Showroom, now on L10) and the creature showcases moved to level 4, the Lobby; frames looked at
- 2026-10-27, Megastructure B3: removed the ten goldens and look anchors whose level views no longer exist (4242_L1_empty, 4242_L1_office_wing, 4242_L4_showroom, 4242_L7_overgrown_atrium / party_room / play_area / pool_hall / shrine / washrooms, 7_L5_parlour): their floors are other places now that the rooms begin on level 4.

- 2026-10-27, on top of c3ecfaf: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: Megastructure B4: the Building's look (a railing of each place's own, lamps at the foot of every flight and their posts, a brighter light, the Building's own air instead of the rooms' weathers); frames looked at, only the Building's six moved

- 2026-10-27, on top of c3ecfaf: look anchors: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: Megastructure B4: the Building's look (a railing of each place's own, lamps at the foot of every flight and their posts, a brighter light, the Building's own air instead of the rooms' weathers); frames looked at, only the Building's six moved

- 2026-10-27, on top of 7ac8934: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L3_spawn, 4242_L3_works. Reason: B6: cell plates read NNN-L (a draw on the dressing's salted stream moves the Well's sealed doors after it), her camp in a cell, the Building's own notes, the Works' last door lined with the Lobby's yellow

- 2026-10-27, on top of bd7b043: frames: 4242_L3_spawn. Reason: B7: the Works' machine housings drawn to their own tops (they were drawn to 150 m whatever their plan said; the solids already stopped at the tops), so a housing seen far down the arrival's corridor stands lower

- 2026-10-27, on top of 614b20d: frames: 33 shots. Reason: The Building's surfaces are photographs of Soviet-era places (visuals::photo, CC0: a panel block's facade and its lit windows, whitewashed and formwork concrete, a yard's and a factory's slab, the granite of a 1949 Moscow ministry and of Kyiv's Arsenalna, ribbed precast slabs), judged blind against the canvas surfaces in three rounds (the Well 8/8, the Stair Halls 16/16, the Works 8/8 after replacing cast-iron plates and whitewash, which lost). The photographs take no native draw, so the canvas painting behind the title (level 1) no longer moves the per-frame stream: film grain, the rooms' canvas-texture noise, the death camera's shake and creature animation phases shift in every frame. Looked at the error maps of all six Building frames, 7_L5_overgrown_atrium, 4242_L10_showroom, 7_L6_spawn, 4242_L7_office_wing, 4242_L7_service_tunnels, hound_2m and the three death scenes: the rooms' frames differ by texture noise, grain and the shake only; the set-wide look shift is within its bands

- 2026-10-27, on top of 614b20d: look anchors: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: The Building's surfaces are photographs (visuals::photo): the deep-shadow share of its frames rises with the photographs' real joints, cracks and relief (4242_L1_spawn 0.41 to 0.55), each surface graded to the mean colour of the canvas one it replaced; judged blind against the canvas surfaces in three rounds (the Well 8/8, the Stair Halls 16/16, the Works 8/8)

- 2026-10-28, on top of 614b20d: frames: 4242_L1_spawn, 4242_L1_well. Reason: A photographed surface is decoded once whatever its grime, the grime being its material's tint (a linear factor) instead of a darker copy of the texture (code review: deck, poured and stone were each decoded and uploaded twice, about 80 MB on the GPU); the Well's grime-2 decks and parapets differ by rounding only (mean 0.004-0.005)

- 2026-10-28, on top of ed4dace: frames: hound_2m, hound_4m, hound_8m, hound_death. Reason: Entities E2: the Hound rebuilt from scratch (docs/ENTITIES.md): MakeHuman's CC0 old man on all fours, starved, blind, hair hanging over the skull; at its death it lifts its face to you. Only the Hound's four frames moved.

- 2026-10-28, on top of ed4dace: look anchors: hound_2m, hound_4m, hound_8m, hound_death. Reason: Entities E2: a new Hound, its look meant to change (a pale starved figure in place of the dark one; at death its face fills the frame)

- 2026-10-28, on top of 1a153c2: frames: smiler_2m, smiler_4m, smiler_8m, smiler_death. Reason: E3: the Smiler rebuilt from scratch (docs/ENTITIES.md): a too-tall black shape under the panels, its rictus of single teeth and deep eyes, eyeshine only in your beam; the death scene is its skull-like head looking down at you, no lit grin

- 2026-10-28, on top of 1a153c2: look anchors: smiler_death. Reason: E3: the old death frame was a lit black-and-white grin filling the screen, which the redesign rejects; the new one is its dark head over you, so less contrast and less deep shadow

- 2026-10-28, on top of 1a153c2: frames: 17 shots. Reason: E3: the Smiler on the new brain draws from the native stream differently each frame, so grain and camera sway shift on levels with a Smiler; frames and error maps checked: no change of content

- 2026-10-28, on top of 6d9a031: frames: watcher_2m, watcher_4m, watcher_8m, watcher_death. Reason: E4: the Watcher rebuilt from scratch (docs/ENTITIES.md): one dust sheet draped by Blender's cloth over a hidden body, its face pressed into the cloth, standing among furniture under the same sheets; its death frame faces you at eye level

- 2026-10-28, on top of 6d9a031: look anchors: watcher_death. Reason: E4: the old death frame looked up at a pale sheet against a lit ceiling panel; the new one faces it at eye level in the room, so less light and contrast

- 2026-10-28, on top of 6d9a031: frames: 8 shots. Reason: E4: the Watcher on the new brain draws from the native stream differently each frame, so grain and camera sway shift on levels with one; frames and error maps checked: no change of content

- 2026-10-28, on top of 94e7d7f: frames: corner_2m, corner_4m, corner_8m, corner_death. Reason: E5: the one in the corner, new (docs/ENTITIES.md): its back as you meet it at 2, 4 and 8 m, a tall figure in a long nightshirt; its death frame, its face turned to you

- 2026-10-28, on top of 94e7d7f: look anchors: corner_2m, corner_4m, corner_8m, corner_death. Reason: E5: a new creature's first look anchors

- 2026-10-28, on top of 94e7d7f: frames: 7_L6_spawn. Reason: E5: run 7's level 6 has the one in the corner now (placed after the build, no draws), so the native stream shifts its grain; frame and error map checked: no change of content

- 2026-10-28, on top of 94e7d7f: frames: 7_L6_spawn. Reason: the one in the corner no longer draws from the per-frame stream as a level starts (its making on a stream of its own, its first look round set by its place): this frame is back to E4's, pixel for pixel

- 2026-10-28, on top of ddf18ba: frames: reader_2m, reader_4m, reader_8m, reader_death. Reason: the Reader (E6): new frames at 2, 4 and 8 m (bent over its page, its long fingers on the back of it) and its death (the sheet lowered: its staring eyes, its open mouth inked)

- 2026-10-28, on top of ddf18ba: look anchors: reader_2m, reader_4m, reader_8m, reader_death. Reason: the Reader (E6): its frames are new, so are their look anchors

- 2026-10-28, on top of ddf18ba: frames: reader_2m, reader_4m, reader_8m, reader_death. Reason: the Reader (E6): new frames at 2, 4 and 8 m (bent over its page, its long fingers on the back of it) and its death (the sheet lowered: its staring eyes, its open mouth inked)

- 2026-10-28, on top of ddf18ba: look anchors: reader_2m, reader_4m, reader_8m, reader_death. Reason: the Reader (E6): its frames are new, so are their look anchors

- 2026-10-29, on top of 8274df8: frames: 41 shots. Reason: E7: the old creatures' textures, shapes and rigs are gone, so the start-up no longer paints them on the per-frame stream: every canvas texture after them (bricks, stains, grain) draws other numbers, and the death camera shakes otherwise; content checked unchanged (the Building's arrival, the office wing, the Smiler's death)

- 2026-10-29, on top of 8c48beb: frames: 7 shots. Reason: E9: the anomalies' figures get goldens of their own (none had one): the Showroom's staff and the Loop's seated man on their new MakeHuman bodies (blind reviews preferred both), the Borrowed House's shadows on the body they keep

- 2026-10-29, on top of 8c48beb: look anchors: 7 shots. Reason: E9: look anchors for the anomalies' new figure shots (first anchors, nothing moved)

- 2026-10-29, on top of 6540e76: frames: 48 shots. Reason: E10: every canvas texture paints from a stream of its own (placers::kit::canvas_tex, with_own_stream), not the per-frame stream, so each texture's stains/bricks/grain pattern changed once and the per-frame stream after start-up moved (grain, the death camera's shake); the Smiler (v7: deeper ribs, dust on the bones, a wider paler grin) and the Watcher (v6: a narrow shroud over a 1.96 m man, eye and mouth marks, poses aligned on the cloth) are new bodies a blind review preferred (two reviewers each); all 48 frames looked at side by side, content otherwise unchanged

- 2026-10-29, on top of 6540e76: look anchors: watcher_death. Reason: E10: the Watcher's new body (blind-reviewed) is taller, so the death camera looks up at its face under the ceiling light: the frame is brighter (luminance 0.305 -> 0.365)

- 2026-10-29, on top of 577a8f8: frames: 48 shots. Reason: Rooms R1: the field of view is the vertical view up to 16:9, capped at 100 degrees across on wider screens, and a new player walks at 64 (was 74 at every aspect); every frame's composition is tighter (preferred 9 of 9 by two blind reviewers at 16:10 and 21:9); all 48 frames looked at

- 2026-10-29, on top of 577a8f8: look anchors: 48 shots. Reason: Rooms R1: the tighter field of view changes each frame's composition (less floor and ceiling at the edges), so the shadow and luminance shares move; the look itself was blind-reviewed (9 of 9, two reviewers)

- 2026-10-29, on top of 577a8f8: frames: 48 shots. Reason: Rooms R3: corners darken where walls meet each other, the floor and the ceiling (the light map's new G and B channels, read from the sample the shader already takes 0.8 m out from each surface; preferred blind by two reviewers, 5 and 7 of 9, never the old); and the rooms' surfaces (drywall, concrete, brick, tile) paint from their painters' own streams instead of the per-frame one, so their stains and marks are laid out once anew (the concrete floors and slab ceilings come out more mottled; they are to be photographed, R6). All 48 frames looked at

- 2026-10-29, on top of 577a8f8: frames: 48 shots. Reason: Rooms R5: the rooms' ceilings are acoustic tiles at a real size (6 x 6 a tile, 0.67 m, on a T-bar grid; the fittings 2 x 1 tiles, 1.33 x 0.67 m, in it; a fallen tile is one of them, not a black slab), and photographed details lie over the wallpaper (woodchip), the carpet and the tiles' face (mineral fibre); preferred blind by two reviewers (7 of 9 each, 2 ties, the old never). All 48 frames looked at

- 2026-10-29, on top of 577a8f8: look anchors: smiler_death, corner_death, 4242_L10_showroom. Reason: Rooms R5: the ceiling fittings are 2 x 1 tiles (1.33 x 0.67 m, a 2 x 4 ft troffer) where they were 1.9 x 1.25 m, and the fallen tile is a tile: frames that look up at a fitting are less bright and less contrasted, and no longer hold the black slab's shadow (blind-reviewed: 7 of 9, two reviewers)

- 2026-10-29, on top of 577a8f8: frames: 48 shots. Reason: Rooms R6: photographed details over the other zones' painted surfaces (plaster on drywall, painted walls and plaster ceilings; rough concrete on concrete walls and slab ceilings; a worn concrete floor; the carpet on the office's carpet tiles; quilted so no feature repeats on a grid), preferred blind by two reviewers (8 of 9 each, 1 tie, the old never); and the rooms' painted floors and ceilings in world space laid from the tiles' edges (as their planes' UVs had laid them: from the centres, a floor's saw-cut ran down the middle of every corridor). All 48 frames looked at

- 2026-10-29, on top of 892597c: frames: 4242_L7_spawn, 4242_L7_empty, 4242_L7_office_wing, 4242_L7_storage_hall, 7_L5_pool_hall, 7_L5_play_area. Reason: Rooms R4: partitions that lean now and then (world::angled); the pool hall's and play area's near partitions lean, the four Lobby-office frames differ by a few pixels (a distant lean, the light map's corners from the staircases)

- 2026-10-29, on top of 49e683a: frames: 15 shots. Reason: Vending V1: the vending machine rebuilt (a real glass-front snack machine, lit when powered, solid) in place of the COLA-Z and the dead black box; the machine's builder takes one draw from the build's stream and the dead machines' placer is gone, so every later placer's draws shift: props moved (a partition, the balls in the pool, a doll, a trash can), machines stand in some views

- 2026-10-29, on top of 49e683a: look anchors: 7_L5_overgrown_atrium. Reason: Vending V1: the half-height partition in front of this view is gone (its 25% chance drawn anew after the vending machine's builder took one draw), so more of the lit wall behind shows: less deep shadow (0.916 to 0.864); content moved, not the look

- 2026-10-30, on top of 50da029: frames: 11 shots. Reason: Vending V5: no machine in the Showroom (4242 L10, staff) and none on seed 7 L5 (no office, hall or pool zone with a purpose there: the machine stands only where one would have put it, never in a bare zone); the props placed after it are placed from where the stream now is (a box stack and cone, a pillar wrap, a lit machine's glow gone). Looked at each frame and error map.

- 2026-10-30, on top of 19efe5c: frames: 4242_L7_maintenance, 7_L5_play_area. Reason: Windows W1: a window far off in each frame is now an opening cut into its wall onto the view (the old framed picture gone); nothing else in either frame moved (the windows keep the old window zone's draws)

- 2026-10-30, on top of 1d1697d: frames: glass_32m, glass_8m, glass_0m, glass_in, glass_death. Reason: W2: the one behind the glass, new (docs/WINDOWS.md 4): out of its window on 4242's level 7, far out on the track in the fog (a smudge), 8 m out, its hood's rim and face to the pane with its hands either side, come through into its lamp's light, and its kill; looked at frame by frame

- 2026-10-30, on top of 1d1697d: look anchors: glass_32m, glass_8m, glass_0m, glass_in, glass_death. Reason: W2: the one behind the glass, new: its first look anchors

- 2026-10-30, on top of 1d1697d: frames: glass_0m, glass_in, glass_death. Reason: W2, after the blind review's findings: its face to the pane seen from a metre, its hands wide on the glass with the elbows out (the sleeves had read as planks seen into their cuffs); its face cold and drowned (bluish skin, veins, raw lids, grey lips, clouded eyes, wet), the hood's rim no longer inked; looked at frame by frame

- 2026-10-30, on top of 1d1697d: look anchors: glass_0m, glass_in, glass_death. Reason: W2: the pressed view's new framing and the figure's new face

- 2026-10-30, on top of 1d1697d: frames: glass_0m, glass_in, glass_death. Reason: W2, after the second blind review's findings: its hands flat on the glass at its chin, the upper arms hanging (lifted from the shoulder, skinning had swung the coat's shoulders up into fins beside the hood); the hood moved only by the head, neck and chest; the coat wet (a sheen); looked at frame by frame

- 2026-10-30, on top of 1d1697d: look anchors: glass_0m, glass_in, glass_death. Reason: W2: the figure's final pose and coat

- 2026-10-30, on top of 6452ff3: frames: glass_0m. Reason: W3: within reach of its window's blind, the HUD offers [E] LOWER THE BLIND beside its face at the glass; nothing else changed (error map: only the prompt)

- 2026-10-30, on top of 8b50e49: frames: 33 shots. Reason: Secrets S1: her trail's sheets are her marks now (fewer sheets, smaller pencil arrows, stacks, marks on walls), and the torn notes lie without a glow or a mark on the wall; each diff is a patch of 2-122 px where a mark or a note's halo was

- 2026-11-01, on top of 024cdba: frames: shadow_2m, shadow_4m, shadow_8m, 4242_L7_storage_hall, 4242_L7_service_tunnels, 7_L5_spawn. Reason: Props P5: barricades close real openings (a board-up ends the service tunnel's corridor; the old pile in the Poolrooms is gone: no barricade in a pool hall; her camp and marks move round the new ones)

- 2026-11-01, on top of 024cdba: frames: 4242_L7_office_wing, 4242_L7_storage_hall. Reason: Props P5: her marks keep off a wall face something stands against (a machine, a barricade): one moved

- 2026-11-03, on top of 13a00f9: frames: 4242_L7_storage_hall, 4242_L7_living_quarters, 7_L5_play_area. Reason: Props P1: remodelled props in view (the bentwood coat stand and its coat; a pile, a book stack)

- 2026-11-03, on top of 2a35e3b: frames: 7 shots. Reason: Props P1 (3): r07's wall marks painted soft (the Lobby's water streak in the spawn and staff views); remodelled props far off in the L7 views (looked at each frame and its error map)

- 2026-11-03, on top of 2a35e3b: frames: smiler_4m, smiler_8m, watcher_8m, staff_2m, staff_4m. Reason: P6: the Lobby's lit set now hisses close by (its place in the CRTs' hiss list); the ambience reschedules it from the frame stream while you are out of earshot, so the film grain of these Lobby showcases is drawn from a shifted stream (scene identical; error maps an even speckle)

- 2026-11-03, on top of 2a35e3b: frames: 15 shots. Reason: P6: a lit set now hisses close by (its place in the CRTs' hiss list); the ambience reschedules it from the frame stream while you are out of earshot, so these frames' film grain is drawn from a shifted stream (scenes identical: mean 0.002, no tile over 0.008)

- 2026-11-03, on top of 4993562: frames: 7_L5_play_area. Reason: P2: a small thing on the floor far off remodelled (one tile's pixels; looked at the frame and its error map)

- 2026-11-07, on top of e751c96: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: G1: the Building's floors are 28 tiles a side (5 platforms) instead of 40, so each of the six Building views (the arrival and one zone view per place, seed 4242) looks at a new floor; looked at: the Well's galleries and a sealed door, the Stair Halls' corridor between masses and a balustraded walk with its lantern, the Works' wall and railings under its ceiling; nothing broken

- 2026-11-07, on top of e751c96: look anchors: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: G1: the six Building views look at new places on the smaller floors (the Stair Halls' zone view was a dark flight of steps up close, shadow 0.886; it is now a lit walk between balustrades, 0.615), so their anchors describe views that no longer exist; the places stay inside their STYLE.md bands (range --look: well, stair halls, works 100% of 16 views each) and the whole set's median look is within bands

- 2026-11-08, on top of cc57fe5: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: G2: cells within 8 tiles of every floor (half the warning): the Building's floors have 14-15 cells instead of 8, placed for coverage (cut into the building, or booths over the void off the door's view line); new cells, their lamps and doors in view, a booth gone from beside the Well's arrival, and the Works' housings' heights drawn after the cells (more blocks)

- 2026-11-08, on top of cc57fe5: look anchors: 4242_L3_spawn, 4242_L3_works. Reason: G2: the Works' views moved with its cells (14-15 a floor, placed for coverage) and its machine housings' heights drawn after them: the spawn view's right-hand housing now stands lower (more of the dark hall in view: deep shadow up), the zone view now looks down a walk between a housing and a cell's booth (its door lit: luminance up, deep shadow down); the place stays inside its STYLE.md band

- 2026-11-09, on top of 458ebe3: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls. Reason: MILESTONES.md 1: a booth stands from the void to a storey over its walk, not to the top of the building; where one stood in view there is void now (two blind reviews: the floors without G2's tall booths preferred 8-2, the low booths over the tall 6-0)

- 2026-11-09, on top of 98fd2fb: frames: 4242_L2_stair_halls. Reason: MILESTONES.md 2: the flights that cross the Stair Halls' void have a level landing halfway up (where the figure stands); the edge of one far flight moves in the top-left corner

- 2026-11-09, on top of 4268009: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_stair_halls. Reason: MILESTONES.md 4 (Building G4): rooms off the walks are cut into the building; the faces round them change, so the Well's lit windows and storey numbers fall elsewhere (the windows' and numbers' dressing walks the faces), and a far room's edge in the Stair Halls

- 2026-11-09, on top of 804176e: frames: 4242_L1_spawn, 4242_L1_well. Reason: review 1: the Well's dressing draws as before rooms again (a lit window at the corridor's end and the storey number back where they were on the floor before rooms, as the goldens before G4 show), and a lit window that floated over a booth's top is left out

- 2026-11-09, on top of 86a857f: frames: 15 shots. Reason: Props P4 (MILESTONES.md 7): wear by use on every settled prop surface (dust on what faces up, the floor's grime at the foot, convex edges rubbed and chipped); looked at each frame and its error map: the change is on props only (the window's sill and blind slats dusted in the glass frames, the Poolrooms curb and floating balls, a bin, far room-set furniture and small far props), nothing broken, every look anchor within its band

- 2026-11-09, on top of 6efc5ef: frames: glass_32m, glass_8m, glass_0m, glass_in. Reason: Code review 2: chips follow how much a thing is handled. The window in the glass arena hangs 0.85 m off the floor (handled 0.45, now chips 0): its sill's convex edges and the blind's slats lose their chip flecks (one-pixel lines along the sill's front edge, at most 160 px, p99 0.06-0.09). Nothing else in the frames changes

- 2026-11-09, on top of 2b6e022: frames: 39 shots. Reason: M8: the dust motes a few millimetres (they were 4.5-6.5 cm, glowing specks), the lamp's glints smaller, the wallpaper's torn patches soft and ragged, contact shadows under small props; looked at each frame and error map: scattered mote dots, the patches on the dirty walls

- 2026-11-09, on top of 0931fa3: frames: 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: Milestone 11: the Stair Halls' lamp heads are iron lanterns and a flight's foot lamp no longer stands in a cell's lamp; the Works' pipes run as pipes (joints, elbows into the wall, brackets, painted steel), none over a flight, and its floodlights have a hood

- 2026-11-09, on top of fa45f64: frames: 4242_L3_spawn. Reason: Code review 3: the Works' pipes and elbows eight-sided (14 before) and the pipe open-ended; only the near pipes' silhouettes move by a pixel at their edges, they still read as round pipes (looked at the frame and its error map)

- 2026-11-09, on top of 833db43: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: Code review 3, floor occlusion from the floor under it: the walls' feet darken toward their own storey's floor (the arrival and these walks stand over y = 0, where the old occlusion from y = 0 left them unoccluded); nothing else moved (looked at each frame and its error map: only the wall feet along the walks)

- 2026-11-09, on top of 833db43: frames: 4242_L7_spawn. Reason: Code review 3, floor occlusion from the floor under it: the pool's floor (-0.55 m) is in the light map, so the beach balls' lower halves and the pool's far wall, over it, lose less of their indirect light (they were occluded as if on y = 0); the room around unchanged (frame and error map looked at)

- 2026-11-09, on top of 833db43: frames: hound_death, corner_death, reader_2m, reader_death, staff_2m. Reason: Code review 3, floor occlusion: single scattered pixels on the creatures' bodies only (no area moved, the error maps black but for specks), from the recompiled fragment shader; their floors are at 0 and their light the same

- 2026-11-10, on top of ca6ca87: frames: 4242_L1_spawn, 4242_L1_well, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: Code review 4, the floor kept apart from the void: on the Building the light map's B says which places have a floor and the shader reads A over B, so a surface beside a walk's end or a mass reads the walk's own floor (a filtered sample half over the void had read a floor down to the lowest storey); and a thing that takes wear by use stands on its own floor there. The feet of the doors, door jambs, balusters, railing posts and stair risers beside a gap darken as the wall feet do (up to 7-10 levels, within 0.45 m of the floor; the rest of each frame unchanged; frames and error maps looked at). Blind review: new preferred 12, old 0, tie 1

- 2026-11-11, on top of 9e6440d: frames: way_in_mid. Reason: C5: the way in from the title (New descent), at 2.6 s on run 4242's Well: the camera drawn back from the title's view under the gallery into your eyes, the bars in (docs/CUTSCENES.md)

- 2026-11-11, on top of 9e6440d: look anchors: way_in_mid. Reason: C5: a new shot, the way in at 2.6 s; its look (the Well under the gallery, the bars' black included) is its own baseline

- 2026-11-11, on top of db665e9: frames: shaft_eyes. Reason: C6: a broken lift's shaft at 3.1 s on run 4242's level 4: leaning in, the black between the jammed doors filling the view, two points of eyeshine low in it (docs/CUTSCENES.md)

- 2026-11-11, on top of db665e9: look anchors: shaft_eyes. Reason: C6: a new shot, the shaft's black and its eyeshine; its look is its own baseline

- 2026-11-11, on top of db665e9: frames: shaft_eyes. Reason: C6 after its lore review: what looks back out of the shaft gives back a light (the red lamp's here, your lamp off) instead of glowing on its own

- 2026-11-11, on top of 1c92575: frames: 7 shots. Reason: C7: a death is a cutscene now (death_taken): at 0.25 s the same moment, its face in your eyes, framed by the cutscene's camera and its clock's shake instead of the death camera's, the HUD hidden; and death_fall, the Hound's kill at 0.9 s: on the floor, rolled, it standing over you (docs/CUTSCENES.md)

- 2026-11-11, on top of 1c92575: look anchors: death_fall. Reason: C7: a new shot, the fall; its look is its own baseline

- 2026-11-11, on top of 725c600: frames: shaft_eyes. Reason: C8: the shaft retimed (its approach 1.9 s and its hand-back 2.1 s, so a look begun with your back to the lift stays under 150 deg/s; found by the skill's trial: E has no facing cone); the same moment, at 3.7 s

- 2026-11-13, on top of 5bd9206: frames: way_in_mid, 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L3_works. Reason: The cell door's frame stands 5 mm proud of its reveal and lintel (VP8): its jamb no longer fights the pier (the stone's photograph striping through it, the Works' frame); the other four move by the frame's 5 mm

- 2026-11-13, on top of e35cb35: frames: 4242_L3_spawn, 4242_L3_works. Reason: The Works' railing posts 4.5 cm wide and stopped under the top rail (VP10, F6): they shared the rail's faces and stood 2 cm through its top; the frames differ at the posts only

- 2026-11-13, on top of f12046b: frames: 4242_L3_spawn, 4242_L3_works. Reason: review B: the Works' rail posts run into the top rail (1.00-1.05 m: along's lift is its underside) to its centreline; VP10 stopped them at 0.975 m and every handrail floated 2.5 cm over its posts

- 2026-11-13, on top of f12046b: frames: 4242_L2_stair_halls. Reason: review B, F8: a flight's steps stop 5 mm short of a side over the void, inside its railing (their ends lay on the Well parapet's outer face and fought it); the frame differs where a flight meets the balustrade's plinth only

- 2026-11-13, on top of 031cded: frames: staff_2m, staff_4m, 4242_L10_spawn. Reason: Structure O3b: a placer's painted textures are named by the placer, not by where its code is, so the placers can move by theme; each was painted once more from a stream of the new name. The one change over its threshold is the same drip stain down the spawn room's left wall (shorter and fainter, the same painter), seen in all three; 37 frames changed under their thresholds; the set's look within its bands

- 2026-11-14, on top of 467bd79: frames: staff_2m, staff_4m, 4242_L10_spawn. Reason: Review A of the structure work: a texture's stream is named by its painter's place in the code again (O3b's naming by placer made a level's pixels depend on what the thread built before: a cached texture paints once, and the placer's other paints counted after it). The painters moved to the theme crates, so each painted once more; the one change over its threshold is the same drip stain down the rooms' spawn wall (4242 L10, the staff's showcases there), another instance of the same painter; 37 frames under their thresholds; the set's look within its bands

- 2026-11-14, on top of 8ebbcbb: frames: 8 shots. Reason: R2b: a zone's reverb no longer draws its noise from the per-frame stream (a stream of its own, seeded by the preset's name), so a fresh game's per-frame draws after its first zone shift: the film grain and small animation phases differ (looked at: the same scenes, faint structureless grain in every error map, death_fall's arm a little otherwise posed); nothing of the look moved

- 2026-11-14, on top of 8ebbcbb: frames: 4242_L7_maintenance, 4242_L7_living_quarters, 4242_L10_showroom. Reason: R2b, with the eight before: a zone's reverb no longer draws from the per-frame stream, so the grain and the dust motes of a fresh game's frames moved (looked at: the same scenes; grain in the error maps, the showroom's a few motes)

- 2026-11-15, on top of a000cea: frames: 4242_L7_spawn. Reason: issue #11: the walls' writing is baked into the walls as they are built, so its old planes no longer stand among the props when they are settled; a small thing at the far end of the hall stands a few pixels over

- 2026-11-15, on top of cc825af: frames: 9 shots. Reason: issue #13 A2: 208 placers removed (docs/research/assets-census.md); every placer after a removed one draws otherwise, so the stains and grime laid on walls and floors and a few small things moved (looked at: the same scenes; the error maps faint on the walls' stains, two specks on the play area's floor, the shadow and spawn frames' worst tiles at most 0.004)

- 2026-11-15, on top of 622f8f6: frames: 4242_L7_living_quarters. Reason: issue #13 A4-A6: almond water and the battery made real and placed by their rules: the old oversized bottle that stood in the open far down this hall (a speck at the frame's middle) is now at a wall's foot or on something, out of this view (looked at: one speck in the error map, nothing else)

- 2026-11-16, on top of 29983ed: frames: 56 shots. Reason: Issue #14 N1: the film grain taken out. Every frame loses the grain's speckle (mean diff 0.012-0.035, p99 under 0.1); each golden's mean luma the same within +0.0002 (the light kept). death_fall's wall at the lower left and seated_2m's streaks moved: the grain's 144,000 draws a refresh no longer shift the per-frame stream, so the lights' flicker there is read at another point

- 2026-11-16, on top of 96cdce1: frames: 7 shots. Reason: Doors 3: the hermetic door made by the asset pipeline (docs/plan/DOORS.md D3): the cells' doors a Soviet shelter door's leaf, inner face, hinges and wheel in a steel frame lining the opening; the Well's gallery doors on the block's face in their face frame, the wheel bare steel. Every diff is the doors (error maps read): the Well's galleries, a cell door on L2, L3 and the way in

- 2026-11-17, on top of 6dca133: frames: shaft_eyes. Reason: Doors 4: the broken lift's landing doors made by the asset pipeline (docs/plan/DOORS.md D4): hairline stainless panels jammed apart, the forced one's foot pushed in; a wire hangs in the black before it (it hung inside the black box, never seen); the eyeshine now reads as the cutscene says (two points low in the black)

- 2026-11-17, on top of 6dca133: look anchors: shaft_eyes. Reason: Doors 4: the shaft's look is meant to change: the eyeshine's two red points read in the black and the red lamp's light lies on stainless panels (colourfulness 2.7 -> 6.2); the set's median within its bands

- 2026-11-17, on top of cb0d9c5: frames: way_in_mid, shaft_eyes, 4242_L1_spawn, 4242_L1_well. Reason: Doors 6, the review's fixes: the hermetic wheel brushed and worn steel, the gallery's face frame open at its foot (a note slid under the leaf comes out under it); the lifts set 7.5 cm off the wall's face (they stood 13.5 cm off it, a gap behind) and nearly flush, their frame dark bronze, the shaft's look moved with them (its keys 16 cm deeper, the same shot); every diff the doors (error maps read)

- 2026-11-17, on top of cb0d9c5: frames: shaft_eyes. Reason: Doors 6, the lift panels dark in diffuse (STYLE.md: metals are dark in diffuse and carry their colour in the highlight; a blind review found them 'very light ... a flat texture'), their stainless worn: the shaft's look between them is the same shot (the black, the wire, the eyeshine), its panels' edges darker, so its contrast lower (0.080 to 0.041); frame and error map read

- 2026-11-17, on top of cb0d9c5: look anchors: shaft_eyes. Reason: Doors 6, the lift panels dark in diffuse (STYLE.md: metals are dark in diffuse and carry their colour in the highlight; a blind review found them 'very light ... a flat texture'), their stainless worn: the shaft's look between them is the same shot (the black, the wire, the eyeshine), its panels' edges darker, so its contrast lower (0.080 to 0.041); frame and error map read

- 2026-11-17, on top of 510096a: frames: 45 shots. Reason: Facility 2: the deep floors' views kept as the remake's baselines (docs/plan/FACILITY.md F2): every purpose of 7's level 6 (the Utility Halls' floor) and of 4242's level 13 (a deep floor of the halls), the game as it stands; frames looked at

- 2026-11-17, on top of 510096a: look anchors: 45 shots. Reason: Facility 2: the deep floors' views kept as the remake's baselines (docs/plan/FACILITY.md F2): every purpose of 7's level 6 (the Utility Halls' floor) and of 4242's level 13 (a deep floor of the halls), the game as it stands; frames looked at

- 2026-11-17, on top of ed29ff8: frames: 13 shots. Reason: Facility 3, the lamps of the era (docs/plan/FACILITY.md F3): the Habitable Zone's tall bare halls hang enclosed mercury high-bays (a cool white bowl under each reflector) where the tubes hung on rods, the Utility Halls' corridors a vapour-tight jar lamp on the crown (a filament's warm white) where a tube panel was; frames and error maps looked at (the figure behind the glass a little cooler in a high-bay's pool); two blind rounds, the new lamps preferred at 3 of 5 and 2 of 4 cameras, the old tubes where a hall is seen from an office

- 2026-11-17, on top of bb08df3: frames: 24 shots. Reason: F5 (docs/plan/FACILITY.md): the Utility Halls remade, sprayed concrete with haunches and bolts, runs on the crown; seen in their own views, from other floors' openings, and in the glass showcase's tunnel room

- 2026-11-17, on top of bb08df3: frames: 16 shots. Reason: F5: the haunch's photograph mapped round its arc (it was stretched by the normal's projection), its inside corners mitred

- 2026-11-17, on top of a2d5e30: frames: 9 shots. Reason: F6 (docs/plan/FACILITY.md): the Habitable Zone as a column hall, its walls and columns painted two-tone, flared capitals and drop panels, a bare formwork slab; seen in its own views and from neighbouring floors

- 2026-11-17, on top of a2d5e30: look anchors: 7_L5_overgrown_atrium, 7_L6_spawn, 7_L6_storage_hall. Reason: F6: the halls' walls painted (pale grey above a dark band) are lighter than the bare formwork they replace: luminance +0.02-0.03, shadow -0.07; within the STYLE bands (range --look)

- 2026-11-18, on top of e2949cc: frames: 15 shots. Reason: F7: both floors gained railed drops (7 L6 one of water, 4242 L13 one with a floor), whose tiles are walls of the grid: the core props draw anew round them, and the storage hall's view stands elsewhere (the longest open run is shorter); no wall off a drop changes (level_sweep a_drop_changes_no_wall_but_its_own). Looked at: frames and error maps, props moved, the halls' architecture the same

- 2026-11-18, on top of c18e423: frames: 9 shots. look anchors: 9 shots. Reason: F8: 4242's level 13 (depth 10, a floor of the halls) gained a vault: a zone of it became one, so its layout drew anew from there and its purposes with it (a play area and a shrine gone, an overgrown atrium and a party room come; their old goldens are orphans no shot renders). Every view shows another place now, so the frames and their look anchors are set again; the set's median shift within its bands. Looked at: the nine frames, the maintenance view the vault itself

- 2026-11-18, on top of c0f2d57: frames: 9 shots. Reason: F9 (the pit hall): 4242 L13 drew anew round its pit hall (a hall zone became one, by its shape; its make_zone draws moved the floor's stream), so every purpose's view falls elsewhere; frames looked at, nothing broken

- 2026-11-18, on top of c0f2d57: look anchors: 4242_L13_shrine, 4242_L13_empty, 4242_L13_party_room, 4242_L13_overgrown_atrium. Reason: F9 (the pit hall): 4242 L13 drew anew round its pit hall (a hall zone became one, by its shape; its make_zone draws moved the floor's stream), so every purpose's view falls elsewhere; frames looked at, nothing broken

- 2026-11-18, on top of c0f2d57: frames: 10 shots. Reason: F9 (the pit hall): 4242 L13 drew anew round its pit hall, now walled by a hall's seams (their draws moved the floor's stream), so every purpose's view falls elsewhere; play_area and service_tunnels render again; frames looked at, nothing broken

- 2026-11-18, on top of c0f2d57: look anchors: 4242_L13_service_tunnels, 4242_L13_living_quarters, 4242_L13_empty, 4242_L13_overgrown_atrium, 4242_L13_play_area. Reason: F9 (the pit hall): 4242 L13 drew anew round its pit hall, now walled by a hall's seams (their draws moved the floor's stream), so every purpose's view falls elsewhere; play_area and service_tunnels render again; frames looked at, nothing broken

- 2026-11-18, on top of c0f2d57: frames: 7_L5_pool_hall, 7_L5_play_area, 7_L5_overgrown_atrium. Reason: F9: a step between two wall tiles of different heights is closed where either touches open floor (world::arch bulkheads); in these views the void over a lower wall showed (pool_hall's bright wedge, specks); frames looked at

- 2026-11-19, on top of 366763c: frames: tunnel_in_mid, tunnel_open. Reason: The way in (W4): the look into the tunnel on its stairs, and the walkway at the changed door with her note; new frames

- 2026-11-19, on top of 366763c: look anchors: tunnel_in_mid, tunnel_open. Reason: The way in (W4): new frames, their first look anchors

- 2026-11-19, on top of 55ac6d8: frames: tunnel_in_mid. Reason: The way in (W7): the balustrade strip's 54 point lights no longer light the plaza's wet-paint highlights (its glow stays): a few glints by the balustrade gone, the plaza's frame half its cost

- 2026-11-19, on top of da3a045: frames: way_in_mid, 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn. Reason: The Building's windows made real (world::facade): the Well's panels have openings with Soviet windows, glass and photographed rooms behind them, the photograph's own windows taken out, no window behind a gallery door; the stair tower's lit windows real on every floor. Looked at before and after; judged blind in four rounds (tests/review/verdicts.jsonl)

- 2026-11-19, on top of da3a045: frames: way_in_mid, 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn. Reason: The Building's windows made real (world::facade): the Well's panels have openings with Soviet windows, glass and photographed rooms behind them (never the room of the window under it), the photograph's own windows taken out, no window behind a gallery door; the stair tower's lit windows real on every floor. Looked at before and after; judged blind in four rounds (tests/review/verdicts.jsonl)

- 2026-11-23, on top of a9cee03: frames: 49 shots. Reason: the facility run F10-F15 and the merged creatures work, both unblessed until now: the Station's photographed brick and its runs (F11), the bays (F15) and the water and batteries the furniture moved, and the creatures' remade bodies and motion

- 2026-11-23, on top of a9cee03: look anchors: hound_death, glass_death, 4242_L7_office_wing, 4242_L7_service_tunnels. Reason: the Station's photographed brick took the colour out of two of its corridors (F11 (4)), and the creatures' remade bodies sit flatter in their death scenes (the merged creatures work)

- 2026-11-24, on top of bf3d7d3: frames: 4242_L13_empty. Reason: the bays' floors and flights carry light now (what can be walked is lit where it starts, the Building's own rule): a bay sits in this view, its sunken floor and stair one step above the hall's dark

- 2026-11-25, on top of 576c602: frames: 4242_L7_storage_hall, 4242_L7_living_quarters, 7_L6_spawn, 7_L6_empty, 7_L6_storage_hall, 4242_L13_living_quarters. Reason: the rooms' metal furniture and cardboard wear paint and board now (P9: one shared painted-steel canvas tinted per coat, the cabinets' drawer fronts smudged where hands go, corrugated kraft on every box, the exit doors' skins and the high-bays' housings) - the prop surfaces in these views changed and nothing else

- 2026-11-27, on top of 927693d: frames: 18 shots. Reason: the concrete took what the reference batch holds (R2): a second scale of broad mottling, power-trowel passes as bands, aggregate glints where the fines washed out - the floors and walls in these views changed, and nothing else

- 2026-11-27, on top of 98d9b87: frames: 19 shots. Reason: R5's review softened the concrete's new passes (soft ellipses for the metre-scale mottle, plain bands for the trowel) and its painting moved into the build, off the frames' path - the floors in these views changed a little again, the glass frames' ground with them

- 2026-11-27, on top of 93f614a: frames: 4242_L7_spawn, 4242_L13_living_quarters. Reason: the water took what the reference batch holds (R6): drifting murky ripples on the tanks, and on the pool's bottom two crossing layers of caustic nets drifting with the waves above - the water in these views changed and nothing else

- 2026-11-27, on top of 440dbd5: frames: glass_32m, glass_8m, glass_0m. Reason: the streetlamp outside took its bloom (R7, the reference batch): a soft sodium glow round the lens, the mist's scatter and a faint haze ring, additive and fogless - the lamp in these views changed and nothing else

- 2026-11-27, on top of d4b313b: frames: hound_death, death_fall. Reason: the Hound's hair is strands now (R9, the census's rope finding): a strand-level bump - wavering grooves a strand, clumped in locks with pale ridges, flyaways and matted patches - where the skin canvas's blobs were; the hair in these views changed and nothing else

- 2026-11-28, on top of afcabdd: frames: 4242_L7_storage_hall. Reason: Level-local painted-steel materials change batching only; the storage-hall frame and error map were reviewed, with no visible or local artifact

- 2026-11-28, on top of 896bccf: frames: way_in_mid, 4242_L1_spawn, 4242_L1_well, 4242_L3_spawn, 4242_L3_works. Reason: V1, a floor's condition: seed 4242's Well carries its own share of lit windows, washing and the cleaners' marks, and its Works its own lit fittings, gantries and pipes (way_in_mid looks onto level 1 behind the title)

- 2026-11-28, on top of 896bccf: look anchors: 4242_L3_works. Reason: V1: the Works' own share of lit fittings (a darker floor by condition)

- 2026-11-29, on top of 8755f0f: frames: 4242_L3_spawn, 4242_L3_works. Reason: V3, the Works' topworks: seed 4242's machines wear their own heads (tanks, a stack, a dome, a platform, a stencil number), seen as silhouettes above the housings from the walks

- 2026-12-09, on top of a0c9257: frames: way_in_mid, 4242_L1_well, 4242_L2_spawn, 4242_L2_stair_halls, 4242_L3_spawn, 4242_L3_works. Reason: I6-I8 made the Building's light honest (hooded door lamps, their fittings, the void's dark clear colour and its far plane) and I9 made the stair tower's lit windows real stairwell windows: the frames move where those changes show - the lamps' wall wash, floor pools and fittings, the void, way_in_mid's far lit window, and in 4242_L2_spawn the tower's windows. Accepted at the maintainer's word.

- 2026-12-13, on top of 9f483cf: frames: 9 shots. Reason: the fourth pass's photographs: the metalwork's picture (X16), the close-range detail over every photographed kind (X17), the chains' sway (X19) and the cells' older lamps (X20) - each error map verified confined to its change; every look band holds

- 2026-12-13, on top of c18e582: frames: tunnel_in_mid, tunnel_open. Reason: W8: the way in's lens - the set's own grade (a little more contrast, the whites cool) and the phone's sensor grain, mapped into the game's tunnel mode; the look anchor moves with the contrast (colourfulness +3.3), the frame with the grain

- 2026-12-13, on top of c18e582: look anchors: tunnel_open. Reason: W8: the way in's lens - the set's grade raises the contrast (the colourfulness anchor follows the grade)

- 2026-12-13, on top of ef2941a: frames: tunnel_in_mid. Reason: W9: the cars on the road - a car in view at the golden's moment (one localized blob, mean 0.0001), the traffic of the city tunnel now drawn

- 2026-12-14, on top of 4515727: frames: tunnel_note. Reason: W11: the note read where it hangs - a new golden of the lean-in's end, the camera half a metre before her note, its pencil legible; nothing else moved (the shot is new)

- 2026-12-14, on top of 4515727: look anchors: tunnel_note. Reason: W11: the note read's golden gains its look anchor (the lean-in's frame: the paper's pale band and the tiles' - the anchor recorded with the golden it belongs to)

- 2026-12-14, on top of 192f3cb: frames: tunnel_out_morning, tunnel_out_arch. Reason: the way out's two frames (W13, the tunnel_out cutscene): the walkway under the morning coming up, and the arch from inside as the haze thins

- 2026-12-14, on top of 192f3cb: look anchors: tunnel_out_morning, tunnel_out_arch. Reason: the way out's two frames, with the morning's own bands

- 2026-12-15, on top of 780dba8: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the road's traffic remade (W15): both lanes, whole-road cars, the lofted bodies with their lamps' pools - the tunnel's frames carry the new traffic where the old box cars stood

- 2026-12-16, on top of 780dba8: frames: tunnel_out_morning, tunnel_out_arch. Reason: the cars' lofted ring switched to the house's own dpowf (the deterministic pow) — the bodies' sections a hair different, the traffic the same

- 2026-12-17, on top of 197d63e: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars remade again (W16): the Blender-modelled bodies with the kit's colormap paint, the lamp-wash fill, the softer pools and shadows - the tunnel's frames carry them where the lofted cars stood

- 2026-12-17, on top of 197d63e: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars' final material state (W16): the night tint on the kit's colormap paint, the lamp-wash fill's level, the mirrors out, the glows halved

- 2026-12-17, on top of 512a032: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars' per-kind night paints over a neutral flake colormap (W16): the grey-blue sedan, the near-black SUV, the orange taxi with its lit Korean roof sign

- 2026-12-17, on top of e90c6c1c: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars' triage round (W17): the rounded bumper and tail, the shutline creases, the wheel wells above the road, the widths tuned, the lamps and glows dimmed off the clip, the wheels' rims lifted to visibility

- 2026-12-20, on top of 4b0e4b3e: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars' wheels at their corners (W19): the bake's matrix_world applied - the fatal fault the all-sides assessment found, fixed by the workflow it taught; the wheels housed in their cut arches, the rims and spokes drawn

- 2026-12-20, on top of 01db082b: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars remade from the open models (W21): the Kia K5 sedan and the Kia Sportage SUV at their full detail, the parts by the model's own materials, the wheels transplanted to the K5 - the tunnel's frames carry them

- 2026-12-20, on top of 3fa7ce49: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars' facing and lamps righted (W22): the K5's nose sign fixed (its rear lamps at its -y, the nose at +y - it ran backward), the tail lamps at the model's own housings proud of the body's tail face, the paint a flat even tint

- 2026-12-23, on top of 7811a0cf: frames: 9 shots. Reason: the props that keep the way open (the vending machine, the plant zones): a sealing tile is no longer taken, so what stood after them moved with the draw - on 4242's L7 the one behind the glass found another window (its frames a new scene, within the style's bands), and the zone views of 4242 L7 and 7 L6 show the moved props

- 2026-12-23, on top of 7811a0cf: look anchors: glass_32m, glass_8m, glass_0m, glass_in, glass_death. Reason: the one behind the glass on 4242's L7 found another window (the way kept open moved the props after it): its five frames are a new scene, its look anchors with them, within the style's bands

- 2026-12-23, on top of c1f14efe: frames: 29 shots. Reason: Entities: the creatures' bodies rebuilt with more procedural detail (the entity-visual-upgrades patch: the Corner's nightshirt gathered, striped and worn at the hem, the Glass's hood and rubberised coat creased with a placket and seams, the Hound's scars, calluses and more-wasted trailing leg, the Reader's knit creases, horn buttons and broken page type, the Smiler's ragged rictus and deeper crust, the Watcher's linen weave and selvedge; bodies.bin was rebuilt whole with Blender 5.2.1, so the anomalies' and the seated man's frames moved by the rebuild's drift alone); frames and error maps looked at, the set's median look shift within bands

- 2026-12-23, on top of c1f14efe: look anchors: corner_death. Reason: the Corner's death close-up: its skin material is the new, less glossy one (with_skin, lower specular and shininess), so the frame's contrast fell 0.021 (0.251 to 0.230); the rest of the set's look anchors held

- 2026-12-25, on top of 44aefee0: frames: 77 shots. Reason: renderer replaced: engine::gfx deferred single-sample legacy-compatible pipeline (light caps 1024/96, per-draw 96-light list in forward) replaces the old 4x MSAA forward uber-shader; differences are subpixel edge aliasing only, look bands within range

- 2026-12-25, on top of 44aefee0: frames: 77 shots. Reason: renderer replaced: engine::gfx deferred single-sample legacy-compatible pipeline with an FXAA edge resolve in the composite pass (replaces old 4x MSAA forward uber-shader); differences are subpixel edge AA only, look bands within range

- 2026-12-25, on top of 2cf86d1d: frames: 77 shots. Reason: legacy renderer upgraded: energy-normalized GGX specular, ambient specular sheen, texture-luminance micro relief (geometric normal kept for light map and corner shading), SSAO on indirect light, longer screen-space reflections on glossy surfaces and pool water, anisotropic filtering, glazed ceramic pool tile and Phong pool water; all look anchors and the set median hold

- 2026-12-26, on top of b99c162c: frames: 32 shots. Reason: materials pass: the rooms' 40 surfaces (drywall, paint, concrete, brick, tile, floors, ceilings) are now CC0 photographs with procedural work over them, graded to the old painted surfaces' mean colours; detail and shadows move a little

- 2026-12-26, on top of b99c162c: frames: 15 shots. Reason: materials pass stage 1 follow-up: the 40 room surface JPEGs are written 4:2:0 (half the chroma blocks at level-build decode, files 15-20% smaller); tile, brick, carpet and drywall checked indistinguishable at 1:1 against 4:4:4; the 15 frames differ only in sub-level chroma

- 2026-12-26, on top of 5616dc5f: frames: corridor_door, corridor_in, corridor_mouth. look anchors: corridor_door, corridor_in, corridor_mouth. Reason: W23: the way in's corridor behind the Jahamun door (docs/plan/WAY_IN.md): its shut door and plate seen from inside, its first lane with the plant, the Building through its mouth. New frames, re-accepted after the floor's tint and the plant's ends.

- 2026-12-26, on top of 22e72cc0: frames: 51 shots. Reason: materials remake stage 2: the lobby carpet and acoustic ceiling tiles are prebuilt photograph-and-procedural images and every room wallpaper lays the photographic woodchip paper under its paint, all graded to the old canvases' mean colours; frames on room floors move where those surfaces show

- 2026-12-26, on top of 2f295126: frames: 51 shots. Reason: materials remake stage 3: the shared painted steel, work wood and murky tank water are prebuilt photograph-and-procedural images and the Building's steel is the ambientCG Metal016 photograph, all graded to the old canvases' mean colours; the remaining frames re-accept the wallpaper paper wear already in HEAD (swept in with stage 2's tree), whose goldens had not been re-recorded

- 2026-12-26, on top of 2f295126: frames: 4242_L7_spawn, 4242_L13_living_quarters. Reason: materials remake stage 4: the pool room's tiled bottom, side walls and curb are photo-faced tiles on the old 4 x 4 grids (ambientCG Tiles132B and Tiles141) and the shared corrugated cardboard is a photograph (Cardboard004) under its flute ribs, tape ghost and grime; only the two pool-side views change, along the pool's rim (the water hides the bottom and walls)

- 2026-12-26, on top of 3e20658d: frames: tunnel_in_mid, tunnel_open, tunnel_out_morning, tunnel_out_arch. Reason: the cars turned about (W24): every model drove tail first - the import's NOSE sign put the nose at +z; the three .bin files regenerated through the pipeline as the shipped ones turned 180 degrees about up, their normals turned with them (the export had left them in Blender's frame), so the frames carry the cars facing their travel - W22's headlamp bars on the noses, the red at the tails - and the rear plate faces the tail; only the cars' pixels move (the other 73 frames ok, the set's look within bands)
- 2026-12-26, on top of 3e20658d: frames: way_in_mid, shaft_eyes, 4242_L1_spawn, 4242_L1_well, 4242_L2_spawn, 4242_L3_works. Reason: the doors' surfaces remade from photographs (materials remake stage 5): red oak exit door, warm grey frame, grey enamel steel doors, shelter door, lift panels and frame, interior door, sign housing and closer; each keeps its old canvas's mean colour so only door pixels moved

- 2026-12-27, on top of b25df84b: frames: 65 shots. Reason: rooms: the wear's second look: the dirty and ruined albedos keep three quarters and 65% of the old darkening (at half and 40% the deep floors read renovated) under a film of years, and the Lobby's paper is dingy all over; the frames on room surfaces move (docs/research/playtests/visual/2026-12-26-rooms-wear.md)

- 2026-12-27, on top of b25df84b: look anchors: 4242_L13_maintenance. Reason: rooms: the wear's second look: the maintenance hall's dirty concrete keeps three quarters of the old darkening under the film of years (its shadows 0.706 to 0.644), the intended dinginess of a long-empty place (docs/research/playtests/visual/2026-12-26-rooms-wear.md)


- 2026-12-27, on top of adf1f993: frames: shaft_eyes. Reason: rooms: the wear's second look and the doors' painted surfaces (materials remake stage 5) together in one frame: recorded on main with both, since each was accepted with the other absent

- 2026-12-27, on top of 84de3632: frames: 4242_L7_storage_hall. Reason: materials remake stage 6 on the rooms' wear (84de3632): the open blast door's frame and leaf at the far end of the storage hall (4242's level 7) carry their remade surfaces under the wear's aging; the diff is confined to the doorway (bbox 229,145-246,163, 182 px, max 7 levels)

- 2026-12-27, on top of c341610a: frames: 4242_L7_service_tunnels. Reason: materials remake stage 7: the board barricade closing the doorway at the end of the service tunnel (x 198-281, y 113-191, mean 0.0022, p99 0.113, max 10 levels): the remade board, stud and plywood surfaces now carry their grain

- 2026-12-27, on top of 6114e5fe: frames: 4242_L7_storage_hall, 4242_L7_service_tunnels, 4242_L7_living_quarters, 7_L6_spawn, 7_L6_storage_hall, 4242_L13_service_tunnels. Reason: materials remake stage 8: the facility's runs remade from ambientCG materials (Metal037 duct faces, Metal039 tray strands, Metal031 station enamel) under the old canvases' marks; the diffs sit on the ducts, trays and enamel boxes (max 6-12 levels, mean 0.0004-0.0035, p99 0.078-0.146)

- 2026-12-27, on top of 71f79fb8: frames: 80 shots. look anchors: 80 shots. Reason: the surfaces' tint (world::arch::surface_tint: each floor, ceiling and wall piece a little its own tone, a slow noise over 5 m, so a photographed surface's wear does not come round in rows) and the textures made to meet themselves at their edges (assets/src/textures/wear.py: room_photo blended periodic, the carpet tiles' seam centred on the boundary, a run of joint in one tone; build.py: formwork's and factory's lines centred) - the sweep of every golden for the picture's fault tiled and seamed (triage-shot) found the carpet's stains in rows, the concrete's edge band, the grout in two tones; crates/game/tests/surface_seams.rs holds every repeated surface to it
