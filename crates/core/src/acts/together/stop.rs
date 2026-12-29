//! The small cross that ends what they do together: a round piece of wood. It is there when the pointer comes near, and always where
//! people use their fingers, which nobody sees coming.
use crate::acts::Ctx;
use crate::canvas::{capsule, circle, ink, Canvas, SHADE};
use crate::pet::Means;
use crate::rig::Cam;
use crate::util::glide;
use glam::Vec2;

/// How large it is, and how far beside it a press still counts (duck units, and pixels at 100%).
const HALF: f32 = 0.145;
const NEAR: f32 = 0.27;
const PIXELS: f32 = 22.0;
/// Seconds until it shows at first: the first thing people see is not how to end it.
const WAITS: f32 = 1.0;

const WOOD: u32 = 0xFFF1D8;
const BARK: u32 = 0x8A5A30;

#[derive(Default)]
pub struct Stop {
    at: Option<Vec2>,
    t: f32,
    shown: f32,
    /// A press counts so far away (duck units).
    near: f32,
    /// There is room for it: nothing else is in that place just now.
    open: bool,
}

impl Stop {
    /// It stands there, and shows when the pointer is not further away than `near` (duck units): `INFINITY` is for everybody, also where
    /// there is no pointer at all, and 0 for nobody.
    pub fn step(&mut self, c: &Ctx, at: Vec2, near: f32) {
        self.t += c.dt;
        // It does not jump: it goes where it is, and only then it comes up in its new place.
        let moves = self.shown > 0.02 && self.at.is_some_and(|q| q.distance(at) > 2.0 * HALF);
        if !moves {
            self.at = Some(at);
        }
        self.near = NEAR.max(PIXELS * c.area.scale / c.unit);
        self.open = near > 0.0;
        let hand = c.hand.pointer.map(|p| (p - c.spot) / c.unit).map(|p| Vec2::new(p.x, -p.y));
        let seen = self.open && !moves && (near.is_infinite() || c.means == Means::Touch || hand.is_some_and(|p| p.distance(at) < near));
        glide(&mut self.shown, if seen && self.t > WAITS { 1.0 } else { 0.0 }, 0.06, c.dt);
    }
    /// Where it is, if it can be pressed.
    pub fn place(&self) -> Option<Vec2> {
        self.at.filter(|_| self.t > WAITS)
    }
    /// That press is for it. (It need not have come up by then: the Esc key presses it from wherever the pointer is.)
    pub fn hit(&self, at: Vec2) -> bool {
        self.open && self.place().is_some_and(|q| q.distance(at) < self.near)
    }
    /// What it ends is over, or has been cut short: then it goes too, and not from one picture to the next. True: it still shows.
    pub fn packs(&mut self, dt: f32) -> bool {
        glide(&mut self.shown, 0.0, 0.05, dt);
        self.shown > 0.02
    }
    pub fn draw(&self, c: &mut Canvas, cam: &Cam) {
        let Some(at) = self.at.filter(|_| self.shown > 0.02) else { return };
        let (u, a) = (cam.unit, self.shown);
        let mid = Vec2::new(cam.x + at.x * u, cam.y - at.y * u);
        let r = HALF * u * (0.7 + 0.3 * a);
        c.wash(mid + Vec2::Y * 0.02 * u, r * 1.5, |p| (SHADE, 0.22 * a * (1.0 - (p.length() - 0.9 * r).max(0.0) / (0.6 * r)).clamp(0.0, 1.0)));
        c.shape(mid, r + 2.0, ink(BARK, a), |p| circle(p, r));
        c.shape(mid, r + 2.0, ink(WOOD, a), |p| circle(p, r - 0.016 * u));
        let d = 0.36 * r;
        for m in [-1.0, 1.0] {
            c.shape(mid, r, ink(BARK, a), |p| capsule(p, Vec2::new(-d, -d * m), Vec2::new(d, d * m), 0.024 * u));
        }
    }
}
