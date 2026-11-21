//! The Electrical Station's runs (`docs/plan/FACILITY.md` F11, the developer's
//! answers, *The facility's runs*; `assets/src/props/plant_run/`): along its
//! brick corridors' walls under the slab, a ladder tray of cables on
//! slotted-channel arms, a bank of black-enamelled rigid conduits clamped to
//! the same posts, or both, as a cable tunnel's walls carry them
//! (`docs/research/facility.md` 7.3). A tray runs from wall to wall; a run
//! goes on across the mouth of a side passage to where its wall goes on; a
//! conduit goes into the brick of a wall across its way (the wiring behind
//! every wall, `LORE.md`), or, where the wall it runs on ends, into a pull
//! box (the playtest: a run stopping where its wall stops read as cut off);
//! now and then the bank's lowest drops to an enclosed switch.
//!
//! Architecture, laid once the floor has settled (`Game::lay_plant_runs`),
//! from the floor as it stands and a stream of its own (`STATION_SALT`):
//! nothing drawn from the level's stream. None where the moss has papered a
//! corridor; through one left empty as through any other, its boxes bare of
//! rust and no switch there (an empty room has nothing else of F11's).

use crate::base::rng::SplitMix64;
use crate::level::archgen::{BOX_FLOOR, BOX_VOID, DIRS, ray_axis};
use crate::placers::kit::canvas_tex_opt;
use crate::prelude::*;
use crate::visuals::lighting::RF_MOSS;
use crate::visuals::prop_look::{PropBox, settle_material};
use crate::world::plant_runs::turn;

/// The Electrical Station's archetype
const STATION: &str = "electrical";
/// The runs' own stream
const STATION_SALT: u64 = 0x5E7A_710C_D0A1_3B29;
/// Rigid conduits' outside radii: 3/4, 1, 1 1/2 and 2 in (a pipe's outside
/// diameter, 26.7, 33.4, 48.3 and 60.3 mm)
const CONDUIT_R: [f64; 4] = [0.0134, 0.0167, 0.0241, 0.0302];
/// A conduit's length (10 ft), a coupling at each joint
const LENGTH: f64 = 3.05;
/// Posts no further apart than a 3/4 in conduit's supports (10 ft)
const POST_EVERY: f64 = 2.4;
/// A slotted channel's depth (`Run__strut`)
const STRUT: f64 = 0.041;
/// The ladder tray (`Run__tray`): between its rails, their height
const LADDER_W: f64 = 0.305;
const LADDER_H: f64 = 0.092;
/// A tray's arm out from the wall
const ARM: f64 = 0.40;
/// Trays in tiers 12 in apart (the 1958 drawing)
const TIER: f64 = 0.305;
/// Nothing on a wall's run lower than this (a person's headroom beside it)
const LOWEST: f64 = 2.05;
/// How far out of the wall a run stands at most: an arm and a margin
const DEPTH: f64 = 0.46;
/// A stretch of wall this long or more carries a run (m)
const MIN_LEN: f64 = 3.0;
/// Short of a wall's open end (a doorway, a corner turned outward)
const TRIM: f64 = 0.3;
/// A pull box (`Station__pullBox`), 16 x 20 x 6 in
const PULL_BOX: (f64, f64, f64) = (0.406, 0.508, 0.152);
/// An enclosed switch (`Station__switch`), a 60 A heavy-duty one's 9 x 17
/// 1/2 x 6 3/8 in, its top
const SWITCH: (f64, f64, f64) = (0.229, 0.445, 0.162);
const SWITCH_TOP: f64 = 1.78;

/// A straight stretch of the Station's wall, in world metres: its face at
/// the stretch's start `o`, along it `u` and out of it `n` (u = up × n),
/// `len` along at the slab's `ceil`
struct Stretch {
    o: (f64, f64),
    u: Vec3,
    n: Vec3,
    len: f64,
    ceil: f64,
    /// each end closed by a wall across the way (the run goes into it), else
    /// open (the wall it runs on ends there)
    closed: [bool; 2],
    /// its seed: its first tile and its wall's side
    seed: u64,
}

/// What may stand in a run's way: the things on the Station's floor tall
/// enough to meet one, and its lamps (x, z)
struct Near<'a> {
    props: Vec<&'a PropBox>,
    lamps: Vec<(f64, f64)>,
}

thread_local! {
    static ENAMEL: [std::cell::OnceCell<Tex>; 2] = const { [std::cell::OnceCell::new(), std::cell::OnceCell::new()] };
}

/// A box's grey enamel, box-mapped (each face the whole picture): dust
/// settled toward the top, the coat chipped at the edges and corners where it
/// is thinnest and rust come through there and run down from them
/// (`docs/research/facility.md` 7.4); `worn`: none of it in a room left
/// empty (its decay is F11's dressing)
fn enamel_tex(worn: bool) -> Tex {
    ENAMEL.with(|c| {
        c[worn as usize]
            .get_or_init(|| {
                canvas_tex_opt(256, 256, false, move |ctx, w, h| {
                    let mut sm = SplitMix64::new(0x0E4A, 0x3E1D);
                    ctx.set_fill_style("#696d68");
                    ctx.fill_rect(0, 0, w, h);
                    // the enamel's own unevenness, brushed on
                    for _ in 0..60 {
                        let (x, y, r) = (sm.next() * w, sm.next() * h, 10.0 + sm.next() * 40.0);
                        let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
                        gr.add_color_stop(0.0, if sm.next() < 0.5 { "rgba(60,62,58,0.12)" } else { "rgba(140,142,136,0.08)" });
                        gr.add_color_stop(1.0, "rgba(0,0,0,0)");
                        ctx.set_fill_style(&gr);
                        ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
                    }
                    // dust settled toward the top (v = 0 is its top)
                    let gr = ctx.create_linear_gradient(0, 0, 0, h * 0.35);
                    gr.add_color_stop(0.0, "rgba(120,114,100,0.22)");
                    gr.add_color_stop(1.0, "rgba(120,114,100,0)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(0, 0, w, h * 0.35);
                    // the edges darker with handling and grime
                    for (x, y, ww, hh) in [(0.0, 0.0, w, 6.0), (0.0, h - 6.0, w, 6.0), (0.0, 0.0, 6.0, h), (w - 6.0, 0.0, 6.0, h)] {
                        ctx.set_fill_style("rgba(40,40,36,0.25)");
                        ctx.fill_rect(x, y, ww, hh);
                    }
                    if !worn {
                        return;
                    }
                    // chips at the edges, the primer and rust under them
                    for _ in 0..140 {
                        let edge = (sm.next() * 4.0) as i32;
                        let t = sm.next();
                        let d = sm.next() * sm.next() * 14.0;
                        let (x, y) = match edge {
                            0 => (t * w, d),
                            1 => (t * w, h - d),
                            2 => (d, t * h),
                            _ => (w - d, t * h),
                        };
                        let s = 1.0 + sm.next() * 4.0;
                        ctx.set_fill_style(match (sm.next() * 3.0) as i32 {
                            0 => "rgba(96,60,36,0.9)",
                            1 => "rgba(70,46,30,0.9)",
                            _ => "rgba(120,98,80,0.8)",
                        });
                        ctx.fill_rect(x - s / 2.0, y - s / 2.0, s, s * (0.5 + sm.next()));
                    }
                    // a few runs of rust down from the chips at the top
                    for _ in 0..7 {
                        let x = sm.next() * w;
                        let l = h * (0.08 + sm.next() * 0.3);
                        let gr = ctx.create_linear_gradient(x, 4.0, x, 4.0 + l);
                        gr.add_color_stop(0.0, "rgba(92,58,34,0.45)");
                        gr.add_color_stop(1.0, "rgba(92,58,34,0)");
                        ctx.set_fill_style(&gr);
                        ctx.fill_rect(x, 4.0, 1.0 + sm.next() * 2.0, l);
                    }
                })
            })
            .clone()
    })
}

impl Game {
    /// The Station's floor tile at (x, z), not papered: its slab's height
    fn station_floor(&self, x: i32, z: i32) -> Option<f64> {
        if !self.in_grid(x, z) || self.is_wall_tile(x, z) {
            return None;
        }
        let t = self.t_idx(x, z);
        let l = self.layout.as_ref()?;
        let zn = &l.zones[l.zone_of[t] as usize];
        if zn.arch != STATION || self.region_info[self.region_map[t] as usize].flags & RF_MOSS != 0 {
            return None;
        }
        Some(self.tile_ceil[t] as f64)
    }

    /// Whether a box in the world, (x0, z0, x1, z1) from `y0` to `y1`,
    /// meets nothing: no solid but the floor's, no thing put on the floor,
    /// no lamp
    fn station_clear(&self, near: &Near, r: [f64; 4], y0: f64, y1: f64) -> bool {
        let Some(s) = self.solids.as_ref() else { return false };
        let (u0, v0, u1, v1) = (self.to_u(r[0]), self.to_v(r[1]), self.to_u(r[2]), self.to_v(r[3]));
        for tz in v0.floor() as i32..=v1.floor() as i32 {
            for tx in u0.floor() as i32..=u1.floor() as i32 {
                let Some(t) = s.tile_of(tx as f64, tz as f64) else { continue };
                for k in s.start[t]..s.start[t + 1] {
                    let o = s.items[k as usize] as usize * 8;
                    let b = |i: usize| s.boxes[o + i] as f64;
                    if matches!(b(7) as i32, BOX_VOID | BOX_FLOOR) {
                        continue;
                    }
                    if b(0) < u1 && b(2) > u0 && b(1) < v1 && b(3) > v0 && b(4) < y1 && b(5) > y0 {
                        return false;
                    }
                }
            }
        }
        let m = 0.05;
        let props_clear = !near.props.iter().any(|p| {
            let bb = &p.bb;
            bb.min.x < r[2] + m && bb.max.x > r[0] - m && bb.min.z < r[3] + m && bb.max.z > r[1] - m && bb.max.y > y0 - m && bb.min.y < y1
        });
        let lamps_clear = !near.lamps.iter().any(|&(x, z)| x > r[0] - 0.3 && x < r[2] + 0.3 && z > r[1] - 0.3 && z < r[3] + 0.3);
        props_clear && lamps_clear
    }

    /// The Station's straight walls a run may follow: the stretches of a
    /// corridor's wall, one face, under one slab, with nothing standing or
    /// hung in the run's room along it, `MIN_LEN` or more
    fn station_walls(&self, near: &Near) -> Vec<Stretch> {
        let Some(s) = self.solids.as_ref() else { return vec![] };
        let up = Vec3::new(0.0, 1.0, 0.0);
        let (gw, gh) = (self.w, self.h);
        let mut out = vec![];
        for (d, &[dx, dz]) in DIRS.iter().enumerate() {
            // the wall toward d; the stretch runs across it
            let along_x = dx == 0;
            let sgn = (dx + dz) as f64;
            let (n_outer, n_inner) = if along_x { (gh, gw) } else { (gw, gh) };
            for o in 0..n_outer {
                let tile = |i: i32| if along_x { (i, o) } else { (o, i) };
                let (lo_dir, hi_dir) = if along_x { (1, 0) } else { (3, 2) };
                // just off a face `f` from the middle of tile `i`, across
                let off = |i: i32, f: f64| -> f64 {
                    let (x, z) = tile(i);
                    (if along_x { z as f64 + 0.5 } else { x as f64 + 0.5 }) + sgn * (f - 0.05 / CELL)
                };
                // from tile `i`'s middle toward `dir` along it, a wall across
                // the way within the tile, the same from the run's foot to its
                // top (not a lintel): how far, in tiles
                let across_wall = |i: i32, f: f64, dir: usize, ceil: f64| -> Option<f64> {
                    let c = off(i, f);
                    let (u, v) = if along_x { (i as f64 + 0.5, c) } else { (c, i as f64 + 0.5) };
                    let hi = ray_axis(s, u, v, dir, 1.0, ceil - 0.1);
                    let ok = hi <= 0.5 + 1e-3
                        && [LOWEST, SWITCH_TOP - SWITCH.1].iter().all(|&y| (ray_axis(s, u, v, dir, 1.0, y) - hi).abs() < 1e-3);
                    ok.then_some(hi)
                };
                // in front of a face `f` of tile `i`, from `a0` to `a1` along (in
                // tiles), the run's room clear from under it to the slab
                let room = |i: i32, f: f64, a0: f64, a1: f64, ceil: f64| -> bool {
                    let c = off(i, f) + sgn * 0.05 / CELL;
                    let (c0, c1) =
                        ((c - sgn * DEPTH / CELL).min(c - sgn * 0.005 / CELL), (c - sgn * DEPTH / CELL).max(c - sgn * 0.005 / CELL));
                    let r = if along_x {
                        [
                            self.wx(0) + (a0 - 0.5) * CELL,
                            self.wz(0) + (c0 - 0.5) * CELL,
                            self.wx(0) + (a1 - 0.5) * CELL,
                            self.wz(0) + (c1 - 0.5) * CELL,
                        ]
                    } else {
                        [
                            self.wx(0) + (c0 - 0.5) * CELL,
                            self.wz(0) + (a0 - 0.5) * CELL,
                            self.wx(0) + (c1 - 0.5) * CELL,
                            self.wz(0) + (a1 - 0.5) * CELL,
                        ]
                    };
                    self.station_clear(near, r, LOWEST - 0.1, ceil - 0.02)
                };
                // the tile's face toward its wall (in tiles from its middle,
                // across), and its slab; `clip`: the tile's end toward it a
                // wall across the way (a corner, where a run goes into it)
                let face = |i: i32, clip: Option<usize>| -> Option<(f64, f64)> {
                    let (x, z) = tile(i);
                    let ceil = self.station_floor(x, z)?;
                    if !self.in_grid(x + dx, z + dz) || !self.is_wall_tile(x + dx, z + dz) {
                        return None;
                    }
                    let t = self.t_idx(x, z);
                    if self.barricades.iter().any(|b| b.tile == t) || self.blast_doors.iter().any(|b| b.tile == t) {
                        return None;
                    }
                    let (u, v) = (x as f64 + 0.5, z as f64 + 0.5);
                    // one face from the switch's foot to the slab
                    let f = ray_axis(s, u, v, d, 1.0, ceil - 0.1);
                    if f > 0.5 + 1e-3 || [LOWEST, SWITCH_TOP - SWITCH.1].iter().any(|&y| (ray_axis(s, u, v, d, 1.0, y) - f).abs() > 1e-4) {
                        return None;
                    }
                    // the run's room along it clear (to the wall across, at a
                    // corner)
                    let (mut a0, mut a1) = (i as f64, i as f64 + 1.0);
                    if let Some(dir) = clip {
                        let t = across_wall(i, f, dir, ceil)? - 0.005 / CELL;
                        if dir == lo_dir {
                            a0 = i as f64 + 0.5 - t;
                        } else {
                            a1 = i as f64 + 0.5 + t;
                        }
                    }
                    room(i, f, a0, a1, ceil).then_some((f, ceil))
                };
                // a side opening's mouth in the wall at tile `i` (its wall
                // there gone), the run's room across it clear at its face `f`
                let gap = |i: i32, f: f64, ceil: f64| -> bool {
                    let (x, z) = tile(i);
                    let t = self.t_idx(x, z);
                    self.station_floor(x, z).is_some_and(|c| (c - ceil).abs() < 1e-3)
                        && self.in_grid(x + dx, z + dz)
                        && !self.is_wall_tile(x + dx, z + dz)
                        && !self.barricades.iter().any(|b| b.tile == t)
                        && !self.blast_doors.iter().any(|b| b.tile == t)
                        && room(i, f, i as f64, i as f64 + 1.0, ceil)
                };
                let mut i = 0;
                while i < n_inner {
                    // (a stretch may begin in a corner)
                    let Some((f, ceil)) = face(i, None).or_else(|| face(i, Some(lo_dir))) else {
                        i += 1;
                        continue;
                    };
                    let same = |r: Option<(f64, f64)>| r.is_some_and(|(f2, c2)| (f2 - f).abs() < 1e-4 && (c2 - ceil).abs() < 1e-3);
                    let mut e = i;
                    let mut cornered = false;
                    loop {
                        while e + 1 < n_inner && same(face(e + 1, None)) {
                            e += 1;
                        }
                        // on across a side opening's mouth to where its wall
                        // goes on (as a tray spans 10 ft between supports; the
                        // playtest: a run stopping where a wall stops was cut off)
                        if e + 2 < n_inner && gap(e + 1, f, ceil) {
                            if same(face(e + 2, None)) {
                                e += 2;
                                continue;
                            }
                            if same(face(e + 2, Some(hi_dir))) {
                                e += 2;
                                cornered = true;
                            }
                        }
                        break;
                    }
                    // (and end in one)
                    if !cornered && e + 1 < n_inner && same(face(e + 1, Some(hi_dir))) {
                        e += 1;
                    }
                    let first = i;
                    i = e + 1;
                    // its ends: a wall across the way within the end tile closes
                    // it; else it is open (the wall it runs on ends, or a lintel
                    // crosses), short of where it ends
                    let end = |k: i32, dir: usize| -> (bool, f64) {
                        if let Some(t) = across_wall(k, f, dir, ceil) {
                            return (true, t);
                        }
                        let c = off(k, f);
                        let (u, v) = if along_x { (k as f64 + 0.5, c) } else { (c, k as f64 + 0.5) };
                        let t = [ceil - 0.1, LOWEST].iter().map(|&y| ray_axis(s, u, v, dir, 1.0, y)).fold(0.5, f64::min);
                        (false, t)
                    };
                    let (c_lo, t_lo) = end(first, lo_dir);
                    let (c_hi, t_hi) = end(e, hi_dir);
                    // in world metres along the axis
                    let base = if along_x { self.wx(0) } else { self.wz(0) };
                    let a_lo = base + (first as f64 - t_lo) * CELL + if c_lo { 0.0 } else { TRIM };
                    let a_hi = base + (e as f64 + t_hi) * CELL - if c_hi { 0.0 } else { TRIM };
                    let len = a_hi - a_lo;
                    if len < MIN_LEN {
                        continue;
                    }
                    let face_w = if along_x { self.wz(0) } else { self.wx(0) } + (off(first, f) + sgn * 0.05 / CELL - 0.5) * CELL;
                    let n = Vec3::new(-dx as f64, 0.0, -dz as f64);
                    let u = up.crossed(n);
                    let forward = if along_x { u.x > 0.0 } else { u.z > 0.0 };
                    let (start, closed) = if forward { (a_lo, [c_lo, c_hi]) } else { (a_hi, [c_hi, c_lo]) };
                    let o = if along_x { (start, face_w) } else { (face_w, start) };
                    let (fx, fz) = tile(first);
                    let seed = (self.t_idx(fx, fz) as u64 * 4 + d as u64).wrapping_mul(0x9E37_79B9);
                    out.push(Stretch { o, u, n, len, ceil, closed, seed });
                }
            }
        }
        out
    }

    /// The Station's runs on its walls (see the module)
    pub(crate) fn lay_station_runs(&mut self, props: &[PropBox]) {
        // (only what stands in the Station high enough to meet a run or a
        // switch, and its lamps: every face asks; the bench, 58 ms a floor)
        let on_station = |x: f64, z: f64| self.station_floor(self.tx(x), self.tz(z)).is_some();
        let near = Near {
            props: props
                .iter()
                .filter(|p| {
                    let bb = &p.bb;
                    bb.max.y > SWITCH_TOP - SWITCH.1 - 0.2
                        && [(bb.min.x, bb.min.z), (bb.max.x, bb.min.z), (bb.min.x, bb.max.z), (bb.max.x, bb.max.z)].iter().any(|&(x, z)| {
                            on_station(x, z)
                                || on_station(x + 0.5, z)
                                || on_station(x - 0.5, z)
                                || on_station(x, z + 0.5)
                                || on_station(x, z - 0.5)
                        })
                })
                .collect(),
            lamps: self.panels.iter().map(|p| (p.wx, p.wz)).filter(|&(x, z)| on_station(x, z)).collect(),
        };
        let stretches = self.station_walls(&near);
        if stretches.is_empty() {
            return;
        }
        let up = Vec3::new(0.0, 1.0, 0.0);
        let (mut trays, mut cables, mut struts) = (vec![], vec![], vec![]);
        let (mut conduits, mut elbows, mut couplings, mut clamps) = (vec![], vec![], vec![], vec![]);
        // the boxes and switches, each with whether it is worn
        let (mut boxes, mut switches): (Vec<(Mat4, bool)>, Vec<(Mat4, bool)>) = (vec![], vec![]);
        for st in &stretches {
            let mut sm = SplitMix64::new(self.current_seed, STATION_SALT ^ st.seed);
            if sm.next() < 0.25 {
                continue;
            }
            let pick = sm.next();
            let (tray, bank_on) = if pick < 0.3 {
                (true, false)
            } else if pick < 0.65 {
                (false, true)
            } else {
                (true, true)
            };
            // a tray only from wall to wall (the playtest: one stopping where
            // its wall stops was cut off, its cables nowhere to go); a bank
            // where it cannot be
            let tray = tray && st.closed == [true, true];
            let bank_on = bank_on || !tray;
            let (u, n, len) = (st.u, st.n, st.len);
            let at =
                |along: f64, across: f64, y: f64| Vec3::new(st.o.0 + u.x * along + n.x * across, y, st.o.1 + u.z * along + n.z * across);
            // (recorded a little out from the wall, in its corridor's tile)
            let mid = at(len / 2.0, 0.2, 0.0);
            if self.place_by_layout("plant_run", "station wall", mid.x, mid.z).is_none() {
                continue;
            }
            let worn = self.purpose_label_at(mid.x, mid.z) != "empty";
            // the trays' tiers (two, 12 in apart, only under a tall slab
            // between two walls across the way), from the slab down
            let tiers = if !tray {
                0
            } else if st.ceil >= 2.85 && st.closed == [true, true] && sm.next() < 0.5 {
                2
            } else {
                1
            };
            let tray_y = |k: usize| st.ceil - 0.10 - LADDER_H - TIER * k as f64;
            // the bank under them: the bigger conduits at the top, 35 mm apart
            let top = if tiers > 0 { tray_y(tiers - 1) - 0.001 - STRUT - 0.05 } else { st.ceil - 0.10 };
            let mut bank: Vec<(f64, f64)> = vec![];
            if bank_on {
                let k = 2 + (sm.next() * 4.0) as usize;
                let mut radii: Vec<f64> = (0..k).map(|_| CONDUIT_R[((sm.next() * 4.0) as usize).min(3)]).collect();
                radii.sort_by(|a, b| b.total_cmp(a));
                let mut y = top;
                for r in radii {
                    // (no lower than a person's headroom, and never taller
                    // than its pull box takes, so every end it may have is one)
                    if y - 2.0 * r < LOWEST || top - (y - 2.0 * r) + 0.08 >= PULL_BOX.1 {
                        break;
                    }
                    bank.push((r, y - r));
                    y -= 2.0 * r + 0.035;
                }
            }
            let across = |r: f64| STRUT + 0.002 + 1.04 * r;
            // a pull box at each open end, the bank ending in its side (the
            // playtest: a bank bent into the brick where its wall stops read
            // as cut off; one ending in a box, "the wiring goes in there")
            let span = bank.first().zip(bank.last()).map(|(&(r0, y0), &(r1, y1))| (y0 + r0, y1 - r1));
            let fits = span.is_some_and(|(hi, lo)| hi - lo + 0.08 < PULL_BOX.1);
            let boxed = [fits && !st.closed[0], fits && !st.closed[1]];
            // what the posts carry reaches down to here
            let mut bottom = f64::INFINITY;
            if let Some(&(r, yc)) = bank.last() {
                bottom = yc - r - 0.03;
            }
            if tiers > 0 {
                bottom = bottom.min(tray_y(tiers - 1) - 0.001 - STRUT);
            }
            // the posts, none behind a box (it holds the bank's end)
            let box_at = |k: usize| if k == 0 { (0.05, 0.05 + PULL_BOX.0) } else { (len - 0.05 - PULL_BOX.0, len - 0.05) };
            let posts: Vec<f64> = {
                let k = ((len - 0.7) / POST_EVERY).ceil().max(1.0) as usize;
                (0..=k)
                    .map(|i| 0.35 + (len - 0.7) * i as f64 / k as f64)
                    .filter(|&p| {
                        (0..2).all(|k| {
                            let (b0, b1) = box_at(k);
                            !boxed[k] || p < b0 - 0.06 || p > b1 + 0.06
                        })
                    })
                    .collect()
            };
            if let Some((hi, lo)) = span {
                for k in (0..2).filter(|&k| boxed[k]) {
                    let (b0, b1) = box_at(k);
                    boxes.push((
                        Mat4::compose(&at((b0 + b1) / 2.0, 0.002, (hi + lo) / 2.0), &turn(u, up, n), &Vec3::new(1.0, 1.0, 1.0)),
                        worn,
                    ));
                }
            }
            let mid_t = 0.05 + LADDER_W / 2.0 + 0.003;
            // (into the walls across its ends)
            let (a0, a1) = (-0.02, len + 0.02);
            for k in 0..tiers {
                let y0 = tray_y(k);
                let mut along = a0;
                while along < a1 - 1e-6 {
                    let l = (a1 - along).min(1.0);
                    let m = Mat4::compose(&at(along, mid_t, y0), &turn(u, up, n), &Vec3::new(l, 1.0, 1.0));
                    trays.push(m);
                    cables.push(m);
                    along += 1.0;
                }
                // its arms at the posts, out from them
                for &p in &posts {
                    struts.push(Mat4::compose(&at(p, (STRUT + ARM) / 2.0, y0 - 0.001), &turn(u, up, n), &Vec3::new(1.0, 1.0, ARM - STRUT)));
                }
            }
            // now and then the bank's lowest conduit drops to a switch, in a
            // room not left empty
            let mut drop: Option<f64> = None;
            if bank.len() >= 2 && worn && len >= 4.0 && sm.next() < 0.35 {
                let &(r, yc) = bank.last().unwrap_or(&(0.0, 0.0));
                for _ in 0..4 {
                    let sx = 1.2 + sm.next() * (len - 2.4);
                    if posts.iter().any(|&p| (p - sx).abs() < SWITCH.0 / 2.0 + 0.08) || yc - 2.6 * r - SWITCH_TOP < 0.06 {
                        continue;
                    }
                    let (a, b) = (at(sx - SWITCH.0 / 2.0 - 0.02, 0.0, 0.0), at(sx + SWITCH.0 / 2.0 + 0.02, SWITCH.2 + 0.03, 0.0));
                    let r4 = [a.x.min(b.x), a.z.min(b.z), a.x.max(b.x), a.z.max(b.z)];
                    if self.station_clear(&near, r4, SWITCH_TOP - SWITCH.1 - 0.02, SWITCH_TOP + 0.02) {
                        drop = Some(sx);
                        break;
                    }
                }
            }
            let n_bank = bank.len();
            for (j, &(r, yc)) in bank.iter().enumerate() {
                let c = across(r);
                // the straight: from its start end to its far end, or to its
                // drop
                let ends = |k: usize| -> f64 {
                    if st.closed[k] {
                        if k == 0 { -0.02 } else { len + 0.02 }
                    } else if boxed[k] {
                        if k == 0 { 0.05 + PULL_BOX.0 - 0.01 } else { len - 0.05 - PULL_BOX.0 + 0.01 }
                    } else if k == 0 {
                        2.6 * r
                    } else {
                        len - 2.6 * r
                    }
                };
                let a0 = ends(0);
                let dropping = j + 1 == n_bank && drop.is_some();
                let a1 = match drop {
                    Some(sx) if dropping => sx - 2.6 * r,
                    _ => ends(1),
                };
                conduits.push(Mat4::compose(&at(a0, c, yc), &turn(u, up, n), &Vec3::new(a1 - a0, r, r)));
                // where it bends into the wall it runs on (an open end, no box)
                for k in 0..2 {
                    if st.closed[k] || boxed[k] || (k == 1 && dropping) {
                        continue;
                    }
                    let (e_at, dir) = if k == 0 { (a0, -u) } else { (a1, u) };
                    elbows.push(Mat4::compose(&at(e_at, c, yc), &turn(dir, -n, dir.crossed(-n)), &Vec3::new(r, r, r)));
                    // and on into the brick
                    let stub = c - 2.6 * r + 0.03;
                    if stub > 0.0 {
                        let along = e_at + if k == 0 { -2.6 * r } else { 2.6 * r };
                        conduits.push(Mat4::compose(&at(along, c - 2.6 * r, yc), &turn(-n, up, (-n).crossed(up)), &Vec3::new(stub, r, r)));
                    }
                }
                if let (true, Some(sx)) = (dropping, drop) {
                    // down to the switch's top, a coupling for its hub
                    elbows.push(Mat4::compose(&at(a1, c, yc), &turn(u, -up, u.crossed(-up)), &Vec3::new(r, r, r)));
                    let y_e = yc - 2.6 * r;
                    conduits.push(Mat4::compose(&at(sx, c, y_e), &turn(-up, u, n), &Vec3::new(y_e - SWITCH_TOP, r, r)));
                    couplings.push(Mat4::compose(&at(sx, c, SWITCH_TOP + 1.3 * r), &turn(-up, u, n), &Vec3::new(r, r, r)));
                    switches.push((
                        Mat4::compose(&at(sx, 0.002, SWITCH_TOP - SWITCH.1 / 2.0), &turn(u, up, n), &Vec3::new(1.0, 1.0, 1.0)),
                        worn,
                    ));
                }
                // a coupling every length, clear of the posts' clamps
                let mut cp = a0 + LENGTH * (0.3 + 0.4 * sm.next());
                while cp < a1 - 0.15 {
                    let here = match posts.iter().find(|&&p| (p - cp).abs() < 0.12) {
                        Some(&p) => p + 0.15,
                        None => cp,
                    };
                    if here < a1 - 0.1 {
                        couplings.push(Mat4::compose(&at(here, c, yc), &turn(u, up, n), &Vec3::new(r, r, r)));
                    }
                    cp += LENGTH;
                }
                for &p in &posts {
                    if p > a0 + 0.05 && p < a1 - 0.05 {
                        clamps.push(Mat4::compose(&at(p, c, yc), &turn(u, n, u.crossed(n)), &Vec3::new(r, r, r)));
                    }
                }
            }
            // the posts, from under what they carry to the slab
            if bottom.is_finite() {
                let (y0, y1) = (bottom, st.ceil - 0.03);
                for &p in &posts {
                    struts.push(Mat4::compose(&at(p, STRUT, (y0 + y1) / 2.0), &turn(n.crossed(up), n, up), &Vec3::new(1.0, 1.0, y1 - y0)));
                }
            }
        }
        let part = |name: &str| crate::assets::props::prop_part_as_modelled(name).unwrap_or_else(|| panic!("no prop part {name}"));
        // galvanised steel, dulled; old cables; rigid conduit's black enamel
        let galv = lambert!({ color: 0x656b6b });
        settle_material(&galv);
        self.add_instanced(&part("Run__tray"), &galv, &trays, &|m: &Mat4| *m);
        self.add_instanced(&part("Run__strut"), &galv, &struts, &|m: &Mat4| *m);
        self.add_instanced(&part("Run__clamp"), &galv, &clamps, &|m: &Mat4| *m);
        let sheath = lambert!({ color: 0x24221f });
        settle_material(&sheath);
        self.add_instanced(&part("Run__cables"), &sheath, &cables, &|m: &Mat4| *m);
        let black = lambert!({ color: 0x2c2c29 });
        settle_material(&black);
        self.add_instanced(&part("Run__pipe"), &black, &conduits, &|m: &Mat4| *m);
        self.add_instanced(&part("Run__elbow"), &black, &elbows, &|m: &Mat4| *m);
        self.add_instanced(&part("Conduit__coupling"), &black, &couplings, &|m: &Mat4| *m);
        for worn in [true, false] {
            let grey = lambert!({ map: &enamel_tex(worn) });
            settle_material(&grey);
            let pick = |v: &[(Mat4, bool)]| v.iter().filter(|(_, w)| *w == worn).map(|(m, _)| *m).collect::<Vec<Mat4>>();
            self.add_instanced(&part("Station__pullBox"), &grey, &pick(&boxes), &|m: &Mat4| *m);
            self.add_instanced(&part("Station__switch"), &grey, &pick(&switches), &|m: &Mat4| *m);
        }
    }
}
