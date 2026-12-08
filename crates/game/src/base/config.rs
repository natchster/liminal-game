//! Gameplay constants ("config").
pub const CELL: f64 = 4.0; // world size of one maze tile
pub const WALL_H: f64 = 3.1;
pub const EYE: f64 = 1.62;
pub const CROUCH_EYE: f64 = 1.05;
pub const PLAYER_R: f64 = 0.35;
pub const WALK: f64 = 3.6;
pub const SPRINT: f64 = 6.4;
pub const CROUCH_WALK: f64 = 2.0;
pub const STAM_MAX: f64 = 100.0;
pub const STAM_DRAIN: f64 = 20.0;
pub const STAM_REGEN: f64 = 14.0;
pub const SAN_MAX: f64 = 100.0;
pub const SAN_REGEN: f64 = 3.0;
pub const BAT_MAX: f64 = 100.0;
pub const BAT_DRAIN: f64 = 4.0; // battery %/sec while flashlight is on
/// The flashlight's beam at full power. Play eases it on over a quarter of
/// a second; a headless tool's `--lamp` snaps it (`Game::lamp_on_now`).
pub const LAMP_INTENSITY: f64 = 14.0;
/// How the beam thins with distance: 1/d^LAMP_DECAY (the spot's own
/// `decay`, set with it in `base::game`).
pub const LAMP_DECAY: f64 = 1.2;
/// The near field. The lamp eases down so that the first thing its beam's
/// middle meets is never lit brighter than a surface `NEAR_REACH` m away
/// at full power: at arm's length the beam was a flat white disc with no
/// texture left (the lamp-in-a-hand playtest, 2026-12-05). `NEAR_EASE` is
/// how fast the lamp follows that, per second.
pub const NEAR_REACH: f64 = 2.0;
pub const NEAR_EASE: f64 = 10.0;
/// The hand that holds the lamp: how far to the right of the eye it hangs
/// and how far below it; how far ahead its beam's middle meets the view's
/// middle; how long it takes to follow a turn; and what jump of the eye
/// (a tool's camera, a floor's start, a cut) it is at once.
pub const HAND_RIGHT: f64 = 0.28;
pub const HAND_DOWN: f64 = 0.22;
pub const HAND_REACH: f64 = 6.0;
pub const HAND_LAG: f64 = 0.1;
pub const HAND_SNAP_TURN: f64 = 0.25;
pub const HAND_SNAP_MOVE: f64 = 0.6;

/// How squarely the beam must fall on a thing for the lamp to count as on
/// it: the cosine of 21°, the inner cone where the beam is at full strength
/// (its edge is at 32.7°: the spot's angle, `PI / 5.5`, less its penumbra)
pub const LAMP_ON_COS: f64 = 0.93;
pub const POOLED_LIGHTS: usize = 18;
pub const KILL_DIST: f64 = 1.05;
pub const DUST_COUNT: usize = 90;
