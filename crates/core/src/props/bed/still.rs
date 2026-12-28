//! Photographs of what stands still: taken once, laid under and over the sleeper in every picture. They are as big as
//! what is on them, whatever the size of the canvas, and hang on the spot the bed stands on.
use super::Thing;
use crate::canvas::Canvas;
use crate::mesh::light;
use crate::raster::{each, encode, encode4, Raster, Spot, Vert};
use crate::rig::Cam;
use glam::{Affine3A, IVec2, Vec2, Vec3};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use wide::f32x4;

/// The whole pixel the spot is in.
pub fn spot(cam: &Cam) -> [i32; 2] {
    [cam.x.floor() as i32, cam.y.floor() as i32]
}

/// The same camera, with that pixel as the first one of all.
pub fn at_home(cam: &Cam) -> Cam {
    let mut c = *cam;
    (c.x, c.y) = (cam.x - cam.x.floor(), cam.y - cam.y.floor());
    c
}

/// Does everything look the same through both of them, down to the last pixel?
pub fn alike(a: &Cam, b: &Cam) -> bool {
    let key = |c: &Cam| { let c = at_home(c); (c.x, c.y, c.unit, c.near, c.ahead()) };
    key(a) == key(b)
}

/// A picture, and where its corner is, from the spot's pixel.
pub struct Photo {
    pub c: Canvas,
    pub at: [i32; 2],
}

impl Photo {
    /// Room for everything within `reach` pixels of `mid` (from the spot's pixel).
    pub fn around(mid: Vec2, reach: Vec2) -> Photo {
        let (lo, hi) = ((mid - reach).floor(), (mid + reach).ceil());
        Photo { c: Canvas::new((hi.x - lo.x) as usize, (hi.y - lo.y) as usize), at: [lo.x as i32, lo.y as i32] }
    }
    /// The things as they stand in the bed's axes. `dyes`: the colours that the light makes of them, one thing after the other.
    pub fn of(things: &[&Thing], place: &Affine3A, dyes: impl IntoIterator<Item = Vec3>, cam: &Cam) -> Photo {
        let (mut verts, mut idx, mut mats) = (Vec::new(), Vec::new(), Vec::new());
        let own = at_home(cam);
        let (mut lo, mut hi, mut dyes) = (Vec2::MAX, Vec2::MIN, dyes.into_iter());
        for (k, t) in things.iter().enumerate() {
            let base = verts.len() as u32;
            for (i, (p, c)) in t.m.pos.iter().zip(&mut dyes).enumerate() {
                let uv = t.m.uv.get(i).copied().unwrap_or_default();
                let pos = own.see(place.transform_point3(*p));
                (lo, hi) = (lo.min(Vec2::new(pos[0], pos[1])), hi.max(Vec2::new(pos[0], pos[1])));
                verts.push(Vert { pos, col: [c.x, c.y, c.z, 0.0], rest: [uv.x, uv.y, 0.0, 0.0], ..Default::default() });
            }
            idx.extend(t.m.idx.iter().map(|i| i + base));
            mats.extend(std::iter::repeat_n(k as u8, t.m.idx.len() / 3));
        }
        if verts.is_empty() { return Photo { c: Canvas::new(0, 0), at: [0, 0] } }
        // (Now comes what takes the most memory.)
        drop(dyes);
        let mut p = Photo::around((lo + hi) * 0.5, (hi - lo) * 0.5 + 2.0);
        for v in &mut verts { (v.pos[0], v.pos[1]) = (v.pos[0] - p.at[0] as f32, v.pos[1] - p.at[1] as f32) }
        let (w, h) = (p.c.w, p.c.h);
        let copy: Vec<usize> = things.iter().map(|t| t.tex.as_ref().map_or(0, |t| t.copy(cam.unit))).collect();
        Raster::new(w, h).draw(&verts, &idx, &mats, &[], None, &mut p.c.px, &each(|s: &Spot| {
            let k = s.mat as usize;
            let q = things[k].tex.as_ref().map_or([1.0; 4], |t| t.at(copy[k], s.rest[0], s.rest[1]));
            [encode(s.col[0] * q[0]), encode(s.col[1] * q[1]), encode(s.col[2] * q[2])]
        }));
        p
    }
    /// How much of what is behind it a pixel hides, 0 to 1.
    pub fn hides(&self, x: i32, y: i32) -> f32 {
        let (x, y) = (x - self.at[0], y - self.at[1]);
        if x < 0 || y < 0 || x >= self.c.w as i32 || y >= self.c.h as i32 { return 0.0 }
        self.c.px[y as usize * self.c.w + x as usize][3] as f32 / 255.0
    }
}

struct Run {
    x: i16,
    y: i16,
    n: u16,
    /// Nothing of what is behind it shows through.
    solid: bool,
}

/// What is kept of a photograph: only the pixels with something on them.
#[derive(Default)]
pub struct Slide {
    px: Vec<[u8; 4]>,
    runs: Vec<Run>,
    /// No other one has this number.
    name: u64,
}

fn new_name() -> u64 {
    static LAST: AtomicU64 = AtomicU64::new(0);
    LAST.fetch_add(1, Relaxed) + 1
}

impl Slide {
    pub fn of(p: &Photo) -> Slide {
        let mut s = Slide { name: new_name(), ..Slide::default() };
        for (y, row) in p.c.px.chunks_exact(p.c.w.max(1)).enumerate() {
            let mut x = 0;
            while x < row.len() {
                let kind = |x: usize| match row[x][3] { 0 => 0, 255 => 2, _ => 1 };
                let k = kind(x);
                let from = x;
                while x < row.len() && kind(x) == k { x += 1 }
                if k > 0 {
                    s.runs.push(Run { x: (from as i32 + p.at[0]) as i16, y: (y as i32 + p.at[1]) as i16, n: (x - from) as u16, solid: k == 2 });
                    s.px.extend_from_slice(&row[from..x]);
                }
            }
        }
        s.px.shrink_to_fit();
        s.runs.shrink_to_fit();
        s
    }
    /// The photograph it was made of (what was empty around it is gone).
    pub fn photo(&self) -> Photo {
        let (mut lo, mut hi) = (IVec2::MAX, IVec2::MIN);
        for r in &self.runs {
            let at = IVec2::new(r.x as i32, r.y as i32);
            (lo, hi) = (lo.min(at), hi.max(at + IVec2::new(r.n as i32, 1)));
        }
        if self.runs.is_empty() { (lo, hi) = (IVec2::ZERO, IVec2::ZERO) }
        let mut p = Photo { c: Canvas::new((hi.x - lo.x) as usize, (hi.y - lo.y) as usize), at: lo.into() };
        let mut from = 0;
        for r in &self.runs {
            let (n, at) = (r.n as usize, (r.y as i32 - lo.y) as usize * p.c.w + (r.x as i32 - lo.x) as usize);
            p.c.px[at..at + n].copy_from_slice(&self.px[from..from + n]);
            from += n;
        }
        p
    }
    /// Lays it on a picture, as strong as `k` (0 to 1). What does not fit on it is left out.
    pub fn onto(&self, c: &mut Canvas, spot: [i32; 2], k: f32) {
        let k = (k.clamp(0.0, 1.0) * 256.0 + 0.5) as u32;
        let mut from = 0;
        let (w, h) = (c.w, c.h);
        // The same slide at the same place gives the same picture.
        let all = c.named(self.name << 9 ^ k as u64 ^ (spot[0] as u64) << 48 ^ (spot[1] as u64 & 0xFFFF) << 32);
        for r in &self.runs {
            let n = r.n as usize;
            let px = &self.px[from..from + n];
            from += n;
            let (x, y) = (r.x as i32 + spot[0], r.y as i32 + spot[1]);
            let (a, b) = ((-x).clamp(0, n as i32) as usize, (w as i32 - x).clamp(0, n as i32) as usize);
            if y < 0 || y >= h as i32 || a >= b { continue }
            let to = &mut all[y as usize * w + (x + a as i32) as usize..][..b - a];
            if k == 256 && r.solid {
                to.copy_from_slice(&px[a..b]);
            } else {
                for (p, q) in to.iter_mut().zip(&px[a..b]) { *p = over(*p, u32::from_ne_bytes(*q), k) }
            }
        }
    }
    /// The same picture in a light between this one and `o`.
    pub fn mix(&self, o: &Slide, k: f32) -> Slide {
        let light = light();
        let runs = self.runs.iter().map(|r| Run { ..*r }).collect();
        let px = self.px.iter().zip(&o.px).map(|(a, b)| {
            let l = |c: &[u8; 4]| f32x4::from([light[c[0] as usize], light[c[1] as usize], light[c[2] as usize], 0.0]);
            let (a4, b4) = (l(a), l(b));
            let c = (encode4(a4 + (b4 - a4) * f32x4::splat(k)) * f32x4::splat(255.0) + f32x4::splat(0.5)).to_array();
            [c[0] as u8, c[1] as u8, c[2] as u8, a[3]]
        }).collect();
        Slide { px, runs, name: new_name() }
    }
    pub fn bytes(&self) -> usize {
        self.px.capacity() * 4 + self.runs.capacity() * std::mem::size_of::<Run>()
    }
}

/// One pixel over another, `k` of 256 strong: two channels at a time.
#[inline(always)]
fn over(p: [u8; 4], q: u32, k: u32) -> [u8; 4] {
    const TWO: u32 = 0x00FF_00FF;
    let q = if k == 256 { q } else { (((q & TWO) * k) >> 8 & TWO) | ((q >> 8 & TWO) * k & !TWO) };
    let (left, d) = (255 - q.to_ne_bytes()[3] as u32, u32::from_ne_bytes(p));
    // Each times what is left of it, divided by 255, rounded.
    let part = |v: u32| { let v = v * left + 0x0080_0080; ((v + (v >> 8 & TWO)) >> 8) & TWO };
    (part(d & TWO) | part(d >> 8 & TWO) << 8).wrapping_add(q).to_ne_bytes()
}
