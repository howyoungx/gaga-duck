//! The line around small things: the same thin pencil of apricot brown that runs around the duck. So a white letter is
//! seen on a white desktop, and all that it owns looks as if one hand had drawn it.
//!
//! Of solid things the far side is drawn once more, larger by as much as the line is wide: a rim is all that is seen of it.
//! Flat things have no far side: along their edge runs a ribbon. Both have as many corners from wherever they are looked
//! at. So the picture of a thing that moves can be brought up to date and need not be made anew (see `Rig::renew`).
use crate::light;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{Affine3A, Vec2, Vec3};
use std::cell::RefCell;

/// Its corners look towards the window: there all colours are as they are.
pub const LIT: Vec3 = Vec3::new(-0.46, 0.66, 0.594);
/// How much it takes after the colour beside it. On paper it is that of the duck; around a red cloth it is as much
/// darker as the cloth is.
const AFTER: f32 = 0.60;
/// How far behind its thing a ribbon begins and ends (duck units): what lies further behind is drawn around, too.
const BEHIND: [f32; 2] = [0.003, 0.018];
/// Behind all that belongs to a thing of many small pieces.
pub const DEEP: f32 = 0.8;
/// To see which way a corner looks, one asks for a spot so far in front of it.
const STEP: f32 = 0.01;

/// Its colour where something ends towards `out` (right, down) that has this `tone` there; and how many times as wide as
/// the pen it is.
#[inline(never)]
pub fn ink(out: Vec2, tone: Vec3) -> (Vec3, f32) {
    let ([dark, bright], (lit, wide)) = (light::LINE[0].map(hex), light::line(out.x, -out.y));
    (dark.lerp(bright, lit) * Vec3::ONE.lerp(tone.min(Vec3::ONE), AFTER), wide)
}

/// Everything that is drawn around one thing.
#[derive(Clone, Default)]
pub struct Line {
    /// The far side, its colours those that lie beside the line.
    far: Mesh,
    /// Edges of flat pieces: a place on the edge, and one further in. For things that bend they may be moved.
    pub edge: Vec<[Vec3; 2]>,
    /// The colour beside it, at each of them.
    pub tones: Vec<Vec3>,
    /// The number of the first place after each edge.
    ends: Vec<usize>,
    /// So much further behind its thing it lies: with `DEEP` a sheaf of blades has one line around it, and not every blade
    /// its own.
    pub back: f32,
    /// Of its far side only what is near the rim: for large things of many corners, which hide the rest of it. That would be as much
    /// work as the thing itself.
    pub rim: bool,
}

impl Line {
    /// Around solid pieces, whose corners know where the surface faces.
    #[inline(never)]
    pub fn around(solid: &[&Mesh]) -> Self {
        let mut far = Mesh::default();
        for m in solid {
            far.append(m);
        }
        far.uv.clear();
        far.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
        Line { far, ..Line::default() }
    }
    /// And along the edge of something flat, once around it. `tone`: the colour beside it.
    #[inline(never)]
    pub fn along(mut self, edge: impl IntoIterator<Item = [Vec3; 2]>, tone: Vec3) -> Self {
        self.edge.extend(edge);
        self.tones.resize(self.edge.len(), tone);
        self.ends.push(self.edge.len());
        self
    }
    /// For things that wear a picture: their corners do not know its colour.
    pub fn toned(mut self, tone: Vec3) -> Self {
        self.far.col.iter_mut().for_each(|c| *c *= tone);
        self
    }
    /// How many triangles it is made of.
    #[cfg(test)]
    pub fn triangles(&self) -> usize {
        self.far.idx.len() / 3 + 2 * self.edge.len()
    }

    /// Puts it into the picture, with the thing that has the same `place`. `light`: what falls on it besides daylight.
    #[inline(never)]
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, light: Vec3, cam: &Cam) {
        thread_local!(static INK: RefCell<Mesh> = RefCell::default());
        let pen = light::pen(cam.unit);
        let see = |p: Vec3| {
            let [x, y, near, _] = cam.see(place.transform_point3(p));
            (Vec2::new(x, y), near)
        };
        let ink = |out: Vec2, tone: Vec3| {
            let (c, wide) = ink(out, tone);
            (c * light, pen * wide)
        };
        INK.with_borrow_mut(|m| {
            m.pos.clear();
            m.col.clear();
            m.idx.clone_from(&self.far.idx);
            let mut inner = Vec::with_capacity(if self.rim { self.far.pos.len() } else { 0 });
            for ((p, n), tone) in self.far.pos.iter().zip(&self.far.nrm).zip(&self.far.col) {
                let (at, near) = see(*p);
                let (to, nearer) = see(*p + *n * STEP);
                let way = to - at;
                let long = way.length();
                let out = way / long.max(1e-6);
                let (c, wide) = ink(out, *tone);
                // What looks at us, or away from us, is no rim.
                m.pos.push(cam.place(at + out * wide * (4.0 * long / (STEP * cam.unit)).min(1.0), near - self.back));
                m.col.push(c);
                if self.rim {
                    inner.push(long < (nearer - near).abs() * cam.unit);
                }
            }
            if self.rim {
                // (As triangles without a size they are still there: there have to be equally many in every picture.)
                for t in m.idx.chunks_exact_mut(3).filter(|t| t.iter().all(|i| inner[*i as usize])) {
                    t[1] = t[0];
                    t[2] = t[0];
                }
            }
            let mut from = 0;
            for &to in &self.ends {
                let (n, first) = (to - from, m.pos.len() as u32);
                let at = |i: usize| see(self.edge[from + i % n][0]);
                let (mut was, mut now) = (at(n - 1).0, at(0));
                for i in 0..n {
                    let next = at(i + 1);
                    let (a, b) = ((now.0 - was).normalize_or_zero(), (next.0 - now.0).normalize_or_zero());
                    let left = (a + b).normalize_or(Vec2::X).perp();
                    let side = if left.dot(now.0 - see(self.edge[from + i][1]).0) < 0.0 { -1.0 } else { 1.0 };
                    let (c, wide) = ink(left * side, self.tones[from + i]);
                    // As wide where the edge turns.
                    let wide = wide / left.dot(a.perp()).max(0.6);
                    // It begins a little inside, where the piece covers it. Its left rim comes first, whichever that is:
                    // so it always looks at us.
                    for k in if side > 0.0 { [-0.5, wide] } else { [-wide, 0.5] } {
                        let deep = self.back + BEHIND[(k * side > 0.0) as usize];
                        m.pos.push(cam.place(now.0 + left * k, now.1 - deep));
                        m.col.push(c);
                    }
                    let (p, q) = (first + 2 * i as u32, first + 2 * ((i + 1) % n) as u32);
                    m.idx.extend([p, p + 1, q + 1, p, q + 1, q]);
                    (was, now) = (now.0, next);
                }
                from = to;
            }
            m.nrm.clear();
            m.nrm.resize(m.pos.len(), LIT);
            rig.add(m, &Affine3A::IDENTITY, Paint::GENTLE, cam);
        });
    }
}
