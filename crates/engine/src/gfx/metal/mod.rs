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

mod uniforms;

use super::backend::{Backend, GfxError, ImageRgba, RenderTargetId};
use super::frame::{FrameStats, RenderFrame, TILE_STRIDE};
use super::scene::{Mesh, Texture, TextureAddress, TextureFormat};
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::{NSError, NSString};
use objc2_metal::*;
use std::collections::HashMap;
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
    include_str!("shaders/particles.metal"),
    include_str!("shaders/fog.metal"),
    include_str!("shaders/post.metal"),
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
        device
            .newTextureWithDescriptor(&d)
            .ok_or_else(|| GfxError::Backend(format!("failed to allocate a {w}x{h} texture")))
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

fn upload_texture(device: &Dev, queue: &ProtocolObject<dyn MTLCommandQueue>, t: &Texture) -> Result<MTex, GfxError> {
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
        let d = MTLTextureDescriptor::texture2DDescriptorWithPixelFormat_width_height_mipmapped(fmt, t.width as usize, t.height as usize, mips);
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
    if mips {
        let cb = queue.commandBuffer().ok_or_else(|| GfxError::Backend("no blit command buffer".into()))?;
        if let Some(bl) = cb.blitCommandEncoder() {
            bl.generateMipmapsForTexture(&tex);
            bl.endEncoding();
        }
        cb.commit();
        cb.waitUntilCompleted();
    }
    Ok(tex)
}

fn make_sampler(device: &Dev, repeat: bool, mips: bool) -> Result<Sampler, GfxError> {
    let d = MTLSamplerDescriptor::new();
    d.setMinFilter(MTLSamplerMinMagFilter::Linear);
    d.setMagFilter(MTLSamplerMinMagFilter::Linear);
    d.setMipFilter(if mips { MTLSamplerMipFilter::Linear } else { MTLSamplerMipFilter::NotMipmapped });
    let addr = if repeat { MTLSamplerAddressMode::Repeat } else { MTLSamplerAddressMode::ClampToEdge };
    d.setSAddressMode(addr);
    d.setTAddressMode(addr);
    if mips {
        d.setMaxAnisotropy(4);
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

fn upload_mesh(device: &Dev, mesh: &Mesh) -> Result<GpuMesh, GfxError> {
    let mut vb: Vec<f32> = Vec::with_capacity(mesh.vertices.len() * 8);
    for v in &mesh.vertices {
        vb.extend_from_slice(&[
            v.position[0], v.position[1], v.position[2], v.normal[0], v.normal[1], v.normal[2], v.uv[0], v.uv[1],
        ]);
    }
    let verts = alloc_buffer(device, vb.len() * 4)?;
    unsafe {
        if !vb.is_empty() {
            std::ptr::copy_nonoverlapping(vb.as_ptr() as *const u8, verts.contents().as_ptr() as *mut u8, vb.len() * 4);
        }
    }
    let indices = alloc_buffer(device, mesh.indices.len() * 4)?;
    unsafe {
        if !mesh.indices.is_empty() {
            std::ptr::copy_nonoverlapping(
                mesh.indices.as_ptr() as *const u8,
                indices.contents().as_ptr() as *mut u8,
                mesh.indices.len() * 4,
            );
        }
    }
    Ok(GpuMesh { verts, indices, index_count: mesh.indices.len() })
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
    device
        .newRenderPipelineStateWithDescriptor_error(&pd)
        .map_err(|e| GfxError::Pipeline(format!("{vs}/{fs}: {}", nserr(&e))))
}

fn shadow_pipe(device: &Dev, lib: &ProtocolObject<dyn MTLLibrary>) -> Result<Pipe, GfxError> {
    let vf = lib.newFunctionWithName(&ns("shadow_vs")).ok_or_else(|| GfxError::Shader("missing vertex function shadow_vs".into()))?;
    let pd = MTLRenderPipelineDescriptor::new();
    pd.setVertexFunction(Some(&vf));
    pd.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
    device
        .newRenderPipelineStateWithDescriptor_error(&pd)
        .map_err(|e| GfxError::Pipeline(format!("shadow_vs: {}", nserr(&e))))
}

fn compute_pipe(device: &Dev, lib: &ProtocolObject<dyn MTLLibrary>, name: &str) -> Result<CompPipe, GfxError> {
    let f = lib.newFunctionWithName(&ns(name)).ok_or_else(|| GfxError::Shader(format!("missing kernel {name}")))?;
    device
        .newComputePipelineStateWithFunction_error(&f)
        .map_err(|e| GfxError::Pipeline(format!("{name}: {}", nserr(&e))))
}

struct Pipelines {
    shadow: Pipe,
    gbuffer: Pipe,
    lighting: Pipe,
    ssr: Pipe,
    particle: Pipe,
    fog: Pipe,
    combine: Pipe,
    bloom_extract: Pipe,
    blur: Pipe,
    composite: Pipe,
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
            gbuffer: render_pipe(device, lib, "gbuf_vs", "gbuf_fs", &[rt, rt, rt], Some(MTLPixelFormat::Depth32Float), false)?,
            lighting: render_pipe(device, lib, "fullscreen_vs", "lighting_fs", &[rt], None, false)?,
            ssr: render_pipe(device, lib, "fullscreen_vs", "ssr_fs", &[rt], None, false)?,
            particle: render_pipe(device, lib, "particle_vs", "particle_fs", &[rt], None, true)?,
            fog: render_pipe(device, lib, "fullscreen_vs", "fog_fs", &[rt], None, false)?,
            combine: render_pipe(device, lib, "fullscreen_vs", "combine_fs", &[rt], None, false)?,
            bloom_extract: render_pipe(device, lib, "fullscreen_vs", "bloom_extract_fs", &[rt], None, false)?,
            blur: render_pipe(device, lib, "fullscreen_vs", "blur_fs", &[rt], None, false)?,
            composite: render_pipe(device, lib, "fullscreen_vs", "composite_fs", &[MTLPixelFormat::RGBA8Unorm], None, false)?,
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

struct GpuMesh {
    verts: Buf,
    indices: Buf,
    index_count: usize,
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
    ao: MTex,
    ao_blur: MTex,
    fog: MTex,
    bloom_a: MTex,
    bloom_b: MTex,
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
            ao: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, ao_usage, MTLStorageMode::Private)?,
            ao_blur: make_tex(device, width, height, MTLPixelFormat::RGBA8Unorm, ao_usage, MTLStorageMode::Private)?,
            fog: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            bloom_a: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
            bloom_b: make_tex(device, half_w, half_h, hdr, rt, MTLStorageMode::Private)?,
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
}

/// The macOS graphics backend (direct Metal).
pub struct MetalBackend {
    device: Retained<Dev>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    pipes: Pipelines,
    depth_rw: DepthState,
    targets: HashMap<RenderTargetId, GpuTarget>,
    passes: Option<PassTextures>,
    shadow_size: u32,
    shadow_maps: Vec<MTex>,
    shadow_cmp: Sampler,
    lin_clamp: Sampler,
    samplers: HashMap<(bool, bool), Sampler>,
    textures: HashMap<u64, MTex>,
    meshes: HashMap<u64, GpuMesh>,
    white: MTex,
    flat_normal: MTex,
    lights_buf: Buf,
    lights_cap: usize,
    suns_buf: Buf,
    suns_cap: usize,
    grid_buf: Buf,
    grid_cap: usize,
    particle_buf: Buf,
    particle_cap: usize,
}

impl MetalBackend {
    pub fn new() -> Result<MetalBackend, GfxError> {
        let device = MTLCreateSystemDefaultDevice().ok_or_else(|| GfxError::Device("no Metal device is available".into()))?;
        let queue = device
            .newCommandQueue()
            .ok_or_else(|| GfxError::Device("could not create a Metal command queue".into()))?;
        let opts = MTLCompileOptions::new();
        #[expect(deprecated, reason = "setMathMode needs macOS 15; keeping fast math off keeps frames reproducible on macOS 12+")]
        opts.setFastMathEnabled(false);
        let lib = device
            .newLibraryWithSource_options_error(&ns(SHADERS), Some(&opts))
            .map_err(|e| GfxError::Shader(nserr(&e)))?;
        let pipes = Pipelines::new(&device, &lib)?;
        let ds = MTLDepthStencilDescriptor::new();
        ds.setDepthCompareFunction(MTLCompareFunction::LessEqual);
        ds.setDepthWriteEnabled(true);
        let depth_rw = device
            .newDepthStencilStateWithDescriptor(&ds)
            .ok_or_else(|| GfxError::Pipeline("depth state".into()))?;
        let white = one_pixel(&device, [255, 255, 255, 255])?;
        let flat_normal = one_pixel(&device, [128, 128, 255, 255])?;
        let shadow_cmp = make_shadow_sampler(&device)?;
        let lin_clamp = make_sampler(&device, false, false)?;
        let lights_buf = alloc_buffer(&device, 16)?;
        let suns_buf = alloc_buffer(&device, 16)?;
        let grid_buf = alloc_buffer(&device, 16)?;
        let particle_buf = alloc_buffer(&device, 16)?;
        Ok(MetalBackend {
            device,
            queue,
            pipes,
            depth_rw,
            targets: HashMap::new(),
            passes: None,
            shadow_size: 0,
            shadow_maps: Vec::new(),
            shadow_cmp,
            lin_clamp,
            samplers: HashMap::new(),
            textures: HashMap::new(),
            meshes: HashMap::new(),
            white,
            flat_normal,
            lights_buf,
            lights_cap: 16,
            suns_buf,
            suns_cap: 16,
            grid_buf,
            grid_cap: 16,
            particle_buf,
            particle_cap: 16,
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

    fn gpu_texture(&mut self, t: &Texture) -> Result<(MTex, Sampler), GfxError> {
        let mips = t.mipmaps && t.width > 1 && t.height > 1;
        let tex = if let Some(tex) = self.textures.get(&t.id) {
            tex.clone()
        } else {
            let tex = upload_texture(&self.device, &self.queue, t)?;
            self.textures.insert(t.id, tex.clone());
            tex
        };
        let key = (t.address == TextureAddress::Repeat, mips);
        let sampler = if let Some(s) = self.samplers.get(&key) {
            s.clone()
        } else {
            let s = make_sampler(&self.device, key.0, key.1)?;
            self.samplers.insert(key, s.clone());
            s
        };
        Ok((tex, sampler))
    }

    fn prepare_draws(&mut self, frame: &RenderFrame<'_>) -> Result<(Vec<PreparedDraw>, u64), GfxError> {
        let mut draws = Vec::with_capacity(frame.items.len());
        let mut triangles = 0u64;
        for it in &frame.items {
            if !self.meshes.contains_key(&it.mesh.id) {
                let mesh = upload_mesh(&self.device, it.mesh)?;
                self.meshes.insert(it.mesh.id, mesh);
            }
            triangles += it.mesh.triangle_count();
            let m = it.material;
            let (t0, s0) = match &m.base_color_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            let (t1, s1) = match &m.normal_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.flat_normal.clone(), self.lin_clamp.clone()),
            };
            let (t2, s2) = match &m.orm_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            let (t3, s3) = match &m.emissive_map {
                Some(t) => self.gpu_texture(t)?,
                None => (self.white.clone(), self.lin_clamp.clone()),
            };
            draws.push(PreparedDraw {
                object: ObjectU::new(&it.model, &it.normal),
                material: MaterialU::new(m),
                mesh_id: it.mesh.id,
                cast_shadow: it.cast_shadow,
                double_sided: m.double_sided,
                textures: [t0, t1, t2, t3],
                samplers: [s0, s1, s2, s3],
            });
        }
        Ok((draws, triangles))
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
    let enc = cb
        .renderCommandEncoderWithDescriptor(&rp)
        .ok_or_else(|| GfxError::Backend("failed to create a render encoder".into()))?;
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
    let enc = cb
        .computeCommandEncoder()
        .ok_or_else(|| GfxError::Backend("failed to create a compute encoder".into()))?;
    enc.setComputePipelineState(pipe);
    setup(&enc);
    enc.dispatchThreadgroups_threadsPerThreadgroup(
        MTLSize { width: groups.0.max(1) as usize, height: groups.1.max(1) as usize, depth: 1 },
        MTLSize { width: threads.0 as usize, height: threads.1 as usize, depth: 1 },
    );
    enc.endEncoding();
    Ok(())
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
        self.ensure_passes(frame.width, frame.height)?;
        let shadow_res = frame.settings.shadow_resolution.clamp(256, 4096);
        self.ensure_shadow_maps(shadow_res)?;
        let frame_u = FrameU::new(frame, shadow_res);
        let (draws, triangles) = self.prepare_draws(frame)?;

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
        let sun_bytes = suns.len() * std::mem::size_of::<super::frame::GpuSun>();
        if self.suns_cap < sun_bytes.max(16) {
            self.suns_cap = sun_bytes.max(16).next_power_of_two();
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
                let enc = cb
                    .renderCommandEncoderWithDescriptor(&rp)
                    .ok_or_else(|| GfxError::Backend("shadow encoder".into()))?;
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

        // 2. G-buffer pass (MRT + depth).
        {
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let atts = rp.colorAttachments();
                for i in 0..3 {
                    let tex: &MTex = match i {
                        0 => &p.albedo,
                        1 => &p.normal,
                        _ => &p.emissive,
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
            let enc = cb
                .renderCommandEncoderWithDescriptor(&rp)
                .ok_or_else(|| GfxError::Backend("gbuffer encoder".into()))?;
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
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 0);
                }
                for i in 0..4 {
                    unsafe {
                        enc.setFragmentTexture_atIndex(Some(&*d.textures[i]), i);
                        enc.setFragmentSamplerState_atIndex(Some(&d.samplers[i]), i);
                    }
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
        compute_dispatch(&cb, &self.pipes.tile_cull, (frame.tiles_x, frame.tiles_y), (8, 8), |enc| {
            unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                enc.setBuffer_offset_atIndex(Some(&self.lights_buf), 0, 1);
                enc.setBuffer_offset_atIndex(Some(&self.grid_buf), 0, 2);
                enc.setTexture_atIndex(Some(&*p.depth), 0);
            }
        })?;
        passes += 1;

        // 4. SSAO and its bilateral blur.
        if ssao_on {
            let groups = (frame.width.div_ceil(8), frame.height.div_ceil(8));
            compute_dispatch(&cb, &self.pipes.ssao, groups, (8, 8), |enc| {
                unsafe {
                    enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                    enc.setTexture_atIndex(Some(&*p.depth), 0);
                    enc.setTexture_atIndex(Some(&*p.normal), 1);
                    enc.setTexture_atIndex(Some(&*p.ao), 2);
                }
            })?;
            compute_dispatch(&cb, &self.pipes.ssao_blur, groups, (8, 8), |enc| {
                unsafe {
                    enc.setBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 0);
                    enc.setTexture_atIndex(Some(&*p.depth), 0);
                    enc.setTexture_atIndex(Some(&*p.ao), 1);
                    enc.setTexture_atIndex(Some(&*p.ao_blur), 2);
                }
            })?;
            passes += 2;
        }

        // 5. Deferred lighting.
        fs_pass(&cb, &self.pipes.lighting, &p.hdr, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.grid_buf), 0, 1);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.suns_buf), 0, 3);
                enc.setFragmentTexture_atIndex(Some(&*p.albedo), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.normal), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.emissive), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 3);
                enc.setFragmentTexture_atIndex(Some(&*p.ao_blur), 4);
                for i in 0..4 {
                    enc.setFragmentTexture_atIndex(Some(&*self.shadow_maps[i]), 5 + i);
                }
                enc.setFragmentSamplerState_atIndex(Some(&*self.shadow_cmp), 0);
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

        // 7. Particles: stateless compute, then additive billboards into the HDR buffer.
        if total_particles > 0 {
            let mut base = 0u32;
            for ps in &frame.particles {
                let pu = ParticleU::new(ps, frame.settings.time, base);
                compute_dispatch(&cb, &self.pipes.particle_gen, (ps.count.div_ceil(64), 1), (64, 1), |enc| {
                    unsafe {
                        enc.setBytes_length_atIndex(bytes_ptr(&pu), std::mem::size_of::<ParticleU>(), 0);
                        enc.setBuffer_offset_atIndex(Some(&self.particle_buf), 0, 1);
                    }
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
                    enc.drawPrimitives_vertexStart_vertexCount_instanceCount(
                        MTLPrimitiveType::Triangle,
                        0,
                        6,
                        total_particles as usize,
                    );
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

        Ok(FrameStats {
            frame_ms: started.elapsed().as_secs_f64() * 1000.0,
            draw_calls: draws.len() as u32,
            triangles,
            lights: (lights.len() + suns.len()) as u32,
            shadow_maps: if shadows_on { shadow_count as u32 } else { 0 },
            particles: total_particles,
            passes,
        })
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
                MTLRegion {
                    origin: MTLOrigin { x: 0, y: 0, z: 0 },
                    size: MTLSize { width: w as usize, height: h as usize, depth: 1 },
                },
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
