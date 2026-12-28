use glam::{Vec2, Vec3};
use wide::f32x4;

/// Triangles at rest: what a part looks like before anything moves it.
#[derive(Clone, Default)]
pub struct Mesh {
    pub pos: Vec<Vec3>,
    pub nrm: Vec<Vec3>,
    /// Linear colour, already darkened where little light gets in.
    pub col: Vec<Vec3>,
    /// Where each corner is on a picture (0 to 1, v down), if it wears one; else empty.
    pub uv: Vec<Vec2>,
    pub idx: Vec<u32>,
}

impl Mesh {
    pub fn new(pos: Vec<Vec3>, idx: Vec<u32>) -> Self {
        let nrm = normals(&pos, &idx);
        let col = vec![Vec3::ONE; pos.len()];
        Mesh { pos, nrm, col, uv: Vec::new(), idx }
    }
    pub fn append(&mut self, o: &Mesh) {
        let base = self.pos.len() as u32;
        self.pos.extend(&o.pos);
        self.nrm.extend(&o.nrm);
        self.col.extend(&o.col);
        if !self.uv.is_empty() || !o.uv.is_empty() {
            self.uv.resize(base as usize, Vec2::ZERO);
            self.uv.extend(&o.uv);
            self.uv.resize(self.pos.len(), Vec2::ZERO);
        }
        self.idx.extend(o.idx.iter().map(|i| i + base));
    }
    /// Without the triangles that nobody can ever see, because they lie inside of something else.
    pub fn shell(&self, inside: &dyn Fn(Vec3) -> bool) -> Mesh {
        let hidden: Vec<bool> = self.pos.iter().map(|p| inside(*p)).collect();
        let (mut pos, mut idx) = (Vec::new(), Vec::new());
        let mut new = vec![u32::MAX; self.pos.len()];
        for i in self.idx.chunks_exact(3).filter(|t| !t.iter().all(|i| hidden[*i as usize])).flatten() {
            let i = *i as usize;
            if new[i] == u32::MAX {
                new[i] = pos.len() as u32;
                pos.push(self.pos[i]);
            }
            idx.push(new[i]);
        }
        Mesh::new(pos, idx)
    }
    /// With triangles half as large where `here` says so; the new corners are put where `onto` says. Around them some are
    /// cut in two or three, so that no gap opens.
    pub fn finer(&self, here: &dyn Fn([Vec3; 3]) -> bool, onto: &dyn Fn(Vec3) -> Vec3) -> Mesh {
        let (mut pos, mut idx) = (self.pos.clone(), Vec::with_capacity(self.idx.len()));
        let mut middles = std::collections::HashMap::new();
        for t in self.idx.chunks_exact(3).filter(|t| here([t[0], t[1], t[2]].map(|i| self.pos[i as usize]))) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                middles.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    pos.push(onto((self.pos[a as usize] + self.pos[b as usize]) * 0.5));
                    pos.len() as u32 - 1
                });
            }
        }
        for t in self.idx.chunks_exact(3) {
            let cut = |a: u32, b: u32| middles.get(&(a.min(b), a.max(b))).copied();
            // Turned so that its uncut sides come last.
            let turn = (0..3).max_by_key(|i| {
                let [a, b, c] = [0, 1, 2].map(|k| t[(i + k) % 3]);
                (cut(a, b).is_some() as u8 * 2 + cut(b, c).is_some() as u8, 3 - i)
            }).unwrap_or(0);
            let [a, b, c] = [0, 1, 2].map(|k| t[(turn + k) % 3]);
            match (cut(a, b), cut(b, c), cut(c, a)) {
                (Some(x), Some(y), Some(z)) => idx.extend([a, x, z, x, b, y, z, y, c, x, y, z]),
                (Some(x), Some(y), None) => idx.extend([x, b, y, a, x, y, a, y, c]),
                (Some(x), None, None) => idx.extend([a, x, c, x, b, c]),
                _ => idx.extend(t),
            }
        }
        Mesh::new(pos, idx)
    }
    /// Cut in two along the line where `side` is 0; there each half has corners of its own, so that they can be moved apart.
    /// (`side` has to grow with z just as much.) The new corners are put where `onto` says.
    pub fn parted(&self, side: &dyn Fn(Vec3) -> f32, onto: &dyn Fn(Vec3) -> Vec3) -> Mesh {
        let (mut pos, mut idx) = (self.pos.clone(), Vec::with_capacity(self.idx.len()));
        let settle = |p: Vec3| (0..6).fold(p, |p, _| onto(p - Vec3::Z * side(p)));
        let mut of: Vec<f32> = pos.iter().map(|p| side(*p)).collect();
        // The other copy of each corner on the line. (Those close to it are moved there: no slivers.)
        let mut twin = std::collections::HashMap::new();
        for i in 0..self.pos.len() {
            if of[i].abs() < 0.006 {
                (pos[i], of[i]) = (settle(pos[i]), 0.0);
                pos.push(pos[i]);
                twin.insert(i as u32, pos.len() as u32 - 1);
            }
        }
        let mut cuts = std::collections::HashMap::new();
        for t in self.idx.chunks_exact(3) {
            let (mut fore, mut back) = (Vec::new(), Vec::new());
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                let (u, v) = (of[a as usize], of[b as usize]);
                if u >= 0.0 {
                    fore.push(a);
                }
                if u <= 0.0 {
                    back.push(*twin.get(&a).unwrap_or(&a));
                }
                if u * v < 0.0 {
                    let new = *cuts.entry((a.min(b), a.max(b))).or_insert_with(|| {
                        let p = settle(self.pos[a as usize].lerp(self.pos[b as usize], u / (u - v)));
                        pos.extend([p, p]);
                        pos.len() as u32 - 2
                    });
                    fore.push(new);
                    back.push(new + 1);
                }
            }
            let most = t.iter().map(|i| of[*i as usize]).fold(0.0, |a: f32, b| if b.abs() > a.abs() { b } else { a });
            for (ring, own) in [(fore, most >= 0.0), (back, most < 0.0)] {
                // (Of one that only touches the line there is but the one half.)
                if ring.len() > 2 && (own || t.iter().any(|i| of[*i as usize] * most < 0.0)) {
                    idx.extend((1..ring.len() - 1).flat_map(|k| [ring[0], ring[k], ring[k + 1]]));
                }
            }
        }
        Mesh::new(pos, idx).shell(&|_| false)
    }
    /// The same on the other side of x = 0.
    pub fn mirrored(&self) -> Mesh {
        let f = |v: &Vec3| Vec3::new(-v.x, v.y, v.z);
        let idx = self.idx.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]).collect();
        Mesh { pos: self.pos.iter().map(f).collect(), nrm: self.nrm.iter().map(f).collect(), idx, ..self.clone() }
    }
    /// After its corners were moved.
    pub fn refresh(&mut self) {
        self.nrm = normals(&self.pos, &self.idx);
    }
    /// A shape given by its distance function, painted by `colour(place, outward)`, dark where little light gets in.
    /// `center` must see the whole surface; `n` cells along an edge: 5 a crumb, 10 a fruit, 20 a hero.
    #[inline(never)]
    pub fn carve(f: &dyn Fn(Vec3) -> f32, center: Vec3, stretch: Vec3, n: usize, reach: f32, colour: &dyn Fn(Vec3, Vec3) -> Vec3) -> Mesh {
        let mut m = crate::shape::wrap(f, center, stretch, n, 3);
        for i in 0..m.pos.len() {
            let (p, d) = (m.pos[i], m.nrm[i]);
            m.col[i] = crate::rig::shaded(colour(p, d), crate::shape::occlusion(f, p, d, reach).max(0.2));
        }
        m
    }
    /// A soft tube along a line of points: ropes, handles, stalks. Round ends.
    #[inline(never)]
    pub fn tube(line: &[Vec3], radius: &dyn Fn(f32) -> f32, sides: usize, colour: &dyn Fn(f32) -> Vec3) -> Mesh {
        // One copy of this is enough. The compiler would like to make another one for every caller.
        let (radius, colour) = std::hint::black_box((radius, colour));
        let n = line.len();
        let (mut pos, mut nrm, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut side = Vec3::X;
        for i in 0..n {
            let along = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).try_normalize().unwrap_or_else(|| along.any_orthonormal_vector());
            let up = along.cross(side);
            let t = i as f32 / (n - 1).max(1) as f32;
            for k in 0..sides {
                let (s, c) = (k as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
                let d = side * c + up * s;
                pos.push(line[i] + d * radius(t));
                nrm.push(d);
                col.push(colour(t));
            }
        }
        let s = sides as u32;
        for i in 0..n as u32 - 1 {
            for k in 0..s {
                let (a, b) = (i * s + k, i * s + (k + 1) % s);
                idx.extend([a, b, b + s, a, b + s, a + s]);
            }
        }
        for (end, dir) in [(0u32, -1.0f32), (n as u32 - 1, 1.0)] {
            let i = end as usize;
            let along = (line[(i + 1).min(n - 1)] - line[i.saturating_sub(1)]).normalize_or(Vec3::Y) * dir;
            let c = pos.len() as u32;
            pos.push(line[i] + along * radius(end as f32 / (n - 1).max(1) as f32) * 0.8);
            nrm.push(along);
            col.push(colour(end as f32 / (n - 1).max(1) as f32));
            for k in 0..s {
                let (a, b) = (end * s + k, end * s + (k + 1) % s);
                idx.extend(if dir > 0.0 { [a, b, c] } else { [b, a, c] });
            }
        }
        Mesh { pos, nrm, col, uv: Vec::new(), idx }
    }
}

/// A picture to wear, with smaller copies of itself for looking at it from afar.
pub struct Texture {
    /// Width, height; then red, green, blue as the screen has them, and how much of `Paint::glow` a spot takes on (all
    /// of it, unless somebody says otherwise: see `with`). Four bytes a pixel: light is made of them only when it is
    /// looked at.
    levels: Vec<(usize, usize, Vec<[u8; 4]>)>,
    /// How many duck units its width covers: picks the copy that fits the screen.
    pub span: f32,
    light: &'static [f32; 512],
}

/// The light of every screen value; and after those, for the fourth number, each as a part of 255.
pub(crate) fn light() -> &'static [f32; 512] {
    static TABLE: std::sync::OnceLock<[f32; 512]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|v| if v < 256 { crate::raster::hex(v as u32).z } else { (v - 256) as f32 / 255.0 }))
}

impl Texture {
    /// `rgb`: screen values, three bytes a pixel.
    pub fn new(w: usize, h: usize, rgb: &[u8], span: f32) -> Self {
        Self::with(w, h, rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect(), span)
    }
    /// With a fourth number for every pixel: how much of `Paint::glow` it takes on.
    pub fn with(w: usize, h: usize, px: Vec<[u8; 4]>, span: f32) -> Self {
        let light = light();
        let screen = |v: f32| ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8;
        let mut fine: Vec<[f32; 4]> = Vec::new();
        let mut levels = vec![(w, h, px)];
        while levels.last().is_some_and(|l| l.0 > 8 && l.1 > 8) {
            let (w, h, p) = levels.last().unwrap();
            let (nw, nh) = (w / 2, h / 2);
            // Averaged as light, and from the light of the last copy, not from its rounded bytes.
            let at = |k: usize| if fine.is_empty() { let c = p[k]; [light[c[0] as usize], light[c[1] as usize], light[c[2] as usize], light[c[3] as usize + 256]] } else { fine[k] };
            let mut q = Vec::with_capacity(nw * nh);
            for y in 0..nh {
                for x in 0..nw {
                    let mut c = [0.0f32; 4];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let s = at((y * 2 + dy) * w + x * 2 + dx);
                        for k in 0..4 {
                            c[k] += s[k] * 0.25;
                        }
                    }
                    q.push(c);
                }
            }
            levels.push((nw, nh, q.iter().map(|c| [screen(c[0]), screen(c[1]), screen(c[2]), (c[3] * 255.0 + 0.5) as u8]).collect()));
            fine = q;
        }
        Texture { levels, span, light }
    }
    /// Memory it takes, with its smaller copies.
    pub fn bytes(&self) -> usize {
        self.levels.iter().map(|l| l.2.len() * 4).sum()
    }
    /// Which of its copies fits the screen. `unit`: pixels per duck unit there.
    pub fn copy(&self, unit: f32) -> usize {
        let fit = self.levels[0].0 as f32 / (self.span * unit).max(1.0);
        ((fit.max(1.0).log2() + 0.35) as usize).min(self.levels.len() - 1)
    }
    /// `unit`: pixels per duck unit on the screen.
    #[inline]
    pub fn look(&self, u: f32, v: f32, unit: f32) -> [f32; 4] {
        self.at(self.copy(unit), u, v)
    }
    /// The light a spot of one of its copies gives back, and its fourth number (0 to 1).
    #[inline(always)]
    pub fn at(&self, copy: usize, u: f32, v: f32) -> [f32; 4] {
        let (w, h, p) = &self.levels[copy];
        let x = (u * *w as f32 - 0.5).clamp(0.0, *w as f32 - 1.001);
        let y = (v * *h as f32 - 0.5).clamp(0.0, *h as f32 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (f32x4::splat(x - i as f32), f32x4::splat(y - j as f32));
        let (up, low) = (&p[j * w + i..][..2], &p[(j + 1) * w + i..][..2]);
        let c = |c: [u8; 4]| f32x4::from([self.light[c[0] as usize], self.light[c[1] as usize], self.light[c[2] as usize], self.light[c[3] as usize + 256]]);
        let (a, b, c, d) = (c(up[0]), c(up[1]), c(low[0]), c(low[1]));
        let (t, s) = (a + (b - a) * fx, c + (d - c) * fx);
        (t + (s - t) * fy).to_array()
    }
}

pub fn normals(pos: &[Vec3], idx: &[u32]) -> Vec<Vec3> {
    let mut n = vec![Vec3::ZERO; pos.len()];
    for t in idx.chunks(3) {
        let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
        let k = (pos[b] - pos[a]).cross(pos[c] - pos[a]);
        n[a] += k;
        n[b] += k;
        n[c] += k;
    }
    for v in &mut n {
        *v = v.normalize_or_zero();
    }
    n
}
