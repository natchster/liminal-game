//! Legacy-compatible rendering path of the Metal backend: the game's surface
//! model (G-buffer, tile-clustered lighting, forward pass for transparents,
//! sprites, points and lines), the grade + CSS filter composite, the overlay
//! layers and rendering into a caller-owned texture (the window drawable or an
//! offscreen target).

use super::uniforms::{FrameU, MaterialU, ObjectU};
use super::{
    Buf, DepthState, FRAME_U_SIZE, GfxError, MATERIAL_U_SIZE, MTex, MetalBackend, OBJECT_U_SIZE, Pipe, Sampler, SamplerKey, alloc_buffer,
    bytes_of_slice, bytes_ptr, compute_dispatch, fs_pass, make_tex, ns, nserr, write_f32,
};
use crate::gfx::backend::{NativeTexture, RenderTargetId};
use crate::gfx::frame::{FrameStats, GpuLight, RenderFrame, TILE_STRIDE};
use crate::gfx::overlay::{OverlayImage, OverlayOp};
use crate::gfx::scene::{BlendMode, CullMode, InstanceBatchData, Material, Mesh, Primitive, ShadingModel};
use crate::math::Vec3;
use objc2::runtime::ProtocolObject;
use objc2_metal::*;
use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct LegacyPipeKey {
    pub(super) blend: u8,
    pub(super) color_write: bool,
    pub(super) point_topology: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) struct OverlayPipeKey {
    pub(super) kind: u8,
    pub(super) format: u8,
}

pub(super) struct GpuInst {
    pub(super) revision: u64,
    pub(super) mats: Buf,
    pub(super) cols: Option<Buf>,
    pub(super) wear: Option<Buf>,
}

pub(super) struct OverlayTex {
    pub(super) version: u64,
    pub(super) tex: MTex,
    pub(super) width: u32,
    pub(super) height: u32,
}

struct InstDraw {
    mats: Buf,
    cols: Option<Buf>,
    wear: Option<Buf>,
    count: usize,
}

/// Per-draw local light list of a forward Lambert/Phong draw: the nearest 96
/// lights whose reach touches the draw's bounding sphere (the legacy renderer's
/// selection; layout matches `LegacyLightListU` in legacy.metal).
#[repr(C)]
#[derive(Clone, Copy)]
struct LegacyLightListU {
    count: u32,
    pad: [u32; 3],
    idx: [u32; 96],
}

const EMPTY_LIGHT_LIST: LegacyLightListU = LegacyLightListU { count: 0, pad: [0; 3], idx: [0; 96] };

fn build_legacy_light_list(lights: &[GpuLight], center: [f64; 3], radius: f64) -> LegacyLightListU {
    let mut out = LegacyLightListU { count: 0, pad: [0; 3], idx: [0; 96] };
    let c = Vec3::new(center[0], center[1], center[2]);
    let mut points: Vec<(f64, u32)> = Vec::new();
    let mut spots: Vec<(f64, u32)> = Vec::new();
    for (i, l) in lights.iter().enumerate() {
        let reach = if l.extra[1] > 0.0 { l.extra[1] as f64 } else { f64::INFINITY };
        let p = Vec3::new(l.pos_radius[0] as f64, l.pos_radius[1] as f64, l.pos_radius[2] as f64);
        let d = p.distance_to(&c);
        if !(reach.is_infinite() || radius < 0.0 || d <= reach + radius) {
            continue;
        }
        if l.spot_shadow[1] < 0.5 {
            points.push((d, i as u32));
        } else {
            spots.push((d, i as u32));
        }
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i) in points.into_iter().take(96) {
        out.idx[out.count as usize] = i;
        out.count += 1;
    }
    let left = 96 - out.count as usize;
    for (_, i) in spots.into_iter().take(left) {
        out.idx[out.count as usize] = i;
        out.count += 1;
    }
    out
}

struct PreparedLegacyDraw {
    object: ObjectU,
    material: MaterialU,
    depth: DepthState,
    cull: CullMode,
    polygon_offset: Option<[f32; 2]>,
    pipeline: Option<Pipe>,
    sprite: bool,
    primitive: Primitive,
    textures: [MTex; 3],
    samplers: [Sampler; 3],
    mesh_id: u64,
    index_count: usize,
    instances: usize,
    inst: Option<InstDraw>,
    light_list: Option<Box<LegacyLightListU>>,
}

struct LegacyPrepared {
    frame_u: FrameU,
    opaque: Vec<PreparedLegacyDraw>,
    forward: Vec<PreparedLegacyDraw>,
    ll_tex: MTex,
    ll_sampler: Sampler,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct OverlayP {
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    d: [f32; 4],
    e: [f32; 4],
    f: [f32; 4],
    g: [f32; 4],
    h: [f32; 4],
    i: [f32; 4],
    j: [f32; 4],
}

struct OverlayPrepared {
    pipe: Pipe,
    rect: [f32; 4],
    params: OverlayP,
    texture: Option<MTex>,
    sampler: Option<Sampler>,
}

fn format_code(fmt: MTLPixelFormat) -> Result<u8, GfxError> {
    if fmt == MTLPixelFormat::RGBA8Unorm {
        Ok(0)
    } else if fmt == MTLPixelFormat::BGRA8Unorm {
        Ok(1)
    } else {
        Err(GfxError::Backend(format!("unsupported legacy output pixel format {fmt:?}")))
    }
}

fn pixel_format_of(code: u8) -> Result<MTLPixelFormat, GfxError> {
    match code {
        0 => Ok(MTLPixelFormat::RGBA8Unorm),
        1 => Ok(MTLPixelFormat::BGRA8Unorm),
        _ => Err(GfxError::Backend(format!("unsupported legacy output pixel format code {code}"))),
    }
}

fn cb_error(cb: &ProtocolObject<dyn MTLCommandBuffer>) -> Result<(), GfxError> {
    if let Some(e) = cb.error() {
        return Err(GfxError::Backend(format!("command buffer failed: {}", nserr(&e))));
    }
    Ok(())
}

impl MetalBackend {
    fn legacy_depth_state(&mut self, test: bool, write: bool) -> Result<DepthState, GfxError> {
        if let Some(s) = self.depth_states.get(&(test, write)) {
            return Ok(s.clone());
        }
        let d = MTLDepthStencilDescriptor::new();
        d.setDepthCompareFunction(if test { MTLCompareFunction::LessEqual } else { MTLCompareFunction::Always });
        d.setDepthWriteEnabled(write);
        let s = self.device.newDepthStencilStateWithDescriptor(&d).ok_or_else(|| GfxError::Pipeline("legacy depth state".into()))?;
        self.depth_states.insert((test, write), s.clone());
        Ok(s)
    }

    fn legacy_forward_pipe(&mut self, key: LegacyPipeKey) -> Result<Pipe, GfxError> {
        if let Some(p) = self.legacy_forward.get(&key) {
            return Ok(p.clone());
        }
        let vf =
            self.lib.newFunctionWithName(&ns("legacy_vs")).ok_or_else(|| GfxError::Shader("missing vertex function legacy_vs".into()))?;
        let ff = self
            .lib
            .newFunctionWithName(&ns("legacy_forward_fs"))
            .ok_or_else(|| GfxError::Shader("missing fragment function legacy_forward_fs".into()))?;
        let pd = MTLRenderPipelineDescriptor::new();
        pd.setVertexFunction(Some(&vf));
        pd.setFragmentFunction(Some(&ff));
        pd.setDepthAttachmentPixelFormat(MTLPixelFormat::Depth32Float);
        if key.point_topology {
            unsafe {
                pd.setInputPrimitiveTopology(MTLPrimitiveTopologyClass::Point);
            }
        }
        // lines keep the unspecified topology class: legacy_vs always writes
        // [[point_size]], which Metal rejects for a declared Line class
        unsafe {
            let ca = pd.colorAttachments().objectAtIndexedSubscript(0);
            ca.setPixelFormat(MTLPixelFormat::RGBA8Unorm);
            if !key.color_write {
                ca.setWriteMask(MTLColorWriteMask::empty());
            }
            match key.blend {
                0 => ca.setBlendingEnabled(false),
                1 => {
                    ca.setBlendingEnabled(true);
                    ca.setRgbBlendOperation(MTLBlendOperation::Add);
                    ca.setAlphaBlendOperation(MTLBlendOperation::Add);
                    ca.setSourceRGBBlendFactor(MTLBlendFactor::SourceAlpha);
                    ca.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
                    ca.setSourceAlphaBlendFactor(MTLBlendFactor::One);
                    ca.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
                }
                2 => {
                    ca.setBlendingEnabled(true);
                    ca.setRgbBlendOperation(MTLBlendOperation::Add);
                    ca.setAlphaBlendOperation(MTLBlendOperation::Add);
                    ca.setSourceRGBBlendFactor(MTLBlendFactor::SourceAlpha);
                    ca.setDestinationRGBBlendFactor(MTLBlendFactor::One);
                    ca.setSourceAlphaBlendFactor(MTLBlendFactor::SourceAlpha);
                    ca.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
                }
                3 => {
                    ca.setBlendingEnabled(true);
                    ca.setRgbBlendOperation(MTLBlendOperation::Add);
                    ca.setAlphaBlendOperation(MTLBlendOperation::Add);
                    ca.setSourceRGBBlendFactor(MTLBlendFactor::Zero);
                    ca.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceColor);
                    ca.setSourceAlphaBlendFactor(MTLBlendFactor::Zero);
                    ca.setDestinationAlphaBlendFactor(MTLBlendFactor::One);
                }
                _ => {
                    ca.setBlendingEnabled(true);
                    ca.setRgbBlendOperation(MTLBlendOperation::Add);
                    ca.setAlphaBlendOperation(MTLBlendOperation::Add);
                    ca.setSourceRGBBlendFactor(MTLBlendFactor::Zero);
                    ca.setDestinationRGBBlendFactor(MTLBlendFactor::SourceColor);
                    ca.setSourceAlphaBlendFactor(MTLBlendFactor::Zero);
                    ca.setDestinationAlphaBlendFactor(MTLBlendFactor::SourceAlpha);
                }
            }
        }
        let p = self
            .device
            .newRenderPipelineStateWithDescriptor_error(&pd)
            .map_err(|e| GfxError::Pipeline(format!("legacy_forward {key:?}: {}", nserr(&e))))?;
        self.legacy_forward.insert(key, p.clone());
        self.program_count += 1;
        Ok(p)
    }

    fn composite_pipe(&mut self, fmt_code: u8) -> Result<Pipe, GfxError> {
        if fmt_code == 0 {
            return Ok(self.pipes.legacy_composite.clone());
        }
        if let Some(p) = self.composite_pipes.get(&fmt_code) {
            return Ok(p.clone());
        }
        let fmt = pixel_format_of(fmt_code)?;
        let vf = self
            .lib
            .newFunctionWithName(&ns("fullscreen_vs"))
            .ok_or_else(|| GfxError::Shader("missing vertex function fullscreen_vs".into()))?;
        let ff = self
            .lib
            .newFunctionWithName(&ns("legacy_composite_fs"))
            .ok_or_else(|| GfxError::Shader("missing fragment function legacy_composite_fs".into()))?;
        let pd = MTLRenderPipelineDescriptor::new();
        pd.setVertexFunction(Some(&vf));
        pd.setFragmentFunction(Some(&ff));
        unsafe {
            pd.colorAttachments().objectAtIndexedSubscript(0).setPixelFormat(fmt);
        }
        let p = self
            .device
            .newRenderPipelineStateWithDescriptor_error(&pd)
            .map_err(|e| GfxError::Pipeline(format!("legacy_composite {fmt_code}: {}", nserr(&e))))?;
        self.composite_pipes.insert(fmt_code, p.clone());
        self.program_count += 1;
        Ok(p)
    }

    fn overlay_pipe(&mut self, kind: u8, fmt_code: u8) -> Result<Pipe, GfxError> {
        let key = OverlayPipeKey { kind, format: fmt_code };
        if let Some(p) = self.overlay_pipes.get(&key) {
            return Ok(p.clone());
        }
        let fmt = pixel_format_of(fmt_code)?;
        let vs = self.lib.newFunctionWithName(&ns("vs_quad")).ok_or_else(|| GfxError::Shader("missing vertex function vs_quad".into()))?;
        let fname = match kind {
            1 => "fs_overlay_image",
            2 => "fs_overlay_fill",
            3 => "fs_overlay_radial",
            4 => "fs_overlay_aberration",
            _ => return Err(GfxError::Pipeline(format!("unknown overlay kind {kind}"))),
        };
        let ff = self.lib.newFunctionWithName(&ns(fname)).ok_or_else(|| GfxError::Shader(format!("missing fragment function {fname}")))?;
        let pd = MTLRenderPipelineDescriptor::new();
        pd.setVertexFunction(Some(&vs));
        pd.setFragmentFunction(Some(&ff));
        unsafe {
            pd.colorAttachments().objectAtIndexedSubscript(0).setPixelFormat(fmt);
        }
        let p = self
            .device
            .newRenderPipelineStateWithDescriptor_error(&pd)
            .map_err(|e| GfxError::Pipeline(format!("overlay {kind} fmt {fmt_code}: {}", nserr(&e))))?;
        self.overlay_pipes.insert(key, p.clone());
        self.program_count += 1;
        Ok(p)
    }

    fn overlay_texture(&mut self, img: &OverlayImage<'_>) -> Result<MTex, GfxError> {
        let (w, h) = (img.width, img.height);
        if w == 0 || h == 0 {
            return Ok(self.white.clone());
        }
        let existing = self.overlay_texs.get(&img.id).map(|e| (e.width == w && e.height == h, e.version, e.tex.clone()));
        let tex = match existing {
            Some((true, version, tex)) => {
                if version != img.version {
                    upload_overlay(&tex, w, h, img.premul_rgba)?;
                    self.overlay_texs.insert(img.id, OverlayTex { version: img.version, tex: tex.clone(), width: w, height: h });
                }
                tex
            }
            _ => {
                let tex = make_tex(&self.device, w, h, MTLPixelFormat::RGBA8Unorm, MTLTextureUsage::ShaderRead, MTLStorageMode::Shared)?;
                upload_overlay(&tex, w, h, img.premul_rgba)?;
                self.overlay_texs.insert(img.id, OverlayTex { version: img.version, tex: tex.clone(), width: w, height: h });
                tex
            }
        };
        Ok(tex)
    }

    fn upload_instances(&self, data: &InstanceBatchData) -> Result<InstDraw, GfxError> {
        let count = data.matrices.len();
        let mat_bytes = count * 64;
        let mats = alloc_buffer(&self.device, mat_bytes)?;
        unsafe {
            std::ptr::copy_nonoverlapping(data.matrices.as_ptr() as *const u8, mats.contents().as_ptr() as *mut u8, mat_bytes);
        }
        let cols = match &data.colors {
            Some(cs) => {
                let mut v: Vec<f32> = Vec::with_capacity(count * 4);
                for i in 0..count {
                    let c = cs.get(i).copied().unwrap_or([1.0, 1.0, 1.0, 0.0]);
                    v.extend_from_slice(&c);
                }
                let b = alloc_buffer(&self.device, count * 16)?;
                write_f32(&b, &v);
                Some(b)
            }
            None => None,
        };
        let wear = match &data.wear {
            Some(ws) => {
                let mut v: Vec<f32> = Vec::with_capacity(count * 4);
                for i in 0..count {
                    let c = ws.get(i).copied().unwrap_or([0.0, 0.0, 0.0, 0.0]);
                    v.extend_from_slice(&c);
                }
                let b = alloc_buffer(&self.device, count * 16)?;
                write_f32(&b, &v);
                Some(b)
            }
            None => None,
        };
        Ok(InstDraw { mats, cols, wear, count })
    }

    fn sync_instances(&mut self, data: &InstanceBatchData) -> Result<InstDraw, GfxError> {
        let count = data.matrices.len();
        if count == 0 {
            return Ok(InstDraw { mats: self.dummy_buf.clone(), cols: None, wear: None, count: 0 });
        }
        if data.id != 0 {
            let fresh = self.insts.get(&data.id).is_none_or(|e| e.revision != data.revision);
            if fresh {
                let built = self.upload_instances(data)?;
                self.insts.insert(data.id, GpuInst { revision: data.revision, mats: built.mats, cols: built.cols, wear: built.wear });
            }
            let e = &self.insts[&data.id];
            Ok(InstDraw { mats: e.mats.clone(), cols: e.cols.clone(), wear: e.wear.clone(), count })
        } else {
            self.upload_instances(data)
        }
    }

    #[allow(clippy::too_many_arguments, reason = "a legacy draw needs mesh, material, object, instance and target state")]
    fn prepare_one_draw(
        &mut self,
        mesh: &Mesh,
        material: &Material,
        object: ObjectU,
        slot: u32,
        inst: Option<InstDraw>,
        forward: bool,
        ll_tex: &MTex,
        ll_sampler: &Sampler,
    ) -> Result<PreparedLegacyDraw, GfxError> {
        self.sync_mesh(mesh)?;
        let (has_colors, index_count) = {
            let m = self.meshes.get(&mesh.id).ok_or_else(|| GfxError::Backend(format!("legacy mesh {} was not uploaded", mesh.id)))?;
            (m.has_colors, m.index_count)
        };
        let (map_tex, map_samp) = match &material.base_color_map {
            Some(t) => self.gpu_texture(t)?,
            None => (self.white.clone(), self.lin_clamp.clone()),
        };
        let (bump_tex, bump_samp) = match &material.bump_map {
            Some(t) => self.gpu_texture(t)?,
            None => (self.white.clone(), self.lin_clamp.clone()),
        };
        let mut mu = MaterialU::from_material(material, slot);
        mu.flags0[2] = if material.vertex_colors { if mesh.color_size == 4 { 4.0 } else { 3.0 } } else { 0.0 };
        mu.flags0[3] = if has_colors { 1.0 } else { 0.0 };
        if let Some(i) = &inst {
            mu.bits[0] |= 1 << 10;
            if i.cols.is_some() {
                mu.bits[0] |= 1 << 11;
            }
        }
        let depth = self.legacy_depth_state(material.depth_test, material.depth_write)?;
        let sprite = matches!(material.primitive, Primitive::Sprite);
        let cull = if matches!(material.primitive, Primitive::Points | Primitive::Lines | Primitive::LineStrip) {
            CullMode::None
        } else {
            material.cull
        };
        let pipeline = if forward {
            let blend = match material.blending {
                BlendMode::None => 0,
                BlendMode::Normal => 1,
                BlendMode::Additive => 2,
                BlendMode::Subtractive => 3,
                BlendMode::Multiply => 4,
            };
            let key =
                LegacyPipeKey { blend, color_write: material.color_write, point_topology: matches!(material.primitive, Primitive::Points) };
            Some(self.legacy_forward_pipe(key)?)
        } else {
            None
        };
        let instances = inst.as_ref().map_or(1, |i| i.count);
        Ok(PreparedLegacyDraw {
            object,
            material: mu,
            depth,
            cull,
            polygon_offset: material.polygon_offset,
            pipeline,
            sprite,
            primitive: material.primitive,
            textures: [map_tex, ll_tex.clone(), bump_tex],
            samplers: [map_samp, ll_sampler.clone(), bump_samp],
            mesh_id: mesh.id,
            index_count,
            instances,
            inst,
            light_list: None,
        })
    }

    fn prepare_legacy(&mut self, frame: &RenderFrame<'_>) -> Result<LegacyPrepared, GfxError> {
        let white = self.white.clone();
        let (ll_tex, ll_sampler) = match frame.settings.environment.light_map.as_ref().and_then(|lm| lm.texture.clone()) {
            Some(t) => self.gpu_texture(&t)?,
            None => (white, self.lin_clamp.clone()),
        };
        // Lights: the deferred lighting pass reads the tile-clustered grid; forward
        // Lambert/Phong draws get a per-draw nearest-96 light list like the legacy
        // renderer (a scene can hold hundreds of lights and a draw must not loop
        // over all of them per pixel).
        let light_bytes = frame.lights.local.len() * std::mem::size_of::<GpuLight>();
        if self.lights_cap < light_bytes.max(16) {
            self.lights_cap = light_bytes.max(16).next_power_of_two();
            self.lights_buf = alloc_buffer(&self.device, self.lights_cap)?;
        }
        if light_bytes > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(
                    bytes_of_slice(frame.lights.local.as_slice()).as_ptr(),
                    self.lights_buf.contents().as_ptr() as *mut u8,
                    light_bytes,
                );
            }
        }
        let grid_bytes = (frame.tiles_x as usize) * (frame.tiles_y as usize) * TILE_STRIDE * 4;
        if self.grid_cap < grid_bytes {
            self.grid_cap = grid_bytes.next_power_of_two();
            self.grid_buf = alloc_buffer(&self.device, self.grid_cap)?;
        }
        // Material table for the deferred lighting pass.
        if !frame.materials.is_empty() {
            let need = frame.materials.len() * MATERIAL_U_SIZE;
            if self.mat_table_cap < need {
                self.mat_table_cap = need.next_power_of_two();
                self.mat_table_buf = alloc_buffer(&self.device, self.mat_table_cap)?;
            }
            let mut table: Vec<MaterialU> = Vec::with_capacity(frame.materials.len());
            for (i, m) in frame.materials.iter().enumerate() {
                table.push(MaterialU::from_material(m, i as u32));
            }
            unsafe {
                std::ptr::copy_nonoverlapping(table.as_ptr() as *const u8, self.mat_table_buf.contents().as_ptr() as *mut u8, need);
            }
        }
        let frame_u = FrameU::new(frame, 256);
        // The legacy style keeps the caller's exact draw order across plain
        // draws and instanced batches: merge both lists by their order key.
        let mut opaque: Vec<(u64, PreparedLegacyDraw)> = Vec::with_capacity(frame.items.len() + frame.batches.len());
        let mut forward: Vec<(u64, PreparedLegacyDraw)> = Vec::with_capacity(frame.forward.len() + frame.forward_batches.len());
        for it in &frame.items {
            let object =
                ObjectU::new(&it.model, &it.normal, it.use_wear, [it.sprite_center[0], it.sprite_center[1], it.material.rotation, 0.0]);
            let d = self.prepare_one_draw(it.mesh, it.material, object, it.material_slot, None, false, &ll_tex, &ll_sampler)?;
            opaque.push((it.order, d));
        }
        for b in &frame.batches {
            if b.instances.matrices.is_empty() {
                continue;
            }
            let inst = self.sync_instances(b.instances)?;
            let object = ObjectU::new(&b.model, &b.normal, b.use_wear, [0.5, 0.5, b.material.rotation, 0.0]);
            let d = self.prepare_one_draw(b.mesh, b.material, object, b.material_slot, Some(inst), false, &ll_tex, &ll_sampler)?;
            opaque.push((b.order, d));
        }
        for it in &frame.forward {
            let object =
                ObjectU::new(&it.model, &it.normal, it.use_wear, [it.sprite_center[0], it.sprite_center[1], it.material.rotation, 0.0]);
            let mut d = self.prepare_one_draw(it.mesh, it.material, object, 0, None, true, &ll_tex, &ll_sampler)?;
            if matches!(it.material.shading, ShadingModel::Lambert | ShadingModel::Phong) {
                d.light_list = Some(Box::new(build_legacy_light_list(&frame.lights.local, it.bounds_center, it.bounds_radius)));
            }
            forward.push((it.order, d));
        }
        for b in &frame.forward_batches {
            if b.instances.matrices.is_empty() {
                continue;
            }
            let inst = self.sync_instances(b.instances)?;
            let object = ObjectU::new(&b.model, &b.normal, b.use_wear, [0.5, 0.5, b.material.rotation, 0.0]);
            let mut d = self.prepare_one_draw(b.mesh, b.material, object, 0, Some(inst), true, &ll_tex, &ll_sampler)?;
            if matches!(b.material.shading, ShadingModel::Lambert | ShadingModel::Phong) {
                d.light_list = Some(Box::new(build_legacy_light_list(&frame.lights.local, b.bounds_center, b.bounds_radius)));
            }
            forward.push((b.order, d));
        }
        opaque.sort_by_key(|(order, _)| *order);
        forward.sort_by_key(|(order, _)| *order);
        let opaque: Vec<PreparedLegacyDraw> = opaque.into_iter().map(|(_, d)| d).collect();
        let forward: Vec<PreparedLegacyDraw> = forward.into_iter().map(|(_, d)| d).collect();
        Ok(LegacyPrepared { frame_u, opaque, forward, ll_tex, ll_sampler })
    }

    fn encode_scene_draw(
        &self,
        enc: &ProtocolObject<dyn MTLRenderCommandEncoder>,
        d: &PreparedLegacyDraw,
        gbuf: bool,
    ) -> Result<(u32, u64, u64, u64), GfxError> {
        enc.setDepthStencilState(Some(&d.depth));
        let cull = match d.cull {
            CullMode::Back => MTLCullMode::Back,
            CullMode::Front => MTLCullMode::Front,
            CullMode::None => MTLCullMode::None,
        };
        enc.setCullMode(cull);
        if let Some([units, factor]) = d.polygon_offset {
            enc.setDepthBias_slopeScale_clamp(units * 5e-7, factor, 0.0);
        } else {
            enc.setDepthBias_slopeScale_clamp(0.0, 0.0, 0.0);
        }
        let db = &self.dummy_buf;
        if d.sprite && !gbuf {
            unsafe {
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 0);
                enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 3);
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 4);
                enc.setVertexBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 5);
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 6);
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 7);
                enc.setVertexBuffer_offset_atIndex(Some(db), 0, 8);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 5);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&EMPTY_LIGHT_LIST), std::mem::size_of::<LegacyLightListU>(), 6);
                for i in 0..3 {
                    enc.setFragmentTexture_atIndex(Some(&*d.textures[i]), i);
                    enc.setFragmentSamplerState_atIndex(Some(&d.samplers[i]), i);
                }
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
            }
            return Ok((1, 2, 0, 0));
        }
        if d.sprite || d.index_count == 0 {
            return Ok((0, 0, 0, 0));
        }
        let mesh =
            self.meshes.get(&d.mesh_id).ok_or_else(|| GfxError::Backend(format!("legacy mesh {} missing during encoding", d.mesh_id)))?;
        let inst_mats = d.inst.as_ref().map_or(db, |i| &i.mats);
        let inst_cols = d.inst.as_ref().and_then(|i| i.cols.as_ref()).unwrap_or(db);
        let inst_wear = d.inst.as_ref().and_then(|i| i.wear.as_ref()).unwrap_or(db);
        let colors = mesh.colors.as_ref().unwrap_or(db);
        unsafe {
            enc.setVertexBuffer_offset_atIndex(Some(&mesh.verts), 0, 0);
            enc.setVertexBytes_length_atIndex(bytes_ptr(&d.object), OBJECT_U_SIZE, 1);
            enc.setVertexBuffer_offset_atIndex(Some(&mesh.rest), 0, 3);
            enc.setVertexBuffer_offset_atIndex(Some(colors), 0, 4);
            enc.setVertexBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 5);
            enc.setVertexBuffer_offset_atIndex(Some(inst_mats), 0, 6);
            enc.setVertexBuffer_offset_atIndex(Some(inst_cols), 0, 7);
            enc.setVertexBuffer_offset_atIndex(Some(inst_wear), 0, 8);
            if gbuf {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 0);
            } else {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&d.material), MATERIAL_U_SIZE, 5);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                let ll = d.light_list.as_deref().unwrap_or(&EMPTY_LIGHT_LIST);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(ll), std::mem::size_of::<LegacyLightListU>(), 6);
            }
            for i in 0..3 {
                enc.setFragmentTexture_atIndex(Some(&*d.textures[i]), i);
                enc.setFragmentSamplerState_atIndex(Some(&d.samplers[i]), i);
            }
            let prim = if gbuf {
                MTLPrimitiveType::Triangle
            } else {
                match d.primitive {
                    Primitive::Points => MTLPrimitiveType::Point,
                    Primitive::Lines => MTLPrimitiveType::Line,
                    Primitive::LineStrip => MTLPrimitiveType::LineStrip,
                    _ => MTLPrimitiveType::Triangle,
                }
            };
            enc.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount(
                prim,
                d.index_count,
                MTLIndexType::UInt32,
                &mesh.indices,
                0,
                d.instances,
            );
            let inst = d.instances as u64;
            let count = d.index_count as u64;
            let (tri, pts, lines) = match prim {
                MTLPrimitiveType::Point => (0, count * inst, 0),
                MTLPrimitiveType::Line | MTLPrimitiveType::LineStrip => (0, 0, count * inst),
                _ => (count / 3 * inst, 0, 0),
            };
            Ok((1, tri, pts, lines))
        }
    }

    fn encode_legacy_scene(
        &self,
        cb: &ProtocolObject<dyn MTLCommandBuffer>,
        frame: &RenderFrame<'_>,
        prep: &LegacyPrepared,
        target: &ProtocolObject<dyn MTLTexture>,
        composite_pipe: &Pipe,
    ) -> Result<(u32, u64, u64, u64, u32), GfxError> {
        let p = self.passes.as_ref().ok_or_else(|| GfxError::Backend("pass textures missing".into()))?;
        let mut calls = 0u32;
        let mut triangles = 0u64;
        let mut points = 0u64;
        let mut lines = 0u64;
        let mut passes = 0u32;

        // 1. Opaque G-buffer (albedo, normal, emissive, spec, aux) + depth.
        {
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let atts = rp.colorAttachments();
                for i in 0..5 {
                    let tex: &MTex = match i {
                        0 => &p.albedo,
                        1 => &p.normal,
                        2 => &p.emissive,
                        3 => &p.legacy_spec,
                        _ => &p.legacy_aux,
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
            let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("legacy gbuffer encoder".into()))?;
            enc.setRenderPipelineState(&self.pipes.legacy_gbuffer);
            enc.setFrontFacingWinding(MTLWinding::CounterClockwise);
            unsafe {
                enc.setVertexBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 2);
            }
            for d in &prep.opaque {
                let (c, t, pt, ln) = self.encode_scene_draw(&enc, d, true)?;
                calls += c;
                triangles += t;
                points += pt;
                lines += ln;
            }
            enc.endEncoding();
        }
        passes += 1;

        // 2. Tile light culling on the opaque depth buffer.
        compute_dispatch(cb, &self.pipes.tile_cull, (frame.tiles_x, frame.tiles_y), (8, 8), |enc| unsafe {
            enc.setBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 0);
            enc.setBuffer_offset_atIndex(Some(&self.lights_buf), 0, 1);
            enc.setBuffer_offset_atIndex(Some(&self.grid_buf), 0, 2);
            enc.setTexture_atIndex(Some(&*p.depth), 0);
        })?;
        passes += 1;

        // 2b. Screen-space ambient occlusion and its bilateral blur.
        let ssao_on = frame.settings.ssao && frame.settings.post.ssao_intensity > 0.0;
        if ssao_on {
            let groups = (frame.width.div_ceil(8), frame.height.div_ceil(8));
            compute_dispatch(cb, &self.pipes.ssao, groups, (8, 8), |enc| unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 0);
                enc.setTexture_atIndex(Some(&*p.depth), 0);
                enc.setTexture_atIndex(Some(&*p.normal), 1);
                enc.setTexture_atIndex(Some(&*p.ao), 2);
            })?;
            compute_dispatch(cb, &self.pipes.ssao_blur, groups, (8, 8), |enc| unsafe {
                enc.setBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 0);
                enc.setTexture_atIndex(Some(&*p.depth), 0);
                enc.setTexture_atIndex(Some(&*p.ao), 1);
                enc.setTexture_atIndex(Some(&*p.ao_blur), 2);
            })?;
            passes += 2;
        }

        // 3. Deferred lighting into the lit scene buffer (or the scene buffer
        // itself when no reflection pass follows).
        let ssr_on = frame.settings.ssr && frame.settings.post.ssr_intensity > 0.0;
        let lit_tex = if ssr_on { &p.legacy_lit } else { &p.legacy_scene };
        fs_pass(cb, &self.pipes.legacy_lighting, lit_tex, MTLLoadAction::DontCare, |enc| {
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.grid_buf), 0, 1);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.mat_table_buf), 0, 4);
                enc.setFragmentTexture_atIndex(Some(&*p.albedo), 0);
                enc.setFragmentTexture_atIndex(Some(&*p.normal), 1);
                enc.setFragmentTexture_atIndex(Some(&*p.emissive), 2);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 3);
                enc.setFragmentTexture_atIndex(Some(&*p.legacy_spec), 4);
                enc.setFragmentTexture_atIndex(Some(&*p.legacy_aux), 5);
                enc.setFragmentTexture_atIndex(Some(&*prep.ll_tex), 6);
                let ao_tex = if ssao_on { &*p.ao_blur } else { &*self.white };
                enc.setFragmentTexture_atIndex(Some(ao_tex), 7);
                enc.setFragmentSamplerState_atIndex(Some(&*prep.ll_sampler), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            Ok(())
        })?;
        passes += 1;

        // 3b. Screen-space reflections from the lit scene into the scene buffer.
        if ssr_on {
            fs_pass(cb, &self.pipes.legacy_ssr, &p.legacy_scene, MTLLoadAction::DontCare, |enc| {
                unsafe {
                    enc.setFragmentBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 0);
                    enc.setFragmentBuffer_offset_atIndex(Some(&self.mat_table_buf), 0, 1);
                    enc.setFragmentTexture_atIndex(Some(&*p.depth), 0);
                    enc.setFragmentTexture_atIndex(Some(&*p.normal), 1);
                    enc.setFragmentTexture_atIndex(Some(&*p.emissive), 2);
                    enc.setFragmentTexture_atIndex(Some(&*p.legacy_spec), 3);
                    enc.setFragmentTexture_atIndex(Some(&*p.legacy_aux), 4);
                    enc.setFragmentTexture_atIndex(Some(&*p.legacy_lit), 5);
                    enc.setFragmentSamplerState_atIndex(Some(&*self.lin_clamp), 0);
                    enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
                }
                Ok(())
            })?;
            passes += 1;
        }

        // 4. Forward pass: transparents, sprites, points and lines over the lit scene.
        {
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let ca = rp.colorAttachments().objectAtIndexedSubscript(0);
                ca.setTexture(Some(&*p.legacy_scene));
                ca.setLoadAction(MTLLoadAction::Load);
                ca.setStoreAction(MTLStoreAction::Store);
                let da = rp.depthAttachment();
                da.setTexture(Some(&*p.depth));
                da.setLoadAction(MTLLoadAction::Load);
                da.setStoreAction(MTLStoreAction::Store);
            }
            let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("legacy forward encoder".into()))?;
            enc.setFrontFacingWinding(MTLWinding::CounterClockwise);
            unsafe {
                enc.setVertexBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 2);
                enc.setFragmentBuffer_offset_atIndex(Some(&self.lights_buf), 0, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.depth), 3);
                let lit_tex = if ssr_on { &*p.legacy_lit } else { &*self.white };
                enc.setFragmentTexture_atIndex(Some(lit_tex), 4);
                enc.setFragmentSamplerState_atIndex(Some(&self.lin_clamp), 3);
            }
            for d in &prep.forward {
                let Some(pipe) = &d.pipeline else {
                    continue;
                };
                enc.setRenderPipelineState(pipe);
                let (c, t, pt, ln) = self.encode_scene_draw(&enc, d, false)?;
                calls += c;
                triangles += t;
                points += pt;
                lines += ln;
            }
            enc.endEncoding();
        }
        passes += 1;

        // 5. Grade + CSS filter composite into the output texture.
        {
            let rp = MTLRenderPassDescriptor::new();
            unsafe {
                let ca = rp.colorAttachments().objectAtIndexedSubscript(0);
                ca.setTexture(Some(target));
                ca.setLoadAction(MTLLoadAction::DontCare);
                ca.setStoreAction(MTLStoreAction::Store);
            }
            let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("legacy composite encoder".into()))?;
            enc.setRenderPipelineState(composite_pipe);
            enc.setCullMode(MTLCullMode::None);
            unsafe {
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&prep.frame_u), FRAME_U_SIZE, 0);
                enc.setFragmentTexture_atIndex(Some(&*p.legacy_scene), 0);
                enc.setFragmentSamplerState_atIndex(Some(&self.lin_clamp), 0);
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3);
            }
            enc.endEncoding();
        }
        passes += 1;
        Ok((calls, triangles, points, lines, passes))
    }

    fn prepare_overlays(
        &mut self,
        overlays: &[OverlayOp<'_>],
        out_w: u32,
        _out_h: u32,
        scene_tex: &MTex,
        fmt_code: u8,
    ) -> Result<Vec<OverlayPrepared>, GfxError> {
        let mut ops = Vec::with_capacity(overlays.len());
        let full = [0.0f32, 0.0, 1.0, 1.0];
        for op in overlays {
            let mut p = OverlayP::default();
            let (kind, rect, texture, sampler) = match op {
                OverlayOp::Image { image, rect, opacity, blend, tile, offset, smooth } => {
                    let tex = self.overlay_texture(image)?;
                    let samp = if *smooth {
                        if tile[0] != 1.0 || tile[1] != 1.0 {
                            self.sampler_for(SamplerKey { addr: 1, mips: false, nearest: false, mip_nearest: false, aniso: 1 })?
                        } else {
                            self.lin_clamp.clone()
                        }
                    } else {
                        self.sampler_for(SamplerKey { addr: 0, mips: false, nearest: true, mip_nearest: false, aniso: 1 })?
                    };
                    p.a = [*opacity, *blend as u32 as f32, tile[0], tile[1]];
                    p.b = [offset[0], offset[1], 0.0, 0.0];
                    (1u8, *rect, Some(tex), Some(samp))
                }
                OverlayOp::Fill { color, blend } => {
                    p.a = *color;
                    p.b = [*blend as u32 as f32, 0.0, 0.0, 0.0];
                    (2u8, full, None, None)
                }
                OverlayOp::Radial { center, radius, stops, blend, opacity } => {
                    p.a = [center[0], center[1], radius[0], radius[1]];
                    p.b = [*blend as u32 as f32, stops.len().min(4) as f32, *opacity, 0.0];
                    let mut ts = [1.0f32; 4];
                    let mut cs = [[0.0f32; 4]; 4];
                    for (k, (t, c)) in stops.iter().take(4).enumerate() {
                        ts[k] = *t;
                        cs[k] = *c;
                    }
                    p.c = ts;
                    p.d = cs[0];
                    p.e = cs[1];
                    p.f = cs[2];
                    p.g = cs[3];
                    (3u8, full, None, None)
                }
                OverlayOp::Aberration { offset_px, opacity } => {
                    p.a = [*offset_px / out_w.max(1) as f32, *opacity, 0.0, 0.0];
                    (4u8, full, Some(scene_tex.clone()), Some(self.lin_clamp.clone()))
                }
            };
            let pipe = self.overlay_pipe(kind, fmt_code)?;
            ops.push(OverlayPrepared { pipe, rect, params: p, texture, sampler });
        }
        Ok(ops)
    }

    fn encode_overlay_pass(
        &self,
        cb: &ProtocolObject<dyn MTLCommandBuffer>,
        target: &ProtocolObject<dyn MTLTexture>,
        ops: &[OverlayPrepared],
    ) -> Result<(), GfxError> {
        if ops.is_empty() {
            return Ok(());
        }
        let rp = MTLRenderPassDescriptor::new();
        unsafe {
            let ca = rp.colorAttachments().objectAtIndexedSubscript(0);
            ca.setTexture(Some(target));
            ca.setLoadAction(MTLLoadAction::Load);
            ca.setStoreAction(MTLStoreAction::Store);
        }
        let enc = cb.renderCommandEncoderWithDescriptor(&rp).ok_or_else(|| GfxError::Backend("overlay encoder".into()))?;
        for op in ops {
            enc.setRenderPipelineState(&op.pipe);
            enc.setCullMode(MTLCullMode::None);
            unsafe {
                enc.setVertexBytes_length_atIndex(bytes_ptr(&op.rect), 16, 0);
                enc.setFragmentBytes_length_atIndex(bytes_ptr(&op.params), std::mem::size_of::<OverlayP>(), 0);
                if let (Some(tex), Some(samp)) = (&op.texture, &op.sampler) {
                    enc.setFragmentTexture_atIndex(Some(&**tex), 0);
                    enc.setFragmentSamplerState_atIndex(Some(&**samp), 0);
                }
                enc.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
            }
        }
        enc.endEncoding();
        Ok(())
    }

    pub(super) fn render_legacy_target(&mut self, frame: &RenderFrame<'_>, target: RenderTargetId) -> Result<FrameStats, GfxError> {
        let started = Instant::now();
        let target_tex =
            self.targets.get(&target).ok_or_else(|| GfxError::Target(format!("unknown render target {}", target.0)))?.texture.clone();
        let fmt_code = format_code(target_tex.pixelFormat())?;
        self.ensure_passes(frame.width, frame.height)?;
        let prep = self.prepare_legacy(frame)?;
        let composite = self.composite_pipe(fmt_code)?;
        self.flush_mips()?;
        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no command buffer".into()))?;
        let (calls, triangles, points, lines, passes) = self.encode_legacy_scene(&cb, frame, &prep, &target_tex, &composite)?;
        cb.commit();
        cb.waitUntilCompleted();
        cb_error(&cb)?;
        let gpu_ms = (cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0;
        Ok(FrameStats {
            frame_ms: started.elapsed().as_secs_f64() * 1000.0,
            gpu_ms,
            draw_calls: calls,
            triangles,
            points,
            lines,
            lights: frame.lights.local.len() as u32,
            shadow_maps: 0,
            particles: 0,
            passes,
            programs: self.program_count,
        })
    }

    pub(super) fn render_overlays_impl(
        &mut self,
        target: RenderTargetId,
        overlays: &[OverlayOp<'_>],
        width: u32,
        height: u32,
    ) -> Result<(), GfxError> {
        if overlays.is_empty() {
            return Ok(());
        }
        let target_tex =
            self.targets.get(&target).ok_or_else(|| GfxError::Target(format!("unknown render target {}", target.0)))?.texture.clone();
        let fmt_code = format_code(target_tex.pixelFormat())?;
        let scene_tex = self.passes.as_ref().ok_or_else(|| GfxError::Backend("pass textures missing".into()))?.legacy_scene.clone();
        let ops = self.prepare_overlays(overlays, width, height, &scene_tex, fmt_code)?;
        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no command buffer".into()))?;
        self.encode_overlay_pass(&cb, &target_tex, &ops)?;
        cb.commit();
        cb.waitUntilCompleted();
        cb_error(&cb)?;
        Ok(())
    }

    pub(super) unsafe fn render_native_impl(
        &mut self,
        frame: &RenderFrame<'_>,
        overlays: &[OverlayOp<'_>],
        native: NativeTexture,
    ) -> Result<FrameStats, GfxError> {
        let started = Instant::now();
        let external: &ProtocolObject<dyn MTLTexture> = unsafe { *(native.0 as *const &ProtocolObject<dyn MTLTexture>) };
        let fmt_code = format_code(external.pixelFormat())?;
        let out_w = external.width() as u32;
        let out_h = external.height() as u32;
        self.ensure_passes(frame.width, frame.height)?;
        let prep = self.prepare_legacy(frame)?;
        let composite = self.composite_pipe(fmt_code)?;
        let scene_tex = self.passes.as_ref().ok_or_else(|| GfxError::Backend("pass textures missing".into()))?.legacy_scene.clone();
        let overlay_ops =
            if overlays.is_empty() { Vec::new() } else { self.prepare_overlays(overlays, out_w, out_h, &scene_tex, fmt_code)? };
        self.flush_mips()?;
        let cb = self.queue.commandBuffer().ok_or_else(|| GfxError::Backend("no command buffer".into()))?;
        let (calls, triangles, points, lines, passes) = self.encode_legacy_scene(&cb, frame, &prep, external, &composite)?;
        let mut passes = passes;
        if !overlay_ops.is_empty() {
            self.encode_overlay_pass(&cb, external, &overlay_ops)?;
            passes += 1;
        }
        cb.commit();
        cb.waitUntilCompleted();
        cb_error(&cb)?;
        let gpu_ms = (cb.GPUEndTime() - cb.GPUStartTime()) * 1000.0;
        Ok(FrameStats {
            frame_ms: started.elapsed().as_secs_f64() * 1000.0,
            gpu_ms,
            draw_calls: calls,
            triangles,
            points,
            lines,
            lights: frame.lights.local.len() as u32,
            shadow_maps: 0,
            particles: 0,
            passes,
            programs: self.program_count,
        })
    }
}

fn upload_overlay(tex: &MTex, w: u32, h: u32, data: &[u8]) -> Result<(), GfxError> {
    let needed = (w as usize) * (h as usize) * 4;
    let padded;
    let ptr = if data.len() >= needed {
        data.as_ptr()
    } else {
        let mut v = vec![0u8; needed];
        v[..data.len()].copy_from_slice(data);
        padded = v;
        padded.as_ptr()
    };
    unsafe {
        tex.replaceRegion_mipmapLevel_withBytes_bytesPerRow(
            MTLRegion { origin: MTLOrigin { x: 0, y: 0, z: 0 }, size: MTLSize { width: w as usize, height: h as usize, depth: 1 } },
            0,
            NonNull::new(ptr as *mut c_void).ok_or_else(|| GfxError::Backend("overlay upload pointer".into()))?,
            (w as usize) * 4,
        );
    }
    Ok(())
}
