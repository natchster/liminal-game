//! The Backrooms — native macOS build.
//!
//! Usage: `backrooms [--fullscreen] [--width W --height H] [--flags 'nosound&scp=loop@2']
//!                   [--screenshot out.png [--frames N] [--level L] [--seed S] [--play]]`
use engine::app::{AppConfig, AppCtx, AppHandler, Input, run};
use engine::dmath::DMath;
use engine::render::{FrameDone, LocalLight, OBlend, OverlayImage, OverlayOp, RenderGlobals, Renderer};
use game::Game;
use game::replay::disk::{self, Disk};
use game::ui::model::{HudLayer, LayerBlend};
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCreateSystemDefaultDevice, MTLTexture};
use std::time::Instant;

mod replays;
mod sheet;
mod tour;

struct Options {
    scale: f64,
    fullscreen: bool,
    width: f64,
    height: f64,
    flags: String,
    screenshot: Option<String>,
    frames: u32,
    level: Option<i32>,
    seed: Option<u32>,
    play: bool,
    dump_level: Option<String>,
    levels: Vec<i32>,
    /// `--showcase smiler[:dist]`: pin a creature in front of the camera
    showcase: Option<(String, f64)>,
    /// `--showcase kind:dist:walk`: placed there once, then it goes about
    showcase_walk: bool,
    /// `--death`: with `--showcase`, it kills you 15 frames before the shot
    death: bool,
    /// `--lamp`: the flashlight is on at full beam: for the whole
    /// `--screenshot` run, and at every camera of the tools (`--shots-at`,
    /// `--prop-census`, `--far-figure`, `--tour`)
    lamp: bool,
    /// `--screen pause|leave|settings|brightness|controls|replay-settings|recording|recording-refused|recording-stopped|recording-paused|replays|replay|replay-bar|title|dead|ending|notebook|notebook-typed`:
    /// with `--play`, that list or card goes up 45 frames before the shot (`Game::debug_screen`)
    screen: Option<String>,
    /// `--views`: with `--dump-level --screenshot`, one more PNG from inside each zone
    views: bool,
    /// `--views-at "x,z,yaw;…"`: with `--dump-level --screenshot`, a PNG from
    /// each of these poses (world metres, radians), `_v00` on: the same poses
    /// in two builds (`--views` prints the poses along the walls that lean)
    views_at: Vec<(f64, f64, f64)>,
    /// `--prop-census N`: with `--dump-level --screenshot`, a PNG of up to N
    /// of each kind of placed prop, framed (`Game::census_shots`), and an
    /// index of them (`census.tsv`)
    prop_census: Option<usize>,
    /// `--census-only a,b`: the census of these kinds only
    census_only: Vec<String>,
    /// `--census-use`: use every prop's verb (`core_props::usable`) first,
    /// and let them settle, to shoot them used
    census_use: bool,
    /// `--shots-at "name:x,y,z,yaw,pitch;…"`: with `--dump-level
    /// --screenshot`, a PNG from each camera exactly (`census.tsv` records
    /// each census shot's camera: the same shot of a changed prop)
    shots_at: Vec<(String, [f64; 5])>,
    /// `--void-mask`: with `--shots-at`, beside each shot a `<name>.mask.png`
    /// from the same camera with the clear colour magenta: what is left
    /// magenta is what lies past the far plane (the void's mask; I8,
    /// `tests/void.rs`)
    void_mask: bool,
    /// `--far-figure`: with `--dump-level --screenshot` on the Building's
    /// floors, the figure across the void stood where `--screen figure`
    /// shows it and shot from 12 and 25 m along that line (turned toward
    /// the camera, and at 25 m its back turned too) and from that view's
    /// own place, each frame also without it (`_none`: what it stands out
    /// against), each camera printed for `--shots-at`; with `--shots-at`,
    /// held toward each camera (its back turned for a name ending `_back`)
    far_figure: bool,
    /// `--knock-demo`: with `--dump-level --screenshot` on the Well (level
    /// 1), the first door that answers with a bottle, with a battery and with
    /// a note (`world::knock`), each shot from a camera stood back from it
    /// looking down at its foot: first without the thing (`_none`), then
    /// coming out (`_out`), then lying there; each camera printed
    knock_demo: bool,
    /// `--vending-demo hang|bin`: with `--views-at`, every lit vending
    /// machine is first played to that state (`Game::vending_demo`)
    vending_demo: Option<String>,
    /// `--record FILE`: play normally and record the whole session
    /// (`OCREPLAY`: its frames, kept states, telemetry, the director's
    /// events) to FILE, as if F9 were pressed at once; local only
    record: Option<String>,
    /// `--replay FILE`: play a recording back; ArrowUp / ArrowDown mark
    /// tension rising / falling (saved to FILE.trace.json), Escape stops
    replay: Option<String>,
    /// `--replay-verify FILE`: a recording played headless from its start and
    /// from each floor's anchor in it, every kept state compared
    replay_verify: Option<String>,
    /// `--dump-replay FILE`: a recording as JSON, on stdout
    dump_replay: Option<String>,
    /// `--bench-replay FILE`: with `--seed` and `--bench-frames`, what
    /// recording and replaying a session cost (`cargo xtask bench`)
    bench_replay: Option<String>,
    /// `--record-bot DIR`: with `--seed`, `--levels` and `--bot-seconds`, a
    /// floor a file, each a session the wanderer played
    record_bot: Option<String>,
    bot_seconds: f64,
    /// `--replay-frames FILE`: with `--sheet DIR` and `--every S`, a
    /// recording's frames rendered headless, and their contact sheet
    replay_frames: Option<String>,
    /// `--save NAME`: the save play reads and writes, `saves/NAME.ocsave`
    /// (`default`; `docs/engineering/SAVES.md`)
    save: Option<String>,
    /// `--from-save FILE`: play on from a save (a recording too: from its
    /// in-point), in the window or in a headless mode
    from_save: Option<String>,
    /// `--save-from-replay FILE --at S --save-to OUT`: a recording as a save
    /// that resumes S seconds after its in-point
    save_from_replay: Option<String>,
    at: f64,
    save_to: Option<String>,
    /// `--bench FILE`: with `--seed` and `--levels`, time each level's build,
    /// its first frame and `bench_frames` frames along a fixed camera path
    bench: Option<String>,
    bench_frames: usize,
    /// `--bench-creatures FILE`: with `--seed`, time the creature pack (every
    /// kind that roams the rooms, two of each, all hunting you) on level 4
    bench_creatures: Option<String>,
    /// `--bench-tunnel FILE`: with `--seed`, time the way in (the Jahamun
    /// Tunnel, `game::modes::tunnel`): entering it, its first frame, and
    /// `bench_frames` frames over its views, outside and in
    bench_tunnel: Option<String>,
    /// `--metrics FILE`: with `--seed` and `--levels`, build the levels as a
    /// run would and write their expressive-range measures (no rendering)
    metrics: Option<String>,
    /// `--fresh`: ignore the saved settings and progress, and seed the
    /// per-frame randomness: the same shot every time
    fresh: bool,
    /// `--cutscene-check FILE`: a compiled cutscene bundle against the game's rules
    cutscene_check: Option<String>,
    /// `--cutscene ID`: play a cutscene on its stage (`--stage S`, else its
    /// first) from the library or `--bundle FILE`; with `--sheet DIR` its
    /// frames every `--every` seconds, a contact sheet, its timeline and its
    /// contract; with `--screenshot` and `--cut-at T` the frame at T
    cutscene: Option<String>,
    stage: Option<String>,
    /// `--tour DIR`: the visual playtest's renders (`tour.rs`,
    /// `docs/engineering/VISUAL_PLAYTEST.md`) of `--levels`, `--tour-budget N` views a
    /// level (180), inside `--tour-area x0,z0,x1,z1` (world metres) if given,
    /// with `--tour-plant hole|fight` a known fault at its first stand
    tour: Option<String>,
    tour_budget: usize,
    /// `--tour-all`: every stand's views rendered for the detectors (the
    /// eyes still get the budget's sample: the looks and the sheets)
    tour_all: bool,
    tour_area: Option<[f64; 4]>,
    tour_plant: Option<String>,
    /// `--tour-at "NAME:x,y,z,yaw,pitch;…"`: with `--tour`, these cameras
    /// instead of the tour's (a finding seen again exactly, every mask and
    /// the bare and turned renders written)
    tour_at: Vec<(String, [f64; 5])>,
    sheet: Option<String>,
    bundle: Option<String>,
    every: f64,
    cut_at: Option<f64>,
}
fn parse_args() -> Options {
    let mut o = Options {
        scale: 1.0,
        fullscreen: false,
        width: 1280.0,
        height: 800.0,
        flags: String::new(),
        screenshot: None,
        frames: 90,
        level: None,
        seed: None,
        play: false,
        dump_level: None,
        levels: vec![],
        showcase: None,
        showcase_walk: false,
        screen: None,
        death: false,
        lamp: false,
        views: false,
        views_at: vec![],
        prop_census: None,
        census_only: vec![],
        census_use: false,
        shots_at: vec![],
        void_mask: false,
        far_figure: false,
        knock_demo: false,
        vending_demo: None,
        fresh: false,
        cutscene_check: None,
        cutscene: None,
        tour: None,
        tour_budget: 180,
        tour_all: false,
        tour_area: None,
        tour_plant: None,
        tour_at: vec![],
        stage: None,
        sheet: None,
        bundle: None,
        every: 0.25,
        cut_at: None,
        metrics: None,
        bench: None,
        bench_creatures: None,
        bench_tunnel: None,
        bench_frames: 240,
        record: None,
        replay: None,
        replay_verify: None,
        dump_replay: None,
        bench_replay: None,
        record_bot: None,
        bot_seconds: 60.0,
        replay_frames: None,
        save: None,
        from_save: None,
        save_from_replay: None,
        at: 0.0,
        save_to: None,
    };
    let a: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < a.len() {
        let next = |i: &mut usize| {
            *i += 1;
            a.get(*i).cloned().unwrap_or_default()
        };
        match a[i].as_str() {
            "--fullscreen" | "-f" => o.fullscreen = true,
            "--windowed" => o.fullscreen = false,
            "--width" => o.width = next(&mut i).parse().unwrap_or(1280.0),
            "--height" => o.height = next(&mut i).parse().unwrap_or(800.0),
            "--flags" => o.flags = next(&mut i),
            "--views-at" => {
                o.views_at = next(&mut i)
                    .split(';')
                    .filter_map(|p| match p.split(',').map(|v| v.trim().parse::<f64>()).collect::<Result<Vec<_>, _>>() {
                        Ok(v) if v.len() == 3 => Some((v[0], v[1], v[2])),
                        _ => None,
                    })
                    .collect()
            }
            "--vending-demo" => o.vending_demo = Some(next(&mut i)),
            "--screenshot" => o.screenshot = Some(next(&mut i)),
            "--frames" => o.frames = next(&mut i).parse().unwrap_or(90),
            "--level" => o.level = next(&mut i).parse().ok(),
            "--seed" => o.seed = next(&mut i).parse().ok(),
            "--play" => o.play = true,
            "--death" => o.death = true,
            "--lamp" => o.lamp = true,
            "--screen" => o.screen = Some(next(&mut i)),
            "--showcase" => {
                let v = next(&mut i);
                let mut it = v.splitn(3, ':');
                let kind = it.next().unwrap_or("smiler").to_string();
                o.showcase = Some((kind, it.next().and_then(|d| d.parse().ok()).unwrap_or(3.5)));
                // `kind:dist:walk`: placed once, then left to go about (its walk)
                o.showcase_walk = it.next() == Some("walk");
            }
            "--scale" => o.scale = next(&mut i).parse().unwrap_or(1.0),
            "--dump-level" => o.dump_level = Some(next(&mut i)),
            "--prop-census" => o.prop_census = next(&mut i).parse().ok(),
            "--census-only" => o.census_only = next(&mut i).split(',').map(|s| s.to_string()).collect(),
            "--census-use" => o.census_use = true,
            "--shots-at" => {
                o.shots_at = next(&mut i)
                    .split(';')
                    .filter_map(|v| {
                        let (name, rest) = v.split_once(':')?;
                        let n: Vec<f64> = rest.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (n.len() == 5).then(|| (name.to_string(), [n[0], n[1], n[2], n[3], n[4]]))
                    })
                    .collect()
            }
            "--far-figure" => o.far_figure = true,
            "--void-mask" => o.void_mask = true,
            "--knock-demo" => o.knock_demo = true,
            "--levels" => o.levels = next(&mut i).split(',').filter_map(|x| x.parse().ok()).collect(),
            "--views" => o.views = true,
            "--fresh" => o.fresh = true,
            "--cutscene-check" => o.cutscene_check = Some(next(&mut i)),
            // (a cutscene's frames are the same every time: as --fresh)
            "--cutscene" => {
                o.cutscene = Some(next(&mut i));
                o.fresh = true;
            }
            "--stage" => o.stage = Some(next(&mut i)),
            // (a tour's renders are the same every time: as --fresh)
            "--tour" => {
                o.tour = Some(next(&mut i));
                o.fresh = true;
            }
            // (a value the tour cannot read stops it: a typo must not tour a whole level instead)
            "--tour-budget" => o.tour_budget = next(&mut i).parse().unwrap_or_else(|_| bad("--tour-budget N")),
            "--tour-area" => {
                let n: Vec<f64> =
                    next(&mut i).split(',').map(|x| x.trim().parse().unwrap_or_else(|_| bad("--tour-area x0,z0,x1,z1"))).collect();
                o.tour_area = Some(if n.len() == 4 { [n[0], n[1], n[2], n[3]] } else { bad("--tour-area x0,z0,x1,z1") });
            }
            "--tour-plant" => o.tour_plant = Some(next(&mut i)),
            "--tour-all" => o.tour_all = true,
            "--tour-at" => {
                const WANTS: &str = "--tour-at \"NAME:x,y,z,yaw,pitch;…\"";
                o.tour_at = next(&mut i)
                    .split(';')
                    .filter(|v| !v.trim().is_empty())
                    .map(|v| {
                        let (name, rest) = v.split_once(':').unwrap_or_else(|| bad(WANTS));
                        let n: Vec<f64> = rest.split(',').map(|x| x.trim().parse().unwrap_or_else(|_| bad(WANTS))).collect();
                        if n.len() != 5 {
                            bad::<()>(WANTS);
                        }
                        (name.trim().to_string(), [n[0], n[1], n[2], n[3], n[4]])
                    })
                    .collect()
            }
            "--sheet" => o.sheet = Some(next(&mut i)),
            "--bundle" => o.bundle = Some(next(&mut i)),
            "--every" => o.every = next(&mut i).parse().unwrap_or(0.25),
            "--cut-at" => o.cut_at = next(&mut i).parse().ok(),
            "--metrics" => o.metrics = Some(next(&mut i)),
            "--bench" => o.bench = Some(next(&mut i)),
            "--bench-creatures" => o.bench_creatures = Some(next(&mut i)),
            "--bench-tunnel" => o.bench_tunnel = Some(next(&mut i)),
            "--record" => o.record = Some(next(&mut i)),
            "--replay" => o.replay = Some(next(&mut i)),
            "--replay-verify" => o.replay_verify = Some(next(&mut i)),
            "--dump-replay" => o.dump_replay = Some(next(&mut i)),
            "--bench-replay" => o.bench_replay = Some(next(&mut i)),
            "--record-bot" => o.record_bot = Some(next(&mut i)),
            "--bot-seconds" => o.bot_seconds = next(&mut i).parse().unwrap_or(60.0),
            "--replay-frames" => o.replay_frames = Some(next(&mut i)),
            "--save" => o.save = Some(next(&mut i)),
            "--from-save" => o.from_save = Some(next(&mut i)),
            "--save-from-replay" => o.save_from_replay = Some(next(&mut i)),
            "--at" => o.at = next(&mut i).parse().unwrap_or(0.0),
            "--save-to" => o.save_to = Some(next(&mut i)),
            "--bench-frames" => o.bench_frames = next(&mut i).parse().unwrap_or(240),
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
            _ => {}
        }
        i += 1;
    }
    // the census and its cameras are evidence for a blind review: a shot
    // taken twice must be the same shot (the per-frame randomness drives a
    // floor's tint, its flicker and its dust; the save fits her notes)
    if o.prop_census.is_some() || !o.shots_at.is_empty() || o.far_figure || o.knock_demo {
        o.fresh = true;
    }
    o
}

/// An option the game cannot read: say what it wants, and stop
fn bad<T>(wants: &str) -> T {
    eprintln!("backrooms: {wants}");
    std::process::exit(2)
}

fn save_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    std::path::Path::new(&home).join("Library/Application Support/Backrooms/storage.txt")
}

fn make_game(o: &Options) -> Game {
    let mut g = Game::new_bare();
    g.launch_flags = o.flags.clone();
    let headless = o.screenshot.is_some()
        || o.dump_level.is_some()
        || o.metrics.is_some()
        || o.bench.is_some()
        || o.bench_creatures.is_some()
        || o.bench_tunnel.is_some()
        || o.cutscene.is_some()
        || o.tour.is_some();
    // a `--record` session starts like a fresh install (a playtest's: no
    // save read or written, nobody's settings); its per-frame seed is set in
    // `main` (a replay makes its game from the recording)
    let session = o.record.is_some();
    if headless && o.fresh {
        // per-frame randomness from a fixed seed: the same shot every time
        game::base::rng::seed_native(0x5EED_5EED);
    }
    if !(session || (headless && o.fresh)) {
        g.storage_load(save_path());
    }
    if headless || session {
        // a headless run reads the save at most; a death in a showcase must
        // not end up in the player's progress
        g.storage_path = None;
    }
    if headless {
        // ... and never the player's settings: its frames must not depend on
        // how someone set the field of view or the brightness
        g.storage.remove(game::session::settings::SETTINGS_KEY);
    }
    placers::register_all(&mut g.placers);
    g
}

/// `--from-save FILE` in a headless mode (`docs/engineering/SAVES.md`): the
/// save (or a recording) opened and simulated to its place, unseen, in the
/// mode's view; None without one. `--screenshot` renders that place; the
/// tour and the dumps build its floor again from it, as Continue builds it
/// (her progress read: the notes she has, the page taken, what she took).
fn game_from_save(o: &Options) -> Option<Game> {
    let p = o.from_save.as_ref()?;
    let f = replays::read(p).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    let (mut g, mut v) = game::replay::viewer::Viewer::open(f, replay_game).unwrap_or_else(|e| {
        eprintln!("{p}: {e}");
        std::process::exit(1);
    });
    v.settle(&mut g);
    if let Some(d) = &v.player.diverged {
        eprintln!("{p}: the replay left its recording at frame {} in {:?}: this is not the save's place", d.frame, d.parts);
    }
    g.set_view(o.width, o.height, o.scale);
    g.quality.pr = g.quality.max_pr;
    println!("from {p}: run {}, floor {}", g.run_seed, g.level_num);
    Some(g)
}

/// The game a headless floor tool works on (the dumps, the tour), its run's
/// seed and its floors: a new run as New Game makes one (`--seed`,
/// `--levels`), or a save's floor of its run (`--from-save`).
fn tool_game(o: &Options) -> (Game, u32, Vec<i32>) {
    if let Some(g) = game_from_save(o) {
        let (seed, floor) = (g.run_seed, g.level_num);
        return (g, seed, vec![floor]);
    }
    let seed = o.seed.unwrap_or(4242);
    let mut g = make_game(o);
    g.launch_flags = if o.flags.is_empty() { format!("seed={seed}") } else { format!("seed={seed}&{}", o.flags) };
    g.view_width = o.width;
    g.view_height = o.height;
    g.scale_factor = o.scale;
    g.quality.max_pr = o.scale.min(2.0);
    g.quality.pr = g.quality.max_pr;
    g.boot();
    g.start_new_game(); // as New Game from the menu
    let levels = if o.levels.is_empty() { vec![o.level.unwrap_or(1)] } else { o.levels.clone() };
    (g, seed, levels)
}

/// The game a replay plays in (`game::replay::Player`, which boots it): a
/// fresh process's, with nothing read and nothing written.
fn replay_game(flags: &str) -> Game {
    let mut g = Game::new_bare();
    g.launch_flags = flags.to_string();
    g.storage_path = None;
    placers::register_all(&mut g.placers);
    g
}

fn globals(g: &mut Game) -> RenderGlobals {
    let mut scene_filter = g.scene_filter_matrices();
    // (the way in's own grade, W8: the set's binary's - a little more
    // contrast, the whites cool, the video's phone under the tunnel's LEDs.
    // The one place the game claims to be a photograph of a real place)
    if g.in_tunnel && g.state == "playing" {
        let cool: [f32; 12] = [0.965, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.035, 0.0];
        scene_filter.push(engine::render::css_filter::contrast(1.06));
        scene_filter.push(cool);
    }
    RenderGlobals {
        scene_filter,
        background: g.background,
        fog: Some((g.fog_color, g.fog_density)),
        ll: LocalLight {
            on: g.ll_on > 0.5,
            map: g.ll_map.clone(),
            grid: g.ll_grid,
            scale: g.ll_scale,
            amb_d: g.ll_amb_d,
            sky_d: g.ll_sky_d,
            gnd_d: g.ll_gnd_d,
            fog_lit: g.ll_fog_lit,
            fog_ratio: g.ll_fog_ratio,
        },
        pixel_ratio: g.quality.pr / g.scale_factor.max(1.0),
        floor_occlusion: g.floor_occlusion(),
        floor_base: g.light_floor_base(),
        floor_step: game::visuals::occlusion::FLOOR_STEP,
        floor_gaps: g.light_floor_gaps(),
        corner_occlusion: g.corner_occlusion(),
    }
}

fn blend(b: LayerBlend) -> OBlend {
    match b {
        LayerBlend::Normal => OBlend::Normal,
        LayerBlend::Multiply => OBlend::Multiply,
        LayerBlend::Screen => OBlend::Screen,
        LayerBlend::Add => OBlend::Add,
        LayerBlend::Overlay => OBlend::Overlay,
        LayerBlend::SoftLight => OBlend::SoftLight,
        LayerBlend::ColorDodge => OBlend::ColorDodge,
        LayerBlend::Darken => OBlend::Darken,
        LayerBlend::Lighten => OBlend::Lighten,
    }
}

/// Render the game's scene and its HUD layers into `target`.
fn draw(g: &mut Game, r: &mut Renderer, target: &ProtocolObject<dyn objc2_metal::MTLTexture>, w_px: usize, h_px: usize) -> FrameDone {
    draw_with(g, r, target, w_px, h_px, true)
}

/// Render the game's scene into `target`, with its HUD layers or bare (no
/// vignette, no text: the visual playtest's renders)
fn draw_with(
    g: &mut Game,
    r: &mut Renderer,
    target: &ProtocolObject<dyn objc2_metal::MTLTexture>,
    w_px: usize,
    h_px: usize,
    hud: bool,
) -> FrameDone {
    if g.want_warm_up {
        g.want_warm_up = false;
        let gl = globals(g);
        r.warm_up(&g.scene, &gl);
    }
    let gl = globals(g);
    let layers = if hud { g.hud_layers(g.view_width, g.view_height, g.scale_factor) } else { vec![] };
    // borrow the canvases for the duration of the render
    let guards: Vec<Option<std::cell::Ref<'_, engine::canvas::Canvas>>> = layers
        .iter()
        .map(|l| match l {
            HudLayer::Canvas { canvas, .. } => Some(canvas.borrow()),
            _ => None,
        })
        .collect();
    let mut ops: Vec<OverlayOp> = vec![];
    for (l, gd) in layers.iter().zip(guards.iter()) {
        match l {
            HudLayer::Canvas { id, version, rect, opacity, blend: b, tile, offset, smooth, .. } => {
                let c = gd.as_ref().unwrap();
                ops.push(OverlayOp::Image {
                    image: OverlayImage {
                        id: *id,
                        version: *version,
                        width: c.width() as u32,
                        height: c.height() as u32,
                        premul_rgba: c.premultiplied(),
                    },
                    rect: *rect,
                    opacity: *opacity,
                    blend: blend(*b),
                    tile: *tile,
                    offset: *offset,
                    smooth: *smooth,
                });
            }
            HudLayer::Fill { color, blend: b } => ops.push(OverlayOp::Fill { color: *color, blend: blend(*b) }),
            HudLayer::Radial { center, radius, stops, blend: b, opacity } => {
                ops.push(OverlayOp::Radial { center: *center, radius: *radius, stops: stops.clone(), blend: blend(*b), opacity: *opacity })
            }
            HudLayer::Aberration { offset_px, opacity } => ops.push(OverlayOp::Aberration { offset_px: *offset_px, opacity: *opacity }),
        }
    }
    r.render(&g.scene, &g.camera, &gl, &ops, target, w_px, h_px)
}

struct App {
    g: Game,
    cursor: (f64, f64),
    last_hit: String,
    /// the log of play (`game::replay::Recorder`), kept while playing (not
    /// in a replay); recordings are made from it
    log: Option<game::replay::Recorder>,
    /// before the window: the per-frame seed the log starts from, and with
    /// `--record` the file the whole session goes to
    session: Option<(u64, Option<String>)>,
    /// the recording being made: its file and header
    recording: Option<(std::path::PathBuf, serde_json::Value)>,
    /// writes recordings off the frame
    writer: replays::Writer,
    /// when the recording being made was last copied to its file
    copied: std::time::Instant,
    /// when the disk is looked at while a recording runs (issue #9)
    disk: game::replay::disk::DiskGuard,
    /// a recording the disk ended: its file, and what the mark says of it
    /// (kept when the writer reports it saved)
    disk_stopped: Option<(std::path::PathBuf, String)>,
    /// a replay being watched (`--replay`, or from the Replays screen)
    replaying: Option<Replaying>,
    /// the look and the wheel rounded where they enter, with their carry
    quant: game::replay::Quantizer,
    frames: u64,
    /// Command is held (a replay's own keys are the recording's)
    meta: bool,
    /// where play's save is written (`saves/<name>.ocsave`), if play may
    /// write one (not a `--record` playtest, not from a save for a tool, not
    /// a run taken over from the Replays screen), and the player's own
    save_slot: Option<std::path::PathBuf>,
    home_slot: Option<std::path::PathBuf>,
    /// how the app was started: a session after a replay is made as it was
    opts: Options,
}

/// A replay being watched.
struct Replaying {
    viewer: game::replay::viewer::Viewer,
    /// `--replay`: where the tension marks go
    trace: String,
    marks: Vec<serde_json::Value>,
    /// a divergence has been said
    told: bool,
    /// what the viewer should know first (another build made it)
    note: String,
    /// opened from the Replays screen: leaving goes back to the title (a
    /// `--replay` quits)
    from_menu: bool,
    /// `--from-save`: control is taken as soon as the seek is done
    take: bool,
}

impl App {
    /// Before quitting: the save play made and the recording being made,
    /// written now (after any sent before them), and a replay's tension
    /// marks. A replay's game writes nothing of the player's.
    fn save(&mut self) {
        self.writer.finish();
        if self.replaying.is_none()
            && let (Some(f), Some(slot)) = (self.g.save_written.take(), &self.save_slot)
            && let Err(e) = replays::write(slot, &f)
        {
            eprintln!("save not written: {e}");
        }
        // (once: the recording is let go of when written)
        if let (Some(log), Some((path, header))) = (&self.log, self.recording.take())
            && let Err(e) = replays::write(&path, &log.snapshot(header))
        {
            eprintln!("recording not saved: {e}");
        }
        self.write_trace();
    }

    /// `--replay`'s tension marks, beside its file.
    fn write_trace(&self) {
        if let Some(rp) = self.replaying.as_ref().filter(|rp| !rp.from_menu) {
            let frames = rp.viewer.player.file.frame_count();
            let _ = std::fs::write(&rp.trace, serde_json::json!({ "recording_frames": frames, "marks": rp.marks }).to_string());
        }
    }

    /// The Replays screen's list, read from the folder (none for a
    /// `--record` playtest: a fresh install has none). It comes from outside
    /// the game, so it reaches play as an input, through the log: the
    /// title's rows in a replay are play's.
    fn list_replays(&mut self) {
        if self.replaying.is_some() || self.opts.record.is_some() {
            return;
        }
        let lines = replays::list(&replays::folder(&save_path()));
        if lines == self.g.replays {
            return;
        }
        let e = game::replay::InputEvent::Listed(lines);
        if let Some(r) = self.log.as_mut() {
            r.push(e.clone());
        }
        self.g.apply_event(&e);
    }

    /// A recording chosen on the Replays screen: the session's game makes
    /// way for the replay's (the recording being made, if one is, ends).
    /// One that cannot be opened leaves the session as it was.
    fn watch(&mut self, path: &std::path::Path, ctx: &mut AppCtx) {
        if self.recording.is_some() {
            self.toggle_recording();
        }
        // (opening seeds or sets the per-frame stream before it can fail)
        let (stream, draws) = game::base::rng::native_state();
        match open_replay(&path.to_string_lossy()) {
            Ok((g, viewer, note, _)) => {
                println!("watching {}", path.display());
                self.g = g;
                self.log = None;
                self.replaying = Some(Replaying::new(viewer, note, String::new(), true, false));
                ctx.set_pointer_lock(false);
            }
            Err(e) => {
                game::base::rng::set_native_state(stream, draws);
                eprintln!("{e}");
                self.g.rec_mark.saved = Some((self.g.now_ms, "That recording could not be opened".into()));
            }
        }
    }

    /// Enter in a replay (or `--from-save` once at its place): play goes on
    /// from here, the replay's game now the player's, its log what the
    /// recording held up to here (a save made here is the same file).
    fn take_control(&mut self, ctx: &mut AppCtx) {
        self.write_trace();
        let Some(rp) = self.replaying.take() else { return };
        let at = rp.viewer.player.frame;
        println!("playing on from frame {at}");
        // what the replay left that is the recording's, not play's: the
        // floor it last entered, its saves, what it asked of the save file
        self.g.entered = None;
        self.g.save_written = None;
        self.g.save_cleared = false;
        // (a run taken over from the Replays screen keeps its saves in
        // memory: the player's own save is not the recording's run)
        if rp.from_menu {
            self.save_slot = None;
        }
        let mut log = game::replay::Recorder::resume(&rp.viewer.player.file, at, &self.g);
        // the keys the recording held, let go as play's own first input (in
        // their names' order: a set has none of its own)
        let mut held: Vec<String> = self.g.keys.iter().cloned().collect();
        held.sort();
        for k in held {
            let e = game::replay::InputEvent::Up(k);
            log.push(e.clone());
            self.g.apply_event(&e);
        }
        self.log = Some(log);
        self.g.playback = None;
        self.g.build_stamp = replays::build();
        // (the device's mute was the viewer's)
        if let Some(ac) = &self.g.ac {
            ac.set_muted(false);
        }
        ctx.set_pointer_lock(self.g.pointer_locked);
    }

    /// Out of a replay watched from the Replays screen: a fresh session at
    /// the title, as the game starts (its log, its storage and save read
    /// again).
    fn back_to_the_title(&mut self, ctx: &mut AppCtx) {
        self.replaying = None;
        self.save_slot.clone_from(&self.home_slot);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        game::base::rng::seed_native(seed);
        let mut g = make_game(&self.opts);
        g.saved = self.save_slot.as_deref().and_then(replays::read_save);
        g.build_stamp = replays::build();
        let storage = g.storage.clone();
        g.boot_in_view(Some([ctx.width, ctx.height, ctx.scale_factor]));
        self.log = Some(game::replay::Recorder::session(seed, &self.opts.flags, storage, &g));
        self.g = g;
        self.list_replays();
        ctx.set_pointer_lock(false);
    }
}

/// A recording (or a save) opened to be watched or played on from: its game
/// at its first segment's start, seeking to its in-point; what the player
/// should know first (another build made it); the view it was made in.
fn open_replay(path: &str) -> Result<(Game, game::replay::viewer::Viewer, String, Option<[f64; 3]>), String> {
    let file = replays::read(path)?;
    let view = replays::view_of(&file);
    let note = replays::other_build(&file).unwrap_or_default();
    let (g, viewer) = game::replay::viewer::Viewer::open(file, replay_game).map_err(|e| format!("{path}: {e}"))?;
    Ok((g, viewer, note, view))
}

impl Replaying {
    fn new(viewer: game::replay::viewer::Viewer, note: String, trace: String, from_menu: bool, take: bool) -> Replaying {
        Replaying { viewer, trace, marks: vec![], told: false, note, from_menu, take }
    }
}

impl App {
    /// F9 or the pause list's Record: a recording begins with the next
    /// frame, or the one being made ends here and is written.
    fn toggle_recording(&mut self) {
        let Some(log) = self.log.as_mut() else { return };
        let g = &mut self.g;
        if let Some((path, header)) = self.recording.take() {
            if let Some(f) = log.take_recording(header) {
                // (the mark says how it went once the writer says: `frame`)
                self.writer.send(path, f, true);
            }
            g.rec_mark = game::base::game::RecMark::default();
            self.disk.stop();
        } else {
            let path = replays::new_path(&save_path(), g.level_num);
            // always looked at as a recording begins (issue #9)
            let free = engine::disk::free_share(path.parent().unwrap_or(std::path::Path::new(".")));
            if let Disk::Low(f) = self.disk.start(free, g.settings.replay_free_pct, g.now_ms) {
                eprintln!("not recording: {:.1}% of the disk free", f * 100.0);
                g.rec_mark = game::base::game::RecMark { since_ms: None, saved: Some((g.now_ms, disk::refused(f))), hold_ms: 8000.0 };
                return;
            }
            println!("recording to {}", path.display());
            log.start_recording();
            self.recording = Some((path, replays::header(&g.launch_flags, g.level_num)));
            self.copied = std::time::Instant::now();
            g.rec_mark = game::base::game::RecMark { since_ms: Some(g.now_ms), ..Default::default() };
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.save();
    }
}

impl AppHandler for App {
    fn init(&mut self, ctx: &mut AppCtx) {
        // (a replay's game was made and booted from its recording)
        if self.replaying.is_some() {
            return;
        }
        // what storage held before the boot read it: a replay of this
        // session's first floor starts from it
        let storage = self.g.storage.clone();
        // the title has the lobby's sound (a window needs no click to start audio)
        self.g.boot_in_view(Some([ctx.width, ctx.height, ctx.scale_factor]));
        if let Some((seed, record)) = self.session.take() {
            let flags = self.g.launch_flags.clone();
            let mut log = game::replay::Recorder::session(seed, &flags, storage, &self.g);
            if let Some(p) = record {
                let p = std::path::PathBuf::from(p);
                let free = engine::disk::free_share(p.parent().unwrap_or(std::path::Path::new(".")));
                match self.disk.start(free, self.g.settings.replay_free_pct, self.g.now_ms) {
                    Disk::Low(f) => {
                        eprintln!("not recording {}: {:.1}% of the disk free", p.display(), f * 100.0);
                        self.g.rec_mark.saved = Some((self.g.now_ms, disk::refused(f)));
                        self.g.rec_mark.hold_ms = 8000.0;
                    }
                    Disk::Room => {
                        log.start_recording();
                        self.recording = Some((p, replays::header(&flags, self.g.level_num)));
                        self.g.rec_mark.since_ms = Some(self.g.now_ms);
                    }
                }
            }
            self.log = Some(log);
        }
        self.list_replays();
    }
    fn frame(&mut self, ctx: &mut AppCtx, dt: f64) {
        self.frames += 1;
        if self.g.want_quit && self.replaying.is_none() {
            self.save();
        } else if self.copied.elapsed().as_secs() >= 60
            && let (Some(log), Some((path, header))) = (&self.log, &self.recording)
        {
            // a minute's insurance against a crash, written off the frame
            self.writer.send(path.clone(), log.snapshot(header.clone()), false);
            self.copied = std::time::Instant::now();
        }
        // while a recording runs, the disk every so often: too little room
        // ends it, kept as it stands (issue #9)
        if let Some((path, _)) = &self.recording
            && self.disk.due(self.g.settings.replay_check_min, self.g.now_ms)
        {
            let free = engine::disk::free_share(path.parent().unwrap_or(std::path::Path::new(".")));
            if let Disk::Low(f) = self.disk.check(free, self.g.settings.replay_free_pct, self.g.now_ms) {
                eprintln!("recording stopped: {:.1}% of the disk free", f * 100.0);
                let (path, said) = (path.clone(), disk::stopped(f));
                self.toggle_recording();
                self.g.rec_mark.saved = Some((self.g.now_ms, said.clone()));
                self.g.rec_mark.hold_ms = 8000.0;
                self.disk_stopped = Some((path, said));
            }
        }
        // a recording written: the mark says so, or that it was not
        for (path, r) in self.writer.written() {
            let name = path.file_stem().map_or_default(|s| s.to_string_lossy().to_string());
            let said = match r {
                // (the disk ended it: the mark keeps saying why)
                Ok(()) if self.disk_stopped.as_ref().is_some_and(|(p, _)| *p == path) => {
                    println!("recording saved to {}", path.display());
                    self.disk_stopped.take().map(|(_, said)| said).unwrap_or_default()
                }
                Ok(()) => {
                    println!("recording saved to {}", path.display());
                    format!("Saved {name}")
                }
                Err(e) => {
                    eprintln!("recording not saved: {e}");
                    "Not saved: the disk refused it".to_string()
                }
            };
            self.g.rec_mark.saved = Some((self.g.now_ms, said));
            self.list_replays();
        }
        if let Some(rp) = self.replaying.as_mut() {
            // the recording's frames the window's time reaches (or a slice of
            // a seek); the window's own input is the viewer's keys
            // (a recorded press of the Record key records nothing here)
            self.g.want_record = false;
            self.g.want_quit = false;
            // (a replay's saves are its own: never the player's file)
            self.g.save_written = None;
            self.g.save_cleared = false;
            let more = rp.viewer.frame(&mut self.g, dt, std::time::Duration::from_millis(10));
            if rp.take && !rp.viewer.seeking() {
                self.take_control(ctx);
                let Some(target) = ctx.drawable else { return };
                let (w, h) = (target.width(), target.height());
                draw(&mut self.g, ctx.renderer, target, w, h);
                return;
            }
            if let (Some(d), false) = (&rp.viewer.player.diverged, rp.told) {
                println!("the replay leaves its recording at frame {}, in {:?} (another build, or a bug)", d.frame, d.parts);
                rp.told = true;
            }
            let mut bar = rp.viewer.bar();
            if bar.note.is_empty() {
                bar.note.clone_from(&rp.note);
            }
            self.g.playback = Some(bar);
            // (watched from the Replays screen, it holds on its last frame
            // until Escape)
            if !more && !rp.from_menu {
                println!("replay finished: {} tension marks in {}", rp.marks.len(), rp.trace);
                self.save();
                ctx.quit();
                return;
            }
            let Some(target) = ctx.drawable else { return };
            let (w, h) = (target.width(), target.height());
            draw(&mut self.g, ctx.renderer, target, w, h);
            return;
        }
        let g = &mut self.g;
        // a view the game does not have yet (a resize, another screen's
        // scale): an input like any, recorded and fed as a replay feeds it
        // (the frame's input first, then its interval: `replay_frame`)
        if (g.view_width - ctx.width).abs() > 0.5
            || (g.view_height - ctx.height).abs() > 0.5
            || (g.scale_factor - ctx.scale_factor).abs() > 0.01
        {
            let e = game::replay::InputEvent::View(ctx.width, ctx.height, ctx.scale_factor);
            if let Some(r) = self.log.as_mut() {
                r.push(e.clone());
            }
            g.apply_event(&e);
        }
        // the window's interval, in whole ticks of the game's clock: the step
        // and the clock a frame reads, and what a recording keeps of it
        let ticks = game::base::game::clock_ticks(dt);
        let dt = g.advance_clock(ticks);
        g.frame(dt);
        if let Some(r) = self.log.as_mut() {
            r.end_frame(g, ticks);
        }
        if std::mem::take(&mut g.want_record) {
            self.toggle_recording();
        }
        // the save play made, written off the frame (or let go of)
        if let Some(slot) = &self.save_slot {
            if std::mem::take(&mut self.g.save_cleared) {
                self.writer.remove(slot.clone());
            }
            if let Some(f) = self.g.save_written.take() {
                self.writer.send(slot.clone(), f, false);
            }
        }
        // the Replays screen: a recording to watch, or to delete
        if let Some(path) = self.g.want_delete.take()
            && let Err(e) = std::fs::remove_file(&path)
        {
            eprintln!("{}: {e}", path.display());
        }
        if let Some(path) = self.g.want_replay.take() {
            self.watch(&path, ctx);
        }
        let g = &mut self.g;
        if let Some(l) = g.want_pointer_lock.take() {
            ctx.set_pointer_lock(l);
        }
        if let Some(f) = g.want_fullscreen.take() {
            ctx.set_fullscreen(f);
        }
        if g.want_quit {
            ctx.quit();
        }
        let Some(target) = ctx.drawable else { return };
        let (w, h) = (target.width(), target.height());
        draw(g, ctx.renderer, target, w, h);
    }
    fn input(&mut self, ctx: &mut AppCtx, ev: Input) {
        use game::replay::InputEvent;
        if let Some(rp) = self.replaying.as_mut() {
            // a replay listens for the viewer's keys: pause, ten seconds
            // either way, the speed, leaving, and the tension marks
            let (mut leave, mut take) = (false, false);
            match &ev {
                Input::KeyDown(code, rep) => match code.as_str() {
                    "MetaLeft" | "MetaRight" => self.meta = true,
                    "KeyQ" if self.meta => {
                        self.save();
                        ctx.quit();
                        return;
                    }
                    "Space" if !rep => rp.viewer.paused = !rp.viewer.paused,
                    "ArrowLeft" | "ArrowRight" => {
                        let by = if code == "ArrowLeft" { -10.0 } else { 10.0 };
                        if let Err(e) = rp.viewer.jump(&mut self.g, by, replay_game) {
                            eprintln!("{e}");
                        }
                    }
                    "Minus" | "NumpadSubtract" if !rep => rp.viewer.slower(),
                    "Equal" | "NumpadAdd" if !rep => rp.viewer.faster(),
                    "ArrowUp" | "ArrowDown" if !rep => {
                        let dir = if code == "ArrowUp" { 1 } else { -1 };
                        rp.marks.push(serde_json::json!({ "t": self.g.perf_t, "frame": rp.viewer.player.frame, "level": self.g.level_num, "tension": dir }));
                    }
                    "Escape" if !rep => leave = true,
                    "Enter" | "NumpadEnter" if !rep && !rp.viewer.seeking() => take = true,
                    _ => {}
                },
                Input::KeyUp(code) if code.starts_with("Meta") => self.meta = false,
                _ => {}
            }
            if take {
                self.take_control(ctx);
                return;
            }
            if leave {
                if rp.from_menu {
                    self.back_to_the_title(ctx);
                } else {
                    self.save();
                    ctx.quit();
                }
            }
            return;
        }
        // the window's own shortcuts (Cmd+Q, Cmd+Ctrl+F, F11): not the game's
        let g = &mut self.g;
        if let Input::KeyDown(code, _) = &ev {
            let meta = g.key("MetaLeft") || g.key("MetaRight");
            if code == "KeyQ" && meta {
                self.save();
                ctx.quit();
                return;
            }
            if (code == "KeyF" && meta && g.key("ControlLeft")) || code == "F11" {
                let fs = !ctx.fullscreen;
                ctx.set_fullscreen(fs);
                return;
            }
        }
        // what reaches the game, as the events a recording keeps, fed in
        // through the door a replay uses (`Game::apply_event`), so play is
        // its own replay. A key's auto-repeat only keeps it held (a repeat
        // of a key no longer held, after Command forgot it, is a press); a
        // mouse button is a key while the pointer is locked, a click
        // otherwise; a menu line under the pointer is chosen by `menu_hover`
        // itself, so its event is kept, not fed again.
        let mut events: Vec<(InputEvent, bool)> = vec![];
        match ev {
            Input::KeyDown(code, rep) => {
                if !rep || !g.key(&code) {
                    events.push((InputEvent::Down(code), true));
                }
            }
            Input::KeyUp(code) => events.push((InputEvent::Up(code), true)),
            Input::MouseMove(dx, dy) => {
                let (x, y) = self.quant.look(dx, dy);
                events.push((InputEvent::Look(x, y), true));
            }
            Input::CursorPos(x, y) => {
                self.cursor = (x, y);
                if g.menu_hover(x, y)
                    && let Some(i) = g.menu.items.get(g.menu.sel)
                {
                    events.push((InputEvent::Hover(i.id.to_string()), false));
                }
            }
            Input::MouseDown(b) if g.pointer_locked => events.push((InputEvent::Down(format!("Mouse{b}")), true)),
            Input::MouseUp(b) if g.key(&format!("Mouse{b}")) => events.push((InputEvent::Up(format!("Mouse{b}")), true)),
            Input::MouseDown(0) => {
                let hit = g.hud_hit_test(self.cursor.0, self.cursor.1);
                self.last_hit = hit.clone();
                events.push((InputEvent::Click(hit), true));
            }
            Input::Wheel(d) => events.push((InputEvent::Wheel(self.quant.wheel(d)), true)),
            Input::PointerLock(on) => events.push((InputEvent::Lock(on), true)),
            Input::Blur => events.push((InputEvent::Blur, true)),
            Input::Resize => events.push((InputEvent::View(ctx.width, ctx.height, ctx.scale_factor), true)),
            _ => {}
        }
        for (e, feed) in events {
            if let Some(r) = self.log.as_mut() {
                r.push(e.clone());
            }
            if feed {
                self.g.apply_event(&e);
            }
        }
        let g = &mut self.g;
        if let Some(l) = g.want_pointer_lock.take() {
            ctx.set_pointer_lock(l);
        }
        if let Some(f) = g.want_fullscreen.take() {
            ctx.set_fullscreen(f);
        }
    }
}

/// Headless: build a level and save a frame (no window).
fn screenshot(o: &Options, path: &str) {
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    // (from a save: its place, then `--frames` more; its clock goes on from it)
    let from_save = game_from_save(o);
    let base_ms = from_save.as_ref().map_or(0.0, |g| g.now_ms);
    let mut g = from_save.unwrap_or_else(|| {
        let mut g = make_game(o);
        g.view_width = o.width;
        g.view_height = o.height;
        g.scale_factor = o.scale;
        g.quality.max_pr = o.scale.min(2.0);
        g.quality.pr = g.quality.max_pr;
        g.boot();
        if let Some(s) = o.seed {
            g.run_seed = s;
        }
        if let Some(l) = o.level {
            g.init_level(l);
        } else if o.seed.is_some() {
            g.init_level(1);
        }
        g
    });
    if o.play {
        g.state = "playing".into();
        g.hide_overlay();
    }
    // (the lamp is in a hand: the title has none, and a tool's cameras below place their own)
    let tool_cameras = o.prop_census.is_some() || !o.shots_at.is_empty() || o.far_figure || o.knock_demo || o.vending_demo.is_some();
    if o.lamp && !o.play && !tool_cameras {
        return bad("--lamp needs --play: the lamp is held in a hand, and only play has a player to hold it");
    }
    if o.lamp {
        g.lamp_on_now();
    }
    let target = r.offscreen_target(w, h);
    let t0 = Instant::now();
    for i in 0..o.frames {
        g.now_ms = base_ms + (i as f64) * 1000.0 / 60.0;
        // (the lamp is held on for the whole run, however long: its battery does not run down)
        if o.lamp {
            g.player.battery = game::prelude::BAT_MAX;
        }
        if let Some((kind, dist)) = &o.showcase {
            if g.state == "playing" && (!o.showcase_walk || i == 0) {
                g.showcase_entity(kind, *dist);
            }
            if o.death && i + 15 == o.frames {
                g.director.killer = g.entities.iter().position(|e| &e.kind == kind);
                g.on_death("entity");
            }
        }
        if let Some(s) = o.screen.as_deref().filter(|_| i + 45 == o.frames) {
            g.debug_screen(s);
        }
        g.frame(1.0 / 60.0);
        let cb = draw(&mut g, &mut r, &target, w, h);
        cb.commit();
        if i + 1 == o.frames {
            cb.waitUntilCompleted();
        }
    }
    let (tw, th, px) = r.read_texture(&target);
    engine::png::write_rgba(path, tw as u32, th as u32, &px).expect("write png");
    println!(
        "wrote {path} ({tw}x{th}) after {} frames in {:.2}s — draw calls {}, triangles {}, lights {}, programs {}",
        o.frames,
        t0.elapsed().as_secs_f64(),
        r.info.calls,
        r.info.triangles,
        r.info.lights,
        r.info.programs
    );
}

/// `--replay-frames FILE --sheet DIR [--every S]`: a recording replayed
/// headless (to its in-point unseen, then on) and rendered at its in-point
/// and every `S` seconds after (5 by default), at its own view
/// (`t0012.5.png`), with a contact sheet of them (`sheet.png`, four across,
/// a quarter of the size): what a reviewer reads of a session without
/// watching it. Says whether the replay kept to its recording.
fn replay_frames(o: &Options, file: &str) {
    let dir = o.sheet.clone().unwrap_or_else(|| "target/replay-frames".into());
    std::fs::create_dir_all(&dir).expect("the frames' folder");
    let every = if o.every > 0.25 { o.every } else { 5.0 };
    let f = replays::read(file).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
    let (mut g, mut v) = game::replay::viewer::Viewer::open(f, replay_game).unwrap_or_else(|e| {
        eprintln!("{file}: {e}");
        std::process::exit(1);
    });
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let (w, h) = ((g.view_width * g.scale_factor) as usize, (g.view_height * g.scale_factor) as usize);
    let target = r.offscreen_target(w, h);
    let total = v.bar().total;
    let mut tiles = vec![];
    let mut at = 0.0;
    while at <= total {
        v.seek_to(&mut g, at, replay_game).unwrap_or_else(|e| panic!("{file}: {e}"));
        let cb = draw(&mut g, &mut r, &target, w, h);
        cb.commit();
        cb.waitUntilCompleted();
        let (tw, th, px) = r.read_texture(&target);
        let name = format!("t{at:06.1}.png");
        engine::png::write_rgba_fast(&format!("{dir}/{name}"), tw as u32, th as u32, &px).expect("write png");
        let (sp, sw, sh) = sheet::shrink(&px, tw, th, 4);
        tiles.push(sheet::Tile { px: sp, w: sw, h: sh, label: game::replay::viewer::clock(at) });
        at += every;
    }
    let (px, sw, sh) = sheet::sheet(&tiles, 4);
    engine::png::write_rgba_fast(&format!("{dir}/sheet.png"), sw as u32, sh as u32, &px).expect("write sheet");
    match &v.player.diverged {
        None => println!("{} frames of {file} in {dir}/ (every {every} s of {:.0}); the replay kept to its recording", tiles.len(), total),
        Some(d) => {
            println!("{} frames of {file} in {dir}/; the replay LEFT its recording at frame {} in {:?}", tiles.len(), d.frame, d.parts)
        }
    }
}

/// `--cutscene ID`: the cutscene played on its stage at 60 frames a second
/// and rendered; `--sheet DIR` writes its frames every `--every` seconds
/// (`t01.25.png`), a contact sheet of them (`sheet.png`, four across, a
/// quarter of the size), its timeline (`timeline.tsv`: the camera shown and
/// play's, the blend, the bars, the veil, your hands, a row a frame) and its
/// contract (`contract.txt`, `game::debug::cutscene::contract`);
/// `--screenshot FILE --cut-at T` writes the frame at its time T instead
fn cutscene_shots(o: &Options, id: &str) {
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let mut g = make_game(o);
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    g.view_width = o.width;
    g.view_height = o.height;
    g.scale_factor = o.scale;
    g.quality.max_pr = o.scale.min(2.0);
    g.quality.pr = g.quality.max_pr;
    g.boot();
    let list = match &o.bundle {
        Some(b) => game::cutscene::model::parse_bundle(&std::fs::read_to_string(b).unwrap_or_else(|e| panic!("{b}: {e}")))
            .unwrap_or_else(|e| panic!("{e}")),
        None => game::cutscene::library().to_vec(),
    };
    let c = list.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no cutscene {id}")).clone();
    let stage = o.stage.clone().unwrap_or_else(|| c.stages[0].clone());
    let s = g.cutscene_stage(&stage).unwrap_or_else(|e| panic!("{e}"));
    let target = r.offscreen_target(w, h);
    let dir = o.sheet.clone();
    if let Some(d) = &dir {
        std::fs::create_dir_all(d).expect("the sheet's directory");
    }
    let mut frames: Vec<(f64, u32, u32, Vec<u8>)> = vec![];
    let mut next = 0.0;
    let mut shot: Option<(u32, u32, Vec<u8>)> = None;
    let every = o.every.max(1.0 / 60.0);
    let cut_at = o.cut_at;
    let tr = g.run_cutscene(&c, &s, &game::debug::cutscene::RunOpts::default(), &mut |g, row| {
        let want_sheet = dir.is_some() && (row.t + 1e-9 >= next || !row.hands);
        let want_shot = cut_at.is_some_and(|at| shot.is_none() && (row.t + 1e-9 >= at || !row.hands));
        let cb = draw(g, &mut r, &target, w, h);
        cb.commit();
        cb.waitUntilCompleted();
        if want_sheet || want_shot {
            let (tw, th, px) = r.read_texture(&target);
            if want_shot {
                shot = Some((tw as u32, th as u32, px.clone()));
            }
            if want_sheet {
                frames.push((row.t, tw as u32, th as u32, px));
                next += every;
            }
        }
    });
    if let (Some(path), Some((tw, th, px))) = (&o.screenshot, &shot) {
        engine::png::write_rgba(path, *tw, *th, px).expect("write png");
        println!("wrote {path}: {id} on {stage} at {:.2} s", cut_at.unwrap_or(0.0));
    }
    let problems = game::debug::cutscene::contract(&c, &tr);
    if let Some(d) = &dir {
        for (t, tw, th, px) in &frames {
            engine::png::write_rgba_fast(&format!("{d}/t{t:05.2}.png"), *tw, *th, px).expect("write png");
        }
        // the contact sheet: a quarter of the size, four across
        if let Some((_, tw, th, _)) = frames.first() {
            let (sw, sh) = ((*tw / 4) as usize, (*th / 4) as usize);
            let (cols, gap) = (4usize, 4usize);
            let rows = frames.len().div_ceil(cols);
            let (ww, hh) = (cols * sw + (cols + 1) * gap, rows * sh + (rows + 1) * gap);
            let mut img = vec![0u8; ww * hh * 4];
            for k in (0..img.len()).step_by(4) {
                img[k..k + 4].copy_from_slice(&[24, 24, 24, 255]);
            }
            for (i, (_, tw, _, px)) in frames.iter().enumerate() {
                let (ox, oy) = (gap + (i % cols) * (sw + gap), gap + (i / cols) * (sh + gap));
                for y in 0..sh {
                    for x in 0..sw {
                        let mut acc = [0u32; 4];
                        for dy in 0..4 {
                            for dx in 0..4 {
                                let s = (((y * 4 + dy) * *tw as usize) + x * 4 + dx) * 4;
                                for ch in 0..4 {
                                    acc[ch] += px[s + ch] as u32;
                                }
                            }
                        }
                        let d = ((oy + y) * ww + ox + x) * 4;
                        for ch in 0..4 {
                            img[d + ch] = (acc[ch] / 16) as u8;
                        }
                    }
                }
            }
            engine::png::write_rgba_fast(&format!("{d}/sheet.png"), ww as u32, hh as u32, &img).expect("write png");
        }
        let mut tsv = String::from("t\tx\ty\tz\tyaw\tpitch\troll\tfov\tplay_x\tplay_y\tplay_z\tplay_yaw\tw\tbars\tveil\thands\n");
        for row in &tr.rows {
            let (s, p) = (&row.shown, &row.play);
            tsv += &format!(
                "{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.2}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.3}\t{:.3}\t{:.3}\t{}\n",
                row.t,
                s.pos[0],
                s.pos[1],
                s.pos[2],
                s.yaw,
                s.pitch,
                s.roll,
                s.fov,
                p.pos[0],
                p.pos[1],
                p.pos[2],
                p.yaw,
                row.w,
                row.bars,
                row.veil,
                row.hands
            );
        }
        std::fs::write(format!("{d}/timeline.tsv"), tsv).expect("write timeline");
        let text = if problems.is_empty() { "ok\n".to_string() } else { problems.join("\n") + "\n" };
        std::fs::write(format!("{d}/contract.txt"), text).expect("write contract");
        std::fs::write(format!("{d}/log.txt"), tr.log.join("\n") + "\n").expect("write log");
        println!(
            "wrote {d}: {} frames, sheet.png, timeline.tsv ({} rows), contract {}",
            frames.len(),
            tr.rows.len(),
            if problems.is_empty() { "ok" } else { "BROKEN" }
        );
    }
    for p in &problems {
        eprintln!("contract: {p}");
    }
}

/// `--dump-level DIR`: writes a JSON description of each level — start a run
/// from `#seed=S`, then per level: trace the random draws, load it, write
/// `rs_<seed>_L<n>.json`; with `--screenshot`, rebuild it, take one fixed
/// 1/60 s step, freeze, and save `rs_<seed>_L<n>.png`.
fn level_check(o: &Options, dir: &str) {
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let (mut g, seed, levels) = tool_game(o);
    // let the overlays (their opacities eased) settle as if the game had been
    // running for a second
    for _ in 0..60 {
        g.update_overlays(1.0 / 60.0);
    }
    std::fs::create_dir_all(dir).expect("create dump dir");
    let shots = o.screenshot.is_some();
    let target = if shots { Some(r.offscreen_target(w, h)) } else { None };
    for &l in &levels {
        g.rand_trace(true);
        g.load_level(l);
        let dump = g.level_dump();
        g.rand_trace(false);
        let base = format!("{dir}/rs_{seed}_L{l}");
        std::fs::write(format!("{base}.json"), dump.to_string()).expect("write dump");
        let marks = dump["marks"].as_array().map_or(0, |a| a.len());
        let draws = dump["marks"].as_array().and_then(|a| a.last()).and_then(|m| m[1].as_u64()).unwrap_or(0);
        let objs = dump["objects"].as_array().map_or(0, |a| a.len());
        print!("level {l}: {marks} marks, {draws} draws, {objs} objects, scp={}, weather={}", dump["scp"], dump["weather"]);
        if let Some(t) = &target {
            g.load_level(l);
            g.fixed_step_dt = 1.0 / 60.0;
            g.frame(1.0 / 60.0);
            g.fixed_step_dt = 0.0;
            g.sim_frozen = true;
            let cb = draw(&mut g, &mut r, t, w, h);
            cb.commit();
            cb.waitUntilCompleted();
            let (tw, th, px) = r.read_texture(t);
            engine::png::write_rgba_fast(&format!("{base}.png"), tw as u32, th as u32, &px).expect("write png");
            g.sim_frozen = false;
            print!(" (+png)");
            if o.views {
                // every view is a tool's eye, taking nothing (a bottle by a
                // view's camera was taken, its line laid over the next views,
                // and gone from them)
                let was = g.tool_eye;
                g.tool_eye = true;
                // one frame from inside each zone (the creatures stay where they are)
                let views = g.zone_views();
                for &(zi, x, z, yaw) in &views {
                    g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
                    g.player.yaw = yaw;
                    g.player.pitch = 0.0;
                    // the props' cull runs a few times a second; run it for this view
                    g.prop_cull.t = 0.0;
                    g.fixed_step_dt = 1.0 / 60.0;
                    g.frame(1.0 / 60.0);
                    g.fixed_step_dt = 0.0;
                    g.sim_frozen = true;
                    let cb = draw(&mut g, &mut r, t, w, h);
                    cb.commit();
                    cb.waitUntilCompleted();
                    let (tw, th, px) = r.read_texture(t);
                    engine::png::write_rgba_fast(&format!("{base}_z{zi:02}.png"), tw as u32, th as u32, &px).expect("write png");
                    g.sim_frozen = false;
                }
                print!(" (+{} zone views)", views.len());
                // the zone views' cameras, for `--shots-at` (a place seen again at another grime, `--flags grime=N`)
                let zv: Vec<String> = views.iter().map(|&(zi, x, z, yaw)| format!("z{zi:02}:{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" (zone views: \"{}\")", zv.join(";"));
                // and the way down, as you would come on it
                if let Some((x, z, yaw)) = g.exit_view() {
                    g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
                    g.player.yaw = yaw;
                    g.player.pitch = 0.0;
                    // the props' cull runs a few times a second; run it for this view
                    g.prop_cull.t = 0.0;
                    g.fixed_step_dt = 1.0 / 60.0;
                    g.frame(1.0 / 60.0);
                    g.fixed_step_dt = 0.0;
                    g.sim_frozen = true;
                    let cb = draw(&mut g, &mut r, t, w, h);
                    cb.commit();
                    cb.waitUntilCompleted();
                    let (tw, th, px) = r.read_texture(t);
                    engine::png::write_rgba_fast(&format!("{base}_exit.png"), tw as u32, th as u32, &px).expect("write png");
                    g.sim_frozen = false;
                    print!(" (+exit view)");
                }
                // and her camp and her trail
                for (name, x, z, yaw, pitch) in g.story_views() {
                    g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
                    g.player.yaw = yaw;
                    g.player.pitch = pitch;
                    // her marks in the dark are seen as a player sees them there: by the lamp
                    let lamp = (name.starts_with("mark_") || name.starts_with("room")) && g.region_light_at(g.tx(x), g.tz(z)) < 0.3;

                    g.player.flashlight_on = lamp;
                    g.player.battery = game::prelude::BAT_MAX;
                    // the props' cull runs a few times a second; run it for this view
                    g.prop_cull.t = 0.0;
                    g.fixed_step_dt = 1.0 / 60.0;
                    g.frame(1.0 / 60.0);
                    g.fixed_step_dt = 0.0;
                    g.sim_frozen = true;
                    let cb = draw(&mut g, &mut r, t, w, h);
                    cb.commit();
                    cb.waitUntilCompleted();
                    let (tw, th, px) = r.read_texture(t);
                    engine::png::write_rgba_fast(&format!("{base}_{name}.png"), tw as u32, th as u32, &px).expect("write png");
                    g.sim_frozen = false;
                    g.player.flashlight_on = false;
                    print!(" (+{name} view{})", if lamp { ", by the lamp" } else { "" });
                }
                g.tool_eye = was;
                let lean: Vec<String> = g.lean_views(8).iter().map(|(x, z, yaw)| format!("{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" ({} leaning, lean views: \"{}\")", g.angled.len(), lean.join(";"));
                let vend: Vec<String> = g.vending_views().iter().map(|(x, z, yaw)| format!("{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" (vending views: \"{}\", {})", vend.join(";"), g.vending_states().join(" "));
                let win: Vec<String> = g.window_views().iter().map(|(x, z, yaw)| format!("{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" (window views: \"{}\")", win.join(";"));
                let walk: Vec<String> = g.walk_views(6).iter().map(|(x, z, yaw)| format!("{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" (walk views: \"{}\")", walk.join(";"));
                let sec: Vec<String> = g.secret_poses().iter().map(|(x, z, yaw)| format!("{x:.3},{z:.3},{yaw:.4}")).collect();
                print!(" (secret poses: \"{}\")", sec.join(";"));
            }
            if let Some(per) = o.prop_census.or((!o.shots_at.is_empty() && !o.far_figure).then_some(0)) {
                let dir = format!("{dir}/census");
                std::fs::create_dir_all(&dir).expect("create census dir");
                let mut index = String::new();
                if o.census_use {
                    const VERBS: [&str; 6] = [
                        "[E] OPEN THE BOX",
                        "[E] LOOK INSIDE",
                        "[E] TEAR OUT PAGES",
                        "[E] OPEN THE LOCKER",
                        "[E] SWITCH IT OFF",
                        "[E] PRESS THE BUTTON",
                    ];
                    for k in 0..g.interactables.len() {
                        if VERBS.contains(&g.interactables[k].prompt.as_str()) && (g.interactables[k].enabled)(&g) {
                            let mut f = std::mem::replace(&mut g.interactables[k].on_use, Box::new(|_| {}));
                            f(&mut g);
                            g.interactables[k].on_use = f;
                        }
                    }
                    g.fixed_step_dt = 1.0 / 60.0;
                    for _ in 0..90 {
                        g.frame(1.0 / 60.0);
                    }
                    g.fixed_step_dt = 0.0;
                }
                let shots: Vec<_> =
                    g.census_shots(per).into_iter().filter(|s| o.census_only.is_empty() || o.census_only.contains(&s.0)).collect();
                let shots = census_or_given(shots, &o.shots_at);
                for (label, k, x, y, z, yaw, pitch) in &shots {
                    g.player.pos = engine::math::Vec3::new(*x, g.floor_y_at(*x, *z) + game::prelude::EYE, *z);
                    g.player.yaw = *yaw;
                    g.player.pitch = *pitch;
                    // seen as a player sees it in the dark: by the lamp
                    // (`--lamp`: at every camera, at full beam)
                    if o.lamp {
                        g.lamp_on_now();
                    } else {
                        g.player.flashlight_on = g.region_light_at(g.tx(*x), g.tz(*z)) < 0.3;
                    }
                    g.player.battery = game::prelude::BAT_MAX;
                    // the lamps' pooled light as it settles there (as the tour: a
                    // finding of the tour is seen again in its own light); a
                    // tool's eye takes nothing and falls into nothing
                    g.snap_pooled_lights();
                    g.prop_cull.t = 0.0;
                    // a tool's step, as the tour's (the same light, nothing taken)
                    g.tool_step(1.0 / 60.0);
                    // the eye where the census put it (lowered for a small thing)
                    g.camera.position().set(*x, *y, *z);
                    g.camera.rotation().x = *pitch;
                    g.camera.rotation().y = *yaw;
                    g.camera.rotation().z = 0.0;
                    // (the hand that holds the lamp goes where this eye is, lowered or not)
                    g.lamp_in_hand(0.0, true);
                    // (no toast: the census camera walks over pickups)
                    g.msg_t = 0.0;
                    g.ui.msg.set_opacity(0.0);
                    g.ui.msg.set_text(""); // (its opacity eases out over 0.4 s)
                    g.sim_frozen = true;
                    let cb = draw(&mut g, &mut r, t, w, h);
                    cb.commit();
                    cb.waitUntilCompleted();
                    let (tw, th, px) = r.read_texture(t);
                    let name = if o.shots_at.is_empty() { format!("{label}__{seed}_L{l}_{k}") } else { label.clone() };
                    engine::png::write_rgba_fast(&format!("{dir}/{name}.png"), tw as u32, th as u32, &px).expect("write png");
                    if o.void_mask {
                        // the same camera, the clear colour magenta: what is
                        // left magenta lies past the far plane
                        let keep = g.background;
                        g.background = engine::math::Color::hex(0xff00ff);
                        let cb = draw(&mut g, &mut r, t, w, h);
                        cb.commit();
                        cb.waitUntilCompleted();
                        let (mw, mh, mp) = r.read_texture(t);
                        engine::png::write_rgba_fast(&format!("{dir}/{name}.mask.png"), mw as u32, mh as u32, &mp).expect("write png");
                        g.background = keep;
                    }
                    g.sim_frozen = false;
                    g.player.flashlight_on = false;
                    index.push_str(&format!("{name}\t{label}\t{seed}\t{l}\t{k}\t{x:.4},{y:.4},{z:.4},{yaw:.5},{pitch:.5}\n"));
                }
                use std::io::Write as _;
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/census.tsv")).expect("census index");
                f.write_all(index.as_bytes()).expect("write census index");
                print!(" (+{} census shots)", shots.len());
            }
            if o.far_figure && g.building.is_some() {
                // the figure across the void, where `--screen figure` stands it,
                // from nearer along the line it is seen along (or the cameras given)
                g.show_far_figure();
                let mut cams: Vec<(String, [f64; 5], bool)> = g
                    .far_figure_cameras(&[4.0, 12.0, 25.0])
                    .into_iter()
                    .map(|(d, c)| (format!("figure_{seed}_L{l}_{d:.0}m"), c, false))
                    .collect();
                if let Some((n, c, _)) = cams.last().cloned() {
                    cams.push((format!("{n}_back"), c, true));
                }
                // (and from where that view stands)
                if let Some(f) = g.far_figure.as_ref() {
                    let d = ((g.player.pos.x - f.at.x).dpowi(2) + (g.player.pos.z - f.at.z).dpowi(2)).sqrt();
                    for (_, c) in g.far_figure_cameras(&[d]) {
                        cams.push((format!("figure_{seed}_L{l}_view"), c, false));
                    }
                }
                if !o.shots_at.is_empty() {
                    cams = o.shots_at.iter().map(|(n, c)| (n.clone(), *c, n.ends_with("_back"))).collect();
                }
                g.god_mode = true;
                for (name, c, back) in &cams {
                    let eye = engine::math::Vec3::new(c[0], c[1], c[2]);
                    g.player.pos = eye;
                    g.player.yaw = c[3];
                    g.player.pitch = c[4];
                    // (`--lamp`: the figure as your lamp would find it)
                    if o.lamp {
                        g.lamp_on_now();
                    }
                    g.prop_cull.t = 0.0;
                    g.fixed_step_dt = 1.0 / 60.0;
                    g.frame(1.0 / 60.0);
                    g.fixed_step_dt = 0.0;
                    g.camera.position().copy(&eye);
                    g.camera.rotation().x = c[4];
                    g.camera.rotation().y = c[3];
                    g.camera.rotation().z = 0.0;
                    g.lamp_in_hand(0.0, true); // (the hand where this eye is)
                    g.hold_far_figure(eye, *back);
                    // (no level card nor toast over it)
                    g.level_card = None;
                    g.msg_t = 0.0;
                    g.ui.msg.set_opacity(0.0);
                    g.ui.msg.set_text("");
                    g.sim_frozen = true;
                    // the frame, and the same frame without it (`_none`: what
                    // it stands out against)
                    for none in [false, true] {
                        if let Some(f) = g.far_figure.as_ref() {
                            f.body.set_visible(!none);
                        }
                        let cb = draw(&mut g, &mut r, t, w, h);
                        cb.commit();
                        cb.waitUntilCompleted();
                        let (tw, th, px) = r.read_texture(t);
                        let name = if none { format!("{name}_none") } else { name.clone() };
                        engine::png::write_rgba_fast(&format!("{dir}/{name}.png"), tw as u32, th as u32, &px).expect("write png");
                    }
                    g.sim_frozen = false;
                }
                let at: Vec<String> =
                    cams.iter().map(|(n, c, _)| format!("{n}:{:.4},{:.4},{:.4},{:.5},{:.5}", c[0], c[1], c[2], c[3], c[4])).collect();
                print!(" (figure cameras: \"{}\")", at.join(";"));
            }
            if o.knock_demo && !g.knocks.doors.is_empty() {
                // what a door pushes out, at its foot: the same camera before and after
                let cams = g.knock_cameras();
                for when in ["_none", "_out", ""] {
                    for (_, i, _) in cams.iter().filter(|_| when != "_none") {
                        g.knock_lay_out(*i, if when == "_out" { 0.35 } else { 1.25 });
                    }
                    for (name, _, c) in &cams {
                        let eye = engine::math::Vec3::new(c[0], c[1], c[2]);
                        g.player.pos = eye;
                        g.player.yaw = c[3];
                        g.player.pitch = c[4];
                        g.prop_cull.t = 0.0;
                        g.fixed_step_dt = 1.0 / 60.0;
                        g.frame(1.0 / 60.0);
                        g.fixed_step_dt = 0.0;
                        g.camera.position().copy(&eye);
                        g.camera.rotation().x = c[4];
                        g.camera.rotation().y = c[3];
                        g.camera.rotation().z = 0.0;
                        g.lamp_in_hand(0.0, true); // (the hand where this eye is)
                        // (no level card nor toast over it)
                        g.level_card = None;
                        g.msg_t = 0.0;
                        g.ui.msg.set_opacity(0.0);
                        g.ui.msg.set_text("");
                        g.sim_frozen = true;
                        let cb = draw(&mut g, &mut r, t, w, h);
                        cb.commit();
                        cb.waitUntilCompleted();
                        let (tw, th, px) = r.read_texture(t);
                        let file = format!("{dir}/knock_{seed}_L{l}_{name}{when}.png");
                        engine::png::write_rgba_fast(&file, tw as u32, th as u32, &px).expect("write png");
                        g.sim_frozen = false;
                    }
                }
                let at: Vec<String> = cams
                    .iter()
                    .map(|(n, i, c)| {
                        format!("{n} (door {}):{:.4},{:.4},{:.4},{:.5},{:.5}", g.knocks.doors[*i].number, c[0], c[1], c[2], c[3], c[4])
                    })
                    .collect();
                print!(" (knock cameras: \"{}\")", at.join(";"));
            }
            if let Some(what) = o.vending_demo.as_deref() {
                g.vending_demo(what);
            }
            for (k, &(x, z, yaw)) in o.views_at.iter().enumerate() {
                g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
                g.player.yaw = yaw;
                g.player.pitch = 0.0;
                g.prop_cull.t = 0.0;
                g.fixed_step_dt = 1.0 / 60.0;
                g.frame(1.0 / 60.0);
                g.fixed_step_dt = 0.0;
                g.sim_frozen = true;
                let cb = draw(&mut g, &mut r, t, w, h);
                cb.commit();
                cb.waitUntilCompleted();
                let (tw, th, px) = r.read_texture(t);
                engine::png::write_rgba_fast(&format!("{base}_v{k:02}.png"), tw as u32, th as u32, &px).expect("write png");
                g.sim_frozen = false;
            }
        }
        println!();
    }
}

/// The census's shots, or (`--shots-at`) the cameras given: (name, k, x, y,
/// z, yaw, pitch), k unknown (0) for a given camera.
fn census_or_given(
    census: Vec<(String, usize, f64, f64, f64, f64, f64)>,
    given: &[(String, [f64; 5])],
) -> Vec<(String, usize, f64, f64, f64, f64, f64)> {
    if given.is_empty() {
        return census;
    }
    given.iter().map(|(n, p)| (n.clone(), 0, p[0], p[1], p[2], p[3], p[4])).collect()
}

/// `--metrics FILE`: start a run like New Game, build each level in order and
/// write their `level_metrics` as one JSON array.
fn metrics(o: &Options, path: &str) {
    let seed = o.seed.unwrap_or(4242);
    let mut g = make_game(o);
    g.launch_flags = if o.flags.is_empty() { format!("seed={seed}&nosound") } else { format!("seed={seed}&nosound&{}", o.flags) };
    g.boot();
    g.start_new_game();
    let levels = if o.levels.is_empty() { vec![o.level.unwrap_or(1)] } else { o.levels.clone() };
    let mut out = vec![];
    for &l in &levels {
        g.load_level(l);
        out.push(g.level_metrics());
    }
    std::fs::write(path, serde_json::Value::Array(out).to_string()).expect("write metrics");
}

/// The `p`-quantile of `v` (sorted in place).
fn quantile(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    if v.is_empty() { 0.0 } else { v[((v.len() - 1) as f64 * p).round() as usize] }
}

/// `--bench FILE`: for each level, the time to build it, to load plus render
/// its first frame (pipeline compiles land there), and per frame along a
/// fixed path through its zones (each zone view, turning slowly) the game
/// update on the CPU and the frame on the GPU (`MTLCommandBuffer` GPU start
/// and end), with draw calls and triangles. Written as one JSON array.
fn bench(o: &Options, path: &str) {
    let seed = o.seed.unwrap_or(4242);
    let mut g = make_game(o);
    g.launch_flags = if o.flags.is_empty() { format!("seed={seed}&nosound") } else { format!("seed={seed}&nosound&{}", o.flags) };
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    g.view_width = o.width;
    g.view_height = o.height;
    g.scale_factor = o.scale;
    g.quality.max_pr = o.scale.min(2.0);
    g.quality.pr = g.quality.max_pr;
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let target = r.offscreen_target(w, h);
    g.boot();
    g.start_new_game();
    g.state = "playing".into();
    g.hide_overlay();
    let levels = if o.levels.is_empty() { vec![o.level.unwrap_or(1)] } else { o.levels.clone() };
    let mut out = vec![];
    for &l in &levels {
        let t0 = Instant::now();
        g.load_level(l);
        let build_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        g.fixed_step_dt = 1.0 / 60.0;
        g.frame(1.0 / 60.0);
        let cb = draw(&mut g, &mut r, &target, w, h);
        cb.commit();
        cb.waitUntilCompleted();
        let first_ms = t1.elapsed().as_secs_f64() * 1000.0;
        let views = g.zone_views();
        let per_view = (o.bench_frames / views.len().max(1)).max(1);
        let (mut upd, mut gpu, mut calls, mut tris) = (vec![], vec![], vec![], vec![]);
        for k in 0..o.bench_frames {
            if let Some(&(_, x, z, yaw)) = views.get((k / per_view) % views.len().max(1)) {
                g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
                g.player.yaw = yaw + (k % per_view) as f64 * 0.01;
                g.player.pitch = 0.0;
            }
            g.now_ms += 1000.0 / 60.0;
            let tu = Instant::now();
            g.frame(1.0 / 60.0);
            upd.push(tu.elapsed().as_secs_f64() * 1000.0);
            let cb = draw(&mut g, &mut r, &target, w, h);
            cb.commit();
            cb.waitUntilCompleted();
            gpu.push((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0);
            calls.push(r.info.calls as f64);
            tris.push(r.info.triangles as f64);
        }
        g.fixed_step_dt = 0.0;
        // the frames whose update took over 2 ms (which, and how long): what
        // a high p99 is made of
        let slow: Vec<serde_json::Value> =
            upd.iter().enumerate().filter(|(_, v)| **v > 2.0).map(|(i, v)| serde_json::json!([i, (v * 100.0).round() / 100.0])).collect();
        let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
        let calls_avg = calls.iter().sum::<f64>() / calls.len().max(1) as f64;
        out.push(serde_json::json!({
            "seed": seed, "level": l, "frames": o.bench_frames, "size": [w, h],
            "build_ms": r3(build_ms), "first_frame_ms": r3(first_ms),
            "update_p50_ms": r3(quantile(&mut upd, 0.5)), "update_p99_ms": r3(quantile(&mut upd, 0.99)), "update_slow": slow,
            "gpu_p50_ms": r3(quantile(&mut gpu, 0.5)), "gpu_p99_ms": r3(quantile(&mut gpu, 0.99)),
            "calls_avg": r3(calls_avg), "calls_max": quantile(&mut calls, 1.0), "tris_max": quantile(&mut tris, 1.0),
        }));
    }
    std::fs::write(path, serde_json::Value::Array(out).to_string()).expect("write bench");
}

/// `--bench-tunnel FILE`: the way in's cost (`game::modes::tunnel`). Its
/// entry (the place built and shown, the first floor already built behind
/// it, as New descent does), its first frame, and `bench_frames` frames
/// over its views: the street above, the plaza, the stairs' head, a few
/// bays in, deep in looking on and back, the open door; each view turned a
/// little each frame, as the level bench's are.
fn bench_tunnel(o: &Options, path: &str) {
    let seed = o.seed.unwrap_or(4242);
    let mut g = make_game(o);
    g.launch_flags = format!("seed={seed}&nosound");
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    g.view_width = o.width;
    g.view_height = o.height;
    g.scale_factor = o.scale;
    g.quality.max_pr = o.scale.min(2.0);
    g.quality.pr = g.quality.max_pr;
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let target = r.offscreen_target(w, h);
    g.boot();
    g.start_new_game();
    g.state = "playing".into();
    g.hide_overlay();
    let t0 = Instant::now();
    g.debug_tunnel(game::modes::tunnel::START, 0.0, false);
    let enter_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = Instant::now();
    g.fixed_step_dt = 1.0 / 60.0;
    g.frame(1.0 / 60.0);
    let cb = draw(&mut g, &mut r, &target, w, h);
    cb.commit();
    cb.waitUntilCompleted();
    let first_ms = t1.elapsed().as_secs_f64() * 1000.0;
    // (feet, heading, the door changed)
    let pi = std::f64::consts::PI;
    let views: [(&str, [f64; 3], f64, bool); 7] = [
        ("street", [-7.0, 7.2, 27.0], 0.0, false),
        ("plaza", [-2.6, 0.2, 14.0], 0.35, false),
        ("stairs", [-4.75, 7.2, 20.2], 0.0, false),
        ("inside", game::modes::tunnel::START, 0.0, false),
        ("deep", [-0.85, 0.2, -200.0], 0.0, false),
        ("back", [-0.85, 0.2, -200.0], pi, false),
        ("door", [-0.45, 0.2, -108.6], 0.48, true),
    ];
    let per_view = (o.bench_frames / views.len()).max(1);
    let mut rows = vec![];
    let (mut upd_all, mut gpu_all, mut calls_all, mut tris_all) = (vec![], vec![], vec![], vec![]);
    let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
    for (name, feet, yaw, changed) in views {
        g.debug_tunnel(feet, yaw, changed);
        let (mut upd, mut gpu, mut calls, mut tris) = (vec![], vec![], vec![], vec![]);
        for k in 0..per_view {
            g.player.yaw = yaw + k as f64 * 0.01;
            g.now_ms += 1000.0 / 60.0;
            let tu = Instant::now();
            g.frame(1.0 / 60.0);
            upd.push(tu.elapsed().as_secs_f64() * 1000.0);
            let cb = draw(&mut g, &mut r, &target, w, h);
            cb.commit();
            cb.waitUntilCompleted();
            gpu.push((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0);
            calls.push(r.info.calls as f64);
            tris.push(r.info.triangles as f64);
        }
        upd_all.extend(upd.iter().copied());
        gpu_all.extend(gpu.iter().copied());
        calls_all.extend(calls.iter().copied());
        tris_all.extend(tris.iter().copied());
        rows.push(serde_json::json!({
            "view": name, "frames": per_view,
            "update_p50_ms": r3(quantile(&mut upd, 0.5)), "gpu_p50_ms": r3(quantile(&mut gpu, 0.5)), "gpu_p99_ms": r3(quantile(&mut gpu, 0.99)),
            "calls_max": quantile(&mut calls, 1.0), "tris_max": quantile(&mut tris, 1.0),
        }));
    }
    g.fixed_step_dt = 0.0;
    let out = serde_json::json!({
        "seed": seed, "size": [w, h], "enter_ms": r3(enter_ms), "first_frame_ms": r3(first_ms),
        "update_p50_ms": r3(quantile(&mut upd_all, 0.5)), "update_p99_ms": r3(quantile(&mut upd_all, 0.99)),
        "gpu_p50_ms": r3(quantile(&mut gpu_all, 0.5)), "gpu_p99_ms": r3(quantile(&mut gpu_all, 0.99)),
        "calls_max": quantile(&mut calls_all, 1.0), "tris_max": quantile(&mut tris_all, 1.0),
        "views": rows,
    });
    std::fs::write(path, serde_json::to_string_pretty(&out).unwrap_or_default()).expect("write bench");
}

/// `--bench-creatures FILE`: the creatures' cost. On level 4 of the run, a
/// pack of every kind that roams the rooms (two of each) is placed round you
/// and set hunting you (god mode); then, over `bench_frames` frames while
/// you turn once on the spot, the game update on the CPU, the frame on the
/// GPU, draw calls and triangles. Written as one JSON object.
fn bench_creatures(o: &Options, path: &str) {
    let seed = o.seed.unwrap_or(4242);
    let mut g = make_game(o);
    g.launch_flags = format!("seed={seed}&nosound");
    let (w, h) = ((o.width * o.scale) as usize, (o.height * o.scale) as usize);
    g.view_width = o.width;
    g.view_height = o.height;
    g.scale_factor = o.scale;
    g.quality.max_pr = o.scale.min(2.0);
    g.quality.pr = g.quality.max_pr;
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    let target = r.offscreen_target(w, h);
    g.boot();
    g.start_new_game();
    g.state = "playing".into();
    g.hide_overlay();
    g.load_level(4);
    g.fixed_step_dt = 1.0 / 60.0;
    let placed = g.bench_pack(2);
    // a few frames to settle (pipelines compile, the notices play out)
    for _ in 0..30 {
        g.now_ms += 1000.0 / 60.0;
        g.frame(1.0 / 60.0);
        let cb = draw(&mut g, &mut r, &target, w, h);
        cb.commit();
        cb.waitUntilCompleted();
    }
    let (mut upd, mut gpu, mut calls, mut tris) = (vec![], vec![], vec![], vec![]);
    let yaw0 = g.player.yaw;
    for k in 0..o.bench_frames {
        g.player.yaw = yaw0 + k as f64 / o.bench_frames as f64 * std::f64::consts::TAU;
        g.now_ms += 1000.0 / 60.0;
        let tu = Instant::now();
        g.frame(1.0 / 60.0);
        upd.push(tu.elapsed().as_secs_f64() * 1000.0);
        let cb = draw(&mut g, &mut r, &target, w, h);
        cb.commit();
        cb.waitUntilCompleted();
        gpu.push((cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0);
        calls.push(r.info.calls as f64);
        tris.push(r.info.triangles as f64);
    }
    let r3 = |x: f64| (x * 1000.0).round() / 1000.0;
    let out = serde_json::json!({
        "seed": seed, "level": 4, "creatures": placed, "frames": o.bench_frames, "size": [w, h],
        "update_p50_ms": r3(quantile(&mut upd, 0.5)), "update_p99_ms": r3(quantile(&mut upd, 0.99)),
        "gpu_p50_ms": r3(quantile(&mut gpu, 0.5)), "gpu_p99_ms": r3(quantile(&mut gpu, 0.99)),
        "calls_max": quantile(&mut calls, 1.0), "tris_max": quantile(&mut tris, 1.0),
    });
    std::fs::write(path, out.to_string()).expect("write bench");
}

fn main() {
    // the game's canvas textures painted as they are made, so play never
    // waits on a painter (the tests and the engine's default paint them on
    // demand: `engine::texture::paint_on_demand`)
    engine::texture::set_paint_on_demand(false);
    let o = parse_args();
    // a cutscene bundle against the game's rules (`cargo xtask cutscene check`)
    if let Some(p) = &o.cutscene_check {
        let text = std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{p}: {e}"));
        let problems = game::cutscene::bundle_problems(&text);
        for q in &problems {
            eprintln!("{q}");
        }
        if !problems.is_empty() {
            std::process::exit(1);
        }
        println!("{p}: every cutscene keeps the game's rules");
        return;
    }
    // the speakers stay off (`engine::audio::device_output`): every headless
    // mode below plays its sounds to nobody; only the window turns them on
    if let Some(p) = o.bench.clone() {
        bench(&o, &p);
        return;
    }
    if let Some(p) = o.bench_creatures.clone() {
        bench_creatures(&o, &p);
        return;
    }
    if let Some(p) = o.bench_tunnel.clone() {
        bench_tunnel(&o, &p);
        return;
    }
    if let Some(p) = o.metrics.clone() {
        metrics(&o, &p);
        return;
    }
    if let Some(d) = o.dump_level.clone() {
        level_check(&o, &d);
        return;
    }
    if let Some(d) = o.tour.clone() {
        tour::tour(&o, &d);
        return;
    }
    if let Some(id) = o.cutscene.clone() {
        cutscene_shots(&o, &id);
        return;
    }
    if let Some(p) = o.screenshot.clone() {
        screenshot(&o, &p);
        return;
    }
    if let Some(p) = &o.dump_replay {
        if let Err(e) = replays::dump(p) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(p) = &o.replay_verify {
        if let Err(e) = replays::verify(p, replay_game) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(dir) = &o.record_bot {
        let levels = if o.levels.is_empty() { vec![o.level.unwrap_or(1)] } else { o.levels.clone() };
        if let Err(e) = replays::record_bot(dir, o.seed.unwrap_or(4242), &levels, o.bot_seconds, replay_game) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(p) = &o.save_from_replay {
        let out = o.save_to.clone().unwrap_or_else(|| "target/from-replay.ocsave".into());
        if let Err(e) = replays::save_from_replay(p, o.at, &out, replay_game) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    if let Some(p) = o.replay_frames.clone() {
        replay_frames(&o, &p);
        return;
    }
    if let Some(p) = &o.bench_replay {
        if let Err(e) = replays::bench(p, o.seed.unwrap_or(4242), o.bench_frames, replay_game) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }
    // a person is playing (or watching a replay): the one place the
    // speakers are turned on
    engine::audio::set_device_output(true);
    // play seeds the per-frame randomness from the clock and keeps the seed
    // (the log of play starts from it); a replay seeds it as its recording
    // says, before its game is made
    let (mut session, mut replaying, mut made, mut size) = (None, None, None, (o.width, o.height));
    if let Some(p) = &o.replay {
        let (g, viewer, note, view) = open_replay(p).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        if let Some(v) = view {
            size = (v[0], v[1]);
        }
        if !note.is_empty() {
            println!("{note}");
        }
        println!(
            "replaying {p}: {}; Space pauses, ← → move 10 s, − + the speed, Enter plays on, ↑ ↓ mark tension rising / falling, Escape stops",
            game::replay::viewer::clock(viewer.bar().total)
        );
        made = Some(g);
        replaying = Some(Replaying::new(viewer, note, format!("{p}.trace.json"), false, false));
    } else {
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
        game::base::rng::seed_native(seed);
        if let Some(p) = &o.record {
            println!("recording this session to {p} (on this machine only)");
        }
        session = Some((seed, o.record.clone()));
        // what a recording will keep of this build, worked out off the frame
        replays::warm();
    }
    // `--from-save`: the save opened as a replay, control taken at its place
    if let Some(p) = o.from_save.as_ref().filter(|_| replaying.is_none()) {
        let (g, viewer, note, view) = open_replay(p).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
        if let Some(v) = view {
            size = (v[0], v[1]);
        }
        println!("playing on from {p}");
        made = Some(g);
        session = None;
        replaying = Some(Replaying::new(viewer, note, String::new(), false, true));
    }
    // play's save: read before the boot (the title offers Continue from it),
    // written as play makes them; a playtest's (`--record`) and a tool's run
    // from a save keep theirs in memory unless `--save` names one
    let save_slot = (o.record.is_none() && o.replay.is_none() && (o.from_save.is_none() || o.save.is_some()))
        .then(|| replays::save_slot(&save_path(), o.save.as_deref().unwrap_or("default")));
    let mut g = made.unwrap_or_else(|| make_game(&o));
    if replaying.is_none() {
        g.saved = save_slot.as_deref().and_then(replays::read_save);
        g.build_stamp = replays::build();
    }
    run(
        AppConfig { title: "The Backrooms".into(), width: size.0, height: size.1, fullscreen: o.fullscreen },
        App {
            g,
            cursor: (0.0, 0.0),
            last_hit: String::new(),
            log: None,
            session,
            recording: None,
            writer: replays::Writer::new(),
            copied: std::time::Instant::now(),
            disk: Default::default(),
            disk_stopped: None,
            replaying,
            quant: game::replay::Quantizer::default(),
            frames: 0,
            meta: false,
            home_slot: save_slot.clone(),
            save_slot,
            opts: o,
        },
    );
}
