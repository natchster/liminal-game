//! The contract between the platform-neutral renderer and a GPU backend.
//!
//! Nothing in this file names Metal, wgpu, Vulkan or any window system: a backend
//! implements `Backend`, consumes a prepared `RenderFrame` and returns pixels.

use super::frame::{FrameStats, RenderFrame};
use super::overlay::OverlayOp;
use std::collections::HashSet;
use std::fmt;

/// A renderer-owned offscreen target (a window drawable will use the same handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderTargetId(pub u32);

/// An opaque handle to a platform texture (a window drawable) the caller owns
/// and lends to the backend for the duration of one synchronous render. The
/// neutral layer never dereferences it.
#[derive(Clone, Copy, Debug)]
pub struct NativeTexture(pub *mut std::ffi::c_void);

// Safety: the pointer is only handed back to the backend it came from, on the
// same thread, while the caller keeps the texture alive (the render is synchronous).
unsafe impl Send for NativeTexture {}
unsafe impl Sync for NativeTexture {}

/// Tightly packed RGBA8 pixels, rows top-down, sRGB-encoded and opaque alpha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRgba {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// Everything a backend call can fail with; messages are meant for logs and tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GfxError {
    NoBackend(String),
    Device(String),
    Target(String),
    Shader(String),
    Pipeline(String),
    Backend(String),
}

impl fmt::Display for GfxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GfxError::NoBackend(m) => write!(f, "no graphics backend: {m}"),
            GfxError::Device(m) => write!(f, "graphics device: {m}"),
            GfxError::Target(m) => write!(f, "render target: {m}"),
            GfxError::Shader(m) => write!(f, "shader: {m}"),
            GfxError::Pipeline(m) => write!(f, "pipeline: {m}"),
            GfxError::Backend(m) => write!(f, "backend: {m}"),
        }
    }
}

impl std::error::Error for GfxError {}

/// A rendering backend. The renderer front-end owns targets and calls these
/// methods; a backend owns devices, pipelines, caches and GPU resources.
pub trait Backend {
    /// Short backend name for logs (`"metal"`, `"wgpu"`, ...).
    fn name(&self) -> &'static str;

    /// Create the offscreen target `id` with the given pixel size.
    fn create_target(&mut self, id: RenderTargetId, width: u32, height: u32) -> Result<(), GfxError>;

    /// Render `frame` into `target` and wait until the pixels are ready.
    fn render(&mut self, frame: &RenderFrame<'_>, target: RenderTargetId) -> Result<FrameStats, GfxError>;

    /// Composite `overlays` over a target already holding a rendered frame.
    fn render_overlays(&mut self, _target: RenderTargetId, _overlays: &[OverlayOp<'_>], _width: u32, _height: u32) -> Result<(), GfxError> {
        Ok(())
    }

    /// Render `frame` and its overlays directly into a caller-owned texture
    /// (`native`) rather than an arena target. The backend may render internally
    /// at the frame's size and present to the texture at its own size.
    ///
    /// # Safety
    /// `native` must point to a live backend texture object on this thread for
    /// the duration of the call.
    unsafe fn render_native(
        &mut self,
        _frame: &RenderFrame<'_>,
        _overlays: &[OverlayOp<'_>],
        _native: NativeTexture,
    ) -> Result<FrameStats, GfxError> {
        Err(GfxError::NoBackend("this backend cannot render to a native texture".into()))
    }

    /// Copy a finished target back as RGBA8, rows top-down.
    fn read_target(&self, target: RenderTargetId) -> Result<ImageRgba, GfxError>;

    /// Drop cached GPU copies of meshes, textures and instance buffers not in
    /// the given live id sets (the caller owns the CPU resources).
    fn retain_resources(&mut self, _meshes: &HashSet<u64>, _textures: &HashSet<u64>, _instances: &HashSet<u64>) {}
}
