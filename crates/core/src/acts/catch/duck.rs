//! How it runs after the good things, opens its beak in time, bites, chews and swallows.
//!
//! The rules say where its beak is. The head goes there first, the body comes after it, on two feet that stand still
//! on the ground while they carry it. Most of what it does goes over springs, so that one thing runs into the next.
use super::rules::{H, RUN};
use super::stage::{Bits, Kind};
use crate::acts::keys::osc;
use crate::acts::Ctx;
use crate::face::Eye;
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::pose::{Foot, Pose};
use crate::rig::Rig;
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, hold, lerp, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// A number on a spring. It is solved exactly: the same at any frame rate.
#[derive(Clone, Copy, Debug, Default)]
pub struct Bend {
    pub x: f32,
    pub v: f32,
}

impl Bend {
    pub fn at(x: f32) -> Self {
        Bend { x, v: 0.0 }
    }
    /// `hz`: swings a second; `damp`: 0 swings for ever, just below 1 comes without swinging.
    pub fn to(&mut self, goal: f32, hz: f32, damp: f32, dt: f32) -> f32 {
        let w = TAU * hz;
        let (z, f) = (damp * w, w * (1.0 - damp * damp).max(0.01).sqrt());
        let ((s, c), e, y) = ((f * dt).sin_cos(), (-z * dt).exp(), self.x - goal);
        (self.x, self.v) = (goal + e * (y * (c + z / f * s) + self.v * s / f), e * (self.v * (c - z / f * s) - y * w * w / f * s));
        self.x
    }
}

/// What its body needs to know of this moment.
#[derive(Clone, Copy, Default)]
pub struct Aim {
    /// Where its beak has to be, and how fast it goes there. How far its feet are off the ground.
    pub beak: Vec2,
    pub v: f32,
    pub lift: f32,
    /// How much of that is not where the hand leads it: it hangs beside its bubble; its neck alone shoots out.
    pub aside: f32,
    pub dart: f32,
    /// What it has its eyes on, and in how many seconds that will be at its beak (many: it only looks).
    pub prey: Option<(Vec2, f32)>,
    /// 1: it stands with its side to us, ready to run. 0: it faces us.
    pub side: f32,
    /// 1: hot pepper; 1: hangs on a bubble; 1: it pours; 0 to 1.
    pub hot: f32,
    pub floats: f32,
    pub rain: f32,
    /// 1: it sits, full and happy.
    pub sits: f32,
    /// 1: it waits for us, and waves.
    pub waits: f32,
}

#[derive(Clone, Copy, Default)]
struct Sole {
    /// Where it stands on the stage (x, z), and where it points; where it was lifted; how far its swing is (1: it stands).
    at: Vec2,
    yaw: f32,
    from: Vec2,
    from_yaw: f32,
    q: f32,
    /// How far its heel is off the ground, 0 to 1; and how far that was when it was lifted: whoever sets off has both of them flat.
    peel: f32,
    from_peel: f32,
}

pub struct Duck {
    /// The middle between its feet, how fast that goes, and the side it turns to us (1: it looks to the right).
    pub x: f32,
    v: f32,
    side: f32,
    was: f32,
    /// Where it was in the last picture.
    seen: f32,
    lift: f32,
    /// Steps: where in the cycle it is; 0 to 1.
    ph: f32,
    busy: f32,
    sole: [Sole; 2],
    yaw: Bend,
    turn: f32,
    nod: Bend,
    drive: Bend,
    crane: Bend,
    wings: Bend,
    cheeks: Bend,
    squash: Bend,
    sit: Bend,
    wide: Bend,
    /// Seconds since it bit, since the last swallow began, since something hit its head, since one was missed,
    /// since the bubble burst, since it burped.
    bit: f32,
    gulp: f32,
    hit: f32,
    lost: Option<(f32, f32)>,
    pop: f32,
    burp: f32,
    /// How high its feet are.
    pub up: f32,
    /// So long it has been waiting for us; has stood still; since it turned round of itself; has been in the air.
    idle: f32,
    still: f32,
    turned: f32,
    aloft: f32,
    /// How fast it has just been going; since it had to stop dead, and which way it was going then (1: to the right).
    rush: f32,
    brake: f32,
    skid: f32,
    /// Bites in its cheeks.
    pub mouth: u32,
    /// How round it has eaten itself, 0 to 1; and how round it is when what is in its throat has come down.
    pub belly: f32,
    due: f32,
    /// How red it is from a pepper.
    heat: f32,
    /// How much it holds its breath because something is about to come down, 0 to 1.
    tense: f32,
    t: f32,
}

/// Its beak and its feet, on the duck at rest. All other lengths here come from them: they go along with its looks.
const BEAK: Vec3 = look::NODES[Node::Beak as usize].0;
const FOOT: [f32; 2] = [look::ANKLE.x, -look::ANKLE.x];
/// Between its eyes.
const EYES: Vec3 = Vec3::new(0.0, look::EYE[1], 0.62 * BEAK.z);
/// Toes outwards.
const OUT: f32 = 0.42;
/// Its beak opens so long before a bite, and is shut again so soon.
const OPEN: f32 = 0.18;
const SHUT: f32 = 0.09;
/// Chewing: when it begins, how long once takes.
const CHEW: [f32; 2] = [0.14, 0.11];
const GULP: f32 = 0.42;
/// Its beak is so far from the middle between its feet when it stands with its side to us; and at most.
const REST: f32 = 0.32 * BEAK.z;
const FAR: f32 = 0.88 * BEAK.z;
/// So far its head turns on its neck, no further: the skin of its chest would fold.
const NECK: f32 = 0.36;
/// Its legs are short: no foot gets further from its place than this.
const STRIDE: f32 = 1.08 * look::ANKLE.x;

/// While nobody plays it calls every so often; it hops for so long, so high.
const CALL: f32 = 3.6;
const HOP: [f32; 2] = [0.34, 0.15];

const AGES: f32 = 99.0;

/// Where the body at `x` is a moment later when the beak is at `goal`: `rest` is how far that is ahead of it when all is calm. The
/// further ahead it is, the harder does it pull.
fn pulled(mut x: f32, goal: f32, rest: f32, quick: f32, dt: f32) -> f32 {
    let k = (dt * 240.0).ceil().max(1.0);
    for _ in 0..k as usize {
        let o = goal - x;
        let u = (o / FAR).clamp(-0.94, 0.94);
        x += (o - rest) * (quick / (1.0 - u * u)) * dt / k;
    }
    x
}

fn around(yaw: f32, x: f32) -> Vec2 {
    Vec2::new(x * yaw.cos(), -x * yaw.sin())
}
/// To the left or the right of the stage.
pub fn pan(x: f32) -> f32 {
    (x * 0.16).clamp(-0.7, 0.7)
}

impl Duck {
    pub fn new() -> Self {
        Duck {
            x: 0.0,
            v: 0.0,
            side: 1.0,
            was: 0.0,
            seen: 0.0,
            lift: 0.0,
            ph: 0.0,
            busy: 0.0,
            sole: [0, 1].map(|i| Sole { at: around(0.0, FOOT[i]), q: 1.0, ..Default::default() }),
            yaw: Bend::default(),
            turn: 0.0,
            nod: Bend::default(),
            drive: Bend::default(),
            crane: Bend::default(),
            wings: Bend::default(),
            cheeks: Bend::default(),
            squash: Bend::at(1.0),
            sit: Bend::default(),
            wide: Bend::default(),
            bit: AGES,
            gulp: AGES,
            hit: AGES,
            lost: None,
            pop: AGES,
            burp: AGES,
            up: 0.0,
            idle: 0.0,
            still: 0.0,
            turned: AGES,
            aloft: 0.0,
            rush: 0.0,
            brake: AGES,
            skid: 1.0,
            mouth: 0,
            belly: 0.0,
            due: 0.0,
            heat: 0.0,
            tense: 0.0,
            t: 0.0,
        }
    }

    /// Where its beak is while it stands and looks up with an open beak: height, and nearness to us.
    pub fn reach() -> (f32, f32) {
        let mut p = Pose::default();
        p.yaw = 0.5;
        p.head.x = 0.46;
        let at = Rig::place(&p, BEAK);
        (at.y, at.z)
    }

    /// Where its beak is (from the middle between its feet) while it stands: `side` 1 with its side to us, 0 facing us.
    pub fn stand(&self, side: f32) -> f32 {
        self.side * REST * side
    }

    /// The ground under it has moved: places on the stage are now so much further to the right.
    pub fn shift(&mut self, dx: f32) {
        self.x += dx;
        self.seen += dx;
        for s in &mut self.sole {
            s.at.x += dx;
            s.from.x += dx;
        }
    }

    /// It has got something: off its own head, or right out of the air.
    pub fn bite(&mut self, c: &mut Ctx, bits: &mut Bits, at: Vec2, crumb: u32) {
        (self.bit, self.mouth) = (0.0, (self.mouth + 1).min(4));
        self.due = (self.due + 1.0 / 38.0).min(1.0);
        c.soft.kick(Node::Beak, Vec3::new(0.0, -1.2, 0.0));
        c.soft.kick(Node::Tuft, Vec3::new(0.0, -1.6, 0.0));
        c.soft.bounce(-0.55);
        // The crumbs fly on, away from its face.
        bits.throw(6, Kind::Crumb(crumb), at + Vec2::new(0.10 * self.side, 0.0), Vec2::new(1.4 * self.side + 0.8 * self.v, 1.1), 1.0, c.rng);
        let pitch = c.rng.range(0.94, 1.08);
        c.cues.push(Cue { pan: pan(at.x), delay: 0.045, ..Cue::new(Sound::Crunch, pitch, 0.6) });
    }
    /// Something falls on its head.
    pub fn knock(&mut self, c: &mut Ctx, at: Vec2) {
        self.hit = 0.0;
        c.soft.bounce(-3.4);
        c.soft.kick(Node::Tuft, Vec3::new(1.5 * self.side, -3.0, 0.0));
        c.soft.kick(Node::Head, Vec3::new(0.0, -1.4, 0.0));
        for n in [Node::CheekL, Node::CheekR] {
            c.soft.kick(n, Vec3::new(0.0, -1.6, 0.0));
        }
        for _ in 0..3 {
            c.fx.pop(Bit::Star, at + Vec2::Y * 0.05, c.rng);
        }
        c.cues.push(Cue { pan: pan(at.x), ..Cue::new(Sound::Bonk, 1.0, 0.75) });
    }
    /// It looks after one that got past it.
    pub fn lose(&mut self, x: f32) {
        self.lost = Some((0.0, x));
    }
    pub fn burst(&mut self) {
        self.pop = 0.0;
    }
    /// Swallows all that is in its cheeks, now.
    pub fn swallow(&mut self, c: &mut Ctx, loud: f32) {
        (self.gulp, self.mouth) = (0.0, 0);
        let pitch = c.rng.range(0.94, 1.08) * lerp(1.0, 0.8, loud);
        c.cues.push(Cue { pan: pan(self.x), delay: 0.03, ..Cue::new(Sound::Gulp, pitch, 0.32 + 0.4 * loud) });
    }
    pub fn burp(&mut self) {
        self.burp = 0.0;
    }
    /// The side it turns to us: 1, it looks to the right.
    pub fn way(&self) -> f32 {
        self.side
    }

    /// Fills in the pose.
    pub fn step(&mut self, c: &mut Ctx, bits: &mut Bits, n: &Aim) {
        let dt = c.dt;
        self.t += dt;
        self.up = n.lift;
        for t in [&mut self.bit, &mut self.gulp, &mut self.hit, &mut self.pop, &mut self.burp, &mut self.brake] {
            *t += dt;
        }
        if let Some((t, _)) = &mut self.lost {
            *t += dt;
        }
        self.lost = self.lost.filter(|l| l.0 < 0.55);
        // Even if the game is stopped it does not turn pale in an instant.
        self.heat = n.hot.max(self.heat - dt / 0.35);
        let n = &Aim { hot: self.heat, ..*n };
        let mut p = Pose { curious: 0.0, ..Pose::default() };
        self.stop(c, bits, n);
        self.follow(n, dt);
        self.body(&mut p, n, dt);
        self.eat(c, &mut p, n);
        self.face(&mut p, n, dt);
        self.aim(&mut p, n, dt);
        self.feet(c, bits, &mut p, n);
        self.rest(c, &mut p, n);
        // Nobody blinks now, and it holds its breath: not from one moment to the next, else its belly would jump.
        glide(&mut self.tense, n.prey.is_some_and(|q| q.1 < 0.4) as u8 as f32, 0.05, dt);
        p.life = 1.0 - self.tense;
        *c.pose = p;
    }

    /// Has it been running, and has to stop? Its feet get there first; belly and cheeks have not heard of it yet.
    fn stop(&mut self, c: &mut Ctx, bits: &mut Bits, n: &Aim) {
        let slower = n.v.abs() < self.rush.abs() * 0.80;
        if n.v.abs() > self.rush.abs() {
            self.rush = n.v;
        }
        self.rush *= (-c.dt * 1.5).exp();
        let dir = self.rush.signum();
        if n.v * dir < -0.4 {
            // It has turned round already.
            self.brake += c.dt * 2.0;
            self.rush = n.v;
        }
        if !slower || self.rush.abs() < 0.55 * RUN || self.brake < 0.7 || n.lift > 0.0 {
            return;
        }
        let hard = (self.rush.abs() / RUN).min(1.2);
        (self.brake, self.skid, self.rush) = (0.0, dir * hard, 0.0);
        let on = Vec3::new(dir * hard, 0.0, 0.0);
        c.soft.kick(Node::Belly, on * 3.6 + Vec3::new(0.0, 0.6, 0.6));
        for k in [Node::CheekL, Node::CheekR] {
            c.soft.kick(k, on * 3.0 + Vec3::new(0.0, 0.3, 0.4));
        }
        c.soft.kick(Node::Tuft, on * 4.0);
        c.soft.kick(Node::Tail, on * 1.5 + Vec3::Y);
        c.soft.bounce(-1.5 * hard);
        c.cues.push(Cue { pan: pan(self.x), ..Cue::new(Sound::Slide, 1.35, 0.26 * hard) });
        for _ in 0..8 {
            let v = Vec2::new(dir * c.rng.range(1.0, 4.2), c.rng.range(0.3, 1.3));
            bits.add(Kind::Dust, Vec2::new(self.x + dir * c.rng.range(0.2, 0.6), 0.07), v, c.rng);
        }
    }
    /// How much it leans back against its stop.
    fn braced(&self) -> f32 {
        hold(self.brake, 0.42, 0.06, 0.24)
    }

    /// The body comes after the beak like a cart after its horse: near by, the head only turns that way.
    fn follow(&mut self, n: &Aim, dt: f32) {
        let goal = n.beak.x - n.dart;
        let o = (goal - n.aside - self.x) * self.side;
        self.still = if n.v.abs() < 0.2 { self.still + dt } else { 0.0 };
        self.turned += dt;
        let behind = n.prey.is_some_and(|(at, eta)| (at.x - n.beak.x) * self.side < -0.9 && eta > 0.35);
        if self.still > 0.3 && self.turned > 0.9 && behind {
            // Nobody leads it, and there it comes down, behind its back.
            (self.side, self.turned) = (-self.side, 0.0);
        } else if n.v * self.side < -1.4 && o < 0.24 || n.v * self.side < 1.4 && o < -0.04 && (self.turned > 0.7 || n.v.abs() > 1.0) {
            // It goes the other way, or stands there with its beak behind itself. (Who has just turned round to run is
            // still behind his own beak, too. But nobody who has turned round of itself turns back in the next picture, because its beak
            // has twitched.)
            self.side = -self.side;
        }
        let (rest, x) = (self.side * REST * n.side, self.x);
        // (Under its bubble it swings from one side to the other, in no hurry.)
        self.x = pulled(x, goal, rest, lerp(6.0, 2.5, n.floats), dt).clamp(n.beak.x - FAR * 0.94, n.beak.x + FAR * 0.94);
        let v = (self.x - x) / dt.max(1e-4);
        self.v += (v - self.v) * (1.0 - (-dt * 28.0).exp());
    }

    /// Where its body will be if its beak goes through these places, one every `dt` seconds, beginning now.
    pub fn follows<const N: usize>(&self, beaks: [f32; N], dt: f32) -> [f32; N] {
        let (mut x, mut side) = (self.x, self.side);
        std::array::from_fn(|k| {
            if k > 0 {
                if (beaks[k] - beaks[k - 1]) * side < -1.4 * dt && (beaks[k] - x) * side < 0.24 {
                    side = -side;
                }
                x = pulled(x, beaks[k], side * REST, 6.0, dt);
            }
            x
        })
    }

    fn body(&mut self, p: &mut Pose, n: &Aim, dt: f32) {
        let run = self.v / RUN;
        let fast = run.abs().min(1.4);
        // Where it has to point for its beak to be there; the body comes a moment after the head.
        let theta = ((n.beak.x - n.dart - self.x) / FAR).clamp(-0.94, 0.94).asin() * 1.04;
        p.yaw = self.yaw.to(lerp(theta, 0.66 * self.side, n.floats) * (1.0 - n.waits), lerp(4.6, 2.2, n.floats), 0.78, dt);
        // It leans into its run, and back against it when it has to stop.
        let push = (self.v - self.was) / dt.max(1e-3);
        self.was = self.v;
        let goal = (self.v / H * 0.122).clamp(-0.26, 0.26) + (push * 0.0045).clamp(-0.16, 0.16);
        let lean = self.drive.to(lerp(goal, -0.36 * self.skid, self.braced()), 3.0, 0.42, dt);
        let (sin, cos) = p.yaw.sin_cos();
        p.lean.x = 0.04 * n.side - lean * sin;
        p.lean.z = -lean * cos;
        // From one foot to the other.
        let (a, w) = (self.ph * TAU, self.busy);
        let roll = lerp(0.17, 0.13, fast) * w;
        let over = |late: f32| {
            let x = (a - late).sin();
            x.signum() * x.abs().powf(0.8)
        };
        p.hips = Vec3::new(0.06 * over(0.0) * w, 0.035 * (0.5 - 0.5 * (2.0 * a).cos()) * w - 0.03 * fast.min(1.0), 0.0);
        // (On a bubble it hangs by its beak, and dangles.)
        p.lean.z += 0.13 * osc(self.t, 0.55) * n.floats - roll * over(0.0);
        p.lean.y -= 0.12 * a.cos() * w;
        p.head.z = 0.85 * roll * over(0.35) + 0.5 * lean * cos;
        p.crane.x = -0.03 * over(0.0) * w;
        p.tail = Vec2::new(-0.5 * (a - 0.7).sin() * w, 0.25 * fast);
        // Its wings are off as soon as it is in a hurry.
        let flutter = n.floats.max(if self.lift > 0.02 { 1.0 } else { 0.0 });
        let up = self.wings.to(0.10 + 1.00 * smooth(0.1, 0.9, fast) + 0.45 * n.rain + 0.95 * flutter + 0.35 * n.hot + 1.2 * bump(self.pop / 0.5), 4.0, 0.45, dt);
        let much = 0.34 * smooth(0.25, 0.9, fast) + 0.36 * flutter + 0.16 * n.rain;
        let hz = lerp(5.0, 9.0, flutter);
        let (brace, skid) = (self.braced(), self.skid);
        for (i, wing) in p.wing.iter_mut().enumerate() {
            let m = [1.0, -1.0][i];
            let beat = (self.t * TAU * hz - 0.5 * i as f32).sin();
            wing.raise = up + beat * much + 0.10 * m * over(0.3) * w + 0.75 * brace;
            wing.swing = 0.16 * a.cos() * m * w - 0.75 * smooth(0.2, 1.0, fast) + 0.12 * (self.t * TAU * hz).cos() * much + 0.5 * brace * skid * p.yaw.signum();
        }
        // It looks forward to it, and cannot keep still.
        let eager = n.side * (1.0 - smooth(0.05, 0.3, fast)) * (1.0 - n.floats);
        let bob = (self.t * TAU * 1.7).sin();
        p.squash = self.squash.to(1.0 + 0.035 * fast - 0.025 * eager + 0.05 * n.floats, 4.0, 0.4, dt) + 0.014 * bob * eager;
        p.tail.x += 0.35 * (self.t * TAU * 3.4).sin() * eager * (1.0 - smooth(0.6, 1.4, self.bit)).max(0.25);
    }

    /// Beak, cheeks, throat and belly.
    fn eat(&mut self, c: &mut Ctx, p: &mut Pose, n: &Aim) {
        let dt = c.dt;
        let eta = n.prey.map_or(AGES, |q| q.1);
        // In good time it opens wide, and shuts with a snap. (Not for what comes down far away.)
        let off = n.prey.map_or(0.0, |q| (q.0.x - n.beak.x).abs());
        let wide = if eta < OPEN { smooth(OPEN, 0.05, eta) * smooth(1.2, 0.8, off) } else { 0.0 };
        let snap = if self.bit < SHUT { 1.0 - (self.bit / SHUT).powf(1.6) } else { 0.0 };
        let round = |k: f32| (self.bit - CHEW[0]) / CHEW[1] - k;
        let chews = if self.mouth > 0 || self.bit < 0.5 { (0..2).map(|k| bump(round(k as f32))).sum::<f32>() } else { 0.0 };
        // Out of a shut beak no fire comes; only a bite puts it out for a moment.
        let fire = smooth(0.4, 0.9, n.hot) * (0.62 + 0.10 * osc(self.t, 9.0)) * (1.0 - hold(self.bit - 0.02, 0.16, 0.06, 0.06));
        p.beak = wide.max(snap).max(0.24 * chews).max(fire);
        for k in 0..2 {
            let at = CHEW[0] + CHEW[1] * k as f32;
            if self.bit >= at && self.bit - dt < at {
                let pitch = c.rng.range(0.95, 1.1);
                c.cues.push(Cue { pan: pan(self.x), ..Cue::new(Sound::Chew, pitch, 0.26) });
                c.soft.kick([Node::CheekL, Node::CheekR][k], Vec3::new([1.1, -1.1][k], 0.5, 0.4));
            }
        }
        // What is in its mouth goes to and fro between the cheeks.
        let full = [0.0, 0.70, 0.95, 1.15, 1.3][self.mouth.min(4) as usize];
        let full = self.cheeks.to(full, 5.5, 0.34, dt).max(0.0);
        let side = (round(0.0).clamp(0.0, 2.0) * PI).sin();
        p.cheek = [full * (1.0 + 0.45 * side), full * (1.0 - 0.45 * side)];
        p.head.x -= 0.05 * chews;
        // It swallows when there is time for it.
        if self.mouth > 0 && self.bit > CHEW[0] + 2.0 * CHEW[1] + 0.04 && eta > 0.30 && self.gulp > GULP * 0.8 && self.hit > 1.0 {
            self.swallow(c, 0.0);
        }
        let g = self.gulp / GULP;
        if g < 1.0 {
            p.gulp = g;
            // Up, and down with it.
            p.head.x += 0.10 * bump(g / 0.35) - 0.12 * bump((g - 0.25) / 0.6);
            p.crane.y -= 0.035 * bump((g - 0.1) / 0.6);
        }
        if g >= 0.9 && self.gulp - dt < 0.9 * GULP {
            c.soft.kick(Node::Belly, Vec3::new(0.0, -0.8, 1.3));
            c.soft.bounce(0.5);
        }
        if g > 0.85 {
            self.belly += (self.due - self.belly) * (1.0 - (-dt * 7.0).exp());
        }
        if self.belly > c.mood.belly {
            c.mood.belly = self.belly;
        }
    }

    fn face(&mut self, p: &mut Pose, n: &Aim, dt: f32) {
        let eta = n.prey.map_or(AGES, |q| q.1);
        p.flush = n.hot;
        p.face.smile = 0.55;
        let big = self.wide.to(if eta < 0.35 { 1.0 } else { 0.0 } + 0.8 * n.rain + 0.8 * n.floats, 4.0, 0.5, dt);
        // Its beak belongs to the game: only the eyes say how good that looks, and how hot it is.
        mien::CRAVING.shut().under(p, big.clamp(0.0, 1.2));
        p.face.blush = 0.75 + 0.3 * n.rain + 0.4 * n.sits;
        mien::STARTLED.shut().under(p, n.hot);
        p.face.tears = 0.9 * smooth(0.5, 1.0, n.hot);
        let f = &mut p.face;
        // Oh, that is good. (But not for long: it has to look out for the next one.)
        let yum = hold(self.bit - 0.02, 0.32, 0.06, 0.10);
        if yum > 0.0 && eta > 0.25 && n.floats < 0.5 && n.rain < 0.5 {
            for e in &mut f.eye {
                e.lower = lerp(e.lower, Eye::HAPPY.lower, yum);
            }
        }
        if self.gulp < 0.16 && eta > 0.9 {
            for e in &mut f.eye {
                (e.upper, e.lower) = (-0.1, 0.1);
            }
        }
        // It looks after the ones that got away.
        if let Some((t, _)) = self.lost.filter(|_| eta > 0.35) {
            let k = hold(t, 0.55, 0.10, 0.2);
            mien::WRONGED.strong(0.8).under(p, k);
            p.beak = p.beak.max(0.20 * k);
        }
        if self.hit < 0.24 {
            p.face.eye = [Eye::SQUEEZE; 2];
            p.beak = p.beak.max(0.35);
        } else {
            mien::STARTLED.shut().under(p, smooth(0.70, 0.50, self.hit));
        }
        let f = &mut p.face;
        if self.pop < 0.10 {
            f.eye = [Eye::SQUEEZE; 2];
        }
        if n.sits > 0.5 {
            for e in &mut f.eye {
                e.lower = lerp(e.lower, Eye::HAPPY.lower, smooth(0.6, 0.9, n.sits));
            }
            f.smile = 1.0;
        }
        if self.burp < 0.17 {
            mien::SURPRISED.shut().under(p, 1.0);
        } else if self.burp < 0.50 {
            f.eye = [Eye::SQUEEZE; 2];
        }
    }

    /// Where its head turns, and where its feet have to be for its beak to come to the right place.
    fn aim(&mut self, p: &mut Pose, n: &Aim, dt: f32) {
        let eta = n.prey.map_or(AGES, |q| q.1);
        // Its eyes are behind the beak, and lower as soon as it looks up.
        let nods = Pose { head: Vec3::X * self.nod.x, ..*p };
        let eyes = n.beak + (Rig::place(&nods, EYES) - Rig::place(&nods, BEAK)).truncate();
        let mut up = 0.16 * n.side;
        let mut look = Vec2::new(0.0, 0.1);
        if let Some((at, _)) = n.prey {
            let d = at - eyes;
            up = 0.30 + 0.22 * smooth(0.1, 1.4, d.y);
            look = d / (d.length() + 0.35);
        }
        if let Some((t, x)) = self.lost.filter(|_| eta > 0.35) {
            let k = hold(t, 0.55, 0.12, 0.2);
            up = lerp(up, -0.12, k);
            look = look.lerp(Vec2::new((x - eyes.x).clamp(-1.0, 1.0), -0.9), k);
        }
        up = lerp(up, 0.30, n.floats) - 0.40 * bump(self.hit / 0.30);
        look = look.lerp(Vec2::new(0.55 * self.side, 0.8), n.floats);
        // Has it still got ground under its feet? No.
        self.aloft = if n.floats > 0.5 && n.lift > 0.3 { self.aloft + dt } else { 0.0 };
        let down = hold(self.aloft - 0.10, 0.65, 0.10, 0.14);
        look = look.lerp(Vec2::new(0.25 * self.side, -1.0), down);
        up -= 0.34 * down;
        p.head.x += self.nod.to(up, 3.0, 0.62, dt) - p.lean.x * 0.7;
        p.face.look = [look.x, look.y];
        // To the bite its beak is where the rules have it, to a hair: its neck gives.
        let near = smooth(0.34, 0.10, eta).max(smooth(0.22, 0.08, self.bit)) * (1.0 - n.waits);
        let low = Rig::place(p, BEAK).y + n.lift;
        p.crane.y += self.crane.to((n.beak.y - low).clamp(-0.10, 0.20) * near, 6.0, 0.7, dt);
        // The head turns until the beak is over the right spot; what is left the feet have to do.
        if n.waits < 0.5 && n.floats < 0.5 {
            let o = n.beak.x - self.x;
            for _ in 0..3 {
                let at = |p: &Pose| Rig::place(p, BEAK).x;
                let e = o - at(p);
                let d = (at(&Pose { head: p.head + Vec3::Y * 0.05, ..*p }) - at(p)) / 0.05;
                p.head.y = (p.head.y + (e / d.max(0.2)).clamp(-0.4, 0.4)).clamp(-NECK, NECK);
            }
        }
        // (It must not twitch when it is told something else.)
        self.turn += (p.head.y - self.turn) * (1.0 - (-dt * 40.0).exp());
        p.head.y = self.turn;
        // (Nor does all of it jump because its beak has to be somewhere else at once: at most it sprints there.)
        let most = 1.5 * RUN * dt;
        let x = lerp(n.beak.x - Rig::place(p, BEAK).x, self.x, n.waits);
        self.seen += (x - self.seen).clamp(-most, most);
        p.at = Vec2::new(self.seen, n.lift);
    }

    /// Nothing to catch: it sits down with its round belly, burps, or waves to us.
    fn rest(&mut self, c: &mut Ctx, p: &mut Pose, n: &Aim) {
        let dt = c.dt;
        // Down it goes on its behind. Its soles look at us, its wings lie on the belly, and pat it.
        let s = self.sit.to(n.sits, 2.3, 0.40, dt);
        let on = s.clamp(0.0, 1.0);
        p.hips.y -= 0.12 * s;
        p.lean.x += 0.12 * s;
        p.head.x -= 0.10 * s;
        p.squash -= 0.05 * s;
        let pat = (self.t * 1.5).fract();
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            let f = &mut p.foot[i];
            f.at += Vec3::new(0.14 * m, 0.09, 0.42) * s;
            f.pitch += 1.05 * s;
            f.yaw = lerp(f.yaw, 0.30, on);
            let (w, beat) = (&mut p.wing[i], bump((pat - 0.5 * i as f32) / 0.42));
            w.raise = lerp(w.raise, 0.10 + 0.85 * beat, on);
            w.swing = lerp(w.swing, 0.75, on);
        }
        if on > 0.9 && self.burp > 0.7 && (pat % 0.5) < 0.42 && (pat % 0.5) + 1.5 * dt >= 0.42 {
            c.soft.kick(Node::Belly, Vec3::new(0.0, 0.0, -0.8));
        }
        // It comes up, blows up the cheeks, and out it goes.
        let b = self.burp;
        let (up, out) = (hold(b, 0.20, 0.10, 0.05), hold(b - 0.17, 0.48, 0.04, 0.24));
        if b >= 0.17 && b - dt < 0.17 {
            c.soft.bounce(2.4);
            c.soft.kick(Node::Belly, Vec3::new(0.0, 0.8, 1.8));
            c.cues.push(Cue::new(Sound::Muffled, 0.72, 0.55));
        }
        p.cheek = p.cheek.map(|k| k + 1.1 * up);
        p.beak = p.beak.max(0.62 * out);
        p.head.x += 0.24 * out - 0.08 * up;
        p.squash += 0.05 * out - 0.04 * up;
        self.idle = if n.waits > 0.0 { self.idle + dt } else { 0.0 };
        if n.waits > 0.0 {
            self.call(c, p, n.waits);
        }
    }

    /// Here I am! Two hops with both wings up, and then it waves with the one on the side where it was looking. (Such
    /// short wings are seen only when all of it lends a hand.)
    fn call(&mut self, c: &mut Ctx, p: &mut Pose, k: f32) {
        let (u, m) = (self.idle % CALL - 0.30, self.side);
        let hop = (u / HOP[0]).clamp(0.0, 2.0);
        let fly = 4.0 * hop.fract() * (1.0 - hop.fract()) * k;
        self.up += HOP[1] * fly;
        p.at.y += HOP[1] * fly;
        for f in &mut p.foot {
            f.pitch -= 0.45 * fly;
        }
        for i in 1..=2 {
            let down = i as f32 * HOP[0];
            if u >= down && u - c.dt < down {
                c.soft.bounce(-1.5);
                let (pitch, gain) = (c.rng.range(0.94, 1.06), c.rng.range(0.34, 0.42));
                c.cues.push(Cue { pan: pan(self.x), ..Cue::new(Sound::Step, pitch, gain) });
            }
        }
        // It bends its knees before it leaves the ground.
        let ready = bump((u + 0.16) / 0.22) * k;
        p.squash += 0.05 * fly - 0.07 * ready;
        p.beak = p.beak.max(0.42 * fly);
        let wave = hold(u - 2.0 * HOP[0] - 0.06, 1.3, 0.16, 0.26) * k;
        let beat = osc(self.idle, 3.1);
        for (i, w) in p.wing.iter_mut().enumerate() {
            let mine = if (i == 0) == (m > 0.0) { wave } else { 0.0 };
            w.raise = lerp(w.raise + 1.15 * fly - 0.15 * ready, 1.12 + 0.42 * beat, mine);
            w.swing = lerp(w.swing, 0.0, mine.max(fly));
        }
        p.lean.z += (0.17 + 0.03 * beat) * m * wave;
        // Then it listens: is somebody coming?
        let asks = hold(u - 2.25, 1.0, 0.22, 0.26) * k;
        p.head.z += (0.16 * asks - 0.07 * wave) * m;
        p.head.x += 0.05 * asks;
        p.squash += (0.03 + 0.02 * beat) * wave;
        p.curious = k;
    }

    fn feet(&mut self, c: &mut Ctx, bits: &mut Bits, p: &mut Pose, n: &Aim) {
        let (dt, x, yaw, v) = (c.dt, p.at.x, p.yaw, self.v);
        let m = [1.0, -1.0];
        let home = |i: usize| Vec2::new(x, 0.0) + around(yaw, FOOT[i]);
        // In the air they paddle, and come down where they are.
        if n.lift > 0.015 {
            self.lift = self.lift.max(n.lift);
            for i in 0..2 {
                let s = (self.t * TAU * 2.6 + PI * i as f32).sin();
                let k = smooth(0.0, 0.25, n.lift);
                p.foot[i] = Foot { at: Vec3::new(0.0, -0.03 * k, 0.10 * s * k), pitch: (-0.45 + 0.35 * s) * k, yaw: 0.25 };
                self.sole[i] = Sole { at: home(i), yaw: yaw + m[i] * OUT, q: 1.0, ..Default::default() };
            }
            self.busy += (0.0 - self.busy) * (1.0 - (-dt * 16.0).exp());
            return;
        }
        if self.lift > 0.0 {
            let hard = (self.lift / 0.9).min(1.0);
            self.lift = 0.0;
            c.soft.bounce(-1.6 - 2.2 * hard);
            c.soft.kick(Node::Belly, Vec3::new(0.0, -1.0 - 1.4 * hard, 0.0));
            c.cues.push(Cue { pan: pan(x), ..Cue::new(Sound::Thud, 1.1, 0.25 + 0.35 * hard) });
            for _ in 0..2 {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.06), c.rng);
            }
        }
        let brace = self.braced();
        if self.brake < 0.26 {
            // Both feet slide on before it.
            for i in 0..2 {
                let to = home(i) + Vec2::X * 0.12 * self.skid;
                let s = &mut self.sole[i];
                s.at = s.at.lerp(to, 1.0 - (-dt * 30.0).exp());
                (s.yaw, s.q) = (yaw + m[i] * OUT, 1.0);
            }
            self.busy *= (-dt * 20.0).exp();
        }
        let fast = v.abs() * (1.0 - smooth(0.2, 0.6, brace));
        let (hz, stand) = (1.5 + 0.5 * fast, (0.62 - 0.045 * fast).max(0.34));
        let swing = 1.0 - stand;
        // Whoever stands badly must step.
        let bad = |s: &Sole, i: usize| (s.at - home(i)).length() / 0.20 + (s.yaw - yaw - m[i] * OUT).abs() / 0.9;
        let need = [bad(&self.sole[0], 0), bad(&self.sole[1], 1)];
        let go = smooth(0.10, 0.60, fast).max(smooth(0.5, 1.1, need[0].max(need[1]))) * (self.brake > 0.26) as u8 as f32;
        let any = self.sole.iter().any(|s| s.q < 1.0);
        if self.busy < 0.03 && go > 0.0 && !any {
            // It sets off with the foot that is further behind.
            self.ph = [0.75, 0.25][(need[1] > need[0]) as usize] - swing * 0.5;
        }
        self.busy += (go.max(if any { 0.6 } else { 0.0 }) - self.busy) * (1.0 - (-dt * 18.0).exp());
        self.ph = (self.ph + dt * hz * self.busy.max(if any || go > 0.0 { 0.6 } else { 0.0 })).fract();
        for i in 0..2 {
            // One foot swings while the body leans over the other.
            let u = (self.ph - [0.75, 0.25][i] + swing * 0.5).rem_euclid(1.0);
            let s = &mut self.sole[i];
            let there = home(i);
            if u < swing && (go > 0.0 || s.q < 1.0) {
                if s.q >= 1.0 {
                    (s.from, s.from_yaw, s.from_peel) = (s.at, s.yaw, s.peel);
                }
                s.q = (u / swing).min(0.999);
                let ahead = (v * ((swing - u) + stand * 0.5) / hz).clamp(-0.55, 0.55);
                let e = smooth(0.0, 1.0, s.q);
                s.at = s.from.lerp(there + Vec2::X * ahead, e);
                s.yaw = lerp(s.from_yaw, yaw + m[i] * OUT, e);
            } else if s.q < 1.0 {
                s.q = 1.0;
                let hard = 0.35 + 0.65 * (fast / RUN).min(1.0);
                c.soft.bounce(-0.22 * hard);
                c.soft.kick(Node::Belly, Vec3::new(0.0, -0.5 * hard, 0.0));
                // Below 0.3 a step is lost among other sounds. One foot slaps; the other pats, a moment late.
                let gain = ([0.35, 0.44][i] + 0.06 * hard) * c.rng.range(0.90, 1.12);
                let late = [0.018, 0.0][i] + c.rng.range(0.0, 0.010);
                let pitch = [1.06, 0.94][i] * c.rng.range(0.95, 1.06);
                c.cues.push(Cue { pan: pan(x) + 0.05 * m[i], delay: late, ..Cue::new(Sound::Step, pitch, gain.max(0.3)) });
                if fast > 0.6 * RUN {
                    for _ in 0..2 {
                        let v = Vec2::new(-v * c.rng.range(0.05, 0.2), c.rng.range(0.1, 0.5));
                        bits.add(Kind::Dust, Vec2::new(s.at.x, 0.06), v, c.rng);
                    }
                }
            }
            // It is no longer than it is: then it slips.
            let off = s.at - there;
            if off.length() > STRIDE {
                s.at = there + off * (STRIDE / off.length());
            }
            // From the stage into the axes of the turned duck. The heel leaves the ground first, the toes come down last.
            let d = s.at - Vec2::X * x;
            let at = Vec2::new(d.x * yaw.cos() - d.y * yaw.sin(), d.x * yaw.sin() + d.y * yaw.cos());
            let k = (fast / RUN).min(1.0);
            let up = if s.q < 1.0 { (s.q.powf(0.75) * PI).sin() } else { 0.0 };
            let peel = if s.q < 1.0 {
                lerp(s.from_peel, 1.0, smooth(0.0, 0.3, s.q)) * (1.0 - smooth(0.0, 0.7, s.q))
            } else {
                smooth(0.6, 1.0, (u - swing) / stand) * smooth(0.4, 2.0, fast)
            };
            s.peel = peel;
            p.foot[i] = Foot {
                at: Vec3::new(at.x - FOOT[i], up * (0.09 + 0.07 * k) + 0.07 * peel * k, at.y),
                pitch: -peel * (0.35 + 0.35 * k) + 0.30 * up * smooth(0.45, 0.9, s.q) + 0.45 * brace,
                yaw: (s.yaw - yaw) * m[i],
            };
        }
    }
}
