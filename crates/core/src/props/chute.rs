//! Its parachute: a round piece of its quilt, a small one; the bag that goes on its back; and the belt and the
//! cords between them.
//!
//! Every corner of the cloth hangs on a spring from where it ought to be just now (`Shape`), and a little on its neighbours: so it fills,
//! sags, falls over somebody and is pulled away as soft things do, and wobbles after all of that. All places are seen from the duck's feet.
use super::line::Line;
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, smin};
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::TAU;
use std::rc::Rc;

/// Rings from the middle to the hem, and corners around each. Eight cords, and as many patches.
const RINGS: usize = 9;
const ROUND: usize = 40;
const CORDS: usize = 8;
const ALL: usize = (RINGS + 1) * ROUND;
/// How wide it is when it is full, and how high.
const WIDE: f32 = 0.74;
const HIGH: f32 = 0.66;
const THICK: f32 = 0.020;
/// Somebody under it, from the top of the head down to the ground: how far out the cloth lies, and how high.
const OVER: [(f32, f32); 10] = [(0.0, 1.94), (0.36, 1.86), (0.58, 1.70), (0.73, 1.46), (0.81, 1.20), (0.82, 0.98), (0.86, 0.62), (0.94, 0.28), (1.02, 0.07), (1.30, 0.03)];

/// How it ought to lie.
#[derive(Clone, Copy, Default)]
pub struct Shape {
    /// Out of the bag: 0 it is in there, 1 it is full of air.
    pub open: f32,
    /// The middle of its opening, and how far its top leans to the right.
    pub mid: Vec3,
    pub lean: f32,
    /// No air on this side (1: on the right of the picture), so much.
    pub limp: f32,
    pub side: f32,
    /// It has come down over somebody: 1. Who has hips there, and the top of the head there.
    pub over: f32,
    pub hips: Vec3,
    pub crown: Vec3,
    /// The head is through the hole: 1, the cloth hangs from the shoulders.
    pub worn: f32,
    /// Where something pushes from inside: how high, which way (radians, 0 right, a quarter turn towards us), how far.
    pub knocks: [Vec3; 3],
    /// Where the bag is, and how much of it has been stuffed in there.
    pub bag: Vec3,
    pub packed: f32,
}

pub struct Cloth {
    at: Vec<Vec3>,
    v: Vec<Vec3>,
    /// How its middle moved a moment ago.
    was: Vec2,
    pub shape: Shape,
}

/// Along `OVER`, so far down from the top.
#[optimize(size)]
#[inline(never)]
fn down(mut s: f32) -> (f32, f32) {
    for w in OVER.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let long = a.distance(b);
        if s < long {
            return a.lerp(b, s / long).into();
        }
        s -= long;
    }
    OVER[9]
}
/// So far along there is the neck.
const NECK: f32 = 1.47;

impl Shape {
    /// Where this corner of the cloth ought to be: 0 in the middle, 1 at the hem; and around it.
    #[optimize(size)]
    fn goal(&self, u: f32, a: f32) -> Vec3 {
        let (sin, cos) = a.sin_cos();
        // Each patch has a belly of its own.
        let belly = (a * CORDS as f32 * 0.5).sin().abs();
        let (s, c) = (u * 1.50).sin_cos();
        let wide = WIDE * s * (1.0 + 0.085 * belly * u) * lerp(0.16, 1.0, self.open);
        let tall = (HIGH * c + 0.07 * belly * u.powi(4)) * lerp(1.9, 1.0, self.open);
        let mut p = Vec3::new(wide * cos, tall, wide * sin);
        // Its air is gone there: that side hangs down, in folds.
        let limp = self.limp * smooth(-0.55, 0.60, cos * self.side);
        let folds = (a * 5.0 + u * 7.0).sin();
        p = p.lerp(Vec3::new(0.60 * s * cos * (1.0 + 0.10 * folds), 0.24 - 0.80 * u * u + 0.07 * folds, 0.60 * s * sin * (1.0 + 0.10 * folds)), limp);
        p = self.mid + Quat::from_rotation_z(-self.lean) * p;
        if self.open < 1.0 {
            p = self.bag.lerp(p, smooth(0.0, 0.45, self.open));
        }
        if self.over > 0.0 {
            let long = lerp(lerp(1.0, 2.24, self.over), 0.70, self.worn);
            let (r, y) = down(NECK * self.worn + u * long);
            let up = self.crown - self.hips;
            let tall = up.length() / 1.37;
            let loose = 1.0 + 0.055 * u * u * (a * 7.0 + 0.6).cos() - 0.14 * self.worn.powi(6) * (1.0 - u) + 0.05 * self.worn * u;
            let mut r = r * loose / tall.max(0.5).sqrt();
            for k in self.knocks {
                let far = (a - k.y + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
                let near = (-(far * far) / 0.20 - (y - k.x).powi(2) / 0.055).exp();
                // (A round thing, not a tip.)
                r += k.z * near * (2.0 - near);
            }
            let mut q = self.hips + up / 1.37 * (y - 0.5) + Vec3::new(r * cos, 0.0, 0.88 * r * sin);
            q.y = q.y.max(0.02);
            // (Its hem comes down first, like the hat that puts out a candle; the middle still has air under it.)
            p = p.lerp(q, smooth(0.18 * (1.0 - u), 1.0 - 0.18 * u, self.over));
        }
        // Over its head and into the bag it goes, the hem last.
        let ball = self.bag + Vec3::new(s * cos, c, s * sin) * 0.09;
        let goes = smooth(0.40 * u, 0.55 + 0.45 * u, self.packed);
        // (Well clear of its beak.)
        p.lerp(ball, goes * goes) + Vec3::new(0.34 * cos, 1.5, 0.50 * sin) * bump(goes).max(0.0).sqrt().min(goes * 6.0)
    }
}

impl Cloth {
    #[optimize(size)]
    pub fn new(shape: Shape) -> Self {
        let mut c = Cloth { at: vec![Vec3::ZERO; ALL], v: vec![Vec3::ZERO; ALL], was: Vec2::ZERO, shape };
        (0..ALL).for_each(|i| c.at[i] = c.goal(i));
        c
    }
    fn goal(&self, i: usize) -> Vec3 {
        self.shape.goal((i / ROUND) as f32 / RINGS as f32, (i % ROUND) as f32 / ROUND as f32 * TAU)
    }
    /// A moment later. It swings so often a second by itself (`damp`: how soon that is over); `moves`: how fast the duck goes.
    #[optimize(size)]
    #[inline(never)]
    pub fn step(&mut self, hz: f32, damp: f32, moves: Vec2, dt: f32) {
        let jerk = (self.was - moves).clamp_length_max(3.0).extend(0.0) * 0.6;
        self.was = moves;
        self.v.iter_mut().for_each(|v| *v += jerk);
        let goals: Vec<Vec3> = (0..ALL).map(|i| self.goal(i)).collect();
        let n = (dt * 200.0).ceil().clamp(1.0, 8.0);
        let (h, w) = (dt.min(0.04) / n, TAU * hz);
        for _ in 0..n as usize {
            let off: Vec<Vec3> = self.at.iter().zip(&goals).map(|(p, g)| *p - *g).collect();
            for i in 0..ALL {
                let (j, k) = (i / ROUND, i % ROUND);
                let (l, r) = (j * ROUND + (k + 1) % ROUND, j * ROUND + (k + ROUND - 1) % ROUND);
                // (The first ring is one spot: what lies across it is its neighbour.)
                let (a, b) = (if j > 0 { i - ROUND } else { (k + ROUND / 2) % ROUND }, if j < RINGS { i + ROUND } else { i });
                let near = (off[l] + off[r] + off[a] + off[b]) * 0.25 - off[i];
                let v = self.v[i];
                self.v[i] = v + (near * 900.0 - off[i] * (w * w) - v * (2.0 * damp * w)) * h;
            }
            for (p, v) in self.at.iter_mut().zip(&self.v) {
                *p += *v * h;
            }
        }
    }
    /// How high a ring of it lies.
    fn height(&self, ring: usize) -> f32 {
        self.at[ring * ROUND..][..ROUND].iter().map(|p| p.y).sum::<f32>() / ROUND as f32
    }
    /// Is that within its outline, or nearly?
    #[optimize(size)]
    pub fn holds(&self, p: Vec2) -> bool {
        let (lo, hi) = self.at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), q| (l.min(q.truncate()), h.max(q.truncate())));
        p.cmpgt(lo).all() && p.cmplt(hi).all() && ((p - (lo + hi) * 0.5) / ((hi - lo) * 0.5)).length() < 1.15
    }
    fn hole(&self) -> bool {
        self.shape.worn > 0.02
    }

    /// Puts it into the picture, `size` large; `up`: so high are the feet. `belt`: where the cords are tied, on the left and the right.
    #[optimize(size)]
    #[inline(never)]
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, up: f32, size: f32, belt: [Vec3; 2], print: &Rc<Texture>) {
        let s = self.shape;
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, self.shape.bag * (1.0 - size) + Vec3::Y * up);
        if s.over > 0.45 && s.packed < 0.70 && size > 0.98 {
            // Nothing of the duck comes through it: what is under it is not drawn.
            let (hem, hole) = (self.height(RINGS) + up, if self.hole() { self.at[ROUND..2 * ROUND].iter().fold(f32::MAX, |y, p| y.min(p.y)) + up - if s.packed > 0.0 { 0.02 } else { 0.12 } } else { f32::MAX });
            rig.only(cam, Box::new(move |p| (hem - p.y).max(p.y - hole)));
        }
        let m = self.sheet();
        rig.add(&m, &place, Paint::picture(print.clone(), false), cam);
        Line::around(&[&m]).toned(hex(0xF3D3B0)).draw(rig, &place, Vec3::ONE, cam);

        let ties = smooth(0.0, 0.3, s.open) * smooth(0.40, 0.15, s.over) * size;
        if ties > 0.02 {
            let mut all = Mesh::default();
            for c in 0..CORDS {
                // (Between two patches.)
                let from = self.at[RINGS * ROUND + c * ROUND / CORDS];
                let to = belt[(from.x - self.shape.mid.x > 0.0) as usize];
                let slack = (1.62 - from.distance(to)).max(0.0) * 0.45;
                let line: Vec<Vec3> = (0..=8).map(|i| {
                    let t = i as f32 / 8.0;
                    let bow = 4.0 * t * (1.0 - t);
                    from.lerp(to, t) + Vec3::new(0.10 * slack * (t * 9.0).sin() * (c as f32 - 3.5), -0.3 * slack, 0.0) * bow
                }).collect();
                all.append(&Mesh::tube(&line, &|_| 0.0135 * ties, 5, &|_| hex(0xFFF3DC)));
            }
            cord(rig, &all, &place, cam);
        }
    }
    /// The cloth itself, outside and inside. It wears one patch of its quilt after the other, each three times from the middle to the hem.
    #[optimize(size)]
    #[inline(never)]
    fn sheet(&self) -> Mesh {
        // (Where the last patch meets the first one there are two corners in one place.)
        const ROW: usize = ROUND + 1;
        let first = self.hole() as usize;
        const N: u32 = ((RINGS + 1) * ROW) as u32;
        let mut m = Mesh::default();
        let quad = |m: &mut Mesh, q: [u32; 4]| [0, 1, 2, 0, 2, 3].iter().for_each(|i| m.idx.push(q[*i]));
        // Outside first: that tells which way it faces.
        for i in 0..N {
            let (j, k) = (i as usize / ROW, i as usize % ROW);
            m.pos.push(self.at[j * ROUND + k % ROUND]);
            m.uv.push(Vec2::new(k as f32 / ROUND as f32, 1.0 - (1.0 - (j % 6) as f32 / 3.0).abs()));
            if j < RINGS && j >= first && k < ROUND {
                let c = i + ROW as u32;
                quad(&mut m, [i, i + 1, c + 1, c]);
            }
        }
        m.refresh();
        for j in 0..=RINGS {
            let row = &mut m.nrm[j * ROW..][..ROW];
            let all: Vec3 = row.iter().sum();
            row[0] = (row[0] + row[ROUND]).normalize_or_zero();
            row[ROUND] = row[0];
            if j == 0 && first == 0 {
                row.fill(all.normalize_or(Vec3::Y));
            }
        }
        for i in 0..2 * N as usize {
            let inside = i >= N as usize;
            m.col.push(if inside { Vec3::new(0.78, 0.70, 0.66) } else { Vec3::ONE });
            if inside {
                let (p, n, t) = (m.pos[i - N as usize], m.nrm[i - N as usize], m.uv[i - N as usize]);
                m.pos.push(p - n * THICK);
                m.nrm.push(-n);
                m.uv.push(t);
            }
        }
        // Then inside, the hem, and the edge of the hole.
        for j in first..RINGS {
            for k in 0..ROUND {
                let a = (j * ROW + k) as u32;
                let c = a + ROW as u32;
                quad(&mut m, [a + N, c + N, c + 1 + N, a + 1 + N]);
                if j == RINGS - 1 {
                    quad(&mut m, [c + 1, c, c + N, c + 1 + N]);
                }
                if j == first && first > 0 {
                    quad(&mut m, [a, a + 1, a + 1 + N, a + N]);
                }
            }
        }
        m
    }
}

/// The bag itself, its flap, a pocket, and the knob that shuts it.
#[optimize(size)]
#[inline(never)]
fn parts(p: Vec3) -> [f32; 4] {
    const EGGS: [[f32; 5]; 4] = [[-0.01, 0.0, 0.20, 0.205, 0.135], [0.09, -0.03, 0.205, 0.135, 0.145], [-0.09, -0.10, 0.105, 0.075, 0.065], [0.0, -0.165, 0.032, 0.032, 0.032]];
    EGGS.map(|[y, z, a, b, c]| ellipsoid(p, Vec3::new(0.0, y, z), Vec3::new(a, b, c)))
}
/// A cord or a belt, with the line around it.
#[optimize(size)]
#[inline(never)]
pub fn cord(rig: &mut Rig, m: &Mesh, place: &Affine3A, cam: &Cam) {
    rig.add(m, place, Paint::SOFT, cam);
    Line::around(&[m]).draw(rig, place, Vec3::ONE, cam);
}

/// The bag, 0.4 high, its flap towards -z.
#[optimize(size)]
#[inline(never)]
pub fn bag(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static BAG: OnceCell<(Mesh, Line)> = const { OnceCell::new() });
    BAG.with(|b| {
        let (m, line) = b.get_or_init(|| {
            let m = Mesh::carve(&|p| {
                let [sack, flap, pocket, knob] = parts(p);
                smin(smin(sack.min(flap), pocket, 0.012), knob, 0.008)
            }, Vec3::ZERO, Vec3::ONE, 11, 0.08, &|p, _| {
                let [sack, flap, pocket, knob] = parts(p);
                hex(if knob < 0.008 { 0xFFD15C } else if pocket < 0.008 { 0xFFF3DC } else if flap < sack { 0xE8715F } else { 0x86B3E2 })
            });
            let line = Line::around(&[&m]);
            (m, line)
        });
        rig.add(m, place, Paint::SOFT, cam);
        line.draw(rig, place, Vec3::ONE, cam);
    });
}
