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

/// A self-lit surface (lamp shades, screens, signs, bulbs).
pub fn glow(name: &'static str, srgb: [u8; 3], strength: f32) -> Arc<Material> {
    Arc::new(
        Material::new(name).base_color_srgb(srgb[0], srgb[1], srgb[2]).roughness(0.45).emissive_srgb(srgb[0], srgb[1], srgb[2], strength),
    )
}
