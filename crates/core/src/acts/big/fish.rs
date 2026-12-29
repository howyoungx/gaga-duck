//! It dives for fish. The fish has just gone out. (Behind you!)
use super::{sized, Set, Take, Things};
use crate::acts::keys::{k, osc};
use crate::acts::pond::{Pond, DIVE};
use crate::acts::{gesture, Act, Ctx, Flow};
use crate::canvas::Canvas;
use crate::mien;
use crate::props::food::Food;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{bump, hold, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// From here to there, times the side, and so high; before the duck or behind it; when, and for how long.
struct Leap {
    x: [f32; 2],
    high: f32,
    z: f32,
    at: f32,
    len: f32,
}
/// Over what is left of the duck; back, against its foot; and right over its head.
const LEAPS: [Leap; 3] = [
    Leap { x: [-0.58, 0.56], high: 1.75, z: 0.62, at: 1.70, len: 0.95 },
    Leap { x: [0.56, -0.58], high: 1.42, z: 0.62, at: 2.95, len: 0.75 },
    Leap { x: [0.78, -0.78], high: 2.62, z: -0.62, at: 6.75, len: 1.15 },
];
/// The duck is out of the water. No fish today. What was that? Not there. Not there, either.
const OUT: f32 = 5.25;
const NONE: f32 = 5.85;
const UP: f32 = 7.35;
const THERE: f32 = 8.05;
const HERE: f32 = 8.95;
const US: f32 = 9.60;
const END: f32 = 10.7;
/// Who is looking out of the water meanwhile, on the other side?
const PEEPS: f32 = 8.25;
const HIDES: f32 = 8.98;
/// What is heard besides the dive (`Ctx::score`): the fish, out and in, three times; a foot in between; none; what was that?
/// And it looks out of the water, and is gone.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (1.79, Plop, 1.35, 0.80), (2.58, Plop, 1.05, 0.80), (3.03, Plop, 1.45, 0.80), (3.32, DuangFoot, 1.35, 0.35), (3.65, Plop, 1.10, 0.80), (NONE + 0.05, Sigh, 1.0, 0.70),
    (6.87, Plop, 1.25, 0.90), (UP, Surprise, 1.25, 0.55), (7.82, Plop, 0.95, 0.90), (PEEPS + 0.05, Plop, 1.7, 0.50), (HIDES + 0.05, Plop, 1.4, 0.50),
];
/// It is the little fish from the menu.
const KIND: usize = 5;
const LARGE: f32 = 1.55;

pub struct Fish {
    fish: Food,
    pond: Pond,
    take: Take,
    set: Set,
    things: Things,
}

impl Default for Fish {
    fn default() -> Self {
        Fish { fish: Food::new(KIND), pond: Pond::default(), take: Take::default(), set: Set::default(), things: Things::default() }
    }
}

impl Leap {
    fn on(&self, u: f32, s: f32) -> Vec3 {
        vec3(s * (self.x[0] + (self.x[1] - self.x[0]) * u), 4.0 * (self.high + 0.45) * u * (1.0 - u) - 0.45, self.z)
    }
}

impl Fish {
    /// How far beside that a leap goes: with the pond, wherever that is; but the last time over the duck, on its own spot again.
    fn off(&self, l: &Leap) -> Vec2 {
        if l.z > 0.0 { self.pond.off } else { Vec2::ZERO }
    }
    /// Where the fish is, if it can be seen; and how high the water is there.
    fn leaps(&self) -> Option<(Affine3A, f32)> {
        let (t, s) = (self.pond.t, self.take.side);
        for l in &LEAPS {
            let u = (t - l.at) / l.len;
            if (0.0..=1.0).contains(&u) {
                // Nose first. (At rest it looks to the left.)
                let (at, way, off) = (l.on(u, s), l.on(u + 0.01, s) - l.on(u - 0.01, s), self.off(l));
                let lift = way.y.atan2(way.x.abs());
                let turn = if way.x > 0.0 { Quat::from_rotation_z(lift) * Quat::from_rotation_y(PI) } else { Quat::from_rotation_z(-lift) };
                let wags = Quat::from_rotation_y(0.35 * osc(t, 6.0));
                return Some((sized(Affine3A::from_rotation_translation(turn * wags, at + off.extend(0.0)), LARGE), off.y));
            }
        }
        // Only its head, to see what the duck is doing. (The nearer the shore is to the feet of that, the further away from them.)
        let out = hold(t - PEEPS, HIDES - PEEPS + 0.12, 0.20, 0.12);
        (out > 0.02).then(|| {
            let turn = Quat::from_rotation_z(-0.16 * s + 0.05 * osc(t, 1.6)) * Quat::from_rotation_y(if s > 0.0 { 0.0 } else { PI }) * Quat::from_rotation_z(-PI * 0.5);
            let off = vec2(0.36 * s, 0.40) * self.pond.off.y;
            (sized(Affine3A::from_rotation_translation(turn, vec3(0.62 * s, 0.50 * out - 0.40, 0.40) + off.extend(0.0)), LARGE), off.y)
        })
    }
    /// Where it goes into the water, half as wide as that is, and how much of a brim it has there: next to none while it is just coming up.
    fn dips(&self) -> Option<(Vec3, f32, f32)> {
        let (place, water) = self.leaps()?;
        let p = place.translation;
        let up = p.y - water;
        (up < 0.4).then_some((vec3(p.x, water, p.z), 0.24, smooth(0.40, 0.22, up.abs())))
    }
}

impl Act for Fish {
    fn name(&self) -> &'static str {
        "upend"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn casts(&self) -> bool {
        self.pond.open == 0.0
    }
    fn pack(&mut self, dt: f32) -> bool {
        // (Not `||`: both of them.)
        self.things.pack(dt) | self.pond.pack(dt)
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.set.ready(c, &mut self.take, 1.6, 1.5) {
            return Flow::Stay;
        }
        let (t, before, s) = self.take.roll(c);
        let at = |x: f32| t >= x && before < x;
        // The dive that everybody knows; only that it comes up with nothing in its beak.
        gesture::pose("upend", c.pose, t.min(6.4), s);
        self.pond.dive(c, t, k!(t; 0.5 0, 0.85 1, 10.0 1, 10.6 0));
        let p = &mut *c.pose;
        p.beak = 0.0;
        p.curious = smooth(END - 0.4, END, t);

        // None at all.
        let none = hold(t - NONE, UP - NONE - 0.15, 0.20, 0.10);
        mien::RESIGNED.on(p, none);
        for w in &mut p.wing {
            w.raise += 0.45 * hold(t - NONE - 0.15, 0.80, 0.14, 0.25);
        }
        p.squash -= 0.05 * hold(t - NONE - 0.05, 0.95, 0.15, 0.3);
        p.head.z += 0.09 * s * none;

        // Something has touched its curl. It looks up; there, where it has gone; and then at the other side.
        let up = hold(t - UP, THERE - UP + 0.05, 0.07, 0.12);
        mien::STARTLED.strong(0.8).looking(0.0, 1.0).on(p, up);
        p.head.x += 0.26 * up;
        p.squash += 0.05 * up;
        p.at.y += 0.07 * bump(part(UP, UP + 0.24, t));
        for (a, end, m) in [(THERE, HERE, -s), (HERE, US, s)] {
            let looks = hold(t - a, end - a + 0.10, 0.14, 0.14);
            mien::SURPRISED.shut().strong(0.8).looking(0.75 * m, -0.6).on(p, looks);
            p.yaw += 0.30 * m * looks;
            p.head += vec3(-0.20, 0.42 * m, -0.05 * m) * looks;
            p.lean.z -= 0.07 * m * looks;
        }
        // Did you see anything?
        mien::SPEECHLESS.on(p, hold(t - US - 0.08, 0.85, 0.06, 0.2));

        c.score(before, t, DIVE);
        for x in [0.93, 4.86] {
            if at(x) {
                self.pond.splash(c);
            }
        }
        c.score(before, t, SCORE);
        // Drops wherever something goes in or comes out.
        for l in &LEAPS {
            for u in [0.10, 0.93] {
                if at(l.at + u * l.len) {
                    // (Behind the duck that is out again, the water is a little higher than its feet.)
                    let (q, off, low) = (l.on(u, s), self.off(l), self.pond.off.y * if l.z > 0.0 { 1.0 } else { 0.40 });
                    for i in 0..3 {
                        c.fx.drop(off + vec2(q.x + 0.09 * (i as f32 - 1.0), 0.02 - 0.14 * l.z.signum()), low, c.rng);
                    }
                }
            }
        }
        if at(LEAPS[1].at + 0.5 * LEAPS[1].len) {
            c.soft.kick(Node::FootL, vec3(-0.8 * s, 0.5, 0.0));
            c.soft.kick(Node::FootR, vec3(-0.8 * s, 0.5, 0.0));
        }
        if at(UP - 0.03) {
            c.soft.kick(Node::Tuft, vec3(-2.2 * s, -0.8, 0.0));
        }
        if at(OUT - 0.03) {
            c.soft.bounce(-2.0);
            c.soft.kick(Node::Belly, vec3(0.0, -1.0, 0.0));
        }
        if t <= END {
            return Flow::Stay;
        }
        match self.set.over(c) {
            Flow::Done => gesture::by_name("shake").map_or(Flow::Done, Flow::Then),
            home => home,
        }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if let Some((place, _)) = self.leaps() {
            self.fish.draw(rig, &self.things.put(0, place), 0.0, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.pond.front(c, cam, self.dips());
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.pond.air(c, cam);
    }
}

