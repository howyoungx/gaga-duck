//! Let go at the very top of the screen it sticks to that by its feet, hangs there head down, and takes itself for a lamp: the curl is
//! the cord. Drawn at, it clicks, and lights up; now and then it does so when it likes. Drawn far down it comes off, and left alone it
//! falls asleep and drops on its head.
use super::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::hand::Hold;
use crate::lines::{lines, Say};
use crate::mien::{self, Mien};
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::{Cam, Region, Rig, TILT};
use crate::soft::{Node, SCALP};
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, lerp, part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "lamp";
/// The hand lets go so near to the upper edge, and not faster than this (duck units, a second).
const BRIM: f32 = 0.35;
pub const SLOW: f32 = 5.0;
/// So far below the edge its spot is: there it could stand as well (see `Pet::keep`).
const LOW: f32 = 2.12;
/// Its toes are nearer to us than its heels, and are seen as well.
const TOES: f32 = 0.09;
const MIDDLE: f32 = 0.46 * SCALP.y;
/// It has turned over; then one foot sticks, and the other one.
const TURNS: f32 = 0.28;
const STICKS: [f32; 2] = [TURNS, TURNS + 0.14];
/// Drawn so far the cord clicks (duck units), and at most once in so many seconds.
pub const CLICK: f32 = 0.18;
const AGAIN: f32 = 0.25;
/// Drawn down so far, for so long, it comes off.
const OFF: (f32, f32) = (1.0, 0.35);
/// Nobody touches it: it drops off.
const ALONE: f32 = 40.0;
/// So long it hangs by one foot: drawn off, asleep.
const ONE: [f32; 2] = [0.80, 1.10];
const FALLS: f32 = 0.36;
/// Head first: so long, so deep; and then it lies there flat.
const DIVES: (f32, f32) = (0.30, 0.65);
const FLAT: f32 = 2.7;
const GETS_UP: f32 = 0.42;
/// So long the curl of one that has been a lamp goes on clicking (seconds).
pub const LASTS: f64 = 1200.0;
const WARM: u32 = 0xFFC84A;

const LIT: Mien = Mien { face: Face { eye: [Eye { size: 1.16, ..mien::SURPRISED.face.eye[0] }; 2], smile: 0.75, blush: 1.2, pupil: 0.95, purse: 0.0, ..mien::SURPRISED.face }, beak: 0.34, ..mien::SURPRISED };

/// Have these fingers let go of it at the ceiling?
pub fn put(p: &Pet, h: &Hold) -> bool {
    let (a, u) = (p.area(), p.unit());
    let above = Vec2::new(h.to.x.clamp(a.x, a.x + a.w - 1.0), a.y - 0.5 * u);
    h.lifted && h.to.y - a.y < BRIM * u && p.sign.is_none() && !p.bedtime() && !p.world.hush && !p.areas.iter().any(|b| b.holds(above))
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Called for: it leaps up there from where it stands.
    Leaps,
    Hangs,
    /// By one foot. Asleep?
    One(bool),
    Falls,
    Dives,
    Flat,
    GetsUp,
    Stands,
}

pub struct Ceiling {
    phase: Phase,
    /// Seconds in this phase; and since it stuck.
    t: f32,
    /// It turns over this way.
    way: f32,
    /// Eyes (right and left of a duck that stands) and belly: is there light? And how much of that shows.
    lit: [bool; 3],
    glow: [f32; 3],
    /// Clicks; at which one it has ideas of its own; how many came in a row, and when the last one did.
    clicks: u32,
    due: u32,
    row: u32,
    last: f32,
    /// The cord is drawn; it will light up by itself in so many seconds; it flickers, for so long by now.
    drawn: bool,
    late: Option<f32>,
    wild: Option<f32>,
    /// Seconds nobody has touched it, it has been drawn far, and it has been dark.
    alone: f32,
    far: f32,
    dark: f32,
    long: f32,
    says: u32,
    belly: bool,
    /// Where feet, head and belly are on the stage, for its light.
    spots: [Vec3; 3],
    from: Vec2,
}

impl Ceiling {
    /// `roll`: how it hung in the hand. None: somebody has called for it, and it has to get up there.
    pub fn new(roll: Option<f32>) -> Self {
        let way = roll.map_or(1.0, |r| if r < 0.0 { -1.0 } else { 1.0 });
        Ceiling {
            phase: if roll.is_some() { Phase::Hangs } else { Phase::Leaps }, t: 0.0, way, lit: [false; 3], glow: [0.0; 3], clicks: 0, due: 3, row: 0,
            last: -9.0, drawn: false, late: None, wild: None, alone: 0.0, far: 0.0, dark: 0.0, long: 0.0, says: 0, belly: false, spots: [Vec3::ZERO; 3], from: Vec2::ZERO,
        }
    }
    fn go(&mut self, to: Phase) {
        (self.phase, self.t) = (to, 0.0);
    }
    /// At most four times while it hangs there.
    #[inline(never)]
    fn says(&mut self, c: &mut Ctx, say: Say) {
        self.says += 1;
        if self.says > 4 && matches!(say, Say::Ceiling | Say::LampOwn) || !c.settings.talk || c.world.hush {
            return;
        }
        // (The last of the first ones is about the cord.)
        let (name, n) = match say { Say::Ceiling => ("Ceiling", 3), Say::LampOwn => ("LampOwn", 4), Say::LampWild => ("LampWild", 4), Say::LampDown => ("LampDown", 4), _ => ("LampFell", 4) };
        let i = c.bags.open(name, 0, n, c.rng);
        c.say(lines(say)[i].0);
    }

    /// The cord has clicked.
    fn click(&mut self, c: &mut Ctx) {
        c.sound(Sound::Switch, if self.lit[0] { 0.92 } else { 1.06 }, 1.0);
        if self.wild.is_some() {
            return;
        }
        self.row = if self.t - self.last < 1.2 { self.row + 1 } else { 1 };
        (self.last, self.clicks, self.late) = (self.t, self.clicks + 1, None);
        let on = self.lit.contains(&true);
        if self.row > 4 {
            (self.wild, self.row, self.due) = (Some(0.0), 0, self.clicks + 3);
        } else if self.clicks < self.due {
            self.lit = [!on, !on, false];
        } else {
            self.due += if self.clicks == 3 { 1 } else { 3 + c.rng.below(2) as u32 };
            if on {
                // Only half of it goes out.
                self.lit = [self.lit[2], true, false];
            } else if self.belly {
                self.belly = false;
                self.lit = [false, false, true];
                self.says(c, Say::LampOwn);
            } else {
                (self.late, self.belly) = (Some(1.1), true);
            }
        }
        self.dark = 0.0;
        if self.clicks == 1 && c.settings.talk {
            self.says += 1;
            c.say(lines(Say::Ceiling)[3].0);
        }
    }

    /// What people do with it, and what it does with its light.
    fn lamp(&mut self, c: &mut Ctx) {
        let (dt, before) = (c.dt, self.t - c.dt);
        for (at, pitch) in STICKS.into_iter().zip([1.0, 1.2]) {
            if self.t >= at && before < at {
                c.sound(Sound::Pop, pitch, 0.9);
                c.soft.bounce(1.7);
                for n in [Node::Belly, Node::CheekL, Node::CheekR, Node::Tuft] {
                    c.soft.kick(n, Vec3::new(0.3 * self.way, -1.6, 0.0));
                }
            }
        }
        let held = c.hand.hold.filter(|_| self.t > STICKS[1]);
        let pull = c.hand.drawn(c.spot, c.unit);
        self.alone = if held.is_some() { 0.0 } else { self.alone + dt };
        self.far = if held.is_some() && -pull.y > OFF.0 { self.far + dt } else { 0.0 };
        let cord = held.is_some_and(|h| h.region == Region::Tuft) && pull.length() > CLICK * if self.drawn { 0.6 } else { 1.0 };
        if cord && !self.drawn && self.t - self.last > AGAIN {
            self.click(c);
            self.drawn = true;
        }
        self.drawn &= cord;
        if let Some(left) = &mut self.late {
            *left -= if held.is_none() { dt } else { 0.0 };
            if *left < 0.0 {
                (self.late, self.lit) = (None, [true, true, false]);
                c.sound(Sound::Switch, 1.06, 0.8);
                self.says(c, Say::LampOwn);
            }
        }
        if let Some(w) = self.wild {
            // Three flashes, none of them quick; a hiccup; dark.
            let now = w + dt;
            let on = now < 1.05 && now % 0.35 < 0.2;
            self.lit = [on, on, false];
            if now >= 1.25 && w < 1.25 {
                c.sound(Sound::Ga, 1.4, 0.8);
                c.soft.bounce(-3.0);
            }
            if now >= 1.5 && w < 1.5 {
                self.says(c, Say::LampWild);
            }
            self.wild = (now < 2.4).then_some(now);
        }
        // Dark, it sleeps on the spot.
        let was = self.dark;
        self.dark = if self.clicks > 0 && self.lit == [false; 3] && self.late.is_none() && self.wild.is_none() { self.dark + dt } else { 0.0 };
        if self.dark < 16.0 && (self.dark - 0.35) / 5.0 >= 0.0 && ((self.dark - 0.35) / 5.0).floor() > ((was - 0.35) / 5.0).floor() {
            c.sound(Sound::Snore, 1.0, 0.6);
        }
        if self.t >= 0.95 && before < 0.95 || self.t >= 14.0 && before < 14.0 && self.clicks == 0 {
            self.says(c, Say::Ceiling);
        }
    }

    fn face(&self, c: &mut Ctx) {
        let sleepy = matches!(self.phase, Phase::One(true) | Phase::Dives) || self.phase == Phase::Hangs && self.alone > ALONE - 5.0;
        // Its cheeks press its eyes to slits, till somebody turns on the light. (It hangs head down: its right is not ours.)
        let mut m = mien::SMILE;
        let eye = Eye { upper: 0.78, lower: 0.30, size: 1.10, ..Eye::OPEN };
        m.face.eye = [eye; 2];
        if self.t < 0.5 && self.phase == Phase::Hangs {
            m = mien::SURPRISED;
        }
        if self.clicks > 0 {
            m = if self.lit[0] || self.lit[1] { LIT } else { mien::ASLEEP };
            for (e, on) in m.face.eye.iter_mut().zip(self.lit) {
                *e = if on { LIT.face.eye[0] } else { Eye::ASLEEP };
            }
            if self.lit[2] || self.late.is_some() {
                // Who, me?
                m = mien::SMUG;
            }
        }
        if self.wild.is_some_and(|w| w > 1.05) {
            m = mien::STARTLED;
        }
        if sleepy {
            m = mien::ASLEEP;
        }
        let to = c.hand.pointer.map_or(Vec2::ZERO, |p| ((p - c.spot) / c.unit + Vec2::new(0.0, 0.9)) * 0.6);
        if m.face.look == [0.0; 2] {
            m.face.look = [-to.x.clamp(-0.9, 0.9), to.y.clamp(-0.8, 0.8)];
        }
        m.put(c.pose);
    }

    /// Head down, on both feet or on one of them, `s` aside, drawn out by `long`.
    fn hangs(&mut self, c: &mut Ctx, s: f32, long: f32, foot: Option<usize>) {
        let t = if self.phase == Phase::Hangs { self.t } else { 9.0 };
        self.face(c);
        let p = &mut *c.pose;
        (p.pivot, p.roll, p.squash) = (MIDDLE, self.way * PI + s, 1.0 + long);
        (p.curious, p.life) = (0.0, 0.7);
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            // Its wings hang as well, and flap for a moment; then it folds them.
            let folds = smooth(1.0, 1.5, t);
            p.wing[i].raise = lerp(2.1 + 0.25 * (t * 26.0 + i as f32).sin() * smooth(1.0, 0.2, t), 0.30, folds);
            p.wing[i].swing = 0.95 * folds;
            p.foot[i].yaw = 0.18;
            p.foot[i].at.x = 0.02 * side;
            let off = if foot.is_some_and(|f| f != i) { 1.0 } else { smooth(STICKS[i], STICKS[i] - 0.10, t) };
            p.foot[i].at.y = 0.10 * off;
            p.foot[i].pitch = -0.55 * off;
        }
        p.head.z = -s * 0.5;
        // The curl hangs straight down, and is longer than ever.
        let sole = foot.map_or(Vec3::ZERO, |i| Vec3::X * [0.25, -0.25][i]);
        let up = LOW / TILT.cos() - TOES;
        pin(p, sole, Vec2::new(-sole.x, up));
        self.weighs(c, 1.0);
    }
    /// All its flesh goes to where its head is.
    fn weighs(&self, c: &mut Ctx, k: f32) {
        c.soft.hang = Some((Vec3::Y, 0.8 * k));
        for (n, by) in [(Node::Belly, 0.13), (Node::CheekL, 0.09), (Node::CheekR, 0.09), (Node::Tuft, 0.12)] {
            c.soft.lies(n, Vec3::NEG_Y * (by * k), c.dt);
        }
    }

    /// On its head, as flat as that.
    fn lies(&self, c: &mut Ctx, flat: f32) {
        let p = &mut *c.pose;
        (p.pivot, p.roll, p.squash, p.life) = (MIDDLE, self.way * PI, flat, 0.4);
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            p.wing[i].raise = 1.3;
            p.foot[i].at = Vec3::new(0.05 * side, 0.02 * (self.t * 5.0 + i as f32 * 2.0).sin().max(0.0), 0.0);
            p.foot[i].yaw = 0.4;
        }
        pin(p, SCALP, Vec2::ZERO);
    }
    /// How brightly its face shines, 0 to 1.
    fn bright(&self) -> f32 {
        0.55 * self.glow[0] + 0.45 * self.glow[1]
    }

    fn lands(&mut self, c: &mut Ctx, gain: f32) {
        c.sound(Sound::Thud, 0.95, gain);
        c.cues.push(Cue { pull: 0.7, ring: c.soft.ring(), ..Cue::new(Sound::DuangBelly, 0.95, gain) });
        for x in [-0.55, 0.55] {
            c.fx.pop(Bit::Puff, Vec2::new(x, 0.08), c.rng);
        }
    }
}

/// Puts the pose where this spot of the duck is at that place of the stage.
fn pin(p: &mut Pose, spot: Vec3, to: Vec2) {
    p.at = Vec2::ZERO;
    let is = Rig::place(p, spot);
    p.at = to - Vec2::new(is.x, is.y);
}

impl Act for Ceiling {
    fn name(&self) -> &'static str {
        NAME
    }
    fn firm(&self) -> bool {
        !matches!(self.phase, Phase::Leaps)
    }
    fn numb(&self) -> bool {
        self.phase == Phase::Hangs && self.dark > 0.0
    }
    fn strays(&self) -> bool {
        matches!(self.phase, Phase::Leaps | Phase::Dives)
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, up: 2.75, down: 1.1 }
    }
    fn pace(&self) -> f32 {
        if self.phase == Phase::Hangs && self.t > 3.0 && self.wild.is_none() && self.late.is_none() { 24.0 } else { 60.0 }
    }
    fn grounded(&self) -> f32 {
        match self.phase {
            Phase::Leaps => smooth(0.34, 0.24, self.t),
            Phase::Falls => part(0.0, FALLS, self.t),
            Phase::Dives => part(0.0, DIVES.0, self.t),
            Phase::Hangs | Phase::One(_) => 0.0,
            _ => 1.0,
        }
    }
    fn crown(&self, p: &Pose) -> f32 {
        // What it says hangs beside its cheek, wherever that is; there is no room above it.
        match self.phase {
            Phase::Hangs | Phase::One(_) => 1.75,
            Phase::Flat => 1.15,
            _ => 2.05 * p.squash.min(1.0) + p.at.y,
        }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if c.world.hush {
            return Flow::Done;
        }
        self.t += c.dt;
        let t = self.t;
        // Up there it stays, whatever becomes of the screen.
        let top = c.area.y + LOW * c.unit;
        if matches!(self.phase, Phase::Hangs | Phase::One(_) | Phase::Falls) {
            c.walk.y += (top - c.spot.y) / c.unit * (1.0 - (-c.dt * 16.0).exp());
            *c.home = Vec2::new(c.spot.x, top);
        }
        match self.phase {
            Phase::Leaps => {
                if t <= c.dt {
                    self.from = c.spot;
                }
                let far = (self.from.y - top).max(0.0) / c.unit;
                let len = 0.40 + 0.09 * far.sqrt();
                let u = part(0.28, 0.28 + len, t);
                if c.at(0.28) {
                    c.sound(Sound::Flap, 1.1, 0.8);
                }
                let y = lerp(self.from.y, top, u * (2.0 - u));
                c.walk.y += (y - c.spot.y) / c.unit;
                mien::KEEN.looking(0.0, 1.0).put(c.pose);
                let p = &mut *c.pose;
                p.squash = 1.0 - 0.24 * bump(part(0.0, 0.32, t)) + 0.16 * bump(u);
                (p.pivot, p.roll) = (MIDDLE, PI * smooth(0.45, 1.0, u));
                p.at.y = u * u * (LOW / TILT.cos() - 2.0 * MIDDLE);
                for w in &mut p.wing {
                    w.raise = smooth(0.2, 0.3, t) * (1.3 + 0.7 * (t * TAU * 6.0).sin());
                }
                if u >= 1.0 {
                    self.go(Phase::Hangs);
                    self.t = TURNS;
                    c.sound(Sound::Pop, 1.0, 0.9);
                    c.soft.bounce(2.0);
                }
            }
            Phase::Hangs => {
                self.lamp(c);
                // Drawn at, all of it gets longer.
                let down = -c.hand.drawn(c.spot, c.unit).y;
                let goal = if c.hand.hold.is_some() { ((down - 0.35) * 0.85).clamp(0.0, 0.8) } else { 0.0 };
                glide(&mut self.long, goal, 0.03, c.dt);
                let s = (t * TAU / 3.4).sin() * 0.05 * smooth(0.4, 2.0, t) + 0.10 * (t * TAU * 1.1).sin() * smooth(0.2, 0.4, t) * (-t * 0.9).exp();
                let hic = self.wild.map_or(0.0, |w| -0.12 * bump(part(1.25, 1.5, w)));
                self.hangs(c, s, self.long + hic, None);
                if self.far > OFF.1 {
                    c.sound(Sound::Pop, 1.0, 1.0);
                    self.go(Phase::One(false));
                } else if self.alone > ALONE {
                    c.sound(Sound::Pop, 0.9, 0.6);
                    (self.lit, self.wild, self.late) = ([false; 3], None, None);
                    self.go(Phase::One(true));
                }
            }
            Phase::One(asleep) => {
                let s = 0.42 * (t * TAU * 0.95).sin() * (-t * 1.1).exp() * -self.way;
                self.long *= (-c.dt * 5.0).exp();
                self.hangs(c, s, self.long, Some(0));
                if t >= ONE[asleep as usize] {
                    c.sound(Sound::Pop, 1.25, 1.0);
                    self.lit = [false; 3];
                    self.from = c.pose.at;
                    self.go(if asleep { Phase::Dives } else { Phase::Falls });
                }
            }
            Phase::Falls => {
                let u = part(0.0, FALLS, t);
                LIT.looking(0.0, -0.9).put(c.pose);
                let p = &mut *c.pose;
                (p.pivot, p.roll) = (MIDDLE, self.way * PI * (1.0 - smooth(0.0, 0.9, u)));
                p.at = self.from * Vec2::new(1.0 - u, 1.0 - u * u);
                for w in &mut p.wing {
                    w.raise = 1.2 + 0.6 * (t * TAU * 8.0).sin();
                }
                if u >= 1.0 {
                    self.lands(c, 0.9);
                    self.go(Phase::Stands);
                }
            }
            Phase::Dives => {
                let u = part(0.0, DIVES.0, t);
                if t <= c.dt {
                    self.from.y = c.spot.y;
                    self.long = 0.0;
                }
                let floor = c.area.y + c.area.h - 0.1 * c.unit;
                let y = (self.from.y + DIVES.1 * c.unit * u * u).min(floor);
                c.walk.y += (y - c.spot.y) / c.unit;
                self.hangs(c, 0.0, 0.10 * u, None);
                // From its feet at the ceiling to its head on the ground.
                let (feet, head) = (c.pose.at, { pin(c.pose, SCALP, Vec2::ZERO); c.pose.at });
                c.pose.at = feet.lerp(head, u * u);
                if u >= 1.0 {
                    *c.home = Vec2::new(c.spot.x, y);
                    self.lands(c, 1.0);
                    self.go(Phase::Flat);
                }
            }
            Phase::Flat => {
                let flat = 0.50 + 0.10 * (t * TAU * 3.2).sin() * (-t * 7.0).exp();
                let blink = 0.7;
                if t < blink { mien::ASLEEP } else { mien::CALM }.put(c.pose);
                if t >= blink {
                    let e = Eye { upper: 0.62, lower: 0.62, ..Eye::OPEN };
                    c.pose.face.eye = [if bump(part(1.0, 1.2, t)) > 0.3 { e.shut() } else { e }; 2];
                }
                self.lies(c, flat);
                if t >= blink + 0.25 && t - c.dt < blink + 0.25 {
                    self.says(c, Say::LampFell);
                }
                if t >= FLAT {
                    c.sound(Sound::Pop, 0.8, 0.7);
                    self.from = c.pose.at;
                    self.go(Phase::GetsUp);
                }
            }
            Phase::GetsUp => {
                let u = part(0.0, GETS_UP, t);
                let p = &mut *c.pose;
                mien::SMUG.put(p);
                (p.pivot, p.roll) = (MIDDLE, self.way * PI * (1.0 - smooth(0.05, 0.85, u)));
                p.squash = lerp(0.50, 1.0, smooth(0.0, 0.35, u));
                p.at = self.from * (1.0 - u) + Vec2::Y * (2.4 * u * (1.0 - u));
                for w in &mut p.wing {
                    w.raise = 1.1 * bump(u);
                }
                if u >= 1.0 {
                    c.sound(Sound::Thud, 1.1, 0.5);
                    c.soft.bounce(-2.4);
                    self.belly = true;
                    self.long = 1.0;
                    self.go(Phase::Stands);
                }
            }
            Phase::Stands => {
                // It has been drawn off: flat, and up again. (The other way it has said all there is to say.)
                let fell = self.long == 1.0;
                let p = &mut *c.pose;
                let k = if fell { 0.12 } else { 0.38 };
                p.squash = 1.0 - k * (t * TAU * 2.6 + PI * 0.5).sin() * (-t * 5.5).exp();
                if t < 0.22 { mien::TICKLED } else { mien::SMUG.looking(-0.8, 0.6) }.put(p);
                p.wing.iter_mut().for_each(|w| w.raise = 0.9 * smooth(0.5, 0.1, t));
                if !fell && c.dt < t && t >= 0.45 && t - c.dt < 0.45 {
                    self.says(c, Say::LampDown);
                }
                if t > if fell { 0.9 } else { 1.9 } {
                    return Flow::Done;
                }
            }
        }
        for (g, on) in self.glow.iter_mut().zip([self.lit[0] || self.lit[1], self.lit[0] && self.lit[1], self.lit[2]]) {
            glide(g, on as u8 as f32, 0.025, c.dt);
        }
        self.spots = [Vec3::new(0.0, 1.42, 0.4), Vec3::new(0.0, 0.68, 0.5), Vec3::ZERO].map(|q| Rig::place(c.pose, q));
        Flow::Stay
    }
    /// Its own light, on its own skin: ink stays ink.
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        for (much, at, far) in [(0.62 * self.bright(), self.spots[0], 1.0), (0.75 * self.glow[2], self.spots[1], 0.75)] {
            if much < 0.01 {
                continue;
            }
            let (mid, r) = (cam.at(at), far * cam.unit);
            let edge = |v: f32, most: usize| (v.max(0.0) as usize).min(most);
            let [x0, y0, x1, y1] = [edge(mid.x - r, c.w), edge(mid.y - r, c.h), edge(mid.x + r + 1.0, c.w), edge(mid.y + r + 1.0, c.h)];
            let w = c.w;
            let px = c.on([x0, y0, x1, y1]);
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = &mut px[y * w + x];
                    let d = Vec2::new(x as f32, y as f32).distance(mid) / r;
                    if p[3] == 0 || d >= 1.0 {
                        continue;
                    }
                    let (light, solid) = (p[0].max(p[1]).max(p[2]) as f32 / 255.0, p[3] as f32 / 255.0);
                    let a = much * (1.0 - d * d).powi(2) * light * light;
                    for (v, warm) in p.iter_mut().zip([255.0, 226.0, 120.0]) {
                        *v = (*v as f32 + (warm * solid - *v as f32) * a).round() as u8;
                    }
                }
            }
        }
    }
    /// And a faint one around it.
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        for (much, at) in [(0.42 * self.bright(), self.spots[0]), (0.42 * self.glow[2], self.spots[1])] {
            if much > 0.01 {
                let (mid, r, w) = (cam.at(at), 1.35 * cam.unit, body.w);
                c.wash(mid, r, |p| {
                    let q = (mid + p).as_uvec2();
                    let under = body.px.get(q.y as usize * w + q.x as usize).map_or(0, |b| b[3]) as f32 / 255.0;
                    (WARM, much * (1.0 - p.length() / r).max(0.0).powf(1.3) * (1.0 - under))
                });
            }
        }
    }
}

/// It stands on the ground again, and its curl still is the cord: drawn at, it goes dark, on the spot. Once more: light.
pub struct Off {
    lit: bool,
}
impl Off {
    pub fn new(lit: bool) -> Self {
        Off { lit }
    }
}
impl Act for Off {
    fn name(&self) -> &'static str {
        if self.lit { "switched" } else { "dark" }
    }
    fn numb(&self) -> bool {
        !self.lit
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if c.t <= c.dt {
            c.sound(Sound::Switch, if self.lit { 1.06 } else { 0.92 }, 1.0);
        }
        c.pose.tuft = Vec2::ZERO;
        if self.lit {
            mien::SURPRISED.mix(&LIT, smooth(0.2, 0.4, c.t)).put(c.pose);
            c.pose.squash = 1.0 + 0.05 * bump(part(0.0, 0.3, c.t));
            return if c.t < 1.4 { Flow::Stay } else { Flow::Done };
        }
        // It sleeps on its feet; in the end it opens one eye to see whether anybody is still there.
        mien::ASLEEP.put(c.pose);
        c.pose.curious = 0.0;
        c.pose.head.x = -0.16 * smooth(0.1, 0.7, c.t);
        if c.at(0.5) || c.at(5.5) {
            c.sound(Sound::Snore, 1.0, 0.6);
        }
        if c.t > 8.6 {
            c.pose.face.eye[0] = LIT.face.eye[0];
        }
        if c.t < 9.8 { Flow::Stay } else { Flow::Done }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Area;
    use crate::touch::Pointer;
    use crate::util::Now;

    /// Carried to the top it hangs on, its face and what a click finds are where they are seen, and drawn down it stands again.
    #[test]
    fn it_hangs_from_the_ceiling() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        for (w, h) in [(1600.0, 900.0), (390.0, 760.0)] {
            let mut p = Pet::new(3, noon);
            p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale: 1.0 }];
            p.spot = Vec2::new(w * 0.5, 500.0);
            p.come_home();
            let mut t = 0.0;
            let mut run = |p: &mut Pet, secs: f32| for _ in 0..(secs * 60.0) as usize {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, noon.later(t));
                p.frame();
            };
            run(&mut p, 1.0);
            let from = p.where_is(Vec3::new(0.0, 0.6, 0.6));
            assert!(p.pointer(Pointer::Down(from)));
            for i in 1..=60 {
                p.pointer(Pointer::Move(from.lerp(Vec2::new(from.x, 12.0), i as f32 / 60.0)));
                run(&mut p, 0.02);
            }
            run(&mut p, 1.2);
            p.pointer(Pointer::Up(Vec2::new(from.x, 12.0)));
            run(&mut p, 2.0);
            assert_eq!(p.doing(), NAME);
            let (f, beak) = (p.face().expect("a face"), p.where_is(Vec3::new(0.0, 1.06, 0.80)));
            assert!(f.holds(beak) && beak.y > 0.8 * p.unit(), "{f:?} {beak}");
            let curl = p.where_is(SCALP + Vec3::Y * 0.12);
            assert!(curl.y > beak.y && p.pointer(Pointer::Down(curl)));
            assert_eq!(p.hand.last_region(), Some(Region::Tuft));
            p.pointer(Pointer::Move(curl + Vec2::Y * 1.3 * p.unit()));
            run(&mut p, 0.5);
            p.pointer(Pointer::Up(curl + Vec2::Y * 1.3 * p.unit()));
            run(&mut p, 5.0);
            assert!(p.doing() != NAME && p.pose().roll.cos() > 0.99, "{}", p.doing());
            assert!(p.area().holds(p.spot));
        }
    }
}
