//! The Well's facade made real (`docs/design/MEGASTRUCTURE.md` design 3):
//! its windows were the photograph's (`visuals::photo` `panel`: twelve
//! panels a tile wide and a storey high, each with its window), flat on the
//! face, and a gallery door stood on the face over one with its frame
//! showing either side of the door. Now every face of the block toward the
//! well is a skin of panels a panel's depth deep (`SKIN`), the mass drawn
//! that far back behind it (`world::building`), and where the photograph
//! had its window the skin has an opening: a reveal, a Soviet wooden window
//! in it (its box frame, the mullion left of the middle, the fortochka over
//! the left leaf, the sashes; painted, or a plastic unit put in since; now
//! and then a grille), its glass, a galvanised drip under it, and behind
//! the glass a room (`photo::interior_tex`: the photographed windows'
//! panes, a few of them lit). A face over a lower block beside it has its
//! skin from that block's roof up. A storey's place on a face is a door's
//! or a window's, never both: a door, a storey's number painted on the
//! wall, a flight's steps that would cross it, each keeps its storey's
//! window shut (the panel whole there), and nothing is hung or written on a
//! window (`over_window`). The door's stair tower has windows of one leaf,
//! a storey apart and half a storey off the flats', lit up to the arrival's
//! height (on every floor of the Building: the Stair Halls' and the Works'
//! only windows). Seen only across the void a lit tower window is one quad:
//! the window baked into its room, its bars and what is behind them (I9,
//! `docs/plan/MEGASTRUCTURE.md`). Near a walk it is a window like any
//! other: the room's light on its reveal and on the frame's inner faces,
//! its own dirty glass, and through it the flight's edge and rail and the
//! stairwell's wall.
//!
//! What a body walks into is the solids, unchanged: the skin's face is the
//! tile's edge, where the solids' face is. Nothing here draws from the
//! build's stream or the dressing's: which windows are lit is the dressing's
//! draws as before (`dress_windows`), and how each window is worn (its
//! paint, what is behind its glass) is a stream of its own (`FACADE_SALT`).
//! About 19,000 windows a floor of the Well, so each is a few instances of
//! shared geometry, and its frame is as detailed as how near a walk it is
//! (`Lod`).
use crate::level::archgen::{DIRS, GROUND_MASS, GROUND_STAIR, Ground};
use crate::level::building::{BuildingPlan, STOREY, Style, door_lights};
use crate::prelude::*;
use std::collections::BTreeMap;

/// A panel's depth: the mass is drawn this far back where a face has its
/// skin, and the window's reveal is this deep (metres)
pub const SKIN: f64 = 0.30;
/// A flat's window opening, and its sill over the storey's line: the
/// photograph's windows, cut a hair larger (`assets/src/textures/build.py`
/// `panel`: 1.7 m x 1.5 m from 0.75 m up)
pub const OPEN_W: f64 = 1.72;
pub const OPEN_H: f64 = 1.52;
pub const OPEN_Y: f64 = 0.74;
/// The stair tower's windows: narrow, their middles where the door's lights
/// are (`level::building::door_lights`)
/// (a stairwell's window, larger than the photographed panels' lit quads:
/// through its frame its light had shrunk to a dim dot from the arrival)
pub const TOWER_W: f64 = 1.0;
pub const TOWER_H: f64 = 1.3;
/// A block beside a face this much lower leaves the face over it in the
/// well (metres)
const LOWER: f64 = 1.0;
/// How deep a flight is under its steps where it meets a face (its tread's
/// block and its soffit: `world::building`), metres
const STEPS_UNDER: f64 = 1.0;
/// The stream a window's wear comes from
pub const FACADE_SALT: u64 = 0xB01D_0D2E_55ED_0003;
/// Where the frame's bars are (as `build.py`'s interior atlas lays its panes
/// out): the mullion's middle and the fortochka's transom, fractions of the
/// opening from its left (seen from outside) and from its top
const MULLION: f64 = 0.48;
const TRANSOM: f64 = 0.30;
/// The frame: its members' face, and its depth (from its face, set 12 cm
/// into the wall, as a block's are, to its back); the mullion's and the
/// transom's faces
const FW: f64 = 0.065;
const FZ: (f64, f64) = (-0.12, -0.26);
const MW: f64 = 0.075;
const TW: f64 = 0.06;
/// The sashes in it: a rail's face, the outer sashes' depth, the inner's
const RAIL: f64 = 0.045;
const SZ: (f64, f64) = (-0.135, -0.175);
const IZ: (f64, f64) = (-0.22, -0.255);
/// The outer glass, in the outer sashes; what is behind it, a hair in front
/// of the mass's face
pub const GLASS_Z: f64 = -0.158;
// (3 cm before it: 4 mm fought the mass's face for depth across the well)
const ROOM_Z: f64 = -SKIN + 0.03;
/// What a lit stairwell window shows of its stair (I9): where the flight's
/// edge and its rail stand (between the glass and the room's wall), how much
/// of the room's light a frame's inner faces and the flight take (as a share
/// of the wall's)
const FLIGHT_Z: f64 = -0.21;
const FRAME_LIT: f64 = 0.5;
/// And what a walk below sees of a transom's underside behind its front
/// (the far window's is painted in: a share of a metre, as at 30 degrees)
const TRANSOM_UNDER: f64 = 0.07;
const FLIGHT_LIT: f64 = 0.09;
/// A lit window's tints (a lamp's warm light, a cold one, a television's
/// blue), as the lit windows had them, and the stair tower's
const LIT_TINTS: [u32; 3] = [0xd9b67a, 0xc9bfa2, 0x8e9bb0];
// (as bright as its lit quads were, through the curtain's glow, which
// takes about a sixth: the door's lights are what is steered by)
const TOWER_TINT: u32 = 0xc6f2d0;
/// How a window's frame is painted (sRGB, its share): white gone grey with
/// dirt, grey, a maroon gone brown, a brown and a dark green the residents had, and
/// a plastic unit gone yellow (bright creams read as icons in the dusk: a
/// blind review, `docs/plan/MEGASTRUCTURE.md`, the windows)
const PAINTS: [(u32, f64); 6] =
    [(0x7a776e, 0.26), (0x66635b, 0.18), (0x382827, 0.12), (0x3e2b21, 0.20), (0x333a30, 0.08), (0x8e8b82, 0.16)];
/// The share of windows with a grille in their reveal (the rising sun of
/// the photographed panels), and its paints: a faded blue, a green, black,
/// white gone grey
const GRILLE_SHARE: f64 = 0.08;
const GRILLE_PAINTS: [u32; 4] = [0x37506b, 0x3c4f3f, 0x2e2f2c, 0x8f8d86];
/// The grille stands in the reveal, before the frame; its bars' face
const GRILLE_Z: (f64, f64) = (-0.035, -0.05);
const BAR: f64 = 0.014;

/// One window or tower window in a face
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// its sill and head, metres
    pub y0: f64,
    pub y1: f64,
    /// lit from inside: the tint's index (`LIT_TINTS`; 3 the tower's)
    pub lit: Option<usize>,
}

/// A face of the building with its skin: the mass tile and the side the face
/// looks out of (`DIRS`), from its foot to its top, its openings from the
/// bottom up, and how it meets the faces at its ends
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub tile: (i32, i32),
    pub side: usize,
    pub y0: f64,
    pub y1: f64,
    /// the stair tower's face (its windows narrow, `TOWER_W`)
    pub tower: bool,
    pub openings: Vec<Opening>,
    /// at each end (to its left and right seen from outside): stopped a
    /// skin short (the face round the corner keeps the corner), and whether
    /// its end is seen (a corner, or the building's face beside it unskinned)
    pub short: [bool; 2],
    pub end: [bool; 2],
}

impl Column {
    /// The opening's width
    pub fn width(&self) -> f64 {
        if self.tower { TOWER_W } else { OPEN_W }
    }
}

/// What a face holds that a window may not be under: a door, a painted
/// number (the mass tile, the side, from and to, metres)
pub type Held = (i32, i32, usize, f64, f64);

/// How detailed a window's frame is: a walk beside it, near, or across the void
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lod {
    Near,
    Mid,
    Far,
}

/// The side of `DIRS` that is (dx, dz)
fn side_of(dx: i32, dz: i32) -> usize {
    DIRS.iter().position(|d| d[0] == dx && d[1] == dz).unwrap_or(0)
}

/// The yaw that turns +z out of side `d`
fn yaw_of(d: usize) -> f64 {
    (DIRS[d][0] as f64).datan2(DIRS[d][1] as f64)
}

/// A part's geometry by name, made once a thread (as the rooms' furniture)
fn geo_named(name: &str, make: impl FnOnce() -> Geo) -> Geo {
    thread_local! { static G: std::cell::RefCell<BTreeMap<String, Geo>> = const { std::cell::RefCell::new(BTreeMap::new()) }; }
    G.with(|g| g.borrow_mut().entry(name.to_string()).or_insert_with(make).clone())
}

/// Faces of boxes and quads merged into one geometry
#[derive(Default)]
struct Mesher {
    pos: Vec<f32>,
    nrm: Vec<f32>,
    uv: Vec<f32>,
    idx: Vec<u32>,
}

/// Which faces of a box: +x, -x, +y, -y, +z, -z
type Faces = [bool; 6];
const ALL_BUT_BACK: Faces = [true, true, true, true, true, false];
const FRONT: Faces = [false, false, false, false, true, false];
/// One face, by its place in `Faces`
const fn one(i: usize) -> Faces {
    let mut f = [false; 6];
    f[i] = true;
    f
}

impl Mesher {
    /// A quad: its middle, its two half-extents, its normal
    fn quad(&mut self, c: [f64; 3], a: [f64; 3], b: [f64; 3], n: [f64; 3]) {
        let base = (self.pos.len() / 3) as u32;
        for (s, t, u, v) in [(-1.0, -1.0, 0.0, 0.0), (1.0, -1.0, 1.0, 0.0), (1.0, 1.0, 1.0, 1.0), (-1.0, 1.0, 0.0, 1.0)] {
            for k in 0..3 {
                self.pos.push((c[k] + a[k] * s + b[k] * t) as f32);
                self.nrm.push(n[k] as f32);
            }
            self.uv.extend_from_slice(&[u, v]);
        }
        // wound so `a` x `b` faces along the normal
        let cr = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        if cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] >= 0.0 {
            self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            self.idx.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }

    /// A box from `lo` to `hi`, the faces asked for
    fn cuboid(&mut self, lo: [f64; 3], hi: [f64; 3], f: Faces) {
        let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
        let h = [(hi[0] - lo[0]) / 2.0, (hi[1] - lo[1]) / 2.0, (hi[2] - lo[2]) / 2.0];
        let ax = |k: usize, s: f64| {
            let mut v = [0.0; 3];
            v[k] = s;
            v
        };
        for (i, (k, s)) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)].into_iter().enumerate() {
            if !f[i] {
                continue;
            }
            let mut fc = c;
            fc[k] += s * h[k];
            let (p, q) = ((k + 1) % 3, (k + 2) % 3);
            self.quad(fc, ax(p, h[p]), ax(q, h[q]), ax(k, s));
        }
    }

    fn geo(self) -> Geo {
        let g = Geo::new();
        g.set_position(self.pos).set_normal(self.nrm).set_uv(self.uv).set_index(self.idx);
        g.compute_bounding_box();
        g.compute_bounding_sphere();
        g
    }
}

/// A window's panes (x0, y0, x1, y1 in the opening, seen from outside):
/// the fortochka over the left leaf, the left leaf under it, the right leaf;
/// a tower window's one leaf under its fortochka
fn panes(w: f64, h: f64, tower: bool) -> Vec<[f64; 4]> {
    let (l, r) = (-w / 2.0 + FW, w / 2.0 - FW);
    let ty = h * (1.0 - TRANSOM);
    if tower {
        return vec![[l, ty + TW / 2.0, r, h - FW], [l, FW, r, ty - TW / 2.0]];
    }
    let mx = -w / 2.0 + MULLION * w;
    vec![[l, ty + TW / 2.0, mx - MW / 2.0, h - FW], [l, FW, mx - MW / 2.0, ty - TW / 2.0], [mx + MW / 2.0, FW, r, h - FW]]
}

/// A window's frame and sashes, its origin the middle of its sill on the
/// wall's face, +z out. Near: every face a look can reach (the frame's,
/// the outer sashes', the inner sashes' faces through the glass); mid: the
/// faces toward you and the frame's inner sides; far: the bars' faces.
/// `front_only`: the bars' faces alone, the sides toward the pane being
/// drawn lit (`frame_lit_geo`)
fn frame_geo(tower: bool, lod: Lod, front_only: bool) -> Geo {
    let name = format!("facade_frame_{tower}_{lod:?}_{front_only}");
    geo_named(&name, || {
        let (w, h) = if tower { (TOWER_W, TOWER_H) } else { (OPEN_W, OPEN_H) };
        let mut m = Mesher::default();
        let (z0, z1) = (FZ.1, FZ.0);
        // which faces of the box frame's members: (all but back, one inner side, front)
        let pick = |inner: usize| -> Faces {
            match lod {
                Lod::Near if !front_only => ALL_BUT_BACK,
                Lod::Mid if !front_only => {
                    let mut f = FRONT;
                    f[inner] = true;
                    f
                }
                _ => FRONT,
            }
        };
        // the box frame: jambs, head, sill
        m.cuboid([-w / 2.0, 0.0, z0], [-w / 2.0 + FW, h, z1], pick(0));
        m.cuboid([w / 2.0 - FW, 0.0, z0], [w / 2.0, h, z1], pick(1));
        m.cuboid([-w / 2.0 + FW, h - FW, z0], [w / 2.0 - FW, h, z1], pick(3));
        m.cuboid([-w / 2.0 + FW, 0.0, z0], [w / 2.0 - FW, FW, z1], pick(2));
        // the mullion and the transom
        let ty = h * (1.0 - TRANSOM);
        let both = |a: usize, b: usize| -> Faces {
            match lod {
                Lod::Near if !front_only => ALL_BUT_BACK,
                Lod::Mid if !front_only => {
                    let mut f = FRONT;
                    f[a] = true;
                    f[b] = true;
                    f
                }
                _ => FRONT,
            }
        };
        let tr = if tower {
            w / 2.0 - FW
        } else {
            let mx = -w / 2.0 + MULLION * w;
            m.cuboid([mx - MW / 2.0, FW, z0], [mx + MW / 2.0, h - FW, z1], both(0, 1));
            mx - MW / 2.0
        };
        m.cuboid([-w / 2.0 + FW, ty - TW / 2.0, z0], [tr, ty + TW / 2.0, z1], both(2, 3));
        // the sashes: rails round each pane, the outer ones and (near) the inner
        if lod != Lod::Far {
            let layers: &[(f64, f64)] = if lod == Lod::Near { &[SZ, IZ] } else { &[SZ] };
            for (li, &(a, b)) in layers.iter().enumerate() {
                let f = if lod == Lod::Near && li == 0 && !front_only { ALL_BUT_BACK } else { FRONT };
                for [x0, y0, x1, y1] in panes(w, h, tower) {
                    m.cuboid([x0, y0, b], [x1, y0 + RAIL, a], f);
                    m.cuboid([x0, y1 - RAIL, b], [x1, y1, a], f);
                    m.cuboid([x0, y0 + RAIL, b], [x0 + RAIL, y1 - RAIL, a], f);
                    m.cuboid([x1 - RAIL, y0 + RAIL, b], [x1, y1 - RAIL, a], f);
                }
            }
        }
        m.geo()
    })
}

/// The faces of a stairwell window's frame that look onto its pane, drawn
/// in the room's light (I9): the box frame's inner sides, the transom's
/// two, the outer sashes' rails toward the pane's middle. Its origin the
/// middle of the sill on the wall's face, +z out
fn frame_lit_geo(lod: Lod) -> Geo {
    let name = format!("facade_frame_lit_{lod:?}");
    geo_named(&name, || {
        let (w, h) = (TOWER_W, TOWER_H);
        let mut m = Mesher::default();
        let (z0, z1) = (FZ.1, FZ.0);
        m.cuboid([-w / 2.0, 0.0, z0], [-w / 2.0 + FW, h, z1], one(0));
        m.cuboid([w / 2.0 - FW, 0.0, z0], [w / 2.0, h, z1], one(1));
        m.cuboid([-w / 2.0 + FW, h - FW, z0], [w / 2.0 - FW, h, z1], one(3));
        m.cuboid([-w / 2.0 + FW, 0.0, z0], [w / 2.0 - FW, FW, z1], one(2));
        let ty = h * (1.0 - TRANSOM);
        m.cuboid([-w / 2.0 + FW, ty - TW / 2.0, z0], [w / 2.0 - FW, ty + TW / 2.0, z1], [false, false, true, true, false, false]);
        if lod != Lod::Far {
            let (a, b) = SZ;
            for [x0, y0, x1, y1] in panes(w, h, true) {
                m.cuboid([x0, y0, b], [x1, y0 + RAIL, a], one(2));
                m.cuboid([x0, y1 - RAIL, b], [x1, y1, a], one(3));
                m.cuboid([x0, y0 + RAIL, b], [x0 + RAIL, y1 - RAIL, a], one(0));
                m.cuboid([x1 - RAIL, y0 + RAIL, b], [x1, y1 - RAIL, a], one(1));
            }
        }
        m.geo()
    })
}

/// How near a walk an opening is: its middle at `o_mid`, the walks near its
/// face `near_walks` (`Game::walks_near`). A walk beside the face, within a
/// storey and a half of it: `Near`. A walk within three tiles, 9 m under it
/// or 12 m over it: `Mid`. Else across the void: `Far`
fn lod_of(o_mid: f64, near_walks: &[(i32, f64, f64)]) -> Lod {
    let near =
        |k: i32, below: f64, above: f64| near_walks.iter().any(|&(ring, lo, hi)| ring <= k && o_mid > lo - below && o_mid < hi + above);
    if near(1, 1.5, 4.0) {
        Lod::Near
    } else if near(3, 9.0, 12.0) {
        Lod::Mid
    } else {
        Lod::Far
    }
}

impl Mesher {
    /// A flat polygon in the window's plane at `z`, facing +z whatever way
    /// its points (x, y) run: a triangle fan from the first
    fn fan(&mut self, pts: &[(f64, f64)], z: f64) {
        let base = (self.pos.len() / 3) as u32;
        for &(x, y) in pts {
            self.pos.extend_from_slice(&[x as f32, y as f32, z as f32]);
            self.nrm.extend_from_slice(&[0.0, 0.0, 1.0]);
            self.uv.extend_from_slice(&[x as f32, y as f32]);
        }
        let area: f64 = (0..pts.len())
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        for i in 1..pts.len() as u32 - 1 {
            if area >= 0.0 {
                self.idx.extend_from_slice(&[base, base + i, base + i + 1]);
            } else {
                self.idx.extend_from_slice(&[base, base + i + 1, base + i]);
            }
        }
    }

    /// A bar from `a` to `b` in the window's plane (x, y), `t` across, from
    /// `z.0` to `z.1` deep: its face, and with `sides` its two long sides
    fn bar(&mut self, a: (f64, f64), b: (f64, f64), t: f64, z: (f64, f64), sides: bool) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.dhypot(dy);
        if l < 1e-6 {
            return;
        }
        let (ux, uy) = (dx / l, dy / l);
        let (nx, ny) = (-uy, ux);
        let (cx, cy) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (zc, zh) = ((z.0 + z.1) / 2.0, (z.0 - z.1).abs() / 2.0);
        let front = z.0.max(z.1);
        self.quad([cx, cy, front], [ux * l / 2.0, uy * l / 2.0, 0.0], [nx * t / 2.0, ny * t / 2.0, 0.0], [0.0, 0.0, 1.0]);
        if sides {
            for s in [-1.0, 1.0] {
                self.quad(
                    [cx + nx * s * t / 2.0, cy + ny * s * t / 2.0, zc],
                    [ux * l / 2.0, uy * l / 2.0, 0.0],
                    [0.0, 0.0, zh],
                    [nx * s, ny * s, 0.0],
                );
            }
        }
    }
}

/// A grille of the rising sun, as on the photographed panels: bars round
/// the opening and down its middle, a quarter sun at its lower left, its
/// rays to the head and the far jamb; its origin the middle of the sill
fn grille_geo(near: bool) -> Geo {
    geo_named(&format!("facade_grille_{near}"), || {
        let (w, h) = (OPEN_W - 0.02, OPEN_H - 0.02);
        let (l, r) = (-w / 2.0, w / 2.0);
        let mut m = Mesher::default();
        let bar = |m: &mut Mesher, a: (f64, f64), b: (f64, f64)| m.bar(a, b, BAR, GRILLE_Z, near);
        bar(&mut m, (l, 0.01), (r, 0.01));
        bar(&mut m, (l, h), (r, h));
        bar(&mut m, (l, 0.01), (l, h));
        bar(&mut m, (r, 0.01), (r, h));
        let mx = l + MULLION * w;
        bar(&mut m, (mx, 0.01), (mx, h));
        // the quarter sun at the lower left, and its rays
        let (o, rad) = ((l, 0.01), 0.32);
        let arc: Vec<(f64, f64)> = (0..=6)
            .map(|k| {
                let a = k as f64 / 6.0 * PI / 2.0;
                (o.0 + rad * a.dcos(), o.1 + rad * a.dsin())
            })
            .collect();
        for k in 0..6 {
            bar(&mut m, arc[k], arc[k + 1]);
        }
        for k in 1..10 {
            let a = k as f64 / 10.0 * PI / 2.0;
            let (c, sn) = (a.dcos(), a.dsin());
            let start = (o.0 + rad * c, o.1 + rad * sn);
            // to the head or the far jamb, whichever it meets first
            let t = ((r - o.0) / c.max(1e-6)).min((h - o.1) / sn.max(1e-6));
            bar(&mut m, start, (o.0 + c * t, o.1 + sn * t));
        }
        m.geo()
    })
}

/// The opening's reveal: its jambs, head and sill, the wall's own surface,
/// from the face back to the mass's. `turned`: the head and the sill laid
/// out with their depth first, so that the texture's u runs from the room's
/// end (0) out to the wall's face (1), as a lit stairwell window's are (I9)
fn reveal_geo(tower: bool, turned: bool) -> Geo {
    let name = if turned { "facade_reveal_lit".to_string() } else { format!("facade_reveal_{tower}") };
    geo_named(&name, || {
        let (w, h) = if tower { (TOWER_W, TOWER_H) } else { (OPEN_W, OPEN_H) };
        let mut m = Mesher::default();
        let (zc, zh) = (-SKIN / 2.0, SKIN / 2.0);
        m.quad([-w / 2.0, h / 2.0, zc], [0.0, 0.0, zh], [0.0, h / 2.0, 0.0], [1.0, 0.0, 0.0]);
        m.quad([w / 2.0, h / 2.0, zc], [0.0, 0.0, zh], [0.0, h / 2.0, 0.0], [-1.0, 0.0, 0.0]);
        let (wide, deep) = ([w / 2.0, 0.0, 0.0], [0.0, 0.0, zh]);
        let (a, b) = if turned { (deep, wide) } else { (wide, deep) };
        m.quad([0.0, h, zc], a, b, [0.0, -1.0, 0.0]);
        m.quad([0.0, 0.0, zc], a, b, [0.0, 1.0, 0.0]);
        m.geo()
    })
}

/// What a lit stairwell window shows of its stair (I9), in the window's
/// plane (x from the middle of the sill, y from the sill; metres): the
/// flight's edge rising across the leaf at a flight's pitch, the rail over
/// it until it leaves the leaf's head, each baluster under it
fn flight_polys() -> Vec<Vec<(f64, f64)>> {
    let (w, h) = (TOWER_W, TOWER_H);
    let (x0, x1) = (-w / 2.0 + FW, w / 2.0 - FW);
    let (y0, y1) = (FW, h * (1.0 - TRANSOM) - TW / 2.0);
    let (run, rise, slab, rail) = (x1 - x0, 0.60, 0.17, 0.27);
    let top = |x: f64| y0 + 0.07 + rise * (x - x0) / run;
    // the flight's edge: a slab's thickness, from the sill up to the leaf's right
    let foot = x0 + (slab - 0.07) * run / rise;
    let mut out = vec![vec![(x0, y0), (foot, y0), (x1, top(x1) - slab), (x1, top(x1)), (x0, top(x0))]];
    let ry = |x: f64| top(x) + rail;
    let rx1 = x0 + (y1 - rail - top(x0)) * run / rise;
    out.push(vec![(x0, ry(x0) - 0.02), (rx1, y1 - 0.02), (rx1, y1), (x0, ry(x0) + 0.02)]);
    let mut x = x0 + 0.10;
    while x < rx1 - 0.03 {
        out.push(vec![(x - 0.008, top(x)), (x + 0.008, top(x)), (x + 0.008, ry(x)), (x - 0.008, ry(x))]);
        x += 0.17;
    }
    out
}

/// The flight's edge and rail standing between the glass and the far wall,
/// so that they move against it as you walk. Its origin the middle of the
/// sill, +z out
fn flight_geo() -> Geo {
    geo_named("facade_flight", || {
        let mut m = Mesher::default();
        for p in flight_polys() {
            m.fan(&p, FLIGHT_Z);
        }
        m.geo()
    })
}

/// The galvanised drip under the window: from under the frame, sloping out
/// past the wall, its edge turned down
fn drip_geo(tower: bool) -> Geo {
    geo_named(&format!("facade_drip_{tower}"), || {
        let w = if tower { TOWER_W } else { OPEN_W } + 0.04;
        let mut m = Mesher::default();
        let (back, front, fall) = ((FZ.0, 0.012), (0.055, -0.022), 0.03);
        let (cz, cy) = ((back.0 + front.0) / 2.0, (back.1 + front.1) / 2.0);
        let (dz, dy) = ((front.0 - back.0) / 2.0, (front.1 - back.1) / 2.0);
        let l = dz.dhypot(dy);
        m.quad([0.0, cy, cz], [w / 2.0, 0.0, 0.0], [0.0, dy, dz], [0.0, dz / l, -dy / l]);
        m.quad([0.0, front.1 - fall / 2.0, front.0], [w / 2.0, 0.0, 0.0], [0.0, fall / 2.0, 0.0], [0.0, 0.0, 1.0]);
        m.geo()
    })
}

/// A quad a metre square facing +z (the skin's faces, the glass, the room)
fn unit_quad() -> Geo {
    geo_named("facade_quad", || {
        let mut m = Mesher::default();
        m.quad([0.0, 0.0, 0.0], [0.5, 0.0, 0.0], [0.0, 0.5, 0.0], [0.0, 0.0, 1.0]);
        m.geo()
    })
}

/// Turned by `yaw` about +y and `pitch` about +x, at `p`, scaled
fn place(p: Vec3, yaw: f64, turn: Option<(Vec3, f64)>, s: Vec3) -> Mat4 {
    let mut q = Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), yaw);
    if let Some((axis, a)) = turn {
        q.multiply(&Quat::from_axis_angle(&axis, a));
    }
    Mat4::compose(&p, &q, &s)
}

impl Game {
    /// The faces of the building that have their skin (a mass tile, the side
    /// it looks out of) and the height it starts at: on the Well, every face
    /// of the block toward the well from its foot (not into a cell, nor a
    /// room off a walk: those are cut into it), and a face over a lower
    /// block beside it (a booth) from that block's roof up (left unskinned,
    /// its panels were blank from there to the top); on every floor, the
    /// face the door down is set in (its stair tower)
    pub fn skin_sides(&self, plan: &BuildingPlan) -> BTreeMap<(i32, i32, usize), f64> {
        let cells: Vec<(i32, i32)> = plan.cells.iter().map(|c| c.tile).collect();
        let tower = self.tower_face(plan);
        let mut out = BTreeMap::new();
        for z in 0..self.h {
            for x in 0..self.w {
                let g = self.ground_or_mass(x, z);
                if g.kind != GROUND_MASS {
                    continue;
                }
                for d in 0..4 {
                    if tower == Some((x, z, d)) {
                        out.insert((x, z, d), g.h0 as f64);
                        continue;
                    }
                    let (nx, nz) = (x + DIRS[d][0], z + DIRS[d][1]);
                    if plan.style != Style::Well || !self.in_grid(nx, nz) || cells.contains(&(nx, nz)) {
                        continue;
                    }
                    let n = self.dress_ground(plan, nx, nz);
                    if n.kind != GROUND_MASS {
                        out.insert((x, z, d), g.h0 as f64);
                    } else if n.h1 as f64 + LOWER < g.h1 as f64 && !plan.rooms.iter().any(|r| r.tile == (nx, nz)) {
                        out.insert((x, z, d), n.h1 as f64);
                    }
                }
            }
        }
        out
    }

    /// Whether a point on a face (world x, z on the face, its height `y`),
    /// the face looked at the way `into` (from the walk into the building),
    /// is over a window's opening or within `margin` of it: nothing is hung
    /// or written there (her marks, a sign, `story::marks::mark_wall`)
    pub fn over_window(&self, x: f64, z: f64, into: (i32, i32), y: f64, margin: f64) -> bool {
        let Some(d) = DIRS.iter().position(|v| v[0] == -into.0 && v[1] == -into.1) else { return false };
        let tile = (self.tx(x + into.0 as f64 * 0.05), self.tz(z + into.1 as f64 * 0.05));
        let Some(c) = self.facade.iter().find(|c| c.tile == tile && c.side == d) else { return false };
        let (dx, dz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
        let (cx, cz) = (self.wx(tile.0) + dx * CELL / 2.0, self.wz(tile.1) + dz * CELL / 2.0);
        let along = (x - cx) * dz - (z - cz) * dx;
        along.abs() < c.width() / 2.0 + margin && c.openings.iter().any(|o| y > o.y0 - margin && y < o.y1 + margin)
    }

    /// The door's stair tower: the face its door is set in
    pub(crate) fn tower_face(&self, plan: &BuildingPlan) -> Option<(i32, i32, usize)> {
        let (ex, ez) = plan.exit;
        let d = plan.exit_side;
        let (wx, wz) = (ex + DIRS[d][0], ez + DIRS[d][1]);
        (self.in_grid(wx, wz) && self.ground_or_mass(wx, wz).kind == GROUND_MASS).then_some((wx, wz, d ^ 1))
    }

    /// Every face with its skin, its windows where nothing on the face is in
    /// their way (`held`), lit where the dressing drew them lit (`lit`: the
    /// face and the storey, the tint)
    pub(crate) fn facade_columns(&self, plan: &BuildingPlan, held: &[Held], lit: &BTreeMap<(i32, i32, usize, i32), usize>) -> Vec<Column> {
        let skins = self.skin_sides(plan);
        let tower = self.tower_face(plan);
        let real = |x: i32, z: i32| self.in_grid(x, z) && self.ground_or_mass(x, z).kind == GROUND_MASS;
        let mut out = vec![];
        for (&(x, z, d), &from) in &skins {
            let g = self.ground_or_mass(x, z);
            let (y0, y1) = (from, g.h1 as f64);
            let is_tower = tower == Some((x, z, d));
            let (nx, nz) = (x + DIRS[d][0], z + DIRS[d][1]);
            let n = self.dress_ground(plan, nx, nz);
            // a flight beside the face: its floor where it meets the face,
            // under the opening (its two ends and its middle), so a window
            // its steps would cross is shut, and one over it or under its
            // soffit is not (a window by a stair is a real one: shut from
            // 0.3 m under its foot to 2.6 m over its head, the panels along
            // a flight were blank, and a blind review found them so)
            let steps = (n.kind == GROUND_STAIR).then(|| {
                let (dx, dz) = (DIRS[d][0] as f64, DIRS[d][1] as f64);
                let (cx, cz) = (self.wx(x) + dx * CELL / 2.0, self.wz(z) + dz * CELL / 2.0);
                let half = if tower == Some((x, z, d)) { TOWER_W } else { OPEN_W } / 2.0;
                let ys: Vec<f64> =
                    [-half, 0.0, half].iter().map(|&a| n.at(nx, nz, self.to_u(cx + dz * a), self.to_v(cz - dx * a))).collect();
                (ys.iter().copied().fold(f64::MAX, f64::min), ys.iter().copied().fold(f64::MIN, f64::max))
            });
            let in_way = |a: f64, b: f64| {
                held.iter().any(|&(hx, hz, hd, h0, h1)| (hx, hz, hd) == (x, z, d) && h0 < b && h1 > a)
                    // (the steps, and the flight's depth under them)
                    || steps.is_some_and(|(lo, hi)| lo - STEPS_UNDER < b && hi + 0.1 > a)
            };
            let mut openings = vec![];
            if is_tower {
                // a storey apart, as the door's lights: the first is the lamp
                // over the door; the door and its sign keep their storey
                let (ex, ez) = plan.exit;
                let floor = self.floor_y_of(ex, ez);
                let lights = door_lights(floor, self.floor_y_of(plan.spawn.0, plan.spawn.1));
                let first = floor + crate::level::building::DOOR_LIGHT;
                let mut k = ((y0 + 0.5 - first) / STOREY).ceil() as i32;
                loop {
                    let c = first + k as f64 * STOREY;
                    let (a, b) = (c - TOWER_H / 2.0, c + TOWER_H / 2.0);
                    if b > y1 - 0.5 {
                        break;
                    }
                    if k != 0 && !(a < floor + 3.2 && b > floor - 0.5) {
                        let on = k > 0 && lights.iter().skip(1).any(|&l| (l - c).abs() < 0.01);
                        openings.push(Opening { y0: a, y1: b, lit: on.then_some(LIT_TINTS.len()) });
                    }
                    k += 1;
                }
            } else {
                let mut k = ((y0 + 0.3 - OPEN_Y) / STOREY).ceil() as i32;
                loop {
                    let a = k as f64 * STOREY + OPEN_Y;
                    let b = a + OPEN_H;
                    if b > y1 - 0.3 {
                        break;
                    }
                    if !in_way(a, b) {
                        openings.push(Opening { y0: a, y1: b, lit: lit.get(&(x, z, d, k)).copied() });
                    }
                    k += 1;
                }
            }
            // its ends: to its left and right seen from outside (local -x, +x)
            let (dx, dz) = (DIRS[d][0], DIRS[d][1]);
            let mut short = [false; 2];
            let mut end = [false; 2];
            for (e, s) in [-1, 1].into_iter().enumerate() {
                // +x local is (dz, -dx) in the world
                let (ax, az) = (dz * s, -dx * s);
                if real(x + ax, z + az) {
                    continue;
                }
                let round = side_of(ax, az);
                // a room's front along the face: the skin stops short of it
                // and the room's poured front, widened to fill the inset
                // (`building_dress::dress_rooms`), meets it — a clean
                // formwork seam, where the skin's end face (the panels'
                // cross-section, a dark ragged band the room's height and
                // more) stood in the joint (X15)
                if plan.rooms.iter().any(|r| r.tile == (x + ax, z + az)) {
                    short[e] = true;
                    if std::env::var("X15_PROBE").is_ok() {
                        eprintln!("X15 room-adjacent short at face ({x},{z},{d}) end {e}");
                    }
                } else if skins.contains_key(&(x, z, round)) && dx != 0 {
                    // round a corner to a face with its skin: the face whose
                    // normal is along z keeps the corner, the other stops short
                    short[e] = true;
                } else {
                    end[e] = true;
                }
            }
            out.push(Column { tile: (x, z), side: d, y0, y1, tower: is_tower, openings, short, end });
        }
        out
    }

    /// The walks within three tiles of a face's foot (ring 1 beside it, 3
    /// within three tiles), each its lowest and highest floor: how near a
    /// window of the face is to where a body walks
    fn walks_near(&self, c: &Column) -> Vec<(i32, f64, f64)> {
        let n = (c.tile.0 + DIRS[c.side][0], c.tile.1 + DIRS[c.side][1]);
        (0..self.h)
            .flat_map(|z| (0..self.w).map(move |x| (x, z)))
            .filter_map(|(x, z)| {
                let g: Ground = self.ground_or_mass(x, z);
                g.walkable().then(|| (x, z, g.h0.min(g.h1) as f64, g.h0.max(g.h1) as f64))
            })
            .map(|(wx, wz, lo, hi)| ((wx - n.0).abs().max((wz - n.1).abs()), lo, hi))
            .filter(|&(k, _, _)| k <= 3)
            .collect()
    }

    /// How detailed an opening's frame is: how near a walk it is (`lod_of`)
    pub fn opening_lod(&self, c: &Column, o: &Opening) -> Lod {
        lod_of((o.y0 + o.y1) / 2.0, &self.walks_near(c))
    }

    /// Draw the facade's columns (`facade_columns`), their windows worn from
    /// their own stream; `wall` the place's wall (its photograph)
    pub(crate) fn build_facade(&mut self, plan: &BuildingPlan, cols: &[Column]) {
        if cols.is_empty() {
            return;
        }
        let wall = self.zone_ref(plan.spawn.0, plan.spawn.1).map_or("poured", |z| z.wall_mat);
        let skin_mat = self.arch_mat(&format!("{wall}:1"));
        // (the photograph's reveal would show its panels' joints: the panels'
        // edge is poured concrete)
        // (a grime darker than the parapets: as pale, a blind review saw the
        // reveal as a border standing proud of the wall)
        let reveal_mat = if wall == "panel" { self.arch_mat("poured:3") } else { skin_mat.clone() };
        let mut r = SplitMix64::new(self.current_seed, FACADE_SALT);
        let quad = unit_quad();
        let mut lists: BTreeMap<String, (Geo, Mat, Vec<Mat4>)> = BTreeMap::new();
        let mut put = |key: &str, geo: &Geo, mat: &dyn Fn() -> Mat, m: Mat4| {
            lists.entry(key.to_string()).or_insert_with(|| (geo.clone(), mat(), vec![])).2.push(m);
        };
        let rooms = facade_rooms();
        let paints: Vec<Mat> = PAINTS.iter().map(|&(c, _)| frame_paint(c)).collect();
        let drip = lambert!({ color: 0x74776f });
        drip.m().wear = 0.8;
        let glass = facade_glass();
        let up = Vec3::new(0.0, 1.0, 0.0);
        let right = Vec3::new(1.0, 0.0, 0.0);
        for c in cols {
            let (x, z, d) = (c.tile.0, c.tile.1, c.side);
            let yaw = yaw_of(d);
            let base = self.face_point(x, z, d, 0.0, 0.0, 0.0);
            let (dz, dx) = (DIRS[d][1] as f64, DIRS[d][0] as f64);
            // a point in the face's frame (x right seen from outside, y up, z out)
            let at = |lx: f64, y: f64, lz: f64| Vec3::new(base.x + lx * dz + lz * dx, y, base.z - lx * dx + lz * dz);
            let w = c.width();
            let (l, rr) = (-CELL / 2.0 + if c.short[0] { SKIN } else { 0.0 }, CELL / 2.0 - if c.short[1] { SKIN } else { 0.0 });
            let h = c.y1 - c.y0;
            let ym = (c.y0 + c.y1) / 2.0;
            // the piers either side of the windows, the panel's face between them
            for (a, b) in [(l, -w / 2.0), (w / 2.0, rr)] {
                put("skin", &quad, &|| skin_mat.clone(), place(at((a + b) / 2.0, ym, 0.0), yaw, None, Vec3::new(b - a, h, 1.0)));
            }
            let mut from = c.y0;
            for o in c.openings.iter().map(|o| (o.y0, o.y1)).chain(std::iter::once((c.y1, c.y1))) {
                if o.0 > from + 1e-6 {
                    put(
                        "skin",
                        &quad,
                        &|| skin_mat.clone(),
                        place(at(0.0, (from + o.0) / 2.0, 0.0), yaw, None, Vec3::new(w, o.0 - from, 1.0)),
                    );
                }
                from = o.1;
            }
            // its top, and its ends where they are seen
            put(
                "skin",
                &quad,
                &|| skin_mat.clone(),
                place(at((l + rr) / 2.0, c.y1, -SKIN / 2.0), yaw, Some((right, -PI / 2.0)), Vec3::new(rr - l, SKIN, 1.0)),
            );
            for (e, s) in [-1.0, 1.0].into_iter().enumerate() {
                if c.end[e] {
                    let ex = if e == 0 { l } else { rr };
                    put(
                        "skin",
                        &quad,
                        &|| skin_mat.clone(),
                        place(at(ex, ym, -SKIN / 2.0), yaw, Some((up, s * PI / 2.0)), Vec3::new(SKIN, h, 1.0)),
                    );
                }
            }
            // the windows; the walks near the face, once a face (each a ring:
            // 1 beside it, 3 within three tiles), for how near a window is
            let near_walks = self.walks_near(c);
            let mut below: Option<usize> = None;
            for o in &c.openings {
                // (its own draws, every window alike, in the faces' order)
                let (pv, rv, gv) = (r.next(), r.next(), r.next());
                let o_mid = (o.y0 + o.y1) / 2.0;
                let lod = lod_of(o_mid, &near_walks);
                let sill = at(0.0, o.y0, 0.0);
                let one = Vec3::new(1.0, 1.0, 1.0);
                let tw = c.tower;
                // a lit window of the stair tower that a walk is near enough
                // to see into (I9): the room's light on its reveal and on the
                // frame's inner faces, its own dirty glass, the flight's edge
                // and rail inside, and the stairwell's wall at the back
                let lit_tower = tw && o.lit.is_some();
                let seen = lit_tower && lod != Lod::Far;
                if seen {
                    put("reveal_lit", &reveal_geo(true, true), &|| reveal_lit_mat(), place(sill, yaw, None, one));
                } else if lit_tower {
                    // (across the void: the room's light on it still, and
                    // the frame's dark where its front would hide the rest)
                    put("reveal_far", &reveal_geo(true, true), &|| reveal_far_mat(), place(sill, yaw, None, one));
                } else {
                    put(&format!("reveal_{tw}"), &reveal_geo(tw, false), &|| reveal_mat.clone(), place(sill, yaw, None, one));
                }
                let paint = {
                    let mut acc = 0.0;
                    PAINTS.iter().position(|&(_, p)| {
                        acc += p;
                        pv < acc
                    })
                }
                .unwrap_or(0);
                // (a lit tower window seen only across the void is its light:
                // its bars, under a pixel there, dimmed the door's lights)
                if !lit_tower || lod != Lod::Far {
                    // (the key names every input of the geometry: a lit
                    // window near a walk has only its front faces here, its
                    // inner faces drawn in the room's light; an unlit one has
                    // the whole frame. Review 3 found a lit and an unlit
                    // window of one column, sharing a paint and a lod, drawn
                    // with whichever frame was put first.)
                    put(
                        &format!("frame_{tw}_{lod:?}_{paint}_{seen}"),
                        &frame_geo(tw, lod, seen),
                        &|| paints[paint].clone(),
                        place(sill, yaw, None, one),
                    );
                    if seen {
                        put(
                            &format!("frame_lit_{lod:?}_{paint}"),
                            &frame_lit_geo(lod),
                            &|| lit_paint(PAINTS[paint].0),
                            place(sill, yaw, None, one),
                        );
                    }
                }
                // now and then a grille in the reveal (a flat's, never the tower's)
                // (across the void its rays are under a pixel, and shimmered as
                // the eye turned: the visual playtest's flicker)
                if !tw && gv < GRILLE_SHARE && lod != Lod::Far {
                    let k = ((gv / GRILLE_SHARE) * GRILLE_PAINTS.len() as f64) as usize % GRILLE_PAINTS.len();
                    let near = lod == Lod::Near;
                    put(&format!("grille_{near}_{k}"), &grille_geo(near), &|| frame_paint(GRILLE_PAINTS[k]), place(sill, yaw, None, one));
                }
                let (ow, oh) = (w, o.y1 - o.y0);
                // (across the void its drip is under a pixel, and its glass,
                // seen through on every frame, cost more than all the rest:
                // the room behind takes the glass's sheen there, `facade_rooms`)
                if lod != Lod::Far {
                    put(&format!("drip_{tw}"), &drip_geo(tw), &|| drip.clone(), place(sill, yaw, None, one));
                    put(
                        if seen { "glass_tower" } else { "glass" },
                        &quad,
                        &|| if seen { tower_glass() } else { glass.clone() },
                        place(at(0.0, o_mid, GLASS_Z), yaw, None, Vec3::new(ow - 2.0 * FW, oh - 2.0 * FW, 1.0)),
                    );
                    if seen {
                        put("flight", &flight_geo(), &|| flight_mat(), place(sill, yaw, None, one));
                    }
                }
                // the room behind it, dark, or lit
                let (key, mat) = match o.lit {
                    Some(t) => {
                        let cell = (rv * LIT_ROOMS as f64) as usize % LIT_ROOMS;
                        let tint = if t < LIT_TINTS.len() { LIT_TINTS[t] } else { TOWER_TINT };
                        let key = if seen {
                            "stairwell".to_string()
                        } else if lit_tower {
                            "stairwell_far".to_string()
                        } else {
                            format!("lit_{t}_{cell}_{tw}")
                        };
                        (key, (tint, Some(cell)))
                    }
                    None => {
                        // (never the room of the window under it: two alike,
                        // one over the other, were seen; no draw)
                        let mut cell = (rv * rooms.len() as f64) as usize % rooms.len();
                        if below == Some(cell) {
                            cell = (cell + 1) % rooms.len();
                        }
                        below = Some(cell);
                        (format!("room_{cell}_{tw}"), (0, Some(cell)))
                    }
                };
                let make = || match (o.lit, tw, seen, lit_tower) {
                    (Some(_), _, true, _) => stairwell_mat(),
                    (Some(_), _, false, true) => stairwell_far_mat(),
                    (Some(_), _, false, false) => lit_room(mat.0, mat.1.unwrap_or(0), tw),
                    (None, true, _, _) => room(mat.1.unwrap_or(0), true),
                    (None, false, _, _) => rooms[mat.1.unwrap_or(0)].clone(),
                };
                put(&key, &quad, &make, place(at(0.0, o_mid, ROOM_Z), yaw, None, Vec3::new(ow, oh, 1.0)));
            }
        }
        let start = self.world.child_count();
        for (_, (geo, mat, list)) in lists {
            self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
        }
        // (what it is, to the tools that read the scene: `debug::things`)
        for k in start..self.world.child_count() {
            if let Some(o) = self.world.child(k) {
                o.user().s.insert("thing".into(), "facade".into());
            }
        }
    }
}

/// How many of the interior atlas's cells are lit rooms used (the first)
const LIT_ROOMS: usize = 4;

/// The rooms behind the glass, dark: the atlas's cells, lit by where they
/// are as the wall is (a room with no light on, darker than its wall), with
/// a glass's sheen where a lamp is (a far window has no glass of its own)
fn facade_rooms() -> Vec<Mat> {
    (0..crate::visuals::photo::INTERIOR_CELLS).map(|k| room(k, false)).collect()
}

/// The room `cell` behind a window, dark (a tower's: its one leaf)
fn room(cell: usize, tower: bool) -> Mat {
    let map = if tower {
        crate::visuals::photo::interior_leaf_tex(false, cell, 1.0 - MULLION)
    } else {
        crate::visuals::photo::interior_tex(false, cell)
    };
    let m = phong!({ map: map, specular: 0x1c1c1c, shininess: 80 });
    m.m().look_settled = true;
    m
}

/// A lit room: its light through the curtains, tinted (the tower's window
/// one leaf: only its right leaf's room, where no seam of the atlas is)
fn lit_room(tint: u32, cell: usize, tower: bool) -> Mat {
    let map = if tower {
        crate::visuals::photo::interior_leaf_tex(true, cell, 1.0 - MULLION)
    } else {
        crate::visuals::photo::interior_tex(true, cell)
    };
    let m = basic_mat!({ color: tint, map: map });
    m.m().look_settled = true;
    m
}

/// A colour (sRGB) in the tower's light at `k` of the stairwell wall's
fn in_tower_light(c: u32, k: f64) -> u32 {
    let ch = |v: u32, t: u32| {
        let l = engine::math::srgb_to_linear((v & 255) as f64 / 255.0) * engine::math::srgb_to_linear((t & 255) as f64 / 255.0) * k;
        (engine::math::linear_to_srgb(l.clamp(0.0, 1.0)) * 255.0).round() as u32
    };
    (ch(c >> 16, TOWER_TINT >> 16) << 16) | (ch(c >> 8, TOWER_TINT >> 8) << 8) | ch(c, TOWER_TINT)
}

/// The light of a lit stairwell window on its reveal (I9): the room's tint,
/// brightest at the room's end, at the frame's front still half of it, and
/// gone at the wall's face
fn reveal_lit_mat() -> Mat {
    let tex = crate::placers::kit::canvas_tex_opt(64, 4, false, |ctx, w, h| {
        let g = ctx.create_linear_gradient(0.0, 0.0, w, 0.0);
        g.add_color_stop(0.0, "rgb(204,204,204)");
        g.add_color_stop(0.6, "rgb(186,186,186)");
        g.add_color_stop(0.8, "rgb(124,124,124)");
        g.add_color_stop(1.0, "rgb(52,52,52)");
        ctx.set_fill_style(&g);
        ctx.fill_rect(0.0, 0.0, w, h);
    });
    let m = basic_mat!({ color: TOWER_TINT, map: tex });
    m.m().look_settled = true;
    m.m().name = "tower_reveal".into();
    m
}

/// The reveal of a lit stairwell window seen across the void (I9): the same
/// light on it as near a walk from the frame's front out to the wall's face,
/// and the frame's dark front where the frame itself would stand
fn reveal_far_mat() -> Mat {
    let tex = crate::placers::kit::canvas_tex_opt(64, 4, false, |ctx, w, h| {
        let g = ctx.create_linear_gradient(0.0, 0.0, w, 0.0);
        g.add_color_stop(0.0, "rgb(34,38,36)");
        g.add_color_stop(0.54, "rgb(34,38,36)");
        g.add_color_stop(0.57, "rgb(190,190,190)");
        g.add_color_stop(0.8, "rgb(124,124,124)");
        g.add_color_stop(1.0, "rgb(52,52,52)");
        ctx.set_fill_style(&g);
        ctx.fill_rect(0.0, 0.0, w, h);
    });
    let m = basic_mat!({ color: TOWER_TINT, map: tex });
    m.m().look_settled = true;
    m.m().name = "tower_reveal_far".into();
    m
}

/// A stairwell window's frame, the faces that look onto its pane, in the
/// room's light (I9)
fn lit_paint(c: u32) -> Mat {
    let m = basic_mat!({ color: in_tower_light(c, FRAME_LIT) });
    m.m().look_settled = true;
    m.m().name = "tower_frame_lit".into();
    m
}

/// The flight's edge and rail inside a lit stairwell window (I9)
fn flight_mat() -> Mat {
    let m = basic_mat!({ color: in_tower_light(0xffffff, FLIGHT_LIT) });
    m.m().look_settled = true;
    m.m().name = "tower_flight".into();
    m
}

/// The stairwell a lit tower window near a walk looks into (I9): its far
/// wall, whitewash over oil paint below a stripe, under the lamp's pool
fn stairwell_mat() -> Mat {
    let tex = crate::placers::kit::canvas_tex_opt(128, 160, false, move |ctx, w, h| {
        let mut r = SplitMix64::new(0x57A_1E5, 0x0B1);
        ctx.set_fill_style("rgb(233,235,230)");
        ctx.fill_rect(0.0, 0.0, w, h);
        ctx.set_fill_style("rgb(150,158,150)");
        ctx.fill_rect(0.0, h * 0.72, w, h * 0.28);
        ctx.set_fill_style("rgb(70,78,72)");
        ctx.fill_rect(0.0, h * 0.72 - 1.5, w, 3.0);
        // the lamp's pool: the wall falls away from it
        ctx.set_global_composite_operation("multiply");
        let g = ctx.create_radial_gradient(w * 0.5, -h * 0.15, 0.0, w * 0.5, -h * 0.15, h * 1.25);
        g.add_color_stop(0.0, "rgb(255,255,255)");
        g.add_color_stop(0.5, "rgb(222,222,222)");
        g.add_color_stop(1.0, "rgb(174,174,174)");
        ctx.set_fill_style(&g);
        ctx.fill_rect(0.0, 0.0, w, h);
        ctx.set_global_composite_operation("source-over");
        for _ in 0..12 {
            let (x, y, rr) = (r.next() * w, r.next() * h, 10.0 + r.next() * 26.0);
            crate::visuals::surfaces::blotch(ctx, w, h, x, y, rr, "rgba(60,66,60,0.10)");
        }
    });
    let m = basic_mat!({ color: TOWER_TINT, map: tex });
    m.m().look_settled = true;
    m.m().name = "tower_stairwell".into();
    m
}

/// A lit stairwell window seen across the void (I9): the window baked into
/// the one quad its room is — the frame's bars and its transom (its front,
/// and the underside behind it as the walks below see it), the flight's edge
/// and rail, the wall — so that at a distance it reads as a window and never
/// as a flat square, and nothing is drawn under a pixel. What the dirty glass
/// takes of the room's light near a walk is painted in, so that the two are
/// one window where they meet
fn stairwell_far_mat() -> Mat {
    let tex = crate::placers::kit::canvas_tex_opt(128, 160, false, |ctx, w, h| {
        let (sx, sy) = (w / TOWER_W, h / TOWER_H);
        let at = |x: f64, y: f64| ((x + TOWER_W / 2.0) * sx, (TOWER_H - y) * sy);
        let g = ctx.create_linear_gradient(0.0, 0.0, 0.0, h);
        g.add_color_stop(0.0, "rgb(250,252,248)");
        g.add_color_stop(1.0, "rgb(228,232,226)");
        ctx.set_fill_style(&g);
        ctx.fill_rect(0.0, 0.0, w, h);
        ctx.set_fill_style("rgb(178,186,178)");
        ctx.fill_rect(0.0, h * 0.72, w, h * 0.28);
        ctx.set_fill_style("rgb(104,112,106)");
        ctx.fill_rect(0.0, h * 0.72 - 1.5, w, 3.0);
        for (k, p) in flight_polys().iter().enumerate() {
            ctx.set_fill_style(if k == 0 { "rgb(86,86,86)" } else { "rgb(58,58,58)" });
            ctx.begin_path();
            for (i, &(x, y)) in p.iter().enumerate() {
                let (x, y) = at(x, y);
                if i == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            ctx.close_path();
            ctx.fill();
        }
        // the glass: its dirt and its milk take near half the room's light
        // (measured against the same window near a walk, from 32 m)
        ctx.set_global_composite_operation("multiply");
        ctx.set_fill_style("rgb(196,196,196)");
        ctx.fill_rect(0.0, 0.0, w, h);
        ctx.set_global_composite_operation("source-over");
        // the frame: its bars round the opening, its transom
        ctx.set_fill_style("rgb(34,38,36)");
        let (fx, fy) = (FW * sx, FW * sy);
        ctx.fill_rect(0.0, 0.0, fx, h);
        ctx.fill_rect(w - fx, 0.0, fx, h);
        ctx.fill_rect(0.0, 0.0, w, fy);
        ctx.fill_rect(0.0, h - fy, w, fy);
        // (the transom's place is a share of the opening from its top)
        let ty = h * TRANSOM;
        ctx.fill_rect(0.0, ty - TW * sy / 2.0, w, TW * sy);
        // and the underside behind its front, in the room's light
        ctx.set_fill_style("rgb(88,94,86)");
        ctx.fill_rect(0.0, ty + TW * sy / 2.0, w, TRANSOM_UNDER * sy);
    });
    let m = basic_mat!({ color: TOWER_TINT, map: tex });
    m.m().look_settled = true;
    m.m().name = "tower_stairwell_far".into();
    m
}

/// The stairwell's glass (I9): the windows' glass with the room's light
/// behind it (its dust glows in it), dirtier and a little milky
fn tower_glass() -> Mat {
    let m = facade_glass();
    {
        let pu = m.r().patch_uniforms.clone();
        let f = &mut pu.borrow_mut().f;
        let c = engine::math::Color::hex(TOWER_TINT);
        f[1] = (c.r * 0.8) as f32;
        f[2] = (c.g * 0.8) as f32;
        f[3] = (c.b * 0.8) as f32;
        f[8] = 1.3;
        f[12] = 0.10;
    }
    m.m().map = Some(crate::visuals::photo::glass_dirt_tex(0.55, 0.45, 0.5));
    m.m().name = "tower_glass".into();
    m
}

/// A frame's paint, worn
fn frame_paint(c: u32) -> Mat {
    let m = phong!({ color: c, specular: 0x161616, shininess: 14 });
    m.m().wear = 1.0;
    // (named for the tests: a window's frame is found by it in the opening)
    m.m().name = "facade_frame".into();
    m
}

/// The windows' glass: one material for all (`Patch::Glass`, as the rooms'
/// windows: Fresnel from 8% square on, the room's light in it, its dirt)
fn facade_glass() -> Mat {
    let m = phong!({ color: 0xffffff, specular: 0x2a2a2a, shininess: 220, transparent: true, depthWrite: false });
    {
        let mut mm = m.m();
        mm.map = Some(crate::visuals::photo::glass_dirt_tex(0.31, 0.17, 0.7));
        mm.patch = Patch::Glass;
        mm.look_settled = true;
        mm.name = "facade_glass".into();
    }
    {
        let pu = m.r().patch_uniforms.clone();
        let f = &mut pu.borrow_mut().f;
        // the well's light in it (dark: what it gives back is the block
        // across the well); behind it a room with no light on
        f[0] = 0.06;
        f[4] = 0.5;
        f[5] = 0.6;
        f[6] = 0.3;
        f[7] = 0.0;
        // its dirt: how much of the map's grey, its colour (linear); not milky
        f[8] = 0.12;
        f[9] = 0.17;
        f[10] = 0.16;
        f[11] = 0.14;
        f[12] = 0.0;
        f[13] = 0.08;
    }
    m
}
