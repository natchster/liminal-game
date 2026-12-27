//! The way in's corridor as built (`docs/design/WAY_IN.md`, *The corridor*;
//! its plan `level::building::CorridorPlan`): the passage behind the Jahamun
//! door on the Building's first floor, of the tunnel's own back-of-house.
//! White glazed tiles to 2.2 m with a dark steel trim, concrete up to a
//! 2.6 m ceiling, the walkway's red paint on the floor, galvanised pipes and
//! a cable tray along the walls that end where the way turns, a bar of the
//! walkway's light a tile (one of them dead, as the tunnel's); the tunnel's
//! own signs (an escape point's plate, a way-out sign over the way into the
//! Building); the steel door shut at its back. Its photographs are the set's
//! (`jahamun::look`), its words the set's signs (`jahamun::signs`), lit by
//! the engine as the floor is. No draw from any stream: the place is the
//! same every run.
//!
//! The passage is drawn as quads in world space with their own UVs (the
//! floor's wear laid along each lane, the tiles' courses level); the
//! plant (the tray, the pipes, the cabinets) and the walls round the two
//! openings are instanced boxes, as the Building's dressing is.
use crate::level::archgen::{GROUND_MASS, SLAB};
use crate::level::building::{BuildingPlan, CORRIDOR_PAD, CorridorPlan, MASS_TOP, VOID_DEPTH};
use crate::prelude::*;
use crate::world::arch::world_uv_material;
use jahamun::look::Textures;

/// The tiles' top over the floor, and the steel angle on it (as the
/// walkway's: `assets/src/jahamun/set.py` `TILE_TOP`)
pub const TILE_TOP: f64 = 2.2;
/// The concrete kerb the tiles stand on at the wall's foot (the set's
/// `CURB_Z`), and how far it stands proud of the tile face
const KERB_H: f64 = 0.25;
const KERB_OUT: f64 = 0.02;
const TRIM_H: f64 = 0.04;
const TRIM_OUT: f64 = 0.025;
/// The tile photograph's repeat (rows about 13 cm, tiles about 30 cm)
const TILE_REPEAT: f64 = 4.2;
/// A walkway bar: 1.2 m, as the tunnel's
const LED_LEN: f64 = 1.2;
/// The floor's photograph as the corridor lays it: the walkway's module
/// (6 m) four times along the lane, 24 m, its width (1.8 m) across the whole
/// passage (2 m)
const FLOOR_ALONG: f64 = 24.0;
/// The concrete's repeat
const CONCRETE_REPEAT: f64 = 2.5;
/// The fronts round the two openings: as a cell's (`CELL_FRONT`)
const FRONT_T: f64 = 0.30;
/// The mouth's doorway onto the Building: wide as a room's off the walks,
/// no taller than the tunnel's door that a sign stands over it
pub const MOUTH_W: f64 = 2.0;
pub const MOUTH_H: f64 = 2.2;
/// The escape point's plate beside the door: as the tunnel's
const PLATE_W: f64 = 0.36;
const PLATE_H: f64 = 0.68;
/// The Korean face the set's signs are set in
const FACE: &str = "'Apple SD Gothic Neo'";

/// A surface gathered as quads in world space
#[derive(Default)]
struct Quads {
    pos: Vec<f32>,
    nor: Vec<f32>,
    uv: Vec<f32>,
    idx: Vec<u32>,
}

impl Quads {
    /// A quad `a b c d` round its face, facing `n` (its winding set to it),
    /// its UVs in the same order
    fn quad(&mut self, v: [Vec3; 4], n: Vec3, uv: [[f64; 2]; 4]) {
        // the face's own normal, from its diagonals (a quad that is not flat
        // in one plane still faces the way its middle does)
        let (d1, d2) = (v[2] - v[0], v[3] - v[1]);
        let g = Vec3::new(d1.y * d2.z - d1.z * d2.y, d1.z * d2.x - d1.x * d2.z, d1.x * d2.y - d1.y * d2.x);
        let (v, uv) =
            if g.x * n.x + g.y * n.y + g.z * n.z < 0.0 { ([v[0], v[3], v[2], v[1]], [uv[0], uv[3], uv[2], uv[1]]) } else { (v, uv) };
        let base = (self.pos.len() / 3) as u32;
        for (k, p) in v.iter().enumerate() {
            self.pos.extend_from_slice(&[p.x as f32, p.y as f32, p.z as f32]);
            self.nor.extend_from_slice(&[n.x as f32, n.y as f32, n.z as f32]);
            self.uv.extend_from_slice(&[uv[k][0] as f32, uv[k][1] as f32]);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn geo(&self) -> Geo {
        let g = Geo::new();
        g.set_position(self.pos.clone()).set_normal(self.nor.clone()).set_uv(self.uv.clone()).set_index(self.idx.clone());
        g.compute_bounding_sphere();
        g
    }
}

/// The passage through a tile as the edges of its polygon, in tile units:
/// each the way it runs (`p` to `q`), and whether it is an opening on a
/// side the way goes out by (`open`) or a wall. A straight tile's is a
/// strip; a corner's an L between the two sides it is open on.
fn passage_edges(sides: [usize; 2]) -> Vec<([f64; 2], [f64; 2], bool)> {
    let w = 0.25;
    let (a, b) = (sides[0], sides[1]);
    let straight = |along_x: bool| {
        if along_x {
            vec![
                ([0.0, w], [1.0, w], false),
                ([1.0, w], [1.0, 1.0 - w], true),
                ([1.0, 1.0 - w], [0.0, 1.0 - w], false),
                ([0.0, 1.0 - w], [0.0, w], true),
            ]
        } else {
            vec![
                ([w, 0.0], [1.0 - w, 0.0], true),
                ([1.0 - w, 0.0], [1.0 - w, 1.0], false),
                ([1.0 - w, 1.0], [w, 1.0], true),
                ([w, 1.0], [w, 0.0], false),
            ]
        }
    };
    let (sx, sz) = match (a, b) {
        (0 | 1, 2 | 3) => (a, b),
        (2 | 3, 0 | 1) => (b, a),
        (0 | 1, 0 | 1) => return straight(true),
        _ => return straight(false),
    };
    // the L open on +x and +z, mirrored to the sides it is open on
    let p: [[f64; 2]; 8] = [[1.0, w], [0.5, w], [0.5, 0.5], [w, 0.5], [w, 1.0], [1.0 - w, 1.0], [1.0 - w, 1.0 - w], [1.0, 1.0 - w]];
    let open = [false, false, false, false, true, false, false, true];
    let m = |u: f64, v: f64| [if sx == 0 { u } else { 1.0 - u }, if sz == 2 { v } else { 1.0 - v }];
    (0..8).map(|k| (m(p[k][0], p[k][1]), m(p[(k + 1) % 8][0], p[(k + 1) % 8][1]), open[k])).collect()
}

/// Instanced parts gathered while building: (geometry, material, matrices)
#[derive(Default)]
struct Parts {
    list: Vec<(Geo, Mat, Vec<Mat4>)>,
}
impl Parts {
    fn put(&mut self, geo: &Geo, mat: &Mat, m: Mat4) {
        match self.list.iter_mut().find(|(g, mm, _)| Geo::ptr_eq(g, geo) && Mat::ptr_eq(mm, mat)) {
            Some((_, _, l)) => l.push(m),
            None => self.list.push((geo.clone(), mat.clone(), vec![m])),
        }
    }
}

/// The corridor's floor: one photograph made of the walkway's (`floor.jpg`,
/// 1.8 m across and 6 m along) - the module four times along the lane, each
/// mirrored against the last, so that its two ends are the photograph's own,
/// which meet, and no lane shows a module twice beside itself. Its
/// wear comes at a stride's rhythm (a lane of it showed as rows), so along
/// the lane it is softened to its tone - the walked middle, the damp edge -
/// and what is small in it is the grain of a real concrete
/// (`assets/textures/floor_concrete_0.jpg`, its detail alone, at another
/// scale) worked in instead; over all that, the dirt of a floor nobody
/// sweeps, laid by a fixed stream: damp patches of a hand's length to a
/// stride, darker where feet never reach, by the walls. Nothing on it comes
/// round in rows (the picture's fault `tiled`: a floor's wear in rows is a
/// floor nobody walked)
fn floor_strip() -> Tex {
    const W: u32 = 512;
    const H: u32 = 6144;
    const QUARTERS: u32 = 4;
    let t = crate::placers::kit::made_tex(W, H, || {
        let c = jahamun::look::read_jpeg("floor.jpg");
        let (sw, sh) = (c.width().max(1.0) as u32, c.height().max(1.0) as u32);
        let px = c.pixels();
        // the concrete's grain: its lightness about its mean, every channel,
        // 2.5 m to the photograph (the floor's own wear is 1.3 m to a step)
        let d = Canvas::from_jpeg(include_bytes!("../../assets/textures/floor_concrete_0.jpg")).expect("floor_concrete_0.jpg decodes");
        let (dw, dh) = (d.width().max(1.0) as u32, d.height().max(1.0) as u32);
        let dp = d.pixels();
        let mut dmean = 0f32;
        for p in dp.as_chunks::<4>().0.iter().step_by(13) {
            dmean += (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0;
        }
        let dmean = dmean / (dp.len() / 4 / 13).max(1) as f32;
        // (each quarter of the strip takes its grain from elsewhere in the
        // photograph, so two quarters of the same module do not match)
        // (periodic across the strip's two ends: four repeats along it, and
        // the fourth quarter's offset is the first's)
        // (the concrete photograph's own border rows and columns, three either
        // way, are left out: a scan's dark edge would come back as a line)
        let grain = |u: f32, v: f32| -> f32 {
            // (the strip's last row is the first row of the next period: the
            // quarter it takes its grain from is the first's)
            let q = (((v * QUARTERS as f32 + 0.5) as u32) % QUARTERS).wrapping_mul(0x9E37_79B9) % 977;
            let (dwf, dhf) = ((dw - 7) as f32, (dh - 7) as f32);
            let x = 3 + ((u * 0.8 + q as f32 / 977.0) * dwf).rem_euclid(dwf) as u32;
            let y = 3 + ((v * QUARTERS as f32 + q as f32 / 613.0) * dhf).rem_euclid(dhf) as u32;
            let p = &dp[((y * dw + x) * 4) as usize..];
            (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.0 - dmean
        };
        // (the photograph softened along the lane, two hand-widths either
        // way, and leaned toward the lane's own profile - the mean of it down
        // its length: the walked middle, the damp edge - so that its stride's
        // rhythm and its blotches go, and its tone across stays)
        const SOFT: usize = 120;
        let mut soft = vec![0f32; (sw * sh * 3) as usize];
        for x in 0..sw as usize {
            let mut sum = [0f32; 3];
            for y in 0..sh as usize {
                let p = &px[(y * sw as usize + x) * 4..][..3];
                for ch in 0..3 {
                    sum[ch] += p[ch] as f32;
                }
                if y >= 2 * SOFT {
                    let q = &px[((y - 2 * SOFT) * sw as usize + x) * 4..][..3];
                    for ch in 0..3 {
                        sum[ch] -= q[ch] as f32;
                    }
                }
                let n = (y + 1).min(2 * SOFT + 1) as f32;
                for ch in 0..3 {
                    soft[(y * sw as usize + x) * 3 + ch] = sum[ch] / n;
                }
            }
        }
        // the lane's profile: the softened photograph's mean down its length
        let prof: Vec<[f32; 3]> = (0..sw as usize)
            .map(|x| {
                let mut m = [0f32; 3];
                for y in (0..sh as usize).step_by(7) {
                    for ch in 0..3 {
                        m[ch] += soft[(y * sw as usize + x) * 3 + ch];
                    }
                }
                m.map(|v| v / ((sh as usize / 7).max(1)) as f32)
            })
            .collect();
        let mut r = SplitMix64::new(0xF100_0001, 48);
        // (broad metres of cloud, some lighter where feet wore the paint, and
        // a few stains a stride long: a floor nobody sweeps is not a floor
        // blotched all over)
        let blobs: Vec<(f32, f32, f32, f32, f32)> = (0..34)
            .map(|k| {
                let (cy, cx, ry, rx, d) = (r.next(), r.next(), r.next(), r.next(), r.next());
                if k < 14 {
                    (cy as f32, 0.2 + cx as f32 * 0.6, (0.08 + ry * 0.14) as f32, (0.3 + rx * 0.35) as f32, ((d - 0.5) * 0.2) as f32)
                } else {
                    (cy as f32, cx as f32, (0.02 + ry * 0.04) as f32, (0.06 + rx * 0.25) as f32, (0.06 + d * 0.14) as f32)
                }
            })
            .collect();
        let mut out = vec![0u8; (W * H * 4) as usize];
        crate::placers::kit::par_rows(&mut out, (W * 4) as usize, |j, row| {
            let y = j as u32;
            let (quarter, yy) = (y / (H / QUARTERS), y % (H / QUARTERS));
            let mirrored = quarter % 2 == 1;
            // (the photograph's own first and last rows are a border of the
            // scan: three either way are left out, so the strip's two ends
            // are the same row of it)
            let sy = 3 + (yy as u64 * (sh as u64 - 7) / (H / QUARTERS) as u64) as u32;
            let v = y as f32 / H as f32;
            for x in 0..W {
                let sx = (x as u64 * sw as u64 / W as u64) as u32;
                let si = ((if mirrored { sh - 4 - (sy - 3) } else { sy }) as usize * sw as usize + sx as usize) * 3;
                let pr = &prof[sx as usize];
                let p = [
                    (soft[si] * 0.35 + pr[0] * 0.65) as u8,
                    (soft[si + 1] * 0.35 + pr[1] * 0.65) as u8,
                    (soft[si + 2] * 0.35 + pr[2] * 0.65) as u8,
                    255,
                ];
                let u = x as f32 / W as f32;
                let mut dark = 0f32;
                for &(cy, cx, ry, rx, d) in &blobs {
                    // (a stain that crosses the strip's end comes round: the
                    // two ends are the same floor)
                    let (dy, dx) = (((v - cy + 0.5).rem_euclid(1.0) - 0.5) / ry, ((u - cx + 0.5).rem_euclid(1.0) - 0.5) / rx);
                    let q = dy * dy + dx * dx;
                    if q < 1.0 {
                        dark += d * (1.0 - q) * (1.0 - q);
                    }
                }
                // (darker by the walls, where the mop never went)
                dark += ((u - 0.5).abs() - 0.4).max(0.0) / 0.1 * 0.22;
                let k = 1.0 - dark.min(0.5);
                let g = grain(u, v) * 0.9;
                for ch in 0..3 {
                    row[x as usize * 4 + ch] = (p[ch] as f32 * k + g).clamp(0.0, 255.0) as u8;
                }
                row[x as usize * 4 + 3] = 255;
            }
        });
        out
    });
    t.t().anisotropy = 16;
    t
}

/// The corridor's wall tiles: the walkway's photograph (`tile.jpg`, 4.2 m
/// of it: ten tiles across, rows 13 cm) dealt again - each ceramic tile
/// shows one of the photograph's own, turned as its place decides, and its
/// glaze a little its own (a kiln's tiles vary by a few parts in a hundred),
/// with cloudiness a metre wide over runs of them, as a wall takes the light
/// of its place. Without it the photograph's tiles came round in rows, every
/// one the same (the picture's fault `tiled`: a wall of one print is a
/// wallpaper)
fn wall_tiles() -> Tex {
    const N: u32 = 2048;
    let t = crate::placers::kit::made_tex(N, N, || {
        let c = jahamun::look::read_jpeg("tile.jpg");
        let (sw, sh) = (c.width().max(1.0) as u32, c.height().max(1.0) as u32);
        let px = c.pixels();
        // (the photograph's grout: columns from 18 px every 205, rows from 153 every 62)
        const GX: i64 = 18;
        const CW: i64 = 205;
        const GY: i64 = 153;
        const CH: i64 = 62;
        // the ceramic tiles the photograph holds whole, that a cell may be
        let (nc, nr) = (((sw as i64 - GX) / CW - 1).max(1), ((sh as i64 - GY) / CH - 1).max(1));
        let mut r = SplitMix64::new(0x7A11_0001, 7);
        let blobs: Vec<(f32, f32, f32, f32, f32)> = (0..48)
            .map(|_| {
                let (cy, cx, ry, rx, d) = (r.next(), r.next(), r.next(), r.next(), r.next());
                (cy as f32, cx as f32, (0.04 + ry * 0.2) as f32, (0.04 + rx * 0.2) as f32, ((d - 0.5) * 0.16) as f32)
            })
            .collect();
        // a cell's own: which tile of the photograph it shows, turned how,
        // where in that tile's glaze it looks (every tile of a batch wears
        // the one print: looked at from elsewhere in the tile, it is another),
        // a slight tilt of its light, and its brightness (a kiln's tiles vary
        // by a few parts in a hundred) - all from the cell's place, so the
        // wall is the same every run, and no two neighbours the same
        const IW: i64 = CW - 4;
        const IH: i64 = CH - 3;
        let cell = |c: i64, row: i64| -> (i64, i64, bool, bool, f32, i64, i64, f32) {
            let mut h = (c as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (row as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
            h ^= h >> 29;
            h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h ^= h >> 32;
            let sc = (c * 7 + row * 3 + (h & 3) as i64).rem_euclid(nc);
            let sr = (row * 5 + c * 2 + ((h >> 2) & 7) as i64).rem_euclid(nr);
            let jx = ((h >> 8) as i64).rem_euclid(IW);
            let jy = ((h >> 16) as i64).rem_euclid(IH);
            let tilt = (((h >> 24) % 5) as f32 - 2.0) * 0.008;
            (sc, sr, h & 8 != 0, h & 16 != 0, 1.0 + ((h >> 5) % 7) as f32 / 100.0 - 0.03, jx, jy, tilt)
        };
        // (a place in a tile's glaze, folded back at its edges: the print
        // goes on from a tile's far side to its near without a seam)
        let fold = |p: i64, n: i64| {
            let m = p.rem_euclid(2 * n);
            if m < n { m } else { 2 * n - 1 - m }
        };
        let mut out = vec![0u8; (N * N * 4) as usize];
        crate::placers::kit::par_rows(&mut out, (N * 4) as usize, |j, row| {
            let y = j as u32;
            let sy = (y as u64 * sh as u64 / N as u64) as i64;
            let (cr, oy) = ((sy - GY).div_euclid(CH), (sy - GY).rem_euclid(CH));
            let v = y as f32 / N as f32;
            for x in 0..N {
                let sx = (x as u64 * sw as u64 / N as u64) as i64;
                let (cc, ox) = ((sx - GX).div_euclid(CW), (sx - GX).rem_euclid(CW));
                let (sc, sr, fh, fv, tint, jx, jy, tilt) = cell(cc, cr);
                // (the column before the first grout: the last whole tile's end)
                let (sc, ox) = if sx < GX { (nc - 1, CW + ox - 1) } else { (sc, ox) };
                // (turned and looked at from elsewhere within the tile's
                // interior: the grout at the cell's top and left edges stays
                // there, or a wall would show doubled grout and none where
                // two tiles met)
                let (ix, iy) = (ox - 3, oy - 3);
                let (ix, iy) = if ix >= 0 && iy >= 0 {
                    let ix = if fh { IW - 1 - ix } else { ix };
                    let iy = if fv { IH - 1 - iy } else { iy };
                    (3 + fold(ix + jx, IW), 3 + fold(iy + jy, IH))
                } else {
                    (ox, oy)
                };
                let (fx, fy) = (ix, iy);
                let i = (((GY + CH * sr + fy) * sw as i64 + GX + CW * sc + fx) * 4) as usize;
                let u = x as f32 / N as f32;
                let mut k = tint * (1.0 + tilt * ((ox - 3) as f32 / IW as f32 - 0.5));
                for &(cy, cx, ry, rx, d) in &blobs {
                    let (dy, dx) = ((v - cy) / ry, (u - cx) / rx);
                    let q = dy * dy + dx * dx;
                    if q < 1.0 {
                        k += d * (1.0 - q) * (1.0 - q);
                    }
                }
                // (the grout a little wider and softer than the photograph's
                // three pixels: a hairline grid, minified, beat against
                // itself into moire on a wall seen along its length)
                let d = ox.min(CW - 1 - ox).min(oy).min(CH - 1 - oy) as f32;
                let g = (1.0 - d / 7.0).clamp(0.0, 1.0) * 0.75;
                for ch in 0..3 {
                    row[x as usize * 4 + ch] = (px[i + ch] as f32 * k * (1.0 - g) + 150.0 * g).clamp(0.0, 255.0) as u8;
                }
                row[x as usize * 4 + 3] = 255;
            }
        });
        out
    });
    t.t().anisotropy = 16;
    t
}

/// How far a run on `wall` (a `DIRS` side) goes on into a corner tile the
/// lane enters from `entry` (a `DIRS` side): from the shared boundary until
/// the wall it is on turns or a face stops it, in tile units (0..1); and
/// whether it was the wall that turned (the way opens past it: a pipe rises
/// there) rather than a face across its end
fn wall_run(sides: [usize; 2], entry: usize, wall: usize) -> (f64, bool) {
    let (sx, sz) = if sides[0] < 2 { (sides[0], sides[1]) } else { (sides[1], sides[0]) };
    // the corner as the L open on +x and +z, mirrored to its sides
    let passage = |u: f64, w: f64| {
        let (u, w) = (if sx == 0 { u } else { 1.0 - u }, if sz == 2 { w } else { 1.0 - w });
        ((0.5..=1.0).contains(&u) && (0.25..=0.75).contains(&w)) || ((0.25..=0.75).contains(&u) && (0.5..=1.0).contains(&w))
    };
    let along_x = entry < 2;
    let (start, step) = if entry == 0 || entry == 2 { (1.0, -0.01) } else { (0.0, 0.01) };
    // the wall's face, a little inside the passage and a little into the wall
    let (inside, outside) = match wall {
        3 | 1 => (0.28, 0.22),
        _ => (0.72, 0.78),
    };
    let at = |k: i32, across: f64| {
        let t = start + step * k as f64;
        if along_x { (t, across) } else { (across, t) }
    };
    let mut run = 0.0;
    let mut turned = false;
    for k in 0..=100 {
        let (ui, wi) = at(k, inside);
        let (uo, wo) = at(k, outside);
        if !passage(ui, wi) {
            break;
        }
        if passage(uo, wo) {
            turned = true;
            break;
        }
        run = (k as f64 + 1.0) * 0.01;
    }
    (run.min(1.0), turned)
}

/// A box at `c` (centre), turned by `yaw`, of size `s`
fn box_at(c: Vec3, yaw: f64, s: Vec3) -> Mat4 {
    Mat4::compose(&c, &Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), yaw), &s)
}

/// An 8-sided tube of radius `r` and length `len` along x, open at its ends
/// (they stand in a wall or an elbow)
fn tube(r: f64, len: f64) -> Geo {
    let mut q = Quads::default();
    for k in 0..8 {
        let (a0, a1) = (k as f64 * PI / 4.0, (k + 1) as f64 * PI / 4.0);
        let p = |x: f64, a: f64| Vec3::new(x, a.dsin() * r, a.dcos() * r);
        let am = (a0 + a1) / 2.0;
        q.quad(
            [p(-len / 2.0, a0), p(len / 2.0, a0), p(len / 2.0, a1), p(-len / 2.0, a1)],
            Vec3::new(0.0, am.dsin(), am.dcos()),
            [[0.0, a0 * r], [len, a0 * r], [len, a1 * r], [0.0, a1 * r]],
        );
    }
    q.geo()
}

/// A plate with words on it, as the set's signs are set (the system's Korean face)
fn words(w: f64, h: f64, ground: &str, ink: &str, text: &str) -> Tex {
    let (ground, ink, text) = (ground.to_string(), ink.to_string(), text.to_string());
    let tex = crate::placers::kit::canvas_tex_opt((w * 500.0) as u32, (h * 500.0) as u32, false, move |ctx, cw, ch| {
        ctx.set_fill_style(&ground);
        ctx.fill_rect(0.0, 0.0, cw, ch);
        ctx.set_fill_style(&ink);
        ctx.set_text_align("center");
        ctx.set_text_baseline("middle");
        ctx.set_font(&format!("bold {}px {FACE}", ch * 0.6));
        ctx.fill_text(&text, cw / 2.0, ch / 2.0);
    });
    {
        let mut t = tex.t();
        t.flip_y = false;
    }
    tex
}

impl Game {
    /// The corridor built on the first floor of a run that came through the
    /// way in (`plan.corridor`): its surfaces, its light, its plant, the two
    /// fronts with the door and the way into the Building. The steel door is
    /// the one the way in left (`core_props::build_way_in_door`).
    pub(crate) fn build_corridor(&mut self, plan: &BuildingPlan) {
        let Some(c) = plan.corridor.clone() else { return };
        let mut tex = Textures::new();
        let (concrete_t, paint_t) = (tex.photo("vault.jpg").tex.clone(), tex.photo("paint.jpg").tex.clone());
        let pipe_paint = tex.photo("paint.jpg").tex.clone();
        // the set's tints (`assets/src/jahamun/set.py` MATS)
        let tint = |m: &Mat, r: f64, g: f64, b: f64| m.m().color = Color::rgb_linear(r, g, b);
        let steel = world_uv_material(Some(paint_t.clone()), [1.0, 1.0], false);
        tint(&steel, 0.34, 0.35, 0.34);
        let galv = world_uv_material(Some(paint_t.clone()), [1.0, 1.0], false);
        tint(&galv, 0.80, 0.81, 0.80);
        // (the fire main: red paint with a sheen, as enamel keeps, and dust in its wear)
        let red = phong!({ map: &pipe_paint, specular: Color::hex(0x3a3630), shininess: 26.0 });
        tint(&red, 0.68, 0.12, 0.09);
        let grey = world_uv_material(Some(paint_t), [1.0, 1.0], false);
        tint(&grey, 0.70, 0.71, 0.70);
        let black = lambert!({ color: 0x141414 });
        // glazed: a tight highlight, as the pool's tile has
        // (the glaze as the set's light leaves it: a shade under the photograph's white)
        let tile =
            phong!({ map: &wall_tiles(), color: Color::rgb_linear(0.74, 0.75, 0.75), specular: Color::hex(0x3a3732), shininess: 90.0 });
        let concrete = lambert!({ map: &concrete_t, color: Color::rgb_linear(1.25, 1.22, 1.16) });
        // (the walkway's paint as the set's light leaves it: its red-brown
        // worn toward the concrete, not the photograph's own saturation)
        let floor = lambert!({ map: &floor_strip(), color: Color::rgb_linear(0.54, 0.66, 0.76) });
        let poured = self.arch_mat(&format!("{}:1", self.building_wall_kind()));
        // the kerb: the walkway's concrete, a shade greyer than the walls above it
        let kerb = lambert!({ map: &tex.photo("vault.jpg").tex.clone(), color: Color::rgb_linear(0.70, 0.70, 0.68) });

        let h = c.h as f64;
        let ceil = h + c.height;
        let sides = c.sides();
        let (mut walls, mut floors, mut ceils) = (Quads::default(), Quads::default(), Quads::default());
        let unit = self.unit_box_geo.clone();
        let mut parts = Parts::default();
        let v = |u: f64, y: f64, w: f64| Vec3::new(u, y, w);
        for (i, &(x, z)) in c.tiles.iter().enumerate() {
            let (x0, z0) = (self.wx(x) - 2.0, self.wz(z) - 2.0);
            let (x1, z1) = (x0 + 4.0, z0 + 4.0);
            let (cx, cz) = (self.wx(x), self.wz(z));
            let to_w = |p: [f64; 2]| [x0 + p[0] * 4.0, z0 + p[1] * 4.0];
            let edges = passage_edges(sides[i]);
            // a point in the passage: the middle of its edges' middles
            let mut inside = [0.0, 0.0];
            for (p, q, _) in &edges {
                inside[0] += (p[0] + q[0]) / 2.0;
                inside[1] += (p[1] + q[1]) / 2.0;
            }
            let inside = to_w([inside[0] / edges.len() as f64, inside[1] / edges.len() as f64]);
            // (a wall that runs on to the tile's +x face stops short where a
            // front stands there, and the front's face finishes the jamb:
            // face on face, two coplanar surfaces fought along it)
            let front_here = (i == 0 || i == c.tiles.len() - 1) && x == CORRIDOR_PAD;
            let clip = |p: [f64; 2]| [if front_here && p[0] == 1.0 { 1.0 - FRONT_T / 4.0 } else { p[0] }, p[1]];
            for (p, q, open) in &edges {
                if *open {
                    continue;
                }
                let (p, q) = (to_w(clip(*p)), to_w(clip(*q)));
                let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
                // the wall's face, toward the passage; its courses level, u
                // along it in the world so they run on from tile to tile
                let (mut nx, mut nz) = (-dz, dx);
                if nx * (inside[0] - p[0]) + nz * (inside[1] - p[1]) < 0.0 {
                    (nx, nz) = (-nx, -nz);
                }
                let l = (nx * nx + nz * nz).sqrt();
                let n = v(nx / l, 0.0, nz / l);
                let along = |a: f64, b: f64| if dx.abs() > dz.abs() { a } else { b };
                let face = |surf: &mut Quads, y0: f64, y1: f64, rep: f64| {
                    surf.quad(
                        [v(p[0], y0, p[1]), v(q[0], y0, q[1]), v(q[0], y1, q[1]), v(p[0], y1, p[1])],
                        n,
                        [
                            [along(p[0], p[1]) / rep, y0 / rep],
                            [along(q[0], q[1]) / rep, y0 / rep],
                            [along(q[0], q[1]) / rep, y1 / rep],
                            [along(p[0], p[1]) / rep, y1 / rep],
                        ],
                    );
                };
                face(&mut walls, h + KERB_H, h + TILE_TOP, TILE_REPEAT);
                face(&mut walls, h + TILE_TOP + TRIM_H, ceil, CONCRETE_REPEAT);
                let len = (dx * dx + dz * dz).sqrt();
                let (mx, mz) = ((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
                // the concrete kerb at the wall's foot, as the tunnel's walls
                // stand on one: the tiles begin at its top, and the floor
                // ends at its face
                parts.put(
                    &unit,
                    &kerb,
                    box_at(
                        v(mx + nx / l * KERB_OUT / 2.0, h + KERB_H / 2.0 - 0.01, mz + nz / l * KERB_OUT / 2.0),
                        (-dz).datan2(dx),
                        Vec3::new(len, KERB_H + 0.02, KERB_OUT),
                    ),
                );
                // the steel angle on the tiles' top, standing proud
                parts.put(
                    &unit,
                    &steel,
                    box_at(
                        v(mx + nx / l * TRIM_OUT / 2.0, h + TILE_TOP + TRIM_H / 2.0, mz + nz / l * TRIM_OUT / 2.0),
                        (-dz).datan2(dx),
                        Vec3::new(len, TRIM_H, TRIM_OUT),
                    ),
                );
            }
            // the floor: the whole tile, the wear laid along the lane. The
            // photograph's width is the passage's (its walked middle, its
            // damp edge at one wall: no wrap, no border of it across the
            // lane, where every repeat of it showed as a line); along the
            // lane it runs on from tile to tile over 12 m (`floor_strip`)
            let along_x = sides[i][0] < 2;
            let (s0, s1) = (sides[i][0], sides[i][1]);
            if s0 / 2 == s1 / 2 {
                let fuv = |s: f64, t: f64| -> [f64; 2] {
                    if along_x { [(t - cz) / 2.0 + 0.5, s / FLOOR_ALONG] } else { [(s - cx) / 2.0 + 0.5, t / FLOOR_ALONG] }
                };
                floors.quad(
                    [v(x0, h + 0.002, z0), v(x1, h + 0.002, z0), v(x1, h + 0.002, z1), v(x0, h + 0.002, z1)],
                    Vec3::new(0.0, 1.0, 0.0),
                    [fuv(x0, z0), fuv(x1, z0), fuv(x1, z1), fuv(x0, z1)],
                );
            } else {
                // a corner: two quads mitered on the diagonal from the outer
                // corner to the inner one, each with its lane's wear (the
                // walked middle bends there, as feet do), meeting on the line
                let (sx, sz) = (s0.min(s1), s0.max(s1));
                let m = |u: f64, w: f64| [if sx == 0 { u } else { 1.0 - u }, if sz == 2 { w } else { 1.0 - w }];
                let w_of = |p: [f64; 2]| v(x0 + p[0] * 4.0, h + 0.002, z0 + p[1] * 4.0);
                // the lane along x: its wear across z; the lane along z: across x
                let uv_x = |p: [f64; 2]| [(x0 + p[1] * 4.0 - (cz - 1.0)) / 2.0, (x0 + p[0] * 4.0) / FLOOR_ALONG];
                let uv_z = |p: [f64; 2]| [(x0 + p[0] * 4.0 - (cx - 1.0)) / 2.0, (x0 + p[1] * 4.0) / FLOOR_ALONG];
                let a = [m(0.25, 0.25), m(1.0, 0.25), m(1.0, 0.75), m(0.75, 0.75)];
                let b = [m(0.25, 0.25), m(0.75, 0.75), m(0.75, 1.0), m(0.25, 1.0)];
                floors.quad(
                    [w_of(a[0]), w_of(a[1]), w_of(a[2]), w_of(a[3])],
                    Vec3::new(0.0, 1.0, 0.0),
                    [uv_x(a[0]), uv_x(a[1]), uv_x(a[2]), uv_x(a[3])],
                );
                floors.quad(
                    [w_of(b[0]), w_of(b[1]), w_of(b[2]), w_of(b[3])],
                    Vec3::new(0.0, 1.0, 0.0),
                    [uv_z(b[0]), uv_z(b[1]), uv_z(b[2]), uv_z(b[3])],
                );
            }
            // the ceiling, concrete, with its slab over it; the building over and under
            let cuv = |a: f64, b: f64| [a / CONCRETE_REPEAT, b / CONCRETE_REPEAT];
            ceils.quad(
                [v(x0, ceil, z0), v(x0, ceil, z1), v(x1, ceil, z1), v(x1, ceil, z0)],
                Vec3::new(0.0, -1.0, 0.0),
                [cuv(x0, z0), cuv(x0, z1), cuv(x1, z1), cuv(x1, z0)],
            );
            parts.put(&unit, &concrete, box_at(v(cx, ceil + 0.2, cz), 0.0, Vec3::new(4.0, 0.4, 4.0)));
            let over = (MASS_TOP as f64 - ceil - 0.4).max(0.0);
            parts.put(&unit, &poured, box_at(v(cx, ceil + 0.4 + over / 2.0, cz), 0.0, Vec3::new(4.0, over, 4.0)));
            let under = h - SLAB - VOID_DEPTH as f64;
            parts.put(&unit, &poured, box_at(v(cx, VOID_DEPTH as f64 + under / 2.0, cz), 0.0, Vec3::new(4.0, under, 4.0)));
            // the front on the Building's side, where the tile's +x face looks out:
            // the door's opening in the first tile, the mouth's in the last
            if x == CORRIDOR_PAD && self.ground_or_mass(x + 1, z).kind != GROUND_MASS {
                let fx = x1 - FRONT_T / 2.0;
                let top = MASS_TOP as f64;
                let opening = if i == 0 {
                    Some((crate::core_props::doors::EXIT_OPEN_W, crate::core_props::doors::EXIT_OPEN_H))
                } else if i == c.tiles.len() - 1 {
                    Some((MOUTH_W, MOUTH_H))
                } else {
                    None
                };
                match opening {
                    None => parts.put(&unit, &poured, box_at(v(fx, (h + top) / 2.0, cz), 0.0, Vec3::new(FRONT_T, top - h, 4.0))),
                    Some((w, hd)) => {
                        let seg = (4.0 - w) / 2.0;
                        for s in [-1.0, 1.0] {
                            parts.put(
                                &unit,
                                &poured,
                                box_at(v(fx, (h + top) / 2.0, cz + s * (w / 2.0 + seg / 2.0)), 0.0, Vec3::new(FRONT_T, top - h, seg)),
                            );
                            // (the kerb runs on along the front, to the opening's jamb)
                            parts.put(
                                &unit,
                                &kerb,
                                box_at(
                                    v(x1 - FRONT_T - KERB_OUT / 2.0, h + KERB_H / 2.0 - 0.01, cz + s * (w / 2.0 + seg / 2.0)),
                                    0.0,
                                    Vec3::new(KERB_OUT, KERB_H + 0.02, seg),
                                ),
                            );
                        }
                        parts.put(&unit, &poured, box_at(v(fx, (h + hd + top) / 2.0, cz), 0.0, Vec3::new(FRONT_T, top - h - hd, w)));
                    }
                }
            }
        }
        self.world.add(&mesh(walls.geo(), &tile));
        self.world.add(&mesh(floors.geo(), &floor));
        self.world.add(&mesh(ceils.geo(), &concrete));
        for (geo, mat, list) in parts.list {
            self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
        }
        self.corridor_light(&c, ceil, &sides);
        self.corridor_plant(&c, h, ceil, &sides, &steel, &galv, &red, &grey, &black);
        self.corridor_signs(&c, h);
        // the door the way in came through, shut: in the first tile's front,
        // its face to the platform as it was (W14), and its back to the passage
        let (ex, ez) = c.entry();
        self.build_way_in_door(&crate::base::records::WallSpot {
            pos: Vec3::new(self.wx(ex) + 2.0 + 0.06, h, self.wz(ez)),
            normal: Vec3::new(1.0, 0.0, 0.0),
            yaw: PI / 2.0,
        });
    }

    /// The bars of the walkway's light: one over each straight tile's
    /// middle, along the lane; the seventh dead. Panels, as the Building's
    /// lamps are (the pooled lights and the light map know them), that do
    /// not stutter (an LED bar holds its light)
    fn corridor_light(&mut self, c: &CorridorPlan, ceil: f64, sides: &[[usize; 2]]) {
        // a bar over each half of a straight tile: one every 2 m, as the walkway's
        let bars: Vec<(usize, bool, f64)> = sides
            .iter()
            .enumerate()
            .filter(|(_, s)| s[0] / 2 == s[1] / 2)
            .flat_map(|(i, s)| [(i, s[0] < 2, -1.0), (i, s[0] < 2, 1.0)])
            .collect();
        let at = |g: &Game, i: usize, along_x: bool, s: f64, y: f64| {
            let (x, z) = c.tiles[i];
            let (cx, cz) = (g.wx(x), g.wz(z));
            Mat4::compose(
                &Vec3::new(cx + if along_x { s } else { 0.0 }, y, cz + if along_x { 0.0 } else { s }),
                &Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), if along_x { 0.0 } else { PI / 2.0 }),
                &Vec3::new(1.0, 1.0, 1.0),
            )
        };
        let housing: Vec<Mat4> = bars.iter().map(|&(i, ax, s)| at(self, i, ax, s, ceil - 0.015)).collect();
        self.add_instanced(&box_geo!(LED_LEN + 0.04, 0.025, 0.1), &lambert!({ color: 0x55574f }), &housing, &|m: &Mat4| *m);
        let glass = instanced_mesh(box_geo!(LED_LEN, 0.035, 0.07), basic_mat!({ color: 0xfff1d0 }), bars.len());
        for (k, &(i, ax, s)) in bars.iter().enumerate() {
            glass.set_matrix_at(k, &at(self, i, ax, s, ceil - 0.045));
            glass.set_color_at(k, &Color::white());
        }
        self.world.add(&glass);
        self.lamp_meshes.push(glass);
        let mesh = self.lamp_meshes.len() - 1;
        for (k, &(i, ax, s)) in bars.iter().enumerate() {
            let (x, z) = c.tiles[i];
            let mut r = SplitMix64::new(0xC011_0D0A, k as u64);
            self.panels.push(crate::base::records::Panel {
                wx: self.wx(x) + if ax { s } else { 0.0 },
                wz: self.wz(z) + if ax { 0.0 } else { s },
                y: ceil - 0.05,
                bright: if k == 6 { 0.0 } else { 1.0 },
                // the seventh bar: dead, dark, as the tunnel's was
                switched_off: k == 6,
                dead: k == 6,
                steady: true,
                seed: r.next() * 100.0,
                lfo_freq: 0.15 + r.next() * 0.25,
                lfo_phase: r.next() * PI * 2.0,
                h_boost: 1.0,
                kind: crate::base::records::Lamp::Tube,
                mesh,
                inst: k,
                ..Default::default()
            });
        }
    }

    /// What the tunnel's plant carries along the walls: a cable tray with
    /// its cables over the tiles on one wall of each straight run, two
    /// galvanised pipes on brackets on the other, each ending where the way
    /// turns (a run is only what a corridor carries); a hydrant cabinet in
    /// the first lane, red, a red lamp over it as the tunnel's; a
    /// switchboard mid-way with its name on it; an emergency light by the
    /// door, its charge lamp green.
    fn corridor_plant(
        &mut self,
        c: &CorridorPlan,
        h: f64,
        ceil: f64,
        sides: &[[usize; 2]],
        steel: &Mat,
        galv: &Mat,
        red: &Mat,
        grey: &Mat,
        black: &Mat,
    ) {
        let unit = self.unit_box_geo.clone();
        // (the two pipes' tubes, made once: a part is shared by its geometry)
        let (t_conduit, t_main) = (tube(0.04, 4.0), tube(0.06, 4.0));
        let mut parts = Parts::default();
        for (i, &(x, z)) in c.tiles.iter().enumerate() {
            let (s0, s1) = (sides[i][0], sides[i][1]);
            if s0 / 2 != s1 / 2 {
                continue;
            }
            let along_x = s0 < 2;
            let (cx, cz) = (self.wx(x), self.wz(z));
            let yaw = if along_x { 0.0 } else { PI / 2.0 };
            // (across the lane: the walls a metre from its middle; `side` the
            // wall the thing is on, -1 or 1; `off` out of it into the passage;
            // `s` along the lane)
            let across = |side: f64, off: f64, s: f64, y: f64| {
                Vec3::new(cx + if along_x { s } else { side * (1.0 - off) }, h + y, cz + if along_x { side * (1.0 - off) } else { s })
            };
            // a run ends where the way turns: past a straight tile's end, into
            // the corner tile, until the wall it is on turns or opens (a
            // quarter of a tile at most: the corner's walls stand there)
            // (the tray's wall and the pipes': `DIRS` sides of a straight tile)
            let (d, ws, wp) = if along_x { (0usize, 3usize, 2usize) } else { (2usize, 1usize, 0usize) };
            // a run goes on into a corner as far as the wall it is on does,
            // and ends against the face that stops it; a pipe whose wall
            // turns there (the way opens past it) turns up into the ceiling
            let mut elbows: Vec<(f64, f64, f64)> = vec![];
            let end = |k: usize, elbows: &mut Vec<(f64, f64, f64)>| -> (f64, f64) {
                let j = if k == 0 { i.checked_sub(1) } else { c.tiles.get(i + 1).map(|_| i + 1) };
                let Some(j) = j else { return (0.0, 0.0) };
                let (a, b) = (sides[j][0], sides[j][1]);
                if a / 2 == b / 2 {
                    return (0.0, 0.0);
                }
                // (the lane is open that way, or the run would not meet it)
                if !sides[i].contains(&if k == 0 { d ^ 1 } else { d }) {
                    return (0.0, 0.0);
                }
                // (the corner's side toward this tile, and this tile's toward
                // the corner: where the run enters it, and which way it lies)
                let entry = if k == 0 { b } else { a };
                let (rp, turned) = wall_run(sides[j], entry, wp);
                let rt = wall_run(sides[j], entry, ws).0;
                if turned {
                    let dside = sides[i][k];
                    let sign = if dside == 0 || dside == 2 { 1.0 } else { -1.0 };
                    elbows.push((sign * (2.0 + rp * 4.0), dside as f64, j as f64));
                }
                (rp * 4.0, rt * 4.0)
            };
            let (ep0, et0) = end(0, &mut elbows);
            let (ep1, et1) = end(1, &mut elbows);
            let run_m = |e0: f64, e1: f64, side: f64, off: f64, y: f64, sz: Vec3| {
                let len = 4.0 + e0 + e1;
                box_at(across(side, off, (e1 - e0) / 2.0, y), yaw, Vec3::new(sz.x, sz.y, sz.z * len / 4.0))
            };
            // a cable tray on the right-hand wall as you walk in (the walkway's
            // pipes ran over the tiles): its bottom and two rails, its cables
            let tray_y = TILE_TOP + TRIM_H + 0.16;
            parts.put(&unit, galv, run_m(et0, et1, -1.0, 0.17, tray_y, Vec3::new(4.0, 0.012, 0.30)));
            for o in [0.03, 0.31] {
                parts.put(&unit, galv, run_m(et0, et1, -1.0, o, tray_y + 0.04, Vec3::new(4.0, 0.08, 0.012)));
            }
            for o in [0.10, 0.17, 0.24] {
                parts.put(&unit, black, run_m(et0, et1, -1.0, o, tray_y + 0.035, Vec3::new(4.0, 0.035, 0.03)));
            }
            // its arms from the wall, every 2 m, under it
            for s in [-1.0, 1.0] {
                parts.put(&unit, steel, box_at(across(-1.0, 0.1, s, tray_y - 0.025), yaw, Vec3::new(0.03, 0.04, 0.2)));
            }
            // two pipes on the other wall, a fire main banded red under a
            // conduit, on arms of their own every 2 m
            for (r, dy, mat, geo) in [(0.04, TILE_TOP + TRIM_H + 0.08, galv, &t_conduit), (0.06, TILE_TOP + TRIM_H + 0.22, red, &t_main)] {
                parts.put(geo, mat, run_m(ep0, ep1, 1.0, r + 0.08, dy, Vec3::new(1.0, 1.0, 1.0)));
            }
            for s in [-1.0, 1.0] {
                for (r, dy) in [(0.04, TILE_TOP + TRIM_H + 0.08), (0.06, TILE_TOP + TRIM_H + 0.22)] {
                    parts.put(&unit, steel, box_at(across(1.0, (r + 0.08) / 2.0, s, dy - r - 0.015), yaw, Vec3::new(0.03, 0.03, r + 0.08)));
                }
            }
            // where the pipes' wall turned, each pipe rises into the ceiling
            for &(s, _, _) in &elbows {
                for (r, dy, geo) in [(0.04, TILE_TOP + TRIM_H + 0.08, &t_conduit), (0.06, TILE_TOP + TRIM_H + 0.22, &t_main)] {
                    let base = across(1.0, r + 0.08, s, 0.0);
                    let top = ceil - dy;
                    parts.put(
                        geo,
                        if r < 0.05 { galv } else { red },
                        Mat4::compose(
                            &Vec3::new(base.x, h + dy + top / 2.0, base.z),
                            &Quat::from_axis_angle(&Vec3::new(0.0, 0.0, 1.0), PI / 2.0),
                            &Vec3::new(top / 4.0 + 0.02, 1.0, 1.0),
                        ),
                    );
                }
            }
        }
        for (geo, mat, list) in parts.list {
            self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
        }
        // the hydrant cabinet in the first lane, by the door: against the
        // pipes' wall (the fire main runs over it), red, its pane dark, a
        // red lamp over it as the tunnel's, with its glow
        let (hx, hz) = c.tiles[2];
        let hc = Vec3::new(self.wx(hx) + 0.6, h, self.wz(hz) + 1.0);
        let cabinet = mesh(box_geo!(0.9, 1.1, 0.24), red.clone());
        cabinet.position().set(hc.x, hc.y + 1.1, hc.z - 0.12);
        self.world.add(&cabinet);
        // (its door a slab proud of the body, with the glazed pane set in it, a
        // lever at its edge and two hinges at the other: a cabinet is made)
        let door_mat = lambert!({ color: Color::rgb_linear(0.50, 0.09, 0.07) });
        let door = mesh(box_geo!(0.86, 1.06, 0.02), door_mat);
        door.position().set(hc.x, hc.y + 1.1, hc.z - 0.25);
        self.world.add(&door);
        let pane = mesh(box_geo!(0.7, 0.8, 0.02), black.clone());
        pane.position().set(hc.x, hc.y + 1.12, hc.z - 0.258);
        self.world.add(&pane);
        let frame = mesh(box_geo!(0.74, 0.84, 0.006), steel.clone());
        frame.position().set(hc.x, hc.y + 1.12, hc.z - 0.259);
        self.world.add(&frame);
        let lever = mesh(box_geo!(0.03, 0.14, 0.04), steel.clone());
        lever.position().set(hc.x + 0.38, hc.y + 1.05, hc.z - 0.27);
        self.world.add(&lever);
        for dy in [0.75, 1.45] {
            let hinge = mesh(box_geo!(0.03, 0.09, 0.03), steel.clone());
            hinge.position().set(hc.x - 0.41, hc.y + dy, hc.z - 0.262);
            self.world.add(&hinge);
        }
        let lamp = mesh(box_geo!(0.12, 0.08, 0.06), basic_mat!({ color: 0xff1a10 }));
        lamp.position().set(hc.x, hc.y + 1.73, hc.z - 0.03);
        self.world.add(&lamp);
        let gm = sprite_mat!({ map: &jahamun::look::glow_texture(), blending: AdditiveBlending, depthWrite: false, transparent: true });
        gm.m().color = Color::rgb_linear(1.0, 0.12, 0.08);
        let glow = sprite(&gm);
        glow.set_scale(0.35, 0.35, 0.35);
        glow.position().set(hc.x, hc.y + 1.73, hc.z - 0.08);
        self.world.add(&glow);
        // the switchboard mid-way: against the right-hand wall of its lane
        let (bx, bz) = c.tiles[20];
        let bc = Vec3::new(self.wx(bx) - 0.8, h, self.wz(bz) + 1.0);
        let board = mesh(box_geo!(0.8, 1.7, 0.28), grey.clone());
        board.position().set(bc.x, bc.y + 0.95, bc.z - 0.14);
        self.world.add(&board);
        // an emergency light by the door, on the left-hand wall over the trim
        let (ex, ez) = c.tiles[1];
        let ec = Vec3::new(self.wx(ex), h, self.wz(ez) - 1.0);
        let light = mesh(box_geo!(0.3, 0.12, 0.1), grey.clone());
        light.position().set(ec.x, ec.y + TILE_TOP + TRIM_H + 0.08, ec.z + 0.05);
        self.world.add(&light);
        let charge = mesh(plane_geo!(0.02, 0.02), basic_mat!({ color: 0x30ff70 }));
        charge.position().set(ec.x + 0.12, ec.y + TILE_TOP + TRIM_H + 0.08, ec.z + 0.102);
        self.world.add(&charge);
        // what each is, in the plant's own words
        let m = mesh(plane_geo!(0.5, 0.14), lambert!({ map: &words(0.5, 0.14, "#f4f6f2", "#b3120c", "소화전") }));
        m.rotation().y = PI;
        m.position().set(hc.x, hc.y + 1.76, hc.z - 0.1215);
        self.world.add(&m);
        let m = mesh(plane_geo!(0.5, 0.14), lambert!({ map: &words(0.5, 0.14, "#d9d9d4", "#1c1c1b", "수배전반") }));
        m.rotation().y = PI;
        m.position().set(bc.x, bc.y + 1.55, bc.z - 0.282);
        self.world.add(&m);
        let m = mesh(plane_geo!(0.22, 0.07), lambert!({ map: &words(0.22, 0.07, "#e6e6e0", "#1c1c1b", "비상등") }));
        m.position().set(ec.x, ec.y + TILE_TOP + TRIM_H - 0.045, ec.z + 0.002);
        self.world.add(&m);
    }

    /// The tunnel's own signs: the escape point's plate beside the door,
    /// numbering it as the tunnel's did and giving the way out in the two
    /// numbers she wrote (611 m, 590 m); and over the way into the Building,
    /// the green way-out sign, a figure running to a doorway.
    fn corridor_signs(&mut self, c: &CorridorPlan, h: f64) {
        let (ex, ez) = c.tiles[0];
        let plate = mesh(plane_geo!(PLATE_W, PLATE_H), lambert!({ map: &jahamun::signs::info_plate(2, 611, 590) }));
        plate.position().set(self.wx(ex) + 0.75, h + 1.45, self.wz(ez) - 1.0 + 0.012);
        self.world.add(&plate);
        let (mx, mz) = c.mouth();
        let sign = mesh(plane_geo!(0.26, 0.26), basic_mat!({ map: &jahamun::signs::exit_sign() }));
        sign.rotation().y = -PI / 2.0;
        sign.position().set(self.wx(mx) + 2.0 - FRONT_T - 0.012, h + MOUTH_H + 0.24, self.wz(mz));
        self.world.add(&sign);
        // (its housing on the lintel, and the light it throws: a glow, as
        // the tunnel's signs have)
        let housing = mesh(box_geo!(0.03, 0.28, 0.28), lambert!({ color: 0x2a2d2a }));
        housing.position().set(self.wx(mx) + 2.0 - FRONT_T + 0.003, h + MOUTH_H + 0.24, self.wz(mz));
        self.world.add(&housing);
        let gm = sprite_mat!({ map: &jahamun::look::glow_texture(), blending: AdditiveBlending, depthWrite: false, transparent: true });
        gm.m().color = Color::rgb_linear(0.12, 0.9, 0.4);
        gm.m().opacity = 0.35;
        let glow = sprite(&gm);
        glow.set_scale(0.9, 0.9, 0.9);
        glow.position().set(self.wx(mx) + 2.0 - FRONT_T - 0.06, h + MOUTH_H + 0.24, self.wz(mz));
        self.world.add(&glow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A texture's pixels as (width, height, luma in levels of 255)
    fn luma(t: &Tex) -> (usize, usize, Vec<f64>) {
        let img = t.image();
        let img = img.borrow();
        assert_eq!(img.data.len(), (img.width * img.height * 4) as usize, "a composed texture has its pixels");
        let l = img.data.as_chunks::<4>().0.iter().map(|p| 0.2126 * p[0] as f64 + 0.7152 * p[1] as f64 + 0.0722 * p[2] as f64).collect();
        (img.width as usize, img.height as usize, l)
    }

    #[test]
    fn the_floor_strip_meets_itself_at_its_ends() {
        let (w, h, l) = luma(&floor_strip());
        assert_eq!((w, h), (512, 6144));
        let row = |y: usize| l[y * w..y * w + w].iter().sum::<f64>() / w as f64;
        // (the strip's two rows of the photograph three apart, the grain a
        // hair off in its phase: under two levels, where a line begins to
        // show at four; the carpet's pressed seam was ten)
        let grain = (0..64).map(|y| (row(y) - row(y + 1)).abs()).sum::<f64>() / 64.0;
        let ends = (row(0) - row(h - 1)).abs();
        assert!(ends < 2.0, "the strip's ends sit {ends:.2} levels apart, its rows {grain:.2}");
    }

    #[test]
    fn the_wall_tiles_are_dealt_again() {
        // (the photograph's grid: cells from 18 px every 205, rows from 153 every 62)
        let (w, h, l) = luma(&wall_tiles());
        assert_eq!((w, h), (2048, 2048));
        let (gx, cw, gy, ch) = (18usize, 205usize, 153usize, 62usize);
        let (cols, rows) = (9usize, 30usize);
        // (a cell's glaze, inside the grout's softened ramp: 8 px in)
        let cell = |c: usize, r: usize, x: usize, y: usize| l[(gy + ch * r + 8 + y) * w + gx + cw * c + 8 + x];
        // the mean cell, and how much of it every cell shares (the photograph's
        // print: 1.5% of a tile's range, a grid of the same glaze)
        let (iw, ih) = (cw - 16, ch - 16);
        let mut mean = vec![0.0; iw * ih];
        for r in 0..rows {
            for c in 0..cols {
                for y in 0..ih {
                    for x in 0..iw {
                        mean[y * iw + x] += cell(c, r, x, y) / (cols * rows) as f64;
                    }
                }
            }
        }
        let m = mean.iter().sum::<f64>() / mean.len() as f64;
        let shared = (mean.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / mean.len() as f64).sqrt();
        let own = (0..rows * cols)
            .map(|k| {
                let (c, r) = (k % cols, k / cols);
                let mut s = 0.0;
                let mut s2 = 0.0;
                for y in 0..ih {
                    for x in 0..iw {
                        let v = cell(c, r, x, y);
                        s += v;
                        s2 += v * v;
                    }
                }
                let n = (iw * ih) as f64;
                (s2 / n - (s / n) * (s / n)).sqrt()
            })
            .fold(0.0f64, f64::max);
        assert!(shared < own * 0.12, "the tiles share a print of {shared:.2} levels off a tile's own {own:.2}");
        // (and the grout is where it was: every cell's first column darker
        // than its middle)
        for r in 0..rows {
            for c in 0..cols {
                let edge = (8..ch - 8).map(|y| l[(gy + ch * r + y) * w + gx + cw * c]).sum::<f64>() / (ch - 16) as f64;
                let mid = (8..ch - 8).map(|y| l[(gy + ch * r + y) * w + gx + cw * c + cw / 2]).sum::<f64>() / (ch - 16) as f64;
                assert!(edge < mid, "the grout at cell ({c}, {r}) is gone: {edge:.0} vs {mid:.0}");
            }
        }
    }

    #[test]
    fn a_run_ends_where_its_wall_turns_or_a_face_stops_it() {
        // the corner open on +x and +z, the lane entering from +x: the pipes'
        // wall (+z) turns after a quarter of the tile, the tray's (-z) runs on
        // to the face at its middle
        assert_eq!(wall_run([0, 2], 0, 2), (0.25, true));
        // (the last centimetre into the face, that the end may stand in it)
        assert_eq!(wall_run([0, 2], 0, 3), (0.51, false));
        // the corner open on -x and +z, entered from -x: the same walls, the
        // same distances
        assert_eq!(wall_run([1, 2], 1, 2), (0.25, true));
        assert_eq!(wall_run([1, 2], 1, 3), (0.51, false));
        // a lane along z into the same corner, entered from +z: its -x wall
        // (1) runs on to the inner corner's face at the middle; its +x wall
        // (0) turns after a quarter, where the +x strip opens
        assert_eq!(wall_run([0, 2], 2, 1), (0.51, false));
        assert_eq!(wall_run([0, 2], 2, 0), (0.25, true));
    }
}
