//! Two chicks bring what they have bought, and it tells them where to put it: left, right, left. And what
//! it does when somebody has touched one of its things (`Fuss`; the box itself is in grow/nest.rs).
use super::keys::{gaze, k, osc, wig, wings};
use super::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::fx::{self, Bit};
use crate::grow::{self, nest};
use crate::look;
use crate::mien;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes};
use crate::props::nest::{blanket, thing, Stir};
use crate::props::{egg, later, toys};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// Thing `no` has just been paid for, and is its own already.
pub(crate) fn brings(p: &mut Pet, no: u8) -> Option<Box<dyn Act>> {
    let Some((x, to)) = nest::expects(p, no) else {
        // There is no room for all that. It has it all the same.
        if p.settings.talk {
            grow::says(p, "nest.brings");
        }
        return None;
    };
    Some(Box::new(Deliver { no, x, to, t: 0.0 }))
}
/// It has nothing else to do, and somebody is there (`grow::due`).
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}

/// They are there; it has sent them to and fro; they sit down; the thing lies in the box; they are gone; and all is as it should be.
const THERE: f32 = 1.9;
const DIZZY: f32 = 3.6;
/// From then on it stands in the box.
pub const LANDS: f32 = 4.25;
/// So far the duck has pushed it by then, away from itself: a finger's breadth, and that back again.
pub fn shoves(t: f32) -> f32 {
    0.06 * k!(t; 5.50 0, 5.75 1, 6.30 1, 6.55 0)
}
const LEAVE: f32 = 4.9;
const END: f32 = 7.3;
/// Half as far as they are from each other.
const HALF: f32 = 0.27;
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.15, Peep, 1.0, 0.4), (0.45, Peep, 1.2, 0.4), (0.9, Step, 1.6, 0.25), (1.3, Step, 1.7, 0.25), (1.7, Step, 1.6, 0.25), (2.0, Ga, 1.0, 0.6), (2.5, Ga, 1.12, 0.6),
    (3.0, Ga, 1.0, 0.6), (DIZZY, Peep, 0.7, 0.5), (3.95, Thud, 1.6, 0.4), (LANDS, Thud, 1.9, 0.45), (LEAVE, Peep, 1.3, 0.4), (5.75, Slide, 1.7, 0.3), (6.45, Slide, 1.9, 0.3), (6.6, Chuckle, 1.1, 0.5),
];

struct Deliver {
    no: u8,
    /// Where the box is, and where in it this has its place, on the stage.
    x: f32,
    to: Vec3,
    t: f32,
}

impl Deliver {
    /// The way they come: from behind the duck, behind the box, around it, before it. `s`: so far along that (duck units).
    fn way(&self, s: f32) -> (Vec3, f32) {
        let d = self.x.signum();
        let all = [vec3(0.0, 0.0, -0.85), vec3(self.x, 0.0, -0.80), vec3(self.x + 0.72 * d, 0.0, -0.45), vec3(self.x + 0.80 * d, 0.0, 0.15), vec3(self.x + 0.45 * d, 0.0, 0.62), vec3(self.x - 1.0 * d, 0.0, 0.66)];
        let mut left = s.max(0.0);
        for (i, w) in all.windows(2).enumerate() {
            let long = w[0].distance(w[1]);
            if left < long || i + 2 == all.len() {
                let v = w[1] - w[0];
                return (w[0].lerp(w[1], left / long), v.x.atan2(v.z));
            }
            left -= long;
        }
        (all[0], 0.0)
    }
    /// How far they have come when they stand before the box.
    fn far(&self) -> f32 {
        self.x.abs() + 0.80 + 0.61 + 0.59 + 0.45
    }
    /// The duck wants it more to this side of the picture.
    fn wants(&self) -> f32 {
        k!(self.t; 1.95 0, 2.20 -1, 2.45 -1, 2.72 1, 2.95 1, 3.22 -0.7, 3.6 0)
    }
    fn chick(&self, who: usize) -> Option<Chick> {
        let (t, d) = (self.t, self.x.signum());
        let m = [1.0, -1.0][who];
        let mut c = Chick::new(who);
        // The one that is further in walks ahead.
        let ahead = -m * d;
        if t < THERE {
            let s = self.far() * smooth(-0.35, THERE, t) + ahead * HALF;
            let (at, yaw) = self.way(s);
            (c.at, c.yaw) = (at, lerp(yaw, 0.0, smooth(THERE - 0.25, THERE, t)));
            c = c.run(t + 0.1 * who as f32, 1.9);
        } else if t < LEAVE {
            let x = self.x + m * HALF + 0.17 * smooth(1.95, 2.2, t).min(1.0) * self.wants();
            c.at = vec3(x, 0.0, 0.64);
            let v = (self.wants() - Deliver { t: t - 0.05, ..*self }.wants()).abs();
            if v > 0.02 {
                c = c.run(t, 2.0);
                c.yaw = 0.0;
            }
            c.look = vec2(-0.8 * d, 0.5);
            let sits = k!(t; 3.80 0, 3.95 1, 4.65 1, 4.85 0);
            if t > DIZZY {
                c = c.dizzy(t - DIZZY);
                c.eyes = Eyes::Dizzy(9.0 * t * m);
            }
            c.squash *= 1.0 - 0.26 * sits;
            c.roll += 0.16 * m * sits;
        } else {
            // Away with them, the way they have come.
            let u = part(LEAVE + 0.10 * who as f32, LEAVE + 1.25, t);
            if u >= 1.0 {
                return None;
            }
            let (at, yaw) = self.way((self.far() + ahead * HALF) * (1.0 - smooth(0.0, 1.0, u)));
            (c.at, c.yaw) = (at, yaw + PI);
            c = c.run(t, 3.2);
        }
        let holds = smooth(LANDS - 0.25, LANDS - 0.45, t);
        (c.wing, c.reach) = ([lerp(c.wing[0], 2.0, holds), lerp(c.wing[1], 2.0, holds)], [0.25 * holds; 2]);
        Some(c)
    }
    /// Where the thing is until it stands in its place.
    fn thing(&self) -> Option<Affine3A> {
        if self.t >= LANDS {
            return None;
        }
        let (a, b) = (self.chick(0)?, self.chick(1)?);
        let mid = (a.at + b.at) * 0.5;
        // One step, and it leans.
        let steps = osc(self.t, 2.6) * if self.t < THERE { 1.0 } else { 0.35 + (b.roll - a.roll).abs() };
        let up = mid + Vec3::Y * (0.79 + 0.03 * steps.abs());
        let u = part(LANDS - 0.42, LANDS, self.t);
        let at = up.lerp(self.to, smooth(0.0, 1.0, u)) + Vec3::Y * 0.30 * bump(u);
        Some(Affine3A::from_rotation_translation(Quat::from_rotation_z(0.17 * steps * (1.0 - u) + TAU * smooth(0.0, 1.0, u) * -self.x.signum() * (self.no != 9) as u8 as f32), at))
    }
}

impl Act for Deliver {
    fn name(&self) -> &'static str {
        "deliver"
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        crate::pace::QUICK
    }
    fn room(&self) -> Room {
        let far = self.x.abs() + 1.35;
        Room { left: if self.x < 0.0 { far } else { 1.75 }, right: if self.x > 0.0 { far } else { 1.75 }, ..Room::default() }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        let (t, s) = (c.t, self.x.signum());
        c.score(t - c.dt, t, SCORE);
        let near = (s < 0.0) as usize;
        let p = &mut *c.pose;
        p.curious = 0.0;
        // It looks after them, from behind its back to the box; then it is the one who knows where things go.
        let after = hold(t, THERE, 0.2, 0.3);
        let bossy = hold(t - THERE, DIZZY - THERE + 0.1, 0.2, 0.3);
        let w = self.wants();
        mien::CURIOUS.on(p, after);
        mien::HUFFY.on(p, 0.8 * bossy);
        p.yaw = s * (0.35 * after + 0.42 * bossy);
        gaze(p, vec2(s * 0.8, -0.25), vec2(s * 0.5 + 0.35 * w * bossy, -0.15) * after.max(bossy));
        // Both wings point there. And once more.
        for (i, wing) in p.wing.iter_mut().enumerate() {
            let m = [1.0, -1.0][i];
            wing.raise += bossy * (0.25 + 1.25 * (w * m).max(0.0));
            wing.swing += bossy * 0.5;
        }
        p.lean.z -= 0.13 * w * bossy;
        p.squash += 0.05 * bossy * osc(t, 2.0).abs();
        for at in [2.0, 2.5, 3.0] {
            p.beak += 0.8 * hold(t - at, 0.2, 0.05, 0.12);
        }
        let stares = hold(t - DIZZY - 0.1, 1.1, 0.15, 0.3);
        mien::SPEECHLESS.on(p, stares);
        // It goes there, and puts it right by the breadth of a finger; steps back; and puts it back.
        let push = hold(t - 5.35, 0.55, 0.22, 0.2) + hold(t - 6.2, 0.45, 0.18, 0.2);
        let there = smooth(5.05, 5.35, t) * smooth(6.95, 6.65, t);
        p.at.x += s * 0.20 * there;
        p.at.y += 0.07 * (bump(part(5.05, 5.3, t)) + bump(part(6.70, 6.95, t)));
        p.yaw += s * (0.55 * there);
        p.lean.z -= s * 0.10 * push;
        p.lean.x -= 0.10 * push;
        gaze(p, vec2(s * 0.7 * there, -0.35 * there), vec2(s * 0.2, -0.3) * there);
        wings(p, 0.12, 0.0);
        p.wing[near].raise = 0.12 + bossy * (0.25 + 1.25 * (w * s).max(0.0)) + 1.2 * push;
        p.wing[1 - near].raise = 0.12 + bossy * (0.25 + 1.25 * (-w * s).max(0.0));
        p.wing[near].swing = 0.5 * bossy + 0.5 * push;
        mien::SMUG.on(p, smooth(5.0, 5.3, t));
        p.tail.x += wig(t, 6.0, 6.5, 7.3);
        if c.at(DIZZY) {
            c.fx.pop(Bit::Star, vec2(self.x, 1.0), c.rng);
        }
        if c.at(5.0) && c.settings.talk {
            grow::tell(c, "nest.brings");
        }
        if t > END { Flow::Done } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        for c in [0, 1].into_iter().filter_map(|i| self.chick(i)) {
            c.draw(rig, cam);
        }
        if let Some(at) = self.thing() {
            if self.no == 9 {
                // Rolled together it would be another thing: it is laid over both their heads.
                blanket(rig, &(at * Affine3A::from_scale(vec3(0.72, 1.0, 0.9))), 9.0, cam);
            } else {
                thing(rig, &at, self.no, &Stir { t: 9.0, lit: true, wind: 5.0 * self.t, duck: -self.x.signum(), rings: 1 }, cam);
            }
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        for q in [0, 1].into_iter().filter_map(|i| self.chick(i)) {
            fx::shade(c, body, cam.at(q.at.with_y(0.0)), vec2(0.27, 0.06) * cam.unit, 0.28);
        }
    }
}

/// So long after the poke it puts the thing right (`Nest::fixes`).
pub const FIXES: f32 = 1.95;
/// So long its shell is on its head.
const TRIES: std::ops::Range<f32> = 0.45..1.7;
/// And so long it holds what is cut out of cardboard beside the real one.
const HOLDS: std::ops::Range<f32> = 0.30..1.9;
/// So many seconds after the poke it has that thing itself.
pub fn has(no: u8, t: f32) -> bool {
    no == 12 && TRIES.contains(&t) || no == 16 && HOLDS.contains(&t)
}
/// It is done.
const DONE: f32 = 2.75;

/// Somebody has touched one of its things. It looks what has become of it, in its own way, and then it puts it right: worse than before.
pub(crate) struct Fuss {
    no: u8,
    side: f32,
    to: Vec3,
    lit: bool,
    says: bool,
    t: f32,
    /// Where the pointer is, on the stage; and what holds the cardboard.
    mouse: Vec3,
    reach: [Reach; 2],
}
impl Fuss {
    pub(crate) fn new(no: u8, side: f32, to: Vec3, lit: bool, says: bool) -> Self {
        Fuss { no, side, to, lit, says, t: 0.0, mouse: to, reach: Default::default() }
    }
    /// Its arrow, from its corner to the real one, and back.
    fn arrow(&self) -> Affine3A {
        let t = self.t - HOLDS.start;
        let out = k!(t; 0 0, 0.25 1, 1.30 1, 1.6 0);
        let beside = self.mouse + vec3(-0.24 * self.side, -0.42 + 0.05 * osc(t, 1.6) * out, 0.95);
        Affine3A::from_scale_rotation_translation(Vec3::splat(lerp(0.40, 0.92, out)), Quat::from_rotation_z(-0.10 * self.side * out), (self.to - Vec3::Y * 0.14).lerp(beside, out))
    }
}

impl Act for Fuss {
    fn name(&self) -> &'static str {
        "fuss"
    }
    fn pace(&self) -> f32 {
        crate::pace::QUICK
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        if let Some(q) = c.hand.pointer {
            self.mouse = ((q - c.spot) / c.unit * vec2(1.0, -1.0)).extend(0.0);
        }
        let (t, s, near) = (c.t, self.side, (self.side < 0.0) as usize);
        let p = &mut *c.pose;
        p.curious = 0.0;
        // How much it is at it, its own way; and at the putting right.
        let own = hold(t - 0.15, 1.45, 0.2, 0.3);
        let fix = if matches!(self.no, 0 | 9 | 16 | 17) { 0.0 } else { hold(t - 1.6, 0.6, 0.2, 0.25) };
        let turns = hold(t, 2.2, 0.25, 0.35);
        p.yaw = 0.62 * s * turns;
        p.at.x = 0.14 * s * k!(t; 0 0, 0.25 1, 2.25 1, 2.55 0);
        p.at.y = 0.06 * (bump(part(0.02, 0.25, t)) + bump(part(2.27, 2.53, t)));
        let low = if self.to.y > 0.6 { -0.05 } else { -0.55 };
        gaze(p, vec2(0.7 * s, low) * turns, vec2(0.35 * s, low) * turns);
        p.lean.z = -0.08 * s * turns;
        mien::CURIOUS.on(p, own);
        p.face.look = [0.7 * s * turns, low * turns];
        self.special(p, t, s, near, own);
        // One small push.
        p.lean.z -= 0.09 * s * fix;
        p.lean.x -= 0.10 * fix;
        p.wing[near].raise += 1.15 * fix;
        p.wing[near].swing += 0.6 * fix;
        p.wing[near].twist += 0.25 * fix * osc(t, 4.0);
        let smug = smooth(2.05, 2.35, t);
        mien::SMUG.on(p, smug);
        p.tail.x += wig(t, 6.0, 2.1, 2.7);
        self.sounds(c, s);
        if self.says && c.at(if matches!(self.no, 0 | 17) { 0.5 } else { 1.7 }) {
            grow::tell(c, match self.no {
                0 => "nest.counts",
                16 => "later.you",
                17 => "later.fluff",
                18..=23 => "later.made",
                _ => "nest.poke",
            });
        }
        if t > DONE { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if !has(self.no, self.t) {
            return;
        }
        if self.no == 16 {
            later::arrow(rig, &self.arrow(), true, cam);
        } else {
            // Once it has slept in there. It sits on it like a thimble.
            let up = 0.10 * bump(part(0.45, 0.8, self.t)) + 0.05 * bump(part(1.45, 1.7, self.t));
            let at = rig.hook(Hook::Crown) * Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.30 * self.side), vec3(0.27 * self.side, up - 0.08, 0.24));
            egg::cap(rig, &toys::at(&at, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.28)), cam);
        }
    }
}

impl Fuss {
    /// What it does about this very thing.
    fn special(&mut self, p: &mut Pose, t: f32, s: f32, near: usize, own: f32) {
        let at = |a: f32, len: f32| hold(t - a, len, 0.10, 0.18);
        match self.no {
            0 => {
                // One, two, three, four: with its beak.
                let nods = hold(t - 0.4, 1.6, 0.1, 0.2) * (0.5 - 0.5 * ((t - 0.4) * 2.8 * TAU).cos());
                p.head.x -= 0.20 * nods;
                p.beak += 0.35 * nods;
                p.lean.x -= 0.10 * own;
                p.face.look = [0.75 * s, -0.1 - 0.5 * nods];
            }
            1 => {
                // Close to it, to see where it has gone; and there it is.
                let peers = at(0.25, 0.65);
                p.lean.x -= 0.22 * peers;
                p.head.x -= 0.10 * peers;
                let starts = at(0.95, 0.45);
                mien::STARTLED.on(p, starts);
                p.squash += 0.09 * starts;
                p.at.x -= 0.14 * s * starts;
                p.at.y += 0.12 * bump(part(0.95, 1.2, t));
            }
            2 => {
                let sniffs = at(0.25, 0.7);
                p.lean.x -= 0.20 * sniffs;
                mien::BLISS.on(p, sniffs);
                let hot = at(1.0, 0.75);
                mien::STARTLED.on(p, hot);
                (p.beak, p.face.tongue) = (p.beak + 0.3 * hot, p.face.tongue.max(hot));
                p.flush = 0.5 * hot;
                p.head.x += 0.18 * hot;
                for w in &mut p.wing {
                    w.raise += hot * (0.7 + 0.35 * osc(t, 7.0));
                }
            }
            3 => {
                // Is anything missing on itself?
                let looks = at(0.3, 1.2);
                p.yaw *= 1.0 - looks;
                p.head.x -= 0.24 * looks;
                p.head.y += 0.45 * looks * osc(t - 0.3, 0.85);
                p.face.look = [0.8 * looks * osc(t - 0.3, 0.85), -0.9 * looks];
                for (i, w) in p.wing.iter_mut().enumerate() {
                    w.raise += 0.8 * looks * (osc(t - 0.3, 0.85) * [1.0, -1.0][i]).max(0.0);
                }
            }
            4 if !self.lit => {
                // Then it has to shine itself.
                let shines = at(0.35, 1.0);
                p.yaw *= 1.0 - 0.8 * shines;
                p.face.look = [0.0; 2];
                p.head.x += 0.10 * shines;
                for e in &mut p.face.eye {
                    e.size = 1.0 + shines * (0.22 + 0.10 * osc(t, 3.0));
                    (e.upper, e.lower) = (1.0, 1.0);
                }
                p.face.pupil = lerp(p.face.pupil, 1.35, shines);
                p.squash += 0.05 * shines;
            }
            5 => {
                let foot = hold(t - 0.40, 1.1, 0.12, 0.2);
                p.foot[near].at += vec3(0.24 * s, 0.10, 0.10) * foot;
                p.foot[near].pitch += 0.75 * foot;
                p.lean.z += 0.16 * s * foot;
                mien::KEEN.on(p, foot);
                p.face.look = [0.6 * s, -0.9];
            }
            6 => {
                // They know each other.
                let knows = at(0.75, 0.7);
                p.yaw *= 1.0 - 0.6 * knows;
                mien::WINK.on(p, knows);
                p.head.z += 0.10 * s * knows;
            }
            7 => {
                let wet = at(0.42, 0.95);
                p.yaw *= 1.0 - 0.7 * wet;
                p.head.x += 0.14 * at(0.42, 0.1);
                if wet > 0.3 {
                    p.face.eye = [Eye::SQUEEZE; 2];
                }
                p.head.y += 0.35 * at(0.75, 0.5) * osc(t, 6.0);
                p.beak += 0.3 * wet;
            }
            8 => {
                // Slowly back to the side it had.
                let turns = at(0.7, 0.9);
                p.lean.x -= 0.14 * turns;
                mien::TOUCHED.on(p, 0.9 * own);
                p.face.look = [0.7 * s, -0.5];
                p.wing[near].raise += 0.9 * turns;
                p.wing[near].swing += 0.6 * turns;
            }
            9 => p.foot[near].pitch += 0.7 * at(0.4, 1.3) * (0.5 + 0.5 * osc(t, 2.4)),
            10 => {
                // Round and round goes its head, and then all of it.
                let round = at(0.2, 1.4);
                let (sin, cos) = (t * 2.2 * TAU).sin_cos();
                p.head.z += 0.13 * round * sin;
                p.head.x += 0.10 * round * cos;
                p.lean.z += 0.05 * round * cos;
                if t > 0.8 {
                    mien::DIZZY.on(p, at(0.8, 0.9));
                }
            }
            11 => {
                // Nobody is here.
                let gone = k!(t; 0.30 0, 0.60 1, 1.35 1, 1.62 0);
                p.yaw = lerp(p.yaw, PI * 0.98 * s, gone);
                p.squash -= 0.05 * gone;
                p.tail.x += 0.5 * gone * osc(t, 3.0);
            }
            12 => {
                let on = at(0.45, 1.1);
                p.yaw *= 1.0 - 0.8 * on;
                p.face.look = [0.25 * s * on, 0.95 * on];
                p.head.x += 0.10 * on;
                p.wing[near].raise += 1.4 * (at(0.25, 0.25) + at(1.45, 0.2));
                mien::SPEECHLESS.under(p, 0.4 * at(1.0, 0.5));
            }
            16 => {
                // The one here, the one there: this one is larger.
                let looks = at(0.5, 1.3);
                p.wing[near].raise += 1.3 * looks;
                p.yaw *= 1.0 - 0.45 * looks;
                p.head.x += 0.10 * looks;
                p.head.z -= 0.12 * s * looks * osc(t, 0.9);
                p.face.look = [s * lerp(0.35, 0.9, 0.5 + 0.5 * osc(t, 1.4)), 0.1];
                self.reach[near] = Reach { to: self.arrow().transform_point3(vec3(0.02, 0.14, 0.0)), along: vec3(0.6 * s, 0.5, 0.4), out: vec3(0.2 * s, 0.1, 1.0), round: 0.15, grip: at(0.35, 1.5) };
            }
            17 => {
                // That has said something. Not its own beak: that hardly moves, and it looks the other way.
                let talks = at(0.35, 1.7);
                p.yaw = lerp(p.yaw, -0.30 * s, talks);
                mien::SMUG.looking(-0.9 * s, 0.5).on(p, talks);
                (p.face.wry, p.face.purse) = (p.face.wry + 0.9 * talks, p.face.purse.max(0.5 * talks));
                p.beak = p.beak.max(0.30 * talks * osc(t, 3.6).abs());
                p.head.y -= 0.25 * s * talks;
            }
            18..=23 => {
                // It has seen nothing fall. It puts that back all the same.
                let drops = at(0.45, 1.2);
                mien::SPEECHLESS.looking(0.7 * s, -0.7).on(p, drops);
                p.squash += 0.05 * at(0.45, 0.2);
            }
            _ => p.head.z += 0.14 * own * s * osc(t, 0.7),
        }
    }
    #[inline(never)]
    fn sounds(&self, c: &mut Ctx, s: f32) {
        let notes: &[(f32, Sound, f32, f32)] = match self.no {
            0 => &[(0.58, Tick, 1.4, 0.4), (0.94, Tick, 1.5, 0.4), (1.30, Tick, 1.6, 0.4), (1.66, Tick, 1.7, 0.4)],
            1 => &[(0.92, Pop, 1.2, 0.5), (0.98, Surprise, 1.1, 0.5)],
            2 => &[(0.35, Sniff, 1.0, 0.6), (1.02, Wronged, 1.15, 0.6)],
            4 if !self.lit => &[(0.45, Ga, 1.3, 0.4)],
            5 => &[(0.55, Bonk, 1.1, 0.35)],
            7 => &[(0.42, Plop, 1.5, 0.8), (0.80, Shake, 1.2, 0.5)],
            8 => &[(1.7, Chuckle, 1.0, 0.4)],
            11 => &[(0.4, Whisper, 1.0, 0.4)],
            16 => &[(0.32, Whoosh, 1.4, 0.3), (1.0, Ga, 1.2, 0.4), (1.9, Tick, 1.2, 0.4)],
            17 => &[(0.45, Muffled, 1.5, 0.4), (0.8, Muffled, 1.7, 0.4)],
            18..=22 => &[(0.38, Bonk, 1.8, 0.35), (0.52, Tick, 1.6, 0.3)],
            12 => &[(0.8, Tick, 0.8, 0.5), (1.1, Sigh, 1.1, 0.4)],
            _ => &[],
        };
        c.score(c.t - c.dt, c.t, notes);
        if self.no == 2 && c.at(1.1) {
            c.fx.pop(Bit::Breath, vec2(0.35 * s, 1.05), c.rng);
        }
        if self.no == 7 && c.at(0.42) {
            for x in [-0.12, 0.12] {
                c.fx.pop(Bit::Drop, vec2(x, look::EYE[1] + 0.32), c.rng);
            }
            c.soft.kick(Node::Tuft, vec3(0.0, -2.5, 1.0));
        }
        if c.at(2.52) {
            c.soft.bounce(-0.5);
        }
    }
}
