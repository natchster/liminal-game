//! A face atlas: photographed tile faces (ambientCG's, each its own light
//! divided out by the game's texture scripts), 128 px square in a grid, read
//! from a PNG embedded in the set. A set tiles its walls from these instead of
//! a flat colour, so every tile wears a real glaze — its clouding, its pits,
//! its tiny scratches — under the set's own grout, height and wear.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

pub struct Atlas {
    pub cols: usize,
    pub rows: usize,
    pub tile: usize,
    /// sRGB bytes, row-major, the grid of faces
    pub data: Vec<u8>,
}

impl Atlas {
    pub fn faces(&self) -> usize {
        self.cols * self.rows
    }

    /// The face `k`: sRGB bytes, `tile * tile * 3`, row-major.
    pub fn face(&self, k: usize) -> Vec<u8> {
        let t = self.tile;
        let (cx, cy) = (k % self.cols, k / self.cols);
        let mut out = Vec::with_capacity(t * t * 3);
        for y in 0..t {
            let row = ((cy * t + y) * self.cols * t + cx * t) * 3;
            out.extend_from_slice(&self.data[row..row + t * 3]);
        }
        out
    }

    /// The atlas in `bytes` (a PNG the set embedded), decoded once and kept.
    pub fn get(bytes: &'static [u8]) -> Arc<Atlas> {
        static CACHE: OnceLock<Mutex<HashMap<(usize, usize), Arc<Atlas>>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let key = (bytes.as_ptr() as usize, bytes.len());
        if let Some(a) = cache.lock().unwrap().get(&key) {
            return a.clone();
        }
        let a = Arc::new(Atlas::decode(bytes).unwrap_or_else(|e| panic!("a face atlas could not be read: {e}")));
        cache.lock().unwrap().insert(key, a.clone());
        a
    }

    fn decode(bytes: &[u8]) -> Result<Atlas, String> {
        let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
        d.set_transformations(png::Transformations::EXPAND);
        let mut r = d.read_info().map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; r.output_buffer_size().ok_or("a size")?];
        let info = r.next_frame(&mut buf).map_err(|e| e.to_string())?;
        let (w, h) = (info.width as usize, info.height as usize);
        let ch = match info.color_type {
            png::ColorType::Rgb => 3,
            png::ColorType::Rgba => 4,
            png::ColorType::Grayscale => 1,
            png::ColorType::GrayscaleAlpha => 2,
            _ => return Err("a colour type".into()),
        };
        let tile = 128;
        if w % tile != 0 || h % tile != 0 {
            return Err(format!("{w}x{h} is not a grid of {tile} px faces"));
        }
        let mut data = Vec::with_capacity(w * h * 3);
        for px in buf[..w * h * ch].chunks_exact(ch) {
            let (r, g, b) = match ch {
                1 => (px[0], px[0], px[0]),
                2 => (px[0], px[0], px[0]),
                _ => (px[0], px[1], px[2]),
            };
            data.extend_from_slice(&[r, g, b]);
        }
        Ok(Atlas { cols: w / tile, rows: h / tile, tile, data })
    }
}
