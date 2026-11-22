//! `cargo xtask playtest visual` (`docs/engineering/VISUAL_PLAYTEST.md`): the visual
//! playtest of an area, a level or a set of levels on one or more runs. It
//! builds the game, runs `backrooms --tour` for each seed (its renders, its
//! detectors and its contact sheets), and writes one report of what they
//! found, the flagged first: `target/xtask/playtest/visual/report.md` and
//! `findings.tsv` (every finding of every floor, with its seed and level).
//! The run before is kept beside it (`visual.prev/`: the tour again is
//! compared with it; the tour is the same byte for byte when nothing
//! changed). Run by hand, never by `cargo xtask check`.
use crate::{cargo, flag, opt, root, run};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const USAGE: &str = "usage: cargo xtask playtest visual [--seeds 4242,7] [--levels 1,2,3] [--budget 180]
                              [--area x0,z0,x1,z1] [--size 640x400] [--out DIR] [--no-build] [--quick]
                              [--from-save FILE]   (the save's floor of its run, as it left it)
  (every stand is rendered for the detectors, about 6 minutes a floor; the budget is
   the views the eyes get, a sample stratified by the kind of place; --quick: those only)
  (the game's own flags: --tour-budget, --tour-area, --width/--height; --out defaults to
   target/xtask/playtest/visual/, the run before it kept as visual.prev/)";

/// A view's row of `views.tsv`
#[derive(Clone, Debug, Default)]
struct View {
    name: String,
    look: String,
    edge: String,
    shots_at: String,
    background: usize,
    gaps: usize,
    flicker: usize,
}

/// A row of `findings.tsv`
#[derive(Clone, Debug, Default)]
struct Finding {
    kind: String,
    label: String,
    mesh: String,
    views: usize,
    view: String,
    at: String,
    size: f64,
    flagged: bool,
}

fn table(path: &Path) -> Result<Vec<BTreeMap<String, String>>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines();
    let head: Vec<String> = lines.next().unwrap_or_default().split('\t').map(String::from).collect();
    Ok(lines.map(|l| head.iter().cloned().zip(l.split('\t').map(String::from)).collect()).collect())
}

fn views(path: &Path) -> Result<Vec<View>, String> {
    let n = |r: &BTreeMap<String, String>, k: &str| r.get(k).and_then(|v| v.parse().ok()).unwrap_or(0);
    Ok(table(path)?
        .iter()
        .map(|r| View {
            name: r["name"].clone(),
            look: r["look"].clone(),
            edge: r["edge"].clone(),
            shots_at: r["shots_at"].clone(),
            background: n(r, "background"),
            gaps: n(r, "gaps"),
            flicker: n(r, "flicker"),
        })
        .collect())
}

fn findings(path: &Path) -> Result<Vec<Finding>, String> {
    Ok(table(path)?
        .iter()
        .map(|r| Finding {
            kind: r["kind"].clone(),
            label: r["label"].clone(),
            mesh: r["mesh"].clone(),
            views: r["views"].parse().unwrap_or(0),
            view: r["view"].clone(),
            at: format!("{},{},{}", r["x"], r["y"], r["z"]),
            size: r["size"].parse().unwrap_or(0.0),
            flagged: r["flagged"] == "true",
        })
        .collect())
}

pub fn playtest(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("visual") => visual(&args[1..]),
        _ => Err(USAGE.into()),
    }
}

fn visual(args: &[String]) -> Result<(), String> {
    let budget = opt(args, "--budget").unwrap_or("180");
    let (w, h) = opt(args, "--size").and_then(|s| s.split_once('x')).unwrap_or(("640", "400"));
    let out = opt(args, "--out").map_or_else(|| root().join("target/xtask/playtest/visual"), PathBuf::from);
    if !flag(args, "--no-build") {
        run(cargo().args(["build", "--release", "-p", "backrooms"]))?;
    }
    let out = make_out(&out)?;
    let t0 = std::time::Instant::now();
    // one tour: a seed's floors, or (`--from-save FILE`) the save's floor of
    // its run as the save left it (`docs/engineering/SAVES.md`); what it says
    let tour = |dir: &Path, seed: &str, levels: &str| -> Result<String, String> {
        let mut c = std::process::Command::new(root().join("target/release/backrooms"));
        c.args(["--tour"]).arg(dir).args(["--seed", seed, "--levels", levels, "--tour-budget", budget, "--width", w, "--height", h]);
        // every stand for the detectors (minutes a floor) unless --quick: the eyes' sample only
        if !flag(args, "--quick") {
            c.arg("--tour-all");
        }
        if let Some(a) = opt(args, "--area") {
            c.args(["--tour-area", a]);
        }
        if let Some(f) = opt(args, "--from-save") {
            c.args(["--from-save", f]);
        }
        let o = c.output().map_err(|e| e.to_string())?;
        let said = String::from_utf8_lossy(&o.stdout).to_string();
        print!("{said}");
        if !o.status.success() {
            return Err(format!("backrooms --tour on seed {seed}: {}", String::from_utf8_lossy(&o.stderr).trim()));
        }
        Ok(said)
    };
    let (seeds, levels): (Vec<String>, String) = if opt(args, "--from-save").is_some() {
        // the save's run and floor, as the game read them ("run 7, floor 5")
        let dir = out.join("from-save");
        let said = tour(&dir, "0", "1")?;
        let rest = said.lines().find_map(|l| l.split_once(": run ").map(|x| x.1)).ok_or("the tour did not say the save's run")?;
        let (run, floor) = rest.split_once(", floor ").ok_or("the tour did not say the save's floor")?;
        let (run, floor) = (run.trim().to_string(), floor.trim().to_string());
        std::fs::rename(&dir, out.join(format!("s{run}"))).map_err(|e| e.to_string())?;
        (vec![run], floor)
    } else {
        let seeds: Vec<String> = opt(args, "--seeds").unwrap_or("4242").split(',').map(String::from).collect();
        let levels = opt(args, "--levels").unwrap_or("1,2,3").to_string();
        for seed in &seeds {
            tour(&out.join(format!("s{seed}")), seed, &levels)?;
        }
        (seeds, levels)
    };
    let levels = levels.as_str();
    let report = report(&out, &seeds, levels, budget, args)?;
    std::fs::write(out.join("report.md"), report).map_err(|e| e.to_string())?;
    println!("wrote {} ({:.0} s)", out.join("report.md").display(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// The report: totals, then each floor's gaps, flicker and things, the
/// flagged first, each with its view, its camera and its pictures
fn report(out: &Path, seeds: &[String], levels: &str, budget: &str, args: &[String]) -> Result<String, String> {
    let mut md = String::new();
    let mut all = String::from("seed\tlevel\tkind\tlabel\tmesh\tviews\tview\tat\tsize\tflagged\n");
    writeln!(md, "# Visual playtest\n").unwrap();
    writeln!(
        md,
        "`cargo xtask playtest visual {}`: seeds {}, levels {levels}, {budget} views a floor at most. What to do with it: \
         `.claude/skills/visual-playtest/SKILL.md`; what each detector means: `docs/engineering/VISUAL_PLAYTEST.md`. Detectors find; \
         a person (or the `visual-inspector`) judges: reproduce a finding with `--shots-at` before fixing it.\n",
        args.join(" "),
        seeds.join(", ")
    )
    .unwrap();
    writeln!(
        md,
        "Columns: *views*, the tour's of all the floor (or area) holds (a budget under that leaves stands out); \
         *background*, views where nothing is drawn somewhere (the sky, the void, beyond the far plane: not a fault in itself); \
         *gaps* and *flicker*, views flagged at {FLAG_PX} px or more; *clip*, *body*, *plain* (with unlit and glow) and \
         *coplanar*, things flagged (plain, unlit and glow when two stands agree, unlit and glow only where the place is dark); \
         *doors*, doors a body or an eye gets into from somewhere a body can stand (every door walked up to from every side, \
         `game::debug::doors`: the tour's stands are at edges, and an open leaf is none); \
         *alike*, coplanar faces of one material, listed only. \
         In the pictures the gaps are red, the flicker cyan, the rest the bare render dimmed (the background there magenta). \
         Sizes: clip and body in metres inside, plain in the share of the frame, coplanar in m² of overlap.\n"
    )
    .unwrap();
    writeln!(
        md,
        "| Seed | Level | Views | Background | Gaps | Flicker | Clip | Body | Doors | Plain (flagged) | Coplanar (flagged / alike) |"
    )
    .unwrap();
    writeln!(md, "|---|---|---|---|---|---|---|---|---|---|---|").unwrap();
    let mut floors = vec![];
    for seed in seeds {
        let dir = out.join(format!("s{seed}"));
        let mut ls: Vec<(i32, PathBuf)> = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e}", dir.display()))?
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_prefix('L')).and_then(|n| n.parse().ok()).map(|l| (l, e.path())))
            .collect();
        ls.sort();
        for (l, ldir) in ls {
            let vs = views(&ldir.join("views.tsv"))?;
            let fs = findings(&ldir.join("findings.tsv"))?;
            let meta = std::fs::read_to_string(ldir.join("meta.tsv")).unwrap_or_default();
            let said = |k: &str| meta.lines().find_map(|l| l.strip_prefix(&format!("{k}\t")).map(String::from));
            let of = said("of").unwrap_or_else(|| vs.len().to_string());
            let eyes = said("eyes").unwrap_or_else(|| vs.len().to_string());
            let flag_px: usize = said("flag_px").and_then(|v| v.parse().ok()).unwrap_or(FLAG_PX);
            let flagged = |k: &str| fs.iter().filter(|f| f.kind == k && f.flagged).count();
            let gaps = vs.iter().filter(|v| v.gaps >= flag_px).count();
            let flicker = vs.iter().filter(|v| v.flicker >= flag_px).count();
            writeln!(
                md,
                "| {seed} | {l} | {} of {of} ({eyes} for the eyes) | {} | {gaps} | {flicker} | {} | {} | {} | {} | {} / {} |",
                vs.len(),
                vs.iter().filter(|v| v.background > 0).count(),
                flagged("clip"),
                flagged("body"),
                flagged("door"),
                flagged("plain") + flagged("unlit") + flagged("glow"),
                flagged("coplanar"),
                fs.iter().filter(|f| f.kind == "coplanar_alike").count()
            )
            .unwrap();
            for f in &fs {
                writeln!(
                    all,
                    "{seed}\t{l}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{}",
                    f.kind, f.label, f.mesh, f.views, f.view, f.at, f.size, f.flagged
                )
                .unwrap();
            }
            floors.push((seed.clone(), l, ldir, vs, fs, flag_px));
        }
    }
    std::fs::write(out.join("findings.tsv"), all).map_err(|e| e.to_string())?;
    let rel = |p: &Path| p.strip_prefix(out).map_or_else(|_| p.display().to_string(), |r| r.display().to_string());
    for (seed, l, ldir, vs, fs, flag_px) in &floors {
        let flag_px = *flag_px;
        writeln!(md, "\n## Seed {seed}, level {l}\n").unwrap();
        let cam = |name: &str| vs.iter().find(|v| v.name == name).map_or_default(|v| v.shots_at.clone());
        let mut sheets: Vec<String> = std::fs::read_dir(ldir).map_or_default(|d| {
            d.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with("sheet_")).collect()
        });
        sheets.sort();
        if !sheets.is_empty() {
            writeln!(md, "Sheets: {}\n", sheets.iter().map(|s| format!("`{}`", rel(&ldir.join(s)))).collect::<Vec<_>>().join(", "))
                .unwrap();
        }
        // the pixel detectors, the largest first
        for (what, key) in [("Gaps", 0), ("Flicker", 1)] {
            let mut list: Vec<&View> = vs.iter().filter(|v| if key == 0 { v.gaps >= flag_px } else { v.flicker >= flag_px }).collect();
            list.sort_by_key(|v| std::cmp::Reverse(if key == 0 { v.gaps } else { v.flicker }));
            writeln!(md, "### {what}: {} views\n", list.len()).unwrap();
            for v in list.iter().take(12) {
                let px = if key == 0 { v.gaps } else { v.flicker };
                let pic = ldir.join(format!("{}_{}.png", v.name, if key == 0 { "gaps" } else { "flicker" }));
                writeln!(md, "- `{}` ({}, {} edge): {px} px; `{}`; `--shots-at \"{}\"`", v.name, v.look, v.edge, rel(&pic), v.shots_at)
                    .unwrap();
            }
            if list.len() > 12 {
                writeln!(md, "- … and {} more in `views.tsv`", list.len() - 12).unwrap();
            }
            writeln!(md).unwrap();
        }
        // the things, flagged, by kind
        // a flat or self-lit material: one row a material (its colour, a
        // picture or not, the kind), how many things wear it, where they are
        for kind in ["plain", "unlit", "glow"] {
            let mut by: BTreeMap<String, Vec<&Finding>> = BTreeMap::new();
            for f in fs.iter().filter(|f| f.kind == kind && f.flagged) {
                by.entry(material(&f.mesh)).or_default().push(f);
            }
            if by.is_empty() {
                continue;
            }
            let mut rows: Vec<(String, Vec<&Finding>)> = by.into_iter().collect();
            rows.sort_by_key(|(_, l)| std::cmp::Reverse(l.len()));
            writeln!(md, "### {kind}: {} things of {} materials\n", rows.iter().map(|r| r.1.len()).sum::<usize>(), rows.len()).unwrap();
            for (mat, list) in rows.iter().take(12) {
                let cams: Vec<String> =
                    list.iter().filter(|f| !f.view.is_empty()).take(3).map(|f| format!("`--shots-at \"{}\"`", cam(&f.view))).collect();
                writeln!(md, "- `{mat}`: {} things (e.g. {} `{}`); {}", list.len(), list[0].label, list[0].mesh, cams.join(", ")).unwrap();
            }
            if rows.len() > 12 {
                writeln!(md, "- … and {} more materials in `findings.tsv`", rows.len() - 12).unwrap();
            }
            writeln!(md).unwrap();
        }
        for kind in ["door", "clip", "body", "coplanar"] {
            let list: Vec<&Finding> = fs.iter().filter(|f| f.kind == kind && f.flagged).collect();
            if list.is_empty() {
                continue;
            }
            writeln!(md, "### {kind}: {} things\n", list.len()).unwrap();
            for f in list.iter().take(12) {
                let size = match kind {
                    "clip" | "body" | "door" => format!("{:.2} m inside", f.size),
                    "coplanar" => format!("{:.4} m² overlap", f.size),
                    _ => format!("{:.0}% of the frame", f.size * 100.0),
                };
                let seen = if f.view.is_empty() {
                    "no view sees it".to_string()
                } else if matches!(kind, "clip" | "body" | "door") {
                    // from inside a thing it is not drawn: a camera stepped back sees what vanished
                    format!("`--shots-at \"{}\"`, stepped back: `--shots-at \"{}\"`", cam(&f.view), stepped_back(&cam(&f.view), 0.6))
                } else {
                    format!("`--shots-at \"{}\"`", cam(&f.view))
                };
                writeln!(md, "- {} `{}` ({size}, {} views, first `{}`): {seen}; at {}", f.label, f.mesh, f.views, f.view, f.at).unwrap();
            }
            if list.len() > 12 {
                writeln!(md, "- … and {} more in `findings.tsv`", list.len() - 12).unwrap();
            }
            writeln!(md).unwrap();
        }
        let listed = fs.iter().filter(|f| !f.flagged).count();
        if listed > 0 {
            writeln!(
                md,
                "Listed and not flagged (a plain thing one stand saw; a thing lit by itself where the place is lit, `selflit`: a lamp, a panel, a lit window, as meant; coplanar faces of one material): {listed}, in `findings.tsv`."
            )
            .unwrap();
        }
    }
    Ok(md)
}

/// A view is flagged for gaps or flicker at this many pixels when the tour
/// did not say (its `meta.tsv` gives `game::debug::sight::FLAG_PX`)
const FLAG_PX: usize = 12;

/// What marks a folder this task made: only such a folder is ever moved
/// aside or removed
const MARK: &str = ".visual-playtest";

/// The output folder, made: a new or empty folder, or one this task made
/// before (moved aside as `NAME.prev`, the one before that removed); any
/// other existing folder is refused, so `--out .` or a docs folder is never
/// touched
fn make_out(out: &Path) -> Result<PathBuf, String> {
    let ours = |p: &Path| p.join(MARK).is_file();
    let empty = |p: &Path| std::fs::read_dir(p).is_ok_and(|mut d| d.next().is_none());
    let out = if out.exists() {
        std::fs::canonicalize(out).map_err(|e| e.to_string())?
    } else {
        std::path::absolute(out).map_err(|e| e.to_string())?
    };
    let name = out.file_name().ok_or_else(|| format!("--out {}: not a folder's name", out.display()))?.to_string_lossy().into_owned();
    if out.exists() {
        if ours(&out) {
            let prev = out.with_file_name(format!("{name}.prev"));
            if prev.exists() {
                if !ours(&prev) {
                    return Err(format!("{} is not a playtest's folder (no {MARK}): leave it or remove it by hand", prev.display()));
                }
                std::fs::remove_dir_all(&prev).map_err(|e| e.to_string())?;
            }
            std::fs::rename(&out, &prev).map_err(|e| format!("{} → {}: {e}", out.display(), prev.display()))?;
        } else if !empty(&out) {
            return Err(format!("--out {}: not empty and not a playtest's folder (no {MARK}): give a new or empty folder", out.display()));
        }
    }
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    std::fs::write(out.join(MARK), "made by cargo xtask playtest visual; moved aside or removed by the next run\n")
        .map_err(|e| e.to_string())?;
    Ok(out)
}

/// A material as a finding's mesh names it: its colour and whether it has a
/// picture (`#47504a`, `#ffffff map`); the whole name when it gives none
fn material(mesh: &str) -> String {
    match mesh.find('#') {
        Some(i) if mesh[i + 1..].chars().take(6).all(|c| c.is_ascii_hexdigit()) => {
            let rest = &mesh[i..];
            let end = rest.find(" #").filter(|&e| e > 0).unwrap_or(rest.len());
            rest[..end].trim().to_string()
        }
        _ => mesh.to_string(),
    }
}

/// A `--shots-at` camera `NAME:x,y,z,yaw,pitch` moved `d` metres back
/// along its yaw (forward is (-sin yaw, -cos yaw)), named `NAME_back`
fn stepped_back(cam: &str, d: f64) -> String {
    let Some((name, rest)) = cam.split_once(':') else { return cam.to_string() };
    let n: Vec<f64> = rest.split(',').filter_map(|x| x.parse().ok()).collect();
    if n.len() != 5 {
        return cam.to_string();
    }
    format!("{name}_back:{:.4},{:.4},{:.4},{:.5},{:.5}", n[0] + n[3].sin() * d, n[1], n[2] + n[3].cos() * d, n[3], n[4])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_ranks_the_flagged_and_keeps_every_finding() {
        let out = std::env::temp_dir().join(format!("xtask_playtest_{}", std::process::id()));
        let l = out.join("s7/L2");
        std::fs::create_dir_all(&l).unwrap();
        std::fs::write(
            l.join("views.tsv"),
            "name\tlook\tedge\tcorner\tshots_at\tbackground\tgaps\tgap_blob\tflicker\tflicker_blob\tclip\tbody\tplain\n\
             L2_000_at\tat\twall\tfalse\tL2_000_at:1,2,3,0,0\t40\t30\t30\t0\t0\t0\t0\t0\n\
             L2_001_up\tup\tvoid\tfalse\tL2_001_up:4,5,6,0,1\t900\t500\t500\t20\t20\t1\t0\t0\n\
             L2_002_at\tat\twall\tfalse\tL2_002_at:7,8,9,0,0\t0\t0\t0\t3\t3\t0\t0\t1\n",
        )
        .unwrap();
        std::fs::write(
            l.join("findings.tsv"),
            "kind\tlabel\tmesh\tviews\tview\tx\ty\tz\tsize\tflagged\n\
             clip\tlevel\tbox 4.00x0.13x0.26 #ffffff map #14\t1\tL2_001_up\t1.0\t2.0\t3.0\t0.0611\ttrue\n\
             door\thermetic_door:cell\tbuffer 0.29x2.06x1.23 #ffffff map\t1\tL2_000_at\t1.0\t2.0\t3.0\t0.0880\ttrue\n\
             plain\tcore_locker\tbox #2b2f36\t1\tL2_002_at\t7.0\t8.0\t9.0\t0.2000\tfalse\n",
        )
        .unwrap();
        let md = report(&out, &["7".to_string()], "2", "60", &[]).unwrap();
        assert!(md.contains("| 7 | 2 | 3 of 3 (3 for the eyes) | 2 | 2 | 1 | 1 | 0 | 1 | 0 | 0 / 0 |"), "{md}");
        // a door a body gets into, with the door and its camera
        assert!(
            md.contains("### door: 1 things") && md.contains("hermetic_door:cell `buffer 0.29x2.06x1.23 #ffffff map` (0.09 m inside"),
            "{md}"
        );
        // a clip comes with a camera stepped back from it
        assert!(
            md.contains("stepped back: `--shots-at \"L2_001_up_back:4.0000,5,6.6000,0.00000,1.00000\"`")
                || md.contains("L2_001_up_back:4.0000,5.0000,6.6000"),
            "{md}"
        );
        // the larger gap first, with its camera to reproduce it
        let (a, b) = (md.find("`L2_001_up` (up, void edge): 500 px").unwrap(), md.find("`L2_000_at` (at, wall edge): 30 px").unwrap());
        assert!(a < b);
        assert!(md.contains("--shots-at \"L2_001_up:4,5,6,0,1\""), "{md}");
        assert!(md.contains("0.06 m inside"), "{md}");
        assert!(md.contains("Listed and not flagged"), "{md}");
        // a material named by its colour and picture, an instance's number dropped
        assert_eq!(material("box 0.09x2.06x1.24 #47504a #327"), "#47504a");
        assert_eq!(material("box 4.00x0.13x0.26 #ffffff map #14"), "#ffffff map");
        assert_eq!(material("sheet"), "sheet");
        let all = std::fs::read_to_string(out.join("findings.tsv")).unwrap();
        assert_eq!(all.lines().count(), 4, "{all}");
        assert!(all.contains("7\t2\tplain\tcore_locker"));
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn only_a_folder_it_made_is_ever_moved_or_removed() {
        let base = std::env::temp_dir().join(format!("xtask_out_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("docs")).unwrap();
        std::fs::write(base.join("docs/keep.md"), "kept").unwrap();
        // a folder with something in it that it did not make is refused, and left as it was
        assert!(make_out(&base.join("docs")).is_err());
        assert_eq!(std::fs::read_to_string(base.join("docs/keep.md")).unwrap(), "kept");
        assert!(make_out(Path::new(".")).is_err(), "the working folder is not a playtest's");
        // a new folder is made and marked; made again, the first is moved aside
        let out = base.join("visual");
        let made = make_out(&out).unwrap();
        std::fs::write(made.join("report.md"), "first").unwrap();
        let again = make_out(&out).unwrap();
        assert!(!again.join("report.md").exists());
        assert_eq!(std::fs::read_to_string(base.join("visual.prev/report.md")).unwrap(), "first");
        // a `.prev` it did not make is never removed
        std::fs::remove_dir_all(base.join("visual.prev")).unwrap();
        std::fs::create_dir_all(base.join("visual.prev")).unwrap();
        std::fs::write(base.join("visual.prev/mine.txt"), "x").unwrap();
        assert!(make_out(&out).is_err());
        assert!(base.join("visual.prev/mine.txt").exists());
        let _ = std::fs::remove_dir_all(&base);
    }
}
