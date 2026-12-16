//! The cars on the road behind the glass (W9; remade W15 at the maintainer's
//! word: `docs/plan/WAY_IN.md`, *The cars on the road*): the road's own
//! traffic, both lanes, the whole road. The bodies are lofted — sections
//! along the car, a ring of points round each, the way the set's surfaces
//! are grids — with the wheel arches cut into the section's foot, the
//! glasshouse a second loft above the beltline, and a painted texture (the
//! flake, the panel gaps, the rocker) on the Phong paint so the tunnel's
//! lamps catch it. The lamps light: the headlamps' bars and their pool on
//! the road, the tail lamps' red, the taxi's lit vacant sign.
//!
//! A car is on the road from one end to the other — in at the far gate out
//! of the haze, or in from the approach toward it — never appearing
//! mid-road and never running past the road's drawn ends. It passes the
//! player where the player is; the pass sounds as it happens (`modes::
//! tunnel_sound`), the kind's own note with the Doppler of its passing.
//! The traffic's times are a function of its counts (no draw of any
//! stream), as the sound's always were.
use engine::dmath::DMath;
use engine::prelude::*;

/// The near lane's x (the sound's own `LANE_X`): the lane between the
/// barrier and the centre line, travelling out of the tunnel
pub const LANE_X: f64 = 3.2;
/// The far lane's x: across the centre line, travelling in
pub const LANE_FAR: f64 = 6.35;
/// The road's drawn ends: the far gate, and the approach's end (the set's
/// own extent; a car is never drawn beyond either)
pub const ROAD_Z0: f64 = -486.0;
pub const ROAD_Z1: f64 = 80.0;
/// How far past your eye a car is drawn at all (the haze takes it)
pub const VIEW: f64 = 160.0;

/// A lane of the road: which side, and the way its traffic travels
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// the near lane, out of the tunnel (+1)
    Near,
    /// the far lane, into the tunnel (-1)
    Far,
}

impl Lane {
    /// The lane's x on the road
    pub fn x(self) -> f64 {
        match self {
            Lane::Near => LANE_X,
            Lane::Far => LANE_FAR,
        }
    }
    /// The way its traffic travels
    pub fn dir(self) -> f64 {
        match self {
            Lane::Near => 1.0,
            Lane::Far => -1.0,
        }
    }
    /// Where this lane's cars take the road (their entry)
    pub fn entry(self) -> f64 {
        match self {
            Lane::Near => ROAD_Z0,
            Lane::Far => ROAD_Z1,
        }
    }
    /// Where they leave it
    pub fn exit(self) -> f64 {
        match self {
            Lane::Near => ROAD_Z1,
            Lane::Far => ROAD_Z0,
        }
    }
}

/// A kind of car (the kinds of a city tunnel's night: a full-size sedan, an
/// SUV, an orange taxi)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sedan,
    Suv,
    Taxi,
}

impl Kind {
    /// Which car of a lane's night number `k` is (no draw: a function of
    /// the count)
    pub fn of(k: u32) -> Kind {
        match (k * 7 + 1) % 3 {
            0 => Kind::Sedan,
            1 => Kind::Suv,
            _ => Kind::Taxi,
        }
    }
}

/// One car on the road: its meshes, its lane, its own speed, where and when
/// it took the road
pub struct Car {
    pub kind: Kind,
    pub lane: Lane,
    pub root: Obj,
    /// its lamp's light (on only when the car is near enough that its wash
    /// on the bore's wall is worth the shading)
    light: Obj,
    /// its own speed, m/s (the lane's flow and a jitter of its own)
    pub speed: f64,
    /// where it took the road and when
    z_enter: f64,
    t_enter: f64,
    /// where it was last frame (a pass is the crossing between frames: a
    /// car already past you when the road is first drawn never sounds)
    z_prev: f64,
    /// whether it has crossed your eye (a pass fires once: a car you walk
    /// past and that catches you up does not sound again)
    crossed: bool,
}

impl Car {
    /// Where it is at the way in's clock `t`
    pub fn z_at(&self, t: f64) -> f64 {
        self.z_enter + self.lane.dir() * self.speed * (t - self.t_enter)
    }

    /// Move it to where it is at `t`; whether it is still on the drawn road
    /// (and whether it is near enough to draw: the haze takes it past
    /// `VIEW`, and a car hidden is not a car drawn)
    pub fn place(&self, t: f64, eye_z: f64) -> bool {
        let z = self.z_at(t);
        self.root.position().z = z;
        self.root.set_visible((z - eye_z).abs() < VIEW);
        // the lamp's light: on within its reach of the eye, off beyond (the
        // renderer skips a zero-intensity light; far cars are glows alone)
        let near = (z - eye_z).abs() < 36.0;
        self.light.set_intensity(if near { 5.0 } else { 0.0 });
        // (a car never runs past the road's drawn ends)
        let off = (self.lane.exit() - z) * self.lane.dir();
        off > 0.0
    }
}

// ------------------------------------------------------------------ the loft

/// A ring of points round one section of a body: a rounded box's outline
/// (a superellipse), its sides near upright and narrowing a little as they
/// rise (the tumblehome), its corners rounded as a car's are. `s` in 0..1
/// walks the ring from under the foot, up one side, over the roof, down the
/// other (the caller closes it).
fn ring(w: f64, foot: f64, top: f64, n: usize) -> Vec<[f64; 2]> {
    let (p, mid, half) = (0.42, (foot + top) / 2.0, (top - foot) / 2.0);
    (0..n)
        .map(|i| {
            let a = (i as f64 / n as f64) * 2.0 * PI;
            let (c, sn) = (a.dcos(), a.dsin());
            let sh = (if sn < 0.0 { -1.0 } else { 1.0 }) * sn.abs().dpowf(p);
            let cw = (if c < 0.0 { -1.0 } else { 1.0 }) * c.abs().dpowf(p);
            // the width narrowing with height, the tumblehome
            let y = mid + half * sh;
            let k = if half > 1e-6 { (y - foot) / (2.0 * half) } else { 0.5 };
            let w = w * (1.0 - 0.10 * k);
            [w * cw, y]
        })
        .collect()
}

/// A lofted tube of rings along the car: `zs` the stations, `rings` their
/// outlines (all the same length), closed along z at the nose and the tail,
/// u along the car, v round it
fn smooth(f: f64) -> f64 {
    f * f * (3.0 - 2.0 * f)
}

fn loft(zs: &[f64], rings: &[Vec<[f64; 2]>]) -> Geo {
    let n = rings[0].len();
    let mut g = engine::geometry::Geometry::default();
    g.params = engine::geometry::GeoParams::Buffer;
    g.id = engine::geometry::next_id();
    for (zi, z) in zs.iter().enumerate() {
        for p in &rings[zi] {
            g.position.extend_from_slice(&[p[0] as f32, p[1] as f32, *z as f32]);
            g.uv.extend_from_slice(&[*z as f32, 0.0]);
        }
    }
    // v round: filled after, from the ring index
    let rows = zs.len();
    for i in 0..rows * n {
        let v = (i % n) as f32 / n as f32;
        let u = (i / n) as f32 / (rows - 1) as f32;
        g.uv[i * 2] = u;
        g.uv[i * 2 + 1] = v;
        g.normal.extend_from_slice(&[0.0, 1.0, 0.0]);
    }
    let mut idx = vec![];
    for zi in 0..rows - 1 {
        for i in 0..n {
            let a = (zi * n + i) as u32;
            let b = (zi * n + (i + 1) % n) as u32;
            let c = ((zi + 1) * n + (i + 1) % n) as u32;
            let d = ((zi + 1) * n + i) as u32;
            idx.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    // close the ends: the nose and the tail, a fan to their rings' middle
    for (zi, out) in [(0usize, true), (rows - 1, false)] {
        let mid = (rings[zi].iter().fold([0.0, 0.0], |m, p| [m[0] + p[0], m[1] + p[1]]).map(|v| v / n as f64), 0.0);
        let base = g.position.len() / 3;
        g.position.extend_from_slice(&[mid.0[0] as f32, mid.0[1] as f32, zs[zi] as f32]);
        g.normal.extend_from_slice(&[0.0, 1.0, 0.0]);
        g.uv.extend_from_slice(&[0.5, 0.5]);
        for i in 0..n {
            let a = (zi * n + i) as u32;
            let b = (zi * n + (i + 1) % n) as u32;
            let m = base as u32;
            let tri: [u32; 3] = if out { [m, b, a] } else { [m, a, b] };
            idx.extend_from_slice(&tri);
        }
    }
    g.index = Some(idx);
    let geo = Geo::from_geometry(g);
    geo.0.borrow_mut().compute_vertex_normals();
    geo.0.borrow_mut().compute_bounding_box();
    geo
}

/// The cars' own paint (one canvas for every kind, its colour the
/// material's tint): the flake, the panel gaps where the doors meet, the
/// rocker's grime, the bumpers' darker band, the arch lips
fn paint_tex() -> Tex {
    let (w, h) = (512u32, 128u32);
    let mut px = vec![236u8; (w * h * 3) as usize];
    let at = |u: f64, v: f64| ((v * h as f64) as usize).min(h as usize - 1) * w as usize + (u * w as f64) as usize;
    let mut mix = |i: usize, c: [u8; 3], k: f64| {
        for j in 0..3 {
            px[i * 3 + j] = (px[i * 3 + j] as f64 * (1.0 - k) + c[j] as f64 * k) as u8;
        }
    };
    // the flake: a fine two-tone grain over all of it (a small LCG of the
    // texture's own — the flake need not be a stream)
    let mut r: u64 = 0x1E1E_0FF5_5C4C_A655;
    let mut next = || {
        r ^= r << 13;
        r ^= r >> 7;
        r ^= r << 17;
        (r >> 11) as f64 / (1u64 << 53) as f64
    };
    for i in 0..(w * h) as usize {
        let k = next() * 0.10;
        mix(i, if next() < 0.5 { [255, 255, 255] } else { [180, 180, 184] }, k);
    }
    // the rocker (the ring's foot, v under 0.16): the grime of the road
    for j in 0..(h as f64 * 0.16) as usize {
        for i in 0..w as usize {
            let k = 0.34 * (1.0 - j as f64 / (h as f64 * 0.16));
            mix(j * w as usize + i, [96, 94, 92], k);
        }
    }
    // the bumpers' band (the nose and the tail, u under 0.13 and over 0.87)
    for j in 0..h as usize {
        for (u0, u1) in [(0.0f64, 0.12), (0.88, 1.0)] {
            for i in (u0 * w as f64) as usize..(u1 * w as f64).ceil() as usize {
                let v = j as f64 / h as f64;
                if v > 0.16 && v < 0.62 {
                    mix(j * w as usize + i, [64, 64, 66], 0.42);
                }
            }
        }
    }
    // the panel gaps: a hair's dark line where the doors meet (the A, B and
    // C pillars), the hood's and the trunk's shutlines
    for (u, v0, v1) in [(0.24, 0.18, 0.66), (0.42, 0.18, 0.66), (0.62, 0.18, 0.66), (0.16, 0.66, 0.94), (0.86, 0.66, 0.94)] {
        let i = (u * w as f64) as usize;
        for j in ((v0 * h as f64) as usize)..((v1 * h as f64) as usize) {
            mix(j * w as usize + i, [40, 40, 42], 0.5);
            if i + 1 < w as usize {
                mix(j * w as usize + i + 1, [40, 40, 42], 0.25);
            }
        }
    }
    // the beltline's crease: a light line the lamps catch
    for j in ((0.6 * h as f64) as usize)..((0.66 * h as f64) as usize) {
        for i in 0..w as usize {
            mix(j * w as usize + i, [255, 255, 255], 0.06);
        }
    }
    let _ = at;
    // (rgb data: packed to rgba for the engine's data texture)
    let mut rgba = vec![255u8; (w * h * 4) as usize];
    for i in 0..(w * h) as usize {
        rgba[i * 4] = px[i * 3];
        rgba[i * 4 + 1] = px[i * 3 + 1];
        rgba[i * 4 + 2] = px[i * 3 + 2];
    }
    Tex::data_rgba(rgba, w, h)
}

impl Car {
    /// A car of `kind` built: the lofted body, the glasshouse, the wheels
    /// with their rims, the mirrors, the lamps and their light
    fn build(kind: Kind) -> (Obj, Obj) {
        // the kind's own numbers: length, the wheelbase, the beltline's and
        // the roof's heights, the width, the paint
        let (len, wheelbase, belt, roof, w, paint_hex) = match kind {
            // (a full-size sedan: a Grandeur's proportions; the paint as the
            // road's own lamps leave it — a night car a dark shape, its
            // colour a whisper the lamps catch)
            Kind::Sedan => (4.95, 2.9, 0.94, 1.42, 0.95, 0x5a626b),
            // (an SUV: a Sorento's — taller, its roof rails; the near-black
            // of half the cars on any Korean road at night)
            Kind::Suv => (4.8, 2.8, 1.02, 1.72, 0.99, 0x2e3238),
            // (the taxi: the sedan's body in the city's orange)
            Kind::Taxi => (4.95, 2.9, 0.94, 1.42, 0.95, 0xb56d20),
        };
        let g = group();
        // the body: a loft of stations from the nose to the tail, its foot
        // lifted over the wheels (the arches), its top the beltline's run
        let stations = 44;
        let nose = -len / 2.0;
        let zs: Vec<f64> = (0..stations).map(|i| nose + len * i as f64 / (stations - 1) as f64).collect();
        let arch = |z: f64| -> f64 {
            let mut lift: f64 = 0.0;
            for wz in [nose + len / 2.0 - wheelbase / 2.0, nose + len / 2.0 + wheelbase / 2.0] {
                let d = (z - wz) / 0.46;
                if d.abs() < 1.0 {
                    lift = lift.max((1.0 - d * d).max(0.0).sqrt() * 0.40);
                }
            }
            lift
        };
        let rings: Vec<Vec<[f64; 2]>> = zs
            .iter()
            .map(|&z| {
                let f = (z - nose) / len;
                // the plan taper: narrow at the nose and the tail, full at
                // the wheels
                let taper = 0.82 + 0.18 * ((f - 0.12).max(0.0) * (0.88 - f).max(0.0)).min(0.5).sqrt() * 1.41;
                let top = if f < 0.12 {
                    // the bumper's face to the hood's line
                    0.74 + 0.12 * smooth(f / 0.12)
                } else if f > 0.88 {
                    belt + (0.76 - belt) * smooth((f - 0.88) / 0.12)
                } else {
                    // the hood rising to the cowl, the beltline, the trunk
                    let hood = belt - 0.06 * (1.0 - smooth(((f - 0.12) / 0.2).min(1.0)));
                    let tail_c = 0.9 - 0.0 * f;
                    hood.min(belt).max(tail_c)
                };
                ring(w * taper, 0.30 + arch(z), top, 34)
            })
            .collect();
        // (the paint carries the road's own baked light in a whisper of
        // emissive: the road is lit by its ceiling, and a car in it is too,
        // though nothing live lights the body)
        let mut paint_glow = Color::hex(paint_hex);
        paint_glow.multiply_scalar(0.3);
        let body = mesh(
            loft(&zs, &rings),
            phong!({ map: paint_tex(), color: paint_hex, specular: 0x8c8c90, shininess: 90.0, emissive: paint_glow }),
        );
        g.add(&body);
        // the glasshouse: a second loft above the beltline, from the
        // windshield's foot to the rear glass's, its sides tucked
        let (gz0, gz1) = (nose + len * 0.30, nose + len * 0.70);
        let gstations = 18;
        let gzs: Vec<f64> = (0..gstations).map(|i| gz0 + (gz1 - gz0) * i as f64 / (gstations - 1) as f64).collect();
        let grings: Vec<Vec<[f64; 2]>> = gzs
            .iter()
            .map(|&z| {
                let f = (z - gz0) / (gz1 - gz0);
                // the A-pillar's rake up to the roof, the roof, the rear
                // glass's rake down
                let top = if f < 0.35 {
                    belt + (roof - belt) * smooth(f / 0.35)
                } else if f > 0.7 {
                    belt + (roof - belt) * smooth((1.0 - f) / 0.3)
                } else {
                    roof
                };
                let gw = w * (0.965 - 0.1 * ((f - 0.4).abs()).min(1.0));
                ring(gw, belt, top, 26)
            })
            .collect();
        // (the glass a whisper lighter than the body, and carrying the
        // tunnel's lights in its own whisper: at night the glasshouse reads
        // as a band of its own, not a hole in the body)
        let glass = mesh(
            loft(&gzs, &grings),
            phong!({ color: 0x1e2833, specular: 0xccd6de, shininess: 170.0, emissive: Color::rgb_linear(0.016, 0.02, 0.026) }),
        );
        g.add(&glass);
        // the wheels: the tyre and its rim (a spinning wheel at night reads
        // as a blur: a dark tyre, a metallic face, no spokes to strobe)
        let wheel_z = [nose + len / 2.0 - wheelbase / 2.0, nose + len / 2.0 + wheelbase / 2.0];
        for &wz in &wheel_z {
            for sx in [-1.0, 1.0] {
                let tyre = mesh(cyl_geo!(0.345, 0.345, 0.25, 18), phong!({ color: 0x0a0b0c, specular: 0x202226, shininess: 20.0 }));
                tyre.rotation().z = PI / 2.0;
                tyre.position().set(sx * (w - 0.09), 0.345, wz);
                g.add(&tyre);
                let rim = mesh(
                    cyl_geo!(0.21, 0.21, 0.26, 16),
                    phong!({ color: 0x565c62, specular: 0x9aa4ac, shininess: 140.0, emissive: Color::rgb_linear(0.05, 0.052, 0.055) }),
                );
                rim.rotation().z = PI / 2.0;
                rim.position().set(sx * (w - 0.09), 0.345, wz);
                g.add(&rim);
            }
        }
        // the mirrors at the A-pillar's foot
        for sx in [-1.0, 1.0] {
            let m = mesh(box_geo!(0.2, 0.09, 0.11), phong!({ color: paint_hex, specular: 0x707074, shininess: 60.0 }));
            m.position().set(sx * (w + 0.04), belt + 0.05, gz0 + 0.12);
            g.add(&m);
        }
        // the lamps: the headlamps' bars at the nose (with a running light
        // under each), the tail lamps' red at the tail. (The car is drawn
        // nose toward -z: the light ahead of it. The bars stand proud of
        // the body's faces, at the ends' own planes.)
        for sx in [-1.0, 1.0] {
            let h = mesh(box_geo!(0.38, 0.07, 0.09), basic_mat!({ color: 0xfff3d8, fog: false }));
            h.position().set(sx * (w - 0.34), 0.62, nose - 0.045);
            g.add(&h);
            let drl = mesh(box_geo!(0.30, 0.025, 0.04), basic_mat!({ color: 0xeef6ff, fog: false }));
            drl.position().set(sx * (w - 0.30), 0.55, nose - 0.035);
            g.add(&drl);
            let t = mesh(box_geo!(0.34, 0.06, 0.08), basic_mat!({ color: 0xff2014, fog: false }));
            t.position().set(sx * (w - 0.36), 0.68, -nose + 0.045);
            g.add(&t);
            // the lamp's glow, seen a way off
            let hg = mesh(plane_geo!(0.7, 0.26), glow_mat(0xffedc4));
            hg.position().set(sx * (w - 0.34), 0.62, nose - 0.16);
            g.add(&hg);
            let tg = mesh(plane_geo!(0.5, 0.18), glow_mat(0xff2008));
            tg.position().set(sx * (w - 0.36), 0.68, -nose + 0.16);
            g.add(&tg);
        }
        // the taxi's lit vacant sign on the roof
        if kind == Kind::Taxi {
            let sign = mesh(box_geo!(0.46, 0.16, 0.15), basic_mat!({ color: 0xffef9a, fog: false }));
            sign.position().set(0.0, roof + 0.085, gz0 + (gz1 - gz0) * 0.5);
            g.add(&sign);
        }
        // an SUV's roof rails
        if kind == Kind::Suv {
            for sx in [-1.0, 1.0] {
                let rail = mesh(box_geo!(0.06, 0.05, (gz1 - gz0) * 0.7), phong!({ color: 0x141618, specular: 0x606468, shininess: 80.0 }));
                rail.position().set(sx * (w - 0.13), roof + 0.03, gz0 + (gz1 - gz0) * 0.5);
                g.add(&rail);
            }
        }
        // its light on the road ahead: the beam's pool that moves with it
        // (the road itself is baked and takes no light, so the pool is drawn
        // where the lamps' light falls: bright at the car, falling away
        // ahead of it and to its sides)
        {
            let pool = mesh(plane_geo!(3.0, 9.0), pool_mat());
            pool.rotation().x = -PI / 2.0;
            pool.position().set(0.0, 0.02, nose - 4.2);
            g.add(&pool);
        }
        // the lamps' light on the bore's wall and the barrier as they pass
        // them (a live point light, the Phong paint and the tiles catching;
        // on only when the car is near, for the far cars' wash is nothing
        // beside the haze and every lit pixel pays for it)
        let light = point_light!(0xfff0d0, 5.0, 13.0, 1.8);
        light.position().set(0.0, 0.8, nose - 3.0);
        g.add(&light);
        // and its shadow on the road, under it (the road takes no light, so
        // the shadow is drawn as the pool is)
        {
            let shadow = mesh(plane_geo!(2.3, len + 0.7), shadow_mat());
            shadow.rotation().x = -PI / 2.0;
            shadow.position().set(0.0, 0.01, 0.0);
            g.add(&shadow);
        }
        (g, light)
    }
}

/// The headlamps' pool on the road ahead (additive, unlit: the road takes
/// no light, so their light is drawn where it falls): bright at the car,
/// falling away ahead of it and to its sides
fn pool_mat() -> Mat {
    let (w, h) = (64u32, 96u32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f64 / (w - 1) as f64, y as f64 / (h - 1) as f64);
            // (u across, v along: v 0 at the car, bright, falling to nothing
            // ahead; across, a soft edge)
            let across = 1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0);
            let a = (1.0 - v).dpowi(2) * across.max(0.0);
            let i = ((y * w + x) * 4) as usize;
            px[i] = 255;
            px[i + 1] = 232;
            px[i + 2] = 190;
            px[i + 3] = (a * 190.0) as u8;
        }
    }
    let mut c = Canvas::new(w, h);
    let img = ImageData { width: w, height: h, data: px };
    c.put_image_data(&img, 0, 0);
    basic_mat!({ map: c.to_tex(), transparent: true, blending: AdditiveBlending, depthWrite: false, fog: false, side: DoubleSide })
}

/// The car's shadow on the road (multiply: the road takes no light, so the
/// shadow is drawn)
fn shadow_mat() -> Mat {
    basic_mat!({ color: 0x30343a, transparent: true, blending: NormalBlending, depthWrite: false, fog: false, opacity: 0.45, side: DoubleSide })
}

/// A lamp's glow at a distance: a small additive plane
fn glow_mat(hex: u32) -> Mat {
    basic_mat!({ color: hex, transparent: true, blending: AdditiveBlending, depthWrite: false, fog: false, opacity: 0.85, side: DoubleSide })
}

impl crate::Set {
    /// The road's traffic takes a car: lane `lane`, car number `k` of the
    /// lane's night (its kind a function of the count), its own speed, on
    /// the road at `z_enter` when the clock is `t_enter` - in at the lane's
    /// entry end and gone at its exit, never past the road's drawn ends.
    /// (The mode tells the set, from the traffic's own schedule: no draw of
    /// any stream.)
    pub fn car_take_road(&mut self, lane: Lane, k: u32, speed: f64, z_enter: f64, t_enter: f64, t_now: f64) {
        let (root, light) = Car::build(Kind::of(k));
        root.position().set(lane.x(), 0.0, z_enter);
        // (the car's nose toward -z of its own frame: travelling +z it is
        // turned to face out of the tunnel, travelling -z in)
        root.rotation().y = if lane.dir() > 0.0 { PI } else { 0.0 };
        let z0 = z_enter + lane.dir() * speed * (t_now - t_enter);
        root.position().z = z0;
        let car = Car { kind: Kind::of(k), lane, root, light, speed, z_enter, t_enter, z_prev: z0, crossed: false };
        self.root.add(&car.root);
        self.cars.push(car);
    }

    /// Once a frame: the road's traffic placed (the ones off the drawn road
    /// taken off it, the ones past the haze hidden), and the passes
    /// returned — each car that crossed your eye this frame, as (kind, lane,
    /// x, z, dir): the pass sounds as it happens, the kind's own note
    /// (`modes::tunnel_sound`)
    pub fn update_cars(&mut self, t: f64, eye_z: f64) -> Vec<(Kind, Lane, f64, f64)> {
        let mut passes = vec![];
        let mut i = 0;
        while i < self.cars.len() {
            let car = &mut self.cars[i];
            let z = car.z_at(t);
            // a pass: the car crosses your eye between this frame and the
            // last (a car already past you when the road is first drawn
            // never sounds — it crossed before you came)
            let (was, now) = ((car.z_prev - eye_z) * car.lane.dir(), (z - eye_z) * car.lane.dir());
            if !car.crossed && was < 0.0 && now >= 0.0 {
                passes.push((car.kind, car.lane, car.lane.x(), z));
                car.crossed = true;
            }
            car.z_prev = z;
            if car.place(t, eye_z) {
                i += 1;
            } else {
                let gone = self.cars.remove(i);
                self.root.remove(&gone.root);
            }
        }
        passes
    }
}
