//! How hide and seek ends. It has won, and wants to celebrate that. In a crate one sees nothing; in a flower pot one is found by nobody
//! at all; and what it has seen on the other side of the glass was the glass.
use super::things::{self, FITS};
use super::*;
use crate::props::crate_box::{DEEP, WIDE};
use crate::util::back_out;

/// Half as wide as the pot is where the crate meets it.
const RIM: f32 = 0.33;
/// So deep it stands in the earth, when nothing but its tuft looks out; and when it is all in there, no larger than what grows in a pot.
const PLANTED: f32 = -1.50;
const DUCKED: f32 = -0.42;
/// When it leaps out of the pot (seconds), and so long that takes. Its face comes past the place of the cross then.
const LEAPS: f32 = 4.95;
const FLIES: f32 = 0.62;
pub(super) fn leaps(t: f32) -> bool {
    (LEAPS - 0.10..LEAPS + FLIES + 0.20).contains(&t)
}
/// When it has found itself; and when it hits the glass.
const FINDS: f32 = 4.55;
const RUNS: f32 = 0.86;
const HITS: f32 = RUNS + 0.24;
/// So far its cheeks and its wings reach to either side when it is pressed against the glass as large as life can be, which is this large.
/// (When it runs into it, that is; a moment later it is a little less.)
const PRESSED: f32 = 1.77;
const LARGE: f32 = 1.35;

impl Hide {
    #[optimize(size)]
    #[inline(never)]
    pub(super) fn ends(&mut self, c: &mut Ctx, how: &str) {
        self.x = 0.0;
        self.reach = Default::default();
        match how {
            "box" => self.crashes(c),
            "early" => self.sprouts(c),
            "screen" => self.flattens(c),
            _ => self.meets(c),
        }
    }
    /// First one hop to where there is room for what comes: it may have gone up to the edge of the screen for somebody. True: it is on its
    /// way.
    #[optimize(size)]
    #[inline(never)]
    pub(super) fn hops(&mut self, c: &mut Ctx) -> bool {
        // (Before the glass it runs anyhow.)
        if self.aside.abs() < 0.03 || self.at == At::End("screen") {
            return false;
        }
        let (k, m) = (part(0.0, 0.26 + 0.16 * self.aside.abs(), self.u), self.aside.signum());
        let way = smooth(0.0, 1.0, k);
        c.walk.x += self.aside * (way - self.went);
        self.went = way;
        self.reach = Default::default();
        let p = &mut *c.pose;
        face(p, &mien::HAPPY, 0.8 * m, 0.0, 1.0);
        p.yaw = 0.7 * m * bump(k);
        p.at.y += 0.22 * bump(k);
        p.squash += 0.08 * bump(k);
        wings(p, 0.8 * bump(k), 0.1);
        if k >= 1.0 {
            c.sound(Sound::Step, 1.2, 0.5);
            self.aside = 0.0;
            self.go(self.at, 0.10, c.pose);
        }
        true
    }
    /// The pot is there from this moment on, and gone at that one.
    #[optimize(size)]
    #[inline(never)]
    fn pots(&mut self, c: &mut Ctx, from: f32, to: f32) {
        let t = self.u;
        // (People may turn the screen or make the window narrower just then: the pot comes nearer, and both of them leave the edge.)
        let (own, far, k) = (c.free(self.side) - POT, self.stands.abs(), 1.0 - (-7.0 * c.dt).exp());
        if own < far {
            self.stands = self.side * lerp(far, own.max(NEXT[0]), k);
            c.walk.x -= self.side * (NEXT[0] - own).max(0.0) * k;
        }
        self.things.pot.x = self.stands;
        self.things.pot.size = back_out(part(from, from + 0.26, t)) * (1.0 - smooth(to, to + 0.20, t));
        if self.now(from) {
            c.sound(Sound::Pop, 1.1, 0.5);
        }
        if self.now(from + 0.12) {
            for m in [-0.36, 0.36] {
                c.fx.pop(Bit::Puff, vec2(self.stands + m, 0.05), c.rng);
            }
        }
    }

    /// How far up there is anything of it. (See `space`.)
    pub(super) fn sky(&self) -> f32 {
        let t = self.u;
        match self.at {
            // It throws itself at the glass, and that gives way as little as it does.
            At::End("screen") if (HITS - 0.06..HITS + 0.16).contains(&t) => 3.95,
            At::End("screen") => 2.95,
            At::End("early") if leaps(t) => 3.20,
            At::Solo if (FINDS..FINDS + 0.80).contains(&t) => 3.05,
            _ if self.things.hangs() => 3.50,
            _ => 2.75,
        }
    }

    /// A walk of triumph in a crate. It sees nothing in there, and there is a flower pot.
    #[optimize(size)]
    #[inline(never)]
    fn crashes(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const BONK: f32 = 2.74;
        const DOWN: f32 = 3.72;
        const RISES: f32 = 5.30;
        const POOF: f32 = 7.45;
        self.both.huff.still = true;
        self.pots(c, 0.04, POOF + 0.02);
        self.falls(c, 0.20, t);
        // One step to one side, to get going; and two to the other one.
        let there = (self.stands.abs() - RIM - WIDE - 0.02) * s;
        self.strays(c);
        let back = -self.room.min(0.30) * s;
        let (one, two) = (part(1.42, 1.98, t), part(2.12, BONK, t));
        let hits = (t - BONK).max(0.0);
        // It sways once round, and over it goes.
        let falls = part(DOWN - 0.36, DOWN, t).powi(2);
        let rises = smooth(RISES, RISES + 0.42, t);
        let lies = falls * (1.0 - rises);
        {
            let p = &mut *c.pose;
            let turns = hold(t - 1.34, 0.70, 0.14, 0.14) * -0.40 + smooth(2.02, 2.14, t) * smooth(BONK + 0.06, BONK + 0.30, t) * 0.50;
            p.yaw = s * if t > BONK { 0.50 * smooth(BONK + 0.30, BONK + 0.06, t) } else { turns };
            p.at.x = if two > 0.0 { back + strides(p, two, 2, there - back) } else { strides(p, one, 1, back) };
            // The pot gives it back what it got.
            p.at.x -= s * (self.room + 0.05).min(0.16) * smooth(0.0, 0.10, hits) * (1.0 - 0.4 * smooth(0.1, 0.5, hits));
            let sways = hold(hits, DOWN - BONK - 0.30, 0.03, 0.10);
            p.roll += s * (0.17 * (-3.2 * hits).exp() * (hits > 0.0) as u8 as f32 + 0.10 * sways * (hits * 9.0).sin());
            p.pitch = 1.5 * lies + 0.13 * (hits * 6.5).sin() * sways - 0.10 * bump(part(DOWN, DOWN + 0.20, t));
            p.pivot = 0.2;
            p.at.y += 0.42 * lies + 0.24 * bump(part(RISES, RISES + 0.42, t));
            // Its feet are in the air, and only they know that something has happened.
            let twitch = lies * smooth(DOWN, DOWN + 0.1, t);
            for (i, f) in p.foot.iter_mut().enumerate() {
                let m = [1.0, -1.0][i];
                f.at += vec3(0.07 * m, -0.13, 0.0) * smooth(0.0, 0.3, lies);
                f.pitch += 0.30 * twitch * (wig(t, 5.0, DOWN + 0.02, DOWN + 0.45) + [0.0, 1.0][i] * wig(t, 4.0, 4.80, 5.20));
            }
            p.life = 0.0;
            p.squash -= 0.10 * bump(part(RISES + 0.40, RISES + 0.58, t));
        }
        if t > 0.20 + things::DOWN {
            self.boxed(c.pose);
        }
        let look = if t > BONK { 0.0 } else { s * (smooth(2.0, 2.15, t) - hold(t - 1.32, 0.70, 0.1, 0.1)) };
        let blinks = hold(t - 1.10, 0.14, 0.05, 0.05) + hold(t - 6.35, 0.16, 0.05, 0.05);
        let b = &mut self.things.crate_;
        b.peep = Peep { there: smooth(0.80, 0.98, t) * (1.0 - lies), open: 1.0 - blinks.min(1.0), look: vec2(0.9 * look, 0.0) };
        // Two eyes in the dark. One of them shuts, and opens again.
        let open = smooth(DOWN + 0.25, DOWN + 0.40, t);
        let wink = hold(t - (DOWN + 0.98), 0.22, 0.06, 0.07);
        b.eyes = [Peep { there: lies * open, open, look: Vec2::ZERO }, Peep { there: lies * open, open: open * (1.0 - wink), look: Vec2::ZERO }];
        let was = t - self.dt;
        c.score(was, t, &[
            (1.70, Sound::Step, 1.1, 0.5), (1.95, Sound::Step, 1.2, 0.4), (2.36, Sound::Step, 1.2, 0.5), (2.56, Sound::Step, 1.3, 0.5),
            (BONK, Sound::Bonk, 0.9, 0.8), (BONK + 0.08, Sound::Trip, 0.9, 0.6), (DOWN, Sound::Thud, 0.75, 0.9), (DOWN + 0.02, Sound::DuangBelly, 0.85, 0.5),
            (RISES + 0.42, Sound::Thud, 1.1, 0.5), (POOF, Sound::Puff, 1.1, 0.6), (POOF + 0.35, Sound::Muffled, 1.1, 0.3),
        ]);
        if self.now(BONK) {
            self.things.pot.rocks.v += 4.6 * s;
            for up in [1.15, 1.40] {
                c.fx.pop(Bit::Star, vec2(self.stands - 0.30 * s, up), c.rng);
            }
        }
        if self.now(DOWN) {
            c.soft.bounce(-1.8);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(there + 0.9 * m, 0.08), c.rng);
            }
        }
        if self.now(RISES + 0.75) {
            self.both.say(c, "box");
        }
        if self.now(POOF) {
            self.things.puffs(vec2(c.pose.at.x, 0.80), 1.15);
        }
        if t > POOF + things::THICK {
            self.things.crate_.size = 0.0;
            self.things.crate_.worn = false;
            let p = &mut *c.pose;
            p.size = lerp(FITS, 1.0, smooth(POOF + things::THICK, POOF + things::THICK + 0.12, t));
            self.casually(c.pose, t - POOF - 0.20, s);
        }
        if t > POOF + 1.25 {
            self.leaves(c);
        }
    }
    /// What crate? It looks somewhere else.
    #[optimize(size)]
    #[inline(never)]
    fn casually(&self, p: &mut Pose, t: f32, s: f32) {
        let k = hold(t, 1.4, 0.12, 0.3);
        face(p, &mien::SMUG, -0.9 * s, 0.4, k);
        p.head.y -= 0.22 * s * k;
        p.head.x += 0.08 * k;
        p.face.purse = 0.8 * k;
        p.tail.x += 0.5 * osc(t, 2.5) * k;
        p.life = 1.0 - k;
    }
    /// It goes about in the crate, and falls with it.
    #[optimize(size)]
    #[inline(never)]
    fn boxed(&mut self, p: &Pose) {
        let b = &mut self.things.crate_;
        if !b.worn {
            return;
        }
        // Lying on its back it slides into it: then nothing but its feet looks out. (And not its belly on the way there.)
        let hem = HEM - 0.10 * smooth(0.0, 0.35, p.pitch / 1.5);
        b.swallows = 0.07 * smooth(0.0, 0.06, p.pitch / 1.5);
        let now = things::Crate { at: vec3(p.at.x, p.at.y + hem, 0.0), yaw: p.yaw, pitch: 0.0, roll: 0.0, ..*b };
        *b = now.tipped(p.roll, -p.pitch, vec3(0.0, p.pivot - hem, 0.0));
    }

    /// A cloud, and nothing is there any more. Only a flower pot, and what grows in it. That has been found by nobody, and nobody comes
    /// to look. It gets rather impatient.
    #[optimize(size)]
    #[inline(never)]
    fn sprouts(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const UP: f32 = 3.30;
        const LANDS: f32 = LEAPS + FLIES;
        self.both.huff.still = true;
        self.pots(c, 0.10, LANDS + 1.55);
        let pot = self.stands;
        if self.now(0.03) {
            self.things.puffs(vec2(0.0, 0.85), 1.20);
            c.sound(Sound::Puff, 1.0, 0.7);
        }
        self.things.planted = t > things::THICK + 0.03 && t < LEAPS + 0.14;
        // It holds still. It holds still for as long as it can.
        let itch = 0.35 * wig(t, 5.0, 1.45, 1.80) + 0.55 * wig(t, 6.0, 2.10, 2.50) + 0.85 * hold(t - 2.68, 0.55, 0.08, 0.08) * osc(t, 8.0);
        for (at, much) in [(1.45, 0.5), (2.10, 0.9), (2.68, 1.3), (2.90, 1.6)] {
            if self.now(at) {
                self.things.pot.rocks.v += much * s;
                c.sound(Sound::Rustle, 1.3 + 0.1 * much, 0.15 + 0.15 * much);
            }
        }
        {
            let p = &mut *c.pose;
            p.squash -= 0.20 * bump(part(0.0, 0.14, t));
            if self.things.planted {
                let (aside, over) = self.things.pot.sways();
                p.life = 0.0;
                p.at.x = pot + aside;
                p.roll = over;
                if t < UP {
                    // Nothing but its tuft is above the earth.
                    p.at.y = lerp(-2.0, PLANTED, back_out(part(0.18, 0.42, t))) - 0.45 * smooth(UP - 0.12, UP, t) + 0.02 * itch.abs();
                    p.tuft = vec2(0.45 * itch, 0.12 * itch);
                    p.roll += 0.05 * itch;
                } else {
                    // Has anybody been here? Left; right. There is somebody.
                    let up = smooth(UP + 0.08, UP + 0.34, t) - smooth(LEAPS - 0.14, LEAPS, t) * 0.7;
                    p.size = 0.40;
                    p.at.y = lerp(DUCKED, 0.10, up);
                    let look = -hold(t - UP - 0.34, 0.42, 0.08, 0.08) + hold(t - UP - 0.76, 0.42, 0.08, 0.08);
                    let sees = smooth(UP + 1.18, UP + 1.26, t);
                    mien::CURIOUS.looking(0.95 * look * s, 0.0).put(p);
                    p.head.y = 0.45 * look * s;
                    face(p, &mien::STARTLED, 0.0, 0.0, sees);
                }
            } else if t >= LEAPS {
                // Out of it, and back into the middle of the picture.
                let f = part(LEAPS, LANDS, t);
                p.at = vec2(lerp(pot, 0.0, smooth(0.0, 1.0, f)), lerp(-0.26, 0.0, f) + 0.95 * bump(f.powf(0.8)));
                p.size = lerp(0.40, 1.0, smooth(0.05, 0.75, f));
                p.squash += 0.16 * bump(f) - 0.20 * bump(part(LANDS - 0.02, LANDS + 0.20, t));
                mien::HAPPY.put(p);
                wings(p, 1.7 * bump(f), 0.0);
                p.roll = -0.25 * s * bump(f);
                // Here! Here it is. All the time. In there!
                let k = smooth(LANDS + 0.24, LANDS + 0.40, t);
                face(p, &mien::HUFFY, 0.0, 0.0, k * smooth(LANDS + 1.55, LANDS + 1.40, t));
                face(p, &mien::SHY, -0.4 * s, -0.1, smooth(LANDS + 1.45, LANDS + 1.60, t));
                wings(p, 0.55 * hold(t - LANDS - 0.24, 1.15, 0.12, 0.2) + 1.7 * bump(f), 0.0);
                p.at.y += 0.05 * osc(t - LANDS - 0.3, 2.6).abs() * hold(t - LANDS - 0.30, 0.78, 0.05, 0.05);
            }
        }
        if self.now(LEAPS) {
            self.things.pot.rocks.v += 4.0 * s;
        }
        let was = t - self.dt;
        c.score(was, t, &[(UP + 0.10, Sound::Squeak, 1.4, 0.4), (UP + 1.20, Sound::Surprise, 1.4, 0.4), (LEAPS, Sound::DuangBelly, 1.3, 0.7), (LANDS, Sound::Thud, 1.0, 0.7), (LANDS + 0.30, Sound::Gagaga, 1.0, 0.6)]);
        if self.now(LANDS) {
            c.soft.bounce(-1.2);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(0.6 * m, 0.06), c.rng);
            }
        }
        if self.now(LANDS + 0.36) {
            self.both.say(c, "early");
        }
        if t > LANDS + 2.35 {
            self.leaves(c);
        }
    }

    /// There! There they are, right before it. It throws itself at them, and between them is a sheet of glass.
    #[optimize(size)]
    #[inline(never)]
    fn flattens(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const SLIPS: f32 = HITS + 2.05;
        const OFF: f32 = SLIPS + 1.75;
        if self.now(1e-4) {
            // It gets there where there is room for its cheeks, and as large as the screen lets it be: on a telephone that is no wider.
            self.aside = makes_room(c, [PRESSED; 2]);
            self.large = LARGE * (0.5 * (c.free(1.0) + c.free(-1.0)) / PRESSED).clamp(0.5, 1.0);
        }
        let run = part(RUNS, HITS, t).powi(2);
        c.walk.x += self.aside * (run - self.went);
        self.went = run;
        let on = smooth(HITS - 0.01, HITS + 0.03, t) * smooth(OFF + 0.10, OFF, t);
        let slips = part(SLIPS, OFF, t);
        // It sticks, and gives way, and sticks.
        let down = slips + 0.045 * (slips * 4.0 * TAU).sin() * (1.0 - slips);
        {
            let p = &mut *c.pose;
            // It looks at them, and they look at it.
            face(p, &mien::STARTLED, 0.0, 0.0, smooth(0.0, 0.10, t));
            p.squash += 0.07 * hold(t, 0.6, 0.06, 0.1);
            p.head.x += 0.10 * hold(t, 0.6, 0.06, 0.1);
            face(p, &mien::HAPPY, 0.0, 0.0, smooth(0.50, 0.60, t));
            let crouch = hold(t - 0.55, 0.36, 0.14, 0.06);
            p.squash -= 0.16 * crouch;
            p.hips.y -= 0.04 * crouch;
            wings(p, 0.9 * crouch + 1.5 * run * (1.0 - on), 0.2);
            let off = smooth(OFF, OFF + 0.12, t);
            p.size = lerp(lerp(1.0, self.large, run), 1.0, off);
            p.at.y = 0.20 * bump(part(RUNS, HITS + 0.14, t)) + (0.16 - 0.30 * down) * on;
            // Its whole face is on it, and its beak is flat. It takes a moment until it knows what that is; and then it knows.
            let knows = smooth(HITS + 1.15, HITS + 1.21, t);
            face(p, &mien::STARTLED, 0.0, 0.0, on);
            face(p, &mien::RESIGNED, 0.0, 0.1, on * knows);
            p.beak = lerp(p.beak, 0.0, on);
            p.face.purse = lerp(p.face.purse, -0.6, on);
            p.face.blush = lerp(p.face.blush, 1.2, on);
            p.cheek = p.cheek.map(|k| lerp(k, 1.35, on));
            p.squash = lerp(p.squash, 0.86 - 0.10 * slips, on);
            p.lean.x -= 0.16 * on;
            p.head.x += 0.16 * on;
            p.crane.z += 0.08 * on;
            p.roll += (0.10 * slips + 0.012 * osc(t, 11.0) * bump(slips)) * s * on;
            p.life *= 1.0 - on;
            for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
                f.at.x += 0.10 * m * on;
                f.pitch += 0.55 * on;
            }
            // One blink. It is all it can do.
            icon::blinks(p, on * hold(t - HITS - 1.02, 0.20, 0.06, 0.07));
            // Back on its feet it has to think about that.
            let reels = hold(t - OFF - 0.12, 1.05, 0.05, 0.12);
            mien::dizzy(t).on(p, reels);
            p.roll += 0.08 * osc(t, 1.3) * reels;
            p.head.z += 0.14 * osc(t - 0.12, 1.3) * reels;
            p.squash -= 0.16 * bump(part(OFF + 0.08, OFF + 0.28, t));
            let after = smooth(OFF + 1.20, OFF + 1.34, t);
            face(p, &mien::SHY, -0.5 * s, 0.0, after);
            p.head.y -= 0.16 * s * after;
        }
        // Both its palms are on the glass, and one sees its breath there.
        self.reach = [1.0, -1.0].map(|m| Reach { to: spot(c, vec3(1.00 * m, 1.30, 0.62)), along: vec3(0.40 * m, 1.0, 0.1), out: Vec3::Z, round: 0.0, grip: on });
        self.glass = on * smooth(HITS + 0.02, HITS + 0.12, t);
        self.breath = (spot(c, vec3(0.0, 1.02, 1.0)).truncate(), on * smooth(HITS + 0.25, HITS + 0.6, t) * (0.72 + 0.28 * osc(t - HITS, 0.8)));
        if self.now(HITS) {
            c.soft.slam(vec3(0.0, 0.0, 1.1));
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Star, vec2(0.74 * self.large * m, 2.05), c.rng);
            }
        }
        if self.now(HITS + 1.45) {
            self.both.say(c, "screen");
        }
        if self.now(OFF + 0.10) {
            c.soft.bounce(-1.7);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(0.6 * m, 0.06), c.rng);
            }
        }
        let was = t - self.dt;
        c.score(was, t, &[
            (0.04, Sound::Surprise, 1.2, 0.5), (0.52, Sound::Ga, 1.25, 0.6), (RUNS + 0.04, Sound::Flap, 1.3, 0.5), (HITS, Sound::Bonk, 0.7, 0.8), (HITS + 0.02, Sound::DuangCheek, 0.9, 0.6),
            (SLIPS + 0.05, Sound::Squeak, 1.5, 0.5), (SLIPS + 0.55, Sound::Squeak, 1.3, 0.5), (SLIPS + 1.05, Sound::Squeak, 1.15, 0.5), (SLIPS + 1.45, Sound::Squeak, 1.0, 0.4),
            (OFF, Sound::Pop, 0.7, 0.7), (OFF + 0.10, Sound::Thud, 1.0, 0.6), (OFF + 0.3, Sound::Muffled, 0.9, 0.3),
        ]);
        if t > OFF + 2.35 {
            self.leaves(c);
        }
    }

    /// Hardly ever: under the crate somebody else has been hiding all the time. And it is in the pot, and looks on.
    #[optimize(size)]
    #[inline(never)]
    fn meets(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const TIPS: f32 = 1.75;
        const SHUTS: f32 = 5.15;
        const POOF: f32 = 7.55;
        self.both.huff.still = true;
        self.pots(c, 0.10, POOF + things::THICK);
        let pot = self.stands;
        let there = t > things::THICK + 0.03 && t < POOF + things::THICK;
        self.things.planted = there;
        // Something is in there.
        let rattles = hold(t - 0.75, 0.30, 0.05, 0.10) + hold(t - 1.25, 0.34, 0.05, 0.10);
        let open = back_out(part(TIPS, TIPS + 0.30, t)) * (1.0 - part(SHUTS, SHUTS + 0.20, t).powi(2));
        self.strays(c);
        let mid = -(self.room + 0.14).min(0.42) * s;
        if self.now(0.03) {
            // (Before where it has been, and before where the crate is.)
            self.things.puffs(vec2(0.30 * mid, 0.86), 1.26);
            c.sound(Sound::Puff, 1.0, 0.7);
        }
        let b = &mut self.things.crate_;
        *b = things::Crate { at: vec3(mid, 0.02 + 0.03 * rattles * osc(t, 9.0).abs(), -0.10), roll: 0.035 * rattles * osc(t, 9.0), open: 0.14, ..things::Crate::default() };
        // (In the cloud it puts out its corners when it has come, and draws them in before it goes.)
        b.size = if there { 1.0 - 0.3 * (smooth(things::THICK + 0.20, things::THICK + 0.03, t) + smooth(POOF + 0.03, POOF + things::THICK, t)) } else { 0.0 };
        // It opens at the front, like the mouth of a crocodile.
        *b = b.tipped(0.0, -0.95 * open, vec3(0.0, 0.0, -DEEP));
        // They look at each other, at it, and all three hold still.
        if self.chicks.is_empty() && there {
            self.chicks = vec![Chick::new(0), Chick::new(1)];
        }
        let sees = smooth(3.30, 3.45, t);
        let one = smooth(TIPS + 0.62, TIPS + 0.74, t) - sees;
        for (i, k) in self.chicks.iter_mut().enumerate() {
            let m = [1.0, -1.0][i];
            k.at = vec3(mid + 0.33 * m, 0.02 + 0.10 * bump(part(TIPS + 0.10 + 0.08 * i as f32, TIPS + 0.36 + 0.08 * i as f32, t)), 0.02);
            k.wide = smooth(TIPS, TIPS + 0.1, t);
            k.look = vec2(-m * one + 0.95 * s * sees, 0.1 * sees);
            k.head.y = 0.5 * k.look.x;
            k.blink = hold(t - 4.50 - 0.12 * i as f32, 0.16, 0.05, 0.05);
            k.beak = hold(t - TIPS - 0.16 - 0.2 * i as f32, 0.14, 0.04, 0.05);
        }
        if !there {
            self.chicks.clear();
        }
        {
            let p = &mut *c.pose;
            p.squash -= 0.20 * bump(part(0.0, 0.14, t));
            if there {
                let (aside, over) = self.things.pot.sways();
                p.life = 0.0;
                p.at.x = pot + aside;
                p.roll = over;
                p.size = 0.40;
                // Up it comes, to see that. (And in again, before all of that is gone. And at first there is too little of the pot to hide
                // in.)
                let up = smooth(2.75, 3.05, t) * smooth(POOF - 0.06, POOF - 0.36, t);
                p.at.y = lerp(DUCKED, 0.10, up) - 0.30 * smooth(0.40, 0.30, t);
                mien::CURIOUS.looking(-0.95 * s, 0.0).put(p);
                p.head.y = -0.45 * s;
                face(p, &mien::STARTLED, -0.95 * s, 0.0, smooth(3.30, 3.40, t));
                // What are they doing in its crate?
                let us = smooth(5.55, 5.70, t);
                face(p, &mien::SPEECHLESS, 0.0, 0.0, us);
                p.head.y *= 1.0 - us;
                icon::blinks(p, hold(t - 4.30, 0.16, 0.05, 0.05));
            } else if t > POOF {
                // (It comes out of that cloud, and not beside it.)
                p.size = lerp(0.70, 1.0, smooth(POOF + things::THICK, POOF + 0.34, t));
                self.things.pot.size = 0.0;
                self.casually(p, t - POOF - 0.16, s);
            }
        }
        let was = t - self.dt;
        c.score(was, t, &[
            (0.75, Sound::Rustle, 1.0, 0.5), (1.25, Sound::Rustle, 1.1, 0.6), (TIPS, Sound::Board, 1.1, 0.5), (TIPS + 0.16, Sound::Peep, 1.0, 0.6), (TIPS + 0.36, Sound::Peep, 1.15, 0.6),
            (2.80, Sound::Squeak, 1.4, 0.4), (3.32, Sound::Surprise, 1.4, 0.4), (SHUTS + 0.20, Sound::Thud, 0.9, 0.7), (POOF - 0.32, Sound::Squeak, 1.2, 0.3), (POOF, Sound::Puff, 1.0, 0.7),
        ]);
        if self.now(SHUTS + 0.20) {
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(mid + 0.85 * m, 0.06), c.rng);
            }
        }
        if self.now(5.66) {
            self.both.say(c, "chicks");
        }
        // (That has been said by the time it is somewhere else.)
        if self.now(POOF - 0.42) {
            c.bubble.hush();
        }
        if self.now(POOF) {
            // (One for what has been in the crate, and one for the pot.)
            self.things.puffs(vec2(0.85 * mid, 0.80), 1.36);
            self.things.puffs(vec2(pot, 0.32), 0.56);
        }
        if t > POOF + 1.35 {
            self.leaves(c);
        }
    }

    /// Nobody has come. So it finds itself; and whoever has won wants to be congratulated.
    #[optimize(size)]
    #[inline(never)]
    pub(super) fn solo(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, -self.strays(c) * self.side);
        const CRATE: f32 = 1.45;
        const CLAPS: f32 = 6.35;
        self.both.huff.still = self.things.crate_.size > 0.0;
        self.x = 0.0;
        // Is anybody there? With one eye; with both.
        let up = part(FINDS + 0.04, FINDS + 0.28, t);
        if t < FINDS {
            self.falls(c, CRATE, t);
        }
        {
            let looks = -hold(t - 0.25, 0.48, 0.10, 0.08) + hold(t - 0.75, 0.48, 0.10, 0.08);
            let p = &mut *c.pose;
            face(p, &mien::CURIOUS, 0.95 * looks * s, 0.05, smooth(0.0, 0.12, t));
            p.head.y += 0.34 * looks * s;
            face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(1.26, 1.36, t) * smooth(FINDS + 0.30, FINDS + 0.28, t));
            // Two steps, to where it will be found.
            let walks = [part(CRATE + 1.30, CRATE + 1.80, t), part(CRATE + 1.95, CRATE + 2.45, t)];
            p.yaw = -0.40 * s * (hold(t - CRATE - 1.22, 0.62, 0.10, 0.10) - hold(t - CRATE - 1.88, 0.62, 0.10, 0.10));
            let x = if walks[1] > 0.0 { -0.26 * s + strides(p, walks[1], 1, 0.26 * s) } else { strides(p, walks[0], 1, -0.26 * s) };
            p.at.x = x;
        }
        if t > CRATE + things::DOWN {
            self.wears(c.pose);
        }
        if t >= FINDS {
            // Off with it: it ducks, and up that goes until all of its head is out of it, and there it is gone. Here it is!
            let clear = FINDS + 0.28;
            if self.now(clear - 0.06) {
                self.things.puffs(vec2(0.0, 2.14), 0.60);
            }
            let b = &mut self.things.crate_;
            b.worn = t < clear;
            // (Into the middle of that cloud it shrinks.)
            b.size = smooth(clear + 0.13, clear - 0.01, t);
            b.at = vec3(0.0, HEM + 1.29 * smooth(0.0, 1.0, up) + 0.62 * (1.0 - b.size), 0.0);
            (b.yaw, b.roll) = (0.0, 0.0);
            let p = &mut *c.pose;
            p.at.x = 0.0;
            p.size = lerp(FITS, 1.0, smooth(clear, clear + 0.14, t));
            p.squash -= 0.17 * hold(t - FINDS, 0.30, 0.14, 0.08);
            let k = hold(t - clear, 1.30, 0.08, 0.16);
            face(p, &mien::HAPPY, 0.0, 0.0, k);
            wings(p, 1.75 * k + 0.18 * osc(t, 4.0) * k, 0.0);
            p.at.y += 0.16 * bump(part(clear, clear + 0.32, t));
            p.squash += 0.08 * bump(part(clear, clear + 0.26, t));
        }
        let look = -hold(t - CRATE - 0.85, 0.40, 0.08, 0.08) + hold(t - CRATE - 1.30, 1.2, 0.08, 0.08) * -1.0;
        let blinks = hold(t - CRATE - 1.10, 0.14, 0.05, 0.05);
        let b = &mut self.things.crate_;
        b.peep = Peep { there: smooth(CRATE + 0.58, CRATE + 0.76, t) * (1.0 - up), open: 1.0 - blinks, look: vec2(0.9 * look * s, 0.0) };
        // Well done! One wing goes up for that, and waits. The other one goes to meet it, and is far too short; once more, with all that
        // it has. They look at each other, and at us. And then its belly has to do.
        const PATS: [f32; 3] = [2.46, 2.78, 3.10];
        let q = t - CLAPS;
        let (waits, sees, pats) = (hold(q, 2.18, 0.16, 0.14), hold(q - 1.72, 0.52, 0.08, 0.10), hold(q - 2.24, 1.00, 0.16, 0.20));
        let tries = [hold(q - 0.46, 0.50, 0.16, 0.12), hold(q - 1.04, 0.68, 0.12, 0.10)];
        let far = (0.7 * tries[0]).max(tries[1]);
        {
            let p = &mut *c.pose;
            face(p, &mien::HAPPY, 0.9 * s, 0.7, waits);
            face(p, &mien::KEEN, 0.9 * s, 0.7, tries[0]);
            mien::TICKLED.on(p, tries[1]);
            p.beak = lerp(p.beak, 0.1, tries[1]);
            p.head += vec3(0.12, 0.26 * s, -0.10 * s) * waits * (1.0 - sees);
            // It is on the tips of its toes, and that is all there is of it.
            p.roll -= 0.09 * s * far;
            p.squash += 0.07 * far;
            p.hips.x += 0.05 * s * far + 0.012 * osc(t, 10.0) * tries[1];
            p.foot.iter_mut().for_each(|f| f.pitch -= 0.30 * far);
            face(p, &mien::SPEECHLESS, 0.0, 0.0, sees);
            face(p, &mien::SMILE, 0.0, -0.4, pats);
            p.head.x -= 0.10 * pats;
            for at in PATS {
                p.squash -= 0.05 * bump(part(at - 0.03, at + 0.16, q));
            }
        }
        let hits = PATS.map(|at| bump(part(at - 0.16, at + 0.12, q))).into_iter().fold(0.0, f32::max);
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            let belly = Reach { to: spot(c, vec3(0.30 * m, 0.62, 1.12 - 0.10 * hits)), along: vec3(-0.7 * m, -0.1, 0.2), out: Vec3::Z, round: 0.2, grip: pats };
            let up = Reach { to: spot(c, vec3(1.02 * m, 1.52, 0.30)), along: vec3(0.40 * m, 0.92, 0.0), out: Vec3::Z, round: 0.0, grip: waits };
            let over = vec3(-lerp(0.30, 0.02, far) * s, lerp(0.86, 1.02, far) + 0.012 * osc(t, 11.0) * tries[1], 1.12);
            let over = Reach { to: spot(c, over), along: vec3(0.85 * s, 0.50, 0.15), out: Vec3::Z, round: 0.2, grip: far.min(0.7) / 0.7 };
            self.reach[i] = if pats > 0.0 { belly } else if m == s { up } else { over };
        }
        let was = t - self.dt;
        c.score(was, t, &[
            (CRATE + 1.78, Sound::Step, 1.2, 0.4), (CRATE + 2.42, Sound::Step, 1.2, 0.4), (FINDS + 0.24, Sound::Pop, 1.0, 0.6), (FINDS + 0.30, Sound::Quack, 1.1, 0.8),
            (CLAPS + 0.05, Sound::Flap, 1.2, 0.3), (CLAPS + 0.52, Sound::Stretch, 1.1, 0.4), (CLAPS + 1.10, Sound::Stretch, 1.3, 0.5),
            (CLAPS + PATS[0], Sound::DuangBelly, 1.05, 0.4), (CLAPS + PATS[1], Sound::DuangBelly, 1.12, 0.4), (CLAPS + PATS[2], Sound::DuangBelly, 1.2, 0.45),
        ]);
        if PATS.iter().any(|at| self.now(CLAPS + at)) {
            c.soft.kick(Node::Belly, vec3(0.0, 0.0, -1.0));
        }
        if self.now(FINDS + 0.55) {
            self.both.say(c, "solo");
        }
        if t > CLAPS + 3.50 {
            self.leaves(c);
        }
    }

    /// What one sees of a sheet of glass: the light that lies on it, slanting right across, and where somebody breathes at it.
    pub(super) fn gleams(&self, c: &mut Canvas, cam: &Cam) {
        let glass = self.glass * self.things.left();
        if glass < 0.02 {
            return;
        }
        let u = cam.unit;
        let (mid, half) = (cam.at(vec3(0.0, 1.25, 1.0)), vec2(1.02, 1.12) * self.large / LARGE * u);
        c.wash(mid, half.y, |p| {
            // (A wide one and a narrow one, and both of them run out above and below.)
            let across = p.x + 0.62 * p.y;
            let light = |at: f32, wide: f32| (0.5 + (wide - (across - at * u).abs()) / (0.02 * u)).clamp(0.0, 1.0);
            let ends = ((half.y - p.y.abs()) / (0.7 * half.y)).clamp(0.0, 1.0);
            (GLASS, 0.40 * glass * ends * (light(-0.42, 0.17 * u) + light(-0.08, 0.05 * u)).min(1.0))
        });
        let (at, k) = self.breath;
        let r = 0.44 * u * k;
        c.wash(cam.at(at.extend(1.0)), r, |p| (0xFFFFFF, 0.75 * glass * smooth(1.0, 0.45, (p / vec2(1.0, 0.72)).length() / r.max(1.0))));
    }
}
/// A little cooler than everything it is made of: that is seen on its white cheeks, too.
const GLASS: u32 = 0xD3E3EA;
