//! How the book comes, and what it does about each page while people turn them; and how it turns them itself if nobody does.
use super::ease::{back_out, face, nods, part, smooth, spot, turned};
use super::{seat, Leaf, Mid, Nudge, Part, Read, Show, BITES, FLAT, LARGE, LEANS, LETS, LONG, MIDDLE, OPEN};
use crate::acts::keys::{k, osc, wig, wings};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::mien;
use crate::pose::{Pose, LIMP};
use crate::props::popup::{Book, CLOSED};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::util::{bump, hold, lerp};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The covers fly open; it sits; it has looked over the edge, and says how this goes.
const CLAPS: f32 = 1.34;
const SITS: f32 = 1.62;
const SAYS: f32 = 0.35;
/// The last letter of a sentence is there after 0.8 seconds at the latest: a second later it goes, and so long after its beginning it is gone.
const STANDS: f32 = 2.03;
/// It blows: twice in vain, and then with all it has. The pages stop going over so much later; it lies there; it sits up again.
const PUFFS: [f32; 3] = [0.62, 1.95, 3.55];
/// It has gone over with a page, and sits again.
pub const ROLLS: f32 = 0.72;
/// So long it draws breath for each of them.
const DEEP: [f32; 3] = [0.45, 0.60, 1.15];
const STORM: f32 = 1.35;
const DOWN: f32 = 1.75;
/// All of the pages have gone over by then, and it lies on its back.
pub const LIES: f32 = PUFFS[2] + STORM + 0.35;
/// Seconds after they have turned the page that sticks: it turns the next one itself; that one has come down as well; and it has
/// whistled for long enough.
pub const HELPS: f32 = 0.17;
pub const HELPED: f32 = 0.60;
const WHISTLES: f32 = 3.30;
/// It turns the drawing round, so long after the page has come up; and that is a bowl now, and so it is drunk from.
const SPINS: f32 = 1.36;
const ROUND: f32 = 0.46;
const USES: f32 = 2.30;
/// The fish has had it for so long: now the corner waves again, and a wing shows where that is.
pub const BITTEN: f32 = 1.55;
/// So long before the fish lets go by itself, it swells.
const SWELLS: f32 = 1.05;

/// How far the leaf is lifted by its breath, `u` seconds after it has begun to draw it.
pub fn puffs(u: f32) -> f32 {
    hold(u - PUFFS[0], 0.55, 0.12, 0.40) + 1.05 * hold(u - PUFFS[1], 0.62, 0.12, 0.44)
}
/// Its cheeks are full of air then.
pub fn puffed(u: f32) -> bool {
    PUFFS.iter().zip(DEEP).any(|(a, deep)| (a - 0.6 * deep..*a).contains(&u))
}

/// Its beak goes as if it said something.
fn talks(p: &mut Pose, t: f32, k: f32) {
    let on = hold(t, 1.25, 0.05, 0.15) * k;
    p.beak = p.beak.max(on * (0.08 + 0.30 * osc(t, 3.6).abs()));
    p.head.x += 0.025 * on * osc(t, 1.8);
}

impl Read {
    /// It turns its back on them, and shoves the book out from under its tail, twice. Round again, the covers clap open, and it lets
    /// itself fall behind them.
    #[optimize(size)]
    pub(super) fn comes(&mut self, c: &mut Ctx, was: f32) {
        let (u, s) = (self.u, self.side);
        let at = |x: f32| u >= x && was < x;
        let p = &mut *c.pose;
        let round = 0.5 * back_out(part(0.08, 0.40, u)) + 0.5 * back_out(part(0.98, 1.30, u));
        p.yaw = TAU * s * round;
        p.at.y += 0.07 * (bump(part(0.08, 0.32, u)) + bump(part(0.98, 1.24, u))) + 0.10 * bump(part(1.34, SITS, u));
        p.squash += 0.06 * k!(u; 0 0, 0.07 -1, 0.18 0.7, 0.36 -0.6, 0.46 0) + 0.05 * k!(u; 0.90 0, 0.98 -1, 1.10 0.8, 1.30 -0.6, 1.40 0) + 0.10 * k!(u; 1.40 0, 1.52 0.6, 1.64 -1, 1.86 0.25, 2.05 0);
        let shoves = [0.46, 0.72].map(|a| bump(part(a, a + 0.22, u)));
        let shove = shoves[0] + shoves[1];
        // Its behind goes back, that is towards us, and up in between.
        p.hips += vec3(0.0, -0.02, -0.17) * shove;
        p.lean.x -= 0.20 * shove;
        p.head.x -= 0.10 * shove;
        p.tail += vec2(0.5 * osc(u, 4.5) * hold(u - 0.34, 0.64, 0.1, 0.1), 0.30 * shove);
        wings(p, 0.35 * shove + 0.55 * bump(part(1.34, SITS, u)), -0.4 * shove);
        mien::KEEN.on(p, hold(u - 0.02, 0.5, 0.06, 0.2));
        seat(p, smooth(1.42, SITS, u));
        let peeps = smooth(1.30, 1.50, u);
        super::peeps(p, peeps);
        p.head.x -= 0.16 * smooth(1.55, 1.75, u);

        // Out it comes: small under its tail, with the second shove it is where it belongs, shut, the cover to us.
        let out = 0.34 + 0.33 * smooth(0.50, 0.64, u) + 0.33 * smooth(0.76, 0.92, u);
        let claps = part(1.18, CLAPS, u);
        let (open, turn) = (lerp(CLOSED, OPEN, claps * claps), -0.5 * PI * (1.0 - smooth(0.0, 1.0, claps)));
        let size = self.big * smooth(0.40, 0.92, u).max(0.02) * lerp(0.55, 1.0, out);
        // (Open it settles down on its lower edge, and there it stays: see `opened`.)
        let high = 0.28 * size * lerp(1.0, (LEANS).cos(), claps) + 0.03 * bump(claps) + 0.045 * claps * smooth(CLAPS + 0.22, CLAPS + 0.04, u);
        // (While it turns round behind the book, that is a little further away from it: its wing goes by there. And so it is while its
        // behind comes after it.)
        let clear = 0.20 * hold(u - 0.92, 0.46, 0.06, 0.16) + 0.26 * hold(u - 0.58, 0.40, 0.08, 0.10);
        let mid = vec3(0.0, high.max(0.02), lerp(0.30, MIDDLE.z, out) + clear + 0.02 * bump(claps));
        if u > 0.42 {
            let wobble = 0.10 * (shoves[0] - shoves[1]) * s;
            let turn = turned(-LEANS * smooth(0.3, 1.0, claps), turn, wobble);
            let after = if u > CLAPS { (-(u - CLAPS) * 9.0).exp() * (0.16 * osc(u - CLAPS, 4.5)) } else { 0.0 };
            let open = (open + after).max(0.0);
            self.show = Show { book: Some(Book { place: Book::at(mid, turn, size, open), open, times: self.times(c), look: Vec2::ZERO, shut: [0.0; 2] }), open: u >= CLAPS, ..self.show };
        }
        // Where all of it has to go to be on the screen.
        let glides = smooth(0.40, 1.00, u) - smooth(0.40, 1.00, was);
        c.walk.x += self.way * glides;

        if self.snaps {
            // They could not wait: it flies open right before its beak.
            let (jumps, p) = (hold(u - CLAPS, 0.50, 0.04, 0.16), &mut *c.pose);
            mien::STARTLED.on(p, jumps);
            p.lean.x += 0.16 * jumps;
            p.head.x += 0.20 * jumps;
            p.tuft += vec2(-0.10, -0.25) * jumps;
        }
        c.score(was, u, &[(0.08, Flap, 1.25, 0.35), (0.50, Slide, 1.15, 0.65), (0.76, Slide, 0.95, 0.75), (CLAPS, Thud, 1.35, 0.85), (CLAPS + 0.01, Rustle, 0.95, 0.8), (SITS, DuangBelly, 1.15, 0.45)]);
        if at(CLAPS) {
            for x in [-0.72f32, -0.45, -0.15, 0.18, 0.48, 0.74] {
                c.fx.pop(Bit::Puff, vec2(x, 0.02 - 0.10 * (1.0 - x.abs())), c.rng);
            }
            c.soft.kick(Node::Tuft, vec3(0.8 * s, 0.6, -1.2));
        }
        if at(SITS) {
            c.soft.bounce(-1.3);
            c.soft.kick(Node::Belly, vec3(0.0, -0.8, 0.3));
        }
        self.grip = smooth(1.62, 1.80, u);
        if u >= 1.95 {
            self.goes(Part::Reads);
            self.waves = -0.8;
            self.snaps = false;
        }
    }

    /// They turn the pages, and it takes each of them as it comes.
    #[optimize(size)]
    pub(super) fn reads(&mut self, c: &mut Ctx, dt: f32) {
        self.show = Show { book: Some(self.opened(self.times(c), 0.0)), open: true, ..self.show };
        let page = self.leaves.page();
        if page != self.page {
            self.comes_up(c, page);
        }
        if !self.greeted && self.u >= SAYS {
            self.greeted = true;
            self.both.say(c, "ready");
            self.talks = 0.0;
        }
        self.grip = 1.0;
        let (leaf, short) = (self.leaf(), self.seen[self.page]);
        if self.mid == Mid::Stuck && self.mids >= WHISTLES && self.mids - dt < WHISTLES {
            // What is on this page? It turns to that; it does not jump.
            self.cut();
        }
        let p = &mut *c.pose;
        seat(p, 1.0);
        // It looks into the book, and its chin is above the edge.
        p.lean.x -= 0.04;
        p.head.x -= 0.10;
        match leaf {
            _ if self.rolled < ROLLS => self.tumbles(c),
            _ if self.mid == Mid::Stuck && self.mids < WHISTLES => self.whistles(c),
            Leaf::Fly => self.starts(c),
            Leaf::Flat(k) => self.explains(c, k, short),
            Leaf::Corn => self.tastes(c, dt, short),
            Leaf::Sun => self.sunny(c),
            Leaf::Moon => self.sleeps(c, dt),
            Leaf::Pair => self.blushes(c),
            Leaf::Fish => self.caught(c, dt),
        }
        // (Straight up. Was there something?)
        let woken = hold(self.woken, 0.45, 0.03, 0.18);
        mien::STARTLED.on(c.pose, woken);
        c.pose.squash += 0.07 * k!(self.woken; 0 0, 0.08 1, 0.22 -0.4, 0.40 0);
        talks(c.pose, self.talks, 1.0);
        // The wind of a page blows its tuft over.
        let wind = self.leaves.flying().map(|f| bump(f.1)).fold(0.0, f32::max);
        c.pose.tuft += LIMP * (0.9 * wind);
        self.waits(c, dt);
    }

    /// Another page is open.
    #[optimize(size)]
    fn comes_up(&mut self, c: &mut Ctx, page: usize) {
        self.seen[self.page] |= self.on > 0.8;
        let night = self.leaf() == Leaf::Moon;
        // What comes after a night is a morning.
        self.nights += night as u32;
        if (night || self.mid == Mid::Doze && self.mids < 9.0) && self.pages[page] != Leaf::Sun {
            self.woken = 0.0;
        }
        // (The two leaves that stick are one and two: whoever goes on, or back, does not have to hear it whistle.)
        let stuck = self.mid == Mid::Stuck && matches!(page, 2 | 3);
        if self.mids < 9.0 && !stuck {
            (self.mid, self.mids) = (Mid::None, 9.0);
        }
        (self.page, self.on, self.over, self.told) = (page, 0.0, -1.0, false);
        self.cut();
        if self.u > 0.3 {
            // What it has said was about the last one. (Has it only just said that, people still have the time to read it.)
            if let Some(t) = c.bubble.stood() {
                c.bubble.wait(STANDS - t);
            }
            c.bubble.hush();
        }
        match self.leaf() {
            Leaf::Fly => {}
            Leaf::Flat(_) => c.sound(Pop, 1.5, 0.35),
            Leaf::Fish => c.sound(Whoosh, 1.5, 0.5),
            _ => c.sound(Pop, 0.95, 0.75),
        }
        if self.leaf() == Leaf::Sun && self.nights > 0 {
            // It has not slept!
            c.sound(Surprise, 1.35, 0.5);
            c.soft.bounce(1.0);
        }
    }

    /// Who turns them, if anybody does: they are shown how, asked, and in the end not needed.
    #[optimize(size)]
    fn waits(&mut self, c: &mut Ctx, dt: f32) {
        if self.loose >= 0.0 || self.over >= 0.0 || self.leaf() == Leaf::Fish {
            return;
        }
        let long = if self.both.tired() { 7.0 } else { LONG };
        if self.u > long && self.on > 0.7 && !self.hurry {
            self.hurry = true;
        }
        let hand = self.idle <= dt * 1.5 && self.u > 0.1;
        match self.wait.step(dt, hand) {
            Some(Nudge::Shows) => {
                self.waves = 0.0;
                if self.leaf() == Leaf::Corn && self.turned > 0 {
                    // Nobody looks: once more.
                    self.on = self.on.min(0.55);
                }
            }
            Some(Nudge::Says) => {
                self.both.say(c, "nudge");
                self.waves = 0.0;
                self.talks = 0.0;
            }
            Some(Nudge::Alone) => {
                self.alone = true;
                self.goes(Part::Blows);
                if self.turned > 0 || self.both.tired() {
                    // They have been here: that is quicker told.
                    self.u = PUFFS[2] - 0.75;
                }
            }
            None => {}
        }
    }

    /// The first page is empty but for its beginning. Its eyes ask: the corner? You?
    #[optimize(size)]
    fn starts(&mut self, c: &mut Ctx) {
        let (t, p) = (self.u, &mut *c.pose);
        let to = self.waves;
        let corner = hold(to, 1.1, 0.10, 0.18);
        face(p, &mien::SMILE, 0.0, 0.10, 1.0);
        face(p, &mien::CURIOUS, 0.55, -0.85, corner);
        p.head += vec3(-0.06 * corner, 0.16 * corner, -0.10 * corner + 0.05 * osc(t, 0.35));
        // And now you.
        let asks = hold(to - 1.1, 0.9, 0.12, 0.25);
        nods(p, 0.10, 0.0, 0.16, asks);
        for e in &mut p.face.eye {
            e.size += 0.06 * asks;
        }
    }

    /// Something flat. It turns its head one way and the other, and then it knows exactly what that is. And lest anybody else does not, it
    /// turns the drawing round, to where it has it the right way up: that is a bowl, somebody in tears, a nine, a mug. And uses it.
    #[optimize(size)]
    fn explains(&mut self, c: &mut Ctx, k: usize, short: bool) {
        let t = if short { self.on + USES } else { self.on };
        let dozes = self.mid == Mid::Doze && self.page > 2;
        let lays = self.mid == Mid::Lay && self.page > 2;
        if lays && self.on > 0.22 {
            return self.lies(c);
        }
        let p = &mut *c.pose;
        let looks = 1.0 - smooth(SPINS, SPINS + 0.2, t);
        face(p, &mien::CURIOUS, 0.30 * osc(t, 0.8), -0.95, 1.0);
        let turns = k!(t; 0 0, 0.26 1, 0.56 1, 0.80 -1, 1.12 -1, 1.34 0);
        p.head += vec3(-0.08 * looks, 0.0, 0.30 * turns);
        p.crane.y += 0.02 * looks;
        // Round with it. Its wing goes along at the rim.
        let spun = &mut self.spun[self.page];
        *spun = spun.max(part(SPINS, SPINS + ROUND, t));
        let page = self.opened(0, 0.0).paper(1.0, 0.0);
        let on = |a: f32, r: f32| spot(&page, vec3(0.205 + r * a.cos(), r * a.sin(), 0.05));
        self.show.hands[0] = (on(0.95 + 1.9 * part(SPINS, SPINS + 0.8 * ROUND, t), 0.20), hold(t - SPINS + 0.16, ROUND + 0.22, 0.14, 0.16));
        c.score(t - self.dt, t, &[(SPINS + 0.05, Slide, 1.7, 0.5), (SPINS + ROUND, Tick, 1.5, 0.5)]);
        // Quite so.
        let knows = smooth(SPINS + 0.40, SPINS + 0.60, t);
        let p = &mut *c.pose;
        face(p, &mien::SMUG, 0.1, 0.10, knows);
        p.head.x += 0.16 * knows - 0.10 * bump(part(1.98, 2.24, t));
        p.squash += 0.025 * knows;
        if t > SPINS && !short {
            self.recites(c, FLAT[k].1);
        }
        if dozes {
            if t > 2.7 {
                self.dozes(c, t - 2.7);
            }
            return;
        }
        // So one drinks from it, or pats its head, or does nothing but be right.
        let (v, p) = (t - USES, &mut *c.pose);
        let does = hold(v, 1.45, 0.20, 0.22);
        let dips = k!(v; 0.10 0, 0.38 1, 0.92 1, 1.12 0);
        if k == 1 {
            face(p, &mien::SAD.strong(0.7), 0.30, -0.85, does);
            nods(p, -0.12, 0.16, -0.12, does);
            self.show.hands[0] = (on(1.57, 0.15 + 0.07 * osc(v, 1.9).abs()), does);
        } else if k != 2 {
            face(p, &mien::BLISS, 0.30, -0.80, does);
            nods(p, -0.34, 0.26, -0.10, dips);
            p.crane += vec3(0.05, -0.05, 0.10) * dips;
            p.beak = p.beak.max(0.16 * dips * (0.6 + 0.4 * osc(v, 4.0)));
            c.score(v - self.dt, v, &[(0.44, Chew, 1.6, 0.35), (1.02, Gulp, 1.35, 0.5)]);
        }
    }

    /// Its own voice sends it to sleep: down it goes, until its chin lies on the edge.
    #[optimize(size)]
    fn dozes(&mut self, c: &mut Ctx, t: f32) {
        let p = &mut *c.pose;
        if self.mids >= 9.0 && t < 0.1 {
            self.mids = 0.0;
        }
        let z = k!(t; 0 0, 0.55 0.70, 0.75 0.70, 0.86 0.30, 1.35 1);
        mien::drowsy(z).on(p, smooth(0.0, 0.2, t));
        let sink = k!(t; 0 0, 0.70 0.55, 0.86 0.15, 1.5 1);
        p.head += vec3(-0.24 * sink, 0.0, 0.12 * sink);
        p.crane += vec3(0.0, -0.05, 0.02) * sink;
        p.squash -= 0.05 * sink - 0.014 * osc(t, 0.36) * sink;
        c.score(t - self.dt, t, &[(1.7, Snore, 1.25, 0.5)]);
        for a in [1.8, 3.4] {
            if t >= a && t - self.dt < a {
                c.fx.pop(Bit::Zed, vec2(0.55, 1.75), c.rng);
            }
        }
    }

    /// Nobody is to see this page. It lies on it with all it has.
    #[optimize(size)]
    fn lies(&mut self, c: &mut Ctx) {
        if self.mids >= 9.0 {
            self.mids = 0.0;
            self.cut();
            self.both.say(c, "lay");
            self.talks = 0.0;
            c.sound(Flap, 1.1, 0.5);
            c.sound(Thud, 1.15, 0.8);
            c.soft.bounce(-1.4);
        }
        let (t, p) = (self.mids, &mut *c.pose);
        let on = back_out(part(0.0, 0.22, t));
        face(p, &mien::HUFFY, 0.0, 0.25, 1.0);
        p.lean.x -= 0.52 * on;
        p.head.x += 0.44 * on;
        p.hips += vec3(0.0, 0.03, 0.10) * on;
        p.at.y += 0.05 * on;
        wings(p, 0.95 * on, 1.10 * on);
        self.grip = 0.0;
        // With its chin it says no.
        p.head.y += 0.12 * wig(t, 4.0, 0.3, 1.0);
        self.show.book = Some(self.opened(self.times(c), 0.42 * on));
    }
    /// The page goes over all the same, and the duck with it: once round, and there it sits.
    #[optimize(size)]
    fn tumbles(&mut self, c: &mut Ctx) {
        let (t, p) = (self.rolled, &mut *c.pose);
        let u = part(0.0, 0.55, t);
        p.pivot = 0.62;
        p.roll += TAU * smooth(0.0, 1.0, u);
        p.at += vec2(-0.55 * bump(u), 0.55 * bump(u));
        wings(p, 1.6 * bump(u), 0.0);
        mien::STARTLED.on(p, 1.0);
        p.squash -= 0.14 * k!(t; 0.50 0, 0.58 1, 0.74 -0.3, 0.90 0);
        self.grip = 0.0;
        if t >= 0.55 && t - self.dt < 0.55 {
            c.sound(DuangBelly, 1.0, 0.7);
            c.soft.bounce(-1.5);
        }
        // What is on the next page waits for it.
        self.on = 0.0;
    }

    /// Corn. It is of paper, but nobody has told it. Is anybody looking?
    #[optimize(size)]
    fn tastes(&mut self, c: &mut Ctx, dt: f32, short: bool) {
        let t = if short { self.on + 0.40 } else { self.on };
        let bite = 1.18;
        let p = &mut *c.pose;
        face(p, &mien::CRAVING, 0.75, -0.25, 1.0);
        let near = smooth(0.0, 0.25, t);
        p.head += vec3(0.02 * near, 0.35 * near, 0.0);
        let about = hold(t - 0.52, 0.50, 0.08, 0.08);
        face(p, &mien::KEEN, 0.95 * k!(t; 0.52 -1, 0.72 -1, 0.80 1, 1.0 1), 0.05, about);
        p.head.y -= 0.45 * about * k!(t; 0.52 1, 0.72 1, 0.82 0, 1.0 0);
        // Snap.
        let snaps = k!(t; 1.02 0, 1.10 -0.35, 1.18 1, 1.34 0.55, 1.50 0);
        nods(p, -0.05, 0.42, -0.10, snaps);
        p.lean += vec3(-0.03, 0.10, -0.06) * snaps;
        p.crane += vec3(0.07, -0.02, 0.10) * snaps.max(0.0);
        p.beak = p.beak.max(0.85 * k!(t; 1.02 0, 1.12 1, 1.17 1, 1.20 0));
        let eats = smooth(1.24, 1.34, t) * smooth(2.55, 2.35, t);
        face(p, &mien::chewing(t), 0.0, 0.10, eats);
        let innocent = smooth(2.45, 2.60, t);
        face(p, &mien::SMILE, -0.75, 0.55, innocent);
        nods(p, 0.10, -0.42, 0.10, innocent);
        if t >= bite && t - dt < bite {
            self.ate = (self.ate + 1).min(5);
            c.sound(Crunch, 1.25, 0.85);
            for x in [0.40, 0.50, 0.60] {
                c.fx.pop(Bit::Crumb(0xF2DDAA), vec2(x, 1.10), c.rng);
            }
            c.soft.kick(Node::Head, vec3(0.5, 0.0, 0.3));
        }
        c.score(t - dt, t, &[(1.55, Chew, 1.3, 0.5), (2.35, Gulp, 1.2, 0.5)]);
        if t > 2.55 {
            self.recites(c, "corn");
        }
    }

    /// The sun: it is day. After the moon it was awake all the time.
    #[optimize(size)]
    fn sunny(&mut self, c: &mut Ctx) {
        let (t, woke) = (self.on, self.nights > 0);
        let p = &mut *c.pose;
        face(p, &mien::HAPPY, 0.55, 0.45, 1.0);
        let up = smooth(0.0, 0.10, t);
        p.squash += 0.05 * up + 0.015 * osc(t, 0.7);
        nods(p, 0.14, 0.16, -0.05, up);
        p.head.z += 0.05 * osc(t, 0.55);
        if woke {
            // Straight up, all of a sudden. Who has slept here?
            let start = hold(t, 0.62, 0.02, 0.16);
            face(p, &mien::STARTLED, 0.0, 0.0, start);
            p.beak *= 1.0 - 0.6 * start;
            p.squash += 0.08 * k!(t; 0 0, 0.08 1, 0.24 -0.3, 0.40 0.2, 0.60 0);
            nods(p, -0.06, -0.16, 0.0, start);
            p.tuft = Vec2::new(-0.18, -0.12) * start;
            let honest = hold(t - 0.72, 1.7, 0.12, 0.25);
            face(p, &mien::SMUG, 0.0, 0.1, honest);
            if t > 0.62 && (self.nights == 1 || self.nights == 4) {
                self.recites(c, "sun");
            }
        }
    }
    /// It takes the next leaf by its corner and throws it over as well. Now there is corn between the two of them, and a bit of that sticks
    /// out. It pushes it in again. It has not noticed anything. Nice weather.
    #[optimize(size)]
    fn whistles(&mut self, c: &mut Ctx) {
        let t = self.mids;
        let at = |x: f32| t >= x && t - self.dt < x;
        let (sticks, pushes) = (at(HELPED - 0.04), at(1.02) || at(1.30));
        let b = self.opened(0, 0.0);
        // Over with it.
        let over = self.leaves.over(2);
        self.show.hands[0] = (b.corner(over) + Vec3::Z * 0.05, smooth(0.0, 0.12, t) * smooth(0.62, 0.50, over) * smooth(HELPED, 0.45, t));
        // One push, and one more: then it is in.
        let out = 1.0 - 0.45 * smooth(1.02, 1.08, t) - 0.55 * smooth(1.30, 1.36, t);
        self.show.crumb = if out > 0.01 { smooth(0.26, 0.40, t) * out } else { 0.0 };
        let tap = bump(part(0.92, 1.12, t)) + bump(part(1.20, 1.40, t));
        self.show.hands[1] = (spot(&b.paper(-1.0, 0.0), vec3(-0.60 + 0.13 * tap, 0.10, 0.03)), hold(t - 0.70, 0.86, 0.16, 0.18));
        let p = &mut *c.pose;
        face(p, &mien::KEEN, 0.60, -0.75, 1.0);
        nods(p, -0.08, 0.20, -0.06, smooth(0.0, 0.10, t));
        p.lean.z += 0.10 * bump(part(0.05, HELPED, t));
        // Oh.
        let sees = smooth(HELPED, HELPED + 0.10, t);
        face(p, &mien::SURPRISED, -0.75, -0.85, sees);
        nods(p, -0.02, -0.42, 0.10, sees);
        // Is there anything?
        let sky = smooth(1.46, 1.62, t);
        face(p, &mien::CURIOUS, -0.85, 0.85, sky);
        nods(p, 0.32, 0.22, 0.02 + 0.10 * osc(t, 0.9), sky);
        p.face.purse = 0.9 * sky;
        let peek = hold(t - 2.15, 0.55, 0.08, 0.10);
        face(p, &mien::KEEN, 0.0, 0.05, peek);
        p.head.y += 0.22 * peek;
        c.score(t - self.dt, t, &[(0.94, SquishIn, 1.7, 0.4), (1.22, SquishIn, 1.9, 0.4), (1.64, Hum, 1.35, 0.4), (1.94, Hum, 1.6, 0.4), (2.80, Hum, 1.45, 0.4)]);
        if sticks {
            c.sound(Crunch, 1.5, 0.5);
            c.soft.kick(Node::Head, vec3(-0.6, 0.0, -0.4));
        }
        if pushes {
            c.fx.pop(Bit::Crumb(0xF6D36A), vec2(-0.74, 0.34), c.rng);
        }
        if t > 1.62 && t - self.dt <= 1.62 {
            self.both.say(c, "stuck");
        }
    }

    /// The moon: good night. That works every time. After a few times one half of it has seen through it.
    #[optimize(size)]
    fn sleeps(&mut self, c: &mut Ctx, dt: f32) {
        let (t, p) = (self.on, &mut *c.pose);
        let z = smooth(0.02, 0.26, t);
        let half = self.nights >= 4;
        let breath = osc(t - 0.3, 0.34);
        mien::ASLEEP.on(p, z);
        // (It leans away from the moon: that has its stick beside its cheek.)
        nods(p, -0.12, 0.0, -0.14, back_out(part(0.02, 0.42, t)));
        p.crane.y -= 0.035 * z;
        p.squash -= (0.035 - 0.016 * breath) * z;
        p.head.x += 0.018 * breath * z;
        p.beak = 0.06 * (1.0 - breath) * z;
        p.life *= 1.0 - z;
        if half {
            // One eye sleeps, the other one keeps watch over the page.
            let one = (self.nights % 2) as usize;
            let e = mien::KEEN.face.eye[one];
            p.face.eye[one] = e;
            p.face.look = [-0.5 * hold(t % 3.0, 1.4, 0.1, 0.1), -0.4];
        }
        c.score(t - dt, t, &[(0.06, Sigh, 1.5, 0.35), (0.75, Snore, 1.30, 0.5), (4.6, Snore, 1.30, 0.5)]);
        for a in [0.55, 1.7, 3.0, 4.6] {
            if t >= a && t - dt < a {
                // (Any higher there is no room left over them: they would go where the cross is.)
                c.fx.pop(Bit::Zed, vec2(0.36, 1.78), c.rng);
            }
        }
    }

    /// There are the two of them, side by side, out of paper. It has not put them there. It shuts the book; and has another look.
    #[optimize(size)]
    fn blushes(&mut self, c: &mut Ctx) {
        let (t, p) = (self.on, &mut *c.pose);
        let shy = smooth(0.35, 0.60, t);
        face(p, &mien::CURIOUS, 0.0, -0.9, 1.0);
        face(p, &mien::SHY, 0.0, -0.75, shy);
        let shuts = k!(t; 0.80 0, 1.0 1, 1.75 1, 2.0 0.35, 2.7 0.35, 3.0 0);
        // Over the edge of it, quickly: at you, and away.
        let you = hold(t - 1.15, 0.55, 0.06, 0.08);
        p.face.look = [0.75 * (1.0 - you) * smooth(0.95, 1.1, t) * smooth(1.8, 1.7, t), lerp(-0.7, 0.15, you)];
        p.head += vec3(-0.06 * k!(t; 1.7 0, 2.0 1, 2.7 1, 3.0 0), 0.22 * hold(t - 0.95, 0.85, 0.1, 0.1), 0.08 * shy);
        let mut b = self.opened(self.times(c), 0.0);
        b.open = OPEN + 0.95 * shuts;
        b.place = Book::at(MIDDLE * vec3(1.0, self.big / LARGE, 1.0) + vec3(0.0, 0.03, 0.02) * shuts, turned(-LEANS * (1.0 - 0.35 * shuts), 0.0, 0.0), self.big, b.open);
        self.show.book = Some(b);
        self.grip = 1.0 - 0.5 * shuts;
        c.score(t - self.dt, t, &[(0.98, Thud, 1.6, 0.5), (1.9, Rustle, 1.5, 0.5)]);
    }

    /// The fish has it by the beak. It is stretched long, its feet push against the book, and one wing shows where to turn.
    #[optimize(size)]
    fn caught(&mut self, c: &mut Ctx, dt: f32) {
        let t = self.on;
        let clamps = 0.24;
        if self.loose >= 0.0 {
            return self.free(c);
        }
        // Somebody turns the page: it has bitten long enough by then. Or nobody does, and it has to burp.
        if (self.over >= 0.0 && t > BITES) || t > LETS + 0.55 {
            if self.over < 0.0 {
                c.sound(Gulp, 0.6, 0.9);
                c.fx.pop(Bit::Breath, vec2(0.18, 1.12), c.rng);
            }
            self.loose = 0.0;
            self.cut();
            c.sound(Pop, 0.70, 1.0);
            c.sound(DuangHead, 1.1, 0.6);
            c.soft.kick(Node::Head, vec3(0.0, 0.8, -1.8));
            c.soft.bounce(-1.0);
            for x in [-0.42, -0.16] {
                c.fx.pop(Bit::Drop, vec2(x, 1.05), c.rng);
            }
            return self.free(c);
        }
        // What cannot get out of its beak has to stay in there; until it gets out beside the fish.
        let swells = if self.over < 0.0 { smooth(LETS + 0.55 - SWELLS, LETS + 0.40, t) } else { 0.0 };
        let (p, on) = (&mut *c.pose, smooth(clamps - 0.05, clamps + 0.03, t));
        face(p, &mien::STARTLED, 0.0, -0.75, smooth(0.0, 0.08, t));
        // Its beak is held shut.
        p.beak *= 1.0 - on;
        let tug = osc(t - clamps, 2.6) * on * (1.0 - swells);
        p.squash += 0.12 * back_out(part(clamps, clamps + 0.25, t)) + 0.02 * tug - 0.07 * swells;
        // (It pulls to the other side: so one sees its beak from there, and how long that gets.)
        p.head += vec3(0.04 - 0.05 * tug.abs() + 0.06 * swells, -0.62 * on + 0.06 * tug, 0.05 * osc(t, 1.3) * on);
        p.lean += vec3(0.09 + 0.03 * tug, 0.0, -0.10 - 0.04 * tug) * on;
        p.breath = p.breath.max(swells);
        p.cheek = p.cheek.map(|k| k.max(1.5 * swells));
        // Kicking.
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.pitch += 0.45 * osc(t * 2.6 + 0.5 * i as f32, 1.0).max(0.0) * on;
        }
        wings(p, (1.15 + 0.45 * osc(t, 4.2)) * on * (1.0 - 0.5 * swells), 0.25 * on);
        self.grip = 0.0;
        // There! That corner! And you!
        let points = smooth(BITTEN - 0.25, BITTEN, t) * (1.0 - swells);
        let you = hold((t - BITTEN - 0.75).max(0.0) % 1.9, 0.8, 0.08, 0.10) * points;
        p.face.look = [lerp(lerp(-0.5, 0.75, points), 0.0, you), lerp(-0.85, 0.25, you)];
        if self.waves > 1.6 && t > BITTEN {
            self.waves = 0.0;
        }
        // (Beside the book, not before it: no wing is long enough for that.)
        self.show.hands[0] = (vec3(0.80 * self.big / LARGE, 0.24 + 0.09 * osc(t, 2.4).abs(), 0.72), points);
        self.show.fish = [k!(t; 0 0.95, 0.18 0.95, 0.25 0.34) - 0.05 * tug + 0.16 * swells, tug + 0.4 * osc(t, 1.7)];
        self.show.bubble = 0.17 * smooth(0.25, 1.0, swells) * (1.0 + 0.04 * osc(t, 7.0));
        if t >= clamps && t - dt < clamps {
            c.sound(SquishIn, 0.9, 0.9);
            c.sound(Surprise, 1.0, 0.6);
            c.soft.kick(Node::Head, vec3(0.0, -1.5, 0.9));
            c.soft.bounce(1.2);
            c.fx.pop(Bit::Star, vec2(-0.2, 1.0), c.rng);
        }
        c.score(t - dt, t, &[(1.15, Muffled, 1.15, 0.6), (3.0, Muffled, 1.25, 0.6), (4.9, Muffled, 1.1, 0.6), (LETS + 0.60 - SWELLS, Stretch, 0.8, 0.7)]);
    }

    /// Plop. It sits down hard, and for a moment nothing moves but one eyelid. Then it has something to say about the author.
    #[optimize(size)]
    fn free(&mut self, c: &mut Ctx) {
        let (t, p) = (self.loose, &mut *c.pose);
        self.show.fish = [0.55, 0.8 * osc(t, 3.5)];
        // The fish goes home; a leaf lies down over it.
        self.up[self.page] = self.up[self.page].min(1.0 - part(0.10, 0.32, t));
        let back = k!(t; 0 0, 0.16 1, 0.34 0.75, 0.62 0);
        p.lean.x += 0.34 * back;
        // (It still looks to where the fish was: that does not go through its face on the way home.)
        p.head += vec3(0.30 * back, -0.62 * smooth(0.44, 0.24, t), 0.0);
        p.squash -= 0.13 * k!(t; 0.10 0, 0.24 1, 0.42 -0.35, 0.60 0.2, 0.80 0);
        // (Its feet stay behind the book.)
        p.foot.iter_mut().for_each(|f| f.at.z -= 0.25 * back);
        wings(p, 1.35 * back, -0.3 * back);
        self.grip = smooth(0.60, 0.85, t);
        mien::STARTLED.on(p, 1.0);
        let still = smooth(0.30, 0.40, t);
        mien::SPEECHLESS.on(p, still);
        p.life *= 1.0 - still;
        // One blink.
        let blink = hold(t - 1.02, 0.16, 0.05, 0.07);
        for e in &mut p.face.eye {
            e.lower = lerp(e.lower, -0.5, blink);
        }
        let says = smooth(1.40, 1.60, t);
        face(p, &mien::HUFFY.strong(0.7), 0.5, 0.15, says);
        nods(p, 0.10, 0.18, -0.06, says);
        if t > 1.45 && !self.alone {
            self.recites(c, "fish");
        }
        // (They shut it themselves: not before the fish is in.)
        if t > 2.9 || self.snaps && t > 0.34 {
            self.goes(Part::Shuts);
        }
    }

    /// Nobody turns them. So it blows: that bends a corner. Once more. And now with everything it has, and then all of them go, and all that
    /// is on them gets it in the face.
    #[optimize(size)]
    pub(super) fn blows(&mut self, c: &mut Ctx, was: f32) {
        self.show = Show { book: Some(self.opened(self.times(c), 0.0)), open: true, ..self.show };
        let page = self.leaves.page();
        if page != self.page {
            (self.page, self.on) = (page, 0.0);
            // Another one in its face.
            let side = if page % 2 == 0 { 1.0 } else { -1.0 };
            c.soft.kick(Node::Head, vec3(1.5 * side, 0.2, -1.3));
            c.sound(Bonk, 1.35 + 0.08 * page as f32, 0.40);
        }
        let u = self.u;
        for (i, a) in PUFFS.into_iter().enumerate() {
            let deep = DEEP[i];
            if u >= a - deep && was < a - deep {
                c.sound(Sniff, [1.2, 1.1, 0.85][i], 0.5);
            }
            if u >= a && was < a {
                c.sound(Puff, [1.35, 1.20, 0.80][i], [0.6, 0.75, 1.0][i]);
                for x in &[0.10, 0.26, 0.40][..=i] {
                    c.fx.pop(Bit::Breath, vec2(0.10 + x, 0.86 - 0.4 * x), c.rng);
                }
                if i == 2 {
                    self.hurry = true;
                    self.leaves.turn(1.0);
                }
            }
        }
        let p = &mut *c.pose;
        seat(p, 1.0);
        p.lean.x -= 0.04;
        self.grip = 1.0;
        face(p, &mien::SMILE, 0.55, -0.85, 1.0);
        for (i, a) in PUFFS.into_iter().enumerate() {
            let deep = DEEP[i];
            let draws = smooth(a - deep, a - 0.06, u) * smooth(a + 0.10, a, u);
            let full = [0.75, 1.1, 1.7][i];
            p.squash += [0.05, 0.07, 0.15][i] * draws;
            p.head.x += [0.12, 0.16, 0.24][i] * draws;
            p.lean.x += [0.03, 0.05, 0.10][i] * draws;
            p.breath = p.breath.max(draws);
            face(p, &mien::KEEN, 0.35, -0.8, draws.min(1.0) * 0.9);
            p.cheek = p.cheek.map(|k| k.max(full * draws));
            let out = hold(u - a, [0.45, 0.52, 0.70][i], 0.05, 0.18);
            face(p, &mien::HUFFY, 0.35, -0.9, out);
            p.cheek = p.cheek.map(|k| k * (1.0 - out));
            p.beak = p.beak.max(0.24 * out);
            p.head.x -= [0.12, 0.15, 0.24][i] * out;
            p.lean.x -= [0.05, 0.07, 0.13][i] * out;
            p.squash -= [0.04, 0.05, 0.09][i] * out;
        }
        // That was nothing. Did anybody see that?
        for (a, look) in [(1.15f32, 0.0f32), (2.55, 0.0)] {
            let sees = hold(u - a, 0.38, 0.07, 0.08);
            face(p, &mien::SPEECHLESS, look, 0.05, sees);
        }
        let t = u - PUFFS[2];
        // What stands up in there comes by, one after the other.
        let slaps = hold(t - 0.15, STORM, 0.05, 0.10);
        mien::TICKLED.on(p, slaps);
        p.beak *= 1.0 - 0.6 * slaps;
        nods(p, 0.10, 0.20 * osc(t, 3.1), 0.10 * osc(t, 2.3), slaps);
        wings(p, 0.6 * slaps, 0.9 * slaps);
        self.grip *= 1.0 - slaps;
        if t > STORM {
            // The last one has it over: there it lies, its feet in the air.
            let v = t - STORM;
            let falls = k!(v; 0 0, 0.22 1, 1.55 1, 1.85 0);
            p.pivot = 0.25;
            p.pitch += 0.62 * falls + 0.04 * k!(v; 0.18 0, 0.28 1, 0.42 -0.6, 0.60 0);
            p.at.y += 0.12 * bump(part(0.0, 0.24, v));
            for f in &mut p.foot {
                f.pitch += 0.35 * falls;
            }
            wings(p, lerp(0.6 * slaps, 1.2, falls), lerp(0.9 * slaps, -0.2, falls));
            self.grip = 0.0;
            p.life *= 1.0 - falls;
            mien::DIZZY.on(p, hold(v, 1.45, 0.05, 0.12));
            face(p, &mien::SMUG, 0.0, 0.1, smooth(1.45, 1.70, v));
            if v >= 0.22 && u - was > 0.0 && v - (u - was) < 0.22 {
                c.sound(Thud, 1.0, 0.9);
                c.soft.bounce(-1.5);
                c.soft.kick(Node::Belly, vec3(0.0, 1.2, 0.0));
                c.fx.pop(Bit::Puff, vec2(-0.55, 0.05), c.rng);
                c.fx.pop(Bit::Puff, vec2(0.55, 0.05), c.rng);
            }
            if v >= 0.85 && v - (u - was) < 0.85 {
                self.both.say(c, "blow");
                self.talks = 0.0;
            }
            if v > DOWN + 0.35 || self.snaps {
                self.goes(Part::Shuts);
            }
        }
        talks(c.pose, self.talks, if t > STORM { 1.0 } else { 0.0 });
        let wind = self.leaves.flying().map(|f| bump(f.1)).fold(0.0, f32::max);
        c.pose.tuft += LIMP * wind;
        // The fish has had a look, too.
        self.show.fish = [0.5, 0.6 * osc(self.t, 3.0)];
        if self.pages[self.page] == Leaf::Fish {
            self.up[self.page] = self.up[self.page].min(bump(part(0.0, 0.42, self.on)));
        }
    }
}
