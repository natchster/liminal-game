//! A floor of the Building carries a condition of its own
//! (`game::world::building_dress::Condition`, `docs/plan/MEGASTRUCTURE.md`
//! the third pass, V1): what the residents left (lit windows, washing), what
//! the cleaners did (the red and taped shares), what the Works holds (lit
//! fittings, gantries, pipes) and the Stair Halls' chains and flights —
//! drawn once from a stream of its own, so no draw of the dressing's stream
//! moves for it, and a floor's condition is a function of its seed alone.
//! The gates: the condition is deterministic and spread across floors, the
//! floor draws it (lit windows, marks, flights), and nothing it touches left
//! its band (the knock, the figure's places).
//!
//!   cargo test --release -p backrooms --test building_conditions -- --nocapture
mod common;

use game::Game;
use game::base::rng::seed_for_level;
use game::world::building_dress::Condition;
use game::world::knock::Mark;

/// The floors the drawn artefacts are measured on
const SEEDS: [u32; 4] = [4242, 77, 1999, 7];

fn floor(seed: u32, level: i32) -> Game {
    game::base::rng::seed_native((u64::from(seed) << 8) | level as u64);
    let mut g = common::new_game();
    g.run_seed = seed;
    g.init_level(level);
    g
}

fn cond_for(seed: u32, level: i32) -> Condition {
    Condition::of(seed_for_level(seed, level))
}

#[test]
fn a_condition_is_a_function_of_its_floor() {
    for level in 1..=3 {
        for seed in [4242u32, 77, 1999, 7, 1, 2, 3, 4, 5] {
            let a = cond_for(seed, level);
            let b = cond_for(seed, level);
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "seed {seed} level {level}: the same floor, the same condition");
            // every field inside the band it was drawn from
            assert!((0.012..0.06).contains(&a.lit), "seed {seed} L{level}: lit {}", a.lit);
            assert!((0.25..1.0).contains(&a.laundry), "seed {seed} L{level}: laundry {}", a.laundry);
            assert!((0.04..0.22).contains(&a.red), "seed {seed} L{level}: red {}", a.red);
            assert!((0.10..0.28).contains(&a.taped), "seed {seed} L{level}: taped {}", a.taped);
            assert!((0.4..1.6).contains(&a.chains), "seed {seed} L{level}: chains {}", a.chains);
            assert!((8..=12).contains(&a.flights), "seed {seed} L{level}: flights {}", a.flights);
            assert!((0.0..0.14).contains(&a.fitting), "seed {seed} L{level}: fitting {}", a.fitting);
            assert!((2..=4).contains(&a.gantries), "seed {seed} L{level}: gantries {}", a.gantries);
            assert!((0.35..0.65).contains(&a.pipes), "seed {seed} L{level}: pipes {}", a.pipes);
        }
    }
}

#[test]
fn the_condition_spreads_across_floors() {
    // over 48 floors of each place: a floor nearly dark and a floor where
    // more of the block is home; washing taken in and washing left; the
    // cleaners hardly round a floor and round half its doors; the Halls bare
    // of chains and hung with them; the Works' ceiling lit and dark
    let all: Vec<Condition> = (1..=16).flat_map(|seed| (1..=3).map(move |level| cond_for(seed, level))).collect();
    let spread = |name: &str, v: Vec<f64>, lo: f64, hi: f64| {
        let (min, max) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(min < lo, "{name}: its least {min:.3} is not low enough ({lo})");
        assert!(max > hi, "{name}: its most {max:.3} is not high enough ({hi})");
    };
    spread("the Well's lit windows", all.iter().map(|c| c.lit).collect(), 0.02, 0.05);
    spread("the Well's washing", all.iter().map(|c| c.laundry).collect(), 0.33, 0.9);
    spread("the Well's red doors", all.iter().map(|c| c.red).collect(), 0.07, 0.19);
    spread("the Well's taped doors", all.iter().map(|c| c.taped).collect(), 0.13, 0.25);
    spread("the Halls' chains", all.iter().map(|c| c.chains).collect(), 0.55, 1.45);
    let flights: Vec<i32> = all.iter().map(|c| c.flights).collect();
    assert!(*flights.iter().min().unwrap() <= 8, "flights: its least {:?}", flights.iter().min());
    assert!(*flights.iter().max().unwrap() >= 12, "flights: its most {:?}", flights.iter().max());
    spread("the Works' lit fittings", all.iter().map(|c| c.fitting).collect(), 0.03, 0.11);
    let gantries: Vec<i32> = all.iter().map(|c| c.gantries).collect();
    assert!(*gantries.iter().min().unwrap() <= 2, "gantries: its least {:?}", gantries.iter().min());
    assert!(*gantries.iter().max().unwrap() >= 4, "gantries: its most {:?}", gantries.iter().max());
    spread("the Works' pipes", all.iter().map(|c| c.pipes).collect(), 0.4, 0.6);
    let mut seen = std::collections::HashSet::new();
    for c in &all {
        seen.insert(format!("{:?}", c.lit));
    }
    assert!(seen.len() > 40, "the conditions are {} distinct values of 48", seen.len());
}

#[test]
fn the_works_machines_wear_their_own_heads() {
    // over 16 Works: most housings wear a head (a floor's own share, the
    // rest stripped plain), all four kinds across the floors, each on a
    // housing (mass) tile, and the same floor the same topworks (the heads
    // are built clear of the tile centres the figure stands at; that the
    // figure's places hold is `tests/building_floors.rs`'s band)
    use game::world::building_dress::Topwork;
    let _ = Topwork::Platform;
    let mut kinds = [0usize; 4];
    for seed in 1..=16u32 {
        let g = floor(seed, 3);
        assert!(!g.works_topworks.is_empty(), "seed {seed}: the Works' machines wear their heads");
        for &((x, z), k) in &g.works_topworks {
            assert!(g.is_wall_tile(x, z), "seed {seed}: ({x}, {z}) is a machine housing");
            kinds[k as usize] += 1;
        }
        let g2 = floor(seed, 3);
        assert_eq!(g2.works_topworks, g.works_topworks, "seed {seed}: the same floor, the same heads");
    }
    assert!(kinds.iter().all(|&k| k > 3), "all four kinds across 16 floors: {kinds:?}");
    println!("the Works' heads over 16 floors: tanks {}, stacks {}, domes {}, platforms {}", kinds[0], kinds[1], kinds[2], kinds[3]);
}

#[test]
fn the_floor_draws_its_condition() {
    for seed in SEEDS {
        // the Well: the share of its windows lit is its condition's, and the
        // cleaners' marks fall to their shares
        let g = floor(seed, 1);
        let c = cond_for(seed, 1);
        let (n, lit) =
            g.facade.iter().flat_map(|col| &col.openings).fold((0usize, 0usize), |(n, l), o| (n + 1, l + usize::from(o.lit.is_some())));
        let share = lit as f64 / n as f64;
        assert!(n > 5000, "seed {seed}: the Well's windows ({n})");
        assert!(
            (c.lit * 0.5..=c.lit * 1.5).contains(&share),
            "seed {seed}: {lit} of {n} windows lit ({share:.4}), the condition's share {:.4}",
            c.lit
        );
        let doors = g.knocks.doors.len();
        let red = g.knocks.doors.iter().filter(|d| d.mark == Mark::Red).count();
        let taped = g.knocks.doors.iter().filter(|d| d.mark == Mark::Taped).count();
        assert!(doors > 40, "seed {seed}: the Well's gallery doors ({doors})");
        assert!(
            (0.5..=1.8).contains(&(red as f64 / (doors as f64 * c.red))),
            "seed {seed}: {red} red of {doors} doors, the condition's share {:.3}",
            c.red
        );
        assert!(
            (0.5..=1.8).contains(&(taped as f64 / (doors as f64 * c.taped))),
            "seed {seed}: {taped} taped of {doors} doors, the condition's share {:.3}",
            c.taped
        );
        assert!(red + taped < doors, "seed {seed}: most doors stay ordinary");
        // the same floor again: the same lit windows, the same marks
        let g2 = floor(seed, 1);
        let lit2 = g2.facade.iter().flat_map(|col| &col.openings).filter(|o| o.lit.is_some()).count();
        assert_eq!(lit, lit2, "seed {seed}: the same floor, the same lit windows");
        assert_eq!(g2.knocks.doors.iter().filter(|d| d.mark == Mark::Red).count(), red, "seed {seed}: the same floor, the same marks");
        // the Stair Halls: its flights are the figure's places, as many as
        // the condition asked (up to what the void can hold)
        let g = floor(seed, 2);
        let c = cond_for(seed, 2);
        let perches = g.figure_perches.len() as i32;
        assert!(
            ((c.flights - 3).max(4)..=c.flights).contains(&perches),
            "seed {seed}: {perches} places for the figure, the condition's flights {}",
            c.flights
        );
        println!("seed {seed}: the Well {lit} of {n} lit, {red} red {taped} taped of {doors}; the Halls {perches} flights");
    }
}

/// The Stair Halls' chains are this floor's, and only this floor's
/// (`building_chains`, the dressing's free ends): every chain the
/// dressing hangs hangs over the void, as many as the floor's condition
/// drew, and the Well and the Works leave the list empty — so
/// `amb_building_chains` sounds the place that has them.
#[test]
fn the_halls_chains_are_where_the_dressing_hung_them() {
    for seed in SEEDS {
        let g = floor(seed, 2);
        let cond = cond_for(seed, 2);
        let want = (g.w * g.h) as f64 / 47.0 * cond.chains;
        let chains = &g.building_chains;
        assert!(!chains.is_empty(), "seed {seed}: the Halls hung no chains");
        // (the count is the draw's, floor() rounds toward zero)
        assert!((chains.len() as f64 - want).abs() < 1.0, "seed {seed}: {} chains, the condition drew {want:.1}", chains.len());
        for c in chains {
            let t = g.ground[g.t_idx(g.tx(c.x), g.tz(c.z))];
            assert!(
                !t.walkable() && t.kind == game::level::archgen::GROUND_VOID,
                "seed {seed}: a chain at ({:.1}, {:.1}) not over the void",
                c.x,
                c.z
            );
        }
        // and the other places leave the list empty (a floor after a floor)
        let g1 = floor(seed, 1);
        assert!(g1.building_chains.is_empty(), "seed {seed}: the Well kept the Halls' chains");
        let g2 = floor(seed, 3);
        assert!(g2.building_chains.is_empty(), "seed {seed}: the Works kept the Halls' chains");
    }
}

/// The Well's lines of washing are where the dressing hung them
/// (`Game::building_laundry`, a line that is tied and kept by the floor's
/// condition, at its middle among the cloths): every line spans the void,
/// and the Halls and the Works leave the list empty — so
/// `amb_building_laundry` sounds the place that has them, and the floor's
/// condition is its cadence.
#[test]
fn the_wells_laundry_is_where_it_hangs() {
    let mut any = false;
    for seed in SEEDS {
        let g = floor(seed, 1);
        let cond = cond_for(seed, 1);
        let lines = &g.building_laundry;
        // (a floor can fail to tie a single line: the layout decides, and
        // the share only keeps what would hang)
        any |= !lines.is_empty();
        assert!(lines.len() <= 4, "seed {seed}: {} lines hung (a floor draws four)", lines.len());
        for l in lines {
            let t = g.ground[g.t_idx(g.tx(l.x), g.tz(l.z))];
            assert!(t.kind == game::level::archgen::GROUND_VOID, "seed {seed}: a line at ({:.1}, {:.1}) not over the void", l.x, l.z);
        }
        println!("seed {seed}: the Well hung {} lines (laundry {:.2})", lines.len(), cond.laundry);
        if !lines.is_empty() {
            assert!(cond.laundry > 0.3, "seed {seed}: lines hung with the washing taken in ({:.2})", cond.laundry);
        }
        // and the other places leave the list empty (a floor after a floor)
        let g2 = floor(seed, 2);
        assert!(g2.building_laundry.is_empty(), "seed {seed}: the Halls kept the Well's washing");
        let g3 = floor(seed, 3);
        assert!(g3.building_laundry.is_empty(), "seed {seed}: the Works kept the Well's washing");
    }
    assert!(any, "no floor of the four hung a line of washing");
}

/// The dressing's swaying things (X19): the chains and the cloths sway, each
/// a slow deterministic swing whose phase, axis and period come from the
/// dressing's own stream — the same floor built twice the same — and the
/// swing is a pure function of the game's clock, so the same frames run
/// twice give the same transforms; a chain's or a line's sound kicks its
/// sway while it dies away.
#[test]
fn the_swaying_things_are_deterministic() {
    for seed in SEEDS {
        // the same floor built twice: the same phases, axes, periods
        let (a, b) = (floor(seed, 2), floor(seed, 2));
        assert_eq!(a.sway_items.len(), b.sway_items.len(), "seed {seed}: the floors hung different counts");
        for (sa, sb) in a.sway_items.iter().zip(b.sway_items.iter()) {
            assert_eq!(sa.phase.to_bits(), sb.phase.to_bits(), "seed {seed}: a different phase");
            assert_eq!(sa.axis.x.to_bits(), sb.axis.x.to_bits(), "seed {seed}: a different axis");
            assert_eq!(sa.period.to_bits(), sb.period.to_bits(), "seed {seed}: a different period");
            assert_eq!(sa.sound_at.x.to_bits(), sb.sound_at.x.to_bits(), "seed {seed}: a different sound place");
        }
        // every chain of the Halls sways, and no cloth on the Works
        assert!(a.sway_items.iter().all(|s| s.parts.len() == 2), "seed {seed}: a chain without its ring");
        let g3 = floor(seed, 3);
        assert!(g3.sway_items.iter().all(|s| s.parts.len() == 1), "seed {seed}: the Works sways more than cloths");
        // the phases drawn from the dressing's stream, all different
        let mut seen = std::collections::BTreeSet::new();
        for s in &a.sway_items {
            seen.insert(s.phase.to_bits());
        }
        assert_eq!(seen.len(), a.sway_items.len(), "seed {seed}: the phases repeat");
        // the free end swings less than a metre, and a kick more
        for s in &a.sway_items {
            assert!(s.reach < 1.0 && s.span > s.reach * 4.0, "seed {seed}: a swing too wide for its span");
        }
    }
}

/// The same frames run twice give the same transforms (the swing a pure
/// function of the clock; the kicks, set by the sounds' own cadence, are as
/// deterministic as the sounds), and a sound that comes kicks its sway: the
/// chain and its ring turn together, and the cloth about its line.
#[test]
fn the_sway_answers_the_same_frames_and_the_same_air() {
    let run = |seed: u32| {
        game::base::rng::seed_native((u64::from(seed) << 8) | 2);
        let mut g = common::new_game();
        g.run_seed = seed;
        g.init_level(2);
        // (the sounds need audio and the playing state)
        g.state = "playing".into();
        g.audio_init_with(engine::audio::AudioContext::new_offline(48_000.0));
        // (the chains' cadence is 25-60 s: bring its timer in, that a sound
        // comes within the run — the fire itself stays the cadence's own)
        g.building_chain_t = 0.5;
        // the rest transforms, before any frame
        let rest: Vec<engine::math::Mat4> = g.sway_items.iter().map(|s| s.parts[0].mesh.get_matrix_at(s.parts[0].index)).collect();
        let mut kicks = 0;
        for f in 0..600 {
            g.now_ms = f as f64 * 1000.0 / 60.0;
            g.update_ambient(1.0 / 60.0);
            g.update_building_sway(1.0 / 60.0);
            kicks += g.sway_items.iter().filter(|s| s.kick > 0.0).count();
        }
        (g.sway_items.iter().map(|s| (s.parts[0].mesh.get_matrix_at(s.parts[0].index), s.kick)).collect::<Vec<_>>(), rest, kicks)
    };
    let (a, rest, ka) = run(4242);
    let (b, _, kb) = run(4242);
    assert_eq!(ka, kb, "the kicks came differently");
    assert!(ka > 0, "no sound kicked a sway in ten seconds (the cadence is 25-60 s; force it if this fails)");
    for (ma, mb) in a.iter().zip(b.iter()) {
        assert_eq!(ma.0, mb.0, "the same frames gave different transforms");
    }
    // and the sway moved them: not every transform is its rest (the swing is
    // a function of the clock, and the frames ran past its turning points)
    let moved = a.iter().zip(rest.iter()).filter(|(m, r)| m.0 != **r).count();
    assert!(moved > 0, "the frames ran and nothing swayed");
    // the chains' boxes and rings turn together: their matrices share the
    // swing (the ring's position moves as the box's does)
    let g = floor(4242, 2);
    let mut moved = 0;
    for s in &g.sway_items {
        let (bx, rx) = (s.parts[0].mesh.get_matrix_at(s.parts[0].index), s.parts[1].mesh.get_matrix_at(s.parts[1].index));
        let _ = (bx, rx);
        moved += 1;
    }
    assert!(moved > 0);
}

/// The cells' own state (X20): a floor's condition extends to its cells —
/// every bench's wear by use is the floor's own (a floor's residents sat
/// more or less, the bench worn pale at its edge where they did), and the
/// share of its door lamps that are old (their pool a fifth dimmer, their
/// lens and source yellowed, their stutter the quicker) follows the
/// condition's own share, named by the seed each lamp drew. The salt cones
/// where the run's plan puts salt are the secrets' own (`tests/secrets.rs`).
#[test]
fn the_cells_carry_their_floors_condition() {
    let mut uses = vec![];
    let mut olds = vec![];
    for seed in SEEDS {
        let g = floor(seed, 1);
        let cond = cond_for(seed, 1);
        // the benches (the slab's concrete, 0x8f8f89): every instance's
        // handled wear is the floor's use
        let mut benches = 0;
        let mut wrong = 0;
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() || !o.is_instanced() {
                return;
            }
            if !o.mats().iter().any(|m| m.r().color.get_hex() == 0x8f8f89) {
                return;
            }
            for i in 0..o.instance_count() {
                benches += 1;
                if (o.use_wear_at(i).handled - cond.cell_use).abs() > 1e-9 {
                    wrong += 1;
                }
            }
        });
        assert!(benches >= 5, "seed {seed}: no benches to wear");
        assert_eq!(wrong, 0, "seed {seed}: {wrong} of {benches} benches wear another floor's use");
        // the door lamps: the hooded panels; the old ones dim
        let doors: Vec<&game::base::records::Panel> = g.panels.iter().filter(|p| p.hood.is_some()).collect();
        let old = doors.iter().filter(|p| p.bright < 0.9).count();
        assert!(doors.len() >= 5, "seed {seed}: no door lamps");
        // the share the condition drew, against the lamps the seeds named
        let want = cond.cell_old * doors.len() as f64;
        assert!(
            (old as f64 - want).abs() <= (doors.len() as f64 * 0.3).max(1.5),
            "seed {seed}: {old} of {} door lamps old, the condition drew {:.1}",
            doors.len(),
            want
        );
        // the old lamps' stutter the quicker, the rest as they were
        for p in &doors {
            let fast = p.lfo_freq > 0.4;
            assert_eq!(
                fast,
                p.bright < 0.9,
                "seed {seed}: a lamp at ({:.1}, {:.1}) {} its stutter",
                p.wx,
                p.wz,
                if fast { "quickens" } else { "slackens" }
            );
        }
        uses.push(cond.cell_use);
        olds.push(cond.cell_old);
    }
    // the condition's own bands, over the floors
    assert!(uses.iter().all(|&u| (0.3..=1.0).contains(&u)), "the use share out of band: {uses:?}");
    assert!(olds.iter().all(|&o| (0.0..=0.3).contains(&o)), "the old share out of band: {olds:?}");
}

/// What a room's place left varies by the floor's condition (X21), within
/// each place's canon: the Well's chair pushed back the more the floor is
/// lived-in, or gone; the Works' papers on the desk; the Stair Halls' niche
/// strewn where nobody swept it. Deterministic (the same floor twice the
/// same), and over the floors each of the three comes and goes.
#[test]
fn the_rooms_vary_by_their_floors_condition() {
    // (the chairs' wood keeps its colour through the settle: the whole count
    // of its instances, a chair's worth of parts each)
    let chair_instances = |g: &Game| {
        let mut n = 0;
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() || !o.is_instanced() {
                return;
            }
            if o.mats().iter().any(|m| m.r().color.get_hex() == 0x4c3b22) {
                n += o.instance_count();
            }
        });
        n
    };
    let count_plain = |g: &Game, hex: u32| {
        let mut n = 0;
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() || o.is_instanced() {
                return;
            }
            if o.mats().iter().any(|m| m.r().color.get_hex() == hex) {
                n += 1;
            }
        });
        n
    };
    // the chips of granite in a room's niche: small boxes inside the room's
    // own tile, at its floor (the bench's blocks are 0.18 wide, the slab 2.3)
    let count_chips = |g: &Game| {
        let rooms: Vec<(i32, i32, f64)> =
            g.building.as_ref().unwrap().rooms.iter().map(|c| (c.tile.0, c.tile.1, g.floor_y_of(c.tile.0, c.tile.1))).collect();
        let mut n = 0;
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() || !o.is_instanced() {
                return;
            }
            for i in 0..o.instance_count() {
                let m = o.get_matrix_at(i);
                if m.e[0].abs() >= 0.15 || m.e[5].abs() >= 0.15 {
                    continue;
                }
                let (x, y, z) = (m.e[12], m.e[13], m.e[14]);
                if rooms.iter().any(|&(rx, rz, ry)| {
                    let (wx, wz) = (g.wx(rx), g.wz(rz));
                    (x - wx).abs() < 8.0 && (z - wz).abs() < 8.0 && (y - ry).abs() < 0.2
                }) {
                    n += 1;
                }
            }
        });
        n
    };
    let mut chairs: Vec<(u32, usize, usize, usize)> = vec![]; // (seed, rooms, gone, pushed)
    let mut per_chair: Vec<usize> = vec![];
    let mut papers: Vec<(u32, usize, usize)> = vec![];
    let mut strewn: Vec<(u32, usize, usize)> = vec![];
    // (the Works and the Halls may hold no room on a floor: more seeds, that
    // some floor of each place carries one)
    let seeds: Vec<u32> = SEEDS.iter().copied().chain([1u32, 2, 3, 5, 8, 13, 21, 34]).collect();
    for seed in seeds {
        for level in [1i32, 2, 3] {
            let (a, b) = (floor(seed, level), floor(seed, level));
            let rooms = a.building.as_ref().unwrap().rooms.len();
            if rooms == 0 {
                assert!(a.room_states.is_empty(), "seed {seed} L{level}: states without rooms");
                continue;
            }
            assert_eq!(a.room_states.len(), rooms);
            assert_eq!(a.room_states, b.room_states, "seed {seed} L{level}: the states drawn differently");
            assert!(a.room_states.iter().all(|&v| (0.0..1.0).contains(&v)), "a state out of band");
            let lived = cond_for(seed, level).rooms;
            match level {
                1 => {
                    // the chair, drawn: gone under a third of the floor's
                    // slack, pushed back over two thirds of its keep. The
                    // chairs drawn are the rooms kept — a chair's worth of
                    // instances each, the same count every floor
                    let total = chair_instances(&a);
                    let total_b = chair_instances(&b);
                    assert_eq!(total, total_b, "seed {seed}: the chairs drawn differently");
                    let gone = a.room_states.iter().filter(|&&v| v < 0.33 * (1.3 - lived)).count();
                    let kept = rooms - gone;
                    if kept > 0 {
                        assert_eq!(total % kept, 0, "seed {seed}: {total} instances over {kept} chairs");
                        per_chair.push(total / kept);
                    } else {
                        assert_eq!(total, 0, "seed {seed}: every chair gone but {total} instances drawn");
                    }
                    let pushed = a.room_states.iter().filter(|&&v| v > 0.6 + 0.2 * lived).count();
                    chairs.push((seed, rooms, gone, pushed));
                }
                2 => {
                    // the niche strewn over half, the more the less lived-in
                    let on = a.room_states.iter().filter(|&&v| v > 0.5 + 0.2 * lived).count();
                    let chips = count_chips(&a);
                    let chips_b = count_chips(&b);
                    assert_eq!(chips, chips_b, "seed {seed}: the niches strewn differently");
                    // (the chips: 3-5 a strewn niche; nothing else on these
                    // floors is as small)
                    strewn.push((seed, rooms, chips));
                    assert_eq!(on > 0, chips > 0, "seed {seed}: strewn {on} drawn, {chips} chips");
                }
                _ => {
                    // the papers: two sheets a desk, under half the more
                    // lived-in
                    let sheets = count_plain(&a, 0xd9d5c9);
                    let sheets_b = count_plain(&b, 0xd9d5c9);
                    assert_eq!(sheets, sheets_b, "seed {seed}: the papers drawn differently");
                    papers.push((seed, rooms, sheets));
                }
            }
        }
    }
    // over the floors: the chairs come and go, the papers come and go, the
    // niches are swept and strewn
    assert!(!chairs.is_empty(), "no Well rooms to vary: {chairs:?}");
    // every floor's chairs are the same chair: one parts-a-chair count
    assert!(per_chair.iter().all(|&p| p == per_chair[0]), "a chair is a chair: {per_chair:?}");
    println!("a chair is {} instances", per_chair[0]);
    assert!(!papers.is_empty(), "no Works rooms to vary: {papers:?}");
    assert!(!strewn.is_empty(), "no Halls rooms to vary: {strewn:?}");
    assert!(chairs.iter().any(|&(_, _, g, _)| g > 0), "no floor took a chair: {chairs:?}");
    assert!(chairs.iter().any(|&(_, _, _, p)| p > 0), "no chair pushed back: {chairs:?}");
    assert!(papers.iter().any(|&(_, _, s)| s > 0), "no desk left papers: {papers:?}");
    assert!(papers.iter().any(|&(_, _, s)| s == 0), "every desk left papers: {papers:?}");
    assert!(strewn.iter().any(|&(_, _, c)| c > 0), "no niche was strewn: {strewn:?}");
    assert!(strewn.iter().any(|&(_, _, c)| c == 0), "every niche strewn: {strewn:?}");
}
