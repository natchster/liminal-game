//! Backend-neutral frame preparation: camera matrices, frustum culling, light
//! packing, shadow matrices and particle lists. A backend should not need to know
//! the scene graph, the game or any platform API to draw a `RenderFrame`.

use super::scene::*;
use crate::dmath::DMath;
use crate::math::{Mat4, Vec3};
use std::sync::Arc;

pub type Mat4f = [f32; 16];

/// Maximum local (point + spot) lights uploaded in one frame (the game's
/// legacy-style scenes can hold hundreds: the tunnel's corridor is ~700).
pub const MAX_LOCAL_LIGHTS: usize = 1024;
/// Maximum directional lights.
pub const MAX_SUNS: usize = 4;
/// Maximum shadow maps (spot lights only).
pub const MAX_SHADOWS: usize = 4;
/// Screen tile edge in pixels for the tile-clustered light grid.
pub const TILE_SIZE: u32 = 16;
/// Maximum local lights written into one tile (the legacy renderer's per-draw
/// list held 96 nearest lights).
pub const MAX_LIGHTS_PER_TILE: usize = 96;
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
    /// Focal-length multiplier applied on top of the vertical field of view.
    pub zoom: f64,
    /// Horizontal/vertical aspect ratio; None uses the render target's.
    pub aspect: Option<f64>,
}

impl Camera {
    pub fn look_at(eye: Vec3, target: Vec3, fov_y: f64, near: f64, far: f64) -> Camera {
        Camera { eye, target, up: Vec3::new(0.0, 1.0, 0.0), fov_y, near, far, zoom: 1.0, aspect: None }
    }

    pub fn with_zoom(mut self, zoom: f64) -> Camera {
        self.zoom = zoom;
        self
    }

    pub fn with_aspect(mut self, aspect: Option<f64>) -> Camera {
        self.aspect = aspect;
        self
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
    /// Extra constant ambient light (the game's ambient light nodes), added
    /// before the hemisphere term in the legacy surface model.
    pub ambient: [f32; 3],
    /// Direction (not normalised: the game scales it by the light's height) of
    /// the hemisphere light's sky hemisphere.
    pub hemisphere_dir: [f32; 3],
    /// The game's precomputed light map and floor/corner occlusion settings.
    pub light_map: Option<LightMapSettings>,
}

/// Settings of the legacy local light map ("LL"): a painted grid encoding light,
/// openness, ceiling/floor presence and floor height, sampled in the lighting pass.
#[derive(Clone, Debug)]
pub struct LightMapSettings {
    pub texture: Option<Arc<Texture>>,
    pub on: bool,
    pub grid: [f32; 4],
    pub scale: f32,
    pub amb_d: [f32; 3],
    pub sky_d: [f32; 3],
    pub gnd_d: [f32; 3],
    pub fog_lit: [f32; 3],
    pub fog_ratio: f32,
    pub floor_occlusion: f32,
    pub floor_base: f32,
    pub floor_step: f32,
    pub floor_gaps: bool,
    pub corner_occlusion: f32,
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
            ambient: [0.0; 3],
            hemisphere_dir: [0.0, 1.0, 0.0],
            light_map: None,
        }
    }
}

/// Which shading pipeline the backend runs for this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FrameStyle {
    /// The engine's deferred PBR pipeline (demo app, gfx tests).
    #[default]
    Pbr,
    /// The game's legacy-compatible surface model: deferred lit surfaces plus
    /// a forward pass for transparents, sprites, points and lines, the game's
    /// surface patches, light map, exponential-squared fog, grade and CSS filter.
    Legacy,
}

/// The filmic transform the PBR composite ends in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToneCurve {
    /// The ACES fit the PBR style has always used.
    #[default]
    Aces,
    /// AgX: holds hue in bright colour (sodium, fluorescent, skylight) where
    /// the ACES fit drives it toward white; the reference film engine's
    /// transform (Sobotka). Applied in display-linear light, the grade follows.
    AgX,
}

/// Post-processing controls: exposure, bloom, grading, SSR and SSAO.
#[derive(Clone, Debug)]
pub struct PostSettings {
    pub exposure: f32,
    pub bloom_intensity: f32,
    pub bloom_threshold: f32,
    pub vignette: f32,
    /// Film grain as a share of the frame's range (0 none, 0.03 a fine film):
    /// a clean frame reads as CG; a little noise reads as a photograph.
    pub grain: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// -1 cool .. 0 neutral .. +1 warm.
    pub temperature: f32,
    pub tone: ToneCurve,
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
            grain: 0.0,
            contrast: 1.04,
            saturation: 1.0,
            temperature: 0.05,
            tone: ToneCurve::Aces,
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
    /// A flat water to mirror: a world plane `[nx, ny, nz, d]` (n unit, pointing
    /// to the camera's side; `dot(n, p) + d = 0` on it). The backend renders the
    /// mirrored scene (the camera under the surface, its near plane on the water)
    /// at half resolution before the frame, and a water surface reflects it.
    pub planar: Option<[f32; 4]>,
    /// The water's phase in turns (a wave-packed surface's parts are blended
    /// by it in the vertex stage) and its ripples' drift in uv a second.
    pub water_phase: f32,
    pub water_drift: [f32; 2],
    /// Ripples on the water, at most eight: (x, z, age 0..1, amplitude in
    /// metres). A ring wave spreading from a thing that floats: the water's own
    /// surface, bent in the water pass, not a thing drawn on it.
    pub ripples: Vec<[f32; 4]>,
    /// A room probe: a lat-long map of the place as lit (baked once by the
    /// set, from the renderer's own frames), and the scale it was stored at
    /// (its colour divided by it, so a blown panel keeps its height in eight
    /// bits). Every glossy surface's reflection takes it in place of the
    /// hemisphere in the PBR lighting; the legacy path does not read it.
    pub probe: Option<(Arc<Texture>, f32)>,
    pub volumetric_fog: bool,
    /// Shadow map edge in pixels; clamped to 256..=4096 by the backend.
    pub shadow_resolution: u32,
    /// How far the shadow filter's 3 x 3 taps spread, in texels of the map
    /// (1.5: soft; 0.35: a sun's edge). The game's frames are made at 1.5.
    pub shadow_softness: f32,
    pub style: FrameStyle,
    /// CSS colour-filter matrices applied to the displayed 3D colour (up to four
    /// 3x4 row-major affine matrices, each result clamped to 0..1).
    pub scene_filter: Vec<[f32; 12]>,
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
            planar: None,
            water_phase: 0.0,
            water_drift: [0.0, 0.0],
            ripples: Vec::new(),
            probe: None,
            volumetric_fog: true,
            shadow_resolution: 1024,
            shadow_softness: 1.5,
            style: FrameStyle::Pbr,
            scene_filter: Vec::new(),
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
    /// x: legacy decay exponent, y: legacy cut-off distance (0 none), z/w unused.
    pub extra: [f32; 4],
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
    /// The caustic webs the local lights throw (at most four): the map and its
    /// world repeat; a light's `extra.z` names its slot, -1 none.
    pub caustics: Vec<(Arc<Texture>, f32)>,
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
    /// Index into `RenderFrame::materials` for the legacy G-buffer's material table.
    pub material_slot: u32,
    /// Legacy wear-by-use: handled, chips, floor height, instance-wear flag.
    pub use_wear: [f32; 4],
    /// Sprite anchor in 0..1 (default 0.5, 0.5).
    pub sprite_center: [f32; 2],
    /// Caller draw-order key (legacy style keeps its order).
    pub order: u64,
    /// World-space bounding sphere (culling and forward light-list selection).
    pub bounds_center: [f64; 3],
    pub bounds_radius: f64,
}

/// One visible instanced batch (many copies of a mesh + material).
#[derive(Clone, Copy)]
pub struct BatchItem<'a> {
    pub mesh: &'a Mesh,
    pub material: &'a Material,
    /// Node model matrix (column-major).
    pub model: Mat4f,
    /// Column-major 3x3 inverse-transpose normal matrix of `model`.
    pub normal: [f32; 9],
    pub instances: &'a InstanceBatchData,
    pub cast_shadow: bool,
    pub material_slot: u32,
    pub use_wear: [f32; 4],
    /// Caller draw-order key (legacy style keeps its order).
    pub order: u64,
    /// World-space bounding sphere (forward light-list selection).
    pub bounds_center: [f64; 3],
    pub bounds_radius: f64,
}

/// Everything a backend needs to draw one frame.
pub struct RenderFrame<'a> {
    pub camera: CameraFrame,
    pub settings: &'a FrameSettings,
    pub width: u32,
    pub height: u32,
    pub tiles_x: u32,
    pub tiles_y: u32,
    /// Opaque draws (the deferred G-buffer).
    pub items: Vec<DrawItem<'a>>,
    /// Opaque instanced batches.
    pub batches: Vec<BatchItem<'a>>,
    /// Transparent / forward-pass draws, sorted back to front.
    pub forward: Vec<DrawItem<'a>>,
    /// Transparent / forward-pass instanced batches, sorted back to front.
    pub forward_batches: Vec<BatchItem<'a>>,
    /// Materials of the opaque draws (indexed by `material_slot`).
    pub materials: Vec<&'a Material>,
    pub lights: LightFrame,
    pub particles: Vec<&'a ParticleSystem>,
}

/// Per-frame counters and timings reported by a backend.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameStats {
    /// Wall-clock time of the backend's whole frame, in milliseconds.
    pub frame_ms: f64,
    /// GPU execution time in milliseconds when the backend reports it (Metal
    /// command-buffer start/end); zero when unavailable.
    pub gpu_ms: f64,
    pub draw_calls: u32,
    pub triangles: u64,
    pub points: u64,
    pub lines: u64,
    pub lights: u32,
    pub shadow_maps: u32,
    pub particles: u32,
    pub passes: u32,
    pub programs: u32,
}

/// The slot a light's caustic web takes (-1 none): at most four a frame.
fn caustic_slot(lights: &mut LightFrame, l: &Light) -> f32 {
    match &l.caustics {
        Some(tex) if lights.caustics.len() < 4 => {
            let k = lights.caustics.len();
            lights.caustics.push((tex.clone(), l.caustic_repeat));
            k as f32
        }
        _ => -1.0,
    }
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
/// The camera's matrices from its axes (column-major, clip depth 0..1).
fn camera_frame(camera: &Camera, f: Vec3, right: Vec3, up: Vec3, aspect: f64) -> CameraFrame {
    let view = view_matrix(camera.eye, f, camera.up);
    let proj = perspective_matrix(camera.fov_y, aspect, camera.near, camera.far, camera.zoom);
    let view_proj = Mat4::mul(&proj, &view);
    let inv_view = view.inverted();
    let inv_proj = proj.inverted();
    let inv_view_proj = view_proj.inverted();
    let tan_half = ((camera.fov_y.to_radians() * 0.5).dtan() / camera.zoom.max(1e-9)) as f32;
    CameraFrame {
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
    }
}

impl CameraFrame {
    /// This camera mirrored in a world plane `[nx, ny, nz, d]` (n unit, pointing to
    /// this camera's side; `dot(n, p) + d = 0` on it), its near plane laid on the
    /// plane (oblique clipping, Lengyel 2005): what a flat water reflects, seen
    /// from under its surface, with nothing below the surface drawn. The winding
    /// is the mirror's: a backend draws the reflection without culling.
    pub fn mirrored(&self, plane: [f64; 4]) -> CameraFrame {
        let [nx, ny, nz, d] = plane;
        let f64m = |m: &Mat4f| Mat4 { e: std::array::from_fn(|i| m[i] as f64) };
        let view = f64m(&self.view);
        let proj = f64m(&self.proj);
        // the reflection about the plane: p' = p - 2 (n.p + d) n
        let m = Mat4 {
            e: [
                1.0 - 2.0 * nx * nx,
                -2.0 * nx * ny,
                -2.0 * nx * nz,
                0.0,
                -2.0 * ny * nx,
                1.0 - 2.0 * ny * ny,
                -2.0 * ny * nz,
                0.0,
                -2.0 * nz * nx,
                -2.0 * nz * ny,
                1.0 - 2.0 * nz * nz,
                0.0,
                -2.0 * d * nx,
                -2.0 * d * ny,
                -2.0 * d * nz,
                1.0,
            ],
        };
        let view2 = Mat4::mul(&view, &m);
        let inv2 = view2.inverted();
        let eye2 = (inv2.e[12], inv2.e[13], inv2.e[14]);
        // the plane in the mirrored camera's space: the view's rows are its axes
        let e = &view2.e;
        let (ncx, ncy, ncz) = (e[0] * nx + e[4] * ny + e[8] * nz, e[1] * nx + e[5] * ny + e[9] * nz, e[2] * nx + e[6] * ny + e[10] * nz);
        let dcam = nx * eye2.0 + ny * eye2.1 + nz * eye2.2 + d;
        // the far clip corner furthest on the plane's kept side, in camera space
        let ip = proj.inverted();
        let corner = |sx: f64, sy: f64| {
            let qw = ip.e[3] * sx + ip.e[7] * sy + ip.e[11] + ip.e[15];
            (
                (ip.e[0] * sx + ip.e[4] * sy + ip.e[8] + ip.e[12]) / qw,
                (ip.e[1] * sx + ip.e[5] * sy + ip.e[9] + ip.e[13]) / qw,
                (ip.e[2] * sx + ip.e[6] * sy + ip.e[10] + ip.e[14]) / qw,
            )
        };
        let mut best = f64::NEG_INFINITY;
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let (qx, qy, qz) = corner(sx, sy);
            best = best.max(ncx * qx + ncy * qy + ncz * qz + dcam);
        }
        // the new z row is the plane's equation scaled so that corner keeps its
        // depth: clip depth 0 on the plane (this engine's 0..1 convention; Lengyel's
        // factor of 2 is the -1..1 one), 1 at the corner, the kept side positive
        let lam = 1.0 / best;
        let mut proj2 = proj;
        proj2.e[2] = lam * ncx;
        proj2.e[6] = lam * ncy;
        proj2.e[10] = lam * ncz;
        proj2.e[14] = lam * dcam;
        let view_proj2 = Mat4::mul(&proj2, &view2);
        let lin = |v: [f32; 3]| {
            (
                m.e[0] * v[0] as f64 + m.e[4] * v[1] as f64 + m.e[8] * v[2] as f64,
                m.e[1] * v[0] as f64 + m.e[5] * v[1] as f64 + m.e[9] * v[2] as f64,
                m.e[2] * v[0] as f64 + m.e[6] * v[1] as f64 + m.e[10] * v[2] as f64,
            )
        };
        let (r2, u2) = (lin(self.right), lin(self.up));
        CameraFrame {
            eye: [eye2.0 as f32, eye2.1 as f32, eye2.2 as f32],
            right: [r2.0 as f32, r2.1 as f32, r2.2 as f32],
            up: [u2.0 as f32, u2.1 as f32, u2.2 as f32],
            view: view2.to_f32(),
            proj: proj2.to_f32(),
            inv_view: inv2.to_f32(),
            inv_proj: proj2.inverted().to_f32(),
            view_proj: view_proj2.to_f32(),
            inv_view_proj: view_proj2.inverted().to_f32(),
            fov_y: self.fov_y,
            near: self.near,
            far: self.far,
            tan_half_fov: self.tan_half_fov,
            aspect: self.aspect,
        }
    }
}

fn perspective_matrix(fov_y_deg: f64, aspect: f64, near: f64, far: f64, zoom: f64) -> Mat4 {
    let f = zoom / (fov_y_deg.to_radians() * 0.5).dtan();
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

/// World-space bounding sphere of a local sphere under an instance transform:
/// the centre moves with the model matrix and the radius scales with its largest
/// axis (the legacy renderer's `Sphere::apply_matrix4`).
fn world_sphere(model: &Mat4, center: [f64; 3], radius: f64) -> ([f64; 3], f64) {
    let mut c = Vec3::new(center[0], center[1], center[2]);
    c.apply_matrix4(model);
    ([c.x, c.y, c.z], radius * model.get_max_scale_on_axis())
}

/// Local-space bounding sphere of an instanced batch whose spheres were not
/// supplied by the caller: the union sphere of every instance's mesh sphere
/// (the legacy renderer's `instanced_sphere`).
fn batch_local_sphere(mesh: &Mesh, matrices: &[[f32; 16]]) -> ([f64; 3], f64) {
    if matrices.is_empty() {
        return ([0.0; 3], -1.0);
    }
    let gc = Vec3::new(mesh.bounds_center[0] as f64, mesh.bounds_center[1] as f64, mesh.bounds_center[2] as f64);
    let gr = mesh.bounds_radius as f64;
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for m in matrices {
        let arr = *m;
        let mm = Mat4 { e: arr.map(|v| v as f64) };
        let mut c = gc;
        c.apply_matrix4(&mm);
        let r = gr * mm.get_max_scale_on_axis();
        lo = [lo[0].min(c.x - r), lo[1].min(c.y - r), lo[2].min(c.z - r)];
        hi = [hi[0].max(c.x + r), hi[1].max(c.y + r), hi[2].max(c.z + r)];
    }
    let center = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    let cc = Vec3::new(center[0], center[1], center[2]);
    let mut radius: f64 = 0.0;
    for m in matrices {
        let arr = *m;
        let mm = Mat4 { e: arr.map(|v| v as f64) };
        let mut c = gc;
        c.apply_matrix4(&mm);
        let r = gr * mm.get_max_scale_on_axis();
        radius = radius.max(c.distance_to(&cc) + r);
    }
    (center, radius)
}

fn sphere_visible(vp: &Mat4, center: [f64; 3], radius: f64) -> bool {
    if radius <= 0.0 {
        return true;
    }
    let (cx, cy, cz, r) = (center[0], center[1], center[2], radius);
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
        let aspect = camera.aspect.unwrap_or(width as f64 / height.max(1) as f64);
        let cam = camera_frame(camera, f, right, up, aspect);
        let view_proj = Mat4 { e: std::array::from_fn(|i| cam.view_proj[i] as f64) };
        // what the water mirrors is drawn too: an item is kept that the camera or
        // its mirror in the plane sees (the ceiling over a low camera is the
        // reflection's, though the frame never looks at it)
        let mirrored_vp = settings.planar.map(|plane| {
            let m = cam.mirrored(plane.map(f64::from));
            Mat4 { e: std::array::from_fn(|i| m.view_proj[i] as f64) }
        });

        // Items: keep visible instances whose bounds sphere is inside the frustum
        // (unless the caller already culled them). Transparent and non-triangle
        // draws go to the forward list.
        let mut items: Vec<DrawItem<'a>> = Vec::with_capacity(self.instances.len());
        let mut forward: Vec<DrawItem<'a>> = Vec::new();
        for inst in &self.instances {
            if !inst.visible || inst.mesh.vertices.is_empty() || inst.mesh.indices.is_empty() {
                continue;
            }
            let (local_c, local_r) = if inst.bounds_radius >= 0.0 {
                (inst.bounds_center, inst.bounds_radius)
            } else {
                (
                    [inst.mesh.bounds_center[0] as f64, inst.mesh.bounds_center[1] as f64, inst.mesh.bounds_center[2] as f64],
                    inst.mesh.bounds_radius as f64,
                )
            };
            let (center, radius) = world_sphere(&inst.model, local_c, local_r);
            if !inst.ignore_frustum
                && !sphere_visible(&view_proj, center, radius)
                && !mirrored_vp.as_ref().is_some_and(|m| sphere_visible(m, center, radius))
            {
                continue;
            }
            let item = DrawItem {
                mesh: &inst.mesh,
                material: &inst.material,
                model: inst.model.to_f32(),
                normal: normal_matrix(&inst.model),
                cast_shadow: inst.cast_shadow,
                material_slot: 0,
                use_wear: inst.use_wear,
                sprite_center: inst.sprite_center,
                order: inst.order,
                bounds_center: center,
                bounds_radius: radius,
            };
            if material_is_forward(&inst.material) {
                forward.push(item);
            } else {
                items.push(item);
            }
        }
        let mut batches: Vec<BatchItem<'a>> = Vec::new();
        let mut forward_batches: Vec<BatchItem<'a>> = Vec::new();
        for b in &self.batches {
            if !b.visible || b.mesh.vertices.is_empty() || b.instances.matrices.is_empty() {
                continue;
            }
            if b.mesh.indices.is_empty() && !matches!(b.material.primitive, Primitive::Sprite) {
                continue;
            }
            let (local_c, local_r) = if b.instances.bounds_radius >= 0.0 {
                (b.instances.bounds_center, b.instances.bounds_radius)
            } else {
                batch_local_sphere(&b.mesh, &b.instances.matrices)
            };
            let (center, radius) = world_sphere(&b.model, local_c, local_r);
            let bi = BatchItem {
                mesh: &b.mesh,
                material: &b.material,
                model: b.model.to_f32(),
                normal: normal_matrix(&b.model),
                instances: &b.instances,
                cast_shadow: b.cast_shadow,
                material_slot: 0,
                use_wear: b.use_wear,
                order: b.order,
                bounds_center: center,
                bounds_radius: radius,
            };
            if material_is_forward(&b.material) {
                forward_batches.push(bi);
            } else {
                batches.push(bi);
            }
        }
        // The legacy style keeps the caller's draw order (the game sorts its
        // opaque and transparent lists itself); the PBR path sorts stably.
        if settings.style != FrameStyle::Legacy {
            // Stable, deterministic order: opaque by material id then mesh id then name.
            items.sort_by(|a, b| {
                a.material.id.cmp(&b.material.id).then(a.mesh.id.cmp(&b.mesh.id)).then_with(|| a.material.name.cmp(&b.material.name))
            });
            batches.sort_by(|a, b| {
                a.material.id.cmp(&b.material.id).then(a.mesh.id.cmp(&b.mesh.id)).then_with(|| a.material.name.cmp(&b.material.name))
            });
            // Transparent / forward draws go far to near.
            let eye = camera.eye;
            let depth_of = |model: &Mat4f, center: [f32; 3]| -> f64 {
                let x = model[0] as f64 * center[0] as f64
                    + model[4] as f64 * center[1] as f64
                    + model[8] as f64 * center[2] as f64
                    + model[12] as f64;
                let y = model[1] as f64 * center[0] as f64
                    + model[5] as f64 * center[1] as f64
                    + model[9] as f64 * center[2] as f64
                    + model[13] as f64;
                let z = model[2] as f64 * center[0] as f64
                    + model[6] as f64 * center[1] as f64
                    + model[10] as f64 * center[2] as f64
                    + model[14] as f64;
                let dx = x - eye.x;
                let dy = y - eye.y;
                let dz = z - eye.z;
                dx * dx + dy * dy + dz * dz
            };
            forward.sort_by(|a, b| {
                let da = depth_of(&a.model, a.mesh.bounds_center);
                let db = depth_of(&b.model, b.mesh.bounds_center);
                db.total_cmp(&da)
                    .then(a.material.id.cmp(&b.material.id))
                    .then(a.mesh.id.cmp(&b.mesh.id))
                    .then_with(|| a.material.name.cmp(&b.material.name))
            });
            forward_batches.sort_by(|a, b| {
                let da = depth_of(&a.model, a.mesh.bounds_center);
                let db = depth_of(&b.model, b.mesh.bounds_center);
                db.total_cmp(&da)
                    .then(a.material.id.cmp(&b.material.id))
                    .then(a.mesh.id.cmp(&b.mesh.id))
                    .then_with(|| a.material.name.cmp(&b.material.name))
            });
        }

        // Material table for the legacy G-buffer: one slot per unique opaque material.
        let mut materials: Vec<&'a Material> = Vec::new();
        let mut slots: std::collections::HashMap<u64, u32> = std::collections::HashMap::new();
        for it in &mut items {
            let next = materials.len() as u32;
            let slot = *slots.entry(it.material.id).or_insert_with(|| {
                materials.push(it.material);
                next
            });
            it.material_slot = slot;
        }
        for bt in &mut batches {
            let next = materials.len() as u32;
            let slot = *slots.entry(bt.material.id).or_insert_with(|| {
                materials.push(bt.material);
                next
            });
            bt.material_slot = slot;
        }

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
                    lights.suns.push(GpuSun { dir: [to_light.x as f32, to_light.y as f32, to_light.z as f32, 0.0], color_intensity });
                }
                LightKind::Point => {
                    if lights.local.len() >= MAX_LOCAL_LIGHTS {
                        continue;
                    }
                    let p = l.position;
                    let cslot = caustic_slot(&mut lights, l);
                    lights.local.push(GpuLight {
                        pos_radius: [p.x as f32, p.y as f32, p.z as f32, l.range.max(0.01)],
                        color_intensity,
                        dir_outer: [0.0, -1.0, 0.0, 1.0],
                        spot_shadow: [1.0, 0.0, -1.0, 0.0],
                        extra: [l.decay, l.cutoff, cslot, l.caustic_strength],
                    });
                }
                LightKind::Spot { direction, inner_deg, outer_deg } => {
                    if lights.local.len() >= MAX_LOCAL_LIGHTS {
                        continue;
                    }
                    let d = normalize(*direction);
                    let outer = outer_deg.clamp(1.0, 179.0) as f64;
                    let inner = (*inner_deg as f64).clamp(0.0, outer);
                    let cos_outer = outer.to_radians().dcos() as f32;
                    let cos_inner = inner.to_radians().dcos() as f32;
                    let p = l.position;
                    let slot = if l.casts_shadow && settings.shadows && lights.shadows.len() < MAX_SHADOWS {
                        let s = lights.shadows.len();
                        let up_hint = if d.y.abs() > 0.99 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(0.0, 1.0, 0.0) };
                        let sv = view_matrix(p, d, up_hint);
                        let sp = perspective_matrix((outer * 2.0 + 2.0).min(170.0), 1.0, 0.05, l.range.max(1.0) as f64, 1.0);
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
                    let cslot = caustic_slot(&mut lights, l);
                    lights.local.push(GpuLight {
                        pos_radius: [p.x as f32, p.y as f32, p.z as f32, l.range.max(0.01)],
                        color_intensity,
                        dir_outer: [d.x as f32, d.y as f32, d.z as f32, cos_outer],
                        spot_shadow: [cos_inner, 1.0, slot, 0.0],
                        extra: [l.decay, l.cutoff, cslot, l.caustic_strength],
                    });
                }
            }
        }

        let particles: Vec<&ParticleSystem> = self.particles.iter().filter(|p| p.count > 0).collect();
        let tiles_x = width.div_ceil(TILE_SIZE).max(1);
        let tiles_y = height.div_ceil(TILE_SIZE).max(1);
        RenderFrame {
            camera: cam,
            settings,
            width,
            height,
            tiles_x,
            tiles_y,
            items,
            batches,
            forward,
            forward_batches,
            materials,
            lights,
            particles,
        }
    }
}

/// Whether a material draws in the forward pass (transparent, blended or
/// non-triangle primitives) instead of the deferred opaque G-buffer.
pub fn material_is_forward(m: &Material) -> bool {
    m.transparent
        || !matches!(m.blending, BlendMode::None)
        || matches!(m.shading, ShadingModel::Sprite | ShadingModel::Points | ShadingModel::Line)
        || matches!(m.primitive, Primitive::Points | Primitive::Lines | Primitive::LineStrip | Primitive::Sprite)
}

#[cfg(test)]
mod mirrored_tests {
    use super::*;

    /// A point's clip depth (z / w, 0..1 between the near and far planes) under a camera.
    fn depth(cam: &CameraFrame, p: [f64; 3]) -> f64 {
        let v = &cam.view_proj;
        let x = v[0] * p[0] as f32 + v[4] * p[1] as f32 + v[8] * p[2] as f32 + v[12];
        let y = v[1] * p[0] as f32 + v[5] * p[1] as f32 + v[9] * p[2] as f32 + v[13];
        let z = v[2] * p[0] as f32 + v[6] * p[1] as f32 + v[10] * p[2] as f32 + v[14];
        let w = v[3] * p[0] as f32 + v[7] * p[1] as f32 + v[11] * p[2] as f32 + v[15];
        let _ = (x, y);
        (z / w) as f64
    }

    #[test]
    fn the_mirrored_camera_lays_its_near_plane_on_the_water() {
        let camera = Camera::look_at(Vec3::new(0.0, 1.6, 5.0), Vec3::new(0.0, 0.2, 0.0), 60.0, 0.1, 100.0);
        let f = normalize(sub(camera.target, camera.eye));
        let right = normalize(cross(f, camera.up));
        let up = cross(right, f);
        let cam = camera_frame(&camera, f, right, up, 16.0 / 9.0);
        let plane = [0.0, 1.0, 0.0, 0.22]; // the water at y = -0.22, its normal up, to the camera's side
        let m = cam.mirrored(plane);
        // the mirrored eye is under the surface, straight below the real one
        assert!((m.eye[1] as f64 - (2.0 * -0.22 - 1.6)).abs() < 1e-5 && (m.eye[2] as f64 - 5.0).abs() < 1e-5);
        // on the plane: the near plane; above it: in the frustum; below it: clipped
        let on = depth(&m, [0.0, -0.22, 0.0]);
        let above = depth(&m, [0.0, 1.0, 0.0]);
        let below = depth(&m, [0.0, -1.2, 0.0]);
        assert!(on.abs() < 1e-4, "a point on the plane at clip depth {on}");
        assert!(above > 1e-4 && above <= 1.0, "a point above the plane at clip depth {above}");
        assert!(below < -1e-4, "a point below the plane at clip depth {below}");
        // and a point on the plane projects where the real camera projects it
        let suv = |c: &CameraFrame, p: [f64; 3]| {
            let v = &c.view_proj;
            let x = v[0] * p[0] as f32 + v[4] * p[1] as f32 + v[8] * p[2] as f32 + v[12];
            let y = v[1] * p[0] as f32 + v[5] * p[1] as f32 + v[9] * p[2] as f32 + v[13];
            let w = v[3] * p[0] as f32 + v[7] * p[1] as f32 + v[11] * p[2] as f32 + v[15];
            (x / w, y / w)
        };
        let a = suv(&cam, [1.3, -0.22, -2.0]);
        let b = suv(&m, [1.3, -0.22, -2.0]);
        assert!((a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4, "the plane projects the same through both: {a:?} against {b:?}");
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
            Light::spot(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, 0.0, 0.0), [1.0, 0.9, 0.8], 10.0, 12.0, 20.0, 35.0).with_shadow(true),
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
