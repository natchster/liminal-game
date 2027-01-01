//! The engine's platform-neutral graphics layer.
//!
//! `engine::gfx` describes a frame in plain CPU types — meshes, physically based
//! materials, lights, camera, particle fields and post settings — and prepares it
//! into a `RenderFrame`. It contains no Metal, winit or CoreGraphics code. The
//! platform-specific half lives behind `gfx::backend::Backend`:
//!
//! * `gfx::metal` is the macOS implementation (direct Metal, shaders in
//!   `gfx/metal/shaders/`). It is the only file tree in `gfx` that may import
//!   `objc2-metal`; `tests/gfx_backend_boundary.rs` holds that line.
//! * a future Vulkan/wgpu/D3D12 backend implements `Backend` and is selected in
//!   `default_backend()` without touching `scene.rs`, `frame.rs`, the game or the
//!   demo app.
//!
//! `engine::render` is a compatibility facade over this layer that translates the
//! game's scene graph into `gfx` scenes; the standalone engine demo uses this
//! layer directly.

pub mod backend;
pub mod frame;
pub mod overlay;
pub mod scene;

#[cfg(target_os = "macos")]
pub mod metal;

pub use backend::{Backend, GfxError, ImageRgba, NativeTexture, RenderTargetId};
pub use frame::{
    BatchItem, Camera, CameraFrame, DrawItem, Environment, FrameSettings, FrameStats, FrameStyle, GpuLight, GpuSun, LightFrame,
    LightMapSettings, MAX_LIGHTS_PER_TILE, MAX_LOCAL_LIGHTS, MAX_SHADOWS, MAX_SUNS, PostSettings, RenderFrame, ShadowFrame, TILE_SIZE,
    TILE_STRIDE, ToneCurve,
};
pub use overlay::{OBlend, OverlayImage, OverlayOp};
pub use scene::{
    ArchDetail, BlendMode, CullMode, Instance, InstanceBatch, InstanceBatchData, Light, LightKind, Material, MaterialPatch, Mesh,
    MeshVertex, ParticleEffect, ParticleSystem, Primitive, Scene, ShadingModel, Texture, TextureAddress, TextureFormat, WaterSettings,
    srgb8,
};

use std::collections::HashMap;

/// The boundary test in `crates/engine/tests/gfx_backend_boundary.rs` enforces
/// the separation mechanically.
pub const BACKEND_BOUNDARY: &str = "gfx::backend::Backend separates platform-neutral scene/frame code from gfx::metal";

/// Front-end renderer: owns offscreen targets and prepares frames for whichever
/// backend was compiled in (or injected with `with_backend`).
pub struct Renderer {
    backend: Box<dyn Backend>,
    next_target: u32,
    sizes: HashMap<RenderTargetId, (u32, u32)>,
}

#[cfg(target_os = "macos")]
fn default_backend() -> Result<Box<dyn Backend>, GfxError> {
    Ok(Box::new(metal::MetalBackend::new()?))
}

#[cfg(not(target_os = "macos"))]
fn default_backend() -> Result<Box<dyn Backend>, GfxError> {
    Err(GfxError::NoBackend("no gfx backend is compiled for this platform yet; implement gfx::backend::Backend".into()))
}

impl Renderer {
    /// Create the renderer with the default backend for this platform.
    pub fn new() -> Result<Renderer, GfxError> {
        Ok(Renderer::with_backend(default_backend()?))
    }

    /// Wrap a backend explicitly (tests, tools, other platforms).
    pub fn with_backend(backend: Box<dyn Backend>) -> Renderer {
        Renderer { backend, next_target: 1, sizes: HashMap::new() }
    }

    pub fn backend_name(&self) -> &'static str {
        self.backend.name()
    }

    /// Allocate an offscreen RGBA8 target.
    pub fn create_target(&mut self, width: u32, height: u32) -> Result<RenderTargetId, GfxError> {
        if width == 0 || height == 0 || width > 16384 || height > 16384 {
            return Err(GfxError::Target(format!("invalid target size {width}x{height}")));
        }
        let id = RenderTargetId(self.next_target);
        self.next_target += 1;
        self.backend.create_target(id, width, height)?;
        self.sizes.insert(id, (width, height));
        Ok(id)
    }

    pub fn target_size(&self, target: RenderTargetId) -> Option<(u32, u32)> {
        self.sizes.get(&target).copied()
    }

    /// Prepare `scene` for `camera` and draw it into `target`.
    pub fn render(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        settings: &FrameSettings,
        target: RenderTargetId,
    ) -> Result<FrameStats, GfxError> {
        let (w, h) = self.sizes.get(&target).copied().ok_or_else(|| GfxError::Target(format!("unknown target {}", target.0)))?;
        let frame = scene.prepare(camera, settings, w, h);
        self.backend.render(&frame, target)
    }

    /// Prepare `scene` and draw it into `target`, then composite `overlays` over it.
    pub fn render_with_overlays(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        settings: &FrameSettings,
        overlays: &[OverlayOp<'_>],
        target: RenderTargetId,
    ) -> Result<FrameStats, GfxError> {
        let (w, h) = self.sizes.get(&target).copied().ok_or_else(|| GfxError::Target(format!("unknown target {}", target.0)))?;
        let frame = scene.prepare(camera, settings, w, h);
        let stats = self.backend.render(&frame, target)?;
        if !overlays.is_empty() {
            self.backend.render_overlays(target, overlays, w, h)?;
        }
        Ok(stats)
    }

    /// Prepare `scene` at the frame's own resolution and render it (with
    /// `overlays`) directly into a caller-owned platform texture (`native`).
    ///
    /// # Safety
    /// `native` must refer to a live backend texture on this thread.
    pub unsafe fn render_to_native(
        &mut self,
        scene: &Scene,
        camera: &Camera,
        settings: &FrameSettings,
        overlays: &[OverlayOp<'_>],
        width: u32,
        height: u32,
        native: NativeTexture,
    ) -> Result<FrameStats, GfxError> {
        if width == 0 || height == 0 || width > 16384 || height > 16384 {
            return Err(GfxError::Target(format!("invalid frame size {width}x{height}")));
        }
        let frame = scene.prepare(camera, settings, width, height);
        unsafe { self.backend.render_native(&frame, overlays, native) }
    }

    /// Drop cached GPU copies of resources whose CPU objects are gone.
    pub fn retain_resources(
        &mut self,
        meshes: &std::collections::HashSet<u64>,
        textures: &std::collections::HashSet<u64>,
        instances: &std::collections::HashSet<u64>,
    ) {
        self.backend.retain_resources(meshes, textures, instances);
    }

    /// Read a finished target back as sRGB RGBA8, rows top-down.
    pub fn read_target(&self, target: RenderTargetId) -> Result<ImageRgba, GfxError> {
        if !self.sizes.contains_key(&target) {
            return Err(GfxError::Target(format!("unknown target {}", target.0)));
        }
        self.backend.read_target(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeBackend;
    impl Backend for FakeBackend {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn create_target(&mut self, _id: RenderTargetId, _width: u32, _height: u32) -> Result<(), GfxError> {
            Ok(())
        }
        fn render(&mut self, frame: &RenderFrame<'_>, _target: RenderTargetId) -> Result<FrameStats, GfxError> {
            Ok(FrameStats { draw_calls: frame.items.len() as u32, ..FrameStats::default() })
        }
        fn read_target(&self, _target: RenderTargetId) -> Result<ImageRgba, GfxError> {
            Ok(ImageRgba { width: 1, height: 1, data: vec![0, 0, 0, 255] })
        }
    }

    #[test]
    fn front_end_checks_targets_and_prepares_frames_for_any_backend() {
        let mut r = Renderer::with_backend(Box::new(FakeBackend));
        assert_eq!(r.backend_name(), "fake");
        assert!(matches!(r.create_target(0, 10), Err(GfxError::Target(_))));
        let t = r.create_target(32, 24).expect("target");
        assert_eq!(r.target_size(t), Some((32, 24)));
        let scene = Scene::new();
        let cam = Camera::look_at(crate::math::Vec3::new(0.0, 0.0, 3.0), crate::math::Vec3::ZERO, 60.0, 0.1, 50.0);
        let stats = r.render(&scene, &cam, &FrameSettings::default(), t).expect("render");
        assert_eq!(stats.draw_calls, 0);
        assert_eq!(r.read_target(t).expect("read").width, 1);
        assert!(r.read_target(RenderTargetId(99)).is_err());
    }
}
