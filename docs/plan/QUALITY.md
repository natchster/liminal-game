# Quality scorecard

A grade for each subsystem and content family, the evidence behind it, and
what is open. The evidence behind each grade and what is open are each in
their own file under [`quality/`](quality/) (a session edits its
subsystem's file, never another's: `docs/plan/CONCURRENCY.md`, C2); the
drift sweep rewrites the *Latest sweep* and the ledger's passes, and a
grade moves only with an entry under *History* saying why. The ledger of
individual content is [`content/`](content/); the tooling that produces
the evidence is in [`TOOLING_ROADMAP.md`](TOOLING_ROADMAP.md).

Grades: **A** held by gates and confirmed by people · **B** held by gates,
not yet confirmed by people · **C** partly covered · **D** not covered.

Last updated: 2026-12-05. The *Latest sweep* section is written by
`cargo xtask drift`; the grades and the rest are written by people.

## Latest sweep

<!-- drift:begin -->
Last sweep: 2026-11-29.

| Gate | Result |
|---|---|
| Check steps | ok    fmt         1.4 s; ok    trust       0.1 s; ok    clippy      1.0 s; ok    test      179.7 s  688 passed, 17 ignored, 14 at once; ok    shots      52.5 s; ok    range      39.7 s; ok    bench      77.6 s |
| Tests | every test file passes (the check's 688 tests, 17 ignored; the sweep's own file count read none this run); placer smoke tests pass |
| Golden frames | 74 of 74 match |
| Expressive range | energy distance 0.0119, p = 1.000; seed archive: 22/36 cells, most crowded 9% |
| Performance | within budget, no step in the history |
| Largest files | `crates/game/src/level/archgen.rs` 2394 (100% of the cap), `crates/game/src/visuals/textures.rs` 2322 (97% of the cap), `crates/backrooms/src/main.rs` 2124 (88% of the cap), `crates/engine/src/audio.rs` 2118 (88% of the cap), `crates/game/src/ui/hud.rs` 2044 (85% of the cap) |
| Content failing a check | none |
| Regressions people caught that no gate did | 0 (see *Caught by people*) |
<!-- drift:end -->

## Subsystems

| Subsystem | Grade | Evidence and open issues |
|---|---|---|
| Level generation | B | [`quality/level-generation.md`](quality/level-generation.md) |
| Rendering and look | B | [`quality/rendering-and-look.md`](quality/rendering-and-look.md) |
| Creatures | B | [`quality/creatures.md`](quality/creatures.md) |
| Pacing | B | [`quality/pacing.md`](quality/pacing.md) |
| Sound | B | [`quality/sound.md`](quality/sound.md) |
| Voices | C | [`quality/voices.md`](quality/voices.md) |
| Canon | C | [`quality/canon.md`](quality/canon.md) |
| Story and wayfinding | B | [`quality/story-and-wayfinding.md`](quality/story-and-wayfinding.md) |
| UI and controls | B | [`quality/ui-and-controls.md`](quality/ui-and-controls.md) |
| Cutscenes | C | [`quality/cutscenes.md`](quality/cutscenes.md) |
| Code health | B | [`quality/code-health.md`](quality/code-health.md) |
| Determinism | B | [`quality/determinism.md`](quality/determinism.md) |
| Performance | B | [`quality/performance.md`](quality/performance.md) |
| Assets | B | [`quality/assets.md`](quality/assets.md) |
| Reviewers | C | [`quality/reviewers.md`](quality/reviewers.md) |
| The Building (levels 1–3) | B | [`quality/the-building.md`](quality/the-building.md) |

## Caught by people

A regression a person caught that no gate did, and the gate that catches it
now (the steering loop's count, read by `cargo xtask drift`).

| Date | What was caught | The gate now |
|---|---|---|

## History

- 2026-11-13 — The visual playtest (grade B), a flight's steps showing through its parapet (F8). The tool's own
  faults were found and fixed along the way: a far edge taken for a gap,
  flicker blind in this game's dark, the tour standing the robot
  vacuum's body (two findings withdrawn), the rooms' stands 1.3 m short of
  every wall, a hole in a far slab unseen. Open: the lamp posts walked
  through, the metalwork flat, the photographs at inside corners
  (`MILESTONES.md` 15–17), and five questions for a person (`PLAYTEST.md`).
- 2026-11-10 — Code review 4b: two of what milestone 13 left open. Held,
  the wheel's strain had been all under 1.2 kHz (a 700 Hz creak, the
  bolts' thud), so beside the cell's lamp it could be seen and not heard;
  now each pull against your hold is heard over the hum too, the spokes
  slipping and gripping in your hands, a creak of steel under load at 1.9
  and 2.9 kHz (+16.4 to +16.9 dB in the band, +0.9 to +2.2 without it),
  oscillators only. The ballast's hum chose its lamp by the floor plan, so
  on the Building a lamp of the walk over or under you stood nearest at a
  sixth of the walks' tiles (460 of 2,786 on twelve floors) and set the
  hum at full strength at one in twenty; it sits at the nearest lit lamp
  of your own storey now. The rooms (one floor) unchanged, the loudness
  scenarios the same to the tenth.
- 2026-11-10 — Code review 4 (`fa45f64..ca6ca87`): the grades stay. The
  light map's floors were blended with the void by its linear filter:
  within a texel of a walk's end a mass's face over the void darkened in
  a thin streak from the walk's floor down to the lowest storey (a
  hairline through the Stair Halls' granite, seen from a walk 6.7 m off),
  and the feet of doors, jambs, balusters and steps beside a gap read a
  floor below their own. On the Building the map's B now says which
  places have a floor and the floor is A over B, and a thing that takes
  wear by use stands on its own floor: preferred blind 12 to 0, 1 tie.
  What knocked at your cell and went unanswered kept its knocks' gains,
  and with them their voices in the audio graph for the rest of the run;
  let go now, held by a count of the graph. The light map made its floors
  anew at each of a fog pass's 18–32 rebuilds (0.37–0.39 ms each); made
  once a level now (0.15 ms). The rap is one table both knocks read, the
  same samples.
- 2026-11-09 — What the cell's prompts give away (`MILESTONES.md` 13):
  the Building stays at B. Answered, the hold had shown a second before
  the wheel turned, and what knocked went without a sound, so the screen
  told what the place did not. The hold now shows from the wheel's first
  pull, which moves the wheel through its play (0.4 s) before it turns
  the screw, so a press a reaction after it holds the wheel before the
  door begins to open; and however it goes it is heard going (its hold
  slipping from the wheel, then something wet drawn off the door, four
  breaths), the door to open coming back only once it has gone.
  Knocking, it goes only once its last knock has rung out, its knock to
  be answered until then; answered, it knocks no more. Its going carries
  above the cell's own lamp's hum (+22 to +24 dB in the band), from the
  visit's own stream, no per-frame draw added; so does its knocking now
  (+19.4 dB, a knuckle's click and the leaf's ring, where it had been
  +6.4 to +9.6). Two `lore-keeper` looks: the going was first steps going
  away (against the canon, nothing walks the Building, and the same as a
  resident's steps), and its raps rang on after an answer and its knock
  went from the screen before it was heard going; all remade.
- 2026-11-09 — A knock heard by a lamp (`MILESTONES.md` 12): the Building
  stays at B. Within a few metres of a lit lamp the ballast's hum is the
  bed (−35 dB against −43 dB away from the lamps, nearly all of it under
  1.2 kHz), and the knock and someone at the door had been made in its
  band: beside a lamp your raps, the red door's raps back and the steps
  behind a door were not heard, and the thing pushed out, plain above
  1.2 kHz, was measured over the whole mix, where the hum's lines outweigh
  it. A rap now has the knuckle's click and the leaf's ring and a step its
  heel above the hum, with no draw added; the listen test knocks beside a
  lamp on three floors and measures in the band where a knock is heard.
  The second sound lost under the lamps (the one in the corner's hum was
  the first, E10): `add-sound` and the audio rules now say so.
- 2026-11-09 — Code review 3, its second commit: floor occlusion from the
  floor under a surface. It had darkened every wall by its height over
  y = 0, so on the Building's storeys under 0 (they run from about −18 m
  to +21 m) every face that does not face up lost 45% of its indirect
  light, above 0.45 m no wall foot darkened, and a pool's walls were dark
  throughout. The light map's alpha now holds each place's floor (the
  Building's, a flight's along its run, a pool's), read from the sample
  the shader already takes: no texture read. Preferred blind 9 to 0 with
  1 tie (the pool, seen through its water).
- 2026-11-09 — Code review 3 (`a443d89..fa45f64`), its first commit: the
  grades stay. Two audio tests had tested nothing since `2b6e022` (the
  silent clock renders nothing, so no panic in the render could fail them):
  `audio_smoke.rs` and `ambient.rs` render the game's whole graph offline
  now, and fail with a panic put in `Engine::fill`. The windowed game with
  no output device had no clock (its time stood at 0, what it was sent piled
  up): it runs on the silent clock, which queues nothing it is sent and
  whose thread ends with its context. The relight's leftovers are gone (its
  debug rows and always-0 tallies, its tables, milestone flags never set,
  the screen glow no code turned on). The bench's hum walks no sight line
  beyond the 3 m it is heard in; a small thing's contact shadow goes with
  it past its draw distance (it was left on the floor); the Works' pipes
  and elbows are 8-sided (their floors 36% and 31% fewer triangles) and the
  rooms' furniture shares its geometry, so the instancing takes it together.
- 2026-11-09 — The Building's small faults (`MILESTONES.md` 11): it stays
  at B. What the blind reviews of the second pass found on both sides
  alike is mended at its cause: the Works' pipes run as pipes, the Stair
  Halls' lamps are lanterns and no two stand in one place, the flights have
  soffits, and the rooms off the walks have a ceiling, a bench and furniture
  that read as real, no seam down their corners and less light than their
  walks. Preferred blind 20 to 0 with 1 tie; the first lining of the Well's
  rooms lost 3 to 0 (it took their windows) and was reworked. No draw moved.
  Found on the way: the floor occlusion measured from y = 0 on floors that
  are not there.
- 2026-11-09 — The props made real (`PROPS.md` P0–P7, `MILESTONES.md` 7–9):
  they stay at C. Of 652 kinds the census framed, every cartoon one is now
  modelled whole from a real one (P1–P3, batches `r01`–`r18` and
  `t01`–`t22`, each keeping its draws call for call and preferred blind to
  its old self), barricades
  close real openings (P5), six kinds of prop can be used (P6), every prop
  wears by use (P4), small things sit in contact shadows and the small
  faults the reviewers found are mended (M8), and what still burns is canon
  (P7). Held by the reference levels (every placer's objects), the material
  and asset lints, `tests/barricades.rs`, `tests/usable.rs`,
  `tests/prop_wear.rs` and `tests/flames.rs`; their look by blind reviews,
  not gates, and by no person yet. Found on the way: a material shared
  between props and levels carried one prop's wear to the next level (code
  review 2); the candles on the bench burnt on the Lobby, in the spotless
  Showroom and in the Borrowed House, whose rule is light, said what they
  do on the screen, and at a nerve near its end set its heartbeat beating
  every frame; a haunted floor's candles were lit again from the lamp's
  battery, with a narrator's lines (P7).
- 2026-11-09 — The Building's second pass (Megastructure G1–G8,
  `MILESTONES.md` 1–6): it stays at B. Its floors and its self-assembly
  half as long, every navigation band held; every dead end holding
  something; rooms off the walks; a knock at a resident's door that
  answers, or brings the siren; what knocks at your cell a choice; the
  figure across the void a person. Held by `tests/building_floors.rs`,
  `tests/knock.rs`, `tests/assembly.rs`, `tests/pacing.rs` and
  `tests/presences.rs`; blind reviews preferred the low booths, the rooms
  and the person. Found on the way: the doubled booths closing the Stair
  Halls' void (now a storey over their walk), a dead end holding nothing on
  14 of 72 floors, a room's front no body met and rooms that moved every
  later draw of the dressing (review 1), a knock drowned by a cell's lamp
  (`MILESTONES.md` 12), and in the canon her second page's knocking that
  no longer goes on (the G8 `lore-keeper` round). No person yet.
- 2026-10-31 — Her marks and what is put away (`SECRETS.md`, S0–S4). Her
  trail is now in her own hand and in seven kinds (fewer sheets deeper
  down), the guide arrows and the notes' glow and wall clue are gone, and
  a cry is answered by the place (the lights, wet footprints, the door's
  call). Off the way, two to four places a floor hold something put away;
  thirteen things change you a little for the rest of the run and nothing
  says how. Held by `tests/secrets.rs`, `tests/story.rs` and the player's
  tests; two blind reviews of the places, one of the marks; two
  `lore-keeper` rounds. Found on the way: her marks nudged off their walls
  by `settle_placement`; the ceiling's tile grid read along the wrong axis
  (the lifted tile sat across two tiles); a radiator inside the Building's
  mass; a hung cap laid flat by Euler order; pale mushrooms deeper than a
  chase could be outrun (`chase_cap`); a felt cue that was the Watcher's
  own tell; and a full check's playthrough that was never seeded (a
  timeout at run 101, level 14, that no rerun repeated).
- 2026-10-30 — The vending machine (`VENDING.md`, V0–V5): C to B. Its
  rules are built and each held by a test that fails with the rule broken
  (it keeps its rhythm, goes dark when something comes, reads your eyes,
  gives a coin for nothing and nothing for a coin, sells a silence round
  it, is rocked loose and falls, fills in its dark, and something is
  inside the dead ones); its sound by a listen test; where it stands by
  two tests (offices, halls and the Poolrooms, never a zone left bare;
  none on the Lobby or the anomaly floors); its canon through three
  `lore-keeper` rounds, what each found fixed (the silence was floor-wide;
  it stood in the Showroom, the Borrowed House and bare Lobby zones; its
  almond water had a label the floors' bottles do not; a dead one could be
  set off through its wall; the warning label had been edited to fit the
  game). No person yet.
- 2026-10-29 — Leaning walls (`ROOMS.md` R4): now and then a straight
  partition with a free end leans 2–10° about its corner, inside its wall
  tiles, on a salted stream of its own; a staircase of boxes inside the
  drawn wall stands in for it in the solids, so collision, sight, sound and
  the light map are unchanged in kind, and `settle_props` hangs things on
  its face, turned. A blind review found one bug on the way (a probe along
  a leaning run grazed its side, slid a lamp 3 m and lost a corner's pinned
  fill; `tests/leaning.rs` now fails on any prop inside a leaning wall);
  after it, ties on every frame.
- 2026-10-29 — The rooms up close (`ROOMS.md`, R1–R6): a person's field
  of view (wide screens had stretched the walls like a wide-angle lens),
  corners that darken where walls meet, photographed details over every
  painted surface but brick and tile, and a drop ceiling of real 0.6 m
  tiles with its fittings in the grid, each preferred blind by two
  reviewers. Found on the way: the rooms' surface painters still drew on
  the per-frame stream (a hole E10's fix left; held by a test now); a
  floor laid in world space from the tiles' centres ran its saw-cut down
  every corridor; walls that bow a few millimetres show nothing under
  these rooms' mostly ambient light.

- 2026-10-29 — The creatures redesigned from scratch (`ENTITIES.md`,
  E1–E10): five rules on one brain, fairness as invariants, what they
  learn, beatable by a bot that plays the counters, on MakeHuman bodies;
  judged blind against the old ones: the Smiler and the Hound
  preferred, the Watcher only at a distance. Found on the way: a fix the
  code review proposed (paint the creatures' textures at start-up) left a
  level's frames hanging on what the thread built before; every texture
  now paints from a stream of its own, held by a test that fails without
  it. The Watcher's poses each put its face on another part of the cloth,
  so its face was kept fine and stained in one pose only. And the one in
  the corner had never been heard: each note of its hum a pluck under the
  lamps' hum, its listening test passing on the heartbeat the director
  played while its rest counted as a search; held now, and measured in
  its own band.

- 2026-10-28 — The Building's surfaces made from photographs of Soviet-era
  places (Megastructure B9), all CC0, judged blind against the canvas
  surfaces: the Well and the Stair Halls won at once, the Works only after
  two rounds lost (cast-iron plates, then whitewash). Found on the way: two
  tests set the run seed before `start_new_game` drew a new one, so they
  measured random floors (`presences.rs`, `assembly.rs`); the level sweep's
  unreachable battery on a Works floor (open).

- 2026-10-27 — The Building added at B (Megastructure B0–B8,
  `MEGASTRUCTURE.md`): three floors of a megastructure above the rooms,
  held by gates, not yet by people. Found on the way: a lintel that stopped
  a body below y = 0 in every cell's doorway (the level sweep), the door's
  call sounding from y = 0 on every floor, a listening claim that held on
  three floors by luck (57% over eight), the fog's texture drawing from the
  per-frame stream at a floor's start (every golden after level 1 moved),
  and the Works' machine housings drawn as 150 m towers while the solids
  stopped at their tops (found when a figure placed on one could not be
  seen).

- 2026-10-25 — first scorecard, written with the tooling milestones M1–M6.
- 2026-10-26 — Story and wayfinding added at B (gameplay milestones G1–G7,
  `GAMEPLAY.md`): held by `tests/story.rs` and the door's listening test,
  not yet by people. Canon stays C: one review of new text, none of the old.
  Found by the new gates on the way: a level built differently after a
  note was read (G1), small props missing from every headless view but the
  first (G3), an almond buried in a maze wall (G3).
- 2026-10-27 — UI and controls added at B (milestones U1–U7, `UI.md`):
  held by gates, not yet by people. Found on the way: the run stuttered at
  zero stamina (three frames of running every 0.9 s), key repeat strobed
  the flashlight, a focus loss reported the lost pointer twice, the
  title's shade covered every golden for one check, and the always-on
  HUD had lifted every view's measured luminance by about 0.01 (the STYLE
  floors were re-measured).
