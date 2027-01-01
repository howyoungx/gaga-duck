//! Let go too high up, it does not stand on air: it notices, looks down, looks at whoever did that, and comes down all the way in a way of
//! its own. How it gets there is a file of its own each (`Way`); all that they have in common is here.
//!
//! One more way:
//!   1. Write `descend/NAME.rs` with a struct that implements `Way`, and put it into `NAMES` and `make`. Nothing else has to know.
//!   2. `steer` says how fast it goes just now (`a.v`, duck units a second, y up). This file moves it, keeps it on its screen, moves its
//!      window along, and calls `landed` when its feet touch the ground. Do not write `c.walk`, `c.home` or `c.pose.at`: what you leave in
//!      `c.pose.at` is added to where it is.
//!   3. `pose` writes the picture of this moment, from `a.t` (seconds since it set out) and `a.h` (how high its feet are). A new piece of
//!      the scene begins with `a.blend(0.15)`: then nothing jumps. Things are drawn `a.here()` large: 1, and 0 when they have been put away.
//!   4. Everything it says stands in its own file as `Says`, and is said with `a.tells`. Every word has to be in the font (tools/letters).
//!   5. All of it takes 2 to 5 seconds, `ends` another 2 or 3. `room` stays within 5.2 by 5.2 duck units: its window goes along, and must
//!      not be in the way.
//! To look at it: `studio act descend with=NAME,6 secs=9 every=0.2 follow=1` (from 6 duck units above the floor; `tap=` pokes it).
//!
//! When people want something else, this file brings it down at once (`a.rush`); `pose` and `steer` are not asked any more then, and its
//! things shrink. Caught by fingers it hangs from them as ever (carry.rs).
use super::{carry::{floor, ROUND}, Act, Ctx, Flow, Room, Touch};
use crate::acts::keys::osc;
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::hand::wrap;
use crate::mien;
use crate::mood::Band;
use crate::pet::Area;
use crate::pose::Pose;
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::soft::SCALP;
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, lerp, part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

mod chute;
mod heli;
mod lift;
mod ski;

pub const NAME: &str = "descend";
pub const NAMES: [&str; 4] = ["heli", "chute", "ski", "lift"];
fn make(k: usize) -> Box<dyn Way> {
    match k {
        0 => Box::new(heli::Heli::default()),
        1 => Box::new(chute::Chute::default()),
        2 => Box::new(ski::Ski::default()),
        _ => Box::new(lift::Lift::default()),
    }
}

/// Higher than this part of its screen, less one duck unit, is too high to stay: on a desktop that is 0.45 of it, and on a page, which is
/// only five units high, and its head two, still no more than what people do who lift it up for fun. Never less than so many units.
const HIGH: (f32, f32) = (0.55, 1.6);
/// So long it hangs there and finds out. Until then a tap sends it up like a ball (keepy.rs).
pub const BEAT: f32 = 0.88;
/// So high it rises within its picture, over its shadow; further up the picture goes along.
const LOW: f32 = 0.42;
const MIDDLE: f32 = 0.46 * SCALP.y;
/// So much room it has on either side, and above its feet.
const BESIDE: f32 = 1.05;
const HEAD: f32 = 2.1;
/// How hard it is drawn down in its little bounces.
pub const HEAVY: f32 = 24.0;

/// What it says: when it sets out, on its way, when it is down. Each with the name of its bag.
pub type Says = [(&'static str, &'static [&'static str]); 3];

/// What a way of coming down knows and moves.
pub struct Air {
    /// Seconds since it set out; once it has landed, since then.
    pub t: f32,
    /// How high it was when it set out, and how high its feet are now (duck units).
    pub high: f32,
    pub h: f32,
    /// How fast it goes: to the right, and up.
    pub v: Vec2,
    /// The side (1: the right of the picture, -1: the left) with more room.
    pub side: f32,
    /// It has just run into the edge of its screen on this side. (0: no.)
    pub wall: f32,
    /// How often it has touched the ground.
    pub falls: u32,
    /// It is sad: it does all that, but slowly, and has nothing to say.
    pub low: bool,
    /// People want something else: down, and no more of this.
    pub rush: bool,
    /// So much room there is on its left and on its right (duck units), from where it may not go any further.
    pub free: [f32; 2],
    /// Its things have been put away: 0 not at all, 1 they are gone.
    packed: f32,
    from: Pose,
    now: Pose,
    fade: (f32, f32),
}

impl Air {
    /// The next pose is glided to from this one within so many seconds.
    pub fn blend(&mut self, secs: f32) {
        (self.from, self.fade) = (self.now, (0.0, secs));
    }
    /// How large its things are drawn.
    pub fn here(&self) -> f32 {
        1.0 - self.packed
    }
    /// How much of the way is behind it, 0 to 1.
    pub fn gone(&self) -> f32 {
        1.0 - (self.h / self.high.max(0.1)).clamp(0.0, 1.0)
    }
    /// As fast as this it gets down in a time that nobody minds, however high it was. `secs`: the shortest and the longest.
    pub fn pace(&self, secs: [f32; 2]) -> f32 {
        self.high / (self.high / 2.4).clamp(secs[0], secs[1])
    }
    /// One of its lines: 0 when it sets out, 1 on its way, 2 when it is down. Not over what it was saying before, and not when it is sad.
    /// (Leave two seconds between them, or nobody can read the first.)
    #[optimize(size)]
    pub fn tells(&self, c: &mut Ctx, says: &Says, n: usize) {
        let free = n == 2 || c.bubble.words().is_none_or(|w| n == 1 && says[0].1.contains(&w));
        if c.settings.talk && !self.low && !self.rush && !c.world.hush && free {
            let (bag, lines) = says[n];
            let k = c.bags.draw(bag, lines.len(), c.rng);
            c.say(lines[k]);
        }
    }
}

/// One way of coming down.
pub trait Way {
    fn room(&self) -> Room {
        Room { left: 1.85, right: 1.85, up: 3.15, down: 0.5 }
    }
    /// How high above its feet all of it ends: what it says hangs over that.
    fn crown(&self) -> f32 {
        2.05
    }
    /// Its hat, or whatever it wears, has no place now: something comes down over its head.
    fn bare(&self, _a: &Air) -> bool {
        false
    }
    /// It sets out now.
    fn begin(&mut self, _c: &mut Ctx, _a: &mut Air) {}
    /// How fast it goes: writes `a.v`. Asked before every step through the air, until it has landed.
    fn steer(&mut self, c: &mut Ctx, a: &mut Air);
    /// What it looks like in the air.
    fn pose(&mut self, c: &mut Ctx, a: &mut Air);
    /// A finger has poked it, or something that it `holds`.
    fn poked(&mut self, c: &mut Ctx, a: &mut Air, on: Option<Region>);
    /// Its feet touch the ground. With `a.v.y` above 0 it bounces, and this is asked again next time (`a.falls`).
    fn landed(&mut self, c: &mut Ctx, a: &mut Air) {
        thud(c, 1.0);
        a.v = Vec2::ZERO;
    }
    /// What it does then, `a.t` seconds after it has come down. (It may slide: `a.v.x`.) True: it is over.
    fn ends(&mut self, c: &mut Ctx, a: &mut Air) -> bool;
    fn reach(&self, _a: &Air) -> [Reach; 2] {
        Default::default()
    }
    /// A press at this place (duck units from its feet, y up) is on one of its things, and pokes it.
    fn holds(&self, _at: Vec2, _a: &Air) -> bool {
        false
    }
    /// Has it things that go poof when they are put away?
    fn things(&self) -> bool {
        true
    }
    /// What it has with it. `cam` stands at its spot: its feet are `a.up()` above that.
    fn props(&self, _rig: &mut Rig, _cam: &Cam, _a: &Air) {}
    fn behind(&self, _c: &mut Canvas, _cam: &Cam, _a: &Air) {}
    fn front(&self, _c: &mut Canvas, _cam: &Cam, _a: &Air) {}
    fn air(&self, _c: &mut Canvas, _cam: &Cam, _a: &Air) {}
}

impl Air {
    /// So far its feet are above its spot in the picture.
    pub fn up(&self) -> f32 {
        self.now.at.y
    }
    /// What it looked like a moment ago: for whatever lies on it (`Rig::place`).
    pub fn seen(&self) -> &Pose {
        &self.now
    }
}

/// Down on its feet, this hard (0 to 1).
pub fn thud(c: &mut Ctx, hard: f32) {
    c.soft.bounce(-3.9 * hard);
    c.soft.shake(Vec3::new(0.0, -2.4 * hard, 0.0));
    c.sound(Sound::Thud, 1.05 - 0.1 * hard, 0.7 * hard);
    c.cues.push(Cue { pull: hard, ring: None, ..Cue::new(Sound::DuangBelly, 1.10 - 0.15 * hard, 0.75 * hard) });
    if hard > 0.5 {
        for x in [-0.45, 0.45] {
            c.fx.pop(Bit::Puff, Vec2::new(x, 0.08), c.rng);
        }
    }
}

/// For a way that is not there yet: straight down it goes.
pub fn sinks(c: &mut Ctx, a: &mut Air) {
    a.v.x = 0.0;
    let fast = -a.pace([1.2, 3.0]);
    glide(&mut a.v.y, fast, 0.12, c.dt);
}

#[derive(Clone, Copy, PartialEq)]
enum Leg {
    /// It stands on nothing, and finds out.
    Beat,
    Down,
    Lands,
    /// Cut short: it only stands for a moment.
    Stands,
}

pub struct Descend {
    way: Box<dyn Way>,
    leg: Leg,
    a: Air,
    /// Where it was let go, and how fast.
    roll: f32,
    /// How much of its height the picture shows.
    low: f32,
    shade: f32,
    area: Option<Area>,
    /// Called by its name: from so high.
    want: Option<f32>,
    held: bool,
}

/// Would it stand too high there? (`c.spot`: where it would stand.)
fn high(c: &Ctx) -> bool {
    let up = floor(c) + 0.1 * c.unit - c.spot.y;
    up > (HIGH.0 * c.area.h - c.unit).max(HIGH.1 * c.unit)
}

impl Descend {
    /// It is let go here, and goes so fast. None: it stays there, as it always did.
    #[optimize(size)]
    pub(super) fn from(v: Vec2, c: &mut Ctx) -> Option<Self> {
        let busy = c.sign.is_some() || c.guest.is_some() || c.brooding.is_some() || c.menu || c.called || c.world.hush || c.hidden || c.night;
        if busy || !high(c) {
            return None;
        }
        let k = c.bags.draw(NAME, NAMES.len(), c.rng);
        let mut d = Self::new(k, &c.plain);
        d.a.v.x = (v.x * 0.35).clamp(-3.5, 3.5);
        Some(d)
    }
    #[optimize(size)]
    fn new(k: usize, was: &Pose) -> Self {
        let now = Pose { roll: wrap(was.roll), ..*was };
        let a = Air {
            t: 0.0, high: 0.0, h: 0.0, v: Vec2::ZERO, side: 1.0, wall: 0.0, falls: 0, low: false, rush: false, free: [0.0; 2],
            packed: 0.0, from: now, now, fade: (0.0, 0.10),
        };
        Descend { way: make(k), leg: Leg::Beat, a, roll: now.roll, low: now.at.y.max(0.0), shade: 1.0, area: None, want: None, held: false }
    }
    /// "heli", or "heli,6": from so many duck units above the floor.
    #[optimize(size)]
    pub fn by_name(with: &str) -> Option<Self> {
        let (name, high) = with.split_once(',').unwrap_or((with, ""));
        let k = if name.is_empty() { 0 } else { NAMES.iter().position(|n| *n == name)? };
        let want = if high.is_empty() { None } else { Some(high.parse().ok()?) };
        Some(Descend { want: Some(want.unwrap_or(0.0)), ..Self::new(k, &Pose::default()) })
    }

    fn turn(&mut self, leg: Leg, fade: f32) {
        (self.leg, self.a.t) = (leg, 0.0);
        self.a.now.roll = wrap(self.a.now.roll);
        self.a.blend(fade);
    }

    /// Where the floor is below it (desktop pixels). It stays on the screen on which it was let go, as long as there is that.
    #[optimize(size)]
    fn ground(&mut self, c: &mut Ctx) -> f32 {
        let old = self.area.filter(|a| c.areas.contains(a));
        let area = *self.area.insert(old.unwrap_or(c.area));
        let ground = area.y + area.h - 0.1 * c.unit;
        let first = old.is_none() && self.a.high == 0.0;
        if old.is_none() {
            // (Another screen is another height.)
            self.a.h = ((ground - c.spot.y) / c.unit + self.low).max(0.0);
        }
        let top = ((ground - area.y) / c.unit - HEAD + self.low).max(0.0);
        if first {
            if let Some(want) = self.want {
                // (Called for where it stands: it is put up there.)
                self.a.h = if want > 0.0 { want } else if self.a.h < 3.0 { 5.5 } else { self.a.h }.min(top);
            }
            self.a.high = self.a.h;
            self.a.low = c.mood.band() <= Band::Sad;
        } else if self.a.h > top {
            glide(&mut self.a.h, top, 0.05, c.dt);
        }
        let free = [c.spot.x - area.x, area.x + area.w - c.spot.x].map(|w| w / c.unit - BESIDE);
        self.a.free = free.map(|w| w.max(0.0));
        if first {
            self.a.side = if (free[0] - free[1]).abs() < 1.0 { c.rng.sign() } else if free[1] > free[0] { 1.0 } else { -1.0 };
        }
        ground
    }

    /// One step through the air, or over the ground.
    #[optimize(size)]
    fn moves(&mut self, c: &mut Ctx) {
        let a = &mut self.a;
        let way = a.v * c.dt;
        a.wall = 0.0;
        let x = way.x.clamp(-a.free[0], a.free[1]);
        if x != way.x {
            (a.wall, a.v.x) = (way.x.signum(), 0.0);
        }
        c.walk.x += x;
        // (Let go half over the edge, or between two screens, it comes in on its way down.)
        let out = (a.free[0] <= 0.0) as i32 as f32 - (a.free[1] <= 0.0) as i32 as f32;
        if let Some(area) = self.area.filter(|a| out != 0.0 && a.w > 2.0 * BESIDE * c.unit) {
            let gap = BESIDE - if out > 0.0 { c.spot.x - area.x } else { area.x + area.w - c.spot.x } / c.unit;
            c.walk.x += out * gap.max(0.0) * (1.0 - (-6.0 * c.dt).exp());
        }
        a.h += way.y;
    }

    /// It hangs there like somebody who has run over the edge of a cliff.
    #[optimize(size)]
    fn beat(&mut self, c: &mut Ctx) {
        let (t, was) = (self.a.t, self.a.t - c.dt);
        let at = |x: f32| t >= x && was < x;
        let low = self.a.low;
        self.a.v *= (-4.0 * c.dt).exp();
        self.moves(c);
        let p = &mut *c.pose;
        (p.pivot, p.life, p.curious) = (MIDDLE, 0.2, 0.0);
        p.roll = self.roll * (-9.0 * t).exp() * (t * 11.0).cos();
        // Its legs still run. Then they know.
        let runs = smooth(0.42, 0.30, t) * if low { 0.3 } else { 1.0 };
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            let a = t * TAU * 4.2 + i as f32 * 3.14;
            p.foot[i].at = Vec3::new(0.02 * side, -0.05 + 0.03 * a.sin() * runs, 0.02 + 0.10 * a.sin() * runs);
            p.foot[i].pitch = lerp(-0.55, 0.45 * a.cos(), runs);
            p.wing[i].raise = lerp(0.50, 1.25 + 0.45 * osc(t + 0.05 * i as f32, 7.0), smooth(0.50, 0.28, t));
        }
        let (down, us) = (smooth(0.34, 0.44, t) * smooth(0.66, 0.58, t), smooth(0.60, 0.70, t));
        p.head.x = -0.34 * down + 0.05 * us;
        p.crane.y = 0.05 * down;
        p.squash = 1.0 + 0.06 * runs + 0.07 * bump(part(0.36, 0.62, t)) - 0.05 * us;
        ROUND.looking(0.0, lerp(0.0, -1.0, down)).put(p);
        p.beak = 0.25 + 0.2 * runs;
        // And who has done that?
        if low { mien::RESIGNED } else { mien::SPEECHLESS.mix(&mien::RESIGNED, 0.5) }.looking(0.0, 0.05).on(p, us);
        if at(0.36) {
            c.sound(Sound::Squeak, 0.8, 0.3);
        }
        if at(0.62) {
            c.sound(Sound::Gulp, 1.1, 0.55);
        }
    }

    /// Cut short: head up, wings out, and down.
    #[optimize(size)]
    fn plumps(&self, c: &mut Ctx) {
        let p = &mut *c.pose;
        (p.pivot, p.life, p.curious) = (MIDDLE, 0.3, 0.0);
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            p.wing[i].raise = 1.15 + 0.45 * (self.a.t * TAU * 7.0 + i as f32).sin();
            p.foot[i].at = Vec3::new(0.04 * side, -0.03, 0.02);
        }
        p.face = ROUND.looking(0.0, -0.9).face;
        p.beak = 0.3;
    }
}

impl Act for Descend {
    fn name(&self) -> &'static str {
        NAME
    }
    fn firm(&self) -> bool {
        matches!(self.leg, Leg::Beat | Leg::Down) && !self.a.rush
    }
    fn lifts(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        matches!(self.leg, Leg::Beat | Leg::Down)
    }
    fn tossed(&self) -> bool {
        self.firm()
    }
    fn movable(&self) -> bool {
        false
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        on.is_none() && self.firm() && self.way.holds(at - Vec2::Y * self.a.up(), &self.a)
    }
    fn finer(&mut self, _new: &dyn Fn(Vec2) -> Vec2) {
        // (That screen has another size now.)
        self.area = None;
    }
    fn room(&self) -> Room {
        self.way.room()
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn crown(&self, p: &Pose) -> f32 {
        self.way.crown() + p.at.y
    }
    fn bare(&self) -> bool {
        self.way.bare(&self.a)
    }
    fn grounded(&self) -> f32 {
        self.shade
    }
    fn reach(&self) -> [Reach; 2] {
        if self.a.rush || self.leg == Leg::Beat { Default::default() } else { self.way.reach(&self.a) }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let ground = self.ground(c);
        let wanted = c.menu || c.called || c.world.hush || c.hidden || c.night || c.touches.contains(&Touch::Away);
        if wanted && !self.a.rush {
            self.a.rush = true;
            if self.busy() {
                self.turn(Leg::Down, 0.10);
                self.a.v = Vec2::new(0.0, self.a.v.y.min(-1.0));
            } else if self.leg == Leg::Lands {
                self.turn(Leg::Stands, 0.20);
            }
            if self.way.things() {
                c.sound(Sound::Puff, 1.1, 0.6);
            }
        }
        if self.a.rush {
            self.a.packed = (self.a.packed + c.dt / 0.18).min(1.0);
        }
        // Between two fingers it stops in the air: then it is a poke, or they have caught it.
        let held = c.hand.hold.is_some() && self.firm();
        let poke = c.poke.take().map(|p| Some(p.0)).or_else(|| c.touches.iter().any(|t| matches!(t, Touch::Down(_))).then_some(None));
        if let (Some(on), true, false) = (poke, self.leg == Leg::Down, self.a.rush) {
            self.way.poked(c, &mut self.a, on);
        }
        if held != self.held {
            self.held = held;
            self.a.blend(0.08);
        }
        if held {
            *c.pose = Pose { squash: 0.88, beak: 0.2, at: Vec2::ZERO, ..self.a.from };
            c.pose.face = mien::TICKLED.face;
        } else {
            self.a.t += c.dt;
            match self.leg {
                Leg::Beat => {
                    self.beat(c);
                    if self.a.t >= BEAT {
                        self.turn(Leg::Down, 0.15);
                        self.a.high = self.a.h;
                        self.way.begin(c, &mut self.a);
                    }
                }
                Leg::Down => {
                    if self.a.rush {
                        let most = -(2.4 * self.a.high).max(9.0);
                        self.a.v = Vec2::new(0.0, (self.a.v.y - 45.0 * c.dt).max(most));
                        if c.hidden {
                            // (Nobody sees it.)
                            self.a.h = 0.0;
                        }
                    } else {
                        self.way.steer(c, &mut self.a);
                    }
                    self.moves(c);
                    if self.a.rush { self.plumps(c) } else { self.way.pose(c, &mut self.a) }
                    if self.a.h <= 0.0 {
                        (self.a.h, self.a.falls) = (0.0, 1);
                        if self.a.rush {
                            self.a.v = Vec2::ZERO;
                            thud(c, 0.9);
                            self.turn(Leg::Stands, 0.12);
                        } else {
                            self.turn(Leg::Lands, 0.10);
                            self.way.landed(c, &mut self.a);
                        }
                    }
                }
                Leg::Lands => {
                    if self.a.h > 0.0 || self.a.v.y > 0.0 {
                        self.a.v.y -= HEAVY * c.dt;
                    }
                    self.moves(c);
                    if self.a.h <= 0.0 && self.a.v.y < 0.0 {
                        (self.a.h, self.a.v.y, self.a.falls) = (0.0, 0.0, self.a.falls + 1);
                        self.way.landed(c, &mut self.a);
                    }
                    if self.way.ends(c, &mut self.a) {
                        return self.lives(c, ground, true);
                    }
                }
                Leg::Stands => {
                    self.a.h = 0.0;
                    if self.a.t > 0.35 {
                        return self.lives(c, ground, true);
                    }
                }
            }
            if self.a.low && !self.a.rush {
                mien::SAD.on(c.pose, 0.35);
                c.pose.head.x -= 0.08;
                c.pose.tuft += crate::pose::LIMP * 0.3;
            }
        }
        self.a.fade.0 += c.dt;
        let (t, secs) = self.a.fade;
        let mut p = self.a.from.mix(c.pose, smooth(0.0, secs, t));
        // (Where it is does not wait for how it looks.)
        p.at = c.pose.at;
        *c.pose = p;
        self.lives(c, ground, false)
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.a.packed = (self.a.packed + dt / 0.22).min(1.0);
        self.a.packed < 1.0
    }
    fn parting(&mut self) -> Option<Cue> {
        (self.way.things() && self.busy()).then(|| Cue::new(Sound::Puff, 1.15, 0.6))
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.leg != Leg::Beat { self.way.props(rig, cam, &self.a) }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.leg != Leg::Beat { self.way.behind(c, cam, &self.a) }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.leg != Leg::Beat { self.way.front(c, cam, &self.a) }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.leg != Leg::Beat { self.way.air(c, cam, &self.a) }
    }
}

impl Descend {
    /// Where its window is for that height, and where it lives from now on: right below. (`over`: this was the last picture of it.)
    #[optimize(size)]
    fn lives(&mut self, c: &mut Ctx, ground: f32, over: bool) -> Flow {
        glide(&mut self.low, LOW, 0.07, c.dt);
        let seen = self.a.h.min(self.low);
        c.pose.at += Vec2::new(0.0, seen);
        c.walk.y += (ground - (self.a.h - seen) * c.unit - c.spot.y) / c.unit;
        let goal = smooth(LOW + 0.45, LOW - 0.10, self.a.h);
        glide(&mut self.shade, goal, if self.leg == Leg::Beat { 0.06 } else { 0.03 }, c.dt);
        self.a.now = Pose { at: Vec2::new(c.pose.at.x, seen), ..*c.pose };
        *c.home = Vec2::new(c.spot.x + c.walk.x * c.unit, ground);
        if over { Flow::Done } else { Flow::Stay }
    }
}
