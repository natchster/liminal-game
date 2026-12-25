//! `place_props` second half: the weather extras (core_props/weather_fx.rs),
//! light switches, paper piles, lore notes, the pool room, the robot vacuum,
//! the safe room, plant / window zones, the broken elevator, elevators, the
//! floor hole, barricades, wall mirrors, the absurd tableaux, graffiti and
//! the pickup bobbing animator. See `core_props/mod.rs` for `PropsCtx` and
//! the builders.
//!
//! Every call into other modules (`take`, the builders, `wall_adj_spot`,
//! `alt_path_exists`, the lore tables) goes through `core_props::seam`, so
//! the tests can replay a recorded hand-off state.
//!
//! Records other modules read (keys as player.rs expects them):
//! * `g.light_switches[i]`: `g` = the switch group, `x`/`z` = its world
//!   position, `panels` = the controlled panel indices, `objs["rocker"]`,
//!   `f["motionCooldown"]`, `b["wasInRange"]`; the placard text is the
//!   group's `user().s["label"]`. Flipping is `g.flip_light_switch(i, cause)`.
//! * `vacuum_bot`: heading → `dir`, pick timer → `timer`, follow time →
//!   `follow_t`, speed / spin phase / chase / stun time → `f[..]`, the home
//!   LED → `objs["homeBtn"]`. Its interactable's `pos` is a copy, not a
//!   reference, so the bobbing animator keeps it on the bot.
//! * `g.haunted_candles[i]`: see core_props/weather_fx.rs.
use crate::base::numeric::hypot2;
use crate::base::records::*;
use crate::core_props::seam::*;
use crate::core_props::weather_fx::{jitter_pos, off_wall};
use crate::core_props::*;
use crate::prelude::*;
use crate::visuals::textures::{HandOpts, TextTexOpts, handwritten_tex, text_tex};
use std::collections::HashMap;

/// The floor of a pool room's pool, sunken under the room's (m): its
/// walls are seen down to it, and the light map holds it (`light_floor_at`)
pub const POOL_FLOOR: f64 = -0.55;

/// The names hand-written on the switch placards
const SWITCH_PLACARD_NAMES: [&str; 10] =
    ["STORAGE", "HALL A", "HALL B", "BATHROOM", "OFFICE 3", "BASEMENT", "ELEVATOR", "BREAKROOM", "STAIR C", "ARCHIVE"];
/// The owner names on the vacuum's name plate
const VAC_NAMES: [&str; 8] = ["ELIAS", "M. RANDOLPH", "K. YU", "A. BAKER", "CHESTER", "BUDDY", "CARL", "PROPERTY OF 7-B"];
/// What people shut in here wrote on the walls (`core_props::graffiti`;
/// `LORE.md`, *Writing on the walls*): in the first person, to someone,
/// dated as they believed; never a rule, the way, an instruction, a level,
/// a creature's habit or an anomaly, never E.'s or M.'s (no day counts: his
/// tallies are his), reviewed by the lore-keeper
pub(crate) const SCRAWL_POOL: &[&str] = &[
    "HELP ME",
    "I'M STILL HERE",
    "HELLO ?",
    "MOTHER WHERE ARE YOU",
    "GOODNIGHT",
    "PLEASE LEAVE A LIGHT ON",
    "TELL MY MOTHER I TRIED",
    "WAIT FOR ME",
    "DAN I WAITED",
    "WE WERE FOUR. NOW TWO",
    "SORRY SORRY SORRY",
    "LUCY I LOVE YOU",
    "NOT AGAIN",
    "SLEPT HERE 3 NIGHTS",
    "I MISS THE RAIN",
    "IT'S MY BIRTHDAY",
    "14 MARCH. COLD",
    "I KEPT WALKING",
    "K LOVES J",
    "I DON'T KNOW HOW LONG",
    "R.T. WAS HERE",
    "I'M SO COLD",
    "SAM SAM SAM",
    "I WANT TO GO HOME",
    "HAPPY ANNIVERSARY JO",
];
/// the hand-written tape label style of the switch placards / vacuum name plate
fn tape_hand(w: f64, h: f64) -> HandOpts {
    HandOpts { color: "rgba(30,20,10,0.95)".into(), thickness: 3.0, jitter: 1.4, wobble: 1.1, w, h, ..Default::default() }
}

impl Game {
    /// The second half of `place_props`.
    pub fn place_props_tail(&mut self, cx: &mut PropsCtx, dist: &[i32]) {
        let _ = dist;
        kind!(self, "weather_extras", self.tail_weather_extras(cx));
        kind!(self, "light_switches", self.tail_light_switches(cx));
        kind!(self, "paper_piles", self.tail_paper_piles(cx));
        kind!(self, "lore_notes", self.tail_lore_notes(cx));
        kind!(self, "pool_room", self.tail_pool_room(cx));
        let vac = kind!(self, "robot_vacuum", self.tail_robot_vacuum(cx));
        kind!(self, "safe_room", self.tail_safe_room(cx));
        kind!(self, "plant_zone", self.tail_plant_zone(cx));
        // the windows (`core_props::window`): chosen here, finished on the final walls
        kind!(self, "windows", crate::core_props::window::place_windows(self, cx));
        kind!(self, "broken_elevator", self.tail_broken_elevator(cx));
        kind!(self, "elevators", self.tail_elevators(cx));
        kind!(self, "floor_hole", self.tail_floor_hole(cx));
        kind!(self, "barricades", self.tail_barricades(cx));
        kind!(self, "wall_mirrors", self.tail_wall_mirrors(cx));
        kind!(self, "tableaux", self.tail_tableaux(cx));
        kind!(self, "graffiti", self.tail_graffiti(cx));
        self.tail_bobbing(vac);
    }

    /// Flip light switch `i`:
    /// toggle `on`, the rocker, the controlled panels' `switched_off`, the click,
    /// and 'THE SWITCH FLIPPED ON ITS OWN' when `cause == "motion"`. (Called by player.rs.)
    pub fn flip_light_switch(&mut self, i: usize, cause: &str) {
        let Some(sw) = self.light_switches.get_mut(i) else { return };
        sw.on = !sw.on;
        let on = sw.on;
        if let Some(r) = sw.objs.get("rocker") {
            r.rotation().x = if on { -0.35 } else { 0.35 };
        }
        let idxs = sw.panels.clone();
        for idx in idxs {
            let Some(pn) = self.panels.get_mut(idx) else { continue };
            pn.switched_off = !on;
        }
        if self.ac.is_some() {
            self.noise_burst(0.02, 3200.0, 4.0, 0.10, "bandpass", None, 0.0, 0.0);
            self.blip(400.0, 0.04, "square", 0.05, None, 0.0, 0.0);
        }
        // motion-triggered flips add a small drama beat
        if cause == "motion" {
            self.show_msg("THE SWITCH FLIPPED ON ITS OWN", 1.4);
        }
    }

    /// LIGHT SWITCHES: 1-2 wall switches, each controls the four nearest
    /// ceiling panels; ~30% are faulty (flip by themselves, see `update_player`).
    fn tail_light_switches(&mut self, cx: &mut PropsCtx) {
        let switch_count = irand(1, 2);
        for _ in 0..switch_count {
            let Some(c) = s_take(self, cx, true) else { break };
            let Some(spot) = s_wall_adj_spot(self, c.x, c.z) else { continue };
            let g = group();
            g.set_pos_v(&off_wall(&spot, 0.02));
            g.position().y = 1.42;
            g.rotation().y = spot.yaw;
            // wall plate (cream plastic)
            let plate = mesh(pg("Props__switch_plate", box_geo!(0.10, 0.16, 0.012)), lambert!({ color: 0xe6ddc4 }));
            g.add(&plate);
            // recessed rocker housing
            let housing = mesh(pg("Props__switch_housing", box_geo!(0.06, 0.10, 0.006)), lambert!({ color: 0x2a2418 }));
            housing.position().z = 0.010;
            g.add(&housing);
            // the rocker itself. Rest position: tilted "on"
            let rocker = mesh(pg("Props__switch_rocker", box_geo!(0.05, 0.08, 0.020)), lambert!({ color: 0xf2e9c8, emissive: 0x0a0805 }));
            rocker.position().z = 0.017;
            rocker.rotation().x = -0.35;
            g.add(&rocker);
            // tiny screw dots on the plate corners
            for (sx, sy) in [(-0.04, 0.06), (0.04, 0.06), (-0.04, -0.06), (0.04, -0.06)] {
                let screw = mesh(circle_geo!(0.0035, 6), lambert!({ color: 0x8a806c }));
                screw.set_pos(sx, sy, 0.007);
                g.add(&screw);
            }
            // hand-written placard just above the plate
            let placard_name = choice(&SWITCH_PLACARD_NAMES);
            let placard_tex = handwritten_tex(placard_name, &tape_hand(256.0, 64.0));
            let placard = mesh(plane_geo!(0.12, 0.035), basic_mat!({ map: placard_tex, transparent: true }));
            placard.set_pos(0, 0.11, 0.011);
            g.add(&placard);
            // masking-tape strip behind the placard
            let tape = mesh(plane_geo!(0.13, 0.04), basic_mat!({ color: 0xe8dcb8, transparent: true, opacity: 0.75 }));
            tape.set_pos(0, 0.11, 0.010);
            tape.rotation().z = rand2(-0.10, 0.10);
            g.add(&tape);
            // placard slightly in front of the tape, with its tilt
            placard.position().z = 0.012;
            placard.rotation().z = tape.rot().z;
            self.world.add(&g);
            // controlled panels — 4 nearest, captured at build time (stable sort)
            let (px, pz) = (g.pos().x, g.pos().z);
            let mut by_d: Vec<(usize, f64)> =
                self.panels.iter().enumerate().map(|(idx, p)| (idx, (p.wx - px) * (p.wx - px) + (p.wz - pz) * (p.wz - pz))).collect();
            by_d.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
            let nearest: Vec<usize> = by_d.iter().take(4).map(|x| x.0).collect();
            let is_faulty = rnd() < 0.3;
            let i_sw = self.light_switches.len();
            let mut sw = LightSwitch {
                g: Some(g.clone()),
                x: g.pos().x,
                z: g.pos().z,
                on: true,
                faulty: is_faulty,
                panels: nearest,
                ..Default::default()
            };
            sw.objs.insert("rocker".into(), rocker.clone());
            sw.f.insert("motionCooldown".into(), 0.0);
            sw.b.insert("wasInRange".into(), false);
            g.user().s.insert("label".into(), placard_name.to_string());
            self.light_switches.push(sw);
            let mut use_pos = g.pos();
            use_pos.add_scaled_vector(&spot.normal, 0.7);
            use_pos.y = EYE;
            let prompt = if is_faulty { "[E] LIGHT SWITCH  (bad wiring)" } else { "[E] LIGHT SWITCH" };
            self.interact(use_pos, 1.2, prompt, |_| true, move |g| g.flip_light_switch(i_sw, "player"));
        }
    }

    /// PAPER PILES: rare (0-2 per level), picked up in `update_player`
    fn tail_paper_piles(&mut self, cx: &mut PropsCtx) {
        let paper_count = if rnd() < 0.65 {
            1
        } else if rnd() < 0.35 {
            2
        } else {
            0
        };
        for _ in 0..paper_count {
            let Some(c) = s_take(self, cx, false) else { break };
            let built = s_build(self, cx, TailBuild::PaperPile);
            built.g.set_pos_v(&jitter_pos(self, &c, 0.0));
            built.g.rotation().y = rand1(PI * 2.0);
            self.world.add(&built.g);
            self.papers.push(PaperPile { g: built.g.clone(), taken: false });
        }
    }

    /// A torn page on the floor, one corner curled up, typed: lit only as
    /// the floor is (no glow). Its children: the sheet, the corner's pivot
    /// (`turn_down_note`), the type (`ink_note`). A note that
    /// continues a story already begun is written in that story's ink
    /// (`ink_of` its colour), which only a near look tells.
    pub(crate) fn build_lore_note_mesh(&mut self, boosted: bool, arc_color: Option<u32>) -> Obj {
        // a sheet of typewriter bond (Blender family `torn_note_mannequin_and_wall_clock`): US letter, folded
        // in three and once more, its lower third torn away, its top right
        // corner curled up (or, read, folded down over it: `turn_down_note`),
        // typed in Courier; the sheet's frame: x across the page from its
        // left edge, z down it from its head
        use crate::assets::props::{prop_part_as_modelled, prop_part_info};
        let g = group();
        let ink = match arc_color {
            Some(c) if boosted && c != 0 => ink_of(c),
            _ => INK,
        };
        // the page in the note's frame: turned so the dog-ear's fold runs
        // along x, the page's middle at the origin
        let th = 1.25 * PI;
        let (s, c) = th.dsin_cos();
        let turn = |x: f64, z: f64| (x * c + z * s, -x * s + z * c);
        let (mx, mz) = (NOTE_W - NOTE_A / 2.0, NOTE_A / 2.0); // the fold's middle on the page
        let (dx, dz) = turn(NOTE_W / 2.0 - mx, NOTE_MID - mz);
        let (fx, fz) = (-dx, -dz); // ... in the note's frame
        let (tx, tz) = turn(mx, mz);
        let (sx, sz) = (fx - tx, fz - tz);
        let sheet_geo = prop_part_as_modelled("Real__noteSheet").unwrap_or_else(|| {
            let b = box_geo!(NOTE_W, 0.0003, 0.18);
            b.translate(NOTE_W / 2.0, NOTE_BASE, 0.09);
            b
        });
        // where the page lies in its texture (the part's bounds give its UVs)
        let bounds = prop_part_info("Real__noteSheet").map_or((0.0, NOTE_W, 0.0, 0.18), |m| (m.fmin[0], m.fmax[0], m.fmin[2], m.fmax[2]));
        let sheet = mesh(sheet_geo.clone(), lambert!({ map: &note_paper_tex(bounds) }));
        sheet.rotation().y = th;
        sheet.set_pos(sx, 0, sz);
        g.add(&sheet);
        // the corner (child 1): modelled folded down flat (`turn_down_note`
        // puts its pivot at (0.08, 0.0115, 0.11), unturned); here lifted
        // back along its fold, curled up off the floor
        let pivot = group();
        if let Some(geo) = prop_part_as_modelled("Real__noteCorner") {
            let corner = mesh(geo, lambert!({ map: &note_corner_tex() }));
            let (ox, oy, oz) = (fx - 0.08, NOTE_BASE + 0.0006 - 0.0115, fz - 0.11);
            corner.set_pos(ox, oy, oz);
            pivot.add(&corner);
            let a = PI - NOTE_CURL;
            let (sa, ca) = a.dsin_cos();
            pivot.set_pos(fx - ox, NOTE_BASE - (oy * ca - oz * sa), fz - (oy * sa + oz * ca));
            pivot.rotation().x = a;
        }
        g.add(&pivot);
        // its type (child 2), in the note's ink: on the same sheet, drawn over it
        let typed = mesh(
            sheet_geo,
            lambert!({ map: &note_type_tex(bounds), color: ink, transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -2, polygonOffsetUnits: -2 }),
        );
        typed.rotation().y = th;
        typed.set_pos(sx, 0, sz);
        g.add(&typed);
        g
    }

    /// A note you have read (when every note here was read): its curled
    /// corner turned down flat over it, as you left it
    pub(crate) fn turn_down_note(g: &Obj) {
        if let Some(curl) = g.children().get(1) {
            curl.set_pos(0.08, 0.0115, 0.11);
            curl.rotation().x = 0.0;
            curl.rotation().z = 0.0;
        }
    }

    /// A note's writing, in `color`'s ink (its type keeps its print)
    pub(crate) fn ink_note(g: &Obj, color: u32) {
        for line in g.children().iter().skip(2) {
            let m = match line.try_mat() {
                Some(old) => old.duplicate(),
                None => lambert!(),
            };
            m.set_color(ink_of(color));
            line.set_mat(m);
        }
    }

    /// LORE NOTES: 2–4 per level (plus the level's anomaly notes first), each
    /// an unread id when possible, lying as paper lies (no glow, no mark on
    /// the wall: `docs/design/SECRETS.md` 3).
    fn tail_lore_notes(&mut self, cx: &mut PropsCtx) {
        let n = s_lore_count(self);
        let has_scp = |g: &Game, i: usize| s_lore_scp(g, i).is_some_and(|s| !s.is_empty());
        // prefer ids the player hasn't found; anomaly notes never join the pool
        let mut unread = vec![];
        for i in 0..n {
            if !self.lore_found.contains(&i) && !has_scp(self, i) {
                unread.push(i);
            }
        }
        // a lore entry's id is its index in `LORE_ENTRIES`
        let mut pool: Vec<usize> = if !unread.is_empty() { unread } else { (0..n).filter(|&i| !has_scp(self, i)).collect() };
        let mut i = pool.len() as i64 - 1;
        while i > 0 {
            let j = (rnd() * (i + 1) as f64).floor() as usize;
            pool.swap(i as usize, j);
            i -= 1;
        }
        let scp_notes: Vec<usize> = match self.level_scp.clone().filter(|s| !s.is_empty()) {
            Some(l) => (0..n).filter(|&i| s_lore_scp(self, i).as_deref() == Some(l.as_str())).collect(),
            None => vec![],
        };
        let mut all = scp_notes.clone();
        all.extend(pool);
        let pool = all;
        let note_count = irand(2, 4) + scp_notes.len() as i64;

        let mut i = 0i64;
        while i < note_count {
            let c = s_take(self, cx, false);
            let Some(c) = c else { break };
            if i as usize >= pool.len() {
                break;
            }
            let id = pool[i as usize];
            i += 1;
            let arc_for_note = s_lore_arc_for(self, id);
            let arc_color = arc_for_note.map(|a| s_lore_arc_color(self, a));
            let boosted = s_lore_note_boosted(self, id);
            let m = self.build_lore_note_mesh(boosted, arc_color);
            m.set_pos_v(&jitter_pos(self, &c, 0.0));
            m.rotation().y = rand1(PI * 2.0);
            self.world.add(&m);
            self.lore_notes.push(LoreNote { g: m.clone(), taken: false, id });
            // (the draws of the wall's mark that once pointed at it, kept so
            // nothing placed after it moves: a note lies as paper lies)
            if s_wall_adj_spot(self, c.x, c.z).is_some() {
                let _ = (rand2(-0.05, 0.05), rand2(-0.10, 0.10));
            }
        }
    }

    /// POOL ROOM at the location `build_world` reserved (`g.pool_plan`):
    /// tiled sunken floor and walls, curb, ladder, a waving water surface,
    /// sheen and floating beach balls. Walkable: tiles reserved, grid open.
    fn tail_pool_room(&mut self, cx: &mut PropsCtx) {
        let Some(plan) = self.pool_plan.take() else { return };
        let (x, z, pw, ph) = (plan.x, plan.z, plan.pw, plan.ph);
        let trim_w = 0.20; // width of the poured-tile perimeter curb
        let min_x = self.wx(x) - CELL / 2.0 + trim_w;
        let max_x = self.wx(x + pw - 1) + CELL / 2.0 - trim_w;
        let min_z = self.wz(z) - CELL / 2.0 + trim_w;
        let max_z = self.wz(z + ph - 1) + CELL / 2.0 - trim_w;
        let pool_width = max_x - min_x;
        let pool_depth = max_z - min_z;
        let (pcx, pcz) = ((min_x + max_x) / 2.0, (min_z + max_z) / 2.0);
        let water_y = 0.08;
        let bottom_y = POOL_FLOOR;
        // ---- tiled pool bottom (big 4x4 aqua tiles with grout + stains) ----
        let pool_bottom_tex = canvas_tex(512, 512, |ctx, w, h| {
            ctx.set_fill_style("#3d7a95");
            ctx.fill_rect(0, 0, w, h);
            let tile_size = 128.0;
            let mut y = 0.0;
            while y < h {
                let mut x = 0.0;
                while x < w {
                    let shade = irand(-8, 8);
                    ctx.set_fill_style(format!("rgb({},{},{})", 61 + shade, 122 + shade, 149 + shade));
                    ctx.fill_rect(x + 3.0, y + 3.0, tile_size - 6.0, tile_size - 6.0);
                    for _ in 0..6 {
                        ctx.set_fill_style(format!("rgba(0,20,30,{})", rand2(0.15, 0.30)));
                        ctx.fill_rect(x + rand2(4.0, tile_size - 4.0), y + rand2(4.0, tile_size - 4.0), rand2(2.0, 5.0), rand2(2.0, 5.0));
                    }
                    x += tile_size;
                }
                y += tile_size;
            }
            // grout lines
            ctx.set_fill_style("#1a3244");
            let mut y = 0.0;
            while y <= h {
                ctx.fill_rect(0, y - 3.0, w, 6);
                y += tile_size;
            }
            let mut x = 0.0;
            while x <= w {
                ctx.fill_rect(x - 3.0, 0, 6, h);
                x += tile_size;
            }
            // moldy patches at grout intersections
            for _ in 0..6 {
                let gx = rand2(0.0, w / tile_size).floor() * tile_size;
                let gy = rand2(0.0, h / tile_size).floor() * tile_size;
                ctx.set_fill_style(format!("rgba(50,90,30,{})", rand2(0.2, 0.4)));
                ctx.begin_path();
                ctx.arc(gx, gy, rand2(6.0, 18.0), 0, 7);
                ctx.fill();
            }
            ctx.set_fill_style("#0a1a24");
            ctx.set_font("bold 24px sans-serif");
            ctx.set_text_align("center");
            ctx.fill_text("3 FT", 64, 68);
        });
        pool_bottom_tex.set_repeat_wrapping();
        pool_bottom_tex.t().repeat.set(pool_width / 1.5, pool_depth / 1.5);
        let pool_floor = mesh(plane_geo!(pool_width, pool_depth), lambert!({ map: pool_bottom_tex }));
        pool_floor.rotation().x = -PI / 2.0;
        pool_floor.set_pos(pcx, bottom_y, pcz);
        self.world.add(&pool_floor);
        // ---- pool side walls (4 panels from y=0 down to `bottom_y`) ----
        let wall_tile_tex = canvas_tex(256, 256, |ctx, w, h| {
            ctx.set_fill_style("#6a9db0");
            ctx.fill_rect(0, 0, w, h);
            let t = 64.0; // tile size on walls
            let mut y = 0.0;
            while y < h {
                let mut x = 0.0;
                while x < w {
                    let shade = irand(-6, 6);
                    ctx.set_fill_style(format!("rgb({},{},{})", 106 + shade, 157 + shade, 176 + shade));
                    ctx.fill_rect(x + 2.0, y + 2.0, t - 4.0, t - 4.0);
                    x += t;
                }
                y += t;
            }
            ctx.set_fill_style("#2a4658");
            let mut y = 0.0;
            while y <= h {
                ctx.fill_rect(0, y - 2.0, w, 4);
                y += t;
            }
            let mut x = 0.0;
            while x <= w {
                ctx.fill_rect(x - 2.0, 0, 4, h);
                x += t;
            }
        });
        wall_tile_tex.set_repeat_wrapping();
        let wall_depth = bottom_y.abs();
        let _pool_wall_mat = lambert!({ map: wall_tile_tex.clone() });
        // four pool side walls: [pos x, y, z, size x, y, z, u repeat]
        let side_configs = [
            [pcx, bottom_y / 2.0, min_z, pool_width, wall_depth, 0.02, pool_width / 0.7],
            [pcx, bottom_y / 2.0, max_z, pool_width, wall_depth, 0.02, pool_width / 0.7],
            [min_x, bottom_y / 2.0, pcz, 0.02, wall_depth, pool_depth, pool_depth / 0.7],
            [max_x, bottom_y / 2.0, pcz, 0.02, wall_depth, pool_depth, pool_depth / 0.7],
        ];
        for [px, py, pz, sx, sy, sz, ur] in side_configs {
            // a texture clone per wall so each has its own UV repeat
            let t = wall_tile_tex.duplicate();
            t.needs_update();
            t.set_repeat_wrapping();
            t.t().repeat.set(ur, wall_depth / 0.7);
            let mat = lambert!({ map: t });
            let wall = mesh(box_geo!(sx, sy, sz), mat);
            wall.set_pos(px, py, pz);
            self.world.add(&wall);
        }
        // ---- perimeter curb (thick ceramic tile trim around the pool) ----
        let curb_tex = canvas_tex(128, 128, |ctx, w, h| {
            ctx.set_fill_style("#e0dabf");
            ctx.fill_rect(0, 0, w, h);
            let t = 32.0;
            let mut y = 0.0;
            while y < h {
                let mut x = 0.0;
                while x < w {
                    let shade = irand(-6, 6);
                    ctx.set_fill_style(format!("rgb({},{},{})", 224 + shade, 218 + shade, 191 + shade));
                    ctx.fill_rect(x + 2.0, y + 2.0, t - 4.0, t - 4.0);
                    x += t;
                }
                y += t;
            }
            ctx.set_fill_style("#8a856a");
            let mut y = 0.0;
            while y <= h {
                ctx.fill_rect(0, y - 1.0, w, 2);
                y += t;
            }
            let mut x = 0.0;
            while x <= w {
                ctx.fill_rect(x - 1.0, 0, 2, h);
                x += t;
            }
            // occasional puddle-wet stains
            for _ in 0..6 {
                ctx.set_fill_style(format!("rgba(80,80,60,{})", rand2(0.10, 0.25)));
                ctx.begin_path();
                ctx.arc(rand1(w), rand1(h), rand2(6.0, 14.0), 0, 7);
                ctx.fill();
            }
        });
        curb_tex.set_repeat_wrapping();
        let _curb_mat = lambert!({ map: curb_tex.clone() });
        let world = self.world.clone();
        let draw_curb = |x0: f64, z0: f64, x1: f64, z1: f64| {
            let len = hypot2(x1 - x0, z1 - z0);
            let t = curb_tex.duplicate();
            t.needs_update();
            t.set_repeat_wrapping();
            t.t().repeat.set(len / 0.3, 1.0);
            let mat = lambert!({ map: t });
            // 4 cm-tall curb, 20 cm wide
            let strip = mesh(pg("Props__pool_curb", box_geo!(len, 0.06, trim_w)), mat);
            strip.set_pos((x0 + x1) / 2.0, 0.03, (z0 + z1) / 2.0);
            strip.rotation().y = (z1 - z0).datan2(x1 - x0);
            world.add(&strip);
        };
        // top/bottom curbs
        draw_curb(min_x - trim_w / 2.0, min_z - trim_w / 2.0, max_x + trim_w / 2.0, min_z - trim_w / 2.0);
        draw_curb(min_x - trim_w / 2.0, max_z + trim_w / 2.0, max_x + trim_w / 2.0, max_z + trim_w / 2.0);
        // left/right curbs (length along Z)
        draw_curb(min_x - trim_w / 2.0, min_z + trim_w / 2.0, min_x - trim_w / 2.0, max_z - trim_w / 2.0);
        draw_curb(max_x + trim_w / 2.0, min_z + trim_w / 2.0, max_x + trim_w / 2.0, max_z - trim_w / 2.0);
        // depth marker painted on the closest curb
        let depth_mark = mesh(
            plane_geo!(0.20, 0.05),
            basic_mat!({
                map: text_tex("3 FT", &TextTexOpts { w: 128.0, h: 32.0, font: "bold 28px sans-serif".into(), color: "#0a1a24".into(), glow: 0.0, ..Default::default() }),
                transparent: true,
            }),
        );
        depth_mark.rotation().x = -PI / 2.0;
        depth_mark.set_pos(pcx, 0.062, min_z - trim_w / 2.0);
        self.world.add(&depth_mark);
        // the depth under the water: a dark teal backing plane 3 cm down
        let pool_tint_mat = basic_mat!({ color: 0x1f3d45, transparent: true, opacity: 0.55, side: DoubleSide, depthWrite: false });
        let pool_tint = mesh(plane_geo!(pool_width * 0.98, pool_depth * 0.98), pool_tint_mat);
        // caustics on the bottom, over the tiles: the surface's ripples
        // focusing the light into nets (the reference batch), additive and
        // faint, drifting on the clock with the waves above
        let caustics_mat = basic_mat!({
            map: &crate::visuals::textures::caustics_tex(),
            transparent: true,
            opacity: 0.30,
            blending: AdditiveBlending,
            depthWrite: false
        });
        if let Some(tex) = caustics_mat.r().map.as_ref() {
            tex.t().repeat = Vec2::new(2.0, 2.0);
        }
        let caustics = mesh(plane_geo!(pool_width * 0.98, pool_depth * 0.98), &caustics_mat);
        caustics.rotation().x = -PI / 2.0;
        caustics.set_pos(pcx, water_y - 0.05, pcz);
        self.world.add(&caustics);
        if let Some(tex) = caustics_mat.r().map.clone() {
            self.animate(move |_, _, t| {
                tex.t().offset.x = (t * 0.013).rem_euclid(1.0);
                tex.t().offset.y = (t * 0.009).rem_euclid(1.0);
            });
        }
        // the second layer, another scale and speed, crossing the first:
        // what keeps a scrolling pattern from reading as a sheet
        let caustics2_mat = basic_mat!({
            map: &crate::visuals::textures::caustics_tex(),
            transparent: true,
            opacity: 0.18,
            blending: AdditiveBlending,
            depthWrite: false
        });
        if let Some(tex) = caustics2_mat.r().map.clone() {
            tex.t().repeat = Vec2::new(3.7, 2.9);
            tex.t().offset.x = 0.31;
            tex.t().offset.y = 0.17;
            self.animate(move |_, _, t| {
                tex.t().offset.x = (0.31 - t * 0.011).rem_euclid(1.0);
                tex.t().offset.y = (0.17 + t * 0.017).rem_euclid(1.0);
            });
        }
        let caustics2 = mesh(plane_geo!(pool_width * 0.98, pool_depth * 0.98), &caustics2_mat);
        caustics2.rotation().x = -PI / 2.0;
        caustics2.set_pos(pcx, water_y - 0.045, pcz);
        self.world.add(&caustics2);
        pool_tint.rotation().x = -PI / 2.0;
        pool_tint.set_pos(pcx, water_y - 0.03, pcz);
        self.world.add(&pool_tint);
        // water surface: still, chlorinated, greyed by the room's light, a faint
        // glow so it reads in the dark; the Phong kind gives it the screen-space
        // reflection of the room and the lamps' glints (the legacy pass reflects
        // translucent Phong surfaces too)
        let water_mat = phong!({
            color: 0x527f88,
            emissive: 0x0b181c,
            specular: 0x4e5458,
            shininess: 160,
            transparent: true,
            opacity: 0.62,
            side: DoubleSide
        });
        let water = mesh(plane_geo!(pool_width, pool_depth, 24, 24), water_mat);
        water.rotation().x = -PI / 2.0;
        water.set_pos(pcx, water_y, pcz);
        self.world.add(&water);
        let wgeo = water.geo();
        let water_base: Vec<f32> = wgeo.g().position.clone();
        self.animate(move |_g, _dt, t| {
            let mut gg = wgeo.g();
            let count = water_base.len() / 3;
            for i in 0..count {
                let (bx, bz) = (water_base[i * 3] as f64, water_base[i * 3 + 2] as f64);
                gg.position[i * 3 + 2] = bz as f32;
                // two crossing wave patterns (written into the plane's local y)
                gg.position[i * 3 + 1] =
                    ((t * 1.8 + bx * 2.2 + bz * 1.3).dsin() * 0.025 + (t * 1.1 + bx * 0.9 - bz * 1.7).dsin() * 0.020) as f32;
            }
            gg.touch();
        });
        // Reflective sheen: two additive bands
        let sheen_mat_a = basic_mat!({ color: 0xd0f0ff, transparent: true, opacity: 0.14, blending: AdditiveBlending, depthWrite: false });
        let sheen_a = mesh(plane_geo!(pool_width * 0.85, pool_depth * 0.55), &sheen_mat_a);
        sheen_a.rotation().x = -PI / 2.0;
        sheen_a.set_pos(pcx - pool_width * 0.05, water_y + 0.006, pcz + pool_depth * 0.08);
        self.world.add(&sheen_a);
        let sheen_mat_b = basic_mat!({ color: 0xf0f8ff, transparent: true, opacity: 0.10, blending: AdditiveBlending, depthWrite: false });
        let sheen_b = mesh(plane_geo!(pool_width * 0.55, pool_depth * 0.25), &sheen_mat_b);
        sheen_b.rotation().x = -PI / 2.0;
        sheen_b.set_pos(pcx + pool_width * 0.15, water_y + 0.008, pcz - pool_depth * 0.12);
        self.world.add(&sheen_b);
        // slow shimmer: position drift + opacity pulse
        self.animate(move |_g, _dt, t| {
            sheen_a.position().x = pcx - pool_width * 0.05 + (t * 0.4).dsin() * 0.30;
            sheen_a.position().z = pcz + pool_depth * 0.08 + (t * 0.35).dcos() * 0.25;
            sheen_mat_a.set_opacity(0.10 + (t * 0.6).dsin() * 0.05);
            sheen_b.position().x = pcx + pool_width * 0.15 + (t * 0.45).dcos() * 0.25;
            sheen_b.position().z = pcz - pool_depth * 0.12 + (t * 0.38).dsin() * 0.20;
            sheen_mat_b.set_opacity(0.07 + (t * 0.55).dcos() * 0.05);
        });
        // ---- floating beach balls ----
        struct Ball {
            mesh: Obj,
            radius: f64,
            bx: f64,
            bz: f64,
            phase: f64,
            vx: f64,
            vz: f64,
        }
        let ball_colors: [u32; 7] = [0xd93a3a, 0x3aa8d9, 0xd9c93a, 0x40c96a, 0xa040c9, 0xf0873a, 0xf0f0f0];
        let ball_count = irand(5, 8);
        let mut balls = vec![];
        for _ in 0..ball_count {
            // beach-ball sized, sits half-submerged
            let radius = rand2(0.28, 0.40);
            let bmat = lambert!({ color: choice(&ball_colors), emissive: 0x0c0c0c });
            let ball = mesh(pg("Props__pool_ball", sphere_geo!(radius, 20, 14)), bmat);
            let bx = rand2(min_x + radius + 0.2, max_x - radius - 0.2);
            let bz = rand2(min_z + radius + 0.2, max_z - radius - 0.2);
            ball.set_pos(bx, water_y + radius * 0.5, bz);
            self.world.add(&ball);
            // stripes (beach ball look)
            let stripe_mat = lambert!({ color: 0xffffff });
            for s in 0..3 {
                let stripe = mesh(pg("Props__pool_ballStripe", torus_geo!(radius + 0.001, radius * 0.06, 6, 16)), &stripe_mat);
                stripe.set_rot(s as f64 * 1.1, s as f64 * 0.7, 0);
                ball.add(&stripe);
            }
            let phase = rand1(7.0);
            let vx = rand2(-0.10, 0.10);
            let vz = rand2(-0.10, 0.10);
            balls.push(Ball { mesh: ball, radius, bx, bz, phase, vx, vz });
        }
        self.animate(move |_g, dt, t| {
            for b in balls.iter_mut() {
                b.bx += b.vx * dt;
                b.bz += b.vz * dt;
                if b.bx < min_x + b.radius + 0.1 {
                    b.bx = min_x + b.radius + 0.1;
                    b.vx = -b.vx;
                }
                if b.bx > max_x - b.radius - 0.1 {
                    b.bx = max_x - b.radius - 0.1;
                    b.vx = -b.vx;
                }
                if b.bz < min_z + b.radius + 0.1 {
                    b.bz = min_z + b.radius + 0.1;
                    b.vz = -b.vz;
                }
                if b.bz > max_z - b.radius - 0.1 {
                    b.bz = max_z - b.radius - 0.1;
                    b.vz = -b.vz;
                }
                b.mesh.position().x = b.bx;
                b.mesh.position().z = b.bz;
                b.mesh.position().y = water_y + b.radius * 0.5 + (t * 2.1 + b.phase).dsin() * 0.04;
                b.mesh.rotation().x += dt * 0.6;
                b.mesh.rotation().z += dt * 0.4;
            }
        });
        // walkable: reserve the tiles so props don't spawn inside
        for zz in 0..ph {
            for xx in 0..pw {
                cx.taken.push(Cand { x: x + xx, z: z + zz, d: 0 });
            }
        }
        self.pool_bounds = Some(PoolBounds { min_x, max_x, min_z, max_z, water_y, splash_y: 0.0, tiles: [x, z, pw, ph] });
        // ---- pool ladder along one edge ----
        let ladder_mat = lambert!({ color: 0xb0b8c0, emissive: 0x101418 });
        let ladder_cz = pcz;
        // two side rails that arc over the curb into the water
        for s in [-0.14, 0.14] {
            // above-water part
            let rail_top = mesh(pg("Props__poolLadder_rail", cyl_geo!(0.022, 0.022, 0.55, 10)), &ladder_mat);
            rail_top.set_pos(min_x + 0.05, 0.35, ladder_cz + s);
            self.world.add(&rail_top);
            // the bend over the curb, then a post down onto the curb
            let arc = mesh(pg("Props__poolLadder_bend", cyl_geo!(0.022, 0.022, 0.18, 10)), &ladder_mat);
            arc.set_pos(min_x - 0.034, 0.6575, ladder_cz + s);
            arc.rotation().z = 1.2;
            self.world.add(&arc);
            let arc_down = mesh(arc.geo(), &ladder_mat);
            arc_down.scale().y = 3.5; // 0.63: from the bend's end (0.69) to the curb top (0.06)
            arc_down.set_pos(min_x - 0.118, 0.375, ladder_cz + s);
            self.world.add(&arc_down);
            // below-water part descending into the pool
            let rail_below = mesh(pg("Props__poolLadder_railLow", cyl_geo!(0.022, 0.022, wall_depth + 0.1, 10)), &ladder_mat);
            rail_below.set_pos(min_x + 0.10, bottom_y / 2.0 + 0.05, ladder_cz + s);
            self.world.add(&rail_below);
        }
        // hand-hold above water
        let grip = mesh(pg("Props__poolLadder_grip", cyl_geo!(0.022, 0.022, 0.32, 10)), &ladder_mat);
        grip.rotation().x = PI / 2.0;
        grip.set_pos(min_x + 0.06, 0.62, ladder_cz);
        self.world.add(&grip);
        // rungs (4 evenly spaced, some below water)
        for r in 0..4 {
            let rung_y = 0.30 - r as f64 * 0.20;
            let rung = mesh(pg("Props__poolLadder_rung", cyl_geo!(0.018, 0.018, 0.30, 8)), &ladder_mat);
            rung.rotation().x = PI / 2.0;
            rung.set_pos(min_x + 0.10, rung_y, ladder_cz);
            self.world.add(&rung);
        }
    }

    /// ROBOT VACUUM: one per level, wanders the carpet (`update_vacuum_bot`);
    /// E-tap: 60% pet (follows 15 s), 30% chase (6 s), 10% kick (stun 8 s,
    /// alerts entities within 20 m). Returns the interactable index and the
    /// bot group so the bobbing animator can keep the prompt on the bot.
    fn tail_robot_vacuum(&mut self, cx: &mut PropsCtx) -> Option<(usize, Obj)> {
        let cand = s_take(self, cx, false)?;
        let g = group();
        // white plastic disc body
        let body_mat = lambert!({ color: 0xece6d4, emissive: 0x141210 });
        let body = mesh(pg("Props__vacuum_body", cyl_geo!(0.18, 0.19, 0.08, 24)), body_mat);
        body.position().y = 0.055;
        g.add(&body);
        // top ring and center recessed sensor
        let ring = mesh(pg("Props__vacuum_ring", torus_geo!(0.16, 0.008, 6, 24)), lambert!({ color: 0x3a3a3a }));
        ring.rotation().x = PI / 2.0;
        ring.position().y = 0.10;
        g.add(&ring);
        // center touch panel
        let panel = mesh(pg("Props__vacuum_panel", cyl_geo!(0.08, 0.08, 0.005, 20)), lambert!({ color: 0x141a20, emissive: 0x0a1218 }));
        panel.position().y = 0.10;
        g.add(&panel);
        // "home" button (glowing green)
        let home_btn = mesh(circle_geo!(0.02, 12), basic_mat!({ color: 0x60ff90 }));
        home_btn.rotation().x = -PI / 2.0;
        home_btn.set_pos(0, 0.104, 0);
        g.add(&home_btn);
        // status LEDs
        for i in 0..3 {
            let led = mesh(circle_geo!(0.008, 8), basic_mat!({ color: [0xff4020u32, 0xffc040, 0x40ff40][i] }));
            led.rotation().x = -PI / 2.0;
            led.set_pos(-0.05 + i as f64 * 0.05, 0.104, 0.05);
            g.add(&led);
        }
        // front bumper (arc)
        let bumper = mesh(
            pg("Props__vacuum_bumper", cyl_geo!(0.185, 0.185, 0.06, 24, 1, false, -PI / 4.0, PI / 2.0)),
            lambert!({ color: 0x2a2a2a }),
        );
        bumper.position().y = 0.05;
        g.add(&bumper);
        // two side-brush bristles poking out
        let brist_mat = lambert!({ color: 0xf0d840 });
        for s in [-1.0, 1.0] {
            let brush_hub = mesh(pg("Props__vacuum_brushHub", cyl_geo!(0.02, 0.02, 0.02, 8)), lambert!({ color: 0x3a3a3a }));
            brush_hub.set_pos(s * 0.14, 0.015, 0.11);
            g.add(&brush_hub);
            for b in 0..5 {
                let bristle = mesh(box_geo!(0.002, 0.002, 0.06), &brist_mat);
                let a = (b as f64 / 5.0) * PI * 2.0;
                bristle.set_pos(s * 0.14 + a.dcos() * 0.02, 0.015, 0.11 + a.dsin() * 0.02);
                bristle.rotation().y = a;
                g.add(&bristle);
            }
        }
        // rear main brush
        let main_brush = mesh(pg("Props__vacuum_roller", cyl_geo!(0.02, 0.02, 0.20, 8)), lambert!({ color: 0x2a2018 }));
        main_brush.rotation().z = PI / 2.0;
        main_brush.set_pos(0, 0.015, -0.05);
        g.add(&main_brush);
        // dust bin lid line
        let lid_line = mesh(box_geo!(0.15, 0.003, 0.005), &self.mats.dark);
        lid_line.set_pos(0, 0.104, -0.08);
        g.add(&lid_line);
        // brand label
        let label = mesh(
            plane_geo!(0.10, 0.02),
            basic_mat!({
                map: text_tex("CLEAN 3000", &TextTexOpts { w: 256.0, h: 64.0, font: "bold 26px sans-serif".into(), color: "#4a5a70".into(), glow: 2.0, ..Default::default() }),
                transparent: true,
            }),
        );
        label.rotation().x = -PI / 2.0;
        label.set_pos(0, 0.105, -0.03);
        g.add(&label);
        // owner name plate — hand-written tape on top
        let name_lbl = mesh(
            plane_geo!(0.16, 0.024),
            basic_mat!({
                map: handwritten_tex(choice(&VAC_NAMES), &tape_hand(512.0, 64.0)),
                transparent: true,
            }),
        );
        name_lbl.rotation().x = -PI / 2.0;
        name_lbl.set_pos(0, 0.106, 0.06);
        // tape applied off-square
        name_lbl.rotation().z = rand2(-0.15, 0.15);
        g.add(&name_lbl);
        // yellowed masking tape under the name
        let tape = mesh(plane_geo!(0.17, 0.028), basic_mat!({ color: 0xe8dcb8, transparent: true, opacity: 0.75 }));
        tape.rotation().x = -PI / 2.0;
        tape.set_pos(0, 0.1055, 0.06);
        tape.rotation().z = name_lbl.rot().z;
        g.add(&tape);
        name_lbl.position().y = 0.1058;
        g.set_pos(self.wx(cand.x), 0, self.wz(cand.z));
        self.world.add(&g);
        // a random cardinal heading
        let start_yaw = irand(0, 3) as f64 * (PI / 2.0);
        g.rotation().y = start_yaw;
        let mut v = VacuumBot {
            g: g.clone(),
            world_pos: g.pos(),
            dir: start_yaw,
            timer: 0.0,
            follow_t: 0.0,
            objs: HashMap::new(),
            f: HashMap::new(),
            b: HashMap::new(),
        };
        v.f.insert("speed".into(), 0.45); // slow so it feels peaceful
        for k in ["spinPhase", "chaseT", "stunT"] {
            v.f.insert(k.into(), 0.0);
        }
        v.objs.insert("homeBtn".into(), home_btn.clone());
        self.vacuum_bot = Some(v);
        let fv = |v: &VacuumBot, k: &str| v.f.get(k).copied().unwrap_or(0.0);
        let idx = self.interactables.len();
        self.interact(
            g.pos(),
            1.2,
            "[E] TAP THE VACUUM",
            move |gm| gm.vacuum_bot.as_ref().is_some_and(|v| fv(v, "chaseT") <= 0.0 && v.follow_t <= 0.0 && fv(v, "stunT") <= 0.0),
            |gm| {
                if gm.vacuum_bot.is_none() {
                    return;
                }
                let roll = rnd();
                if roll < 0.60 {
                    // pet — friendly chirp + start following
                    gm.vacuum_bot.as_mut().unwrap().follow_t = 15.0;
                    if gm.ac.is_some() {
                        gm.blip(1200.0, 0.10, "sine", 0.11, None, 0.0, 0.0);
                        gm.blip(1600.0, 0.12, "sine", 0.09, None, 0.08, 0.0);
                        gm.blip(2000.0, 0.08, "sine", 0.06, None, 0.18, 0.0);
                    }
                    gm.show_msg("THE VACUUM LIKES YOU", 1.6);
                } else if roll < 0.90 {
                    // chase — playful pursuit
                    gm.vacuum_bot.as_mut().unwrap().f.insert("chaseT".into(), 6.0);
                    if gm.ac.is_some() {
                        gm.blip(880.0, 0.08, "square", 0.10, None, 0.0, 0.0);
                        gm.blip(1320.0, 0.10, "square", 0.08, None, 0.06, 0.0);
                    }
                    gm.show_msg("THE VACUUM NOTICED YOU", 1.4);
                } else {
                    // kick — loud clank, stun the bot, alert nearby entities
                    gm.vacuum_bot.as_mut().unwrap().f.insert("stunT".into(), 8.0);
                    if gm.ac.is_some() {
                        gm.noise_burst(0.20, 500.0, 1.5, 0.35, "lowpass", None, 0.0, 0.0);
                        gm.blip(160.0, 0.20, "sawtooth", 0.20, Some(90.0), 0.0, 0.0);
                    }
                    let vp = gm.vacuum_bot.as_ref().unwrap().g.pos();
                    for ent in gm.entities.iter_mut() {
                        if ent.kind == "watcher" {
                            continue;
                        }
                        let ep = ent.pos();
                        let d_ent = hypot2(ep.x - vp.x, ep.z - vp.z);
                        if d_ent < 20.0 && ent.state != "hunt" {
                            ent.state = "hunt".into();
                            ent.lose_t = 0.0;
                        }
                    }
                    gm.show_msg("YOU KICKED IT — SOMETHING HEARD", 2.2);
                }
            },
        );
        Some((idx, g))
    }

    /// SAFE ROOM: one candlelit alcove far from spawn where sanity regens
    /// (the candles on the bench: none where `flames_here` is false).
    fn tail_safe_room(&mut self, cx: &mut PropsCtx) {
        // the first free candidate at least 12 steps from spawn (not removed from cands)
        let mut picked = None;
        for c in cx.cands.iter() {
            if cx.taken.iter().any(|t| t.x == c.x && t.z == c.z) {
                continue;
            }
            if c.d < 12 {
                continue;
            }
            picked = Some(*c);
            break;
        }
        let Some(picked) = picked else { return };
        cx.taken.push(picked);
        if !flames_here(self) {
            // none on the Lobby or a floor with rules of its own: its tile
            // stays taken and its candles' three draws are kept
            for _ in 0..3 {
                rand2(-0.02, 0.02);
            }
            return;
        }
        let (px, pz) = (self.wx(picked.x), self.wz(picked.z));
        let g = group();
        g.set_pos(px, 0, pz);
        // small dark-red round rug
        let rug_tex = canvas_tex(128, 128, |ctx, w, h| {
            ctx.set_fill_style("#5a1a1a");
            ctx.fill_rect(0, 0, w, h);
            // frayed edge + fabric weave
            for _ in 0..400 {
                let (r, gg, b, a) = (irand(90, 140), irand(20, 40), irand(20, 40), rand2(0.15, 0.5));
                ctx.set_fill_style(format!("rgba({r},{gg},{b},{a})"));
                ctx.fill_rect(rand1(w), rand1(h), rand2(1.0, 2.0), rand2(1.0, 2.0));
            }
            // gold border
            ctx.set_stroke_style("#c8a040");
            ctx.set_line_width(6);
            ctx.begin_path();
            ctx.arc(w / 2.0, h / 2.0, w / 2.0 - 6.0, 0, PI * 2.0);
            ctx.stroke();
        });
        let rug = mesh(circle_geo!(1.2, 20), lambert!({ map: rug_tex }));
        rug.rotation().x = -PI / 2.0;
        rug.position().y = 0.005;
        g.add(&rug);
        // wooden bench
        let wood_t = lambert!({ color: 0x5a3a1a });
        let bench_top = mesh(pg("Props__safeRoom_benchTop", box_geo!(0.9, 0.05, 0.28)), &wood_t);
        bench_top.set_pos(0, 0.42, -0.7);
        g.add(&bench_top);
        for s in [-0.4, 0.4] {
            let leg = mesh(pg("Props__safeRoom_benchLeg", box_geo!(0.06, 0.42, 0.24)), &wood_t);
            leg.set_pos(s, 0.21, -0.7);
            g.add(&leg);
        }
        // three candles on the bench, two-tier flames
        let mut flames = vec![];
        let mut cores = vec![];
        let wax_mat = lambert!({ color: 0xe8dcb8 });
        let flame_mat = basic_mat!({ color: 0xffcc66, transparent: true, opacity: 0.9, blending: AdditiveBlending, depthWrite: false });
        let core_mat = basic_mat!({ color: 0xffe8b0, transparent: true, opacity: 0.85, blending: AdditiveBlending, depthWrite: false });
        for ccx in [-0.28, 0.0, 0.28] {
            let wax = mesh(pg("Props__safeRoom_candle", cyl_geo!(0.028, 0.032, 0.14 + rand2(-0.02, 0.02), 8)), &wax_mat);
            wax.set_pos(ccx, 0.52, -0.7);
            g.add(&wax);
            let wick = mesh(pg("Props__safeRoom_wick", box_geo!(0.005, 0.02, 0.005)), lambert!({ color: 0x1a1408 }));
            wick.set_pos(ccx, 0.60, -0.7);
            g.add(&wick);
            let flame = mesh(plane_geo!(0.08, 0.14), &flame_mat);
            flame.set_pos(ccx, 0.66, -0.7);
            g.add(&flame);
            flames.push(flame);
            let core = mesh(plane_geo!(0.045, 0.085), &core_mat);
            core.set_pos(ccx, 0.655, -0.7);
            g.add(&core);
            cores.push(core);
        }
        // warm point light above the candles
        let warm_light = point_light!(0xffb060, 3.0, 5, 1.4);
        warm_light.set_pos(0, 1.4, -0.5);
        g.add(&warm_light);
        self.world.add(&g);
        // flicker + light pulse, synced to the safe-room LFO breath
        self.animate(move |gm, _dt, t| {
            let lfo_hz =
                gm.audio.safe_room_lfo.as_ref().map(|o| o.frequency().value()).filter(|v| *v != 0.0 && !v.is_nan()).unwrap_or(0.35);
            let flame_amp = crate::base::tables::flame_breath_amp_by_weather(gm.weather_key())
                .or(crate::base::tables::flame_breath_amp_by_weather("normal"))
                .unwrap()
                * gm.descent_boost_mul(0.4);
            let room_breath = 1.0 + (t * lfo_hz * PI * 2.0 * gm.descent_freq_boost()).dsin() * flame_amp;
            let flicker = (0.85 + (t * 14.0).dsin() * 0.10 + (t * 23.7).dsin() * 0.05) * room_breath;
            let candle_boost = if gm.player.flashlight_on { 1.0 + 0.15 * (1.0 - gm.beam_battery_scale(0.0)) } else { 1.0 };
            warm_light.set_intensity(3.0 * flicker * candle_boost * (0.65 + 0.35 * gm.level_depth_mul()));
            let cam = gm.camera.pos();
            for i in 0..flames.len() {
                let fi = i as f64;
                flames[i].scale().y = 1.0 + (t * 12.0 + fi * 1.7).dsin() * 0.15;
                flames[i].look_at_v(&cam);
                cores[i].scale().y = 1.0 + (t * 15.0 + fi * 2.3).dsin() * 0.22;
                cores[i].scale().x = 1.0 + (t * 19.0 + fi * 3.1).dsin() * 0.06;
                cores[i].look_at_v(&cam);
            }
        });
        self.safe_room = Some(SafeRoom { x: px, z: pz, r: 1.5, discovered: false, ..Default::default() });
    }

    /// PLANT ZONE: a "greenhouse" tile, a big plant ringed by five small ones
    /// (a tile that closes nothing: the ring spreads past its tile, so a
    /// zone stood at a one-tile passage would be furniture sealing a room)
    fn tail_plant_zone(&mut self, cx: &mut PropsCtx) {
        let Some(c) = s_take_way(self, cx) else { return };
        let big = s_build(self, cx, TailBuild::FloorPlant);
        big.g.set_pos(self.wx(c.x), 0, self.wz(c.z));
        self.world.add(&big.g);
        for i in 0..5 {
            let a = (i as f64 / 5.0) * PI * 2.0;
            let p = s_build(self, cx, TailBuild::PottedPlant);
            p.g.set_pos(self.wx(c.x) + a.dcos() * 1.2, 0, self.wz(c.z) + a.dsin() * 1.2);
            p.g.rotation().y = rand1(PI * 2.0);
            self.world.add(&p.g);
        }
    }

    /// BROKEN ELEVATOR (55%): jammed doors onto black, a pulsing red light,
    /// a bloody handprint trail to a corpse pile, and a peer-in scare.
    fn tail_broken_elevator(&mut self, cx: &mut PropsCtx) {
        if rnd() >= 0.55 {
            return;
        }
        let Some(c) = s_take(self, cx, true) else { return };
        let Some(spot) = s_wall_adj_spot(self, c.x, c.z) else { return };
        let g = group();
        g.set_name("broken-lift");
        // its origin 7.5 cm off the wall's face (the spot is 6 cm out of it)
        g.set_pos_v(&off_wall(&spot, 0.015));
        g.rotation().y = spot.yaw;
        // (its doors held to their rule: `assets/src/props/lift_doors/`, "broken lift")
        let _ = self.place_by_layout("lift_doors", "broken lift", spot.pos.x, spot.pos.z);
        // the landing entrance, the asset pipeline's (`core_props::doors`,
        // `assets/src/props/lift_doors/`); its panels jammed apart on the black
        // between them (the shaft's look takes the gap from x -0.075 to 0.47,
        // the black at z 0.10: `assets/src/cutscenes/shaft.toml`)
        use crate::core_props::doors::{LIFT_FACE, LIFT_FRAME_HALF, LIFT_PANEL_W, LIFT_PANEL_Y, LIFT_PANEL_Z};
        crate::core_props::doors::lift_entrance(&g);
        let shaft = mesh(box_geo!(1.10, 2.1, 0.03), basic_mat!({ color: 0x000000 }));
        shaft.set_pos(0, 1.05, -0.058);
        g.add(&shaft);
        // the left one most of the way shut, the right one slid further back,
        // the most of it in its pocket behind the jamb (what shows of it, and
        // the frame's depth: no more of it than that)
        let door_l = crate::core_props::doors::lift_panel_forced();
        door_l.set_pos(-0.075 - LIFT_PANEL_W / 2.0, LIFT_PANEL_Y, LIFT_PANEL_Z);
        g.add(&door_l);
        let door_r = crate::core_props::doors::lift_panel();
        // (its edge 1 cm inside the jamb's outer side: at the side itself it
        // flickered, seen along the wall)
        let wr = LIFT_FRAME_HALF - 0.01 - 0.47;
        door_r.scale().x = wr / LIFT_PANEL_W;
        door_r.set_pos(0.47 + wr / 2.0, LIFT_PANEL_Y, LIFT_PANEL_Z);
        g.add(&door_r);
        // (its dents are the forced panel's own now, kicked in and its foot
        // pushed back: the five dents drawn on it keep their draws)
        for _ in 0..5 {
            let _ = rand2(0.06, 0.1);
            let _ = choice(&[0, 1]);
            let _ = (rand2(-0.25, 0.25), rand2(-0.7, 0.7));
        }
        // dangling wires in the black, before it (they hung inside it)
        let wire_mat = lambert!({ color: 0x2a1a08 });
        for _ in 0..4 {
            let wire = mesh(pg("Props__brokenElevator_wire", cyl_geo!(0.006, 0.006, rand2(0.4, 0.9), 4)), &wire_mat);
            wire.set_pos(rand2(-0.4, 0.4), 1.85 - rand2(0.0, 0.4), -0.036);
            wire.rotation().z = rand2(-0.15, 0.15);
            g.add(&wire);
        }
        // red emergency warning bar over the frame
        let warn_bar = mesh(box_geo!(1.2, 0.08, 0.04), basic_mat!({ color: 0xff2020 }));
        warn_bar.set_pos(0, 2.31, -0.054);
        g.add(&warn_bar);
        // pulsing red glow in front of the shaft (driven by `update_broken_elevator`)
        let red_light = point_light!(0xff2020, 0, 4, 1.8);
        red_light.set_pos(0, 2.28, 0.4);
        g.add(&red_light);
        // written across the doors while they were shut, and parted with
        // them: its left half on the left panel (7.5 cm further left), its
        // right half gone with the right one into its pocket, what shows of it
        // before the jamb (the visual playtest found it written on the air
        // across the gap)
        let oos_mat = basic_mat!({
            map: handwritten_tex("DO NOT ENTER", &HandOpts {
                color: "rgba(160,30,20,0.98)".into(), thickness: 6.0, jitter: 1.9, wobble: 1.4,
                w: 1024.0, h: 220.0, double_stroke: true, drip: true, ..Default::default()
            }),
            transparent: true,
        });
        let right_end = LIFT_FRAME_HALF - 0.01;
        for (x0, x1, u0) in [(-0.575, -0.075, 0.0), (0.47, right_end, 0.5)] {
            let w = x1 - x0;
            let geo = plane_geo!(w, 0.22);
            let u1 = (u0 + w) as f32;
            let u0 = u0 as f32;
            geo.set_uv(vec![u0, 1.0, u1, 1.0, u0, 0.0, u1, 0.0]);
            let half = mesh(geo, &oos_mat);
            half.set_pos((x0 + x1) / 2.0, 1.9, LIFT_FACE - 0.003);
            g.add(&half);
        }
        // its call station dead
        crate::core_props::doors::lift_call_station(&g, false);
        // scorch marks round its edges, on the frame's face
        // (soot: soft and round, thickest at the frame's edges; a blotch's
        // centres were two, and drew shards across the panels)
        let scorch_tex = canvas_tex_opt(64, 128, false, |ctx, w, h| {
            ctx.set_fill_style("rgba(0,0,0,0)");
            ctx.fill_rect(0, 0, w, h);
            for i in 0..14 {
                let (x, y) = if i % 2 == 0 {
                    (if rnd() < 0.5 { rand1(w * 0.18) } else { w - rand1(w * 0.18) }, rand1(h))
                } else {
                    (rand1(w), rand1(h * 0.12))
                };
                let r = rand2(8.0, 20.0);
                let grad = ctx.create_radial_gradient(x, y, 0, x, y, r);
                grad.add_color_stop(0, "rgba(12,11,10,0.55)");
                grad.add_color_stop(1, "rgba(12,11,10,0)");
                ctx.set_fill_style(&grad);
                ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
            }
        });
        let scorch = mesh(plane_geo!(1.34, 2.25), basic_mat!({ map: scorch_tex, transparent: true }));
        scorch.set_pos(0, 1.125, LIFT_FACE + 0.002);
        g.add(&scorch);
        self.world.add(&g);
        // ---- bloody handprints trailing along the wall away from the shaft ----
        let hand_tex_palm = canvas_tex_opt(128, 128, false, |ctx, w, h| {
            ctx.set_fill_style("rgba(0,0,0,0)");
            ctx.fill_rect(0, 0, w, h);
            ctx.set_fill_style("rgba(120,15,15,0.92)");
            ctx.begin_path();
            ctx.ellipse(56, 78, 28, 32, 0, 0, PI * 2.0);
            ctx.fill();
            ctx.begin_path();
            ctx.ellipse(28, 90, 10, 18, -0.6, 0, PI * 2.0);
            ctx.fill();
            let finger = |ctx: &mut Canvas, fx: f64, fy: f64, ang: f64, len: f64| {
                ctx.save();
                ctx.translate(fx, fy);
                ctx.rotate(ang);
                ctx.begin_path();
                ctx.ellipse(0, -len / 2.0, 7, len / 2.0, 0, 0, PI * 2.0);
                ctx.fill();
                ctx.begin_path();
                ctx.arc(0, -len, 8, 0, PI * 2.0);
                ctx.fill();
                ctx.restore();
            };
            finger(ctx, 38.0, 55.0, -0.35, 34.0);
            finger(ctx, 52.0, 48.0, -0.10, 40.0);
            finger(ctx, 66.0, 48.0, 0.10, 40.0);
            finger(ctx, 80.0, 54.0, 0.35, 32.0);
            ctx.set_fill_style("rgba(120,15,15,0.55)");
            for i in 0..6 {
                let (dx, dy) = (90.0 + i as f64 * 6.0, 76.0 + rand2(-6.0, 6.0));
                ctx.begin_path();
                ctx.ellipse(dx, dy, rand2(4.0, 8.0), rand2(2.0, 5.0), 0, 0, PI * 2.0);
                ctx.fill();
            }
            ctx.set_fill_style("rgba(90,10,10,0.7)");
            for d in 0..3 {
                let x = 30.0 + d as f64 * 20.0;
                ctx.fill_rect(x, 90.0 + rand2(-2.0, 2.0), 2, rand2(15.0, 30.0));
            }
        });
        // scrape variant: four parallel drag streaks with fingertip stubs
        let hand_tex_scrape = canvas_tex_opt(128, 128, false, |ctx, w, h| {
            ctx.set_fill_style("rgba(0,0,0,0)");
            ctx.fill_rect(0, 0, w, h);
            for (sy, angle) in [(42.0, -0.06), (58.0, -0.02), (74.0, 0.02), (90.0, 0.06)] {
                ctx.save();
                ctx.translate(28, sy);
                ctx.rotate(angle);
                let grad = ctx.create_linear_gradient(0, 0, 78, 0);
                grad.add_color_stop(0, "rgba(140,20,15,0.92)");
                grad.add_color_stop(0.55, "rgba(120,15,15,0.55)");
                grad.add_color_stop(1, "rgba(90,10,10,0.05)");
                ctx.set_fill_style(&grad);
                ctx.fill_rect(0, -4, 78, 8);
                ctx.set_fill_style("rgba(140,20,15,0.90)");
                ctx.begin_path();
                ctx.ellipse(0, 0, 7, 5, 0, 0, PI * 2.0);
                ctx.fill();
                ctx.restore();
            }
            ctx.set_fill_style("rgba(90,10,10,0.75)");
            for d in 0..4 {
                let x = 30.0 + d as f64 * 20.0 + rand2(-4.0, 4.0);
                ctx.fill_rect(x, 105.0 + rand2(-2.0, 2.0), 2, rand2(8.0, 22.0));
            }
        });
        let pick_hand_tex = || if rnd() < 0.6 { hand_tex_palm.clone() } else { hand_tex_scrape.clone() };
        // tangent along the wall
        let (tan_x, tan_z) = (-spot.normal.z, spot.normal.x);
        // 3–5 prints, chest height first, fading toward the floor
        let print_count = irand(3, 5);
        let gp = g.pos();
        for p in 0..print_count {
            let pf = p as f64;
            let along = 1.1 + pf * 0.55;
            let side = if p % 2 == 0 { 1.0 } else { -1.0 };
            let print_mat = basic_mat!({
                map: pick_hand_tex(), transparent: true, opacity: clamp(0.9 - pf * 0.14, 0.3, 0.95),
                depthWrite: false,
            });
            let hp = mesh(plane_geo!(0.30, 0.30), print_mat);
            hp.set_pos(gp.x + tan_x * along * side, 1.35 - pf * 0.14 + rand2(-0.05, 0.05), gp.z + tan_z * along * side);
            // face away from the wall
            hp.rotation().y = spot.yaw;
            // mirrored hands on one side
            if side < 0.0 {
                hp.scale().x = -1.0;
            }
            hp.rotation().z = rand2(-0.08, 0.08);
            // on the wall's face, 3 mm off it against z-fighting (the lift's
            // origin stands 7.5 cm off the face; they hung 19 cm off it)
            hp.position().x -= spot.normal.x * 0.072;
            hp.position().z -= spot.normal.z * 0.072;
            self.world.add(&hp);
        }
        // ---- peer-in interactable ----
        let mut use_pos = gp;
        use_pos.add_scaled_vector(&spot.normal, 1.0);
        use_pos.y = EYE;
        self.interact(
            use_pos,
            1.4,
            "[E] PEER INTO THE SHAFT",
            |gm| !gm.broken_elevator.as_ref().is_some_and(|b| b.peered),
            // the look into the black, a cutscene (`cutscene::uses`, `docs/design/CUTSCENES.md`)
            |gm| gm.peer_into_shaft(),
        );
        // ---- corpse pile at the end of the handprint trail ----
        {
            let corpse_side = 1.0;
            let corpse_along = 1.1 + (3f64.max(5.0) - 1.0) * 0.55 + 0.4;
            let corpse_x = gp.x + (-spot.normal.z) * corpse_along * corpse_side + spot.normal.x * 0.35;
            let corpse_z = gp.z + spot.normal.x * corpse_along * corpse_side + spot.normal.z * 0.35;
            let cg = group();
            cg.set_pos(corpse_x, 0, corpse_z);
            cg.rotation().y = spot.yaw + rand2(-0.6, 0.6);
            let bone_mat = lambert!({ color: 0xd8ceb0, emissive: 0x0a0a08 });
            // skull with two dark eye sockets
            let skull = mesh(pg("Props__corpse_skull", sphere_geo!(0.10, 12, 8)), &bone_mat);
            skull.scale().set(1, 0.85, 1.1);
            skull.set_pos(0, 0.10, 0.14);
            cg.add(&skull);
            for s in [-1.0, 1.0] {
                let eye = mesh(circle_geo!(0.020, 8), basic_mat!({ color: 0x000000 }));
                eye.rotation().y = -0.05 * s;
                eye.set_pos(s * 0.035, 0.12, 0.24);
                cg.add(&eye);
            }
            let jaw = mesh(pg("Props__corpse_jaw", box_geo!(0.11, 0.03, 0.05)), &bone_mat);
            jaw.set_pos(0.01, 0.04, 0.20);
            cg.add(&jaw);
            // rib cage — 4 arches
            for r in 0..4 {
                let rib = mesh(pg("Props__corpse_rib", torus_geo!(0.09, 0.008, 4, 12, PI)), &bone_mat);
                rib.rotation().z = PI / 2.0;
                rib.rotation().y = PI / 2.0;
                rib.set_pos(-0.05 - r as f64 * 0.03, 0.09, 0);
                cg.add(&rib);
            }
            // spine
            for v in 0..7 {
                let vert = mesh(pg("Props__corpse_vertebra", cyl_geo!(0.016, 0.014, 0.025, 6)), &bone_mat);
                vert.rotation().z = PI / 2.0;
                vert.set_pos(-0.02 - v as f64 * 0.03, 0.04, 0.005 + rand2(-0.01, 0.01));
                cg.add(&vert);
            }
            let pelvis = mesh(pg("Props__corpse_pelvis", box_geo!(0.06, 0.05, 0.09)), &bone_mat);
            pelvis.set_pos(-0.22, 0.03, 0);
            cg.add(&pelvis);
            // femurs sprawled
            let fem1 = mesh(pg("Props__corpse_femurA", cyl_geo!(0.014, 0.014, 0.24, 6)), &bone_mat);
            fem1.rotation().z = PI / 2.0 + 0.35;
            fem1.set_pos(-0.30, 0.02, -0.10);
            cg.add(&fem1);
            let fem2 = mesh(pg("Props__corpse_femurB", cyl_geo!(0.014, 0.014, 0.22, 6)), &bone_mat);
            fem2.rotation().z = PI / 2.0 - 0.20;
            fem2.set_pos(-0.28, 0.02, 0.11);
            cg.add(&fem2);
            // an arm bone with a torn cloth strip
            let arm = mesh(pg("Props__corpse_armBone", cyl_geo!(0.011, 0.011, 0.22, 6)), &bone_mat);
            arm.rotation().z = PI / 2.0 + 0.6;
            arm.set_pos(0.05, 0.03, 0.15);
            cg.add(&arm);
            let cloth = mesh(pg("Props__corpse_rag", box_geo!(0.20, 0.005, 0.08)), lambert!({ color: 0x3a2418 }));
            cloth.set_pos(-0.05, 0.007, 0.05);
            cloth.rotation().y = 0.4;
            cg.add(&cloth);
            // small blood pool underneath
            let blood_tex = canvas_tex_opt(64, 64, false, |ctx, w, h| {
                ctx.set_fill_style("rgba(0,0,0,0)");
                ctx.fill_rect(0, 0, w, h);
                let grad = ctx.create_radial_gradient(w / 2.0, h / 2.0, 4, w / 2.0, h / 2.0, w / 2.0);
                grad.add_color_stop(0, "rgba(90,10,10,0.85)");
                grad.add_color_stop(1, "rgba(50,5,5,0)");
                ctx.set_fill_style(&grad);
                ctx.fill_rect(0, 0, w, h);
            });
            let pool = mesh(circle_geo!(0.35, 16), basic_mat!({ map: blood_tex, transparent: true, depthWrite: false }));
            pool.rotation().x = -PI / 2.0;
            pool.set_pos(-0.05, 0.004, 0.05);
            cg.add(&pool);
            // ID card with a name that ties to the lore (drawn on the native RNG)
            let id_names = ["ELIAS", "M. RANDOLPH", "K. YU", "A. BAKER", "7-B STAFF"];
            let name_tex = canvas_tex_opt(256, 128, false, move |ctx, w, h| {
                ctx.set_fill_style("#e0dabf");
                ctx.fill_rect(0, 0, w, h);
                ctx.set_stroke_style("#2a1a08");
                ctx.set_line_width(3);
                ctx.stroke_rect(4, 4, w - 8.0, h - 8.0);
                ctx.set_fill_style("#5a2a1a");
                ctx.fill_rect(4, 4, w - 8.0, 22);
                ctx.set_fill_style("#e0dabf");
                ctx.set_font("bold 14px monospace");
                ctx.fill_text("BACKROOMS STAFF ID", 12, 20);
                ctx.set_fill_style("#2a2a2a");
                ctx.fill_rect(12, 34, 60, 74);
                // dark X across the portrait — this person is gone
                ctx.set_stroke_style("rgba(120,15,15,0.9)");
                ctx.set_line_width(5);
                ctx.begin_path();
                ctx.move_to(12, 34);
                ctx.line_to(72, 108);
                ctx.stroke();
                ctx.begin_path();
                ctx.move_to(72, 34);
                ctx.line_to(12, 108);
                ctx.stroke();
                ctx.set_fill_style("#1a1408");
                ctx.set_font("bold 20px monospace");
                ctx.fill_text(choice(&id_names), 82, 60);
                ctx.set_font("12px monospace");
                ctx.fill_text(&format!("LEVEL {}", irand(1, 9)), 82, 82);
                ctx.fill_text(&format!("ID#{}", irand(1000, 9999)), 82, 100);
            });
            let card = mesh(pg("Props__corpse_idCard", box_geo!(0.16, 0.003, 0.10)), lambert!({ color: 0xe0dabf }));
            card.set_pos(0.05, 0.005, -0.10);
            card.rotation().y = rand2(0.0, PI * 2.0);
            cg.add(&card);
            // the printed face on top
            let card_face = mesh(plane_geo!(0.16, 0.10), basic_mat!({ map: name_tex, transparent: true }));
            card_face.rotation().x = -PI / 2.0;
            card_face.set_pos_v(&card.pos());
            card_face.position().y = 0.008;
            card_face.rotation().z = card.rot().y;
            cg.add(&card_face);
            self.world.add(&cg);
        }
        // proximity data so the frame loop can pulse the light + gate scrape audio
        let next_scrape = rand2(4.0, 9.0);
        self.broken_elevator = Some(BrokenElevator {
            light: red_light,
            warn_bar: Some(warn_bar),
            world: gp,
            normal: spot.normal,
            next_scrape,
            peered: false,
            objs: HashMap::new(),
            f: HashMap::new(),
            b: HashMap::new(),
        });
    }

    /// ELEVATORS: 1-2; the first works (an extra route to the next level)
    fn tail_elevators(&mut self, cx: &mut PropsCtx) {
        let mut elevator_placed = 0;
        let mut attempt = 0;
        while attempt < 6 && elevator_placed < 2 {
            attempt += 1;
            let Some(c) = s_take(self, cx, true) else { break };
            let Some(spot) = s_wall_adj_spot(self, c.x, c.z) else { continue };
            let functional = elevator_placed == 0; // first one always works
            let built = s_build(self, cx, TailBuild::Elevator(functional));
            if !functional {
                // a dead one: its button can still be pressed (`core_props::usable`)
                built.g.user().s.insert("dead_lift".into(), "yes".into());
            }
            // its origin 7.5 cm off the wall's face (the spot is 6 cm out of it)
            built.g.set_pos_v(&off_wall(&spot, 0.015));
            built.g.rotation().y = spot.yaw;
            self.world.add(&built.g);
            // (its doors held to their rule: `assets/src/props/lift_doors/`, "lift")
            let _ = self.place_by_layout("lift_doors", "lift", spot.pos.x, spot.pos.z);
            if functional {
                let mut use_pos = off_wall(&spot, 1.0);
                use_pos.y = EYE;
                self.lift_working_at = Some(use_pos);
                self.interact(use_pos, 1.8, "[E] CALL THE ELEVATOR", |_| true, |gm| gm.next_level_via_elevator());
            }
            elevator_placed += 1;
        }
    }

    /// HOLE IN FLOOR (35%): a shortcut down; `update_player` drops the player in
    fn tail_floor_hole(&mut self, cx: &mut PropsCtx) {
        if rnd() >= 0.35 {
            return;
        }
        let Some(c) = s_take(self, cx, false) else { return };
        let built = s_build(self, cx, TailBuild::FloorHole);
        built.g.set_pos(self.wx(c.x), 0, self.wz(c.z));
        self.world.add(&built.g);
        self.floor_holes.push(FloorHole { x: self.wx(c.x), z: self.wz(c.z), r: 0.75 });
    }

    /// BARRICADES: block up to 4 corridor tiles with stacked props, only
    /// where spawn → exit stays solvable.
    fn tail_barricades(&mut self, cx: &mut PropsCtx) {
        let Some(exit_pos) = self.exit_data.as_ref().map(|e| e.pos) else { return };
        let attempts = 4;
        for _ in 0..attempts {
            // a corridor tile: exactly 2 open neighbours, on opposite sides
            let mut candidate: Option<(i32, i32)> = None;
            let mut tries = 0;
            while tries < 30 && candidate.is_none() {
                tries += 1;
                let gx = irand(2, (self.w - 3) as i64) as i32;
                let gz = irand(2, (self.h - 3) as i64) as i32;
                if self.is_wall_tile(gx, gz) {
                    continue;
                }
                let nb: Vec<bool> =
                    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|&(dx, dz)| !self.is_wall_tile(gx + dx, gz + dz)).collect();
                let open_count = nb.iter().filter(|&&b| b).count();
                let opposite = (nb[0] && nb[1]) || (nb[2] && nb[3]);
                if open_count == 2 && opposite && hypot2(self.wx(gx) - self.spawn_pos.x, self.wz(gz) - self.spawn_pos.z) > 6.0 {
                    candidate = Some((gx, gz));
                }
            }
            let Some((bx, bz)) = candidate else { break };
            // solvability: spawn → exit with the candidate blocked
            let blocked_idx = self.t_idx(bx, bz);
            let mut blocked = vec![blocked_idx];
            blocked.extend(self.barricade_tiles.iter().copied());
            let alt = s_alt_path_exists(self, 1, 1, self.tx(exit_pos.x), self.tz(exit_pos.z), &blocked);
            if !alt {
                continue;
            }
            self.barricade_tiles.push(blocked_idx);
            // the old pile (a cabinet, books, boxes, a cone), built for its
            // draws alone and never added: the barricades are chosen and
            // built once the walls are final (`barricades_settled`), and
            // these tiles stand in for them until then
            let (ccx, ccz) = (self.wx(bx), self.wz(bz));
            let cab = s_build(self, cx, TailBuild::FilingCabinet);
            cab.g.set_pos(ccx, 0, ccz);
            cab.g.rotation().y = rand1(PI * 2.0);
            let books = s_build(self, cx, TailBuild::BookStack);
            books.g.set_pos(ccx + 0.1, cab.top, ccz + 0.05);
            let box_side = s_build(self, cx, TailBuild::CardboardStack);
            box_side.g.set_pos(ccx + rand2(-0.4, 0.4), 0, ccz + rand2(-0.4, 0.4));
            let cone = s_build(self, cx, TailBuild::TrafficCone);
            cone.g.set_pos(ccx + rand2(-0.6, 0.6), 0, ccz + rand2(-0.6, 0.6));
            cone.g.rotation().z = rand2(-0.3, 0.3);
        }
    }

    /// wall-mounted broken mirrors and empty frames
    fn tail_wall_mirrors(&mut self, cx: &mut PropsCtx) {
        for _ in 0..2 {
            let Some(c) = s_take(self, cx, true) else { break };
            let Some(spot) = s_wall_adj_spot(self, c.x, c.z) else { continue };
            let built = s_build(self, cx, TailBuild::BrokenMirror(spot.yaw));
            built.g.set_pos_v(&off_wall(&spot, 0.05));
            built.g.position().y = 1.4;
            built.g.rotation().y = spot.yaw;
            self.world.add(&built.g);
        }
    }

    /// the absurd tableaux: a baby doll in a wheelchair, traffic cones lined
    /// up like sentries, a cardboard box pyramid
    fn tail_tableaux(&mut self, cx: &mut PropsCtx) {
        if let Some(c) = s_take(self, cx, false) {
            let chair = s_build(self, cx, TailBuild::Wheelchair);
            chair.g.set_pos(self.wx(c.x) + rand2(-0.6, 0.6), 0, self.wz(c.z) + rand2(-0.6, 0.6));
            chair.g.rotation().y = rand1(PI * 2.0);
            self.world.add(&chair.g);
            let doll = s_build(self, cx, TailBuild::BabyDoll);
            let cp = chair.g.pos();
            doll.g.set_pos(cp.x, 0.55, cp.z);
            doll.g.rotation().y = chair.g.rot().y;
            self.world.add(&doll.g);
        }
        if let Some(c) = s_take(self, cx, false) {
            let base_yaw = rand1(PI * 2.0);
            let (dir_x, dir_z) = (base_yaw.dcos(), base_yaw.dsin());
            for i in 0..4 {
                let fi = i as f64;
                let cone = s_build(self, cx, TailBuild::TrafficCone);
                cone.g.set_pos(self.wx(c.x) + dir_x * fi * 0.7, 0, self.wz(c.z) + dir_z * fi * 0.7);
                self.world.add(&cone.g);
            }
        }
        if let Some(c) = s_take(self, cx, false) {
            let (ccx, ccz) = (self.wx(c.x), self.wz(c.z));
            let layers = 3;
            for l in 0..layers {
                let per = layers - l;
                for i in 0..per {
                    let b = mesh(pg("Props__cardboard_box", box_geo!(0.5, 0.32, 0.5)), &self.mats.cardboard);
                    b.set_pos(ccx + (i as f64 - (per - 1) as f64 / 2.0) * 0.52, 0.16 + l as f64 * 0.32, ccz);
                    b.rotation().y = rand2(-0.15, 0.15);
                    self.world.add(&b);
                }
            }
        }
    }

    /// writing on the walls (`core_props::graffiti`), up to 10: with what an
    /// office gives, at its size, in a frightened hand
    fn tail_graffiti(&mut self, cx: &mut PropsCtx) {
        use crate::core_props::graffiti;
        let graffiti_count = 10;
        // what the run's floors say: the pool dealt by the run's seed, each
        // floor ten in a row of it (none twice on a floor, the next floor's
        // ten further on), and of those only some written
        let deck = graffiti::deck(self.run_seed, SCRAWL_POOL.len());
        // none on the Lobby (its emptiness is the point), in the Showroom
        // (spotless) or in the Borrowed House
        let writes_here = self.level_num != 4 && !matches!(self.level_scp.as_deref(), Some("store" | "house"));
        for i in 0..graffiti_count {
            let Some(c) = s_take(self, cx, true) else { break };
            let Some(spot) = s_wall_adj_spot(self, c.x, c.z) else { continue };
            // the level's draws as they were (a hand style of seven, its drip
            // roll for the first, the words, the height): what is new is
            // drawn on the writing's own streams, so no floor moves
            let k = irand(0, graffiti::MEDIA.len() as i64 - 1) as usize;
            let roll = if k == 0 { rnd() } else { 0.5 };
            let _drawn = choice(SCRAWL_POOL);
            let r = rand2(1.1, 2.1);
            let slot = (self.level_num.max(0) as usize) * graffiti_count + i;
            if !writes_here || !graffiti::written(self.run_seed, slot) {
                continue;
            }
            let text = SCRAWL_POOL[deck[slot % deck.len()]];
            let writing = graffiti::plan(text, graffiti::MEDIA[k], graffiti::seed_of(spot.pos.x, spot.pos.z, text), roll);
            // baked into its wall as the walls are built (`graffiti::bake`)
            let y = graffiti::height(&writing, r);
            self.wall_writing.push(graffiti::Planned { writing, at: spot.pos, normal: spot.normal, y });
        }
    }

    /// Keeps the vacuum's interactable on the bot (the interactable holds a
    /// copy of the position, not a reference). (Almond water and batteries
    /// once bobbed and turned here; real ones lie still: `core_props::pickups`.)
    fn tail_bobbing(&mut self, vac: Option<(usize, Obj)>) {
        self.animate(move |g, _dt, _t| {
            if let Some((idx, vg)) = &vac {
                let p = vg.pos();
                if let Some(it) = g.interactables.get_mut(*idx) {
                    it.pos = p;
                }
            }
        });
    }
}

/// The wall mark over a note already read: a pencil check and READ.
/// The ink of an ordinary note
const INK: u32 = 0x1a1408;

/// The torn note's sheet (`game/torn_note_mannequin_and_wall_clock.py`): its width (US letter), the dog-ear's
/// legs, its middle down from its head, its underside above the floor, how
/// far an unread note's corner is lifted (rad), its first fold
const NOTE_W: f64 = 0.2159;
const NOTE_A: f64 = 0.045;
const NOTE_MID: f64 = 0.088;
const NOTE_BASE: f64 = 0.0015;
const NOTE_CURL: f64 = 0.95;
const NOTE_FOLD: f64 = 0.2794 / 3.0;
/// The paper a typed note is on: 20 lb bond gone the colour of old paper
const NOTE_PAPER: &str = "#d6cdb5";

/// A note's paper, laid out as its sheet's UVs are (`b`: the part's x and z
/// bounds): toned at its edges, a fold broken into each crease, foxing in a
/// cluster or two, sometimes a water mark, grime toward the torn foot
fn note_paper_tex(b: (f64, f64, f64, f64)) -> Tex {
    let (x0, x1, z0, z1) = b;
    canvas_tex_opt(512, 448, false, move |ctx, w, h| {
        let px = |x: f64| (x - x0) / (x1 - x0) * w;
        let pz = |z: f64| (z - z0) / (z1 - z0) * h;
        ctx.set_fill_style(NOTE_PAPER);
        ctx.fill_rect(0, 0, w, h);
        // the fibre's mottle
        for k in 0..220 {
            let (x, y) = (rnd() * w, rnd() * h);
            let r = 4.0 + rnd() * 26.0;
            let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
            gr.add_color_stop(0, if k % 3 == 0 { "rgba(244,238,222,0.10)" } else { "rgba(140,118,80,0.06)" });
            gr.add_color_stop(1, "rgba(140,118,80,0)");
            ctx.set_fill_style(gr);
            ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
        }
        // toned in from its edges (the cut ones; the tear is newer)
        for (ax, ay, bx, by) in [(0.0, 0.0, 22.0, 0.0), (w, 0.0, w - 22.0, 0.0), (0.0, 0.0, 0.0, 22.0)] {
            let gr = ctx.create_linear_gradient(ax, ay, bx, by);
            gr.add_color_stop(0, "rgba(150,118,62,0.30)");
            gr.add_color_stop(1, "rgba(150,118,62,0)");
            ctx.set_fill_style(gr);
            ctx.fill_rect(0, 0, w, h);
        }
        // grime toward the torn foot, where it lay on the floor longest
        let gr = ctx.create_linear_gradient(0, pz(0.14), 0, h);
        gr.add_color_stop(0, "rgba(100,86,62,0)");
        gr.add_color_stop(1, "rgba(100,86,62,0.30)");
        ctx.set_fill_style(gr);
        ctx.fill_rect(0, 0, w, h);
        // the creases: the fold breaks the fibres (a pale line), dirt beside it
        ctx.set_line_cap("butt");
        for (vertical, at) in [(true, px(NOTE_W / 2.0)), (false, pz(NOTE_FOLD))] {
            for (dx, col, lw) in [(0.0, "rgba(246,240,226,0.55)", 1.3), (1.6, "rgba(96,80,56,0.22)", 1.2)] {
                ctx.set_stroke_style(col);
                ctx.set_line_width(lw);
                ctx.begin_path();
                if vertical {
                    ctx.move_to(at + dx, 0);
                    ctx.line_to(at + dx + (rnd() - 0.5) * 3.0, h);
                } else {
                    ctx.move_to(0, at + dx);
                    ctx.line_to(w, at + dx + (rnd() - 0.5) * 3.0);
                }
                ctx.stroke();
            }
        }
        // foxing: rust-brown specks in a cluster or two, each with its halo
        let clusters = 1 + (rnd() * 3.0) as usize;
        for _ in 0..clusters {
            let (cx, cy) = (rnd() * w, rnd() * h);
            let spread = 20.0 + rnd() * 60.0;
            for _ in 0..(6.0 + rnd() * 18.0) as usize {
                let (x, y) = (cx + (rnd() - 0.5) * spread * 2.0, cy + (rnd() - 0.5) * spread * 2.0);
                let r = 0.6 + rnd() * rnd() * 3.2;
                ctx.set_fill_style(format!("rgba(176,128,70,{})", 0.10 + 0.10 * rnd()));
                ctx.begin_path();
                ctx.arc(x, y, r * 3.0, 0, 7);
                ctx.fill();
                ctx.set_fill_style(format!("rgba(126,78,36,{})", 0.35 + 0.4 * rnd()));
                ctx.begin_path();
                ctx.arc(x, y, r, 0, 7);
                ctx.fill();
            }
        }
        // a water mark: a drop that dried with a hard brown edge
        if rnd() < 0.6 {
            let (cx, cy, r) = (rnd() * w, rnd() * h, 25.0 + rnd() * 70.0);
            let k0 = rnd() * 6.0;
            ctx.begin_path();
            for k in 0..=36 {
                let a = k as f64 / 36.0 * PI * 2.0;
                let rr = r * (1.0 + 0.16 * (a * 3.0 + k0).dsin() + 0.08 * (a * 7.0 + k0 * 2.0).dsin());
                let (x, y) = (cx + a.dcos() * rr, cy + a.dsin() * rr * 0.8);
                if k == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            ctx.set_fill_style("rgba(170,140,90,0.10)");
            ctx.fill();
            ctx.set_stroke_style("rgba(128,92,48,0.34)");
            ctx.set_line_width(1.6);
            ctx.stroke();
        }
        // a shoe went over it once
        if rnd() < 0.45 {
            let (cx, cy) = (rnd() * w, h * (0.4 + 0.6 * rnd()));
            let a = rnd() * PI;
            ctx.set_line_cap("round");
            for k in 0..7 {
                let o = (k as f64 - 3.0) * 7.0;
                ctx.set_stroke_style(format!("rgba(74,64,50,{})", 0.06 + 0.10 * rnd()));
                ctx.set_line_width(2.0 + rnd() * 4.0);
                ctx.begin_path();
                ctx.move_to(cx + a.dcos() * -70.0 - a.dsin() * o, cy + a.dsin() * -70.0 + a.dcos() * o);
                ctx.line_to(cx + a.dcos() * 70.0 - a.dsin() * o, cy + a.dsin() * 70.0 + a.dcos() * o);
                ctx.stroke();
            }
        }
        // grit
        for _ in 0..70 {
            ctx.set_fill_style(format!("rgba(58,48,38,{})", 0.2 + 0.4 * rnd()));
            ctx.begin_path();
            ctx.arc(rnd() * w, rnd() * h, 0.5 + rnd() * 0.9, 0, 7);
            ctx.fill();
        }
    })
}

/// The corner of a note's paper (both its sides, as its frame lays them:
/// the fold along its foot): the same bond, greyed by the floor it lay on
/// and the hands that turned it, the fold a crease
fn note_corner_tex() -> Tex {
    canvas_tex_opt(64, 64, false, |ctx, w, h| {
        ctx.set_fill_style(NOTE_PAPER);
        ctx.fill_rect(0, 0, w, h);
        ctx.set_fill_style("rgba(118,104,82,0.20)");
        ctx.fill_rect(0, 0, w, h);
        for _ in 0..30 {
            let (x, y) = (rnd() * w, rnd() * h);
            ctx.set_fill_style(format!("rgba(110,94,70,{})", 0.05 + 0.08 * rnd()));
            ctx.begin_path();
            ctx.arc(x, y, 2.0 + rnd() * 6.0, 0, 7);
            ctx.fill();
        }
        // toward its tip, where it was handled
        let gr = ctx.create_linear_gradient(0, h, 0, 0);
        gr.add_color_stop(0.3, "rgba(96,80,58,0)");
        gr.add_color_stop(1, "rgba(96,80,58,0.30)");
        ctx.set_fill_style(gr);
        ctx.fill_rect(0, 0, w, h);
        ctx.set_fill_style("rgba(80,66,48,0.55)");
        ctx.fill_rect(0, h - 2.0, w, 2);
    })
}

/// A note's type, as its sheet's UVs lay it out: Courier at ten to the
/// inch, six lines to the inch, inch margins, paragraphs indented five; the
/// ribbon inks each word a little differently, a word struck out here and
/// there; drawn white (the material's colour is the ink), cut off by the
/// torn foot. It looks like type; what it says is read in the notebook
fn note_type_tex(b: (f64, f64, f64, f64)) -> Tex {
    let (x0, x1, z0, z1) = b;
    canvas_tex_opt(512, 448, false, move |ctx, w, h| {
        ctx.clear_rect(0, 0, w, h);
        let ppm = w / (x1 - x0);
        let px = |x: f64| (x - x0) * ppm;
        let pz = |z: f64| (z - z0) / (z1 - z0) * h;
        let adv = 0.00254 * ppm; // one character
        let font = adv / 0.6;
        let pitch = if rnd() < 0.3 { 2.0 } else { 1.0 } * 0.004233;
        ctx.set_font(&format!("{font:.2}px Courier New"));
        ctx.set_text_align("left");
        ctx.set_text_baseline("alphabetic");
        const LETTERS: &[u8] = b"eeeeeeeeeeeettttttttaaaaaaaooooooiiiiiinnnnnnssssssshhhhhrrrrrrddddllllcccuuummwwffggyyppbbvk";
        let cols = ((NOTE_W - 0.0254 - 0.0254) / 0.00254) as i32; // 65
        let mut z = 0.0254 + 0.0035 + rnd() * 0.004;
        let mut col = 5; // the first paragraph indented
        let mut left_in_par = 3 + (rnd() * 6.0) as i32;
        let mut cap = true;
        let ribbon = 0.75 + rnd() * 0.2;
        while pz(z) < h + font {
            let line_k = 0.85 + rnd() * 0.15;
            // the line's words, ragged at the right; short at the head,
            // clear of the corner that turns down
            let mut line_end = cols - (rnd() * 6.0) as i32;
            if z < NOTE_A + 0.004 {
                line_end = line_end.min(((NOTE_W - NOTE_A - 0.0254 - 0.006) / 0.00254) as i32);
            }
            left_in_par -= 1;
            if left_in_par <= 0 {
                line_end = 10 + (rnd() * (cols - 20) as f64) as i32;
            }
            while col < line_end {
                let len = 1 + (rnd() * rnd() * 9.0) as i32;
                if col + len > line_end {
                    break;
                }
                let mut word = String::new();
                for k in 0..len {
                    let ch = LETTERS[(rnd() * LETTERS.len() as f64) as usize] as char;
                    word.push(if k == 0 && cap { ch.to_ascii_uppercase() } else { ch });
                }
                cap = false;
                let r = rnd();
                if r < 0.07 {
                    word.push(',');
                } else if r < 0.13 {
                    word.push('.');
                    cap = true;
                }
                let x = px(0.0254) + col as f64 * adv;
                let y = pz(z) + (rnd() - 0.5) * 0.8;
                let a = (ribbon * line_k * (0.7 + 0.3 * rnd())).min(1.0);
                ctx.set_fill_style(format!("rgba(255,255,255,{a:.3})"));
                ctx.fill_text(&word, x, y);
                // the ribbon fresh in places: a letter doubled over itself
                if rnd() < 0.2 {
                    ctx.set_fill_style(format!("rgba(255,255,255,{:.3})", 0.35 * a));
                    ctx.fill_text(&word, x + 0.35, y + 0.2);
                }
                // struck out
                if rnd() < 0.025 {
                    ctx.set_fill_style(format!("rgba(255,255,255,{a:.3})"));
                    ctx.fill_text(&"x".repeat(word.len()), x, y);
                }
                col += word.len() as i32 + 1;
            }
            z += pitch;
            col = 0;
            if left_in_par <= 0 {
                left_in_par = 3 + (rnd() * 6.0) as i32;
                col = 5;
                cap = true;
                if pitch < 0.005 && rnd() < 0.5 {
                    z += pitch; // a blank line between paragraphs
                }
            }
        }
    })
}
/// A story's colour as ink: dark, as ink dries on paper
pub(crate) fn ink_of(color: u32) -> u32 {
    let ch = |k: u32| (((color >> k) & 0xff) as f64 * 0.42 + 8.0).min(255.0) as u32;
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}
