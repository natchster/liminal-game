//! Physically based surfaces made from the game's photographed textures:
//! the JPEG becomes the sRGB base-colour map (grayscale detail photos are
//! flattened around their mean so they stay detail, not camouflage), a height
//! map derived from a lightly blurred luminance becomes a wrapping
//! tangent-space normal map, and the blurred luminance drives an ORM map
//! (occlusion, roughness detail, metal channel).

use engine::canvas::Canvas;
use engine::gfx::scene::{Material, Texture};
use std::collections::HashMap;
use std::sync::Arc;

const MAX_DIM: usize = 1024;

#[derive(Clone)]
pub struct Surface {
    pub base: Arc<Texture>,
    pub normal: Arc<Texture>,
    pub orm: Arc<Texture>,
    pub roughness: f32,
    pub metallic: f32,
    pub normal_scale: f32,
}

struct Spec {
    jpeg: &'static [u8],
    roughness: f32,
    metallic: f32,
    normal_strength: f32,
    /// Base-colour contrast kept around the detail photo's mean (1 = as shot).
    contrast: f32,
}

fn tex(name: &str) -> &'static [u8] {
    match name {
        "carpet" => include_bytes!("../../../crates/game/assets/textures/carpet.jpg"),
        "plaster" => include_bytes!("../../../crates/game/assets/textures/plaster.jpg"),
        "twotone" => include_bytes!("../../../crates/game/assets/textures/twotone.jpg"),
        "concrete" => include_bytes!("../../../crates/game/assets/textures/concrete.jpg"),
        "concrete_floor" => include_bytes!("../../../crates/game/assets/textures/concrete_floor.jpg"),
        "station_brick" => include_bytes!("../../../crates/game/assets/textures/station_brick.jpg"),
        "steel" => include_bytes!("../../../crates/game/assets/textures/steel.jpg"),
        "steel_grain" => include_bytes!("../../../crates/game/assets/textures/steel_grain.jpg"),
        "panel" => include_bytes!("../../../crates/game/assets/textures/panel.jpg"),
        "paper" => include_bytes!("../../../crates/game/assets/textures/paper.jpg"),
        "factory" => include_bytes!("../../../crates/game/assets/textures/factory.jpg"),
        "ashlar" => include_bytes!("../../../crates/game/assets/textures/ashlar.jpg"),
        other => panic!("unknown demo surface {other}"),
    }
}

fn spec_for(name: &'static str) -> Spec {
    let spec = |roughness, metallic, normal_strength, contrast| Spec { jpeg: tex(name), roughness, metallic, normal_strength, contrast };
    match name {
        "carpet" => spec(0.95, 0.0, 1.8, 0.38),
        "plaster" => spec(0.86, 0.0, 0.8, 0.14),
        "twotone" => spec(0.82, 0.0, 1.0, 1.0),
        "concrete" => spec(0.82, 0.0, 1.4, 0.26),
        "concrete_floor" => spec(0.36, 0.0, 1.1, 0.24),
        "station_brick" => spec(0.78, 0.0, 2.0, 1.0),
        "steel" => spec(0.40, 1.0, 1.0, 1.0),
        "steel_grain" => spec(0.32, 1.0, 1.0, 0.45),
        "panel" => spec(0.55, 0.0, 1.0, 1.0),
        "paper" => spec(0.88, 0.0, 0.8, 0.16),
        "factory" => spec(0.72, 0.0, 1.2, 1.0),
        "ashlar" => spec(0.80, 0.0, 1.8, 1.0),
        other => panic!("no surface spec for {other}"),
    }
}

pub struct Surfaces {
    cache: HashMap<&'static str, Surface>,
}

impl Surfaces {
    pub fn new() -> Surfaces {
        Surfaces { cache: HashMap::new() }
    }

    pub fn get(&mut self, name: &'static str) -> Surface {
        if let Some(s) = self.cache.get(name) {
            return s.clone();
        }
        let s = build(name, spec_for(name));
        self.cache.insert(name, s.clone());
        s
    }
}

fn luma(p: &[u8]) -> f32 {
    0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32
}

fn build(name: &'static str, spec: Spec) -> Surface {
    let canvas = Canvas::from_jpeg(spec.jpeg).unwrap_or_else(|| panic!("the engine's JPEG decoder could not decode {name}.jpg"));
    let (w, h) = (canvas.width() as usize, canvas.height() as usize);
    let px = canvas.pixels();
    let (dw, dh, raw) = if w > MAX_DIM || h > MAX_DIM {
        let (nw, nh) = fit(w, h, MAX_DIM);
        (nw, nh, box_downscale(&px, w, h, nw, nh))
    } else {
        (w, h, px)
    };
    let base_px = if spec.contrast < 0.999 { flatten(&raw, spec.contrast) } else { raw };
    let normal_px = normal_map(&base_px, dw, dh, spec.normal_strength);
    let orm_px = orm_map(&base_px, dw, dh);
    Surface {
        base: Arc::new(Texture::rgba8(dw as u32, dh as u32, base_px, true).repeat().with_mipmaps()),
        normal: Arc::new(Texture::rgba8(dw as u32, dh as u32, normal_px, false).repeat().with_mipmaps()),
        orm: Arc::new(Texture::rgba8(dw as u32, dh as u32, orm_px, false).repeat().with_mipmaps()),
        roughness: spec.roughness,
        metallic: spec.metallic,
        normal_scale: 1.0,
    }
}

fn fit(w: usize, h: usize, max: usize) -> (usize, usize) {
    if w >= h {
        (max, ((h * max) as f32 / w as f32).round().max(1.0) as usize)
    } else {
        (((w * max) as f32 / h as f32).round().max(1.0) as usize, max)
    }
}

fn box_downscale(px: &[u8], w: usize, h: usize, nw: usize, nh: usize) -> Vec<u8> {
    let mut out = vec![0u8; nw * nh * 4];
    let sx = w as f64 / nw as f64;
    let sy = h as f64 / nh as f64;
    for y in 0..nh {
        let y0 = (y as f64 * sy).floor() as usize;
        let y1 = (((y + 1) as f64 * sy).ceil() as usize).min(h).max(y0 + 1);
        for x in 0..nw {
            let x0 = (x as f64 * sx).floor() as usize;
            let x1 = (((x + 1) as f64 * sx).ceil() as usize).min(w).max(x0 + 1);
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    let i = (yy * w + xx) * 4;
                    r += px[i] as u32;
                    g += px[i + 1] as u32;
                    b += px[i + 2] as u32;
                    n += 1;
                }
            }
            let o = (y * nw + x) * 4;
            out[o] = (r / n) as u8;
            out[o + 1] = (g / n) as u8;
            out[o + 2] = (b / n) as u8;
            out[o + 3] = 255;
        }
    }
    out
}

/// Keep only k of the base colour's variation around its mean luminance: a
/// grayscale detail photograph becomes a tintable paint coat with texture.
fn flatten(px: &[u8], k: f32) -> Vec<u8> {
    let mut out = vec![0u8; px.len()];
    for (i, p) in px.as_chunks::<4>().0.iter().enumerate() {
        let g = (127.5 + (luma(p) - 127.5) * k).clamp(0.0, 255.0).round() as u8;
        let o = i * 4;
        out[o] = g;
        out[o + 1] = g;
        out[o + 2] = g;
        out[o + 3] = 255;
    }
    out
}

/// Blurred luminance (3x3 wrapping box) used as the height field.
fn height_field(px: &[u8], w: usize, h: usize) -> Vec<f32> {
    let mut raw = vec![0.0f32; w * h];
    for (i, p) in px.as_chunks::<4>().0.iter().enumerate() {
        raw[i] = luma(p);
    }
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for dy in [-1isize, 0, 1] {
                let yy = (y as isize + dy).rem_euclid(h as isize) as usize;
                for dx in [-1isize, 0, 1] {
                    let xx = (x as isize + dx).rem_euclid(w as isize) as usize;
                    sum += raw[yy * w + xx];
                }
            }
            out[y * w + x] = sum / 9.0;
        }
    }
    out
}

/// Tangent-space normal map from the luminance height (wrapping so tiles have no seam).
fn normal_map(px: &[u8], w: usize, h: usize, strength: f32) -> Vec<u8> {
    normal_from_height(&height_field(px, w, h), w, h, strength)
}

/// Tangent-space normal map from a height field (wrapping, so a tile has no seam).
pub fn normal_from_height(lum: &[f32], w: usize, h: usize, strength: f32) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 4];
    let s = strength * 0.0028;
    for y in 0..h {
        let ym = if y == 0 { h - 1 } else { y - 1 };
        let yp = if y + 1 == h { 0 } else { y + 1 };
        for x in 0..w {
            let xm = if x == 0 { w - 1 } else { x - 1 };
            let xp = if x + 1 == w { 0 } else { x + 1 };
            let tl = lum[ym * w + xm];
            let tc = lum[ym * w + x];
            let tr = lum[ym * w + xp];
            let ml = lum[y * w + xm];
            let mr = lum[y * w + xp];
            let bl = lum[yp * w + xm];
            let bc = lum[yp * w + x];
            let br = lum[yp * w + xp];
            let dx = ((tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl)) / 8.0;
            let dy = ((bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr)) / 8.0;
            let nx = -dx * s;
            let ny = -dy * s;
            let inv = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
            let o = (y * w + x) * 4;
            out[o] = (((nx * inv) * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[o + 1] = (((ny * inv) * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[o + 2] = ((inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[o + 3] = 255;
        }
    }
    out
}

/// Packed occlusion (R), roughness detail (G) and the metal channel (B).
fn orm_map(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    orm_from_height(&height_field(px, w, h), w, h)
}

/// Packed occlusion (R), roughness detail (G) and the metal channel (B) from a
/// height field: cavities (low) darker and rougher.
pub fn orm_from_height(lum: &[f32], w: usize, h: usize) -> Vec<u8> {
    // a wider separable box blur (wrap-around) for the broad cavity/roughness variation
    let radius = 4usize;
    let mut tmp = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for k in -(radius as isize)..=(radius as isize) {
                let xx = (x as isize + k).rem_euclid(w as isize) as usize;
                sum += lum[y * w + xx];
            }
            tmp[y * w + x] = sum / (2 * radius + 1) as f32;
        }
    }
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for k in -(radius as isize)..=(radius as isize) {
                let yy = (y as isize + k).rem_euclid(h as isize) as usize;
                sum += tmp[yy * w + x];
            }
            let t = (sum / ((2 * radius + 1) as f32 * 255.0)).clamp(0.0, 1.0);
            let ao = (0.86 + 0.14 * t).clamp(0.0, 1.0);
            let rough = (0.90 + 0.10 * t).clamp(0.0, 1.0);
            let o = (y * w + x) * 4;
            out[o] = (ao * 255.0).round() as u8;
            out[o + 1] = (rough * 255.0).round() as u8;
            out[o + 2] = 255;
            out[o + 3] = 255;
        }
    }
    out
}

/// A photographed surface as a PBR material; tile is the metres one repeat
/// covers on each axis, tint a linear multiplier on the base colour.
pub fn tex_mat(s: &mut Surfaces, name: &'static str, tile: [f32; 2], tint: [f32; 3]) -> Arc<Material> {
    let surf = s.get(name);
    Arc::new(
        Material::new(name)
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color(tint)
            .roughness(surf.roughness)
            .metallic(surf.metallic)
            .uv([1.0 / tile[0], 1.0 / tile[1]], [0.0, 0.0]),
    )
}

/// A photographed surface with explicit UV scale/offset and roughness/metal
/// overrides (directional photographs and wet floors).
pub fn photo_mat(
    s: &mut Surfaces,
    name: &'static str,
    uv: [f32; 2],
    offset: [f32; 2],
    tint: [f32; 3],
    roughness: f32,
    metallic: f32,
) -> Arc<Material> {
    let surf = s.get(name);
    Arc::new(
        Material::new(name)
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color(tint)
            .roughness(roughness)
            .metallic(metallic)
            .uv(uv, offset),
    )
}

/// The game's two-tone painted concrete wall, its dark band at the floor:
/// 4 m a repeat across, 8 m a repeat up, sampled over the lowest 3 m so the
/// dado meets the carpet.
pub fn twotone_mat(s: &mut Surfaces) -> Arc<Material> {
    let surf = s.get("twotone");
    Arc::new(
        Material::new("twotone_wall")
            .base_color_map(surf.base.clone())
            .normal_map(surf.normal.clone(), surf.normal_scale)
            .orm_map(surf.orm.clone())
            .base_color([1.0, 0.98, 0.93])
            .roughness(surf.roughness)
            .metallic(0.0)
            .uv([0.25, -0.125], [0.0, 0.999]),
    )
}
