//! What the place is made of, embedded as the game embeds its own assets:
//! the set file (`assets/set.bin`, written by `assets/src/jahamun/set.py`)
//! and its photographed surfaces (`assets/textures/`, written by
//! `assets/src/jahamun/textures.py` from CC0 photographs listed with their
//! SHA-1 in `assets/src/jahamun/sources.json`).

use engine::prelude::*;

/// The set file: the manifest and the meshes, deflated.
pub const SET: &[u8] = include_bytes!("../assets/set.bin");

/// Every photograph and gloss mask, by its file name.
const TEXTURES: &[(&str, &[u8])] = &[
    ("floor.jpg", include_bytes!("../assets/textures/floor.jpg")),
    ("floor_gloss.jpg", include_bytes!("../assets/textures/floor_gloss.jpg")),
    ("paint.jpg", include_bytes!("../assets/textures/paint.jpg")),
    ("panel.jpg", include_bytes!("../assets/textures/panel.jpg")),
    ("plaza.jpg", include_bytes!("../assets/textures/plaza.jpg")),
    ("road.jpg", include_bytes!("../assets/textures/road.jpg")),
    ("stone.jpg", include_bytes!("../assets/textures/stone.jpg")),
    ("tile.jpg", include_bytes!("../assets/textures/tile.jpg")),
    ("tile_gloss.jpg", include_bytes!("../assets/textures/tile_gloss.jpg")),
    ("vault.jpg", include_bytes!("../assets/textures/vault.jpg")),
    // the cars' kit colormap (W16: Kenney's Car Kit, CC0)
    ("car_colormap.jpg", include_bytes!("../assets/textures/car_colormap.jpg")),
];

/// A texture's bytes (JPEG) by its file name.
pub fn texture(name: &str) -> Option<&'static [u8]> {
    TEXTURES.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}

/// The cars' modelled meshes (W16: built in the local Blender,
/// `assets/src/jahamun/cars.py`): one .bin per kind — CARM, a version, a
/// part count, then per part a 16-byte name, a vertex count, and the
/// positions, normals and uvs as f32 (non-indexed flat triangles).
pub const CAR_SEDAN: &[u8] = include_bytes!("../assets/car_sedan.bin");
pub const CAR_SUV: &[u8] = include_bytes!("../assets/car_suv.bin");
pub const CAR_TAXI: &[u8] = include_bytes!("../assets/car_taxi.bin");

pub fn car_bin(kind: &str) -> &'static [u8] {
    match kind {
        "sedan" => CAR_SEDAN,
        "suv" => CAR_SUV,
        _ => CAR_TAXI,
    }
}

/// One part of a modelled car: its name (`body`, `glass`, `tyre`, `rim`)
/// and its buffer geometry
pub struct CarPart {
    pub name: String,
    pub geo: Geo,
}

/// Decode one of the cars' .bin files into its parts.
pub fn car_parts(bin: &[u8]) -> Vec<CarPart> {
    let mut out = vec![];
    let mut at = 0usize;
    let take = |at: &mut usize, n: usize| -> &[u8] {
        let b = &bin[*at..*at + n];
        *at += n;
        b
    };
    let magic = take(&mut at, 4);
    assert_eq!(magic, b"CARM", "not a car model file");
    let version = u32::from_le_bytes(take(&mut at, 4).try_into().unwrap());
    assert_eq!(version, 3);
    let count = u32::from_le_bytes(take(&mut at, 4).try_into().unwrap()) as usize;
    for _ in 0..count {
        let name = String::from_utf8_lossy(take(&mut at, 16)).trim_end_matches('\0').to_string();
        let n = u32::from_le_bytes(take(&mut at, 4).try_into().unwrap()) as usize;
        let mut g = engine::geometry::Geometry::default();
        g.params = engine::geometry::GeoParams::Buffer;
        g.id = engine::geometry::next_id();
        let f32s = |n: usize, at: &mut usize| -> Vec<f32> {
            let b = take(at, n * 4);
            b.as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect()
        };
        g.position = f32s(n * 3, &mut at);
        g.normal = f32s(n * 3, &mut at);
        g.uv = f32s(n * 2, &mut at);
        // the flat triangles indexed (the renderer draws by index)
        g.index = Some((0..n as u32).collect());
        let geo = Geo::new();
        geo.set_position(g.position.clone());
        geo.set_normal(g.normal.clone());
        geo.set_uv(g.uv.clone());
        geo.set_index((0..n as u32).collect::<Vec<u32>>());
        geo.compute_bounding_sphere();
        out.push(CarPart { name, geo });
    }
    out
}

#[cfg(test)]
mod tests {
    /// Every file in `assets/textures/` is embedded, and nothing else is named.
    #[test]
    fn every_texture_is_embedded() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/textures");
        let mut on_disk: Vec<String> =
            std::fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        on_disk.sort();
        let mut named: Vec<String> = super::TEXTURES.iter().map(|(n, _)| n.to_string()).collect();
        named.sort();
        assert_eq!(on_disk, named);
    }
}
