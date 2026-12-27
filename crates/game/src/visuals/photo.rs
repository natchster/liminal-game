//! `visuals::photo` — the Building's surfaces, made from photographs of
//! Soviet-era places: its panel facade, poured and formwork concrete, the yard concrete of
//! its decks, the granite of its Stair Halls (walls and floor), the factory
//! slab and ribbed ceiling of its Works, and what is behind its windows'
//! glass; the photographed details laid over the rooms' surfaces
//! (`arch_detail`: woodchip paper, carpet, plaster, concrete).
//!
//! The rooms' own surfaces (drywall, paint, concrete, brick, tile, concrete
//! and carpet floors, tile floors, slab and plaster ceilings:
//! `ROOM_SURFACES`, loaded by `visuals::surfaces`) are the same kind of
//! JPEG, each a CC0 photograph with the procedural work of its kind over it
//! in linear light, one file for every grime level 0..3 (so their grime is in
//! the image, not a tint).
//!
//! The lobby carpet and the acoustic ceiling tiles are prebuilt the same way
//! (`CARPET`, `CEILING`: 1024 px, one 4 m repeat, grime 0..3 and 4 = moss),
//! decoded by `make_carpet` and `make_ceiling_variants`; the rooms'
//! wallpapers keep their painted canvases over a photographed woodchip paper
//! substrate (`WALLPAPER_PAPER`, `with_wallpaper_paper`).
//!
//! The props' and facilities' shared materials — painted steel, work wood,
//! murky tank water, corrugated kraft board — are prebuilt the same way
//! (`PAINTED_STEEL`, `WORK_WOOD`, `MURKY_WATER`, `CORRUGATED_KRAFT`: 512 px,
//! decoded once by `textures::painted_steel`, `textures::work_wood`,
//! `textures::murky_water`, `textures::corrugated_kraft`); the pool room's
//! tiled bottom, walls and curb are photographs laid on the old canvases'
//! grids (`POOL_BOTTOM`, `POOL_WALL`, `POOL_CURB`, decoded per pool room by
//! `pool_bottom_tex`, `pool_wall_tex`, `pool_curb_tex`); the doors'
//! painted surfaces — the exit door's red oak, the frame, the steel doors'
//! enamel, the shelter door, hairline stainless, the lift panel, the
//! interior door, the exit sign's thermoplastic and the closer's sprayed
//! aluminium — are photographs under their canvases' wear (`DOOR_*`, decoded
//! once a thread by `core_props::doors`); the blast doors' five surfaces —
//! the leaf's painted field, the frame's coat, the bare steel, the seal's
//! rubber and the rusted block — are the same kind of JPEG with their old
//! canvases' wear over the photographs (`BLAST_*`, decoded once a thread by
//! `core_props::blast_door`), and the barricades' five surfaces — the 1x6
//! board, the pallet's pine, the mattress' ticking, the sheathing plywood and
//! the 2x4 stud — under their old canvases' marks laid over the photographs
//! (`BARRICADE_*`, decoded once a thread by `core_props::barricade`); and
//! the facility's runs — a plant's galvanised duct face in the halls and
//! its cable tray's expanded-metal floor (a photograph under an engine-drawn
//! diamond lattice and dust, `PLANT_MESH`) and the Electrical Station's grey
//! enamel boxes — under the old canvases' marks (`PLANT_*`,
//! `STATION_ENAMEL_*`, decoded once a thread by `world::plant_runs` and
//! `world::station_runs`).
//!
//! The JPEGs in `crates/game/assets/textures/` are built by
//! `assets/src/textures/build.py` from the CC0 photographs it lists (their
//! sources and licence are in `crates/game/assets/MANIFEST.json`). Each is
//! seamless both ways and graded to the canvas surface it replaced. A
//! surface is decoded once, when a floor first asks for it, and takes no
//! random draw (the native stream is left as it is).
//!
//! grime: 0 clean · 1 aged · 2 dirty · 3 ruined: for the Building's
//! photographs one texture for every level, the material tinted darker
//! (`grime_tint`), so a kind is decoded and uploaded once. Behind the
//! Well's windows are photographed windows' panes (`interior_tex`).

use engine::math::srgb_to_linear;
use engine::prelude::*;

macro_rules! texture {
    ($f:literal) => {
        include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/", $f))
    };
}

/// The photographed surfaces: (kind, file, metres a repeat `[u, v]`).
pub static PHOTO_SURFACES: [(&str, &[u8], [f64; 2]); 13] = [
    // the Well's facade: twelve panels a tile wide and a storey high, their
    // windows taken out (the game cuts each opening and stands a window in it)
    ("panel", texture!("panel.jpg"), [16.0, 9.0]),
    // the Stair Halls: rock-faced granite in courses of 0.75 m
    ("ashlar", texture!("ashlar.jpg"), [8.0, 6.0]),
    // the Well's parapets and cells: whitewashed poured concrete
    ("poured", texture!("poured.jpg"), [4.0, 4.0]),
    // the Works' walls, housings and cells: concrete cast against steel forms
    ("formwork", texture!("formwork.jpg"), [4.0, 4.0]),
    // the Well's decks
    ("deck", texture!("deck.jpg"), [8.0, 8.0]),
    // the Stair Halls' floors: granite slabs a metre by half a metre
    ("stone", texture!("stone.jpg"), [4.0, 4.0]),
    // the Works' floors: a factory slab, saw-cut every 4 m
    ("factory", texture!("factory.jpg"), [8.0, 8.0]),
    // the Works' ceiling: ribbed precast slabs
    ("ribbed", texture!("ribbed.jpg"), [4.0, 1.6]),
    // the Utility Halls' lining: concrete sprayed on (`docs/plan/FACILITY.md` F5)
    ("shotcrete", texture!("shotcrete.jpg"), [2.0, 2.0]),
    // a vault's liner plate (FACILITY F8): along its gallery, round its arch
    ("liner", texture!("liner.jpg"), [0.912, 1.824]),
    // the Habitable Zone's walls and columns: concrete painted two-tone, its
    // band once at the floor (8 m: no hall is taller; F6)
    ("twotone", texture!("twotone.jpg"), [4.0, 8.0]),
    // the Electrical Station's old brick, salt risen from its foot to a tide
    // line (4.5 m: no Station wall is taller; F11 (4))
    ("station_brick", texture!("station_brick.jpg"), [6.0, 4.5]),
    // the Building's painted steel: paint worn to pinpoint rust (2 m a
    // repeat; X16, `MILESTONES.md` 16) — the Works' rails, posts, pipes and
    // flanges, the lamp posts
    ("steel", texture!("steel.jpg"), [2.0, 2.0]),
];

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

/// The shared painted-steel enamel (`textures::painted_steel`), 512 px,
/// clamped: a CC0 photograph (ambientCG Metal016) with the coat's wear over it
static PAINTED_STEEL: &[u8] = texture!("painted_steel.jpg");
/// The shared work wood (`textures::work_wood`), 512 px, clamped: a CC0
/// photograph (ambientCG Wood051) with the grain and wear over it
static WORK_WOOD: &[u8] = texture!("work_wood.jpg");
/// The shared murky tank water (`textures::murky_water`), 512 px, repeating:
/// a CC0 photograph (Commons Wasser1) quilted and graded with its ripples
static MURKY_WATER: &[u8] = texture!("murky_water.jpg");
/// The pool room's tiled bottom (`core_props::tail::tail_pool_room`), 512 px,
/// repeating: a CC0 photograph of glazed aqua pool tiles (ambientCG
/// Tiles132B) laid 4 x 4 a repeat in a dark grout bed, the "3 FT" depth mark
/// stencilled on the shallow-end tile
static POOL_BOTTOM: &[u8] = texture!("pool_bottom.jpg");
/// The pool room's side walls, 256 px, repeating: the same photograph's
/// faces in a dark grout bed, limescale clouding some
static POOL_WALL: &[u8] = texture!("pool_wall.jpg");
/// The pool's perimeter curb, 128 px, repeating: the rooms' glazed tile
/// photograph (ambientCG Tiles141) in a warm grout bed, puddle-wet stains on
/// some tiles
static POOL_CURB: &[u8] = texture!("pool_curb.jpg");
/// The shared corrugated kraft board of the cardboard boxes
/// (`textures::corrugated_kraft`), 512 px, clamped: a CC0 photograph
/// (ambientCG Cardboard004) under the flute's ribs, the ghost of torn tape's
/// glue, scuffs and the foot's grime
static CORRUGATED_KRAFT: &[u8] = texture!("corrugated_kraft.jpg");
/// The exit door's red oak veneer (`core_props::doors`), 512 x 1024,
/// clamped: a CC0 photograph (Poly Haven red_oak_veneer) turned so its grain
/// runs up the leaf, under the three leaves' joints, the open pores, the
/// lacquer and the hands' wear
static DOOR_VENEER: &[u8] = texture!("door_veneer.jpg");
/// The pressed-steel door frame's warm grey enamel, 512 x 1024, clamped: a
/// CC0 photograph (ambientCG Metal032) under the blotches, the strike's
/// chips and the jambs' rust
static DOOR_FRAME: &[u8] = texture!("door_frame.jpg");
/// The hollow-metal door's grey enamel, push side, 512 x 1024, clamped: a
/// CC0 photograph (ambientCG Metal032) under the blotches, the hands' grime
/// round the lock, the chips, the foot's rust and the cart's dent
static DOOR_ENAMEL_PUSH: &[u8] = texture!("door_enamel_push.jpg");
/// The hollow-metal door's grey enamel, pull side (the lock on the left),
/// 512 x 1024, clamped: the same recipe mirrored
static DOOR_ENAMEL_PULL: &[u8] = texture!("door_enamel_pull.jpg");
/// The shelter door's grey-green enamel, 512 x 1024, clamped: a CC0
/// photograph (ambientCG Metal033) under the coats' mottling, the worn
/// edges, the hub's wear, the hinges' rust runs and the rust at its foot
static DOOR_HERMETIC: &[u8] = texture!("door_hermetic.jpg");
/// Hairline stainless for the levers, kick plates and wheels, 512 x 1024,
/// clamped: a CC0 photograph (ambientCG Metal009) turned so its grain runs
/// down, under fine vertical lines, prints and scuffs
static DOOR_HAIRLINE: &[u8] = texture!("door_hairline.jpg");
/// The lift panel's stainless, 512 x 1024, clamped: a CC0 photograph
/// (ambientCG Metal010) turned so its grain runs down, under broken grain
/// runs, clouds, wipes, hands, key scratches and a grimed foot
static DOOR_LIFT_PANEL: &[u8] = texture!("door_lift_panel.jpg");
/// The interior door's painted hardboard under its paint's colour, 512 x
/// 1024, clamped: a CC0 photograph (ambientCG Plastic013B) under the
/// hardboard's pressed grain, the knob's grime and the foot's scuffs
static DOOR_INTERIOR: &[u8] = texture!("door_interior.jpg");
/// The exit sign's moulded thermoplastic, 256 px square, clamped: a CC0
/// photograph (ambientCG Plastic010) under fine specks and the years'
/// yellowing
static DOOR_THERMO: &[u8] = texture!("door_thermo.jpg");
/// The closer's sprayed aluminium, 256 px square, clamped: a CC0 photograph
/// (ambientCG Metal032) under soft mottle and the gun's speckle
static DOOR_SPRAY: &[u8] = texture!("door_spray.jpg");
/// The blast door leaf's painted field, 512 x 1024, clamped: a CC0
/// photograph (ambientCG PaintedMetal013) under the coats' blots, the chips
/// to the primer, the hands' wear at the levers, the edge grime, the scuffs
/// low down and the rust come up at its foot
static BLAST_FIELD: &[u8] = texture!("blast_field.jpg");
/// The blast door frame's pale green coat, 512 x 1024, clamped: a CC0
/// photograph (ambientCG PaintedMetal014) under the coats' blots and the
/// chips to the primer
static BLAST_COAT: &[u8] = texture!("blast_coat.jpg");
/// The blast doors' bare steel, 512 px square, clamped: a CC0 photograph
/// (ambientCG Metal020) under the soft blotches, the bright scratches and the
/// rust freckles (the material's tint darkens it)
static BLAST_STEEL: &[u8] = texture!("blast_steel.jpg");
/// The blast doors' seal rubber, 256 px square, clamped: a CC0 photograph
/// (ambientCG Rubber004) laid as its grain over the near-white map, under the
/// dashes and soft dark blotches (the material's near-black tint makes it the
/// seal)
static BLAST_RUBBER: &[u8] = texture!("blast_rubber.jpg");
/// The blast doors' rusted block, 256 px square, clamped: a CC0 photograph
/// (ambientCG Rust010) laid as its flaking patches over the near-white map,
/// under the dark and orange patches (the material's brown tint colours it)
static BLAST_RUST: &[u8] = texture!("blast_rust.jpg");
/// The barricade's 1x6 board, 512 x 32, clamped: a CC0 photograph (ambientCG
/// Planks021) cut to a board's strip, under weather stains along the grain
/// and the nail heads near each end
static BARRICADE_BOARD: &[u8] = texture!("barricade_board.jpg");
/// The barricade pallet's pine, 256 px square, clamped: a CC0 photograph
/// (ambientCG Wood098) under soft damp stains
static BARRICADE_PALLET: &[u8] = texture!("barricade_pallet.jpg");
/// The mattress ticking, 256 x 512, clamped: a CC0 photograph (ambientCG
/// Fabric019) under the damask arches, the quilted stitch lines, the old
/// stains and the grime at its head and foot
static BARRICADE_MATTRESS: &[u8] = texture!("barricade_mattress.jpg");
/// The sheathing plywood, 256 x 512, clamped: a CC0 photograph (ambientCG
/// Wood088) under the long grain, the cathedral arches, the football patches,
/// the grey wash, the dirt toward the floor, the tide line, the blotches and
/// the nails along its edges
static BARRICADE_PLYWOOD: &[u8] = texture!("barricade_plywood.jpg");
/// The 2x4 stud, 512 x 64, clamped: a CC0 photograph (ambientCG Wood098)
/// under the mill stamp and the dirt toward its ends
static BARRICADE_STUD: &[u8] = texture!("barricade_stud.jpg");
/// A hall run's galvanised duct face, 1024 x 256, clamped: an ambientCG
/// material (Metal037) under the old painter's clouds, white rust streaks,
/// slip joints and corners
static PLANT_GALV: &[u8] = texture!("plant_galv.jpg");
/// The same face gone to decay: rust come through at the joints and corners,
/// stains running from the joints
static PLANT_GALV_RUST: &[u8] = texture!("plant_galv_rust.jpg");
/// The cable tray's expanded-metal strands, 1024 x 256, clamped: an ambientCG
/// material (Metal039) under the engine's diamond lattice and dust
static PLANT_MESH: &[u8] = texture!("plant_mesh.jpg");
/// The Electrical Station's grey enamel boxes, 256 x 256, clamped: an
/// ambientCG material (Metal031) under the old painter's mottling, dust and
/// darker edges
static STATION_ENAMEL: &[u8] = texture!("station_enamel.jpg");
/// The same enamel gone to decay: chipped at the edges and corners, rust runs
/// down from the top
static STATION_ENAMEL_WORN: &[u8] = texture!("station_enamel_worn.jpg");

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

/// The shared painted-steel enamel: one decode, shared by every coat
/// (`textures::painted_steel`, `painted_steel_phong`, `painted_steel_tint`)
pub fn painted_steel_tex() -> Tex {
    shared_tex(PAINTED_STEEL, "painted_steel.jpg", false)
}

/// The shared work wood (`textures::work_wood`)
pub fn work_wood_tex() -> Tex {
    shared_tex(WORK_WOOD, "work_wood.jpg", false)
}

/// The shared murky tank water (`textures::murky_water`), repeating
pub fn murky_water_tex() -> Tex {
    shared_tex(MURKY_WATER, "murky_water.jpg", true)
}

/// The shared corrugated kraft board (`textures::corrugated_kraft`), clamped
pub fn corrugated_kraft_tex() -> Tex {
    shared_tex(CORRUGATED_KRAFT, "corrugated_kraft.jpg", false)
}

/// The exit door's red oak veneer (`core_props::doors`), clamped
pub fn door_veneer_tex() -> Tex {
    shared_tex(DOOR_VENEER, "door_veneer.jpg", false)
}

/// The pressed-steel door frame's enamel, clamped
pub fn door_frame_tex() -> Tex {
    shared_tex(DOOR_FRAME, "door_frame.jpg", false)
}

/// The steel door's enamel, push side, clamped
pub fn door_enamel_push_tex() -> Tex {
    shared_tex(DOOR_ENAMEL_PUSH, "door_enamel_push.jpg", false)
}

/// The steel door's enamel, pull side, clamped
pub fn door_enamel_pull_tex() -> Tex {
    shared_tex(DOOR_ENAMEL_PULL, "door_enamel_pull.jpg", false)
}

/// The shelter door's enamel, clamped
pub fn door_hermetic_tex() -> Tex {
    shared_tex(DOOR_HERMETIC, "door_hermetic.jpg", false)
}

/// Hairline stainless, clamped
pub fn door_hairline_tex() -> Tex {
    shared_tex(DOOR_HAIRLINE, "door_hairline.jpg", false)
}

/// The lift panel's stainless, clamped
pub fn door_lift_panel_tex() -> Tex {
    shared_tex(DOOR_LIFT_PANEL, "door_lift_panel.jpg", false)
}

/// The interior door's painted hardboard, clamped
pub fn door_interior_tex() -> Tex {
    shared_tex(DOOR_INTERIOR, "door_interior.jpg", false)
}

/// The exit sign's thermoplastic, clamped
pub fn door_thermo_tex() -> Tex {
    shared_tex(DOOR_THERMO, "door_thermo.jpg", false)
}

/// The closer's sprayed aluminium, clamped
pub fn door_spray_tex() -> Tex {
    shared_tex(DOOR_SPRAY, "door_spray.jpg", false)
}

/// The blast door leaf's painted field (`core_props::blast_door`), clamped
pub fn blast_field_tex() -> Tex {
    shared_tex(BLAST_FIELD, "blast_field.jpg", false)
}

/// The blast door frame's coat, clamped
pub fn blast_coat_tex() -> Tex {
    shared_tex(BLAST_COAT, "blast_coat.jpg", false)
}

/// The blast doors' bare steel, clamped
pub fn blast_steel_tex() -> Tex {
    shared_tex(BLAST_STEEL, "blast_steel.jpg", false)
}

/// The blast doors' seal rubber, clamped
pub fn blast_rubber_tex() -> Tex {
    shared_tex(BLAST_RUBBER, "blast_rubber.jpg", false)
}

/// The blast doors' rusted block, clamped
pub fn blast_rust_tex() -> Tex {
    shared_tex(BLAST_RUST, "blast_rust.jpg", false)
}

/// The barricade's 1x6 board (`core_props::barricade`), clamped
pub fn barricade_board_tex() -> Tex {
    shared_tex(BARRICADE_BOARD, "barricade_board.jpg", false)
}

/// The barricade pallet's pine, clamped
pub fn barricade_pallet_tex() -> Tex {
    shared_tex(BARRICADE_PALLET, "barricade_pallet.jpg", false)
}

/// The mattress ticking, clamped
pub fn barricade_mattress_tex() -> Tex {
    shared_tex(BARRICADE_MATTRESS, "barricade_mattress.jpg", false)
}

/// The sheathing plywood, clamped
pub fn barricade_plywood_tex() -> Tex {
    shared_tex(BARRICADE_PLYWOOD, "barricade_plywood.jpg", false)
}

/// The 2x4 stud, clamped
pub fn barricade_stud_tex() -> Tex {
    shared_tex(BARRICADE_STUD, "barricade_stud.jpg", false)
}

/// A hall run's galvanised duct face (`world::plant_runs`), clamped; `rust`:
/// the hall gone to decay (rust through at the slip joints and corners)
pub fn plant_galv_tex(rust: bool) -> Tex {
    if rust { shared_tex(PLANT_GALV_RUST, "plant_galv_rust.jpg", false) } else { shared_tex(PLANT_GALV, "plant_galv.jpg", false) }
}

/// The Electrical Station's grey enamel boxes (`world::station_runs`),
/// clamped; `worn`: the station gone to decay (chipped edges, rust runs)
pub fn station_enamel_tex(worn: bool) -> Tex {
    if worn {
        shared_tex(STATION_ENAMEL_WORN, "station_enamel_worn.jpg", false)
    } else {
        shared_tex(STATION_ENAMEL, "station_enamel.jpg", false)
    }
}

/// The cable tray's floor of expanded metal (`world::plant_runs`): the
/// photograph `plant_mesh.jpg` under the old canvas's diamonds (about 50 by
/// 25 mm: 3.05 m along, 0.6 m across) cut out of it and the dust and rust it
/// marked on the strands; `rust`: none in a hall left empty. Clamped,
/// anisotropy 4; its alpha is the lattice's, its colour the photograph's.
pub fn plant_mesh_tex(rust: bool) -> Tex {
    use crate::base::rng::SplitMix64;
    use engine::canvas::Canvas;
    let photo = Canvas::from_jpeg(PLANT_MESH).expect("assets/textures/plant_mesh.jpg does not decode");
    let (w, h) = (photo.width(), photo.height());
    // the lattice: strands opaque, diamonds cut out (its alpha is the mask)
    let mut mask = Canvas::new(w as u32, h as u32);
    let (dx, dz) = (w * 0.05 / 3.05, h * 0.025 / 0.6);
    mask.set_stroke_style("rgba(255,255,255,1)");
    mask.set_line_width(1.4);
    let rows = (h / dz).ceil() as i32 + 1;
    let cols = (w / dx).ceil() as i32 + 1;
    for j in -1..rows {
        for i in -1..cols {
            let cx = i as f64 * dx + if j % 2 == 0 { 0.0 } else { dx / 2.0 };
            let cy = j as f64 * dz / 2.0;
            mask.begin_path();
            mask.move_to(cx - dx / 2.0, cy);
            mask.line_to(cx, cy - dz / 2.0);
            mask.line_to(cx + dx / 2.0, cy);
            mask.line_to(cx, cy + dz / 2.0);
            mask.close_path();
            mask.stroke();
        }
    }
    // dust and rust on the strands, here and there (the old painter's marks)
    let mut specks = Canvas::new(w as u32, h as u32);
    let mut sm = SplitMix64::new(0x3E5A, 0xD1A3);
    for _ in 0..200 {
        let (x, y) = (sm.next() * w, sm.next() * h);
        specks.set_fill_style(if !rust || sm.next() < 0.7 { "rgba(96,94,88,1)" } else { "rgba(88,58,38,1)" });
        specks.fill_rect(x, y, 1.0 + sm.next() * 2.0, 1.0);
    }
    let (mp, sp, pp) = (mask.pixels(), specks.pixels(), photo.pixels());
    let mut out = vec![0u8; pp.len()];
    for i in 0..(w as usize * h as usize) {
        let o = i * 4;
        let la = mp[o + 3] as f64 / 255.0;
        let sa = sp[o + 3] as f64 / 255.0;
        let a = sa + la * (1.0 - sa);
        if a <= 0.0 {
            continue;
        }
        for k in 0..3 {
            let base = pp[o + k] as f64 * la * (1.0 - sa);
            let top = sp[o + k] as f64 * sa;
            out[o + k] = ((base + top) / a).round().clamp(0.0, 255.0) as u8;
        }
        out[o + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    let t = Tex::from_image(engine::texture::Image::new_rgba(w as u32, h as u32, out));
    {
        let mut tt = t.t();
        tt.color_space = ColorSpace::Srgb;
        tt.anisotropy = 4;
    }
    t
}

/// The pool room's tiled bottom (`core_props::tail::tail_pool_room`), repeating
pub fn pool_bottom_tex() -> Tex {
    shared_tex(POOL_BOTTOM, "pool_bottom.jpg", true)
}

/// The pool room's side walls, repeating
pub fn pool_wall_tex() -> Tex {
    shared_tex(POOL_WALL, "pool_wall.jpg", true)
}

/// The pool's perimeter curb, repeating
pub fn pool_curb_tex() -> Tex {
    shared_tex(POOL_CURB, "pool_curb.jpg", true)
}

/// How much of the photograph's light each grime level keeps (as a print:
/// a factor on its sRGB values).
const GRIME_TONE: [f64; 4] = [1.1, 1.0, 0.84, 0.7];

/// The material tint (linear) that darkens a photographed surface to grime
/// `g`: a print's factor on sRGB values is about this one on linear light
pub fn grime_tint(g: i32) -> f64 {
    srgb_to_linear(GRIME_TONE[g.clamp(0, 3) as usize])
}

/// The photographed surface `kind` (None if there is no such surface)
pub fn photo_tex(kind: &str) -> Option<Tex> {
    let (_, bytes, _) = PHOTO_SURFACES.iter().find(|s| s.0 == kind)?;
    Some(surface_tex(bytes, &format!("{kind}.jpg")))
}

/// Metres a repeat of the photographed surface `kind`
pub fn photo_scale(kind: &str) -> Option<[f64; 2]> {
    PHOTO_SURFACES.iter().find(|s| s.0 == kind).map(|s| s.2)
}

/// The details laid over the rooms' painted surfaces (rooms R5): grey height
/// maps, mean ½, each a repeat of `metres` (`engine::ArchDetail`): (name,
/// file, metres a repeat, how much it shades the colour, how much relief)
static DETAILS: [(&str, &[u8], f64, f64, f64); 9] = [
    // woodchip wallpaper: wood chips pressed into the paper (a coarse
    // paper: at a fine one's 3 mm the chips were lost past an arm's length)
    ("paper", texture!("paper.jpg"), 1.2, 0.3, 0.6),
    // carpet: its loops and pile, as photographed (1.7 m a repeat)
    ("carpet", texture!("carpet.jpg"), 1.7, 0.3, 0.5),
    // an acoustic ceiling tile's face, a cell of the grid (kept for its
    // name; the ceilings' tiles are in their own images now)
    ("acoustic", texture!("acoustic.jpg"), 4.0 / 6.0, 0.35, 0.5),
    // plaster laid by hand and painted (drywall, painted walls, plaster ceilings)
    ("plaster", texture!("plaster.jpg"), 3.2, 0.22, 0.5),
    // concrete's pores and pits (concrete walls, slab ceilings)
    ("concrete", texture!("concrete.jpg"), 1.23, 0.28, 0.55),
    // a worn concrete floor's skin, pits and scuffs
    ("concrete_floor", texture!("concrete_floor.jpg"), 3.0, 0.28, 0.5),
    // sprayed concrete's sand and aggregate standing out of the cement
    ("shotcrete_grain", texture!("shotcrete_grain.jpg"), 1.0, 0.3, 0.6),
    // rock-faced granite's grain: the pits and facets of a split face (the
    // Stair Halls' ashlar walls and stone floors; X17)
    ("granite", texture!("granite.jpg"), 0.9, 0.24, 0.55),
    // painted steel's fine grain: the paint's orange peel, its pinpoint
    // rust and hairline scratches (the Building's metalwork; X17)
    ("steel_grain", texture!("steel_grain.jpg"), 0.6, 0.22, 0.5),
];

/// The detail over a surface of the rooms, by its kind (`surfaces`):
/// a wall's, a floor's or a ceiling's (brick and glazed tile have none: their
/// joints are in the image)
pub fn detail_for(part: &str, kind: &str) -> Option<&'static str> {
    match (part, kind) {
        ("wall", "drywall" | "paint") | ("ceil", "plaster") => Some("plaster"),
        ("wall", "concrete") | ("ceil", "slab") => Some("concrete"),
        ("floor", "concrete") => Some("concrete_floor"),
        ("wall" | "ceil", "shotcrete") => Some("shotcrete_grain"),
        ("wall", "twotone") => Some("plaster"),
        ("floor", "office") => Some("carpet"),
        // the Building's photographed kinds, close up (X17, `MILESTONES.md`
        // 17): its photographs' own repeats are metres, and at an arm's
        // length they blur to blotches (F5) — the rooms' concrete detail on
        // its concretes, a granite's grain and the steel's own on the rest
        ("wall", "panel" | "poured" | "formwork") | ("ceil", "formwork" | "ribbed") => Some("concrete"),
        ("floor", "factory" | "deck") => Some("concrete_floor"),
        ("wall", "ashlar") | ("floor", "stone") => Some("granite"),
        ("wall", "steel") => Some("steel_grain"),
        _ => None,
    }
}

/// The detail `name` (`DETAILS`) for a surface: decoded once (as data, no
/// colour space: it is a height), repeating
pub fn arch_detail(name: &str) -> Option<ArchDetail> {
    thread_local! {
        static CACHE: std::cell::RefCell<Vec<(&'static str, Tex)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let &(key, bytes, metres, tint, relief) = DETAILS.iter().find(|d| d.0 == name)?;
    let map = CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if let Some((_, t)) = c.iter().find(|(k, _)| *k == key) {
            return t.clone();
        }
        let canvas = Canvas::from_jpeg(bytes).unwrap_or_else(|| panic!("assets/textures/{key}.jpg does not decode"));
        let t = Tex::from_image(canvas.to_image());
        {
            let mut tt = t.t();
            tt.wrap_s = Wrap::Repeat;
            tt.wrap_t = Wrap::Repeat;
            tt.anisotropy = 8;
        }
        c.push((key, t.clone()));
        t
    });
    Some(ArchDetail { map, metres, tint, relief })
}

/// What is behind the glass of the Well's windows (`world::facade`): two rows
/// of `INTERIOR_CELLS`, each a whole opening seen from outside with no bar in
/// it (the photographed windows' panes laid onto the game's frame): above,
/// rooms with no light on; below, the same lit from inside, grey (the
/// material tints it)
static INTERIOR: &[u8] = texture!("interior.jpg");
/// How many cells a row of `INTERIOR` holds
pub const INTERIOR_CELLS: usize = 8;

/// The room `cell` (0..INTERIOR_CELLS) behind a window's glass, dark or lit;
/// every cell shares one decoded image (and one upload)
pub fn interior_tex(lit: bool, cell: usize) -> Tex {
    thread_local! { static ROOMS: std::cell::RefCell<Option<Tex>> = const { std::cell::RefCell::new(None) }; }
    let base = ROOMS.with(|l| {
        l.borrow_mut()
            .get_or_insert_with(|| {
                let t = Tex::from_image(Canvas::from_jpeg(INTERIOR).expect("assets/textures/interior.jpg does not decode").to_image());
                {
                    let mut tt = t.t();
                    tt.color_space = ColorSpace::Srgb;
                    tt.anisotropy = 4;
                }
                t
            })
            .clone()
    });
    let t = base.duplicate();
    t.set_repeat(1.0 / INTERIOR_CELLS as f64, 0.5);
    // (the image's top row is the top of the texture: v from 0.5 to 1)
    t.set_offset(cell.min(INTERIOR_CELLS - 1) as f64 / INTERIOR_CELLS as f64, if lit { 0.0 } else { 0.5 });
    t
}

/// The right leaf of the room `cell` (`interior_tex`): the part of it from
/// `1 - share` of its width to its edge, whole height, with no seam in it
/// (for a window of one leaf)
pub fn interior_leaf_tex(lit: bool, cell: usize, share: f64) -> Tex {
    let t = interior_tex(lit, cell);
    let n = INTERIOR_CELLS as f64;
    t.set_repeat(share / n, 0.5);
    t.set_offset((cell.min(INTERIOR_CELLS - 1) as f64 + 1.0 - share) / n, if lit { 0.0 } else { 0.5 });
    t
}

/// What the windows of the rooms look out on (`docs/design/WINDOWS.md`): a farm
/// track running away into fog, half the turn round it (`Patch::WindowView`)
static WINDOW_VIEW: &[u8] = texture!("view.jpg");
/// The dirt on the windows' glass: how much, grey (`Patch::Glass`)
static GLASS_DIRT: &[u8] = texture!("glass.jpg");

/// The windows' view, decoded once (every window shares it and its upload)
pub fn window_view_tex() -> Tex {
    thread_local! { static VIEW: std::cell::RefCell<Option<Tex>> = const { std::cell::RefCell::new(None) }; }
    VIEW.with(|l| {
        l.borrow_mut()
            .get_or_insert_with(|| {
                let t = Tex::from_image(Canvas::from_jpeg(WINDOW_VIEW).expect("assets/textures/view.jpg does not decode").to_image());
                {
                    let mut tt = t.t();
                    tt.color_space = ColorSpace::Srgb;
                    tt.anisotropy = 4;
                }
                t
            })
            .clone()
    })
}

/// The dirt on a pane of the windows' glass: one decoded image, each pane
/// its own part of it (`u0`, `v0`, how much of it across)
pub fn glass_dirt_tex(u0: f64, v0: f64, size: f64) -> Tex {
    thread_local! { static DIRT: std::cell::RefCell<Option<Tex>> = const { std::cell::RefCell::new(None) }; }
    let base = DIRT.with(|l| {
        l.borrow_mut()
            .get_or_insert_with(|| {
                let t = Tex::from_image(Canvas::from_jpeg(GLASS_DIRT).expect("assets/textures/glass.jpg does not decode").to_image());
                {
                    let mut tt = t.t();
                    tt.wrap_s = Wrap::Repeat;
                    tt.wrap_t = Wrap::Repeat;
                }
                t
            })
            .clone()
    });
    let t = base.duplicate();
    t.set_repeat(size, size);
    t.set_offset(u0, v0);
    t
}
