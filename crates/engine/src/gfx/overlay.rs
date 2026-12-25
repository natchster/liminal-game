//! Screen-space overlay layers composited after the 3D view.
//!
//! These are the game's HUD canvases, fills, radial gradients and chromatic
//! aberration layers. Nothing here names a platform: a backend uploads the
//! premultiplied images, applies the CSS-style blend modes and draws them over
//! the finished frame.

/// How an overlay layer combines with what is under it (CSS mix-blend-mode).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OBlend {
    Normal = 0,
    Multiply = 1,
    Screen = 2,
    Add = 3,
    Overlay = 4,
    SoftLight = 5,
    ColorDodge = 6,
    Darken = 7,
    Lighten = 8,
}

/// A premultiplied RGBA image to composite (the HUD canvas).
pub struct OverlayImage<'a> {
    pub id: u64,
    pub version: u64,
    pub width: u32,
    pub height: u32,
    pub premul_rgba: &'a [u8],
}

/// One overlay layer, drawn in order over the 3D view. Rects are in 0..1
/// screen units (y down). Colours are straight alpha, sRGB.
pub enum OverlayOp<'a> {
    Image {
        image: OverlayImage<'a>,
        rect: [f32; 4],
        opacity: f32,
        blend: OBlend,
        tile: [f32; 2],
        offset: [f32; 2],
        smooth: bool,
    },
    Fill {
        color: [f32; 4],
        blend: OBlend,
    },
    /// CSS radial-gradient: `center` in 0..1, `radius` (rx, ry) in 0..1 of the
    /// width / height, up to 4 stops (t, rgba).
    Radial {
        center: [f32; 2],
        radius: [f32; 2],
        stops: Vec<(f32, [f32; 4])>,
        blend: OBlend,
        opacity: f32,
    },
    /// The scene shifted per channel (chromatic aberration), px offsets.
    Aberration {
        offset_px: f32,
        opacity: f32,
    },
}
