//! Compatibility facade over `crate::gfx` for the game's scene graph.
//!
//! The game still builds engine::scene nodes and materials; this layer
//! traverses them once per frame, turns draws into gfx meshes/materials/lights
//! and renders through the gfx Metal backend in its legacy-compatible style
//! (deferred G-buffer lighting plus a forward pass for transparents, sprites,
//! points and lines, the game's patches, light map, fog, grade, CSS filter and
//! overlay layers).

use crate::geometry::Geometry;
use crate::gfx;
use crate::gfx::metal::MetalBackend;
use crate::material::*;
use crate::math::*;
use crate::scene::*;
use crate::texture::*;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_metal::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::rc::{Rc, Weak};
use std::sync::Arc;

pub use crate::css::filter as css_filter;
pub use crate::gfx::{OBlend, OverlayImage, OverlayOp};

type Dev = ProtocolObject<dyn MTLDevice>;
type MTex = Retained<ProtocolObject<dyn MTLTexture>>;

const TEX_ID_BASE: u64 = 0x4000_0000_0000_0000;
const INST_ID_BASE: u64 = 0x6000_0000_0000_0000;
const MESH_ID_BASE: u64 = 0x8000_0000_0000_0000;
const SPRITE_MESH_ID: u64 = MESH_ID_BASE;

/// The light-map patch's uniforms (LL).
#[derive(Clone, Debug, Default)]
pub struct LocalLight {
    pub on: bool,
    pub map: Option<Tex>,
    pub grid: [f64; 4],
    pub scale: f64,
    pub amb_d: Vec3,
    pub sky_d: Vec3,
    pub gnd_d: Vec3,
    pub fog_lit: Color,
    pub fog_ratio: f64,
}

/// Scene-wide render state (background, fog, ...).
#[derive(Clone, Debug)]
pub struct RenderGlobals {
    pub background: Color,
    /// exponential-squared (FogExp2-style) fog: colour and density
    pub fog: Option<(Color, f64)>,
    pub ll: LocalLight,
    /// render resolution relative to the window's physical pixels (quality governor)
    pub pixel_ratio: f64,
    /// CSS filter on the 3D canvas: up to four affine colour matrices (3x4,
    /// row-major: rgb' = M * [r g b 1]), applied in order to the displayed
    /// (sRGB-encoded) colour, each result clamped to 0..1 as CSS does
    pub scene_filter: Vec<[f32; 12]>,
    /// how much lit surfaces lose of their indirect light toward the floor
    /// under them (0 = none, 1 = full; off where the light map does not
    /// hold the floors): the light map's alpha, the floor's height as
    /// floor_base + code * floor_step (0 where there is none, the void:
    /// no floor under it). A thing that takes wear by use stands on its own
    /// (UseWear::floor), or where the map's floors have no gaps (the
    /// rooms) on the map's where that is lower (a pool's)
    pub floor_occlusion: f64,
    pub floor_base: f64,
    pub floor_step: f64,
    /// some places of the light map have no floor (the Building's void and
    /// masses): its blue holds whether each has one, not the ceiling, and
    /// the floor of a sample is its alpha over its blue (the part of it
    /// that has one; corner occlusion is off)
    pub floor_gaps: bool,
    /// how much indirect light a surface loses where walls meet (from the
    /// light map's G and B; 0 = none, 1 = full; off where the map does not
    /// hold the place's shape)
    pub corner_occlusion: f64,
}
impl Default for RenderGlobals {
    fn default() -> Self {
        RenderGlobals {
            background: Color::default(),
            fog: None,
            ll: LocalLight::default(),
            pixel_ratio: 1.0,
            scene_filter: vec![],
            floor_occlusion: 0.0,
            floor_base: 0.0,
            floor_step: 0.0,
            floor_gaps: false,
            corner_occlusion: 0.0,
        }
    }
}

/// Per-frame statistics (draw calls, primitives, lights, compiled programs).
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderInfo {
    pub calls: u32,
    pub triangles: u64,
    pub points: u64,
    pub lines: u64,
    pub lights: u32,
    pub programs: u32,
    pub frame_ms: f64,
}

/// The result of one rendered frame. Rendering now runs synchronously inside
/// the gfx backend, so commit and wait are no-ops kept for the old call sites;
/// the timing methods report the backend's frame time in seconds.
pub struct FrameDone {
    seconds: f64,
}
#[allow(non_snake_case, reason = "keeps the old command-buffer method names for existing call sites")]
impl FrameDone {
    pub fn commit(&self) {}
    pub fn waitUntilCompleted(&self) {}
    pub fn GPUStartTime(&self) -> f64 {
        0.0
    }
    pub fn GPUEndTime(&self) -> f64 {
        self.seconds
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct TexKey {
    image_id: u64,
    image_version: u64,
    width: u32,
    height: u32,
    format: u8,
    address: u8,
    mipmaps: bool,
    nearest: bool,
    mip_nearest: bool,
    anisotropy: u32,
}

struct TexEntry {
    key: TexKey,
    gfx: Arc<gfx::Texture>,
    weak: Weak<RefCell<Texture>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct MatKey {
    ptr: usize,
    tag: u8,
}

struct MatEntry {
    hash: u64,
    id: u64,
    material: Arc<gfx::Material>,
    weak: Weak<RefCell<Material>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct MeshKey {
    geo_id: u64,
    start: u64,
    count: u64,
    indexed: bool,
    dynamic_node: u64,
}

struct MeshEntry {
    gfx_id: u64,
    revision: u64,
    geo_version: u64,
    dyn_hash: u64,
    geo: Weak<RefCell<Geometry>>,
    node: Option<Weak<RefCell<Node>>>,
    mesh: Arc<gfx::Mesh>,
}

struct InstEntry {
    version: u64,
    count: usize,
    node: Weak<RefCell<Node>>,
    data: Arc<gfx::InstanceBatchData>,
}

struct SkinState {
    bind: [f32; 16],
    bind_inv: [f32; 16],
    bones: Vec<[f32; 16]>,
}

/// One renderable of a frame's draw list.
struct Item {
    obj: Obj,
    geo: Option<crate::geometry::Geo>,
    mat: Mat,
    group: Option<(u32, u32)>,
    group_order: i32,
    render_order: i32,
    z: f64,
    id: u64,
    mat_id: u64,
    transparent: bool,
    world: Mat4,
    /// Local-space bounding sphere (legacy light-list selection).
    bounds: Sphere,
}

pub struct Renderer {
    pub device: Retained<Dev>,
    gfx: gfx::Renderer,
    pub info: RenderInfo,
    textures: HashMap<u64, TexEntry>,
    materials: HashMap<MatKey, MatEntry>,
    meshes: HashMap<MeshKey, MeshEntry>,
    instances: HashMap<u64, InstEntry>,
    next_tex_revision: u64,
    next_material_id: u64,
    next_mesh_id: u64,
    sprite_dummy: Option<Arc<gfx::Mesh>>,
    frame_no: u64,
    drawn: u64,
}

impl Renderer {
    pub fn new(device: Retained<Dev>) -> Renderer {
        let backend = MetalBackend::new_with_device(device.clone()).unwrap_or_else(|e| panic!("gfx backend: {e}"));
        let gfx = gfx::Renderer::with_backend(Box::new(backend));
        Renderer {
            device,
            gfx,
            info: RenderInfo::default(),
            textures: HashMap::new(),
            materials: HashMap::new(),
            meshes: HashMap::new(),
            instances: HashMap::new(),
            next_tex_revision: 1,
            next_material_id: 1,
            next_mesh_id: MESH_ID_BASE + 1,
            sprite_dummy: None,
            frame_no: 0,
            drawn: 0,
        }
    }

    /// Number of frames actually rendered so far (the window runner uses it to
    /// know whether the handler produced a new frame to present).
    pub fn frames_drawn(&self) -> u64 {
        self.drawn
    }

    /// The gfx backend compiles its shaders and pipelines when it is created;
    /// GPU resources upload on first use. Kept for the game's loading code.
    pub fn warm_up(&mut self, _scene: &Obj, _globals: &RenderGlobals) {}

    fn gfx_tex(&mut self, t: &Tex) -> Arc<gfx::Texture> {
        let (legacy_id, img_rc, address, address_code, mipmaps, nearest, mip_nearest, anisotropy, srgb) = {
            let tt = t.r();
            let (address, address_code) = match tt.wrap_s {
                Wrap::Clamp => (gfx::TextureAddress::ClampToEdge, 0u8),
                Wrap::Repeat => (gfx::TextureAddress::Repeat, 1u8),
                Wrap::Mirror => (gfx::TextureAddress::Mirror, 2u8),
            };
            let srgb = tt.color_space == ColorSpace::Srgb;
            let mipmaps = tt.generate_mipmaps
                && matches!(
                    tt.min_filter,
                    Filter::LinearMipmapLinear | Filter::LinearMipmapNearest | Filter::NearestMipmapLinear | Filter::NearestMipmapNearest
                );
            let nearest = matches!(tt.mag_filter, Filter::Nearest | Filter::NearestMipmapNearest | Filter::NearestMipmapLinear);
            let mip_nearest = matches!(tt.min_filter, Filter::LinearMipmapNearest | Filter::NearestMipmapNearest);
            // Mipmapped surfaces get at least 8x anisotropic filtering: the rooms
            // are looked along long grazing floors and walls, where trilinear
            // alone smears their grain and grout lines.
            let anisotropy = if mipmaps && !nearest { tt.anisotropy.clamp(1, 16).max(8) } else { tt.anisotropy.clamp(1, 16) };
            (tt.id, tt.image.clone(), address, address_code, mipmaps, nearest, mip_nearest, anisotropy, srgb)
        };
        crate::texture::resolve(&img_rc);
        let im = img_rc.borrow();
        let width = im.width.max(1);
        let height = im.height.max(1);
        let (fmt, fmt_code) = match im.format {
            PixelFormat::R8 => (gfx::TextureFormat::R8, 0u8),
            PixelFormat::Rgba8 => {
                if srgb {
                    (gfx::TextureFormat::Rgba8Srgb, 2u8)
                } else {
                    (gfx::TextureFormat::Rgba8Linear, 1u8)
                }
            }
        };
        let key = TexKey {
            image_id: im.id,
            image_version: im.version,
            width,
            height,
            format: fmt_code,
            address: address_code,
            mipmaps,
            nearest,
            mip_nearest,
            anisotropy,
        };
        if let Some(e) = self.textures.get(&legacy_id)
            && e.key == key
        {
            return e.gfx.clone();
        }
        let bpp = if matches!(fmt, gfx::TextureFormat::R8) { 1usize } else { 4 };
        let need = (width as usize) * (height as usize) * bpp;
        let data = if im.data.len() == need {
            im.data.clone()
        } else {
            let mut v = im.data[..im.data.len().min(need)].to_vec();
            v.resize(need, 0);
            v
        };
        drop(im);
        let revision = self.next_tex_revision;
        self.next_tex_revision += 1;
        let gt = gfx::Texture {
            id: TEX_ID_BASE.wrapping_add(legacy_id),
            width,
            height,
            format: fmt,
            address,
            mipmaps,
            nearest,
            mip_nearest,
            anisotropy,
            revision,
            data,
        };
        let arc = Arc::new(gt);
        self.textures.insert(legacy_id, TexEntry { key, gfx: arc.clone(), weak: Rc::downgrade(&t.0) });
        arc
    }

    fn gfx_material(&mut self, mat: &Mat, tag: u8, scene_fog: bool) -> Arc<gfx::Material> {
        let m = mat.r();
        let ptr = Rc::as_ptr(&mat.0) as usize;
        let key = MatKey { ptr, tag };

        let mut map_gtex: Option<Arc<gfx::Texture>> = None;
        let mut flip_y = false;
        let mut uv0 = [1.0f32, 0.0, 0.0];
        let mut uv1 = [0.0f32, 1.0, 0.0];
        if let Some(t) = &m.map {
            let (flip, u) = {
                let tt = t.r();
                (tt.flip_y, tt.uv_transform())
            };
            let arc = self.gfx_tex(t);
            flip_y = flip;
            uv0 = [u[0] as f32, u[3] as f32, u[6] as f32];
            uv1 = [u[1] as f32, u[4] as f32, u[7] as f32];
            map_gtex = Some(arc);
        }

        let shading = match tag {
            1 => gfx::ShadingModel::Points,
            2 | 3 => gfx::ShadingModel::Line,
            4 => gfx::ShadingModel::Sprite,
            _ => match m.kind {
                MatKind::Basic | MatKind::LineBasic | MatKind::Depth => gfx::ShadingModel::Unlit,
                MatKind::Lambert | MatKind::Standard => gfx::ShadingModel::Lambert,
                MatKind::Phong => gfx::ShadingModel::Phong,
                MatKind::Points => gfx::ShadingModel::Points,
                MatKind::Sprite => gfx::ShadingModel::Sprite,
            },
        };
        let primitive = match tag {
            1 => gfx::Primitive::Points,
            2 => gfx::Primitive::Lines,
            3 => gfx::Primitive::LineStrip,
            4 => gfx::Primitive::Sprite,
            _ => match m.kind {
                MatKind::Points => gfx::Primitive::Points,
                MatKind::Sprite => gfx::Primitive::Sprite,
                _ => gfx::Primitive::Triangles,
            },
        };
        let cull = match m.side {
            Side::Front => gfx::CullMode::Back,
            Side::Back => gfx::CullMode::Front,
            Side::Double => gfx::CullMode::None,
        };
        let blending = if m.blending == Blending::Normal && !m.transparent {
            gfx::BlendMode::None
        } else {
            match m.blending {
                Blending::None => gfx::BlendMode::None,
                Blending::Normal => gfx::BlendMode::Normal,
                Blending::Additive => gfx::BlendMode::Additive,
                Blending::Subtractive => gfx::BlendMode::Subtractive,
                Blending::Multiply => gfx::BlendMode::Multiply,
            }
        };

        let mut patch = gfx::MaterialPatch::None;
        let mut gm_water: Option<gfx::WaterSettings> = None;
        let mut arch = [0.0f32; 4];
        let mut patch_params = [0.0f32; 16];
        let mut bump_gtex: Option<Arc<gfx::Texture>> = None;
        match &m.patch {
            Patch::ArchUV { scale_x, scale_y, wallpaper, detail, plane_shift } => {
                arch = [*scale_x as f32, *scale_y as f32, if *wallpaper { 1.0 } else { 0.0 }, *plane_shift as f32];
                let det = if let Some(d) = detail {
                    let bump = self.gfx_tex(&d.map);
                    bump_gtex = Some(bump);
                    Some(gfx::ArchDetail { texture: None, metres: d.metres as f32, tint: d.tint as f32, relief: d.relief as f32 })
                } else {
                    None
                };
                patch = gfx::MaterialPatch::ArchUv {
                    scale_x: *scale_x as f32,
                    scale_y: *scale_y as f32,
                    wallpaper: *wallpaper,
                    plane_shift: *plane_shift as f32,
                    detail: det,
                };
            }
            Patch::SkinDetail { map, scale, shine, cavity, .. } => {
                let bm = m.bump_map.as_ref().unwrap_or(map);
                bump_gtex = Some(self.gfx_tex(bm));
                patch = gfx::MaterialPatch::SkinDetail { scale: *scale as f32, shine: *shine as f32, cavity: *cavity as f32 };
            }
            Patch::WatcherSheet { map, scale, .. } => {
                let bm = m.bump_map.as_ref().unwrap_or(map);
                bump_gtex = Some(self.gfx_tex(bm));
                patch = gfx::MaterialPatch::WatcherSheet { scale: *scale as f32 };
            }
            Patch::SmilerEye => patch = gfx::MaterialPatch::SmilerEye,
            Patch::Shadow { edge } => {
                let pu = m.patch_uniforms.borrow().f;
                patch_params[0] = pu[0];
                patch_params[1] = pu[1];
                patch = gfx::MaterialPatch::Shadow { edge: *edge };
            }
            Patch::Stairwell { kind } => patch = gfx::MaterialPatch::Stairwell { kind: *kind },
            Patch::WindowView => {
                patch_params = m.patch_uniforms.borrow().f;
                patch = gfx::MaterialPatch::WindowView;
            }
            Patch::Glass => {
                patch_params = m.patch_uniforms.borrow().f;
                patch = gfx::MaterialPatch::Glass;
            }
            Patch::Water => {
                let f = m.patch_uniforms.borrow().f;
                gm_water = Some(gfx::WaterSettings {
                    ior: if f[0] > 1.0 { f[0] } else { 1.33 },
                    absorption: [f[1], f[2], f[3]],
                    scatter: [f[4], f[5], f[6]],
                    scatter_amount: f[7],
                    caustic: None,
                    caustic_repeat: 4.8,
                    caustic_strength: 1.0,
                });
            }
            Patch::None | Patch::Named(_) => {}
        }

        let ei = m.emissive_intensity;
        let mut gm = gfx::Material::new(m.name.clone());
        gm.base_color = [m.color.r as f32, m.color.g as f32, m.color.b as f32];
        gm.base_color_map = map_gtex;
        gm.emissive = [(m.emissive.r * ei) as f32, (m.emissive.g * ei) as f32, (m.emissive.b * ei) as f32];
        gm.emissive_strength = 1.0;
        gm.specular = [m.specular.r as f32, m.specular.g as f32, m.specular.b as f32];
        gm.shininess = m.shininess as f32;
        gm.opacity = m.opacity as f32;
        gm.transparent = m.transparent;
        gm.alpha_test = m.alpha_test as f32;
        gm.blending = blending;
        gm.cull = cull;
        gm.double_sided = m.side == Side::Double;
        gm.depth_write = m.depth_write;
        gm.depth_test = m.depth_test;
        gm.color_write = m.color_write;
        gm.vertex_colors = m.vertex_colors;
        gm.use_fog = m.fog && scene_fog;
        gm.tone_mapped = m.tone_mapped;
        gm.flat_shading = m.flat_shading;
        gm.wear = m.wear as f32;
        gm.wear_use = m.wear_use as f32;
        gm.specular_strength = 1.0;
        gm.map_uv0 = uv0;
        gm.map_uv1 = uv1;
        gm.flip_y = flip_y;
        gm.bump_scale = m.bump_scale as f32;
        gm.has_bump = bump_gtex.is_some();
        gm.bump_map = bump_gtex;
        gm.patch = patch;
        gm.patch_params = patch_params;
        gm.water = gm_water;
        gm.arch = arch;
        gm.shading = shading;
        gm.size = m.size as f32;
        gm.size_attenuation = m.size_attenuation;
        gm.rotation = m.rotation as f32;
        gm.line_width = m.line_width as f32;
        gm.primitive = primitive;
        gm.polygon_offset = if m.polygon_offset { Some([m.polygon_offset_units as f32, m.polygon_offset_factor as f32]) } else { None };
        gm.portal = m.portal.as_ref().map(|p| p.borrow().f);

        let mut h = Fnv::new();
        hash_material(&mut h, &gm, tag, scene_fog);
        let hash = h.0;
        if let Some(e) = self.materials.get(&key)
            && e.hash == hash
            && e.weak.upgrade().is_some_and(|rc| Rc::ptr_eq(&rc, &mat.0))
        {
            return e.material.clone();
        }
        let existing_id = self.materials.get(&key).map(|e| e.id);
        let gfx_id = match existing_id {
            Some(id) => id,
            None => {
                let id = self.next_material_id;
                self.next_material_id += 1;
                id
            }
        };
        gm.id = gfx_id;
        let arc = Arc::new(gm);
        self.materials.insert(key, MatEntry { hash, id: gfx_id, material: arc.clone(), weak: Rc::downgrade(&mat.0) });
        arc
    }

    fn gfx_mesh(
        &mut self,
        geo: &crate::geometry::Geo,
        start: usize,
        count: usize,
        indexed: bool,
        node: Option<(&Obj, &Mat4)>,
    ) -> Arc<gfx::Mesh> {
        let (geo_id, geo_version) = {
            let gg = geo.0.borrow();
            (gg.id, gg.version)
        };
        let mut dynamic_node = 0u64;
        let mut node_weak: Option<Weak<RefCell<Node>>> = None;
        let mut dyn_hash = 0u64;
        let mut morph_count = 0usize;
        let mut inf = [0.0f32; 8];
        let mut skin: Option<SkinState> = None;
        if let Some((obj, world)) = node {
            let n = obj.r();
            {
                let gg = geo.0.borrow();
                morph_count = if !n.morph_influences.is_empty() { gg.morph_position.len().min(8) } else { 0 };
            }
            for (i, v) in n.morph_influences.iter().take(8).enumerate() {
                inf[i] = *v as f32;
            }
            if let Kind::Skinned { skeleton: Some(sk), bind_matrix, .. } = &n.kind {
                let bind = bind_matrix.to_f32();
                let bind_inv = world.inverted().to_f32();
                let bones: Vec<[f32; 16]> =
                    sk.bones.iter().zip(sk.bone_inverses.iter()).map(|(b, inv)| Mat4::mul(&b.matrix_world(), inv).to_f32()).collect();
                skin = Some(SkinState { bind, bind_inv, bones });
            }
            if morph_count > 0 || skin.is_some() {
                dynamic_node = n.id;
                node_weak = Some(Rc::downgrade(&obj.0));
                let mut h = Fnv::new();
                h.u64(geo_version);
                h.u64(morph_count as u64);
                for k in 0..morph_count {
                    h.f32(inf[k]);
                }
                match &skin {
                    Some(s) => {
                        h.u8(1);
                        for v in s.bind {
                            h.f32(v);
                        }
                        for v in s.bind_inv {
                            h.f32(v);
                        }
                        h.u64(s.bones.len() as u64);
                        for b in &s.bones {
                            for v in *b {
                                h.f32(v);
                            }
                        }
                    }
                    None => h.u8(0),
                }
                dyn_hash = h.0;
            }
        }
        let key = MeshKey { geo_id, start: start as u64, count: count as u64, indexed, dynamic_node };
        if let Some(e) = self.meshes.get(&key)
            && e.geo_version == geo_version
            && e.dyn_hash == dyn_hash
            && e.geo.upgrade().is_some_and(|rc| Rc::ptr_eq(&rc, &geo.0))
            && match (&e.node, &node_weak) {
                (None, None) => true,
                (Some(a), Some(b)) => a.strong_count() > 0 && Weak::ptr_eq(a, b),
                _ => false,
            }
        {
            return e.mesh.clone();
        }
        let existing = self.meshes.get(&key).map(|e| (e.gfx_id, e.revision));
        let (gfx_id, revision) = match existing {
            Some((id, rev)) => (id, rev.wrapping_add(1)),
            None => {
                let id = self.next_mesh_id;
                self.next_mesh_id += 1;
                (id, 1)
            }
        };
        let mesh = {
            let gg = geo.0.borrow();
            build_gfx_mesh(&gg, start, count, indexed, morph_count, &inf, skin.as_ref(), gfx_id, revision)
        };
        let arc = Arc::new(mesh);
        self.meshes.insert(
            key,
            MeshEntry { gfx_id, revision, geo_version, dyn_hash, geo: Rc::downgrade(&geo.0), node: node_weak, mesh: arc.clone() },
        );
        arc
    }

    fn inst_data(&mut self, obj: &Obj, node_id: u64, inst: &InstanceData, bounds: Sphere) -> Arc<gfx::InstanceBatchData> {
        let count = inst.count.min(inst.matrices.len());
        // Every mutation of instance matrices, colours, wear or count bumps
        // InstanceData::version (scene::Obj setters and instances_changed), so
        // the version is the cache key: no per-frame hashing of matrices.
        if let Some(e) = self.instances.get(&node_id)
            && e.version == inst.version
            && e.count == count
            && e.node.strong_count() > 0
            && e.node.upgrade().is_some_and(|rc| Rc::ptr_eq(&rc, &obj.0))
        {
            return e.data.clone();
        }
        let matrices: Vec<[f32; 16]> = inst.matrices.iter().take(count).map(|m| m.to_f32()).collect();
        let colors: Option<Vec<[f32; 4]>> = inst.colors.as_ref().map(|cs| {
            (0..count)
                .map(|i| match cs.get(i) {
                    Some(c) => [c.r as f32, c.g as f32, c.b as f32, 0.0],
                    None => [1.0, 1.0, 1.0, 0.0],
                })
                .collect()
        });
        let wear: Option<Vec<[f32; 4]>> = inst.use_wear.as_ref().map(|ws| {
            (0..count)
                .map(|i| match ws.get(i) {
                    Some(w) => [w.handled as f32, w.chips as f32, w.floor as f32, 0.0],
                    None => [0.0, 0.0, 0.0, 0.0],
                })
                .collect()
        });
        let id = INST_ID_BASE.wrapping_add(node_id);
        let revision = self.instances.get(&node_id).map(|e| e.data.revision.wrapping_add(1)).unwrap_or(1);
        let data = Arc::new(gfx::InstanceBatchData {
            id,
            revision,
            matrices,
            colors,
            wear,
            bounds_center: [bounds.center.x, bounds.center.y, bounds.center.z],
            bounds_radius: bounds.radius,
        });
        self.instances.insert(node_id, InstEntry { version: inst.version, count, node: Rc::downgrade(&obj.0), data: data.clone() });
        data
    }

    fn sprite_mesh(&mut self) -> Arc<gfx::Mesh> {
        if let Some(m) = &self.sprite_dummy {
            return m.clone();
        }
        let verts = vec![
            gfx::MeshVertex { position: [-0.5, -0.5, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] },
            gfx::MeshVertex { position: [0.5, -0.5, 0.0], normal: [0.0, 1.0, 0.0], uv: [1.0, 0.0] },
            gfx::MeshVertex { position: [-0.5, 0.5, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.0, 1.0] },
            gfx::MeshVertex { position: [0.5, 0.5, 0.0], normal: [0.0, 1.0, 0.0], uv: [1.0, 1.0] },
        ];
        let indices = vec![0, 1, 2, 2, 1, 3];
        let mesh = Arc::new(gfx::Mesh::from_vertices(verts, indices).with_identity(SPRITE_MESH_ID, 1));
        self.sprite_dummy = Some(mesh.clone());
        mesh
    }

    fn sweep(&mut self) {
        self.textures.retain(|_, e| e.weak.strong_count() > 0);
        self.materials.retain(|_, e| e.weak.strong_count() > 0);
        self.instances.retain(|_, e| e.node.strong_count() > 0);
        self.meshes.retain(|_, e| {
            let geo_alive = e.geo.strong_count() > 0;
            let node_alive = match &e.node {
                Some(w) => w.strong_count() > 0,
                None => true,
            };
            geo_alive && node_alive
        });
        let mut live_meshes: HashSet<u64> = self.meshes.values().map(|e| e.gfx_id).collect();
        if self.sprite_dummy.is_some() {
            live_meshes.insert(SPRITE_MESH_ID);
        }
        let live_textures: HashSet<u64> = self.textures.values().map(|e| e.gfx.id).collect();
        let live_instances: HashSet<u64> = self.instances.values().map(|e| e.data.id).collect();
        self.gfx.retain_resources(&live_meshes, &live_textures, &live_instances);
    }

    #[allow(clippy::too_many_arguments, reason = "the public renderer signature mirrors the old one")]
    pub fn render(
        &mut self,
        scene: &Obj,
        camera: &Obj,
        globals: &RenderGlobals,
        overlays: &[OverlayOp<'_>],
        target: &ProtocolObject<dyn MTLTexture>,
        out_w: usize,
        out_h: usize,
    ) -> FrameDone {
        let t_start = std::time::Instant::now();
        self.frame_no += 1;
        if self.frame_no.is_multiple_of(120) {
            self.sweep();
        }

        let pr = globals.pixel_ratio.clamp(0.25, 2.0);
        let rw = ((out_w as f64) * pr).round().max(1.0) as usize;
        let rh = ((out_h as f64) * pr).round().max(1.0) as usize;

        scene.update_matrix_world(false);
        if camera.parent().is_none() {
            camera.update_matrix_world(false);
        }
        let cam_world = camera.matrix_world();
        let view = cam_world.inverted();
        let cam = camera.r().kind.clone();
        let proj_gl = match &cam {
            Kind::Camera(c) => c.projection(),
            _ => Mat4::IDENTITY,
        };
        let proj_screen = Mat4::mul(&proj_gl, &view);
        let frustum = Frustum::from_matrix(&proj_screen);
        let eye = cam_world.get_position();

        let mut items: Vec<Item> = vec![];
        let mut ambient = [0.0f64; 3];
        let mut hemi_sky = [0.0f32; 3];
        let mut hemi_gnd = [0.0f32; 3];
        let mut hemi_dir: Option<[f32; 3]> = None;
        let mut gfx_lights: Vec<gfx::Light> = Vec::new();
        let mut legacy_lights: u32 = 0;
        let fog = globals.fog;
        collect(scene, &frustum, &proj_screen, eye, 0, &mut items, &mut |n: &Node| {
            let mw = n.matrix_world;
            let wp = Vec3::new(mw.e[12], mw.e[13], mw.e[14]);
            match &n.kind {
                Kind::AmbientLight(l) => {
                    ambient[0] += l.color.r * l.intensity;
                    ambient[1] += l.color.g * l.intensity;
                    ambient[2] += l.color.b * l.intensity;
                }
                Kind::HemisphereLight(l) => {
                    let sky = [(l.color.r * l.intensity) as f32, (l.color.g * l.intensity) as f32, (l.color.b * l.intensity) as f32];
                    let gnd = [
                        (l.ground_color.r * l.intensity) as f32,
                        (l.ground_color.g * l.intensity) as f32,
                        (l.ground_color.b * l.intensity) as f32,
                    ];
                    for k in 0..3 {
                        hemi_sky[k] += sky[k];
                        hemi_gnd[k] += gnd[k];
                    }
                    if hemi_dir.is_none() {
                        hemi_dir = Some([wp.x as f32, wp.y as f32, wp.z as f32]);
                    }
                }
                Kind::PointLight(l) => {
                    legacy_lights += 1;
                    if l.intensity != 0.0 {
                        let color = [(l.color.r * l.intensity) as f32, (l.color.g * l.intensity) as f32, (l.color.b * l.intensity) as f32];
                        let dist = if l.distance > 0.0 { l.distance as f32 } else { 0.0 };
                        let range = if l.distance > 0.0 { l.distance as f32 } else { 1e4 };
                        gfx_lights
                            .push(gfx::Light::point(wp, color, 1.0, range).with_decay(l.decay as f32).with_cutoff(dist).with_shadow(false));
                    }
                }
                Kind::SpotLight(l) => {
                    legacy_lights += 1;
                    if l.intensity != 0.0 {
                        let tw = l.target.as_ref().map_or(Vec3::ZERO, |t| t.r().matrix_world.get_position());
                        let color = [(l.color.r * l.intensity) as f32, (l.color.g * l.intensity) as f32, (l.color.b * l.intensity) as f32];
                        let dist = if l.distance > 0.0 { l.distance as f32 } else { 0.0 };
                        let range = if l.distance > 0.0 { l.distance as f32 } else { 1e4 };
                        gfx_lights.push(
                            gfx::Light::spot(
                                wp,
                                tw,
                                color,
                                1.0,
                                range,
                                (l.angle * (1.0 - l.penumbra)).to_degrees() as f32,
                                l.angle.to_degrees() as f32,
                            )
                            .with_decay(l.decay as f32)
                            .with_cutoff(dist)
                            .with_shadow(false),
                        );
                    }
                }
                _ => {}
            }
        });

        let (mut opaque, mut transp): (Vec<Item>, Vec<Item>) = items.into_iter().partition(|i| !i.transparent);
        opaque.sort_by(|a, b| {
            a.group_order
                .cmp(&b.group_order)
                .then(a.render_order.cmp(&b.render_order))
                .then(a.mat_id.cmp(&b.mat_id))
                .then(a.z.partial_cmp(&b.z).unwrap_or(std::cmp::Ordering::Equal))
                .then(a.id.cmp(&b.id))
        });
        transp.sort_by(|a, b| {
            a.group_order
                .cmp(&b.group_order)
                .then(a.render_order.cmp(&b.render_order))
                .then(b.z.partial_cmp(&a.z).unwrap_or(std::cmp::Ordering::Equal))
                .then(a.id.cmp(&b.id))
        });

        let ll_gtex = globals.ll.map.as_ref().map(|t| self.gfx_tex(t));

        let mut gscene = gfx::Scene::new();
        let mut order: u64 = 0;
        let scene_fog = fog.is_some();
        for it in opaque.iter().chain(transp.iter()) {
            let n = it.obj.r();
            let uw = n.use_wear;
            let wear = [uw.handled as f32, uw.chips as f32, uw.floor as f32, 0.0];
            match &n.kind {
                Kind::Instanced { inst, .. } => {
                    if inst.count.min(inst.matrices.len()) == 0 {
                        continue;
                    }
                    let Some(geo) = &it.geo else { continue };
                    let Some((start, count, indexed)) = draw_range(&geo.r(), it.group) else { continue };
                    let mesh = self.gfx_mesh(geo, start, count, indexed, Some((&it.obj, &it.world)));
                    let material = self.gfx_material(&it.mat, 0, scene_fog);
                    let data = self.inst_data(&it.obj, it.id, inst, it.bounds);
                    let mut use_wear = wear;
                    use_wear[3] = if inst.use_wear.is_some() { 1.0 } else { 0.0 };
                    let batch = gfx::InstanceBatch {
                        mesh,
                        material,
                        model: it.world,
                        instances: data,
                        cast_shadow: false,
                        visible: true,
                        use_wear,
                        order,
                    };
                    order += 1;
                    gscene.add_batch(batch);
                }
                Kind::Mesh { .. } | Kind::Skinned { .. } | Kind::Points { .. } | Kind::Line { .. } => {
                    let tag = match &n.kind {
                        Kind::Points { .. } => 1u8,
                        Kind::Line { segments, .. } => {
                            if *segments {
                                2u8
                            } else {
                                3u8
                            }
                        }
                        _ => 0u8,
                    };
                    let Some(geo) = &it.geo else { continue };
                    let Some((start, count, indexed)) = draw_range(&geo.r(), it.group) else { continue };
                    let mesh = self.gfx_mesh(geo, start, count, indexed, Some((&it.obj, &it.world)));
                    let material = self.gfx_material(&it.mat, tag, scene_fog);
                    let instance = gfx::Instance {
                        mesh,
                        material,
                        model: it.world,
                        cast_shadow: false,
                        visible: true,
                        ignore_frustum: true,
                        use_wear: wear,
                        sprite_center: [0.5, 0.5],
                        order,
                        bounds_center: [it.bounds.center.x, it.bounds.center.y, it.bounds.center.z],
                        bounds_radius: it.bounds.radius,
                    };
                    order += 1;
                    gscene.add_instance(instance);
                }
                Kind::Sprite { center, .. } => {
                    let mesh = self.sprite_mesh();
                    let material = self.gfx_material(&it.mat, 4, scene_fog);
                    let instance = gfx::Instance {
                        mesh,
                        material,
                        model: it.world,
                        cast_shadow: false,
                        visible: true,
                        ignore_frustum: true,
                        use_wear: wear,
                        sprite_center: [center.x as f32, center.y as f32],
                        order,
                        bounds_center: [it.bounds.center.x, it.bounds.center.y, it.bounds.center.z],
                        bounds_radius: it.bounds.radius,
                    };
                    order += 1;
                    gscene.add_instance(instance);
                }
                _ => {}
            }
        }
        for l in gfx_lights {
            gscene.add_light(l);
        }

        let mut forward = Vec3::new(-cam_world.e[8], -cam_world.e[9], -cam_world.e[10]);
        if forward.length_sq() < 1e-24 {
            forward = Vec3::new(0.0, 0.0, -1.0);
        }
        forward.normalize();
        let mut up = Vec3::new(cam_world.e[4], cam_world.e[5], cam_world.e[6]);
        if up.length_sq() < 1e-24 {
            up = Vec3::new(0.0, 1.0, 0.0);
        }
        up.normalize();
        let cam_target = eye.added(forward);
        let gcam = match &cam {
            Kind::Camera(c) => {
                gfx::Camera::look_at(eye, cam_target, c.fov, c.near, c.far).with_up(up).with_aspect(Some(c.aspect)).with_zoom(c.zoom)
            }
            _ => gfx::Camera::look_at(eye, cam_target, 90.0, 0.05, 1000.0)
                .with_up(up)
                .with_aspect(Some(out_w as f64 / out_h.max(1) as f64))
                .with_zoom(1.0),
        };

        let ll = &globals.ll;
        let env = gfx::Environment {
            ambient_sky: hemi_sky,
            ambient_ground: hemi_gnd,
            ambient_intensity: 1.0,
            background: [globals.background.r as f32, globals.background.g as f32, globals.background.b as f32],
            fog_color: match fog {
                Some((c, _)) => [c.r as f32, c.g as f32, c.b as f32],
                None => [0.0; 3],
            },
            fog_density: fog.map_or(0.0, |(_, d)| d as f32),
            fog_anisotropy: 0.0,
            fog_max_distance: 0.0,
            ambient: [ambient[0] as f32, ambient[1] as f32, ambient[2] as f32],
            hemisphere_dir: hemi_dir.unwrap_or([0.0, 1.0, 0.0]),
            light_map: Some(gfx::LightMapSettings {
                texture: ll_gtex,
                on: ll.on,
                grid: [ll.grid[0] as f32, ll.grid[1] as f32, ll.grid[2] as f32, ll.grid[3] as f32],
                scale: ll.scale as f32,
                amb_d: [ll.amb_d.x as f32, ll.amb_d.y as f32, ll.amb_d.z as f32],
                sky_d: [ll.sky_d.x as f32, ll.sky_d.y as f32, ll.sky_d.z as f32],
                gnd_d: [ll.gnd_d.x as f32, ll.gnd_d.y as f32, ll.gnd_d.z as f32],
                fog_lit: [ll.fog_lit.r as f32, ll.fog_lit.g as f32, ll.fog_lit.b as f32],
                fog_ratio: ll.fog_ratio as f32,
                floor_occlusion: globals.floor_occlusion as f32,
                floor_base: globals.floor_base as f32,
                floor_step: globals.floor_step as f32,
                floor_gaps: globals.floor_gaps,
                corner_occlusion: globals.corner_occlusion as f32,
            }),
        };
        let settings = gfx::FrameSettings {
            environment: env,
            post: gfx::PostSettings { ssr_intensity: 0.5, ..gfx::PostSettings::default() },
            time: 0.0,
            shadows: false,
            ssao: true,
            ssr: true,
            planar: None,
            water_phase: 0.0,
            water_drift: [0.0, 0.0],
            ripples: Vec::new(),
            probe: None,
            volumetric_fog: false,
            shadow_resolution: 256,
            shadow_softness: 1.5,
            style: gfx::FrameStyle::Legacy,
            scene_filter: globals.scene_filter.clone(),
        };

        let external: &ProtocolObject<dyn MTLTexture> = target;
        let native = gfx::NativeTexture((&external as *const &ProtocolObject<dyn MTLTexture>) as *mut c_void);
        let stats = unsafe { self.gfx.render_to_native(&gscene, &gcam, &settings, overlays, rw as u32, rh as u32, native) }
            .unwrap_or_else(|e| panic!("gfx render: {e}"));
        self.info = RenderInfo {
            calls: stats.draw_calls,
            triangles: stats.triangles,
            points: stats.points,
            lines: stats.lines,
            lights: legacy_lights,
            programs: stats.programs,
            frame_ms: t_start.elapsed().as_secs_f64() * 1000.0,
        };
        self.drawn += 1;
        FrameDone { seconds: if stats.gpu_ms > 0.0 { stats.gpu_ms / 1000.0 } else { stats.frame_ms / 1000.0 } }
    }

    /// Read a texture back (screenshots). BGRA -> RGBA.
    pub fn read_texture(&self, tex: &ProtocolObject<dyn MTLTexture>) -> (usize, usize, Vec<u8>) {
        let (w, h) = (tex.width(), tex.height());
        let mut out = vec![0u8; w * h * 4];
        unsafe {
            tex.getBytes_bytesPerRow_fromRegion_mipmapLevel(
                NonNull::new(out.as_mut_ptr() as *mut c_void).unwrap(),
                w * 4,
                MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w, height: h, depth: 1 } },
                0,
            );
        }
        for px in out.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
            px[3] = 255;
        }
        (w, h, out)
    }

    /// An offscreen target the size of a window (screenshots, headless runs).
    pub fn offscreen_target(&self, w: usize, h: usize) -> MTex {
        unsafe {
            let d =
                MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(MTLPixelFormat::BGRA8Unorm, w, h, false);
            d.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
            d.setStorageMode(MTLStorageMode::Shared);
            self.device.newTextureWithDescriptor(&d).unwrap()
        }
    }
}

struct Fnv(u64);
impl Fnv {
    fn new() -> Fnv {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
    fn u8(&mut self, v: u8) {
        self.0 ^= v as u64;
        self.0 = self.0.wrapping_mul(0x100_0000_01b3);
    }
    fn u32(&mut self, v: u32) {
        for b in v.to_le_bytes() {
            self.u8(b);
        }
    }
    fn u64(&mut self, v: u64) {
        for b in v.to_le_bytes() {
            self.u8(b);
        }
    }
    fn f32(&mut self, v: f32) {
        self.u32(v.to_bits());
    }
}

fn hash_tex_opt(h: &mut Fnv, t: &Option<Arc<gfx::Texture>>) {
    match t {
        Some(t) => {
            h.u8(1);
            h.u64(t.id);
            h.u64(t.revision);
        }
        None => h.u8(0),
    }
}

fn hash_material(h: &mut Fnv, m: &gfx::Material, tag: u8, scene_fog: bool) {
    h.u8(tag);
    h.u8(scene_fog as u8);
    for v in m.base_color {
        h.f32(v);
    }
    hash_tex_opt(h, &m.base_color_map);
    hash_tex_opt(h, &m.normal_map);
    h.f32(m.normal_scale);
    hash_tex_opt(h, &m.orm_map);
    h.f32(m.roughness);
    h.f32(m.metallic);
    h.f32(m.occlusion);
    for v in m.emissive {
        h.f32(v);
    }
    h.f32(m.emissive_strength);
    hash_tex_opt(h, &m.emissive_map);
    for v in m.uv_scale {
        h.f32(v);
    }
    for v in m.uv_offset {
        h.f32(v);
    }
    h.u8(m.double_sided as u8);
    h.u8(match m.shading {
        gfx::ShadingModel::Pbr => 0,
        gfx::ShadingModel::Unlit => 1,
        gfx::ShadingModel::Lambert => 2,
        gfx::ShadingModel::Phong => 3,
        gfx::ShadingModel::Sprite => 4,
        gfx::ShadingModel::Points => 5,
        gfx::ShadingModel::Line => 6,
    });
    h.f32(m.opacity);
    h.u8(m.transparent as u8);
    h.f32(m.alpha_test);
    h.u8(match m.blending {
        gfx::BlendMode::None => 0,
        gfx::BlendMode::Normal => 1,
        gfx::BlendMode::Additive => 2,
        gfx::BlendMode::Subtractive => 3,
        gfx::BlendMode::Multiply => 4,
    });
    h.u8(match m.cull {
        gfx::CullMode::Back => 0,
        gfx::CullMode::Front => 1,
        gfx::CullMode::None => 2,
    });
    h.u8(m.depth_write as u8);
    h.u8(m.depth_test as u8);
    h.u8(m.color_write as u8);
    h.u8(m.vertex_colors as u8);
    h.u8(m.use_fog as u8);
    h.u8(m.tone_mapped as u8);
    h.u8(m.flat_shading as u8);
    h.f32(m.wear);
    h.f32(m.wear_use);
    for v in m.specular {
        h.f32(v);
    }
    h.f32(m.shininess);
    for v in m.map_uv0 {
        h.f32(v);
    }
    for v in m.map_uv1 {
        h.f32(v);
    }
    h.u8(m.flip_y as u8);
    hash_tex_opt(h, &m.bump_map);
    h.u8(m.has_bump as u8);
    h.f32(m.bump_scale);
    match &m.patch {
        gfx::MaterialPatch::None => h.u8(0),
        gfx::MaterialPatch::ArchUv { scale_x, scale_y, wallpaper, plane_shift, detail } => {
            h.u8(1);
            h.f32(*scale_x);
            h.f32(*scale_y);
            h.u8(*wallpaper as u8);
            h.f32(*plane_shift);
            match detail {
                Some(d) => {
                    h.u8(1);
                    hash_tex_opt(h, &d.texture);
                    h.f32(d.metres);
                    h.f32(d.tint);
                    h.f32(d.relief);
                }
                None => h.u8(0),
            }
        }
        gfx::MaterialPatch::SkinDetail { scale, shine, cavity } => {
            h.u8(2);
            h.f32(*scale);
            h.f32(*shine);
            h.f32(*cavity);
        }
        gfx::MaterialPatch::SmilerEye => h.u8(3),
        gfx::MaterialPatch::WatcherSheet { scale } => {
            h.u8(4);
            h.f32(*scale);
        }
        gfx::MaterialPatch::Shadow { edge } => {
            h.u8(5);
            h.u8(*edge as u8);
        }
        gfx::MaterialPatch::Stairwell { kind } => {
            h.u8(6);
            h.u32(*kind);
        }
        gfx::MaterialPatch::WindowView => h.u8(7),
        gfx::MaterialPatch::Glass => h.u8(8),
    }
    for v in m.patch_params {
        h.f32(v);
    }
    for v in m.arch {
        h.f32(v);
    }
    h.f32(m.specular_strength);
    h.f32(m.size);
    h.u8(m.size_attenuation as u8);
    h.f32(m.rotation);
    h.f32(m.line_width);
    h.u8(match m.primitive {
        gfx::Primitive::Triangles => 0,
        gfx::Primitive::Points => 1,
        gfx::Primitive::Lines => 2,
        gfx::Primitive::LineStrip => 3,
        gfx::Primitive::Sprite => 4,
    });
    match m.polygon_offset {
        Some(v) => {
            h.u8(1);
            for x in v {
                h.f32(x);
            }
        }
        None => h.u8(0),
    }
    match &m.portal {
        Some(p) => {
            h.u8(1);
            for x in p {
                h.f32(*x);
            }
        }
        None => h.u8(0),
    }
}

fn mat4_mul_f32(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut o = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
        }
    }
    o
}

fn mat4_vec4_f32(m: &[f32; 16], v: [f32; 4]) -> [f32; 4] {
    let mut o = [0.0f32; 4];
    for r in 0..4 {
        o[r] = m[r] * v[0] + m[4 + r] * v[1] + m[8 + r] * v[2] + m[12 + r] * v[3];
    }
    o
}

fn read_f32(v: &[f32], i: usize) -> f32 {
    v.get(i).copied().unwrap_or(0.0)
}
fn read2(v: &[f32], i: usize) -> [f32; 2] {
    [read_f32(v, i), read_f32(v, i + 1)]
}
fn read3(v: &[f32], i: usize) -> [f32; 3] {
    [read_f32(v, i), read_f32(v, i + 1), read_f32(v, i + 2)]
}
fn read4(v: &[f32], i: usize) -> [f32; 4] {
    [read_f32(v, i), read_f32(v, i + 1), read_f32(v, i + 2), read_f32(v, i + 3)]
}

fn draw_range(g: &Geometry, group: Option<(u32, u32)>) -> Option<(usize, usize, bool)> {
    let vcount = g.position.len() / 3;
    let icount = g.index.as_ref().map_or(vcount, |i| i.len());
    let mut start = 0usize;
    let mut count = icount;
    if let Some((s, c)) = group {
        start = s as usize;
        count = (c as usize).min(icount.saturating_sub(start));
    }
    let ds = g.draw_start as usize;
    let dc = g.draw_count as usize;
    let rs = start.max(ds);
    let re = (start + count).min(ds.saturating_add(dc));
    start = rs;
    count = re.saturating_sub(rs);
    if count == 0 {
        return None;
    }
    let indexed = g.index.as_ref().is_some_and(|i| !i.is_empty());
    Some((start, count, indexed))
}

#[allow(clippy::too_many_arguments, reason = "one free function builds a cached gfx mesh from all of its geometry inputs")]
fn build_gfx_mesh(
    geo: &Geometry,
    start: usize,
    count: usize,
    indexed: bool,
    morph_count: usize,
    inf: &[f32; 8],
    skin: Option<&SkinState>,
    gfx_id: u64,
    revision: u64,
) -> gfx::Mesh {
    let vcount = geo.position.len() / 3;
    let has_normals = !geo.normal.is_empty();
    let has_uvs = !geo.uv.is_empty();
    let dynamic = morph_count > 0 || skin.is_some();
    let mut verts: Vec<gfx::MeshVertex> = Vec::with_capacity(vcount);
    let mut rest_positions: Vec<[f32; 3]> = Vec::new();
    let mut rest_normals: Vec<[f32; 3]> = Vec::new();
    if dynamic {
        rest_positions.reserve(vcount);
        rest_normals.reserve(vcount);
    }
    let morph_n = morph_count > 0 && !geo.morph_normal.is_empty();
    let zero_bone = [0.0f32; 16];
    for i in 0..vcount {
        let idx3 = i * 3;
        let base_pos = read3(&geo.position, idx3);
        let base_nrm = if has_normals { read3(&geo.normal, idx3) } else { [0.0, 1.0, 0.0] };
        let uv = if has_uvs { read2(&geo.uv, i * 2) } else { [0.0, 0.0] };
        if dynamic {
            rest_positions.push(base_pos);
            rest_normals.push(base_nrm);
        }
        let mut pos = base_pos;
        let mut nrm = base_nrm;
        if morph_count > 0 {
            let mut sum = 0.0f32;
            for k in 0..morph_count {
                sum += inf[k];
            }
            let base = if geo.morph_relative { 1.0f32 } else { 1.0f32 - sum };
            let mut p = [base_pos[0] * base, base_pos[1] * base, base_pos[2] * base];
            let mut nn = [base_nrm[0] * base, base_nrm[1] * base, base_nrm[2] * base];
            for k in 0..morph_count {
                let w = inf[k];
                if let Some(mp) = geo.morph_position.get(k) {
                    let m = read3(mp, idx3);
                    p[0] += m[0] * w;
                    p[1] += m[1] * w;
                    p[2] += m[2] * w;
                }
                if morph_n && let Some(mn) = geo.morph_normal.get(k) {
                    let m = read3(mn, idx3);
                    nn[0] += m[0] * w;
                    nn[1] += m[1] * w;
                    nn[2] += m[2] * w;
                }
            }
            pos = p;
            if morph_n {
                nrm = nn;
            }
        }
        if let Some(sk) = skin {
            let si = read4(&geo.skin_index, i * 4);
            let sw = read4(&geo.skin_weight, i * 4);
            let lookup = |x: f32| -> usize {
                let k = x as i32;
                if k >= 0 && (k as usize) < sk.bones.len() { k as usize } else { usize::MAX }
            };
            let b0 = lookup(si[0]);
            let b1 = lookup(si[1]);
            let b2 = lookup(si[2]);
            let b3 = lookup(si[3]);
            let bx: &[f32; 16] = if b0 == usize::MAX { &zero_bone } else { &sk.bones[b0] };
            let by: &[f32; 16] = if b1 == usize::MAX { &zero_bone } else { &sk.bones[b1] };
            let bz: &[f32; 16] = if b2 == usize::MAX { &zero_bone } else { &sk.bones[b2] };
            let bw: &[f32; 16] = if b3 == usize::MAX { &zero_bone } else { &sk.bones[b3] };
            let mut src = [0.0f32; 16];
            for j in 0..16 {
                src[j] = sw[0] * bx[j] + sw[1] * by[j] + sw[2] * bz[j] + sw[3] * bw[j];
            }
            let tmp = mat4_mul_f32(&sk.bind_inv, &src);
            let sm = mat4_mul_f32(&tmp, &sk.bind);
            let nv = mat4_vec4_f32(&sm, [nrm[0], nrm[1], nrm[2], 0.0]);
            let sv = mat4_vec4_f32(&sk.bind, [pos[0], pos[1], pos[2], 1.0]);
            let a = mat4_vec4_f32(bx, sv);
            let b = mat4_vec4_f32(by, sv);
            let c = mat4_vec4_f32(bz, sv);
            let d = mat4_vec4_f32(bw, sv);
            let mut skv = [0.0f32; 4];
            for r in 0..4 {
                skv[r] = a[r] * sw[0] + b[r] * sw[1] + c[r] * sw[2] + d[r] * sw[3];
            }
            let out = mat4_vec4_f32(&sk.bind_inv, skv);
            pos = [out[0], out[1], out[2]];
            nrm = [nv[0], nv[1], nv[2]];
        }
        verts.push(gfx::MeshVertex { position: pos, normal: nrm, uv });
    }
    let indices: Vec<u32> =
        if indexed { geo.index.as_ref().unwrap()[start..start + count].to_vec() } else { (start as u32..(start + count) as u32).collect() };
    let cols = if geo.color.is_empty() {
        None
    } else {
        let size = if geo.color_size == 4 { 4u8 } else { 3u8 };
        let mut cs = Vec::with_capacity(vcount);
        for i in 0..vcount {
            if size == 4 {
                let c = read4(&geo.color, i * 4);
                cs.push([c[0], c[1], c[2], c[3]]);
            } else {
                let c = read3(&geo.color, i * 3);
                cs.push([c[0], c[1], c[2], 1.0]);
            }
        }
        Some((cs, size))
    };
    let mut mesh = gfx::Mesh::from_vertices(verts, indices);
    if dynamic {
        mesh = mesh.with_rest(rest_positions, rest_normals);
    }
    if let Some((cs, size)) = cols {
        mesh = mesh.with_colors(cs, size);
    }
    mesh.with_identity(gfx_id, revision)
}

fn collect(
    o: &Obj,
    frustum: &Frustum,
    proj_screen: &Mat4,
    eye: Vec3,
    group_order: i32,
    items: &mut Vec<Item>,
    light: &mut dyn FnMut(&Node),
) {
    if o.is_instanced() && o.drawn() {
        let missing = matches!(&o.r().kind, Kind::Instanced { inst, .. } if inst.bounding_sphere.is_none());
        if missing {
            o.compute_instanced_bounding_sphere();
        }
    }
    let n = o.r();
    if !n.visible || n.culled {
        return;
    }
    let mut go = group_order;
    let mw = n.matrix_world;
    match &n.kind {
        Kind::Group => go = n.render_order,
        Kind::AmbientLight(_) | Kind::HemisphereLight(_) | Kind::PointLight(_) | Kind::SpotLight(_) | Kind::DirectionalLight(_) => {
            light(&n)
        }
        Kind::Sprite { mat, .. } => {
            let local = Sphere { center: Vec3::ZERO, radius: std::f64::consts::FRAC_1_SQRT_2 };
            let mut sph = local;
            sph.apply_matrix4(&mw);
            if (!n.frustum_culled || frustum.intersects_sphere(&sph)) && mat.r().visible {
                let mut p = mw.get_position();
                p.apply_matrix4(proj_screen);
                let m = mat.clone();
                let mid = m.id();
                let tr = m.r().transparent;
                items.push(Item {
                    obj: o.clone(),
                    geo: None,
                    mat: m,
                    group: None,
                    group_order: go,
                    render_order: n.render_order,
                    z: p.z,
                    id: n.id,
                    mat_id: mid,
                    transparent: tr,
                    world: mw,
                    bounds: local,
                });
            }
        }
        Kind::Mesh { geo, mats } | Kind::Skinned { geo, mats, .. } | Kind::Instanced { geo, mats, .. } => {
            let local = match &n.kind {
                Kind::Instanced { inst, .. } => inst.bounding_sphere.unwrap_or_else(|| instanced_sphere(geo, inst)),
                Kind::Skinned { .. } => {
                    let s = geo.bounding_sphere();
                    Sphere { center: s.center, radius: s.radius * 1.35 + 0.3 }
                }
                _ => geo.bounding_sphere(),
            };
            let mut sph = local;
            sph.apply_matrix4(&mw);
            let in_band = n.lod.is_none_or(|(near, far)| {
                let o = mw.get_position();
                let d = ((o.x - eye.x) * (o.x - eye.x) + (o.z - eye.z) * (o.z - eye.z)).sqrt();
                d >= near && d < far
            });
            if in_band && (!n.frustum_culled || frustum.intersects_sphere(&sph)) {
                let mut p = local.center;
                p.apply_matrix4(&mw);
                p.apply_matrix4(proj_screen);
                if mats.len() > 1 {
                    let groups = geo.r().groups.clone();
                    for gr in groups {
                        if let Some(m) = mats.get(gr.material_index as usize) {
                            if !m.r().visible {
                                continue;
                            }
                            let mid = m.id();
                            let tr = m.r().transparent;
                            items.push(Item {
                                obj: o.clone(),
                                geo: Some(geo.clone()),
                                mat: m.clone(),
                                group: Some((gr.start, gr.count)),
                                group_order: go,
                                render_order: n.render_order,
                                z: p.z,
                                id: n.id,
                                mat_id: mid,
                                transparent: tr,
                                world: mw,
                                bounds: local,
                            });
                        }
                    }
                } else if let Some(m) = mats.first()
                    && m.r().visible
                {
                    let mid = m.id();
                    let tr = m.r().transparent;
                    items.push(Item {
                        obj: o.clone(),
                        geo: Some(geo.clone()),
                        mat: m.clone(),
                        group: None,
                        group_order: go,
                        render_order: n.render_order,
                        z: p.z,
                        id: n.id,
                        mat_id: mid,
                        transparent: tr,
                        world: mw,
                        bounds: local,
                    });
                }
            }
        }
        Kind::Points { geo, mat } | Kind::Line { geo, mat, .. } => {
            let local = geo.bounding_sphere();
            let mut sph = local;
            sph.apply_matrix4(&mw);
            if (!n.frustum_culled || frustum.intersects_sphere(&sph)) && mat.r().visible {
                let mut p = local.center;
                p.apply_matrix4(&mw);
                p.apply_matrix4(proj_screen);
                let mid = mat.id();
                let tr = mat.r().transparent;
                items.push(Item {
                    obj: o.clone(),
                    geo: Some(geo.clone()),
                    mat: mat.clone(),
                    group: None,
                    group_order: go,
                    render_order: n.render_order,
                    z: p.z,
                    id: n.id,
                    mat_id: mid,
                    transparent: tr,
                    world: mw,
                    bounds: local,
                });
            }
        }
        _ => {}
    }
    let kids = n.children.clone();
    drop(n);
    for k in &kids {
        collect(k, frustum, proj_screen, eye, go, items, light);
    }
}

fn instanced_sphere(geo: &crate::geometry::Geo, inst: &InstanceData) -> Sphere {
    let gs = geo.bounding_sphere();
    let mut b = Box3::empty();
    for m in inst.matrices.iter().take(inst.count) {
        let mut s = gs;
        s.apply_matrix4(m);
        b.expand_by_point(&(s.center - Vec3::new(s.radius, s.radius, s.radius)));
        b.expand_by_point(&(s.center + Vec3::new(s.radius, s.radius, s.radius)));
    }
    if b.is_empty() {
        return Sphere { center: Vec3::ZERO, radius: 0.0 };
    }
    let c = b.get_center();
    let mut r: f64 = 0.0;
    for m in inst.matrices.iter().take(inst.count) {
        let mut s = gs;
        s.apply_matrix4(m);
        r = r.max(s.center.distance_to(&c) + s.radius);
    }
    Sphere { center: c, radius: r }
}

struct Frustum {
    planes: [(Vec3, f64); 6],
}
impl Frustum {
    fn from_matrix(m: &Mat4) -> Frustum {
        let e = &m.e;
        let mk = |x: f64, y: f64, z: f64, w: f64| {
            let l = (x * x + y * y + z * z).sqrt();
            (Vec3::new(x / l, y / l, z / l), w / l)
        };
        Frustum {
            planes: [
                mk(e[3] - e[0], e[7] - e[4], e[11] - e[8], e[15] - e[12]),
                mk(e[3] + e[0], e[7] + e[4], e[11] + e[8], e[15] + e[12]),
                mk(e[3] + e[1], e[7] + e[5], e[11] + e[9], e[15] + e[13]),
                mk(e[3] - e[1], e[7] - e[5], e[11] - e[9], e[15] - e[13]),
                mk(e[3] - e[2], e[7] - e[6], e[11] - e[10], e[15] - e[14]),
                mk(e[3] + e[2], e[7] + e[6], e[11] + e[10], e[15] + e[14]),
            ],
        }
    }
    fn intersects_sphere(&self, s: &Sphere) -> bool {
        for (n, d) in &self.planes {
            if n.dot(&s.center) + d < -s.radius {
                return false;
            }
        }
        true
    }
}
