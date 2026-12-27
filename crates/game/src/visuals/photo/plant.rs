//! The facility's runs: a plant's galvanised duct face and its cable tray's
//! expanded-metal floor (`world::plant_runs`), the Electrical Station's grey
//! enamel boxes (`world::station_runs`), each a CC0 photograph under the old
//! canvases' marks, decoded once a thread. Built by
//! `assets/src/textures/build.py` (`crates/game/assets/manifest/`).
use super::*;

/// A hall run's galvanised duct face, 1024 x 256, clamped: an ambientCG
/// material (Metal037) under the old painter's clouds, white rust streaks,
/// slip joints and corners
static PLANT_GALV: &[u8] = texture!("plant_galv.jpg");

/// The same face gone to decay: rust come through at the joints and corners,
/// stains running from the joints
static PLANT_GALV_RUST: &[u8] = texture!("plant_galv_rust.jpg");

/// The cable tray's expanded-metal strands, 1024 x 256, clamped: an ambientCG
/// material (Metal039) under the engine's diamond lattice and dust
static PLANT_MESH: &[u8] = texture!("plant_mesh.jpg");

/// The Electrical Station's grey enamel boxes, 256 x 256, clamped: an
/// ambientCG material (Metal031) under the old painter's mottling, dust and
/// darker edges
static STATION_ENAMEL: &[u8] = texture!("station_enamel.jpg");

/// The same enamel gone to decay: chipped at the edges and corners, rust runs
/// down from the top
static STATION_ENAMEL_WORN: &[u8] = texture!("station_enamel_worn.jpg");

/// A hall run's galvanised duct face (`world::plant_runs`), clamped; `rust`:
/// the hall gone to decay (rust through at the slip joints and corners)
pub fn plant_galv_tex(rust: bool) -> Tex {
    if rust { shared_tex(PLANT_GALV_RUST, "plant_galv_rust.jpg", false) } else { shared_tex(PLANT_GALV, "plant_galv.jpg", false) }
}

/// The Electrical Station's grey enamel boxes (`world::station_runs`),
/// clamped; `worn`: the station gone to decay (chipped edges, rust runs)
pub fn station_enamel_tex(worn: bool) -> Tex {
    if worn {
        shared_tex(STATION_ENAMEL_WORN, "station_enamel_worn.jpg", false)
    } else {
        shared_tex(STATION_ENAMEL, "station_enamel.jpg", false)
    }
}

/// The cable tray's floor of expanded metal (`world::plant_runs`): the
/// photograph `plant_mesh.jpg` under the old canvas's diamonds (about 50 by
/// 25 mm: 3.05 m along, 0.6 m across) cut out of it and the dust and rust it
/// marked on the strands; `rust`: none in a hall left empty. Clamped,
/// anisotropy 4; its alpha is the lattice's, its colour the photograph's.
pub fn plant_mesh_tex(rust: bool) -> Tex {
    use crate::base::rng::SplitMix64;
    use engine::canvas::Canvas;
    let photo = Canvas::from_jpeg(PLANT_MESH).expect("assets/textures/plant_mesh.jpg does not decode");
    let (w, h) = (photo.width(), photo.height());
    // the lattice: strands opaque, diamonds cut out (its alpha is the mask)
    let mut mask = Canvas::new(w as u32, h as u32);
    let (dx, dz) = (w * 0.05 / 3.05, h * 0.025 / 0.6);
    mask.set_stroke_style("rgba(255,255,255,1)");
    mask.set_line_width(1.4);
    let rows = (h / dz).ceil() as i32 + 1;
    let cols = (w / dx).ceil() as i32 + 1;
    for j in -1..rows {
        for i in -1..cols {
            let cx = i as f64 * dx + if j % 2 == 0 { 0.0 } else { dx / 2.0 };
            let cy = j as f64 * dz / 2.0;
            mask.begin_path();
            mask.move_to(cx - dx / 2.0, cy);
            mask.line_to(cx, cy - dz / 2.0);
            mask.line_to(cx + dx / 2.0, cy);
            mask.line_to(cx, cy + dz / 2.0);
            mask.close_path();
            mask.stroke();
        }
    }
    // dust and rust on the strands, here and there (the old painter's marks)
    let mut specks = Canvas::new(w as u32, h as u32);
    let mut sm = SplitMix64::new(0x3E5A, 0xD1A3);
    for _ in 0..200 {
        let (x, y) = (sm.next() * w, sm.next() * h);
        specks.set_fill_style(if !rust || sm.next() < 0.7 { "rgba(96,94,88,1)" } else { "rgba(88,58,38,1)" });
        specks.fill_rect(x, y, 1.0 + sm.next() * 2.0, 1.0);
    }
    let (mp, sp, pp) = (mask.pixels(), specks.pixels(), photo.pixels());
    let mut out = vec![0u8; pp.len()];
    for i in 0..(w as usize * h as usize) {
        let o = i * 4;
        let la = mp[o + 3] as f64 / 255.0;
        let sa = sp[o + 3] as f64 / 255.0;
        let a = sa + la * (1.0 - sa);
        if a <= 0.0 {
            continue;
        }
        for k in 0..3 {
            let base = pp[o + k] as f64 * la * (1.0 - sa);
            let top = sp[o + k] as f64 * sa;
            out[o + k] = ((base + top) / a).round().clamp(0.0, 255.0) as u8;
        }
        out[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    let t = Tex::from_image(engine::texture::Image::new_rgba(w as u32, h as u32, out));
    {
        let mut tt = t.t();
        tt.color_space = ColorSpace::Srgb;
        tt.anisotropy = 4;
    }
    t
}
