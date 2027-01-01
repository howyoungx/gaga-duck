//! On the hour it is a cuckoo clock. It clears its throat, has something far too small to do that with, and quacks as often as the clock
//! strikes, and counts. It is never right: once more than that, or once less. It finds that out by itself, and then it was meant.
//!
//! Four ways of it take turns, noon and six in the evening have their own. Whoever touches it meanwhile is counted.
use super::{calm, looks_away, Beat};
use crate::acts::big::{fetch, sit, sized, FETCH};
use crate::acts::keys::{k, osc};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::{ink, Canvas};
use crate::fx::Bit;
use crate::grow::Stage;
use crate::lines::Say;
use crate::memory::Memory;
use crate::mien;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::{cuckoo, gifts};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::text;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::TAU;

pub const NAME: &str = "chime";

/// So many seconds after the hour it is too late for that. And whoever has not been asked for so long was not there when it struck.
const LATE: f64 = 120.0;
const GAP: f64 = 600.0;
/// So often in one day; but so often of those at an hour that is nothing special.
const DAILY: u32 = 6;
const USUAL: u32 = 4;
const HOURS: std::ops::RangeInclusive<u8> = 7..=23;
/// Somebody was there so many seconds ago.
const THERE: f32 = 120.0;

/// Which hour it was when it was asked last, and when that was; since when it has one to tell; how many it has told today, and how many of
/// those were nothing special.
#[derive(Clone, Copy, Debug)]
pub struct Tally {
    hour: u32,
    at: f64,
    due: Option<f64>,
    day: u32,
    told: [u32; 2],
}
impl Default for Tally {
    fn default() -> Self {
        Tally { hour: u32::MAX, at: 0.0, due: None, day: 0, told: [0; 2] }
    }
}
impl Tally {
    /// The clock on the wall was set: that is no hour that has struck.
    pub fn forget(&mut self) {
        (self.hour, self.due) = (u32::MAX, None);
    }
}

/// Will it tell this hour, if nothing is in its way? (Two out of five it lets pass, every day others.)
fn minds(s: &Tally, day: u32, hour: u8) -> bool {
    let special = matches!(hour, 12 | 18);
    HOURS.contains(&hour) && s.told[0] < DAILY && (special || s.told[1] < USUAL && (day + 3 * hour as u32) % 5 >= 2)
}
/// It will have something to say on the hour, and that is less than so many minutes away: then it does not chat before that.
pub fn nears(p: &Pet, minutes: f64) -> bool {
    p.settings.sass > 0 && 60.0 - p.now.minute as f64 <= minutes && minds(&p.brain.daily.chimes, p.now.date(), p.now.hour + 1)
}

/// In every tick in which nothing else is due: has the clock just struck?
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let now = p.now;
    let hour = now.date() * 24 + now.hour as u32;
    let s = &mut p.brain.daily.chimes;
    if s.hour != hour {
        let struck = s.hour != u32::MAX && hour == s.hour + 1 && now.unix - s.at < GAP;
        s.due = struck.then(|| now.unix - now.minute as f64 * 60.0 - now.unix.rem_euclid(60.0));
        s.hour = hour;
    }
    s.at = now.unix;
    if s.day != now.date() {
        (s.day, s.told) = (now.date(), [0; 2]);
    }
    if s.due.is_some_and(|d| now.unix - d >= LATE) || !minds(s, now.date(), now.hour) {
        s.due = None;
    }
    s.due?;
    let free = p.doing() == "idle" && !p.hand.busy() && p.brain.menu <= 0.0 && p.words().is_none() && !p.young();
    if !free || !p.settings.talk || p.world.quiet > THERE || !calm(p) {
        return None;
    }
    let s = &mut p.brain.daily.chimes;
    s.due = None;
    s.told[0] += 1;
    s.told[1] += !matches!(now.hour, 12 | 18) as u32;
    let way = match now.hour {
        12 => Way::Noon,
        18 => Way::Six,
        _ => WAYS[p.bags.draw(NAME, WAYS.len(), &mut p.rng)],
    };
    let bare = bare(&p.memory);
    let more = p.bags.draw("chime.more", 2, &mut p.rng) == 0;
    let mute = crate::brain::hushed(p);
    Some(Box::new(Chime { mute, ..Chime::new(if way == Way::Springs && !bare { Way::Door } else { way }, now.hour, more) }))
}

/// Is there room on its head for a clock? (Not if it wears something, or a piece of its shell.)
fn bare(m: &Memory) -> bool {
    m.wear == 0 && m.grow.stage() != Stage::Fluff
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    /// Its beak comes out of a little door.
    Door,
    /// It beats its belly, and that makes waves.
    Belly,
    /// It rings a little bell, and does not know any more how far it has got.
    Forgets,
    /// It is the cuckoo, and the spring as well.
    Springs,
    /// Twelve, and it is hungry. Six, and it is off.
    Noon,
    Six,
}
const WAYS: [Way; 4] = [Way::Door, Way::Belly, Way::Forgets, Way::Springs];

/// Seconds: it clears its throat; fetches the thing (so long); and begins.
const TURNS: f32 = 0.42;
const TAKES: f32 = 1.0;
const BEGINS: f32 = 1.54;
/// So long it says nothing about it.
const AWAY: f32 = 1.45;

pub struct Chime {
    way: Way,
    /// What a clock would strike.
    hour: usize,
    /// It has spoken a short while ago: now it only looks away.
    mute: bool,
    side: f32,
    /// When it quacks; when it begins again; when it finds out; when it looks away; when all of it is over.
    plan: Vec<f32>,
    again: f32,
    found: f32,
    away: f32,
    end: f32,
    t: f32,
    /// What it has counted to, when the last one was, and how often they have touched it.
    count: usize,
    last: f32,
    taps: usize,
    tapped: bool,
    /// How long the pointer has kept still, where; how long ago they had touched anything; and since when nobody has had a finger on it.
    still: f32,
    at: Option<Vec2>,
    quiet: f32,
    free: f32,
    grip: [Reach; 2],
    /// Where its stick is, and how much of its things is there.
    beats: Affine3A,
    much: f32,
    left: f32,
    /// Where they were drawn last.
    seen: Cell<Option<Affine3A>>,
}

impl Chime {
    fn new(way: Way, hour: u8, more: bool) -> Self {
        let n = (hour as usize + 11) % 12 + 1;
        let (mut plan, mut again) = (vec![], f32::MAX);
        let mut row = |from: f32, n: usize, beat: f32| {
            plan.extend((0..n).map(|i| from + beat * i as f32));
            from + beat * n.max(1) as f32
        };
        let (found, away) = match way {
            Way::Forgets => {
                // All of that within seven seconds, whatever the hour is: the later, the more hurry.
                let half = n.div_ceil(2);
                let stops = row(BEGINS - 0.2, half, (1.2 / half as f32).clamp(0.20, 0.40));
                again = stops + 0.70;
                let end = row(again, n + 1, (1.5 / n as f32).clamp(0.13, 0.32));
                (end + 0.05, end + 0.50)
            }
            Way::Noon => {
                let mut at = BEGINS;
                for i in 0..13 {
                    plan.push(at);
                    at += lerp(0.40, 0.17, i as f32 / 11.0) + if i == 11 { 0.45 } else { 0.0 };
                }
                (at, at + 1.75)
            }
            Way::Six => {
                let end = row(BEGINS, 4, 0.44);
                (end + 0.20, end + 2.0)
            }
            _ => {
                let more = more || n < 3;
                let end = row(BEGINS, if more { n + 1 } else { n - 1 }, (3.4 / n as f32).clamp(0.30, 0.50));
                // (What is missing takes it a while longer.)
                let found = end + if more { 0.10 } else { 0.55 };
                (found, found + 0.60)
            }
        };
        let end = away + match way { Way::Noon => 0.35, Way::Six => 0.0, _ => AWAY };
        Chime {
            way, hour: n, mute: false, side: 0.0, plan, again, found, away, end, t: 0.0, count: 0, last: -9.0, taps: 0, tapped: false, still: 0.0, at: None, quiet: 0.0, free: 9.0,
            grip: Default::default(), beats: Affine3A::IDENTITY, much: 0.0, left: 1.0, seen: Cell::new(None),
        }
    }
    /// Once more: one number further.
    fn quacks(&mut self, c: &mut Ctx, t: f32, tapped: bool) {
        (self.count, self.last, self.tapped) = (self.count + 1, t, tapped);
        let up = match self.way {
            Way::Noon => 1.0 + 0.03 * self.count as f32,
            Way::Forgets if t >= self.again => 1.12,
            Way::Belly => 0.94,
            _ => 1.0,
        };
        // Softer than it usually speaks: nobody has asked.
        let flat = self.way == Way::Noon && self.count > 12 && !tapped;
        let (sound, pitch) = if flat { (Sound::Muffled, 0.72) } else if tapped { (Sound::Surprise, 1.05) } else { (Sound::Ga, up) };
        c.cues.push(Cue::sung(sound, pitch, 0.42));
        if tapped {
            return;
        }
        let s = self.side;
        match self.way {
            Way::Door => c.sound(Sound::Tick, 0.8, 0.22),
            Way::Belly => {
                c.cues.push(Cue { pull: 0.35, ..Cue::new(Sound::DuangBelly, 0.9, 0.34) });
                c.soft.kick(Node::Belly, vec3(-0.5 * s, 0.5, -3.4));
                c.soft.bounce(-0.9);
            }
            Way::Forgets | Way::Six => c.sound(Sound::Tick, 2.0, 0.30),
            Way::Springs | Way::Noon => c.soft.bounce(if flat { -2.6 } else { 1.5 }),
        }
    }
    /// They are at something else by now: a key, a button, the wheel, and that was not for us.
    fn elsewhere(&mut self, c: &Ctx) -> bool {
        let to = c.hand.pointer;
        self.still = if to == self.at { self.still + c.dt } else { 0.0 };
        self.free = if c.hand.hold.is_some() || c.poke.is_some() { 0.0 } else { self.free + c.dt };
        self.at = to;
        let quiet = std::mem::replace(&mut self.quiet, c.world.quiet);
        quiet > c.world.quiet + 0.25 && self.still > 0.25 && self.free > 0.9
    }

    #[optimize(size)]
    fn plays(&mut self, c: &mut Ctx, t: f32) {
        let (s, way) = (self.side, self.way);
        let u = t - self.last;
        let gone = if way == Way::Six { self.found } else { self.away };
        let on = smooth(BEGINS - 0.46, BEGINS - 0.22, t) * smooth(gone + 0.04, gone - 0.10, t);
        let p = &mut *c.pose;
        p.curious = smooth(0.3, 0.0, t).max(smooth(self.end - 0.3, self.end, t));
        // Ahem.
        let hem = hold(t, TURNS + 0.05, 0.12, 0.12);
        mien::HUFFY.looking(0.0, 0.4).on(p, hem);
        p.head.x += 0.16 * hem - 0.26 * (bump(part(0.14, 0.26, t)) + bump(part(0.28, 0.40, t)));
        p.squash *= 1.0 - 0.03 * (bump(part(0.14, 0.26, t)) + bump(part(0.28, 0.40, t)));
        fetch(p, part(TURNS, TURNS + TAKES, t) * FETCH, s);
        // There it stands, and is important.
        let counts = smooth(BEGINS - 0.35, BEGINS - 0.1, t) * smooth(self.found + 0.02, self.found - 0.06, t);
        mien::SMUG.looking(0.45 * s, 0.55).on(p, counts);
        p.head.x += 0.05 * counts;
        let beat = k!(u; -0.01 0, 0.035 1, 0.11 0.7, 0.24 0);
        match way {
            Way::Door => {
                // Shut, its beak is behind it. Out with it, and back.
                let out = k!(u; 0 0, 0.05 1.15, 0.15 1, 0.27 0);
                p.crane.z += on * lerp(-0.15, 0.17, out);
                p.lean.x -= 0.10 * on * out;
                p.head.x -= on * 0.07;
                p.squash *= 1.0 + 0.035 * out * on;
                p.tail.y += 0.5 * out * on;
            }
            Way::Belly => {
                let hit = k!(u; 0 1, 0.06 0.9, 0.20 0);
                p.lean.x += 0.05 * on * (1.0 - hit);
                p.head.x += 0.05 * on * hit;
                p.squash *= 1.0 + on * (0.030 * osc(u, 5.0) * (-u * 5.0).exp());
                p.wing[(s > 0.0) as usize].raise += on * 0.30;
            }
            Way::Forgets | Way::Six => {
                p.lean.z += 0.05 * s * on * beat;
                p.head.z -= 0.08 * s * on * beat;
                p.at.y += 0.035 * on * bump(part(0.0, 0.16, u));
            }
            Way::Springs | Way::Noon => {
                // Down it goes, and out: boing.
                let tired = if way == Way::Noon { 0.8 + 0.02 * self.count as f32 } else { 1.3 };
                p.at.y += 0.155 * tired * on * bump(part(0.0, 0.22, u));
                p.squash *= 1.0 + on * k!(u; 0 -0.12, 0.05 0.13, 0.15 0.05, 0.22 -0.11, 0.34 -0.05);
                for (w, m) in p.wing.iter_mut().zip([1.0, 0.8]) {
                    w.raise += on * m * (0.12 + 0.75 * bump(part(0.0, 0.26, u)));
                }
            }
        }
        // (A quack that is seen.)
        let wide = if way == Way::Noon && self.count > 12 { 0.25 } else { 0.95 };
        p.beak = lerp(p.beak, wide, beat * smooth(self.away + 0.2, self.away, t));
        if self.tapped {
            mien::SURPRISED.looking(0.0, -0.2).on(p, hold(u, 0.34, 0.03, 0.14));
        }
        // Where was it?
        if way == Way::Forgets {
            let q = t - (self.again - 0.70);
            let lost = hold(q, 0.70, 0.07, 0.08);
            mien::SPEECHLESS.looking(0.9 * k!(q; 0.16 0, 0.24 1, 0.40 1, 0.48 -1), 0.9).on(p, lost);
            p.head.z += 0.20 * s * lost;
            p.head.x += 0.08 * lost;
            mien::KEEN.looking(0.3 * s, 0.4).on(p, hold(t - self.again, self.found - self.again, 0.05, 0.1) * 0.8);
            p.beak = p.beak.max(beat * 0.9 * hold(t - self.again + 0.05, self.found - self.again + 0.1, 0.05, 0.1));
        }
        match way {
            Way::Noon => {
                // That was too much on an empty stomach.
                p.flush = 0.5 * smooth(BEGINS + 1.0, self.found - 0.4, t) * smooth(self.found + 0.5, self.found, t);
                let down = back_out(part(self.found - 0.42, self.found, t)) * smooth(self.end, self.end - 0.35, t);
                sit(p, down);
                p.at.y += 0.07 * bump(part(self.end - 0.35, self.end - 0.05, t));
                mien::DIZZY.on(p, hold(t - self.found + 0.30, 1.00, 0.16, 0.10));
                mien::LISTLESS.looking(0.0, -0.6).on(p, hold(t - self.found - 0.65, self.end - self.found - 0.65, 0.1, 0.2));
                p.head.z += 0.10 * osc(t, 1.2) * down;
                wings(p, 0.35 * down);
            }
            Way::Six => {
                let v = t - self.found;
                // Four. That will do: off with the bell, and then its whole bottom is free for today.
                mien::SPEECHLESS.looking(0.8 * s, 0.1).on(p, hold(v + 0.24, 0.30, 0.06, 0.06));
                p.wing[(s < 0.0) as usize].raise += 1.35 * hold(v + 0.06, 0.45, 0.10, 0.2);
                let party = hold(v - 0.20, self.end - self.found - 0.20, 0.14, 0.22);
                mien::LAUGH.on(p, party);
                let w = (v - 0.20) * TAU * 1.9;
                p.hips.x += 0.085 * w.sin() * party;
                p.lean.z -= 0.13 * w.sin() * party;
                p.head.z += 0.12 * (w - 0.7).sin() * party;
                p.tail.x += 1.2 * (w - 1.0).sin() * party;
                p.at.y += 0.09 * w.sin().abs() * party;
                p.squash *= 1.0 + 0.05 * (2.0 * w).cos() * party;
                for (w2, m) in p.wing.iter_mut().zip([1.0, -1.0]) {
                    w2.raise += (1.15 + 0.35 * m * w.sin()) * party;
                }
            }
            _ => {
                let v = t - self.found;
                let oh = hold(v, self.away - self.found + 0.1, 0.05, 0.1);
                mien::SURPRISED.shut().looking(0.9 * s, 0.75).on(p, oh);
                p.squash *= 1.0 + 0.045 * oh;
                p.tuft.x -= 0.25 * oh;
                let m = c.hand.pointer.map_or(-s, |q| if q.x < c.spot.x { -1.0 } else { 1.0 });
                looks_away(c, Beat { t: t - self.away, len: self.end - self.away, side: m, says: None });
            }
        }
        self.holds(c, t, on, u);
    }
    /// Its wings are at its things.
    #[optimize(size)]
    fn holds(&mut self, c: &Ctx, t: f32, on: f32, u: f32) {
        let (s, p) = (self.side, &*c.pose);
        let own = Rig::root(p, 1.0);
        let thin = p.squash.max(0.3).powf(-0.5);
        let on_body = |x: f32, y: f32, z: f32| own.transform_point3(vec3(x * thin, y * p.squash, z * thin));
        let to = |x: f32, y: f32, z: f32| own.transform_vector3(vec3(x, y, z));
        self.grip = Default::default();
        let i = (s < 0.0) as usize;
        match self.way {
            Way::Door => {
                for (r, m) in self.grip.iter_mut().zip([1.0, -1.0]) {
                    *r = Reach { to: on_body(0.30 * m, 0.92, 0.90), along: to(-0.15 * m, 0.9, 0.35), out: to(m, 0.0, 0.5), round: 0.15, grip: on };
                }
            }
            Way::Belly => {
                // It draws back before each, and lets it fall.
                let next = self.plan.iter().find(|a| **a > t).map_or(9.0, |a| a - t);
                let down = smooth(0.09, 0.0, next).max(k!(u; 0 1, 0.05 0.8, 0.20 0)) * smooth(self.found + 0.3, self.found, t).max(0.0);
                let hand = on_body(s * lerp(0.44, 0.36, down), lerp(0.66, 0.60, down), lerp(0.94, 0.98, down));
                let way = to(s * lerp(0.35, -0.72, down), lerp(0.90, -0.42, down), lerp(0.55, -0.10, down)).normalize_or(Vec3::Y);
                self.beats = Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, way), hand);
                self.grip[i] = Reach { to: hand, along: to(-0.3 * s, 0.1, 0.9), out: to(s, 0.2, 0.4), round: 0.1, grip: on };
            }
            Way::Forgets | Way::Six => {
                // Beside its head, and shaken.
                let v = on * smooth(self.found, self.found - 0.1, t).max((self.way == Way::Forgets) as u8 as f32);
                let swing = osc(u, 6.0) * (-u * 7.0).exp();
                self.grip[i] = Reach { to: on_body(s * (0.93 + 0.05 * swing), 0.98, 0.42), along: to(0.35 * s, 0.9, 0.2), out: to(s, 0.0, 0.3), round: 0.0, grip: v };
            }
            _ => {}
        }
    }
    /// Where its thing is now, in this picture.
    fn place(&self, rig: &Rig) -> Affine3A {
        let (t, s) = (self.t, self.side);
        match self.way {
            Way::Door => rig.beside(vec3(0.0, 1.045, 0.90)),
            Way::Belly => self.beats,
            Way::Forgets | Way::Six => {
                let tip = rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR }).translation;
                let u = t - self.last;
                let swings = 0.75 * osc(u, 5.0) * (-u * 6.0).exp();
                let mut at = Vec3::from(tip) + vec3(0.03 * s, -0.20, 0.10);
                let mut turn = swings;
                let v = t - self.found;
                if self.way == Way::Six && v > 0.0 {
                    // There it goes.
                    at += vec3(1.4 * s * v, 3.4 * v - 4.6 * v * v, -0.9 * v);
                    turn -= 11.0 * s * v;
                }
                Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), at)
            }
            _ => {
                rig.hook(Hook::Crown) * Affine3A::from_translation(vec3(0.0, -0.035, 0.03))
            }
        }
    }
}

fn wings(p: &mut Pose, raise: f32) {
    p.wing.iter_mut().for_each(|w| w.raise += raise);
}

impl Act for Chime {
    fn name(&self) -> &'static str {
        NAME
    }
    /// A finger does not end it: it is counted. (But it can be carried off.)
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 1.9, right: 1.9, up: 3.1, down: 0.45 }
    }
    fn reach(&self) -> [Reach; 2] {
        self.grip
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let w = c.world;
        if w.typing || w.hush || c.menu || c.hidden || c.called || c.sign.is_some() || self.elsewhere(c) {
            return Flow::Done;
        }
        if self.side == 0.0 {
            self.side = c.side(1.3, 1.1);
        }
        let (t, before) = (c.t, self.t);
        self.t = t;
        if t >= self.again && before < self.again {
            self.count = 0;
        }
        if c.poke.is_some() && (BEGINS - 0.3..self.found).contains(&t) {
            self.taps += 1;
            self.quacks(c, t, true);
        }
        // (However long a picture takes, none of them is left out.)
        for i in 0..self.plan.len() {
            if (before..t).contains(&self.plan[i]) {
                self.quacks(c, t, false);
            }
        }
        for (at, sound, pitch, gain) in [(0.14, Sound::Muffled, 1.0, 0.30), (0.28, Sound::Muffled, 1.15, 0.34), (TURNS + 0.10, Sound::Rustle, 1.3, 0.25), (BEGINS - 0.30, Sound::Pop, 1.5, 0.30)] {
            if (before..t).contains(&at) {
                c.sound(sound, pitch, gain);
            }
        }
        self.plays(c, t);
        let gone = if self.way == Way::Six { self.found + 0.42 } else { self.away };
        self.much = back_out(part(BEGINS - 0.38, BEGINS - 0.14, t)) * smooth(gone, gone - 0.16, t) * (self.way != Way::Noon || bare(c.memory)) as u8 as f32;
        let says = match self.way { Way::Noon => self.found + 0.45, Way::Six => self.found + 0.30, _ => self.away };
        if (before..t).contains(&self.found) {
            match self.way {
                Way::Noon => {
                    c.sound(Sound::Hum, 0.6, 0.30);
                    c.soft.kick(Node::Belly, vec3(0.0, -1.5, 1.2));
                    c.fx.pop(Bit::Puff, vec2(-0.5, 0.1), c.rng);
                    c.fx.pop(Bit::Puff, vec2(0.5, 0.1), c.rng);
                }
                Way::Six => c.sound(Sound::Whoosh, 1.3, 0.35),
                _ => c.soft.kick(Node::Tuft, vec3(0.0, 2.0, 0.0)),
            }
        }
        if self.way == Way::Six && (before..t).contains(&(self.found + 0.38)) {
            c.sound(Sound::Tick, 2.0, 0.25);
            c.fx.pop(Bit::Star, vec2(1.25 * self.side, 1.9), c.rng);
            c.fx.paper(&[0xFFB84A, 0xF27C6C, 0x7CC4A0, 0x77B5E0, 0xFFD966], vec2(0.0, 1.5), -self.side, c.rng);
        }
        if (before..t).contains(&says) && c.settings.talk && !self.mute {
            let less = self.count < self.hour;
            c.tell(match self.way {
                _ if self.taps > 0 => Say::ChimeTap,
                Way::Noon => Say::ChimeNoon,
                Way::Six => Say::ChimeSix,
                Way::Forgets => Say::ChimeAgain,
                _ if less => Say::ChimeLess,
                _ => Say::ChimeMore,
            });
        }
        if t >= self.end { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.left = (self.left - dt / 0.25).max(0.0);
        self.left > 0.0 && self.much > 0.0
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let much = self.much * self.left;
        if much < 0.02 {
            return;
        }
        let worn = matches!(self.way, Way::Springs | Way::Noon);
        let place = match self.seen.get() {
            Some(at) if self.left < 1.0 && !worn => at,
            _ => self.place(rig),
        };
        self.seen.set(Some(place));
        let place = sized(place, much);
        match self.way {
            Way::Door => {
                let u = self.t - self.last;
                cuckoo::door(rig, &place, k!(u; 0 0, 0.05 1, 0.16 0.9, 0.30 0), cam);
            }
            Way::Belly => cuckoo::beater(rig, &place, cam),
            Way::Forgets | Way::Six => gifts::draw(6, rig, &place, cam),
            _ => cuckoo::clock(rig, &place, self.hour as f32, &cam.worn()),
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.left < 1.0 {
            return;
        }
        let t = self.t;
        if self.way == Way::Belly {
            // From where it was hit, over all of its belly.
            let mid = cam.at(vec3(0.09 * self.side, 0.55, 0.80));
            for &at in self.plan.iter().filter(|a| (0.0..0.75).contains(&(t - **a))) {
                for late in [0.0, 0.12] {
                    let v = (t - at - late) / 0.60;
                    if (0.0..1.0).contains(&v) {
                        let (r, a) = (lerp(0.07, 0.56, v * (2.0 - v)) * cam.unit, 0.95 * (1.0 - v));
                        let w = lerp(0.022, 0.009, v) * cam.unit;
                        c.shape(mid, r * 1.1 + 2.0, ink(0xE08A58, a), |q| (vec2(q.x, q.y * 1.18).length() - r).abs() - w);
                    }
                }
            }
        }
        // How far it has got. It stays up there when it finds out.
        let u = t - self.last;
        let lost = self.way == Way::Forgets && (self.again - 0.55..self.again).contains(&t);
        let stays = if self.way == Way::Six { self.found } else { self.away.min(if self.way == Way::Noon { self.found + 0.4 } else { f32::MAX }) };
        let a = smooth(stays + 0.1, stays - 0.05, t) * if self.count > 0 { 1.0 } else { 0.0 };
        if a < 0.02 {
            return;
        }
        let pop = back_out(part(0.0, 0.13, u)).max(0.75);
        let wrong = t > self.found;
        let size = 0.34 * pop * if wrong { 1.0 + 0.12 * bump(part(self.found, self.found + 0.2, t)) } else { 1.0 };
        let shakes = if wrong { 0.02 * osc(t, 9.0) * smooth(self.found + 0.4, self.found, t) } else { 0.0 };
        let mid = cam.at(vec3(self.side * 0.98 + shakes, 1.72 + 0.06 * bump(part(0.0, 0.2, u)), 0.0));
        let words = if lost { "？".to_string() } else { self.count.to_string() };
// (It turns red as it finds out, and is red at once where that was a finger.)
        let red = if self.tapped { 1.0 } else if self.way == Way::Six { 0.0 } else { smooth(self.found - 0.08, self.found + 0.12, t) };
        for (rgb, k) in [(0x8A5A30, 1.0), (0xDC4A32, red)] {
            if k > 0.0 {
                text::write_rimmed(c, mid, size * cam.unit, ink(rgb, a * k), ink(0xFFFBF0, a * k), &words);
            }
        }
    }
}

/// "door", "belly", "forgets", "springs", "noon", "six"; after a comma the hour; and "less": one is missing.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let mut w = with.split(',');
    let way = match w.next()? {
        "door" => Way::Door,
        "belly" => Way::Belly,
        "forgets" => Way::Forgets,
        "springs" => Way::Springs,
        "noon" => Way::Noon,
        "six" => Way::Six,
        _ => return None,
    };
    let hour = w.next().and_then(|h| h.parse().ok()).unwrap_or(match way { Way::Noon => 12, Way::Six => 18, _ => 15 });
    Some(Box::new(Chime::new(way, hour, !with.ends_with("less"))))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the hour is, it is never right, and nobody has to listen for long.
    #[test]
    fn it_is_always_one_off_and_soon_over() {
        for hour in 0..24u8 {
            let n = (hour as usize + 11) % 12 + 1;
            for way in WAYS {
                for more in [true, false] {
                    let c = Chime::new(way, hour, more);
                    let told = c.plan.iter().filter(|a| **a >= if way == Way::Forgets { c.again } else { 0.0 }).count();
                    assert!(told == n + 1 || told == n - 1 && told > 0, "{way:?} at {hour}: {told}");
                    assert!(c.end <= if way == Way::Forgets { 7.0 } else { 8.5 }, "{way:?} at {hour}: {} s", c.end);
                    assert!(c.plan.windows(2).all(|q| q[1] - q[0] > 0.12) && c.plan.iter().all(|a| *a < c.found) && c.found < c.away && c.away < c.end);
                }
            }
        }
        assert_eq!(Chime::new(Way::Noon, 12, true).plan.len(), 13);
    }
}
