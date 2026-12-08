//! The body speaks (`docs/design/VOICES.md`, *The body speaks*): the three
//! sounds the body answers with where a word would have been said — a catch
//! of breath, a swallow, a long exhale. The voice director (`audio::asides`)
//! chooses when, by the same rules as a line. The sounds are made here from
//! the noise loop and plain oscillators, so they are the same on every
//! machine, and they draw nothing from the per-frame stream: where each
//! starts in the noise loop comes from the game's clock, as the relief's
//! exhale has since it was made.
//!
//! Levels are set by ear's stand-in, measurement: each stands a few dB over
//! the calm room in its own band (`tests/listen.rs`), under a word.

use crate::base::game::Game;

/// A catch of breath: a sharp breath in through the mouth. The mouth opens
/// (the band climbs as the breath comes in) and it stops dead — that is the
/// catch — and the swallow follows.
pub const CATCH_LEN: f64 = 0.24;
/// ... swelling in over this long, s
pub const CATCH_RISE: f64 = 0.12;
/// ... at its top for this long, s
pub const CATCH_HOLD: f64 = 0.03;
/// Its band, wide (a gasp is no whistle), gliding up from this, Hz
pub const CATCH_HZ: f64 = 600.0;
/// ... to this, by the time the breath is in (the rise and the hold)
pub const CATCH_HZ_TO: f64 = 2000.0;
pub const CATCH_Q: f64 = 0.7;
pub const CATCH_GAIN: f64 = 0.10;

/// The swallow that follows a catch, s after it began
pub const SWALLOW_AFTER: f64 = 0.62;
/// A swallow: the tongue's click, then the gulp — a band of noise dropping
/// as it goes down — and the throat's knock under it, short and dull. Each
/// part is made in a band of its own, so that each can be measured alone:
/// the click above the grain's hiss, the gulp and the knock among the hum's
/// lines. (The knock is not a thud: a low one sat in the room's hum and
/// would have been taken for a sound of the level. Nor does it land on a
/// line of the lamps' hum, which holds 120, 240, 360 Hz and so on: it
/// glides between two of them, so that it is not taken for the lamp.) Its
/// gain is what keeps it a few dB over the room's rumble in its band: a
/// 50 ms tick at the gain of a 70 ms one falls under the 3 dB every part
/// of the body is held to (`tests/listen.rs`).
pub const SWALLOW_LEN: f64 = 0.30;
pub const SWALLOW_CLICK_LEN: f64 = 0.03;
pub const SWALLOW_CLICK_HZ: f64 = 1900.0;
pub const SWALLOW_CLICK_GAIN: f64 = 0.11;
pub const SWALLOW_NOISE_HZ: f64 = 600.0;
pub const SWALLOW_NOISE_HZ_TO: f64 = 320.0;
pub const SWALLOW_NOISE_Q: f64 = 1.5;
pub const SWALLOW_NOISE_GAIN: f64 = 0.16;
pub const SWALLOW_KNOCK_HZ: f64 = 300.0;
pub const SWALLOW_KNOCK_HZ_TO: f64 = 270.0;
pub const SWALLOW_KNOCK_LEN: f64 = 0.05;
pub const SWALLOW_KNOCK_GAIN: f64 = 0.05;

/// The long exhale: the breath let out through the mouth, falling away.
pub const EXHALE_LEN: f64 = 1.6;
pub const EXHALE_RISE: f64 = 0.25;
pub const EXHALE_HZ: f64 = 420.0;
pub const EXHALE_HZ_TO: f64 = 190.0;
pub const EXHALE_Q: f64 = 0.9;
pub const EXHALE_GAIN: f64 = 0.45;

/// Where a breath starts in the noise loop (0..0.9 s): from the game's
/// clock, so that no two are alike and none draws from the per-frame stream
pub fn loop_at(t: f64) -> f64 {
    (t * 0.618_033_9).fract() * 0.9
}

impl Game {
    /// A catch of breath, and the swallow that follows it
    pub fn body_catch(&mut self) {
        self.breath_from(
            loop_at(self.perf_t),
            CATCH_RISE,
            CATCH_HOLD,
            CATCH_LEN,
            CATCH_HZ,
            CATCH_Q,
            CATCH_GAIN,
            "bandpass",
            Some(CATCH_HZ_TO),
            CATCH_RISE + CATCH_HOLD,
            0.0,
        );
        self.body_swallow_at(SWALLOW_AFTER);
    }

    /// A swallow
    pub fn body_swallow(&mut self) {
        self.body_swallow_at(0.0);
    }

    /// A swallow `delay` seconds from now
    fn body_swallow_at(&mut self, delay: f64) {
        let at = loop_at(self.perf_t + delay);
        // the tongue's click
        self.noise_burst_from(at, 0.0, SWALLOW_CLICK_LEN, SWALLOW_CLICK_HZ, 2.0, SWALLOW_CLICK_GAIN, "bandpass", None, delay);
        // the gulp
        self.noise_burst_from(
            at,
            0.004,
            SWALLOW_LEN,
            SWALLOW_NOISE_HZ,
            SWALLOW_NOISE_Q,
            SWALLOW_NOISE_GAIN,
            "bandpass",
            Some(SWALLOW_NOISE_HZ_TO),
            delay + 0.03,
        );
        // the throat's knock
        self.blip(SWALLOW_KNOCK_HZ, SWALLOW_KNOCK_LEN, "sine", SWALLOW_KNOCK_GAIN, Some(SWALLOW_KNOCK_HZ_TO), delay + 0.05, 0.0);
    }

    /// The long exhale
    pub fn body_exhale(&mut self) {
        self.noise_burst_from(
            loop_at(self.perf_t),
            EXHALE_RISE,
            EXHALE_LEN,
            EXHALE_HZ,
            EXHALE_Q,
            EXHALE_GAIN,
            "lowpass",
            Some(EXHALE_HZ_TO),
            0.0,
        );
    }
}
