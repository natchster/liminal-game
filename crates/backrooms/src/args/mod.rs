//! The command line, a tool family a module (`args/<family>.rs`): each holds
//! the fields its flags set and their parsing; `Options` is their sum, and
//! `parse_args` walks the arguments, each family's `parse` taking its own
//! (`docs/engineering/BUILD.md` holds the list of every option;
//! `tests/structure.rs` keeps the two in step). A tool's new flag is a line
//! in its own module, never in `main.rs` (`docs/plan/CONCURRENCY.md`, C6).
mod bench;
mod core;
mod cutscene;
mod replay;
mod save;
mod shot;
mod tour;

use bench::Bench;
use core::Core;
use cutscene::Cutscene;
use replay::Replay;
use save::Save;
use shot::Shot;
use tour::Tour;

#[derive(Default)]
pub struct Options {
    pub core: Core,
    pub shot: Shot,
    pub tour: Tour,
    pub cutscene: Cutscene,
    pub bench: Bench,
    pub replay: Replay,
    pub save: Save,
}

impl Options {
    /// The arguments the executable was given, each family reading its own
    pub fn parse_args() -> Options {
        let mut o = Options::default();
        let a: Vec<String> = std::env::args().collect();
        let mut i = 1;
        while i < a.len() {
            if !(core::parse(&mut o, &a, &mut i)
                || shot::parse(&mut o, &a, &mut i)
                || tour::parse(&mut o, &a, &mut i)
                || cutscene::parse(&mut o, &a, &mut i)
                || bench::parse(&mut o, &a, &mut i)
                || replay::parse(&mut o, &a, &mut i)
                || save::parse(&mut o, &a, &mut i))
            {
                bad::<()>(&a[i]);
            }
            i += 1;
        }
        // the census and its cameras are evidence for a blind review: a shot
        // taken twice must be the same shot (the per-frame randomness drives a
        // floor's tint, its flicker and its dust; the save fits her notes)
        if o.shot.prop_census.is_some() || !o.shot.shots_at.is_empty() || o.shot.far_figure || o.shot.knock_demo {
            o.shot.fresh = true;
        }
        o
    }
}

/// An option the game cannot read: say what it wants, and stop
pub(crate) fn bad<T>(wants: &str) -> T {
    eprintln!("backrooms: {wants}");
    std::process::exit(2)
}
