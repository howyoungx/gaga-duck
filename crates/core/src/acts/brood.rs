//! Quiet company: it sits on an egg, for a friend, for as long as people have asked for, and does not stir. It neither
//! walks nor talks, and makes no sound; but it can be pinched like ever. When the time is up something moves in the egg.
//!
//! `Ctx::brooding` says how long: the egg opens when that is gone after it has come down to nothing. Gone long before
//! that, people need the duck for something else, and it puts the egg away.
use super::big::{between, fetch, held, near, shifted, sized, Things, FETCH};
use super::keys::{k, osc, wig};
use super::{Act, Ctx, Flow, Room};
use crate::fx::Bit;
use crate::hand::LIFT;
use crate::lines::Say;
use crate::mien;
use crate::mood::Care;
use crate::pose::Pose;
use crate::props::toys;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// The beginning: it brings an egg, puts it down, goes round and round like a dog in its basket, jumps, sits down on it.
/// Oh! Is it broken? It is not. It makes itself at home.
const DOWN: f32 = 2.7;
const ROUND: f32 = 3.2;
const JUMP: f32 = 5.2;
const PLOP: f32 = 5.7;
const OH: f32 = 6.1;
const SNUG: f32 = 8.0;
const SITS: f32 = 10.2;

/// The end, when the time is up: it feels something; is off it; the egg cracks, and opens; it stares; helps itself.
const STIRS: [f32; 3] = [0.3, 1.2, 1.75];
const OFF: f32 = 1.95;
const CRACKS: [f32; 3] = [3.3, 4.0, 4.5];
const OPEN: f32 = 5.2;
/// What is in it jumps out of it, so high, and falls back, so many seconds later.
const LEAP: f32 = 0.60;
const POPS: f32 = 0.90;
const BACK: f32 = 8.2;
const TAKE: f32 = 9.2;
/// It holds the grain out to people, so long; if nobody takes it, it eats it.
const OFFER: f32 = 10.6;
const WAITS: f32 = 6.0;
/// Eating, from here to the end.
const EATS: f32 = 3.6;
/// Another egg in the egg: it is put away for the next time.
const ANOTHER: f32 = 9.5;

/// Called off: it gets up, takes the egg, and turns round with it. Gone.
const GONE: f32 = 3.65;

/// Where the egg is: under it; before it, where it can reach it.
const UNDER: f32 = 0.58;
const BEFORE: f32 = 0.95;
/// So far to the side it jumps off.
const ASIDE: f32 = 0.95;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Part {
    #[default]
    Settle,
    Sit,
    Hatch,
    /// People need it for something else: the egg is put away with care.
    Put,
}

/// Little things while it sits, and how long they take: it listens at the egg, puts it straight, warms the other side of
/// it, nods off, keeps watch, rocks it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Small {
    Listen,
    Straight,
    Warm,
    Nod,
    Watch,
    Rock,
}
const SMALL: [(&str, Small, f32); 6] = [
    ("listen", Small::Listen, 4.6),
    ("straight", Small::Straight, 4.0),
    ("warm", Small::Warm, 3.4),
    ("nod", Small::Nod, 6.6),
    ("watch", Small::Watch, 3.6),
    ("rock", Small::Rock, 5.0),
];

/// What becomes of the grain of corn that is in the egg. Now and then there is another egg in it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum End {
    #[default]
    Give,
    Eat,
    Egg,
}

#[derive(Default)]
pub struct Brood {
    part: Part,
    /// Seconds in this part.
    t: f32,
    side: f32,
    /// So many seconds were left when it was last told. For the studio, where nobody tells it: until when (unix seconds),
    /// and how long before its time that is.
    left: f64,
    own: Option<f64>,
    early: f64,
    /// The time is up already, while it is still making itself at home: then the egg opens, before anything else begins.
    over: bool,
    /// It has only been away for a meal or a game: no ceremonies.
    back: bool,
    /// The little thing it does, since when; how long until the next one; the very first one.
    small: Option<(Small, f32)>,
    wait: f32,
    first: Option<usize>,
    /// Seconds since it was last pinched, how often it was, since when it has not spoken of it.
    poked: f32,
    pokes: u32,
    spoke: f32,
    /// Somebody pulls it along with its egg.
    pulled: bool,
    end: End,
    /// Seconds since people have taken the grain; since it eats it.
    given: Option<f32>,
    eats: Option<f32>,
    /// The egg lies with its tip to this side; how far it has slipped aside, how far it has rolled.
    lies: f32,
    slip: Vec2,
    /// It is in its wings, or out.
    egg: bool,
    /// After a leap from one part to another: from this pose, since so many seconds.
    from: Option<(Pose, f32)>,
    last: Option<Pose>,
    things: Things,
}

impl Brood {
    pub fn new() -> Self {
        Brood { poked: f32::MAX, spoke: f32::MAX, wait: 14.0, ..Brood::default() }
    }
    /// Something people wanted has come between, a meal or a game: it goes on.
    pub fn again() -> Self {
        Brood { back: true, ..Brood::new() }
    }
    /// For the studio, where nobody tells it how long: so many seconds; then how it ends ("eat", "egg"; "off": before
    /// its time), how it begins ("back") or the first little thing it does.
    pub fn lasting(with: &str) -> Self {
        let (secs, word) = with.split_once(':').unwrap_or((with, ""));
        let end = match word {
            "eat" => End::Eat,
            "egg" => End::Egg,
            _ => End::Give,
        };
        let small = SMALL.iter().position(|m| m.0 == word);
        let wait = if small.is_some() { 0.5 } else { 14.0 };
        Brood { own: Some(secs.parse().unwrap_or(20.0)), early: if word == "off" { 600.0 } else { 0.0 }, back: word == "back", end, first: small, wait, ..Brood::new() }
    }
    fn go(&mut self, part: Part) {
        (self.part, self.t) = (part, 0.0);
        self.from = self.last.map(|p| (p, 0.0));
        (self.small, self.poked) = (None, f32::MAX);
    }
    /// Called off before it sits: the way back, from wherever it is.
    fn leave(&mut self) {
        let t = self.t;
        self.go(Part::Put);
        self.t = if t < FETCH { GONE - t } else if t < DOWN - 0.45 { GONE - FETCH } else if t < JUMP { 0.65 } else { 0.0 };
    }

    /// It has put the egg down, and sits down on it.
    fn settle(&mut self, p: &mut Pose, s: f32) {
        let t = self.t;
        self.egg = fetch(p, t, s);
        p.curious = smooth(0.4, 0.0, t);
        hug(p, smooth(0.40, 0.55, t) * smooth(DOWN, DOWN - 0.35, t));
        loves(p, t - 1.15, s);
        bends(p, hold(t - DOWN + 0.55, 1.05, 0.5, 0.4));

        // Round and round, with small steps.
        let steps = hold(t - ROUND, JUMP - ROUND, 0.2, 0.2);
        p.yaw += s * 2.0 * TAU * smooth(ROUND, JUMP - 0.1, t);
        p.lean.z += 0.05 * osc(t, 3.0) * steps;
        p.head.x -= 0.14 * steps;
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at.y += 0.07 * (m * osc(t, 3.0)).max(0.0) * steps;
        }
        p.at.y += 0.025 * osc(t, 3.0).abs() * steps;
        p.tail.x += 0.5 * osc(t, 3.0) * steps;

        // Up, and down on it; it fits itself to it, this way and that.
        let u = part(JUMP, PLOP, t);
        p.at.y += 0.50 * 4.0 * u * (1.0 - u);
        p.squash += k!(t; 5.02 0, 5.18 -0.10, 5.3 0.05, 5.65 0.05, 5.76 -0.12, 5.98 0.05, 6.2 0);
        flaps(p, 1.3 * bump(u));
        sits(p, smooth(PLOP - 0.15, PLOP + 0.05, t));
        // It has sat down on an egg. It dares not breathe. It lifts itself, and looks.
        let oh = hold(t - OH, SNUG - OH, 0.06, 0.3);
        let look = hold(t - OH - 0.75, 0.95, 0.22, 0.20);
        mien::SURPRISED.strong(0.7).under(p, oh * (1.0 - 0.5 * look));
        p.face.look = [0.0, -0.9 * look];
        p.hips.y += 0.09 * look;
        p.lean.x -= 0.10 * look;
        p.head += vec3(-0.34, 0.0, 0.10 * s) * look;
        flaps(p, 0.30 * oh);
        // Phew.
        let snug = hold(t - SNUG, 1.1, 0.12, 0.25);
        p.lean.z += 0.085 * osc(t - SNUG, 2.4) * snug;
        p.hips.x += 0.030 * osc(t - SNUG, 2.4) * snug;
        flaps(p, 0.25 * snug);
        let aah = hold(t - SNUG + 0.05, 1.9, 0.2, 0.35);
        laughs(p, aah);
        p.squash -= 0.02 * aah;
        p.face.smile += 0.5 * aah;
        p.life *= smooth(0.0, 0.3, t) * smooth(DOWN, DOWN + 0.2, t);
    }

    /// Something small that it does by the way. Returns how the egg is moved by it: aside, and how it leans.
    fn little(p: &mut Pose, what: Small, u: f32, s: f32) -> Vec2 {
        match what {
            Small::Listen => {
                // Its cheek on the shell. There! It has knocked.
                let down = k!(u; 0 0, 0.6 1, 3.3 1, 3.9 0);
                p.lean += vec3(-0.16, 0.0, -0.05 * s) * down;
                p.head += vec3(-0.50, 0.10 * s, 0.42 * s) * down;
                p.crane.y -= 0.06 * down;
                p.squash -= 0.05 * down;
                p.life *= 1.0 - down;
                let oh = hold(u - 1.9, 0.55, 0.04, 0.2);
                mien::SURPRISED.strong(0.7).under(p, oh);
                p.face.look = [-0.7 * s * down * (1.0 - oh), 0.6 * down * (1.0 - oh)];
                p.squash += 0.03 * oh;
                let glad = hold(u - 2.45, 1.7, 0.15, 0.4);
                laughs(p, glad);
                p.face.smile += 0.5 * glad;
                p.tail.x += 0.6 * wig(u, 5.0, 2.5, 3.4);
                vec2(0.0, 0.10 * wig(u, 5.0, 1.8, 2.3))
            }
            Small::Straight => {
                // It has rolled aside. Tut. Down with the beak, and back you go.
                let away = k!(u; 0 0, 1.0 1, 1.95 1, 2.35 -0.22, 2.62 0.07, 2.85 0);
                let sees = hold(u - 0.75, 0.9, 0.2, 0.3);
                p.head += vec3(-0.24, 0.24 * s, -0.12 * s) * sees;
                let down = k!(u; 1.35 0, 1.75 1, 2.5 1, 3.0 0);
                let push = k!(u; 1.35 0, 1.8 1, 1.92 1.15, 2.3 -0.8, 2.6 -0.6, 3 0);
                p.lean += vec3(-0.15, 0.0, 0.0) * down;
                p.head += vec3(-0.48, 0.30 * s * push, 0.16 * s * push) * down;
                p.hips.x += 0.05 * s * push * down;
                p.squash -= 0.04 * down;
                p.face.look = [0.5 * s * sees, -0.9 * sees.max(down)];
                p.head.x -= 0.12 * hold(u - 3.15, 0.4, 0.14, 0.22);
                p.face.smile += 0.4 * hold(u - 3.0, 1.0, 0.1, 0.4);
                vec2(0.15, -0.55) * away * s
            }
            Small::Warm => {
                // Up a little, over, and down again: now the other side gets warm.
                let up = bump(part(0.35, 0.75, u)) + bump(part(1.35, 1.75, u));
                p.hips.y += 0.07 * up;
                p.squash += 0.05 * up - 0.05 * (bump(part(0.72, 1.0, u)) + bump(part(1.72, 2.0, u)));
                p.lean.z += 0.10 * s * k!(u; 0 0, 0.55 1, 1.2 1, 1.55 -1, 2.3 -1, 3 0);
                p.hips.x -= 0.03 * s * k!(u; 0 0, 0.55 1, 1.2 1, 1.55 -1, 2.3 -1, 3 0);
                flaps(p, 0.22 * up);
                p.head.z -= 0.07 * s * k!(u; 0.1 0, 0.65 1, 1.3 1, 1.65 -1, 2.4 -1, 3.1 0);
                let calm = hold(u - 2.2, 1.1, 0.2, 0.3);
                laughs(p, calm);
                Vec2::ZERO
            }
            Small::Nod => {
                // Very quiet work. Asleep? No!
                let sink = k!(u; 0.6 0, 1.6 0.35, 2.0 0.15, 3.4 1, 4.1 1.15, 4.24 -0.25, 4.6 0);
                shuts(p, k!(u; 0 0, 1.2 0.45, 1.6 1, 1.9 1, 2.05 0.35, 2.9 0.6, 3.3 1, 4.12 1, 4.18 0));
                p.head.x -= 0.24 * sink;
                p.crane.y -= 0.03 * sink.max(0.0);
                p.squash -= 0.02 * sink;
                p.life *= 1.0 - hold(u - 1.0, 4.2, 0.6, 0.6);
                let up = hold(u - 4.16, 1.0, 0.04, 0.3);
                mien::SURPRISED.under(p, up);
                // Is it still there? It is.
                let look = hold(u - 4.75, 0.95, 0.15, 0.25);
                p.head.x -= 0.26 * look;
                p.face.look[1] -= 0.9 * look;
                laughs(p, hold(u - 5.6, 0.9, 0.15, 0.35));
                Vec2::ZERO
            }
            Small::Watch => {
                // Nobody comes near this egg.
                let turn = k!(u; 0 0, 0.35 1, 1.2 1, 1.6 -1, 2.5 -1, 2.95 0);
                let on = hold(u, 3.1, 0.2, 0.3);
                p.head.y += 0.42 * turn * s;
                p.face.look[0] = 0.8 * turn * s;
                p.crane.y += 0.025 * on;
                mien::HUFFY.strong(0.6).under(p, on);
                p.head.x -= 0.10 * hold(u - 2.95, 0.4, 0.14, 0.22);
                Vec2::ZERO
            }
            Small::Rock => {
                // A lullaby that only the two of them can hear.
                let on = hold(u, 4.9, 0.6, 0.8);
                let sway = osc(u, 0.62) * on * s;
                p.lean.z += 0.11 * sway;
                p.hips.x -= 0.05 * sway;
                p.head.z += 0.13 * osc(u - 0.16, 0.62) * on * s;
                p.tail.x += 0.4 * sway;
                shuts(p, smooth(0.5, 0.9, u) * smooth(4.7, 4.3, u));
                p.face.smile += 0.5 * on;
                vec2(-0.06, 0.30) * sway
            }
        }
    }

    /// Fingers were on it. It bounces off the egg, and is back at once, with both wings around it.
    fn guards(&self, p: &mut Pose) {
        let u = self.poked;
        if u > 2.4 {
            return;
        }
        // Up it goes - and back down on it, quick.
        let v = part(0.0, 0.34, u);
        p.at.y += 0.26 * 4.0 * v * (1.0 - v);
        flaps(p, 0.9 * bump(v));
        p.squash += k!(u; 0 0, 0.10 0.06, 0.3 0.02, 0.42 -0.12, 0.62 0.03, 0.8 0);
        let on = hold(u - 0.26, 2.0, 0.14, 0.5);
        for w in &mut p.wing {
            w.swing += 0.75 * on;
            w.raise += 0.10 * on;
        }
        let wide = hold(u, 0.62, 0.03, 0.15);
        mien::SURPRISED.under(p, wide);
        mien::HUFFY.strong(0.7).under(p, on * (1.0 - wide));
        p.head.x -= 0.08 * on;
        p.crane.y -= 0.03 * on;
        p.curious = p.curious.max(on);
    }

    /// The time is up. It feels something under it.
    fn hatch(&mut self, c: &mut Ctx, before: f32, s: f32) -> Flow {
        let t = self.t;
        let at = |x: f32| t >= x && before < x;
        let p = &mut *c.pose;
        // The side of the egg on which it stands afterwards.
        let off = smooth(OFF, OFF + 0.38, t);
        let back = smooth(BACK, BACK + 0.42, t);
        sits(p, 1.0 - smooth(OFF - 0.05, OFF + 0.10, t));
        p.curious = 0.0;
        for a in STIRS {
            let v = t - a;
            p.hips.y += 0.05 * bump(part(0.0, 0.20, v));
            p.squash += 0.025 * wig(v, 6.0, 0.0, 0.4);
        }
        // The egg stands up. There is no room for the two of them.
        let up = 0.16 * hold(t - STIRS[2], 0.45, 0.16, 0.15);
        p.hips.y += up;
        p.foot.iter_mut().for_each(|f| f.at += Rig::just(Vec3::Y * up));
        let oh = hold(t - STIRS[0], OFF - STIRS[0] + 0.5, 0.05, 0.3);
        mien::SURPRISED.strong(0.6).under(p, oh);
        p.face.look = [0.8 * s * k!(t; 0.45 0, 0.55 1, 0.85 1, 0.95 -1, 1.2 -1, 1.3 0), -0.9 * hold(t - 1.35, 0.6, 0.08, 0.1)];
        p.head.x -= 0.22 * hold(t - 1.35, 0.6, 0.12, 0.15);

        // Off! And then nearer again, bit by bit. It ducks at every crack.
        let hop = |a: f32, len: f32| {
            let v = part(a, a + len, t);
            4.0 * v * (1.0 - v)
        };
        p.at += vec2(-ASIDE * s * (off - back), 0.42 * hop(OFF, 0.38) + 0.30 * hop(BACK, 0.42));
        flaps(p, 1.2 * hop(OFF, 0.38) + 0.8 * hop(BACK, 0.42));
        for a in [OFF, BACK] {
            p.squash += k!(t - a; -0.14 0, -0.02 -0.08, 0.12 0.05, 0.34 0.02, 0.45 -0.09, 0.66 0.03, 0.85 0);
        }
        let there = off * (1.0 - back);
        let near_it = there * smooth(OFF + 0.6, OPEN, t);
        p.yaw += 0.62 * s * there;
        p.head.y += 0.22 * s * there;
        p.lean.x -= 0.10 * near_it;
        p.crane.z += 0.07 * near_it;
        p.head.x -= 0.16 * there;
        p.face.look[0] += 0.4 * s * there;
        p.face.look[1] -= 0.55 * there;
        for a in CRACKS.into_iter().chain([OPEN]) {
            let duck = hold(t - a, 0.55, 0.05, 0.35);
            p.squash -= 0.07 * duck;
            p.crane.z -= 0.08 * duck;
            p.head.x += 0.10 * duck;
            flaps(p, 0.45 * duck);
            for e in &mut p.face.eye {
                e.upper -= 0.20 * duck;
                e.lower -= 0.35 * duck;
            }
        }

        // Out with it: corn?
        let v = part(0.10, POPS + 0.06, t - OPEN);
        p.head.x += 0.34 * 4.0 * v * (1.0 - v);
        p.face.look[1] += 0.9 * 4.0 * v * (1.0 - v);
        let stare = hold(t - OPEN - 0.1, BACK - OPEN - 0.1, 0.10, 0.15);
        mien::SURPRISED.under(p, stare);
        p.life *= 1.0 - smooth(0.0, 0.2, t);
        for a in [OPEN + 1.35, OPEN + 1.80] {
            shuts(p, hold(t - a, 0.24, 0.07, 0.12));
        }
        p.head.z += 0.16 * s * k!(t - OPEN; 1.0 0, 1.35 1, 2.2 1, 2.6 0);
        // To us: do you see that?
        let us = hold(t - OPEN - 2.10, 0.75, 0.08, 0.10);
        p.yaw -= 0.42 * s * us;
        p.head.y -= 0.22 * s * us;
        p.face.look[0] -= 0.4 * s * us;
        p.face.look[1] += 0.55 * us;

        for (i, a) in CRACKS.into_iter().enumerate() {
            if at(a) {
                c.sound(Sound::Crack, 1.0 + 0.10 * i as f32, 0.9);
            }
        }
        if at(OFF + 0.40) || at(BACK + 0.42) {
            c.soft.bounce(-0.9);
            c.sound(Sound::Step, 1.0, 0.8);
        }
        // What is in there? It rattles. (And bursts open 0.24 s after the sound of that begins.)
        c.score(before, t, &[(STIRS[1], Sound::Kernel, 1.0, 0.8), (OPEN - 0.20, Sound::Hatch, 1.0, 1.0)]);
        if at(OPEN) {
            for x in [-0.12, 0.12] {
                c.fx.pop(Bit::Puff, vec2(x, 0.45), c.rng);
            }
        }
        if at(OPEN + 2.25) && self.end != End::Egg && c.settings.talk && !c.world.hush {
            c.tell(Say::BroodDone);
        }
        match self.end {
            End::Egg => self.another(c, s),
            _ => self.corn(c, before, s),
        }
    }

    /// It takes the grain out of the shell, with great dignity. For you! Or for itself.
    fn corn(&mut self, c: &mut Ctx, before: f32, s: f32) -> Flow {
        let t = self.t;
        let at = |x: f32| t >= x && before < x;
        // It is in its beak.
        if at(OFFER) && self.end == End::Eat {
            self.eats = Some(0.0);
        }
        if at(OFFER + WAITS) && self.given.is_none() {
            self.eats = Some(0.0);
        }
        if let Some(u) = &mut self.eats {
            *u += c.dt;
        }
        if let Some(u) = &mut self.given {
            *u += c.dt;
        }
        let took = c.touches.iter().any(|t| matches!(t, super::Touch::Down(_)));
        if took && self.offers() {
            self.given = Some(0.0);
            c.mood.care(Care::Answer, c.now);
            c.sound(Sound::Ding, 1.0, 0.45);
        }
        let p = &mut *c.pose;
        // Down with the beak into the shell, and up again.
        bends(p, dips(t));
        let held = smooth(TAKE + 0.5, TAKE + 0.9, t);
        if self.end == End::Give {
            // It draws itself up, and bows to you, the grain first.
            let on = held * smooth(0.25, 0.0, self.given.or(self.eats).unwrap_or(0.0));
            let v = t - OFFER;
            let bow = on * back_out(part(-0.10, 0.45, v)) * (1.0 - 0.35 * smooth(1.9, 2.3, v));
            p.squash += 0.04 * on * (1.0 - bow);
            p.lean.x -= 0.34 * bow;
            p.head.x += 0.10 * on * (1.0 - bow);
            for w in &mut p.wing {
                w.raise += 0.45 * bow;
                w.swing -= 0.60 * bow;
            }
            // Solemnly; then one eye looks how it is taken; then both.
            let hope = smooth(1.9, 2.2, v) * on;
            for (e, m) in p.face.eye.iter_mut().zip([s, -s]) {
                let k = on * hold(v + 0.45, if m > 0.0 { 1.75 } else { 2.40 }, 0.16, 0.14);
                e.upper -= 1.0 * k;
                e.lower -= 0.72 * k;
                e.size += 0.07 * hope;
            }
            p.face.look[1] += 0.6 * on * smooth(1.2, 1.4, v);
            p.head.x += 0.14 * hope;
            p.head.z += 0.10 * s * hope * osc(v - 2.0, 0.45);
            p.tail.x += 0.5 * hope * osc(t, 2.2);
            p.face.smile += 0.4 * on;
            p.face.blush += 0.4 * on;
        }
        if let Some(u) = self.given {
            // You have taken it!
            let glad = hold(u, 2.0, 0.12, 0.3);
            laughs(p, glad);
            p.face.smile = p.face.smile.max(glad);
            p.beak += 0.25 * hold(u, 1.2, 0.08, 0.3);
            p.at.y += 0.12 * (bump(part(0.10, 0.42, u)) + bump(part(0.52, 0.84, u)));
            p.squash += 0.04 * wig(u, 3.0, 0.1, 1.2);
            flaps(p, 0.7 * hold(u, 1.0, 0.08, 0.3) * (0.7 + 0.3 * osc(u, 6.0)));
            p.tail.x += 0.8 * wig(u, 5.0, 0.0, 1.8);
            if u - c.dt < 0.12 && u >= 0.12 {
                c.fx.hearts(2, near(c.pose, Node::Head, vec3(0.0, 0.75, 0.0)), c.rng);
            }
            if u > 2.4 {
                return Flow::Done;
            }
        }
        let p = &mut *c.pose;
        if let Some(u) = self.eats {
            // Nobody? Nobody is looking. Up with it - gone.
            let look = k!(u; 0 0, 0.15 1, 0.5 1, 0.65 -1, 1.0 -1, 1.1 0);
            p.face.look[0] += 0.9 * look * s;
            p.head.y += 0.20 * look * s;
            let up = hold(u - 1.15, 0.62, 0.12, 0.15);
            p.head.x += 0.38 * up;
            p.beak += 0.45 * k!(u; 1.12 0, 1.25 1, 1.62 1, 1.72 0);
            let full = smooth(1.62, 1.70, u) * smooth(2.75, 2.55, u);
            p.cheek[(s < 0.0) as usize] += 0.95 * full;
            p.beak += 0.10 * osc(u, 3.4).max(0.0) * full;
            p.squash += 0.012 * osc(u, 3.4) * full;
            // Me? I have not seen any corn.
            let us = hold(u - 1.85, 0.95, 0.06, 0.12);
            for e in &mut p.face.eye {
                e.size += 0.08 * us;
            }
            let innocent = hold(u - 2.1, 0.9, 0.12, 0.2);
            p.face.look[0] -= 0.8 * s * innocent;
            p.face.look[1] += 0.7 * innocent;
            p.head += vec3(0.10, -0.22 * s, 0.0) * innocent;
            if u > 2.65 {
                p.gulp = part(2.65, 3.15, u);
            }
            let glad = hold(u - 2.95, 0.9, 0.12, 0.25);
            laughs(p, glad);
            p.face.smile += 0.6 * glad;
            if u >= 2.65 && u - c.dt < 2.65 {
                c.sound(Sound::Gulp, 1.0, 0.7);
            }
            if u > EATS {
                return Flow::Done;
            }
        }
        Flow::Stay
    }

    /// Another egg. A small one. It looks at us for a long time. Then it puts it away.
    fn another(&mut self, c: &mut Ctx, s: f32) -> Flow {
        let t = self.t;
        let p = &mut *c.pose;
        bends(p, dips(t));
        let u = t - ANOTHER;
        hug(p, smooth(-0.1, 0.35, u) * smooth(1.9 + 0.70, 1.9 + 0.55, u));
        let us = hold(u - 0.4, 1.4, 0.1, 0.1);
        shuts(p, 0.62 * us);
        shuts(p, hold(u - 1.1, 0.22, 0.07, 0.12));
        p.squash -= 0.05 * hold(u - 1.2, 0.9, 0.35, 0.3);
        p.face.smile -= 0.5 * us;
        self.egg = if u > 1.9 { fetch(p, 1.9 + FETCH - u, s) } else { true };
        if u > 1.9 + FETCH { Flow::Done } else { Flow::Stay }
    }

    /// Up again, the egg into its wings, and away with it, to where it is warm.
    fn put(&mut self, p: &mut Pose, s: f32) -> Flow {
        let t = self.t;
        sits(p, smooth(0.35, 0.10, t));
        p.at.y += 0.22 * bump(part(0.08, 0.45, t));
        flaps(p, 0.8 * bump(part(0.05, 0.50, t)));
        p.squash += k!(t; 0 0, 0.07 -0.06, 0.2 0.05, 0.45 -0.08, 0.7 0.02, 0.9 0);
        bends(p, k!(t; 0.65 0, 1.05 1, 1.15 1, 1.6 0));
        hug(p, smooth(1.0, 1.3, t) * smooth(GONE - 0.40, GONE - 0.55, t));
        loves(p, t - 1.6, s);
        p.curious = 0.0;
        self.egg = if t > GONE - FETCH { fetch(p, GONE - t, s) } else { true };
        if t > GONE { Flow::Done } else { Flow::Stay }
    }

    /// It holds the grain out to people.
    fn offers(&self) -> bool {
        self.part == Part::Hatch && self.end == End::Give && self.t > OFFER && self.given.is_none() && self.eats.is_none()
    }

    /// Where the egg is.
    fn place(&self, rig: &Rig) -> Affine3A {
        let t = self.t;
        let lap = held(rig, vec3(0.0, -0.30, 0.26));
        // `down`: 0 it stands, 1 it lies on its side; `roll`: a little further.
        let lies = |z: f32, down: f32, by: Vec2| {
            let (middle, high) = (lerp(0.24, 0.28, down), lerp(0.24, 0.232, down));
            Affine3A::from_translation(vec3(by.x, high, z)) * Affine3A::from_rotation_z(by.y - 1.30 * down * self.lies) * Affine3A::from_translation(-Vec3::Y * middle)
        };
        match self.part {
            Part::Settle => {
                let z = lerp(BEFORE, UNDER, smooth(JUMP + 0.05, PLOP - 0.1, t));
                between(&lap, &lies(z, 1.0, vec2(0.0, 0.16 * wig(t, 2.2, DOWN - 0.05, DOWN + 0.9))), smooth(DOWN - 0.45, DOWN, t))
            }
            Part::Sit => lies(UNDER, 1.0, self.slip),
            Part::Hatch => {
                // It stirs; it stands up, and stands there swaying.
                let up = back_out(part(STIRS[2], STIRS[2] + 0.30, t));
                let sways: f32 = STIRS.into_iter().chain(CRACKS).map(|a| 0.14 * wig(t - a, 6.0, 0.0, 0.5)).sum();
                lies(lerp(UNDER, BEFORE, smooth(OFF, OFF + 0.8, t)), 1.0 - up, vec2(0.0, sways + 0.16 * wig(t, 1.7, OFF, CRACKS[0])))
            }
            Part::Put => between(&lies(lerp(UNDER, BEFORE, smooth(0.1, 0.5, t)), 1.0, Vec2::ZERO), &lap, smooth(1.10, 1.50, t)),
        }
    }
}

/// On the egg: broad, all its feathers fluffed up, a foot to each side of it. They do not reach the ground.
fn sits(p: &mut Pose, k: f32) {
    p.hips.y += 0.23 * k;
    p.squash *= 1.0 - 0.17 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.17 * m, 0.15, 0.46) * k;
        f.pitch += 1.25 * k;
        f.yaw += 0.45 * k;
    }
    for w in &mut p.wing {
        w.raise += 0.12 * k;
        w.swing += 0.55 * k;
    }
}

/// The egg in both its wings, at its belly.
fn hug(p: &mut Pose, k: f32) {
    for w in &mut p.wing {
        w.raise -= 0.40 * k;
        w.swing += 1.20 * k;
    }
}

/// Its cheek against the egg, for a second.
fn loves(p: &mut Pose, u: f32, s: f32) {
    let on = hold(u, 0.95, 0.22, 0.25);
    p.head += vec3(-0.20, 0.0, (0.18 + 0.05 * osc(u, 2.0)) * s) * on;
    p.lean.z += 0.03 * s * osc(u, 1.0) * on;
    laughs(p, on);
    p.face.smile += 0.5 * on;
    p.face.blush += 0.3 * on;
}

/// Down to the shell and up again, at `TAKE`.
fn dips(t: f32) -> f32 {
    k!(t - TAKE; -0.45 0, -0.3 -0.12, 0.02 1.1, 0.15 1.1, 0.7 0)
}

/// Down with the whole body to what stands before it.
fn bends(p: &mut Pose, k: f32) {
    p.lean.x -= 0.46 * k;
    p.head.x -= 0.20 * k;
    p.squash -= 0.05 * k.max(0.0);
    p.face.look[1] -= 0.8 * k.clamp(0.0, 1.0);
}

fn flaps(p: &mut Pose, by: f32) {
    p.wing.iter_mut().for_each(|w| w.raise += by);
}

/// The lower lids all the way up. (`keys::grin` forgets what the lids were doing before.)
fn laughs(p: &mut Pose, k: f32) {
    p.face.eye.iter_mut().for_each(|e| e.lower -= 1.74 * k);
}

/// Both lids, a little from above and a little from below.
fn shuts(p: &mut Pose, k: f32) {
    for e in &mut p.face.eye {
        e.upper -= 1.0 * k;
        e.lower -= 0.72 * k;
    }
}

impl Act for Brood {
    fn name(&self) -> &'static str {
        "brood"
    }
    fn firm(&self) -> bool {
        true
    }
    /// Quiet company, maybe with others looking at that screen: no paint on its belly, no stamp on its forehead.
    fn bare(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        self.over || matches!(self.part, Part::Hatch | Part::Put)
    }
    fn room(&self) -> Room {
        match self.part {
            Part::Sit => Room::default(),
            _ => Room { left: 2.05, right: 2.05, up: 3.40, ..Room::default() },
        }
    }
    fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
        self.offers()
    }
    fn voice(&self) -> f32 {
        self.last.map_or(0.0, |p| p.at.x)
    }
    /// Sitting there costs next to nothing.
    fn pace(&self) -> f32 {
        match self.part {
            Part::Sit if self.poked < 2.4 => 60.0,
            Part::Sit if self.small.is_some() => 24.0,
            Part::Sit => 8.0,
            _ => 60.0,
        }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            (self.side, self.lies) = (c.rng.sign(), c.rng.sign());
            if let Some(secs) = &mut self.own {
                *secs += c.now.unix;
            } else {
                let u = c.rng.unit();
                self.end = if u < 0.04 { End::Egg } else if u < 0.45 { End::Eat } else { End::Give };
            }
        }
        let told = c.brooding.or(self.own.map(|t| t - c.now.unix).filter(|left| *left > 0.0).map(|left| left + self.early));
        self.left = told.unwrap_or(self.left);
        // Suddenly there is no more word of it. Is the time up, or have people called it off?
        let (over, off) = (told.is_none(), self.left > 2.0);
        self.over = over;
        match self.part {
            Part::Settle if over && off => self.leave(),
            Part::Settle if self.t > SITS => self.go(Part::Sit),
            Part::Sit if over && off => self.go(Part::Put),
            Part::Sit if over => {
                // It hops off to the other side.
                self.side = c.side(1.2, 1.97);
                self.go(Part::Hatch);
            }
            _ => {}
        }
        let s = self.side;
        let before = self.t;
        self.t += c.dt;
        self.spoke += c.dt;
        let t = self.t;
        let at = |x: f32| t >= x && before < x;

        // Pulled far, it does not let go of the egg: both come along, and that is where they stay.
        if std::mem::take(&mut self.pulled) {
            *c.home = c.spot;
        }
        if c.hand.hold.is_some() {
            let d = c.hand.drawn(c.spot, c.unit);
            let over = d.length() - (LIFT - 0.06);
            if over > 0.0 {
                *c.walk += d.normalize_or_zero() * vec2(1.0, -1.0) * over * (1.0 - (-c.dt * 18.0).exp());
                self.pulled = true;
            }
        }
        let flow = match self.part {
            Part::Settle => {
                if self.back {
                    // Neither love nor circles, and it knows by now that eggs can take it.
                    for (a, b) in [(1.15, DOWN - 0.55), (DOWN + 0.52, JUMP - 0.18), (OH - 0.02, SNUG)] {
                        if (a..b).contains(&self.t) {
                            self.t = b;
                        }
                    }
                }
                self.settle(c.pose, s);
                if at(1.2) && !self.back {
                    c.tell(Say::Brood);
                }
                if at(DOWN) {
                    c.sound(Sound::Step, 0.8, 0.6);
                }
                if at(PLOP) {
                    c.soft.bounce(-1.5);
                    c.sound(Sound::Thud, 1.1, 0.75);
                }
                if at(SNUG) {
                    c.sound(Sound::Rustle, 1.0, 0.7);
                }
                Flow::Stay
            }
            Part::Sit => {
                let p = &mut *c.pose;
                self.egg = true;
                sits(p, 1.0);
                p.curious = 0.0;
                p.face.smile = 0.4;
                if let Some((_, force)) = c.poke {
                    (self.poked, self.small) = (0.0, None);
                    self.wait = self.wait.max(8.0);
                    self.pokes += 1;
                    c.soft.bounce(-0.8 - 0.5 * force);
                    // The first time it has to be said. Then now and then.
                    if self.pokes == 1 || self.spoke > 20.0 && c.rng.chance(0.4) {
                        c.tell(Say::Brooding);
                        self.spoke = 0.0;
                    }
                }
                self.poked += c.dt;
                if c.hand.busy() {
                    self.small = None;
                }
                self.wait -= c.dt;
                if self.wait < 0.0 && self.small.is_none() && !c.hand.busy() && !c.pines {
                    self.wait = c.rng.range(60.0, 140.0);
                    let i = self.first.take().unwrap_or_else(|| c.bags.draw("brood", SMALL.len(), c.rng));
                    self.small = Some((SMALL[i].1, 0.0));
                    self.side = c.rng.sign();
                }
                let mut slip = Vec2::ZERO;
                if let Some((what, u)) = &mut self.small {
                    *u += c.dt;
                    slip = Self::little(c.pose, *what, *u, s);
                    if SMALL.iter().any(|m| m.1 == *what && *u > m.2) {
                        self.small = None;
                    }
                }
                glide(&mut self.slip.x, slip.x, 0.02, c.dt);
                glide(&mut self.slip.y, slip.y, 0.02, c.dt);
                self.guards(c.pose);
                Flow::Stay
            }
            Part::Hatch => {
                self.egg = true;
                self.hatch(c, before, s)
            }
            Part::Put => self.put(c.pose, s),
        };
        if let Some((from, u)) = &mut self.from {
            *u += c.dt;
            *c.pose = from.mix(c.pose, smooth(0.0, 0.25, *u));
            if *u > 0.25 {
                self.from = None;
            }
        }
        self.last = Some(*c.pose);
        flow
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if !self.egg {
            return;
        }
        let t = self.t;
        let hatched = self.part == Part::Hatch;
        let place = self.place(rig);
        // The shells are swept away in the end.
        let over = self.given.map_or(0.0, |u| smooth(1.9, 2.3, u)).max(self.eats.map_or(0.0, |u| smooth(EATS - 0.5, EATS - 0.1, u)));
        let open = hatched && t > OPEN;
        if !(hatched && self.end == End::Egg && t > ANOTHER + 0.6) {
            let lid = open.then(|| {
                // Up it flies, over, and lies down beside it.
                let u = t - OPEN;
                let (far, down) = (part(0.0, 0.50, u), part(0.50, 0.95, u));
                let y = 0.10 * far + 1.6 * far * (1.0 - far) - toys::EGG_RIM * far + 0.05 * bump(down);
                let x = 0.68 * self.side * far;
                let turn = Quat::from_rotation_z(-self.side * (TAU * smooth(0.0, 1.0, far) + 0.10 * wig(u, 3.0, 0.5, 1.3)));
                // About the middle of its rim.
                let rim = Vec3::Y * toys::EGG_RIM;
                Affine3A::from_rotation_translation(turn, rim + vec3(x, y, -0.10 * far)) * Affine3A::from_translation(-rim)
            });
            let away = if hatched && self.end == End::Egg { smooth(ANOTHER + 0.6, ANOTHER + 0.2, t) } else { 1.0 - over };
            let cracks = if hatched { CRACKS.iter().filter(|&&a| t > a).count() } else { 0 };
            toys::duck_egg(rig, &self.things.put(0, sized(place, away)), cracks, lid.as_ref(), cam);
        }
        if !open {
            return;
        }
        let u = t - OPEN;
        // Out it jumps, once around itself, and stands in the shell.
        let v = part(0.06, POPS, u);
        let high = 3.4 * v * (1.0 - v) * LEAP + 0.03 * wig(u, 3.2, POPS, POPS + 0.7);
        let spin = Quat::from_rotation_y(TAU * smooth(0.0, 1.0, v)) * Quat::from_rotation_z(0.16 * wig(u, 2.4, POPS, POPS + 1.0));
        let inside = shifted(place, vec3(0.0, lerp(0.16, 0.41, v) + high, 0.0), spin);
        if self.end == End::Egg {
            let small = sized(shifted(place, vec3(0.0, lerp(0.06, 0.22, v) + high, 0.0), spin), 0.55);
            let lap = sized(held(rig, vec3(0.0, -0.18, 0.22)), 0.55);
            toys::duck_egg(rig, &self.things.put(1, between(&small, &lap, smooth(TAKE + 0.05, TAKE + 0.55, t))), 0, None, cam);
            return;
        }
        // In the shell; in its beak; to you, or into it.
        let beak = shifted(rig.hook(Hook::Beak), vec3(0.0, 0.02, 0.05), Quat::from_rotation_x(-0.25));
        let mut place = between(&inside, &beak, smooth(TAKE - 0.02, TAKE + 0.14, t));
        let mut size = 1.0;
        if self.end == End::Give {
            size += 0.25 * smooth(OFFER - 0.2, OFFER + 0.3, t) * self.eats.map_or(1.0, |u| smooth(0.3, 0.0, u));
        }
        if let Some(u) = self.given {
            place.translation += glam::Vec3A::new(0.0, 0.25, 0.9) * smooth(0.0, 0.35, u);
            size *= (1.0 + 0.6 * smooth(0.0, 0.25, u)) * smooth(0.44, 0.25, u);
        }
        if let Some(u) = self.eats {
            // A toss, and it is in.
            place.translation.y += 0.34 * bump(part(1.20, 1.66, u));
            size *= smooth(1.68, 1.60, u);
        }
        if size > 0.02 {
            toys::kernel(rig, &self.things.put(1, sized(place, size)), cam);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::idle::Idle;
    use crate::pet::Pet;
    use crate::rig::Part;
    use crate::touch::Pointer;
    use crate::util::Now;

    const NOON: Now = Now { unix: 1_781_524_800.0, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };

    /// It sits down on its egg at noon (see `Brood::lasting`).
    fn pet(seed: u64, with: &str) -> Pet {
        let mut p = Pet::new(seed, NOON);
        p.memory.born = NOON.unix - 1e6;
        p.begin();
        p.play(Box::new(Brood::lasting(with)), 0.3);
        p
    }
    /// Goes on until so many seconds after noon. Returns when it was over, if it was.
    fn run(p: &mut Pet, until: f64, mut each: impl FnMut(&Pet, f64)) -> Option<f64> {
        while p.now.unix < NOON.unix + until {
            let t = p.now.unix - NOON.unix + 1.0 / 60.0;
            p.tick(1.0 / 60.0, NOON.later(t));
            if p.doing() != "brood" {
                return Some(t);
            }
            each(p, t);
        }
        None
    }
    /// How far head, body and limbs went between two steps.
    fn leap(a: &Pose, b: &Pose) -> f32 {
        let body = [a.head - b.head, a.lean - b.lean, a.hips - b.hips, a.crane - b.crane, (a.at - b.at).extend(0.0)].map(|d| d.length()).into_iter();
        let limbs = (0..2).flat_map(|i| {
            let (v, w, f, g) = (a.wing[i], b.wing[i], a.foot[i], b.foot[i]);
            [v.raise - w.raise, 0.5 * (v.swing - w.swing), (f.at - g.at).length(), 0.7 * (f.pitch - g.pitch)].map(f32::abs)
        });
        body.chain(limbs).fold(4.0 * (a.squash - b.squash).abs(), f32::max)
    }

    /// It sits, and shows us its soles: of the legs behind them there is as good as nothing to be seen.
    #[test]
    fn sitting_on_its_egg_it_shows_its_soles_and_no_legs() {
        let mut p = pet(5, "15");
        for n in 0..12 {
            run(&mut p, 8.0 + n as f64 * 0.5, |_, _| ());
            let (w, h) = { let f = p.frame(); (f.body.w, f.body.h) };
            let legs = p.rig.fronts(w, h, |m, at, _| [([Part::FootL as u8, Part::FootR as u8].contains(&m) && at.y > 0.17) as u8 as f32; 3]).iter().filter(|c| c[0] > 127).count();
            assert!(p.doing() == "brood" && legs < 35, "{:.1} s: {legs} pixels of its legs", p.now.unix - NOON.unix);
        }
    }

    /// The egg stirs, and it gets up: its feet hang on its belly in every picture.
    #[test]
    fn getting_up_from_its_egg_it_takes_its_feet_along() {
        let (mut p, mut bad, mut seen) = (pet(5, "15"), vec![], 0);
        run(&mut p, 15.0, |_, _| ());
        while p.now.unix < NOON.unix + 21.0 {
            let t = p.now.unix - NOON.unix + 1.0 / 60.0;
            p.tick(1.0 / 60.0, NOON.later(t));
            let (w, h) = { let f = p.frame(); (f.body.w, f.body.h) };
            p.rig.strip();
            seen += p.pose.foot.iter().any(|f| f.at.y > 0.1) as u32;
            if let Some(foot) = (0..2).find(|f| !p.rig.hangs(w, h, *f)) {
                bad.push(format!("foot {foot} floats at {t:.2} s"));
            }
        }
        assert!(seen > 30 && bad.is_empty(), "it has its feet up in {seen} pictures: {bad:#?}");
    }

    /// Something else is to be done, and it lets its feet down from the egg: they sink to the ground, and do not drop in the last moment.
    #[test]
    fn called_off_its_egg_it_lets_its_feet_sink() {
        use crate::menu::id::{BED, EAT, HIDE};
        for (at, what) in [(5.65, BED), (8.0, BED), (9.3, BED), (8.0, EAT), (8.0, HIDE)] {
            let mut p = pet(5, "60");
            run(&mut p, at, |_, _| ());
            p.command(what);
            let (mut was, mut most) = ([[Vec2::ZERO; 2]; 2], (0.0f32, 0));
            for n in 0..30 {
                p.tick(1.0 / 60.0, NOON.later(p.now.unix - NOON.unix + 1.0 / 60.0));
                p.frame();
                let feet = p.feet().map(|f| f / p.unit());
                for i in (0..2).filter(|_| n > 1) {
                    let far = (feet[i] - 2.0 * was[1][i] + was[0][i]).length();
                    most = if far > most.0 { (far, n) } else { most };
                }
                was = [was[1], feet];
            }
            assert!(most.0 < 0.11, "called off for {what} at {at} s: {} pictures later a foot goes {:.3} further than in the one before", most.1, most.0);
        }
    }

    #[test]
    fn it_sits_until_the_time_is_up_and_then_the_egg_opens() {
        for (k, with) in ["200", "300:eat", "150:egg", "20:back"].into_iter().enumerate() {
            let secs: f64 = with.split(':').next().unwrap_or("").parse().expect("seconds");
            let mut p = pet(k as u64 + 1, with);
            let mut was = p.pose;
            let end = run(&mut p, secs + 40.0, |p, t| {
                let far = leap(&was, &p.pose);
                assert!(far < 0.25, "{with}: jumps by {far} after {t} s");
                was = p.pose;
            });
            assert!(end.is_some_and(|t| t > secs + 8.0 && t < secs + 25.0), "{with}: {end:?}");
        }
    }

    #[test]
    fn called_off_it_puts_the_egg_away() {
        for (k, after) in [0.3, 0.9, 1.7, 2.6, 3.5, 4.4, 5.4, 6.5, 9.0, 30.0].into_iter().enumerate() {
            let mut p = pet(k as u64 + 20, &format!("{after}:off"));
            let mut was = p.pose;
            let end = run(&mut p, after + 8.0, |p, t| {
                let far = leap(&was, &p.pose);
                assert!(far < 0.3, "called off after {after} s: jumps by {far} after {t} s");
                was = p.pose;
            });
            assert!(end.is_some_and(|t| t > after && t < after + 4.0), "called off after {after} s: {end:?}");
            assert!(p.rest.is_none() && p.memory == crate::memory::Memory { born: p.memory.born, grow: p.memory.grow.clone(), ..Default::default() });
        }
    }

    /// An hour of it may cost no more than a minute of anything else: hardly a picture, and never a sound.
    #[test]
    fn it_keeps_still_meanwhile() {
        let mut p = pet(5, "4000");
        run(&mut p, 12.0, |_, _| {});
        p.cues();
        let (mut pictures, mut moves) = (0.0, 0);
        run(&mut p, 1812.0, |p, _| {
            pictures += p.pace() as f64 / 60.0;
            moves += (p.pace() > 8.0) as u32;
        });
        assert!(pictures / 1800.0 < 12.0 && moves < 1800 * 60 / 5, "{} pictures a second, moves {moves} steps", pictures / 1800.0);
        assert_eq!((p.cues().len(), p.words()), (0, None));
    }

    #[test]
    fn a_pinch_does_not_drive_it_off() {
        let mut p = pet(6, "600");
        run(&mut p, 12.0, |_, _| {});
        let spot = p.spot;
        for i in 0..12 {
            p.frame();
            let at = p.where_is(vec3(0.3, 1.1, 0.5));
            assert!(p.pointer(Pointer::Down(at)));
            let t = 12.0 + 3.0 * i as f64;
            run(&mut p, t + 0.1, |_, _| {});
            p.pointer(Pointer::Up(at));
            assert_eq!(run(&mut p, t + 3.0, |_, _| {}), None);
            assert!(i > 0 || p.words().is_some(), "it has to say what it is doing");
        }
        assert_eq!(p.spot, spot);
        // Pulled away it comes along, and the egg with it.
        p.frame();
        let at = p.where_is(vec3(0.3, 1.1, 0.5));
        p.pointer(Pointer::Down(at));
        for i in 0..60 {
            p.pointer(Pointer::Move(at + vec2(-5.0 * i as f32, 0.0)));
            let t = p.now.unix - NOON.unix;
            run(&mut p, t + 0.02, |_, _| {});
        }
        p.pointer(Pointer::Up(at + vec2(-300.0, 0.0)));
        let t = p.now.unix - NOON.unix;
        assert_eq!(run(&mut p, t + 1.0, |_, _| {}), None);
        assert!(spot.x - p.spot.x > 150.0 && p.home == p.spot, "{} {}", p.spot, p.home);
    }

    #[test]
    fn it_takes_its_egg_along_when_something_else_begins() {
        for k in 0..30 {
            let mut p = pet(k + 40, "9");
            run(&mut p, 0.4 + 0.9 * k as f64, |_, _| {});
            p.frame();
            p.play(Box::new(Idle::new(60.0)), 0.3);
            for i in 0..24 {
                p.tick(1.0 / 60.0, p.now.later(i as f64 / 60.0));
            }
            assert!(p.rest.is_none(), "the egg still lies about, {k}");
        }
    }
}
