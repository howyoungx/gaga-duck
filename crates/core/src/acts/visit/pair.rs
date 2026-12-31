//! What the two of them do together: it takes the other one for its mirror; they sit with their backs to each other; and both are far too
//! polite about a corn.
use super::guest::*;
use super::{Visit, MIDDLE, NEAR};
use crate::acts::keys::{k, osc};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{bump, hold, lerp};
use glam::{vec2, vec3};

/// It winks, and the other one does not.
const WINKS: f32 = 6.0;
const JUMPS: f32 = 6.95;
const LANDS: f32 = 7.40;

/// What it does before its mirror; as the one on the left, and so does the other one, turned round. `real`: it is the one with the mind of
/// its own.
#[optimize(size)]
fn before_the_mirror(p: &mut Pose, t: f32, near: f32, real: bool) {
    p.yaw = k!(t; 0 0.5, 0.5 0.72, 6.95 0.80, 7.35 0.0);
    face(p, &mien::CURIOUS, 0.5, 0.1, smooth(0.0, 0.25, t));
    // One wing, that nobody can mistake; the head to this side, and to that; its tongue; and up on its toes.
    let up = hold(t - 0.85, 1.05, 0.14, 0.16);
    p.wing[1].raise += (1.25 + 0.25 * osc(t, 2.6)) * up;
    p.lean.z -= 0.06 * up;
    let tilt = k!(t; 1.9 0, 2.15 1, 2.55 1, 2.8 -1, 3.2 -1, 3.4 0);
    p.head.z += 0.34 * tilt;
    p.lean.z += 0.08 * tilt;
    let tongue = hold(t - 3.45, 0.75, 0.08, 0.08);
    face(p, &mien::WINK, 0.4, 0.0, tongue);
    if tongue > 0.0 {
        p.face.eye = mien::CURIOUS.face.eye;
    }
    p.squash *= 1.0 - 0.10 * tongue;
    p.tail.x += 0.8 * osc(t, 4.0) * tongue;
    // Closer. Closer still.
    let close = smooth(4.35, 5.55, t) * (1.0 - smooth(JUMPS, JUMPS + 0.10, t));
    p.at.x += near * close;
    p.lean.x -= 0.09 * close;
    p.crane += vec3(0.02, 0.0, 0.05) * close;
    waddles(p, near * close * 1.6, bump(part(4.35, 5.55, t)));
    face(p, &mien::SQUINT, 0.35, 0.05, close);
    p.face.cross *= 0.5;
    // Everything stands still. Then one of them winks.
    if real {
        face(p, &mien::WINK, 0.4, 0.05, hold(t - WINKS, 0.34, 0.06, 0.07));
        p.beak *= 1.0 - close;
    } else {
        let slow = smooth(WINKS + 0.32, WINKS + 0.46, t) * (1.0 - smooth(JUMPS, JUMPS + 0.1, t));
        face(p, &mien::STARTLED, 0.5, 0.05, slow);
        p.beak = lerp(p.beak, 0.0, slow);
        p.squash *= 1.0 + 0.05 * slow;
    }
    // "Quack!"
    let air = part(JUMPS, LANDS, t);
    p.at.y += 0.46 * bump(air);
    p.at.x -= 0.20 * smooth(0.0, 1.0, air) * (1.0 - smooth(8.9, 9.4, t));
    let fright = hold(t - JUMPS, 0.62, 0.03, 0.16);
    face(p, &mien::STARTLED, 0.4, 0.2, fright);
    p.beak = lerp(p.beak, 1.0, hold(t - JUMPS, 0.42, 0.03, 0.12));
    p.wing.iter_mut().for_each(|w| w.raise += 1.4 * fright);
    p.squash *= 1.0 + 0.10 * bump(air);
    p.tuft.x += 0.4 * fright;
    // It was at its exercises all the time.
    let gym = hold(t - 7.75, 1.85, 0.15, 0.25);
    let beat = osc(t - 7.75, 1.25);
    p.wing.iter_mut().for_each(|w| w.raise += gym * (0.95 + 0.75 * beat));
    p.squash *= 1.0 - gym * (0.04 + 0.05 * beat);
    p.lean.z += 0.08 * gym * osc(t - 7.75, 0.62);
    face(p, &mien::SPEECHLESS, -0.95, 0.35, hold(t - 7.70, 1.9, 0.10, 0.20));
}

impl Visit {
    #[optimize(size)]
    pub(super) fn mirror(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        let near = 0.5 * (self.apart - 1.72);
        before_the_mirror(&mut d.h, t, near, false);
        let mut g = Pose { curious: 0.0, ..Pose::default() };
        before_the_mirror(&mut g, (t - 0.05).max(0.0), near / self.much, true);
        d.gx = -g.at.x * self.much;
        g.at.x = 0.0;
        d.g = flipped(&g);
        c.score(t - self.dt, t, &[
            (0.90, Sound::Flap, 1.1, 0.3), (0.96, Sound::Flap, 1.3, 0.2), (2.0, Sound::Squeak, 1.0, 0.2), (2.65, Sound::Squeak, 1.2, 0.2), (3.5, Sound::Plop, 1.3, 0.4),
            (4.5, Sound::Step, 1.0, 0.3), (4.9, Sound::Step, 1.1, 0.3), (5.3, Sound::Step, 1.0, 0.3), (WINKS, Sound::Tick, 1.6, 0.6), (JUMPS, Sound::Surprise, 1.0, 1.0),
            (JUMPS + 0.04, Sound::Quack, 1.25, 0.9), (LANDS, Sound::Thud, 1.0, 0.7), (LANDS + 0.03, Sound::Thud, 1.2, 0.5),
        ]);
        if self.now(JUMPS + 0.03) {
            for (x, y) in [(0.75, 1.3), (0.75, 0.9), (1.0, 1.1)] {
                c.fx.pop(Bit::Feather, vec2(self.side * x * self.apart * 0.6, y), c.rng);
            }
        }
        if self.now(LANDS) {
            self.lands(c, -2.6);
            c.soft.bounce(-2.6);
        }
        if self.now(8.0) {
            self.says(c, false, "visit.mirror");
        }
        t > 10.1
    }

    /// Two backs, two tails, and one of them moves out of the way.
    #[optimize(size)]
    pub(super) fn back(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const SAT: f32 = 1.15;
        const TOUCH: f32 = 1.55;
        // (Seen as the one on the left: it turns to the left. The one on the right does the same a little later.)
        let near = 0.5 * (self.apart - 1.10).max(0.0);
        let scoot = |t: f32, at: f32| bump(part(at, at + 0.28, t));
        let one = |p: &mut Pose, t: f32, lead: bool| {
            let off = k!(t; 9.1 1, 9.6 0);
            p.yaw = k!(t; 0 0.5, 0.7 -0.95) * off + 0.5 * (1.0 - off);
            waddles(p, t * 0.7, hold(t - 0.1, 0.65, 0.1, 0.1));
            let sat = smooth(SAT - 0.30, SAT, t) * off;
            sits(p, sat);
            p.at.y += 0.13 * bump(part(SAT - 0.42, SAT, t));
            p.at.x += near * smooth(0.2, SAT, t) * off;
            // Not a word. It has no neighbour.
            face(p, &mien::SPEECHLESS, -0.8, 0.3, smooth(0.5, 0.8, t));
            // Something has touched its tail.
            let jolt = hold(t - TOUCH, 0.85, 0.03, 0.12);
            face(p, &mien::STARTLED, -0.3, 0.1, jolt);
            p.beak *= 1.0 - 0.8 * jolt;
            p.squash *= 1.0 + 0.09 * hold(t - TOUCH, 0.25, 0.04, 0.2);
            p.tail.y += 0.7 * jolt;
            // Its eyes go there, very slowly. Its head does not.
            let back = smooth(2.5, 3.2, t) * (1.0 - smooth(4.0, 4.1, t));
            face(p, &mien::MONDAY, lerp(-0.6, 1.0, back), 0.05, smooth(2.45, 2.6, t));
            p.beak = 0.0;
            p.head.y += 0.18 * back;
            // Away: a finger's breadth. After it: a finger's breadth.
            let [a, b, c] = if lead { [3.45, 4.65, 0.0] } else { [4.05, 5.20, 0.0] };
            for at in [a, b] {
                let far = if lead { -0.14 } else { 0.14 };
                p.at.x += far * smooth(at, at + 0.28, t) * off;
                p.at.y += 0.05 * scoot(t, at);
                p.roll += 0.09 * scoot(t, at) * if lead { 1.0 } else { -1.0 };
            }
            // Well. Then it leans on something. It is warm there.
            let lean = smooth(6.0, 6.7, t + c) * (1.0 - smooth(8.75, 8.9, t));
            p.roll -= 0.13 * lean;
            p.lean.x += 0.10 * lean;
            p.head += vec3(0.08, 0.0, -0.10) * lean;
            face(p, &mien::BLISS, 0.0, 0.0, lean);
            p.wing.iter_mut().for_each(|w| w.raise -= 0.05 * lean);
            // Somebody is watching.
            let seen = hold(t - 8.75, 0.70, 0.04, 0.2);
            face(p, &mien::STARTLED, 0.6, 0.0, seen);
            p.squash *= 1.0 + 0.07 * seen;
        };
        one(&mut d.h, t, true);
        let mut g = Pose { curious: 0.0, ..Pose::default() };
        one(&mut g, (t - 0.07).max(0.0), false);
        d.gx = -g.at.x;
        g.at.x = 0.0;
        d.g = flipped(&g);
        c.score(t - self.dt, t, &[
            (0.2, Sound::Step, 1.0, 0.3), (0.5, Sound::Step, 1.1, 0.3), (SAT, Sound::Thud, 1.0, 0.5), (SAT + 0.09, Sound::Thud, 1.2, 0.4), (TOUCH, Sound::Squeak, 1.4, 0.7),
            (3.5, Sound::Slide, 1.3, 0.35), (4.1, Sound::Slide, 1.5, 0.35), (4.7, Sound::Slide, 1.3, 0.35), (5.25, Sound::Slide, 1.5, 0.35), (6.5, Sound::Chuckle, 0.9, 0.3),
            (8.75, Sound::Ga, 1.2, 0.5),
        ]);
        if self.now(SAT) {
            c.soft.bounce(-2.2);
            self.lands(c, -2.0);
        }
        if self.now(TOUCH) {
            c.soft.kick(Node::Tail, vec3(1.5 * self.side, 2.0, 0.0));
        }
        if self.now(7.0) {
            self.says(c, false, "visit.back");
        }
        t > 9.9
    }

    /// "You have it." "No, you have it."
    #[optimize(size)]
    pub(super) fn corn(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        // When it is pushed, and by whom: by its host first.
        const PUSHES: [f32; 10] = [0.75, 2.55, 3.95, 4.65, 5.15, 5.55, 5.87, 6.14, 6.38, 6.58];
        const LOOSE: f32 = 6.75;
        const DIVE: f32 = 7.55;
        const BONK: f32 = 7.85;
        const PICKS: f32 = 9.0;
        const DONE: f32 = 11.4;
        let far = 0.26 * self.apart / 1.75;
        let mut x = 0.0;
        for (i, at) in PUSHES.iter().enumerate() {
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let fast = if i < 2 { 0.30 } else { 0.18 };
            let on = part(*at, at + fast, t);
            x = lerp(x, way * far, 1.0 - (1.0 - on) * (1.0 - on));
            // Who pushes leans into it, and looks away: it is nothing to it.
            let push = hold(t - at + 0.16, if i < 2 { 0.62 } else { 0.30 }, 0.13, 0.14);
            let (p, m) = if i % 2 == 0 { (&mut d.h, 1.0) } else { (&mut d.g, -1.0) };
            p.lean.x -= 0.26 * push;
            p.at.x += if m > 0.0 { 0.10 * push } else { 0.0 };
            p.foot[usize::from(m < 0.0)].at += vec3(0.03 * m, 0.05, 0.20) * push;
            p.wing[usize::from(m > 0.0)].swing += 1.0 * push;
            p.wing[usize::from(m > 0.0)].raise += 0.4 * push;
            face(p, &mien::SMUG, -0.9 * m, 0.55, push * if i < 2 { 1.0 } else { 0.0 });
            if self.now(*at) {
                c.cues.push(Cue { pan: 0.3 * m * self.side, ..Cue::new(Sound::Slide, 1.0 + 0.09 * i as f32, 0.55) });
            }
        }
        // They watch it go to and fro.
        let quick = smooth(3.7, 4.2, t) * (1.0 - smooth(DIVE, DIVE + 0.1, t));
        for (p, m) in [(&mut d.h, 1.0), (&mut d.g, -1.0)] {
            let see = 0.55 * m + 0.9 * x;
            face(p, &mien::KEEN, see, -0.75, quick);
            p.head.x -= 0.14 * quick;
            p.head.y += 0.5 * x * quick;
            p.face.tongue *= 1.0 - quick;
        }
        // Now it goes by itself.
        let spin = smooth(LOOSE - 0.1, LOOSE + 0.25, t) * (1.0 - smooth(DIVE + 0.1, BONK, t));
        if t < PICKS {
            self.corn.x = lerp(x, 0.0, smooth(LOOSE, LOOSE + 0.2, t));
            self.corn.y = 0.10 * spin * osc(t, 3.4).abs();
            self.corn.spin += self.dt * (17.0 * spin + 3.0 * quick * osc(t, 2.0));
        }
        let gape = hold(t - LOOSE - 0.05, DIVE - LOOSE - 0.1, 0.12, 0.1);
        for (p, m) in [(&mut d.h, 1.0), (&mut d.g, -1.0)] {
            face(p, &mien::SURPRISED, 0.5 * m, -0.8, gape);
            p.lean.x += 0.10 * gape;
            // Both at once.
            let dive = hold(t - DIVE, 0.42, 0.24, 0.16);
            p.yaw += 0.35 * m * dive;
            p.lean.x -= 0.55 * dive;
            p.head.x += 0.25 * dive;
            p.at.y += 0.12 * bump(part(DIVE, BONK, t));
            p.wing.iter_mut().for_each(|w| w.raise += 1.0 * dive);
            face(p, &mien::CRAVING, 0.4 * m, -0.5, dive);
            let leap = 0.5 * (self.apart - 1.36).max(0.1) * dive;
            if m > 0.0 { p.at.x += leap } else { d.gx -= leap };
            // Duang.
            let dizzy = hold(t - BONK, 1.9, 0.03, 0.2);
            mien::dizzy(t).on(p, dizzy);
            p.lean.x += 0.16 * hold(t - BONK, 0.5, 0.1, 0.3);
            p.roll += 0.07 * osc(t - BONK, 0.9) * dizzy * m;
            p.squash *= 1.0 - 0.12 * hold(t - BONK, 0.10, 0.03, 0.12);
        }
        if self.now(BONK) {
            for y in [1.35, 1.6, 1.5] {
                c.fx.pop(Bit::Star, vec2(self.side * self.apart * 0.5, y), c.rng);
            }
            let hit = vec3(-2.4 * self.side, 0.4, 0.0);
            c.soft.kick(Node::Head, hit);
            c.soft.bounce(-1.8);
            if let Some(g) = c.guest {
                g.soft.kick(Node::Head, -hit);
            }
            self.lands(c, -1.8);
        }
        // Somebody has been waiting for that. It comes out from behind the guest, and goes away behind their host: right past its beak.
        const COMES: f32 = 8.25;
        if t > COMES && t < DONE {
            let mut q = Chick::new(0);
            let mid = MIDDLE * self.apart + 0.12;
            let (go, off, in_) = (part(COMES, PICKS - 0.12, t), part(PICKS + 0.34, 10.55, t), part(10.55, DONE - 0.35, t));
            q.at.x = lerp(lerp(lerp(self.apart + 0.05, mid, go), -0.62, off), 0.05, in_);
            q.at.z = k!(t; 8.25 0.3, 8.9 0.66, 10.2 0.78, 10.55 0.40, 11.05 -0.55);
            let walks = if go < 1.0 || off > 0.0 { 1.0 } else { 0.0 };
            (q.yaw, q.stride, q.step) = (k!(t; 10.2 -1.15, 10.6 -2.6), walks, t * 22.0);
            q.at.y += 0.05 * (t * 11.0).sin().abs() * walks;
            q.eyes = if t > PICKS { Eyes::Laughing } else { Eyes::Open };
            q.pitch = 0.6 * hold(t - PICKS + 0.12, 0.36, 0.12, 0.14);
            q.wing = [1.75 * smooth(PICKS, PICKS + 0.2, t); 2];
            // On its head with it.
            if t > PICKS {
                let k = smooth(PICKS, PICKS + 0.22, t);
                self.corn.x = lerp(0.0, q.at.x - MIDDLE * self.apart, k);
                self.corn.y = lerp(0.0, q.at.y + 0.66, k);
                self.corn.z = lerp(NEAR, q.at.z, k);
                self.corn.spin = self.corn.spin.rem_euclid(std::f32::consts::PI) * (1.0 - k);
            }
            // (Behind its host it is out of sight.)
            let gone = t > DONE - 0.4;
            if gone {
                self.corn.size = 0.0;
            }
            self.chick = (!gone).then_some(q);
            let (see, looks) = (part(PICKS + 0.4, 10.5, t), smooth(PICKS + 0.35, PICKS + 0.55, t) * smooth(DONE, DONE - 0.45, t));
            face(&mut d.h, &mien::SURPRISED, lerp(0.8, -0.95, see), -0.6, looks);
            face(&mut d.g, &mien::SURPRISED, -0.9, -0.35, looks);
            d.h.head += vec3(-0.12, -0.55 * see, 0.0) * looks;
        } else {
            self.chick = None;
        }
        d.front = t > COMES && t < PICKS + 0.4;
        // Neither of them was hungry.
        let end = smooth(DONE - 0.5, DONE - 0.3, t);
        face(&mut d.h, &mien::SPEECHLESS, -0.7, 0.5, end);
        face(&mut d.g, &mien::SPEECHLESS, 0.7, 0.5, end);
        c.score(t - self.dt, t, &[
            (LOOSE, Sound::Whoosh, 1.0, 0.4), (LOOSE + 0.4, Sound::Whoosh, 1.2, 0.4), (DIVE, Sound::Flap, 1.1, 0.5), (BONK, Sound::Bonk, 0.9, 1.0), (BONK + 0.03, Sound::DuangHead, 1.0, 0.7),
            (COMES + 0.1, Sound::Peep, 1.1, 0.6), (PICKS, Sound::Pop, 1.4, 0.5), (PICKS + 0.5, Sound::Peep, 1.3, 0.6), (PICKS + 1.1, Sound::Peep, 1.5, 0.4),
        ]);
        if self.now(0.85) {
            self.says(c, false, "visit.corn");
        }
        if self.now(2.65) {
            self.echoes(c);
        }
        if self.now(DONE - 0.3) {
            self.says(c, false, "visit.gone");
        }
        t > DONE + 1.7
    }
}
