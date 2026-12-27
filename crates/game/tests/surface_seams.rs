//! A photographed surface that the game repeats must meet itself at its
//! edges (`docs/design/STYLE.md`, *Surfaces*): the rooms' and the Building's
//! surfaces are photographs laid in world space, a tile every few metres,
//! and where a photograph's two edges differ - its vignette, a seam pressed
//! on one side only, a run of joint in two tones - the repeat shows a line,
//! a border of the texture every few metres (the picture's fault `tiled`, the
//! triage skill's kind: it was found on the corridor's floor, where the
//! walkway's photograph wrapped 2.2 times across a 4 m tile, its damp edge
//! against its bright one every 1.8 m). The textures are made to meet
//! (`assets/src/textures/wear.py`: the blend in `room_photo`, the seam centred
//! on the boundary in the carpet tiles, a run of joint in one tone); this
//! holds them to it, every surface the game repeats, on every axis it
//! repeats it. An axis a surface lays out once down a wall - a skirting at
//! the foot, a band at the floor, a storey's windows - is named below with
//! its reason, and is not held.
use engine::canvas::Canvas;

/// A surface's edge on one axis, and why that axis is laid out once (the
/// texture's top is never met by its bottom: the wall is shorter than the
/// repeat): (kind, the axis, the reason)
const LAID_OUT_ONCE: &[(&str, Axis, &str)] = &[
    ("wall_drywall", Axis::V, "a skirting and the foot's damp at its bottom, 5 m a repeat: taller than any room's wall"),
    ("wall_paint", Axis::V, "the same, without the skirting"),
    ("twotone", Axis::V, "its band once at the floor, 8 m a repeat: no hall is taller"),
    ("station_brick", Axis::V, "the tide line at its foot, 4.5 m a repeat: no Station wall is taller"),
    ("panel", Axis::V, "a storey's windows, 9 m a repeat: the facade's own storey"),
    // (a liner plate's own edges: the flange of one against the sheet of the
    // next, as the plates were bolted: FACILITY F8)
    ("liner", Axis::H, "the plate's flange at one edge, its sheet at the other: the joint the bolts made"),
    ("liner", Axis::V, "the same, round its arch"),
    // (the Well's facade: a storey's panels photographed, their joints the
    // photograph's own, seen across the void)
    ("panel", Axis::H, "a facade's panel joints, as the photograph caught them"),
    // (the concrete's foot is damp from the aged level, a tide line at it: the
    // wall is laid out once up its 3.2 m)
    ("wall_concrete", Axis::V, "a damp foot with its tide line from the aged level"),
    // (kept for the sets, not a zone's wall: a photograph's courses, cut at
    // its 1.2 m)
    ("wall_brick", Axis::V, "a photograph's courses, cut at the repeat: the sets' brick, not a zone's wall"),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Axis {
    H,
    V,
}

/// The first and the last `k` columns (or rows) of a surface: how far their
/// means sit apart, in levels of 255 - a seam's one-sided darkening, a border
fn edge_asymmetry(c: &Canvas, axis: Axis) -> (f64, f64) {
    let (w, h) = (c.width() as usize, c.height() as usize);
    let px = c.pixels();
    let luma = |x: usize, y: usize| -> f64 {
        let i = (y * w + x) * 4;
        (0.2126 * px[i] as f64 + 0.7152 * px[i + 1] as f64 + 0.0722 * px[i + 2] as f64) / 255.0 * 256.0
    };
    let band = |x0: usize, x1: usize, y0: usize, y1: usize| -> f64 {
        let mut s = 0.0;
        for y in y0..y1 {
            for x in x0..x1 {
                s += luma(x, y);
            }
        }
        s / ((x1 - x0) * (y1 - y0)) as f64
    };
    let k = 3;
    let asym = match axis {
        Axis::H => (band(0, k, 0, h) - band(w - k, w, 0, h)).abs(),
        Axis::V => (band(0, w, 0, k) - band(0, w, h - k, h)).abs(),
    };
    // (against the surface's own spread of light: a line shows on a flat
    // surface, and blocks of stone that only differ are no line)
    let (mut s, mut s2) = (0.0, 0.0);
    let n = (w * h / 97) as f64;
    let mut i = 0;
    while i < w * h {
        let (x, y) = (i % w, i / w);
        let v = luma(x, y);
        s += v;
        s2 += v * v;
        i += 97;
    }
    let var = (s2 / n - (s / n) * (s / n)).max(0.0);
    (asym, var.sqrt().max(1.0))
}

/// Whether an edge asymmetry is a line: more than a quarter of the surface's
/// spread of light, and more than four levels (on a flat surface two levels
/// is nothing; on a coarse one a quarter is)
fn is_a_line(asym: f64, spread: f64) -> bool {
    asym > MAX_EDGE_ASYMMETRY * spread && asym > MIN_LEVELS
}
const MIN_LEVELS: f64 = 4.0;

/// How far apart, against the surface's own contrast, the two edges of a
/// repeated surface may sit: a line at the repeat shows as an edge band
/// standing off the surface by a share of its spread (the carpet's pressed
/// seam stood 10 levels off a spread of 20, the concrete's vignette 18 off
/// 25, the tiles' grout two tones 7 off 14; what meets now is under a
/// quarter, and granite blocks that merely differ read as no line)
const MAX_EDGE_ASYMMETRY: f64 = 0.25;

fn decode(bytes: &'static [u8]) -> Canvas {
    Canvas::from_jpeg(bytes).expect("an embedded surface decodes")
}

#[test]
fn every_surface_the_game_repeats_meets_itself_at_its_edges() {
    let mut bad = vec![];
    let mut held = 0;
    for (kind, bytes, _metres) in game::visuals::photo::PHOTO_SURFACES {
        let c = decode(bytes);
        for axis in [Axis::H, Axis::V] {
            if LAID_OUT_ONCE.iter().any(|(k, a, _)| *k == kind && *a == axis) {
                continue;
            }
            held += 1;
            let (asym, spread) = edge_asymmetry(&c, axis);
            if is_a_line(asym, spread) {
                bad.push(format!("{kind} ({axis:?}): {asym:.1} levels off a spread of {spread:.0}"));
            }
        }
    }
    for (kind, files) in game::visuals::photo::ROOM_SURFACES {
        for (g, bytes) in files.iter().enumerate() {
            let c = decode(bytes);
            for axis in [Axis::H, Axis::V] {
                if LAID_OUT_ONCE.iter().any(|(k, a, _)| *k == kind && *a == axis) {
                    continue;
                }
                held += 1;
                let (asym, spread) = edge_asymmetry(&c, axis);
                if is_a_line(asym, spread) {
                    bad.push(format!("{kind}_{g} ({axis:?}): {asym:.1} levels off a spread of {spread:.0}"));
                }
            }
        }
    }
    assert!(held >= 80, "the surfaces were not all held: {held}");
    assert!(
        bad.is_empty(),
        "a surface's edges do not meet - the repeat shows a line (assets/src/textures/wear.py, build.py):\n{}",
        bad.join("\n")
    );
}
