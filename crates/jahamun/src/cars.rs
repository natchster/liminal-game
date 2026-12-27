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
/// SUV, a taxi)
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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

    /// The paints a kind wears, each with its share of its kind's cars: the
    /// real model's own colours at its launch, as Korean roads carry them
    /// (white, black and the greys most of the road, the blues and the
    /// signature colours the few). The sedan is the K5 DL3's six (Snow
    /// White Pearl, Aurora Black Pearl, Interstellar Grey, Steel Grey,
    /// Gravity Blue, Yacht Blue), the SUV the Sportage R's eight (Clear
    /// White, Cherry Black, Bright Silver, Mineral Silver, Vintage Blue,
    /// Sand Track, Signal Red, Techno Orange), the taxi Seoul's own (the
    /// corporate taxis' orange, white and silver since 2021, and the
    /// private taxis' black and grey; `docs/research/jahamun-cars.md`).
    /// The hexes are the swatches' by eye, a night's paint the lamps catch
    pub fn paints(self) -> &'static [(u32, u32)] {
        match self {
            Kind::Sedan => &[(0xe4e5e2, 35), (0x121316, 25), (0x3b3f44, 15), (0x6b7075, 15), (0x243b63, 5), (0x3f5a74, 5)],
            Kind::Suv => &[
                (0xe9e9e6, 30),
                (0x131315, 25),
                (0xb8bbbd, 15),
                (0x8b9092, 10),
                (0x3d5368, 7),
                (0xbfae90, 5),
                (0xa01c20, 4),
                (0xd0641c, 4),
            ],
            Kind::Taxi => &[(0xd9902f, 45), (0xe4e5e2, 20), (0xb8bbbd, 15), (0x121316, 10), (0x3b3f44, 10)],
        }
    }
}

/// SplitMix64's finaliser over a word, twice (the game's own `base::rng`
/// has it; this crate cannot reach that): the seed, the lane and the count
/// packed each into its own bits of a word, and a word comes back with no
/// bit of them legible in it - the fields overlapped (a seed and a count
/// XORed together) still showed in the paints' shares
fn mix(mut z: u64) -> u64 {
    for _ in 0..2 {
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
    }
    z
}

/// The salt of the cars' paints: a roll of their own, so no other seed's
/// use shares it
const PAINT_SALT: u64 = 0x6a61_6861_6d75_6e02;

/// The paint of a lane's car `k` in a run of `seed`: a function of the
/// run's seed, the lane and the count (no draw of any stream, as the
/// traffic's times are), taken over the kind's paints by their shares - so
/// two runs meet two roads, and the same run the same cars. (The seed in
/// the high word, the lane at bit 31, the count below it, which a count
/// never reaches.)
pub fn paint_of(kind: Kind, seed: u32, lane: Lane, k: u32) -> u32 {
    let paints = kind.paints();
    let total: u32 = paints.iter().map(|p| p.1).sum();
    let roll = (mix((((seed as u64) << 32) | ((lane as u64) << 31) | (k as u64)) ^ PAINT_SALT) >> 32) as u32 % total;
    let mut up_to = 0;
    for (hex, share) in paints {
        up_to += share;
        if roll < up_to {
            return *hex;
        }
    }
    paints[0].0
}

/// One car on the road: its meshes, its lane, its own speed, where and when
/// it took the road
pub struct Car {
    pub kind: Kind,
    /// its number in the lane's night
    pub k: u32,
    /// its paint (`paint_of`: the run's seed, its lane and its count)
    pub paint: u32,
    pub lane: Lane,
    pub root: Obj,
    /// its lamp's light and the ceiling fill over it (on only when the car
    /// is near enough that their light is worth the shading)
    light: Obj,
    fill: Obj,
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

/// Where a loaded car keeps the parts of one name, as (y, x_outer): the
/// height its geometry gathers at (the mean over its vertices - the lit
/// lenses, not a housing's stray trim below them) and the furthest it
/// reaches from the middle; the place the game's lit boxes sit by
fn parts_place(parts: &[crate::assets::CarPart], name: &str) -> Option<(f64, f64)> {
    let mut sy = 0.0f64;
    let mut xa = 0.0f64;
    let mut n = 0usize;
    for p in parts {
        if p.name != name {
            continue;
        }
        let pos = p.geo.0.borrow().position.clone();
        for i in (0..pos.len()).step_by(3) {
            sy += pos[i + 1] as f64;
            xa = xa.max(pos[i].abs() as f64);
            n += 1;
        }
    }
    (n > 0).then(|| (sy / n as f64, xa))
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
        self.light.set_intensity(if near { 7.0 } else { 0.0 });
        self.fill.set_intensity(if near { 16.0 } else { 0.0 });
        // (a car never runs past the road's drawn ends)
        let off = (self.lane.exit() - z) * self.lane.dir();
        off > 0.0
    }
}

impl Car {
    /// A car of `kind` built in its `paint`: the body, the glasshouse, the
    /// wheels with their rims, the lamps and their light
    fn build(kind: Kind, paint_hex: u32) -> (Obj, Obj, Obj) {
        // the kind's own numbers: its length and its half-width (the
        // models' own, so the lamp boxes sit at the real ends); its paint is
        // the run's own draw (`paint_of`)
        let (len, w) = match kind {
            // (the K5's model: 4.84 m, 1.86 across)
            Kind::Sedan => (4.84, 0.93),
            // (the Sportage's model: 4.32 m, 1.74 across)
            Kind::Suv => (4.32, 0.87),
            // (the taxi: the sedan's body)
            Kind::Taxi => (4.84, 0.93),
        };
        let g = group();
        let nose = -len / 2.0;
        // the body, the glasshouse and the wheels: the open model imported
        // in the local Blender (`assets/src/jahamun/import_cars2.py`, W21)
        // and turned to the game's frame (W24) - each part its own mesh,
        // the game painting and lighting them (the glass dark and
        // high-gloss, the tyres black, the rims metallic)
        let parts_car = crate::assets::car_parts(crate::assets::car_bin(match kind {
            Kind::Sedan => "sedan",
            Kind::Suv => "suv",
            Kind::Taxi => "taxi",
        }));
        // the model's own roof: its highest vertex. (The kind's number was
        // the real car's, 1.44 and 1.74; the open models sit lower, and the
        // taxi's sign and the SUV's rails floated a hand above the roof.)
        let mut roof = 0.0f64;
        for p in &parts_car {
            let pos = p.geo.0.borrow().position.clone();
            for v in pos.as_chunks::<3>().0 {
                roof = roof.max(v[1] as f64);
            }
        }
        {
            let parts: Vec<(String, Geo)> = parts_car.iter().map(|p| (p.name.clone(), p.geo.clone())).collect();
            // (the paint a flat night tint: the models' own scan UVs vary in
            // scale, so a grain map reads uneven on them)
            let paint = phong!({ color: paint_hex, specular: 0xe2e6ea, shininess: 110.0, emissive: Color::rgb_linear(0.05, 0.052, 0.056) });
            let glass = phong!({ color: 0x1a232c, specular: 0xd8e2ea, shininess: 200.0, emissive: Color::rgb_linear(0.02, 0.022, 0.026) });
            let tyre = phong!({ color: 0x1e2126, specular: 0x30363c, shininess: 40.0, emissive: Color::rgb_linear(0.03, 0.031, 0.034) });
            // the lamp housings: a dark bezel the game's lit lamps sit in
            // (the tail lamps' own housings the same, their red the game's);
            // the plate: a pale slab; the chrome: the brightwork; the
            // interior: dark shapes behind the glass
            let lamp_house = phong!({ color: 0x15171b, specular: 0x585f66, shininess: 90.0 });
            let plate = phong!({ color: 0xc8c4ba, specular: 0x909090, shininess: 60.0 });
            let chrome = phong!({ color: 0x565c62, specular: 0xd0d6da, shininess: 150.0, emissive: Color::rgb_linear(0.02, 0.021, 0.023) });
            let interior = phong!({ color: 0x14151a, specular: 0x2a2e34, shininess: 10.0 });
            let rim = phong!({ color: 0x868e96, specular: 0xd8e0e6, shininess: 160.0, emissive: Color::rgb_linear(0.13, 0.134, 0.14) });
            for (name, geo) in &parts {
                let mat = match name.as_str() {
                    "body" => paint.clone(),
                    "glass" => glass.clone(),
                    "tyre" => tyre.clone(),
                    // the lamp housings (the game's lit lamps sit in them;
                    // the tail lamps their own part since W25), the plate,
                    // the chrome (the brightwork, the badges), and the
                    // interior seen through the glass
                    "lamp" | "tail" => lamp_house.clone(),
                    "plate" => plate.clone(),
                    "chrome" => chrome.clone(),
                    "interior" => interior.clone(),
                    _ => rim.clone(),
                };
                let m = mesh(geo.clone(), &mat);
                m.set_name(&format!("car_{name}"));
                g.add(&m);
            }
        }

        // (the model's body carries the rest: the wells, the glasshouse,
        // the wheels, and no hand-added mirrors - at night the boxes read
        // as debris beside it)
        let (gz0, gz1) = (nose + len * 0.30, nose + len * 0.72);
        // the lamps: the headlamps' bars at the nose (with a running light
        // under each), the tail lamps' red at the tail. (The car is drawn
        // nose toward -z: the light ahead of it. The bars stand proud of
        // the body's faces, at the ends' own planes.)
        // the tail lamps where the model keeps them: its own `tail` part
        // (the K5 names its light_rear objects; W22 took the headlamps'
        // bounds for them, chrome having taken the tail lamps first). The
        // lit boxes sit at the height the part's geometry gathers at, their
        // outer edge at its outermost, proud of the body's own tail face
        // (the housings sit recessed into it - at their own z the body
        // overhangs the light). A model that names no tail lamps (the
        // Sportage's are in its body's own materials) has no measure of
        // them: its boxes keep the headlamps' height, flush with the flank
        let (ty, x_outer) = match parts_place(&parts_car, "tail") {
            Some((y, x)) => (y, x),
            None => (parts_place(&parts_car, "lamp").expect("every model names its headlamps").0, w),
        };
        let tz = -nose + 0.02;
        // (the box 0.34 across: its centre a half in from the lamp's outer edge)
        let tx = x_outer - 0.17;
        for sx in [-1.0, 1.0] {
            let h = mesh(box_geo!(0.38, 0.07, 0.09), basic_mat!({ color: 0xd8c8a4, fog: false }));
            h.position().set(sx * (w - 0.34), 0.62, nose - 0.045);
            g.add(&h);
            let drl = mesh(box_geo!(0.30, 0.025, 0.04), basic_mat!({ color: 0xa8b4be, fog: false }));
            drl.position().set(sx * (w - 0.30), 0.55, nose - 0.035);
            g.add(&drl);
            let t = mesh(box_geo!(0.34, 0.06, 0.08), basic_mat!({ color: 0xff2014, fog: false }));
            t.position().set(sx * tx, ty, tz + 0.03);
            g.add(&t);
            // the lamp's glow, seen a way off
            let hg = mesh(plane_geo!(0.62, 0.24), glow_mat(0xd0b888));
            hg.position().set(sx * (w - 0.34), 0.62, nose - 0.14);
            g.add(&hg);
            let tg = mesh(plane_geo!(0.5, 0.2), glow_mat(0xe01408));
            tg.position().set(sx * tx, ty, tz + 0.12);
            g.add(&tg);
        }
        // the taxi's lit vacant sign on the roof: the lit box, its two
        // faces saying 빈차 (vacant) as the city's taxis do at night
        if kind == Kind::Taxi {
            let sign = mesh(box_geo!(0.46, 0.16, 0.15), sign_mat());
            sign.position().set(0.0, roof + 0.085, gz0 + (gz1 - gz0) * 0.5);
            g.add(&sign);
        }
        // a rear plate, as every car on the city's roads carries: white,
        // the city's name and its number, at the tail's middle (the plane
        // faces +z, the tail's own way: seen from behind, its text the
        // right way round)
        {
            let plate = mesh(plane_geo!(0.44, 0.11), plate_mat());
            plate.position().set(0.0, 0.5, -nose + 0.02);
            g.add(&plate);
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
        // on only when the car is near, for every lit pixel pays for it)
        let light = point_light!(0xfff0d0, 7.0, 15.0, 1.8);
        light.position().set(0.0, 0.8, nose - 3.0);
        g.add(&light);
        // and the road's own light over it, the fixtures down the bore on
        // its walkway side: a fill from above and aside, the paint's flank
        // catching it as a car's does under a tunnel's lamps (the road's
        // fixtures are baked for the road, so the car carries its own)
        let fill = point_light!(0xf4f0e6, 16.0, 6.5, 2.0);
        fill.position().set(-2.2, 2.3, 0.0);
        g.add(&fill);
        // and its shadow on the road, under it (the road takes no light, so
        // the shadow is drawn as the pool is)
        {
            let shadow = mesh(plane_geo!(2.3, len + 0.7), shadow_mat());
            shadow.rotation().x = -PI / 2.0;
            shadow.position().set(0.0, 0.01, 0.0);
            g.add(&shadow);
        }
        (g, light, fill)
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
            let across = (1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0)).max(0.0).dpowi(2);
            let a = (1.0 - v).dpowi(2) * across;
            let i = ((y * w + x) * 4) as usize;
            px[i] = 255;
            px[i + 1] = 232;
            px[i + 2] = 190;
            px[i + 3] = (a * 150.0) as u8;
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
    // a shadow that fades from its middle to its ends and edges (a contact
    // patch under the car, its darkest where the wheels press)
    let (w, h) = (32u32, 128u32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f64 / (w - 1) as f64, y as f64 / (h - 1) as f64);
            let across = (1.0 - (2.0 * u - 1.0).dpowi(2)).max(0.0);
            let along = (1.0 - (2.0 * v - 1.0).dpowi(8)).max(0.0);
            let a = (across * 0.75 + 0.25) * along;
            let i = ((y * w + x) * 4) as usize;
            px[i] = 30;
            px[i + 1] = 33;
            px[i + 2] = 38;
            px[i + 3] = (a * 135.0) as u8;
        }
    }
    let mut c = Canvas::new(w, h);
    let img = ImageData { width: w, height: h, data: px };
    c.put_image_data(&img, 0, 0);
    basic_mat!({ map: c.to_tex(), transparent: true, blending: NormalBlending, depthWrite: false, fog: false, side: DoubleSide })
}

/// A lamp's glow at a distance: a small additive plane
fn glow_mat(hex: u32) -> Mat {
    // a lamp's halo, not a rectangle: dim, additive, seen a way off (the
    // near car's own lamp boxes carry the light up close)
    basic_mat!({ color: hex, transparent: true, blending: AdditiveBlending, depthWrite: false, fog: false, opacity: 0.55, side: DoubleSide })
}

/// The taxi's lit vacant sign: the lit box, 빈차 (vacant) on its faces, as
/// the city's taxis carry at night (the set's own way with Korean text, as
/// the portal's sign is drawn; the box's own UVs map the long faces)
fn sign_mat() -> Mat {
    let (w, h) = (128u32, 64u32);
    let mut c = Canvas::new(w, h);
    c.set_fill_style("#c9b25a");
    c.fill_rect(0, 0, w as f64, h as f64);
    c.set_fill_style("#241d08");
    c.set_font("bold 42px 'Apple SD Gothic Neo', sans-serif");
    c.set_text_align("center");
    c.set_text_baseline("middle");
    c.fill_text("빈차", w as f64 / 2.0, h as f64 / 2.0);
    basic_mat!({ map: c.to_tex(), emissive: Color::rgb_linear(0.85, 0.78, 0.42), fog: false })
}

/// A rear number plate: white, the city's name and a number (the same on
/// every car — a glance at a passing one never reads it)
fn plate_mat() -> Mat {
    let (w, h) = (256u32, 64u32);
    let mut c = Canvas::new(w, h);
    c.set_fill_style("#e8e8e4");
    c.fill_rect(0, 0, w as f64, h as f64);
    c.set_fill_style("#20242c");
    c.set_font("bold 34px 'Apple SD Gothic Neo', sans-serif");
    c.set_text_align("center");
    c.set_text_baseline("middle");
    c.fill_text("서울 12가 3456", w as f64 / 2.0, h as f64 / 2.0);
    basic_mat!({ map: c.to_tex(), fog: false })
}

impl crate::Set {
    /// The road's traffic takes a car: lane `lane`, car number `k` of the
    /// lane's night (its kind a function of the count, its paint of the
    /// run's seed, the lane and the count), its own speed, on the road at
    /// `z_enter` when the clock is `t_enter` - in at the lane's entry end
    /// and gone at its exit, never past the road's drawn ends. (The mode
    /// tells the set, from the traffic's own schedule: no draw of any
    /// stream.)
    pub fn car_take_road(&mut self, lane: Lane, k: u32, speed: f64, z_enter: f64, t_enter: f64, t_now: f64) {
        let kind = Kind::of(k);
        let paint = paint_of(kind, self.paint_seed, lane, k);
        let (root, light, fill) = Car::build(kind, paint);
        root.position().set(lane.x(), 0.0, z_enter);
        // (the car's nose toward -z of its own frame: travelling +z it is
        // turned to face out of the tunnel, travelling -z in)
        root.rotation().y = if lane.dir() > 0.0 { PI } else { 0.0 };
        let z0 = z_enter + lane.dir() * speed * (t_now - t_enter);
        root.position().z = z0;
        let car = Car { kind, k, paint, lane, root, light, fill, speed, z_enter, t_enter, z_prev: z0, crossed: false };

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Every kind wears at least five paints, and over many runs' cars each
    /// of them is dealt its share (white the most, the signature colours the
    /// fewest); the paint is a function of (seed, lane, k) - the same car
    /// the same paint, call it as you will - and two seeds deal two roads
    #[test]
    fn every_kind_wears_its_paints_and_the_seed_deals_them() {
        for kind in [Kind::Sedan, Kind::Suv, Kind::Taxi] {
            let paints = kind.paints();
            assert!(paints.len() >= 5, "{kind:?}: {} paints", paints.len());
            let total: u32 = paints.iter().map(|p| p.1).sum();
            let mut dealt = BTreeMap::new();
            let (seeds, counts) = (200u32, 100u32);
            let n = seeds * 2 * counts;
            for seed in 0..seeds {
                for lane in [Lane::Near, Lane::Far] {
                    for k in 1..=counts {
                        let paint = paint_of(kind, seed, lane, k);
                        assert_eq!(paint, paint_of(kind, seed, lane, k), "{kind:?}: not a function of its inputs");
                        *dealt.entry(paint).or_insert(0u32) += 1;
                    }
                }
            }
            assert_eq!(dealt.len(), paints.len(), "{kind:?}: a paint never dealt");
            for (hex, share) in paints {
                let got = dealt[hex] as f64 / n as f64;
                let want = *share as f64 / total as f64;
                assert!((got - want).abs() < 0.015, "{kind:?} {hex:#x}: {got:.3} of the cars against a share of {want:.3}");
            }
        }
        let road = |seed| (1..=30).map(|k| paint_of(Kind::of(k), seed, Lane::Near, k)).collect::<Vec<_>>();
        assert_ne!(road(4242), road(7), "two seeds, one road");
        assert_eq!(road(4242), road(4242), "a run's road is its own");
    }
}
