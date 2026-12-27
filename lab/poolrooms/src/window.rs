//! The walk through the Poolrooms, first person: in a window (the keys
//! below) or headless along a scripted path (`--walk`), the same walker.
//!
//! | key | does |
//! |---|---|
//! | W A S D | walk (1.6 m/s); ShiftLeft runs (3.6 m/s) |
//! | click | lock the pointer; the mouse then turns the view |
//! | F2 | a screenshot of the frame, to the output folder |
//! | R | back to where you came in |
//! | Esc | quit |
//!
//! The eye is 1.65 m over the ground (the deck, a tread, the basin's floor,
//! eased as it changes); the walls and the columns stop a body. The window's
//! frame loop is the engine's (`engine::app`); the set is drawn into the
//! window's drawable by the gfx layer directly, and the facade renderer is
//! given an empty frame on a tiny scratch target only so the loop presents.

use crate::set::{self, Set};
use engine::app::{AppCtx, AppHandler, Input};
use engine::dmath::DMath;
use engine::gfx::{Camera, ImageRgba, NativeTexture, Renderer as GfxRenderer};
use engine::png::write_rgba;
use engine::render::RenderGlobals;
use engine::scene::{Obj, new_scene, perspective_camera};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::MTLTexture;
use std::path::PathBuf;

/// The eye over the ground, and the two speeds.
pub const EYE: f64 = 1.65;
const WALK: f64 = 1.6;
const RUN: f64 = 3.6;
/// A body's radius against the walls and the columns.
const BODY: f64 = 0.32;
/// Where the walk comes in: by the door, looking across the water.
pub const START: (f64, f64, f64) = (7.4, 5.6, -0.885);

/// A first-person walker over the set's ground: `yaw` 0 looks toward -z and
/// turns right as it grows; `pitch` up.
pub struct Walker {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// the eye's height, eased toward the ground's
    y: f64,
    keys: Vec<String>,
}

impl Walker {
    pub fn new(at: (f64, f64, f64)) -> Walker {
        Walker { x: at.0, z: at.1, yaw: at.2, pitch: 0.0, y: set::ground(at.0, at.1) + EYE, keys: vec![] }
    }

    pub fn key(&mut self, name: &str, down: bool) {
        self.keys.retain(|k| k != name);
        if down {
            self.keys.push(name.to_string());
        }
    }

    /// The mouse while the pointer is locked: turn and tilt.
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.yaw += dx * 0.0022;
        self.pitch = (self.pitch - dy * 0.0022).clamp(-1.45, 1.45);
    }

    /// What the keys held ask for: forward and to the right, each in -1 .. 1.
    pub fn drive(&self) -> (f64, f64) {
        let on = |k: &str| self.keys.iter().any(|x| x == k) as i64 as f64;
        (on("KeyW") - on("KeyS"), on("KeyD") - on("KeyA"))
    }

    pub fn running(&self) -> bool {
        self.keys.iter().any(|k| k == "ShiftLeft" || k == "ShiftRight")
    }

    /// Step for `dt`: move as `drive` asks at the walk or the run, be stopped
    /// by the walls and the columns, follow the ground.
    pub fn step(&mut self, dt: f64, drive: (f64, f64), run: bool) {
        let (f, s) = drive;
        let len = (f * f + s * s).sqrt().max(1.0);
        let speed = if run { RUN } else { WALK };
        let (sn, cs) = self.yaw.dsin_cos();
        self.x += (sn * f + cs * s) * speed * dt / len;
        self.z += (-cs * f + sn * s) * speed * dt / len;
        // the walls: the hall's, and the corridor's where its opening is
        let (hx0, hx1, hz0, hz1) = set::HALL;
        let (cx0, cx1, _, cd) = (set::CORRIDOR.0, set::CORRIDOR.1, set::CORRIDOR.2, set::CORRIDOR.3);
        self.x = self.x.clamp(hx0 + BODY, hx1 - BODY);
        let in_corridor = self.x > cx0 + BODY && self.x < cx1 - BODY;
        let in_arch = self.x > set::ARCH.0 + BODY && self.x < set::ARCH.1 - BODY;
        self.z = self.z.clamp(
            if in_arch {
                set::HALL2.2 + BODY
            } else if in_corridor {
                hz0 - cd + BODY
            } else {
                hz0 + BODY
            },
            hz1 - BODY,
        );
        // in the second hall the walls are its own
        if self.z < hz0 - BODY {
            self.x = self.x.clamp(set::HALL2.0 + BODY, set::HALL2.1 - BODY);
        }
        // the columns: pushed out of each along its nearest face
        for [sx0, sx1, sz0, sz1] in set::solids() {
            let (nx, nz) = (self.x.clamp(sx0, sx1), self.z.clamp(sz0, sz1));
            let (dx, dz) = (self.x - nx, self.z - nz);
            let d = dx.dhypot(dz);
            if d < BODY {
                if d > 1e-6 {
                    self.x = nx + dx / d * BODY;
                    self.z = nz + dz / d * BODY;
                } else {
                    self.x = sx1 + BODY;
                }
            }
        }
        let ground = set::ground(self.x, self.z);
        self.y += (ground + EYE - self.y) * (1.0 - (-dt * 9.0).dexp());
    }

    pub fn target(&self) -> [f64; 3] {
        let (sn, cs) = self.yaw.dsin_cos();
        let (sp, cp) = self.pitch.dsin_cos();
        [self.x + sn * cp, self.y + sp, self.z - cs * cp]
    }

    pub fn camera(&self, aspect: f64) -> Camera {
        Camera::look_at(
            engine::math::Vec3::new(self.x, self.y, self.z),
            engine::math::Vec3::new(self.target()[0], self.target()[1], self.target()[2]),
            68.0,
            0.08,
            80.0,
        )
        .with_aspect(Some(aspect))
    }
}

/// The scripted walk for `--walk`: (x, z) points in order; the walker steers
/// for the next one. In by the door, along the deck, down the stair, into
/// the water and along it, back up, across to the ladder and the way out.
pub const PATH: [(f64, f64); 27] = [
    (7.4, 5.6),
    (4.0, 4.6),
    (0.0, 4.6),
    (-4.0, 4.2),
    (-6.2, 2.6),
    (-6.4, 1.4),
    (-5.6, 0.2),
    (-4.4, 0.0),
    (-3.0, 0.0),
    (-1.0, -0.8),
    (-0.6, -2.6),
    (-2.6, -2.8),
    (-4.4, -2.2),
    (-5.8, -1.8),
    (-6.6, -0.6),
    (-6.2, -4.0),
    (-2.0, -5.6),
    (2.0, -5.8),
    (5.6, -5.2),
    (5.6, -1.0),
    (4.6, 0.6),
    (3.5, -1.2),
    (3.5, -8.8),
    (1.6, -12.4),
    (5.6, -12.8),
    (3.5, -8.8),
    (3.5, -1.6),
];

/// Walk the scripted path headless: `every` seconds a frame, written under
/// `out/walk/` and returned for the sheet. The walker steers for the next
/// point and looks where it goes; the yaw turns toward the heading, eased,
/// as a person's head does.
pub fn walk_path(
    set: &mut Set,
    gfx: &mut GfxRenderer,
    w: u32,
    h: u32,
    every: f64,
    out: &PathBuf,
) -> Result<(Vec<String>, Vec<ImageRgba>), String> {
    let target = gfx.create_target(w, h).map_err(|e| format!("{e:?}"))?;
    let mut walker = Walker::new(START);
    let (mut t, mut next) = (0.0f64, 1usize);
    let (dt, mut shot_at, mut frames) = (1.0 / 60.0, 0.0f64, Vec::new());
    let dir = out.join("walk");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut names = vec![];
    while next < PATH.len() {
        let (px, pz) = PATH[next];
        let (dx, dz) = (px - walker.x, pz - walker.z);
        let heading = dx.datan2(-dz);
        let mut turn = heading - walker.yaw;
        turn = turn - (turn / std::f64::consts::TAU).round() * std::f64::consts::TAU;
        walker.yaw += turn * (1.0 - (-dt * 4.0).dexp());
        walker.step(dt, (1.0, 0.0), false);
        t += dt;
        set.animate(t as f32);
        if dx.dhypot(dz) < 0.35 {
            next += 1;
        }
        if t - shot_at >= every {
            shot_at = t;
            let stats = gfx.render(&set.scene, &walker.camera(w as f64 / h as f64), &set.settings, target).map_err(|e| format!("{e:?}"))?;
            let image = gfx.read_target(target).map_err(|e| format!("{e:?}"))?;
            let name = format!("walk_{:03}.png", frames.len());
            let path = dir.join(&name);
            write_rgba(&path.to_string_lossy(), image.width, image.height, &image.data).map_err(|e| format!("{}: {e}", path.display()))?;
            println!(
                "  {name:14} t={t:5.1} s  at ({:.1}, {:.1}) eye {:.2}  draws={} tris={}",
                walker.x, walker.z, walker.y, stats.draw_calls, stats.triangles
            );
            names.push(name);
            frames.push(image);
        }
    }
    Ok((names, frames))
}

/// Open the window and walk the set until Esc.
pub fn run(mut set: Set, out: PathBuf) {
    // the room probe first, on a renderer of its own: the window's glossy
    // surfaces mirror the place from its first frame
    if let Ok(mut r) = engine::gfx::Renderer::new() {
        let _ = set.bake_probe(&mut r);
    }
    engine::app::run(
        engine::app::AppConfig { title: "the Poolrooms".into(), width: 1280.0, height: 800.0, fullscreen: false },
        Window::new(set, out),
    );
}

/// The window.
pub struct Window {
    pub set: Set,
    gfx: GfxRenderer,
    walker: Walker,
    /// seconds since the last ripple the player's wading sent
    wake: f64,
    blank: Obj,
    camera: Obj,
    scratch: Option<Retained<ProtocolObject<dyn MTLTexture>>>,
    shots: usize,
    time: f32,
    out: PathBuf,
}

impl Window {
    pub fn new(set: Set, out: PathBuf) -> Window {
        let gfx = GfxRenderer::new().unwrap_or_else(|e| panic!("no graphics backend: {e:?}"));
        let camera = perspective_camera(60.0, 1.0, 0.1, 10.0);
        camera.set_pos(0.0, 0.0, 3.0);
        Window { set, gfx, walker: Walker::new(START), wake: 0.0, blank: new_scene(), camera, scratch: None, shots: 0, time: 0.0, out }
    }

    /// A screenshot: the frame as it is, offscreen, to the output folder.
    fn screenshot(&mut self, w: u32, h: u32) {
        let Ok(target) = self.gfx.create_target(w, h) else { return };
        let camera = self.walker.camera(w as f64 / h as f64);
        let _ = self.gfx.render(&self.set.scene, &camera, &self.set.settings, target);
        if let Ok(image) = self.gfx.read_target(target) {
            let path = self.out.join(format!("window_{:02}.png", self.shots));
            if write_rgba(&path.to_string_lossy(), image.width, image.height, &image.data).is_ok() {
                self.shots += 1;
                println!("screenshot: {}", path.display());
            }
        }
    }
}

impl AppHandler for Window {
    fn init(&mut self, ctx: &mut AppCtx) {
        let _ = ctx;
        self.scratch = Some(ctx.renderer.offscreen_target(8, 8));
    }

    fn frame(&mut self, ctx: &mut AppCtx, dt: f64) {
        let dt = dt.min(0.05);
        self.time += dt as f32;
        let drive = self.walker.drive();
        let run = self.walker.running();
        let (px, pz) = (self.walker.x, self.walker.z);
        self.walker.step(dt, drive, run);
        // wading in the pool, the water answers each step: a ripple under the player
        self.wake += dt;
        let (bx0, bx1, bz0, bz1) = set::POOL;
        let wading = self.walker.x > bx0 && self.walker.x < bx1 && self.walker.z > bz0 && self.walker.z < bz1;
        if wading && self.wake > 0.75 && ((self.walker.x - px).dhypot(self.walker.z - pz) > 1e-4 || run) {
            self.wake = 0.0;
            self.set.ripple_from(self.walker.x, self.walker.z);
        }
        self.set.animate(self.time);
        let Some(drawable) = ctx.drawable else { return };
        let (w, h) = (drawable.width(), drawable.height());
        // an empty frame on the scratch target: the loop presents after the
        // facade has drawn; the set is drawn over the drawable by the gfx layer
        if let Some(scratch) = &self.scratch {
            ctx.renderer.render(&self.blank, &self.camera, &RenderGlobals::default(), &[], scratch, 8, 8);
        }
        let external: &ProtocolObject<dyn MTLTexture> = drawable;
        let native = NativeTexture((&external as *const &ProtocolObject<dyn MTLTexture>) as *mut std::ffi::c_void);
        let camera = self.walker.camera(w as f64 / h as f64);
        unsafe {
            if let Err(e) = self.gfx.render_to_native(&self.set.scene, &camera, &self.set.settings, &[], w as u32, h as u32, native) {
                eprintln!("poolrooms: render: {e:?}");
            }
        }
    }

    fn input(&mut self, ctx: &mut AppCtx, ev: Input) {
        match ev {
            Input::KeyDown(k, false) => {
                match k.as_str() {
                    "Escape" => ctx.quit(),
                    "F2" => self.screenshot(ctx.physical_size().0 as u32, ctx.physical_size().1 as u32),
                    "KeyR" => self.walker = Walker::new(START),
                    _ => {}
                }
                self.walker.key(&k, true);
            }
            Input::KeyDown(k, true) => self.walker.key(&k, true),
            Input::KeyUp(k) => self.walker.key(&k, false),
            Input::MouseDown(0) => ctx.set_pointer_lock(true),
            Input::MouseMove(dx, dy) => self.walker.look(dx, dy),
            _ => {}
        }
    }
}
