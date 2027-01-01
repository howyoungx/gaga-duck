//! Their pointer goes round and round it, quickly and always the same way: it will not be beaten by a pointer. Its head goes along, its neck
//! winds up like a wet towel, and then all of it spins. When they stop, the world does not. It staggers off, runs into a wall that is not
//! there, sits down with a duang, and says that it was the ground that turned. Whoever goes round the other way winds it up again the right
//! way; it thanks somebody else for that.
use super::{calm, met};
use crate::acts::gesture;
use crate::acts::gloom::tread;
use crate::acts::{descend, keepy};
use crate::acts::keys::{k, osc};
use crate::acts::walk::Legs;
use crate::acts::{Act, Ctx, Flow, Room};
use crate::fx::Bit;
use crate::mien;
use crate::pet::{Means, Pet};
use crate::pose::{Foot, Pose};
use crate::props::food::{self, Food, Loose};
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "dizzy";

/// Twice round it within so many seconds (a little less will do: nobody measures). A hand that rests for so long, or goes back so far
/// (radians), begins anew.
const TURNS: f32 = 1.92 * TAU;
const WITHIN: f64 = 3.2;
const PAUSE: f64 = 0.4;
const BACK: f32 = 0.7;
/// What they go round: the middle of its body; not nearer than this, and not further off (duck units).
const MIDDLE: f32 = 0.95;
const NEAR: f32 = 0.35;
const FAR: f32 = 4.2;
/// It has to stand still for so long before it can be done again.
const RESTS: f64 = 40.0;
/// So many turns make it dizzier, and very dizzy; more than that nobody can wind it up.
const MORE: [f32; 2] = [4.0, 7.0];
const MOST: f32 = 9.0;
/// The hand has stopped for so long: off it goes.
const STOPS: f32 = 0.32;
/// So many turns the other way, and it is well again.
const MENDS: f32 = 1.2;
/// How long it goes on turning by itself.
const COASTS: [f32; 3] = [0.95, 1.25, 1.9];

/// Where it staggers: seconds, and how far to its side. At the end of that is the wall.
const WAYS: [&[(f32, f32)]; 3] = [
    &[(0.85, 0.0), (1.35, 0.26), (1.95, 0.56)],
    &[(0.75, 0.0), (1.20, -0.26), (1.62, 0.06), (2.00, 0.30), (2.40, 0.62)],
    &[(0.60, 0.0), (0.92, -0.34), (1.26, 0.10), (1.50, -0.12), (1.74, 0.30), (1.98, 0.66)],
];
/// After the wall: it comes off it; it sits. After that: it says so, gets up, is over (by how dizzy it is).
const PEELS: f32 = 0.34;
const SITS: f32 = 0.74;
const SAYS: f32 = 0.62;
const UPS: [f32; 3] = [3.0, 3.7, 4.9];
/// The dizziest: it snatches one of them out of the air.
const SNAPS: f32 = 3.35;
/// It was mended: so long it is glad about that.
const GLAD: f32 = 3.5;

type Lines = [&'static str; 5];
const BRAVE: Lines = ["转就转，谁怕谁。", "绕我？我也会绕。", "跟得上，闭着眼都行。", "我陀螺转世，你随便。", "你慢了，我等你呢。"];
const FASTER: Lines = ["就这？再、再快点！", "脖、脖子没事！拧着玩！", "我没晕，是你在晃！", "拧紧点，更有嚼劲！", "一点都不——嗝——晕！"];
const GIDDY: [Lines; 3] = [
    ["是地在转，不是我。", "地板，你站稳点。", "谁在这儿放了堵墙？", "我没坐，是地上来了。", "地球自转，你没学过？"],
    ["地你别转了，我数到三。", "三个你都给我站好。", "墙先动的手，你看见了。", "不晕。是屋子喝多了。", "我坐下是让让地板。"],
    ["没晕。……你哪个是你？", "天在下面，没毛病。", "地在转，鱼能作证。", "我好得很，我们都好。", "谁把桌面倒着放的？"],
];
const THANKS: Lines = ["还是地板靠得住，谢了。", "谢谢风，把我吹正了。", "多谢这堵墙，好墙。", "谢谢我自己，真会转。", "谢了，路过的蚂蚁。"];

/// How far a pointer has gone round it: counter-clockwise is more than zero.
#[derive(Clone, Copy, Debug, Default)]
struct Round(Option<f32>);
impl Round {
    /// It is there now (from its feet, duck units, y up): so far it has turned since the last time. None: it is not going round anything.
    fn goes(&mut self, at: Vec2) -> Option<f32> {
        let q = at - vec2(0.0, MIDDLE);
        if !(NEAR..FAR).contains(&q.length()) {
            self.0 = None;
            return None;
        }
        let a = q.y.atan2(q.x);
        let was = self.0.replace(a)?;
        // (One that is suddenly on the other side has not gone round.)
        Some((a - was + 3.0 * PI).rem_euclid(TAU) - PI).filter(|d| d.abs() < 2.0)
    }
}

/// What the pointer has done lately: when, and how far round it was in all. And when the last one of these was over.
#[derive(Clone, Debug)]
pub struct Tally {
    round: Round,
    trail: VecDeque<(f64, f32)>,
    moved: f64,
    over: f64,
}
impl Default for Tally {
    fn default() -> Self {
        Tally { round: Round::default(), trail: VecDeque::new(), moved: f64::MIN, over: f64::MIN }
    }
}
impl Tally {
    /// How far it has gone round, if that is one way all the time, and quick.
    #[optimize(size)]
    fn turned(&mut self, at: Vec2, now: f64) -> f32 {
        let d = self.round.goes(at);
        let sum = self.trail.back().map_or(0.0, |q| q.1);
        if d.is_some_and(|d| d.abs() > 0.004) {
            self.moved = now;
        }
        if d.is_none() || !(0.0..PAUSE).contains(&(now - self.moved)) {
            self.trail.clear();
        }
        let sum = sum + d.unwrap_or(0.0);
        self.trail.push_back((now, sum));
        while self.trail[0].0 < now - WITHIN {
            self.trail.pop_front();
        }
        let goes = sum - self.trail[0].1;
        let far = self.trail.iter().map(|q| (q.1 - self.trail[0].1) * goes.signum()).fold(0.0, f32::max);
        if far - goes.abs() > BACK {
            self.trail.clear();
            self.trail.push_back((now, sum));
            return 0.0;
        }
        goes
    }
}

/// So far round it a hand is on its way round, and does not dawdle there; and for so long after that it has nothing else in mind.
const ROUNDS: f32 = 0.6 * TAU;
const AFTER: f64 = 6.0;
/// Their pointer goes round it, or has just done so: that is no bait (bite.rs).
pub(super) fn winding(s: &Tally, now: f64) -> bool {
    let round = s.trail.back().zip(s.trail.front()).map_or(0.0, |(b, a)| b.1 - a.1);
    round.abs() > ROUNDS || (0.0..AFTER).contains(&(now - s.over))
}

/// In every tick: does somebody wind it up?
#[optimize(size)]
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (now, unit) = (p.now.unix, p.unit());
    let Some(at) = p.hand.pointer.filter(|_| p.means != Means::Touch) else {
        p.brain.daily.turns.trail.clear();
        return None;
    };
    let at = vec2(at.x - p.spot.x, p.spot.y - at.y) / unit;
    let turned = p.brain.daily.turns.turned(at, now);
    let doing = p.doing();
    let s = &mut p.brain.daily.turns;
    if doing == NAME {
        s.over = now;
        s.trail.clear();
        return None;
    }
    if p.hand.busy() || matches!(doing, super::BITE | "carry" | "drop" | keepy::NAME | descend::NAME) {
        // (It hangs from that hand, or has just come off it: what that did then was no going round.)
        s.trail.clear();
        return None;
    }
    let rests = (0.0..RESTS).contains(&(now - s.over));
    if turned.abs() < TURNS || rests || !(doing == "idle" || doing == "tease" || gesture::ALL.contains(&doing)) {
        return None;
    }
    if p.brain.menu > 0.0 || !met(p, 15.0) || !calm(p) {
        return None;
    }
    p.brain.daily.turns.trail.clear();
    Some(Box::new(Dizzy::new(turned / TAU, at)))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Leg { Winds, Coasts, Reels, Glad }

pub struct Dizzy {
    leg: Leg,
    t: f32,
    /// Nobody is there to do it: so many turns, and then back again or not (for the studio).
    plays: Option<(f32, bool)>,
    round: Round,
    /// Which way it is wound: 1 counter-clockwise, as its yaw. How many turns, the most it was, and how dizzy that makes it (0 to 2).
    way: f32,
    wound: f32,
    most: f32,
    level: usize,
    /// Where its beak points, seen from above, without ever starting again at 0; and how far its body is behind that.
    head: f32,
    twist: f32,
    /// Turns a second, just now. Seconds since the hand has gone on. How far it has gone the other way since.
    speed: f32,
    still: f32,
    back: f32,
    /// How it turned when it was let go; where it ends.
    from: Pose,
    begins: [f32; 2],
    ends: f32,
    side: f32,
    says: bool,
    /// Where it was on its way to the wall in the last picture; since when things go round its head, and how large they are.
    x: f32,
    ring: f32,
    shown: f32,
    legs: Legs,
}

fn tells(c: &mut Ctx, name: &'static str, all: &Lines) {
    if c.settings.talk {
        let i = c.bags.open(name, 0, all.len(), c.rng);
        c.say(all[i]);
    }
}

impl Dizzy {
    /// They have gone round it so many turns (more than zero: counter-clockwise), and are there now (duck units from its feet, y up).
    pub fn new(turns: f32, at: Vec2) -> Self {
        let way = turns.signum();
        let q = at - vec2(0.0, MIDDLE);
        // Below it is before it, above it is behind it. Its head goes there the way the pointer goes.
        let head = (q.x.atan2(-q.y) * way).rem_euclid(TAU) * way;
        Dizzy {
            leg: Leg::Winds, t: 0.0, plays: None, round: Round::default(), way, wound: turns.abs(), most: turns.abs(), level: 0, head, twist: 0.0, speed: 1.0, still: 0.0, back: 0.0,
            from: Pose::default(), begins: [0.0; 2], ends: 0.0, side: 1.0, says: false, x: 0.0, ring: 0.0, shown: 0.0, legs: Legs::new(),
        }
    }
    /// For the studio: "2.5", so many turns; "3,back", and then the other way.
    pub fn seen(turns: f32, back: bool, way: f32) -> Self {
        Dizzy { plays: Some((turns, back)), ..Dizzy::new(1.9 * way, vec2(0.0, -1.0)) }
    }
    fn turn(&mut self, leg: Leg, c: &Ctx) {
        (self.leg, self.t, self.from, self.back) = (leg, 0.0, c.was, 0.0);
    }

    /// So far the hand has gone round in this moment, the way it is wound.
    #[optimize(size)]
    fn hand(&mut self, c: &Ctx) -> f32 {
        if let Some((turns, back)) = self.plays {
            let d = TAU * 1.5 * c.dt;
            return if self.leg != Leg::Winds { 0.0 } else if self.wound < turns && self.back == 0.0 { d } else if back { -d } else { 0.0 };
        }
        let at = c.hand.pointer.map(|q| vec2(q.x - c.spot.x, c.spot.y - q.y) / c.unit);
        at.and_then(|q| self.round.goes(q)).unwrap_or(0.0) * self.way
    }

    #[optimize(size)]
    fn goes_on(&mut self, c: &mut Ctx) -> Flow {
        let d = self.hand(c);
        // A hand that trembles does not go back.
        self.back = (self.back - d).max(0.0);
        match self.leg {
            Leg::Winds => self.winds(c, d),
            Leg::Coasts | Leg::Reels if self.back > MENDS * TAU => {
                c.sound(Sound::Squeak, 1.3, 0.5);
                self.mends(c);
                self.glad(c);
            }
            Leg::Coasts => {
                if d > 0.0 && self.t < 0.8 && self.level < 2 && self.still < STOPS {
                    self.turn(Leg::Winds, c);
                }
                self.coasts(c);
            }
            Leg::Reels => return self.reels(c),
            Leg::Glad => {
                self.glad(c);
                if self.t > GLAD { return Flow::Done }
            }
        }
        Flow::Stay
    }

    /// Head first, then the neck, and the rest when it can no longer help it.
    #[optimize(size)]
    fn winds(&mut self, c: &mut Ctx, d: f32) {
        let (t, was) = (self.t, self.wound);
        if d.abs() > 0.3 * c.dt { self.still = 0.0 } else { self.still += c.dt }
        // Nobody has to undo all of it.
        if self.back > 0.5 { self.wound = self.wound.min(MENDS + 1.0) }
        self.wound = (self.wound + if d < 0.0 { 1.5 } else { 1.0 } * d / TAU).clamp(0.0, MOST);
        self.most = self.most.max(self.wound);
        // The more it is wound up, the faster it goes, whatever they do.
        let most = 2.5 * TAU * c.dt;
        let goes = (d * (1.0 + 0.11 * self.wound).min(1.7)).clamp(-most, most);
        self.head += goes * self.way;
        glide(&mut self.speed, goes / TAU / c.dt.max(1e-4), 0.10, c.dt);
        let tight = smooth(0.5, 5.5, self.wound);
        glide(&mut self.twist, lerp(0.75, 2.5, tight) * smooth(0.3, 1.5, self.wound), 0.09, c.dt);
        // One notch of the rubber band after the other.
        if (was * 2.0).floor() != (self.wound * 2.0).floor() {
            c.sound(Sound::Squeak, 0.62 + 0.085 * self.wound, 0.16 + 0.03 * self.wound);
            if self.wound > MORE[0] { c.sound(Sound::Whoosh, 0.8 + 0.06 * self.wound, 0.25) }
        }
        if t >= 0.25 && t - c.dt < 0.25 { tells(c, "dizzy.brave", &BRAVE) }
        if self.wound > MORE[0] && !self.says {
            self.says = true;
            tells(c, "dizzy.faster", &FASTER);
        }
        self.spins(c, 1.0);
        if self.wound < 0.55 && self.back > 0.5 {
            self.mends(c);
        } else if self.still > STOPS || self.wound >= MOST || t > 16.0 {
            self.level = MORE.iter().filter(|m| self.most >= **m).count();
            let on = [1.0, 1.0, -2.0][self.level];
            self.begins = [self.head, self.twist];
            // On to where it looks at us again. Wound up as far as that, it goes off the other way, like a top from its string.
            self.ends = ((self.head * self.way / TAU).ceil() + on) * TAU * self.way;
            self.side = c.side(2.0, 1.3);
            self.turn(Leg::Coasts, c);
            c.sound(Sound::Whoosh, [1.0, 0.85, 1.25][self.level], 0.6);
        }
    }

    /// It goes round: `k` of what that does to it.
    #[optimize(size)]
    fn spins(&self, c: &mut Ctx, k: f32) {
        let (t, w) = (c.t, self.way);
        let (fast, tight) = (smooth(0.4, 2.2, self.speed.abs()) * k, smooth(0.6, 2.1, self.twist.abs()) * k);
        let hard = smooth(2.5, 6.5, self.wound);
        let steps = (self.head - self.twist * w) * 1.5;
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.0, 0.0);
        let twist = self.twist * w;
        p.yaw = self.head - twist;
        // The towel: most of it is in the neck, which gets longer for it.
        p.lean.y = 0.26 * twist;
        p.head.y = 0.74 * twist;
        p.head.z = -w * 0.16 * tight + 0.03 * osc(t, 13.0) * hard * tight;
        p.head.x = 0.10 * tight + 0.10 * fast * osc(t, 1.3);
        p.crane.y = 0.10 * tight;
        p.squash = 1.0 + 0.15 * tight + 0.02 * osc(t, 7.0) * fast;
        p.lean.x = -0.05 * fast;
        // What is loose flies out, and is late.
        for (i, z) in [1.0, -1.0].into_iter().enumerate() {
            p.wing[i].raise = 1.25 * fast + 0.12 * fast * osc(t + 0.3 * i as f32, 6.0);
            p.wing[i].swing = -w * z * 0.5 * fast;
            let step = (steps * z).sin().max(0.0) * smooth(0.1, 0.6, self.speed.abs());
            p.foot[i].at.y = 0.075 * step;
            p.foot[i].pitch = -0.25 * step;
        }
        p.at.y += 0.035 * steps.sin().abs() * fast;
        p.tail = vec2(-w * 0.7 * fast, 0.3 * fast);
        p.tuft = vec2(-w * 0.7 * fast, 0.0);
        mien::SMUG.looking(w * 0.95, 0.15).on(p, k);
        mien::KEEN.looking(w * 0.95, 0.1).on(p, smooth(2.6, 3.6, self.wound) * k);
        if self.wound > 5.2 { mien::TICKLED.on(p, k) }
        p.face.blush += 0.5 * hard * k;
        p.flush = 0.35 * hard * k;
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.16, self.t));
    }

    /// The hand has stopped; it has not.
    #[optimize(size)]
    fn coasts(&mut self, c: &mut Ctx) {
        let (t, len, w) = (self.t, COASTS[self.level], self.way);
        let wait = [0.0, 0.0, 0.34][self.level];
        let u = part(wait, len, t);
        // Quick at first, and it takes its time over the last bit.
        let goes = (1.0 - (1.0 - u) * (1.0 - u)) * if wait > 0.0 { smooth(-0.02, 0.10, u) } else { 1.0 };
        let was = self.head;
        self.head = lerp(self.begins[0], self.ends, goes);
        glide(&mut self.speed, (self.head - was).abs() / TAU / c.dt.max(1e-4), 0.05, c.dt);
        // The neck swings back, and too far, and back.
        let s = (t - wait).max(0.0);
        self.twist = self.begins[1] * (1.0 + 0.10 * part(0.0, wait.max(0.01), t) * (wait / 0.34)) * (-3.2 * s).exp() * (s * TAU * 1.35).cos();
        if self.level == 2 && t >= wait && t - c.dt < wait {
            c.sound(Sound::Burst, 1.15, 0.6);
            c.soft.bounce(2.0);
        }
        for (i, x) in [-0.45, 0.45, 0.0].into_iter().enumerate() {
            let puffs = wait + 0.05 + 0.08 * i as f32;
            if self.level == 2 && t >= puffs && t - c.dt < puffs { c.fx.pop(Bit::Puff, vec2(x, 0.08), c.rng) }
        }
        if t >= wait + 0.18 && t - c.dt < wait + 0.18 { c.sound(Sound::DuangHead, 0.9, 0.6) }
        self.spins(c, 1.0);
        let p = &mut *c.pose;
        // (Going the other way it needs both feet: on one toe.)
        mien::dizzy(t).on(p, smooth(0.0, 0.15, s));
        p.head.z += w * 0.20 * osc(s, 1.1) * smooth(0.0, 0.3, s);
        if t >= len {
            self.head = 0.0;
            self.ring = 0.0;
            self.turn(Leg::Reels, c);
            self.from.yaw = c.pose.yaw.rem_euclid(TAU);
            c.soft.bounce(-1.4);
        }
    }

    #[optimize(size)]
    fn reels(&mut self, c: &mut Ctx) -> Flow {
        let (t, was, n, s) = (self.t, self.t - c.dt, self.level, self.side);
        let at = |x: f32| t >= x && was < x;
        let way = WAYS[n];
        let (wall, far) = way[way.len() - 1];
        let sits = wall + SITS;
        let (up, much) = (sits + UPS[n], [0.7, 1.0, 1.3][n]);
        let over = up + 1.25;
        self.ring += c.dt;
        self.shown = back_out(part(0.05, 0.45, t)) * smooth(up + 0.2, up - 0.1, t);

        // How it goes: a step leads, and all of it falls after that.
        let i = way.partition_point(|q| q.0 <= t).clamp(1, way.len() - 1);
        let ((t0, x0), (t1, x1)) = (way[i - 1], way[i]);
        let step = part(t0, t1, t);
        let off = far - 0.30;
        let x = lerp(x0, x1, smooth(0.15, 1.0, step)) - 0.30 * smooth(wall + PEELS, sits, t) - off * smooth(up + 0.12, up + 0.42, t);
        c.walk.x += s * (x - self.x);
        self.x = x;
        for (q, _) in &way[..way.len() - 1] {
            if q + 0.28 < wall && at(q + 0.28) { c.sound(Sound::Step, 0.9 + 0.15 * osc(*q, 1.7), 0.5) }
        }
        if at(wall) {
            c.soft.slam(vec3(s * [0.65, 0.75, 0.90][n], 0.0, 0.0));
            c.sound(Sound::Bonk, [1.1, 1.0, 0.85][n], 0.8);
            c.fx.pop(Bit::Puff, vec2(s * 0.75, 1.1), c.rng);
        }
        if at(wall + PEELS) { c.sound(Sound::Slide, 0.9, 0.35) }
        if at(sits) {
            c.soft.bounce(-3.6);
            c.soft.kick(Node::Belly, vec3(0.0, -2.6, 1.0));
            c.soft.kick(Node::Head, vec3(0.0, -1.4, 0.0));
            c.sound(Sound::Thud, 0.95, 0.7);
            c.sound(Sound::DuangBelly, [1.0, 0.92, 0.8][n], 0.8);
            [-0.5, 0.5].into_iter().for_each(|x| c.fx.pop(Bit::Puff, vec2(x, 0.08), c.rng));
        }
        if at(sits + SAYS) { tells(c, ["dizzy.one", "dizzy.two", "dizzy.three"][n], &GIDDY[n]) }
        if at(up + 0.34) { c.soft.bounce(-1.7) }
        if n == 2 && at(sits + SNAPS) { c.sound(Sound::Crunch, 1.2, 0.5) }
        if n == 2 && at(sits + SNAPS + 0.55) { c.sound(Sound::Gulp, 1.0, 0.7) }

        // The world goes round, and it with it.
        let giddy = smooth(0.0, 0.25, t) * smooth(up + 0.1, up - 0.7, t);
        let hz = [0.75, 0.62, 0.9][n];
        let (a, b) = (osc(t, hz), osc(t + 0.25 / hz, hz));
        let down = k!(t - sits; -0.34 0, -0.22 -0.25, 0 1, 99 1) * k!(t - up; -0.12 1, 0.06 1.08, 0.26 -0.2, 0.46 0);
        let feet = part(sits - 0.28, sits + 0.06, t) * part(up + 0.22, up - 0.10, t);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.0, 0.0);
        mien::dizzy(t).on(p, smooth(up - 0.15, up - 0.4, t));
        let walks = smooth(way[0].0 - 0.1, way[0].0 + 0.2, t) * smooth(sits, wall + PEELS, t);
        p.yaw = s * 0.42 * walks;
        p.head = vec3(0.10 * b, 0.10 * a, 0.20 * a * self.way) * giddy * much;
        p.lean = vec3(0.05 * b, 0.0, -0.10 * a * self.way) * giddy * much;
        p.hips.x = 0.05 * a * self.way * giddy;
        for (i, z) in [1.0, -1.0].into_iter().enumerate() {
            p.wing[i].raise = (0.45 + 0.35 * z * a) * giddy + 0.55 * walks * (0.8 + 0.4 * z * b);
        }
        // Each foot where it was put, whatever is above it.
        if t < wall {
            for i in 0..2 {
                let (mine, leads) = ((i == 0) == (s > 0.0), (way.len() - way.partition_point(|q| q.0 <= t)).is_multiple_of(2));
                let (on, lift) = if t < t0 { (x0, 0.0) } else if mine == leads { (lerp(x0, x1, smooth(0.0, 0.55, step)), bump(part(0.0, 0.58, step))) } else { (lerp(x0, x1, smooth(0.62, 1.0, step)), bump(part(0.60, 1.0, step))) };
                let by = s * (on - x);
                p.foot[i].at = vec3(by * p.yaw.cos(), 0.11 * lift, by * p.yaw.sin());
                p.foot[i].pitch = -0.3 * lift;
            }
            // It falls where it goes: that is what legs are for.
            let falls = (x1 - x0).signum() * bump(step) * if t > t0 { 1.0 } else { 0.0 };
            p.lean.z -= s * 0.22 * falls * much;
            p.head.z += s * 0.16 * falls;
            p.lean.x += 0.05 * bump(step);
        }
        // Flat against the wall for a moment.
        let stuck = hold(t - wall + 0.02, PEELS + 0.14, 0.03, 0.20);
        if stuck > 0.0 {
            p.lean.z -= s * 0.13 * stuck;
            p.head.z += s * 0.26 * stuck;
            p.squash += 0.09 * stuck;
            p.wing.iter_mut().for_each(|w| w.raise += 0.7 * stuck);
            if t < wall + 0.3 { mien::TICKLED.on(p, 1.0) }
        }
        // Down. (The dizziest runs out like dough first.)
        let dough = if n == 2 { k!(t - sits; 0 0, 0.10 1, 1.25 0.9, 1.6 -0.25, 1.85 0) } else { 0.0 };
        p.squash += -0.07 * down.max(0.0) + 0.07 * (-down).max(0.0) - 0.30 * dough;
        p.lean.x += 0.13 * down.max(0.0) - 0.12 * k!(t - up; 0 0, 0.14 1, 0.4 0);
        p.hips.y = -(self.legs.belly(p) + 0.04) * down;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let pitch = 1.05 + 0.12 * osc(t + 0.4 * i as f32, 1.2) + 0.25 * dough;
            *f = tread(f, &Foot { at: vec3([0.10, -0.10][i], 0.02, 0.46), pitch, yaw: 0.30 }, feet);
        }
        p.wing.iter_mut().for_each(|w| w.raise += 0.9 * k!(t - sits; -0.3 0, -0.05 1, 0.4 0) + 0.6 * bump(part(up, up + 0.5, t)));
        // It speaks with its beak high, and has a look at the ground: stay.
        let says = hold(t - sits - SAYS, 1.0, 0.12, 0.2);
        p.beak = p.beak.max(0.35 * says * (0.5 + 0.5 * osc(t, 5.0)));
        p.head.x += 0.10 * says - 0.20 * hold(t - sits - SAYS - 1.15, 0.7, 0.15, 0.2);
        if n == 2 {
            let u = t - sits - SNAPS;
            p.head.x += 0.30 * hold(u + 0.30, 0.45, 0.15, 0.12);
            p.beak = p.beak.max(0.9 * hold(u + 0.25, 0.25, 0.10, 0.05));
            p.cheek = [0.9 * hold(u, 0.5, 0.05, 0.15), 0.4 * hold(u, 0.5, 0.05, 0.15)];
            p.gulp = part(0.5, 1.2, u);
        }
        // Up again: it shakes it off, and nothing was the matter.
        let shakes = hold(t - up - 0.42, 0.42, 0.08, 0.16) * osc(t - up, 5.5);
        p.head.y += 0.34 * shakes;
        p.tail.x += 0.5 * shakes;
        mien::SPEECHLESS.looking(0.0, 0.0).on(p, hold(t - up + 0.25, 1.0, 0.1, 0.2));
        mien::SMUG.looking(s * 0.7, 0.2).on(p, smooth(up + 0.80, up + 0.92, t));
        p.curious = smooth(up + 0.9, over, t);
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.14, t));
        if t < over { Flow::Stay } else { Flow::Done }
    }

    /// Turned back: the last bit goes by itself.
    #[optimize(size)]
    fn mends(&mut self, c: &mut Ctx) {
        self.begins = [c.pose.yaw, self.twist];
        self.turn(Leg::Glad, c);
        self.from = *c.pose;
        self.from.yaw = (self.from.yaw + PI).rem_euclid(TAU) - PI;
        c.soft.bounce(1.8);
        c.sound(Sound::DuangHead, 1.2, 0.7);
    }

    /// It was the floor that has helped.
    #[optimize(size)]
    fn glad(&mut self, c: &mut Ctx) {
        let (t, was, s) = (self.t, self.t - c.dt, -self.way);
        let at = |x: f32| t >= x && was < x;
        self.shown = (self.shown - c.dt / 0.2).max(0.0);
        if at(0.55) {
            c.sound(Sound::Sigh, 1.15, 0.4);
            c.fx.blow(vec2(0.44 * s, 0.98), vec2(1.1 * s, -0.25), 0.9, c.rng);
        }
        if at(1.25) { tells(c, "dizzy.thanks", &THANKS) }
        let p = &mut *c.pose;
        (p.life, p.curious) = (smooth(GLAD - 0.6, GLAD, t), smooth(GLAD - 0.6, GLAD, t));
        // Straight again, a little too far, and there.
        let rings = (-4.0 * t).exp() * (t * TAU * 1.9).cos() * smooth(0.0, 0.1, t);
        p.head.y = s * 0.5 * rings;
        p.head.z = -s * 0.12 * rings;
        p.at.y += 0.13 * bump(part(0.02, 0.34, t));
        p.squash = 1.0 + 0.08 * bump(part(0.0, 0.25, t)) - 0.09 * bump(part(0.32, 0.55, t)) - 0.05 * hold(t - 0.55, 0.55, 0.15, 0.2);
        mien::SURPRISED.looking(0.0, 0.0).on(p, smooth(0.55, 0.4, t));
        mien::BLISS.on(p, hold(t - 0.5, 0.65, 0.1, 0.1));
        // A bow, and it is not for them.
        let bows = hold(t - 1.2, 1.7, 0.2, 0.3);
        mien::SMILE.looking(s * 0.6, -0.95).on(p, bows);
        p.yaw = s * 0.30 * bows;
        p.lean.x += 0.10 * bows + 0.09 * hold(t - 1.5, 0.5, 0.15, 0.25);
        p.head.x -= 0.20 * bows + 0.16 * hold(t - 1.5, 0.5, 0.15, 0.25);
        p.tail = vec2(0.6 * osc(t, 3.2) * bows, 0.3 * bows);
        p.wing[(s < 0.0) as usize].raise += 0.75 * bows;
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.30, t));
    }

    /// Its own things go round its head: what, how far out (1: as usual), which way, and where in the round.
    fn things(&self) -> &'static [(Thing, f32, f32, f32)] {
        use Thing::*;
        const ALL: [(Thing, f32, f32, f32); 7] =
            [(Dish(5), 1.0, 1.0, 0.0), (Grain, 1.0, 1.0, 0.36), (Grain, 1.0, 1.0, 0.68), (Dish(1), 1.0, 1.0, 0.52), (Grain, 1.0, 1.0, 0.84), (Pea, 1.45, -1.3, 0.2), (Dish(0), 1.45, -1.3, 0.7)];
        &ALL[..[3, 5, 7][self.level]]
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Thing { Dish(usize), Grain, Pea }

impl Act for Dizzy {
    fn name(&self) -> &'static str {
        NAME
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, up: 2.95, ..Room::default() }
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y + p.hips.y.min(0.0) + 0.42 * self.shown.clamp(0.0, 1.0)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // They want something else.
        if c.menu || c.hidden || c.world.typing || c.world.hush || c.brooding.is_some() {
            return Flow::Done;
        }
        self.t += c.dt;
        self.goes_on(c)
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.shown = (self.shown - dt / 0.2).min(1.0);
        self.ring += dt;
        self.shown > 0.0
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.shown < 0.02 || !matches!(self.leg, Leg::Reels | Leg::Glad) {
            return;
        }
        let cam = &cam.worn();
        let way = WAYS[self.level];
        let u = self.t - way[way.len() - 1].0 - SITS - SNAPS;
        let (top, beak) = (rig.hook(Hook::Crown), rig.hook(Hook::Beak).translation);
        // The ring nods as its head does, only half as much.
        let tip = Quat::IDENTITY.slerp(Quat::from_mat3a(&top.matrix3), 0.5);
        for (i, &(thing, far, goes, from)) in self.things().iter().enumerate() {
            let a = (from + self.ring * goes * [0.62, 0.75, 0.95][self.level]) * TAU * self.way;
            let r = 0.50 * far * self.shown;
            let high = 0.17 + 0.10 * (far - 1.0) + 0.035 * osc(self.ring + from, 1.6);
            let mut at = Vec3::from(top.translation) + tip * vec3(r * a.sin(), high, r * a.cos());
            let mut size = self.shown.min(1.0) * match thing { Thing::Dish(0) => 0.62, Thing::Dish(_) => 0.80, Thing::Grain => 0.075, Thing::Pea => 0.085 };
            let mut ahead = if self.way * goes > 0.0 { a } else { a + PI };
            if self.leg == Leg::Reels && self.level == 2 && i == 0 && u > -0.22 {
                // (Held across its beak: so there is a whole fish to be seen.)
                ahead = PI * 2.0 * (ahead / TAU).round();
                at = at.lerp(beak.into(), smooth(-0.22, 0.0, u));
                size *= smooth(0.34, 0.20, u);
            }
            if size < 0.01 { continue }
            // Head first, the way they swim.
            let turn = tip * Quat::from_euler(EulerRot::YXZ, ahead, 0.0, 0.25 * osc(self.ring + from, 2.1));
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
            match thing {
                Thing::Dish(k) => Food::new(k).draw(rig, &place, 0.0, cam),
                Thing::Grain => food::loose(Loose::Grain, rig, &place, cam),
                Thing::Pea => food::loose(Loose::Pea, rig, &place, cam),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_says_is_short() {
        for l in [BRAVE, FASTER, GIDDY[0], GIDDY[1], GIDDY[2], THANKS].as_flattened() {
            assert!(l.chars().count() <= 16 && l.ends_with(['。', '！', '？', '…', '—']), "{l}");
        }
    }
}
