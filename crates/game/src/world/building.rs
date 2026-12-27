//! The Building's floors as built (`docs/design/MEGASTRUCTURE.md`): where
//! `level::building` planned the floors, flights, voids and masses, this
//! lays them in the world. Slabs under the floors, flights of steps,
//! a parapet on every edge you can walk (and none on what you cannot
//! reach), masses of building from the fog below to the dark above, the
//! fog's floor far down; a lamp over every cell; the door down; a few
//! pickups and notes (the dead ends pay); then her story, as on the rooms.
//!
//! The rooms' passes (purposes and their placers, settling, walls,
//! ceilings) do not run here: the Building's floors are empty.
use crate::base::records::*;
use crate::level::archgen::{DIRS, GROUND_FLOOR, GROUND_MASS, GROUND_STAIR, GROUND_VOID, Ground, SLAB};
use crate::level::building::{BuildingPlan, MASS_TOP, PLAT, ROOM_DOOR, Style, VOID_DEPTH, generate_building_with};
use crate::prelude::*;
use crate::world::facade::SKIN;

/// A step's rise at most, metres
const STEP_RISE: f64 = 0.23;
/// A parapet's height and thickness, metres
pub const PARAPET_H: f64 = 1.05;
const PARAPET_T: f64 = 0.18;
/// A cell's lamp over its door, metres over the floor
pub const CELL_LAMP_Y: f64 = 2.55;
/// The void's haze: how many sheets, and how thin each is, from the first
/// under the self-assembly's fog to the last over the fog's floor (I8)
pub const VOID_HAZE_SHEETS: usize = 6;
pub const VOID_HAZE_OPACITY: [f64; VOID_HAZE_SHEETS] = [0.06, 0.08, 0.10, 0.13, 0.17, 0.22];
/// How a door lamp throws its light: a hooded bulkhead's, out from the
/// wall and down the walk. The axis of its cone falls `HOOD_TILT` below
/// the horizontal, the cone's half-angle is `HOOD_CONE` and its outer
/// `HOOD_PENUMBRA` part falls away smoothly; the hood's rim is the cone's.
/// Away from the wall the rim reaches `HOOD_CONE - HOOD_TILT` (5°) above the
/// horizontal, where nothing is drawn to catch it, and on the wall's side it
/// hangs `HOOD_TILT + HOOD_CONE - 90°` (35°) past straight down: the wall behind
/// and above the fitting is unlit, and what the lamp lights is the door's
/// head and frame, the threshold and the walk. The lamp hangs 0.15 m off
/// the wall over a door whose head is 0.3 m under it. A light straight
/// down with a 90° cone washed the wall there to near-white (the Building's
/// visual playtest, `docs/plan/MEGASTRUCTURE.md` I6); a cone that stopped
/// short of the door's head left the lamp lighting nothing a player could
/// see (I6's first blind review).
pub const HOOD_TILT: f64 = 60.0 * PI / 180.0;
pub const HOOD_CONE: f64 = 65.0 * PI / 180.0;
pub const HOOD_PENUMBRA: f64 = 1.0;
/// Where a lamp's light is, under the lamp's point: the pooled light that
/// holds a panel sits this far below it (`visuals::lighting`), and a door
/// lamp's source is drawn there
pub const LAMP_SOURCE_DROP: f64 = 0.1;
/// A door lamp's lens, the lamp's glass: dimmer than the source that
/// shows through it (I7, `docs/plan/MEGASTRUCTURE.md`)
pub const DOOR_LENS_TONE: u32 = 0xe2cfa0;
/// A door lamp's source
pub const DOOR_SOURCE_TONE: u32 = 0xfff6e2;
/// A door lamp's guard: black iron, and drawn unlit. It stands in the
/// lamp's own light a few centimetres from the source, where a lit
/// surface burns white (the frames of I7's first fitting: every face
/// turned to the source, and the underside of the upper bar, were
/// near-white from 3 m); what a guard is, in front of a lit lens, is a
/// dark line
pub const DOOR_GUARD_TONE: u32 = 0x0b0c0b;

/// A box from `a` to `b` (its length along them, tilted with them),
/// `lift` over their line, `h` high and `t` thick
pub(crate) fn along(a: Vec3, b: Vec3, lift: f64, h: f64, t: f64) -> Mat4 {
    let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let run = (dx * dx + dz * dz).sqrt().max(1e-9);
    let len = (run * run + dy * dy).sqrt();
    let q = {
        let mut q = Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), (-dz).datan2(dx));
        q.multiply(&Quat::from_axis_angle(&Vec3::new(0.0, 0.0, 1.0), dy.datan2(run)));
        q
    };
    let c = Vec3::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0 + lift + h / 2.0, (a.z + b.z) / 2.0);
    Mat4::compose(&c, &q, &Vec3::new(len, h, t))
}

/// A slab whose underside runs straight from `a` to `b` (tilted with them),
/// `thick` across itself and `width` wide: the soffit of a flight, under its
/// steps, so its underside is one sloped face and not the notched underside
/// of the blocks the steps are (`MILESTONES.md` 11)
pub(crate) fn soffit(a: Vec3, b: Vec3, thick: f64, width: f64) -> Mat4 {
    let (dx, dy, dz) = (b.x - a.x, b.y - a.y, b.z - a.z);
    let run = (dx * dx + dz * dz).sqrt().max(1e-9);
    let len = (run * run + dy * dy).sqrt();
    let roll = dy.datan2(run);
    let q = {
        let mut q = Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), (-dz).datan2(dx));
        q.multiply(&Quat::from_axis_angle(&Vec3::new(0.0, 0.0, 1.0), roll));
        q
    };
    // the slab's own up, square to its underside
    let n = Vec3::new(-roll.dsin() * dx / run, roll.dcos(), -roll.dsin() * dz / run);
    let c = Vec3::new((a.x + b.x) / 2.0 + n.x * thick / 2.0, (a.y + b.y) / 2.0 + n.y * thick / 2.0, (a.z + b.z) / 2.0 + n.z * thick / 2.0);
    Mat4::compose(&c, &q, &Vec3::new(len, thick, width))
}

/// A lamp's own frame: `at` its point (`CELL_LAMP_Y` over the floor, 0.15 m
/// off the wall a door lamp hangs on) and `out` the way its light is thrown
pub struct LampFrame {
    pub at: Vec3,
    pub out: (f64, f64),
}

impl LampFrame {
    /// A point `o` out from the wall, `y` up, `s` along it
    pub fn p(&self, o: f64, y: f64, s: f64) -> Vec3 {
        Vec3::new(self.at.x + self.out.0 * o - self.out.1 * s, self.at.y + y, self.at.z + self.out.1 * o + self.out.0 * s)
    }

    /// A box of the unit box: its middle at (o, y, s), its size (so, sy, ss)
    pub fn m(&self, (o, y, s): (f64, f64, f64), (so, sy, ss): (f64, f64, f64)) -> Mat4 {
        let (sx, sz) = if self.out.0 != 0.0 { (so, ss) } else { (ss, so) };
        Mat4::compose(&self.p(o, y, s), &Quat::IDENTITY, &Vec3::new(sx, sy, sz))
    }
}

/// The foot of the hood's rim on the wall's side: a part whose face is `d`
/// behind the source stays above this to shade nothing the cone lights
/// (`HOOD_TILT + HOOD_CONE - 90°` past straight down)
pub fn hood_foot(d: f64) -> f64 {
    -LAMP_SOURCE_DROP - d / (HOOD_TILT + HOOD_CONE - PI / 2.0).dtan()
}

/// Where a door lamp's source's falloff ends: the lens's own tone in the
/// working space, the source's material colour being multiplied by it
/// (`door_source_glow`). A source drawn at one even tone is a white patch
/// with a hard edge; falling off to the lens's tone at its edges it reads
/// as a lit tube behind glass (the second blind review's note on I7).
pub fn door_source_glow_edge() -> Color {
    let (l, s) = (Color::hex(DOOR_LENS_TONE), Color::hex(DOOR_SOURCE_TONE));
    Color { r: l.r / s.r, g: l.g / s.g, b: l.b / s.b }
}

/// The source's falloff at `t` (0 the middle of a face, 1 its edge): the
/// source's own tone in the core, then down to the lens's
pub fn door_source_glow_at(t: f64) -> Color {
    let e = door_source_glow_edge();
    let k = smoothstep(t, 0.1, 1.0);
    Color { r: 1.0 + (e.r - 1.0) * k, g: 1.0 + (e.g - 1.0) * k, b: 1.0 + (e.b - 1.0) * k }
}

/// The texture of that falloff, laid on every face of the source
fn door_source_glow() -> Tex {
    crate::placers::kit::canvas_tex_opt(64, 64, false, |ctx, w, h| {
        let g = ctx.create_radial_gradient(w / 2.0, h / 2.0, 0.0, w / 2.0, h / 2.0, w / 2.0);
        for i in 0..=10 {
            g.add_color_stop(i as f64 / 10.0, &format!("#{:06x}", door_source_glow_at(i as f64 / 10.0).get_hex()));
        }
        ctx.set_fill_style(&g);
        ctx.fill_rect(0.0, 0.0, w, h);
    })
}

/// A door lamp's fitting, in the frame of the wall it hangs on (I7,
/// `docs/plan/MEGASTRUCTURE.md`): a hooded bulkhead (the Well), a hooded
/// lantern (the Stair Halls), a hooded floodlight (the Works). Each has a
/// lens, a guard in front of it and a source that shows through; each is
/// hooded as its light is (`HOOD_*`): every face of the hood is outside
/// the cone, so it takes no light from its own lamp and shades none that
/// the cone gives. The guard stands in the light, thin and drawn unlit
/// (`DOOR_GUARD_TONE`): a dark line across the lens, not a white bar.
/// Returns the lens's and the source's boxes, the hood's boxes and the
/// guard's.
pub fn door_lamp_parts(style: Style, f: &LampFrame) -> (Mat4, Mat4, Vec<Mat4>, Vec<Mat4>) {
    let mut hood = vec![];
    let mut guard = vec![];
    let (lens, source) = match style {
        Style::Well => {
            // a bulkhead: a cast housing on a wall plate, a lens standing
            // proud of it, a visor over both
            let foot = hood_foot(0.05) + 0.01;
            hood.push(f.m((-0.0925, (foot + 0.05) / 2.0, 0.0), (0.085, 0.05 - foot, 0.26)));
            hood.push(f.m((-0.1425, (foot + 0.1) / 2.0, 0.0), (0.015, 0.1 - foot, 0.3)));
            hood.push(along(f.p(-0.135, 0.085, 0.0), f.p(0.13, -0.005, 0.0), 0.0, 0.012, 0.3));
            // (the uprights run up into the visor, whose underside is 0.024
            // over them: the second blind review saw free tops as prongs
            // standing above the housing)
            for s in [-0.12, 0.12] {
                guard.push(f.m((0.045, -0.0825, s), (0.012, 0.225, 0.012)));
            }
            for y in [-0.055, -0.145] {
                guard.push(f.m((0.045, y, 0.0), (0.012, 0.012, 0.252)));
            }
            (f.m((-0.01, -0.1, 0.0), (0.08, 0.14, 0.22)), f.m((0.002, -0.122, 0.0), (0.064, 0.104, 0.08)))
        }
        Style::Halls => {
            // an iron lantern on a wall plate: a post at each corner of the
            // glass, a glazing bar round its middle and a ring round its
            // foot, a visor. (No solid base under the glass: drawn unlit, as
            // it must be in its own lamp's cone, it read from below as a
            // dark column hanging to the door's lintel, the third blind
            // review; the glass's own foot shows the source instead.)
            let foot = -0.19;
            hood.push(along(f.p(-0.135, 0.115, 0.0), f.p(0.14, 0.05, 0.0), 0.0, 0.02, 0.27));
            hood.push(f.m((-0.1425, (foot + 0.115) / 2.0, 0.0), (0.015, 0.115 - foot, 0.24)));
            hood.push(f.m((-0.075, 0.13, 0.0), (0.15, 0.03, 0.03)));
            // (the glazing bar is at the middle of the glass, as on the
            // lanterns on posts, where it reads as a lantern and not a box:
            // the first blind review's one view against, the lantern from
            // the side)
            for (o, s) in [(-0.088, -0.088), (0.088, -0.088), (-0.088, 0.088), (0.088, 0.088)] {
                guard.push(f.m((o, -0.0775, s), (0.02, 0.265, 0.02)));
            }
            for k in [-1.0, 1.0] {
                guard.push(f.m((0.0, -0.06, k * 0.088), (0.2, 0.014, 0.014)));
                guard.push(f.m((k * 0.088, -0.06, 0.0), (0.014, 0.014, 0.2)));
                // the ring round the foot, 2 mm under the source's own
                guard.push(f.m((0.0, -0.203, k * 0.088), (0.2, 0.014, 0.014)));
                guard.push(f.m((k * 0.088, -0.203, 0.0), (0.014, 0.014, 0.2)));
            }
            (f.m((0.0, -0.06, 0.0), (0.17, 0.26, 0.17)), f.m((0.0295, -0.127, 0.0), (0.119, 0.134, 0.07)))
        }
        Style::Works => {
            // a floodlight on a wall plate: a wide lens, a hood over it and
            // cheeks at its ends, uprights before the lens
            // (the hood's top is held 10 cm over the source, where the
            // cone's rim lets it reach 0.13 m out and no further)
            hood.push(f.m((-0.01, 0.0, 0.0), (0.28, 0.012, 0.54)));
            hood.push(f.m((-0.144, -0.07, 0.0), (0.012, 0.22, 0.54)));
            for k in [-1.0, 1.0] {
                hood.push(f.m((-0.015, -0.063, k * 0.264), (0.27, 0.114, 0.012)));
            }
            // (the uprights stand from the hood's underside, not under it:
            // the first blind review saw them hover off the housing)
            for s in [-0.18, -0.06, 0.06, 0.18] {
                guard.push(f.m((0.112, -0.088, s), (0.012, 0.164, 0.012)));
            }
            // (and a rail along their feet: four bars that ended in the air
            // read as spikes standing off the housing, the second blind
            // review)
            guard.push(f.m((0.112, -0.17, 0.0), (0.012, 0.012, 0.372)));
            // (the source is a tube along the lens, not the whole of it: at
            // the lens's width it was a white slab with a cream rim)
            (f.m((0.0, -0.1, 0.0), (0.2, 0.12, 0.46)), f.m((0.027, -0.129, 0.0), (0.154, 0.07, 0.3)))
        }
    };
    (lens, source, hood, guard)
}

/// The fixture round a lamp's lit glass at `at` (boxes of the unit box into
/// `out`), so it reads as a lamp and not a lit card (`MILESTONES.md` 11):
/// the Stair Halls' an iron lantern (a base, a corner post at each edge of
/// the glass and a glazing bar round its middle, a cap and its roof, and on
/// a wall an arm out to it), the Works' a floodlight's hood and its end
/// plates; the Well's lamps on a post have none (its bulkheads hang on
/// the walls, `door_lamp_parts`). Returns the height of the fixture's
/// foot (where a post meets it).
fn lamp_fixture(style: Style, at: Vec3, out: &mut Vec<Mat4>) -> f64 {
    let mut put = |x: f64, y: f64, z: f64, sx: f64, sy: f64, sz: f64| {
        out.push(Mat4::compose(&Vec3::new(at.x + x, at.y + y, at.z + z), &Quat::IDENTITY, &Vec3::new(sx, sy, sz)));
    };
    match style {
        Style::Halls => {
            let e = 0.088;
            put(0.0, -0.165, 0.0, 0.21, 0.035, 0.21);
            for (x, z) in [(-e, -e), (e, -e), (-e, e), (e, e)] {
                put(x, 0.0, z, 0.026, 0.33, 0.026);
            }
            for k in [-1.0, 1.0] {
                put(0.0, 0.03, k * e, 0.2, 0.018, 0.018);
                put(k * e, 0.03, 0.0, 0.018, 0.018, 0.2);
            }
            put(0.0, 0.175, 0.0, 0.25, 0.05, 0.25);
            put(0.0, 0.225, 0.0, 0.15, 0.05, 0.15);
            -0.18
        }
        Style::Works => {
            put(0.0, 0.085, 0.0, 0.54, 0.05, 0.34);
            for k in [-1.0, 1.0] {
                put(k * 0.255, 0.02, 0.0, 0.03, 0.17, 0.34);
            }
            -0.06
        }
        Style::Well => 0.0,
    }
}

/// The railing of the place along an edge from `a` to `b` (on the floor)
fn rail(push: &mut impl FnMut(String, Mat4), style: Style, a: Vec3, b: Vec3, wall: &str) {
    let point = |t: f64| Vec3::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t);
    let n = |every: f64| (((b.x - a.x).dhypot(b.z - a.z)) / every).round().max(1.0) as usize;
    match style {
        // the Well: a parapet poured with the gallery
        Style::Well => push(format!("{wall}:1"), along(a, b, 0.0, PARAPET_H, PARAPET_T)),
        // the Stair Halls: a stone balustrade, its plinth, balusters and rail,
        // in the dressed granite of the floors (the walls' rock-faced blocks
        // are too coarse for a baluster)
        Style::Halls => {
            push("floor:stone:1".into(), along(a, b, 0.0, 0.16, 0.3));
            push("floor:stone:1".into(), along(a, b, 0.93, 0.13, 0.26));
            let k = n(0.42);
            for i in 0..k {
                let p = point((i as f64 + 0.5) / k as f64);
                push(
                    "floor:stone:1".into(),
                    Mat4::compose(&Vec3::new(p.x, p.y + 0.16 + 0.385, p.z), &Quat::IDENTITY, &Vec3::new(0.11, 0.77, 0.11)),
                );
            }
        }
        // the Works: posts, a mid rail, a top rail and a toe board in yellow
        Style::Works => {
            push("mat:yellow".into(), along(a, b, 1.0, 0.05, 0.05));
            push("mat:steel".into(), along(a, b, 0.5, 0.04, 0.04));
            push("mat:yellow".into(), along(a, b, 0.0, 0.12, 0.015));
            // the posts from just under the floor into the top rail (which
            // runs from 1.0 to 1.05: `along`'s lift is its underside) to its
            // centreline, a little thinner than it: their tops hidden inside
            // it at every slope (0.0225 sin θ < 0.025), their faces on no
            // other's (they were the rail's width on its line and their tops
            // poked out of a sloped rail: F6; stopped under it, the rail
            // floated: review B)
            let k = n(1.35);
            for i in 0..=k {
                let p = point(i as f64 / k as f64);
                push("mat:steel".into(), Mat4::compose(&Vec3::new(p.x, p.y + 0.51, p.z), &Quat::IDENTITY, &Vec3::new(0.045, 1.03, 0.045)));
            }
        }
    }
}

impl Game {
    /// Lays out the Building's floor for level `n` (inside the level's seed):
    /// the tiles, the ground, the plan, the solids.
    pub fn gen_building_level(&mut self, n: i32) {
        // (the way in's corridor on the first floor of a run that came through
        // the way in: `level::building::generate_building_with`)
        let (layout, plan) = generate_building_with(n, &mut || rnd(), self.came_by_way_in && n == 1);
        self.w = layout.w;
        self.h = layout.h;
        self.tiles = layout.tiles.clone();
        self.ground = layout.ground.clone();
        // no ceiling over a walk: the dark above it
        self.tile_ceil = layout.ground.iter().map(|g| if g.walkable() { g.h0.max(g.h1) + 60.0 } else { MASS_TOP }).collect();
        self.layout = Some(layout);
        self.has_layout = true;
        self.building = Some(plan);
        self.set_solids_now(None);
    }

    fn ground_at(&self, x: i32, z: i32) -> Ground {
        if !self.in_grid(x, z) {
            return Ground::mass(VOID_DEPTH, MASS_TOP);
        }
        self.ground[self.t_idx(x, z)]
    }

    /// `build_world` on a floor of the Building (after the regions)
    pub(crate) fn build_building(&mut self, bt0: f64) {
        let plan = self.building.clone().expect("a floor of the Building");
        // the Building is lit by its own lamps and windows: one dim light everywhere
        for info in self.region_info.iter_mut() {
            info.flags = 0;
            info.lit = Some(0.5);
        }
        self.spawn_pos = Vec3::new(self.wx(plan.spawn.0), self.floor_y_of(plan.spawn.0, plan.spawn.1) + EYE, self.wz(plan.spawn.1));
        self.spawn_yaw = None;
        self.building_architecture();
        self.build_lap("floors+panels", bt0);
        // (the way in's corridor: cut into the arrival's back, its door shut; the
        // run begins inside it, a metre behind the door, facing in)
        if let Some(c) = &plan.corridor {
            self.build_corridor(&plan);
            let (ex, ez) = c.entry();
            self.spawn_pos = Vec3::new(self.wx(ex) + 0.9, c.h as f64 + EYE, self.wz(ez));
            self.spawn_yaw = Some(PI / 2.0);
        }
        self.building_lamps(&plan);
        self.cell_doors.clear();
        self.dress_building(&plan);
        self.gather_figure_perches(&plan);
        self.building_fog_layers();
        self.building_void_haze();
        let prop_start = self.world.child_count();
        let core = !self.test_stub_core_placers;
        if core {
            self.building_props(&plan);
        }
        self.tag_placed(prop_start, "place_props");
        self.build_lap("core_props", bt0);
        if core {
            let c0 = self.world.child_count();
            self.place_story();
            self.tag_placed(c0, "place_story");
            let c0 = self.world.child_count();
            self.place_secrets();
            self.tag_placed(c0, "place_secrets");
        }
        self.build_lap("placement", bt0);
        if !self.test_keep_prop_looks {
            let props = self.prop_boxes(prop_start);
            self.settle_prop_looks(&props);
        }
        self.freeze_static();
        if !self.has_flag("noinstance") {
            crate::world::instancing::instancify_static(&self.world, &|x, z| self.chunk_of(x, z));
        }
        self.build_prop_cull();
        self.build_lap("architecture", bt0);
        let total = crate::base::numeric::round_decimals(self.clock_ms() - bt0, 1);
        self.build_profile.insert("t.total".into(), total);
    }

    /// The slabs, flights, parapets and masses, and the fog's floor.
    fn building_architecture(&mut self) {
        let (w, h) = (self.w, self.h);
        let style = self.building.as_ref().map_or(Style::Well, |p| p.style);
        let zone_mats = |g: &Game, x: i32, z: i32| -> (&'static str, &'static str) {
            g.zone_ref(x, z).map_or(("poured", "deck"), |zn| (zn.wall_mat, zn.floor_mat))
        };
        let mut slabs: Vec<(String, Vec<Mat4>)> = vec![];
        let mut push = |key: String, m: Mat4| match slabs.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(m),
            None => slabs.push((key, vec![m])),
        };
        for z in 0..h {
            for x in 0..w {
                let g = self.ground_at(x, z);
                let (wall, floor) = zone_mats(self, x, z);
                let (cx, cz) = (self.wx(x), self.wz(z));
                match g.kind {
                    GROUND_FLOOR => {
                        let top = g.h0 as f64;
                        push(
                            format!("floor:{floor}:1"),
                            Mat4::compose(&Vec3::new(cx, top - SLAB / 2.0, cz), &Quat::IDENTITY, &Vec3::new(CELL, SLAB, CELL)),
                        );
                    }
                    GROUND_STAIR => {
                        // steps from the low end up; each a block under its tread
                        let (h0, h1) = (g.h0 as f64, g.h1 as f64);
                        let rise = (h1 - h0).abs();
                        let n = (rise / STEP_RISE).round().max(1.0) as usize;
                        let d = g.dir as usize;
                        let (fx, fz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
                        // across the run, the steps stop a hair short of a
                        // side over the void: a railing stands there, its
                        // outer face on the tile's edge (the Well's sloped
                        // parapet), and the steps' ends on that face fought
                        // it, seen across the void (F8); inside it they are
                        // hidden. Less than the soffit's hair, so its sides
                        // still lie in no step's
                        let (ax, az) = (-fz, fx);
                        let short = |k: i32| {
                            if self.ground_at(x + ax as i32 * k, z + az as i32 * k).kind == GROUND_VOID { STEP_SHORT } else { 0.0 }
                        };
                        let (sp, sn) = (short(1), short(-1));
                        let across = CELL - sp - sn;
                        let shift = (sn - sp) / 2.0;
                        for k in 0..n {
                            // along the run, from the tile's back edge (s = 0) to its front (s = 1)
                            let (s0, s1) = (k as f64 / n as f64, (k + 1) as f64 / n as f64);
                            let top = if h1 > h0 { h0 + rise * s1 } else { h0 - rise * s0 };
                            let bottom = top - rise / n as f64 - SLAB;
                            let sm = (s0 + s1) / 2.0 - 0.5;
                            let len = CELL / n as f64;
                            let (sx, sz) = if fx != 0.0 { (len, across) } else { (across, len) };
                            push(
                                format!("floor:{floor}:1"),
                                Mat4::compose(
                                    &Vec3::new(cx + fx * sm * CELL + ax * shift, (top + bottom) / 2.0, cz + fz * sm * CELL + az * shift),
                                    &Quat::IDENTITY,
                                    &Vec3::new(sx, top - bottom, sz),
                                ),
                            );
                        }
                        // the flight's soffit: its blocks' undersides step up
                        // a tread at a time, and seen from the side that is a
                        // row of notches against the void; a slab under them
                        // along the line of their lowest edges makes it one
                        // sloped face (a hair narrower than the tile, so its
                        // sides do not lie in the steps' own)
                        let low = |s: f64| h0 + (h1 - h0) * s - rise / n as f64 - SLAB;
                        let a = Vec3::new(cx - fx * CELL / 2.0, low(0.0), cz - fz * CELL / 2.0);
                        let b = Vec3::new(cx + fx * CELL / 2.0, low(1.0), cz + fz * CELL / 2.0);
                        let thick = (rise / n as f64 + 0.03) * CELL / CELL.dhypot(rise);
                        push(format!("floor:{floor}:1"), soffit(a, b, thick, CELL - 0.02));
                    }
                    _ => {}
                }
                // a railing on each edge of a walk that looks over the void
                // (the place's own: a poured parapet, a stone balustrade, a
                // steel rail), and nowhere else: what has none cannot be walked
                if g.walkable() {
                    for dd in DIRS.iter() {
                        if self.ground_at(x + dd[0], z + dd[1]).kind != GROUND_VOID {
                            continue;
                        }
                        let (fx, fz) = (dd[0] as f64, dd[1] as f64);
                        // the edge, from one end to the other, at the floor
                        let (ox, oz) = (cx + fx * (CELL / 2.0 - PARAPET_T / 2.0), cz + fz * (CELL / 2.0 - PARAPET_T / 2.0));
                        let (ax, az) = (-fz * CELL / 2.0, fx * CELL / 2.0);
                        let fa = g.at(x, z, self.to_u(ox - ax), self.to_v(oz - az));
                        let fb = g.at(x, z, self.to_u(ox + ax), self.to_v(oz + az));
                        let a = Vec3::new(ox - ax, fa, oz - az);
                        let b = Vec3::new(ox + ax, fb, oz + az);
                        let poured = if wall == "panel" { "poured" } else { wall };
                        rail(&mut push, style, a, b, poured);
                    }
                }
            }
        }
        // the masses: one box per run of building along a row, from its foot
        // to its top (the Works' machine housings stop a few metres over
        // their floors; the rest rise out of sight). Where a face has its
        // windows (`world::facade`) the mass is drawn a panel's depth back
        // behind its skin (what a body walks into is the solids, unmoved)
        let skins = self.building.clone().map(|p| self.skin_sides(&p)).unwrap_or_default();
        // (where a face's skin starts, if it has one)
        let from = |x: i32, z: i32, d: usize| skins.get(&(x, z, d)).copied();
        // a face's skin that starts above its foot (over a lower block beside
        // it): that tile is drawn alone, in heights (`DIRS` +x, -x, +z, -z)
        let partial = |g: &Game, x: i32, z: i32| (0..4).any(|d| from(x, z, d).is_some_and(|f| f > g.ground_at(x, z).h0 as f64 + 1e-6));
        let skin = |x: i32, z: i32, d: usize| if from(x, z, d).is_some() { SKIN } else { 0.0 };
        for z in 0..h {
            let mut x = 0;
            while x < w {
                let g0 = self.ground_at(x, z);
                if g0.kind != GROUND_MASS {
                    x += 1;
                    continue;
                }
                let (wall, _) = zone_mats(self, x, z);
                if partial(self, x, z) {
                    let (y0, y1) = (g0.h0 as f64, g0.h1 as f64);
                    let mut cuts: Vec<f64> = (0..4).filter_map(|d| from(x, z, d)).filter(|&f| f > y0 && f < y1).collect();
                    cuts.extend([y0, y1]);
                    cuts.sort_by(f64::total_cmp);
                    cuts.dedup();
                    for k in 0..cuts.len() - 1 {
                        let (lo, hi) = (cuts[k], cuts[k + 1]);
                        // drawn back on the sides whose skin has begun by here
                        let back = |d: usize| if from(x, z, d).is_some_and(|f| f <= lo + 1e-6) { SKIN } else { 0.0 };
                        let (a, b) = (self.wx(x) - CELL / 2.0 + back(1), self.wx(x) + CELL / 2.0 - back(0));
                        let (c0, c1) = (self.wz(z) - CELL / 2.0 + back(3), self.wz(z) + CELL / 2.0 - back(2));
                        push(
                            format!("{wall}:1"),
                            Mat4::compose(
                                &Vec3::new((a + b) / 2.0, (lo + hi) / 2.0, (c0 + c1) / 2.0),
                                &Quat::IDENTITY,
                                &Vec3::new(b - a, hi - lo, c1 - c0),
                            ),
                        );
                    }
                    x += 1;
                    continue;
                }
                let x0 = x;
                // (a run keeps its faces along z alike: +z and -z, `DIRS` 2 and 3)
                let along = |x: i32| (skin(x, z, 2), skin(x, z, 3));
                while x < w && {
                    let g = self.ground_at(x, z);
                    g.kind == GROUND_MASS
                        && g.h0 == g0.h0
                        && g.h1 == g0.h1
                        && zone_mats(self, x, z).0 == wall
                        && along(x) == along(x0)
                        && !partial(self, x, z)
                } {
                    x += 1;
                }
                let (a, b) = (self.wx(x0) - CELL / 2.0 + skin(x0, z, 1), self.wx(x - 1) + CELL / 2.0 - skin(x - 1, z, 0));
                let (s_pz, s_nz) = along(x0);
                let (c0, c1) = (self.wz(z) - CELL / 2.0 + s_nz, self.wz(z) + CELL / 2.0 - s_pz);
                let (y0, y1) = (g0.h0 as f64, g0.h1 as f64);
                push(
                    format!("{wall}:1"),
                    Mat4::compose(
                        &Vec3::new((a + b) / 2.0, (y0 + y1) / 2.0, (c0 + c1) / 2.0),
                        &Quat::IDENTITY,
                        &Vec3::new(b - a, y1 - y0, c1 - c0),
                    ),
                );
            }
        }
        let geo = self.unit_box_geo.clone();
        for (key, list) in slabs {
            let mat = match key.as_str() {
                // the Works' painted steel, photographed and world-mapped
                // (X16); the yellow rails keep their paint (its colour is
                // its meaning: the safety yellow)
                "mat:steel" => self.arch_mat("steel:1"),
                "mat:yellow" => lambert!({ color: 0x8c7a34 }),
                _ => self.arch_mat(&key),
            };
            self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
        }
        // the fog's floor, far down
        let bottom = mesh(plane_geo!(w as f64 * CELL * 3.0, h as f64 * CELL * 3.0), lambert!({ color: 0x2b2c29 }));
        bottom.rotation().x = -PI / 2.0;
        bottom.position().y = VOID_DEPTH as f64 + 0.5;
        self.world.add(&bottom);
    }

    /// The lamps, as panels the pooled lights and the light map know: one
    /// over every cell's door; one where three or more ways meet; one at the
    /// foot of every flight (what can be walked is lit where it starts). The
    /// Well's are bulkheads on the walls, the Stair Halls' iron lanterns, the
    /// Works' floodlights on posts.
    /// Where a floor of the Building's lamps stand: over each cell's door, at
    /// the meetings of ways, at the foot of every flight — pure (nothing
    /// drawn, nothing taken from any stream), so the solids (`lamp_post_boxes`)
    /// and the lamps themselves (`building_lamps`) always agree
    fn lamp_spots(&self, plan: &BuildingPlan) -> Vec<(f64, f64, f64, bool)> {
        let mut spots: Vec<(f64, f64, f64, bool)> = vec![];
        for c in &plan.cells {
            let (dx, dz) = (DIRS[c.door][0] as f64, DIRS[c.door][1] as f64);
            let (x, z) = (self.wx(c.tile.0) + dx * (CELL / 2.0 + 0.15), self.wz(c.tile.1) + dz * (CELL / 2.0 + 0.15));
            spots.push((x, z, self.floor_y_of(c.tile.0, c.tile.1) + CELL_LAMP_Y, false));
        }
        for nd in &plan.nodes {
            if nd.degree >= 3 {
                // a post stands off the middle of the crossing, on the
                // centre of the tile to its east, as it always has: a room
                // never (a lamp planted in a room's floor would block its
                // doorway, its box solid since `MILESTONES.md` 15) — where
                // the east is one, the first walk tile round the crossing
                let rooms: Vec<(i32, i32)> = plan.rooms.iter().map(|r| r.tile).collect();
                let east = (nd.x + 1, nd.z);
                let good = |x: i32, z: i32| self.in_grid(x, z) && self.ground_at(x, z).walkable() && !rooms.contains(&(x, z));
                let (x, z) = if good(east.0, east.1) {
                    (self.wx(east.0) + CELL / 2.0, self.wz(east.1) + CELL / 2.0)
                } else {
                    match DIRS.iter().map(|d| (nd.x + d[0], nd.z + d[1])).find(|&(x, z)| good(x, z)) {
                        Some((x, z)) => (self.wx(x) + CELL / 2.0, self.wz(z) + CELL / 2.0),
                        // hemmed in: the crossing's own corner, a metre off its middle
                        None => (self.wx(nd.x) + CELL / 2.0 - 1.0, self.wz(nd.z) + CELL / 2.0 - 1.0),
                    }
                };
                spots.push((x, z, nd.storey as f64 * crate::level::building::STOREY + 3.4, true));
            }
        }
        // the foot of every flight: the floor tile its low end meets
        for z in 0..self.h {
            for x in 0..self.w {
                let g = self.ground_at(x, z);
                if g.kind != GROUND_STAIR {
                    continue;
                }
                // the low end's side
                let d = if g.h1 < g.h0 { g.dir as usize } else { g.dir as usize ^ 1 };
                let (fx, fz) = (x + DIRS[d][0], z + DIRS[d][1]);
                let foot = self.ground_at(fx, fz);
                if foot.kind != GROUND_FLOOR {
                    continue;
                }
                // to one side of the way, so it lights the first steps. On a
                // post (the Stair Halls', the Works'), the other side where a
                // cell's door is on this one, whose lamp hangs over it a
                // hand's breadth off: two heads in one place, pushed into the
                // corner of the building (`MILESTONES.md` 11). The Well's
                // hang on no post, and there the cell's wall holds it
                let (sx, sz) = (-(DIRS[d][1] as f64), DIRS[d][0] as f64);
                let y = foot.h0 as f64 + 2.6;
                let at = |k: f64| (self.wx(fx) + k * sx * (CELL / 2.0 - 0.35), self.wz(fz) + k * sz * (CELL / 2.0 - 0.35));
                let by_a_cell = |(px, pz): (f64, f64)| {
                    spots[..plan.cells.len()].iter().any(|s| (s.0 - px).dhypot(s.1 - pz) < 1.0 && (s.2 - y).abs() < 1.0)
                };
                // (a room's doorway too: a post solid since `MILESTONES.md`
                // 15 may not stand in one. The room's door faces the walk
                // beside it, its doorway 2 m wide in the face the walk is on)
                let by_a_room = |(px, pz): (f64, f64)| {
                    plan.rooms.iter().any(|r| {
                        if (r.tile.0 + DIRS[r.door][0], r.tile.1 + DIRS[r.door][1]) != (fx, fz) {
                            return false;
                        }
                        let (cx, cz) = (
                            self.wx(r.tile.0) + DIRS[r.door][0] as f64 * CELL / 2.0,
                            self.wz(r.tile.1) + DIRS[r.door][1] as f64 * CELL / 2.0,
                        );
                        (px - cx).dhypot(pz - cz) < ROOM_DOOR / 2.0 + 0.7
                    })
                };
                let blocked = |k: f64| {
                    let p = at(k);
                    by_a_cell(p) || by_a_room(p)
                };
                let other = plan.style != Style::Well && blocked(1.0) && !blocked(-1.0);
                let (px, pz) = if other {
                    at(-1.0)
                } else if blocked(1.0) && blocked(-1.0) {
                    // (both sides taken — a cell's door on one, a room's on
                    // the other: the post stands beside the flight's mouth
                    // instead, at the foot tile's lip toward the steps)
                    let (ux, uz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
                    (self.wx(fx) - ux * (CELL / 2.0 - 0.35), self.wz(fz) - uz * (CELL / 2.0 - 0.35))
                } else {
                    at(1.0)
                };
                spots.push((px, pz, y, true));
            }
        }
        spots
    }

    /// The lamp posts' solid boxes: a post stands on the walk and stops a
    /// body as a real post does (`MILESTONES.md` 15), its box as
    /// `build_ground_solids` takes them; the lamp and its light stay where
    /// they are (no light map, golden or draw moves for it)
    pub fn lamp_post_boxes(&self, plan: &BuildingPlan) -> Vec<[f32; 8]> {
        if plan.style == Style::Well {
            return vec![];
        }
        let mut out = vec![];
        for (x, z, y, post) in self.lamp_spots(plan) {
            if !post {
                continue;
            }
            // the fixture's foot: where the post's drawn top is
            let foot = y + lamp_fixture(plan.style, Vec3::new(x, y, z), &mut vec![]);
            let f = self.floor_y_at(x, z);
            let (u, v) = (self.to_u(x), self.to_v(z));
            // the drawn post is 7 cm across
            let h = (0.07 / 2.0 / CELL) as f32;
            let t = self.t_idx(self.tx(x), self.tz(z)) as f32;
            out.push([
                (u as f32) - h,
                (v as f32) - h,
                (u as f32) + h,
                (v as f32) + h,
                f as f32,
                foot as f32,
                t,
                crate::level::archgen::BOX_WALL as f32,
            ]);
        }
        out
    }

    fn building_lamps(&mut self, plan: &BuildingPlan) {
        let spots = self.lamp_spots(plan);
        let style = plan.style;
        // (a floor of the Building has no rooms' lamps of its own: the glass,
        // the lenses and the sources made here are the whole list, as when
        // the glass was the only one; a floor built after another keeps its
        // own, and a panel's mesh is the one that holds its instance)
        self.lamp_meshes.clear();
        // the glass of each lamp on a post, lit (the light map and the pooled
        // lights know it as a panel; `update_lights` sets its colour); the
        // Stair Halls' and the Works' in a fixture of their own (`lamp_fixture`)
        let geo = match style {
            Style::Well => box_geo!(0.22, 0.14, 0.22),
            Style::Halls => box_geo!(0.17, 0.3, 0.17),
            Style::Works => box_geo!(0.46, 0.12, 0.28),
        };
        let (n_cells, n_posts) = (plan.cells.len(), spots.len() - plan.cells.len());
        let glass = instanced_mesh(&geo, basic_mat!({ color: if style == Style::Halls { 0xf3d6a0 } else { 0xfff1d0 } }), n_posts);
        // a door lamp's lens and the source that shows through it
        let unit = self.unit_box_geo.clone();
        let lens = instanced_mesh(&unit, basic_mat!({ color: DOOR_LENS_TONE }), n_cells);
        let glow = door_source_glow();
        let source = instanced_mesh(&unit, basic_mat!({ map: &glow, color: DOOR_SOURCE_TONE }), n_cells);
        // (the glass is mesh 0 where there is any; a door lamp's lens and
        // source are the next two)
        let lens_mesh = if n_posts > 0 { 1 } else { 0 };
        let white = Color::white();
        let mut posts: Vec<Mat4> = vec![];
        let mut fixtures: Vec<Mat4> = vec![];
        let mut guards: Vec<Mat4> = vec![];
        let (mut gi, mut di) = (0usize, 0usize);
        // the floor's own condition (X20, the cells' state): the share of its
        // door lamps that are old — dimmer, a yellower lens, a quicker
        // stutter. The seed each lamp drew names it, so no draw moves
        let cell_old = crate::world::building_dress::Condition::of(self.current_seed).cell_old;
        for (i, &(x, z, y, post)) in spots.iter().enumerate() {
            let seed = rand1(100.0);
            let lfo_freq = 0.15 + rnd() * 0.25;
            let lfo_phase = rnd() * PI * 2.0;
            let (mesh, inst, src, hood) = if let Some(c) = plan.cells.get(i) {
                // a cell's door lamp: its fitting is built in the frame of
                // the wall it hangs on, and its light is hooded out from
                // its door and down the walk
                let (dx, dz) = (DIRS[c.door][0] as f64, DIRS[c.door][1] as f64);
                let (lens_m, source_m, hood_m, guard_m) = door_lamp_parts(style, &LampFrame { at: Vec3::new(x, y, z), out: (dx, dz) });
                lens.set_matrix_at(di, &lens_m);
                source.set_matrix_at(di, &source_m);
                // (an old lamp's lens and source a fifth dimmer and yellowed)
                let tone = if seed < 100.0 * cell_old { Color::rgb_linear(0.8, 0.72, 0.6) } else { white };
                lens.set_color_at(di, &tone);
                source.set_color_at(di, &tone);
                di += 1;
                fixtures.extend(hood_m);
                guards.extend(guard_m);
                (lens_mesh, di - 1, Some((lens_mesh + 1, di - 1)), Some((dx, dz)))
            } else {
                let mut m4 = Mat4::IDENTITY;
                m4.make_translation(x, y, z);
                glass.set_matrix_at(gi, &m4);
                glass.set_color_at(gi, &white);
                gi += 1;
                let foot = y + lamp_fixture(style, Vec3::new(x, y, z), &mut fixtures);
                // a post under it, where it does not hang from a wall, up to the
                // fixture's foot
                if post && style != Style::Well {
                    let f = self.floor_y_at(x, z);
                    posts.push(Mat4::compose(
                        &Vec3::new(x, (f + foot) / 2.0, z),
                        &Quat::IDENTITY,
                        &Vec3::new(0.07, (foot - f).max(0.1), 0.07),
                    ));
                }
                (0, gi - 1, None, None)
            };
            // (an old lamp: its pool a fifth dimmer, its stutter the
            // quicker for it)
            let (bright, lfo_freq) =
                if plan.cells.get(i).is_some() && seed < 100.0 * cell_old { (0.8, lfo_freq + 0.2) } else { (1.0, lfo_freq) };
            self.panels.push(Panel {
                wx: x,
                wz: z,
                y,
                bright,
                seed,
                rot: 0.4,
                lfo_freq,
                lfo_phase,
                h_boost: 1.0,
                mesh,
                inst,
                src,
                hood,
                ..Default::default()
            });
        }
        if !fixtures.is_empty() {
            let geo = self.unit_box_geo.clone();
            let mat = match style {
                // wrought iron; cast aluminium; and the Works' grey enamelled
                // steel, now the photographed painted steel of the place
                // (X16)
                Style::Halls => lambert!({ color: 0x2f2c28 }),
                Style::Well => lambert!({ color: 0x55574f }),
                Style::Works => self.arch_mat("steel:1"),
            };
            self.add_instanced(&geo, &mat, &fixtures, &|m: &Mat4| *m);
        }
        if !guards.is_empty() {
            // a door lamp's guard: drawn unlit, black iron (`DOOR_GUARD_TONE`)
            let geo = self.unit_box_geo.clone();
            self.add_instanced(&geo, &basic_mat!({ color: DOOR_GUARD_TONE }), &guards, &|m: &Mat4| *m);
        }
        if n_posts > 0 {
            self.world.add(&glass);
            self.lamp_meshes.push(glass);
        }
        self.world.add(&lens);
        self.world.add(&source);
        self.lamp_meshes.push(lens);
        self.lamp_meshes.push(source);
        if !posts.is_empty() {
            let geo = self.unit_box_geo.clone();
            let mat = lambert!({ color: 0x3a3936 });
            self.add_instanced(&geo, &mat, &posts, &|m: &Mat4| *m);
        }
    }

    /// The self-assembly's fog, as a surface a few layers deep over the
    /// whole floor (hidden until it comes: `world::assembly`)
    fn building_fog_layers(&mut self) {
        self.fog_layers.clear();
        // (its noise from a stream of its own: a draw from the native stream
        // at a floor's start would move every frame after it)
        let tex = crate::placers::kit::canvas_tex(256, 256, |ctx, w, h| {
            let mut r = SplitMix64::new(0xF06_5EED, 0x5A_3B1E);
            ctx.set_fill_style("#6e5a7a");
            ctx.fill_rect(0, 0, w, h);
            for _ in 0..40 {
                let (x, y, rr) = (r.next() * w, r.next() * h, 20.0 + r.next() * 70.0);
                let c = if r.next() < 0.5 { "rgba(190,160,200,0.25)" } else { "rgba(30,20,36,0.3)" };
                crate::visuals::surfaces::blotch(ctx, w, h, x, y, rr, c);
            }
        });
        {
            let mut t = tex.t();
            t.repeat = Vec2::new(6.0, 6.0);
        }
        let size = self.w.max(self.h) as f64 * CELL * 1.6;
        for (k, op) in [0.7, 0.45, 0.3].iter().enumerate() {
            let m = mesh(
                plane_geo!(size, size),
                basic_mat!({ map: &tex, color: 0xb8a4c4, transparent: true, opacity: *op, depthWrite: false, side: DoubleSide }),
            );
            m.rotation().x = -PI / 2.0;
            m.rotation().z = k as f64 * 0.7;
            m.set_visible(false);
            m.user().gameplay = true;
            self.world.add(&m);
            self.fog_layers.push(m);
        }
    }

    /// The void's own haze (I8, `docs/plan/MEGASTRUCTURE.md`): sheets laid
    /// the way the self-assembly's fog is, from where that fog first shows
    /// down to the fog's floor, so that looking down crosses them and the
    /// faces far below sink behind them. A cool grey, the colour of the
    /// place and never of where you stand; each sheet thinner than the one
    /// under it, so the first is a faint veil and the void ends in a deeper
    /// one; each with banks of thicker haze and holes of clear air, and
    /// thinning to nothing toward its rim, so that no sheet's edge and no
    /// sheet's plane against a mass is ever a line. (The first sheets were
    /// four, each as thick as the others and evenly filled: against a
    /// facade's foot they read as haze, but in a gap between piers and in a
    /// shaft they read as flat panels with hard edges — the blind review.)
    fn building_void_haze(&mut self) {
        let low = self.ground.iter().filter(|g| g.walkable()).map(|g| g.h0.min(g.h1) as f64).fold(f64::INFINITY, f64::min);
        if !low.is_finite() {
            return;
        }
        // from under the assembly's three layers (30 m, 30.8 and 31.6 m
        // below the lowest walk) to a few metres over the fog's floor
        let top = low - 32.0;
        let bottom = VOID_DEPTH as f64 + 6.0;
        // each sheet is wider than the floor by half again, and its texture
        // is at full strength out to the floor's own edge
        let size = self.w.max(self.h) as f64 * CELL * 2.4;
        for k in 0..VOID_HAZE_SHEETS {
            // (its noise from a stream of its own, as the assembly's fog's:
            // a draw from the native stream at a floor's start would move
            // every frame after it)
            let tex = crate::placers::kit::canvas_tex_opt(256, 256, false, move |ctx, w, h| {
                let mut r = SplitMix64::new(0x7A_1E5, 0xB1_2D + k as u64);
                // (the banks' sizes are in metres of the sheet, whatever the
                // canvas's own size)
                let m = w / 512.0;
                ctx.set_fill_style("rgba(100,112,126,1)");
                ctx.fill_rect(0, 0, w, h);
                // banks of thicker haze, tens of metres across
                for _ in 0..16 {
                    let (x, y, rr) = (r.next() * w, r.next() * h, (30.0 + r.next() * 70.0) * m);
                    crate::visuals::surfaces::blotch(ctx, w, h, x, y, rr, "rgba(132,144,158,0.6)");
                }
                // and holes where the air is clear
                ctx.set_global_composite_operation("destination-out");
                for _ in 0..14 {
                    let (x, y, rr) = (r.next() * w, r.next() * h, (24.0 + r.next() * 60.0) * m);
                    crate::visuals::surfaces::blotch(ctx, w, h, x, y, rr, "rgba(0,0,0,0.8)");
                }
                // the sheet's own rim is never seen: it thins to nothing
                // from the floor's edge outward
                ctx.set_global_composite_operation("destination-in");
                let g = ctx.create_radial_gradient(w / 2.0, h / 2.0, w * 0.5 / 2.4, w / 2.0, h / 2.0, w * 0.49);
                g.add_color_stop(0.0, "rgba(0,0,0,1)");
                g.add_color_stop(1.0, "rgba(0,0,0,0)");
                ctx.set_fill_style(&g);
                ctx.fill_rect(0, 0, w, h);
                ctx.set_global_composite_operation("source-over");
            });
            let m = mesh(
                plane_geo!(size, size),
                basic_mat!({ map: &tex, color: 0xffffff, transparent: true, opacity: VOID_HAZE_OPACITY[k], depthWrite: false, side: DoubleSide }),
            );
            m.rotation().x = -PI / 2.0;
            m.position().y = top + (bottom - top) * k as f64 / (VOID_HAZE_SHEETS - 1) as f64;
            m.set_name("void-haze");
            m.user().gameplay = true;
            self.world.add(&m);
        }
    }

    /// The door down, and what the floor leaves lying about: water and a
    /// battery at the ends of walks that go nowhere and in cells, a torn
    /// note or two.
    fn building_props(&mut self, plan: &BuildingPlan) {
        // the door, set in its wall
        let (ex, ez) = plan.exit;
        let (fx, fz) = (DIRS[plan.exit_side][0] as f64, DIRS[plan.exit_side][1] as f64);
        let spot = WallSpot {
            pos: Vec3::new(self.wx(ex) + fx * (CELL / 2.0 - 0.06), self.floor_y_of(ex, ez), self.wz(ez) + fz * (CELL / 2.0 - 0.06)),
            normal: Vec3::new(-fx, 0.0, -fz),
            yaw: (-fx).datan2(-fz),
        };
        self.build_exit_door(&spot);
        // the Works' door, the last of the Building's: small in its wall, and
        // the rooms' yellow round it, warm (her page there: "a small door that
        // was warm behind it")
        if plan.style == Style::Works {
            // (on the wall, 3 mm off it: the door stands on its face, the
            // leaf's back on the wall, and the paper round it)
            let paper = self.arch_mat("wp:0");
            let m = mesh(plane_geo!(2.6, 3.3), &paper);
            m.set_name("lobby-paper");
            let off = crate::core_props::doors::WALL_Z + 0.003;
            m.position().set(spot.pos.x + spot.normal.x * off, spot.pos.y + 1.65, spot.pos.z + spot.normal.z * off);
            m.rotation().y = spot.yaw;
            self.world.add(&m);
            self.world.add(&crate::core_props::doors::warm_under(&spot));
            let warm = point_light!(0xffd890, 3.0, 7, 1.6);
            warm.position().set(spot.pos.x + spot.normal.x * 0.8, spot.pos.y + 2.2, spot.pos.z + spot.normal.z * 0.8);
            self.world.add(&warm);
        }
        // where things lie: the dead ends first, then the cells. A dead
        // end's tile is drawn on its platform; one that cannot hold a thing
        // (in the edge of the floor, the arrival, the door) gives way to the
        // first of its platform's that can, with no draw, so a dead end
        // always holds something (`MILESTONES.md` 3)
        let holds = |g: &Game, t: (i32, i32)| {
            t != plan.exit && t != plan.spawn && g.in_grid(t.0, t.1) && !g.is_wall_tile(t.0, t.1) && g.ground_at(t.0, t.1).walkable()
        };
        let mut spots: Vec<(i32, i32)> = vec![];
        // (X22: on the Well, a dead end that ends at the parapet over the
        // well itself pays with the view — the drop all the way down — and
        // holds nothing: a cache or the view, never both owed. Its spot is
        // set aside, with no draw; a thing meant for it lands on the next
        // end or a cell)
        let mut views: Vec<(i32, i32)> = vec![];
        let (mx, mz) = (self.w / 2, self.h / 2);
        let over_the_well = |g: &Game, t: (i32, i32)| {
            DIRS.iter().any(|&d| {
                let n = (t.0 + d[0], t.1 + d[1]);
                let c2 = |t: (i32, i32)| (t.0 - mx).abs() + (t.1 - mz).abs();
                g.in_grid(n.0, n.1) && g.ground_at(n.0, n.1).kind == GROUND_VOID && c2(n) < c2(t)
            })
        };
        for nd in &plan.nodes {
            if nd.degree == 1 && (nd.x, nd.z) != (1, 1) {
                let t = (nd.x + irand(0, (PLAT - 1) as i64) as i32, nd.z + irand(0, (PLAT - 1) as i64) as i32);
                let t = if holds(self, t) {
                    Some(t)
                } else {
                    (0..PLAT).flat_map(|dz| (0..PLAT).map(move |dx| (nd.x + dx, nd.z + dz))).find(|&t| holds(self, t))
                };
                if let Some(t) = t {
                    if plan.style == Style::Well && over_the_well(self, t) {
                        views.push(t);
                    } else {
                        spots.push(t);
                    }
                }
            }
        }
        // (the view ends hold nothing and are owed nothing: not among the
        // spots at all)
        self.view_ends = views;
        let ends = spots.len();
        let mut cells: Vec<(i32, i32)> = plan.cells.iter().map(|c| c.tile).collect();
        let mut k = cells.len();
        while k > 1 {
            k -= 1;
            let j = irand(0, k as i64) as usize;
            cells.swap(k, j);
        }
        spots.extend(cells);
        // (a dead end's platform can run into the edge of the floor: a spot
        // there would lay a note in the wall; the draws above are kept, so
        // only such floors change)
        spots.retain(|&t| holds(self, t));
        let (waters, batteries) = (irand(2, 3) as usize, irand(1, 2) as usize);
        let mut used = 0usize;
        for i in 0..waters + batteries {
            let Some(&(tx, tz)) = spots.get(used) else { break };
            used += 1;
            let (px, pz) = (self.wx(tx) + rand2(-0.8, 0.8), self.wz(tz) + rand2(-0.8, 0.8));
            let water = i < waters;
            let base = self.floor_y_at(px, pz);
            let gp = if water { self.almond_water_at(px, pz) } else { self.battery_at(px, pz, false) };
            gp.position().set(px, base, pz);
            self.world.add(&gp);
            let p = Pickup { g: gp, taken: false, base, phase: rand1(7.0) };
            if water {
                self.almonds.push(p);
            } else {
                self.battery_items.push(p);
            }
        }
        // two of the Building's own torn notes (they lie only on its floors)
        let n = self.lore_entry_count();
        let mut pool: Vec<usize> = (0..n).filter(|&i| self.lore_entry_scp(i).as_deref() == Some("building")).collect();
        let mut i = pool.len();
        while i > 1 {
            i -= 1;
            let j = irand(0, i as i64) as usize;
            pool.swap(i, j);
        }
        let notes = 2usize;
        for &id in pool.iter().take(notes) {
            let Some(&(tx, tz)) = spots.get(used) else { break };
            used += 1;
            let m = self.build_lore_note_mesh(false, None);
            let (px, pz) = (self.wx(tx) + rand2(-0.6, 0.6), self.wz(tz) + rand2(-0.6, 0.6));
            m.position().set(px, self.floor_y_at(px, pz), pz);
            m.rotation().y = rand1(PI * 2.0);
            self.world.add(&m);
            self.lore_notes.push(LoreNote { g: m, taken: false, id });
        }
        // a floor with more dead ends than things: each left holds water or
        // a battery in turn, in the middle of its tile (no draw: the floors
        // that had enough are as they were)
        for (k, &(tx, tz)) in spots.iter().enumerate().take(ends).skip(used) {
            let (px, pz) = (self.wx(tx), self.wz(tz));
            let water = k % 2 == 0;
            let base = self.floor_y_at(px, pz);
            let gp = if water { self.almond_water_at(px, pz) } else { self.battery_at(px, pz, false) };
            gp.position().set(px, base, pz);
            self.world.add(&gp);
            let p = Pickup { g: gp, taken: false, base, phase: k as f64 * 0.9 };
            if water {
                self.almonds.push(p);
            } else {
                self.battery_items.push(p);
            }
        }
    }
}

/// How far a flight's steps stop short of a side over the void (metres):
/// inside the railing there, whose outer face is on the tile's edge (F8)
const STEP_SHORT: f64 = 0.005;
