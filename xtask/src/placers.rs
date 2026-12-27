//! `cargo xtask placers write | check`: the game's two placer tables
//! (`crates/game/src/world/placer_tables.rs`) from the theme crates' `RUN`
//! (`placers::run_tables`): `THEMED_ORDER`, the `themed` passes by their keys,
//! and `PLACER_THEME`, every placer by name with its theme. The file is
//! generated: a session adds its placer to its theme crate's `RUN` and runs
//! `placers write`; `tests/structure.rs` holds the copy to the crates, so a stale one
//! fails the fast check (`docs/plan/CONCURRENCY.md`, C6).
use crate::root;
use std::path::PathBuf;

fn path() -> PathBuf {
    root().join("crates/game/src/world/placer_tables.rs")
}

fn render(order: &[&str], themes: &[(&str, &str)]) -> String {
    let mut s = String::new();
    s.push_str(
        "//! The game's two placer tables, written by `cargo xtask placers write`\n\
         //! from the theme crates' `RUN` (`crates/placers/placers_<theme>/src/lib.rs`):\n\
         //! never edited by hand. A placer is added to its theme's `RUN` (the key is\n\
         //! its place among the passes, every key spaced by ten), and this file is\n\
         //! written again; `tests/structure.rs` holds it to the crates.\n\n",
    );
    s.push_str(&format!(
        "/// The `themed(name, dist)` passes of `build_world`, in order ({} with repeats: a placer may run in more than one pass)\n",
        order.len()
    ));
    s.push_str(&format!("pub const THEMED_ORDER: [&str; {}] = [\n", order.len()));
    for n in order {
        s.push_str(&format!("    \"{n}\",\n"));
    }
    s.push_str("];\n\n");
    s.push_str("/// Each themed placer's theme, sorted by name (a placer not listed is \"domestic\").\n");
    s.push_str(&format!("pub static PLACER_THEME: [(&str, &str); {}] = [\n", themes.len()));
    for (n, t) in themes {
        s.push_str(&format!("    (\"{n}\", \"{t}\"),\n"));
    }
    s.push_str("];\n");
    s
}

pub fn placers(args: &[String]) -> Result<(), String> {
    let (order, themes) = placers::run_tables();
    let text = render(&order, &themes);
    let p = path();
    if args.first().map(String::as_str) == Some("write") {
        std::fs::write(&p, &text).map_err(|e| format!("{}: {e}", p.display()))?;
        println!("wrote {} ({} passes, {} placers)", p.display(), order.len(), themes.len());
        return Ok(());
    }
    match std::fs::read_to_string(&p) {
        Ok(have) if have == text => {
            println!("{} is what the theme crates say ({} passes, {} placers)", p.display(), order.len(), themes.len());
            Ok(())
        }
        Ok(_) => Err(format!("{} is not what the theme crates' RUN say: run `cargo xtask placers write` and commit it", p.display())),
        Err(e) => Err(format!("{}: {e}: run `cargo xtask placers write`", p.display())),
    }
}
