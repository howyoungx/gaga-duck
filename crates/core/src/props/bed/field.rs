//! Numbers spread over the floor or the bed, looked at from straight above: how high the quilt lies, and what covers what.
use super::light::Tri;
use glam::{Vec2, Vec3};

#[derive(Clone)]
pub struct Field {
    lo: Vec2,
    step: f32,
    pub w: usize,
    pub h: usize,
    pub v: Vec<f32>,
}

impl Field {
    /// From `lo` to `hi` (x and z), one number every `step`.
    pub fn new(lo: Vec2, hi: Vec2, step: f32, v: f32) -> Field {
        let n = ((hi - lo) / step).round();
        let (w, h) = (n.x as usize + 1, n.y as usize + 1);
        Field { lo, step, w, h, v: vec![v; w * h] }
    }
    /// Where the number `k` stands.
    pub fn spot(&self, k: usize) -> Vec2 {
        self.lo + Vec2::new((k % self.w) as f32, (k / self.w) as f32) * self.step
    }
    /// `put` is asked for every number under a triangle, with how high that is there.
    pub fn stamp(&mut self, tris: impl IntoIterator<Item = Tri>, put: impl Fn(&mut f32, f32)) {
        for t in tris {
            let c = t.map(|p| Vec3::new((p.x - self.lo.x) / self.step, (p.z - self.lo.y) / self.step, p.y));
            let area = (c[1].x - c[0].x) * (c[2].y - c[0].y) - (c[2].x - c[0].x) * (c[1].y - c[0].y);
            if area.abs() < 1e-6 { continue }
            let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
            let lim = |v: f32, n: usize| v.clamp(0.0, n as f32) as usize;
            for j in lim(lo.y.ceil(), self.h)..lim(hi.y + 1.0, self.h) {
                for i in lim(lo.x.ceil(), self.w)..lim(hi.x + 1.0, self.w) {
                    let (x, y) = (i as f32 - c[0].x, j as f32 - c[0].y);
                    let v = (x * (c[2].y - c[0].y) - (c[2].x - c[0].x) * y) / area;
                    let w = ((c[1].x - c[0].x) * y - x * (c[1].y - c[0].y)) / area;
                    if v >= -0.01 && w >= -0.01 && v + w <= 1.01 {
                        put(&mut self.v[j * self.w + i], c[0].z + (c[1].z - c[0].z) * v + (c[2].z - c[0].z) * w);
                    }
                }
            }
        }
    }
    /// Each number becomes the mean of those up to `r` places around it; `times` over.
    pub fn blur(mut self, r: usize, times: usize) -> Field {
        let (w, h) = (self.w, self.h);
        let mut b = vec![0.0; w * h];
        for _ in 0..times {
            for j in 0..h { for i in 0..w {
                let (lo, hi) = (i.saturating_sub(r), (i + r).min(w - 1));
                b[j * w + i] = self.v[j * w + lo..=j * w + hi].iter().sum::<f32>() / (hi - lo + 1) as f32;
            } }
            for j in 0..h { for i in 0..w {
                let (lo, hi) = (j.saturating_sub(r), (j + r).min(h - 1));
                self.v[j * w + i] = (lo..=hi).map(|k| b[k * w + i]).sum::<f32>() / (hi - lo + 1) as f32;
            } }
        }
        self
    }
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let u = ((x - self.lo.x) / self.step).clamp(0.0, self.w as f32 - 1.001);
        let v = ((z - self.lo.y) / self.step).clamp(0.0, self.h as f32 - 1.001);
        let k = v as usize * self.w + u as usize;
        let (u, v) = (u.fract(), v.fract());
        (self.v[k] * (1.0 - u) + self.v[k + 1] * u) * (1.0 - v) + (self.v[k + self.w] * (1.0 - u) + self.v[k + self.w + 1] * u) * v
    }
}
