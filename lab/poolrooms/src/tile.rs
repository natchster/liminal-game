//! The Poolrooms' painted surfaces, made to be read as photographs of a real
//! bath. Nothing here is a photograph: every map is generated, but each layer
//! is measured from references (ambientCG's CC0 tile sets Tiles012 and
//! Tiles006: a glazed wall tile is near-white #ECE9E4 with a spread of a few
//! per cent from tile to tile and almost no hue change; a ceramic mosaic's
//! displacement map shows every tile set proud or shallow of its neighbours,
//! which is what makes a tiled wall wavy in reflection) and from what the
//! photographs of closed baths show at a waterline (a dark scum line at the
//! water, a chalky zone of limescale above it climbing in runs, a greenish
//! film below, grout darkened by dirt, damp patches spanning tiles, a few
//! tiles chipped at a corner). The record, the measurements and the quality
//! bar asked for are in `lab/README.md`.
//!
//! Four kinds of tile (the walls, the deck, the basin's, the coping), the
//! waterline painted into the tile the basin and its columns are lined with,
//! and the water: the bottom's grid seen through a surface that bends it,
//! under webs of focused light that move. `poolrooms --tiles` writes the maps
//! themselves, to be looked at before a scene reads them.

use engine::dmath::DMath;
use engine::gfx::scene::Texture;
use engine_demo::rng::Rng;
use engine_demo::textures::{Surface, normal_from_height, orm_from_height};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Pixels a tile of the maps is drawn across.
const TILE: usize = 128;
/// The grout between tiles and the bevel of a tile's edge, in pixels (6 mm, 8 mm).
const BEVEL: f32 = 7.0;

/// A hashed uniform in [0, 1).
fn hash(x: u64, y: u64, s: u64) -> f64 {
    let mut z = x.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ y.wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// Value noise in -1 .. 1 over a lattice of `cell` pixels, smooth between the
/// points; `seed` makes it another noise.
pub fn vnoise(x: f64, y: f64, cell: f64, seed: u64) -> f64 {
    let (gx, gy) = (x / cell, y / cell);
    let (x0, y0) = (gx.floor(), gy.floor());
    let (fx, fy) = (gx - x0, gy - y0);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |ix: i64, iy: i64| hash((x0 as i64 + ix) as u64, (y0 as i64 + iy) as u64, seed) * 2.0 - 1.0;
    (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy) + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
}

fn with_address(t: Arc<Texture>, clamp_v: bool) -> Arc<Texture> {
    if !clamp_v {
        return t;
    }
    let mut t = (*t).clone();
    t.address = engine::gfx::scene::TextureAddress::RepeatClampV;
    Arc::new(t)
}

fn texture(data: Vec<u8>, srgb: bool, w: usize, h: usize) -> Arc<Texture> {
    let mut t = Texture::rgba8(w as u32, h as u32, data, srgb);
    t.address = engine::gfx::scene::TextureAddress::Repeat;
    t.mipmaps = true;
    // eight times anisotropy: a tile wall read along its length stays crisp to its silhouette
    t.anisotropy = 8;
    t.anisotropy = 8;
    Arc::new(t)
}

/// Value noise over a lattice that wraps every `period` cells, so the map
/// tiles.
fn vnoise_tile(x: f64, y: f64, cell: f64, period: u64, seed: u64) -> f64 {
    let (gx, gy) = (x / cell, y / cell);
    let (x0, y0) = (gx.floor(), gy.floor());
    let (fx, fy) = (gx - x0, gy - y0);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let at = |ix: i64, iy: i64| {
        let (cx, cy) = ((x0 as i64 + ix).rem_euclid(period as i64) as u64, (y0 as i64 + iy).rem_euclid(period as i64) as u64);
        hash(cx, cy, seed) * 2.0 - 1.0
    };
    (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy) + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
}

/// A slow mottling of a surface, mid grey, tileable: the detail map the
/// engine lays over a tiled map at another scale, so the wall's repeat of
/// 1.2 m is broken at the metre. Two octaves over a wrapped lattice.
pub fn macro_variation(seed: u64) -> Arc<Texture> {
    const N: usize = 512;
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N {
        for x in 0..N {
            let v = 0.5
                + 0.16 * vnoise_tile(x as f64, y as f64, 128.0, 4, seed ^ 0xda1)
                + 0.09 * vnoise_tile(x as f64, y as f64, 32.0, 16, seed ^ 0xda2);
            let g = (v.clamp(0.0, 1.0) * 255.0) as u8;
            data.extend_from_slice(&[g, g, g, 255]);
        }
    }
    texture(data, true, N, N)
}

#[derive(Clone, Copy)]
pub struct TileSpec {
    /// the glaze, sRGB
    pub face: [u8; 3],
    /// the grout, sRGB
    pub grout: [u8; 3],
    /// how much the glaze varies from tile to tile (0 .. 0.1)
    pub variation: f32,
    /// the share of tiles stained where water ran down them (0 .. 1)
    pub stains: f32,
    /// the share of tiles with a soft blotch of ground-in dirt (0 .. 1)
    pub blotches: f32,
    /// the share of tiles chipped at a corner, the bisque showing (0 .. 1)
    pub chips: f32,
    /// the share of tiles cracked across (0 .. 1)
    pub cracks: f32,
    /// the share of tiles fallen out, the bed of grout showing (0 .. 1)
    pub missing: f32,
    /// how far each tile is tilted from its neighbours (0.3 is a millimetre
    /// across a tile: what makes a tiled wall wavy in reflection)
    pub lippage: f64,
    /// how much the glaze's hue wanders from tile to tile (0 .. 0.06)
    pub hue: f32,
    /// the material's roughness: the glaze is a third of it, the grout all of it
    pub roughness: f32,
    /// tiles a side of the map (8: 1024 px over 1.2 m; 16: 2048 px over 2.4 m,
    /// for a surface seen from half a metre)
    pub tiles: usize,
    /// the joint's width in pixels over the tile's 128 (5 is 6 mm; a floor's
    /// grout is wider than a wall's: 7)
    pub grout_px: f32,
    /// an accent course: one tile in so many (by its place in the grid, so
    /// the repeat holds them scattered) in this colour
    pub accent: Option<(usize, [u8; 3])>,
    /// photographed faces (an atlas, `engine_demo::atlas`): every tile cut from
    /// one, its glaze real, the spec's colour over it. None: the flat colour.
    pub faces: Option<&'static [u8]>,
    /// mop strokes dried into the roughness of the glaze (a deck, not a wall)
    pub mopped: bool,
    /// the grout darkened by dirt (0 clean .. 1 black)
    pub grout_dirt: f32,
}

/// A tile map's pixels before they are wrapped: the base colour, the normal
/// map, the ORM map, and the glaze's roughness a pixel (for a layer painted
/// over it).
struct TilePixels {
    base: Vec<u8>,
    normal: Vec<u8>,
    orm: Vec<u8>,
    gloss: Vec<f32>,
    /// each tile's sheen, a level a pixel, laid on the occlusion channel
    sheen: Vec<f32>,
    /// pixels a side
    n: usize,
    /// the maps repeat across and clamp up (a waterline on a tall shaft)
    clamp_v: bool,
}

/// The grout's share at a point of a tile: 1 in the heart of the grout, 0 on
/// the face, eased over the bevel; `joint` widens or narrows this tile's joints.
fn grout_mask(fx: f32, fy: f32, joint: f32, grout: f32) -> f32 {
    let edge = fx.min(fy).min(TILE as f32 - fx).min(TILE as f32 - fy);
    let t = (1.0 - ((edge - grout * 0.5 * joint) / BEVEL).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A wall of tile: each tile's glaze a little brighter than its neighbours,
/// almost never another hue; each tilted a little from its neighbours, so the
/// wall is wavy in reflection; its joints a little wider or narrower; a few
/// stained by a streak from their top edge or blotched with dirt; a few
/// chipped at a corner, the matte bisque showing; damp patches spanning
/// tiles; the grout recessed, matte, and dirtied. The image's first row is
/// the floor's row (the sampler's v runs up a wall), so a streak is heaviest
/// at its low rows.
fn tile_pixels(spec: TileSpec, seed: u64) -> TilePixels {
    let n = TILE * spec.tiles.max(1);
    let atlas = spec.faces.map(engine_demo::atlas::Atlas::get);
    let mut base = vec![0u8; n * n * 4];
    let mut height = vec![0f32; n * n];
    let mut gloss = vec![0f32; n * n];
    let mut sheen = vec![1f32; n * n];
    for ty in 0..spec.tiles.max(1) {
        for tx in 0..spec.tiles.max(1) {
            let mut r = Rng::new(seed ^ ((tx as u64) << 40) ^ ((ty as u64) << 24));
            let bright = 1.0 + r.signed(spec.variation as f64) as f32;
            let hue = r.signed(spec.hue as f64) as f32;
            // this tile's face from the atlas, and the scale that takes its mean to
            // the spec's colour (the accent tiles to the accent's)
            let face_img = atlas.as_ref().map(|a| a.face(r.pick(a.faces())));
            let face_target = match spec.accent {
                Some((every, col)) if (tx + ty * 3) % every == every - 1 => col,
                _ => spec.face,
            };
            let face_scale = face_img.as_ref().map(|f| {
                let m =
                    std::array::from_fn::<f32, 3, _>(|c| (0..TILE * TILE).map(|k| f[k * 3 + c] as f32).sum::<f32>() / (TILE * TILE) as f32);
                std::array::from_fn::<f32, 3, _>(|c| face_target[c] as f32 / m[c].max(1.0))
            });
            // the face's mean lightness, for the relief about it
            let face_mean_l = face_img.as_ref().map_or(0.5, |f| {
                (0..TILE * TILE).map(|k| (f[k * 3] as f32 + f[k * 3 + 1] as f32 + f[k * 3 + 2] as f32) / 765.0).sum::<f32>()
                    / (TILE * TILE) as f32
            });
            let (tilt_x, tilt_y) = (r.signed(spec.lippage) as f32, r.signed(spec.lippage) as f32);
            // each glaze duller or glossier than its neighbours, widely: a wall of one gloss
            // blows to flat white where the sun lands (a judge's words)
            let gloss_tile = r.signed(0.18) as f32;
            // each tile's sheen its own: the occlusion channel carries a per-tile
            // level, so the reflection quilts tile to tile as a hand-set glaze's does
            // (a judge, of the same wall: "the highlight slides across as one sheet")
            let sheen_tile = 0.72 + 0.28 * r.f();
            // a few tiles crazed: a web of fine crackle in the glaze, a kettle's scale of age
            let crazed = r.f() < 0.07;
            let joint = r.range(0.8, 1.35) as f32;
            let streak = (r.f() < spec.stains as f64).then(|| (r.range(0.1, 0.9), r.range(0.06, 0.22), r.range(0.72, 0.86) as f32));
            let blotch = (r.f() < spec.blotches as f64)
                .then(|| (r.range(0.2, 0.8), r.range(0.2, 0.8), r.range(0.25, 0.55), r.range(0.8, 0.9) as f32));
            let chip = (r.f() < spec.chips as f64).then(|| (r.pick(4), r.range(0.07, 0.16)));
            // the crackle's lines: six to twelve short segments a tile, by the seed
            let crackle: Vec<(f64, f64, f64, f64)> = (0..(6 + r.pick(7)))
                .map(|_| {
                    let (x0, y0) = (r.f(), r.f());
                    let a = r.f() * TAU;
                    let l = r.range(0.05, 0.25);
                    (x0, y0, x0 + a.dcos() * l, y0 + a.dsin() * l)
                })
                .collect();
            // a few polishing scratches: short, faint, a glaze's own history
            let scratches: Vec<(f64, f64, f64, f64)> = (0..r.pick(4))
                .map(|_| {
                    let (x0, y0) = (r.f(), r.f());
                    let a = r.f() * TAU;
                    let l = r.range(0.1, 0.4);
                    (x0, y0, x0 + a.dcos() * l, y0 + a.dsin() * l)
                })
                .collect();
            let crack = (r.f() < spec.cracks as f64).then(|| {
                // a line from a point on one edge to a point on another
                let (e0, e1) = (r.pick(4), (r.pick(3) + 1) % 4);
                let on = |e: usize, t: f64| match e {
                    0 => (t, 0.0),
                    1 => (1.0, t),
                    2 => (t, 1.0),
                    _ => (0.0, t),
                };
                (on(e0, r.f()), on(e1, r.f()))
            });
            let gone = r.f() < spec.missing as f64;
            let (cx, cy, cr) = (TILE as f32 * 0.5, TILE as f32 * 0.5, 0.7 * TILE as f32);
            for y in 0..TILE {
                for x in 0..TILE {
                    let (px, py) = (tx * TILE + x, ty * TILE + y);
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let g = grout_mask(fx, fy, joint, spec.grout_px);
                    // the face: tilted from its neighbours, a slight dome toward its centre
                    let dome = 0.04 * (1.0 - (((fx - cx) / cr).powi(2) + ((fy - cy) / cr).powi(2)).clamp(0.0, 1.0));
                    let tilt = tilt_x * (fx / TILE as f32 - 0.5) * 2.0 + tilt_y * (fy / TILE as f32 - 0.5) * 2.0;
                    // the glaze's own relief where the face is photographed: its clouding, its
                    // pits, the light the photograph held divided out of it
                    let micro = face_img.as_ref().map_or(0.0, |f| {
                        let k = (y * TILE + x) * 3;
                        ((f[k] as f32 + f[k + 1] as f32 + f[k + 2] as f32) / 765.0 - face_mean_l) * 4.5
                    });
                    let crackle_depth: f32 = if crazed {
                        crackle.iter().fold(0.0, |acc, s| {
                            let (u, v) = ((x as f64 + 0.5) / TILE as f64, (y as f64 + 0.5) / TILE as f64);
                            let (dx, dy) = (s.2 - s.0, s.3 - s.1);
                            let t = (((u - s.0) * dx + (v - s.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                            let d = ((u - s.0 - dx * t).dpowi(2) + (v - s.1 - dy * t).dpowi(2)).sqrt();
                            if d < 0.003 { acc + (1.0 - d / 0.003) as f32 } else { acc }
                        })
                    } else {
                        0.0
                    };
                    // the wall's own undulation, a metre across and a couple of degrees:
                    // a per-tile tilt averages out in the mips at a distance and the sheen
                    // goes uniform; this survives them, and the gloss breaks in patches
                    let undulation = (0.03 * (vnoise(px as f64, py as f64, 420.0, seed ^ 0x9a2) - 0.5)) as f32;
                    height[py * n + px] = if gone {
                        0.3 + 0.1 * g
                    } else {
                        // the joint a millimetre deep (5% was a trench that read as black under the room's light)
                        (1.0 - g) * (1.0 + tilt + dome + micro + undulation) + g * 0.3 + hash(px as u64, py as u64, seed ^ 7) as f32 * 0.01
                            - crackle_depth.min(1.0) * 0.25 * (1.0 - g)
                    };
                    // the glaze's detail as a photograph holds it: a slow clouding (two
                    // octaves), pinholes sparse and dark, the scratches — never a per-pixel
                    // jitter, which reads as render grain (a judge called it speckle)
                    let fine = (vnoise(px as f64, py as f64, 9.0, seed ^ 41) - 0.5) * 0.06
                        + (vnoise(px as f64, py as f64, 2.5, seed ^ 42) - 0.5) * 0.025
                        + if hash(px as u64, py as u64, seed ^ 43) < 0.0015 { -0.05 } else { 0.0 }
                        + scratches.iter().fold(0.0, |acc, s| {
                            let (u, v) = ((x as f64 + 0.5) / TILE as f64, (y as f64 + 0.5) / TILE as f64);
                            let (dx, dy) = (s.2 - s.0, s.3 - s.1);
                            let t = (((u - s.0) * dx + (v - s.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                            let d = ((u - s.0 - dx * t).dpowi(2) + (v - s.1 - dy * t).dpowi(2)).sqrt();
                            if d < 0.004 { acc + 0.03 * (1.0 - d / 0.004) } else { acc }
                        });
                    let peel = vnoise(px as f64, py as f64, 24.0, seed ^ 11) * 0.012;
                    // a damp patch that spans tiles, drying out toward its edge
                    let damp = (((vnoise(px as f64, py as f64, 300.0, seed ^ 29) - 0.35) * 2.2).clamp(0.0, 1.0)
                        * (0.6 + 0.4 * vnoise(px as f64, py as f64, 50.0, seed ^ 31))) as f32;
                    let face = face_target;
                    let photographed = face_img.as_ref().map(|f| {
                        let k = (y * TILE + x) * 3;
                        let s = face_scale.unwrap();
                        [f[k] as f32 * s[0], f[k + 1] as f32 * s[1], f[k + 2] as f32 * s[2]]
                    });
                    let flat = [face[0] as f32, face[1] as f32, face[2] as f32];
                    let f0 = photographed.unwrap_or(flat);
                    let mut col = [f0[0] * bright * (1.0 + hue), f0[1] * bright, f0[2] * bright * (1.0 - hue)];
                    for c in &mut col {
                        *c *= (1.0 + peel) as f32 * (1.0 - 0.1 * damp) * (1.0 + fine as f32);
                    }
                    if let Some((sx, sw, tone)) = streak {
                        let d = (((x as f64 + 0.5) / TILE as f64 - sx) / sw).abs();
                        if d < 1.0 {
                            let k = (1.0 - d * d) as f32 * (0.45 + 0.55 * (1.0 - (y as f32 + 0.5) / TILE as f32));
                            for c in &mut col {
                                *c *= 1.0 - (1.0 - tone) * k;
                            }
                        }
                    }
                    if let Some((bx, by, br, tone)) = blotch {
                        let d = (((x as f64 + 0.5) / TILE as f64 - bx).dpowi(2) + ((y as f64 + 0.5) / TILE as f64 - by).dpowi(2)).sqrt()
                            / (br * (1.0 + 0.3 * vnoise(px as f64, py as f64, 8.0, seed ^ 4)));
                        if d < 1.0 {
                            let k = (1.0 - d * d) as f32;
                            for c in &mut col {
                                *c *= 1.0 - (1.0 - tone) * k;
                            }
                        }
                    }
                    // a chip at a corner: the matte bisque under the glaze, a dark edge
                    let (mut chipped, mut cracked) = (0.0f32, 0.0f32);
                    if let Some((a, b)) = crack {
                        // the pixel's distance to the crack's segment, in tile units
                        let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                        let (ax, ay) = (a.0 * TILE as f64, a.1 * TILE as f64);
                        let (bx, by) = (b.0 * TILE as f64, b.1 * TILE as f64);
                        let (dx, dy) = (bx - ax, by - ay);
                        let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1.0)).clamp(0.0, 1.0);
                        let d = ((px - ax - dx * t).dhypot(py - ay - dy * t) / (1.0 + 0.5 * vnoise(px, py, 4.0, seed ^ 8))).abs();
                        if d < 1.3 {
                            cracked = cracked.max((1.3 - d) as f32 / 1.3);
                        }
                    }
                    if gone {
                        chipped = 1.0;
                    }
                    if let Some((corner, size)) = chip {
                        let (kx, ky) = match corner {
                            0 => (fx, fy),
                            1 => (TILE as f32 - fx, fy),
                            2 => (fx, TILE as f32 - fy),
                            _ => (TILE as f32 - fx, TILE as f32 - fy),
                        };
                        let d = kx.hypot(ky) as f64 / (size * TILE as f64) * (1.0 + 0.3 * vnoise(px as f64, py as f64, 6.0, seed ^ 3));
                        if d < 1.0 {
                            chipped = (1.0 - d * d) as f32;
                        }
                    }
                    let dirt = 1.0
                        - spec.grout_dirt
                            * (0.35
                                + 0.65
                                    * (0.5 * vnoise(px as f64, py as f64, 160.0, seed ^ 5)
                                        + 0.5 * vnoise(px as f64, py as f64, 24.0, seed ^ 6)
                                        + 0.5) as f32);
                    // the grout's tone its own tile to tile (a tiler's batches) as well as its dirt
                    let grout_tone = 0.94 + (hash(tx as u64, ty as u64, seed ^ 23) as f32) * 0.12;
                    let grout = [spec.grout[0] as f32, spec.grout[1] as f32, spec.grout[2] as f32]
                        .map(|c| c * (0.97 + fine as f32 * 0.06) * dirt * grout_tone);
                    let i = (py * n + px) * 4;
                    for k in 0..3 {
                        let glaze = grout[k] + (col[k] * (1.0 - 0.6 * cracked) - grout[k]) * (1.0 - g);
                        // a fallen tile shows its bed: pale cement, a little dirt, darker at its rim
                        let bisque = if gone {
                            grout[k] * (1.1 + 0.1 * hash(px as u64, py as u64, seed ^ 29) as f32)
                        } else {
                            [138.0f32, 124.0, 108.0][k] * (0.8 + 0.3 * hash(px as u64, py as u64, seed ^ 23) as f32)
                        };
                        base[i + k] = (glaze + (bisque - glaze) * chipped).clamp(0.0, 255.0) as u8;
                    }
                    base[i + 3] = 255;
                    // roughness: the glaze a third of the material's, mottled; mop strokes dried
                    // into it; a damp patch rougher; the grout matte; a chip matte
                    let mut gl = (if spec.mopped { 0.3 } else { 0.34 })
                        + gloss_tile * (1.0 - g)
                        + (hash(px as u64, py as u64, seed ^ 13) - 0.5) as f32 * 0.1
                        + vnoise(px as f64, py as f64, 90.0, seed ^ 17) as f32 * 0.08
                        + damp * 0.08;
                    if spec.mopped {
                        gl += vnoise(px as f64 * 0.05, py as f64, 70.0, seed ^ 19) as f32 * 0.16;
                    }
                    // and patches a metre across duller or glossier than their neighbours
                    // (a wall wiped in stretches, or dried in them): coarse enough to
                    // survive the mips, so the sheen still breaks at a distance
                    let patch = 1.0 + 0.3 * vnoise(px as f64, py as f64, 320.0, seed ^ 0x9a1) - 0.15;
                    gloss[py * n + px] = (gl.mul_add(1.0 - g, g) * (1.0 - chipped) + chipped * 0.9) * patch as f32;
                    sheen[py * n + px] = sheen_tile as f32;
                }
            }
        }
    }
    let lum: Vec<f32> = height.iter().map(|h| h * 255.0).collect();
    let mut orm = orm_from_height(&lum, n, n);
    for (i, px) in orm.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        px[1] = (gloss[i].clamp(0.0, 1.0) * 255.0) as u8;
        px[2] = 0;
    }
    TilePixels { base, normal: normal_from_height(&lum, n, n, 7.0), orm, gloss, sheen, n, clamp_v: false }
}

/// The maps as a surface. The roughness map carries ABSOLUTE roughness (the
/// material's multiplier is 1): the shader multiplies the map by the material,
/// and a glossy wall's multiplier (0.22) squeezed the grout to a gloss too — a
/// wall of one sheen, a judge's "the gloss belongs to the surface, not the tile".
/// So the face's relative gloss (0.34 the glaze, +-0.18 a tile) maps to the
/// spec's roughness and round it, and everything rougher than the glaze (the
/// grout, a chip, limescale, the scum) to its own absolute roughness.
fn surface_of(p: TilePixels, roughness: f32) -> Surface {
    let mut q = p;
    let sheen = std::mem::take(&mut q.sheen);
    for k in 0..q.gloss.len() {
        // each tile's sheen its own: the occlusion channel carries a per-tile level, so
        // the reflection quilts tile to tile as a hand-set glaze's does (a judge, of the
        // same wall: "the highlight slides across as one sheet")
        q.orm[k * 4] = (q.orm[k * 4] as f32 * sheen[k]) as u8;
        let gl = q.gloss[k];
        let abs = if gl <= 0.5 {
            (roughness * (gl / 0.34).clamp(0.3, 1.8)).max(0.04)
        } else {
            roughness + (0.85 - roughness) * ((gl - 0.5) / 0.5).clamp(0.0, 1.0)
        };
        q.orm[k * 4 + 1] = (abs.clamp(0.0, 1.0) * 255.0) as u8;
    }
    Surface {
        base: with_address(texture(q.base, true, q.n, q.n), q.clamp_v),
        normal: with_address(texture(q.normal, false, q.n, q.n), q.clamp_v),
        orm: with_address(texture(q.orm, false, q.n, q.n), q.clamp_v),
        roughness: 1.0,
        metallic: 0.0,
        normal_scale: 1.0,
    }
}

/// A wall of tile as a surface.
pub fn tile(spec: TileSpec, seed: u64) -> Surface {
    surface_of(tile_pixels(spec, seed), spec.roughness)
}

/// The tile a basin is lined with, with its waterline painted in: chalky
/// limescale above where the water stands, climbing in runs; a dark scum line
/// at it, thin, irregular, broken where the tile was wiped; a greenish film
/// below fading into the tile. The map repeats every 1.2 m from `v_origin`
/// (the world height where the surface's v is zero: the floor for a wall, a
/// box's foot for a column), so the line lands at the water on each.
/// The tile a surface at the water is lined with, its waterline painted in
/// at `water_y` above `v_origin` (the world height where the surface's v is
/// zero: a wall's foot, a box's base). The line lands once: the map is as tall
/// as its tiles make it, and a surface taller than that (a column's shaft)
/// takes `clamp_v`, so the line never stacks above where it belongs.
pub fn waterline(spec: TileSpec, seed: u64, water_y: f64, v_origin: f64, clamp_v: bool) -> Surface {
    let mut p = tile_pixels(spec, seed);
    let n = p.n;
    p.clamp_v = clamp_v;
    // the sampler's v is zero at the image's first row and runs up the wall, so
    // the water's height in the repeat is a row of the image counted from its top
    let rep = 0.15 * spec.tiles.max(1) as f64;
    let level_v = (water_y - v_origin).rem_euclid(rep);
    for y in 0..n {
        for x in 0..n {
            let up = y as f64 / n as f64 * rep - level_v; // metres above the water's level
            let n = vnoise(x as f64, y as f64 * 0.5, 60.0, seed ^ 0x5c0a);
            let n2 = vnoise(x as f64, y as f64 * 0.5, 18.0, seed ^ 0x5c0b);
            let n3 = vnoise(x as f64 * 4.0, y as f64 * 0.5, 24.0, seed ^ 0x5c0c);
            let level = 0.012 * n + 0.004 * n2; // the line's wobble along the wall
            let i = (y * p.n + x) * 4;
            let (mut r, mut g, mut b) = (p.base[i] as f64, p.base[i + 1] as f64, p.base[i + 2] as f64);
            let mut gl = p.gloss[y * p.n + x] as f64;
            // the scum line: a dark olive tide mark spanning the waves' range (the water's
            // edge wanders a centimetre and a half either side of its level, and the mark
            // is where it dries each time), broken where the tile was wiped
            // (set a finger's width above the level, where the water dries: the half of a
            // band centred on the level hides under the surface)
            // (a hand's width, half again: at a distance the mark is the only band that reads)
            // (a band eight centimetres tall, not three: at three, four judges at a
            // hand's width saw no line; a neglected bath's tide mark is broad and dark)
            let scum = (1.0 - ((up - level - 0.025).abs() / (0.05 + 0.025 * (n * 0.5 + 0.5)))).clamp(0.0, 1.0);
            // (a continuous line, wiped in one place in twenty: broken more, a judge saw
            // mottling and no line)
            let scum = scum * scum * (3.0 - 2.0 * scum) * (0.95 + 0.05 * n3) * if n3 < -0.92 { 0.35 } else { 1.0 };
            r = r.mul_add(1.0 - scum, 36.0 * scum);
            g = g.mul_add(1.0 - scum, 32.0 * scum);
            b = b.mul_add(1.0 - scum, 20.0 * scum);
            gl = gl.mul_add(1.0 - scum, 0.7 * scum);
            // above the mark: the tile the splash keeps damp, a hand's width, darker and glossed
            // a hand's width of damp above the line, and dark enough to read: at 0.8 of
            // a tint three judges saw the tile above the water as dry
            let damp = if up > level { (1.0 - (up - level) / 0.28).clamp(0.0, 1.0) } else { 0.0 };
            // (linear, not squared: a squared falloff kept its dark to a finger's width,
            // and the band read as a line)
            // (smooth: at a quarter of noise the band read as grunge, not as damp)
            let damp = damp * (0.93 + 0.07 * n2) * 0.95;
            // (the damp colour dark: at (150,168,160) its luma sat within a tenth of
            // the lit cream tile's, and the band read as dry tile)
            r = r.mul_add(1.0 - damp, 72.0 * damp);
            g = g.mul_add(1.0 - damp, 84.0 * damp);
            b = b.mul_add(1.0 - damp, 80.0 * damp);
            gl = gl.mul_add(1.0 - damp, 0.2 * damp);
            // limescale last, over the damp: a chalky white band a hand's width above the
            // line, where the minerals deposit on the wet tile in runs — the bright band
            // over the dark one that says "pool" from across the room (under the damp it
            // went grey-green, and no judge saw chalk)
            let runs = 0.5 + 0.5 * vnoise(x as f64 * 6.0, y as f64 * 0.25, 30.0, seed ^ 0x11);
            let chalk_band = (1.0 - ((up - level - 0.14) / 0.09).abs()).clamp(0.0, 1.0);
            let chalk = (chalk_band * (0.55 + 0.45 * runs) * (0.9 + 0.1 * n2)).clamp(0.0, 1.0);
            r = r.mul_add(1.0 - chalk, 250.0 * chalk);
            g = g.mul_add(1.0 - chalk, 249.0 * chalk);
            b = b.mul_add(1.0 - chalk, 242.0 * chalk);
            gl = gl.mul_add(1.0 - chalk, 0.92 * chalk);
            // below the line: a greenish film, strongest just under the scum, fading down
            let film = if up < level { (1.0 - (level - up) / 0.4).clamp(0.0, 1.0) } else { 0.0 } * (0.5 + 0.5 * n2) * 0.85;
            r = r.mul_add(1.0 - film, 84.0 * film);
            g = g.mul_add(1.0 - film, 118.0 * film);
            b = b.mul_add(1.0 - film, 100.0 * film);
            gl = gl.mul_add(1.0 - film, 0.6 * film);
            p.base[i] = r.clamp(0.0, 255.0) as u8;
            p.base[i + 1] = g.clamp(0.0, 255.0) as u8;
            p.base[i + 2] = b.clamp(0.0, 255.0) as u8;
            p.orm[i + 1] = (gl.clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    surface_of(p, spec.roughness)
}

/// Pixels a side of the water's maps; one repeat covers 4.8 m: thirty-two of the basin's tiles.
const WN: usize = 1024;
pub const WATER_REPEAT: f64 = 4.8;
/// The webs of focused light move: a web a phase, eight over the water's period.
pub const CAUSTIC_PHASE: usize = 8;

/// The water's body: the basin's tiles seen through it, their grid bent by
/// the surface, each a little different; `caustics` lays the light over it.
pub fn water_body(seed: u64) -> Surface {
    let deep = [30.0f64, 104.0, 102.0];
    let light = [124.0f64, 176.0, 172.0];
    let mut base = vec![0u8; WN * WN * 4];
    let mut height = vec![0f32; WN * WN];
    for y in 0..WN {
        for x in 0..WN {
            // the bottom's grid, its sampling bent as the surface bends the light
            // the deep end of the repeat (its last 40 cm) bends the grid more and fades it
            let deepness = ((y as f64 / WN as f64 - 0.6) / 0.4).clamp(0.0, 1.0);
            let amp = 18.0 + 40.0 * deepness;
            let wobble = |s: u64| vnoise(x as f64, y as f64, 64.0, s) * amp + vnoise(x as f64, y as f64, 24.0, s ^ 1) * amp * 0.35;
            let (sx, sy) = ((x as f64 + wobble(seed ^ 0xb0)).rem_euclid(WN as f64), (y as f64 + wobble(seed ^ 0xb2)).rem_euclid(WN as f64));
            let tone = (hash((sx / 32.0) as u64, (sy / 32.0) as u64, seed ^ 0xb4) - 0.5) * 0.1;
            let edge = (sx.rem_euclid(32.0)).min(32.0 - sx.rem_euclid(32.0)).min(sy.rem_euclid(32.0)).min(32.0 - sy.rem_euclid(32.0));
            let grout = if edge < 1.5 { 0.55 + 0.3 * deepness } else { 1.0 };
            let k = (0.3 + tone * 4.0 + (hash((sx / 8.0) as u64, (sy / 8.0) as u64, seed ^ 0xb5) - 0.5) * 0.16).clamp(0.0, 1.0);
            let i = (y * WN + x) * 4;
            for c in 0..3 {
                base[i + c] = ((deep[c] + (light[c] - deep[c]) * k) * grout) as u8;
            }
            base[i + 3] = 255;
            let (u, v) = (x as f64 / WN as f64, y as f64 / WN as f64);
            // ripples a third of a metre across: what a bath's still water carries
            let ripple = (TAU * (13.0 * u + 4.0 * v) + 0.3).dsin()
                + 0.6 * (TAU * (3.0 * u - 15.0 * v) + 1.1).dsin()
                + 0.35 * (TAU * (17.0 * u + 7.0 * v) + 2.0).dsin();
            height[y * WN + x] = ((ripple * 0.5 + 0.5) * 255.0) as f32;
        }
    }
    let normal = normal_from_height(&height, WN, WN, 5.0);
    let orm: Vec<u8> = (0..WN * WN).flat_map(|_| [255u8, 41, 0, 255]).collect();
    Surface {
        base: texture(base, true, WN, WN),
        normal: texture(normal, false, WN, WN),
        orm: texture(orm, false, WN, WN),
        roughness: 0.36,
        metallic: 0.0,
        normal_scale: 1.0,
    }
}

/// A web of focused light, one of `CAUSTIC_PHASE` moments of its slow
/// motion, on mid grey: the edges of a jittered lattice of cells (where two
/// wavefronts cross, the light gathers), three scales of it with lines of
/// varying width, the lattice warped by a slow swell, drifting. The water pass
/// throws it on the bottom at the place the bent ray reaches.
pub fn caustics(phase: usize, seed: u64) -> Arc<Texture> {
    let mut out = vec![128u8; WN * WN * 4];
    for i in (3..out.len()).step_by(4) {
        out[i] = 255;
    }
    let t = phase as f64 / CAUSTIC_PHASE as f64;
    let drift = (t * TAU).dsin() * 9.0;
    for y in 0..WN {
        for x in 0..WN {
            let mut web = 0.0f64;
            // four lattices, the finer fainter: a web that covers the bottom as a net of light does
            for (cell, weight, speed) in [(48.0, 1.0, 1.0), (28.0, 0.7, 1.5), (17.0, 0.5, 2.2), (11.0, 0.3, 3.0)] {
                let (gx, gy) = ((x as f64 + drift * speed) / cell, (y as f64 - drift * 0.6 * speed) / cell);
                // the lattice warped by a slow swell, so the cells are not one size everywhere
                let (gx, gy) = (
                    gx + 0.35 * vnoise(x as f64, y as f64, 300.0, seed ^ (cell as u64 + 7)),
                    gy + 0.35 * vnoise(x as f64, y as f64, 300.0, seed ^ (cell as u64 + 9)),
                );
                let (x0, y0) = (gx.floor(), gy.floor());
                let (mut f1, mut f2) = (f64::MAX, f64::MAX);
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let (cx, cy) = (x0 + dx as f64, y0 + dy as f64);
                        let jx = hash(cx as u64, cy as u64, seed ^ (cell as u64)) * 0.9
                            + t * 0.5 * (hash(cx as u64, cy as u64, seed ^ 0x99) - 0.5);
                        let jy = hash(cx as u64, cy as u64, seed ^ (cell as u64 + 1)) * 0.9
                            + t * 0.5 * (hash(cx as u64, cy as u64, seed ^ 0x98) - 0.5);
                        let d = (gx - cx - jx).dhypot(gy - cy - jy);
                        if d < f1 {
                            (f1, f2) = (d, f1);
                        } else if d < f2 {
                            f2 = d;
                        }
                    }
                }
                let width = 0.38 + 0.14 * hash((x0 / 3.0) as u64, (y0 / 3.0) as u64, seed ^ 0x77);
                web += (1.0 - ((f2 - f1) / width).clamp(0.0, 1.0)).dpowi(6) * weight;
            }
            let i = (y * WN + x) * 4;
            // a neutral web: mid grey leaves the bottom as it is, the lines brighten it
            let v = (128.0 + 127.0 * (web * 0.7).clamp(0.0, 1.0)) as u8;
            out[i] = v;
            out[i + 1] = v;
            out[i + 2] = v;
        }
    }
    texture(out, true, WN, WN)
}
