//! It gets out of its fluff, and is a size bigger; and the little mishaps of somebody that nothing fits.
use super::keys::{k, osc};
use super::{Act, Ctx, Flow, Room};
use crate::fx::Bit;
use crate::grow::{self, body, Grow, Stage, GROWN, LANKY};
use crate::mien;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::egg;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::util::{back_out, bump, glide, hold, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

pub(crate) const NAME: &str = "molt";
/// The shell slides over its eyes, or one foot steps on the other.
pub(crate) const SLIP: &str = "slip";
/// It fetches the shell that it has thrown off.
pub(crate) const CAP: &str = "cap";

/// It has grown enough for the next stage.
pub(crate) fn ripe(g: &Grow) -> bool {
    match g.stage() {
        Stage::Fluff => g.up >= LANKY,
        Stage::Lanky => g.up >= GROWN,
        Stage::Grown => false,
    }
}
/// And there it is.
pub(crate) fn changes(g: &mut Grow) {
    g.stage += 1;
    g.young = g.stage < Stage::Grown as u8;
}
/// What it says at one moment and at no other.
fn says(c: &mut Ctx, stage: usize, line: usize) {
    c.say(body::SAYS[stage].1[line]);
}

/// The seconds when it shakes itself; it is a ball; it is out.
const SHAKES: [f32; 3] = [0.35, 0.80, 1.20];
const BALL: f32 = 1.42;
const DRUMS: [f32; 3] = [1.62, 1.80, 1.96];
const POP: f32 = 2.12;

/// It itches, it rolls itself up, and out comes somebody else.
pub struct Molt {
    t: f32,
    /// What it is going to be.
    to: Option<Stage>,
    /// It has had a shell on its head, which flies off.
    cap: bool,
}
impl Molt {
    /// It begins so many seconds into it (below 0: so much later).
    pub(crate) fn from(t: f32) -> Self {
        Molt { t, to: None, cap: false }
    }
    #[optimize(size)]
    fn itches(&self, c: &mut Ctx) {
        let t = self.t;
        for (i, at) in SHAKES.into_iter().enumerate() {
            if t >= at && t - c.dt < at {
                c.sound(Shake, 1.25 + 0.1 * i as f32, 0.55);
                for x in [-0.7, 0.0, 0.7] {
                    c.fx.pop(Bit::Feather, vec2(x, 0.9 + 0.2 * i as f32), c.rng);
                }
            }
        }
        let shakes: f32 = SHAKES.iter().map(|a| hold(t - a, 0.32, 0.04, 0.14)).sum();
        let p = &mut *c.pose;
        // What is that? And there. And there!
        mien::CURIOUS.looking(osc(t, 0.8), -0.7).on(p, smooth(0.0, 0.2, t));
        mien::TICKLED.on(p, shakes);
        p.head.y += 0.42 * osc(t, 7.0) * shakes;
        p.head.x -= 0.18 * smooth(0.0, 0.25, t) * (1.0 - shakes);
        p.lean.y += 0.22 * osc(t - 0.03, 7.0) * shakes;
        p.hips.x += 0.05 * osc(t - 0.02, 7.0) * shakes;
        p.wing[0].raise += (0.5 + 0.3 * osc(t, 7.0)) * shakes;
        p.wing[1].raise += (0.5 - 0.3 * osc(t, 7.0)) * shakes;
        p.tail.x += osc(t, 6.0) * shakes;
    }
    /// All in one, and something drums in there.
    #[optimize(size)]
    fn balls(&self, c: &mut Ctx) {
        let t = self.t;
        if t >= BALL && t - c.dt < BALL {
            c.sound(SquishIn, 1.2, 0.8);
        }
        for (i, at) in DRUMS.into_iter().enumerate() {
            if t >= at && t - c.dt < at {
                c.sound(DuangBelly, 0.9 + 0.25 * i as f32, 0.7);
                c.soft.kick(Node::Belly, vec3([1.6, -1.6, 0.0][i], 0.6, 2.5));
            }
        }
        let drums: f32 = DRUMS.iter().map(|a| bump((t - a) / 0.15)).sum();
        // (Out of it, it is too long for a moment, and then too short.)
        let b = smooth(BALL, BALL + 0.18, t) * smooth(POP + 0.10, POP, t);
        let p = &mut *c.pose;
        p.swell.ball = b;
        p.belly = p.belly.max(0.6 * b);
        p.size *= 1.0 - 0.20 * b + 0.10 * drums;
        p.roll += b * (0.10 * osc(t, 5.0) + 0.05 * drums);
        p.at.y += 0.05 * drums;
        p.curious *= 1.0 - b;
        // (Its head goes in as well, as far as it will.)
        p.crane.y -= 0.07 * b;
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            p.wing[i].raise += 0.5 * b;
            p.foot[i].at += vec3(-0.06 * m, 0.10, 0.10) * b;
            p.swell.foot[i] -= 0.8 * b;
        }
        mien::TICKLED.on(p, smooth(BALL - 0.1, BALL, t) * smooth(POP + 0.02, POP - 0.02, t));
        let v = t - POP;
        if v > 0.0 {
            let springs = (-v * 5.0).exp() * (v * 2.4 * TAU).cos();
            p.squash *= 1.0 + 0.24 * springs;
            p.at.y += 0.34 * bump(v / 0.42);
            p.wing.iter_mut().for_each(|w| w.raise += 1.5 * hold(v, 0.65, 0.05, 0.30));
            mien::STARTLED.on(p, smooth(0.75, 0.55, v));
            p.beak = p.beak.max(0.5 * hold(v, 0.5, 0.05, 0.2));
        }
    }
    /// There are feet down there. Whose are they?
    #[optimize(size)]
    fn feet(&self, c: &mut Ctx) -> bool {
        let v = self.t - POP;
        let dt = c.dt;
        let at = |x: f32| v >= x && v - dt < x;
        let (step, trips, says_so) = (at(1.95), at(2.42), at(2.95));
        if step {
            c.sound(Step, 0.8, 0.8);
        }
        if trips {
            c.sound(Trip, 1.1, 0.4);
            c.sound(Thud, 0.9, 0.9);
            c.soft.bounce(-2.6);
            c.fx.pop(Bit::Puff, vec2(-0.6, 0.1), c.rng);
            c.fx.pop(Bit::Puff, vec2(0.6, 0.1), c.rng);
        }
        if at(1.05) {
            c.sound(Ga, 1.0, 0.6);
        }
        if says_so {
            says(c, 1, 0);
        }
        let p = &mut *c.pose;
        let looks = smooth(0.60, 0.85, v) * smooth(2.25, 2.10, v);
        mien::CURIOUS.looking(0.15, -1.0).on(p, looks);
        p.head.x -= 0.46 * looks;
        p.lean.x -= 0.12 * looks;
        p.curious *= 1.0 - looks;
        // One of them goes up when it wants it to. So it is its own.
        let up = back_out((v - 1.05) / 0.25) * smooth(1.95, 1.80, v);
        p.foot[0].at += vec3(0.05, 0.24, 0.30) * up;
        p.foot[0].pitch += (0.75 + 0.22 * osc(v, 3.2)) * up;
        p.lean.z += 0.07 * up;
        p.head.z += 0.14 * up;
        // It is put down on the other one; and that wants to go now.
        let on = smooth(1.80, 1.95, v) * smooth(2.42, 2.30, v);
        p.foot[0].at += vec3(-0.30, 0.10, 0.16) * on;
        let falls = smooth(2.05, 2.35, v) * smooth(2.45, 2.36, v);
        p.lean.z -= 0.28 * falls;
        p.lean.x += 0.10 * falls;
        p.wing[0].raise += (1.2 + 0.4 * osc(v, 7.0)) * falls;
        p.wing[1].raise += (1.2 - 0.4 * osc(v, 7.0)) * falls;
        mien::STARTLED.on(p, falls);
        let sits = smooth(2.34, 2.42, v) * smooth(5.00, 4.75, v);
        seat(p, sits);
        mien::SPEECHLESS.on(p, sits * smooth(2.95, 2.80, v));
        mien::SMUG.on(p, sits * smooth(2.80, 2.95, v));
        p.head.y += 0.22 * sits * smooth(3.0, 3.3, v);
        // They wave at it.
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            p.foot[i].yaw += 0.22 * m * osc(v, 1.3) * sits * smooth(3.2, 3.5, v);
        }
        p.at.y += 0.12 * bump((v - 4.78) / 0.30);
        v > 5.3
    }
    /// Everything is further down than it was. And there is another voice in there.
    #[optimize(size)]
    fn grown(&self, c: &mut Ctx) -> bool {
        const QUACK: f32 = 4.15;
        let v = self.t - POP;
        let before = v - c.dt;
        c.score(before, v, &[(3.10, Muffled, 1.45, 0.5), (3.42, Muffled, 1.55, 0.5), (3.72, Sniff, 1.2, 0.5), (QUACK, Quack, 0.78, 1.0), (QUACK + 0.42, Thud, 1.0, 0.5)]);
        if v >= 1.15 && before < 1.15 {
            says(c, 2, 0);
        }
        if v >= QUACK + 1.15 && before < QUACK + 1.15 {
            says(c, 2, 3);
        }
        if v >= QUACK + 0.42 && before < QUACK + 0.42 {
            c.soft.bounce(-1.3);
        }
        let p = &mut *c.pose;
        // The ground, left and right; and then you.
        let down = smooth(0.55, 0.75, v) * smooth(1.15, 1.0, v);
        mien::CURIOUS.looking(1.4 * osc(v - 0.55, 1.1), -1.0).on(p, down);
        p.head.x -= 0.34 * down;
        p.head.y += 0.26 * osc(v - 0.55, 1.1) * down;
        let you = smooth(1.0, 1.2, v) * smooth(2.95, 2.75, v);
        mien::HUFFY.on(p, you);
        p.head.z += 0.10 * you;
        // Hem, hem.
        let hems = bump((v - 3.08) / 0.24) + bump((v - 3.40) / 0.24);
        let proud = smooth(2.9, 3.1, v) * smooth(QUACK, QUACK - 0.08, v);
        mien::SMUG.shut().on(p, proud);
        p.head.x -= 0.16 * hems;
        p.cheek = p.cheek.map(|x| x + 0.5 * hems);
        // It draws breath for a squeak...
        let draws = k!(v; 3.65 0, 4.05 1, 4.15 1, 4.22 0);
        p.breath += 1.6 * draws;
        p.squash *= 1.0 + 0.09 * draws;
        p.head.x += 0.20 * draws;
        p.wing.iter_mut().for_each(|w| w.raise += 0.4 * draws);
        // ...and that is what comes out.
        let q = v - QUACK;
        let out = hold(q, 0.40, 0.04, 0.12);
        mien::LAUGH.on(p, out);
        p.beak = p.beak.max(out);
        p.lean.x += 0.10 * out;
        p.wing.iter_mut().for_each(|w| w.raise += 0.9 * out);
        let ducks = smooth(0.36, 0.46, q) * smooth(1.75, 1.45, q);
        mien::STARTLED.looking(osc(q - 0.6, 0.85), 0.2).on(p, ducks);
        p.squash *= 1.0 - 0.13 * ducks;
        p.head.y += 0.42 * osc(q - 0.6, 0.85) * ducks * smooth(0.55, 0.7, q);
        p.head.x -= 0.10 * ducks;
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.25 * ducks, w.swing + 0.7 * ducks));
        p.curious *= 1.0 - ducks;
        let after = smooth(1.45, 1.75, q);
        mien::SMUG.looking(-0.9, 0.3).on(p, after * smooth(3.6, 3.3, q));
        p.head.y -= 0.18 * after * smooth(3.6, 3.3, q);
        q > 3.6
    }
}
/// Down on its bottom, its feet before it.
fn seat(p: &mut Pose, on: f32) {
    p.hips.y -= 0.13 * on;
    p.squash *= 1.0 - 0.07 * on;
    p.lean.x += 0.10 * on;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.16 * m, 0.10, 0.46) * on;
        f.pitch += 1.15 * on;
        f.yaw += 0.30 * on;
    }
    p.wing.iter_mut().for_each(|w| w.raise += 0.35 * on);
}

impl Act for Molt {
    fn name(&self) -> &'static str {
        NAME
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, up: 3.4, down: 0.45 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let was = self.t;
        self.t += c.dt;
        let t = self.t;
        let to = *self.to.get_or_insert_with(|| {
            let g = &c.memory.grow;
            if ripe(g) && g.stage() == Stage::Fluff { Stage::Lanky } else { Stage::Grown }
        });
        if was < POP && !ripe(&c.memory.grow) && c.memory.grow.young {
            // (The time machine has gone on without it.)
            return Flow::Done;
        }
        if t >= POP && was < POP {
            self.cap = to == Stage::Lanky;
            if ripe(&c.memory.grow) {
                changes(&mut c.memory.grow);
            }
            c.sound(Pop, 0.8, 1.0);
            c.sound(Puff, 1.1, 0.7);
            c.sound(Flap, 1.0, 0.6);
            c.soft.bounce(2.0);
            c.soft.kick(Node::Tuft, vec3(2.0, 3.0, 0.0));
            for i in 0..14 {
                let a = i as f32 / 14.0 * TAU;
                c.fx.pop(Bit::Feather, vec2(0.85 * a.cos(), 0.9 + 0.7 * a.sin()), c.rng);
            }
        }
        self.itches(c);
        self.balls(c);
        let over = t > POP && if to == Stage::Lanky { self.feet(c) } else { self.grown(c) };
        if over { Flow::Done } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let v = self.t - POP;
        if self.cap && v > 0.0 && v < 1.3 {
            // It never sees where that goes.
            let at = vec3(-0.15 - 1.15 * v, (1.75 + 3.6 * v - 4.6 * v * v).max(0.02), -0.3);
            let size = 0.50 * smooth(1.3, 1.0, v);
            egg::cap(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(1e-3)), Quat::from_rotation_z(6.0 * v.min(1.05)), at), cam);
        }
    }
}

/// How far down over its eyes the shell is, so many seconds after it has set out.
pub(crate) fn slides(t: f32) -> f32 {
    k!(t; 0.62 0, 0.80 0.9, 0.88 1, 1.95 1, 2.12 -0.06, 2.24 0)
}

/// What happens to somebody that is still growing, every few minutes.
#[derive(Default)]
pub struct Slip {
    side: f32,
}
impl Slip {
    /// It goes for a walk, and suddenly it is night.
    #[optimize(size)]
    fn blind(&self, c: &mut Ctx) -> bool {
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, &[(0.26, Step, 1.5, 0.5), (0.52, Step, 1.6, 0.5), (0.82, Tick, 0.9, 0.7), (0.86, Ga, 1.0, 0.7), (1.30, Bonk, 1.3, 0.6), (1.32, Surprise, 1.0, 0.5), (2.10, Squeak, 1.4, 0.4)]);
        if c.at(1.30) {
            c.soft.slam(vec3(0.5 * s, 0.0, 0.0));
            c.fx.pop(Bit::Star, vec2(0.75 * s, 1.3), c.rng);
        }
        if c.at(2.45) {
            grow::tell(c, "body.small");
        }
        let p = &mut *c.pose;
        steps(p, t, s);
        p.at.x += s * k!(t; 0.05 0, 0.28 0.10, 0.54 0.20, 0.95 0.20, 1.30 0.36, 1.45 0.24, 2.6 0.24, 3.0 0);
        p.yaw += 0.30 * s * hold(t, 1.9, 0.2, 0.3);
        let dark = smooth(0.80, 0.90, t) * smooth(2.10, 1.95, t);
        p.curious *= 1.0 - dark;
        mien::STARTLED.on(p, dark);
        // Its wings feel for what is there.
        let feels = dark * smooth(1.75, 1.60, t);
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            p.wing[i].raise += (0.9 + 0.35 * m * osc(t, 3.0)) * feels;
            p.wing[i].swing += 0.6 * feels;
        }
        p.roll -= 0.10 * s * bump((t - 1.28) / 0.35);
        // Up with it.
        let up = smooth(1.70, 1.92, t) * smooth(2.45, 2.25, t);
        p.wing.iter_mut().for_each(|w| w.raise += 1.9 * up);
        p.head.x += 0.16 * up;
        p.squash *= 1.0 + 0.04 * up;
        mien::SMUG.looking(0.8 * s, 0.4).on(p, smooth(2.2, 2.4, t) * smooth(3.9, 3.6, t));
        t > 4.0
    }
    /// Its left foot is on its right one. It was going to look at that spot there anyhow.
    #[optimize(size)]
    fn trips(&self, c: &mut Ctx) -> bool {
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, &[(0.26, Step, 1.0, 0.6), (0.52, Step, 1.1, 0.6), (0.60, Trip, 1.2, 0.35), (0.74, Surprise, 1.0, 0.5), (2.05, Chuckle, 1.0, 0.5)]);
        if c.at(1.70) {
            grow::tell(c, "body.lanky");
        }
        let p = &mut *c.pose;
        let i = usize::from(s > 0.0);
        steps(p, t, s);
        p.at.x += s * k!(t; 0.05 0, 0.28 0.12, 0.54 0.22, 3.0 0.22, 3.5 0);
        let on = smooth(0.40, 0.54, t) * smooth(3.1, 2.9, t);
        p.foot[i].at += vec3(0.34 * s, 0.09, 0.14) * on;
        let falls = k!(t; 0.56 0, 0.80 1.2, 0.95 0.85, 1.1 1, 2.80 1, 3.05 0);
        p.lean.x -= 0.20 * falls;
        p.head.x -= 0.22 * falls;
        p.hips.z += 0.08 * falls;
        let flails = hold(t - 0.60, 0.75, 0.06, 0.25);
        p.wing[0].raise += (1.0 + 0.5 * osc(t, 6.0)) * flails;
        p.wing[1].raise += (1.0 - 0.5 * osc(t, 6.0)) * flails;
        mien::STARTLED.on(p, flails);
        let looks = smooth(1.30, 1.45, t) * smooth(3.0, 2.8, t);
        mien::SQUINT.looking(0.5 * s, -1.0).on(p, looks);
        p.curious *= 1.0 - looks;
        // Its wings on its back: very interesting.
        p.wing.iter_mut().for_each(|w| w.swing -= 0.8 * looks);
        p.head.z += 0.12 * s * osc(t, 0.7) * looks;
        // Has anybody seen that?
        let glance = hold(t - 2.15, 0.45, 0.08, 0.10);
        p.face.look[0] -= 1.2 * s * glance;
        p.face.look[1] += 1.2 * glance;
        t > 3.9
    }
}
/// Two steps that way.
fn steps(p: &mut Pose, t: f32, s: f32) {
    for (i, at) in [(usize::from(s < 0.0), 0.05), (usize::from(s > 0.0), 0.30)] {
        let up = bump((t - at) / 0.24);
        p.foot[i].at.y += 0.13 * up;
        p.foot[i].pitch += 0.25 * up;
        p.roll += [0.05, -0.05][i] * up;
    }
}
impl Act for Slip {
    fn name(&self) -> &'static str {
        SLIP
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.side(1.2, 0.8);
        }
        let over = if c.memory.grow.stage() == Stage::Fluff { self.blind(c) } else { self.trips(c) };
        if over { Flow::Done } else { Flow::Stay }
    }
}

/// The shell comes sliding back; it puts it on; nothing has happened.
#[derive(Default)]
pub struct Cap {
    t: f32,
    side: f32,
    /// How large the shell is still when it is cut short.
    left: f32,
}
const TOSS: f32 = 1.55;
/// It is on its head: from there on it belongs to it (grow/body.rs).
pub(crate) const LANDS: f32 = 2.15;
impl Act for Cap {
    fn name(&self) -> &'static str {
        CAP
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            (self.side, self.left) = (c.side(1.6, 1.0), 1.0);
        }
        self.t = c.t;
        let (t, s) = (c.t, self.side);
        c.score(t - c.dt, t, &[(0.10, Slide, 1.4, 0.35), (TOSS, Whoosh, 1.5, 0.4), (LANDS, Bonk, 1.4, 0.55), (2.75, Hum, 1.3, 0.5)]);
        if c.at(LANDS) {
            c.soft.bounce(-2.2);
        }
        let p = &mut *c.pose;
        // Nobody there? Nobody there.
        let about = hold(t, 1.15, 0.12, 0.15);
        mien::CURIOUS.looking(-s * k!(t; 0 0, 0.15 1, 0.45 1, 0.65 -1, 1.1 -1), 0.0).on(p, about);
        p.head.y -= 0.42 * s * k!(t; 0 0, 0.15 1, 0.45 1, 0.65 -1, 1.05 -1, 1.2 0);
        // Down with its beak, and up it goes.
        let down = smooth(1.05, 1.35, t) * smooth(TOSS + 0.10, TOSS - 0.04, t);
        p.yaw += 0.75 * s * smooth(1.0, 1.25, t) * smooth(1.9, 1.65, t);
        p.lean.x -= 0.50 * down;
        p.head.x -= 0.55 * down;
        p.hips.y -= 0.03 * down;
        p.beak = p.beak.max(0.30 * hold(t - 1.2, 0.40, 0.08, 0.05));
        let flies = smooth(TOSS, TOSS + 0.12, t) * smooth(LANDS + 0.03, LANDS - 0.05, t);
        p.head.x += 0.24 * flies;
        p.face.look[1] += 0.9 * flies;
        p.wing.iter_mut().for_each(|w| w.raise += 0.5 * flies);
        p.curious *= 1.0 - down.max(flies);
        // What are you looking at?
        let calm = smooth(LANDS + 0.1, LANDS + 0.3, t) * smooth(3.9, 3.6, t);
        mien::SMUG.looking(-0.9 * s, 0.6).on(p, calm);
        p.head.x += 0.10 * calm;
        p.head.y -= 0.16 * s * calm;
        if t > 4.0 { Flow::Done } else { Flow::Stay }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn pack(&mut self, dt: f32) -> bool {
        glide(&mut self.left, 0.0, 0.05, dt);
        self.t < LANDS && self.left > 0.03
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let (t, s) = (self.t, self.side);
        if s == 0.0 || t >= LANDS {
            return;
        }
        // It comes in little hops.
        let far = k!(t; 0 1.75, 0.85 0.72);
        let hops = 0.10 * (osc(t, 1.75)).abs() * smooth(0.86, 0.75, t);
        let lies = vec3(far * s, 0.02 + hops, 0.34);
        let on = body::sits(rig, 0.0);
        let u = ((t - TOSS) / (LANDS - TOSS)).clamp(0.0, 1.0);
        let at = lies.lerp(on.translation.into(), u) + vec3(0.9 * s, 3.4, 1.6) * (u * (1.0 - u));
        let turn = Quat::from_rotation_z(0.14 * osc(t, 1.75) * smooth(0.9, 0.7, t) + s * TAU * u).slerp(Quat::from_mat3a(&on.matrix3), smooth(0.75, 1.0, u));
        let size = body::CAP * smooth(0.0, 0.2, t).max(1e-3) * self.left;
        egg::cap(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at), cam);
    }
}

pub(crate) fn by_name(name: &str) -> Option<Box<dyn Act>> {
    Some(match name {
        NAME => Box::new(Molt::from(0.0)),
        SLIP => Box::new(Slip::default()),
        CAP => Box::new(Cap::default()),
        _ => return None,
    })
}

/// It has nothing else to do, and somebody is there (`grow::due`). While `Grow::young`: `up` has reached LANKY or GROWN, and `stage` has
/// not. Only the act itself moves `stage` (and at the end `young`): photograph, diary and shell follow from that by themselves.
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (g, look) = (&p.memory.grow, &mut p.looks.body);
    if !body::READY || g.stage() == Stage::Grown || look.wait > 0.0 {
        return None;
    }
    look.wait = p.rng.range(380.0, 600.0);
    by_name(if ripe(g) { NAME } else if look.lost && g.stage() == Stage::Fluff { CAP } else { SLIP })
}
