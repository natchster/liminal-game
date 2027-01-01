//! The contract between the platform-neutral renderer and a GPU backend.
//!
//! Nothing in this file names Metal, wgpu, Vulkan or any window system: a backend
//! implements `Backend`, consumes a prepared `RenderFrame` and returns pixels.

use super::frame::{FrameStats, RenderFrame};
use super::overlay::OverlayOp;
use std::collections::HashSet;
use std::fmt;

/// A renderer-owned offscreen target (a window drawable will use the same handle).
use crate::dmath::DMath;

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

impl ImageRgba {
    /// A still's fixed-pattern supersample: each `factor` x `factor` block of
    /// pixels averaged in linear light and encoded back — the anti-aliasing of
    /// a photograph's exposure, deterministic (no jitter, no history), for the
    /// headless stills and goldens. `factor` 1 returns a copy.
    pub fn box_downsample(&self, factor: u32) -> ImageRgba {
        let f = factor.max(1);
        if f == 1 || !self.width.is_multiple_of(f) || !self.height.is_multiple_of(f) {
            return self.clone();
        }
        let (w, h) = (self.width / f, self.height / f);
        let mut out = vec![0u8; (w * h * 4) as usize];
        let to_lin = |c: u8| -> f32 {
            let x = c as f32 / 255.0;
            if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).dpowf(2.4) }
        };
        let to_srgb = |x: f32| -> u8 {
            let x = x.clamp(0.0, 1.0);
            let y = if x <= 0.0031308 { x * 12.92 } else { 1.055 * x.dpowf(1.0 / 2.4) - 0.055 };
            (y * 255.0 + 0.5) as u8
        };
        let n = (f * f) as f32;
        let sw = self.width as usize;
        for y in 0..h {
            for x in 0..w {
                let mut acc = [0.0f32; 3];
                for dy in 0..f {
                    for dx in 0..f {
                        let i = (((y * f + dy) as usize) * sw + (x * f + dx) as usize) * 4;
                        for c in 0..3 {
                            acc[c] += to_lin(self.data[i + c]);
                        }
                    }
                }
                let o = ((y * w + x) * 4) as usize;
                for c in 0..3 {
                    out[o + c] = to_srgb(acc[c] / n);
                }
                out[o + 3] = 255;
            }
        }
        ImageRgba { width: w, height: h, data: out }
    }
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

#[cfg(test)]
mod tests {
    use super::ImageRgba;

    #[test]
    fn a_box_downsample_averages_in_linear_light_and_is_deterministic() {
        // 2x2: one white, three black -> linear mean 0.25 -> sRGB 137; a black
        // pixel average stays black
        let img = ImageRgba { width: 2, height: 2, data: vec![255, 255, 255, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255] };
        let d = img.box_downsample(2);
        assert_eq!((d.width, d.height), (1, 1));
        assert_eq!(&d.data[..3], &[137, 137, 137]);
        assert_eq!(d.data[3], 255);
        assert_eq!(d, img.box_downsample(2));
        // factor 1 is the identity
        assert_eq!(img.box_downsample(1), img);
        // an image that does not divide keeps its size
        let odd = ImageRgba { width: 3, height: 1, data: vec![1, 2, 3, 255, 4, 5, 6, 255, 7, 8, 9, 255] };
        assert_eq!(odd.box_downsample(2), odd);
    }
}
