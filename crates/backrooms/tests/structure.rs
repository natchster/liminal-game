//! Structural tests: the architecture and conventions that `AGENTS.md` and
//! `docs/engineering/DEVELOPMENT.md` state, checked mechanically, each failure saying how
//! to fix it. Cheap (no level is built); part of the fast check.
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// Every `.rs` file under `dir` (relative to the root), skipping build output.
fn rust_files(dir: &str) -> Vec<PathBuf> {
    let mut out = vec![];
    let mut stack = vec![root().join(dir)];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    stack.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(root()).unwrap_or(p).display().to_string()
}

/// The `[dependencies]` names of a crate's manifest.
fn dependencies(manifest: &str) -> Vec<String> {
    let text = read(manifest);
    let Some(i) = text.find("[dependencies]") else { return vec![] };
    text[i + 14..]
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter_map(|l| l.split('=').next())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && !s.starts_with('#'))
        .collect()
}

/// Playtesting never sounds through the speakers. The output device is off
/// unless the windowed game turns it on: one call, in `main`, after every
/// headless mode has returned and just before the window opens. A mode
/// added later is silent without remembering to be. `cargo xtask` also
/// silences everything it runs (`BACKROOMS_SILENT`), a test binary can't
/// open it (`engine::audio::device_output`), and no test uses the device's
/// context
#[test]
fn automated_runs_never_open_the_output_device() {
    // spelt in pieces, so this file does not match itself
    let on = concat!("set_device_output(", "true)");
    let audio = read("crates/engine/src/audio.rs");
    assert!(
        audio.contains(concat!("static DEVICE_OUTPUT: AtomicBool = AtomicBool::new(", "false);")),
        "engine::audio: the output device must start off (DEVICE_OUTPUT = false); only the windowed game turns it on"
    );
    // the one place it is turned on
    let mut ons = vec![];
    for dir in ["crates", "xtask/src"] {
        for f in rust_files(dir) {
            let s = std::fs::read_to_string(&f).unwrap();
            if rel(&f) != "crates/backrooms/tests/structure.rs" {
                ons.extend(s.matches(on).map(|_| rel(&f)));
            }
        }
    }
    assert_eq!(
        ons,
        vec!["crates/backrooms/src/main.rs".to_string()],
        "the speakers are turned on in exactly one place, main.rs before the window opens; found {on} in {ons:?}"
    );
    let main = read("crates/backrooms/src/main.rs");
    let body = &main[main.find("fn main()").expect("main.rs has fn main")..];
    let at_on = body.find(on).expect("main turns the speakers on for the window");
    let at_run = body.find("run(\n        AppConfig").expect("main opens the window with run(AppConfig …)");
    let last_return = body[..at_run].rfind("return;").expect("main's headless modes return before the window");
    assert!(
        last_return < at_on && at_on < at_run,
        "main.rs: {on} must come after every headless mode has returned and just before run(AppConfig …), so no headless run can reach it"
    );
    for mode in ["bench(&o", "bench_creatures(&o", "metrics(&o", "level_check(&o", "screenshot(&o"] {
        let at = body.find(mode).unwrap_or_else(|| panic!("main.rs: the headless mode {mode} …) moved; update this test"));
        assert!(at < at_on, "main.rs: the headless mode {mode} …) runs after the speakers are turned on");
    }
    let xtask = read("xtask/src/main.rs");
    let xmain = &xtask[xtask.find("fn main()").expect("xtask has fn main")..];
    let first_task = xmain.find("match args.first()").expect("xtask dispatches its tasks");
    assert!(
        xtask.contains("const SILENT_ENV: &str = \"BACKROOMS_SILENT\";")
            && xmain[..first_task].contains("std::env::set_var(SILENT_ENV, \"1\")"),
        "xtask/src/main.rs: set BACKROOMS_SILENT before any task runs, so nothing a task starts sounds through the speakers"
    );
    let device = concat!("AudioContext::", "new()");
    let guard = concat!("AudioContext::", "new().plays_on_device()");
    for dir in ["crates/game/tests", "crates/backrooms/tests", "crates/engine/tests"] {
        for f in rust_files(dir) {
            // only the guard itself asks the device context whether it plays
            let s = std::fs::read_to_string(&f).unwrap().replace(guard, "");
            assert!(!s.contains(device), "{}: a test uses AudioContext::new_silent() or new_offline(), never the device", rel(&f));
        }
    }
}

#[test]
fn layers_depend_downward_only() {
    let engine = dependencies("crates/engine/Cargo.toml");
    assert!(
        !engine.iter().any(|d| d == "game"),
        "crates/engine depends on game: the engine must not know the game — move the shared code into engine, or pass it in from the game"
    );
    let game = dependencies("crates/game/Cargo.toml");
    let platform = ["winit", "cpal", "objc2-metal", "objc2-app-kit", "objc2-quartz-core", "raw-window-handle"];
    let bad: Vec<&String> = game.iter().filter(|d| platform.contains(&d.as_str())).collect();
    assert!(
        bad.is_empty(),
        "crates/game depends on {bad:?}: the game never touches the window, Metal or CoreAudio — go through engine (that keeps it testable headless)"
    );
}

#[test]
fn level_builds_take_no_clock_or_foreign_randomness() {
    let dirs = [
        "crates/game/src/world",
        "crates/game/src/level",
        "crates/game/src/core_props",
        "crates/game/src/placers",
        "crates/game/src/anomalies",
        "crates/game/src/modes",
        "crates/game/src/story",
        "crates/placers",
    ];
    let banned = ["Instant::now", "SystemTime", "thread_rng", "rand::", "RandomState"];
    let mut hits = vec![];
    for d in dirs {
        for f in rust_files(d) {
            for (n, line) in std::fs::read_to_string(&f).unwrap().lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                for b in banned {
                    if code.contains(b) {
                        hits.push(format!("{}:{}: {b}", rel(&f), n + 1));
                    }
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "level-build code must be a pure function of (run seed, level): draw from rnd() / with_native() instead of {hits:#?}\n(see docs/engineering/DEVELOPMENT.md, Determinism rules)"
    );
}

/// The game's two placer tables (`world::placer_tables`: `THEMED_ORDER`, the
/// `themed` passes in call order, and `PLACER_THEME`, every placer's theme) are
/// what the theme crates say (each `placers_<theme>/src/lib.rs`'s `RUN`: a
/// placer at its key, its theme the crate's), written by
/// `cargo xtask placers write` and never by hand: every placer in the order
/// has its theme, a key is one placer's, and a stale copy fails here
/// (`docs/plan/CONCURRENCY.md`, C6).
#[test]
fn the_placer_tables_are_what_the_theme_crates_say() {
    let (order, themes) = placers::run_tables();
    assert_eq!(
        order,
        game::world::tables::THEMED_ORDER,
        "THEMED_ORDER is not what the theme crates' RUN say: run `cargo xtask placers write` and commit the file"
    );
    assert_eq!(
        themes,
        game::world::tables::PLACER_THEME,
        "PLACER_THEME is not what the theme crates' registrations say: run `cargo xtask placers write` and commit the file"
    );
    let registered: std::collections::BTreeSet<&str> = {
        let mut r = vec![];
        placers::register_all(&mut r);
        r.iter().map(|(n, _)| *n).collect()
    };
    let named: std::collections::BTreeSet<&str> = themes.iter().map(|(n, _)| *n).collect();
    assert_eq!(registered, named, "every registered placer is in its theme's RUN, and RUN names only registered placers");
}

#[test]
fn every_creature_has_goldens_and_behaviour_tests() {
    // the creatures: the kinds on the brain (`creature::on_new_brain`)
    let src = read("crates/game/src/entities/creature.rs");
    let at = src.find("pub fn on_new_brain").expect("creature::on_new_brain");
    let body = &src[at..at + src[at..].find('}').unwrap()];
    let mut kinds: Vec<String> = body.split('"').skip(1).step_by(2).map(|k| k.to_string()).collect();
    kinds.sort();
    kinds.dedup();
    assert!(kinds.len() >= 5, "found the creature kinds in creature::on_new_brain: {kinds:?}");
    let shots = read("xtask/src/shots.rs");
    // (a kind that lives behind a real window, the one behind the glass:
    // its window is cut into a real wall and lit by its lamp, which no arena
    // room has, so its rules and its counter are held on real floors, in
    // crates/backrooms/tests/<kind>.rs)
    const ON_REAL_FLOORS: &[&str] = &["glass"];
    for k in &kinds {
        let (rules, arenas) = if ON_REAL_FLOORS.contains(&k.as_str()) {
            let f = read(&format!("crates/backrooms/tests/{k}.rs"));
            (f.clone(), f)
        } else {
            (read("crates/game/tests/creatures_rules.rs"), read("crates/game/tests/creatures_arenas.rs"))
        };
        assert!(
            shots.contains(&format!("\"{k}\"")),
            "creature {k} has no golden shots: add it to CREATURES in xtask/src/shots.rs, then `cargo xtask shots --accept {k}_2m,{k}_4m,{k}_8m,{k}_death --reason …`"
        );
        assert!(
            rules.contains(&format!("\"{k}\"")),
            "creature {k} is never named in crates/game/tests/creatures_rules.rs: one test a line of its design"
        );
        assert!(
            arenas.contains(&format!("report(\"{k}\")")),
            "creature {k} has no arena in crates/game/tests/creatures_arenas.rs: its counter held to the bands"
        );
    }
}

/// Files that were already past the cap when it was set, with their size
/// then: they may shrink, not grow. Split them when you next work in them.
const OVERSIZE: &[(&str, usize)] = &[];
/// No source file grows past this many lines.
const MAX_LINES: usize = 2400;

#[test]
fn source_files_stay_a_readable_size() {
    let mut big = vec![];
    for d in ["crates", "xtask"] {
        for f in rust_files(d) {
            let n = std::fs::read_to_string(&f).unwrap().lines().count();
            let r = rel(&f);
            let cap = OVERSIZE.iter().find(|(p, _)| *p == r).map_or(MAX_LINES, |(_, c)| *c);
            if n > cap {
                big.push(format!("{r}: {n} lines (cap {cap})"));
            }
        }
    }
    assert!(
        big.is_empty(),
        "split these into modules — one subsystem per folder, a mod.rs saying what it owns (docs/engineering/DEVELOPMENT.md, Modules): {big:#?}"
    );
}

#[test]
fn docs_point_at_files_that_exist() {
    let docs = [
        "AGENTS.md",
        "README.md",
        "docs/engineering/ARCHITECTURE.md",
        "docs/engineering/DEVELOPMENT.md",
        ".agents/rules/world.md",
        ".agents/rules/audio.md",
        ".agents/rules/visuals.md",
        ".agents/rules/entities.md",
        ".agents/rules/cutscenes.md",
    ];
    // every file in the repository, by its path relative to the root
    let mut all: Vec<String> = vec![];
    let mut stack = vec![root()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if p.is_dir() {
                // build output, the voice tools' Python environments
                // (third-party code, ignored by git: tools/voice/*/.venv) and
                // the agent worktrees (a checkout may have none, one or
                // several: a doc may name the folder, never what is in it)
                if !["target", ".git", "dist", ".venv", "__pycache__", "worktrees"].contains(&name.as_str()) {
                    all.push(format!("{}/", rel(&p)));
                    stack.push(p);
                }
            } else {
                all.push(rel(&p));
            }
        }
    }
    // the skills and the reviewers name code too
    let mut docs: Vec<String> = docs.iter().map(|d| d.to_string()).collect();
    for dir in [".agents/skills", ".agents/agents"] {
        for e in std::fs::read_dir(root().join(dir)).into_iter().flatten().flatten() {
            let p = e.path();
            let f = if p.is_dir() { p.join("SKILL.md") } else { p };
            if f.extension().is_some_and(|x| x == "md") && f.exists() {
                docs.push(rel(&f));
            }
        }
    }
    let mut missing = vec![];
    for doc in &docs {
        let text = read(doc);
        for token in text.split('`').skip(1).step_by(2) {
            let t = token.trim();
            let pathlike = (t.ends_with(".rs") || t.ends_with(".md") || t.ends_with(".json") || t.ends_with('/'))
                && !t.contains(' ')
                && !t.contains('*')
                && !t.contains('<');
            if !pathlike
                || t.starts_with("target/")
                || t.starts_with("../")
                || t.starts_with(".agents/worktrees/")
                || t.starts_with('.') && !t.starts_with(".agents")
                || t.len() < 4
            {
                continue;
            }
            let found =
                all.iter().any(|f| f == t || f.ends_with(&format!("/{t}")) || (!t.contains('/') && f.rsplit('/').next() == Some(t)));
            if !found {
                missing.push(format!("{doc}: `{t}`"));
            }
        }
    }
    assert!(missing.is_empty(), "docs name files that do not exist — fix the path or the doc: {missing:#?}");
}

/// Every text file of the repository, by its path relative to the root, with
/// its contents: no build output, third-party environments or caches, the
/// agent worktrees (a checkout may have none, one or several: a doc may name
/// the folder, never what is in it) and not the logs of past runs (the
/// reviewers' verdicts and the goldens' and recordings' acceptances keep the
/// words of their day).
fn text_files() -> Vec<(String, String)> {
    const LOGS: [&str; 3] = ["crates/backrooms/tests/golden", "crates/backrooms/tests/recorded", "crates/backrooms/tests/review"];
    const EXT: [&str; 10] = ["md", "rs", "toml", "json", "jsonl", "py", "sh", "txt", "tsv", "metal"];
    let mut out = vec![];
    let mut stack = vec![root()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if p.is_dir() {
                let skip = ["target", "dist", "__pycache__", "node_modules", "worktrees"].contains(&name.as_str())
                    || name.starts_with('.') && name != ".agents"
                    || LOGS.contains(&rel(&p).as_str());
                if !skip {
                    stack.push(p);
                }
            } else if p.extension().is_some_and(|x| EXT.contains(&x.to_string_lossy().as_ref()))
                && let Ok(text) = std::fs::read_to_string(&p)
            {
                out.push((rel(&p), text));
            }
        }
    }
    out.sort();
    out
}

/// The docs are sorted by kind (`docs/README.md`, the rule in `AGENTS.md`):
/// the root holds the index and the four folders, nothing else.
#[test]
fn docs_are_sorted_by_kind() {
    let mut entries: Vec<String> = std::fs::read_dir(root().join("docs"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| !n.starts_with('.'))
        .collect();
    entries.sort();
    assert_eq!(
        entries,
        ["README.md", "design", "engineering", "plan", "research"],
        "docs/ holds only its index and the four kinds: put a doc in design/ (the game), research/ (what it rests on), \
         plan/ (the work) or engineering/ (the code), and list it in docs/README.md and AGENTS.md"
    );
    // a design doc says what the game is; its milestones and progress are
    // its plan, under the same name in plan/
    let mut planned_in_design = vec![];
    for dir in ["docs/design", "docs/engineering"] {
        for e in std::fs::read_dir(root().join(dir)).unwrap().flatten() {
            let text = std::fs::read_to_string(e.path()).unwrap_or_default();
            for line in text.lines().filter(|l| l.starts_with('#')) {
                let heading = line.trim_start_matches('#').trim();
                // a date in a heading is the work's (`(2026-11-09)`): a design
                // or a way of working has none
                let dated = heading
                    .as_bytes()
                    .windows(10)
                    .any(|w| w.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() }));
                let planned = ["Milestones", "Progress", "Left open"].contains(&heading)
                    || ["The brief", "The analysis", "Open after", "The second pass", "What is left"]
                        .iter()
                        .any(|p| heading.starts_with(p));
                if dated || planned {
                    planned_in_design.push(format!("{}: {line}", rel(&e.path())));
                }
            }
        }
    }
    assert!(
        planned_in_design.is_empty(),
        "milestones, progress, briefs, analyses and dated sections belong in the topic's plan (docs/plan/<TOPIC>.md, \
         linked from the doc's *The work*), dated studies in research/: {planned_in_design:#?}"
    );
}

/// Every `docs/…` path named anywhere in the repository (code, docs, skills,
/// tools) exists, and every relative link in a Markdown file resolves: a doc
/// moved or renamed cannot leave a pointer behind.
#[test]
fn every_docs_path_named_exists() {
    // a test's own scratch tree, not the repository's docs
    const NOT_OURS: [&str; 1] = ["docs/keep.md"];
    let path_char = |c: char| c.is_ascii_alphanumeric() || "_./-".contains(c);
    let (mut dangling, mut broken) = (vec![], vec![]);
    for (file, text) in text_files() {
        for (at, _) in text.match_indices("docs/") {
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '/') {
                continue;
            }
            let rest = &text[at..];
            let len = rest.find(|c: char| !path_char(c)).unwrap_or(rest.len());
            let path = rest[..len].trim_end_matches(['.', '-', '/']);
            let placeholder = rest[len..].starts_with(['<', '{', '*']) || path.contains("YYYY");
            if !placeholder && !NOT_OURS.contains(&path) && !root().join(path).exists() {
                dangling.push(format!("{file}: {path}"));
            }
        }
        if !file.ends_with(".md") {
            continue;
        }
        let dir = Path::new(&file).parent().unwrap_or(Path::new(""));
        for (at, _) in text.match_indices("](") {
            let rest = &text[at + 2..];
            let Some(end) = rest.find(')') else { continue };
            let target = &rest[..end];
            let path = target.split('#').next().unwrap_or("");
            let external = path.contains(':') || path.starts_with('/') || path.contains(char::is_whitespace);
            if path.is_empty() || external {
                continue;
            }
            if !root().join(dir).join(path).exists() {
                broken.push(format!("{file}: ({target})"));
            }
        }
    }
    assert!(
        dangling.is_empty() && broken.is_empty(),
        "these name docs that do not exist — fix the path (docs/README.md says where each kind is): {dangling:#?}\n\
         these Markdown links lead nowhere — fix the link: {broken:#?}"
    );
}

/// The command line has one list, `docs/engineering/BUILD.md`: every option
/// the executable reads (the tool families' `parse`, `crates/backrooms/src/args/`)
/// is named there, and every option its tables name is read (the README's
/// table had fallen behind by most of them).
#[test]
fn every_command_line_option_is_documented() {
    let option = |t: &str| t.len() > 2 && t.starts_with("--") && t[2..].chars().all(|c| c.is_ascii_lowercase() || c == '-');
    let mut args: Vec<String> = std::fs::read_dir(root().join("crates/backrooms/src/args"))
        .unwrap()
        .flatten()
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect();
    args.push(read("crates/backrooms/src/main.rs"));
    let args: Vec<&str> = args.iter().flat_map(|s| s.split('"')).filter(|t| option(t)).collect();
    let mut read_by_main: Vec<&str> = args;
    read_by_main.sort_unstable();
    read_by_main.dedup();
    assert!(read_by_main.len() > 40, "the args modules read only {} options: have they moved?", read_by_main.len());
    let doc = read("docs/engineering/BUILD.md");
    // `--save` is not named by `--save-to`
    let named = |o: &str| doc.match_indices(o).any(|(i, _)| !doc[i + o.len()..].starts_with(|c: char| c.is_ascii_lowercase() || c == '-'));
    let undocumented: Vec<&&str> = read_by_main.iter().filter(|o| !named(o)).collect();
    let mut in_tables: Vec<&str> = doc
        .lines()
        .filter(|l| l.starts_with("| `--"))
        .flat_map(|l| l.split(|c: char| !(c.is_ascii_lowercase() || c == '-')))
        .filter(|t| option(t))
        .collect();
    in_tables.sort_unstable();
    in_tables.dedup();
    let unread: Vec<&&str> = in_tables.iter().filter(|o| !read_by_main.contains(o)).collect();
    assert!(
        undocumented.is_empty() && unread.is_empty(),
        "docs/engineering/BUILD.md is the command line's list: add a row for each option main.rs reads {undocumented:?}, \
         and drop those it no longer reads {unread:?}"
    );
}

/// The README's diagrams (`docs/engineering/diagrams/`, GitHub issue #7)
/// name the code they draw in their monospaced lines: a module or function
/// of the game crate (the game loop), an xtask command and its words, a
/// skill (the pipelines). Each is still there, or the picture has gone out
/// of date. And each is a picture as GitHub shows one: a title and a
/// description, no script, nothing fetched.
#[test]
fn the_diagrams_name_code_that_exists() {
    const DIR: &str = "docs/engineering/diagrams";
    let mut svgs: Vec<String> = std::fs::read_dir(root().join(DIR))
        .expect("docs/engineering/diagrams/")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".svg"))
        .collect();
    svgs.sort();
    assert_eq!(svgs, ["game-loop.svg", "pipelines.svg"], "the README's two diagrams");
    let game: Vec<String> = rust_files("crates/game/src").iter().map(|p| rel(p)).collect();
    let game_text: String = game.iter().map(|p| read(p)).collect();
    let module = |w: &str| {
        let path = w.replace("::", "/");
        game.iter().any(|g| g.ends_with(&format!("/{path}.rs")) || g.contains(&format!("/{path}/")))
    };
    let xtask_main = read("xtask/src/main.rs");
    let xtask_source = |cmd: &str| -> String {
        let mut text = std::fs::read_to_string(root().join(format!("xtask/src/{cmd}.rs"))).unwrap_or_default();
        for p in rust_files(&format!("xtask/src/{cmd}")) {
            text += &std::fs::read_to_string(p).unwrap_or_default();
        }
        text
    };
    let mut stale = vec![];
    for name in &svgs {
        let svg = read(&format!("{DIR}/{name}"));
        assert!(
            svg.contains("<title")
                && svg.contains("<desc")
                && !svg.contains("<script")
                && !svg.contains("href=\"http")
                && !svg.contains("src=\"http")
                && !svg.contains("@import")
                && !svg.contains("url(http"),
            "{DIR}/{name}: a title and a description, no script, nothing fetched"
        );
        let lines: Vec<String> = svg
            .split("class=\"mono\"")
            .skip(1)
            .map(|r| {
                let t = &r[r.find('>').expect("a text element") + 1..];
                t[..t.find("</text>").expect("a text element")].to_string()
            })
            .collect();
        assert!(!lines.is_empty(), "{DIR}/{name} names no code: its monospaced lines are what this test reads");
        for line in &lines {
            let words: Vec<&str> =
                line.trim_start_matches("cargo xtask ").split([' ', ',', '|']).filter(|w| !w.is_empty() && *w != "…").collect();
            let ok = if name == "game-loop.svg" {
                match line.split_once('(') {
                    // a call: the function exists
                    Some((f, _)) => game_text.contains(&format!("fn {f}(")),
                    None => words.iter().all(|w| module(w)),
                }
            } else if words[0].starts_with("add-") {
                words.iter().all(|w| root().join(format!(".agents/skills/{w}/SKILL.md")).exists())
            } else {
                let source = xtask_source(words[0]);
                xtask_main.contains(&format!("Some(\"{}\") =>", words[0]))
                    && words[1..].iter().all(|w| source.contains(&format!("\"{w}\"")))
            };
            if !ok {
                stale.push(format!("{name}: {line}"));
            }
        }
    }
    assert!(
        stale.is_empty(),
        "these lines of the README's diagrams name code that is no longer there: draw them again ({DIR}/README.md): {stale:#?}"
    );
}

/// The README says what the project is, briefly (GitHub issue #7): its
/// header, an opening paragraph, then *The game* (with its grid of four
/// pictures), *The harness* (with its two diagrams) and *Research and
/// materials*, in that order and nothing else; every picture it shows is in
/// the repository; and the detail stays in the docs it links, so it stays
/// short.
#[test]
fn the_readme_says_what_the_project_is() {
    let readme = read("README.md");
    assert!(readme.starts_with("# The liminal game\n"), "README.md begins with its header, `# The liminal game`");
    let sections: Vec<&str> = readme.lines().filter_map(|l| l.strip_prefix("## ")).collect();
    assert_eq!(
        sections,
        ["The game", "The harness", "Research and materials"],
        "README.md's sections are the issue's (#7); put more detail in a doc and link it"
    );
    let opening = &readme[readme.find('\n').unwrap()..readme.find("\n## ").unwrap()];
    assert!(opening.trim().len() > 200, "README.md opens with a paragraph that says what the project is");
    let section = |name: &str| {
        let at = readme.find(&format!("\n## {name}\n")).unwrap() + 1;
        let rest = &readme[at..];
        &rest[..rest[3..].find("\n## ").map_or(rest.len(), |e| e + 3)]
    };
    // what a section shows: `![alt](path)` and `<img src="path">`
    let pictures = |text: &str| -> Vec<String> {
        let mut out = vec![];
        for (at, _) in text.match_indices("![") {
            let rest = &text[at..];
            if let Some(open) = rest.find("](")
                && let Some(len) = rest[open + 2..].find(')')
            {
                out.push(rest[open + 2..open + 2 + len].to_string());
            }
        }
        for (at, _) in text.match_indices("<img src=\"") {
            let rest = &text[at + 10..];
            out.push(rest[..rest.find('"').unwrap()].to_string());
        }
        out
    };
    let game = pictures(section("The game"));
    assert!(
        game.len() == 4 && game.iter().all(|p| p.starts_with("docs/design/screenshots/")),
        "*The game* shows a grid of four screenshots from docs/design/screenshots/: {game:?}"
    );
    let harness = pictures(section("The harness"));
    assert_eq!(
        harness,
        ["docs/engineering/diagrams/game-loop.svg", "docs/engineering/diagrams/pipelines.svg"],
        "*The harness* shows the game loop and the pipelines"
    );
    for p in game.iter().chain(&harness) {
        assert!(root().join(p).is_file(), "README.md shows {p}, which is not in the repository");
    }
    let lines = readme.lines().count();
    assert!(lines <= 140, "README.md is {lines} lines: it says what the project is, and links the docs for the rest");
}

/// The project's licence (GitHub issue #8): the Liminal license 1.0, the MIT
/// license's clauses unchanged and in their order, then the Liminal clause;
/// every crate's manifest points at it (it is no SPDX id, so `license-file`),
/// and the README names it.
#[test]
fn the_licence_is_mits_clauses_and_the_liminal_clause() {
    const MIT: [&str; 3] = [
        "Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated \
         documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation \
         the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to \
         permit persons to whom the Software is furnished to do so, subject to the following conditions:",
        "The above copyright notice and this permission notice shall be included in all copies or substantial portions of \
         the Software.",
        "THE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO \
         THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE \
         AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, \
         TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE \
         SOFTWARE.",
    ];
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let licence = read("LICENSE");
    assert!(licence.starts_with("Liminal license 1.0\n"), "LICENSE begins with its name, `Liminal license 1.0`");
    assert!(licence.lines().any(|l| l.starts_with("Copyright (c) ")), "LICENSE keeps MIT's copyright line");
    let flat = words(&licence);
    let at: Vec<usize> =
        MIT.iter().map(|c| flat.find(&words(c)).unwrap_or_else(|| panic!("LICENSE must keep this MIT clause unchanged: {c}"))).collect();
    let liminal = flat.find("Liminal clause").expect("LICENSE has its Liminal clause");
    assert!(at.windows(2).all(|w| w[0] < w[1]) && at[2] < liminal, "MIT's clauses in their order, then the Liminal clause");
    for term in ["creepypasta", "before sleep", "AI agent", "ASCII art", "No proof or log"] {
        assert!(flat.contains(term), "the Liminal clause says `{term}`");
    }
    let manifest = read("Cargo.toml");
    assert!(
        manifest.contains("license-file = \"LICENSE\"") && !manifest.contains("license = "),
        "the workspace's package metadata names the LICENSE file (`license-file`), not an SPDX id"
    );
    let mut stack = vec![root().join("crates"), root().join("xtask")];
    let mut not_pointing = vec![];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() && !p.ends_with("target") {
                stack.push(p);
            } else if p.file_name().is_some_and(|n| n == "Cargo.toml")
                && !std::fs::read_to_string(&p).unwrap_or_default().contains("license-file.workspace = true")
            {
                not_pointing.push(rel(&p));
            }
        }
    }
    assert!(not_pointing.is_empty(), "every crate inherits the licence (`license-file.workspace = true`): {not_pointing:?}");
    assert!(read("README.md").contains("](LICENSE)"), "README.md names the licence");
}

/// The placers live by theme (GitHub issue #2): `place_<name>`, of theme T
/// in `world::tables::PLACER_THEME` (unlisted: domestic, as the game reads
/// it), is registered by `crates/placers/placers_<T>/` from its own module
/// `src/<name>.rs` (a leading digit spelled: `8_track_tapes` in
/// `eight_track_tapes.rs`). What several placers share is in a theme's
/// `shared` module or `placers_kit`, never another placer's module.
#[test]
fn placers_live_by_theme_a_module_each() {
    // its theme as the game reads it (`placer_theme_of`: unlisted, domestic)
    let theme_of = |name: &str| game::world::build::placer_theme_of(name);
    let module_of = |name: &str| {
        let s = name.strip_prefix("place_").unwrap_or(name);
        let digits = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
        match s.chars().next().and_then(|c| c.to_digit(10)) {
            Some(d) => format!("{}{}", digits[d as usize], &s[1..]),
            None => s.to_string(),
        }
    };
    let mut registry: Vec<(&'static str, game::base::state::PlacerFn)> = vec![];
    placers::register_all(&mut registry);
    let (mut wrong, mut seen) = (vec![], std::collections::BTreeSet::new());
    for e in std::fs::read_dir(root().join("crates/placers")).unwrap().flatten() {
        let dir = e.file_name().to_string_lossy().to_string();
        let Some(t) = dir.strip_prefix("placers_").filter(|t| *t != "kit") else { continue };
        let lib: String = read(&format!("crates/placers/{dir}/src/lib.rs")).split_whitespace().collect();
        // each `r.push(("place_x", module::place_y));`, however rustfmt wraps it
        for reg in lib.split("r.push((\"").skip(1) {
            let Some((name, rest)) = reg.split_once("\",") else { continue };
            let path = rest.split("))").next().unwrap_or("");
            let (module, func) = path.split_once("::").unwrap_or((path, ""));
            seen.insert(name.to_string());
            if theme_of(name) != t {
                wrong.push(format!("{name} is {}'s, registered by placers_{t}", theme_of(name)));
            }
            if module != module_of(name)
                || !func.starts_with("place_")
                || !root().join(format!("crates/placers/{dir}/src/{module}.rs")).exists()
            {
                wrong.push(format!("{name} is registered as {path} in placers_{t}, not from its own {}.rs", module_of(name)));
            }
        }
    }
    let registered: std::collections::BTreeSet<String> = registry.iter().map(|(n, _)| n.to_string()).collect();
    assert_eq!(seen, registered, "the registrations read from the theme crates' lib.rs are not placers::register_all's");
    assert!(
        wrong.is_empty(),
        "a placer lives in its theme's crate, in a module of its own named as it is registered \
         (crates/placers/placers_<theme>/src/<name>.rs; docs/engineering/DEVELOPMENT.md, Adding a placer): {wrong:#?}"
    );
}

/// The props' sources are by theme too (GitHub issue #2), in both toolchains,
/// Blender's `assets/src/blender/props/` and Marmor's
/// `assets/src/marmor/props/`: a folder per placer theme, and `game/` for what
/// the game places itself, each holding families named for what they are; a
/// family's file name is its batch in the build, so it is unique across both
/// (one toolchain builds it: `.py` or `.marmor`); nothing else at the top but
/// the contract (README.md) and the build's self-test (zz_selftest).
#[test]
fn prop_sources_live_by_theme() {
    let themes = ["bathroom", "core", "domestic", "industrial", "nature", "occult", "office", "party", "toys", "victorian", "game"];
    let (mut wrong, mut names) = (vec![], std::collections::BTreeMap::<String, Vec<String>>::new());
    for (tree, ext) in [("assets/src/blender/props", "py"), ("assets/src/marmor/props", "marmor")] {
        let dir = root().join(tree);
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let p = e.path();
            if name.starts_with('.') || name == "__pycache__" || name == "README.md" || name == format!("zz_selftest.{ext}") {
                continue;
            }
            if !p.is_dir() || !themes.contains(&name.as_str()) {
                wrong.push(format!("{tree}/{name}: not a theme's folder"));
                continue;
            }
            for f in std::fs::read_dir(&p).unwrap().flatten() {
                let fname = f.file_name().to_string_lossy().to_string();
                if let Some(stem) = fname.strip_suffix(&format!(".{ext}")) {
                    names.entry(stem.to_string()).or_default().push(format!("{name} ({ext})"));
                } else if fname != "__pycache__" && !fname.starts_with('.') {
                    wrong.push(format!("{tree}/{name}/{fname}: a family is a .{ext} (its notes go to docs/research/props-remodelling/)"));
                }
            }
        }
    }
    wrong.extend(
        names
            .iter()
            .filter(|(_, at)| at.len() > 1)
            .map(|(n, at)| format!("{n} is in {at:?}: a family's name is its batch, one of each, in one toolchain")),
    );
    assert!(names.len() > 60, "only {} families found under assets/src/{{blender,marmor}}/props", names.len());
    assert!(
        wrong.is_empty(),
        "the props' sources go by theme (assets/src/blender/props/README.md, assets/src/marmor/props/README.md): {wrong:#?}"
    );
}

#[test]
fn the_fast_check_skips_only_tests_that_exist() {
    let check = read("xtask/src/check.rs");
    let i = check.find("const FAST_SKIP").expect("FAST_SKIP in xtask/src/check.rs");
    let list = &check[i..check[i..].find("];").unwrap() + i];
    let names: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    let mut tests = String::new();
    for d in ["crates"] {
        for f in rust_files(d) {
            tests.push_str(&std::fs::read_to_string(&f).unwrap());
        }
    }
    let stale: Vec<&&str> = names.iter().filter(|n| !tests.contains(&format!("fn {n}()"))).collect();
    assert!(
        stale.is_empty(),
        "FAST_SKIP in xtask/src/check.rs names tests that no longer exist: {stale:?} — update the list to the new test names"
    );
}

/// The logs the tools append to merge as appends: `.gitattributes` gives
/// each `merge=union`, so two streams that each recorded a bench run, a
/// verdict or a calibration never meet in a conflict (`docs/plan/CONCURRENCY.md`,
/// C1). A new append-only file goes here and in `.gitattributes` in one
/// commit.
#[test]
fn append_only_logs_merge_as_appends() {
    const LOGS: &[&str] = &[
        "perf/history.csv",
        "perf/creatures.csv",
        "perf/replays.csv",
        "perf/tunnel.csv",
        "crates/backrooms/tests/review/verdicts.jsonl",
        "crates/backrooms/tests/review/calibration.jsonl",
    ];
    let out = std::process::Command::new("git")
        .args(["check-attr", "merge", "--"])
        .args(LOGS)
        .current_dir(root())
        .output()
        .expect("git check-attr");
    let text = String::from_utf8_lossy(&out.stdout);
    let not_union: Vec<&str> = LOGS.iter().copied().filter(|l| !text.contains(&format!("{l}: merge: union"))).collect();
    assert!(
        not_union.is_empty(),
        "these append-only logs have no `merge=union` in .gitattributes: {not_union:?} — add the line, and keep this list the tools'"
    );
}

/// A file a deterministic build writes is merged by rebuilding
/// (`tools/merge/regen.sh`, the clone's mergetool, set by
/// `cargo xtask session start`): two streams that each rebuilt
/// `prop_meshes.bin` or `cutscenes.json` cannot merge its bytes by hand, and
/// the build of the merged sources is the only right answer. (A merge driver
/// cannot do it: git runs drivers before the worktree holds the merged
/// sources, so a rebuild there reads one side's; `git mergetool` runs after.)
/// The script names a command for each file here, and is proved on a
/// repository of its own: two branches each rebuild a file from two sources,
/// the sources merge by themselves, the file conflicts, and the mergetool's
/// file is the build of the merged sources (`docs/plan/CONCURRENCY.md`, C7).
#[test]
fn the_generated_files_merge_by_rebuilding() {
    use std::os::unix::fs::PermissionsExt;
    const GENERATED: &[&str] = &[
        "crates/game/assets/prop_meshes.bin",
        "crates/game/assets/bodies.bin",
        "crates/game/assets/cutscenes.json",
        "crates/game/assets/placement.json",
        "crates/game/assets/voice/lines.tsv",
        "crates/game/assets/voice/you_aside/arrive_01.wav",
    ];
    let script = std::fs::read_to_string(root().join("tools/merge/regen.sh")).expect("tools/merge/regen.sh");
    let named = |f: &str| {
        script.lines().any(|l| {
            let l = l.trim_start();
            l.starts_with(&format!("{f})")) || (f.ends_with(".wav") && l.starts_with("crates/game/assets/voice/*/*.wav)"))
        })
    };
    let unnamed: Vec<&str> = GENERATED.iter().copied().filter(|f| !named(f)).collect();
    assert!(unnamed.is_empty(), "tools/merge/regen.sh names no build for {unnamed:?}");
    assert!(
        std::fs::metadata(root().join("tools/merge/regen.sh")).unwrap().permissions().mode() & 0o111 != 0,
        "tools/merge/regen.sh is executable"
    );
    // the mechanism, on a repository of its own: two branches each change a
    // source of theirs and rebuild the file from both sources; the sources
    // merge by themselves, the file does not (a binary would not), and the
    // mergetool rebuilds it from the merged sources (neither side's bytes)
    let dir = root().join("target/scratch/regen-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("tool.sh"), "#!/bin/sh\ncat a.txt b.txt > \"$3\"\nexit 0\n").unwrap();
    std::fs::write(dir.join(".gitattributes"), "out.bin -diff -merge\n").unwrap();
    let steps = [
        "echo A > a.txt; echo B > b.txt; cat a.txt b.txt > out.bin",
        "git init -q; git config user.email t@t; git config user.name t",
        "git config mergetool.regen.cmd 'sh tool.sh \"$LOCAL\" \"$REMOTE\" \"$MERGED\"'; git config mergetool.regen.trustExitCode true; git config merge.tool regen",
        "git add .; git commit -qm base",
        "git checkout -qb theirs; echo B2 > b.txt; cat a.txt b.txt > out.bin; git commit -qam theirs",
        "git checkout -q main; echo A2 > a.txt; cat a.txt b.txt > out.bin; git commit -qam ours",
        "git merge -q theirs; test -f .git/MERGE_HEAD",
        "git mergetool -y",
        "git commit -qm merged",
    ];
    for a in steps {
        let ok = std::process::Command::new("sh").arg("-c").arg(a).current_dir(&dir).status().unwrap().success();
        assert!(ok, "in the scratch repository: `{a}`");
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("out.bin")).unwrap(),
        "A2\nB2\n",
        "the merged file is the build of the merged sources (neither side's bytes)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// An acceptance is a file of its own (`golden/ACCEPTED/`,
/// `recorded/ACCEPTED/`): one bullet of the log, named by the day and the
/// moment, so two sessions that accept on one day never append to one file.
#[test]
fn acceptances_are_a_file_each() {
    // the golden sets each have their log (C4), beside the log of what was accepted before them
    let mut logs = vec![
        ("crates/backrooms/tests/golden/ACCEPTED", "crates/backrooms/tests/golden/ACCEPTED.md"),
        ("crates/backrooms/tests/recorded/ACCEPTED", "crates/backrooms/tests/recorded/ACCEPTED.md"),
    ];
    for e in std::fs::read_dir(root().join("crates/backrooms/tests/golden")).unwrap().flatten() {
        if e.path().is_dir() && e.path().join("shots.json").exists() {
            logs.push((
                Box::leak(format!("crates/backrooms/tests/golden/{}/ACCEPTED", e.file_name().to_string_lossy()).into_boxed_str()),
                "",
            ));
        }
    }
    for &(dir, old) in &logs {
        assert!(
            old.is_empty() || !root().join(old).exists(),
            "{old} is back: an acceptance is a file in {dir}/ (cargo xtask shots --accept writes one)"
        );
        let mut n = 0;
        for e in std::fs::read_dir(root().join(dir)).unwrap().flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name == "README.md" {
                continue;
            }
            let text = std::fs::read_to_string(e.path()).unwrap();
            let stem = name.strip_suffix(".md").unwrap_or("");
            let dated = stem.len() >= 11 && stem.as_bytes()[4] == b'-' && stem.as_bytes()[7] == b'-' && stem.as_bytes()[10] == b'-';
            assert!(dated && text.starts_with("- 20"), "{dir}/{name}: named YYYY-MM-DD-…, holding one bullet of the log");
            n += 1;
        }
        assert!(old.is_empty() || n > 0, "{dir} holds no acceptance");
    }
}

/// `Game` stops growing (`docs/plan/CONCURRENCY.md`, C5). A field on it is a
/// field every stream adds in the same places (the struct, `new_bare`'s
/// literal, `build_world`'s resets, `session::anchor`, the replay's state
/// hash), so two sessions meet there each time. State lives in its module's
/// own struct, and `Game` holds that: `audio::ambient::Timers` holds the
/// cadences' 116 timers, which were 116 fields here. What truly belongs on
/// `Game` is added by raising `GAME_FIELDS` in the same commit, saying why
/// it can live nowhere else; a field that moves home lowers it.
#[test]
fn game_stops_growing() {
    /// The fields `Game` may have: 512 before the timers moved home (C5), 395
    /// then; 397 since the way in's corridor (W23): `way_in_corridor`, the
    /// corridor's own state as a module struct (`WayInCorridor`), and
    /// `spawn_yaw`, the facing a floor's spawn takes when the corridor lets you
    /// out, set by the build and read where the floor is entered.
    const GAME_FIELDS: usize = 397;
    let src = read("crates/game/src/base/game.rs");
    let body = &src[src.find("pub struct Game {").expect("base/game.rs has Game's struct")..];
    let body = &body[..body.find("\n}\n").expect("the struct's end")];
    let n = body.lines().filter(|l| l.starts_with("    pub ")).count();
    assert!(
        n <= GAME_FIELDS,
        "`Game` has {n} fields, more than the {GAME_FIELDS} it may have: a new field goes in its module's own state struct (as \
         `audio::ambient::Timers` holds the cadences' timers); if it truly belongs on `Game`, raise GAME_FIELDS here and say why"
    );
}

#[test]
fn the_content_ledger_covers_the_content() {
    // the ledger, one file an entry, named by its id
    let mut entries: Vec<serde_json::Value> = vec![];
    let mut stack = vec![root().join("docs/plan/content")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                let v: serde_json::Value =
                    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", rel(&p)));
                let id = v["id"].as_str().expect("a ledger entry has its id").to_string();
                assert_eq!(
                    p.strip_prefix(root().join("docs/plan/content")).unwrap().with_extension("").display().to_string(),
                    id,
                    "{}: a ledger entry's file is named by its id (docs/plan/content/<id>.json)",
                    rel(&p)
                );
                entries.push(v);
            }
        }
    }
    assert!(entries.len() > 50, "the ledger holds {} entries under docs/plan/content/: has it moved?", entries.len());
    let entries: Vec<&serde_json::Value> = entries.iter().collect();
    let ids: std::collections::BTreeSet<&str> = entries.iter().filter_map(|e| e["id"].as_str()).collect();
    let mut missing = vec![];
    // what the code has
    let src = read("crates/game/src/entities/mod.rs");
    for (i, m) in src.match_indices("kind = \"") {
        let k = src[i + m.len()..].split('"').next().unwrap();
        missing.push(format!("creature/{k}"));
    }
    for k in game::level::scp::SCP_KEYS {
        missing.push(format!("anomaly/{k}"));
    }
    // every cutscene of the bundle (`add-cutscene`, step 10)
    for c in game::cutscene::library() {
        missing.push(format!("cutscene/{}", c.id));
    }
    let themes: std::collections::BTreeSet<&str> = game::world::tables::PLACER_THEME.iter().map(|(_, t)| *t).collect();
    for t in themes {
        missing.push(format!("props/{t}"));
    }
    let style = read("docs/design/STYLE.md");
    let block = style.split("```json").nth(1).and_then(|r| r.split("```").next()).expect("docs/design/STYLE.md: style bands");
    let bands: serde_json::Value = serde_json::from_str(block).unwrap();
    for p in bands["purposes"].as_object().unwrap().keys() {
        missing.push(format!("purpose/{}", p.replace(' ', "_")));
    }
    missing.retain(|id| !ids.contains(id.as_str()));
    missing.dedup();
    assert!(
        missing.is_empty(),
        "docs/plan/content/ has no entry for {missing:?} — add docs/plan/content/<id>.json with the checks it must pass"
    );
    // what the ledger names exists
    let mut dangling = vec![];
    for e in entries {
        for c in e["checks"].as_array().into_iter().flatten().filter_map(|c| c.as_str()) {
            let ok = match c.split_once(':') {
                // a golden in its set's folder (crates/backrooms/tests/golden/<set>/)
                Some(("shots", n)) => std::fs::read_dir(root().join("crates/backrooms/tests/golden"))
                    .is_ok_and(|rd| rd.flatten().any(|e| e.path().is_dir() && e.path().join(format!("{n}.png")).exists())),
                Some(("style", p)) => !bands["purposes"][p].is_null(),
                Some(("test", t)) => t.split_once('/').is_some_and(|(cr, f)| {
                    // (a test target is a file, or a folder with a main.rs —
                    // `tests/listen.rs` became `tests/listen/main.rs`)
                    root().join(format!("crates/{cr}/tests/{f}.rs")).exists()
                        || root().join(format!("crates/{cr}/tests/{f}/main.rs")).exists()
                }),
                Some(("lint", "placer-smoke")) => true,
                _ => false,
            };
            if !ok {
                dangling.push(format!("{}: {c}", e["id"].as_str().unwrap_or("?")));
            }
        }
    }
    assert!(dangling.is_empty(), "docs/plan/content/ names checks that do not exist: {dangling:?} — fix the name or add the check");
}

/// FNV-1a 64, as `cargo xtask assets` writes it into the manifest.
fn fnv64(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

#[test]
fn every_embedded_asset_has_a_current_licensed_manifest_entry() {
    // the manifest, an entry a file: `crates/game/assets/manifest/<asset path>.json`, the allowlists in its policy.json
    const MANIFEST: &str = "crates/game/assets/manifest";
    let policy: serde_json::Value =
        serde_json::from_str(&read(&format!("{MANIFEST}/policy.json"))).expect("crates/game/assets/manifest/policy.json is JSON");
    let allowed =
        |k: &str| -> Vec<String> { policy[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect() };
    let (licences, generators, models) = (allowed("allowed_licences"), allowed("allowed_generators"), allowed("allowed_models"));
    let entry_of = |name: &str| -> serde_json::Value {
        std::fs::read_to_string(root().join(format!("{MANIFEST}/{name}.json")))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(serde_json::Value::Null)
    };
    let mut problems = vec![];
    // the meshes, the photographed textures (named `textures/<file>`) and
    // the voice lines (`voice/<persona>/<line>.wav`)
    let voices: Vec<(String, std::fs::DirEntry)> = std::fs::read_dir(root().join("crates/game/assets/voice"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|d| d.path().is_dir())
        .flat_map(|d| {
            let persona = d.file_name().to_string_lossy().to_string();
            std::fs::read_dir(d.path())
                .into_iter()
                .flatten()
                .flatten()
                .map(move |e| (format!("voice/{persona}/{}", e.file_name().to_string_lossy()), e))
                .filter(|(n, _)| n.ends_with(".wav"))
        })
        .collect();
    // a voice line's entry with no file: a line renamed or dropped by hand
    // (`cargo xtask voice write` removes both)
    let mut stack = vec![root().join(MANIFEST).join("voice")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "json") {
                let name = p.strip_prefix(root().join(MANIFEST)).unwrap().with_extension("").display().to_string();
                if !voices.iter().any(|(n, _)| *n == name) {
                    problems.push(format!(
                        "{name}: in the manifest but not in crates/game/assets (rewrite its persona with `cargo xtask voice write`)"
                    ));
                }
            }
        }
    }
    let top = |pred: fn(&str) -> bool| -> Vec<(String, std::fs::DirEntry)> {
        std::fs::read_dir(root().join("crates/game/assets"))
            .unwrap()
            .flatten()
            .map(|e| (e.file_name().to_string_lossy().to_string(), e))
            .filter(|(n, _)| pred(n))
            .collect()
    };
    let files = top(|n| n.ends_with(".bin") || n == "cutscenes.json" || n == "placement.json")
        .into_iter()
        .chain(
            std::fs::read_dir(root().join("crates/game/assets/textures"))
                .unwrap()
                .flatten()
                .map(|e| (format!("textures/{}", e.file_name().to_string_lossy()), e))
                .filter(|(n, _)| n.ends_with(".jpg")),
        )
        .chain(voices);
    for (name, e) in files {
        let entry = entry_of(&name);
        if entry.is_null() {
            problems.push(format!("{name}: no entry in the manifest (crates/game/assets/manifest/{name}.json: where it comes from, its licence, its generator)"));
            continue;
        }
        let fp = fnv64(&std::fs::read(e.path()).unwrap());
        if entry["fingerprint"].as_str() != Some(fp.as_str()) {
            let how = if name.starts_with("voice/") {
                "cargo xtask voice write"
            } else if name == "cutscenes.json" {
                "cargo xtask cutscene write"
            } else if name == "placement.json" {
                "cargo xtask asset write"
            } else {
                "cargo xtask assets …"
            };
            problems.push(format!("{name}: the file changed but its manifest entry did not (fingerprint {fp}); rebuild it with `{how}`, which records it, and say what changed"));
        }
        let lic = entry["licence"].as_str().unwrap_or("");
        if !licences.iter().any(|l| l == lic) {
            problems.push(format!("{name}: licence \"{lic}\" is not in allowed_licences"));
        }
        let r#gen = entry["generator"].as_str().unwrap_or("");
        if !generators.iter().any(|g| g == r#gen) {
            problems.push(format!("{name}: generator \"{gen}\" is not in allowed_generators"));
        }
        // the model that made it, and (a voice line) the one that designed the voice it is cloned from
        for key in ["generative_model", "reference_model"] {
            if let Some(model) = entry[key].as_str()
                && !models.iter().any(|x| x == model)
            {
                problems.push(format!("{name}: {key} \"{model}\" is not in allowed_models (check its licence: non-commercial and territory-limited weights are not allowed)"));
            }
        }
        if name.starts_with("voice/") && entry["generative_model"].as_str().is_none() {
            problems.push(format!("{name}: a voice line names the model that said it (generative_model)"));
        }
        for s in entry["sources"].as_array().into_iter().flatten().filter_map(|s| s.as_str()) {
            if !root().join(s).exists() {
                problems.push(format!("{name}: source {s} does not exist"));
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

/// What the earlier version the game grew from was called, in the forms the
/// repository once used for it. Spelled in pieces (`concat!`) so that this
/// file does not match itself.
const EARLIER_VERSION: &[&str] = &[
    concat!("html", " version"),
    concat!("html", "/js"),
    concat!("html", "-recorded"),
    concat!("js", " version"),
    concat!("web", " version"),
    concat!("backrooms", ".js"),
    concat!("three", ".js"),
    concat!("three", "js"),
    concat!("ported", " from"),
];

/// Deliberate mentions, each with its reason: (file, the form it uses, why).
const EARLIER_VERSION_EXCEPTIONS: &[(&str, &str, &str)] = &[
    (
        "docs/research/SOURCES.md",
        concat!("three", ".js"),
        "cites the source of the windows' ground-projected sky: the GroundedSkybox of that library, research, not this game's past",
    ),
    (
        "docs/research/windows-real.md",
        concat!("three", ".js"),
        "research on the ground-projected sky: quotes that library's GroundedSkybox and links its docs and source",
    ),
    ("docs/research/windows-real.md", concat!("three", "js"), "the same research's link to that library's docs (its domain)"),
];

/// The development-round tags of the earlier version in a text: `R` and
/// three or four digits standing alone (not inside a word, a path or a
/// number), as (line number from 1, tag). EBU R-numbers (loudness) and the
/// IRC's R-sections (building codes) are standards, not rounds.
fn round_tags(text: &str) -> Vec<(usize, String)> {
    let b = text.as_bytes();
    let mut out = vec![];
    for i in 0..b.len() {
        if b[i] != b'R' {
            continue;
        }
        let before_ok = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b"/_-.#".contains(&b[i - 1]));
        let digits = b[i + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        let after = i + 1 + digits;
        let after_ok = after >= b.len() || !(b[after].is_ascii_alphanumeric() || b[after] == b'_');
        let lead = text[..i].trim_end();
        let standard = lead.ends_with("EBU") || lead.ends_with("IRC");
        if before_ok && (3..=4).contains(&digits) && after_ok && !standard {
            out.push((text[..i].matches('\n').count() + 1, text[i..after].to_string()));
        }
    }
    out
}

/// The game stands on its own: no text file names the earlier version it
/// grew from (`EARLIER_VERSION`, but for `EARLIER_VERSION_EXCEPTIONS`), and
/// no Rust or Markdown file carries one of that version's round tags
/// (`round_tags`). Say what a thing is or does in this game instead.
#[test]
fn nothing_names_the_earlier_version() {
    const TEXT: &[&str] = &["rs", "md", "py", "toml", "json", "jsonl", "yml", "yaml", "sh", "metal", "txt", "tsv", "csv"];
    let mut files = vec![];
    let mut stack = vec![root()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if p.is_dir() {
                // build output, the voice tools' Python environments
                // (third-party code, ignored by git: tools/voice/*/.venv)
                // and the agent worktrees (as `text_files`)
                if !["target", ".git", "dist", ".venv", "__pycache__", "worktrees"].contains(&name.as_str()) {
                    stack.push(p);
                }
            } else if p.extension().is_some_and(|x| TEXT.contains(&x.to_string_lossy().as_ref())) {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut found = vec![];
    for f in &files {
        let Ok(text) = std::fs::read_to_string(f) else { continue };
        let file = rel(f);
        let ext = f.extension().unwrap().to_string_lossy().to_string();
        for (n, line) in text.lines().enumerate() {
            let lower = line.to_lowercase();
            for form in EARLIER_VERSION {
                let excused = EARLIER_VERSION_EXCEPTIONS.iter().any(|(ef, eform, _)| *ef == file && eform == form);
                if lower.contains(form) && !excused {
                    found.push(format!("{file}:{}: \"{form}\"", n + 1));
                }
            }
        }
        if ext == "rs" || ext == "md" {
            for (n, tag) in round_tags(&text) {
                found.push(format!("{file}:{n}: round tag {tag}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "these lines name the earlier version the game grew from; say what the thing is or does in this game \
         (or, for a citation that must stay, add it to EARLIER_VERSION_EXCEPTIONS with its reason): {found:#?}"
    );
    // every exception is still needed
    for (file, form, why) in EARLIER_VERSION_EXCEPTIONS {
        let text = read(file).to_lowercase();
        assert!(text.contains(form), "{file} no longer mentions \"{form}\": drop its exception ({why})");
    }
}

#[test]
fn round_tags_are_found_and_standards_are_not() {
    let tag = concat!("R", "653");
    assert_eq!(round_tags(&format!("// x\n// {tag} fertilizer spikes")), vec![(2, tag.to_string())]);
    assert_eq!(round_tags(&format!("(R{}–R{})", 220, 227)).len(), 2);
    assert!(round_tags(concat!("EBU R", "128 loudness, EBU\n  R", "128 again")).is_empty());
    assert!(round_tags(concat!("(IRC R", "312.2.1)")).is_empty());
    assert!(round_tags(concat!("frames/R", "0020 and R8Unorm, R", "2D, rooms R4, place_gameplay_r", "1_trigger")).is_empty());
}
