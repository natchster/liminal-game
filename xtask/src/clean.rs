//! `cargo xtask clean [--write]`: what lies under `target/` that neither
//! cargo nor the game's tools put there (CLAUDE.md, *The target folder*):
//! the folders sessions left, with their frames, logs and A/B pairs, and a
//! worktree with a `target/` of its own. Listed with its size; with
//! `--write`, removed. A registered worktree goes with `git worktree
//! remove`, which refuses one with uncommitted work; a folder that is a
//! repository of its own is left and named. What `target/scratch/` holds
//! untouched for `SCRATCH_DAYS` goes the same way, as it does on every stop
//! (`hook::sweep`).
//!
//! A bare `cargo clean` is not the way: it takes `target/` whole, the
//! tools' folders with it (`xtask/hook/`'s ledgers, `voice/`,
//! `texture-sources/`, `trust/`). To thin the build itself, `cargo clean
//! --release` or `--profile dev`: the profiles are cargo's, the rest stays.
use crate::{flag, root};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The folder under `target/` for whatever a session makes to look at and
/// removes when done.
pub const SCRATCH: &str = "scratch";

/// What `target/scratch/` holds untouched this long is a finished session's,
/// and is swept.
pub const SCRATCH_DAYS: u64 = 7;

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
    if args.iter().any(|a| a != "--write") {
        return Err("usage: cargo xtask clean [--write]".into());
    }
    let target = root().join("target");
    let stale = stale_scratch(&target);
    let strays = strays(&target);
    if stale.is_empty() && strays.is_empty() {
        println!("target/ holds nothing beside cargo's and the tools' folders.");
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
    if !flag(args, "--write") {
        println!("{} in {} entries under target/: `cargo xtask clean --write` removes them.", human(total), stale.len() + strays.len());
        return Ok(());
    }
    let mut left = vec![];
    for p in stale.iter().chain(&strays) {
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
