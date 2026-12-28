//! Answers to a pinch: every part of it has several, and none comes twice in a row.
//!
//! The flesh rings by itself (soft.rs). Here is what the duck makes of it: first it is startled by its own wobble, then
//! comes the joke - it gets ready, does it, comes to rest - and something small afterwards.
use super::keys::UP;
use super::{Act, Ctx, Flow, Room};
use crate::face::{Eye, Face};
use crate::fx::{Bit, Fx};
use crate::hand::{wrap, Hold, SPEAKS};
use crate::lines::Say;
use crate::look;
use crate::mien;
use crate::mood::Band;
use crate::pose::{Pose, Wing};
use crate::rig::{Part, Region, Rig};
use crate::soft::{Node, Soft, SCALP};
use crate::synth::{mouth, Cue, Sound};
use crate::util::{bump, lerp, part, smooth, Bags, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// It hops, and hearts and words go up from there; it may be taken hold of while they do. And a foot can be drawn down.
pub(super) const TALL: Room = Room { left: 1.75, right: 1.75, up: 3.10, down: 0.75 };

/// Somebody holds it: it stands still and lets it happen. The face is in hand.rs.
pub struct Held {
    yaw: f32,
    /// So high above the ground: taken in the air it stays there, and its feet hang.
    up: f32,
}

impl Held {
    pub fn new(yaw: f32, up: f32) -> Self {
        Held { yaw, up }
    }
}

impl Act for Held {
    fn name(&self) -> &'static str {
        "held"
    }
    fn room(&self) -> Room {
        Room { up: TALL.up + self.up, ..TALL }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        c.pose.yaw = self.yaw;
        c.pose.curious = 0.3;
        if self.up > 0.0 {
            c.pose.at.y = self.up;
            c.pose.foot.iter_mut().for_each(|f| f.pitch = -0.55);
        }
        if c.hand.hold.is_some() { Flow::Stay } else { Flow::Done }
    }
}

/// Goes from key to key (seconds, value), slowly out of each and slowly into the next.
fn key(t: f32, k: &[(f32, f32)]) -> f32 {
    let i = k.partition_point(|k| k.0 <= t);
    if i == 0 {
        k[0].1
    } else if i == k.len() {
        k[i - 1].1
    } else {
        lerp(k[i - 1].1, k[i].1, smooth(k[i - 1].0, k[i].0, t))
    }
}

/// Up and down again between two moments.
fn beat(from: f32, to: f32, t: f32) -> f32 {
    bump(part(from, to, t))
}
/// The same as something that is thrown.
fn leap(from: f32, to: f32, t: f32) -> f32 {
    let u = part(from, to, t);
    4.0 * u * (1.0 - u)
}
/// To and fro, so many times a second.
fn sway(hz: f32, t: f32) -> f32 {
    (t * TAU * hz).sin()
}

const fn eyes(upper: f32, lower: f32, size: f32, tilt: f32) -> Eye {
    Eye { upper, lower, size, tilt, ..Eye::OPEN }
}
/// Its faces are those of mien.rs. Eyes a size larger: it wobbles, and does not know yet what to make of that.
const WOW: Face = Face { eye: [eyes(1.14, 1.08, 1.15, 0.0); 2], smile: 0.10, blush: 1.0, pupil: 0.92, purse: 0.7, ..mien::SURPRISED.face };
const JOY: Face = mien::LAUGH.face;
const GLAD: Face = mien::HAPPY.face;
const BLISS: Face = mien::BLISS.face;
/// All its strength goes into this, and none is left for the corners of its beak.
const EFFORT: Face = Face { smile: 0.10, blush: 1.15, ..mien::TICKLED.face };
const CROSS: Face = mien::HUFFY.face;
const SMUG: Face = mien::SMUG.face;
const SHY: Face = mien::SHY.face;
const PLAIN: Face = mien::SMILE.face;
/// One eye does something else.
const fn but(mut f: Face, i: usize, e: Eye) -> Face {
    f.eye[i] = e;
    f
}
const fn looks(mut f: Face, x: f32, y: f32) -> Face {
    f.look = [x, y];
    f
}
/// From face to face, each from its moment on. A face changes at once or it is no joke.
fn faces(t: f32, k: &[(f32, Face)]) -> Face {
    let i = k.partition_point(|k| k.0 <= t).max(1) - 1;
    if i == 0 { k[0].1 } else { k[i - 1].1.mix(&k[i].1, smooth(0.0, 0.07, t - k[i].0)) }
}

/// One moment of a reaction.
struct Take<'a, 'b> {
    c: &'a mut Ctx<'b>,
    /// Seconds since it began, now and in the last step.
    u: f32,
    was: f32,
    /// The side it was pinched on: 1 the right of the picture, -1 the left; as a place in `wing` and `foot`.
    s: f32,
    i: usize,
    /// How it stood.
    yaw: f32,
}

impl Take<'_, '_> {
    /// True in the one step that passes this moment.
    fn at(&self, u: f32) -> bool {
        self.was < u && u <= self.u
    }
    fn sound(&mut self, at: f32, sound: Sound, pitch: f32, gain: f32) {
        if self.at(at) {
            self.c.sound(sound, pitch, gain);
        }
    }
    /// Its voice; the beak goes with it.
    fn call(&mut self, at: f32, sound: Sound, pitch: f32, gain: f32) {
        self.sound(at, sound, pitch, gain);
        let open = mouth(sound, (self.u - at) * pitch);
        self.c.pose.beak = self.c.pose.beak.max(open);
    }
    fn pop(&mut self, at: f32, bit: Bit, x: f32, y: f32) {
        if self.at(at) {
            self.c.fx.pop(bit, Vec2::new(x, y), self.c.rng);
        }
    }
    /// Its feet are back on the ground.
    fn thud(&mut self, at: f32, hard: f32) {
        if self.at(at) {
            self.c.soft.bounce(-1.0 - 1.8 * hard);
            self.c.soft.shake(Vec3::new(0.0, -1.2 * hard, 0.0));
            self.c.sound(Sound::Thud, 1.25 - 0.2 * hard, 0.25 + 0.35 * hard);
        }
    }
}

/// How long it takes, and what happens.
#[derive(Clone, Copy)]
struct Play(f32, fn(&mut Take));

/// The bag it is drawn from, and all that is in there.
fn plays(r: Region) -> (&'static str, &'static [Play]) {
    match r {
        Region::CheekL | Region::CheekR => ("cheek", &[Play(1.45, shakes_it_off), Play(1.60, blows_them_up), Play(1.60, wants_more), Play(1.65, rubs_it)]),
        Region::Belly => ("belly", &[Play(1.45, giggles), Play(2.00, hiccups), Play(1.75, pats_it)]),
        Region::WingL | Region::WingR => ("wing", &[Play(1.20, flaps), Play(1.85, takes_off), Play(2.10, spins), Play(1.55, waves)]),
        Region::Beak => ("beak", &[Play(1.00, quacks), Play(2.00, finds_its_voice), Play(2.50, hears_an_echo)]),
        Region::FootL | Region::FootR => ("foot", &[Play(1.20, slaps), Play(1.95, stands_on_one), Play(1.50, dances), Play(1.60, admires_it)]),
        Region::Head => ("head", &[Play(1.20, pops_up), Play(1.85, sees_stars), Play(1.80, hides_like_a_turtle)]),
        Region::Tuft => ("tuft", &[Play(1.60, watches_it_swing), Play(2.05, cannot_reach), Play(2.30, has_an_idea)]),
        Region::Butt => ("butt", &[Play(1.55, looks_round), Play(1.45, moves_over), Play(1.95, wiggles)]),
        Region::Back => ("back", &[Play(1.90, itches), Play(1.90, who_was_that), Play(1.90, ruffles)]),
    }
}
/// After it was rubbed.
const MELTED: [Play; 3] = [Play(1.90, comes_to), Play(1.80, blushes), Play(1.70, wants_more)];
/// It is sad: it does what this part always does, but small; then it is a little glad after all.
const QUIET: [Play; 3] = [Play(1.90, looks_up), Play(2.10, sighs), Play(1.90, leans_on_it)];
const PUFFED: Play = Play(3.40, puffs_up);
/// So long it takes from its surprise to what it does about it.
const TURN: f32 = 0.10;
const CHAIN: Play = Play(1.70, cannot_stop);

pub struct React {
    region: Region,
    /// How far it had been pulled, 0 to 1.
    force: f32,
    yaw: f32,
    play: Play,
    say: Option<Say>,
    quiet: bool,
    /// Its beak was held shut for a while: first of all, out with it.
    burst: bool,
    /// Its clock in the last step.
    t: f32,
}

impl React {
    fn new(region: Region, force: f32, yaw: f32, play: Play) -> Self {
        React { region, force, yaw: wrap(yaw), play, say: None, quiet: false, burst: false, t: 0.0 }
    }
    /// `chain`: its beak was pinched again and again, and now there is no holding it.
    pub fn to(h: Hold, force: f32, yaw: f32, chain: bool, band: Band, bags: &mut Bags, rng: &mut Rng) -> Self {
        let (region, burst) = (h.region, h.region == Region::Beak && h.time > SPEAKS);
        let say = match region {
            Region::CheekL | Region::CheekR => Say::PinchCheek,
            Region::Belly => Say::PinchBelly,
            Region::WingL | Region::WingR => Say::PinchWing,
            Region::Beak => Say::PinchBeak,
            Region::FootL | Region::FootR => Say::PinchFoot,
            Region::Head | Region::Tuft => Say::PinchHead,
            Region::Butt | Region::Back => Say::PinchTail,
        };
        // Words come with one touch in three; else it would never be quiet.
        let say = Some(say).filter(|_| bags.draw("words", 3, rng) == 0);
        if band <= Band::Sad {
            let play = QUIET[bags.draw("quiet", QUIET.len(), rng)];
            return React { say, burst, quiet: true, ..Self::new(region, force, yaw, play) };
        }
        let (name, all) = plays(region);
        let play = match region {
            _ if chain => CHAIN,
            // Whoever pinches it for the first time hears what everybody expects.
            Region::Beak => all[bags.open(name, 0, all.len(), rng)],
            _ => all[bags.draw(name, all.len(), rng)],
        };
        React { say, burst, ..Self::new(region, force, yaw, play) }
    }
    /// It was rubbed for a while.
    pub fn melted(region: Region, yaw: f32, bags: &mut Bags, rng: &mut Rng) -> Self {
        let say = Some(Say::Petted).filter(|_| bags.draw("words", 3, rng) == 0);
        React { say, ..Self::new(region, 0.0, yaw, MELTED[bags.draw("melted", MELTED.len(), rng)]) }
    }
    /// That was too much: its feathers stand on end.
    pub fn puffed(yaw: f32) -> Self {
        React { say: Some(Say::TooMuch), ..Self::new(Region::Belly, 0.0, yaw, PUFFED) }
    }

    /// Wings, beak and feet answer at once; the rest of it has to get over the wobble first.
    fn lead(&self) -> f32 {
        match self.region {
            Region::Beak if self.burst => BURST,
            Region::WingL => faces_us(self.yaw),
            Region::WingR => faces_us(-self.yaw),
            Region::Beak | Region::FootL | Region::FootR => 0.0,
            _ => 0.42 * smooth(0.25, 0.60, self.force),
        }
    }
}

/// Names of all reactions, for `by_name`.
pub fn names() -> Vec<String> {
    let parts = PARTS.iter().flat_map(|&(name, r)| (0..plays(r).1.len()).map(move |k| format!("{name}:{k}")));
    let more = [("melted", MELTED.len()), ("quiet", QUIET.len())].into_iter().flat_map(|(name, n)| (0..n).map(move |k| format!("{name}:{k}")));
    parts.chain(more).chain(["puffed".into(), "chain".into(), "burst".into()]).collect()
}

const PARTS: [(&str, Region); 12] = [
    ("cheek", Region::CheekL), ("cheek2", Region::CheekR), ("belly", Region::Belly), ("wing", Region::WingL), ("wing2", Region::WingR), ("beak", Region::Beak),
    ("foot", Region::FootL), ("foot2", Region::FootR), ("head", Region::Head), ("tuft", Region::Tuft), ("butt", Region::Butt), ("back", Region::Back),
];

/// "cheek" or "cheek:2"; for the studio and for tests.
pub fn by_name(name: &str) -> Option<Box<dyn Act>> {
    let (name, k) = name.split_once(':').unwrap_or((if name.is_empty() { "cheek" } else { name }, "0"));
    let k = k.parse::<usize>().ok()?;
    Some(Box::new(match name {
        "melted" => React::new(Region::CheekL, 0.0, 0.0, *MELTED.get(k)?),
        "quiet" => React { quiet: true, ..React::new(Region::WingL, 0.0, 0.0, *QUIET.get(k)?) },
        "burst" => React { burst: true, ..React::new(Region::Beak, 0.0, 0.0, *plays(Region::Beak).1.get(k)?) },
        "puffed" => React::puffed(0.0),
        "chain" => React::new(Region::Beak, 0.0, 0.0, CHAIN),
        _ => {
            let region = PARTS.iter().find(|p| p.0 == name)?.1;
            React::new(region, 0.0, 0.0, *plays(region).1.get(k)?)
        }
    }))
}

impl Act for React {
    fn name(&self) -> &'static str {
        "react"
    }
    fn room(&self) -> Room {
        TALL
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let lead = self.lead();
        let i = matches!(self.region, Region::CheekR | Region::WingR | Region::FootR) as usize;
        let was = std::mem::replace(&mut self.t, c.t) - lead;
        let mut k = Take { u: c.t - lead, was, s: if i == 0 { 1.0 } else { -1.0 }, i, yaw: self.yaw, c };
        let wing = matches!(self.region, Region::WingL | Region::WingR);
        k.c.pose.yaw = self.yaw * if wing && lead > 0.0 { smooth(0.05, -lead, k.u) } else { smooth(0.35, 0.10, k.u) };
        // Duang: it has no idea what is happening to it.
        let mut start = *k.c.pose;
        start.face = looks(WOW, k.s * 0.5, 0.0);
        start.beak = 0.20 * smooth(0.04, 0.12, k.c.t);
        start.wing.iter_mut().for_each(|w| w.raise = 0.35 * smooth(0.0, 0.1, k.c.t));
        if self.quiet {
            always(&mut k, self.region);
        }
        if k.u >= 0.0 {
            (self.play.1)(&mut k);
            // Out of that it comes quickly, but not with a jerk.
            if lead > 0.0 && !self.burst && k.u < TURN {
                *k.c.pose = start.mix(k.c.pose, smooth(0.0, TURN, k.u));
            }
        } else if self.burst {
            bursts_out(&mut k, lead);
        } else {
            *k.c.pose = start;
        }
        if let Some(s) = self.say.filter(|_| k.at(0.35)) {
            if k.c.settings.talk && !k.c.world.hush {
                k.c.tell(s);
            }
        }
        if k.u > self.play.0 { Flow::Done } else { Flow::Stay }
    }
}

// Cheeks.

/// Shakes it off like water, and opens one eye to see whether it is still there.
fn shakes_it_off(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let env = smooth(0.05, 0.16, u) * smooth(0.74, 0.54, u);
    let w = sway(6.0, u - 0.10) * env;
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.head = Vec3::new(-0.10 * env + 0.12 * beat(1.0, 1.3, u), s * 0.24 * beat(0.0, 0.16, u) + 0.40 * w, 0.06 * w);
    p.lean = Vec3::new(-0.03 * env, -0.12 * w, 0.03 * w);
    p.squash = 1.0 - 0.05 * env;
    for (j, wing) in p.wing.iter_mut().enumerate() {
        wing.raise = (0.45 + 0.25 * if j == 0 { w } else { -w }) * env;
    }
    p.tail.x = 0.7 * sway(4.0, u) * smooth(0.85, 1.0, u);
    p.face = faces(u, &[(0.0, EFFORT), (0.68, but(looks(PLAIN, s * 0.9, 0.2), i, Eye::SQUEEZE)), (1.0, JOY)]);
    k.sound(0.08, Sound::Shake, 1.05, 0.5);
}

/// You can press the air out of a cheek? It has more.
fn blows_them_up(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let full = smooth(0.05, 0.28, u) * if u < 0.95 { 1.0 } else { 0.0 };
    k.c.soft.puff = full * (1.0 + 0.10 * sway(11.0, u) * smooth(0.6, 0.9, u));
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.breath = 1.2 * full;
    p.head = Vec3::new(key(u, &[(0.0, 0.0), (0.22, 0.14), (0.95, 0.04), (1.02, -0.12), (1.3, 0.0)]), -s * 0.22 * full, s * 0.06 * full);
    p.crane = Vec3::new(0.0, 0.02 * full, 0.05 * beat(0.95, 1.2, u));
    p.squash = 1.0 - 0.03 * full;
    for w in &mut p.wing {
        w.raise = 0.30 * full;
        w.swing = -0.25 * full;
    }
    p.beak = 0.45 * beat(0.94, 1.22, u);
    p.face = faces(u, &[(0.0, looks(CROSS, s, 0.0)), (0.96, WOW), (1.24, looks(SMUG, s * 0.8, 0.0))]);
    if k.at(0.95) {
        k.c.sound(Sound::Puff, 1.0, 0.7);
        k.c.fx.pop(Bit::Breath, Vec2::new(-s * 0.45, look::JAW.y - 0.08), k.c.rng);
    }
}

/// That was nice. It leans over to where the fingers were: again?
fn wants_more(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let to = smooth(0.0, 0.25, u) * smooth(1.6, 1.3, u);
    let rub = sway(1.9, u - 0.25) * to;
    let p = &mut *k.c.pose;
    p.curious = 0.3;
    p.head = Vec3::new(0.05 * sway(1.9, u - 0.12) * to, s * 0.10 * to, -s * (0.24 + 0.07 * rub) * to);
    p.crane.x = s * 0.03 * rub;
    p.lean.z = -s * 0.07 * to;
    p.hips.x = s * 0.02 * to;
    p.foot[1 - k.i].pitch = 0.30 * to * (0.5 + 0.5 * sway(3.8, u));
    p.tail.x = 0.6 * sway(3.8, u) * to;
    p.face = faces(u, &[(0.0, BLISS), (1.18, looks(PLAIN, s * 0.9, 0.5))]);
    k.pop(0.45, Bit::Heart, s * 0.45, SCALP.y);
}

/// Rubs the spot with its wing, and has to giggle: is it still as round as it was?
fn rubs_it(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let up = key(u, &[(0.0, 0.0), (0.18, 1.08), (0.24, 1.0), (1.05, 1.0), (1.25, 0.0)]);
    let rub = sway(3.6, u - 0.2) * smooth(0.2, 0.3, u) * smooth(1.05, 0.95, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.wing[i].swing = 2.05 * up + 0.20 * rub;
    p.wing[i].raise = (-0.42 + 0.10 * rub) * up;
    p.head = Vec3::new(-0.03 * up, -s * 0.12 * up, -s * (0.15 * up + 0.05 * rub));
    p.crane.x = -s * 0.03 * up;
    p.lean.z = s * 0.03 * up;
    p.face = faces(u, &[(0.0, but(looks(SHY, s, 0.1), i, Eye::HAPPY)), (1.08, JOY), (1.32, looks(PLAIN, s * 0.6, 0.0))]);
    // The cheek goes to and fro under it.
    let cheek = if i == 0 { Node::CheekL } else { Node::CheekR };
    k.c.soft.kick(cheek, Vec3::new(-s * 6.0, 9.0, 0.0) * (rub * k.c.dt));
}

// Belly.

/// It tickles: it curls up and kicks.
fn giggles(k: &mut Take) {
    let u = k.u;
    let on = smooth(0.0, 0.08, u) * smooth(1.05, 0.75, u);
    let ha = sway(9.8, u);
    let p = &mut *k.c.pose;
    p.curious = 0.2;
    p.squash = 1.0 - 0.09 * on + 0.015 * ha * on;
    p.lean = Vec3::new(-0.10 * on, 0.0, 0.05 * sway(1.6, u) * on);
    p.head = Vec3::new(0.10 * on + 0.03 * ha * on, 0.0, -0.10 * sway(1.6, u) * on);
    for w in &mut p.wing {
        w.swing = 0.95 * on;
        w.raise = (-0.20 + 0.04 * ha) * on;
    }
    // One foot, then the other.
    for (j, from) in [(k.i, 0.10), (1 - k.i, 0.42), (k.i, 0.70)] {
        let b = beat(from, from + 0.26, u);
        p.foot[j].at += Vec3::new(if j == 0 { 0.08 } else { -0.08 }, 0.09, 0.20) * b;
        p.foot[j].pitch += 0.9 * b;
    }
    p.beak = (0.38 + 0.14 * ha) * on;
    p.face = faces(u, &[(0.0, JOY), (1.0, looks(PLAIN, 0.0, 0.3))]);
    k.sound(0.02, Sound::Chuckle, 1.12, 0.8);
    k.sound(0.55, Sound::Chuckle, 1.0, 0.5);
}

/// Hic. It holds its breath. It is gone. Hic!
fn hiccups(k: &mut Take) {
    let u = k.u;
    let hold = smooth(0.38, 0.52, u) * if u < 1.12 { 1.0 } else { 0.0 };
    k.c.soft.puff = 0.75 * hold;
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.at.y = 0.05 * leap(0.10, 0.24, u) + 0.12 * leap(1.12, 1.32, u);
    p.squash = 1.0 + 0.08 * beat(0.08, 0.22, u) + 0.13 * beat(1.10, 1.30, u) - 0.03 * hold;
    p.head = Vec3::new(0.16 * beat(0.10, 0.28, u) + 0.26 * beat(1.12, 1.36, u), key(u, &[(0.5, 0.0), (0.62, 0.22), (0.78, 0.22), (0.90, -0.18), (1.12, 0.0)]), 0.0);
    let fly = beat(1.10, 1.45, u);
    for w in &mut p.wing {
        w.raise = 0.3 * beat(0.10, 0.30, u) + 1.45 * fly + 0.25 * hold;
    }
    // Afterwards a wing over the beak: it was not me.
    let hide = smooth(1.48, 1.62, u);
    p.wing[k.i].swing = 2.0 * hide;
    p.wing[k.i].raise += 0.45 * hide;
    let held = Face { blush: 1.4, ..mien::SURPRISED.face };
    p.face = faces(u, &[
        (0.0, WOW), (0.42, looks(held, 0.9, 0.2)), (0.82, looks(held, -0.9, 0.2)),
        (1.12, EFFORT), (1.42, looks(SHY, -0.8, -0.3)),
    ]);
    k.call(0.10, Sound::Peep, 0.86, 0.9);
    k.call(1.12, Sound::Peep, 0.98, 1.0);
    if k.at(1.12) {
        k.c.soft.kick(Node::Belly, Vec3::Y * 2.0);
        k.c.soft.kick(Node::Tuft, Vec3::Y * 3.0);
    }
    k.thud(1.32, 0.35);
}

/// This belly is no accident. It pats it.
fn pats_it(k: &mut Take) {
    let u = k.u;
    let on = smooth(0.0, 0.24, u) * smooth(1.70, 1.40, u);
    let p = &mut *k.c.pose;
    p.curious = 0.2;
    p.breath = 3.2 * on;
    p.lean.x = 0.15 * on;
    p.hips.z = 0.04 * on;
    p.head = Vec3::new(0.06 * on - 0.09 * (beat(0.40, 0.60, u) + beat(0.68, 0.88, u)), 0.0, k.s * 0.10 * on);
    let pat = key(u, &[(0.0, 0.0), (0.28, 1.55), (0.40, 0.90), (0.54, 1.50), (0.68, 0.90), (0.84, 1.1), (1.25, 0.95), (1.5, 0.0)]);
    p.wing[k.i].swing = pat;
    p.wing[k.i].raise = -0.25 * pat;
    p.wing[1 - k.i].raise = 0.32 * on;
    p.wing[1 - k.i].swing = -0.35 * on;
    p.face = faces(u, &[(0.0, looks(PLAIN, 0.0, -0.8)), (0.24, SMUG), (1.05, but(JOY, 1 - k.i, eyes(1.0, 1.0, 1.05, 0.0)))]);
    for (at, pitch) in [(0.40, 1.06), (0.68, 1.19)] {
        k.sound(at, Sound::DuangBelly, pitch, 0.32);
        if k.at(at) {
            k.c.soft.kick(Node::Belly, Vec3::new(0.0, 0.3, -2.4));
            k.c.soft.bounce(-0.5);
        }
    }
}

// Wings: whatever else happens, they beat twice. It faces us until that is done, or only the first beat would be seen. And none
// of them is raised much further than half way from level to straight up: there so short a wing goes behind its cheek.

/// Turned so far that this wing is on the far side, its body hides it: so long it takes until it has turned round, and only
/// then it beats. (On the near side it is seen as it is, and turns while it beats.)
fn faces_us(away: f32) -> f32 {
    smooth(0.2, 0.5, away) * (0.05 + 0.05 * away)
}

/// Both wings, the pinched one ahead. Every beat lifts it off its feet a little.
fn two_beats(p: &mut Pose, soft: &Soft, u: f32, i: usize, much: f32) {
    let k: &[(f32, f32)] = &[(0.0, 0.0), (0.085, 1.0), (0.175, -0.05), (0.26, 0.95), (0.36, 0.0)];
    p.wing[i].raise += (1.25 * much - jumps(soft, i)) * key(u, k);
    p.wing[1 - i].raise += 1.20 * much * key(u - 0.025, k);
    p.at.y += much * (0.06 * leap(0.10, 0.25, u) + 0.07 * leap(0.275, 0.45, u));
    p.squash += much * (0.05 * beat(0.09, 0.26, u) + 0.05 * beat(0.27, 0.46, u) - 0.05 * beat(0.0, 0.10, u));
}

/// Let go, the flesh of a wing jumps up by itself, the more, the further down it was drawn. So far is its tip up just now, seen
/// from the shoulder, in radians like `raise`: so much less has to be done.
fn jumps(soft: &Soft, i: usize) -> f32 {
    let (wing, side) = ([Part::WingL, Part::WingR][i], [1.0, -1.0][i]);
    let (root, tip) = (look::SHOULDER * Vec3::new(side, 1.0, 1.0), look::NODES[Node::WingL as usize + i].0);
    let (rest, now) = (tip - root, tip + soft.on(wing).give(tip) - root);
    (rest.truncate().angle_to(now.truncate()) * side).max(0.0)
}

fn flaps(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let p = &mut *k.c.pose;
    two_beats(p, k.c.soft, u, i, 1.0);
    // Then everything is put back in its place.
    let tuck = beat(0.55, 0.95, u);
    p.wing[i].raise += tuck * (0.20 + 0.16 * sway(9.0, u));
    p.wing[1 - i].raise += tuck * (0.12 + 0.12 * sway(9.0, u + 0.05));
    p.head = Vec3::new(0.10 * beat(0.05, 0.45, u), s * 0.12 * tuck, -s * 0.08 * tuck);
    p.lean.z = s * 0.05 * beat(0.0, 0.40, u);
    p.tail.x = 0.8 * sway(5.0, u) * tuck;
    p.beak = 0.22 * beat(0.02, 0.42, u);
    p.face = faces(u, &[(0.0, looks(WOW, s * 0.9, 0.0)), (0.46, but(JOY, 1 - i, eyes(0.9, 1.0, 1.04, 0.0)))]);
    k.sound(0.06, Sound::Flap, 1.0, 0.65);
    if k.at(0.45) {
        k.c.soft.bounce(-1.3);
    }
}

/// Twice, and once more - and it is up in the air. How did that happen?
fn takes_off(k: &mut Take) {
    let (u, i) = (k.u, k.i);
    let p = &mut *k.c.pose;
    two_beats(p, k.c.soft, u, i, 1.0);
    p.curious = 0.0;
    // Up, a moment of glory, a look down.
    let drop = part(1.00, 1.15, u);
    let high = key(u, &[(0.28, 0.0), (0.58, 0.30), (0.80, 0.33), (1.00, 0.31)]);
    p.at.y += high * (1.0 - drop * drop) + 0.012 * sway(6.0, u) * beat(0.5, 1.0, u);
    let fly = smooth(0.36, 0.48, u) * smooth(1.02, 0.98, u);
    // At first with ease, then as fast as it can.
    let hz = lerp(5.5, 11.0, smooth(0.80, 0.90, u));
    for (j, w) in p.wing.iter_mut().enumerate() {
        w.raise += (1.00 + 0.50 * sway(hz, u + 0.02 * j as f32)) * fly + 1.45 * smooth(0.98, 1.04, u) * smooth(1.45, 1.20, u);
    }
    for (j, f) in p.foot.iter_mut().enumerate() {
        f.at += Vec3::new(0.0, -0.04, 0.03 * sway(3.0, u + j as f32 * 0.16)) * fly;
        f.pitch += (-0.35 + 0.30 * sway(3.0, u + j as f32 * 0.16)) * fly;
    }
    p.squash += 0.10 * drop * smooth(1.17, 1.15, u) - 0.06 * beat(1.55, 1.8, u);
    p.head = Vec3::new(key(u, &[(0.40, 0.0), (0.55, 0.16), (0.72, 0.16), (0.84, -0.26), (1.05, 0.05), (1.3, 0.0)]), 0.0, k.s * 0.10 * smooth(1.35, 1.5, u));
    p.beak = 0.5 * beat(0.45, 0.80, u) + 0.35 * smooth(0.84, 0.90, u) * smooth(1.18, 1.10, u);
    p.face = faces(u, &[
        (0.0, WOW), (0.42, looks(GLAD, 0.0, 0.8)), (0.80, looks(WOW, 0.0, -1.0)),
        (1.00, looks(mien::STARTLED.face, 0.0, -0.6)), (1.15, EFFORT), (1.42, looks(SHY, k.s * 0.8, 0.0)),
    ]);
    k.sound(0.06, Sound::Flap, 1.0, 0.65);
    k.sound(0.44, Sound::Flap, 1.10, 0.6);
    k.sound(0.80, Sound::Flap, 1.35, 0.6);
    k.thud(1.15, 1.0);
    k.pop(1.15, Bit::Puff, -0.4, 0.08);
    k.pop(1.15, Bit::Puff, 0.4, 0.08);
}

/// Twice, and there is so much swing in it that it goes half round. Where is everybody?
fn spins(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let p = &mut *k.c.pose;
    two_beats(p, k.c.soft, u, i, 1.0);
    p.curious = 0.0;
    p.yaw += s * PI * key(u, &[(0.36, 0.0), (0.45, -0.05), (0.74, 1.06), (0.83, 1.0), (1.43, 0.96), (1.69, 2.04), (1.79, 2.0)]);
    // Out to the sides with them, but not while it shows its side: there one would point at us.
    for w in &mut p.wing {
        w.raise += 0.45 * beat(0.42, 0.86, u) + 0.9 * beat(1.55, 1.85, u);
    }
    p.at.y += 0.08 * leap(0.46, 0.74, u) + 0.12 * leap(1.45, 1.67, u);
    p.squash -= 0.04 * beat(0.37, 0.50, u) + 0.07 * beat(1.31, 1.47, u);
    p.head = Vec3::new(0.0, key(u, &[(0.81, 0.0), (0.93, 0.55), (1.09, 0.55), (1.23, -0.45), (1.39, 0.0)]), 0.0);
    p.tail = Vec2::new(0.7 * sway(4.5, u) * smooth(0.74, 0.89, u) * smooth(1.49, 1.39, u), 0.25 * beat(0.74, 1.44, u));
    p.beak = 0.30 * beat(1.67, 2.04, u);
    p.face = faces(u, &[(0.0, WOW), (0.79, looks(WOW, s, 0.0)), (1.59, JOY)]);
    k.sound(0.07, Sound::Flap, 1.06, 0.65);
    k.thud(1.67, 0.35);
}

/// Now that it is up there anyway: hello!
fn waves(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let up = smooth(0.34, 0.50, u) * smooth(1.50, 1.28, u);
    let p = &mut *k.c.pose;
    two_beats(p, k.c.soft, u, i, 1.0);
    p.wing[i].raise += (UP + 0.40 * sway(3.3, u - 0.45)) * up;
    p.wing[1 - i].raise += 0.18 * up;
    p.head = Vec3::new(0.08 * up, 0.0, s * 0.14 * up);
    p.lean.z = s * 0.05 * up;
    p.hips.x = -s * 0.02 * up;
    p.beak = 0.30 * beat(0.45, 0.80, u);
    p.face = faces(u, &[(0.0, looks(WOW, s * 0.9, 0.0)), (0.40, GLAD), (0.88, but(JOY, 1 - i, eyes(1.0, 1.0, 1.04, 0.0))), (1.25, JOY)]);
    k.sound(0.06, Sound::Flap, 1.0, 0.65);
}

// Beak: it always quacks.

/// Puts its whole body into a quack: a short breath in, then out with it.
fn push(p: &mut Pose, u: f32, at: f32, much: f32) {
    let (breath, out) = (beat(at - 0.09, at + 0.01, u), key(u, &[(at - 0.01, 0.0), (at + 0.05, 1.0), (at + 0.12, 0.8), (at + 0.30, 0.0)]));
    p.head.x += much * (0.10 * out - 0.12 * breath);
    p.crane += Vec3::new(0.0, 0.04, 0.06) * (much * out) - Vec3::new(0.0, 0.03, 0.02) * (much * breath);
    p.lean.x -= 0.07 * much * out;
    p.squash += much * (0.07 * out - 0.05 * breath);
    for w in &mut p.wing {
        w.raise += much * (0.70 * out - 0.05 * breath);
        w.swing -= 0.3 * much * out;
    }
    p.tail.y += 0.4 * much * out;
}

/// So long it takes until all that has come out.
const BURST: f32 = 0.34;
/// Steam comes out on both sides, but not in front of its beak: there it would look like foam.
const STEAM: [(f32, f32); 2] = [(0.03, -0.70), (0.06, 0.70)];

/// Let go of, its beak flies open, and out comes all that had piled up behind it. The whole head rattles with it.
fn rattles(p: &mut Pose, t: f32) -> Face {
    push(p, t, 0.0, 1.5);
    p.head.y += 0.07 * sway(12.0, t) * smooth(0.03, 0.08, t) * smooth(BURST, 0.16, t);
    faces(t, &[(0.0, EFFORT), (0.25, WOW)])
}
fn bursts_out(k: &mut Take, lead: f32) {
    let t = k.u + lead;
    k.c.pose.face = rattles(k.c.pose, t);
    k.call(0.01 - lead, Sound::Burst, 1.0, 0.8);
    for (at, x) in STEAM {
        k.pop(at - lead, Bit::Puff, x, look::JAW.y + 0.10);
    }
}

/// Ga-ga!
fn quacks(k: &mut Take) {
    let u = k.u;
    let p = &mut *k.c.pose;
    push(p, u, 0.02, 0.8);
    push(p, u, 0.28, 1.1);
    p.head.y = k.s * 0.08 * beat(0.60, 0.95, u);
    p.tail.x = 0.8 * sway(5.0, u) * beat(0.6, 1.0, u);
    p.face = faces(u, &[(0.0, WOW), (0.28, mien::TICKLED.face), (0.60, SMUG)]);
    k.call(0.02, Sound::Ga, 1.0, 0.85);
    k.call(0.28, Sound::Quack, 1.0, 0.65);
}

/// It has been pressed flat: nothing but a peep comes out. It clears its throat, and tries again.
fn finds_its_voice(k: &mut Take) {
    let u = k.u;
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.head = Vec3::new(-0.10 * beat(0.34, 0.78, u), 0.0, k.s * 0.17 * smooth(0.36, 0.48, u) * smooth(0.84, 0.72, u));
    // It quacks, and in the middle of the second one its voice cracks. A cough, a deep breath.
    push(p, u, 0.02, 0.8);
    push(p, u, 0.30, 0.4);
    push(p, u, 0.82, 0.35);
    let deep = smooth(1.02, 1.24, u) * smooth(1.32, 1.28, u);
    p.breath = 1.6 * deep;
    p.head.x += 0.12 * deep;
    p.lean.x += 0.05 * deep;
    push(p, u, 1.30, 1.35);
    p.face = faces(u, &[
        (0.0, WOW), (0.34, looks(mien::SQUINT.face, 0.0, -0.6)), (0.78, EFFORT),
        (0.98, Face { tongue: 0.0, ..mien::KEEN.face }), (1.30, EFFORT), (1.62, SMUG),
    ]);
    k.call(0.02, Sound::Ga, 1.0, 1.0);
    k.call(0.30, Sound::Peep, 1.0, 0.7);
    k.call(0.82, Sound::Ga, 0.80, 0.5);
    k.call(1.30, Sound::Quack, 0.98, 1.0);
}

/// One for the far shore. It listens: somebody answers.
fn hears_an_echo(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    let deep = smooth(0.12, 0.38, u) * smooth(0.46, 0.42, u);
    p.breath = 1.6 * deep;
    p.lean.x = 0.07 * deep;
    p.head.x = 0.14 * deep;
    push(p, u, 0.02, 0.5);
    push(p, u, 0.44, 1.5);
    // A wing to its ear. That lies behind its cheek: it turns this side of its head to us, and leans it into the wing, for a
    // wing is short.
    let ear = smooth(0.80, 0.98, u) * smooth(2.02, 1.85, u);
    p.wing[i].raise += 1.75 * ear;
    p.wing[i].swing += 0.55 * ear;
    p.wing[i].twist -= 0.30 * ear;
    p.head += Vec3::new(0.02, -s * 0.18, -s * 0.30) * ear;
    p.crane += Vec3::new(s * 0.05, -0.04, 0.0) * ear;
    p.head.x -= 0.12 * (beat(1.98, 2.14, u) + beat(2.18, 2.34, u));
    p.lean.z -= s * 0.05 * ear;
    let far = if s > 0.0 { mien::CURIOUS } else { mien::CURIOUS.flip() }.face;
    p.face = faces(u, &[(0.0, WOW), (0.40, EFFORT), (0.76, far), (1.24, looks(GLAD, s, 0.4)), (1.94, JOY)]);
    k.call(0.02, Sound::Ga, 1.0, 0.9);
    k.call(0.44, Sound::Quack, 0.90, 1.0);
    for (at, gain) in [(1.18, 0.20), (1.52, 0.09)] {
        if k.at(at) {
            k.c.cues.push(Cue { pan: s * 0.8, ..Cue::new(Sound::Quack, 0.94, gain) });
        }
    }
}

/// Pressed again and again: now it goes by itself.
fn cannot_stop(k: &mut Take) {
    let u = k.u;
    const AT: [f32; 6] = [0.02, 0.17, 0.31, 0.44, 0.56, 0.67];
    let p = &mut *k.c.pose;
    for (n, at) in AT.into_iter().enumerate() {
        push(p, u, at, 0.45 + 0.05 * n as f32);
        p.at.y += 0.035 * leap(at, at + 0.11, u);
        p.head.y += if n % 2 == 0 { 0.10 } else { -0.10 } * beat(at, at + 0.15, u);
    }
    push(p, u, 0.84, 1.4);
    // Out of breath.
    let pant = smooth(1.10, 1.22, u) * smooth(1.70, 1.55, u);
    p.breath = pant * (0.8 + 0.8 * sway(4.0, u));
    p.squash -= 0.05 * pant;
    p.head.x -= 0.08 * pant;
    p.beak = pant * (0.24 + 0.10 * sway(4.0, u));
    p.face = faces(u, &[(0.0, WOW), (0.31, mien::TICKLED.face), (1.12, but(looks(SHY, 0.0, -0.2), k.i, eyes(0.45, 0.9, 1.0, 0.1)))]);
    // (Higher and higher, but no higher than it ever quacks: then it would shriek.)
    for (n, at) in AT.into_iter().enumerate() {
        k.call(at, Sound::Ga, 0.80 + 0.076 * n as f32, 0.9);
    }
    k.call(0.84, Sound::Quack, 1.06, 1.0);
}

// Feet.

/// Slap, slap.
fn slaps(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    let up = key(u, &[(0.0, 0.0), (0.12, 1.0), (0.20, 0.0), (0.33, 1.0), (0.42, 0.0)]);
    p.foot[i].at = Vec3::new(s * 0.05, 0.03 * up, 0.10 * smooth(0.0, 0.1, u) * smooth(1.1, 0.9, u));
    p.foot[i].pitch = 1.0 * up;
    p.foot[i].yaw = 0.25 * smooth(0.0, 0.1, u) * smooth(1.1, 0.9, u);
    p.lean.z = s * 0.06 * up;
    p.head = Vec3::new(-0.14 * smooth(0.0, 0.12, u) * smooth(0.75, 0.55, u), s * 0.12 * smooth(0.6, 0.4, u), -s * 0.10 * up);
    p.wing[1 - i].raise = 0.5 * up;
    p.wing[i].raise = 0.2 * up;
    p.beak = 0.30 * up;
    p.face = faces(u, &[(0.0, looks(PLAIN, s * 0.6, -1.0)), (0.56, JOY)]);
    for (at, pitch) in [(0.20, 1.0), (0.42, 1.08)] {
        k.sound(at, Sound::Step, pitch, 1.0);
        if k.at(at) {
            k.c.soft.bounce(-0.8);
            k.c.soft.kick(if i == 0 { Node::FootL } else { Node::FootR }, Vec3::new(0.0, 1.0, 0.0));
        }
    }
}

/// Pulls it up and stands on the other, like a heron. More or less.
fn stands_on_one(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let up = key(u, &[(0.0, 0.0), (0.20, 1.1), (0.30, 1.0), (1.28, 1.0), (1.38, 0.0)]);
    // It wobbles more and more.
    let w = sway(2.3, u - 0.25) * smooth(0.25, 1.25, u) * smooth(1.45, 1.30, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.foot[i].at = Vec3::new(s * 0.02, 0.17, 0.24) * up;
    p.foot[i].pitch = 0.55 * up;
    p.hips.x = -s * 0.10 * up;
    p.roll = 0.10 * w;
    p.lean.z = 0.15 * w;
    p.head = Vec3::new(-0.05 * up, 0.0, -0.22 * w);
    p.wing[0].raise = (0.95 + 0.50 * w) * up;
    p.wing[1].raise = (0.95 - 0.50 * w) * up;
    p.at.y = 0.07 * leap(1.28, 1.42, u);
    p.beak = 0.25 * smooth(0.95, 1.05, u) * smooth(1.45, 1.35, u);
    let still = looks(mien::KEEN.face, 0.0, -0.4);
    p.face = faces(u, &[(0.0, looks(WOW, s * 0.4, -0.9)), (0.28, still), (0.92, looks(WOW, 0.0, -0.8)), (1.42, SMUG)]);
    k.sound(1.42, Sound::Step, 0.95, 1.0);
    if k.at(1.42) {
        k.c.soft.bounce(-1.6);
    }
}

/// Once tickled, both want to dance.
fn dances(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    const BEAT: f32 = 0.29;
    let p = &mut *k.c.pose;
    let on = smooth(1.45, 1.20, u);
    for n in 0..4 {
        let from = n as f32 * BEAT;
        let (j, side) = if n % 2 == 0 { (k.i, s) } else { (1 - k.i, -s) };
        let b = beat(from, from + BEAT * 0.92, u);
        p.foot[j].at += Vec3::new(side * 0.10, 0.10, 0.14) * b;
        p.foot[j].pitch += 0.75 * b;
        p.foot[j].yaw += 0.35 * b;
        p.hips.x -= side * 0.06 * b;
        p.lean.z += side * 0.10 * b;
        p.head.z -= side * 0.20 * b;
        p.wing[j].raise += 1.15 * b;
        p.wing[1 - j].raise += 0.35 * b;
        p.at.y += 0.03 * leap(from, from + BEAT * 0.92, u);
        p.beak += 0.30 * b;
    }
    p.head.x = 0.06 * on;
    p.tail.x = 0.8 * sway(1.0 / BEAT, u) * on;
    p.face = faces(u, &[(0.0, looks(WOW, s * 0.5, -0.9)), (0.14, JOY), (1.22, looks(PLAIN, 0.0, 0.2))]);
    for n in 1..=4 {
        let at = n as f32 * BEAT - 0.02;
        k.sound(at, Sound::Step, 1.0 + 0.06 * (n % 2) as f32, 0.8);
        if k.at(at) {
            k.c.soft.bounce(-1.1);
        }
    }
}

/// Look at that. Five webs' worth of foot.
fn admires_it(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let out = key(u, &[(0.0, 0.0), (0.18, 1.12), (0.28, 1.0), (1.12, 1.0), (1.28, 0.0)]);
    let turn = sway(2.0, u - 0.30) * smooth(0.28, 0.36, u) * smooth(1.10, 1.0, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.foot[i].at = Vec3::new(s * 0.10, 0.12, 0.26) * out;
    p.foot[i].pitch = 1.05 * out;
    p.foot[i].yaw = (0.15 + 0.45 * turn) * out;
    p.hips = Vec3::new(-s * 0.07, 0.0, -0.03) * out;
    p.lean.x = 0.05 * out;
    p.head = Vec3::new(-0.16, s * 0.16, -s * (0.10 + 0.12 * turn)) * out;
    p.wing[i].raise = 0.35 * out;
    p.wing[1 - i].raise = 0.75 * out;
    p.beak = 0.12 * out;
    p.face = faces(u, &[(0.0, looks(WOW, s * 0.6, -1.0)), (0.34, looks(Face { blush: 1.4, ..PLAIN }, s * 0.6, -1.0)), (1.22, JOY)]);
    k.sound(1.26, Sound::Step, 1.0, 0.9);
    if k.at(1.26) {
        k.c.soft.bounce(-0.9);
    }
}

// Head.

/// Pressed down, it comes up again, and further.
fn pops_up(k: &mut Take) {
    let u = k.u;
    let p = &mut *k.c.pose;
    let hop = leap(0.14, 0.42, u);
    p.at.y = 0.17 * hop;
    p.squash = 1.0 - 0.13 * beat(0.0, 0.17, u) + 0.09 * beat(0.13, 0.38, u);
    for w in &mut p.wing {
        w.raise = 1.35 * beat(0.10, 0.48, u) + 0.25 * beat(0.55, 1.0, u);
    }
    for f in &mut p.foot {
        f.pitch = -0.45 * hop;
    }
    let wag = beat(0.55, 1.05, u);
    p.head = Vec3::new(0.10 * hop - 0.05 * wag, 0.12 * sway(3.0, u - 0.55) * wag, 0.14 * sway(3.0, u - 0.50) * wag);
    p.beak = 0.35 * beat(0.14, 0.44, u);
    p.face = faces(u, &[(0.0, EFFORT), (0.15, looks(WOW, 0.0, 0.8)), (0.45, JOY)]);
    k.thud(0.42, 0.45);
    if k.at(0.15) {
        k.c.soft.kick(Node::Tuft, Vec3::Y * 2.5);
    }
}

/// Everything goes round.
fn sees_stars(k: &mut Take) {
    let u = k.u;
    let on = smooth(0.0, 0.15, u) * smooth(1.28, 0.95, u);
    let (a, b) = ((u * TAU * 1.5).sin_cos(), sway(6.5, u) * smooth(1.18, 1.26, u) * smooth(1.62, 1.48, u));
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.head = Vec3::new(0.12 * a.1 * on, 0.08 * a.0 * on + 0.26 * b, 0.22 * a.0 * on);
    p.lean = Vec3::new(-0.03 * a.1 * on, 0.0, -0.08 * a.0 * on);
    p.hips.x = 0.04 * a.0 * on;
    for (j, w) in p.wing.iter_mut().enumerate() {
        w.raise = (0.45 + if j == 0 { 0.35 } else { -0.35 } * a.0) * on;
    }
    p.beak = 0.16 * on;
    p.face = faces(u, &[(0.0, mien::dizzy(u).face), (1.18, EFFORT), (1.52, looks(PLAIN, 0.0, 0.3))]);
    for (at, x) in [(0.10, -0.35), (0.32, 0.35), (0.60, 0.0)] {
        k.pop(at, Bit::Star, x, SCALP.y + 0.10);
    }
}

/// Nobody home. A look to the left, a look to the right: all clear.
fn hides_like_a_turtle(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let down = key(u, &[(0.0, 0.0), (0.12, 1.08), (0.22, 1.0), (1.16, 1.0), (1.22, 1.12), (1.32, -0.35), (1.50, 0.08), (1.62, 0.0)]);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.crane.y = -0.18 * down;
    p.squash = 1.0 - 0.10 * down;
    p.head = Vec3::new(-0.06 * down, key(u, &[(0.42, 0.0), (0.52, s * 0.30), (0.74, s * 0.30), (0.86, -s * 0.30), (1.08, -s * 0.30), (1.16, 0.0)]), 0.0);
    for w in &mut p.wing {
        w.raise = -0.08 * down.max(0.0) + 1.2 * beat(1.22, 1.55, u);
        w.swing = 0.55 * down.max(0.0);
    }
    let peek = |x: f32, i: usize| but(looks(WOW, x, 0.1), i, Eye::SQUEEZE);
    p.face = faces(u, &[(0.0, EFFORT), (0.40, peek(s, 1 - k.i)), (0.78, peek(-s, k.i)), (1.22, WOW), (1.45, JOY)]);
    k.sound(1.24, Sound::Pop, 1.0, 0.5);
    if k.at(1.24) {
        k.c.soft.bounce(1.6);
        k.c.soft.kick(Node::Tuft, Vec3::Y * 3.0);
    }
}

// The three hairs on its head.

/// Boing, boing, boing. Fascinating.
fn watches_it_swing(k: &mut Take) {
    let u = k.u;
    let (w, on) = (sway(2.8, u) * (-u * 1.3).exp(), smooth(1.6, 1.3, u));
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.head = Vec3::new(0.13 * on, 0.24 * w, -0.20 * w);
    p.lean = Vec3::new(0.0, 0.05 * w, 0.05 * w);
    p.crane.y = 0.02 * on;
    p.wing[0].raise = 0.12 * on;
    p.wing[1].raise = 0.12 * on;
    p.beak = 0.18 * on;
    let up = |x: f32| looks(GLAD, x, 1.0);
    p.face = faces(u, &[(0.0, up(0.9 * w.signum() * w.abs().min(0.3) / 0.3)), (1.22, JOY)]);
    if k.at(0.0) {
        k.c.soft.kick(Node::Tuft, Vec3::new(3.2, 1.0, 0.0));
    }
}

/// Hands off its hairs! It would hold them, if its wings were longer.
fn cannot_reach(k: &mut Take) {
    let u = k.u;
    let up = smooth(0.0, 0.16, u) * smooth(1.10, 0.98, u);
    let t = sway(2.6, u - 0.1);
    let shrug = smooth(1.30, 1.42, u) * smooth(1.95, 1.75, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    // First with the one, then with the other.
    p.wing[0].raise = (1.20 + 0.35 * t) * up + 1.05 * shrug;
    p.wing[1].raise = (1.20 - 0.35 * t) * up + 1.05 * shrug;
    for w in &mut p.wing {
        w.twist = 0.8 * shrug;
        w.swing = 0.45 * up;
    }
    p.squash = 1.0 + 0.06 * up - 0.05 * beat(1.0, 1.25, u);
    p.at.y = 0.03 * up;
    for f in &mut p.foot {
        f.pitch = -0.35 * up;
    }
    p.head = Vec3::new(0.10 * up - 0.12 * beat(1.02, 1.34, u), 0.0, 0.12 * t * up + 0.15 * shrug * k.s);
    p.beak = 0.16 * up;
    p.face = faces(u, &[
        (0.0, looks(WOW, 0.0, 1.0)), (0.55, but(EFFORT, k.i, eyes(1.0, 0.8, 1.0, 0.1))),
        (1.02, mien::SPEECHLESS.face), (1.32, looks(SMUG, 0.0, 0.0)),
    ]);
}

/// An idea! It raises a wing, takes a breath - what was it again?
fn has_an_idea(k: &mut Take) {
    let (u, s, i) = (k.u, k.s, k.i);
    let there = smooth(0.0, 0.10, u) * smooth(1.35, 1.0, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.crane.y = 0.05 * there;
    p.squash = 1.0 + 0.05 * beat(0.0, 0.35, u) - 0.03 * smooth(1.2, 1.4, u) * smooth(2.3, 2.0, u);
    let point = key(u, &[(0.02, 0.0), (0.16, 1.08), (0.24, 1.0), (0.85, 1.0), (1.45, 0.0)]);
    p.wing[i].raise = 1.35 * point + 0.15 * beat(0.45, 0.62, u);
    p.wing[i].swing = 0.45 * point;
    let lost = smooth(1.05, 1.30, u) * smooth(2.25, 2.05, u);
    p.head = Vec3::new(0.10 * there, 0.0, s * 0.20 * lost);
    p.beak = 0.34 * smooth(0.42, 0.50, u) * smooth(1.40, 0.80, u);
    let blank = mien::CURIOUS.face;
    p.face = faces(u, &[
        (0.0, looks(GLAD, 0.0, 0.6)), (0.80, looks(PLAIN, 0.3, 0.6)),
        (1.02, looks(blank, -s * 0.8, 0.7)), (1.48, looks(blank, s * 0.8, 0.7)), (1.92, but(JOY, i, eyes(0.6, 0.9, 1.0, 0.0))),
    ]);
    k.sound(0.03, Sound::Ding, 1.0, 0.5);
    k.pop(0.05, Bit::Star, 0.0, SCALP.y + 0.30);
    if k.at(0.0) {
        k.c.soft.kick(Node::Tuft, Vec3::Y * 4.0);
        k.c.soft.bounce(0.7);
    }
}

// Behind.

/// Three wags, and a look over its shoulder.
fn looks_round(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let away = smooth(0.0, 0.20, u) * smooth(1.40, 1.15, u);
    let wag = sway(4.4, u) * smooth(0.05, 0.15, u) * smooth(1.05, 0.80, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.yaw = lerp(k.yaw * smooth(1.5, 1.2, u), if k.yaw < 0.0 { -1.9 } else { 1.9 }, away);
    p.head = Vec3::new(0.05 * away, -p.yaw.signum() * 1.05 * smooth(0.12, 0.34, u) * away, 0.10 * s * away);
    p.tail = Vec2::new(0.55 * wag, 0.35 * away);
    p.hips.x = 0.03 * wag;
    p.beak = 0.18 * beat(0.25, 0.75, u);
    let side = -p.yaw.signum();
    p.face = faces(u, &[(0.0, WOW), (0.34, looks(SHY, side, 0.1)), (0.90, looks(but(SHY, 0, Eye::HAPPY), side, 0.1)), (1.20, JOY)]);
}

/// Up it goes, comes down half a step further on, and keeps its wings behind its back.
fn moves_over(k: &mut Take) {
    let u = k.u;
    let away = if k.yaw < 0.0 { 1.0 } else { -1.0 };
    if (0.04..0.30).contains(&u) {
        // Away from the hand, that is, the way it is facing least.
        k.c.walk.x += away * 0.30 * k.c.dt / 0.26;
        k.c.home.x += away * 0.30 * k.c.dt / 0.26 * k.c.unit;
    }
    let guard = smooth(0.34, 0.48, u) * smooth(1.42, 1.20, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.at.y = 0.13 * leap(0.04, 0.30, u);
    p.squash = 1.0 + 0.10 * beat(0.02, 0.26, u) - 0.03 * guard;
    p.hips.z = 0.05 * guard;
    p.lean = Vec3::new(0.05 * guard, 0.0, -away * 0.12 * beat(0.02, 0.32, u));
    p.head = Vec3::new(-0.04 * guard, -away * 0.30 * smooth(0.30, 0.45, u) * smooth(1.35, 1.15, u), away * 0.08 * guard);
    for w in &mut p.wing {
        w.raise = 1.5 * beat(0.02, 0.36, u) + 0.30 * guard;
        w.swing = -0.95 * guard;
    }
    p.tail.y = 0.5 * beat(0.0, 0.5, u);
    p.beak = 0.45 * beat(0.0, 0.32, u);
    p.face = faces(u, &[(0.0, WOW), (0.40, looks(CROSS, -away, 0.1)), (1.02, looks(SHY, -away * 0.6, 0.0))]);
    k.thud(0.30, 0.30);
}

/// Turns it to us, and shows how it is done.
fn wiggles(k: &mut Take) {
    let u = k.u;
    let turn = smooth(0.0, 0.26, u) * smooth(1.88, 1.56, u);
    let on = smooth(0.24, 0.34, u) * smooth(1.18, 1.04, u);
    let w = sway(3.4, u - 0.28) * on;
    let side = if k.yaw < 0.0 { -1.0 } else { 1.0 };
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.yaw = lerp(k.yaw * smooth(1.8, 1.5, u), side * 2.55, turn);
    p.hips = Vec3::new(0.075 * w, 0.0, -0.03 * on);
    p.lean = Vec3::new(-0.07 * on, 0.0, 0.15 * w);
    p.tail = Vec2::new(0.35 * w, 0.45 * on);
    p.squash = 1.0 - 0.05 * on + 0.03 * (w * w);
    for (j, wing) in p.wing.iter_mut().enumerate() {
        wing.raise = 0.6 * on + if j == 0 { 0.25 } else { -0.25 } * w;
    }
    // Over its shoulder: well?
    let back = smooth(1.05, 1.20, u) * smooth(1.80, 1.60, u);
    p.head = Vec3::new(0.05 * back, -side * 1.05 * back, -0.10 * w);
    p.face = faces(u, &[(0.0, WOW), (1.0, looks(SMUG, -side, 0.0)), (1.32, looks(but(SMUG, (side > 0.0) as usize, Eye::HAPPY), -side, 0.0)), (1.62, JOY)]);
}

/// There! No, further left. Its foot thumps by itself.
fn itches(k: &mut Take) {
    let (u, i) = (k.u, k.i);
    let on = smooth(0.0, 0.18, u) * smooth(1.45, 1.20, u);
    let (w, thump) = (sway(2.3, u) * on, (0.5 + 0.5 * sway(8.0, u)) * smooth(0.15, 0.3, u) * smooth(1.32, 1.22, u));
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.lean = Vec3::new(0.05 * on, 0.10 * w, 0.09 * w);
    p.head = Vec3::new(0.16 * on, 0.0, -0.16 * w);
    p.squash = 1.0 - 0.03 * on;
    p.foot[i].at = Vec3::new(0.0, 0.03 * thump, 0.08 * on);
    p.foot[i].pitch = 0.75 * thump;
    p.wing[0].raise = (0.35 + 0.25 * w) * on;
    p.wing[1].raise = (0.35 - 0.25 * w) * on;
    p.beak = 0.22 * on;
    p.tail.x = 0.6 * w;
    p.face = faces(u, &[(0.0, WOW), (0.16, but(BLISS, i, eyes(-0.05, 0.85, 1.0, 0.1))), (1.36, looks(SHY, 0.0, 0.2))]);
    for n in 0..4 {
        k.sound(0.33 + 0.25 * n as f32, Sound::Step, 1.15, 0.35);
    }
}

/// Nobody on the left. Nobody on the right. Only you.
fn who_was_that(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    let turn = key(u, &[(0.0, 0.0), (0.16, s), (0.42, s), (0.64, -s), (0.92, -s), (1.12, 0.0)]);
    p.yaw = k.yaw * smooth(0.3, 0.1, u) + 0.75 * turn;
    p.head = Vec3::new(0.02 - 0.05 * smooth(1.15, 1.25, u) * smooth(1.8, 1.65, u), 0.60 * turn, 0.05 * turn);
    p.at.y = 0.05 * leap(0.0, 0.14, u) + 0.05 * leap(0.44, 0.60, u);
    p.squash = 1.0 + 0.04 * beat(0.0, 0.2, u);
    for w in &mut p.wing {
        w.raise = 0.55 * beat(0.0, 0.6, u) + 0.35 * beat(0.42, 1.0, u);
    }
    p.tail.y = 0.4 * smooth(1.1, 0.9, u);
    // One eye narrower than the other: it was you.
    let sly = but(Face { smile: 0.3, ..looks(SMUG, 0.0, 0.1) }, k.i, eyes(0.66, 0.95, 1.05, 0.0));
    p.face = faces(u, &[(0.0, looks(WOW, s, 0.0)), (0.50, looks(WOW, -s, 0.0)), (1.08, sly), (1.62, SMUG)]);
}

/// Shakes out its plumage. One is left over; it sees it off.
fn ruffles(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let on = smooth(0.0, 0.12, u) * smooth(0.72, 0.55, u);
    let w = sway(7.0, u) * on;
    let after = smooth(0.80, 0.95, u) * smooth(1.85, 1.65, u);
    let down = part(0.85, 1.60, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    p.breath = 1.8 * on;
    p.yaw = k.yaw * smooth(0.3, 0.1, u) + 0.16 * w;
    p.lean = Vec3::new(0.0, 0.10 * w, 0.05 * w);
    p.squash = 1.0 - 0.06 * on;
    p.wing[0].raise = (0.75 + 0.30 * w) * on;
    p.wing[1].raise = (0.75 - 0.30 * w) * on;
    p.tail.x = 0.6 * w;
    p.head = Vec3::new(lerp(0.10, -0.16, down) * after, s * 0.26 * after, s * 0.05 * sway(1.2, u) * after - 0.08 * w);
    p.face = faces(u, &[(0.0, EFFORT), (0.74, looks(PLAIN, s, lerp(0.9, -1.0, down))), (1.62, JOY)]);
    k.sound(0.02, Sound::Shake, 1.0, 0.6);
    k.pop(0.45, Bit::Feather, s * 0.55, SCALP.y - 0.50);
}

// After it was rubbed for a while.

/// It has quite forgotten where it is.
fn comes_to(k: &mut Take) {
    let u = k.u;
    let on = smooth(1.35, 1.05, u);
    let wake = beat(1.18, 1.45, u);
    let p = &mut *k.c.pose;
    p.curious = 0.2;
    p.squash = 1.0 - 0.07 * on + 0.06 * wake;
    p.lean.z = 0.06 * sway(0.9, u) * on;
    p.head = Vec3::new(-0.08 * on + 0.08 * wake, 0.0, -0.16 * sway(0.9, u - 0.12) * on);
    for w in &mut p.wing {
        w.raise = 0.10 * on + 0.5 * wake;
    }
    p.beak = 0.10 * on;
    p.face = faces(u, &[(0.0, BLISS), (1.16, looks(WOW, 0.0, 0.0)), (1.50, SHY)]);
    k.sound(0.25, Sound::Sigh, 1.1, 0.35);
    k.pop(0.5, Bit::Heart, k.s * 0.4, SCALP.y);
}

/// Both wings before its hot cheeks.
fn blushes(k: &mut Take) {
    let u = k.u;
    let up = key(u, &[(0.0, 0.0), (0.20, 1.1), (0.30, 1.0), (1.30, 1.0), (1.55, 0.0)]);
    let turn = sway(1.8, u) * smooth(0.2, 0.35, u) * smooth(1.35, 1.15, u);
    let p = &mut *k.c.pose;
    p.curious = 0.0;
    for w in &mut p.wing {
        w.swing = 2.05 * up;
        w.raise = 0.22 * up;
    }
    p.head = Vec3::new(-0.10 * up, 0.12 * turn, 0.10 * turn);
    p.lean = Vec3::new(-0.02 * up, 0.14 * turn, 0.0);
    p.squash = 1.0 - 0.04 * up;
    p.foot[k.i].yaw = -0.25 * up;
    p.foot[1 - k.i].yaw = -0.25 * up;
    p.tail.x = 0.5 * sway(3.6, u) * up;
    let hot = Face { blush: 1.9, ..BLISS };
    p.face = faces(u, &[(0.0, hot), (0.95, looks(but(Face { blush: 1.9, ..SHY }, k.i, Eye::ASLEEP), k.s * 0.5, 0.4)), (1.30, JOY)]);
    k.pop(0.35, Bit::Heart, -0.5, SCALP.y - 0.10);
    k.pop(0.70, Bit::Heart, 0.5, SCALP.y - 0.05);
}

// When it is sad.

/// Then its wings beat slower, as much as their sound does, and only so far.
const SLOW: f32 = 0.86;
const WEAK: f32 = 0.60;

/// What people know this part for comes even now, only softly.
fn always(k: &mut Take, r: Region) {
    let t = k.c.t;
    match r {
        Region::WingL | Region::WingR => {
            let (u, i) = (k.u, k.i);
            two_beats(k.c.pose, k.c.soft, u * SLOW, i, WEAK);
            k.sound(0.07, Sound::Flap, SLOW, 0.45);
        }
        Region::Beak => {
            push(k.c.pose, t, 0.02, 0.45);
            k.call(0.02, Sound::Ga, 0.90, 0.8);
        }
        Region::FootL | Region::FootR => {
            k.c.pose.foot[k.i].pitch = 0.5 * beat(0.0, 0.34, t);
            k.sound(0.33, Sound::Step, 0.9, 0.5);
        }
        _ => {}
    }
}

/// How it looks when it is a little glad in spite of itself.
fn better(x: f32, y: f32) -> Face {
    mien::LOW.mix(&mien::SMILE, 0.6).looking(x, y).face
}

/// Slowly it looks up. Oh. It is you.
fn looks_up(k: &mut Take) {
    let u = k.u;
    let up = smooth(0.35, 0.95, u) * smooth(1.90, 1.65, u);
    let p = &mut *k.c.pose;
    p.curious = 0.5 * up;
    p.head.x += -0.10 * smooth(0.0, 0.2, u) * smooth(0.9, 0.4, u) + 0.12 * up;
    p.head.z += k.s * 0.10 * up;
    p.tail.x = 0.35 * sway(3.0, u) * smooth(1.0, 1.2, u) * smooth(1.8, 1.6, u);
    let oh = mien::LOW.mix(&mien::SURPRISED, 0.5).looking(0.0, 0.5).face;
    p.face = faces(u, &[(0.0, looks(mien::SAD.face, 0.0, -0.8)), (0.50, oh), (1.05, better(0.0, 0.4))]);
}

/// Everything goes out with one long breath; it stands easier then.
fn sighs(k: &mut Take) {
    let u = k.u;
    let (full, empty) = (beat(0.0, 0.60, u), smooth(0.45, 1.05, u) * smooth(2.05, 1.60, u));
    let p = &mut *k.c.pose;
    p.curious = 0.3;
    p.breath = 1.6 * full;
    p.crane.y = 0.03 * full - 0.05 * empty;
    p.squash = 1.0 + 0.02 * full - 0.05 * empty;
    p.head.x += 0.08 * full - 0.08 * empty;
    p.beak = p.beak.max(0.16 * beat(0.38, 1.0, u));
    p.face = faces(u, &[(0.0, better(0.0, 0.3)), (0.40, mien::ASLEEP.face), (1.30, better(0.0, 0.3))]);
    k.sound(0.38, Sound::Sigh, 1.0, 0.45);
}

/// It leans against where the hand was, and stays there a moment.
fn leans_on_it(k: &mut Take) {
    let (u, s) = (k.u, k.s);
    let to = smooth(0.10, 0.60, u) * smooth(1.90, 1.50, u);
    let p = &mut *k.c.pose;
    p.curious = 0.2;
    p.lean.z += -s * 0.10 * to;
    p.hips.x += s * 0.03 * to;
    p.head += Vec3::new(-0.03, s * 0.08, -s * 0.22) * to;
    p.squash -= 0.02 * to;
    p.face = faces(u, &[(0.0, better(s * 0.8, 0.2)), (0.60, Face { smile: 0.6, blush: 1.2, ..BLISS }), (1.45, better(s * 0.6, 0.3))]);
}

/// Pinched a dozen times: gulp by gulp it swells up to a ball, stands there and is offended. Then it runs out of air.
fn puffs_up(k: &mut Take) {
    let u = k.u;
    const FULL: f32 = 2.15;
    // So far it reaches to either side then. Close to the edge of the screen it pushes itself off, gulp by gulp.
    const REACH: f32 = 1.30;
    let push = (REACH - k.c.free(-1.0)).max(0.0) - (REACH - k.c.free(1.0)).max(0.0);
    let on = key(u, &[(0.0, 0.0), (0.08, 0.36), (0.19, 0.36), (0.27, 0.68), (0.38, 0.68), (0.46, 1.0), (FULL, 1.0), (FULL + 0.62, 0.0)]);
    let ball = u < FULL;
    // Its flesh swings after this, gulp by gulp.
    k.c.soft.ball = on;
    k.c.soft.puff = 0.5 * on;
    let p = &mut *k.c.pose;
    p.curious = if ball { 0.4 } else { 0.0 };
    let shiver = sway(13.0, u) * smooth(0.5, 0.7, u) * if ball { 1.0 } else { 0.0 };
    // Out it goes, now this way, now that way.
    let whirl = smooth(FULL, FULL + 0.05, u) * smooth(FULL + 0.75, FULL + 0.45, u);
    p.squash = 1.0 + 0.10 * beat(FULL + 0.1, FULL + 0.6, u);
    p.hips.x = 0.006 * shiver;
    p.at = Vec2::new(0.10 * sway(4.2, u - FULL) * whirl + push * on, 0.10 * whirl * (0.5 + 0.5 * sway(5.0, u - FULL)));
    p.roll = 0.16 * sway(4.2, u - FULL + 0.05) * whirl;
    p.head = Vec3::new(0.03 * on, 0.0, 0.010 * shiver);
    for (j, w) in p.wing.iter_mut().enumerate() {
        w.raise = 1.15 * on + 0.04 * shiver + 0.5 * whirl * (sway(7.0, u + j as f32 * 0.07) - on);
    }
    for (f, side) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at.x = 0.07 * side * on;
        f.yaw = 0.3 * on;
    }
    p.tail.y = 0.5 * on;
    // Afterwards there is less of it than before.
    let flat = smooth(FULL + 0.65, FULL + 0.80, u) * smooth(3.40, 3.15, u);
    p.squash -= 0.07 * flat;
    p.beak = 0.55 * whirl + 0.10 * flat;
    let hot = Face { blush: 1.8, ..CROSS };
    p.face = faces(u, &[(0.0, EFFORT), (0.50, hot), (FULL, WOW), (FULL + 0.70, mien::SPEECHLESS.face), (3.05, JOY)]);
    for (at, pitch) in [(0.02, 0.90), (0.20, 1.06), (0.38, 1.26)] {
        k.sound(at, Sound::Squeak, pitch, 0.5);
    }
    k.sound(FULL, Sound::Puff, 0.85, 0.9);
    k.sound(FULL + 0.06, Sound::Slide, 1.15, 0.45);
    if k.at(0.38) {
        k.c.soft.kick(Node::Tuft, Vec3::Y * 4.0);
    }
    for n in 0..4 {
        k.pop(FULL + 0.10 * n as f32, Bit::Puff, if n % 2 == 0 { 0.75 } else { -0.75 }, look::JAW.y - 0.2);
    }
    k.thud(FULL + 0.72, 0.2);
}

/// What fingers have pinched in the middle of something that they do not end (`Act::firm`) answers all the same: a wing beats
/// twice, out of a beak comes what it has to say. The rest of it goes on with what it does, and this comes on top.
#[derive(Clone, Debug)]
pub(crate) struct Amid {
    region: Region,
    quiet: bool,
    /// What it has in its wings it holds with its beak as well.
    bites: bool,
    burst: bool,
    /// Seconds since it was let go.
    t: f32,
    /// How its wings were then.
    from: [Wing; 2],
}

impl Amid {
    /// `quiet`: it is sad. The first of what it says is heard at once.
    pub fn new(h: Hold, quiet: bool, bites: bool, from: [Wing; 2], cues: &mut Vec<Cue>) -> Option<Self> {
        let burst = h.region == Region::Beak && h.time > SPEAKS;
        let a = Amid { region: h.region, quiet, bites, burst, t: 0.0, from };
        match h.region {
            Region::Beak => cues.push(if burst { Cue::new(Sound::Burst, 1.0, 0.8) } else { a.quack() }),
            Region::WingL | Region::WingR => {}
            _ => return None,
        }
        Some(a)
    }
    /// (Only its flesh goes up the scale when it is pinched on and on. Its voice does not: an octave higher it would be a shriek.)
    fn quack(&self) -> Cue {
        if self.quiet { Cue::new(Sound::Ga, 0.90, 0.8) } else { Cue::new(Sound::Ga, 1.0, 0.9) }
    }
    /// So much later. False: that was all.
    pub fn step(&mut self, dt: f32, p: &mut Pose, soft: &Soft, cues: &mut Vec<Cue>, fx: &mut Fx, rng: &mut Rng) -> bool {
        let (was, t) = (self.t, self.t + dt);
        self.t = t;
        let at = |x: f32| was < x && x <= t;
        if self.region != Region::Beak {
            let (slow, much, aside) = if self.quiet { (SLOW, WEAK, 0.95) } else { (1.0, 1.0, 1.15) };
            // It may sit there turned away from us. Raised then, the near wing only points at us, and hardly anything is seen to
            // move: it goes further up, and back as far as the rest of it is turned, so it is out beside it as it is from the
            // front. (Lying on its belly it is so without that.)
            let yaw = wrap(p.yaw);
            let turned = if yaw.abs() > PI / 2.0 { yaw.abs() - PI } else { yaw.abs() };
            let mut q = Pose::default();
            two_beats(&mut q, soft, t * slow, (self.region == Region::WingR) as usize, lerp(much, aside, (1.3 * turned.abs()).min(1.0)));
            q.wing[(yaw > 0.0) as usize].swing = -(0.9 * turned).clamp(-0.75, 0.75) * smooth(-0.7, -0.3, p.lean.x);
            p.squash *= q.squash;
            // For that they leave what they are at, and go back to it.
            let on = smooth(0.0, 0.05, t) * smooth(0.52, 0.36, t * slow);
            let mix = |a: Wing, b: Wing, k: f32| Wing { raise: lerp(a.raise, b.raise, k), swing: lerp(a.swing, b.swing, k), twist: lerp(a.twist, b.twist, k) };
            for ((w, beats), from) in p.wing.iter_mut().zip(q.wing).zip(self.from) {
                // (What they hold in front of them, and nothing else does, they do not let go of: then they only twitch.)
                let holds = if self.bites { 0.0 } else { smooth(0.9, 1.3, w.swing) };
                let to = mix(beats, Wing { raise: w.raise + 0.35 * beats.raise, ..*w }, holds);
                *w = mix(from, mix(*w, to, on), smooth(0.0, 0.08, t));
            }
            if at(if self.quiet { 0.07 } else { 0.06 }) {
                cues.push(if self.quiet { Cue::new(Sound::Flap, SLOW, 0.45) } else { Cue::new(Sound::Flap, 1.0, 0.65) });
            }
            return t * slow < 0.52;
        }
        let mut u = t;
        if self.burst {
            // (It may sit there with its feet before its belly. They would sink into it, so its trunk does not lean into that.)
            let lean = p.lean;
            let face = rattles(p, t);
            p.lean = lean;
            p.face = p.face.mix(&face, smooth(BURST + 0.08, BURST, t));
            p.beak = p.beak.max(mouth(Sound::Burst, t));
            for (_, x) in STEAM.iter().filter(|s| at(s.0)) {
                // (It may sit there, or lie on its belly.)
                let mid = Rig::place(p, Vec3::Y * (look::JAW.y + 0.10));
                fx.pop(Bit::Puff, Vec2::new(mid.x + x, mid.y), rng);
            }
            if at(BURST) {
                cues.push(self.quack());
            }
            u -= BURST;
        }
        const GA: f32 = 0.24;
        p.beak += 0.55 * beat(0.0, GA, u);
        u < GA
    }
}

/// Somebody waves the pointer about before its eyes. Not a sound: nobody touched it.
pub struct Tease {
    kind: usize,
    /// Where the pointer was: 1 right, -1 left.
    side: Option<f32>,
}

impl Tease {
    /// `u`: a number from 0 to 1, by chance.
    pub fn new(u: f32) -> Self {
        // It mostly reaches for it, now and then it takes fright.
        Tease { kind: if u < 0.50 { 0 } else if u < 0.85 { 1 } else { 2 }, side: None }
    }
}

impl Act for Tease {
    fn name(&self) -> &'static str {
        "tease"
    }
    fn room(&self) -> Room {
        TALL
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let x = c.hand.pointer.map_or(1.0, |p| p.x - c.spot.x);
        let s = *self.side.get_or_insert(if x < 0.0 { -1.0 } else { 1.0 });
        let (t, i) = (c.t, (s < 0.0) as usize);
        let p = &mut *c.pose;
        let len = match self.kind {
            0 => {
                // Got it! No. Got it! No.
                let up = key(t, &[(0.0, 0.0), (0.10, -0.12), (0.24, 1.1), (0.36, 0.7), (0.52, 1.15), (0.72, 1.0), (0.95, 0.0)]);
                p.wing[i].raise = 1.25 * up;
                p.wing[i].swing = 0.45 * up;
                p.wing[1 - i].raise = 0.35 * up.max(0.0);
                p.lean.z = -s * 0.10 * up;
                p.at.y = 0.05 * leap(0.14, 0.34, t) + 0.07 * leap(0.42, 0.66, t);
                p.squash = 1.0 - 0.06 * beat(0.0, 0.16, t) + 0.05 * beat(0.14, 0.70, t);
                p.foot[i].pitch = -0.3 * up.max(0.0);
                p.beak = 0.22 * beat(0.12, 0.72, t);
                p.face = faces(t, &[(0.0, GLAD), (0.86, but(SMUG, i, Eye::HAPPY))]);
                1.35
            }
            1 => {
                p.at.y = 0.10 * leap(0.0, 0.20, t);
                p.squash = 1.0 + 0.10 * beat(0.0, 0.18, t) - 0.07 * beat(0.20, 0.42, t);
                p.lean = Vec3::new(0.05 * smooth(0.0, 0.08, t) * smooth(0.9, 0.6, t), 0.0, s * 0.10 * beat(0.0, 0.7, t));
                for w in &mut p.wing {
                    w.raise = 1.45 * smooth(0.0, 0.07, t) * smooth(0.65, 0.35, t);
                }
                p.beak = 0.5 * beat(0.0, 0.42, t);
                p.face = faces(t, &[(0.0, looks(WOW, s, 0.3)), (0.72, looks(SHY, s * 0.7, 0.0))]);
                1.25
            }
            _ => {
                let down = key(t, &[(0.0, 0.0), (0.10, 1.05), (0.20, 1.0), (0.72, 1.0), (0.95, 0.0)]);
                p.curious = 0.2;
                p.crane.y = -0.19 * down;
                p.squash = 1.0 - 0.08 * down;
                p.head.z = s * 0.06 * down;
                for w in &mut p.wing {
                    w.swing = 0.5 * down;
                    w.raise = -0.05 * down;
                }
                p.face = faces(t, &[(0.0, EFFORT), (0.45, looks(but(PLAIN, 1 - i, Eye::SQUEEZE), s, 0.9)), (0.92, PLAIN)]);
                1.2
            }
        };
        if t > len { Flow::Done } else { Flow::Stay }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Area, Pet, Pointer};
    use crate::rig::Rig;
    use crate::synth::{self, RATE};
    use crate::util::Now;

    /// A short pinch of this part.
    fn pinched(region: Region) -> Hold {
        Hold { region, at: Vec3::ZERO, out: Vec3::Z, from: Vec2::ZERO, to: Vec2::ZERO, spot: Vec2::ZERO, time: 0.1, rubbed: 0.0, lifted: false }
    }

    #[test]
    fn every_part_has_three_answers_and_none_comes_twice_in_a_row() {
        let (mut bags, mut rng) = (Bags::default(), Rng::new(5));
        for (name, r) in PARTS {
            assert!(plays(r).1.len() >= 3, "{name}");
            let mut last = None;
            for _ in 0..40 {
                let a = React::to(pinched(r), 0.5, 0.0, false, Band::Calm, &mut bags, &mut rng);
                let now = a.play.1 as usize;
                assert_ne!(Some(now), last, "{name}: the same again");
                last = Some(now);
            }
        }
    }

    #[test]
    fn only_a_beak_that_was_held_shut_bursts() {
        let (mut bags, mut rng) = (Bags::default(), Rng::new(7));
        let mut bursts = |region, time| React::to(Hold { time, ..pinched(region) }, 0.5, 0.0, false, Band::Calm, &mut bags, &mut rng).burst;
        assert!(bursts(Region::Beak, SPEAKS + 0.1));
        assert!(!bursts(Region::Beak, SPEAKS - 0.1));
        assert!(!bursts(Region::Belly, SPEAKS + 0.1));
    }

    #[test]
    fn words_come_with_one_touch_in_three_at_most() {
        let (mut bags, mut rng) = (Bags::default(), Rng::new(6));
        let said: Vec<bool> = (0..300).map(|_| React::to(pinched(Region::Belly), 0.5, 0.0, false, Band::Happy, &mut bags, &mut rng).say.is_some()).collect();
        assert_eq!(said.iter().filter(|s| **s).count(), 100);
        assert!(said.windows(2).all(|w| !(w[0] && w[1])));
    }

    const NOON: Now = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };

    /// It does this for so long, and people see pictures of it that take so long each, over and over.
    fn watch(act: impl Act + 'static, steps: &[f32], secs: f32, mut look: impl FnMut(&mut Pet, f32)) {
        let mut p = Pet::new(3, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(800.0, 700.0);
        p.settings.talk = false;
        p.come_home();
        p.play(Box::new(act), 0.08);
        let mut t = 0.0;
        for dt in steps.iter().cycle() {
            t += dt;
            if t > secs {
                break;
            }
            p.tick(*dt, NOON.later(t as f64));
            look(&mut p, t);
        }
    }

    /// How much of a wing is to be seen, 0 to 1. (Its root is in its body, so it is never all of it: spread out to the side
    /// it is four fifths.)
    fn seen(p: &mut Pet, i: usize) -> f32 {
        bare(p, [(Part::WingL, Region::WingL), (Part::WingR, Region::WingR)][i])
    }
    fn bare(p: &mut Pet, (part, own): (Part, Region)) -> f32 {
        const STEP: f32 = 3.0;
        let cam = p.desk_cam();
        p.rig.bend(&p.pose, &p.soft, &cam);
        let at: Vec<Vec2> = p.rig.now(part, &cam).map(|q| cam.at(q)).collect();
        let (low, high) = at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), q| (l.min(*q), h.max(*q)));
        let (w, h) = (((high.x - low.x) / STEP).ceil() as usize, ((high.y - low.y) / STEP).ceil() as usize);
        let covers = |q: Vec2| p.rig.flesh(part).idx.chunks_exact(3).any(|t| {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| at[i as usize]);
            let s = [(b - a).perp_dot(q - a), (c - b).perp_dot(q - b), (a - c).perp_dot(q - c)];
            s.iter().all(|s| *s >= 0.0) || s.iter().all(|s| *s <= 0.0)
        });
        let all: Vec<Vec2> = (0..w * h).map(|k| low + Vec2::new((k % w) as f32 + 0.5, (k / w) as f32 + 0.5) * STEP).filter(|q| covers(*q)).collect();
        let bare: usize = all.chunks(64).map(|some| {
            let mut at = [some[0]; 64];
            at[..some.len()].copy_from_slice(some);
            p.rig.picks(at)[..some.len()].iter().flatten().filter(|o| o.0 == own).count()
        }).sum();
        bare as f32 / all.len() as f32
    }

    /// It listens with a wing at its ear: for as long as it does, that is a wing for all to see, up beside its cheek, with a line
    /// all around it, and none across. (Its tip alone, before the cheek, is but a patch of orange there.)
    #[test]
    fn it_listens_with_a_whole_wing() {
        for yaw in [0.3, -0.3] {
            watch(React::new(Region::Beak, 0.3, yaw, Play(2.50, hears_an_echo)), &[1.0 / 60.0], 1.82, |p, t| {
                if t < 1.05 {
                    return;
                }
                let own = Part::WingL as u8 + (p.pose.wing[1].raise > p.pose.wing[0].raise) as u8;
                let f = p.frame();
                let (w, px) = (f.body.w, f.body.px.clone());
                let who = p.rig.fronts(w, px.len() / w, |mat, at, _| [mat == own, mat == Part::Skin as u8, mat == own && look::down_wing(at) > 0.26].map(|b| b as u8 as f32));
                let wing: Vec<usize> = (0..px.len()).filter(|k| who[*k][0] == 255).collect();
                let top = (p.spot.y - p.corner().y - (wing[0] / w) as f32) / p.unit();
                assert!(wing.len() > 700 && top > 0.95, "turned by {yaw}, after {t:.2} s: {} pixels of its wing are seen, up to {top:.2}", wing.len());
                // (A line between two feathers is only a little darker than they are.)
                let sum = |k: usize| px[k][..3].iter().map(|c| *c as i32).sum::<i32>();
                let across = wing.iter().filter(|k| [**k - 2 * w, **k + 2 * w].iter().all(|o| who[*o][0] == 255 && sum(*o) > sum(**k) + 40)).count();
                assert!(across < 3, "turned by {yaw}, after {t:.2} s: {across} pixels of a line lie across its wing");
                let edge: Vec<usize> = wing.into_iter().filter(|k| who[*k][2] == 255 && [k - 3, k + 3, k - 3 * w, k + 3 * w].into_iter().any(|k| who[k][1] == 255)).collect();
                let lined = |k: usize| (0..25).any(|j| px[k + j % 5 + j / 5 * w - 2 - 2 * w][..3].iter().map(|c| *c as u32).sum::<u32>() < 645);
                let bare = edge.iter().filter(|k| !lined(**k)).count();
                assert!(edge.len() > 40 && bare * 20 <= edge.len(), "turned by {yaw}, after {t:.2} s: {bare} of {} pixels at the edge of its wing have no line", edge.len());
            });
        }
    }

    /// It is in the middle of this one, `wait` seconds in, at this place on a wide desktop.
    struct Amidst {
        p: Pet,
        t: f32,
    }
    impl Amidst {
        const DT: f32 = 1.0 / 60.0;
        fn new(name: &str, with: &str, mood: f32, wait: f32, x: f32) -> Self {
            let mut p = Pet::new(3, NOON);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(x, 700.0);
            p.settings.talk = false;
            p.come_home();
            p.mood.set(mood);
            p.play(crate::acts::by_name(name, with).unwrap(), 0.2);
            let mut a = Amidst { p, t: 0.0 };
            a.run((wait / Self::DT) as usize);
            a
        }
        fn run(&mut self, n: usize) {
            for _ in 0..n {
                self.t += Self::DT;
                self.p.tick(Self::DT, NOON.later(self.t as f64));
            }
        }
        /// Fingers take hold of this in the middle of what there is to be seen of it. (Of several: whichever we see most of.)
        fn pinch(&mut self, any: &[Region]) -> (usize, Vec2) {
            let p = &mut self.p;
            p.frame();
            let cam = p.desk_cam();
            p.rig.bend(&p.pose, &p.soft, &cam);
            let mut found = vec![vec![]; any.len()];
            for row in 0..64 {
                let some: [Vec2; 64] = std::array::from_fn(|k| p.spot + Vec2::new(k as f32 * 4.0 - 126.0, 20.0 - row as f32 * 4.0));
                for (q, o) in some.iter().zip(p.rig.picks(some)) {
                    if let Some(i) = o.and_then(|o| any.iter().position(|r| *r == o.0)) {
                        found[i].push(*q);
                    }
                }
            }
            let (i, most) = found.iter().enumerate().rev().max_by_key(|f| f.1.len()).unwrap();
            let mid = most.iter().sum::<Vec2>() / most.len() as f32;
            let at = *most.iter().min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid))).unwrap_or_else(|| panic!("{}: nothing of {any:?}", p.doing()));
            p.frame();
            p.pointer(Pointer::Move(at));
            assert!(p.pointer(Pointer::Down(at)) && p.hand.hold.is_some_and(|h| h.region == any[i]), "{}: {:?}", p.doing(), p.hand.hold);
            (i, at)
        }
    }

    /// When the two beats of its wings are loudest, in seconds from the cue.
    fn beats_of(cue: &Cue) -> [f32; 2] {
        let x = synth::render(cue, 1);
        let loud = |from: f32, to: f32| {
            let strong = |i: usize| x[i.saturating_sub(RATE as usize / 100)..(i + RATE as usize / 100).min(x.len())].iter().map(|v| v * v).sum::<f32>();
            let at = ((from * RATE as f32) as usize..((to * RATE as f32) as usize).min(x.len())).step_by(40);
            at.map(|i| (i, strong(i))).max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0.0, |m| m.0 as f32 / RATE as f32)
        };
        [loud(0.0, 0.17), loud(0.17, 0.36)].map(|t| cue.delay + t / cue.speed())
    }

    /// Pinched at a wing, it beats them twice before anything else, whichever answer comes, on either side, and when it is sad,
    /// too. It faces us as long as that takes, so both beats are seen; and each is heard while the wing goes down. However long
    /// a picture takes, and if no two take equally long.
    #[test]
    fn a_pinched_wing_beats_twice_for_all_to_see_and_hear() {
        let mut bad = vec![];
        for (region, i) in [(Region::WingL, 0), (Region::WingR, 1)] {
            let all: Vec<_> = plays(region).1.iter().map(|p| (*p, false)).chain(QUIET.map(|p| (p, true))).collect();
            for (k, (play, quiet)) in all.into_iter().enumerate() {
                for steps in [&[1.0 / 144.0][..], &[1.0 / 60.0], &[0.015], &[0.030], &[1.0 / 30.0], &[0.008, 0.031, 0.017, 0.040, 0.012]] {
                    let (mut all, mut heard) = (vec![], vec![]);
                    watch(React { quiet, ..React::new(region, 0.3, 0.0, play) }, steps, 0.55, |p, t| {
                        heard.extend(p.cues().into_iter().filter(|c| c.sound == Sound::Flap).map(|c| (t, c)));
                        all.push((t, p.pose.wing[i].raise, seen(p, i), p.pose.yaw));
                    });
                    // Up, down, up, down: where the wing turns back.
                    let most = all.iter().filter(|a| a.0 < 0.25).map(|a| a.1).fold(0.0, f32::max);
                    let mut turns: Vec<usize> = vec![];
                    for j in 1..all.len() - 1 {
                        let way = if turns.len() % 2 == 0 { 1.0 } else { -1.0 };
                        let (a, b, c) = (all[j - 1].1 * way, all[j].1 * way, all[j + 1].1 * way);
                        if b > a && b >= c && (way < 0.0 || b > 0.5 * most) {
                            turns.push(j);
                        }
                    }
                    let what = format!("{region:?}, answer {k}, steps of {steps:.3?}");
                    let [up, down, again, rest] = turns[..4] else { panic!("{what}: {turns:?}") };
                    for (nth, top, low) in [("first", up, down), ("second", again, rest)] {
                        if all[top].2 < 0.6 {
                            bad.push(format!("{what}: of its {nth} beat {:.0} % is seen, {:.3} s after", all[top].2 * 100.0, all[top].0));
                        }
                        if all[low].1 > 0.4 * most {
                            bad.push(format!("{what}: after its {nth} beat the wing stays up, at {:.2}", all[low].1));
                        }
                    }
                    let turned = all[..=rest].iter().map(|a| a.3.abs()).fold(0.0, f32::max);
                    if turned > 0.2 {
                        bad.push(format!("{what}: it turns by {turned:.2} before it has done"));
                    }
                    heard.retain(|c| c.0 < all[rest].0);
                    let [(at, cue)] = &heard[..] else {
                        bad.push(format!("{what}: its two beats are heard {} times", heard.len()));
                        continue;
                    };
                    for (sound, (top, low)) in beats_of(cue).into_iter().zip([(up, down), (again, rest)]) {
                        let (sound, sight) = (at + sound, (all[top].0 + all[low].0) / 2.0);
                        println!("{what}: a beat goes down at {sight:.3} s and is heard at {sound:.3}, {:.0} % seen", all[top].2 * 100.0);
                        if (sound - sight).abs() > 0.045 {
                            bad.push(format!("{what}: a beat goes down at {sight:.3} s and is heard at {sound:.3}"));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// The same with real fingers, as people do it: they click at the tip of a wing, at its middle or its root, hold it for a
    /// moment, draw it away and let go, again and again, until every answer has come. Its flesh jumps up by itself then, and
    /// must not take it out of sight.
    #[test]
    fn let_go_by_fingers_a_wing_beats_twice_too() {
        const DT: f32 = 1.0 / 60.0;
        let mut bad = vec![];
        for (region, i, side) in [(Region::WingL, 0, 1.0), (Region::WingR, 1, -1.0)] {
            let (shoulder, tip) = (look::SHOULDER * Vec3::new(side, 1.0, 1.0), Vec3::new(0.88 * side, 0.32, 0.0));
            for spot in [Vec2::new(0.88, 0.36), Vec2::new(0.80, 0.50), Vec2::new(0.70, 0.62)] {
                for (hold, way) in [(0.05, Vec2::ZERO), (0.09, Vec2::ZERO), (0.60, Vec2::ZERO), (0.20, Vec2::X), (0.20, -Vec2::Y), (0.20, -Vec2::X), (0.20, Vec2::Y)] {
                    let mut p = Pet::new(3, NOON);
                    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
                    p.spot = Vec2::new(800.0, 700.0);
                    p.settings.talk = false;
                    p.come_home();
                    let mut t = 0.0;
                    let mut run = |p: &mut Pet, n: usize| for _ in 0..n {
                        t += DT;
                        p.tick(DT, NOON.later(t as f64));
                    };
                    run(&mut p, 60);
                    for nth in 0..plays(region).1.len() {
                        p.frame();
                        let at = p.spot + Vec2::new(spot.x * side, -spot.y) * p.unit();
                        let (n, way) = ((hold / DT).round(), way * Vec2::new(30.0 * side, 30.0));
                        let what = format!("{region:?} at {spot}, held for {hold} s, drawn {way}, time {nth}");
                        p.pointer(Pointer::Move(at));
                        if !p.pointer(Pointer::Down(at)) || p.hand.hold.is_none_or(|h| h.region != region) {
                            bad.push(format!("{what}: it is not there to be grasped"));
                        }
                        for k in 1..=n as usize {
                            p.pointer(Pointer::Move(at + way * (k as f32 / n)));
                            run(&mut p, 1);
                        }
                        p.pointer(Pointer::Up(at + way));
                        p.cues();
                        // How high its tip is seen, from the shoulder; and when it is above that, how much is seen of the wing.
                        let (mut all, mut heard) = (vec![], vec![]);
                        for k in 1..=24 {
                            run(&mut p, 1);
                            let (part, place, swing) = p.rig.way(&p.pose, &p.soft, tip, Some(region));
                            let to = place.transform_point3(tip + swing + p.soft.on(part).give(tip));
                            let cam = p.desk_cam();
                            let high = (cam.at(Rig::place(&p.pose, shoulder)).y - cam.at(to).y) / p.unit();
                            all.push((high, if high > 0.0 { seen(&mut p, i) } else { 0.0 }, p.pose.yaw.abs()));
                            heard.extend(p.cues().iter().filter(|c| c.sound == Sound::Flap).map(|c| beats_of(c).map(|b| b + k as f32 * DT)));
                        }
                        run(&mut p, 140);
                        // From well below it up past the shoulder, and down again: where it turns back, and when it is level again.
                        let (mut low, mut top, mut beats) = (false, None::<usize>, vec![]);
                        for (j, a) in all.iter().enumerate() {
                            low |= a.0 < -0.15;
                            if a.0 > 0.0 && low {
                                top = top.filter(|t| all[*t].0 >= a.0).or(Some(j));
                            } else if let Some(t) = top.take() {
                                beats.push((t, (j as f32 + 0.5) * DT));
                                low = false;
                            }
                        }
                        if beats.len() != 2 || heard.len() != 1 {
                            bad.push(format!("{what}: it goes up and down {} times, and that is heard {} times", beats.len(), 2 * heard.len()));
                            continue;
                        }
                        // (Drawn into its body or down, its root jumps furthest: for a moment that takes it behind its cheek.)
                        let much = if way.x * side < 0.0 || way.y > 0.0 { 0.25 } else { 0.55 };
                        for ((top, level), sound) in beats.into_iter().zip(heard[0]) {
                            let (_, share, yaw) = all[top];
                            if share < much || yaw > 0.2 || (level - sound).abs() > 0.045 {
                                bad.push(format!("{what}: {:.0} % of it is seen, it is turned by {yaw:.2}; down after {level:.3} s, heard after {sound:.3}", share * 100.0));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Found with its side to us, half way through a turn or with its back to us: still both beats are seen.
    #[test]
    fn turned_away_it_shows_both_beats_of_a_pinched_wing() {
        let mut bad = vec![];
        for (region, i) in [(Region::WingL, 0), (Region::WingR, 1)] {
            let all: Vec<_> = plays(region).1.iter().map(|p| (*p, false)).chain(QUIET.map(|p| (p, true))).collect();
            for (k, (play, quiet)) in all.into_iter().enumerate() {
                for yaw in [-2.9f32, -2.55, -2.0, -1.57, -1.2, -0.8, -0.57, -0.34, -0.2, 0.2, 0.34, 0.57, 0.8, 1.2, 1.57, 2.0, 2.55, 2.9] {
                    let (mut all, mut heard) = (vec![], vec![]);
                    watch(React { quiet, ..React::new(region, 0.3, yaw, play) }, &[1.0 / 60.0], 0.75, |p, t| {
                        heard.extend(p.cues().into_iter().filter(|c| c.sound == Sound::Flap).map(|c| (t, c)));
                        all.push((t, p.pose.wing[i].raise, seen(p, i)));
                    });
                    let what = format!("{region:?}, answer {k}, turned by {yaw}");
                    let Some((at, cue)) = heard.first() else { panic!("{what}: nothing is heard") };
                    // The two moments when it is up: before each of the two beats that are heard it is highest.
                    for (nth, sound) in beats_of(cue).into_iter().enumerate() {
                        let top = all.iter().filter(|a| (at + sound - 0.13..at + sound).contains(&a.0)).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                        println!("{what}: beat {nth} at {:.3} s, {:.2} up, {:.0} % seen", top.0, top.1, top.2 * 100.0);
                        if top.1 < 0.5 || top.2 < 0.5 {
                            bad.push(format!("{what}: beat {nth} at {:.3} s, {:.2} up, only {:.0} % of it is seen", top.0, top.1, top.2 * 100.0));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Much of what it does a pinch does not end: it mopes, it waits for its food, it sits on the egg, it brings a present. Its
    /// wings beat twice all the same, on either side, as people do it: they click at whichever wing they can see. (It may turn
    /// to its food then, and that one is hidden; but there are two.) They are heard as they are seen, and sad it goes slower
    /// and softer.
    #[test]
    fn whatever_it_is_in_the_middle_of_a_pinched_wing_beats_twice() {
        const DT: f32 = Amidst::DT;
        let mut bad = vec![];
        for (name, with, mood, wait) in [
            ("low", "low", 40.0, 5.0), ("low", "", 15.0, 5.0), ("sit", "", 60.0, 5.0), ("sit", "", 15.0, 5.0), ("gloom", "", 0.0, 6.0),
            ("brood", "", 70.0, 7.0), ("feed", "0", 70.0, 1.3), ("feed", "3", 70.0, 1.6), ("give", "", 90.0, 3.0),
            ("feed", "0", 70.0, 4.5), ("feed", "5", 70.0, 5.0), ("madeup", "", 60.0, 2.0), ("edge", "right", 70.0, 8.0), ("back", "", 60.0, 14.0),
        ] {
            for x in [400.0, 1200.0] {
                let what = format!("{name} {with}, mood {mood}, at {x}");
                let mut a = Amidst::new(name, with, mood, wait, x);
                let (i, at) = a.pinch(&[Region::WingL, Region::WingR]);
                a.run(5);
                a.p.cues();
                a.p.pointer(Pointer::Up(at));
                let (mut all, mut heard) = (vec![], vec![]);
                for k in 0..=40 {
                    if k > 0 {
                        a.run(1);
                    }
                    let p = &mut a.p;
                    heard.extend(p.cues().into_iter().filter(|c| c.sound == Sound::Flap).map(|c| (k as f32 * DT, c)));
                    // Of the wing that is seen best: where its tip is on the screen, from the shoulder.
                    let share = [seen(p, 0), seen(p, 1)];
                    let j = if share[i] > 0.5 { i } else { (share[1] > share[0]) as usize };
                    let (cam, shoulder) = (p.desk_cam(), look::SHOULDER * Vec3::new([1.0, -1.0][j], 1.0, 1.0));
                    let tip = (cam.at(Rig::tip(&p.pose, j)) - cam.at(Rig::place(&p.pose, shoulder))) / p.unit();
                    all.push((k as f32 * DT, p.pose.wing[j].raise, share[j], tip));
                }
                assert_eq!(a.p.doing(), name, "{what}: that has ended it");
                let [(from, cue)] = &heard[..] else {
                    bad.push(format!("{what}: its beats are heard {} times", heard.len()));
                    continue;
                };
                let quiet = mood < 30.0;
                if quiet != (cue.gain < 0.5) {
                    bad.push(format!("{what}: it is heard at {}", cue.gain));
                }
                // Up before each beat that is heard, and down behind it.
                for (nth, sound) in beats_of(cue).into_iter().enumerate() {
                    let sound = from + sound;
                    let near = |a: f32, b: f32| all.iter().filter(move |k| (sound + a..sound + b).contains(&k.0));
                    let top = near(-0.13, 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                    let low = near(0.0, 0.10).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                    let (sight, far) = ((top.0 + low.0) / 2.0, top.3.distance(low.3));
                    println!("{what}: beat {nth} from {:.2} at {:.3} s to {:.2} at {:.3} s, its tip goes {far:.2}, {:.0} % seen; heard at {sound:.3} s", top.1, top.0, low.1, low.0, top.2 * 100.0);
                    if top.1 - low.1 < if quiet { 0.55 } else { 0.9 } || far < 0.17 || top.2 < 0.5 || (sight - sound).abs() > 0.045 {
                        bad.push(format!("{what}: beat {nth} from {:.2} to {:.2}, its tip goes {far:.2}, {:.0} % seen, at {sight:.3} s, heard at {sound:.3} s", top.1, low.1, top.2 * 100.0));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// It sits there with its feet before its belly, and its beak was held shut. What bursts out of it shakes its head and its
    /// wings, but its trunk does not tip over onto its feet: they would be cut off by its belly.
    #[test]
    fn sitting_it_does_not_burst_out_over_its_own_feet() {
        let mut bad = vec![];
        for (name, with, mood, wait) in [("low", "low", 40.0, 5.0), ("low", "", 15.0, 5.0), ("sit", "", 60.0, 5.0), ("sit", "", 15.0, 5.0), ("brood", "", 70.0, 7.0)] {
            for x in [400.0, 1200.0] {
                let mut a = Amidst::new(name, with, mood, wait, x);
                let (_, at) = a.pinch(&[Region::Beak]);
                a.run(96);
                let feet = |p: &mut Pet| [(Part::FootL, Region::FootL), (Part::FootR, Region::FootR)].map(|f| bare(p, f));
                let before = feet(&mut a.p);
                a.p.cues();
                a.p.pointer(Pointer::Up(at));
                assert!(a.p.cues().iter().any(|c| c.sound == Sound::Burst), "{name} {with}, {mood}: nothing bursts out");
                for k in 1..=24 {
                    a.run(1);
                    let now = feet(&mut a.p);
                    println!("{name} {with}, mood {mood}, at {x}: after {:.3} s its feet are seen by {:.0} and {:.0} %, before by {:.0} and {:.0} %", k as f32 * Amidst::DT, now[0] * 100.0, now[1] * 100.0, before[0] * 100.0, before[1] * 100.0);
                    if (0..2).any(|i| now[i] < before[i] - 0.15) {
                        bad.push(format!("{name} {with}, mood {mood}, at {x}, after {:.3} s: {now:.2?} of its feet, before {before:.2?}", k as f32 * Amidst::DT));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// A wing it holds up is there to be seen. So short a one goes out to the side for that: straight up it would be behind its
    /// cheek. (One that it holds over its beak or to its ear is before its face.)
    #[test]
    fn a_wing_held_up_is_not_hidden_behind_its_cheek() {
        let mut bad = vec![];
        let teases = (0..3).flat_map(|kind| [1.0, -1.0].map(|s| (format!("tease {kind}, {s}"), Box::new(Tease { kind, side: Some(s) }) as Box<dyn Act>)));
        let answers = names().into_iter().map(|n| (n.clone(), by_name(&n).unwrap())).chain(teases).map(|(n, a)| (n, a, 3.5));
        // It stretches, it practises flying, it flies, it waves a butterfly goodbye.
        let others = [("gesture", "wingsup", 3.5), ("gesture", "flap", 3.5), ("big", "fly", 11.0), ("big", "butterfly", 16.0)];
        let others = others.map(|(n, with, secs)| (format!("{n} {with}"), crate::acts::by_name(n, with).unwrap(), secs));
        for (name, act, secs) in answers.chain(others) {
            let mut least = [(1.0f32, 0.0f32); 2];
            let mut p = Pet::new(3, NOON);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(800.0, 700.0);
            p.settings.talk = false;
            p.come_home();
            let does = act.name();
            p.play(act, 0.08);
            for n in 1..=(secs * 30.0) as usize {
                let t = n as f32 / 30.0;
                p.tick(1.0 / 30.0, NOON.later(t as f64));
                for i in 0..2 {
                    let at = look::SHOULDER * Vec3::new([1.0, -1.0][i], 1.0, 1.0);
                    let up = Rig::tip(&p.pose, i).y - Rig::place(&p.pose, at).y;
                    if up > 0.10 && p.pose.wing[i].swing < 1.0 && p.pose.yaw.abs() < 0.5 && p.doing() == does {
                        let much = seen(&mut p, i);
                        if much < least[i].0 {
                            least[i] = (much, t);
                        }
                    }
                }
            }
            for (i, (much, t)) in least.into_iter().enumerate().filter(|(_, l)| l.0 < 1.0) {
                println!("{name}, wing {i}: at least {:.0} % seen, {t:.2} s", much * 100.0);
                if much < 0.55 {
                    bad.push(format!("{name}, wing {i}: only {:.0} % of it is seen after {t:.2} s", much * 100.0));
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }
}
