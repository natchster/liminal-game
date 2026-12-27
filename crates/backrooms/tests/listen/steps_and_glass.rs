//! A step on each floor's surface and the one behind the glass heard as
//! glass: two sounds measured against a room's own bed (the director's
//! drone, the ambience's events and the lamps' flicker held out of it)
//! over three streams, for their noise starts where the native stream
//! stands. The shared helpers are the parent module's
//! (`tests/listen/main.rs`).
use super::*;

#[test]
fn steps_sound_their_floor() {
    let mut peaks = vec![];
    let mut rings = vec![];
    for surf in ["concrete", "grating", "carpet", "tile"] {
        // (three streams: a step's noise starts where the native stream stands,
        // so its peak over the bed moves a little with it; the best of three)
        let mut ratios = vec![];
        let mut rings_of = vec![];
        for seed in [0x57E9u64, 0x57EA, 0x57EB] {
            seed_native(seed);
            let mut r = start(4242, 7);
            // (quiet first, the bed alone: the room's, with the director's drone,
            // the ambience's events and the flicker held out)
            let steady = |g: &mut Game| {
                hold_creatures(g);
                hold_director(g);
                quiet_ambience(g);
                steady_lamps(g);
            };
            play(&mut r, 1.0, steady);
            let from = r.pcm.len() / 2;
            let mut k = 0;
            play(&mut r, 4.0, |g| {
                steady(g);
                k += 1;
                if k % 30 == 0
                    && let Some(s) = g.soundscape()
                {
                    s.footstep(surf, 0.62, None);
                }
            });
            // (at each step: the windows it falls in, the median over the steps,
            // so an event of the bed's own is not taken for one)
            let at_steps = |w: &[f64]| -> f64 {
                let mut v: Vec<f64> = (1..=7)
                    .map(|i| {
                        let k = (i as f64 * 0.5 / 0.05).round() as usize;
                        w[k.saturating_sub(1)..(k + 2).min(w.len())].iter().copied().fold(0.0, f64::max)
                    })
                    .collect();
                v.sort_by(|a, b| a.total_cmp(b));
                v[v.len() / 2]
            };
            let bed = median(&windows(&r.pcm[..from * 2]));
            let peak = at_steps(&windows(&r.pcm[from * 2..]));
            let ring =
                at_steps(&windows_band(&r.pcm[from * 2..], 1000.0, 3000.0)) / median(&windows_band(&r.pcm[..from * 2], 1000.0, 3000.0));
            println!(
                "{surf}: bed {:.1} dB, a step {:.1} dB ({:.1} dB over it, stream {seed:x}), its 1-3 kHz over the bed's {:.1} dB",
                db(bed),
                db(peak),
                db(peak / bed),
                db(ring)
            );
            if seed == 0x57E9 {
                save(&format!("steps_{surf}"), &r.pcm, &[1.0]);
            }
            ratios.push(peak / bed);
            rings_of.push(ring);
        }
        // (an event of the bed's own masking a step in one stream is chance,
        // not the step: the best of the three)
        let over = ratios.iter().copied().fold(0.0, f64::max);
        let ring = rings_of.iter().copied().fold(0.0, f64::max);
        println!("{surf}: a step {:.1} dB over its bed at the best of three streams, its 1-3 kHz {:.1} dB", db(over), db(ring));
        peaks.push((surf, over));
        rings.push((surf, ring));
        // (a carpet's step is soft: 3.5 dB over the bed and more)
        assert!(over > 1.5, "{surf}: a step is not heard over its floor's bed ({:.1} dB, the best of three streams)", db(over));
    }
    let of = |v: &[(&str, f64)], k: &str| v.iter().find(|(s, _)| *s == k).map_or(0.0, |x| x.1);
    assert!(of(&rings, "grating") > of(&rings, "concrete"), "the grating rings no brighter than concrete");
    // (4 dB: 1.585 times)
    assert!(of(&peaks, "grating") < of(&peaks, "concrete") * 1.585, "the grating's step is too loud");
}

#[test]
fn the_one_behind_the_glass_is_heard_as_glass() {
    // (three streams: each sound's noise starts where the native stream
    // stands, so its peak over the room moves a little with it; the median
    // of three, over the room's own bed: the director's drone and the
    // ambience's events held out)
    let mut ups: Vec<(&str, f64)> = vec![];
    for (k, seed) in [0x4A31u64, 0x4A32, 0x4A33].into_iter().enumerate() {
        seed_native(seed);
        let mut r = start(4242, 7);
        hold_creatures(&mut r.g);
        // behind a window of this floor (forced where the floor's coin said no),
        // you before it
        let ei = game::entities::glass::showcase(&mut r.g, 3.0).expect("no window on 4242's level 7");
        let room = |g: &mut Game| {
            hold_director(g);
            quiet_ambience(g);
        };
        play(&mut r, 3.0, room);
        let mut marks = vec![];
        let mut heard = vec![];
        for (what, secs) in [("tick", 1.0), ("creak", 2.0), ("squeak", 2.0), ("groan", 3.5), ("rustle", 2.0)] {
            let from = r.pcm.len() / 2;
            marks.push(from as f64 / SR);
            game::entities::glass::call(&mut r.g, ei, what);
            play(&mut r, secs, room);
            heard.push((what, from, r.pcm.len() / 2));
        }
        if k == 0 {
            save("glass_4242_L7", &r.pcm, &marks);
        }
        // each in its own band, its loudest 50 ms against the room's median there
        let quiet = (marks[0] / 0.05) as usize;
        for (what, from, to) in heard {
            let (lo, hi) = match what {
                "tick" => (900.0, 3200.0),
                "creak" => (150.0, 600.0),
                "squeak" => (3000.0, 4400.0),
                "rustle" => (600.0, 2000.0),
                _ => (60.0, 8000.0),
            };
            let w = windows_band(&r.pcm, lo, hi);
            let bed = median(&w[20..quiet]);
            let peak = w[from / WIN..(to / WIN).min(w.len())].iter().copied().fold(0.0, f64::max);
            let up = db(peak / bed);
            ups.push((what, up));
        }
    }
    for what in ["tick", "creak", "squeak", "groan", "rustle"] {
        let mut v: Vec<f64> = ups.iter().filter(|(w, _)| *w == what).map(|(_, u)| *u).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        let up = v[v.len() / 2];
        println!("glass: {what} {up:+.1} dB over the room (the median of three streams)");
        assert!(up > 6.0, "its {what} is not heard over the room (6 dB)");
    }
}
