//! A transparent picture, and flat things drawn onto it: shapes by their distance, pictures, letters.
use glam::{Mat2, Vec2, Vec4};
use std::ops::{Deref, DerefMut};

/// Red, green, blue, alpha; the colour already multiplied by alpha.
pub type Px = [u8; 4];

/// A colour as people write it (0xRRGGBB), with an opacity.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub rgb: u32,
    pub a: f32,
}

pub fn ink(rgb: u32, a: f32) -> Ink {
    Ink { rgb, a }
}

/// How a small thing is painted so that it can be seen on any wallpaper: light falls on it from above, a thin rim runs
/// around it, and under that lies a soft, warm shade.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    /// Its colour at the top and at the bottom.
    pub top: u32,
    pub low: u32,
    pub rim: Ink,
    /// Pixels: how wide the rim is, and how far the shade reaches.
    pub wide: f32,
    pub soft: f32,
    /// How dark the shade is.
    pub shade: f32,
}

/// The colour of all shades.
pub const SHADE: u32 = 0x4A2C14;
/// The duck's own colours (see look.rs), for what belongs to it: its plumage, and the tips of its feathers.
pub const MILK: u32 = 0xFFFDF8;
pub const APRICOT: u32 = 0xFFC993;

/// Red, green, blue (0 to 255), and 255 for opaque: times an opacity, it can be laid on a canvas with `put`.
pub fn tone(rgb: u32) -> Vec4 {
    Vec4::new((rgb >> 16 & 255) as f32, (rgb >> 8 & 255) as f32, (rgb & 255) as f32, 255.0)
}

/// A block of a picture: its first column and its first row, and those after its last ones. (All 0: nothing.)
pub type Block = [usize; 4];

/// The block around both.
pub fn join(a: Block, b: Block) -> Block {
    let none = |p: Block| p[0] >= p[2] || p[1] >= p[3];
    if none(a) {
        return if none(b) { [0; 4] } else { b };
    }
    if none(b) { a } else { [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])] }
}

/// What has been drawn on a canvas since it was wiped, or since `forget`: pictures that are always the same, by their
/// names (in short: another number for other names); and the block in which all the rest lies.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub names: u64,
    pub part: Block,
}

/// The pixels of a canvas, row by row. They notice when somebody gets hold of them to change them: an act that draws
/// nothing flat costs nothing, and nobody has to say so.
#[derive(Clone, Debug, Default)]
pub struct Pixels {
    all: Vec<Px>,
    /// Anything may have been drawn anywhere.
    used: bool,
    drawn: Drawn,
}

impl Deref for Pixels {
    type Target = Vec<Px>;
    fn deref(&self) -> &Vec<Px> {
        &self.all
    }
}

impl DerefMut for Pixels {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut Vec<Px> {
        self.used = true;
        &mut self.all
    }
}

impl<'a> IntoIterator for &'a Pixels {
    type Item = &'a Px;
    type IntoIter = std::slice::Iter<'a, Px>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Pixels {
    type Item = &'a mut Px;
    type IntoIter = std::slice::IterMut<'a, Px>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl From<Pixels> for Vec<Px> {
    fn from(p: Pixels) -> Self {
        p.all
    }
}

#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub px: Pixels,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: Pixels { all: vec![[0; 4]; w * h], ..Pixels::default() } }
    }
    /// Same size: only wiped clean.
    pub fn clear(&mut self, w: usize, h: usize) {
        if (w, h) != (self.w, self.h) {
            *self = Canvas::new(w, h);
        } else {
            self.px.all.fill([0; 4]);
            self.forget();
        }
    }
    /// Somebody may have drawn on it since it was cleared, or since `forget`.
    pub fn used(&self) -> bool {
        self.drawn() != Drawn::default()
    }
    pub fn forget(&mut self) {
        (self.px.used, self.px.drawn) = (false, Drawn::default());
    }
    /// What has been drawn on it since then, and where.
    pub fn drawn(&self) -> Drawn {
        if self.px.used { Drawn { part: [0, 0, self.w, self.h], ..self.px.drawn } } else { self.px.drawn }
    }
    /// Its pixels, for whoever always draws the same under this name: then nobody has to look whether they have changed.
    pub fn named(&mut self, name: u64) -> &mut [Px] {
        self.px.drawn.names = (self.px.drawn.names.rotate_left(5) ^ name).wrapping_mul(0x517C_C1B7_2722_0A95);
        &mut self.px.all
    }
    /// Its pixels, for whoever keeps to one block of them.
    pub fn on(&mut self, part: Block) -> &mut [Px] {
        self.px.drawn.part = join(self.px.drawn.part, part);
        &mut self.px.all
    }
    #[inline(always)]
    pub fn blend(&mut self, x: usize, y: usize, rgb: u32, a: f32) {
        let i = y * self.w + x;
        blend(&mut self.px[i], rgb, a);
    }
    /// Fills a shape. `dist` tells how far a pixel (from `mid`, in pixels, y down) is outside of it: negative is inside.
    pub fn shape(&mut self, mid: Vec2, reach: f32, c: Ink, dist: impl Fn(Vec2) -> f32) {
        self.wash(mid, reach, |p| (c.rgb, c.a * (0.5 - dist(p)).clamp(0.0, 1.0)));
    }
    /// Any colour and opacity for every pixel up to `reach` from `mid`.
    pub fn wash(&mut self, mid: Vec2, reach: f32, f: impl Fn(Vec2) -> (u32, f32)) {
        let x0 = (mid.x - reach).floor().max(0.0) as usize;
        let y0 = (mid.y - reach).floor().max(0.0) as usize;
        let x1 = ((mid.x + reach).ceil().max(0.0) as usize).min(self.w);
        let y1 = ((mid.y + reach).ceil().max(0.0) as usize).min(self.h);
        let (w, px) = (self.w, self.on([x0, y0, x1, y1]));
        for y in y0..y1 {
            for x in x0..x1 {
                let (rgb, a) = f(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid);
                if a > 0.002 {
                    blend(&mut px[y * w + x], rgb, a);
                }
            }
        }
    }
    /// Lays a colour (see `tone`) on a pixel.
    #[inline(always)]
    pub fn put(&mut self, x: usize, y: usize, c: Vec4) {
        let i = y * self.w + x;
        put(&mut self.px[i], c);
    }
    /// Paints a thing in its coat. `shape` tells for a pixel (from `mid`, y down) how far outside of it it is, and how
    /// much light glints on it there (0 to 1). `reach`: how far it goes to each side.
    pub fn thing(&mut self, mid: Vec2, reach: Vec2, coat: &Coat, a: f32, shape: impl Fn(Vec2) -> (f32, f32)) {
        let (top, low, rim, warm, white) = (tone(coat.top), tone(coat.low), tone(coat.rim.rgb), tone(SHADE), Vec4::splat(255.0));
        let more = coat.wide + coat.soft + 1.0;
        let (a0, a1) = ((mid - reach - more).floor().max(Vec2::ZERO), (mid + reach + more).ceil().max(Vec2::ZERO));
        let (x1, y1) = ((a1.x as usize).min(self.w), (a1.y as usize).min(self.h));
        let (w, px) = (self.w, self.on([a0.x as usize, a0.y as usize, x1, y1]));
        for y in a0.y as usize..y1 {
            let py = y as f32 + 0.5 - mid.y;
            let colour = low.lerp(top, (0.5 - py / (1.7 * reach.y)).clamp(0.0, 1.0));
            // The shade falls down a little.
            let dark = coat.shade * a * (0.75 + 0.35 * py / (reach.y + more)).clamp(0.3, 1.0);
            for x in a0.x as usize..x1 {
                let (d, glint) = shape(Vec2::new(x as f32 + 0.5 - mid.x, py));
                let out = d - coat.wide;
                if out >= coat.soft {
                    continue;
                }
                let (body, line) = ((0.5 - d).clamp(0.0, 1.0), (0.5 - out).clamp(0.0, 1.0) * coat.rim.a);
                let k = 1.0 - out.max(0.0) / coat.soft;
                let under = warm * (dark * k * k * (1.0 - line)) + rim * (line * a);
                put(&mut px[y * w + x], colour.lerp(white, glint) * (body * a) + under * (1.0 - body));
            }
        }
    }
    /// Another picture on top, its corner at a pixel, as opaque as `a`.
    pub fn lay(&mut self, o: &Canvas, x: i32, y: i32, a: f32) {
        let k = (a.clamp(0.0, 1.0) * 256.0) as u32;
        let (x0, x1) = ((-x).max(0), (self.w as i32 - x).min(o.w as i32));
        let (y0, y1) = ((-y).max(0), (self.h as i32 - y).min(o.h as i32));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (w, px) = (self.w, self.on([x0 + x, y0 + y, x1 + x, y1 + y].map(|v| v as usize)));
        for v in y0..y1 {
            let from = &o.px[v as usize * o.w..][x0 as usize..x1 as usize];
            let to = &mut px[(v + y) as usize * w + (x0 + x) as usize..];
            for (p, q) in to.iter_mut().zip(from) {
                let q = q.map(|v| (v as u32 * k) >> 8);
                if p[3] == 0 {
                    *p = q.map(|v| v as u8);
                } else if q[3] > 0 {
                    let rest = 255 - q[3];
                    for i in 0..4 {
                        p[i] = (q[i] + (p[i] as u32 * rest + 127) / 255) as u8;
                    }
                }
            }
        }
    }
    /// Another picture on top: stretched, turned, leaning, whatever `by` does; its spot `from` comes to lie on `to`.
    pub fn place(&mut self, o: &Canvas, from: Vec2, to: Vec2, by: Mat2, a: f32) {
        if by.determinant().abs() < 1e-3 || o.w < 2 || o.h < 2 {
            return;
        }
        let size = Vec2::new(o.w as f32, o.h as f32);
        let corners = [Vec2::ZERO, Vec2::new(size.x, 0.0), Vec2::new(0.0, size.y), size].map(|p| to + by * (p - from));
        let (a0, a1) = corners.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
        let (a0, a1) = (a0.floor().max(Vec2::ZERO), a1.ceil().max(Vec2::ZERO));
        let back = by.inverse();
        let (x1, y1) = ((a1.x as usize).min(self.w), (a1.y as usize).min(self.h));
        let (w, px) = (self.w, self.on([a0.x as usize, a0.y as usize, x1, y1]));
        for y in a0.y as usize..y1 {
            for x in a0.x as usize..x1 {
                let q = back * (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - to) + from - 0.5;
                // All pictures are empty along their edge.
                if q.x < 0.0 || q.y < 0.0 || q.x >= size.x - 1.0 || q.y >= size.y - 1.0 {
                    continue;
                }
                let at = q.y as usize * o.w + q.x as usize;
                let (p, q, r, s, f) = (o.px[at], o.px[at + 1], o.px[at + o.w], o.px[at + o.w + 1], q.fract());
                if p[3] | q[3] | r[3] | s[3] == 0 {
                    continue;
                }
                let v = |c: Px| Vec4::new(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32);
                put(&mut px[y * w + x], v(p).lerp(v(q), f.x).lerp(v(r).lerp(v(s), f.x), f.y) * a);
            }
        }
    }
    /// One colour through a stencil `w` wide: how much of each pixel it covers. What lies outside is left out.
    pub fn stamp(&mut self, x: i32, y: i32, w: usize, cover: &[u8], c: Ink) {
        let (wide, high) = (self.w as i32, self.h as i32);
        let part = [x, y, x + w as i32, y + (cover.len() / w.max(1)) as i32];
        let px = self.on([0, 1, 2, 3].map(|i| part[i].clamp(0, if i % 2 == 0 { wide } else { high }) as usize));
        for (row, y) in cover.chunks_exact(w.max(1)).zip(y..) {
            if y < 0 || y >= high {
                continue;
            }
            for (&a, x) in row.iter().zip(x..) {
                if a > 0 && x >= 0 && x < wide {
                    blend(&mut px[(y * wide + x) as usize], c.rgb, c.a * a as f32 / 255.0);
                }
            }
        }
    }
    /// Lays another picture on top, its top left corner on ours.
    pub fn over(&mut self, o: &Canvas) {
        let rows = self.px.chunks_exact_mut(self.w.max(1)).zip(o.px.chunks_exact(o.w.max(1)));
        for (p, q) in rows.flat_map(|(a, b)| a.iter_mut().zip(b)) {
            if q[3] == 0 {
                continue;
            }
            let k = 255 - q[3] as u32;
            for i in 0..4 {
                p[i] = (q[i] as u32 + (p[i] as u32 * k + 127) / 255) as u8;
            }
        }
    }
}

#[inline(always)]
fn blend(p: &mut Px, rgb: u32, a: f32) {
    let a = (a.clamp(0.0, 1.0) * 256.0) as u32;
    if a == 0 {
        return;
    }
    let k = 256 - a;
    let f = |c: u32, o: u8| (((c & 255) * a + o as u32 * k) >> 8) as u8;
    *p = [f(rgb >> 16, p[0]), f(rgb >> 8, p[1]), f(rgb, p[2]), f(255, p[3])];
}

/// Lays a colour (see `tone`) on a pixel.
#[inline(always)]
pub fn put(p: &mut Px, c: Vec4) {
    let o = Vec4::new(p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32);
    *p = (o * (1.0 - c.w * (1.0 / 255.0)) + c + 0.5).to_array().map(|v| v as u8);
}

/// Colours no longer multiplied by alpha, as web pages want them. Nearly every pixel is either solid or empty: only those
/// of the soft edges have to be divided.
pub fn unpremultiply(from: &[Px], to: &mut [Px]) {
    for (f, t) in from.iter().zip(to) {
        *t = match f[3] {
            255 => *f,
            0 => [0; 4],
            a => {
                let c = |v: u8| ((v as u32 * 255 + a as u32 / 2) / a as u32).min(255) as u8;
                [c(f[0]), c(f[1]), c(f[2]), a]
            }
        };
    }
}

// ---- distances, in pixels, y down ----
// After Inigo Quilez, https://iquilezles.org/articles/distfunctions2d/ (MIT, see docs/第三方许可.txt).

pub fn circle(p: Vec2, r: f32) -> f32 {
    p.length() - r
}

pub fn capsule(p: Vec2, a: Vec2, b: Vec2, r: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (pa - ba * h).length() - r
}

pub fn round_box(p: Vec2, half: Vec2, r: f32) -> f32 {
    let q = p.abs() - half + Vec2::splat(r);
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

/// A drop: round, radius `r`, around the middle, and drawn out to a tip of radius `tip` at `far` above it.
pub fn drop(p: Vec2, r: f32, tip: f32, far: f32) -> f32 {
    let q = Vec2::new(p.x.abs(), -p.y);
    let b = (r - tip) / far;
    let a = (1.0 - b * b).max(0.0).sqrt();
    let k = a * q.y - b * q.x;
    if k < 0.0 {
        q.length() - r
    } else if k > a * far {
        (q - Vec2::new(0.0, far)).length() - tip
    } else {
        a * q.x + b * q.y - r
    }
}

/// Two shapes in one, with a soft transition `k` wide between them.
pub fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Its tip points down; `s` is about half its width.
pub fn heart(p: Vec2, s: f32) -> f32 {
    let (x, y) = (p.x.abs() / (s * 1.6), 0.56 - p.y / (s * 1.6));
    let d = if x + y > 1.0 {
        ((x - 0.25).powi(2) + (y - 0.75).powi(2)).sqrt() - 0.353_55
    } else {
        let m = 0.5 * (x + y).max(0.0);
        (x * x + (y - 1.0).powi(2)).min((x - m).powi(2) + (y - m).powi(2)).sqrt() * (x - y).signum()
    };
    d * s * 1.6
}

/// Five points, soft tips.
pub fn star(p: Vec2, r: f32) -> f32 {
    let r = r * 0.80;
    let k1 = Vec2::new(0.809_017, -0.587_785_25);
    let k2 = Vec2::new(-k1.x, k1.y);
    let mut q = Vec2::new(p.x.abs(), -p.y);
    q -= k1 * (2.0 * k1.dot(q).max(0.0));
    q -= k2 * (2.0 * k2.dot(q).max(0.0));
    q.x = q.x.abs();
    q.y -= r;
    let ba = Vec2::new(-k1.y, k1.x) * 0.45 - Vec2::Y;
    let h = (q.dot(ba) / ba.length_squared()).clamp(0.0, r);
    (q - ba * h).length() * (q.y * ba.x - q.x * ba.y).signum() - r * 0.22
}
