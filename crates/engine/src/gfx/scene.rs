//! Platform-neutral scene resources: meshes, PBR materials, textures, lights and
//! particle systems. These types hold CPU data only; a backend turns them into
//! GPU resources when it first sees their ids.

use crate::dmath::DMath;
use crate::geometry::Geo;
use crate::math::{Mat4, Vec3};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ASSET_ID: AtomicU64 = AtomicU64::new(1);

fn next_asset_id() -> u64 {
    NEXT_ASSET_ID.fetch_add(1, Ordering::Relaxed)
}

/// Convert an 8-bit sRGB colour to linear RGB, the space lighting works in.
pub fn srgb8(r: u8, g: u8, b: u8) -> [f32; 3] {
    fn one(v: u8) -> f32 {
        let c = v as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).dpowf(2.4) }
    }
    [one(r), one(g), one(b)]
}

/// Pixel format of a CPU texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureFormat {
    /// RGBA8 whose values are sRGB-encoded (sampling decodes to linear).
    Rgba8Srgb,
    /// RGBA8 linear data: normals, ORM, masks, data maps.
    Rgba8Linear,
    /// Single-channel 8-bit data.
    R8,
}

/// Texture addressing mode. Filtering is always trilinear (with mips when present).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureAddress {
    Repeat,
    ClampToEdge,
}

/// Immutable CPU texture. Wrap in `Arc` to share it between materials.
#[derive(Clone, Debug)]
pub struct Texture {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub address: TextureAddress,
    pub mipmaps: bool,
    /// Tightly packed rows, top-down. Length must match `width * height * bpp`.
    pub data: Vec<u8>,
}

impl Texture {
    pub fn rgba8(width: u32, height: u32, data: Vec<u8>, srgb: bool) -> Texture {
        Texture {
            id: next_asset_id(),
            width,
            height,
            format: if srgb { TextureFormat::Rgba8Srgb } else { TextureFormat::Rgba8Linear },
            address: TextureAddress::ClampToEdge,
            mipmaps: false,
            data,
        }
    }

    pub fn r8(width: u32, height: u32, data: Vec<u8>) -> Texture {
        Texture {
            id: next_asset_id(),
            width,
            height,
            format: TextureFormat::R8,
            address: TextureAddress::ClampToEdge,
            mipmaps: false,
            data,
        }
    }

    /// Tile at UV edges (walls, floors, tiled props).
    pub fn repeat(mut self) -> Self {
        self.address = TextureAddress::Repeat;
        self
    }

    /// Ask the backend to build a full mip chain when uploading.
    pub fn with_mipmaps(mut self) -> Self {
        self.mipmaps = true;
        self
    }

    /// Bytes per pixel of this format.
    pub fn bytes_per_pixel(&self) -> usize {
        match self.format {
            TextureFormat::Rgba8Srgb | TextureFormat::Rgba8Linear => 4,
            TextureFormat::R8 => 1,
        }
    }

    /// Whether the pixel payload is the size the header promises.
    pub fn is_valid(&self) -> bool {
        let bpp = self.bytes_per_pixel();
        self.width > 0
            && self.height > 0
            && self.data.len() == self.width as usize * self.height as usize * bpp
    }
}

/// One vertex of the new renderer's mesh format (32 bytes, shared with shaders).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

/// An indexed triangle mesh plus a world-space bounding sphere for culling.
#[derive(Clone, Debug)]
pub struct Mesh {
    pub id: u64,
    pub vertices: Vec<MeshVertex>,
    pub indices: Vec<u32>,
    pub bounds_center: [f32; 3],
    pub bounds_radius: f32,
}

impl Mesh {
    /// Build a mesh from vertices and triangle indices, computing its bounds.
    pub fn from_vertices(vertices: Vec<MeshVertex>, indices: Vec<u32>) -> Mesh {
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for v in &vertices {
            for k in 0..3 {
                lo[k] = lo[k].min(v.position[k]);
                hi[k] = hi[k].max(v.position[k]);
            }
        }
        let (bounds_center, bounds_radius) = if vertices.is_empty() {
            ([0.0; 3], 0.0)
        } else {
            let c = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
            let mut r2: f32 = 0.0;
            for v in &vertices {
                let dx = v.position[0] - c[0];
                let dy = v.position[1] - c[1];
                let dz = v.position[2] - c[2];
                r2 = r2.max(dx * dx + dy * dy + dz * dz);
            }
            (c, r2.sqrt())
        };
        Mesh { id: next_asset_id(), vertices, indices, bounds_center, bounds_radius }
    }

    /// Convert one of the engine's `Geo` buffers (including game prop parts) into a
    /// renderer mesh. Missing normals are computed, missing UVs become zero.
    pub fn from_geo(geo: &Geo) -> Mesh {
        let g = geo.r();
        let n = g.position.len() / 3;
        let computed;
        let normals: &[f32] = if g.normal.len() >= n * 3 {
            &g.normal
        } else {
            let mut c = g.clone();
            c.compute_vertex_normals();
            c.normalize_normals();
            computed = c.normal;
            &computed
        };
        let mut vertices = Vec::with_capacity(n);
        for i in 0..n {
            let p = i * 3;
            let u = i * 2;
            vertices.push(MeshVertex {
                position: [g.position[p], g.position[p + 1], g.position[p + 2]],
                normal: if normals.len() >= p + 3 { [normals[p], normals[p + 1], normals[p + 2]] } else { [0.0, 1.0, 0.0] },
                uv: if g.uv.len() >= u + 2 { [g.uv[u], g.uv[u + 1]] } else { [0.0, 0.0] },
            });
        }
        let indices: Vec<u32> = match &g.index {
            Some(idx) => idx.iter().copied().filter(|&i| (i as usize) < n).collect(),
            None => (0..n as u32).collect(),
        };
        Mesh::from_vertices(vertices, indices)
    }

    /// Number of triangles this mesh draws.
    pub fn triangle_count(&self) -> u64 {
        (self.indices.len() / 3) as u64
    }
}

/// A physically based metallic-roughness material. Colours are linear RGB.
#[derive(Clone, Debug)]
pub struct Material {
    pub id: u64,
    pub name: String,
    /// Linear reflectance multiplier over the base-colour map (or the colour itself).
    pub base_color: [f32; 3],
    pub base_color_map: Option<Arc<Texture>>,
    pub normal_map: Option<Arc<Texture>>,
    pub normal_scale: f32,
    /// Packed occlusion (R), roughness (G), metallic (B).
    pub orm_map: Option<Arc<Texture>>,
    /// Roughness multiplier (or the value itself without a map).
    pub roughness: f32,
    /// Metallic multiplier (or the value itself without a map).
    pub metallic: f32,
    /// Occlusion multiplier applied to the ORM map's red channel.
    pub occlusion: f32,
    pub emissive: [f32; 3],
    pub emissive_strength: f32,
    pub emissive_map: Option<Arc<Texture>>,
    pub uv_scale: [f32; 2],
    pub uv_offset: [f32; 2],
    /// Two-sided rendering is reserved for the raster path; the shadow pass is always double-sided.
    pub double_sided: bool,
}

impl Material {
    pub fn new(name: impl Into<String>) -> Material {
        Material {
            id: next_asset_id(),
            name: name.into(),
            base_color: [0.8, 0.8, 0.8],
            base_color_map: None,
            normal_map: None,
            normal_scale: 1.0,
            orm_map: None,
            roughness: 0.6,
            metallic: 0.0,
            occlusion: 1.0,
            emissive: [0.0; 3],
            emissive_strength: 1.0,
            emissive_map: None,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
            double_sided: false,
        }
    }

    pub fn base_color(mut self, linear: [f32; 3]) -> Self {
        self.base_color = linear;
        self
    }

    pub fn base_color_srgb(mut self, r: u8, g: u8, b: u8) -> Self {
        self.base_color = srgb8(r, g, b);
        self
    }

    pub fn base_color_map(mut self, tex: Arc<Texture>) -> Self {
        self.base_color_map = Some(tex);
        self
    }

    pub fn normal_map(mut self, tex: Arc<Texture>, scale: f32) -> Self {
        self.normal_map = Some(tex);
        self.normal_scale = scale;
        self
    }

    pub fn orm_map(mut self, tex: Arc<Texture>) -> Self {
        self.orm_map = Some(tex);
        self
    }

    pub fn roughness(mut self, v: f32) -> Self {
        self.roughness = v.clamp(0.04, 1.0);
        self
    }

    pub fn metallic(mut self, v: f32) -> Self {
        self.metallic = v.clamp(0.0, 1.0);
        self
    }

    pub fn occlusion(mut self, v: f32) -> Self {
        self.occlusion = v.clamp(0.0, 1.0);
        self
    }

    pub fn emissive(mut self, linear: [f32; 3], strength: f32) -> Self {
        self.emissive = linear;
        self.emissive_strength = strength;
        self
    }

    pub fn emissive_srgb(mut self, r: u8, g: u8, b: u8, strength: f32) -> Self {
        self.emissive = srgb8(r, g, b);
        self.emissive_strength = strength;
        self
    }

    pub fn emissive_map(mut self, tex: Arc<Texture>) -> Self {
        self.emissive_map = Some(tex);
        self
    }

    pub fn uv(mut self, scale: [f32; 2], offset: [f32; 2]) -> Self {
        self.uv_scale = scale;
        self.uv_offset = offset;
        self
    }

    pub fn double_sided(mut self, yes: bool) -> Self {
        self.double_sided = yes;
        self
    }
}

/// One draw: a mesh, a material and a model-to-world matrix.
#[derive(Clone)]
pub struct Instance {
    pub mesh: Arc<Mesh>,
    pub material: Arc<Material>,
    pub model: Mat4,
    pub cast_shadow: bool,
    pub visible: bool,
}

/// Kind of punctual or directional light.
#[derive(Clone, Debug)]
pub enum LightKind {
    Point,
    /// Direction the cone points (from `position` toward the target), inner and outer cone half-angles in degrees.
    Spot { direction: Vec3, inner_deg: f32, outer_deg: f32 },
    /// Direction the light travels (from the sun toward the scene).
    Directional { direction: Vec3 },
}

/// A light in the scene. `color` is linear RGB; `intensity` is in scene units
/// (about 1–40 for local lights at a few metres, depending on range).
#[derive(Clone, Debug)]
pub struct Light {
    pub kind: LightKind,
    pub position: Vec3,
    pub color: [f32; 3],
    pub intensity: f32,
    /// Cut-off distance for point and spot lights, in metres.
    pub range: f32,
    /// Request a shadow map (spot lights only; the first four requests get maps).
    pub casts_shadow: bool,
}

impl Light {
    pub fn point(position: Vec3, color: [f32; 3], intensity: f32, range: f32) -> Light {
        Light { kind: LightKind::Point, position, color, intensity, range, casts_shadow: false }
    }

    /// A spot light at `position` aimed at `target`.
    pub fn spot(position: Vec3, target: Vec3, color: [f32; 3], intensity: f32, range: f32, inner_deg: f32, outer_deg: f32) -> Light {
        let mut d = target;
        d.sub(&position);
        d.normalize();
        Light {
            kind: LightKind::Spot { direction: d, inner_deg, outer_deg },
            position,
            color,
            intensity,
            range,
            casts_shadow: false,
        }
    }

    /// A directional light travelling along `direction` (from the source into the scene).
    pub fn directional(direction: Vec3, color: [f32; 3], intensity: f32) -> Light {
        Light { kind: LightKind::Directional { direction }, position: Vec3::ZERO, color, intensity, range: 0.0, casts_shadow: false }
    }

    pub fn with_shadow(mut self, yes: bool) -> Self {
        self.casts_shadow = yes;
        self
    }
}

/// A deterministic, compute-evaluated particle field. `time` (in `FrameSettings`)
/// advances it; every particle is a pure function of its index, seed and time, so
/// a frame at the same time and seed always produces the same image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ParticleEffect {
    /// Slow floating dust in a box around `origin`.
    Dust = 0,
    /// Warm embers rising from a low volume.
    Embers = 1,
    /// Soft steam rising in a column, growing as it climbs.
    Steam = 2,
    /// Hot short-lived sparks launched from a point.
    Sparks = 3,
}

/// Parameters of one particle field. `origin` and `extents` define the spawn box
/// (half-extents); `color` is linear RGB multiplied by `intensity`.
#[derive(Clone, Debug)]
pub struct ParticleSystem {
    pub effect: ParticleEffect,
    pub origin: Vec3,
    pub extents: Vec3,
    pub count: u32,
    pub seed: u32,
    pub color: [f32; 3],
    pub intensity: f32,
    /// World-space diameter at birth, in metres.
    pub size: f32,
    /// Speed scale (drift for dust, rise for embers/steam, launch for sparks).
    pub speed: f32,
    /// Lifetime in seconds.
    pub lifetime: f32,
    /// Gravity in m/s² (positive pulls down; embers and steam use negative buoyancy).
    pub gravity: f32,
    /// Swirl/noise strength in metres.
    pub turbulence: f32,
}

impl ParticleSystem {
    fn base(effect: ParticleEffect, origin: Vec3, extents: Vec3, count: u32, seed: u32) -> ParticleSystem {
        ParticleSystem {
            effect,
            origin,
            extents,
            count,
            seed,
            color: [1.0, 0.9, 0.7],
            intensity: 1.0,
            size: 0.02,
            speed: 1.0,
            lifetime: 4.0,
            gravity: 0.0,
            turbulence: 0.2,
        }
    }

    pub fn dust(origin: Vec3, extents: Vec3, count: u32, seed: u32) -> ParticleSystem {
        ParticleSystem {
            color: [1.0, 0.93, 0.8],
            intensity: 1.2,
            size: 0.012,
            speed: 1.0,
            lifetime: 6.0,
            gravity: 0.0,
            turbulence: 0.25,
            ..Self::base(ParticleEffect::Dust, origin, extents, count, seed)
        }
    }

    pub fn embers(origin: Vec3, extents: Vec3, count: u32, seed: u32) -> ParticleSystem {
        ParticleSystem {
            color: [1.0, 0.42, 0.1],
            intensity: 6.0,
            size: 0.022,
            speed: 0.35,
            lifetime: 2.6,
            gravity: 0.5,
            turbulence: 0.35,
            ..Self::base(ParticleEffect::Embers, origin, extents, count, seed)
        }
    }

    pub fn steam(origin: Vec3, extents: Vec3, count: u32, seed: u32) -> ParticleSystem {
        ParticleSystem {
            color: [0.62, 0.68, 0.74],
            intensity: 0.38,
            size: 0.55,
            speed: 0.45,
            lifetime: 4.5,
            gravity: -0.15,
            turbulence: 0.45,
            ..Self::base(ParticleEffect::Steam, origin, extents, count, seed)
        }
    }

    pub fn sparks(origin: Vec3, extents: Vec3, count: u32, seed: u32) -> ParticleSystem {
        ParticleSystem {
            color: [1.0, 0.72, 0.32],
            intensity: 9.0,
            size: 0.016,
            speed: 2.6,
            lifetime: 1.1,
            gravity: 3.2,
            turbulence: 0.1,
            ..Self::base(ParticleEffect::Sparks, origin, extents, count, seed)
        }
    }

    pub fn color(mut self, linear: [f32; 3], intensity: f32) -> Self {
        self.color = linear;
        self.intensity = intensity;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    pub fn lifetime(mut self, lifetime: f32) -> Self {
        self.lifetime = lifetime;
        self
    }

    pub fn gravity(mut self, gravity: f32) -> Self {
        self.gravity = gravity;
        self
    }

    pub fn turbulence(mut self, turbulence: f32) -> Self {
        self.turbulence = turbulence;
        self
    }
}

/// A scene for the new renderer: instances, lights and particle fields.
#[derive(Clone, Default)]
pub struct Scene {
    pub instances: Vec<Instance>,
    pub lights: Vec<Light>,
    pub particles: Vec<ParticleSystem>,
}

impl Scene {
    pub fn new() -> Scene {
        Scene::default()
    }

    /// Add a visible, shadow-casting instance with a standard transform.
    pub fn add(&mut self, mesh: Arc<Mesh>, material: Arc<Material>, model: Mat4) -> &mut Self {
        self.instances.push(Instance { mesh, material, model, cast_shadow: true, visible: true });
        self
    }

    pub fn add_instance(&mut self, instance: Instance) -> &mut Self {
        self.instances.push(instance);
        self
    }

    pub fn add_light(&mut self, light: Light) -> &mut Self {
        self.lights.push(light);
        self
    }

    pub fn add_particles(&mut self, particles: ParticleSystem) -> &mut Self {
        self.particles.push(particles);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Geometry;

    #[test]
    fn srgb_conversion_matches_the_standard_curve() {
        assert_eq!(srgb8(0, 0, 0), [0.0, 0.0, 0.0]);
        assert_eq!(srgb8(255, 255, 255), [1.0, 1.0, 1.0]);
        let mid = srgb8(128, 128, 128)[0];
        assert!((mid - 0.2158).abs() < 0.002, "mid grey should linearise near 0.216, got {mid}");
    }

    #[test]
    fn mesh_from_geo_keeps_buffers_and_fills_missing_attributes() {
        let mut g = Geometry::default();
        g.position = vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        g.index = Some(vec![0, 1, 2]);
        let m = Mesh::from_geo(&Geo::from_geometry(g));
        assert_eq!(m.vertices.len(), 3);
        assert_eq!(m.indices, vec![0, 1, 2]);
        assert_eq!(m.vertices[0].uv, [0.0, 0.0]);
        assert!(m.vertices.iter().all(|v| v.normal[2].abs() > 0.9), "computed normal faces +Z");
        assert!((m.bounds_radius - 0.7071).abs() < 0.01, "radius {}", m.bounds_radius);
        assert_eq!(m.triangle_count(), 1);
    }

    #[test]
    fn material_builders_clamp_pbr_factors() {
        let m = Material::new("steel").roughness(0.0).metallic(2.0).occlusion(-1.0).base_color_srgb(128, 128, 128);
        assert_eq!(m.roughness, 0.04);
        assert_eq!(m.metallic, 1.0);
        assert_eq!(m.occlusion, 0.0);
        assert!((m.base_color[0] - 0.2158).abs() < 0.002);
    }

    #[test]
    fn texture_validity_checks_the_payload_size() {
        assert!(Texture::rgba8(2, 2, vec![0; 16], true).is_valid());
        assert!(!Texture::rgba8(2, 2, vec![0; 15], true).is_valid());
        assert!(Texture::r8(2, 2, vec![0; 4]).is_valid());
        assert!(!Texture::r8(2, 2, vec![0; 3]).is_valid());
    }
}
