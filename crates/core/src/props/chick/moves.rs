//! Small things they do, ready to use: `Chick { at, ..Chick::new(0) }.bow(t)` is the first one, `t` seconds into its bow.
//! What it has been told before (where it stands, where it faces) stays. Moves with a length begin and end as it was;
//! the others go on until you stop them - `mix` leads out of them.
use super::{Chick, Eyes};
use crate::util::{back_out, bump, hold, part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How long the moves are, in seconds.
pub const HOP: f32 = 0.95;
pub const BOW: f32 = 1.5;
pub const SNEEZE: f32 = 2.0;
/// The moment in a sneeze when it bursts out: begin so much earlier.
pub const ACHOO: f32 = 0.85;
/// The moment in a peck when the beak has it, and the length of it all.
pub const PECK: f32 = 0.34;
pub const PECKED: f32 = 1.5;
/// One round of `step` (TAU) at full `stride` carries it so far.
pub const PACE: f32 = 0.36;

/// Rings out after a blow: nearly 1 at once, then swinging to and fro around 0.
fn wobble(t: f32, hz: f32) -> f32 {
    if t < 0.0 { 0.0 } else { smooth(0.0, 0.045, t) * (-t * 7.0).exp() * (t * hz * TAU).cos() }
}

impl Chick {
    /// Between two moments: 0 is this one, 1 the other. Turning goes the short way round.
    pub fn mix(&self, o: &Chick, k: f32) -> Chick {
        let f = |a: f32, b: f32| a + (b - a) * k;
        let two = |a: [f32; 2], b: [f32; 2]| [f(a[0], b[0]), f(a[1], b[1])];
        Chick {
            who: self.who,
            at: self.at.lerp(o.at, k),
            yaw: self.yaw + ((o.yaw - self.yaw + PI).rem_euclid(TAU) - PI) * k,
            roll: f(self.roll, o.roll),
            pitch: f(self.pitch, o.pitch),
            squash: f(self.squash, o.squash),
            wing: two(self.wing, o.wing),
            reach: two(self.reach, o.reach),
            beak: f(self.beak, o.beak),
            blink: f(self.blink, o.blink),
            wide: f(self.wide, o.wide),
            look: self.look.lerp(o.look, k),
            step: f(self.step, o.step),
            stride: f(self.stride, o.stride),
            head: self.head.lerp(o.head, k),
            eyes: if k < 0.5 { self.eyes } else { o.eyes },
            flap: self.flap.lerp(o.flap, k),
            air: f(self.air, o.air),
        }
    }

    /// One hop on the spot, for joy or out of fright.
    pub fn hop(mut self, t: f32) -> Chick {
        let u = part(0.12, 0.46, t);
        let down = t - 0.46;
        let end = smooth(HOP, HOP - 0.25, t);
        self.at.y += 4.0 * u * (1.0 - u) * 0.26;
        self.squash *= 1.0 - 0.20 * bump(part(0.0, 0.17, t)) + 0.16 * bump(u * 1.6) + 0.07 * bump(part(0.7, 1.0, u)) - 0.26 * wobble(down, 3.2) * end;
        for i in 0..2 {
            let late = 0.03 * i as f32;
            self.wing[i] += 1.25 * bump(part(0.10 + late, 0.62 + late, t)) - 0.12 * bump(part(0.0, 0.14, t));
        }
        // The feet hang, then reach for the ground.
        self.stride = self.stride.max(0.5 * bump(u));
        self.step += u * 2.2;
        self.head.x += 0.16 * bump(part(0.05, 0.45, t)) - 0.14 * wobble(down - 0.03, 3.0) * end;
        self.flap.y += 1.3 * bump(part(0.30, 0.75, t));
        self
    }

    /// Thanks, politely. The second one overdoes it.
    pub fn bow(mut self, t: f32) -> Chick {
        let (deep, nod) = if self.who == 0 { (0.34, 0.26) } else { (0.52, 0.36) };
        let rise = bump(part(0.0, 0.34, t));
        let k = back_out(part(0.18, 0.46, t)) * smooth(1.18, 0.88, t) - 0.10 * bump(part(1.10, 1.45, t));
        self.squash *= 1.0 + 0.05 * rise;
        self.pitch += deep * k;
        self.head.x += 0.18 * rise - nod * k;
        self.head.z *= 1.0 - k.clamp(0.0, 1.0);
        self.blink = self.blink.max(hold(t - 0.22, 0.86, 0.10, 0.14));
        if self.who == 0 {
            // One wing on its belly, one behind.
            self.wing[0] += 0.42 * k;
            self.reach[0] += 0.85 * k;
            self.wing[1] += 0.30 * k;
            self.reach[1] -= 0.55 * k;
        } else {
            for i in 0..2 {
                self.wing[i] += 0.9 * k;
                self.reach[i] -= 0.75 * k;
            }
        }
        self
    }

    /// Aah... aah... CHOO! The burst comes at `ACHOO`.
    pub fn sneeze(mut self, t: f32) -> Chick {
        // Three gasps, each higher than the last.
        let gasp = 0.30 * back_out(part(0.02, 0.20, t)) + 0.28 * back_out(part(0.30, 0.46, t)) + 0.42 * back_out(part(0.56, 0.80, t));
        let after = t - ACHOO;
        let out = smooth(0.0, 0.06, after);
        let air = gasp * (1.0 - out);
        let blow = out * smooth(0.42, 0.10, after);
        let shiver = (t * 95.0).sin() * 0.03 * smooth(0.55, 0.84, t) * (1.0 - out);
        let end = smooth(SNEEZE, SNEEZE - 0.3, t);
        let ring = wobble(after - 0.05, 3.0) * end;
        self.squash *= 1.0 + 0.15 * air - 0.17 * blow - 0.10 * ring;
        self.pitch += -0.14 * air + 0.30 * blow - 0.10 * ring;
        self.head.x += 0.42 * air - 0.24 * blow + 0.10 * ring;
        self.head.z = self.head.z * (1.0 - blow) + shiver;
        self.at.y += 0.075 * bump(part(0.0, 0.20, after));
        self.beak = self.beak.max(0.20 * smooth(0.0, 0.2, t) * (1.0 - out) + 0.45 * air).max(blow);
        for i in 0..2 {
            self.wing[i] += 0.55 * air + 1.0 * blow - 0.12 * ring;
            self.reach[i] += 0.25 * air - 0.95 * blow;
        }
        self.flap.y += 1.5 * bump(part(0.0, 0.45, after)) - 0.2 * air;
        // Lids come down with every gasp; afterwards it does not know what hit it.
        let dazed = smooth(0.30, 0.42, after) * end;
        self.blink = self.blink.max(0.45 * air).max(bump(part(0.62, 0.78, after)));
        self.wide = self.wide.max(0.9 * dazed * smooth(0.85, 0.60, after));
        if (-0.27..0.30).contains(&after) {
            self.eyes = Eyes::Squeezed;
        }
        self.head.y += (after * 21.0).sin() * 0.16 * hold(after - 0.62, 0.36, 0.08, 0.14);
        self
    }

    /// Hurrah! Hops on the spot, wings in the air, as long as it lasts.
    pub fn cheer(mut self, t: f32) -> Chick {
        // The first jumps to a beat; the second jumps higher, and never on it.
        let (len, high, off) = if self.who == 0 { (0.52, 0.17, 0.0) } else { (0.60, 0.24, 0.35) };
        let k = smooth(0.0, 0.20, t);
        let n = t / len + off;
        let beat = n.fract();
        let air = part(0.16, 0.84, beat);
        self.at.y += k * 4.0 * air * (1.0 - air) * high;
        self.squash *= 1.0 + k * (0.10 * bump(part(0.12, 0.55, beat)) - 0.20 * (bump(part(-0.16, 0.16, beat)) + bump(part(0.84, 1.16, beat))));
        let turn = (n * PI).sin();
        self.yaw += k * 0.24 * turn;
        self.roll += k * 0.10 * turn;
        self.head.z -= k * 0.12 * turn;
        for i in 0..2 {
            let wave = (n * TAU + i as f32 * 0.6).sin();
            self.wing[i] += k * (1.72 + 0.26 * wave - self.wing[i]);
            self.reach[i] += k * 0.12 * turn;
        }
        self.beak = self.beak.max(k * (0.45 + 0.55 * bump(part(0.1, 0.8, beat))));
        self.stride = self.stride.max(0.45 * k * bump(air));
        self.step = n * PI;
        self.flap = Vec2::new(0.3 * turn, 0.9 * bump(part(0.45, 1.0, beat))) * k;
        if t > 0.10 {
            self.eyes = Eyes::Laughing;
        }
        self
    }

    /// Runs on its short legs, `speed` duck units a second. You move `at`, and turn it (`yaw`) to where it runs.
    pub fn run(mut self, t: f32, speed: f32) -> Chick {
        let v = speed.abs();
        let k = smooth(0.0, 0.6, v);
        // Legs can only go so fast: from there on the steps are longer.
        let turns = (v / (PACE * 0.8)).min(6.5);
        self.step += t * turns * TAU;
        self.stride = k * (0.8 + 0.35 * smooth(1.4, 3.5, v));
        let beat = self.step * 2.0;
        self.pitch += k * 0.12 + 0.16 * smooth(0.8, 3.0, v);
        self.squash *= 1.0 + 0.045 * k * beat.cos();
        self.head.x += 0.10 * k + 0.12 * smooth(0.8, 3.0, v) + 0.05 * k * (beat - 0.9).cos();
        for i in 0..2 {
            // Wings back, and beating a little: every bit helps.
            self.wing[i] += k * (0.62 + 0.16 * (beat + i as f32 * 0.5).sin());
            self.reach[i] -= k * 0.42;
        }
        self.beak = self.beak.max(0.22 * k);
        let side = if self.who == 0 { 1.0 } else { -1.0 };
        self.flap += Vec2::new(side * 0.8, -0.6) * 0.9 * smooth(0.6, 3.5, v);
        self
    }

    /// Sees stars, and can hardly stand, as long as it lasts.
    pub fn dizzy(mut self, t: f32) -> Chick {
        let k = smooth(0.0, 0.25, t);
        let a = t * 3.4;
        self.eyes = Eyes::Dizzy(t * 6.0);
        self.roll += 0.17 * k * a.sin();
        self.pitch += 0.13 * k * a.cos();
        // The heavy head comes after.
        self.head.z += k * 0.26 * (a - 0.9).sin() - self.head.z * k;
        self.head.x += k * 0.20 * (a - 0.9).cos() - 0.05 * k;
        self.beak = self.beak.max(k * (0.22 + 0.10 * (t * 5.0).sin()));
        self.wing[0] += k * (0.45 + 0.28 * (a + 0.6).sin());
        self.wing[1] += k * (0.45 - 0.28 * (a + 0.2).sin());
        // Now and then a foot has to help.
        self.step += a * 1.5;
        self.stride = self.stride.max(0.38 * k * smooth(-0.2, 0.7, (a * 0.5).sin()));
        self
    }

    /// Turns the rope with one wing (see `tip`). `angle`: where the rope is, 0 under the duck's feet, PI above its head;
    /// the wing is ahead of it, as if it really pulled.
    pub fn swing(mut self, wing: usize, angle: f32) -> Chick {
        let (sin, cos) = (angle + 0.45).sin_cos();
        let other = 1 - wing;
        let side = if wing == 0 { 1.0 } else { -1.0 };
        self.wing[wing] = 1.02 - 0.52 * cos;
        self.reach[wing] = -0.50 * sin;
        self.wing[other] += 0.34 + 0.14 * cos;
        self.reach[other] += 0.20 * sin;
        // It throws its whole weight in, away from the rope.
        self.roll += side * (0.085 - 0.055 * cos);
        self.pitch -= 0.060 * sin;
        self.squash *= 1.0 - 0.050 * (angle + 0.15).cos();
        self.head += Vec3::new(-0.06 * cos, side * 0.10, -side * 0.05);
        // Its eyes stay on the rope.
        self.look = Vec2::new(side * 0.55, 0.10 - 0.60 * angle.cos());
        self.flap.x -= side * 0.10 * sin;
        self
    }

    /// Bends down for something on the ground in front of it, picks it up (at `PECK`), and munches with its head up.
    /// Where the beak is meanwhile: `mouth`.
    pub fn peck(mut self, t: f32) -> Chick {
        let k = back_out(part(0.10, PECK - 0.02, t)) * smooth(PECK + 0.30, PECK + 0.08, t);
        let up = smooth(PECK + 0.10, PECK + 0.32, t) * smooth(PECKED, PECKED - 0.25, t);
        let munch = (((t - PECK - 0.28) * TAU * 4.2).sin() * 0.5 + 0.5) * hold(t - PECK - 0.28, 0.75, 0.05, 0.05);
        self.squash *= 1.0 + 0.05 * bump(part(0.0, 0.16, t)) - 0.27 * k + 0.05 * munch;
        self.pitch += 0.44 * k;
        self.head.x += 0.16 * bump(part(0.0, 0.2, t)) - 0.34 * k + 0.12 * up;
        self.beak = self.beak.max(0.8 * bump(part(0.12, PECK + 0.02, t))).max(0.55 * munch);
        for i in 0..2 {
            self.wing[i] += 0.55 * k + 0.10 * munch;
            self.reach[i] -= 0.75 * k;
        }
        if up > 0.5 {
            self.eyes = Eyes::Laughing;
        }
        self
    }
}
