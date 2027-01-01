//! The gym. It has a stick with something to eat on both ends, and calls that a barbell. People press the stick down, or the duck
//! itself, and let go: up it goes, duck and all. At the top it steals a bite, so the thing gets lighter and lighter; it says that it is getting stronger. When
//! one end is gone the other one pulls it over, and somebody has to hold the stick level until that is eaten, too. And in the end one
//! single pea lands on its tuft, and that is too much for it.
//!
//! Here is what goes on between the two of them. How it ends is in ends.rs; what it does before and after, and when nobody looks, is in
//! aside.rs. All of it goes by its own clock (`Gym::u`), which stands still while it looks at somebody who has poked it.
use super::heft::Heft;
use super::nudge::{Nudge, Wait};
use super::{Both, Deed, NONE};
use crate::acts::keys::{k, osc, wings};
use crate::acts::{Act, Ctx, Flow, Reach, Room, Touch};
use crate::canvas::{ink, Canvas};
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::mood::Mood;
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::bar::{self, seen, Bar, Plate, BITES};
use crate::props::chick::Chick;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::{Node, Soft};
use crate::synth::Sound;
use crate::text;
use crate::util::{self, back_out, bump, glide, hold, lerp, Wob};
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

mod aside;
mod ends;

pub const DEED: Deed = Deed {
    name: "gym",
    menu: "健身",
    far: |p| if p.times > 0 { format!("（共 {} 下）", p.far) } else { "（它说88个）".into() },
    lesson: true,
    feels: ["在练劲，劲说它在路上", "正健身，圆的也算结实"],
    says: &[
        ("gym.ready", &["就十个，看好了。", "很沉，我先适应一下。", "小意思。先喘口气。", "这根归我管。"]),
        ("gym.nudge", &["按一下杠铃。", "杠铃有点闲。", "差你一只手。", "压一下试试。"]),
        ("gym.eat", &["不是我吃的，它自己轻了。", "这头自己少了一口。", "太轻，我怕它飘。", "刚才那声是骨气。"]),
        ("gym.tilt", &["歪了。我给它吃平。", "它想往那边去。", "两边要讲公平。", "我圆，所以晃得好看。"]),
        ("gym.flat", &["这一粒，比杠铃沉。", "扁着也算练。", "刚才在练趴下。", "它先动的手。"]),
        ("gym.flex", &["一块，整块的。", "硬的。你别按就是。", "看见没，刚才那个。", "肌肉，圆的那种。"]),
        ("gym.drop", &["它只是不爱绷着。", "它自己要下来的。", "刚才是硬的，我记得。", "肌肉在里面，它怕生。"]),
        ("gym.done", &["越练越轻，是我强了。", "铁呢？练没了。", "翅膀没收，先晾一会儿。", "今天的劲，明天到。"]),
        ("gym.hang", &["我没停，在等劲到。", "没睡，我闭着眼使劲。", "眼皮更沉，先举眼皮。", "Z是我使劲的声音。"]),
        ("gym.sit", &["坐着举，也是举。", "歇一下，杠铃累了。", "今天轮到屁股练。", "坐低点，它少走点路。"]),
        ("gym.count", &["二后面就是十，我数过。", "十个。信我。", "前九个，睡着数的。", "中间那些，算送的。"]),
        ("gym.lazy", &["一，二，八，九，十。", "呆毛在练，我看着。", "脚踩着，也算一下。", "呆毛也练了，它最累。"]),
        ("gym.ears", &["这是耳朵。", "耳朵，刚长的。", "两只耳朵，都没听见。", "新耳朵，有点沉。"]),
        ("gym.nap", &["嘘。杠铃睡着了。", "它刚躺下。", "小声点，它还没醒。", "它请假了，我准的。"]),
        ("gym.behind", &["背后？背后没有杠铃。", "我背后是风景。", "就我一个，真的。", "那是我的影子，硬的。"]),
        ("gym.no", &["不练。……杠铃先动的。", "先说好，就三个。", "太轻，不想举。", "脚下班了。"]),
        ("gym.next", &["上回练的，翅膀还记着。", "不酸，是它想歇会儿。", "劲还没到，先到了一点。", "我今天站着都像在练。", "翅膀请了半天假。"]),
    ],
    ends: &["pancake", "rocket", "flex"],
    rare: &["chick", "floats"],
    low: 0.37,
    balks: &[
        ("gym.ears", || Box::new(aside::Balks::new(aside::Way::Ears))),
        ("gym.nap", || Box::new(aside::Balks::new(aside::Way::Nap))),
        ("gym.behind", || Box::new(aside::Balks::new(aside::Way::Behind))),
    ],
    mark: Some((1200.0, || Box::new(aside::Pumped::default()))),
    next: Some(|| Box::new(aside::Sore::default())),
    alone: Some(|| Box::new(aside::Secret::default())),
    // (Nothing beside people who work: something that goes up and down at the edge of their eye is what they would least like.)
    new: |with| Box::new(Gym::new(with)),
    ..NONE
};

/// How high it hops with each of its lifts (duck units): with every bite it goes higher.
const HIGH: [f32; 6] = [0.12, 0.13, 0.17, 0.22, 0.28, 0.34];
/// What it counts meanwhile, and in the end. It leaves some out; and before a ten there is always time for one more bite.
const COUNTS: [&str; 6] = ["1", "2", "8", "9", "9.5", "9.9"];
const LAST: &str = "10";
/// So many it has done with that, whoever counts.
const TEN: u32 = 10;
/// The first lifts are honest; from then on it has a bite at the top.
const HONEST: usize = 2;
/// What may happen half way through (`Both::pick`).
const SLIPS: [&str; 4] = ["hang", "count", "tuft", "sit"];
/// So long it can keep itself up on one foot when nobody holds the heavy end for it; and when they have held it once and then wait what
/// comes of that.
const FALLS: [f32; 2] = [6.0, 2.2];
/// It tips over first, and that has to be seen: a hand that has been too quick for that is on the stick from then on.
const TIPS: f32 = 0.45;
/// The cross.
const CROSS: Vec2 = Vec2::new(1.35, 2.05);
/// So far all of this reaches to the right, and to the left: the cross; and the stick, pushed through its wings until the right end is
/// at its beak.
const REACHES: [f32; 2] = [1.50, 1.75];

/// What it is at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// It pulls the thing out from behind its back and gets it up under its beak.
    Fetch,
    /// It holds it, and up and down it goes with their hand.
    Lift,
    /// One of `SLIPS`: it has better things to do.
    Slip(usize),
    /// One end is gone, the other one pulls it over: somebody has to hold it level.
    Tilt,
    /// Nobody has: over it goes, and eats lying there.
    Falls,
    /// Nobody has pressed anything: it lets its tuft do it.
    Lazy,
    /// The bare stick, up in the air.
    Show,
    End(&'static str),
}

/// Their hand on the stick.
#[derive(Clone, Copy, Debug)]
struct Press {
    from: Vec2,
    to: Vec2,
    t: f32,
    /// They have let go of it.
    off: bool,
    /// It is not on the stick but on the duck. That means the same; only it is the stick alone that gives way as long as a finger is there:
    /// if it went into its knees, its flesh would be drawn out.
    body: bool,
    /// The stick has given way to it.
    felt: bool,
}

/// A number that pops up beside its head, so far to the left.
struct Count {
    words: &'static str,
    t: f32,
    x: f32,
}
const FLIES: f32 = 0.95;
/// How large its letters are (duck units), and what colour they have.
const SIZE: f32 = 0.42;
const RED: u32 = 0xF2643A;

pub struct Gym {
    both: Both,
    at: At,
    /// Seconds since that has begun, and since the step before.
    u: f32,
    dt: f32,
    /// How everything was when that began, and how fast it glides over from there.
    old: Option<(Pose, Bar, [Reach; 2])>,
    glides: f32,
    /// How it stood in the last picture. What begins before the pose of this one is there glides over from that.
    last: Pose,
    /// People know how it goes; it is the third time within ten minutes.
    knows: bool,
    begun: bool,
    over: bool,

    bar: Bar,
    plate: Plate,
    /// Bites of the right end and of the left one.
    eaten: [usize; 2],
    /// Its ends are late, what hangs on them swings, and it tips to the heavier side.
    ends: Wob,
    sways: Wob,
    tips: Wob,
    /// Lying on its side it has the stick upright. What is stuck on that leans less (radians).
    upright: f32,
    reach: [Reach; 2],

    press: Option<Press>,
    /// They have pressed it in this very step; and so often in all.
    fresh: bool,
    hands: u32,
    /// Fingers held the duck itself in the step before; and those were as good as on the stick.
    pinched: bool,
    leans: bool,
    /// Seconds since they have pressed the stick while it lay on its head.
    knock: f32,
    wait: Wait,
    /// It shows them what to do: seconds since then, in which of its ways, and how often it has.
    shows: f32,
    nth: usize,
    turn: usize,
    /// How deep it is in its knees: 0 it stands, 1 deeper it cannot go, less than 0 it stretches. Off the ground: seconds since it has
    /// taken off; else since it has landed.
    deep: Wob,
    fly: Option<f32>,
    land: f32,
    reps: usize,
    /// Seconds since it has had a bite.
    chews: f32,
    /// Which end that was from, and how full its cheeks were before it.
    bitten: usize,
    full: f32,
    slip_at: usize,
    asleep: bool,
    /// So level somebody holds the stick for it, 0 to 1; so long it has eaten there; and so long they still hold it.
    level: f32,
    feast: f32,
    held: f32,
    /// Seconds since anybody has held it.
    idle: f32,
    /// Which end each nod of its tuft takes something from, when it does it alone.
    nods: Vec<usize>,

    counts: Vec<Count>,
    /// A number that has fallen to the ground: what it is, where, and how much of it is left.
    fallen: Option<(&'static str, Vec2, f32)>,
    /// The pea: where it is, or none yet. On its tuft it goes where that goes.
    pea: Option<Vec3>,
    crowned: bool,
    /// Where it was when it lay there last: from there it flies.
    flung: Vec3,
    /// How the last scene goes on: seconds since people, or a sneeze, have freed it. They have pressed before it was flat: that is not
    /// forgotten.
    freed: Option<f32>,
    early: bool,
    /// It says how hard its belly is, and not afterwards why it is not.
    brags: bool,
    chick: Option<Chick>,

    /// Half as high as a press on the stick may be (duck units), and where the pea can be pressed.
    wide: f32,
    /// So far it hops aside (duck units) while it pulls the thing out, close to the edge of the screen; and so much of that it has done.
    aside: f32,
    went: f32,
    /// So much is missing on the left even then: when the stick is pushed through that way, it hops as much to the right.
    short: f32,
    /// So far from it, to the right and to the left, the pea is there at all: it comes out of nothing and gets lost before the screen
    /// ends.
    edge: [f32; 2],
    /// How much the stick lies on its head, and how much it is in its beak: there it goes wherever those go. And where it is to be.
    rests: [f32; 2],
    goal: [f32; 2],
    /// So far beside the stick a click is still for it, though nobody sees anything there (duck units).
    rim: f32,
    /// Seconds since it was cut short.
    gone: Option<f32>,
}

/// As in util.rs. There they are made for the many points of a picture; here they are all over the place, and one copy will do.
#[inline(never)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}

/// A spring goes on. (See `Wob::step`.)
#[inline(never)]
fn wobbles(w: &mut Wob, goal: f32, hz: f32, damp: f32, dt: f32) {
    w.step(goal, hz, damp, dt);
}

/// Both wings on the stick, so far out: under it, tips up, as one holds something heavy before one's chest.
#[inline(never)]
fn grips(b: &Bar, mid: Vec2, out: f32) -> [Reach; 2] {
    [1.0f32, -1.0].map(|m| {
        let s = ((mid.x + m * out - b.at.x) / (bar::LONG * b.roll.cos() * b.yaw.cos()).max(0.2)).clamp(-0.98, 0.98);
        Reach { to: b.spot(s) + Vec3::new(0.0, 0.055, -0.045), along: Vec3::new(0.4 * m, 0.9, 0.2), out: Vec3::new(0.2 * m, 0.2, 1.0), round: 0.0, grip: b.size }
    })
}
/// So firmly both of them hold on to it.
fn firmly(wings: &mut [Reach; 2], grip: f32) {
    wings.iter_mut().for_each(|r| r.grip = grip);
}
fn mix(a: &[Reach; 2], b: &[Reach; 2], t: f32) -> [Reach; 2] {
    std::array::from_fn(|i| {
        let (a, b) = (&a[i], &b[i]);
        // (A wing that does nothing yet comes from nowhere in particular.)
        let a = if a.grip > 0.0 { *a } else { Reach { grip: 0.0, ..*b } };
        let b = if b.grip > 0.0 { *b } else { Reach { grip: 0.0, ..a } };
        Reach { to: a.to.lerp(b.to, t), along: a.along.lerp(b.along, t), out: a.out.lerp(b.out, t), round: lerp(a.round, b.round, t), grip: lerp(a.grip, b.grip, t) }
    })
}

/// So far it has to go to the right (less than 0: to the left) until there is room for all of this on both sides of it. (On a telephone it
/// stands in the middle. Afterwards it walks home, as after everything.)
fn makes_room(c: &Ctx) -> f32 {
    let (left, right) = (c.free(-1.0), c.free(1.0));
    let short = [REACHES[0] - right, REACHES[1] - left];
    if short[0] + short[1] > 0.0 { 0.5 * (right - left) } else { short[1].max(0.0) - short[0].max(0.0) }
}
/// Close to the edge of the screen: until it has hopped far enough away from that, it keeps the thing further in. (`room`: how much
/// there is on the right, and on the left.)
fn keeps_in(b: &mut Bar, room: [f32; 2]) {
    for (s, room) in [1.0f32, -1.0].into_iter().zip(room) {
        b.at.x -= s * (s * b.spot(s).x + 0.42 * b.size - room).max(0.0);
    }
}
/// Before its chest, under its beak; and how it goes down with it.
#[inline(never)]
fn held(deep: f32) -> Bar {
    let down = deep.max(0.0);
    Bar::new(Vec3::new(0.0, 0.80 - 0.30 * down + 0.30 * (-deep).max(0.0), 0.64), 0.0, 0.0, 0.07 + 0.07 * down)
}
/// The stick has slid through its wings, and what is on the right end is below its beak: its eyes stay clear of that. (`side` -1: the
/// left one.)
fn bites(side: f32) -> Bar {
    Bar::new(Vec3::new(-0.42 * side, 0.71, 0.76), 0.155 * side, 0.20 * side, 0.02)
}
/// Up in the air with it! So far its wings do not reach, and it lies on its head: on the front edge of the top, before its tuft, where
/// all of it is to be seen. (A spot of the duck at rest.)
const CROWN: Vec3 = Vec3::new(0.0, 1.870, 0.205);
/// And so it holds it in its beak.
const BITTEN: Vec3 = Vec3::new(0.0, look::JAW.y + 0.015, 0.775);

/// A spot on its front, as `Rig::front` wants it: where it is while the duck stands still, and the way out of it there. And how far it
/// comes out when the cheek on either side is full.
fn spot(x: f32, y: f32) -> Option<((Vec3, Vec3), [Vec3; 2])> {
    #[inline(never)]
    fn skin(p: Vec3) -> f32 {
        look::skin(p)
    }
    let z = (0..60).map(|k| 1.2 - 0.02 * k as f32).find(|z| skin(Vec3::new(x, y, *z)) < 0.0)?;
    let at = Vec3::new(x, y, z);
    let by = |d: Vec3| skin(at + 0.01 * d) - skin(at - 0.01 * d);
    let out = Vec3::new(by(Vec3::X), by(Vec3::Y), by(Vec3::Z)).normalize_or_zero();
    let puffs = [Node::CheekL, Node::CheekR].map(|n| {
        let (mid, reach) = look::NODES[n as usize];
        // (As the rig blows them up.)
        out * 0.17 * (-(at - mid).length_squared() / (2.0 * reach * reach)).exp()
    });
    Some(((at, out), puffs))
}
/// The pose as people will see it: sad, it hangs its head, and its chest comes out below that; and after a meal its belly is round.
fn worn(mood: &Mood, p: &Pose) -> Pose {
    let mut p = *p;
    mood.wear(&mut p);
    p.breath += crate::pet::ROUND * mood.plump();
    p
}
/// So much further to the front the stick has to be to lie against its belly, and not in it, however that is squashed, bent and
/// stuffed, and however it wobbles just now.
fn clears(rig: &Rig, soft: &Soft, p: &Pose, b: &Bar) -> f32 {
    thread_local!(static FRONT: (Vec<(Vec3, Vec3)>, Vec<[Vec3; 2]>) = {
        let (mut spots, mut puffs) = (Vec::new(), Vec::new());
        for i in 0..110 {
            if let Some((at, q)) = spot(0.15 * (i % 11 - 5) as f32, 0.10 * (i / 11 + 3) as f32) {
                spots.push(at);
                puffs.push(q);
            }
        }
        (spots, puffs)
    });
    let wide = (bar::LONG * b.roll.cos() * b.yaw.cos()).max(0.1);
    let deep = |q: Vec3| {
        let s = (q.x - b.at.x) / wide;
        let at = b.spot(s);
        if s.abs() < 1.0 && (at.y - q.y).abs() < 0.09 { q.z + bar::THICK + 0.03 - at.z } else { 0.0 }
    };
    FRONT.with(|(spots, puffs)| rig.front(p, soft, spots).zip(puffs).map(|(at, q)| deep(at + q[0] * p.cheek[0] + q[1] * p.cheek[1])).fold(0.0, f32::max))
}

/// From behind its back to where it holds it, and there again (`k`: 0 to 1): upright round its side, and never through the duck.
fn round(behind: &Bar, k: f32, to: &Bar) -> Bar {
    const SIDE: Bar = Bar::new(Vec3::new(0.85, 0.85, 0.20), 1.40, 0.20, 0.0);
    let mut b = behind.mix(&SIDE, smooth(0.0, 0.50, k)).mix(to, smooth(0.45, 1.0, k));
    b.at.z += 0.45 * bump(part(0.45, 1.0, k));
    b
}

/// One hop: it takes off, hangs up there for as long as it takes to have a bite, and comes down.
struct Leap {
    high: f32,
    hangs: f32,
}
impl Leap {
    /// Seconds until it is off the ground; and from there to the top.
    const OFF: f32 = 0.09;
    fn rise(&self) -> f32 {
        0.10 + 0.26 * self.high
    }
    fn lands(&self) -> f32 {
        Self::OFF + 2.0 * self.rise() + self.hangs
    }
    fn top(&self) -> f32 {
        Self::OFF + self.rise()
    }
    /// How deep in its knees it is, and how high.
    fn at(&self, f: f32) -> (f32, f32) {
        let (rise, top) = (self.rise(), self.top());
        let up = part(Self::OFF, top, f);
        let down = part(top + self.hangs, self.lands(), f);
        let deep = lerp(1.0, -0.30, part(0.0, Self::OFF, f).powi(2)) * (1.0 - smooth(top, top + rise, f));
        (deep, self.high * (up * FRAC_PI_2).sin() * (1.0 - down * down))
    }
}

impl Gym {
    pub fn new(with: &str) -> Self {
        Gym {
            both: Both::new("gym", with),
            at: At::Fetch,
            u: 0.0,
            dt: 0.0,
            old: None,
            glides: 0.18,
            last: Pose::default(),
            knows: false,
            begun: false,
            over: false,
            bar: Bar { size: 0.0, ..aside::HIDDEN },
            plate: Plate::of(0),
            eaten: [0; 2],
            ends: Wob::default(),
            sways: Wob::default(),
            tips: Wob::default(),
            upright: 0.0,
            reach: Default::default(),
            press: None,
            fresh: false,
            hands: 0,
            pinched: false,
            leans: false,
            knock: 9.0,
            wait: Wait::default(),
            shows: 9.0,
            nth: 0,
            turn: 0,
            deep: Wob::default(),
            fly: None,
            land: 9.0,
            reps: 0,
            chews: 9.0,
            bitten: 0,
            full: 0.0,
            slip_at: HONEST,
            asleep: false,
            level: 0.0,
            feast: 0.0,
            held: 0.0,
            idle: 0.0,
            nods: Vec::new(),
            counts: Vec::new(),
            fallen: None,
            pea: None,
            crowned: false,
            flung: Vec3::ZERO,
            freed: None,
            early: false,
            brags: false,
            chick: None,
            wide: 0.2,
            aside: 0.0,
            went: 0.0,
            short: 0.0,
            edge: [1.60; 2],
            rests: [0.0; 2],
            goal: [0.0; 2],
            rim: 0.0,
            gone: None,
        }
    }
    /// The one step in which that moment of its clock comes.
    #[inline(never)]
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    /// From here on it is at that, and glides over within so many seconds.
    #[inline(never)]
    fn go(&mut self, at: At, glides: f32, pose: &Pose) {
        (self.at, self.u, self.glides) = (at, 0.0, glides);
        self.old = Some((*pose, self.bar, self.reach));
        self.shows = 9.0;
        self.fly = None;
        (self.upright, self.level) = (0.0, 0.0);
    }
    fn begin(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.knows = past.times >= 2;
        self.wait = Wait::new(self.knows);
        self.plate = Plate::of(past.step);
        self.aside = makes_room(c);
        self.short = (REACHES[1] - c.free(-1.0) - self.aside).clamp(0.0, 0.3);
        self.slip_at = if c.rng.chance(0.5) { HONEST } else { HONEST + 2 };
        if self.both.tired() {
            // It begins where it always gets to, and that end has been bitten off by somebody.
            (self.reps, self.eaten, self.slip_at) = (HONEST + 2, [2, 0], 0);
        }
    }
    /// Fingers on the duck itself, when it is their turn: whoever presses that means the stick, and it takes them for that. (It does not
    /// look at them askance then: this comes before `Both::step`, which would hear of it.)
    fn leaned(&mut self, c: &mut Ctx) {
        let hold = c.hand.hold.filter(|h| !h.lifted);
        let was = std::mem::replace(&mut self.pinched, hold.is_some());
        let new = hold.is_some_and(|h| h.time == 0.0) && (!was || c.poke.is_some());
        if self.leans && (new || hold.is_none()) {
            self.leans = false;
            c.poke = None;
            self.press.iter_mut().filter(|q| q.body).for_each(|q| q.off = true);
        }
        // (Under the pea it does not look askance at anybody: whoever pokes it wants to help.)
        if self.sinking() && c.poke.take().is_some() {
            self.presses_on(c);
        }
        if !self.yours() {
            return;
        }
        // (A quick one has come and gone since the last step.)
        let quick = !was && hold.is_none() && c.poke.take().is_some();
        if new || quick {
            let at = c.hand.pointer.map_or(Vec2::Y, |p| (p - c.spot) / c.unit * Vec2::new(1.0, -1.0));
            self.press = Some(Press { from: at, to: at, t: 0.0, off: quick, body: true, felt: false });
            (self.fresh, self.leans) = (true, new);
        }
    }
    /// What becomes of all presses: the stick itself, or the pea on its head.
    fn hand(&mut self, c: &mut Ctx) {
        for t in c.touches {
            match *t {
                Touch::Down(p) if !self.both.wants(p) => {
                    self.press = Some(Press { from: p, to: p, t: 0.0, off: false, body: false, felt: false });
                    self.fresh = true;
                }
                Touch::Move(p) => self.press.iter_mut().filter(|q| !q.off).for_each(|q| q.to = p),
                Touch::Up(p) => self.press.iter_mut().filter(|q| !q.off).for_each(|q| (q.to, q.off) = (p, true)),
                Touch::Away => self.press.iter_mut().for_each(|q| q.off = true),
                _ => {}
            }
        }
        let (light, yields) = (self.eaten[0] as f32, self.yours() && self.fly.is_none() && (self.at != At::Tilt || self.u > TIPS));
        let Some(q) = self.press.as_mut().filter(|_| self.fresh) else { return };
        // Whatever it is at: in the picture in which they press it something is heard, something flies, and what hangs on it swings. Where it
        // cannot give way at once, in mid-air, it does as soon as it can.
        self.hands += 1;
        q.felt = yields;
        let (at, body) = (q.from, q.body);
        self.sways.v += 2.0 * at.x.signum();
        let from = if body { seen(self.bar.spot((at.x / bar::LONG).clamp(-0.7, 0.7))) } else { at };
        self.crumbs(c, from, 3);
        let on_head = self.rests[0] > 0.5;
        if on_head && !body {
            // It knocks at its head.
            self.knock = 0.0;
            c.soft.kick(Node::Head, Vec3::new(0.0, -1.6, 0.0));
        }
        // (Fingers on the duck have a sound of their own.)
        match (body, yields, on_head) {
            (true, ..) => {}
            (_, true, _) => c.sound(Sound::SquishIn, 0.85 + 0.05 * light, 0.6),
            (.., true) => c.sound(Sound::Bonk, 1.6, 0.35),
            _ => c.sound(Sound::Tick, 1.3, 0.45),
        }
    }
    #[inline(never)]
    fn crumbs(&self, c: &mut Ctx, at: Vec2, n: usize) {
        for _ in 0..n {
            let by = Vec2::new(c.rng.range(-0.10, 0.10), c.rng.range(-0.04, 0.08));
            c.fx.pop(Bit::Crumb(self.plate.crumb()), at + by, c.rng);
        }
    }
    /// The number beside its head has to go now: another one takes its place.
    fn hushes(&mut self) {
        if let Some(q) = self.counts.last_mut() {
            q.t = q.t.max(FLIES - 0.16);
        }
    }
    fn shouts(&mut self, words: &'static str) {
        // (Bent over to that side, its head would be behind it.)
        let x = if self.at == At::Tilt { 1.14f32.min(self.edge[1] - 0.36) } else { 0.96 };
        self.counts.push(Count { words, t: 0.0, x });
    }
    /// A bite out of one end (0: the right one), with all that belongs to it. `loud`: how much of that is heard.
    fn bite(&mut self, c: &mut Ctx, end: usize, loud: f32) {
        self.eaten[end] = (self.eaten[end] + 1).min(BITES);
        (self.bitten, self.full, self.chews) = (end, self.filled(), 0.0);
        let at = seen(self.bar.spot([0.98, -0.98][end]));
        self.crumbs(c, at, 5);
        c.sound(Sound::Crunch, 0.86 + 0.04 * self.eaten[end] as f32, 0.55 * loud);
        self.sways.v += [3.0, -3.0][end];
        c.soft.kick(Node::CheekL, Vec3::new(0.6, 0.0, 0.3));
        c.soft.kick(Node::CheekR, Vec3::new(-0.6, 0.0, 0.3));
    }
    /// It has done it: that is worth something, and more if they have had a hand in it.
    fn paid(&mut self, c: &mut Ctx) {
        self.both.earn(c, 9.0 + self.hands.min(6) as f32);
        self.both.done(c, TEN);
    }
    /// How full its cheeks are: until it has swallowed what it has bitten off last.
    fn filled(&self) -> f32 {
        lerp(self.full, 1.0, smooth(0.0, 0.06, self.chews)) * (1.0 - smooth(1.9, 2.1, self.chews))
    }
    /// So many bites of that end are gone, as its weight tells it: each of them takes a moment, and the stick does not jerk.
    fn missing(&self, end: usize) -> f32 {
        let last = if (end, self.eaten[end] > 0) == (self.bitten, true) { smooth(0.14, 0.0, self.chews) } else { 0.0 };
        self.eaten[end] as f32 - last
    }
    /// How far its beak is still open after a bite: it does not snap shut from one picture to the next.
    fn snaps(&self) -> f32 {
        smooth(0.06, 0.0, self.chews)
    }
    /// Puts what it has just bitten off into its cheeks, most of it into the one on that side, until it has swallowed it.
    #[inline(never)]
    fn stuffs(&self, p: &mut Pose, side: usize) {
        let k = self.filled();
        p.cheek[side] = p.cheek[side].max(1.5 * k);
        p.cheek[1 - side] = p.cheek[1 - side].max(0.8 * k);
    }

    /// Out from behind its back: two tugs, and it is there, and shakes the ground. Then up with it, as heavy as it is. People who know
    /// that get it in one go.
    fn fetches(&mut self, c: &mut Ctx) {
        let knows = self.knows;
        let clock = |u: f32| if !knows { u } else if u < 0.80 { 0.35 + 0.75 * u / 0.80 } else { 1.72 + (u - 0.80) * 2.05 };
        let (was, t) = (clock((self.u - self.dt).max(0.0)), clock(self.u));
        let room = [c.free(1.0), c.free(-1.0)];
        let p = &mut *c.pose;
        // It has had an idea.
        let idea = hold(self.u, 0.34, 0.07, 0.18);
        p.squash += 0.06 * idea;
        p.tuft.y -= 0.35 * idea;
        mien::KEEN.put(p);
        // Its wings are behind its back, and there it pulls. The first time it does not come.
        let back = hold(t - 0.10, 0.96, 0.16, 0.14);
        let tug = hold(t - 0.36, 0.22, 0.07, 0.12) * 0.6 + hold(t - 0.72, 0.30, 0.06, 0.20);
        wings(p, 0.30 * back, -0.95 * back);
        p.lean.x -= 0.10 * back;
        p.hips.x -= 0.10 * tug;
        p.roll += 0.10 * tug;
        p.squash += 0.05 * tug - 0.06 * hold(t - 0.62, 0.12, 0.05, 0.05);
        p.head += Vec3::new(0.02, 0.45, -0.05) * back;
        p.face.look = [0.9 * back, -0.3 * back];
        p.face.wry += 0.3 * tug;
        // Where there is no room for that, each tug takes it a hop further away from the edge.
        let (one, two) = (part(0.38, 0.60, t), part(0.76, 1.00, t));
        let way = 0.72 * smooth(0.0, 1.0, one) + 0.28 * smooth(0.0, 1.0, two);
        p.at.y += (0.5 * self.aside.abs()).min(0.16) * (bump(one) + bump(two));
        c.walk.x += self.aside * (way - self.went);
        self.went = way;
        let low = self.plate.low;
        // Behind it; over its side; before its feet, where it drops.
        let peeks = Bar { size: 1.0, ..Bar::new(Vec3::new(0.16, 0.66, -0.62), 0.42, 0.0, 0.0) };
        let side = Bar::new(Vec3::new(0.56, 1.00, 0.10), 0.95, 0.55, 0.0);
        let above = Bar::new(Vec3::new(0.0, low + 0.42, 0.92), 0.10, 0.0, 0.0);
        let mut b = aside::HIDDEN.mix(&peeks, k!(t; 0.10 0, 0.36 0.35, 0.44 1, 0.62 0.72, 0.74 1));
        b = b.mix(&side, smooth(0.74, 0.88, t)).mix(&above, smooth(0.84, 0.98, t));
        let fall = part(0.97, 1.10, t);
        b.at.y = lerp(b.at.y, low, fall * fall);
        b.roll = lerp(b.roll, 0.0, fall);
        b.roll += 0.06 * (-(t - 1.1).max(0.0) * 7.0).exp() * osc(t - 1.1, 5.0) * (t > 1.1) as u8 as f32;
        b.size *= smooth(0.0, 0.12, self.u);
        // There it is.
        let lands = Heft::Heavy.lower(t - 1.10 + Heft::Heavy.falls());
        p.squash *= lands.squash;
        p.at.y += lands.hop;
        // Chalk on its wings, as those do who know about it: twice.
        let claps = hold(t - 1.16, 0.52, 0.10, 0.12);
        let apart = 0.05 + 0.20 * (0.5 + 0.5 * ((t - 1.36) * 5.0 * TAU).cos()).powi(2).mul_add(-1.0, 1.0);
        if t > 1.16 {
            p.face.look = [0.0, 0.0];
        }
        // And up: first it goes down for it, gets it half way, and there it is stuck.
        let l = Heft::Heavy.lift(((t - 1.62) * 1.12).max(0.0));
        p.squash *= l.squash;
        p.flush += 0.55 * bump(part(1.75, 3.35, t));
        let works = smooth(1.85, 2.10, t) * (1.0 - smooth(3.05, 3.25, t));
        mien::TICKLED.on(p, works);
        p.cheek = p.cheek.map(|k| k.max(0.7 * works));
        p.hips.x += 0.5 * l.shake;
        b = b.mix(&held(0.0), l.up);
        b.at.z = lerp(b.at.z, 0.86, bump(l.up));
        b.at += Vec3::new(p.at.x + l.shake, p.at.y, 0.0);
        keeps_in(&mut b, room);
        self.bar = b;
        let taken = smooth(1.66, 1.92, t);
        self.reach = grips(&self.bar, p.at, 0.50);
        firmly(&mut self.reach, taken);
        if t < 1.68 {
            self.reach = [1.0f32, -1.0].map(|m| Reach {
                to: Vec3::new(apart * m, 0.88, 0.86), along: Vec3::new(-0.6 * m, 0.7, 0.2), out: Vec3::new(0.3 * m, 0.1, 1.0), round: 0.0, grip: claps,
            });
        }
        if was < 1.10 && t >= 1.10 {
            self.sways.v += 3.0;
            for x in [-0.8, 0.8] {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.06), c.rng);
            }
            c.soft.bounce(-1.6);
        }
        if [1.36, 1.56].iter().any(|at| was < *at && t >= *at) {
            for x in [-0.78, 0.78] {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.98), c.rng);
            }
        }
        c.score(was, t, &[
            (0.36, Sound::Slide, 1.1, 0.4), (0.72, Sound::Slide, 1.35, 0.5), (1.10, Sound::Thud, 0.75, 0.9), (1.12, Sound::DuangBelly, 0.8, 0.4),
            (1.36, Sound::Pop, 0.8, 0.25), (1.56, Sound::Pop, 0.9, 0.25), (1.95, Sound::Squeak, 0.7, 0.25),
        ]);
        if t > 3.42 || self.fresh && t > 2.3 {
            self.both.say(c, "ready");
            self.go(At::Lift, 0.12, c.pose);
            // It has it. And then it sinks down with it a little.
            self.deep = Wob { x: 0.0, v: 2.2 };
        }
    }

    /// The stick in its wings: down with their hand, up with a hop when they let go.
    fn lifts(&mut self, c: &mut Ctx) {
        let dt = self.dt;
        let light = self.eaten[0] as f32 / BITES as f32;
        let n = self.reps.min(HIGH.len() - 1);
        let eats = self.reps >= HONEST;
        let leap = Leap { high: HIGH[n], hangs: if eats { 0.30 } else { 0.05 } };
        self.land += dt;
        if self.reps > HONEST && self.land >= 0.30 && self.land - dt < 0.30 {
            // (While they still look at its face.)
            self.shouts(COUNTS[(self.reps - 1).min(COUNTS.len() - 1)]);
            c.sound(Sound::Ding, 0.9 + 0.08 * self.reps as f32, 0.30);
        }
        let mut high = 0.0;
        let mut to_beak = 0.0;
        if let Some(f) = self.fly {
            let f = f + dt;
            self.fly = Some(f);
            (self.deep.x, high) = leap.at(f);
            let passes = |at: f32| f >= at && f - dt < at;
            if passes(Leap::OFF) {
                for x in [-0.35, 0.35] {
                    c.fx.pop(Bit::Puff, Vec2::new(x, 0.03), c.rng);
                }
                c.soft.kick(Node::Belly, Vec3::new(0.0, -1.6, 0.0));
            }
            if eats {
                to_beak = hold(f - Leap::OFF, leap.lands() - Leap::OFF, 0.6 * leap.rise() + 0.04, leap.rise() + 0.04);
                if passes(leap.top() + 0.13) {
                    self.bite(c, 0, 1.0);
                }
            } else if passes(leap.top()) {
                self.shouts(COUNTS[n]);
                c.sound(Sound::Ding, 0.9 + 0.12 * n as f32, 0.30);
            }
            if f >= leap.lands() {
                self.lands(c, &leap, eats);
            }
        } else if let Some(mut q) = self.press {
            q.t += dt;
            if self.fresh || !q.felt {
                // In the picture in which they press it, it gives way.
                self.deep = Wob { x: self.deep.x.clamp(0.0, 1.0).max(if q.body { 0.0 } else { 0.24 }), v: 0.0 };
                self.level = self.level.max(0.4);
                c.soft.kick(Node::Belly, Vec3::new(0.0, -0.8, 0.3));
                if !q.felt {
                    c.sound(Sound::SquishIn, 0.85 + 0.05 * self.eaten[0] as f32, 0.35);
                }
                q.felt = true;
            }
            // First it follows them, then it gets harder; and if they only hold it, it goes down by itself.
            let way = lerp(0.48, 0.27, light);
            let drawn = (q.from.y - q.to.y).max(0.0) + 0.30 * smooth(0.0, 0.8, q.t);
            let goal = if q.body { 0.0 } else { 0.24 + 0.76 * (1.0 - (1.0 - (drawn / way).min(1.0)).powi(2)) };
            let tired = q.t > 2.8 && !q.body;
            glide(&mut self.deep.x, if q.off || tired { 1.06 } else { goal }, if q.off { 0.045 } else { 0.030 }, dt);
            self.deep.v = 0.0;
            self.press = Some(q);
            if (q.off || tired) && self.deep.x > 0.88 {
                self.press = None;
                self.fly = Some(0.0);
                // Two notes up with every bite.
                let up = 2f32.powf(self.eaten[0] as f32 / 6.0);
                c.sound(Sound::DuangBelly, 0.85 * up, 0.8);
            }
        } else {
            // It hangs on to it: down a little and up again, slower the heavier it is.
            self.shows += dt;
            let goes_along = [0.24, 0.70, 0.40][self.nth] * hold(self.shows - 0.10, 0.48, 0.16, 0.05);
            wobbles(&mut self.deep, goes_along, lerp(3.2, 4.6, light), 0.22, dt);
            self.wants(c);
        }
        let asks = self.fly.is_none() && self.press.is_none();
        glide(&mut self.level, self.press.is_some_and(|q| q.body && !q.off) as u8 as f32, 0.03, dt);
        let p = &mut *c.pose;
        self.stands(p, high);
        self.feels(p, light, eats);
        self.bar = held(self.deep.x);
        self.bar.at.y -= 0.13 * self.level;
        // In mid-air something light flies a bit higher than the wings that throw it.
        self.bar.at.y += high * (1.0 + 0.35 * light);
        let bite = Bar { at: bites(1.0).at + Vec3::Y * high, ..bites(1.0) };
        self.bar = self.bar.mix(&bite, to_beak);
        p.at.x += self.short * to_beak;
        p.head += Vec3::new(-0.12, 0.42, 0.02) * to_beak;
        mien::CRAVING.looking(0.6, -0.6).on(p, to_beak);
        p.beak = lerp(p.beak, 0.72 * self.snaps().max(smooth(0.30, 0.36, self.chews)), to_beak);
        self.bar.at.x += p.at.x;
        let side = self.press.map_or(0.0, |q| (q.from.x * 1.6).clamp(-1.0, 1.0));
        self.bar.roll += (self.tips.x - 0.10 * side * self.deep.x.max(0.0)) * (1.0 - to_beak);
        if asks && self.shows < 2.2 {
            self.asks(c);
        }
        let p = &mut *c.pose;
        self.reach = grips(&self.bar, p.at, lerp(0.50, 0.42, to_beak));
        // Half asleep, it goes up and down all the same.
        if self.asleep {
            self.dozes(p, 1.0);
        }
    }
    /// It shows them half of it. The stick goes down all by itself, and it looks at that, and then at them. The next time it goes down with
    /// it. And the third time it presses it with its own chin; up comes the stick, and that is where its chin is.
    fn asks(&mut self, c: &mut Ctx) {
        let t = self.shows;
        let chin = (self.nth == 2) as u8 as f32;
        const UP: f32 = 0.46;
        let back = (t - UP).max(0.0);
        let dips = lerp(0.15, 0.17, chin) * hold(t, UP, 0.14, 0.06) - lerp(0.05, 0.11, chin) * (-6.0 * back).exp() * osc(back, 3.2);
        self.bar.at.y -= dips;
        let hit = t - UP - 0.07;
        let p = &mut *c.pose;
        mien::CURIOUS.looking(0.0, -1.0).on(p, hold(t - 0.05, 0.62, 0.07, 0.10));
        p.head.x -= lerp(0.16, 0.36, chin) * hold(t - 0.04, 0.50, 0.12, 0.08);
        // Would somebody be so kind?
        let at_them = hold(t - 0.72, 1.20, 0.10, 0.20);
        mien::CURIOUS.looking(0.0, 0.0).on(p, at_them);
        p.head.z += 0.09 * at_them * (1.0 - chin);
        if chin > 0.0 {
            mien::SQUINT.on(p, hold(hit, 0.55, 0.02, 0.10));
            p.head.x += 0.30 * hold(hit, 0.36, 0.03, 0.28);
            p.squash += 0.04 * hold(hit, 0.18, 0.03, 0.12);
            if hit >= 0.0 && hit < self.dt {
                c.sound(Sound::Bonk, 1.35, 0.5);
                c.soft.kick(Node::Head, Vec3::new(0.0, 1.8, -0.6));
                c.fx.pop(Bit::Star, Vec2::new(0.30, 1.30), c.rng);
            }
        }
        if t >= UP && t - self.dt < UP {
            self.sways.v += 3.0;
        }
    }
    /// Down it comes.
    fn lands(&mut self, c: &mut Ctx, leap: &Leap, eats: bool) {
        self.fly = None;
        self.land = 0.0;
        self.deep = Wob { x: 0.0, v: 5.0 + 9.0 * leap.high };
        self.reps += 1;
        self.wait = Wait::new(true);
        self.both.earn(c, self.hands.min(6) as f32);
        c.sound(Sound::Thud, 0.95 + 0.6 * leap.high, 0.45);
        c.soft.kick(Node::Belly, Vec3::new(0.0, 1.8, 0.0));
        self.sways.v += 2.5;
        for x in [-0.45, 0.45] {
            c.fx.pop(Bit::Puff, Vec2::new(x, 0.03), c.rng);
        }
        if self.asleep {
            self.asleep = false;
            c.fx.pop(Bit::Sweat, Vec2::new(0.55, 1.6), c.rng);
        }
        if !eats {
            return;
        }
        if self.eaten[0] == BITES {
            let last = self.last;
            self.go(At::Tilt, 0.10, &last);
            c.sound(Sound::Surprise, 1.05, 0.5);
        }
    }
    /// On its feet, so deep in its knees, so high above the ground.
    fn stands(&self, p: &mut Pose, high: f32) {
        let (down, up) = (self.deep.x.max(0.0), (-self.deep.x).max(0.0));
        p.squash = 1.0 - 0.26 * down + 0.34 * up;
        p.at.y = high;
        let air = smooth(0.0, 0.08, high);
        for (f, m) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
            f.at.x += 0.05 * m * (1.0 - air);
            f.yaw += 0.22;
            f.pitch -= 0.55 * air;
        }
        p.tail.y += 0.5 * air;
        p.curious = 0.35 * (1.0 - down);
    }
    /// What its face says about that.
    fn feels(&self, p: &mut Pose, light: f32, eats: bool) {
        let down = self.deep.x.max(0.0);
        let works = smooth(0.12, 0.60, down) * (self.fly.is_none() && self.land > 0.35) as u8 as f32;
        mien::KEEN.looking(0.0, 0.0).put(p);
        p.face.tongue = 0.0;
        // Up there it is happy; and it has done nothing at all, whoever may ask: it looks at them, its cheeks full, and does not move.
        let glad = if self.fly.is_some() || eats { 0.0 } else { hold(self.land, 0.9, 0.02, 0.3) };
        mien::HAPPY.on(p, glad.max((self.fly.is_some() && !eats) as u8 as f32));
        if self.chews < 9.0 && self.fly.is_none() {
            let innocent = 1.0 - smooth(0.80, 1.0, self.land);
            mien::chewing(self.chews).on(p, 1.0 - smooth(1.9, 2.2, self.chews));
            mien::SMUG.looking(-0.7, 0.35).on(p, 0.75 * smooth(1.1, 1.3, self.land) * (1.0 - smooth(2.2, 2.5, self.land)));
            mien::CURIOUS.looking(0.0, 0.0).shut().on(p, innocent);
            p.beak *= 1.0 - innocent;
        }
        self.stuffs(p, 0);
        mien::TICKLED.on(p, works);
        p.cheek = p.cheek.map(|k| k.max(0.6 * down));
        p.flush = 0.5 * down * (1.0 - 0.5 * light);
        // It trembles: that is how heavy it is.
        p.hips.x += 0.010 * (1.0 - light) * works * osc(self.u, 10.0);
    }
    /// Nobody presses it: it shows them how that goes, it says so, and in the end it finds an easier way. And now and then something
    /// else comes first.
    fn wants(&mut self, c: &mut Ctx) {
        if self.eaten[0] > 0 && !self.knows_eat(c) {
            return;
        }
        let last = self.last;
        if self.reps == self.slip_at && self.land > 0.55 && self.land < 5.0 {
            let k = self.both.pick(c, "gym.slip", &SLIPS);
            self.slip_at = 0;
            self.go(At::Slip(k), 0.30, &last);
            return;
        }
        match self.wait.step(self.dt, false) {
            Some(Nudge::Shows) => {
                (self.shows, self.nth) = (0.0, self.turn % 3);
                self.turn += 1;
                c.sound(Sound::Squeak, 0.9, 0.2);
            }
            Some(Nudge::Says) => {
                self.both.recite(c, "nudge");
                (self.shows, self.nth) = (0.0, 0);
            }
            Some(Nudge::Alone) => {
                self.go(At::Lazy, 0.25, &last);
            }
            None => {}
        }
    }
    /// It has an explanation for the first bite. (Not before it has looked at them for a while.) True: nothing holds it up.
    fn knows_eat(&mut self, c: &mut Ctx) -> bool {
        if self.reps == HONEST + 1 && self.land >= 0.95 && self.land - self.dt < 0.95 {
            self.both.say(c, "eat");
        }
        self.land > 0.5
    }

    /// Asleep on its feet.
    fn dozes(&self, p: &mut Pose, k: f32) {
        mien::ASLEEP.on(p, k);
        p.head += Vec3::new(-0.10, 0.0, 0.08) * k;
    }
    /// Half way through it has better things to do. A hand on the stick brings it back.
    fn slips(&mut self, c: &mut Ctx, k: usize) {
        let t = self.u;
        let long = [3.6, 3.7, 3.4, 3.8][k];
        wobbles(&mut self.deep, 0.0, 3.2, 0.3, self.dt);
        self.land += self.dt;
        {
            let p = &mut *c.pose;
            self.stands(p, 0.0);
            self.feels(p, 0.0, false);
        }
        let on = hold(t, long, 0.30, 0.30);
        self.bar = held(self.deep.x);
        match SLIPS[k] {
            "hang" => {
                // Its chin on the stick. It only shuts its eyes to pull harder.
                let sinks = smooth(0.0, 0.7, t) * on;
                let peeps = hold(t - 2.35, 0.75, 0.10, 0.12);
                let p = &mut *c.pose;
                p.squash *= lerp(1.0, 0.82 + 0.02 * osc(t, 0.45), sinks);
                self.dozes(p, sinks);
                p.face.eye[0] = p.face.eye[0].mix(mien::KEEN.face.eye[0], peeps);
                p.face.look = [0.0, 0.0];
                self.bar.at += Vec3::new(0.0, -0.22, 0.10) * sinks;
                if self.now(0.5) {
                    self.both.say(c, "hang");
                }
                // (On this side: what it says pushes them out, and on the other one is the cross.)
                for (at, x, y) in [(1.3, -0.80, 1.62), (2.0, -1.15, 1.32)] {
                    if self.now(at) {
                        c.fx.pop(Bit::Zed, Vec2::new(x, y), c.rng);
                    }
                }
                self.asleep = sinks > 0.6;
            }
            "count" => self.miscounts(c, t),
            "tuft" => self.cheats(c, t),
            _ => {
                // Sitting is lifting, too.
                let p = &mut *c.pose;
                p.hips.y -= 0.07 * on;
                p.squash *= 1.0 - 0.07 * on;
                for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
                    f.at += Vec3::new(0.10 * m, 0.03, 0.42) * on;
                    f.pitch += 1.05 * on;
                    f.yaw += 0.10 * on;
                }
                // Up a little, and it is quite pleased with that.
                let ups = [0.9, 1.7, 2.5].iter().map(|at| bump(part(*at, at + 0.62, t))).sum::<f32>();
                mien::SMUG.looking(0.0, 0.1).on(p, on);
                p.flush = 0.0;
                self.bar.at += Vec3::new(0.0, -0.16 + 0.15 * ups, 0.12) * on;
                // (They rise on this side: on the other one is the cross.)
                for (at, x) in [(0.9, -0.78), (1.7, -1.06), (2.5, -0.86)] {
                    if self.now(at) {
                        c.fx.pop(Bit::Note, Vec2::new(x, 1.45), c.rng);
                    }
                }
                if self.now(0.45) {
                    c.sound(Sound::Thud, 1.2, 0.3);
                    c.soft.bounce(-1.2);
                    self.both.say(c, "sit");
                }
            }
        }
        let p = &mut *c.pose;
        if self.fresh {
            // It gives way in this very picture.
            p.squash *= 0.95;
            self.bar.at.y -= 0.04;
            self.deep.x = self.deep.x.max(0.24);
        }
        self.bar.at.x += p.at.x;
        self.bar.roll += self.tips.x;
        self.reach = grips(&self.bar, p.at, 0.50);
        if self.fresh || t > long {
            self.asleep &= self.fresh;
            self.wait = Wait::new(true);
            self.go(At::Lift, if self.fresh { 0.08 } else { 0.20 }, c.pose);
        }
    }
    /// It gets to ten rather soon. The number is too heavy for itself: it falls down, and what is left of it is a three. That goes
    /// where nobody sees it.
    fn miscounts(&mut self, c: &mut Ctx, t: f32) {
        let falls = part(1.05, 1.42, t);
        let kicked = part(2.45, 2.85, t);
        let x = -0.80 - 1.0 * kicked - 0.05 * falls;
        let y = lerp(1.85, 0.13, falls * falls) + 0.16 * bump(part(1.42, 1.64, t)) + 0.10 * bump(kicked);
        let there = smooth(0.25, 0.37, t) * (1.0 - smooth(0.5, 1.0, kicked));
        self.fallen = (t < 2.85).then_some((if t < 1.42 { LAST } else { "3" }, Vec2::new(x, y), there));
        if t > 0.20 {
            self.hushes();
        }
        if self.now(0.30) {
            self.both.say(c, "count");
            c.sound(Sound::Ding, 1.4, 0.35);
        }
        if self.now(1.42) {
            c.sound(Sound::Crack, 1.1, 0.5);
            for (dx, k) in [(-0.1, 0.10), (0.05, 0.16), (0.14, 0.08)] {
                c.fx.pop(Bit::Crumb(RED), Vec2::new(-0.85 + dx, k), c.rng);
            }
        }
        if self.now(2.45) {
            c.sound(Sound::Tick, 0.8, 0.4);
            c.sound(Sound::Slide, 1.5, 0.3);
        }
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, 0.2).on(p, hold(t, 1.2, 0.2, 0.1));
        // It sees it. Has anybody else?
        let sees = hold(t - 1.42, 0.85, 0.08, 0.10);
        mien::SURPRISED.looking(-0.75, -0.9).on(p, sees);
        p.head += Vec3::new(-0.20, -0.35, 0.0) * sees;
        mien::KEEN.looking(0.0, 0.0).on(p, hold(t - 2.20, 0.35, 0.08, 0.08));
        let foot = hold(t - 2.42, 0.36, 0.05, 0.20);
        p.foot[1].at += Vec3::new(-0.16, 0.05, 0.10) * foot;
        p.foot[1].yaw += 0.5 * foot;
        p.roll -= 0.05 * foot;
        let sky = hold(t - 2.70, 1.0, 0.15, 0.25);
        mien::CURIOUS.looking(0.6, 1.0).on(p, sky);
        p.head += Vec3::new(0.24, 0.25, 0.0) * sky;
    }
    /// Its tuft helps the number along. When somebody looks it stands there as it always does.
    fn cheats(&mut self, c: &mut Ctx, t: f32) {
        const STEPS: [&str; 5] = ["2", "3", "5", "7", "9"];
        let flicks = [0.70, 1.05, 1.40, 1.75];
        let k = flicks.iter().filter(|f| t >= **f + 0.08).count();
        let up = 0.03 * k as f32 + 0.10 * bump(part(0.0, 0.25, t - flicks[k.max(1) - 1] - 0.08));
        // (Small, and right where its tip goes, below whatever it still says; but not so small that it would lose its thick rim. The large
        // one has gone before that comes.)
        let small = (26.0 / (SIZE * c.unit)).clamp(0.62, 1.0);
        self.fallen = Some((STEPS[k], Vec2::new(0.45, 1.98 + up), small * smooth(0.20, 0.35, t) * (1.0 - smooth(3.0, 3.3, t))));
        self.hushes();
        for f in flicks.iter().filter(|f| self.now(**f + 0.08)) {
            c.sound(Sound::Pop, 0.9 + 0.5 * (f - 0.7), 0.3);
        }
        let p = &mut *c.pose;
        p.tuft.x += flicks.iter().map(|f| 1.25 * hold(t - f, 0.28, 0.08, 0.14) - 0.45 * hold(t - f + 0.12, 0.14, 0.06, 0.05)).sum::<f32>();
        mien::SMUG.looking(0.0, 0.0).on(p, hold(t, 1.9, 0.25, 0.1));
        // It looks up. Nothing moves up there.
        let looks = hold(t - 1.95, 1.15, 0.12, 0.15);
        mien::CURIOUS.looking(0.15, 1.0).on(p, looks);
        p.head.x += 0.12 * looks;
        p.tuft *= 1.0 - looks;
        p.tuft.y -= 0.22 * looks;
    }

    /// The right end is gone, and the left one is as heavy as ever.
    fn tilts(&mut self, c: &mut Ctx) {
        let (t, dt) = (self.u, self.dt);
        if self.now(0.30) {
            self.shouts(COUNTS[COUNTS.len() - 1]);
        }
        if self.now(0.75) {
            self.both.say(c, "tilt");
        }
        // They hold it level: for a click that is a good second.
        if self.fresh && t > TIPS || self.now(TIPS) && self.press.is_some() {
            self.held = 1.30;
            c.soft.kick(Node::Belly, Vec3::new(0.3, -0.6, 0.0));
        }
        let on = t > TIPS && self.press.is_some_and(|q| !q.off);
        self.held = if on { self.held.max(0.05) } else { (self.held - dt).max(0.0) };
        glide(&mut self.level, if self.held > 0.0 { 1.0 } else { 0.0 }, 0.055, dt);
        if self.level > 0.75 {
            // While it lasts, one bite after the other.
            let was = self.feast;
            self.feast += dt;
            for k in 0..BITES {
                let at = 0.34 + 0.52 * k as f32;
                if was < at && self.feast >= at {
                    self.bite(c, 1, 1.0);
                    c.soft.bounce(0.4);
                }
            }
        }
        self.idle = if self.held > 0.0 { 0.0 } else { self.idle + dt };
        self.shows += dt;
        let falls = FALLS[(self.feast > 0.0) as usize];
        if self.feast == 0.0 && [1.7, 3.8].iter().any(|at| self.idle >= *at && self.idle - dt < *at) {
            self.shows = 0.0;
            c.sound(Sound::Squeak, 0.9, 0.2);
        }
        // It staggers more and more.
        let reels = 1.0 + 1.6 * smooth(falls - 1.6, falls, self.idle);
        let bites_off = self.missing(1);
        let left = 1.0 - bites_off / BITES as f32;
        let k = self.level;
        let sways = osc(t, 2.0) * (1.0 - k) * smooth(0.1, 0.5, t) * reels;
        let p = &mut *c.pose;
        // On one foot, bent to the heavy side, waving its tail to stay up.
        p.roll = (0.14 + 0.03 * sways) * (1.0 - k) * lerp(0.5, 1.0, left);
        p.hips.x = 0.09 * sways;
        p.head += Vec3::new(0.0, -0.50, -0.12) * (1.0 - k);
        mien::STARTLED.looking(-0.5, -0.4).put(p);
        p.beak = 0.40;
        let foot = (1.0 - k) * (0.8 + 0.2 * osc(t, 2.0));
        p.foot[0].at.y += 0.10 * foot;
        p.foot[0].pitch += 0.25 * osc(t, 4.0) * (1.0 - k);
        p.tail.x += 0.6 * osc(t, 4.0) * (1.0 - k);
        self.stuffs(p, 0);
        // Its beak follows the stick to the other side.
        let nods = (0..BITES).map(|k| bump(part(0.0, 0.30, self.feast - 0.20 - 0.52 * k as f32))).sum::<f32>();
        p.head += Vec3::new(-0.08 - 0.14 * nods, -0.42, -0.02) * k;
        mien::CRAVING.looking(-0.6, -0.6).on(p, k);
        if self.feast > 0.0 {
            self.stuffs(p, 1);
        }
        p.beak = lerp(p.beak, lerp(0.05, 0.72, self.snaps().max(smooth(0.03, 0.25, nods) * smooth(0.20, 0.26, self.chews))), k);
        // It shows where a hand is wanted: it looks over there, and the empty end dips all by itself, twice, and is up again.
        let hint = 0.24 * bump(part(0.10, 0.50, self.shows)) + 0.15 * bump(part(0.55, 0.85, self.shows));
        mien::STARTLED.looking(0.9, 0.0).on(p, hold(self.shows, 0.95, 0.08, 0.12) * (1.0 - k));
        p.head.y += 0.55 * hold(self.shows, 0.95, 0.12, 0.15) * (1.0 - k);
        let hangs = Bar::new(Vec3::new(0.0, 0.82, 0.79), 0.16 * left + 0.07 + 0.02 * sways + p.roll * 0.4 - hint, 0.0, 0.07);
        let mut eats = bites(-1.0);
        // With every bite it gets lighter over there, and their end goes down a bit more; its beak has to go after the rest.
        eats.roll -= 0.03 * bites_off;
        eats.at.y -= 0.05 + 0.045 * bites_off;
        self.bar = hangs.mix(&eats, k);
        self.bar.at.x += p.at.x + p.hips.x;
        self.reach = grips(&self.bar, p.at + Vec2::X * p.hips.x, 0.46);
        if self.eaten[1] == BITES && self.feast > 0.34 + 0.52 * 3.0 + 0.30 {
            // Clack: the bare stick jumps out of their hand.
            c.sound(Sound::Tick, 1.3, 0.9);
            c.sound(Sound::DuangBelly, 1.5, 0.6);
            self.press = None;
            self.go(At::Show, 0.10, c.pose);
            return;
        }
        if self.idle >= falls {
            self.go(At::Falls, 0.12, c.pose);
        }
    }

    /// Nobody holds it: over it goes like a tree, and there it lies on its side, the stick still in its wing. What is left on that it eats
    /// lying there, as if that had been the plan.
    fn falls(&mut self, c: &mut Ctx) {
        let t = self.u;
        const DOWN: f32 = 0.52;
        const UP: f32 = 3.30;
        // Slowly at first, then all at once; it bounces off the ground a little.
        let over = part(0.0, DOWN, t).powi(3) - 0.10 * bump(part(DOWN, DOWN + 0.20, t));
        let up = smooth(UP, UP + 0.34, t);
        let lies = over * (1.0 - up);
        let bites = [1.35, 1.90, 2.45, 2.95];
        let nods = bites.iter().map(|at| bump(part(at - 0.16, at + 0.12, t))).sum::<f32>();
        let p = &mut *c.pose;
        p.roll = lerp(0.17, 1.35, over) * (1.0 - up);
        p.pivot = 0.6 * lies;
        p.at.x += 0.22 * lies;
        p.at.y += 0.13 * lies + 0.34 * bump(part(UP - 0.02, UP + 0.42, t));
        p.squash += 0.05 * hold(t - DOWN, 0.16, 0.03, 0.10) - 0.12 * hold(t - UP + 0.14, 0.16, 0.10, 0.05) - 0.10 * hold(t - UP - 0.42, 0.26, 0.04, 0.2);
        // One foot has been up in the air all the while. Now they both are, and paddle when it tastes good.
        let paddles = smooth(1.3, 1.6, t) * lies;
        for (k, f) in p.foot.iter_mut().enumerate() {
            f.pitch += (0.45 * osc(t + 0.23 * k as f32, 2.2) * paddles - 0.35) * lies;
        }
        p.wing[0].raise += 0.9 * hold(t - 0.10, 0.75, 0.15, 0.25);
        p.tail.x += 0.5 * osc(t, 4.0) * hold(t, DOWN, 0.05, 0.2);
        mien::STARTLED.looking(-0.4, 0.0).put(p);
        // For a moment nothing moves. Then its beak does.
        mien::CALM.looking(0.0, 0.0).on(p, smooth(DOWN + 0.05, DOWN + 0.20, t));
        mien::CRAVING.looking(0.35, -0.8).on(p, smooth(1.12, 1.24, t) * (1.0 - up));
        p.head += Vec3::new(-0.10 - 0.10 * nods, 0.0, 0.0) * smooth(1.10, 1.25, t) * lies;
        p.beak = lerp(p.beak, 0.75 * nods.min(1.0), smooth(1.10, 1.25, t));
        if self.eaten[1] > 0 && self.chews < 3.0 {
            self.stuffs(p, 0);
        }
        // Its heavy end is down there, right before its beak; the other one points to the sky.
        let tilted = Bar::new(Vec3::new(0.0, 0.82, 0.79), 0.40, 0.0, 0.07);
        let down = Bar::new(Vec3::new(0.17, 1.52 + 0.03 * nods, 0.98), 1.37 + 0.05 * nods, 0.0, 0.0);
        self.bar = tilted.mix(&down, over).mix(&held(0.0), up);
        self.bar.at.y += p.at.y * up;
        self.upright = 0.75 * lies;
        let holds = self.bar.spot(lerp(0.50, -0.42, over));
        let grip = grips(&self.bar, p.at, 0.46);
        let lying = Reach { to: holds + Vec3::new(0.03, 0.0, -0.06), along: Vec3::new(0.9, 0.4, 0.2), out: Vec3::new(0.2, 0.2, 1.0), round: 0.0, grip: 1.0 };
        self.reach = mix(&mix(&grip, &[lying, Reach { grip: 0.0, ..lying }], smooth(0.0, 0.6, over)), &grip, up);
        for at in bites {
            if self.now(at) && self.eaten[1] < BITES {
                self.bite(c, 1, 0.8);
            }
        }
        if self.now(DOWN) {
            c.sound(Sound::Thud, 0.8, 0.9);
            c.sound(Sound::DuangBelly, 0.75, 0.7);
            c.soft.bounce(-3.0);
            c.soft.kick(Node::CheekL, Vec3::new(1.4, 1.6, 0.0));
            for x in [-0.95, -0.3, 0.5] {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.05), c.rng);
            }
        }
        if self.now(UP) {
            c.sound(Sound::DuangBelly, 1.2, 0.6);
        }
        if t > UP + 0.60 {
            self.eaten = [BITES; 2];
            self.go(At::Show, 0.15, c.pose);
        }
    }

    /// Nobody has a hand to spare: it puts the thing down, and a foot on it. What nods is its tuft, and that counts; and each time
    /// something is missing. At last the stick is so light that it flies up against its beak.
    fn lazes(&mut self, c: &mut Ctx) {
        let dt = self.dt;
        let t = self.u;
        const FIRST: f32 = 1.55;
        const EACH: f32 = 0.95;
        if self.now(0.001) {
            // Two bites at a time; they take turns, and the larger one comes first.
            let mut left = self.eaten.map(|e| (BITES - e).div_ceil(2));
            self.nods.clear();
            while left != [0; 2] {
                let end = (left[1] > left[0]) as usize;
                left[end] -= 1;
                self.nods.push(end);
            }
        }
        let n = self.nods.len();
        let nod_at = |k: usize| FIRST + EACH * k as f32;
        let all = nod_at(n);
        let bonk = all + 0.10;
        let after = t - bonk;
        if self.now(0.36) {
            c.sound(Sound::Thud, 0.8, 0.7);
            self.sways.v += 2.5;
        }
        if self.now(0.95) {
            self.both.say(c, "lazy");
        }
        for k in 0..n {
            if self.now(nod_at(k)) {
                let end = self.nods[k];
                let had = self.eaten[end];
                self.bite(c, end, 0.8);
                self.eaten[end] = ((had / 2 + 1) * 2).min(BITES);
                self.shouts(["1", "2", "8", "9"][k + 4 - n.min(4)]);
            }
        }
        if self.now(bonk) {
            c.sound(Sound::Bonk, 1.1, 0.8);
            c.soft.kick(Node::Head, Vec3::new(0.0, 2.2, -1.0));
            c.fx.pop(Bit::Star, Vec2::new(0.25, 1.35), c.rng);
            c.fx.pop(Bit::Star, Vec2::new(-0.20, 1.45), c.rng);
        }
        let low = self.plate.low;
        let puts = smooth(0.0, 0.34, t);
        let foot = smooth(0.62, 0.86, t) * (1.0 - smooth(all + 0.02, all + 0.14, t));
        wobbles(&mut self.deep, 0.0, 3.2, 0.3, dt);
        let p = &mut *c.pose;
        self.stands(p, 0.0);
        self.feels(p, 1.0, false);
        // Down with it.
        let lands = Heft::Heavy.lower(t - 0.36 + Heft::Heavy.falls());
        p.squash *= lands.squash * (1.0 - 0.14 * hold(t, 0.42, 0.20, 0.18));
        p.at.y += lands.hop;
        // One foot on it, wings on its hips, and it looks somewhere else.
        let easy = smooth(0.6, 0.9, t) * (1.0 - smooth(0.0, 0.07, after));
        mien::SMUG.looking(-0.8, 0.25).on(p, easy);
        p.foot[0].at += Vec3::new(-0.05, 0.13, 0.08) * foot;
        p.foot[0].pitch += 0.15 * foot;
        p.roll += 0.04 * foot;
        wings(p, 0.28 * easy, -0.55 * easy);
        let mut dips = 0.0;
        for (k, end) in self.nods.iter().enumerate() {
            // The tuft goes down and up; and quick as a flash its beak has been somewhere.
            let (at, s) = (nod_at(k), [1.0, -1.0][*end]);
            p.tuft.y += 0.95 * hold(t - at + 0.22, 0.42, 0.14, 0.20);
            let dip = hold(t - at + 0.09, 0.26, 0.09, 0.12);
            p.roll -= 0.50 * s * dip;
            p.head += Vec3::new(-0.30, 0.50 * s, 0.0) * dip;
            // (No further: on a telephone that is where the screen ends.)
            p.at.x += 0.05 * s * dip;
            p.squash -= 0.16 * dip;
            mien::CRAVING.looking(0.6 * s, -0.8).on(p, dip);
            p.beak = lerp(p.beak, if t < at { 0.7 } else { 0.0 }, dip);
            dips += s * dip;
        }
        self.stuffs(p, 0);
        // Its foot slips; up comes the stick.
        let hit = hold(after, 0.75, 0.07, 0.15);
        mien::SQUINT.on(p, hit);
        p.head.x += 0.32 * hold(after, 0.40, 0.07, 0.30);
        p.squash += 0.05 * hold(after, 0.16, 0.05, 0.10);
        p.beak *= 1.0 - hit;
        let lies = Bar::new(Vec3::new(0.0, low, 0.80), 0.0, 0.0, 0.0);
        let mut b = held(0.0).mix(&lies, puts * puts);
        b.at.y += lands.hop * 0.4;
        b.roll += -0.05 * dips;
        // Quick up, against its beak; there it quivers, and falls into its wings.
        let hits = Bar::new(Vec3::new(-0.60, 0.57, 0.90), 0.61, 0.10, 0.0);
        let flips = smooth(bonk - 0.12, bonk, t);
        b = b.mix(&hits, flips);
        b.roll += 0.16 * smooth(0.0, 0.05, after) * (-6.0 * after.max(0.0)).exp() * osc(after.max(0.0), 9.0);
        self.bar = b;
        self.bar.at.x += p.at.x * (1.0 - puts);
        self.reach = grips(&self.bar, p.at, 0.50);
        firmly(&mut self.reach, 1.0 - smooth(0.36, 0.55, t));
        if after > 0.95 {
            self.eaten = [BITES; 2];
            self.go(At::Show, 0.25, c.pose);
        } else if self.fresh && after < 0.0 {
            // There they are after all.
            self.wait = Wait::new(true);
            let at = match self.eaten {
                [BITES, BITES] => At::Show,
                [BITES, _] => At::Tilt,
                _ => At::Lift,
            };
            if self.eaten[0] > 0 {
                self.reps = self.reps.max(HONEST + self.eaten[0]).min(HIGH.len() - 1);
            }
            self.go(at, 0.14, c.pose);
        }
    }

    /// The bare stick goes up, over its head, and it stands there. That was the tenth.
    fn shows(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.02) {
            self.paid(c);
            self.eaten = [BITES; 2];
            self.fallen = None;
        }
        let up = smooth(0.10, 0.34, t);
        let proud = hold(t - 0.30, 9.0, 0.12, 0.3);
        let p = &mut *c.pose;
        p.squash += -0.10 * hold(t, 0.16, 0.07, 0.06) + 0.06 * proud;
        p.at.y += 0.10 * bump(part(0.12, 0.40, t));
        mien::SMUG.looking(0.0, 0.1).put(p);
        self.stuffs(p, 1);
        p.head.x += 0.14 * proud;
        p.lean.x -= 0.06 * proud;
        p.breath = 0.6 * proud;
        p.tail.x += 0.5 * osc(t, 3.0) * hold(t - 0.5, 0.9, 0.1, 0.3);
        self.bar = self.over_head(up, p);
        if self.now(0.30) {
            c.sound(Sound::Whoosh, 1.4, 0.4);
        }
        if self.now(0.42) {
            self.shouts(LAST);
            c.sound(Sound::Proud, 1.0, 0.7);
            c.sound(Sound::Ding, 1.3, 0.4);
            // (They rise: neither before the number nor before the cross.)
            c.fx.pop(Bit::Star, Vec2::new(1.08, 0.88), c.rng);
            c.fx.pop(Bit::Star, Vec2::new(-1.08, 0.66), c.rng);
        }
        if t > 1.55 {
            let how = self.both.ending(c);
            self.both.mark(c);
            self.go(At::End(how), 0.20, c.pose);
        }
    }
    /// From before its chest (0) up on its head (1). Its wings throw it, and then they stretch after it as far as they go.
    fn over_head(&mut self, up: f32, p: &mut Pose) -> Bar {
        let mut b = held(0.0);
        b.at += Vec3::new(p.at.x, p.at.y, 0.0);
        b = b.mix(&Bar::new(Rig::place(p, CROWN), 0.0, 0.0, 0.0), up);
        // It passes before its face, and not through it.
        b.at += Vec3::new(0.0, 0.22, 0.62) * bump(up);
        self.goal[0] = smooth(0.85, 1.0, up);
        self.reach = grips(&b, p.at, 0.50);
        firmly(&mut self.reach, 1.0 - smooth(0.12, 0.42, up));
        for (w, m) in p.wing.iter_mut().zip([1.0f32, -1.0]) {
            w.raise += (1.30 + 0.05 * m * osc(self.u, 1.4)) * smooth(0.2, 1.0, up);
        }
        b
    }

    /// Cut short: how much of everything is still there.
    fn left(&self) -> f32 {
        self.gone.map_or(1.0, |t| 1.0 - smooth(0.0, 0.28, t))
    }
    /// Springs that go on whatever it does.
    fn swings(&mut self) {
        let dt = self.dt;
        wobbles(&mut self.ends, self.bar.at.y, 3.4, 0.30, dt);
        // (Something that was put elsewhere from one picture to the next is no reason to bend.)
        if (self.ends.x - self.bar.at.y).abs() > 0.35 {
            self.ends = Wob { x: self.bar.at.y, v: 0.0 };
        }
        let full = self.eaten.iter().map(|e| 1.0 - *e as f32 / BITES as f32).sum::<f32>() * 0.5;
        self.bar.bend = ((self.bar.at.y - self.ends.x) * 0.55 * (0.4 + 0.6 * full)).clamp(-0.07, 0.07) + 0.015 * full;
        // (In its beak it is the stick that draws at the duck: its ends are ahead.)
        self.bar.bend -= 0.09 * self.level * self.rests[1];
        wobbles(&mut self.sways, 0.0, 2.6, 0.16, dt);
        self.sways.x = self.sways.x.clamp(-0.4, 0.4);
        let tip = [0.0, 0.04, 0.08, 0.14, 0.24];
        wobbles(&mut self.tips, tip[self.eaten[0]] - tip[self.eaten[1]], 2.2, 0.22, dt);
        self.chews += dt;
        for q in &mut self.counts {
            q.t += dt;
        }
        self.counts.retain(|q| q.t < FLIES);
    }
    /// Is it the stick they press there? It is, too, where that rests while it goes up and down by itself: there they have seen it a
    /// moment ago, and there they go on clicking while it flies. What is well below that is its belly, and can be pinched as ever.
    fn near(&self, at: Vec2) -> bool {
        let now = self.bar.far(at);
        if self.at != At::Lift {
            return now < self.wide;
        }
        let mut rests = held(0.0);
        rests.at.x = self.bar.at.x;
        let low = at.y < seen(rests.at).y - self.wide;
        rests.far(at) < self.wide || now < if low { 0.10 } else { self.wide }
    }
    /// It is their turn: a hand is of use now, on the stick or anywhere on the duck.
    fn yours(&self) -> bool {
        match self.at {
            At::Lift | At::Slip(_) | At::Tilt | At::Lazy => true,
            At::Fetch => self.u > if self.knows { 1.1 } else { 2.3 },
            _ => false,
        }
    }
    /// The stick can be pressed there. (Also when that is of no use: it answers all the same.)
    fn open(&self) -> bool {
        self.bar.size > 0.5 && (self.at != At::Fetch || self.u > if self.knows { 0.75 } else { 1.15 })
    }
    /// A rim around the bare stick, and around the pea when that is to be pressed, that nobody sees and a click lands on: they are thin, and
    /// no hand is that steady. (As `Pad`, but before the first press.)
    fn rims(&self, c: &mut Canvas, cam: &Cam) {
        // One disc beside the other, all along the stick; and one for the pea.
        const DISCS: usize = 24;
        for k in 0..=DISCS + 1 {
            let (at, half) = match self.pea {
                Some(p) if k > DISCS && self.presses_pea(seen(p)) => (p, bar::PEA),
                _ if k <= DISCS && self.open() => (self.bar.spot(2.0 * k as f32 / DISCS as f32 - 1.0), bar::THICK),
                _ => continue,
            };
            let (mid, r) = (cam.at(at), (half + self.rim) * cam.unit);
            // (Not up to the edge of the picture, or that would grow for it.)
            let (w, h) = (c.w, c.h);
            let clip = |v: f32, most: usize| (v.max(1.0) as usize).min(most - 1);
            let part = [clip(mid.x - r, w), clip(mid.y - r, h), clip(mid.x + r + 1.0, w), clip(mid.y + r + 1.0, h)];
            let px = c.on(part);
            for y in part[1]..part[3] {
                // (Row by row, as far as the disc is wide there: they lie over each other, and this is done in every picture.)
                let wide = (r * r - (y as f32 + 0.5 - mid.y).powi(2)).max(0.0).sqrt();
                let (from, to) = (clip(mid.x + 0.5 - wide, w), clip(mid.x + 0.5 + wide, w));
                for p in &mut px[y * w + from..y * w + to] {
                    p[3] = p[3].max(1);
                }
            }
        }
    }
}

impl Act for Gym {
    fn name(&self) -> &'static str {
        "gym"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pads(&self) -> bool {
        true
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        (self.fresh, self.goal) = (false, [0.0; 2]);
        self.leaned(c);
        // (Never half behind the edge of the screen.)
        let cross = Vec2::new(CROSS.x.min(c.free(1.0) - 0.25).max(1.0), CROSS.y);
        let stop = self.both.step(c, cross, 2.5);
        // (Whoever has got the pea off its head has done that with a poke. It does not take that amiss.)
        self.dt = if self.freed.is_some() { c.dt } else { self.both.dt(c) * if self.early { ends::HASTE } else { 1.0 } };
        self.u += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.begin(c);
        }
        if self.at != At::Fetch {
            // (People have made the window narrower meanwhile: it goes on in the middle of what is left.)
            c.walk.x += makes_room(c) * (1.0 - (-8.0 * c.dt).exp());
        }
        // A finger needs more room than a pointer.
        let px = c.area.scale / c.unit;
        self.wide = (if c.means == Means::Touch { 34.0 } else { 20.0 } * px).max(0.14);
        self.edge = [1.0, -1.0].map(|s| (c.free(s) - 0.08).clamp(1.0, 1.60));
        self.hand(c);
        match self.at {
            At::Fetch => self.fetches(c),
            At::Lift => self.lifts(c),
            At::Slip(k) => self.slips(c, k),
            At::Tilt => self.tilts(c),
            At::Falls => self.falls(c),
            At::Lazy => self.lazes(c),
            At::Show => self.shows(c),
            At::End(how) => self.ends(c, how),
        }
        if !matches!(self.at, At::Slip(_)) && self.fallen.is_some() {
            self.fallen = self.fallen.map(|(w, at, k)| (w, at, k - 6.0 * self.dt)).filter(|q| q.2 > 0.0);
        }
        if let Some((pose, bar, reach)) = &self.old {
            let k = smooth(0.0, self.glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
                self.bar = bar.mix(&self.bar, k);
                self.reach = mix(reach, &self.reach, k);
            } else {
                self.old = None;
            }
        }
        self.last = *c.pose;
        // The stick has knocked at its head: it blinks.
        self.knock += c.dt;
        let blinks = hold(self.knock, 0.20, 0.03, 0.09);
        c.pose.face.eye.iter_mut().for_each(|e| e.upper = lerp(e.upper, -0.6, blinks));
        c.pose.squash -= 0.035 * blinks;
        // A poke goes all through it: what it holds goes down and up with it, or away from them (huff.rs), and what lies on its head goes wherever that goes.
        let (tall, top) = (c.pose.squash, ends::crown(c.pose));
        if self.freed.is_none() {
            self.both.wear(c.pose);
        }
        let up = self.bar.at.y - c.pose.at.y;
        if !matches!(self.at, At::Falls | At::Lazy) && (0.45..1.95).contains(&up) {
            let held = Vec3::new(self.both.huff.aside(), up * (c.pose.squash / tall - 1.0), 0.0);
            let goes = held.lerp(ends::crown(c.pose) - top, smooth(1.3, 1.6, up));
            self.bar.at += goes;
            self.reach.iter_mut().for_each(|r| r.to += goes);
        }
        let worn = worn(c.mood, c.pose);
        if self.crowned {
            self.flung = ends::crown(&worn);
            self.pea = Some(self.flung);
        }
        if self.bar.at.z > 0.5 {
            // (What is behind it, or on its head, has nothing to do with its belly.)
            let out = clears(c.skin.rig, c.soft, &worn, &self.bar);
            self.bar.at.z += out;
            self.reach.iter_mut().for_each(|r| r.to.z += out);
        }
        self.swings();
        for (r, goal) in self.rests.iter_mut().zip(self.goal) {
            glide(r, goal, 0.03, c.dt);
        }
        // The pointer comes near the stick: from now on that is not so thin. (Where people use their fingers nobody sees them coming.)
        let hand = c.hand.pointer.map(|p| (p - c.spot) / c.unit * Vec2::new(1.0, -1.0));
        let near = c.means == Means::Touch || hand.is_some_and(|p| self.bar.far(p) < 40.0 * px || self.pea.is_some_and(|q| seen(q).distance(p) < 40.0 * px));
        self.rim = if near { (20.0 * px - bar::THICK).max(10.0 * px) } else { 0.0 };
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        // All of it shrinks where it is. Only a chick does not: that gets behind the duck, wherever it is.
        let t = self.gone.get_or_insert(0.0);
        *t += dt;
        if let Some(k) = &mut self.chick {
            k.at = k.at.lerp(Vec3::new(-0.10, 0.0, -0.80), (dt / (0.26 - *t + dt).max(1e-3)).min(1.0));
            if !self.crowned {
                // (With what it has in its beak.)
                self.pea = self.pea.map(|_| k.mouth());
            }
        }
        let left = self.left();
        self.bar.size = self.bar.size.min(left);
        self.bar.at.y -= 0.9 * dt * (self.bar.at.y > 0.2) as u8 as f32;
        left > 0.0
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        if self.both.wants(at) {
            return true;
        }
        let end = |k: usize| self.eaten[k] < BITES && seen(self.bar.spot(1.0 - 2.0 * k as f32)).distance(at) < 0.24 + 0.10;
        // (When it is not their turn, only what they have really hit.)
        let near = if self.yours() { self.near(at) } else { self.bar.far(at) < bar::THICK + self.rim.max(0.06) };
        self.open() && (near || (0..2).any(end)) || self.presses_pea(at)
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        self.space_for()
    }
    fn crown(&self, p: &Pose) -> f32 {
        // Flat as a cake it is not as tall; and there is a pea.
        0.35 + 1.70 * p.squash.clamp(0.5, 1.1) + p.at.y
    }
    fn pace(&self) -> f32 {
        self.paces()
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        // On its head, or in its beak, it is wherever they are in this very picture.
        let mut bar = self.bar;
        for (k, hook, at) in [(0, Hook::Crown, Vec3::new(0.0, 0.0, CROWN.z)), (1, Hook::Beak, Vec3::new(0.0, 0.0, -0.09))] {
            bar.at = bar.at.lerp(rig.hook(hook).transform_point3(at), self.rests[k]);
        }
        bar.draw(rig, cam);
        for (k, end) in [1.0, -1.0].into_iter().enumerate() {
            let (mut plate, mut bites) = (self.plate, self.eaten[k]);
            if (k, bites) == (self.bitten, BITES) && self.chews < 0.08 {
                // (The last of it goes into its beak, and is not just gone.)
                (plate.size, bites) = (plate.size * smooth(0.08, 0.0, self.chews), BITES - 1);
            }
            plate.draw(rig, cam, &bar, end, bites, self.sways.x + self.upright);
        }
        if let Some(at) = self.pea {
            let head = rig.hook(Hook::Crown).transform_point3(Vec3::new(0.02, 0.10, 0.03));
            let at = if self.crowned { head } else { at.with_y(at.y.max(head.y - self.sinks())) };
            // (It gets smaller on its way out, until there is none, and comes in like that: neither from one picture to the next.)
            let edge = self.edge[(at.x < 0.0) as usize];
            bar::pea(rig, cam, at, self.left() * (1.0 - smooth(edge - 0.45, edge, at.x.abs())), at.x * 9.0);
        }
        if let Some(k) = &self.chick {
            k.draw(rig, cam);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        bar::shadow(c, body, cam, &self.bar, self.eaten);
        if let Some(k) = &self.chick {
            let far = (-1.6 * k.at.y).exp();
            crate::fx::shade(c, body, cam.at(Vec3::new(k.at.x, 0.0, k.at.z)), Vec2::new(0.24, 0.06) * cam.unit, 0.24 * far);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let size = SIZE * cam.unit * self.left();
        // Thick letters with a white rim, and no paper behind them as in the games: here the numbers are things. One of them falls down and
        // breaks, and a paper would stick in the ground; and one that is wide enough for a "9.9" would hide a brow.
        let mut number = |at: Vec3, k: f32, words: &str| {
            if k > 0.15 {
                text::write_rimmed(c, cam.at(at), size * k, ink(RED, 1.0), ink(0xFFFFFF, 1.0), words);
            }
        };
        for q in &self.counts {
            // Beside its head, and lower than what it says.
            let up = 1.50 + 0.32 * back_out(part(0.0, FLIES, q.t));
            number(Vec3::new(-q.x, up, 0.4), back_out(q.t / 0.12) * smooth(0.0, 0.08, FLIES - q.t), q.words);
        }
        if let Some((words, at, k)) = self.fallen {
            number(at.extend(0.5), k.min(1.0), words);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.rim > 0.0 && self.gone.is_none() {
            self.rims(c, cam);
        }
        // Cut short, the cross gets smaller where it is, as all the rest does.
        let left = self.left();
        if let Some(at) = self.both.cross().filter(|_| left > 0.0) {
            let by = cam.unit * (1.0 - left);
            let mut small = *cam;
            (small.x, small.y, small.unit) = (cam.x + at.x * by, cam.y - at.y * by, cam.unit * left);
            self.both.front(c, &small);
        }
    }
}
