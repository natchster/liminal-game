//! The Poolrooms, a set of The Backrooms apart from the game (`lab/README.md`,
//! made by the `make-set` skill): a bath hall of white tile and water on the
//! engine's gfx layer, built by `set.rs` from painted surfaces (`tile.rs`) and
//! the game's prop parts, and walked in `window.rs`.
//!
//! Usage: poolrooms                        # the window: walk it (keys: window.rs)
//!        poolrooms --shots [options]      # the shots: PNGs, a contact sheet, a manifest
//!        poolrooms --walk [options]       # headless: a frame every --every seconds along the scripted walk
//!        poolrooms --list                 # the shots
//!        poolrooms --tiles                # the painted maps themselves (tile, waterline, water), to look at
//!   --out DIR     where the pictures go (default target/scratch/poolrooms/)
//!   --out DIR     where the pictures go (default target/scratch/poolrooms/)
//!   --seed N      the set's seed (default 4242); the same seed and time give the same pixels
//!   --time T      the moment the stills show (default 2.0)
//!   --width W --height H   of a still (default 1600x900)

mod set;
mod tile;
mod window;

use engine::gfx::frame::FrameStyle;
use engine::gfx::{ImageRgba, Renderer};
use engine::png::write_rgba;
use engine_demo::sheet::contact_sheet;
use set::{BASIN_SPEC, COPING_SPEC, DECK_SPEC, SHOTS, WALL_SPEC, WATER_Y};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

struct Options {
    out: PathBuf,
    seed: u64,
    width: u32,
    height: u32,
    time: f32,
    every: f64,
    mode: Mode,
    /// render the stills through the legacy pipeline (the game's) instead of
    /// the deferred PBR one: the water pass of each, side by side
    legacy: bool,
    /// write the room probe (the place as lit from the hall's heart, as a
    /// lat-long map) to this PNG, to look at what the glossy surfaces mirror
    probe_out: Option<PathBuf>,
    /// fixed-pattern supersample of the stills (1 off, 2: each final pixel
    /// the linear average of a 2x2 block of the rendered frame)
    ss: u32,
}

#[derive(PartialEq)]
enum Mode {
    Window,
    Shots,
    Walk,
    List,
    Tiles,
}

fn parse() -> Result<Options, String> {
    let mut o = Options {
        out: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/scratch/poolrooms"),
        seed: 4242,
        width: 1600,
        height: 900,
        time: 2.0,
        every: 0.5,
        mode: Mode::Window,
        legacy: false,
        probe_out: None,
        ss: 2,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = || -> Result<String, String> {
            i += 1;
            args.get(i).cloned().ok_or_else(|| format!("{arg} needs a value"))
        };
        match arg {
            "--out" => o.out = PathBuf::from(value()?),
            "--seed" => o.seed = value()?.parse().map_err(|_| "--seed must be an unsigned integer".to_string())?,
            "--width" => o.width = value()?.parse().map_err(|_| "--width must be a positive integer".to_string())?,
            "--height" => o.height = value()?.parse().map_err(|_| "--height must be a positive integer".to_string())?,
            "--time" => o.time = value()?.parse().map_err(|_| "--time must be a number".to_string())?,
            "--every" => o.every = value()?.parse().map_err(|_| "--every must be a number".to_string())?,
            "--shots" => o.mode = Mode::Shots,
            "--walk" => o.mode = Mode::Walk,
            "--list" => o.mode = Mode::List,
            "--tiles" => o.mode = Mode::Tiles,
            "--legacy" => o.legacy = true,
            "--probe-out" => o.probe_out = Some(PathBuf::from(value()?)),
            "--ss" => o.ss = value()?.parse().map_err(|_| "--ss must be 1, 2 or 4".to_string())?,
            "--help" | "-h" => {
                println!(
                    "{}",
                    include_str!("main.rs").lines().take_while(|l| l.starts_with("//!")).map(|l| &l[3..]).collect::<Vec<_>>().join("\n")
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown option {other} (try --help)")),
        }
        i += 1;
    }
    if o.width == 0 || o.height == 0 || o.width > 8192 || o.height > 8192 {
        return Err(format!("invalid size {}x{}", o.width, o.height));
    }
    Ok(o)
}

fn main() {
    let opts = match parse() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("poolrooms: {e}");
            std::process::exit(2);
        }
    };
    if opts.mode == Mode::List {
        for shot in SHOTS {
            println!("{}: {}", shot.name, shot.note);
        }
        return;
    }
    if let Err(e) = match opts.mode {
        Mode::Shots => shots(&opts),
        Mode::Tiles => tiles(&opts),
        Mode::Walk => walk(&opts),
        Mode::Window | Mode::List => {
            window::run(set::build(opts.seed), opts.out);
            Ok(())
        }
    } {
        eprintln!("poolrooms: {e}");
        std::process::exit(1);
    }
}

fn renderer() -> Result<Renderer, String> {
    Renderer::new().map_err(|e| format!("no graphics backend: {e:?}"))
}

/// The shots: each a PNG, then the contact sheet and the manifest.
fn shots(opts: &Options) -> Result<(), String> {
    let t0 = Instant::now();
    let mut set = set::build(opts.seed);
    if opts.legacy {
        set.settings.style = FrameStyle::Legacy;
    }
    let mut renderer = renderer()?;
    if !opts.legacy {
        let t = Instant::now();
        set.bake_probe(&mut renderer)?;
        println!("probe: baked in {:.2} s", t.elapsed().as_secs_f64());
        if let Some(path) = &opts.probe_out {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("probe: {e}"))?;
            }
            let (t, scale) = set.settings.probe.as_ref().ok_or("no probe")?;
            let img = ImageRgba { width: t.width, height: t.height, data: t.data.clone() };
            let _ = scale;
            write_rgba(&path.to_string_lossy(), t.width, t.height, &img.data).map_err(|e| format!("probe: {e}"))?;
            println!("probe: written to {}", path.display());
        }
    }
    let ss = opts.ss.clamp(1, 4);
    let target = renderer.create_target(opts.width * ss, opts.height * ss).map_err(|e| format!("{e:?}"))?;
    println!(
        "poolrooms: backend={} size={}x{} seed={} time={} built in {:.1}s",
        renderer.backend_name(),
        opts.width,
        opts.height,
        opts.seed,
        opts.time,
        t0.elapsed().as_secs_f64()
    );
    fs::create_dir_all(&opts.out).map_err(|e| format!("cannot create {}: {e}", opts.out.display()))?;
    set.animate(opts.time);
    let mut images: Vec<ImageRgba> = Vec::new();
    let mut manifest = String::from("# The Poolrooms — render manifest\n");
    manifest.push_str(&format!(
        "backend: {}\nresolution: {}x{}  (supersample {}x, linear-average resolve)\nseed: {}\ntime: {}\n",
        renderer.backend_name(),
        opts.width,
        opts.height,
        ss,
        opts.seed,
        opts.time
    ));
    manifest.push_str("set: a bath hall of white glazed tile (painted: tile.rs), a basin of turquoise water with a stair and a ladder, six columns, three skylights, an exit door under a fluorescent tube, a dark corridor; the game's prop parts: exit door, trash can, mop bucket, wet floor sign, floor drains, handrail (the ladder), rubber duck\n");
    manifest.push_str("\nshots:\n");
    for shot in SHOTS {
        let stats =
            renderer.render(&set.scene, &set::camera(&shot), &set.settings, target).map_err(|e| format!("render {}: {e:?}", shot.name))?;
        let image = renderer.read_target(target).map_err(|e| format!("read {}: {e:?}", shot.name))?.box_downsample(ss);
        let path = opts.out.join(format!("{}.png", shot.name));
        write_rgba(&path.to_string_lossy(), image.width, image.height, &image.data)
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        let line = format!(
            "draws={} tris={} lights={} shadow_maps={} particles={} passes={} frame_ms={:.2}",
            stats.draw_calls, stats.triangles, stats.lights, stats.shadow_maps, stats.particles, stats.passes, stats.frame_ms
        );
        println!("  {:14} {}  {}", shot.name, line, shot.note);
        manifest.push_str(&format!("{}. {} — {}\n   {}\n   {}.png\n", images.len() + 1, shot.name, shot.note, line, shot.name));
        images.push(image);
    }
    let sheet = contact_sheet(&images, 2, 640, 360, 12);
    let path = opts.out.join("contact_sheet.png");
    write_rgba(&path.to_string_lossy(), sheet.width, sheet.height, &sheet.data).map_err(|e| format!("write {}: {e}", path.display()))?;
    manifest.push_str("\nwhat moves with time: the water's ripples (a material a phase), the duck's bob, the tube's flicker, dust and haze (particles). The same seed and time give the same pixels.\n");
    let manifest_path = opts.out.join("manifest.txt");
    fs::write(&manifest_path, manifest).map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    println!("contact sheet: {} ({}x{})", path.display(), sheet.width, sheet.height);
    println!("out: {}  ({} image(s), {:.1}s total)", opts.out.display(), images.len(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// The headless walk: the scripted path, a frame every `every` seconds, a sheet.
fn walk(opts: &Options) -> Result<(), String> {
    let t0 = Instant::now();
    let mut set = set::build(opts.seed);
    let mut renderer = renderer()?;
    set.bake_probe(&mut renderer)?;
    fs::create_dir_all(&opts.out).map_err(|e| format!("cannot create {}: {e}", opts.out.display()))?;
    println!("poolrooms: the walk, a frame every {} s at {}x{}", opts.every, opts.width, opts.height);
    let (names, frames) = window::walk_path(&mut set, &mut renderer, opts.width, opts.height, opts.every, &opts.out)?;
    let sheet = contact_sheet(&frames, 4, 400, 225, 10);
    let sheet_path = opts.out.join("walk_sheet.png");
    write_rgba(&sheet_path.to_string_lossy(), sheet.width, sheet.height, &sheet.data)
        .map_err(|e| format!("write {}: {e}", sheet_path.display()))?;
    println!("walk sheet: {}  ({} frames, {:.1}s)", sheet_path.display(), names.len(), t0.elapsed().as_secs_f64());
    Ok(())
}

/// The painted maps as they are, before a scene reads them: each surface's
/// base colour, normal and ORM, a web of the water's light, and a sheet of
/// the base maps — the way to see whether a layer landed where it should.
fn tiles(opts: &Options) -> Result<(), String> {
    use engine_demo::textures::Surface;
    use tile::{TileSpec, caustics, tile, water_body, waterline};
    let seed = opts.seed;
    let maps: Vec<(&str, Surface)> = vec![
        ("wall", tile(WALL_SPEC, seed)),
        ("deck", tile(DECK_SPEC, seed ^ 0xdec0)),
        ("coping", tile(COPING_SPEC, seed ^ 0xc0de)),
        ("basin_line", waterline(BASIN_SPEC, seed ^ 0xba51, WATER_Y, crate::set::BASIN, false)),
        ("column_line", waterline(BASIN_SPEC, seed ^ 0xba51, WATER_Y, set::BASIN + 0.15, true)),
        ("riser_line", waterline(WALL_SPEC, seed, WATER_Y, -0.3, false)),
        ("water", water_body(seed)),
    ];
    let dir = opts.out.join("tiles");
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let mut bases: Vec<ImageRgba> = Vec::new();
    for (name, surf) in &maps {
        for (kind, tex) in [("base", &surf.base), ("normal", &surf.normal), ("orm", &surf.orm)] {
            let path = dir.join(format!("{name}_{kind}.png"));
            write_rgba(&path.to_string_lossy(), tex.width, tex.height, &tex.data).map_err(|e| format!("write {}: {e}", path.display()))?;
        }
        bases.push(ImageRgba { width: surf.base.width, height: surf.base.height, data: surf.base.data.clone() });
    }
    let web = caustics(0, seed);
    let path = dir.join("water_web_0.png");
    write_rgba(&path.to_string_lossy(), web.width, web.height, &web.data).map_err(|e| format!("write {}: {e}", path.display()))?;
    bases.push(ImageRgba { width: web.width, height: web.height, data: web.data.clone() });
    let sheet = contact_sheet(&bases, 4, 320, 320, 8);
    let sheet_path = opts.out.join("tiles_sheet.png");
    write_rgba(&sheet_path.to_string_lossy(), sheet.width, sheet.height, &sheet.data)
        .map_err(|e| format!("write {}: {e}", sheet_path.display()))?;
    println!("tiles: {} ({} maps), sheet: {}", dir.display(), maps.len() * 3 + 1, sheet_path.display());
    let _ = TileSpec { ..WALL_SPEC };
    Ok(())
}
