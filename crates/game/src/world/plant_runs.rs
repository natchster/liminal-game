//! A plant's runs where they are not the Utility Halls' (`docs/plan/FACILITY.md`
//! F11, the developer's answers, *The facility's runs*;
//! `assets/src/props/plant_run/`): in a bare Habitable Zone hall, a
//! galvanised duct of the era and a cable tray beside it, hung from the slab
//! mid-bay between two rows of its columns (where a flat slab's services are
//! routed, clear of its capitals and its lamps' stems), the length of the bay
//! and on into its walls, as a duct goes through one (`docs/research/facility.md`
//! 7.2, 7.3).
//!
//! Architecture, laid once the floor has settled (`Game::lay_plant_runs`,
//! after the halls' capitals), from the floor as it stands and a stream of
//! its own (`PLANT_SALT`): nothing drawn from the level's stream. None where
//! the moss has papered a hall (the Lobby's look); through a hall left
//! empty as through any other (a run is the plant's, not the room's).

use crate::base::rng::SplitMix64;
use crate::level::archgen::ray_axis;
use crate::placers::kit::canvas_tex_opt;
use crate::prelude::*;
use crate::visuals::lighting::RF_MOSS;
use crate::visuals::prop_look::{PropBox, settle_material};
use crate::world::halls::HALL;

/// The runs' own stream
const PLANT_SALT: u64 = 0x91A7_0C3E_5D2B_7F14;
/// A duct of the era, 30 x 18 in, its sections 7 ft 10 in (`Duct__section`)
pub const DUCT_W: f64 = 0.762;
pub const DUCT_H: f64 = 0.457;
pub const DUCT_L: f64 = 2.39;
/// Its top under the slab (its trapezes' rods above it)
pub const DUCT_DROP: f64 = 0.32;
/// A 24 in tray, its rails 4 in, its sections 10 ft (`Tray__rails`)
pub const TRAY_W: f64 = 0.61;
pub const TRAY_H: f64 = 0.102;
pub const TRAY_L: f64 = 3.05;
/// Its top under the slab
pub const TRAY_DROP: f64 = 0.42;
/// From the duct's middle to the tray's, across the run
const TRAY_OFF: f64 = DUCT_W / 2.0 + 0.12 + TRAY_W / 2.0;
/// Half the run's footprint across, duct and tray and their rods (m)
const FOOT: f64 = TRAY_OFF + TRAY_W / 2.0 + 0.1;
/// A slab this high or more carries them (the halls are 5.4-7.6 m)
const MIN_CEIL: f64 = 5.0;
/// A bay's run this many tiles long or more
const MIN_TILES: i32 = 4;
/// A lamp's stem, or a thing hung from the slab, no nearer the run's
/// footprint than this (m)
const CLEAR: f64 = 0.45;
/// A lamp's stem no nearer the run's footprint than this (m): the halls'
/// lamp rows hang 2 m off a bay's middle (the review: a cord by the tray)
const LAMP_CLEAR: f64 = 0.75;
/// How far an open end may go on, through the next hall under one slab, to
/// a wall (tiles)
const REACH: f64 = 16.0;

/// One run along a bay, in world metres: its line from `a` to `b` (level,
/// along x or z) at the slab's `ceil`, the tile edge it follows
struct Bay {
    a: (f64, f64),
    b: (f64, f64),
    along_x: bool,
    ceil: f64,
    /// its ends open (no wall there: the next hall goes on), where it turns
    /// up into the slab
    open: [bool; 2],
}

thread_local! {
    static GALV: [std::cell::OnceCell<Tex>; 2] = const { [std::cell::OnceCell::new(), std::cell::OnceCell::new()] };
    static MESH: [std::cell::OnceCell<Tex>; 2] = const { [std::cell::OnceCell::new(), std::cell::OnceCell::new()] };
}

/// A duct's galvanised face, u along a section (its slip joints at 0 and
/// 1), v across a face: the zinc's spangle gone dull and mottled, darker
/// where hands and years have been (its joints and its corners' locks),
/// white rust in streaks, rust where the coat failed first: at the joints'
/// laps and the corners (`docs/research/facility.md` 7.4); `rust`: none in
/// a hall left empty (an empty room has none of F11's decay: the
/// developer's answer, *The facility's runs*)
fn galv_tex(rust: bool) -> Tex {
    GALV.with(|c| {
        c[rust as usize]
            .get_or_init(|| {
                canvas_tex_opt(1024, 256, false, move |ctx, w, h| {
                    let mut sm = SplitMix64::new(0x6A1F, 0xD0C7);
                    ctx.set_fill_style("#8a8c88");
                    ctx.fill_rect(0, 0, w, h);
                    // spangle: the zinc's crystals, a patchwork a shade apart
                    for _ in 0..900 {
                        let (x, y, r) = (sm.next() * w, sm.next() * h, 4.0 + sm.next() * 14.0);
                        ctx.set_fill_style(if sm.next() < 0.5 { "rgba(160,162,158,0.10)" } else { "rgba(70,72,70,0.10)" });
                        ctx.begin_path();
                        ctx.move_to(x - r, y);
                        ctx.line_to(x, y - r * 0.7);
                        ctx.line_to(x + r, y);
                        ctx.line_to(x, y + r * 0.7);
                        ctx.close_path();
                        ctx.fill();
                    }
                    // dulled in broad clouds
                    for _ in 0..40 {
                        let (x, y, r) = (sm.next() * w, sm.next() * h, 30.0 + sm.next() * 120.0);
                        let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
                        gr.add_color_stop(0.0, if sm.next() < 0.5 { "rgba(58,60,58,0.16)" } else { "rgba(170,170,164,0.08)" });
                        gr.add_color_stop(1.0, "rgba(0,0,0,0)");
                        ctx.set_fill_style(&gr);
                        ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
                    }
                    // white rust in runs across the face
                    for _ in 0..30 {
                        let (x, y) = (sm.next() * w, sm.next() * h);
                        ctx.set_fill_style("rgba(196,196,188,0.18)");
                        ctx.fill_rect(x, y, 1.5 + sm.next() * 3.0, 10.0 + sm.next() * 50.0);
                    }
                    // the joints and the corners darker, rust come through at
                    // their laps
                    for (x0, x1) in [(0.0, 0.035), (0.965, 1.0)] {
                        let gr = ctx.create_linear_gradient(w * x0, 0, w * x1, 0);
                        let (a, b) = if x0 == 0.0 {
                            ("rgba(40,40,36,0.55)", "rgba(40,40,36,0)")
                        } else {
                            ("rgba(40,40,36,0)", "rgba(40,40,36,0.55)")
                        };
                        gr.add_color_stop(0.0, a);
                        gr.add_color_stop(1.0, b);
                        ctx.set_fill_style(&gr);
                        ctx.fill_rect(w * x0, 0, w * (x1 - x0), h);
                    }
                    for (y0, y1) in [(0.0, 0.05), (0.95, 1.0)] {
                        ctx.set_fill_style("rgba(44,44,40,0.25)");
                        ctx.fill_rect(0, h * y0, w, h * (y1 - y0));
                    }
                    for _ in 0..if rust { 260 } else { 0 } {
                        let x = if sm.next() < 0.5 { sm.next() * w * 0.04 } else { w - sm.next() * w * 0.04 };
                        let y = if sm.next() < 0.6 {
                            sm.next() * h
                        } else if sm.next() < 0.5 {
                            sm.next() * h * 0.06
                        } else {
                            h - sm.next() * h * 0.06
                        };
                        ctx.set_fill_style(match (sm.next() * 4.0) as i32 {
                            0 => "rgba(98,62,38,0.9)",
                            1 => "rgba(74,48,32,0.9)",
                            _ => "rgba(84,56,36,0.7)",
                        });
                        let d = 1.0 + sm.next() * 3.0;
                        ctx.fill_rect(x, y, d, d * (0.6 + sm.next()));
                    }
                    // stains run from the joints across the faces
                    for _ in 0..if rust { 14 } else { 0 } {
                        let x = if sm.next() < 0.5 { w * 0.03 } else { w * 0.97 };
                        let y = sm.next() * h;
                        let len = w * (0.02 + sm.next() * 0.08);
                        let dir = if x < w * 0.5 { 1.0 } else { -1.0 };
                        let gr = ctx.create_linear_gradient(x, y, x + dir * len, y);
                        gr.add_color_stop(0.0, "rgba(84,56,36,0.45)");
                        gr.add_color_stop(1.0, "rgba(84,56,36,0)");
                        ctx.set_fill_style(&gr);
                        ctx.fill_rect(x.min(x + dir * len), y, len, 1.0 + sm.next() * 2.0);
                    }
                })
            })
            .clone()
    })
}

/// A tray's floor of expanded metal: its diamonds (cut out) about 50 by 25
/// mm, the strands between them galvanised and dulled, u along the 10 ft
/// section and v across its 24 in
fn mesh_tex(rust: bool) -> Tex {
    MESH.with(|c| {
        c[rust as usize]
            .get_or_init(|| {
                canvas_tex_opt(1024, 256, false, move |ctx, w, h| {
                    let mut sm = SplitMix64::new(0x3E5A, 0xD1A3);
                    ctx.clear_rect(0, 0, w, h);
                    // (3.05 m along, 0.6 m across: a diamond 50 x 25 mm)
                    let (dx, dz) = (w * 0.05 / 3.05, h * 0.025 / 0.6);
                    let strand = 1.4;
                    ctx.set_stroke_style("rgba(124,126,122,1)");
                    ctx.set_line_width(strand);
                    let rows = (h / dz).ceil() as i32 + 1;
                    let cols = (w / dx).ceil() as i32 + 1;
                    for j in -1..rows {
                        for i in -1..cols {
                            let cx = i as f64 * dx + if j % 2 == 0 { 0.0 } else { dx / 2.0 };
                            let cy = j as f64 * dz / 2.0;
                            ctx.begin_path();
                            ctx.move_to(cx - dx / 2.0, cy);
                            ctx.line_to(cx, cy - dz / 2.0);
                            ctx.line_to(cx + dx / 2.0, cy);
                            ctx.line_to(cx, cy + dz / 2.0);
                            ctx.close_path();
                            ctx.stroke();
                        }
                    }
                    // dust and rust on the strands, here and there
                    for _ in 0..200 {
                        let (x, y) = (sm.next() * w, sm.next() * h);
                        ctx.set_fill_style(if !rust || sm.next() < 0.7 { "rgba(96,94,88,1)" } else { "rgba(88,58,38,1)" });
                        ctx.fill_rect(x, y, 1.0 + sm.next() * 2.0, 1.0);
                    }
                })
            })
            .clone()
    })
}

/// The turn of a frame's axes (right-handed: x × y = z; a left-handed one
/// is a reflection, which no turn is)
pub(crate) fn turn(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    let c = x.crossed(y);
    assert!(c.dot(&z) > 0.99, "a left-handed frame");
    let mut m = Mat4::IDENTITY;
    m.make_basis(&x, &y, &z);
    let mut q = Quat::IDENTITY;
    q.set_from_rotation_matrix(&m);
    q
}

impl Game {
    /// The plant's runs (see the module)
    pub fn lay_plant_runs(&mut self, props: &[PropBox]) {
        self.lay_hall_runs(props);
        // the Electrical Station's walls (`world::station_runs`)
        self.lay_station_runs(props);
    }

    /// The bare hall floor tile at (x, z): its slab's height
    fn hall_floor(&self, x: i32, z: i32) -> Option<f64> {
        if !self.in_grid(x, z) || self.is_wall_tile(x, z) {
            return None;
        }
        let t = self.t_idx(x, z);
        let l = self.layout.as_ref()?;
        let zn = &l.zones[l.zone_of[t] as usize];
        if zn.arch != HALL || self.region_info[self.region_map[t] as usize].flags & RF_MOSS != 0 {
            return None;
        }
        Some(self.tile_ceil[t] as f64)
    }

    /// Each hall's bays: the tile edges between two rows (or columns) of its
    /// floor that run unbroken `MIN_TILES` or more under one slab (a row of
    /// columns breaks a line every three tiles, so only a bay's middle runs
    /// so long), along its longer side
    fn hall_bays(&self) -> Vec<(usize, Bay)> {
        let Some(l) = self.layout.as_ref() else { return vec![] };
        let mut bays = vec![];
        for (zi, zn) in l.zones.iter().enumerate() {
            if zn.arch != HALL {
                continue;
            }
            let along_x = zn.x1 - zn.x0 >= zn.z1 - zn.z0;
            let (o0, o1, i0, i1) = if along_x { (zn.z0, zn.z1, zn.x0, zn.x1) } else { (zn.x0, zn.x1, zn.z0, zn.z1) };
            for o in o0..o1 {
                let mut k = i0;
                while k <= i1 {
                    let tile = |i: i32, oo: i32| if along_x { (i, oo) } else { (oo, i) };
                    let both = |i: i32| -> Option<f64> {
                        let (x0, z0) = tile(i, o);
                        let (x1, z1) = tile(i, o + 1);
                        let (a, b) = (self.hall_floor(x0, z0)?, self.hall_floor(x1, z1)?);
                        ((a - b).abs() < 1e-3 && a >= MIN_CEIL).then_some(a)
                    };
                    let Some(ceil) = both(k) else {
                        k += 1;
                        continue;
                    };
                    let mut e = k;
                    while e < i1 && both(e + 1).is_some_and(|c| (c - ceil).abs() < 1e-3) {
                        e += 1;
                    }
                    if e - k + 1 >= MIN_TILES {
                        // its line on the edge between the two rows, from wall
                        // face to wall face at the duct's height
                        let edge = (o + 1) as f64;
                        let y = ceil - DUCT_DROP - DUCT_H / 2.0;
                        let Some(s) = self.solids.as_ref() else { return vec![] };
                        let (lo_dir, hi_dir) = if along_x { (1, 0) } else { (3, 2) };
                        let (u0, v0) = if along_x { (k as f64 + 0.5, edge + 1e-3) } else { (edge + 1e-3, k as f64 + 0.5) };
                        let (u1, v1) = if along_x { (e as f64 + 0.5, edge + 1e-3) } else { (edge + 1e-3, e as f64 + 0.5) };
                        let back = ray_axis(s, u0, v0, lo_dir, 3.0, y);
                        let on = ray_axis(s, u1, v1, hi_dir, 3.0, y);
                        // (into the wall a hand's breadth: a duct goes through
                        // one; where no wall stands within half a tile, the
                        // hall goes on into the next: it stops short of the
                        // edge and turns up into the slab, so no two halls'
                        // runs cross)
                        // (an open end goes on to a wall where the halls run on
                        // under one slab; else it stops short and turns up)
                        let goes_on = |from: f64, dir: f64, d: f64| -> bool {
                            let n_t = d.ceil() as i32;
                            (1..=n_t).all(|j| {
                                let i = (from + dir * j as f64).floor() as i32;
                                // (its two rows, and a row either side clear of
                                // columns: the next hall's grid may stand
                                // otherwise than its own, and a column 2 m off
                                // would meet its tray)
                                [tile(i, o - 1), tile(i, o), tile(i, o + 1), tile(i, o + 2)].iter().all(|&(x, z)| {
                                    if !self.in_grid(x, z) {
                                        return false;
                                    }
                                    let t = self.t_idx(x, z);
                                    (self.is_wall_tile(x, z) && j == n_t)
                                        || (self.layout.as_ref().is_some_and(|l| l.zones[l.zone_of[t] as usize].arch == HALL)
                                            && (self.tile_ceil[t] as f64 - ceil).abs() < 1e-3
                                            && self.region_info[self.region_map[t] as usize].flags & RF_MOSS == 0)
                                })
                            })
                        };
                        let fix = |d: f64, from: f64, dir: f64, dir_i: usize, uu: f64, vv: f64| -> (bool, f64) {
                            if d <= 0.6 {
                                return (false, d + 0.02);
                            }
                            let far = ray_axis(s, uu, vv, dir_i, REACH, y);
                            if far.is_finite() && far <= REACH && goes_on(from, dir, far) { (false, far + 0.02) } else { (true, 0.35) }
                        };
                        let (o0_, back) = fix(back, k as f64 + 0.5, -1.0, lo_dir, u0, v0);
                        let (o1_, on) = fix(on, e as f64 + 0.5, 1.0, hi_dir, u1, v1);
                        let open = [o0_, o1_];
                        let (a, b) = if along_x {
                            (
                                (self.wx(0) + (u0 - back - 0.5) * CELL, (edge - 0.5) * CELL + self.wz(0)),
                                (self.wx(0) + (u1 + on - 0.5) * CELL, (edge - 0.5) * CELL + self.wz(0)),
                            )
                        } else {
                            (
                                ((edge - 0.5) * CELL + self.wx(0), self.wz(0) + (v0 - back - 0.5) * CELL),
                                ((edge - 0.5) * CELL + self.wx(0), self.wz(0) + (v1 + on - 0.5) * CELL),
                            )
                        };
                        bays.push((zi, Bay { a, b, along_x, ceil, open }));
                    }
                    k = e + 1;
                }
            }
        }
        bays
    }

    /// The halls' ducts and trays (see the module)
    fn lay_hall_runs(&mut self, props: &[PropBox]) {
        let bays = self.hall_bays();
        if bays.is_empty() {
            return;
        }
        let up = Vec3::new(0.0, 1.0, 0.0);
        let (mut ducts, mut traps, mut rods, mut rails, mut floors, mut cables, mut struts) =
            (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let mut caps: Vec<Mat4> = vec![];
        // whether each duct, cap and tray floor laid is rusted (its hall not
        // left empty), alongside them
        let (mut ducts_rust, mut caps_rust, mut floors_rust): (Vec<bool>, Vec<bool>, Vec<bool>) = (vec![], vec![], vec![]);
        // (no two in one hall cross: one axis a hall; at most two bays a hall)
        let mut per_zone: std::collections::BTreeMap<usize, usize> = Default::default();
        // each run laid: its hall, its line's offset across (x or z), and its
        // footprint (x0, z0, x1, z1)
        let mut laid: Vec<(usize, f64, [f64; 4])> = vec![];
        for (zi, bay) in &bays {
            let n_here = per_zone.entry(*zi).or_default();
            if *n_here >= 2 {
                continue;
            }
            let (ax, az) = bay.a;
            let (bx, bz) = bay.b;
            let (mx, mz) = ((ax + bx) / 2.0, (az + bz) / 2.0);
            // (a hall's bays are 12 m apart: two runs side by side no nearer
            // than half that, where a hall has no columns to keep them so)
            let offset = if bay.along_x { az } else { ax };
            // its footprint, duct and tray either side, and none crossing or
            // crowding another's (a run may go on past its own hall)
            let rect = if bay.along_x {
                [ax.min(bx) - 0.3, az - FOOT, ax.max(bx) + 0.3, az + FOOT]
            } else {
                [ax - FOOT, az.min(bz) - 0.3, ax + FOOT, az.max(bz) + 0.3]
            };
            let crowds = |r: &[f64; 4]| {
                let grow = 4.5 - FOOT;
                let a = [rect[0] - grow, rect[1] - grow, rect[2] + grow, rect[3] + grow];
                a[0] < r[2] && r[0] < a[2] && a[1] < r[3] && r[1] < a[3]
            };
            if laid.iter().any(|(z, o, r)| (*z == *zi && (o - offset).abs() < 6.0) || crowds(r)) {
                continue;
            }
            let mut sm =
                SplitMix64::new(self.current_seed, PLANT_SALT ^ ((self.t_idx(self.tx(mx), self.tz(mz)) as u64).wrapping_mul(0x9E37_79B9)));
            if sm.next() < 0.35 {
                continue;
            }
            let pick = sm.next();
            let (duct, tray) = if pick < 0.6 {
                (true, true)
            } else if pick < 0.85 {
                (true, false)
            } else {
                (false, true)
            };
            let side = if sm.next() < 0.5 { 1.0 } else { -1.0 };
            let u = if bay.along_x { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, 1.0) };
            // (across it, so that u, up, n are a right-handed frame: u x up = n;
            // a left-handed one is a reflection, and its turn turned every
            // section across its run)
            let n = u.crossed(up);
            let len = if bay.along_x { bx - ax } else { bz - az };
            let at = |along: f64, across: f64, y: f64| Vec3::new(ax + u.x * along + n.x * across, y, az + u.z * along + n.z * across);
            // its footprint clear of lamps' stems and things hung from the slab
            let foot = |across: f64, half: f64| -> bool {
                let ok_panel = !self.panels.iter().any(|p| {
                    let (dx, dz) = (p.wx - mx, p.wz - mz);
                    let (al, ac) = (dx * u.x + dz * u.z, dx * n.x + dz * n.z);
                    al.abs() < len / 2.0 + LAMP_CLEAR && (ac - across).abs() < half + LAMP_CLEAR
                });
                let ok_props = !props.iter().any(|pb| {
                    let bb = &pb.bb;
                    if bb.max.y < bay.ceil - 1.2 {
                        return false;
                    }
                    let (cx, cz) = ((bb.min.x + bb.max.x) / 2.0 - mx, (bb.min.z + bb.max.z) / 2.0 - mz);
                    let (al, ac) = (cx * u.x + cz * u.z, cx * n.x + cz * n.z);
                    al.abs() < len / 2.0 + CLEAR && (ac - across).abs() < half + CLEAR + 0.5
                });
                ok_panel && ok_props
            };
            let tray_across = side * TRAY_OFF;
            let duct = duct && foot(0.0, DUCT_W / 2.0);
            let tray = tray && foot(tray_across, TRAY_W / 2.0);
            if (!duct && !tray) || self.place_by_layout("plant_run", "hall", mx, mz).is_none() {
                continue;
            }
            *n_here += 1;
            laid.push((*zi, offset, rect));
            let rust = self.purpose_label_at(mx, mz) != "empty";
            if duct {
                let y_top = bay.ceil - DUCT_DROP;
                let y_mid = y_top - DUCT_H / 2.0;
                let mut along = 0.0;
                while along < len - 1e-6 {
                    let l = (len - along).min(DUCT_L);
                    ducts.push(Mat4::compose(&at(along, 0.0, y_mid), &turn(u, up, n), &Vec3::new(l / DUCT_L, 1.0, 1.0)));
                    along += DUCT_L;
                }
                // where an end is open, it turns up into the slab: a section
                // standing on its end beside it (its face over the duct's)
                let y_bot = y_top - DUCT_H;
                let rise = bay.ceil + 0.02 - y_bot;
                for (k, at_end) in [(0, -DUCT_H / 2.0 - 0.004), (1, len + DUCT_H / 2.0 + 0.004)] {
                    if bay.open[k] {
                        ducts.push(Mat4::compose(
                            &at(at_end, 0.0, y_bot),
                            &turn(up, u, up.crossed(u)),
                            &Vec3::new(rise / DUCT_L, 1.0, 1.0),
                        ));
                        // (its foot closed by a cap, a sheet folded over it)
                        caps.push(Mat4::compose(
                            &at(at_end, 0.0, y_bot - 0.004),
                            &turn(u, up, n),
                            &Vec3::new(DUCT_H + 0.008, 0.008, DUCT_W + 0.008),
                        ));
                    }
                }
                // a trapeze at each joint, its rods to the slab
                // (3 mm under the duct's face: a face against a face of
                // another stuff is one face to the eye, the coplanar's 2 mm)
                let y_trap = y_top - DUCT_H - 0.003;
                let mut j = 0.15;
                while j < len {
                    let p = at(j, 0.0, y_trap);
                    traps.push(Mat4::compose(&p, &turn(u, up, n), &Vec3::new(1.0, 1.0, 1.0)));
                    for e in [-0.45, 0.45] {
                        let q = at(j, e, 0.0);
                        rods.push((q.x, q.z, y_trap - 0.01, bay.ceil));
                    }
                    j += DUCT_L;
                }
            }
            if tray {
                let y_top = bay.ceil - TRAY_DROP;
                let y0 = y_top - TRAY_H;
                let mut along = 0.0;
                while along < len - 1e-6 {
                    let l = (len - along).min(TRAY_L);
                    let m = Mat4::compose(&at(along, tray_across, y0), &turn(u, up, n), &Vec3::new(l / TRAY_L, 1.0, 1.0));
                    rails.push(m);
                    floors.push(m);
                    along += TRAY_L;
                }
                // its cables, two lays of them, a metre a piece
                let mut c = 0.0;
                while c < len - 1e-6 {
                    let l = (len - c).min(1.0);
                    for off in [-0.13, 0.13] {
                        cables.push(Mat4::compose(&at(c, tray_across + off, y0 + 0.008), &turn(u, up, n), &Vec3::new(l, 1.0, 1.0)));
                    }
                    c += 1.0;
                }
                // where an end is open its cables turn up into the slab
                let rise = bay.ceil + 0.02 - (y0 + 0.02);
                for (k, at_end, dir) in [(0, 0.0, -1.0), (1, len, 1.0)] {
                    if bay.open[k] {
                        let along_dir = Vec3::new(u.x * dir, 0.0, u.z * dir);
                        let side_ax = along_dir.crossed(up);
                        for off in [-0.13, 0.13] {
                            cables.push(Mat4::compose(
                                &at(at_end, tray_across + off, y0 + 0.02),
                                &turn(up, Vec3::new(-along_dir.x, 0.0, -along_dir.z), side_ax),
                                &Vec3::new(rise, 1.0, 1.0),
                            ));
                        }
                    }
                }
                // its strut trapezes at each splice, their rods to the slab
                let mut j = 0.1;
                while j < len {
                    let p = at(j, tray_across, y0 - 0.001);
                    struts.push(Mat4::compose(&p, &turn(u, up, n), &Vec3::new(1.0, 1.0, TRAY_W + 0.1)));
                    for e in [-(TRAY_W / 2.0 + 0.03), TRAY_W / 2.0 + 0.03] {
                        let q = at(j, tray_across + e, 0.0);
                        rods.push((q.x, q.z, y0 - 0.042, bay.ceil));
                    }
                    j += TRAY_L;
                }
            }
            ducts_rust.resize(ducts.len(), rust);
            caps_rust.resize(caps.len(), rust);
            floors_rust.resize(floors.len(), rust);
        }
        let part = |name: &str| crate::assets::props::prop_part_as_modelled(name).unwrap_or_else(|| panic!("no prop part {name}"));
        let split =
            |v: &[Mat4], f: &[bool], want: bool| -> Vec<Mat4> { v.iter().zip(f).filter(|(_, r)| **r == want).map(|(m, _)| *m).collect() };
        for rust in [true, false] {
            let galv = lambert!({ map: &galv_tex(rust) });
            settle_material(&galv);
            self.add_instanced(&part("Duct__section"), &galv, &split(&ducts, &ducts_rust, rust), &|m: &Mat4| *m);
            let geo = self.unit_box_geo.clone();
            self.add_instanced(&geo, &galv, &split(&caps, &caps_rust, rust), &|m: &Mat4| *m);
            let mesh = lambert!({ map: &mesh_tex(rust), alphaTest: 0.3, side: DoubleSide });
            settle_material(&mesh);
            self.add_instanced(&part("Tray__floor"), &mesh, &split(&floors, &floors_rust, rust), &|m: &Mat4| *m);
        }
        let steel = lambert!({ color: 0x4d4e4a });
        settle_material(&steel);
        self.add_instanced(&part("Duct__trapeze"), &steel, &traps, &|m: &Mat4| *m);
        let tray_galv = lambert!({ color: 0x6a6f6e });
        settle_material(&tray_galv);
        self.add_instanced(&part("Tray__rails"), &tray_galv, &rails, &|m: &Mat4| *m);
        let pvc = lambert!({ color: 0x1e1f1f });
        settle_material(&pvc);
        self.add_instanced(&part("Run__cables"), &pvc, &cables, &|m: &Mat4| *m);
        self.add_instanced(&part("Run__strut"), &tray_galv, &struts, &|m: &Mat4| *m);
        if !rods.is_empty() {
            let geo = self.unit_box_geo.clone();
            let mat = self.mats.metal.clone();
            self.add_instanced(&geo, &mat, &rods, &|&(x, z, y0, y1): &(f64, f64, f64, f64)| {
                Mat4::compose(&Vec3::new(x, (y0 + y1) / 2.0, z), &Quat::IDENTITY, &Vec3::new(0.01, (y1 - y0).max(0.01), 0.01))
            });
        }
    }
}
