//! The blast doors (`docs/plan/FACILITY.md` F10, `core_props::blast_door`):
//! where the layout sets them, as many shut as open, a shut one a barricade,
//! an open one a doorway a body walks through, its leaf swung clear.
//!
//!   cargo test --release -p backrooms --test blast_doors -- --nocapture
use game::Game;
use game::core_props::blast_door::{self as bd, BlastDoor};

fn new_game() -> Game {
    let mut g = Game::new_bare();
    placers::register_all(&mut g.placers);
    g.launch_flags = "nosound".into();
    g.boot();
    g
}

const SEEDS: [u32; 6] = [4242, 77, 202, 303, 7, 1999];
const LEVELS: [i32; 13] = [4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

/// Every floor of these seeds, built once for all the tests' questions
fn floors() -> &'static Vec<(u32, i32, Floor)> {
    static F: std::sync::OnceLock<Vec<(u32, i32, Floor)>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        std::thread::scope(|sc| {
            let hs: Vec<_> = SEEDS
                .iter()
                .map(|&seed| {
                    std::thread::Builder::new()
                        .stack_size(64 << 20)
                        .spawn_scoped(sc, move || {
                            let mut g = new_game();
                            g.run_seed = seed;
                            LEVELS
                                .iter()
                                .map(|&l| {
                                    g.init_level(l);
                                    g.state = "playing".into();
                                    (seed, l, Floor::read(&g))
                                })
                                .collect::<Vec<_>>()
                        })
                        .unwrap()
                })
                .collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    })
}

/// What the tests ask of a floor, read while it stands
struct Floor {
    scp: Option<String>,
    doors: Vec<BlastDoor>,
    /// each door's tile, its recorded rule's place, the archetypes and zones
    /// within two tiles along its way
    seen: Vec<((i32, i32), Option<String>, Vec<&'static str>, usize)>,
    /// each door's doorway papered by the moss (the Lobby's look) within
    /// two tiles along the way
    papered: Vec<bool>,
    /// barricades' tiles (x, z), and the tiles closed to the creatures' ways
    barricades: Vec<(i32, i32, usize)>,
    closed: Vec<usize>,
    /// (an open door) a body stopped along its middle; a look and a body
    /// through its wall's side; its leaf's corners in a wall
    walk_stopped: Vec<f64>,
    wall_seen_through: usize,
    wall_walked_through: usize,
    corners_in_walls: usize,
}

impl Floor {
    fn read(g: &Game) -> Floor {
        let tile = |d: &BlastDoor| (d.tile as i32 % g.w, d.tile as i32 / g.w);
        let mut seen = vec![];
        let moss = |t: usize| g.region_info[g.region_map[t] as usize].flags & game::visuals::lighting::RF_MOSS != 0;
        let papered = g
            .blast_doors
            .iter()
            .map(|d| {
                let (x, z) = tile(d);
                (-2..=2).any(|k| {
                    let (wx, wz) = if d.along_x { (x + k, z) } else { (x, z + k) };
                    g.in_grid(wx, wz) && !g.is_wall_tile(wx, wz) && moss(g.t_idx(wx, wz))
                })
            })
            .collect();
        let (mut walk_stopped, mut wall_seen_through, mut wall_walked_through, mut corners_in_walls) = (vec![], 0, 0, 0);
        for d in &g.blast_doors {
            let (x, z) = tile(d);
            let at = g.layout_things.iter().find(|t| t.asset == "blast_door" && g.tx(t.x) == x && g.tz(t.z) == z).map(|t| t.at.to_string());
            let way = |k: i32| if d.along_x { (x + k, z) } else { (x, z + k) };
            let mut arches = vec![];
            let mut zones = std::collections::BTreeSet::new();
            for k in -2..=2 {
                let (wx, wz) = way(k);
                if !g.in_grid(wx, wz) || g.is_wall_tile(wx, wz) {
                    continue;
                }
                arches.push(g.zone_ref(wx, wz).map_or("?", |zn| zn.arch));
                zones.insert(g.zone_at_tile(wx, wz));
            }
            seen.push(((x, z), at, arches, zones.len()));
            if d.shut() {
                continue;
            }
            for k in 0..=40 {
                let along = -2.0 + 4.0 * k as f64 / 40.0;
                let (px, pz) = d.to_world(0.0, along);
                if g.circle_hits_wall(px, pz, game::base::config::PLAYER_R) {
                    walk_stopped.push(along);
                }
            }
            let side = -(bd::OPEN_W / 2.0 + 0.25);
            let (ax, az) = d.to_world(side, -1.0);
            let (bx, bz) = d.to_world(side, 1.0);
            wall_seen_through += usize::from(g.los(ax, az, bx, bz));
            let (wx, wz) = d.to_world(side, 0.0);
            wall_walked_through += usize::from(!g.circle_hits_wall(wx, wz, 0.1));
            let s = d.slabs.last().unwrap();
            let (u, v) = ((s.ux, s.uz), (-s.uz, s.ux));
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let (cx, cz) = (s.cx + a * s.hu * u.0 + b * s.hv * v.0, s.cz + a * s.hu * u.1 + b * s.hv * v.1);
                let cell = game::base::config::CELL;
                let hit =
                    g.solids.as_ref().is_some_and(|so| game::level::archgen::circle_hits(so, g.to_u(cx), g.to_v(cz), 0.03 / cell, 1.8));
                corners_in_walls += usize::from(hit);
            }
        }
        Floor {
            scp: g.level_scp.clone(),
            papered,
            doors: g.blast_doors.clone(),
            seen,
            barricades: g.barricades.iter().map(|b| (b.tile as i32 % g.w, b.tile as i32 / g.w, b.tile)).collect(),
            closed: g.barricade_tiles.clone(),
            walk_stopped,
            wall_seen_through,
            wall_walked_through,
            corners_in_walls,
        }
    }
}

/// One to three on a floor of the rooms from level 5 with no rules of its
/// own, none elsewhere; each in a doorway where one of the facility's
/// places meets another (two places within two tiles along the way, one of
/// them the facility's and every one the facility's or a store's, never a
/// finished room, never where the moss has papered), recorded with its
/// rule ("barricade" shut, "seam" open); none beside a barricade or another
#[test]
fn where_blast_doors_stand() {
    let (mut n, mut floors_n, mut with) = (0, 0, 0);
    for (seed, l, f) in floors() {
        let here = format!("seed {seed} L{l}");
        if *l < 5 || f.scp.is_some() {
            assert!(f.doors.is_empty(), "{here}: a blast door on {:?}", f.scp);
            continue;
        }
        floors_n += 1;
        with += usize::from(!f.doors.is_empty());
        assert!(f.doors.len() <= 3, "{here}: {} blast doors", f.doors.len());
        for (k, (d, ((x, z), at, arches, zones))) in f.doors.iter().zip(&f.seen).enumerate() {
            n += 1;
            assert!(!f.papered[k], "{here}: door at {x},{z} where the moss has papered");
            assert_eq!(at.as_deref(), Some(if d.shut() { "barricade" } else { "seam" }), "{here}: door at {x},{z}");
            assert!(arches.iter().all(|a| bd::FACILITY.contains(a) || *a == "store"), "{here}: door at {x},{z} by {arches:?}");
            assert!(arches.iter().any(|a| bd::FACILITY.contains(a)) && *zones >= 2, "{here}: door at {x},{z} no seam of the facility's");
            for ((ex, ez), ..) in &f.seen {
                assert!((ex, ez) == (x, z) || (ex - x).abs().max((ez - z).abs()) >= 3, "{here}: two doors side by side");
            }
            for (bx, bz, t) in &f.barricades {
                assert!(*t == d.tile || (bx - x).abs().max((bz - z).abs()) >= 3, "{here}: a door beside a barricade");
            }
        }
    }
    println!("{n} blast doors; {with} of {floors_n} floors have one");
    // (about half the deep floors: on the rest no two of the facility's
    // places, nor one and a store, meet in a doorway; 37 on 24 of 48)
    assert!(n > 25 && with * 5 > floors_n * 2, "only {n} blast doors on {with} of {floors_n} floors");
}

/// As many shut as open: on a floor never more than one apart, over them
/// all within a tenth
#[test]
fn as_many_shut_as_open() {
    let (mut shut, mut open) = (0i32, 0i32);
    for (seed, l, f) in floors() {
        let s = f.doors.iter().filter(|d| d.shut()).count() as i32;
        let o = f.doors.len() as i32 - s;
        assert!((s - o).abs() <= 1, "seed {seed} L{l}: {s} shut, {o} open");
        shut += s;
        open += o;
    }
    println!("{shut} shut, {open} open");
    assert!(((shut - open).abs() as f64) <= 0.1 * (shut + open) as f64 + 1.0, "{shut} shut, {open} open");
}

/// A shut one is a barricade: its slab across its doorway (the barricade
/// tests hold it to every barricade's rule); an open one is a doorway: a
/// body walks straight through it, its tile open to the creatures' ways,
/// while its wall's sides stop a body and a look, and its leaf stands
/// clear of every wall it swung past
#[test]
fn shut_is_a_barricade_and_open_a_doorway() {
    for (seed, l, f) in floors() {
        let here = format!("seed {seed} L{l}");
        for d in &f.doors {
            assert_eq!(f.closed.contains(&d.tile), d.shut(), "{here}: door on tile {} closed to the ways or not", d.tile);
            if d.shut() {
                assert!(f.barricades.iter().any(|b| b.2 == d.tile), "{here}: shut and no barricade on tile {}", d.tile);
            } else {
                assert!(
                    d.swing >= std::f64::consts::FRAC_PI_2 - 1e-9 && d.swing <= 172f64.to_radians() + 1e-9,
                    "{here}: swung {:.0}°",
                    d.swing.to_degrees()
                );
            }
        }
        assert!(f.walk_stopped.is_empty(), "{here}: a body stopped in an open doorway at {:?}", f.walk_stopped);
        assert_eq!(f.wall_seen_through, 0, "{here}: a look through a blast door's wall");
        assert_eq!(f.wall_walked_through, 0, "{here}: a body in a blast door's wall");
        assert_eq!(f.corners_in_walls, 0, "{here}: an open leaf's corner in a wall");
    }
}

/// The door's parts at its real size: the leaf 2.1 m high from its foot
/// (`assets/src/props/blast_door/`), its frame's band round a clear
/// opening the leaf laps
#[test]
fn the_blast_door_is_built_of_its_parts() {
    let size = |name: &str| {
        let g = game::assets::props::prop_part_as_modelled(name).unwrap_or_else(|| panic!("no part {name}"));
        g.compute_bounding_box();
        let b = g.bounding_box();
        (b.max.x - b.min.x, b.max.y - b.min.y, b.min.y)
    };
    let close = |a: f64, b: f64, what: &str| assert!((a - b).abs() < 0.012, "{what}: {a:.3} m, not {b:.3}");
    let (_, h, y0) = size("BlastDoor__leaf");
    close(h, bd::LEAF_H, "the leaf's height");
    close(y0, bd::LEAF_Y0, "the leaf's foot");
    let (w, h, y0) = size("BlastDoor__frame");
    assert!((bd::LEAF_W..bd::LEAF_W + 0.5).contains(&w), "the frame {w:.3} m across");
    close(h, bd::OPEN_H + 0.13, "the frame's height");
    close(y0, 0.0, "the frame's foot");
}
