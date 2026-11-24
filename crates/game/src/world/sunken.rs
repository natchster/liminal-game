//! Height in the rooms, as floors you walk down to (`docs/plan/FACILITY.md`
//! F15, the developer's answer). In some of the Habitable Zone's bare halls,
//! from level 9, a block of the floor is sunk: a bay 1.2-2 m down (its depth
//! a whole number of the flight's risers), its sides cast concrete, reached
//! by a short concrete stair, walkable, the creatures walking it too. One new
//! height on a floor at most: one bay, chosen after the pool (never over it)
//! and after the drops (never in a tile a drop took), from a stream of its
//! own, so no draw of the level moves.
//!
//! The bay's tiles stay floor tiles of the grid — everything that paths,
//! places or camps on open floor may, at its height — with `Game::ground`
//! giving each tile its floor (the Building's own machinery, beside the
//! rooms' walls): the bay's at −depth, the stair's tile a flight from 0 at
//! its back (the rim) to −depth at its foot. The rim is closed to the body
//! all round except the stair's mouth — nobody falls, the rooms' own rule
//! from F7 — by a strip thinner than a tile (`BOX_VOID`: it stops a body and
//! no look), and its part below the floor the rim stands on by a second
//! strip that stops a look (`BOX_WALL` up to just under 0: from the bay you
//! cannot see through the concrete, from the floor above you see over the
//! bay as over any sunken room). The flight's flanks are closed their whole
//! run: entered from its ends only, for a side step onto it part-way would
//! stand you a riser's multiples above or below where you were. Above the
//! rim, railed as a drop is, the rail opening at the stair's mouth as a
//! drop's opens for its catwalk.
//!
//! Every search over the tile grid steps only where the grounds meet
//! (`Game::bfs`), so no path, hers or a creature's, is routed across the
//! rim; the stair is the way down and back. What is drawn of the bay — its
//! sides, the flight, its rail — is laid once the floor has settled
//! (`Game::lay_sunken`); the bay's own floor is a floor tile of the hall it
//! is in, sunk with it, and the flight stands on it.

use crate::base::rng::SplitMix64;
use crate::level::archgen::{BOX_VOID, BOX_WALL, DIRS, Ground, Solids};
use crate::prelude::*;
use crate::world::arch::grime_of;
use crate::world::building::along;
use crate::world::lining::Face;

/// The bays' own stream
const SUNKEN_SALT: u64 = 0x0F15_C0DE_5EED_0A11;
/// The floors the bays are cut into: from this game level down
pub const SUNKEN_FIRST_LEVEL: i32 = 9;
/// A flight's riser (the Building's own, `world::building`)
const STEP_RISE: f64 = 0.23;
/// The flights are 6-8 risers: 1.38-1.84 m down
const STEP_MIN: u32 = 6;
const STEP_MAX: u32 = 8;
/// The rim's strips, in tile units: wide enough to stop a body, thinner
/// than anything placed
const STRIP: f64 = 0.025;
/// Below the floor the rim stands on, its face stops a look this high only
/// (just under 0, so nothing standing on the floor sees it in its way)
const RIM_LOOK_TOP: f64 = -0.05;
/// Where the rail opens for the stair: its mouth's half-width, so the rail
/// returns at its flanks
const MOUTH_HALF: f64 = 0.2;

/// One sunken bay: its tiles' block (inclusive, its stair's tile with it),
/// its depth (metres, down), and its stair — the tile the flight stands on,
/// and the `DIRS` index the flight descends toward (into the bay)
#[derive(Clone, Debug)]
pub struct Sunken {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
    pub depth: f64,
    pub stair: (i32, i32),
    pub dir: u8,
}

impl Sunken {
    /// The rim's span along one side, the stair's tile left open on it
    /// (`at` outside the span leaves it whole)
    fn spans_along(&self, lo: f64, hi: f64, at: f64) -> Vec<(f64, f64)> {
        let mut s = vec![];
        if at > lo {
            s.push((lo, at.min(hi)));
        }
        if at + 1.0 < hi {
            s.push(((at + 1.0).max(lo), hi));
        }
        if s.is_empty() {
            s.push((lo, hi));
        }
        s
    }
}

impl Game {
    /// Plan the floor's sunken bay (see the module): on the rooms' floors
    /// from `SUNKEN_FIRST_LEVEL`, in a bare hall's open floor the drops and
    /// the pool left whole, its ring the hall's floor or its columns, clear
    /// of where she comes in, the stair's landing open; at most one a
    /// floor. Fills `Game::ground` (the rooms stand on 0; the bay's floor
    /// and its flight are its only heights).
    pub fn plan_sunken(&mut self) {
        self.sunken = None;
        if self.level_num < SUNKEN_FIRST_LEVEL || self.level_scp.is_some() || self.building.is_some() || !self.ground.is_empty() {
            return;
        }
        let Some(l) = self.layout.as_ref() else { return };
        let (w, h) = (self.w, self.h);
        let zones: Vec<(usize, i32, i32, i32, i32)> = l
            .zones
            .iter()
            .enumerate()
            .filter(|(_, z)| z.arch == crate::world::halls::HALL)
            .map(|(i, z)| (i, z.x0, z.z0, z.x1, z.z1))
            .collect();
        let zone_of = l.zone_of.clone();
        let open = |g: &Game, x: i32, z: i32| x >= 0 && z >= 0 && x < w && z < h && g.tiles[(z * w + x) as usize] == 0;
        let pool = |g: &Game, x: i32, z: i32| g.pool_plan.is_some_and(|p| x >= p.x && x < p.x + p.pw && z >= p.z && z < p.z + p.ph);
        for (zi, zx0, zz0, zx1, zz1) in zones {
            let mut r = SplitMix64::new(self.current_seed, SUNKEN_SALT ^ (zi as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            if r.next() >= 0.35 {
                continue;
            }
            // the sizes it tries, larger first, and where
            let sizes: [(i32, i32); 4] = [(3, 3), (3, 2), (2, 3), (2, 2)];
            let mut found = None;
            'size: for (bw, bh) in sizes {
                let mut spots = vec![];
                for z in zz0..=zz1 - bh + 1 {
                    for x in zx0..=zx1 - bw + 1 {
                        spots.push((x, z));
                    }
                }
                // a shuffle of its own, so not always the zone's corner
                for i in (1..spots.len()).rev() {
                    let j = (r.next() * (i + 1) as f64) as usize;
                    spots.swap(i, j);
                }
                for (x, z) in spots {
                    let Some(stair) = self.bay_fits(x, z, bw, bh, zi, &zone_of, &open, &pool, &mut r) else { continue };
                    found = Some((x, z, bw, bh, stair));
                    break 'size;
                }
            }
            let Some((x, z, bw, bh, (stair, dir))) = found else { continue };
            let steps = STEP_MIN + (r.next() * (STEP_MAX - STEP_MIN + 1) as f64) as u32;
            let depth = (steps as f64 * STEP_RISE * 1000.0).round() / 1000.0;
            let bay = Sunken { x0: x, z0: z, x1: x + bw - 1, z1: z + bh - 1, depth, stair, dir };
            let mut ground = vec![Ground::floor(0.0); self.tiles.len()];
            for zz in bay.z0..=bay.z1 {
                for xx in bay.x0..=bay.x1 {
                    ground[(zz * w + xx) as usize] = Ground::floor(-depth as f32);
                }
            }
            ground[(stair.1 * w + stair.0) as usize] = Ground::stair(0.0, -depth as f32, dir);
            self.ground = ground;
            self.sunken = Some(bay);
            return;
        }
    }

    /// A block of `bw × bh` tiles at (`x`, `z`) can be the bay, and where
    /// its stair may stand: all open, the hall's (bare), its ring the hall's
    /// floor or its columns, clear of where she comes in and of the pool,
    /// and the stair's landing (the tile its flight's back stands on over
    /// the rim) open floor. → (the stair's tile, the `DIRS` index its
    /// flight descends toward)
    fn bay_fits(
        &self,
        x: i32,
        z: i32,
        bw: i32,
        bh: i32,
        zi: usize,
        zone_of: &[u8],
        open: &dyn Fn(&Game, i32, i32) -> bool,
        pool: &dyn Fn(&Game, i32, i32) -> bool,
        r: &mut SplitMix64,
    ) -> Option<((i32, i32), u8)> {
        let (w, h) = (self.w, self.h);
        // clear of the spawn (1, 1) by three tiles
        if x <= 4 && z <= 4 {
            return None;
        }
        for zz in z - 1..=z + bh {
            for xx in x - 1..=x + bw {
                if xx < 1 || zz < 1 || xx >= w - 1 || zz >= h - 1 {
                    return None;
                }
                let t = (zz * w + xx) as usize;
                if zone_of[t] as usize != zi
                    || self.region_info[self.region_map[t] as usize].flags & crate::visuals::lighting::RF_MOSS != 0
                    || pool(self, xx, zz)
                {
                    return None;
                }
                let inner = xx >= x && xx < x + bw && zz >= z && zz < z + bh;
                if inner {
                    if !open(self, xx, zz) {
                        return None;
                    }
                } else if !open(self, xx, zz) {
                    // a column: a wall tile with open floor all round it
                    let column = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(dx, dz)| {
                        open(self, xx + dx, zz + dz) || {
                            let (nx, nz) = (xx + dx, zz + dz);
                            nx >= x && nx < x + bw && nz >= z && nz < z + bh
                        }
                    });
                    if !column {
                        return None;
                    }
                }
            }
        }
        // the stair: one of the bay's rim tiles, its flight descending into
        // the bay (its top step flush with the rim, its foot at the bay's
        // floor), its landing outside it open floor (not a column: the mouth
        // must land on the hall's floor)
        let mut cands: Vec<((i32, i32), u8)> = vec![];
        for d in 0..4u8 {
            let rim: Vec<(i32, i32)> = match d {
                0 => (z..z + bh).map(|i| (x, i)).collect(),
                1 => (z..z + bh).map(|i| (x + bw - 1, i)).collect(),
                2 => (x..x + bw).map(|i| (i, z)).collect(),
                _ => (x..x + bw).map(|i| (i, z + bh - 1)).collect(),
            };
            for (sx, sz) in rim {
                let (lx, lz) = match d {
                    0 => (sx - 1, sz),
                    1 => (sx + 1, sz),
                    2 => (sx, sz - 1),
                    _ => (sx, sz + 1),
                };
                let lt = (lz * w + lx) as usize;
                if zone_of[lt] as usize == zi && self.tiles[lt] == 0 && !pool(self, lx, lz) {
                    cands.push(((sx, sz), d));
                }
            }
        }
        let pick = (r.next() * (cands.len() as f64 + 1.0)) as usize;
        cands.get(pick.min(cands.len() - 1)).copied()
    }

    /// The bay's boxes, added to the floor's own: the rim's strips (a body
    /// stopped all round except the stair's mouth; a look stopped below the
    /// floor the rim stands on) and the flight's flanks, nothing else — the
    /// bay's floor is a floor tile of the hall, the flight drawn and walked
    /// on its ramp
    pub fn sunken_solids(&self, s: Solids) -> Solids {
        let Some(b) = self.sunken.as_ref() else { return s };
        let mut boxes: Vec<f32> = Vec::with_capacity(s.count * 8 + 24 * 8);
        for k in 0..s.count {
            boxes.extend_from_slice(s.box_at(k));
        }
        let (x0, z0, x1, z1) = (b.x0 as f64, b.z0 as f64, (b.x1 + 1) as f64, (b.z1 + 1) as f64);
        let (sx, sz) = (b.stair.0 as f64, b.stair.1 as f64);
        let pad = STRIP / 2.0;
        let mut strip = |xa: f64, za: f64, xb: f64, zb: f64| {
            let (xlo, xhi) = (xa.min(xb), xa.max(xb));
            let (zlo, zhi) = (za.min(zb), za.max(zb));
            let t = (zlo.floor() * self.w as f64 + xlo.floor()).max(0.0) as f32;
            boxes.extend([
                xlo as f32 - pad as f32,
                zlo as f32 - pad as f32,
                xhi as f32 + pad as f32,
                zhi as f32 + pad as f32,
                -1.0e4,
                1.0e4,
                t,
                BOX_VOID as f32,
            ]);
            boxes.extend([
                xlo as f32 - pad as f32,
                zlo as f32 - pad as f32,
                xhi as f32 + pad as f32,
                zhi as f32 + pad as f32,
                -1.0e4,
                RIM_LOOK_TOP as f32,
                t,
                BOX_WALL as f32,
            ]);
        };
        // the four rims, each split at the stair's mouth
        for (zz, span) in [(z0, (x0, x1)), (z1, (x0, x1))] {
            let at = if sz == zz || sz + 1.0 == zz { Some(sx) } else { None };
            for (a, c) in b.spans_along(span.0, span.1, at.unwrap_or(span.0 - 1.0)) {
                strip(a, zz, c, zz);
            }
        }
        for (xx, span) in [(x0, (z0, z1)), (x1, (z0, z1))] {
            let at = if sx == xx || sx + 1.0 == xx { Some(sz) } else { None };
            for (a, c) in b.spans_along(span.0, span.1, at.unwrap_or(span.0 - 1.0)) {
                strip(xx, a, xx, c);
            }
        }
        // the flight's flanks, their whole run: entered from its ends only
        let d = b.dir as usize;
        let (fx, fz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
        if fx != 0.0 {
            let back = sx + (1.0 - fx) / 2.0;
            for zz in [sz, sz + 1.0] {
                strip(back, zz, back + fx, zz);
            }
        } else {
            let back = sz + (1.0 - fz) / 2.0;
            for xx in [sx, sx + 1.0] {
                strip(xx, back, xx, back + fz);
            }
        }
        crate::level::archgen::make_solids(s.w, s.h, s.cell, boxes)
    }

    /// Tile (`x`, `z`) is the bay's stair's: a floor tile nothing is put on
    /// (as a drop's catwalk's is)
    pub fn is_stair_tile(&self, x: i32, z: i32) -> bool {
        self.sunken.as_ref().is_some_and(|b| b.stair == (x, z))
    }

    /// What the floor's sunken bay is drawn as (see the module): its sides,
    /// its flight, its rail
    pub fn lay_sunken(&mut self) {
        let Some(b) = self.sunken.clone() else { return };
        let (w, h) = (self.w as f64, self.h as f64);
        let (x0, z0, x1, z1) = (
            (b.x0 as f64 - w / 2.0) * CELL,
            (b.z0 as f64 - h / 2.0) * CELL,
            (b.x1 as f64 + 1.0 - w / 2.0) * CELL,
            (b.z1 as f64 + 1.0 - h / 2.0) * CELL,
        );
        let t = (b.z0 * self.w + b.x0) as usize;
        let g = grime_of(&self.region_info[self.region_map[t] as usize]);
        let depth = b.depth;
        let key = format!("formwork:{g}");
        let mut sides: Vec<(String, Face)> = vec![];
        let mut steps: Vec<Mat4> = vec![];
        let mut rails: Vec<(bool, Mat4)> = vec![];
        let mut posts: Vec<crate::world::steel_paint::RailPost> = vec![];
        let into = |v: &mut Vec<(String, Face)>, k: &str| -> usize {
            match v.iter().position(|(q, _)| q == k) {
                Some(i) => i,
                None => {
                    v.push((k.to_string(), Face::default()));
                    v.len() - 1
                }
            }
        };
        // its four sides, facing in, from the floor down, the stair's tile
        // left to its flight
        let (sx, sz) = (b.stair.0 as f64, b.stair.1 as f64);
        let side = |a: Vec3, c: Vec3, n: Vec3, sides: &mut Vec<(String, Face)>, key: &str| {
            let along_uv = move |p: &Vec3| ((n.z * p.x - n.x * p.z) / 4.0, p.y / 4.0);
            let q = [Vec3::new(a.x, 0.0, a.z), Vec3::new(c.x, 0.0, c.z), Vec3::new(c.x, -depth, c.z), Vec3::new(a.x, -depth, a.z)];
            let i = into(sides, key);
            sides[i].1.quad(q, n, along_uv, None);
        };
        // (each side's span, in tile units, split at the stair's tile)
        let (tx0, tz0, tx1, tz1) = (b.x0 as f64, b.z0 as f64, (b.x1 + 1) as f64, (b.z1 + 1) as f64);
        let wpos = |u: f64, v: f64| Vec3::new((u - w / 2.0) * CELL, 0.0, (v - h / 2.0) * CELL);
        for (v, span, n) in [(tz0, (tx0, tx1), Vec3::new(0.0, 0.0, 1.0)), (tz1, (tx0, tx1), Vec3::new(0.0, 0.0, -1.0))] {
            let at = if sz == v || sz + 1.0 == v { Some(sx) } else { None };
            for (a, c) in b.spans_along(span.0, span.1, at.unwrap_or(span.0 - 1.0)) {
                side(wpos(a, v), wpos(c, v), n, &mut sides, &key);
            }
        }
        for (u, span, n) in [(tx0, (tz0, tz1), Vec3::new(1.0, 0.0, 0.0)), (tx1, (tz0, tz1), Vec3::new(-1.0, 0.0, 0.0))] {
            let at = if sx == u || sx + 1.0 == u { Some(sz) } else { None };
            for (a, c) in b.spans_along(span.0, span.1, at.unwrap_or(span.0 - 1.0)) {
                side(wpos(u, a), wpos(u, c), n, &mut sides, &key);
            }
        }
        // the stair: steps from the rim down, each a block under its tread
        // (the tread level at its back, as the Building's flights), its
        // bottom flush with the bay's floor, which the flight stands on
        {
            let d = b.dir as usize;
            let (fx, fz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
            let (cx, cz) = (sx + 0.5, sz + 0.5);
            let n = ((depth / STEP_RISE).round() as usize).max(1);
            for k in 0..n {
                let (s0, s1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                let top = -depth * s0;
                let bottom = (top - depth / n as f64 - 0.4).max(-depth);
                let sm = (s0 + s1) / 2.0 - 0.5;
                let len = CELL / n as f64;
                let (ex, ez) = ((cx + fx * sm - w / 2.0) * CELL, (cz + fz * sm - h / 2.0) * CELL);
                let (ww, dd) = if fx != 0.0 { (len, CELL) } else { (CELL, len) };
                steps.push(Mat4::compose(&Vec3::new(ex, (top + bottom) / 2.0, ez), &Quat::IDENTITY, &Vec3::new(ww, top - bottom, dd)));
            }
        }
        // the rail: round the rim on the floor's side, opening at the stair's
        // mouth, as a drop's opens for its catwalk
        {
            let off = 0.04;
            let (ex0, ez0, ex1, ez1) = (x0 - off, z0 - off, x1 + off, z1 + off);
            let stx = (sx - w / 2.0) * CELL;
            let stz = (sz - h / 2.0) * CELL;
            let half = MOUTH_HALF;
            let edge = |a: Vec3, c: Vec3, rails: &mut Vec<(bool, Mat4)>, posts: &mut Vec<crate::world::steel_paint::RailPost>| {
                let len = (c.x - a.x).dhypot(c.z - a.z);
                if len < 0.2 {
                    return;
                }
                rails.push((true, along(a, c, 1.0, 0.05, 0.05)));
                rails.push((false, along(a, c, 0.5, 0.04, 0.04)));
                rails.push((true, along(a, c, 0.0, 0.12, 0.015)));
                let k = (len / crate::world::drops::POST_EVERY).ceil().max(1.0) as usize;
                for i in 0..=k {
                    let f = i as f64 / k as f64;
                    let p = Vec3::new(a.x + (c.x - a.x) * f, 0.0, a.z + (c.z - a.z) * f);
                    let twin = posts.iter().any(|q| (q.x - p.x).abs() < 0.01 && (q.z - p.z).abs() < 0.01);
                    if !twin {
                        rails.push((false, Mat4::compose(&Vec3::new(p.x, 0.51, p.z), &Quat::IDENTITY, &Vec3::new(0.045, 1.03, 0.045))));
                    }
                    posts.push(crate::world::steel_paint::RailPost {
                        x: p.x,
                        z: p.z,
                        side: 0.045,
                        ux: (c.x - a.x) / len,
                        uz: (c.z - a.z) / len,
                        back: f * len,
                        on: (1.0 - f) * len,
                        feet: !twin,
                    });
                }
            };
            // (an end whose corner is in a wall — a pier or a column
            // filling the tile across the corner — meets it at the bay's
            // line; the rail ran short of one and ended in air, as a
            // drop's once did)
            let short = 0.005;
            for (zz, m) in [(ez0, stz), (ez1, stz + CELL)] {
                let a = if self.wall_at(ex0, zz) { x0 + short } else { ex0 };
                let c = if self.wall_at(ex1, zz) { x1 - short } else { ex1 };
                if (m - zz).abs() < 1e-6 {
                    edge(Vec3::new(a, 0.0, zz), Vec3::new(stx - half, 0.0, zz), &mut rails, &mut posts);
                    edge(Vec3::new(stx + CELL + half, 0.0, zz), Vec3::new(c, 0.0, zz), &mut rails, &mut posts);
                } else {
                    edge(Vec3::new(a, 0.0, zz), Vec3::new(c, 0.0, zz), &mut rails, &mut posts);
                }
            }
            for (xx, m) in [(ex0, stx), (ex1, stx + CELL)] {
                let a = if self.wall_at(xx, ez0) { z0 + short } else { ez0 };
                let c = if self.wall_at(xx, ez1) { z1 - short } else { ez1 };
                if (m - xx).abs() < 1e-6 {
                    edge(Vec3::new(xx, 0.0, a), Vec3::new(xx, 0.0, stz - half), &mut rails, &mut posts);
                    edge(Vec3::new(xx, 0.0, stz + CELL + half), Vec3::new(xx, 0.0, c), &mut rails, &mut posts);
                } else {
                    edge(Vec3::new(xx, 0.0, a), Vec3::new(xx, 0.0, c), &mut rails, &mut posts);
                }
            }
        }
        // the meshes
        for (k, f) in sides {
            let mat = self.arch_mat(&k);
            let m = f.mesh(&mat);
            m.user().arch = true;
            self.world.add(&m);
        }
        let unit = self.unit_box_geo.clone();
        let concrete = self.arch_mat(&format!("floor:concrete:{g}"));
        self.add_instanced(&unit, &concrete, &steps, &|m: &Mat4| *m);
        let yellow = lambert!({ color: 0x8c7a34 });
        let steel = lambert!({ color: 0x484b49 });
        crate::visuals::prop_look::settle_material(&yellow);
        crate::visuals::prop_look::settle_material(&steel);
        let ys: Vec<Mat4> = rails.iter().filter(|(y, _)| *y).map(|(_, m)| *m).collect();
        let ss: Vec<Mat4> = rails.iter().filter(|(y, _)| !*y).map(|(_, m)| *m).collect();
        self.add_instanced(&unit, &yellow, &ys, &|m: &Mat4| *m);
        self.add_instanced(&unit, &steel, &ss, &|m: &Mat4| *m);
        self.rust_rails(&posts, 0xD215_F005);
    }
}
