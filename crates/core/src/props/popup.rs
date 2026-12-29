//! A book out of which things stand up. It is the picture book of toys.rs, turned round: its pages look at us, and the owl on its
//! covers at the duck that sits behind it.
//!
//! Whatever is in there is cut out of thick paper, with a pale rim and the same thin line around it that everything else has: some of
//! it lies on a page, the rest comes up on a stick. One more is an outline in `make`. Lengths are duck units; on a page they are those
//! of the book, and grow with it.
use super::line::Line;
use super::toys::{self, bent, bitten, by_colour, closed, disc, join, lathe, moved, plate, round_rect, BOOK};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Part, Rig};
use crate::util::{lerp, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::{OnceCell, RefCell};
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// The rim of a card, the pencil on it, sticks, and paper.
const RIM: u32 = 0xFFF8E8;
const PENCIL: u32 = 0x8A5A3C;
const STICK: u32 = 0xE9C98A;
const PAPER: u32 = 0xFFEDC9;
const BLUE: u32 = 0x8FB9D9;
const FIN: u32 = 0x6FA3C8;
const PINK: u32 = 0xE9A9A0;
const RAY: u32 = 0xF6C062;

/// Its halves lie on each other.
pub const CLOSED: f32 = 1.5708;

/// A place in the axes of another one, and a spot there: from here to the stage. (Each is there once, not wherever it is needed: whoever
/// opens the page waits for all of it.)
#[inline(never)]
pub fn within(a: &Affine3A, b: Affine3A) -> Affine3A {
    *a * b
}
#[inline(never)]
pub fn spot(a: &Affine3A, p: Vec3) -> Vec3 {
    a.transform_point3(p)
}

/// The book on the stage.
#[derive(Clone, Copy, Debug)]
pub struct Book {
    /// From its own axes to the stage: x to the right over its pages, y up them, z out of them; its spine is at x = 0. Its size is in
    /// there, too: 1 is that of the book it reads by itself.
    pub place: Affine3A,
    /// How far each half is folded to the front: 0 it lies flat, `CLOSED` it is shut.
    pub open: f32,
    /// So often they have read it together: that is seen at its corner (`toys::BITES`).
    pub times: u32,
    /// Where the owl looks, and how far its eyes are shut (`toys::book`).
    pub look: Vec2,
    pub shut: [f32; 2],
}

impl Book {
    /// For toys.rs its covers are in front, and it is the pages that are behind them.
    fn turned(&self) -> Affine3A {
        within(&self.place, Affine3A::from_quat(Quat::from_rotation_y(PI)))
    }
    /// `place`, once its middle is to be at `mid`, whether it is open or shut: turned like that, and so many times as large as the one
    /// that it reads by itself.
    #[inline(never)]
    pub fn at(mid: Vec3, turn: Quat, size: f32, open: f32) -> Affine3A {
        within(&Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, mid), Affine3A::from_translation(Vec3::Z * (-0.5 * BOOK.x * open.sin())))
    }
    /// How far its covers are from each other at the back, for the pages between them.
    pub fn apart(&self) -> f32 {
        toys::SHUT * smooth(0.30, 1.0, self.open)
    }
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        let open = [self.open, self.apart()];
        let place = self.turned();
        toys::book(rig, &place, open, self.look, self.shut, self.times, cam);
        toys::book_line(rig, &place, open, self.times, cam);
    }
    /// The paper of one of its halves (`side`: 1 the right one, -1 the other), folded over by `turn`: 0 it lies there, 1 on the other
    /// half. x runs from the fold to the right, y up, z out of the paper.
    pub fn paper(&self, side: f32, turn: f32) -> Affine3A {
        let a = lerp(self.open, PI - self.open, turn);
        within(&self.place, Affine3A::from_rotation_translation(Quat::from_rotation_y(-a * side), Vec3::Z * DEEP))
    }
    /// The fold between its pages, so high up: there everything comes from.
    pub fn fold(&self, y: f32) -> Vec3 {
        spot(&self.place, vec3(0.0, y, DEEP))
    }
    /// The same book, so much nearer to us that these pieces of the duck lean on it from behind: whatever they do, and whoever pulls at
    /// them, they do not come out through it. (It is looked at from so far away that nobody sees it move.)
    #[optimize(size)]
    pub fn before(mut self, rig: &Rig, what: &[Part], cam: &Cam) -> Self {
        let into = self.place.inverse();
        let to = into.transform_vector3(Vec3::Z);
        // (Shut it is no wall to hide behind, and neither is it when we look at its edge.)
        let (us, wall) = (to.z, smooth(1.25, 0.95, self.open));
        if wall <= 0.0 || us.abs() < 0.15 * to.length() {
            return self;
        }
        let (slope, half) = (self.open.tan(), vec2(BOOK.x * self.open.cos(), BOOK.y));
        let mut by = 0.0f32;
        for q in what.iter().flat_map(|p| rig.now(*p, cam)).map(|p| into.transform_point3(p)) {
            // Its pages look at us, or its covers do.
            let deep = (q.z - q.x.abs().min(half.x) * slope) * us.signum() - if us > 0.0 { DEEP - 0.03 } else { -0.01 };
            // What is beside it is not in its way; but it does not jump when a toe comes near.
            let beside = (q.x.abs() - half.x).max(q.y.abs() - half.y).max(0.0);
            by = by.max(deep / us.abs() - 1.5 * beside);
        }
        self.place.translation.z += by * wall;
        self
    }
    /// The ribbon in it, from the place where it comes out at the lower end of the fold to its tip. The rest of it lies on the ground
    /// before the book; and that one lies there itself, it hangs down its side.
    #[optimize(size)]
    pub fn marker(&self) -> [Vec3; 7] {
        let size = self.place.matrix3.y_axis.length();
        let out = Vec3::from(self.place.matrix3.y_axis) / -size;
        let side = (-Vec3::X * out.y.abs() - Vec3::Y * out.x.abs()).normalize_or(Vec3::X);
        let from = spot(&self.place, vec3(0.0, 0.07 - BOOK.y, DEEP - 0.010));
        [(0.0, 0.0), (0.085, 0.0), (0.112, 0.030), (0.112, 0.085), (0.095, 0.140), (0.100, 0.195), (0.118, 0.245)].map(|(a, b)| {
            let mut p = from + (out * a + side * b) * size;
            // (It lies on its edge there: its broad side is what one sees of it.)
            let low = (0.052 - p.y).max(0.0);
            p += vec3(out.x * low, low, 0.25 * low + 0.10 * b);
            p
        })
    }
    /// A leaf on its way over: `turn` 0 it lies on the right, 1 on the left. `lift`: its lower corner is bent up, 0 to 1.
    #[optimize(size)]
    pub fn leaf(&self, rig: &mut Rig, turn: f32, lift: f32, cam: &Cam) {
        let sheet = blank(self.times % toys::BITES);
        let mut m = Mesh { pos: sheet.pos.iter().map(|p| self.bends(p.truncate(), turn, lift)).collect(), idx: sheet.idx.clone(), ..Mesh::default() };
        m.refresh();
        m.col.resize(m.pos.len(), hex(PAPER));
        // Its edge is seen on the pages, which are of the same paper.
        let n = sheet.rim;
        let edge = Line::default().along((0..n).map(|i| [m.pos[i], m.pos[i + n]]), hex(0xD9B98C));
        if turn > 0.0 || lift > 0.25 {
            // Its other side.
            let mut back = m.clone();
            back.nrm.iter_mut().for_each(|n| *n = -*n);
            back.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
            back.col.iter_mut().for_each(|c| *c *= 0.90);
            m.append(&back);
        }
        if turn > 0.45 {
            // And what is printed on that, as it will lie there on the left.
            let (s, c) = lerp(self.open, PI - self.open, turn).sin_cos();
            let out = vec3(s, 0.0, -c);
            for line in &made(Card::Print).parts {
                let from = m.pos.len() as u32;
                m.pos.extend(line.pos.iter().map(|p| self.bends(vec2(WIDE * 0.5 - p.x, p.y), turn, lift) + out * (0.006 + p.z)));
                m.nrm.extend(line.pos.iter().map(|_| out));
                m.col.extend(&line.col);
                m.idx.extend(line.idx.iter().map(|i| i + from));
            }
        }
        rig.add(&m, &self.place, Paint::GENTLE, cam);
        edge.draw(rig, &self.place, Vec3::ONE, cam);
    }
    /// Its upper outer corner on the stage: there one takes hold of it to turn it.
    pub fn corner(&self, turn: f32) -> Vec3 {
        spot(&self.place, self.bends(vec2(WIDE, 0.7 * HIGH), turn, 0.0))
    }
    /// Where this place of it is then.
    #[inline(never)]
    fn bends(&self, p: Vec2, turn: f32, lift: f32) -> Vec3 {
        // Whoever turns a page takes it by the edge, by the lower corner: that goes ahead. From above on it falls, and then the edge
        // comes last.
        let (ahead, corner) = (0.17 * (TAU * turn).sin(), 0.16 * (PI * turn).sin() * smooth(0.6, 0.3, turn));
        let (u, v) = (p.x / WIDE, 0.5 - p.y / (2.0 * HIGH));
        let fine = if turn > 0.0 { 6 } else { 1 };
        let mut q = Vec3::ZERO;
        for k in 0..fine {
            let m = (k as f32 + 0.5) / fine as f32 * u;
            let (s, c) = lerp(self.open, PI - self.open, (turn + ahead * (2.0 * m - 1.0) + corner * (v - 0.5)).clamp(0.0, 1.0)).sin_cos();
            q += vec3(c, 0.0, s) * (p.x / fine as f32);
        }
        // Rolled up around a pencil that lies across the corner.
        let way = vec2(0.80, -0.60);
        let d = (p - vec2(WIDE, -HIGH)).dot(way) + 0.30 * lift;
        if lift > 0.0 && turn <= 0.0 && d > 0.0 {
            let (r, a) = (0.075, (d / 0.075).min(2.4));
            let (s, c) = a.sin_cos();
            let rest = (d - a * r).max(0.0);
            let (on, up) = (r * s + rest * c - d, r * (1.0 - c) + rest * s);
            let (so, co) = self.open.sin_cos();
            q += vec3(co, 0.0, so) * (way.x * on) + Vec3::Y * (way.y * on) + vec3(-so, 0.0, co) * up;
        }
        q + vec3(0.0, p.y, DEEP + 0.004)
    }
}
/// How far the paper lies before the spine, how wide a page is, and half as high as it is.
const DEEP: f32 = 0.057;
const WIDE: f32 = BOOK.x - 0.020;
const HIGH: f32 = BOOK.y - 0.020;

/// A page as it lies flat, with its bites, and with more corners where it bends. So many of them, the first ones, are its rim; the next
/// ones are as many, a little further in.
struct Blank {
    pos: Vec<Vec3>,
    idx: Vec<u32>,
    rim: usize,
}
#[optimize(size)]
fn blank(bites: u32) -> Rc<Blank> {
    thread_local!(static LAST: RefCell<Option<(u32, Rc<Blank>)>> = const { RefCell::new(None) });
    LAST.with_borrow_mut(|l| {
        if let Some((_, b)) = l.as_ref().filter(|b| b.0 == bites) {
            return b.clone();
        }
        // Rings around the middle, all of them as its outline is: so the bites are in it, and it can be rolled up everywhere.
        let half = vec2(WIDE * 0.5, HIGH);
        let whole = bitten(&round_rect(half, 0.03, 2), vec2(BOOK.x - WIDE * 0.5, -BOOK.y), bites);
        let mut line = Vec::new();
        for (i, a) in whole.iter().enumerate() {
            // (A long straight edge has corners of its own as well.)
            let b = whole[(i + 1) % whole.len()];
            let n = (a.distance(b) / 0.06).ceil().max(1.0) as usize;
            line.extend((0..n).map(|k| a.lerp(b, k as f32 / n as f32)));
        }
        let n = line.len() as u32;
        const RINGS: [f32; 5] = [1.0, 0.88, 0.71, 0.50, 0.26];
        let mid = vec3(half.x, 0.0, 0.0);
        let (mut pos, mut idx) = (Vec::new(), Vec::new());
        for r in RINGS {
            pos.extend(line.iter().map(|p| mid + (*p * r).extend(0.0)));
        }
        let last = pos.len() as u32;
        pos.push(mid);
        for a in 0..last {
            let b = if (a + 1) % n == 0 { a + 1 - n } else { a + 1 };
            idx.extend([a, b, last]);
            if a + n < last {
                let k = idx.len() - 1;
                idx[k] = b + n;
                idx.extend([a, b + n, a + n]);
            }
        }
        let b = Rc::new(Blank { pos, idx, rim: n as usize });
        *l = Some((bites, b.clone()));
        b
    })
}

/// What is in the book, all of it paper. Those up to `Hat` lie flat on their page; of the fish there are three pieces, which move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card { Umbrella, Smile, Six, Hat, Sun, Moon, Duck, Arrow, Fish, Jaw, Tail, Print, Rim, Sheet, Stick, White, Black, Knot, Bubble, Ring }

/// How a piece of a card is made.
enum Cut {
    /// Cut along these corners; or rounded off there.
    Hard(&'static [(f32, f32)]),
    Soft(&'static [(f32, f32)]),
    /// A round one: its middle, and how large it is.
    Round(f32, f32, f32),
    /// Drawn along these corners with a round pencil of this radius, and pressed so flat.
    Drawn(&'static [(f32, f32)], f32, f32),
    /// The same around this middle, so far from it, from here to there (radians).
    Arc([f32; 5], f32),
    /// A moon is a bent sausage that somebody has sat on.
    Moon,
    /// Half a ball that looks at us.
    Dome,
}
use Cut::*;
/// That, its colour, half its thickness, how far it is in front of the middle; and how wide the rim is that is seen of the paper behind it:
/// `NONE`, or `LINED`, none, but the line runs around it as well.
struct Piece(Cut, u32, f32, f32, f32);
const NONE: f32 = 0.0;
const LINED: f32 = -1.0;

/// The colour of its rim, and all that there is on a card, in the order of `Card`.
const CARDS: [(u32, &[Piece]); 20] = [
    // Three hollows below, a stick with a crook.
    (RIM, &[
        Piece(Hard(&[
            (0.150, 0.010), (0.145, 0.049), (0.130, 0.085), (0.106, 0.116), (0.075, 0.140), (0.039, 0.155), (0.0, 0.160), (-0.039, 0.155), (-0.075, 0.140), (-0.106, 0.116), (-0.130, 0.085), (-0.145, 0.049),
            (-0.150, 0.010), (-0.135, 0.031), (-0.100, 0.040), (-0.065, 0.031), (-0.050, 0.010), (-0.035, 0.031), (0.0, 0.040), (0.035, 0.031), (0.050, 0.010), (0.065, 0.031), (0.100, 0.040), (0.135, 0.031),
        ]), 0xF0A294, 0.010, 0.014, 0.020),
        Piece(Drawn(&[(0.0, 0.180), (0.0, 0.06), (0.0, -0.10), (0.012, -0.150), (0.045, -0.158), (0.062, -0.125)], 0.013, 1.0), PENCIL, 0.0, 0.010, LINED),
        Piece(Drawn(&[(0.0, 0.155), (-0.062, 0.10), (-0.05, 0.045)], 0.006, 1.0), 0xD98476, 0.0, 0.030, NONE),
        Piece(Drawn(&[(0.0, 0.155), (0.062, 0.10), (0.05, 0.045)], 0.006, 1.0), 0xD98476, 0.0, 0.030, NONE),
    ]),
    (RIM, &[
        Piece(Round(0.0, 0.0, 0.150), 0xFFD98A, 0.010, 0.014, 0.020),
        Piece(Round(0.052, 0.039, 0.0275), PENCIL, 0.008, 0.024, NONE),
        Piece(Round(-0.052, 0.039, 0.0275), PENCIL, 0.008, 0.024, NONE),
        Piece(Arc([0.0, -0.001, 0.0775, -2.55, -0.59], 0.0138), PENCIL, 0.0, 0.026, NONE),
    ]),
    // From the tip down and once around its belly.
    (RIM, &[Piece(Drawn(&[
        (0.078, 0.150), (0.010, 0.135), (-0.050, 0.075), (-0.080, -0.010), (-0.082, -0.062), (-0.068, -0.109), (-0.029, -0.139), (0.019, -0.142), (0.061, -0.117), (0.081, -0.072), (0.073, -0.024),
        (0.039, 0.010), (-0.009, 0.019), (-0.054, 0.0), (-0.079, -0.042),
    ], 0.029, 0.55), 0x7FAAD0, 0.0, 0.012, 0.017)]),
    (RIM, &[
        Piece(Hard(&[(-0.095, -0.08), (0.095, -0.08), (0.108, 0.130), (0.0, 0.142), (-0.108, 0.130)]), 0x7A6A8C, 0.010, 0.014, 0.020),
        Piece(Hard(&[(0.140, -0.121), (0.158, -0.114), (0.165, -0.095), (0.158, -0.076), (0.140, -0.069), (-0.140, -0.069), (-0.158, -0.076), (-0.165, -0.095), (-0.158, -0.114), (-0.140, -0.121)]), 0x7A6A8C, 0.010, 0.017, 0.020),
        Piece(Hard(&[(-0.098, -0.060), (0.098, -0.060), (0.101, -0.012), (-0.101, -0.012)]), PINK, 0.008, 0.020, NONE),
    ]),
    (RIM, &[
        Piece(Soft(&[
            (0.318, 0.0), (0.222, 0.092), (0.225, 0.225), (0.092, 0.222), (0.0, 0.318), (-0.092, 0.222), (-0.225, 0.225), (-0.222, 0.092), (-0.318, 0.0), (-0.222, -0.092), (-0.225, -0.225), (-0.092, -0.222),
            (0.0, -0.318), (0.092, -0.222), (0.225, -0.225), (0.222, -0.092),
        ]), RIM, 0.010, 0.0, 0.018),
        Piece(Drawn(&[(0.241, 0.0), (0.284, 0.0)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(0.170, 0.170), (0.201, 0.201)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(0.0, 0.241), (0.0, 0.284)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(-0.170, 0.170), (-0.201, 0.201)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(-0.241, 0.0), (-0.284, 0.0)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(-0.170, -0.170), (-0.201, -0.201)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(0.0, -0.241), (0.0, -0.284)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Drawn(&[(0.170, -0.170), (0.201, -0.201)], 0.021, 0.6), RAY, 0.0, 0.010, NONE),
        Piece(Round(0.0, 0.0, 0.198), 0xFFD988, 0.016, 0.014, NONE),
        Piece(Round(0.066, 0.051, 0.032), PENCIL, 0.008, 0.034, NONE),
        Piece(Round(-0.066, 0.051, 0.032), PENCIL, 0.008, 0.034, NONE),
        Piece(Arc([0.0, 0.004, 0.090, -2.55, -0.59], 0.016), PENCIL, 0.0, 0.036, NONE),
    ]),
    // It sleeps.
    (RIM, &[
        Piece(Moon, 0xFFEBA8, 0.0, 0.012, 0.024),
        Piece(Arc([-0.152, 0.052, 0.030, 3.49, 5.93], 0.0085), PENCIL, 0.0, 0.040, NONE),
        Piece(Arc([-0.118, -0.045, 0.024, 3.74, 5.98], 0.0085), PENCIL, 0.0, 0.036, NONE),
    ]),
    (RIM, &[
        Piece(Soft(&[(0.0, -0.165), (0.120, -0.150), (0.150, -0.060), (0.115, 0.030), (0.118, 0.110), (0.070, 0.180), (0.0, 0.200), (-0.070, 0.180), (-0.118, 0.110), (-0.115, 0.030), (-0.150, -0.060), (-0.120, -0.150)]), 0xFFFDF6, 0.010, 0.012, 0.012),
        Piece(Soft(&[(0.045, 0.082), (0.0, 0.104), (-0.045, 0.082), (0.0, 0.058)]), 0xF0913E, 0.010, 0.024, NONE),
        Piece(Round(0.055, -0.170, 0.030), 0xF0913E, 0.008, 0.006, NONE),
        Piece(Round(-0.055, -0.170, 0.030), 0xF0913E, 0.008, 0.006, NONE),
        Piece(Drawn(&[(0.0, 0.195), (0.004, 0.232), (0.028, 0.246), (0.036, 0.222)], 0.010, 1.0), 0xF7D9B8, 0.0, 0.004, NONE),
        Piece(Round(0.080, 0.070, 0.022), 0xF7BDB0, 0.008, 0.016, NONE),
        Piece(Round(-0.080, 0.070, 0.022), 0xF7BDB0, 0.008, 0.016, NONE),
        Piece(Round(0.052, 0.118, 0.017), 0x3A2018, 0.008, 0.022, NONE),
        Piece(Round(-0.052, 0.118, 0.017), 0x3A2018, 0.008, 0.022, NONE),
    ]),
    // Theirs: what they have on the desktop instead of a wing.
    (0x5A3A2A, &[Piece(Hard(&[(-0.100, 0.175), (-0.100, -0.140), (-0.026, -0.071), (0.022, -0.175), (0.076, -0.151), (0.030, -0.051), (0.132, -0.047)]), 0xFFFFFF, 0.010, 0.014, 0.017)]),
    // The upper half of the fish: behind its mouth it goes all the way down. Its mouth looks to the right.
    (RIM, &[
        Piece(Soft(&[
            (0.060, -0.010), (0.245, 0.030), (0.268, 0.070), (0.215, 0.128), (0.120, 0.172), (0.0, 0.180), (-0.120, 0.140), (-0.230, 0.045), (-0.230, -0.030), (-0.130, -0.125), (-0.010, -0.165), (0.055, -0.140),
        ]), BLUE, 0.012, 0.012, 0.016),
        Piece(Soft(&[(0.090, 0.140), (0.030, 0.235), (-0.050, 0.250), (-0.120, 0.215), (-0.110, 0.120)]), FIN, 0.010, -0.004, LINED),
        Piece(Round(0.090, -0.012, 0.118), PINK, 0.008, -0.016, NONE),
        Piece(Soft(&[(-0.020, 0.0), (-0.060, 0.030), (-0.130, 0.012), (-0.120, -0.050), (-0.055, -0.045)]), FIN, 0.008, 0.026, NONE),
        Piece(Round(0.132, 0.092, 0.050), 0xFFFFFF, 0.008, 0.026, NONE),
        Piece(Round(0.143, 0.092, 0.029), 0x2A1512, 0.008, 0.034, NONE),
        Piece(Round(0.133, 0.104, 0.010), 0xFFFFFF, 0.008, 0.042, NONE),
    ]),
    (RIM, &[Piece(Soft(&[(0.045, 0.010), (0.225, 0.022), (0.246, -0.018), (0.190, -0.090), (0.095, -0.145), (0.0, -0.155), (-0.030, -0.060)]), 0xA9CBE2, 0.012, 0.004, 0.014)]),
    (RIM, &[Piece(Soft(&[(0.045, 0.035), (-0.060, 0.100), (-0.150, 0.165), (-0.190, 0.120), (-0.140, 0.0), (-0.190, -0.120), (-0.150, -0.165), (-0.060, -0.100)]), FIN, 0.012, 0.012, 0.014)]),
    // Four lines of print. Nobody can read them, the duck least of all.
    (RIM, &[
        Piece(Drawn(&[(-0.140, 0.150), (0.140, 0.150)], 0.012, 0.35), 0xD3AE7E, 0.0, 0.0, NONE),
        Piece(Drawn(&[(-0.140, 0.080), (0.110, 0.080)], 0.012, 0.35), 0xD3AE7E, 0.0, 0.0, NONE),
        Piece(Drawn(&[(-0.140, 0.010), (0.140, 0.010)], 0.012, 0.35), 0xD3AE7E, 0.0, 0.0, NONE),
        Piece(Drawn(&[(-0.140, -0.060), (0.0, -0.060)], 0.012, 0.35), 0xD3AE7E, 0.0, 0.0, NONE),
    ]),
    // Around the duck itself, as it stands there with its wings out: who has a rim is made of paper. In its own axes.
    (RIM, &[Piece(Soft(&[
        (0.0, -0.13), (0.46, -0.13), (0.80, 0.06), (0.98, 0.34), (1.20, 0.56), (1.20, 0.86), (0.96, 1.04), (0.93, 1.38), (0.80, 1.74), (0.50, 2.00), (0.24, 2.10), (0.17, 2.30),
        (-0.17, 2.30), (-0.24, 2.10), (-0.50, 2.00), (-0.80, 1.74), (-0.93, 1.38), (-0.96, 1.04), (-1.20, 0.86), (-1.20, 0.56), (-0.98, 0.34), (-0.80, 0.06), (-0.46, -0.13),
    ]), RIM, 0.030, 0.0, LINED)]),
    // One loose page, hanging down from the middle of its upper edge.
    (RIM, &[Piece(Hard(&[(0.180, -0.820), (0.205, -0.795), (0.205, -0.025), (0.180, 0.0), (-0.180, 0.0), (-0.205, -0.025), (-0.205, -0.795), (-0.180, -0.820)]), PAPER, 0.008, 0.0, LINED)]),
    // One long, and upright.
    (RIM, &[Piece(Drawn(&[(0.0, 0.0), (0.0, 1.0)], 0.017, 1.0), STICK, 0.0, 0.0, LINED)]),
    (RIM, &[Piece(Dome, 0xFFFFFF, 0.0, 0.0, LINED)]),
    (RIM, &[Piece(Dome, 0x2A1512, 0.0, 0.0, NONE)]),
    (RIM, &[Piece(Dome, RIBBON[0], 0.0, 0.0, LINED)]),
    (RIM, &[Piece(Dome, 0xC4E2F2, 0.0, 0.0, LINED)]),
    // Behind an eye that is stuck on something as white as itself.
    (RIM, &[Piece(Round(0.0, 0.0, 1.085), 0xB07A55, 0.02, 0.0, NONE)]),
];

struct Made {
    parts: Vec<Mesh>,
    line: Option<Line>,
}
#[optimize(size)]
/// Made once, and kept for good.
fn made(what: Card) -> &'static Made {
    thread_local!(static MADE: [OnceCell<&'static Made>; CARDS.len()] = const { [const { OnceCell::new() }; CARDS.len()] });
    MADE.with(|m| *m[what as usize].get_or_init(|| {
        let (dye, pieces) = &CARDS[what as usize];
        // What the line runs around, and the rest.
        let (mut lined, mut on) = (Vec::new(), Mesh::default());
        for p in *pieces {
            let own = piece(p, 0.0, p.1, p.2, p.3);
            if p.4 > 0.0 {
                lined.push(piece(p, p.4, *dye, 0.012, 0.0));
            }
            if p.4 < 0.0 { lined.push(own) } else { on.append(&own) }
        }
        let line = (!lined.is_empty()).then(|| Line::around(&lined.iter().collect::<Vec<_>>()));
        lined.iter().for_each(|m| on.append(m));
        Box::leak(Box::new(Made { parts: by_colour(&on), line }))
    }))
}
/// One piece of a card, `by` larger all round.
#[optimize(size)]
fn piece(p: &Piece, by: f32, dye: u32, half: f32, z: f32) -> Mesh {
    let (along, r, flat) = match p.0 {
        Hard(l) => (points(l), 0.0, 1.0),
        Soft(l) => (closed(&points(l), 3), 0.0, 1.0),
        Round(x, y, r) => (disc(r, (11.0 + 70.0 * r) as usize).iter().map(|p| *p + vec2(x, y)).collect(), 0.0, 1.0),
        Drawn(l, r, flat) => (points(l), r + by, if by > 0.0 { 0.45 * flat } else { flat }),
        Arc([x, y, far, from, to], r) => (arc(far, from, to, 5).iter().map(|p| *p + vec2(x, y)).collect(), r, 1.0),
        Moon => return crescent(by, dye, z),
        Dome => return moved(lathe(&[(1.0, 0.0), (0.90, 0.24), (0.62, 0.43), (0.31, 0.52), (0.0, 0.55)].map(|p| vec2(p.0, p.1)), 14, &|_| hex(dye)), Vec3::ZERO, Quat::from_rotation_x(PI * 0.5)),
    };
    if r > 0.0 {
        // With a pencil.
        let mut line: Vec<Vec3> = along.iter().map(|p| p.extend(0.0)).collect();
        if line.len() > 2 {
            line = bent(&line, 3);
        }
        return pressed(Mesh::tube(&line, &|_| r, 7, &|_| hex(dye)), flat, z);
    }
    // With scissors.
    let n = along.len();
    let line: Vec<Vec2> = (0..n).map(|i| {
        let d = (along[(i + 1) % n] - along[(i + n - 1) % n]).normalize_or(Vec2::X);
        along[i] + vec2(d.y, -d.x) * by
    }).collect();
    moved(plate(&line, half, 0.008f32.min(half * 0.7), hex(dye)), Vec3::Z * z, Quat::IDENTITY)
}
/// Somebody has sat on it.
#[optimize(size)]
fn pressed(mut m: Mesh, flat: f32, z: f32) -> Mesh {
    m.pos.iter_mut().for_each(|p| p.z = p.z * flat + z);
    m.nrm.iter_mut().for_each(|n| *n = vec3(n.x, n.y, n.z / flat).normalize_or(Vec3::Z));
    m
}
fn arc(r: f32, from: f32, to: f32, n: usize) -> Vec<Vec2> {
    (0..=n).map(|i| Vec2::from_angle(lerp(from, to, i as f32 / n as f32)) * r).collect()
}
fn points(p: &[(f32, f32)]) -> Vec<Vec2> {
    p.iter().map(|p| vec2(p.0, p.1)).collect()
}
fn crescent(more: f32, dye: u32, z: f32) -> Mesh {
    let line: Vec<Vec3> = arc(0.150, 1.10, TAU - 1.10, 18).iter().map(|p| p.extend(0.0)).collect();
    pressed(Mesh::tube(&line, &|t| more + 0.008 + 0.092 * (PI * t).sin().max(0.0).powf(0.8), 11, &|_| hex(dye)), 0.24, z)
}

/// `place`: from its own axes (in its middle, x to the right, y up, z to us) to the stage.
pub fn card(rig: &mut Rig, what: Card, place: &Affine3A, cam: &Cam) {
    shown(rig, what, place, Paint::GENTLE, cam);
}
#[optimize(size)]
fn shown(rig: &mut Rig, what: Card, place: &Affine3A, paint: Paint, cam: &Cam) {
    let made = made(what);
    made.parts.iter().for_each(|m| rig.add(m, place, paint.clone(), cam));
    if let Some(line) = &made.line {
        line.draw(rig, place, Vec3::ONE, cam);
    }
}

/// The paper fish with its mouth so far open (radians) and its tail wagged to one side. `place`: in the corner of its mouth, which looks
/// along x.
#[optimize(size)]
pub fn fish(rig: &mut Rig, place: &Affine3A, gape: f32, wag: f32, cam: &Cam) {
    // (Its tail beats to us, never away: there is a page behind it.)
    let piece = |p: Vec3, turn: f32, about: f32| within(place, Affine3A::from_rotation_translation(Quat::from_rotation_z(turn) * Quat::from_rotation_y(about), vec3(-0.060, 0.010, 0.0) + p));
    card(rig, Card::Tail, &piece(vec3(-0.225, 0.005, -0.030), wag, 0.5 * wag.abs()), cam);
    // Both jaws turn around its corner.
    let jaw = Quat::from_rotation_z(-gape);
    card(rig, Card::Jaw, &within(place, Affine3A::from_rotation_translation(jaw, jaw * vec3(-0.060, 0.010, 0.0) - Vec3::Z * 0.032)), cam);
    card(rig, Card::Fish, &piece(Vec3::ZERO, 0.35 * gape, 0.0), cam);
}

/// A stick from the fold up to a card.
#[optimize(size)]
pub fn stick(rig: &mut Rig, from: Vec3, to: Vec3, cam: &Cam) {
    let long = from.distance(to);
    if long > 0.05 {
        card(rig, Card::Stick, &Affine3A::from_scale_rotation_translation(vec3(1.0, long, 1.0), Quat::from_rotation_arc(Vec3::Y, (to - from) / long), from), cam);
    }
}

/// A bubble, so large (half of it), with the light of a window on it.
#[optimize(size)]
pub fn bubble(rig: &mut Rig, at: Vec3, r: f32, cam: &Cam) {
    shown(rig, Card::Bubble, &toys::at(&Affine3A::IDENTITY, at, Quat::IDENTITY, vec3(r, r, r)), Paint::GLOSSY, cam);
    shown(rig, Card::White, &toys::at(&Affine3A::IDENTITY, at + vec3(-0.36, 0.40, 0.42) * r, Quat::IDENTITY, vec3(0.17, 0.12, 0.10) * r), Paint::GLOSSY, cam);
}

/// Two eyes on something that has none: so large, and they look there (right and up, -1 to 1). `shut`: 0 to 1; then each is a line.
#[optimize(size)]
pub fn eyes(rig: &mut Rig, place: &Affine3A, r: f32, look: Vec2, shut: f32, cam: &Cam) {
    for s in [1.0, -1.0] {
        eye(rig, &within(place, Affine3A::from_translation(vec3(1.02 * s * r, 0.0, 0.0))), r, look, shut, cam);
    }
}
/// One of them, in the middle of its place.
#[optimize(size)]
pub fn eye(rig: &mut Rig, place: &Affine3A, r: f32, look: Vec2, shut: f32, cam: &Cam) {
    let open = 1.0 - 0.9 * shut;
    let at = |what: Card, p: Vec2, z: f32, size: Vec2, paint: Paint, rig: &mut Rig| shown(rig, what, &toys::at(place, p.extend(z) * r, Quat::IDENTITY, vec3(size.x, size.y, size.x) * r), paint, cam);
    if shut > 0.7 {
        at(Card::Black, vec2(0.0, -0.15), 0.32, vec2(0.85, 0.16), Paint::SATIN, rig);
        return;
    }
    at(Card::White, Vec2::ZERO, 0.0, vec2(1.0, open), Paint::SATIN, rig);
    at(Card::Black, look * vec2(0.34, 0.34 * open), 0.32, vec2(0.56, 0.56 * open), Paint::GLOSSY, rig);
}

/// The big fish, all round, with the duck in its mouth. In its own axes the head it has swallowed is in the middle, and its mouth is
/// open to +z.
struct Hood {
    skin: Vec<Mesh>,
    eye: Vec<Mesh>,
    /// The same eye, shut.
    lid: Vec<Mesh>,
    /// Around all of it, and around an eye.
    lines: [Line; 2],
}
thread_local!(static HOOD: OnceCell<Hood> = const { OnceCell::new() });
/// Its eyes sit where the hands of a clock are at a quarter to three: higher up it is a frog.
const EYE: Vec3 = vec3(0.955, 0.10, 0.17);
/// From its nape, over its fat cheeks to the lips: how far from its axis, and where along that.
const SKIN: [(f32, f32); 9] = [(0.0, -0.80), (0.24, -0.785), (0.50, -0.70), (0.76, -0.50), (0.93, -0.22), (0.985, 0.04), (0.950, 0.19), (0.87, 0.28), (0.785, 0.32)];
/// The three rays of the fin on its back, which lean over (from the front they would be no more than a thorn), the fins at its sides, the
/// two halves of its tail: a middle, half its size, and how far it is turned.
const FINS: [([f32; 3], [f32; 3], f32); 7] = [
    ([-0.003, 1.032, 0.0], [0.085, 0.20, 0.045], 0.55),
    ([0.068, 1.080, 0.0], [0.085, 0.25, 0.045], -0.05),
    ([0.133, 1.026, 0.0], [0.085, 0.20, 0.045], -0.65),
    ([1.03, -0.36, 0.10], [0.23, 0.115, 0.05], -0.55),
    ([-1.03, -0.36, 0.10], [0.23, 0.115, 0.05], 0.55),
    ([-1.114, 1.054, -0.28], [0.125, 0.26, 0.045], 0.45),
    ([-1.220, 0.780, -0.28], [0.125, 0.26, 0.045], 1.95),
];

/// So far along its skin from the nape, on this side of it: a place there.
#[optimize(size)]
fn on_skin(mut far: f32, a: f32) -> Vec3 {
    let mut p = SKIN[0];
    for q in SKIN {
        let long = (q.0 - p.0).hypot(q.1 - p.1);
        if far <= long {
            let t = far / long.max(1e-6);
            p = (lerp(p.0, q.0, t), lerp(p.1, q.1, t));
            break;
        }
        far -= long;
        p = q;
    }
    (Vec2::from_angle(a) * (p.0 + 0.010)).extend(p.1)
}
/// Scales: without them it might be a whale. Half a ring each, all of one flat piece.
#[optimize(size)]
fn scales() -> Mesh {
    let mut m = Mesh::default();
    for (k, (u, r, n)) in [(1.72f32, 0.985f32, 22), (1.50, 0.95, 22), (1.27, 0.86, 18), (1.04, 0.72, 16), (0.80, 0.55, 12)].into_iter().enumerate() {
        for i in 0..n {
            let a = (i as f32 + 0.5 * (k % 2) as f32) / n as f32 * TAU;
            // (Under its chin there is the duck: there they would come out of that.)
            if a.sin() < [-2.0, -0.90, -0.70, -0.70, -0.70][k] {
                continue;
            }
            let first = m.pos.len() as u32;
            for j in 0..14 {
                let (s, c) = (PI * ((j / 2) as f32 / 6.0)).sin_cos();
                let far = if j % 2 == 0 { 1.0 } else { 0.76 };
                let p = on_skin(u - 0.082 * far * s, a + 0.094 * far * c / r);
                m.pos.push(p);
                // (They look to the front more than the skin does: on its shaded side they would be dark.)
                m.nrm.push((p + Vec3::Z * 0.55).normalize_or(Vec3::Z));
                m.col.push(hex(FIN));
                if j > 1 {
                    let q = first + j;
                    m.idx.extend(if j % 2 == 0 { [q - 2, q - 1, q] } else { [q - 2, q, q - 1] });
                }
            }
        }
    }
    m
}

/// A ball, stretched so far along its axes and turned. Its poles lie along its own y: from the front its outline has `n` corners on
/// either side, and it takes no more than a few `sides` if it is flat.
#[optimize(size)]
fn ball(c: Vec3, r: Vec3, turn: Quat, [n, sides]: [usize; 2], dye: u32) -> Mesh {
    let mut m = lathe(&arc(1.0, -0.5 * PI, 0.5 * PI, n), sides, &|_| hex(dye));
    for (p, out) in m.pos.iter_mut().zip(&mut m.nrm) {
        (*p, *out) = (*p * r, (*p / r).normalize_or(Vec3::Y));
    }
    moved(m, c, turn)
}

impl Hood {
    #[optimize(size)]
    fn new() -> Hood {
        // Out over its skin, around the lips, and inside back again.
        let line: Vec<Vec2> = points(&SKIN).into_iter().chain([7, 5, 3, 1, 0].map(|i: usize| vec2((SKIN[i].0 - 0.055).max(0.0), SKIN[i].1 + 0.05 * (1.0 - SKIN[i].0)))).collect();
        let bowl = moved(lathe(&line, 40, &|i| hex(if i < SKIN.len() { BLUE } else { PINK })), Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
        let mut skin = by_colour(&bowl);
        // Its tail hangs over to the side like that of a nightcap: there is no other way to see from the front that it has one. (It
        // begins on its skin, not under that: whoever looks into its mouth would see it come through.)
        skin.push(Mesh::tube(&bent(&[vec3(-0.10, 0.90, -0.42), vec3(-0.42, 0.99, -0.42), vec3(-0.74, 1.02, -0.36), vec3(-1.02, 0.86, -0.30)], 4), &|t| lerp(0.185, 0.085, t) * smooth(-0.08, 0.22, t), 9, &|_| hex(BLUE)));
        skin.push(join(FINS.iter().map(|(c, r, turn)| ball(Vec3::from(*c), Vec3::from(*r), Quat::from_rotation_z(*turn), [10, 8], FIN)).collect()));
        let lips: Vec<Vec3> = arc(SKIN[8].0, 0.0, TAU, 40).iter().map(|p| p.extend(SKIN[8].1)).collect();
        skin.push(Mesh::tube(&lips, &|_| 0.070, 7, &|_| hex(0xB9D6E8)));
        let mut around = Line::around(&[&skin[0], &skin[2], &skin[3], &skin[4]]);
        (around.back, around.rim) = (0.1, true);
        skin.push(scales());
        let turn = Quat::from_rotation_y(0.42);
        let round = |r: f32, dye: u32| ball(Vec3::ZERO, vec3(r, r, 0.71 * r), turn, [14, 12], dye);
        let eye = vec![
            round(0.190, 0xFFFFFF),
            ball(turn * vec3(-0.012, 0.0, 0.098), vec3(0.100, 0.115, 0.055), turn, [14, 10], 0x2A1512),
            ball(turn * vec3(-0.045, 0.045, 0.140), Vec3::splat(0.028), turn, [5, 8], 0xFFFFFF),
        ];
        // One line that laughs.
        let lash = [vec3(-0.135, -0.040, 0.095), vec3(0.0, 0.020, 0.140), vec3(0.135, -0.040, 0.095)].map(|p| turn * p);
        let lid = vec![round(0.193, 0xA9CBE2), Mesh::tube(&bent(&lash, 4), &|_| 0.016, 6, &|_| hex(0x3A2A24))];
        Hood { lines: [around, Line::around(&[&eye[0]])], skin, eye, lid }
    }
}

/// `place`, as much nearer to us as it takes to keep under its skin what belongs there: whoever pulls at a belly does not pull it
/// out through a fish. `worn`: its place on the head at rest. (Nobody sees it move, see `Book::before`.)
#[optimize(size)]
pub fn hood_before(rig: &Rig, mut place: Affine3A, worn: &Affine3A, cam: &Cam) -> Affine3A {
    // How wide it is there, so far along its axis.
    let wide = |z: f32| SKIN.windows(2).find(|w| z >= w[0].1 && z <= w[1].1).map_or(0.0, |w| lerp(w[0].0, w[1].0, (z - w[0].1) / (w[1].1 - w[0].1)));
    let holds = |q: Vec3, spare: f32| q.truncate().length() < wide(q.z) - spare;
    let (into, rest) = (place.inverse(), worn.inverse());
    let us = into.transform_vector3(Vec3::Z);
    let (lips, front) = (SKIN[8], us / us.length());
    let mut by = 0.0f32;
    for (p, q) in rig.flesh(Part::Skin).pos.iter().zip(rig.now(Part::Skin, cam)) {
        if !holds(rest.transform_point3(*p), 0.05) {
            continue;
        }
        let q = into.transform_point3(q);
        // What one sees in its mouth may be seen, and what is behind its middle is hidden anyway.
        let seen = q + us * ((lips.1 - q.z) / us.z);
        if seen.truncate().length() < lips.0 || q.dot(front) < 0.0 {
            continue;
        }
        by = (0..48).map(|i| i as f32 * 0.01).find(|by| holds(q - us * *by, 0.02)).unwrap_or(0.0).max(by);
    }
    place.translation.z += by;
    place
}

/// `shut`: how far its eyes are, 0 to 1.
#[optimize(size)]
pub fn hood(rig: &mut Rig, place: &Affine3A, shut: f32, cam: &Cam) {
    HOOD.with(|h| {
        let h = h.get_or_init(Hood::new);
        // (It is so large, and so even, that light is asked for at its corners only.)
        h.skin.iter().for_each(|m| rig.add(m, place, Paint { gentle: true, ..Paint::SATIN }, cam));
        h.lines[0].draw(rig, place, Vec3::ONE, cam);
        for s in [1.0, -1.0] {
            // (A mirror turns every triangle inside out, so the other eye is turned round instead: it looks as far to its side.)
            let at = within(place, Affine3A::from_rotation_translation(Quat::from_rotation_y(if s > 0.0 { 0.0 } else { -0.84 }), EYE * vec3(s, 1.0, 1.0)));
            if shut < 0.9 {
                h.eye.iter().for_each(|m| rig.add(m, &at, Paint::GLOSSY, cam));
            }
            if shut > 0.02 {
                // The lid comes down from above. (On its way it is thicker, or the pupil would come through it.)
                let lid = toys::at(&at, Vec3::Y * 0.19 * (1.0 - shut), Quat::IDENTITY, vec3(1.0, shut, if shut < 0.9 { 1.4 } else { 1.0 }));
                h.lid.iter().for_each(|m| rig.add(m, &lid, Paint::GLOSSY, cam));
            }
            h.lines[1].draw(rig, &at, Vec3::ONE, cam);
        }
    });
}

/// The colours of the ribbon that marks the page it has got to: no more than its cheeks have.
const RIBBON: [u32; 2] = [0xEFA69C, 0xDD8A80];
/// It lies along this line, from its upper end to its lower one, with its broad side to us.
#[optimize(size)]
pub fn ribbon(rig: &mut Rig, line: &[Vec3], half: f32, cam: &Cam) {
    band(rig, &across(line, half), cam);
}
fn along(line: &[Vec3], i: usize) -> Vec3 {
    (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalize_or(-Vec3::Y)
}
/// Its left edge, its middle and its right edge, wherever this line goes.
pub fn across(line: &[Vec3], half: f32) -> Vec<[Vec3; 3]> {
    (0..line.len()).map(|i| {
        let side = Vec3::Z.cross(along(line, i)).normalize_or(Vec3::X) * half;
        [line[i] - side, line[i], line[i] + side]
    }).collect()
}
/// The same, where each of its edges is told where it lies.
#[optimize(size)]
pub fn band(rig: &mut Rig, rows: &[[Vec3; 3]], cam: &Cam) {
    let n = rows.len();
    let line: Vec<Vec3> = rows.iter().map(|r| r[1]).collect();
    let (mut m, dye, edge) = (Mesh::default(), hex(RIBBON[0]), hex(RIBBON[1]));
    for (i, row) in rows.iter().enumerate() {
        let way = along(&line, i);
        let face = way.cross(row[2] - row[0]).normalize_or(Vec3::Z);
        for (k, p) in row.iter().enumerate() {
            // It ends in two points.
            m.pos.push(*p - if k == 1 && i + 1 == n { way * 0.055 } else { Vec3::ZERO });
            m.nrm.push(face);
            m.col.push(if k == 1 { dye } else { edge });
        }
    }
    for i in 0..n as u32 - 1 {
        for k in 0..2 {
            let (a, b) = (i * 3 + k, (i + 1) * 3 + k);
            m.idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
    }
    let mut back = m.clone();
    back.nrm.iter_mut().for_each(|v| *v = -*v);
    back.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    let rim: Vec<u32> = (0..n as u32).map(|i| i * 3).chain([(n as u32 - 1) * 3 + 1]).chain((0..n as u32).rev().map(|i| i * 3 + 2)).collect();
    let edges: Vec<[Vec3; 2]> = rim.iter().map(|&i| [m.pos[i as usize], line[(i / 3) as usize]]).collect();
    m.append(&back);
    rig.add(&m, &Affine3A::IDENTITY, Paint::SOFT, cam);
    Line::default().along(edges, edge).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
}
/// Where it is tied.
pub fn knot(rig: &mut Rig, at: Vec3, r: f32, cam: &Cam) {
    card(rig, Card::Knot, &Affine3A::from_scale_rotation_translation(vec3(1.25, 0.80, 1.0) * r, Quat::from_rotation_z(-0.12), at), cam);
}
