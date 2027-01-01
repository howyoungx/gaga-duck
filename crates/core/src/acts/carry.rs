//! Off the desktop: it hangs from the fingers by whatever they hold, and swings. Let go, it falls, bounces off the edges
//! of the screens, lands on its feet and wobbles.
use super::{ceiling, descend::Descend, edge::Edge, keepy::Keepy, sign, Act, Ctx, Flow, Room};
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::hand::{protest, wrap, Hold, PROTEST, SPEAKS};
use crate::lines::Say;
use crate::mien::{self, Mien};
use crate::pose::{Foot, Pose, Wing};
use crate::rig::{Cam, Region, Rig, TILT};
use crate::soft::{flesh, SCALP};
use crate::synth::{mouth, Cue, Sound};
use crate::util::{bump, glide, lerp, part, smooth};
use crate::look;
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How hard it is drawn down, and how fast a swing dies, on the fingers.
const GRAVITY: f32 = 60.0;
const DRAG: f32 = 2.0;
/// The band between fingers and body: swings a second, damping; how much of its reach the weight takes up, and how much
/// a jerk.
const BAND: (f32, f32) = (3.4, 0.42);
const WEIGHT: f32 = 0.27;
const MOST: f32 = 0.62;
/// Middle of the body: it turns around it.
const MIDDLE: f32 = 0.46 * SCALP.y;
/// So far below its feet the ground is, with its shadow on it, small and pale; and so much further when its head hangs
/// down.
const HIGH: (f32, f32) = (0.42, 0.55);
/// How hard weight draws at what hangs down from the held part, how stiff its neck is, and how fast that swing dies. It
/// has hardly any neck: bent further than `BENT`, its jowl would sink into its shoulder.
const LIMP: (f32, f32, f32) = (115.0, 100.0, 5.0);
const BENT: f32 = 0.34;
/// On the hook it is seen from the side, as far as this (radians): so its beak is seen, and how that gets long.
const HOOKED: f32 = 0.95;

/// Its eyes are as large and round as they get.
pub(super) const ROUND: Mien = Mien { face: Face { eye: [Eye { size: 1.18, ..mien::SURPRISED.face.eye[0] }; 2], smile: 0.0, blush: 0.9, pupil: 0.95, ..mien::SURPRISED.face }, ..mien::SURPRISED };

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Hangs,
    /// From this roll to that one within so many seconds.
    Falls { from: f32, to: f32, len: f32, high: f32 },
    Stands,
}

pub struct Carry {
    phase: Phase,
    /// Seconds in this phase.
    t: f32,
    region: Region,
    /// The point of the body that it hangs by, and from there to where its weight sits.
    pin: Vec3,
    arm: Vec2,
    /// Where that point is, seen from the fingers, and how fast it goes over the desktop (duck units, y up).
    off: Vec2,
    v: Vec2,
    /// How much further than its flesh can reach the fingers were when it came off the desktop.
    ahead: f32,
    /// Where the fingers were (desktop pixels).
    to: Option<Vec2>,
    roll: f32,
    spin: f32,
    /// Held by its head the trunk hangs down from that, held by the trunk its head does: how it is bent at the neck.
    limp: f32,
    bends: f32,
    /// How far its feet are above the ground.
    up: f32,
    yaw: f32,
    /// Turned about too much: 1 and more is dizzy.
    dizzy: f32,
    /// Flattened against an edge for so much longer.
    stuck: f32,
    /// It will slip behind this edge of the screens.
    side: Option<f32>,
    /// Which way it totters when it has landed, and whether it came down well.
    totter: f32,
    stood: bool,
    /// Nobody holds it: it has bitten into the pointer and hangs there by its own beak (acts/daily/bite.rs). That says how long it has got
    /// (0 to 1), and how wildly its legs run (0 to 1); and so far they have run.
    teeth: bool,
    pub(crate) long: f32,
    pub(crate) wild: f32,
    /// The side its beak points to up there: 1 the right of the picture, -1 the left.
    side_on: f32,
    legs: f32,
}

impl Carry {
    pub fn new(h: Hold, yaw: f32) -> Self {
        let mut c = Carry {
            phase: Phase::Hangs, t: 0.0, region: h.region, pin: h.at, arm: Vec2::ZERO, off: Vec2::ZERO, v: Vec2::ZERO, ahead: 0.0, to: None,
            roll: 0.0, spin: 0.0, limp: 0.0, bends: 0.0, up: 0.0, yaw, dizzy: 0.0, stuck: 0.0, side: None, totter: 1.0, stood: true,
            teeth: false, long: 0.0, wild: 0.0, side_on: 1.0, legs: 0.0,
        };
        c.hang(h);
        c
    }

    /// It has closed its beak on the pointer, `up` above the ground, and turns to this side.
    pub(crate) fn bitten(h: Hold, up: f32, side_on: f32) -> Self {
        Carry { teeth: true, up, side_on, ..Carry::new(h, 0.0) }
    }
    pub(crate) fn stands(&self) -> bool {
        self.phase == Phase::Stands
    }
    /// From now on it hangs by this.
    fn hang(&mut self, h: Hold) {
        (self.phase, self.t, self.region, self.to, self.stuck) = (Phase::Hangs, 0.0, h.region, None, 0.0);
        let x = (Quat::from_rotation_y(self.yaw) * h.at).x;
        let m = if h.at.x < 0.0 { -1.0 } else { 1.0 };
        let mirror = Vec3::new(m, 1.0, 1.0);
        // Limbs stretch towards the hand, everything else hangs where it was taken; its weight sits below.
        (self.pin, self.arm) = match h.region {
            Region::WingL | Region::WingR => {
                let o = look::SHOULDER * mirror;
                let pin = o + Quat::from_rotation_z(WING * m) * (h.at - o);
                (pin, Vec2::new(-pin.x * 0.8, -0.65))
            }
            Region::FootL | Region::FootR => {
                let o = look::ANKLE * mirror;
                (o + Quat::from_rotation_x(-FOOT) * (h.at - o), Vec2::new(-x * 0.6, 0.8))
            }
            _ => (h.at, Vec2::new(-x * 0.7, -(h.at.y - 0.6).max(0.5))),
        };
    }

    /// One step on the fingers, which are at `to`.
    fn swing(&mut self, to: Vec2, c: &Ctx) {
        let went = (to - self.to.unwrap_or(to)) / c.unit;
        self.off -= Vec2::new(went.x, -went.y);
        self.to = Some(to);
        if self.teeth {
            // Like a fish on a hook: beak up, and all of it below that.
            let side = self.side_on * (HOOKED + 0.16 * (self.t * 1.7).sin() * self.long);
            glide(&mut self.yaw, side, 0.10, c.dt);
            self.arm = Vec2::new(-self.pin.z * self.yaw.sin() * 0.75, -0.55);
        }
        let n = (c.dt * 240.0).ceil().max(1.0);
        let dt = c.dt / n;
        let w = TAU * BAND.0;
        // Its weight draws the flesh out.
        let rest = Vec2::new(0.0, -WEIGHT * flesh(self.region).reach * (1.0 + 1.5 * self.long));
        for _ in 0..n as i32 {
            let a = (rest - self.off) * (w * w) - self.v * (2.0 * BAND.1 * w);
            self.v += a * dt;
            self.off += self.v * dt;
            // A pendulum: its weight and the jerks of the hand turn it.
            let r = Vec2::from_angle(self.roll).rotate(self.arm);
            let g = Vec2::new(0.0, -GRAVITY) - a.clamp_length_max(150.0) * if self.teeth { 0.75 } else { 0.4 };
            let spin = self.spin;
            self.spin += (r.perp_dot(g) / (self.arm.length_squared() + 0.24) - self.spin * DRAG) * dt;
            self.spin = self.spin.clamp(-15.0, 15.0);
            self.roll = wrap(self.roll + self.spin * dt);
            // The other half of it goes after that, a moment later: a trunk wants to be below the neck, a head falls over.
            let down = (self.roll + self.limp).sin() * if self.by_head() { -1.0 } else { 0.6 };
            self.bends += (down * LIMP.0 - self.limp * LIMP.1 * if self.by_head() { 1.4 } else { 1.0 } - self.bends * LIMP.2) * dt - (self.spin - spin) * 0.6;
            self.limp += self.bends * dt;
            if self.limp.abs() > BENT {
                (self.limp, self.bends) = (self.limp.clamp(-BENT, BENT), self.bends * -0.2);
            }
        }
        // Flesh does not get longer than it is; only when it comes off the desktop, the hand is a good bit ahead.
        let (far, most) = (self.off.length(), MOST * flesh(self.region).reach);
        self.ahead = if self.t <= c.dt { (far - most).max(0.0) } else { self.ahead * (-c.dt / 0.06).exp() };
        if far > most + self.ahead {
            self.off *= (most + self.ahead) / far;
            if c.dt > 1e-4 {
                self.v = self.v.lerp(Vec2::new(went.x, -went.y) / c.dt, 0.5).clamp_length_max(60.0);
            }
        }
        self.dizzy = (self.dizzy + (self.spin.abs() - 5.0).max(0.0) * c.dt / 5.0 - c.dt * 0.12).clamp(0.0, 1.6);
    }

    /// Held by its head, or by something on it?
    fn by_head(&self) -> bool {
        matches!(self.region, Region::CheekL | Region::CheekR | Region::Head | Region::Tuft | Region::Beak)
    }

    /// Startled, then wild, then thrilled or tired of it: how it hangs there.
    fn dangle(&mut self, p: &mut Pose, c: &mut Ctx) {
        let t = self.t;
        p.pivot = MIDDLE;
        p.at.y = self.up;
        p.roll = self.roll;
        p.yaw = self.yaw * if self.teeth { 1.0 } else { smooth(0.35, 0.0, t) };
        let fast = smooth(6.0, 14.0, self.v.length()) * smooth(0.5, 1.0, t);
        // First of all it only gets long. Half a beat later wings and legs know what has happened, and go wild. After that
        // it tries again now and then, without much hope.
        let late = t - 0.13;
        let again = if t > 4.6 { 0.5 * bump(part(0.0, 1.0, (t - 4.6).rem_euclid(5.4))) } else { 0.0 };
        let kicks = (smooth(0.0, 0.08, late) * smooth(1.9, 1.1, late)).max(again).max(self.wild);
        let hz = lerp(2.2, 3.7, smooth(0.3, 0.8, kicks));
        self.legs += c.dt * TAU * hz;
        let step = if self.teeth { self.legs } else { t * TAU * hz };
        // The whole duck wriggles against its legs.
        let wriggle = 0.07 * step.sin() * kicks;
        if self.by_head() {
            p.lean.z = self.limp + wriggle;
            p.head.z = -self.limp;
        } else {
            p.head.z = self.limp + wriggle;
        }
        if self.region == Region::Beak {
            p.head.x += 0.35;
        }
        if self.teeth {
            // All of its weight is on its neck.
            p.squash = 1.0 + 0.34 * self.long;
            p.crane.y += 0.03 + 0.15 * self.long;
        }
        let trunk = self.roll + p.lean.z;
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            // Legs run in the air; else they hang with their toes down, and swing after the body.
            let run = (step + i as f32 * PI).sin();
            let back = (step + i as f32 * PI).cos();
            // (Always below the belly: higher up, only its toes would look out of it. But never far below, or a foot whose toes
            // point down comes off it; least of all the free one, when it hangs by the other.)
            let low = lerp(-0.05, -0.06 + 0.025 * run, kicks) + if self.arm.y > 0.0 { 0.03 } else { 0.0 };
            p.foot[i].at = Vec3::new(side * 0.02 - self.bends * 0.008 + 0.03 * back * kicks, low, 0.03 + (0.02 + 0.09 * run) * kicks);
            p.foot[i].pitch = lerp(-0.70, -0.50 + 0.50 * run, kicks);
            p.foot[i].yaw = lerp(0.05, 0.35 + 0.25 * back, kicks);
            // Wings hang down too, wherever down is. They beat out of time when it struggles, and spread when it flies.
            let down = (-trunk * side).clamp(-0.05, 2.5) + 0.12;
            let beat = (t * TAU * 5.3 + i as f32 * 2.2).sin();
            p.wing[i].raise = lerp(lerp(down, 1.05 + 0.75 * beat, kicks), 1.25 + 0.25 * beat, fast);
            p.wing[i].swing = 0.35 * (t * TAU * 5.3 + i as f32 * 2.2).cos() * kicks;
        }
        match self.region {
            Region::WingL => p.wing[0] = Wing { raise: WING, ..Wing::default() },
            Region::WingR => p.wing[1] = Wing { raise: WING, ..Wing::default() },
            Region::FootL => p.foot[0] = Foot { pitch: FOOT, ..Foot::default() },
            Region::FootR => p.foot[1] = Foot { pitch: FOOT, ..Foot::default() },
            _ => {}
        }
        // The hand is up there, or down there when it hangs by a foot.
        let up = if self.arm.y > 0.0 { -0.8 } else { 0.8 };
        let tired = smooth(2.3, 3.0, t);
        p.face = if self.dizzy > 1.0 {
            mien::dizzy(t)
        } else if fast > 0.5 {
            mien::LAUGH
        } else if t < 0.5 {
            // Round eyes: at the hand, then all the way down, then at whoever does this. Not so bad, up here.
            ROUND.looking(0.0, up)
        } else if t < 1.25 {
            ROUND.looking(0.25, -up)
        } else {
            ROUND.mix(&mien::SMILE, smooth(1.25, 1.7, t) * 0.6).mix(&mien::RESIGNED, tired)
        }.face;
        p.beak = if t < 0.30 { 0.65 * smooth(0.0, 0.05, t) } else { lerp(0.24, 0.03, tired).max(0.75 * fast) };
        c.soft.wry = lerp(1.0, 0.55, tired) * smooth(0.12, 0.30, t) * (1.0 - fast);
        if self.region == Region::Beak {
            // Not a word gets out, and it squints at the fingers.
            (p.beak, p.face.tongue, c.soft.wry) = (0.0, 0.0, 0.0);
            (p.face.look, p.face.cross) = ([p.face.look[0] * tired, lerp(-0.6, p.face.look[1], tired)], 2.0 * (1.0 - tired));
            c.soft.puff = protest(t);
        }
        p.curious = 0.0;
        if self.dizzy > 1.0 {
            p.head.z += (c.t * 9.0).sin() * 0.06;
        }
    }

    /// The fingers have opened.
    fn fall(&mut self, c: &mut Ctx, side: Option<f32>) {
        self.v = self.v.clamp_length_max(if self.teeth { 15.0 } else { 26.0 });
        let speed = self.v.length();
        // It lands on its feet, whichever way round is nearer; turning fast, it goes on that way.
        let whole = self.roll.signum() * TAU;
        let on = self.roll.abs() > 0.9 && self.spin * self.roll > 0.0 && self.spin.abs() > 5.0 || self.roll.abs() > 2.9;
        let to = if on { whole } else { 0.0 };
        // Not below the lower edge of the screen.
        let high = (self.up + ((floor(c) - c.spot.y) / c.unit).min(0.0)).max(0.05);
        self.phase = Phase::Falls { from: self.roll, to, len: 0.255 * high.sqrt() + 0.24 * (to - self.roll).abs() / PI + 0.010 * speed, high };
        self.t = 0.0;
        // With a sign for people in its wings it stays where they can read it.
        self.side = side.filter(|_| speed < 5.0 && c.sign.is_none());
        self.totter = if self.v.x.abs() > 0.5 { self.v.x.signum() } else { -self.roll.signum() };
        c.walk.y += high - self.up;
        if self.region == Region::Beak {
            c.sound(Sound::Burst, 1.0, 1.0);
        }
    }

    /// Ran into the edge of the screens: flat on that side, and off again.
    fn bump(&mut self, c: &mut Ctx) {
        for i in 0..2 {
            let back = if i == 0 { c.wall.x } else { -c.wall.y };
            let v = self.v[i];
            if back * v >= 0.0 {
                continue;
            }
            let hit = (v.abs() / 15.0).min(1.0);
            self.v[i] = -v * (0.35 + 0.25 * hit);
            self.v[1 - i] *= 0.8;
            if v.abs() < 1.5 {
                continue;
            }
            let to = if i == 0 { Vec3::X } else { Vec3::Y } * v.signum();
            self.stuck = 0.035 + 0.045 * hit;
            self.totter = -v.signum();
            let ring = Some(c.soft.slam(to * (0.25 + 0.75 * hit)));
            c.cues.push(Cue { pull: hit, ring, ..Cue::new(Sound::DuangBelly, 1.12 - 0.27 * hit, 0.30 + 0.70 * hit) });
            self.dizzy += 0.55 * hit;
            if hit > 0.55 {
                let at = Vec2::new(0.0, MIDDLE + 0.3) + Vec2::new(to.x, to.y) * 0.6;
                for _ in 0..(hit * 5.0) as usize {
                    c.fx.pop(Bit::Star, at, c.rng);
                }
                if c.settings.talk && !c.world.hush && c.rng.chance(0.33) {
                    c.tell(Say::Bumped);
                }
            }
        }
    }

    fn glide(&mut self, c: &mut Ctx, drag: f32) {
        if self.side.is_some() {
            // Going to hide at the side it may stand half outside there (`strays`), but not above or below.
            let y = c.spot.y.min(floor(c)).max(c.area.y + 2.1 * c.unit);
            c.walk.y += (y - c.spot.y) / c.unit * (1.0 - (-c.dt * 14.0).exp());
        }
        let k = (-drag * c.dt).exp();
        if self.stuck > 0.0 {
            self.stuck -= c.dt;
            return;
        }
        let way = self.v * ((1.0 - k) / drag);
        self.v *= k;
        *c.walk += Vec2::new(way.x, -way.y);
    }
}

/// As low as its feet can stand on this screen, in desktop pixels.
pub(super) fn floor(c: &Ctx) -> f32 {
    c.area.y + c.area.h - 0.1 * c.unit
}

/// How far the held wing is raised, and the held foot pointed, towards the hand.
const WING: f32 = 1.75;
const FOOT: f32 = -1.25;
/// It falls fast: so many seconds after that a tap is still meant for it in the air.
const JUST: f32 = 0.32;

impl Act for Carry {
    fn name(&self) -> &'static str {
        if self.phase == Phase::Hangs { "carry" } else { "drop" }
    }
    fn strays(&self) -> bool {
        self.phase == Phase::Hangs || self.side.is_some()
    }
    fn tossed(&self) -> bool {
        self.side.is_none() && (matches!(self.phase, Phase::Falls { .. }) || self.phase == Phase::Stands && self.t < JUST)
    }
    fn room(&self) -> Room {
        Room { left: 2.2, right: 2.2, up: 3.72, down: 1.03 }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn crown(&self, p: &Pose) -> f32 {
        // Above whatever is on top just now: head, feet, or the spot it hangs by.
        let up = p.roll.cos();
        let top = MIDDLE + p.at.y + (0.45 * up + 0.75).max(0.2 - 0.8 * up);
        // It is longer than its pose says.
        if self.phase == Phase::Hangs { top.max(Rig::place(p, self.pin).y + 0.2) + 0.3 } else { top }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.go(c, c.hand.hold.filter(|h| h.lifted))
    }
}

impl Carry {
    /// One step, hanging on this.
    pub(crate) fn go(&mut self, c: &mut Ctx, held: Option<Hold>) -> Flow {
        self.t += c.dt;
        match (self.phase, held) {
            (Phase::Hangs, None) if self.teeth => self.fall(c, None),
            // At the very top it stays there.
            (Phase::Hangs, None) if c.hand.roof && self.v.length() < ceiling::SLOW => return Flow::Then(Box::new(ceiling::Ceiling::new(Some(self.roll)))),
            (Phase::Hangs, None) => {
                // Thrown up it comes down again, slowly enough for a finger.
                if let Some(k) = c.hand.ledge.is_none().then(|| Keepy::thrown(self.v, &c.plain, c)).flatten() {
                    return Flow::Then(Box::new(k));
                }
                // Let go too high up it does not stay there.
                let hides = c.hand.ledge.is_some() && self.v.length() < 5.0;
                if let Some(d) = if hides { None } else { Descend::from(self.v, c) } {
                    return Flow::Then(Box::new(d));
                }
                self.fall(c, c.hand.ledge);
            }
            // Caught again in the air.
            (Phase::Falls { .. } | Phase::Stands, Some(h)) => {
                self.roll = wrap(self.roll);
                self.hang(h);
            }
            _ => {}
        }
        match self.phase {
            Phase::Hangs => {
                let Some(h) = held else { return Flow::Stay };
                // On the desktop, a duck unit is so many pixels: seen from the spot it stands on, y down.
                let cam = Cam::new(0.0, 0.0, 1.0, TILT);
                let pin = |p: &Pose, c: &Ctx, pin: Vec3| cam.at(Rig::drawn(p, c.soft, pin));
                if self.to.is_none() {
                    // It begins where it is, whatever it was doing: behind the edge of the screen it leans far over.
                    let off = (c.spot - h.to) / c.unit + pin(&c.was, c, self.pin);
                    self.off = Vec2::new(off.x, -off.y);
                }
                self.swing(h.to, c);
                glide(&mut self.up, HIGH.0 + HIGH.1 * (0.5 - 0.5 * self.roll.cos()), 0.07, c.dt);
                let mut p = Pose::default();
                self.dangle(&mut p, c);
                let at = Vec2::new(self.off.x, -self.off.y) - pin(&p, c, self.pin);
                *c.walk = (h.to - c.spot) / c.unit + at;
                *c.pose = p;
                // All of it is drawn out towards the fingers, by its weight and by every jerk of the hand.
                let way = -Vec2::from_angle(self.roll).rotate(self.arm).normalize();
                let hard = -self.off.dot(way) / (WEIGHT * flesh(self.region).reach);
                c.soft.hang = Some((way.extend(0.0), hard.clamp(-0.9, 1.25)));
                if let Some(p) = c.soft.held() {
                    p.hangs = Some(self.off);
                }
                let (now, before) = (self.t, self.t - c.dt);
                let at = |t: f32| now >= t && before < t;
                if self.region == Region::Beak {
                    if at(SPEAKS) || at(SPEAKS + PROTEST) {
                        c.sound(Sound::Muffled, 1.05, 0.7);
                    }
                } else if at(0.05) {
                    c.sound(Sound::Surprise, 1.0, 0.65);
                } else if at(2.9) {
                    c.sound(Sound::Sigh, 1.0, 0.45);
                }
                // Held by its beak it does not get a word out. What it is just saying it says to the end.
                if at(0.05) && self.region != Region::Beak && c.settings.talk && !c.world.hush && c.rng.chance(0.25) && c.bubble.words().is_none() {
                    c.tell(Say::Lifted);
                }
            }
            Phase::Falls { from, to, len, high } => {
                self.bump(c);
                self.glide(c, 1.6);
                let u = (self.t / len).min(1.0);
                let hop = 0.015 * self.v.length().min(14.0);
                let p = &mut *c.pose;
                p.pivot = MIDDLE;
                p.at.y = high * (1.0 - u * u) + hop * 4.0 * u * (1.0 - u);
                self.up = p.at.y;
                self.roll = lerp(from, to, u * (2.0 - u) * 0.5 + u * 0.5);
                p.roll = self.roll;
                p.life = 0.3;
                for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
                    // Wings out, feet reach for the ground.
                    p.wing[i].raise = 1.1 + 0.5 * (self.t * TAU * 9.0).sin();
                    p.foot[i].at = Vec3::new(0.03 * side, -0.05 * u, 0.02);
                    p.foot[i].pitch = -0.5 + 0.7 * u;
                }
                p.face = ROUND.looking(0.0, -0.9).face;
                p.beak = if self.region == Region::Beak { mouth(Sound::Burst, self.t) } else { 0.35 };
                if u >= 1.0 {
                    let fast = (self.v.length() / 12.0).min(1.0);
                    (self.phase, self.t, self.roll, self.spin, self.up) = (Phase::Stands, 0.0, 0.0, 0.0, 0.0);
                    (self.limp, self.bends) = (0.0, 0.0);
                    self.stood = self.dizzy < 0.9 && fast < 0.9;
                    p.roll = 0.0;
                    p.at.y = 0.0;
                    c.soft.bounce(-2.9 - 1.3 * fast);
                    c.soft.shake(Vec3::new(0.0, -1.8, 0.0));
                    c.sound(Sound::Thud, 1.05 - 0.15 * fast, 0.55 + 0.35 * fast);
                    for x in [-0.45, 0.45] {
                        c.fx.pop(Bit::Puff, Vec2::new(x, 0.08), c.rng);
                    }
                    // (Not on its way behind the edge: it is gone before anybody has read that.)
                    if self.side.is_none() && !self.teeth && c.settings.talk && !c.world.hush && c.rng.chance(0.20) && c.bubble.words().is_none() {
                        c.tell(Say::Landed);
                    }
                }
            }
            Phase::Stands => {
                self.bump(c);
                self.glide(c, 7.0);
                self.land(c);
                if self.teeth {
                    // (It goes home by itself: nobody has put it here.)
                    return if self.t > if self.dizzy > 0.9 { 1.5 } else { 0.38 } && self.v.length() < 0.5 { Flow::Done } else { Flow::Stay };
                }
                // From now on it lives here.
                *c.home = c.spot + Vec2::new(c.walk.x, c.walk.y) * c.unit;
                if let Some(side) = self.side.filter(|_| self.t > 0.30) {
                    return Flow::Then(Box::new(Edge::new(side)));
                }
                if self.t > if self.dizzy > 0.9 { 2.2 } else { 1.05 } && self.v.length() < 0.1 {
                    return sign::score(c, self.stood).map_or(Flow::Done, Flow::Then);
                }
            }
        }
        Flow::Stay
    }
}

impl Carry {
    /// On its feet again: squashed, up again, and it totters twice to and fro.
    fn land(&mut self, c: &mut Ctx) {
        let t = self.t;
        let p = &mut *c.pose;
        let giddy = self.dizzy > 0.9;
        let (hz, fade, much) = if giddy { (1.1, 1.0, 0.16) } else { (2.1, 4.2, 0.13) };
        let sway = self.totter * much * (t * TAU * hz).sin() * (-t * fade).exp();
        p.lean.z = -sway;
        p.head.z = sway * 0.55;
        p.hips.x = sway * 0.12;
        // The other foot comes off the ground a little each time.
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            p.foot[i].at.y = (-sway * side - 0.03).max(0.0) * 0.8;
            p.foot[i].yaw = 0.15;
            p.wing[i].raise = 1.25 * smooth(0.45, 0.10, t) + (0.25 + (-sway * side) * 2.0) * smooth(1.0, 0.4, t);
        }
        let phew = smooth(0.34, 0.50, t) * smooth(1.0, 0.75, t);
        p.face = if t < 0.20 {
            mien::TICKLED.strong(0.6)
        } else if giddy && t < 1.8 {
            mien::dizzy(t)
        } else {
            // Phew.
            mien::SMILE.mix(&mien::BLISS, phew)
        }.face;
        p.beak = 0.22 * phew;
        glide(&mut self.dizzy, 0.0, 6.0, c.dt);
    }
}
