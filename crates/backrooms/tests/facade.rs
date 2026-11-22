//! The Building's windows made real (`world::facade`,
//! `docs/design/MEGASTRUCTURE.md` design 3). Every face of the Well's block
//! toward the well has its skin and its windows where the photograph had
//! them (a tile wide, a storey high, its window in the middle); a storey's
//! place on a face is a door's or a window's, never both: nothing that
//! stands on a face (a door, its plate, a painted number, a lamp, a line of
//! washing) is ever in front of a window; behind every window the mass is
//! drawn back, so its opening is an opening; the door's tower has its lit
//! windows where the door's lights are, on every floor of the Building; and
//! the facade is the same on every build.
//!
//!   cargo test --release -p backrooms --test facade -- --nocapture
mod common;

use game::Game;
use game::debug::things;
use game::level::archgen::DIRS;
use game::level::building::{STOREY, door_lights};
use game::prelude::CELL;
use game::world::facade::{Column, OPEN_H, OPEN_W, OPEN_Y, SKIN, TOWER_W};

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

#[test]
fn the_facade_is_the_same_on_every_build() {
    let a = floor(4242, 1).facade;
    let b = floor(4242, 1).facade;
    assert_eq!(a, b);
}
