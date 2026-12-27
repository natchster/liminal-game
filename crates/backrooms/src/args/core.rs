//! The options of the window and the launch (`--fullscreen`, `--width`, `--height`, `--flags`, `--scale`, `--bundle`): a tool family's flags and their parsing live
//! with the fields they set (`args/mod.rs` walks every family's `parse`), so
//! a tool's new flag is a line in its own module, never in `main.rs`
//! (`docs/plan/CONCURRENCY.md`, C6).

pub struct Core {
    pub scale: f64,
    pub fullscreen: bool,
    pub width: f64,
    pub height: f64,
    pub flags: String,
    pub bundle: Option<String>,
}

impl Default for Core {
    fn default() -> Self {
        Core { scale: 1.0, fullscreen: false, width: 1280.0, height: 800.0, flags: String::new(), bundle: None }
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
        "--fullscreen" | "-f" => o.core.fullscreen = true,
        "--windowed" => o.core.fullscreen = false,
        "--width" => o.core.width = next(i).parse().unwrap_or(1280.0),
        "--height" => o.core.height = next(i).parse().unwrap_or(800.0),
        "--flags" => o.core.flags = next(i),
        "--scale" => o.core.scale = next(i).parse().unwrap_or(1.0),
        "--bundle" => o.core.bundle = Some(next(i)),
        "--help" | "-h" => {
            println!(
                "backrooms [--fullscreen] [--width W --height H] [--flags 'seed=4242&nosound&scp=loop@2'] [--screenshot out.png [--frames N] [--level L] [--seed S] [--play] [--showcase smiler[:dist[:walk]] [--death]]]"
            );
            println!(
                "          [--dump-level DIR --seed S --levels 1,2,3 [--screenshot x [--views]]]   writes a JSON description of each level (and a PNG with --screenshot, one per zone with --views)"
            );
            println!("          [--scale 2]   headless modes: render at this backing scale (2 = Retina)");
            println!(
                "          [--record FILE]   play and record the whole session (inputs, telemetry, events) to FILE, on this machine only (F9 records any stretch into the replays folder)"
            );
            println!(
                "          [--replay FILE]   play a recorded session back; Up / Down arrows mark tension rising / falling (FILE.trace.json)"
            );
            println!(
                "          [--replay-verify FILE]   play a recording headless from its start and each floor's anchor, every kept state compared"
            );
            println!("          [--dump-replay FILE]   a recording as JSON on stdout");
            println!("          [--bench-replay FILE --seed S --bench-frames N]   what recording and replaying a bot's session cost");
            println!(
                "          [--record-bot DIR --seed S --levels 1,2 [--bot-seconds 60]]   a recording a floor, each a session the wanderer plays"
            );
            println!(
                "          [--replay-frames FILE --sheet DIR [--every 5]]   a recording's frames rendered headless every S seconds, and their sheet"
            );
            println!("          [--save NAME]   play reads and writes saves/NAME.ocsave (default: default)");
            println!("          [--from-save FILE]   play on from a save (or a recording, from its in-point)");
            println!("          [--save-from-replay FILE --at S --save-to OUT]   a recording as a save that resumes S seconds in");
            println!(
                "          [--bench FILE --seed S --levels 1,2,3 [--bench-frames N]]   times build, first frame, CPU update and GPU per frame along a fixed path (JSON)"
            );
            println!(
                "          [--metrics FILE --seed S --levels 1,2,3]   writes each level's expressive-range measures as JSON (no rendering)"
            );
            println!(
                "          [--fresh]     headless modes: ignore the saved settings and progress, fixed per-frame randomness (reproducible shots)"
            );
            println!(
                "          [--lamp]      headless modes: the flashlight on at full beam (the whole --screenshot run; every camera of --shots-at, --prop-census, --far-figure, --tour)"
            );
            println!(
                "          [--tour DIR --seed S --levels 1,2 [--tour-budget N] [--tour-area x0,z0,x1,z1] [--tour-all] [--tour-plant hole|fight|darkfight|inside|flat|nearface|ring] [--tour-at \"NAME:x,y,z,yaw,pitch;…\"]]   the visual playtest's renders and detectors (DIR/L<n>/views.tsv, findings.tsv, sheets)"
            );
            println!(
                "          [--void-mask]   with --shots-at: beside each shot, the same camera with the clear colour magenta (NAME.mask.png): what is left magenta lies past the far plane"
            );
            std::process::exit(0);
        }
        _ => return false,
    }
    true
}
