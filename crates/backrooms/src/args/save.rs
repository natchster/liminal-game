//! The options of saves (`--save`, `--from-save`, `--save-from-replay`, `--at`, `--save-to`): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Save {
    /// `--save NAME`: the save play reads and writes, `saves/NAME.ocsave`
    /// (`default`; `docs/engineering/SAVES.md`)
    pub save: Option<String>,
    /// `--from-save FILE`: play on from a save (a recording too: from its
    /// in-point), in the window or in a headless mode
    pub from_save: Option<String>,
    /// `--save-from-replay FILE --at S --save-to OUT`: a recording as a save
    /// that resumes S seconds after its in-point
    pub save_from_replay: Option<String>,
    pub at: f64,
    pub save_to: Option<String>,
}

impl Default for Save {
    fn default() -> Self {
        Save { save: None, from_save: None, save_from_replay: None, at: 0.0, save_to: None }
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
        "--save" => o.save.save = Some(next(i)),
        "--from-save" => o.save.from_save = Some(next(i)),
        "--save-from-replay" => o.save.save_from_replay = Some(next(i)),
        "--at" => o.save.at = next(i).parse().unwrap_or(0.0),
        "--save-to" => o.save.save_to = Some(next(i)),
        _ => return false,
    }
    true
}
