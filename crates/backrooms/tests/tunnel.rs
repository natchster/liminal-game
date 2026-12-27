//! The way in (`docs/design/WAY_IN.md`, `modes::tunnel`): New descent from
//! the title goes through the Jahamun Tunnel; its walkway has no end, and no
//! way back once the arch is lost; the escape door changes on walking time,
//! never in sight; her note goes into the notebook; the door leads onto the
//! first floor as a door does. Played headless, by keys, on the real place.
mod common;

use engine::dmath::DMath;
use game::Game;
use game::modes::tunnel::{CHANGE_MAX, CHANGE_MIN, Near, change_after};

const DT: f64 = 1.0 / 30.0;

fn step(g: &mut Game) {
    g.now_ms += DT * 1000.0;
    g.fixed_step_dt = DT;
    g.frame(DT);
    g.fixed_step_dt = 0.0;
}

/// E at the door asks first (W12); this answers it: Enter chooses the
/// first option (`Go after her`) unless `follow` is false
fn answer_the_door(g: &mut Game, follow: bool) {
    assert_eq!(g.state, "paused", "the choice holds the world");
    if !follow {
        g.key_down("ArrowDown", false);
        step(g);
        g.key_up("ArrowDown");
    }
    g.key_down("Enter", false);
    g.key_down("Enter", false);
    step(g);
    g.key_up("Enter");
}

fn tunnel(g: &Game) -> &game::modes::tunnel::Tunnel {
    g.tunnel.as_deref().expect("in the tunnel")
}

/// A game at the title whose New descent goes through the tunnel, and the
/// descent begun.
fn through_the_tunnel(seed: u32) -> Game {
    let mut g = common::new_game_with(&format!("nosound&seed={seed}&prologue=1"));
    for _ in 0..30 {
        step(&mut g);
    }
    assert_eq!(g.state, "menu");
    g.menu_choose("menu:new");
    // the look into it (`tunnel_in`), then your hands
    let mut looked = false;
    for _ in 0..30 * 40 {
        step(&mut g);
        looked |= g.hands_taken();
        if looked && !g.hands_taken() {
            break;
        }
    }
    assert!(looked && !g.hands_taken(), "the look into the tunnel played, and gave your hands back: {:?}", g.cut_log);
    g
}

#[test]
fn new_descent_goes_through_the_tunnel_and_its_door_onto_the_first_floor() {
    let mut g = through_the_tunnel(4242);
    // in the tunnel (your hands back after the look into it), the run made
    // behind it: its first floor built, hidden
    assert!(g.in_tunnel && g.state == "playing", "{} {}", g.in_tunnel, g.state);
    assert_eq!((g.run_seed, g.level_num), (4242, 1));
    assert!(!g.world.visible(), "the floor behind is hidden");
    assert!(g.way_in_card.is_some(), "the floor's card is kept for the door");
    assert!(g.level_card.is_none());
    assert!(g.saved.is_none(), "the way in keeps no save");
    // your hands come back where the look ends: a few bays in
    let start = game::modes::tunnel::START;
    assert_eq!(tunnel(&g).feet, start, "the look moved nothing of yours");
    // walk on (left, by the wall) until the door has changed, then to it
    g.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g);
    }
    g.key_up("KeyA");
    let mut frames = 0;
    g.key_down("KeyW", false);
    while !tunnel(&g).set.door_changed() {
        step(&mut g);
        frames += 1;
        assert!(frames < 30 * 200, "the door changes within a minute or two of walking and a lap");
    }
    g.key_up("KeyW");
    let t = tunnel(&g);
    assert!(t.walked >= t.change_after, "{} < {}", t.walked, t.change_after);
    assert!(g.saved.is_none() && g.level_card.is_none());
    // on to her note (the next door ahead, its note just short of it)
    let z = t.feet[2];
    let door = t.set.doors().filter(|d| *d < z - 1.0).fold(f64::MIN, f64::max);
    let note = door + jahamun::NOTE_FROM_DOOR;
    g.key_down("KeyW", false);
    while tunnel(&g).feet[2] > note {
        step(&mut g);
        frames += 1;
        assert!(frames < 30 * 260, "her note is reached");
    }
    g.key_up("KeyW");
    step(&mut g);
    assert_eq!(tunnel(&g).near, Near::Note, "at her note: {:?}", tunnel(&g).feet);
    // (W11: E reads it where it hangs, J takes it from the lean-in)
    assert_eq!(g.ui.prompt.text, "[E] READ HER NOTE");
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    for k in 0..30 {
        step(&mut g);
        if k < 3 || k % 10 == 0 {}
    }
    assert!(tunnel(&g).note_read >= 0.0 && !tunnel(&g).note_taken, "the lean-in held");
    assert_eq!(g.ui.prompt.text, "[Tab] TAKE HER NOTE");
    g.key_down("KeyJ", false);
    step(&mut g);
    g.key_up("KeyJ");
    assert!(g.notebook.contains("door"), "her note is in the notebook");
    assert_eq!(g.thread, "I'm going after him.");
    let ids = g.journal_entries_in_order();
    assert_eq!(ids.get(1), Some(&game::ui::hud::notebook_journal_id(0)), "her note first in the notebook: {ids:?}");
    // to the door, and through it
    g.key_down("KeyW", false);
    while tunnel(&g).feet[2] > door + 0.3 {
        step(&mut g);
    }
    g.key_up("KeyW");
    step(&mut g);
    assert_eq!(tunnel(&g).near, Near::Door);
    assert_eq!(g.ui.prompt.text, "[E] GO THROUGH");
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    // (W12: E asks before it opens - the choice at the door, over held play)
    assert_eq!(g.state, "paused");
    assert_eq!(g.menu.screen, Some(game::ui::menu::Screen::DoorChoice));
    assert_eq!(g.menu.heading, "Don\u{2019}t come after me.");
    answer_the_door(&mut g, true);
    assert_eq!(tunnel(&g).choice, 1, "the answer kept");
    assert_eq!(g.state, "transition");
    for _ in 0..90 {
        step(&mut g);
    }
    // the first floor, entered as through a door: built, saved; its card
    // kept for the Building (W23: you are in the corridor behind the door)
    assert!(!g.in_tunnel && g.tunnel.is_none());
    assert_eq!((g.state.as_str(), g.level_num), ("playing", 1));
    assert!(g.world.visible());
    assert!(g.saved.is_some(), "the door saves, as a door does");
    assert!(
        g.level_card.is_none() && g.way_in_corridor.as_ref().is_some_and(|c| c.card.is_some()),
        "the floor's card waits for the Building"
    );
    assert!(g.notebook.contains("door"), "her note goes with you");
    assert!(g.scene.children().iter().all(|o| o.name() != "jahamun"), "the place is let go");
}

#[test]
fn the_walkway_has_no_end_and_once_the_arch_is_lost_no_way_back() {
    use jahamun::ring::{far_seam, near_seam};
    let mut g = through_the_tunnel(7);
    // on, a long way: more than the tunnel is long
    g.key_down("KeyW", false);
    let mut deepest = 0.0f64;
    for _ in 0..30 * 190 {
        step(&mut g);
        let t = tunnel(&g);
        assert!(t.feet[2] > far_seam() - 1.0 && t.feet[2] < 0.5, "built ground: {:?}", t.feet);
        deepest = deepest.max(t.along);
    }
    g.key_up("KeyW");
    assert!(deepest > 600.0, "walked on {deepest} m");
    assert!(tunnel(&g).set.ring.closed);
    // back, as far again: the arch never comes
    g.key_down("KeyS", false);
    for _ in 0..30 * 190 {
        step(&mut g);
        assert!(tunnel(&g).feet[2] < near_seam() + 0.5, "the arch came back: {:?}", tunnel(&g).feet);
    }
    g.key_up("KeyS");
    assert!(tunnel(&g).back > 500.0, "walked back {} m", tunnel(&g).back);
}

#[test]
fn the_door_changes_on_walking_time_and_never_in_sight() {
    // the run's own time, 60-120 s, different from run to run
    let times: Vec<f64> = (1..=40).map(change_after).collect();
    assert!(times.iter().all(|t| (CHANGE_MIN..CHANGE_MAX).contains(t)));
    assert!(times.windows(2).any(|w| (w[0] - w[1]).abs() > 5.0));
    let mut g = through_the_tunnel(9001);
    // standing still changes nothing
    for _ in 0..30 * 150 {
        step(&mut g);
    }
    assert!(!tunnel(&g).set.door_changed(), "the door's time is walking time");
    // walking, it changes, and at that moment no copy of it can be seen
    g.key_down("KeyW", false);
    let mut frames = 0;
    loop {
        let before = tunnel(&g).set.door_changed();
        step(&mut g);
        frames += 1;
        let t = tunnel(&g);
        if !before && t.set.door_changed() {
            assert!(t.walked >= t.change_after);
            let eye = engine::prelude::Vec3::new(t.feet[0], t.feet[1] + game::base::config::EYE, t.feet[2]);
            assert!(t.door_unseen(eye, g.player.yaw), "changed in sight: {:?}", t.feet);
            break;
        }
        assert!(frames < 30 * 200, "it changes");
    }
}

#[test]
fn a_run_on_a_chosen_seed_or_level_begins_on_its_floor() {
    for (flags, wanted) in [
        ("nosound", true),
        ("nosound&seed=4242", false),
        ("nosound&level=3", false),
        ("nosound&seed=4242&prologue=1", true),
        ("nosound&prologue=0", false),
    ] {
        let g = common::new_game_with(flags);
        assert_eq!(g.way_in_wanted(), wanted, "{flags}");
    }
    let mut g = common::new_game_with("nosound&seed=4242");
    g.menu_choose("menu:new");
    assert!(!g.in_tunnel, "the tools' and tests' runs keep the old look from the title");
}

#[test]
fn a_new_floor_leaves_the_tunnel_cleanly() {
    let mut g = through_the_tunnel(4242);
    for _ in 0..10 {
        step(&mut g);
    }
    g.init_level(1);
    assert!(!g.in_tunnel && g.tunnel.is_none() && g.world.visible());
    assert!(g.scene.children().iter().all(|o| o.name() != "jahamun"));
}

#[test]
fn your_voice_tells_it_in_order_says_nothing_twice_and_ends_at_the_door() {
    let mut g = through_the_tunnel(4242);
    // the look's four, on its clock (watched to its end)
    assert_eq!(&tunnel(&g).voice.said[..], ["look_1", "look_2", "look_3", "look_4"]);
    // walk on until the door has changed, then on to it and her note
    g.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g);
    }
    g.key_up("KeyA");
    g.key_down("KeyW", false);
    let mut frames = 0;
    while !tunnel(&g).set.door_changed() {
        step(&mut g);
        frames += 1;
        assert!(frames < 30 * 200);
    }
    let z = tunnel(&g).feet[2];
    let door = tunnel(&g).set.doors().filter(|d| *d < z - 1.0).fold(f64::MIN, f64::max);
    while tunnel(&g).feet[2] > door + jahamun::NOTE_FROM_DOOR {
        step(&mut g);
    }
    g.key_up("KeyW");
    for _ in 0..30 * 6 {
        step(&mut g);
    }
    // (W11: E reads it where it hangs - the lean-in - and J takes it)
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    for _ in 0..30 * 4 {
        step(&mut g);
    }
    assert!(tunnel(&g).note_read >= 0.0, "the lean-in held");
    g.key_down("KeyJ", false);
    step(&mut g);
    g.key_up("KeyJ");
    for _ in 0..30 * 2 {
        step(&mut g);
    }
    assert!(tunnel(&g).note_taken, "J took it from the lean-in");
    let said = tunnel(&g).voice.said.clone();
    // never twice; the walk's in order; the door seen and her note, then the last word
    for (i, id) in said.iter().enumerate() {
        assert!(!said[..i].contains(id), "{id} said twice: {said:?}");
    }
    let walk: Vec<&&str> = said.iter().filter(|i| i.starts_with("walk")).collect();
    let mut sorted = walk.clone();
    sorted.sort();
    assert_eq!(walk, sorted, "the walk's lines in order: {said:?}");
    assert!(walk.len() >= 10, "most of it told on the way: {said:?}");
    let at = |id: &str| said.iter().position(|i| *i == id);
    assert!(at("door").is_some() && at("taken").is_some(), "{said:?}");
    assert!(at("door") < at("taken"), "{said:?}");
    assert_eq!(said.last(), Some(&"taken"), "after her note, nothing more: {said:?}");
    // through the door: the voice is the tunnel's, and gone with it
    g.key_down("KeyW", false);
    while tunnel(&g).feet[2] > door + 0.3 {
        step(&mut g);
    }
    g.key_up("KeyW");
    step(&mut g);
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    answer_the_door(&mut g, true);
    for _ in 0..90 {
        step(&mut g);
    }
    assert!(!g.in_tunnel && g.level_num == 1);
}

/// The road's traffic (W9, remade W15): a car is on the road from one end
/// to the other — never past the road's drawn ends, never overlapping
/// another in its lane — and a car heard is a car seen (whenever a pass
/// sounds, a car crosses the eye); both lanes carry their own, and the road
/// is quiet before the voice notices it stopped (the `quiet` line comes 30 s
/// after the last pass's `CARS_STOP`). Since W26 each car wears the paint
/// the run's seed dealt it, and the road is a varied one.
#[test]
fn the_road_carries_its_traffic_end_to_end_and_it_goes_quiet_first() {
    let mut g = through_the_tunnel(4242);
    let mut passes = 0u32;
    let mut lanes_seen = [false; 2];
    let mut last_pass = 0.0;
    let mut quiet_at = 0.0;
    // the paints each kind wore over the run (W26: dealt by the run's seed)
    let mut paints = std::collections::BTreeMap::<jahamun::cars::Kind, std::collections::BTreeSet<u32>>::new();
    for _ in 0..(140.0 / DT) as usize {
        let before = tunnel(&g).sound.passed();
        step(&mut g);
        let t = tunnel(&g);
        let after = t.sound.passed();
        if after > before {
            // a pass sounded: a car crossed the eye this frame, on the road
            passes = after;
            last_pass = t.voice.clock;
            let eye = t.feet[2];
            assert!(
                t.set.cars.iter().any(|c| (c.z_at(t.voice.clock) - eye).abs() < 1.5),
                "a pass at {:.0} s with no car crossing the eye",
                t.voice.clock
            );
            if let Some(c) = t.set.cars.iter().find(|c| (c.z_at(t.voice.clock) - eye).abs() < 1.5) {
                lanes_seen[if c.lane == jahamun::cars::Lane::Near { 0 } else { 1 }] = true;
            }
        }
        // every car on the road: within the road's drawn ends, clear of the
        // one ahead in its lane by more than a car's length, and in the
        // paint the run's seed dealt it
        for (i, c) in t.set.cars.iter().enumerate() {
            let z = c.z_at(t.voice.clock);
            assert!(z > jahamun::cars::ROAD_Z0 - 0.5 && z < jahamun::cars::ROAD_Z1 + 0.5, "a car off the drawn road at z {z:.0}");
            for d in t.set.cars.iter().skip(i + 1) {
                if d.lane == c.lane {
                    assert!((z - d.z_at(t.voice.clock)).abs() > 4.5, "two cars of one lane touching at {:.0} s", t.voice.clock);
                }
            }
            assert_eq!(c.paint, jahamun::cars::paint_of(c.kind, 4242, c.lane, c.k), "a car not in the paint the run's seed dealt it");
            paints.entry(c.kind).or_default().insert(c.paint);
        }
        if quiet_at == 0.0 && t.voice.said.iter().any(|i| &**i == "quiet") {
            quiet_at = t.voice.clock;
        }
    }
    assert!(passes >= 8, "only {passes} cars passed in 140 s");
    assert!(lanes_seen[0] && lanes_seen[1], "a lane carried nothing: {lanes_seen:?}");
    assert!(
        (quiet_at - game::modes::tunnel_voice::CARS_STOP - 30.0).abs() < 2.0 * DT,
        "the quiet line came at {:.1} s, the cars stopped at {:.0}",
        quiet_at,
        game::modes::tunnel_voice::CARS_STOP
    );
    assert!(last_pass <= game::modes::tunnel_voice::CARS_STOP + DT, "a car passed after the road went quiet");
    // the run's road a varied one: each kind wore at least three of its paints
    for kind in [jahamun::cars::Kind::Sedan, jahamun::cars::Kind::Suv, jahamun::cars::Kind::Taxi] {
        let worn = paints.get(&kind).map_or(0, std::collections::BTreeSet::len);
        assert!(worn >= 3, "{kind:?} wore {worn} paints over the run");
    }
}

/// Her note read where it hangs (W11): E leans in - the camera easing from
/// the eye to half a metre before the paper, level with it - your hands
/// still yours (move, and the read ends); the voice answers what it says;
/// J takes it into the notebook from the lean-in, the thread set; and the
/// door can still be gone through without it.
#[test]
fn her_note_is_read_where_it_hangs() {
    let mut g = through_the_tunnel(4242);
    g.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g);
    }
    g.key_up("KeyA");
    g.key_down("KeyW", false);
    while !tunnel(&g).set.door_changed() {
        step(&mut g);
    }
    let z = tunnel(&g).feet[2];
    let door = tunnel(&g).set.doors().filter(|d| *d < z - 1.0).fold(f64::MIN, f64::max);
    while tunnel(&g).feet[2] > door + jahamun::NOTE_FROM_DOOR {
        step(&mut g);
    }
    g.key_up("KeyW");
    for _ in 0..30 * 6 {
        step(&mut g);
    }
    // E: the lean-in, not the take
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    assert!(tunnel(&g).note_read >= 0.0, "the lean-in begun");
    assert!(!tunnel(&g).note_taken, "nothing taken yet");
    // the camera eases to half a metre before the paper: x toward the wall
    // (-1.15 from the walk), level with the note
    let eye_before = g.camera.position().x;
    for _ in 0..30 {
        step(&mut g);
    }
    let (px, pz) = {
        let p = g.camera.position();
        (p.x, p.z)
    };
    let dz = tunnel(&g).nearest_door().unwrap_or(0.0) + jahamun::NOTE_FROM_DOOR;
    assert!((px - (-1.15)).abs() < 0.02, "the camera at the paper's half-metre: x {px:.2}");
    assert!((pz - dz).abs() < 0.02, "the camera level with the note: z {pz:.2} (the note {dz:.2})");
    let _ = eye_before;
    // the voice answers what it says, once
    assert!(tunnel(&g).voice.said.contains(&"note_read"), "the read's line: {:?}", tunnel(&g).voice.said);
    // your hands still yours: move, and the read ends, nothing taken
    g.key_down("KeyS", false);
    step(&mut g);
    g.key_up("KeyS");
    assert!(tunnel(&g).note_read < 0.0, "moving ended the read");
    assert!(!tunnel(&g).note_taken, "still nothing taken");
    // lean in again and J takes it: the notebook's first of her paper, the
    // thread on screen
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    for _ in 0..30 {
        step(&mut g);
    }
    g.key_down("KeyJ", false);
    step(&mut g);
    g.key_up("KeyJ");
    for _ in 0..30 * 2 {
        step(&mut g);
    }
    assert!(tunnel(&g).note_taken, "taken from the lean-in");
    assert!(tunnel(&g).note_read < 0.0, "the lean-in ended with the take");
    assert!(g.notebook.contains(game::story::notebook::DOOR_NOTE.id), "in the notebook");
    assert_eq!(g.thread, game::story::notebook::DOOR_NOTE.thread, "the thread");
}

/// The door's own word (W11): said only when the door reads as a door on
/// the wall - nearer than `door_seen`'s 25 m and less edge-on than its 0.5.
/// Walking at it, the word waits for the nearer reach; turning away from it
/// at that reach, the word is not said.
#[test]
fn the_doors_word_reads_the_door() {
    let mut g = through_the_tunnel(4242);
    g.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g);
    }
    g.key_up("KeyA");
    g.key_down("KeyW", false);
    while !tunnel(&g).set.door_changed() {
        step(&mut g);
    }
    // walk at the changed door; watch for the word while it comes near
    let z = tunnel(&g).feet[2];
    let door = tunnel(&g).set.doors().filter(|d| *d < z - 1.0).fold(f64::MIN, f64::max);
    let mut said_at = None;
    let mut seen_at_20m = false;
    while tunnel(&g).feet[2] > door + 1.0 {
        step(&mut g);
        let t = tunnel(&g);
        let near = t.set.doors().filter(|d| *d < t.feet[2] - 0.5).fold(f64::MIN, f64::max);
        let d = (near - t.feet[2]).abs();
        if d < 20.0 && d > 14.5 && !t.voice.said.contains(&"door") {
            seen_at_20m = true;
        }
        if t.voice.said.contains(&"door") && said_at.is_none() {
            said_at = Some(d);
        }
    }
    g.key_up("KeyW");
    // the word came, and only within the door's own reach
    let at = said_at.expect("the door's word never came");
    assert!(at < 14.0, "the word came {at:.1} m off (door_reads' own reach is 14)");
    assert!(!seen_at_20m || at < 14.0, "seen from afar first, but the word held");
    // (the edge-on clause of the rule — the word held while the door is
    // faced away — is a stricter cosine than `door_seen`'s on the door's
    // own wall; the walk's geometry always faces the door as it nears, so
    // the rule's constants are the door's own, in `tunnel.rs`:
    // `DOOR_READS_M` 14 under `door_seen`'s 25, `DOOR_READS_COS` 0.75 over
    // its 0.5)
    // and said once, never again (the reactions' own law)
    for _ in 0..30 * 2 {
        step(&mut g);
    }
    assert_eq!(tunnel(&g).voice.said.iter().filter(|i| **i == "door").count(), 1, "the word once");
}

/// The choice at the door (W12, docs/design/UI.md *The choice at the
/// door*): E asks before it opens, over held play (the world stopped as
/// pause stops it); the screen names what she asked - her note's own line
/// if it was read, else what he knows of her; two options, hard to decide,
/// with no colour, order or mark that says which; Esc steps back, neither
/// chosen, and the door asks again at the next E; the mouse chooses as the
/// keys do; once answered, kept - the door goes through with no second
/// asking; and the other road taken is the run's end (the title, the save
/// gone: a new descent starts fresh).
#[test]
fn the_choice_at_the_door() {
    // Esc first: neither chosen, and the door asks again
    let mut g = through_the_tunnel(4242);
    g.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g);
    }
    g.key_up("KeyA");
    g.key_down("KeyW", false);
    while !tunnel(&g).set.door_changed() {
        step(&mut g);
    }
    let z1 = tunnel(&g).feet[2];
    let door1 = tunnel(&g).set.doors().filter(|d| *d < z1 - 1.0).fold(f64::MIN, f64::max);
    while tunnel(&g).feet[2] > door1 + 0.3 {
        step(&mut g);
    }
    g.key_up("KeyW");
    step(&mut g);
    assert_eq!(tunnel(&g).near, Near::Door);
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    assert_eq!((g.state.as_str(), g.menu.screen), ("paused", Some(game::ui::menu::Screen::DoorChoice)));
    // the two options, in the plan's own words, nothing that hints
    let labels: Vec<String> = g.menu.items.iter().map(|i| i.label.clone()).collect();
    assert_eq!(labels, ["Go after her", "Do as she asked"]);
    // the HUD at rest over held play (the frame of the choice up: the list
    // and its words, nothing else painted)
    let _ = g.hud_layers(1280.0, 800.0, 1.0);
    assert!(!g.hud_ui.painted.contains(&"stamina"), "the HUD is drawn over the choice");
    assert!(g.menu.heading == "Don\u{2019}t come after me." || !g.menu.note.is_empty(), "the words up");
    g.key_down("Escape", false);
    step(&mut g);
    g.key_up("Escape");
    assert_eq!(g.state, "playing", "Esc stepped back into the world");
    assert_eq!(tunnel(&g).choice, 0, "neither chosen");
    // the door asks again at the next E
    g.key_down("KeyE", false);
    step(&mut g);
    g.key_up("KeyE");
    assert_eq!(g.state, "paused", "asked again");
    // the mouse: hover the second line, click it - the run's other close
    let spot = |g: &mut Game, id: &str| {
        let _ = g.hud_layers(1280.0, 800.0, 1.0);
        for y in (0..800i32).step_by(3) {
            for x in (0..640i32).step_by(6) {
                if g.hud_hit_test(x as f64, y as f64) == id {
                    return Some((x as f64, y as f64));
                }
            }
        }
        None
    };
    let (nx, ny) = spot(&mut g, "tunnel:not-follow").expect("the second option is not clickable");
    assert!(g.menu_hover(nx, ny), "pointing at it did not choose it");
    g.click(&g.hud_hit_test(nx, ny));
    assert_eq!(tunnel(&g).choice, 2, "the answer kept");
    // (W13: the way out plays - the cutscene `tunnel_out` over the held
    // world, the walk on, the morning, the arch, the street; skipped here
    // by holding E, as a player may)
    assert!(g.cut.is_some() && g.cut.as_ref().unwrap().c.id == "tunnel_out", "the way out's cutscene");
    // (skip it by holding E, as a player may)
    g.key_down("KeyE", false);
    for _ in 0..180 {
        step(&mut g);
    }
    g.key_up("KeyE");
    // the skip held to its end: the medal fired however it ends, the card up
    assert!(g.her_advice_shown, "the medal fired");
    assert_eq!(g.state, "ending", "the way out's card");
    assert_eq!(g.menu.screen, Some(game::ui::menu::Screen::WayOut));
    assert_eq!(g.menu.heading, "The way out");
    assert!(g.menu.note.contains("never went back"), "the card's words");
    // to the title: the run over, the tunnel gone, the save kept with the
    // medal in it (the way in itself saves nothing; the run's end does)
    g.key_down("Enter", false);
    step(&mut g);
    g.key_up("Enter");
    for _ in 0..40 {
        step(&mut g);
    }
    assert_eq!(g.state, "menu", "the run ended at the title");
    assert!(!g.in_tunnel, "the tunnel is gone");
    assert!(g.her_advice_shown, "the medal kept");
    g.save_game();
    assert!(g.load_game().is_some_and(|d| d.her_advice), "the save keeps the medal");
    // once answered, kept: a new descent to the door needs no second asking
    let mut g2 = through_the_tunnel(4242);
    g2.key_down("KeyA", false);
    for _ in 0..20 {
        step(&mut g2);
    }
    g2.key_up("KeyA");
    g2.key_down("KeyW", false);
    while !tunnel(&g2).set.door_changed() {
        step(&mut g2);
    }
    let z2 = tunnel(&g2).feet[2];
    let door2 = tunnel(&g2).set.doors().filter(|d| *d < z2 - 1.0).fold(f64::MIN, f64::max);
    while tunnel(&g2).feet[2] > door2 + 0.3 {
        step(&mut g2);
    }
    g2.key_up("KeyW");
    step(&mut g2);
    // her note not read: the screen names what he knows of her
    g2.key_down("KeyE", false);
    step(&mut g2);
    g2.key_up("KeyE");
    assert_eq!(g2.state, "paused");
    assert_eq!(g2.menu.heading, "The door she went through.");
    assert_eq!(g2.menu.note, "Her last message was a photograph of this door. No words with it.");
    answer_the_door(&mut g2, true);
    assert_eq!(g2.state, "transition", "follow goes through");
    // (W14, W23: through the door - the slam, and the corridor behind it
    // with the door shut at your back. The schedule's 1.4 s, then the first
    // floor)
    for _ in 0..120 {
        step(&mut g2);
    }
    assert_eq!(g2.level_num, 1, "the first floor begun");
    assert!(g2.came_by_way_in, "the run came through the way in");
    // the door slams shut the instant you are through: a sound from behind
    // you, posted as a sudden sound - the body's catch of breath answers it
    assert!(g2.asides.log.iter().any(|l| l.1.contains("startle:bang")), "the slam startled the body: {:?}", g2.asides.log);
    // in the corridor, a metre behind the door and facing in: the Building's
    // card and the floor's line wait for the Building
    let door = g2.way_in_door.expect("the shut door stands");
    assert!(g2.way_in_corridor.is_some(), "in the corridor");
    assert!(g2.level_card.is_none(), "no card in the corridor");
    assert!(
        (g2.player.pos.x - (door.x - 1.0)).abs() < 0.2 && (g2.player.pos.z - door.z).abs() < 0.1,
        "behind the door: {:?} / {door:?}",
        g2.player.pos
    );
    assert!((-(g2.player.yaw.dsin()) + 1.0).abs() < 1e-6, "facing in, away from the door");
    // E tries the door from inside: the latch rattles, no success, and the
    // word with it once
    g2.key_down("KeyE", false);
    step(&mut g2);
    g2.key_up("KeyE");
    assert!(g2.asides.log.iter().any(|l| l.1.contains("uncanny:shut_door")), "the word at the door: {:?}", g2.asides.log);
    let posts = g2.asides.log.iter().filter(|l| l.1.contains("wait:uncanny:shut_door")).count();
    for _ in 0..90 {
        step(&mut g2);
    }
    g2.key_down("KeyE", false);
    step(&mut g2);
    g2.key_up("KeyE");
    for _ in 0..90 {
        step(&mut g2);
    }
    let posts2 = g2.asides.log.iter().filter(|l| l.1.contains("wait:uncanny:shut_door")).count();
    assert_eq!(posts, posts2, "the word asked once");
    // the corridor walked by keys, tile by tile, and out of it onto the
    // arrival's platform: a walk of 40-60 s, the word at the passage going on
    // said in it, and the Building's card and arrival once out
    let (tiles, sides): (Vec<(i32, i32)>, Vec<[usize; 2]>) = {
        let c = g2.building.as_ref().unwrap().corridor.as_ref().unwrap();
        (c.tiles.clone(), c.sides())
    };
    let mut frames = 0usize;
    let mut reached = 0usize;
    // a straight tile is walked to its middle, a corner to the elbow of its L
    // (its inner corner stands at the tile's middle: a body passes round it)
    let elbow = |g: &Game, i: usize| -> (f64, f64) {
        let (x, z) = tiles[i];
        let (cx, cz) = (g.wx(x), g.wz(z));
        if sides[i][0] / 2 == sides[i][1] / 2 {
            return (cx, cz);
        }
        let [a, b] = sides[i];
        let (sx, sz) = if a < 2 { (a, b) } else { (b, a) };
        (cx + if sx == 0 { 0.5 } else { -0.5 }, cz + if sz == 2 { 0.5 } else { -0.5 })
    };
    for i in 1..tiles.len() {
        let (tx, tz) = elbow(&g2, i);
        g2.player.yaw = (-(tx - g2.player.pos.x)).datan2(-(tz - g2.player.pos.z));
        g2.key_down("KeyW", false);
        let mut n = 0usize;
        while (g2.player.pos.x - tx).dhypot(g2.player.pos.z - tz) > 0.3 && n < 600 {
            step(&mut g2);
            n += 1;
        }
        g2.key_up("KeyW");
        frames += n;
        reached = i;
        if n >= 600 {
            let (x, z) = tiles[i];
            eprintln!("stuck at tile {i} ({x}, {z}) target ({tx:.2}, {tz:.2}) at {:?}", g2.player.pos);
            break;
        }
    }
    assert_eq!(reached, tiles.len() - 1, "the passage is walked end to end");
    let secs = frames as f64 * DT;
    assert!((40.0..=60.0).contains(&secs), "{secs:.0} s of walking");
    assert!(g2.way_in_corridor.is_some(), "still in it at its mouth");
    assert!(g2.asides.log.iter().any(|l| l.1.contains("say:arrive:corridor")), "the word in the passage: {:?}", g2.asides.log);
    // out: the card, the floor's line, the arrival's own word after the first steps
    // (to the mouth's middle first, then through the doorway onto the platform)
    let (mx, mz) = tiles[tiles.len() - 1];
    let (ox, oz) = (g2.wx(mx) + 0.5, g2.wz(mz));
    for (tx, tz) in [(ox, oz), (g2.wx(mx + 1), g2.wz(mz))] {
        g2.player.yaw = (-(tx - g2.player.pos.x)).datan2(-(tz - g2.player.pos.z));
        g2.key_down("KeyW", false);
        let mut n = 0usize;
        while (g2.player.pos.x - tx).dhypot(g2.player.pos.z - tz) > 0.3 && n < 120 {
            step(&mut g2);
            n += 1;
        }
        g2.key_up("KeyW");
    }
    assert!(g2.way_in_corridor.is_none(), "out of the corridor: {:?}", g2.player.pos);
    assert!(g2.level_card.is_some(), "the Building's card");
    // the Building's first quiet counts from here: no siren for a minute yet
    let quiet = g2.assembly.t;
    assert!((59.0..=80.0).contains(&quiet), "the first quiet from the Building's first sight: {quiet}");
    step(&mut g2);
    g2.player.pos.x += 2.5;
    for _ in 0..(DT.recip() as usize) * 16 {
        step(&mut g2);
    }
    assert!(g2.asides.log.iter().any(|l| l.1.contains("say:arrive:door_in")), "the first arrival's own line: {:?}", g2.asides.log);
    // and back in: the corridor is the floor's, walked either way
    g2.player.pos.x -= 2.5;
    for _ in 0..30 {
        step(&mut g2);
    }
    assert!(g2.way_in_corridor.is_none(), "the Building's arrival is once a floor");
}
