//! The contact sheet: rendered frames composed into one image, fixed-size
//! cells, each frame letterboxed into its cell with a 2x2 box downsample.

use engine::gfx::ImageRgba;

/// Compose `images` into a sheet of `cols` columns of `cell_w` x `cell_h`
/// cells with `pad` pixels between and around them, on a dark ground.
pub fn contact_sheet(images: &[impl std::borrow::Borrow<ImageRgba>], cols: usize, cell_w: u32, cell_h: u32, pad: u32) -> ImageRgba {
    let n = images.len();
    let cols = cols.max(1).min(n.max(1));
    let rows = n.div_ceil(cols);
    let sheet_w = pad + cols as u32 * (cell_w + pad);
    let sheet_h = pad + rows as u32 * (cell_h + pad);
    let mut data = vec![0u8; (sheet_w * sheet_h * 4) as usize];
    for px in data.as_chunks_mut::<4>().0 {
        px[0] = 13;
        px[1] = 14;
        px[2] = 17;
        px[3] = 255;
    }
    for (i, img) in images.iter().enumerate() {
        let img = img.borrow();
        let cx = pad + (i % cols) as u32 * (cell_w + pad);
        let cy = pad + (i / cols) as u32 * (cell_h + pad);
        // fit preserving aspect ratio
        let scale = (cell_w as f32 / img.width as f32).min(cell_h as f32 / img.height as f32);
        let dw = ((img.width as f32 * scale).round() as u32).clamp(1, cell_w);
        let dh = ((img.height as f32 * scale).round() as u32).clamp(1, cell_h);
        let ox = cx + (cell_w - dw) / 2;
        let oy = cy + (cell_h - dh) / 2;
        for y in 0..dh {
            for x in 0..dw {
                let sx = ((x as f32 + 0.5) / dw as f32 * img.width as f32).clamp(0.5, img.width as f32 - 0.5) as i32;
                let sy = ((y as f32 + 0.5) / dh as f32 * img.height as f32).clamp(0.5, img.height as f32 - 0.5) as i32;
                let (mut r, mut g, mut b) = (0u32, 0u32, 0u32);
                for (dy, dx) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
                    let px = (sx + dx).clamp(0, img.width as i32 - 1) as u32;
                    let py = (sy + dy).clamp(0, img.height as i32 - 1) as u32;
                    let o = ((py * img.width + px) * 4) as usize;
                    r += img.data[o] as u32;
                    g += img.data[o + 1] as u32;
                    b += img.data[o + 2] as u32;
                }
                let o = (((oy + y) * sheet_w + (ox + x)) * 4) as usize;
                data[o] = (r / 4) as u8;
                data[o + 1] = (g / 4) as u8;
                data[o + 2] = (b / 4) as u8;
                data[o + 3] = 255;
            }
        }
    }
    ImageRgba { width: sheet_w, height: sheet_h, data }
}
