//! The Poolrooms' painted surfaces: glazed ceramic tile in four kinds (the
//! walls, the deck, the basin's, the coping round the water) and the water
//! over the basin, each a base-colour map with its normal and ORM maps made
//! from one height field. Nothing here is a photograph: a tile is a square
//! with a bevelled edge in a bed of grout, its glaze varied a little from tile
//! to tile and stained where water ran down it, as a real wall is.

use engine::dmath::DMath;
use engine::gfx::scene::Texture;
use engine_demo::rng::Rng;
use engine_demo::textures::{Surface, normal_from_height, orm_from_height};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Pixels a side; eight tiles of 15 cm, so one repeat covers 1.2 m.
const N: usize = 1024;
const TILE: usize = N / 8;
/// The grout between tiles and the bevel of a tile's edge, in pixels (6 mm, 8 mm).
const GROUT: f32 = 5.0;
const BEVEL: f32 = 7.0;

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
    /// the material's roughness: the glaze is a third of it, the grout all of it
    pub roughness: f32,
}

/// A hashed uniform in [0, 1): the fine speckle of a glaze, by pixel.
fn hash(x: u32, y: u32, s: u64) -> f32 {
    let mut z = (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ ((y as u64) << 17 | (y as u64) >> 47) ^ s;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u32 << 24) as f32
}

fn texture(data: Vec<u8>, srgb: bool) -> Arc<Texture> {
    Arc::new(Texture::rgba8(N as u32, N as u32, data, srgb).repeat().with_mipmaps())
}

/// A wall of tile: each tile's glaze a little brighter or warmer than its
/// neighbours, a few stained by a streak from their top edge, the grout
/// recessed and matte between them.
pub fn tile(spec: TileSpec, seed: u64) -> Surface {
    let mut base = vec![0u8; N * N * 4];
    let mut height = vec![0f32; N * N];
    for ty in 0..8 {
        for tx in 0..8 {
            let mut r = Rng::new(seed ^ ((tx as u64) << 40) ^ ((ty as u64) << 24));
            let bright = 1.0 + r.signed(spec.variation as f64) as f32;
            let warm = r.signed(spec.variation as f64 * 0.5) as f32;
            let streak = (r.f() < spec.stains as f64).then(|| (r.range(0.1, 0.9), r.range(0.06, 0.22), r.range(0.72, 0.86) as f32));
            let blotch = (r.f() < spec.blotches as f64)
                .then(|| (r.range(0.2, 0.8), r.range(0.2, 0.8), r.range(0.25, 0.55), r.range(0.8, 0.9) as f32));
            for y in 0..TILE {
                for x in 0..TILE {
                    let (px, py) = (tx * TILE + x, ty * TILE + y);
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let edge = fx.min(fy).min(TILE as f32 - fx).min(TILE as f32 - fy);
                    let bevel = ((edge - GROUT * 0.5) / BEVEL).clamp(0.0, 1.0);
                    let h = bevel * bevel * (3.0 - 2.0 * bevel);
                    height[py * N + px] = h;
                    let fine = hash(px as u32, py as u32, seed) - 0.5;
                    let mut col = [
                        spec.face[0] as f32 * bright + warm * 8.0,
                        spec.face[1] as f32 * bright,
                        spec.face[2] as f32 * bright - warm * 8.0,
                    ];
                    if let Some((sx, sw, tone)) = streak {
                        let d = (((x as f64 + 0.5) / TILE as f64 - sx) / sw).abs();
                        if d < 1.0 {
                            let k = (1.0 - d * d) as f32 * (0.45 + 0.55 * (y as f32 + 0.5) / TILE as f32);
                            for c in &mut col {
                                *c *= 1.0 - (1.0 - tone) * k;
                            }
                        }
                    }
                    if let Some((bx, by, br, tone)) = blotch {
                        let d =
                            (((x as f64 + 0.5) / TILE as f64 - bx).dpowi(2) + ((y as f64 + 0.5) / TILE as f64 - by).dpowi(2)).sqrt() / br;
                        if d < 1.0 {
                            let k = (1.0 - d * d) as f32;
                            for c in &mut col {
                                *c *= 1.0 - (1.0 - tone) * k;
                            }
                        }
                    }
                    for c in &mut col {
                        *c += fine * 2.5;
                    }
                    let grout = [spec.grout[0] as f32, spec.grout[1] as f32, spec.grout[2] as f32].map(|g| g * (0.97 + fine * 0.06));
                    let i = (py * N + px) * 4;
                    for k in 0..3 {
                        base[i + k] = (grout[k] + (col[k] - grout[k]) * h).clamp(0.0, 255.0) as u8;
                    }
                    base[i + 3] = 255;
                }
            }
        }
    }
    let lum: Vec<f32> = height.iter().map(|h| h * 255.0).collect();
    let normal = normal_from_height(&lum, N, N, 3.5);
    let mut orm = orm_from_height(&lum, N, N);
    for (i, px) in orm.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let gloss = 1.0 - 0.67 * height[i] + (hash(i as u32, 7, seed) - 0.5) * 0.04;
        px[1] = (gloss.clamp(0.0, 1.0) * 255.0) as u8;
        px[2] = 0;
    }
    Surface {
        base: texture(base, true),
        normal: texture(normal, false),
        orm: texture(orm, false),
        roughness: spec.roughness,
        metallic: 0.0,
        normal_scale: 1.0,
    }
}

/// The water over the basin: a turquoise ground with two webs of light (the
/// sun on a rippling surface, focused on the floor) and, faint under it, the
/// grid of the tiles it lies on; a normal map of three long ripples that
/// drift with time. One repeat covers 4.8 m: thirty-two of the basin's tiles.
pub fn water(seed: u64) -> Surface {
    let mut r = Rng::new(seed ^ 0x5eed_f00d);
    let ph: [f64; 6] = std::array::from_fn(|_| r.range(0.0, TAU));
    let deep = [36.0f32, 112.0, 110.0];
    let light = [160.0f32, 204.0, 200.0];
    let mut base = vec![0u8; N * N * 4];
    let mut height = vec![0f32; N * N];
    for y in 0..N {
        for x in 0..N {
            let (u, v) = (x as f64 / N as f64, y as f64 / N as f64);
            let c1 =
                (TAU * (3.0 * u + v) + ph[0]).dsin() + (TAU * (u - 2.0 * v) + ph[1]).dsin() + (TAU * (2.0 * u + 3.0 * v) + ph[2]).dsin();
            let c2 = (TAU * (7.0 * u - 4.0 * v) + ph[3]).dsin()
                + (TAU * (-3.0 * u + 8.0 * v) + ph[4]).dsin()
                + (TAU * (5.0 * u + 5.0 * v) + ph[5]).dsin();
            let web = (1.0 - c1.abs() / 3.0).dpowi(10) * 0.45 + (1.0 - c2.abs() / 3.0).dpowi(14) * 0.18;
            let tile_tone = hash((x / 32) as u32, (y / 32) as u32, seed) as f64 * 0.08 - 0.04;
            let edge = ((x % 32) as f64).min(32.0 - (x % 32) as f64).min((y % 32) as f64).min(32.0 - (y % 32) as f64);
            let grout = if edge < 1.0 { 0.84 } else { 1.0 };
            let k = (web + tile_tone).clamp(0.0, 1.0) as f32;
            let i = (y * N + x) * 4;
            for c in 0..3 {
                base[i + c] = ((deep[c] + (light[c] - deep[c]) * k) * grout as f32) as u8;
            }
            base[i + 3] = 255;
            let ripple = (TAU * (6.0 * u + 2.0 * v) + ph[0]).dsin()
                + 0.6 * (TAU * (u - 7.0 * v) + ph[2]).dsin()
                + 0.35 * (TAU * (9.0 * u + 4.0 * v) + ph[4]).dsin();
            height[y * N + x] = ((ripple * 0.5 + 0.5) * 255.0) as f32;
        }
    }
    let normal = normal_from_height(&height, N, N, 8.0);
    let orm: Vec<u8> = (0..N * N).flat_map(|_| [255u8, 41, 0, 255]).collect();
    Surface {
        base: texture(base, true),
        normal: texture(normal, false),
        orm: texture(orm, false),
        roughness: 0.5,
        metallic: 0.0,
        normal_scale: 1.0,
    }
}
