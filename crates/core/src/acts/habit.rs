//! Its little habit, one for each of what it can become (when: grow/temper.rs). It does that for itself, without
//! a sound, and then nothing has been. Whoever is past help cannot leave it at that. And the day it becomes another one: in the middle of the
//! old habit it stops, and does the new one.
use super::big::{near, sit};
use super::keys::{k, osc, wings};
use super::{Act, Ctx, Flow};
use crate::face::Eye;
use crate::fx::Bit;
use crate::grow::{tell, temper::TELLS};
use crate::mien;
use crate::pose::Pose;
use crate::reach::Reach;
use crate::rig::Rig;
use crate::soft::Node;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Vec3};

/// By their place in `grow::scores`; for the studio, too.
const NAMES: [&str; 6] = ["read", "strong", "grand", "eat", "hop", "soft"];
/// How long each of them takes, and how much longer if there is no help any more.
const LASTS: [[f32; 2]; 6] = [[4.6, 1.5], [4.2, 1.5], [5.0, 1.6], [4.4, 1.3], [4.2, 1.7], [4.0, 1.7]];
/// It turns into another one: so far it gets with the old habit, and so long it stands there then.
const STOPS: f32 = 1.35;
const WONDERS: f32 = 1.05;
/// The pointer is so near its middle that somebody sees what it does (duck units); and so long it holds still for that.
const NEAR: f32 = 1.75;
const STILL: f32 = 9.0;

/// "read", "read:3" for how deep it goes, "read:3:soft" for what it was before; "read:3:aloud": afterwards it has something to say to that.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let mut w = with.split(':');
    let mut which = || w.next().and_then(|n| NAMES.iter().position(|m| *m == n));
    let what = which()?;
    let deep = with.split(':').nth(1).and_then(|n| n.parse().ok()).unwrap_or(1);
    let was = with.split(':').nth(2).and_then(|n| NAMES.iter().position(|m| *m == n));
    Some(Box::new(match was {
        Some(was) => Habit::turns(was, what, deep, "以前那个是我哥。"),
        None => Habit { aloud: with.ends_with(":aloud"), ..Habit::new(what, deep) },
    }))
}

pub struct Habit {
    what: usize,
    /// There is no help any more.
    lost: bool,
    /// What it was until now, and what it says to that.
    was: Option<usize>,
    says: &'static str,
    aloud: bool,
    side: f32,
    /// Seconds of its film: that waits as long as somebody looks at its full beak.
    t: f32,
    before: f32,
    /// So long it has been holding still; and somebody has seen it press its own cheek, since when.
    still: f32,
    seen: Option<f32>,
    /// How it stood when it stopped.
    stood: Pose,
    holds: [Reach; 2],
}

impl Habit {
    pub fn new(what: usize, deep: u8) -> Self {
        Habit { what, lost: deep >= 3, was: None, says: "", aloud: false, side: 0.0, t: 0.0, before: 0.0, still: 0.0, seen: None, stood: Pose::default(), holds: Default::default() }
    }
    pub fn turns(was: usize, what: usize, deep: u8, says: &'static str) -> Self {
        Habit { was: Some(was), says, ..Habit::new(what, deep) }
    }
    fn at(&self, t: f32) -> bool {
        self.before < t && t <= self.t
    }
    /// The wing on the side `m` goes to a spot of the duck, given as if that was at rest: there it lies flat, or its tip is on it.
    fn puts(&mut self, c: &Ctx, m: f32, rest: Vec3, along: Vec3, grip: f32) {
        let to = Rig::drawn(c.pose, c.soft, rest);
        let out = (to - Rig::drawn(c.pose, c.soft, rest * vec3(0.4, 1.0, 0.0))).normalize_or(Vec3::Z);
        self.holds[if m > 0.0 { 0 } else { 1 }] = Reach { to, along: along.normalize_or(Vec3::Y), out, round: 0.15, grip };
    }
    fn plays(&mut self, c: &mut Ctx, what: usize) {
        match what {
            0 => self.reads(c),
            1 => self.lifts(c),
            2 => self.bows(c),
            3 => self.chews(c),
            4 => self.hops(c),
            _ => self.presses(c),
        }
    }

    /// Its two wings are a book. A lick, over with the page; wait. That line it has missed.
    #[optimize(size)]
    fn reads(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let open = smooth(0.05, 0.40, t) * smooth(4.45, 4.15, t);
        // The page goes over, and back.
        let over = smooth(1.92, 2.42, t) * smooth(3.32, 2.82, t);
        let turning = bump(part(1.92, 2.42, t)) + bump(part(2.82, 3.32, t));
        let licks = hold(t - 1.45, 0.50, 0.14, 0.14);
        let huh = hold(t - 2.45, 0.50, 0.06, 0.12);
        let u = (t / 0.62).fract();
        // (Along the line, and back to where the next one begins. While a leaf goes over it looks after that.)
        let line = lerp(lerp(0.8, -0.8, part(0.0, 0.70, u)) + 1.6 * smooth(0.70, 1.0, u), lerp(-0.9, 0.9, over) * s, smooth(1.70, 1.95, t) * smooth(3.50, 3.25, t));
        let p = &mut *c.pose;
        p.curious = 1.0 - open;
        mien::CALM.looking(0.75 * line * (1.0 - licks), -1.0).on(p, open);
        p.face.smile = lerp(p.face.smile, 0.15, open);
        p.head.x -= (0.20 - 0.12 * huh) * open;
        p.crane.y += 0.05 * open;
        p.head.y += 0.11 * line * open * (1.0 - licks);
        p.lean.x -= 0.05 * open;
        p.squash *= 1.0 - 0.03 * open;
        p.beak = 0.20 * licks;
        p.face.tongue = licks;
        mien::HUFFY.looking(0.0, -0.8).on(p, 0.9 * huh);
        p.cheek = [0.0; 2];
        mien::SMILE.looking(0.6 * line, -1.0).on(p, 0.7 * hold(t - 3.35, 0.8, 0.15, 0.2));
        p.head.x -= 0.10 * hold(t - 3.45, 0.30, 0.10, 0.15) + 0.08 * hold(t - 3.80, 0.28, 0.10, 0.13);
        // The leaf that turns is the wing on its side: up to its tongue, and over the other one.
        for m in [1.0f32, -1.0] {
            let leaf = m == s;
            let mut to = vec3(0.06 * m, 0.80, 1.10);
            let mut along = vec3(-0.85 * m, 0.42, 0.25);
            if leaf {
                to = to.lerp(vec3(-0.12 * m, 0.86, 1.16), over) + vec3(0.0, 0.14, 0.12) * turning;
                along = along.lerp(vec3(-0.70 * m, 0.65, 0.2), over);
            }
            let lift = if leaf { licks } else { 0.0 };
            let beak = Rig::drawn(c.pose, c.soft, vec3(0.05 * m, 1.06, 0.98));
            let i = if m > 0.0 { 0 } else { 1 };
            self.holds[i] = Reach { to: to.lerp(beak, lift), along: along.lerp(vec3(-0.5 * m, 0.8, 0.2), lift), out: vec3(0.30 * m, -0.10, 0.95), round: 0.30, grip: open };
        }
        if self.lost {
            // Shut, and under its wing with it: that has to be read on.
            let u = t - 4.35;
            let tucks = hold(u, 1.55, 0.25, 0.25);
            let pats = bump(part(0.55, 0.80, u)) + bump(part(0.90, 1.15, u));
            let p = &mut *c.pose;
            mien::SMUG.looking(-0.7 * s, 0.1).on(p, tucks);
            p.head.y -= 0.18 * s * tucks;
            p.lean.z += 0.05 * s * tucks;
            p.curious *= 1.0 - tucks;
            p.wing[if s > 0.0 { 1 } else { 0 }].raise += 0.35 * hold(u, 0.55, 0.15, 0.15);
            if tucks > 0.0 {
                self.puts(c, s, vec3(-0.50 * s, 0.58, 0.84 + 0.10 * pats), vec3(-0.9 * s, -0.1, 0.2), tucks);
            }
            if self.at(4.35 + 0.78) || self.at(4.35 + 1.13) {
                c.soft.kick(Node::Belly, vec3(0.6 * s, 0.0, -0.4));
            }
        }
    }

    /// It lifts its own foot. That is a lot of foot. It has not left the ground, and that is a record.
    #[optimize(size)]
    fn lifts(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let i = if s > 0.0 { 0 } else { 1 };
        let down = smooth(0.10, 0.50, t) * smooth(2.85, 2.65, t);
        let pull = smooth(0.85, 2.3, t) * smooth(2.68, 2.60, t);
        let shiver = osc(t, 13.0) * pull;
        let p = &mut *c.pose;
        p.curious = 1.0 - smooth(0.0, 0.3, t) * smooth(4.2, 3.9, t);
        // Down to it, and all of it that can pull pulls.
        p.lean.x -= 0.16 * down - 0.10 * pull;
        p.lean.z -= (0.16 * down + 0.012 * shiver) * s;
        p.hips.x -= 0.05 * s * pull;
        p.squash *= 1.0 - 0.10 * down + 0.06 * pull + 0.006 * shiver;
        p.head += vec3(-0.26 * down + 0.10 * pull, 0.26 * s * down, (0.10 * down + 0.02 * shiver) * s);
        p.foot[i].pitch += 0.40 * pull + 0.05 * shiver;
        p.foot[i].yaw += 0.25 * down;
        p.foot[i].at += vec3(0.16 * s, 0.0, 0.26) * down;
        p.tail.y += 0.4 * pull;
        p.breath = 0.8 * pull;
        mien::KEEN.looking(0.5 * s, -1.0).on(p, down);
        mien::HUFFY.looking(0.3 * s, -0.6).on(p, smooth(0.0, 0.3, pull));
        if t > 1.6 && t < 2.66 {
            p.face.eye = [Eye::SQUEEZE; 2];
        }
        p.face.blush += 0.7 * pull;
        p.flush = 0.45 * pull;
        // Let go. Has anybody seen that? There; and there. Yes: a record.
        let puff = hold(t - 2.68, 0.35, 0.05, 0.15);
        p.beak = lerp(p.beak, 0.45, puff);
        p.squash *= 1.0 - 0.04 * puff;
        let looks = k!(t; 2.95 0, 3.08 1, 3.28 1, 3.42 -1, 3.62 -1, 3.75 0) * s;
        p.head.y += 0.50 * looks;
        p.face.look[0] += 0.8 * looks;
        let proud = smooth(3.62, 3.80, t) * smooth(self.lasts(1), self.lasts(1) - 0.25, t);
        mien::SMUG.looking(0.0, 0.1).on(p, proud);
        p.head.x += 0.08 * proud - 0.26 * bump(part(3.78, 4.0, t));
        p.squash *= 1.0 + 0.04 * proud;
        wings(p, p.wing[0].raise + 0.35 * proud, -0.25 * proud);
        for m in [1.0, -1.0] {
            let foot = vec3(0.56 * s, 0.13 + 0.09 * pull, 0.72);
            let grip = if m == s { down } else { 0.0 };
            self.holds[if m > 0.0 { 0 } else { 1 }] = Reach { to: foot, along: vec3(-0.4 * m, -0.9, 0.35), out: vec3(0.6 * m, 0.0, 0.8), round: 0.0, grip };
        }
        for a in [1.5, 1.9, 2.3] {
            if self.at(a) {
                c.fx.pop(Bit::Sweat, near(c.pose, Node::Head, vec3(-0.45 * s, 0.25, 0.0)), c.rng);
            }
        }
        if self.at(2.68) {
            c.soft.bounce(0.9);
        }
        if self.lost {
            // It wipes its brow, and shakes that off. The brow is dry.
            let u = t - 4.05;
            let wipes = hold(u, 1.15, 0.22, 0.2);
            let along = lerp(0.42, -0.36, smooth(0.25, 0.75, u));
            mien::BLISS.on(c.pose, 0.9 * hold(u - 0.15, 0.75, 0.1, 0.15));
            c.pose.head.z += 0.10 * s * k!(u; 0.1 0, 0.3 1, 0.75 -1, 1.0 0);
            if wipes > 0.0 {
                self.puts(c, s, vec3(along * s, 1.44, 0.92), vec3(-0.9 * s, 0.45, 0.1), wipes);
            }
            if self.at(4.05 + 1.0) {
                c.fx.pop(Bit::Sweat, near(c.pose, Node::Head, vec3(-0.35 * s, 0.30, 0.2)), c.rng);
            }
        }
    }

    /// A bow to the empty desktop. Nobody claps. Then it does that itself, and has nothing but its feet for it.
    #[optimize(size)]
    fn bows(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let (i, j) = if s > 0.0 { (0, 1) } else { (1, 0) };
        let bow = k!(t; 0.10 0, 0.25 -0.15, 0.70 1, 1.35 1, 1.70 0);
        let wide = smooth(0.10, 0.45, t) * smooth(1.75, 1.45, t);
        let p = &mut *c.pose;
        p.curious = 1.0 - hold(t, self.lasts(2), 0.2, 0.3);
        p.lean.x -= 0.52 * bow;
        p.hips.z -= 0.10 * bow;
        p.head.x -= 0.34 * bow;
        p.wing[i].raise += 1.15 * wide;
        p.wing[i].swing -= 0.35 * bow.max(0.0);
        p.wing[j].raise -= 0.20 * wide;
        p.wing[j].swing += 1.6 * wide;
        p.foot[j].at.z -= 0.10 * bow.max(0.0);
        p.tail.y += 0.7 * bow.max(0.0);
        mien::BLISS.on(p, smooth(0.35, 0.5, t) * smooth(1.05, 0.95, t));
        // One eye goes up: now?
        let peeks = hold(t - 1.0, 0.40, 0.06, 0.1);
        mien::CURIOUS.looking(0.0, 1.0).on(p, peeks);
        // It waits. It waits some more.
        let waits = hold(t - 1.62, 1.05, 0.12, 0.08);
        mien::SPEECHLESS.on(p, waits);
        p.head.y += 0.42 * s * k!(t; 1.75 0, 1.88 1, 2.12 1, 2.28 -1, 2.5 -1, 2.65 0);
        p.face.look[0] += 0.8 * s * k!(t; 1.75 0, 1.88 1, 2.12 1, 2.28 -1, 2.5 -1, 2.65 0);
        let end = self.lasts(2);
        let sat = k!(t; 2.65 0, 2.75 -0.08, 3.0 1) * smooth(end - 0.05, end - 0.40, t);
        sit(p, sat);
        p.at.y += 0.06 * bump(part(end - 0.40, end - 0.10, t));
        mien::SMUG.looking(0.0, -0.3).on(p, smooth(3.0, 3.15, t));
        // Sole on sole.
        let mut claps = vec![3.45, 3.85];
        if self.lost {
            claps.extend([4.95, 5.2, 5.45]);
        }
        for a in claps {
            let (u, k) = (t - a, k!(t - a; -0.26 0, -0.12 -0.25, 0 1, 0.10 0.9, 0.24 0));
            for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
                f.at.x -= 0.245 * m * k;
                f.yaw -= 0.55 * k * sat;
                f.at.y += 0.06 * k.max(0.0);
            }
            p.squash *= 1.0 - 0.025 * hold(u, 0.2, 0.04, 0.14);
            if self.at(a) {
                c.soft.bounce(-0.5);
                c.fx.pop(Bit::Star, vec2(0.0, 0.42), c.rng);
            }
        }
        p.face.blush += 0.4 * smooth(3.4, 3.6, t);
        if self.lost {
            // Please, please. Too kind.
            let thanks = hold(t - 4.15, 0.75, 0.15, 0.2);
            p.wing[i].raise += (1.0 + 0.22 * osc(t, 3.0)) * thanks;
            p.head.z += 0.12 * s * thanks;
            mien::BLISS.on(p, hold(t - 4.75, 1.2, 0.1, 0.2));
        }
    }

    /// One cheek is full, all at once, and it chews. Whoever comes near sees a duck that has nothing in its beak.
    #[optimize(size)]
    fn chews(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let i = if s > 0.0 { 0 } else { 1 };
        let full = back_out(part(0.25, 0.42, t)) * (1.0 - smooth(3.55, 3.75, t));
        let frozen = smooth(0.0, 0.12, self.still);
        let p = &mut *c.pose;
        p.curious = 1.0 - 0.9 * full.min(1.0);
        let jaw = osc(t - 0.6, 1.15) * smooth(0.6, 0.8, t) * smooth(3.5, 3.3, t);
        mien::CHEWING.looking(-0.35 * s, 0.35).on(p, full.min(1.0));
        p.cheek = [0.0; 2];
        p.cheek[i] = 1.15 * full * (1.0 + 0.16 * jaw * (1.0 - frozen));
        p.cheek[1 - i] = 0.10 * full;
        p.beak = 0.07 * (1.0 + jaw) * full.min(1.0) * (1.0 - frozen);
        p.face.wry = 0.9 * s * jaw * (1.0 - frozen);
        p.head.z -= 0.06 * s * full.min(1.0);
        p.head.x += 0.03 * jaw * (1.0 - frozen);
        p.squash *= 1.0 + 0.012 * jaw * (1.0 - frozen);
        if frozen > 0.0 {
            // Who? What? Its eyes go there, and then to where nothing is.
            let to = c.hand.pointer.map_or(s, |q| (q.x - c.spot.x).signum());
            let mut m = mien::STARTLED.looking(0.9 * to * k!(self.still; 0 1, 0.8 1, 1.0 -1), 0.35);
            (m.beak, m.cheek, m.face.smile) = (0.0, p.cheek, -0.2);
            m.on(p, 0.85 * frozen);
            p.squash *= 1.0 + 0.025 * frozen;
        }
        // Down with it.
        let gulps = smooth(3.55, 3.70, t);
        if t > 3.55 && t < 4.35 {
            p.gulp = part(3.55, 4.25, t);
        }
        p.head.x += 0.16 * bump(part(3.50, 3.85, t));
        mien::SMILE.on(p, 0.8 * gulps * smooth(4.4, 4.2, t));
        if self.at(0.32) {
            c.soft.kick([Node::CheekL, Node::CheekR][i], vec3(1.8 * s, 0.2, 0.6));
        }
        if self.lost {
            // Something comes up again: air.
            let u = t - 4.45;
            let burp = k!(u; 0 0, 0.07 1, 0.22 0.8, 0.34 0);
            let p = &mut *c.pose;
            p.beak = p.beak.max(0.55 * burp);
            p.squash *= 1.0 + 0.06 * burp - 0.05 * bump(part(-0.15, 0.02, u));
            mien::SURPRISED.on(p, hold(u - 0.02, 0.5, 0.05, 0.1));
            let hides = hold(u - 0.38, 0.85, 0.12, 0.2);
            let beak = p.beak;
            mien::SHY.looking(-0.9 * s, 0.1).on(p, hides);
            p.beak = lerp(beak, 0.0, hides);
            p.head.y -= 0.16 * s * hides;
            if hides > 0.0 {
                self.puts(c, s, vec3(0.02 * s, 1.08, 1.02), vec3(-0.9 * s, 0.4, 0.1), hides);
            }
            if self.at(4.45 + 0.05) {
                c.fx.pop(Bit::Breath, near(c.pose, Node::Beak, vec3(0.0, 0.0, 0.2)), c.rng);
                c.soft.bounce(0.8);
            }
        }
    }

    /// One foot goes off by itself. It holds the knee down. There is another foot.
    #[optimize(size)]
    fn hops(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let (i, j) = if s > 0.0 { (0, 1) } else { (1, 0) };
        let end = self.lasts(4);
        let on = hold(t - 0.2, end - 0.2, 0.2, 0.25);
        // Up it goes: all of it, but for the first one that foot more.
        let mut leaps = vec![(0.45, 0.17, s, 1.0), (2.15, 0.11, -s, 0.8)];
        if self.lost {
            leaps.extend([(3.75, 0.24, s, 0.0), (4.25, 0.15, -s, 0.0), (4.65, 0.09, s, 0.0)]);
        }
        let press = smooth(1.05, 1.30, t) * smooth(end - 0.05, end - 0.30, t);
        let p = &mut *c.pose;
        p.curious = 1.0 - on;
        for (a, high, m, one) in leaps {
            let air = part(a, a + 0.34, t);
            let up = 4.0 * air * (1.0 - air);
            p.at.y += high * up;
            p.squash *= 1.0 + k!(t - a; -0.10 0, -0.03 -0.07, 0.10 0.07, 0.30 0, 0.38 -0.09, 0.58 0);
            p.roll -= 0.10 * m * up * one;
            let f = if m > 0.0 { 0 } else { 1 };
            p.foot[f].pitch += 0.75 * up * one;
            p.foot[f].at += Rig::just(vec3(0.10 * m, 0.17, 0.05)) * up * one;
            p.foot.iter_mut().for_each(|f| f.pitch -= 0.35 * up * (1.0 - one));
            p.wing.iter_mut().for_each(|w| w.raise += 0.45 * up * (1.0 - press));
            mien::SURPRISED.looking(0.35 * m, -0.7).on(p, hold(t - a, 0.62, 0.05, 0.15));
            if self.at(a + 0.34) {
                c.soft.bounce(-5.0 * high);
            }
        }
        // What was that? That one. Down with it.
        let p = &mut *c.pose;
        let which = lerp(s, -s, smooth(2.15, 2.4, t));
        let looks = smooth(0.70, 0.90, t) * smooth(3.45, 3.20, t);
        p.head.x -= 0.40 * looks;
        p.head.y += 0.24 * which * looks;
        p.face.look = [lerp(p.face.look[0], 0.45 * which, looks), lerp(p.face.look[1], -1.0, looks)];
        mien::HUFFY.looking(0.45 * which, -1.0).on(p, 0.9 * hold(t - 1.05, 1.05, 0.15, 0.1).max(hold(t - 2.72, 0.75, 0.15, 0.15)));
        p.cheek = [0.0; 2];
        p.lean.x -= 0.16 * press;
        p.squash *= 1.0 - 0.07 * press;
        // Quiet. Nothing has been.
        mien::SMUG.looking(-0.8 * s, 0.3).on(p, hold(t - 3.35, if self.lost { 0.4 } else { 0.9 }, 0.12, 0.2));
        if self.lost {
            // All of it, then. It lets it happen.
            mien::RESIGNED.on(p, hold(t - 3.85, end - 3.95, 0.12, 0.2));
        }
        let mut knees = [press, press];
        // (The second one slips out from under its wing.)
        knees[j] *= 1.0 - hold(t - 2.13, 0.45, 0.04, 0.15);
        knees[i] *= smooth(1.0, 1.25, t);
        for m in [1.0, -1.0] {
            let to = Rig::drawn(c.pose, c.soft, vec3(0.30 * m, 0.20, 0.60));
            let w = if m > 0.0 { 0 } else { 1 };
            self.holds[w] = Reach { to, along: vec3(-0.25 * m, -0.85, 0.35), out: vec3(0.5 * m, 0.1, 0.85), round: 0.1, grip: knees[w] };
        }
    }

    /// Is nobody there? Duang. Oh. Once more. And if somebody is there after all, it has an itch.
    #[optimize(size)]
    fn presses(&mut self, c: &mut Ctx) {
        let (t, s) = (self.t, self.side);
        let i = if s > 0.0 { 0 } else { 1 };
        let end = self.lasts(5);
        let p = &mut *c.pose;
        p.curious = 1.0 - hold(t, end, 0.15, 0.3);
        let looks = k!(t; 0.10 0, 0.25 1, 0.50 1, 0.68 -1, 0.92 -1, 1.05 0) * s;
        mien::SHY.on(p, hold(t - 0.1, 1.1, 0.12, 0.1));
        p.face.look = [0.9 * looks, 0.0];
        p.head.y += 0.42 * looks;
        p.crane.y += 0.03 * hold(t - 0.1, 0.95, 0.1, 0.1);
        let mut pushes = vec![1.35, 2.55];
        if self.lost {
            pushes.push(3.80);
        }
        let mut deep = 0.0f32;
        for &a in &pushes {
            let len = if a > 3.0 { 1.15 } else { 0.34 };
            let k = hold(t - a, len, 0.09, 0.05);
            deep = deep.max(k);
            if self.at(a + 0.02) {
                c.soft.kick([Node::CheekL, Node::CheekR][i], vec3(-2.6 * s, 0.3, -0.6));
            }
            // Let go: duang.
            if self.at(a + len) {
                c.soft.kick([Node::CheekL, Node::CheekR][i], vec3(4.2 * s, 0.6, 0.8));
                c.soft.kick(Node::Head, vec3(0.9 * s, 0.0, 0.0));
                c.soft.bounce(0.7);
            }
        }
        let both = hold(t - 3.80, 1.15, 0.12, 0.05) * f32::from(self.lost);
        // The flesh goes to where there is room for it.
        p.head.z += 0.10 * s * deep * (1.0 - both);
        p.crane.x -= 0.02 * s * deep * (1.0 - both);
        let glee = |a: f32, len: f32| hold(t - a, len, 0.05, 0.15);
        let pressed = if s > 0.0 { mien::PINCHED } else { mien::PINCHED.flip() };
        pressed.on(p, deep * (1.0 - both));
        p.cheek[i] = -0.6 * deep;
        p.cheek[1 - i] = 0.5 * deep * (1.0 - both);
        mien::SURPRISED.looking(0.0, 0.1).on(p, glee(1.70, 0.62));
        mien::CURIOUS.looking(0.8 * s, -0.5).on(p, glee(2.20, 0.40));
        mien::BLISS.on(p, glee(2.92, if self.lost { 0.75 } else { 0.95 }));
        if both > 0.0 {
            // A beak like a fish.
            mien::BLISS.on(p, both);
            p.cheek = [-0.6 * both; 2];
            (p.beak, p.face.purse, p.face.smile) = (0.42 * both * (0.75 + 0.25 * osc(t, 2.2)), both, lerp(p.face.smile, -0.3, both));
            p.head.z += 0.05 * osc(t, 1.1) * both;
        }
        let grip = smooth(1.05, 1.28, t) * smooth(end - 0.05, end - 0.35, t);
        let mut there = [0.0; 2];
        there[i] = grip;
        there[1 - i] = smooth(3.45, 3.72, t) * smooth(end - 0.05, end - 0.30, t) * f32::from(self.lost);
        for m in [1.0, -1.0] {
            let w = if m > 0.0 { 0 } else { 1 };
            let k = if m == s { deep } else { both };
            let to = vec3((0.70 - 0.16 * k) * m, 1.02, 0.62 - 0.04 * k);
            if there[w] > 0.0 {
                self.puts(c, m, to, vec3(-0.35 * m, 0.95, 0.15), there[w]);
            }
        }
        if let Some(since) = self.seen {
            // An itch. Right there. It happens.
            let k = smooth(0.0, 0.15, since);
            let mut itch = Pose::default();
            super::gesture::pose("scratch", &mut itch, 0.35 + since.min(1.45), s);
            itch.face.look = [-0.9 * s, 0.4];
            *c.pose = c.pose.mix(&itch, k);
            self.holds.iter_mut().for_each(|h| h.grip *= 1.0 - k);
        }
    }
    fn lasts(&self, what: usize) -> f32 {
        LASTS[what][0] + if self.lost { LASTS[what][1] } else { 0.0 }
    }
}

impl Act for Habit {
    fn name(&self) -> &'static str {
        "habit"
    }
    fn pace(&self) -> f32 {
        if self.still > 0.4 { 12.0 } else if matches!(self.what, 4 | 5) { 60.0 } else { 30.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
        }
        self.holds = Default::default();
        let since = if self.was.is_some() { STOPS + WONDERS } else { 0.0 };
        let near = c.hand.pointer.is_some_and(|q| (q - c.spot + glam::Vec2::Y * c.unit).length() < NEAR * c.unit);
        if let Some(was) = self.was.filter(|_| c.t < since) {
            (self.before, self.t) = (c.t - c.dt, c.t.min(STOPS));
            if c.t < STOPS {
                self.plays(c, was);
                self.stood = *c.pose;
                return Flow::Stay;
            }
            // It stops. What is it doing there? That is not it at all.
            let u = c.t - STOPS;
            self.plays(c, was);
            let (p, stood) = (&mut *c.pose, self.stood);
            *p = Pose { curious: 0.0, ..stood }.mix(&Pose { curious: 0.0, ..Pose::default() }, smooth(0.55, 0.95, u));
            self.holds.iter_mut().for_each(|h| h.grip *= smooth(0.95, 0.60, u));
            mien::SPEECHLESS.on(p, smooth(0.0, 0.10, u));
            p.face.look = [0.0, 0.1];
            mien::CURIOUS.looking(0.0, -0.8).on(p, hold(u - 0.35, 0.45, 0.08, 0.12));
            if c.at(STOPS + 0.45) && !self.says.is_empty() {
                c.say(self.says);
            }
            self.t = 0.0;
            return Flow::Stay;
        }
        self.before = self.t;
        // (Only what is in its beak has to wait until nobody looks.)
        if self.what == 3 && near && (0.5..3.3).contains(&self.t) && self.still < STILL {
            self.still += c.dt;
        } else if self.still > 0.0 && self.t < 3.3 {
            // Gone? One moment more.
            self.still = (self.still.min(0.75) - 1.1 * c.dt).max(0.0);
        } else {
            self.t += c.dt;
        }
        if self.what == 5 {
            if self.seen.is_some() || near && (1.1..3.3).contains(&self.t) {
                self.seen = Some(self.seen.unwrap_or(0.0) + c.dt);
            }
            if self.seen.is_some_and(|u| u > 1.8) {
                return Flow::Done;
            }
        }
        self.plays(c, self.what);
        if self.aloud && self.at(self.lasts(self.what) - 0.5) {
            tell(c, TELLS[self.what]);
        }
        if self.t > self.lasts(self.what) { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
}
