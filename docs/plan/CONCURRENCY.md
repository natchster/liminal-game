# Several sessions at once

The plan behind the way the repository is worked on when more than one
session builds the game at a time: `CLAUDE.md`'s *Commits*, *Hooks* and *The
target folder*, `docs/engineering/DEVELOPMENT.md` (the conventions) and
`docs/engineering/TOOLING.md` (the hooks). It is about the shape of the code
and the repository, not the game's: nothing a player sees or hears changes,
and every step is held to the same output (the placers' fingerprints, the
reference levels, the goldens).

## The brief (2026-12-27)

"The game is evolving in multiple directions: new sets and assets, better
materials, better level generation, going on with plot progression, better
entities. Now, sessions on it often overlap. Look into most current updates
and running sessions and propose architecture updates to make this less
often." Then: "Plan all of them, and implement one by one, committing and
pushing each."

## The analysis (2026-12-27)

Read from git and from the checkouts that morning.

**The sessions.** Three worktrees beside the main checkout: `cars-w25` (the
way in's cars, W25: `crates/jahamun/src/cars.rs` and two `car_*.bin`),
`materials-s2` (the materials remake, its stages 1–8 landed that morning;
idle and clean) and a stale one of the creatures session at `8846a4b1` (the
Hound remade), clean. The main checkout held 65 uncommitted files of another
stream (skills, xtask, world), so a session committing there plainly would
have carried them.

**The streams.** 96 commits from the 10th: the materials remake (eight
stages), the way in (W8–W24), the Building's fourth pass (X1–X25), the gfx
engine upgrade, the lab and `make-set`, the rooms' wear.

**Where they met.** The files several streams changed in those 17 days (a
stream is the word before the colon of its commit's subject):

| File | Streams | Why they meet |
|---|---|---|
| `docs/plan/MILESTONES.md` | 30 | one queue for every stream; a milestone done edits it |
| `golden/ACCEPTED.md` | 19 | one append-only log |
| `docs/plan/WAY_IN.md`, `QUALITY.md` | 17, 16 | one scorecard every stream edits a row of |
| `docs/plan/content/` | 14 | one ledger: its row, and the drift's `passes` |
| `perf/*.csv` (four) | 9–11 | append-only, a row a bench run |
| `crates/game/assets/manifest/` | 9 | every asset pipeline writes into the one file |
| `review/verdicts.jsonl` | 9 | append-only |
| `base/game.rs` | 8 | `Game`: one struct of 512 fields, one literal, one reset list in `build_world`, one list in `session::anchor`, one state hash |
| `audio/ambient/mod.rs`, `modes/tunnel.rs`, `tests/listen/main.rs`, `look.json` | 6–8 | a hub per kind of content |
| `docs/engineering/ARCHITECTURE.md` | 5 | prose that enumerates content (its `visuals` row names every `photo::*_tex`) |
| `golden/*.png` | — | 77 frames; the engine commits re-recorded all 77, the materials stages 1–3 re-recorded 32–65 each |

And the index: a plain `git commit` in the shared checkout once carried sixty
files of the materials remake under the Poolrooms' message (`3e30fef1`),
undone and made again with pathspecs. The rule is a skill's note, not a
mechanism.

**The causes.**

1. One file per registry or log, where every stream appends or edits a row.
   A conflict is the common case, and nothing in git knows the files are
   append-only (no `.gitattributes`).
2. `Game` as the one place for state: every stream adds its fields in the
   same four places.
3. One hub per kind of content: `visuals/photo.rs` (a static and a function
   per surface), `world/tables.rs` (`THEMED_ORDER`, `PLACER_THEME`),
   `audio/ambient/mod.rs`, `backrooms/src/main.rs` (60 flags in one
   `Options`), `assets/src/textures/build.py` and `sources.json`.
4. Binaries regenerated whole (`prop_meshes.bin`, `bodies.bin`,
   `car_*.bin`, the goldens): two streams that rebuild one cannot merge it.
5. One checkout and one index, because a worktree's own `target/` is 39 GB
   (77,000 files); and every test that walks the tree must learn to skip the
   worktrees inside it.
6. The per-frame stream: a draw added anywhere moves the frames after it.
   The grain left it in issue #14; the dust, the flicker and the creatures'
   animation phases remain, so every visual change re-records the frames
   that play.

## The plan

Six principles, each held by a check once it stands:

- **A file one stream writes is a file no other stream edits.** A registry
  becomes a directory, one file an item; a log appends in files of its own;
  the queue is one file a stream.
- **An append-only file merges as an append** (`merge=union`), and a test
  keeps the list of them equal to what the tools write.
- **State lives in its module.** `Game` stops growing (a ratchet), and what
  crosses a floor is asked of each module's state.
- **Content registers where it is made**: a family a module, a theme its
  placers, a tool its flags; and the docs name modules, not items.
- **A session works in a worktree of its own**, its `target/` a clone
  (APFS `clonefile`: 24 s for 42 GB, no space; cargo reuses it across the
  move, its path packages hashed relative to the workspace), and a commit
  that takes another session's files is refused.
- **A generated file is rebuilt, never merged**: a `merge=regen` driver
  runs the deterministic build on a conflict.

Each step is its own commit with the check green, pushed, this plan's
progress row in the same commit. Fixtures and goldens change only where a
step means them to, re-recorded with the reason.

## Milestones

| # | Milestone | Gate |
|---|---|---|
| C1 | **Merge mechanics.** `.gitattributes` (`merge=union` for the logs the tools append to: `perf/*.csv`, `review/*.jsonl`); `golden/ACCEPTED.md` and `recorded/ACCEPTED.md` become folders, one file an acceptance, written by `--accept` and the range, the old entries split | `tests/structure.rs` asks git for each append-only file's driver; the fast check |
| C2 | **The registries, one file an item.** `content.json` → `docs/plan/content/<id>.json`, read as a folder by the ledger test and `drift`; `MANIFEST.json` → `crates/game/assets/manifest/`, an entry a file mirroring the asset's path, its allowlists beside; `MILESTONES.md` → `docs/plan/queue/<stream>.md`, `MILESTONES.md` their index; `QUALITY.md`'s evidence and open issues a file a subsystem under `docs/plan/quality/` (the sweep stays, generated); `ARCHITECTURE.md`'s `visuals` row names modules | the fast check (the ledger and manifest tests, `drift`, every named path) |
| C3 | **A worktree a session, and a commit of its own.** `cargo xtask session start NAME` (the worktree under `.agents/worktrees/`, its `target/` cloned from the main checkout's, mtimes kept, without the hook's state and the scratch), `session list` (each one's state), `session end` (rebased onto `origin/main` when clean, the fast check, removed once its commits are on `origin/main`); the hook refuses a `git commit` that takes a file in another session's ledger | a worktree made by `session start` builds xtask in under a minute; the refusal, tested on ledgers of its own |
| C4 | **Golden sets, and the frames that play.** `golden/<set>/` (building, rooms, creatures, way in, cutscenes, ui, anomalies), each with its `shots.json`, `look.json` and accept folder, `shots` running every set and `--accept` writing to its own; the cosmetic per-frame draws (dust, flicker) keyed by the floor's anchor and the frame's number | every set as it was; a probe draw added in one subsystem moves no golden of another (counted before and after); the anchors and replay tests |
| C5 | **`Game` stops growing.** A ratchet in `tests/structure.rs` (no field added to `Game` without a reason there); the ambient timers (about a hundred) into `ambient::Timers`, reset by its `level_begins`; the rule in `DEVELOPMENT.md` | the fast check; `tests/anchors.rs`, `replay`, `loudness` unchanged |
| C6 | **Content registers where it is made.** `visuals/photo/<family>.rs` with a `surface!` macro; `assets/src/textures/recipes/<family>.py` each with its own sources, `build.py` walking them; the placers' run order declared in their theme crates; `backrooms/src/args/<tool>.rs` | the texture build byte-identical; every fingerprint unchanged; `--help` the same options; the fast check |
| C7 | **The binaries rebuild on a merge.** `merge=regen` for `prop_meshes.bin`, `bodies.bin`, `car_*.bin` and the compiled files (`cutscenes.json`, `lines.tsv`), the driver running the build that writes each; `session start` sets the driver in its clone | a merge of two branches that each rebuilt a bin ends in the rebuilt bytes |

## Progress

| # | Commit | Notes |
|---|---|---|
| C1 | `914ab7af` | `.gitattributes` gives the four bench histories and the two reviewers' logs `merge=union`; `tests/structure.rs` asks git for each (`append_only_logs_merge_as_appends`). `golden/ACCEPTED.md` (175 entries) and `recorded/ACCEPTED.md` (7) are folders, a file an entry split by its day and order, the folder reading as the old log; `cargo xtask shots --accept` and `range --accept` write a file named by the moment (`xtask::accept`), never another's (`acceptances_are_a_file_each`). Found on the way: `tests/structure.rs`' `text_files` already skips the three log folders, so the old entries' stale path to the playtest script was never checked and is left as it was |
| C2 | `b18d7fa2`, (this commit) | **The ledgers:** the content ledger (one `content.json`, 97 entries) is `docs/plan/content/<id>.json`, a file an entry named by its id; `drift` writes each entry's `passes` in its own file; the ledger test walks the folder and holds each file to its id. `crates/game/assets/MANIFEST.json` (237 entries) is `crates/game/assets/manifest/<asset path>.json` with the allowlists in `policy.json` (`xtask/src/manifest.rs`; props, bodies, textures, voices, cutscenes and the placement rules write their own entry); the test now holds `placement.json` to its entry too, as the manifest's `about` always said it did. Every skill and doc that named the two files names the folders. **The queues:** `docs/plan/MILESTONES.md` (395 lines, 30 streams) is `docs/plan/queue/<stream>.md`, eleven files (building, way-in, research-reading, facility, replays, structure, toolchain, visual-playtest, cutscenes, asides, concurrency), each with its blocks verbatim and its own *Done* rows, every line of the old file in exactly one (335 lines in, 335 out); `MILESTONES.md` is their index, edited only when a stream is added. **The scorecard:** `QUALITY.md`'s Subsystems rows (the Building's 12.6 KB on one line, its neighbours one line each) are `docs/plan/quality/<subsystem>.md`, sixteen files with the grade, the evidence and what is open; `QUALITY.md` keeps the grades' table (a link a row), the generated sweep, a *Caught by people* table the drift always meant to count (the section had never existed, so its count was always 0) and the history under a heading. Found on the way: the Building row's tail and the first line of the history's first entry were lost when the row was written on 2026-11-13 (`b72027a9` found the file so); the row is kept as it stood and the history's line rebuilt from the one after it. `ARCHITECTURE.md`'s `visuals` row (1.9 KB naming every `photo::*_tex`) names the modules; `photo.rs`'s own words list the surfaces |
| C3 | (this commit) | `cargo xtask session start NAME`: a worktree under the main checkout's `.agents/worktrees/NAME`, on a branch of its name from `origin/main`, its `target/` cloned file by file from the main checkout's (`clonefile` on APFS through `std::fs::copy`, the mtimes kept, without the hook's state, the scratch and cargo's temporary folder: 62,619 files, 46 GB in 16 s, no space until a file changes; cargo finds the cache fresh across the move, a path package's hash being taken relative to the workspace root, so xtask built in the new worktree in 11 s and the whole fast check ran there in 296 s on the first run). `session list` says what each holds (ahead, behind, dirty, idle, merged), `session end` (run there) rebases onto `origin/main` and runs the fast check, `--write` removing it once its commits are on `origin/main`, and `session prune` lists the merged, clean and week-idle worktrees wherever a tool put them (`--write` removes them). The `pre-bash` hook (`.claude/settings.json`, PreToolUse on Bash): a `git commit` in a checkout where another session has a ledger is refused when it would take a file that is not the session's own, a plain commit or pathspecs naming another's, and names the files and the way out; the parser and the ledger arithmetic are tested (`a_commit_is_found_with_its_pathspecs`, `a_commit_takes_only_its_own_files`). The rule the make-set skill learned at `3e30fef1` is a mechanism. Found on the way: `session list` shows the cars session's worktree gone (W25 and W26 pushed and it ended cleanly), `materials-s2` merged and idle, and the creatures session's stale worktree (`peppy-clover`, at `8846a4b1`, detached, merged, 37 days idle) where Claude Code puts its own, outside `.agents/worktrees/`: `prune` names it now, left for its owner |
| C4 | (this commit) | **The golden sets:** `crates/backrooms/tests/golden/` is six folders, a set a subsystem (`building/` 6 frames, `rooms/` 32, `creatures/` 25, `anomalies/` 7, `cutscenes/` 6, `way_in/` 2), each with its own `shots.json`, `look.json` and `ACCEPTED/`; `cargo xtask shots` renders every set and `--accept` writes into the shot's own (the frames moved, not re-recorded: 77 match); the ledger's `shots:NAME` and the calibration find a golden across the sets. The log before the sets stays at `golden/ACCEPTED/`, written to no more |
| C4, second | (this commit) | **The frames that play.** Measured first: one native draw added to the lamps' update moved 58 of the 77 goldens (17 over the threshold, 41 tiny), the spawn and zone views among them, because the dust and the lamps' flicker drew from the per-frame stream and every view plays a few frames. The two now draw from streams keyed by the frame (`rng::frame_stream`: the run's seed, the level, the game's clock, a salt of their own: all what an anchor keeps), so a replay finds the same stream at the same frame. The same probe now moves 3: `7_L6_storage_hall`, `seated_1m`, `seated_2m`, a creature's and the Loop figure's own draws, which the entities' rule keeps on the native stream and which an entities change should move. Every frame that plays was re-accepted (61 of 77 changed, in their sets' own logs: no pixel by more than 32 levels in the worst, the rooms and figures the same). Found on the way: with the cosmetic draws gone from the native stream every sound's noise started elsewhere, and two `listen` measurements that had passed on that alignment fell under their thresholds (`steps_sound_their_floor`, `the_one_behind_the_glass_is_heard_as_glass`; the knock beside a lamp lost a rap on one seed), so each of the frame's draws moves the native generator once, as the draw it replaced did: nothing else stands elsewhere for it. Measured right, the two had been flattered: their bed carried the director's drone, and a lamp's flicker dip; they now hold the drone, the ambience's events and the flicker out of the bed and take the best (a step) or the median (the glass) of three streams, in `tests/listen/steps_and_glass.rs` (the main file was at its size cap). What is left for a later pass: the creatures' idle wobble and the Loop's figure on the native stream, a change of their own |
| C5 | (this commit) | `Game` had 512 fields; 116 of them were the ambient cadences' timers (one a cadence in `audio::ambient::CADENCES`, reset by `reset_level_timers`, in no anchor). They are `audio::ambient::Timers` now, one field on `Game` (`amb_timers`), the cadences' closures reading through it: 395. `tests/structure.rs` `game_stops_growing` holds the count there (`GAME_FIELDS`), raised only in the commit that says why a field can live nowhere else, lowered when one moves home; `DEVELOPMENT.md`'s *Modules* says the rule. Found on the way: the engine commit the lab session pushed (`9ea3b27a`, a shadow's edge) left `gfx/metal/mod.rs` with a cast clippy refuses, so the fast check was red on `main`; the cast is gone here |
| C6, first | (this commit) | `visuals/photo.rs` (746 lines, every surface a static and a function, its module doc enumerating them all: ten commits in 17 days) is `visuals/photo/`: a family a module (`building`, `rooms`, `shared`, `pool`, `doors`, `blast`, `barricade`, `plant`), each holding its own photographs and words, a simple surface one line (`surface!`: its bytes and `fn <name>_tex()`), and `pub use` keeping every name where its callers found it; nothing decoded otherwise, every fingerprint and golden as it was |
| C6, second | (this commit) | `assets/src/textures/build.py` (3,213 lines: the engine and every family's recipes appended stage by stage, eleven commits in 17 days) holds the engine and the families not yet moved; a family's recipes are a module under `assets/src/textures/recipes/` (`from build import *`, the family's functions, `TEXTURES.update`), loaded by `build.py` last. The facility's runs moved first (`plant.py`: five textures, their private helpers with them); each rebuilt to the committed file, 0.00 levels, as `panel` did from the engine. Their manifest entries name the recipe among their sources |
| C6, third | (this commit) | The placers' two tables (`THEMED_ORDER`, 466 passes; `PLACER_THEME`, 441 placers) were the two lists in `world/tables.rs` every placer session edited at the point its placer runs: two sessions adding placers met in adjacent lines. Each theme crate now holds its own placers' run in `RUN` (a key each, spaced by ten: a new placer takes a free key between its neighbours and moves no other), and `cargo xtask placers write` makes the game's tables from them (`world/placer_tables.rs`, never edited by hand; `tests/structure.rs` holds the copy to the crates, as the cutscene bundle). The written tables are the old ones, line for line; every fingerprint as it was |
| C6, fourth | (this commit) | `backrooms/src/main.rs` held `Options`, 59 fields, and `parse_args`, 60 flags in one match (2,186 lines; the way in's session alone added seven flags in 17 days). The command line is `args/`, a tool family a module (`core`, `shot`, `tour`, `cutscene`, `bench`, `replay`, `save`): each holds the fields its flags set and its `parse`, `Options` their sum, `parse_args` trying each family's; `main.rs` is 1,804 lines. `tests/structure.rs` reads the modules for the list to `BUILD.md`; `--help` and a bogus flag answer as before |
| C7 | (this commit) | `tools/merge/regen.sh`, the clone's mergetool (set by `session start`): a file a build writes (`prop_meshes.bin`, `bodies.bin`, `cutscenes.json`, `placement.json`, `lines.tsv`, the voice WAVs) that conflicts in a merge or a rebase is rebuilt by `git mergetool -y` from the merged sources, each file's command in the script. Tried first as a `merge=regen` driver, as planned, and found wrong: git runs a merge driver before the worktree holds the merged sources, so a rebuild there reads one side's (the scratch repository's merged file came out as ours' bytes); a mergetool runs after, and the same repository gives the build of the merged sources, neither side's (`the_generated_files_merge_by_rebuilding`). Left out: the way in's `car_*.bin`, whose import is a session's hand work in Blender with no command to name, and `set.bin`, a bake of minutes |

## Left open

- The way in's `car_*.bin` and `set.bin` (`crates/jahamun/assets/`): their
  builds are a session's hand work in Blender (the cars' import, the set's
  bake of minutes) with no command the mergetool could name; they merge by
  hand, a rebuild after the merge. A command for the cars' import would let
  C7 take them.
- `build.py` still holds the families of photographs not yet moved to
  `recipes/` (the Building's, the rooms', the doors', the blast doors', the
  barricades'): each moves as its next session touches it, rebuilt to the
  committed bytes as the facility's did.
- `docs/design/LORE.md` (nine streams): the canon is prose two sessions may
  both change. The `lore-keeper` reads it, and a conflict there is a
  question to answer, not a merge to mechanise.
- `docs/plan/<TOPIC>.md` (17 streams on `WAY_IN.md`): a topic's plan is its
  stream's own, so two sessions on one topic still meet there. One topic a
  session at a time is the rule; the queue files (C2) make it visible.
- A topic's progress row names its commit as `(this commit)`; a queue per
  stream does not change that.
