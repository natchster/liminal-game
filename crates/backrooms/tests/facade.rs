//! The Building's windows made real (`world::facade`,
//! `docs/design/MEGASTRUCTURE.md` design 3). Every face of the Well's block
//! toward the well has its skin and its windows where the photograph had
//! them (a tile wide, a storey high, its window in the middle); a storey's
//! place on a face is a door's or a window's, never both: nothing that
//! stands on a face (a door, its plate, a painted number, a lamp, a line of
//! washing) is ever in front of a window; behind every window the mass is
//! drawn back, so its opening is an opening; the door's tower has its lit
//! windows where the door's lights are, on every floor of the Building; a
//! lit window of the tower near a walk is a window with depth, and one seen
//! across the void is the window baked into its room (I9); and the facade is
//! the same on every build.
//!
//!   cargo test --release -p backrooms --test facade -- --nocapture
mod common;

use std::collections::BTreeMap;
use std::process::Command;

use engine::dmath::DMath;
use game::Game;
use game::debug::things;
use game::level::archgen::DIRS;
use game::level::building::{STOREY, door_lights};
use game::prelude::{CELL, EYE};
use game::world::facade::{Column, GLASS_Z, Lod, OPEN_H, OPEN_W, OPEN_Y, Opening, SKIN, TOWER_W};

fn floor(seed: u32, level: i32) -> Game {
    game::base::rng::seed_native((u64::from(seed) << 8) | level as u64);
    let mut g = common::new_game();
    g.run_seed = seed;
    g.init_level(level);
    g.state = "playing".into();
    g
}

/// An opening's place in the world: the middle of its face's plane, the
/// face's outward normal and its right (seen from outside), its sill and head
struct Hole {
    mid: (f64, f64),
    n: (f64, f64),
    right: (f64, f64),
    half: f64,
    y0: f64,
    y1: f64,
}

fn holes(g: &Game, c: &Column) -> Vec<Hole> {
    let (dx, dz) = (DIRS[c.side][0] as f64, DIRS[c.side][1] as f64);
    let mid = (g.wx(c.tile.0) + dx * CELL / 2.0, g.wz(c.tile.1) + dz * CELL / 2.0);
    let half = if c.tower { TOWER_W } else { OPEN_W } / 2.0;
    c.openings.iter().map(|o| Hole { mid, n: (dx, dz), right: (dz, -dx), half, y0: o.y0, y1: o.y1 }).collect()
}

impl Hole {
    /// The box (world, axis-aligned: the faces are on the grid) from `back`
    /// to `front` metres out of the face, the opening inset by `inset`
    fn space(&self, back: f64, front: f64, inset: f64) -> [f64; 6] {
        let a = self.half - inset;
        let pts = [(-a, back), (a, back), (-a, front), (a, front)]
            .map(|(s, o)| (self.mid.0 + self.right.0 * s + self.n.0 * o, self.mid.1 + self.right.1 * s + self.n.1 * o));
        let (x0, x1) = (pts.iter().map(|p| p.0).fold(f64::MAX, f64::min), pts.iter().map(|p| p.0).fold(f64::MIN, f64::max));
        let (z0, z1) = (pts.iter().map(|p| p.1).fold(f64::MAX, f64::min), pts.iter().map(|p| p.1).fold(f64::MIN, f64::max));
        [x0, self.y0 + inset, z0, x1, self.y1 - inset, z1]
    }
}

fn meets(a: &[f64; 6], b: &engine::math::Box3) -> bool {
    a[0] < b.max.x && a[3] > b.min.x && a[1] < b.max.y && a[4] > b.min.y && a[2] < b.max.z && a[5] > b.min.z
}

#[test]
fn every_face_of_the_well_has_its_windows_where_the_photograph_had_them() {
    for seed in [4242, 7] {
        let g = floor(seed, 1);
        let plan = g.building.clone().unwrap();
        assert_eq!(g.facade.len(), g.skin_sides(&plan).len(), "s{seed}: a column for every face with its skin");
        let mut n = 0;
        for c in g.facade.iter().filter(|c| !c.tower) {
            for o in &c.openings {
                let k = ((o.y0 - OPEN_Y) / STOREY).round();
                assert!((o.y0 - (k * STOREY + OPEN_Y)).abs() < 1e-9, "s{seed} {c:?}: a window off its storey's place");
                assert!((o.y1 - o.y0 - OPEN_H).abs() < 1e-9);
                assert!(o.y0 > c.y0 && o.y1 < c.y1, "s{seed}: a window past its face's foot or top");
                n += 1;
            }
            assert!(c.openings.windows(2).all(|w| w[0].y1 < w[1].y0), "s{seed}: windows in order, apart");
        }
        let lit = g.facade.iter().flat_map(|c| &c.openings).filter(|o| o.lit.is_some()).count();
        println!("s{seed}: {} faces, {n} windows, {lit} lit", g.facade.len());
        assert!(n > 12_000, "s{seed}: the Well's block is all windows ({n})");
        assert!(lit > n / 100 && lit < n / 10, "s{seed}: a few lit ({lit} of {n})");
        // a window you walk past: the faces beside the walks have some at your height
        let walk_level = g
            .facade
            .iter()
            .filter(|c| {
                let (nx, nz) = (c.tile.0 + DIRS[c.side][0], c.tile.1 + DIRS[c.side][1]);
                g.in_grid(nx, nz) && g.ground[g.t_idx(nx, nz)].walkable()
            })
            .flat_map(|c| {
                let h = g.ground[g.t_idx(c.tile.0 + DIRS[c.side][0], c.tile.1 + DIRS[c.side][1])].h0 as f64;
                c.openings.iter().filter(move |o| o.y0 > h && o.y1 < h + STOREY)
            })
            .count();
        assert!(walk_level > 20, "s{seed}: windows beside the walks at their height ({walk_level})");
    }
}

#[test]
fn nothing_on_a_face_stands_in_front_of_a_window() {
    for seed in [4242, 7] {
        let g = floor(seed, 1);
        // (a thing of any length that is thin across: a line of washing,
        // longer than a sized part, is seen where it meets a face)
        let thin = |p: &things::Part| {
            let s = p.bounds.get_size();
            [s.x, s.y, s.z].iter().filter(|&&v| v < 0.1).count() >= 2
        };
        let parts: Vec<things::Part> = things::parts(&g).into_iter().filter(|p| p.label != "facade" && (p.sized || thin(p))).collect();
        assert!(parts.iter().any(|p| !p.sized && thin(p)), "s{seed}: no line of washing among the things asked about");
        // the parts by the tiles their boxes cover
        let mut by: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
        for (i, p) in parts.iter().enumerate() {
            let (x0, x1) = (g.tx(p.bounds.min.x), g.tx(p.bounds.max.x));
            let (z0, z1) = (g.tz(p.bounds.min.z), g.tz(p.bounds.max.z));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    by.entry((x, z)).or_default().push(i);
                }
            }
        }
        let mut bad = vec![];
        for c in &g.facade {
            let (nx, nz) = (c.tile.0 + DIRS[c.side][0], c.tile.1 + DIRS[c.side][1]);
            let near: std::collections::BTreeSet<usize> =
                [c.tile, (nx, nz)].iter().flat_map(|t| by.get(t).into_iter().flatten().copied()).collect();
            for h in holes(&g, c) {
                // the opening and the space before it, out to a hand's breadth
                let space = h.space(-0.02, 0.25, 0.03);
                for &i in &near {
                    if meets(&space, &parts[i].bounds) {
                        bad.push(format!(
                            "{} {} over the window at {:?} y {:.2}..{:.2}",
                            parts[i].label, parts[i].mesh, c.tile, h.y0, h.y1
                        ));
                    }
                }
            }
        }
        bad.sort();
        bad.dedup();
        assert!(
            bad.is_empty(),
            "s{seed}: {} things before windows:\n{}",
            bad.len(),
            bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

#[test]
fn behind_every_window_the_building_stands_back() {
    for seed in [4242, 7] {
        let g = floor(seed, 1);
        // what of the architecture could fill an opening: its tall boxes (the masses)
        let masses: Vec<things::Part> = things::parts(&g).into_iter().filter(|p| p.boxy && p.bounds.get_size().y > 10.0).collect();
        assert!(!masses.is_empty());
        let mut bad = 0;
        for c in &g.facade {
            for h in holes(&g, c) {
                // the reveal's space, from the face to a hair before the mass
                let space = h.space(-(SKIN - 0.01), -0.01, 0.05);
                if masses.iter().any(|p| meets(&space, &p.bounds)) {
                    bad += 1;
                }
            }
        }
        assert_eq!(bad, 0, "s{seed}: windows with the building's mass in their opening");
    }
}

#[test]
fn the_doors_tower_has_its_lit_windows_where_the_doors_lights_are() {
    for (seed, level) in [(4242, 1), (4242, 2), (4242, 3), (7, 2)] {
        let g = floor(seed, level);
        let plan = g.building.clone().unwrap();
        let tower: Vec<&Column> = g.facade.iter().filter(|c| c.tower).collect();
        assert_eq!(tower.len(), 1, "s{seed} L{level}: one stair tower");
        let floor_y = g.floor_y_of(plan.exit.0, plan.exit.1);
        let lights = door_lights(floor_y, g.floor_y_of(plan.spawn.0, plan.spawn.1));
        for &y in lights.iter().skip(1) {
            let lit = tower[0].openings.iter().any(|o| o.lit.is_some() && ((o.y0 + o.y1) / 2.0 - y).abs() < 1e-6);
            assert!(lit, "s{seed} L{level}: the door's light at {y:.1} is no lit window of its tower");
        }
        // and none in the door's own storey
        assert!(tower[0].openings.iter().all(|o| o.y1 < floor_y - 0.4 || o.y0 > floor_y + 3.1), "s{seed} L{level}: a window by the door");
        if level > 1 {
            assert!(g.facade.iter().all(|c| c.tower), "s{seed} L{level}: only the Well's block has windows");
        }
    }
}

/// The materials of the facade's parts that stand in an opening, by name
/// (the plain ones have none). `facade` is the floor's parts labelled
/// "facade", taken once by the caller: a tower has hundreds of openings and
/// walking the whole scene for each of them is most of the test's time.
fn in_opening(facade: &[things::Part], h: &Hole) -> Vec<String> {
    // the reveal's depth and a hand's breadth out, the opening itself a
    // hair inside its edges (so that the skin round it is not counted)
    let space = h.space(-(SKIN + 0.02), 0.02, 0.01);
    let mut out: Vec<String> = facade
        .iter()
        .filter(|p| meets(&space, &p.bounds))
        .flat_map(|p| p.obj.mats().iter().map(|m| m.r().name.clone()).collect::<Vec<_>>())
        .collect();
    out.sort();
    out.dedup();
    out
}

/// A lit window of the tower near a walk draws its frame's front in its
/// paint and its inner faces in the room's light; an unlit one draws the
/// whole frame in its paint. So no lit window and unlit one may share the
/// mesh their paint is drawn with (review 3: the instanced frame's key left
/// out whether the window was lit, and a lit and an unlit window of one
/// column with one paint and one lod were drawn with whichever frame was
/// put first: the lit one fought with itself, or the unlit one went flat).
#[test]
fn a_lit_and_an_unlit_tower_window_never_share_a_frame() {
    for (seed, level) in [(4242, 1), (4242, 2), (4242, 3), (7, 2)] {
        let g = floor(seed, level);
        let tower = g.facade.iter().find(|c| c.tower).expect("the door's tower");
        let facade: Vec<things::Part> = things::parts(&g).into_iter().filter(|p| p.label == "facade").collect();
        // the mesh each near window's paint is drawn with: (a lit window, an unlit one)
        let mut meshes: BTreeMap<u64, (bool, bool)> = BTreeMap::new();
        let (mut lit, mut dark) = (0, 0);
        for (o, h) in tower.openings.iter().zip(holes(&g, tower)) {
            if g.opening_lod(tower, o) == Lod::Far {
                continue;
            }
            let space = h.space(-(SKIN + 0.02), 0.02, 0.01);
            let frame = facade
                .iter()
                .find(|p| meets(&space, &p.bounds) && p.obj.mats().iter().any(|m| m.r().name == "facade_frame"))
                .unwrap_or_else(|| panic!("s{seed} L{level}: no frame in the window at {:.1}", o.y0));
            let e = meshes.entry(frame.obj.geo().id()).or_default();
            if o.lit.is_some() {
                e.0 = true;
                lit += 1;
            } else {
                e.1 = true;
                dark += 1;
            }
        }
        assert!(lit >= 1 && dark >= 1, "s{seed} L{level}: near a walk {lit} lit and {dark} unlit windows");
        let shared = meshes.values().filter(|e| e.0 && e.1).count();
        assert_eq!(shared, 0, "s{seed} L{level}: {shared} frame meshes are shared by a lit and an unlit window");
        println!("s{seed} L{level}: near a walk {lit} lit and {dark} unlit windows, {} frame meshes, none shared", meshes.len());
    }
}

#[test]
fn a_lit_tower_window_near_a_walk_is_a_window_with_depth() {
    for (seed, level) in [(4242, 1), (4242, 2), (4242, 3), (7, 2)] {
        let g = floor(seed, level);
        let plan = g.building.clone().unwrap();
        let tower = g.facade.iter().find(|c| c.tower).expect("the door's tower");
        let facade: Vec<things::Part> = things::parts(&g).into_iter().filter(|p| p.label == "facade").collect();
        let (mut near, mut far, mut dark) = (0, 0, 0);
        for (o, h) in tower.openings.iter().zip(holes(&g, tower)) {
            let names = in_opening(&facade, &h);
            let lit = |n: &str| names.iter().any(|m| m == n);
            if o.lit.is_none() {
                // a window with no light on is as it was: paint, glass, a dark room
                dark += 1;
                assert!(!names.iter().any(|n| n.starts_with("tower_")), "s{seed} L{level}: a dark window at {:.1} lit: {names:?}", o.y0);
                continue;
            }
            if g.opening_lod(tower, o) == Lod::Far {
                far += 1;
                assert!(
                    lit("tower_stairwell_far"),
                    "s{seed} L{level}: the lit window at {:.1}, seen across the void, is not baked: {names:?}",
                    o.y0
                );
                assert!(
                    lit("tower_reveal_far"),
                    "s{seed} L{level}: the lit window at {:.1}, seen across the void, has no lit reveal: {names:?}",
                    o.y0
                );
                assert!(
                    !names.iter().any(|n| n.starts_with("tower_") && n != "tower_stairwell_far" && n != "tower_reveal_far"),
                    "s{seed} L{level}: {names:?}"
                );
            } else {
                near += 1;
                for want in ["tower_reveal", "tower_frame_lit", "tower_glass", "tower_flight", "tower_stairwell"] {
                    assert!(lit(want), "s{seed} L{level}: the lit window at {:.1} has no {want}: {names:?}", o.y0);
                }
                assert!(!lit("tower_stairwell_far"));
                assert!(!lit("tower_reveal_far"));
            }
        }
        // the first lit window over the door is always near a walk
        let first = tower.openings.iter().find(|o| o.lit.is_some()).expect("a lit window");
        assert_ne!(g.opening_lod(tower, first), Lod::Far, "s{seed} L{level}: the window over the door is across the void");
        assert!(near >= 1, "s{seed} L{level}: no lit window of the tower near a walk");
        let (dx, dz) = (DIRS[tower.side][0] as f64, DIRS[tower.side][1] as f64);
        println!(
            "s{seed} L{level}: the tower's {} lit windows: {near} near a walk, {far} across the void; {dark} dark; its face at ({:.2}, {:.2}) looking ({dx:+.0}, {dz:+.0}), the door's floor at {:.2}, the first lit window {:.2}..{:.2}",
            near + far,
            g.wx(tower.tile.0) + dx * CELL / 2.0,
            g.wz(tower.tile.1) + dz * CELL / 2.0,
            g.floor_y_of(plan.exit.0, plan.exit.1),
            first.y0,
            first.y1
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

/// Where a world point falls in a `w` x `h` frame of the camera at
/// (x, y, z, yaw, pitch) with a vertical field of view of `fov` (radians):
/// the inverse of `game::debug::sight::Eye::ray`
fn project(p: [f64; 3], cam: [f64; 5], fov: f64, w: usize, h: usize) -> (f64, f64) {
    let (sp, cp) = cam[4].dsin_cos();
    let (sy, cy) = cam[3].dsin_cos();
    let d = [p[0] - cam[0], p[1] - cam[1], p[2] - cam[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let (fwd, right, up) = ([-cp * sy, sp, -cp * cy], [cy, 0.0, -sy], [sp * sy, cp, sp * cy]);
    let t = (fov / 2.0).dtan();
    let df = dot(d, fwd);
    let (cx, cyv) = (dot(d, right) / df / (t * w as f64 / h as f64), dot(d, up) / df / t);
    ((cx + 1.0) * w as f64 / 2.0 - 0.5, (1.0 - cyv) * h as f64 / 2.0 - 0.5)
}

#[test]
fn a_lit_tower_window_near_a_walk_is_not_a_flat_rectangle() {
    let dir = format!("{}/facade", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the test's folder");
    for (seed, level) in [(7, 2), (4242, 1)] {
        let g = floor(seed, level);
        let tower = g.facade.iter().find(|c| c.tower).expect("the door's tower");
        // the lowest lit window: the one over the door
        let o: &Opening = tower.openings.iter().find(|o| o.lit.is_some()).expect("a lit window");
        assert_ne!(g.opening_lod(tower, o), Lod::Far, "s{seed} L{level}: the window over the door is across the void");
        let (dx, dz) = (DIRS[tower.side][0] as f64, DIRS[tower.side][1] as f64);
        let mid = (g.wx(tower.tile.0) + dx * CELL / 2.0, g.wz(tower.tile.1) + dz * CELL / 2.0);
        // a walker three metres before the face, looking up at the window
        let out = 3.0;
        let (x, z) = (mid.0 + dx * out, mid.1 + dz * out);
        let y = g.floor_y_at(x, z) + EYE;
        let cam = [x, y, z, dx.datan2(dz), ((o.y0 + o.y1) / 2.0 - y).datan2(out)];
        let out_cmd = Command::new(env!("CARGO_BIN_EXE_backrooms"))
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
                &format!("pane:{:.4},{:.4},{:.4},{:.5},{:.5}", cam[0], cam[1], cam[2], cam[3], cam[4]),
            ])
            .output()
            .expect("backrooms runs");
        assert!(out_cmd.status.success(), "s{seed} L{level}: {}", String::from_utf8_lossy(&out_cmd.stderr));
        let (w, h, px) = read_png(&format!("{dir}/L{level}/census/pane.png"));
        // the leaf's middle at the glass, clear of the frame's bars: its
        // four corners in the frame, then every pixel inside them
        let (right, glass) = ((dz, -dx), GLASS_Z);
        let corner = |s: f64, yy: f64| {
            project(
                [mid.0 + right.0 * s + dx * glass, yy, mid.1 + right.1 * s + dz * glass],
                cam,
                g.camera.camera().fov * std::f64::consts::PI / 180.0,
                w,
                h,
            )
        };
        let quad = [corner(-0.30, o.y0 + 0.20), corner(0.30, o.y0 + 0.20), corner(0.30, o.y0 + 0.76), corner(-0.30, o.y0 + 0.76)];
        let (x0, x1) = quad.iter().map(|p| p.0).fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b), a.1.max(b)));
        let (y0, y1) = quad.iter().map(|p| p.1).fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b), a.1.max(b)));
        let inside = |px: f64, py: f64| {
            let side = |i: usize| {
                let (a, b) = (quad[i], quad[(i + 1) % 4]);
                (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0)
            };
            (0..4).all(|i| side(i) > 0.0) || (0..4).all(|i| side(i) < 0.0)
        };
        let mut lum: Vec<u32> = vec![];
        let mut mint = 0usize;
        for py in y0.floor().max(0.0) as usize..(y1.ceil() as usize).min(h) {
            for px_i in x0.floor().max(0.0) as usize..(x1.ceil() as usize).min(w) {
                if !inside(px_i as f64 + 0.5, py as f64 + 0.5) {
                    continue;
                }
                let (r, g, b) = (px[(py * w + px_i) * 3] as i32, px[(py * w + px_i) * 3 + 1] as i32, px[(py * w + px_i) * 3 + 2] as i32);
                lum.push(((2126 * r + 7152 * g + 722 * b) / 10000) as u32);
                // the tower's pale mint: green over red and over blue
                if g - r >= 18 && g - b >= 10 && g >= 90 {
                    mint += 1;
                }
            }
        }
        lum.sort_unstable();
        let n = lum.len();
        assert!(n > 1500, "s{seed} L{level}: the pane is not in the frame ({n} px inside {quad:?})");
        let at = |q: f64| lum[(q * n as f64) as usize];
        let p50 = at(0.5);
        // one flat colour: most of the pane within a few levels of its middle
        let flat = lum.iter().filter(|&&v| (v as i32 - p50 as i32).abs() <= 6).count() as f64 / n as f64;
        // and what is in it: the stair, the darker paint, the dirt on the glass
        let spread = at(0.8) as i32 - at(0.2) as i32;
        let mint = mint as f64 / n as f64;
        println!(
            "s{seed} L{level}: the pane over the door from 3 m: {n} px, luma p5 {} p20 {} p50 {p50} p80 {} p95 {}; {flat:.2} flat, {spread} levels between its fifths, {mint:.2} pale mint",
            at(0.05),
            at(0.2),
            at(0.8),
            at(0.95)
        );
        assert!(flat <= 0.30, "s{seed} L{level}: the pane is one flat colour ({flat:.2} of it within 6 levels of {p50})");
        // (the quad is on the pane: most of it is the tower's light)
        assert!(mint >= 0.30, "s{seed} L{level}: the pane is only {mint:.2} pale mint");
    }
}

#[test]
fn the_facade_is_the_same_on_every_build() {
    let a = floor(4242, 1).facade;
    let b = floor(4242, 1).facade;
    assert_eq!(a, b);
}
