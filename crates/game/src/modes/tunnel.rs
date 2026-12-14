//! The way in: the Jahamun Tunnel (`docs/design/WAY_IN.md`).
//!
//! A run begun from the title starts here, before the Building: the walkway
//! of the Jahamun Tunnel in Seoul at night (the place: `crates/jahamun`,
//! laid as a ring with no end, `jahamun::ring`). It is a sub-mode of
//! 'playing' like the Stairwell and the Loop: the level world (the first
//! floor, built behind it) hidden, the place's own movement on its own
//! ground, and this glue mapping its camera, fog and sound onto the
//! game's. The escape door under the plate is locked; after a minute or two
//! of walking (the run's own, `change_after`) it changes, where you cannot
//! see it happen, into the door into the Building, her note beside it.
//! Through it: level 1, entered as a floor is entered through a door.
//!
//! Nothing here draws from the level's stream or the per-frame one: the
//! door's time is the run seed's own (`SplitMix64`), the place has no
//! randomness, and the voice (`modes::tunnel_voice`) keeps its own order.
use super::tunnel_sound::TunnelSound;
use super::tunnel_voice::{Seen, TunnelVoice};
use crate::base::rng::SplitMix64;
use crate::cutscene::play::{Anchors, Frame, Pose};
use std::cell::RefCell;
use std::rc::Rc;

use crate::prelude::*;
use crate::story::notebook::DOOR_NOTE;
use jahamun::{DOOR_X, Layout, NOTE_FROM_DOOR, NOTE_Y, Set};

/// Where your hands are given back: a few bays in, facing on in (feet, the
/// set's frame: the walkway at -x, into the tunnel is -z).
pub const START: [f64; 3] = [-0.85, 0.20, -16.0];
/// Where the look into the tunnel starts (`tunnel_in`): the street above
/// the stairs, at eye height, looking along it toward the arch below.
pub const LOOK_FROM: [f64; 3] = [-7.0, 8.82, 27.0];
const LOOK_PITCH: f64 = -0.06;
/// The place is up behind the black this long before the look begins (so
/// it begins from the camera as it is: the street, not the title).
pub const LOOK_DELAY: f64 = 0.3;

/// The grain's hash (the set's binary's own, `jahamun::lens`): the tile is
/// fixed, its place each frame a hash of the frame's number.
fn grain_hash(i: u64) -> u64 {
    let mut h = i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 29)
}

/// The grain's 256x256 tile: two hashed samples summed, a softer grain
fn grain_canvas() -> engine::canvas::Canvas {
    const N: u32 = 256;
    let mut px = vec![0u8; (N * N * 4) as usize];
    for (i, p) in px.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let a = (grain_hash(i as u64 * 2 + 1) >> 56) as u32;
        let b = (grain_hash(i as u64 * 2 + 2) >> 56) as u32;
        let v = ((a + b) / 2) as u8;
        *p = [v, v, v, 255];
    }
    let mut c = engine::canvas::Canvas::new(N, N);
    let img = engine::canvas::ImageData { width: N, height: N, data: px };
    c.put_image_data(&img, 0, 0);
    c
}
/// The far plane: the ring's reach (`jahamun::ring::VIEW`) and a little.
pub const FAR: f64 = 262.0;
/// The door's walking time: 60-120 s of moving, the run's own.
const CHANGE_SALT: u64 = 0x7A4E_D00E_51A7_0001;
pub const CHANGE_MIN: f64 = 60.0;
pub const CHANGE_MAX: f64 = 120.0;
/// The door changes only while every copy of it is out of sight: behind
/// you, or this far off where you look (a door in a wall seen edge-on).
const UNSEEN_AHEAD: f64 = 40.0;
const UNSEEN_BEHIND: f64 = 8.0;
/// From black to the tunnel, at New descent.
const FADE_UP_MS: f64 = 500.0;
/// How near the wall and along it E reaches the door, or her note.
const REACH_X: f64 = -0.9;
/// The door's own word (W11): said within this reach of the wall, and this
/// far from edge-on (its paint and the paper by it legible)
const DOOR_READS_M: f64 = 14.0;
const DOOR_READS_COS: f64 = 0.75;
/// The lean-in's ease, s (W11)
const NOTE_EASE: f64 = 0.9;
/// Half a metre before the paper, at the note's own height: x on the walk
/// (the wall at DOOR_X = -1.70), the yaw facing it
const NOTE_AT_X: f64 = -1.15;
const NOTE_YAW: f64 = PI / 2.0;

/// The shortest signed turn from `a` toward `b`
fn shortest_angle(a: f64, b: f64) -> f64 {
    let mut d = (b - a) % (2.0 * PI);
    if d > PI {
        d -= 2.0 * PI;
    } else if d < -PI {
        d += 2.0 * PI;
    }
    d
}
const REACH_DOOR: f64 = 0.75;
const REACH_NOTE: f64 = 0.45;

/// What E would act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Near {
    Nothing,
    Door,
    Note,
}

/// The way in, while you are in it.
pub struct Tunnel {
    pub set: Set,
    /// your feet (the set's frame)
    pub feet: [f64; 3],
    /// seconds spent moving (the door's clock)
    pub walked: f64,
    /// metres walked into the tunnel (along -z, the ring's carries undone)
    pub along: f64,
    /// how far you have come back toward the arch since you were deepest
    pub back: f64,
    deepest: f64,
    /// walked seconds before the door may change
    pub change_after: f64,
    pub near: Near,
    pub note_taken: bool,
    /// the locked door tried (the voice's)
    pub tried: bool,
    /// The note read where it hangs (W11): E leans in, the camera easing to
    /// the paper at half a metre, and J takes it into the notebook from
    /// there. The ease's progress 0..1; negative when not reading
    pub note_read: f64,
    /// The choice at the door (W12): 0 never asked, 1 answered follow, 2
    /// answered not-follow (once answered, kept)
    pub choice: u8,
    /// The place's first morning (W13, the way out): 0 night, 1 the light
    /// up - the haze thinned and warmed, the sky lifted, the lamps still
    /// on, as a city tunnel's are by day. A change of the place's globals
    /// and a grade, not a re-bake; eased in over twenty seconds from the
    /// cutscene's `morning` event
    pub morning: f64,
    /// the clock the morning began on (None before)
    morning_at: Option<f64>,
    /// seconds until the look into the tunnel begins (the camera held on
    /// the street above till then), if it is to come
    pub look_in: Option<f64>,
    /// your voice on the way in (`tunnel_voice`), and the place's sounds' clocks
    pub voice: TunnelVoice,
    pub sound: TunnelSound,
    /// The camera's own marks over the frame (W8: the set's lens, mapped
    /// into the game's mode): a phone's sensor grain, the same tile of
    /// hashed noise the set's binary lays (`jahamun::lens`), moved each
    /// frame by a hash of the frame's number - no random stream
    pub grain: std::rc::Rc<std::cell::RefCell<engine::canvas::Canvas>>,
    grain_id: u64,
    /// The frames the mode has drawn (the grain's offset hash)
    frame: u64,
    step_acc: f64,
}

/// The walking time before the door changes, for the run `run_seed`.
pub fn change_after(run_seed: u32) -> f64 {
    SplitMix64::new(run_seed, CHANGE_SALT).range(CHANGE_MIN, CHANGE_MAX)
}

impl Tunnel {
    fn new(set: Set, run_seed: u32) -> Tunnel {
        Tunnel {
            set,
            feet: START,
            walked: 0.0,
            along: 0.0,
            back: 0.0,
            deepest: 0.0,
            change_after: change_after(run_seed),
            near: Near::Nothing,
            note_taken: false,
            tried: false,
            note_read: -1.0,
            choice: 0,
            morning: 0.0,
            morning_at: None,
            look_in: None,
            voice: TunnelVoice::default(),
            sound: TunnelSound::default(),
            grain: Rc::new(RefCell::new(grain_canvas())),
            grain_id: 0x6a61_6861_6d75_6e01,
            frame: 0,
            step_acc: 0.0,
        }
    }

    /// The grain's layer over the frame (a full-screen canvas, tiled and
    /// offset by the frame's hash): none when the mode is not drawn.
    pub fn grain_layer(&mut self, w: f64, h: f64) -> crate::ui::model::HudLayer {
        self.frame += 1;
        let k = grain_hash(self.frame + 17);
        let off = [((k & 0xffff) as f32) / 65536.0, (((k >> 16) & 0xffff) as f32) / 65536.0];
        const N: f64 = 256.0;
        crate::ui::model::HudLayer::Canvas {
            canvas: self.grain.clone(),
            id: self.grain_id,
            version: 1,
            rect: [0.0, 0.0, w as f32, h as f32],
            opacity: 0.075,
            blend: crate::ui::model::LayerBlend::Overlay,
            tile: [(w / N / 1.5) as f32, (h / N / 1.5) as f32],
            offset: off,
            smooth: true,
        }
    }

    /// The nearest copy of the escape door (z, along the bore).
    pub fn nearest_door(&self) -> Option<f64> {
        let z = self.feet[2];
        self.set.doors().min_by(|a, b| (a - z).abs().total_cmp(&(b - z).abs()))
    }

    /// Whether no copy of the door can be seen from `eye` looking along
    /// `yaw`: each is behind (and not right beside you) or far off.
    pub fn door_unseen(&self, eye: Vec3, yaw: f64) -> bool {
        let (fx, fz) = (-yaw.dsin(), -yaw.dcos());
        self.set.doors().all(|z| {
            let (vx, vz) = (DOOR_X - eye.x, z - eye.z);
            let d = (vx * vx + vz * vz).sqrt().max(1e-6);
            let facing = (vx * fx + vz * fz) / d;
            if facing > -0.2 { d > UNSEEN_AHEAD } else { d > UNSEEN_BEHIND }
        })
    }
}

impl Game {
    /// Whether a run begun from the title goes through the way in: always,
    /// but for a run on a chosen seed or level (the tools' and the tests'
    /// runs begin on their floor), unless `prologue=1` or `prologue=0` says.
    pub fn way_in_wanted(&self) -> bool {
        let flags = self.parse_flag_params();
        match flags.get("prologue").map(|s| s.trim().to_string()).as_deref() {
            Some("1") => true,
            Some("0") => false,
            _ => !flags.contains_key("seed") && !flags.contains_key("level"),
        }
    }

    /// New descent through the way in: the run made (its first floor
    /// built behind, its card kept for the door; the title's own run, if
    /// the title shows its first floor), the tunnel, up out of black.
    pub fn new_descent_through_the_tunnel(&mut self) {
        // (a launch flag's seed or level makes another place than the title's)
        let flags = self.parse_flag_params();
        let flagged = flags.contains_key("seed") || flags.get("level").is_some_and(|l| l.trim() != "1");
        let same = !flagged && self.title_place.is_some_and(|(seed, level)| seed == self.run_seed && level == 1 && self.level_num == 1);
        let seed = same.then_some(self.run_seed);
        if self.menu.screen.is_some() {
            self.menu_fade = Some((self.menu.clone(), self.now_ms));
        }
        self.start_new_game_with(seed, false);
        self.ui.fade.set_style("background", "#000");
        self.ui.fade.set_opacity(1.0);
        self.enter_tunnel();
        self.schedule(FADE_UP_MS, |g| g.ui.fade.set_opacity(0.0));
    }

    /// Into the tunnel: the place built and shown, the floor behind it
    /// hidden, you a few bays in. False (and straight onto the floor, its
    /// card shown) if the place could not be built.
    pub fn enter_tunnel(&mut self) -> bool {
        let set = match Set::build(Layout::Ring) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("the way in: {e}");
                self.way_in_arrive();
                return false;
            }
        };
        // the first floor's line and its arrival are for the door
        self.msg_t = 0.0;
        self.ui.msg.set_opacity(0.0);
        self.asides_leave_floor();
        self.world.set_visible(false);
        for e in &self.entities {
            if let Some(f) = &e.face {
                f.set_visible(false);
            }
        }
        for l in &self.pooled {
            l.set_intensity(0);
        }
        self.halluc_shape.set_visible(false);
        self.scene.add(&set.root);
        let mut t = Tunnel::new(set, self.run_seed);
        if self.cut_override.is_some() || crate::cutscene::get("tunnel_in").is_some() {
            t.look_in = Some(LOOK_DELAY);
        }
        self.player.yaw = 0.0;
        self.player.pitch = 0.0;
        self.player.flashlight_on = false;
        self.player.pos.set(t.feet[0], EYE, t.feet[2]);
        self.tunnel = Some(Box::new(t));
        self.in_tunnel = true;
        if let Some(ss) = self.soundscape() {
            ss.define_zone("tunnel", crate::audio::soundscape::ReverbPreset::new(2.8, 0.42, 0.42, 0.025, 2));
            ss.set_zone("tunnel", 0.1);
        }
        self.state = "playing".into();
        self.update_tunnel(0.0);
        self.tunnel_look();
        self.want_warm_up = true;
        true
    }

    /// The look into the tunnel (`tunnel_in`), from the street above, its
    /// frame the place's own (at the arch, x across, into the tunnel -z).
    fn start_tunnel_look(&mut self) {
        let fov = self.camera_pose().fov;
        self.set_camera_pose(&Pose { pos: LOOK_FROM, yaw: 0.0, pitch: LOOK_PITCH, roll: 0.0, fov });
        let thing = Frame { o: [0.0; 3], yaw: 0.0, pitch: 0.0 };
        self.play_cutscene("tunnel_in", Anchors { thing: Some(thing), killer: None, seen_as: None });
    }

    /// Whether a cutscene's camera at (x, z) is in a wall: in the tunnel,
    /// off its ground (`jahamun::walk::Walk::open`); elsewhere the floor's.
    pub fn cut_hits_wall(&self, x: f64, z: f64, r: f64) -> bool {
        match self.tunnel.as_ref().filter(|_| self.in_tunnel) {
            Some(t) => !t.set.walk.open(x, z, r),
            None => self.circle_hits_wall(x, z, r),
        }
    }

    /// The floor under you as a cutscene reads it (its `eyes`): in the
    /// tunnel, the ground your feet are on.
    pub fn cut_floor_y(&self, x: f64, z: f64) -> f64 {
        match self.tunnel.as_ref().filter(|_| self.in_tunnel) {
            Some(t) => t.feet[1],
            None => self.floor_y_at(x, z),
        }
    }

    /// Out of the tunnel without going on (a new floor built, a load, the
    /// title): the place let go, the floor's world shown again.
    pub fn leave_tunnel_mode(&mut self) {
        if !self.in_tunnel {
            return;
        }
        self.in_tunnel = false;
        if let Some(t) = self.tunnel.take() {
            self.scene.remove(&t.set.root);
        }
        self.world.set_visible(true);
        self.player_light.light().distance = 7.0;
        self.player_light.set_intensity(2.4);
        self.amb_light.light().color.set_hex(0xa89a70);
        self.hemi_light.light().color.set_hex(0xd0c48c);
        self.release_pooled_lights();
        if let Some(ss) = self.soundscape() {
            ss.hum.silence();
        }
        self.ui.prompt.set_text("");
    }

    /// Through the open door: the Building's first floor, entered as a
    /// floor is entered through a door (`How::Door`: built, saved, its card).
    /// The choice at the door answered one way or the other (W12): the
    /// follow goes through as the door's E always did; the not-follow ends
    /// the run where it stands. Both close the list and keep the answer.
    pub fn choose_at_the_door(&mut self, follow: bool) {
        if !self.in_tunnel || self.state != "paused" {
            return;
        }
        if let Some(t) = self.tunnel.as_mut() {
            t.choice = if follow { 1 } else { 2 };
        }
        self.close_menu();
        self.resume();
        if follow {
            self.exit_tunnel();
        } else {
            self.exit_tunnel_not_following();
        }
    }

    /// The place's first morning begins (`tunnel_out`'s `morning` event,
    /// run on a skip too: what it does to the world is not lost)
    pub fn tunnel_morning_begin(&mut self) {
        if let Some(t) = self.tunnel.as_mut()
            && t.morning_at.is_none()
        {
            t.morning_at = Some(self.perf_t);
        }
    }

    /// The run's other close (W13): the way out taken, the cutscene
    /// `tunnel_out` playing over the held world - the walk on with no door
    /// coming round, the light coming up to morning, the arch there again,
    /// out to the street; then its card, and the title.
    pub fn exit_tunnel_not_following(&mut self) {
        // (the place's own frame, as the look's: at the arch, x across,
        // into the tunnel -z)
        let thing = Frame { o: [0.0; 3], yaw: 0.0, pitch: 0.0 };
        self.play_cutscene("tunnel_out", Anchors { thing: Some(thing), killer: None, seen_as: None });
    }

    /// The way out's card and the title (`Then::Title`, at the cutscene's
    /// end): the run over where it stands. The medal kept in the save (the
    /// way in itself saves nothing; the run's end does), the save holding
    /// the floor the run had reached - a descent can go on from it.
    pub fn begin_way_out(&mut self) {
        self.cut_voice_line();
        self.fire_her_advice_achievement();
        self.state = "ending".into();
        self.sfx_door();
        self.ui.fade.set_style("background", "#050403");
        self.ui.fade.set_opacity(1.0);
        self.schedule(1600.0, |g| {
            if g.state != "ending" {
                return;
            }
            g.want_pointer_lock = Some(false);
            g.open_menu(crate::ui::menu::Screen::WayOut);
            g.menu.heading = "The way out".into();
            g.menu.note = "The investigation stopped that morning.\n\nHe kept what she wrote, and never went back for her. The missed way to her stayed with him for years.".into();
        });
    }

    /// From the way out's card to the title: the run over, its save kept
    /// (the medal in it, the floor it reached)
    pub fn end_way_out(&mut self) {
        if self.state != "ending" {
            return;
        }
        self.close_menu();
        self.hide_overlay();
        self.reset_hands();
        self.in_tunnel = false;
        self.tunnel = None;
        self.init_level(1);
        self.title_place = None;
        self.state = "transition".into();
        self.ui.fade.set_opacity(0.0);
        self.ui.flash.set_opacity(0.0);
        self.save_game();
        self.schedule(400.0, |g| {
            g.state = "menu".into();
            g.journal_open = false;
            g.ui.journal.remove_class("on");
            g.open_menu(crate::ui::menu::Screen::Title);
        });
    }

    pub fn exit_tunnel(&mut self) {
        if !self.in_tunnel || self.state != "playing" {
            return;
        }
        self.state = "transition".into();
        // your voice ends at the door
        self.cut_voice_line();
        self.sfx_door();
        self.ui.fade.set_style("background", "#000");
        self.ui.fade.set_opacity(1.0);
        self.schedule(1400.0, |g| {
            // (the card the run kept for the way in is the door's now)
            g.way_in_card = None;
            // (W14: this run came through the way in - its first floor keeps
            // what the way in left there)
            g.came_by_way_in = true;
            g.enter_level(1, crate::session::anchor::How::Door);
        });
    }

    /// E in the tunnel: the door tried, gone through, her note read where
    /// it hangs (W11: the lean-in), or the read left.
    pub fn tunnel_interact(&mut self) {
        // (W12: the door asks before it opens, unless it was answered)
        let ask = self.tunnel.as_ref().is_some_and(|t| t.near == Near::Door && t.set.door_changed() && t.choice == 0);
        if ask {
            self.state = "paused".into();
            self.open_menu(crate::ui::menu::Screen::DoorChoice);
            return;
        }
        let Some(t) = self.tunnel.as_mut() else { return };
        match t.near {
            Near::Note => {
                // (the lean-in: the camera eases to the paper, the voice
                // answers what it says, and J takes it from there)
                t.note_read = 0.0;
            }
            Near::Door if t.set.door_changed() => self.exit_tunnel(),
            Near::Door => {
                t.tried = true;
                self.sfx_clank();
                self.show_msg("LOCKED", 1.2);
            }
            Near::Nothing => {}
        }
    }

    /// J while the note is being read takes it (W11); false when no read is
    /// on, so the journal opens as it otherwise would
    pub fn tunnel_note_take(&mut self) -> bool {
        let reading = self.tunnel.as_ref().is_some_and(|t| t.note_read >= 0.0 && !t.note_taken);
        if !reading {
            return false;
        }
        if let Some(t) = self.tunnel.as_mut() {
            t.note_taken = true;
            t.note_read = -1.0;
        }
        self.take_door_note();
        true
    }

    /// Her note by the door: into the notebook (J), before her pages, its
    /// line the thread. (Nothing is saved: the way in keeps no save.)
    fn take_door_note(&mut self) {
        self.notebook.insert(DOOR_NOTE.id.to_string());
        self.thread = DOOR_NOTE.thread.to_string();
        self.show_thread();
        self.sfx_paper_rustle();
        self.sfx_page_flip();
        let key = self.settings.keys(crate::session::input::Act::Journal).first().map_or_default(|k| crate::session::input::key_label(k));
        self.show_msg(&format!("Her note. {key} to read it."), 2.6);
        self.journal_newest = Some(crate::ui::hud::notebook_journal_id(0));
        if let Some(t) = self.tunnel.as_mut() {
            t.set.take_note();
        }
    }

    /// Once a frame in the tunnel: your movement on its ground, the ring's
    /// carry, the door's time, what E would act on, the camera, the
    /// render's fog and light, the sound.
    pub fn update_tunnel(&mut self, dt: f64) {
        let Some(mut t) = self.tunnel.take() else { return };
        // (until the look begins your hands are not yet yours)
        let start_look = t.look_in.is_some_and(|d| d - dt <= 0.0) && dt > 0.0;
        t.look_in = t.look_in.map(|d| d - dt).filter(|_| !start_look);
        let hands = !self.hands_taken() && t.look_in.is_none() && !start_look;
        let (want_crouch, mx, mz, sprint_key) = if hands { self.modes_move_keys() } else { (false, 0.0, 0.0, false) };
        // (your hands are still yours in the lean-in: move, and it ends)
        if t.note_read >= 0.0 && (mx != 0.0 || mz != 0.0) {
            t.note_read = -1.0;
        }
        if mx == 0.0 && mz == 0.0 {
            self.input.run_latched = false;
        }
        self.player.crouch = want_crouch;
        let moving = mx != 0.0 || mz != 0.0;
        let sprinting = !self.player.crouch && sprint_key && self.sprint_ready() && moving;
        let speed = if sprinting {
            SPRINT
        } else if self.player.crouch {
            CROUCH_WALK
        } else {
            WALK
        };
        if sprinting {
            self.player.stamina = 0f64.max(self.player.stamina - STAM_DRAIN * dt);
        } else {
            self.player.stamina = STAM_MAX.min(self.player.stamina + STAM_REGEN * dt);
        }
        if moving && dt > 0.0 {
            let l = hypot2(mx, mz).max(1.0);
            let (s, c) = self.player.yaw.dsin_cos();
            // forward (-sin, -cos), right (cos, -sin)
            let dx = (-s * mz + c * mx) / l * speed * dt;
            let dz = (-c * mz - s * mx) / l * speed * dt;
            let before = t.feet;
            t.feet = t.set.walk.step(t.feet, dx, dz);
            let moved = before[2] - t.feet[2];
            if (t.feet[0] - before[0]).abs() + moved.abs() > 1e-9 {
                t.walked += dt;
            }
            t.along += moved;
            if t.along > t.deepest {
                t.deepest = t.along;
            }
            t.back = t.deepest - t.along;
            if let Some(shift) = t.set.ring.step(t.feet[2]) {
                t.feet[2] += shift;
            }
            self.player.bob_phase += dt * speed * 2.1;
            let amp = if sprinting {
                0.075
            } else if self.player.crouch {
                0.025
            } else {
                0.045
            };
            self.player.bob_amp = lerp(self.player.bob_amp, amp, dt * 6.0);
        } else {
            self.player.bob_amp = lerp(self.player.bob_amp, 0.0, dt * 6.0);
        }
        // play's camera (a cutscene's is mixed over it after)
        let bob = self.player.bob_phase.dsin().abs() * self.player.bob_amp * self.settings.bob;
        let eye = if self.player.crouch { CROUCH_EYE } else { EYE };
        if t.look_in.is_some() || start_look {
            self.camera.position().set(LOOK_FROM[0], LOOK_FROM[1], LOOK_FROM[2]);
            self.camera.rotation().set(LOOK_PITCH, 0.0, 0);
        } else if t.note_read >= 0.0 {
            // (the lean-in (W11): the camera eases from your eye to half a
            // metre before the paper, level with it)
            t.note_read = (t.note_read + dt / NOTE_EASE).min(1.0);
            let dz = t.nearest_door().unwrap_or(t.feet[2]) + NOTE_FROM_DOOR;
            let e = t.note_read;
            let e = e * e * (3.0 - 2.0 * e);
            let from = (t.feet[0], t.feet[1] + eye, t.feet[2]);
            let to = (NOTE_AT_X, t.feet[1] + NOTE_Y, dz);
            self.camera.position().set(from.0 + (to.0 - from.0) * e, from.1 + (to.1 - from.1) * e, from.2 + (to.2 - from.2) * e);
            let yaw = self.player.yaw + shortest_angle(self.player.yaw, NOTE_YAW) * e;
            let pitch = self.player.pitch * (1.0 - e);
            self.camera.rotation().set(pitch, yaw, 0);
        } else {
            self.camera.position().set(t.feet[0], t.feet[1] + eye + bob, t.feet[2]);
            self.camera.rotation().set(self.player.pitch, self.player.yaw, 0);
        }
        self.player.pos.set(t.feet[0], EYE, t.feet[2]);
        // the door's time: walking, then a moment no copy of it is in sight
        if !t.set.door_changed() && t.walked >= t.change_after {
            let eye_at = Vec3::new(t.feet[0], t.feet[1] + EYE, t.feet[2]);
            if t.door_unseen(eye_at, self.player.yaw) {
                t.set.set_door_changed(true);
            }
        }
        // what E would act on
        t.near = Near::Nothing;
        if hands
            && t.feet[0] < REACH_X
            && let Some(dz) = t.nearest_door()
        {
            let z = t.feet[2];
            if t.set.door_changed() && !t.note_taken && (dz + NOTE_FROM_DOOR - z).abs() < REACH_NOTE {
                t.near = Near::Note;
            } else if (dz - z).abs() < REACH_DOOR {
                t.near = Near::Door;
            }
        }
        let journal: String = self
            .settings
            .keys(crate::session::input::Act::Journal)
            .first()
            .map_or_else(|| "J".into(), |k| crate::session::input::key_label(k));
        let take_prompt: String = format!("[{journal}] TAKE HER NOTE");
        self.ui.prompt.set_text(match t.near {
            Near::Note if t.note_read >= 0.0 && !t.note_taken => take_prompt.as_str(),
            Near::Note => "[E] READ HER NOTE",
            Near::Door if t.set.door_changed() => "[E] GO THROUGH",
            Near::Door => "[E] TRY THE DOOR",
            Near::Nothing => "",
        });
        // the place lights itself: no lamp of yours, no light tied to you
        self.player.flashlight_on = false;
        self.lamp_base = 0.0;
        self.flashlight.set_intensity(0.0);
        self.player_light.set_intensity(0.0);
        self.amb_light.set_intensity(0.0);
        self.hemi_light.set_intensity(0.0);
        // the render's fog and light: the place's (its light map is the fog by place)
        let gl = t.set.globals();
        self.background = gl.background;
        if let Some((c, d)) = gl.fog {
            self.fog_color = c;
            self.fog_density = d;
        }
        self.ll_on = 1.0;
        self.ll_map = gl.ll.map.clone();
        self.ll_grid = gl.ll.grid;
        self.ll_scale = gl.ll.scale;
        self.ll_amb_d = gl.ll.amb_d;
        self.ll_sky_d = gl.ll.sky_d;
        self.ll_gnd_d = gl.ll.gnd_d;
        self.ll_fog_lit = gl.ll.fog_lit;
        self.ll_fog_ratio = gl.ll.fog_ratio;
        // (W13: the place's first morning - the night's globals eased to
        // the morning's over twenty seconds: the sky lifted, the haze
        // thinned and warmed, the light's day turned up; the lamps stay on,
        // as a city tunnel's are by day)
        if let Some(a) = t.morning_at {
            t.morning = ((self.perf_t - a) / 20.0).clamp(0.0, 1.0);
        }
        let m = t.morning;
        if m > 0.0 {
            let mix = |a: &Color, b: Color, k: f64| Color::rgb_linear(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k);
            let sky = Color::rgb_linear(0.62, 0.68, 0.76);
            let bg = self.background;
            self.background = mix(&bg, sky, m * 0.8);
            let fc = self.fog_color;
            self.fog_color = mix(&fc, Color::rgb_linear(0.78, 0.74, 0.68), m * 0.7);
            self.fog_density *= 1.0 - 0.45 * m;
            self.ll_sky_d *= 1.0 + 1.6 * m;
            self.ll_amb_d *= 1.0 + 0.8 * m;
        }
        // the sound: steps on the paint; the bars' hum from the nearest bar
        if let (Some(ss), true) = (self.soundscape(), self.ac.is_some()) {
            ss.set_zone("tunnel", 1.0);
            let bar_z = (t.feet[2] / 2.0).round() * 2.0 - 1.0;
            // (the bars' fluorescent tubes, whatever lamp was heard last)
            ss.hum.voice(crate::base::records::Lamp::Tube);
            ss.hum.update(dt, 0.05, 1.05, bar_z, 0.55);
            if moving {
                t.step_acc += dt * speed * 2.1;
                if t.step_acc > (if sprinting { 3.4 } else { 2.6 }) {
                    t.step_acc = 0.0;
                    if !self.player.crouch {
                        ss.footstep("concrete", if sprinting { 1.0 } else { 0.6 }, None);
                    }
                }
            }
        }
        // what your voice answers to (`tunnel_voice`)
        let module = (-t.feet[2] / jahamun::ring::MOD).floor() as i64;
        let door = t.nearest_door();
        let (fx, fz) = (-self.player.yaw.dsin(), -self.player.yaw.dcos());
        let changed = t.set.door_changed();
        let seen = Seen {
            look: self.cut.as_ref().filter(|p| p.c.id == "tunnel_in").map(|p| p.t),
            out: self.cut.as_ref().filter(|p| p.c.id == "tunnel_out").map(|p| p.t),
            hands,
            along: t.along,
            back: t.back,
            closed: t.set.ring.closed,
            module,
            dead_bar: module >= jahamun::ring::FIRST as i64 && jahamun::ring::variant(module as usize) == "D",
            tried: t.tried,
            changed,
            door_seen: changed
                && door.is_some_and(|z| {
                    let (vx, vz) = (DOOR_X - t.feet[0], z - t.feet[2]);
                    let d = (vx * vx + vz * vz).sqrt().max(1e-6);
                    d < 25.0 && (vx * fx + vz * fz) / d > 0.5
                }),
            // (W11: the door's own word said only when the door reads as a
            // door on the wall - nearer than `door_seen`'s 25 m, and less
            // edge-on than its 0.5: at 14 m and 0.75 the paint and the paper
            // by it are legible as a door's own)
            door_reads: changed
                && door.is_some_and(|z| {
                    let (vx, vz) = (DOOR_X - t.feet[0], z - t.feet[2]);
                    let d = (vx * vx + vz * vz).sqrt().max(1e-6);
                    d < DOOR_READS_M && (vx * fx + vz * fz) / d > DOOR_READS_COS
                }),
            near_note: changed && door.is_some_and(|z| (z + NOTE_FROM_DOOR - t.feet[2]).abs() < 2.5 && t.feet[0] < -0.4),
            note_taken: t.note_taken,
            note_read: t.note_read >= 0.0,
        };
        let say = t.voice.next(dt, &seen);
        let (clock, feet) = (t.voice.clock, t.feet);
        let open_door = door.filter(|_| changed);
        self.tunnel = Some(t);
        if let Some(id) = say {
            let len = self.tunnel_say(id);
            if let Some(t) = self.tunnel.as_mut() {
                t.voice.said(id, len);
            }
        }
        self.tunnel_sound(clock, feet, open_door);
        // the cars are seen as they are heard (W9: one event - the visual
        // car takes the road from `PASS` before its pass to `PASS` after,
        // the sound's own schedule and place)
        if let Some(t) = self.tunnel.as_mut() {
            let next = t.sound.next_car(); // (starts the schedule, sound or not)
            let k = t.sound.cars + 1;
            if next > 0.0 && t.sound.cars_seen < k && clock >= next - jahamun::cars::PASS && clock < super::tunnel_voice::CARS_STOP {
                t.sound.cars_seen = k;
                let z_pass = t.sound.car_z(k, feet);
                t.set.car_pass(k, z_pass, 1.0, next, clock);
            }
            t.set.update_cars(clock);
        }
        if start_look {
            self.start_tunnel_look();
        }
    }

    /// After the camera is set (play's or a cutscene's): the place's look
    /// for the eye (the highlights, the glass, the glows, the other bore).
    pub fn tunnel_look(&mut self) {
        let cp = self.camera.pos();
        if let Some(t) = self.tunnel.as_mut() {
            t.set.update(cp);
        }
        self.camera.camera().far = FAR;
        // (heard from the camera: yours, or a look's)
        if let (Some(ss), true) = (self.soundscape(), self.ac.is_some()) {
            let yaw = self.camera.rot().y;
            ss.set_listener(cp.x, cp.y, cp.z, -yaw.dsin(), self.camera.rot().x.dsin(), -yaw.dcos());
        }
    }

    /// (tools) The way in, you at `feet` facing `yaw`, the door changed or
    /// not (`--screen tunnel`, `tunnel-door`, `tunnel-open`).
    pub fn debug_tunnel(&mut self, feet: [f64; 3], yaw: f64, changed: bool) {
        if !self.in_tunnel && !self.enter_tunnel() {
            return;
        }
        if let Some(t) = self.tunnel.as_mut() {
            t.feet = feet;
            t.look_in = None;
            t.set.set_door_changed(changed);
        }
        self.player.yaw = yaw;
        self.player.pitch = 0.0;
        self.update_tunnel(0.0);
        self.tunnel_look();
    }
}
