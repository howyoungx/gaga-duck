//! Light for things that stand still. How much of the sky, of the window and of the lamp every corner sees is found
//! once, with small depth pictures of the whole scene; the light itself can then change at any time.
use super::slow::pause;
use super::Thing;
use crate::rig::shaded;
use crate::util::smooth;
use glam::{Mat3, Vec3};

pub type Tri = [Vec3; 3];

/// The scene as seen from a lamp: what is nearest to it.
struct Eye {
    m: Mat3,
    from: Vec3,
    k: f32,
    /// Near by, with a wide lens; else so far away that its rays are parallel.
    near: bool,
    z: Vec<f32>,
}

const N: usize = 104;
/// Half the size of the scene.
const REACH: f32 = 2.15;

impl Eye {
    fn new(tris: &[Tri], from: Vec3, to: Vec3, near: bool) -> Eye {
        let d = (from - to).normalize();
        let u = d.any_orthonormal_vector();
        let k = N as f32 * 0.5 * if near { 0.42 } else { 1.0 / REACH };
        let mut e = Eye { m: Mat3::from_cols(u, d.cross(u), d).transpose(), from: if near { from } else { to }, k, near, z: vec![f32::MIN; N * N] };
        for t in tris {
            let c = t.map(|p| e.flat(p));
            if !near || c.iter().all(|c| c.z < -0.05) {
                e.fill(c);
            }
        }
        e
    }
    fn flat(&self, p: Vec3) -> Vec3 {
        let c = self.m * (p - self.from);
        let k = if self.near { self.k / (-c.z).max(1e-3) } else { self.k };
        Vec3::new(c.x * k + N as f32 * 0.5, c.y * k + N as f32 * 0.5, c.z)
    }
    fn fill(&mut self, q: Tri) {
        let (a, b, c) = (q[0], q[1], q[2]);
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        let lim = |v: f32| v.clamp(0.0, N as f32) as usize;
        let (lo, hi) = (a.min(b).min(c), a.max(b).max(c));
        if area.abs() < 1e-6 { return }
        let k = 1.0 / area;
        for y in lim(lo.y)..lim(hi.y + 1.0) {
            for x in lim(lo.x)..lim(hi.x + 1.0) {
                let (px, py) = (x as f32 + 0.5 - a.x, y as f32 + 0.5 - a.y);
                let v = (px * (c.y - a.y) - (c.x - a.x) * py) * k;
                let w = ((b.x - a.x) * py - px * (b.y - a.y)) * k;
                if v >= -0.02 && w >= -0.02 && v + w <= 1.02 {
                    let s = &mut self.z[y * N + x];
                    *s = s.max(a.z + (b.z - a.z) * v + (c.z - a.z) * w);
                }
            }
        }
    }
    /// 1: nothing between it and the spot; with a soft border.
    fn sees(&self, p: Vec3) -> f32 {
        let q = self.flat(p);
        let m = N as f32 - 1.001;
        if self.near && (q.z > -0.05 || q.x < 0.0 || q.y < 0.0 || q.x > m || q.y > m) { return 1.0 }
        let (x, y) = ((q.x - 0.5).clamp(0.0, m), (q.y - 0.5).clamp(0.0, m));
        let (i, j, u, v) = (x as usize, y as usize, x.fract(), y.fract());
        let t = |a: usize| if self.z[a] > q.z + 0.045 { 0.0 } else { 1.0 };
        let k = j * N + i;
        (t(k) * (1.0 - u) + t(k + 1) * u) * (1.0 - v) + (t(k + N) * (1.0 - u) + t(k + N + 1) * u) * v
    }
}

/// Fills `sees` of the things. `others`: what stands in the way besides them. `window`: where the big window is;
/// `bulb`: where the lamp is.
pub async fn look_around(things: &mut [&mut Thing], others: &[Tri], window: Vec3, bulb: Vec3) {
    let mut tris = others.to_vec();
    for t in things.iter().filter(|t| t.solid) {
        tris.extend(t.m.idx.chunks_exact(3).map(|k| [0, 1, 2].map(|i| t.m.pos[k[i] as usize])));
    }
    let mid = Vec3::new(0.0, 0.6, 0.0);
    const SKY: usize = 24;
    let (mut sky, mut sun, mut lamp): (Vec<(Vec3, Eye)>, Vec<Eye>, Vec<Eye>) = (vec![], vec![], vec![]);
    for i in 0..SKY {
        pause().await;
        let y = 1.0 - (i as f32 + 0.5) / SKY as f32 * 1.35;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let d = Vec3::new(c * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt());
        sky.push((d, Eye::new(&tris, mid + d, mid, false)));
    }
    let side = window.any_orthonormal_vector();
    let up = window.cross(side);
    for i in 0..5 {
        pause().await;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let r = 0.16 * ((i as f32 + 0.5) / 5.0).sqrt();
        sun.push(Eye::new(&tris, mid + window + (side * c + up * s) * r, mid, false));
    }
    for i in 0..4 {
        pause().await;
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        lamp.push(Eye::new(&tris, bulb + Vec3::new(c * 0.10, s * 0.10, i as f32 * 0.03), Vec3::new(-0.15, 0.6, 0.1), true));
    }
    // So many corners look around in one go.
    const SOME: usize = 1000;
    let mut left = 0;
    for t in things.iter_mut() {
        let mut see: Vec<[f32; 3]> = Vec::with_capacity(t.m.pos.len());
        for (p, n) in t.m.pos.iter().zip(&t.m.nrm) {
            if left == 0 {
                pause().await;
                left = SOME;
            }
            left -= 1;
            let q = *p + *n * 0.03;
            let (mut open, mut sum) = (0.0, 1e-4);
            for (d, e) in &sky {
                let w = n.dot(*d);
                if w > 0.0 {
                    open += w * e.sees(q);
                    sum += w;
                }
            }
            let all = |l: &[Eye]| l.iter().map(|e| e.sees(q)).sum::<f32>() / l.len() as f32;
            see.push([open / sum, all(&sun), all(&lamp)]);
        }
        // Evened out with the neighbours: no speckles.
        for _ in 0..3 {
            let mut s: Vec<([f32; 3], f32)> = see.iter().map(|v| (*v, 1.0)).collect();
            for k in t.m.idx.chunks_exact(3) {
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let (a, b) = (k[a] as usize, k[b] as usize);
                    for q in 0..3 {
                        s[a].0[q] += see[b][q] * 0.5;
                        s[b].0[q] += see[a][q] * 0.5;
                    }
                    s[a].1 += 0.5;
                    s[b].1 += 0.5;
                }
            }
            see = s.iter().map(|(v, w)| v.map(|x| x / w)).collect();
        }
        t.sees = see;
    }
}

#[derive(Clone, Copy)]
pub struct Lamp {
    pub dir: Vec3,
    pub col: Vec3,
    /// How far the light creeps around the edge of its shadow, for red, green and blue: soft, living matter.
    pub wrap: Vec3,
}

/// The light from far away: directions in the viewer's axes. The first lamp is the window.
#[derive(Clone)]
pub struct Studio {
    pub lamps: [Lamp; 2],
    pub sky: Vec3,
    pub ground: Vec3,
}

impl Studio {
    /// A bright room with a big window at the upper left.
    pub fn day() -> Self {
        Studio {
            lamps: [
                Lamp { dir: Vec3::new(-0.55, 0.75, 0.62).normalize(), col: Vec3::new(1.0, 0.965, 0.90) * 0.74, wrap: Vec3::new(0.60, 0.42, 0.32) },
                Lamp { dir: Vec3::new(0.85, 0.15, 0.45).normalize(), col: Vec3::new(0.90, 0.94, 1.0) * 0.17, wrap: Vec3::splat(0.6) },
            ],
            sky: Vec3::new(0.93, 0.97, 1.0) * 0.50,
            ground: Vec3::new(1.0, 0.86, 0.70) * 0.30,
        }
    }
}

/// The light in the room.
#[derive(Clone)]
pub struct Glow {
    pub studio: Studio,
    /// The bedside lamp: where it is (bed axes), its colour (black: off) and after how far its light is halved.
    pub bulb: Vec3,
    pub warm: Vec3,
    pub far: f32,
    /// Our eyes make up for a coloured light: 1 leaves the colours as they fall, more keeps blue cloth blue.
    pub vivid: f32,
}

/// What the light makes of a thing's own colours. `turn`: from the bed's axes to the viewer's.
pub fn colours<'a>(t: &'a Thing, turn: &'a Mat3, g: &'a Glow) -> impl Iterator<Item = Vec3> + 'a {
    (0..t.m.pos.len()).map(move |i| {
        if t.lamp && g.warm.x > 0.0 {
            // Its own light comes through: brightest around the bulb, redder where the cloth is far from it.
            let far = t.m.pos[i].distance(super::bulb());
            let n = (*turn * t.m.nrm[i]).z.clamp(0.0, 1.0);
            let k = (smooth(0.31, 0.16, far) * 0.35 + 0.85 * n * n * n).clamp(0.0, 1.0);
            return Vec3::new(1.0, 0.40, 0.08).lerp(Vec3::new(1.4, 1.12, 0.72), k);
        }
        let c = lit(t.dye[i], t.m.pos[i], t.m.nrm[i], t.sees[i], t, turn, g);
        let grey = c.dot(Vec3::new(0.25, 0.65, 0.10));
        (grey + (c - grey) * g.vivid).max(Vec3::ZERO)
    })
}

#[inline]
pub fn lit(dye: Vec3, p: Vec3, out: Vec3, sees: [f32; 3], t: &Thing, turn: &Mat3, g: &Glow) -> Vec3 {
    let n = *turn * out;
    let up = n.y * 0.5 + 0.5;
    let up = up * up * (3.0 - 2.0 * up);
    let open = sees[0].max(0.10);
    let air = g.studio.ground.lerp(g.studio.sky, up);
    let mut c = shaded(dye, open) * air;
    let mut gleam = Vec3::ZERO;
    let mut add = |d: Vec3, col: Vec3, wrap: Vec3, vis: f32| {
        let q = n.dot(d);
        let f = |w: f32| ((q + w) / (1.0 + w)).max(0.0).powf(1.0 + w * 0.6);
        let l = col * Vec3::new(f(wrap.x), f(wrap.y), f(wrap.z)) * vis;
        c += dye * l;
        if t.shine > 0.0 {
            let h = (d + Vec3::Z).normalize();
            gleam += l * (n.dot(h).max(0.0).powi(28) * t.shine);
        }
    };
    for (i, l) in g.studio.lamps.iter().enumerate() {
        // Shadows are never black: some of the light finds its way round.
        let v = if i == 0 { 0.30 + 0.70 * sees[1] } else { 0.4 + 0.6 * open };
        add(l.dir, l.col, l.wrap, v);
    }
    if g.warm.x > 0.0 {
        let to = g.bulb - p;
        let fall = 1.0 / (1.0 + to.length_squared() / (g.far * g.far));
        add(*turn * to.normalize(), g.warm * fall, Vec3::new(0.45, 0.35, 0.30), 0.12 + 0.88 * sees[2]);
    }
    // Down and nap catch the light at their edges.
    let rim = (1.0 - n.z.clamp(0.0, 1.0)).powi(3) * t.fuzz * open;
    c + gleam + (air + g.warm * 0.25) * dye.lerp(Vec3::ONE, 0.35) * rim
}
