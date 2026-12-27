# Voices: the voice-over pipeline

The game's voices are made by formant synthesis: the cry you give when you
call for help (`sfx_cry`, the `H` key: "a male voice shouting HEEEELP", a
sawtooth through two band filters) and the child below you in the Stairwell
(a table of phonemes, `audio::soundscape::PHRASES`). Both read as machines.
This file is the plan for real voice-over: spoken lines made by
text-to-speech models that run on this machine, licensed for a game that may
be sold, each voice a **persona** kept the same across all its lines, and
every line checked by machine for its words, its tone of voice and its
emotion before a person listens.

## The design

1. **Personas** (`assets/src/voice/personas/<id>.toml`): who speaks. The
   person (age, build, where they are from, what they are doing here), the
   voice (a description a voice-design model turns into a reference clip;
   made by us, never a real person's, never "sounds like" anyone), the tone
   of voice (a few words a director would give an actor, and what the voice
   must never sound like), the emotions it may take and their intensity, and
   the measurable targets the evaluation holds it to (pitch, its range, rate,
   loudness, how near its own reference it stays).
2. **Lines** (`assets/src/voice/lines/<persona>.toml`): what is said. Each
   line has an id, its text (nonverbals as tags: a gasp, a sob), its emotion
   and intensity, where it is used in the game, and how many takes to make.
3. **The models** (`docs/research/voice-tts.md`): a persona's voice is
   *designed* once from its description (Qwen3-TTS VoiceDesign, or VoxCPM2's
   own design mode) and kept as its reference clip; each line is then
   *cloned* from that clip with the line's emotion as an instruction
   (VoxCPM2's controllable cloning), or with an intensity dial (Chatterbox's
   `exaggeration`), or as a fear-labelled clone (Ming-3.0). Which of them
   makes a persona's lines is decided by a bake-off through the evaluation
   (V5), not by the vendors' tables: no independent test of their emotion
   exists. Only models whose code **and** weights allow selling what they
   make are used (Apache-2.0 or MIT; not the non-commercial ones, not those
   bound to Llama's terms, not one that speaks a disclaimer into every file).
4. **The pipeline** (`cargo xtask voice build`): for each line, its takes
   from the persona's model (a pinned model revision, a fixed seed a take, so
   a take is made again the same), cleaned (trimmed, its loudness set to the
   persona's level, its peak under −1 dBTP), and the chosen take a line
   written as WAV into `crates/game/assets/voice/` and listed in
   `crates/game/assets/manifest/` (the model and its licence, the persona, the text, the
   seed, the fingerprint). The models run in pinned Python environments
   (`tools/voice/`, `uv`, MLX on the GPU), their weights in the user's cache,
   never in the repository; each model's licence and card are kept at the
   revision used.
5. **The evaluation** (`cargo xtask voice eval`): every take checked for
   - its **words**: speech recognition (Whisper large-v3-turbo on MLX, and
     Parakeet as a second opinion) against the text, the word error rate
     after both are normalized; a take the two hear differently is flagged;
     a line that is only a nonverbal is not transcribed;
   - its **emotion**: speech emotion recognition (emotion2vec+, the WavLM
     categories and its arousal, valence and dominance) against the line's
     emotion and intensity; no model knows desperation or exhaustion, so
     those are read from fear and sadness together, arousal, pitch and
     loudness;
   - its **tone of voice**: pitch, its range, rate, loudness, breathiness
     and pauses against the persona's targets; a text-audio model (CLAP)
     asked whether the take is nearer the persona's tone than what it must
     never sound like; the AudioSet classifier for the nonverbals and the
     style (a scream, a gasp, a sob, a whisper, a shout);
   - its **voice**: speaker similarity to the persona's reference (one
     person, not several).

   A report per persona (`target/voice/<persona>/report.md`), the best take
   a line chosen by it, and a gate that fails a persona whose chosen takes
   miss. The machine screens; a person makes the last choice by ear.
6. **In the game**: the engine plays a sample (a WAV decoded into a
   buffer); a voice line is chosen by its context (the cry by how far down
   you are and how often you have cried), from a stream of its own, never
   the per-frame stream (`CLAUDE.md`, invariant 1). The formant voices stay
   in the code as a fallback until each persona replaces them.
7. **Skills** (`.claude/skills/`): `voice-persona` (make a persona and its
   reference), `voice-lines` (write and make its lines), `voice-eval` (check
   them and choose the takes), each ending in its gates and evidence, as the
   content skills do.

## How they are made

The toolchain, the pipeline, the evaluation and the files in the game:
[`../engineering/VOICES.md`](../engineering/VOICES.md); the bake-off that chose
the model: [`../research/voice-bake-off.md`](../research/voice-bake-off.md).

## The research

[`../research/voice-tts.md`](../research/voice-tts.md) (2026-11-08): the
models that run here and their licences (code and weights), how each
controls emotion and keeps a voice, the evaluation tools, the Python
environments and the risks (licences drift: keep the licence at the revision
used; a designed voice may resemble someone: keep descriptions generic;
emotion control is promised more than it is measured).

## The work

How this was planned and done (milestones): [`../plan/VOICES.md`](../plan/VOICES.md).

## Personas

A persona is two files: `assets/src/voice/personas/<id>.toml` (who, the
voice's description, the tone, the emotions with the words a model is
directed with, the targets) and `assets/src/voice/lines/<id>.toml` (each
line: its text, emotion, intensity 0–1, where the game plays it, on which
levels, how many takes; and, where its use has several, its `subject`:
what it is said about, a place or a kind of thing, whose lines the game
chooses before the use's general ones). A persona speaks with a voice
designed from its description (`voice.description`, `reference_text`,
`design_model`, `design_seed`), or with another persona's
(`voice.same_as`: every line cloned from that one's reference, so one man
can have two registers with their own tone, emotions and loudness), never
both. `cargo xtask check` reads both
(`voice::tests::every_persona_and_line_file_is_complete`): a missing field,
a field of the wrong kind, an unknown field (a misspelling), an emotion the
persona does not have, a model that is not a synthesis model, a use the game
does not play, all fail it.

### You: the one who cries for help

*The player's own voice when you cry out (`H`); besides it only his
asides, the same man under his breath (`you_aside`, *Your asides*), and on
the way in, before the Building, the same man telling himself what he
knows as he walks (`you_tunnel`, *Your voice on the way in*). Never a
narrator.*

| | |
|---|---|
| Who | An ordinary man of about thirty-six who came to Seoul after her when her messages stopped, walked the Jahamun Tunnel at night as she had, and came through a door in its wall into the Building. Not brave, not a talker (the tunnel is the one time he talks to himself at length); he has never shouted for help in his life before. The further down he goes, the less he expects an answer, and the more he cries out anyway. |
| From | Somewhere in the American Midwest: plain speech, no strong accent. |
| Never said | His name, his work, his face, how long he has been here. The game never says who you are; this profile is for casting the voice, not for the player. |
| Voice | An untrained baritone, slightly rough and tired, General American; recorded close and dry. A stockroom worker's voice, not an announcer's or an actor's. Designed from that description (Qwen3-TTS VoiceDesign), never cloned from a person; his lines said by Chatterbox cloning it, his terror cloned from a terrified clip of the same voice (VoxCPM2). |
| Tone | A real man shouting into a huge empty building, not performing. The breath before the shout; the voice cracks when it is high. Never: a narrator, a radio announcer, a cartoon, a calm man talking, a stage actor declaiming. |
| Emotions | unease (calling out, half expecting nothing), fear (breathless, shouting), terror (screaming, voice cracking), desperation (pleading, close to tears), exhaustion (hoarse, worn out from shouting). |
| Lines | Ten cries (`lines/you.toml`): on the Building's floors he calls out ("Hello? Is anybody there?", "Can anyone hear me? Hello!"); in the rooms he shouts for help ("Help! Help me!", "Get me out of here! Please!"); deep down he is worn out ("Please. Somebody. Help.", "Help me. Please. I can't do this."); a scream ("Help! Help!") when he cries again soon after the last. |
| Targets | Median pitch 85–400 Hz (his scream goes to 300–400 Hz; a falsetto shriek is not him); −16 LUFS, true peak under −1 dBTP; words wrong at most 15%; speaker similarity to his reference at least 0.45 on calm lines, 0.1 on a scream. |
| Reference | `personas/you.wav`: Qwen3-TTS VoiceDesign, seed 4 of six (106 Hz, the roughest, AudioSet's speech-synthesizer 0.03). |

Next after the first: the child below you in the Stairwell ("please",
"help", "down here", the sob and the wail).

## The breath you hear

The body's own sound, under everything you say. The pacing director drives
it (`Game::breath_step`, kept with or without audio; `update_breath` plays
it), wherever the body is in play: a floor, the Stairwell, the Loop, the way
in, a cutscene that holds the world, and the title (where the breath you
left the floor with falls silent at once). It is reset with each level.

- **Tired** (stamina under 30%): what it always was, slow and low, under
  the room.
- **Afraid** (the director's tension from 0.06 to 0.36): faster and
  brighter, and ten times the tired breath's level, so that a build-up with
  no running is heard on the way in — before the one that was sent is near
  enough (20 m) that you hold it. Measured (`tests/listen/`, 150–500 Hz):
  at full fear the top of each breath stands 8 dB over the calm room and
  1 dB under the room as the tension raises it (its drone and your heart;
  9 dB under at the median); the tired one stays 12 dB under the calm room.
  Whether it is heard under the drone is for a person's ears.
- **Held** while you hold your breath (rule 4 below), for every reason the
  director gives: gone inside a third of a second.
- **Let out** in the relief: one long exhale (1.6 s), if you were holding
  it within the last 8 s or the tension is still 0.35 or more. The layer
  stays down while it sounds and comes back slowly: the exhale is the end
  of the held breath, what follows is the fear draining away.

The Stairwell and the Loop have no floor's creatures: there only tiredness,
your cry and the Face (rule 4) touch it. On a floor the tension is
proximity-driven, so the breath is also full when something stands within
about 6 m of you in a quiet or a relief, whatever the phase. It draws nothing from the per-frame
stream (the exhale's place in the noise loop comes from the game's clock),
so a recording made before it replays as it was played.

### The body speaks

Two of the things the voice director answers are answered by the body, not
by a word: a **startle** (a sudden sound near you) and the **aftermath**
(the relief after a close call). Where a line was said, the body does what
a frightened person does before any words come.

- **A startle: a catch of breath.** A sharp breath in through the mouth
  (a quarter of a second: its band climbs as the breath comes in, and it
  stops dead), and the swallow 0.6 s after it. It comes with the sound:
  the body is told of it 0.12 s after it begins, where a word had to wait
  for the sound to finish, and answers within a tenth of a second. A catch
  is a reflex where a line is a choice — it cuts in over a line of yours
  and keeps no gap — but it is no reflex against the place or your own
  fear: a floor's card, your held breath and an empty chair hold it as
  they hold a word, so you do not gasp while you are holding your breath.
- **The aftermath: a swallow or the long exhale.** A swallow if the relief
  has just let your breath out (within the 5.6 s a let-out lasts: the body
  has something to swallow), the long exhale itself if it has not. The
  relief lets the breath out whenever the tension is still 0.35 or more or
  it was held within the last 8 s, so the swallow is the usual answer and
  the long exhale the rarer one.

The sounds are made from the noise loop and plain oscillators
(`audio::body`): the same on every machine, and they draw nothing from the
per-frame stream. Measured alone against the calm room (seed 4242, level
5; `tests/listen/`, each part in its own band, in 20 ms windows, and the
room's bed measured in the same windows, so that a line of the lamps' hum
just outside a band counts against the sound as it counts against the
bed): the catch stands 16 dB over the room's bed in 500–3000 Hz, a
swallow's click 21–24 dB in 1200–4000 Hz, its gulp 8.5–10 dB in 400–1200
Hz and the throat's knock under it 4–5 dB in 250–350 Hz, the long exhale
4.8 dB in 150–500 Hz; none comes near clipping (peaks under −19 dBFS).
Over the sound that startled it (six floors, each sudden sound from where
you stand and from 3 m from it) every part stands over the sound in the
very window of its top — the catch by 8.6–27 dB, the click by 17–24, the
gulp by 3.5–22, the knock by 5.9–29 — and the catch is heard 0.18 s after
the sound begins. The knock and the long exhale are the parts that stand
least over the room (4–5 dB, in the bands where the room's own hum and
rumble are strongest): whether that is enough is for a person's ears, as
is whether they sound like a body at all.

The voice director's rules are the same for a breath as for a line (once a
run by kind, owed, held while you hold your breath, the card, away, saved;
only a startle's catch keeps no gap and cuts in), but a body use needs no
line and has none in the index: the startle's seven lines and the
aftermath's three are gone from the game. A breath is not a word: the
aftermath keeps no gap either — it waits for a line of yours to end, but
not for the 20 s a word or a catch began, or the relief's own breath
would be silenced by the catch or the grunt that came before it.

## Your asides: the voice director

*What you say to yourself.* The same man who cries for help, under his
breath: a few words on arriving somewhere, at what comes for him, at what
the place does back — and where a sudden noise or a close call would have
had a word, his body answers instead. Never a narrator, never a
guide: a person alone reacting, the way people talk to themselves when
they are frightened. Few, and different every run. The research behind
it is [`../research/inner-voice.md`](../research/inner-voice.md) (SOURCES 16):
Valve's dynamic dialog (an event matched to the most specific line, the
memory of what was said read by the next choice, nothing as an answer)
and bark managers in practice (priorities, dropping the stale, fatigue).

### The persona

`you_aside` (`personas/you_aside.toml`): **his voice** (`voice.same_as =
"you"`: every line cloned from `personas/you.wav`, never a voice of its
own), in another register: close and low, under the breath, at
−20 LUFS where the cry is at −16, and played lower still
(`ASIDE_GAIN`). Its tone is a man muttering to himself in a huge empty
place (never a narrator, an announcer, an actor, a man shouting); its
emotions are its own: *wary* (low, uncertain), *startled* (a sharp breath
and a few quick words), *dread* (hushed, almost a whisper), *shaken*
(breathless, his voice trembling), *pain* (a grunt, then words), *resolve*
(tired, talking himself on). Its lines are said by Chatterbox, which
made his calm lines best in the bake-off (V5).

**Its evaluation** (A2, `voice selftest`): the six emotions in
`judge.py`, their arousal near a calm read's (0.33–0.37 on his voice),
startled and pain higher, so the gate's two sides hold an aside under the
breath. The known answers, judged as `you_aside`:

| Take | Must | Measured |
|---|---|---|
| `aside_shouted`: a hushed line ("Don't. Please, don't.") cloned from his terror, told to scream | fail *emotion* | arousal 1.05 for 0.32 wanted (and pitch 351 Hz, voice 0.29) |
| `aside_other_man`: another man (Qwen3-TTS, a description of an old Scotsman) muttering | fail *voice* | similarity 0.44 under 0.45: by a hair, as V4 found another man calm at 0.33 |
| `aside_good_wary`, `aside_good_dread` (VoxCPM2), `aside_good_line_model` (Chatterbox): his own | pass all six | words 0.00; arousal 0.49, 0.25, 0.35; voice 0.50, 0.58, 0.54; tone +0.18, +0.13, +0.06 |

What the known answers taught: **a cloning model cannot shout from a
calm clip** (told to scream from his calm reference, VoxCPM2 read the
hushed line at arousal 0.37: the shout had to come from his terror, as V5
found for his cries); and **CLAP cannot screen this register as it
screens the cry's**: on clips this short and quiet it hears every take
nearest "a cartoon character", his own good ones included (0.09–0.22,
above any phrase of ours), so that complaint of synthetic screams is not
one of the asides' *never*; the mutter phrases are the ones it answers to
(his good takes 0.09–0.16; "whispering" −0.11 to −0.20). It cannot tell a
narrator's read from a mutter here (no phrase, nor AudioSet's
*Narration*, parts them), and neither can anything else we run: whether
an aside sounds like a man talking to himself or like a narrator is for an
ear (`PLAYTEST.md`).

### The rules

Each rule ends with its test; the code is `crates/game/src/audio/asides.rs`.

1. **React, never explain.** A line is what a person alone says to
   himself: a breath, a word, a question. Never a creature's name or what
   it does, a rule, a place's name or number, the way, an instruction to
   the player (PILLARS 4: rules are learned, not told; LORE: no
   narrator). *Test:* `lore-keeper` on every line;
   `no_aside_names_what_the_canon_keeps_unsaid` (the creatures' names,
   level, exit, digits, the people's names).
2. **Once is a reaction, twice is a habit.** Every kind of event has its
   word at most once a run (a kind of sound, of creature, of thing; the
   blow, the relief, your nerve, the lamp, the siren): a later event of
   the same kind has none. Only a floor's arrival is weighed again, once a
   floor. Its chance falls with each line already said about the same
   subject (by half; an arrival's by 0.7), and, but for an arrival, a
   little with each line of its use (0.85), so a new place late in a run
   still has its word. A line is never said twice in a run; a use whose
   lines are spent is silent; an event with no line here is not weighed
   at all (nothing plays, nothing is spent), but for the two the body
   speaks for, which need no line. An answered reaction that
   could not be said (held, late, a better one waiting) is *owed*: the
   next event like it is answered again, without a new roll, three times
   at most; a key is done with only once its line is said or its roll
   fails (review A). (PILLARS 5: the same scare never repeats soon.)
   *Test:* the director's unit tests; `tests/asides.rs`.
3. **Different every run.** Which events get a word, which word, and how
   much you talk at all (the run's *temperament*, 0.65–1.0 of every
   chance) come from the run's seed on streams of their own (`SplitMix64`,
   its salt the use and the event's count mixed through SplitMix's
   finaliser, so runs a few bits apart share no rolls), never the
   per-frame stream (`CLAUDE.md` invariant 1); a subject's own lines and
   its use's general ones are dealt together by the run, so a kind is
   answered differently from run to run. What was said, and each breath
   the body answered with, is kept with the run and saved as it is said,
   so a retry or a Continue, even after leaving without a word to the
   game, never says a line or a breath again.
   *Test:* the same seed says the same; seeds differ; a save round-trip;
   a die and retry, and a Continue, in `tests/asides.rs`.
4. **Hold your breath.** The pacing director says when
   (`Game::holding_breath`): within 3 s of your cry; on a floor, while
   something hunts you, searches within 25 m (`ENGAGED_NEAR`), the
   creature sent in a build-up is within 20 m, something that hears and
   is not yet after you is within 15 m (a Hound, the store's staff by
   night: your silence is what keeps it so), or the place itself is
   hushed (`amb_hush` 0.3: something coming, a search near, a silent
   machine, the fog up), the creatures read before the hush; in the
   Stairwell while the Face is out; in the Loop only your cry. Your cry
   cuts off an aside playing. Each
   use says what holds it (`Use::held_by`): a blow's grunt nothing; the
   siren and a knock at your cell, which the hush is about, only your
   cry; a startle's catch of breath, like any line (you do not gasp while
   you hold your breath). A line of yours playing when you begin to hold
   your breath is faded out (`cut_voice_line`). The release is the body's: an *aftermath*
   waits for the relief after a close call, and is a swallow or the long
   exhale (PILLARS 3: silence means something; 5: dread, then release).
   *Test:* the director's unit tests;
   the pacing harness (A6).
5. **One at a time, and room between.** Never two at once, nor over the
   cry; at least 20 s between asides (8 s after a lesser one, for a
   threat or what the place does back); a blow's grunt and a startle's
   catch of breath keep no gap and cut in over a line of yours (the catch
   is a reflex: it stops your line as your cry does), and the aftermath's
   breath keeps no gap either, though it waits for a line to end. Nothing
   but a blow's grunt while a
   floor's card and line are up (its first 9 s). A word about a sound
   waits for the sound to finish, and the body's catch of breath does not
   (`aside_later`: a signature's start, the stalker's steps by its gait,
   a cell's first knock, a knock back's
   raps, a lift's car, a candle's notes, a pane's tick), and is let go if
   by then the floor has changed or you are dead. A reaction is said in
   its moment or owed: a startle's catch of breath 0.12–0.25 s after the
   sound has begun (the body is told at 0.12 s and answers within 0.1 s;
   with its moment at the middle it is said at 0.17 s and heard at 0.18 s)
   and let go after 0.6 s; an arrival
   within 15 s of being weighed, which is once you have walked 2 m, the
   gap since the last aside has passed, its
   card and line have gone (9 s: a floor is never described twice at
   once), nothing else is waiting, and inside the floor's first minute
   played; into the Stairwell 6 s after its door (once its own screen has
   gone), and into the Loop never (a word there would point at its door). The first arrival of a run is always answered, on the first
   floor where it can be said. A floor whose door leads to the Stairwell
   or the Loop takes the general lines, not the rooms': its line is
   theirs. A better one waiting replaces a lesser. The director's times
   run on its own clock, time played: a pause or a menu stops it.
   *Test:* the director's unit tests.
6. **Heard by nothing but you.** Under your breath: no creature hears
   it, it changes nothing in play, it draws nothing from the per-frame
   stream, and the screen shows nothing. *Test:* the pacing, arena and
   playthrough tests, the goldens and the reference levels do not move.
7. **Only for a person playing.** Nothing while you have neither moved,
   looked round nor touched a key for 90 s (long enough to sit sealed in
   a cell watching the door): the asides are few, and are not spent on
   an empty chair. Every subject the game posts is one it knows
   (`Use::subjects`, both ways held by a test). *Test:* the director's
   unit tests; the loudness scenarios (standing still for 120 s, no input)
   do not move.

### What it reacts to

| Use | When | Subjects | For example |
|---|---|---|---|
| `arrive` | a few seconds after your first steps on a floor | the Well, the Stair Halls, the Works, the first rooms, the rooms, deep down, each anomaly | "There's no bottom." |
| `startle` | a sudden sound near you, the first of its kind in a run: a level's signature within its carry (a bang, a scream, steps, a laugh, a moan), the stalker's steps far off | its kind | *a catch of breath, and a swallow* (the body speaks) |
| `met` | the first sight of the run's first creature, whatever its kind, from where it does not have you (`entity_sighted`; never the Watcher) | — | "It moved. It's moving." |
| `sighted` | the first sight of each kind of creature after the run's first, from where it does not have you (`entity_sighted`; never the Watcher: a word would say which sheet); its general lines are "more of them" | the kind (never named): hound, smiler, corner, reader, glass | "Something's crawling." "There's more of them?" |
| `knocked` | a touch throws you down and lets you go (`creature_contact`) | — | "Get up. Come on." |
| `aftermath` | the relief after a close call (`enter_relax` after a peak survived), once your breath is let go | — | *a swallow, or the long exhale* (the body speaks) |
| `siren` | the self-assembly's siren (`world::assembly`), through the fog's hush | first (until a line for it is said or declined), again | "That's a siren." |
| `held` | sealed in a cell while it is up: the first knock of what knocks (`world::cell_knock`), the all-clear (posted sealed in, said as you may step out) | knock, clear | "Please, not the door." |
| `answered` | a resident's door answers your knock (`world::knock`, `knock_answer`), before you pick it up | hatch, note | "Someone's in there." |
| `uncanny` | the place does something back: a marked door knocks back in your rhythm, the figure across the void turns its back on your look (not when you come upon it), the hole's touch, a dead machine's flap once its print is up, a lift's car once it has gone by, a candle's two notes once sounded, a window's pane once it has ticked; never the Face (it always has you), nor the store's closing (its screen says it) | knock_back, figure, hole, flap, lift, candle, pane | "That was my knock." |
| `found` | the first time in a run you come within 3.5 m of her camp, on its storey (`update_camp_come`, once a floor); a note picked up, once its chime has rung (`lore_note_pickups`; never what its card says); one of the Showroom's beds come upon | camp, note, bed | "Whose things are these?" |
| `odd` | you come upon a thing out of place, the first of a floor (the rest of that floor's let go): within 5 m, in sight, before you, lit or your lamp on (`audio::noticing`; kept as their placers' passes made them) | pool, occult, cones, toys, party | "Who swims in a place like this?" |
| `noticed` | you come upon a window, the vacuum (4 m), the floor's door where it is only a door (never the Loop's, the Borrowed House's, the Stairwell's, the Showroom's), the working lift, the broken one | window, vacuum, exit, lift, lift_broken | "There's an outside?" |
| `used` | the payphone answered, once what answered has had its say; the first coin in a machine, once the good has turned and caught; a dead lift's button that brings nothing, once it has clicked | phone, vending, lift_dead | "Why would it ring for me?" |
| `nerve` | your nerve falls under 0.28 of it (where its heartbeat and whispers begin), once a floor, and again only after it is back over 0.4 (`asides_nerve`) | — | "Keep it together." |
| `dark` | the lamp's battery runs out while it is on, where the place is dark (`in_dark_region`; at most once a minute) | — | "Not the lamp." |

### The work

How your asides were planned and done (milestones, progress): [`../plan/VOICES.md`](../plan/VOICES.md#your-asides-the-voice-director).

## Your voice on the way in

*What you tell yourself in the tunnel* (`docs/design/WAY_IN.md`). The
same man, before the Building: walking the walkway of the Jahamun Tunnel
at night after her, telling himself what he knows of her, and reacting,
once each, to what he passes. The one stretch of the game where he knows
why he is here; it ends at the door, and after it the asides' rules hold.

### The persona

`you_tunnel` (`personas/you_tunnel.toml`): **his voice** (`voice.same_as =
"you"`), in a third register: low and steady, close, a man talking to
himself at a walk, remembering; longer than an aside (a sentence or two,
under 8 s a line), and numbers said as words. Its tone is a man going
over it again in his head, half aloud (never a narrator reading, an
announcer, an actor, a man shouting); its emotions are the asides' own
calm ones (*wary*, *dread*, *resolve*), which the evaluation already
knows.

### The rules

1. **Only what he knows.** What she did, said and sent; what he sees.
   Never her name, his, or the man's before her; never what the tunnel
   or the door is, or what lies through it. *Test:* `lore-keeper` on every
   line; `no_line_on_the_way_in_names_what_the_canon_keeps_unsaid`.
2. **In order, one at a time, with room.** The look's lines on its clock;
   then the walk's, each after the last has finished and a pause; a
   reaction is said once, when its event happens and nothing is being
   said, and waits its turn otherwise. Nothing on the screen; nothing
   hears it. *Test:* the tunnel's tests (`tests/tunnel.rs`).
3. **It ends at the door.** Through it the asides' director takes over,
   with the first floor's arrival as ever.

The lines are in `WAY_IN.md` (*Your voice*): 26 (four in the look, thirteen
as you walk, nine reactions), `lines/you_tunnel.toml`, `use = "way_in"`,
played by `modes::tunnel_voice` at `GAIN` 0.8. Made on Chatterbox from his
reference, four takes a line (eight for two that first had none): every
line has a take that passes (W5, 2026-11-19: the chosen takes' words at
most 12% wrong, his voice 0.62-0.86 against the reference, the tone
nearer his mutter than any *never*). Two lines were said again: "four
eighty-five", which speech recognition writes as digits and the
normaliser cannot match, is said in full; "That's her writing." was heard
nearer a radio announcer than a man muttering on every take, as clips
that short often are, and was given more to say. Whether it sounds like a
man remembering or like a narrator reading is for an ear.

## What only people can tell

- Does a line sound like a person in that place, or like a narrator reading?
- Is the cry for help frightening, or embarrassing, after the tenth time?
- Do the takes of one persona sound like one person?
