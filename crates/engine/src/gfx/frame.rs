//! Backend-neutral frame preparation: camera matrices, frustum culling, light
//! packing, shadow matrices and particle lists. A backend should not need to know
//! the scene graph, the game or any platform API to draw a `RenderFrame`.

use super::scene::*;
use crate::dmath::DMath;
use crate::math::{Mat4, Vec3};

pub type Mat4f = [f32; 16];

/// Maximum local (point + spot) lights uploaded in one frame.
pub const MAX_LOCAL_LIGHTS: usize = 64;
/// Maximum directional lights.
pub const MAX_SUNS: usize = 4;
/// Maximum shadow maps (spot lights only).
pub const MAX_SHADOWS: usize = 4;
/// Screen tile edge in pixels for the tile-clustered light grid.
pub const TILE_SIZE: u32 = 16;
/// Maximum local lights written into one tile.
pub const MAX_LIGHTS_PER_TILE: usize = 32;
/// Words per tile cell in the grid buffer: one count followed by light indices.
pub const TILE_STRIDE: usize = MAX_LIGHTS_PER_TILE + 1;

/// A perspective camera, right-handed, Y up. `fov_y` is the vertical field of view in degrees.
#[derive(Clone, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f64,
    pub near: f64,
    pub far: f64,
}

impl Camera {
    pub fn look_at(eye: Vec3, target: Vec3, fov_y: f64, near: f64, far: f64) -> Camera {
        Camera { eye, target, up: Vec3::new(0.0, 1.0, 0.0), fov_y, near, far }
    }

    pub fn with_up(mut self, up: Vec3) -> Camera {
        self.up = up;
        self
    }

    pub fn with_eye(mut self, eye: Vec3) -> Camera {
        self.eye = eye;
        self
    }

    pub fn with_target(mut self, target: Vec3) -> Camera {
        self.target = target;
        self
    }
}

/// Place lighting: ambient hemisphere, background and world-space volumetric fog.
#[derive(Clone, Debug)]
pub struct Environment {
    pub ambient_sky: [f32; 3],
    pub ambient_ground: [f32; 3],
    pub ambient_intensity: f32,
    /// Linear colour drawn where nothing is hit (before exposure and tonemap).
    pub background: [f32; 3],
    pub fog_color: [f32; 3],
    /// Extinction per metre for world-space fog; zero disables it.
    pub fog_density: f32,
    /// Henyey-Greenstein anisotropy, -0.9..0.9 (positive scatters forward).
    pub fog_anisotropy: f32,
    pub fog_max_distance: f32,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            ambient_sky: [0.10, 0.12, 0.16],
            ambient_ground: [0.04, 0.035, 0.03],
            ambient_intensity: 0.45,
            background: [0.004, 0.005, 0.007],
            fog_color: [0.035, 0.045, 0.06],
            fog_density: 0.018,
            fog_anisotropy: 0.55,
            fog_max_distance: 30.0,
        }
    }
}

/// Post-processing controls: exposure, bloom, grading, SSR and SSAO.
#[derive(Clone, Debug)]
pub struct PostSettings {
    pub exposure: f32,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub vignette: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// -1 cool .. 0 neutral .. +1 warm.
    pub temperature: f32,
    pub ssr_intensity: f32,
    pub ssao_radius: f32,
    pub ssao_intensity: f32,
}

impl Default for PostSettings {
    fn default() -> Self {
        PostSettings {
            exposure: 1.0,
            bloom_intensity: 0.35,
            bloom_threshold: 0.9,
            vignette: 0.32,
            contrast: 1.04,
            saturation: 1.0,
            temperature: 0.05,
            ssr_intensity: 0.8,
            ssao_radius: 0.5,
            ssao_intensity: 1.0,
        }
    }
}

/// Per-frame settings: feature switches, environment, post controls and particle time.
#[derive(Clone, Debug)]
pub struct FrameSettings {
    pub environment: Environment,
    pub post: PostSettings,
    pub time: f32,
    pub shadows: bool,
    pub ssao: bool,
    pub ssr: bool,
    pub volumetric_fog: bool,
    /// Shadow map edge in pixels; clamped to 256..=4096 by the backend.
    pub shadow_resolution: u32,
}

impl Default for FrameSettings {
    fn default() -> Self {
        FrameSettings {
            environment: Environment::default(),
            post: PostSettings::default(),
            time: 0.0,
            shadows: true,
            ssao: true,
            ssr: true,
            volumetric_fog: true,
            shadow_resolution: 1024,
        }
    }
}

/// Camera data as the shaders consume it. Matrices are column-major f32, clip
/// depth is 0..1 (Metal / Vulkan / wgpu convention).
#[derive(Clone, Copy, Debug)]
pub struct CameraFrame {
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub view: Mat4f,
    pub proj: Mat4f,
    pub inv_view: Mat4f,
    pub inv_proj: Mat4f,
    pub view_proj: Mat4f,
    pub inv_view_proj: Mat4f,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub tan_half_fov: f32,
    pub aspect: f32,
}

/// One local light packed for the tile-clustered lighting shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuLight {
    /// xyz: world position, w: range in metres.
    pub pos_radius: [f32; 4],
    /// rgb: linear colour times intensity.
    pub color_intensity: [f32; 4],
    /// xyz: direction the light points (spot), w: cosine of the outer cone angle (1 for point).
    pub dir_outer: [f32; 4],
    /// x: cosine of inner cone angle, y: kind (0 point, 1 spot), z: shadow slot (-1 none), w: unused.
    pub spot_shadow: [f32; 4],
}

/// A directional light packed for shaders. `dir` points from the scene toward the light.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuSun {
    pub dir: [f32; 4],
    pub color_intensity: [f32; 4],
}

/// A shadow-casting spot light: its light-space view-projection and the slot it owns.
#[derive(Clone, Copy, Debug)]
pub struct ShadowFrame {
    pub light_index: usize,
    pub view_proj: Mat4f,
    pub eye: [f32; 3],
}

/// Packed lights of one frame.
#[derive(Clone, Debug, Default)]
pub struct LightFrame {
    pub local: Vec<GpuLight>,
    pub suns: Vec<GpuSun>,
    pub shadows: Vec<ShadowFrame>,
}

/// One visible draw, with matrices already converted to f32.
#[derive(Clone, Copy)]
pub struct DrawItem<'a> {
    pub mesh: &'a Mesh,
    pub material: &'a Material,
    /// Column-major 4x4 model matrix.
    pub model: Mat4f,
    /// Column-major 3x3 inverse-transpose normal matrix (9 floats).
    pub normal: [f32; 9],
    pub cast_shadow: bool,
}

/// Everything a backend needs to draw one frame.
pub struct RenderFrame<'a> {
    pub camera: CameraFrame,
    pub settings: &'a FrameSettings,
    pub width: u32,
    pub height: u32,
    pub tiles_x: u32,
    pub tiles_y: u32,
    pub items: Vec<DrawItem<'a>>,
    pub lights: LightFrame,
    pub particles: Vec<&'a ParticleSystem>,
}

/// Per-frame counters and wall-clock time reported by a backend.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    pub frame_ms: f64,
    pub draw_calls: u32,
    pub triangles: u64,
    pub lights: u32,
    pub shadow_maps: u32,
    pub particles: u32,
    pub passes: u32,
}

fn normalize(v: Vec3) -> Vec3 {
    let mut n = v;
    if n.length_sq() == 0.0 {
        Vec3::new(0.0, 0.0, -1.0)
    } else {
        n.normalize();
        n
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
}

/// Right-handed look-at view matrix (camera looks down -Z), column-major.
fn view_matrix(eye: Vec3, f: Vec3, up_hint: Vec3) -> Mat4 {
    let f = normalize(f);
    let mut right = cross(f, up_hint);
    if right.length_sq() < 1e-10 {
        right = cross(f, Vec3::new(0.0, 0.0, 1.0));
    }
    let right = normalize(right);
    let up = cross(right, f);
    let e = [0.0; 16];
    let mut m = Mat4 { e };
    m.e[0] = right.x;
    m.e[1] = up.x;
    m.e[2] = -f.x;
    m.e[3] = 0.0;
    m.e[4] = right.y;
    m.e[5] = up.y;
    m.e[6] = -f.y;
    m.e[7] = 0.0;
    m.e[8] = right.z;
    m.e[9] = up.z;
    m.e[10] = -f.z;
    m.e[11] = 0.0;
    m.e[12] = -dot(right, eye);
    m.e[13] = -dot(up, eye);
    m.e[14] = dot(f, eye);
    m.e[15] = 1.0;
    m
}

/// Right-handed perspective projection onto clip depth 0..1, column-major.
fn perspective_matrix(fov_y_deg: f64, aspect: f64, near: f64, far: f64) -> Mat4 {
    let f = 1.0 / (fov_y_deg.to_radians() * 0.5).dtan();
    let mut m = Mat4::IDENTITY;
    m.e[0] = f / aspect;
    m.e[5] = f;
    m.e[10] = far / (near - far);
    m.e[11] = -1.0;
    m.e[14] = near * far / (near - far);
    m.e[15] = 0.0;
    m
}

/// Column-major inverse-transpose of the upper-left 3x3 of `m`.
fn normal_matrix(m: &Mat4) -> [f32; 9] {
    let c0 = Vec3::new(m.e[0], m.e[1], m.e[2]);
    let c1 = Vec3::new(m.e[4], m.e[5], m.e[6]);
    let c2 = Vec3::new(m.e[8], m.e[9], m.e[10]);
    let c12 = cross(c1, c2);
    let det = dot(c0, c12);
    if det.abs() < 1e-12 {
        return [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    }
    let n0 = Vec3::new(c12.x / det, c12.y / det, c12.z / det);
    let c20 = cross(c2, c0);
    let n1 = Vec3::new(c20.x / det, c20.y / det, c20.z / det);
    let c01 = cross(c0, c1);
    let n2 = Vec3::new(c01.x / det, c01.y / det, c01.z / det);
    [n0.x as f32, n0.y as f32, n0.z as f32, n1.x as f32, n1.y as f32, n1.z as f32, n2.x as f32, n2.y as f32, n2.z as f32]
}

/// Six world-space frustum planes (a, b, c, d) from a clip matrix whose depth is 0..1.
fn frustum_planes(vp: &Mat4) -> [[f64; 4]; 6] {
    let row = |r: usize| [vp.e[r], vp.e[4 + r], vp.e[8 + r], vp.e[12 + r]];
    let (x, y, z, w) = (row(0), row(1), row(2), row(3));
    let add = |a: [f64; 4], b: [f64; 4], s: f64| [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2], a[3] + s * b[3]];
    [add(w, x, 1.0), add(w, x, -1.0), add(w, y, 1.0), add(w, y, -1.0), z, add(w, z, -1.0)]
}

/// World-space bounding sphere of a mesh under an instance transform: the
/// centre moves with the model matrix and the radius scales with its largest axis.
fn world_bounds(model: &Mat4, center: [f32; 3], radius: f32) -> ([f32; 3], f32) {
    let (cx, cy, cz) = (center[0] as f64, center[1] as f64, center[2] as f64);
    let wx = model.e[0] * cx + model.e[4] * cy + model.e[8] * cz + model.e[12];
    let wy = model.e[1] * cx + model.e[5] * cy + model.e[9] * cz + model.e[13];
    let wz = model.e[2] * cx + model.e[6] * cy + model.e[10] * cz + model.e[14];
    let sx = Vec3::new(model.e[0], model.e[1], model.e[2]).length_sq();
    let sy = Vec3::new(model.e[4], model.e[5], model.e[6]).length_sq();
    let sz = Vec3::new(model.e[8], model.e[9], model.e[10]).length_sq();
    let scale = sx.max(sy).max(sz).sqrt() as f32;
    ([wx as f32, wy as f32, wz as f32], radius * scale)
}

fn sphere_visible(vp: &Mat4, center: [f32; 3], radius: f32) -> bool {
    if radius <= 0.0 {
        return true;
    }
    let (cx, cy, cz, r) = (center[0] as f64, center[1] as f64, center[2] as f64, radius as f64);
    for p in frustum_planes(vp) {
        let len = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if p[0] * cx + p[1] * cy + p[2] * cz + p[3] < -r * len {
            return false;
        }
    }
    true
}

impl Scene {
    /// Prepare a frame for the backend: matrices, culling, packed lights, shadow
    /// matrices, tile counts and particle references. Pure CPU work, deterministic
    /// given the scene, camera and settings.
    pub fn prepare<'a>(&'a self, camera: &Camera, settings: &'a FrameSettings, width: u32, height: u32) -> RenderFrame<'a> {
        let f = normalize(sub(camera.target, camera.eye));
        let mut right = cross(f, camera.up);
        if right.length_sq() < 1e-10 {
            right = Vec3::new(1.0, 0.0, 0.0);
        }
        let right = normalize(right);
        let up = cross(right, f);
        let aspect = width as f64 / height.max(1) as f64;
        let view = view_matrix(camera.eye, f, camera.up);
        let proj = perspective_matrix(camera.fov_y, aspect, camera.near, camera.far);
        let view_proj = Mat4::mul(&proj, &view);
        let inv_view = view.inverted();
        let inv_proj = proj.inverted();
        let inv_view_proj = view_proj.inverted();
        let tan_half = (camera.fov_y.to_radians() * 0.5).dtan() as f32;
        let cam = CameraFrame {
            eye: [camera.eye.x as f32, camera.eye.y as f32, camera.eye.z as f32],
            right: [right.x as f32, right.y as f32, right.z as f32],
            up: [up.x as f32, up.y as f32, up.z as f32],
            view: view.to_f32(),
            proj: proj.to_f32(),
            inv_view: inv_view.to_f32(),
            inv_proj: inv_proj.to_f32(),
            view_proj: view_proj.to_f32(),
            inv_view_proj: inv_view_proj.to_f32(),
            fov_y: camera.fov_y as f32,
            near: camera.near as f32,
            far: camera.far as f32,
            tan_half_fov: tan_half,
            aspect: aspect as f32,
        };

        // Items: keep visible instances whose bounds sphere is inside the frustum.
        let mut items = Vec::with_capacity(self.instances.len());
        for inst in &self.instances {
            if !inst.visible || inst.mesh.vertices.is_empty() || inst.mesh.indices.is_empty() {
                continue;
            }
            let (center, radius) = world_bounds(&inst.model, inst.mesh.bounds_center, inst.mesh.bounds_radius);
            if !sphere_visible(&view_proj, center, radius) {
                continue;
            }
            items.push(DrawItem {
                mesh: &inst.mesh,
                material: &inst.material,
                model: inst.model.to_f32(),
                normal: normal_matrix(&inst.model),
                cast_shadow: inst.cast_shadow,
            });
        }
        // Stable, deterministic order: opaque by material id then mesh id then name.
        items.sort_by(|a, b| {
            a.material
                .id
                .cmp(&b.material.id)
                .then(a.mesh.id.cmp(&b.mesh.id))
                .then_with(|| a.material.name.cmp(&b.material.name))
        });

        // Lights: directional first, then local; shadow slots go to the first
        // shadow-casting spots in scene order.
        let mut lights = LightFrame::default();
        for l in &self.lights {
            if l.intensity <= 0.0 {
                continue;
            }
            let color_intensity = [l.color[0] * l.intensity, l.color[1] * l.intensity, l.color[2] * l.intensity, 0.0];
            match &l.kind {
                LightKind::Directional { direction } => {
                    if lights.suns.len() >= MAX_SUNS {
                        continue;
                    }
                    let d = normalize(*direction);
                    let to_light = Vec3::new(-d.x, -d.y, -d.z);
                    lights.suns.push(GpuSun {
                        dir: [to_light.x as f32, to_light.y as f32, to_light.z as f32, 0.0],
                        color_intensity,
                    });
                }
                LightKind::Point => {
                    if lights.local.len() >= MAX_LOCAL_LIGHTS {
                        continue;
                    }
                    let p = l.position;
                    lights.local.push(GpuLight {
                        pos_radius: [p.x as f32, p.y as f32, p.z as f32, l.range.max(0.01)],
                        color_intensity,
                        dir_outer: [0.0, -1.0, 0.0, 1.0],
                        spot_shadow: [1.0, 0.0, -1.0, 0.0],
                    });
                }
                LightKind::Spot { direction, inner_deg, outer_deg } => {
                    if lights.local.len() >= MAX_LOCAL_LIGHTS {
                        continue;
                    }
                    let d = normalize(*direction);
                    let outer = outer_deg.clamp(1.0, 88.0) as f64;
                    let inner = (*inner_deg as f64).clamp(0.0, outer);
                    let cos_outer = outer.to_radians().dcos() as f32;
                    let cos_inner = inner.to_radians().dcos() as f32;
                    let p = l.position;
                    let slot = if l.casts_shadow && settings.shadows && lights.shadows.len() < MAX_SHADOWS {
                        let s = lights.shadows.len();
                        let up_hint = if d.y.abs() > 0.99 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
                        let sv = view_matrix(p, d, up_hint);
                        let sp = perspective_matrix((outer * 2.0 + 2.0).min(170.0), 1.0, 0.05, l.range.max(1.0) as f64);
                        let svp = Mat4::mul(&sp, &sv);
                        lights.shadows.push(ShadowFrame {
                            light_index: lights.local.len(),
                            view_proj: svp.to_f32(),
                            eye: [p.x as f32, p.y as f32, p.z as f32],
                        });
                        s as f32
                    } else {
                        -1.0
                    };
                    lights.local.push(GpuLight {
                        pos_radius: [p.x as f32, p.y as f32, p.z as f32, l.range.max(0.01)],
                        color_intensity,
                        dir_outer: [d.x as f32, d.y as f32, d.z as f32, cos_outer],
                        spot_shadow: [cos_inner, 1.0, slot, 0.0],
                    });
                }
            }
        }

        let particles: Vec<&ParticleSystem> = self.particles.iter().filter(|p| p.count > 0).collect();
        let tiles_x = width.div_ceil(TILE_SIZE).max(1);
        let tiles_y = height.div_ceil(TILE_SIZE).max(1);
        RenderFrame { camera: cam, settings, width, height, tiles_x, tiles_y, items, lights, particles }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Geo, Geometry};

    fn triangle_mesh() -> std::sync::Arc<Mesh> {
        let mut g = Geometry::default();
        g.position = vec![-1.0, -1.0, 0.0, 1.0, -1.0, 0.0, 0.0, 1.0, 0.0];
        g.normal = vec![0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        g.uv = vec![0.0, 0.0, 1.0, 0.0, 0.5, 1.0];
        g.index = Some(vec![0, 1, 2]);
        std::sync::Arc::new(Mesh::from_geo(&Geo::from_geometry(g)))
    }

    fn transform(x: f64, y: f64, z: f64) -> Mat4 {
        let mut m = Mat4::IDENTITY;
        m.make_translation(x, y, z);
        m
    }

    #[test]
    fn camera_projects_its_target_to_ndc_centre_with_depth_zero_to_one() {
        let scene = Scene::new();
        let settings = FrameSettings::default();
        let cam = Camera::look_at(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 0.0), 60.0, 0.1, 100.0);
        let f = scene.prepare(&cam, &settings, 1280, 800);
        let vp = Mat4 { e: f.camera.view_proj.map(|v| v as f64) };
        let mut p = Vec3::new(0.0, 0.0, 0.0);
        p.apply_matrix4(&vp);
        assert!(p.x.abs() < 1e-5 && p.y.abs() < 1e-5, "centre: {p:?}");
        assert!(p.z > 0.9 && p.z < 1.0, "a point 5 m ahead must map inside 0..1 depth, got {}", p.z);
        // Near and far planes are the ends of the 0..1 depth range.
        let mut near_pt = Vec3::new(0.0, 0.0, 5.0 - 0.1);
        near_pt.apply_matrix4(&vp);
        assert!(near_pt.z.abs() < 0.02, "near plane depth near 0, got {}", near_pt.z);
        let mut far_pt = Vec3::new(0.0, 0.0, 5.0 - 100.0);
        far_pt.apply_matrix4(&vp);
        assert!((far_pt.z - 1.0).abs() < 0.02, "far plane depth near 1, got {}", far_pt.z);
        // A point at z = 0 (5 m away) must have positive depth and be visible.
        assert!(sphere_visible(&vp, [0.0, 0.0, 0.0], 0.1));
        assert!(!sphere_visible(&vp, [0.0, 0.0, 20.0], 0.1), "behind the camera is culled");
    }

    #[test]
    fn prepare_culls_behind_the_camera_and_sorts_deterministically() {
        let mesh = triangle_mesh();
        let mat = std::sync::Arc::new(Material::new("a"));
        let mut scene = Scene::new();
        scene.add(mesh.clone(), mat.clone(), transform(0.0, 0.0, 0.0));
        scene.add(mesh.clone(), mat.clone(), transform(0.0, 0.0, 20.0));
        scene.add(mesh.clone(), mat, transform(0.0, 0.0, -2.0));
        let settings = FrameSettings::default();
        let cam = Camera::look_at(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 0.0), 60.0, 0.1, 100.0);
        let f = scene.prepare(&cam, &settings, 64, 64);
        assert_eq!(f.items.len(), 2, "the instance behind the camera is culled");
        assert_eq!(f.tiles_x, 4);
        assert_eq!(f.tiles_y, 4);
        let f2 = scene.prepare(&cam, &settings, 64, 64);
        let ids: Vec<_> = f.items.iter().map(|i| i.mesh.id).collect();
        let ids2: Vec<_> = f2.items.iter().map(|i| i.mesh.id).collect();
        assert_eq!(ids, ids2);
    }

    #[test]
    fn lights_pack_with_shadow_slots_only_for_shadowed_spots() {
        let mut scene = Scene::new();
        scene.add_light(Light::point(Vec3::new(0.0, 1.0, 0.0), [1.0; 3], 4.0, 8.0));
        scene.add_light(
            Light::spot(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 0.0, 0.0), [1.0, 0.9, 0.8], 10.0, 12.0, 20.0, 35.0)
                .with_shadow(true),
        );
        scene.add_light(Light::directional(Vec3::new(0.0, -1.0, 0.0), [0.5; 3], 0.2));
        let settings = FrameSettings::default();
        let cam = Camera::look_at(Vec3::new(0.0, 1.0, 5.0), Vec3::ZERO, 60.0, 0.1, 100.0);
        let f = scene.prepare(&cam, &settings, 256, 256);
        assert_eq!(f.lights.local.len(), 2);
        assert_eq!(f.lights.suns.len(), 1);
        assert_eq!(f.lights.shadows.len(), 1);
        assert_eq!(f.lights.local[0].spot_shadow[2], -1.0);
        assert_eq!(f.lights.local[1].spot_shadow[1], 1.0);
        assert_eq!(f.lights.local[1].spot_shadow[2], 0.0);
        let shadows_off = FrameSettings { shadows: false, ..FrameSettings::default() };
        let f2 = scene.prepare(&cam, &shadows_off, 256, 256);
        assert!(f2.lights.shadows.is_empty());
        assert_eq!(f2.lights.local[1].spot_shadow[2], -1.0);
    }

    #[test]
    fn normal_matrix_handles_uniform_scale() {
        let mut m = Mat4::IDENTITY;
        m.make_translation(3.0, 0.0, 0.0);
        m.e[0] = 2.0;
        m.e[5] = 2.0;
        m.e[10] = 2.0;
        let n = normal_matrix(&m);
        let expect = 0.5f32;
        for (k, v) in [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0].iter().enumerate() {
            assert!((n[k] - v * expect).abs() < 1e-5, "entry {k}: {} vs {}", n[k], v * expect);
        }
    }
}
