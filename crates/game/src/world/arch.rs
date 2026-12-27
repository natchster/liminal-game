//! Architecture meshes, `freeze_static` / `warm_up_gpu`, the level teardown
//! and the prop draw distance.
//!
//! Walls are instanced unit boxes scaled to each archgen solid (a seam wall
//! between two regions in two halves, one per side); floors and
//! ceilings are instanced quads at each tile's own height; a vertical
//! "bulkhead" closes every step between two ceiling heights. Surfaces that
//! are not tile-sized use world-space UVs (`Patch::ArchUV`).
use crate::base::records::{Lamp, RegionInfo};
use crate::prelude::*;
use crate::visuals::lighting::RF_MOSS;
use std::collections::{HashMap, HashSet};

/// Architecture is instanced per material and per 10×10-tile chunk
pub const ARCH_CHUNK: f64 = 10.0;
/// Fixtures under a tall slab hang on rods at this height
pub const FIXTURE_HANG: f64 = 4.3;
pub const PROP_FAR: f64 = 34.0;
pub const PROP_FAR_STORE: f64 = 26.0;

pub fn world_uv_material(map: Option<Tex>, scale: [f64; 2], wallpaper: bool) -> Mat {
    let m = lambert!({ map: map });
    m.m().patch = Patch::ArchUV { scale_x: scale[0], scale_y: scale[1], wallpaper, detail: None, plane_shift: 0.0 };
    m
}

/// A painted floor's or ceiling's material, in world space a repeat a tile,
/// laid from the tiles' edges as their planes' own UVs had laid it (the
/// rooms' grids are odd-sized, so a tile's centre is at a multiple of 4 m:
/// half a repeat off; laid from the centres, a floor's saw-cut ran down the
/// middle of every corridor)
pub fn plane_material(map: Option<Tex>) -> Mat {
    let m = lambert!({ map: map });
    m.m().patch = Patch::ArchUV { scale_x: CELL, scale_y: CELL, wallpaper: false, detail: None, plane_shift: 0.5 };
    m
}

/// A surface's tint at a place: a slow value noise over the floor, a 5 m
/// lattice, a few parts in a hundred either way, the same every run (a hash,
/// no stream). A photographed surface brings its wear round again every
/// repeat, and that rhythm is what the eye reads as tiling (the picture's
/// fault `tiled`); a tone that drifts over metres breaks it, as a room's
/// light and its years do.
pub fn surface_tint(x: f64, z: f64, _y: f64) -> Color {
    const LATTICE: f64 = 5.0;
    const AMP: f64 = 0.07;
    let h = |ix: i64, iz: i64| -> f64 {
        let mut s = crate::base::rng::SplitMix64::new(0x5F17_AC37, ((ix as u64) << 32) ^ (iz as u64 & 0xFFFF_FFFF));
        s.next()
    };
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (fx, fz) = (x / LATTICE, z / LATTICE);
    let (x0, z0) = (fx.floor(), fz.floor());
    let (tx, tz) = (smooth(fx - x0), smooth(fz - z0));
    let (ix, iz) = (x0 as i64, z0 as i64);
    let v = h(ix, iz) * (1.0 - tx) * (1.0 - tz)
        + h(ix + 1, iz) * tx * (1.0 - tz)
        + h(ix, iz + 1) * (1.0 - tx) * tz
        + h(ix + 1, iz + 1) * tx * tz;
    let t = 1.0 + (v - 0.5) * AMP;
    Color::rgb_linear(t, t, t)
}

/// `m` with the detail of a `part` (wall, floor, ceil) of `kind`, if it has
/// one (`photo::detail_for`; the Building's photographed kinds have none)
fn detail_of(m: Mat, part: &str, kind: &str) -> Mat {
    match crate::visuals::photo::detail_for(part, kind) {
        Some(name) => with_detail(m, name),
        None => m,
    }
}

/// `m` with the photographed detail `name` laid over it (`photo::arch_detail`)
pub fn with_detail(m: Mat, name: &str) -> Mat {
    {
        let mut mm = m.m();
        if let Patch::ArchUV { detail, .. } = &mut mm.patch {
            *detail = crate::visuals::photo::arch_detail(name);
        }
        mm.version += 1;
    }
    m
}

pub fn grime_of(info: &RegionInfo) -> i32 {
    if info.flags & RF_MOSS != 0 { 3 } else { info.grime.clamp(0, 3) }
}

/// The wall material key of a zone's surface in a region's variant
fn wall_key(zn: &crate::level::archgen::Zone, info: &RegionInfo) -> String {
    if zn.wall_mat == "wallpaper" || info.flags & RF_MOSS != 0 {
        return format!("wp:{}", info.wall);
    }
    format!("{}:{}", crate::world::lining::wall_mat_of(zn), grime_of(info))
}

/// One item of an `add_instanced` list: its instance matrix.
pub type ArchWrite<'a, T> = &'a dyn Fn(&T) -> Mat4;

impl Game {
    /// `wall_mats` / `ceil_mats` / `floor_mats` (one per
    /// wallpaper / ceiling / carpet variant), built once
    pub fn ensure_surface_mats(&mut self) {
        if self.wall_mats.len() != self.tex.wallpaper_variants.len() {
            self.wall_mats = self.tex.wallpaper_variants.iter().map(|v| lambert!({ map: &v.tex })).collect();
        }
        // the tiles and the carpet in world space (one repeat a tile, as the
        // planes' own UVs had them); the ceilings' tiles, T-bars and grime are
        // in their image, the carpet keeps its photographed pile detail
        if self.ceil_mats.len() != self.tex.ceiling_variants.len() {
            self.ceil_mats = self
                .tex
                .ceiling_variants
                .iter()
                .map(|t| {
                    let m = plane_material(Some(t.clone()));
                    m.m().side = DoubleSide;
                    m
                })
                .collect();
        }
        if self.floor_mats.len() != self.tex.carpet_variants.len() {
            self.floor_mats = self.tex.carpet_variants.iter().map(|t| with_detail(plane_material(Some(t.clone())), "carpet")).collect();
        }
    }

    /// Key grammar: `wp:<wallpaper variant>` |
    /// `<surface kind>:<grime>` for walls, `floor:<kind>:<g>`, `ceil:<kind>:<g>`
    pub fn arch_mat(&mut self, key: &str) -> Mat {
        if let Some(m) = self.arch_mats.get(key) {
            return m.clone();
        }
        // `<key>@<top>`: the wallpaper of a wall `top` high, on a piece of it
        // that stops short of its top (under a window)
        if let Some((base, top)) = key.split_once('@') {
            let m = self.arch_mat(base).duplicate();
            if let Patch::ArchUV { scale_y, .. } = &mut m.m().patch {
                *scale_y = top.parse::<f64>().unwrap_or(*scale_y);
            }
            self.arch_mats.insert(key.to_string(), m.clone());
            return m;
        }
        let parts: Vec<&str> = key.split(':').collect();
        let (a, b, c) = (parts[0], parts.get(1).copied().unwrap_or(""), parts.get(2).copied().unwrap_or(""));
        let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
        let m = if a == "wp" {
            let i = num(b) as usize;
            let tex = self.tex.wallpaper_variants.get(i).map(|v| v.tex.clone());
            with_detail(world_uv_material(tex, [CELL, WALL_H], true), "paper")
        } else if a == "floor" {
            match crate::visuals::photo::photo_scale(b) {
                // a photographed floor: in world space, so a tread or a slab's
                // edge shows its own piece of the floor, not all of it squeezed
                Some([s, _]) => detail_of(world_uv_material(self.surfaces.floor(b, num(c)), [s, s], false), "floor", b),
                // a painted one in world space too (a repeat a tile, as its
                // plane's UVs had it), with its photographed detail
                None => detail_of(plane_material(self.surfaces.floor(b, num(c))), "floor", b),
            }
        } else if a == "ceil" {
            let m = match crate::visuals::photo::photo_scale(b) {
                // a photographed ceiling in world space, at its own scale
                Some(s) => detail_of(world_uv_material(self.surfaces.ceil(b, num(c)), s, false), "ceil", b),
                None => detail_of(plane_material(self.surfaces.ceil(b, num(c))), "ceil", b),
            };
            m.m().side = DoubleSide;
            m
        } else {
            detail_of(world_uv_material(self.surfaces.wall(a, num(b)), self.surfaces.scale(a), false), "wall", a)
        };
        // a photographed surface's grime is its material's tint
        let (kind, g) = if a == "floor" || a == "ceil" { (b, num(c)) } else { (a, num(b)) };
        if let Some(t) = self.surfaces.photo_tint(kind, g) {
            m.m().color.set_rgb(t, t, t);
        }
        // Glazed pool tile: a pale ceramic glaze over the same surface, with a
        // tight highlight and reflections (the legacy surface model's Phong
        // kind) where the other painted architecture stays matte Lambert.
        if kind == "tile" {
            let mut mm = m.m();
            if mm.kind == MatKind::Lambert {
                mm.kind = MatKind::Phong;
                mm.specular = Color::hex(0x3a3732);
                mm.shininess = 100.0;
                mm.version += 1;
            }
        }
        self.arch_mats.insert(key.to_string(), m.clone());
        m
    }

    /// Region whose room a wall tile faces
    pub fn wall_region_idx(&self, x: i32, z: i32) -> usize {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, nz) = (x + dx, z + dz);
            if self.in_grid(nx, nz) && self.tiles[self.t_idx(nx, nz)] == 0 {
                return self.region_map[self.t_idx(nx, nz)] as usize;
            }
        }
        self.region_map[self.t_idx(x, z)] as usize
    }
    /// One box owned by tile t covers the whole tile from the floor
    pub fn tile_fully_solid(&self, s: &crate::level::archgen::Solids, t: usize) -> bool {
        let (x, z) = ((t as i32 % self.w) as f64, (t as i32 / self.w) as f64);
        let b = &s.boxes;
        for k in s.start[t]..s.start[t + 1] {
            let o = s.items[k as usize] as usize * 8;
            // (a drop's void hides no ceiling: `world::drops`)
            if b[o + 7] as i32 != crate::level::archgen::BOX_VOID
                && (b[o + 4] as f64) <= 0.0
                && (b[o] as f64) <= x + 1e-4
                && (b[o + 1] as f64) <= z + 1e-4
                && (b[o + 2] as f64) >= x + 1.0 - 1e-4
                && (b[o + 3] as f64) >= z + 1.0 - 1e-4
                && (b[o + 5] as f64) >= self.tile_ceil[t] as f64 - 0.01
            {
                return true;
            }
        }
        false
    }
    fn zone_of_tile(&self, t: usize) -> &crate::level::archgen::Zone {
        let l = self.layout.as_ref().expect("layout");
        &l.zones[l.zone_of[t] as usize]
    }
    pub fn wall_mat_key(&self, owner_tile: usize) -> String {
        let (x, z) = (owner_tile as i32 % self.w, owner_tile as i32 / self.w);
        let rid = if self.tiles[owner_tile] == 1 { self.wall_region_idx(x, z) } else { self.region_map[owner_tile] as usize };
        wall_key(self.zone_of_tile(owner_tile), &self.region_info[rid])
    }
    /// The wall surface seen from open tile (x, z): its zone's material in
    /// its region's variant (None when the tile is not open floor)
    pub(crate) fn wall_face_key(&self, x: i32, z: i32) -> Option<String> {
        if !self.in_grid(x, z) || self.tiles[self.t_idx(x, z)] != 0 {
            return None;
        }
        let t = self.t_idx(x, z);
        Some(wall_key(self.zone_of_tile(t), &self.region_info[self.region_map[t] as usize]))
    }
    /// Solid box `b` as it is drawn: (material key, x0, z0, x1, z1, y0, y1)
    /// in tile units. A wall whose two opposite faces look into regions with
    /// different surfaces (a seam between two places) is drawn as two halves,
    /// each in the surface of the side it faces; a pinned face takes the
    /// surface of the side it is on.
    /// A leaning wall's staircase is not drawn: the wall is, turned (`build_walls`).
    pub fn wall_box_parts(&self, s: &crate::level::archgen::Solids, b: usize) -> Vec<(String, [f64; 6])> {
        let o = b * 8;
        let f = |k: usize| s.boxes[o + k] as f64;
        // (a drop's void is drawn as the drop, `world::drops`)
        if matches!(f(7) as i32, crate::level::archgen::BOX_ANGLED | crate::level::archgen::BOX_VOID | crate::level::archgen::BOX_FLOOR) {
            return vec![];
        }
        self.box_parts([f(0), f(1), f(2), f(3), f(4), f(5)], f(6) as usize, f(7) as i32)
    }
    /// `wall_box_parts` of a box `bx` (`[x0 z0 x1 z1 y0 y1]`) owned by tile `owner`, of `kind`
    pub fn box_parts(&self, bx: [f64; 6], owner: usize, kind: i32) -> Vec<(String, [f64; 6])> {
        use crate::level::archgen::{BOX_ANCHOR, BOX_WALL};
        let whole = |key: String| vec![(key, bx)];
        if self.tiles[owner] != 1 || (kind != BOX_WALL && kind != BOX_ANCHOR) {
            return whole(self.wall_mat_key(owner));
        }
        let (tx, tz) = (owner as i32 % self.w, owner as i32 / self.w);
        let (cx, cz) = (tx as f64 + 0.5, tz as f64 + 0.5);
        if kind == BOX_ANCHOR {
            // the side of the partition this fill is on
            let (mx, mz) = ((bx[0] + bx[2]) / 2.0 - cx, (bx[1] + bx[3]) / 2.0 - cz);
            let (dx, dz) = if mx.abs() > mz.abs() { (mx.signum() as i32, 0) } else { (0, mz.signum() as i32) };
            return whole(self.wall_face_key(tx + dx, tz + dz).unwrap_or_else(|| self.wall_mat_key(owner)));
        }
        let (sx, sz) = (bx[2] - bx[0], bx[3] - bx[1]);
        // the opposite faces that may differ (across x or z), and where to cut between them
        let thin = |v: f64| v < 0.3;
        let mut pairs: Vec<(bool, f64)> = vec![];
        if thin(sx) && !thin(sz) {
            pairs.push((true, (bx[0] + bx[2]) / 2.0));
        } else if thin(sz) && !thin(sx) {
            pairs.push((false, (bx[1] + bx[3]) / 2.0));
        } else if sx >= 0.9 && sz >= 0.9 {
            pairs.push((true, cx));
            pairs.push((false, cz));
        }
        for (along_x, cut) in pairs {
            let (a, b) = if along_x { ((tx - 1, tz), (tx + 1, tz)) } else { ((tx, tz - 1), (tx, tz + 1)) };
            let (Some(ka), Some(kb)) = (self.wall_face_key(a.0, a.1), self.wall_face_key(b.0, b.1)) else { continue };
            if ka == kb {
                continue;
            }
            let (mut lo, mut hi) = (bx, bx);
            if along_x {
                lo[2] = cut;
                hi[0] = cut;
            } else {
                lo[3] = cut;
                hi[1] = cut;
            }
            return vec![(ka, lo), (kb, hi)];
        }
        whole(self.wall_mat_key(owner))
    }
    pub fn floor_mat_key(&self, t: usize, rid: usize) -> String {
        let (zn, info) = (self.zone_of_tile(t), &self.region_info[rid]);
        if zn.floor_mat == "carpet" || info.flags & RF_MOSS != 0 {
            return format!("carpet:{}", info.floor);
        }
        format!("floor:{}:{}", zn.floor_mat, grime_of(info))
    }
    pub fn ceil_mat_key(&self, t: usize) -> String {
        let zn = self.zone_of_tile(t);
        let info = &self.region_info[self.region_map[t] as usize];
        if zn.ceil_mat == "tiles" || info.flags & RF_MOSS != 0 {
            return format!("tiles:{}", self.ceil_region[t]);
        }
        format!("ceil:{}:{}", crate::world::lining::ceil_mat_of(zn), grime_of(info))
    }

    /// One instanced mesh per 10×10-tile chunk (insertion order), flagged
    /// `arch`, added to the world
    pub fn add_instanced<T>(&mut self, geo: &Geo, mat: &Mat, list: &[T], write: ArchWrite<T>) -> Option<Obj> {
        self.add_instanced_tinted(geo, mat, list, write, None)
    }

    /// [`Self::add_instanced`] with each instance tinted by `tint` of its
    /// matrix (a surface's tint at its place: `surface_tint`)
    pub fn add_instanced_tinted<T>(
        &mut self,
        geo: &Geo,
        mat: &Mat,
        list: &[T],
        write: ArchWrite<T>,
        tint: Option<&dyn Fn(&Mat4) -> Color>,
    ) -> Option<Obj> {
        if list.is_empty() {
            return None;
        }
        let mut chunks: Vec<Vec<Mat4>> = vec![];
        let mut by_chunk: HashMap<(i64, i64), usize> = HashMap::new();
        for it in list {
            let m = write(it);
            let mut cp = Vec3::ZERO;
            cp.set_from_matrix_position(&m);
            let key = ((self.to_u(cp.x) / ARCH_CHUNK).floor() as i64, (self.to_v(cp.z) / ARCH_CHUNK).floor() as i64);
            let i = *by_chunk.entry(key).or_insert_with(|| {
                chunks.push(vec![]);
                chunks.len() - 1
            });
            chunks[i].push(m);
        }
        let mut last = None;
        for mats in chunks {
            let im = instanced_mesh(geo, mat, mats.len());
            for (i, m) in mats.iter().enumerate() {
                im.set_matrix_at(i, m);
                if let Some(t) = tint {
                    im.set_color_at(i, &t(m));
                }
            }
            // (no bounding sphere here: the renderer bounds instanced meshes itself)
            im.user().arch = true;
            self.world.add(&im);
            last = Some(im);
        }
        last
    }

    pub fn build_floors(&mut self, pool_reserved: &HashSet<usize>) {
        self.ensure_surface_mats();
        let mut groups: Vec<(String, Vec<(i32, i32)>)> = vec![];
        let mut gi: HashMap<String, usize> = HashMap::new();
        let solids = self.solids.take();
        for z in 0..self.h {
            for x in 0..self.w {
                let t = self.t_idx(x, z);
                if pool_reserved.contains(&t) || self.drop_tiles.get(t).copied().unwrap_or(0) != 0 {
                    continue;
                }
                if self.tiles[t] == 1
                    && (x == 0
                        || z == 0
                        || x == self.w - 1
                        || z == self.h - 1
                        || solids.as_ref().is_some_and(|s| self.tile_fully_solid(s, t)))
                {
                    continue;
                }
                let rid = if self.tiles[t] == 1 { self.wall_region_idx(x, z) } else { self.region_map[t] as usize };
                let key = self.floor_mat_key(t, rid);
                let i = *gi.entry(key.clone()).or_insert_with(|| {
                    groups.push((key, vec![]));
                    groups.len() - 1
                });
                groups[i].1.push((x, z));
            }
        }
        self.solids = solids;
        let geo = self.floor_tile_geo.clone();
        let (wi, w, h) = (self.w, self.w as f64, self.h as f64);
        let ground = self.ground.clone();
        for (key, list) in groups {
            let mat = if let Some(rest) = key.strip_prefix("carpet:") {
                self.floor_mats[rest.parse::<usize>().unwrap_or(0)].clone()
            } else {
                self.arch_mat(&key)
            };
            // (each tile a little its own tone, as a floor's light is: a
            // photographed surface's wear comes round every repeat, and the
            // rhythm of it is what the eye reads as tiling)
            self.add_instanced_tinted(
                &geo,
                &mat,
                &list,
                &|&(x, z): &(i32, i32)| {
                    // the sunken bay's floor tiles sink with it, its stair's tile
                    // to the bay's floor, which the flight stands on
                    let y = if ground.is_empty() {
                        0.0
                    } else {
                        let g = ground[(z * wi + x) as usize];
                        g.h0.min(g.h1) as f64
                    };
                    let mut m = Mat4::IDENTITY;
                    m.make_translation((x as f64 - w / 2.0 + 0.5) * CELL, y, (z as f64 - h / 2.0 + 0.5) * CELL);
                    m
                },
                Some(&Self::surface_tint_at),
            );
        }
    }

    /// A surface's tint at its place (an instance's matrix): `surface_tint`
    /// where it stands
    pub fn surface_tint_at(m: &Mat4) -> Color {
        let mut p = Vec3::ZERO;
        p.set_from_matrix_position(m);
        surface_tint(p.x, p.z, p.y)
    }

    /// Ceiling quads at each tile's height, then the bulkheads
    pub fn build_ceilings(&mut self) {
        self.ensure_surface_mats();
        let mut groups: Vec<(String, Vec<usize>)> = vec![];
        let mut gi: HashMap<String, usize> = HashMap::new();
        let solids = self.solids.take();
        for z in 0..self.h {
            for x in 0..self.w {
                let t = self.t_idx(x, z);
                if self.tiles[t] == 1 && solids.as_ref().is_some_and(|s| self.tile_fully_solid(s, t)) {
                    continue;
                }
                let key = self.ceil_mat_key(t);
                let i = *gi.entry(key.clone()).or_insert_with(|| {
                    groups.push((key, vec![]));
                    groups.len() - 1
                });
                groups[i].1.push(t);
            }
        }
        self.solids = solids;
        let geo = self.ceil_tile_geo.clone();
        let (wi, w, h) = (self.w, self.w as f64, self.h as f64);
        let tc = self.tile_ceil.clone();
        for (key, list) in groups {
            let mat = if let Some(rest) = key.strip_prefix("tiles:") {
                self.ceil_mats[rest.parse::<usize>().unwrap_or(0)].clone()
            } else {
                self.arch_mat(&key)
            };
            // (each tile a little its own tone, as the floor tiles are)
            self.add_instanced_tinted(
                &geo,
                &mat,
                &list,
                &|&t: &usize| {
                    let (x, z) = ((t as i32 % wi) as f64, (t as i32 / wi) as f64);
                    let mut m = Mat4::IDENTITY;
                    m.make_translation((x - w / 2.0 + 0.5) * CELL, tc[t] as f64, (z - h / 2.0 + 0.5) * CELL);
                    m
                },
                Some(&Self::surface_tint_at),
            );
        }
        // bulkheads: the vertical drop wherever two neighbouring ceilings differ
        struct Bulk {
            x: f64,
            z: f64,
            y0: f64,
            y1: f64,
            rot: f64,
        }
        let mut bulk: Vec<(String, Vec<Bulk>)> = vec![];
        let mut bi: HashMap<String, usize> = HashMap::new();
        for z in 0..self.h {
            for x in 0..self.w {
                let a = self.t_idx(x, z);
                for (dx, dz) in [(1, 0), (0, 1)] {
                    let (nx, nz) = (x + dx, z + dz);
                    if !self.in_grid(nx, nz) {
                        continue;
                    }
                    let b = self.t_idx(nx, nz);
                    let (ha, hb) = (self.tile_ceil[a] as f64, self.tile_ceil[b] as f64);
                    if (ha - hb).abs() < 0.02 {
                        continue;
                    }
                    // buried between two walls, unless one of them touches
                    // open floor: a wall's box need not fill its tile and no
                    // ceiling closes a wall tile, so past a taller wall's end
                    // the void over a lower one showed (the visual playtest,
                    // F9: a pit hall's floor beside a hall's wall and the
                    // Maze's). (One-sided, into the taller tile: a box that
                    // fills it shows its own face, the other way.)
                    if self.tiles[a] == 1 && self.tiles[b] == 1 && !self.touches_open(x, z) && !self.touches_open(nx, nz) {
                        continue;
                    }
                    let (low, high) = if ha < hb { (a, b) } else { (b, a) };
                    let zn = self.zone_of_tile(low);
                    let g = grime_of(&self.region_info[self.region_map[low] as usize]);
                    let face = match crate::world::lining::ceil_mat_of(zn) {
                        "slab" => "concrete",
                        "shotcrete" => "shotcrete",
                        "formwork" => "formwork",
                        _ => "paint",
                    };
                    let key = format!("{face}:{g}");
                    // normal points into the higher tile (the side it is seen from)
                    let sgn = if high == b { 1.0 } else { -1.0 };
                    let e = Bulk {
                        x: (self.wx(x) + self.wx(nx)) / 2.0,
                        z: (self.wz(z) + self.wz(nz)) / 2.0,
                        y0: ha.min(hb),
                        y1: ha.max(hb),
                        rot: if dx != 0 {
                            sgn * PI / 2.0
                        } else if sgn > 0.0 {
                            0.0
                        } else {
                            PI
                        },
                    };
                    let i = *bi.entry(key.clone()).or_insert_with(|| {
                        bulk.push((key, vec![]));
                        bulk.len() - 1
                    });
                    bulk[i].1.push(e);
                }
            }
        }
        let geo = self.unit_plane_geo.clone();
        for (key, list) in bulk {
            let mat = self.arch_mat(&key);
            self.add_instanced(&geo, &mat, &list, &|e: &Bulk| {
                let q = Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), e.rot);
                Mat4::compose(&Vec3::new(e.x, (e.y0 + e.y1) / 2.0, e.z), &q, &Vec3::new(CELL, e.y1 - e.y0, 1.0))
            });
        }
    }

    /// Tile (`x`, `z`) has an open tile beside it (4-neighbours)
    fn touches_open(&self, x: i32, z: i32) -> bool {
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|&(dx, dz)| self.in_grid(x + dx, z + dz) && self.tiles[self.t_idx(x + dx, z + dz)] == 0)
    }

    /// One instanced unit box per archgen solid
    pub fn build_walls(&mut self) {
        let Some(s) = self.solids.take() else { return };
        let mut groups: Vec<(String, Vec<Mat4>)> = vec![];
        let mut gi: HashMap<String, usize> = HashMap::new();
        let (w, h) = (self.w as f64, self.h as f64);
        let draw = |b: &[f64; 6]| {
            let (x0, x1) = ((b[0] - w / 2.0) * CELL, (b[2] - w / 2.0) * CELL);
            let (z0, z1) = ((b[1] - h / 2.0) * CELL, (b[3] - h / 2.0) * CELL);
            Mat4::compose(
                &Vec3::new((x0 + x1) / 2.0, (b[4] + b[5]) / 2.0, (z0 + z1) / 2.0),
                &Quat::IDENTITY,
                &Vec3::new(0.01f64.max(x1 - x0), 0.01f64.max(b[5] - b[4]), 0.01f64.max(z1 - z0)),
            )
        };
        // a part of a leaning wall: its centre where the wall's turn takes it, turned by `phi` (from +x toward +z)
        let turned = |b: &[f64; 6], at: (f64, f64), phi: f64| {
            Mat4::compose(
                &Vec3::new((at.0 - w / 2.0) * CELL, (b[4] + b[5]) / 2.0, (at.1 - h / 2.0) * CELL),
                &Quat::from_axis_angle(&Vec3::new(0.0, 1.0, 0.0), -phi),
                &Vec3::new((b[2] - b[0]) * CELL, b[5] - b[4], (b[3] - b[1]) * CELL),
            )
        };
        let mut put = |key: String, m: Mat4| {
            let i = *gi.entry(key.clone()).or_insert_with(|| {
                groups.push((key, vec![]));
                groups.len() - 1
            });
            groups[i].1.push(m);
        };
        // the windows cut their openings out of what is drawn (`core_props::window`;
        // the solids, what you walk into, stay whole)
        let cuts = self.window_cut_boxes();
        let to_world =
            |b: &[f64; 6]| [(b[0] - w / 2.0) * CELL, b[4], (b[1] - h / 2.0) * CELL, (b[2] - w / 2.0) * CELL, b[5], (b[3] - h / 2.0) * CELL];
        let to_tile =
            |a: &[f64; 6]| [a[0] / CELL + w / 2.0, a[2] / CELL + h / 2.0, a[3] / CELL + w / 2.0, a[5] / CELL + h / 2.0, a[1], a[4]];
        for b in 0..s.count {
            for (key, part) in self.wall_box_parts(&s, b) {
                if cuts.is_empty() {
                    put(key, draw(&part));
                    continue;
                }
                let mut pieces = vec![to_world(&part)];
                for c in &cuts {
                    pieces = pieces.iter().flat_map(|p| crate::core_props::window::box_minus(p, c)).collect();
                }
                // wallpaper is laid up a wall to its top (`Patch::ArchUV`):
                // a piece under a window on a wall taller than the paper's
                // own height keeps its wall's top, so its skirting runs on
                let top = part[5];
                for p in pieces {
                    let k = if key.starts_with("wp:") && p[4] < top - 1e-6 && top > WALL_H + 1e-6 {
                        format!("{key}@{top:.3}")
                    } else {
                        key.clone()
                    };
                    put(k, draw(&to_tile(&p)));
                }
            }
        }
        // the partitions that lean: what they were made of, turned
        for wall in &self.angled {
            for &(owner, bx) in &wall.parts {
                for (key, part) in self.box_parts(bx, owner, crate::level::archgen::BOX_WALL) {
                    put(key, turned(&part, wall.turn((part[0] + part[2]) / 2.0, (part[1] + part[3]) / 2.0), wall.phi()));
                }
            }
        }
        // the writing planned on the walls, baked into the pieces it is on
        crate::core_props::graffiti::bake(self, &s, &cuts);
        let geo = self.unit_box_geo.clone();
        self.solids = Some(s);
        for (key, list) in groups {
            let mat = self.arch_mat(&key);
            // (each piece a little its own tone, as the floor tiles are)
            self.add_instanced_tinted(&geo, &mat, &list, &|m: &Mat4| *m, Some(&Self::surface_tint_at));
        }
    }

    /// Ceiling fixtures follow the local ceiling; under a tall slab the tubes
    /// hang on rods, a high-bay on its stem (`world::lamps`). Each kind's
    /// glass is one instanced mesh (`Game::lamp_meshes`), made here, once the
    /// floor has settled: a bulkhead within reach of a door the layout made
    /// is a tube instead (a caged lamp over a door is a cell's)
    pub fn lay_panels(&mut self) {
        use crate::world::lamps::{self, BULKHEAD_DROP, CAGE_CLEAR_OF_DOORS, HIGH_BAY_DROP};
        if self.panels.is_empty() || !self.lamp_meshes.is_empty() {
            return;
        }
        let doors: Vec<(f64, f64)> =
            self.layout_things.iter().filter(|t| t.asset.ends_with("_door") || t.asset.ends_with("_doors")).map(|t| (t.x, t.z)).collect();
        for i in 0..self.panels.len() {
            let (wx, wz, kind) = (self.panels[i].wx, self.panels[i].wz, self.panels[i].kind);
            let t = self.t_idx(self.tx(wx), self.tz(wz));
            let ceil = self.tile_ceil[t] as f64;
            let papered = self.region_info[self.region_map[t] as usize].flags & RF_MOSS != 0;
            let tube = match kind {
                Lamp::Bulkhead => doors.iter().any(|&(x, z)| (wx - x).dhypot(wz - z) < CAGE_CLEAR_OF_DOORS),
                // only under a tall bare slab: where moss has papered the
                // hall with tiles and carpet, or its ceiling is too low to
                // hang one, a high-bay has no person's reason (the playtest:
                // "a warehouse lamp under a low tiled lobby ceiling")
                Lamp::HighBay => papered || ceil <= FIXTURE_HANG + 0.9,
                Lamp::Tube => false,
            };
            if tube {
                self.panels[i].kind = Lamp::Tube;
            }
        }
        // each held to its rules (`assets/src/props/high_bay/`, `bulkhead/`):
        // one they refuse is a tube
        for i in 0..self.panels.len() {
            let asset = match self.panels[i].kind {
                Lamp::HighBay => "high_bay",
                Lamp::Bulkhead => "bulkhead",
                Lamp::Tube => continue,
            };
            let (x, z) = (self.panels[i].wx, self.panels[i].wz);
            if self.place_by_layout(asset, "lamp", x, z).is_none() {
                self.panels[i].kind = Lamp::Tube;
            }
        }
        // one glass mesh a kind present, in a fixed order
        let kinds: Vec<Lamp> =
            [Lamp::Tube, Lamp::HighBay, Lamp::Bulkhead].into_iter().filter(|k| self.panels.iter().any(|p| p.kind == *k)).collect();
        let white = Color::white();
        let mut rods: Vec<(f64, f64, f64, f64, f64)> = vec![];
        // a vault's lamps hang on cords from its arch (`world::vaults`)
        let mut cords: Vec<Mat4> = vec![];
        let mut bodies: Vec<(Lamp, Mat4)> = vec![];
        for (mi, &kind) in kinds.iter().enumerate() {
            let ids: Vec<usize> = (0..self.panels.len()).filter(|&i| self.panels[i].kind == kind).collect();
            let gm = match lamps::parts(kind) {
                None => instanced_mesh(&self.panel_geo, basic_mat!({ map: &self.tex.light_tex }), ids.len()),
                Some((_, glass)) => {
                    let geo = crate::assets::props::prop_part_as_modelled(glass).unwrap_or_else(|| panic!("no prop part {glass}"));
                    instanced_mesh(&geo, basic_mat!({ color: lamps::glass_hex(kind) }), ids.len())
                }
            };
            for (inst, &i) in ids.iter().enumerate() {
                let (pwx, pwz) = (self.panels[i].wx, self.panels[i].wz);
                let t = self.t_idx(self.tx(pwx), self.tz(pwz));
                let ceil = self.tile_ceil[t] as f64;
                // under a vault's arch: the arch's height above it, the way
                // its draught leans, its gallery's axis
                let under_arch = if kind == Lamp::HighBay {
                    self.vault_at(pwx, pwz).map(|(v, a)| (a.y_at(if a.along_x { pwz - a.mid } else { pwx - a.mid }), v.toward, a.along_x))
                } else {
                    None
                };
                let p = &mut self.panels[i];
                p.mesh = mi;
                p.inst = inst;
                p.f.insert("ceil".into(), ceil);
                let m = match kind {
                    Lamp::Tube => {
                        p.y = if ceil > FIXTURE_HANG + 0.3 { FIXTURE_HANG } else { ceil };
                        if p.y < ceil - 0.05 {
                            for s in [-0.8, 0.8] {
                                rods.push((p.wx + s, p.wz, p.y, ceil, 0.025));
                            }
                        }
                        let mut m = Mat4::IDENTITY;
                        m.make_translation(p.wx, p.y - 0.04, p.wz);
                        m
                    }
                    Lamp::HighBay if under_arch.is_some() => {
                        // hung on a cord from the arch, a metre of it at
                        // least, leaning with the draught toward the closed
                        // end: the lamp moved to where it hangs
                        let (anchor, toward, along_x) = under_arch.unwrap_or_default();
                        let len = anchor - (FIXTURE_HANG + 0.66).min(anchor - 1.0);
                        let lean = toward.map_or(0.0, |s| s * crate::world::vaults::LEAN);
                        let off = len * lean.dsin();
                        let hook = anchor - len * lean.dcos();
                        let (ax, az) = (p.wx, p.wz);
                        if along_x {
                            p.wx += off;
                        } else {
                            p.wz += off;
                        }
                        let q = if along_x {
                            Quat::from_axis_angle(&Vec3::new(0.0, 0.0, 1.0), lean)
                        } else {
                            Quat::from_axis_angle(&Vec3::new(1.0, 0.0, 0.0), -lean)
                        };
                        cords.push(Mat4::compose(
                            &Vec3::new((ax + p.wx) / 2.0, (anchor + hook) / 2.0, (az + p.wz) / 2.0),
                            &q,
                            &Vec3::new(0.012, len, 0.012),
                        ));
                        p.y = hook - HIGH_BAY_DROP;
                        Mat4::compose(&Vec3::new(p.wx, hook, p.wz), &q, &Vec3::new(1.0, 1.0, 1.0))
                    }
                    Lamp::HighBay => {
                        // its rim where a hung tube would be, its hook above
                        // on a conduit stem to the slab
                        let hook = if ceil > FIXTURE_HANG + 0.9 { FIXTURE_HANG + 0.66 } else { ceil };
                        if hook < ceil - 0.05 {
                            rods.push((p.wx, p.wz, hook, ceil, 0.021));
                        }
                        p.y = hook - HIGH_BAY_DROP;
                        let mut m = Mat4::IDENTITY;
                        m.make_translation(p.wx, hook, p.wz);
                        m
                    }
                    Lamp::Bulkhead => {
                        p.y = ceil - BULKHEAD_DROP;
                        let mut m = Mat4::IDENTITY;
                        m.make_translation(p.wx, ceil, p.wz);
                        m
                    }
                };
                p.h_boost = (1f64.max(p.y / WALL_H)).dpowf(1.35);
                gm.set_matrix_at(inst, &m);
                gm.set_color_at(inst, &white);
                if kind != Lamp::Tube {
                    bodies.push((kind, m));
                }
            }
            self.world.add(&gm);
            self.lamp_meshes.push(gm);
        }
        // the fittings: a high-bay's housing and reflector, a bulkhead's
        // canopy and guard
        for kind in [Lamp::HighBay, Lamp::Bulkhead] {
            let list: Vec<Mat4> = bodies.iter().filter(|(k, _)| *k == kind).map(|(_, m)| *m).collect();
            let Some((body, _)) = lamps::parts(kind) else { continue };
            if list.is_empty() {
                continue;
            }
            let geo = crate::assets::props::prop_part_as_modelled(body).unwrap_or_else(|| panic!("no prop part {body}"));
            let mat = match kind {
                // spun aluminium, dulled
                // (spun aluminium dulled: the brush of its coat, the grime
                // of its rim — the tour's plain detector found the housings
                // one flat colour)
                Lamp::HighBay => crate::visuals::textures::painted_steel_phong(0x8e8f8c, 0x5a5a58, 30),
                // cast aluminium painted grey, and its guard
                _ => lambert!({ color: 0x55574f }),
            };
            self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
        }
        // a vault's lamps' cords: a black flex
        if !cords.is_empty() {
            let geo = self.unit_box_geo.clone();
            let flex = lambert!({ color: 0x1e1e1c });
            self.add_instanced(&geo, &flex, &cords, &|m: &Mat4| *m);
        }
        // the hanger rods and stems
        let geo = self.unit_box_geo.clone();
        // fresh each level: a shared material would carry the previous
        // floor's settled wear onto these rods
        let mat = crate::visuals::textures::painted_steel(0x3d4249);
        self.add_instanced(&geo, &mat, &rods, &|&(x, z, y0, y1, w): &(f64, f64, f64, f64, f64)| {
            Mat4::compose(&Vec3::new(x, (y0 + y1) / 2.0, z), &Quat::IDENTITY, &Vec3::new(w, y1 - y0, w))
        });
    }

    /// Scenery that never moves stops updating its matrix
    pub fn freeze_static(&mut self) {
        let mut n = 0usize;
        if self.has_flag("nofreeze") {
            return;
        }
        for o in self.world.children() {
            {
                let u = &o.r().user;
                if !(u.static_prop || u.arch) {
                    continue;
                }
            }
            o.traverse(&mut |c: &Obj| {
                c.update_matrix();
                c.set_matrix_auto_update(false);
                n += 1;
            });
        }
        self.build_profile.insert("frozen".into(), n as f64);
    }
}

// ------------------------------------------------------------ level teardown
/// The geometries, materials and textures a tree uses (see
/// [`collect_resources`]). Holding them keeps them alive; they are freed by
/// refcount once these drop.
#[derive(Default)]
pub struct Resources {
    pub geo: Vec<Geo>,
    pub mat: Vec<Mat>,
    pub tex: Vec<Tex>,
    geo_ids: HashSet<u64>,
    mat_ids: HashSet<u64>,
    tex_ids: HashSet<u64>,
}
impl Resources {
    pub fn add_geo(&mut self, g: &Geo) {
        if self.geo_ids.insert(g.id()) {
            self.geo.push(g.clone());
        }
    }
    pub fn add_tex(&mut self, t: &Tex) {
        if self.tex_ids.insert(t.id()) {
            self.tex.push(t.clone());
        }
    }
    pub fn add_mat(&mut self, m: &Mat) {
        if self.mat_ids.insert(m.id()) {
            self.mat.push(m.clone());
        }
        // every texture-valued property of the material
        let ts: Vec<Tex> = {
            let r = m.r();
            [&r.map, &r.alpha_map, &r.bump_map, &r.emissive_map].into_iter().flatten().cloned().collect()
        };
        for t in ts {
            self.add_tex(&t);
        }
    }
    pub fn has_geo(&self, g: &Geo) -> bool {
        self.geo_ids.contains(&g.id())
    }
    pub fn has_mat(&self, m: &Mat) -> bool {
        self.mat_ids.contains(&m.id())
    }
    pub fn has_tex(&self, t: &Tex) -> bool {
        self.tex_ids.contains(&t.id())
    }
}
impl std::fmt::Debug for Resources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Resources({} geo, {} mat, {} tex)", self.geo.len(), self.mat.len(), self.tex.len())
    }
}
pub fn collect_resources(root: &Obj, out: &mut Resources) {
    root.traverse(&mut |o: &Obj| {
        if let Some(g) = o.try_geo() {
            out.add_geo(&g);
        }
        for m in o.mats() {
            out.add_mat(&m);
        }
        // Points / Sprite / Line materials (kept in the node kind, not in `mats()`)
        let extra: Option<Mat> = {
            let n = o.r();
            match &n.kind {
                Kind::Points { mat, .. } | Kind::Sprite { mat, .. } | Kind::Line { mat, .. } => Some(mat.clone()),
                _ => None,
            }
        };
        if let Some(m) = extra {
            out.add_mat(&m);
        }
    });
}

impl Game {
    /// Free what the last level used. The
    /// last level's resources are held in `pending_dispose` until the new
    /// level is up; anything the live scene no
    /// longer references is counted in `dispose_stats` and released here (the
    /// renderer's GPU caches drop their copies on their own sweep, by weak ref).
    pub fn dispose_unused(&mut self) {
        let Some(old) = self.pending_dispose.take() else { return };
        if self.has_flag("nodispose") {
            return;
        } // debug: #nodispose keeps them alive by not disposing
        let mut live = Resources::default();
        collect_resources(&self.scene, &mut live);
        // shared resources that may be temporarily unreferenced
        for g in [&self.floor_tile_geo, &self.ceil_tile_geo, &self.unit_box_geo, &self.unit_plane_geo, &self.panel_geo, &self.wall_geo] {
            live.add_geo(g);
        }
        #[expect(clippy::iter_over_hash_type, reason = "fills a set of the materials kept alive: the order changes nothing")]
        for m in self.arch_mats.values() {
            live.add_mat(m);
        }
        for m in self.floor_mats.iter().chain(self.ceil_mats.iter()).chain(self.wall_mats.iter()) {
            live.add_mat(m);
        }
        for g in &old.geo {
            if !live.has_geo(g) {
                g.dispose();
                self.dispose_stats[0] += 1;
            }
        }
        for m in &old.mat {
            if !live.has_mat(m) {
                self.dispose_stats[1] += 1;
            }
        }
        for t in &old.tex {
            if !live.has_tex(t) {
                t.dispose();
                self.dispose_stats[2] += 1;
            }
        }
        drop(old);
    }
    /// Asks the renderer to compile every shader program the level needs
    /// and upload its textures (the app does it before the next frame).
    pub fn warm_up_gpu(&mut self) {
        self.want_warm_up = true;
    }

    /// The instancing chunk (10 x 10 tiles) world point (x, z) is in, as an
    /// id: `floor(tx / 10) * 64 + floor(tz / 10)`
    pub fn chunk_of(&self, x: f64, z: f64) -> i64 {
        let (w, h) = (self.w as f64, self.h as f64);
        ((x / CELL + w / 2.0).floor() / 10.0).floor() as i64 * 64 + ((z / CELL + h / 2.0).floor() / 10.0).floor() as i64
    }

    // ------------------------------------------------------------ prop draw distance
    pub fn build_prop_cull(&mut self) {
        self.prop_cull.list.clear();
        self.prop_cull.shadows_of.clear();
        self.prop_cull.t = 0.0;
        self.prop_cull_xz.clear();
        if self.has_flag("nocull") {
            return;
        }
        for o in self.world.children() {
            {
                let u = &o.r().user;
                if !(u.placer.as_deref().is_some_and(|s| !s.is_empty()) || u.instanced) {
                    continue;
                }
            }
            if o.is_light() {
                continue;
            }
            let mut light = false;
            o.traverse(&mut |c: &Obj| {
                if c.is_light() {
                    light = true;
                }
            });
            if light {
                continue;
            }
            let sph = if o.is_instanced() {
                instanced_bounding_sphere(&o)
            } else {
                let mut b = Box3::default();
                b.set_from_object(&o);
                if b.is_empty() {
                    continue;
                }
                b.get_bounding_sphere()
            };
            self.prop_cull.list.push((o.clone(), sph.radius));
            self.prop_cull_xz.push((sph.center.x, sph.center.z));
        }
        // each thing's contact shadows go with it (a thing the instancing
        // took apart keeps its shadow, as its instances are kept)
        let at: HashMap<Obj, usize> = self.prop_cull.list.iter().enumerate().map(|(i, (o, _))| (o.clone(), i)).collect();
        self.prop_cull.shadows_of = vec![vec![]; self.prop_cull.list.len()];
        for (c, ch) in self.prop_cull.shadows.iter().enumerate() {
            for (k, slot) in ch.slots.iter().enumerate() {
                if let Some(&i) = at.get(&slot.owner) {
                    self.prop_cull.shadows_of[i].push((c, k));
                }
            }
        }
    }
    /// Hide props past their draw distance, a few times a second
    pub fn update_prop_cull(&mut self, dt: f64) {
        if self.prop_cull.list.is_empty() {
            return;
        }
        self.prop_cull.t -= dt;
        if self.prop_cull.t > 0.0 {
            return;
        }
        self.prop_cull.t = 0.2;
        // screen-size culling: radius r spans ~1100·r/d px at 720p; below ~6 px it goes
        let cap = if self.level_scp.as_deref() == Some("store") { PROP_FAR_STORE } else { self.camera.camera().far };
        let cp = self.camera.pos();
        let mut hidden = 0;
        let pc = &mut self.prop_cull;
        let mut redo: Vec<usize> = vec![];
        for (i, (o, r)) in pc.list.iter().enumerate() {
            let (x, z) = self.prop_cull_xz[i];
            let d = crate::base::numeric::hypot2(x - cp.x, z - cp.z) - r;
            let vis = d < cap.min((PROP_FAR * 0.4).max(190.0 * r));
            // the cull's own flag: what the game hid (a pickup taken) stays
            // hidden, whatever the distance (GitHub issue #12)
            if o.culled() == vis {
                o.set_culled(!vis);
            }
            if !vis {
                hidden += 1;
            }
            // its contact shadows with it, and gone with it when the game
            // hides it
            let shown = vis && o.visible();
            for &(c, k) in &pc.shadows_of[i] {
                let slot = &mut pc.shadows[c].slots[k];
                if slot.shown != shown {
                    slot.shown = shown;
                    if !redo.contains(&c) {
                        redo.push(c);
                    }
                }
            }
        }
        pc.hidden = hidden;
        // a chunk's shadows drawn: its index without the hidden things' runs
        for c in redo {
            let ch = &pc.shadows[c];
            let idx: Vec<u32> = ch
                .slots
                .iter()
                .filter(|s| s.shown)
                .flat_map(|s| ch.index[s.start as usize..(s.start + s.len) as usize].iter().copied())
                .collect();
            // (an empty index would draw the vertices unindexed)
            ch.mesh.set_visible(!idx.is_empty());
            if !idx.is_empty() {
                ch.mesh.geo().set_index(idx);
            }
        }
    }
}

/// Bounding sphere of an instanced mesh (local space): the union of the
/// geometry's sphere under every instance matrix
pub fn instanced_bounding_sphere(o: &Obj) -> Sphere {
    let gs = o.geo().bounding_sphere();
    let mut out = Sphere { center: Vec3::ZERO, radius: -1.0 };
    for i in 0..o.instance_count() {
        let mut s = gs;
        s.apply_matrix4(&o.get_matrix_at(i));
        sphere_union(&mut out, &s);
    }
    out
}
/// Grows sphere `a` to enclose sphere `s` (an empty sphere has radius < 0).
pub fn sphere_union(a: &mut Sphere, s: &Sphere) {
    if s.radius < 0.0 {
        return;
    }
    if a.radius < 0.0 {
        *a = *s;
        return;
    }
    if a.center == s.center {
        a.radius = a.radius.max(s.radius);
        return;
    }
    // the centre offset scaled to length r: normalize (× 1/(len, or 1 if 0)) then × r
    let v = s.center - a.center;
    let l = v.length();
    let v2 = v * (1.0 / if l == 0.0 { 1.0 } else { l }) * s.radius;
    sphere_expand_by_point(a, &(s.center + v2));
    sphere_expand_by_point(a, &(s.center - v2));
}
/// Grows sphere `a` to enclose point `p` (an empty sphere becomes the point).
pub fn sphere_expand_by_point(a: &mut Sphere, p: &Vec3) {
    if a.radius < 0.0 {
        a.center = *p;
        a.radius = 0.0;
        return;
    }
    let v1 = *p - a.center;
    let l2 = v1.length_sq();
    if l2 > a.radius * a.radius {
        let l = l2.sqrt();
        let delta = (l - a.radius) * 0.5;
        a.center += v1 * (delta / l);
        a.radius += delta;
    }
}

#[cfg(test)]
mod tests {
    use super::surface_tint;

    #[test]
    fn a_surface_s_tint_is_its_place_s_and_a_few_parts_in_a_hundred() {
        // (the same every run, whatever was built before it: a hash, no stream)
        let a = surface_tint(12.3, -45.6, 7.0);
        let b = surface_tint(12.3, -45.6, 7.0);
        assert_eq!((a.r, a.g, a.b), (b.r, b.g, b.b));
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in 0..400 {
            for j in 0..400 {
                let x = (i as f64 - 200.0) * 0.37 - 58.0;
                let z = (j as f64 - 200.0) * 0.41 - 58.0;
                let t = surface_tint(x, z, 15.0).r;
                lo = lo.min(t);
                hi = hi.max(t);
                // (and grey: a tint, not a colour)
                assert!((surface_tint(x, z, 15.0).r - surface_tint(x, z, 15.0).g).abs() < 1e-9);
            }
        }
        assert!((0.96..1.04).contains(&lo) && (0.96..1.04).contains(&hi), "{lo} {hi}");
        // (a tone that drifts: a tile's neighbours sit close to it)
        let t0 = surface_tint(3.0, 3.0, 15.0).r;
        let t1 = surface_tint(7.0, 3.0, 15.0).r;
        assert!((t0 - t1).abs() < 0.035, "{t0} {t1}");
    }
}
