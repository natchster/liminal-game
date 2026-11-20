//! The blast doors (`docs/plan/FACILITY.md` F10; the dossier
//! `assets/src/props/blast_door/` holds every measurement's source; the
//! parts, `assets/src/blender/props/game/doors.py`): a hinged personnel
//! blast door in a concrete wall cast across a doorway between two of the
//! facility's places (the halls, the tunnels, the Electrical Station, the
//! vaults, the pit halls), one to three a floor of the rooms from level 5,
//! chosen once the walls are final and the barricades built
//! (`blast_doors_settled`), on a stream of their own.
//!
//! As many are shut as left open (the developer's answers). A shut one is a
//! barricade, keeping every barricade rule (`core_props::barricade`: not by
//! where the floor begins, never shutting the way to the door or anything
//! to pick up, none beside another): its slab closes its opening to a body,
//! a look and the creatures' ways. An open one stands swung back as far as
//! the walls let it, its wall's two sides and its leaf stopping a body and a
//! look (`BlastDoor::hits`, `crosses`), its doorway clear.
//!
//! Each is made in its own frame: x across the doorway, y up from the floor,
//! z along the way toward the side its leaf hangs on, its origin the
//! doorway's tile's middle on the floor; the wall stands across it, `WALL_D`
//! deep, its clear opening `OPEN_W` by `OPEN_H` in the middle, the leaf on
//! its face, hinged on the left as you face it (-x). The wall's concrete is
//! laid with the architecture (`lay_blast_walls`), the door's steel is a
//! prop's (its kind `blast_door`).
use crate::assets::props::prop_part_as_modelled;
use crate::base::records::Barricade;
use crate::core_props::barricade::{APART, Opening};
use crate::level::archgen::{PITS, VAULT};
use crate::placers::kit::canvas_tex_opt;
use crate::prelude::*;
use crate::visuals::lighting::RF_MOSS;
use crate::world::lining::Face;

/// The blast doors' stream (`SplitMix64` with the level's seed)
pub const BLAST_SALT: u64 = 0xB1A5_7D00_2F3E_91C7;
/// The places of the facility a blast door stands between (the developer's
/// answer: halls, tunnels, vaults, pit halls, the Electrical Station)
pub const FACILITY: [&str; 5] = ["hall", "tunnels", "electrical", VAULT, PITS];
/// The leaf: across, up, through; its foot over the floor
pub const LEAF_W: f64 = 1.2;
pub const LEAF_H: f64 = 2.1;
pub const LEAF_T: f64 = 0.3;
pub const LEAF_Y0: f64 = 0.012;
/// The clear opening through the wall (the leaf laps it at its sides and head)
pub const OPEN_W: f64 = 1.06;
pub const OPEN_H: f64 = 2.0;
/// The steel lining the clear opening, set into the concrete (its cut is
/// this much wider at each side and higher)
pub const FRAME_T: f64 = 0.012;
/// The wall cast across the doorway: how deep it is along the way
pub const WALL_D: f64 = 0.6;
/// Between the leaf's back and the wall's face: its seal
pub const SEAL: f64 = 0.012;
/// The hinges' axis: this far beside the leaf's hinge edge (the sources'
/// 0.13-0.3 m), at the middle of its thickness (so it swings clear of its
/// wall and folds back along it, and swung square its levers stand clear of
/// the opening's line)
pub const AXIS_OUT: f64 = 0.14;
/// How far its lock pins stand out of its free edge, and its levers and
/// hinge straps off its faces (`doors.py`: `B_PIN_OUT`, the levers' 6 cm)
pub const PINS_OUT: f64 = 0.09;
pub const FACE_OUT: f64 = 0.065;
/// How far an open leaf stands swung (rad): a right angle at the least,
/// nearly back against its wall at the most, as far as the room lets it
const SWING_MIN: f64 = PI / 2.0;
const SWING_MAX: f64 = 172.0 * PI / 180.0;
/// A doorway this wide (face to face) and this high takes one
const MIN_W: f64 = 1.9;
const MIN_TOP: f64 = 2.3;
/// How near (tiles along the way) one place meets another for a doorway to take one
const SEAM_REACH: i32 = 2;
/// Its middle this near its tile's (the creatures' ways go through the middles)
const OFF_MID: f64 = 0.25;
/// What its wall stands into the faces it meets (no seam to see through)
const INTO_FACE: f64 = 0.02;

/// A rectangle on the floor that stops a body and a look: its middle, the
/// direction of its first side (unit), half its sides, its top
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slab {
    pub cx: f64,
    pub cz: f64,
    pub ux: f64,
    pub uz: f64,
    pub hu: f64,
    pub hv: f64,
    pub top: f64,
}

impl Slab {
    /// (x, z) in the slab's own frame
    fn local(&self, x: f64, z: f64) -> (f64, f64) {
        let (dx, dz) = (x - self.cx, z - self.cz);
        (dx * self.ux + dz * self.uz, -dx * self.uz + dz * self.ux)
    }
    /// Does a circle (x, z, r) touch it?
    pub fn hits(&self, x: f64, z: f64, r: f64) -> bool {
        let (u, v) = self.local(x, z);
        let (cu, cv) = (u.clamp(-self.hu, self.hu), v.clamp(-self.hv, self.hv));
        (u - cu).dpowi(2) + (v - cv).dpowi(2) < r * r
    }
    /// Does the segment (ax, az)–(bx, bz) cross it? (a slab test in its frame)
    pub fn crosses(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool {
        let (au, av) = self.local(ax, az);
        let (bu, bv) = self.local(bx, bz);
        let (du, dv) = (bu - au, bv - av);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, d, h) in [(au, du, self.hu), (av, dv, self.hv)] {
            if d.abs() < 1e-12 {
                if p < -h || p > h {
                    return false;
                }
                continue;
            }
            let (mut ta, mut tb) = ((-h - p) / d, (h - p) / d);
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            t0 = t0.max(ta);
            t1 = t1.min(tb);
            if t0 > t1 {
                return false;
            }
        }
        true
    }
}

/// A blast door as made: where, its frame, how far it stands open, what of
/// it stops a body and a look
#[derive(Clone, Debug, PartialEq)]
pub struct BlastDoor {
    /// its doorway's tile
    pub tile: usize,
    /// the way through ran along x, else along z
    pub along_x: bool,
    /// its frame: the origin (world) and the turn about y taking it to the world
    pub ox: f64,
    pub oz: f64,
    pub yaw: f64,
    /// the doorway's faces across it (its frame's x) and its lintel or ceiling
    pub lo: f64,
    pub hi: f64,
    pub top: f64,
    /// how far its leaf stands open (rad): 0, shut
    pub swing: f64,
    /// what stops a body and a look (an open one's; a shut one is a barricade)
    pub slabs: Vec<Slab>,
}

impl BlastDoor {
    pub fn shut(&self) -> bool {
        self.swing == 0.0
    }
    /// A point of its frame in the world (x, z)
    pub fn to_world(&self, x: f64, z: f64) -> (f64, f64) {
        let (c, s) = (self.yaw.dcos(), self.yaw.dsin());
        (self.ox + x * c + z * s, self.oz - x * s + z * c)
    }
    /// A rectangle of its frame (its middle, half its sides, turned by `a`
    /// as a child turned by `rotation.y = a` is) as a slab in the world
    fn slab(&self, x: f64, z: f64, hu: f64, hv: f64, a: f64, top: f64) -> Slab {
        let (cx, cz) = self.to_world(x, z);
        let w = self.yaw + a;
        Slab { cx, cz, ux: w.dcos(), uz: -w.dsin(), hu, hv, top }
    }
    /// The hinges' axis in its frame (x, z)
    pub fn axis() -> (f64, f64) {
        (-LEAF_W / 2.0 - AXIS_OUT, WALL_D / 2.0 + SEAL + LEAF_T / 2.0)
    }
    /// The leaf swung by `swing`, as a slab: all it sweeps, its pins thrown
    /// out of its free edge (`PINS_OUT`) and its levers and straps off its
    /// faces (`FACE_OUT`; a slab of the bare leaf let the pins swing into a
    /// brick wall: the blind review)
    fn leaf_slab(&self, swing: f64) -> Slab {
        let (ax, az) = Self::axis();
        // its middle from the axis, turned as the leaf is (`rotation.y = -swing`)
        let r = AXIS_OUT + (LEAF_W + PINS_OUT) / 2.0;
        let (mx, mz) = (ax + r * swing.dcos(), az + r * swing.dsin());
        self.slab(mx, mz, (LEAF_W + PINS_OUT) / 2.0, LEAF_T / 2.0 + FACE_OUT, -swing, LEAF_Y0 + LEAF_H)
    }
    /// Its wall's two sides of the clear opening, as slabs
    fn wall_slabs(&self) -> [Slab; 2] {
        let (a0, a1) = (self.lo - INTO_FACE, -OPEN_W / 2.0);
        let (b0, b1) = (OPEN_W / 2.0, self.hi + INTO_FACE);
        let half = WALL_D / 2.0;
        [
            self.slab((a0 + a1) / 2.0, 0.0, (a1 - a0) / 2.0, half, 0.0, self.top),
            self.slab((b0 + b1) / 2.0, 0.0, (b1 - b0) / 2.0, half, 0.0, self.top),
        ]
    }
    /// Does a circle (x, z, r) touch what of it stops a body?
    pub fn hits(&self, x: f64, z: f64, r: f64) -> bool {
        self.slabs.iter().any(|s| s.hits(x, z, r))
    }
    /// Does a look along the segment cross it?
    pub fn crosses(&self, ax: f64, az: f64, bx: f64, bz: f64) -> bool {
        self.slabs.iter().any(|s| s.crosses(ax, az, bx, bz))
    }
}

impl Game {
    /// Choose the floor's blast doors in its doorways between two of the
    /// facility's places and make them: one to three, as many shut as open
    /// (a draw says which comes first), a shut one under every barricade
    /// rule, an open one swung as far as the room lets it; none on the
    /// Building's floors or the Lobby, nor a floor with rules of its own;
    /// none beside a barricade or another. What lay where one now stands is
    /// taken away (`prop_start`: the floor's own props).
    pub fn blast_doors_settled(&mut self, prop_start: usize) {
        self.blast_doors.clear();
        if self.level_num < 5 || self.level_scp.is_some() || self.layout.is_none() {
            return;
        }
        let Some(exit) = self.exit_data.as_ref().map(|e| (self.tx(e.pos.x), self.tz(e.pos.z))) else { return };
        let spawn = (self.tx(self.spawn_pos.x), self.tz(self.spawn_pos.z));
        let mut r = SplitMix64::new(self.current_seed, BLAST_SALT);
        let wanted = 1 + (r.next() * 3.0) as usize;
        let first_shut = r.next() < 0.5;
        let mut cands: Vec<Opening> = self.openings().into_iter().filter(|o| self.blast_doorway(o)).collect();
        for i in (1..cands.len()).rev() {
            let j = (r.next() * (i + 1) as f64) as usize;
            cands.swap(i, j);
        }
        let pickups = self.pickup_tiles();
        let mut blocked: Vec<usize> = self.barricade_tiles.clone();
        let mut made: Vec<(i32, i32)> = vec![];
        for o in cands {
            if made.len() >= wanted {
                break;
            }
            // (each looked at draws its two, whatever becomes of it)
            let (side, swing_at) = (r.next(), r.next());
            let near = |x: i32, z: i32| (x - o.x).abs().max((z - o.z).abs()) < APART;
            if made.iter().any(|&(x, z)| near(x, z)) || self.barricades.iter().any(|b| near(b.tile as i32 % self.w, b.tile as i32 / self.w))
            {
                continue;
            }
            let shut = made.len().is_multiple_of(2) == first_shut;
            let t = self.t_idx(o.x, o.z);
            if shut {
                blocked.push(t);
                let whole = self.alt_path_exists(spawn.0, spawn.1, exit.0, exit.1, &blocked) && self.all_reached(spawn, &blocked, &pickups);
                if !whole {
                    blocked.pop();
                    continue;
                }
            }
            // the side its leaf hangs on (a draw; an open one takes the
            // other when it has no room to swing)
            let mut door = None;
            for flip in [side < 0.5, side >= 0.5] {
                let mut d = self.blast_frame(&o, flip);
                if shut {
                    door = Some(d);
                    break;
                }
                let most = self.blast_swing_room(&d);
                if most >= SWING_MIN {
                    d.swing = SWING_MIN + swing_at * (most - SWING_MIN);
                    door = Some(d);
                    break;
                }
            }
            let Some(mut d) = door else { continue };
            let at = if shut { "barricade" } else { "seam" };
            if self.place_by_layout("blast_door", at, self.wx(o.x), self.wz(o.z)).is_none() {
                if shut {
                    blocked.pop();
                }
                continue;
            }
            if shut {
                let (x0, z0) = d.to_world(d.lo, -WALL_D / 2.0);
                let (x1, z1) = d.to_world(d.hi, WALL_D / 2.0 + SEAL + LEAF_T);
                let b =
                    Barricade { tile: t, along_x: o.along_x, x0: x0.min(x1), x1: x0.max(x1), z0: z0.min(z1), z1: z0.max(z1), top: d.top };
                self.barricade_tiles.push(t);
                self.barricades.push(b);
            } else {
                let mut slabs = d.wall_slabs().to_vec();
                slabs.push(d.leaf_slab(d.swing));
                d.slabs = slabs;
            }
            self.clear_blast_door(&d, prop_start);
            let seed = (self.current_seed as u64 ^ BLAST_SALT ^ (t as u64).wrapping_mul(0x9E37_79B9)) as u32;
            let g = crate::base::rng::with_own_stream(seed, || blast_door_obj(&d));
            g.position().set(d.ox, self.floor_y_at(d.ox, d.oz), d.oz);
            g.rotation().y = d.yaw;
            {
                let mut u = g.user();
                u.placer = Some("place_props".into());
                u.s.insert("kind".into(), "blast_door".into());
                u.s.insert("by".into(), "layout".into());
                u.gameplay = true;
            }
            self.world.add(&g);
            self.blast_doors.push(d);
            made.push((o.x, o.z));
        }
    }

    /// Whether the opening is a doorway a blast door stands in: where one of
    /// the facility's places meets another of the facility's or a store
    /// (the developer's answers: within `SEAM_REACH` tiles along the way, two
    /// places, every one of them the facility's or a store's and none papered
    /// by the moss; never a finished room's carpet, paper or drywall, where
    /// its bare wall read as pasted in), wide and high
    /// enough for its wall and its leaf, its middle near its tile's, no lamp
    /// hung in its wall's way
    fn blast_doorway(&self, o: &Opening) -> bool {
        let way = |k: i32| if o.along_x { (o.x + k, o.z) } else { (o.x, o.z + k) };
        let mut zones: Vec<usize> = vec![];
        let mut facility = false;
        for k in -SEAM_REACH..=SEAM_REACH {
            let (x, z) = way(k);
            if !self.in_grid(x, z) || self.is_wall_tile(x, z) {
                continue;
            }
            let (Some(i), Some(zn)) = (self.zone_at_tile(x, z), self.zone_ref(x, z)) else { return false };
            // (a finished room's look, the Lobby's paper and carpet, an
            // office's drywall, the Poolrooms' tile, or the moss's papering
            // of the facility's own: no bare wall of the facility's there)
            let papered = self.region_info[self.region_map[self.t_idx(x, z)] as usize].flags & RF_MOSS != 0;
            if papered || !(FACILITY.contains(&zn.arch) || zn.arch == "store") {
                return false;
            }
            facility |= FACILITY.contains(&zn.arch);
            if !zones.contains(&i) {
                zones.push(i);
            }
        }
        if !facility || zones.len() < 2 || o.hi - o.lo < MIN_W || o.top < MIN_TOP {
            return false;
        }
        // (nor in a doorway the moss has papered: the Lobby's look keeps no
        // concrete wall)
        if self.region_info[self.region_map[self.t_idx(o.x, o.z)] as usize].flags & RF_MOSS != 0 {
            return false;
        }
        let mid = if o.along_x { self.wz(o.z) } else { self.wx(o.x) };
        if ((o.lo + o.hi) / 2.0 - mid).abs() > OFF_MID {
            return false;
        }
        // (a lamp on its tile hangs where the wall would stand)
        let (cx, cz) = (self.wx(o.x), self.wz(o.z));
        !self.panels.iter().any(|p| (p.wx - cx).abs() < CELL / 2.0 && (p.wz - cz).abs() < CELL / 2.0)
    }

    /// A door's frame in the opening, its leaf toward +x or +z of the world
    /// (`flip`: toward -x or -z), shut
    fn blast_frame(&self, o: &Opening, flip: bool) -> BlastDoor {
        let (ox, oz) = (self.wx(o.x), self.wz(o.z));
        // (its z along the way: rotation.y = a takes (0, 1) to (sin a, cos a))
        let yaw = match (o.along_x, flip) {
            (true, false) => PI / 2.0,
            (true, true) => -PI / 2.0,
            (false, false) => 0.0,
            (false, true) => PI,
        };
        let mut d = BlastDoor {
            tile: self.t_idx(o.x, o.z),
            along_x: o.along_x,
            ox,
            oz,
            yaw,
            lo: 0.0,
            hi: 0.0,
            top: o.top,
            swing: 0.0,
            slabs: vec![],
        };
        // the faces in its frame: x is the world's z (along x) or x, either way round
        let (fa, fb) = if o.along_x {
            let (xa, _) = d.local(ox, o.lo);
            let (xb, _) = d.local(ox, o.hi);
            (xa, xb)
        } else {
            let (xa, _) = d.local(o.lo, oz);
            let (xb, _) = d.local(o.hi, oz);
            (xa, xb)
        };
        d.lo = fa.min(fb);
        d.hi = fa.max(fb);
        d
    }

    /// How far its leaf can swing open before it meets a wall or something
    /// the floor needs (rad; under `SWING_MIN` when not that far), swinging
    /// through every angle on its way
    fn blast_swing_room(&self, d: &BlastDoor) -> f64 {
        let needed: Vec<Vec3> = self.world.children().iter().filter(|o| o.user().gameplay).map(|o| o.pos()).collect();
        let mut most = 0.0;
        let mut a = 0.0;
        while a <= SWING_MAX + 1e-9 {
            let s = d.leaf_slab(a);
            // its outline, every 0.15 m, a little out from it
            let (u, v) = ((s.ux, s.uz), (-s.uz, s.ux));
            let mut clear = true;
            'edge: for (du, dv) in [(1.0, 0.0), (0.0, 1.0)] {
                let n = (((s.hu * 2.0 * (1.0 - du)) + (s.hv * 2.0 * (1.0 - dv))) / 0.15).ceil().max(1.0) as i32;
                for k in 0..=n {
                    let f = k as f64 / n as f64 * 2.0 - 1.0;
                    for sgn in [-1.0, 1.0] {
                        let (lu, lv) = if du == 1.0 { (sgn * s.hu, f * s.hv) } else { (f * s.hu, sgn * s.hv) };
                        let (x, z) = (s.cx + lu * u.0 + lv * v.0, s.cz + lu * u.1 + lv * v.1);
                        if self.circle_hits_wall(x, z, 0.04) || needed.iter().any(|p| (p.x - x).dhypot(p.z - z) < 0.45) {
                            clear = false;
                            break 'edge;
                        }
                    }
                }
            }
            if !clear {
                break;
            }
            most = a;
            a += PI / 180.0;
        }
        most
    }

    /// What the floor had where a blast door now stands, in its wall and the
    /// sweep of its leaf, taken away (never what the floor needs)
    fn clear_blast_door(&mut self, d: &BlastDoor, start: usize) {
        let mut slabs = d.wall_slabs().to_vec();
        slabs.push(d.leaf_slab(d.swing));
        // (an open one's sweep: the leaf at its every tenth of the way)
        if !d.shut() {
            for k in 0..10 {
                slabs.push(d.leaf_slab(d.swing * k as f64 / 10.0));
            }
        }
        let keep: Vec<Obj> = self.almonds.iter().chain(self.battery_items.iter()).map(|p| p.g.clone()).collect();
        let mut gone = vec![];
        for top in self.world.children().into_iter().skip(start) {
            if top.user().gameplay || keep.iter().any(|k| k.ptr_eq(&top)) {
                continue;
            }
            let mut bb = Box3::empty();
            bb.set_from_object(&top);
            if bb.is_empty() {
                continue;
            }
            let (cx, cz) = ((bb.min.x + bb.max.x) / 2.0, (bb.min.z + bb.max.z) / 2.0);
            let r = ((bb.max.x - bb.min.x).max(bb.max.z - bb.min.z) / 2.0).min(0.6) + 0.05;
            if slabs.iter().any(|s| s.hits(cx, cz, r)) {
                gone.push(top);
            }
        }
        for top in gone {
            self.world.remove(&top);
        }
    }

    /// The concrete of the floor's blast doors' walls, laid with the
    /// architecture: each wall's two faces round its clear opening, the
    /// opening's reveal, its ends and its top where they stand proud of the
    /// faces they meet; mapped in metres on the photographed concrete, at
    /// its place's grime
    pub fn lay_blast_walls(&mut self) {
        if self.blast_doors.is_empty() {
            return;
        }
        let doors = self.blast_doors.clone();
        let mut faces: Vec<(String, Face)> = vec![];
        for d in &doors {
            let g = crate::world::arch::grime_of(&self.region_info[self.region_map[d.tile] as usize]);
            let key = format!("formwork:{g}");
            let i = match faces.iter().position(|(k, _)| *k == key) {
                Some(i) => i,
                None => {
                    faces.push((key, Face::default()));
                    faces.len() - 1
                }
            };
            let y0 = self.floor_y_at(d.ox, d.oz);
            blast_wall_faces(&mut faces[i].1, d, y0);
        }
        for (key, f) in faces {
            let mat = self.arch_mat(&key);
            let m = f.mesh(&mat);
            m.user().arch = true;
            self.world.add(&m);
        }
    }
}

impl BlastDoor {
    /// A world point (x, z) in its frame
    fn local(&self, x: f64, z: f64) -> (f64, f64) {
        let (c, s) = (self.yaw.dcos(), self.yaw.dsin());
        let (dx, dz) = (x - self.ox, z - self.oz);
        (dx * c - dz * s, dx * s + dz * c)
    }
}

/// One blast door's wall into `f`: its faces in the world, mapped in metres
/// (the photograph's 4 m), its floor at `y0`
fn blast_wall_faces(f: &mut Face, d: &BlastDoor, y0: f64) {
    let (x0, x1) = (d.lo - INTO_FACE, d.hi + INTO_FACE);
    let (h, top) = (WALL_D / 2.0, d.top + INTO_FACE);
    // (the concrete's cut: the steel lining fills it to the clear opening)
    let (ow, oh) = (OPEN_W / 2.0 + FRAME_T, OPEN_H + FRAME_T);
    let p = |x: f64, y: f64, z: f64| {
        let (wx, wz) = d.to_world(x, z);
        Vec3::new(wx, y0 + y, wz)
    };
    let n = |x: f64, z: f64| {
        let (c, s) = (d.yaw.dcos(), d.yaw.dsin());
        Vec3::new(x * c + z * s, 0.0, -x * s + z * c)
    };
    // u along the face (its frame's x, or z on an end), v up
    let uv_x = |q: &Vec3, d: &BlastDoor| {
        let (lx, lz) = d.local(q.x, q.z);
        let _ = lz;
        (lx / 4.0, (q.y - y0) / 4.0)
    };
    let uv_z = |q: &Vec3, d: &BlastDoor| {
        let (lx, lz) = d.local(q.x, q.z);
        let _ = lx;
        (lz / 4.0, (q.y - y0) / 4.0)
    };
    for side in [-1.0, 1.0] {
        let z = side * h;
        let nn = n(0.0, side);
        // round the opening: its two sides and over it
        for (a, b, ya, yb) in [(x0, -ow, 0.0, top), (ow, x1, 0.0, top), (-ow, ow, oh, top)] {
            let q = [p(a, ya, z), p(b, ya, z), p(b, yb, z), p(a, yb, z)];
            f.quad(q, nn, |v| uv_x(v, d), None);
        }
    }
    // the reveal: its two sides and its soffit
    for (x, nx) in [(-ow, 1.0), (ow, -1.0)] {
        let q = [p(x, 0.0, -h), p(x, 0.0, h), p(x, oh, h), p(x, oh, -h)];
        f.quad(q, n(nx, 0.0), |v| uv_z(v, d), None);
    }
    let q = [p(-ow, oh, -h), p(ow, oh, -h), p(ow, oh, h), p(-ow, oh, h)];
    f.quad(q, Vec3::new(0.0, -1.0, 0.0), |v| uv_x(v, d), None);
    // its ends and its top (proud of a thinner wall or lintel; hidden in a thicker)
    for (x, nx) in [(x0, -1.0), (x1, 1.0)] {
        let q = [p(x, 0.0, -h), p(x, 0.0, h), p(x, top, h), p(x, top, -h)];
        f.quad(q, n(nx, 0.0), |v| uv_z(v, d), None);
    }
    let q = [p(x0, top, -h), p(x1, top, -h), p(x1, top, h), p(x0, top, h)];
    f.quad(q, Vec3::new(0.0, 1.0, 0.0), |v| uv_x(v, d), None);
}

/// The door's steel in its frame (see the module): its frame round the
/// clear opening, its hinges' blocks and its jamb post, its sill; the leaf
/// in its hinges' frame, swung by `d.swing`, and (an open one) the block it
/// was left stopped by
pub fn blast_door_obj(d: &BlastDoor) -> Obj {
    let g = group();
    g.add(&mesh(part("BlastDoor__frame"), frame_paint()));
    g.add(&mesh(part("BlastDoor__sill"), dark_steel()));
    let leaf = group();
    let (ax, az) = BlastDoor::axis();
    leaf.position().set(ax, 0.0, az);
    leaf.rotation().y = -d.swing;
    leaf.add(&mesh(part("BlastDoor__leaf"), field_paint()));
    leaf.add(&mesh(part("BlastDoor__rim"), dark_steel()));
    leaf.add(&mesh(part("BlastDoor__pins"), machined_steel()));
    leaf.add(&mesh(part("BlastDoor__levers"), dark_steel()));
    leaf.add(&mesh(part("BlastDoor__seal"), seal_rubber()));
    if !d.shut() {
        leaf.add(&mesh(part("BlastDoor__block"), rust()));
    }
    g.add(&leaf);
    g
}

/// A part as modelled (`doors.py`)
fn part(name: &str) -> Geo {
    prop_part_as_modelled(name).unwrap_or_else(|| panic!("no prop part {name} (cargo xtask assets props)"))
}

thread_local! {
    static FIELD: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static COAT: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static STEEL: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static RUBBER: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
    static RUST: std::cell::OnceCell<Tex> = const { std::cell::OnceCell::new() };
}

/// The paint's colour: the Titan II leaf's pale green (refs 1-3, sampled
/// under flash 155, 171, 136), two shades down for the rooms' light and its
/// years (paler, it read in a dark room as lit by itself: the playtest)
const PAINT: &str = "#76826a";

/// Coats a shade apart, laid on over the years, and chips to the grey
/// primer and the steel; rust freckled through here and there (ref 15)
fn paint_coats(ctx: &mut Canvas, w: f64, h: f64, chips: usize) {
    ctx.set_fill_style(PAINT);
    ctx.fill_rect(0, 0, w, h);
    for _ in 0..50 {
        let (x, y, r) = (rnd() * w, rnd() * h, 24.0 + rnd() * 110.0);
        let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
        gr.add_color_stop(0.0, if rnd() < 0.4 { "rgba(160,170,144,0.10)" } else { "rgba(78,86,68,0.16)" });
        gr.add_color_stop(1.0, "rgba(0,0,0,0)");
        ctx.set_fill_style(&gr);
        ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
    }
    for _ in 0..chips {
        let (x, y) = (rnd() * w, rnd() * h);
        let r = 0.6 + rnd() * 2.2;
        ctx.set_fill_style(match (rnd() * 10.0) as i32 {
            0..=5 => "rgba(122,122,114,0.8)",
            6..=8 => "rgba(84,80,72,0.85)",
            _ => "rgba(128,82,46,0.8)",
        });
        ctx.begin_path();
        ctx.ellipse(x, y, r, r * (0.5 + rnd()), rnd() * 3.0, 0, PI * 2.0);
        ctx.fill();
    }
}

/// The leaf's painted field, as its face takes it whole (u across it from
/// the hinges' axis, the texture's top its head): its coats; worn to the
/// steel round the levers near its free edge (0.55 and 1.62 m up) where
/// hands threw them, scuffed and grimed low where feet and carts went by,
/// rust come up at its foot
fn field_tex() -> Tex {
    FIELD.with(|c| {
        c.get_or_init(|| {
            canvas_tex_opt(512, 1024, false, |ctx, w, h| {
                paint_coats(ctx, w, h, 160);
                // (the leaf's part spans 1.33 m from the axis, its levers
                // 1.1 m along it; 2.12 m up, its levers 0.55 and 1.62 m up)
                for ly in [0.55, 1.62] {
                    let (cx, cy) = (w * 1.1 / 1.33, h * (1.0 - (ly + 0.012) / 2.124));
                    for _ in 0..60 {
                        let a = rnd() * PI * 2.0;
                        let d = w * (0.02 + rnd() * 0.16);
                        let (x, y) = (cx + a.dcos() * d, cy + a.dsin() * d * 0.6);
                        ctx.set_fill_style(if rnd() < 0.6 { "rgba(110,108,100,0.7)" } else { "rgba(80,76,68,0.7)" });
                        ctx.fill_rect(x, y, 1.0 + rnd() * 2.5, 1.0 + rnd() * 2.0);
                    }
                }
                // grime gathered toward its edges, where no hand cleans it
                let gr = ctx.create_radial_gradient(w * 0.5, h * 0.5, w * 0.35, w * 0.5, h * 0.5, h * 0.62);
                gr.add_color_stop(0.0, "rgba(40,42,34,0)");
                gr.add_color_stop(1.0, "rgba(40,42,34,0.35)");
                ctx.set_fill_style(&gr);
                ctx.fill_rect(0, 0, w, h);
                // scuffed low, grime at the foot
                for _ in 0..90 {
                    let (x, y) = (rnd() * w, h * (0.86 + rnd() * 0.13));
                    ctx.set_fill_style("rgba(70,68,60,0.35)");
                    ctx.fill_rect(x, y, 4.0 + rnd() * 26.0, 1.0 + rnd() * 2.0);
                }
                let gr = ctx.create_linear_gradient(0, h * 0.9, 0, h);
                gr.add_color_stop(0.0, "rgba(96,70,44,0)");
                gr.add_color_stop(1.0, "rgba(96,70,44,0.55)");
                ctx.set_fill_style(&gr);
                ctx.fill_rect(0, h * 0.9, w, h * 0.1);
            })
        })
        .clone()
    })
}

/// The frame's coat: the same paint, chipped, no hand's wear
fn coat_tex() -> Tex {
    COAT.with(|c| c.get_or_init(|| canvas_tex_opt(256, 512, false, |ctx, w, h| paint_coats(ctx, w, h, 120))).clone())
}

/// The leaf's paint
fn field_paint() -> Mat {
    phong!({ color: 0xffffff, map: &field_tex(), specular: 0x2a2c28, shininess: 18 })
}
/// The frame's, its hinges' and its jamb post's paint
fn frame_paint() -> Mat {
    phong!({ color: 0xffffff, map: &coat_tex(), specular: 0x2a2c28, shininess: 18 })
}
/// Bare steel: mottled where it oxidised unevenly, scratched bright where
/// things rubbed it, freckled with rust (refs 1, 2, 11)
fn steel_tex() -> Tex {
    STEEL.with(|c| {
        c.get_or_init(|| {
            canvas_tex_opt(256, 256, false, |ctx, w, h| {
                ctx.set_fill_style("#ffffff");
                ctx.fill_rect(0, 0, w, h);
                for _ in 0..40 {
                    let (x, y, r) = (rnd() * w, rnd() * h, 10.0 + rnd() * 40.0);
                    let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
                    gr.add_color_stop(0.0, if rnd() < 0.5 { "rgba(60,58,52,0.22)" } else { "rgba(255,250,240,0.12)" });
                    gr.add_color_stop(1.0, "rgba(0,0,0,0)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
                }
                for _ in 0..70 {
                    let (x, y) = (rnd() * w, rnd() * h);
                    ctx.set_fill_style("rgba(255,255,250,0.35)");
                    ctx.fill_rect(x, y, 3.0 + rnd() * 16.0, 0.6 + rnd() * 0.8);
                }
                for _ in 0..50 {
                    let (x, y, r) = (rnd() * w, rnd() * h, 0.6 + rnd() * 2.0);
                    ctx.set_fill_style("rgba(150,84,40,0.55)");
                    ctx.begin_path();
                    ctx.ellipse(x, y, r, r * (0.6 + rnd()), rnd() * 3.0, 0, PI * 2.0);
                    ctx.fill();
                }
            })
        })
        .clone()
    })
}
/// Rubber gone grey with dust at its edges, a little cracked
fn rubber_tex() -> Tex {
    RUBBER.with(|c| {
        c.get_or_init(|| {
            canvas_tex_opt(128, 128, false, |ctx, w, h| {
                ctx.set_fill_style("#ffffff");
                ctx.fill_rect(0, 0, w, h);
                for _ in 0..60 {
                    let (x, y) = (rnd() * w, rnd() * h);
                    ctx.set_fill_style(if rnd() < 0.5 { "rgba(255,255,255,0.0)" } else { "rgba(0,0,0,0.25)" });
                    ctx.fill_rect(x, y, 1.0 + rnd() * 6.0, 0.6 + rnd());
                }
                for _ in 0..30 {
                    let (x, y, r) = (rnd() * w, rnd() * h, 4.0 + rnd() * 12.0);
                    let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
                    gr.add_color_stop(0.0, "rgba(0,0,0,0.2)");
                    gr.add_color_stop(1.0, "rgba(0,0,0,0)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
                }
            })
        })
        .clone()
    })
}
/// Rust through and through: flaking dark and orange in patches
fn rust_tex() -> Tex {
    RUST.with(|c| {
        c.get_or_init(|| {
            canvas_tex_opt(128, 128, false, |ctx, w, h| {
                ctx.set_fill_style("#ffffff");
                ctx.fill_rect(0, 0, w, h);
                for _ in 0..50 {
                    let (x, y, r) = (rnd() * w, rnd() * h, 3.0 + rnd() * 14.0);
                    let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
                    gr.add_color_stop(0.0, if rnd() < 0.5 { "rgba(40,22,12,0.45)" } else { "rgba(255,190,130,0.30)" });
                    gr.add_color_stop(1.0, "rgba(0,0,0,0)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
                }
            })
        })
        .clone()
    })
}
/// Its rim, its levers and its sill: bare steel gone dark (refs 1, 2: 87,
/// 80, 65 in shade), dark in diffuse as metals are (`STYLE.md`)
fn dark_steel() -> Mat {
    phong!({ color: 0x55524a, map: &steel_tex(), specular: 0x4a4a46, shininess: 30 })
}
/// Its pins: machined, kept bright by their throw (ref 8: 148, 131, 123)
fn machined_steel() -> Mat {
    phong!({ color: 0x6e6a64, map: &steel_tex(), specular: 0x6a6a66, shininess: 44 })
}
/// Its seal's rubber (the doors' black), dusty
fn seal_rubber() -> Mat {
    lambert!({ color: 0x1d1c1b, map: &rubber_tex() })
}
/// The block an open leaf was left stopped by: rusted through (ref 11: 161,
/// 116, 62 under tungsten)
fn rust() -> Mat {
    lambert!({ color: 0x6e4a2c, map: &rust_tex() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slab_stops_what_touches_it_and_a_look_across_it() {
        let s = Slab { cx: 1.0, cz: 2.0, ux: (0.3f64).dcos(), uz: -(0.3f64).dsin(), hu: 0.6, hv: 0.15, top: 2.1 };
        assert!(s.hits(1.0, 2.0, 0.01));
        assert!(!s.hits(1.0, 2.6, 0.2));
        assert!(s.crosses(1.0, 0.0, 1.0, 4.0));
        assert!(!s.crosses(3.0, 0.0, 3.0, 4.0));
    }

    #[test]
    fn its_frame_and_its_slabs_agree() {
        let d = BlastDoor {
            tile: 0,
            along_x: false,
            ox: 10.0,
            oz: 20.0,
            yaw: PI / 2.0,
            lo: -1.2,
            hi: 1.3,
            top: 3.0,
            swing: 0.0,
            slabs: vec![],
        };
        let (wx, wz) = d.to_world(0.3, 0.7);
        let (lx, lz) = d.local(wx, wz);
        assert!((lx - 0.3).abs() < 1e-9 && (lz - 0.7).abs() < 1e-9);
        // shut, the leaf lies across the opening on its face; at a right
        // angle it stands out along the way beside it; nearly back, along
        // the wall's face on the hinge side
        let shut = d.leaf_slab(0.0);
        let (sx, sz) = d.local(shut.cx, shut.cz);
        assert!((sx - PINS_OUT / 2.0).abs() < 1e-9 && (sz - (WALL_D / 2.0 + SEAL + LEAF_T / 2.0)).abs() < 1e-9);
        let right = d.leaf_slab(PI / 2.0);
        let (rx, rz) = d.local(right.cx, right.cz);
        assert!((rx - BlastDoor::axis().0).abs() < 1e-9 && rz > WALL_D / 2.0 + LEAF_W / 2.0);
        let back = d.leaf_slab(PI);
        let (bx, bz) = d.local(back.cx, back.cz);
        assert!(bx < -LEAF_W && (bz - shut_z()).abs() < 1e-9);
        fn shut_z() -> f64 {
            WALL_D / 2.0 + SEAL + LEAF_T / 2.0
        }
    }
}
