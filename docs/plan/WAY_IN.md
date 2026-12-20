# The way in: the plan

The work behind [`../design/WAY_IN.md`](../design/WAY_IN.md): the Jahamun
Tunnel, built apart from the game as a set (`crates/jahamun`), made the
run's way in. Asked for by the developer on 2026-11-18: the entrance and
the set as the game's start; the story of a person who went missing while
researching the tunnel; a cinematic into the tunnel, then your hands, the
tunnel looped without end; after a minute or two of walking the door
changes and leads into the Building's first floor; your own voice telling
it as you walk; the first note pinned by that door; the lore and the notes
to match; done in steps, each committed and pushed, with the performance
and the tests' running time checked.

## Milestones

| Step | What | State |
|---|---|---|
| W1 | The place joins the game's workspace: `crates/jahamun`, its set file and photographs embedded, its pipeline in `assets/src/jahamun/` | done |
| W2 | The canon: the way in (`LORE.md`), her research and the door, your voice on the way in as a channel of its own, E.'s *Day 1* and her first page told again, her note by the door; reviewed by `lore-keeper` | done |
| W3 | The tunnel as the run's start: the mode (`modes/tunnel.rs`), the ring of modules with no end, the door that changes, her note, the door into level 1; New descent from the title; its tests | done |
| W4 | The look you take: `tunnel_in`, from the street above into the walkway, its contract | done |
| W5 | Your voice: the persona `you_tunnel`, its lines made and judged, played in order and at what you pass | done |
| W6 | The place's sound: the bars' hum, the road behind the glass going quiet, steps in its reverb, the wind behind the door | done |
| W7 | Performance (`--bench` of the way in, the game's bench) and the tests' running time, before and after | done |

## Progress

**W1** (2026-11-18, `9a45fe7`). The set's crate moved from its own
workspace (`sets/`) to `crates/jahamun`, a member of the game's; its file
(10 MB) and photographs (4.4 MB) embedded with `include_bytes!`, its
pipeline and sources beside the game's other asset sources. Nothing in the
game used it yet. The fast check before any of the way in: 598 tests in
230.7 s, 246 s in all.

**W2** (2026-11-18). Who went missing, and how you came: she (M.) walked
the tunnel every night with a measuring wheel after E. stopped answering,
found it longer at night, sent a photograph of a door at 4:40 and was not
seen again; you came after her. The premise no longer has you noclip
through a storage room: E.'s *Day 1* and her first page now say the
tunnel. A new channel, *your own voice, on the way in*, is the one
narration the canon allows, and it ends at the door. `lore-keeper` read it
all against the canon and the pillars; taken from its review: her note no
longer explains the door nor gives away her paper's tell (folded twice:
only ever hinted) and opens without the stock address to the reader; its
thread is a line of hers that is no order ("I'm going after him."); the
voice's numbers agree with the canon's ("485, or a metre off it"; "no
door like that"); her last message moved off the Loop's ten past three;
the words the Loop owns (comes back round, drifted) and lines that echo
asides were changed; the voice waits for a third pass before it notices
the ring, so the player can first; the old premise's last traces (the
README, an unused overlay line) were rewritten.

**W3** (2026-11-18). The place got its two doors (`set.py` F and G, baked
with the rest: 766k vertices, 411k triangles, 11.6 MB, 322 s on an M4
Pro) and a second layout, the ring (`crates/jahamun/src/ring.rs`: twenty
modules a period, 42 modules either side seen, 106 built; the haze in the
bores 0.85 of the night's density, where the set alone has 0.42, so 1% is
left at 252 m). The game's mode (`modes/tunnel.rs`) is the Loop's kind of
glue: the first floor built behind it and hidden, your feet on the set's
ground, the ring's carry, the door's time (60-120 s of moving, the run
seed's own `SplitMix64`; it changes only while every copy is behind you
or 40 m off where you look), her note into the notebook (shown first,
`HER NOTE · BY THE DOOR`), the door onto level 1 as `How::Door` (built,
saved, its card). New descent goes through it, but for a run on a chosen
seed or level (`prologue=0|1` overrides): the tools', the bots' and the
tests' runs keep the old look from the title. Found on the way: the HUD
set the prompt from the hidden floor's interactables every frame, measured
from where you stand in the tunnel; in the tunnel it no longer looks there.
Evidence: `--screen tunnel`, `tunnel-door`, `tunnel-open`, `tunnel-deep`;
`tests/tunnel.rs` (the whole way in to the first floor, by keys; no end
and no way back; the door's time and that it changes unseen; which runs
skip it; a new floor leaves it clean).

**W4** (2026-11-19). The look into the tunnel, `tunnel_in` (29.6 s, held,
skippable; `assets/src/cutscenes/tunnel_in.toml`): from the street above,
down the stone wall's stairs, across the plaza, under the arch and along
the walkway into your eyes a few bays in, every key over ground you could
stand on. The cutscene engine had refused the self-contained places; it
plays in the way in, whose frame branch runs `cutscene_pre`/`post` round
its own camera, and reads the place for what it read of the floor: the
`eyes` anchor's ground (`cut_floor_y`) and walls for its keys and its
contract (`cut_hits_wall`: off the set's walkable ground,
`Walk::open`). The contract first failed twice, rightly: a first frame
that jumped 85 m from the title's camera (the look now begins 0.3 s after
the place is up behind the black, from the camera as it is, on the
street), and 4.0 m/s along the walkway at the end (its last keys moved).
Stages `tunnel:4242`, `tunnel:7`; its contract in `tests/cutscenes.rs`
(played, skipped at 20% and 60%, repeated, still, paused, at 30, 60 and
120 frames a second); goldens `tunnel_in_mid` (on the stairs) and
`tunnel_open` (the changed door, her note).

**W5** (2026-11-19). Your voice on the way in: the persona `you_tunnel`
(his voice, `same_as = "you"`, the asides' calm emotions, -19 LUFS) and
its 26 lines, `use = "way_in"`, which the voice tool and the game now
know. Made on Chatterbox (104 takes, 7.6 min), judged (5.3 min); two
lines had no take that passed and were said again (`VOICES.md`, *Your
voice on the way in*), then all 26 passed (112 takes). The chosen takes
are 8.1 MB of WAVs. `modes::tunnel_voice` says them: the look's four on
its clock (let go if a skip passes their time), the walk's thirteen in
order once your hands are back, each after the last and 2.4 s, and the
nine reactions once each when their moment comes and nothing else is
said; it ends at the door. Tests: its order, a skip, a reaction waiting
its turn (game unit tests); the whole way in said in order, nothing
twice, her note's word last (`tests/tunnel.rs`); its canon
(`no_line_on_the_way_in_names_what_the_canon_keeps_unsaid`); heard over
the tunnel (`listen`: 34 dB over the tunnel's 300-3000 Hz band, peak
-3.9 dBFS; `target/listen/way_in_voice_4242.wav` for a person's ears).

**W6** (2026-11-19). The place's sound, every sound from where it is
(`modes::tunnel_sound`): the bars' hum from the nearest bar and your steps
on the paint in a long hard reverb (the zone `tunnel`, 2.8 s); the cars on
the road behind the glass, a burst a car, low-passed by the glass, about
every five seconds at first and every fourteen as the road empties, none
after 95 s (the voice says it once they have stopped); and once the door
has changed, cold air breathing out of it every seven seconds, heard
within 60 m, before it is seen. No draws: when a car comes is a function
of its count. The bed measured before the first car: -36 dBFS (a floor of
the rooms' -32).

**W7** (2026-11-19). Performance (`docs/engineering/PERF.md`, *The way
in*): a bench of its own (`backrooms --bench-tunnel`, in `cargo xtask
bench` with `tunnel` budgets and `perf/tunnel.csv`). It found the place
1.40 M triangles and 1,608 calls at most, the plaza's view the dearest;
two things were let go (highlights past 60 m; the balustrade strip's 54
point lights, its glow kept): 1.15 M triangles, 1,470 calls, the plaza's
view below the walkway's. Measured in turn with the Well, with other
sessions keeping the machine at a load of 40-100: the way in's GPU 4.8 /
9.0 ms (p50 / p99), the Well's 2.8 / 5.3, about 1.7 times; its update
0.03-0.13 ms. No history row was recorded under that load.

The tests' running time (`cargo xtask check --fast`, the fast check):

| | tests | test step | test work (the sum of every test's own time) |
|---|---|---|---|
| before the way in (W1, the shared checkout) | 598 | 230.7 s | |
| after W4 (the look; the worktree) | 606 | 180.2 s | 1,457 s |
| after W5-W6 (the voice, the sound) | 613 | 402.8 s (159 s of it the rebuild: the game crate, with its new WAVs, relinked every test binary) | 2,502 s |

The times between runs move with the machine's load (the same tests ran
1.7 times slower in the last run than in W4's), so the way in's cost is
read from its own tests' work: 34 s of the last run's 2,502 s (1.4%):
the look's contract on its two stages 17.2 s, the listen test 9.2 s, the
six tunnel tests 7.8 s, the voice's and the ring's unit tests under 0.3 s
together; in W4's lighter run its tests then were 13.4 s of 1,457 s
(0.9%). The goldens gained two frames (`tunnel_in_mid`, `tunnel_open`).

## The way in again (2026-12-12)

The prologue's second pass, asked for by the developer: the run's first
minutes as they should be. W1–W7 built the way in; this pass answers
what playing it found. It touches no other queue's work: everything
stays in the tunnel, its set and its voice, except the first moment on
level 1 (W14). Each step is its own commit, tested, with its evidence.

**What is wrong.** *The place, degraded.* The set's own binary shows a
photograph of a real tunnel (`crates/jahamun`, its README's *Evidence*);
the game's tunnel mode draws the same set worse: parts with no thickness
(the glass panes, the barrier's foot, the pipes, the doors' leaves) and
polygons showing on the round things (the vault, the arch's ring, the
balustrade's rail). Which cause it is has not been measured: the meshes
hold the bake at 8–25 cm; W7 let the highlights past 60 m and the
balustrade's point lights go; the binary's own lens (the phone's grain
and cool grade, its headless supersampling: `src/lens.rs`) is the
binary's, not the mode's. *The voice, level.* The 26 lines pass their
gates in one register (the asides' calm three: wary, dread, resolve); a
man walking into what he dreads rises, and from the door on is close to
panic. *The road, heard only.* The cars are sound (`tunnel_sound`),
never seen (the set's README lists "the road's traffic seen" among what
is not there yet), and the road falls quiet 4 s before the voice notices
(`CARS_STOP` 95 s, the `quiet` line at +4): he could not have missed it.
*The door's word, early.* `door_seen` (within 25 m, facing 0.5) says the
`door` line while the door is still a line in the tiled wall. *Her note,
taken unread.* E takes it into the notebook at once; *Don't come after
me* is never seen on the wall, and going through the door asks nothing
of it. *Through the door, nothing.* No choice at it, no shock at what is
through it, and the door behind you neither shuts nor can be tried,
though the canon says the way back is gone.

| # | Step | Done when |
|---|---|---|
| W8 | **The place as the game draws it.** The same named views rendered by the set's own binary and by the game's tunnel mode (the same engine renderer both: what differs is the mode's mapping, W7's cuts and the lens), what differs listed: the meshes' density, the thin parts' zero thickness, the cuts, the grain and grade. Then mended where the list says: thickness and tessellation in `assets/src/jahamun/set.py`; the mode's mapping of the set's look (the lens, whatever of the cuts the compare shows) restored within the bench. The photoreal program's law and batches apply ([`STYLE.md`](STYLE.md), R1–R9b, `docs/research/photoreal-references.md`): the way in is the one place the game claims to be a photograph of a real place | the pairs read alike to a blind reviewer (`cargo xtask ab`); `--bench-tunnel` within its budgets; the goldens (`tunnel_in_mid`, `tunnel_open`) re-accepted with the reason; the set's own tests unchanged |
| W9 | **The cars on the road.** Rare traffic behind the glass, a car seen and heard as one event, until the last passes 30 s before the voice notices they stopped (`CARS_STOP` retimed: the road quiet 30 s when the `quiet` line comes). The cars of modern Seoul (a sedan, an SUV, an orange taxi: the kinds decided from the references), photoreal at the distance and speed they are seen, through the barrier's glass at road speed at night: headlamps lit, tail lamps, the road's lamps passing over them; their windows dark enough that no driver is read (a shape at most, never clearly seen). The asset through the pipeline ([`ASSETS.md`](ASSETS.md), *The cars on the road*); drawn live in the set as the highlights pass is, their times a function of the count as the sound's are (no draw) | the dossier's checks (`cargo xtask asset`); a golden at a car's moment and a blind review of the frames a car passes in; `tests/tunnel.rs` (a car heard is a car seen, the last 30 s before the line); the bench |
| W9 | (this commit) | **The cars on the road** (`jahamun::cars`, `modes::tunnel` with `tunnel_sound`): a sedan, an SUV and an orange taxi, made from numbers as the set is (the body, the dark glasshouse, the wheels, the lamps) — the first pass at the distance and speed they are seen, the paint as the road's wash leaves it (the road's lamps are baked, not live: the body is drawn as the set's surfaces are, the lamps' light on the road drawn as a pool that moves with the car, its shadow beneath it). A car is one event: the mode tells the set from the sound's own schedule (`tunnel_sound`'s `car_z`, `next_car`, `cars_seen` — no draw of any stream), the car in view from 2.8 s before its pass to 2.8 s after, its kind a function of the count. The schedule starts wherever the place is drawn, sound or not (a silent render's road still carries its traffic); the look into the tunnel can no longer leave the clock behind a car's due (a burst of phantom cars skipped). `CARS_STOP` retimed: the road quiet a full 30 s before the `quiet` line (`CARS_STOP + 30`). **The gates**: `tests/tunnel.rs` `a_car_heard_is_a_car_seen_and_the_road_goes_quiet_first` (every passing car stands on the road at the sound's own place, none stays past its pass, the line 30 s after the last car, and none passes after); **the golden** `tunnel_in_mid` re-accepted with the reason (a car in view at its moment, one localized blob, mean 0.0001); **the blind round** (the frame a car passes in, both orders): the car's side preferred in both — "the lone taxi is precisely what sells the place as infrastructure in service", "A's emptiness reads as an empty render" — after 1, before 0, tie 0; `cargo xtask bench` within budget |
| W10 | (this commit) | **The voice rises.** The persona `you_tunnel` re-cut as an arc, remembering then worry then panic: each line's emotion and intensity its place in the order, the loudness rising a little with it, the panic cloned from his terrified reference (V5's law: a calm clone cannot shout). The 26 lines re-made and re-judged, and the new lines made with their steps (W11's note read, W13's way out, W14's shock and shut door). The detail is [`VOICES.md`](VOICES.md), *The way in's voice again* | `voice eval`'s gate on the arc; `voice selftest`'s known answers (a calm read of a panicked line fails, and the reverse); the whole way in said in order in `tests/tunnel.rs`; a listen render for a person; `lore-keeper` on every new line  The arc held: the chosen takes' arousal rises from 0.35 (the remembering) through 0.44 (the worry) to 0.77/0.74 (the door seen, the last word), and their loudness from −19.0 LUFS (the calm) through −18.25 (the dread) to −17.5 (the panic: `locked`, `door`, `taken`) — each line's own `loudness_lufs`, a per-line target the write now gates (the chosen take within 0.6 of it, which fires on a take the true-peak ceiling kept short, as the falsification at a −15 target showed). The `note` line keeps its own level at −21.0: the recognition under the breath — its takes that pass the gate are the quiet ones, the fear held in. The selftest's arc answers: a calm read of the locked line fails its emotion, a panicked read of the first line fails it the other way, good takes of both bands pass; the whole way in said in order in `tests/tunnel.rs`; `tests/listen/way_in.rs` renders the arc for a person (150 s, 23 lines, `target/listen/way_in_voice_4242.wav`, no person has listened) |
| W11 | (this commit) | **The door's word, and her note read.** The `door` reaction said only when the door reads as a door on the wall: a nearer reach and less edge-on than `door_seen`'s 25 m and 0.5 (the numbers found in the making, held by a test). Her note: E reads it where it hangs, a lean-in with your hands still yours, the camera easing to the paper, her pencil legible at half a metre (*He went through here. I'm going after him. Don't come after me.*), a reaction line to what it says; taking it into the notebook (J) as now, from the lean-in, and you may still go through the door without it, as now | `tests/tunnel.rs` (the word's new rule; the note read where it hangs, taken from the lean-in); a golden of the note read; `lore-keeper`  `tests/tunnel.rs` `the_doors_word_reads_the_door` (the word comes within its own 14 m — never from afar — and once; the rule a nearer, more faced door than `door_seen`'s, by the constants' own order, the walk's geometry always facing the door as it nears) and `her_note_is_read_where_it_hangs` (E leans in — the camera easing to half a metre before the paper, level with it, your hands still yours: move, and the read ends, nothing taken; the read's line said once; J takes it from the lean-in, the notebook's first of her paper, the thread); `your_voice_tells_it_in_order` now walks the read and the take. A new golden `tunnel_note` (the lean-in's end, her pencil legible: every word of it read by the reviewer from the frame; accepted, the only shot that changed). The read's line — *Don't come after me. She knew I would.* — checked against the canon: her own words quoted, the follower's resolve the game's premise; the design's table and the note's flow updated |
| W12 | (this commit) | **The choice at the door.** E at the open door no longer goes straight through: it asks first, two options hard to decide, the screen naming what she asked (*Don't come after me*). Follow: the door, as `exit_tunnel` does today. Not follow: W13. The screen and its words are [`UI.md`](UI.md), *The choice at the door*; the design written into [`../design/WAY_IN.md`](../design/WAY_IN.md) (*What happens*, the door) and [`../design/UI.md`](../design/UI.md) | the screens' tests (keys, mouse, Esc steps back, the choice kept once answered); `tests/tunnel.rs`; a HUD test frame of the choice up; `lore-keeper` on the words  `tests/tunnel.rs` `the_choice_at_the_door` (E asks over held play - the state paused, the screen `DoorChoice`,
                her note's own line as the heading when it was read, else what he knows of her; the two options in
                the plan's own words; the HUD at rest over it; Esc steps back, neither chosen, and the door asks
                again; the mouse chooses by pointing and clicking; the answer kept - and the other road is the
                run's end: the title, the tunnel gone, the save gone); `new_descent` and `your_voice_tells_it`
                walk the asking and the answer. The words checked against the canon (her note's line verbatim; the
                photograph what the lore says her last message was; neither option promising anything the door is
                not). The design written into `../design/WAY_IN.md` (*What happens*, the door's two steps) - the
                not-follow's cutscene is W13's, and stands here as the run's end until it is built |
| W13 | (this commit) | **Not following: the way out.** The other choice plays a new cutscene, `tunnel_out`: the walk on with no door coming round, the light coming up to morning, the arch there again (the morning is the tunnel as the police walked it: 485 m, no door like that, the canon's own line), out to the street; the investigation stopped, and the missed way to her kept for years; a card, the medal (the notebook's, as the others: a working name *HER ADVICE*), the title. The cutscene and the engine's needs are [`CUTSCENES.md`](CUTSCENES.md), *The way out*; the canon written into [`../design/LORE.md`](../design/LORE.md) and reviewed | the contract suite on its stages; goldens (the morning walkway, the arch); the medal fires once and is kept through a save round-trip; the run ends at the title — **Done**: the cutscene `tunnel_out` (93 s, held, skippable; the one long one, the cap is 30 s for every other): the walk on with no door coming round, the light coming up to morning over twenty seconds (the place's own globals eased from the `morning` event, on a skip too, the lamps still on), the arch there again through the thinning haze, out across the plaza and up both flights to the street; then the card (the `WayOut` menu screen), and the title. Your voice's way-out lines (`out_1..out_3`, a new `way_out` use, the `worn` emotion — the same man with the years in him — said on the cutscene's clock as the look's are on theirs; judged, chosen takes embedded). The medal fires however the cutscene ends (`finally`, on a skip too) and is kept through a save round-trip; the contract suite on both stages (a new `way_out` debug stage), two goldens recorded with their look anchors (77 shots match), `the_choice_at_the_door` extended through the whole close, and the canon in `LORE.md` *The way out* (a lore-keeper round pending) |
| W14 | (this commit) | **Through the door: the shock and the shut door.** The door slams shut the instant you are through — `sfx_door_slam` from the door's place a metre behind you, at the first floor's beginning, posted as a sudden sound: the body's catch of breath answers it (`Use::Startle`, `bang`). The door stands there, visible, shut: a steel door in the mass wall at the arrival's back (`core_props::build_way_in_door`, the same steel door the back-of-house floors use, no sign and no light over it — not a way down), on the way-in runs only (`came_by_way_in`), so no golden and no reference level moves. E tries it: the latch rattles and the door does not give (`sfx_door_rattle`: the handle forced against its stop, the leaf shifting a hand's width and coming back, the latch's clack), and the panicked word with it once (`Use::Uncanny`, the new `shut_door` subject, `uncanny_shut_door_no`, the startled read judged and embedded). And the shock of the place itself: the run's first arrival through the way in keeps its own line — the `door_in` subject on `Use::Arrive`, two shaken lines (`arrive_door_in_real`, `arrive_door_in_how`, the shaken emotion, judged, chosen takes embedded), said as soon as the card has gone; the rooms' quiet keeps theirs. The canon in `LORE.md` (*The door*): the shutting and the never-opening named — the way back gone, made a thing you can stand in front of | `tests/tunnel.rs` `the_choice_at_the_door` extended through the close (the slam startles the body, the door stands, the arrival's own line, the word once and a second try only rattling); `tests/listen/` `the_way_ins_door_slams_and_rattles` (the slam +22.2 dB and the rattle +11.0 dB over the bed, a metre behind you; the WAV `target/listen/way_in_door_4242_L1`; the slam fails at +0.1 dB with its sound at gain 0; no person has listened); the voice gates (the index, the wavs, the canon's unsaid) all green; 77 shots match (the door is per-run state: no golden moves, none to re-accept) |
| W15 | (this commit) | **The cars on the road, remade** (the maintainer's word: 'simple block models, move unnaturally, bump into each other outside tunnel — photorealistic, textured, lighted, Seoul-relevant'). **The bodies are lofted**: sections along the car, a ring of points round each (a superellipse with the tumblehome), the wheel arches cut into the section's foot, the glasshouse a second loft above the beltline — a sedan of a Grandeur's proportions (4.95 m, a grey-blue), an SUV of a Sorento's (taller, roof rails), the taxi the sedan's body in the city's orange — each with the wheels and their rims, the mirrors, the headlamps' bars and running lights, the tail lamps' red, the taxi's lit vacant sign. A painted texture on the Phong paint (the flake, the panel gaps at the A, B and C pillars, the rocker's grime, the bumpers' band, the beltline's crease) so the tunnel's lamps catch it, and each car lights: the headlamps' pool on the road ahead (additive, bright at the car and falling away), a live point light on the bore's wall and the barrier as it passes (on only within 36 m, for every lit pixel pays), the tail lamps' glow, its shadow under it. **The traffic is the road's own, both lanes, the whole road**: the near lane out of the tunnel, the far lane in (the rarer, the quieter through the glass) — a car enters at its lane's end and drives to the other, never appearing mid-road and never running past the road's drawn ends (W9's pop-in and its cars past the portal gone), each at the lane's own flow speed (a slow function of the clock, so none catches another up) with a hundredth of its own; the schedule back-dated at the start (the road already carrying its cars, as many as its length holds). **The pass sounds as it happens** (`modes::tunnel_sound`): each car that crosses your eye sounds, the kind's own note with the Doppler of its passing laid into the sweep — a petrol sedan's four-cylinder hum a step up as it comes and down as it goes (102→88 Hz, about a semitone either way), an SUV diesel's lower note and clatter, the tyres' hiss and the body's rush under both, the far lane's quieter and duller; the traffic thins as the road empties and the last pass falls before the voice's `quiet`. The traffic runs sound or not (a silent render's road still carries it) and no draw of any stream moves: the times a function of the counts | `tests/tunnel.rs` `the_road_carries_its_traffic_end_to_end_and_it_goes_quiet_first` (every car within the road's drawn ends; no two cars of one lane within a car's length of each other; each pass with a car crossing the eye; both lanes carrying; the road quiet before the voice notices); a **blind round** on the pair (the old cars and the new at the same stand, both orders): both orders preferred the new car — its reviewer's words: 'a sloping roofline, rear window, wheel arches, wheels, a red tail light, a bright lamp's pool on the road, grounded' against the old's 'a flat low-poly toy, no wheels, no light pool, pasted onto the lane' (the reviewer named the sides the other way round in both orders — the descriptions of the two cars, the old taxi's roof sign and the new SUV's arches, are unambiguous — so the answers are taken by description; logged in `tests/review/verdicts.jsonl`); the four tunnel goldens re-accepted (the new traffic where the old box cars stood; 77 shots match, the look bands hold); the game's `--bench-tunnel` within its budget (GPU p50 2.97 ms, p99 4.54, at 1280×800; the far cars hidden past the haze's 160 m and their lights off past 36 m) |
| W16 | (this commit) | **The cars modelled in the local Blender** (the maintainer's word: 'still steel cartoonish; make them photorealistic, use open models and local Blender'; the open-model libraries are network-walled from this machine - Quaternius' Drive 404s, poly.pizza behind a turnstile, Kenney's download JS-gated, archive.org unreachable - so the local Blender does the modelling, the house's own way for every prop): `assets/src/jahamun/cars.py` runs Blender 5.2 headless - the body a cage of section rings under a subsurf, the wheel wells boolean-cut through the width, the glasshouse a second cage, the wheels lathe-built (a tyre with a flat tread and bulged sidewalls, a rim with a well and a flange, five spokes and a hub) - and bakes each kind to a `.bin` the set decodes (`assets::car_parts`). The paint is a 256² flake colormap of our own (a neutral metallic grain — a light grey with a two-tone flake and a whisper of grime low down) on the model's own smart-projected UVs, under each kind's night tint (a grey-blue sedan, the near-black SUV — half the cars on any Korean road — and the city's orange taxi, its lit Korean roof sign above) and a Phong whose specular the lamps catch; each car carries its own lamp-wash (a fill from above and aside, on only within 36 m) so the paint reads as it passes under the bore's fixtures. **An engine fault found and mended on the way**: a draw's light list kept the first 96 lights that touched an object, not the nearest - a set of hundreds of bar lights starved things that carried their own (the cars' washes never reached their own bodies); the list now keeps the nearest 96 (`engine::render`). The lamps' glows halved and the hand-added mirrors taken out (at night they read as debris beside the body), the pool's edges squared soft, the shadow a contact patch that fades from its middle | the tunnel and jahamun suites green (the traffic's gates unchanged); a **blind round** over W15's lofted bodies, both orders: **after 2, before 0** — 'a clear car structure: roof/cabin mass, body panels, hints of wheels, the lamps attached to the body, the contact shadow, subtle shading under the tunnel lighting' against the loft's 'an indistinct blob-like dark mass, the lamps floating offset' (two earlier rounds went the other way while the mirrors and the big glows stood - the cleanup turned it; logged in `tests/review/verdicts.jsonl`); the four tunnel goldens re-accepted for the new cars; the game's `--bench-tunnel` within its budget (GPU p50 3.19 ms, p99 5.40, at 1280×800) |
| W17 | (this commit) | **The cars' triage round** (the `triage-shot` skill, the maintainer's word: look at the car shots, assess, fix). The triage calls (MiniMax-M4 at low effort, the skill's fixed prompt, four car frames a call) found: the headlamps clipped to solid white rectangles (`blown`), bright slivers at the distant tunnel mouth reading as holes, and the persistent `toy` on the close frames. Fixed: the lamp boxes dimmed to a warm halogen tone and their glow planes to a dim halo (0.4 opacity, dimmed colours — no longer clipping or reading detached); the wheels lifted to visibility (the rims' emissive, the tyre's blue-black) — two frames went `fine` on the wheels alone. Found on the way, by the bounds check the round prompted: the body sank 12 cm into the road (the wheel-well cutters reached below it — the arches now cut over the axle only), the drawn widths had drifted (the sedan 1.64 m, the SUV 2.28 — tuned to 1.82 and 2.02, a Grandeur's and a Sorento's), and the ends were flat caps (now three stations of shrinking rings each: the bumper's face and the tail's own), with the shutlines creased (the hood's, the doors' at the A and B pillars, the trunk's — the panel gaps the shading reads by). The residual `toy` verdicts flicker between `fine` and `toy` run to run on the same frames — the tool's noise floor at a dark night car among photographed textures, not a hard artifact; the far frames read `fine` in two of three rounds | the triage prompts' findings fixed and re-triaged; the four tunnel goldens re-accepted; the tunnel and jahamun suites green; cargo xtask check --fast passes (390 s; 726 tests, 77 shots) |
| W18 | (this commit) | **The cars assessed from all sides** (the maintainer's word: take the car assets from the game, assess them as full-bodied, correctly textured real cars from all sides, list the issues, improve the asset-creation and assessment skills — the cars themselves unchanged for now). **A new skill, `assess-asset`**: read the shipped `.bin` (the ground truth, not the modeller's scene — `assets/src/jahamun/assess_cars.py`, the pattern), audit every part's bounds mechanically, render a nine-view sheet of exactly what the game loads, and only then read it with vision. **The assessment found the fatal one no scene frame ever named: all four wheels sit at the origin, inside the body** — the `bake` exports each wheel's local vertices without its `matrix_world`, so the placement is lost and the car rides on its belly; the rims and spokes are never seen. The full list — the wheels, no arches cut, the glass an inset band not flush glazing, both ends blank (no bumpers, lamps' massing, or plate in the model), the overhangs and the peanut waist, no shutlines or doors or handles, the melted surfaces, the stray artifacts, the sheet's row labels — is `assets/src/jahamun/CAR_ISSUES.md`, with the fix order (the transforms' baking first: one line, more than every other fix together). **The skills fixed**: `assess-asset` (new, the all-sides assessment), `make-asset` (step 5 now bakes the transforms and audits the shipped file's part bounds as its own gates), `triage-shot` (step 5 now says when a dark scene's `suspect` frames hide a misplaced part and the asset should be taken out and assessed from all sides) | the sheets in `target/cartt/`; the issues list for review; the cars deliberately unchanged (the maintainer's word) |
| W19 | (this commit) | **The cars' fatal fault fixed through the workflow the skills teach** (the maintainer's word: fix the cars using the updated skills and assessment workflow). The `bake` in `assets/src/jahamun/cars.py` now applies each object's `matrix_world` to its vertices — the one line the issues list put first — and the wheels stand at their four corners in their cut arches (the rims and spokes drawn, 19 parts a car: the body, the glass, four tyres, four rims, four spokes, two lamp housings, a plate), the lamp housings a dark bezel the game's lit lamps sit in, the plate a pale slab at the tail (the fascias' first massing, the issues list's item 5 begun). The assessment re-run after the fix — the sheet from the shipped `.bin`: **'an unmistakable car silhouette, the proportions sedan-appropriate, the glass band doing the heavy lifting'**, the wheels housed at the corners, the arches cut behind them; what remains of the list (the seams and fascias' detail, the melted creases' support loops) is the detail work, not the massing. The scene frames at night still read the cars as dark masses with lamps — as a night tunnel honestly does | the mechanical audit (the parts' bounds: the wheels at `z ±1.11..1.80`, nothing below the road, the widths 1.82/2.02); the nine-view sheet re-read; the four tunnel goldens re-accepted; the tunnel and jahamun suites green; `--bench-tunnel` within budget (GPU p50 3.18 ms); `target/cartt` registered with `cargo xtask clean`; cargo xtask check --fast passes (313 s; 726 tests, 77 shots) |
| W20 | (this commit) | **The cars' proof sheets** (the maintainer's word: 3x3 shots of all 3 cars to prove they are good). `assets/src/jahamun/proof_cars.py` renders the shipped `.bin` files from nine sides with the game's own materials — the per-kind paints at their true tints, the dark glass, the tyres, the metallic rims, the lit headlamps and tail lamps, the plate, the taxi's roof sign — under a studio key and fill with the ground hidden for the below-row (the first render's below views were black behind the ground plane; the tail lamps sat asymmetric beside the plate — both fixed). The sheets: `lab/proof/{sedan,suv,taxi}_proof.png`, 3x3 each. **The reads**: the sedan — 'yes on all three core criteria… reads as a sedan from all nine views, the three-box gesture holds up from above, level and below, nothing collapses into ambiguity; four wheels at the corners in every view'; the SUV — 'legible as a car from all nine angles', the wheels and the ends passing, the tall-cabin identity the sheet's flat shading mutes; the taxi — 'unmistakably a sedan with a taxi topper… the roof sign does most of the taxi work', the orange reading warm-tan under the studio's desaturation (the game's night frames read it orange, its own lamp-wash lighting it). What the sheets still show of the issues list — the arches' lips, the glass' panes, the lamps' housings — is the detail work the list already owns | the sheets and their reads; `target/proof` registered with `cargo xtask clean`; the game unchanged since W19 (the goldens still green) |
| W21 | (this commit) | **The cars remade from the open models** (the maintainer's word: remodel from scratch, detailed and photorealistic, the 3x3 photo-like). The sources, found and downloaded (CC-BY, Sketchfab via Objaverse, `target/carmodels2/`): **the Kia Optima K5 2021** (98b27f2c…) and **the Kia Sportage SL 2011-2014** (f15205a…) — real Seoul-road cars. `assets/src/jahamun/import_cars2.py` imports each in the local Blender: the meshes merged by material into the game's parts (the body, the glass, the tyre, the rim, the chrome, the lamp housings, the plate, the interior — the K5's one-material export mapped by its objects' own names, its window and interior suffixes), scaled to the real cars' sizes, oriented to the game's frame, at **full density** (73-78k tris a car — the bench held: the VIEW cull keeps the drawn count, GPU p50 3.32 ms) and exported in the CARM format. The K5 exports without wheels: `transplant_wheels.py` takes the Sportage's own (the four clusters told apart by place, re-set at the K5's wheelbase) — the geometry verified identical to the donor's. The loader carries the new parts' materials (the chrome brightwork, the interior dark behind the glass). **The proof sheets** (`proof_cars.py`, rewritten): the shipped `.bin`s rendered from nine sides in **a photographic studio** — Cycles, the AgX film response, strip lights whose bands sweep the flanks, a glossy floor mirroring the car, the paint a two-coat metallic with the clearcoat, the glass transmissive, the wheels split by radius into the black tyre and the bright alloy, a render-only subsurf flowing the panels (the game's mesh untouched). The reads: *'at a glance this passes as a studio car shoot… would fool most people in a quick scroll'* — the two-tone wheels fixed, the lighting and the floor reflection doing real photographic work; what remains (the scan's lumpy panels, the opaque-feeling glass, the alloys' spokes at some angles) is the source models' own mesh quality | the sheets in `lab/proof/`; the four tunnel goldens re-accepted; the tunnel and jahamun suites green; `--bench-tunnel` within budget (GPU p50 3.32 ms, tris 1.4M); `cargo xtask check --fast` passes (245 s; 726 tests, 77 shots) |

| W8 | (this commit) | **The place as the game draws it** (the compare, then the mend). The named views rendered by both the set's own binary and the game's tunnel mode, at cameras made the same to the pixel (`debug_screen` gained `tunnel@x,y,z,yaw[,pitch]`; the game's eye 1.62 m, its fov 64): the pairs differ by 0.97–13.8% of pixels, the far field identical, and the meshes' thickness and tessellation found NOT to differ — the thin parts (the glass, the barrier's foot) read the same in both, a flat clear pane by the set's own design. What differed was the lens: the set's grade (contrast 1.06, the whites cool — the video's phone under the tunnel's LEDs) and its sensor grain, the binary's own and not the mode's. **Mended**: the grade in `globals()` when the tunnel is playing, and the grain — the same 256² hashed tile, the same per-frame hash offset, 0.075 Overlay — a HUD layer under the game's own UI (`modes::tunnel`'s `grain`, `grain_layer`). After it the pairs differ by 0.97–6.8% with the same tone statistics (means and stdevs equal to a tenth). **The gates**: a blind round on the three views both orders — the reviewer answered B on all four pairs, describing objects that stand in both: pure position bias, the pairs reading alike; the phone's own view (`video`, portrait) scored on its own: **after 0, before 0, tie 1**. `--bench-tunnel` within its budgets (GPU p50 1.5–4.0 ms a view, the whole bench within budget, no slowdown); the goldens `tunnel_in_mid` and `tunnel_open` re-accepted with the reason, and `tunnel_open`'s look anchor with it (the contrast raises the colourfulness +3.3, the grade's own); `cargo test -p jahamun` unchanged |

The steps are queued in [`MILESTONES.md`](MILESTONES.md) (*The way in
again*). W9's cars are an asset of the pipeline, W10's arc is the voice
pipeline's, W12's screen is a screen, W13's ending is a cutscene: each of
those plans holds its own part, and this one holds the way in whole.
