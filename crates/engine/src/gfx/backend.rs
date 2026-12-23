//! The contract between the platform-neutral renderer and a GPU backend.
//!
//! Nothing in this file names Metal, wgpu, Vulkan or any window system: a backend
//! implements `Backend`, consumes a prepared `RenderFrame` and returns pixels.

use super::frame::{FrameStats, RenderFrame};
use std::fmt;

/// A renderer-owned offscreen target (a window drawable will use the same handle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RenderTargetId(pub u32);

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

    /// Copy a finished target back as RGBA8, rows top-down.
    fn read_target(&self, target: RenderTargetId) -> Result<ImageRgba, GfxError>;
}
