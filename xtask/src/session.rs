//! `cargo xtask session start|list|end|prune`: a worktree a session.
//!
//! ```text
//! cargo xtask session start NAME [--from REF]   a worktree under .agents/worktrees/NAME, on a branch of its name,
//!                                              its target/ a clone of the main checkout's
//! cargo xtask session list                      every worktree: its branch, ahead of and behind origin/main, dirty, last edit
//! cargo xtask session end [--write] [--no-check]   in the worktree: onto origin/main, the fast check; with --write,
//!                                              removed once its commits are on origin/main
//! cargo xtask session prune [--write]           the worktrees merged and idle a week (listed; removed with --write)
//! ```
//!
//! Several sessions work at once, and a shared checkout has one index: a
//! plain `git commit` there takes whatever another session staged
//! (`3e30fef1`, sixty files of the materials remake under the Poolrooms'
//! message). A session in a worktree of its own has an index of its own, and
//! the hook (`pre-bash`) refuses the commit that would take another's files.
//! What kept sessions in one checkout was the build: a worktree's own
//! `target/` is 39 GB. On APFS every file is cloned (`clonefile`, through
//! `std::fs::copy`), so the new `target/` costs nothing until its files
//! change, and cargo reuses it across the move (a path package's hash is
//! taken relative to the workspace root), so the first build there links
//! rather than compiles (`docs/plan/CONCURRENCY.md`, C3).
use crate::{flag, opt, root};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// What `target/` holds that a new worktree must not inherit: the hook's
/// ledgers, locks and last check (this worktree's sessions are its own), the
/// scratch of other sessions and cargo's temporary folder.
const NOT_CLONED: &[&str] = &["xtask", "scratch", "tmp"];

/// A session's worktree that has not been touched this long, with its work
/// on `origin/main`, is a finished session's.
const IDLE: Duration = Duration::from_secs(7 * 24 * 3600);

pub fn session(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("start") => start(&args[1..]),
        Some("list") => list(),
        Some("end") => end(&args[1..]),
        Some("prune") => prune(args),
        _ => Err("usage: cargo xtask session start NAME [--from REF] | list | end [--write] | prune [--write]".into()),
    }
}

/// `git` in `dir`, its stdout, failing loudly.
fn git_at(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").current_dir(dir).args(args).output().map_err(|e| format!("git {args:?}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!("git {} in {}: {}", args.join(" "), dir.display(), String::from_utf8_lossy(&out.stderr).trim()))
    }
}

fn git(args: &[&str]) -> Result<String, String> {
    git_at(&root(), args)
}

/// The main checkout: the one whose `.git` is a folder (a worktree's is a file).
fn main_checkout() -> Result<PathBuf, String> {
    let common = git(&["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    let dir = PathBuf::from(common.trim()).canonicalize().map_err(|e| format!("{}: {e}", common.trim()))?;
    dir.parent().map(Path::to_path_buf).ok_or_else(|| format!("{}: the repository's .git has no parent", dir.display()))
}

fn worktrees() -> Result<Vec<PathBuf>, String> {
    Ok(git(&["worktree", "list", "--porcelain"])?.lines().filter_map(|l| l.strip_prefix("worktree ")).map(PathBuf::from).collect())
}

fn start(args: &[String]) -> Result<(), String> {
    let Some(name) =
        args.first().filter(|n| n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && !n.starts_with('-'))
    else {
        return Err("usage: cargo xtask session start NAME [--from REF] — NAME in lower-case letters, digits and dashes".into());
    };
    let from = opt(args, "--from").map(String::from).or_else(base);
    // beside the other sessions, under the main checkout's `.agents/worktrees/` (run from a worktree or the main one)
    let dir = main_checkout()?.join(".agents/worktrees").join(name);
    if dir.exists() {
        return Err(format!("{} exists already: a session of that name is under way (`cargo xtask session list`)", dir.display()));
    }
    std::fs::create_dir_all(dir.parent().unwrap()).map_err(|e| e.to_string())?;
    // the branch of its name, from the base: a session's commits are kept by it even if the worktree goes
    let branch = git(&["branch", "--list", name])?;
    let created = if branch.trim().is_empty() {
        let from = from.as_deref().unwrap_or("HEAD");
        git(&["worktree", "add", "-q", "-b", name, dir.to_string_lossy().as_ref(), from]).is_ok()
    } else {
        git(&["worktree", "add", "-q", dir.to_string_lossy().as_ref(), name]).is_ok()
    };
    if !created {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!("could not add the worktree {} (is the branch {name} checked out elsewhere?)", dir.display()));
    }
    // the clone's mergetool for the files a build writes (`tools/merge/regen.sh`):
    // after a merge or a rebase stops on one of them, `git mergetool -y`
    // rebuilds it from the merged sources; set once, for every worktree
    for (k, v) in [
        ("mergetool.regen.cmd", "tools/merge/regen.sh \"$LOCAL\" \"$REMOTE\" \"$MERGED\""),
        ("mergetool.regen.trustExitCode", "true"),
        ("merge.tool", "regen"),
    ] {
        let _ = git(&["config", k, v]);
    }
    // its target/: a clone of the main checkout's
    let main = main_checkout()?;
    let (files, bytes, took) = clone_tree(&main.join("target"), &dir.join("target"))?;
    println!("the worktree {} on {}, from {}", dir.display(), name, git_at(&dir, &["log", "--oneline", "-1"]).unwrap_or_default().trim());
    println!(
        "its target/: {files} files, {:.1} GB cloned from {} in {:.1} s (APFS clonefile: no space until a file changes)",
        bytes as f64 / 1e9,
        main.join("target").display(),
        took.as_secs_f64()
    );
    println!("work there: cd {}", dir.display());
    println!(
        "when done: commit with pathspecs (the hook refuses a commit that takes another session's files), then here `cargo xtask session end` (onto origin/main, the fast check), git push origin HEAD:main, `cargo xtask session end --write`"
    );
    Ok(())
}

/// `origin/main` when there is a remote, else the local `main`.
fn base() -> Option<String> {
    let _ = Command::new("git").current_dir(root()).args(["fetch", "--quiet", "origin"]).output();
    git(&["rev-parse", "--verify", "--quiet", "origin/main"]).is_ok().then(|| "origin/main".to_string())
}

/// Clone `src` onto `dst` file by file (`clonefile` on APFS, through
/// `std::fs::copy`), the mtimes kept so cargo finds its fingerprints fresh,
/// skipping `NOT_CLONED`. The files, their bytes, how long.
fn clone_tree(src: &Path, dst: &Path) -> Result<(u32, u64, Duration), String> {
    let start = SystemTime::now();
    let mut stack = vec![(src.to_path_buf(), dst.to_path_buf())];
    let (mut files, mut bytes) = (0u32, 0u64);
    while let Some((s, d)) = stack.pop() {
        std::fs::create_dir_all(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        for e in std::fs::read_dir(&s).map_err(|err| format!("{}: {err}", s.display()))?.flatten() {
            let (from, to) = (e.path(), d.join(e.file_name()));
            if NOT_CLONED.contains(&e.file_name().to_string_lossy().as_ref()) {
                continue;
            }
            let ty = e.file_type().map_err(|err| format!("{}: {err}", from.display()))?;
            if ty.is_symlink() {
                continue;
            }
            if ty.is_dir() {
                stack.push((from, to));
            } else if ty.is_file()
                && let Ok(meta) = e.metadata()
            {
                let n = std::fs::copy(&from, &to).map_err(|err| format!("{}: {err}", from.display()))?;
                if let Ok(f) = std::fs::File::open(&to)
                    && let Ok(at) = meta.modified()
                {
                    let _ = f.set_modified(at);
                }
                files += 1;
                bytes += n;
            }
        }
    }
    Ok((files, bytes, start.elapsed().unwrap_or_default()))
}

/// One worktree's state, for `list` and `prune`.
struct State {
    path: PathBuf,
    name: String,
    branch: String,
    dirty: usize,
    ahead: usize,
    behind: usize,
    merged: bool,
    last: Option<SystemTime>,
}

fn state(path: &Path) -> State {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let branch = git_at(path, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default().trim().to_string();
    let dirty = git_at(path, &["status", "--porcelain=v1", "-uall"]).unwrap_or_default().lines().count();
    let counts = git_at(path, &["rev-list", "--left-right", "--count", "HEAD...origin/main"]).unwrap_or_default();
    let (ahead, behind) =
        counts.trim().split_once('\t').map_or((0, 0), |(a, b)| (a.trim().parse().unwrap_or(0), b.trim().parse().unwrap_or(0)));
    let merged = git_at(path, &["merge-base", "--is-ancestor", "HEAD", "origin/main"]).is_ok();
    // the last edit: the newest of the hook's ledgers, else the last commit
    let mut last = None;
    if let Ok(rd) = std::fs::read_dir(path.join("target/xtask/hook/sessions")) {
        last = rd.flatten().filter_map(|e| e.metadata().ok().and_then(|m| m.modified().ok())).max();
    }
    if last.is_none()
        && let Ok(secs) = git_at(path, &["log", "-1", "--format=%ct"])
        && let Ok(secs) = secs.trim().parse::<u64>()
    {
        last = SystemTime::UNIX_EPOCH.checked_add(Duration::from_secs(secs));
    }
    State { path: path.to_path_buf(), name, branch, dirty, ahead, behind, merged, last }
}

fn idle_days(s: &State) -> Option<u64> {
    s.last.map(|t| t.elapsed().map_or(0, |d| d.as_secs() / 86_400))
}

fn list() -> Result<(), String> {
    let _ = Command::new("git").current_dir(root()).args(["fetch", "--quiet", "origin"]).output();
    let all = worktrees()?;
    let main = main_checkout()?;
    let mut any = false;
    for p in &all {
        if *p == main || !p.join(".git").exists() {
            continue;
        }
        let s = state(p);
        any = true;
        let idle = idle_days(&s).map_or_else(|| "?".to_string(), |d| format!("{d} d"));
        println!(
            "{:<22} {:<28} {}, {} ahead, {} behind origin/main, {} idle{}, {}",
            s.name,
            s.branch,
            if s.dirty == 0 { "clean" } else { "DIRTY" },
            s.ahead,
            s.behind,
            idle,
            if s.merged { ", merged" } else { "" },
            s.path.display()
        );
    }
    if !any {
        println!("no worktree: the main checkout alone (cargo xtask session start NAME makes one)");
    }
    Ok(())
}

fn prune(args: &[String]) -> Result<(), String> {
    let _ = Command::new("git").current_dir(root()).args(["fetch", "--quiet", "origin"]).output();
    let main = main_checkout()?;
    let mut stale = vec![];
    // every worktree but the main one, wherever a tool put it (Claude Code's own
    // lie beside the repository): merged, clean and idle a week is finished
    for p in worktrees()? {
        if *p == main {
            continue;
        }
        let s = state(&p);
        let idle = idle_days(&s).unwrap_or(0);
        if s.merged && s.dirty == 0 && Duration::from_secs(idle * 86_400) >= IDLE {
            stale.push(s);
        }
    }
    if stale.is_empty() {
        println!("no worktree to prune (merged, clean and idle a week)");
        return Ok(());
    }
    for s in &stale {
        println!("{}: {}, merged, {} d idle {}", s.name, s.branch, idle_days(s).unwrap_or(0), s.path.display());
    }
    if !flag(args, "--write") {
        println!("(listed; `cargo xtask session prune --write` removes them, their branches kept unless merged too)");
        return Ok(());
    }
    for s in &stale {
        git_at(&main, &["worktree", "remove", s.path.to_string_lossy().as_ref()])?;
        // a detached worktree has no branch; a merged one's goes
        if s.branch != "HEAD" && git_at(&main, &["branch", "-d", &s.branch]).is_err() {
            println!("{}: its branch {} kept (not merged into the current branch)", s.name, s.branch);
        }
        println!("removed {}", s.path.display());
    }
    Ok(())
}

fn end(args: &[String]) -> Result<(), String> {
    let here = root();
    let main = main_checkout()?;
    if *here == main {
        return Err("session end runs in the worktree it ends (cd there first); `cargo xtask session list` names them".into());
    }
    let s = state(&here);
    if s.dirty > 0 {
        return Err(format!("{}: {} uncommitted files: commit them (with pathspecs) or throw them away first", here.display(), s.dirty));
    }
    let _ = Command::new("git").current_dir(&here).args(["fetch", "--quiet", "origin"]).output();
    if s.behind > 0 {
        if s.ahead > 0 {
            println!("rebasing onto origin/main ({}/{} ahead/behind)", s.ahead, s.behind);
            git_at(&here, &["rebase", "--quiet", "origin/main"])
                .map_err(|e| format!("{e}\n(rebase stopped: fix the conflicts, `git rebase --continue`, and run this again; a file a build writes, `git mergetool -y` rebuilds it from the merged sources)"))?;
        } else {
            git_at(&here, &["merge", "--ff-only", "--quiet", "origin/main"])?;
        }
    }
    if !flag(args, "--no-check") {
        crate::check::check(&["--fast".to_string()])?;
    }
    let s = state(&here);
    if s.ahead > 0 {
        println!(
            "{} commits not on origin/main: push them with `git push origin {}:main` from here, then `cargo xtask session end --write`",
            s.ahead, s.branch
        );
        return Ok(());
    }
    println!("every commit here is on origin/main");
    if !flag(args, "--write") {
        println!(
            "(kept; `cargo xtask session end --write` removes the worktree{})",
            if s.branch != "HEAD" { " and its branch" } else { "" }
        );
        return Ok(());
    }
    git_at(&main, &["worktree", "remove", here.to_string_lossy().as_ref()])?;
    if s.branch != "HEAD" {
        let _ = git_at(&main, &["branch", "-d", &s.branch]);
    }
    println!("removed {}", here.display());
    Ok(())
}
