//! The cars on the road behind the glass (W9, `docs/plan/ASSETS.md`, *The
//! cars on the road*): rare night traffic, a car seen and heard as one
//! event. Made from numbers as the set is (no model file), fine for the
//! glance through the barrier at 3-10 m and road speed: the body's
//! silhouette, the glasshouse dark (a driver a shape at most, never clearly
//! seen), the lamps' light on the road ahead, tail lamps red. Their times
//! are the sound's own (`modes::tunnel_sound`: a function of the count, no
//! draw of any stream) - the game's mode tells the set when one passes.
use engine::prelude::*;

/// The near lane's x (the sound's own `LANE_X`)
pub const LANE_X: f64 = 3.2;
/// Road speed, m/s (50 km/h: a car passes in about four seconds)
pub const SPEED: f64 = 14.0;
/// How long a car is in view either side of its pass, s
pub const PASS: f64 = 2.8;

/// A kind of car (the kinds of a city tunnel's night: a full-size sedan, an
/// SUV, an orange taxi)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sedan,
    Suv,
    Taxi,
}

/// Which car of the night number `k` is (no draw: a function of the count)
pub fn kind_of(k: u32) -> Kind {
    match (k * 7 + 1) % 3 {
        0 => Kind::Sedan,
        1 => Kind::Suv,
        _ => Kind::Taxi,
    }
}

/// One car on the road: its meshes, where it passes you (z), the way it
/// travels (+1 out of the tunnel toward the portal) and when it passes
pub struct Car {
    pub kind: Kind,
    pub root: Obj,
    /// where it passes you (z) and the way it travels
    pub z_pass: f64,
    pub dir: f64,
    t_pass: f64,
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

impl Car {
    /// A car of `kind`, built from numbers: the body, the dark glasshouse,
    /// the wheels, the lamps
    fn build(kind: Kind) -> Obj {
        let (paint_hex, len, tall, high) = match kind {
            // (the paints as the road's lamps leave them: a night car is a
            // dark shape, its colour a whisper)
            Kind::Sedan => (0x585c62, 4.9, 0.62, 0.55),
            Kind::Suv => (0x23262a, 4.8, 0.78, 0.62),
            Kind::Taxi => (0xa86219, 4.8, 0.62, 0.55),
        };
        // (the road's lamps are baked into the road, not live: the car's
        // body is drawn as the set's surfaces are - the paint as the road's
        // own wash sees it - with the lamps' light drawn where it falls)
        let paint = basic_mat!({ color: paint_hex });
        // (the windows dark, a whisper of the tunnel's lights in them: a
        // driver a shape at most, never clearly seen)
        let glass = basic_mat!({ color: 0x1a2026 });
        let tyre = basic_mat!({ color: 0x08090b });
        let lamp = basic_mat!({ color: 0xfff3d6, fog: false });
        let tail = basic_mat!({ color: 0xff2416, fog: false });
        let g = group();
        // the body, and its glasshouse set back from its nose (the rake a
        // glance reads): nothing of the panels, only the silhouette
        // (the car's length along z, its travel: box_geo is (w, h, d))
        let body = mesh(box_geo!(1.9, tall, len), &paint);
        body.position().set(0.0, 0.35 + tall / 2.0, 0.0);
        g.add(&body);
        let house = mesh(box_geo!(1.72, high, len * 0.52), &glass);
        house.position().set(0.0, 0.35 + tall + high / 2.0 - 0.03, len * 0.06);
        g.add(&house);
        // a taxi's roof sign
        if kind == Kind::Taxi {
            let sign = mesh(box_geo!(0.5, 0.24, 0.14), &lamp);
            sign.position().set(0.0, 0.35 + tall + high + 0.07, len * 0.06);
            g.add(&sign);
        }
        // the wheels
        for (sx, sz) in [(-0.86, len * 0.31), (0.86, len * 0.31), (-0.86, -len * 0.31), (0.86, -len * 0.31)] {
            let wheel = mesh(cyl_geo!(0.33, 0.33, 0.24, 10), &tyre);
            wheel.rotation().z = PI / 2.0;
            wheel.position().set(sx, 0.33, sz);
            g.add(&wheel);
        }
        // the headlamps at its nose, the tail lamps at its tail (the car
        // drawn nose toward its travel; the light ahead of it)
        for sx in [-0.66, 0.66] {
            let h = mesh(box_geo!(0.42, 0.1, 0.1), &lamp);
            h.position().set(sx, 0.35 + tall * 0.7, -len / 2.0 - 0.03);
            g.add(&h);
            // the lamp's glow, seen a way off (a plane across the car's nose)
            let hg = mesh(plane_geo!(0.7, 0.28), glow_mat(0xffedc4));
            hg.position().set(sx, 0.35 + tall * 0.7, -len / 2.0 - 0.12);
            g.add(&hg);
            let t = mesh(box_geo!(0.42, 0.1, 0.1), &tail);
            t.position().set(sx, 0.35 + tall * 0.75, len / 2.0 + 0.03);
            g.add(&t);
            let tg = mesh(plane_geo!(0.5, 0.2), glow_mat(0xff2008));
            tg.position().set(sx, 0.35 + tall * 0.75, len / 2.0 + 0.12);
            g.add(&tg);
        }
        // its light on the road ahead: a pool that moves with it (the road
        // itself is baked and takes no light, so the pool is drawn)
        {
            let pool = mesh(plane_geo!(3.0, 9.0), pool_mat());
            pool.rotation().x = -PI / 2.0;
            pool.position().set(0.0, 0.02, -len / 2.0 - 4.2);
            g.add(&pool);
        }
        // its light on the barrier's wall (the road's own light is the pool)
        let light = point_light!(0xfff0d0, 5.0, 13.0, 1.8);
        light.position().set(0.0, 0.8, -len / 2.0 - 3.0);
        g.add(&light);
        // and its shadow on the road, under it (the road takes no light, so
        // the shadow is drawn as the pool is)
        let shadow = mesh(plane_geo!(2.3, len + 0.7), shadow_mat());
        shadow.rotation().x = -PI / 2.0;
        shadow.position().set(0.0, 0.01, 0.0);
        g.add(&shadow);
        g
    }

    /// A car passing `z_pass` (the player's frame), travelling `dir` (+1 out
    /// of the tunnel): in view from `PASS` before its pass to `PASS` after
    pub fn new(kind: Kind, z_pass: f64, dir: f64, t_pass: f64, t: f64) -> Car {
        let root = Self::build(kind);
        root.position().set(LANE_X, 0.0, z_pass + dir * SPEED * (t - t_pass));
        // (the car's nose toward -z of its own frame: travelling +z it is
        // turned to face out of the tunnel, travelling -z in)
        root.rotation().y = if dir > 0.0 { PI } else { 0.0 };
        Car { kind, root, z_pass, dir, t_pass }
    }

    /// Where it is at the way in's clock `t`
    pub fn z_at(&self, t: f64) -> f64 {
        self.z_pass + self.dir * SPEED * (t - self.t_pass)
    }

    /// Move it to `z`; whether it is still in view (within `PASS` of its
    /// pass either side)
    pub fn place(&self, t: f64) -> bool {
        let z = self.z_at(t);
        let gone = (z - self.z_pass) * self.dir > SPEED * PASS;
        self.root.position().z = z;
        !gone
    }
}

impl crate::Set {
    /// A car passes: number `k` of the night (its kind a function of the
    /// count), passing `z_pass` at `t_pass`, travelling `dir` - in view from
    /// `PASS` before to `PASS` after. (The mode tells the set, from the
    /// sound's own schedule: a car is seen and heard as one event.)
    pub fn car_pass(&mut self, k: u32, z_pass: f64, dir: f64, t_pass: f64, t: f64) {
        let car = Car::new(kind_of(k), z_pass, dir, t_pass, t);
        self.root.add(&car.root);
        self.cars.push(car);
    }

    /// Once a frame: the cars in view placed (the far ones let go), the
    /// passed ones taken off the road
    pub fn update_cars(&mut self, t: f64) {
        let mut i = 0;
        while i < self.cars.len() {
            if self.cars[i].place(t) {
                i += 1;
            } else {
                self.cars.remove(i);
            }
        }
    }
}
