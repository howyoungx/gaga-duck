//! What the two chicks do. 叽叽 (0) stands on the left of the picture, 喳喳 (1) on the right. How they run, swing, bow,
//! cheer and sneeze they know themselves (props/chick/moves.rs); here is where they stand, and what only this game asks
//! of them. Nothing is kept here but their eyelids and beaks.
use super::stage::{arc, smooth};
use crate::props::chick::{Chick, Eyes};
use crate::util::{bump, lerp, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// Where they stand while they turn the rope: as near as the wings of a jumping duck allow.
pub const POST: f32 = 1.68;
/// Where they come from, and where they go: behind the duck there is room for two, and nobody sees them.
const NOOK: Vec3 = Vec3::new(0.22, 0.0, -1.05);

/// Which side of the stage it is on: -1 left, 1 right.
pub fn side(who: usize) -> f32 {
    if who == 0 { -1.0 } else { 1.0 }
}

/// The two of them, and what goes on by itself.
pub struct Lids {
    left: [f32; 2],
    /// Seconds since each last peeped.
    pub peep: [f32; 2],
}

impl Default for Lids {
    fn default() -> Self {
        Lids { left: [1.3, 2.1], peep: [9.0; 2] }
    }
}

impl Lids {
    pub fn step(&mut self, dt: f32, rng: &mut Rng) {
        for i in 0..2 {
            self.left[i] -= dt;
            self.peep[i] += dt;
            if self.left[i] < -0.15 {
                self.left[i] = rng.range(1.6, 5.0);
            }
        }
    }
    /// Wide awake: for a while it does not blink.
    pub fn wakes(&mut self, who: usize) {
        self.left[who] = self.left[who].max(1.2);
    }
    pub fn wear(&self, k: &mut Chick) {
        let who = k.who;
        k.blink = k.blink.max(bump(-self.left[who] / 0.15));
        k.beak = k.beak.max(bump(self.peep[who] / 0.15) * 0.95);
    }
}

/// Stands at `x`, turned a little to the duck.
#[inline(never)]
pub fn stands(who: usize, x: f32) -> Chick {
    Chick { at: Vec3::new(x, 0.0, 0.0), yaw: -side(who) * 0.45, ..Chick::new(who) }
}
/// On its way out from behind the duck, `u` 0 to 1: to the side first, and only past its wing to the front.
#[inline(never)]
pub fn way(who: usize, u: f32) -> Vec3 {
    Vec3::new(side(who) * lerp(NOOK.x, POST, u), 0.0, NOOK.z * smooth(0.95, 0.42, u))
}
/// Behind the duck: there it is not to be seen.
pub fn hides(k: &Chick) -> bool {
    k.at.z < NOOK.z + 0.01 && k.at.x.abs() < NOOK.x + 0.03
}
/// Turns the rope, which is at angle `a` now.
#[inline(never)]
pub fn turn(who: usize, a: f32) -> Chick {
    stands(who, side(who) * POST).swing(who, a)
}
/// Runs past `x`, that way (-1 left, 1 right), so many duck units a second.
#[inline(never)]
pub fn runs(who: usize, x: f32, way: f32, t: f32, speed: f32) -> Chick {
    Chick { yaw: way * 1.05, ..stands(who, x) }.run(t, speed)
}
/// Runs along that way (1 out, -1 back behind the duck).
#[inline(never)]
pub fn slips(who: usize, u: f32, out: f32, t: f32, speed: f32) -> Chick {
    Chick { at: way(who, u), ..runs(who, 0.0, side(who) * out, t, speed) }
}
/// Away, whatever it was doing, from `x` round to the back of the duck: `u` 0 to 1, slowly at first.
#[inline(never)]
pub fn hurries(who: usize, x: f32, u: f32, t: f32) -> Chick {
    let x = lerp(x, side(who) * NOOK.x, u * (0.35 + 0.65 * u));
    let far = ((x.abs() - NOOK.x) / (POST - NOOK.x)).clamp(0.0, 1.0);
    Chick { at: way(who, far).with_x(x), ..runs(who, 0.0, -x.signum(), t, 5.0) }
}
/// Puts its head out from behind the duck, `u` of that way: is the coast clear?
#[inline(never)]
pub fn peeps(who: usize, u: f32, k: f32) -> Chick {
    let mut c = Chick { at: way(who, u), yaw: side(who) * 0.25, ..stands(who, 0.0) };
    c.roll = -side(who) * 0.42 * k;
    c.head.z = side(who) * 0.20 * k;
    (c.wide, c.beak, c.look) = (0.6 * k, 0.5 * k, Vec2::new(-side(who) * 0.4, 0.2));
    c.wing = [0.5 * k; 2];
    c
}

/// Roars with laughter, one wing on its belly, the other pointing; `k` 0 to 1.
#[inline(never)]
pub fn laugh(who: usize, x: f32, t: f32, k: f32) -> Chick {
    let shake = (t * TAU * 5.5 + who as f32).sin();
    let mut c = stands(who, x);
    c.pitch = -0.14 * k;
    c.head += Vec3::new(0.24 + 0.07 * shake, 0.0, 0.10 * (t * TAU * 0.9 + who as f32).sin()) * k;
    c.squash = 1.0 + (0.055 * shake - 0.02) * k;
    c.beak = (0.65 + 0.25 * shake) * k;
    c.wing[1 - who] = 0.35;
    c.reach[1 - who] = 0.75 * k;
    c.wing[who] = lerp(0.3, 1.05 + 0.08 * shake, k);
    c.reach[who] = 0.25 * k;
    if k > 0.4 {
        c.eyes = Eyes::Laughing;
    }
    c
}

/// Aghast; `k` 0 to 1.
#[inline(never)]
pub fn aghast(who: usize, x: f32, k: f32) -> Chick {
    let mut c = stands(who, x);
    c.wide = k;
    c.beak = 0.75 * k;
    c.wing = [0.3 + 0.75 * k; 2];
    c.squash = 1.0 + 0.08 * k;
    c.pitch = -0.10 * k;
    c.head.x += 0.12 * k;
    c.look = Vec2::new(-side(who) * 0.6, 0.0);
    c
}

/// Falls head over heels; `u` 0 to 1, that way (-1 left, 1 right).
#[inline(never)]
pub fn tumble(who: usize, at: Vec3, way: f32, u: f32, t: f32) -> Chick {
    let flap = 0.5 * (t * TAU * 8.0).sin();
    Chick { at, air: 1.0, yaw: 0.0, roll: -way * TAU * u, wing: [1.3 + flap, 1.3 - flap], squash: 1.12, look: Vec2::ZERO, ..aghast(who, 0.0, 1.0) }
}

/// Has come down on its behind, `t` seconds ago, and sees stars.
#[inline(never)]
pub fn dazed(who: usize, at: Vec3, t: f32) -> Chick {
    let mut c = Chick { at, pitch: -0.26, reach: [-0.3; 2], ..stands(who, 0.0) }.dizzy(t);
    c.squash = 0.88 * (1.0 - 0.45 * (-t * 13.0).exp()) + 0.12 * super::stage::ring(t, 4.0, 5.0);
    c.look = Vec2::ZERO;
    c
}

/// Says it as the duck does, chest out: `k` 0 to 1.
pub fn quacks(c: &mut Chick, k: f32) {
    c.pitch -= 0.20 * k;
    c.head.x += 0.30 * k;
    c.squash *= 1.0 + 0.10 * k;
    c.beak = c.beak.max(k);
    c.wing[1 - c.who] = c.wing[1 - c.who].max(1.25 * k);
}

/// Hops for a moment, `u` 0 to 1.
#[inline(never)]
pub fn hops(k: &mut Chick, high: f32, u: f32) {
    k.at.y += high * arc(u);
    k.stride = k.stride.max(0.4 * arc(u));
}
