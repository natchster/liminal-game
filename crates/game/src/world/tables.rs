//! World build tables: `THEME_ALLOW`, the zone purpose tables, `PLACER_ALWAYS`
//! and the per-level timer resets. The placers' own two tables, `THEMED_ORDER`
//! (the `themed` passes in call order) and `PLACER_THEME`, are the theme
//! crates' (`RUN` in each `placers_<theme>/src/lib.rs`), written by
//! `cargo xtask placers write` into `world::placer_tables` and re-exported
//! here; never edit them by hand (`tests/structure.rs` holds the copy to the
//! crates).
pub use crate::world::placer_tables::{PLACER_THEME, THEMED_ORDER};

/// Zone archetype → (theme, chance)
pub const THEME_ALLOW: [(&str, &[(&str, f64)]); 11] = [
    ("lobby", &[("core", 0.9), ("office", 0.07), ("domestic", 0.05), ("industrial", 0.05)]),
    ("pillars", &[("core", 0.7), ("domestic", 0.04)]),
    (
        "office",
        &[("core", 0.9), ("office", 1.0), ("domestic", 0.3), ("bathroom", 0.12), ("toys", 0.08), ("party", 0.05), ("industrial", 0.15)],
    ),
    (
        "maze",
        &[
            ("core", 1.0),
            ("office", 0.8),
            ("domestic", 1.0),
            ("toys", 1.0),
            ("party", 0.8),
            ("occult", 0.8),
            ("victorian", 0.8),
            ("nature", 0.6),
            ("bathroom", 0.4),
            ("industrial", 0.4),
        ],
    ),
    ("hall", &[("core", 0.8), ("industrial", 1.0), ("office", 0.15), ("domestic", 0.15), ("nature", 0.25)]),
    ("tunnels", &[("core", 0.6), ("industrial", 1.0), ("domestic", 0.05)]),
    ("electrical", &[("core", 0.7), ("industrial", 1.0), ("office", 0.2), ("occult", 0.1)]),
    ("pool", &[("bathroom", 1.0), ("core", 0.35), ("toys", 0.12)]),
    ("store", &[("core", 0.2)]),
    // the facility's vault (FACILITY F8): a gallery used for storage, or bare
    ("vault", &[("core", 0.5), ("industrial", 1.0)]),
    // the facility's pit hall (FACILITY F9): its floor between the tanks
    // kept mostly bare, a plant's things on it
    ("pits", &[("core", 0.4), ("industrial", 1.0)]),
];

/// Zone archetype → the chance an area of it is left without a themed
/// purpose: bare rooms with only the building's own fittings
pub const PURPOSE_EMPTY: [(&str, f64); 11] = [
    ("lobby", 0.45),
    ("pillars", 0.6),
    ("office", 0.1),
    ("maze", 0.15),
    ("hall", 0.3),
    ("tunnels", 0.35),
    ("electrical", 0.25),
    ("pool", 0.15),
    ("store", 1.0),
    ("vault", 0.5),
    ("pits", 0.6),
];

/// Theme → the themes that can share a place with it (weights)
pub const THEME_COMPAT: [(&str, &[(&str, f64)]); 9] = [
    ("office", &[("industrial", 1.0), ("party", 0.6), ("bathroom", 0.4)]),
    ("domestic", &[("toys", 1.0), ("victorian", 0.8), ("bathroom", 0.6), ("nature", 0.6)]),
    ("toys", &[("domestic", 1.0), ("party", 0.8)]),
    ("victorian", &[("occult", 1.0), ("domestic", 0.8), ("nature", 0.4)]),
    ("bathroom", &[("domestic", 1.0), ("toys", 0.5)]),
    ("nature", &[("domestic", 1.0), ("victorian", 0.5)]),
    ("industrial", &[("office", 1.0)]),
    ("occult", &[("victorian", 1.0)]),
    ("party", &[("toys", 1.0), ("office", 0.6), ("domestic", 0.4)]),
];

/// The chance a purposed area also takes a compatible second theme
pub const SECONDARY_CHANCE: f64 = 0.3;

/// A themed placer runs with this times the share of the open floor whose
/// purpose welcomes its theme (capped at 1)
pub const THEME_SHARE_GAIN: f64 = 8.0;

/// Primary theme → what the place reads as ("" = no themed purpose)
pub const PURPOSE_LABEL: [(&str, &str); 10] = [
    ("", "empty"),
    ("office", "office wing"),
    ("domestic", "living quarters"),
    ("toys", "play area"),
    ("victorian", "parlour"),
    ("bathroom", "washrooms"),
    ("nature", "overgrown atrium"),
    ("industrial", "maintenance"),
    ("occult", "shrine"),
    ("party", "party room"),
];

pub const PLACER_ALWAYS: [&str; 1] = ["place_gameplay_r1_trigger"];

/// `build_world`'s per-level resets of the ambient timers and envelopes.
/// No draws (this runs inside the seeded build): `arm_level_ambient`
/// staggers the cadences once the level is up.
pub fn reset_level_timers(g: &mut crate::base::game::Game) {
    for c in crate::audio::ambient::CADENCES {
        if !c.run {
            *(c.timer)(g) = 0.0;
        }
    }
    g.motion_sensor_last_click_t = 0.0;
    g.door_opened_flash_t = 0.0;
    g.door_dim_pulse_t = 0.0;
    g.elevator_ding_flash_t = 0.0;
    g.ding_bright_pulse_t = 0.0;
    g.voice_sample_flash_t = 0.0;
    g.static_burst_flash_t = 0.0;
    g.voice_hue_shift_t = 0.0;
    g.reality_shift_t = 0.0;
    g.amb_timers.settle_timer = 0.0;
    g.settle_visual_t = 0.0;
    g.pattern_break_t = 0.0;
    g.clock_skip_t = 0.0;
    g.last_rare_fire_t = 0.0;
    g.knock_flash_t = 0.0;
    g.knock_tint_t = 0.0;
    g.knock_tint_pan = 0.0;
    g.last_knock_pan = 0.0;
    g.amb_signatures.clear();
}
