//! Shared by the newer backrooms tests: the placer registry (as `main.rs`
//! registers it) and a game booted to its title.
#![allow(dead_code, reason = "helpers shared by several test binaries; each uses a part")]
use game::Game;

/// Every prop placer (`placers::register_all`).
pub fn register_placers(r: &mut Vec<(&'static str, game::base::state::PlacerFn)>) {
    placers::register_all(r);
}

/// A game as the app makes it, booted to the title (no sound, no save)
pub fn new_game() -> Game {
    new_game_with("nosound")
}

/// A game booted to its title with these launch flags.
pub fn new_game_with(flags: &str) -> Game {
    let mut g = Game::new_bare();
    register_placers(&mut g.placers);
    g.launch_flags = flags.into();
    g.boot();
    g
}

/// A restless player (`game::debug::bot::restless`).
pub fn bot_inputs(frames: usize, seed: u32) -> Vec<game::replay::FrameInput> {
    game::debug::bot::restless(frames, seed)
}

/// `f` on every `(seed, level)` job, the jobs run on a few threads, a chunk
/// of them each: four games held at once, not one a thread (the suite's
/// pool is as wide as the machine already; more than four games squeezes
/// the single-threaded tests beside us). A floor seeds its own per-frame
/// stream, so it plays the same on any thread; what each gave comes back
/// in the jobs' order. A failure in one is raised here, as the test's.
pub fn chunks<T: Send>(jobs: &[(u32, i32)], each: impl Fn(u32, i32) -> T + Sync) -> Vec<T> {
    let n = jobs.len();
    let workers = std::thread::available_parallelism().map_or(4, |c| c.get()).clamp(1, 4);
    let per = n.div_ceil(workers);
    std::thread::scope(|sc| {
        let mut hs = vec![];
        for w in 0..workers {
            let (jobs, each) = (&jobs, &each);
            let (lo, hi) = ((w * per).min(n), ((w + 1) * per).min(n));
            if lo == hi {
                continue;
            }
            hs.push(
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(sc, move || jobs[lo..hi].iter().map(|&(s, l)| each(s, l)).collect::<Vec<_>>())
                    .unwrap(),
            );
        }
        hs.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// `f` on every `(seed, level)` job, each on a thread of its own (a floor
/// does not depend on another, and each seeds its own per-frame stream, so
/// it plays the same on any thread); what each gave, in the jobs' order. A
/// failure in one is raised here, as the test's.
pub fn each_floor<T: Send>(jobs: &[(u32, i32)], f: impl Fn(u32, i32) -> T + Sync) -> Vec<T> {
    let f = &f;
    std::thread::scope(|sc| {
        let handles: Vec<_> = jobs
            .iter()
            .map(|&(seed, level)| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, move || f(seed, level)).unwrap())
            .collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}
