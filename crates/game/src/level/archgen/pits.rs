//! The facility's pit hall (`docs/plan/FACILITY.md` F9): which zone of a
//! floor becomes one, and where its tanks lie. The zone is carved as an open
//! floor; its tanks are cut into it, railed, filled and wetted by the world
//! (`world::pits`, through `world::drops`), from `pit_tanks`.

use super::{Ctx, LevelSchedule, Rect, Zone, fill_rect, make_zone};

/// The archetype a pit hall's zone is (`FACILITY_ARCHETYPES`)
pub const PITS: &str = "pits";
/// The shortest side (tiles) of a hall that can be a pit hall: two rows of
/// tanks and the floor between and round them
pub const PITS_SHORT: i32 = 9;
/// The first rooms level the deep rotation may give to the pit halls (F12:
/// game level 21; the facility's places come from game level 9, and 13 is
/// her last camp's, kept a halls floor: the developer's answer)
pub const PIT_FLOOR_FROM: i32 = 18;

/// A tank of a pit hall, in its zone's tiles (inclusive)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TankRect {
    pub x0: i32,
    pub z0: i32,
    pub x1: i32,
    pub z1: i32,
}

/// The runs of tanks across a zone's tiles `lo..=hi`, as (first tile, tiles):
/// 12 m tanks (three tiles) a 4 m walkway apart, an 8 m one where two tiles
/// are left, the rest given to the floor round them, half each side. A
/// walkway is kept inside the zone's edge at both ends (its last tile may
/// be the wall a seam puts there).
fn runs(lo: i32, hi: i32) -> Vec<(i32, i32)> {
    let (a0, a1) = (lo + 1, hi - 2);
    let mut left = a1 - a0 + 1;
    let mut sizes = vec![];
    loop {
        let gap = if sizes.is_empty() { 0 } else { 1 };
        if left - gap >= 3 {
            sizes.push(3);
            left -= gap + 3;
        } else if left - gap >= 2 {
            sizes.push(2);
            left -= gap + 2;
        } else {
            break;
        }
    }
    let mut at = a0 + left / 2;
    sizes
        .into_iter()
        .map(|s| {
            let r = (at, s);
            at += s + 1;
            r
        })
        .collect()
}

/// A deep floor's dominant: every other floor the deep rotation gives the
/// halls is the pit halls' (game levels 21, 37, 53…: FACILITY F12, the
/// developer's answers; never 13, her last camp's floor), its halls given
/// over to tanks (`pick`) and named for them on arrival
pub(super) fn floor_dominant(n: i64, deep: bool, dominant: &'static str) -> &'static str {
    if deep && dominant == "hall" && n >= PIT_FLOOR_FROM as i64 && (n / 8) % 2 == 0 { PITS } else { dominant }
}

/// The archetype whose zones a floor of `dominant` is mostly made of (a
/// pit-hall floor's mix is a halls floor's)
pub(super) fn mix_of(dominant: &'static str) -> &'static str {
    if dominant == PITS { "hall" } else { dominant }
}

/// The name a floor keeps once its zones are made: one named for the pit
/// halls with no hall wide enough for one is named for the halls it is
/// (never a name the floor does not show)
pub(super) fn named(dominant: &'static str, zones: &[Zone]) -> &'static str {
    if dominant == PITS && !zones.iter().any(|z| z.arch == PITS) { "hall" } else { dominant }
}

/// The tanks of a pit hall whose zone is these tiles (inclusive): in rows
/// along both sides, the hall's floor between them and round them (the
/// developer's answer)
pub fn pit_tanks(x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<TankRect> {
    let (xs, zs) = (runs(x0, x1), runs(z0, z1));
    zs.iter().flat_map(|&(z, d)| xs.iter().map(move |&(x, w)| TankRect { x0: x, z0: z, x1: x + w - 1, z1: z + d - 1 })).collect()
}

/// A pit hall (FACILITY F9): on the floors that may have a vault
/// (`vault::facility_floor`) with no anomaly on them (its tanks are drops,
/// and no drop is cut on an anomaly's floor: `world::drops`), the largest
/// of the Habitable Zone's halls wide enough for two rows of tanks (never
/// the spawn's, never the vault), chosen by its shape alone: a floor with
/// none draws as it did
pub(super) fn pick(level: i32, sched: &LevelSchedule, scp: Option<&str>, zones: &mut [Zone], rng: &mut dyn FnMut() -> f64, cell: f64) {
    if scp.is_some() || !super::vault::facility_floor(level, sched, scp) {
        return;
    }
    // a floor named for the pit halls (F12): every hall wide enough is one
    if sched.dominant == PITS {
        let all: Vec<(Rect, usize)> = zones
            .iter()
            .filter(|z| {
                let (w, d) = (z.x1 - z.x0 + 1, z.z1 - z.z0 + 1);
                let has_spawn = z.x0 <= 1 && z.z0 <= 1;
                !has_spawn && z.arch == "hall" && w.min(d) >= PITS_SHORT
            })
            .map(|z| (z.rect(), z.id))
            .collect();
        for (rect, id) in all {
            zones[id] = make_zone(PITS, &rect, id, rng, cell);
        }
        return;
    }
    let pick = zones
        .iter()
        .filter(|z| {
            let (w, d) = (z.x1 - z.x0 + 1, z.z1 - z.z0 + 1);
            let has_spawn = z.x0 <= 1 && z.z0 <= 1;
            !has_spawn && z.arch == "hall" && w.min(d) >= PITS_SHORT
        })
        .max_by_key(|z| ((z.x1 - z.x0 + 1) * (z.z1 - z.z0 + 1), std::cmp::Reverse(z.id)))
        .map(|z| (z.rect(), z.id));
    if let Some((rect, id)) = pick {
        zones[id] = make_zone(PITS, &rect, id, rng, cell);
    }
}

// The facility's pit hall (FACILITY F9): an open floor, its tanks the
// world's, its walls the seams a hall has (`build_seams`: open, it ran into
// the zones round it with no wall)
pub(super) fn carve_pits(c: &mut Ctx, z: Rect) {
    fill_rect(c, z, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every other floor the deep rotation gives the halls is named for the
    /// pit halls (game levels 21, 37, …: rooms levels 18, 34), the others
    /// stay the halls' (13, her last camp's; 29), and no shallower floor
    /// changes
    #[test]
    fn every_other_deep_halls_floor_is_the_pit_halls() {
        use crate::level::archgen::level_schedule;
        for (n, want) in [(10, "hall"), (18, PITS), (26, "hall"), (34, PITS), (42, "hall"), (50, PITS), (2, "hall")] {
            assert_eq!(level_schedule(n, None).dominant, want, "rooms level {n}");
        }
        for n in 1..=60 {
            let s = level_schedule(n, None);
            assert!(s.dominant != PITS || (n >= PIT_FLOOR_FROM && n % 8 == 2), "rooms level {n}");
            // (its mix is a halls floor's)
            if s.dominant == PITS {
                assert_eq!(s.weights, level_schedule(n - 8, None).weights, "rooms level {n}");
            }
        }
        assert_eq!(crate::level::archgen::archetype(PITS).map(|a| a.title), Some("THE PIT HALLS"));
    }

    #[test]
    fn tanks_keep_a_walkway_round_and_between_them() {
        for n in 9..=17 {
            let t = pit_tanks(10, 20, 10 + n - 1, 20 + 8);
            assert!(t.len() >= 2, "{n}: {t:?}");
            for a in &t {
                assert!(a.x0 >= 11 && a.x1 <= 10 + n - 3 && a.z0 >= 21 && a.z1 <= 26, "{n}: {a:?} on the edge's walkway");
                for b in &t {
                    if a != b {
                        let apart = a.x1 < b.x0 - 1 || b.x1 < a.x0 - 1 || a.z1 < b.z0 - 1 || b.z1 < a.z0 - 1;
                        assert!(apart, "{n}: {a:?} and {b:?} share no walkway");
                    }
                }
            }
        }
    }
}
