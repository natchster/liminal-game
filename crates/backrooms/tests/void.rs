//! The Building's void (I8, `docs/plan/MEGASTRUCTURE.md`): what lies past the
//! walks is never a flat grey lighter than the stone beside it. The clear
//! colour is the Building's own dark haze as the frame draws a fog (the
//! frame's black), whatever lamp you stand under; the far plane reaches the
//! end of what is drawn, so nothing visible is cut to it; six sheets of haze
//! lie between the self-assembly's fog and the fog's floor.
//!
//!   cargo test --release -p backrooms --test void -- --nocapture   # the table of views over the void
mod common;

use std::process::Command;

use engine::math::{Color, Vec3, linear_to_srgb};
use engine::scene::Obj;
use game::Game;
use game::debug::sight::BACKGROUND_DIFF;
use game::debug::tour::{TourOpts, View};
use game::level::building::VOID_DEPTH;
use game::prelude::EYE;
use game::visuals::lighting::{BLD_FAR_MAX, bld_fog_dark, bld_fog_lit, fog_drawn_as_clear};
use game::world::building::{VOID_HAZE_OPACITY, VOID_HAZE_SHEETS};

/// The Building's three floors (one seed, as the goldens), and a floor of
/// the rooms, whose clear colour is left as it was
const FLOORS: [(u32, i32); 4] = [(4242, 1), (4242, 2), (4242, 3), (4242, 5)];

fn floor(seed: u32, level: i32) -> Game {
    game::base::rng::seed_native((u64::from(seed) << 8) | level as u64);
    let mut g = common::new_game();
    g.run_seed = seed;
    g.init_level(level);
    g.state = "playing".into();
    g
}

fn close(a: &Color, b: &Color) -> bool {
    (a.r - b.r).abs() < 1e-12 && (a.g - b.g).abs() < 1e-12 && (a.b - b.b).abs() < 1e-12
}

/// What the frame draws of a clear colour (written encoded, `render.rs`) and
/// of a fog (mixed into the frame after the encode: its linear value,
/// `crates/engine/src/gfx/metal/shaders/legacy.metal`), 0–255
fn drawn_clear(c: &Color) -> [f64; 3] {
    [linear_to_srgb(c.r) * 255.0, linear_to_srgb(c.g) * 255.0, linear_to_srgb(c.b) * 255.0]
}
fn drawn_fog(c: &Color) -> [f64; 3] {
    [c.r * 255.0, c.g * 255.0, c.b * 255.0]
}

#[test]
fn the_clear_colour_is_the_dark_haze_as_drawn_at_every_stand() {
    let want = fog_drawn_as_clear(bld_fog_dark());
    let (clear, dark, lit) = (drawn_clear(&want), drawn_fog(&bld_fog_dark()), drawn_fog(&bld_fog_lit()));
    println!("the clear colour as drawn: {clear:?}; the haze as drawn: {dark:?} unlit to {lit:?} lit");
    // the frame's black, and never lighter than the haze at any light
    for c in 0..3 {
        assert!(clear[c] <= 1.5, "the clear colour is not the frame's black: {clear:?}");
        for k in 0..=20 {
            let haze = dark[c] + (lit[c] - dark[c]) * f64::from(k) / 20.0;
            assert!(clear[c] <= haze + 1e-9, "the clear colour is lighter than the haze at {k}/20: {clear:?} against {haze}");
        }
    }
    for &(seed, level) in &FLOORS {
        let mut g = floor(seed, level);
        let stands = g.tour_stands(None);
        assert!(stands.len() > 40, "L{level}: only {} stands", stands.len());
        for s in &stands {
            // standing at the edge, looking out over it
            g.player.pos = Vec3::new(s.x, s.floor + EYE, s.z);
            g.player.yaw = s.yaw;
            g.player.pitch = 0.0;
            g.camera.position().set(s.x, s.floor + EYE, s.z);
            g.camera.rotation().x = 0.0;
            g.camera.rotation().y = s.yaw;
            g.camera.rotation().z = 0.0;
            g.update_ambience();
            g.sync_far_to_fog();
            assert!(!g.in_assembly_fog(), "L{level}: the fog is not up at a stand");
            if level > 3 {
                // the rooms: the fog where the long views end, as it was
                assert!(!close(&g.background, &fog_drawn_as_clear(g.fog_color)), "L{level}: the rooms' clear colour changed");
                continue;
            }
            assert!(close(&g.background, &want), "L{level}: the clear colour at {s:?} is {:?}", drawn_clear(&g.background));
            assert!((g.camera.camera().far - BLD_FAR_MAX).abs() < 1e-9, "L{level}: the far plane at {s:?} is {}", g.camera.camera().far);
        }
    }
}

#[test]
fn in_the_assemblys_fog_the_clear_colour_is_that_fog_as_drawn() {
    let mut g = floor(4242, 1);
    g.debug_screen("fog-in");
    for _ in 0..3 {
        g.frame(1.0 / 60.0);
    }
    assert!(g.in_assembly_fog(), "the eye is in the fog at its crest");
    let violet = Color::hex(0x2a1a30);
    assert!(close(&g.background, &fog_drawn_as_clear(violet)), "the clear colour in the fog is {:?}", drawn_clear(&g.background));
    // that fog closes in fourteen metres: the far plane is its own
    let far = g.camera.camera().far;
    assert!(far < 30.0, "the far plane in the fog is {far}");
}

#[test]
fn the_voids_haze_lies_between_the_assemblys_fog_and_the_fogs_floor() {
    for &(seed, level) in &FLOORS[..3] {
        let g = floor(seed, level);
        g.world.update_matrix_world(true);
        let mut sheets: Vec<Obj> = vec![];
        g.world.traverse(&mut |o: &Obj| {
            if o.is_mesh() && o.name() == "void-haze" {
                sheets.push(o.clone());
            }
        });
        assert_eq!(sheets.len(), VOID_HAZE_SHEETS, "L{level}: the void's haze sheets");
        let low = g.ground.iter().filter(|gr| gr.walkable()).map(|gr| gr.h0.min(gr.h1) as f64).fold(f64::INFINITY, f64::min);
        let (top, bottom) = (low - 32.0, VOID_DEPTH as f64 + 6.0);
        // (y, opacity), the highest first
        let mut ys: Vec<(f64, f64)> = sheets
            .iter()
            .map(|s| {
                let m = s.mat();
                let o = m.r().opacity;
                (s.matrix_world().e[13], o)
            })
            .collect();
        ys.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (k, (y, opacity)) in ys.iter().enumerate() {
            let want = top + (bottom - top) * k as f64 / (VOID_HAZE_SHEETS - 1) as f64;
            assert!((y - want).abs() < 1e-6, "L{level}: sheet {k} at {y}, not {want}");
            assert!((opacity - VOID_HAZE_OPACITY[k]).abs() < 1e-9, "L{level}: sheet {k}'s opacity is {opacity}");
        }
        // under the self-assembly's lowest layer (31.6 m below the lowest
        // walk) and over the fog's floor
        assert!(ys[0].0 < low - 31.6, "L{level}: the first sheet at {} is not under the fog's layers", ys[0].0);
        assert!(ys[VOID_HAZE_SHEETS - 1].0 > VOID_DEPTH as f64 + 0.5, "L{level}: the last sheet is under the fog's floor");
        // each sheet thinner than the one above it: the first is a faint veil
        for k in 1..VOID_HAZE_SHEETS {
            assert!(ys[k].1 > ys[k - 1].1, "L{level}: sheet {k} is not thinner than the one above it");
        }
        for s in &sheets {
            assert!(s.visible(), "L{level}: a sheet is not drawn");
            assert!(s.user().gameplay, "L{level}: a sheet is not part of the level");
            let m = s.mat();
            let r = m.r();
            assert!(r.transparent && !r.depth_write, "L{level}: a sheet is not a veil");
        }
        println!(
            "L{level}: the void's haze from {:.1} m to {:.1} m (the lowest walk at {low:.1}), opacities {:?}",
            ys[0].0,
            ys[VOID_HAZE_SHEETS - 1].0,
            ys.iter().map(|s| s.1).collect::<Vec<_>>()
        );
    }
}

/// A PNG as the engine writes it, three bytes a pixel
fn read_png(path: &str) -> (usize, usize, Vec<u8>) {
    let f = std::fs::File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut r = png::Decoder::new(std::io::BufReader::new(f)).read_info().unwrap_or_else(|e| panic!("{path}: {e}"));
    let mut buf = vec![0u8; r.output_buffer_size().expect("the frame's size")];
    let info = r.next_frame(&mut buf).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "{path}");
    let ch = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => panic!("{path}: {other:?}"),
    };
    let px = buf[..info.buffer_size()].chunks(ch).flat_map(|p| p[..3].iter().copied()).collect();
    (info.width as usize, info.height as usize, px)
}

#[test]
fn what_lies_past_the_far_plane_is_never_lighter_than_the_stone_beside_it() {
    let dir = format!("{}/void", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test's folder");
    let mut whole = 0usize;
    for &(seed, level) in &FLOORS[..3] {
        let g = floor(seed, level);
        let o = TourOpts { budget: 60, area: None };
        let t = g.tour(&o);
        let views: Vec<&View> = t.views.iter().filter(|v| t.eyes.contains(&v.stand) && v.edge == "void").collect();
        assert!(views.len() >= 6, "L{level}: only {} views over the void", views.len());
        let shots = views
            .iter()
            .map(|v| format!("{}:{:.4},{:.4},{:.4},{:.5},{:.5}", v.name, v.x, v.y, v.z, v.yaw, v.pitch))
            .collect::<Vec<_>>()
            .join(";");
        let out = Command::new(env!("CARGO_BIN_EXE_backrooms"))
            .args([
                "--dump-level",
                &format!("{dir}/L{level}"),
                "--seed",
                &seed.to_string(),
                "--levels",
                &level.to_string(),
                "--screenshot",
                "x",
                "--shots-at",
                &shots,
                "--void-mask",
            ])
            .output()
            .expect("backrooms runs");
        assert!(out.status.success(), "L{level}: {}", String::from_utf8_lossy(&out.stderr));
        for v in &views {
            let (w, h, a) = read_png(&format!("{dir}/L{level}/census/{}.png", v.name));
            let (mw, mh, b) = read_png(&format!("{dir}/L{level}/census/{}.mask.png", v.name));
            assert_eq!((w, h), (mw, mh), "{}: the mask is another size", v.name);
            let ch = |p: usize, c: usize| a[p * 3 + c] as i32;
            // the background is found by the difference between the two
            // clears, never by its colour (as the visual playtest's)
            let mask: Vec<bool> =
                (0..w * h).map(|p| (0..3).any(|c| (ch(p, c) - b[p * 3 + c] as i32).abs() > i32::from(BACKGROUND_DIFF))).collect();
            let lum = |p: usize| (2126 * a[p * 3] as u32 + 7152 * a[p * 3 + 1] as u32 + 722 * a[p * 3 + 2] as u32) / 10000;
            let (mut past, mut inner, mut brightest) = (0usize, 0usize, 0u32);
            let (mut worst, mut worst_at) = (i32::MIN, (0, 0));
            for y in 2..h - 2 {
                for x in 2..w - 2 {
                    let p = y * w + x;
                    if !mask[p] {
                        continue;
                    }
                    past += 1;
                    // a pixel whose eight neighbours are all background too
                    // is wholly past the far plane (an edge pixel is a
                    // blend of the two)
                    let whole_px = mask[p - 1]
                        && mask[p + 1]
                        && mask[p - w]
                        && mask[p + w]
                        && mask[p - w - 1]
                        && mask[p - w + 1]
                        && mask[p + w - 1]
                        && mask[p + w + 1];
                    if !whole_px {
                        continue;
                    }
                    inner += 1;
                    let l = lum(p);
                    brightest = brightest.max(l);
                    let mut stone = u32::MAX;
                    for dy in -2isize..=2 {
                        for dx in -2isize..=2 {
                            let q = (y as isize + dy) as usize * w + (x as isize + dx) as usize;
                            if !mask[q] {
                                stone = stone.min(lum(q));
                            }
                        }
                    }
                    if stone != u32::MAX {
                        let d = l as i32 - stone as i32;
                        if d > worst {
                            worst = d;
                            worst_at = (x, y);
                        }
                    }
                }
            }
            whole += inner;
            println!(
                "{:<16} {w}x{h}  past the far plane {past:>7} px ({:>5.1} %), wholly {inner:>7}; brightest {brightest:>3}, against the darkest stone beside it {:>4}",
                v.name,
                100.0 * past as f64 / (w * h) as f64,
                worst
            );
            assert!(worst <= 1, "{}: the void at {worst_at:?} is {worst} lighter than the stone beside it", v.name);
        }
    }
    // the mask found something to judge (the sky over the masses)
    assert!(whole > 2000, "only {whole} pixels lay past the far plane: the mask found nothing to judge");
}
