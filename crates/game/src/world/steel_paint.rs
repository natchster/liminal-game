//! The facility's paint on its steel (`docs/plan/FACILITY.md` F11): each
//! pipe's legend in the era's scheme (ASA A13.1-1956, the developer's
//! answer; `docs/research/facility.md`, *Pipe colour codes*): a band of its
//! class's colour round the primer, its contents in words and an arrow of
//! its flow beside them, by its elbows and every 7.6 m between (25 ft); and
//! the rust and flaking paint that come where its forms meet, at a pipe's
//! scale (0.3-0.9 m at its couplings and clamps) and a rail's (at its posts'
//! feet), where F4's picture laid evenly over the forms could not show
//! (`MILESTONES.md` 16).
//!
//! Nothing here draws from the level's stream: each pipe's marks come from
//! a stream of their own (`MARK_SALT`), each picture from a seed of its own
//! (its words and its size, a bloom's kind), so a picture is the same
//! whatever was built before it.
use crate::base::rng::SplitMix64;
use crate::placers::kit::canvas_tex_opt;
use crate::prelude::*;
use crate::visuals::prop_look::settle_material;
use engine::canvas::Canvas;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// The marks' own stream (`SplitMix64`), apart from the runs' geometry
pub const MARK_SALT: u64 = 0x1E6E_D0B4_A3C5_7F21;
/// A legend's band stands this far off its pipe (over the material lint's
/// coplanar `COPLANAR`, 2 mm: painted on, as a wrap marker is)
pub const BAND_OFF: f64 = 0.003;
/// Straight runs between legends (ASA A13.1: every 25 to 50 ft; the
/// nearer, as a plant's maintenance would)
pub const LEGEND_EVERY: f64 = 7.6;
/// A band clear of a joint or a clamp by this much each side
const CLEAR: f64 = 0.06;

/// A pipe's class under the era's scheme, and its band's colours
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Class {
    /// F: fire protection
    Fire,
    /// D: dangerous
    Dangerous,
    /// S: safe
    Safe,
    /// P: protective ("when required": gases piped to neutralise fumes;
    /// none of the plant's runs carries one)
    Protective,
}

impl Class {
    /// Its band and its letters, the safety colours (ANSI Z53.1's centroids,
    /// `docs/research/facility.md`) dulled by their years and their dust
    pub fn colours(self) -> (&'static str, &'static str) {
        match self {
            Class::Fire => ("#94302a", "#d6d2c4"),
            Class::Dangerous => ("#bd9f3a", "#24211b"),
            Class::Safe => ("#3a6a52", "#d6d2c4"),
            Class::Protective => ("#2f5683", "#d6d2c4"),
        }
    }
}

/// What a pipe carries: its words (never a number, a way or a level: rule
/// 6) and its class
#[derive(Clone, Copy, Debug)]
pub struct Service {
    pub words: &'static str,
    pub class: Class,
}

const fn s(words: &'static str, class: Class) -> Service {
    Service { words, class }
}

/// What a run's 4 in main carries (a plant's mains: its cooling, its
/// steam, its fuel and its fire protection; nothing to drink: the rooms'
/// one drink is the almond water)
pub const MAINS: [Service; 7] = [
    s("CHILLED WATER", Class::Safe),
    s("CONDENSER WATER", Class::Safe),
    s("STEAM", Class::Dangerous),
    s("DIESEL FUEL", Class::Dangerous),
    s("LUBE OIL", Class::Dangerous),
    s("FIRE PROTECTION WATER", Class::Fire),
    s("COMPRESSED AIR", Class::Safe),
];
/// What its 2 in line carries
pub const LINES: [Service; 6] = [
    s("COMPRESSED AIR", Class::Safe),
    s("CONDENSATE", Class::Safe),
    s("HYDRAULIC OIL", Class::Dangerous),
    s("DIESEL FUEL", Class::Dangerous),
    s("NITROGEN", Class::Safe),
    s("CARBON DIOXIDE", Class::Fire),
];

/// The band's least length and its letters' height by the pipe's outside
/// diameter, metres: the colour field of A13.1's later table (8 in to a 2 in
/// pipe, 12 in to 2 1/2-6 in) and the era's letters (MIL-STD-101B, 1970: 3/4
/// in to 1 1/2-3 1/2 in, 1 1/4 in to 3 1/2-6 in; `docs/research/facility.md`,
/// *Pipe marking of the era*)
pub fn legend_size(r: f64) -> (f64, f64) {
    let od_in = 2.0 * r / 0.0254;
    if od_in <= 2.4 {
        (0.203, 0.019)
    } else if od_in <= 6.7 {
        (0.305, 0.032)
    } else {
        (0.61, 0.064)
    }
}

/// One straight pipe laid by a run, in world metres: its axis from
/// `origin` along `u` (a unit, level), `n` across it (level), its outside
/// radius; its straight length from `a0` to `a1` along it; where its joints
/// and clamps stand along it; what it carries and which way
pub struct PipeLay {
    pub origin: Vec3,
    pub u: Vec3,
    pub n: Vec3,
    pub r: f64,
    pub a0: f64,
    pub a1: f64,
    pub joints: Vec<f64>,
    pub clamps: Vec<f64>,
    pub service: Service,
    /// its contents flow toward +u (else -u)
    pub forward: bool,
    pub seed: u64,
}

/// A rail post, for its rust: its middle on the floor, its side, its
/// rail's way there and how far the rail runs from it each way (`back`
/// along -u, `on` along +u: none past a rail's end); `feet`: whether its
/// foot may rust (not where the canon keeps the floor dry, the pit halls:
/// "no puddles"; nor the second of two posts at one corner)
#[derive(Clone, Copy, Debug)]
pub struct RailPost {
    pub x: f64,
    pub z: f64,
    pub side: f64,
    pub ux: f64,
    pub uz: f64,
    pub back: f64,
    pub on: f64,
    pub feet: bool,
}

/// What a vault's run carries: liquids only (the developer's answer, F11
/// (3): in a gallery whose hanging things lean one way, no gas's arrow may
/// run along it, a cause for the lean, or toward a door)
pub const VAULT_MAINS: [Service; 5] = [MAINS[0], MAINS[1], MAINS[3], MAINS[4], MAINS[5]];
pub const VAULT_LINES: [Service; 3] = [LINES[1], LINES[2], LINES[3]];

/// What a vault's run carries, drawn as `services` draws: its main's and
/// its line's, and which way each flows
pub fn vault_services(sm: &mut SplitMix64) -> [(Service, bool); 2] {
    let main = VAULT_MAINS[(sm.next() * VAULT_MAINS.len() as f64) as usize % VAULT_MAINS.len()];
    let mut line = VAULT_LINES[(sm.next() * VAULT_LINES.len() as f64) as usize % VAULT_LINES.len()];
    if line.words == main.words {
        line = VAULT_LINES[0];
    }
    [(main, sm.next() < 0.5), (line, sm.next() < 0.5)]
}

/// What a run carries, drawn from its marks' stream: the main's service
/// and the line's, and which way each flows
pub fn services(sm: &mut SplitMix64) -> [(Service, bool); 2] {
    let main = MAINS[(sm.next() * MAINS.len() as f64) as usize % MAINS.len()];
    let mut line = LINES[(sm.next() * LINES.len() as f64) as usize % LINES.len()];
    // (one run's two pipes never carry the same)
    if line.words == main.words {
        line = LINES[1];
    }
    [(main, sm.next() < 0.5), (line, sm.next() < 0.5)]
}

thread_local! {
    static LEGENDS: RefCell<BTreeMap<(&'static str, u32, u32, bool), (Tex, f64)>> = const { RefCell::new(BTreeMap::new()) };
    static BLOOMS: RefCell<BTreeMap<u32, Tex>> = const { RefCell::new(BTreeMap::new()) };
    static FEET: RefCell<BTreeMap<u32, Tex>> = const { RefCell::new(BTreeMap::new()) };
    static JOINT: RefCell<BTreeMap<u32, Tex>> = const { RefCell::new(BTreeMap::new()) };
    static DUST: RefCell<BTreeMap<u32, Tex>> = const { RefCell::new(BTreeMap::new()) };
}

/// A seed from words, the same on every machine
fn seed_of(words: &str, k: u32) -> u64 {
    words.bytes().fold(0xCBF2_9CE4_8422_2325u64 ^ k as u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01B3))
}

/// Pixels round a pipe's band
const ROUND_PX: f64 = 256.0;
/// Pictures of each legend and each rust, worn their own ways (one picture
/// a kind read as a stamp, every band of a kind scuffed alike)
pub const VARIANTS: u32 = 3;

/// A legend's picture and its band's length (m) for a pipe of outside
/// radius `r`: u round it (0 its top, a half its underside), v along it;
/// its class's colour, aged; its words twice round it, low on each side
/// where they are read from the floor, each upright to the eye on its side
/// (its letters' tops toward the pipe's top), and the arrow of the flow,
/// toward +v when `forward`, else -v: after the words where they read the
/// way it flows, before them pointing back where they read against it (a
/// band turned end for end turned its words upside down: the vaults'
/// blind review and placement question)
pub fn legend(service: Service, r: f64, variant: u32, forward: bool) -> (Tex, f64) {
    let key = (service.words, (r * 1e4).round() as u32, variant, forward);
    if let Some(t) = LEGENDS.with(|m| m.borrow().get(&key).cloned()) {
        return t;
    }
    let (min_len, letter) = legend_size(r);
    let round = 2.0 * PI * r;
    let px = round / ROUND_PX;
    let letter_px = (letter / px).round();
    let font = format!("bold {letter_px}px Helvetica, Arial, sans-serif");
    // its words' width, the arrow's and a margin each end
    let words_px = {
        let mut c = Canvas::new(8, 8);
        c.set_font(&font);
        c.measure_text(service.words).width
    };
    let arrow_px = letter_px * 2.4;
    let len_px = (min_len / px).max(words_px + arrow_px + letter_px * 2.4).ceil();
    let len = len_px * px;
    let (band, ink) = service.class.colours();
    let seed = seed_of(service.words, key.1 * 8 + variant);
    let words = service.words;
    let tex = canvas_tex_opt(ROUND_PX, len_px, false, move |ctx, w, h| {
        let mut sm = SplitMix64::new(0x000B_A4D5, seed);
        ctx.set_fill_style(band);
        ctx.fill_rect(0, 0, w, h);
        coat(ctx, w, h, &mut sm);
        // its words and arrow, twice round it
        ctx.set_font(&font);
        ctx.set_text_align("left");
        ctx.set_text_baseline("middle");
        // (on the near side, u 0.31, turned so its words run up the picture,
        // toward +v, their tops toward u 0; on the far side, u 0.69, the other
        // way, toward -v, their tops toward u 1: each upright from its side)
        let gap = letter_px * 0.6;
        for (uc, reads_forward) in [(0.31, true), (0.69, false)] {
            // the arrow after the words where they read the way it flows,
            // else before them, pointing back; the group centred
            let after = reads_forward == forward;
            let (g0, g1) = if after { (0.0, words_px + gap + arrow_px) } else { (-gap - arrow_px, words_px) };
            ctx.save();
            if reads_forward {
                ctx.translate(w * uc, h / 2.0 + (g0 + g1) / 2.0);
                ctx.rotate(-PI / 2.0);
            } else {
                ctx.translate(w * uc, h / 2.0 - (g0 + g1) / 2.0);
                ctx.rotate(PI / 2.0);
            }
            ctx.set_fill_style(ink);
            ctx.fill_text(words, 0, 0);
            // the arrow of its flow: a line and an open head at the
            // letters' weight, part of its legend (never the flat sheets'
            // heavy filled arrow, `LORE.md`)
            let (a0, a1) = if after { (words_px + gap, words_px + gap + arrow_px) } else { (-gap, -gap - arrow_px) };
            let head = if after { letter_px * 0.55 } else { -letter_px * 0.55 };
            ctx.set_stroke_style(ink);
            ctx.set_line_width(letter_px * 0.13);
            ctx.set_line_cap("butt");
            ctx.set_line_join("miter");
            ctx.begin_path();
            ctx.move_to(a0, 0);
            ctx.line_to(a1, 0);
            ctx.move_to(a1 - head, -letter_px * 0.36);
            ctx.line_to(a1, 0);
            ctx.line_to(a1 - head, letter_px * 0.36);
            ctx.stroke();
            ctx.restore();
        }
        wear(ctx, w, h, &mut sm);
    });
    LEGENDS.with(|m| m.borrow_mut().insert(key, (tex.clone(), len)));
    (tex, len)
}

/// A coat brushed on by hand: mottled a shade either way
fn coat(ctx: &mut Canvas, w: f64, h: f64, sm: &mut SplitMix64) {
    for _ in 0..30 {
        let (x, y, r) = (sm.next() * w, sm.next() * h, 10.0 + sm.next() * 50.0);
        let gr = ctx.create_radial_gradient(x, y, 0, x, y, r);
        gr.add_color_stop(0.0, if sm.next() < 0.5 { "rgba(255,250,235,0.07)" } else { "rgba(30,28,22,0.10)" });
        gr.add_color_stop(1.0, "rgba(0,0,0,0)");
        ctx.set_fill_style(&gr);
        ctx.fill_rect(x - r, y - r, r * 2.0, r * 2.0);
    }
}

/// Its years: dust and grime on its top (u near 0 and 1), chips to the
/// primer and to rust, the band's ends ragged where the brush stopped
fn wear(ctx: &mut Canvas, w: f64, h: f64, sm: &mut SplitMix64) {
    for (u0, u1) in [(0.0, 0.22), (0.78, 1.0)] {
        let gr = ctx.create_linear_gradient(w * u0, 0, w * u1, 0);
        let (a, b) = if u0 == 0.0 { ("rgba(58,54,44,0.55)", "rgba(58,54,44,0)") } else { ("rgba(58,54,44,0)", "rgba(58,54,44,0.55)") };
        gr.add_color_stop(0.0, a);
        gr.add_color_stop(1.0, b);
        ctx.set_fill_style(&gr);
        ctx.fill_rect(w * u0, 0, w * (u1 - u0), h);
    }
    for _ in 0..70 {
        let (x, y) = (sm.next() * w, sm.next() * h);
        let r = 0.6 + sm.next() * 2.4;
        ctx.set_fill_style(match (sm.next() * 10.0) as i32 {
            0..=5 => "rgba(93,90,82,0.85)",
            6..=8 => "rgba(70,66,58,0.85)",
            _ => "rgba(112,72,42,0.85)",
        });
        ctx.begin_path();
        ctx.ellipse(x, y, r, r * (0.5 + sm.next()), sm.next() * 3.0, 0, PI * 2.0);
        ctx.fill();
    }
    // ragged ends: the primer shows through in tongues
    for y0 in [0.0, h] {
        for _ in 0..40 {
            let x = sm.next() * w;
            let d = 1.0 + sm.next() * 5.0;
            ctx.set_fill_style("rgba(93,90,82,0.9)");
            let y = if y0 == 0.0 { 0.0 } else { h - d };
            ctx.fill_rect(x, y, 2.0 + sm.next() * 9.0, d);
        }
    }
}

/// Kinds of bloom painted
pub const BLOOM_KINDS: u32 = 4;

/// A bloom of rust where paint failed at a joint (cut out where the paint
/// holds): u round the pipe (its underside at a half), v along it; rust
/// come up through flaking primer, its scale a pipe's (a picture for 0.6 m
/// along), its stain run down round the pipe to its underside and along it
fn bloom_tex(kind: u32) -> Tex {
    if let Some(t) = BLOOMS.with(|m| m.borrow().get(&kind).cloned()) {
        return t;
    }
    let tex = canvas_tex_opt(256, 512, false, move |ctx, w, h| {
        let mut sm = SplitMix64::new(0x5EED, 0xB100_3000 + kind as u64);
        ctx.clear_rect(0, 0, w, h);
        // the failed coat's edge: a ring of flakes lifted round each patch
        let n = 3 + (sm.next() * 3.0) as usize;
        let mut spots = vec![];
        for _ in 0..n {
            // (low on the pipe more than high: water stands there)
            let u = 0.5 + (sm.next() - 0.5) * (0.35 + 0.6 * sm.next());
            let v = 0.18 + sm.next() * 0.64;
            let rx = w * (0.05 + sm.next() * 0.12);
            let ry = h * (0.04 + sm.next() * 0.12);
            spots.push((u * w, v * h, rx, ry));
        }
        for &(x, y, rx, ry) in &spots {
            for _ in 0..90 {
                let a = sm.next() * PI * 2.0;
                let d = 0.85 + sm.next() * 0.45;
                let (fx, fy) = (x + a.dcos() * rx * d, y + a.dsin() * ry * d);
                // (the primer under the lifted coat: pale, so a flake seen
                // edge-on at the pipe's outline does not read as a speck)
                ctx.set_fill_style(if sm.next() < 0.5 { "rgba(112,108,98,1)" } else { "rgba(96,92,84,1)" });
                ctx.fill_rect(fx, fy, 1.5 + sm.next() * 6.0, 1.0 + sm.next() * 4.0);
            }
        }
        // the rust itself: a dark body, grained with rust's browns (a
        // speck of orange where it is freshest), its edge ragged
        for &(x, y, rx, ry) in &spots {
            let pts = 28;
            let ring: Vec<(f64, f64)> = (0..pts)
                .map(|i| {
                    let a = i as f64 / pts as f64 * PI * 2.0;
                    let j = 0.6 + sm.next() * 0.7;
                    (x + a.dcos() * rx * j, y + a.dsin() * ry * j)
                })
                .collect();
            ctx.save();
            ctx.begin_path();
            for (i, &(px, py)) in ring.iter().enumerate() {
                if i == 0 {
                    ctx.move_to(px, py);
                } else {
                    ctx.line_to(px, py);
                }
            }
            ctx.close_path();
            ctx.set_fill_style("rgba(66,42,30,1)");
            ctx.fill();
            ctx.clip();
            for _ in 0..(rx * ry * 0.5) as usize {
                let (px, py) = (x + (sm.next() - 0.5) * 2.6 * rx, y + (sm.next() - 0.5) * 2.6 * ry);
                ctx.set_fill_style(match (sm.next() * 12.0) as i32 {
                    0..=3 => "rgba(84,52,34,1)",
                    4..=6 => "rgba(52,34,26,1)",
                    7..=9 => "rgba(98,62,38,1)",
                    10 => "rgba(40,30,24,1)",
                    _ => "rgba(118,72,40,1)",
                });
                let d = 1.0 + sm.next() * 2.5;
                ctx.fill_rect(px, py, d, d * (0.6 + sm.next() * 0.8));
            }
            ctx.restore();
        }
        for &(x, y, rx, ry) in &spots {
            // its stain run round toward the underside (u a half)
            for _ in 0..14 {
                let x0 = x + (sm.next() - 0.5) * rx;
                let x1 = w * 0.5 + (sm.next() - 0.5) * w * 0.06;
                let y0 = y + (sm.next() - 0.5) * ry;
                let gr = ctx.create_linear_gradient(x0, y0, x1, y0);
                gr.add_color_stop(0.0, "rgba(74,48,32,0.95)");
                gr.add_color_stop(1.0, "rgba(74,48,32,0)");
                ctx.set_fill_style(&gr);
                let wd = 1.0 + sm.next() * 3.0;
                ctx.fill_rect(x0.min(x1), y0, (x1 - x0).abs().max(1.0), wd);
            }
        }
        // a few lone pits beyond them, on its underside (never at its
        // outline, where one would stand off it)
        for _ in 0..25 {
            let (x, y) = (w * (0.5 + (sm.next() - 0.5) * 0.3), sm.next() * h);
            ctx.set_fill_style(if sm.next() < 0.5 { "rgba(78,50,34,1)" } else { "rgba(58,38,28,1)" });
            ctx.fill_rect(x, y, 1.0 + sm.next() * 2.5, 1.0 + sm.next() * 2.5);
        }
    });
    BLOOMS.with(|m| m.borrow_mut().insert(kind, tex.clone()));
    tex
}

/// Pictures of the dust on a pipe's top
const DUST_KINDS: u32 = 3;
/// The dust's own stream (each pipe's from its seed)
const DUST_SALT: u64 = 0xD057_0F7E_A5C1_2B39;

/// The dust settled on a pipe's top over the years (u round it, 0 its top,
/// v along it): a film of grey-brown motes, thickest along its crown and
/// thinning down its shoulders to nothing by a fifth of the way round, in
/// drifts along it (the vault's blind review: pipes clean as if pasted on)
fn dust_tex(variant: u32) -> Tex {
    if let Some(t) = DUST.with(|m| m.borrow().get(&variant).cloned()) {
        return t;
    }
    let tex = canvas_tex_opt(128, 256, false, move |ctx, w, h| {
        let mut sm = SplitMix64::new(0x00D0_57ED, 0x5EED + variant as u64);
        ctx.clear_rect(0, 0, w, h);
        // the film: thickest on the crown (u 0 and 1), gone by a fifth round
        for (x0, x1, a0, a1) in [(0.0, 0.2, 0.42, 0.0), (0.8, 1.0, 0.0, 0.42)] {
            let gr = ctx.create_linear_gradient(w * x0, 0, w * x1, 0);
            gr.add_color_stop(0.0, &format!("rgba(150,144,132,{a0})"));
            gr.add_color_stop(1.0, &format!("rgba(150,144,132,{a1})"));
            ctx.set_fill_style(&gr);
            ctx.fill_rect(w * x0, 0, w * (x1 - x0), h);
        }
        // drifts along it, thicker and thinner
        for _ in 0..14 {
            let (y, l) = (sm.next() * h, 10.0 + sm.next() * 60.0);
            let a = 0.08 + sm.next() * 0.18;
            for (x0, x1) in [(0.0, 0.12), (0.88, 1.0)] {
                ctx.set_fill_style(format!("rgba(160,154,142,{a})"));
                ctx.fill_rect(w * x0, y, w * (x1 - x0), l);
            }
        }
        // its motes, densest on the crown: a few shades, each laid in one
        // path (a style a mote cost a string and a fill each: the bench,
        // 3.5 ms a picture)
        const SHADES: [&str; 4] = ["rgba(124,118,108,0.30)", "rgba(146,140,128,0.26)", "rgba(166,160,146,0.22)", "rgba(110,104,96,0.34)"];
        for shade in SHADES {
            ctx.set_fill_style(shade);
            ctx.begin_path();
            for _ in 0..520 {
                let d = (sm.next() * sm.next()) * 0.2;
                let x = if sm.next() < 0.5 { d * w } else { w - d * w };
                let y = sm.next() * h;
                let sz = (1.0 + sm.next() * 2.0) * (1.0 - 0.6 * d / 0.2);
                ctx.rect(x, y, sz, sz);
            }
            ctx.fill();
        }
    });
    DUST.with(|m| m.borrow_mut().insert(variant, tex.clone()));
    tex
}

/// A rail post's foot: rust come up from the floor where water stood
/// round it and the coat cracked (cut out above), on all four faces alike
/// (v up from the floor at 0)
fn feet_tex(variant: u32) -> Tex {
    if let Some(t) = FEET.with(|m| m.borrow().get(&variant).cloned()) {
        return t;
    }
    let tex = {
        {
            canvas_tex_opt(64, 256, false, move |ctx, w, h| {
                let mut sm = SplitMix64::new(0xF00D_F007, 0x5EED + variant as u64);
                ctx.clear_rect(0, 0, w, h);
                // (canvas rows from the top: the floor is its last row)
                let mut x = 0.0;
                while x < w {
                    let top = h * (0.35 + sm.next() * 0.5);
                    let col = 2.0 + sm.next() * 5.0;
                    let gr = ctx.create_linear_gradient(0, h, 0, top);
                    gr.add_color_stop(0.0, "rgba(70,42,26,1)");
                    gr.add_color_stop(0.6, "rgba(112,68,38,1)");
                    gr.add_color_stop(1.0, "rgba(128,84,48,1)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(x, top, col, h - top);
                    x += col;
                }
                for _ in 0..120 {
                    let (fx, fy) = (sm.next() * w, h * (0.3 + sm.next() * 0.4));
                    ctx.set_fill_style("rgba(84,80,72,1)");
                    ctx.fill_rect(fx, fy, 1.0 + sm.next() * 3.0, 1.0 + sm.next() * 2.0);
                }
            })
        }
    };
    FEET.with(|m| m.borrow_mut().insert(variant, tex.clone()));
    tex
}

/// A rail's joint with its post: the paint failed where the two meet and
/// water stood, rust come through in the middle (u a half along it) and
/// run down its sides (toward the picture's foot), flakes lifted round it
fn joint_tex(variant: u32) -> Tex {
    if let Some(t) = JOINT.with(|m| m.borrow().get(&variant).cloned()) {
        return t;
    }
    let tex = {
        {
            canvas_tex_opt(512, 64, false, move |ctx, w, h| {
                let mut sm = SplitMix64::new(0x5EED, 0x0001_01A7 + variant as u64);
                ctx.clear_rect(0, 0, w, h);
                let reach0 = w * (0.18 + sm.next() * 0.1);
                // (ragged: each band of rows reaches its own way along it)
                let bands: Vec<f64> = (0..8).map(|_| reach0 * (0.55 + sm.next() * 0.9)).collect();
                let reach_at = |y: f64| bands[((y / h * 8.0) as usize).min(7)];
                let reach = reach0;
                for _ in 0..160 {
                    let x = w * 0.5 + (sm.next() - 0.5) * 2.0 * reach * sm.next();
                    let y = sm.next() * h;
                    ctx.set_fill_style(match (sm.next() * 4.0) as i32 {
                        0 => "rgba(112,108,98,1)",
                        1 => "rgba(46,40,34,1)",
                        _ => "rgba(86,82,74,1)",
                    });
                    ctx.fill_rect(x, y, 2.0 + sm.next() * 7.0, 1.0 + sm.next() * 3.0);
                }
                for _ in 0..900 {
                    let y = sm.next() * h;
                    let x = w * 0.5 + (sm.next() - 0.5) * 1.6 * reach_at(y) * sm.next().max(sm.next());
                    ctx.set_fill_style(match (sm.next() * 8.0) as i32 {
                        0..=2 => "rgba(84,52,34,1)",
                        3..=4 => "rgba(58,38,28,1)",
                        5..=6 => "rgba(98,62,38,1)",
                        _ => "rgba(116,72,42,1)",
                    });
                    let d = 1.0 + sm.next() * 3.0;
                    ctx.fill_rect(x, y, d, d);
                }
                // stains run down its sides from the joint
                for _ in 0..30 {
                    let x = w * 0.5 + (sm.next() - 0.5) * 1.4 * reach;
                    let y0 = h * sm.next() * 0.5;
                    let gr = ctx.create_linear_gradient(0, y0, 0, h);
                    gr.add_color_stop(0.0, "rgba(74,48,32,1)");
                    gr.add_color_stop(1.0, "rgba(74,48,32,0.6)");
                    ctx.set_fill_style(&gr);
                    ctx.fill_rect(x, y0, 1.0 + sm.next() * 2.0, h - y0);
                }
            })
        }
    };
    JOINT.with(|m| m.borrow_mut().insert(variant, tex.clone()));
    tex
}

/// The turn of a frame's axes (right-handed: x × y = z; a left-handed one
/// is a reflection, which no turn is)
fn turn(x: Vec3, y: Vec3, z: Vec3) -> Quat {
    assert!(x.crossed(y).dot(&z) > 0.99, "a left-handed frame");
    let mut m = Mat4::IDENTITY;
    m.make_basis(&x, &y, &z);
    let mut q = Quat::IDENTITY;
    q.set_from_rotation_matrix(&m);
    q
}

impl Game {
    /// The pipes' legends and their joints' rust (`PipeLay`s from the runs)
    pub fn paint_pipes(&mut self, lays: &[PipeLay]) {
        let up = Vec3::new(0.0, 1.0, 0.0);
        let band_geo = crate::assets::props::prop_part_as_modelled("Run__band").unwrap_or_else(|| panic!("no prop part Run__band"));
        // each legend's picture and the bands that wear it
        let mut bands: BTreeMap<(&'static str, u32, u32, bool), (Tex, Vec<Mat4>)> = BTreeMap::new();
        let mut blooms: BTreeMap<u32, Vec<Mat4>> = BTreeMap::new();
        let mut dust: BTreeMap<u32, Vec<Mat4>> = BTreeMap::new();
        for p in lays {
            // (what of its length its legends, rust and fittings take: the
            // dust lies over the rest)
            let mut taken: Vec<(f64, f64)> = p.joints.iter().chain(p.clamps.iter()).map(|&j| (j - 0.09, j + 0.09)).collect();
            let mut sm = SplitMix64::new(self.current_seed, MARK_SALT ^ p.seed);
            // (one picture of its legend for the pipe, worn its own way)
            let variant = (sm.next() * VARIANTS as f64) as u32 % VARIANTS;
            let (tex, len) = legend(p.service, p.r, variant, p.forward);
            let half = len / 2.0;
            // (each band in its pipe's own frame: its picture says the flow)
            let q = turn(p.n, p.u, up);
            // (off its pipe by `BAND_OFF`, more on a big one: a band's flat
            // facets come nearer a pipe's the bigger both are, a 6 in main's
            // to 2.2 mm, the coplanar's distance; the vault's tour)
            let rr = p.r + BAND_OFF.max(0.045 * p.r);
            let blocked = |c: f64| {
                p.joints.iter().chain(p.clamps.iter()).any(|&j| (j - c).abs() < half + CLEAR + p.r * 0.5)
                    || c - half < p.a0
                    || c + half > p.a1
            };
            // by each elbow, then every `LEGEND_EVERY` between, nudged off
            // a joint or a clamp
            let mut want = vec![p.a0 + 0.25 + half, p.a1 - 0.25 - half];
            let span = want[1] - want[0];
            if span < 0.0 {
                want.truncate(1);
            } else {
                let k = (span / LEGEND_EVERY).floor() as usize;
                for i in 1..=k {
                    let c = want[0] + span * i as f64 / (k + 1) as f64;
                    want.push(c);
                }
            }
            let mut placed: Vec<f64> = vec![];
            for c in want {
                let Some(c) = [0.0, 0.1, -0.1, 0.2, -0.2, 0.3, -0.3, 0.45, -0.45].iter().map(|d| c + d).find(|&c| !blocked(c)) else {
                    continue;
                };
                if placed.iter().any(|&o| (o - c).abs() < len + 0.2) {
                    continue;
                }
                placed.push(c);
                taken.push((c - half, c + half));
                let at = Vec3::new(p.origin.x + p.u.x * c, p.origin.y, p.origin.z + p.u.z * c);
                let e =
                    bands.entry((p.service.words, (p.r * 1e4).round() as u32, variant, p.forward)).or_insert_with(|| (tex.clone(), vec![]));
                e.1.push(Mat4::compose(&at, &q, &Vec3::new(rr, len, rr)));
            }
            // rust where the paint failed at its joints and clamps, clear
            // of its legends
            for (&j, chance) in p.joints.iter().map(|j| (j, 0.55)).chain(p.clamps.iter().map(|j| (j, 0.3))) {
                if sm.next() >= chance {
                    continue;
                }
                let mut l = 0.3 + sm.next() * 0.6;
                let mid = j + (sm.next() - 0.5) * 0.12;
                for &b in &placed {
                    let room = (b - mid).abs() - len / 2.0 - 0.03;
                    l = l.min(2.0 * room);
                }
                l = l.min(2.0 * (mid - p.a0)).min(2.0 * (p.a1 - mid));
                let kind = (sm.next() * BLOOM_KINDS as f64) as u32 % BLOOM_KINDS;
                let spin = (sm.next() - 0.5) * 0.5;
                if l < 0.2 {
                    continue;
                }
                let at = Vec3::new(p.origin.x + p.u.x * mid, p.origin.y, p.origin.z + p.u.z * mid);
                let mut qs = Quat::IDENTITY;
                qs.set_from_axis_angle(&p.u, spin);
                let mut qq = qs;
                qq.multiply(&turn(p.n, p.u, up));
                blooms.entry(kind).or_default().push(Mat4::compose(&at, &qq, &Vec3::new(rr, l, rr)));
                taken.push((mid - l / 2.0, mid + l / 2.0));
            }
            // dust on its top over the rest, in pieces of a metre or less,
            // each a picture of its own (on a stream of its own: the marks'
            // draws as they were)
            let mut ds = SplitMix64::new(self.current_seed, DUST_SALT ^ p.seed);
            taken.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut free = vec![];
            let mut from = p.a0;
            for &(t0, t1) in &taken {
                if t0 > from {
                    free.push((from, t0.min(p.a1)));
                }
                from = from.max(t1);
            }
            if from < p.a1 {
                free.push((from, p.a1));
            }
            for (s0, s1) in free {
                let n = ((s1 - s0) / 1.0).ceil().max(1.0) as usize;
                let l = (s1 - s0) / n as f64;
                if l < 0.05 {
                    continue;
                }
                for i in 0..n {
                    let c = s0 + l * (i as f64 + 0.5);
                    let kind = (ds.next() * DUST_KINDS as f64) as u32 % DUST_KINDS;
                    let at = Vec3::new(p.origin.x + p.u.x * c, p.origin.y, p.origin.z + p.u.z * c);
                    dust.entry(kind).or_default().push(Mat4::compose(&at, &q, &Vec3::new(rr, l, rr)));
                }
            }
        }
        for (kind, list) in dust {
            let mat = lambert!({ map: &dust_tex(kind), transparent: true, depthWrite: false });
            settle_material(&mat);
            self.add_instanced(&band_geo, &mat, &list, &|m: &Mat4| *m);
        }
        for (_, (tex, list)) in bands {
            let mat = lambert!({ map: &tex });
            settle_material(&mat);
            self.add_instanced(&band_geo, &mat, &list, &|m: &Mat4| *m);
        }
        for (kind, list) in blooms {
            let mat = lambert!({ map: &bloom_tex(kind), alphaTest: 0.5 });
            settle_material(&mat);
            self.add_instanced(&band_geo, &mat, &list, &|m: &Mat4| *m);
        }
    }

    /// Rust come up round rail posts' feet and through the top rail where
    /// it meets each post (each post: its middle on the floor, its side,
    /// the rail's direction there), a stream of its own
    pub fn rust_rails(&mut self, posts: &[RailPost], salt: u64) {
        let mut sm = SplitMix64::new(self.current_seed, MARK_SALT ^ salt);
        let (mut feet, mut joints): (Vec<(u32, Mat4)>, Vec<(u32, Mat4)>) = (vec![], vec![]);
        for &RailPost { x, z, side, ux, uz, back, on, feet: wet } in posts {
            let foot = sm.next() < 0.6;
            let kind = (sm.next() * VARIANTS as f64) as u32 % VARIANTS;
            if foot && wet {
                let h = 0.12 + sm.next() * 0.28;
                // (3 mm off each face, over the coplanar's 2 mm)
                feet.push((
                    kind,
                    Mat4::compose(&Vec3::new(x, 0.004 + h / 2.0, z), &Quat::IDENTITY, &Vec3::new(side + 0.006, h, side + 0.006)),
                ));
            }
            if sm.next() < 0.6 {
                let l = 0.3 + sm.next() * 0.4;
                let off = (sm.next() - 0.5) * 0.08;
                // (along the rail only: at a rail's end it stopped in the air,
                // the code review)
                // (and at a rail's end clear of the rail across it, whose
                // own sleeve meets it there: 3 cm, past its half)
                let end = |reach: f64| if reach < 1e-3 { 0.032 } else { 0.004 };
                let (s0, s1) = ((off - l / 2.0).max(-back + end(back)), (off + l / 2.0).min(on - end(on)));
                if s1 - s0 >= 0.12 {
                    let a = Vec3::new(x + ux * s0, 0.0, z + uz * s0);
                    let b = Vec3::new(x + ux * s1, 0.0, z + uz * s1);
                    // (the top rail's 5 cm, 3 mm proud all round)
                    joints.push((kind, crate::world::building::along(a, b, 0.997, 0.056, 0.056)));
                }
            }
        }
        let geo = self.unit_box_geo.clone();
        for v in 0..VARIANTS {
            for (list, tex) in [(&feet, feet_tex(v)), (&joints, joint_tex(v))] {
                let list: Vec<Mat4> = list.iter().filter(|(k, _)| *k == v).map(|(_, m)| *m).collect();
                if list.is_empty() {
                    continue;
                }
                let mat = lambert!({ map: &tex, alphaTest: 0.5 });
                settle_material(&mat);
                self.add_instanced(&geo, &mat, &list, &|m: &Mat4| *m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A vault's run carries no gas (the developer's answer, F11 (3)), and
    /// its two pipes never the same
    #[test]
    fn a_vaults_run_carries_only_liquids() {
        let gases = ["STEAM", "COMPRESSED AIR", "NITROGEN", "CARBON DIOXIDE"];
        let mut sm = SplitMix64::new(4242, 0x51D);
        for _ in 0..500 {
            let [(main, _), (line, _)] = vault_services(&mut sm);
            assert!(!gases.contains(&main.words) && !gases.contains(&line.words), "{} / {}", main.words, line.words);
            assert_ne!(main.words, line.words);
        }
    }
}
