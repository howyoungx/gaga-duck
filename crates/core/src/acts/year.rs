//! The turn of the year. On its last day a small calendar stands beside the duck, with one page left (props/calendar.rs).
//! At midnight the duck tears that off; and if nobody was there to see it, when it meets people for the first time in the
//! new year. From then on the calendar shows the first of January, all day.
//!
//! The calendar is no act. Like the weather it belongs to the pet: it stands there whatever the duck does, as long as that
//! leaves room for it. The acts in here are what the duck does with it.
use super::keys::{gaze, grin, k, osc, wave, wig, wings, UP};
use super::sign;
use super::walk::Legs;
use super::{gesture, Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::fx;
use crate::lines::Say;
use crate::look;
use crate::memory::Memory;
use crate::mood::today;
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::calendar::{Calendar, FALLS, HANGS, LANDS, RIPS};
use crate::rig::{Cam, Rig};
use crate::soft::{Node, Soft};
use crate::synth::{Cue, Sound};
use crate::touch::Press;
use crate::util::{bump, hold, part, smooth, Now, Wob};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};

/// The calendar stands so far to the side of the duck, nearer to us, and is turned to it a little. On a phone it stands
/// closer, but no closer than that.
const BESIDE: f32 = 1.24;
const CLOSE: f32 = 0.95;
const NEARER: f32 = 0.26;
const TURNED: f32 = 0.20;
/// Half its width, how high it is, and how much room a page needs that sails away; so much it is wide to both sides when it
/// lies there, and with its shade.
const HALF: f32 = 0.42;
const HIGH: f32 = 0.95;
const SAILS: f32 = 1.05;
const PAGE: [f32; 2] = [0.35, 0.65];
/// Seconds: a page that nobody holds any more is torn off at this rate, and it falls so fast.
const TEARS: f32 = 1.2;
const FALLS_IN: f32 = 3.0;

/// The calendar on the desktop.
pub struct Year {
    /// 1: on the right of the picture; -1: on the left.
    side: f32,
    /// Where it was put up, from the spot of the duck; and where it stands now: it does not come along when that goes.
    put: f32,
    x: f32,
    /// 1: it stands there; 0: there is nothing to be seen of it.
    up: Wob,
    /// It leans to whoever pulls at it.
    tilt: Wob,
    /// How far the page is torn (see `Calendar::tear`), and whether somebody is holding it.
    tear: Wob,
    held: bool,
    /// Where that comes to lie in the end (see `Calendar::lands`).
    lands: f32,
    /// Seconds it has been standing there.
    t: f32,
    /// Fingers are on it.
    pressed: bool,
}

impl Year {
    /// `free`: so much screen there is on the left of the duck and on the right (duck units); None: too little. `hangs`: the
    /// last page is still on.
    fn new(free: [f32; 2], hangs: bool) -> Option<Self> {
        let side = if free[1] > (BESIDE + SAILS).min(free[0]) { 1.0 } else { -1.0 };
        let free = free[(side > 0.0) as usize];
        let far = (free - HALF - 0.01).min(BESIDE);
        let (put, tear) = (far * side, Wob { x: if hangs { 0.0 } else { 2.0 }, v: 0.0 });
        let lands = (free - far - PAGE[0]).min(LANDS);
        (far > CLOSE).then(|| Year { side, put, x: put, up: Wob::default(), tilt: Wob::default(), tear, held: false, lands, t: 0.0, pressed: false })
    }
    /// It has been standing there long enough to be seen.
    fn stands(&self) -> bool {
        self.t > 1.5 && self.up.x > 0.9
    }
    /// On which side of it that stands: 1 on the right of the picture, -1 on the left.
    pub fn side(&self) -> f32 {
        self.side
    }
    /// It pops up, rocks, or its page moves.
    pub fn lively(&self) -> bool {
        self.t < 1.5 || self.up.x < 0.98 || self.tilt.v.abs() > 0.02 || (0.002..1.0).contains(&self.tear.x)
    }
    /// How much picture it needs: its shade is a little wider than it is. (When it pops up it is a quarter too big for a
    /// moment, and it may rock.)
    pub fn room(&self) -> Room {
        let far = self.x.abs() + match self.tear.x {
            t if (RIPS..1.0).contains(&t) => SAILS,
            1.0 => self.lands + PAGE[1],
            _ => HALF + if self.lively() { 0.32 } else { 0.15 },
        };
        let (right, left) = if self.x > 0.0 { (far, 0.0) } else { (0.0, far) };
        Room { left, right, up: 1.35, down: 0.45 }
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        self.calendar().draw(rig, cam);
    }
    /// All that its shade depends on.
    pub fn under(&self) -> [f32; 3] {
        [self.x, self.up.x, self.tear.x]
    }
    /// The shade under it, and under a page that is coming down. `body` is not painted over.
    pub fn shade(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let up = self.up.x.clamp(0.0, 1.0);
        let round = |wide: f32| vec2(wide, 0.21 * wide) * cam.unit;
        fx::shade(c, body, cam.at(vec3(self.x, 0.0, NEARER + 0.04)), round(0.52 * up), 0.34);
        if (FALLS..=1.0).contains(&self.tear.x) {
            let at = self.calendar().page();
            let near = smooth(FALLS, 1.0, self.tear.x) * (1.0 - at.y).max(0.0);
            // (It goes with its calendar, and its shade with it.)
            fx::shade(c, body, cam.at(at.with_y(0.0)), round(0.48 * up), 0.30 * near);
        }
    }

    /// `stay`: today it is to be seen here. `went`: so far the duck has gone (duck units, to the right). False: it is gone.
    fn step(&mut self, dt: f32, stay: bool, went: f32) -> bool {
        self.t += dt;
        self.x -= went;
        if !std::mem::take(&mut self.held) {
            if self.tear.x >= RIPS {
                self.tear.x = (self.tear.x + dt / if self.tear.x < HANGS { TEARS } else { FALLS_IN }).min(self.tear.x.max(1.0));
            } else {
                // It lies down again, and flutters a little.
                self.tear.step(0.0, 1.9, 0.30, dt);
            }
        }
        let stay = stay && (self.x - self.put).abs() < 0.3;
        self.up.step(stay as u8 as f32, if stay { 2.6 } else { 4.0 }, if stay { 0.42 } else { 1.0 }, dt);
        self.tilt.step(0.0, 2.8, 0.16, dt);
        stay || self.up.x > 0.02
    }
    /// Somebody holds the corner of the page, and has pulled it so far.
    fn pull(&mut self, tear: f32) {
        self.tilt.v += 14.0 * (tear - self.tear.x);
        (self.tear, self.held) = (Wob { x: tear, v: 0.0 }, true);
    }
    fn calendar(&self) -> Calendar {
        // It rocks on the edge of a foot.
        let (s, a) = (self.side, self.tilt.x);
        let foot = vec3(0.24 * a.signum(), 0.0, 0.0);
        let leans = Affine3A::from_translation(foot) * Affine3A::from_rotation_z(-a) * Affine3A::from_translation(-foot);
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(self.up.x.max(0.0)), Quat::from_rotation_y(-TURNED * s), vec3(self.x, 0.0, NEARER));
        Calendar { place: place * leans, side: -s, tear: self.tear.x.max(0.0), lands: self.lands }
    }
    /// Where the corner is that is lifted first, on the stage.
    fn corner(&self) -> Vec3 {
        // Every twentieth of the way until the page gives way, as props/calendar.rs draws it.
        const WAY: [[f32; 3]; 10] = [
            [-0.262, 0.172, 0.089], [-0.257, 0.181, 0.102], [-0.240, 0.206, 0.137], [-0.212, 0.245, 0.182], [-0.170, 0.292, 0.227],
            [-0.100, 0.363, 0.283], [0.005, 0.454, 0.346], [0.147, 0.562, 0.413], [0.302, 0.664, 0.476], [0.434, 0.739, 0.539],
        ];
        let c = self.calendar();
        let at = (c.tear * 20.0).min(8.999);
        let [a, b] = [0, 1].map(|i| Vec3::from(WAY[at as usize + i]));
        c.place.transform_point3(a.lerp(b, at.fract()) * vec3(self.side, 1.0, 1.0))
    }
}

/// The last day of a year, and the first one: the calendar stands beside it.
pub fn due(now: Now, m: &Memory) -> bool {
    m.born > 0.0 && matches!((now.month, now.day), (12, 31) | (1, 1))
}
/// The year has turned, and the old page still hangs there. (Whoever hatches on the first of January has never had it.)
pub fn late(now: Now, m: &Memory) -> bool {
    let dawn = now.unix - 60.0 * (now.minutes() + 1) as f64;
    (now.month, now.day) == (1, 1) && m.born > 0.0 && m.born < dawn && m.torn != now.date()
}
/// The last page is still on its calendar, which stands beside it.
pub fn hangs(p: &Pet) -> bool {
    p.year.as_ref().is_some_and(|y| y.stands() && y.tear.x < RIPS) && fits(p.doing())
}
/// It would stand here, but there is no room for it.
pub fn cramped(p: &Pet) -> bool {
    p.year.is_none() && fits(p.doing()) || p.doing() == "edge"
}
/// The last minutes of a year.
pub fn soon(now: Now) -> bool {
    (now.month, now.day) == (12, 31) && now.minutes() >= 1437
}
/// So many seconds from now it is a little before the end of the year: just long enough to see what is going to happen.
pub fn to_eve(now: Now) -> f64 {
    const BEFORE: f64 = 10.5;
    const DAY: f64 = 86_400.0;
    let last = |n: Now| (n.month, n.day) == (12, 31);
    let days = (0..366).find(|d| last(now.later(*d as f64 * DAY))).unwrap_or(0);
    (days + 1) as f64 * DAY - (now.minutes() as f64 * 60.0 + now.unix.rem_euclid(60.0)) - BEFORE
}
/// Does what the duck is doing leave room for the calendar?
pub(crate) fn fits(act: &str) -> bool {
    matches!(act, "idle" | "hello" | "react" | "tease" | "held" | "sign" | "snap" | "midnight" | "peek") || act != "upend" && gesture::ALL.contains(&act)
}

/// Puts the calendar up, goes on with it, takes it away. `went`: so far the duck has gone in this step (duck units, to the
/// right and down).
pub fn tend(p: &mut Pet, dt: f32, went: Vec2) {
    // The paper on the ground belongs to its board for the new year: it is there as long as the duck stands in one place with that.
    let board = p.sign.as_ref().is_some_and(|s| s.stays() && s.text() == sign::NEW_YEAR);
    p.fx.ground(vec2(went.x, -went.y), !board || !fits(p.doing()) || went.length() > 0.01);
    let date = p.now.date();
    if p.memory.torn > date {
        // Somebody has set the clock back: that midnight is still to come.
        p.memory.torn = 0;
    }
    let hangs = p.now.month == 12 || late(p.now, &p.memory);
    let mut stay = due(p.now, &p.memory) && fits(p.doing());
    let a = p.area();
    let free = [p.spot.x - a.x, a.x + a.w - p.spot.x].map(|w| w / p.unit());
    if stay && p.year.is_none() {
        p.year = Year::new(free, hangs);
    }
    if p.doing() == "midnight" && p.words().is_some() {
        p.brain.new_year = date;
    }
    let at = p.hand.pointer.map(|q| p.desk_cam().stage(q));
    let Some(y) = &mut p.year else { return };
    // Where it stands there may be no room for it any more: other screens, a bigger duck.
    stay &= free[(y.side > 0.0) as usize] > y.put.abs() + HALF;
    // Another page than the one it shows: it goes, and comes back with that.
    stay &= if hangs { y.tear.x < 1.0 } else { y.tear.x >= RIPS };
    let on = matches!(p.press, Press::Scene(_)) && at.is_some_and(|q| (q.x - y.x).abs() < HALF && (0.0..HIGH).contains(&q.y));
    if on && !y.pressed {
        // Somebody taps on it: it rocks, and the page flutters.
        y.tilt.v = 1.2 * y.side;
        if y.tear.x < RIPS {
            y.tear.v = 2.6;
        }
        p.cues.push(Cue::new(Sound::Rustle, 1.6, 0.35));
    }
    y.pressed = on;
    let there = y.step(dt, stay, went.x);
    if y.tear.x >= RIPS && late(p.now, &p.memory) {
        // It will come off by itself now, whatever cuts in.
        p.memory.torn = date;
        p.asks.push(Ask::Save);
    }
    if !there {
        p.year = None;
    }
}

/// The end of its beak, brought to a place and kept there, whatever else the pose does.
#[derive(Default)]
struct Grip {
    legs: Legs,
    /// The pose of the last step, as the act has made it.
    last: Option<Pose>,
}

impl Grip {
    /// `much`: 0 it goes its own way, 1 it is there. Belly and neck make up for what is missing.
    fn hold(&mut self, c: &mut Ctx, to: Vec3, much: f32) {
        /// Where it holds things.
        const TIP: Vec3 = Vec3::new(0.0, look::JAW.y, look::JAW.z + 0.33);
        let tip = |p: &Pose, s: &Soft| Rig::drawn(p, s, TIP);
        // Life and wobble come on top of what an act does: about as much as in the last picture.
        let more = self.last.map_or(Vec3::ZERO, |l| tip(&c.was, c.soft) - tip(&l, c.soft));
        let p = &mut *c.pose;
        self.legs.rise(p);
        let to = (tip(p, c.soft) + more).lerp(to, much) - more;
        for _ in 0..5 {
            let miss = to - tip(p, c.soft);
            let turn = Quat::from_rotation_y(p.yaw);
            p.hips += turn.inverse() * miss.with_y(0.0);
            p.crane += (turn * Quat::from_euler(EulerRot::YXZ, p.lean.y, -p.lean.x, p.lean.z)).inverse() * (Vec3::Y * miss.y);
            self.legs.rise(p);
        }
        self.last = Some(*p);
    }
}

/// Which way eyes have to turn to see a place on the stage (see `gaze`).
fn to(at: Vec3) -> Vec2 {
    let d = vec2(at.x, at.y - look::EYE[1]);
    d / (d.length() + 1.0)
}

/// The colours of the paper it throws.
pub(crate) const PAPER: [u32; 7] = [0xF0705C, 0xFFC63D, 0x5CC4F0, 0x7ED08A, 0xFF9F38, 0xB59AF0, 0xFF7F9E];
/// It has the corner in its beak; the page gives way; it lands on its bottom; it sees the new page; it jumps, and is down.
const BITES: f32 = 1.05;
const GIVES: f32 = 2.05;
const PLOP: f32 = 2.42;
const SEES: f32 = 3.95;
const JUMPS: f32 = 4.75;
const THROWS: f32 = 4.88;
const DOWN: f32 = 5.22;

/// The duck tears off the page: looks, bows, bites, pulls, pulls - and sits down. The page sails away, there is another
/// one under it: a new year!
pub struct Midnight {
    /// The clock strikes: it is now, and not a while ago.
    strikes: bool,
    /// What it has to say: of midnight, or its greeting for the first day of the year.
    says: Option<Say>,
    /// It has put its board for the new year away for this, and takes it out again afterwards.
    board: bool,
    grip: Grip,
}

impl Midnight {
    pub fn new(strikes: bool, says: Option<Say>) -> Self {
        Midnight { strikes, says, board: false, grip: Grip::default() }
    }
    pub fn board(self, board: bool) -> Self {
        Midnight { board, ..self }
    }
}

impl Act for Midnight {
    fn name(&self) -> &'static str {
        "midnight"
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.3, right: 2.3, up: 4.1, down: 0.45 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        self.board &= !c.touches.contains(&Touch::Bare);
        let Some(year) = c.year.as_mut() else {
            // There is no page to tear off any more. It stays as it is until something else begins.
            *c.pose = c.plain;
            return Flow::Done;
        };
        if (BITES..GIVES).contains(&t) {
            year.pull(k!(t; 1.05 0.02, 1.32 0.17, 1.48 0.09, 1.80 0.30, 1.92 0.25, 2.05 0.42));
        }
        let (cal, corner, s) = (year.calendar(), year.corner(), year.side);
        // The wing beside the calendar.
        let near = (s < 0.0) as usize;

        let p = &mut *c.pose;
        p.curious = 0.0;
        p.yaw = s * k!(t; 0.34 0, 0.56 0.45, 0.78 0.45, 1.02 0.98, 2.05 0.92, 2.42 0.80, 4.62 0.80, 4.95 0);
        p.lean.x = k!(t; 0.74 0, 0.86 0.07, 1.05 -0.68, 1.32 -0.46, 1.48 -0.66, 1.80 -0.28, 1.92 -0.50, 2.05 -0.30, 2.22 0.34, 2.42 0.18, 3.80 0.12, 4.20 -0.06, 4.55 -0.10, 4.75 0);
        p.head.x = k!(t; 0.74 0, 0.86 0.10, 1.05 -0.38, 1.32 -0.28, 1.48 -0.36, 1.80 -0.14, 1.92 -0.26, 2.05 0.12, 2.22 0.26, 2.42 -0.10, 2.70 0);
        p.beak = k!(t; 0.0 0, 0.08 0.3, 0.30 0, 0.80 0, 0.95 0.65, 1.05 0.08, 2.03 0.08, 2.12 0.80, 2.50 0.35, 3.30 0.18, 3.88 0, 4.00 0.7, 4.30 0.4, 4.55 0.1, 4.70 0, 4.84 0.85, 5.2 0.5, 5.5 0);
        // Its eyes: on the calendar, on the page as it sails away, on the new one.
        let new = cal.place.transform_point3(vec3(0.0, 0.45, 0.0));
        let look = to(cal.page().lerp(new, smooth(SEES - 0.2, SEES + 0.05, t))) * k!(t; 0.30 0, 0.45 1, 4.55 1, 4.85 0);
        gaze(p, look, look * k!(t; 0.34 0, 0.56 1.2, 0.78 1.2, 0.95 0, 2.42 0, 2.70 0.8, 4.60 0.8, 4.85 0));
        let wide = k!(t; 0.0 0, 0.08 1, 0.40 0.3, 0.80 0, 2.55 0, 2.75 1, 3.88 0.3, 4.00 1.7, 4.6 0.8, 4.8 0);
        let shut = (1.52..2.12).contains(&t) || (PLOP - 0.04..PLOP + 0.18).contains(&t);
        for e in &mut p.face.eye {
            *e = if shut { Eye::SQUEEZE } else { Eye { size: 1.0 + 0.12 * wide, ..*e } };
        }
        p.squash = k!(t; 0.0 1, 0.10 1.06, 0.30 1, 1.80 0.96, 2.05 1.06, 2.36 1.02, 2.46 0.86, 2.66 1.03, 2.9 1, 3.80 1, 3.90 0.97, 4.02 1.08, 4.22 1, 4.48 1, 4.68 0.80, 4.84 1.13, 5.18 1.0, 5.28 0.84, 5.46 1.04, 5.65 1);
        // There is another one under it!
        let starts = k!(t; 3.88 0, 4.00 1, 4.25 0.4, 4.55 0);
        p.crane.y += 0.14 * starts;
        // Both feet up as it sits; under it again for the jump.
        let feet = k!(t; 2.16 0, 2.44 1, 4.44 1, 4.62 0);
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.at = vec3([0.10, -0.10][i], 0.02, 0.44) * feet;
            f.pitch = 1.05 * feet + 0.12 * feet * osc(t + 0.35 * i as f32, 0.9) + 0.35 * starts;
            f.yaw = 0.30 * feet;
        }
        let grips = hold(t - 0.90, GIVES - 0.90, 0.15, 0.04);
        if grips > 0.0 {
            // The corner looks out of its beak.
            self.grip.hold(c, corner + vec3(-0.05 * s, 0.02, 0.05), grips);
        }
        let p = &mut *c.pose;
        let sits = k!(t; 2.12 0, 2.42 1, 4.46 1, 4.66 0);
        if t > GIVES {
            self.grip.legs.rise(p);
            // As deep as its bottom is above the ground, and a little more: it is soft.
            p.hips.y -= (self.grip.legs.belly(p) + 0.04) * sits;
        }
        // It braces itself, tumbles back when the page gives way, and lands.
        let back = k!(t; 0.78 0, 1.05 0.3, 1.32 0.7, 1.48 0.4, 1.80 0.9, 2.05 0.6, 2.10 0);
        let mill = hold(t - GIVES, PLOP + 0.10 - GIVES, 0.05, 0.12);
        wings(p, 0.45 * back + k!(t; 2.40 0, 2.50 0.7, 2.75 0.12, 4.4 0.12, 4.6 0) + 0.8 * starts, -0.7 * back);
        for i in 0..2 {
            let a = (t - GIVES) * 5.0 * std::f32::consts::TAU + [0.0, 2.4][i];
            p.wing[i].raise += mill * (UP + 0.5 * a.cos());
            p.wing[i].swing += mill * 0.5 * a.sin();
        }
        p.at = vec2(-s * k!(t; 2.05 0, 2.42 0.22, 4.62 0.22, 4.95 0), 0.12 * bump(part(2.08, 2.42, t)));
        p.tail.x = wig(t, 6.0, SEES + 0.1, SEES + 0.6) + wig(t, 6.0, 4.9, 6.9);
        // A happy new year!
        p.at.y += 0.46 * bump(part(JUMPS, DOWN, t)) + 0.16 * bump(part(5.36, 5.68, t));
        let throws = k!(t; 4.60 0, 4.70 -0.35, 4.84 1.15, 5.26 0.9, 5.55 0) + 0.35 * hold(t - 4.90, 0.50, 0.08, 0.15) * osc(t - 4.90, 6.0);
        for w in &mut p.wing {
            w.raise += throws * UP;
        }
        let glad = k!(t; 4.62 0, 4.78 1, 7.0 1, 7.4 0);
        p.face.smile = k!(t; 0 0.3, 2.6 0.1, 3.95 0.5, 4.75 1, 7.4 0.4);
        p.face.blush = 1.0 + 0.4 * glad;
        if t > 4.62 {
            grin(p, glad);
        }
        wave(p, t - 5.70, 1.15, 1 - near);
        p.head.z += 0.03 * glad * osc(t, 1.1);

        if self.strikes && c.at(0.02) {
            c.sound(Sound::Midnight, 1.0, 0.6);
        }
        for (at, sound, pitch, gain) in [
            (BITES, Sound::Rustle, 1.5, 0.35),
            (1.80, Sound::Tear, 1.0, 0.9),
            (PLOP, Sound::Thud, 1.15, 0.45),
            (JUMPS, Sound::Quack, 1.05, 0.55),
            (DOWN, Sound::Step, 1.0, 0.4),
        ] {
            if c.at(at) {
                c.sound(sound, pitch, gain);
            }
        }
        for (at, up) in [(0.04, 2.5), (SEES - 0.03, 3.5)] {
            if c.at(at) {
                c.soft.kick(Node::Tuft, vec3(0.0, up, 0.0));
            }
        }
        if c.at(GIVES) {
            c.soft.kick(Node::Belly, vec3(-s * 2.4, 0.6, 0.4));
            c.soft.kick(Node::Tuft, vec3(-s * 3.0, 1.0, 0.0));
        }
        if c.at(PLOP) {
            c.soft.bounce(-2.8);
            c.soft.kick(Node::Belly, vec3(0.0, -2.2, 0.8));
        }
        if c.at(DOWN) {
            c.soft.bounce(-1.6);
        }
        for (at, few) in [(THROWS, 0), (THROWS + 0.11, 3)] {
            if c.at(at) {
                let from = vec2(look::NODES[Node::WingL as usize].0.x + 0.12, look::NODES[Node::Tuft as usize].0.y - 0.3);
                for side in [-1.0, 1.0] {
                    c.fx.paper(&PAPER[few..], from * vec2(side, 1.0), side, c.rng);
                }
            }
        }
        if let Some(s) = self.says.filter(|_| c.at(THROWS + 0.05)) {
            if s == Say::NewYear {
                c.memory.greeted = today(c.now);
            }
            c.tell(s);
        }
        // The last of the paper is gone. (Before a board comes up people have read what it says.)
        if t < 7.6 || self.board && t < 12.0 && c.bubble.words().is_some() {
            return Flow::Stay;
        }
        if self.board { Flow::Then(Box::new(sign::Play::again(false))) } else { Flow::Done }
    }
}

/// It cannot wait: has a look under the last page, when nobody looks.
#[derive(Default)]
pub struct Peek {
    grip: Grip,
}

impl Act for Peek {
    fn name(&self) -> &'static str {
        "peek"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        const TAKES: f32 = 2.05;
        const DROPS: f32 = 3.45;
        let t = c.t;
        let Some(year) = c.year.as_mut() else {
            *c.pose = c.plain;
            return Flow::Done;
        };
        if (TAKES..DROPS).contains(&t) {
            year.pull(k!(t; 2.05 0.02, 2.40 0.22, 2.70 0.20, 3.05 0.245, 3.45 0.23));
        }
        let (page, corner, s) = (year.calendar().page(), year.corner(), year.side);
        let p = &mut *c.pose;
        p.curious = 0.0;
        p.yaw = s * k!(t; 0.15 0, 0.42 0.35, 0.66 0.35, 0.90 -0.22, 1.50 -0.22, 1.76 0.55, 2.05 0.92, 3.42 0.92, 3.66 0, 4.20 0, 4.45 -0.42, 5.55 -0.42, 5.85 0);
        let bow = k!(t; 1.62 0, 1.76 -0.12, 2.05 1, 3.42 1, 3.62 -0.10, 3.85 0);
        p.lean.x = -0.62 * bow;
        p.head.x = -0.32 * bow + 0.16 * k!(t; 4.15 0, 4.45 1, 5.50 1, 5.8 0);
        // At it; is anybody looking? What is under it - and then somebody is looking. Innocently into the air, and one
        // more glance.
        let sees = k!(t; 0.05 0, 0.18 1, 0.62 1, 0.74 0, 1.58 0, 1.72 1, 3.40 1, 3.50 0);
        let round = k!(t; 0.74 0, 0.86 -1, 1.12 -1, 1.24 0.25, 1.50 0.25, 1.60 0);
        let air = k!(t; 4.12 0, 4.32 1, 5.20 1, 5.28 0);
        let look = to(page) * sees + vec2(0.75 * s, 0.0) * round + vec2(-0.6 * s, 0.6) * air + vec2(0.55 * s, 0.0) * hold(t - 5.24, 0.40, 0.05, 0.1);
        gaze(p, look, look * k!(t; 0.15 0, 0.42 0.8, 0.74 0.8, 0.90 0.5, 1.5 0.5, 1.7 0, 4.15 0, 4.40 0.5, 5.5 0));
        let wide = k!(t; 2.35 0, 2.50 1, 3.40 1, 3.60 1.5, 4.05 1.5, 4.3 0);
        for e in &mut p.face.eye {
            e.size = 1.0 + 0.12 * wide;
        }
        let pipes = hold(t - 4.42, 0.85, 0.08, 0.10);
        p.beak = k!(t; 1.80 0, 1.95 0.45, 2.05 0.08, 3.45 0.08, 3.51 0.35, 3.66 0) + 0.22 * pipes * (0.7 + 0.3 * osc(t, 3.0));
        // Stiff as a post when it is caught.
        p.squash = k!(t; 1.62 1, 1.76 1.03, 2.05 1, 3.45 0.97, 3.60 1.10, 3.78 1.03, 4.10 1.04, 4.4 1);
        p.lean.z = 0.05 * s * pipes * osc(t - 4.42, 1.1);
        p.tail.x = wig(t, 6.0, 2.55, 3.35);
        p.face.blush = 1.0 + 0.6 * k!(t; 3.60 0, 3.95 1, 5.5 1, 5.9 0);
        p.face.smile = k!(t; 0 0.4, 2.3 0.4, 2.6 0.9, 3.45 0.2, 3.60 -0.1, 4.1 0, 4.4 0.5, 5.9 0.6);
        wings(p, 0.30 * hold(t - 3.46, 0.35, 0.06, 0.25), -0.25 * hold(t - 4.35, 1.1, 0.2, 0.3));
        let grips = hold(t - 1.80, DROPS - 1.80, 0.24, 0.05);
        if grips > 0.0 {
            // Its beak lifts the corner from below.
            self.grip.hold(c, corner + vec3(-0.08 * s, -0.05, -0.10), grips);
        }
        for (at, pitch, gain) in [(TAKES, 1.5, 0.22), (DROPS, 1.8, 0.35)] {
            if c.at(at) {
                c.sound(Sound::Rustle, pitch, gain);
            }
        }
        if t < 6.0 { Flow::Stay } else { Flow::Done }
    }
}
