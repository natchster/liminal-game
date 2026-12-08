# Playtesting

Whether the game frightens is decided here, by people who have not played
this build before. The developer and the agent are both used to the scares
(Until Dawn's team brought in new testers for this reason), and agents
cannot judge fear or sound. Everything else in the tooling is a proxy for
what this page measures.

## When

At each milestone that changes how the game feels (creatures, pacing,
sound, the look), and before any release. **Five or six fresh players** per
round find most problems (Bromley); fix them, then test again rather than
adding players to the same round.

## Before the session

1. Build the version under test: `cargo xtask bundle` (→ `dist/Backrooms.app`),
   and start it with `dist/backrooms --record target/playtests/<date>-<alias>.ocreplay`
   (with the player's consent): the session's inputs, a telemetry row a
   second and the director's events, written on this machine only (under
   `target/`, out of git: the session file names it, with the commit and
   the executable's hash from its header, `record-gameplay` step 5). A
   recorded session starts fresh (no saved progress), like a new install.
   For an A/B round, build both versions and label them neutrally
   (`build-1`, `build-2`); the player never learns which is new.
2. Decide the **focus** (one or two questions, e.g. "does the Hound's
   approach feel announced?", "is the Lobby too empty or not empty enough?")
   and what you will record. Write both into the session file before the
   player arrives.
3. Copy `docs/research/playtests/TEMPLATE.md` to `docs/research/playtests/YYYY-MM-DD-<player>.md`
   (a first name or an alias; no other personal data).
4. Headphones, a quiet room, the lights low. Sound is half the game.
5. **Listen first, once per build that changed sound** (no player needed):
   `cargo test --release -p backrooms --test listen -- --nocapture`, then
   play `target/listen/*.wav` on the same headphones. The Building's siren
   (`siren_*`) and the loudness reference have not yet been heard by a
   person (`docs/design/MEGASTRUCTURE.md`, B3 and B5): write down whether the
   siren reads as a warning and whether anything is too loud, and only then
   re-record loudness (`cargo test --release -p backrooms --test loudness --
   --ignored rerecord`).

## The session (about 30 minutes)

1. **Brief** (one minute, read it out): "This is a horror game about being
   lost in an endless building. There is no wrong way to play. I won't help
   unless you are completely stuck. Think out loud if you like." Nothing
   about creatures, rules or controls beyond the controls card (the
   README's Controls table, printed; the screens no longer list the keys).
   Watch for: whether they let go of WASD or the mouse to use something,
   whether they find the notebook (Tab) and the glance (X) on their own,
   and whether they open Settings.
2. **Observe silently** for 20 minutes. Write down, with the time: where they
   hesitate, what they say, when they flinch, laugh, stop or turn round,
   deaths, and when they look bored. Step in only if they are truly stuck
   for over two minutes.
3. **Debrief** with the questions below. Ask, don't lead; write down their
   words.
4. **Tension trace** (RankTrace): play the session back with
   `dist/backrooms --replay target/playtests/<file>.ocreplay` and have the player
   press **↑** when tension rises and **↓** when it falls, as it plays (Escape
   stops). The marks go to `<file>.ocreplay.trace.json`. Only the *direction*
   of change matters; it predicted skin-conductance responses better than
   ratings.

### Debrief questions

Comprehension (did the design communicate?):

- What did you think was happening when the lights failed / the sound
  stopped?
- What were the creatures you met? What did each one want? How did you
  try to deal with it?
- What did you think the notes were for?
- Where did you think the exit was, and why?
- Who left the paper on the floor? Did you follow it? Did you trust all of
  it? (There are two kinds; never ask about them by name.)
- What happened when you took the page at the camp? Did you choose when?
- What was the notebook about? Who were E. and M. to each other?

Hands and screen (did the controls and the screens get out of the way?):

- Could you run, look round and use things at the same time? When did
  your hands get in the way?
- What did the screen tell you while you played? Was there something you
  wanted to know that it did not show? (Never name the glance key.)
- One word each for the title, the pause and the death screen.
- Did you change a setting? Which, and why?
- If the place were a picture, what kind: a photograph someone took of a
  real building, a film, a video game, a security camera's tape? Did
  anything on the screen look like the camera's rather than the place's?
  (The noise was taken out for a photograph's look, GitHub issue #14;
  never name it.)

Why could this be here? (`docs/design/ASSETS.md`: the props made by the
asset pipeline; ask about two or three things they stopped at or picked
up, never which were placed by rules):

- That bottle / that battery / that thing on the desk: why could it be
  there?
- Was there anything you could not think of a reason for? Where was it?
- Did anything seem put there for you, by the game, rather than left by
  someone?
- Did you walk past a bottle without seeing it (it is clear, a real one's
  size)? Where? If they took a yellowish one from a hiding place: did it
  look different from the others before they read its line?

Experience (how did it feel?):

- When were you most afraid? What made it stop?
- Was there a moment you were bored? Where?
- Did anything feel unfair? Did anything look fake or broken?
- One word for the place.

The Building (levels 1–3; ask until a round has answered them, and never
name the siren's meaning, the cells, the fog or the figure first):

- What did you think the place was, on the first floor? Where did you think
  the way down was, and when did you first see it?
- Did finding the way down feel like a puzzle or a chore? Where were you
  lost, and did you mind?
- What did you do when the siren went, the first time? What did you think
  it meant? What made you think so? Did you get where you were going in
  time, and was it close? (Since G2 the siren sounds 21 s before anything
  comes; ask this one only after they have said what they did.)
- What was it like to wait in the little room while something knocked?
  Too long, too short? Did you open the door? Did you knock back? (Only if
  they say yes: what happened then, what did you do when the wheel turned,
  and was what came of it fair? Since G6 an answer brings it to the wheel.)
  How did you know when it had gone, and what did you make of the sound it
  went with? (Since `MILESTONES.md` 13 it is heard going, and the door
  opens only after.)
- Did you step into any of the open rooms off the walks? What did you
  think they were, and who had been there? (Only if they say yes: did you
  wait out the siren in one? A room has no door and keeps nothing out;
  since G4.)
- Did you knock at any of the doors on the first floor? (Only if they say
  yes: which, why those, what happened, and what did you make of the red
  crosses and the tape?)
- Did you see anyone up there? (Only if they say yes: where, what did it
  do, what did you do?)
- When you came through the small warm door into the yellow rooms, what
  changed?
- What was below the walks when you looked over? What did you think was
  down there? (The void is drawn as an even grey, lighter than the stone,
  where `STYLE.md` asks for real darkness: is it read as depth, fog, or a
  backdrop?)
- Was there anything up there that did not look real, or did not look as
  if it belonged? (Only if they say yes: what, and where. Listen for the
  walls under the door lamps washed nearly white, the lamp itself a white
  block, the Lobby's yellow wallpaper round the Works' last door, the pale
  green rectangles on the Stair Halls' far walls, and the painted metal
  doors and rails among the photographed stone. These are the visual
  playtest's questions for a person, each with its camera:
  `docs/research/playtests/visual/2026-11-13-building-1-3.md`.)

The creatures (`docs/design/ENTITIES.md`; ask until a round has answered them,
and never name a creature, its rule or its counter first):

- For each thing you met more than once: what does it notice you by, and
  what keeps you safe from it? (Say it in one sentence. The design holds if
  four players in five can, after three meetings.)
- The grinning one in the dark: when you put your light out, were you
  afraid, or only annoyed? Did the dark itself wear you down?
- The covered shape among the covered furniture: when did you first know
  it was not furniture?
- Someone standing in a corner with its back to you: what did you hear
  near it, and from how far? Did you look at its face? On purpose? Twice?
- The one reading as it walked: what did you do when it looked up? Did
  dropping paper feel like your idea?
- Out of a window: did you see anyone out there? When did you stop
  looking out, and why? If it came to the glass, what did you do?
- Did you ever let a blind down? Why then? Did you draw it up again?
- Did anything you had beaten before come at you differently later? What
  changed, and when did you notice?
- When something caught you, did it matter? Did you feel the game was
  fair about when it could kill you?
- Did your light run out? When, and what did you do?
- On a floor you crossed quickly, did you meet anything? Did you want to?
- The tall shop staff, the shadows in the borrowed rooms, the man in the
  chair: one word for each.

The vending machine (`docs/design/VENDING.md`; ask until a round has answered
them. Ask the first two before any other, and never name its coin, its
silence, its rhythm or its fall before the player has: the questions
after the first two are for once they have, and skip any they have not
met):

- Did you notice a vending machine? Was it lit? Did it look real, or like
  a game's? (Anything fake about it?)
- What did you try with it? What happened? What did you think it wanted?
- Did it ever go dark? What did you think it meant, the first time, and
  later?
- If it went quiet after you used it: what was that like? Did you use it
  for anything?
- Did you shove it? How many times? Why did you stop (or not)?
- Did you see one that was dead? Did you go close? What happened?
- Did anything about it make you uneasy? When?

Her marks, the place's answers, what is put away (`docs/design/SECRETS.md`; ask
until a round has answered them, and never name a mark's kind, a hiding
place, the scratched circle or a thing's effect first; ask the effect
questions only of a player who took something):

- How did you find your way down? What did you follow? When did you first
  notice a mark that was not a sheet of paper? Whose did you think it was?
- Did the marks ever disappear on you? What did you do then? Were they too
  faint to follow, or right (found by looking)?
- Did you cry out? What happened? Did you understand what the place was
  showing you, and did you follow it?
- Did you find anything put away? How (you saw something odd, a scratched
  mark on a wall, or by chance)? Did you start searching every ceiling
  tile and vent? (If yes: the tell is too weak or the reward too strong.)
- Did you eat, drink or put on anything you found? Why, or why not? Did
  you go back to the notebook's last page afterwards?
- After you took something, did anything about you change? What, and
  when did you notice? What do you think caused it? Would you take one
  like it again?
- The hole in the wall: did you reach in? Twice? What did you think it
  wanted?

Your voice (the cry for help, `H`; `docs/design/VOICES.md`; before the session,
also play the ten lines in `crates/game/assets/voice/you/` and the
references in `assets/src/voice/personas/` to the developer):

- When you cried out, whose voice was it? Did it sound like a person in
  that place, or like someone reading a line?
- Did it frighten you, or embarrass you, after the third or the tenth time?
  Did you stop crying out because of how it sounded?
- Did the screams sound like the same man as the calm calls? Did any line
  sound like a cartoon, or like a machine?

Your asides (what you say to yourself under your breath; `docs/design/VOICES.md`,
*Your asides*; before the session, also play the lines in
`crates/game/assets/voice/you_aside/` to the developer, and note which
were said in the session from the save, `asides.said` in
`~/Library/Application Support/Backrooms/storage.txt`):

- Did you notice your own voice saying things? When? Was it the man who
  cries out, under his breath, or someone else, or a narrator?
- Did a word ever tell you something you had not worked out yourself, or
  something wrong? Did one come at a moment that made it worse, or
  better? Did one ever talk over something you needed to hear?
- Did it say too much, or too little? Did you hear the same thing twice?
- The machine cannot tell a man muttering from a narrator reading on lines
  this short: which of them did not sound like him talking to himself?
- At a sudden sound and after a close call your body answers instead of a
  word (a catch of breath and a swallow; a swallow, or a long breath
  out): did you notice it? Did it sound like you, or like an effect? Did
  you want a word there instead?

Cutscenes (the moments the camera is borrowed; `docs/design/CUTSCENES.md`; start
a New descent from the title, look into a broken lift, and die at least
once to a creature and once to your nerve):

- When the black bars came, did you know your hands were taken? Did you
  press anything, and did you find the way out ("Hold E to skip")?
- New descent: did it feel like one shot from the title into your hands,
  or like a menu and then a game? Where did you think you were? The
  camera draws back into your eyes: did that read as arriving, or would
  walking forward into them have?
- The way in (New descent from the title, the tunnel): the look down
  the stairs and into the walkway is long (half a minute): did you watch
  it, or hold E? Did you know where you were when your hands came back?
  Did you hear the voice as yours, remembering, or as a narrator? Did you
  notice the walkway coming round before the voice did, and did you try
  walking back? How long did the door take, and did you see it change?
- The broken lift: what did you see in the black? Was it frightening, or
  a jump scare, or nothing? Would you look into another one?
- Dying: did you feel yourself fall? Did the second death feel too short,
  too long, or right? Did dying start to wear thin?

One questionnaire item only, the miniPXI's **Enjoyment** ("I had a good
time playing this game", 1–7). Full questionnaires (GEQ, PXI subscales) do
not hold up well enough for a handful of players.

### A/B rounds

Play both builds in alternating order across players (half A first, half B
first) and ask the player to **rank** them ("which was scarier / more real /
fairer?"), not to rate each one. Score the rankings with
`cargo xtask ab score` style counting: a preference counts only when it
does not flip with the order.

## After the session

0. **Maps:** `cargo xtask heatmap target/playtests/*.ocreplay` draws, per level,
   where the players spent their time (yellow) and where the chases were
   (red), with the deaths and peaks per level; a round's sessions add up.


1. Fill in the session file the same day: observations, answers, the
   tension trace (times of up/down), deaths and quits.
2. **Feed the tools**:
   - each look judgment the player made about a frame or a place is a human
     verdict for calibration: add it to
     `crates/backrooms/tests/review/verdicts.jsonl` (`"reviewer": "human"`)
     and, where it disagrees with the `art-critic`, to
     `.claude/agent-memory/art-critic/MEMORY.md` with the reason;
   - problems become entries under *Open* in `QUALITY.md` and, where a
     gate could have caught them, a new test, lint or band (the steering
     loop);
   - the ledger entries the session covered get `last_human_review`;
   - each answer to *why could this be here?* goes into that asset's
     `assets/src/props/<name>/playtest.md`, beside the brief's story;
     where it differs, the asset's placement rules change (`make-asset`).
3. After the round: a short summary in `docs/research/playtests/` (what most players did,
   said and felt; what changes), and the grade changes it justifies in
   `QUALITY.md` (*History*).
