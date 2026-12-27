# The agent tooling: hooks, rules, skills and reviewers

**This game is built with coding agents, and the agents' tooling is built
with the game.** Everything under `.agents/` was written for The Backrooms
and nothing else: hooks that hold the game's invariants, rules that load
when an agent touches a subsystem, a skill for each kind of content the game
has, and read-only reviewers that judge one kind of evidence each. They are
not stock tools: each was added when the game grew a system that needed it
(the voice skills came with the voices, `docs/design/VOICES.md`), each names the
game's own commands, files and gates, and each is changed when the game
changes. When the same mistake happens twice, it becomes a rule, a lint, a
test or a step in a skill, so it cannot happen a third time (the *steering
loop*, `docs/plan/TOOLING_ROADMAP.md`). `AGENTS.md` is the map an agent reads
first; this file is the inventory.

All of it is committed. Nothing under `.agents/` or `.minimax/` holds a
secret, a token, an
address or a personal path (checked 2026-11-09, the files and their git
history); a harness's own settings (permissions, hooks) stay outside the
repository. `tests/structure.rs` fails when a path a skill, rule or doc names
does not exist.

## Hooks

`cargo xtask hook <event>` (`xtask/src/hook.rs`) does the work; each harness
wires its own hook events to it through `.agents/hooks/xtask-hook.sh`, which
calls the built binary directly when it is current, so an edit never waits
on cargo's build lock. The wiring is the harness's, not the repository's:
no harness runs all four events, and one with no hooks runs none.

| Harness | The wiring |
|---|---|
| Kimi Code CLI | `~/.kimi-code/config.toml` (user-level: Kimi reads no project hook file), one `[[hooks]]` per event with `command = "sh <repository>/.agents/hooks/xtask-hook.sh <event>"`: `PreToolUse` on its edit and write tools (`pre-edit`, `timeout = 120`) and on its shell tool (`pre-bash`, `timeout = 10`: a `git commit` that would take another session's uncommitted files is refused), `PostToolUse` on the same (`post-edit`), `Stop` (`stop`, `timeout = 600`: a stop waits and checks for at most 540 s, under Kimi's cap), `SessionStart` (`session`, matched on `resume`: where the work stands, re-injected) |
| MiniMax Code | `.minimax/hooks.json` through `.minimax/hooks/minimax-hook.py`, which speaks its protocol (the exit status 2 and stderr); its shell tool too (`pre-bash`); off until the user enables them in Settings → Hooks → Project ([`.minimax/README.md`](../../.minimax/README.md)). Its 10-second cap leaves no room for the stop check: such a session runs it itself |
| Zed's ACP agent (a GLM session) | no hooks: the session reads the rule its change touches and runs `cargo xtask check --fast` before it says it is done (`AGENTS.md`, *Hooks*) |

Every hook reads the event's JSON on stdin (`hook_event_name`,
`session_id`, `cwd`, `tool_input`: the edited file as `file_path` or `path`)
and answers in the hook protocol the harnesses share: a refusal is
`{"hookSpecificOutput": {"hookEventName": "PreToolUse",
"permissionDecision": "deny", "permissionDecisionReason": …}}` on stdout;
a blocked stop prints `{"decision": "block", "reason": …}` and also exits
with the status 2 and the reason on stderr (Kimi's reading); after an edit,
the status 2 with the reason on stderr tells the agent and keeps the edit.

| Event | What it does |
|---|---|
| before an edit | refuses an edit outside this repository (`AGENTS.md`, invariant 4) and a hand edit of recorded reference data (fixtures, reference levels, goldens; in a worktree inside the checkout, measured from that worktree): those change only through REGEN, rerecord or `--accept`; and, while the session works from GitHub words that are not all maintainers' (the trust tool's task marker), an edit of the protected paths ([`TRUST.md`](TRUST.md)) |
| before a shell command | refuses a `git commit` that would take a file that is not the session's own edit, in a checkout where another session has uncommitted edits (a plain commit there, or pathspecs naming another's file): names the files and the way out (pathspecs; `cargo xtask session start NAME`) |
| after an edit | notes an edited code file in the session's ledger, in the checkout holding it; rustfmt on the edited `.rs` file; a file it cannot parse is reported back |
| on stop | `cargo xtask check --fast` in each checkout (the main one or a worktree) where this session's own edits are uncommitted and the code has not passed as it stands; a failure sends the agent back with its `ERROR` lines, its own files apart from others' (at most three times in a row). Sweeps `target/scratch/` of what is a week old, and a stop that passes names what else lies under `target/` that neither cargo nor the tools put there (`cargo xtask clean`, `AGENTS.md`, *The target folder*) |
| after compaction, on resume | recent commits, uncommitted files and the roadmap's progress re-injected |

Several sessions work at once, in one checkout or in worktrees of their
own, and each answers only for what it wrote. A session that will edit code
beside another's starts a worktree of its own (`cargo xtask session start
NAME`: its `target/` a clone of the main checkout's, 24 s and no space on
APFS; `session end` rebases, checks and removes it once merged), so the
one thing a shared checkout cannot give it, an index of its own, is never
wanted; and in a shared checkout the `pre-bash` hook holds a commit to its
session's files. Each answers only for what it wrote. The ledger
(`target/xtask/hook/sessions/<session>.edited`) holds the code files a
session edited with the edit tools and has not yet seen pass; a session
whose ledger names no uncommitted code stops without a check, whatever
another session leaves half done beside it. A session that has edits of
its own is checked with everything beside them: a failure lists its own
files apart from the rest, which it does not change to make the check pass
(it says so instead). A file changed only through the shell (a `sed -i`, a
re-record) is in no ledger: run the check yourself. One check runs at a time
in a checkout (`check` holds `target/xtask/check/lock`), and any check of
the same code is taken, a failure as much as a pass
(`target/xtask/hook/last-check.json`), so a stop blocked by others' work
does not wait for the check again. A stop waits and checks for at most
9 minutes, under the strictest harness's 10; what it could not finish it
says, and the ledger is kept. When the wrapper cannot rebuild xtask (its
sources half edited), the binary already built answers, so edits are still
noted.

Git without a prompt (`git add`, `git commit`, also in the project
identity's form, `AGENTS.md`, *Commits*, and `git push`) is each harness's
own permission setting, and a force push (`--force`, `-f`, a `+refspec`)
still asks.

The hooks keep their state under `target/` (`target/xtask/hook/`), which a
bare `cargo clean` would take whole, the tools' folders with it
(`target/voice/`, `target/texture-sources/`). `cargo xtask clean` is the
way: it lists what neither cargo nor the tools put there (a worktree a
session parked under `target/`, scratch folders) with its size, and
`--write` removes it, a worktree through `git worktree remove`.

## Rules

`.agents/rules/*.md` hold a subsystem's invariants where they matter, kept
short, and moved into a test or a lint as soon as one can check them. Each
names the files it is for in its `paths:` front matter; a harness that loads
path-scoped rules reads it when those are touched, and where none does (Zed's
ACP agent, Kimi Code CLI, MiniMax Code) a session reads the rule its change
touches, as `AGENTS.md` says and the skills name.

| Rule | For | Holds |
|---|---|---|
| `.agents/rules/world.md` | level generation, placers, core props | determinism (draw order is output), one purpose a zone, walls off the grid, every level walkable; the re-record commands |
| `.agents/rules/entities.md` | creatures, the director, sessions | one brain, fairness in `creature.rs`, per-frame draws from the native stream, the director owns pressure, the ecology, what they learn, bodies |
| `.agents/rules/visuals.md` | the renderer, shaders, materials, textures, visuals | light from the light map, realistic albedo (not cartoonish), canvas textures on streams of their own, photographed surfaces from CC0 sources, shader compile cost, the goldens and the albedo lint |
| `.agents/rules/audio.md` | the audio code | every sound from a place (your own voice the one exception), carry, the hush, the loudness gate, you cannot hear |
| `.agents/rules/cutscenes.md` | the cutscene engine, its sources, the test engine, the bars | it borrows your eyes, never your place; play never eases from its pose; no random draw in the engine; cues in place, each once; hands taken means no harm; the bundle is compiled; every cutscene keeps the contract on its stages |

## Skills

`.agents/skills/<name>/SKILL.md`: a playbook for each kind of content, from
the brief against the canon to the gates, the evidence and the ledger entry
(`docs/plan/content/`).

| Skill | For |
|---|---|
| `add-zone` | a zone archetype or purpose: the Level Design Book order, blockout checks, bot walk, lighting, set dressing last |
| `add-prop` | a prop placer: theme and purpose, real materials, its part (a Marmor family, `assets/src/marmor/props/`), the look settle, the material lint, goldens |
| `add-creature` | a creature: canon, body (Blender, MakeHuman CC0), brain, fairness, what it learns, ecology, rules and arena tests |
| `creature-motion` | a creature's motion: its clips (NVIDIA Kimodo, from plain briefs) and the bridges between them (NVIDIA MotionBricks: the MLX port natchster/motionbricks-mlx on Apple Silicon, NVIDIA's own graph on CUDA on Linux), the bake, the game's player, the lab side by side, the tests, a blind review of close strips (followed end to end by a fresh agent before it was committed) |
| `add-anomaly` | an anomaly level: canon and attribution, its run rules, its own notes, tests and goldens |
| `add-sound` | a sound: synthesis, place, carry, the loudness and listening gates, a person's ears |
| `tune-pacing` | the director: measure from bot runs, change one parameter, compare distributions |
| `visual-review` | a blind A/B review of frames with a fresh reviewer, both orders, the verdict logged |
| `mcode-critic` | the full rounds' reviewer (a fast pass stays in the session's own family), through MiniMax Code's headless CLI (mcode, MiniMax-M4 at high effort): the art critic and the playtest inspector as a *measuring* critic — the style's numeric bands, the difference localised to its pixels, the tiling and flatness no detector sees — and the calibration that measures it |
| `triage-shot` | a frame that looks wrong while iterating, triaged in seconds: one mcode call on MiniMax-M4 at low effort with the frames attached (or the session's own eyes, same prompt) — broken, where in the picture, what kind (`tiled`: a texture's repeat in rows, with its size; `seamed`: courses that do not line up, a floor with no edge at its wall), one thing to check; debugging, never a verdict |
| `regen-fixtures` | the only way to re-record reference data, the diff reviewed and the reason kept |
| `drift-sweep` | the weekly sweep: every gate, the ledger and the scorecard, what people caught turned into checks |
| `voice-persona` | a voice persona: the canon check, the persona file, its designed reference voice and emotional references |
| `voice-lines` | a persona's lines: made, judged, into the game's assets and code, heard, a person's ears |
| `voice-eval` | the voice evaluation: reading the report, a bake-off between models, thresholds changed only through known answers |
| `visual-playtest` | the visual playtest of an area, a level or a set: when (by hand, and after any major change on the places it touched), the run, the report and sheets, the inspector, reproducing with `--shots-at`, the record in `docs/research/playtests/visual/`, the fix a kind at a time, the tour again, what it cannot see (followed end to end by a fresh agent before it was committed) |
| `add-cutscene` | a cutscene: whether it should be one, its source, its trigger and stage, the preview, the contract suite, goldens, the canon (followed end to end by a fresh agent before it was committed) |
| `record-gameplay` | gameplay recorded (a floor or several, by the bot or a person), verified on this build, its frames rendered and looked at, kept with the commit that made it (followed end to end by a fresh agent before it was committed) |
| `make-asset` | a prop made or remade from what it is and why it is here (`docs/design/ASSETS.md`): does it earn a place, its dossier (`cargo xtask asset new`), brief and `lore-keeper`, references of both licences, the model and surfaces, placement rules the game reads, the playtest's "why could this be here?" (`placement-critic`, people), the gates and the ledger |
| `make-set` | a set on the engine's gfx layer apart from the game (`lab/<set>`, the first the Poolrooms), on nanolize's method: the brief, the blockout, dressing from tables, light from the place (angled sun, low ambient, fog that shows a shaft), motion that is seen, the contact sheet read in one or two passes, a window to walk and a headless `--walk`, determinism, the lab's README |
| `implement-issue` | a GitHub issue (or a pull request's comments): read only through its trusted brief, acted on only where maintainers wrote or approved it, the protected paths left alone when any words came from outside, the pull request the trust gate expects ([`TRUST.md`](TRUST.md)) |

## Trust

The repository is public, and the agents implement its issues: whose words
they act on is settled before they read anything ([`TRUST.md`](TRUST.md)).
The owner's and maintainers' words are trusted; anyone else's only once a
maintainer approves them with `/trust`, and only as they stood then. The
*protected paths* (this tooling: `.agents/` and `.minimax/`, the workflows
and the trust tool under `.github/`, `AGENTS.md` wherever a harness would
read it, the hook) change only by maintainers:
the trust gate refuses anyone else's pull request touching them, and holds
a maintainer's, when it implements others' words, until a maintainer
approves its exact commit (`/trust-protected <sha>`).

## Reviewers

`.agents/agents/*.md`: read-only agents that see only their evidence and
never grade their own author's work. Each judges one kind of thing; people
have the last word, and their verdicts calibrate the reviewers. The files
are the shape Kimi Code CLI loads from `.agents/agents/` by itself (`name`,
`description` and a `tools` allow list in the front matter, the body the
brief); a harness with no project agents gets the brief as a system prompt
or a sub-agent's instructions, and MiniMax Code its copies (below).

| Reviewer | Sees | Says |
|---|---|---|
| `art-critic` | blind A/B pairs of frames (`cargo xtask ab prepare`), `docs/design/STYLE.md` | A, B or tie a pair, with its evidence; flags anything broken. Its memory (`.agents/agent-memory/art-critic/MEMORY.md`) keeps people's verdicts and its calibration on known answers (`cargo xtask calibrate`), so its taste is corrected |
| `lore-keeper` | a diff or new text, `docs/design/LORE.md`, `docs/design/PILLARS.md` | contradictions with the canon and broken rules of how lore reaches the player, with quotes |
| `level-analyst` | the expressive-range report, the level sweep, the zone views | what changed in level generation and why; it explains, it does not approve |
| `audio-analyst` | the loudness gate, `listen` renders, ambient logs | the numbers; never whether a sound is good (that is for ears) |
| `visual-inspector` | a visual playtest's folder (its report.md, the sheets, the flagged pictures), `docs/engineering/VISUAL_PLAYTEST.md`, `docs/design/STYLE.md` | each detector's flag confirmed, false or unsure, and what the sheets show (out of place, clip, flicker, gap) with its view, severity and confidence: a filter for people, never the gate (vision models miss half and imagine clipping at near contact) |
| `placement-critic` | frames of one asset where the game put it (`cargo xtask asset sheet`), `docs/design/STYLE.md` | for each, why could this be here?, as a player would say it, or no reason, or the game's; how sure. Never a rule: compared with the asset's brief, the differences decide its placement rules |
| `code-reviewer` | a diff, `AGENTS.md`, `docs/engineering/DEVELOPMENT.md` | layering, determinism and module-size gaps; no style preferences |

## Kimi Code CLI and MiniMax Code

Kimi Code CLI reads the tooling as it is: `AGENTS.md` at the root, the
skills under `.agents/skills/` and the reviewers under `.agents/agents/`
(the `SKILL.md` front matter it shares, and a reviewer's `name`,
`description` and `tools`; its other front matter fields it ignores, and
`disable-model-invocation` it honours). Only its hooks are its own
(*Hooks*).

`.minimax/` is the same tooling in MiniMax Code's formats, beside `.agents/`
and generated from it: `.minimax/skills/<name>/SKILL.md`
(`.minimax/sync-skills.py` copies each skill and rewrites the few steps that
call a reviewer or the hooks into MiniMax Code's own mechanics; `--check`
says when a copy is stale),
`.minimax/agents/<name>/agent.md` (the reviewers;
`.minimax/install-agents.sh` copies them into the MiniMax Code data
directory's `agents` folder, once a machine, since MiniMax Code has no
project agents) and `.minimax/hooks.json` (the two edit hooks, through
`.minimax/hooks/minimax-hook.sh`, running the same `cargo xtask hook
pre-edit` and `post-edit`). MiniMax Code stops a hook after 10 seconds: the
stop check and the re-injection are not ported, and a
session runs `cargo xtask check --fast` itself. Project hooks act only once
the user enables them in Settings.

The `mcode-critic` skill runs the same reviewers from any session, not
only MiniMax Code's: `mcode exec` headless, with a reviewer's brief as
its system prompt and a scratch folder outside the repository as its
evidence (`mcode-critic`). From a GLM, Kimi or DeepSeek session the
critic is a reviewer of another model family, which is the point; from
a MiniMax Code session it is the same family, and the skill says so.
It is the full rounds' reviewer: a fast pass (a first look, a small
change) stays in the session's own family — `glm-vision` for a GLM
session — and the record rounds run MiniMax-M4 at high effort.

## How they grow with the game

- **A new system gets its skill** when it is built, written from what was
  learned building it (the voice skills from the voice pipeline's bake-off
  and known answers), and **followed end to end by a fresh agent** before it
  is committed: what that agent could not do from the skill alone is fixed
  in the skill or in the code.
- **A mistake made twice becomes a check**: a hook, a rule, a lint, a test
  or a skill step (the hook's refusal of hand-edited fixtures, the structure
  test that skills name only files that exist, the voice evaluation's known
  answers).
- **A reviewer is calibrated before it is trusted**: on damaged goldens with
  known answers (`cargo xtask calibrate`), then on people's verdicts
  (`docs/research/PLAYTEST.md`); its accuracy is logged
  (`crates/backrooms/tests/review/calibration.jsonl`).
- **Adding one**: a skill is `.agents/skills/<name>/SKILL.md` with a `name`
  and a `description` that says when to use it, numbered steps that end in
  gates, evidence and the ledger; a reviewer is `.agents/agents/<name>.md`
  with read-only tools and the one kind of evidence it may see; list it
  here, in `AGENTS.md` and in `docs/engineering/DEVELOPMENT.md`.
