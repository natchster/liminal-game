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
    each_floor(&[(4242, 1), (7, 1)], every_door_of);
}

#[test]
fn no_door_of_the_stair_halls_is_walked_into() {
    each_floor(&[(4242, 2), (7, 2)], every_door_of);
}

#[test]
fn no_door_of_the_works_is_walked_into() {
    each_floor(&[(4242, 3), (7, 3)], every_door_of);
}

#[test]
fn no_door_of_the_rooms_is_walked_into() {
    // the Lobby's lifts, a floor with the Stairwell's door, an exit door
    each_floor(&[(4242, 4), (4242, 5), (4242, 9)], every_door_of);
}

/// `f` on each of the floors side by side, each on a thread of its own: a
/// floor seeds its own per-frame stream, so it plays the same on any
/// thread. A failure in one is raised here, as the test's.
fn each_floor(jobs: &[(u32, i32)], f: impl Fn(u32, i32) + Sync) {
    std::thread::scope(|sc| {
        let f = &f;
        let hs: Vec<_> = jobs
            .iter()
            .map(|&(seed, level)| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, move || f(seed, level)).unwrap())
            .collect();
        hs.into_iter().for_each(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
    });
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

/// A lamp post stops a body (`MILESTONES.md` 15): the Stair Halls' and the
/// Works' posts stand 35 cm off the edge a body walks along, and a body
/// walking into one stops at it as at a real post — the lamp and its light
/// stay where they are. The Well's hang from no post and stop nothing.
#[test]
fn a_lamp_post_stops_a_body() {
    use game::base::config::{EYE, WALK};
    for (seed, level) in [(4242u32, 2), (4242, 3), (77, 2), (77, 3)] {
        let mut g = floor(seed, level);
        let plan = g.building.as_ref().unwrap().clone();
        let posts = g.lamp_post_boxes(&plan);
        assert!(!posts.is_empty(), "s{seed} L{level}: the floor has posts");
        let mut stopped = 0;
        for b in &posts {
            // the post's centre, in world metres, and the tile it stands in
            let (u, v) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
            let (x, z) =
                ((u as f64 - g.w as f64 / 2.0) * game::base::config::CELL, (v as f64 - g.h as f64 / 2.0) * game::base::config::CELL);
            let (tx, tz) = (g.tx(x), g.tz(z));
            // stand at the tile's centre (open floor) and walk at the post
            let (cx, cz) = (g.wx(tx), g.wz(tz));
            let floor_y = g.floor_y_at(cx, cz);
            if (floor_y - b[4] as f64).abs() > 0.2 {
                continue; // (a post whose foot is not the centre's floor: a storey step)
            }
            let (dx, dz) = (x - cx, z - cz);
            g.player.pos = engine::math::Vec3::new(cx, floor_y + EYE, cz);
            g.player.yaw = (-dx).datan2(-dz);
            g.keys.insert("KeyW".into());
            let mut got_in = false;
            for _ in 0..120 {
                g.perf_t += 1.0 / 60.0;
                g.now_ms += 1000.0 / 60.0;
                g.fixed_step_dt = 1.0 / 60.0;
                g.frame(1.0 / 60.0);
                g.fixed_step_dt = 0.0;
                // the body a circle of PLAYER_R: nearer than this to the
                // post's centre and it is inside the box (7 cm across)
                let d = (g.player.pos.x - x).dhypot(g.player.pos.z - z);
                if d < game::base::config::PLAYER_R + 0.035 - 0.02 {
                    got_in = true;
                    break;
                }
            }
            assert!(!got_in, "s{seed} L{level}: walked into the post at ({x:.2}, {z:.2})");
            // and it did walk: the post held it up short (not walls, not
            // nothing) — the body is within a step of the post, stopped.
            // (a stand blocked by other things — a railing, a corner — is
            // not this post's fault: the post is only held to where the
            // body could press on it)
            let d = (g.player.pos.x - x).dhypot(g.player.pos.z - z);
            if d >= 1.0 {
                println!("s{seed} L{level}: the post at ({x:.2}, {z:.2}) not approached from its tile's centre ({d:.2} m)");
                continue;
            }
            stopped += 1;
        }
        assert!(stopped >= 2, "s{seed} L{level}: only {stopped} posts walked at");
        println!("s{seed} L{level}: {stopped} of {} posts stopped a body", posts.len());
        let _ = WALK;
    }
    // the Well: its lamps hang from the walls, no post, no box
    let g = floor(4242, 1);
    let plan = g.building.as_ref().unwrap().clone();
    assert!(g.lamp_post_boxes(&plan).is_empty(), "the Well's lamps hang from no post");
}
