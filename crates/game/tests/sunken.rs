//! The rooms' sunken bays (`world::sunken`, FACILITY F15): whole-`build_world()`
//! checks on real levels — the heights the bay gives the floor, the stair as
//! the only way down, the rim never routed across, and the body stopped at
//! it and walking the flight.
use game::Game;
use game::base::config::CELL;
use game::base::rng::with_seed;
use game::level::archgen::{GROUND_FLOOR, GROUND_STAIR, grounds_meet};
use game::world::sunken::SUNKEN_FIRST_LEVEL;

/// a flight's riser (`world::sunken`'s own)
const STEP_RISE: f64 = 0.23;

/// `gen_layout_level` + `build_world` of rooms level `n` under `seed`, with
/// no themed placers (the architecture is what is under test)
fn build(n: i32, seed: u32) -> Game {
    let mut g = Game::new_bare();
    g.test_stub_core_placers = true;
    g.init_world();
    // (the recorded levels are the rooms' depths: the rooms now begin on level 4)
    g.level_num = n + game::level::building::BUILDING_FLOORS;
    with_seed(seed, || {
        g.gen_layout_level(n, (31 + n * 4).min(53));
        g.build_world();
    });
    g
}

/// The first (level, seed) of a fixed scan that builds a bay, and its game
fn a_floor_with_a_bay() -> (Game, game::world::sunken::Sunken) {
    for seed in 4242u32..4242 + 40 {
        for n in 5..=12 {
            let g = build(n, seed);
            if let Some(b) = g.sunken.clone() {
                return (g, b);
            }
        }
    }
    panic!("no bay in the scan (levels 5-12, seeds 4242-4281)");
}

/// The bay's heights are its own: only its tiles and its stair leave y = 0,
/// the stair a flight from 0 to the bay's floor, its landing open at 0
#[test]
fn a_bays_heights_are_its_own() {
    let (g, b) = a_floor_with_a_bay();
    assert!(g.level_num >= SUNKEN_FIRST_LEVEL);
    assert!(b.depth >= 1.2 && b.depth <= 2.0 + 1e-9);
    let n = b.depth / STEP_RISE;
    assert!((n - n.round()).abs() < 1e-6, "the depth is whole risers");
    let mut below = 0;
    for z in 0..g.h {
        for x in 0..g.w {
            let t = g.t_idx(x, z);
            if (x, z) == b.stair {
                assert_eq!(g.ground[t].kind, GROUND_STAIR);
                assert_eq!(g.ground[t].h0, 0.0);
                assert!((g.ground[t].h1 + b.depth as f32).abs() < 0.01);
            } else if x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1 {
                assert_eq!(g.ground[t].kind, GROUND_FLOOR);
                assert!((g.ground[t].h0 + b.depth as f32).abs() < 0.01);
                below += 1;
            } else {
                assert_eq!(g.ground[t].h0, 0.0, "tile ({x}, {z}) left y = 0");
            }
        }
    }
    assert!(below >= 3);
    // the landing: the tile the flight's back stands on over the rim
    let back = b.dir as usize ^ 1;
    let (lx, lz) = (b.stair.0 + game::level::archgen::DIRS[back][0], b.stair.1 + game::level::archgen::DIRS[back][1]);
    assert_eq!(g.tiles[g.t_idx(lx, lz)], 0);
    assert_eq!(g.ground[g.t_idx(lx, lz)].h0, 0.0);
}

/// The stair is the only way down: every open tile is reached, and no step
/// of the field crosses where the grounds do not meet (the rim)
#[test]
fn the_stair_is_the_only_way_down() {
    let (g, b) = a_floor_with_a_bay();
    let dist = g.bfs(1, 1);
    for z in 0..g.h {
        for x in 0..g.w {
            let t = g.t_idx(x, z);
            if g.tiles[t] == 0 {
                assert!(dist[t] >= 0, "open tile ({x}, {z}) not reached");
            }
        }
    }
    // the bay's tiles are reached through the stair, never across the rim
    for z in b.z0..=b.z1 {
        for x in b.x0..=b.x1 {
            assert!(dist[g.t_idx(x, z)] >= 0, "bay tile ({x}, {z}) not reached");
        }
    }
    // the rim: walkable neighbours that do not meet, only at the bay's rim
    // or the flight's flanks (where the strips stand: both are the bay's own
    // edges, closed to the body)
    let in_bay = |(qx, qz): (i32, i32)| qx >= b.x0 && qx <= b.x1 && qz >= b.z0 && qz <= b.z1;
    for z in 1..g.h - 1 {
        for x in 1..g.w - 1 {
            let a = &g.ground[g.t_idx(x, z)];
            for d in 0..4 {
                let (nx, nz) = (x + game::level::archgen::DIRS[d][0], z + game::level::archgen::DIRS[d][1]);
                let bb = &g.ground[g.t_idx(nx, nz)];
                if a.walkable() && bb.walkable() && !grounds_meet(a, bb, d) {
                    let stair = (x, z) == b.stair || (nx, nz) == b.stair;
                    assert!(stair || (in_bay((x, z)) != in_bay((nx, nz))), "a ground break off the bay's rim at ({x}, {z})");
                }
            }
        }
    }
}

/// The body is stopped at the rim and walks the flight: a circle at head
/// height cannot cross the rim outside the stair's mouth, and the floor
/// under the flight ramps from 0 to the bay's floor
#[test]
fn the_body_walks_the_flight_not_the_rim() {
    let (g, b) = a_floor_with_a_bay();
    let d = b.dir as usize;
    // over the rim, mid-side (not the stair's mouth): blocked
    if b.stair.1 != b.z0 && b.stair.1 != b.z1 {
        let (mx, mz) = (g.wx(b.x0), g.wz(b.z0 + (b.z1 - b.z0) / 2));
        assert!(g.circle_hits_wall(mx, mz - 0.3, 0.3), "the west rim stops a body");
    }
    // down the flight's middle line: the floor ramps, never a wall in the way
    let (fx, fz) = (game::level::archgen::DIRS[d][0] as f64, game::level::archgen::DIRS[d][1] as f64);
    let (cx, cz) = (g.wx(b.stair.0), g.wz(b.stair.1));
    let mut last = g.floor_y_at(cx - fx * CELL / 2.0, cz - fz * CELL / 2.0);
    assert!(last.abs() < 0.05, "the flight starts at the floor");
    let mut k = 20;
    while k > 0 {
        k -= 1;
        let s = 1.0 - k as f64 / 20.0;
        let y = g.floor_y_at(cx + fx * (s - 0.5) * CELL, cz + fz * (s - 0.5) * CELL);
        assert!(y <= last + 1e-9, "the flight only goes down");
        assert!((y - last).abs() < 0.5, "the flight descends by steps, not a cliff");
        last = y;
    }
    assert!((last + b.depth).abs() < 0.05, "the flight ends at the bay's floor");
    // and the bay's floor is walkable under it all
    assert!(!g.circle_hits_wall(cx, cz, 0.3), "the flight's middle is open to the body");
}

/// Building the same floor twice gives the same bay (the stream of its own)
#[test]
fn the_bay_repeats() {
    for n in [5, 9, 12] {
        let a = build(n, 7);
        let b = build(n, 7);
        assert_eq!(a.sunken.is_some(), b.sunken.is_some(), "level {n}");
        if let (Some(x), Some(y)) = (a.sunken, b.sunken) {
            assert_eq!((x.x0, x.z0, x.x1, x.z1, x.depth, x.stair, x.dir), (y.x0, y.z0, y.x1, y.z1, y.depth, y.stair, y.dir));
            assert_eq!(a.ground, b.ground);
        }
    }
}

/// No floor before the level, none where a drop or the pool took the hall
#[test]
fn no_bay_before_its_level_or_over_a_drop() {
    // the floors side by side, a chunk of them each: a build does not
    // depend on another (its seed is its own stream), and four are held at
    // once (the suite's pool is as wide as the machine already). A failure
    // in one is raised here, as the test's.
    let jobs: Vec<(i32, u32)> =
        (1..=4).map(|n| (n, 4242u32)).chain((4242u32..4242 + 12).flat_map(|seed| (5..=14).map(move |n| (n, seed)))).collect();
    let workers = std::thread::available_parallelism().map_or(4, |c| c.get()).clamp(1, 4);
    let per = jobs.len().div_ceil(workers);
    std::thread::scope(|sc| {
        let mut hs = vec![];
        for w in 0..workers {
            let jobs = &jobs;
            let (lo, hi) = ((w * per).min(jobs.len()), ((w + 1) * per).min(jobs.len()));
            if lo == hi {
                continue;
            }
            hs.push(
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(sc, move || {
                        for &(n, seed) in &jobs[lo..hi] {
                            let g = build(n, seed);
                            // the rooms' first floors (the jobs of level 1-4)
                            if n <= 4 {
                                assert!(g.sunken.is_none(), "rooms level {n}");
                                continue;
                            }
                            let Some(b) = &g.sunken else { continue };
                            for z in b.z0..=b.z1 {
                                for x in b.x0..=b.x1 {
                                    assert!(!g.is_drop_tile(x, z), "the bay over a drop at ({x}, {z})");
                                    if let Some(p) = g.pool_plan {
                                        assert!(x < p.x || x >= p.x + p.pw || z < p.z || z >= p.z + p.ph, "the bay over the pool");
                                    }
                                }
                            }
                        }
                    })
                    .unwrap(),
            );
        }
        hs.into_iter().for_each(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
    });
}
