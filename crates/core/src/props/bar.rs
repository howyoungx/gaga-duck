//! What it calls its barbell: a wooden stick with something to eat on both ends. The collars that keep plates on a real one are there,
//! and what hangs there stands upright and large, as plates do: that is why nobody takes it for a skewer.
//!
//! The stick bends, so its skin is laid anew for every picture. All else is made once.
use crate::canvas::Canvas;
use crate::fx::shade;
use crate::mesh::Mesh;
use crate::props::food::Food;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig, TILT};
use crate::util::lerp;
use glam::{Affine3A, EulerRot, Quat, Vec2, Vec3};

/// From its middle to each of its ends.
pub const LONG: f32 = 0.92;
/// Half as thick as it is.
pub const THICK: f32 = 0.034;
const WOOD: u32 = 0xC99B62;
const COLLAR: u32 = 0xB27F48;
/// From the middle to an end: how far, how thick, and does it belong to the collar?
const SHAPE: [(f32, f32, bool); 9] = [
    (0.0, THICK, false), (0.24, THICK, false), (0.47, THICK, false), (0.690, THICK, false),
    (0.692, 0.074, true), (0.712, 0.088, true), (0.750, 0.088, true), (0.770, 0.070, true),
    (0.772, 0.044, false),
];
/// And its round end.
const TIP: [(f32, f32, bool); 2] = [(0.895, 0.044, false), (LONG, 0.030, false)];

/// How it lies, wherever that is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// Its middle, on the stage.
    pub at: Vec3,
    /// Turned in the picture: more than 0, and its right end is the higher one. And seen from above: more than 0, and its right end
    /// comes to us. (Radians.)
    pub roll: f32,
    pub yaw: f32,
    /// So far its ends hang below its middle, and so far behind it they are.
    pub bend: f32,
    pub bow: f32,
    /// 1 as it is; 0 there is none.
    pub size: f32,
}

impl Bar {
    pub const fn new(at: Vec3, roll: f32, yaw: f32, bow: f32) -> Bar {
        Bar { at, roll, yaw, bend: 0.0, bow, size: 1.0 }
    }
    pub fn mix(&self, o: &Bar, t: f32) -> Bar {
        let f = |a: f32, b: f32| lerp(a, b, t);
        Bar { at: self.at.lerp(o.at, t), roll: f(self.roll, o.roll), yaw: f(self.yaw, o.yaw), bend: f(self.bend, o.bend), bow: f(self.bow, o.bow), size: f(self.size, o.size) }
    }
    /// A spot on it: -1 is its left end, 1 its right one.
    pub fn spot(&self, s: f32) -> Vec3 {
        let ((sin, cos), (deep, wide)) = (self.roll.sin_cos(), self.yaw.sin_cos());
        let (x, off) = (s * LONG, s * s);
        // (It bends in its own axes: standing on one end it does not hang down.)
        let bent = Vec3::new(sin, -cos, 0.0) * (self.bend * off);
        self.at + (Vec3::new(x * cos * wide, x * sin, x * cos * deep) + bent - Vec3::Z * (self.bow * off)) * self.size
    }
    /// How far a press at this place of the stage is from it.
    pub fn far(&self, p: Vec2) -> f32 {
        let q = |s: f32| seen(self.spot(s));
        (0..8).map(|k| {
            let (a, b) = (q(k as f32 / 4.0 - 1.0), q(k as f32 / 4.0 - 0.75));
            let t = ((p - a).dot(b - a) / (b - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            p.distance(a.lerp(b, t))
        }).fold(f32::MAX, f32::min)
    }

    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.size < 0.05 {
            return;
        }
        let ends = |k: f32| SHAPE.iter().chain(&TIP).map(move |q| (q.0 * k, q.1, q.2));
        let all: Vec<_> = ends(-1.0).rev().chain(ends(1.0).skip(1)).collect();
        let line: Vec<Vec3> = all.iter().map(|q| self.spot(q.0 / LONG)).collect();
        let ring = |t: f32| all[(t * (all.len() - 1) as f32).round() as usize];
        // Never thinner than three pixels: it has to be seen on any desktop.
        let thick = |t: f32| (ring(t).1 * self.size).max(1.5 / cam.unit);
        let (wood, collar) = (hex(WOOD), hex(COLLAR));
        let m = Mesh::tube(&line, &thick, 8, &|t| if ring(t).2 { collar } else { wood });
        rig.add(&m, &Affine3A::IDENTITY, Paint::SATIN, cam);
        Line::around(&[&m]).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
    }
}

/// Where a spot of the stage is seen, as a press there tells it (`Act::wants`): what stands before the duck is seen a little lower.
pub fn seen(p: Vec3) -> Vec2 {
    let cam = Cam::new(0.0, 0.0, 100.0, TILT);
    cam.stage(cam.at(p))
}

/// What hangs on it, from day to day: always something larger.
const PLATES: [Plate; 5] = [
    Plate { kind: 0, size: 1.45, turn: [0.0, 0.0, 0.0], fore: 0.03, low: 0.25, sinks: 0.0 },
    Plate { kind: 2, size: 1.40, turn: [0.0, 0.0, 1.45], fore: 0.05, low: 0.25, sinks: 0.0 },
    Plate { kind: 3, size: 1.55, turn: [0.0, 0.0, 0.0], fore: 0.10, low: 0.25, sinks: 0.17 },
    Plate { kind: 4, size: 1.45, turn: [0.0, 0.0, 0.0], fore: 0.06, low: 0.22, sinks: 0.17 },
    Plate { kind: 4, size: 1.85, turn: [0.0, 0.0, 0.0], fore: 0.08, low: 0.28, sinks: 0.20 },
];
/// So many bites it takes to eat one of them.
pub const BITES: usize = 4;

#[derive(Clone, Copy)]
pub struct Plate {
    pub kind: usize,
    pub size: f32,
    /// How it is stuck on (y, x, z), and so far before the end of the stick.
    turn: [f32; 3],
    fore: f32,
    /// How high the stick lies when they stand on the ground.
    pub low: f32,
    /// What is left of it before the last bite is that far below its middle: so far it is pushed up, or it would not hang on the stick.
    sinks: f32,
}

impl Plate {
    /// `step`: on how many days they have done it before.
    pub fn of(step: u32) -> Plate {
        PLATES[(step as usize).min(PLATES.len() - 1)]
    }
    fn food(&self) -> Food {
        Food::new(self.kind)
    }
    pub fn crumb(&self) -> u32 {
        self.food().crumb()
    }
    /// How it hangs on that end (-1 the left one, 1 the right one). `sways`: to the right (radians).
    fn place(&self, bar: &Bar, end: f32, bites: usize, sways: f32) -> Affine3A {
        let [y, x, z] = self.turn;
        let hangs = Quat::from_rotation_z(bar.roll - sways);
        // The right one is the left one in a mirror.
        let turn = hangs * Quat::from_euler(EulerRot::YXZ, y * end, x, z * end);
        let up = hangs * Vec3::Y * (self.sinks * bites as f32 / (BITES - 1) as f32);
        Affine3A::from_scale_rotation_translation(Vec3::splat(self.size * bar.size), turn, bar.spot(end * 1.03) + (up + Vec3::Z * self.fore) * bar.size)
    }
    /// By itself, wherever that is, leaning to the left of the picture. (`end`: the one that hangs there else.)
    pub fn put(&self, rig: &mut Rig, cam: &Cam, at: Vec3, size: f32, lean: f32, end: f32) {
        let b = Bar { size, ..Bar::new(at - Vec3::new(end * 1.03 * LONG * size, 0.0, self.fore * size), 0.0, 0.0, 0.0) };
        self.draw(rig, cam, &b, end, 0, -lean);
    }
    /// `bites` of it are eaten.
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, bar: &Bar, end: f32, bites: usize, sways: f32) {
        if bites < BITES && bar.size > 0.05 {
            let f = self.food();
            f.draw(rig, &self.place(bar, end, bites, sways), if bites == 0 { 0.0 } else { f.after(f.bites() * bites / BITES) }, cam);
        }
    }
}

/// The soft shade of it on the ground: the closer it is, the darker.
pub fn shadow(c: &mut Canvas, body: &Canvas, cam: &Cam, bar: &Bar, bites: [usize; 2]) {
    for (k, end) in [1.0f32, -1.0].into_iter().enumerate() {
        let (p, full) = (bar.spot(end), bites[k] < BITES);
        let near = (-2.4 * (p.y - 0.10).max(0.0)).exp() * bar.size;
        shade(c, body, cam.at(Vec3::new(p.x, 0.0, p.z)), Vec2::new(if full { 0.26 } else { 0.10 }, 0.055) * cam.unit, 0.26 * near);
    }
    let near = (-3.5 * bar.at.y.max(0.0)).exp() * bar.size;
    shade(c, body, cam.at(Vec3::new(bar.at.x, 0.0, bar.at.z)), Vec2::new(0.80 * bar.roll.cos().abs().max(0.2), 0.035) * cam.unit, 0.20 * near);
}

/// One pea: the heaviest thing there is. (Its middle; half as wide as it is: `PEA`.)
pub const PEA: f32 = 0.075;
pub fn pea(rig: &mut Rig, cam: &Cam, at: Vec3, size: f32, turn: f32) {
    thread_local!(static MADE: (Mesh, Line) = {
        // A dimple where it was grown on.
        let f = |p: Vec3| p.length() - PEA + 0.012 * (-(p - Vec3::new(0.02, PEA, 0.03)).length_squared() / 0.0006).exp();
        let m = Mesh::carve(&f, Vec3::ZERO, Vec3::ONE, 6, 0.02, &|_, _| hex(0x8FD14F));
        let line = Line::around(&[&m]);
        (m, line)
    });
    if size > 0.02 {
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(turn), at);
        MADE.with(|(m, line)| {
            rig.add(m, &place, Paint::GLOSSY, cam);
            line.draw(rig, &place, Vec3::ONE, cam);
        });
    }
}

/// The little blanket it covers it with: over its middle, down on both sides.
pub fn blanket(rig: &mut Rig, cam: &Cam, at: Vec3, size: f32) {
    thread_local!(static MADE: (Mesh, Line) = {
        let f = |p: Vec3| {
            // A flat, rounded slab that lies over something round, and waves a little along its hem.
            let p = p + Vec3::Y * (1.3 * p.z * p.z + 0.016 * (p.x * 21.0).sin() * (p.z.abs() * 9.0).min(1.0));
            let q = p.abs() - Vec3::new(0.36, 0.035, 0.15);
            q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - 0.035
        };
        let stripe = |p: Vec3| ((p.x.abs() - 0.29).abs() < 0.035) as u8 as f32;
        let m = Mesh::carve(&f, Vec3::ZERO, Vec3::new(1.0, 0.35, 0.55), 12, 0.05, &|p, _| hex(0x9CC7A8).lerp(hex(0xFBF1DA), stripe(p)));
        let line = Line::around(&[&m]);
        (m, line)
    });
    if size > 0.02 {
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, at);
        MADE.with(|(m, line)| {
            rig.add(m, &place, Paint::SOFT, cam);
            line.draw(rig, &place, Vec3::ONE, cam);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_spots_are_where_they_should_be() {
        let b = Bar { bend: 0.06, ..Bar::new(Vec3::new(0.1, 0.8, 0.7), 0.2, 0.0, 0.05) };
        assert!(b.spot(0.0).distance(b.at) < 1e-6);
        assert!(b.spot(1.0).y > b.spot(-1.0).y && b.spot(1.0).z < b.at.z);
        assert!(b.far(seen(b.spot(0.4))) < 0.01 && b.far(seen(b.at) + Vec2::Y * 0.3) > 0.25);
        let n = Bar { size: 0.0, ..b };
        assert!(n.spot(1.0).distance(n.at) < 1e-6);
    }
}
