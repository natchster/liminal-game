//! `cargo xtask clean [--build] [--write]`: what lies under `target/` that
//! neither cargo nor the game's tools put there (AGENTS.md, *The target
//! folder*): the folders sessions left, with their frames, logs and A/B
//! pairs, and a worktree with a `target/` of its own. Listed with its size;
//! with `--write`, removed. A registered worktree goes with `git worktree
//! remove`, which refuses one with uncommitted work; a folder that is a
//! repository of its own is left and named. What `target/scratch/` holds
//! untouched for `SCRATCH_DAYS` goes the same way, as it does on every stop
//! (`hook::sweep`).
//!
//! A bare `cargo clean` is not the way: it takes `target/` whole, the
//! tools' folders with it (`xtask/hook/`'s ledgers, `voice/`,
//! `texture-sources/`, `trust/`). To thin the build itself, `--build` (or,
//! the whole profile, `cargo clean --release` or `--profile dev`): the
//! tools' folders stay.
//!
//! The build grows like a session's leftovers, and is swept with the rest
//! (`stale_units`, `stale_caches`): cargo writes a unit (a crate's lib, a
//! binary, a test) into `target/<profile>/build/<package>/<hash>/`, the hash
//! of what it was built with, and never removes one. A dependency added, a
//! lock updated, a profile setting changed: every unit downstream is built
//! again into a new folder, the old one staying. What is in use is read, not
//! guessed: a unit is in use while a unit in use depends on it, and a binary,
//! a test or a check nothing depends on while a build wrote it within
//! `BUILD_DAYS`; the rest goes, as does an incremental cache no build has
//! touched as long. `--build` names the build's alone, to thin it and touch
//! nothing else.
use crate::{flag, root};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// The folder under `target/` for whatever a session makes to look at and
/// removes when done.
pub const SCRATCH: &str = "scratch";

/// What `target/scratch/` holds untouched this long is a finished session's,
/// and is swept.
pub const SCRATCH_DAYS: u64 = 7;

/// How long a binary, a test or a check that nothing depends on stays once
/// no build wrote it (a build script's never does), and how long an
/// incremental cache stays once no build touched it.
pub const BUILD_DAYS: u64 = 30;

/// What cargo writes under `target/`: its profiles (`debug`, `release`,
/// `fasttest`: the tests' profile; `aarch64-apple-darwin`: the bundle's
/// `--target`) and its markers.
const CARGO: &[&str] =
    &["debug", "release", "fasttest", "aarch64-apple-darwin", "CACHEDIR.TAG", ".rustc_info.json", ".rustdoc_fingerprint.json"];

/// What the game's tools and tests write under `target/`, each named where
/// it is written (the `hud` test's pictures are loose, `hud-*.png`).
const TOOLS: &[&str] = &[
    "xtask",
    "listen",
    "cartt",
    "carmodels2",
    "proof",
    "voice",
    "texture-sources",
    "asset-refs",
    "asset-sheet",
    "creature-sources",
    "marmor",
    "playtests",
    "lab",
    "replays",
    "replay-frames",
    "from-replay.ocsave",
    "story",
    "personas",
    "building",
    "textures",
    "texture-sheet",
    "texture-sheet.png",
    "texture-stats.tsv",
    "graffiti",
    "jahamun-F2.png",
    "trust",
    SCRATCH,
];

pub fn clean(args: &[String]) -> Result<(), String> {
    if args.iter().any(|a| a != "--write" && a != "--build") {
        return Err("usage: cargo xtask clean [--build] [--write]".into());
    }
    let target = root().join("target");
    // `--build`: the build's folders only, to thin it and touch nothing else
    let (stale, strays) = if flag(args, "--build") { (vec![], vec![]) } else { (stale_scratch(&target), strays(&target)) };
    let units = stale_units(&target);
    let caches = stale_caches(&target);
    if stale.is_empty() && strays.is_empty() && units.is_empty() && caches.is_empty() {
        println!("target/ holds nothing beside cargo's and the tools' folders, and every build folder is in use.");
        return Ok(());
    }
    let mut total = 0;
    for p in &stale {
        let s = size(p);
        total += s;
        println!("  {:>10}  {}  (untouched {SCRATCH_DAYS} days)", human(s), rel(&target, p));
    }
    for p in &strays {
        let s = size(p);
        total += s;
        let note = match kind(p) {
            Kind::Worktree => "  (a worktree: git worktree remove)",
            Kind::Repository => "  (a repository of its own: left alone)",
            _ => "",
        };
        println!("  {:>10}  {}{note}", human(s), rel(&target, p));
    }
    // the build's: a package's units on a line, an incremental cache its own
    let mut packages: BTreeMap<PathBuf, (usize, u64)> = BTreeMap::new();
    for p in &units {
        let s = size(p);
        total += s;
        let e = packages.entry(parent(p)).or_default();
        e.0 += 1;
        e.1 += s;
    }
    for (package, (n, s)) in &packages {
        let unit = if *n == 1 { "unit" } else { "units" };
        println!("  {:>10}  {}/  ({n} {unit} no build uses)", human(*s), rel(&target, package));
    }
    for p in &caches {
        let s = size(p);
        total += s;
        println!("  {:>10}  {}  (untouched {BUILD_DAYS} days)", human(s), rel(&target, p));
    }
    let all = stale.iter().chain(&strays).chain(&units).chain(&caches).count();
    if !flag(args, "--write") {
        let write = if flag(args, "--build") { "cargo xtask clean --build --write" } else { "cargo xtask clean --write" };
        println!("{} in {} entries under target/: `{write}` removes them.", human(total), all);
        return Ok(());
    }
    let mut left = vec![];
    for p in stale.iter().chain(&strays).chain(&units).chain(&caches) {
        let k = kind(p);
        match remove(p, k) {
            Ok(()) => println!("removed {}{}", rel(&target, p), if k == Kind::Worktree { " (git worktree remove)" } else { "" }),
            Err(e) => left.push(format!("{}: {e}", rel(&target, p))),
        }
    }
    if left.is_empty() { Ok(()) } else { Err(left.join("\n")) }
}

/// What neither cargo nor the tools put under `target`, by name.
pub fn strays(target: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(target) else { return vec![] };
    let mut out: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            n != ".DS_Store" && !n.starts_with("hud-") && !CARGO.contains(&n.as_str()) && !TOOLS.contains(&n.as_str())
        })
        .collect();
    out.sort();
    out
}

/// What `target/scratch/` holds untouched for `SCRATCH_DAYS`, by name.
fn stale_scratch(target: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(target.join(SCRATCH)) else { return vec![] };
    let mut out: Vec<PathBuf> =
        entries.flatten().map(|e| e.path()).filter(|p| older_than(p, Duration::from_secs(SCRATCH_DAYS * 86_400))).collect();
    out.sort();
    out
}

/// Removes what `target/scratch/` holds untouched for `SCRATCH_DAYS`: what
/// it removed.
pub fn sweep_scratch(target: &Path) -> Vec<PathBuf> {
    let mut swept = vec![];
    for p in stale_scratch(target) {
        if remove(&p, kind(&p)).is_ok() {
            swept.push(p);
        }
    }
    swept
}

/// The unit folders under `target/<profile>/build/` that no build uses
/// again, by path. A unit's fingerprint (`fingerprint/<unit>`) is the hash
/// every unit depending on it records, so use is followed, not guessed: a
/// unit is in use while a unit in use depends on it, and a unit nothing
/// depends on (a binary, a test, a check; a dependency never is one) is in
/// use while a build wrote it within `BUILD_DAYS`. A build script nothing
/// depends on is never in use, and neither is what only leads to it. What is
/// not in use is swept, whatever its age: a later build that needs it builds
/// it again where it was.
pub fn stale_units(target: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for profile in profiles(target) {
        out.extend(stale_in(&profile));
    }
    out.sort();
    out
}

/// One unit folder: where it is, when it was built, the hash its dependents
/// record, the hashes it records for its own dependencies, and whether it is
/// a build script's.
struct Unit {
    folder: PathBuf,
    json: PathBuf,
    hash: String,
    deps: Vec<u64>,
    script: bool,
}

/// The unit folders under one profile's `build/` that no build uses.
fn stale_in(profile: &Path) -> Vec<PathBuf> {
    let mut units: Vec<Unit> = vec![];
    let mut by_hash: HashMap<String, usize> = HashMap::new();
    for package in dirs(&profile.join("build")) {
        for folder in dirs(&package) {
            let Some(unit) = Unit::read(&folder) else { continue };
            units.push(unit);
            by_hash.insert(units.last().expect("just pushed").hash.clone(), units.len() - 1);
        }
    }
    // `uses[i]`: the units `i` depends on, found by the hash it records
    let mut uses: Vec<Vec<usize>> = vec![vec![]; units.len()];
    // `used_by[i]`: the units that depend on `i`
    let mut used_by: Vec<Vec<usize>> = vec![vec![]; units.len()];
    for (i, u) in units.iter().enumerate() {
        for dep in &u.deps {
            if let Some(&d) = by_hash.get(&hex_le(*dep)) {
                uses[i].push(d);
                used_by[d].push(i);
            }
        }
    }
    // in use: what a build wrote within the month and nothing depends on
    // (save a build script), and what those depend on
    let month = Duration::from_secs(BUILD_DAYS * 86_400);
    let mut in_use = vec![false; units.len()];
    let mut queue: Vec<usize> =
        (0..units.len()).filter(|&i| used_by[i].is_empty() && !units[i].script && !older_than(&units[i].json, month)).collect();
    while let Some(i) = queue.pop() {
        if !std::mem::replace(&mut in_use[i], true) {
            queue.extend(&uses[i]);
        }
    }
    units.iter().zip(&in_use).filter(|(_, used)| !**used).map(|(u, _)| u.folder.clone()).collect()
}

/// `hash` as the bytes its fingerprint file holds: little-endian, in hex.
fn hex_le(hash: u64) -> String {
    let mut hex = String::with_capacity(16);
    for b in hash.to_le_bytes() {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// The incremental caches under `target/<profile>/incremental/` that no
/// build has touched for `BUILD_DAYS`, by path.
pub fn stale_caches(target: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = profiles(target)
        .iter()
        .flat_map(|p| dirs(&p.join("incremental")))
        .filter(|p| older_than(p, Duration::from_secs(BUILD_DAYS * 86_400)))
        .collect();
    out.sort();
    out
}

/// Removes the unit folders and incremental caches no build uses: what it
/// removed.
pub fn sweep_build(target: &Path) -> Vec<PathBuf> {
    let mut swept =
        stale_units(target).into_iter().chain(stale_caches(target)).filter(|p| remove(p, Kind::Folder).is_ok()).collect::<Vec<_>>();
    swept.sort();
    swept
}

/// The folders under `target/` that cargo builds a profile into (`debug/`,
/// `release/`, `fasttest/`, `aarch64-apple-darwin/release/`): one with a
/// `build/` of its own, one or two deep.
fn profiles(target: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    for a in dirs(target) {
        if a.join("build").is_dir() {
            out.push(a.clone());
        }
        for b in dirs(&a) {
            if b.join("build").is_dir() {
                out.push(b);
            }
        }
    }
    out
}

impl Unit {
    /// What a unit folder says of itself: its fingerprint (`fingerprint/
    /// <unit>.json`: the dependencies it records, each as the hash its
    /// fingerprint file holds, `deps`' fourth field) and its own (`finger-
    /// print/<unit>`, the same hash in hex). None for a folder cargo did not
    /// finish.
    fn read(folder: &Path) -> Option<Unit> {
        let fingerprints = folder.join("fingerprint");
        let json = entries(&fingerprints).into_iter().filter(|p| p.extension().is_some_and(|e| e == "json")).max_by_key(|p| mtime(p))?;
        let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&json).ok()?).ok()?;
        let deps = v["deps"].as_array()?.iter().filter_map(|d| d[3].as_u64()).collect();
        let hash = std::fs::read_to_string(fingerprints.join(json.file_stem()?)).ok()?.trim().to_string();
        let script = json.file_stem()?.to_string_lossy().starts_with("build-script-")
            || json.file_stem()?.to_string_lossy().starts_with("run-build-script-");
        Some(Unit { folder: folder.to_path_buf(), json, hash, deps, script })
    }
}

/// The folders in `dir`, by name.
fn dirs(dir: &Path) -> Vec<PathBuf> {
    entries(dir).into_iter().filter(|p| p.is_dir()).collect()
}

/// What lies in `dir`, by name.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(dir) else { return vec![] };
    let mut out: Vec<PathBuf> = read.flatten().map(|e| e.path()).collect();
    out.sort();
    out
}

/// When `p` was last written (the epoch, if it cannot be known).
fn mtime(p: &Path) -> SystemTime {
    p.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH)
}

/// `p`'s parent (itself, at a root).
fn parent(p: &Path) -> PathBuf {
    p.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(p).to_path_buf()
}

/// A folder's time moves when something is put in it or taken out: what a
/// session still works in is never `age` old.
fn older_than(p: &Path, age: Duration) -> bool {
    p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|e| e > age)
}

/// What a stray is, for its listing and its removal.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// A registered worktree (its `.git` a file): `git worktree remove`.
    Worktree,
    /// A repository of its own (its `.git` a folder): left alone, it may
    /// hold what is not pushed.
    Repository,
    Folder,
    File,
}

fn kind(p: &Path) -> Kind {
    let git = p.join(".git");
    if git.is_file() {
        return Kind::Worktree;
    }
    if git.is_dir() {
        return Kind::Repository;
    }
    if p.is_dir() { Kind::Folder } else { Kind::File }
}

fn remove(p: &Path, kind: Kind) -> Result<(), String> {
    match kind {
        Kind::Worktree => {
            let out = Command::new("git")
                .current_dir(root())
                .args(["worktree", "remove"])
                .arg(p)
                .output()
                .map_err(|e| format!("git worktree remove: {e}"))?;
            if out.status.success() {
                return Ok(());
            }
            let why = String::from_utf8_lossy(&out.stderr);
            Err(format!("git worktree remove refused it: {}", why.trim().lines().next_back().unwrap_or("")))
        }
        Kind::Repository => Err("a repository of its own: remove it yourself, it may hold what is not pushed".into()),
        Kind::Folder => std::fs::remove_dir_all(p).map_err(|e| e.to_string()),
        Kind::File => std::fs::remove_file(p).map_err(|e| e.to_string()),
    }
}

/// `p`'s size in bytes, its folders walked and its links not followed.
fn size(p: &Path) -> u64 {
    let Ok(md) = std::fs::symlink_metadata(p) else { return 0 };
    if !md.is_dir() {
        return md.len();
    }
    let Ok(entries) = std::fs::read_dir(p) else { return 0 };
    entries.flatten().map(|e| size(&e.path())).sum()
}

/// `12.3 GB`, `450.0 MB`, `8.0 KB`.
fn human(bytes: u64) -> String {
    const K: u64 = 1024;
    let (unit, div) = if bytes >= K * K * K {
        ("GB", K * K * K)
    } else if bytes >= K * K {
        ("MB", K * K)
    } else {
        ("KB", K)
    };
    format!("{:.1} {unit}", bytes as f64 / div as f64)
}

/// `p` from `base`, for a line.
fn rel(base: &Path, p: &Path) -> String {
    p.strip_prefix(base).unwrap_or(p).display().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let t = std::env::temp_dir().join(format!("xtask-clean-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&t);
        std::fs::create_dir_all(&t).unwrap();
        t
    }

    #[test]
    fn only_what_neither_cargo_nor_the_tools_wrote_is_a_stray() {
        let t = scratch_dir("strays");
        for d in [
            "debug",
            "release",
            "fasttest",
            "aarch64-apple-darwin/release",
            "xtask/hook/sessions",
            "listen",
            SCRATCH,
            "f10/wt/target",
            "g6",
        ] {
            std::fs::create_dir_all(t.join(d)).unwrap();
        }
        for f in ["CACHEDIR.TAG", ".rustc_info.json", ".DS_Store", "hud-dead.png", "texture-sheet.png", "jahamun-F2.png", "shot2x.png"] {
            std::fs::write(t.join(f), "x").unwrap();
        }
        let names = |ps: &[PathBuf]| ps.iter().map(|p| rel(&t, p)).collect::<Vec<_>>();
        assert_eq!(names(&strays(&t)), ["f10", "g6", "shot2x.png"]);
        // a worktree and a repository of its own are told apart
        std::fs::write(t.join("g6/.git"), "gitdir: /elsewhere/.git/worktrees/g6").unwrap();
        std::fs::create_dir_all(t.join("f10/.git")).unwrap();
        assert_eq!(kind(&t.join("g6")), Kind::Worktree);
        assert_eq!(kind(&t.join("f10")), Kind::Repository);
        assert_eq!(kind(&t.join("shot2x.png")), Kind::File);
        assert_eq!(size(&t.join("shot2x.png")), 1);
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn scratch_is_swept_once_a_week_has_passed() {
        let t = scratch_dir("scratch");
        for f in [SCRATCH, "scratch/old", "scratch/old/deeper", "scratch/new"].map(|d| t.join(d)) {
            std::fs::create_dir_all(&f).unwrap();
        }
        for f in ["scratch/old/frame.png", "scratch/old/deeper/frame.png", "scratch/new/frame.png"] {
            std::fs::write(t.join(f), "x").unwrap();
        }
        // a week and a day old: its files and then its folder
        let then = std::time::SystemTime::now() - Duration::from_secs((SCRATCH_DAYS + 1) * 86_400);
        for f in ["scratch/old/frame.png", "scratch/old/deeper/frame.png", "scratch/old/deeper", "scratch/old"] {
            std::fs::File::open(t.join(f)).unwrap().set_modified(then).unwrap();
        }
        assert_eq!(sweep_scratch(&t), [t.join("scratch/old")]);
        assert!(!t.join("scratch/old").exists());
        assert!(t.join("scratch/new/frame.png").exists());
        // with nothing stale, nothing goes
        assert!(sweep_scratch(&t).is_empty());
        assert!(t.join("scratch/new").exists());
        let _ = std::fs::remove_dir_all(&t);
    }

    /// A unit folder: its fingerprint's hash file, and the fingerprint a
    /// dependent reads (`<unit>.json`, the hashes of its dependencies as
    /// cargo records them), written `days` ago.
    fn unit(t: &Path, folder: &str, name: &str, hash: &str, deps: &[&str], days: u64) -> PathBuf {
        let fp = t.join(folder).join("fingerprint");
        std::fs::create_dir_all(&fp).unwrap();
        std::fs::write(fp.join(name), hash).unwrap();
        let deps: Vec<String> = deps.iter().map(|d| format!("[1,\"{}\",false,{}]", d.replace('-', "_"), recorded(d))).collect();
        let json = fp.join(format!("{name}.json"));
        std::fs::write(&json, format!("{{\"deps\":[{}]}}", deps.join(","))).unwrap();
        std::fs::File::open(&json).unwrap().set_modified(SystemTime::now() - Duration::from_secs(days * 86_400)).unwrap();
        t.join(folder)
    }

    /// The number a dependent records for a unit whose fingerprint file
    /// holds `hash` (16 hex digits): the same bytes, read little-endian.
    fn recorded(hash: &str) -> u64 {
        let bytes: Vec<u8> = (0..16).step_by(2).map(|i| u8::from_str_radix(&hash[i..i + 2], 16).unwrap()).collect();
        u64::from_le_bytes(bytes.try_into().unwrap())
    }

    #[test]
    fn units_no_build_uses_are_swept() {
        let t = scratch_dir("build");
        // a binary a build wrote this month, its lib, and a lib both it and
        // an older binary use
        let _root = unit(&t, "debug/build/game/root", "bin-game", "0000000000000001", &["0000000000000002", "0000000000000007"], 0);
        let _lib = unit(&t, "debug/build/game/lib", "lib-game", "0000000000000002", &["0000000000000003"], 0);
        let _serde = unit(&t, "debug/build/serde_json/lib", "lib-serde_json", "0000000000000003", &[], 0);
        let libc = unit(&t, "debug/build/libc/lib", "lib-libc", "0000000000000007", &["0000000000000009"], 0);
        // its build script's run, and the script's build: in use through it
        let _run = unit(&t, "debug/build/libc/run", "run-build-script-build-script-build", "0000000000000009", &["000000000000000a"], 40);
        let _script = unit(&t, "debug/build/libc/script", "build-script-build-script-build", "000000000000000a", &[], 40);
        // a binary a month old, and what only it uses, however new: swept
        let root_old = unit(
            &t,
            "debug/build/game/root-old",
            "bin-game",
            "0000000000000004",
            &["0000000000000005", "0000000000000007"],
            BUILD_DAYS + 1,
        );
        let lib_old = unit(&t, "debug/build/game/lib-old", "lib-game", "0000000000000005", &["0000000000000006"], 0);
        let serde_old = unit(&t, "debug/build/serde_json/lib-old", "lib-serde_json", "0000000000000006", &[], 0);
        // a build script's run nothing depends on is never in use; a dependency
        // nothing depends on is, while new; a folder cargo did not finish is
        // not judged
        let run_old = unit(&t, "debug/build/libc/run-old", "run-build-script-build-script-build", "000000000000000b", &[], 0);
        let _orphan = unit(&t, "debug/build/png/lib", "lib-png", "000000000000000c", &[], 0);
        std::fs::create_dir_all(t.join("debug/build/game/unfinished/out")).unwrap();
        assert_eq!(stale_units(&t), [lib_old, root_old, run_old, serde_old]);
        assert_eq!(sweep_build(&t).len(), 4);
        assert!(libc.exists() && t.join("debug/build/libc/run").exists() && t.join("debug/build/png/lib").exists());
        assert!(stale_units(&t).is_empty());
        let _ = std::fs::remove_dir_all(&t);
    }

    #[test]
    fn a_folder_of_known_size_is_named_in_its_units() {
        let t = scratch_dir("size");
        std::fs::write(t.join("a"), vec![0u8; 3 * 1024 + 5]).unwrap();
        assert_eq!(size(&t), 3 * 1024 + 5);
        assert_eq!(human(3 * 1024 + 5), "3.0 KB");
        assert_eq!(human(450 * 1024 * 1024), "450.0 MB");
        assert_eq!(human(12_300_000_000), "11.5 GB");
        let _ = std::fs::remove_dir_all(&t);
    }

    /// Every folder under `target/` that the repository's code, skills and
    /// docs name is one `clean` knows, so a tool's output is never listed as
    /// a session's leftover (and so a new tool's folder is added here).
    #[test]
    fn every_folder_the_repository_names_under_target_is_known() {
        let root = root();
        let files = Command::new("git").current_dir(&root).args(["ls-files"]).output().expect("git ls-files");
        let mut unknown = vec![];
        for f in String::from_utf8_lossy(&files.stdout).lines() {
            if !["rs", "py", "md", "toml", "sh", "yml"].contains(&f.rsplit('.').next().unwrap_or("")) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(root.join(f)) else { continue };
            for (i, _) in text.match_indices("target/") {
                // `crates/target/…` is another folder
                if text[..i].ends_with(|c: char| c == '/' || c == '.' || c == '_' || c.is_ascii_alphanumeric()) {
                    continue;
                }
                let name: String = text[i + 7..].chars().take_while(|c| c.is_ascii_alphanumeric() || "_.-".contains(*c)).collect();
                if !name.is_empty() && !name.starts_with("hud-") && !CARGO.contains(&name.as_str()) && !TOOLS.contains(&name.as_str()) {
                    unknown.push(format!("{f}: target/{name}"));
                }
            }
        }
        assert!(unknown.is_empty(), "a folder under target/ that `cargo xtask clean` does not know: {unknown:#?}");
    }
}
