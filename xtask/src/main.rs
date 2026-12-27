//! Project automation (`cargo xtask <task>`).
//!
//! ```text
//! cargo xtask bundle            release build → dist/Backrooms.app and dist/backrooms
//! cargo xtask bundle --debug    debug build (faster to compile, slower to run)
//! cargo xtask bundle --run      … and open the app
//! cargo xtask check [--fast]    the quality gate: fmt, clippy, tests (terse report)
//! cargo xtask clean [--build] [--write]   what neither cargo nor the tools left under target/, and
//!                               the build's folders no build uses (listed; removed with --write)
//! cargo xtask hook <event>      the agent harness hooks (through .agents/hooks/xtask-hook.sh)
//! cargo xtask placers write|check   the game's placer tables from the theme crates' RUN
//! cargo xtask session start NAME | list | end [--write] | prune [--write]   a worktree a session
//! cargo xtask shots             golden frames and look statistics
//! cargo xtask range [--look]    the generator's expressive range against its baseline
//! cargo xtask ab prepare|score  blind A/B reviews of frames
//! cargo xtask calibrate prepare|score   a reviewer's agreement with known answers
//! cargo xtask assets props|creatures|textures|fingerprint   rebuild and check the embedded assets
//! cargo xtask bench [--no-record]   performance against budgets and its history
//! cargo xtask heatmap REC.ocreplay…   where players went, from recorded sessions
//! cargo xtask drift [--skip-check]   the drift sweep: gates → ledger and QUALITY.md
//! cargo xtask nightly             drift sweep + long level sweep + recorded bench
//! cargo xtask voice doctor|fetch  the voice-over pipeline (docs/design/VOICES.md)
//! cargo xtask cutscene check|write|list   the cutscene pipeline (docs/design/CUTSCENES.md)
//! cargo xtask playtest visual   the visual playtest, by hand (docs/engineering/VISUAL_PLAYTEST.md)
//! ```
#![expect(clippy::disallowed_methods, reason = "tools that build and measure, not the game: their numbers decide no level or frame")]
mod ab;
mod asset;
mod assets;
mod bench;
mod bodies;
mod bundle;
mod calibrate;
mod check;
mod clean;
mod cutscene;
mod drift;
mod heatmap;
mod hook;
mod look;
mod manifest;
mod marmor;
mod placers;
mod playtest;
mod range;
mod session;
mod shots;
mod testpool;
mod voice;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const USAGE: &str = "usage: cargo xtask <task>
  bundle [--debug] [--run]   build and sign dist/Backrooms.app
  check [--fast] [--only STEP,…] [--skip STEP,…]
                             fmt, clippy, tests and shots with a terse report;
                             logs in target/xtask/check/
  clean [--build] [--write]  what neither cargo nor the tools left under target/:
                             scratch folders, a worktree; and the build's unit folders
                             no build uses (--build: those alone). Listed with its
                             size; a stop sweeps the scratch and the build's
  shots [--list] [--accept NAME,…|all --reason \"…\"] [--accept-look NAME,…|all --reason \"…\"]
                             render the golden shot list, compare frames (ꟻLIP)
                             and look statistics with crates/backrooms/tests/golden/
  range [--look] [--accept --reason \"…\"]
                             level measures over fixed seeds against
                             crates/backrooms/tests/recorded/range.json
  ab prepare --before DIR --after DIR [--names …] [--question \"…\"]
  ab score ANSWERS.json [--reviewer NAME]
                             blind A/B review pairs (both orders) and their scoring
  calibrate prepare | calibrate score ANSWERS.json --reviewer NAME
                             damaged goldens with known answers; accuracy and
                             Cohen's kappa of a reviewer
  assets props [--batch …] [--write] | assets creatures [--only …] [--write]
  assets textures [--write] | assets fingerprint
                             rebuild the prop meshes, the creatures' bodies (Blender)
                             or the photographed textures, and compare with crates/game/assets
  bench [--no-record]        frame, build and first-frame times against docs/engineering/PERF.md
                             and perf/history.csv (change points)
  heatmap REC.ocreplay …     heatmaps of recorded sessions (F9, --record, --record-bot) into target/xtask/heatmap/
  drift [--skip-check]       run the gates, write passes into docs/plan/content/ and
                             the Latest sweep into docs/plan/QUALITY.md
  nightly                    drift sweep, a 200-case level sweep, a recorded bench
  voice doctor [--smoke] | voice fetch [--only ID,…]
                             the voice-over pipeline (docs/design/VOICES.md): its toolchain
                             and models
  asset new NAME | check [NAME] | refs NAME | write | rules | sheet NAME [--seeds …] [--levels …]
                             the asset pipeline (docs/design/ASSETS.md): an asset's dossier
                             (brief, references, placement rules, playtest), its rules compiled
                             into the game, frames of it where it lies for the playtest
  cutscene check | write | list
                             the cutscene pipeline (docs/design/CUTSCENES.md): the sources,
                             the compiled bundle and the game's rules
  playtest visual [--seeds 4242,7] [--levels 1,2,3] [--budget 180] [--area x0,z0,x1,z1]
                             the visual playtest (docs/engineering/VISUAL_PLAYTEST.md), by hand: the
                             tour's renders and detectors, a report and contact sheets
                             in target/xtask/playtest/visual/
  hook pre-edit|pre-bash|post-edit|stop|session
                             agent harness hooks (through .agents/hooks/xtask-hook.sh); read the hook JSON on stdin
  placers write|check       the game's placer tables (THEMED_ORDER, PLACER_THEME) from
                             the theme crates' RUN; check refuses a stale copy
  session start NAME [--from REF] | list | end [--write] [--no-check] | prune [--write]
                             a worktree a session under .agents/worktrees/ (its target/ a clone);
                             the fast check there; removed once merged";

fn main() -> ExitCode {
    // nothing a task runs (a test, a shot, a bench, a build of the game)
    // sounds through the speakers: every child inherits this
    // (`engine::audio::device_output`; `bundle --run` opens the app through
    // Launch Services, which does not pass it on)
    // SAFETY: the first thing `main` does, before any thread is started, so
    // nothing can be reading the environment while it changes.
    unsafe { std::env::set_var(SILENT_ENV, "1") };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or(&[]);
    let result = match args.first().map(String::as_str) {
        Some("bundle") => bundle::bundle(rest),
        Some("check") => check::check(rest),
        Some("clean") => clean::clean(rest),
        Some("hook") => hook::hook(rest),
        Some("session") => session::session(rest),
        Some("shots") => shots::shots(rest),
        Some("range") => range::range(rest),
        Some("ab") => ab::ab(rest),
        Some("calibrate") => calibrate::calibrate(rest),
        Some("assets") => assets::assets(rest),
        Some("asset") => asset::asset(rest),
        Some("bench") => bench::bench(rest),
        Some("heatmap") => heatmap::heatmap(rest),
        Some("drift") => drift::drift(rest),
        Some("nightly") => drift::nightly(rest),
        Some("voice") => voice::voice(rest),
        Some("cutscene") => cutscene::cutscene(rest),
        Some("playtest") => playtest::playtest(rest),
        Some("placers") => placers::placers(rest),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Silences the game wherever it runs from a task (read by
/// `engine::audio::device_output`)
const SILENT_ENV: &str = "BACKROOMS_SILENT";

/// The workspace root (the parent of this crate's directory).
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lives in the workspace root").to_path_buf()
}

/// The cargo that runs this task (so toolchain overrides carry over).
fn cargo() -> Command {
    let mut c = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    c.current_dir(root());
    c
}

fn run(cmd: &mut Command) -> Result<(), String> {
    let status = cmd.status().map_err(|e| format!("{cmd:?}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{cmd:?} failed with {status}")) }
}

/// The value after `--name`, if given.
fn opt<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).map(String::as_str)
}

fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

/// An acceptance into a log that is a folder, one file an acceptance
/// (`crates/backrooms/tests/golden/ACCEPTED/`,
/// `crates/backrooms/tests/recorded/ACCEPTED/`): the bullet as the log kept
/// it, in a file named by the moment, so two sessions that accept on one day
/// never append to one file (`docs/plan/CONCURRENCY.md`, C1). Says where.
fn accept(dir: &str, bullet: &str) -> Result<PathBuf, String> {
    let dir = root().join(dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let stamp = Command::new("date")
        .arg("+%Y-%m-%d-%H%M%S")
        .output()
        .map_or_else(|e| e.to_string(), |o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let mut p = dir.join(format!("{stamp}.md"));
    for n in 2.. {
        if !p.exists() {
            break;
        }
        p = dir.join(format!("{stamp}-{n}.md"));
    }
    std::fs::write(&p, format!("{}\n", bullet.trim())).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(p)
}
