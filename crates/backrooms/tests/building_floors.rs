//! The way down a floor of the Building, and what is off it
//! (`docs/design/MEGASTRUCTURE.md` G3, `docs/plan/MILESTONES.md` 3): every floor, built
//! with its dressing, keeps what makes a way worth finding (choices, loops,
//! flights, the door seen, somewhere for the figure to stand) and what makes
//! leaving it worth it (a dead end holds something: water, a battery, a
//! note, a thing put away; her trail; notes, water and batteries enough).
//!
//!   cargo test --release -p backrooms --test building_floors -- --nocapture   # the audit's table
mod common;

use engine::dmath::DMath;
use game::Game;
use game::level::building::{Navigation, PLAT, navigation};

const SEEDS: std::ops::RangeInclusive<u32> = 1..=24;

/// One floor, measured
#[derive(Debug, Clone)]
struct Audit {
    seed: u32,
    level: i32,
    nav: Navigation,
    /// dead ends, and those with something on them
    dead_ends: usize,
    holding: usize,
    water: usize,
    batteries: usize,
    notes: usize,
    secrets: usize,
    /// her trail's marks, and trails that are not hers
    trail: usize,
    false_trails: usize,
    /// where the figure across the void may stand
    perches: usize,
    /// things that lie where nobody reaches (water, batteries, notes, what
    /// is put away): a floor's walk distances say none may
    lost: Vec<String>,
}

fn floor(seed: u32, level: i32) -> Game {
    game::base::rng::seed_native((u64::from(seed) << 8) | level as u64);
    let mut g = common::new_game();
    g.run_seed = seed;
    g.init_level(level);
    g.state = "playing".into();
    g
}

fn audit(seed: u32, level: i32) -> Audit {
    let g = floor(seed, level);
    let (l, p) = (g.layout.clone().expect("a layout"), g.building.clone().expect("a Building floor"));
    let nav = navigation(&l, &p);
    let at = |x: f64, z: f64| (g.tx(x), g.tz(z));
    let mut things: Vec<(i32, i32)> = vec![];
    things.extend(g.almonds.iter().map(|a| at(a.g.pos().x, a.g.pos().z)));
    things.extend(g.battery_items.iter().map(|a| at(a.g.pos().x, a.g.pos().z)));
    things.extend(g.lore_notes.iter().map(|n| at(n.g.pos().x, n.g.pos().z)));
    things.extend(g.secrets.list.iter().map(|s| s.plan.tile));
    // (X10: nothing lies where nobody reaches — every thing the floor
    // holds stands on a tile the body can walk to from the arrival, the
    // floor's reach and not the eye's)
    let ds = game::level::building::walk_from(&l, &[p.spawn]);
    let idx = |x: i32, z: i32| (z * l.w + x) as usize;
    let mut lost = vec![];
    let mut reached = |what: &str, x: f64, z: f64| {
        let (tx, tz) = (g.tx(x), g.tz(z));
        if !g.in_grid(tx, tz) || ds[idx(tx, tz)] < 0 {
            lost.push(format!("{what} at ({x:.1}, {z:.1})"));
        }
    };
    for a in &g.almonds {
        reached("almond water", a.g.pos().x, a.g.pos().z);
    }
    for b in &g.battery_items {
        reached("battery", b.g.pos().x, b.g.pos().z);
    }
    for n in &g.lore_notes {
        reached("note", n.g.pos().x, n.g.pos().z);
    }
    for sec in &g.secrets.list {
        let (tx, tz) = sec.plan.tile;
        if !g.in_grid(tx, tz) || ds[idx(tx, tz)] < 0 {
            lost.push(format!("a thing put away at tile {tx},{tz}"));
        }
    }
    let ends: Vec<_> = p.nodes.iter().filter(|n| n.degree == 1 && (n.x, n.z) != (1, 1)).collect();
    // (X22: a dead end at the parapet over the well itself pays with the
    // view — the drop all the way down — and holds nothing)
    let on_platform =
        |n: &&game::level::building::Node, t: &(i32, i32)| (n.x..n.x + PLAT).contains(&t.0) && (n.z..n.z + PLAT).contains(&t.1);
    let holding = ends
        .iter()
        .filter(|n| things.iter().any(|&(x, z)| on_platform(n, &(x, z))) || g.view_ends.iter().any(|v| on_platform(n, v)))
        .count();
    Audit {
        seed,
        level,
        nav,
        dead_ends: ends.len(),
        holding,
        water: g.almonds.len(),
        batteries: g.battery_items.len(),
        notes: g.lore_notes.len(),
        secrets: g.secrets.list.len(),
        trail: g.story.trail.len(),
        false_trails: g.story.false_trails.len(),
        perches: g.figure_perches.len(),
        lost,
    }
}

/// The `(seed, level)` jobs run on a few threads, a chunk of them each: as
/// many floors held at once as there are threads, not one a job (72 built
/// levels at once was the suite's peak of memory; the chunks are as fast,
/// and the results come back in the jobs' order)
fn chunks<T: Send>(jobs: Vec<(u32, i32)>, each: impl Fn(u32, i32) -> T + Sync) -> Vec<T> {
    let n = jobs.len();
    let workers = std::thread::available_parallelism().map_or(4, |c| c.get()).clamp(1, 8);
    let per = n.div_ceil(workers);
    std::thread::scope(|sc| {
        let mut hs = vec![];
        for w in 0..workers {
            let (jobs, each) = (&jobs, &each);
            let (lo, hi) = ((w * per).min(n), ((w + 1) * per).min(n));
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

/// Every floor of levels 1-3 of `SEEDS`, built side by side
fn audits() -> Vec<Audit> {
    let jobs: Vec<(u32, i32)> = SEEDS.flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    chunks(jobs, audit)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

#[test]
fn the_way_and_what_is_off_it() {
    let all = audits();
    println!(
        "level | way tiles | detour | flights | choices | dead ends (holding) | door seen | water | batteries | notes | secrets | her marks | false trails | perches"
    );
    for level in 1..=3 {
        let f: Vec<&Audit> = all.iter().filter(|a| a.level == level).collect();
        let m = |g: &dyn Fn(&Audit) -> f64| median(f.iter().map(|a| g(a)).collect());
        let min = |g: &dyn Fn(&Audit) -> f64| f.iter().map(|a| g(a)).fold(f64::INFINITY, f64::min);
        println!(
            "L{level} | {} | {:.2} | {} | {} | {} ({}) | {}/{} | {} (min {}) | {} (min {}) | {} (min {}) | {} | {} (min {}) | {} | {} (min {})",
            m(&|a| a.nav.path as f64),
            m(&|a| a.nav.detour),
            m(&|a| a.nav.flights as f64),
            m(&|a| a.nav.decisions as f64),
            m(&|a| a.dead_ends as f64),
            m(&|a| a.holding as f64),
            f.iter().filter(|a| a.nav.door_seen).count(),
            f.len(),
            m(&|a| a.water as f64),
            min(&|a| a.water as f64),
            m(&|a| a.batteries as f64),
            min(&|a| a.batteries as f64),
            m(&|a| a.notes as f64),
            min(&|a| a.notes as f64),
            m(&|a| a.secrets as f64),
            m(&|a| a.trail as f64),
            min(&|a| a.trail as f64),
            m(&|a| a.false_trails as f64),
            m(&|a| a.perches as f64),
            min(&|a| a.perches as f64),
        );
    }
    let empty: Vec<String> = all
        .iter()
        .filter(|a| a.holding < a.dead_ends)
        .map(|a| format!("seed {} L{}: {} of {} dead ends hold nothing", a.seed, a.level, a.dead_ends - a.holding, a.dead_ends))
        .collect();
    println!("dead ends with nothing on them: {} floors of {}\n{}", empty.len(), all.len(), empty.join("\n"));
    // what is off the way: a dead end is worth its walk
    assert!(empty.is_empty(), "a dead end holds something or pays with the view (X22): {empty:#?}");
    let mut short = vec![];
    for a in &all {
        let tag = format!("seed {} L{}", a.seed, a.level);
        // the way: a detour, flights, choices (G1's bands, held since)
        if a.nav.detour < 1.7 || a.nav.flights < 2 || a.nav.decisions < 1 {
            short.push(format!(
                "{tag}: the way is plain (detour {:.2}, {} flights, {} choices)",
                a.nav.detour, a.nav.flights, a.nav.decisions
            ));
        }
        // what lies about, her trail, somewhere for the figure
        if a.water < 2 || a.batteries < 1 || a.notes < 2 {
            short.push(format!("{tag}: {} water, {} batteries, {} notes", a.water, a.batteries, a.notes));
        }
        if !a.lost.is_empty() {
            short.push(format!("{tag}: {} of what it holds is out of reach: {}", a.lost.len(), a.lost.join(", ")));
        }
        if a.trail < 15 {
            short.push(format!("{tag}: her trail has {} marks", a.trail));
        }
        if a.perches < 4 {
            short.push(format!("{tag}: {} places for the figure", a.perches));
        }
    }
    assert!(short.is_empty(), "{short:#?}");
    // the door is seen from near the arrival on nearly every floor
    let seen = all.iter().filter(|a| a.nav.door_seen).count();
    assert!(seen * 100 >= all.len() * 90, "the door seen from near the arrival on {seen} of {} floors", all.len());
}

/// The places off the walks (`docs/design/MEGASTRUCTURE.md` G4): each room is
/// reached from the arrival, closed on its three other sides by building a
/// storey high, off the way to the door (its walk is not on the way: never a
/// room only the way passes), and holds something
#[test]
fn the_rooms_off_the_walks() {
    let jobs: Vec<(u32, i32)> = SEEDS.flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let floors: Vec<(i32, usize, Vec<String>)> = chunks(jobs, rooms_of);
    let mut wrong = vec![];
    for level in 1..=3 {
        let mut c: Vec<usize> = floors.iter().filter(|f| f.0 == level).map(|f| f.1).collect();
        c.sort();
        println!("L{level}: rooms a floor, median {} (least {}, most {})", c[c.len() / 2], c[0], c[c.len() - 1]);
        // the Stair Halls are flights between piers, and the Works' walks
        // run between machines: few walks there are floor beside building
        // closed on three sides (the Well's ring of building has many)
        let least = if level == 1 { 2 } else { 1 };
        let none = c.iter().filter(|&&n| n == 0).count();
        println!("L{level}: {none} of {} floors without a room", c.len());
        assert!(c[c.len() / 2] >= least, "L{level}: a floor has at least {least} rooms off its walks, mostly");
    }
    for f in &floors {
        wrong.extend(f.2.iter().cloned());
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A floor's rooms: how many, and what is wrong with each
fn rooms_of(seed: u32, level: i32) -> (i32, usize, Vec<String>) {
    use game::level::archgen::{DIRS, GROUND_MASS};
    use game::level::building::{ROOM_HEADROOM, walk_from};
    let g = floor(seed, level);
    let (l, p) = (g.layout.as_ref().unwrap(), g.building.as_ref().unwrap());
    let idx = |x: i32, z: i32| (z * l.w + x) as usize;
    let ds = walk_from(l, &[p.spawn]);
    let de = walk_from(l, &[p.exit]);
    let path = de[idx(p.spawn.0, p.spawn.1)];
    let at = |x: f64, z: f64| (g.tx(x), g.tz(z));
    let things: Vec<(i32, i32)> = g
        .almonds
        .iter()
        .chain(&g.battery_items)
        .map(|a| at(a.g.pos().x, a.g.pos().z))
        .chain(g.lore_notes.iter().map(|n| at(n.g.pos().x, n.g.pos().z)))
        .collect();
    let mut wrong = vec![];
    for r in &p.rooms {
        let (x, z) = r.tile;
        let tag = format!("seed {seed} L{level} room {x},{z}");
        if ds[idx(x, z)] < 0 {
            wrong.push(format!("{tag}: not reached from the arrival"));
        }
        // (the room is a dead end, so never on the way itself: its walk is
        // what may not be)
        let (wx, wz) = (x + DIRS[r.door][0], z + DIRS[r.door][1]);
        if ds[idx(wx, wz)] + de[idx(wx, wz)] == path {
            wrong.push(format!("{tag}: its walk {wx},{wz} is on the way"));
        }
        let floor_h = l.ground[idx(x, z)].h0;
        for (k, dd) in DIRS.iter().enumerate() {
            let n = l.ground[idx(x + dd[0], z + dd[1])];
            if k != r.door && n.kind != GROUND_MASS {
                wrong.push(format!("{tag}: open on side {k}"));
            }
            if k != r.door && n.h1 < floor_h + ROOM_HEADROOM {
                wrong.push(format!("{tag}: side {k} stops {:.1} m over its floor", n.h1 - floor_h));
            }
        }
        if !things.contains(&(x, z)) {
            wrong.push(format!("{tag}: holds nothing"));
        }
    }
    (level, p.rooms.len(), wrong)
}

/// The flights' treads are in step (the visual playtest's finding, closed
/// by the flights' rework of `MILESTONES.md` 11 and held here since X11):
/// two stair tiles side by side across the run are one wide flight — their
/// heights equal, so their treads align — and a flight spanning tiles along
/// the run keeps one rhythm, its heights joining and its tread depths equal
/// (the arrival's flight of seed 4242's Works is two tiles, 16 steps).
#[test]
fn the_flights_treads_are_in_step() {
    use game::base::config::CELL;
    use game::level::archgen::{DIRS, GROUND_STAIR};
    let jobs: Vec<(u32, i32)> = (1..=24u32).flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let wrong: Vec<Vec<String>> = chunks(jobs, |seed, level| {
        let g = floor(seed, level);
        let l = g.layout.as_ref().unwrap();
        let idx = |x: i32, z: i32| (z * l.w + x) as usize;
        let rise = |h0: f64, h1: f64| (h1 - h0).abs();
        let steps = |h0: f32, h1: f32| (rise(h0.into(), h1.into()) / 0.18).round().max(1.0) as usize;
        let cell = CELL;
        let mut wrong = vec![];
        for z in 0..l.h {
            for x in 0..l.w {
                let g0 = &l.ground[idx(x, z)];
                if g0.kind != GROUND_STAIR {
                    continue;
                }
                let d = g0.dir as usize;
                // along the run: one flight, one rhythm
                let (nx, nz) = (x + DIRS[d][0], z + DIRS[d][1]);
                if nx >= 0 && nz >= 0 && nx < l.w && nz < l.h {
                    let g1 = &l.ground[idx(nx, nz)];
                    if g1.kind == GROUND_STAIR && g1.dir == g0.dir {
                        let (n0, n1) = (steps(g0.h0, g0.h1), steps(g1.h0, g1.h1));
                        let (d0, d1) = (cell / n0 as f64, cell / n1 as f64);
                        let joins = if g0.h1 > g0.h0 { g1.h0 == g0.h1 } else { g1.h1 == g0.h0 };
                        if g0.h1 > g0.h0 && g1.h1 > g1.h0 {
                            // both climb the same way: the heights carry on
                            if !(joins && (d0 - d1).abs() <= 0.03) {
                                wrong.push(format!(
                                    "seed {seed} L{level}: the flight at {x},{z} (h0 {:.2} h1 {:.2}, {n0} steps) then {nx},{nz} (h0 {:.2} h1 {:.2}, {n1}): the rhythm breaks",
                                    g0.h0, g0.h1, g1.h0, g1.h1
                                ));
                            }
                        }
                    }
                }
                // across the run: one wide flight, its treads level
                let (ax, az) = (-DIRS[d][1], DIRS[d][0]);
                for k in [1, -1] {
                    let (nx, nz) = (x + ax * k, z + az * k);
                    if nx < 0 || nz < 0 || nx >= l.w || nz >= l.h {
                        continue;
                    }
                    let g1 = &l.ground[idx(nx, nz)];
                    if g1.kind == GROUND_STAIR && g1.dir == g0.dir && (g1.h0 != g0.h0 || g1.h1 != g0.h1) {
                        wrong.push(format!(
                            "seed {seed} L{level}: stair {x},{z} (h0 {:.2} h1 {:.2}) beside {nx},{nz} (h0 {:.2} h1 {:.2}): their treads are out of step",
                            g0.h0, g0.h1, g1.h0, g1.h1
                        ));
                    }
                }
            }
        }
        wrong
    });
    let wrong: Vec<String> = wrong.into_iter().flatten().collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The cells' benches are made and worn as the rooms' furniture is (X14): a
/// poured-concrete slab on two brackets, not a flat dark box — its material
/// settled (Phong, the shader's wear), its wear by use the bench's own,
/// measured from the floor under each instance (`Node::use_wear`), as many
/// pieces as the floor has cells
#[test]
fn the_cells_benches_are_worn_furniture() {
    let jobs: Vec<(u32, i32)> = (1..=6u32).flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let bad: Vec<Vec<String>> = chunks(jobs, |seed, level| {
        let g = floor(seed, level);
        let cells = g.building.as_ref().unwrap().cells.len();
        // the bench's concrete, before the settle: 0x8f8f89
        let (mut instances, mut mats) = (0, vec![]);
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() {
                return;
            }
            // (a lone piece in a chunk stays a plain mesh)
            let n = if o.is_instanced() { o.instance_count() } else { 1 };
            for m in o.mats() {
                if m.r().color.get_hex() == 0x8f8f89 {
                    instances += n;
                    mats.push(m);
                }
            }
        });
        let mut bad = vec![];
        if instances < cells * 3 {
            bad.push(format!("seed {seed} L{level}: {instances} bench instances for {cells} cells (a slab and two brackets each)"));
        }
        for m in mats {
            let r = m.r();
            if r.wear != 1.0 || r.wear_use != 1.0 || r.kind != engine::material::MatKind::Phong {
                bad.push(format!("seed {seed} L{level}: the bench unsettled (wear {:.2} use {:.2} {:?})", r.wear, r.wear_use, r.kind));
            }
        }
        // its wear by use: from the floor under the bench, whatever the storey
        g.world.traverse(&mut |o: &engine::scene::Obj| {
            if !o.is_mesh() || !o.is_instanced() {
                return;
            }
            if !o.mats().iter().any(|m| m.r().color.get_hex() == 0x8f8f89) {
                return;
            }
            for i in 0..o.instance_count() {
                let w = o.use_wear_at(i);
                // (the handled wear is the floor's own use since X20, in its
                // band; the chips are furniture's)
                if w.chips != 1.0 || !(0.3..=1.0).contains(&w.handled) {
                    bad.push(format!("seed {seed} L{level}: a bench not furniture (handled {:.2} chips {:.2})", w.handled, w.chips));
                    return;
                }
            }
        });
        bad
    });
    let bad: Vec<String> = bad.into_iter().flatten().collect();
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A room's front stops a body (`level::building::cell_front_boxes`): it
/// cannot walk in through the wall either side of the doorway, and walks in
/// through the doorway (`ROOM_DOOR` wide) unhindered
#[test]
fn a_rooms_front_stops_a_body_beside_its_doorway() {
    let jobs: Vec<(u32, i32)> = (1..=8u32).flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let found: Vec<(usize, Vec<String>)> = chunks(jobs, fronts_of);
    let rooms: usize = found.iter().map(|f| f.0).sum();
    assert!(rooms >= 8, "rooms enough to try ({rooms})");
    let wrong: Vec<String> = found.into_iter().flat_map(|f| f.1).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A floor's rooms walked into from their walks, beside the doorway and
/// through it: how many, and where a body went through a wall or was stopped
/// in the doorway
fn fronts_of(seed: u32, level: i32) -> (usize, Vec<String>) {
    use game::base::config::PLAYER_R;
    use game::level::archgen::DIRS;
    use game::level::building::ROOM_DOOR;
    let g = floor(seed, level);
    let p = g.building.as_ref().unwrap();
    let cell = g.layout.as_ref().unwrap().cell;
    let mut wrong = vec![];
    for r in &p.rooms {
        let (x, z) = r.tile;
        let (dx, dz) = (DIRS[r.door][0] as f64, DIRS[r.door][1] as f64);
        // the front's face, and along it to the right seen from the walk
        let (fx, fz) = (g.wx(x) + dx * cell / 2.0, g.wz(z) + dz * cell / 2.0);
        let (rx, rz) = (-dz, dx);
        // from just out on the walk to the middle of the room, `along` the face
        let stopped = |along: f64| {
            (0..=52).any(|k| {
                let out = 0.6 - k as f64 * 0.05;
                g.circle_hits_wall(fx + dx * out + rx * along, fz + dz * out + rz * along, PLAYER_R)
            })
        };
        let tag = format!("seed {seed} L{level} room {x},{z}");
        // the wall either side: from the doorway's edge to the tile's
        let beside = ROOM_DOOR / 2.0 + (cell - ROOM_DOOR) / 4.0;
        for along in [-beside, beside] {
            if !stopped(along) {
                wrong.push(format!("{tag}: a body walks in through the front {along:+.1} m along it"));
            }
        }
        if stopped(0.0) {
            wrong.push(format!("{tag}: a body is stopped in the doorway"));
        }
    }
    (p.rooms.len(), wrong)
}

/// Two of the Building's small faults (`docs/plan/MILESTONES.md` 11) kept mended:
/// on a floor whose lamps stand on posts (the Stair Halls, the Works) no two
/// lamp heads stand in one place (a flight's foot lamp was put a hand's
/// breadth from the lamp over a cell's door beside it, two heads pushed into
/// the corner of the building); and a room off a walk, a recess with a
/// storey of building over it, has less of the place's light than the walk
/// before its doorway (it had the same, and read lit from nowhere)
#[test]
fn the_lamps_stand_apart_and_the_rooms_are_darker_than_their_walks() {
    let jobs: Vec<(u32, i32)> = (1..=8u32).flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let found: Vec<(usize, Vec<String>)> = chunks(jobs, lamps_and_rooms);
    let rooms: usize = found.iter().map(|f| f.0).sum();
    assert!(rooms >= 8, "rooms enough to try ({rooms})");
    let wrong: Vec<String> = found.into_iter().flat_map(|f| f.1).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn lamps_and_rooms(seed: u32, level: i32) -> (usize, Vec<String>) {
    use game::level::archgen::DIRS;
    use game::level::building::Style;
    let g = floor(seed, level);
    let p = g.building.as_ref().unwrap();
    let mut wrong = vec![];
    if p.style != Style::Well {
        for (i, a) in g.panels.iter().enumerate() {
            for b in &g.panels[i + 1..] {
                let d = ((a.wx - b.wx).dpowi(2) + (a.wz - b.wz).dpowi(2) + (a.y - b.y).dpowi(2)).sqrt();
                if d < 0.6 {
                    wrong.push(format!("seed {seed} L{level}: two lamps {d:.2} m apart at ({:.2}, {:.2}, {:.2})", a.wx, a.y, a.wz));
                }
            }
        }
    }
    let cell = g.layout.as_ref().unwrap().cell;
    for r in &p.rooms {
        let (x, z) = r.tile;
        let (dx, dz) = (DIRS[r.door][0] as f64, DIRS[r.door][1] as f64);
        let room = g.light_map_at(g.wx(x), g.wz(z));
        let walk = g.light_map_at(g.wx(x) + dx * cell, g.wz(z) + dz * cell);
        if room >= walk * 0.9 {
            wrong.push(format!("seed {seed} L{level} room {x},{z}: lit {room:.3}, its walk {walk:.3}"));
        }
    }
    (p.rooms.len(), wrong)
}

/// A cell's door lamp is hooded (I6, `docs/plan/MEGASTRUCTURE.md`): its
/// light goes out from the wall and down the walk. On every floor, each
/// cell's panel carries the way out of its door and no other lamp is
/// hooded. The pooled light that holds such a lamp is aimed a reach out
/// from the door, with the hood's cone. The wall behind and above the
/// fitting, which a light straight down with a 90° cone washed to
/// near-white, gets nothing at all. What the lamp lights is the door's
/// head and frame, the threshold and the walk: a cone that stopped short
/// of the door's head left the lamp lighting nothing a player could see
/// (I6's first blind review). The wall under the fitting, the doorway
/// left out, takes at its most no more than two and a half times the most
/// the walk takes (thirty times, before the hood), and less than half as
/// much on average; the door's head takes at least as much as the walk.
/// (The cone and the falloff are the shader's own, `shaders.metal`; the
/// Building's walks have no ceiling, so the wall is sampled from the floor
/// to six metres over the fitting.)
#[test]
fn a_door_lamps_light_goes_out_and_down_the_walk_onto_the_door_and_not_the_wall_above() {
    use game::base::config::EYE;
    use game::level::archgen::DIRS;
    use game::level::building::{CELL_DOOR, CELL_DOOR_H};
    use game::world::building::{HOOD_CONE, HOOD_PENUMBRA, HOOD_TILT};
    let jobs: Vec<(u32, i32)> = (1..=8u32).flat_map(|seed| (1..=3).map(move |level| (seed, level))).collect();
    let wrong: Vec<String> = chunks(jobs, |seed, level| {
        let g = floor(seed, level);
        let p = g.building.as_ref().unwrap();
        let mut wrong = vec![];
        for (i, c) in p.cells.iter().enumerate() {
            let want = Some((DIRS[c.door][0] as f64, DIRS[c.door][1] as f64));
            if g.panels[i].hood != want {
                wrong.push(format!("seed {seed} L{level} cell {i}: hood {:?}, the way out of its door {want:?}", g.panels[i].hood));
            }
        }
        for (i, pn) in g.panels.iter().enumerate().skip(p.cells.len()) {
            if pn.hood.is_some() {
                wrong.push(format!("seed {seed} L{level} lamp {i}: hooded, and it is no cell's"));
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    // the light itself, on a floor of each kind
    for (seed, level) in [(7, 1), (4242, 2), (77, 3)] {
        let mut g = floor(seed, level);
        let cells = g.building.as_ref().unwrap().cells.clone();
        let (mut tried, mut worst_above, mut most_under, mut most_mean, mut least_head, mut least_front, mut least_walk) =
            (0, 0.0f64, 0.0f64, 0.0f64, f64::MAX, f64::MAX, f64::MAX);
        for (i, c) in cells.iter().enumerate() {
            let (dx, dz) = (DIRS[c.door][0] as f64, DIRS[c.door][1] as f64);
            let pn = g.panels[i].clone();
            // a metre out from the door, on the walk
            let (sx, sz) = (pn.wx + dx, pn.wz + dz);
            g.player.pos = engine::math::Vec3::new(sx, g.floor_y_at(sx, sz) + EYE, sz);
            g.snap_pooled_lights();
            g.update_lights(1.0 / 60.0, 0.0);
            let Some(li) = g.pooled_panel.iter().position(|q| *q == Some(i)) else { continue };
            tried += 1;
            let l = g.pooled[li].clone();
            let (lp, tp) = (l.pos(), l.target().expect("a target").pos());
            let fy = g.floor_y_at(pn.wx, pn.wz);
            let out = (tp.x - lp.x) * dx + (tp.z - lp.z) * dz;
            assert!(out > 1.0 && tp.y < lp.y - 1.0, "seed {seed} L{level} cell {i}: aimed {out:.2} m out, {:.2} m down", lp.y - tp.y);
            // `Obj::light()` borrows the object; its values are copied out first
            let (angle, penumbra, decay, cutoff) = {
                let ld = l.light();
                (ld.angle, ld.penumbra, ld.decay, ld.distance)
            };
            assert!(
                (angle - HOOD_CONE).abs() < 1e-12 && penumbra == HOOD_PENUMBRA,
                "seed {seed} L{level} cell {i}: the hood's cone {angle} and penumbra {penumbra}"
            );
            let reach = (lp.y - fy) / HOOD_TILT.dtan();
            assert!((out - reach).abs() < 1e-9, "seed {seed} L{level} cell {i}: the axis lands {out:.3} m out, {reach:.3} by the tilt");
            // the shader's spot: `att` the cone, `dotNL` the facing, the falloff by distance
            let (ax, ay, az) = (tp.x - lp.x, tp.y - lp.y, tp.z - lp.z);
            let al = (ax * ax + ay * ay + az * az).sqrt();
            let (c0, c1) = (angle.dcos(), (angle * (1.0 - penumbra)).dcos());
            let irr = |(px, py, pz): (f64, f64, f64), (nx, ny, nz): (f64, f64, f64)| {
                let (vx, vy, vz) = (lp.x - px, lp.y - py, lp.z - pz);
                let d = (vx * vx + vy * vy + vz * vz).sqrt();
                // the spot's own direction is its position less its target (`render.rs`),
                // so the cosine is taken against the way back up the axis
                let t = ((-(vx * ax + vy * ay + vz * az) / (d * al) - c0) / (c1 - c0)).clamp(0.0, 1.0);
                let w = (1.0 - (d / cutoff).dpowi(4)).clamp(0.0, 1.0);
                (vx * nx + vy * ny + vz * nz).max(0.0) / d * t * t * (3.0 - 2.0 * t) / d.max(0.01).dpowf(decay) * w * w
            };
            // the walk in front of the door, along its middle from under the
            // lamp to the far side of the walk (3.85 m)
            let (mut walk_most, mut walk_sum) = (0.0f64, 0.0f64);
            for j in 0..=77 {
                let out_m = j as f64 * 0.05;
                let v = irr((pn.wx + dx * out_m, fy, pn.wz + dz * out_m), (0.0, 1.0, 0.0));
                walk_most = walk_most.max(v);
                walk_sum += v;
            }
            let walk_mean = walk_sum / 78.0;
            for out_m in [1.0, 2.0] {
                least_walk = least_walk.min(irr((pn.wx + dx * out_m, fy, pn.wz + dz * out_m), (0.0, 1.0, 0.0)) / walk_most);
            }
            // where the axis lands the cone is whole
            let on_axis = irr((tp.x, fy, tp.z), (0.0, 1.0, 0.0));
            let un_coned = (lp.y - fy) / al / al.dpowf(decay) * (1.0 - (al / cutoff).dpowi(4)).clamp(0.0, 1.0).dpowi(2);
            least_front = least_front.min(on_axis / un_coned);
            // the door's head: the frame round the top of the doorway, from
            // the wall's face to 0.12 m off it, about the opening's height
            let mut head = 0.0f64;
            for k in [0.0, 0.04, 0.08, 0.12] {
                for h in [CELL_DOOR_H - 0.1, CELL_DOOR_H, CELL_DOOR_H + 0.08] {
                    head = head.max(irr((pn.wx - dx * (0.15 - k), fy + h, pn.wz - dz * (0.15 - k)), (dx, 0.0, dz)));
                }
            }
            least_head = least_head.min(head / walk_most);
            // the wall it hangs on, 0.15 m behind the lamp: from the floor to
            // six metres over the fitting, two metres each way along it (the
            // doorway itself is no wall)
            let (mut under_most, mut under_sum, mut under_n) = (0.0f64, 0.0f64, 0usize);
            for k in -20..=20 {
                for j in -120..=49 {
                    let (side, h) = (k as f64 * 0.1, j as f64 * 0.05);
                    let at = (pn.wx - dx * 0.15 - dz * side, lp.y + h, pn.wz - dz * 0.15 + dx * side);
                    let v = irr(at, (dx, 0.0, dz));
                    if h > 0.0 {
                        worst_above = worst_above.max(v);
                    } else if side.abs() > CELL_DOOR / 2.0 || lp.y + h >= fy + CELL_DOOR_H {
                        under_most = under_most.max(v);
                        under_sum += v;
                        under_n += 1;
                    }
                }
            }
            most_under = most_under.max(under_most / walk_most);
            most_mean = most_mean.max(under_sum / under_n as f64 / walk_mean);
        }
        assert!(tried >= 6, "seed {seed} L{level}: {tried} door lamps held a pooled light");
        println!(
            "seed {seed} L{level}: {tried} door lamps; the wall above the fitting takes {worst_above:.6}; under it at most {most_under:.3} of the walk's most and {most_mean:.3} of its mean; the door's head at least {least_head:.3} of the walk's most; the axis's cone factor at least {least_front:.3}; the walk a metre and two out at least {least_walk:.3} of the walk's most"
        );
        assert!(worst_above <= 0.0, "seed {seed} L{level}: the wall behind and above a door lamp takes {worst_above:.6} of the light");
        assert!(most_under <= 2.5, "seed {seed} L{level}: the wall under a door lamp takes {most_under:.3} of the walk's most");
        assert!(most_mean < 0.5, "seed {seed} L{level}: the wall under a door lamp takes {most_mean:.3} of the walk's mean");
        assert!(least_head >= 1.0, "seed {seed} L{level}: a door's head takes {least_head:.3} of the walk's most");
        assert!(least_front > 1.0 - 1e-9, "seed {seed} L{level}: the axis of a door lamp's cone is at {least_front:.4} of its full light");
        assert!(least_walk > 0.4, "seed {seed} L{level}: the walk in front of a door takes {least_walk:.3} of the walk's most");
    }
}

/// I7: a door lamp's fitting. Its lens is the lamp's glass, its source shows
/// through the lens's face and under it, its hood is wholly outside the
/// cone its own light is thrown in (so no face of it burns a hand's breadth
/// from the source), and its guard is thin bars, none across the middle of
/// the source; on a floor, a cell's lamp draws its source from the mesh
/// after its lens's, at the same instance
#[test]
fn a_door_lamps_fitting_is_a_lens_a_source_a_hood_and_a_guard() {
    use engine::math::{Color, Mat4, Vec3};
    use game::level::archgen::DIRS;
    use game::level::building::Style;
    use game::world::building::{
        DOOR_LENS_TONE, DOOR_SOURCE_TONE, HOOD_CONE, HOOD_TILT, LAMP_SOURCE_DROP, LampFrame, door_lamp_parts, door_source_glow_at,
        door_source_glow_edge,
    };

    // a 9x9 grid over each face of the unit box under `m`
    fn skin(m: &Mat4) -> Vec<Vec3> {
        let mut out = vec![];
        let n = 8;
        for axis in 0..3 {
            for sign in [-0.5, 0.5] {
                for i in 0..=n {
                    for j in 0..=n {
                        let (a, b) = (-0.5 + i as f64 / n as f64, -0.5 + j as f64 / n as f64);
                        let (x, y, z) = match axis {
                            0 => (sign, a, b),
                            1 => (a, sign, b),
                            _ => (a, b, sign),
                        };
                        let mut p = Vec3::new(x, y, z);
                        p.apply_matrix4(m);
                        out.push(p);
                    }
                }
            }
        }
        out
    }

    let at = Vec3::new(3.0, 1.25, -7.0);
    let rim = HOOD_CONE.dcos();
    let mut lines = vec![];
    for style in [Style::Well, Style::Halls, Style::Works] {
        let (mut least_margin, mut hood_n, mut guard_n, mut most_out) = (f64::MAX, 0, 0, f64::MIN);
        for d in DIRS {
            let f = LampFrame { at, out: (d[0] as f64, d[1] as f64) };
            let (lens, source, hood, guard) = door_lamp_parts(style, &f);
            // in the lamp's own frame: `o` out from the wall, `y` up, `s` along it
            let frame = |m: &Mat4| {
                let (mut o0, mut o1, mut y0, mut y1, mut s0, mut s1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN, f64::MAX, f64::MIN);
                for p in skin(m) {
                    let (dx, dz) = (p.x - at.x, p.z - at.z);
                    let (o, s) = (dx * f.out.0 + dz * f.out.1, -dx * f.out.1 + dz * f.out.0);
                    o0 = o0.min(o);
                    o1 = o1.max(o);
                    y0 = y0.min(p.y - at.y);
                    y1 = y1.max(p.y - at.y);
                    s0 = s0.min(s);
                    s1 = s1.max(s);
                }
                (o0, o1, y0, y1, s0, s1)
            };
            // nothing goes into the wall the lamp hangs on, 0.15 m behind its point
            let mut wall = f64::MAX;
            for (name, m) in [("lens", &lens), ("source", &source)]
                .into_iter()
                .chain(hood.iter().map(|m| ("hood", m)))
                .chain(guard.iter().map(|m| ("guard", m)))
            {
                let b = frame(m);
                wall = wall.min(b.0);
                most_out = most_out.max(b.1);
                assert!(b.0 >= -0.15 - 1e-9, "{style:?} out {d:?}: the {name} goes {:.4} m into the wall", -b.0);
            }
            assert!(wall <= -0.15 + 0.016, "{style:?} out {d:?}: no plate on the wall (the nearest face is {:.4} m off it)", wall + 0.15);
            // the source shows through the lens's face and under it, and is
            // inside the lens everywhere else
            let (l, s) = (frame(&lens), frame(&source));
            let (proud, under) = (s.1 - l.1, l.2 - s.2);
            assert!((0.003..=0.006).contains(&proud), "{style:?} out {d:?}: the source is {proud:.4} m proud of the lens's face");
            assert!((0.003..=0.006).contains(&under), "{style:?} out {d:?}: the source is {under:.4} m under the lens");
            assert!(
                l.3 - s.3 >= 0.02 && s.0 - l.0 >= 0.019 && s.4 - l.4 >= 0.02 && l.5 - s.5 >= 0.02,
                "{style:?} out {d:?}: the source is not inside the lens (over {:.3}, behind {:.3}, beside {:.3} and {:.3})",
                l.3 - s.3,
                s.0 - l.0,
                s.4 - l.4,
                l.5 - s.5
            );
            // the pooled light is where the source is drawn
            assert!(
                s.0 < 0.0 && s.1 > 0.0 && s.2 < -LAMP_SOURCE_DROP && s.3 > -LAMP_SOURCE_DROP && s.4 < 0.0 && s.5 > 0.0,
                "{style:?} out {d:?}: the source is not drawn where the light is"
            );
            // every face of the hood is outside the cone its own light is thrown in
            let src = f.p(0.0, -LAMP_SOURCE_DROP, 0.0);
            // the lamp's own axis (`visuals::lighting`): HOOD_TILT below the horizontal, out from the wall
            let axis = Vec3::new(f.out.0 * HOOD_TILT.dcos(), -HOOD_TILT.dsin(), f.out.1 * HOOD_TILT.dcos());
            for m in &hood {
                for p in skin(m) {
                    let v = Vec3::new(p.x - src.x, p.y - src.y, p.z - src.z);
                    let c = v.dot(&axis) / v.length();
                    least_margin = least_margin.min(rim - c);
                    assert!(
                        c <= rim,
                        "{style:?} out {d:?}: a face of the hood is inside the lamp's own cone (cos {c:.4}, the rim's {rim:.4})"
                    );
                }
            }
            assert!(!hood.is_empty(), "{style:?} out {d:?}: no hood");
            // the guard is thin bars, none across the middle of the source
            let sy = (s.2 + s.3) / 2.0;
            for m in &guard {
                let g = frame(m);
                let mut dims = [g.1 - g.0, g.3 - g.2, g.5 - g.4];
                dims.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                assert!(dims[1] <= 0.02 + 1e-9, "{style:?} out {d:?}: a guard bar {dims:3?} is not thin");
                // (as the walk sees it: a bar over the source's middle, at any depth)
                let across = g.2 - 0.01 <= sy && sy <= g.3 + 0.01 && g.4 - 0.01 <= 0.0 && 0.0 <= g.5 + 0.01;
                assert!(!across, "{style:?} out {d:?}: a guard bar crosses the middle of the source");
            }
            assert!(!guard.is_empty(), "{style:?} out {d:?}: no guard");
            hood_n = hood_n.max(hood.len());
            guard_n = guard_n.max(guard.len());
        }
        let margin = ((rim - least_margin).dacos() - HOOD_CONE) * 180.0 / std::f64::consts::PI;
        lines.push(format!(
            "{style:?}: {hood_n} hood boxes and {guard_n} guard bars; the hood's nearest face is {margin:.1}° outside the rim of the cone; nothing further than {most_out:.3} m out from the wall"
        ));
    }
    for l in &lines {
        println!("{l}");
    }
    // the source falls off to the lens's own tone at its edges, so it shows
    // no step against the glass: a lit tube, not a white patch
    let (lens_c, source_c, edge) = (Color::hex(DOOR_LENS_TONE), Color::hex(DOOR_SOURCE_TONE), door_source_glow_edge());
    for (l, s, e) in [(lens_c.r, source_c.r, edge.r), (lens_c.g, source_c.g, edge.g), (lens_c.b, source_c.b, edge.b)] {
        assert!((s * e - l).abs() < 1e-12, "the source's edge is {e:.4} of its tone, not the lens's");
    }
    let core = door_source_glow_at(0.0);
    assert!(core.r == 1.0 && core.g == 1.0 && core.b == 1.0, "the source's core is not its own tone");
    let mut last = core;
    for i in 1..=10 {
        let c = door_source_glow_at(i as f64 / 10.0);
        assert!(c.r <= last.r && c.g <= last.g && c.b <= last.b, "the source's falloff rises at {i}/10");
        last = c;
    }
    let near = |a: f64, b: f64| (a - b).abs() < 1e-12;
    assert!(near(last.r, edge.r) && near(last.g, edge.g) && near(last.b, edge.b), "the source's falloff does not end on the lens's tone");
    // on a floor, a cell's lamp draws its lens and its source from the two
    // meshes made for them, at one instance, and the mesh a panel names is
    // the one that holds its instance: on a floor built after another too
    let same = |a: &Mat4, b: &Mat4| a.e.iter().zip(b.e.iter()).all(|(x, y)| (x - y).abs() < 1e-9);
    let wired = |g: &Game, seed: u32, level: i32| {
        let p = g.building.as_ref().unwrap();
        let cells = p.cells.len();
        assert_eq!(
            g.lamp_meshes.len(),
            2 + usize::from(g.panels.len() > cells),
            "seed {seed} L{level}: the lamp meshes of a floor of the Building"
        );
        for (i, c) in p.cells.iter().enumerate() {
            let pn = &g.panels[i];
            assert_eq!(pn.src, Some((pn.mesh + 1, pn.inst)), "seed {seed} L{level} cell {i}: its source's mesh and instance");
            assert!(pn.hood.is_some(), "seed {seed} L{level} cell {i}: hooded");
            let f = LampFrame { at: Vec3::new(pn.wx, pn.y, pn.wz), out: (DIRS[c.door][0] as f64, DIRS[c.door][1] as f64) };
            let (lens, source, _, _) = door_lamp_parts(p.style, &f);
            assert!(same(&g.lamp_meshes[pn.mesh].get_matrix_at(pn.inst), &lens), "seed {seed} L{level} cell {i}: the lens its panel names");
            assert!(
                same(&g.lamp_meshes[pn.mesh + 1].get_matrix_at(pn.inst), &source),
                "seed {seed} L{level} cell {i}: the source its panel names"
            );
        }
        for (i, pn) in g.panels.iter().enumerate().skip(cells) {
            assert_eq!(pn.src, None, "seed {seed} L{level} lamp {i}: a lamp on a post has no source of its own");
        }
        let first = &g.panels[0];
        let (lens, source) = (&g.lamp_meshes[first.mesh], &g.lamp_meshes[first.mesh + 1]);
        assert_eq!(
            (lens.instance_count(), source.instance_count()),
            (cells, cells),
            "seed {seed} L{level}: a lens and a source for every cell"
        );
        assert!(first.inst < cells, "seed {seed} L{level}: a cell's instance is its own");
    };
    for (seed, level) in [(4242, 1), (4242, 2), (77, 3)] {
        wired(&floor(seed, level), seed, level);
    }
    // the same floor again, and a floor after another, on one game
    let mut g = floor(4242, 1);
    g.init_level(1);
    wired(&g, 4242, 1);
    g.init_level(2);
    wired(&g, 4242, 2);
    // the lens and the source follow the lamp: switched off, both show what
    // an unlit lamp does
    use game::visuals::lighting::PANEL_OFF_TONE;
    let mut g = floor(4242, 1);
    let pn = g.panels[0].clone();
    g.panels[0].switched_off = true;
    g.panels[0].bright = 0.5;
    g.update_lights(1.0 / 60.0, 0.0);
    let want = PANEL_OFF_TONE * g.light_map_at(pn.wx, pn.wz);
    for mesh in [pn.mesh, pn.mesh + 1] {
        let c = g.lamp_meshes[mesh].get_color_at(pn.inst).expect("an instance colour");
        assert!(
            (c.r - want).abs() < 1e-9 && (c.g - want).abs() < 1e-9 && (c.b - want).abs() < 1e-9,
            "seed 4242 L1 cell 0: mesh {mesh} at {} shows ({:.3}, {:.3}, {:.3}), an unlit lamp {:.3}",
            pn.inst,
            c.r,
            c.g,
            c.b,
            want
        );
    }
}

/// The light map's shape (the floor under each place, its walls and
/// ceilings: `visuals::occlusion::LightShape`) is made once a level, and
/// kept while the fog passes the lamps, each lamp it covers or uncovers
/// rebuilding the map (code review 4: each rebuild had made the floors
/// anew). Kept, it is the level's own, and the map packed with it is the
/// map made from nothing, byte for byte, at every rebuild of the fog's
/// rise and fall, on the Well and the Works. The next floor (as large)
/// makes its own
#[test]
fn the_light_maps_shape_is_made_once_and_kept() {
    use game::world::assembly::Stage;
    for (seed, level) in [(4242, 1), (4242, 3), (7, 2)] {
        let mut g = floor(seed, level);
        let made = g.ll_shape.clone().expect("made with the level");
        let bytes = |g: &Game| g.ll_map.as_ref().expect("a light map").image().borrow().data.clone();
        let (lo, hi) = g.panels.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        let steps = 160;
        let ys = (0..=steps).chain((0..=steps).rev()).map(|k| lo - 1.0 + (hi - lo + 2.0) * k as f64 / steps as f64);
        let mut rebuilds = 0;
        for (i, y) in ys.enumerate() {
            g.assembly.stage = if i <= steps { Stage::Rising } else { Stage::Falling };
            g.assembly.y = y;
            g.update_fog_surface();
            if g.panels_off_sig() == g.light_map_off {
                continue;
            }
            g.build_light_map();
            rebuilds += 1;
            let kept = bytes(&g);
            g.ll_shape = None;
            g.build_light_map();
            assert_eq!(g.ll_shape.as_ref(), Some(&made), "seed {seed} L{level}: the shape made again, the fog at {y:.1} m");
            assert!(bytes(&g) == kept, "seed {seed} L{level}: the map packed with the kept shape, the fog at {y:.1} m");
        }
        assert!(rebuilds >= 10, "seed {seed} L{level}: the fog passed lamps enough ({rebuilds} rebuilds)");
        g.init_level(level % 3 + 1);
        let next = g.ll_shape.clone().expect("made with the next level");
        assert_ne!(next.key, made.key, "seed {seed} L{level}: the next floor's shape is not this one's");
        g.ll_shape = None;
        g.build_light_map();
        assert_eq!(g.ll_shape, Some(next), "seed {seed} L{}: its own shape", level % 3 + 1);
    }
}

/// The ballast's hum sits at the nearest lit lamp of your own storey
/// (`Game::hum_lamp`, code review 4b): wherever you stand on a floor of the
/// Building, the lamp it picks has its floor within half a storey of yours
/// when one is lit there, and is the nearest of those on the plan. By the
/// plan alone a lamp a storey above or below stood nearest at about a sixth
/// of the walks' tiles, and within the hum's full strength (5.6 m) at one
/// in twenty. On the rooms, every floor at 0, it is the plan's nearest
#[test]
fn the_hum_sits_at_a_lamp_of_your_storey() {
    use game::level::building::STOREY;
    let (mut tiles, mut by_plan_other) = (0, 0);
    for seed in [4242, 77, 1999, 7] {
        for level in [1, 2, 3, 5] {
            let g = floor(seed, level);
            let lit: Vec<usize> = (0..g.panels.len()).filter(|&i| g.panels[i].bright >= 0.3).collect();
            let plan = |i: usize, x: f64, z: f64| (g.panels[i].wx - x).dhypot(g.panels[i].wz - z);
            for tz in 0..g.h {
                for tx in 0..g.w {
                    let i = (tz * g.w + tx) as usize;
                    let walk = if g.ground.is_empty() { g.tiles[i] == 0 } else { g.ground[i].walkable() };
                    if !walk {
                        continue;
                    }
                    let (x, z) = (g.wx(tx), g.wz(tz));
                    let floor = g.floor_y_at(x, z);
                    let mine: Vec<usize> = lit
                        .iter()
                        .copied()
                        .filter(|&l| (g.floor_y_at(g.panels[l].wx, g.panels[l].wz) - floor).abs() < STOREY / 2.0)
                        .collect();
                    let Some((at, _)) = g.hum_lamp(x, z) else {
                        assert!(lit.is_empty(), "seed {seed} L{level} ({tx}, {tz}): no lamp hums, {} lit", lit.len());
                        continue;
                    };
                    tiles += 1;
                    let nearest = |of: &[usize]| of.iter().map(|&l| plan(l, x, z)).fold(f64::MAX, f64::min);
                    if level <= 3 && !mine.contains(&lit.iter().copied().min_by(|&a, &b| plan(a, x, z).total_cmp(&plan(b, x, z))).unwrap())
                    {
                        by_plan_other += 1;
                    }
                    if !mine.is_empty() {
                        assert!(
                            mine.contains(&at),
                            "seed {seed} L{level} ({tx}, {tz}) on {floor:.1} m: the hum at a lamp of another storey ({:.1} m)",
                            g.panels[at].y
                        );
                        assert!(
                            plan(at, x, z) <= nearest(&mine) + 1e-9,
                            "seed {seed} L{level} ({tx}, {tz}): the nearest of its storey's lamps"
                        );
                    }
                    if level > 3 {
                        assert!(
                            plan(at, x, z) <= nearest(&lit) + 1e-9,
                            "seed {seed} L{level} ({tx}, {tz}): on the rooms, the plan's nearest"
                        );
                    }
                }
            }
        }
    }
    println!("{tiles} tiles; by the plan alone, another storey's lamp at {by_plan_other} of the Building's");
    assert!(by_plan_other > 0, "the plan alone had picked another storey's lamp somewhere");
}

/// The dead ends that pay with the view (X22): on the Well, an end at the
/// parapet over the well itself — its tile's inward neighbour is the void —
/// holds nothing and is owed nothing (a cache or the view, never both owed);
/// every other end still holds something; the other places never pay with a
/// view. Deterministic, and over the seeds some Well floors have them.
#[test]
fn the_dead_ends_pay_with_a_view_or_a_thing() {
    use game::level::archgen::{DIRS, GROUND_VOID};
    let mut wells = 0;
    let mut views = 0;
    for seed in 1..=12u32 {
        for level in [1i32, 2, 3] {
            let (a, b) = (floor(seed, level), floor(seed, level));
            assert_eq!(a.view_ends, b.view_ends, "seed {seed} L{level}: the views drawn differently");
            if level != 1 {
                assert!(a.view_ends.is_empty(), "seed {seed} L{level}: the {level} place pays with a view");
                continue;
            }
            wells += 1;
            views += a.view_ends.len();
            let p = a.building.as_ref().unwrap();
            let (mx, mz) = (a.w / 2, a.h / 2);
            for &(tx, tz) in &a.view_ends {
                // at the parapet over the well: a void neighbour inward
                let inward = DIRS.iter().any(|&d| {
                    let n = (tx + d[0], tz + d[1]);
                    a.in_grid(n.0, n.1)
                        && a.ground[a.t_idx(n.0, n.1)].kind == GROUND_VOID
                        && (n.0 - mx).abs() + (n.1 - mz).abs() < (tx - mx).abs() + (tz - mz).abs()
                });
                assert!(inward, "seed {seed}: a view end at {tx},{tz} not over the well");
                // and nothing on it: no pickup, note or secret (a cache or
                // the view, never both)
                let thing_at = |x: f64, z: f64| a.tx(x) == tx && a.tz(z) == tz;
                let at = |g: &engine::scene::Obj| {
                    let p = g.position();
                    (p.x, p.z)
                };
                assert!(
                    !a.almonds.iter().any(|p| {
                        let (x, z) = at(&p.g);
                        thing_at(x, z)
                    }),
                    "seed {seed}: water on a view end"
                );
                assert!(
                    !a.battery_items.iter().any(|p| {
                        let (x, z) = at(&p.g);
                        thing_at(x, z)
                    }),
                    "seed {seed}: a battery on a view end"
                );
                assert!(
                    !a.lore_notes.iter().any(|n| {
                        let (x, z) = at(&n.g);
                        thing_at(x, z)
                    }),
                    "seed {seed}: a note on a view end"
                );
                assert!(!a.secrets.list.iter().any(|s| s.plan.tile == (tx, tz)), "seed {seed}: a secret on a view end");
                // the end is a dead end's platform
                assert!(
                    p.nodes.iter().any(|n| n.degree == 1 && (n.x..n.x + PLAT).contains(&tx) && (n.z..n.z + PLAT).contains(&tz)),
                    "seed {seed}: a view at {tx},{tz} on no dead end"
                );
            }
            // every other end holds something (the audit holds that; here:
            // the ends minus the views are the spots that were kept)
            let ends = p.nodes.iter().filter(|n| n.degree == 1).count();
            assert!(a.view_ends.len() <= ends, "seed {seed}: more views than ends");
        }
    }
    assert!(views > 0, "no Well floor paid with a view over 12 seeds ({wells} floors)");
}
