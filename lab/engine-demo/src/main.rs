//! The Backrooms engine demo: renders the four sets of the neutral gfx layer
//! offscreen (stills only, no window) and writes PNGs, a contact sheet and a
//! manifest into an untracked output folder.
//!
//! Usage: engine-demo [--out DIR] [--set all|lobby|facility|materials|gallery]
//!                    [--seed N] [--width W] [--height H] [--time T]
//!                    [--list] [--no-contact-sheet]

mod meshes;
mod rng;
mod sets;
mod textures;

use engine::gfx::{ImageRgba, Renderer};
use engine::png::write_rgba;
use sets::{SET_LIST, SHOT_LIST, SetScene};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

struct Options {
    out: PathBuf,
    set: String,
    seed: u64,
    width: u32,
    height: u32,
    time: f32,
    list: bool,
    contact_sheet: bool,
}

impl Options {
    fn default_out() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/scratch/engine-demo")
    }

    fn parse() -> Result<Options, String> {
        let mut o = Options {
            out: Options::default_out(),
            set: "all".to_string(),
            seed: 4242,
            width: 1600,
            height: 900,
            time: 2.0,
            list: false,
            contact_sheet: true,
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
                "--set" => o.set = value()?,
                "--seed" => o.seed = value()?.parse().map_err(|_| "--seed must be an unsigned integer".to_string())?,
                "--width" => o.width = value()?.parse().map_err(|_| "--width must be a positive integer".to_string())?,
                "--height" => o.height = value()?.parse().map_err(|_| "--height must be a positive integer".to_string())?,
                "--time" => o.time = value()?.parse().map_err(|_| "--time must be a number".to_string())?,
                "--list" => o.list = true,
                "--no-contact-sheet" => o.contact_sheet = false,
                "--help" | "-h" => {
                    println!(
                        "usage: engine-demo [--out DIR] [--set all|lobby|facility|materials|gallery] [--seed N] [--width W] [--height H] [--time T] [--list] [--no-contact-sheet]"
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
        if !matches!(o.set.as_str(), "all" | "lobby" | "facility" | "materials" | "gallery") {
            return Err(format!("unknown set {} (all, lobby, facility, materials, gallery)", o.set));
        }
        Ok(o)
    }
}

struct Rendered {
    name: String,
    set: String,
    note: String,
    image: ImageRgba,
    stats_line: String,
}

fn main() {
    let opts = match Options::parse() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("engine-demo: {e}");
            std::process::exit(2);
        }
    };
    if opts.list {
        for (set, desc) in SET_LIST {
            println!("{set}: {desc}");
            for (s, shot) in SHOT_LIST {
                if s == set {
                    println!("  {shot}");
                }
            }
        }
        return;
    }
    if let Err(e) = run(&opts) {
        eprintln!("engine-demo: {e}");
        std::process::exit(1);
    }
}

fn run(opts: &Options) -> Result<(), String> {
    let t0 = Instant::now();
    let mut surfaces = textures::Surfaces::new();
    let mut props = meshes::Props::new();
    let all_sets = sets::build_all(&mut surfaces, &mut props, opts.seed);
    let selected: Vec<SetScene> = all_sets.into_iter().filter(|s| opts.set == "all" || s.name == opts.set).collect();
    let mut renderer = Renderer::new().map_err(|e| format!("no graphics backend: {e:?}"))?;
    let target = renderer.create_target(opts.width, opts.height).map_err(|e| format!("{e:?}"))?;
    println!(
        "engine-demo: backend={} size={}x{} seed={} time={} target={} built_sets={} in {:.1}s",
        renderer.backend_name(),
        opts.width,
        opts.height,
        opts.seed,
        opts.time,
        target.0,
        selected.len(),
        t0.elapsed().as_secs_f64()
    );
    fs::create_dir_all(&opts.out).map_err(|e| format!("cannot create {}: {e}", opts.out.display()))?;

    let mut rendered: Vec<Rendered> = Vec::new();
    for set_scene in &selected {
        for shot in &set_scene.shots {
            let mut settings = shot.settings.clone();
            // one fixed time for every shot unless --time was given
            if (opts.time - 2.0).abs() > f32::EPSILON {
                settings.time = opts.time;
            }
            let stats =
                renderer.render(&set_scene.scene, &shot.camera, &settings, target).map_err(|e| format!("render {}: {e:?}", shot.name))?;
            let image = renderer.read_target(target).map_err(|e| format!("read {}: {e:?}", shot.name))?;
            let path = opts.out.join(format!("{}.png", shot.name));
            write_rgba(&path.to_string_lossy(), image.width, image.height, &image.data)
                .map_err(|e| format!("write {}: {e}", path.display()))?;
            let stats_line = format!(
                "draws={} tris={} lights={} shadow_maps={} particles={} passes={} frame_ms={:.2}",
                stats.draw_calls, stats.triangles, stats.lights, stats.shadow_maps, stats.particles, stats.passes, stats.frame_ms
            );
            println!("  {:16} {:9} {}  {}", shot.name, set_scene.name, stats_line, shot.note);
            rendered.push(Rendered {
                name: shot.name.to_string(),
                set: set_scene.name.to_string(),
                note: shot.note.to_string(),
                image,
                stats_line,
            });
        }
    }

    if opts.contact_sheet && !rendered.is_empty() {
        let sheet = contact_sheet(&rendered, 2, 640, 360, 12);
        let path = opts.out.join("contact_sheet.png");
        write_rgba(&path.to_string_lossy(), sheet.width, sheet.height, &sheet.data)
            .map_err(|e| format!("write {}: {e}", path.display()))?;
        println!("contact sheet: {} ({}x{})", path.display(), sheet.width, sheet.height);
    }

    let manifest = build_manifest(opts, &renderer, &rendered);
    let manifest_path = opts.out.join("manifest.txt");
    fs::write(&manifest_path, manifest).map_err(|e| format!("write {}: {e}", manifest_path.display()))?;
    println!("out: {}  ({} image(s), {:.1}s total)", opts.out.display(), rendered.len(), t0.elapsed().as_secs_f64());
    Ok(())
}

fn build_manifest(opts: &Options, renderer: &Renderer, rendered: &[Rendered]) -> String {
    let mut s = String::new();
    s.push_str("# The Backrooms engine demo — render manifest\n");
    s.push_str(&format!("backend: {}\n", renderer.backend_name()));
    s.push_str(&format!("resolution: {}x{}\n", opts.width, opts.height));
    s.push_str(&format!("seed: {}\n", opts.seed));
    s.push_str(&format!("set: {}\n", opts.set));
    s.push_str("features: deferred PBR (GGX + Lambert, hemisphere ambient, analytic env), up to 4 spot shadow maps (3x3 PCF), SSAO + bilateral blur, tile light culling, SSR, stateless compute particles (dust, embers, steam, sparks), volumetric fog raymarch with shadow shafts, bloom, ACES tonemap, vignette, contrast/saturation/temperature\n");
    s.push_str("sources: game prop part meshes (prop_meshes.bin) and photographed surfaces (crates/game/assets/textures/*.jpg) with derived normal and ORM maps\n");
    s.push_str("\nshots:\n");
    for (i, r) in rendered.iter().enumerate() {
        s.push_str(&format!("{}. {} [{}]\n   {}\n   {}.png — {}\n", i + 1, r.name, r.set, r.stats_line, r.name, r.note));
    }
    s.push_str("\ngallery seed variation: locker count/colours, ceiling panel jitter, box layout, central spot placement and the accent light colour (amber / teal / magenta) all come from the seed; the same seed reproduces the same pixels.\n");
    s
}

/// Compose the rendered images into a contact sheet: fixed-size cells, each
/// image letterboxed into its cell with a 2x2 box downsample.
fn contact_sheet(shots: &[Rendered], cols: usize, cell_w: u32, cell_h: u32, pad: u32) -> ImageRgba {
    let n = shots.len();
    let cols = cols.max(1).min(n);
    let rows = n.div_ceil(cols);
    let sheet_w = pad + cols as u32 * (cell_w + pad);
    let sheet_h = pad + rows as u32 * (cell_h + pad);
    let mut data = vec![0u8; (sheet_w * sheet_h * 4) as usize];
    for px in data.as_chunks_mut::<4>().0 {
        px[0] = 13;
        px[1] = 14;
        px[2] = 17;
        px[3] = 255;
    }
    for (i, shot) in shots.iter().enumerate() {
        let cx = pad + (i % cols) as u32 * (cell_w + pad);
        let cy = pad + (i / cols) as u32 * (cell_h + pad);
        let img = &shot.image;
        // fit preserving aspect ratio
        let scale = (cell_w as f32 / img.width as f32).min(cell_h as f32 / img.height as f32);
        let dw = ((img.width as f32 * scale).round() as u32).clamp(1, cell_w);
        let dh = ((img.height as f32 * scale).round() as u32).clamp(1, cell_h);
        let ox = cx + (cell_w - dw) / 2;
        let oy = cy + (cell_h - dh) / 2;
        for y in 0..dh {
            for x in 0..dw {
                let sx = ((x as f32 + 0.5) / dw as f32 * img.width as f32).clamp(0.5, img.width as f32 - 0.5) as i32;
                let sy = ((y as f32 + 0.5) / dh as f32 * img.height as f32).clamp(0.5, img.height as f32 - 0.5) as i32;
                let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
                for (dy, dx) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
                    let px = (sx + dx).clamp(0, img.width as i32 - 1) as u32;
                    let py = (sy + dy).clamp(0, img.height as i32 - 1) as u32;
                    let o = ((py * img.width + px) * 4) as usize;
                    r += img.data[o] as u32;
                    g += img.data[o + 1] as u32;
                    b += img.data[o + 2] as u32;
                }
                let o = (((oy + y) * sheet_w + (ox + x)) * 4) as usize;
                data[o] = (r / 4) as u8;
                data[o + 1] = (g / 4) as u8;
                data[o + 2] = (b / 4) as u8;
                data[o + 3] = 255;
            }
        }
    }
    ImageRgba { width: sheet_w, height: sheet_h, data }
}
