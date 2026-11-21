//! A plant's runs (`docs/plan/FACILITY.md` F11, `assets/src/props/plant_run/`):
//! in the Habitable Zone's halls (`world::plant_runs`), each where its rule
//! puts it, mid-bay in a bare hall under a slab tall enough, no two of a
//! hall side by side; along the Electrical Station's walls
//! (`world::station_runs`), in its corridors.
//!
//!   cargo test --release -p backrooms --test plant_runs -- --nocapture
use game::Game;

fn new_game() -> Game {
    let mut g = Game::new_bare();
    placers::register_all(&mut g.placers);
    g.launch_flags = "nosound".into();
    g.boot();
    g
}

/// Each run recorded at "hall" stands in a bare Habitable Zone hall, under
/// a slab of 5 m or more, at least 4 m from any of the hall's columns (a bay's
/// middle: its columns stand 6 m off it; a drop's tile is no column), and
/// the floors sampled carry some
#[test]
fn a_halls_runs_stand_mid_bay() {
    let mut n = 0;
    for seed in [4242u32, 7, 303, 77] {
        let mut g = new_game();
        g.run_seed = seed;
        for l in [5, 9, 12, 13] {
            g.init_level(l);
            let here = format!("seed {seed} L{l}");
            let runs: Vec<(f64, f64)> =
                g.layout_things.iter().filter(|t| t.asset == "plant_run" && t.at == "hall").map(|t| (t.x, t.z)).collect();
            for &(x, z) in &runs {
                n += 1;
                // (its middle lies on a tile edge: the tiles either side of it)
                let near = [(x - 0.5, z - 0.5), (x + 0.5, z + 0.5)];
                assert!(
                    near.iter().all(|&(px, pz)| g.zone_ref(g.tx(px), g.tz(pz)).is_some_and(|zn| zn.arch == "hall")),
                    "{here}: a run at ({x:.1}, {z:.1}) not in a hall"
                );
                assert!(g.ceil_at_world(x - 0.5, z - 0.5) >= 5.0, "{here}: a run under a low slab at ({x:.1}, {z:.1})");
                // no column within 4 m of its middle
                let (cx, cz) = (g.tx(x - 0.5), g.tz(z - 0.5));
                for dz in -2..=2 {
                    for dx in -2..=2 {
                        let (tx, tz) = (cx + dx, cz + dz);
                        // (a column: a wall tile of the hall standing free, its four
                        // neighbours floor; not a drop's tile, a void a duct may cross)
                        let free = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|&(ax, az)| !g.is_wall_tile(tx + ax, tz + az));
                        let drop = g.drop_tiles.get(g.t_idx(tx, tz)).copied().unwrap_or(0) != 0;
                        if !g.in_grid(tx, tz)
                            || !g.is_wall_tile(tx, tz)
                            || !free
                            || drop
                            || g.zone_ref(tx, tz).is_none_or(|zn| zn.arch != "hall")
                        {
                            continue;
                        }
                        let (wx, wz) = (g.wx(tx), g.wz(tz));
                        let d = (wx - x).abs().max((wz - z).abs());
                        assert!(d >= 4.0 - 1e-6, "{here}: a column {d:.1} m from a run's middle at ({x:.1}, {z:.1})");
                    }
                }
            }
        }
    }
    println!("{n} hall runs");
    assert!(n > 8, "only {n} hall runs");
}

/// Each run recorded at "station wall" lies in an Electrical Station
/// corridor, beside a wall (its record 0.2 m out of the face at its middle,
/// which may be over a side opening's mouth it crosses), and the Station's
/// floors sampled carry many
#[test]
fn the_stations_runs_lie_along_its_walls() {
    let mut n = 0;
    for seed in [4242u32, 7, 303] {
        let mut g = new_game();
        g.run_seed = seed;
        for l in [7, 9, 13] {
            g.init_level(l);
            let here = format!("seed {seed} L{l}");
            for t in g.layout_things.iter().filter(|t| t.asset == "plant_run" && t.at == "station wall") {
                n += 1;
                let (tx, tz) = (g.tx(t.x), g.tz(t.z));
                assert!(
                    g.zone_ref(tx, tz).is_some_and(|zn| zn.arch == "electrical") && !g.is_wall_tile(tx, tz),
                    "{here}: a station run at ({:.1}, {:.1}) not in the Station's corridor",
                    t.x,
                    t.z
                );
                // (a wall tile beside it, or either side of the mouth of a
                // side opening it crosses)
                let by_wall = (-1..=1).any(|dz| (-1..=1).any(|dx| (dx, dz) != (0, 0) && g.is_wall_tile(tx + dx, tz + dz)));
                assert!(by_wall, "{here}: a station run at ({:.1}, {:.1}) by no wall", t.x, t.z);
                if std::env::var("STATION_RUNS").is_ok() {
                    // (the wall's side: the tile's edge nearest the record)
                    let (fx, fz) = (g.to_u(t.x).fract(), g.to_v(t.z).fract());
                    let side = [(fx, "-x"), (1.0 - fx, "+x"), (fz, "-z"), (1.0 - fz, "+z")]
                        .into_iter()
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .map_or("", |s| s.1);
                    println!("{here}: ({:.2}, {:.2}) {side} {}", t.x, t.z, t.purpose);
                }
            }
        }
    }
    println!("{n} station runs");
    assert!(n > 20, "only {n} station runs");
}

/// Each run recorded at "springing" lies along a vault's wall under its
/// arch (its record 0.3 m out of the wall at the gallery's middle), and the
/// floors sampled with vaults carry some (`world::vault_runs`)
#[test]
fn a_vaults_run_keeps_to_its_springing() {
    let mut n = 0;
    for seed in [4242u32, 7, 303] {
        let mut g = new_game();
        g.run_seed = seed;
        for l in [9, 12, 13] {
            g.init_level(l);
            let here = format!("seed {seed} L{l}");
            let runs: Vec<(f64, f64)> =
                g.layout_things.iter().filter(|t| t.asset == "plant_run" && t.at == "springing").map(|t| (t.x, t.z)).collect();
            assert!(runs.len() <= g.vaults.len(), "{here}: more runs than vaults");
            for (x, z) in runs {
                n += 1;
                let (_, a) = g.vault_at(x, z).unwrap_or_else(|| panic!("{here}: a vault's run at ({x:.1}, {z:.1}) in no vault"));
                let s = if a.along_x { z - a.mid } else { x - a.mid };
                assert!((s.abs() - (a.half - 0.3)).abs() < 1e-6, "{here}: a vault's run {s:.2} m off its middle, not by its wall");
                let u = if a.along_x { x } else { z };
                assert!(((a.lo + a.hi) / 2.0 - u).abs() < 1e-6, "{here}: a vault's run not the gallery's length");
            }
        }
    }
    println!("{n} vault runs");
    assert!(n >= 3, "only {n} vault runs");
}
