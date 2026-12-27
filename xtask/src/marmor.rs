//! The Marmor prop families: `assets/src/marmor/props/<theme>/<family>.marmor`,
//! the prop pipeline's second toolchain beside Blender's `propkit`
//! (`assets.rs`; the contract is `assets/src/marmor/props/README.md`).
//!
//! A family is one Marmor-Pipe script, built Z-up in metres. `assets props`
//! prepends the kit (`assets/src/marmor/kit.marmor`: the game's +Y-up
//! coordinates as `gmove`/`grot`, the frames, the hard-surface shapes),
//! appends every part's shading (what `propkit.finish` gives: the crease
//! angle and the weighted normals, `smooth(35) | average_normals(face_area,
//! 50)`, unless the part's lines say `# shade=flat` or `# smooth=N`), runs
//! `marmor eval --strict` and packs the `.glb` the way the game reads it
//! (glTF is Y-up: the game's own frame). A `<part>__frame_<kind>` part holds
//! the primitive's bounds the part must fill. A part whose last op is
//! `noisy(…)` is built clean and displaced by `assets/src/marmor/noise.py`
//! in Blender, with propkit's own Perlin, so a ported part keeps its shape.
//!
//! Marmor is found as `$MARMOR`, else `marmor` on the path, else
//! `target/marmor/bin/marmor`; when that is missing it is built once from its
//! pinned tag with `cargo install --git`, as MakeHuman's files are fetched
//! once (`bodies.rs`): a pure-Rust workspace, no downloaded binary.
use crate::assets::{PropPart, pack_part};
use crate::root;
use base64::Engine as _;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The Marmor the families are built with: move it on purpose, with every
/// family rebuilt and compared (the shapes follow its kernel).
const TAG: &str = "v0.7.0";
const REPO: &str = "https://github.com/AndreaDev3D/Marmor";

const FRAME_KINDS: [&str; 6] = ["box", "cyl", "sphere", "torus", "plane", "other"];

pub(crate) fn dir() -> PathBuf {
    root().join("assets/src/marmor/props")
}

/// Marmor's binary: `$MARMOR`, else one on the path, else the one built here.
pub(crate) fn binary() -> Result<String, String> {
    if let Ok(m) = std::env::var("MARMOR") {
        return Ok(m);
    }
    if Command::new("marmor").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return Ok("marmor".into());
    }
    let local = root().join("target/marmor/bin/marmor");
    if local.exists() {
        return Ok(local.to_string_lossy().into_owned());
    }
    println!("[marmor] building Marmor {TAG} from {REPO} into target/marmor/ (once; a few minutes)");
    let install = root().join("target/marmor");
    let run = |locked: bool| {
        let mut c = Command::new("cargo");
        c.arg("install").arg("--root").arg(&install).args(["--git", REPO, "--tag", TAG]);
        if locked {
            c.arg("--locked");
        }
        c.arg("marmor-cli").output()
    };
    let first = run(true).map_err(|e| format!("running cargo install: {e}"))?;
    let o = if first.status.success() {
        first
    } else {
        println!("[marmor] --locked did not build; again without it");
        run(false).map_err(|e| format!("running cargo install: {e}"))?
    };
    if !o.status.success() || !local.exists() {
        let err = String::from_utf8_lossy(&o.stderr);
        let tail: String = err.chars().rev().take(600).collect::<String>().chars().rev().collect();
        return Err(format!("building Marmor {TAG} failed (set $MARMOR to a built binary): {tail}"));
    }
    Ok(local.to_string_lossy().into_owned())
}

pub(crate) fn version() -> String {
    let Ok(b) = binary() else { return String::new() };
    Command::new(&b)
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().next().unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

/// Every Marmor family: (family, theme, path), sorted.
pub(crate) fn families() -> Vec<(String, String, PathBuf)> {
    let mut out = vec![];
    let mut stack = vec![dir()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "marmor") {
                // the self-test sits at the tree's root, built by name (`--batch zz_selftest`)
                let dname = d.file_name().unwrap().to_string_lossy();
                let theme = if dname == "props" { "selftest" } else { dname.as_ref() };
                out.push((p.file_stem().unwrap().to_string_lossy().into_owned(), theme.to_string(), p));
            }
        }
    }
    out.sort();
    out
}

/// Which toolchains a `--batch` names: `None` is a full build (every family
/// of both); `Some(items)` the items each builds.
pub(crate) struct Split {
    pub(crate) blender: Option<Vec<String>>,
    pub(crate) marmor: Option<Vec<String>>,
}

/// An item is a Marmor family or theme (`assets/src/marmor/props/<theme>/
/// <family>.marmor`) or a Blender one (`assets/src/blender/props/`); one
/// that is neither is an error.
pub(crate) fn split_batches(batches: Option<&str>) -> Result<Split, String> {
    let Some(b) = batches else {
        return Ok(Split { blender: None, marmor: None });
    };
    let fams = families();
    let themes: std::collections::BTreeSet<&str> = fams.iter().map(|f| f.1.as_str()).collect();
    let (mut bl, mut mm, mut unknown) = (vec![], vec![], vec![]);
    for item in b.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if fams.iter().any(|f| f.0 == item) || themes.contains(item) {
            mm.push(item.to_string());
        } else if blender_has(item) {
            bl.push(item.to_string());
        } else {
            unknown.push(item.to_string());
        }
    }
    if !unknown.is_empty() {
        return Err(format!(
            "--batch {}: no Marmor or Blender family or theme of that name (assets/src/marmor/props/<theme>/<family>.marmor, assets/src/blender/props/<theme>/<family>.py)",
            unknown.join(",")
        ));
    }
    Ok(Split { blender: Some(bl), marmor: Some(mm) })
}

/// Whether `item` is a Blender family (`<theme>/<item>.py`) or a theme (a
/// folder with families) under `assets/src/blender/props/`.
fn blender_has(item: &str) -> bool {
    let mut stack = vec![root().join("assets/src/blender/props")];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n == item)
                    && std::fs::read_dir(&p).into_iter().flatten().flatten().any(|e| e.path().extension().is_some_and(|x| x == "py"))
                {
                    return true;
                }
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "py") && p.file_stem().is_some_and(|n| n == item) {
                return true;
            }
        }
    }
    false
}

/// Build the selected Marmor families (`items`: `None` is all of them; else
/// the families and themes named) and pack every part the way the game
/// stores it. Reports each family like `props.py` does; an error in any
/// family (a strict check, a frame, a budget) fails the build.
pub(crate) fn build(items: Option<&[String]>, out: &Path, blender: &str) -> Result<Vec<PropPart>, String> {
    let all = families();
    let chosen: Vec<(String, String, PathBuf)> = match items {
        // a full build leaves the self-test out (zz_selftest is built by name)
        None => all.into_iter().filter(|(f, _, _)| !f.starts_with("zz_")).collect(),
        Some(items) => all.into_iter().filter(|(f, t, _)| items.iter().any(|i| i == f || i == t)).collect(),
    };
    if chosen.is_empty() {
        return Ok(vec![]);
    }
    let bin = binary()?;
    let kit = std::fs::read_to_string(root().join("assets/src/marmor/kit.marmor")).map_err(|e| e.to_string())?;
    let mut parts: Vec<PropPart> = vec![];
    let mut jobs: Vec<Value> = vec![];
    for (family, theme, path) in &chosen {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let built = build_family(bin.as_str(), family, &text, &kit, out)?;
        println!("[marmor] {theme}/{family}: {}", built.report);
        parts.extend(built.parts);
        if let Some(job) = built.noisy {
            jobs.push(job);
        }
    }
    parts.extend(noise_pass(&jobs, out, blender)?);
    Ok(parts)
}

struct Built {
    parts: Vec<PropPart>,
    /// the Blender pass's job (`noise.py`'s input) when a part is displaced
    noisy: Option<Value>,
    report: String,
}

fn build_family(bin: &str, family: &str, text: &str, kit: &str, out: &Path) -> Result<Built, String> {
    let script = parse(text, family)?;
    // the script Marmor runs: the kit, the family without its noisy ops, every clean part's shading
    let mut body = String::new();
    for s in &script.stmts {
        body.push_str(&s.lines.join("\n"));
        body.push('\n');
    }
    for p in script.parts.iter().filter(|p| p.exported && p.frame.is_none() && p.noisy.is_none()) {
        body.push_str(&format!("{} = {} | {}\n", p.name, p.name, p.shade()));
    }
    let path = out.join(format!("{family}.marmor"));
    std::fs::write(&path, format!("{kit}\n{body}")).map_err(|e| e.to_string())?;
    let glb = out.join(format!("{family}.glb"));
    let has_noise = script.parts.iter().any(|p| p.noisy.is_some());
    let obj = out.join(format!("{family}.obj"));
    let mut cmd = Command::new(bin);
    cmd.args(["eval", "--scene", "--strict", "--json", "--out"]).arg(&glb);
    if has_noise {
        cmd.arg("--out").arg(&obj);
    }
    cmd.arg(&path);
    let o = cmd.output().map_err(|e| format!("running Marmor ({bin}): {e}"))?;
    let stdout = String::from_utf8_lossy(&o.stdout);
    let stderr = String::from_utf8_lossy(&o.stderr);
    let report: Value = stdout
        .lines()
        .find(|l| l.starts_with('{'))
        .and_then(|l| serde_json::from_str(l).ok())
        .ok_or_else(|| format!("Marmor ({bin}) on {family} gave no report: {}", stderr.chars().take(600).collect::<String>()))?;
    if !o.status.success() || report["ok"] != true {
        let why = report["error"].as_str().map(str::to_string).unwrap_or_else(|| stderr.chars().take(600).collect::<String>());
        return Err(format!("{family}.marmor: {why}"));
    }
    let (mut errors, mut warnings) = (vec![], vec![]);
    // the frames' bounds (Marmor's Z-up report) into the game's frame, by the part each frames
    let mut frames: std::collections::BTreeMap<String, (String, [f64; 3], [f64; 3])> = Default::default();
    for p in script.parts.iter().filter(|p| p.frame.is_some()) {
        let Some((lo, hi)) = part_bounds(&report, &p.name) else {
            errors.push(format!("{}: Marmor did not report it", p.name));
            continue;
        };
        frames.insert(p.base(), (p.frame.clone().unwrap(), lo, hi));
    }
    let g = read_glb(&glb)?;
    let mut parts = vec![];
    let mut tris = 0usize;
    let mut noisy: serde_json::Map<String, Value> = Default::default();
    for p in script.parts.iter().filter(|p| p.exported && p.frame.is_none()) {
        let Some((kind, flo, fhi)) = frames.get(&p.name).cloned() else {
            errors.push(format!("{}: no frame (write {}__frame_<kind> = f_box(…); README, A part)", p.name, p.name));
            continue;
        };
        let Some((lo, hi)) = part_bounds(&report, &p.name) else {
            errors.push(format!("{}: Marmor did not report it", p.name));
            continue;
        };
        // a noisy part is packed after the Blender pass; a clean one from the .glb
        let (d, t) = if let Some(n) = &p.noisy {
            let mut j = n.to_json(p.smooth_angle(), p.flat);
            j["f"] = json!(kind);
            j["fmin"] = json!(flo);
            j["fmax"] = json!(fhi);
            noisy.insert(p.name.clone(), j);
            (None, report["parts"][&p.name]["tris"].as_u64().unwrap_or(0) as usize)
        } else {
            let Some(me) = mesh(&g, &p.name) else {
                errors.push(format!("{}: not in the .glb", p.name));
                continue;
            };
            let mut d = match quantize(&me) {
                Ok(d) => d,
                Err(e) => {
                    errors.push(format!("{}: {e}", p.name));
                    continue;
                }
            };
            d["f"] = json!(kind);
            d["fmin"] = json!(flo);
            d["fmax"] = json!(fhi);
            (Some(d), me.idx.len() / 3)
        };
        tris += t;
        let dev = frame_deviation(lo, hi, flo, fhi);
        if dev > 0.35 {
            errors.push(format!("{}: {:.0} % off its frame (over 35 %)", p.name, dev * 100.0));
        } else if dev > 0.10 {
            warnings.push(format!("{}: {:.0} % off its frame", p.name, dev * 100.0));
        }
        let budget = p.budget.unwrap_or_else(|| budget_for(flo, fhi));
        if t > budget * 5 / 4 {
            errors.push(format!("{}: {t} tris, over 125 % of its budget ({budget}; `# budget=N` on its lines raises it)", p.name));
        } else if t > budget {
            warnings.push(format!("{}: {t} tris over its budget ({budget})", p.name));
        }
        if let Some(d) = d {
            match pack_part(&p.name, &d) {
                Ok(pp) => parts.push(pp),
                Err(e) => errors.push(e),
            }
        }
    }
    let secs = report["elapsed_ms"].as_f64().map(|ms| format!(", {:.1}s", ms / 1000.0)).unwrap_or_default();
    let report = format!("{} parts, {tris} tris, {} errors, {} warnings{secs}", parts.len() + noisy.len(), errors.len(), warnings.len());
    for w in &warnings {
        println!("  warning: {w}");
    }
    if !errors.is_empty() {
        let listed: String = errors.iter().map(|e| format!("\n  error: {e}")).collect();
        return Err(format!("{family}.marmor: {listed}"));
    }
    let noisy = if noisy.is_empty() { None } else { Some(json!({ "family": family, "obj": obj, "parts": noisy })) };
    Ok(Built { parts, noisy, report })
}

/// The Blender pass: `noise.py` displaces every noisy part with propkit's
/// Perlin and finishes it; its JSON is packed like `props.py`'s.
fn noise_pass(jobs: &[Value], out: &Path, blender: &str) -> Result<Vec<PropPart>, String> {
    if jobs.is_empty() {
        return Ok(vec![]);
    }
    std::fs::write(out.join("noise.json"), serde_json::to_string(jobs).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let o = Command::new(blender)
        .args(["--background", "--factory-startup", "--python-exit-code", "1", "--python"])
        .arg(root().join("assets/src/marmor/noise.py"))
        .arg("--")
        .arg(out)
        .output()
        .map_err(|e| format!("running Blender ({blender}) for the noise pass: {e}; set $BLENDER"))?;
    let log = String::from_utf8_lossy(&o.stdout);
    for l in log.lines().filter(|l| l.starts_with("[noise]")) {
        println!("{l}");
    }
    if !o.status.success() || log.contains("Traceback") {
        let _ = std::fs::write(out.join("noise.log"), format!("{log}{}", String::from_utf8_lossy(&o.stderr)));
        return Err(format!("the noise pass failed; full output in {}", out.join("noise.log").display()));
    }
    let mut parts = vec![];
    for job in jobs {
        let family = job["family"].as_str().unwrap_or("");
        let packed: Value = crate::shots::read_json(&out.join(format!("{family}.noise.json")));
        for (name, spec) in job["parts"].as_object().into_iter().flatten() {
            let Some(mut d) = packed.get(name).cloned() else {
                return Err(format!("the noise pass did not pack {name} ({family})"));
            };
            for k in ["f", "fmin", "fmax"] {
                d[k] = spec[k].clone();
            }
            parts.push(pack_part(name, &d)?);
        }
    }
    Ok(parts)
}

/// props.py's `check_frame`: how far the part strays outside / falls short
/// of its frame, relative to the frame's size on that axis (a thin axis may
/// bow or crumple by a quarter of the part's size).
fn frame_deviation(lo: [f64; 3], hi: [f64; 3], flo: [f64; 3], fhi: [f64; 3]) -> f64 {
    let big = (0..3).map(|k| fhi[k] - flo[k]).fold(0.0, f64::max);
    let mut worst: f64 = 0.0;
    for k in 0..3 {
        let ext = (fhi[k] - flo[k]).max(0.25 * big);
        if ext > 1e-9 {
            worst = worst.max((lo[k] - flo[k]).abs() / ext).max((hi[k] - fhi[k]).abs() / ext);
        }
    }
    worst
}

/// propkit's `budget_for(frame)`: the triangle budget from the size of the thing.
fn budget_for(fmin: [f64; 3], fmax: [f64; 3]) -> usize {
    let d = (0..3).map(|k| (fmax[k] - fmin[k]).powi(2)).sum::<f64>().sqrt();
    match d {
        d if d < 0.03 => 100,
        d if d < 0.12 => 280,
        d if d < 0.4 => 560,
        d if d < 1.2 => 1100,
        _ => 1800,
    }
}

fn f3(v: &Value) -> [f64; 3] {
    let a = v.as_array().cloned().unwrap_or_default();
    [0, 1, 2].map(|i| a.get(i).and_then(|x| x.as_f64()).unwrap_or(0.0))
}

/// A part's bounds in Marmor's report (Z-up), in the game's frame.
fn part_bounds(report: &Value, name: &str) -> Option<([f64; 3], [f64; 3])> {
    let p = &report["parts"][name];
    if p.is_null() {
        return None;
    }
    let (a, b) = (f3(&p["bbox_min"]), f3(&p["bbox_max"]));
    Some(([a[0], a[2], -b[1]], [b[0], b[2], -a[1]]))
}

// ------------------------------------------------------------- the script

struct Part {
    name: String,
    exported: bool,
    /// `Some(kind)` for a `<part>__frame_<kind>` part
    frame: Option<String>,
    noisy: Option<Noise>,
    budget: Option<usize>,
    smooth: Option<f64>,
    flat: bool,
}

impl Part {
    /// the part a `<part>__frame_<kind>` part frames (its own name otherwise)
    fn base(&self) -> String {
        match self.name.rfind("__frame_") {
            Some(i) => self.name[..i].to_string(),
            None => self.name.clone(),
        }
    }
    fn shade(&self) -> String {
        if self.flat {
            "flat()".into()
        } else {
            format!("smooth({}) | average_normals(mode=\"face_area\", weight=50)", self.smooth.unwrap_or(35.0))
        }
    }
    fn smooth_angle(&self) -> f64 {
        self.smooth.unwrap_or(35.0)
    }
}

/// propkit's `noisy(s, amount, scale, seed, axis)`, in the game's frame
struct Noise {
    amount: f64,
    scale: f64,
    seed: f64,
    axis: Option<[f64; 3]>,
}

impl Noise {
    fn to_json(&self, smooth: f64, flat: bool) -> Value {
        json!({ "amount": self.amount, "scale": self.scale, "seed": self.seed, "axis": self.axis, "smooth": smooth, "flat": flat })
    }
}

struct Stmt {
    name: Option<String>,
    lines: Vec<String>,
}

struct Script {
    stmts: Vec<Stmt>,
    parts: Vec<Part>,
}

/// A family's lines into its statements and parts: every `name = pipe` is a
/// part (exported unless its name starts with `_`), its continuation lines
/// start with `|`, an indented comment line belongs to it, `# budget=N`,
/// `# smooth=N` and `# shade=flat` in its comments say how it is budgeted
/// and shaded, and a `noisy(…)` on the last continuation line is taken out
/// to be run in Blender. Anything else is Marmor's to judge when it runs.
fn parse(text: &str, family: &str) -> Result<Script, String> {
    let mut stmts: Vec<Stmt> = vec![];
    let mut open = false;
    for (i, raw) in text.lines().enumerate() {
        let t = raw.trim_start();
        let at = |what: &str| format!("{family}.marmor line {}: {what}", i + 1);
        if t.is_empty() {
            open = false;
        } else if t.starts_with('#') {
            if open {
                stmts.last_mut().unwrap().lines.push(raw.to_string());
            }
        } else if t.starts_with('|') {
            if !open {
                return Err(at("a `|` continuation with nothing before it"));
            }
            stmts.last_mut().unwrap().lines.push(raw.to_string());
        } else {
            let name = if t.starts_with("def ") {
                None
            } else if let Some((n, _)) = top_level_eq(t) {
                let n = n.trim();
                if n.is_empty() || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || n.starts_with(|c: char| c.is_ascii_digit())
                {
                    return Err(at(&format!("`{n} =` is not a name")));
                }
                Some(n.to_string())
            } else {
                None
            };
            stmts.push(Stmt { name, lines: vec![raw.to_string()] });
            open = true;
        }
    }
    let mut parts = vec![];
    for s in &mut stmts {
        let Some(name) = s.name.clone() else { continue };
        let (mut budget, mut smooth, mut flat) = (None, None, false);
        for l in &s.lines {
            let Some(c) = l.split('#').nth(1) else { continue };
            if let Some(b) = number_after(c, "budget=") {
                budget = Some(b as usize);
            }
            if let Some(v) = number_after(c, "smooth=") {
                smooth = Some(v);
            }
            if c.replace(' ', "").contains("shade=flat") {
                flat = true;
            }
        }
        let frame = name.rfind("__frame_").map(|i| name[i + "__frame_".len()..].to_string());
        if let Some(k) = &frame
            && !FRAME_KINDS.contains(&k.as_str())
        {
            return Err(format!("{family}.marmor: {name}: the frame kind is one of {}", FRAME_KINDS.join(", ")));
        }
        let mut noisy = None;
        if frame.is_none() {
            // a `noisy(…)` on the last continuation line: taken out, run in Blender
            let ops: Vec<usize> =
                s.lines.iter().enumerate().skip(1).filter(|(_, l)| l.trim_start().starts_with('|')).map(|(i, _)| i).collect();
            if let Some(&last) = ops.last() {
                let after = s.lines[last].trim_start()[1..].split('#').next().unwrap_or("").trim();
                if let Some(args) = after.strip_prefix("noisy(") {
                    noisy = Some(parse_noise(args.strip_suffix(')').unwrap_or(args), &name)?);
                    s.lines.remove(last);
                }
            }
            let inline = s.lines[0].split('#').next().unwrap_or("").contains("noisy(")
                || s.lines.iter().skip(1).any(|l| l.trim_start().starts_with('|') && l.contains("noisy("));
            if inline {
                return Err(format!(
                    "{family}.marmor: noisy must be the last op of {name}, on its own `  | noisy(…)` line (an op after it would run on the clean shape): move it last, or build the crumpled shape another way"
                ));
            }
        }
        let exported = !name.starts_with('_');
        parts.push(Part { name, exported, frame, noisy, budget, smooth, flat });
    }
    Ok(Script { stmts, parts })
}

/// `k = v` at the top level of `s` (not inside brackets, not `==` or `=>`).
fn top_level_eq(s: &str) -> Option<(&str, &str)> {
    let b = s.as_bytes();
    let mut depth = 0i32;
    for i in 0..b.len() {
        match b[i] {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth -= 1,
            b'=' if depth == 0 && b.get(i + 1) != Some(&b'=') && (i == 0 || b[i - 1] != b'=') && b.get(i + 1) != Some(&b'>') => {
                return Some((&s[..i], &s[i + 1..]));
            }
            _ => {}
        }
    }
    None
}

fn number_after(s: &str, key: &str) -> Option<f64> {
    s.find(key)
        .and_then(|i| s[i + key.len()..].split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).next())
        .and_then(|n| n.parse().ok())
}

/// a call's arguments, split at the top-level commas; `k=v` is a keyword
fn parse_args(s: &str) -> Vec<(Option<String>, String)> {
    let (mut out, mut depth, mut cur) = (vec![], 0i32, String::new());
    for c in s.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out.into_iter()
        .map(|a| match top_level_eq(&a) {
            Some((k, v)) => (Some(k.trim().to_string()), v.trim().to_string()),
            None => (None, a),
        })
        .collect()
}

/// `noisy(amount, scale=20, seed=0, axis=None | (x, y, z))` as propkit's
fn parse_noise(args: &str, name: &str) -> Result<Noise, String> {
    let mut pos: Vec<f64> = vec![];
    let (mut scale, mut seed, mut axis) = (20.0, 0.0, None);
    for (k, v) in parse_args(args) {
        let f = || v.parse::<f64>().map_err(|_| format!("{name}: noisy: `{v}` is not a number"));
        match k.as_deref() {
            Some("amount") => pos.push(f()?),
            Some("scale") => scale = f()?,
            Some("seed") => seed = f()?,
            Some("axis") => axis = parse_axis(&v, name)?,
            Some(other) => return Err(format!("{name}: noisy takes amount, scale, seed, axis (not {other})")),
            None => pos.push(f()?),
        }
    }
    let amount = *pos.first().ok_or_else(|| format!("{name}: noisy needs an amount"))?;
    if pos.len() > 1 {
        scale = pos[1];
    }
    if pos.len() > 2 {
        seed = pos[2];
    }
    Ok(Noise { amount, scale, seed, axis })
}

fn parse_axis(v: &str, name: &str) -> Result<Option<[f64; 3]>, String> {
    let t = v.trim();
    if t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("null") {
        return Ok(None);
    }
    let t = t.trim_start_matches('(').trim_end_matches(')');
    let n: Vec<f64> =
        t.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| format!("{name}: noisy axis `{v}`"))?;
    if n.len() != 3 {
        return Err(format!("{name}: noisy axis `{v}` is not (x, y, z)"));
    }
    Ok(Some([n[0], n[1], n[2]]))
}

// ------------------------------------------------------------- the .glb

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

struct Mesh {
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

fn read_glb(path: &Path) -> Result<Glb, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if b.len() < 28 || &b[0..4] != b"glTF" || &b[16..20] != b"JSON" {
        return Err(format!("{}: not a .glb", path.display()));
    }
    let jl = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let json = serde_json::from_slice(&b[20..20 + jl]).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Glb { json, bin: b[20 + jl + 8..].to_vec() })
}

/// An accessor: (count, components, component type, byte offset)
fn accessor(g: &Glb, i: &Value) -> Result<(usize, usize, u64, usize), String> {
    let a = &g.json["accessors"][i.as_u64().unwrap_or(0) as usize];
    let bv = &g.json["bufferViews"][a["bufferView"].as_u64().unwrap_or(0) as usize];
    let n = match a["type"].as_str().unwrap_or("") {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        other => return Err(format!("accessor type {other}")),
    };
    let off = bv["byteOffset"].as_u64().unwrap_or(0) as usize + a["byteOffset"].as_u64().unwrap_or(0) as usize;
    Ok((a["count"].as_u64().unwrap_or(0) as usize, n, a["componentType"].as_u64().unwrap_or(0), off))
}

fn mesh(g: &Glb, name: &str) -> Option<Mesh> {
    let m = g.json["meshes"].as_array()?.iter().find(|m| m["name"] == name)?;
    let p = &m["primitives"][0];
    let read3 = |i: &Value| -> Option<Vec<[f32; 3]>> {
        let (count, n, ct, off) = accessor(g, i).ok()?;
        if n != 3 || ct != 5126 {
            return None;
        }
        Some(
            (0..count)
                .map(|k| {
                    std::array::from_fn(|c| f32::from_le_bytes(g.bin[off + (k * 3 + c) * 4..off + (k * 3 + c) * 4 + 4].try_into().unwrap()))
                })
                .collect(),
        )
    };
    let (count, n, ct, off) = accessor(g, &p["indices"]).ok()?;
    if n != 1 {
        return None;
    }
    let width = match ct {
        5123 => 2,
        5125 => 4,
        _ => return None,
    };
    let idx = (0..count)
        .map(|k| match width {
            2 => u16::from_le_bytes(g.bin[off + k * 2..off + k * 2 + 2].try_into().unwrap()) as u32,
            _ => u32::from_le_bytes(g.bin[off + k * 4..off + k * 4 + 4].try_into().unwrap()),
        })
        .collect();
    Some(Mesh { pos: read3(&p["attributes"]["POSITION"])?, nrm: read3(&p["attributes"]["NORMAL"])?, idx })
}

/// The batch JSON of `props.py` from a glb mesh: positions int16 within the
/// part's bounds, normals int8, indices uint16 (its rounding too). A part
/// over 65535 vertices cannot be stored (the budgets keep every one far under).
fn quantize(m: &Mesh) -> Result<Value, String> {
    if m.pos.len() > 65535 || m.idx.iter().any(|&i| i > 65535) {
        return Err(format!("{} vertices (max 65535)", m.pos.len()));
    }
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in &m.pos {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let (lod, hid) = (lo.map(f64::from), hi.map(f64::from));
    let mut v = Vec::with_capacity(m.pos.len() * 6);
    for p in &m.pos {
        for k in 0..3 {
            let s = hid[k] - lod[k];
            let q = if s < 1e-9 { 0.0 } else { (f64::from(p[k]) - lod[k]) / s * 65534.0 - 32767.0 };
            v.extend((q.round_ties_even().clamp(-32767.0, 32767.0) as i16).to_le_bytes());
        }
    }
    let mut nm = Vec::with_capacity(m.nrm.len() * 3);
    for n in &m.nrm {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let u = if l > 1e-9 { [n[0] / l, n[1] / l, n[2] / l] } else { [0.0, 1.0, 0.0] };
        for k in u {
            nm.push((f64::from(k) * 127.0).round_ties_even().clamp(-127.0, 127.0) as i8 as u8);
        }
    }
    let mut ind = Vec::with_capacity(m.idx.len() * 2);
    // weld corners as `propkit.finish` does: one stored vertex per (position, rounded normal)
    let mut key = std::collections::HashMap::new();
    let (mut v2, mut nm2, mut remap) = (Vec::with_capacity(v.len()), Vec::with_capacity(nm.len()), Vec::with_capacity(m.pos.len()));
    for i in 0..m.pos.len() {
        let (pk, nk) = (&v[i * 6..i * 6 + 6], &nm[i * 3..i * 3 + 3]);
        let k: Vec<u8> = pk.iter().chain(nk).copied().collect();
        let next = key.len() as u16;
        let at = *key.entry(k).or_insert(next);
        if at == next {
            v2.extend_from_slice(pk);
            nm2.extend_from_slice(nk);
        }
        remap.push(at);
    }
    for i in &m.idx {
        ind.extend(remap[*i as usize].to_le_bytes());
    }
    let (n, v, nm) = (key.len(), v2, nm2);
    let r6 = |a: [f64; 3]| a.iter().map(|x| json!((*x * 1e6).round() / 1e6)).collect::<Vec<_>>();
    Ok(json!({
        "n": n, "t": m.idx.len() / 3, "min": r6(lod), "max": r6(hid),
        "v": base64::engine::general_purpose::STANDARD.encode(v),
        "m": base64::engine::general_purpose::STANDARD.encode(nm),
        "i": base64::engine::general_purpose::STANDARD.encode(ind),
    }))
}
