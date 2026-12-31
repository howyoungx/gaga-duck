//! Three bowls and a pea. Which one is it under? None: it is in its cheek, and anybody can see that. Whoever turns the bowls over finds
//! nothing; whoever pokes its face gets the pea. The third time its beak is empty, too. It sits a little crooked, and will not get up.
//!
//! The bowls themselves, how it gets out of it, and the bowl that stays on its head are in things.rs.
use super::nudge::{Nudge, Wait};
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::props::bar::{blanket, pea};
use crate::props::chick::{Chick, Eyes};
use crate::props::tub;
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::synth::Sound;
use crate::util::{self, bump, glide, hold, lerp};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use things::{bowl, HIGH, WIDE};

mod things;

pub const DEED: Deed = Deed {
    name: "bowls",
    menu: "三只碗",
    far: |p| if p.times > 0 { format!("（中 {} 回）", p.far) } else { "（它说豆在碗里）".into() },
    feels: ["在看碗，嘴很清白", "豆在碗里，别看我脸"],
    says: &[
        ("bowls.ready", &["盯好了，我手很快。", "一颗豆，三只碗。看好。", "豆进碗。你猜哪只。", "我手快，你别眨眼。"]),
        ("bowls.nudge", &["在哪只？随便猜。", "点一只碗。", "猜啊。三选一。", "别看我，看碗。"]),
        ("bowls.none", &["没有。你再想想。", "空的。真奇怪。", "刚才还在的。", "不是这只。看碗，别看我。"]),
        ("bowls.cheek", &["嘴里？嘴里是牙。", "这边脸本来就鼓。", "天生的。一边大。", "我没有。那是脸。"]),
        ("bowls.jumped", &["它自己跳进来的。", "豆会认嘴。不怪我。", "我就帮它含一会儿。", "咦。它怎么在这儿。"]),
        ("bowls.learnt", &["看，嘴里也没有。", "啊——你看，空的。", "这回嘴里真没有。", "随便看。三十颗牙。"]),
        ("bowls.itself", &["算了，我急。在这儿。", "笨。下面。在下面。", "你不猜，我憋不住了。", "提示：我坐得很高。"]),
        ("bowls.brood", &["我没藏，我在孵。", "嘘。它快出壳了。", "被子都盖了，不算藏。", "这叫保温，不叫藏。"]),
        ("bowls.mine", &["碗归我，豆归它们。", "豆没了。碗挺合适。", "天怎么黑了。", "它们偷的。我是藏的。"]),
        ("bowls.keep", &["看完了吧。我接着孵。", "豆是我的，碗也是。", "明天出来一只豆。", "别吵，豆要睡了。"]),
        ("bowls.stack", &["没有碗，玩不了。", "碗？什么碗？", "我今天只有帽子。", "三只都没了。真怪。"]),
        ("bowls.no", &["不玩。豆不同意。", "碗在晾着，改天。", "你老猜我脸，没意思。", "先说好，不许看脸。"]),
        ("bowls.next", &["昨天那颗豆还没回来。", "碗还认得我的头。", "今天我嘴里没东西。", "我又练了。手更快了。"]),
    ],
    ends: &["caught", "itself"],
    low: 0.35,
    balks: &[("bowls.stack", || Box::<things::Stack>::default())],
    mark: Some((20.0 * 60.0, || Box::<things::Hat>::default())),
    new: |with| Box::new(Bowls::new(with)),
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
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

const CROSS: Vec2 = Vec2::new(1.35, 2.05);
const REACHES: f32 = 1.75;
/// So far apart they stand, and so far before it.
const APART: f32 = 0.85;
const LANE: f32 = 1.05;
/// A real one would be too small to see.
const PEA: f32 = 1.6;
const LIES: f32 = crate::props::bar::PEA * PEA;
/// The bowl is up; stands there; and is down again.
const UP: f32 = 0.18;
const STANDS: f32 = 0.95;
/// It covers the pea with one; two of them change places, twice.
const HIDES: f32 = 0.75;
const SWAP: f32 = 0.45;
/// So round is the cheek with the pea in it: nobody can miss that.
const FULL: f32 = 1.9;
/// It rolls off, that far.
const ROLLS: f32 = 0.75;
const OFF: f32 = 0.95;
/// Nobody finds it: so long it can stand that.
const PATIENT: f32 = 10.0;
const TIRED: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Fetch,
    Hide,
    Guess,
    /// Out with it. (It could not help laughing.)
    Spit(bool),
    /// Down there. Down there!
    Points,
    Rolls,
    Caught,
    Itself,
}

#[derive(Clone, Copy)]
struct Bowl {
    x: f32,
    /// Seconds since it was turned over; since it has hopped.
    open: f32,
    hop: f32,
    /// Off its place, and how large.
    by: Vec3,
    size: f32,
}

pub struct Bowls {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    /// The bowls stand there already: they have come off its head (things.rs).
    there: bool,
    over: bool,
    old: Option<(Pose, f32)>,
    /// The side it rolls to; the chicks run off to the other one.
    side: f32,
    hops: f32,
    wait: Wait,
    bowls: [Bowl; 3],
    /// Which round it is; which bowls they have seen the inside of; how often they have poked it.
    round: u32,
    seen: u8,
    last: usize,
    pokes: u32,
    hits: u32,
    helps: bool,
    /// Nobody plays: it turns them over itself.
    solo: Option<f32>,
    /// The pea is in this cheek.
    full: usize,
    cheek: [f32; 2],
    /// How far it sits.
    sits: f32,
    pose: Pose,
    gone: f32,
}

impl Bowls {
    fn new(with: &str) -> Self {
        let b = |i: i32| Bowl { x: i as f32 * APART, open: 9.0, hop: 9.0, by: Vec3::ZERO, size: 0.0 };
        Bowls {
            both: Both::new("bowls", with), at: At::Fetch, u: 0.0, dt: 0.0, t: 0.0, begun: false, there: false, over: false, old: None, side: 1.0, hops: 0.0, wait: Wait::new(false),
            bowls: [b(-1), b(0), b(1)], round: 0, seen: 0, last: 1, pokes: 0, hits: 0, helps: false, solo: None, full: 0, cheek: [0.0; 2], sits: 0.0, pose: Pose::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u) = (at, 0.0);
        // (Once round is where it was: it does not whirl back.)
        self.old = Some((Pose { roll: (self.pose.roll + PI).rem_euclid(TAU) - PI, ..self.pose }, glides));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    /// So far this bowl is up, 0 to 1.
    fn up(b: &Bowl) -> f32 {
        smooth(0.0, UP, b.open) * (1.0 - smooth(UP + STANDS, UP + STANDS + 0.16, b.open))
    }
    /// The second time there is somebody under the first bowl. (Which? The last one that was turned over, as long as it is the only one.)
    fn lodger(&self) -> bool {
        self.round == 1 && self.seen.count_ones() == 1 && self.bowls[self.last].open < UP + STANDS + 0.2
    }
    #[optimize(size)]
    fn turns_over(&mut self, c: &mut Ctx, i: usize) {
        if self.bowls[i].open < UP + STANDS {
            return;
        }
        self.bowls[i].open = 0.0;
        self.last = i;
        self.seen |= 1 << i;
        c.sound(Sound::Pop, 0.8 + 0.1 * i as f32, 0.6);
        c.sound(if self.lodger() { Sound::Peep } else { Sound::Whoosh }, 1.2, 0.4);
        // (Nobody is there: then it does not talk all the while.)
        if !self.lodger() && self.solo.is_none() {
            self.both.recite(c, "none");
        }
    }

    // ---- what it does ----

    #[optimize(size)]
    fn fetches(&mut self, c: &mut Ctx) {
        let t = self.u;
        c.walk.x += self.hops * if t < 0.6 { self.dt / 0.6 } else { 0.0 };
        for (i, b) in self.bowls.iter_mut().enumerate().filter(|_| !self.there) {
            // They drop out of nowhere, one after the other.
            let lands = 0.30 + 0.16 * i as f32;
            let k = part(lands - 0.22, lands, t);
            (b.size, b.by.y) = (smooth(0.0, 0.5, k), 0.8 * (1.0 - k * k));
            if t >= lands && t - self.dt < lands {
                b.hop = 0.12;
                c.sound(Sound::Tick, 0.7 + 0.12 * i as f32, 0.8);
            }
        }
        // Here is the pea.
        let p = &mut *c.pose;
        let k = smooth(0.35, 0.60, t);
        p.wing[0].raise += 2.1 * k;
        p.wing[0].swing += 0.6 * k;
        p.head.z += 0.10 * k;
        face(p, &mien::SMUG, 0.75, 0.55, smooth(0.0, 0.3, t));
        if self.now(0.60) {
            c.sound(Sound::Ding, 1.4, 0.35);
            self.both.say(c, "ready");
        }
        if t > 1.35 {
            // (It is tired: then only the last one, that is the best.)
            self.round = if self.both.tired() { 2 } else { 0 };
            self.go(At::Hide, 0.12);
        }
    }
    /// Down goes the bowl, and its head with it, very low. After that one of its cheeks is full.
    #[optimize(size)]
    fn hides(&mut self, c: &mut Ctx) {
        let (t, n) = (self.u, self.last);
        let x = self.bowls[n].x;
        const SHUTS: f32 = 0.40;
        self.bowls[n].by.y = 0.36 * hold(t, SHUTS + 0.04, 0.14, 0.12);
        let low = hold(t - 0.08, 0.60, 0.20, 0.16);
        let p = &mut *c.pose;
        p.lean.x -= 0.32 * low;
        p.head.x -= 0.40 * low;
        p.head.y += 0.35 * x * low;
        p.at.x += 0.30 * x * low;
        p.crane += vec3(0.0, -0.10, 0.14) * low;
        p.squash *= 1.0 - 0.10 * low;
        wings(p, 0.7 * low, 0.8 * low);
        face(p, &mien::KEEN, 0.4 * x, -0.9, 1.0);
        if self.now(SHUTS) {
            c.sound(Sound::Tick, 0.8, 0.7);
            c.sound(Sound::Gulp, 1.3, 0.35);
            self.full = usize::from(x < 0.0 || x == 0.0 && c.rng.chance(0.5));
        }
        if t > SHUTS && (self.round < 2 || t < HIDES + 2.0 * SWAP + 0.5) {
            self.cheek[self.full] = FULL;
        }
        // Two of them change places, and two more. Anybody can follow that.
        let p = &mut *c.pose;
        let quick = t - HIDES;
        if quick > 0.0 {
            let turn = ((quick / SWAP) as usize).min(1);
            let k = smooth(0.0, 1.0, part(0.0, SWAP, quick - SWAP * turn as f32));
            let (a, b) = if turn == 0 { (0, 1) } else { (1, 2) };
            let far = (self.bowls[b].x - self.bowls[a].x) * k;
            self.bowls[a].by = vec3(far, 0.0, 0.34 * bump(k));
            self.bowls[b].by = vec3(-far, 0.0, -0.22 * bump(k));
            p.wing[0].raise = 0.75 + 0.30 * osc(quick, 4.0);
            p.wing[1].raise = 0.75 - 0.30 * osc(quick, 4.0);
            p.wing.iter_mut().for_each(|w| w.swing = 1.0);
            p.roll += 0.05 * osc(quick, 2.2);
            p.face.tongue = 1.0;
            if quick - self.dt <= SWAP * turn as f32 {
                c.sound(Sound::Slide, 1.1 + 0.15 * turn as f32, 0.6);
            }
            if k >= 1.0 {
                for i in [a, b] {
                    self.bowls[i].by = Vec3::ZERO;
                }
            }
        }
        // The third time it looks what is behind it, and that takes a while. Then its face is as thin as anybody's.
        let last = HIDES + 2.0 * SWAP;
        if self.round < 2 {
            if t >= last {
                self.guess();
            }
            return;
        }
        let q = t - last;
        if q > 0.0 {
            let p = &mut *c.pose;
            let back = hold(q, 1.15, 0.22, 0.22);
            p.yaw = 3.0 * back * self.side;
            p.at.y += 0.10 * bump(part(0.45, 0.75, q));
            p.tail.x += 0.5 * osc(q, 4.0) * back;
            face(p, &mien::SMUG, 0.6, 0.2, smooth(0.8, 0.95, q));
            if self.now(last) || self.now(last + 0.9) {
                c.sound(Sound::Slide, 1.3, 0.3);
            }
            if self.now(last + 0.5) {
                self.cheek = [0.0; 2];
                c.sound(Sound::Plop, 1.2, 0.5);
            }
            if q > 1.15 {
                self.sits = smooth(1.15, 1.45, q);
                if self.now(last + 1.40) {
                    c.sound(Sound::Thud, 1.1, 0.4);
                    c.soft.bounce(-1.2);
                }
            }
            if q > 1.55 {
                self.guess();
            }
        }
    }
    fn guess(&mut self) {
        (self.seen, self.pokes) = (0, 0);
        self.wait = Wait::new(self.helps || self.both.past.is_some_and(|p| p.times >= 2) || self.round > 0);
        self.go(At::Guess, 0.12);
    }
    #[optimize(size)]
    fn guesses(&mut self, c: &mut Ctx, poked: Option<Region>) {
        let t = self.u;
        let mut hand = false;
        for q in c.touches {
            if let Touch::Down(at) = q {
                if let Some(i) = self.over(*at) {
                    self.solo = None;
                    self.turns_over(c, i);
                    hand = true;
                }
            }
        }
        if poked.is_some() {
            hand = true;
            self.pokes += 1;
        }
        if hand {
            (self.helps, self.solo) = (true, None);
            self.both.earn(c, (3.0 + 3.0 * self.round as f32 + self.seen.count_ones() as f32).min(12.0));
        }
        let shut = self.bowls.iter().all(|b| b.open > UP + STANDS + 0.16);
        if let Some(r) = poked {
            if self.round == 2 {
                self.hits += 1;
                self.go(At::Rolls, 0.06);
                return;
            }
            // It has it in its other cheek. Then it has it no more.
            if self.pokes >= 2 - self.round {
                self.hits += 1;
                self.go(At::Spit(false), 0.05);
                return;
            }
            self.full = match r { Region::CheekL => 1, Region::CheekR => 0, _ => 1 - self.full };
            c.sound(Sound::Gulp, 1.5, 0.5);
            self.both.recite(c, "cheek");
        } else if self.round < 2 && self.seen == 7 && shut {
            self.solo = None;
            if !self.helps {
                // Nobody is there. Then it comes to the point.
                self.round = 2;
                self.go(At::Hide, 0.15);
            } else {
                self.go(At::Spit(true), 0.08);
            }
            return;
        }
        match self.wait.step(self.dt, hand) {
            Some(Nudge::Shows) => (0..3).for_each(|i| self.bowls[i].hop = -0.13 * i as f32),
            Some(Nudge::Says) if self.round < 2 => self.both.say(c, "nudge"),
            Some(Nudge::Alone) if self.round < 2 => {
                (self.solo, self.helps) = (Some(0.0), false);
            }
            _ => {}
        }
        if let Some(s) = &mut self.solo {
            let was = *s;
            *s += self.dt;
            let (a, b) = ((was / 1.25) as usize, (*s / 1.25) as usize);
            if was == 0.0 || a != b {
                if let Some(i) = (0..3).find(|i| self.seen >> i & 1 == 0) {
                    self.turns_over(c, i);
                }
            }
        }
        self.cheek[self.full] = if self.round < 2 { FULL } else { 0.0 };
        self.cheek[1 - self.full] = 0.0;

        let b = self.bowls[self.last];
        let looks = hold(b.open, UP + STANDS, 0.10, 0.15);
        let p = &mut *c.pose;
        p.curious *= 0.3;
        let way = b.x / APART;
        // Nothing is the matter. Watch the bowls. (And one short look at its own cheek.)
        let cheek = if self.full == 0 { 1.0 } else { -1.0 };
        face(p, &mien::SMILE, 0.6 * osc(t, 0.45), -0.8, 1.0);
        let idle = (t + 1.0).rem_euclid(2.6) - 1.9;
        if self.round < 2 {
            face(p, &mien::SPEECHLESS, cheek, -0.5, hold(idle, 0.30, 0.05, 0.05));
            face(p, &mien::SURPRISED, 0.0, 0.7, hold(idle - 0.30, 0.35, 0.05, 0.10));
        } else {
            // Its beak is as empty as can be.
            let open = hold(t - 0.15, 2.3, 0.15, 0.2);
            face(p, &mien::SURPRISED, 0.0, 0.2, open);
            p.beak = lerp(p.beak, 1.0, open);
            p.face.purse *= 1.0 - open;
            p.head.x += 0.16 * open;
            // It sits badly, and does not know why anybody should ask.
            face(p, &mien::SPEECHLESS, 0.7, 0.5, hold(idle, 0.5, 0.06, 0.1) * (1.0 - open));
            p.roll += 0.02 * osc(t, 0.8);
            if self.now(0.25) && self.helps {
                self.both.recite(c, "learnt");
            }
        }
        // It is as surprised as they are.
        let p = &mut *c.pose;
        face(p, &mien::SURPRISED, 0.9 * way, -0.95, looks);
        p.head += vec3(-0.30, 0.34 * way, -0.06 * way) * looks;
        p.lean.x -= 0.16 * looks;
        p.at.x += 0.10 * way * looks;
        let glance = hold(b.open - 0.70, 0.30, 0.04, 0.04);
        if self.round < 2 {
            face(p, &mien::SPEECHLESS, cheek, -0.4, glance);
            face(p, &mien::SMUG, -cheek, 0.7, hold(b.open - 1.0, 0.4, 0.04, 0.2));
            p.beak = p.beak.min(0.10);
        }
        if let Some(s) = self.solo {
            // It does that itself, with a wing.
            let i = usize::from(way < -0.1);
            p.wing[i].swing += 1.2 * hold(s.rem_euclid(1.25), 0.5, 0.08, 0.2);
            p.wing[i].raise += 0.8 * hold(s.rem_euclid(1.25), 0.5, 0.08, 0.2);
        }
        let patient = if self.both.tired() { TIRED } else { PATIENT };
        if self.round == 2 && (t > patient && shut && !hand && self.bowls[self.last].open > 3.0 || t > 2.4 * patient) {
            c.bubble.hush_read();
            self.go(At::Points, 0.12);
        }
    }
    #[optimize(size)]
    fn spits(&mut self, c: &mut Ctx, laughs: bool) {
        let bursts = if laughs { 0.75 } else { 0.15 };
        let t = self.u;
        let q = t - bursts;
        self.cheek = [if q < 0.0 { FULL } else { 0.0 }; 2];
        let p = &mut *c.pose;
        let holds = 1.0 - smooth(0.0, 0.04, q);
        p.squash *= 1.0 - 0.10 * smooth(-0.15, 0.0, q) * holds + 0.05 * bump(part(0.0, 0.25, q));
        p.at.x += 0.018 * osc(t, 13.0) * holds;
        p.head.x += -0.15 * holds + 0.22 * bump(part(0.0, 0.35, q));
        face(p, &mien::TICKLED.shut(), 0.0, 0.0, 1.0);
        p.beak = 0.0;
        if q > 0.0 {
            face(p, if laughs { &mien::LAUGH } else { &mien::STARTLED }, 0.0, -0.4, 1.0);
            p.beak = 1.0 - 0.5 * smooth(0.2, 0.6, q);
            face(p, &mien::SURPRISED, 0.0, -1.0, smooth(0.45, 0.55, q));
            face(p, &mien::SMUG, 0.8, 0.5, smooth(1.35, 1.50, q));
        }
        self.last = 1;
        // Up goes the brim, and in it rolls; as if nobody had done that.
        self.bowls[1].by.y = 0.26 * hold(q - 0.72, 0.36, 0.08, 0.10);
        c.score(t - self.dt - bursts, q, &[
            (0.0, Sound::Burst, 1.1, 0.8), (0.02, Sound::Pop, 1.2, 0.8), (0.50, Sound::Ding, 1.7, 0.6), (0.52, Sound::Tick, 1.8, 0.7), (0.74, Sound::Tick, 1.4, 0.4), (1.08, Sound::Tick, 0.8, 0.7),
        ]);
        if self.now(bursts) {
            self.both.earn(c, 6.0 + 4.0 * self.round as f32);
            c.soft.bounce(1.4);
        }
        if self.now(bursts + 1.45) {
            c.bubble.hush_read();
            self.both.recite(c, "jumped");
        }
        if q > 3.0 {
            self.round = if self.both.tired() { 2 } else { self.round + 1 };
            self.go(At::Hide, 0.12);
        }
    }
    /// Where it is on its way from the beak to under the bowl.
    fn flies(&self, from: Vec3) -> Option<Vec3> {
        let At::Spit(laughs) = self.at else { return None };
        let q = self.u - if laughs { 0.75 } else { 0.15 };
        let on = vec3(0.10, HIGH + LIES, LANE + 0.05);
        let before = vec3(0.22, LIES, LANE + WIDE + 0.22);
        let to = vec3(0.0, LIES, LANE);
        Some(match q {
            q if q < 0.0 || q > 1.12 => return None,
            q if q < 0.5 => from.lerp(on, q / 0.5) + Vec3::Y * 0.55 * bump(q / 0.5),
            q if q < 0.74 => on.lerp(before, part(0.5, 0.74, q)) + Vec3::Y * 0.26 * bump(part(0.5, 0.74, q)),
            _ => before.lerp(to, smooth(0.78, 1.04, q)) + Vec3::Y * 0.07 * bump(part(0.74, 0.86, q)),
        })
    }
    #[optimize(size)]
    fn points(&mut self, c: &mut Ctx) {
        let t = self.u;
        let i = usize::from(self.side < 0.0);
        let p = &mut *c.pose;
        face(p, &mien::HUFFY, 0.0, 0.0, 1.0);
        p.cheek = [0.0; 2];
        face(p, &mien::SPEECHLESS, 0.4 * self.side, -1.0, smooth(0.9, 1.0, t));
        p.wing[i].raise += 0.35 + 0.30 * osc(t, 2.6);
        p.wing[i].swing += 0.5;
        p.at.y += 0.04 * osc(t, 2.6).abs();
        p.roll -= 0.05 * self.side;
        if self.now(0.12) && self.helps {
            self.both.recite(c, "itself");
        }
        if t > 2.3 {
            self.go(At::Rolls, 0.06);
        }
    }
    #[optimize(size)]
    fn rolls(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        let k = smooth(0.0, 1.0, part(0.0, ROLLS, t));
        self.sits = 1.0 - k;
        self.aside(part(0.05, 0.40, t));
        let p = &mut *c.pose;
        p.pivot = 0.95;
        p.at = vec2(OFF * s * k, 0.16 * bump(k));
        p.roll = -s * TAU * k;
        wings(p, 1.0 * bump(k), 0.3);
        face(p, &mien::DIZZY, 0.0, 0.0, 1.0 - smooth(0.85, 0.95, t));
        // What? Where? Oh, that.
        face(p, &mien::SHY, -s, -0.7, smooth(0.85, 0.95, t));
        face(p, &mien::SMUG, -0.8 * s, -0.5, smooth(1.5, 1.65, t));
        c.score(t - self.dt, t, &[(0.02, Sound::Whoosh, 0.8, 0.6), (0.38, Sound::Tick, 0.9, 0.6), (ROLLS, Sound::Thud, 0.9, 0.6)]);
        if self.now(ROLLS) {
            c.soft.bounce(-1.8);
        }
        if self.now(1.0) {
            c.bubble.hush_read();
            self.both.recite(c, "brood");
        }
        if t > 3.0 {
            self.both.earn(c, 16.0);
            self.both.done(c, self.hits);
            let itself = self.both.ending(c) == "itself";
            self.go(if itself { At::Itself } else { At::Caught }, 0.10);
        }
    }
    /// The bowl in the middle hops onto the one beside it.
    fn aside(&mut self, k: f32) {
        self.bowls[1].by = vec3(-self.side * APART * smooth(0.0, 1.0, k), 0.13 * smooth(0.4, 1.0, k) + 0.35 * bump(k), 0.0);
    }
    /// The chicks have it. And it has a bowl over its eyes.
    #[optimize(size)]
    fn caught(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        self.aside(1.0);
        const RUNS: f32 = 1.30;
        const HAT: f32 = 2.40;
        const HITS: f32 = 3.75;
        const HOME: f32 = 6.9;
        let chase = smooth(RUNS + 0.2, 1.95, t);
        let wrong = smooth(HAT + 0.35, HITS, t);
        let home = smooth(HOME, HOME + 0.6, t);
        self.sits = smooth(HITS, HITS + 0.25, t) * (1.0 - smooth(HOME - 0.25, HOME, t));
        let p = &mut *c.pose;
        p.at.x = s * lerp(lerp(lerp(OFF, 0.30, chase), 1.05, wrong), 0.0, home);
        let run = hold(t - RUNS - 0.2, 0.55, 0.08, 0.1) + hold(t - HAT - 0.35, HITS - HAT - 0.35, 0.1, 0.06) + hold(t - HOME, 0.6, 0.1, 0.1);
        let step = osc(t, 3.2);
        for (i, f) in p.foot.iter_mut().enumerate() {
            let k = if i == 0 { step } else { -step };
            f.at.y += 0.16 * k.max(0.0) * run;
            f.pitch += 0.3 * k * run;
        }
        p.roll += 0.09 * step * run;
        p.yaw = 0.75 * s * (hold(t - HAT - 0.30, HITS - HAT - 0.30, 0.15, 0.12) - hold(t - RUNS - 0.1, HAT - RUNS - 0.1, 0.12, 0.15));
        face(p, &mien::SMUG, 0.9 * s, 0.4, 1.0);
        face(p, &mien::STARTLED, -s, -0.6, smooth(RUNS - 0.10, RUNS, t));
        wings(p, 1.1 * run + 0.25 * osc(t, 5.0) * run, 0.5);
        // In the dark.
        face(p, &mien::SURPRISED, 0.0, 0.0, smooth(HAT, HAT + 0.1, t));
        if t > HITS {
            face(p, &mien::DIZZY, 0.0, 0.0, 1.0 - smooth(HITS + 0.7, HITS + 0.8, t));
            face(p, &mien::RESIGNED, 0.0, 0.9, smooth(HITS + 0.9, HITS + 1.0, t));
            face(p, &mien::SMUG, 0.6, 0.3, smooth(5.6, 5.75, t));
        }
        p.squash *= 1.0 - 0.12 * hold(t - HAT, 0.2, 0.03, 0.15) - 0.14 * hold(t - HITS, 0.3, 0.03, 0.25);
        c.score(t - self.dt, t, &[
            (0.55, Sound::Peep, 1.0, 0.5), (0.95, Sound::Peep, 1.2, 0.5), (RUNS, Sound::Surprise, 1.0, 0.7), (1.55, Sound::Step, 1.0, 0.5), (1.75, Sound::Step, 1.1, 0.5),
            (1.95, Sound::Tick, 0.7, 0.9), (HAT, Sound::Bonk, 1.0, 0.9), (2.9, Sound::Step, 1.0, 0.5), (3.15, Sound::Step, 1.1, 0.5), (3.4, Sound::Step, 1.0, 0.5),
            (HITS, Sound::Thud, 0.7, 0.9), (HITS + 0.02, Sound::DuangBelly, 0.9, 0.7), (4.50, Sound::Squeak, 1.2, 0.4),
        ]);
        if self.now(HAT) || self.now(HITS) {
            c.soft.bounce(-1.8);
        }
        if self.now(HITS) {
            for i in 0..5 {
                c.fx.pop(if i % 2 == 0 { Bit::Star } else { Bit::Puff }, vec2(p_x(s) + 0.3 * (i as f32 - 2.0), if i % 2 == 0 { 1.9 } else { 0.1 }), c.rng);
            }
        }
        if self.now(5.0) {
            self.both.mark(c);
        }
        if self.now(4.85) {
            self.both.earn(c, 19.0 + if self.helps { 6.0 } else { 0.0 });
            self.both.say(c, "mine");
        }
        self.tidies(smooth(HOME - 0.2, HOME + 0.2, t));
        self.over = t > HOME + 0.75;
    }
    /// It has shown it. Now that is enough.
    #[optimize(size)]
    fn itself(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        self.aside(1.0);
        const HAT: f32 = 1.70;
        const HOME: f32 = 5.2;
        let k = smooth(0.0, 1.0, part(0.1, 0.1 + ROLLS, t));
        self.sits = k * (1.0 - smooth(HOME, HOME + 0.3, t));
        let p = &mut *c.pose;
        p.pivot = 0.95;
        p.at = vec2(OFF * s * (1.0 - k), 0.16 * bump(k));
        p.roll = -s * TAU * (1.0 - k) * f32::from(k > 0.0);
        wings(p, 1.0 * bump(k), 0.3);
        face(p, &mien::SMUG, 0.6, 0.3, 1.0);
        face(p, &mien::SQUINT, 0.0, 1.0, hold(t - HAT, 0.8, 0.04, 0.1));
        face(p, &mien::BLISS, 0.0, 0.0, smooth(HAT + 0.9, HAT + 1.05, t));
        p.squash *= 1.0 - 0.12 * hold(t - HAT, 0.2, 0.03, 0.15);
        c.score(t - self.dt, t, &[(0.1, Sound::Whoosh, 0.9, 0.5), (0.85, Sound::Thud, 1.0, 0.5), (1.25, Sound::Tick, 0.8, 0.7), (HAT, Sound::Bonk, 1.2, 0.7), (HAT + 1.2, Sound::Hum, 1.0, 0.5)]);
        if self.now(HAT) {
            c.soft.bounce(-1.4);
        }
        if self.now(2.0) {
            self.both.mark(c);
        }
        if self.now(HAT + 0.9) {
            self.both.earn(c, 19.0 + if self.helps { 6.0 } else { 0.0 });
            self.both.say(c, "keep");
        }
        self.tidies(smooth(HOME, HOME + 0.3, t));
        self.over = t > HOME + 0.55;
    }
    fn tidies(&mut self, k: f32) {
        self.bowls.iter_mut().for_each(|b| b.size = b.size.min(1.0 - k));
    }

    // ---- where things are ----

    fn over(&self, at: Vec2) -> Option<usize> {
        let far = |b: &Bowl| ((at.x - b.x) / 0.40).hypot((at.y - 0.0) / 0.36);
        (0..3).filter(|i| self.bowls[*i].size > 0.9 && far(&self.bowls[*i]) < 1.0).min_by(|a, b| far(&self.bowls[*a]).total_cmp(&far(&self.bowls[*b])))
    }
    /// How far the lodger has got up.
    fn stands(&self) -> f32 {
        let b = &self.bowls[self.last];
        if self.lodger() { smooth(0.0, 0.25, b.open) * (1.0 - smooth(0.80, UP + STANDS, b.open)) } else { 0.0 }
    }
    /// The two that take the pea along: which way they have got, and where they are.
    #[optimize(size)]
    fn thieves(&self) -> Option<([Chick; 2], Vec3)> {
        let (t, s) = (self.u, self.side);
        if self.at != At::Caught || t > 2.95 {
            return None;
        }
        // Off to the side with it, and round, and behind its back: there it does not look.
        const ROUND: f32 = 1.60;
        let far = part(1.25, 2.95, t);
        let (sin, cos) = (PI * far).sin_cos();
        let goes = vec3(s * (0.38 * far - ROUND * sin), 0.0, -1.62 * far * far * (3.0 - 2.0 * far));
        let heads = vec2(s * (0.38 - PI * ROUND * cos), -1.62 * 6.0 * far * (1.0 - far));
        let lifts = smooth(0.95, 1.20, t);
        let mut mid = Vec3::ZERO;
        let both = [0, 1].map(|who| {
            let m = if who == 0 { -1.0 } else { 1.0 };
            // Out from behind it, on both sides of the pea.
            let k = smooth(0.0, 0.9, t);
            let stand = vec3(0.34 * m, 0.0, 0.62);
            let at = vec3(OFF * s, 0.0, -1.0).lerp(stand, k) + vec3(-0.9 * s, 0.0, 0.0) * bump(k) * 0.7 + goes - Vec3::X * 0.18 * m * far;
            mid += at * 0.5;
            let q = Chick { at, ..Chick::new(who) };
            if k < 0.98 {
                return Chick { yaw: -0.7 * s, ..q }.run(t, 2.6);
            }
            let carries = Chick { wing: [1.1 * lifts; 2], reach: [0.9 * lifts; 2], ..q };
            if far > 0.0 {
                return Chick { yaw: heads.x.atan2(heads.y), eyes: Eyes::Laughing, ..carries }.run(t, 2.8);
            }
            Chick { yaw: -0.8 * m, squash: 1.0 - 0.18 * bump(part(0.85, 1.1, t)), beak: bump(part(0.9, 1.2, t)), ..carries }
        });
        Some((both, mid + vec3(0.0, lerp(LIES, 0.50, lifts), 0.16)))
    }
}
fn p_x(s: f32) -> f32 {
    1.05 * s
}

impl Act for Bowls {
    fn name(&self) -> &'static str {
        "bowls"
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
        self.at == At::Guess
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let x = CROSS.x.min(c.free(1.0) - 0.25).max(0.30);
        let stop = self.both.step(c, vec2(x, CROSS.y + 0.7 * (CROSS.x - x)), 2.5);
        self.both.huff.still = true;
        // A poke is what this is about: it does not take offence, it is found out.
        let poked = c.poke.map(|p| p.0).filter(|_| self.at == At::Guess && self.u > 0.05);
        if poked.is_some() {
            self.both.huff = Default::default();
        }
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.pose = c.plain;
            self.hops = makes_room(c, [REACHES; 2]);
            self.side = -c.side(2.6, REACHES);
            self.there = things::left(c);
            if self.there {
                self.bowls.iter_mut().for_each(|b| b.size = 1.0);
            }
        }
        if self.at != At::Fetch {
            self.both.stays(c, [REACHES; 2]);
        }
        for b in &mut self.bowls {
            b.open += self.dt;
            b.hop += self.dt;
        }
        match self.at {
            At::Fetch => self.fetches(c),
            At::Hide => self.hides(c),
            At::Guess => self.guesses(c, poked),
            At::Spit(laughs) => self.spits(c, laughs),
            At::Points => self.points(c),
            At::Rolls => self.rolls(c),
            At::Caught => self.caught(c),
            At::Itself => self.itself(c),
        }
        let k = self.sits;
        let p = &mut *c.pose;
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.13 * m, 0.08, 0.40) * k;
            f.pitch += 0.95 * k;
            f.yaw += 0.25 * k;
        }
        let egg = if matches!(self.at, At::Caught) { 0.0 } else { k };
        p.at.y += 0.08 * egg - 0.10 * (k - egg);
        p.roll += 0.08 * egg * self.side;
        for i in 0..2 {
            let goal = self.cheek[i];
            glide(&mut self.pose.cheek[i], goal, 0.05, self.dt);
            let held = self.pose.cheek[i];
            p.cheek[i] = p.cheek[i].max(held);
        }
        let cheeks = self.pose.cheek;
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        self.pose = *c.pose;
        self.pose.cheek = cheeks;
        self.both.wear(c.pose);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.tidies(smooth(0.0, 0.22, self.gone));
        self.both.packs(dt) | (self.gone < 0.30)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at) || self.at == At::Guess && self.over(at).is_some()
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        let far = |s: f32| if self.at == At::Caught && self.side == -s { 4.2 } else { 2.0 };
        Room { left: far(-1.0), right: far(1.0), up: 2.9, down: 0.70 }
    }
    fn tilt(&self) -> f32 {
        lerp(TILT, 0.17, self.bowls[0].size)
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        for b in &self.bowls {
            let up = Self::up(b) + b.by.y;
            tub::shade(c, cam, vec3(b.x + b.by.x, 0.0, LANE + b.by.z), WIDE * b.size, b.size * (1.0 - 0.6 * up.min(1.0)));
        }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.2, self.gone);
        let t = self.u;
        // One of them is not on the ground any more, but on somebody.
        let hat = match self.at {
            At::Caught => Some((1.95, 2.40, 4.40)),
            At::Itself => Some((1.25, 1.70, 1.70)),
            _ => None,
        }.filter(|h| t > h.0);
        for (i, b) in self.bowls.iter().enumerate() {
            if i == 1 && hat.is_some() {
                continue;
            }
            let up = Self::up(b);
            let lodges = if i == self.last { self.stands() } else { 0.0 };
            let hop = 0.12 * bump(part(0.0, 0.24, b.hop));
            let at = vec3(b.x, 0.0, LANE) + b.by + Vec3::Y * (hop + if self.lodger() && i == self.last { 0.60 * lodges } else { 0.32 * up });
            let tips = if self.lodger() && i == self.last { 0.10 * osc(b.open, 2.0) * lodges } else { -0.9 * up };
            // While it rolls the pea in, its brim is up in front.
            let tips = tips - if matches!(self.at, At::Spit(_)) { 1.4 * b.by.y } else { 0.0 };
            bowl(rig, cam, at, vec3(tips, 0.3 * i as f32, 0.25 * hop * osc(b.hop, 4.0)), b.size);
            if lodges > 0.05 {
                let k = Chick {
                    at: vec3(b.x, 0.0, LANE - 0.02),
                    squash: lerp(0.32, 1.0, lodges),
                    wide: 0.7 * hold(b.open - 0.3, 0.3, 0.05, 0.1),
                    look: vec2(-b.x.signum() * 0.4, 0.8),
                    // It takes hold of the brim, and shuts the door.
                    wing: [2.0 * smooth(0.60, 0.75, b.open); 2],
                    beak: hold(b.open - 0.35, 0.25, 0.05, 0.05),
                    ..Chick::new(1)
                };
                k.draw(rig, cam);
            }
        }
        if let Some((from, lands, slips)) = hat {
            let k = part(from, lands, t);
            let start = vec3(-self.side * APART, 0.13, LANE);
            let on = things::on_face(rig);
            let crown = things::on_head(rig);
            let eyes = if slips > lands { smooth(slips, slips + 0.3, t) } else { 1.0 };
            let there = things::between(&on, &crown, eyes);
            if k < 1.0 {
                let (scale, turn, to) = there.to_scale_rotation_translation();
                let at = start.lerp(to, k) + Vec3::Y * 0.9 * bump(k);
                let spin = glam::Quat::from_rotation_x(-TAU * k) * glam::Quat::IDENTITY.slerp(turn, k);
                things::draw(rig, cam, &glam::Affine3A::from_scale_rotation_translation(Vec3::ONE.lerp(scale, k) * left, spin, at));
            } else if self.both.bare() || t < if self.at == At::Caught { 5.32 } else { 2.32 } {
                things::draw(rig, cam, &(there * glam::Affine3A::from_scale(Vec3::splat(left.max(0.01)))));
            }
        }
        // And the pea.
        let beak: Vec3 = rig.hook(Hook::Beak).translation.into();
        let middle = vec3(self.bowls[self.last].x, LIES, LANE);
        let wing: Vec3 = rig.hook(Hook::WingL).transform_point3(vec3(0.05, 0.06, 0.06));
        let spot = match self.at {
            At::Fetch if t > 0.35 => Some(wing),
            At::Hide if self.pokes + self.seen as u32 == 0 && self.hits == 0 && t < 0.42 => Some(wing.lerp(middle, smooth(0.05, 0.30, t)) + Vec3::Y * 0.2 * bump(part(0.05, 0.30, t))),
            At::Hide if t < 0.42 => Some(middle),
            _ => self.flies(beak),
        };
        if let Some(at) = spot {
            pea(rig, cam, at, PEA * left * if self.at == At::Fetch { smooth(0.35, 0.5, t) } else { 1.0 }, 5.0 * at.x);
        }
        let thieves = self.thieves();
        let nest = match self.at {
            At::Rolls => t > 0.12,
            At::Caught => true,
            At::Itself => t < 0.75,
            _ => false,
        };
        if nest {
            let (at, tucked) = thieves.as_ref().map_or((vec3(0.0, LIES, 0.62), f32::from(self.at != At::Caught)), |q| (if t > 0.95 { q.1 } else { vec3(0.0, LIES, 0.62) }, 1.0 - smooth(0.95, 1.1, t)));
            if self.at != At::Caught || thieves.is_some() {
                pea(rig, cam, at + Vec3::Y * 0.10 * tucked, 1.25 * PEA * left, 0.0);
            }
            // (The blanket stays behind.)
            let lies = if self.at == At::Caught { self.bowls[0].size } else { 1.0 };
            blanket(rig, cam, vec3(0.0, lerp(0.05, 0.135, tucked), 0.78), 0.85 * left * lies);
        }
        if let Some((both, _)) = thieves {
            // (When it is cut short they run behind it.)
            both.iter().for_each(|k| Chick { at: k.at.lerp(vec3(0.0, 0.0, -1.0), 1.0 - left), ..*k }.draw(rig, cam));
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
