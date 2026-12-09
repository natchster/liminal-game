//! A tiny PNG encoder (RGBA8) for screenshots and texture dumps.

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 };
        }
        table[i as usize] = c;
    }
    let mut c = 0xFFFFFFFFu32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
    }
    c ^ 0xFFFFFFFF
}
fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut c = kind.to_vec();
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend_from_slice(&crc32(&c).to_be_bytes());
}
/// Encode RGBA8 rows (top-down) as a PNG file, deflated as far as `level`
/// (0–10) asks.
pub fn encode_rgba_at(w: u32, h: u32, rgba: &[u8], level: u8) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w as usize * 4 + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgba[y * w as usize * 4..(y + 1) * w as usize * 4]);
    }
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&raw, level);
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = vec![];
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}
/// Encode RGBA8 rows (top-down) as a PNG file.
pub fn encode_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    encode_rgba_at(w, h, rgba, 6)
}

/// The compression a tool's frames are written at: the shots, masks and
/// sheets that a detector or a review reads back pixel by pixel. Deflating is
/// half of what a `--shots-at` run spends on a frame (review 3), and such a
/// file is written once and read by a machine: the same pixels in a larger
/// file, sooner.
pub const FAST: u8 = 1;

/// Write a PNG for a person (a screenshot, a golden frame).
pub fn write_rgba(path: &str, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, encode_rgba(w, h, rgba))
}

/// [`write_rgba`] at [`FAST`]: a tool's frame.
pub fn write_rgba_fast(path: &str, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, encode_rgba_at(w, h, rgba, FAST))
}
