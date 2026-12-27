//! The options of the benches (`--bench`, `--bench-creatures`, `--bench-tunnel`, `--bench-replay`, `--metrics`): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Bench {
    /// `--metrics FILE`: with `--seed` and `--levels`, build the levels as a
    /// run would and write their expressive-range measures (no rendering)
    pub metrics: Option<String>,
    /// `--bench FILE`: with `--seed` and `--levels`, time each level's build,
    /// its first frame and `bench_frames` frames along a fixed camera path
    pub bench: Option<String>,
    /// `--bench-creatures FILE`: with `--seed`, time the creature pack (every
    /// kind that roams the rooms, two of each, all hunting you) on level 4
    pub bench_creatures: Option<String>,
    /// `--bench-tunnel FILE`: with `--seed`, time the way in (the Jahamun
    /// Tunnel, `game::modes::tunnel`): entering it, its first frame, and
    /// `bench_frames` frames over its views, outside and in
    pub bench_tunnel: Option<String>,
    /// `--bench-replay FILE`: with `--seed` and `--bench-frames`, what
    /// recording and replaying a session cost (`cargo xtask bench`)
    pub bench_replay: Option<String>,
    pub bench_frames: usize,
}

impl Default for Bench {
    fn default() -> Self {
        Bench { metrics: None, bench: None, bench_creatures: None, bench_tunnel: None, bench_replay: None, bench_frames: 240 }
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
        "--metrics" => o.bench.metrics = Some(next(i)),
        "--bench" => o.bench.bench = Some(next(i)),
        "--bench-creatures" => o.bench.bench_creatures = Some(next(i)),
        "--bench-tunnel" => o.bench.bench_tunnel = Some(next(i)),
        "--bench-replay" => o.bench.bench_replay = Some(next(i)),
        "--bench-frames" => o.bench.bench_frames = next(i).parse().unwrap_or(240),
        _ => return false,
    }
    true
}
