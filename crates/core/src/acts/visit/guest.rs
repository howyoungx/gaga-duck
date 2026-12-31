//! How a guest walks, stands and speaks.
use crate::acts::keys::osc;
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::props::crate_box::Peep;
use crate::props::parcel::Carton;
use crate::rig::Rig;
use crate::util::{self, hold, lerp};
use glam::{vec2, vec3, Vec3};
use std::f32::consts::{PI, TAU};

// (One copy of each, made small.)
#[inline(never)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
pub fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
/// This face, `k` of the way; it looks there: right and up.
#[inline(never)]
pub fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

/// The two of them as a scene has them: the host at the left, its guest on its right. (`Visit` turns that round where there is more room on
/// the other side.)
#[derive(Clone, Copy)]
pub struct Duo {
    pub h: Pose,
    pub g: Pose,
    /// So far the guest is off its place, to the right and to us; and how large it is there.
    pub gx: f32,
    pub gz: f32,
    pub there: f32,
    /// Before all that stands with the host, and not behind it.
    pub front: bool,
    /// What only a box can do.
    pub b: Carton,
}

impl Duo {
    pub fn new() -> Self {
        let mut d = Duo { h: Pose::default(), g: Pose::default(), gx: 0.0, gz: -0.12, there: 1.0, front: false, b: Carton::default() };
        (d.h.yaw, d.g.yaw) = (0.50, -0.50);
        (d.h.curious, d.g.curious) = (0.0, 0.0);
        (d.h.face.look, d.g.face.look) = ([0.4, 0.0], [-0.4, 0.0]);
        d
    }
    /// The same one step later or earlier.
    pub fn mix(&self, o: &Duo, k: f32) -> Duo {
        let f = |a: f32, b: f32| lerp(a, b, k);
        let (a, b) = (&self.b, &o.b);
        let b = Carton { flaps: [0, 1].map(|i| f(a.flaps[i], b.flaps[i])), head: f(a.head, b.head), inner: f(a.inner, b.inner), least: f(a.least, b.least), ..*b };
        Duo { h: self.h.mix(&o.h, k), g: self.g.mix(&o.g, k), gx: f(self.gx, o.gx), gz: f(self.gz, o.gz), there: f(self.there, o.there), front: o.front, b }
    }
}

/// Seen in a mirror.
#[optimize(size)]
pub fn flipped(p: &Pose) -> Pose {
    let mut o = *p;
    let x = |v: Vec3| vec3(-v.x, v.y, v.z);
    // (Heads and trunks: nod, turn, lean.)
    let turn = |v: Vec3| vec3(v.x, -v.y, -v.z);
    (o.at.x, o.yaw, o.roll, o.tail.x) = (-p.at.x, -p.yaw, -p.roll, -p.tail.x);
    (o.hips, o.crane, o.lean, o.head) = (x(p.hips), x(p.crane), turn(p.lean), turn(p.head));
    o.wing.swap(0, 1);
    o.foot.swap(0, 1);
    o.planted.swap(0, 1);
    o.foot.iter_mut().for_each(|f| f.at = x(f.at));
    Mien { face: p.face, beak: p.beak, cheek: p.cheek }.flip().put(&mut o);
    o
}

/// A box does what a duck would do, as far as it can.
#[optimize(size)]
pub fn boxed(p: &Pose, b: &Carton, t: f32) -> Carton {
    let shut = |e: crate::face::Eye| if e.style == crate::face::Style::Plain { e.open().clamp(0.0, 1.0) } else { 0.12 };
    let wink = 1.0 - hold(t.rem_euclid(3.1) - 2.9, 0.16, 0.05, 0.05);
    let eye = |i: usize| Peep { there: 1.0, open: shut(p.face.eye[i]) * wink, look: vec2(p.face.look[0], p.face.look[1]) };
    Carton {
        yaw: p.yaw * 0.55,
        roll: p.roll + p.lean.z + 0.35 * p.head.z,
        pitch: 0.55 * p.lean.x - 0.25 * p.head.x,
        squash: p.squash,
        feet: p.foot.map(|f| vec3(f.at.x, f.at.y, f.at.z * 0.8)),
        eyes: [0, 1].map(eye),
        ..*b
    }
}

/// It waddles, and has come so far (units of its own); `k`: how much of that is to be seen.
#[optimize(size)]
pub fn waddles(p: &mut Pose, far: f32, k: f32) {
    const STEP: f32 = 0.62;
    let turn = far / STEP;
    for (i, f) in p.foot.iter_mut().enumerate() {
        let u = (turn + 0.5 * i as f32).rem_euclid(1.0);
        let at = if u < 0.5 { vec3(0.0, 0.0, 0.14 * (1.0 - 4.0 * u)) } else { vec3(0.0, 0.10 * (PI * (2.0 * u - 1.0)).sin(), 0.14 * (4.0 * u - 3.0)) };
        f.at += Rig::just(at) * k;
    }
    let roll = (turn * TAU).sin();
    p.lean.z += 0.13 * roll * k;
    p.head.z -= 0.06 * roll * k;
    p.at.y += 0.035 * (2.0 * turn * TAU).sin().abs() * k;
    p.tail.x += 0.5 * roll * k;
    p.wing.iter_mut().for_each(|w| w.raise += (0.16 + 0.08 * roll) * k);
}
/// Down on its bottom, its feet before it.
#[optimize(size)]
pub fn sits(p: &mut Pose, k: f32) {
    p.hips.y -= 0.11 * k;
    p.squash *= 1.0 - 0.06 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.08 * m, 0.02, 0.42) * k;
        f.pitch += 1.05 * k;
        f.yaw += 0.30 * k;
    }
}
/// It has just begun to speak.
pub fn talks(p: &mut Pose, t: f32) {
    let k = hold(t, 0.55, 0.04, 0.10);
    p.beak = p.beak.max(k * (0.24 + 0.22 * osc(t, 5.0)));
    p.head.x += 0.05 * k * osc(t, 5.0);
}
/// It looks at the sky, and has nothing to do with all this.
pub fn whistles(p: &mut Pose, t: f32, way: f32, k: f32) {
    face(p, &mien::SURPRISED, 0.55 * way, 1.0, k);
    p.beak = lerp(p.beak, 0.22, k);
    p.face.purse = lerp(p.face.purse, 1.0, k);
    p.head += vec3(0.24, 0.22 * way, 0.07 * osc(t, 1.1) * way) * k;
}
