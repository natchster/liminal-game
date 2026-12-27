//! `update_ambient`, part 5: lobby props + the motion sensor and the rare
//! "it still works" fixtures. See `audio::ambient`
//! (mod.rs) for the overview.
use crate::audio::ambient::AmbMix;
use crate::prelude::*;

impl Game {
    /// Pay phone … plant, then the motion-sensor click.
    pub(crate) fn amb_props_lobby(&mut self, dt: f64, m: &AmbMix) {
        let eg = m.gain;
        let etm = m.timer_mul;
        // Pay phone ring: classic 2-tone double burst (< 24 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.pay_phone_ring_timer, |g| &g.pp.pay_phone_positions, 24.0, dt, m) {
            let ppg = 0.020 * eg * h.g;
            self.blip(950.0, 0.30, "sine", ppg, None, 0.0, h.pan);
            self.blip(1250.0, 0.30, "sine", ppg, None, 0.0, h.pan);
            self.blip(950.0, 0.30, "sine", ppg, None, 0.55, h.pan);
            self.blip(1250.0, 0.30, "sine", ppg, None, 0.55, h.pan);
            self.amb_timers.pay_phone_ring_timer = (50.0 + rnd() * 50.0) * etm;
            self.log_ambient("payphone-ring", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Transistor radio AM static (< 4 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.radio_static_timer, |g| &g.pp.radio_positions, 4.0, dt, m) {
            let rg = 0.010 * eg * h.g;
            self.noise_burst(0.3, 3800.0, 0.6, rg, "highpass", None, 0.0, h.pan);
            self.blip(360.0, 0.20, "sine", rg * 0.3, Some(340.0), 0.05, h.pan);
            self.amb_timers.radio_static_timer = (10.0 + rnd() * 12.0) * etm;
            self.log_ambient("radio-static", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Keychain jangle (< 2 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.keychain_jangle_timer, |g| &g.pp.keychain_positions, 2.0, dt, m) {
            let kcg = 0.008 * eg * h.g;
            for i in 0..3 {
                self.noise_burst(0.015, 3800.0 + rnd() * 600.0, 6.0, kcg * (0.6 + rnd() * 0.4), "bandpass", None, i as f64 * 0.02, h.pan);
            }
            self.amb_timers.keychain_jangle_timer = (20.0 + rnd() * 25.0) * etm;
            self.log_ambient("keychain-jangle", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Elevator button beep (< 6 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.elevator_beep_timer, |g| &g.pp.elevator_panel_positions, 6.0, dt, m) {
            let epg = 0.012 * eg * h.g;
            self.blip(1200.0, 0.15, "sine", epg, Some(900.0), 0.0, h.pan);
            self.amb_timers.elevator_beep_timer = (30.0 + rnd() * 30.0) * etm;
            self.log_ambient("elevator-beep", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Plant leaf rustle (< 3 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.plant_rustle_timer, |g| &g.pp.plant_positions, 3.0, dt, m) {
            let plg = 0.008 * eg * h.g;
            self.noise_burst(0.15, 800.0, 0.8, plg, "lowpass", None, 0.0, h.pan);
            self.amb_timers.plant_rustle_timer = (20.0 + rnd() * 20.0) * etm;
            self.log_ambient("plant-rustle", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Motion sensor click within 2 m, 5 s global cooldown
        if !m.hushed
            && self.perf_t - self.motion_sensor_last_click_t > 5.0
            && let Some(h) = self.prop_near(&self.pp.motion_sensor_positions, 2.0)
        {
            self.noise_burst(0.02, 5000.0, 4.0, 0.008 * eg, "highpass", None, 0.0, h.pan);
            self.motion_sensor_last_click_t = self.perf_t;
            self.log_ambient("motion-click", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
    }

    /// Speaker … broken phone.
    pub(crate) fn amb_props_rare_fixtures(&mut self, dt: f64, m: &AmbMix) {
        let eg = m.gain;
        let etm = m.timer_mul;
        // Ceiling speaker PA announcement: ding + garbled voice band + click (< 25 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.speaker_announce_timer, |g| &g.pp.speaker_positions, 25.0, dt, m) {
            let spk_gain = 0.020 * eg * h.g;
            self.blip(523.0, 0.4, "sine", spk_gain, None, 0.0, h.pan);
            self.blip(659.0, 0.5, "sine", spk_gain * 0.8, None, 0.20, h.pan);
            self.noise_burst(1.2, 700.0, 3.0, spk_gain * 0.4, "bandpass", Some(400.0), 0.70, h.pan);
            self.blip(1200.0, 0.03, "square", spk_gain * 0.5, None, 1.95, h.pan);
            self.amb_timers.speaker_announce_timer = (180.0 + rnd() * 180.0) * etm; // 3-6 min
            self.log_ambient("speaker-announce", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Fire alarm dying-battery beep (< 20 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.fire_alarm_beep_timer, |g| &g.pp.fire_alarm_positions, 20.0, dt, m) {
            let beep_gain = 0.014 * eg * h.g;
            self.blip(2400.0, 0.08, "square", beep_gain, None, 0.0, h.pan);
            self.amb_timers.fire_alarm_beep_timer = (300.0 + rnd() * 300.0) * etm; // 5-10 min
            self.log_ambient("fire-alarm-beep", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Phone ringing to no one: 450 + 480 Hz, twice (< 22 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.phone_ring_timer, |g| &g.pp.phone_positions, 22.0, dt, m) {
            let ring_gain = 0.018 * eg * h.g;
            for ring_rep in 0..2 {
                let t0 = ring_rep as f64 * 0.40;
                self.blip(450.0, 0.2, "sine", ring_gain, None, t0, h.pan);
                self.blip(480.0, 0.2, "sine", ring_gain * 0.85, None, t0, h.pan);
            }
            self.amb_timers.phone_ring_timer = (600.0 + rnd() * 600.0) * etm; // 10-20 min
            self.log_ambient("phone-ring", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // a lit vending machine near you turns a coil by itself (< 12 m;
        // docs/design/VENDING.md rule 8): its motor's whine from it, the spiral turning
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.vending_hum_timer, |g| &g.pp.vending_positions, 12.0, dt, m) {
            let _ = eg;
            self.vending_phantom(h.p);
            self.amb_timers.vending_hum_timer = (720.0 + rnd() * 780.0) * etm; // 12-25 min
            self.log_ambient("vending-hum", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Keycard reader phantom read (85% denied, 15% admitted; < 12 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.keycard_beep_timer, |g| &g.pp.keycard_reader_positions, 12.0, dt, m) {
            let beep_gain = 0.012 * eg * h.g;
            let is_success = rnd() < 0.15;
            if is_success {
                self.blip(400.0, 0.06, "square", beep_gain, None, 0.0, h.pan);
                self.blip(800.0, 0.08, "square", beep_gain * 0.9, None, 0.07, h.pan);
            } else {
                self.blip(800.0, 0.06, "square", beep_gain, None, 0.0, h.pan);
                self.blip(400.0, 0.08, "square", beep_gain * 0.9, None, 0.07, h.pan);
            }
            self.amb_timers.keycard_beep_timer = (120.0 + rnd() * 120.0) * etm; // 2-4 min
            self.log_ambient(if is_success { "keycard-beep-ok" } else { "keycard-beep" }, Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Cardboard box stack settling (< 10 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.cardboard_shift_timer, |g| &g.pp.cardboard_box_positions, 10.0, dt, m) {
            let shift_gain = 0.012 * eg * h.g;
            self.noise_burst(0.15, 800.0, 1.5, shift_gain * 0.6, "lowpass", Some(300.0), 0.0, h.pan);
            self.blip(120.0, 0.08, "sine", shift_gain * 0.5, Some(60.0), 0.10, h.pan);
            self.amb_timers.cardboard_shift_timer = (180.0 + rnd() * 180.0) * etm; // 3-6 min
            self.log_ambient("cardboard-shift", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Living plant rustle — "the leaves moved somehow" (< 8 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.living_plant_rustle_timer, |g| &g.pp.living_plant_positions, 8.0, dt, m) {
            let rustle_gain = 0.010 * eg * h.g;
            self.noise_burst(0.20, 2500.0, 1.2, rustle_gain * 0.8, "highpass", Some(1500.0), 0.0, h.pan);
            self.noise_burst(0.08, 3000.0, 1.5, rustle_gain * 0.5, "highpass", None, 0.15, h.pan);
            self.amb_timers.living_plant_rustle_timer = (240.0 + rnd() * 240.0) * etm; // 4-8 min
            self.log_ambient("living-plant-rustle", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Walkie-talkie static, garbled voice, the answer back (< 14 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.walkie_static_timer, |g| &g.pp.walkie_talkie_positions, 14.0, dt, m) {
            let static_gain = 0.014 * eg * h.g;
            self.blip(600.0, 0.03, "square", static_gain * 0.4, None, 0.0, h.pan);
            self.noise_burst(0.22, 2200.0, 1.4, static_gain, "bandpass", Some(1800.0), 0.04, h.pan);
            self.noise_burst(0.06, 3400.0, 3.0, static_gain * 0.6, "highpass", None, 0.26, h.pan);
            // 25% a tiny formant flicker suggests a distant voice
            if rnd() < 0.25 {
                self.noise_burst(0.14, 700.0, 8.0, static_gain * 0.5, "bandpass", Some(1100.0), 0.10, h.pan);
            }
            // 15%: extended garbled-voice sample
            if rnd() < 0.15 {
                let syllable_count = 3 + (rnd() * 2.0).floor() as i32;
                for sy in 0..syllable_count {
                    let syl_base = 400.0 + rnd() * 500.0;
                    let syl_end = syl_base * (0.7 + rnd() * 0.6);
                    let syl_dur = 0.10 + rnd() * 0.10;
                    let syl_delay = 0.35 + sy as f64 * (0.14 + rnd() * 0.10);
                    self.noise_burst(syl_dur, syl_base, 10.0, static_gain * 0.55, "bandpass", Some(syl_end), syl_delay, h.pan);
                }
                // end-of-transmission click
                self.blip(1400.0, 0.02, "square", static_gain * 0.35, None, 0.35 + syllable_count as f64 * 0.24, h.pan);
                // 10%: someone answers back 4–6 s later
                if rnd() < 0.10 {
                    let answer_delay = 4.0 + rnd() * 2.0;
                    let ans_syl_count = 2 + (rnd() * 2.0).floor() as i32;
                    for sy in 0..ans_syl_count {
                        let syl_base = 350.0 + rnd() * 450.0;
                        let syl_end = syl_base * (0.7 + rnd() * 0.6);
                        let syl_dur = 0.10 + rnd() * 0.10;
                        let syl_delay = answer_delay + sy as f64 * (0.16 + rnd() * 0.10);
                        self.noise_burst(syl_dur, syl_base, 10.0, static_gain * 0.28, "bandpass", Some(syl_end), syl_delay, h.pan);
                    }
                    self.blip(1400.0, 0.02, "square", static_gain * 0.18, None, answer_delay + ans_syl_count as f64 * 0.26, h.pan);
                    self.log_ambient("walkie-answer", Some(h.p.x), Some(h.p.z), Some(h.pan));
                }
            }
            self.amb_timers.walkie_static_timer = (180.0 + rnd() * 180.0) * etm; // 3-6 min
            self.log_ambient("walkie-static", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // The frozen wall clock ticks once (sometimes twice; < 8 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.wall_clock_tick_timer, |g| &g.pp.wall_clock_positions, 8.0, dt, m) {
            let tick_gain = 0.011 * eg * h.g;
            self.noise_burst(0.03, 900.0, 3.0, tick_gain * 0.9, "lowpass", None, 0.0, h.pan);
            self.blip(1200.0, 0.02, "square", tick_gain * 0.4, None, 0.005, h.pan);
            if rnd() < 0.30 {
                self.noise_burst(0.03, 900.0, 3.0, tick_gain * 0.9, "lowpass", None, 0.90, h.pan);
                self.blip(1200.0, 0.02, "square", tick_gain * 0.4, None, 0.905, h.pan);
            }
            self.amb_timers.wall_clock_tick_timer = (240.0 + rnd() * 240.0) * etm; // 4-8 min
            self.log_ambient("wallclock-tick", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Cracked clock wooden groan (< 10 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.cracked_clock_creak_timer, |g| &g.pp.cracked_clock_positions, 10.0, dt, m) {
            let creak_gain = 0.011 * eg * h.g;
            self.blip(300.0, 0.50, "sawtooth", creak_gain * 0.9, Some(180.0), 0.0, h.pan);
            self.noise_burst(0.35, 260.0, 1.2, creak_gain * 0.5, "bandpass", Some(200.0), 0.05, h.pan);
            self.amb_timers.cracked_clock_creak_timer = (180.0 + rnd() * 180.0) * etm; // 3-6 min
            self.log_ambient("cracked-clock-creak", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Ceiling drip landing + a splash sprite (< 12 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.ceiling_drip_audio_timer, |g| &g.pp.ceiling_drip_positions, 12.0, dt, m) {
            let drip_gain = 0.010 * eg * h.g;
            self.blip(1600.0, 0.05, "sine", drip_gain, Some(1100.0), 0.0, h.pan);
            self.noise_burst(0.03, 3600.0, 4.0, drip_gain * 0.35, "highpass", None, 0.005, h.pan);
            self.amb_timers.ceiling_drip_audio_timer = (30.0 + rnd() * 60.0) * etm; // 30-90 s
            self.log_ambient("ceiling-drip", Some(h.p.x), Some(h.p.z), Some(h.pan));
            let splash_color = splash_sprite_by_weather(self.weather_key());
            self.scuff_flash(splash_color, h.p.x, h.p.y + 0.02, h.p.z, 0.65 * (1.0 - h.dn * 0.3), 0.04, 0.20);
        }
        // Hanging ceiling cable plug spark + a yellow sprite (< 12 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.ceiling_cable_spark_timer, |g| &g.pp.ceiling_cable_plug_positions, 12.0, dt, m)
        {
            let cs_gain = 0.011 * eg * h.g;
            self.blip(60.0, 0.08, "sawtooth", cs_gain * 0.7, Some(0.0), 0.0, h.pan);
            self.noise_burst(0.04, 5400.0, 4.0, cs_gain, "highpass", None, 0.02, h.pan);
            self.noise_burst(0.03, 6400.0, 4.0, cs_gain * 0.6, "highpass", None, 0.08, h.pan);
            self.scuff_flash(0xffe860, h.p.x, h.p.y, h.p.z, 0.85 * (1.0 - h.dn * 0.3), 0.055, 0.15);
            self.amb_timers.ceiling_cable_spark_timer = (90.0 + rnd() * 150.0) * etm; // 90-240 s
            self.log_ambient("ceiling-cable-spark", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Thermostat HVAC relay click (< 8 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.thermostat_click_timer, |g| &g.pp.thermostat_positions, 8.0, dt, m) {
            let tp_gain = 0.009 * eg * h.g;
            self.blip(1100.0, 0.02, "square", tp_gain, None, 0.0, h.pan);
            self.noise_burst(0.03, 2600.0, 3.0, tp_gain * 0.5, "highpass", None, 0.010, h.pan);
            self.amb_timers.thermostat_click_timer = (120.0 + rnd() * 120.0) * etm; // 2-4 min
            self.log_ambient("thermostat-click", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // The handbell on the floor rings (< 16 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.handbell_chime_timer, |g| &g.pp.handbell_positions, 16.0, dt, m) {
            let hb_gain = 0.011 * eg * h.g;
            self.blip(2400.0, 0.35, "sine", hb_gain, Some(1600.0), 0.0, h.pan);
            self.blip(4000.0, 0.15, "sine", hb_gain * 0.4, Some(3200.0), 0.01, h.pan);
            self.amb_timers.handbell_chime_timer = (180.0 + rnd() * 180.0) * etm; // 3-6 min
            self.log_ambient("handbell-chime", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Digital clock mains buzz (< 8 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.digital_clock_buzz_timer, |g| &g.pp.digital_clock_positions, 8.0, dt, m) {
            let dcb_gain = 0.008 * eg * h.g;
            self.blip(60.0, 0.8, "sawtooth", dcb_gain, Some(60.0), 0.0, h.pan);
            self.blip(120.0, 0.8, "sawtooth", dcb_gain * 0.4, Some(120.0), 0.0, h.pan);
            self.amb_timers.digital_clock_buzz_timer = (240.0 + rnd() * 240.0) * etm; // 4-8 min
            self.log_ambient("digital-clock-buzz", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // The alarm clock goes off, impossibly (< 20 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.alarm_ring_timer, |g| &g.pp.alarm_clock_positions, 20.0, dt, m) {
            let ar_gain = 0.014 * eg * h.g;
            for br in 0..3 {
                let delay = br as f64 * 0.06;
                self.blip(3200.0, 0.04, "sine", ar_gain, Some(2600.0), delay, h.pan);
                self.blip(4200.0, 0.04, "sine", ar_gain * 0.5, Some(3400.0), delay, h.pan);
            }
            self.amb_timers.alarm_ring_timer = (360.0 + rnd() * 360.0) * etm; // 6-12 min
            self.log_ambient("alarm-ring", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Off-hook rotary phone dial tone (+ a voice on the line; < 10 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.dial_tone_timer, |g| &g.pp.off_hook_rotary_positions, 10.0, dt, m) {
            let dt_gain = 0.008 * eg * h.g;
            self.blip(350.0, 1.2, "sine", dt_gain, Some(350.0), 0.0, h.pan);
            self.blip(440.0, 1.2, "sine", dt_gain * 0.9, Some(440.0), 0.0, h.pan);
            if rnd() < 0.15 {
                let syllable_count = 2 + (rnd() * 2.0).floor() as i32;
                for sy in 0..syllable_count {
                    let syl_base = 320.0 + rnd() * 400.0;
                    let syl_end = syl_base * (0.7 + rnd() * 0.6);
                    let syl_dur = 0.10 + rnd() * 0.10;
                    let syl_delay = 0.30 + sy as f64 * (0.16 + rnd() * 0.10);
                    self.noise_burst(syl_dur, syl_base, 10.0, dt_gain * 0.7, "bandpass", Some(syl_end), syl_delay, h.pan);
                }
                self.log_ambient("rotary-dial-voice", Some(h.p.x), Some(h.p.z), Some(h.pan));
            }
            self.amb_timers.dial_tone_timer = (120.0 + rnd() * 120.0) * etm; // 2-4 min
            self.log_ambient("rotary-dial-tone", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Floor drain gurgle (+ a voice from below, + a bubble sprite; < 12 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.drain_gurgle_timer, |g| &g.pp.drain_grate_positions, 12.0, dt, m) {
            let dg_gain = 0.010 * eg * h.g;
            self.blip(500.0, 0.14, "sine", dg_gain, Some(260.0), 0.0, h.pan);
            self.noise_burst(0.05, 800.0, 2.5, dg_gain * 0.4, "lowpass", None, 0.02, h.pan);
            if rnd() < 0.10 {
                for sy in 0..2 {
                    let syl_base = 220.0 + rnd() * 200.0;
                    let syl_end = syl_base * (0.7 + rnd() * 0.5);
                    let syl_dur = 0.14 + rnd() * 0.10;
                    let syl_delay = 0.20 + sy as f64 * (0.20 + rnd() * 0.10);
                    self.noise_burst(syl_dur, syl_base, 12.0, dg_gain * 0.7, "bandpass", Some(syl_end), syl_delay, h.pan);
                }
                self.log_ambient("drain-voice", Some(h.p.x), Some(h.p.z), Some(h.pan));
            }
            self.scuff_flash(0x80a0c0, h.p.x, h.p.y + 0.015, h.p.z, 0.55 * (1.0 - h.dn * 0.3), 0.035, 0.25);
            self.amb_timers.drain_gurgle_timer = (120.0 + rnd() * 180.0) * etm; // 2-5 min
            self.log_ambient("drain-gurgle", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Bathroom faucet drip ("plink... plink..."; < 12 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.faucet_drip_timer, |g| &g.pp.bathroom_bundle_positions, 12.0, dt, m) {
            let drip_gain = 0.012 * eg * h.g;
            self.blip(1400.0, 0.06, "sine", drip_gain, Some(900.0), 0.0, h.pan);
            self.noise_burst(0.04, 3200.0, 4.0, drip_gain * 0.4, "highpass", None, 0.005, h.pan);
            if rnd() < 0.40 {
                let gap = 1.5 + rnd() * 1.0;
                self.blip(1400.0, 0.06, "sine", drip_gain, Some(900.0), gap, h.pan);
                self.noise_burst(0.04, 3200.0, 4.0, drip_gain * 0.4, "highpass", None, gap + 0.005, h.pan);
            }
            self.amb_timers.faucet_drip_timer = (120.0 + rnd() * 120.0) * etm; // 2-4 min
            self.log_ambient("faucet-drip", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
        // Smashed phone keypad shorting (+ 20% a spark sprite; < 10 m)
        if let Some(h) = self.prop_due(|g| &mut g.amb_timers.broken_phone_spark_timer, |g| &g.pp.broken_phone_positions, 10.0, dt, m) {
            let spark_gain = 0.010 * eg * h.g;
            self.blip(60.0, 0.10, "sawtooth", spark_gain * 0.7, Some(0.0), 0.0, h.pan);
            self.noise_burst(0.04, 5200.0, 4.0, spark_gain, "highpass", None, 0.02, h.pan);
            self.noise_burst(0.03, 6200.0, 4.0, spark_gain * 0.7, "highpass", None, 0.10, h.pan);
            if rnd() < 0.20 {
                self.scuff_flash(0xffe860, h.p.x, h.p.y, h.p.z, 0.80 * (1.0 - h.dn * 0.3), 0.05, 0.15);
            }
            self.amb_timers.broken_phone_spark_timer = (120.0 + rnd() * 180.0) * etm; // 2-5 min
            self.log_ambient("broken-phone-spark", Some(h.p.x), Some(h.p.z), Some(h.pan));
        }
    }
}
