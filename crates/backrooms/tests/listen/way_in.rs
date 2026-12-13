//! The way in's voice, rendered for a person (W10, `docs/plan/WAY_IN.md`):
//! the whole arc said in its order - the remembering, the worry rising, the
//! panic at the door - over the tunnel's own sound, a wav under
//! `target/listen/` marked at each line. No test of the audio itself (it is
//! for a person); the gate is that the arc's lines all come, in order, with
//! the panic at the end.

use super::SR;
use engine::audio::AudioContext;
use game::Game;

const DT: f64 = 1.0 / 30.0;

/// The tunnel entered, walked to her note and through the door: the pcm of
/// it, and when each line came
fn run(seed: u32) -> (Vec<f32>, Vec<(f64, String)>) {
    let mut g = Game::new_bare();
    placers::register_all(&mut g.placers);
    g.launch_flags = format!("seed={seed}&prologue=1");
    let ac = AudioContext::new_offline(SR);
    g.audio_init_with(ac.clone());
    g.boot();
    let mut pcm = vec![];
    let mut said: Vec<(f64, String)> = vec![];
    let mut t = 0.0;
    let step = |g: &mut Game, ac: &AudioContext, pcm: &mut Vec<f32>, t: &mut f64| {
        g.now_ms += DT * 1000.0;
        g.fixed_step_dt = DT;
        g.frame(DT);
        g.fixed_step_dt = 0.0;
        pcm.extend(ac.render_offline((SR / 30.0) as usize));
        *t += DT;
    };
    for _ in 0..30 {
        step(&mut g, &ac, &mut pcm, &mut t);
    }
    g.menu_choose("menu:new");
    let hear = |g: &mut Game, ac: &AudioContext, pcm: &mut Vec<f32>, t: &mut f64, said: &mut Vec<(f64, String)>| {
        let before = g.tunnel.as_ref().map(|tr| tr.voice.said.len()).unwrap_or(0);
        step(g, ac, pcm, t);
        if g.tunnel.as_ref().is_some_and(|tr| tr.voice.said.len() > before) {
            said.push((*t, g.tunnel.as_ref().and_then(|tr| tr.voice.said.last().copied()).unwrap_or_default().to_string()));
        }
    };
    // (the walkway's dead bars cross a lane: when the way is blocked, step
    // to the other side and walk on)
    let walk_until =
        |g: &mut Game, ac: &AudioContext, pcm: &mut Vec<f32>, t: &mut f64, said: &mut Vec<(f64, String)>, done: &dyn Fn(&Game) -> bool| {
            g.key_down("KeyW", false);
            let mut frames = 0;
            let mut last_z = f64::MAX;
            let mut stuck = 0;
            let mut side = "KeyD";
            while !done(g) {
                let z = g.tunnel.as_ref().map(|tr| tr.feet[2]).unwrap_or(f64::MIN);
                hear(g, ac, pcm, t, said);
                frames += 1;
                let now_z = g.tunnel.as_ref().map(|tr| tr.feet[2]).unwrap_or(f64::MIN);
                stuck = if (now_z - last_z).abs() < 1e-6 { stuck + 1 } else { 0 };
                last_z = z;
                if stuck > 90 {
                    g.key_down(side, false);
                    for _ in 0..50 {
                        hear(g, ac, pcm, t, said);
                    }
                    g.key_up(side);
                    side = if side == "KeyD" { "KeyA" } else { "KeyD" };
                    stuck = 0;
                }
                assert!(frames < (900.0 / DT) as usize, "the walk never ended");
            }
            g.key_up("KeyW");
        };
    // the look into it, then your hands given back - the cutscenes done
    // before the walk (the keys do nothing while the hands are taken)
    let mut looked = false;
    for _ in 0..30 * 90 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
        looked |= g.hands_taken();
        if looked && !g.hands_taken() {
            break;
        }
    }
    // left a little, by the wall (not hard against the wall - the dead bar
    // crosses the left lane)
    g.key_down("KeyA", false);
    for _ in 0..20 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    g.key_up("KeyA");
    // the first door, while it is still locked: try it (the voice's `No.
    // It's locked.` comes of it), then walk on
    walk_until(&mut g, &ac, &mut pcm, &mut t, &mut said, &|g| {
        g.tunnel.as_ref().is_some_and(|tr| tr.near == game::modes::tunnel::Near::Door && !tr.set.door_changed())
    });
    g.key_down("KeyE", false);
    hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    g.key_up("KeyE");
    for _ in 0..2 * 30 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    // on until the door has changed, then to her note and through the door
    // (by the game's own near states: the tunnel recycles around the
    // player, and a target held in the player's frame would move with it)
    walk_until(&mut g, &ac, &mut pcm, &mut t, &mut said, &|g| g.tunnel.as_ref().is_some_and(|tr| tr.set.door_changed()));
    walk_until(&mut g, &ac, &mut pcm, &mut t, &mut said, &|g| {
        g.tunnel.as_ref().is_some_and(|tr| tr.near == game::modes::tunnel::Near::Note)
    });
    for _ in 0..6 * 60 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    g.key_down("KeyE", false);
    hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    g.key_up("KeyE");
    for _ in 0..4 * 60 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    // (W11: J takes it from the lean-in)
    g.key_down("KeyJ", false);
    hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    g.key_up("KeyJ");
    for _ in 0..2 * 60 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    walk_until(&mut g, &ac, &mut pcm, &mut t, &mut said, &|g| {
        g.tunnel.as_ref().is_some_and(|tr| tr.near == game::modes::tunnel::Near::Door)
    });
    g.key_down("KeyE", false);
    hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    g.key_up("KeyE");
    for _ in 0..90 {
        hear(&mut g, &ac, &mut pcm, &mut t, &mut said);
    }
    (pcm, said)
}

#[test]
fn the_way_ins_voice_renders() {
    let (pcm, said) = run(4242);
    let secs = pcm.len() as f64 / (SR * 2.0);
    let ids: Vec<&str> = said.iter().map(|s| s.1.as_str()).collect();
    println!("the way in rendered: {secs:.0} s, {} lines: {ids:?}", ids.len());
    for (id, label) in [("look_1", "the remembering"), ("walk_08", "the worry"), ("locked", "the panic"), ("taken", "the last")] {
        assert!(ids.contains(&id), "the arc's {label} line ({id}) never came: {ids:?}");
    }
    // the arc's own order: the remembering first, the locked door's dread
    // (the first door, early in the walk) before the door is seen again,
    // her note and the last word at the end
    let at = |id: &str| ids.iter().position(|s| *s == id).unwrap_or(usize::MAX);
    assert!(at("look_1") < at("locked"), "the remembering before the locked door: {ids:?}");
    assert!(at("locked") < at("door") && at("door") < at("note") && at("note") < at("taken"), "the door, her note, the last word: {ids:?}");
    assert_eq!(ids.last(), Some(&"taken"), "after her note, nothing more: {ids:?}");
    assert!(secs > 120.0, "the walk ran only {secs:.0} s");
    super::save("way_in_voice_4242", &pcm, &said.iter().map(|s| s.0).collect::<Vec<_>>());
}
