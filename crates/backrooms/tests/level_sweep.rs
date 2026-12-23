//! The level sweep: properties every generated level must have, checked
//! through the real collision geometry over many seeds.
//!
//! For each `(run seed, level)`:
//!
//! * the spawn point is clear for a player-sized body (`PLAYER_R`);
//! * the exit can be walked to from spawn;
//! * open space is reachable: no tile with room for a body that the body
//!   cannot get to (a pocket sealed off by thick walls, bulges or jambs, which
//!   the tile-grid check inside archgen cannot see) — except behind a
//!   barricade, which by design may close off anything but the way from
//!   spawn to the exit;
//! * every pickup (almonds, batteries, paper piles, lore notes) can be walked
//!   to — a barricade must not lock one away;
//! * building the level again — in a fresh game, after another level — gives
//!   the same level.
//!
//! Reachability is a flood fill over a 0.25 m grid from spawn, a cell being
//! free when `circle_hits_wall` says a body fits there (walls, solids,
//! barricades: what the player actually collides with).
//!
//! The cases come from proptest; failing seeds are stored in
//! `tests/level_sweep.proptest-regressions` and replayed first (commit that
//! file). `SWEEP_CASES=500` runs a longer sweep (the nightly one).
use game::Game;
use game::base::config::PLAYER_R;
use proptest::prelude::*;
use proptest::test_runner::{Config, FileFailurePersistence, TestRunner};

/// Fine-grid cells per 4 m tile (0.25 m).
const FINE: i32 = 16;
/// A walk to the exit ends this close to it.
const EXIT_REACH: f64 = 2.5;
/// A pickup is in reach from this close.
const PICKUP_REACH: f64 = 1.5;
/// Found by this sweep (2026-10-25): barricades once kept only spawn → exit
/// solvable, so one could lock a pickup away (about 1 level in 20). Since
/// `barricades_settled` (`docs/design/PROPS.md` 2) keeps every pickup in reach, a
/// pickup lost behind one fails like any other.
const PICKUPS_BEHIND_BARRICADES: bool = false;

struct Report {
    /// the fine grid: 0 unknown, 1 free, 2 blocked; and which free cells were reached
    state: Vec<u8>,
    reached: Vec<bool>,
    spawn_clear: bool,
    exit_reached: Option<bool>,
    /// open tiles a body cannot reach: (tile x, tile z)
    pockets: Vec<(i32, i32)>,
    open_tiles: usize,
    /// pickups no body can get within `PICKUP_REACH` of: (what, x, z)
    lost_pickups: Vec<(&'static str, f64, f64)>,
    scp: Option<String>,
}

fn new_game() -> Game {
    let mut g = Game::new_bare();
    placers::register_all(&mut g.placers);
    g.launch_flags = "nosound".into();
    g.boot();
    g
}

fn build(g: &mut Game, run_seed: u32, level: i32) {
    g.run_seed = run_seed;
    g.init_level(level);
}

fn sweep(g: &Game) -> Report {
    let cs = 4.0 / FINE as f64;
    let (gw, gh) = (g.w * FINE, g.h * FINE);
    let x0 = g.wx(0) - 2.0;
    let z0 = g.wz(0) - 2.0;
    let center = |i: i32, j: i32| (x0 + (i as f64 + 0.5) * cs, z0 + (j as f64 + 0.5) * cs);
    let cell_of = |x: f64, z: f64| (((x - x0) / cs).floor() as i32, ((z - z0) / cs).floor() as i32);
    // 0 unknown, 1 free, 2 blocked
    let mut state = vec![0u8; (gw * gh) as usize];
    let free = |i: i32, j: i32, state: &mut Vec<u8>| -> bool {
        if i < 0 || j < 0 || i >= gw || j >= gh {
            return false;
        }
        let k = (j * gw + i) as usize;
        if state[k] == 0 {
            let (x, z) = center(i, j);
            state[k] = if g.circle_hits_wall(x, z, PLAYER_R) { 2 } else { 1 };
        }
        state[k] == 1
    };
    let (px, pz) = (g.player.pos.x, g.player.pos.z);
    let spawn_clear = !g.circle_hits_wall(px, pz, PLAYER_R);
    let mut reached = vec![false; (gw * gh) as usize];
    let (si, sj) = cell_of(px, pz);
    let mut queue = std::collections::VecDeque::new();
    // start from the free cell nearest the spawn point
    'find: for r in 0..6 {
        for dj in -r..=r {
            for di in -r..=r {
                if free(si + di, sj + dj, &mut state) {
                    queue.push_back((si + di, sj + dj));
                    reached[((sj + dj) * gw + si + di) as usize] = true;
                    break 'find;
                }
            }
        }
    }
    while let Some((i, j)) = queue.pop_front() {
        for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (ni, nj) = (i + di, j + dj);
            if ni < 0 || nj < 0 || ni >= gw || nj >= gh || reached[(nj * gw + ni) as usize] {
                continue;
            }
            // no corner cutting
            if di != 0 && dj != 0 && !(free(i + di, j, &mut state) && free(i, j + dj, &mut state)) {
                continue;
            }
            if free(ni, nj, &mut state) {
                reached[(nj * gw + ni) as usize] = true;
                queue.push_back((ni, nj));
            }
        }
    }
    let near = |x: f64, z: f64, reach: f64| {
        let (ei, ej) = cell_of(x, z);
        let r = (reach / cs).ceil() as i32;
        (-r..=r).any(|dj| {
            (-r..=r).any(|di| {
                let (i, j) = (ei + di, ej + dj);
                i >= 0 && j >= 0 && i < gw && j < gh && reached[(j * gw + i) as usize] && ((di * di + dj * dj) as f64).sqrt() * cs <= reach
            })
        })
    };
    let exit_reached = g.exit_data.as_ref().map(|e| near(e.pos.x, e.pos.z, EXIT_REACH));
    let mut lost_pickups = vec![];
    let mut look = |what: &'static str, o: &engine::scene::Obj| {
        let p = o.world_position();
        if !near(p.x, p.z, PICKUP_REACH) {
            lost_pickups.push((what, (p.x * 10.0).round() / 10.0, (p.z * 10.0).round() / 10.0));
        }
    };
    g.almonds.iter().for_each(|p| look("almond water", &p.g));
    g.battery_items.iter().for_each(|p| look("battery", &p.g));
    g.papers.iter().for_each(|p| look("paper pile", &p.g));
    g.lore_notes.iter().for_each(|p| look("lore note", &p.g));
    // open tiles: any free cell inside; reachable: any reached cell inside
    let mut pockets = vec![];
    let mut open_tiles = 0;
    for tz in 0..g.h {
        for tx in 0..g.w {
            if g.is_wall_tile(tx, tz) {
                continue;
            }
            let (mut open, mut got) = (false, false);
            for j in tz * FINE..(tz + 1) * FINE {
                for i in tx * FINE..(tx + 1) * FINE {
                    if reached[(j * gw + i) as usize] {
                        got = true;
                    } else if free(i, j, &mut state) {
                        open = true;
                    }
                }
            }
            if open || got {
                open_tiles += 1;
                if !got {
                    pockets.push((tx, tz));
                }
            }
        }
    }
    Report { state, reached, spawn_clear, exit_reached, pockets, open_tiles, lost_pickups, scp: g.level_scp.clone() }
}

/// A connected region of open tiles no body can reach.
struct Pocket {
    tiles: Vec<(i32, i32)>,
    /// the floor tiles next to it that are filled solid by the walls: where
    /// the tile grid connects it and the geometry does not
    sealed_by: Vec<(i32, i32)>,
    /// sealed only by barricades: by design, they may close off anything but
    /// the way from spawn to the exit
    known: bool,
    /// how it is sealed, for the report
    cause: &'static str,
}

fn pockets(g: &Game, r: &Report) -> Vec<Pocket> {
    let gw = g.w * FINE;
    let roomy = |tx: i32, tz: i32| {
        (tz * FINE..(tz + 1) * FINE)
            .any(|j| (tx * FINE..(tx + 1) * FINE).any(|i| r.state[(j * gw + i) as usize] == 1 || r.reached[(j * gw + i) as usize]))
    };
    let set: std::collections::BTreeSet<(i32, i32)> = r.pockets.iter().copied().collect();
    let mut done = std::collections::BTreeSet::new();
    let mut out = vec![];
    for &start in &r.pockets {
        if !done.insert(start) {
            continue;
        }
        let (mut tiles, mut stack, mut sealed) = (vec![], vec![start], std::collections::BTreeSet::new());
        while let Some((x, z)) = stack.pop() {
            tiles.push((x, z));
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (x + dx, z + dz);
                if set.contains(&n) {
                    if done.insert(n) {
                        stack.push(n);
                    }
                } else if g.in_grid(n.0, n.1) && !g.is_wall_tile(n.0, n.1) && !roomy(n.0, n.1) {
                    sealed.insert(n);
                }
            }
        }
        let barricaded = |x: i32, z: i32| g.barricade_tiles.contains(&g.t_idx(x, z));
        // a big prop covers the tile the same way (the developer's answer,
        // 2026-11-22: furniture stops the body, so its tile is furniture's)
        let furnished = |x: i32, z: i32| {
            let (wx, wz) = (g.wx(x), g.wz(z));
            let fy = g.floor_y_of(x, z);
            g.prop_blocks.iter().any(|b| b[0] <= wx && b[2] >= wx && b[1] <= wz && b[3] >= wz && b[5] > fy + 0.1 && b[4] < fy + 1.8)
        };
        // the ring of blocked fine cells round a pocket's free cells, each
        // tested for what blocks it (furniture stands in a roomy tile too,
        // whose free cells are walked and whose blocked ones are the prop's)
        let cs = 4.0 / FINE as f64;
        let x00 = g.wx(0) - 2.0;
        let z00 = g.wz(0) - 2.0;
        let gw = g.w * FINE;
        let ring_all_furniture = tiles.iter().all(|&(tx, tz)| {
            let mut ring = vec![];
            for j in tz * FINE..(tz + 1) * FINE {
                for i in tx * FINE..(tx + 1) * FINE {
                    if r.state[(j * gw + i) as usize] != 1 {
                        continue;
                    }
                    for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (ni, nj) = (i + di, j + dj);
                        if ni >= 0 && nj >= 0 && ni < gw && nj < g.h * FINE && r.state[(nj * gw + ni) as usize] == 2 {
                            ring.push((ni, nj));
                        }
                    }
                }
            }
            !ring.is_empty()
                && ring.iter().all(|&(i, j)| {
                    let (x, z) = (x00 + (i as f64 + 0.5) * cs, z00 + (j as f64 + 0.5) * cs);
                    let (tx, tz) = (g.tx(x), g.tz(z));
                    let fy = g.floor_y_of(tx, tz);
                    // furniture, a vending machine, or the architecture
                    // itself (a wall, a drop, a barricade) may all close a
                    // corner round furniture
                    g.hits_prop_block(x, z, 0.02, fy + 0.1, fy + 1.8)
                        || g.hits_vending(x, z, 0.02)
                        || g.is_wall_tile(tx, tz)
                        || g.is_drop_tile(tx, tz)
                        || g.barricade_tiles.contains(&g.t_idx(tx, tz))
                })
        });
        // a barricade closes its opening with a slab, so its own tile is
        // half walked on: what lies behind it touches it
        let behind = tiles.iter().any(|&(x, z)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| barricaded(x + dx, z + dz)));
        let cause = if sealed.iter().all(|&(x, z)| barricaded(x, z) || furnished(x, z)) && behind {
            "behind a barricade or furniture (by design)"
        } else if sealed.is_empty() && ring_all_furniture {
            "behind furniture (by design)"
        } else if sealed.is_empty() {
            "no way in on the tile grid"
        } else if sealed.iter().all(|&(x, z)| barricaded(x, z) || furnished(x, z)) {
            "behind a barricade or furniture (by design)"
        } else {
            "sealed by geometry"
        };
        let known = cause.ends_with("(by design)");
        tiles.sort();
        out.push(Pocket { tiles, sealed_by: sealed.into_iter().collect(), known, cause });
    }
    out
}

/// The level's description without its random-draw trace (which counts draws).
fn fingerprint(g: &Game) -> String {
    let mut d = g.level_dump();
    if let Some(o) = d.as_object_mut() {
        o.remove("marks");
    }
    d.to_string()
}

fn check_level(run_seed: u32, level: i32) -> Result<String, String> {
    let mut g = new_game();
    if level > 1 {
        build(&mut g, run_seed, level - 1);
    }
    build(&mut g, run_seed, level);
    let r = sweep(&g);
    let after = fingerprint(&g);
    let mut fresh = new_game();
    build(&mut fresh, run_seed, level);
    let alone = fingerprint(&fresh);
    let mut problems = vec![];
    if !r.spawn_clear {
        problems.push("spawn is inside a wall".to_string());
    }
    if r.exit_reached == Some(false) {
        problems.push("the exit cannot be walked to".to_string());
    }
    let ps = pockets(&g, &r);
    // a pickup inside a barricaded pocket is the open issue `PICKUPS_BEHIND_BARRICADES`
    let in_barricaded = |x: f64, z: f64| ps.iter().any(|p| p.known && p.tiles.contains(&(g.tx(x), g.tz(z))));
    let (locked, lost): (Vec<&(&str, f64, f64)>, Vec<&(&str, f64, f64)>) =
        r.lost_pickups.iter().partition(|(_, x, z)| PICKUPS_BEHIND_BARRICADES && in_barricaded(*x, *z));
    if !lost.is_empty() {
        problems.push(format!("pickups no one can reach: {lost:?}"));
    }
    for p in ps.iter().filter(|p| !p.known) {
        problems.push(format!(
            "{} open tile(s) cannot be reached ({}), e.g. {:?}, sealed at {:?} — see `show_pocket`",
            p.tiles.len(),
            p.cause,
            &p.tiles[..p.tiles.len().min(4)],
            &p.sealed_by[..p.sealed_by.len().min(4)]
        ));
    }
    let known: Vec<String> = ps.iter().filter(|p| p.known).map(|p| format!("{} {}", p.tiles.len(), p.cause)).collect();
    if after != alone {
        problems.push("the level differs when another level was built before it".to_string());
    }
    let what = format!(
        "seed {run_seed} L{level} ({}, {} open tiles{}{})",
        r.scp.as_deref().unwrap_or("maze"),
        r.open_tiles,
        if known.is_empty() { String::new() } else { format!("; unreachable: {}", known.join(", ")) },
        if locked.is_empty() { String::new() } else { format!("; {} pickup(s) behind a barricade (open issue)", locked.len()) }
    );
    if problems.is_empty() { Ok(what) } else { Err(format!("{what}: {}", problems.join("; "))) }
}

/// Levels checked on every run before the random ones: each once showed
/// something the sweep must keep classifying right.
const ALWAYS: &[(u32, i32, &str)] = &[
    (1161854898, 7, "two rooms behind barricades, a battery locked in one"),
    (928196632, 4, "a loop level with three barricaded pockets, a pickup locked in one"),
    (7, 21, "a floor named for the pit halls (FACILITY F12)"),
    (11, 21, "a floor named for the pit halls (FACILITY F12)"),
    (1662281899, 6, "a vending machine that sealed a tunnels corridor to a hair's width (found by the nightly sweep, 2026-12-20)"),
    (550581563, 7, "the same, a machine's front no body could pass (the nightly sweep, 2026-12-17)"),
];

#[test]
fn generated_levels_are_walkable_and_repeatable() {
    for &(seed, level, why) in ALWAYS {
        match check_level(seed, level) {
            Ok(what) => println!("ok    {what}  [{why}]"),
            Err(e) => panic!("{e}  [{why}]"),
        }
    }
    let cases = std::env::var("SWEEP_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
    let mut runner = TestRunner::new(Config {
        cases,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/level_sweep.proptest-regressions"))),
        // a smaller seed is not a simpler level: report the case as found
        max_shrink_iters: 0,
        ..Config::default()
    });
    let result = runner.run(&(any::<u32>(), 1i32..=9), |(seed, level)| match check_level(seed, level) {
        Ok(what) => {
            println!("ok    {what}");
            Ok(())
        }
        Err(why) => Err(TestCaseError::fail(why)),
    });
    if let Err(e) = result {
        panic!("{e}");
    }
}

/// `SEED=… LEVEL=… TX=… TZ=… cargo test --release -p backrooms --test level_sweep -- --ignored --nocapture show_pocket`
/// draws the fine grid around a tile: `#` blocked, `.` reached, `o` free but
/// unreachable, `S` spawn.
#[test]
#[ignore]
fn show_pocket() {
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or_else(|| panic!("set {k}"));
    let (seed, level, tx, tz) = (env("SEED") as u32, env("LEVEL") as i32, env("TX") as i32, env("TZ") as i32);
    let mut g = new_game();
    build(&mut g, seed, level);
    let r = sweep(&g);
    let gw = g.w * FINE;
    let (si, sj) = (((g.player.pos.x - g.wx(0) + 2.0) / 0.25) as i32, ((g.player.pos.z - g.wz(0) + 2.0) / 0.25) as i32);
    for j in ((tz - 2) * FINE).max(0)..((tz + 3) * FINE).min(g.h * FINE) {
        let row: String = (((tx - 3) * FINE).max(0)..((tx + 4) * FINE).min(gw))
            .map(|i| {
                let k = (j * gw + i) as usize;
                if (i, j) == (si, sj) {
                    'S'
                } else if r.reached[k] {
                    '.'
                } else if r.state[k] == 1 {
                    'o'
                } else if r.state[k] == 2 {
                    '#'
                } else {
                    ' '
                }
            })
            .collect();
        println!("{row}");
    }
    println!("tile ({tx},{tz}) at world ({:.1}, {:.1}); wall tile: {}", g.wx(tx), g.wz(tz), g.is_wall_tile(tx, tz));
}

/// `SEED=… LEVEL=…` with any of `PROBE=x,z;…`, `AREA=x0,z0,x1,z1`,
/// `KINDS=…`, `PROPS=…`, `BOXES=…` or `CELLS=…` (the area bounds as
/// x0,z0,x1,z1) looks into one level: what each part of `circle_hits_wall`
/// says at the points probed, the tile grid of an area (wall, stair,
/// barricade, drop), and the objects, prop blocks, solid boxes or sweep
/// cells of a region — what a walkability failure is made of.
#[test]
#[ignore]
fn dump_tiles() {
    let env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or_else(|| panic!("set {k}"));
    let (seed, level) = (env("SEED") as u32, env("LEVEL") as i32);
    let mut g = new_game();
    build(&mut g, seed, level);
    if let Ok(probes) = std::env::var("PROBE") {
        for p in probes.split(';') {
            let n: Vec<f64> = p.split(',').map(|v| v.parse().unwrap()).collect();
            let (x, z) = (n[0], n[1]);
            let (tx, tz) = (g.tx(x), g.tz(z));
            let fy = g.floor_y_of(tx, tz);
            let sol_hit = g
                .solids
                .as_ref()
                .map(|s| game::level::archgen::circle_hits(s, g.to_u(x), g.to_v(z), PLAYER_R / 4.0, fy + 1.8))
                .unwrap_or(false);
            println!(
                "probe ({x},{z}): tile ({tx},{tz}) wall {} zone {:?} arch {} prop {} SOLIDS {} vend {} blast {} barric {} barricTile {} stairs {}",
                g.is_wall_tile(tx, tz),
                g.zone_ref(tx, tz).map(|z| z.arch),
                g.circle_hits_arch(x, z, PLAYER_R),
                g.circle_hits_wall(x, z, PLAYER_R),
                sol_hit,
                g.hits_vending(x, z, PLAYER_R),
                g.blast_doors.iter().any(|d| d.hits(x, z, PLAYER_R)),
                g.barricades.iter().any(|b| b.hits(x, z, PLAYER_R)),
                g.barricade_tiles.contains(&g.t_idx(tx, tz)),
                g.is_stair_tile(tx, tz),
            );
        }
    }
    if let Ok(area) = std::env::var("AREA") {
        let n: Vec<i64> = area.split(',').map(|v| v.parse().unwrap()).collect();
        for tz in n[1]..n[3] {
            let row: String = (n[0]..n[2])
                .map(|tx| {
                    if g.is_wall_tile(tx as i32, tz as i32) {
                        'X'
                    } else if g.is_stair_tile(tx as i32, tz as i32) {
                        'S'
                    } else if g.barricade_tiles.contains(&g.t_idx(tx as i32, tz as i32)) {
                        'B'
                    } else if g.is_drop_tile(tx as i32, tz as i32) {
                        'D'
                    } else {
                        '.'
                    }
                })
                .collect();
            println!("{tz:4} {row}");
        }
    }
    if let Ok(parea) = std::env::var("KINDS") {
        let n: Vec<f64> = parea.split(',').map(|v| v.parse().unwrap()).collect();
        let d = g.level_dump();
        for o in d["objects"].as_array().unwrap() {
            let f = |k: &str, i: usize| o[k][i].as_f64().unwrap();
            if f("max", 0) > n[0] && f("min", 0) < n[2] && f("max", 2) > n[1] && f("min", 2) < n[3] {
                println!(
                    "obj {} by {} at ({:.1},{:.1}) x [{:.2},{:.2}] z [{:.2},{:.2}]",
                    o["kind"],
                    o["placer"],
                    f("pos", 0),
                    f("pos", 2),
                    f("min", 0),
                    f("max", 0),
                    f("min", 2),
                    f("max", 2)
                );
            }
        }
    }
    if let Ok(parea) = std::env::var("PROPS") {
        let n: Vec<f64> = parea.split(',').map(|v| v.parse().unwrap()).collect();
        for (i, b) in g.prop_blocks.iter().enumerate() {
            if b[2] > n[0] && b[0] < n[2] && b[3] > n[1] && b[1] < n[3] {
                println!("prop {i}: x [{:.2},{:.2}] z [{:.2},{:.2}] y [{:.2},{:.2}]", b[0], b[2], b[1], b[3], b[4], b[5]);
            }
        }
    }
    if let Ok(boxes) = std::env::var("BOXES") {
        let n: Vec<f64> = boxes.split(',').map(|v| v.parse().unwrap()).collect();
        let (bx0, bz0, bx1, bz1) = (n[0], n[1], n[2], n[3]);
        if let Some(s) = g.solids.as_ref() {
            for b in 0..s.count {
                let q = s.box_at(b);
                let (x0, z0, x1, z1) = (
                    (q[0] as f64 - g.w as f64 / 2.0) * 4.0,
                    (q[1] as f64 - g.h as f64 / 2.0) * 4.0,
                    (q[2] as f64 - g.w as f64 / 2.0) * 4.0,
                    (q[3] as f64 - g.h as f64 / 2.0) * 4.0,
                );
                if x1 > bx0 && x0 < bx1 && z1 > bz0 && z0 < bz1 {
                    println!("box {b}: x [{x0:.2},{x1:.2}] z [{z0:.2},{z1:.2}] y [{:.2},{:.2}] kind {}", q[4], q[5], q[7]);
                }
            }
        }
    }
    if let Ok(cells) = std::env::var("CELLS") {
        let n: Vec<i64> = cells.split(',').map(|v| v.parse().unwrap()).collect();
        let gw = g.w as i64 * FINE as i64;
        let x0 = g.wx(0) - 2.0;
        let z0 = g.wz(0) - 2.0;
        let r = sweep(&g);
        for j in n[1]..n[3] {
            let mut row = format!("{j:4} ");
            for i in n[0]..n[2] {
                let k = (j * gw + i) as usize;
                let c = if r.reached[k] {
                    '.'
                } else if r.state[k] == 1 {
                    'o'
                } else if r.state[k] == 2 {
                    '#'
                } else {
                    ' '
                };
                row.push(c);
            }
            let z = z0 + (j as f64 + 0.5) * 0.25;
            println!("{row}  z={z:.2}");
        }
        let i0 = n[0];
        println!("      x from {:.2} step 0.25", x0 + (i0 as f64 + 0.5) * 0.25);
    }
}

/// `cargo test --release -p backrooms --test level_sweep -- --ignored --nocapture census`:
/// pockets, spawn and exit over `SWEEP_CASES` fixed seeds (default 20), one
/// build each — how common a problem is before deciding what to do about it.
/// `SEED=… LEVEL=…` looks at one level, with the zones that seal each pocket.
#[test]
#[ignore]
fn census() {
    let n: u32 = std::env::var("SWEEP_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let mut g = new_game();
    let (mut with_pockets, mut tiles) = (0, 0);
    let one =
        std::env::var("SEED").ok().and_then(|v| v.parse::<u32>().ok()).zip(std::env::var("LEVEL").ok().and_then(|v| v.parse::<i32>().ok()));
    for k in 0..if one.is_some() { 1 } else { n } {
        let (seed, level) = one.unwrap_or((k.wrapping_mul(2654435761) ^ 0x5EED, 1 + (k as i32 % 9)));
        build(&mut g, seed, level);
        let r = sweep(&g);
        if !r.pockets.is_empty() {
            with_pockets += 1;
            tiles += r.pockets.len();
        }
        let ps = pockets(&g, &r);
        println!(
            "seed {seed:>10} L{level} {:9}: spawn {} exit {:?} lost pickups {:?} pockets {:?}",
            r.scp.as_deref().unwrap_or("maze"),
            if r.spawn_clear { "clear" } else { "BLOCKED" },
            r.exit_reached,
            r.lost_pickups,
            ps.iter().map(|p| (p.tiles.len(), p.cause, p.sealed_by.first().copied())).collect::<Vec<_>>()
        );
        let zones = g.layout.as_ref().map_or_default(|l| l.zones.clone());
        for p in &ps {
            for &(x, z) in p.sealed_by.iter().take(3) {
                let zi = g.zone_at_tile(x, z);
                let zn = zi.and_then(|i| zones.get(i));
                let pz = g.zone_at_tile(p.tiles[0].0, p.tiles[0].1).and_then(|i| zones.get(i));
                println!(
                    "      sealed at ({x},{z}) by zone {:?} {:?} wall {:?} {:?} m, jamb {:?}, protrude {:?}; the pocket is in {:?} {:?} wall {:?} {:?}",
                    zi,
                    zn.map(|z| z.arch),
                    zn.map(|z| z.wall),
                    zn.map(|z| z.wall_t),
                    zn.map(|z| z.jamb),
                    zn.map(|z| z.protrude),
                    pz.map(|z| z.id),
                    pz.map(|z| z.arch),
                    pz.map(|z| z.wall),
                    pz.map(|z| z.wall_t)
                );
            }
        }
    }
    println!("{with_pockets} of {n} levels have unreachable open tiles ({tiles} tiles)");
}

/// The drops cut into a floor (`world::drops`), on 7's level 13, which has
/// every kind (a floor, water and the dark below, catwalks over some): a body
/// is stopped over each drop and keeps to each catwalk's walkway, the
/// walkway is reached from her way in, and the floor keeps no pocket
#[test]
fn drops_stop_a_body_and_their_catwalks_are_walked() {
    // walkable, no pocket the sweep does not know, repeatable
    check_level(7, 13).unwrap();
    let mut g = new_game();
    build(&mut g, 7, 13);
    assert!(g.drops.len() >= 3, "7's level 13 has its drops: {}", g.drops.len());
    let r = sweep(&g);
    let gw = g.w * FINE;
    let cell = |x: f64, z: f64| -> usize {
        let i = ((x - g.wx(0) + 2.0) / 0.25) as i32;
        let j = ((z - g.wz(0) + 2.0) / 0.25) as i32;
        (j * gw + i) as usize
    };
    let mut walked = 0;
    for d in &g.drops {
        // its corner tile is always the drop's (a catwalk runs down its middle)
        let (px, pz) = (g.wx(d.x0), g.wz(d.z0));
        assert!(g.circle_hits_wall(px, pz, PLAYER_R), "a body over the drop at ({px}, {pz})");
        let (cx, cz) = ((g.wx(d.x0) + g.wx(d.x1)) / 2.0, (g.wz(d.z0) + g.wz(d.z1)) / 2.0);
        if let Some((along_x, _)) = d.catwalk {
            // its walkway clear from mouth to mouth (a catwalk is a wall tile
            // of the grid: the sweep samples the floor round it), and the
            // floor beyond each mouth reached
            let (a, b) = if along_x { (g.wx(d.x0) - 2.0, g.wx(d.x1) + 2.0) } else { (g.wz(d.z0) - 2.0, g.wz(d.z1) + 2.0) };
            let mut t = a;
            while t <= b {
                let (x, z) = if along_x { (t, cz) } else { (cx, t) };
                assert!(!g.circle_hits_wall(x, z, PLAYER_R), "the catwalk's walkway is clear at ({x}, {z})");
                t += 0.25;
            }
            for e in [a - 0.5, b + 0.5] {
                let (x, z) = if along_x { (e, cz) } else { (cx, e) };
                assert!(r.reached[cell(x, z)], "the floor at the catwalk's mouth ({x}, {z}) is reached");
            }
            // and its rails stop a body a step off the walkway
            let (sx, sz) = match d.catwalk {
                Some((true, _)) => (cx, cz + 1.2),
                _ => (cx + 1.2, cz),
            };
            assert!(g.circle_hits_wall(sx, sz, PLAYER_R), "beside the walkway at ({sx}, {sz})");
            walked += 1;
        }
    }
    assert!(walked >= 1, "a catwalk walked");
}

/// Nothing is put on a drop or hung on its edge (`world::drops`): no
/// placed thing meets its block (but a lamp hung high over it), no
/// creature starts in it, no barricade closes its catwalk. Every deep
/// floor of a few runs that has drops.
#[test]
fn nothing_is_put_on_a_drop_or_hung_on_its_edge() {
    // the floors side by side, a chunk of them each: a floor does not
    // depend on another (the sweep's own repeatable check), and as many
    // are held at once as there are threads
    let jobs: Vec<(u32, i32)> =
        [7u32, 77, 202, 4242, 11, 23, 31, 58, 99, 130].iter().flat_map(|&s| [5, 6, 8, 9, 11, 13, 16].map(move |l| (s, l))).collect();
    let found: Vec<(bool, Vec<String>)> = chunks(&jobs, |seed, level| {
        let mut g = new_game();
        build(&mut g, seed, level);
        if g.drops.is_empty() {
            return (false, vec![]);
        }
        let mut problems = vec![];
        let d = g.level_dump();
        let (w, h) = (g.w as f64, g.h as f64);
        let rects: Vec<(f64, f64, f64, f64)> = g
            .drops
            .iter()
            .map(|p| {
                (
                    (p.x0 as f64 - w / 2.0) * 4.0,
                    (p.z0 as f64 - h / 2.0) * 4.0,
                    (p.x1 as f64 + 1.0 - w / 2.0) * 4.0,
                    (p.z1 as f64 + 1.0 - h / 2.0) * 4.0,
                )
            })
            .collect();
        let meets =
            |x0: f64, z0: f64, x1: f64, z1: f64| rects.iter().any(|r| x1 > r.0 - 0.1 && x0 < r.2 + 0.1 && z1 > r.1 - 0.1 && z0 < r.3 + 0.1);
        for o in d["objects"].as_array().unwrap() {
            let f = |k: &str, i: usize| o[k][i].as_f64().unwrap();
            if f("min", 1) > 2.0 {
                continue;
            }
            if meets(f("min", 0), f("min", 2), f("max", 0), f("max", 2)) {
                problems.push(format!(
                    "seed {seed} L{level}: {} by {} at ({:.1}, {:.1})",
                    o["kind"],
                    o["placer"],
                    f("pos", 0),
                    f("pos", 2)
                ));
            }
        }
        for e in d["entities"].as_array().unwrap() {
            // (the one behind the glass stands beyond its window, in the
            // outside it shows, drawn through its portal: not on this floor)
            if e["type"] == "glass" {
                continue;
            }
            let (x, z) = (e["x"].as_f64().unwrap(), e["z"].as_f64().unwrap());
            if meets(x, z, x, z) {
                problems.push(format!("seed {seed} L{level}: a {} starts at a drop ({x:.1}, {z:.1})", e["type"]));
            }
        }
        for &t in &g.barricade_tiles {
            let (x, z) = ((t as i32) % g.w, (t as i32) / g.w);
            if g.is_drop_tile(x, z) {
                problems.push(format!("seed {seed} L{level}: a barricade on a drop's tile ({x}, {z})"));
            }
        }
        (true, problems)
    });
    let levels = found.iter().filter(|f| f.0).count();
    let problems: Vec<String> = found.into_iter().flat_map(|f| f.1).collect();
    assert!(levels >= 8, "floors with drops: {levels}");
    assert!(problems.is_empty(), "{} on or at a drop:\n{}", problems.len(), problems.join("\n"));
}

/// `f` on every job, the jobs run on a few threads, a chunk of them each:
/// four games held at once (the suite's pool is as wide as the machine
/// already; more games than that squeeze the other tests), what each gave,
/// in the order of the jobs. A failure in one is raised here, as the test's.
fn chunks<T: Send>(jobs: &[(u32, i32)], each: impl Fn(u32, i32) -> T + Sync) -> Vec<T> {
    let n = jobs.len();
    let workers = std::thread::available_parallelism().map_or(4, |c| c.get()).clamp(1, 4);
    let per = n.div_ceil(workers);
    std::thread::scope(|sc| {
        let mut hs = vec![];
        for w in 0..workers {
            let (jobs, each) = (jobs, &each);
            let (lo, hi) = ((w * per).min(n), ((w + 1) * per).min(n));
            if lo == hi {
                continue;
            }
            hs.push(
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(sc, move || jobs[lo..hi].iter().map(|&(s, l)| each(s, l)).collect::<Vec<_>>())
                    .unwrap(),
            );
        }
        hs.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// A drop changes no wall but its own: the solids of a floor with drops,
/// but for the drops' own tiles, are the solids the same floor has with
/// them filled in (a column on a drop's edge keeps its shape: the blind
/// review saw one thinned to a post when the drop's tiles were walls).
#[test]
fn a_drop_changes_no_wall_but_its_own() {
    for (seed, level) in [(7u32, 6), (7, 13), (77, 8)] {
        let mut g = new_game();
        build(&mut g, seed, level);
        assert!(!g.drops.is_empty(), "seed {seed} L{level} has drops");
        let owned = |s: &game::level::archgen::Solids, skip: &[u8]| {
            let mut v: Vec<Vec<u32>> = (0..s.count)
                .map(|b| s.box_at(b))
                .filter(|bx| skip.get(bx[6] as usize).copied().unwrap_or(0) == 0)
                .map(|bx| bx.iter().map(|f| f.to_bits()).collect())
                .collect();
            v.sort();
            v
        };
        let skip = g.drop_tiles.clone();
        let (with, _) = g.build_solids_leaning(None).unwrap();
        let a = owned(&with, &skip);
        for (t, &d) in skip.iter().enumerate() {
            if d != 0 {
                g.tiles[t] = 0;
            }
        }
        g.drops.clear();
        g.drop_tiles = vec![0; g.tiles.len()];
        let (without, _) = g.build_solids_leaning(None).unwrap();
        let b = owned(&without, &skip);
        assert_eq!(a.len(), b.len(), "seed {seed} L{level}: boxes off the drops");
        assert!(a == b, "seed {seed} L{level}: a wall off the drops changed");
    }
}

/// Nothing pokes through a vault's arch or is left behind it
/// (`world::vaults`): no placed thing in a gallery reaches above the arch
/// over it. Deep floors of a few runs that have vaults.
#[test]
fn nothing_pokes_through_a_vaults_arch() {
    let mut floors = 0;
    let mut problems = vec![];
    for seed in [7u32, 77, 202, 4242] {
        for level in [9, 12, 13, 16] {
            let mut g = new_game();
            build(&mut g, seed, level);
            if g.vaults.is_empty() {
                continue;
            }
            floors += 1;
            let d = g.level_dump();
            for v in &g.vaults {
                let a = g.vault_geom(v);
                for o in d["objects"].as_array().unwrap() {
                    let f = |k: &str, i: usize| o[k][i].as_f64().unwrap();
                    let (u, s) = if a.along_x { (f("pos", 0), f("pos", 2) - a.mid) } else { (f("pos", 2), f("pos", 0) - a.mid) };
                    if u <= a.lo || u >= a.hi || s.abs() >= a.half {
                        continue;
                    }
                    if f("max", 1) > a.y_at(s) + 0.02 {
                        problems.push(format!(
                            "seed {seed} L{level}: {} by {} reaches {:.2} m under an arch at {:.2}",
                            o["kind"],
                            o["placer"],
                            f("max", 1),
                            a.y_at(s)
                        ));
                    }
                }
            }
        }
    }
    assert!(floors >= 6, "floors with vaults: {floors}");
    assert!(problems.is_empty(), "{} through an arch:\n{}", problems.len(), problems.join("\n"));
}

/// A vault's one wrong thing is always there and never a lure
/// (`world::vaults`, `LORE.md`'s Vaults): its draught leans toward an end
/// whose wall is whole, and no door stands within reach of that end.
#[test]
fn a_vaults_draught_leans_toward_a_closed_end() {
    use game::world::vaults::DOOR_CLEAR;
    // the floors side by side, a chunk of them each (see `chunks`)
    let jobs: Vec<(u32, i32)> =
        [1u32, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233].iter().flat_map(|&s| [9, 12, 13, 16].map(move |l| (s, l))).collect();
    let found: Vec<(usize, Vec<String>)> = chunks(&jobs, |seed, level| {
        let mut vaults = 0;
        let mut problems = vec![];
        let mut g = new_game();
        build(&mut g, seed, level);
        for v in &g.vaults {
            vaults += 1;
            let Some(t) = v.toward else {
                problems.push(format!("seed {seed} L{level}: a vault with no draught"));
                continue;
            };
            let end = if t > 0.0 { v.g.a1 + 1 } else { v.g.a0 - 1 };
            let whole = (v.g.c0..=v.g.c1).all(|c| if v.g.along_x { g.is_wall_tile(end, c) } else { g.is_wall_tile(c, end) });
            if !whole {
                problems.push(format!("seed {seed} L{level}: its draught leans toward an open end"));
            }
            let a = g.vault_geom(v);
            let e = if t > 0.0 { a.hi } else { a.lo };
            let mut doors: Vec<(f64, f64)> = g.layout_things.iter().filter(|d| d.asset.ends_with("_door")).map(|d| (d.x, d.z)).collect();
            if let Some(x) = g.exit_data.as_ref() {
                doors.push((x.pos.x, x.pos.z));
            }
            for (x, z) in doors {
                let (u, s) = if a.along_x { (x, z - a.mid) } else { (z, x - a.mid) };
                if s.abs() < a.half + 1.0 && (u - e).abs() < DOOR_CLEAR {
                    problems.push(format!("seed {seed} L{level}: a door at ({x:.1}, {z:.1}) by the end it leans to"));
                }
            }
        }
        (vaults, problems)
    });
    let vaults: usize = found.iter().map(|f| f.0).sum();
    let problems: Vec<String> = found.into_iter().flat_map(|f| f.1).collect();
    assert!(vaults >= 20, "vaults: {vaults}");
    assert!(problems.is_empty(), "{}:\n{}", problems.len(), problems.join("\n"));
}

/// A floor named for the pit halls has some (FACILITY F12: the name on
/// arrival is the kind of place the floor shows), two or more on most
#[test]
fn a_floor_named_for_the_pit_halls_has_them() {
    let (mut floors, mut two) = (0, 0);
    for seed in [7u32, 77, 202, 4242, 303, 11, 5, 99] {
        let mut g = new_game();
        build(&mut g, seed, 21);
        let Some(l) = g.layout.as_ref() else { continue };
        let n = l.zones.iter().filter(|z| z.arch == game::level::archgen::PITS).count();
        if l.dominant == game::level::archgen::PITS {
            floors += 1;
            assert!(n >= 1, "seed {seed} L21: named for the pit halls, none on it");
            two += (n >= 2) as usize;
        }
    }
    println!("{floors} floors named for the pit halls, {two} with two or more");
    assert!(floors >= 6 && two * 4 >= floors * 3, "{floors} floors, {two} with two or more");
}

/// A pit hall's tanks (FACILITY F9, `world::pits`): every tank is wet a hand
/// or more above its water (its one wrong thing), its columns stand in its
/// water clear of its rim and its catwalk, and the hall is lit and bare: no
/// rot puts it out or papers it, the pool is never put in it, and nothing
/// of water going somewhere is left there (a puddle, a drain, a leak) nor
/// the places their sounds come from
#[test]
fn a_pit_halls_tanks_are_wet_above_their_water() {
    use game::visuals::lighting::{RF_DARK, RF_MOSS};
    use game::world::drops::CATWALK_W;
    use game::world::pits::{COLUMN_W, WATER, WET, WET_PLACERS};
    let mut halls = 0;
    let mut tanks = 0;
    let mut problems = vec![];
    // the floors side by side, a chunk of them each (see `chunks`)
    let jobs: Vec<(u32, i32)> = [7u32, 77, 202, 4242].iter().flat_map(|&s| [9, 12, 13, 16].map(move |l| (s, l))).collect();
    let found: Vec<(usize, usize, Vec<String>)> = chunks(&jobs, |seed, level| {
        let (mut halls, mut tanks) = (0, 0);
        let mut problems = vec![];
        let mut g = new_game();
        build(&mut g, seed, level);
        let Some(l) = g.layout.as_ref() else { return (halls, tanks, problems) };
        let pits: Vec<usize> = l.zones.iter().enumerate().filter(|(_, z)| z.arch == game::level::archgen::PITS).map(|(i, _)| i).collect();
        if pits.is_empty() {
            return (halls, tanks, problems);
        }
        halls += 1;
        let tag = format!("seed {seed} L{level}");
        for d in g.drops.iter() {
            let Some(t) = d.tank.as_ref() else { continue };
            tanks += 1;
            if t.wet < 0.1 || t.wet < WET[0] - 1e-9 || t.wet > WET[1] + 1e-9 {
                problems.push(format!("{tag}: a tank wet {:.2} m above its water", t.wet));
            }
            if t.water < WATER[0] - 1e-9 || t.water > WATER[1] + 1e-9 {
                problems.push(format!("{tag}: a tank's water {:.2} m down", t.water));
            }
            let (x0, z0) = (g.wx(d.x0) - 2.0, g.wz(d.z0) - 2.0);
            let (x1, z1) = (g.wx(d.x1) + 2.0, g.wz(d.z1) + 2.0);
            if t.columns.is_empty() {
                problems.push(format!("{tag}: a tank with no column"));
            }
            for &(cx, cz) in &t.columns {
                let rim = (cx - x0).min(x1 - cx).min(cz - z0).min(z1 - cz);
                if rim < 1.0 + COLUMN_W / 2.0 {
                    problems.push(format!("{tag}: a column at ({cx}, {cz}) {rim:.2} m from its tank's rim"));
                }
                if let Some((along_x, k)) = d.catwalk {
                    let off = if along_x { (cz - g.wz(k)).abs() } else { (cx - g.wx(k)).abs() };
                    if off < CATWALK_W / 2.0 + COLUMN_W / 2.0 + 0.5 {
                        problems.push(format!("{tag}: a column at ({cx}, {cz}) {off:.2} m from its catwalk's middle"));
                    }
                }
            }
        }
        for i in 0..g.tiles.len() {
            if !pits.contains(&(l.zone_of[i] as usize)) {
                continue;
            }
            let flags = g.region_info[g.region_map[i] as usize].flags;
            if flags & (RF_DARK | RF_MOSS) != 0 {
                problems.push(format!("{tag}: a pit hall's tile {i} dark or papered ({flags})"));
                break;
            }
        }
        if let Some(p) = g.pool_plan.as_ref() {
            let i = g.t_idx(p.x, p.z);
            if pits.contains(&(l.zone_of[i] as usize)) {
                problems.push(format!("{tag}: the pool in a pit hall"));
            }
        }
        let d = g.level_dump();
        for o in d["objects"].as_array().unwrap() {
            let placer = o["placer"].as_str().unwrap_or("");
            let f = |k: &str, i: usize| o[k][i].as_f64().unwrap();
            let (x, z) = ((f("min", 0) + f("max", 0)) / 2.0, (f("min", 2) + f("max", 2)) / 2.0);
            if WET_PLACERS.contains(&placer) && g.in_pit_hall(x, z) {
                problems.push(format!("{tag}: {placer}'s thing at ({x:.1}, {z:.1}) in a pit hall"));
            }
        }
        for p in g.pp.puddle_positions.iter().chain(&g.pp.drain_grate_positions) {
            if g.in_pit_hall(p.x, p.z) {
                problems.push(format!("{tag}: a puddle's or a drain's sound at ({:.1}, {:.1}) in a pit hall", p.x, p.z));
            }
        }
        (halls, tanks, problems)
    });
    for f in found {
        halls += f.0;
        tanks += f.1;
        problems.extend(f.2);
    }
    assert!(halls >= 5 && tanks >= 30, "pit halls: {halls}, tanks: {tanks}");
    assert!(problems.is_empty(), "{}:\n{}", problems.len(), problems.join("\n"));
}
