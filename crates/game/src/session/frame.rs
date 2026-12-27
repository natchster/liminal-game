//! The main loop: start-up (`boot`), `frame()`, and the window's input
//! handlers (key down / up, mouse look, clicks on the overlay and its
//! buttons, pointer-lock changes, focus loss).
use crate::prelude::*;

impl Game {
    /// Start-up: every module's init, in order, then `init_level(1)`
    /// behind the title overlay.
    pub fn boot(&mut self) {
        self.init_textures_hook();
        let dust = self.dust_sprite_hook();
        self.init_world();
        self.init_anomalies();
        self.init_render(&dust);
        self.init_entities();
        self.init_ambient();
        self.init_player();
        self.init_hud();
        self.init_modes(); // the Stairwell (built once at start-up)
        self.init_flow();
        self.init_level(1);
        // the title shows level 1 of a run nobody has played: New descent
        // keeps it (`cutscene::uses`)
        self.title_place = Some((self.run_seed, 1));
    }
    /// the textures section (merged from the textures module)
    pub fn init_textures_hook(&mut self) {
        self.tex = crate::visuals::textures::Textures::new();
    }
    /// `dust_sprite`
    pub fn dust_sprite_hook(&self) -> Tex {
        self.tex.dust_sprite.clone()
    }
    /// One simulation step (rendering is the app's job).
    /// `real_dt` is the wall-clock time since the last frame.
    pub fn frame(&mut self, real_dt: f64) {
        self.run_scheduled();
        if self.sim_frozen {
            return;
        }
        let real_dt = real_dt.min(0.05);
        let dt = if self.fixed_step_dt != 0.0 { self.fixed_step_dt } else { real_dt };
        self.perf_t += dt;
        self.fps_frames += 1.0;
        self.fps_t += dt;
        if self.fps_t >= 1.0 {
            self.fps = self.fps_frames / self.fps_t;
            self.fps_frames = 0.0;
            self.fps_t = 0.0;
        }
        if self.state == "playing" {
            self.update_input(dt);
        }
        if self.state == "playing" && self.in_tunnel {
            // the way in moves you itself; a cutscene's camera over its
            self.cutscene_pre();
            self.update_tunnel(dt);
            self.update_breath(dt);
            self.cutscene_post(dt);
            self.tunnel_look();
            self.update_asides(dt);
            self.update_hud(dt);
            self.update_overlays(dt);
        } else if self.state == "playing" && self.cut.as_ref().is_some_and(|p| p.c.world == crate::cutscene::World::Held) {
            // a cutscene that holds the world: only the place's light and
            // sound go on, and your body (still), whose camera it blends over
            let perf_t = self.perf_t;
            self.cutscene_pre();
            self.update_player(dt);
            self.update_breath(dt);
            self.cutscene_post(dt);
            self.update_prop_cull(dt);
            self.update_lights(dt, perf_t);
            self.update_hud(dt);
            self.update_dust(dt);
            self.update_overlays(dt);
            self.update_ambient(dt);
            self.update_soundscape(dt);
        } else if self.state == "playing" && self.in_stairwell {
            self.update_stairwell(dt);
            self.update_breath(dt);
            self.update_asides(dt);
            self.update_hud(dt);
            self.update_overlays(dt);
        } else if self.state == "playing" && self.in_loop {
            self.update_loop(dt);
            self.update_breath(dt);
            self.update_asides(dt);
            self.update_hud(dt);
            self.update_overlays(dt);
        } else if self.state == "playing" {
            let perf_t = self.perf_t;
            self.cutscene_pre();
            self.update_player(dt);
            self.update_entities(dt, perf_t);
            self.update_director(dt);
            // the dressing's swaying things turn (X19: the chains and the
            // washing, on the Building's floors)
            self.update_building_sway(dt);
            self.update_camp_come();
            self.update_noticing(dt);
            self.update_way_in_corridor(dt);
            self.update_asides(dt);
            // a cutscene's camera over play's, its cues and its end
            self.cutscene_post(dt);
            self.update_scp(dt);
            self.update_prop_cull(dt);
            self.update_lights(dt, perf_t);
            self.update_hud(dt);
            self.update_dust(dt);
            self.update_overlays(dt);
            self.update_reality_glitch(dt);
            self.update_flicker_wave(dt);
            let moving = self.player.bob_amp > 0.02;
            self.update_ghost_footsteps(dt, moving);
            self.update_way(dt);
            self.update_vacuum_bot(dt);
            self.update_broken_elevator(dt, perf_t);
            self.update_sanity_effects(dt);
            self.update_ambient(dt);
            self.update_soundscape(dt);
            self.update_debug();
        } else if self.state == "menu" {
            // the title is a view of the lobby, live: its lights, its dust, its sound
            let perf_t = self.perf_t;
            self.update_title_view(dt);
            self.update_lights(dt, perf_t);
            self.update_dust(dt);
            self.update_overlays(dt);
            // (the breath you left the floor with falls silent at once)
            self.update_breath(dt);
            if self.ac.is_some() {
                self.update_ambient(dt);
                self.update_soundscape(dt);
            }
        } else if self.state == "dead" {
            // a death's cutscene has the camera (and holds it, behind its card)
            self.cutscene_pre();
            let y = self.floor_y_at(self.player.pos.x, self.player.pos.z) + EYE + (self.perf_t * 30.0).dsin() * 0.01;
            self.camera.position().y = y;
            match (self.cut.is_some(), self.cut_hold) {
                (true, _) => {
                    self.death_world(dt);
                    self.cutscene_post(dt);
                }
                (false, Some(h)) => {
                    // (held behind its card: the killer still moves, the draws go on)
                    self.death_world(dt);
                    self.set_camera_pose(&h);
                }
                _ => self.update_death_cam(dt),
            }
            for i in 0..self.entities.len() {
                self.update_face(i);
            }
            self.update_overlays(dt);
            // (and the breath you died with falls silent under the card, as at the title)
            self.update_breath(dt);
        } else if self.state == "ending" {
            // her story's card: nothing moves, and the breath you came with falls silent
            self.update_breath(dt);
        }
        self.run_animators_frame();
        self.sync_far_to_fog();
        if self.fixed_step_dt == 0.0 {
            self.quality_governor(real_dt);
        }
        self.mouse_dx = 0.0;
        self.mouse_dy = 0.0;
    }

    /// The animators run inside `update_hud` (see ui/hud.rs); this is a
    /// no-op hook kept for the main loop's order.
    fn run_animators_frame(&mut self) {}

    // ------------------------------------------------------------ input
    /// Key down; `code` names the physical key (`KeyW`, `Space`, ...) or a
    /// mouse button while the pointer is locked (`Mouse0`..`Mouse2`). A
    /// held key fires its action once: the OS key repeat only keeps it held.
    pub fn key_down(&mut self, code: &str, repeat: bool) {
        let fresh = self.keys.insert(code.to_string());
        if repeat && !fresh {
            return;
        }
        self.on_key_down(code);
    }
    /// Key up.
    pub fn key_up(&mut self, code: &str) {
        self.keys.remove(code);
        if self.hands_taken() {
            self.cutscene_key_up(code);
        }
        self.on_key_up(code);
    }
    /// Mouse motion while pointer-locked (relative dx / dy).
    pub fn mouse_move(&mut self, dx: f64, dy: f64) {
        if !self.pointer_locked {
            return;
        }
        // a cutscene has the camera: the mouse turns nothing, and a hand on
        // it shows the way out (the first thing a player tries)
        if self.hands_taken() {
            if let Some(p) = self.cut.as_mut() {
                p.mouse_moved += dx.abs() + dy.abs();
                if p.mouse_moved > crate::cutscene::play::HINT_MOUSE {
                    p.hint = crate::cutscene::play::HINT_FOR;
                    p.mouse_moved = 0.0;
                }
            }
            return;
        }
        let k = 0.0022 * self.settings.look;
        let dy = if self.settings.invert_y { -dy } else { dy };
        self.player.yaw -= dx * k;
        self.player.pitch = clamp(self.player.pitch - dy * k, -1.45, 1.45);
        self.mouse_dx += dx;
        self.mouse_dy += dy;
    }
    /// The mouse wheel (`d` > 0: towards you): turns the notebook's pages,
    /// one per `WHEEL_PAGE` of travel (a trackpad swipe would otherwise
    /// flip through the whole notebook), starting over when it turns back.
    pub fn wheel(&mut self, d: f64) {
        use crate::session::input::WHEEL_PAGE;
        if !self.journal_open {
            return;
        }
        let acc = &mut self.input.wheel_acc;
        if *acc * d < 0.0 {
            *acc = 0.0;
        }
        *acc += d;
        while self.input.wheel_acc >= WHEEL_PAGE {
            self.input.wheel_acc -= WHEEL_PAGE;
            self.journal_next();
        }
        while self.input.wheel_acc <= -WHEEL_PAGE {
            self.input.wheel_acc += WHEEL_PAGE;
            self.journal_prev();
        }
    }
    /// A click in the window. `target` is the element under the cursor (the HUD's
    /// hit test): a menu line ('menu:continue', …), 'journal-prev',
    /// 'journal-next', 'overlay' (anywhere on a card) or '' (the canvas).
    pub fn click(&mut self, target: &str) {
        if self.live_menu().is_some() {
            // Controls waiting for a key: a click is the left button
            if let Some(a) = self.menu.capture.take() {
                self.settings.rebind(a, "Mouse0");
                self.save_settings();
                return self.refresh_menu();
            }
            if self.menu.items.iter().any(|i| i.id == target) {
                return self.menu_choose(target);
            }
        }
        match target {
            "journal-prev" => self.journal_prev(),
            "journal-next" => self.journal_next(),
            // anywhere on a death or ending card goes on, once it is up
            "" if self.state == "dead" && self.live_menu().is_some() => self.restart(),
            "" if self.state == "ending" && self.live_menu().is_some() => self.end_ending(),
            _ => {
                // the canvas itself: re-lock the pointer while playing
                if self.state == "playing" && !self.pointer_locked {
                    self.want_pointer_lock = Some(true);
                }
            }
        }
    }
    /// Pointer lock was gained or lost.
    pub fn pointer_lock_changed(&mut self, locked: bool) {
        let was = std::mem::replace(&mut self.pointer_locked, locked);
        let blurred = std::mem::take(&mut self.input.blurred);
        // (only a change counts: losing focus releases the pointer here and
        // the window reports it once more)
        if !locked && was && self.state == "playing" {
            // (Settings can leave the world running when the window is left)
            if blurred && !self.settings.focus_pause {
                return;
            }
            self.pause();
        }
    }
    /// The window lost focus: held keys are dropped and pointer lock is released.
    pub fn blur(&mut self) {
        self.keys.clear();
        self.input.crouch_latched = false;
        self.input.run_latched = false;
        self.input.blurred = true;
        if self.pointer_locked {
            self.pointer_lock_changed(false);
        }
    }
    /// `audio_init()` — the audio module provides it; this forwards
    pub fn audio_init_hook(&mut self) {
        self.audio_init();
    }
}
