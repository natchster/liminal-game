//! `visuals::surfaces` — the rooms' surfaces: painted drywall, poured
//! concrete, brick, pool tile, office carpet tiles, concrete and tiled floors,
//! concrete slab and plaster ceilings.
//!
//! Each is a photograph with the procedural work of its kind over it, built
//! by `assets/src/textures/build.py` (`room_*`: an ambientCG CC0 photograph,
//! its slow light evened, its mean colour graded to the painted surface it
//! replaced, then the seams, grids, scuffs, cracks, stains or grime in linear
//! light) and stored as one JPEG for every kind and grime level 0..3 (1024 px
//! square; brick 1024 x 512), seamless both ways. The game embeds them
//! (`visuals::photo::ROOM_SURFACES`), decodes one lazily — the first time a
//! level asks for that kind at that grime — and caches it here, so a level
//! only pays for the surfaces it uses and the build draws nothing from any
//! random stream.
//!
//! Metres per repeat (`SURFACE_SCALE`) and the world-space mapping in
//! `world::arch` hold the photographed features at a real size: brick
//! 250 x 75 mm, wall tile 15 cm (floor tile 50 cm), carpet tiles 0.5 m,
//! concrete form panels 1.6 m on a 0.8 m tie-hole grid, floor saw-cuts every
//! 4 m, ceiling form sheets 1.33 x 2.4 m. The Building's own photographed
//! surfaces (panel, ashlar, poured, formwork, deck, stone, factory, ribbed,
//! …) live in `visuals::photo` and are cached the same way; their grime is
//! the material's tint where the rooms' grime is in the image.
//!
//! grime: 0 clean · 1 aged · 2 dirty · 3 ruined

use engine::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// Metres covered by one texture repeat `[u, v]`.
pub static SURFACE_SCALE: [(&str, [f64; 2]); 10] = [
    // (4 x 5 m: taller than any room's wall, so the skirting and the foot's
    // damp never repeat up the Showroom's 4.4-4.9 m drywall walls)
    ("drywall", [4.0, 5.0]),
    ("paint", [4.0, 5.0]),
    ("concrete", [3.2, 3.2]),
    ("brick", [3.6, 1.2]),
    ("tile", [1.2, 1.2]),
    ("floorConcrete", [4.0, 4.0]),
    ("floorOffice", [4.0, 4.0]),
    ("floorTile", [1.2, 1.2]),
    ("ceilSlab", [4.0, 4.0]),
    ("ceilPlaster", [4.0, 4.0]),
];
// (the Building's photographed surfaces carry their own: `visuals::photo`, and
// the rooms' floors and ceilings are laid a tile (`world::arch::plane_material`,
// 4 m) in world space)

/// Call `f` at (x, y) and at every wrapped
/// copy that touches the canvas.
pub fn wrap_draw(w: f64, h: f64, x: f64, y: f64, r: f64, mut f: impl FnMut(f64, f64)) {
    for dx in [-w, 0.0, w] {
        for dy in [-h, 0.0, h] {
            let (xx, yy) = (x + dx, y + dy);
            if xx + r < 0.0 || yy + r < 0.0 || xx - r > w || yy - r > h {
                continue;
            }
            f(xx, yy);
        }
    }
}

/// A wrapped radial fade from `rgba`.
pub fn blotch(ctx: &mut Canvas, w: f64, h: f64, x: f64, y: f64, r: f64, rgba: &str) {
    wrap_draw(w, h, x, y, r, |xx, yy| {
        let g = ctx.create_radial_gradient(xx, yy, 1, xx, yy, r);
        g.add_color_stop(0, rgba);
        g.add_color_stop(1, "rgba(0,0,0,0)");
        ctx.set_fill_style(&g);
        ctx.fill_rect(xx - r, yy - r, r * 2.0, r * 2.0);
    });
}

/// `#rrggbb` scaled by `1 + k`, as `rgb(r,g,b)`.
pub fn shade(hex: &str, k: f64) -> String {
    let n = i64::from_str_radix(&hex[1..], 16).unwrap_or(0);
    let f = |v: i64| 0f64.max(255f64.min(round_half_up(v as f64 * (1.0 + k))));
    format!("rgb({},{},{})", f(n >> 16), f((n >> 8) & 255), f(n & 255))
}

/// Grime level truncated to an integer and clamped to 0..=3
fn clamp_g(g: f64) -> i32 {
    0.max(3.min(to_i32(g)))
}

/// What `make_surfaces` returns: lazily decoded, cached surface textures.
pub struct Surfaces {
    cache: RefCell<HashMap<String, Tex>>,
}

/// A fresh surface cache (see the module docs). `_rng` is kept for the
/// callers' sake (the surfaces draw nothing: the old painters did).
pub fn make_surfaces(_rng: Rng) -> Surfaces {
    Surfaces { cache: RefCell::new(HashMap::new()) }
}

/// The random source the old surface painters drew from.
pub type Rng = fn() -> f64;

impl Surfaces {
    /// The rooms' surface `kind` at grime `g`, decoded on first use.
    fn room(&self, kind: &str, g: i32) -> Option<Tex> {
        let k = format!("room:{kind}:{g}");
        if let Some(t) = self.cache.borrow().get(&k) {
            return Some(t.clone());
        }
        let t = crate::visuals::photo::room_tex(kind, g)?;
        self.cache.borrow_mut().insert(k, t.clone());
        Some(t)
    }
    /// Wall texture at grime `g` — kind: drywall | paint | concrete | brick | tile,
    /// or the Building's photographed panel | ashlar | poured | formwork.
    pub fn wall(&self, kind: &str, g: impl Num) -> Option<Tex> {
        let g = clamp_g(g.f());
        match kind {
            "drywall" => self.room("wall_drywall", g),
            "paint" => self.room("wall_paint", g),
            "concrete" => self.room("wall_concrete", g),
            "brick" => self.room("wall_brick", g),
            "tile" => self.room("wall_tile", g),
            // (any photographed surface: a new one needs no line here)
            k if crate::visuals::photo::photo_scale(k).is_some() => self.photo(kind, g),
            _ => None,
        }
    }
    /// Floor texture at grime `g` — kind: concrete | office | tile, or the
    /// Building's photographed deck | stone | factory.
    pub fn floor(&self, kind: &str, g: impl Num) -> Option<Tex> {
        let g = clamp_g(g.f());
        match kind {
            "concrete" => self.room("floor_concrete", g),
            "office" => self.room("floor_office", g),
            "tile" => self.room("floor_tile", g),
            "deck" | "stone" | "factory" => self.photo(kind, g),
            _ => None,
        }
    }
    /// Ceiling texture at grime `g` — kind: slab | plaster, or the Building's
    /// photographed ribbed | shotcrete | formwork.
    pub fn ceil(&self, kind: &str, g: impl Num) -> Option<Tex> {
        let g = clamp_g(g.f());
        match kind {
            "slab" => self.room("ceil_slab", g),
            "plaster" => self.room("ceil_plaster", g),
            "ribbed" | "shotcrete" | "formwork" => self.photo(kind, g),
            _ => None,
        }
    }
    /// The Building's photographed surface `kind`, decoded once whatever the
    /// grime (no random draw; the grime is the material's tint, `photo_tint`)
    fn photo(&self, kind: &str, _g: i32) -> Option<Tex> {
        let k = format!("photo:{kind}");
        if let Some(t) = self.cache.borrow().get(&k) {
            return Some(t.clone());
        }
        let t = crate::visuals::photo::photo_tex(kind)?;
        self.cache.borrow_mut().insert(k, t.clone());
        Some(t)
    }
    /// The material tint (linear grey) for the Building's photographed surface
    /// `kind` at grime `g`; None for the rooms' surfaces, whose grime is in
    /// the image
    pub fn photo_tint(&self, kind: &str, g: impl Num) -> Option<f64> {
        crate::visuals::photo::photo_scale(kind).map(|_| crate::visuals::photo::grime_tint(clamp_g(g.f())))
    }
    /// Metres per texture repeat for `kind` (a photographed surface's own, else
    /// `SURFACE_SCALE`, else [4, 3.1])
    pub fn scale(&self, kind: &str) -> [f64; 2] {
        crate::visuals::photo::photo_scale(kind).or_else(|| SURFACE_SCALE.iter().find(|s| s.0 == kind).map(|s| s.1)).unwrap_or([4.0, 3.1])
    }
    /// Number of textures built so far.
    pub fn cached(&self) -> usize {
        self.cache.borrow().len()
    }
}
