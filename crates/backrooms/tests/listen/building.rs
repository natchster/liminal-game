//! The Building's floors heard: the place's own signature sounds, the hush
//! before the siren, the chains of the Stair Halls, the Well's washing and
//! its hung lift cage (the fourth pass, X1-X5). The shared helpers are the
//! parent module's (`tests/listen/main.rs`).
use super::*;
/// The Building's floors sound the place's own far-off sounds (the groan,
/// the wind over the void, a cooling panel, the rooms' thud, clank and
/// door boom borrowed — `BUILDING_EVENTS`), and what comes stands out of
/// the bed: nothing walks there (`LORE.md`), so no step, laugh, scream,
/// radio, piano or dial tone may ever sound on them.
#[test]
fn the_buildings_signatures_are_the_places_own() {
    let own: Vec<&'static str> = game::base::tables::BUILDING_EVENTS.iter().map(|(_, n)| *n).filter(|n| !n.is_empty()).collect();
    let runs: Vec<(u32, i32)> = vec![(4242, 1), (4242, 2), (4242, 3)];
    let floors: Vec<Vec<(String, f64, f64)>> = std::thread::scope(|sc| {
        let joins: Vec<_> = runs
            .iter()
            .map(|&(seed, level)| {
                sc.spawn(move || {
                    seed_native(0x115E_0000 ^ u64::from(seed) ^ ((level as u64) << 32));
                    let mut r = start(seed, level);
                    let mut times = vec![];
                    let mut last = String::new();
                    let mut t = 0.0;
                    play(&mut r, 120.0, |g| {
                        t += 1.0 / 60.0;
                        if let Some(e) = g.ambient_log.last() {
                            let key = format!("{}@{}", e.tag, e.at);
                            if key != last {
                                last = key;
                                if e.tag.starts_with("sig-") {
                                    // (in a hush it goes quiet with
                                    // everything else, as it should)
                                    times.push((t, e.tag.clone(), g.amb_hush));
                                }
                            }
                        }
                    });
                    let w = windows(&r.pcm);
                    let bed = median(&w[40..]);
                    let mut out = vec![];
                    for (at, tag, hush) in &times {
                        // (a sound that fires at the recording's end is cut
                        // off before its body: not measured - the wind
                        // swells in over 1.6 s)
                        if *at > 150.0 - 2.5 {
                            println!(
                                "seed {seed} L{level}: {tag} at {at:.1}s (hush {hush:.2}): cut off by the recording's end, not measured"
                            );
                            continue;
                        }
                        let a = (at / 0.05) as usize;
                        let peak = w[a.min(w.len() - 1)..(a + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
                        out.push((tag.clone(), peak / bed, *hush));
                        println!("seed {seed} L{level}: {tag} at {at:.1}s (hush {hush:.2}): +{:.1} dB over the bed", db(peak / bed));
                    }
                    save(&format!("building_signatures_{seed}_L{level}"), &r.pcm, &times.iter().map(|x| x.0).collect::<Vec<_>>());
                    out
                })
            })
            .collect();
        joins.into_iter().map(|j| j.join().expect("a floor's run")).collect()
    });
    let mut heard = vec![];
    for out in floors {
        heard.extend(out);
    }
    assert!(heard.len() >= 5, "the place's own sounds come round: {} in 3 × 120 s", heard.len());
    for (tag, _, _) in &heard {
        let name = tag.trim_start_matches("sig-");
        assert!(own.contains(&name), "{tag} sounds where nothing walks (the Building's own pool)");
    }
    // and what comes is heard: most rise 6 dB over the bed (the place is
    // vast and quiet; a groan far off is the floor speaking). What fired in
    // a hush is held to nothing - in a hush it goes quiet with everything
    // else, as it should - and the three new sounds of the pool are held to
    // it themselves, so the test fails with any of them at gain 0
    let loud = heard.iter().filter(|(_, r, _)| *r >= 2.0).count();
    println!("{loud} of {} of the place's own rise 6 dB over the bed", heard.len());
    assert!(loud * 2 >= heard.len(), "most of the place's own sounds rise 6 dB over the bed: {loud} of {}", heard.len());
    let new_sounds: Vec<(&str, f64, f64)> = heard
        .iter()
        .filter(|(tag, _, _)| ["groan", "windVoid", "panelTick"].iter().any(|n| tag.ends_with(n)))
        .map(|(tag, r, h)| (tag.trim_start_matches("sig-"), *r, *h))
        .collect();
    let distinct: BTreeSet<&str> = new_sounds.iter().map(|(n, _, _)| *n).collect();
    assert!(distinct.len() >= 2, "the place's own new sounds come round: {distinct:?} of them in 3 × 120 s");
    for (name, ratio, hush) in &new_sounds {
        if *hush < 0.3 {
            assert!(*ratio >= 2.0, "sig-{name} rises only +{:.1} dB over the bed", db(*ratio));
        }
    }
    assert!(new_sounds.iter().any(|(_, r, _)| *r >= 2.0), "none of the place's new sounds rises 6 dB over the bed (gain 0?)");
}

/// `PILLARS.md` 3: silence is a warning. On the Building's floors the
/// quiet's last seconds thin and soften the ambience before the siren
/// sounds (`assembly::PRE_SIREN_HUSH`): the place holds its breath, and
/// the siren breaks it.
#[test]
fn the_hush_before_the_siren_is_heard() {
    let mut r = start(4242, 1);
    r.g.god_mode = true;
    // under a lit lamp, where the hum is the bed (a walk far from one has
    // little to thin: there the quiet itself is the warning)
    let lamp =
        r.g.panels
            .iter()
            .filter(|p| p.bright >= 0.3 && (p.wx - r.g.player.pos.x).dpowi(2) + (p.wz - r.g.player.pos.z).dpowi(2) < 30.0 * 30.0)
            .min_by(|a, b| {
                let d = |p: &game::base::records::Panel| (p.wx - r.g.player.pos.x).dpowi(2) + (p.wz - r.g.player.pos.z).dpowi(2);
                d(a).total_cmp(&d(b))
            });
    let l = lamp.expect("a lit lamp within 30 m of the arrival");
    r.g.player.pos.y = r.g.floor_y_at(l.wx, l.wz) + game::prelude::EYE;
    r.g.player.pos.x = l.wx;
    r.g.player.pos.z = l.wz;
    // a quiet with its end known: the calm first, then the hush
    r.g.assembly.t = 14.0;
    play(&mut r, 6.0, |g| {
        assert_eq!(g.assembly.stage, Stage::Quiet);
    });
    let calm = windows(&r.pcm);
    let calm_bed = median(&calm[40..]);
    let mut siren_at = None;
    play(&mut r, 8.0, |g| {
        if g.assembly.stage != Stage::Quiet && siren_at.is_none() {
            siren_at = Some(6.0 + 8.0 - g.assembly.t - g.assembly.wail_t.max(0.0));
        }
    });
    let w = windows(&r.pcm);
    // the hush's own seconds: the last two before the siren
    let hushed_bed = median(&w[w.len() - 40..]);
    println!("the calm bed {:.1} dB, the hushed bed {:.1} dB (the last seconds before the siren)", db(calm_bed), db(hushed_bed));
    save("hush_before_the_siren_4242_L1", &r.pcm, &[6.0, siren_at.unwrap_or(12.0)]);
    assert!(
        hushed_bed < calm_bed * 0.9,
        "the quiet's last seconds thin the ambience: {:.1} dB over the calm bed",
        db(hushed_bed / calm_bed)
    );
}

/// The Stair Halls' chains shift in the air far off the walks: from a walk,
/// the nearest chain's creak and its settling knock rise over the bed —
/// the knock in the band above the lamps' hum (`KNOCK_BAND`), the whole
/// over the mix (they hang over the void, in the quietest place the game
/// has).
#[test]
fn the_halls_chains_are_heard_from_the_walk() {
    seed_native(0x115E_0000 ^ 4242u64 ^ (2u64 << 32));
    let mut r = start(4242, 2);
    // the nearest chain to the arrival, and its distance
    let p = r.g.player.pos;
    let chain =
        r.g.building_chains
            .iter()
            .copied()
            .min_by(|a, b| {
                ((a.x - p.x) * (a.x - p.x) + (a.z - p.z) * (a.z - p.z)).total_cmp(&((b.x - p.x) * (b.x - p.x) + (b.z - p.z) * (b.z - p.z)))
            })
            .expect("the Halls hung chains");
    let d = ((chain.x - p.x) * (chain.x - p.x) + (chain.z - p.z) * (chain.z - p.z)).sqrt();
    // a shift within the second
    r.g.building_chain_t = 0.5;
    let mut at = None;
    play(&mut r, 6.0, |g| {
        if at.is_none() && g.ambient_log.iter().any(|e| e.tag == "chain-shift") {
            at = Some(g.ambient_log.iter().find(|e| e.tag == "chain-shift").map(|e| e.at).unwrap_or(0.0));
        }
    });
    let at = at.expect("the nearest chain shifted within 6 s");
    println!("seed 4242 L2: the nearest chain {d:.0} m off shifted at {at:.2} s");
    let w = windows(&r.pcm);
    let bed = median(&w[40..]);
    let a = (at / 0.05) as usize;
    let peak = w[a.min(w.len() - 1)..(a + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
    let band = band_passed(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let bw = windows_band(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let band_bed = median(&bw[40..]);
    let bpeak = {
        let a = (at / 0.05) as usize;
        bw[a.min(bw.len() - 1)..(a + 40).min(bw.len())].iter().copied().fold(0.0, f64::max)
    };
    let _ = &band;
    println!("chain-shift: +{:.1} dB over the bed, +{:.1} dB in the band above the hum", db(peak / bed), db(bpeak / band_bed));
    save("chain_shift_4242_L2", &r.pcm, &[at]);
    assert!(peak > bed * 2.0, "the chain's shift rises 6 dB over the bed: +{:.1} dB", db(peak / bed));
    assert!(bpeak > band_bed * 1.6, "its settling knock carries above the lamps' hum: +{:.1} dB", db(bpeak / band_bed));
}

/// The Well's washing sounds from the walk: standing on the walk nearest a
/// line the floor hung, a cloth flapping and the line creaking at its
/// pulley rise over the bed — the creak in the band above the lamps' hum
/// (`KNOCK_BAND`), the whole over the mix.
#[test]
fn the_wells_laundry_is_heard_from_the_walk() {
    seed_native(0x115E_0000 ^ 4242u64 ^ (1u64 << 32));
    let mut r = start(4242, 1);
    let line = *r.g.building_laundry.first().expect("the Well hung a line (seed 4242)");
    // the walk tile nearest the line's middle
    let (mut bx, mut bz, mut bd) = (0i32, 0i32, f64::INFINITY);
    for z in 0..r.g.h {
        for x in 0..r.g.w {
            if r.g.ground[r.g.t_idx(x, z)].walkable() {
                let d = ((r.g.wx(x) - line.x) * (r.g.wx(x) - line.x) + (r.g.wz(z) - line.z) * (r.g.wz(z) - line.z)).sqrt();
                if d < bd {
                    (bx, bz, bd) = (x, z, d);
                }
            }
        }
    }
    r.g.player.pos.x = r.g.wx(bx);
    r.g.player.pos.z = r.g.wz(bz);
    r.g.player.pos.y = r.g.floor_y_at(r.g.wx(bx), r.g.wz(bz)) + game::prelude::EYE;
    // a cloth flaps within the second
    r.g.building_laundry_t = 0.5;
    let mut at = None;
    play(&mut r, 5.0, |g| {
        if at.is_none()
            && let Some(e) = g.ambient_log.iter().find(|e| e.tag == "laundry")
        {
            at = Some(e.at);
        }
    });
    let at = at.expect("the nearest line sounded within 5 s");
    println!("seed 4242 L1: the line {bd:.0} m from the walk, sounding at {at:.2} s");
    let w = windows(&r.pcm);
    let bed = median(&w[40..]);
    let a = (at / 0.05) as usize;
    let peak = w[a.min(w.len() - 1)..(a + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
    let bw = windows_band(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let band_bed = median(&bw[40..]);
    let bpeak = bw[a.min(bw.len() - 1)..(a + 40).min(bw.len())].iter().copied().fold(0.0, f64::max);
    println!("laundry: +{:.1} dB over the bed, +{:.1} dB in the band above the hum", db(peak / bed), db(bpeak / band_bed));
    save("laundry_4242_L1", &r.pcm, &[at]);
    assert!(peak > bed * 2.0, "the washing rises 6 dB over the bed: +{:.1} dB", db(peak / bed));
    assert!(bpeak > band_bed * 1.4, "the line's creak carries above the lamps' hum: +{:.1} dB", db(bpeak / band_bed));
}

/// The Well's lift cage, hanging in its shaft across the void, shifts on
/// its cables: from the arrival, thin high creaks and a settling tick rise
/// over the bed — a landmark half-heard, minutes apart, silent while the
/// fog stands over the cage.
#[test]
fn the_lift_cage_is_heard_across_the_void() {
    seed_native(0x115E_0000 ^ 4242u64 ^ (1u64 << 32));
    let mut r = start(4242, 1);
    let at = r.g.lift_at.expect("the Well hung its cage");
    let p = r.g.player.pos;
    let d = ((at.x - p.x) * (at.x - p.x) + (at.z - p.z) * (at.z - p.z)).sqrt();
    // the cage shifts within the second
    r.g.building_lift_t = 0.5;
    let mut heard_at = None;
    play(&mut r, 5.0, |g| {
        if heard_at.is_none()
            && let Some(e) = g.ambient_log.iter().find(|e| e.tag == "lift-cables")
        {
            heard_at = Some(e.at);
        }
    });
    let at_t = heard_at.expect("the cage shifted within 5 s");
    println!("seed 4242 L1: the cage {d:.0} m from the arrival, shifting at {at_t:.2} s");
    let w = windows(&r.pcm);
    let bed = median(&w[40..]);
    let a = (at_t / 0.05) as usize;
    let peak = w[a.min(w.len() - 1)..(a + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
    let bw = windows_band(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let band_bed = median(&bw[40..]);
    let bpeak = bw[a.min(bw.len() - 1)..(a + 40).min(bw.len())].iter().copied().fold(0.0, f64::max);
    println!("lift-cables: +{:.1} dB over the bed, +{:.1} dB in the band above the hum", db(peak / bed), db(bpeak / band_bed));
    save("lift_cables_4242_L1", &r.pcm, &[at_t]);
    assert!(peak > bed * 2.0, "the cage's shift rises 6 dB over the bed: +{:.1} dB", db(peak / bed));
    assert!(bpeak > band_bed * 1.4, "its cables' creak carries above the lamps' hum: +{:.1} dB", db(bpeak / band_bed));
}
/// The PA speakers' idle carrier (X23, `MEGASTRUCTURE.md`): the things the
/// siren will come from are powered all along — a transformer's hum and the
/// amplifier's noise floor, in the band above the lamps' hum so it is heard
/// beside a lamp too — from the nearest speaker on the walk; and from the
/// moment the siren sounds until the all-clear the carrier is silent (the
/// amplifier given to the siren).
#[test]
fn the_speakers_idle_carrier_is_heard_and_goes_silent() {
    let mut r = start(4242, 2);
    r.g.god_mode = true;
    // the nearest speaker to the arrival
    let p = r.g.player.pos;
    let sp =
        r.g.building_speakers
            .iter()
            .copied()
            .min_by(|a, b| ((a.x - p.x).dpowi(2) + (a.z - p.z).dpowi(2)).total_cmp(&((b.x - p.x).dpowi(2) + (b.z - p.z).dpowi(2))))
            .expect("a speaker on the floor");
    println!("the nearest speaker {:.1} m away, at ({:.1}, {:.1})", ((sp.x - p.x).dpowi(2) + (sp.z - p.z).dpowi(2)).sqrt(), sp.x, sp.z);
    // stand on the walk 3 m from it, on its floor
    let mut toward = (p.x - sp.x, p.z - sp.z);
    let tl = (toward.0.dpowi(2) + toward.1.dpowi(2)).sqrt();
    toward = (toward.0 / tl, toward.1 / tl);
    let (sx, sz) = (sp.x + toward.0 * 3.0, sp.z + toward.1 * 3.0);
    let stand = engine::math::Vec3::new(sx, r.g.floor_y_at(sx, sz) + game::prelude::EYE, sz);
    r.g.player.pos = stand;
    play(&mut r, 0.2, |g| {
        hold_creatures(g);
    });
    // the placement: the carrier's slot sits at a speaker
    if let Some(ss) = &r.g.audio.soundscape {
        let (x, y, z) = (
            ss.carrier.slot.panner.position_x().value(),
            ss.carrier.slot.panner.position_y().value(),
            ss.carrier.slot.panner.position_z().value(),
        );
        let near = r.g.building_speakers.iter().any(|s| ((s.x - x).dpowi(2) + (s.z - z).dpowi(2)).sqrt() < 0.1 && (s.y - y).abs() < 0.1);
        assert!(near, "the carrier sounds from ({x:.1}, {y:.1}, {z:.1}), no speaker there");
    }
    // (1) heard: the amplifier's noise floor in its band, 8 s at the stand
    play(&mut r, 8.0, |g| {
        hold_creatures(g);
    });
    let band = windows_band(&r.pcm, 2200.0, 2600.0);
    let on = median(&band[40..]);
    println!("the carrier's band bed {:.1} dB", db(on));
    // (2) silent once the siren sounds: the stage set to the siren (its
    // first wail held off, that the band measures the carrier's silence and
    // not the siren's own breadth), the carrier gone
    r.g.assembly.stage = Stage::Siren;
    r.g.assembly.t = game::world::assembly::WARNING;
    r.g.assembly.wail_t = 1000.0;
    play(&mut r, 8.0, |g| {
        hold_creatures(g);
    });
    let band2 = windows_band(&r.pcm, 2200.0, 2600.0);
    let off = median(&band2[40..]);
    println!("with the siren's stage, the band bed {:.1} dB", db(off));
    assert!(on > off * 1.25, "the carrier's band bed is the siren's: {:.1} dB over it", db(on / off));
    save("speakers_carrier_4242_L2", &r.pcm, &[8.0, 16.0]);
}
