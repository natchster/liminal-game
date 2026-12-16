//! The way in's sound (`docs/design/WAY_IN.md`, *The rules*): every sound
//! from the place. The bars' hum from the nearest bar and your steps on the
//! paint are `modes::tunnel`'s; here, the road's traffic behind the glass
//! (`jahamun::cars`: both lanes, the whole road — a car takes the road at
//! its lane's entry end and drives it; it sounds when it passes you, the
//! kind's own note with the Doppler of its passing; one every few seconds at
//! first, then fewer, then none by the voice's `quiet`,
//! `tunnel_voice::CARS_STOP`) and, once the door has changed, the air
//! breathing out of it, from where it stands. No draw from any stream: when
//! each car comes is a function of its counts.
use super::tunnel_voice::CARS_STOP;
use crate::prelude::*;

/// The open door's breath: how often, and from how far it is heard.
const AIR_EVERY: f64 = 7.0;
const AIR_FROM: f64 = 60.0;
/// The traffic stops taking the road this long before the quiet, that the
/// last pass falls before it (the road's whole length at lane speed)
const LAST_ENTRY: f64 = 37.0;

/// The way in's traffic and its clocks: both lanes, each its own count.
#[derive(Clone, Copy, Debug, Default)]
pub struct TunnelSound {
    /// each lane's clock when its next car takes the road, and how many
    /// have ([near, far])
    pub next_entry: [f64; 2],
    pub cars: [u32; 2],
    next_air: f64,
    /// how many cars have passed you (both lanes): the sound's own count,
    /// for a car heard to be a car seen
    pub passed: u32,
}

impl TunnelSound {
    /// How many cars have passed you
    pub fn passed(&self) -> u32 {
        self.passed
    }

    /// Start the road's traffic wherever the place is drawn (sound or not:
    /// a silent render's road still carries it): each lane's schedule
    /// begun, its cars already under way across the whole road — as many as
    /// the road's length holds at lane speed and the lane's own gaps — so a
    /// pass comes within the first seconds and none pops into being on the
    /// road (W15: a car is on the road from one end to the other)
    pub fn start(&mut self) {
        if self.next_entry[0] != 0.0 {
            return;
        }
        // the road's whole length at lane speed, in the lane's gaps
        let transit = (jahamun::cars::ROAD_Z1 - jahamun::cars::ROAD_Z0) / 13.6;
        for (li, base) in [(0usize, 5.0), (1, 9.0)] {
            let under = (transit / base) as u32;
            self.cars[li] = under;
            self.next_entry[li] = base * 0.7;
        }
    }
}

/// The cars already under way on a lane when the road is first drawn (the
/// schedule back-dated): each `(k, t_enter)`, the earliest entered the
/// longest ago. The road's whole length carries them, not just the view.
pub fn underway(lane: usize) -> Vec<(u32, f64)> {
    let base = if lane == 0 { 5.0 } else { 9.0 };
    let transit = (jahamun::cars::ROAD_Z1 - jahamun::cars::ROAD_Z0) / 13.6;
    let under = (transit / base) as u32;
    (1..=under).map(|k| (k, -((under - k) as f64) * base)).collect()
}

/// The lane's flow speed at the clock `t`, m/s: near enough the road's, a
/// slow function of the clock (no draw, and no car catches another up: the
/// cars entering seconds apart share it to a tenth)
pub fn flow(t: f64) -> f64 {
    13.6 + 0.7 * (t / 61.0).dsin()
}

/// Seconds from a lane's car `k` to the next at the clock `t`: about five
/// in the near lane at first, stretching as the road empties; the far
/// lane's rarer (the city's night one way, thinner the other).
pub fn car_gap(lane: usize, k: u32, t: f64) -> f64 {
    let base = if t < 50.0 { 5.0 } else { 5.0 + (t - 50.0).min(40.0) * 0.22 };
    let base = if lane == 0 { base } else { base * 1.8 };
    // (a fixed scatter, the golden ratio's: no two gaps alike, no draw)
    let f = (k as f64 * 0.618_034).fract();
    base * (0.7 + 0.6 * f)
}

impl Game {
    /// Once a frame on the way in: the road's traffic (each lane's cars
    /// taken onto the road at their entry ends as their times come — the
    /// mode places them, the set draws and drives them), the passes sound
    /// as they happen, and the door's breath.
    pub(crate) fn tunnel_sound(&mut self, clock: f64, feet: [f64; 3], open_door: Option<f64>) {
        // (the traffic runs sound or not — a silent render's road still
        // carries it: only the passes' sounding and the door's breath need
        // the audio)
        let Some(mut s) = self.tunnel.as_ref().map(|t| t.sound) else { return };
        let starting = s.next_entry[0] == 0.0;
        s.start();
        // the road first drawn: its cars already under way take it, each
        // from its lane's entry end at the time it entered (back-dated: none
        // pops into being mid-road)
        if starting {
            for (li, lane) in [jahamun::cars::Lane::Near, jahamun::cars::Lane::Far].into_iter().enumerate() {
                for (k, entered) in underway(li) {
                    let speed = flow(entered) + ((k * 13 + 5) % 11) as f64 * 0.02;
                    if let Some(t) = self.tunnel.as_mut() {
                        t.set.car_take_road(lane, k, speed, lane.entry(), entered, clock);
                    }
                }
            }
        }
        // (a car the clock ran past — the look into the tunnel holds it —
        // never happened: the road does not catch up in a burst, a car is on
        // it from end to end)
        for li in 0..2 {
            if s.next_entry[li] < clock - 1.0 && clock < CARS_STOP {
                s.next_entry[li] = clock + car_gap(li, s.cars[li] + 1, clock) * 0.5;
            }
        }
        if clock < CARS_STOP {
            for (li, lane) in [jahamun::cars::Lane::Near, jahamun::cars::Lane::Far].into_iter().enumerate() {
                if clock < CARS_STOP - LAST_ENTRY && clock >= s.next_entry[li] {
                    s.cars[li] += 1;
                    let k = s.cars[li];
                    s.next_entry[li] = clock + car_gap(li, k, clock);
                    // its own speed: the lane's flow at its entry and a
                    // hundredth of its own (no two cars alike, none catching
                    // another up)
                    let speed = flow(clock) + ((k * 13 + 5) % 11) as f64 * 0.02;
                    if let Some(t) = self.tunnel.as_mut() {
                        t.set.car_take_road(lane, k, speed, lane.entry(), clock, clock);
                    }
                }
            }
        }
        // the passes: each car that crossed your eye this frame (the set
        // drives them; the sound is each pass's own)
        let crossing = self.tunnel.as_mut().map(|t| t.set.update_cars(clock, feet[2]));
        if let Some(passes) = crossing {
            for (kind, lane, x, z) in passes {
                s.passed += 1;
                let k = if clock > CARS_STOP - 30.0 { 1.0 - (clock - (CARS_STOP - 30.0)) / 30.0 * 0.4 } else { 1.0 };
                if self.ac.is_some() {
                    self.car_pass_sound(kind, lane, x, z, feet, k);
                }
            }
        }
        if self.ac.is_some()
            && let Some(z) = open_door
            && clock >= s.next_air
            && (z - feet[2]).abs() < AIR_FROM
        {
            s.next_air = clock + AIR_EVERY;
            // air drawn out of the passage, cold, from behind the open leaf
            self.play_from(jahamun::DOOR_X - 0.6, 1.0, z, 3.0, 0.9, 0.0, |g| {
                g.noise_burst(2.6, 240.0, 0.6, 0.12, "lowpass", Some(140.0), 0.9, 0.0);
                g.noise_burst(1.8, 900.0, 2.0, 0.02, "bandpass", Some(600.0), 0.6, 0.5);
            });
        }
        if let Some(t) = self.tunnel.as_mut() {
            t.sound = s;
        }
    }

    /// A car passes you: the kind's own note, through the glass, the
    /// Doppler of its passing in two phases — the note a step up as it
    /// comes (approaching at lane speed past the glass's distance: about a
    /// semitone sharp) and down as it goes (a semitone flat of its rest),
    /// the shift at the closest approach, where the level peaks. The far
    /// lane is the farther side of the road, quieter and duller through it.
    fn car_pass_sound(&mut self, kind: jahamun::cars::Kind, lane: jahamun::cars::Lane, x: f64, z: f64, feet: [f64; 3], k: f64) {
        let far = lane == jahamun::cars::Lane::Far;
        let (gain, ref_dist) = if far { (0.55, 8.0) } else { (0.9, 8.0) };
        let _ = x;
        let _ = feet;
        self.play_from(lane.x(), 0.8, z, ref_dist, gain * k, 0.0, |g| match kind {
            // a petrol sedan: a four-cylinder's hum under the tyres' hiss
            // and the body's rush, sharp as it comes and flat as it goes
            jahamun::cars::Kind::Sedan | jahamun::cars::Kind::Taxi => {
                g.noise_burst(2.9, 520.0, 0.7, 0.16, "lowpass", Some(260.0), 1.1, 0.0);
                g.noise_burst(1.6, 1400.0, 1.2, 0.035, "bandpass", Some(700.0), 0.7, 0.4);
                g.blip(108.0, 1.3, "sine", 0.05, Some(102.0), 0.0, 0.0);
                g.blip(96.0, 1.6, "sine", 0.04, Some(88.0), 1.25, 0.0);
                g.blip(216.0, 1.3, "sine", 0.018, Some(204.0), 0.0, 0.0);
                g.blip(192.0, 1.6, "sine", 0.014, Some(176.0), 1.25, 0.0);
            }
            // an SUV: a diesel's lower note and its clatter, the bigger
            // body's rush
            jahamun::cars::Kind::Suv => {
                g.noise_burst(3.1, 480.0, 0.7, 0.19, "lowpass", Some(230.0), 1.1, 0.0);
                g.noise_burst(1.9, 1100.0, 1.4, 0.05, "bandpass", Some(520.0), 0.7, 0.4);
                g.blip(78.0, 1.4, "sawtooth", 0.045, Some(74.0), 0.0, 0.0);
                g.blip(68.0, 1.7, "sawtooth", 0.038, Some(62.0), 1.3, 0.0);
                // the clatter: a fast tick under the note
                for d in [0.4, 0.55, 0.7, 0.85, 1.0, 1.15, 1.3, 1.45, 1.6, 1.75, 1.9, 2.05, 2.2, 2.35] {
                    g.blip(1600.0, 0.03, "square", 0.025, None, d, 0.0);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_traffic_thins_out_and_the_last_pass_falls_before_the_quiet() {
        // the near lane's passes (the entries' gaps from the schedule; a
        // car enters at the far gate and passes the eye about 35 s later)
        let (mut t, mut k) = (0.0, 0u32);
        let mut passes = vec![];
        while t < CARS_STOP {
            k += 1;
            let g = car_gap(0, k, t);
            t += g;
            if t < CARS_STOP - LAST_ENTRY {
                passes.push(t + 35.0);
            }
        }
        let early: f64 = passes.iter().filter(|&&p| p < 45.0).copied().collect::<Vec<f64>>().windows(2).map(|w| w[1] - w[0]).sum::<f64>()
            / passes.iter().filter(|&&p| p < 45.0).count().saturating_sub(1).max(1) as f64;
        assert!((3.0..7.0).contains(&early), "early gaps {early}");
        assert!(passes.last().copied().unwrap_or(0.0) < CARS_STOP, "the last pass falls before the quiet");
        assert!(passes.len() > 8 && passes.len() < 26, "{} cars", passes.len());
        // the far lane rarer: its base is the near's by 1.8
        assert!(car_gap(1, 1, 0.0) > car_gap(0, 1, 0.0) * 1.5, "the far lane is the rarer");
        // the flow: near enough the road's, and its drift slow enough that
        // cars entering five seconds apart share it to a tenth (none
        // catching another up on the road)
        for t in (0..300).step_by(7) {
            let t = t as f64;
            assert!((12.5..15.0).contains(&flow(t)), "the flow out of band at {t}");
            assert!((flow(t) - flow(t + 5.0)).abs() < 0.12, "the flow drifts too fast at {t}");
        }
    }
}
