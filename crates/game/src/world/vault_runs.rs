//! The vaults' pipe run (`docs/plan/FACILITY.md` F11, the developer's
//! answers, *The facility's runs*; `assets/src/props/plant_run/`): along a
//! gallery's wall just under the springing of its arch, a 6 in main and a 3
//! in line on wall brackets (a slotted-channel arm on a post bolted up the
//! wall to the springing, every 3 m), the length of the gallery from
//! end wall to end wall, as a long gallery carries its services along its
//! haunch (`docs/research/facility.md` 2.2, 7.1); across the mouths of its
//! side passages (no bracket there: a 6 in pipe spans a passage). Each
//! pipe carries its legend in the era's scheme and rusts at its joints and
//! clamps (`world::steel_paint`), bare of both in a vault left empty. Where an
//! end of the gallery is open its pipes turn up into the arch.
//!
//! Laid with the vault's arch (`Game::lay_vaults`), from its plan and a
//! stream of its own (`VAULT_RUN_SALT`): no draw of the level's or the
//! vault's own stream moves. Nothing of it hangs (the vault's wrong thing is
//! what hangs, `world::vaults`); its cobwebs on the run's side reach down
//! only to the pipes.

use crate::base::rng::SplitMix64;
use crate::prelude::*;
use crate::visuals::lighting::RF_MOSS;
use crate::visuals::prop_look::settle_material;
use crate::world::plant_runs::turn;
use crate::world::steel_paint::{MARK_SALT, PipeLay, vault_services};
use crate::world::vaults::{ArchGeom, Vault};

/// The vault runs' own stream
const VAULT_RUN_SALT: u64 = 0x2C9E_A417_05D3_6B8F;
/// The main's and the line's outside radii: 6 in and 3 in (6.625 and 3.5 in
/// across)
const PIPE_R: [f64; 2] = [0.0841, 0.0445];
/// Brackets no further apart than a 3 in line's supports (10 ft)
const BRACKET_EVERY: f64 = 3.0;
/// A bracket's arm out from the wall
const ARM: f64 = 0.50;
/// A slotted channel's depth (`Run__strut`)
const STRUT: f64 = 0.041;
/// The main's top under the springing (m): room for the cobwebs in the
/// corner above to reach down to it
const UNDER: f64 = 0.15;
/// Nothing of it lower than this (m)
const LOWEST: f64 = 2.6;
/// A pipe's length between grooved couplings (21 ft)
const PIPE_LENGTH: f64 = 6.4;
/// The share of vaults with a run
const RUN_SHARE: f64 = 0.8;

/// A vault's run as laid: its side (across, +1 or -1) and the main's top,
/// for its cobwebs
#[derive(Clone, Copy, Debug)]
pub struct VaultRun {
    pub side: f64,
    pub top: f64,
}

impl Game {
    /// A vault's run along its springing (see the module), if it has one
    pub(crate) fn lay_vault_run(&mut self, v: &Vault, a: &ArchGeom) -> Option<VaultRun> {
        let mut sm = SplitMix64::new(self.current_seed, VAULT_RUN_SALT ^ (v.zone as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if sm.next() >= RUN_SHARE {
            return None;
        }
        let side = if sm.next() < 0.5 { 1.0 } else { -1.0 };
        // a side the moss has not papered, its floor and its wall (the
        // placement question: pipes over the Lobby's paper read as two
        // stories), else the other, else none
        let g = v.g;
        let tile_at = |aa: i32, c: i32| if g.along_x { (aa, c) } else { (c, aa) };
        let papered =
            |(x, z): (i32, i32)| self.in_grid(x, z) && self.region_info[self.region_map[self.t_idx(x, z)] as usize].flags & RF_MOSS != 0;
        let side_ok = |sd: f64| {
            let (c_in, c_out) = if sd > 0.0 { (g.c1, g.c1 + 1) } else { (g.c0, g.c0 - 1) };
            (g.a0..=g.a1).all(|aa| !papered(tile_at(aa, c_in)) && !papered(tile_at(aa, c_out)))
        };
        let side = if side_ok(side) {
            side
        } else if side_ok(-side) {
            -side
        } else {
            return None;
        };
        let up = Vec3::new(0.0, 1.0, 0.0);
        // out of the wall, into the gallery; along it, u = up x n
        let n = if a.along_x { Vec3::new(0.0, 0.0, -side) } else { Vec3::new(-side, 0.0, 0.0) };
        let u = up.crossed(n);
        let forward = if a.along_x { u.x > 0.0 } else { u.z > 0.0 };
        let (start, len) = if forward { (a.lo, a.hi - a.lo) } else { (a.hi, a.hi - a.lo) };
        let face = a.mid + side * a.half;
        let at = |along: f64, across: f64, y: f64| -> Vec3 {
            let (pu, pc) = (start + if forward { along } else { -along }, face - side * across);
            if a.along_x { Vec3::new(pu, y, pc) } else { Vec3::new(pc, y, pu) }
        };
        let spring = a.y_at(a.half);
        let y_arm = spring - UNDER - 2.0 * PIPE_R[0];
        if y_arm - STRUT < LOWEST {
            return None;
        }
        let mid = at(len / 2.0, 0.3, 0.0);
        self.place_by_layout("plant_run", "springing", mid.x, mid.z)?;
        let bare = self.purpose_label_at(mid.x, mid.z) == "empty";
        // its ends: into a whole end wall, or turned up into the arch where
        // the gallery goes on
        let closed_at = |aa: i32| (g.c0..=g.c1).all(|c| self.is_wall_tile(tile_at(aa, c).0, tile_at(aa, c).1));
        let (lo_closed, hi_closed) = (closed_at(g.a0 - 1), closed_at(g.a1 + 1));
        let closed = if forward { [lo_closed, hi_closed] } else { [hi_closed, lo_closed] };
        // the mouths of its side passages on the run's side, along it (no
        // wall there to bolt a bracket to)
        let side_c = if side > 0.0 { g.c1 + 1 } else { g.c0 - 1 };
        let mouths: Vec<(f64, f64)> = (g.a0..=g.a1)
            .filter(|&aa| !self.is_wall_tile(tile_at(aa, side_c).0, tile_at(aa, side_c).1))
            .map(|aa| {
                let (w0, w1) = (a.lo + (aa - g.a0) as f64 * CELL, a.lo + (aa - g.a0 + 1) as f64 * CELL);
                if forward { (w0 - a.lo, w1 - a.lo) } else { (a.hi - w1, a.hi - w0) }
            })
            .collect();
        let brackets: Vec<f64> = {
            let k = ((len - 1.0) / BRACKET_EVERY).ceil().max(1.0) as usize;
            (0..=k)
                .map(|i| 0.5 + (len - 1.0) * i as f64 / k as f64)
                .map(|b| match mouths.iter().find(|&&(m0, m1)| b > m0 - 0.15 && b < m1 + 0.15) {
                    // (to the nearer side of the mouth)
                    Some(&(m0, m1)) => {
                        if b - m0 < m1 - b {
                            m0 - 0.25
                        } else {
                            m1 + 0.25
                        }
                    }
                    None => b,
                })
                .filter(|&b| b > 0.3 && b < len - 0.3)
                .collect()
        };
        let (mut struts, mut pipes, mut elbows, mut couplings, mut clamps) = (vec![], vec![], vec![], vec![], vec![]);
        // each bracket: its arm, on a post bolted up the wall to the
        // springing
        let post = (y_arm - STRUT - 0.04, spring - 0.03);
        for &b in &brackets {
            struts.push(Mat4::compose(&at(b, ARM / 2.0, y_arm), &turn(u, up, n), &Vec3::new(1.0, 1.0, ARM)));
            struts.push(Mat4::compose(
                &at(b, STRUT, (post.0 + post.1) / 2.0),
                &turn(n.crossed(up), n, up),
                &Vec3::new(1.0, 1.0, post.1 - post.0),
            ));
        }
        // the pipes on the arms, the main nearer the wall
        let mut ms = SplitMix64::new(self.current_seed, MARK_SALT ^ VAULT_RUN_SALT ^ v.zone as u64);
        // (liquids only: `steel_paint::VAULT_MAINS`)
        let carry = vault_services(&mut ms);
        let mut lays = vec![];
        let mut across = 0.08;
        for (kind, &pr) in PIPE_R.iter().enumerate() {
            let c = across + pr;
            across = c + pr + 0.09;
            let yc = y_arm + pr;
            // straight from end to end: into a closed end's wall, or to its
            // elbow up into the arch
            let bend = 2.6 * pr;
            let a0 = if closed[0] { -0.02 } else { 0.4 + bend };
            let a1 = if closed[1] { len + 0.02 } else { len - 0.4 - bend };
            pipes.push((kind, Mat4::compose(&at(a0, c, yc), &turn(u, up, n), &Vec3::new(a1 - a0, pr, pr))));
            let arch_y = a.y_at(a.half - c);
            for (k, e_at, dir) in [(0, a0, -u), (1, a1, u)] {
                if closed[k] {
                    continue;
                }
                elbows.push((kind, Mat4::compose(&at(e_at, c, yc), &turn(dir, up, dir.crossed(up)), &Vec3::new(pr, pr, pr))));
                let riser_at = if k == 0 { e_at - bend } else { e_at + bend };
                let rise = arch_y + 0.03 - (yc + bend);
                if rise > 0.0 {
                    pipes.push((kind, Mat4::compose(&at(riser_at, c, yc + bend), &turn(up, -u, n), &Vec3::new(rise, pr, pr))));
                }
            }
            // its grooved couplings, clear of the brackets' clamps
            let mut joints = vec![];
            let mut cp = a0.max(0.0) + PIPE_LENGTH * (0.3 + 0.4 * sm.next());
            while cp < a1 - 0.4 {
                let here = match brackets.iter().find(|&&b| (b - cp).abs() < 0.25) {
                    Some(&b) => b + 0.35,
                    None => cp,
                };
                if here < a1 - 0.2 {
                    couplings.push(Mat4::compose(&at(here, c, yc), &turn(u, up, n), &Vec3::new(pr, pr, pr)));
                    joints.push(here);
                }
                cp += PIPE_LENGTH;
            }
            for &b in &brackets {
                clamps.push(Mat4::compose(&at(b, c, yc), &turn(u, up, n), &Vec3::new(pr, pr, pr)));
            }
            let (service, flows) = carry[kind];
            if !bare {
                lays.push(PipeLay {
                    origin: at(0.0, c, yc),
                    u,
                    n,
                    r: pr,
                    a0: a0.max(0.0),
                    a1: a1.min(len),
                    joints,
                    clamps: brackets.clone(),
                    service,
                    forward: flows,
                    seed: (v.zone as u64).wrapping_mul(0x9E37_79B9) ^ VAULT_RUN_SALT ^ kind as u64,
                });
            }
        }
        let part = |name: &str| crate::assets::props::prop_part_as_modelled(name).unwrap_or_else(|| panic!("no prop part {name}"));
        let galv = lambert!({ color: 0x656b6b });
        settle_material(&galv);
        self.add_instanced(&part("Run__strut"), &galv, &struts, &|m: &Mat4| *m);
        self.add_instanced(&part("Run__clamp"), &galv, &clamps, &|m: &Mat4| *m);
        // the pipes in their primer, the couplings' dull orange (`world::lining`)
        for (kind, colour) in [(0usize, 0x5d5a52u32), (1, 0x6b665b)] {
            let mat = lambert!({ color: colour });
            settle_material(&mat);
            let pick = |v: &[(usize, Mat4)]| v.iter().filter(|(k, _)| *k == kind).map(|(_, m)| *m).collect::<Vec<Mat4>>();
            self.add_instanced(&part("Run__pipe"), &mat, &pick(&pipes), &|m: &Mat4| *m);
            self.add_instanced(&part("Run__elbow"), &mat, &pick(&elbows), &|m: &Mat4| *m);
        }
        let iron = lambert!({ color: 0x523322 });
        settle_material(&iron);
        self.add_instanced(&part("Run__coupling"), &iron, &couplings, &|m: &Mat4| *m);
        self.paint_pipes(&lays);
        Some(VaultRun { side, top: y_arm + 2.0 * PIPE_R[0] })
    }
}
