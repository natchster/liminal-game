//! macOS Metal implementation of `gfx::backend::Backend`.
//!
//! This is the only part of `engine::gfx` that talks to Metal: everything above
//! it (the scene, the frame preparation and the backend trait) is neutral Rust.
//! The renderer is a modern deferred pipeline:
//!
//! 1. depth-only shadow maps for up to four shadowed spot lights,
//! 2. a G-buffer pass (albedo + roughness, world normal + metallic, emissive + occlusion),
//! 3. a compute pass that bins local lights into 16x16 screen tiles,
//! 4. compute SSAO plus a depth-aware bilateral blur,
//! 5. deferred GGX/Lambert lighting with hemisphere ambient and analytic environment reflection,
//! 6. screen-space reflections,
//! 7. stateless compute particles drawn as additive camera-facing billboards,
//! 8. half-resolution ray-marched volumetric fog with shadow-map shafts,
//! 9. bloom (threshold, half-resolution separable blur twice),
//! 10. ACES tonemap, grade, vignette and sRGB encode into the target.

mod legacy;
mod uniforms;

use super::backend::{Backend, GfxError, ImageRgba, NativeTexture, RenderTargetId};
use super::frame::{FrameStats, RenderFrame, TILE_STRIDE};
use super::overlay::OverlayOp;
use super::scene::{Mesh, Texture, TextureAddress, TextureFormat};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::{NSError, NSString};
use objc2_metal::*;
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Instant;
use uniforms::{BlurU, FrameU, MaterialU, ObjectU, ParticleU, cols};

type Dev = ProtocolObject<dyn MTLDevice>;
type Buf = Retained<ProtocolObject<dyn MTLBuffer>>;
type MTex = Retained<ProtocolObject<dyn MTLTexture>>;
type Pipe = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;
type CompPipe = Retained<ProtocolObject<dyn MTLComputePipelineState>>;
type Sampler = Retained<ProtocolObject<dyn MTLSamplerState>>;
type DepthState = Retained<ProtocolObject<dyn MTLDepthStencilState>>;

const SHADERS: &str = concat!(
    include_str!("shaders/common.metal"),
    include_str!("shaders/gbuffer.metal"),
    include_str!("shaders/tile.metal"),
    include_str!("shaders/ssao.metal"),
    include_str!("shaders/lighting.metal"),
    include_str!("shaders/ssr.metal"),
    include_str!("shaders/water.metal"),
    include_str!("shaders/particles.metal"),
    include_str!("shaders/fog.metal"),
    include_str!("shaders/post.metal"),
    include_str!("shaders/legacy_common.metal"),
    include_str!("shaders/legacy.metal"),
    include_str!("shaders/overlay.metal"),
);

const FRAME_U_SIZE: usize = std::mem::size_of::<FrameU>();
const OBJECT_U_SIZE: usize = std::mem::size_of::<ObjectU>();
const MATERIAL_U_SIZE: usize = std::mem::size_of::<MaterialU>();

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

fn nserr(e: &NSError) -> String {
    e.localizedDescription().to_string()
}

fn bytes_ptr<T>(v: &T) -> NonNull<c_void> {
    NonNull::from(v).cast::<c_void>()
}

fn bytes_of_slice<T: Copy>(v: &[T]) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) }
}

fn alloc_buffer(device: &Dev, bytes: usize) -> Result<Buf, GfxError> {
    device
        .newBufferWithLength_options(bytes.max(16).next_multiple_of(16), MTLResourceOptions::StorageModeShared)
        .ok_or_else(|| GfxError::Backend("Metal buffer allocation failed".into()))
}

fn make_tex(device: &Dev, w: u32, h: u32, fmt: MTLPixelFormat, usage: MTLTextureUsage, storage: MTLStorageMode) -> Result<MTex, GfxError> {
    unsafe {
        let d = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(fmt, w as usize, h as usize, false);
        d.setUsage(usage);
        d.setStorageMode(storage);
        device.newTextureWithDescriptor(&d).ok_or_else(|| GfxError::Backend(format!("failed to allocate a {w}x{h} texture")))
    }
}

fn one_pixel(device: &Dev, rgba: [u8; 4]) -> Result<MTex, GfxError> {
    let tex = make_tex(device, 1, 1, MTLPixelFormat::RGBA8Unorm, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared)?;
    unsafe {
        tex.replaceRegion_mipmapLevel_withBytes_bytesPerRow(
            MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: 1, height: 1, depth: 1 } },
            0,
            NonNull::new(rgba.as_ptr() as *mut c_void).expect("non-null pixel pointer"),
            4,
        );
    }
    Ok(tex)
}

fn upload_texture(device: &Dev, t: &Texture) -> Result<MTex, GfxError> {
    if !t.is_valid() {
        return Err(GfxError::Backend(format!("texture {}x{} has an invalid payload", t.width, t.height)));
    }
    let fmt = match t.format {
        TextureFormat::Rgba8Srgb => MTLPixelFormat::RGBA8Unorm_sRGB,
        TextureFormat::Rgba8Linear => MTLPixelFormat::RGBA8Unorm,
        TextureFormat::R8 => MTLPixelFormat::R8Unorm,
    };
    let mips = t.mipmaps && t.width > 1 && t.height > 1;
    let tex = unsafe {
        let d =
            MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(fmt, t.width as usize, t.height as usize, mips);
        d.setUsage(MTLTextureUsage::ShaderRead);
        d.setStorageMode(MTLStorageMode::Shared);
        device
            .newTextureWithDescriptor(&d)
            .ok_or_else(|| GfxError::Backend(format!("failed to allocate texture {}x{}", t.width, t.height)))?
    };
    unsafe {
        tex.replaceRegion_mipmapLevel_withBytes_bytesPerRow(
            MTLRegion {
                origin: MTLOrigin { x: 0, y: 0, z: 0 },
                size: MTLSize { width: t.width as usize, height: t.height as usize, depth: 1 },
            },
            0,
            NonNull::new(t.data.as_ptr() as *mut c_void).ok_or_else(|| GfxError::Backend("texture data pointer".into()))?,
            t.width as usize * t.bytes_per_pixel(),
        );
    }
    Ok(tex)
}

/// Key of a cached sampler state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct SamplerKey {
    pub(super) addr: u8,
    pub(super) mips: bool,
    pub(super) nearest: bool,
    pub(super) mip_nearest: bool,
    pub(super) aniso: u8,
}

pub(super) fn sampler_key(t: &Texture) -> SamplerKey {
    let mips = t.mipmaps && t.width > 1 && t.height > 1;
    SamplerKey {
        addr: match t.address {
            TextureAddress::ClampToEdge => 0,
            TextureAddress::Repeat => 1,
            TextureAddress::Mirror => 2,
            TextureAddress::RepeatClampV => 3,
        },
        mips,
        nearest: t.nearest,
        mip_nearest: t.mip_nearest,
        aniso: if mips { t.anisotropy.clamp(1, 16) as u8 } else { 1 },
    }
}

fn make_sampler_state(device: &Dev, key: SamplerKey) -> Result<Sampler, GfxError> {
    let d = MTLSamplerDescriptor::new();
    let filter = if key.nearest { MTLSamplerMinMagFilter::Nearest } else { MTLSamplerMinMagFilter::Linear };
    d.setMinFilter(filter);
    d.setMagFilter(filter);
    d.setMipFilter(if key.mips {
        if key.mip_nearest { MTLSamplerMipFilter::Nearest } else { MTLSamplerMipFilter::Linear }
    } else {
        MTLSamplerMipFilter::NotMipmapped
    });
    let addr = match key.addr {
        1 => MTLSamplerAddressMode::Repeat,
        2 => MTLSamplerAddressMode::MirrorRepeat,
        _ => MTLSamplerAddressMode::ClampToEdge,
    };
    d.setSAddressMode(if key.addr == 3 { MTLSamplerAddressMode::Repeat } else { addr });
    d.setTAddressMode(if key.addr == 3 { MTLSamplerAddressMode::ClampToEdge } else { addr });
    if key.mips {
        d.setMaxAnisotropy(key.aniso as usize);
    }
    device.newSamplerStateWithDescriptor(&d).ok_or_else(|| GfxError::Pipeline("sampler state".into()))
}

fn make_shadow_sampler(device: &Dev) -> Result<Sampler, GfxError> {
    let d = MTLSamplerDescriptor::new();
    d.setMinFilter(MTLSamplerMinMagFilter::Linear);
    d.setMagFilter(MTLSamplerMinMagFilter::Linear);
    d.setMipFilter(MTLSamplerMipFilter::NotMipmapped);
    d.setSAddressMode(MTLSamplerAddressMode::ClampToEdge);
    d.setTAddressMode(MTLSamplerAddressMode::ClampToEdge);
    d.setCompareFunction(MTLCompareFunction::LessEqual);
    device.newSamplerStateWithDescriptor(&d).ok_or_else(|| GfxError::Pipeline("shadow sampler".into()))
}

pub(super) fn mesh_vertex_bytes(mesh: &Mesh) -> Vec<f32> {
    let mut vb: Vec<f32> = Vec::with_capacity(mesh.vertices.len() * 8);
    for v in &mesh.vertices {
        vb.extend_from_slice(&[v.position[0], v.position[1], v.position[2], v.normal[0], v.normal[1], v.normal[2], v.uv[0], v.uv[1]]);
    }
    vb
}

pub(super) fn mesh_rest_bytes(mesh: &Mesh) -> Vec<f32> {
    let n = mesh.vertices.len();
    let mut rb: Vec<f32> = Vec::with_capacity(n * 6);
    for i in 0..n {
        let v = &mesh.vertices[i];
        let p = mesh.rest_positions.as_ref().and_then(|r| r.get(i)).copied().unwrap_or(v.position);
        let nr = mesh.rest_normals.as_ref().and_then(|r| r.get(i)).copied().unwrap_or(v.normal);
        rb.extend_from_slice(&[p[0], p[1], p[2], nr[0], nr[1], nr[2]]);
    }
    rb
}

pub(super) fn mesh_color_bytes(mesh: &Mesh) -> Option<Vec<f32>> {
    let colors = mesh.colors.as_ref()?;
    let mut cb: Vec<f32> = Vec::with_capacity(mesh.vertices.len() * 4);
    for i in 0..mesh.vertices.len() {
        let c = colors.get(i).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]);
        cb.extend_from_slice(&c);
    }
    Some(cb)
}

fn write_f32(buf: &Buf, data: &[f32]) {
    unsafe {
        if !data.is_empty() {
            std::ptr::copy_nonoverlapping(data.as_ptr() as *const u8, buf.contents().as_ptr() as *mut u8, data.len() * 4);
        }
    }
}

fn write_u32(buf: &Buf, data: &[u32]) {
    unsafe {
        if !data.is_empty() {
            std::ptr::copy_nonoverlapping(data.as_ptr() as *const u8, buf.contents().as_ptr() as *mut u8, data.len() * 4);
        }
    }
}

fn build_gpu_mesh(device: &Dev, mesh: &Mesh) -> Result<GpuMesh, GfxError> {
    let vb = mesh_vertex_bytes(mesh);
    let rb = mesh_rest_bytes(mesh);
    let cb = mesh_color_bytes(mesh);
    let verts = alloc_buffer(device, vb.len() * 4)?;
    let rest = alloc_buffer(device, rb.len() * 4)?;
    let indices = alloc_buffer(device, mesh.indices.len() * 4)?;
    write_f32(&verts, &vb);
    write_f32(&rest, &rb);
    write_u32(&indices, &mesh.indices);
    let colors = match &cb {
        Some(data) => {
            let b = alloc_buffer(device, data.len() * 4)?;
            write_f32(&b, data);
            Some(b)
        }
        None => None,
    };
    Ok(GpuMesh { verts, rest, indices, colors, has_colors: cb.is_some(), index_count: mesh.indices.len(), revision: mesh.revision })
}

fn render_pipe(
    device: &Dev,
    lib: &ProtocolObject<dyn MTLLibrary>,
    vs: &str,
    fs: &str,
    formats: &[MTLPixelFormat],
    depth: Option<MTLPixelFormat>,
    additive: bool,
) -> Result<Pipe, GfxError> {
    let vf = lib.newFunctionWithName(&ns(vs)).ok_or_else(|| GfxError::Shader(format!("missing vertex function {vs}")))?;
    let ff = lib.newFunctionWithName(&ns(fs)).ok_or_else(|| GfxError::Shader(format!("missing fragment function {fs}")))?;
    let pd = MTLRenderPipelineDescriptor::new();
    pd.setVertexFunction(Some(&vf));
    pd.setFragmentFunction(Some(&ff));
    if let Some(d) = depth {
        pd.setDepthAttachmentPixelFormat(d);
    }
    unsafe {
        let atts = pd.colorAttachments();
        for (i, fmt) in formats.iter().enumerate() {
            let ca = atts.objectAtIndexedSubscript(i);
            ca.setPixelFormat(*fmt);
            if additive {
                ca.setBlendingEnabled(true);
                ca.setRgbBlendOperation(MTLBlendOperation::Add);
                ca.setAlphaBlendOperation(MTLBlendOperation::Add);
                ca.setSourceRGBBlendFactor(MTLBlendFactor::One);
                ca.setDestinationRGBBlendFactor(MTLBlendFactor::One);
                ca.setSourceAlphaBlendFactor(MTLBlendFactor::One);
                ca.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
            }
        }
    }
    device.newRenderPipelineStateWithDescriptor_error(&pd).map_err(|e| GfxError::Pipeline(format!("{vs}/{fs}: {}", nserr(&e))))
}

fn shadow_pipe(device: &Dev, lib: &ProtocolObject<dyn MTLLibrary>) -> Result<Pipe, GfxError> {
    let vf = lib.newFunctionWithName(&ns("shadow_vs")).ok_or_else(|| GfxError::Shader("missing vertex function shadow_vs".into()))?;
    let pd = MTLRenderPipelineDescriptor::new();
    pd.setVertexFunction(Some(&vf));
    pd.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
    device.newRenderPipelineStateWithDescriptor_error(&pd).map_err(|e| GfxError::Pipeline(format!("shadow_vs: {}", nserr(&e))))
}

fn compute_pipe(device: &Dev, lib: &ProtocolObject<dyn MTLLibrary>, name: &str) -> Result<CompPipe, GfxError> {
    let f = lib.newFunctionWithName(&ns(name)).ok_or_else(|| GfxError::Shader(format!("missing kernel {name}")))?;
    device.newComputePipelineStateWithFunction_error(&f).map_err(|e| GfxError::Pipeline(format!("{name}: {}", nserr(&e))))
}

struct Pipelines {
    shadow: Pipe,
    gbuffer: Pipe,
    lighting: Pipe,
    ssr: Pipe,
    water: Pipe,
    particle: Pipe,
    fog: Pipe,
    combine: Pipe,
    bloom_extract: Pipe,
    blur: Pipe,
    composite: Pipe,
    legacy_gbuffer: Pipe,
    legacy_lighting: Pipe,
    legacy_ssr: Pipe,
    legacy_composite: Pipe,
    tile_cull: CompPipe,
    ssao: CompPipe,
    ssao_blur: CompPipe,
    particle_gen: CompPipe,
}

impl Pipelines {
    fn new(device: &Dev, lib: &ProtocolObject<dyn MTLLibrary>) -> Result<Pipelines, GfxError> {
        let rt = MTLPixelFormat::RGBA16Float;
        Ok(Pipelines {
            shadow: shadow_pipe(device, lib)?,
            gbuffer: render_pipe(device, lib, "gbuf_vs", "gbuf_fs", &[rt, rt, rt, rt], Some(MTLPixelFormat::Depth32Float), false)?,
            lighting: render_pipe(device, lib, "fullscreen_vs", "lighting_fs", &[rt], None, false)?,
            ssr: render_pipe(device, lib, "fullscreen_vs", "ssr_fs", &[rt], None, false)?,
            water: render_pipe(device, lib, "gbuf_vs", "water_fs", &[rt, rt], Some(MTLPixelFormat::Depth32Float), false)?,
            particle: render_pipe(device, lib, "particle_vs", "particle_fs", &[rt], None, true)?,
            fog: render_pipe(device, lib, "fullscreen_vs", "fog_fs", &[rt], None, false)?,
            combine: render_pipe(device, lib, "fullscreen_vs", "combine_fs", &[rt], None, false)?,
            bloom_extract: render_pipe(device, lib, "fullscreen_vs", "bloom_extract_fs", &[rt], None, false)?,
            blur: render_pipe(device, lib, "fullscreen_vs", "blur_fs", &[rt], None, false)?,
            composite: render_pipe(device, lib, "fullscreen_vs", "composite_fs", &[MTLPixelFormat::RGBA8Unorm], None, false)?,
            legacy_gbuffer: render_pipe(
                device,
                lib,
                "legacy_vs",
                "legacy_gbuf_fs",
                &[rt, rt, rt, rt, rt],
                Some(MTLPixelFormat::Depth32Float),
                false,
            )?,
            legacy_lighting: render_pipe(device, lib, "fullscreen_vs", "legacy_lighting_fs", &[MTLPixelFormat::RGBA8Unorm], None, false)?,
            legacy_ssr: render_pipe(device, lib, "fullscreen_vs", "legacy_ssr_fs", &[MTLPixelFormat::RGBA8Unorm], None, false)?,
            legacy_composite: render_pipe(device, lib, "fullscreen_vs", "legacy_composite_fs", &[MTLPixelFormat::RGBA8Unorm], None, false)?,
            tile_cull: compute_pipe(device, lib, "tile_cull")?,
            ssao: compute_pipe(device, lib, "ssao_main")?,
            ssao_blur: compute_pipe(device, lib, "ssao_blur")?,
            particle_gen: compute_pipe(device, lib, "particle_gen")?,
        })
    }
}

struct GpuTarget {
    texture: MTex,
    width: u32,
    height: u32,
}

#[derive(Clone)]
struct GpuMesh {
    verts: Buf,
    rest: Buf,
    indices: Buf,
    colors: Option<Buf>,
    has_colors: bool,
    index_count: usize,
    revision: u64,
}

#[derive(Clone)]
struct GpuTexture {
    tex: MTex,
    revision: u64,
    width: u32,
    height: u32,
    format: TextureFormat,
    mips: bool,
}

/// Every size-dependent intermediate texture of the deferred pipeline.
struct PassTextures {
    width: u32,
    height: u32,
    half_w: u32,
    half_h: u32,
    albedo: MTex,
    normal: MTex,
    emissive: MTex,
    depth: MTex,
    hdr: MTex,
    ssr: MTex,
    final_hdr: MTex,
    hdr_copy: MTex,
    depth_copy: MTex,
    /// the planar reflection: the mirrored scene's G-buffer and its lit frame, at half resolution
    r_albedo: MTex,
    r_normal: MTex,
    r_emissive: MTex,
    r_coat: MTex,
    r_depth: MTex,
    planar: MTex,
    ao: MTex,
    ao_blur: MTex,
    fog: MTex,
    bloom_a: MTex,
    bloom_b: MTex,
    legacy_spec: MTex,
    legacy_aux: MTex,
    coat: MTex,
    legacy_lit: MTex,
    legacy_scene: MTex,
}

impl PassTextures {
    fn new(device: &Dev, width: u32, height: u32) -> Result<PassTextures, GfxError> {
        let rt = MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead;
        let hdr = MTLPixelFormat::RGBA16Float;
        let half_w = (width / 2).max(1);
        let half_h = (height / 2).max(1);
        let ao_usage = MTLTextureUsage::ShaderRead | MTLTextureUsage::ShaderWrite;
        Ok(PassTextures {
            width,
            height,
            half_w,
            half_h,
            albedo: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            normal: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            emissive: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            depth: make_tex(device, width, height, MTLPixelFormat::Depth32Float, rt, MTLStorageMode::Private)?,
            hdr: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            ssr: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            final_hdr: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            hdr_copy: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            depth_copy: make_tex(device, width, height, MTLPixelFormat::Depth32Float, rt, MTLStorageMode::Private)?,
            r_albedo: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            r_normal: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            r_emissive: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            r_coat: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            r_depth: make_tex(device, half_w, half_h, MTLPixelFormat::Depth32Float, rt, MTLStorageMode::Private)?,
            planar: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            ao: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, ao_usage, MTLStorageMode::Private)?,
            ao_blur: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, ao_usage, MTLStorageMode::Private)?,
            fog: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            bloom_a: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            bloom_b: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            legacy_spec: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            legacy_aux: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            coat: make_tex(device, width, height, hdr, rt, MTLStorageMode::Private)?,
            legacy_lit: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, rt, MTLStorageMode::Private)?,
            legacy_scene: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, rt, MTLStorageMode::Private)?,
        })
    }
}

struct PreparedDraw {
    object: ObjectU,
    material: MaterialU,
    mesh_id: u64,
    cast_shadow: bool,
    double_sided: bool,
    textures: [MTex; 4],
    samplers: [Sampler; 4],
    /// The detail map and its sampler, when the material has one (G-buffer slot 4).
    detail: Option<(MTex, Sampler)>,
}

/// The macOS graphics backend (direct Metal).
pub struct MetalBackend {
    device: Retained<Dev>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    lib: Retained<ProtocolObject<dyn MTLLibrary>>,
    pipes: Pipelines,
    depth_rw: DepthState,
    targets: HashMap<RenderTargetId, GpuTarget>,
    passes: Option<PassTextures>,
    shadow_size: u32,
    shadow_maps: Vec<MTex>,
    shadow_cmp: Sampler,
    lin_clamp: Sampler,
    /// the probe's: clamping, mipmapped, so a coarse read is the room's irradiance
    probe_samp_state: Sampler,
    samplers: HashMap<SamplerKey, Sampler>,
    textures: HashMap<u64, GpuTexture>,
    meshes: HashMap<u64, GpuMesh>,
    white: MTex,
    flat_normal: MTex,
    /// a vertex colour of white, bound where a mesh carries none (the G-buffer's
    /// vertex stage reads one at buffer 4 always)
    white_v4: Buf,
    lights_buf: Buf,
    lights_cap: usize,
    suns_buf: Buf,
    suns_cap: usize,
    grid_buf: Buf,
    grid_cap: usize,
    particle_buf: Buf,
    particle_cap: usize,
    depth_states: HashMap<(bool, bool), DepthState>,
    legacy_forward: HashMap<legacy::LegacyPipeKey, Pipe>,
    composite_pipes: HashMap<u8, Pipe>,
    /// Textures created without their mip chain yet; one blit command buffer
    /// generates all their chains before the frame that samples them.
    pending_mips: Vec<MTex>,
    overlay_pipes: HashMap<legacy::OverlayPipeKey, Pipe>,
    overlay_texs: HashMap<u64, legacy::OverlayTex>,
    insts: HashMap<u64, legacy::GpuInst>,
    mat_table_buf: Buf,
    mat_table_cap: usize,
    dummy_buf: Buf,
    program_count: u32,
}

impl MetalBackend {
    pub fn new() -> Result<MetalBackend, GfxError> {
        let device = MTLCreateSystemDefaultDevice().ok_or_else(|| GfxError::Device("no Metal device is available".into()))?;
        MetalBackend::new_with_device(device)
    }

    /// Build a backend on an already acquired Metal device (the legacy renderer
    /// facade shares the device with the application).
    pub fn new_with_device(device: Retained<Dev>) -> Result<MetalBackend, GfxError> {
        let queue = device.newCommandQueue().ok_or_else(|| GfxError::Device("could not create a Metal command queue".into()))?;
        let opts = MTLCompileOptions::new();
        #[expect(deprecated, reason = "setMathMode needs macOS 15; keeping fast math off keeps frames reproducible on macOS 12+")]
        opts.setFastMathEnabled(false);
        let lib = device.newLibraryWithSource_options_error(&ns(SHADERS), Some(&opts)).map_err(|e| GfxError::Shader(nserr(&e)))?;
        let pipes = Pipelines::new(&device, &lib)?;
        let ds = MTLDepthStencilDescriptor::new();
        ds.setDepthCompareFunction(MTLCompareFunction::LessEqual);
        ds.setDepthWriteEnabled(true);
        let depth_rw = device.newDepthStencilStateWithDescriptor(&ds).ok_or_else(|| GfxError::Pipeline("depth state".into()))?;
        let white = one_pixel(&device, [255, 255, 255, 255])?;
        let white_v4 = alloc_buffer(&device, 16)?;
        write_f32(&white_v4, &[1.0, 1.0, 1.0, 1.0]);
        let flat_normal = one_pixel(&device, [128, 128, 255, 255])?;
        let shadow_cmp = make_shadow_sampler(&device)?;
        let lin_clamp = make_sampler_state(&device, SamplerKey { addr: 0, mips: false, nearest: false, mip_nearest: false, aniso: 1 })?;
        let probe_samp_state =
            make_sampler_state(&device, SamplerKey { addr: 0, mips: true, nearest: false, mip_nearest: false, aniso: 1 })?;
        let lights_buf = alloc_buffer(&device, 16)?;
        let suns_buf = alloc_buffer(&device, std::mem::size_of::<super::frame::GpuSun>())?;
        let grid_buf = alloc_buffer(&device, 16)?;
        let particle_buf = alloc_buffer(&device, 16)?;
        let mat_table_buf = alloc_buffer(&device, 16)?;
        let dummy_buf = alloc_buffer(&device, 256)?;
        unsafe {
            std::ptr::write_bytes(dummy_buf.contents().as_ptr() as *mut u8, 0, 256);
        }
        Ok(MetalBackend {
            device,
            queue,
            lib,
            pipes,
            depth_rw,
            targets: HashMap::new(),
            passes: None,
            shadow_size: 0,
            shadow_maps: Vec::new(),
            shadow_cmp,
            lin_clamp,
            probe_samp_state,
            samplers: HashMap::new(),
            textures: HashMap::new(),
            meshes: HashMap::new(),
            white,
            white_v4,
            flat_normal,
            lights_buf,
            lights_cap: 16,
            suns_buf,
            suns_cap: std::mem::size_of::<super::frame::GpuSun>(),
            grid_buf,
            grid_cap: 16,
            particle_buf,
            particle_cap: 16,
            depth_states: HashMap::new(),
            legacy_forward: HashMap::new(),
            composite_pipes: HashMap::new(),
            pending_mips: Vec::new(),
            overlay_pipes: HashMap::new(),
            overlay_texs: HashMap::new(),
            insts: HashMap::new(),
            mat_table_buf,
            mat_table_cap: 16,
            dummy_buf,
            program_count: 18,
        })
    }

    fn ensure_passes(&mut self, w: u32, h: u32) -> Result<(), GfxError> {
        let matches = self.passes.as_ref().is_some_and(|p| p.width == w && p.height == h);
        if !matches {
            self.passes = Some(PassTextures::new(&self.device, w, h)?);
        }
        Ok(())
    }

    fn ensure_shadow_maps(&mut self, res: u32) -> Result<(), GfxError> {
        if self.shadow_size != res || self.shadow_maps.len() != 4 {
            let usage = MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead;
            let mut maps = Vec::with_capacity(4);
            for _ in 0..4 {
                maps.push(make_tex(&self.device, res, res, MTLPixelFormat::Depth32Float, usage, MTLStorageMode::Private)?);
            }
            self.shadow_maps = maps;
            self.shadow_size = res;
        }
        Ok(())
    }

    pub(super) fn sampler_for(&mut self, key: SamplerKey) -> Result<Sampler, GfxError> {
        if let Some(s) = self.samplers.get(&key) {
            return Ok(s.clone());
        }
        let s = make_sampler_state(&self.device, key)?;
        self.samplers.insert(key, s.clone());
        Ok(s)
    }

    pub(super) fn gpu_texture(&mut self, t: &Texture) -> Result<(MTex, Sampler), GfxError> {
        let mips = t.mipmaps && t.width > 1 && t.height > 1;
        let reuse = self
            .textures
            .get(&t.id)
            .filter(|e| e.revision == t.revision && e.width == t.width && e.height == t.height && e.format == t.format && e.mips == mips)
            .map(|e| e.tex.clone());
        let tex = match reuse {
            Some(tex) => tex,
            None => {
                let tex = upload_texture(&self.device, t)?;
                if mips {
                    self.pending_mips.push(tex.clone());
                }
                self.textures.insert(
                    t.id,
                    GpuTexture { tex: tex.clone(), revision: t.revision, width: t.width, height: t.height, format: t.format, mips },
                );
                tex
            }
        };
        let key = sampler_key(t);
        let sampler = self.sampler_for(key)?;
        Ok((tex, sampler))
    }

    /// Generate the mip chains of every texture uploaded since the last
    /// frame in one blit pass. The render command buffer is committed to the
    /// same queue after this one, so it runs after the chains are ready.
    pub(super) fn flush_mips(&mut self) -> Result<(), GfxError> {
        if self.pending_mips.is_empty() {
            return Ok(());
        }
        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no blit command buffer".into()))?;
        let mips = std::mem::take(&mut self.pending_mips);
        if let Some(bl) = cb.blitCommandEncoder() {
            for t in &mips {
                bl.generateMipmapsForTexture(t);
            }
            bl.endEncoding();
        }
        cb.commit();
        Ok(())
    }

    pub(super) fn sync_mesh(&mut self, mesh: &Mesh) -> Result<(), GfxError> {
        if let Some(e) = self.meshes.get(&mesh.id)
            && e.revision == mesh.revision
        {
            return Ok(());
        }
        let gm = build_gpu_mesh(&self.device, mesh)?;
        self.meshes.insert(mesh.id, gm);
        Ok(())
    }

    /// One draw's GPU state: its mesh uploaded, its four maps (the PBR maps,
    /// or for water the ripples and the caustic web), its uniforms.
    fn prepare_one(
        &mut self,
        mesh: &Mesh,
        material: &super::scene::Material,
        model: &super::frame::Mat4f,
        normal: &[f32; 9],
        cast_shadow: bool,
    ) -> Result<(PreparedDraw, u64), GfxError> {
        self.sync_mesh(mesh)?;
        let triangles = mesh.triangle_count();
        let maps: Vec<(MTex, Sampler)> = if material.water.is_some() {
            let nrm = match &material.normal_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.flat_normal.clone(), self.lin_clamp.clone()),
            };
            let caus = match &material.water.as_ref().and_then(|w| w.caustic.clone()) {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            vec![nrm, caus, (self.white.clone(), self.lin_clamp.clone()), (self.white.clone(), self.lin_clamp.clone())]
        } else {
            let base = match &material.base_color_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            let nrm = match &material.normal_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.flat_normal.clone(), self.lin_clamp.clone()),
            };
            let orm = match &material.orm_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            let emis = match &material.emissive_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            vec![base, nrm, orm, emis]
        };
        let mut textures = [self.white.clone(), self.white.clone(), self.white.clone(), self.white.clone()];
        let mut samplers = [self.lin_clamp.clone(), self.lin_clamp.clone(), self.lin_clamp.clone(), self.lin_clamp.clone()];
        for (i, (t, s)) in maps.into_iter().enumerate() {
            textures[i] = t;
            samplers[i] = s;
        }
        Ok((
            PreparedDraw {
                object: ObjectU::new(model, normal, [1.0, 1.0, 0.0, 0.0], [0.5, 0.5, 0.0, 0.0]),
                material: MaterialU::new(material),
                mesh_id: mesh.id,
                cast_shadow,
                double_sided: material.double_sided,
                textures,
                samplers,
                detail: material.detail_map.as_ref().map(|t| self.gpu_texture(t)).transpose()?,
            },
            triangles,
        ))
    }

    fn prepare_draws(&mut self, frame: &RenderFrame<'_>) -> Result<(Vec<PreparedDraw>, u64), GfxError> {
        let mut draws = Vec::with_capacity(frame.items.len());
        let mut triangles = 0u64;
        for it in &frame.items {
            let (d, t) = self.prepare_one(it.mesh, it.material, &it.model, &it.normal, it.cast_shadow)?;
            draws.push(d);
            triangles += t;
        }
        Ok((draws, triangles))
    }

    /// The water surfaces of the frame (the forward list's materials with
    /// `WaterSettings`), front to back.
    fn prepare_water(&mut self, frame: &RenderFrame<'_>) -> Result<Vec<PreparedDraw>, GfxError> {
        let mut draws = Vec::new();
        for it in &frame.forward {
            if it.material.water.is_none() {
                continue;
            }
            let (d, _) = self.prepare_one(it.mesh, it.material, &it.model, &it.normal, false)?;
            draws.push(d);
        }
        Ok(draws)
    }
}

/// Draw a fullscreen triangle with `pipe` into `target`.
fn fs_pass(
    cb: &ProtocolObject<dyn MTLCommandBuffer>,
    pipe: &Pipe,
    target: &MTex,
    load: MTLLoadAction,
    encode: impl FnOnce(&ProtocolObject<dyn MTLRenderCommandEncoder>) -> Result<(), GfxError>,
) -> Result<(), GfxError> {
    let rp = MTLRenderPassDescriptor::new();
    unsafe {
        let ca = rp.colorAttachments().objectAtIndexedSubscript(0);
        ca.setTexture(Some(&**target));
        ca.setLoadAction(load);
        ca.setStoreAction(MTLStoreAction::Store);
    }
    let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("failed to create a render encoder".into()))?;
    enc.setRenderPipelineState(pipe);
    enc.setCullMode(MTLCullMode::None);
    encode(&enc)?;
    enc.endEncoding();
    Ok(())
}

fn blur_pass(
    cb: &ProtocolObject<dyn MTLCommandBuffer>,
    pipe: &Pipe,
    src: &MTex,
    dst: &MTex,
    texel: [f32; 2],
    dir: [f32; 2],
    sampler: &Sampler,
) -> Result<(), GfxError> {
    let u = BlurU { src_texel: texel, dir };
    fs_pass(cb, pipe, dst, MTLLoadAction::DontCare, |enc| {
        unsafe {
            enc.setFragmentBytes_length_atIndex(bytes_ptr(&u), std::mem::size_of::<BlurU>(), 0);
            enc.setFragmentTexture_atIndex(Some(&**src), 0);
            enc.setFragmentSamplerState_atIndex(Some(&**sampler), 0);
            enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
        }
        Ok(())
    })
}

fn compute_dispatch(
    cb: &ProtocolObject<dyn MTLCommandBuffer>,
    pipe: &CompPipe,
    groups: (u32, u32),
    threads: (u32, u32),
    setup: impl FnOnce(&ProtocolObject<dyn MTLComputeCommandEncoder>),
) -> Result<(), GfxError> {
    let enc = cb.computeCommandEncoder().ok_or_else(|| GfxError::Backend("failed to create a compute encoder".into()))?;
    enc.setComputePipelineState(pipe);
    setup(&enc);
    enc.dispatchThreadgroups_threadsPerThreadgroup(
        MTLSize { width: groups.0.max(1) as usize, height: groups.1.max(1) as usize, depth: 1 },
        MTLSize { width: threads.0 as usize, height: threads.1 as usize, depth: 1 },
    );
    enc.endEncoding();
    Ok(())
}

impl MetalBackend {
    /// A private RGBA16F texture read back through a shared one, written raw
    /// (`<path>` gets `.rgba16f` appended; the reader knows its width and height).
    fn dump_f16(&self, tex: &MTex, w: u32, h: u32, path: &str) -> Result<(), GfxError> {
        let shared = make_tex(&self.device, w, h, MTLPixelFormat::RGBA16Float, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared)?;
        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no dump command buffer".into()))?;
        if let Some(bl) = cb.blitCommandEncoder() {
            unsafe {
                bl.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                tex,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
                MTLSize { width: w as usize, height: h as usize, depth: 1 },
                &shared,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
            );
            }
            bl.endEncoding();
        }
        cb.commit();
        cb.waitUntilCompleted();
        let mut data = vec![0u8; (w as usize) * (h as usize) * 8];
        unsafe {
            let ptr = NonNull::new(data.as_mut_ptr() as *mut c_void).ok_or_else(|| GfxError::Backend("null dump pointer".into()))?;
            shared.getBytes_bytesPerRow_fromRegion_mipmapLevel(
                ptr,
                (w as usize) * 8,
                MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } },
                0,
            );
        }
        std::fs::write(format!("{path}.rgba16f"), data).map_err(|e| GfxError::Backend(format!("planar dump: {e}")))?;
        Ok(())
    }
}

impl Backend for MetalBackend {
    fn name(&self) -> &'static str {
        "metal"
    }

    fn create_target(&mut self, id: RenderTargetId, width: u32, height: u32) -> Result<(), GfxError> {
        let texture = make_tex(
            &self.device,
            width,
            height,
            MTLPixelFormat::RGBA8Unorm,
            MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead,
            MTLStorageMode::Shared,
        )?;
        self.targets.insert(id, GpuTarget { texture, width, height });
        Ok(())
    }

    fn render(&mut self, frame: &RenderFrame<'_>, target: RenderTargetId) -> Result<FrameStats, GfxError> {
        let started = Instant::now();
        let (tw, th) = {
            let t = self.targets.get(&target).ok_or_else(|| GfxError::Target(format!("unknown render target {}", target.0)))?;
            (t.width, t.height)
        };
        if tw != frame.width || th != frame.height {
            return Err(GfxError::Target(format!(
                "target {} is {}x{} but the frame is {}x{}",
                target.0, tw, th, frame.width, frame.height
            )));
        }
        if frame.settings.style == super::frame::FrameStyle::Legacy {
            return self.render_legacy_target(frame, target);
        }
        let programs = self.program_count;
        self.ensure_passes(frame.width, frame.height)?;
        let shadow_res = frame.settings.shadow_resolution.clamp(256, 4096);
        self.ensure_shadow_maps(shadow_res)?;
        let frame_u = FrameU::new(frame, shadow_res);
        let (draws, triangles) = self.prepare_draws(frame)?;
        let water = self.prepare_water(frame)?;
        let mut caustic_tex: Vec<(MTex, Sampler)> = Vec::with_capacity(4);
        for (t, _) in frame.lights.caustics.iter().take(4) {
            caustic_tex.push(self.gpu_texture(t)?);
        }
        let probe_tex: Option<(MTex, Sampler)> = frame.settings.probe.as_ref().map(|(t, _)| self.gpu_texture(t)).transpose()?;
        self.flush_mips()?;

        // Upload the light lists, the tile grid capacity and the particle buffer.
        let lights = &frame.lights.local;
        let suns = &frame.lights.suns;
        let light_bytes = lights.len() * std::mem::size_of::<super::frame::GpuLight>();
        if self.lights_cap < light_bytes.max(16) {
            self.lights_cap = light_bytes.max(16).next_power_of_two();
            self.lights_buf = alloc_buffer(&self.device, self.lights_cap)?;
        }
        unsafe {
            if light_bytes > 0 {
                std::ptr::copy_nonoverlapping(bytes_of_slice(lights).as_ptr(), self.lights_buf.contents().as_ptr() as *mut u8, light_bytes);
            }
        }
        // (a frame without suns still binds the array: the buffer holds one element,
        // or the validation layer and some drivers refuse the argument; nothing is
        // copied into it then — an empty slice's pointer is not a source)
        let sun_bytes = suns.len() * std::mem::size_of::<super::frame::GpuSun>();
        if self.suns_cap < sun_bytes.max(std::mem::size_of::<super::frame::GpuSun>()) {
            self.suns_cap = sun_bytes.max(std::mem::size_of::<super::frame::GpuSun>()).next_power_of_two();
            self.suns_buf = alloc_buffer(&self.device, self.suns_cap)?;
        }
        unsafe {
            if sun_bytes > 0 {
                std::ptr::copy_nonoverlapping(bytes_of_slice(suns).as_ptr(), self.suns_buf.contents().as_ptr() as *mut u8, sun_bytes);
            }
        }
        let grid_bytes = (frame.tiles_x as usize) * (frame.tiles_y as usize) * TILE_STRIDE * 4;
        if self.grid_cap < grid_bytes {
            self.grid_cap = grid_bytes.next_power_of_two();
            self.grid_buf = alloc_buffer(&self.device, self.grid_cap)?;
        }
        let total_particles: u32 = frame.particles.iter().map(|p| p.count).sum();
        let particle_bytes = total_particles as usize * 32;
        if self.particle_cap < particle_bytes.max(16) {
            self.particle_cap = particle_bytes.max(16).next_power_of_two();
            self.particle_buf = alloc_buffer(&self.device, self.particle_cap)?;
        }

        let target_tex = self.targets[&target].texture.clone();
        let p = self.passes.as_ref().ok_or_else(|| GfxError::Backend("pass textures missing".into()))?;
        let shadow_count = frame.lights.shadows.len().min(4);
        let shadows_on = frame.settings.shadows && shadow_count > 0;
        let ssao_on = frame.settings.ssao && frame.settings.post.ssao_intensity > 0.0;
        let mut passes = 0u32;

        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no command buffer".into()))?;

        // 1. Shadow maps (depth only, double-sided).
        if shadows_on {
            for (si, sh) in frame.lights.shadows.iter().take(4).enumerate() {
                let rp = MTLRenderPassDescriptor::new();
                let da = rp.depthAttachment();
                da.setTexture(Some(&*self.shadow_maps[si]));
                da.setLoadAction(MTLLoadAction::Clear);
                da.setStoreAction(MTLStoreAction::Store);
                da.setClearDepth(1.0);
                let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("shadow encoder".into()))?;
                enc.setRenderPipelineState(&self.pipes.shadow);
                enc.setDepthStencilState(Some(&self.depth_rw));
                enc.setCullMode(MTLCullMode::None);
                let vp = cols(&sh.view_proj);
                unsafe {
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&vp), 64, 2);
                }
                for d in draws.iter().filter(|d| d.cast_shadow) {
                    let m = &self.meshes[&d.mesh_id];
                    unsafe {
                        enc.setVertexBuffer_offset_atIndex(Some(&m.verts), 0, 0);
                        enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
                        enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
                            MTLPrimitiveType::Triangle,
                            m.index_count,
                            MTLIndexType::UInt32,
                            &m.indices,
                            0,
                        );
                    }
                }
                enc.endEncoding();
                passes += 1;
            }
        }

        // 1b. The planar reflection: the scene mirrored in the water, the camera under
        // its surface with the near plane laid on it (nothing below the surface
        // drawn), its G-buffer at half resolution, lit into the planar texture.
        if let Some(plane) = frame.settings.planar {
            let plane = plane.map(f64::from);
            let rcam = frame.camera.mirrored(plane);
            let rframe_u = FrameU::for_camera(frame, shadow_res, &rcam, p.half_w, p.half_h);
            {
                let rp = MTLRenderPassDescriptor::new();
                unsafe {
                    let atts = rp.colorAttachments();
                    for (i, tex) in [&p.r_albedo, &p.r_normal, &p.r_emissive, &p.r_coat].into_iter().enumerate() {
                        let ca = atts.objectAtIndexedSubscript(i);
                        ca.setTexture(Some(&**tex));
                        ca.setLoadAction(MTLLoadAction::Clear);
                        ca.setStoreAction(MTLStoreAction::Store);
                        ca.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
                    }
                    let da = rp.depthAttachment();
                    da.setTexture(Some(&*p.r_depth));
                    da.setLoadAction(MTLLoadAction::Clear);
                    da.setStoreAction(MTLStoreAction::Store);
                    da.setClearDepth(1.0);
                }
                let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("reflection encoder".into()))?;
                enc.setRenderPipelineState(&self.pipes.gbuffer);
                enc.setDepthStencilState(Some(&self.depth_rw));
                enc.setFrontFacingWinding(MTLWinding::CounterClockwise);
                // the mirror reverses the winding: nothing is culled
                enc.setCullMode(MTLCullMode::None);
                unsafe {
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&rframe_u), FRAME_U_SIZE, 2);
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&rframe_u), FRAME_U_SIZE, 2);
                }
                for d in &draws {
                    let m = &self.meshes[&d.mesh_id];
                    unsafe {
                        enc.setVertexBuffer_offset_atIndex(Some(&m.verts), 0, 0);
                        enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
                        enc.setVertexBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 3);
                        enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 0);
                        match &m.colors {
                            Some(cb) => enc.setVertexBuffer_offset_atIndex(Some(cb), 0, 4),
                            None => enc.setVertexBuffer_offset_atIndex(Some(&self.white_v4), 0, 4),
                        }
                    }
                    for i in 0..4 {
                        unsafe {
                            enc.setFragmentTexture_atIndex(Some(&*d.textures[i]), i);
                            enc.setFragmentSamplerState_atIndex(Some(&*d.samplers[i]), i);
                        }
                    }
                    match &d.detail {
                        Some((t, s)) => unsafe {
                            enc.setFragmentTexture_atIndex(Some(&**t), 4);
                            enc.setFragmentSamplerState_atIndex(Some(&**s), 4);
                        },
                        None => unsafe {
                            enc.setFragmentTexture_atIndex(Some(&*self.white), 4);
                            enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 4);
                        },
                    }
                    unsafe {
                        enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
                            MTLPrimitiveType::Triangle,
                            m.index_count,
                            MTLIndexType::UInt32,
                            &m.indices,
                            0,
                        );
                    }
                }
                enc.endEncoding();
            }
            let rtiles = (p.half_w.div_ceil(16).max(1), p.half_h.div_ceil(16).max(1));
            compute_dispatch(&cb, &self.pipes.tile_cull, rtiles, (8, 8), |enc| unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&rframe_u), FRAME_U_SIZE, 0);
                enc.setBuffer_offset_atIndex(Some(&self.lights_buf), 0, 1);
                enc.setBuffer_offset_atIndex(Some(&self.grid_buf), 0, 2);
                enc.setTexture_atIndex(Some(&*p.r_depth), 0);
            })?;
            fs_pass(&cb, &self.pipes.lighting, &p.planar, MTLLoadAction::DontCare, |enc| unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&rframe_u), FRAME_U_SIZE, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.grid_buf), 0, 1);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.suns_buf), 0, 3);
                enc.setFragmentTexture_atIndex(Some(&*p.r_albedo), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.r_normal), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.r_emissive), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.r_coat), 14);
                enc.setFragmentTexture_atIndex(Some(&*p.r_depth), 3);
                enc.setFragmentTexture_atIndex(Some(&*p.ao_blur), 4);
                for i in 0..4 {
                    enc.setFragmentTexture_atIndex(Some(&*self.shadow_maps[i]), 5 + i);
                    if let Some((t, s)) = caustic_tex.get(i) {
                        enc.setFragmentTexture_atIndex(Some(&**t), 9 + i);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 1 + i);
                    } else {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 9 + i);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 1 + i);
                    }
                }
                enc.setFragmentSamplerState_atIndex(Some(&*self.shadow_cmp), 0);
                match &probe_tex {
                    Some((t, s)) => {
                        enc.setFragmentTexture_atIndex(Some(&**t), 13);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 5);
                    }
                    None => {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 13);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.probe_samp_state), 5);
                    }
                }
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
                Ok(())
            })?;
            passes += 3;
        }

        // 2. G-buffer pass (MRT + depth).
        {
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let atts = rp.colorAttachments();
                for i in 0..4 {
                    let tex: &MTex = match i {
                        0 => &p.albedo,
                        1 => &p.normal,
                        2 => &p.emissive,
                        _ => &p.coat,
                    };
                    let ca = atts.objectAtIndexedSubscript(i);
                    ca.setTexture(Some(&**tex));
                    ca.setLoadAction(MTLLoadAction::Clear);
                    ca.setStoreAction(MTLStoreAction::Store);
                    ca.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
                }
                let da = rp.depthAttachment();
                da.setTexture(Some(&*p.depth));
                da.setLoadAction(MTLLoadAction::Clear);
                da.setStoreAction(MTLStoreAction::Store);
                da.setClearDepth(1.0);
            }
            let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("gbuffer encoder".into()))?;
            enc.setRenderPipelineState(&self.pipes.gbuffer);
            enc.setDepthStencilState(Some(&self.depth_rw));
            enc.setFrontFacingWinding(MTLWinding::CounterClockwise);
            unsafe {
                enc.setVertexBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 2);
            }
            for d in &draws {
                let m = &self.meshes[&d.mesh_id];
                enc.setCullMode(if d.double_sided { MTLCullMode::None } else { MTLCullMode::Back });
                unsafe {
                    enc.setVertexBuffer_offset_atIndex(Some(&m.verts), 0, 0);
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 3);
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 0);
                    match &m.colors {
                        Some(cb) => enc.setVertexBuffer_offset_atIndex(Some(cb), 0, 4),
                        None => enc.setVertexBuffer_offset_atIndex(Some(&self.white_v4), 0, 4),
                    }
                }
                for i in 0..4 {
                    unsafe {
                        enc.setFragmentTexture_atIndex(Some(&*d.textures[i]), i);
                        enc.setFragmentSamplerState_atIndex(Some(&d.samplers[i]), i);
                    }
                }
                match &d.detail {
                    Some((t, s)) => unsafe {
                        enc.setFragmentTexture_atIndex(Some(&**t), 4);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 4);
                    },
                    None => unsafe {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 4);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 4);
                    },
                }
                unsafe {
                    enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
                        MTLPrimitiveType::Triangle,
                        m.index_count,
                        MTLIndexType::UInt32,
                        &m.indices,
                        0,
                    );
                }
            }
            enc.endEncoding();
            passes += 1;
        }

        // 3. Tile light culling (16x16 tiles, one thread per tile).
        compute_dispatch(&cb, &self.pipes.tile_cull, (frame.tiles_x, frame.tiles_y), (8, 8), |enc| unsafe {
            enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
            enc.setBuffer_offset_atIndex(Some(&self.lights_buf), 0, 1);
            enc.setBuffer_offset_atIndex(Some(&self.grid_buf), 0, 2);
            enc.setTexture_atIndex(Some(&*p.depth), 0);
        })?;
        passes += 1;

        // 4. SSAO and its bilateral blur.
        if ssao_on {
            let groups = (frame.width.div_ceil(8), frame.height.div_ceil(8));
            compute_dispatch(&cb, &self.pipes.ssao, groups, (8, 8), |enc| unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setTexture_atIndex(Some(&*p.depth), 0);
                enc.setTexture_atIndex(Some(&*p.normal), 1);
                enc.setTexture_atIndex(Some(&*p.ao), 2);
            })?;
            compute_dispatch(&cb, &self.pipes.ssao_blur, groups, (8, 8), |enc| unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setTexture_atIndex(Some(&*p.depth), 0);
                enc.setTexture_atIndex(Some(&*p.ao), 1);
                enc.setTexture_atIndex(Some(&*p.ao_blur), 2);
            })?;
            passes += 2;
        }

        // 5. Deferred lighting, with the caustic webs the lights throw through water.
        fs_pass(&cb, &self.pipes.lighting, &p.hdr, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentBuffer_offset_atIndex(Some(&*self.grid_buf), 0, 1);
                enc.setFragmentBuffer_offset_atIndex(Some(&*self.suns_buf), 0, 3);
                enc.setFragmentTexture_atIndex(Some(&*p.albedo), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.normal), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.emissive), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.coat), 14);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 3);
                enc.setFragmentTexture_atIndex(Some(&*p.ao_blur), 4);
                for i in 0..4 {
                    enc.setFragmentTexture_atIndex(Some(&*self.shadow_maps[i]), 5 + i);
                    if let Some((t, s)) = caustic_tex.get(i) {
                        enc.setFragmentTexture_atIndex(Some(&**t), 9 + i);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 1 + i);
                    } else {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 9 + i);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 1 + i);
                    }
                }
                enc.setFragmentSamplerState_atIndex(Some(&*self.shadow_cmp), 0);
                // the room probe: what a glossy face mirrors and a diffuse face takes
                // from the room (the main lighting pass went without it: the probe
                // reached only the mirrored frame, and no metal mirrored the room)
                match &probe_tex {
                    Some((t, s)) => {
                        enc.setFragmentTexture_atIndex(Some(&**t), 13);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 5);
                    }
                    None => {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 13);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 5);
                    }
                }
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        // 6. Screen-space reflections.
        fs_pass(&cb, &self.pipes.ssr, &p.ssr, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.normal), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.albedo), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.hdr), 3);
                enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        // 6b. Water: the lit frame and the opaque depth are copied, and each water
        // surface is drawn over the frame from them (seen through, with its sheen
        // and glints), writing the surface's depth and clearing the pixel's reflection.
        if !water.is_empty() {
            if let Some(bl) = cb.blitCommandEncoder() {
                unsafe {
                    bl.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                        &p.hdr,
                        0,
                        0,
                        MTLOrigin { x: 0, y: 0, z: 0 },
                        MTLSize { width: frame.width as usize, height: frame.height as usize, depth: 1 },
                        &p.hdr_copy,
                        0,
                        0,
                        MTLOrigin { x: 0, y: 0, z: 0 },
                    );
                    bl.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                        &p.depth,
                        0,
                        0,
                        MTLOrigin { x: 0, y: 0, z: 0 },
                        MTLSize { width: frame.width as usize, height: frame.height as usize, depth: 1 },
                        &p.depth_copy,
                        0,
                        0,
                        MTLOrigin { x: 0, y: 0, z: 0 },
                    );
                }
                bl.endEncoding();
            }
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let ca0 = rp.colorAttachments().objectAtIndexedSubscript(0);
                ca0.setTexture(Some(&*p.hdr));
                ca0.setLoadAction(MTLLoadAction::Load);
                ca0.setStoreAction(MTLStoreAction::Store);
                let ca1 = rp.colorAttachments().objectAtIndexedSubscript(1);
                ca1.setTexture(Some(&*p.ssr));
                ca1.setLoadAction(MTLLoadAction::Load);
                ca1.setStoreAction(MTLStoreAction::Store);
                let da = rp.depthAttachment();
                da.setTexture(Some(&*p.depth));
                da.setLoadAction(MTLLoadAction::Load);
                da.setStoreAction(MTLStoreAction::Store);
            }
            let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("water encoder".into()))?;
            enc.setRenderPipelineState(&self.pipes.water);
            enc.setDepthStencilState(Some(&self.depth_rw));
            enc.setFrontFacingWinding(MTLWinding::CounterClockwise);
            unsafe {
                enc.setVertexBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.grid_buf), 0, 3);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.suns_buf), 0, 4);
                enc.setFragmentTexture_atIndex(Some(&*p.hdr_copy), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.depth_copy), 3);
                enc.setFragmentTexture_atIndex(Some(&*p.planar), 8);
                match &probe_tex {
                    Some((t, s)) => {
                        enc.setFragmentTexture_atIndex(Some(&**t), 9);
                        enc.setFragmentSamplerState_atIndex(Some(&**s), 4);
                    }
                    None => {
                        enc.setFragmentTexture_atIndex(Some(&*self.white), 9);
                        enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 4);
                    }
                }
                for i in 0..4 {
                    enc.setFragmentTexture_atIndex(Some(&*self.shadow_maps[i]), 4 + i);
                }
                enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 3);
                enc.setFragmentSamplerState_atIndex(Some(&*self.shadow_cmp), 2);
            }
            for d in &water {
                let m = &self.meshes[&d.mesh_id];
                enc.setCullMode(if d.double_sided { MTLCullMode::None } else { MTLCullMode::Back });
                unsafe {
                    enc.setVertexBuffer_offset_atIndex(Some(&m.verts), 0, 0);
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 1);
                    enc.setFragmentTexture_atIndex(Some(&*d.textures[0]), 0);
                    enc.setFragmentTexture_atIndex(Some(&*d.textures[1]), 1);
                    // each map with its own sampler: the web repeats, the scene copy clamps
                    enc.setFragmentSamplerState_atIndex(Some(&*d.samplers[0]), 0);
                    enc.setFragmentSamplerState_atIndex(Some(&*d.samplers[1]), 1);
                }
                unsafe {
                    enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset(
                        MTLPrimitiveType::Triangle,
                        m.index_count,
                        MTLIndexType::UInt32,
                        &m.indices,
                        0,
                    );
                }
            }
            enc.endEncoding();
            passes += 2;
        }

        // 7. Particles: stateless compute, then additive billboards into the HDR buffer.
        if total_particles > 0 {
            let mut base = 0u32;
            for ps in &frame.particles {
                let pu = ParticleU::new(ps, frame.settings.time, base);
                compute_dispatch(&cb, &self.pipes.particle_gen, (ps.count.div_ceil(64), 1), (64, 1), |enc| unsafe {
                    enc.setBytes_length_atIndex(bytes_ptr(&pu), std::mem::size_of::<ParticleU>(), 0);
                    enc.setBuffer_offset_atIndex(Some(&self.particle_buf), 0, 1);
                })?;
                base += ps.count;
                passes += 1;
            }
            fs_pass(&cb, &self.pipes.particle, &p.hdr, MTLLoadAction::Load, |enc| {
                unsafe {
                    enc.setVertexBuffer_offset_atIndex(Some(&self.particle_buf), 0, 0);
                    enc.setVertexBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 1);
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 1);
                    enc.setFragmentTexture_atIndex(Some(&*p.depth), 0);
                    enc.drawPrimitives_vertexStart_vertexCount_instanceCount(MTLPrimitiveType::Triangle, 0, 6, total_particles as usize);
                }
                Ok(())
            })?;
            passes += 1;
        }

        // 8. Volumetric fog at half resolution.
        fs_pass(&cb, &self.pipes.fog, &p.fog, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 0);
                for i in 0..4 {
                    enc.setFragmentTexture_atIndex(Some(&*self.shadow_maps[i]), 1 + i);
                }
                enc.setFragmentSamplerState_atIndex(Some(&*self.shadow_cmp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        // 9. Combine: lit + SSR, blended with the fog.
        fs_pass(&cb, &self.pipes.combine, &p.final_hdr, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.hdr), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.ssr), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.fog), 2);
                enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        // 10. Bloom: threshold + half-resolution separable blur, twice.
        fs_pass(&cb, &self.pipes.bloom_extract, &p.bloom_a, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.final_hdr), 0);
                enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;
        let texel = [1.0 / p.half_w as f32, 1.0 / p.half_h as f32];
        blur_pass(&cb, &self.pipes.blur, &p.bloom_a, &p.bloom_b, texel, [1.0, 0.0], &self.lin_clamp)?;
        blur_pass(&cb, &self.pipes.blur, &p.bloom_b, &p.bloom_a, texel, [0.0, 1.0], &self.lin_clamp)?;
        blur_pass(&cb, &self.pipes.blur, &p.bloom_a, &p.bloom_b, texel, [2.2, 0.0], &self.lin_clamp)?;
        blur_pass(&cb, &self.pipes.blur, &p.bloom_b, &p.bloom_a, texel, [0.0, 2.2], &self.lin_clamp)?;
        passes += 4;

        // 11. Composite to the RGBA8 target.
        fs_pass(&cb, &self.pipes.composite, &target_tex, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.final_hdr), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.bloom_a), 1);
                enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        cb.commit();
        cb.waitUntilCompleted();
        if let Some(e) = cb.error() {
            return Err(GfxError::Backend(format!("command buffer failed: {}", nserr(&e))));
        }

        let gpu_ms = (cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0;
        // a debug aid: `OC_PLANAR_DUMP=<path>` writes the planar mirror's lit frame as
        // raw RGBA16F (a set's author reads what the water is given to mirror)
        if let Ok(path) = std::env::var("OC_PLANAR_DUMP") {
            self.dump_f16(&p.planar, frame.width / 2, frame.height / 2, &path).unwrap_or_else(|e| eprintln!("planar dump: {e}"));
        }
        // and `OC_RG_DUMP=<path>` the mirrored G-buffer's albedo, to see what the mirror drew
        if let Ok(path) = std::env::var("OC_RG_DUMP") {
            self.dump_f16(&p.r_albedo, frame.width / 2, frame.height / 2, &path)
                .unwrap_or_else(|e| eprintln!("mirrored g-buffer dump: {e}"));
        }
        Ok(FrameStats {
            frame_ms: started.elapsed().as_secs_f64() * 1000.0,
            gpu_ms,
            draw_calls: (draws.len() + water.len()) as u32,
            triangles,
            points: 0,
            lines: 0,
            lights: (lights.len() + suns.len()) as u32,
            shadow_maps: if shadows_on { shadow_count as u32 } else { 0 },
            particles: total_particles,
            passes,
            programs,
        })
    }

    fn render_overlays(&mut self, target: RenderTargetId, overlays: &[OverlayOp<'_>], width: u32, height: u32) -> Result<(), GfxError> {
        self.render_overlays_impl(target, overlays, width, height)
    }

    unsafe fn render_native(
        &mut self,
        frame: &RenderFrame<'_>,
        overlays: &[OverlayOp<'_>],
        native: NativeTexture,
    ) -> Result<FrameStats, GfxError> {
        unsafe { self.render_native_impl(frame, overlays, native) }
    }

    fn retain_resources(&mut self, meshes: &HashSet<u64>, textures: &HashSet<u64>, instances: &HashSet<u64>) {
        self.meshes.retain(|id, _| meshes.contains(id));
        self.textures.retain(|id, _| textures.contains(id));
        self.insts.retain(|id, _| instances.contains(id));
    }

    fn read_target(&self, target: RenderTargetId) -> Result<ImageRgba, GfxError> {
        let t = self.targets.get(&target).ok_or_else(|| GfxError::Target(format!("unknown render target {}", target.0)))?;
        let (w, h) = (t.width, t.height);
        let mut data = vec![0u8; (w as usize) * (h as usize) * 4];
        unsafe {
            let ptr = NonNull::new(data.as_mut_ptr() as *mut c_void).ok_or_else(|| GfxError::Backend("null readback pointer".into()))?;
            t.texture.getBytes_bytesPerRow_fromRegion_mipmapLevel(
                ptr,
                (w as usize) * 4,
                MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } },
                0,
            );
        }
        for px in data.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        Ok(ImageRgba { width: w, height: h, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_uniforms_pack_the_effect_and_count() {
        let ps = crate::gfx::scene::ParticleSystem::dust(crate::math::Vec3::ZERO, crate::math::Vec3::new(1.0, 2.0, 3.0), 250, 7);
        let u = ParticleU::new(&ps, 1.5, 10);
        assert_eq!(u.origin_effect[3], 0.0);
        assert_eq!(u.extents_count[3], 250.0);
        assert_eq!(u.control, [7.0, 1.5, 10.0, 0.0]);
        assert_eq!(std::mem::size_of::<ParticleU>(), 5 * 16);
        let _ = FRAME_U_SIZE;
    }
}
