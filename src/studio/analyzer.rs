//! Short, windowed FFT shared by all Equalizer views.
use std::f32::consts::TAU;

const N: usize = 1024;
pub(super) struct Analyzer {
    history: [f32; N],
    next: usize,
    window: [f32; N],
    roots: [(f32, f32); N / 2],
    bands: [usize; N / 2],
    levels: [f32; 32],
}

impl Analyzer {
    pub fn new(rate: u32) -> Self {
        let hz = rate as f32 / N as f32;
        let upper = (16000. / hz).min(511.);
        Self {
            history: [0.; N],
            next: 0,
            levels: [0.; 32],
            window: std::array::from_fn(|n| 0.5 - 0.5 * (TAU * n as f32 / N as f32).cos()),
            roots: std::array::from_fn(|n| (-TAU * n as f32 / N as f32).sin_cos()),
            // Linear spacing at low frequencies, logarithmic towards treble.
            bands: std::array::from_fn(|i| {
                let pos = (1. + i as f32 / 12.).ln() / (1. + upper / 12.).ln();
                ((pos * 32.) as usize).min(31)
            }),
        }
    }
    pub fn push(&mut self, v: f32) {
        self.history[self.next] = if v.is_finite() { v.clamp(-1., 1.) } else { 0. };
        self.next = (self.next + 1) % N;
    }
    pub fn levels(&mut self, signal: bool, dt: f32) -> [f32; 32] {
        let mut peaks = [0_f32; 32];
        if signal {
            let mut data = [(0., 0.); N];
            for (i, &weight) in self.window.iter().enumerate() {
                let index = i.reverse_bits() >> (usize::BITS - N.ilog2());
                data[index].0 = self.history[(self.next + i) % N] * weight;
            }
            let mut half = 1;
            while half < N {
                for group in data.chunks_exact_mut(half * 2) {
                    let (lo, hi) = group.split_at_mut(half);
                    for j in 0..half {
                        let (sin, cos) = self.roots[j * N / (half * 2)];
                        let (x, y) = hi[j];
                        let (r, i) = (x * cos - y * sin, x * sin + y * cos);
                        hi[j] = (lo[j].0 - r, lo[j].1 - i);
                        lo[j] = (lo[j].0 + r, lo[j].1 + i);
                    }
                }
                half *= 2;
            }
            for (&(x, y), &band) in data.iter().zip(&self.bands).skip(1) {
                peaks[band] = peaks[band].max(x * x + y * y);
            }
        } else {
            self.history.fill(0.);
        }
        let decay = (-dt * 4.8).exp();
        for (level, energy) in self.levels.iter_mut().zip(peaks) {
            let gain = (energy.sqrt() * 0.14).ln_1p() * 0.36;
            *level = gain.min(1.).max(*level * decay);
        }
        self.levels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separates_bass_and_treble_and_releases_on_silence() {
        for rate in [44100, 48000, 96000] {
            let mut last = 0;
            for hz in [130., 1000., 8500.] {
                let mut a = Analyzer::new(rate);
                for i in 0..N * 2 {
                    a.push((TAU * hz * i as f32 / rate as f32).sin() * 0.25)
                }
                let levels = a.levels(true, 0.04);
                let peak = (0..32)
                    .max_by(|&i, &j| levels[i].total_cmp(&levels[j]))
                    .unwrap();
                assert!(peak >= last && levels[peak] > 0.5);
                last = peak + 1;
                assert!(a.levels(false, 1.).iter().all(|v| *v < 0.01))
            }
        }
    }
}
