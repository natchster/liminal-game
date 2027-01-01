# Development guide

## Workspace conventions

* **Layout.** A virtual workspace: every crate lives under `crates/`, named
  after its directory (the placer crates are grouped in `crates/placers/`,
  one per theme, with their kit and `placers` itself, which registers them),
  and project automation is the `xtask` crate. `cargo run` builds and runs
  the game (`default-members`); use `--workspace` for everything.
* **Shared settings** are declared once in the root `Cargo.toml`:
  `[workspace.package]` (version, edition, MSRV, license),
  `[workspace.dependencies]` (every external and internal dependency, used
  as `foo = { workspace = true }`), and `[workspace.lints]` (each crate opts
  in with `[lints] workspace = true`).
* **Lints.** A lint silenced in the code says why:
  `#[expect(lint, reason = "…")]`, which warns once the lint no longer
  fires, so a stale silence is found; `#[allow(lint, reason = "…")]` only
  where the lint holds in some builds and not others (the test helpers
  several test binaries share). What the whole workspace allows is in
  `[workspace.lints]`, with its reason, and is never repeated in the code.
  The workspace also holds the code to the current language's forms:
  names inline in format strings, `let … else`, `copied` for `Copy`
  values, nested or-patterns (and, by clippy's defaults, let chains,
  `is_some_and` / `is_none_or`, `is_multiple_of`, `as_chunks`).
* **The toolchain** is pinned to one release in `rust-toolchain.toml`
  (rustup fetches it; `rust-version` and CI name the same), because the
  game is held to its build: replays repeat only on the build that made
  them, and a canvas texture's stream is named by its painter's type name,
  which another compiler may spell differently. Moving it is a change of
  its own: the new release in the three places, the compiler's and
  clippy's new findings fixed, then the full check (goldens, the placers'
  fingerprints, reference levels, range, bench), with whatever it moved
  explained in the commit.
* **Automation in Rust.** `cargo xtask bundle` builds and signs the app and
  `cargo xtask check` runs the quality gate; add new tasks as modules of
  `xtask/src/` rather than shell scripts. The one exception is the trust
  tool (`.github/trust/trust.py`, Python's standard library): it decides a
  required check on GitHub's runners with nothing built (`docs/engineering/TRUST.md`),
  and its tests are the check's `trust` step.
* **Agent guidance.** `AGENTS.md` is the short map for coding agents (commands,
  invariants, definition of done), read by every harness in the mix (Zed's
  ACP agent for GLM, Kimi Code CLI, MiniMax Code, and whatever runs a
  DeepSeek model); `.agents/rules/*.md` hold rules that a harness loads
  only when files under their `paths:` are touched, and a session reads by
  hand where nothing loads them (`docs/engineering/TOOLING.md`, *Rules*).
  Keep both short, and move
  a rule into a test or lint when it can be checked mechanically.
* **Docs by kind.** `docs/` holds an index and four folders: `design/` (the
  game), `research/` (what it rests on, playtests included), `plan/` (the
  work: milestones, progress, the scorecard and the ledger) and
  `engineering/` (the code). A new doc or section goes where its kind is;
  `tests/structure.rs` keeps the root to the index and the folders, and
  every `docs/…` path named in the repository pointing at a file that
  exists (`docs/README.md`).
* **Skills and reviewers** (the inventory: `docs/engineering/TOOLING.md`; all written
  for this game and changed with it). `.agents/skills/<name>/SKILL.md` are
  the content playbooks (zones, props, creatures and their motion, anomalies, sounds, pacing,
  voices, blind visual review, re-recording, the drift sweep, GitHub issues
  under the maintainer trust, and a set apart from the game on the gfx layer,
  `make-set`); a new one is
  followed end to end by a fresh agent before it is committed;
  `.agents/agents/*.md` are read-only
  reviewers (`art-critic` with a checked-in memory of people's verdicts in
  `.agents/agent-memory/art-critic/`, `lore-keeper`, `level-analyst`,
  `audio-analyst`, `code-reviewer`). `tests/structure.rs` checks that the
  paths they name exist. A reviewer's brief is not tied to one model: the
  `mcode-critic` skill runs the art critic and the inspector on MiniMax's
  M4, headless through the mcode CLI, as a second reviewer of another
  model family — a measuring one, whose addendum holds both sides of a
  pair to the style's numeric bands and hunts the tiling, flatness and
  speckle no detector measures. It is the full rounds' reviewer, at high
  effort; a fast pass stays in the session's own family (`glm-vision`
  for a GLM session).
* **Blind reviews.** `cargo xtask ab prepare --before DIR --after DIR`
  writes every image pair twice, once in each order, under shuffled names
  (`target/xtask/ab/pairs/`, key hidden in `target/xtask/ab/.key.json`);
  `cargo xtask ab score ANSWERS.json --reviewer NAME` combines the two
  orders per image (a preference needs both; otherwise a tie) and appends
  the verdicts to `crates/backrooms/tests/review/verdicts.jsonl`.
* **Calibrating reviewers.** `cargo xtask calibrate prepare` damages ten
  goldens with the regressions the gates exist for (cartoon colour,
  washed-out light, a hole, smeared detail) and adds identical controls,
  then prepares them as blind pairs (the golden is the right answer, a tie
  for the controls). Give a fresh reviewer a copy of the pairs folder, then
  `cargo xtask calibrate score ANSWERS.json --reviewer NAME` reports
  accuracy and Cohen's kappa by kind and appends them to
  `crates/backrooms/tests/review/calibration.jsonl`. Once people's verdicts
  exist (`docs/research/PLAYTEST.md`), they are the truth a reviewer is held to.
* **Playtests.** `docs/research/PLAYTEST.md` is the script for sessions with fresh
  players (brief, silent observation, debrief, tension trace, one Enjoyment
  item, A/B by ranking); each session is a file in `docs/research/playtests/` from
  `TEMPLATE.md`, and its findings go into the verdict log, the critic's
  memory, `QUALITY.md` and the ledger.
* **Hooks.** Each harness wires its hook events to `cargo xtask hook <event>`
  through `.agents/hooks/xtask-hook.sh` (which calls the built binary
  directly so edits never wait on cargo's build lock; the wiring of each:
  `docs/engineering/TOOLING.md`, *Hooks*). Where a harness runs them:
  * before an edit: anything outside this repository, and the recorded
    fixtures, reference levels and goldens, are refused — the fixtures change
    only through REGEN / rerecord / accept — and so are the protected paths
    while the session works from others' words (`target/trust/task.json`,
    `docs/engineering/TRUST.md`);
  * before a shell command: a `git commit` is refused when it would take a
    file that is not this session's own edit, in a checkout where another
    session has uncommitted edits: a plain commit (one checkout, one index:
    `3e30fef1`) or one whose pathspecs name another's file. It names the
    files and the way out: pathspecs, or a worktree of its own
    (`cargo xtask session start`). A session with no ledger of its own is
    held to nothing (its shell edits are its own to check), and a checkout
    where no other session has a ledger commits as before;
  * after an edit: the file noted in the session's ledger (when it is code),
    and rustfmt on the edited `.rs` file;
  * on stop: `cargo xtask check --fast` in each checkout or worktree where
    this session's own edits are uncommitted and the code has not passed as
    it stands; a failure blocks the stop with its `ERROR` lines, at most
    three times in a row. A session with no uncommitted edits of its own is
    never stopped by others' work; one that has some is checked with all
    that lies beside them, and told which files are not its own. One check
    runs at a time in a checkout (`docs/engineering/TOOLING.md`, *Hooks*).
    The stop also sweeps `target/scratch/` of what is a week old and the
    build's unit folders no build uses, and a stop that passes names what
    else lies under `target/` that neither cargo nor the tools put there
    (`AGENTS.md`, *The target folder*);
  * on resume, after compaction: recent commits, uncommitted files and the
    roadmap's progress table are re-injected (`AGENTS.md` itself is re-read
    anyway). Where no hook runs (Zed's ACP agent, MiniMax Code's 10-second
    cap), the session reads the rule its change touches and runs `cargo
    xtask check --fast` itself before it says it is done.
* **The target folder.** `target/` holds what cargo and the game's tools
  write, and nothing else: three worktrees with a `target/` of their own and
  a season of scratch folders once held 30 GB beside the build's 60.
  Whatever a session makes to look at goes under `target/scratch/<name>/`
  and is removed when done (the stop hook sweeps what is a week old); a
  worktree goes in `.agents/worktrees/`, not under `target/`, and is removed
  once its branch is merged. `cargo xtask session start NAME` makes one on a
  branch of its name from `origin/main`, its `target/` a clone of the main
  checkout's (APFS `clonefile` through `std::fs::copy`: 24 s for 42 GB, no
  space until a file changes; the mtimes kept, so cargo finds its
  fingerprints fresh, and a path package's hash is taken relative to the
  workspace root, so nothing rebuilds for the move; the hook's ledgers,
  locks and scratch are not cloned), `session list` says what each holds
  (ahead, behind, dirty, idle, merged), `session end` (run there) rebases
  onto `origin/main`, runs the fast check and, with `--write`, removes the
  worktree once its commits are on `origin/main`, and `session prune` lists
  the merged, clean and week-idle ones (`--write` removes them).
  The build grows the same way, and the stop hook
  sweeps it too: cargo writes a unit (a crate's lib, a binary, a test) into
  `target/<profile>/build/<package>/<hash>/` and never removes one a later
  build superseded — a dependency added, a lock updated, a profile setting
  changed, and every unit downstream is built again into a new folder (a
  season of them held 20 GB beside the build's own). What is in use is read,
  not guessed: each unit's fingerprint records the hash of every unit it
  depends on, so a unit is in use while a unit in use depends on it, and a
  binary, a test or a check nothing depends on while a build wrote it within
  a month; `cargo xtask clean` lists the rest with its size, together with
  an incremental cache no build has touched as long (`--build`: those
  alone, to thin the build and touch nothing else). It also lists what
  else lies there, and `--write` removes it all (a registered worktree with `git
  worktree remove`, which refuses one with uncommitted work; a repository of
  its own is left and named); `xtask/src/clean.rs` holds the folders the
  tools write, and a test fails on a `target/` folder the repository names
  that it does not know. A bare `cargo clean` takes the tools' folders with
  the build (`target/xtask/hook/`, `target/voice/`,
  `target/texture-sources/`): thin a profile (`cargo clean --release`,
  `--profile dev`), never the whole. **What a build takes in memory**, on a
  14-core, 64 GB machine (measured 2026-12-27): a clean build of the
  workspace peaks at 4.5 GB of rustc summed, the `game` crate alone at
  3.2 GB in the dev profile and 1.9 GB in release — the dev profile's debug
  info is line tables for that (`debug = "line-tables-only"`: 2.35 GB, 44%
  less CPU, a profiler's lines kept); the test pool is the larger share (a
  test process 0.7 GB, the heaviest 2 GB, fourteen at once 10.2 GB), and it
  is bounded by memory as above; the release link with thin LTO stays under
  3.1 GB. **A feature reaches every pass that reads it**: the room probe was
  bound to the mirrored lighting pass and not the main one, and for a round no
  metal mirrored the room while the shader was right — when a look depends on
  a binding, dump what the pass reads (`OC_PLANAR_DUMP`, `OC_RG_DUMP`: raw
  RGBA16F at half resolution, read with numpy) before tuning the look. **A
  uniform grows into a free slot first**: a new `float4` row on `FrameU`
  (the post's grain) hung the GPU in a set's probe bake while the game
  rendered on, and the row was taken back for a spare component
  (`style.z`); when a row must be added, the layout test and every shader
  move together, and a set's bake is the first thing to run. **An empty
  slice is not a source**: a buffer sized for one element must not be
  written from a slice of none (the suns' buffer, a frame without suns: a
  segfault whose address was 0x4, the empty Vec's dangling pointer). Water that mirrors the room (`FrameSettings::planar`, the plane's
  equation; the Poolrooms set it, the game's water does not yet) costs a
  second G-buffer and lighting at half resolution: a frame's passes 22 to 25,
  its time a tenth more. Several sessions build and check at once in one checkout: the
  memory they take is the sum, and `target/` on disk grows by 12 GB a
  profile (a bare `cargo clean` once found 83 GB and 170k files: thin it).
* **Layering.** `engine` never depends on `game`; `game` never touches the
  window, Metal or CoreAudio devices directly; the executable glues them.
  This keeps the whole game runnable headless, which is what the tests do.
* **Modules.** One subsystem per folder in `crates/game/src` (see
  `ARCHITECTURE.md`); a folder's `mod.rs` documents what it owns. Game logic
  is written as `impl Game` blocks in the module that owns it, so `Game`
  stays one plain struct of state. One exception: each creature kind
  (`entities/hound.rs`, `entities/smiler.rs`, `entities/watcher.rs`,
  `entities/corner.rs`, `entities/reader.rs`, `entities/glass.rs`) is free functions
  (`think`, `animate`, `voice`, `call`, `place`) taking `&mut Game`,
  dispatched by kind from `entities/creature.rs` (`.agents/rules/entities.md`):
  a kind is its data and its own rules, not more methods on `Game`. Its
  `pose` takes no `Game` at all (its motion, what drives it, its mind:
  `entities::motion`), so the lab (`lab/viewer`) can call the same function.
* **State lives in its module.** A new field goes in its module's own state
  struct, and `Game` holds that one (`audio::ambient::Timers` holds the
  cadences' timers, `Vending` the machine's, `Assembly` the fog's): a field on
  `Game` itself is added in four places by every stream that adds one (the
  struct, `new_bare`'s literal, `build_world`'s resets, `session::anchor`,
  the replay's state hash), and two sessions meet there each time.
  `tests/structure.rs` (`game_stops_growing`) holds `Game` to the fields it
  has: a field that truly belongs on it raises the cap there, in the same
  commit, saying why; one that moves home lowers it.
* **Formatting and lints.** `cargo fmt` (settings in `rustfmt.toml`) and
  `cargo clippy --workspace --all-targets`; both should be clean before a
  change goes in.

## Determinism rules

Levels must be a pure function of `(run_seed, level)`:

* Inside a level build, take randomness only from `rnd()` and its helpers
  (`rand1`, `rand2`, `irand`, `choice`). Never use another RNG, the clock,
  hash-map iteration order, or anything left over from the previous level.
* Materials are shared: by the props of a level, and some across levels
  (`SharedMats`, made once a run). What differs from one thing to another
  is kept on the thing, never on its material, or a level comes out as
  whichever prop, on whichever level, touched the material first: how
  much a prop is worn by use is its meshes' own (`Node::use_wear`), and a
  material settled once (`look_settled`) is settled from itself alone;
  `tests/prop_wear.rs` builds levels fresh and after the level before.
* A cosmetic per-frame stream that must not move for another subsystem's
  draw draws from a stream keyed by the frame: `rng::frame_stream(key, ticks,
  salt)` (`key` = `Game::frame_key()`, the run's seed and the level; `ticks`
  = the game's clock; both what an anchor keeps, so a replay finds the same
  stream at the same frame). The dust and the lamps' flicker do (a probe draw
  added in the lights moved 58 goldens before, 3 after: the creatures' and
  the Loop's own draws, which an entities change should move). A stream that
  decides anything a creature or the director does stays on the native one.
* Code that runs per frame must draw from the native stream:
  `with_native(|| …)` or `native_rnd()`. What is made once and cached,
  whenever it is first needed, draws from a stream of its own
  (`with_own_stream`), never the native one: drawn there the first time
  only, it shifts every frame after it, so a level's frames hang on what
  the thread made before. `canvas_tex` does this for every texture (its
  painter's stream, from where the painter is in the code, its size and how
  many it has made since the level began; moving or renaming a painter
  repaints it, and a key a cache hides (a placer's name) would let a
  cached texture, painted once a thread, move the others' counts. What a
  level must not take from the levels before is reset in one place,
  `kit::level_begins`, and the placers' fingerprints start each placement
  with it and run it on a fresh thread too); `tests/story.rs`
  `a_levels_frames_are_the_same_whatever_came_before` holds it. A painter
  that works pixel by pixel may fill its rows on every core (`par_rows`)
  when each pixel is a pure function of where it is: its draws made before
  the loop, no canvas call in it. Canvas calls stay on one thread:
  CoreGraphics rasterizes a path a little differently while another
  thread rasterizes (a few pixels changed from run to run).
* A played sound draws too: `noise_burst` starts its noise from a point of
  the noise loop drawn from the native stream. A sound whose choices come
  from a stream of its own (what knocks at your cell going, from its
  visit's stream) passes that point itself (`noise_burst_from`) and builds
  the rest from oscillators, so playing it draws nothing.
* The native stream starts from the clock. A test whose outcome depends on
  per-frame draws (a creature's choices, the ambience's timing) seeds it
  first, `game::base::rng::seed_native(…)`, from its own seed; otherwise
  it passes or fails with the clock and with the tests run before it on
  its thread. To see that its thresholds are not one lucky seed, give the
  seed a shift you can set from outside (`PACING_NATIVE`,
  `AMBIENT_NATIVE`, `LISTEN_NATIVE`) and try several. `listen/main.rs`'s `start`
  seeds it from the floor's seed and level unless the test seeded it first
  (its own `seed_native` says so): one of its tests had been heard from
  the clock and failed now and then on a signature after the line it
  measured.
* Keep draw order stable: a new random draw in a placer shifts every later
  placer. If you change a placer on purpose, re-record the reference levels
  (below) and say so in the commit.
* A wall prop's size can change the walls. `settle_props` probes a wall's
  face across a wall prop's width; where a probe misses (a pillar's end, a
  partition's), the face is pinned to the tile edge, and that side becomes
  a wall a body meets. The reference levels record the settled walls
  (`counts.solidBoxes`, `counts.solidsHash`): a remodel that changes them
  has changed the level, not only its looks.
* Use `base::numeric` where exact results matter (`round_half_up`,
  `nan_min` / `nan_max`, `hypot2` / `hypot3`, `fmt_fixed`, `round_decimals`).
* **The clock is the game's.** A frame's step and `now_ms` (which timers,
  fades and the level card read) come from one integer, its interval in
  ticks of 1/65 536 s (`Game::advance_clock`, `clock_ticks`): exact in an
  `f64`, summed exactly, and what a recording keeps, so a replay reads the
  same step and clock as the frame it repeats. The headless tools step a
  fixed 1/60 s (`fixed_step_dt`) and set `now_ms` themselves.
* **A floor's start is an anchor.** Play enters a floor in one place,
  `Game::enter_level` (the door, the lift, a fall, the Stairwell's door,
  the end of her story), always from a scheduled step at a frame's start,
  and takes an anchor (`session::anchor`): what the floor and the frames
  after it read that a fresh game would not have (the save, the
  per-frame stream, the clocks, the settings and view, the keys held and
  the input's latches, what crosses floors unsaved, the soundscape's preset
  and hum, the dust and the pooled effects). Nothing scheduled on the floor
  before carries onto it. `tests/anchors.rs` holds it: a fresh game started
  from the anchor (with another stream), fed play's frames, stands in
  play's state after every one, for a door, the lift and a fall. A new
  field that crosses floors (a timer, a memory, a pool, a smoothing) goes
  into the anchor or is reset in `init_level`, or that test fails; and a
  cache made lazily draws from a stream of its own (a zone's reverb is
  seeded by its preset's name), never the per-frame one.
* **No hash order in the game's state.** A `HashMap`'s order changes from
  one run to the next; the workspace lint `iter_over_hash_type` makes a
  loop over one say why its order cannot matter (`#[expect(…, reason)]`),
  or use an ordered map.
* **The math is ours.** What decides a level or a frame takes its
  transcendental functions from `engine::dmath` (`x.dsin()`, `datan2`,
  `dexp`, `dpowf`…, in every prelude): CORE-MATH's correctly rounded
  results, the same on every Mac, macOS and compiler. The system's libm
  is not correctly rounded (on the reference Mac `sin` misses on 4% of
  inputs, `tan` on 38%) and may change with an update, and `powi` is
  whatever LLVM makes of it; `dpowi` is products in a fixed order and
  `dhypot` is `√(x² + y²)`, both exact by IEEE 754. `clippy.toml` forbids
  the std methods; only the sound's synthesis (`engine::audio`) and xtask
  keep them, each saying why. CORE-MATH is C, built for ARMv8.4-A
  (`TARGET_CPU` in `.cargo/config.toml`), what every Apple Silicon Mac
  runs: unset, it is built for the building Mac's CPU, and a bundle made
  on a newer one could hold instructions an M1 lacks. A loop of them per
  sample or per vertex costs: a correctly rounded `sin` takes about 18 ns
  (the system's 7); a decay is a running product, not an `exp` a sample
  (`make_ir_data`).

## Adding a placer

1. Write `pub(crate) fn place_things(g: &mut Game, dist: &[i32])` in a module
   of its own, `crates/placers/placers_<theme>/src/things.rs`, its theme the
   one it will have in `PLACER_THEME` (`use game::prelude::*;` brings the scene, geometry, material, kit and
   random helpers). The placers' own helpers (noise, canvas fills, picks
   of open and wall tiles, parts put on a group) are in `placers_kit`
   (`noise`, `paint`, `place`, `geometry`): use them, never a copy. (Some
   painters are still copied between themes, where keeping one copy would
   repaint the others' textures: queued in `docs/plan/MILESTONES.md`.) Pick candidate tiles from `g.tiles` / `dist`, build the
   meshes, add them to `g.world`, and register animators (`g.animate`) or
   interactables (`g.interact`) if it moves or can be used.
2. Declare the module and register it in the theme crate's `lib.rs`
   (`mod things;`, `r.push(("place_things", things::place_things))`). A
   helper it shares with others of its theme goes in `shared.rs`; with
   another theme's, in `placers_kit`.
3. Add `(key, "place_things")` to the theme crate's `RUN` (in `lib.rs`) at
   the point where it should run: the key is its place among all the themes'
   passes, every key spaced by ten, so a new placer takes a free key between
   its neighbours and moves no other; its theme is the crate's. Then
   `cargo xtask placers write` writes the game's two tables
   (`crates/game/src/world/placer_tables.rs`: `THEMED_ORDER`, `PLACER_THEME`),
   which are never edited by hand (`tests/structure.rs` holds them to the
   crates).
4. `cargo test -p placers_<theme>` runs the crate's smoke tests (12 seeds × 24
   repetitions, every animator and interactable exercised).
5. `REGEN=place_things cargo test --release -p placers --test fingerprints`
   records what it makes (four runs on the smoke levels); it refuses to
   record if any placer it does not name changed (`REGEN=1` records any). Each theme crate's `register()` is in
   `placers::register_all`.

## Tests and reference data

* `cargo xtask check` is the gate: `cargo fmt --check`, clippy with
  `-D warnings`, the whole test suite and the golden frames (`shots`), each
  step's output written to `target/xtask/check/<step>.log` and summarised as
  one `ERROR <step> …` line per problem. `--fast` skips the slow suites that
  play levels for minutes (`pacing`, `listen`, `playthrough`, `loudness`,
  the material lint); `--only fmt,clippy` runs a subset. The tests run on a
  pool (`xtask/src/testpool.rs`): every test a process of its own, as many
  at once as the machine has cores and its memory allows (a test process
  holds 0.7 GB, the heaviest 2 GB: the pool takes at most a quarter of the
  machine's memory, and no more than is free now less 4 GB for the rest —
  another session's check, a build, the IDE — at 1.6 GB a worker, never
  fewer than two; fourteen at once had summed to 10.2 GB), the longest
  first by the last run's
  times (`target/xtask/check/test-times.tsv`), so the suite takes about its
  longest test, not the sum of its binaries (the fast suite went from about
  17 minutes to about 3). A test that plays many floors runs them side by
  side on threads of its own (`beatable`'s runs, `usable`'s floors,
  `glass`'s floors and trials, the arenas' trials, the weathers of a run,
  the sweep's floors, the doors' floors, the asides' runs), each floor and
  trial seeding its per-frame stream so it plays the same on any thread —
  a few threads, a chunk of the jobs each, the helpers shared in
  `tests/common` (`chunks`, `each_floor`, `new_game`): one thread a job held 72
  built levels at once, the suite's peak of memory (9 GB) for no speed
  (8 threads and 72 jobs run it in half the time, at 2.5 GB). A test that
  holds whole games holds four at most, where it holds them at all (the
  pool is as wide as the machine already; more than four squeezes the
  single-threaded tests beside them). A test that
  plays a level with sound but never listens to it (the asides) renders
  the graph at a quarter of 48 kHz — a quarter of the DSP, the same
  seconds on the clock, the engine resampling the 48 kHz buffers into it;
  the audio's own gates (`listen`, `ambient`, `loudness`, `audio_smoke`)
  render at 48 kHz. The pool asks every binary
  for its tests at once (a binary just built is checked by the system at
  its first launch, about 0.8 s each, and there are 90), and keeps the
  times of the tests there are, so a test split or renamed leaves no time
  behind to order the queue by.
* **Textures are painted on demand in tests.** A floor's build was four
  fifths painting (measured with `sample` on nine floors of the rooms:
  83% of the main thread inside `canvas_tex`, CoreGraphics filling
  gradients and paths), and almost every test that builds floors (a
  creature's counter, a barricade, an aside, a vending machine) never
  looks at a pixel. A canvas texture made on a thread that paints on
  demand (`engine::texture::paint_on_demand`, the default) keeps its
  painter and its stream's seed, and paints when its pixels are first
  read (`Tex::image`, the renderer's upload: `engine::texture::resolve`;
  a texture written whole drops its painting, `cancel_paint`). The
  game's executable paints at once (`main` sets it), so play never waits
  on a painter, and the bench, the goldens and the headless tools draw
  and measure as before. Painted later, a texture has the same pixels:
  its seed is its place among its painter's textures as it was made
  (`world_levels` `a_floor_painted_on_demand_has_the_pixels_of_one_painted_at_once`,
  each floor on a fresh thread, alone: two threads drawing at once
  rasterize differently), and the placers' fingerprints read theirs
  through the same path. The pixels still differ from one Mac to another
  (the fonts, their smoothing: text canvases), so the fingerprints'
  file names the machine it was recorded on (`# machine`), and off that
  machine the comparison is advisory, as the goldens' is
  (`xtask shots`): the gate is the recording machine's run, and the
  hosted runners of the check say so instead of failing. So a painter owns what it paints with
  (`'static`: a `move` closure); a draw that is only lent paints at once
  (`canvas_tex_opt_now`). The fast suite's test work fell from about
  3,700 to about 1,000 s (four floor-building tests alone: 25 → 3.7 s,
  17 → 2.9 s, 30 → 1.2 s, 36 → 6.3 s), its test step with nothing to
  rebuild to about two minutes.
* **Tests are built without link-time optimisation** (`Cargo.toml`'s
  `fasttest` profile: `release` with `lto = false`; `testpool::PROFILE`).
  After a change to the game crate a check relinks about 85 test
  binaries, and with thin LTO each ran it over the whole game: 377 s of
  the test step and 4,610 s of CPU, 39 s and 347 s without; the fast
  check's test step after such a change 519 → 151 s. The tests come out
  the same (Rust contracts no float operation, so inlining across crates
  moves no bit; the whole suite passes against fixtures recorded under
  `release`) and run about 12% longer (the fast suite's test work 1,234 →
  1,384 s). The game, the goldens, the bench and every tool that runs the
  game keep `release`. A test the check names is rerun as it says:
  `cargo test --profile fasttest -p game --test x`; `--release` gives the
  same answer after relinking with LTO, and re-recording a fixture works
  under either.
* `cargo test --workspace --profile fasttest` runs every test directly.
* **Golden frames.** `cargo xtask shots` renders 70 fixed frames headless
  with `--fresh` (each creature at 2, 4 and 8 m and its death scene; the
  anomalies' figures in their own places: the staff, the shadows, the
  seated man of the Loop; the cutscenes at a time of their clocks: the way
  in, the shaft's black, a death's fall; the spawn view of nine levels and one view per zone purpose or place, which together
  cover every purpose, weather and anomaly, and every purpose of two deep floors, `DEEP`, seed 7's level 6 and 4242's 13) and compares them with
  `crates/backrooms/tests/golden/<set>/`: a folder a set, a set a subsystem
  (`building/`, `rooms/`, `creatures/`, `anomalies/`, `cutscenes/`, `way_in/`,
  each with its own `shots.json`, `look.json` and `ACCEPTED/`), so a session
  that changes one thing re-records and logs in its own set, never beside
  another's (`docs/plan/CONCURRENCY.md`, C4). With `--fresh` a frame is the same bit
  for bit on the same machine, so identical pixels pass; otherwise ꟻLIP
  reports the mean, 99th percentile and worst 32×32 tile and writes an error
  map to `target/xtask/shots/<name>-diff.png`. Each frame's look statistics
  (colourfulness, luminance, contrast, deep-shadow share) are held to
  anchors in `look.json`, frame by frame and as a median over the set (a
  change of light moves every frame a little). After an intended change,
  look at the frames and error maps, then
  `cargo xtask shots --accept NAME,…|all --reason "…"`; look anchors move
  only with `--accept-look … --reason "…"`, so re-accepting frames never
  hides a slow slide toward bright, saturated frames. Every acceptance is
  a file in its set's `ACCEPTED/` (named by the moment: two sessions that
  accept on one day never append to one file). Goldens bind to the Mac model and macOS
  version in the set's `shots.json`; elsewhere differences are advisory. (They are
  480×300 and live in the repository; an unchanged frame adds nothing to the
  history.)
* **Expressive range.** `cargo xtask range` builds 96 levels (12 seeds ×
  levels 1–6, 9 and 13: the Building, the rooms' first floors and two deep
  ones) with `backrooms --metrics` and measures each on properties
  other than the generator's inputs (`level_metrics`: loops, dead ends, depth
  from spawn, integration, room size, sightlines, light and prop density,
  themes per zone, dark share, grime). It compares the set with
  `crates/backrooms/tests/recorded/range.json`: the energy distance with a
  permutation test catches drift (p < 0.01), and a measure whose spread
  halves or doubles catches sameness or chaos. It writes
  `target/xtask/range/report.md`, three scatter plots and a seed archive
  (`target/xtask/range/archive.json`: per cell of depth × light density, the level with the
  longest views). `--look` also renders every zone view of four runs and
  holds each purpose to its `STYLE.md` band. After an intended change to
  generation, read the report and the plots, then
  `cargo xtask range --accept --reason "…"` (logged in
  `tests/recorded/ACCEPTED/`). Part of the full check.
* **The art bible as a gate.** `docs/design/STYLE.md` ends with a JSON block of
  look bands: a colourfulness ceiling for every frame, a luminance ceiling
  for level views, and a band per zone purpose. `cargo xtask shots` holds the
  goldens to it, so a purpose whose view drifts out of its band fails even
  when its frame and look anchor are re-accepted.
* **A file a build writes is rebuilt on a merge.** `prop_meshes.bin`,
  `bodies.bin`, `cutscenes.json`, `placement.json`, `lines.tsv` and the voice
  WAVs are deterministic builds; two streams that each rebuilt one cannot
  merge its bytes, and a merge driver cannot rebuild it (git runs drivers
  before the worktree holds the merged sources). So they conflict as any
  binary, and the clone's mergetool rebuilds them from the merged sources:
  `git mergetool -y` (`tools/merge/regen.sh`, which names each file's
  command; `cargo xtask session start` sets it up). What the build writes
  beside the file (the manifest's entries) is committed with the merge.
  `tests/structure.rs` holds the list of files to the script's commands, and
  proves the mechanism on a repository of its own.
* **The content ledger.** `docs/plan/content/` lists every content family
  (creatures, anomalies, zone purposes, prop themes, sound) with the checks
  it must pass; `tests/structure.rs` fails when the code has content the
  ledger lacks, or the ledger names a check that does not exist. Grades and
  the grade of each subsystem is in `docs/plan/QUALITY.md`, and its evidence and
  open issues in `docs/plan/quality/<subsystem>.md` (one file a subsystem: a
  session edits its own).
* **Material lint.** `crates/backrooms/tests/materials.rs` builds six levels
  and checks every lit, opaque, non-glowing material's effective albedo
  (colour × mean of its map, linear): brightest channel 0.008–0.87,
  saturation ≤ 0.985, and no opaque material on a mostly clear map. The
  props' look pass (`visuals/prop_look.rs`) keeps settled props inside; the
  lint guards everything else and the pass itself. Exceptions live in
  `EXEMPT` with a reason; `--nocapture` prints the distribution.
* `crates/game/tests/fixtures/` hold recorded reference data for the game's
  subsystems; the tests compare against it with tight tolerances. What is
  left of the old creatures' reference (`entities.json`: the shared
  steering, the staff's limb solver, its tables) is pruned to what is read
  by `REGEN=1 cargo test --release -p game --test entities`. The creatures
  of the redesign are held by their rules (`tests/creatures_rules.rs`, one
  test a line of `docs/design/ENTITIES.md`), their arenas
  (`tests/creatures_arenas.rs`) and where they live (`tests/ecology.rs`);
  the anomalies' bodies by `tests/anomaly_bodies.rs` (`REGEN=1` rewrites
  `assets/src/creatures/rigs.json` after a rig changes).
* `crates/backrooms/tests/reference/` hold 20 recorded levels. If a change is
  meant to alter level generation, rebuild those levels with
  `backrooms --dump-level DIR --seed S --levels …` and review the
  difference before replacing them.
* The core props' fixtures (`core_props_head.json`, `core_props_builders.json`
  for the first half and the builders, `core_props_tail.json` for the second
  half: its hand-off state, the builder calls, the world it builds and a
  scripted session) re-record from the current code with each case's inputs
  kept, through the steps their tests take:
  `cargo test --release -p game --test core_props_head -- --ignored rerecord`
  and `cargo test --release -p game --test core_props_tail -- --ignored rerecord`.
  On unchanged code each reproduces every value its tests read. The
  Stairwell's recording is the old game's but for its doors, the asset
  pipeline's (`docs/plan/DOORS.md` D2): `cargo test --release -p game
  --test stairwell -- --ignored rerecord_doors` writes the build's tree and
  each enter's bottom from the build as it is; only the doors may move.
* The level-generation fixtures re-record themselves from the current code
  (keeping each case's seeds and query points); run the ones a deliberate
  change affects, then review the diff:
  `cargo test --release -p game --test archgen --test world_queries --test world_build -- --ignored rerecord`
  and `cargo test --release -p backrooms --test reference_levels -- --ignored rerecord`.
* `crates/backrooms/tests/level_sweep.rs` checks generated levels through
  the real collision geometry (a few fixed seeds, then 12 proptest cases;
  `SWEEP_CASES=500` for a long sweep): spawn is clear, the exit can be walked
  to, every open tile is reachable by a player-sized body (a flood fill over
  a 0.25 m grid with `circle_hits_wall`) unless a barricade closes it off (by
  design: a barricade keeps spawn → exit solvable and every pickup in reach,
  and may close off anything else; `docs/design/PROPS.md` 2), every pickup can be
  reached, and a level built after another is the same as one built alone.
  Failing cases are saved in `tests/level_sweep.proptest-regressions`
  (commit it). The ignored helpers `census` (pocket statistics over fixed
  seeds, or `SEED=… LEVEL=…`), `show_pocket` (an ASCII map around a
  tile) and `dump_tiles` (what each part of `circle_hits_wall` says at
  probed points, and the tile grid, prop blocks, solids or sweep cells of
  a region) help when it fails. `tests/barricades.rs` holds each barricade to
  its opening (it seals it, fits under the ceiling, and the floor stays
  whole round it).
* `crates/backrooms/tests/structure.rs` checks the conventions mechanically
  and says how to fix a failure: the engine never depends on the game and
  the game on no platform crate; level-build code takes no clock or foreign
  randomness; every themed placer has a theme; every creature has goldens
  and behaviour tests; no source file passes 2,400 lines; paths named in the
  docs exist; the fast check skips only tests that exist; no file names the
  earlier version the game grew from, nor carries its development rounds'
  tags (`nothing_names_the_earlier_version`, its few citations listed with
  their reasons).
* `crates/game/tests/zone_purpose.rs` checks the zone purposes and regions
  as properties (one purpose per area, themed placers only see welcoming
  floor, regions never cut through a room, determinism).
* `crates/backrooms/tests/playthrough.rs` plays whole runs; run it with
  `--nocapture` to see the per-level walking times.
* `crates/backrooms/tests/pacing.rs` plays levels with death on, with a bot
  that behaves like a cautious player, and logs the director's phases
  (`--nocapture` prints each run's calm → build → peak → relax sequence,
  close calls and deaths). It seeds the native stream from each level's
  seed, so a run is the same each time; `PACING_NATIVE=k` shifts it to see
  the spread, and `PACING_DEBUG=1` prints each creature's last mode
  changes and the director's log. On the Building's floors
  (`the_building_paces_its_floors`) a bot crosses each floor to its door at
  the playthrough's pace and shelters in the nearest cell at each siren:
  the log has the self-assembly's phases, when the door was reached and
  how many sirens a floor met on the way.
* **Nothing automated sounds through the speakers.** The output device is
  off unless the windowed game turns it on: `engine::audio::DEVICE_OUTPUT`
  starts false, and `main` turns it on in one place, after every headless
  mode has returned and just before the window opens. So a headless mode
  added later is silent without having to remember to be. On top of that:
  - `cargo xtask` sets `BACKROOMS_SILENT=1` for everything it runs.
  - A test binary can't open the device, even through the game's
    `audio_init`.
  - A test makes its context with `AudioContext::new_silent()` (real time,
    nothing heard, nothing rendered: what it is sent is dropped) or
    `new_offline()` (rendered on demand, `render_offline`), never
    `AudioContext::new()`. A test of the sound itself renders it offline:
    on the silent clock a panic in the render cannot fail it
    (`audio_smoke.rs` and `ambient.rs` had tested nothing so).

  `tests/structure.rs` (`automated_runs_never_open_the_output_device`),
  the engine's `the_speakers_start_off` and `audio_smoke.rs` hold this.
* **A build of an older commit plays aloud.** Commits before `03e4b80`
  (2026-11-08) have no speaker guard: they open the device in every mode,
  `--bench` included, and ignore `BACKROOMS_SILENT`. Before building one
  (a bisect, an A/B of an old binary), take the guard in first:
  `git -C <worktree> cherry-pick -n 03e4b80`. Commits from then until the
  guard was made opt-in honour `BACKROOMS_SILENT=1`, so run them under it.
  A bisect of the bench in November 2026 played the creature pack through
  the speakers this way.
* `crates/backrooms/tests/listen/` renders the game's audio offline and
  writes each run to `target/listen/*.wav` with a loudness timeline
  (`*.png`, dB per 50 ms window, red marks at events): listen to them after
  a change to the sound. Its checks are measured against the room's bed,
  in the band a sound is heard in where the bed is a hum: within a few
  metres of a lit lamp the ballast's 120 Hz series fills the bed under
  1.2 kHz, and over the whole mix it outweighs what a person hears above
  it (`a_knock_is_heard_beside_a_lamp`; in a cell, beside its own lamp,
  `what_knocks_is_heard_going`, where the whole mix rose as much in the
  same seconds with the going silent).
* `crates/backrooms/tests/loudness.rs` measures three level renders to EBU
  R128 (the `ebur128` crate): integrated loudness within 1 LU and loudness
  range within 3 LU of `tests/recorded/loudness.json`, true peak at or
  below −1 dBTP, and no one-shot ambient event twice within 8 s. The
  per-frame randomness is seeded, so the numbers repeat exactly. The mix sits
  near −30 LUFS integrated, quiet by design (published game targets of −23
  or −18 LUFS assume dialogue and music); the gate holds it where it is.
  After an intended change to the mix, listen to the `listen/` renders,
  then `cargo test --release -p backrooms --test loudness -- --ignored rerecord`.

## Surfaces that repeat

A photographed surface laid in world space repeats every few metres, and
where its two edges differ the repeat shows a line - a border of the
texture, the picture's fault `tiled` (the triage kinds: `.agents/skills/
triage-shot`). Three rules hold it:

- **The texture meets itself** where it is made: `assets/src/textures/
  wear.py` `room_photo` blends each photograph periodic before anything is
  drawn on it; a line meant for a tile's edge (a saw-cut, a seam pressed
  down, a formwork's joint) is centred on the boundary between two pixels
  (`(x + 0.5) % pitch`), never on the first pixel, or the repeat's two edges
  sit a half pixel apart; a run of joint has one tone down its length and the
  same joint at both of the texture's edges. `crates/game/tests/
  surface_seams.rs` measures every surface in `visuals::photo::
  PHOTO_SURFACES` and `ROOM_SURFACES` - the first and last three columns
  and rows, against the surface's spread of light - on every axis it repeats;
  an axis a surface lays out once down a wall (a skirting, a band at the
  floor, a storey's windows) is named there with its reason. A new surface
  goes into one of those two tables, or the test does not see it.
- **The game lays it so it does not wrap where it must not**: a texture whose
  width is a passage's is mapped once across the passage, never at a world
  scale that wraps it (the corridor's floor, `world::corridor::floor_strip`,
  its `#[cfg(test)]` holds the strip's two ends together); a wall that runs
  to a front stops short of it, or two coplanar faces fight along the jamb.
- **A tone that drifts**: every instanced surface piece the rooms lay
  (floor tiles, ceiling tiles, wall pieces) takes `world::arch::
  surface_tint_at`, a value noise over a 5 m lattice, a few parts in a
  hundred either way, the same every run (a hash, no stream). A photograph's
  wear comes round with every repeat; the drift breaks the rows, as a
  room's light and its years do. `add_instanced_tinted` is the call; a
  placer that lays a photographed surface in instances uses it too.

## Assets

The embedded meshes are built from the Marmor-Pipe scripts in
`assets/src/marmor/` and the bpy scripts in `assets/src/blender/`, the
photographed textures from the scripts in `assets/src/textures/` (see
`assets/README.md`):

* `cargo xtask assets props [--batch …]` builds the props, the Marmor
  families (`assets/src/marmor/props/<theme>/<family>.marmor`) and Blender's,
  and compares every part with `crates/game/assets/prop_meshes.bin` by its
  decoded geometry; `--write` (a full build) replaces the file, keeping the
  bytes of unchanged parts. The build repeats exactly: every part's
  randomness is seeded from its name and noise vectors come from
  `propkit.noise3` (`mathutils.noise.noise_vector` differs in every Blender
  process). 123 *frozen* parts, built before that, keep their stored shapes
  until a deliberate `--rebuild-frozen` with re-recorded prop fixtures.
* The Marmor families (`xtask/src/marmor.rs`; the contract
  `assets/src/marmor/props/README.md`): the kit (`assets/src/marmor/kit.marmor`)
  prepended, every part's shading appended (what `propkit.finish` gives:
  `smooth(35)` with Blender's weighted normals), `marmor eval --strict`, and
  the `.glb` (Y-up: the game's own frame) packed as the batch JSON is; a
  `<part>__frame_<kind>` part holds the frame's bounds, and a part whose last
  op is `noisy(…)` is exported clean and displaced by
  `assets/src/marmor/noise.py` in Blender with propkit's own Perlin and
  `finish`, so a ported part keeps its shape. **Why Marmor** (2026-12-26, on
  the pilot family, Blender 5.2.2 LTS against Marmor 0.7.0 on an Apple
  Silicon Mac): the same geometry (the fin and the cap byte-identical in
  their packed corners, the seat within 10° of normal on a rim bevel, the
  noisy slab's positions identical to the OBJ's micrometre), 150 ms against
  638 ms per family build (Blender's startup; its kernel is fast per op: a
  bevel 1 ms, a boolean 2 ms, a finished part 4–15 ms), strict (every part a
  watertight solid; overlapping shells refused, so propkit's free `+` becomes
  `join` or a union, with its triangles), and deterministic (byte-identical
  across runs). The creatures keep Blender (MakeHuman, cloth, bone heat:
  simulation, which Marmor does not do), and the props' noise with them.
  Marmor is built once from its pinned tag (`marmor.rs`, `TAG`) into
  `target/marmor/` (`$MARMOR` or the path first), as MakeHuman's files are
  fetched; the families move one at a time (`docs/plan/PROPS.md`, *The
  Marmor migration*).
* `cargo xtask assets textures [--write]` builds the Building's photographed
  surfaces (`crates/game/assets/textures/`) with
  `assets/src/textures/build.py` from the CC0 photographs listed in its
  `sources.json` (each checked by its SHA-1) and compares them; `--write`
  replaces them and records their fingerprints. It needs a Python with
  Pillow, NumPy and SciPy (`$PYTHON`). A family's recipes are a module of
  their own under `assets/src/textures/recipes/` (`plant.py` was the first:
  `from build import *`, then the family's functions and
  `TEXTURES.update({...})`), loaded by `build.py` last; a new family is a
  new file there, never a line in `build.py`, which holds the engine and the
  families not yet moved (`docs/plan/CONCURRENCY.md`, C6).
* `cargo xtask assets creatures [--only …] [--write]` builds the creatures'
  bodies (`crates/game/assets/bodies.bin`: each a skeleton and the meshes
  bound to it) with `assets/src/creatures/build.py`, which runs every
  `body_<name>.py` in Blender headless; the bodies that were people start
  from MakeHuman's CC0 base mesh and targets, fetched once and checked by
  their SHA-1 (`assets/src/creatures/sources.json`). The build repeats byte
  for byte. The game builds a body with `entities::body::build_body`.
* The old creatures' meshes (`creature_meshes.bin`; the Borrowed House's
  shadows still wear their body, `shBody`, and the Stairwell's face is its
  `stairFace`) are kept as stored: their
  Blender scripts (`assets/src/blender/creatures.py`, `skinned.py`,
  `skin_*.py`) build over rest-pose rig dumps that nothing here writes, so
  no command rebuilds the file. It goes when the last part still used moves
  to a new body (`docs/design/ENTITIES.md`).
* `crates/game/assets/manifest/` records each file's sources, generator,
  licence and fingerprint; `tests/structure.rs` fails on a file whose
  fingerprint changed without its entry, a licence or generator not on the
  allowlist, or a generative model not allowed (non-commercial or
  territory-limited weights).
* `crates/game/tests/asset_lint.rs` lints every part (indices, bounds,
  normals, slivers, distance from its frame, the triangle budget from
  `propkit` or its batch script, skin weights) and keeps
  `crates/game/assets/parts.tsv` current; after a mesh change,
  `REGEN=1 cargo test --release -p game --test asset_lint` rewrites the
  table so the diff shows what changed.
* The cutscenes (`docs/design/CUTSCENES.md`) are TOML sources in
  `assets/src/cutscenes/`, compiled by `cargo xtask cutscene write` into
  one bundle (`crates/game/assets/cutscenes.json`, every field written
  out) after the game's rules have passed on a copy
  (`backrooms --cutscene-check`); a bundle that is not what its sources
  compile to fails `cargo xtask cutscene check` and the fast check
  (`the_bundle_is_what_the_sources_compile_to`). Before writing, `cargo
  xtask cutscene preview ID [--stage S]` plays the sources as they stand
  on each of the cutscene's stages and writes its frames, a contact sheet,
  its timeline and its contract under `target/xtask/cutscene/ID/`. The
  contract suite (`cargo test --release -p backrooms --test cutscenes`)
  holds every cutscene of the bundle to the contract on each stage:
  played, skipped, paused, and at 30, 60 and 120 frames a second.

## Performance and replays

* `cargo xtask bench` times twelve levels headless (build, load plus first
  frame, CPU update and Metal GPU time per frame along a fixed path, draw
  calls, triangles; medians of three repeats) against the budgets in
  `docs/engineering/PERF.md`, and looks for lasting steps in `perf/history.csv` (a
  change-point search with a permutation test, once eight runs are on
  record). Record a run after any change to rendering, level building or
  per-frame code, and commit the history with it; the full check runs
  `--no-record`.
* `crates/backrooms/tests/replay.rs` records a bot's inputs, replays them in
  a fresh game and compares a hash of the state (player, creatures,
  director, world; `game::replay`) after every frame: a
  nondeterminism shows at the frame it enters. Each run gets its own thread,
  because the caches and the per-frame random stream are thread-local.

## Personas, run analysis, telemetry

* `crates/backrooms/tests/personas.rs` plays three levels with death on as
  an explorer (heads for space it has not seen; coverage heatmaps in
  `target/personas/`), a rusher (sprints for the exit) and a hider
  (crouches in the darkest dead end), walking a 0.25 m grid of where a body
  fits; the explorer and the rusher light their lamp in the dark and put it
  out under the panels, the hider puts it out once settled. A death names
  its cause and the creature (`PERSONA_DEBUG=1` prints each creature's last
  mode changes and the director's log; `PERSONA_TRACE=Explorer:4242` traces
  the stalker every 2 s: its distance, mode, line of sight, your light). Oracles: never outside the world, never stuck over 12 s, the rusher
  reaches the exit, no death in the first 20 s. Then the director's log
  (`Director::log`: phases, the stalker's signs, stings, notices, strikes,
  deaths) of every run is held to the shape of the fear: a peak at most
  60 s, a relief at least 8 s, the same sign at most 8 times in a row,
  signs followed by a chase between 5% and 95% of the time, at most 6
  stings a level. The report is `target/personas/report.md`.
* `backrooms --record FILE` records a whole session (`OCREPLAY`: each
  frame's interval in clock ticks and its input, the state every 60
  frames, each floor's anchor, a telemetry row a second, the director's
  events); in any session F9 (or the pause list's Record) records any
  stretch into `~/Library/Application Support/Backrooms/replays/`;
  `backrooms --replay FILE` plays it back exactly and takes tension marks
  (↑ / ↓) into `<FILE>.trace.json`; `--replay-verify FILE` replays every
  segment headless and compares every kept state; `--dump-replay FILE`
  prints it as JSON; `cargo xtask heatmap FILE…` draws where players went.
  The format and what makes it repeat: `docs/engineering/REPLAYS.md`; for
  playtests, `docs/research/PLAYTEST.md`. `tests/replay.rs` proves a
  recording survives its file and replays to the same states.

## Continuous checks

* **CI:** `.github/workflows/check.yml` runs `cargo xtask check --fast` on
  every push and pull request on GitHub's macOS runners, and nightly the
  full check without the bench (a virtual GPU's timings mean nothing) plus a
  200-case level sweep; the golden frames are advisory there (they bind to
  the Mac that recorded them). It runs once the repository has a GitHub
  remote.
* **Drift sweep:** `cargo xtask drift [--skip-check]` runs the full check (or
  reads its last logs), writes each `docs/plan/content/` entry's `passes`
  and `last_checked`, and rewrites the *Latest sweep* section of
  `docs/plan/QUALITY.md` (steps, tests, frames, range, performance, the largest
  files, failing content, and the count of regressions people caught that
  no gate did); the `drift-sweep` skill is the weekly routine around it.
* **Nightly on the reference Mac:** `cargo xtask nightly` = the drift sweep,
  a 200-case level sweep and a recorded bench run.
* `cargo xtask check --skip STEP,…` leaves steps out.
* **The visual playtest** (`docs/engineering/VISUAL_PLAYTEST.md`), by hand and never
  in the check: `cargo xtask playtest visual [--seeds …] [--levels …]
  [--area x0,z0,x1,z1]` tours the edges of the walkable floor (`backrooms
  --tour`), finds gaps, flicker, clipping, plain things and coplanar faces,
  and writes a report and contact sheets under
  `target/xtask/playtest/visual/`; the `visual-playtest` skill says when
  (after any major change, on the places it touched) and what to do with
  it, the `visual-inspector` looks, and `docs/research/playtests/visual/` keeps what each
  found.

## Profiling and debugging

* `backrooms --screenshot out.png --level L --seed S --play --frames N`
  renders headless and prints draw calls, triangles, lights and pipeline
  counts; add `--scale 2` for Retina resolution.
* `--from-save FILE` (`docs/engineering/SAVES.md`) starts a headless mode
  from a save, or a recording at its in-point, instead of a new run:
  `--screenshot` renders the saved place itself (`--frames` more after
  it), `--dump-level DIR [--shots-at …]` and `--tour DIR` build the
  save's floor again with her progress read, as Continue builds it
  (`cargo xtask playtest visual --from-save FILE` tours it). A save
  anywhere in a recording: `--save-from-replay FILE --at S --save-to OUT`.
* `backrooms --bench FILE --seed S --levels …` writes the timings
  `cargo xtask bench` reads.
* `--fresh` (headless modes) ignores the saved settings and progress and
  seeds the per-frame randomness, so the same command renders the same frame
  bit for bit. Headless runs never write the save file.
* `backrooms --dump-level DIR --seed S --levels 1,2 --screenshot x --views`
  also renders one PNG from inside each zone (`rs_S_LN_zNN.png`), one
  looking at the exit door (`_exit.png`), one of M.'s camp (`_camp.png`) and
  one at one of her sheets looking on along her trail (`_trail.png`); the
  JSON lists each zone's purpose and the regions. Each view runs the props'
  distance cull for its own camera (it otherwise runs only a few times a
  second, and every view would keep the spawn's: small props far from the
  spawn went missing from the zone views, and from the goldens, until
  2026-10-26). `cargo test --release -p backrooms --test story` draws each
  checked level's walk, sheets and camp from above into `target/story/`.
* `--views` also prints `vending views: "x,z,yaw;…"` (`Game::vending_views`:
  in front of each vending machine and from its side, looking at its glass).
  `--vending-demo hang|bin|fall|dark|print|inside` with `--views-at` first plays
  every lit machine to that state (`Game::vending_demo`: a coin in and a
  good hanging, rocked loose into the bin, rocked past its balance onto its
  face, in its rhythm's dark beat), or shows every dead one's hand print
  (`print`) or its flap held up from inside (`inside`).
  A fallen machine lies where `vending views` stood: shoot it from beside.
* `--views` also prints `window views: "x,z,yaw;…"` (`Game::window_views`:
  for each row of windows, one 2.4 m out from its wall before its middle
  light and one 1.6 m out and 1.1 m aside, looking at its glass).
* `--views` also prints `lean views: "x,z,yaw;…"`: poses out in the room
  looking at the partitions that lean (`Game::lean_views`, the steepest
  first). `--dump-level … --screenshot x --views-at "x,z,yaw;…"` renders a
  PNG from each given pose (`_v00.png` on), so two builds can be shot from
  the same places for a blind review.
* `--far-figure` (with `--dump-level … --screenshot x` on levels 1–3)
  stands the figure across the void where `--screen figure` shows it and
  shoots it from 12 and 25 m along the line it is seen along (turned toward
  you, and at 25 m its back turned) and from that view's own place
  (`figure_S_LN_12m.png`, `_25m`, `_25m_back`, `_view`), each frame again
  without it (`_none`: the same frame, so the two differ only where it
  stands); it prints the cameras, and with `--shots-at` holds it toward
  each camera given, so two builds can be shot alike for a blind review.
* `--knock-demo` (with `--dump-level … --screenshot x` on level 1) takes
  the first door of the Well that answers a knock with a bottle, with a
  battery and with a note (`world::knock`) and shoots each from a camera
  stood back from it looking down at its foot: without the thing
  (`knock_S_L1_water_none.png`), coming out through its hatch (`_out`) and
  lying there; it prints the cameras.
* `--showcase smiler[:dist]` (or `hound`, `watcher`, `corner`, `reader`,
  and on their levels `staff`, `shadow`) keeps a creature standing in front
  of the camera for the shot; `kind:dist:walk` places it once and lets it
  go about (its walk); add `--death` to be killed by it 15 frames before
  the shot (the death scene). `--screen loop-figure` (or
  `loop-figure-near`) puts you in the Loop on the lap its seated man comes,
  2.5 m (1.6 m) in front of him; `--screen loop-water` (`loop-battery`)
  1.25 m from its first almond water on a desk (cell on a cabinet), out of
  reach, looking down at it; `--screen loop-exit` (`loop-door`) 1.6 m
  before the Loop's first room's EXIT door (the side door you came in by),
  `--screen stair-bottom` (`stair-top`) 1.3 m before the Stairwell's bottom
  door (the one behind you at its top), looking at it (the doors:
  `docs/plan/DOORS.md`); `--screen put-away:<id>` (`yellow_water`,
  `coin`, …: a thing put away, `secrets::SPECIAL`) sets it on the floor
  1.2 m before you, a sealed almond water to its right, looked at, without
  opening a hiding place; `--screen nerve` your nerve all but spent (5),
  its overlay eased in (the red edge, the scene's colour going). Give it
  a floor of the
  rooms (`--level 4` or deeper): the Building's floors (1–3) have no
  creatures, and the arrival there stands high over y = 0.
* The K key shows the in-game debug panel (positions, timers, the ambient
  log, entity states).
* `cargo run --release -p engine --example perftest` measures the renderer
  alone; `--example rendertest` renders a reference scene to PNG.
