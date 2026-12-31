//! Pumping it up. One stroke, and what swells is not its belly, it is a foot. Whoever presses that finds the air somewhere else: none of it
//! is ever lost. When there is too much of it all of that slides into the belly, and then people should not press there. Or should.
//!
//! The pump and its hose are in things.rs, what is left of it and how it gets out of it in after.rs.
use super::nudge::{Nudge, Wait};
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::props::tub;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{self, bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Vec2, Vec3};
use std::cell::Cell;
use std::collections::VecDeque;
use things::{Pump, HIGH};

mod after;
mod things;

pub const DEED: Deed = Deed {
    name: "pump",
    menu: "打气",
    far: |p| if p.times > 0 { format!("（漏过 {} 回）", p.times) } else { "（它说自己是满的）".into() },
    feels: ["气先借我一口", "那只脚，不是我的"],
    says: &[
        ("pump.ready", &["打气？我本来就是满的。", "打吧。鼓的是肚子。", "就一口。我很有数。", "我不缺气。你随便按。"]),
        ("pump.nudge", &["往下按。", "按那个横把。", "把手，按一下。", "它在等你按。"]),
        ("pump.mm", &["唔。", "唔唔。", "唔？", "唔唔唔！"]),
        ("pump.foot", &["脚自己要长，我没管。", "没鼓。是你按得太近。", "这只脚一直这么大。", "鞋小了而已。"]),
        ("pump.moved", &["按下去也没用，它搬家了。", "它搬家了。我没留它。", "那边也不是我鼓的。", "你按你的，它住它的。"]),
        ("pump.tuft", &["头轻了。脑子没变。", "这是新发型。", "头发有想法，正常。", "上面风大。"]),
        ("pump.full", &["我本来就是满的。", "够了。……再说吧。", "一口都不要了。", "满了。你看，肚子没鼓。"]),
        ("pump.ball", &["别按肚子。", "肚子不能按。真的。", "谁都别碰肚子。", "看可以，别按。"]),
        ("pump.small", &["我没变小，是你坐远了。", "漏了一点。……一大点。", "我没小。是桌面大了。", "站远点看，都这样。"]),
        ("pump.hic", &["我没打嗝。是地在跳。", "嗝。……不是我。", "气走了，我没送。", "头发本来就这样。"]),
        ("pump.lend", &["这只脚，借我二十分钟。", "剩一只脚，不急。", "这只先鼓着，好看。", "留一口，路上用。"]),
        ("pump.sip", &["没味道的。不打了。", "喝完了。剩一口在脸上。", "这汽水没有水。", "吸错头了？没有。"]),
        ("pump.no", &["不打。……嘴先借你插。", "不打。我又不是球。", "气留着，我不缺。", "打气？先问我的脚。"]),
        ("pump.next", &["昨天那口气还在走。", "脚问你今天打不打。", "今天我是瘪的，正好。", "把手说它想你了。"]),
    ],
    ends: &["leak", "hic"],
    low: 0.33,
    balks: &[("pump.sip", || Box::<after::Sip>::default())],
    mark: Some((20.0 * 60.0, || Box::<after::Foot>::default())),
    new: |with| Box::new(Pumps::new(with)),
    ..NONE
};

// (One copy of each, made small: see bath/mod.rs.)
#[inline(never)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
#[inline(never)]
fn back_out(t: f32) -> f32 {
    util::back_out(t)
}
#[inline(never)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

const CROSS: Vec2 = Vec2::new(1.15, 2.15);
/// So much of the screen it wants on its right and on its left.
const REACHES: [f32; 2] = [1.60, 1.05];
/// So high the top of its head gets, with its curl.
const CROWN: f32 = 2.3;
const ROOM: Room = Room { left: 1.9, right: 1.9, up: 3.7, down: 0.55 };
const PLACE: Vec3 = Vec3::new(1.10, 0.0, 0.10);

/// Where air can go: which foot, cheek, wing; the tail; the curl.
const SPOTS: usize = 8;
const FOOT: usize = 0;
const CHEEK: usize = 2;
const WING: usize = 4;
const TAIL: usize = 6;
const TUFT: usize = 7;
/// Where that is on it at rest, and where it looks to see it (right and up in the picture).
const WHERE: [(Vec3, Vec2); SPOTS] = [
    (Vec3::new(0.38, 0.12, 0.25), Vec2::new(0.55, -1.0)), (Vec3::new(-0.38, 0.12, 0.25), Vec2::new(-0.55, -1.0)),
    (Vec3::new(0.62, 1.04, 0.32), Vec2::new(1.0, -0.5)), (Vec3::new(-0.62, 1.04, 0.32), Vec2::new(-1.0, -0.5)),
    (Vec3::new(0.85, 0.50, 0.10), Vec2::new(1.0, -0.6)), (Vec3::new(-0.85, 0.50, 0.10), Vec2::new(-1.0, -0.6)),
    (Vec3::new(0.0, 0.65, -0.85), Vec2::new(-1.0, -0.2)), (Vec3::new(0.0, 2.05, 0.0), Vec2::new(0.1, 1.0)),
];
/// Now it says that it is full; and now it is.
const FULL: u32 = 8;
const MOST: u32 = 10;
/// Between one press and the next that is taken; so long a breath is on its way.
const EVERY: f32 = 0.32;
const SLIDES: f32 = 0.28;
/// It has leaked: so small it is.
const SMALL: f32 = 0.42;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Fetch,
    Pump,
    /// It sits down on the bar itself.
    Sit,
    /// All of it is in its belly.
    Ball,
    Leak,
    Small,
    /// It blows itself up again.
    Again,
    Hic,
    End(bool),
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    Pump,
    Press(usize),
}

pub struct Pumps {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    over: bool,
    old: Option<(Pose, f32)>,
    hops: f32,
    wait: Wait,

    pump: Pump,
    down: Wob,
    holds: bool,
    /// Since the last stroke, since the bar has shown how it goes.
    beat: f32,
    shows: f32,
    /// Is the hose in its beak (1)? And until when it has it out, to say something.
    mouth: f32,
    /// It stood there already: it has taken a sip out of it.
    stood: bool,
    out: f32,

    /// So many breaths are in each place, and how large that is; and those on their way: how many, from where, to where, since when.
    fill: [u32; SPOTS],
    size: [Wob; SPOTS],
    flies: Option<(u32, Option<usize>, usize, f32)>,
    last: usize,
    todo: VecDeque<Do>,
    idle: f32,
    all: u32,
    /// So often they have pressed it away; so often it has sat down there.
    moves: u32,
    sits: u32,
    helps: bool,
    said: [bool; 4],
    waddle: f32,
    /// Since the last thing happened, and where.
    since: f32,
    looks: usize,
    ball: Wob,
    small: Wob,
    pose: Pose,
    gone: f32,
}

/// The tip of its beak in this pose: there the hose ends.
fn mouth(p: &Pose) -> Vec3 {
    Rig::place(p, vec3(0.0, 1.055, 0.86))
}

impl Pumps {
    #[optimize(size)]
    fn new(with: &str) -> Self {
        Pumps {
            both: Both::new("pump", with), at: At::Fetch, u: 0.0, dt: 0.0, t: 0.0, begun: false, over: false, old: None, hops: 0.0, wait: Wait::new(false),
            pump: Pump { at: PLACE, size: 0.0, down: 0.0, end: PLACE, lump: 1.0 }, down: Wob::default(), holds: false, beat: 9.0, shows: 9.0, mouth: 0.0, stood: false, out: 0.0,
            fill: [0; SPOTS], size: [Wob::default(); SPOTS], flies: None, last: SPOTS, todo: VecDeque::new(), idle: 0.0, all: 0, moves: 0, sits: 0, helps: false,
            said: [false; 4], waddle: 9.0, since: 9.0, looks: 0, ball: Wob::default(), small: Wob { x: 1.0, v: 0.0 }, pose: Pose::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u) = (at, 0.0);
        self.old = (glides > 0.0).then_some((self.pose, glides));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }

    // ---- the hand ----

    fn on_pump(&self, at: Vec2) -> bool {
        self.pump.size > 0.8 && (at.x - self.pump.at.x).abs() < 0.42 && at.y > 0.25 && at.y < HIGH + 0.30
    }
    /// Which of them bulges there.
    #[optimize(size)]
    fn bulge(&self, at: Vec2, on: Option<Region>) -> Option<usize> {
        let k = match on {
            Some(Region::FootL) => FOOT,
            Some(Region::FootR) => FOOT + 1,
            Some(Region::CheekL) => CHEEK,
            Some(Region::CheekR) => CHEEK + 1,
            Some(Region::WingL) => WING,
            Some(Region::WingR) => WING + 1,
            Some(Region::Butt | Region::Back) => TAIL,
            Some(Region::Tuft) => TUFT,
            _ => SPOTS,
        };
        if k < SPOTS && self.fill[k] > 0 {
            return Some(k);
        }
        // A finger is broad.
        let far = |i: usize| Rig::place(&self.pose, WHERE[i].0).truncate().distance(at);
        (0..SPOTS).filter(|i| self.fill[*i] > 0 && far(*i) < 0.36).min_by(|a, b| far(*a).total_cmp(&far(*b)))
    }
    fn belly(at: Vec2) -> bool {
        at.x.abs() < 1.1 && at.y < 1.25 && at.y > -0.2
    }
    #[optimize(size)]
    fn hands(&mut self, c: &mut Ctx) {
        for t in c.touches {
            match *t {
                Touch::Down(p) if !self.both.wants(p) => {
                    let on = c.skin.rig.pick(c.skin.cam.x + p.x * c.skin.cam.unit, c.skin.cam.y - p.y * c.skin.cam.unit).map(|q| q.0);
                    let what = if self.at == At::Ball && Self::belly(p) {
                        Some(Do::Press(SPOTS))
                    } else if self.on_pump(p) && !matches!(on, Some(Region::FootL)) {
                        self.holds = true;
                        Some(Do::Pump)
                    } else {
                        self.bulge(p, on).map(Do::Press)
                    };
                    if let Some(w) = what.filter(|_| self.todo.len() < 6) {
                        self.todo.push_back(w);
                    }
                }
                Touch::Up(_) | Touch::Lost => self.holds = false,
                _ => {}
            }
        }
    }

    // ---- the air ----

    fn total(&self) -> u32 {
        self.fill.iter().sum::<u32>() + self.flies.map_or(0, |f| f.0)
    }
    /// One stroke of the bar: that goes through the hose first.
    #[optimize(size)]
    fn strokes(&mut self, c: &mut Ctx) {
        self.beat = 0.0;
        self.mouth = self.mouth.max(0.5);
        self.out = 0.0;
        self.all += 1;
        c.bubble.hush_read();
        c.sound(Sound::Puff, 0.8 + 0.05 * self.total() as f32, 0.8);
        c.sound(Sound::Slide, 1.5, 0.3);
        let to = if self.all == 1 { FOOT } else { self.elsewhere(c, self.all == 4) };
        self.flies = Some((1, None, to, -0.06));
        self.both.earn(c, self.all as f32 + if self.helps { 3.0 } else { 0.0 });
    }
    /// Somewhere else than the last time, and rather where there is none yet.
    #[optimize(size)]
    fn elsewhere(&mut self, c: &mut Ctx, feet: bool) -> usize {
        if let Some(f) = [FOOT, FOOT + 1].into_iter().find(|f| feet && self.fill[*f] == 0 && *f != self.last) {
            return f;
        }
        let of = |least: bool| (0..SPOTS).filter(|i| *i != self.last && (!least || self.fill[*i] == 0)).collect::<Vec<_>>();
        let (free, any) = (of(true), of(false));
        *c.rng.pick(if free.is_empty() { &any } else { &free })
    }
    #[optimize(size)]
    fn blows(&mut self, c: &mut Ctx) {
        self.idle += self.dt;
        self.since += self.dt;
        if let Some((n, _, to, t)) = &mut self.flies {
            *t += self.dt;
            if *t >= SLIDES {
                let (n, to) = (*n, *to);
                self.fill[to] += n;
                (self.last, self.looks, self.since, self.flies) = (to, to, 0.0, None);
                // There it is.
                c.sound(Sound::Pop, 1.25 - 0.07 * self.total().min(9) as f32, 0.9);
                c.sound(Sound::Squeak, [0.7, 0.8, 1.2, 1.25, 0.95, 1.0, 0.6, 1.5][to], 0.45);
                let node = [Node::FootL, Node::FootR, Node::CheekL, Node::CheekR, Node::WingL, Node::WingR, Node::Tail, Node::Tuft][to];
                c.soft.kick(node, vec3(0.6 * c.rng.sign(), 2.2, 0.0));
                c.soft.bounce(0.9);
            }
        }
        for (i, w) in self.size.iter_mut().enumerate() {
            let n = self.fill[i];
            let goal = if n == 0 { 0.0 } else { 1.0 + 0.13 * (n - 1).min(4) as f32 };
            w.step(goal, 3.6, if n == 0 { 0.75 } else { 0.30 }, self.dt);
            w.x = w.x.max(-0.04);
        }
        self.pump.lump = part(0.02, 0.20, self.beat);
    }
    /// What waits to be done, one after the other.
    #[optimize(size)]
    fn takes(&mut self, c: &mut Ctx) {
        if self.idle < EVERY || self.flies.is_some() {
            return;
        }
        let Some(what) = self.todo.pop_front() else { return };
        self.idle = 0.0;
        self.helps = true;
        match what {
            Do::Pump if self.total() < MOST => self.strokes(c),
            Do::Press(k) if k < SPOTS && self.fill[k] > 0 => {
                self.last = k;
                let to = self.elsewhere(c, false);
                let n = std::mem::take(&mut self.fill[k]);
                self.flies = Some((n, Some(k), to, 0.0));
                self.moves += 1;
                c.sound(Sound::SquishIn, 1.0, 0.9);
                c.sound(Sound::Stretch, 1.3, 0.6);
                self.both.earn(c, (self.all + self.moves).min(14) as f32 + 3.0);
            }
            _ => {}
        }
    }
    /// It takes the hose out for a moment, and has something to say.
    fn speaks(&mut self, c: &mut Ctx, what: &str) {
        if self.both.recite(c, what) {
            self.out = 2.6;
        }
    }

    /// All that is blown up, laid over whatever it does.
    #[optimize(size)]
    fn bulges(&self, p: &mut Pose) {
        let a: [f32; SPOTS] = std::array::from_fn(|i| self.size[i].x);
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            let f = a[FOOT + i];
            p.swell.foot[i] = 1.10 * f;
            p.foot[i].at += vec3(0.07 * m, 0.0, 0.12) * f;
            p.lean.z += 0.16 * m * f;
            p.hips.y += 0.09 * f;
            if self.fill[CHEEK + i] > 0 || a[CHEEK + i] > 0.02 {
                p.cheek[i] = 1.55 * a[CHEEK + i];
            }
            let w = a[WING + i];
            p.swell.wing[i] = 0.80 * w;
            p.wing[i].raise = p.wing[i].raise.max(0.95 * w) + 0.08 * w * osc(self.t, 0.7);
            p.wing[i].swing += 0.35 * w;
        }
        let (tail, tuft) = (a[TAIL], a[TUFT]);
        p.swell.tail = 1.25 * tail;
        p.tail += vec2(0.25 * osc(self.t, 1.1), 0.35) * tail;
        p.yaw += 0.72 * tail.min(1.1);
        p.head.y -= 0.42 * tail.min(1.1);
        p.pitch -= 0.15 * tail;
        p.swell.tuft = 1.40 * tuft;
        p.crane.y += 0.09 * tuft;
        p.head.z += 0.05 * osc(self.t, 0.6) * tuft;
    }

    // ---- what it does ----

    #[optimize(size)]
    fn fetches(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.pump.size = if self.stood { 1.0 } else { back_out(part(0.05, 0.35, t)) };
        self.pump.at.y = 0.55 * bump(part(0.08, 0.44, t));
        c.walk.x += if t < 0.6 { self.hops * self.dt / 0.6 } else { 0.0 };
        // (After a sip it has the hose in its beak still.)
        self.mouth = smooth(1.75, 1.95, t).max(if self.stood { 1.0 - smooth(0.55, 0.85, t) } else { 0.0 });
        let p = &mut *c.pose;
        let looks = if self.stood { 0.0 } else { hold(t, 0.85, 0.12, 0.12) };
        face(p, &mien::CURIOUS, 1.0, -0.5, looks);
        p.head.y += 0.30 * looks;
        face(p, &mien::SMUG, 0.0, 0.1, smooth(0.80, 0.92, t));
        // Out with the belly: that is what will grow.
        p.lean.x -= 0.10 * smooth(1.9, 2.2, t);
        if self.now(0.05) {
            c.sound(Sound::Whoosh, 1.2, 0.4);
        }
        if self.now(0.42) {
            c.sound(Sound::Thud, 1.2, 0.5);
            c.fx.pop(Bit::Puff, vec2(PLACE.x - 0.2, 0.1), c.rng);
            c.soft.bounce(-0.5);
        }
        if self.now(0.55) {
            self.both.say(c, "ready");
            // (The pump is on its right.)
            super::hangs(c, CROWN, true);
        }
        if self.now(1.90) {
            c.sound(Sound::Tick, 0.8, 0.5);
        }
        if t > 2.0 || t > 0.9 && !self.todo.is_empty() {
            self.idle = EVERY;
            self.go(At::Pump, 0.15);
        }
    }
    #[optimize(size)]
    fn waits(&mut self, c: &mut Ctx) {
        self.takes(c);
        let n = self.total();
        let busy = self.flies.is_some() || !self.todo.is_empty();
        self.out -= self.dt;
        glide(&mut self.mouth, if self.out > 0.0 || n >= FULL && self.since > 0.6 { 0.0 } else { 1.0 }, 0.05, self.dt);
        // What it has to say about it.
        if self.since > 0.75 && self.since - self.dt <= 0.75 && !busy {
            let once = |s: &mut Self, i: usize| !std::mem::replace(&mut s.said[i], true);
            if n >= FULL && once(self, 0) {
                self.both.say(c, "full");
            } else if self.moves >= 1 && once(self, 1) {
                self.speaks(c, "moved");
            } else if self.looks == TUFT && self.moves > 0 && once(self, 2) {
                self.speaks(c, "tuft");
            } else if self.looks < CHEEK && self.all >= 2 && once(self, 3) {
                self.speaks(c, "foot");
            } else if c.rng.chance(0.5) && self.both.recite(c, "mm") {
                c.sound(Sound::Muffled, 1.1, 0.5);
            }
        }
        // On two of those it cannot walk.
        self.waddle += self.dt;
        if self.fill[FOOT] > 0 && self.fill[FOOT + 1] > 0 && self.since > 1.4 && !busy && self.waddle > 6.0 {
            self.waddle = 0.0;
        }
        let (since, looks, waddle) = (self.since, WHERE[self.looks].1, self.waddle);
        let p = &mut *c.pose;
        let full = n >= FULL;
        face(p, &mien::SMUG, 0.0, 0.2, if self.all == 0 { 1.0 } else { 0.0 });
        p.lean.x -= 0.10 * if self.all == 0 { 1.0 } else { 0.0 };
        if self.all > 0 {
            // It looks at that. It looks at you. It is nothing.
            face(p, &mien::SMUG, 0.75, 0.1, 1.0);
            face(p, &mien::SURPRISED, looks.x, looks.y, hold(since, 0.85, 0.05, 0.10));
            let bow = hold(since, 0.85, 0.12, 0.14);
            p.head += vec3(0.24 * looks.y, 0.34 * looks.x, 0.0) * bow;
            face(p, &mien::SPEECHLESS, 0.0, 0.0, hold(since - 0.85, 1.0, 0.08, 0.12));
            if full {
                face(p, &mien::HUFFY, -0.9, 0.3, smooth(0.6, 0.75, since));
                p.head.y -= 0.30 * smooth(0.6, 0.8, since);
            }
        }
        // It is on its way through it: a lump under the skin.
        if let Some((_, from, to, k)) = self.flies {
            let k = part(0.0, SLIDES, k);
            let up = from.is_some_and(|f| WHERE[f].0.y < WHERE[to].0.y);
            p.gulp = (if up { 1.0 - k } else { k }).clamp(0.02, 0.98);
            face(p, &mien::STARTLED.shut(), 0.0, lerp(-1.0, 1.0, if up { k } else { 1.0 - k }), 1.0);
            p.squash *= 1.0 + 0.04 * bump(k);
        }
        let w = hold(waddle, 2.4, 0.15, 0.15);
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.at.y += 0.10 * w * osc(waddle, 1.7).max(0.0) * if i == 0 { 1.0 } else { 0.0 } + 0.10 * w * (-osc(waddle, 1.7)).max(0.0) * if i == 1 { 1.0 } else { 0.0 };
        }
        p.roll += 0.10 * w * osc(waddle, 1.7);
        if w > 0.5 && (waddle * 3.4).fract() < self.dt * 3.4 {
            c.sound(Sound::Squeak, 0.8 + 0.2 * ((waddle * 3.4) as i32 % 2) as f32, 0.45);
            c.sound(Sound::Step, 0.7, 0.4);
        }
        if n >= MOST && !busy && since > 0.55 {
            c.bubble.hush_read();
            self.go(At::Ball, 0.10);
            return;
        }
        // Nobody? Then it has to do that itself. It would never do that.
        match self.wait.step(self.dt, busy || self.holds || since < 1.0 && self.helps) {
            Some(Nudge::Shows) => self.shows = 0.0,
            Some(Nudge::Says) => {
                self.both.recite(c, "nudge");
            }
            _ => {}
        }
        if !busy && since > 0.9 && (self.wait.alone() && since > 1.0 || full && since > 2.7) {
            c.bubble.hush_read();
            self.sits += 1;
            self.go(At::Sit, 0.10);
        }
    }
    /// Up, down on the bar with its behind, and back. Nothing has happened.
    #[optimize(size)]
    fn squats(&mut self, c: &mut Ctx) {
        const UP: f32 = 0.22;
        const ON: f32 = 0.62;
        const OFF: f32 = 1.12;
        const DOWN: f32 = 1.50;
        let t = self.u;
        let there = smooth(UP, ON, t) * (1.0 - smooth(OFF, DOWN, t));
        self.pump.at.x = lerp(PLACE.x, 0.42, there);
        self.pump.at.z = lerp(PLACE.z, 0.0, there);
        let (a, b) = (part(UP, ON, t), part(OFF, DOWN, t));
        let p = &mut *c.pose;
        face(p, &mien::SMUG, -1.0, 0.4, 1.0);
        face(p, &mien::TICKLED.shut(), 0.0, 0.0, hold(t - ON, 0.40, 0.03, 0.1));
        p.at.x = 0.42 * there;
        // (Its behind stays on the bar.)
        let seat = HIGH - things::DEEP * self.down.x.clamp(0.0, 1.1) - 0.04;
        p.at.y = if t < ON { seat * smooth(0.0, 0.8, a) + 0.38 * bump(a) } else if t < OFF { seat } else { seat * (1.0 - b * b) + 0.20 * bump(b) };
        p.squash *= 1.0 - 0.14 * hold(t, UP, 0.14, 0.05) - 0.12 * hold(t - ON, 0.42, 0.04, 0.2) - 0.14 * hold(t - DOWN + 0.02, 0.3, 0.05, 0.2);
        wings(p, 1.0 * bump(a) + 0.8 * bump(b) + 0.25, 0.2);
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.05 * m, 0.05, 0.10) * there;
            f.pitch += (0.55 + 0.2 * osc(t, 2.4) * m) * there;
        }
        if self.now(UP) {
            c.sound(Sound::Flap, 1.1, 0.5);
        }
        if self.now(ON) {
            self.strokes(c);
            c.sound(Sound::Bonk, 0.8, 0.4);
        }
        self.holds = t > ON && t < OFF;
        glide(&mut self.mouth, if t > ON - 0.2 { 1.0 } else { 0.0 }, 0.04, self.dt);
        if self.now(DOWN) {
            c.sound(Sound::Thud, 1.1, 0.4);
            c.soft.bounce(-0.8);
        }
        if t > DOWN + 0.25 {
            self.pump.at = PLACE;
            self.holds = false;
            // (Three of its own are enough, if nobody lends a hand; two when it is tired of this.)
            if self.wait.alone() && self.sits >= if self.both.tired() { 2 } else { 3 } {
                self.go(At::Ball, 0.10);
            } else {
                self.go(At::Pump, 0.12);
            }
        }
    }
    /// Everything into the belly. Only its eyes move.
    #[optimize(size)]
    fn balls(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.12) {
            self.fill = [0; SPOTS];
            self.flies = None;
            c.sound(Sound::Gulp, 0.7, 0.9);
            c.sound(Sound::Stretch, 0.6, 1.0);
        }
        self.ball.step(if t > 0.12 { 1.0 } else { 0.0 }, 2.6, 0.28, self.dt);
        if self.now(0.42) {
            c.sound(Sound::DuangBelly, 0.7, 0.9);
        }
        glide(&mut self.mouth, if t > 0.3 { 0.0 } else { 1.0 }, 0.04, self.dt);
        let p = &mut *c.pose;
        self.rounds(p, t);
        face(p, &mien::STARTLED.shut(), 0.0, -1.0, hold(t, 0.9, 0.06, 0.1));
        face(p, &mien::SURPRISED.shut(), osc(t - 0.9, 0.55), 0.35 * osc(t - 0.9, 1.1), smooth(0.85, 0.95, t));
        p.curious = 0.0;
        if self.now(1.10) {
            self.both.recite(c, "ball");
        }
        // Somebody presses it. Of course.
        let pressed = t > 0.45 && self.todo.iter().any(|d| *d == Do::Press(SPOTS));
        if t > 0.45 {
            self.todo.clear();
        }
        let goes = if self.helps { 7.0 } else { 3.6 };
        if pressed || t > goes {
            c.bubble.hush_read();
            self.both.done(c, 1);
            let leak = self.both.ending(c) == "leak" || pressed;
            if pressed {
                self.helps = true;
                c.sound(Sound::SquishIn, 0.8, 1.0);
                c.soft.kick(Node::Belly, vec3(0.0, 0.0, -3.0));
            }
            self.go(if leak { At::Leak } else { At::Hic }, 0.0);
        }
    }
    /// Round as it is it hardly touches the ground.
    #[optimize(size)]
    fn rounds(&self, p: &mut Pose, t: f32) {
        let b = self.ball.x;
        p.belly = b.max(0.0);
        p.swell.ball = b;
        p.squash *= 1.0 - 0.06 * b;
        p.size *= 1.0 + 0.10 * b;
        p.at.y += 0.32 * b + 0.02 * osc(t, 0.8) * b;
        p.roll += 0.04 * osc(t, 0.45) * b;
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            p.wing[i].raise += (0.95 + 0.12 * osc(t + 0.1 * i as f32, 2.6)) * b;
            p.wing[i].swing += 0.25 * b;
            p.foot[i].at += vec3(0.16 * m, 0.02, 0.74) * b;
            p.foot[i].pitch += (0.75 + 0.18 * m * osc(t, 2.2)) * b;
        }
        p.crane.y += 0.05 * b;
    }
    /// Out it goes. And with it nearly all of the duck.
    #[optimize(size)]
    fn leaks(&mut self, c: &mut Ctx) {
        const LONG: f32 = 2.2;
        let t = self.u;
        let k = part(0.12, LONG, t);
        self.ball.x = 1.0 - smooth(0.0, 0.85, k);
        self.small.x = lerp(1.0, SMALL, k * k * (1.6 - 0.6 * k));
        self.mouth = 0.0;
        let blows = hold(t, LONG + 0.05, 0.06, 0.12);
        let p = &mut *c.pose;
        self.rounds(p, t);
        p.size *= self.small.x;
        face(p, &mien::LAUGH, 0.0, 0.0, blows);
        mien::DIZZY.shut().on(p, smooth(0.25, 0.4, t));
        p.beak = lerp(0.35, 1.0, blows * (0.75 + 0.25 * osc(t, 9.0)));
        // It shakes, and slides back and forth on what comes out of it.
        p.roll += 0.10 * osc(t, 7.0) * blows;
        p.at.x += 0.10 * osc(t, 2.3) * blows;
        p.head.y += 0.35 * osc(t, 3.1) * blows;
        p.wing.iter_mut().for_each(|w| w.raise += 0.4 * osc(t, 8.0) * blows);
        let at = mouth(p);
        if self.now(0.04) {
            c.sound(Sound::Quack, 0.62, 1.0);
            c.sound(Sound::Burst, 0.7, 0.6);
        }
        if blows > 0.3 && (t * 9.0).fract() < self.dt * 9.0 {
            let side = if (t * 9.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
            c.fx.blow(at.truncate() + vec2(0.15 * side, -0.05), vec2(3.2 * side, -0.4), 0.55, c.rng);
            c.sound(Sound::Squeak, 0.8 + 0.9 * k, 0.35);
        }
        if (t * 4.0).fract() < self.dt * 4.0 && t < LONG {
            c.sound(Sound::Ga, 0.8 + 0.8 * k, 0.6);
            c.sound(Sound::Puff, 0.7 + 0.5 * k, 0.6);
        }
        if t > LONG + 0.15 {
            self.small = Wob { x: SMALL, v: 0.0 };
            self.ball = Wob::default();
            c.sound(Sound::Plop, 1.6, 0.5);
            self.both.earn(c, 17.0 + if self.helps { 5.0 } else { 0.0 });
            self.go(At::Small, 0.10);
        }
    }
    /// It is as tall as ever. People sit further away.
    #[optimize(size)]
    fn stays_small(&mut self, c: &mut Ctx) {
        let t = self.u;
        glide(&mut self.mouth, 0.0, 0.05, self.dt);
        let p = &mut *c.pose;
        let turns = hold(t, 0.75, 0.1, 0.1);
        face(p, &mien::SPEECHLESS, osc(t, 1.3), 0.0, turns);
        // Hands on its hips, nose up.
        let proud = smooth(0.75, 0.95, t);
        face(p, &mien::SMUG, 0.15, 1.0, proud);
        p.head.x += 0.28 * proud;
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing, w.twist) = (0.72 * proud, -0.35 * proud, 0.4 * proud));
        p.squash *= 1.0 + 0.05 * proud;
        let taps = bump((t * 1.8).fract()) * smooth(2.4, 2.6, t);
        p.foot[0].pitch += 0.35 * taps;
        p.size = SMALL;
        if self.now(0.95) {
            c.sound(Sound::Ga, 1.7, 0.6);
            self.both.say(c, "small");
        }
        // Another breath, please; or it gets that itself.
        let asked = t > 0.9 && self.todo.contains(&Do::Pump);
        if self.now(3.0) {
            self.shows = 0.0;
        }
        if t > 0.9 {
            self.todo.clear();
        }
        if asked || t > 6.0 {
            self.helps |= asked;
            c.bubble.hush_read();
            self.go(At::Again, 0.12);
            self.sits = if asked { 0 } else { 1 };
        }
    }
    #[optimize(size)]
    fn grows(&mut self, c: &mut Ctx) {
        // By itself it has to jump up there first: so small, that is far.
        let jump = if self.sits > 0 { 0.95 } else { 0.0 };
        let t = self.u - jump;
        let p = &mut *c.pose;
        face(p, &mien::SMUG, 0.4, 0.4, 1.0);
        if t < 0.0 {
            let k = part(0.20, 0.72, self.u);
            let sits = smooth(0.70, 0.76, self.u);
            p.at.x = 0.95 * smooth(0.0, 1.0, k) * PLACE.x;
            p.at.y = lerp(HIGH * smooth(0.0, 0.7, k) + 0.25 * bump(k), HIGH - things::DEEP * self.down.x, sits);
            wings(p, 1.2 * bump(k) + 0.3, 0.1);
            p.squash *= 1.0 - 0.18 * hold(self.u, 0.20, 0.12, 0.04) - 0.15 * sits;
            self.holds = sits > 0.5;
        } else {
            let k = smooth(0.0, 0.45, t) * f32::from(jump > 0.0);
            p.at.x = 0.95 * PLACE.x * f32::from(jump > 0.0) * (1.0 - k);
            p.at.y = (HIGH - things::DEEP) * f32::from(jump > 0.0) * (1.0 - k * k) + 0.3 * bump(k);
            p.squash *= 1.0 - 0.15 * f32::from(jump > 0.0) * (1.0 - smooth(0.0, 0.16, t));
            self.holds = t < 0.15;
        }
        glide(&mut self.mouth, if t > -0.25 { 1.0 } else { 0.0 }, 0.03, self.dt);
        if t >= 0.0 && t - self.dt < 0.0 {
            self.beat = 0.0;
            c.sound(Sound::Puff, 0.7, 0.9);
        }
        // Duang.
        const POPS: f32 = 0.22;
        if jump > 0.0 && self.now(0.20) {
            c.sound(Sound::Flap, 1.6, 0.5);
        }
        let p = &mut *c.pose;
        self.small.step(if t > POPS { 1.0 } else { SMALL }, 3.0, 0.26, self.dt);
        p.size = self.small.x;
        face(p, &mien::STARTLED.shut(), 0.0, 0.0, hold(t - POPS, 0.40, 0.03, 0.1));
        p.cheek = [1.2 * hold(t - 0.10, 0.35, 0.1, 0.1); 2];
        p.wing.iter_mut().for_each(|w| w.raise += 0.8 * hold(t - POPS, 0.5, 0.05, 0.3));
        if t >= POPS && t - self.dt < POPS {
            c.sound(Sound::DuangBelly, 1.0, 1.0);
            c.sound(Sound::Pop, 0.7, 0.8);
            c.soft.bounce(1.5);
            for x in [-0.8, 0.8] {
                c.fx.pop(Bit::Star, vec2(x, 1.2), c.rng);
            }
        }
        if t > 1.15 {
            self.go(At::End(true), 0.10);
        }
    }
    /// Nobody has pressed. So it goes out by itself, a hiccup at a time; and the last bit goes up.
    #[optimize(size)]
    fn hiccups(&mut self, c: &mut Ctx) {
        const BEAT: f32 = 0.62;
        const N: i32 = 5;
        let t = self.u;
        let n = (t / BEAT) as i32;
        let own = t - n as f32 * BEAT;
        let last = N as f32 * BEAT;
        let pops = last + 1.05;
        glide(&mut self.mouth, 0.0, 0.05, self.dt);
        self.ball.step(1.0 - (n + 1).min(N) as f32 / N as f32, 4.0, 0.35, self.dt);
        if n < N && own < self.dt {
            c.sound(Sound::Ga, 1.35 + 0.06 * n as f32, 0.8);
            c.sound(Sound::Pop, 0.8 + 0.12 * n as f32, 0.5);
            c.soft.bounce(1.6);
        }
        if self.now(last) {
            self.fill[TUFT] = 2;
            c.sound(Sound::Squeak, 1.4, 0.6);
        }
        if self.now(pops) {
            self.fill[TUFT] = 0;
            self.size[TUFT] = Wob::default();
            c.sound(Sound::Burst, 1.3, 0.5);
            c.sound(Sound::Pop, 1.4, 1.0);
            for i in 0..5 {
                c.fx.pop(if i % 2 == 0 { Bit::Feather } else { Bit::Star }, vec2(0.12 * (i as f32 - 2.0), 2.2), c.rng);
            }
        }
        let p = &mut *c.pose;
        self.rounds(p, t);
        let hic = if n < N { hold(own, 0.22, 0.03, 0.12) } else { 0.0 };
        p.at.y += 0.13 * bump(part(0.0, 0.24, own)) * f32::from(n < N);
        face(p, &mien::SPEECHLESS, 0.0, 0.0, 1.0);
        face(p, &mien::SURPRISED, 0.0, 0.3, hic);
        face(p, &mien::CURIOUS, 0.0, 1.0, smooth(last, last + 0.1, t));
        face(p, &mien::TICKLED.shut(), 0.0, 0.0, hold(t - pops, 0.25, 0.02, 0.1));
        face(p, &mien::SMUG, 0.7, 0.0, smooth(pops + 0.5, pops + 0.6, t));
        p.head.x += 0.18 * hold(t - last, 1.0, 0.1, 0.1);
        // What is left of its curl hangs into its face.
        p.tuft = vec2(0.9, 0.35) * smooth(pops, pops + 0.05, t);
        if self.now(pops + 0.6) {
            self.both.say(c, "hic");
            self.both.earn(c, 17.0 + if self.helps { 5.0 } else { 0.0 });
        }
        if t > pops + 3.0 {
            c.bubble.hush_read();
            self.go(At::End(false), 0.15);
        }
    }
    /// One breath has stayed.
    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, leaked: bool) {
        let t = self.u;
        self.pump.size = 1.0 - smooth(0.05, 0.35, t);
        glide(&mut self.mouth, 0.0, 0.05, self.dt);
        if !leaked {
            c.pose.tuft = vec2(0.9, 0.35) * (1.0 - smooth(0.2, 0.7, t));
        }
        if self.now(0.35) {
            self.both.mark(c);
            c.sound(Sound::Squeak, 0.9, 0.5);
            c.sound(Sound::Pop, 1.1, 0.5);
            c.soft.kick(Node::FootL, vec3(0.4, 2.0, 0.0));
        }
        let p = &mut *c.pose;
        face(p, &mien::SURPRISED, 0.5, -1.0, hold(t - 0.40, 0.8, 0.06, 0.1));
        p.head += vec3(-0.22, 0.18, 0.0) * hold(t - 0.40, 0.8, 0.12, 0.12);
        face(p, &mien::SMUG, 0.0, 0.1, smooth(1.15, 1.28, t));
        p.foot[0].pitch += 0.40 * bump((t * 1.6).fract()) * hold(t - 1.4, 1.9, 0.05, 0.1);
        if self.now(1.25) {
            // (Left alone it has said enough by now: its foot tells that, too.)
            if self.helps {
                self.both.recite(c, "lend");
            }
            self.both.earn(c, 19.0 + if self.helps { 6.0 } else { 0.0 });
        }
        self.over = t > 3.4;
    }
}

impl Act for Pumps {
    fn name(&self) -> &'static str {
        "pump"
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
        let x = CROSS.x.min(c.free(1.0) - 0.25).max(0.30);
        let stop = self.both.step(c, vec2(x, CROSS.y + 0.5 * (CROSS.x - x)), 2.5);
        self.both.huff.still = true;
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.pose = c.plain;
            self.wait = Wait::new(self.both.past(c).times >= 2);
            self.hops = makes_room(c, REACHES);
            if after::stood(c) {
                self.pump.size = 1.0;
                (self.stood, self.mouth) = (true, 1.0);
                self.u = 0.5;
                c.walk.x += self.hops;
            }
        }
        if self.at != At::Fetch {
            self.both.stays(c, REACHES);
        }
        self.hands(c);
        self.blows(c);
        self.beat += self.dt;
        self.shows += self.dt;
        // A stroke is quick, and it comes up by itself.
        let down = if self.holds || self.beat < 0.12 { 1.0 } else { 0.55 * hold(self.shows, 0.42, 0.14, 0.2) };
        self.down.step(down, if down > self.down.x { 5.5 } else { 2.4 }, 0.6, self.dt);
        self.pump.down = self.down.x.clamp(-0.05, 1.08);
        match self.at {
            At::Fetch => self.fetches(c),
            At::Pump => self.waits(c),
            At::Sit => self.squats(c),
            At::Ball => self.balls(c),
            At::Leak => self.leaks(c),
            At::Small => self.stays_small(c),
            At::Again => self.grows(c),
            At::Hic => self.hiccups(c),
            At::End(leaked) => self.ends(c, leaked),
        }
        self.bulges(c.pose);
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        if self.mouth > 0.5 && self.at != At::Again {
            (c.pose.beak, c.pose.face.purse) = (0.10, 0.8);
        }
        self.pose = *c.pose;
        self.both.wear(c.pose);
        // The other end is in its beak, or lies before its feet.
        let lies = vec3(0.45, 0.10, 1.05);
        let k = smooth(0.0, 1.0, self.mouth);
        self.pump.end = lies.lerp(mouth(c.pose), k) + vec3(0.1, 0.0, 0.25) * bump(k);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.pump.size = self.pump.size.min(1.0 - smooth(0.0, 0.22, self.gone));
        self.pump.end = self.pump.end.lerp(self.pump.at, smooth(0.0, 0.22, self.gone));
        self.both.packs(dt) | (self.gone < 0.25)
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.both.wants(at) || match self.at {
            At::Fetch | At::Pump | At::Small => self.on_pump(at) || self.bulge(at, on).is_some(),
            At::Ball => Self::belly(at),
            _ => false,
        }
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        ROOM
    }
    fn crown(&self, p: &Pose) -> f32 {
        0.12 + 1.93 * p.squash.clamp(0.7, 1.15) * p.size + p.at.y + 0.55 * p.swell.tuft.max(0.0)
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, self.pump.at * vec3(1.0, 0.0, 1.0), 0.24 * self.pump.size, self.pump.size);
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.pump.draw(rig, cam);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
