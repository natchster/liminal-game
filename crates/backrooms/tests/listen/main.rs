//! Listening, headless: levels are played with the audio graph rendered
//! offline, recorded to WAV under `target/listen/` (to listen to) with a
//! loudness timeline next to each (PNG), and measured in 50 ms windows:
//!
//! * a level opens quietly: nothing piles up in its first second;
//! * the moment a creature notices you is loud against what came before;
//! * the director's hush quiets the ambience: fewer and softer events, a
//!   lower room tone;
//! * what must be heard anywhere is heard beside a lamp too, where the
//!   ballast's hum is the bed: measured in the band it is heard in
//!   (`band_passed`; over the whole mix the hum's lines outweigh it).
//!
//!   cargo test --release -p backrooms --test listen -- --nocapture
use engine::audio::AudioContext;
use engine::dmath::DMath;
use game::Game;
use game::world::assembly::Stage;
use std::collections::BTreeSet;

mod building;
mod way_in;

const SR: f64 = 48000.0;
/// 50 ms
const WIN: usize = 2400;
/// 20 ms: short enough to hold one part of a swallow alone (its click is
/// over in 30 ms, the knock in 70)
const SHORT: usize = 960;

struct Run {
    g: Game,
    ac: AudioContext,
    /// interleaved stereo
    pcm: Vec<f32>,
}

thread_local! {
    /// whether this test seeded the per-frame stream since its last `start`
    static SEEDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Seed the per-frame stream (and say so to `start`)
fn seed_native(s: u64) {
    game::base::rng::seed_native(s);
    SEEDED.with(|c| c.set(true));
}
/// A new game on `level` of `seed`, its audio rendered offline. The
/// per-frame stream is seeded from them unless the test seeded it first:
/// the stream starts from the clock, and a floor heard from it was another
/// each run (an aside's test once failed at 0 dBFS on what it heard after
/// the aside: a dial tone's signature). `LISTEN_NATIVE` shifts that seed, to
/// hear the spread.
fn start(seed: u32, level: i32) -> Run {
    if !SEEDED.with(|c| c.replace(false)) {
        let shift: u64 = std::env::var("LISTEN_NATIVE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        game::base::rng::seed_native(0x115E_A000 ^ (u64::from(seed) << 8) ^ level as u64 ^ shift.wrapping_mul(1_000_003));
    }
    let mut g = Game::new_bare();
    placers::register_all(&mut g.placers);
    g.launch_flags = format!("seed={seed}&level={level}");
    let ac = AudioContext::new_offline(SR);
    g.audio_init_with(ac.clone());
    g.boot();
    g.start_new_game();
    g.god_mode = true;
    Run { g, ac, pcm: vec![] }
}
/// `secs` of play at 60 fps, `each` called before every frame
fn play(r: &mut Run, secs: f64, mut each: impl FnMut(&mut Game)) {
    for _ in 0..(secs * 60.0).round() as usize {
        each(&mut r.g);
        r.g.now_ms += 1000.0 / 60.0;
        r.g.fixed_step_dt = 1.0 / 60.0;
        r.g.frame(1.0 / 60.0);
        r.g.fixed_step_dt = 0.0;
        r.pcm.extend(r.ac.render_offline((SR / 60.0) as usize));
    }
}
/// Every creature stands still and silent where it is.
fn hold_creatures(g: &mut Game) {
    for e in g.entities.iter_mut() {
        e.freeze = 1e9;
    }
}
/// Loudness of each 50 ms window (RMS of the mono mix)
fn windows(pcm: &[f32]) -> Vec<f64> {
    pcm.chunks(WIN * 2)
        .map(|c| {
            let n = c.len() / 2;
            let s: f64 = (0..n).map(|i| ((c[2 * i] + c[2 * i + 1]) as f64 * 0.5).dpowi(2)).sum();
            (s / n.max(1) as f64).sqrt()
        })
        .collect()
}
/// The power of the mix between `lo` and `hi` Hz in each window of `n`
/// samples (a Hann-windowed DFT of those bins), the windows stepped `hop`
/// samples apart: what a whisper adds, over a bed that is mostly hum and
/// room below it and the grain's hiss above it. The value is the band's
/// RMS in that window, whatever the window's length: the window's own
/// energy is divided out, so that 20 ms and 50 ms windows measure a steady
/// sound alike.
fn band_windows(pcm: &[f32], lo: f64, hi: f64, n: usize, hop: usize) -> Vec<f64> {
    let hann: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).dcos()).collect();
    let wss: f64 = hann.iter().map(|w| w * w).sum();
    let bins: Vec<usize> = (0..n / 2).filter(|&k| (lo..hi).contains(&(k as f64 * SR / n as f64))).collect();
    let tw: Vec<Vec<(f64, f64)>> = bins
        .iter()
        .map(|&k| (0..n).map(|i| (2.0 * std::f64::consts::PI * (k * i) as f64 / n as f64).dsin_cos()).map(|(s, c)| (c, s)).collect())
        .collect();
    let mut out = vec![];
    let mut at = 0;
    while at + n * 2 <= pcm.len() {
        let c = &pcm[at..at + n * 2];
        let x: Vec<f64> = (0..n).map(|i| (c[2 * i] + c[2 * i + 1]) as f64 * 0.5 * hann[i]).collect();
        let p: f64 = tw
            .iter()
            .map(|t| {
                let (re, im) = x.iter().zip(t).fold((0.0, 0.0), |(re, im), (v, (c, s))| (re + v * c, im - v * s));
                re * re + im * im
            })
            .sum();
        // (one-sided spectrum: the negative frequencies double)
        out.push((2.0 * p / (n as f64 * wss)).sqrt());
        at += hop * 2;
    }
    out
}
/// The same in windows of 50 ms that do not overlap
fn windows_band(pcm: &[f32], lo: f64, hi: f64) -> Vec<f64> {
    band_windows(pcm, lo, hi, WIN, WIN)
}
/// The same for the 20 ms windows that start between `from` and `to`
/// seconds, stepped 2 ms apart, the first at `from`: for a sound a fraction
/// of a second long, that a 16 s recording need not be measured end to end
/// for
fn band_span(pcm: &[f32], lo: f64, hi: f64, from: f64, to: f64) -> Vec<f64> {
    let start = (from * SR) as usize * 2;
    let end = (((to * SR) as usize + SHORT - SHORT / 10) * 2).min(pcm.len());
    band_windows(&pcm[start..end], lo, hi, SHORT, SHORT / 10)
}
/// The bed's level in a band between `from` and `to` seconds: the median of
/// the 20 ms windows that do not overlap. The same windows the body's parts
/// are measured in, so that a line of the room's hum just outside the band
/// leaks into the bed as it does into the sound (a 50 ms window would keep
/// it out, and every margin would read too high)
fn band_bed(pcm: &[f32], lo: f64, hi: f64, from: f64, to: f64) -> f64 {
    let start = (from * SR) as usize * 2;
    let end = ((to * SR) as usize * 2).min(pcm.len());
    median(&band_windows(&pcm[start..end], lo, hi, SHORT, SHORT))
}
/// The largest of them: for a sound shorter than the window (a swallow's
/// click is over in 30 ms, and a Hann window has no weight at its edge, so a
/// click that fell there would be missed), and for a part that must be
/// measured apart from the next (the 50 ms window of the click's top held
/// the gulp's first 20 ms)
fn band_top(pcm: &[f32], lo: f64, hi: f64, from: f64, to: f64) -> f64 {
    band_span(pcm, lo, hi, from, to).into_iter().fold(0.0, f64::max)
}
/// The power of the mix between `lo` and `hi` Hz in each half second from
/// `from` to `to` (samples a channel; 2 Hz bins): finer than `windows_band`,
/// for a band a held note fills among the room's own lines (its drone and
/// the lamps lay a line every 47 and every 120 Hz)
fn band_power(pcm: &[f32], from: usize, to: usize, lo: f64, hi: f64) -> Vec<f64> {
    let n = (SR * 0.5) as usize;
    let hann: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).dcos()).collect();
    let bins: Vec<usize> = (0..n / 2).filter(|&k| (lo..hi).contains(&(k as f64 * SR / n as f64))).collect();
    let mut out = vec![];
    let mut at = from;
    while at + n <= to.min(pcm.len() / 2) {
        let x: Vec<f64> = (0..n).map(|i| (pcm[2 * (at + i)] + pcm[2 * (at + i) + 1]) as f64 * 0.5 * hann[i]).collect();
        let p: f64 = bins
            .iter()
            .map(|&k| {
                let w = 2.0 * std::f64::consts::PI * k as f64 / n as f64;
                let (re, im) = x
                    .iter()
                    .enumerate()
                    .fold((0.0, 0.0), |(re, im), (i, v)| (re + v * (w * i as f64).dcos(), im - v * (w * i as f64).dsin()));
                re * re + im * im
            })
            .sum();
        out.push(p);
        at += n;
    }
    out
}
fn quantile(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[((s.len() - 1) as f64 * q) as usize]
}
fn median(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    s[s.len() / 2]
}
/// How much of the time something stands out of the bed: the summed
/// loudness above twice the median, per second
fn event_energy(w: &[f64], bed: f64) -> f64 {
    w.iter().map(|v| (v - 2.0 * bed).max(0.0)).sum::<f64>() / (w.len() as f64 * 0.05)
}
fn db(x: f64) -> f64 {
    20.0 * x.max(1e-7).dlog10()
}
/// The WAV and a loudness timeline (dB, -70..0, one column per window; red
/// marks at `marks` seconds)
fn save(name: &str, pcm: &[f32], marks: &[f64]) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/listen");
    std::fs::create_dir_all(&dir).unwrap();
    let base = dir.join(name);
    engine::wav::write_stereo(base.with_extension("wav").to_str().unwrap(), SR as u32, pcm).unwrap();
    let w = windows(pcm);
    let (wd, h) = (w.len().max(1), 160usize);
    let mut px = vec![0u8; wd * h * 4];
    for (x, v) in w.iter().enumerate() {
        let top = ((db(*v) / -70.0).clamp(0.0, 1.0) * h as f64) as usize;
        for y in 0..h {
            let i = (y * wd + x) * 4;
            let on = y >= top;
            let grid = y % 40 == 0;
            px[i..i + 4].copy_from_slice(&if on {
                [210, 200, 150, 255]
            } else if grid {
                [40, 40, 40, 255]
            } else {
                [16, 16, 16, 255]
            });
        }
    }
    for m in marks {
        let x = (m / 0.05) as usize;
        for y in 0..h {
            if x < wd {
                let i = (y * wd + x) * 4;
                px[i..i + 4].copy_from_slice(&[220, 40, 40, 255]);
            }
        }
    }
    engine::png::write_rgba(base.with_extension("png").to_str().unwrap(), wd as u32, h as u32, &px).unwrap();
}

#[test]
fn a_level_opens_quietly() {
    // (the three floors are independent — their streams seeded per run —
    // so they play side by side: the suite's own time, not its coverage)
    let runs: Vec<(u32, i32)> = vec![(4242, 6), (77, 8), (9001, 11)];
    let out: Vec<(u32, i32, Vec<f64>, f64, f64, f64, f64)> = std::thread::scope(|sc| {
        let joins: Vec<_> = runs
            .iter()
            .map(|&(seed, level)| {
                sc.spawn(move || {
                    let mut r = start(seed, level);
                    play(&mut r, 90.0, hold_creatures);
                    let w = windows(&r.pcm);
                    let bed = median(&w[40..]);
                    let first = w[..20].iter().copied().fold(0.0, f64::max);
                    let later = w[40..].iter().copied().fold(0.0, f64::max);
                    let ev = event_energy(&w[40..], bed);
                    save(&format!("open_{seed}_L{level}"), &r.pcm, &[1.0]);
                    (seed, level, w, bed, first, later, ev)
                })
            })
            .collect();
        joins.into_iter().map(|j| j.join().expect("a floor's run")).collect()
    });
    for (seed, level, w, bed, first, later, ev) in out {
        println!(
            "seed {seed} L{level}: bed {:.1} dB, loudest in the first second {:.1} dB, loudest after {:.1} dB, events {:.4}/s",
            db(bed),
            db(first),
            db(later),
            ev
        );
        let _ = w.len();
        assert!(first < bed * 2.0, "seed {seed} L{level}: the first second piles up ({:.1} dB over the bed)", db(first / bed));
        assert!(later > bed * 2.0, "seed {seed} L{level}: in a minute and a half nothing stands out of the bed");
    }
}

/// Each signature sound, when it comes, stands out of the bed: you hear
/// that something happened somewhere, not a level that never makes a sound.
#[test]
fn signatures_are_heard() {
    // (the six floors play side by side — their per-frame streams are
    // seeded per run, each in its own thread, so the runs are independent:
    // the suite's own time, none of its coverage)
    let runs: Vec<(u32, i32)> = vec![(4242, 6), (77, 8), (9001, 11), (1999, 10), (31337, 8), (7, 7)];
    let floors: Vec<Vec<(f64, bool)>> = std::thread::scope(|sc| {
        let joins: Vec<_> = runs
            .iter()
            .map(|&(seed, level)| {
                sc.spawn(move || {
                    // (the per-frame stream seeded for each run: the tests run
                    // side by side, and a shared stream made the signatures'
                    // times depend on what the others drew)
                    seed_native(0x115E_0000 ^ u64::from(seed) ^ ((level as u64) << 32));
                    let mut r = start(seed, level);
                    let mut times = vec![];
                    let mut last = String::new();
                    let mut t = 0.0;
                    play(&mut r, 150.0, |g| {
                        hold_creatures(g);
                        t += 1.0 / 60.0;
                        if let Some(e) = g.ambient_log.last() {
                            let key = format!("{}@{}", e.tag, e.at);
                            if key != last {
                                last = key;
                                if e.tag.starts_with("sig-") {
                                    // whether nothing stands between you and where it sounded
                                    let name = e.tag.trim_start_matches("sig-");
                                    let p = g.player.pos;
                                    let clear =
                                        g.amb_signatures.iter().find(|s| s.name == name).is_some_and(|s| g.los(p.x, p.z, s.at.x, s.at.z));
                                    times.push((t, e.tag.clone(), e.dist.unwrap_or(0.0), clear));
                                }
                            }
                        }
                    });
                    let w = windows(&r.pcm);
                    let bed = median(&w[40..]);
                    let mut out = vec![];
                    for (at, tag, dist, clear) in &times {
                        let a = (at / 0.05) as usize;
                        let peak = w[a.min(w.len() - 1)..(a + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
                        out.push((peak / bed, *clear));
                        let how = if *clear { "in the open" } else { "through walls" };
                        println!("seed {seed} L{level}: {tag} at {at:.1}s, {dist:.0} m off, {how}: +{:.1} dB over the bed", db(peak / bed));
                    }
                    save(&format!("signatures_{seed}_L{level}"), &r.pcm, &times.iter().map(|x| x.0).collect::<Vec<_>>());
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
    // Each lands some 6–14 dB over the bed at its distance, and walls muffle
    // it (`audio::ambient::sig_carry`): most of those with nothing in the way
    // rise 6 dB, and well over half of them all do. (The claim was "most of
    // all of them", and held on three floors; on six, what stayed under was
    // a thud or a clank three walls away.)
    assert!(heard.len() >= 6, "signatures come round: {} in 6 × 150 s", heard.len());
    let open: Vec<f64> = heard.iter().filter(|h| h.1).map(|h| h.0).collect();
    let loud_open = open.iter().filter(|r| **r >= 2.0).count();
    let loud = heard.iter().filter(|h| h.0 >= 2.0).count();
    println!("{loud_open} of {} in the open and {loud} of {} in all rise 6 dB over the bed", open.len(), heard.len());
    assert!(open.len() >= 6, "signatures in the open: {}", open.len());
    assert!(loud_open * 4 >= open.len() * 3, "most signatures in the open rise 6 dB over the bed: {loud_open} of {}", open.len());
    assert!(loud * 5 >= heard.len() * 3, "well over half of all signatures rise 6 dB over the bed: {loud} of {}", heard.len());
}

#[test]
fn the_notice_is_loud() {
    // a smiler 9 m ahead, held while the room's bed is measured, your lamp
    // off; then your lamp finds it: the click of its teeth, then its hiss
    // when it is sure where you are
    let mut r = start(4242, 6);
    hold_creatures(&mut r.g);
    let ei = {
        let g = &mut r.g;
        let f = g.player.fwd();
        let (x, z) = (g.player.pos.x + f.x * 9.0, g.player.pos.z + f.z * 9.0);
        let (tx, tz) = (g.tx(x), g.tz(z));
        let ei = g.add_entity("smiler", tx, tz, 0);
        g.entities[ei].g.set_pos(x, 0.0, z);
        ei
    };
    play(&mut r, 6.0, |g| {
        g.entities[ei].freeze = 1e9;
        g.player.flashlight_on = false;
    });
    let before = r.pcm.len() / 2;
    play(&mut r, 4.0, |g| {
        g.entities[ei].freeze = 0.0;
        g.player.flashlight_on = true;
    });
    let log: Vec<String> =
        r.g.creature(ei).map_or_default(|c| c.brain.log.iter().map(|x| format!("{:.1} {} ({})", x.0, x.2.name(), x.3)).collect());
    println!("smiler log: {log:?}");
    let noticed = r.g.creature(ei).is_some_and(|c| c.brain.log.iter().any(|x| x.2 == game::entities::brain::Mode::Hunt));
    assert!(noticed, "it noticed your lamp: {log:?}");
    let w = windows(&r.pcm);
    let b = before / WIN;
    let calm = median(&w[40..b]);
    let peak = w[b..(b + 50).min(w.len())].iter().copied().fold(0.0, f64::max);
    println!("notice: before {:.1} dB, peak after {:.1} dB (+{:.1} dB)", db(calm), db(peak), db(peak / calm));
    save("notice_4242_L3", &r.pcm, &[before as f64 / SR]);
    assert!(peak > calm * 4.0, "the notice should stand 12 dB over the quiet before it");
}

/// Your cry is your own voice (`docs/design/VOICES.md`): a line said in the
/// place you stand, standing far over the room, and never clipping (the
/// formant cry it replaced hit 0 dBFS; it is measured beside it)
#[test]
fn the_cry_is_your_voice() {
    // the room, then a cry, measured where a voice is (200 Hz - 3 kHz)
    let hear = |say: fn(&mut Game) -> bool| {
        let mut r = start(4242, 5);
        hold_creatures(&mut r.g);
        play(&mut r, 3.0, hold_creatures);
        let at = r.pcm.len() / 2;
        assert!(say(&mut r.g), "nothing was said");
        play(&mut r, 3.0, hold_creatures);
        let w = windows_band(&r.pcm, 200.0, 3000.0);
        let b = at / WIN;
        let bed = median(&w[20..b]);
        let peak = w[b..].iter().copied().fold(0.0, f64::max);
        let line = r.g.cry_last_line.clone();
        let top = r.pcm[at * 2..].iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
        (bed, peak, r.pcm, at as f64 / SR, line, top)
    };
    let (bed, peak, pcm, at, line, top) = hear(|g| g.say_cry());
    let (fbed, fpeak, fpcm, fat, _, ftop) = hear(|g| {
        g.sfx_cry();
        true
    });
    save("cry_voice_4242_L5", &pcm, &[at]);
    save("cry_formant_4242_L5", &fpcm, &[fat]);
    println!(
        "cry: the line {line:?}, {:.1} dB over the room, peak {:.1} dBFS; the formant cry {:.1} dB over it, peak {:.1} dBFS",
        db(peak / bed),
        db(top),
        db(fpeak / fbed),
        db(ftop)
    );
    assert!(line.is_some(), "the cry said no line");
    assert!(peak > bed * 10.0, "your cry should stand 20 dB over the room ({:.1} dB)", db(peak / bed));
    assert!(db(top) <= -1.0, "your cry must not clip ({:.1} dBFS)", db(top));
}

/// Your asides (`docs/design/VOICES.md`, *Your asides*): the run's first floor,
/// once its card and line have gone and you walk on, brings its arrival,
/// your own voice under your breath. Measured where a voice is (200 Hz -
/// 3 kHz): over the room and over your own steps, under your cry on the
/// same floor, and never clipping. (With `ASIDE_GAIN` at 0 it fails: tried
/// once, A4.)
#[test]
fn an_arrival_is_your_voice_under_your_breath() {
    use game::audio::asides::ARRIVAL_AFTER;
    let mut r = start(4242, 5);
    // the card and the floor's line, standing: nothing is said
    play(&mut r, ARRIVAL_AFTER + 0.5, hold_creatures);
    assert!(!r.g.asides.log.iter().any(|(_, w)| w.starts_with("say:")), "said before you walked: {:?}", r.g.asides.log);
    let at = r.pcm.len() / 2;
    // (the voice director's clock: its log's times; the game's: the voice's end)
    let (t_at, p_at) = (r.g.asides.clock, r.g.perf_t);
    play(&mut r, 7.0, |g| {
        hold_creatures(g);
        g.keys.insert("KeyW".into());
    });
    let (t_said, what) = r.g.asides.log.iter().find(|(_, w)| w.starts_with("say:arrive:")).cloned().expect("no arrival said");
    let said = at + ((t_said - t_at) * SR) as usize;
    let w = windows_band(&r.pcm, 200.0, 3000.0);
    let (b, s) = (at / WIN, said / WIN);
    let bed = median(&w[20..b]);
    // your steps before you spoke, and your voice in the 1.5 s after
    let steps = w[b..s].iter().copied().fold(0.0, f64::max);
    let voice = w[s..(s + 30).min(w.len())].iter().copied().fold(0.0, f64::max);
    // the aside's own peak, while it sounds (`voice_until`: its line's end);
    // what follows is not it (a dial tone's signature a second before the
    // render's end peaks at -1.4 dBFS on some streams)
    let end = (at + ((r.g.asides.voice_until - p_at) * SR) as usize).min(r.pcm.len() / 2);
    assert!(end > said, "the aside's line has no length");
    let top = r.pcm[said * 2..end * 2].iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
    save("aside_arrive_4242_L5", &r.pcm, &[at as f64 / SR, said as f64 / SR]);
    // your cry on the same floor, measured the same way
    let mut c = start(4242, 5);
    play(&mut c, 3.0, hold_creatures);
    let cat = c.pcm.len() / 2;
    assert!(c.g.say_cry());
    play(&mut c, 3.0, hold_creatures);
    let cw = windows_band(&c.pcm, 200.0, 3000.0);
    let cry = db(cw[cat / WIN..].iter().copied().fold(0.0, f64::max) / median(&cw[20..cat / WIN]));
    println!(
        "{what}, {:.1} s after the first steps, {:.1} s long: {:.1} dB over the room, {:.1} dB over your steps, peak {:.1} dBFS; your cry {cry:.1} dB over the room",
        t_said - t_at,
        (end - said) as f64 / SR,
        db(voice / bed),
        db(voice / steps),
        db(top)
    );
    assert!(voice > bed * 4.0, "an aside should stand 12 dB over the room ({:.1} dB)", db(voice / bed));
    assert!(voice > steps, "an aside should stand over your own steps ({:.1} dB)", db(voice / steps));
    assert!(db(voice / bed) < cry, "an aside is under your breath: under your cry ({:.1} dB, the cry {cry:.1} dB)", db(voice / bed));
    assert!(db(top) <= -1.0, "an aside must not clip ({:.1} dBFS)", db(top));
}

/// One floor played with the director's tension held at 0.6 and nothing
/// spent: `mode` 1 plays it with the breath's layer at gain 0 and its exhale
/// not played, `mode` 2 with no fear at all (the calm room). The recording,
/// the breath's level in every frame and how many times it was let out.
fn breath_run(mode: u8) -> (Vec<f32>, Vec<f64>, u32) {
    const T_HOLD: usize = 9 * 60;
    const T_RELIEF: usize = 16 * 60;
    let (mute, calm) = (mode == 1, mode == 2);
    seed_native(4242);
    let mut r = start(4242, 5);
    // the breath against the place: no creature stands on the floor (one
    // standing near sounds its drone, and may have you holding your breath)
    play(&mut r, 1.0 / 60.0, hold_creatures);
    for e in &r.g.entities {
        e.g.remove_from_parent();
    }
    r.g.entities.clear();
    r.g.reset_director();
    let mut mags = vec![];
    for f in 0..19 * 60 {
        let g = &mut r.g;
        g.player.stamina = 100.0;
        // the fear, until the relief; then the relief
        g.director.tension = if f < T_RELIEF && !calm { 0.6 } else { 0.0 };
        if f == T_HOLD {
            g.cry_last_at = Some(g.perf_t);
        }
        if f == T_HOLD + 3 * 60 {
            g.cry_last_at = None;
        }
        if f == T_RELIEF {
            g.director.phase = game::entities::director::Phase::Build;
            // (the control lets the breath out too, so both runs draw the same; it is only not played)
            if mute {
                let nb = g.noise_buf.take();
                g.director_relax_now();
                g.noise_buf = nb;
            } else {
                g.director_relax_now();
            }
        }
        g.now_ms += 1000.0 / 60.0;
        g.fixed_step_dt = 1.0 / 60.0;
        g.frame(1.0 / 60.0);
        g.fixed_step_dt = 0.0;
        if mute && let Some(bgn) = g.audio.stamina_breath_gain.clone() {
            bgn.gain().set_value(0.0);
        }
        r.pcm.extend(r.ac.render_offline((SR / 60.0) as usize));
        mags.push(g.breath.mag);
    }
    (r.pcm, mags, r.g.breath.outs)
}

/// The breath follows the director (`docs/design/VOICES.md`, *The breath*):
/// afraid, with nothing spent (stamina full), your breath comes up over the
/// room; while you hold it, it is gone; in the relief it is let out in one
/// long exhale. The floor is played three times (the native stream seeded,
/// each run on a thread of its own): once as it is, once with the breath's
/// layer at gain 0 and its exhale not played, once with no fear at all. The
/// difference of the first two is the breath alone, so the room, the drone
/// the tension raises and your heart are not counted as breath; the third is
/// the calm room it has to be heard over. (With the layer's gain at 0 in
/// both, it fails: tried once.)
#[test]
fn the_breath_follows_the_director_and_is_heard() {
    const BAND: (f64, f64) = (150.0, 500.0);
    let run = |mode: u8| std::thread::Builder::new().stack_size(256 << 20).spawn(move || breath_run(mode)).unwrap().join().unwrap();
    let (with, mags, outs) = run(0);
    let (without, _, _) = run(1);
    let (calm, _, _) = run(2);
    let diff: Vec<f32> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
    let room = windows_band(&without, BAND.0, BAND.1);
    let plain = windows_band(&calm, BAND.0, BAND.1);
    let breath = windows_band(&diff, BAND.0, BAND.1);
    let top = |w: &[f64], a: f64, b: f64| w[(a / 0.05) as usize..(b / 0.05) as usize].iter().copied().fold(0.0, f64::max);
    let med = |w: &[f64], a: f64, b: f64| median(&w[(a / 0.05) as usize..(b / 0.05) as usize]);
    let (afraid, held, back, out, quiet) =
        (top(&breath, 4.0, 9.0), top(&breath, 9.5, 12.0), top(&breath, 14.0, 16.0), top(&breath, 16.0, 17.6), top(&breath, 18.0, 19.0));
    save("breath_4242_L5", &with, &[9.0, 12.0, 16.0]);
    // whole-mix RMS, dBFS
    let (rms_with, rms_calm, rms_diff) = (windows(&with), windows(&calm), windows(&diff));
    println!(
        "breath alone in {}–{} Hz: afraid {:.1} (median {:.1}) dB; the room afraid {:.1} (median {:.1}), calm {:.1} (median {:.1}); held {:.1}; let go {:.1}; the exhale {:.1}; then {:.1}",
        BAND.0,
        BAND.1,
        db(afraid),
        db(med(&breath, 4.0, 9.0)),
        db(top(&room, 4.0, 9.0)),
        db(med(&room, 4.0, 9.0)),
        db(top(&plain, 4.0, 9.0)),
        db(med(&plain, 4.0, 9.0)),
        db(held),
        db(back),
        db(out),
        db(quiet)
    );
    println!(
        "whole mix, dBFS RMS: afraid room {:.1} (median {:.1}), calm room {:.1} (median {:.1}), the breath alone afraid {:.1} (median {:.1}), the exhale {:.1}",
        db(top(&rms_with, 4.0, 9.0)),
        db(med(&rms_with, 4.0, 9.0)),
        db(top(&rms_calm, 4.0, 9.0)),
        db(med(&rms_calm, 4.0, 9.0)),
        db(top(&rms_diff, 4.0, 9.0)),
        db(med(&rms_diff, 4.0, 9.0)),
        db(top(&rms_diff, 16.0, 17.6))
    );
    let bed = med(&plain, 4.0, 9.0);
    println!(
        "breath: afraid {:+.1} dB against the calm room, {:+.1} dB against the afraid room; held {:+.1} dB; let go again {:+.1} dB; the relief's exhale {:+.1} dB; then {:+.1} dB",
        db(afraid / bed),
        db(afraid / med(&room, 4.0, 9.0)),
        db(held / bed),
        db(back / bed),
        db(out / bed),
        db(quiet / bed)
    );
    assert!(mags[6 * 60] > 0.9, "afraid, the breath is up: {}", mags[6 * 60]);
    assert!(mags[10 * 60] < 0.01, "holding it, the breath is gone: {}", mags[10 * 60]);
    assert!(mags[15 * 60] > 0.9, "let go, it comes back: {}", mags[15 * 60]);
    assert!(
        outs == 1 && mags[17 * 60] < 0.01,
        "the relief lets it out, once, and the layer stays down while it sounds: {outs}, {}",
        mags[17 * 60]
    );
    assert!(afraid > bed * 1.4, "the breath should stand 3 dB over the room ({:.1} dB)", db(afraid / bed));
    assert!(held < afraid * 0.05, "held, the breath is gone ({:+.1} dB of its own)", db(held / afraid));
    assert!(back > bed * 1.4, "let go, the breath comes back ({:.1} dB over the room)", db(back / bed));
    assert!(out > bed * 1.4, "the exhale should stand 3 dB over the room ({:.1} dB)", db(out / bed));
    assert!(quiet < afraid * 0.05, "after the relief there is no breath left ({:+.1} dB)", db(quiet / afraid));
}

/// One floor played calm — no creature on it, nothing spent, no fear — with
/// the relief after a close call at 10 s in every run, and what the body is
/// told to answer then: `what` 1 a sudden sound (a catch of breath, and the
/// swallow after it), 2 the relief whose breath has just been let out (a
/// swallow), 3 the relief with nothing let out (the long exhale), 0 nothing
/// (the same floor, to take the room away). All four draw the same, so two
/// recordings differ by the body's sound alone. The recording, and what the
/// director said when (the time of the frame that said it, in seconds of
/// the recording).
fn body_run(what: u8) -> (Vec<f32>, Vec<(f64, String)>) {
    use game::audio::asides::Use;
    use game::entities::director::Phase;
    const T_EVENT: usize = 10 * 60;
    seed_native(4242);
    let mut r = start(4242, 5);
    // the body against the place: no creature stands on the floor
    play(&mut r, 1.0 / 60.0, hold_creatures);
    for e in &r.g.entities {
        e.g.remove_from_parent();
    }
    r.g.entities.clear();
    r.g.reset_director();
    let mut said = vec![];
    for f in 0..16 * 60 {
        let g = &mut r.g;
        g.player.stamina = 100.0;
        g.director.tension = 0.0;
        // looking round: a person is playing
        g.player.yaw += 0.06;
        if f == T_EVENT {
            g.director.phase = Phase::Peak;
            // (the director's own relief, in every run; an owed key is
            // answered for certain, without a roll)
            match what {
                1 => {
                    g.asides.memory.weighed.push("aftermath:".into());
                    g.asides.memory.owed.insert("startle:bang".into(), 1);
                    g.aside(Use::Startle, "bang");
                }
                2 => {
                    g.breath.held_at = Some(g.perf_t);
                    g.asides.memory.owed.insert("aftermath:".into(), 1);
                }
                3 => {
                    g.asides.memory.owed.insert("aftermath:".into(), 1);
                }
                _ => g.asides.memory.weighed.push("aftermath:".into()),
            }
            g.director_relax_now();
        }
        let before = g.asides.log.len();
        g.now_ms += 1000.0 / 60.0;
        g.fixed_step_dt = 1.0 / 60.0;
        g.frame(1.0 / 60.0);
        g.fixed_step_dt = 0.0;
        r.pcm.extend(r.ac.render_offline((SR / 60.0) as usize));
        // (one frame was rendered before the loop: this frame's sound
        // begins one frame's worth in)
        said.extend(g.asides.log[before..].iter().filter(|(_, w)| w.starts_with("say:")).map(|(_, w)| ((f + 1) as f64 / 60.0, w.clone())));
    }
    (r.pcm, said)
}

/// The body speaks over the room (`docs/design/VOICES.md`, *The body
/// speaks*): a catch of breath at a sudden sound, the swallow after it, a
/// swallow in the relief when the breath has just been let out and the long
/// exhale when it has not. Each is measured alone (the same floor without
/// it, taken away) in the band it is made in, in 20 ms windows, against the
/// calm room measured in the same windows (a 50 ms window does not leak the
/// lamps' 120 Hz line into a band that begins above it, and a 20 ms one
/// does), and each must stand a few dB over it and never clip. With the
/// room taken away there is nothing else in the difference: before the
/// event it is silent. The band's own level is printed beside the peak
/// sample in its window: band levels are not comparable between parts of
/// different bands.
#[test]
fn the_body_speaks_over_the_room() {
    use game::audio::body::SWALLOW_AFTER;
    const T: f64 = 10.0;
    // (the four floors side by side)
    let (room, catch, swallow, exhale) = std::thread::scope(|s| {
        let runs: Vec<_> = (0..4u8)
            .map(|what| std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, move || body_run(what)).unwrap())
            .collect();
        let mut out = runs.into_iter().map(|h| h.join().unwrap());
        (out.next().unwrap(), out.next().unwrap(), out.next().unwrap(), out.next().unwrap())
    });
    let said = |says: &[(f64, String)]| -> Vec<String> { says.iter().map(|(_, w)| w.clone()).collect() };
    assert!(said(&room.1).is_empty(), "the control says nothing: {:?}", room.1);
    assert_eq!(said(&catch.1), vec!["say:startle:bang:catch".to_string()], "{:?}", catch.1);
    assert_eq!(said(&swallow.1), vec!["say:aftermath::swallow".to_string()], "{:?}", swallow.1);
    assert_eq!(said(&exhale.1), vec!["say:aftermath::exhale".to_string()], "{:?}", exhale.1);
    // (when each was said: the frame that said it)
    let (t1, t2, t3) = (catch.1[0].0, swallow.1[0].0, exhale.1[0].0);
    assert!(t1 - T <= 0.25, "the catch is said within a quarter of a second of the sound ({:.3} s)", t1 - T);
    // (what, its recording, the band it is made in, the seconds it sounds in)
    let cases: [(&str, &Vec<f32>, (f64, f64), (f64, f64)); 8] = [
        ("the catch", &catch.0, (500.0, 3000.0), (t1, t1 + 0.4)),
        // (a swallow is measured in its three parts, each in the band it is
        // made in and inside its own length)
        ("its swallow's click", &catch.0, (1200.0, 4000.0), (t1 + SWALLOW_AFTER, t1 + SWALLOW_AFTER + 0.05)),
        ("its swallow's gulp", &catch.0, (400.0, 1200.0), (t1 + SWALLOW_AFTER, t1 + SWALLOW_AFTER + 0.35)),
        ("its swallow's knock", &catch.0, (250.0, 350.0), (t1 + SWALLOW_AFTER + 0.04, t1 + SWALLOW_AFTER + 0.08)),
        ("the swallow's click", &swallow.0, (1200.0, 4000.0), (t2, t2 + 0.05)),
        ("the swallow's gulp", &swallow.0, (400.0, 1200.0), (t2, t2 + 0.35)),
        ("the swallow's knock", &swallow.0, (250.0, 350.0), (t2 + 0.04, t2 + 0.08)),
        ("the long exhale", &exhale.0, (150.0, 500.0), (t3, t3 + 1.8)),
    ];
    save("body_catch_4242_L5", &catch.0, &[T]);
    save("body_swallow_4242_L5", &swallow.0, &[T, t2]);
    save("body_exhale_4242_L5", &exhale.0, &[T, t3]);
    // (everything is measured and written first, then held: one that fails
    // does not hide the others)
    let mut held: Vec<(String, f64, f64, f64)> = vec![];
    for (name, pcm, band, (a, b)) in cases {
        let d: Vec<f32> = pcm.iter().zip(&room.0).map(|(x, y)| x - y).collect();
        let w = band_span(&d, band.0, band.1, a, b);
        let sound = w.iter().copied().fold(0.0, f64::max);
        // (the bed in the same windows as the sound, over the same seconds)
        let bed = band_bed(&room.0, band.0, band.1, 1.0, 9.0);
        let before = band_top(&d, band.0, band.1, 1.0, T - 0.2);
        // (the part's own peak sample, and the whole recording's for the clip)
        let part = &d[(a * SR) as usize * 2..((b * SR) as usize * 2).min(d.len())];
        let peak = part.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
        let loudest = d.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
        // when it starts: the first window that is a tenth of its top (the
        // window's centre; half a window either way is the slop)
        let first = w.iter().position(|&v| v > 0.1 * sound).map_or(0.0, |k| k as f64 * 0.002 + 0.01);
        save(&format!("body_alone_{}", name.replace(' ', "_").replace('\'', "")), &d, &[a]);
        println!(
            "{name}: {:+.1} dB over the calm room's bed in {}–{} Hz (band levels: its top window {:.1} dBFS, the bed {:.1} dBFS, the median of 1–9 s; the peak sample in its window {:.1} dBFS); it starts {:.3} s into its window (to ±10 ms); before it the difference is {:.1} dB",
            db(sound / bed),
            band.0,
            band.1,
            db(sound),
            db(bed),
            db(peak),
            first,
            db(before.max(1e-9))
        );
        held.push((name.to_string(), sound / bed, before / sound, db(loudest)));
    }
    for (name, over, before, peak) in held {
        assert!(over > 1.4, "{name} should stand 3 dB over the room ({:+.1} dB)", db(over));
        assert!(before < 0.02, "{name}: the two runs are not in step before it ({:.1} dB of it)", db(before));
        assert!(peak <= -1.0, "{name} must not clip ({peak:.1} dBFS)");
    }
    // the knock is measured in the windows whose centres lie inside its own
    // 50 ms: what stands in its band just before it is the click's tail and
    // the gulp's first 20 ms, and the knock's top must stand over that, or
    // the measure would be theirs
    for (pcm, t) in [(&catch.0, t1 + SWALLOW_AFTER), (&swallow.0, t2)] {
        let d: Vec<f32> = pcm.iter().zip(&room.0).map(|(x, y)| x - y).collect();
        let knock = band_top(&d, 250.0, 350.0, t + 0.04, t + 0.08);
        let before = band_top(&d, 250.0, 350.0, t + 0.02, t + 0.03);
        println!(
            "the knock's top (band level) {:.1} dBFS, what the click and the gulp put in its band just before it {:.1} dBFS: {:+.1} dB",
            db(knock),
            db(before.max(1e-9)),
            db(knock / before.max(1e-9))
        );
        assert!(
            knock > 2.0 * before,
            "the knock does not stand over what the click and the gulp put in its band just before it ({:+.1} dB)",
            db(knock / before.max(1e-9))
        );
    }
}

/// One floor with one of its sudden sounds forced at 10 s, heard from where
/// you stand (`back` 0) or from 3 m from the sound, played once with the body
/// answering (`weighed` false: the startle's key owed, so it is answered for
/// certain, at the same moment of the same sound) and once without it
/// (`weighed` true: the key weighed, so nothing is posted). The recording,
/// what the director said when, and how far away the sound is.
fn startled_run(weighed: bool, (seed, level, which, back): (u32, i32, usize, f64)) -> (Vec<f32>, Vec<(f64, String)>, f64) {
    seed_native(4242);
    let mut r = start(seed, level);
    play(&mut r, 1.0 / 60.0, hold_creatures);
    for e in &r.g.entities {
        e.g.remove_from_parent();
    }
    r.g.entities.clear();
    r.g.reset_director();
    // (the floor's arrival is not part of what is measured)
    r.g.asides.arrival = None;
    // one of the level's sudden sounds, and no other in the way
    let at = r.g.amb_signatures[which].at;
    let kind = game::audio::asides::startle_of(r.g.amb_signatures[which].name).unwrap_or("");
    for s in r.g.amb_signatures.iter_mut() {
        s.t = 1e9;
    }
    let p = r.g.player.pos;
    let d = ((at.x - p.x).dpowi(2) + (at.z - p.z).dpowi(2)).sqrt();
    // `back` metres from the sound, on the line to where you stand
    if back > 0.0 {
        r.g.player.pos.x = at.x + (p.x - at.x) / d * back;
        r.g.player.pos.z = at.z + (p.z - at.z) / d * back;
    }
    let mut said = vec![];
    for f in 0..16 * 60 {
        let g = &mut r.g;
        g.player.stamina = 100.0;
        g.director.tension = 0.0;
        g.player.yaw += 0.06;
        if f == 10 * 60 {
            g.amb_signatures[which].t = 0.0;
            let k = format!("startle:{kind}");
            if weighed {
                g.asides.memory.weighed.push(k);
            } else {
                g.asides.memory.owed.insert(k, 1);
            }
        }
        let before = g.asides.log.len();
        g.now_ms += 1000.0 / 60.0;
        g.fixed_step_dt = 1.0 / 60.0;
        g.frame(1.0 / 60.0);
        g.fixed_step_dt = 0.0;
        r.pcm.extend(r.ac.render_offline((SR / 60.0) as usize));
        said.extend(g.asides.log[before..].iter().filter(|(_, w)| w.starts_with("say:")).map(|(_, w)| ((f + 1) as f64 / 60.0, w.clone())));
    }
    (r.pcm, said, d)
}

/// The body over the sound that startled it: each sudden sound of six
/// floors, forced at 10 s and heard from where you stand and from 3 m from
/// the sound, once with the catch and once without it. The two runs are
/// in lockstep, so what is left when one is taken from the other is the
/// catch and the swallow alone. Each part of the body is measured in its own
/// band, in 20 ms windows, against the sound as it sounds in the very
/// window of that part's top, and against the calm room's bed measured in
/// the same windows.
#[test]
fn the_body_answers_over_the_sound_that_startled_it() {
    use game::audio::asides::{STARTLE_REACT, startle_of};
    use game::audio::body::SWALLOW_AFTER;
    // (the sound of frame 600 begins when the frame rendered before the loop
    // ends)
    const T: f64 = 601.0 / 60.0;
    let floors = [(4242u32, 6), (77, 8), (9001, 11), (1999, 10), (31337, 8), (7, 7)];
    // (floor, which of its sudden sounds, how far back, its name, its kind)
    let mut jobs = vec![];
    for &(seed, level) in &floors {
        let sigs: Vec<&'static str> = start(seed, level).g.amb_signatures.iter().map(|s| s.name).collect();
        for (which, sig) in sigs.iter().enumerate() {
            if let Some(kind) = startle_of(sig) {
                for back in [0.0, 3.0] {
                    jobs.push((seed, level, which, back, *sig, kind));
                }
            }
        }
    }
    assert!(!jobs.is_empty(), "no sudden sound on any of the floors");
    // (every floor beside every other: without the body, with it)
    let results: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = jobs
            .iter()
            .flat_map(|&(seed, level, which, back, _, _)| {
                [true, false].into_iter().map(move |weighed| (weighed, (seed, level, which, back)))
            })
            .map(|(weighed, job)| {
                std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, move || startled_run(weighed, job)).unwrap()
            })
            .collect();
        runs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    // (what, the band it is made in, when it sounds after the catch began)
    let parts: [(&str, (f64, f64), (f64, f64)); 4] = [
        ("the catch", (500.0, 3000.0), (0.0, 0.4)),
        ("the swallow's click", (1200.0, 4000.0), (SWALLOW_AFTER, SWALLOW_AFTER + 0.05)),
        ("the swallow's gulp", (400.0, 1200.0), (SWALLOW_AFTER, SWALLOW_AFTER + 0.35)),
        ("the swallow's knock", (250.0, 350.0), (SWALLOW_AFTER + 0.04, SWALLOW_AFTER + 0.08)),
    ];
    let mut saved = false;
    // (what, over the mix at its top)
    let mut held: Vec<(String, f64)> = vec![];
    // (where, the catch's onset after the sound began)
    let mut onsets: Vec<(String, f64)> = vec![];
    for (k, &(seed, level, _, back, sig, kind)) in jobs.iter().enumerate() {
        let (sound, says_a, d) = &results[2 * k];
        let (body, says_b, _) = &results[2 * k + 1];
        assert!(says_a.is_empty(), "the run without the body says nothing: {says_a:?}");
        assert_eq!(says_b.len(), 1, "{seed}/{level} {sig}: {says_b:?}");
        assert_eq!(says_b[0].1, format!("say:startle:{kind}:catch"), "{seed}/{level} {sig}");
        let t1 = says_b[0].0;
        let alone: Vec<f32> = body.iter().zip(sound).map(|(a, b)| a - b).collect();
        let from = if back > 0.0 { 3.0 } else { *d };
        let where_ = format!("{seed}/{level} {sig} ({kind}) heard from {from:.0} m");
        print!("{where_}:");
        for (name, band, (a, b)) in parts {
            // the body against what is sounding in the very window of its top
            let w = band_span(&alone, band.0, band.1, t1 + a, t1 + b);
            let s = band_span(sound, band.0, band.1, t1 + a, t1 + b);
            let top = w.iter().copied().fold(0.0, f64::max);
            let at = w.iter().position(|&v| v >= top).unwrap_or(0);
            let bed = band_bed(sound, band.0, band.1, 1.0, 9.0);
            print!(
                " | {name} {:+.1} dB over the mix at its top ({:+.1} over the room's bed; the sound {:+.1} there)",
                db(top / s[at]),
                db(top / bed),
                db(s[at] / bed)
            );
            held.push((format!("{where_}: {name}"), top / s[at]));
        }
        // the catch as heard: the first window that is a tenth of its top
        // (the window's centre; half a window either way is the slop)
        let w = band_span(&alone, 500.0, 3000.0, T, t1 + 0.4);
        let top = w.iter().copied().fold(0.0, f64::max);
        let onset = w.iter().position(|&v| v > 0.1 * top).map_or(T, |k| T + k as f64 * 0.002 + 0.01);
        println!(
            " | it starts {:.3} s after the sound begins (the body is told at +{STARTLE_REACT}, says it at +{:.3})",
            onset - T,
            t1 - T
        );
        onsets.push((where_, onset - T));
        if !saved {
            // (the first of them, to listen to: the floor's sound, and the body alone)
            save(&format!("body_over_{sig}_{seed}_L{level}"), body, &[T]);
            save(&format!("body_over_{sig}_alone"), &alone, &[T]);
            saved = true;
        }
    }
    for (what, over) in &held {
        assert!(*over > 1.41, "{what} should stand 3 dB over the sound it answers ({:+.1} dB)", db(*over));
    }
    for (where_, onset) in &onsets {
        assert!(*onset >= 0.10 && *onset <= 0.25, "{where_}: the catch starts {onset:.3} s after the sound, not 0.10–0.25");
    }
}

#[test]
fn the_hush_quiets_the_ambience() {
    let mut out: Vec<(f64, Vec<f64>)> = vec![];
    for hushed in [false, true] {
        let mut r = start(77, 8);
        play(&mut r, 150.0, |g| {
            hold_creatures(g);
            if hushed {
                g.director.hush = 1.0;
            }
        });
        let w = windows(&r.pcm);
        let w = w[60..].to_vec();
        let bed = median(&w);
        println!("hush {hushed}: bed {:.1} dB, loudest {:.1} dB", db(bed), db(w.iter().copied().fold(0.0, f64::max)));
        save(&format!("hush_{}_77_L5", if hushed { "on" } else { "off" }), &r.pcm, &[]);
        out.push((bed, w));
    }
    // events measured against the ordinary room's bed in both runs
    let reference = out[0].0;
    let (bed0, ev0) = (out[0].0, event_energy(&out[0].1, reference));
    let (bed1, ev1) = (out[1].0, event_energy(&out[1].1, reference));
    println!("events: {ev0:.5}/s ordinarily, {ev1:.5}/s hushed");
    assert!(bed1 < bed0, "the room tone dips");
    assert!(ev1 < ev0 * 0.5, "the events thin out and soften: {ev1:.5} vs {ev0:.5}");
}

/// The way down is heard: standing at a walk of 2, 5 and 9 tiles from the
/// exit (by the floor plan), the door's call (`exit-call`: a draught and the
/// sign's relay) rises over the bed when it comes, clearly up close and
/// still from across a few rooms. No compass: this, the door's light and her
/// trail are how the door is found.
///
/// The level is played twice in lockstep (the native stream seeded, each run
/// on a thread of its own), once with the door silent; the difference of the
/// two recordings is the door alone, so a loud prop that happens to stand
/// near the door does not count as the door being heard.
#[test]
fn the_door_is_heard() {
    let mut rows = vec![];
    for (seed, level) in [(4242u32, 6), (77, 8), (9001, 11)] {
        for steps in [2, 5, 9] {
            let run = move |calls: bool| {
                std::thread::Builder::new()
                    .stack_size(256 << 20)
                    .spawn(move || door_run(seed, level, steps, calls))
                    .unwrap()
                    .join()
                    .unwrap()
            };
            let (Some((with, times, metres)), Some((without, _, _))) = (run(true), run(false)) else { continue };
            let door: Vec<f32> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
            let (w, bed) = (windows(&door), median(&windows(&without)[40..]));
            let rise: Vec<f64> = times
                .iter()
                .map(|at| {
                    let a = (at / 0.05) as usize;
                    w[a.min(w.len() - 1)..(a + 50).min(w.len())].iter().copied().fold(0.0, f64::max) / bed
                })
                .collect();
            let best = rise.iter().copied().fold(0.0, f64::max);
            println!(
                "seed {seed} L{level}: {steps} tiles from the door ({metres:.0} m straight): {} calls (at {}), the door alone peaks {:+.1} dB against the bed ({:.1} dBFS)",
                times.len(),
                times.iter().map(|t| format!("{t:.1} s")).collect::<Vec<_>>().join(", "),
                db(best),
                db(best * bed)
            );
            save(&format!("door_{seed}_L{level}_{steps}"), &with, &times);
            rows.push((steps, times.len(), best));
        }
    }
    for (steps, calls, best) in &rows {
        assert!(*calls >= 2, "{steps} tiles from the door: {calls} calls in 30 s");
        let want = if *steps <= 5 { 2.0 } else { 1.0 };
        assert!(*best >= want, "{steps} tiles from the door: the call peaks only {:+.1} dB against the bed", db(*best));
    }
}

/// 30 s standing `steps` tiles (by the floor plan) from the exit of
/// `level`, with the door calling or not: the recording, the call times and
/// the straight distance to the door. None when no tile is that far.
fn door_run(seed: u32, level: i32, steps: i32, calls: bool) -> Option<(Vec<f32>, Vec<f64>, f64)> {
    seed_native(seed as u64);
    let mut r = start(seed, level);
    // the door against the place, not against a creature: none stands on
    // the floor (one standing near, frozen or not, sounds its drone, and
    // the director's tension with it; when this floor's props changed, a
    // Reader came to stand beside paper 6 m from the spot). One frame first,
    // so the creatures placed as play begins are among them
    play(&mut r, 1.0 / 60.0, hold_creatures);
    let g = &mut r.g;
    for e in &g.entities {
        e.g.remove_from_parent();
    }
    g.entities.clear();
    let e = g.exit_data.as_ref().unwrap().pos;
    let d = g.bfs(g.tx(e.x), g.tz(e.z));
    let (x, z) = (0..g.h).flat_map(|z| (0..g.w).map(move |x| (x, z))).find(|&(x, z)| d[(z * g.w + x) as usize] == steps)?;
    g.player.pos.x = g.wx(x);
    g.player.pos.z = g.wz(z);
    let metres = ((g.player.pos.x - e.x).dpowi(2) + (g.player.pos.z - e.z).dpowi(2)).sqrt();
    g.reset_director();
    let mut times = vec![];
    let mut last_call = None;
    let mut t: f64 = 0.0;
    play(&mut r, 30.0, |g| {
        hold_creatures(g);
        if !calls {
            g.exit_call_t = 1e9;
        }
        t += 1.0 / 60.0;
        // a new call by its own time (the log keeps only the last few
        // sounds: counting what is in it misses a call once others follow)
        if let Some(at) = g.ambient_log.iter().rev().find(|e| e.tag == "exit-call").map(|e| e.at)
            && last_call != Some(at)
        {
            last_call = Some(at);
            times.push(t);
        }
    });
    Some((r.pcm, times, metres))
}

/// The self-assembly's siren, on the Building's first floor, from where you
/// arrive: it stands well out of the bed (it is how you know to go to a
/// cell), from the loudspeakers on the walls, not from you
/// (`docs/design/MEGASTRUCTURE.md`, B5).
#[test]
fn the_siren_is_heard() {
    seed_native(0x5135_0001);
    let mut r = start(4242, 1);
    assert!(!r.g.building_speakers.is_empty(), "the Well has loudspeakers");
    // a stretch of the quiet, then the siren
    play(&mut r, 6.0, |_| {});
    r.g.assembly.t = 0.01;
    let mut sirens = vec![];
    let mut t = 6.0;
    play(&mut r, 24.0, |g| {
        t += 1.0 / 60.0;
        if g.assembly.stage == game::world::assembly::Stage::Siren && sirens.is_empty() {
            sirens.push(t);
        }
    });
    let w = windows(&r.pcm);
    let bed = median(&w[20..110]);
    let a = (sirens[0] / 0.05) as usize;
    let peak = w[a..(a + 140).min(w.len())].iter().copied().fold(0.0, f64::max);
    println!("the Well: bed {:.1} dB, the siren peaks {:+.1} dB over it", db(bed), db(peak / bed));
    save("siren_4242_L1", &r.pcm, &sirens);
    assert!(peak / bed >= 4.0, "the siren rises 12 dB over the bed: {:+.1} dB", db(peak / bed));
}

/// Onsets between `from` and `to` seconds: 10 ms windows over `floor` and
/// over 2.5 times the loudest of the four before the one before (an attack
/// may take two windows), at most one each 80 ms (through the Well's long
/// tail, a rap's attack still stands out of what rings on before it)
fn onsets(pcm: &[f32], from: f64, to: f64, floor: f64) -> Vec<f64> {
    let win = (SR * 0.01) as usize;
    let (a, b) = ((from * SR) as usize, ((to * SR) as usize).min(pcm.len() / 2));
    let rms: Vec<f64> = (a..b)
        .step_by(win)
        .map(|s| {
            let n = win.min(b - s);
            ((0..n).map(|i| ((pcm[2 * (s + i)] + pcm[2 * (s + i) + 1]) as f64 * 0.5).dpowi(2)).sum::<f64>() / n.max(1) as f64).sqrt()
        })
        .collect();
    let mut out: Vec<f64> = vec![];
    for k in 5..rms.len() {
        let before = rms[k - 5..k - 1].iter().copied().fold(0.0, f64::max);
        let t = from + k as f64 * 0.01;
        if rms[k] > floor && rms[k] > 2.5 * before && out.last().is_none_or(|l| t - l > 0.08) {
            out.push(t);
        }
    }
    out
}

/// The mix through a band-pass from `lo` to `hi` Hz (two Butterworth
/// high-passes at `lo`, two low-passes at `hi`: 24 dB an octave each side),
/// each channel on its own
fn band_passed(pcm: &[f32], lo: f64, hi: f64) -> Vec<f32> {
    // RBJ's biquads, Q 1/sqrt(2)
    let coef = |f: f64, high: bool| {
        let w = 2.0 * std::f64::consts::PI * f / SR;
        let (sn, cs) = w.dsin_cos();
        let a = sn / std::f64::consts::SQRT_2;
        let (b0, b1) = if high { ((1.0 + cs) / 2.0, -(1.0 + cs)) } else { ((1.0 - cs) / 2.0, 1.0 - cs) };
        let a0 = 1.0 + a;
        [b0 / a0, b1 / a0, b0 / a0, -2.0 * cs / a0, (1.0 - a) / a0]
    };
    let stages = [coef(lo, true), coef(lo, true), coef(hi, false), coef(hi, false)];
    let mut out = pcm.to_vec();
    for ch in 0..2 {
        for c in &stages {
            let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
            for i in (ch..out.len()).step_by(2) {
                let x = out[i] as f64;
                let y = c[0] * x + c[1] * x1 + c[2] * x2 - c[3] * y1 - c[4] * y2;
                (x2, x1, y2, y1) = (x1, x, y1, y);
                out[i] = y as f32;
            }
        }
    }
    out
}

/// Where a knock is heard beside a lamp: over the ballast's hum (its 60 Hz,
/// 120 Hz and the series up to 1.08 kHz, which fill the whole mix's bed
/// within a few metres of a lamp) and under the grain's hiss
const KNOCK_BAND: (f64, f64) = (1200.0, 6000.0);

/// What was heard of a knock at an answering door and then at a red one,
/// each against the bed at that door (dB over it), over the whole mix and in
/// `KNOCK_BAND`; times in seconds from each knock
struct Knocked {
    /// each door's distance to the nearest lit lamp, metres
    lamp: (f64, f64),
    /// the beds at the answering door and at the red door, dB (the whole
    /// mix; in the band)
    bed: (f64, f64),
    bed_band: (f64, f64),
    /// your raps at the answering door, and your rhythm's gaps
    raps: Vec<f64>,
    raps_band: Vec<f64>,
    mine: Vec<f64>,
    /// someone at the door (from 2 s after the knock until the thing comes
    /// out): its loudest, and what is heard come in the band (its steps and
    /// the hatch's catch), from when it came
    at_door: f64,
    at_door_band: f64,
    came: Vec<f64>,
    /// the thing pushed out, its loudest in the 1.2 s after it began
    answer: f64,
    answer_band: f64,
    out_after: f64,
    /// at the red door: your raps, its raps back, your rhythm
    ours: Vec<f64>,
    ours_band: Vec<f64>,
    back: Vec<f64>,
    back_band: Vec<f64>,
    back_peak_band: f64,
    theirs: Vec<f64>,
    siren: Option<f64>,
}

impl Knocked {
    fn print(&self, what: &str) {
        let r = |v: &[f64]| v.iter().map(|x| (x * 100.0).round() / 100.0).collect::<Vec<_>>();
        println!(
            "{what}: the answering door {:.1} m from a lit lamp, the red door {:.1} m; at {}-{} Hz:",
            self.lamp.0, self.lamp.1, KNOCK_BAND.0, KNOCK_BAND.1
        );
        println!(
            "  answering door: bed {:.1} dB ({:.1} in the band); your raps at {:?} s ({:?} in the band; gaps {:?}); someone at the door {:+.1} dB over the bed ({:+.1} in the band; heard come at {:?} s after it came), the thing pushed out {:+.1} dB ({:+.1} in the band), {:.2} s after the knock",
            self.bed.0,
            self.bed_band.0,
            r(&self.raps),
            r(&self.raps_band),
            r(&self.mine),
            self.at_door,
            self.at_door_band,
            r(&self.came),
            self.answer,
            self.answer_band,
            self.out_after
        );
        let gaps = |o: &[f64]| r(&o.windows(2).map(|p| p[1] - p[0]).collect::<Vec<f64>>());
        println!(
            "  red door: bed {:.1} dB ({:.1} in the band); your raps {:?} ({:?} in the band), its raps back {:?} ({:?} in the band, the loudest {:+.1} dB; gaps {:?} against yours {:?}); the siren {:.1} s after the knock",
            self.bed.1,
            self.bed_band.1,
            r(&self.ours),
            r(&self.ours_band),
            r(&self.back),
            r(&self.back_band),
            self.back_peak_band,
            gaps(&self.back_band),
            r(&self.theirs),
            self.siren.unwrap_or(f64::NAN)
        );
    }
}

/// How far door `d` is from the lamp whose hum is heard where you stand to
/// knock at it (`Game::hum_lamp`: the nearest lit lamp of that storey)
fn door_lamp(g: &Game, d: &game::world::knock::KnockDoor) -> f64 {
    let s = d.stand();
    g.hum_lamp(s.x, s.z).map_or(f64::MAX, |(l, _)| (g.panels[l].wx - d.foot.x).dhypot(g.panels[l].wz - d.foot.z))
}

/// Knock at an answering door and then at a red one of `seed`'s Well (the
/// doors `pick` chooses), from where you stand to knock at each; recorded as
/// `target/listen/{name}.wav`
fn knock_and_listen(seed: u32, name: &str, pick: impl Fn(&Game) -> (usize, usize)) -> Knocked {
    use game::world::knock::{ANSWER_AFTER, BACK_AFTER, OUT_AFTER, RAP};
    seed_native(0x4B0C_0001);
    let mut r = start(seed, 1);
    // the knock's sound alone: your asides say nothing here (your voice is
    // heard in its own test; `tests/knock.rs` holds an aside after the raps)
    r.g.asides.lines = Some(vec![]);
    let (answers, red) = pick(&r.g);
    let lamp = |g: &Game, i: usize| door_lamp(g, &g.knocks.doors[i]);
    let lamps = (lamp(&r.g, answers), lamp(&r.g, red));
    let face = |g: &mut Game, i: usize| {
        let d = g.knocks.doors[i].clone();
        let p = d.stand();
        g.player.pos = engine::math::Vec3::new(p.x, g.floor_y_at(p.x, p.z) + game::prelude::EYE, p.z);
        g.player.yaw = d.normal.0.datan2(d.normal.1);
        g.player.pitch = 0.0;
    };
    r.g.assembly.t = 300.0;
    // the bed at the answering door, then the knock
    face(&mut r.g, answers);
    play(&mut r, 4.0, |_| {});
    let t0 = r.pcm.len() as f64 / 2.0 / SR;
    r.g.knock_at(answers);
    let mine = r.g.knocks.rhythm.clone();
    let mut out_at = None;
    let mut t = t0;
    play(&mut r, 8.0, |g| {
        t += 1.0 / 60.0;
        if out_at.is_none() && g.knocks.given.iter().any(|gv| gv.t >= 0.0) {
            out_at = Some(t);
        }
    });
    // (seen a frame after the frame that brought it out, whose sounds began
    // as that frame began)
    let out_at = out_at.expect("the door answered") - 2.0 / 60.0;
    // the red door: its bed, then the knock
    face(&mut r.g, red);
    play(&mut r, 5.0, |_| {});
    let t1 = r.pcm.len() as f64 / 2.0 / SR;
    r.g.knock_at(red);
    let theirs = r.g.knocks.rhythm.clone();
    let mut siren = None;
    let mut t = t1;
    play(&mut r, 12.0, |g| {
        t += 1.0 / 60.0;
        if siren.is_none() && g.assembly.stage == game::world::assembly::Stage::Siren {
            siren = Some(t);
        }
    });
    save(name, &r.pcm, &[t0, out_at, t1, siren.unwrap_or(t1)]);
    let band = band_passed(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let (w, wb) = (windows(&r.pcm), windows(&band));
    let k = |s: f64| ((s / 0.05) as usize).min(w.len());
    // each door's bed: the median of its last three seconds before the knock
    let bed = |w: &[f64], at: f64| median(&w[k(at - 3.0)..k(at)]);
    let peak = |w: &[f64], a: f64, b: f64| w[k(a)..k(b)].iter().copied().fold(0.0, f64::max);
    let (b0, b1, bb0, bb1) = (bed(&w, t0), bed(&w, t1), bed(&wb, t0), bed(&wb, t1));
    let from = |o: Vec<f64>, at: f64| o.into_iter().map(|x| x - at).collect::<Vec<f64>>();
    // (the steps come `OUT_AFTER` before the thing; the catch at 0.75 s)
    let came_at = out_at - OUT_AFTER;
    // (your raps end within `2 RAP.1` of the knock, before it can knock back)
    let ours_to = t1 + 2.0 * RAP.1 + 0.1;
    let back_from = t1 + BACK_AFTER.0 - 0.05;
    let back_to = t1 + BACK_AFTER.1 + 1.4;
    Knocked {
        lamp: lamps,
        bed: (db(b0), db(b1)),
        bed_band: (db(bb0), db(bb1)),
        raps: from(onsets(&r.pcm, t0 - 0.1, t0 + 1.4, b0 * 4.0), t0),
        raps_band: from(onsets(&band, t0 - 0.1, t0 + 1.4, bb0 * 4.0), t0),
        mine,
        at_door: db(peak(&w, t0 + ANSWER_AFTER.0, out_at) / b0),
        at_door_band: db(peak(&wb, t0 + ANSWER_AFTER.0, out_at) / bb0),
        came: from(onsets(&band, came_at - 0.1, out_at - 0.05, bb0 * 4.0), came_at),
        answer: db(peak(&w, out_at, out_at + 1.2) / b0),
        answer_band: db(peak(&wb, out_at, out_at + 1.2) / bb0),
        out_after: out_at - t0,
        ours: from(onsets(&r.pcm, t1 - 0.1, ours_to, b1 * 4.0), t1),
        ours_band: from(onsets(&band, t1 - 0.1, ours_to, bb1 * 4.0), t1),
        back: from(onsets(&r.pcm, back_from, back_to, b1 * 4.0), t1),
        back_band: from(onsets(&band, back_from, back_to, bb1 * 4.0), t1),
        back_peak_band: db(peak(&wb, back_from, back_to) / bb1),
        theirs,
        siren: siren.map(|s| s - t1),
    }
}

/// A knock at the Well's sealed doors (`docs/design/MEGASTRUCTURE.md`, G5;
/// `world::knock`), from where you stand to knock: your three raps; at an
/// ordinary door that answers, someone at it and the thing pushed out
/// (heard over the bed seconds after); at a red door, three raps back in
/// your own rhythm, and the siren within seconds. Here at doors 8 m or more
/// from a lamp, over the whole mix, each door against its own bed; beside a
/// lamp, where the ballast's hum fills the bed, `a_knock_is_heard_beside_a_lamp`.
#[test]
fn a_knock_is_answered_and_a_wrong_door_knocks_back() {
    use game::world::knock::{ANSWER_AFTER, Gift, KnockDoor, Mark, OUT_AFTER};
    let quiet = |g: &Game, d: &KnockDoor| g.panels.iter().all(|p| (p.wx - d.foot.x).dhypot(p.wz - d.foot.z) >= 8.0);
    let k = knock_and_listen(4242, "knock_4242_L1", |g| {
        let answers = g.knocks.doors.iter().position(|d| d.gift == Some(Gift::Water) && quiet(g, d)).expect("a door that gives water");
        let red = g.knocks.doors.iter().position(|d| d.mark == Mark::Red && quiet(g, d)).expect("a red door");
        (answers, red)
    });
    k.print("the Well, away from the lamps");
    assert_eq!(k.raps.len(), 3, "three raps of your own: {:?}", k.raps);
    assert!(k.at_door >= 6.0, "someone at the door is heard over the bed: {:+.1} dB", k.at_door);
    assert!(k.answer >= 6.0, "the thing pushed out is heard over the bed: {:+.1} dB", k.answer);
    assert!(k.out_after <= ANSWER_AFTER.1 + OUT_AFTER + 0.1);
    assert_eq!(k.ours.len(), 3, "three raps at the red door: {:?}", k.ours);
    assert_eq!(k.back.len(), 3, "three raps back: {:?}", k.back);
    let gaps: Vec<f64> = k.back.windows(2).map(|p| p[1] - p[0]).collect();
    for (g, want) in gaps.iter().zip(&k.theirs) {
        assert!((g - want).abs() < 0.04, "in your own rhythm: {gaps:?} against {:?}", k.theirs);
    }
    assert!(k.siren.is_some_and(|s| s < 9.0), "the siren within seconds of the red door");
}

/// `MILESTONES.md` 22: the three raps back must read over the whole mix on
/// any draw of the zone reverb's noise, not only the one the game takes
/// (`IR_SALT` is the first of eight draws that read, and R2b fixed the game
/// to one draw). This sweeps the draws: each salt a fresh game — its
/// soundscape's cache empty, the reverb set to that salt before any zone is
/// entered — the red door knocked at far from a lamp, and each of the three
/// raps back resolved as its own onset over the whole mix, in your rhythm.
#[test]
fn the_raps_back_read_on_any_reverb_draw() {
    // (the 24 draws play side by side, a chunk a thread: each seeds its own
    // per-frame stream, so the runs are independent — the suite's own time,
    // none of its coverage)
    let salts: Vec<u64> = (0u64..24).map(|salt| 20_264u64 + salt * 7919).collect();
    let found: Vec<Vec<String>> = std::thread::scope(|sc| {
        let workers = std::thread::available_parallelism().map_or(4, |c| c.get()).clamp(1, 8);
        let per = salts.len().div_ceil(workers);
        let mut hs = vec![];
        for w in 0..workers {
            let (lo, hi) = (w * per, ((w + 1) * per).min(salts.len()));
            let chunk = &salts[lo..hi];
            hs.push(sc.spawn(move || chunk.iter().map(|&s| one_reverb_draw(s)).collect::<Vec<_>>()));
        }
        hs.into_iter().flat_map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let mut failures: Vec<String> = found.into_iter().flatten().collect();
    failures.sort();
    assert!(failures.is_empty(), "raps back lost on a reverb draw:\n  {}", failures.join("\n  "));
}

/// One reverb draw: a fresh game with its own salt, your knock at the red
/// door, the raps back measured
fn one_reverb_draw(s: u64) -> Vec<String> {
    use game::world::knock::{BACK_AFTER, Mark};
    seed_native(0x115E_0000 ^ 4242u64 ^ (s.rotate_left(8)));
    let mut r = start(4242, 1);
    r.g.audio.soundscape.as_ref().unwrap().set_ir_salt(Some(s));
    let i =
        r.g.knocks
            .doors
            .iter()
            .position(|d| d.mark == Mark::Red && r.g.panels.iter().all(|p| (p.wx - d.foot.x).dhypot(p.wz - d.foot.z) >= 8.0))
            .expect("a red door away from a lamp");
    let d = r.g.knocks.doors[i].clone();
    let p = d.stand();
    r.g.player.pos = engine::math::Vec3::new(p.x, r.g.floor_y_at(p.x, p.z) + game::prelude::EYE, p.z);
    r.g.player.yaw = d.normal.0.datan2(d.normal.1);
    r.g.player.pitch = 0.0;
    r.g.assembly.t = 300.0;
    play(&mut r, 4.0, |_| {});
    let t1 = r.pcm.len() as f64 / 2.0 / SR;
    r.g.knock_at(i);
    let theirs = r.g.knocks.rhythm.clone();
    play(&mut r, 7.0, |_| {});
    let w = windows(&r.pcm);
    let wb = windows_band(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let k = |t: f64| ((t / 0.05) as usize).min(w.len());
    let bed = median(&w[k(t1 - 3.0)..k(t1)]);
    let bbed = median(&wb[k(t1 - 3.0)..k(t1)]);
    // (resolved in the band a knock is heard as a knock in: the whole
    // mix's windows are filled by your own raps' reverb tail, their low
    // end, at the moment the first rap back comes — the click above the
    // lamps' hum is where a person tells the raps apart)
    let back = onsets(&band_passed(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1), t1 + BACK_AFTER.0 - 0.05, t1 + BACK_AFTER.1 + 1.4, bbed * 4.0);
    let at: Vec<f64> = back.iter().map(|x| x - t1).collect();
    // each rap's own level: in the band over its bed (where it reads),
    // and over the whole mix (that it is heard at all)
    let weakest =
        |w: &[f64], b: f64| at.iter().map(|a| w[k(t1 + *a)].max(*w.get(k(t1 + *a) + 1).unwrap_or(&0.0)) / b).fold(f64::INFINITY, f64::min);
    let (weak_band, weak_whole) = (weakest(&wb, bbed), weakest(&w, bed));
    println!(
        "salt {s}: raps back {at:?} (rhythm {theirs:?}), the weakest +{:.1} dB in the band, +{:.1} dB over the mix",
        db(weak_band),
        db(weak_whole)
    );
    let mut bad = String::new();
    if at.len() != 3 {
        bad = format!("{} raps resolved, not three: {at:?}", at.len());
    } else {
        let gaps: Vec<f64> = at.windows(2).map(|g| g[1] - g[0]).collect();
        for (g, want) in gaps.iter().zip(&theirs) {
            if (g - want).abs() >= 0.06 {
                bad = format!("out of your rhythm: {gaps:?} against {theirs:?}");
            }
        }
        if weak_band < 4.0 {
            bad = format!("a rap only +{:.1} dB in the band", db(weak_band));
        }
        if weak_whole < 2.0 {
            bad = format!("a rap only +{:.1} dB over the whole mix", db(weak_whole));
        }
    }
    if bad.is_empty() { vec![] } else { vec![format!("salt {s}: {bad}")] }
}

/// The knock where its doors are nearest a lit lamp (`MILESTONES.md` 12).
/// The ballast's hum sits at the nearest lamp, at full strength within
/// 5.6 m, and there it fills the whole mix's bed with its 120 Hz series
/// (−35 dB against −43 dB away from the lamps, nearly all of it under
/// 1.2 kHz); the knock and someone at the door had been made in that same
/// band (thuds lowpassed at 260–380 Hz, sines at 80–120 Hz) and were not
/// heard there: your three raps never three (none at all at the answering
/// doors), the red door's raps back 1–5 dB over the bed above 1.2 kHz and not
/// one heard as a rap, someone at the door not a step (on 4242 the catch
/// alone). Each is now heard where it carries over the hum, in `KNOCK_BAND`:
/// your three raps and the three raps back in your rhythm, someone at the
/// door (its two steps and the hatch's catch, each heard come: 12 dB over
/// the band's bed in 10 ms) and the thing pushed out, 6 dB or more over it.
/// Over the whole mix the hum's lines still outweigh them (2–5 dB): that is
/// not where they are heard. On the Well of seed 4242 (an answering door
/// 3.9 m from a cell's lamp, a red door 3.1 m), 17 and 1999 (both doors
/// under the lamp of the cell beside them, 0.4 m; on 1999 a note slid under
/// the door). With the answer's sounds at gain 0, this fails. (Seed 17 for
/// 77 since V1: a floor's own shares of the cleaners' marks moved which
/// doors answer, and 77's answering doors all stand away from the lamps.)
#[test]
fn a_knock_is_heard_beside_a_lamp() {
    use game::world::knock::Mark;
    // (every floor heard before any is judged)
    let heard: Vec<(u32, Knocked)> = [4242u32, 17, 1999]
        .into_iter()
        .map(|seed| {
            let k = knock_and_listen(seed, &format!("knock_lamp_{seed}_L1"), |g| {
                // the answering door and the red door nearest a lit lamp
                let near = |want: &dyn Fn(&game::world::knock::KnockDoor) -> bool| {
                    (0..g.knocks.doors.len())
                        .filter(|&i| want(&g.knocks.doors[i]))
                        .map(|i| {
                            let d = &g.knocks.doors[i];
                            let m = door_lamp(g, d);
                            (m, i)
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .map(|x| x.1)
                };
                let answers = near(&|d| d.gift.is_some()).expect("a door that answers");
                let red = near(&|d| d.mark == Mark::Red).expect("a red door");
                (answers, red)
            });
            k.print(&format!("seed {seed}'s Well, beside a lamp"));
            (seed, k)
        })
        .collect();
    for (seed, k) in &heard {
        assert!(k.lamp.0 <= 4.0 && k.lamp.1 <= 4.0, "seed {seed}: doors beside a lamp: {:?} m", k.lamp);
        assert_eq!(k.raps_band.len(), 3, "seed {seed}: three raps of your own: {:?}", k.raps_band);
        assert!(k.at_door_band >= 6.0, "seed {seed}: someone at the door is heard over the hum: {:+.1} dB", k.at_door_band);
        assert_eq!(k.came.len(), 3, "seed {seed}: someone heard come to the door, two steps and the catch: {:?}", k.came);
        assert!(k.answer_band >= 6.0, "seed {seed}: the thing pushed out is heard over the hum: {:+.1} dB", k.answer_band);
        assert_eq!(k.ours_band.len(), 3, "seed {seed}: three raps at the red door: {:?}", k.ours_band);
        assert_eq!(k.back_band.len(), 3, "seed {seed}: three raps back: {:?}", k.back_band);
        let gaps: Vec<f64> = k.back_band.windows(2).map(|p| p[1] - p[0]).collect();
        for (g, want) in gaps.iter().zip(&k.theirs) {
            assert!((g - want).abs() < 0.04, "seed {seed}: in your own rhythm: {gaps:?} against {:?}", k.theirs);
        }
        assert!(k.siren.is_some_and(|s| s < 9.0), "seed {seed}: the siren within seconds of the red door");
    }
}

/// What knocks at your cell (`docs/design/MEGASTRUCTURE.md`, G6;
/// `world::cell_knock`), heard from inside it, sealed, the fog up:
/// its knocks; your answer; then the wheel turned from outside, a pull at a
/// time, and the door giving (its bolts, the air through the gap), each
/// from the door. Measured over the knocking before the answer, in the
/// band the squeal, the bolts' steel and the air fill (1.6–4 kHz: over the
/// knocks' thud, the heart in the dark of the cell and the lamp's hum).
#[test]
fn the_wheel_is_tried_and_the_door_gives() {
    use game::world::assembly::Stage;
    use game::world::cell_knock::{GIVE, Visit};
    seed_native(0xCE11_0006);
    let mut r = start(4242, 1);
    let camp = r.g.story.camp.as_ref().map(|c| c.tile);
    let cells = r.g.building.as_ref().unwrap().cells.clone();
    let ci = cells.iter().position(|c| Some(c.tile) != camp).expect("a cell");
    let (x, z) = cells[ci].tile;
    let (wx, wz) = (r.g.wx(x), r.g.wz(z));
    let h = r.g.floor_y_of(x, z);
    r.g.player.pos = engine::math::Vec3::new(wx, h + game::prelude::EYE, wz);
    r.g.turn_cell_wheel(ci, true);
    r.g.assembly.t = 1e6;
    play(&mut r, 3.0, |_| {});
    // the fog up, and something at the door (the fog's surface a little
    // under the cell's floor, and its rush held off: when the door gives,
    // what the fog does is not in what is measured)
    {
        let a = &mut r.g.assembly;
        a.stage = Stage::Crest;
        a.y = h - 2.0;
        a.crest = a.y;
        a.t = 60.0;
        a.count = 1;
    }
    let mut knocks = 0;
    // (the fog's own rush held off: what is measured is the door)
    play(&mut r, 6.0, |g| {
        g.assembly.sound_t = 1e9;
        if g.assembly.door.visit == Visit::Knocking {
            knocks = g.assembly.door.knocks;
        }
    });
    assert!(knocks >= 1, "something knocks");
    let t0 = r.pcm.len() as f64 / 2.0 / SR;
    r.g.answer_the_door(ci);
    assert_eq!(r.g.assembly.door.visit, Visit::Trying, "answered");
    let wait = r.g.assembly.door.wait;
    let mut gave = None;
    let mut t = t0;
    play(&mut r, 8.0, |g| {
        g.assembly.sound_t = 1e9;
        t += 1.0 / 60.0;
        if gave.is_none() && g.assembly.door.visit == Visit::Gave {
            gave = Some(t);
        }
    });
    let gave = gave.expect("the door gave");
    let band = windows_band(&r.pcm, 1600.0, 4000.0);
    let at = |s: f64| ((s / 0.05) as usize).min(band.len());
    // the knocking before the answer: its bed (the band's median, and its
    // loudest), and the whole mix's
    let (b0, b1) = (at(3.0), at(t0 - 0.1));
    let bed = median(&band[b0..b1]);
    let bed_top = band[b0..b1].iter().copied().fold(0.0, f64::max);
    // each pull at the wheel: the band rising 12 dB out of its bed (no knock
    // comes while it tries)
    let tw = &band[at(t0 + wait)..at(gave - 0.05)];
    let pulls: Vec<f64> =
        (0..tw.len()).filter(|&k| tw[k] > bed * 4.0 && (k == 0 || tw[k - 1] <= bed * 4.0)).map(|k| t0 + wait + k as f64 * 0.05).collect();
    let pull_top = tw.iter().copied().fold(0.0, f64::max);
    let gives = band[at(gave)..at(gave + 1.0)].iter().copied().fold(0.0, f64::max);
    println!(
        "a cell on the Well, sealed, the fog up: {knocks} knocks, the band's bed {:.1} dB (a knock's ring {:.1}); answered at {t0:.1} s, the wheel from {:.1} s: pulls at {:?} s, the loudest {:+.1} dB over the bed; the door gave {:.2} s after the answer, {:+.1} dB in the band",
        db(bed),
        db(bed_top),
        t0 + wait,
        pulls.iter().map(|p| ((p - t0) * 100.0).round() / 100.0).collect::<Vec<_>>(),
        db(pull_top / bed),
        gave - t0,
        db(gives / bed)
    );
    save("cell_wheel_4242_L1", &r.pcm, &[t0, t0 + wait, gave]);
    let want = (GIVE / 0.8).floor() as usize;
    assert!(pulls.len() >= want, "the wheel heard turning a pull at a time: {} pulls in {GIVE} s ({pulls:?})", pulls.len());
    assert!(gives > bed * 4.0, "the door giving is heard: {:+.1} dB", db(gives / bed));
}

/// What knocks at your cell, from its first knock to its having gone: what
/// was heard of it and when its prompts came and went, in seconds from its
/// going (from when it is first heard going)
struct Going {
    /// the cell's distance to the nearest lit lamp, metres
    lamp: f64,
    /// its knocks
    knocks: u32,
    /// the cell's bed before anything knocked, dB (the whole mix; in the band)
    bed: f64,
    bed_band: f64,
    /// its knocking before it went (unanswered; answered, it is answered at
    /// its first rap): its raps heard come in the band, and its loudest
    /// there over the bed
    knocking: Vec<f64>,
    knocking_band: f64,
    /// answered: anything heard come in the band from after your raps to
    /// its going that is not a pull at the wheel (its raps still to come
    /// were hushed)
    after_answer: Vec<f64>,
    /// the wheel let go (heard come in the band), if it had it
    let_go: Vec<f64>,
    /// its breaths going heard come in the band
    breaths: Vec<f64>,
    /// the loudest of its going over the bed (the whole mix; in the band)
    peak: f64,
    peak_band: f64,
    /// `[E] KNOCK` last shown, its going over (`Visit::Gone`), and the door
    /// to open shown
    knock_until: f64,
    gone: f64,
    open: f64,
    /// the graph's nodes in the cell's bed before anything knocked, and
    /// once its going is over (the fewest over a second of each), and the
    /// knocks' gains still held then
    nodes: (usize, usize),
    held: usize,
    /// held (let go): each pull against your hold, its loudest in the band
    /// over the bed (dB) and whether it is heard come
    strain: Vec<(f64, bool)>,
}

/// Sealed in a cell of seed 4242's Well (the one of the wheel's test),
/// standing in its middle facing the door, the fog up and its rush held
/// off: something knocks, and `how` decides: "unanswered", or "let go"
/// (answered at its first knock, the wheel held from its first pull until
/// it lets go). It goes; recorded as
/// `target/listen/cell_going_{how}_4242_L1.wav` (red marks: the fog up,
/// your answer, its going, its gone)
fn cell_going(how: &str) -> Going {
    use game::world::assembly::Stage;
    use game::world::cell_knock::Visit;
    seed_native(0xCE11_0013);
    let mut r = start(4242, 1);
    let camp = r.g.story.camp.as_ref().map(|c| c.tile);
    let cells = r.g.building.as_ref().unwrap().cells.clone();
    let ci = cells.iter().position(|c| Some(c.tile) != camp).expect("a cell");
    let (x, z) = cells[ci].tile;
    let (wx, wz) = (r.g.wx(x), r.g.wz(z));
    let h = r.g.floor_y_of(x, z);
    let door = r.g.cell_doors[ci].at;
    r.g.player.pos = engine::math::Vec3::new(wx, h + game::prelude::EYE, wz);
    r.g.player.yaw = (-(door.x - wx)).datan2(-(door.z - wz));
    r.g.player.pitch = 0.0;
    // (the lamp whose hum is heard in the cell: the nearest lit one of its
    // storey, `Game::hum_lamp`; how far it is from the door)
    let lamp = r.g.hum_lamp(wx, wz).map_or(f64::MAX, |(l, _)| (r.g.panels[l].wx - door.x).dhypot(r.g.panels[l].wz - door.z));
    r.g.turn_cell_wheel(ci, true);
    r.g.assembly.t = 1e6;
    // (the wheel's own turn, then the cell's bed; the graph's nodes over its
    // last second, the fewest: what stays when nothing is in flight)
    play(&mut r, 4.0, |_| {});
    let mut nodes_before = usize::MAX;
    for _ in 0..60 {
        play(&mut r, 1.0 / 60.0, |_| {});
        nodes_before = nodes_before.min(r.ac.offline_nodes().expect("an offline context"));
    }
    let t_fog = r.pcm.len() as f64 / 2.0 / SR;
    {
        let a = &mut r.g.assembly;
        a.stage = Stage::Crest;
        a.y = h - 2.0;
        a.crest = a.y;
        a.t = 90.0;
        a.count = 1;
    }
    let shown = |g: &Game, text: &str| {
        let p = g.player.pos;
        g.interactables.iter().any(|i| i.prompt == text && i.pos.distance_to_squared(&p) < i.r * i.r && (i.enabled)(g))
    };
    let (mut answered, mut held) = (None, false);
    let (mut going, mut gone, mut open, mut knock_until) = (None, None, None, t_fog);
    let mut pulls: Vec<f64> = vec![];
    // (the pulls against your hold: E kept down since a frame before)
    let mut held_pulls: Vec<f64> = vec![];
    let mut pull_t = 0.0;
    let mut nodes_after = usize::MAX;
    let mut t = t_fog;
    while gone.is_none_or(|g| t < g + 1.5) && t < t_fog + 60.0 {
        play(&mut r, 1.0 / 60.0, |g| {
            g.assembly.sound_t = 1e9;
            // (what the last frame did began as that frame began)
            let before = t - 1.0 / 60.0;
            if g.assembly.door.visit == Visit::Trying && g.assembly.door.pull_t > pull_t {
                pulls.push(before);
                if held {
                    held_pulls.push(before);
                }
            }
            pull_t = g.assembly.door.pull_t;
            if shown(g, "[E] KNOCK") {
                knock_until = t;
            }
            if how == "let go" {
                if answered.is_none() && g.assembly.door.visit == Visit::Knocking {
                    g.answer_the_door(ci);
                    answered = Some(t);
                }
                // (held as a player holds it: a press once it shows, E kept down)
                if answered.is_some() && !held && g.cell_wheel_tried(ci) {
                    g.hold_the_wheel(ci);
                    g.keys.insert("KeyE".into());
                    held = true;
                }
            }
            let visit = g.assembly.door.visit;
            if visit == Visit::Going && going.is_none() {
                going = Some(before);
            }
            if visit == Visit::Gone && gone.is_none() {
                gone = Some(before);
            }
            if going.is_some() && open.is_none() && shown(g, "[E] OPEN THE DOOR") {
                open = Some(before);
            }
            t += 1.0 / 60.0;
        });
        if gone.is_some_and(|g| t > g + 0.5) {
            nodes_after = nodes_after.min(r.ac.offline_nodes().expect("an offline context"));
        }
    }
    r.g.keys.remove("KeyE");
    let (going, gone) = (going.expect("it went"), gone.expect("its going was over"));
    let open = open.expect("the door to open came back");
    let marks: Vec<f64> = [Some(t_fog), answered, Some(going), Some(gone)].into_iter().flatten().collect();
    save(&format!("cell_going_{}_4242_L1", how.replace(' ', "_")), &r.pcm, &marks);
    let band = band_passed(&r.pcm, KNOCK_BAND.0, KNOCK_BAND.1);
    let (w, wb) = (windows(&r.pcm), windows(&band));
    let k = |s: f64| ((s / 0.05) as usize).min(w.len());
    // the cell's bed: sealed, its wheel's turn over, before anything knocked
    let (bed, bed_band) = (median(&w[k(1.5)..k(t_fog)]), median(&wb[k(1.5)..k(t_fog)]));
    let peak = |w: &[f64], a: f64, b: f64| w[k(a)..k(b)].iter().copied().fold(0.0, f64::max);
    let from = |o: Vec<f64>| o.into_iter().map(|x| x - going).collect::<Vec<f64>>();
    let knocked_to = going - 0.05;
    // (after your three raps, which end within 1.1 s of the answer)
    let after_answer = answered.map_or(vec![], |a| {
        onsets(&band, a + 1.2, going - 0.05, bed_band * 4.0)
            .into_iter()
            .filter(|o| !pulls.iter().any(|p| o - p > -0.05 && o - p < 0.35))
            .collect()
    });
    let heard = onsets(&band, going - 0.05, gone, bed_band * 4.0);
    // each pull against your hold: its loudest in the band over the bed, and
    // whether it is heard come
    let strain: Vec<(f64, bool)> = held_pulls
        .iter()
        .map(|&p| (db(peak(&wb, p, p + 0.45) / bed_band), !onsets(&band, p - 0.05, p + 0.4, bed_band * 4.0).is_empty()))
        .collect();
    let split = if answered.is_some() { 1.min(heard.len()) } else { 0 };
    Going {
        lamp,
        knocks: r.g.assembly.door.knocks,
        bed: db(bed),
        bed_band: db(bed_band),
        knocking: if answered.is_none() { from(onsets(&band, t_fog - 0.05, knocked_to, bed_band * 4.0)) } else { vec![] },
        knocking_band: if answered.is_none() { db(peak(&wb, t_fog, knocked_to) / bed_band) } else { f64::NAN },
        after_answer: from(after_answer),
        let_go: from(heard[..split].to_vec()),
        breaths: from(heard[split..].to_vec()),
        peak: db(peak(&w, going, gone) / bed),
        peak_band: db(peak(&wb, going, gone) / bed_band),
        knock_until: knock_until - going,
        gone: gone - going,
        open: open - going,
        nodes: (nodes_before, nodes_after),
        held: r.g.audio.cell_knocks.len(),
        strain,
    }
}

/// What knocks at your cell is heard, at the door beside the cell's own
/// lamp, as its prompts show (`MILESTONES.md` 13; `world::cell_knock`).
/// Measured where it carries over the lamp's hum, in `KNOCK_BAND`, against
/// the cell's bed before anything knocked (heard come: 12 dB over the
/// band's bed in 10 ms):
/// - its knocking: a rap of every knock heard come, its loudest 12 dB over
///   the bed (the knuckle's click and the leaf's ring of `Soundscape::knock`);
/// - left unanswered, `[E] KNOCK` shown until it is heard going, and its
///   going (not steps: something wet drawn off the door and away), three
///   breaths or more each heard come, the loudest 12 dB over the bed;
/// - answered and held until it lets go: nothing heard knock after your
///   raps (its raps still to come hushed); each of its pulls against your
///   hold heard come, 12 dB over the bed (the spokes' creak of steel under
///   load: the rest of the strain, a 700 Hz creak and the bolts' thud, is
///   under the hum: code review 4b); its hold heard slipping from the
///   wheel, and then its going;
/// - the door to open shown only after the last breath heard, once its
///   going has died away;
/// - once it has gone, nothing of it left in the graph: as many nodes as in
///   the cell's bed before it knocked, no knock's gain held (each held one
///   kept its knock's voice, rendered every quantum for the rest of the
///   run: code review 4).
///
/// With the going's sounds at gain 0 this fails, as with the knock's click
/// and ring at gain 0, or its raps not hushed by your answer, or its
/// knocks' gains kept after its going, or the strain's creak at gain 0
/// (`sys::WHEEL_STRAIN`).
#[test]
fn what_knocks_is_heard_going() {
    use game::world::cell_knock::{GOING_AFTER, GOING_BREATHS};
    for how in ["unanswered", "let go"] {
        let g = cell_going(how);
        let r = |v: &[f64]| v.iter().map(|x| (x * 100.0).round() / 100.0).collect::<Vec<_>>();
        println!(
            "a cell on the Well {:.1} m from a lit lamp, {how}, {} knocks: the bed {:.1} dB ({:.1} in {}-{} Hz); its knocking {:+.1} dB in the band, raps heard come at {:?} s; after your answer {:?}; its pulls against your hold {:?} dB in the band (heard come: {:?}); its going {:+.1} dB over the bed ({:+.1} in the band), the hold slipping at {:?} s, {} of its {GOING_BREATHS} breaths heard come at {:?} s; [E] KNOCK last shown at {:.2} s, gone at {:.2} s, the door to open at {:.2} s; the graph {} nodes before, {} once gone ({} knocks' gains held)",
            g.lamp,
            g.knocks,
            g.bed,
            g.bed_band,
            KNOCK_BAND.0,
            KNOCK_BAND.1,
            g.knocking_band,
            r(&g.knocking),
            r(&g.after_answer),
            g.strain.iter().map(|s| (s.0 * 10.0).round() / 10.0).collect::<Vec<_>>(),
            g.strain.iter().map(|s| s.1).collect::<Vec<_>>(),
            g.peak,
            g.peak_band,
            r(&g.let_go),
            g.breaths.len(),
            r(&g.breaths),
            g.knock_until,
            g.gone,
            g.open,
            g.nodes.0,
            g.nodes.1,
            g.held
        );
        assert!(g.lamp <= 6.0, "{how}: the cell beside its lamp ({:.1} m)", g.lamp);
        assert!(g.breaths.len() >= 3, "{how}: its going heard, breath by breath: {:?}", g.breaths);
        assert!(g.peak_band >= 12.0, "{how}: its going heard over the hum: {:+.1} dB", g.peak_band);
        if how == "let go" {
            assert!(g.after_answer.is_empty(), "{how}: answered, it knocks no more: {:?}", g.after_answer);
            assert!(g.strain.len() >= 3, "{how}: it pulls against your hold: {:?}", g.strain);
            assert!(
                g.strain.iter().all(|&(peak, came)| came && peak >= 12.0),
                "{how}: each pull against your hold heard over the hum: {:?}",
                g.strain
            );
            assert_eq!(g.let_go.len(), 1, "{how}: its hold heard slipping: {:?}", g.let_go);
            assert!(g.breaths[0] >= GOING_AFTER - 0.1, "{how}: its going after it let go: {:?}", g.breaths);
        } else {
            assert!(g.knocking_band >= 12.0, "{how}: its knocking heard over the hum: {:+.1} dB", g.knocking_band);
            assert!(g.knocking.len() as u32 >= g.knocks, "{how}: a rap of each of its {} knocks heard come: {:?}", g.knocks, g.knocking);
            assert!(g.knock_until >= -0.05, "{how}: its knock to answer until it is heard going ({:.2} s)", g.knock_until);
        }
        let last = g.breaths.last().copied().unwrap_or(f64::INFINITY);
        assert!(g.open > last, "{how}: the door to open no sooner than its last breath heard ({:.2} s, the breath at {last:.2} s)", g.open);
        assert!(g.open >= g.gone, "{how}: the door to open once it has gone ({:.2} s, gone {:.2} s)", g.open, g.gone);
        assert_eq!(g.held, 0, "{how}: once it has gone, no knock's gain held");
        assert!(g.nodes.1 <= g.nodes.0, "{how}: once it has gone, the graph as it was ({} nodes, {} before)", g.nodes.1, g.nodes.0);
    }
}

#[test]
fn the_hound_is_heard() {
    // a hound 9 m ahead, held while the room's bed is measured; then it is
    // told where you are: its bay, then its nails and its panting as it runs
    let mut r = start(4242, 6);
    hold_creatures(&mut r.g);
    let ei = {
        let g = &mut r.g;
        let f = g.player.fwd();
        let (x, z) = (g.player.pos.x + f.x * 9.0, g.player.pos.z + f.z * 9.0);
        let (tx, tz) = (g.tx(x), g.tz(z));
        let ei = g.add_entity("hound", tx, tz, 0);
        g.entities[ei].g.set_pos(x, 0.0, z);
        ei
    };
    play(&mut r, 5.0, |g| g.entities[ei].freeze = 1e9);
    let before = r.pcm.len() / 2;
    let mut told = false;
    play(&mut r, 4.0, |g| {
        g.entities[ei].freeze = 0.0;
        if !told {
            let p = g.player.pos;
            g.creature_alert(ei, p.x, p.z);
            told = true;
        }
    });
    let log: Vec<String> =
        r.g.creature(ei).map_or_default(|c| c.brain.log.iter().map(|x| format!("{:.1} {} ({})", x.0, x.2.name(), x.3)).collect());
    println!("hound log: {log:?}; d {:.1}", r.g.creature(ei).map_or(-1.0, |c| c.brain.last.dist));
    let w = windows(&r.pcm);
    let b = before / WIN;
    let calm = median(&w[40..b]);
    let peak = w[b..(b + 40).min(w.len())].iter().copied().fold(0.0, f64::max);
    let after = event_energy(&w[(b + 30).min(w.len())..], calm);
    println!("hound: bed {:.1} dB, bay {:.1} dB (+{:.1} dB), its run {after:.3} over the bed", db(calm), db(peak), db(peak / calm));
    save("hound_4242_L6", &r.pcm, &[before as f64 / SR]);
    assert!(peak > calm * 4.0, "the bay should stand 12 dB over the quiet before it");
    assert!(after > 0.0, "its nails and its panting are heard as it runs");
}

/// The one behind the glass is heard as glass, at its window, by you
/// standing before it: the pane's tick (a knock and its ring), the creak
/// under its weight, wet skin squeaking on the pane, the long groan of the
/// glass bowing in; and its wet raincoat rustling. Each stands over the
/// room's bed where it falls.
#[test]
fn the_one_behind_the_glass_is_heard_as_glass() {
    let mut r = start(4242, 7);
    hold_creatures(&mut r.g);
    // behind a window of this floor (forced where the floor's coin said no),
    // you before it
    let ei = game::entities::glass::showcase(&mut r.g, 3.0).expect("no window on 4242's level 7");
    play(&mut r, 3.0, |_| {});
    let mut marks = vec![];
    let mut heard = vec![];
    for (what, secs) in [("tick", 1.0), ("creak", 2.0), ("squeak", 2.0), ("groan", 3.5), ("rustle", 2.0)] {
        let from = r.pcm.len() / 2;
        marks.push(from as f64 / SR);
        game::entities::glass::call(&mut r.g, ei, what);
        play(&mut r, secs, |_| {});
        heard.push((what, from, r.pcm.len() / 2));
    }
    save("glass_4242_L7", &r.pcm, &marks);
    // each in its own band, its loudest 50 ms against the room's median there
    let quiet = (marks[0] / 0.05) as usize;
    let mut ups = vec![];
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
        println!("glass: {what} {up:+.1} dB over the room at {lo:.0}-{hi:.0} Hz");
        ups.push((what, up));
    }
    for (what, up) in ups {
        assert!(up > 6.0, "its {what} is not heard over the room (6 dB)");
    }
}

/// The one in the corner hums, low, its back to you 7 m ahead: in its band
/// the hum stands 3 dB over the room, against the same room once it has
/// stopped, so its stopping is heard. (That it stops when it is about to
/// turn is its brain's: `creatures_rules`.)
#[test]
fn the_one_in_the_corner_hums() {
    // (in the tunnels, under jar lamps; and in a hall under the high-bays,
    // whose ballasts are the heaviest bed it hums over: F13's lore check)
    for (seed, level) in [(4242u32, 6), (4242, 5)] {
        corner_hums(seed, level);
    }
}

fn corner_hums(seed: u32, level: i32) {
    // the per-frame stream seeded: its notes wander on it (unseeded, the
    // test heard another hum with the clock and with the tests before it);
    // `LISTEN_NATIVE` shifts it, to see the spread
    let shift: u64 = std::env::var("LISTEN_NATIVE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    seed_native(0xC04E + shift * 1_000_003);
    let mut r = start(seed, level);
    hold_creatures(&mut r.g);
    let ei = {
        let g = &mut r.g;
        let f = g.player.fwd();
        let (x, z) = (g.player.pos.x + f.x * 7.0, g.player.pos.z + f.z * 7.0);
        let (tx, tz) = (g.tx(x), g.tz(z));
        let ei = g.add_entity("corner", tx, tz, 0);
        g.entities[ei].g.set_pos(x, 0.0, z);
        // its back to you
        g.entities[ei].yaw = g.player.yaw + std::f64::consts::PI;
        let c = g.creature_mut(ei).unwrap();
        c.ease.insert("humming", 1.0);
        c.ease.insert("turn_in", 1e9);
        ei
    };
    play(&mut r, 3.0, |g| g.entities[ei].freeze = 1e9);
    let hum_from = r.pcm.len() / 2;
    play(&mut r, 8.0, |g| g.entities[ei].freeze = 0.0);
    // then it is still (frozen: no voice), and the hum stops
    let hum_to = r.pcm.len() / 2;
    play(&mut r, 4.0, |g| g.entities[ei].freeze = 1e9);
    // (the room as it is once the hum stops, in the hum's band, a man's
    // voice and its overtones: against the level's first seconds over the
    // whole mix, it had passed on the director's heartbeat while its rest
    // read to the director as a search, and the hum itself, a soft
    // triangle under the lamps' 120 Hz, added nothing; E10)
    // (its band, a critical band about its notes: a tone is heard over the
    // room's own lines there when it adds as much as they hold: its notes
    // against the room's loudest there, each the loudest tenth of its half
    // seconds, since it breathes between some, now and then three times
    // running)
    let humming = quantile(&band_power(&r.pcm, hum_from + SR as usize, hum_to, 150.0, 225.0), 0.9);
    let stopped = quantile(&band_power(&r.pcm, hum_to + SR as usize / 2, r.pcm.len() / 2, 150.0, 225.0), 0.9);
    let up = 10.0 * (humming / stopped).dlog10();
    let under = r.g.hum_lamp(r.g.player.pos.x, r.g.player.pos.z).map(|(p, _)| r.g.panels[p].kind);
    println!(
        "corner, seed {seed} L{level} (the hum's lamp {under:?}): at 150-225 Hz the room is {up:+.1} dB while it hums, against once it stops"
    );
    save(&format!("corner_{seed}_L{level}"), &r.pcm, &[hum_from as f64 / SR, hum_to as f64 / SR]);
    assert!(up > 3.0, "its hum should stand 3 dB over the room in its band, and be heard to stop");
    assert_eq!(r.g.creature(ei).map(|c| c.brain.mode), Some(game::entities::brain::Mode::Hold), "it left its corner");
}

/// The Reader whispers as it reads: fast and without a voice, a room's
/// width off, over the room's bed; it does not stop while it does not see
/// you (its back to you, you still).
#[test]
fn the_reader_whispers() {
    let mut r = start(4242, 6);
    hold_creatures(&mut r.g);
    let ei = {
        let g = &mut r.g;
        let f = g.player.fwd();
        let (x, z) = (g.player.pos.x + f.x * 5.0, g.player.pos.z + f.z * 5.0);
        let (tx, tz) = (g.tx(x), g.tz(z));
        let ei = g.add_entity("reader", tx, tz, 0);
        g.entities[ei].g.set_pos(x, 0.0, z);
        // its back to you, reading where it stands
        g.entities[ei].yaw = g.player.yaw + std::f64::consts::PI;
        let now = g.perf_t;
        let c = g.creature_mut(ei).unwrap();
        c.ease.insert("idle_for", 1e9);
        c.brain.set(game::entities::brain::Mode::Idle, "the test has it read", now);
        ei
    };
    play(&mut r, 4.0, |g| g.entities[ei].freeze = 1e9);
    let bed_end = r.pcm.len() / 2;
    play(&mut r, 8.0, |g| g.entities[ei].freeze = 0.0);
    // (it comes in runs of syllables: over the room's high band most of the
    // time it reads, not every moment)
    let w = windows_band(&r.pcm, 2600.0, 4800.0);
    let b = bed_end / WIN;
    let bed = median(&w[40..b]);
    let whisper = quantile(&w[b + 20..], 0.75);
    println!("reader: bed at 2.6–4.8 kHz {:.1} dB, whispering {:.1} dB (+{:.1})", db(bed), db(whisper), db(whisper / bed));
    save("reader_4242_L6", &r.pcm, &[bed_end as f64 / SR]);
    assert!(whisper > bed * 2.0, "its whisper should stand 6 dB over the room at 2.6–4.8 kHz");
    assert_eq!(r.g.creature(ei).map(|c| c.brain.mode), Some(game::entities::brain::Mode::Idle), "it stopped reading");
}

/// The vending machine is heard (`docs/design/VENDING.md`, V4): standing 1.5 m
/// before a lit one, its hum (its ballast's 120 Hz series, its buzz and its
/// fan) rises over the room, and stops when it goes dark and when a coin
/// buys its silence; its coin ringing down into the cup and a shove's bang
/// stand out of the bed. With the hum's gain at 0, this fails.
#[test]
fn the_vending_machine_is_heard() {
    use game::core_props::vending::model::D;
    use game::core_props::vending::rules::Verb;
    seed_native(0x7E2D_0001);
    // a floor with a lit machine
    let found = [(4242u32, 9), (4242, 6), (4242, 5), (4242, 4), (77, 4), (77, 6)].into_iter().find_map(|(seed, level)| {
        let r = start(seed, level);
        let i = r.g.vending.iter().position(|m| m.powered)?;
        Some((r, i, seed, level))
    });
    let (mut r, i, seed, level) = found.expect("a floor with a lit vending machine");
    for e in &r.g.entities {
        e.g.remove_from_parent();
    }
    r.g.entities.clear();
    // no rhythm while it is measured: lit until it is put out
    r.g.vending[i].state.rhythm = (1e9, 0.0, 0.0);
    let stand = |g: &mut Game| {
        let m = &g.vending[i];
        let p = m.world(0.0, 0.0, D / 2.0 + 1.5);
        g.player.pos.x = p.x;
        g.player.pos.z = p.z;
        g.player.yaw = m.yaw();
    };
    stand(&mut r.g);
    let at = r.pcm.len();
    play(&mut r, 8.0, stand);
    let lit_part = r.pcm[at..].to_vec();
    // dark: its rhythm's dark beat
    r.g.vending[i].state.rhythm = (0.001, 1e9, 0.0);
    play(&mut r, 1.0, stand);
    let at = r.pcm.len();
    play(&mut r, 6.0, stand);
    let dark_part = r.pcm[at..].to_vec();
    let band = |pcm: &[f32]| median(&windows_band(pcm, 220.0, 520.0)[20..]);
    let (lit, dark) = (band(&lit_part), band(&dark_part));
    println!(
        "seed {seed} L{level}, 1.5 m before it: its hum's band {:.1} dB lit, {:.1} dB dark ({:+.1} dB)",
        db(lit),
        db(dark),
        db(lit / dark)
    );
    assert!(lit / dark >= 1.6, "its hum is heard over the room: only {:+.1} dB", db(lit / dark));
    // lit again; the coin rings down; then the bang
    r.g.vending[i].state.rhythm = (1e9, 0.0, 0.0);
    play(&mut r, 1.5, stand);
    let at = r.pcm.len();
    r.g.player.coins = 0;
    r.g.vending_use(i, Verb::CoinReturn);
    play(&mut r, 3.0, stand);
    let ring = windows_band(&r.pcm[at..], 2500.0, 7000.0);
    let (peak, bed) = (ring.iter().copied().fold(0.0, f64::max), median(&ring));
    println!("  the coin's ring peaks {:+.1} dB over its band's bed", db(peak / bed));
    assert!(peak / bed >= 3.0, "the coin is heard ringing down: {:+.1} dB", db(peak / bed));
    let at = r.pcm.len();
    r.g.vending_use(i, Verb::Rock);
    play(&mut r, 1.5, stand);
    let bang = windows(&r.pcm[at..]);
    let (peak, bed) = (bang.iter().copied().fold(0.0, f64::max), median(&windows(&lit_part)));
    println!("  a shove's bang peaks {:+.1} dB over the room", db(peak / bed));
    assert!(peak / bed >= 3.0, "the bang stands out: {:+.1} dB", db(peak / bed));
    save(&format!("vending_{seed}_L{level}"), &r.pcm, &[]);
}

/// Your voice on the way in (`modes::tunnel_voice`, `docs/design/WAY_IN.md`):
/// in the tunnel, a few seconds after your hands are yours, the first line
/// of what you know of her, standing over the place (the bars' hum, a car
/// behind the glass, your steps) and never clipping.
/// `target/listen/way_in_voice_4242.wav` is for a person's ears.
#[test]
fn the_way_in_is_your_voice_over_the_hum_and_the_cars() {
    let mut r = start(4242, 1);
    r.g.debug_tunnel(game::modes::tunnel::START, 0.0, false);
    // the place before you speak (the first line comes 1.6 s after your hands)
    play(&mut r, 1.4, |_| {});
    let at = r.pcm.len() / 2;
    play(&mut r, 9.0, |g| {
        g.keys.insert("KeyW".into());
    });
    let said = r.g.tunnel.as_ref().expect("in the tunnel").voice.said.clone();
    assert_eq!(said.first(), Some(&"walk_01"), "{said:?}");
    let w = windows_band(&r.pcm, 300.0, 3000.0);
    let bed = median(&w[4..at / WIN]);
    let voice = w[at / WIN..].iter().copied().fold(0.0, f64::max);
    let top = r.pcm.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
    save("way_in_voice_4242", &r.pcm, &[at as f64 / SR]);
    println!("{said:?}: {:.1} dB over the tunnel, peak {:.1} dBFS", db(voice / bed), db(top));
    assert!(voice > bed * 4.0, "your voice should stand 12 dB over the tunnel ({:.1} dB)", db(voice / bed));
    assert!(top < 0.95, "no clipping ({:.1} dBFS)", db(top));
}

/// Your steps on each floor (FACILITY F13: bar grating on a catwalk), eight
/// at a walk, each to its own WAV for a person to hear: a step stands out of
/// its floor's bed, and the grating's is brighter than concrete's (its ring,
/// 1-3 kHz, over the bed's) and no louder than 4 dB over it
#[test]
fn steps_sound_their_floor() {
    let mut peaks = vec![];
    let mut rings = vec![];
    for surf in ["concrete", "grating", "carpet", "tile"] {
        seed_native(0x57E9);
        let mut r = start(4242, 7);
        // (quiet first, the bed alone)
        play(&mut r, 1.0, hold_creatures);
        let from = r.pcm.len() / 2;
        let mut k = 0;
        play(&mut r, 4.0, |g| {
            hold_creatures(g);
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
        let ring = at_steps(&windows_band(&r.pcm[from * 2..], 1000.0, 3000.0)) / median(&windows_band(&r.pcm[..from * 2], 1000.0, 3000.0));
        println!("{surf}: bed {:.1} dB, a step {:.1} dB, its 1-3 kHz over the bed's {:.1} dB", db(bed), db(peak), db(ring));
        save(&format!("steps_{surf}"), &r.pcm, &[1.0]);
        // (a carpet's step is soft: 3.5 dB over the bed and more)
        assert!(peak > bed * 1.5, "{surf}: a step is not heard over its floor's bed");
        peaks.push((surf, peak));
        rings.push((surf, ring));
    }
    let of = |v: &[(&str, f64)], k: &str| v.iter().find(|(s, _)| *s == k).map_or(0.0, |x| x.1);
    assert!(of(&rings, "grating") > of(&rings, "concrete"), "the grating rings no brighter than concrete");
    // (4 dB: 1.585 times)
    assert!(of(&peaks, "grating") < of(&peaks, "concrete") * 1.585, "the grating's step is too loud");
}

/// Under a lamp of each kind its own hum (FACILITY F13), to a WAV each for a
/// person to hear: a tube's ballast with its buzz; a mercury high-bay's
/// heavier and lower (more of its weight under 300 Hz against its buzz,
/// 2-5 kHz, than a tube's); a filament jar lamp's faint, under a tube's
#[test]
fn each_lamp_hums_its_own() {
    use game::base::records::Lamp;
    let mut got = vec![];
    for (kind, seed, level) in [(Lamp::Tube, 4242u32, 4), (Lamp::HighBay, 4242, 5), (Lamp::Bulkhead, 4242, 6)] {
        seed_native(0x4A11);
        let mut r = start(seed, level);
        let Some(p) = r.g.panels.iter().find(|p| p.kind == kind && !p.dead && !p.switched_off && p.bright > 0.5).cloned() else {
            panic!("{kind:?}: no lit lamp of its kind on seed {seed} L{level}");
        };
        let y = r.g.floor_y_at(p.wx, p.wz) + 1.6;
        let at = engine::math::Vec3::new(p.wx + 0.3, y, p.wz + 0.3);
        play(&mut r, 2.0, |g| {
            hold_creatures(g);
            g.player.pos = at;
        });
        let from = r.pcm.len();
        play(&mut r, 3.0, |g| {
            hold_creatures(g);
            g.player.pos = at;
        });
        let pcm = &r.pcm[from..];
        let low = median(&windows_band(pcm, 100.0, 300.0));
        let buzz = median(&windows_band(pcm, 2000.0, 5000.0));
        let all = median(&windows(pcm));
        println!(
            "{kind:?}: the mix {:.1} dB, under 300 Hz {:.1} dB, its buzz {:.1} dB, low over buzz {:.1} dB",
            db(all),
            db(low),
            db(buzz),
            db(low / buzz)
        );
        save(&format!("hum_{kind:?}").to_lowercase(), &r.pcm, &[2.0]);
        got.push((kind, low, buzz));
    }
    let of = |k: Lamp| got.iter().find(|g| g.0 == k).map(|g| (g.1, g.2)).unwrap_or((0.0, 1.0));
    let (tube, bay, bulk) = (of(Lamp::Tube), of(Lamp::HighBay), of(Lamp::Bulkhead));
    assert!(bay.0 / bay.1 > tube.0 / tube.1 * 1.5, "the high-bay's hum no heavier than a tube's");
    assert!(bulk.0 < tube.0, "the filament's sing no fainter than a tube's ballast");
}

/// The way in's door, shut behind you (W14): the slam as you come through —
/// a sound from behind you, a metre off, the body's catch of breath
/// answering it — and the latch tried and not giving. Above the bed both,
/// and each fails with its sound at gain 0. No person has listened to them.
#[test]
fn the_way_ins_door_slams_and_rattles() {
    seed_native(0xCE11_0014);
    let mut r = start(4242, 1);
    // the door a metre behind the player, as the way in leaves it
    let (x, z) = (r.g.player.pos.x - 1.0, r.g.player.pos.z);
    let h = r.g.player.pos.y - game::prelude::EYE;
    r.g.player.yaw = 0.0;
    r.g.way_in_door = Some(engine::math::Vec3::new(x, h, z));
    play(&mut r, 3.0, |_| {});
    let w = windows(&r.pcm);
    let bed = median(&w[30..]);
    let marks = vec![3.0];
    // the slam: the door's own sound, played from the door as the entry does
    r.g.play_from(x, h + 1.0, z, 6.0, 1.0, 0.0, |g| g.sfx_door_slam());
    play(&mut r, 1.2, |_| {});
    let w = windows(&r.pcm);
    let slam = w[60..].iter().copied().fold(0.0f64, |m, v| m.max(v));
    // the rattle: the latch tried and not giving, at the door
    let t1 = r.pcm.len() as f64 / 2.0 / SR;
    r.g.play_from(x, h + 1.1, z, 3.0, 1.0, 0.0, |g| g.sfx_door_rattle());
    play(&mut r, 1.2, |_| {});
    let w = windows(&r.pcm);
    let i = (t1 / 0.05) as usize;
    let rattle = w[i..].iter().copied().fold(0.0f64, |m, v| m.max(v));
    println!("the slam {:.1} dB over the bed, the rattle {:.1} dB", db(slam / bed), db(rattle / bed));
    save("way_in_door_4242_L1", &r.pcm, &marks);
    assert!(slam > bed * 3.0, "the slam is heard: {:.1} dB over the bed", db(slam / bed));
    assert!(rattle > bed * 2.5, "the rattle is heard: {:.1} dB over the bed", db(rattle / bed));
    // the slam answers as a sudden sound: the body's catch of breath is the
    // asides' own tests' (`tests/asides.rs`)
}

/// A car passes you on the way in (W15, the road's traffic): the pass is the
/// kind's own note with the Doppler of its passing — the engine's tone a
/// step up as it comes and down as it goes (at lane speed past the glass's
/// distance, about a semitone), the tyres' hiss and the body's rush under
/// it, the whole a few seconds. The note's fall is measured in the band
/// under 130 Hz (the engine's own), the low half against the high: the
/// second half of the pass sits lower than the first. `target/listen/
/// car_pass_4242.wav` is for a person's ears. No person has listened.
#[test]
fn a_car_passes_with_its_own_note_and_the_doppler() {
    seed_native(0xC5A2_0015);
    let mut r = start(4242, 1);
    r.g.debug_tunnel(game::modes::tunnel::START, 0.0, false);
    // walk on: the traffic runs its own schedule, and a pass sounds when a
    // car crosses you. Catch the first one's time on the clock.
    let mut at_pass = 0.0f64;
    let mut first = 0u32;
    play(&mut r, 18.0, |g| {
        g.keys.insert("KeyW".into());
        if at_pass == 0.0
            && let Some(t) = g.tunnel.as_ref()
            && t.sound.passed() > 0
        {
            at_pass = t.voice.clock;
            first = t.sound.passed();
        }
    });
    assert!(at_pass > 0.0, "no car passed in 18 s");
    // the pass's own 5 s, centred on the crossing (2 s before to 3 after:
    // it is heard before it is seen abreast and long after)
    let w0 = ((at_pass - 2.0).max(0.0) / 0.05) as usize;
    let w1 = ((at_pass + 3.0) / 0.05) as usize;
    let hi = windows_band(&r.pcm, 60.0, 250.0);
    let bed = median(&hi[..(w0.saturating_sub(6)).max(3)]);
    let peak = hi[w0..w1.min(hi.len())].iter().copied().fold(0.0f64, |m, v| m.max(v));
    // the engine's note: its frequency tracked through the pass (the band
    // 70-115 Hz's power-weighted centroid, 0.2 s windows at 5 Hz bins): a
    // step up as the car comes and down as it goes — the Doppler at lane
    // speed past the glass, about a semitone, laid into the sweep
    let centroid = |from: f64, to: f64| -> f64 {
        let (n, hop) = (9600usize, 4800usize);
        let hann: Vec<f64> = (0..n).map(|i| 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).dcos()).collect();
        let (mut cw, mut ce) = (0.0f64, 0.0f64);
        let mut at = (from * SR) as usize * 2;
        while at + n * 2 <= r.pcm.len() && at < (to * SR) as usize * 2 {
            let c = &r.pcm[at..at + n * 2];
            let x: Vec<f64> = (0..n).map(|i| (c[2 * i] + c[2 * i + 1]) as f64 * 0.5 * hann[i]).collect();
            for k in 14..=23 {
                let f = k as f64 * SR / n as f64;
                if !(70.0..115.0).contains(&f) {
                    continue;
                }
                let (mut re, mut im) = (0.0, 0.0);
                for (i, &v) in x.iter().enumerate() {
                    re += v * (2.0 * std::f64::consts::PI * (k * i) as f64 / n as f64).dcos();
                    im -= v * (2.0 * std::f64::consts::PI * (k * i) as f64 / n as f64).dsin();
                }
                let p = re * re + im * im;
                cw += f * p;
                ce += p;
            }
            at += hop * 2;
        }
        if ce > 1e-12 { cw / ce } else { 0.0 }
    };
    // (the pass's own sound: the approach's note at its loudest — the
    // first moments, before the one-shot's decay — then the receding's,
    // past the closest approach)
    let t_start = at_pass + 0.05;
    let t_end = at_pass + 0.7;
    let t_mid = at_pass + 1.35;
    let t_end2 = at_pass + 2.0;
    let early = centroid(t_start, t_end);
    let late = centroid(t_mid, t_end2);
    println!("pass {first} at {:.1} s: {:.1} dB over the bed; the note {:.0} Hz then {:.0} Hz", at_pass, db(peak / bed), early, late);
    if std::env::var("CENTROID_TRACE").is_ok() {
        let mut at = 0.0f64;
        while at < 4.0 {
            let c = centroid(at, at + 0.25);
            println!("  {:.2}-{:.2} s: {:.0} Hz", at, at + 0.25, c);
            at += 0.25;
        }
    }
    save("car_pass_4242", &r.pcm, &[at_pass]);
    assert!(peak > bed * 2.0, "the pass is heard ({:.1} dB over the bed)", db(peak / bed));
    assert!(early > 92.0 && late < early - 6.0, "the note did not fall across the pass ({early:.0} Hz then {late:.0} Hz)");
}
