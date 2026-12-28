//! How loud a sound is to an ear, and bringing it to where it should be.
use super::RATE;
use std::f32::consts::TAU;

pub fn db(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

/// A filter of the second order.
#[derive(Clone, Copy)]
struct Filter {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Filter {
    const fn new(b: [f32; 3], a: [f32; 2]) -> Self {
        Filter { b, a, z: [0.0; 2] }
    }
    /// Lets through what is above `hz`, or what is below it.
    fn cut(hz: f32, above: bool) -> Self {
        let (s, c) = (TAU * hz / RATE as f32).sin_cos();
        let alpha = s * std::f32::consts::FRAC_1_SQRT_2;
        let (k, m) = if above { (1.0 + c, -1.0) } else { (1.0 - c, 1.0) };
        let a = 1.0 / (1.0 + alpha);
        Filter::new([k * 0.5 * a, m * k * a, k * 0.5 * a], [-2.0 * c * a, (1.0 - alpha) * a])
    }
    #[inline(always)]
    fn step(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z = [self.b[1] * x - self.a[0] * y + self.z[1], self.b[2] * x - self.a[1] * y];
        y
    }
}

/// Loudness of the loudest tenth of a second, in decibels: the ear adds up about that much, so a click and a
/// quack can be compared. Weighted as ITU-R BS.1770 (LUFS) weights it.
pub fn loud(x: &[f32]) -> f32 {
    let mut head = Filter::new([1.530_841_2, -2.650_98, 1.169_079_1], [-1.663_655_1, 0.712_595_4]);
    let mut deep = Filter::new([1.0, -2.0, 1.0], [-1.989_169_7, 0.989_199]);
    let part = RATE as usize / 100;
    let mut last = [0.0; 10];
    let mut most = 1e-12f32;
    for (i, x) in x.chunks(part).enumerate() {
        last[i % 10] = x.iter().map(|&x| deep.step(head.step(x)).powi(2)).sum::<f32>();
        most = most.max(last.iter().sum());
    }
    10.0 * (most / (10 * part) as f32).log10() - 0.691
}

/// The last touch: nothing that only shakes the table or whistles, the right loudness, silence at both ends.
pub fn finish(x: &mut [f32], level: f32) {
    let (mut deep, mut high) = (Filter::cut(90.0, true), Filter::cut(9000.0, false));
    for x in x.iter_mut() {
        *x = high.step(deep.step(*x));
    }
    let peak = x.iter().fold(1e-9f32, |a, x| a.max(x.abs()));
    let gain = db(level - loud(x)).min(0.45 / peak);
    let (n, edge) = (x.len(), RATE as usize / 250);
    for (i, x) in x.iter_mut().enumerate() {
        let out = ((n - 1 - i) as f32 / edge as f32).min(1.0);
        *x *= gain * out * out * (3.0 - 2.0 * out);
    }
}
