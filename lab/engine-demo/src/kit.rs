//! The kit a set is built with: poses (translate, turn, place a child,
//! a point turned by a yaw), the camera and the frame settings, and the
//! plain paints and glows. The demo's sets use them (`sets.rs`); so does
//! a set made by the `make-set` skill (`lab/README.md`).

use engine::dmath::DMath;
use engine::gfx::scene::Material;
use engine::gfx::{Camera, Environment, FrameSettings, PostSettings};
use engine::math::{Mat4, Vec3, deg_to_rad};
use std::sync::Arc;

pub fn f3(a: [f64; 3]) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

pub fn v3(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn translate(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_translation(x, y, z);
    m
}

pub fn rot_x(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_x(deg_to_rad(deg));
    m
}

pub fn rot_y(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_y(deg_to_rad(deg));
    m
}

pub fn rot_z(deg: f64) -> Mat4 {
    let mut m = Mat4::new();
    m.make_rotation_z(deg_to_rad(deg));
    m
}

/// Translate then turn about Y (yaw_deg degrees).
pub fn pose(x: f64, y: f64, z: f64, yaw_deg: f64) -> Mat4 {
    Mat4::mul(&translate(x, y, z), &rot_y(yaw_deg))
}

/// Translate, turn about Y and scale.
pub fn pose_scaled(x: f64, y: f64, z: f64, yaw_deg: f64, sx: f64, sy: f64, sz: f64) -> Mat4 {
    let mut s = Mat4::new();
    s.make_scale(sx, sy, sz);
    let mut r = rot_y(yaw_deg);
    r.multiply(&s);
    Mat4::mul(&translate(x, y, z), &r)
}

/// Translate then turn about Y, X (pitch) and Z (roll).
pub fn pose_tilt(x: f64, y: f64, z: f64, yaw_deg: f64, pitch_x_deg: f64, roll_z_deg: f64) -> Mat4 {
    let mut m = rot_y(yaw_deg);
    m.multiply(&rot_x(pitch_x_deg));
    m.multiply(&rot_z(roll_z_deg));
    Mat4::mul(&translate(x, y, z), &m)
}

/// base followed by local (both rigid).
pub fn child(base: &Mat4, local: Mat4) -> Mat4 {
    Mat4::mul(base, &local)
}

/// World (x, z) of a local (x, z) offset turned by yaw_deg.
pub fn local_point(x: f64, z: f64, yaw_deg: f64, lx: f64, lz: f64) -> (f64, f64) {
    let rad = deg_to_rad(yaw_deg);
    let (s, c) = (rad.dsin(), rad.dcos());
    (x + c * lx + s * lz, z - s * lx + c * lz)
}

pub fn cam(eye: [f64; 3], target: [f64; 3], fov_y: f64) -> Camera {
    Camera::look_at(v3(eye[0], eye[1], eye[2]), v3(target[0], target[1], target[2]), fov_y, 0.08, 70.0)
}

pub fn frame_settings(environment: Environment, post: PostSettings, time: f32) -> FrameSettings {
    FrameSettings { environment, post, time, ..FrameSettings::default() }
}

pub fn paint(name: &'static str, srgb: [u8; 3], roughness: f32, metallic: f32) -> Arc<Material> {
    Arc::new(Material::new(name).base_color_srgb(srgb[0], srgb[1], srgb[2]).roughness(roughness).metallic(metallic))
}

/// What a prop is made of, for `paint_kind`: a flat colour given its
/// surface — the roughness's variation and a fine relief — so that chrome
/// reads as polished, steel as brushed, enamel as sprayed, rubber and foam as
/// themselves. The maps repeat every metre (the kit's meshes carry metre UVs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Chrome,
    Brushed,
    Enamel,
    /// enamel on steel, glossed: a door leaf that returns the room at grazing angles
    EnamelGloss,
    Galvanized,
    /// Steel gone to rust: matte, pitted, its colour the base under a mottling
    /// toward orange and brown, a third of it still metal
    RustedSteel,
    Rubber,
    Foam,
    Plastic,
    Glass,
}

/// A value noise in two dimensions over a cell of `scale` pixels: what a
/// mottling is made of, smooth and repeating nowhere in particular.
fn value_noise(x: f64, y: f64, scale: f64, seed: u64) -> f64 {
    let h = |ix: i64, iy: i64| {
        let mut v = (ix as u64).wrapping_mul(0x9E3779B97F4A7C15)
            ^ (iy as u64).wrapping_mul(0xC2B2AE3D27D4EB4F)
            ^ seed.wrapping_mul(0x165667B19E3779F9);
        v ^= v >> 29;
        v = v.wrapping_mul(0xBF58476D1CE4E5B9);
        v ^= v >> 32;
        (v >> 11) as f64 / (1u64 << 53) as f64
    };
    let (gx, gy) = (x / scale, y / scale);
    let (x0, y0) = (gx.floor() as i64, gy.floor() as i64);
    let (tx, ty) = (gx - gx.floor(), gy - gy.floor());
    let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let (a, b, c, d) = (h(x0, y0), h(x0 + 1, y0), h(x0, y0 + 1), h(x0 + 1, y0 + 1));
    (a * (1.0 - tx) + b * tx) * (1.0 - ty) + (c * (1.0 - tx) + d * tx) * ty
}

/// A prop's material by its kind: a 256 px base, normal and ORM map from the
/// seed, the colour as the base under a slow mottling, dirt in the relief's
/// recesses.
pub fn paint_kind(name: &'static str, srgb: [u8; 3], kind: Kind, seed: u64) -> Arc<Material> {
    use crate::rng::Rng;
    use engine::dmath::DMath;
    use engine::gfx::scene::Texture;
    const N: usize = 256;
    let mut r = Rng::new(seed ^ 0x9a17);
    let (rough0, metallic, bump) = match kind {
        Kind::Chrome => (0.05, 1.0, 0.25),
        Kind::Brushed => (0.14, 1.0, 0.8),
        Kind::Enamel => (0.2, 0.0, 0.5),
        Kind::EnamelGloss => (0.1, 0.0, 0.3),
        Kind::Galvanized => (0.45, 1.0, 0.4),
        Kind::RustedSteel => (0.82, 0.35, 1.3),
        Kind::Rubber => (0.86, 0.0, 0.8),
        Kind::Foam => (0.92, 0.0, 1.4),
        Kind::Plastic => (0.18, 0.0, 0.25),
        Kind::Glass => (0.04, 0.0, 0.0),
    };
    let (mut h, mut rough, mut base) = (vec![0f64; N * N], vec![rough0 as f64; N * N], vec![0u8; N * N * 4]);
    // spangle cells for galvanized steel: a feature point a cell, each cell its own sheen
    // (cells of 8 px: a 3 cm spangle, a few hundred a square metre)
    let cells: Vec<(f64, f64, f64)> = (0..256).map(|_| (r.f() * 16.0, r.f() * 16.0, (r.f() - 0.5) * 0.12)).collect();
    for y in 0..N {
        for x in 0..N {
            let i = y * N + x;
            let (fx, fy) = (x as f64, y as f64);
            // the relief is correlated, never white noise per pixel: a per-pixel
            // jitter scatters a reflection into glitter. Brushed: streaks along x,
            // a few pixels wide and long; chrome: broad smudges
            let streak = value_noise(0.0, fy, 1.5, seed ^ 0x61) - 0.5;
            let smudge = value_noise(fx, fy, 40.0, seed ^ 0x62) - 0.5;
            let (dh, dr) = match kind {
                Kind::Chrome => (smudge * 0.12 + (value_noise(fx * 3.0, fy * 3.0, 9.0, seed ^ 0x63) - 0.5) * 0.04, smudge * 0.03),
                Kind::Brushed => (streak * 0.5 + (value_noise(fx * 0.5, fy * 6.0, 2.0, seed ^ 0x64) - 0.5) * 0.1, streak * 0.12),
                Kind::Enamel | Kind::EnamelGloss | Kind::Plastic => {
                    // orange peel: low mounds a centimetre across, placed by noise (two
                    // sinusoids across a leaf made a moiré no photograph holds)
                    ((value_noise(fx, fy, 2.2, seed ^ 0x65) - 0.5) * 0.35 + (r.f() - 0.5) * 0.02, (r.f() - 0.5) * 0.03)
                }
                Kind::Galvanized => {
                    let (mut best, mut d1, mut d2) = (0usize, 1e9f64, 1e9f64);
                    for (k, c) in cells.iter().enumerate() {
                        let dx = (fx / 16.0 - c.0).abs().min(16.0 - (fx / 16.0 - c.0).abs());
                        let dy = (fy / 16.0 - c.1).abs().min(16.0 - (fy / 16.0 - c.1).abs());
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < d1 {
                            d2 = d1;
                            d1 = d;
                            best = k;
                        } else if d < d2 {
                            d2 = d;
                        }
                    }
                    ((-d2 + d1) * 0.5 + cells[best].2 * 0.1, cells[best].2 * 0.3 + if d2 - d1 < 0.08 { 0.06 } else { 0.0 })
                }
                // rust's pitting: shallow pits a few millimetres across, more where the mottling is orange
                Kind::RustedSteel => {
                    let pit = if r.f() < 0.06 { -(0.6 + r.f()) } else { (r.f() - 0.5) * 0.3 };
                    (pit, (r.f() - 0.5) * 0.1)
                }
                Kind::Rubber => ((r.f() - 0.5) * 0.5, (r.f() - 0.5) * 0.06),
                Kind::Foam => {
                    let c = ((fx * 0.9).dsin() * (fy * 0.9).dcos() * 0.5 + 0.5) * 0.6;
                    (c + (r.f() - 0.5) * 0.4, (r.f() - 0.5) * 0.04)
                }
                Kind::Glass => (0.0, 0.0),
            };
            h[i] += dh;
            rough[i] = (rough[i] + dr).clamp(0.02, 1.0);
            // the colour: the kind's own under a slow mottling (a thing made in one
            // colour is never one colour: sheets differ, a spray lands unevenly),
            // with a primer's fleck on enamel and a scuff on foam
            let mottle = (1.0
                + 0.07 * (value_noise(fx, fy, 90.0, seed ^ 0x77) - 0.5)
                + 0.04 * (value_noise(fx, fy, 23.0, seed ^ 0x78) - 0.5)) as f32;
            let mut col = [srgb[0] as f32 * mottle, srgb[1] as f32 * mottle, srgb[2] as f32 * mottle];
            if kind == Kind::RustedSteel {
                // the rust's bloom: patches of orange and brown over the dark steel
                let bloom = ((value_noise(fx, fy, 38.0, seed ^ 0x51) * 1.3 - 0.35).clamp(0.0, 1.0)) as f32;
                let rust = [168.0f32, 84.0, 34.0];
                let dark = [96.0f32, 60.0, 40.0];
                let tone = value_noise(fx, fy, 11.0, seed ^ 0x52) as f32;
                for k in 0..3 {
                    col[k] = col[k] * (1.0 - bloom) + (rust[k] * tone + dark[k] * (1.0 - tone)) * bloom;
                }
            }
            if (kind == Kind::Enamel || kind == Kind::EnamelGloss) && r.f() < 0.004 {
                col = [70.0, 68.0, 66.0];
            }
            if kind == Kind::Foam && r.f() < 0.02 {
                col = col.iter().map(|c| (c + 30.0).min(255.0)).collect::<Vec<_>>().try_into().unwrap();
            }
            base[i * 4..i * 4 + 3].copy_from_slice(&[(col[0] as u8).min(255), (col[1] as u8).min(255), (col[2] as u8).min(255)]);
            base[i * 4 + 3] = 255;
        }
    }
    let mut nrm = vec![0u8; N * N * 4];
    let mut orm = vec![0u8; N * N * 4];
    for y in 0..N {
        for x in 0..N {
            let i = y * N + x;
            let (hx, hy) = (h[y * N + (x + 1) % N] - h[y * N + (x + N - 1) % N], h[((y + 1) % N) * N + x] - h[((y + N - 1) % N) * N + x]);
            let n = Vec3::new(-hx * bump as f64, -hy * bump as f64, 1.0).normalized();
            nrm[i * 4..i * 4 + 3].copy_from_slice(&[
                ((n.x * 0.5 + 0.5) * 255.0) as u8,
                ((n.y * 0.5 + 0.5) * 255.0) as u8,
                ((n.z * 0.5 + 0.5) * 255.0) as u8,
            ]);
            nrm[i * 4 + 3] = 255;
            // the occlusion: dirt gathers in the relief's broad recesses, never on its
            // crests — the height smoothed over a few pixels, so the dirt pools rather
            // than speckles
            let mut smooth = 0.0;
            for dy in -2i64..=2 {
                for dx in -2i64..=2 {
                    smooth += h[((y as i64 + dy).rem_euclid(N as i64) as usize) * N + ((x as i64 + dx).rem_euclid(N as i64) as usize)];
                }
            }
            let recess = (-smooth / 25.0 * 1.8).clamp(0.0, 0.5);
            orm[i * 4..i * 4 + 3].copy_from_slice(&[((1.0 - recess) * 255.0) as u8, (rough[i] * 255.0) as u8, (metallic * 255.0) as u8]);
            orm[i * 4 + 3] = 255;
        }
    }
    let tex = |data: Vec<u8>, srgb_flag: bool| {
        let mut t = Texture::rgba8(N as u32, N as u32, data, srgb_flag);
        t.address = engine::gfx::scene::TextureAddress::Repeat;
        t.mipmaps = true;
        t.anisotropy = 8;
        Arc::new(t)
    };
    Arc::new(
        Material::new(name)
            .base_color_map(tex(base, true))
            .normal_map(tex(nrm, false), 1.0)
            .orm_map(tex(orm, false))
            .roughness(1.0)
            .metallic(1.0)
            .uv([1.0, 1.0], [0.0, 0.0]),
    )
}

/// A room probe for `FrameSettings::probe`: the scene rendered from `at`
/// six ways (a cube's faces, 90 degrees each, `size` a side) and laid into a
/// lat-long map twice as wide as tall, its colour divided by `scale` so a
/// blown panel keeps its height in eight bits — the renderer's own frames,
/// so the probe holds what a frame holds. Drawn with no probe and no planar
/// mirror of its own.
pub fn bake_probe(
    renderer: &mut engine::gfx::Renderer,
    scene: &engine::gfx::Scene,
    settings: &FrameSettings,
    at: [f64; 3],
    size: u32,
    scale: f32,
) -> Result<Arc<engine::gfx::scene::Texture>, String> {
    use engine::gfx::scene::{Texture, TextureAddress};
    let fwd: [[f64; 3]; 6] = [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let norm = |a: [f64; 3]| {
        let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        [a[0] / l, a[1] / l, a[2] / l]
    };
    // each face's frame as the engine's look-at lays it (frame.rs: right = f x up, up = right x f)
    let frames: Vec<([f64; 3], [f64; 3])> = fwd
        .iter()
        .map(|f| {
            let hint: [f64; 3] = if f[1].abs() > 0.99 { [0.0, 0.0, 1.0] } else { [0.0, 1.0, 0.0] };
            let right = norm(cross(*f, hint));
            (right, cross(right, *f))
        })
        .collect();
    let mut s = settings.clone();
    s.probe = None;
    s.planar = None;
    let target = renderer.create_target(size, size).map_err(|e| format!("probe target: {e:?}"))?;
    let mut faces = Vec::with_capacity(6);
    for f in fwd {
        let cam = Camera::look_at(v3(at[0], at[1], at[2]), v3(at[0] + f[0], at[1] + f[1], at[2] + f[2]), 90.0, 0.08, 80.0);
        renderer.render(scene, &cam, &s, target).map_err(|e| format!("probe face: {e:?}"))?;
        faces.push(renderer.read_target(target).map_err(|e| format!("probe read: {e:?}"))?);
    }
    let (w, h) = ((size * 4) as usize, (size * 2) as usize);
    let mut out = vec![0u8; w * h * 4];
    let sample = |img: &engine::gfx::ImageRgba, u: f32, v: f32| -> [f32; 3] {
        let (x, y) = ((u * size as f32 - 0.5).clamp(0.0, size as f32 - 1.001), (v * size as f32 - 0.5).clamp(0.0, size as f32 - 1.001));
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let px = |xx: usize, yy: usize| {
            let i = (yy * size as usize + xx) * 4;
            [img.data[i] as f32, img.data[i + 1] as f32, img.data[i + 2] as f32]
        };
        let (a, b) = (px(x0, y0), px(x0 + 1, y0));
        let (c, d) = (px(x0, y0 + 1), px(x0 + 1, y0 + 1));
        std::array::from_fn(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    };
    for y in 0..h {
        let phi = ((y as f64 + 0.5) / h as f64) * std::f64::consts::PI;
        for x in 0..w {
            let theta = ((x as f64 + 0.5) / w as f64) * std::f64::consts::TAU - std::f64::consts::PI;
            let d = [phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin()];
            let (fi, _) = fwd
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.iter().map(|v| v * v).sum::<f64>().total_cmp(&b.iter().map(|v| v * v).sum::<f64>()))
                .unwrap();
            let (right, up) = frames[fi];
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let z = dot(d, fwd[fi]).max(1e-6);
            let (s, t) = (dot(d, right) / z, dot(d, up) / z);
            let c = sample(&faces[fi], (0.5 + 0.5 * s) as f32, (0.5 - 0.5 * t) as f32);
            let i = (y * w + x) * 4;
            for k in 0..3 {
                // sRGB bytes to linear, divided by the scale: the shader scales it back
                let lin = {
                    let v = c[k] / 255.0;
                    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
                };
                // stored as sRGB bytes of the scaled linear value (the texture is
                // read as sRGB, so the sampler returns lin / scale)
                let v = (lin / scale).min(1.0);
                let stored = if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                out[i + k] = (stored * 255.0 + 0.5).min(255.0) as u8;
            }
            out[i + 3] = 255;
        }
    }
    let mut t = Texture::rgba8(w as u32, h as u32, out, true);
    t.address = TextureAddress::ClampToEdge;
    t.mipmaps = true;
    t.anisotropy = 8;
    Ok(Arc::new(t))
}

/// A self-lit surface (lamp shades, screens, signs, bulbs).
pub fn glow(name: &'static str, srgb: [u8; 3], strength: f32) -> Arc<Material> {
    Arc::new(
        Material::new(name).base_color_srgb(srgb[0], srgb[1], srgb[2]).roughness(0.45).emissive_srgb(srgb[0], srgb[1], srgb[2], strength),
    )
}
