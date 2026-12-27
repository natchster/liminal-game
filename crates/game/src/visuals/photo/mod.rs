//! `visuals::photo`: the game's photographed surfaces, a family a module
//! under this folder (`building`, `rooms`, `shared`, `pool`, `doors`, `blast`,
//! `barricade`, `plant`), each holding its JPEGs (`texture!`), what decodes
//! them and the words on them; `pub use` below keeps every surface where its
//! callers found it (`photo::door_veneer_tex`, …). A new surface is a line in
//! its family's module, never in a hub (`docs/plan/CONCURRENCY.md`, C6).
//!
//! The JPEGs in `crates/game/assets/textures/` are built by
//! `assets/src/textures/build.py` from the CC0 photographs it lists (their
//! sources and licence are in `crates/game/assets/manifest/`). Each is
//! seamless both ways and graded to the canvas surface it replaced. A
//! surface is decoded once, when a floor first asks for it, and takes no
//! random draw (the native stream is left as it is).
//!
//! grime: 0 clean · 1 aged · 2 dirty · 3 ruined: for the Building's
//! photographs one texture for every level, the material tinted darker
//! (`grime_tint`), so a kind is decoded and uploaded once; the rooms' carry
//! their grime in the image, a file a level.

use engine::math::srgb_to_linear;
use engine::prelude::*;

mod barricade;
mod blast;
mod building;
mod doors;
mod plant;
mod pool;
mod rooms;
mod shared;

pub use barricade::*;
pub use blast::*;
pub use building::*;
pub use doors::*;
pub use plant::*;
pub use pool::*;
pub use rooms::*;
pub use shared::*;

macro_rules! texture {
    ($f:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $f))
    };
}

/// A repeating sRGB surface JPEG decoded to a texture, anisotropic (walls and
/// floors are mostly seen at a slant)
fn surface_tex(bytes: &'static [u8], name: &str) -> Tex {
    let canvas = Canvas::from_jpeg(bytes).unwrap_or_else(|| panic!("assets/textures/{name} does not decode"));
    let t = Tex::from_image(canvas.to_image());
    {
        let mut tt = t.t();
        tt.color_space = ColorSpace::Srgb;
        tt.wrap_s = Wrap::Repeat;
        tt.wrap_t = Wrap::Repeat;
        tt.anisotropy = 8;
    }
    t
}

/// A shared material's image: sRGB, anisotropy 4, repeating or clamped
/// to match the canvas it replaced
fn shared_tex(bytes: &'static [u8], name: &str, repeat: bool) -> Tex {
    let canvas = Canvas::from_jpeg(bytes).unwrap_or_else(|| panic!("assets/textures/{name} does not decode"));
    let t = Tex::from_image(canvas.to_image());
    {
        let mut tt = t.t();
        tt.color_space = ColorSpace::Srgb;
        if repeat {
            tt.wrap_s = Wrap::Repeat;
            tt.wrap_t = Wrap::Repeat;
        }
        tt.anisotropy = 4;
    }
    t
}

/// A shared material's photograph, in one line: its bytes (`texture!`) and
/// `fn <name>_tex()` decoding them once, repeating or clamped to match the
/// canvas it replaced (`shared_tex`). A new surface is a line in its family.
macro_rules! surface {
    ($bytes:ident, $tex:ident, $file:literal, repeating) => {
        surface!($bytes, $tex, $file, true);
    };
    ($bytes:ident, $tex:ident, $file:literal, clamped) => {
        surface!($bytes, $tex, $file, false);
    };
    ($bytes:ident, $tex:ident, $file:literal, $repeat:expr) => {
        static $bytes: &[u8] = $crate::visuals::photo::texture!($file);
        pub fn $tex() -> Tex {
            $crate::visuals::photo::shared_tex($bytes, $file, $repeat)
        }
    };
}

/// The families' macros (`use super::*` finds them)
pub(crate) use surface;
pub(crate) use texture;
