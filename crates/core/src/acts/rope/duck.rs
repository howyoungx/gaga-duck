//! How the duck jumps: it crouches before, is drawn long as it leaves the ground, pressed flat as it lands, and all that
//! hangs on it comes a little later. Its height is told by the rules; everything else here is on springs, so nothing
//! ever jumps from one place to another, whatever happens to the rope.
use super::stage::{arc, smooth, G};
use crate::face::{Eye, Face, Style};
use crate::pose::{Pose, Wing};
use crate::soft::{Node, Soft};
use crate::util::{lerp, part};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// A number on a spring.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lag {
    pub x: f32,
    pub v: f32,
}

impl Lag {
    /// `hz`: wobbles a second. `damp`: 0 rings for ever, 1 not at all.
    #[inline(never)]
    pub fn to(&mut self, goal: f32, hz: f32, damp: f32, dt: f32) {
        let n = (dt * 240.0).ceil().max(1.0);
        let (h, w) = (dt / n, TAU * hz);
        for _ in 0..n as u32 {
            self.v += ((goal - self.x) * w * w - self.v * 2.0 * damp * w) * h;
            self.x += self.v * h;
        }
    }
}

/// What the game tells it about this moment.
#[derive(Clone, Copy, Default)]
pub struct Moment {
    /// Beats its wings to stay up.
    pub flutter: bool,
    /// Where the rope is: 0 at the feet, PI overhead.
    pub rope: f32,
    /// The rope goes round.
    pub on: bool,
    /// The moment to jump comes near, 0 to 1.
    pub tense: f32,
}

#[derive(Default)]
pub struct Body {
    /// Height of its feet, and how fast that changes.
    pub y: f32,
    pub vy: f32,
    /// Taller (+) or shorter (-) than usual.
    pub tall: Lag,
    raise: [Lag; 2],
    swing: Lag,
    tail: Lag,
    nod: Lag,
    lean: Lag,
    gaze: Lag,
    /// It leans to the left and to the right in turns: +1 or -1.
    side: f32,
    /// Showing off in the air: how, since when, for how long.
    trick: Option<(usize, f32, f32)>,
    /// Glad about a good one; startled by a close one: seconds left.
    pub glad: f32,
    pub shock: f32,
    /// How the rope has gone by underneath (-1: it was up too early, 0: just right, 1: too late), and how long ago.
    felt: Option<(f32, f32)>,
    /// Out of breath, 0 to 1.
    pub puff: f32,
    t: f32,
}

pub const TRICKS: usize = 3;

impl Body {
    /// Off the ground, in this very moment.
    pub fn leave(&mut self, soft: &mut Soft) {
        if self.side == 0.0 {
            self.side = 1.0;
        }
        self.side = -self.side;
        self.tall.x = self.tall.x.max(0.05);
        self.tall.v = self.tall.v.max(0.0) + 2.4;
        (self.trick, self.felt) = (None, None);
        soft.kick(Node::Belly, Vec3::new(0.0, -0.6, 0.0));
    }
    /// The rope goes by. In the best of all moments that is felt all over; else it helps itself a little: with its
    /// wings if it was up too early, with its feet if it was late.
    pub fn over(&mut self, how: f32, soft: &mut Soft) {
        self.felt = Some((how, 0.0));
        for w in &mut self.raise {
            w.v += if how < 0.0 { 15.0 } else if how == 0.0 { 9.0 } else { 0.0 };
        }
        if how == 0.0 {
            self.tall.v += 2.2;
            soft.kick(Node::Belly, Vec3::new(0.0, 1.8, 0.6));
            soft.kick(Node::Tuft, Vec3::new(0.0, 2.0, 0.0));
        }
    }
    /// Shows off for so many seconds.
    pub fn show_off(&mut self, how: usize, secs: f32) {
        self.trick = Some((how, 0.0, secs));
    }
    /// Comes down with that speed.
    fn land(&mut self, v: f32, soft: &mut Soft) {
        // After a good one it comes down like a ball.
        let ball = matches!(self.felt, Some((how, _)) if how == 0.0);
        let hit = (v / 6.0).clamp(0.2, 1.2) * if ball { 1.25 } else { 1.0 };
        self.tall.v -= 6.4 * hit;
        soft.kick(Node::Belly, Vec3::new(0.0, -1.6, 0.9) * hit);
        soft.kick(Node::CheekL, Vec3::new(0.5, -1.4, 0.0) * hit);
        soft.kick(Node::CheekR, Vec3::new(-0.5, -1.4, 0.0) * hit);
    }
    /// Its height. True: it has just come down.
    pub fn rise(&mut self, air: Option<f32>, soft: &mut Soft, dt: f32) -> bool {
        let was = self.y;
        let v = self.vy;
        match air {
            Some(y) => {
                self.vy = ((y - was) / dt.max(1e-3)).clamp(-9.0, 9.0);
                self.y = y;
            }
            None if was > 0.0 => {
                self.vy -= G * dt;
                self.y = (was + self.vy * dt).max(0.0);
            }
            None => self.vy = 0.0,
        }
        let down = was > 0.0 && self.y <= 0.0;
        if down {
            self.land(v.min(self.vy).abs(), soft);
        }
        down
    }

    /// The pose for the moment.
    pub fn pose(&mut self, p: &mut Pose, m: &Moment, dt: f32) {
        self.t += dt;
        self.glad -= dt;
        self.shock -= dt;
        let up = smooth(0.0, 0.10, self.y);
        let v = self.vy * up;
        // Standing there with the rope at its toes: it draws them up, but it is too late for more.
        let late = if m.on && m.rope > PI { smooth(TAU - 0.62, TAU - 0.30, m.rope) * (1.0 - up) } else { 0.0 };

        if let Some((_, t)) = &mut self.felt {
            *t += dt;
        }
        // How it went shows for a moment.
        let (how, felt) = self.felt.map_or((0.0, 0.0), |(how, t)| (how, smooth(0.0, 0.04, t) * smooth(0.26, 0.12, t)));

        let ready = if m.on { 0.0 } else { 0.012 * (self.t * TAU * 1.5).sin() };
        self.tall.to(-0.10 * m.tense * (1.0 - up) + ready, 3.5, 0.35, dt);
        for (i, w) in self.raise.iter_mut().enumerate() {
            // Not both alike, or it looks like a machine.
            let k = [1.0, 0.88][i];
            let goal = if m.flutter {
                1.05 + 0.75 * (self.t * TAU * 11.0 + i as f32 * 0.4).sin()
            } else {
                lerp(0.16 + 0.30 * m.tense, (0.62 - 0.13 * v).clamp(0.05, 1.55), up) * k
            };
            w.to(goal, if m.flutter { 14.0 } else { [5.0, 4.5][i] }, 0.42, dt);
        }
        self.swing.to(lerp(-0.45 * m.tense, -0.25, up), 5.0, 0.5, dt);
        self.tail.to((-0.10 * v).clamp(-0.6, 0.6) - 0.35 * m.tense * (1.0 - up), 4.5, 0.32, dt);
        // It never lets the rope out of its sight.
        let high = 0.5 - 0.5 * m.rope.cos();
        self.gaze.to(if m.on { lerp(-1.0, 1.0, high) } else { -0.35 }, 9.0, 0.8, dt);
        self.nod.to(if m.on { lerp(-0.20, 0.24, high) } else { -0.02 } - 0.05 * m.tense, 5.0, 0.55, dt);
        self.lean.to(self.side * 0.055 * up, 3.0, 0.4, dt);

        p.at.y = self.y;
        p.squash = 1.0 + self.tall.x;
        p.roll = self.lean.x;
        p.yaw = -0.9 * self.lean.x;
        p.lean.x = -0.07 * m.tense * (1.0 - up) + 0.012 * v;
        p.hips.y = -0.035 * m.tense * (1.0 - up);
        p.head = Vec3::new(self.nod.x, 0.0, -0.8 * self.lean.x);
        p.tail.y = self.tail.x;
        for i in 0..2 {
            p.wing[i] = Wing { raise: self.raise[i].x, swing: self.swing.x, twist: 0.0 };
            let f = &mut p.foot[i];
            // Toes hang down on the way up, and reach for the ground on the way down.
            let mine = if (i == 0) == (self.side > 0.0) { 1.0 } else { 0.7 };
            f.pitch = (-0.075 * v * mine).clamp(-0.55, 0.45) * up + 0.42 * late;
            f.at.y = -0.03 * up + 0.02 * late;
            f.at.z = -0.05 * up * mine + 0.03 * late;
            f.yaw = 0.10 * up + (-self.tall.x * 1.6).clamp(0.0, 0.5) * (1.0 - up);
            if how > 0.0 {
                // Just so: it draws them up, or the rope would have its heels.
                f.at.y += 0.10 * felt * mine;
                f.pitch += 0.40 * felt;
            }
            if m.flutter {
                let s = (self.t * TAU * 6.0 + i as f32 * PI).sin();
                f.pitch = 0.25 + 0.35 * s;
                f.at.z += 0.07 * s;
            }
        }
        self.breathe(p, m.on);
        self.look(p, m, up, late);
        if felt > 0.0 {
            let f = &mut p.face;
            if how == 0.0 {
                f.smile = lerp(f.smile, 1.0, felt);
                f.blush = 1.0;
                p.beak = p.beak.max(0.62 * felt);
            } else if how < 0.0 {
                // Where is it? There.
                f.look[1] = lerp(f.look[1], -1.0, felt);
                p.head.x -= 0.05 * felt;
            } else if self.shock <= 0.0 {
                for e in &mut f.eye {
                    (e.upper, e.size) = (e.upper.max(1.0 + 0.08 * felt), 1.0 + 0.10 * felt);
                }
                (f.brow, f.worry) = (f.brow.max(0.6 * felt), lerp(f.worry, 0.9, felt));
            }
        }
        self.trick(p, dt);
        p.life = if m.on { 0.0 } else { 1.0 - self.puff * 0.5 };
        p.curious = if m.on { 0.0 } else { 0.35 };
    }

    /// The longer it goes on, the more it pants.
    fn breathe(&mut self, p: &mut Pose, on: bool) {
        let gasp = 0.5 + 0.5 * (self.t * TAU * if on { 3.2 } else { 2.4 }).sin();
        p.breath += 1.5 * self.puff * gasp;
        p.hips.y += 0.018 * self.puff * gasp;
        p.beak = 0.10 + self.puff * (0.16 + 0.22 * gasp);
    }

    fn look(&self, p: &mut Pose, m: &Moment, up: f32, late: f32) {
        let f = &mut p.face;
        f.look = [0.0, self.gaze.x];
        f.blush = 0.7 + 0.3 * self.puff;
        f.smile = 0.45;
        if m.on {
            p.beak = p.beak.max(0.10 + 0.38 * up);
            // It means it.
            f.brow = 0.85 * m.tense * (1.0 - up);
            f.worry = -0.5;
            for e in &mut f.eye {
                *e = Eye { upper: 1.0 - 0.10 * m.tense, lower: 1.0 - 0.06 * m.tense, ..Eye::OPEN };
            }
        }
        if self.glad > 0.0 {
            f.eye = [Eye::HAPPY; 2];
            f.smile = 1.0;
            p.beak = p.beak.max(0.6);
        }
        if late > 0.05 || self.shock > 0.0 {
            let k = late.max(smooth(0.0, 0.12, self.shock));
            f.eye = [Eye { upper: 1.0 + 0.10 * k, lower: 1.0 + 0.08 * k, size: 1.0 + 0.14 * k, ..Eye::OPEN }; 2];
            f.brow = 0.8 * k;
            f.worry = 0.9;
            f.smile = lerp(0.45, -0.5, k);
            p.beak = p.beak.max(0.45 * k);
        }
        if m.flutter {
            *f = Face { smile: -0.3, blush: 1.0, brow: 0.9, worry: 0.6, ..Face::both(Eye::SQUEEZE) };
            p.beak = 0.55;
        }
    }

    fn trick(&mut self, p: &mut Pose, dt: f32) {
        let Some((how, t, secs)) = &mut self.trick else { return };
        *t += dt;
        let u = (*t / *secs).min(1.0);
        let k = smooth(0.0, 0.22, u).min(smooth(1.0, 0.72, u));
        match *how {
            // Once around.
            0 => {
                p.yaw += self.side * TAU * smooth(0.0, 1.0, u);
                for w in &mut p.wing {
                    w.raise = lerp(w.raise, 1.35, k);
                }
            }
            // One wing up, the other on its hip, and a wink.
            1 => {
                let i = if self.side > 0.0 { 0 } else { 1 };
                p.wing[i] = Wing { raise: lerp(p.wing[i].raise, 1.62, k), swing: -0.40 * k, twist: 0.0 };
                p.wing[1 - i] = Wing { raise: lerp(p.wing[1 - i].raise, 0.40, k), swing: -0.60 * k, twist: 0.0 };
                p.head.z += self.side * -0.22 * k;
                p.roll += self.side * 0.12 * k;
                if k > 0.4 {
                    p.face.eye[i] = Eye::HAPPY;
                    p.face.smile = 1.0;
                }
            }
            // The splits.
            _ => {
                for i in 0..2 {
                    let m = if i == 0 { 1.0 } else { -1.0 };
                    p.foot[i].at += Vec3::new(0.34 * m, 0.16, 0.10) * k;
                    p.foot[i].yaw = 1.0 * k;
                    p.foot[i].pitch = 0.5 * k;
                    p.wing[i] = Wing { raise: lerp(p.wing[i].raise, 1.5, k), swing: -0.40 * k, twist: 0.0 };
                }
                p.face.smile = 1.0;
                p.beak = p.beak.max(0.6 * k);
            }
        }
        if u >= 1.0 {
            self.trick = None;
        }
    }

    /// Stands and waits; `bored` 0 to 1: a foot begins to tap.
    pub fn wait(&mut self, p: &mut Pose, bored: f32, to: Vec2) {
        let tap = arc((self.t * 1.7).fract() * 2.2) * bored;
        p.foot[0].pitch += 0.55 * tap;
        p.foot[0].at.z += 0.05 * tap;
        p.head.y += to.x * 0.4 * bored;
        p.curious = lerp(p.curious, 1.0, bored);
    }

    /// Waddles: `step` counts the steps, `k` 0 to 1 how much it is under way, `way` -1 left, 1 right.
    pub fn waddle(p: &mut Pose, step: f32, k: f32, way: f32) {
        let a = step * PI;
        let s = a.sin();
        p.yaw = way * 0.85 * k;
        p.roll = 0.13 * s * k;
        p.hips.y = 0.045 * a.cos().abs() * k;
        p.squash = 1.0 + 0.025 * (a * 2.0).cos() * k;
        p.head = Vec3::new(0.06, -way * 0.25, -0.12 * s) * k;
        p.tail.x = 0.7 * s * k;
        for i in 0..2 {
            let m = if i == 0 { 1.0 } else { -1.0 };
            let u = (m * a.cos()).max(0.0);
            p.foot[i].at = Vec3::new(0.0, 0.11 * u, 0.13 * m * s) * k;
            p.foot[i].pitch = 0.45 * u * k;
            p.wing[i] = Wing { raise: (0.55 + 0.18 * s * m) * k, swing: 0.25 * m * s * k, twist: 0.0 };
        }
    }
}

/// So wide that it cannot be missed.
#[inline(never)]
pub fn startled(p: &mut Pose, k: f32) {
    p.life = 0.0;
    p.curious = 0.0;
    p.face = Face { smile: -0.4, brow: k, worry: 1.0, ..Face::both(Eye { upper: 1.12, lower: 1.08, size: 1.0 + 0.18 * k, ..Eye::OPEN }) };
    p.beak = 0.55 * k;
    p.squash = 1.0 + 0.06 * k;
    p.head.x = 0.10 * k;
    for (i, w) in p.wing.iter_mut().enumerate() {
        (w.raise, w.swing) = ([1.25, 1.05][i] * k, -0.30 * k);
    }
}

/// Lids that shut and open once.
#[inline(never)]
pub fn blink(f: &mut Face, t: f32) {
    let k = 1.0 - (part(0.0, 0.16, t) * 2.0 - 1.0).abs();
    if t > 0.0 && t < 0.16 {
        for e in &mut f.eye {
            if e.style == Style::Plain {
                e.upper = lerp(e.upper, -0.62, k);
                e.lower = lerp(e.lower, 0.86, k);
            }
        }
    }
}
