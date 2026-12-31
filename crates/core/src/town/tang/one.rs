//! One of them in the pond: where it is, what it does, and how it is drawn. All of them share one body of large triangles, bent for each
//! in turn (as town/guest.rs does with that of our duck).
use super::{msg, pinch, tumble};
use crate::acts::keys::{k, osc};
use crate::acts::visit::guest::{boxed, face, sits, talks, waddles, whistles};
use crate::canvas::Canvas;
use crate::dress::Dress;
use crate::grow::{body, card::aged, Grow};
use crate::life::Life;
use crate::mien;
use crate::pose::Pose;
use crate::props::crate_box::Words;
use crate::props::parcel::{Carton, Parcel};
use crate::raster::Raster;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig, TILT};
use crate::soft::Soft;
use crate::town::card::Card;
use crate::util::{bump, glide, hold, lerp, part, smooth, Rng};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::TAU;

/// Its picture reaches so far to each side of its feet, above them and below (duck units).
pub const SIDE: f32 = 1.55;
pub const UP: f32 = 2.6;
pub const LOW: f32 = 0.35;

/// How long what the buttons ask for lasts, in seconds: wave, sit, hop, wiggle, turn away, bow, spin, flap.
pub const ACTS: [f32; 8] = [2.6, 6.0, 1.2, 2.7, 3.0, 2.9, 2.1, 2.2];
/// It comes out of the reeds, tail first, in so many seconds; then it finds out that it has come.
pub const COMES: f32 = 1.9;
/// Whoever ran into somebody, or was run into, is over it after so many seconds.
pub const HIT: f32 = 2.5;

/// From here to there (duck units), begun at that time (milliseconds of the server).
#[derive(Clone, Copy)]
pub struct Walk {
    pub from: Vec2,
    pub to: Vec2,
    pub since: f64,
}
impl Walk {
    pub fn stands(at: Vec2) -> Self {
        Walk { from: at, to: at, since: 0.0 }
    }
    fn secs(&self) -> f32 {
        self.from.distance(self.to) / (msg::SPEED * 0.01)
    }
    pub fn at(&self, now: f64) -> Vec2 {
        let k = ((now - self.since) / 1000.0) as f32 / self.secs().max(1e-3);
        self.from.lerp(self.to, k.clamp(0.0, 1.0))
    }
    /// When it gets there.
    pub fn done(&self) -> f64 {
        self.since + self.secs() as f64 * 1000.0
    }
    pub fn goes(&self, now: f64) -> bool {
        now >= self.since && ((now - self.since) / 1000.0) as f32 <= self.secs() && self.from != self.to
    }
}

/// Somebody has it by a cheek: who, how far that is drawn (right, up; duck units), when we heard of it last.
#[derive(Clone, Copy)]
pub struct Pull {
    pub by: usize,
    pub d: Vec2,
    pub t: f64,
}

/// What the rope or the corn has it do in this moment. `way`: to the right (1) or to the left (-1).
#[derive(Clone, Copy, Default)]
pub enum Part {
    #[default]
    None,
    /// It turns the rope with the wing on this side (0: that on the right), which is so far on its way round (0 to 1).
    Turns(usize, f32),
    /// It leaps: so far on its way (0 to 1; 1: it stands; below 0: it is about to); and how hard that is by now (0 to 1).
    Leaps(f32, f32),
    /// It has been brought down, and falls that way.
    Fell(tumble::Fall),
    /// Its beak has hold of something there (how far to the right, and to us), which is that way; how hard it pulls (0 to 1).
    Tugs(Vec2, f32, f32),
    /// There is no room at the corn: it hops about behind the others.
    Wants(f32),
    /// So many seconds ago it has got it (and went over backwards, or caught it standing: 0), or has not (and has pulled: 1, or not: 0).
    Eats(f32, f32),
    Sulks(f32, f32),
    /// Nobody else is there: it sits, and leans on what is behind it, since so many seconds.
    Rests(f32, f32),
}

/// It has a look at something that way (right: 1), since then; or only looks as if it had not.
#[derive(Clone, Copy)]
pub struct Aside {
    pub t: f64,
    pub way: f32,
    pub looks: bool,
}

enum Flesh {
    Duck { dress: Box<Dress>, looks: body::Look, grow: Box<Grow> },
    Carton(Box<Parcel>, Carton),
}

pub struct One {
    pub card: Card,
    flesh: Flesh,
    pub walk: Walk,
    /// Where it is by now; so far beside that it has been pushed, or what we had thought ourselves was wrong; and how high it leaps.
    pub at: Vec2,
    pub slip: Vec2,
    pub up: f32,
    /// What it does takes it so far from there; and so far others press it aside.
    pub off: Vec2,
    pub nudge: Vec2,
    /// So far from its place it stood when the corn slipped out of its beak.
    tug: Vec2,
    /// Since when it is there; when it ran into somebody, and which way that sent it; when a cheek slipped out of its wing.
    pub came: f64,
    pub hit: Option<(f64, Vec2)>,
    pub sat: Option<(f64, f32)>,
    pub aside: Option<Aside>,
    pub hand: Option<pinch::Hand>,
    /// Its beak, from the place it stands on: to the right, and up.
    pub beak: Vec2,
    reach: [Reach; 2],
    air: bool,
    yaw: f32,
    went: f32,
    age: f32,
    pub act: Option<(u8, f64)>,
    pub part: Part,
    /// What it says, since when, and how many times it has said something.
    pub said: (&'static str, f64, u32),
    /// That was an answer to something.
    pub must: bool,
    /// By the cheek on the right of the picture, and by that on the left.
    pub pulls: [Option<Pull>; 2],
    pub soft: Soft,
    life: Life,
    pub(super) pose: Pose,
    was: Vec3,
    /// How many pictures a second it is worth, and for how long it has had none.
    pub pace: f32,
    pub since: f32,
}

impl One {
    pub fn new(card: Card, at: Vec2) -> Self {
        let (young, stage, up) = aged(card.stage as u8);
        let grow = Grow { young, stage, up, ..Grow::default() };
        let flesh = if card.species == 1 {
            Flesh::Duck { dress: Box::new(Dress::on(card.wear)), looks: body::Look::capped(&grow, card.wear), grow: Box::new(grow) }
        } else {
            Flesh::Carton(Box::new(Parcel::new(card.species, Words(&["不是", "快递"], 0.27, false), 0)), Carton::default())
        };
        One {
            card, flesh, walk: Walk::stands(at), at, slip: Vec2::ZERO, up: 0.0, off: Vec2::ZERO, nudge: Vec2::ZERO, tug: Vec2::ZERO, came: 0.0, hit: None, sat: None, aside: None, hand: None, beak: vec2(0.0, 1.0),
            reach: Default::default(), air: false, yaw: 0.0, went: 0.0, age: 0.0, act: None, part: Part::None, said: ("", 0.0, 0), must: false, pulls: [None; 2],
            soft: Soft::default(), life: Life::default(), pose: Pose::default(), was: at.extend(0.0), pace: 60.0, since: 1.0,
        }
    }
    pub fn duck(&self) -> bool {
        matches!(self.flesh, Flesh::Duck { .. })
    }
    pub fn size(&self) -> f32 {
        match &self.flesh {
            Flesh::Duck { grow, .. } => body::size(grow),
            _ => 1.0,
        }
    }
    pub fn says(&mut self, words: &'static str, now: f64) {
        self.said = (words, now, self.said.2 + 1);
    }
    /// Its words, as long as it takes to read them.
    pub fn words(&self, now: f64) -> &'static str {
        if self.said.2 > 0 && now - self.said.1 < 2600.0 { self.said.0 } else { "" }
    }
    /// A new way, wherever it is just now: what is between the two of them it makes up for on the way.
    pub fn goes(&mut self, w: Walk, now: f64) {
        self.slip += self.at - w.at(now);
        self.walk = w;
        self.at = w.at(now);
    }

    /// Where people see it.
    pub fn place(&self) -> Vec2 {
        self.at + self.slip + self.off + self.nudge
    }
    /// It has come just now, out of the reeds on the left.
    pub fn comes(&mut self, now: f64) {
        self.came = now;
        self.off.x = -self.at.x - 1.2;
        self.was = self.place().extend(0.0);
    }
    pub fn coming(&self, now: f64) -> bool {
        now - self.came < COMES as f64 * 1000.0
    }
    /// It has not got the corn.
    fn stuck(&self) -> bool {
        matches!(self.part, Part::Sulks(..))
    }
    /// Nothing goes on with it.
    pub fn idle(&self, now: f64) -> bool {
        let over = |t: f64, secs: f32| now - t > secs as f64 * 1000.0;
        matches!(self.part, Part::None) && !self.walk.goes(now) && !self.coming(now) && self.hand.is_none() && self.pulls.iter().all(|p| p.is_none())
            && self.act.is_none_or(|a| over(a.1, ACTS[a.0 as usize % ACTS.len()])) && self.hit.is_none_or(|h| over(h.0, HIT)) && self.sat.is_none_or(|s| over(s.0, tumble::SAT))
    }

    /// Everything about it moves on.
    pub fn step(&mut self, now: f64, dt: f32, rng: &mut Rng) {
        let walks = self.walk.goes(now);
        let before = self.at + self.off;
        self.at = self.walk.at(now);
        self.slip *= (-dt / 0.12).exp();
        self.since += dt;
        self.age += dt;
        // (Nobody has said that they let go: then they have gone.)
        self.pulls.iter_mut().for_each(|p| *p = p.filter(|p| now - p.t < 3000.0));
        let pulled = [0, 1].map(|i| self.pulls[i].map_or(0.0, |p| 1.0f32.min(p.d.length() / 0.3)));
        let ago = |t: f64| ((now - t) / 1000.0) as f32;
        let mut p = Pose { curious: 0.0, ..Pose::default() };
        let d = self.walk.to - self.walk.from;
        let turned = if walks { d.x.atan2(d.y).clamp(-2.4, 2.4) } else { 0.0 };
        glide(&mut self.yaw, turned, 0.06, dt);
        p.yaw = self.yaw;
        (self.up, self.reach) = (0.0, Default::default());
        // Where all this takes it, and how soon.
        let (mut want, mut soon) = (Vec2::ZERO, 0.03);
        let on = [self.came, self.hit.map_or(0.0, |h| h.0), self.sat.map_or(0.0, |s| s.0), self.aside.map_or(0.0, |a| a.t)].map(ago);
        if walks || self.coming(now) {
            waddles(&mut p, self.went / self.size(), 1.0);
        }
        if on[0] < COMES + 0.8 {
            want.x -= (self.at.x + 1.2) * (1.0 - part(0.0, COMES, on[0]).powf(0.8));
            arrives(&mut p, on[0]);
            self.up += 0.13 * bump(part(COMES, COMES + 0.24, on[0]));
        }
        let mut busy = walks || on[0] < COMES + 0.8 || !matches!(self.part, Part::None);
        if let Some(a) = self.aside.filter(|a| on[3] < 3.0 && on[3] > 0.0 && !busy && a.t > self.hit.map_or(0.0, |h| h.0)) {
            glances(&mut p, on[3] + if a.looks { 0.0 } else { 0.95 }, a.way);
        }
        if let Some((k, t)) = self.act.filter(|a| ago(a.1) < ACTS[a.0 as usize % ACTS.len()] && !walks && matches!(self.part, Part::None)) {
            self.does(&mut p, k as usize % ACTS.len(), ago(t));
            busy = true;
        }
        if let Some((_, way)) = self.hit.filter(|_| (0.0..HIT).contains(&on[1])) {
            want += way * (0.55 * k!(on[1]; 0 0, 0.13 1, 0.24 0.85, 0.5 0));
            self.up += 0.12 * bump(part(0.0, 0.22, on[1]));
            tumble::hit(&mut p, on[1], if way.x < 0.0 { -1.0 } else { 1.0 }, if walks { 0.25 } else { 1.0 });
            busy = true;
        }
        if let Some((_, way)) = self.sat.filter(|_| (0.0..tumble::SAT).contains(&on[2])) {
            want.x += way * tumble::sat(&mut p, on[2], way);
            busy = true;
        }
        if let Some(h) = self.hand.filter(|_| !busy) {
            pinch::reaches(&mut p, &mut self.reach, &h, self.age);
            want += h.lead;
            (soon, busy) = (0.05, true);
        }
        want += self.plays(&mut p);
        // Two hands, one face.
        pinch::pulled(&mut p, pulled);
        if !self.words(now).is_empty() {
            talks(&mut p, ago(self.said.1));
        }
        pinch::cheeks(&mut self.soft, &self.pulls, dt);
        if let Flesh::Duck { grow, .. } = &self.flesh {
            self.life.add(&mut p, dt, rng, None, 0.0, 15.0);
            body::shapes(grow, &self.reach, &mut p);
            self.life.settle(&mut p.face, dt);
        }
        // Whoever has bitten into something is where its beak is.
        let beak = if self.duck() { Rig::drawn(&p, &self.soft, BEAK).truncate() } else { vec2(0.62 * p.yaw.clamp(-1.0, 1.0), 0.80) };
        self.beak = beak * self.size() + Vec2::Y * self.up;
        if let Part::Tugs(to, _, _) = self.part {
            want = to - self.at - vec2(self.beak.x, 0.0);
            self.tug = want;
        } else if let Part::Eats(t, _) | Part::Sulks(t, _) = self.part {
            // (There it falls over, or stands about. Then it goes back as if it had never been there.)
            want += self.tug * smooth(2.45, if self.stuck() { 1.25 } else { 1.9 }, t);
            soon = 0.07;
        } else {
            self.tug = Vec2::ZERO;
        }
        glide(&mut self.off.x, want.x, soon, dt);
        glide(&mut self.off.y, want.y, soon, dt);
        self.went += (self.at + self.off).distance(before);
        let here = self.place().extend(self.up);
        let moved = here - std::mem::replace(&mut self.was, here);
        // Belly and curl come down a little later than its feet.
        if std::mem::replace(&mut self.air, self.up > 0.03) && !self.air {
            self.soft.bounce(-2.2);
        }
        self.soft.sway(&mut p, dt);
        self.soft.step(dt, &Rig::anchors(&p), vec3(moved.x, moved.z, moved.y));
        if let Flesh::Carton(_, b) = &mut self.flesh {
            *b = Carton { at: vec3(0.0, p.at.y.max(0.0), 0.0), ..boxed(&p, &Carton::default(), (now / 1000.0 % 1000.0) as f32) };
        }
        self.pose = p;
        let hands = pulled[0] + pulled[1] > 0.0;
        self.pace = if hands { 60.0 } else { self.soft.pace(100.0).max(if busy { 30.0 } else { 8.0 }) };
    }

    /// What the buttons ask for. None of it goes as it was meant to.
    #[optimize(size)]
    fn does(&mut self, p: &mut Pose, k: usize, t: f32) {
        let all = ACTS[k];
        let on = hold(t, all, 0.15, 0.25);
        match k {
            0 => {
                // It waves. Nobody waves back: its head itched, that was all.
                let (waves, itches) = (hold(t, 1.05, 0.15, 0.12), hold(t - 1.1, 1.45, 0.18, 0.25));
                p.wing[0].raise += (1.10 + 0.44 * osc(t, 2.9)) * waves;
                let itch = vec3(0.60 + 0.03 * osc(t, 6.5), 1.52 + 0.07 * osc(t, 6.5), 0.22);
                self.reach[0] = Reach { to: itch, along: vec3(-0.35, 1.0, 0.0), out: Vec3::X, round: 0.1, grip: itches };
                p.head.z += 0.10 * waves + (0.24 + 0.03 * osc(t, 6.5)) * itches;
                face(p, &mien::HAPPY, 0.0, 0.1, waves);
                whistles(p, t, -1.0, itches);
            }
            1 => {
                // Down it sits, and nods off, and tips over, and has not slept at all.
                sits(p, on);
                let nods = k!(t; 1.0 0, 2.5 0.55, 3.15 1, 3.3 -0.35, 3.6 0, 4.1 0, 5.3 0.7, 5.6 0);
                p.lean.z += 0.42 * nods;
                p.head += vec3(-0.22 * nods.max(0.0), 0.0, 0.30 * nods);
                mien::drowsy(0.75 * nods.max(0.0)).on(p, on);
                face(p, &mien::STARTLED, 0.0, 0.3, hold(t - 3.15, 0.5, 0.05, 0.2));
            }
            2 => {
                // It comes down as a pancake.
                self.up = 0.62 * bump(part(0.16, 0.62, t));
                p.squash *= 1.0 - 0.14 * hold(t, 0.18, 0.12, 0.05) + 0.10 * bump(part(0.16, 0.5, t)) - 0.46 * k!(t; 0.60 0, 0.68 1, 0.86 0.85, 1.0 -0.18, 1.2 0);
                p.wing.iter_mut().for_each(|w| w.raise += 1.4 * hold(t, 0.66, 0.2, 0.05) + 0.9 * hold(t - 0.62, 0.4, 0.05, 0.2));
                face(p, &mien::HAPPY, 0.0, 0.6, hold(t, 0.62, 0.1, 0.05));
                face(p, &mien::TICKLED, 0.0, 0.0, hold(t - 0.6, 0.5, 0.05, 0.15));
            }
            3 => {
                // It gets carried away by its own bottom.
                let (more, slips) = (smooth(0.1, 1.7, t) * smooth(1.85, 1.7, t), hold(t - 1.75, 0.6, 0.08, 0.2));
                let w = osc(t, 2.3);
                p.hips.x += 0.17 * w * more + 0.20 * slips;
                p.tail.x += 1.3 * osc(t, 4.6) * more;
                p.lean.z += 0.18 * w * more - 0.50 * slips;
                p.foot[1].at += Rig::just(vec3(-0.12, 0.17, 0.0)) * slips;
                p.wing.iter_mut().for_each(|w| w.raise += 0.45 * more + 1.35 * slips);
                face(p, &mien::BLISS, 0.0, 0.0, smooth(0.0, 0.2, t) * smooth(1.85, 1.75, t));
                face(p, &mien::STARTLED, 0.0, 0.0, slips);
                whistles(p, t, 1.0, smooth(2.25, 2.4, t) * smooth(all, all - 0.15, t));
            }
            4 => {
                // It does not want to see anybody. Is anybody looking?
                p.yaw += k!(t; 0 0, 0.35 2.75, 1.1 2.75, 1.35 1.45, 1.9 1.45, 2.05 2.85, 2.55 2.85, 3.0 0);
                p.head.x += 0.20 * on;
                p.tail.x += 0.9 * osc(t, 4.0) * hold(t - 0.4, 0.6, 0.1, 0.1);
                face(p, &mien::HUFFY, -0.9, 0.2, on);
            }
            5 => {
                // So polite that it does not get up again.
                let (down, stuck) = (k!(t; 0 0, 0.45 0.62, 0.7 0.62, 1.0 1.08, 1.1 1.0, 2.2 1.0, 2.42 -0.16, 2.65 0.05, 2.9 0), hold(t - 1.05, 1.2, 0.1, 0.1));
                (p.pivot, p.pitch) = (0.35, -1.12 * down);
                p.lean.x -= 0.15 * down.max(0.0);
                p.at.y += 0.42 * down.max(0.0) + 0.05 * osc(t, 3.0).abs() * stuck;
                p.wing.iter_mut().for_each(|w| w.raise += 0.35 * down.max(0.0) + (0.7 + 0.6 * osc(t, 6.0)) * stuck);
                p.tail.x += osc(t, 5.0) * stuck;
                p.roll += 0.07 * osc(t, 3.0) * stuck;
                face(p, &mien::SMUG, 0.0, -0.6, on);
                face(p, &mien::STARTLED, 0.0, 0.8, hold(t - 0.95, 1.4, 0.1, 0.1));
            }
            6 => {
                // Once round, and a bit. That was the idea, of course.
                let off = 1.05;
                p.yaw += (TAU + off) * smooth(0.0, 1.05, t) - off * smooth(1.62, 1.82, t);
                self.up += 0.12 * bump(part(1.60, 1.84, t));
                p.lean.z += 0.13 * osc(t, 1.6) * hold(t - 1.0, 0.6, 0.1, 0.1);
                p.wing.iter_mut().for_each(|w| w.raise += 0.9 * hold(t, 1.1, 0.15, 0.2));
                mien::dizzy(t).on(p, hold(t - 0.95, 0.65, 0.06, 0.06));
                face(p, &mien::SMUG, 0.0, 0.0, smooth(1.65, 1.8, t) * on);
            }
            _ => {
                // It flies! As high as a hand is wide. Then it has to sit down.
                let (up, tired) = (hold(t, 1.35, 0.7, 0.10), hold(t - 1.35, 0.85, 0.08, 0.2));
                self.up = up * (0.20 + 0.07 * osc(t, 6.0));
                p.wing.iter_mut().for_each(|w| w.raise += (1.1 + 1.0 * osc(t, 6.0)) * hold(t, 1.4, 0.12, 0.08) + 0.35 * tired);
                p.foot.iter_mut().zip([1.0, -1.0]).for_each(|(f, m)| f.pitch += 0.6 * osc(t, 3.5) * m * up - 0.4 * up);
                p.squash *= 1.0 + 0.07 * up - (0.17 + 0.05 * osc(t, 2.6)) * tired;
                face(p, &mien::KEEN, 0.0, 0.9, hold(t, 1.4, 0.1, 0.1));
                face(p, &mien::LISTLESS, 0.0, -0.4, tired);
                p.beak = lerp(p.beak, 0.45, tired);
                p.face.tongue = p.face.tongue.max(tired);
            }
        }
    }

    /// Its part in what they do together. Gives how far that takes it from its place.
    #[optimize(size)]
    fn plays(&mut self, p: &mut Pose) -> Vec2 {
        let mut off = Vec2::ZERO;
        match self.part {
            Part::None => {}
            Part::Turns(i, u) => {
                let (m, (s, c)) = ([1.0, -1.0][i], (u * TAU).sin_cos());
                p.yaw = 0.42 * m;
                if self.duck() {
                    self.reach[i] = Reach { to: tumble::grip(i, u), along: vec3(m, -0.25 * c, 0.2), out: Vec3::Y, round: 0.0, grip: 1.0 };
                } else {
                    // (It has no wings. It turns with all it has.)
                    p.yaw = m * 0.3 + 1.1 * s;
                    p.lean.z += 0.16 * c;
                }
                p.squash *= 1.0 - 0.05 * c;
                p.lean.z += 0.07 * m * c;
                p.head.x -= 0.10 * c;
                face(p, &mien::SMUG, m, 0.0, 1.0);
            }
            Part::Leaps(u, hard) => {
                let (up, waits) = (bump(u), smooth(-1.0, -0.4, u) * (u < 0.0) as u8 as f32);
                self.up = 0.52 * up;
                p.squash *= 1.0 + 0.05 * up - 0.13 * waits;
                p.wing.iter_mut().for_each(|w| w.raise += (0.9 + 0.7 * hard) * up);
                p.foot.iter_mut().for_each(|f| f.pitch -= 0.55 * up);
                p.head.x += 0.08 * up;
                // First it is child's play, then it takes all its mind, then its teeth.
                face(p, &mien::SMUG, 0.0, 0.0, 1.0);
                face(p, &mien::KEEN, 0.0, -0.3, smooth(0.18, 0.34, hard));
                if hard > 0.55 {
                    let k = smooth(0.55, 0.75, hard);
                    face(p, &mien::TICKLED, 0.0, 0.0, 1.0);
                    (p.face.smile, p.face.purse, p.beak) = (-0.9, 0.0, 0.05);
                    p.flush = p.flush.max(0.34 * k);
                    p.cheek = [0.55 * k; 2];
                    p.lean.z += 0.05 * osc(self.age, 9.0) * k;
                }
            }
            Part::Fell(f) => off = tumble::falls(p, &f, self.duck()),
            Part::Tugs(_, way, hard) => {
                let shakes = osc(self.age, 4.5 + 2.0 * hard) * hard;
                p.yaw = 1.15 * way + 0.12 * shakes;
                p.lean.x += 0.10 + 0.48 * hard;
                p.head.x -= 0.28 * hard;
                p.squash *= 1.0 - 0.06 * hard;
                p.wing.iter_mut().for_each(|w| w.raise += (0.45 + 0.35 * shakes) * hard);
                p.foot[0].pitch += 0.35 * hard;
                p.foot[1].pitch += 0.35 * hard;
                p.tail.x += 0.8 * shakes;
                face(p, &if hard > 0.6 { mien::TICKLED } else { mien::KEEN }, way, -0.3, 1.0);
                (p.beak, p.face.tongue) = (0.34, 0.0);
            }
            Part::Wants(way) => {
                self.up = 0.20 * osc(self.age, 1.7).abs();
                p.yaw = 0.7 * way;
                p.wing.iter_mut().for_each(|w| w.raise += 0.9);
                face(p, &mien::CRAVING, way, 0.0, 1.0);
            }
            Part::Eats(t, way) => off = tumble::eats(p, t, way),
            Part::Sulks(t, way) => {
                off = tumble::sulks(p, t, way);
                waddles(p, self.went / self.size(), bump(part(1.25, 2.45, t)) * self.tug.length().min(1.0));
            }
            Part::Rests(t, way) => {
                // It has its back to it, and so has that. Nobody has arranged this.
                let k = smooth(0.0, 0.4, t);
                sits(p, k);
                p.yaw = lerp(p.yaw, 1.05 * way, k);
                p.lean.x += 0.10 * k;
                p.head += vec3(0.10 + 0.05 * osc(t, 0.16), 0.0, 0.0) * k;
                face(p, &mien::SHY, 0.5 * way, 0.7, k);
            }
        }
        off
    }

    /// Its picture, `unit` pixels to a duck unit, as large as its room is; its feet stand at the same place of every one of them.
    pub fn draw(&self, rig: &mut Rig, r: &mut Raster, sheet: &mut Canvas, unit: f32) {
        let (w, h) = size(unit);
        if (r.w, r.h) != (w, h) {
            r.resize(w, h);
            rig.trim();
        }
        sheet.clear(w, h);
        r.still = 0.2;
        let own = Cam::new(w as f32 * 0.5, feet(unit), unit * self.size(), TILT);
        rig.reach = self.reach;
        rig.bend(&self.pose, &self.soft, &own);
        let duck = match &self.flesh {
            Flesh::Duck { dress, looks, .. } => {
                rig.pin(&self.pose, &self.soft);
                dress.draw(rig, &own);
                looks.draw(rig, &own);
                if let Part::Sulks(t, way) = self.part {
                    if way != 0.0 && t < tumble::STUCK {
                        let beak = rig.hook(Hook::Beak);
                        super::cob::kernel(rig, &beak, &own);
                    }
                }
                true
            }
            Flesh::Carton(p, b) => {
                p.draw(rig, b, &own);
                false
            }
        };
        rig.draw(r, &mut sheet.px, &self.pose, duck, own.unit);
        if duck {
            rig.rim(sheet, unit / 100.0, false, None);
        }
        rig.reach = Default::default();
    }
}

/// The tip of its beak, at rest.
const BEAK: Vec3 = vec3(0.0, 1.03, 0.76);

/// It walks backwards, as if it was just leaving. Then it looks up.
#[optimize(size)]
fn arrives(p: &mut Pose, t: f32) {
    let (back, oh) = (smooth(COMES + 0.18, COMES, t), hold(t - COMES, 0.8, 0.08, 0.35));
    p.yaw = -1.15 * back;
    p.head.x -= 0.08 * back;
    face(p, &mien::SHY, -0.9, 0.1, back);
    face(p, &mien::STARTLED, 0.0, 0.1, oh);
    p.wing.iter_mut().for_each(|w| w.raise += 0.8 * oh);
    p.squash *= 1.0 + 0.07 * oh;
}
/// One look over there. Then there is something in the sky.
#[optimize(size)]
fn glances(p: &mut Pose, t: f32, way: f32) {
    let (looks, not) = (hold(t - 0.05, 0.85, 0.10, 0.10), hold(t - 0.92, 1.9, 0.12, 0.35));
    p.yaw += 0.55 * way * looks - 0.40 * way * not;
    p.head.y += 0.40 * way * looks;
    face(p, &mien::CURIOUS, way, 0.0, looks);
    whistles(p, t, -way, not);
}

/// How large such a picture is, and how far below its top the ground is.
pub fn size(unit: f32) -> (usize, usize) {
    ((2.0 * SIDE * unit).ceil() as usize, ((UP + LOW) * unit).ceil() as usize)
}
pub fn feet(unit: f32) -> f32 {
    (UP * unit).floor()
}

/// The neighbour lives there. Nobody sends word of it: where it goes at a time follows from the number of the pond, for everybody alike.
pub fn strolls(seed: u32, now: f64) -> Vec2 {
    const STAYS: f64 = 9000.0;
    let mut r = Rng::new(((now / STAYS) as u64).wrapping_mul(0x9E37_79B9) ^ seed as u64);
    // It is no great walker.
    if r.chance(0.6) { vec2(8.6, 2.2) } else { vec2(r.range(6.0, 9.2), r.range(1.2, 5.6)) }
}
