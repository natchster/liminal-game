//! The rooms' photographs: their surfaces by grime (`ROOM_SURFACES`, four
//! JPEGs a kind, `room_tex`), the Lobby's carpet and acoustic ceiling tiles
//! (`carpet_tex`, `ceiling_tex`: grime 0..3 and moss), and the woodchip paper
//! under the painted wallpapers (`with_wallpaper_paper`). Built by
//! `assets/src/textures/build.py` from CC0 photographs (`crates/game/assets/manifest/`).
use super::*;

macro_rules! room4 {
    ($stem:literal) => {
        [
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_0.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_1.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_2.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_3.jpg")),
        ]
    };
}

/// The rooms' remade surfaces (`visuals::surfaces`): (kind, the four
/// grime 0..3 files), each 1024 px square (brick 1024 x 512) and built from a
/// photograph with the procedural work of its kind
pub static ROOM_SURFACES: [(&str, [&[u8]; 4]); 10] = [
    ("wall_drywall", room4!("wall_drywall")),
    ("wall_paint", room4!("wall_paint")),
    ("wall_concrete", room4!("wall_concrete")),
    ("wall_brick", room4!("wall_brick")),
    ("wall_tile", room4!("wall_tile")),
    ("floor_concrete", room4!("floor_concrete")),
    ("floor_office", room4!("floor_office")),
    ("floor_tile", room4!("floor_tile")),
    ("ceil_slab", room4!("ceil_slab")),
    ("ceil_plaster", room4!("ceil_plaster")),
];

/// The rooms' surface `kind` at grime `g` (None if there is no such
/// surface); decoded once when `Surfaces` first asks for it
pub fn room_tex(kind: &str, g: i32) -> Option<Tex> {
    let (_, files) = ROOM_SURFACES.iter().find(|s| s.0 == kind)?;
    let g = g.clamp(0, 3);
    Some(surface_tex(files[g as usize], &format!("{kind}_{g}.jpg")))
}

macro_rules! five {
    ($stem:literal) => {
        [
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_0.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_1.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_2.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_3.jpg")),
            include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $stem, "_4.jpg")),
        ]
    };
}

/// The lobby carpet (`make_carpet`), 1024 px, one 4 m repeat: grime 0..3 and
/// 4 = moss
static CARPET: [&[u8]; 5] = five!("carpet");

/// The acoustic ceiling tiles (`make_ceiling_variants`), 1024 px, one 4 m
/// repeat (6 × 6 tiles on their T-bar grid): grime 0..3 and 4 = moss
static CEILING: [&[u8]; 5] = five!("ceiling");

/// The woodchip paper under the rooms' wallpapers (`make_wallpaper`): a
/// neutral grey tile (mean ½), laid over the paint with overlay
static WALLPAPER_PAPER: &[u8] = texture!("wallpaper.jpg");

/// The lobby carpet at grime `g` (0..3, 4 = moss), repeating (`CARPET`)
pub fn carpet_tex(g: i32) -> Tex {
    let g = g.clamp(0, 4) as usize;
    surface_tex(CARPET[g], &format!("carpet_{g}.jpg"))
}

/// The acoustic ceiling tiles at grime `g` (0..3, 4 = moss), repeating
/// (`CEILING`): the tiles' faces, T-bar grid and grime are in the image
pub fn ceiling_tex(g: i32) -> Tex {
    let g = g.clamp(0, 4) as usize;
    surface_tex(CEILING[g], &format!("ceiling_{g}.jpg"))
}

/// The wallpaper paper substrate, decoded once: `f` paints it over a
/// wallpaper's base (`make_wallpaper`, `make_moss_wallpaper`)
pub fn with_wallpaper_paper<R>(f: impl FnOnce(&Canvas) -> R) -> R {
    thread_local! {
        static PAPER: std::cell::RefCell<Option<Canvas>> = const { std::cell::RefCell::new(None) };
    }
    PAPER.with(|p| {
        let mut p = p.borrow_mut();
        let paper = p.get_or_insert_with(|| Canvas::from_jpeg(WALLPAPER_PAPER).expect("assets/textures/wallpaper.jpg does not decode"));
        f(paper)
    })
}
