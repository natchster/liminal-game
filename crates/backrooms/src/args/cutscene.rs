//! The options of the cutscene tools (`--cutscene`, `--stage`, `--sheet`, `--every`, `--cut-at`, `--cutscene-check`): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Cutscene {
    /// `--cutscene-check FILE`: a compiled cutscene bundle against the game's rules
    pub cutscene_check: Option<String>,
    /// `--cutscene ID`: play a cutscene on its stage (`--stage S`, else its
    /// first) from the library or `--bundle FILE`; with `--sheet DIR` its
    /// frames every `--every` seconds, a contact sheet, its timeline and its
    /// contract; with `--screenshot` and `--cut-at T` the frame at T
    pub cutscene: Option<String>,
    pub stage: Option<String>,
    pub sheet: Option<String>,
    pub every: f64,
    pub cut_at: Option<f64>,
}

impl Default for Cutscene {
    fn default() -> Self {
        Cutscene { cutscene_check: None, cutscene: None, stage: None, sheet: None, every: 0.25, cut_at: None }
    }
}

/// Reads this family's flag at `a[*i]`, if it is one: the value's words
/// taken too. Says so (false: not ours).
pub fn parse(o: &mut super::Options, a: &[String], i: &mut usize) -> bool {
    let next = |i: &mut usize| {
        *i += 1;
        a.get(*i).cloned().unwrap_or_default()
    };
    match a[*i].as_str() {
        "--cutscene-check" => o.cutscene.cutscene_check = Some(next(i)),
        // (a cutscene's frames are the same every time: as --fresh)
        "--cutscene" => {
            o.cutscene.cutscene = Some(next(i));
            o.shot.fresh = true;
        }
        "--stage" => o.cutscene.stage = Some(next(i)),
        // (a tour's renders are the same every time: as --fresh)
        "--sheet" => o.cutscene.sheet = Some(next(i)),
        "--every" => o.cutscene.every = next(i).parse().unwrap_or(0.25),
        "--cut-at" => o.cutscene.cut_at = next(i).parse().ok(),
        _ => return false,
    }
    true
}
