//! `backrooms --tour DIR` (`docs/engineering/VISUAL_PLAYTEST.md`): the visual
//! playtest's renders. On each level, every view of the tour
//! (`game::debug::tour`) is rendered five times: the look a player gets
//! (the HUD on, the lamp lit where it is dark), and bare (no HUD layer)
//! cleared to magenta, to green, and to magenta with the camera turned by
//! `sight::JITTER` one way and the other. The pixel detectors
//! (`game::debug::sight`) read the bare four: *gaps* and *flicker*. Writes `DIR/L<n>/views.tsv` (a row a view:
//! its camera for `--shots-at`, the background, the gaps and the flicker),
//! each view's look as `NAME.png`, and for a view flagged its masks painted
//! over the bare render (`NAME_gaps.png`, `NAME_flicker.png`); and contact
//! sheets, each tile named, twelve a page: `sheet_gaps_NN.png` and
//! `sheet_flicker_NN.png` (the look beside its mask, the largest first),
//! `sheet_things_NN.png` (the first view of each flagged thing, named with
//! what it is) and `sheet_all_NN.png` (every view, 48 a page, small: for
//! what no detector measures, a thing out of place). `meta.tsv` says how
//! many views the tour had of how many the level (or area) holds.
//!
//! `--tour-at "NAME:x,y,z,yaw,pitch;…"` renders those cameras instead (a
//! finding seen again exactly): every mask is written however small, and
//! `NAME_bare.png`, `NAME_plus.png`, `NAME_minus.png` (the bare render and
//! the two turns: flip between them to see a fight).
//!
//! `TOUR_DEBUG=NAME` prints, for the view of that name, every 400th gap
//! pixel's ray and what of the level it met (the tile, its ground, the
//! solid): how a detector's claim is checked.
//!
//! `--tour-plant hole|fight` puts a known fault at the tour's first stand
//! before its views are rendered (the detectors' known answers,
//! `tests/visual_tour.rs`): `hole` hides the thing the stand faces (a hole
//! where its wall was), `fight` stands two squares on one plane in front of
//! its eye, each cut differently (they fight for the same depth).
use crate::sheet::{self, Tile};
use crate::{Options, draw_with, tool_game};
use engine::dmath::DMath;
use engine::math::{Box3, Vec3};
use engine::render::Renderer;
use game::Game;
use game::debug::sight::{self, Eye};
use game::debug::things::{self, Finding};
use game::debug::tour::{TourOpts, View};
use objc2::runtime::ProtocolObject;
use objc2_metal::{MTLCreateSystemDefaultDevice, MTLTexture};

/// Background pixels are followed by a ray every this many pixels, both ways
/// (a crack a pixel wide is met every other pixel along it)
const GAP_STEP: usize = 2;
const MAGENTA: u32 = 0xff00ff;
const GREEN: u32 = 0x00ff00;

/// What a view's renders said
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub background: usize,
    pub gaps: usize,
    pub gap_blob: usize,
    pub flicker: usize,
    pub flicker_blob: usize,
}

pub fn tour(o: &Options, dir: &str) {
    let (w, h) = ((o.core.width * o.core.scale) as usize, (o.core.height * o.core.scale) as usize);
    let device = MTLCreateSystemDefaultDevice().expect("Metal device");
    let mut r = Renderer::new(device);
    // (a new run, or a save's floor built again with her progress read)
    let (mut g, seed, levels) = tool_game(o);
    // the overlays settled as if the game had run a second (as `--dump-level`)
    for _ in 0..60 {
        g.update_overlays(1.0 / 60.0);
    }
    let t = r.offscreen_target(w, h);
    for &l in &levels {
        g.load_level(l);
        // the tour's views (every stand's with `--tour-all`, else the eyes'),
        // or the cameras given (each its own stand, its look "at")
        let exact = !o.tour.tour_at.is_empty();
        let (views, eyes, all) = if exact {
            let given: Vec<View> = o
                .tour
                .tour_at
                .iter()
                .map(|(name, c)| View {
                    name: name.clone(),
                    stand: 0,
                    look: "at",
                    edge: "given",
                    corner: false,
                    x: c[0],
                    y: c[1],
                    z: c[2],
                    yaw: c[3],
                    pitch: c[4],
                })
                .collect();
            let n = given.len();
            (given, std::collections::BTreeSet::from([0]), n)
        } else {
            let tour = g.tour(&TourOpts { budget: o.tour.tour_budget, area: o.tour.tour_area });
            let all = tour.views.len();
            let views: Vec<View> =
                if o.tour.tour_all { tour.views } else { tour.views.into_iter().filter(|v| tour.eyes.contains(&v.stand)).collect() };
            (views, tour.eyes, all)
        };
        let (mut views, mut eyes) = (views, eyes);
        if let (Some(p), Some(first)) = (&o.tour.tour_plant, views.iter().find(|v| eyes.contains(&v.stand))) {
            plant(&mut g, p, first);
        }
        let ldir = format!("{dir}/L{l}");
        std::fs::create_dir_all(&ldir).expect("create tour dir");
        let parts = things::parts(&g);
        let mut found: Vec<(String, Finding)> = vec![];
        // every door walked up to from every side (`game::debug::doors`):
        // where a body or an eye gets into one, a finding, and a view of it
        // from there to be seen (an open leaf is no edge: no stand saw it)
        if !exact {
            let fov = g.camera.camera().fov.to_radians();
            for (k, (c, f)) in game::debug::doors::door_reach(&g, &parts, fov, w, h).into_iter().enumerate() {
                let (stand, name) = (usize::MAX - k, format!("L{l}_door{k:03}_at"));
                views.push(View {
                    name: name.clone(),
                    stand,
                    look: "at",
                    edge: "door",
                    corner: false,
                    x: c.x,
                    y: c.y,
                    z: c.z,
                    yaw: c.yaw,
                    pitch: c.pitch,
                });
                eyes.insert(stand);
                found.push((name, f));
            }
        }
        let is_eye = |v: &View| eyes.contains(&v.stand);
        // the looks at half size (the eyes' and the flagged), and the flagged views' strips
        let mut thumbs: Vec<(String, Vec<u8>, usize, usize, bool)> = vec![];
        let (mut gap_strips, mut flicker_strips): (Vec<(usize, Tile)>, Vec<(usize, Tile)>) = (vec![], vec![]);
        let mut tsv = String::from(
            "name\tlook\tedge\tcorner\tshots_at\tbackground\tgaps\tgap_blob\tflicker\tflicker_blob\tclip\tbody\tplain\teyes\n",
        );
        let (mut flag_gaps, mut flag_flicker, mut looked) = (0, 0, 0);
        g.tool_eye = true;
        let t0 = std::time::Instant::now();
        for (n, v) in views.iter().enumerate() {
            if n > 0 && n % 1000 == 0 {
                eprintln!("level {l}: {n} of {} views ({:.0} s)", views.len(), t0.elapsed().as_secs_f64());
            }
            // what the scene says first (no render): a thing flagged wants the look too
            let eye = Eye { x: v.x, y: v.y, z: v.z, yaw: v.yaw, pitch: v.pitch, fov: g.camera.camera().fov.to_radians(), w, h };
            let mut here = things::clip(&g, &parts, &eye);
            here.extend(things::plain(&g, &parts, &eye));
            let n_of = |k: &str| here.iter().filter(|f| f.kind == k).count();
            let (clip, body, plain) = (n_of("clip"), n_of("body"), here.len() - n_of("clip") - n_of("body"));
            let want = exact || is_eye(v) || clip + body > 0;
            let (seen, look, a, gaps, flicker, turned) = render_view(&mut g, &mut r, &t, (w, h), v, want, o.shot.lamp);
            found.extend(here.into_iter().map(|f| (v.name.clone(), f)));
            if exact {
                // to flip between by eye: the bare render and the two turns
                engine::png::write_rgba_fast(&format!("{ldir}/{}_bare.png", v.name), tw_of(w), th_of(h), &a).expect("write png");
                engine::png::write_rgba_fast(&format!("{ldir}/{}_plus.png", v.name), tw_of(w), th_of(h), &turned.0).expect("write png");
                engine::png::write_rgba_fast(&format!("{ldir}/{}_minus.png", v.name), tw_of(w), th_of(h), &turned.1).expect("write png");
            }
            let (tw, th) = (w, h);
            if let Some(look) = &look {
                looked += 1;
                engine::png::write_rgba_fast(&format!("{ldir}/{}.png", v.name), tw as u32, th as u32, look).expect("write png");
                let (half, hw, hh) = sheet::shrink(look, tw, th, 2);
                let strip = |p: &[u8], what: &str, n: usize| {
                    let (ph, _, _) = sheet::shrink(p, tw, th, 2);
                    Tile { px: sheet::side_by_side(&half, &ph, hw, hh), w: hw * 2, h: hh, label: format!("{} ({what} {n} px)", v.name) }
                };
                if seen.gaps >= sight::FLAG_PX || (exact && seen.gaps > 0) {
                    flag_gaps += 1;
                    let p = sight::paint(&a, &gaps, [255, 30, 30]);
                    engine::png::write_rgba_fast(&format!("{ldir}/{}_gaps.png", v.name), tw as u32, th as u32, &p).expect("write png");
                    gap_strips.push((seen.gaps, strip(&p, "gaps", seen.gaps)));
                }
                if seen.flicker >= sight::FLAG_PX || (exact && seen.flicker > 0) {
                    flag_flicker += 1;
                    let p = sight::paint(&a, &flicker, [30, 230, 255]);
                    engine::png::write_rgba_fast(&format!("{ldir}/{}_flicker.png", v.name), tw as u32, th as u32, &p).expect("write png");
                    flicker_strips.push((seen.flicker, strip(&p, "flicker", seen.flicker)));
                }
                thumbs.push((v.name.clone(), half, hw, hh, is_eye(v)));
            }
            tsv.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}:{:.4},{:.4},{:.4},{:.5},{:.5}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                v.name,
                v.look,
                v.edge,
                v.corner,
                v.name,
                v.x,
                v.y,
                v.z,
                v.yaw,
                v.pitch,
                seen.background,
                seen.gaps,
                seen.gap_blob,
                seen.flicker,
                seen.flicker_blob,
                clip,
                body,
                plain,
                is_eye(v)
            ));
        }
        g.tool_eye = false;
        std::fs::write(format!("{ldir}/views.tsv"), tsv).expect("write views.tsv");
        // coplanar faces near the stands, each given the nearest view that has it in sight
        let stands: Vec<engine::math::Vec3> = views.iter().map(|v| engine::math::Vec3::new(v.x, v.y, v.z)).collect();
        for f in things::coplanar(&parts, &stands, things::COPLANAR_REACH) {
            let seen_from = views
                .iter()
                .filter(|v| {
                    let e = Eye { x: v.x, y: v.y, z: v.z, yaw: v.yaw, pitch: v.pitch, fov: g.camera.camera().fov.to_radians(), w, h };
                    things::in_sight(&e, f.at)
                })
                .min_by(|a, b| things::d2((a.x, a.y, a.z), f.at).total_cmp(&things::d2((b.x, b.y, b.z), f.at)))
                .map_or_default(|v| v.name.clone());
            found.push((seen_from, f));
        }
        let (rows, flagged) = things::gather(&found);
        std::fs::write(format!("{ldir}/findings.tsv"), rows.clone()).expect("write findings.tsv");
        write_sheets(&ldir, gap_strips, flicker_strips, &thumbs, &rows, &found, &views, &g);
        std::fs::write(
            format!("{ldir}/meta.tsv"),
            format!(
                "seed\t{}\nlevel\t{l}\nviews\t{}\neyes\t{}\nlooked\t{looked}\nof\t{all}\nbudget\t{}\narea\t{:?}\nsize\t{w}x{h}\nflag_px\t{}\nlamp\t{}\n",
                seed,
                views.len(),
                views.iter().filter(|v| is_eye(v)).count(),
                o.tour.tour_budget,
                o.tour.tour_area,
                sight::FLAG_PX,
                o.shot.lamp
            ),
        )
        .expect("write meta.tsv");
        println!(
            "level {l}: {} of {all} views detected ({} for the eyes), gaps in {flag_gaps}, flicker in {flag_flicker}; things: {}: {ldir}/views.tsv, findings.tsv",
            views.len(),
            views.iter().filter(|v| is_eye(v)).count(),
            if flagged.is_empty() {
                "none".to_string()
            } else {
                flagged.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
            }
        );
    }
}

/// The flagged, the largest first: this many tiles a page, at most `SHEET_PAGES` pages
const SHEET_MAX: usize = 12;
const SHEET_PAGES: usize = 4;
/// Every view, small: this many a page
const PAGE: usize = 48;

/// The level's contact sheets (see the module's head)
fn write_sheets(
    ldir: &str,
    mut gaps: Vec<(usize, Tile)>,
    mut flicker: Vec<(usize, Tile)>,
    thumbs: &[(String, Vec<u8>, usize, usize, bool)],
    findings: &str,
    found: &[(String, Finding)],
    views: &[View],
    g: &Game,
) {
    let write = |name: &str, tiles: &[Tile], cols: usize| {
        if tiles.is_empty() {
            return;
        }
        let (px, w, h) = sheet::sheet(tiles, cols);
        engine::png::write_rgba_fast(&format!("{ldir}/{name}"), w as u32, h as u32, &px).expect("write sheet");
    };
    for (name, list) in [("gaps", &mut gaps), ("flicker", &mut flicker)] {
        list.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
        let tiles: Vec<Tile> = list.drain(..).take(SHEET_MAX * SHEET_PAGES).map(|(_, t)| t).collect();
        for (k, page) in tiles.chunks(SHEET_MAX).enumerate() {
            write(&format!("sheet_{name}_{:02}.png", k + 1), page, 2);
        }
    }
    // the first view of each flagged thing, named with what it is
    let mut tiles = vec![];
    for row in findings.lines().skip(1) {
        let c: Vec<&str> = row.split('\t').collect();
        if c.len() < 10 || c[9] != "true" || c[4].is_empty() {
            continue;
        }
        if let Some((_, px, w, h, _)) = thumbs.iter().find(|t| t.0 == c[4]) {
            let mut px = px.clone();
            // the thing outlined where its first view sees it
            let f = found.iter().find(|(v, f)| v == c[4] && f.kind == c[0] && f.label == c[1] && f.mesh == c[2]).map(|(_, f)| f);
            if let (Some(f), Some(v)) = (f, views.iter().find(|v| v.name == c[4])) {
                let eye = Eye { x: v.x, y: v.y, z: v.z, yaw: v.yaw, pitch: v.pitch, fov: g.camera.camera().fov.to_radians(), w: *w, h: *h };
                let b = f.bounds;
                let bx = engine::math::Box3::new(Vec3::new(b[0], b[1], b[2]), Vec3::new(b[3], b[4], b[5]));
                if let Some(rect) = things::screen_rect(&eye, &bx) {
                    outline(&mut px, *w, *h, rect);
                }
            }
            tiles.push(Tile { px, w: *w, h: *h, label: format!("{} {}: {} {}", c[4], c[0], c[1], c[2]) });
        }
        if tiles.len() == SHEET_MAX * SHEET_PAGES {
            break;
        }
    }
    for (k, page) in tiles.chunks(SHEET_MAX).enumerate() {
        write(&format!("sheet_things_{:02}.png", k + 1), page, 3);
    }
    // every view the eyes look at, small
    let eyes: Vec<_> = thumbs.iter().filter(|t| t.4).collect();
    for (k, page) in eyes.chunks(PAGE).enumerate() {
        let tiles: Vec<Tile> = page
            .iter()
            .map(|(name, px, w, h, _)| {
                let (q, qw, qh) = sheet::shrink(px, *w, *h, 2);
                Tile { px: q, w: qw, h: qh, label: name.clone() }
            })
            .collect();
        write(&format!("sheet_all_{:02}.png", k + 1), &tiles, 8);
    }
}

/// A yellow frame drawn round a rect of the frame ((left, bottom, right,
/// top) from -1 to 1) on a picture w × h
fn outline(px: &mut [u8], w: usize, h: usize, (x0, y0, x1, y1): (f64, f64, f64, f64)) {
    let to = |x: f64, y: f64| ((((x + 1.0) / 2.0) * w as f64) as isize, (((1.0 - y) / 2.0) * h as f64) as isize);
    let (a, b) = (to(x0, y1), to(x1, y0));
    let mut put = |x: isize, y: isize| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let o = (y as usize * w + x as usize) * 4;
            px[o..o + 3].copy_from_slice(&[255, 214, 40]);
        }
    };
    for k in 0..2 {
        for x in a.0..=b.0 {
            put(x, a.1 + k);
            put(x, b.1 - k);
        }
        for y in a.1..=b.1 {
            put(a.0 + k, y);
            put(b.0 - k, y);
        }
    }
}

fn tw_of(w: usize) -> u32 {
    w as u32
}
fn th_of(h: usize) -> u32 {
    h as u32
}

/// One view's renders and what the detectors made of them: (what was seen,
/// the look if rendered, the bare render, the gaps mask, the flicker mask,
/// the two turned renders). The four bare renders always; the look (the
/// HUD on) when `want_look` or the pixel detectors flag the view
fn render_view(
    g: &mut Game,
    r: &mut Renderer,
    t: &ProtocolObject<dyn MTLTexture>,
    (w, h): (usize, usize),
    v: &View,
    want_look: bool,
    lamp: bool,
) -> (Seen, Option<Vec<u8>>, Vec<u8>, Vec<bool>, Vec<bool>, (Vec<u8>, Vec<u8>)) {
    // the body where the view stands, one step of play, then the eye exactly
    g.player.pos = Vec3::new(v.x, g.floor_y_at(v.x, v.z) + game::prelude::EYE, v.z);
    g.player.yaw = v.yaw;
    g.player.pitch = v.pitch;
    // seen as a player sees it in the dark: by the lamp (as the census);
    // `--lamp`: at every view, at full beam
    if lamp {
        g.lamp_on_now();
    } else {
        g.player.flashlight_on = g.region_light_at(g.tx(v.x), g.tz(v.z)) < 0.3;
    }
    g.player.battery = game::prelude::BAT_MAX;
    // the lamps' pooled light as it settles there, not a second of fading
    // in after the camera jumped (`--shots-at` does the same)
    g.snap_pooled_lights();
    g.prop_cull.t = 0.0;
    // a tool's step, not play's: the level as built for every view
    g.tool_step(1.0 / 60.0);
    // a tool's eye is not play: nothing taken, nothing fallen into, nobody dead
    if g.state != "playing" {
        eprintln!("backrooms --tour: {} left play (state {:?}): a tour must not change the level it looks at", v.name, g.state);
        std::process::exit(1);
    }
    let aim = |g: &mut Game, dy: f64, dp: f64| {
        g.camera.position().set(v.x, v.y, v.z);
        g.camera.rotation().x = v.pitch + dp;
        g.camera.rotation().y = v.yaw + dy;
        g.camera.rotation().z = 0.0;
        // the hand that holds the lamp goes where this eye is (a crouch's, a
        // turned render's), not where the step's standing eye left it
        g.lamp_in_hand(0.0, true);
    };
    aim(g, 0.0, 0.0);
    // (no toast: the tour walks over pickups)
    g.msg_t = 0.0;
    g.ui.msg.set_opacity(0.0);
    g.ui.msg.set_text("");
    g.sim_frozen = true;
    let mut shot = |g: &mut Game, hud: bool| {
        let cb = draw_with(g, r, t, w, h, hud);
        cb.commit();
        cb.waitUntilCompleted();
        r.read_texture(t)
    };
    let keep = g.background;
    g.background = engine::math::Color::hex(MAGENTA);
    let (_, _, a) = shot(g, false);
    g.background = engine::math::Color::hex(GREEN);
    let (_, _, b) = shot(g, false);
    g.background = engine::math::Color::hex(MAGENTA);
    aim(g, sight::JITTER, sight::JITTER);
    let (_, _, plus) = shot(g, false);
    aim(g, -sight::JITTER, -sight::JITTER);
    let (_, _, minus) = shot(g, false);
    aim(g, 0.0, 0.0);
    g.background = keep;
    let bg = sight::background_mask(&a, &b);
    let eye = Eye { x: v.x, y: v.y, z: v.z, yaw: v.yaw, pitch: v.pitch, fov: g.camera.camera().fov.to_radians(), w, h };
    let gaps = sight::gap_mask(g, &eye, &bg, GAP_STEP);
    if std::env::var("TOUR_DEBUG").ok().as_deref() == Some(v.name.as_str()) {
        let mut k = 0;
        for (i, &on) in gaps.iter().enumerate() {
            if !on {
                continue;
            }
            k += 1;
            if k % 400 != 1 {
                continue;
            }
            let (px, py) = ((i % w) as f64, (i / w) as f64);
            let d = eye.ray(px, py);
            // the ray the detector traced, its rim grown with the pixel's span
            let t = g.ray_meets_level_by((v.x, v.y, v.z), d, sight::GAP_REACH, eye.fov / h as f64).unwrap_or(-1.0);
            let (hx, hy, hz) = (v.x + d.0 * t, v.y + d.1 * t, v.z + d.2 * t);
            let (tx, tz) = (g.tx(hx), g.tz(hz));
            let gr = g.ground.get(g.t_idx(tx, tz)).copied();
            let sid = g.solids.as_ref().map_or(-9, |s| game::level::archgen::point_in_solid(s, g.to_u(hx), g.to_v(hz), hy));
            eprintln!(
                "px {px},{py} dir {:.3},{:.3},{:.3} t {t:.2} hit {hx:.2},{hy:.2},{hz:.2} tile {tx},{tz} ground {gr:?} solid {sid} wall {}",
                d.0,
                d.1,
                d.2,
                g.is_wall_tile(tx, tz)
            );
        }
    }
    // what flickers in a patch thick enough to be a fight (a thin far rail's
    // line is not counted)
    let (_, _, flicker) = sight::fights(&sight::flicker_mask(&a, &plus, &minus, &bg, w, h), w, h);
    let count = |m: &[bool]| m.iter().filter(|&&b| b).count();
    let largest = |m: &[bool]| sight::blobs(m, w, h).first().map_or(0, |b| b.n);
    let seen = Seen {
        background: count(&bg),
        gaps: count(&gaps),
        gap_blob: largest(&gaps),
        flicker: count(&flicker),
        flicker_blob: largest(&flicker),
    };
    // the look a player gets (the HUD on), for the eyes or a flagged view
    let flagged = seen.gaps >= sight::FLAG_PX || seen.flicker >= sight::FLAG_PX;
    let look = (want_look || flagged).then(|| shot(g, true).2);
    g.sim_frozen = false;
    g.player.flashlight_on = false;
    (seen, look, a, gaps, flicker, (plus, minus))
}

/// A known fault at the tour's first stand (`--tour-plant`)
fn plant(g: &mut Game, what: &str, v: &View) {
    let (fx, fz) = (-v.yaw.dsin(), -v.yaw.dcos());
    match what {
        // every thing whose bounds hold a point just behind the face the
        // stand looks at (15 cm and 45 cm behind it: a face with windows is
        // a skin of instanced panels a panel deep and the mass behind it,
        // `world::facade`), hidden: a hole where the wall was
        "hole" => {
            // (15 cm and 45 cm behind the face a body stands 35 cm from; a
            // face with windows is a skin of instanced panels a panel deep
            // and the mass behind it, `world::facade`; architecture only —
            // a prop against the wall would be the smallest thing there,
            // and hiding it leaves the wall behind it)
            let mut hid = vec![];
            for back in [0.5, 0.8] {
                let p = Vec3::new(v.x + fx * back, v.y, v.z + fz * back);
                g.scene.traverse_visible(&mut |o| {
                    if !o.is_mesh() || !o.r().user.arch {
                        return;
                    }
                    let mut b = Box3::empty();
                    b.set_from_object(o);
                    if b.contains_point(&p) {
                        hid.push(o.clone());
                    }
                });
            }
            for o in &hid {
                o.set_visible(false);
            }
            println!("planted a hole: hid {} things behind {:?}", hid.len(), v.name);
        }
        // two squares on one plane 0.15 m before the eye, facing it, one cut
        // turned 45° in the plane: their depths differ in the last bits (two
        // things: the coplanar detector names them)
        "fight" => {
            for (k, color) in [(0, 0xb03020u32), (1, 0x2040c0u32)] {
                let geo = engine::geometry::plane_geometry(0.12, 0.12, 3.0, 3.0);
                if k == 1 {
                    geo.rotate_z(std::f64::consts::FRAC_PI_4);
                }
                let m = engine::material::Mat::basic();
                m.color(color);
                let q = engine::scene::mesh(geo, m);
                q.set_name(&format!("tour_plant_fight_{k}"));
                q.position().set(v.x + fx * 0.15, v.y, v.z + fz * 0.15);
                q.rotation().y = v.yaw;
                q.user().placer = Some(format!("tour_plant_fight_{k}"));
                g.world.add(&q);
            }
            println!("planted a fight before {}", v.name);
        }
        // a box round the eye: the camera inside a thing
        "inside" => {
            let m = engine::material::Mat::lambert();
            m.color(0x6a5a48u32);
            let b = engine::scene::mesh(engine::geometry::box_geometry(0.5, 0.5, 0.5, 1.0, 1.0, 1.0), m);
            b.set_name("tour_plant_inside");
            b.position().set(v.x, v.y, v.z);
            b.user().placer = Some("tour_plant_inside".into());
            g.world.add(&b);
            println!("planted a box round the eye of {}", v.name);
        }
        // a flat-coloured box 0.4 m a side on the floor, 0.9 m to the left
        // along the edge and its middle 5 cm back from the stand, so its far
        // face is 20 cm short of the edge (a body's radius ahead of the
        // stand), in the left look: no picture, no wear
        "flat" => {
            let (lx, lz) = (
                -(v.yaw + std::f64::consts::FRAC_PI_2).dsin() * 0.9 - fx * 0.05,
                -(v.yaw + std::f64::consts::FRAC_PI_2).dcos() * 0.9 - fz * 0.05,
            );
            let m = engine::material::Mat::lambert();
            m.color(0x3060c0u32);
            m.m().wear = 0.0;
            let b = engine::scene::mesh(engine::geometry::box_geometry(0.4, 0.4, 0.4, 1.0, 1.0, 1.0), m);
            b.set_name("tour_plant_flat");
            let y = g.floor_y_at(v.x, v.z);
            b.position().set(v.x + lx, y + 0.2, v.z + lz);
            b.user().placer = Some("tour_plant_flat".into());
            g.world.add(&b);
            println!("planted a flat box beside {}", v.name);
        }
        // a box 3 cm before the eye, not round it: only the near plane's
        // face reaches into it (the clip is the near face's, not the eye's)
        "nearface" => {
            let m = engine::material::Mat::lambert();
            m.color(0x6a5a48u32);
            let b = engine::scene::mesh(engine::geometry::box_geometry(0.4, 0.4, 0.4, 1.0, 1.0, 1.0), m);
            b.set_name("tour_plant_nearface");
            b.position().set(v.x + fx * (0.03 + 0.2), v.y, v.z + fz * (0.03 + 0.2));
            b.rotation().y = v.yaw;
            b.user().placer = Some("tour_plant_nearface".into());
            g.world.add(&b);
            println!("planted a box 3 cm before the eye of {}", v.name);
        }
        // a ring round the eye, the eye in its hole: inside its box, but no
        // face of it is near (a frame with an opening is judged by its faces)
        "ring" => {
            let m = engine::material::Mat::lambert();
            m.color(0x6a5a48u32);
            let r = engine::scene::mesh(engine::geometry::torus_geometry(0.35, 0.05, 12.0, 32.0, std::f64::consts::TAU), m);
            r.set_name("tour_plant_ring");
            r.position().set(v.x, v.y, v.z);
            // lying flat round the eye: the body's column runs up its middle
            r.rotation().x = std::f64::consts::FRAC_PI_2;
            r.user().placer = Some("tour_plant_ring".into());
            g.world.add(&r);
            println!("planted a ring round the eye of {}", v.name);
        }
        // two dim squares, lit as the place lights them, fighting on one plane
        // before the eye (one cut turned 45°): the fight this game's light
        // makes, a few levels apart, not red against blue
        "darkfight" => {
            for (k, color) in [(0, 0x6a5a48u32), (1, 0x2a2420u32)] {
                let geo = engine::geometry::plane_geometry(0.12, 0.12, 3.0, 3.0);
                if k == 1 {
                    geo.rotate_z(std::f64::consts::FRAC_PI_4);
                }
                let m = engine::material::Mat::lambert();
                m.color(color);
                let q = engine::scene::mesh(geo, m);
                q.set_name(&format!("tour_plant_darkfight_{k}"));
                q.position().set(v.x + fx * 0.15, v.y, v.z + fz * 0.15);
                q.rotation().y = v.yaw;
                q.user().placer = Some(format!("tour_plant_darkfight_{k}"));
                g.world.add(&q);
            }
            println!("planted a dark fight before {}", v.name);
        }
        other => panic!("--tour-plant {other}: hole, fight, darkfight, inside, flat, nearface or ring"),
    }
}
