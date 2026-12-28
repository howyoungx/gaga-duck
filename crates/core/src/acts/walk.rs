//! Waddles over the desktop. A foot that stands is nailed to the desktop; the body rolls over it.
//!
//! Other acts walk in one of two ways:
//! * `Walk` is an act of its own: `Box::new(Walk::to(place).gait(RUN).then(next))` goes there, turns to us, wags its
//!   tail, and goes over into `next`.
//! * `Legs` are for an act that does more than walk, or whose goal moves. Keep them in the act, and call
//!   `self.legs.go(c, Some(place), CALM)` in every step with the place it should go to now (None: stop after this step).
//!   That moves the duck and writes its whole pose; put your own things on top of `c.pose` afterwards.
//!
//! Places are desktop pixels. Keep the way nearly level: the camera sees the ground from the side, a steep way looks
//! like flying.
use super::gesture::pose;
use super::{Act, Ctx, Flow};
use crate::look::{self, ANKLE, HIP, NODES};
use crate::mood::Band;
use crate::pet::{Pet, BESIDE};
use crate::pose::{Foot, Pose};
use crate::rig::{astride, Cam, Rig, TILT};
use crate::soft::{Node, Spring};
use crate::util::{glide, lerp, smooth, Rng};
use glam::{EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How it walks. Lengths are duck units, angles radians, times seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    /// Steps a second, and how long one is.
    pub hz: f32,
    pub step: f32,
    /// How long a foot is in the air, and how high it goes. A duck swings its feet equally fast at any speed; walking
    /// slowly it only stands longer.
    pub air: f32,
    pub lift: f32,
    /// How far the body rolls over the foot that stands, and how far it goes up and down.
    pub roll: f32,
    pub bob: f32,
    /// 0 goes evenly like a cart, 1 stops at every step.
    pub surge: f32,
    /// Leans forward; holds its head up, or lets it hang (-).
    pub lean: f32,
    pub head: f32,
    /// Wings: how far out, how far back, how much they flap along.
    pub wing: f32,
    pub back: f32,
    pub flap: f32,
}
pub const LOW: Gait =
    Gait { hz: 1.7, step: 0.24, air: 0.30, lift: 0.05, roll: 0.10, bob: 0.03, surge: 0.45, lean: 0.06, head: -0.16, wing: 0.0, back: 0.0, flap: 0.0 };
pub const CALM: Gait =
    Gait { hz: 2.4, step: 0.30, air: 0.21, lift: 0.10, roll: 0.16, bob: 0.05, surge: 0.22, lean: 0.05, head: 0.03, wing: 0.08, back: 0.0, flap: 0.07 };
pub const HAPPY: Gait =
    Gait { hz: 3.0, step: 0.33, air: 0.18, lift: 0.13, roll: 0.21, bob: 0.065, surge: 0.15, lean: 0.03, head: 0.08, wing: 0.22, back: 0.1, flap: 0.18 };
pub const RUN: Gait =
    Gait { hz: 4.6, step: 0.42, air: 0.195, lift: 0.11, roll: 0.12, bob: 0.04, surge: 0.05, lean: 0.26, head: 0.12, wing: 0.50, back: 1.15, flap: 0.30 };

impl Gait {
    /// Goes over into another one, not from one step to the next.
    fn turn_into(&mut self, o: Gait, k: f32) {
        let s = self;
        for (a, b) in [
            (&mut s.hz, o.hz),
            (&mut s.step, o.step),
            (&mut s.air, o.air),
            (&mut s.lift, o.lift),
            (&mut s.roll, o.roll),
            (&mut s.bob, o.bob),
            (&mut s.surge, o.surge),
            (&mut s.lean, o.lean),
            (&mut s.head, o.head),
            (&mut s.wing, o.wing),
            (&mut s.back, o.back),
            (&mut s.flap, o.flap),
        ] {
            *a += (b - *a) * k;
        }
    }
    fn speed(&self) -> f32 {
        self.hz * self.step
    }
    /// How fast it goes that way. Up or down the picture it takes half steps: its legs are short, and there one sees all
    /// of them.
    fn cruise(&self, dir: Vec2) -> f32 {
        self.speed() * (1.0 - 0.5 * dir.y * dir.y)
    }
}

/// How far it turns to the side it goes: the bill shows in the outline, and both eyes are still seen.
const SIDE: f32 = 0.98;
/// Toes out, as ducks have them.
const TOES: f32 = 0.20;
/// Turned to the side, half of the roll goes away from us and is lost. So much of it is played in the plane of the picture.
const SHOWN: f32 = 0.45;

/// The ball of a foot: where it is on the desktop, how near to us, and where the toes point.
#[derive(Clone, Copy, Debug, Default)]
struct Sole {
    at: Vec2,
    z: f32,
    yaw: f32,
}

/// Where a foot was put down just now: for wet footprints. `foot`: 0 the one on the right of the picture.
#[derive(Clone, Copy, Debug)]
pub struct Print {
    pub at: Vec2,
    pub yaw: f32,
    pub foot: usize,
}

/// How far it has got. See `Legs::go`.
#[derive(Clone, Copy, Debug)]
pub struct Stride {
    /// Duck units still to go.
    pub left: f32,
    /// Seconds since it has arrived, or had to stop. 0: it is on its way.
    pub there: f32,
    /// It has arrived, is turned as it should be, and both feet are where they belong.
    pub still: bool,
    pub print: Option<Print>,
}

/// Which foot goes: this one, or both (it hops).
const BOTH: usize = 2;

pub struct Legs {
    /// Which way it looks when it has arrived: 0 at us, 1 to the right of the picture, -1 to the left.
    pub turned: f32,
    gait: Gait,
    /// Where it left the duck; if that is somewhere else now, somebody has moved it, and its feet with it. (Not if it is a
    /// little only: the edge of the screen pushes it back while it walks against it.)
    spot: Option<Vec2>,
    /// Duck units a second over the desktop, y down.
    v: Vec2,
    yaw: f32,
    spin: f32,
    /// Where the body is to turn.
    face: f32,
    sole: [Sole; 2],
    /// How far a foot has swung, 1: it stands. How far its heel is up (radians).
    swung: [f32; 2],
    heel: [f32; 2],
    /// The step it is in: which foot goes, steps a second, for which part of the step it is in the air, and how far
    /// from the middle between two steps (0) to the next (1).
    foot: usize,
    hz: f32,
    air: f32,
    x: f32,
    steps: bool,
    /// So many more steps until it hops for joy.
    hop: u32,
    /// Seconds since it set off, and since it stands there; how far it was when it set off.
    t: f32,
    there: f32,
    far: f32,
    /// A place behind the edge of the screen, and for how long it has tried to get there.
    shut: Option<Vec2>,
    push: f32,
    /// How much it is walking, 0 to 1.
    much: f32,
    /// Its weight: how far the top of the body is thrown to the right of the picture, and how fast; and the speed over the
    /// desktop that did it, without the surge of every single step.
    flop: f32,
    flop_v: f32,
    even: f32,
    /// What follows a moment later: twist of the body, wag of the tail, head.
    twist: f32,
    wag: f32,
    lead: f32,
    level: Vec3,
    /// Height of the duck's wobble in the last step.
    wobble: f32,
    /// The lower rim of its belly, on the duck at rest.
    rim: [Vec3; 8],
}

impl Default for Legs {
    fn default() -> Self {
        Legs::new()
    }
}

impl Legs {
    pub fn new() -> Self {
        Legs {
            turned: 0.0,
            gait: CALM,
            spot: None,
            v: Vec2::ZERO,
            yaw: 0.0,
            spin: 0.0,
            face: 0.0,
            sole: [Sole::default(); 2],
            swung: [1.0; 2],
            heel: [0.0; 2],
            foot: 0,
            hz: 1.0,
            air: 0.5,
            x: 0.0,
            steps: false,
            hop: 4,
            t: 0.0,
            there: 0.0,
            far: 0.0,
            shut: None,
            push: 0.0,
            much: 0.0,
            flop: 0.0,
            flop_v: 0.0,
            even: 0.0,
            twist: 0.0,
            wag: 0.0,
            lead: 0.0,
            level: Vec3::ZERO,
            wobble: 0.0,
            rim: rim(),
        }
    }

    /// Before the first step: it has been on its way for so many seconds already, and just comes along here.
    fn comes(&mut self, c: &mut Ctx, to: Vec2, gait: Gait, secs: f32) {
        let mut spot = c.spot;
        self.gait = gait;
        self.sole = [0, 1].map(|i| belongs(i, spot, c.unit, self.yaw, 0.0));
        for _ in 0..(secs * 100.0) as usize {
            // Always as far to go as from here: it does not brake.
            let to = to + spot - c.spot;
            self.advance(0.01, &mut spot, c.unit, Some(to), gait, c.rng);
        }
        for q in &mut self.sole {
            q.at += c.spot - spot;
        }
        self.spot = Some(c.spot);
    }

    /// The floor glides away under it by so many pixels, and takes it along.
    pub(super) fn along(&mut self, by: Vec2) {
        for q in &mut self.sole { q.at += by }
        if let Some(s) = &mut self.spot { *s += by }
    }

    /// One moment on the way to `to` (desktop pixels; it may be another place in every step). None: it puts down the foot
    /// that is in the air, stops and turns as `turned` says. Moves the duck and writes its whole pose.
    pub fn go(&mut self, c: &mut Ctx, to: Option<Vec2>, gait: Gait) -> Stride {
        let unit = c.unit;
        match self.spot {
            None => {
                self.gait = gait;
                self.sole = [0, 1].map(|i| belongs(i, c.spot, unit, self.yaw, 0.0));
            }
            Some(s) if s.distance(c.spot) > 0.06 * unit => {
                for q in &mut self.sole {
                    q.at += c.spot - s;
                }
            }
            _ => {}
        }
        // The edge of the screen does not let it through: here is as good as there.
        let blocked = to.is_some_and(|to| c.wall.x * (to.x - c.spot.x) < -0.02 || c.wall.y * (to.y - c.spot.y) < -0.02);
        self.push = if blocked { self.push + c.dt } else { 0.0 };
        if self.push > 0.12 {
            self.shut = to;
        }
        let to = to.filter(|to| self.shut.is_none_or(|s| s.distance(*to) > 0.3 * unit));
        if to.is_some() {
            self.shut = None;
        }
        let mut spot = c.spot;
        let mut print = None;
        let n = (c.dt * 100.0).ceil().max(1.0);
        for _ in 0..n as usize {
            if let Some(q) = self.advance(c.dt / n, &mut spot, unit, to, gait, c.rng) {
                // It plumps down: that runs through the whole body.
                let hard = if self.foot == BOTH { 0.9 } else { 0.30 * lerp(0.5, 1.0, self.much) };
                c.soft.bounce(-hard);
                c.soft.kick(Node::Belly, Vec3::new(0.0, -1.5 * hard, 0.0));
                c.soft.kick(Node::Butt, Vec3::new(0.0, -hard, 0.0));
                print = Some(q);
            }
        }
        *c.walk += (spot - c.spot) / unit;
        self.spot = Some(spot);
        self.dress(c, spot);
        let left = to.map_or(0.0, |to| to.distance(spot) / unit);
        let there = if self.v == Vec2::ZERO { self.there } else { 0.0 };
        let still = there > 0.0 && !self.steps && self.swung == [1.0; 2] && (self.yaw - self.turned * SIDE).abs() < 0.03 && self.much < 0.05;
        Stride { left, there, still, print }
    }

    fn advance(&mut self, h: f32, spot: &mut Vec2, unit: f32, to: Option<Vec2>, gait: Gait, rng: &mut Rng) -> Option<Print> {
        self.gait.turn_into(gait, 1.0 - (-h / 0.10).exp());
        let g = self.gait;
        let way = to.map_or(Vec2::ZERO, |to| (to - *spot) / unit);
        let left = way.length();
        let go = left > 0.004;
        let dir = if go { way / left } else { Vec2::ZERO };
        let cruise = g.cruise(dir);
        if go {
            if self.there > 0.0 {
                (self.t, self.there, self.far) = (0.0, 0.0, 0.0);
            }
            self.t += h;
            self.far = self.far.max(left);
        } else if self.v == Vec2::ZERO {
            self.there += h;
        }

        // First it looks there, then the body turns, then the feet go. Standing again, it first gets its balance.
        if go && self.t > 0.30 / g.hz {
            // To a place right beside it, it shuffles sideways.
            let much = lerp(0.45, 1.0, smooth(0.25, 0.9, self.far)) * (1.0 - 0.4 * dir.y.max(0.0) - 0.8 * dir.y.min(0.0));
            self.face = dir.x.signum() * SIDE * much;
        } else if self.there > 0.22 {
            self.face = self.turned * SIDE;
        }
        let w = 5.0 + 2.0 * g.hz;
        self.spin = (self.spin + ((self.face - self.yaw) * w * w - 2.0 * w * self.spin) * h).clamp(-5.0, 5.0);
        self.yaw += self.spin * h;

        // It goes as fast as it is turned there, a little faster on every step, and brakes in time.
        let brake = cruise / 0.38;
        let turned = if go { smooth(0.25, 0.85, self.yaw * dir.x.signum() / self.face.abs().max(0.3)) } else { 0.0 };
        let pulse = 1.0 + g.surge * (TAU * (self.x - 0.62)).cos() * self.much;
        // And no foot is left behind: the body waits for it, sooner if it does not point there yet.
        let trails = |i: usize| {
            let (sin, _) = self.sole[i].yaw.sin_cos();
            let ankle = (*spot - self.sole[i].at) / unit + Vec2::X * (Quat::from_rotation_y(self.sole[i].yaw) * ball(i)).x;
            if self.swung[i] < 1.0 { 0.0 } else { ankle.dot(dir) + 0.14 * (1.0 - sin * dir.x) }
        };
        let waits = smooth(0.44, 0.32, trails(0).max(trails(1)));
        let want = dir * (cruise * pulse * turned * waits).min((2.0 * brake * left).sqrt());
        let dv = (want - self.v).clamp_length_max(h * if go { 1.6 * brake } else { brake });
        self.v += dv;
        let d = self.v * h;
        if go && d.length() >= left {
            *spot = to.unwrap_or(*spot);
            self.v = Vec2::ZERO;
        } else {
            *spot += d * unit;
        }
        let even = self.v.x / pulse;
        let push = (even - self.even) / h.max(1e-5);
        let k = TAU * 2.1;
        self.flop_v += (-self.flop * k * k - self.flop_v * 2.0 * 0.32 * k - 9.0 * push / (1.0 + 0.12 * push.abs())) * h;
        self.flop += self.flop_v * h;
        self.even = even;

        let print = self.stride(h, *spot, unit, dir, left, go, rng);
        let pace = if self.steps { lerp(0.55, 1.0, (self.v.length() / cruise).min(1.0)) } else { 0.0 };
        glide(&mut self.much, pace, 0.06, h);
        print
    }

    /// The feet: one after the other, as long as it goes or one of them stands badly.
    fn stride(&mut self, h: f32, spot: Vec2, unit: f32, dir: Vec2, left: f32, go: bool, rng: &mut Rng) -> Option<Print> {
        let g = self.gait;
        let goes = if go { 1.0 } else { 0.0 };
        let speed = self.v.length();
        let walks = speed > 0.05 * g.speed() || go && self.t > 0.30 / g.hz;
        let turn = self.face - self.yaw;
        let bad = |s: &Self, i: usize| {
            let (a, b) = (s.sole[i], belongs(i, spot, unit, s.face, goes));
            a.at.distance(b.at) / unit + (a.yaw - b.yaw).abs() * 0.25
        };
        if !self.steps {
            let worse = (bad(self, 1) > bad(self, 0)) as usize;
            if !walks && bad(self, worse) < 0.03 {
                return None;
            }
            // The foot on the side it turns to opens the way; the other one would stumble over it. The body leans the
            // other way before that: that is how one sees that it is about to go.
            self.foot = if turn.abs() > 0.25 { (turn < 0.0) as usize } else if walks { (dir.x < 0.0) as usize } else { worse };
            self.start(g.hz * 0.85, walks);
        }
        self.x += self.hz * h;
        let (a, b) = (0.5 - self.air * 0.5, 0.5 + self.air * 0.5);
        let moves = |i: usize, foot: usize| foot == i || foot == BOTH;
        let mut print = None;
        for i in 0..2 {
            if !moves(i, self.foot) || self.x < a || self.x >= b && self.swung[i] >= 1.0 {
                continue;
            }
            let was = if self.swung[i] < 1.0 { smooth(0.0, 1.0, self.swung[i]) } else { 0.0 };
            let q = ((self.x - a) / (b - a)).min(1.0);
            // It is put down where the body will be over it in the middle of the time it stands. But no further down the
            // picture than the body has got by then: nothing would hide there that its leg is too short for that.
            let stands = if self.foot == BOTH { 0.7 } else { 2.0 - self.air } / self.hz;
            let v = if go { self.v.lerp(dir * g.cruise(dir), 0.6) } else { self.v * 0.5 };
            let stop = if go { left } else { speed * speed / (2.0 * g.speed() / 0.38) };
            let rest = (b - self.x).max(0.0) / self.hz;
            let ahead = Vec2::new(0.5 * stands + rest, if v.y > 0.0 { 0.5 * rest } else { 0.5 * stands + rest });
            let on = (v * ahead).clamp_length_max(stop);
            let goal = belongs(i, spot + on * unit, unit, self.yaw + turn.clamp(-1.3, 1.3), goes);
            // It goes on from where it is: whatever it wants all of a sudden, the foot does not jump.
            let (f, e) = (self.sole[i], ((smooth(0.0, 1.0, q) - was) / (1.0 - was).max(1e-4)).min(1.0));
            self.sole[i] = Sole { at: f.at.lerp(goal.at, e), z: lerp(f.z, goal.z, e), yaw: lerp(f.yaw, goal.yaw, e) };
            self.swung[i] = q;
            if q >= 1.0 {
                print = Some(Print { at: goal.at, yaw: goal.yaw, foot: i });
            }
        }
        // On tiptoe before it leaves the ground.
        for i in 0..2 {
            if self.swung[i] >= 1.0 {
                let until = match (moves(i, self.foot), self.x < a) {
                    (true, true) => a - self.x,
                    (true, false) => 2.0 - self.x + a,
                    _ => 1.0 - self.x + a,
                };
                self.heel[i] = 0.62 * smooth(0.17, 0.0, until / self.hz) * (speed / g.speed()).min(1.0);
            }
        }
        if self.x >= 1.0 {
            let last = self.foot;
            let other = if last == BOTH { rng.below(2) } else { 1 - last };
            if walks || bad(self, other) > 0.03 {
                self.x -= 1.0;
                self.foot = other;
                self.start(if walks { g.hz * lerp(0.8, 1.0, (speed / g.speed()).min(1.0)) } else { g.hz.max(2.2) + 0.8 }, walks);
                // For joy.
                self.hop = self.hop.saturating_sub(1);
                if self.hop == 0 && go && left > 0.9 && g.flap > 0.12 && g.back < 0.5 {
                    (self.foot, self.air, self.hz) = (BOTH, 0.62, 2.3);
                    self.hop = 5 + rng.below(6) as u32;
                }
            } else {
                (self.steps, self.x) = (false, 1.0);
            }
        }
        print
    }

    /// Another step begins.
    fn start(&mut self, hz: f32, walks: bool) {
        if !self.steps {
            self.x = 0.0;
        }
        self.steps = true;
        self.hz = hz;
        self.air = (if walks { self.gait.air } else { self.gait.air.min(0.19) } * hz).min(0.92);
    }

    fn dress(&mut self, c: &mut Ctx, spot: Vec2) {
        let (g, dt, m) = (self.gait, c.dt, self.much);
        let (s, k) = self.yaw.sin_cos();
        let speed = (self.v.length() / g.speed()).min(1.0);
        // Over the foot on the right of the picture (1), on the left (-1); high in the middle of a step.
        let side = [-1.0, 1.0, 0.0][self.foot];
        let over = side * (PI * self.x).sin().max(0.0).powf(0.8) * m;
        let up = 0.5 - 0.5 * (TAU * self.x).cos();
        glide(&mut self.twist, -side * (PI * self.x).cos() * m, 0.025, dt);
        glide(&mut self.wag, -over, 0.05, dt);
        let p = &mut *c.pose;
        p.yaw = self.yaw;
        // A hop: down, up, and down on both feet.
        let (hop, q) = (self.foot == BOTH, self.swung[0].min(self.swung[1]));
        let fly = if hop && q < 1.0 { 4.0 * q * (1.0 - q) } else { 0.0 };
        let crouch = if hop && q >= 1.0 && self.x < 0.5 { smooth(0.0, 0.19, self.x) } else { 0.0 };
        p.at.y = 0.20 * fly;
        p.squash = 1.0 + 0.03 * (up - 0.5) * m * (!hop) as u8 as f32 + 0.06 * fly - 0.10 * crouch;

        // (Up or down the picture its steps are small ones.)
        let steep = self.v.y * self.v.y / self.v.length_squared().max(1e-6);
        let roll = -g.roll * (1.0 - 0.35 * steep) * over;
        let tip = roll * SHOWN - self.flop;
        let waddle = Vec3::new(tip * s, 0.16 * self.twist, roll + tip * k);
        p.lean = waddle - Vec3::X * g.lean * speed;
        p.hips = Vec3::new(0.075 * over, g.bob * (up - 0.4) * m, 0.0);
        self.rise(p);
        // The head stays level, and nearly where it is, while the body rolls under it; a moment late.
        let e = 1.0 - (-dt / 0.03).exp();
        self.level += (waddle - self.level) * e;
        p.crane = Vec3::new(0.32 * self.level.z, 0.3 * g.head.min(0.0) * speed, 0.32 * self.level.x);
        let look = if self.t > 0.0 && self.there <= 0.0 { self.face_goal() } else { self.turned * SIDE };
        glide(&mut self.lead, (look - self.yaw).clamp(-0.75, 0.75), 0.05, dt);
        p.head = Vec3::new(g.head * speed + 0.85 * g.lean * speed, 0.8 * self.lead, 0.0) - self.level * Vec3::new(0.85, 0.9, 0.85);
        p.face.look[0] = (0.9 * self.lead + 0.25 * look * speed).clamp(-0.8, 0.8);
        p.curious = 1.0 - 0.7 * m;
        p.beak = 0.10 * smooth(0.5, 0.95, g.wing) * speed;

        p.tail = Vec2::new(0.55 * self.wag, 0.8 * g.head * speed);
        // Wings fly up a little when a foot is put down, and swing against the feet. They hang down, however the body leans.
        let flap = 0.5 + 0.5 * (TAU * (self.x - 0.95)).cos();
        for (i, z) in [1.0, -1.0].into_iter().enumerate() {
            p.wing[i].raise = g.wing * speed + (0.05 + g.flap * flap) * m + (-0.6 * p.lean.z * z).max(-0.04) + 0.9 * fly;
            p.wing[i].swing = -g.back * speed + 0.16 * self.twist * z + 0.6 * g.lean * speed - 1.2 * (roll * k + tip) * s;
        }

        // The springs bend it a little more until it is drawn: that much is known already.
        let wobble = c.soft.squash;
        let tall = (p.squash + 2.0 * wobble - self.wobble).clamp(0.35, 1.8);
        self.wobble = wobble;
        for i in 0..2 {
            let q = self.swung[i];
            let (heel, high) = if q < 1.0 {
                let toe = 0.42 * lerp(0.4, 1.0, speed) * smooth(0.35, 0.75, q) * smooth(1.0, 0.86, q);
                // First it folds up behind the body.
                let peel = lerp(self.heel[i], 1.05 * speed, smooth(0.0, 0.25, q)) * smooth(0.65, 0.25, q);
                (peel - toe, g.lift * lerp(0.6, 1.0, speed) * (PI * q.powf(0.85)).sin() + 0.26 * toe.sin())
            } else {
                (self.heel[i], 0.0)
            };
            let high = high + 0.09 * heel.max(0.0).sin() + p.at.y;
            // On its way a foot is drawn in under the belly: its leg is short, one would see that it ends in the air.
            let sole = Sole { z: self.sole[i].z * (1.0 - (0.6 - 0.8 * g.lean) * (PI * q).sin().max(0.0)), ..self.sole[i] };
            p.foot[i] = plant(i, &sole, heel, high, spot, c.unit, self.yaw, p.at, tall);
        }
        // Feet that swing on by themselves would slip.
        for n in [Node::FootL, Node::FootR] {
            c.soft.nodes[n as usize] = Spring::default();
        }
    }

    /// However it leans, its belly does not come down on its feet: it gets up on its legs. (Again, after you have made it
    /// lean more.)
    pub fn rise(&self, p: &mut Pose) {
        let rest = Pose { yaw: p.yaw, squash: p.squash, size: p.size, ..Pose::default() };
        p.hips.y += (self.belly(&rest) - self.belly(p)).max(0.0);
    }
    /// How high the lowest spot of its belly is above the ground it stands on.
    pub fn belly(&self, p: &Pose) -> f32 {
        self.rim.iter().map(|q| Rig::place(p, *q).y).fold(f32::MAX, f32::min) - p.at.y
    }

    /// Where it wants to be turned while it is on its way: head and eyes know it before the body does.
    fn face_goal(&self) -> f32 {
        if self.v.x.abs() > 0.05 { self.v.x.signum() * SIDE } else { self.face }
    }
}

fn stage() -> Cam {
    Cam::new(0.0, 0.0, 1.0, TILT)
}
/// All around its belly, where the flat bottom turns up into its sides.
fn rim() -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let (z, x) = (TAU * i as f32 / 8.0).sin_cos();
        let out = Vec3::new(x, -0.55, z).normalize();
        // Out of the middle of the duck until the skin is reached.
        (0..24).fold(HIP + Vec3::Y * 0.1, |p, _| p - out * look::skin(p))
    })
}
/// The right foot of the picture, and its mirror image.
fn mirrored(i: usize, v: Vec3) -> Vec3 {
    Vec3::new([v.x, -v.x][i], v.y, v.z)
}
/// From the ankle to the ground under the ball of the foot.
fn ball(i: usize) -> Vec3 {
    let b = NODES[Node::FootL as usize].0;
    mirrored(i, Vec3::new(b.x, 0.0, b.z) - ANKLE)
}

/// Where a foot belongs when the body stands at `spot`, turned to `yaw`.
/// `goes`: how much it is on its way (0 to 1): then its feet pass each other along the way, though it looks half at us.
fn belongs(i: usize, spot: Vec2, unit: f32, yaw: f32, goes: f32) -> Sole {
    let toes = [TOES, -TOES][i] * goes;
    let way = lerp(yaw, yaw.signum() * PI * 0.5, 0.75 * goes * smooth(0.3, 0.9, yaw.abs()));
    let mut at = Quat::from_rotation_y(way) * mirrored(i, ANKLE) + Quat::from_rotation_y(yaw + toes) * ball(i);
    at.y = 0.0;
    let q = stage().see(at);
    Sole { at: spot + Vec2::new(q[0], q[1]) * unit, z: at.z, yaw: yaw + toes }
}

/// The pose of a foot that has its ball just there on the desktop, whatever the body over it does: `high` above the
/// ground, the heel up by `heel`; the duck stands at `spot`, its feet `at` on the stage, and is squashed to `tall`.
#[allow(clippy::too_many_arguments)]
fn plant(i: usize, s: &Sole, heel: f32, high: f32, spot: Vec2, unit: f32, yaw: f32, at: Vec2, tall: f32) -> Foot {
    // From the picture back onto the stage: every round is ten times nearer.
    let (cam, seen) = (stage(), (s.at - spot) / unit);
    let mut p = Vec3::new(seen.x, -seen.y, s.z);
    for _ in 0..5 {
        let q = cam.see(p);
        (p.x, p.y) = (p.x + seen.x - q[0], p.y + q[1] - seen.y);
        // The higher up the picture it stands, the further behind the belly: it does not come through it.
        p.z = s.z - 1.5 * (p.y - 0.04).max(0.0);
    }
    let wide = 1.0 / tall.sqrt();
    let own = Quat::from_rotation_y(-yaw) * (p + Vec3::Y * high - at.extend(0.0)) / Vec3::new(wide, tall, wide);
    let turn = Quat::from_euler(EulerRot::YXZ, s.yaw - yaw, heel, 0.0);
    // (Its feet stand where they are put, not one before the other by themselves.)
    let [ahead, out] = astride(yaw, [1.0, -1.0][i]);
    let at = Rig::just(own - mirrored(i, ANKLE) - turn * ball(i)) - Vec3::Z * ahead;
    Foot { at, pitch: -heel, yaw: mirrored(i, Vec3::X * (s.yaw - yaw)).x - out }
}

/// How it walks in this mood; None: it does not feel like it.
fn gait(b: Band) -> Option<Gait> {
    match b {
        Band::Happy => Some(HAPPY),
        Band::Calm => Some(CALM),
        Band::Low => Some(LOW),
        _ => None,
    }
}

/// Duck units from where it begins, y down; or a place on the desktop (pixels); or so far from its home, in widths of the
/// screen.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    By(Vec2),
    To(Vec2),
    Home(Vec2),
}
impl Goal {
    /// The place that is meant, from now on for good. Its home may move while it is on its way (a page gets lower, or a
    /// telephone is turned round): then this place has moved, too.
    fn settle(&mut self, c: &Ctx) -> Vec2 {
        let to = match *self {
            Goal::By(by) => c.spot + by * c.unit,
            Goal::To(to) => to,
            Goal::Home(off) => return *c.home + off * c.area.w,
        };
        *self = Goal::Home((to - *c.home) / c.area.w);
        to
    }
}

/// Seconds it stands there before it does anything else.
const REST: f32 = 1.4;

/// Goes to a place, and stands there for a moment. While people type it stands still, and goes on afterwards.
/// A scene may borrow it and call `step` itself: it moves `c.walk` and writes the pose. If `c.t` is ahead in the first
/// step, it has been walking for that long already.
pub struct Walk {
    goal: Goal,
    gait: Gait,
    then: Option<Box<dyn Act>>,
    legs: Legs,
    wag: f32,
}

impl Walk {
    /// So many duck units from where it is when it begins, y down.
    pub fn by(by: Vec2) -> Self {
        Walk { goal: Goal::By(by), gait: CALM, then: None, legs: Legs::new(), wag: 0.0 }
    }
    pub fn with(by: Vec2, gait: Gait) -> Self {
        Walk::by(by).gait(gait)
    }
    /// To a place on the desktop (pixels). It stops at the edge of the screen it is on.
    pub fn to(place: Vec2) -> Self {
        Walk { goal: Goal::To(place), ..Walk::by(Vec2::ZERO) }
    }
    /// So far from its home, in widths of the screen: wherever that is by the time it gets there.
    pub fn home(off: Vec2) -> Self {
        Walk { goal: Goal::Home(off), ..Walk::by(Vec2::ZERO) }
    }
    pub fn gait(mut self, gait: Gait) -> Self {
        self.gait = gait;
        self
    }
    /// What it does when it has got there.
    pub fn then(mut self, next: Box<dyn Act>) -> Self {
        self.then = Some(next);
        self
    }
}

/// The nearest place to it on this screen where the duck has room (see `Pet::keep`).
pub(super) fn within(c: &Ctx, to: Vec2) -> Vec2 {
    let (a, u, s) = (c.area, c.unit, c.spot);
    let (left, right) = (a.x + BESIDE * u, a.x + a.w - BESIDE * u);
    let (top, low) = (a.y + 2.1 * u, a.y + a.h - 0.1 * u);
    Vec2::new(to.x.min(right.max(s.x)).max(left.min(s.x)), to.y.min(low.max(s.y)).max(top.min(s.y)))
}

impl Act for Walk {
    fn name(&self) -> &'static str {
        "walk"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let to = self.goal.settle(c);
        let to = within(c, to);
        if self.legs.spot.is_none() && c.t > c.dt {
            self.legs.comes(c, to, self.gait, (c.t - c.dt).min(1.5));
        }
        let s = self.legs.go(c, (!c.world.typing).then_some(to), self.gait);
        if !s.still || s.left > 0.01 || c.world.typing {
            return Flow::Stay;
        }
        // Here we are.
        self.wag += c.dt;
        if self.gait.head > 0.0 {
            let legs = *c.pose;
            pose("wag", c.pose, self.wag, 1.0);
            c.pose.foot = legs.foot;
            if self.wag < 0.8 {
                return Flow::Stay;
            }
        }
        if s.there < REST {
            return Flow::Stay;
        }
        self.then.take().map_or(Flow::Done, Flow::Then)
    }
}

/// What it does out there, one thing after the other: it nibbles at something, looks up at something, or only looks round.
const FINDS: [&[&str]; 5] = [&["dabble", "smack"], &["alert", "dabble"], &["lookup"], &["eyelook", "dabble"], &["dabble", "shake"]];

/// A little way out, a look at what lies there, and back to where people have put it.
pub struct Stroll {
    goal: Goal,
    gait: Gait,
    legs: Legs,
    finds: &'static [&'static str],
    /// How many of them it has done, and seconds in this one.
    n: usize,
    t: f32,
    /// Somebody comes near with the pointer: it stands still and looks for so much longer.
    shy: f32,
    pointer: Option<Vec2>,
    /// Stopped for so long already.
    halt: f32,
}

impl Stroll {
    pub fn new(goal: Goal, gait: Gait, finds: usize) -> Self {
        Stroll { goal, gait, legs: Legs::new(), finds: FINDS[finds % FINDS.len()], n: 0, t: 0.0, shy: 0.0, pointer: None, halt: 0.0 }
    }
}

/// Goes for a little walk around its home, if there is room and it is in the mood.
pub fn stroll(p: &mut Pet) -> Option<Box<dyn Act>> {
    let gait = gait(p.mood.band())?;
    let far = if gait == LOW { 110.0 } else { 240.0 };
    let (a, home, edge) = (p.area(), p.home, BESIDE * p.unit());
    let free = |side: f32| (((if side > 0.0 { a.x + a.w - home.x } else { home.x - a.x }) - edge) / a.scale).min(far);
    let side = p.rng.sign();
    let side = if free(side) < 90.0 { -side } else { side };
    if free(side) < 90.0 {
        return None;
    }
    let d = p.rng.range(90.0, free(side)) * a.scale;
    let to = home + Vec2::new(d * side, d * p.rng.range(-0.1, 0.1));
    Some(Box::new(Stroll::new(Goal::To(to), gait, p.bags.draw("stroll", FINDS.len(), &mut p.rng))))
}

/// So far up or down the picture it goes home, however steep that is (duck units): no stage of a game takes it further.
const CLIMB: f32 = 2.0;

/// Something has kept it from coming home: it goes there now.
pub fn home(p: &Pet) -> Option<Box<dyn Act>> {
    let way = (p.home - p.spot) / p.unit();
    // One step to the side is not worth it. But if it stands too high for what is under its feet, that is seen sooner.
    let near = way.length() < 0.25 && way.y.abs() < 0.1;
    // Too far, too steep: somebody has moved it there, or the screens have changed.
    if near || way.length() > 6.0 || way.y.abs() > (0.3 * way.x.abs()).max(CLIMB) || !p.area().holds(p.home) {
        return None;
    }
    Some(Box::new(Walk::home(Vec2::ZERO).gait(gait(p.mood.band())?)))
}

impl Act for Stroll {
    fn name(&self) -> &'static str {
        "walk"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let out = self.n < self.finds.len();
        let there = self.goal.settle(c);
        let to = within(c, if out { there } else { *c.home });
        let came = |p: Vec2| p.distance(c.spot) < 160.0 * c.area.scale && self.pointer.is_none_or(|q| q.distance(p) > 2.0);
        self.shy = if c.hand.pointer.is_some_and(came) { 1.6 } else { self.shy - c.dt };
        self.pointer = c.hand.pointer;
        let halt = c.world.typing || self.shy > 0.0;
        self.halt = if halt { self.halt + c.dt } else { 0.0 };
        self.legs.turned = if out { 0.63 * (there.x - c.home.x).signum() } else { 0.0 };
        let s = self.legs.go(c, (!halt).then_some(to), self.gait);
        // They have no time for it now. It goes home later.
        if self.halt > 12.0 && s.still {
            return Flow::Done;
        }
        if !s.still || halt || s.left > 0.01 {
            return Flow::Stay;
        }
        if !out {
            return Flow::Done;
        }
        self.t += c.dt;
        let legs = *c.pose;
        *c.pose = Pose::default();
        let len = pose(self.finds[self.n], c.pose, self.t, self.legs.turned.signum());
        (c.pose.yaw, c.pose.foot) = (legs.yaw, legs.foot);
        if self.t > len {
            (self.n, self.t) = (self.n + 1, 0.0);
        }
        Flow::Stay
    }
}
