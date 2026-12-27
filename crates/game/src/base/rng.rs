//! `rnd()`: the game's random source, with a swappable seeded stream.
//!
//! While a level is built (`with_seed`), `rnd()` draws from a mulberry32
//! generator seeded for that level, so a (run seed, level) pair always
//! rebuilds the same level. `rnd()` draws from the innermost stream pushed
//! (`with_seed`, `with_own_stream`, `with_native`), else from the native
//! generator. Work made once and cached, whenever it is first needed (the
//! canvas textures), draws from a stream of its own (`with_own_stream`): on
//! the level's stream it would shift the build, and on the native one every
//! frame after it, by what was made before.

use std::cell::RefCell;

/// mulberry32: the seeded level-build generator. Its output sequence is
/// fixed bit for bit (the recorded fixtures depend on it).
#[derive(Clone, Copy, Debug)]
pub struct Mulberry32 {
    t: u32,
}
impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Mulberry32 { t: seed }
    }
    #[inline]
    pub fn next(&mut self) -> f64 {
        self.t = self.t.wrapping_add(0x6D2B79F5);
        let mut x = self.t;
        x = (x ^ (x >> 15)).wrapping_mul(x | 1);
        x ^= x.wrapping_add((x ^ (x >> 7)).wrapping_mul(x | 61));
        ((x ^ (x >> 14)) as f64) / 4294967296.0
    }
}

struct Xorshift {
    s: [u64; 2],
}
impl Xorshift {
    fn next(&mut self) -> f64 {
        let mut s1 = self.s[0];
        let s0 = self.s[1];
        self.s[0] = s0;
        s1 ^= s1 << 23;
        s1 ^= s1 >> 17;
        s1 ^= s0;
        s1 ^= s0 >> 26;
        self.s[1] = s1;
        ((self.s[0].wrapping_add(self.s[1])) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// What `rnd()` draws from: the level's stream (counted by the trace), a
/// stream of its own (not counted), or the native generator.
enum Stream {
    Level(Mulberry32),
    Own(Mulberry32),
    /// a cosmetic per-frame stream (`frame_stream`): its value from the frame, the native generator moved once a draw
    Frame(Mulberry32),
    Native,
}

struct RngState {
    stack: Vec<Stream>,
    native: Xorshift,
    trace: u64,
    /// draws from the native stream so far (tests: what a system draws)
    native_count: u64,
}

thread_local! {
    static RNG: RefCell<RngState> = RefCell::new(RngState {
        stack: vec![],
        native: {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0x1234_5678, |d| d.as_nanos() as u64);
            let mut x = Xorshift { s: [t ^ 0x9E37_79B9_7F4A_7C15, t.rotate_left(29) ^ 0xD1B5_4A32_D192_ED03] };
            for _ in 0..8 { x.next(); }
            x
        },
        trace: 0,
        native_count: 0,
    });
}

#[inline]
pub fn rnd() -> f64 {
    RNG.with(|r| {
        let mut r = r.borrow_mut();
        let r = &mut *r;
        match r.stack.last_mut() {
            Some(Stream::Level(m)) => {
                r.trace += 1;
                m.next()
            }
            Some(Stream::Own(m)) => m.next(),
            // a frame stream's draw takes its value from the frame and moves
            // the native generator once, as the draw it replaced did: everything
            // after it (a sound's noise, a creature's choice, a replay from an
            // anchor recorded before) finds the native stream where it stood
            Some(Stream::Frame(m)) => {
                r.native_count += 1;
                r.native.next();
                m.next()
            }
            _ => {
                r.native_count += 1;
                r.native.next()
            }
        }
    })
}
/// Restart the native generator from `seed` instead of the clock, so
/// per-frame randomness (flicker, dust, creature decisions) repeats exactly:
/// reproducible headless shots and replays.
pub fn seed_native(seed: u64) {
    RNG.with(|r| {
        let mut x = Xorshift { s: [seed ^ 0x9E37_79B9_7F4A_7C15, seed.rotate_left(29) ^ 0xD1B5_4A32_D192_ED03] };
        for _ in 0..8 {
            x.next();
        }
        let mut r = r.borrow_mut();
        r.native = x;
        // (the draws counted are the stream's since its seed, whatever the
        // thread ran before: a replay in the thread that played counts alike)
        r.native_count = 0;
    });
}
/// The native generator, whatever stream is active.
pub fn native_rnd() -> f64 {
    RNG.with(|r| {
        let mut r = r.borrow_mut();
        r.native_count += 1;
        r.native.next()
    })
}

/// A stream of the frame's own, on the stack until dropped: the cosmetic
/// per-frame draws (the dust, the lamps' flicker) run inside one, keyed by the
/// floor (`key`: the run's seed and the level), the game's clock (`ticks`) and
/// a `salt` of their own, so a draw another subsystem adds or drops moves none
/// of their frames, and a replay finds the same stream at the same frame (both
/// are what an anchor keeps: `docs/plan/CONCURRENCY.md`, C4). Each of its
/// draws moves the native generator once, as the draw it replaced did, so no
/// sound's noise, creature's choice or recorded measurement shifts for it: the
/// frame's streams change what they draw, not where the others stand. A
/// painter that must not shift others' draws and is not of a frame keeps to
/// `with_own_stream`.
pub fn frame_stream(key: u64, ticks: u64, salt: u64) -> Pop {
    let mut h = key ^ ticks.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03);
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    RNG.with(|r| r.borrow_mut().stack.push(Stream::Frame(Mulberry32::new(h as u32))));
    Pop
}

pub struct Pop;
impl Drop for Pop {
    fn drop(&mut self) {
        RNG.with(|r| {
            r.borrow_mut().stack.pop();
        });
    }
}

/// Run `f` with `rnd()` drawing from mulberry32(seed).
pub fn with_seed<R>(seed: u32, f: impl FnOnce() -> R) -> R {
    RNG.with(|r| r.borrow_mut().stack.push(Stream::Level(Mulberry32::new(seed))));
    let _g = Pop;
    f()
}
/// Run `f` with `rnd()` drawing from mulberry32(seed), a stream of its own:
/// neither the level's (and not counted by its trace) nor the native one.
/// For work made once whenever it is first needed (canvas textures), so it
/// comes out the same whatever came before, and shifts nothing after it.
pub fn with_own_stream<R>(seed: u32, f: impl FnOnce() -> R) -> R {
    RNG.with(|r| r.borrow_mut().stack.push(Stream::Own(Mulberry32::new(seed))));
    let _g = Pop;
    f()
}
/// Run `f` with `rnd()` back on the native generator (canvas textures, caches).
pub fn with_native<R>(f: impl FnOnce() -> R) -> R {
    RNG.with(|r| r.borrow_mut().stack.push(Stream::Native));
    let _g = Pop;
    f()
}
/// Number of native draws so far, whatever drew them (tests: a system that
/// must draw nothing, `docs/design/CUTSCENES.md` rule 5)
pub fn native_draws() -> u64 {
    RNG.with(|r| r.borrow().native_count)
}
/// The per-frame stream as it stands, and its draws so far: what a level's
/// anchor keeps of it (`session::anchor`).
pub fn native_state() -> ([u64; 2], u64) {
    RNG.with(|r| {
        let r = r.borrow();
        (r.native.s, r.native_count)
    })
}
/// The per-frame stream put back where an anchor found it.
pub fn set_native_state(s: [u64; 2], draws: u64) {
    RNG.with(|r| {
        let mut r = r.borrow_mut();
        r.native.s = s;
        r.native_count = draws;
    });
}
/// Number of seeded draws so far (for the rand trace).
pub fn seeded_draws() -> u64 {
    RNG.with(|r| r.borrow().trace)
}

/// `rnd() * a`
#[inline]
pub fn rand1(a: f64) -> f64 {
    rnd() * a
}
/// `a + rnd() * (b - a)`
#[inline]
pub fn rand2(a: f64, b: f64) -> f64 {
    a + rnd() * (b - a)
}
/// A random integer in `a..=b`: `floor(rand2(a, b + 1))`
#[inline]
pub fn irand(a: i64, b: i64) -> i64 {
    (a as f64 + rnd() * ((b + 1) as f64 - a as f64)).floor() as i64
}
/// A random element of `a`
#[inline]
pub fn choice<T: Clone>(a: &[T]) -> T {
    a[(rnd() * a.len() as f64).floor() as usize].clone()
}
/// A random index `floor(rnd() * len)`, clamped to the last index
#[inline]
pub fn pick_index(len: usize) -> usize {
    ((rnd() * len as f64).floor() as usize).min(len.saturating_sub(1))
}

/// splitmix64: a small local stream for per-level choices that must be
/// stable per (run seed, level) without drawing from `rnd()` (seed it from
/// `current_seed` and a salt of its own).
#[derive(Clone, Copy, Debug)]
pub struct SplitMix64 {
    s: u64,
}
impl SplitMix64 {
    pub fn new(seed: u32, salt: u64) -> Self {
        SplitMix64 { s: seed as u64 ^ salt }
    }
    /// Uniform in [0, 1)
    pub fn next(&mut self) -> f64 {
        self.s = self.s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    /// Uniform in [a, b)
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + self.next() * (b - a)
    }
}

pub fn seed_for_level(rs: u32, n: i32) -> u32 {
    rs.wrapping_add((n as u32).wrapping_mul(0x9E3779B9))
}
