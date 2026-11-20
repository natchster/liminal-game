//! A plant's runs in the Habitable Zone's halls (`docs/plan/FACILITY.md` F11,
//! `world::plant_runs`, `assets/src/props/plant_run/`): each where its rule
//! puts it, mid-bay in a bare hall under a slab tall enough, no two of a
//! hall side by side.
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
            let runs: Vec<(f64, f64)> = g.layout_things.iter().filter(|t| t.asset == "plant_run").map(|t| (t.x, t.z)).collect();
            for &(x, z) in &runs {
                n += 1;
                assert_eq!(
                    g.layout_things.iter().find(|t| t.asset == "plant_run" && t.x == x && t.z == z).map(|t| t.at),
                    Some("hall"),
                    "{here}"
                );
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
