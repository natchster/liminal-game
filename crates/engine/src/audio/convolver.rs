//! The convolver: a direct head of 128 taps and two partitioned FFT stages
//! (128-sample blocks to 2048 samples, then 2048-sample blocks to the end of
//! the response). A stage whose input has been silent long enough for its
//! output to be zero exactly sleeps until the silence ends.

use super::{Buf, BufferData, QUANTUM};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Conv {
    ir: Vec<Vec<f32>>,   // per IR channel, normalized
    head: Vec<Vec<f32>>, // first HEAD taps (direct)
    hist: Vec<Vec<f32>>, // input history (per input channel), ring of HEAD
    hpos: usize,
    stages: Vec<Vec<Stage>>, // per output channel
    pub(super) in_ch: usize,
    /// Samples of silence, this one among them, that the input has been
    quiet: usize,
}
const HEAD: usize = 128;
struct Stage {
    b: usize,
    parts: Vec<Vec<rustfft::num_complex::Complex<f32>>>,
    fdl: Vec<Vec<rustfft::num_complex::Complex<f32>>>,
    fdl_pos: usize,
    inbuf: Vec<f32>, // 2B: previous + current block
    fill: usize,
    out: Vec<f32>, // B samples of output for the current block
    out_pos: usize,
    delay_blocks: usize,
    /// Samples of silence after which every spectrum this stage reads is
    /// zero, and so what it gives is exactly zero
    need: usize,
    /// Asleep: the input has been zero that long, and nothing is pushed
    /// (`unpushed` counts the samples `wake` has to account for)
    asleep: bool,
    unpushed: usize,
    fft: Arc<dyn rustfft::Fft<f32>>,
    ifft: Arc<dyn rustfft::Fft<f32>>,
}
impl Stage {
    fn new(h: &[f32], b: usize, offset: usize, len: usize, planner: &mut rustfft::FftPlanner<f32>) -> Stage {
        use rustfft::num_complex::Complex;
        let fft = planner.plan_fft_forward(2 * b);
        let ifft = planner.plan_fft_inverse(2 * b);
        let mut parts = vec![];
        let mut o = offset;
        while o < offset + len && o < h.len() {
            let mut v = vec![Complex::new(0.0, 0.0); 2 * b];
            for k in 0..b {
                if o + k < h.len() && o + k < offset + len {
                    v[k] = Complex::new(h[o + k], 0.0);
                }
            }
            fft.process(&mut v);
            parts.push(v);
            o += b;
        }
        let n = parts.len().max(1);
        let delay_blocks = offset / b;
        // Silence this long reaches back over every spectrum the stage will
        // read before it is overwritten, over its input, and over the block
        // its last output was made for: from then on it has nothing to do,
        // and what it would give is zero exactly
        let need = (parts.len() + delay_blocks + 1) * b;
        Stage {
            b,
            fdl: vec![vec![Complex::new(0.0, 0.0); 2 * b]; n + delay_blocks],
            fdl_pos: 0,
            parts,
            inbuf: vec![0.0; 2 * b],
            fill: 0,
            out: vec![0.0; b],
            out_pos: 0,
            delay_blocks,
            need,
            asleep: false,
            unpushed: 0,
            fft,
            ifft,
        }
    }
    /// push one input sample, return this stage's output sample
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = self.out[self.out_pos];
        self.out_pos += 1;
        self.inbuf[self.b + self.fill] = x;
        self.fill += 1;
        if self.fill == self.b {
            self.block();
        }
        y
    }
    /// Sound again after a silence it slept through. It fell asleep only
    /// once its buffers were zeros (see `need`), so nothing has to be
    /// cleared: only where the silence ended in its block, and in the
    /// output it gives in step with the samples
    fn wake(&mut self) {
        self.fill = (self.fill + self.unpushed) % self.b;
        self.out_pos = (self.out_pos + self.unpushed) % self.b;
        self.unpushed = 0;
        self.asleep = false;
    }
    fn block(&mut self) {
        use rustfft::num_complex::Complex;
        let b = self.b;
        let n = self.fdl.len();
        // spectrum of [previous, current]
        let slot = self.fdl_pos;
        for i in 0..2 * b {
            self.fdl[slot][i] = Complex::new(self.inbuf[i], 0.0);
        }
        self.fft.process(&mut self.fdl[slot]);
        // shift input
        self.inbuf.copy_within(b..2 * b, 0);
        self.fill = 0;
        // output for the next block: Σ_p H_p · X_{cur - (delay-1) - p}
        let mut acc = vec![Complex::new(0.0f32, 0.0); 2 * b];
        for (p, hp) in self.parts.iter().enumerate() {
            let back = (self.delay_blocks.saturating_sub(1)) + p;
            if back >= n {
                break;
            }
            let idx = (slot + n - back) % n;
            let x = &self.fdl[idx];
            for i in 0..2 * b {
                acc[i] += hp[i] * x[i];
            }
        }
        self.ifft.process(&mut acc);
        let scale = 1.0 / (2 * b) as f32;
        for i in 0..b {
            self.out[i] = acc[b + i].re * scale;
        }
        self.out_pos = 0;
        self.fdl_pos = (slot + 1) % n;
    }
}
impl Conv {
    pub(super) fn build(&mut self, data: &BufferData, normalize: bool) {
        let mut ir: Vec<Vec<f32>> = data.channels.clone();
        if normalize {
            let (mut power, mut n) = (0.0f64, 0usize);
            for c in &ir {
                for &s in c {
                    power += (s as f64) * (s as f64);
                }
                n += c.len();
            }
            let mut p = (power / n.max(1) as f64).sqrt();
            if !p.is_finite() || p < 0.000125 {
                p = 0.000125;
            }
            let scale = (1.0 / p) * 0.00125 * (44100.0 / data.sample_rate.max(1.0));
            for c in ir.iter_mut() {
                for s in c.iter_mut() {
                    *s = (*s as f64 * scale) as f32;
                }
            }
        }
        let mut planner = rustfft::FftPlanner::<f32>::new();
        self.head = ir.iter().map(|c| c.iter().take(HEAD).copied().collect()).collect();
        self.stages = ir
            .iter()
            .map(|c| {
                let mut st = vec![];
                if c.len() > HEAD {
                    st.push(Stage::new(c, 128, 128, 2048 - 128, &mut planner));
                }
                if c.len() > 2048 {
                    st.push(Stage::new(c, 2048, 2048, c.len() - 2048, &mut planner));
                }
                st
            })
            .collect();
        self.ir = ir;
        self.hist = vec![vec![0.0; HEAD]; 2];
        self.hpos = 0;
        self.quiet = 0;
    }
    pub(super) fn process(&mut self, input: &Buf, out: &mut Buf) {
        if self.ir.is_empty() {
            out.clear();
            return;
        }
        let irc = self.ir.len().min(2);
        out.ch = 2;
        let mono_in = input.ch == 1 || irc == 1;
        let m = input.mono();
        for i in 0..QUANTUM {
            self.hpos = (self.hpos + 1) % HEAD;
            let (xl, xr) = if mono_in { (m[i], m[i]) } else { (input.d[0][i], input.d[1][i]) };
            self.hist[0][self.hpos] = xl;
            self.hist[1][self.hpos] = xr;
            // silence: how many samples, this one among them, have been zero
            let quiet = if xl == 0.0 && xr == 0.0 {
                self.quiet += 1;
                self.quiet
            } else {
                self.quiet = 0;
                0
            };
            for c in 0..2 {
                let ic = if irc == 1 { 0 } else { c };
                let h = &self.head[ic];
                let hist = &self.hist[if mono_in { 0 } else { c }];
                let mut y = 0.0f32;
                // (a history of zeros sums to zero, whatever the taps)
                if quiet < HEAD {
                    let mut p = self.hpos;
                    for &hk in h.iter() {
                        y += hk * hist[p];
                        p = if p == 0 { HEAD - 1 } else { p - 1 };
                    }
                }
                let x = if mono_in {
                    xl
                } else if c == 0 {
                    xl
                } else {
                    xr
                };
                if irc == 1 && c == 1 {
                    out.d[1][i] = out.d[0][i];
                    continue;
                }
                for st in self.stages[ic].iter_mut() {
                    if quiet >= st.need {
                        // (asleep: nothing to add, and nothing to push)
                        st.asleep = true;
                        st.unpushed += 1;
                    } else {
                        if st.asleep {
                            st.wake();
                        }
                        y += st.tick(x);
                    }
                }
                out.d[c][i] = y;
            }
        }
        if irc == 1 {
            out.d[1] = out.d[0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::AudioContext;

    /// `n` samples of the same noise every time
    fn burst(n: usize, seed: u32) -> Vec<f32> {
        let mut s = seed.wrapping_mul(2654435761).wrapping_add(12345);
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(1664525).wrapping_add(1013904223);
                (s >> 8) as f32 / 16777216.0 * 2.0 - 1.0
            })
            .collect()
    }

    /// A convolver fed a burst, a silence longer than its response, and a
    /// second burst gives what a direct convolution of that input gives: a
    /// stage that slept through the silence keeps nothing of the burst
    /// before and starts the next one where the silence ended
    #[test]
    fn a_convolver_that_slept_gives_what_one_that_did_not_would() {
        let sr = 48_000.0;
        // a response of 6000 samples (0.125 s): decaying noise, a different one a side
        let ir_len = 6000;
        let ir = |seed: u32| {
            let mut v = burst(ir_len, seed);
            for (k, s) in v.iter_mut().enumerate() {
                *s *= (-(k as f64) / 900.0).exp() as f32;
            }
            v
        };
        let (irl, irr) = (ir(11), ir(23));
        // the input: a burst at 0, silence, a burst at a block boundary half a second on
        let (b1, b2) = (burst(2000, 5), burst(2000, 6));
        let second = 24_064usize;
        let frames = second + 2000;
        // two contexts fed the same sources: one through the convolver, one
        // straight to the output (what the convolver was given, sample for sample)
        let feed = |through: bool| {
            let ac = AudioContext::new_offline(sr);
            let buf = ac.create_buffer(2, ir_len, sr);
            buf.channel_mut(0).copy_from_slice(&irl);
            buf.channel_mut(1).copy_from_slice(&irr);
            let conv = ac.create_convolver();
            conv.set_normalize(true);
            conv.set_buffer(&buf);
            if through {
                conv.connect(&ac.destination());
            }
            let tap = if through { conv.clone() } else { ac.destination() };
            let mut keep = vec![];
            for (data, at) in [(&b1, 0.0), (&b2, second as f64 / sr)] {
                let b = ac.create_buffer(1, data.len(), sr);
                b.channel_mut(0).copy_from_slice(data);
                let src = ac.create_buffer_source();
                src.set_buffer(&b);
                src.connect(&tap);
                src.start(at);
                keep.push((b, src));
            }
            let out = ac.render_offline(frames);
            (out, keep)
        };
        let (out, _keep) = feed(true);
        let (dry, _keep_dry) = feed(false);
        let x: Vec<f64> = (0..frames).map(|n| dry[2 * n] as f64).collect();
        assert!(
            x[10].abs() > 0.0 && x[second + 10].abs() > 0.0 && x[2100] == 0.0 && x[second - 10] == 0.0,
            "the two bursts and the silence between"
        );
        // the response as the engine made it (`Conv::build`'s normalization)
        let power: f64 = irl.iter().chain(irr.iter()).map(|s| (*s as f64) * (*s as f64)).sum();
        let p = (power / (2 * ir_len) as f64).sqrt();
        let scale = (1.0 / p) * 0.00125 * (44100.0 / sr);
        for (c, h) in [&irl, &irr].into_iter().enumerate() {
            let (mut worst, mut peak, mut at) = (0f64, 0f64, 0usize);
            for n in 0..frames {
                let mut y = 0f64;
                for k in 0..ir_len.min(n + 1) {
                    y += (h[k] as f64 * scale) as f32 as f64 * x[n - k];
                }
                let d = (out[2 * n + c] as f64 - y).abs();
                if d > worst {
                    (worst, at) = (d, n);
                }
                peak = peak.max(y.abs());
            }
            println!("channel {c}: peak {peak:.6}, worst difference {worst:.3e} at {at} ({:.2e} of the peak)", worst / peak);
            assert!(worst < 1e-3 * peak, "channel {c}: {worst} off at {at}, the peak is {peak}");
        }
        // and between the two: nothing at all, from the first block that is
        // made of silence alone (the long stage's blocks are 2048 samples)
        let clear = (2000 + ir_len + 2048).div_ceil(2048) * 2048;
        for n in clear..second {
            assert!(out[2 * n] == 0.0 && out[2 * n + 1] == 0.0, "sample {n} is {} / {}", out[2 * n], out[2 * n + 1]);
        }
    }
}
