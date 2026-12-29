//! What stands on the desktop while it is at the pond: the empty nest, a sign, its letter under a stone; and what came
//! since then: a plate, a lamp, mail stuck into the straw. The act that leaves puts it up, the one that comes back puts
//! it away again (trip.rs): it is handed on from one to the next.
use crate::acts::trip::LETTER;
use crate::acts::{Ctx, Room};
use crate::canvas::{capsule, ink, Canvas, SHADE};
use crate::lines::{lines, Say};
use crate::pet::{Area, UNITS};
use crate::pond;
use crate::paper;
use crate::props::bundle::{self, Card, Shine, BOARD, BOARD_MID, FLAME, SIGN_TOP};
use crate::props::food::{self, Food};
use crate::rig::{Cam, Rig, TILT};
use crate::text;
use crate::util::{back_out, bump, glide, lerp, smooth, Now};
use glam::{Affine3A, Mat2, Quat, Vec2, Vec3};
use std::cell::RefCell;

/// The ground is seen a little more from above than the duck is: a nest is something to look into.
const LEAN: f32 = 0.30;
/// How far it reaches from its middle, with the light of the lamp and all shadows.
const REACH: Room = Room { left: 1.75, right: 2.10, up: 1.75, down: 0.62 };

/// Screens are narrow up to so many duck units: on a telephone there are 4.27 of them (crates/web), on a computer many more.
const NARROW: f32 = 5.0;

/// What can stand there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Thing {
    Nest,
    Sign,
    Letter,
    Plate,
    Lamp,
    Postcard,
    Aunt,
    Reply,
}
use Thing::*;
/// Those in front come first: they are the ones people touch.
const THINGS: [Thing; 8] = [Letter, Plate, Lamp, Reply, Aunt, Postcard, Sign, Nest];

/// The print of a wet foot. On the ground: right, and towards us.
struct Print {
    at: Vec2,
    /// Where its toes point: 0 away from us, + to the right.
    turn: f32,
    wet: f32,
    /// How long it has been drying; the one beside the plate does not.
    t: f32,
}
const DRY: f32 = 60.0;
/// By the camp's clock: so long ago that nothing is seen of it any more.
const LONG_AGO: f32 = -99.0;

pub struct Camp {
    /// From its place to the middle of the camp (duck units, y up): all of it has to be on the screen.
    pub shift: Vec2,
    /// How far that place is to the right of the duck's spot: it walks about while it leaves and comes back. (Else they are the
    /// same.) Everything here is measured from there, and drawn with a camera that stands there: see `Cam::before`.
    home: f32,
    /// Duck units for 1/96 inch: letters that can be read take more room on a small camp.
    pub inch: f32,
    t: f32,
    /// When each thing came, by the camp's own clock; when it is put away.
    came: [Option<f32>; 8],
    packs: [Option<f32>; 8],
    /// The duck has only just left: its letter still lies where it put it down, so far from its place.
    fresh: bool,
    pub letter: Vec3,
    /// Since when it wobbles, because somebody touched it.
    hit: [f32; 8],
    /// Which of the lines on the sign it is, and since when; and what was written there before.
    state: usize,
    since: f32,
    was: usize,
    /// How near the duck is (0 to 1), and how dark it is outside.
    near: f32,
    pub dark: f32,
    /// Mail that nobody has read yet (bits as in `Trip::marks`); how much of the wax on the sign is there that tells of it.
    unread: u8,
    wax: f32,
    /// Somebody holds up this card to read it: it does not stick in the straw meanwhile.
    pub up: Option<Thing>,
    /// How far the letter is open; how bright the lamp burns; when its flame leapt last.
    pub open: f32,
    on: f32,
    leapt: f32,
    food: Food,
    eaten: f32,
    /// How deep somebody sits in the nest (0 to 1): the straw gives way.
    pub full: f32,
    prints: Vec<Print>,
    /// Such a print, painted once, and how large.
    stamp: RefCell<(f32, Canvas)>,
    /// The width of the last picture, and what of it was covered: shadows do not lie on the things themselves.
    cover: RefCell<(usize, Vec<u8>)>,
}

/// How dark it is outside: 0 by day, 1 at night. The sun sets early in winter.
fn dark(now: &Now) -> f32 {
    let summer = -((now.month as f32 - 0.5) / 12.0 * std::f32::consts::TAU).cos();
    let h = now.minutes() as f32 / 60.0;
    smooth(18.0 + 1.3 * summer, 19.2 + 1.3 * summer, h).max(smooth(7.0 - 0.9 * summer, 6.0 - 0.9 * summer, h))
}

/// The spot of the stage as pointers see it (duck units, y up).
pub fn flat(p: Vec3) -> Vec2 {
    let q = Cam::new(0.0, 0.0, 1.0, TILT).at(p);
    Vec2::new(q.x, -q.y)
}

/// Whole quarters: the picture does not change its size with every little move.
pub fn roomy(r: Room) -> Room {
    let up = |v: f32| (v * 4.0).ceil() * 0.25;
    Room { left: up(r.left), right: up(r.right), up: up(r.up), down: up(r.down) }
}

impl Camp {
    pub fn new() -> Self {
        Camp {
            shift: Vec2::ZERO,
            home: 0.0,
            inch: 0.01,
            t: 0.0,
            came: [None; 8],
            packs: [None; 8],
            fresh: false,
            letter: LETTER,
            hit: [LONG_AGO; 8],
            state: 0,
            since: LONG_AGO,
            was: 0,
            near: 0.0,
            dark: 0.0,
            unread: 0,
            wax: 0.0,
            up: None,
            open: 0.0,
            on: 0.0,
            leapt: LONG_AGO,
            food: Food::new(0),
            eaten: 0.0,
            full: 0.0,
            prints: Vec::new(),
            stamp: RefCell::default(),
            cover: RefCell::default(),
        }
    }

    /// Where its middle is when the duck's spot is there: people like to keep it in a corner, and the camp is wider.
    pub fn fit(spot: Vec2, a: Area, unit: f32) -> Vec2 {
        let (left, right) = ((a.x - spot.x) / unit, (a.x + a.w - spot.x) / unit);
        let below = (a.y + a.h - spot.y) / unit;
        let x = (left + 1.52).max(0.0) + (right - 1.42).min(0.0);
        Vec2::new(x.clamp(-1.2, 1.2), (0.44 - below).clamp(0.0, 0.6))
    }

    /// Reads from the trip what there is to be seen. In every step. `home`: how far the duck's place is from where it
    /// will stand after this step, to the right. Without a trip it is only just going, or is already on its way home.
    pub fn step(&mut self, c: &Ctx, home: f32) {
        let now = c.now.unix;
        let trip = c.memory.trip.as_ref();
        let first = self.t == 0.0;
        self.fresh |= first && trip.is_none_or(|t| now - t.from < 3.0);
        self.t += c.dt.max(1e-4);
        self.home = home;
        self.shift = Self::fit(c.spot + (*c.walk + Vec2::X * home) * c.unit, c.area, c.unit);
        // A large duck has small letters for its size. On a screen so narrow that all of it had to become smaller to fit, nobody
        // could read them; and it is no larger there than one of middle size: so its letters are no smaller, either.
        let least = if c.area.w < NARROW * c.unit { 1.0 / UNITS[1] } else { 0.0 };
        self.inch = (c.area.scale / c.unit).max(least);
        self.dark = dark(&c.now).max(c.night as u8 as f32);
        // The nest and the letter are all it leaves behind itself; what has come later stays until it is put away.
        let mut there = [Nest, Sign, Letter, Plate, Lamp, Postcard, Aunt, Reply].map(|t| matches!(t, Nest | Letter) || self.came[t as usize].is_some());
        if let Some(trip) = trip {
            let gone = now - trip.from;
            self.near = trip.near(now) as f32;
            let state = if self.near >= 0.8 || trip.left(now) < 300.0 {
                3
            } else if self.dark > 0.5 {
                2
            } else {
                (gone >= trip.total / 3.0) as usize
            };
            if state != self.state {
                (self.was, self.state, self.since) = (self.state, state, if first { LONG_AGO } else { self.t });
            }
            // Mail comes when it is a third and half of the way; but not all at once, right after it has left, only
            // because people were so quick to write and to light the lamp.
            let card = self.near >= 1.0 / 3.0 && gone >= trip.total / 6.0;
            let aunt = self.near >= 0.5 && gone >= trip.total / 4.0;
            there = [true, true, true, trip.snack, trip.lamp, card, aunt, trip.answer > 0.0 && now >= trip.answer];
        }
        for (k, there) in there.into_iter().enumerate() {
            // At first one after the other. The letter is there already when the duck has only just left.
            let late = if !first { 0.0 } else if k == Letter as usize && self.fresh { -9.0 } else { 0.07 * k as f32 };
            self.came[k] = if there { self.came[k].or(Some(self.t + late)) } else { None };
        }
        if let Some(trip) = trip {
            self.unread = [(Postcard, pond::CARD), (Aunt, pond::AUNT), (Reply, pond::REPLY)].iter().filter(|m| self.age(m.0) > 0.0 && trip.marks & m.1 == 0).map(|m| m.1).sum();
            self.food.kind = c.memory.trips as usize % food::NAMES.len();
            self.eaten = if trip.marks & pond::BITTEN != 0 { Self::bite(c.memory.trips) } else { 0.0 };
        }
        glide(&mut self.wax, (self.unread != 0) as u8 as f32, 0.04, c.dt);
        // The nearer it is, the brighter the lamp.
        let burns = self.age(Lamp) > 0.6;
        glide(&mut self.on, if burns { lerp(0.45, 1.0, self.near) } else { 0.0 }, 0.18, c.dt);
        for p in &mut self.prints {
            p.t += c.dt;
        }
        self.prints.retain(|p| p.t < DRY);
    }

    /// The line about the plate for this trip (`Say::SnackGone`), and how much was eaten: they have to agree.
    pub fn snack_line(trips: u32) -> &'static str {
        let all = lines(Say::SnackGone);
        all[trips as usize % all.len()].0
    }
    fn bite(trips: u32) -> f32 {
        let words = Self::snack_line(trips);
        if words.contains("没了") { 1.0 } else if words.contains("一半") { 0.5 } else { 0.3 }
    }

    /// How long a thing has been there; below 0: it is not.
    fn age(&self, t: Thing) -> f32 {
        self.came[t as usize].map_or(-1.0, |c| self.t - c)
    }
    pub fn has(&self, t: Thing) -> bool {
        self.age(t) > 0.0
    }
    /// The first mail that nobody has read.
    pub fn news(&self) -> Option<Thing> {
        [(pond::REPLY, Reply), (pond::CARD, Postcard), (pond::AUNT, Aunt)].iter().find(|m| self.unread & m.0 != 0).map(|m| m.1)
    }
    /// Somebody touched it.
    pub fn touch(&mut self, t: Thing) {
        self.hit[t as usize] = self.t;
    }
    pub fn leap(&mut self) {
        self.leapt = self.t;
    }
    pub fn print(&mut self, at: Vec2, turn: f32, wet: f32) {
        self.prints.push(Print { at, turn, wet, t: 0.0 });
    }
    /// Somebody comes along, or something, so far to the right of the spot and so far around it: what is there is put
    /// away. Not the nest: that is where it wants to go.
    pub fn clear(&mut self, x: f32, reach: f32) {
        let board = BOARD.x * self.board();
        for (t, mid, half) in [(Sign, -1.44 + board, board), (Letter, -0.42, 0.30), (Plate, 0.50, 0.35), (Lamp, 1.10, 0.20)] {
            if (self.home + self.shift.x + mid - x).abs() < half + reach {
                self.packs[t as usize].get_or_insert(self.t);
            }
        }
    }
    /// All that is left is put away, one thing after the other. Is anything still to be seen?
    pub fn pack(&mut self, dt: f32) -> bool {
        self.t += dt;
        for (turn, t) in THINGS.into_iter().enumerate() {
            // The nest goes last: cards stick in it.
            self.packs[t as usize].get_or_insert(self.t + 0.04 * turn as f32);
        }
        for p in &mut self.prints {
            p.t = p.t.max(DRY * 0.4) + dt * 100.0;
        }
        self.prints.retain(|p| p.t < DRY);
        !self.prints.is_empty() || THINGS.iter().any(|t| self.grown(*t) > 0.0)
    }
    /// It stands there: it has been stepped at least once.
    pub fn begun(&self) -> bool {
        self.t > 0.0
    }
    /// Something moves that is worth more pictures.
    pub fn lively(&self) -> bool {
        self.came.iter().flatten().any(|c| self.t - c < 1.4) || self.hit.iter().any(|h| self.t - h < 1.0) || self.t - self.leapt < 0.8 || self.t - self.since < 1.0
    }
    pub fn room(&self) -> Room {
        let far = |side: f32, least: f32| self.prints.iter().map(|p| p.at.x * side + 0.3).fold(least, f32::max) + side * self.shift.x;
        Room { left: far(-1.0, REACH.left), right: far(1.0, REACH.right), up: REACH.up + self.shift.y, down: REACH.down - self.shift.y }
    }

    /// Room for something that goes up to so far to each side of its middle, and up.
    pub fn round(&self, aside: f32, up: f32) -> Room {
        Room { left: aside - self.shift.x, right: aside + self.shift.x, up: up + self.shift.y, down: 0.0 }
    }

    /// A place on the ground (right, towards us), seen from its place.
    pub fn ground(&self, at: Vec2) -> Vec3 {
        self.shift.extend(0.0) + Quat::from_rotation_x(LEAN) * Vec3::new(at.x, 0.0, at.y)
    }
    /// So bright is the duck in its light: the darker outside, the more the lamp shows.
    pub fn light(&self) -> f32 {
        1.0 - 0.45 * self.dark
    }
    /// How large the sign is: its words must be readable. And where its right end is, from the duck's spot.
    fn board(&self) -> f32 {
        (96.0 * self.inch / (2.0 * BOARD.x)).clamp(1.0, 1.6)
    }
    pub fn beside(&self) -> f32 {
        self.shift.x - 1.44 + 2.0 * BOARD.x * self.board()
    }
    /// So high its post ends, for whoever writes something above it (duck units above the spot, in the picture).
    pub fn post(&self) -> f32 {
        -self.place(Sign).map_or(0.0, |p| Cam::new(0.0, 0.0, 1.0, TILT).at(p.transform_point3(Vec3::Y * SIGN_TOP)).y)
    }

    /// How much of a thing is there: it grows when it comes, and shrinks when all is packed up.
    fn grown(&self, t: Thing) -> f32 {
        let gone = self.packs[t as usize].map_or(0.0, |p| smooth(0.0, 0.3, self.t - p));
        back_out(self.age(t) / 0.5) * (1.0 - gone)
    }

    /// From a thing's own axes to those of its place; None: it is not there.
    pub fn place(&self, t: Thing) -> Option<Affine3A> {
        let (age, grow) = (self.age(t), self.grown(t));
        if grow <= 0.001 {
            return None;
        }
        let since = self.t - self.hit[t as usize];
        let ring = (-4.5 * since).exp() * (since * 17.0).sin();
        // Lying on the ground: its axes lean with it.
        let on = |x: f32, z: f32| Affine3A::from_rotation_translation(Quat::from_rotation_x(LEAN), self.ground(Vec2::new(x, z)));
        let size = Affine3A::from_scale(Vec3::new(grow * (1.0 + 0.05 * ring), grow * (1.0 - 0.09 * ring), grow));
        Some(match t {
            Nest => on(0.04, -0.12) * size * Affine3A::from_scale(Vec3::new(1.0 + 0.16 * self.full, 1.0, 1.0 + 0.16 * self.full)),
            Letter => {
                let k = if self.fresh { smooth(0.08, 0.50, self.t) } else { 1.0 };
                let at = self.letter.lerp(self.ground(Vec2::new(-0.42, 0.62)), k) + Vec3::Y * 0.10 * bump(k);
                Affine3A::from_rotation_translation(Quat::from_rotation_x(LEAN * k) * Quat::from_rotation_y(0.05 * ring), at) * size
            }
            Plate => on(0.50, 0.66) * Affine3A::from_rotation_z(0.10 * ring) * size,
            Lamp => on(1.10, -0.05) * Affine3A::from_quat(Quat::from_rotation_y(-0.35) * Quat::from_rotation_z(0.10 * ring)) * size,
            Sign => {
                // Upright and straight to us, because there are words on it. New words: it turns around once.
                let k = self.board();
                let turn = smooth(0.0, 0.8, self.t - self.since) * std::f32::consts::TAU;
                Affine3A::from_scale_rotation_translation(Vec3::splat(k * grow), Quat::from_rotation_z(0.09 * ring) * Quat::from_rotation_y(turn), self.ground(Vec2::new(-1.44 + BOARD.x * k, -0.30)))
            }
            Postcard | Aunt | Reply => {
                let (x, y, z, roll) = [(-0.24, 0.47, -0.52, 0.13), (0.09, 0.53, -0.58, -0.04), (0.40, 0.46, -0.50, -0.17)][t as usize - Postcard as usize];
                // What comes later sails down from above; at last it slides into the straw.
                let fall = if self.came[t as usize].is_some_and(|c| c > 1.0) { smooth(1.2, 0.0, age) } else { 0.0 };
                let to = self.ground(Vec2::new(x, z)) + Vec3::new(0.35 * fall * (age * 5.0).cos(), y + 1.0 * fall, 0.0);
                let turn = Quat::from_rotation_z(roll + 0.10 * ring + 0.5 * fall * (age * 5.0).sin()) * Quat::from_rotation_x(-0.10 + 0.7 * fall);
                Affine3A::from_scale_rotation_translation(Vec3::splat(1.18 * grow.min(1.0)), turn, to)
            }
        })
    }

    /// What of it is under the pointer.
    pub fn at(&self, p: Vec2) -> Option<Thing> {
        THINGS.into_iter().find(|&t| {
            let Some(place) = self.place(t).filter(|_| self.up != Some(t)) else { return false };
            let (mid, half) = match t {
                Nest => (Vec3::Y * 0.17, Vec2::new(0.76, 0.34)),
                Letter => (Vec3::Y * 0.07, Vec2::new(0.35, 0.16)),
                Plate => (Vec3::Y * 0.12, Vec2::new(0.37, 0.20)),
                Lamp => (Vec3::Y * 0.33, Vec2::new(0.22, 0.38)),
                Sign => (BOARD_MID, (BOARD + 0.05) * self.board()),
                _ => (Vec3::ZERO, Vec2::new(0.21, 0.16)),
            };
            let q = ((p - flat(place.transform_point3(mid))) / half).abs();
            // Round things have no corners.
            if t == Nest || t == Plate { q.length() < 1.0 } else { q.max_element() < 1.0 }
        })
    }

    /// The light of the lamp on what stands around it. By day it hardly shows.
    fn shine(&self) -> Shine {
        let Some(p) = self.place(Lamp) else { return Shine::NONE };
        Shine { at: p.transform_point3(FLAME), on: self.flame() * lerp(0.20, 0.85, self.dark) }
    }
    fn flame(&self) -> f32 {
        self.on * (1.0 + 0.30 * bump((self.t - self.leapt) / 0.7))
    }

    pub fn props(&self, rig: &mut Rig, cam: &Cam) {
        let (cam, by) = (&cam.before(self.home), &self.shine());
        for t in THINGS {
            let Some(p) = &self.place(t).filter(|_| self.up != Some(t)) else { continue };
            match t {
                Nest => bundle::nest_by(rig, p, cam, by),
                Letter => bundle::letter_by(rig, p, self.open, cam, by),
                Lamp => bundle::lamp(rig, p, self.flame().min(1.0), cam),
                Sign => {
                    bundle::sign_by(rig, p, cam, by);
                    if self.wax > 0.02 {
                        let at = BOARD_MID + Vec3::new(BOARD.x - 0.035, BOARD.y - 0.020, 0.042);
                        bundle::seal(rig, &(*p * Affine3A::from_scale_rotation_translation(Vec3::splat(self.wax), Quat::IDENTITY, at)), cam, by);
                    }
                }
                Plate => {
                    bundle::plate_by(rig, p, cam, by);
                    // It falls onto the plate from a little above.
                    let fall = (1.0 - self.age(Plate) / 0.45).max(0.0);
                    let on = Affine3A::from_translation(Vec3::Y * (0.8 * fall * fall)) * self.food.lies();
                    self.food.draw(rig, &(*p * on), self.eaten, cam);
                }
                Postcard => bundle::card(Card::Postcard, rig, p, cam, by),
                Aunt => bundle::card(Card::Aunt, rig, p, cam, by),
                Reply => bundle::card(Card::Reply, rig, p, cam, by),
            }
        }
    }

    /// The words on the sign: two short lines.
    fn words(state: usize) -> [&'static str; 2] {
        let all = lines(Say::Sign);
        let w = all[state % all.len()].0.trim_end_matches(['。', '，']);
        let (a, b) = w.split_once(['，', '。']).unwrap_or((w, ""));
        [a, b]
    }
    pub fn front(&self, c: &mut Canvas, cam: &Cam) {
        let (Some(p), cam) = (self.place(Sign), &cam.before(self.home)) else { return };
        // Not while it turns around, grows or shrinks. (As it begins to turn, the old ones fade.)
        const FADES: f32 = 0.10;
        let since = self.t - self.since;
        let (state, there) = if since < FADES { (self.was, smooth(FADES, 0.0, since)) } else { (self.state, smooth(0.75, 0.95, since)) };
        let a = smooth(0.4, 0.6, self.age(Sign)) * there * smooth(0.95, 1.0, self.grown(Sign));
        let [one, two] = Self::words(state);
        let mid = cam.at(p.transform_point3(BOARD_MID + Vec3::Z * 0.03));
        let scale = self.inch * cam.unit;
        let wide = 2.0 * BOARD.x * self.board() * cam.unit - 12.0 * scale;
        let size = (12.5 * scale * (wide / text::measure(if text::measure(one, 1.0).x > text::measure(two, 1.0).x { one } else { two }, 12.5 * scale).x.max(1.0)).min(1.0)).round();
        let rows: &[(&str, f32)] = if two.is_empty() { &[(one, 0.0)] } else { &[(one, -0.5), (two, 0.5)] };
        for &(w, row) in rows {
            let at = mid + Vec2::new(-0.5 * text::measure(w, size).x, row * 16.0 * scale);
            // Burnt into the wood: light catches the lower brim.
            text::write(c, at + Vec2::Y * scale.max(1.0).round(), size, ink(0xFFEBC4, 0.7 * a), w);
            text::write(c, at, size, ink(0x5C3614, a), w);
        }
    }
    /// After everything that can be clicked has been drawn: remembers it for `air`.
    pub fn covered(&self, c: &Canvas) {
        let mut o = self.cover.borrow_mut();
        o.0 = c.w;
        o.1.clear();
        o.1.extend(c.px.iter().map(|p| p[3]));
    }

    /// From the ground around `at` (right, towards us) to pixels.
    fn lie(&self, cam: &Cam, at: Vec2) -> Mat2 {
        let axis = |d: Vec2| cam.at(self.ground(at + d)) - cam.at(self.ground(at));
        Mat2::from_cols(axis(Vec2::X), axis(Vec2::Y))
    }
    /// Paints flat on the ground around `at`, up to `reach` away, but not on what stands there. `f` tells colour and
    /// opacity for a place on the ground, seen from `at`.
    pub fn paint(&self, c: &mut Canvas, cam: &Cam, at: Vec2, reach: f32, f: &dyn Fn(Vec2) -> (u32, f32)) {
        let (mid, lie) = (cam.at(self.ground(at)), self.lie(cam, at));
        let back = lie.inverse();
        let cover = self.cover.borrow();
        // The ground is seen from the side: what lies on it is wide, but not high.
        let half = (lie.x_axis.abs() + lie.y_axis.abs()) * reach;
        let end = Vec2::new(c.w as f32, c.h as f32);
        let (from, to) = ((mid - half).floor().clamp(Vec2::ZERO, end), (mid + half).ceil().clamp(Vec2::ZERO, end));
        for y in from.y as usize..to.y as usize {
            for x in from.x as usize..to.x as usize {
                let covered = cover.1.get(y * cover.0 + x).copied().unwrap_or(0);
                let g = back * (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid);
                if covered == 255 || g.abs().max_element() > reach {
                    continue;
                }
                let (rgb, a) = f(g);
                let a = a * (1.0 - covered as f32 / 255.0);
                if a > 0.002 {
                    c.blend(x, y, rgb, a);
                }
            }
        }
    }
    /// A ring on water: `r` its radius, `half` half the width of its line.
    pub fn ring(&self, c: &mut Canvas, cam: &Cam, at: Vec2, r: f32, half: f32, a: f32) {
        self.paint(c, cam, at, r + 3.0 * half, &|g| {
            let d = (g.length() - r) / half;
            // A crest with light on it, a trough behind it.
            if d.abs() < 1.0 { (0xEAF7FF, (1.0 - d * d) * a) } else { (0x5B9CC6, (1.0 - (d + 1.6).abs() / 1.6).max(0.0) * 0.75 * a) }
        });
    }
    fn shadow(&self, c: &mut Canvas, cam: &Cam, at: Vec2, half: Vec2, a: f32) {
        self.paint(c, cam, at, half.max_element() * 1.5, &|g| {
            let d = (g / half).length();
            (SHADE, if d < 1.5 { (-2.0 * d * d).exp() * a * smooth(1.5, 1.1, d) } else { 0.0 })
        });
    }
    /// A wet foot was here. `a`: how wet it still is.
    fn foot(&self, c: &mut Canvas, cam: &Cam, at: Vec2, turn: f32, a: f32) {
        // Painted upright, then laid on the ground.
        const SIZE: f32 = 0.17;
        let r = SIZE * cam.unit;
        let mid = Vec2::splat((1.4 * r).ceil() + 1.0);
        let mut stamp = self.stamp.borrow_mut();
        if stamp.0 != r {
            *stamp = (r, Canvas::new(2 * mid.x as usize, 2 * mid.x as usize));
            paper::print(&mut stamp.1, mid, r, 0.0, 1.0);
        }
        c.place(&stamp.1, mid, cam.at(self.ground(at)), self.lie(cam, at) * (1.0 / cam.unit) * Mat2::from_angle(turn), a);
    }

    /// Shadows, wet prints and the glow of the lamp: clicks go through them.
    pub fn air(&self, c: &mut Canvas, cam: &Cam) {
        if !self.begun() {
            return;
        }
        let cam = &cam.before(self.home);
        let k = |t: Thing| self.grown(t).clamp(0.0, 1.0);
        self.shadow(c, cam, Vec2::new(0.04, -0.02), Vec2::new(0.86, 0.66), 0.34 * k(Nest));
        self.shadow(c, cam, Vec2::new(-1.40 + BOARD.x * self.board(), -0.26), Vec2::new(0.30, 0.20), 0.30 * k(Sign));
        // Not before it lies there.
        let lies = if self.fresh { smooth(0.40, 0.60, self.t) } else { 1.0 };
        self.shadow(c, cam, Vec2::new(-0.41, 0.64), Vec2::new(0.42, 0.34), 0.26 * k(Letter) * lies);
        self.shadow(c, cam, Vec2::new(0.51, 0.68), Vec2::new(0.42, 0.40), 0.30 * k(Plate));
        self.shadow(c, cam, Vec2::new(1.11, 0.0), Vec2::new(0.27, 0.27), 0.32 * k(Lamp));
        if self.eaten > 0.0 {
            self.foot(c, cam, Vec2::new(1.06, 0.80), 0.75, k(Plate));
        }
        for p in &self.prints {
            self.foot(c, cam, p.at, p.turn, p.wet * smooth(0.0, 0.08, p.t) * smooth(DRY, DRY * 0.4, p.t));
            // Drops fly up around it.
            let k = p.t / 0.42;
            if k < 1.0 {
                let mid = cam.at(self.ground(p.at));
                for i in [-1.6, -0.6, 0.5, 1.5] {
                    let up = (0.26 - 0.05 * i * i) * p.wet;
                    let at = mid + Vec2::new(0.11 * i * k, 0.9 * k * k * up - 1.5 * up * k) * cam.unit;
                    let r = 0.019 * cam.unit * (1.0 - 0.5 * k);
                    c.shape(at, 2.0 * r + 2.0, ink(0x8CC4E6, 0.95), |q| capsule(q, Vec2::ZERO, Vec2::new(0.0, -r), r));
                }
            }
        }
        // It goes out while it is put away, or its glow would sink into the ground.
        let on = self.flame() * k(Lamp);
        if on > 0.02 {
            let Some(p) = self.place(Lamp) else { return };
            // Light lies on the ground around it, and hangs in the air.
            self.paint(c, cam, Vec2::new(1.10, 0.0), 0.95, &|g| (0xFFCB70, (1.0 - g.length() / 0.95).max(0.0).powi(2) * on * lerp(0.18, 0.42, self.dark)));
            let r = 0.95 * cam.unit * k(Lamp);
            c.wash(cam.at(p.transform_point3(FLAME)), r, |q| (0xFFC062, (1.0 - q.length() / r).max(0.0).powf(2.2) * on * lerp(0.22, 0.46, self.dark)));
        }
    }
}
