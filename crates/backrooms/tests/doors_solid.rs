//! No door a player walks up to can be walked into (`game::debug::doors`,
//! the visual playtest's *door* check). Every door of the Building's three
//! floors and of floors of the rooms, every place a body can stand within
//! reach of it: neither the eye (standing, crouched, turned every way) nor
//! the body is ever inside it. A cell's leaf is asked in each way it stands:
//! open into its cell (as built), as a door that gave, and shut (an open
//! leaf was walked through on every floor of the Building:
//! `docs/research/playtests/visual/2026-11-19-windows-doors.md`). And the
//! leaf on its way: it moves you aside and never passes through you.
//!
//!   cargo test --release -p backrooms --test doors_solid -- --nocapture
mod common;

use engine::dmath::DMath;
use game::Game;
use game::base::config::PLAYER_R;
use game::debug::doors::{DOOR_ASSETS, door_reach, door_reach_of};
use game::debug::things;
use game::world::assembly::{LEAF_PUSH, OPEN, leaf_hits};
use game::world::cell_knock::GAVE_OPEN;

fn floor(seed: u32, level: i32) -> Game {
    game::base::rng::seed_native((u64::from(seed) << 8) | level as u64);
    let mut g = common::new_game();
    g.run_seed = seed;
    g.init_level(level);
    g.state = "playing".into();
    g
}

/// What the check finds on a floor, as a line each (the door, what was got
/// into, how deep, the camera for `--shots-at`)
fn found(g: &Game) -> Vec<String> {
    let parts = things::parts(g);
    door_reach(g, &parts, g.camera.camera().fov.to_radians(), 640, 400)
        .into_iter()
        .map(|(c, f)| format!("{} ({} {:.3} m: {}) at {}", f.label, f.kind, f.size, f.mesh, c.shots_at()))
        .collect()
}

/// Every door of the floor, its cells' leaves open, given way and shut
fn every_door_of(seed: u32, level: i32) {
    let mut g = floor(seed, level);
    let doors = g.doors_here().len();
    assert!(doors > 0, "s{seed} L{level}: no door to ask about");
    let mut bad: Vec<String> = found(&g).into_iter().map(|l| format!("as built: {l}")).collect();
    if !g.cell_doors.is_empty() {
        for (how, open) in [("given way", GAVE_OPEN), ("shut", 0.0)] {
            for ci in 0..g.cell_doors.len() {
                g.set_cell_door(ci, open);
            }
            // (only the leaves moved: the floor's other doors are as they
            // were, and their findings with them, so these passes ask after
            // the leaves alone — a third of the work of the first)
            let parts = things::parts(&g);
            let leaves: Vec<game::debug::doors::Door> = g.doors_here().into_iter().filter(|d| d.name.starts_with("cell leaf")).collect();
            bad.extend(
                door_reach_of(&g, &parts, g.camera.camera().fov.to_radians(), 640, 400, &leaves)
                    .into_iter()
                    .map(|(c, f)| format!("{how}: {} ({} {:.3} m: {}) at {}", f.label, f.kind, f.size, f.mesh, c.shots_at())),
            );
        }
    }
    println!("s{seed} L{level}: {doors} doors, {} cells", g.cell_doors.len());
    assert!(bad.is_empty(), "s{seed} L{level}: a body gets into a door:\n{}", bad.join("\n"));
}

#[test]
fn no_door_of_the_well_is_walked_into() {
    for seed in [4242, 7] {
        every_door_of(seed, 1);
    }
}

#[test]
fn no_door_of_the_stair_halls_is_walked_into() {
    for seed in [4242, 7] {
        every_door_of(seed, 2);
    }
}

#[test]
fn no_door_of_the_works_is_walked_into() {
    for seed in [4242, 7] {
        every_door_of(seed, 3);
    }
}

#[test]
fn no_door_of_the_rooms_is_walked_into() {
    // the Lobby's lifts, a floor with the Stairwell's door, an exit door
    for (seed, level) in [(4242, 4), (4242, 5), (4242, 9)] {
        every_door_of(seed, level);
    }
}

#[test]
fn a_door_a_body_can_stand_in_is_found() {
    // the check's known answer: a leaf stood in the open floor where the
    // tour's first stand is, and recorded as a door of the layout's
    let mut g = floor(4242, 5);
    let s = g.tour_stands(None)[0].clone();
    let (fx, fz) = (-s.yaw.dsin(), -s.yaw.dcos());
    let (x, z) = (s.x - fx * 1.2, s.z - fz * 1.2);
    let leaf = engine::prelude::mesh(engine::prelude::box_geometry(0.9, 2.0, 0.05, 1.0, 1.0, 1.0), engine::prelude::Mat::basic());
    leaf.position().set(x, s.floor + 1.0, z);
    g.world.add(&leaf);
    g.world.update_matrix_world(true);
    g.layout_things.push(game::world::placement_rules::LayoutThing {
        asset: DOOR_ASSETS[0],
        at: "planted",
        x,
        z,
        purpose: "empty",
        rule: 0,
    });
    let f = found(&g);
    assert!(f.iter().any(|l| l.starts_with("exit_door:planted")), "the planted leaf a body walks through is not found: {f:?}");
}

/// The first cell that is not her camp, you standing where its wheel is
/// turned from (inside, before its doorway), and its door
fn in_a_cell(g: &mut Game) -> usize {
    let camp = g.story.camp.as_ref().map(|c| c.tile);
    let ci = g.cell_doors.iter().position(|d| Some(d.tile) != camp).expect("a cell that is not her camp");
    let d = g.cell_doors[ci].clone();
    // 1.1 m in from its doorway's middle: `[E] TURN THE WHEEL`'s place
    let (cx, cz) = (g.wx(d.tile.0), g.wz(d.tile.1));
    let (nx, nz) = (cx - d.at.x, cz - d.at.z);
    let n = nx.dhypot(nz);
    let (x, z) = (d.at.x + nx / n * 1.1, d.at.z + nz / n * 1.1);
    g.player.pos = engine::math::Vec3::new(x, g.floor_y_at(x, z) + game::prelude::EYE, z);
    ci
}

#[test]
fn an_open_leaf_stops_a_body_walking_into_it() {
    for (seed, level) in [(4242, 1), (7, 2), (4242, 3)] {
        let mut g = floor(seed, level);
        let ci = in_a_cell(&mut g);
        let d = g.cell_doors[ci].clone();
        let mut b = engine::math::Box3::empty();
        b.set_from_object(&d.leaf);
        let c = b.get_center();
        // walk straight at the leaf's middle for two seconds
        for _ in 0..120 {
            let p = g.player.pos;
            let (dx, dz) = (c.x - p.x, c.z - p.z);
            let l = dx.dhypot(dz).max(1e-6);
            let mut q = p;
            g.collide_move(&mut q, dx / l * 0.06, dz / l * 0.06, PLAYER_R);
            g.player.pos = q;
            assert!(!leaf_hits(&g.cell_doors[ci], g.cell_doors[ci].open, q.x, q.z, PLAYER_R), "s{seed} L{level}: in the leaf at {q:?}");
        }
        let p = g.player.pos;
        assert!(p.distance_to(&engine::math::Vec3::new(c.x, p.y, c.z)) > 0.4, "s{seed} L{level}: walked to the leaf's middle");
    }
}

#[test]
fn a_leaf_turned_shut_moves_you_aside_and_never_passes_through_you() {
    for (seed, level) in [(4242, 1), (7, 1), (4242, 2), (7, 3)] {
        let mut g = floor(seed, level);
        let ci = in_a_cell(&mut g);
        let tile = g.cell_doors[ci].tile;
        // you stand in its sweep as you turn it (1.1 m in, under 1.24 m of leaf)
        let p = g.player.pos;
        let (hx, hz) = g.cell_doors[ci].hinge;
        assert!((p.x - hx).dhypot(p.z - hz) < 1.3, "s{seed} L{level}: the wheel's place is in the leaf's sweep");
        g.turn_cell_wheel(ci, true);
        let mut moved = 0.0f64;
        for k in 0..240 {
            let was = g.player.pos;
            g.update_cell_doors(1.0 / 60.0);
            let (d, p) = (&g.cell_doors[ci], g.player.pos);
            assert!(!leaf_hits(d, d.open, p.x, p.z, PLAYER_R), "s{seed} L{level}: frame {k}, the leaf at {:.3} is through you", d.open);
            let step = (p.x - was.x).dhypot(p.z - was.z);
            assert!(step <= LEAF_PUSH + 1e-9, "s{seed} L{level}: frame {k}, moved {step:.3} m at once");
            moved += step;
        }
        assert!(moved > 0.05, "s{seed} L{level}: the leaf swung through where you stood and moved you {moved:.3} m");
        assert_eq!(g.cell_doors[ci].open, 0.0, "s{seed} L{level}: it shut");
        let p = g.player.pos;
        assert_eq!((g.tx(p.x), g.tz(p.z)), tile, "s{seed} L{level}: still in the cell");
        // and swung open again, it moves you as it comes
        g.turn_cell_wheel(ci, false);
        for k in 0..240 {
            g.update_cell_doors(1.0 / 60.0);
            let (d, p) = (&g.cell_doors[ci], g.player.pos);
            assert!(!leaf_hits(d, d.open, p.x, p.z, PLAYER_R), "s{seed} L{level}: frame {k} opening, through you");
        }
        assert!((g.cell_doors[ci].open - OPEN).abs() < 0.2, "s{seed} L{level}: it opened ({:.2})", g.cell_doors[ci].open);
    }
}
