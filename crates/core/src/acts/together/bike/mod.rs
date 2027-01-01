//! It learns to ride. (It could do that all along, it says.) Somebody pushes the ball behind it; it gets lighter and lighter, and then the
//! hand slips off, and it does not know: "You hold me so well." It looks round. It falls. And on the way home nobody holds it either, and it
//! does not fall.
//!
//! All of it happens on one line: from where it stands (0) `long` to its side, and back. The picture is as wide as that from the beginning.
use super::nudge::{Nudge, Wait};
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::props::bar::seen;
use crate::props::tub;
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, glide, hold, lerp, part, smooth, Wob};
use cart::{Cart, Wood, LANE, SEAT};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

mod after;
mod cart;

pub const DEED: Deed = Deed {
    name: "bike",
    menu: "学骑车",
    lesson: true,
    far: |p| if p.times > 0 { format!("（摔了{}回）", p.far) } else { "（它说早就会）".into() },
    feels: ["在骑车，别按喇叭", "骑着呢，路归我"],
    says: &[
        ("bike.ready", &["扶好了吗？……扶好了。", "你扶着，我来骑。", "先说好，别松手。", "扶稳。我说的是你。"]),
        ("bike.nudge", &["推这个球。", "推一把。", "后面那个球。", "球在后面。"]),
        ("bike.steady", &["你扶得真稳。", "对，就这么扶着。", "有你扶着，我不怕。", "别松手啊。真乖。"]),
        ("bike.again", &["再扶一次，别真放。", "刚才是风推的。", "这次两只手扶。", "我不是摔，是下车。"]),
        ("bike.can", &["我会了？……我早就会。", "没人扶？……我就说吧。", "看，没有手。你的。", "原来我一直会。"]),
        ("bike.stands", &["站稳。", "满分。", "落地，十分。", "看，一动不动。"]),
        ("bike.rolls", &["这招叫下车。", "我是故意翻的。", "天和地换了一下。", "翻得圆不圆？"]),
        ("bike.brakes", &["停得多好。没人鼓掌？", "刹住了。车先怕的。", "一点都没歪。", "我和车都很冷静。"]),
        ("bike.lift", &["上来，我带你。", "坐稳，后面那位。", "手累了吧，坐这儿。", "今天我是司机。"]),
        ("bike.plaster", &["哪儿都不疼，先贴上。", "贴着好看。", "这是奖状。", "不疼，就是想贴。"]),
        ("bike.tyre", &["轮胎很硬。", "轮胎合格。脚不合格。", "这个轮子会还手。", "检查过了，是圆的。"]),
        ("bike.back", &["没坐反。", "是车装反了。", "这样看得见你。", "我倒着也会骑。"]),
        ("bike.no", &["鸭子有翅膀。", "我走路就很快。", "车自己不想动。", "我早就会，不用学。"]),
        ("bike.next", &["上回那段，是我自己骑的。", "车昨天梦见我了。", "你上回松手，我记着。", "我没摔。是地先动的。"]),
    ],
    ends: &["sits", "rolls", "brakes"],
    rare: &["lift"],
    low: 0.30,
    balks: &[("bike.tyre", || after::waits(false)), ("bike.back", || after::waits(true))],
    mark: Some((20.0 * 60.0, || Box::<after::Plaster>::default())),
    new: |with| Box::new(Bike::new(with)),
    ..NONE
};

/// It sits: its feet before it.
#[inline(never)]
fn sit(p: &mut Pose, k: f32) {
    p.squash *= 1.0 - 0.09 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.06 * m, 0.05, 0.28) * k;
        f.pitch += 1.10 * k;
        f.yaw += 0.35 * k;
    }
}
#[inline(never)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

/// The way is so long at most, and at least; so much is needed at its far end and at home.
const FAR: [f32; 2] = [0.75, 2.3];
const FORE: f32 = 1.25;
const HOME: f32 = 1.20;
/// How close to the ball a press has to be.
const NEAR: f32 = 0.36;
/// The last step up on the cart, and when it is on it.
const HOP: [f32; 2] = [2.50, 2.98];
/// Rolling without a hand: until it looks round, until it falls; and on the way home until it is there.
const LOOKS: f32 = 1.55;
const FALLS: f32 = 3.05;
const HOMES: f32 = 3.70;
/// Down on the ground: when, when the cart comes after it, when it has a word to say about that, when it gets up.
const DOWN: f32 = 0.52;
const BUMPS: f32 = 1.00;
const SAYS: f32 = 1.95;
const RISES: f32 = 3.15;

/// So high the top of its head gets on it, with its curl.
const CROWN: f32 = 2.6;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Fetch,
    Climb,
    /// Somebody pushes; nobody does. On the way out (0), on the way home (1).
    Push(usize),
    Coast(usize),
    Fall,
    Again,
    End(&'static str),
}

pub struct Bike {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    over: bool,
    old: Option<(Pose, f32)>,
    wood: Wood,
    cart: Cart,
    /// To which side it rides, how far, and how far it goes aside first.
    side: f32,
    long: f32,
    hops: f32,
    /// How far it is on this way, and how fast; and where it is on the stage.
    d: f32,
    v: f32,
    x: f32,
    wait: Wait,
    /// A hand on the ball: where, and so far from it it took hold.
    hand: Option<(Vec2, f32)>,
    held: bool,
    hands: bool,
    pushed: bool,
    shown: f32,
    said: bool,
    /// How far it had come when they let go (0 to 1).
    far: f32,
    bend: Wob,
    lean: f32,
    grip: f32,
    reach: [Reach; 2],
    /// Somebody's pointer has a seat: where, and how large it is.
    guest: Option<(Vec3, f32, f32)>,
    /// How often it has shoved the ground with a foot.
    kick: f32,
    pose: Pose,
    gone: f32,
}

impl Bike {
    #[optimize(size)]
    fn new(with: &str) -> Self {
        Bike {
            both: Both::new("bike", with), at: At::Fetch, u: 0.0, dt: 0.0, t: 0.0, begun: false, over: false, old: None, wood: Wood::new(),
            cart: Cart { size: 0.0, ..Cart::new(1.0) }, side: 1.0, long: FAR[1], hops: 0.0, d: 0.0, v: 0.0, x: 0.0, wait: Wait::new(false),
            hand: None, held: false, hands: false, pushed: false, shown: 9.0, said: false, far: 0.0, bend: Wob::default(), lean: 0.0, grip: 0.0,
            reach: Default::default(), guest: None, kick: 0.0, pose: Pose::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u, self.said) = (at, 0.0, false);
        self.old = (glides > 0.0).then_some((self.pose, glides));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn notes(&self, c: &mut Ctx, all: &[(f32, Sound, f32, f32)]) {
        c.score(self.u - self.dt, self.u, all);
    }
    /// Says that as soon as what was said before could be read, but not later than `till`.
    fn tells(&mut self, c: &mut Ctx, what: &str, from: f32, till: f32) {
        if !self.said && self.u >= from && self.u < till {
            self.said = self.both.recite(c, what);
            if self.said {
                self.hangs(c);
            }
        }
    }
    fn hangs(&self, c: &mut Ctx) {
        super::hangs(c, CROWN, c.free(1.0) < c.free(-1.0));
    }
    /// So much has to be seen on its right, and on its left.
    fn reaches(&self) -> [f32; 2] {
        let all = [self.long + FORE, HOME];
        if self.side > 0.0 { all } else { [all[1], all[0]] }
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.wait = Wait::new(past.times >= 2);
        self.long = (c.free(1.0) + c.free(-1.0) - FORE - HOME).clamp(FAR[0], FAR[1]);
        let left = after::left(c);
        self.side = left.unwrap_or_else(|| c.side(self.long + FORE, HOME));
        self.hops = makes_room(c, self.reaches());
        if left.is_some() {
            self.cart = Cart::new(self.side);
            self.go(At::Climb, 0.12);
        }
    }

    // ---- on the cart ----

    /// It sits on it, holds on to it, and we see its face: that way it goes.
    #[optimize(size)]
    fn rides(&mut self, p: &mut Pose, dir: f32, k: f32) {
        self.cart.at = vec3(self.x, 0.0, 0.0);
        let hums = (0.012 * osc(self.cart.gone, 1.1)) * (self.v * 2.0).min(1.0);
        p.at = vec2(self.x, SEAT + hums);
        p.yaw = PI * 0.5 + cart::turn(dir);
        sit(p, k);
        p.head.y -= 0.30 * dir;
        p.lean.x += 0.05 * k;
        p.roll = self.lean;
        self.cart.lean = self.lean * 0.7;
        self.grip = k;
        p.tuft.x -= dir * (0.35 * self.v).min(0.7);
        p.curious *= 0.3;
    }
    fn rolls(&mut self, by: f32) {
        self.d += by;
        self.cart.gone += by;
    }

    #[optimize(size)]
    fn fetches(&mut self, c: &mut Ctx) {
        const COMES: [f32; 2] = [0.12, 0.92];
        let (t, s) = (self.u, self.side);
        self.cart = Cart::comes(s, part(COMES[0], COMES[1], t));
        c.walk.x += self.hops * self.dt / COMES[1] * if t < COMES[1] { 1.0 } else { 0.0 };
        let p = &mut *c.pose;
        let pulls = hold(t, 0.90, 0.14, 0.18);
        let i = (s > 0.0) as usize;
        p.yaw = 0.4 * s * pulls;
        p.head.y = -0.3 * s * pulls;
        p.wing[i].raise += 0.9 * pulls;
        p.wing[i].swing += lerp(-0.9, 0.8, smooth(0.1, 0.8, t)) * pulls;
        p.at.y += 0.07 * bump(part(0.92, 1.12, t));
        face(p, &mien::SMUG, -0.4 * s, 0.05, smooth(0.0, 0.12, t));
        self.notes(c, &[(0.12, Sound::Slide, 1.1, 0.6), (0.90, Sound::Tick, 0.8, 0.6), (0.96, Sound::Squeak, 1.5, 0.3)]);
        if t > 1.12 {
            self.go(At::Climb, 0.12);
        }
    }

    /// One foot; the same foot, higher; and then the part of it that is the best at that.
    #[optimize(size)]
    fn climbs(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        let up = part(HOP[0], HOP[1], t);
        self.cart = Cart { at: Vec3::Z * LANE * (1.0 - smooth(0.25, 0.80, up)), gone: self.cart.gone, ..Cart::new(s) };
        let tries = [hold(t - 0.05, 0.50, 0.20, 0.07), hold(t - 0.72, 0.66, 0.26, 0.07)];
        let slips = [hold(t - 0.52, 0.18, 0.04, 0.12), hold(t - 1.34, 0.26, 0.04, 0.18)];
        // It touches the edge, and that gives.
        self.cart.at.x = s * 0.07 * (slips[0] + slips[1]);
        self.cart.tip = 0.05 * slips[1];
        let p = &mut *c.pose;
        let i = (s > 0.0) as usize;
        let m = if i == 0 { 1.0 } else { -1.0 };
        let high = tries[0] * 0.34 + tries[1] * 0.50;
        p.foot[i].at += vec3(0.05 * m, high, -1.3 * high);
        p.foot[i].pitch += 0.55 * (tries[0] + tries[1]) + 0.04 * osc(t, 7.0) * tries[1];
        p.roll += m * (0.05 * tries[0] + 0.12 * tries[1]) - m * 0.10 * slips[1];
        p.hips.x -= m * 0.05 * (tries[0] + tries[1]);
        p.squash *= 1.0 + 0.05 * tries[1] - 0.07 * slips[0] - 0.11 * slips[1];
        wings(p, 0.45 * tries[0] + 1.0 * tries[1] + 0.5 * slips[1], 0.1);
        face(p, &mien::KEEN, 0.0, -0.9, hold(t, 0.62, 0.08, 0.05) + hold(t - 0.66, 0.72, 0.08, 0.05));
        p.head.x -= 0.22 * (tries[0] + tries[1]);
        face(p, &mien::SURPRISED.shut(), 0.0, -0.4, slips[1]);
        // They have seen that. It has an idea.
        let sees = hold(t - 1.55, 0.42, 0.07, 0.08);
        face(p, &mien::SPEECHLESS, 0.0, 0.0, sees);
        // Its back is turned to us now; a little to and fro, it takes aim.
        let round = smooth(1.86, 2.10, t);
        let on = cart::turn(s) + PI * 0.5;
        let aims = hold(t - 2.06, 0.42, 0.08, 0.06);
        p.yaw = s * lerp(PI * round, on * s, smooth(0.35, 1.0, up));
        p.hips.x += 0.09 * osc(t - 2.06, 4.6) * aims;
        p.tail.x += 0.7 * osc(t - 2.06, 4.6) * aims;
        p.squash *= 1.0 - 0.15 * hold(t, HOP[0], 0.14, 0.05) * smooth(2.3, 2.4, t) + 0.10 * bump(up);
        p.at.y = if up < 1.0 { SEAT * smooth(0.0, 0.6, up) + 0.62 * bump(up) } else { SEAT };
        sit(p, smooth(0.45, 0.95, up));
        if up > 0.0 {
            wings(p, 1.2 * bump(up), 0.2);
            face(p, &mien::TICKLED.shut(), 0.0, 0.0, 1.0);
        }
        self.notes(c, &[
            (0.52, Sound::Squeak, 1.2, 0.5), (0.58, Sound::Step, 0.9, 0.5), (1.34, Sound::Squeak, 0.9, 0.6), (1.40, Sound::Thud, 1.3, 0.4),
            (2.10, Sound::Rustle, 1.3, 0.3), (2.30, Sound::Rustle, 1.4, 0.3), (HOP[0], Sound::Whoosh, 1.1, 0.4), (HOP[1], Sound::Thud, 0.9, 0.6), (HOP[1] + 0.02, Sound::DuangTail, 1.0, 0.6),
        ]);
        if self.now(HOP[1]) {
            c.soft.bounce(-2.6);
            c.fx.pop(Bit::Puff, vec2(-0.5, 0.05), c.rng);
            c.fx.pop(Bit::Puff, vec2(0.5, 0.05), c.rng);
        }
        if t > HOP[1] + 0.12 {
            (self.d, self.v) = (0.0, 0.0);
            self.go(At::Push(0), 0.22);
        }
    }

    // ---- somebody's hand ----

    fn dir(&self) -> f32 {
        let home = matches!(self.at, At::Push(1) | At::Coast(1) | At::End(_));
        if home { -self.side } else { self.side }
    }
    /// Where it is on this way.
    fn stands(&mut self, way: usize) {
        self.x = self.side * if way == 0 { self.d } else { self.long - self.d };
    }
    /// Is that the ball, or the rod under it, or right behind the duck? All of that pushes.
    fn pushes(&self, at: Vec2) -> bool {
        let (ball, dir) = (seen(self.cart.ball()), self.dir());
        let back = dir * (at.x - self.x);
        matches!(self.at, At::Push(_)) && (at.distance(ball) < NEAR || (-1.45..-0.62).contains(&back) && (0.15..1.7).contains(&at.y))
    }
    #[optimize(size)]
    fn pushed(&mut self, c: &mut Ctx, way: usize) {
        let (t, dir) = (self.u, self.dir());
        let far = self.d / self.long;
        for touch in c.touches {
            match touch {
                Touch::Down(p) if !self.both.wants(*p) => {
                    self.hand = Some((*p, dir * (p.x - self.x)));
                    (self.hands, self.pushed) = (true, true);
                    c.cues.push(crate::synth::Cue::new(Sound::SquishIn, 1.4, 0.5));
                    // A click is a push as well.
                    self.v = (self.v + 1.6).min(2.6);
                    self.bend.v += 3.0;
                }
                Touch::Move(p) => {
                    if let Some(h) = &mut self.hand {
                        h.0 = *p;
                    }
                }
                Touch::Up(_) | Touch::Lost => self.hand = None,
                _ => {}
            }
        }
        self.held = self.hand.is_some();
        // Heavy at first, and then as if nothing was on it.
        let light = smooth(0.0, 0.40, far);
        let mut lags = 0.0;
        if let Some((p, off)) = self.hand {
            lags = (dir * (p.x - self.x) - off).clamp(0.0, 1.2);
            let v = (lags * lerp(1.6, 9.0, light)).min(2.4);
            let v = v.max(self.v * 0.9);
            glide(&mut self.v, v, lerp(0.16, 0.05, light), self.dt);
        } else {
            self.v *= (-2.3 * self.dt).exp();
        }
        self.bend.step(0.16 * lags * (1.0 - light), 3.0, 0.25, self.dt);
        // Nobody comes.
        let tired = self.both.tired();
        match self.wait.step(self.dt, self.hand.is_some()) {
            Some(Nudge::Shows) => self.shown = 0.0,
            Some(Nudge::Says) => self.both.say(c, "nudge"),
            _ => {}
        }
        let alone = !self.held && (self.wait.alone() || tired && t > 1.0);
        self.shown += self.dt;
        let shows = hold(self.shown, 0.9, 0.08, 0.2);
        if self.shown - self.dt < 0.05 && self.shown >= 0.05 {
            c.sound(Sound::Tick, 1.4, 0.4);
            self.v = self.v.max(0.25);
        }
        let invites = !self.pushed as u8 as f32 * smooth(0.3, 0.8, t);
        self.cart.ball = 1.0 + 0.30 * bump((self.shown * 2.2).fract()) * shows + 0.07 * osc(t, 1.1) * invites;
        // It shoves the ground with both feet, one after the other.
        self.kick = if alone { self.kick + 2.2 * self.dt } else { self.kick.ceil() };
        let kicks = self.kick.fract();
        if alone && kicks - 2.2 * self.dt < 0.0 {
            self.v += 0.62;
            c.sound(Sound::Step, 1.1, 0.4);
        }
        // (Before that it stays near home: a push has to be left for later.)
        self.rolls(self.v * self.dt);
        self.stands(way);
        let p = &mut *c.pose;
        self.rides(p, dir, 1.0);
        let row = self.kick as usize % 2;
        if alone {
            p.foot[row].at += vec3(0.0, -0.10, -0.25) * bump(kicks);
            p.foot[row].pitch -= 0.5 * bump(kicks);
            p.lean.x += 0.10 * osc(t, 2.2);
        }
        let you = -dir * hold((t - 0.4) % 4.2, 1.2, 0.2, 0.2) * (1.0 - far.min(1.0));
        if way == 0 {
            // It squeezes the bar, and looks round for them now and then.
            face(p, if self.v > 0.35 { &mien::STARTLED } else { &mien::CURIOUS }, if you != 0.0 { you } else { 0.6 * dir }, 0.1, 0.85);
            if self.v > 0.35 {
                face(p, &mien::HAPPY, 0.7 * dir, 0.1, smooth(0.08, 0.35, far));
            }
            p.head.y += 0.85 * you;
        } else {
            face(p, &mien::KEEN, if you != 0.0 { you } else { 0.7 * dir }, 0.1, 0.9);
            p.head.y += 0.85 * you;
        }
        p.crane.y += 0.03 * osc(t, 1.7);
        p.squash *= 1.0 + 0.02 * osc(t, 1.7) - 0.05 * self.v.min(1.0) * bump((self.cart.gone * 1.8).fract());
        if way == 0 {
            self.tells(c, "ready", 0.10, 0.8);
        }
        // Off it goes. It has slipped out of their hand; or they have let go.
        let slips = far > if self.held { 0.42 } else { 0.26 };
        if slips {
            if self.held {
                c.sound(Sound::Pop, 1.3, 0.9);
                self.bend.v -= 6.0;
                let at = seen(self.cart.ball());
                c.fx.pop(Bit::Star, at, c.rng);
                c.fx.pop(Bit::Star, at, c.rng);
            }
            self.far = far;
            self.hand = None;
            self.wait = Wait::new(true);
            self.go(At::Coast(way), 0.2);
            self.v = self.v.max(0.7);
        }
    }
    /// It rolls on, so that it has come `to` there after `till` seconds.
    fn coasts(&mut self, to: f32, till: f32) {
        let v = (to * self.long - self.d).max(0.0) / (till - self.u).max(0.05);
        glide(&mut self.v, v, 0.14, self.dt);
        let left = (to * self.long - self.d).max(0.0);
        self.rolls((self.v * self.dt).min(left));
        self.bend.step(0.0, 3.0, 0.12, self.dt);
        self.cart.ball = lerp(self.cart.ball, 1.0, 0.1);
    }

    // ---- nobody holds it ----

    #[optimize(size)]
    fn out(&mut self, c: &mut Ctx) {
        let (t, dir) = (self.u, self.side);
        self.coasts(0.84, FALLS);
        self.stands(0);
        // It looks round: there is nobody. Its smile stays where it is, for a while. And then it knows.
        let round = smooth(LOOKS, LOOKS + 0.28, t);
        let knows = smooth(LOOKS + 0.88, LOOKS + 0.94, t);
        self.lean = knows * (0.10 + 0.13 * smooth(LOOKS + 0.9, FALLS, t)) * osc(t - LOOKS - 0.88, 2.3);
        let p = &mut *c.pose;
        self.rides(p, dir, 1.0);
        face(p, &mien::SMUG, 0.8 * dir, 0.1, 1.0);
        p.head.x += 0.14 * (1.0 - round);
        p.head.y -= 1.05 * dir * round;
        p.tail.x += 0.5 * osc(t, 2.4) * (1.0 - round);
        let stiff = Mien { beak: 0.35, ..mien::HAPPY };
        face(p, &stiff, -1.0 * dir, 0.0, round);
        face(p, &mien::STARTLED, -1.0 * dir, 0.0, knows);
        p.tuft = p.tuft.lerp(Vec2::ZERO, knows);
        p.squash *= 1.0 + 0.10 * hold(t - LOOKS - 0.88, 0.22, 0.04, 0.12);
        p.head.y += 0.9 * dir * smooth(LOOKS + 1.05, LOOKS + 1.2, t);
        if knows > 0.0 {
            c.soft.kick(Node::Tuft, vec3(0.0, 0.4 * osc(t, 9.0), 0.0));
        }
        if self.hands {
            self.tells(c, "steady", 0.12, 1.2);
        }
        self.notes(c, &[(LOOKS + 0.88, Sound::Surprise, 1.0, 0.9), (LOOKS + 1.00, Sound::Squeak, 1.0, 0.4), (LOOKS + 1.24, Sound::Squeak, 0.8, 0.5)]);
        if self.now(LOOKS + 0.88) {
            c.bubble.hush();
            c.soft.bounce(2.0);
        }
        if t > FALLS {
            self.go(At::Fall, 0.0);
        }
    }
    /// Off it, over the bar, and down. Whoever has pushed it further sees it turn over on the way.
    #[optimize(size)]
    fn falls(&mut self, c: &mut Ctx) {
        let (t, dir) = (self.u, self.side);
        let turns = self.far > 0.36;
        let k = part(0.0, DOWN, t);
        let from = self.side * self.d;
        let down = smooth(DOWN - 0.02, DOWN + 0.02, t);
        // The cart stops at once, and rolls back a little. And then it comes after it.
        let (far, near) = (self.long - 1.72, self.long - 1.48);
        let was = self.cart.at.x;
        let back = lerp(self.d, far, smooth(0.0, 0.62, t));
        self.cart.at.x = dir * lerp(back, near, smooth(BUMPS - 0.30, BUMPS, t).powi(2)) - dir * 0.05 * smooth(0.0, 0.3, t - BUMPS);
        self.cart.gone += dir * (self.cart.at.x - was);
        self.cart.tip = -0.30 * hold(t, 0.30, 0.05, 0.22);
        self.cart.lean = lerp(self.lean, 0.0, k);
        self.bend.step(0.0, 3.0, 0.10, self.dt);
        let shove = smooth(0.0, 0.10, t - BUMPS);
        self.x = lerp(from, dir * (self.long - 0.08), k) + dir * 0.08 * shove;
        let p = &mut *c.pose;
        p.at = vec2(self.x, SEAT * (1.0 - k) + 0.80 * 4.0 * k * (1.0 - k));
        p.yaw = lerp(PI * 0.5 + cart::turn(dir), 0.55 * dir, smooth(0.5, 1.0, k));
        sit(p, if turns { 1.0 - 0.5 * bump(k) } else { 1.0 });
        if turns && k < 1.0 {
            (p.pitch, p.pivot) = (TAU * smooth(0.0, 0.96, k), 0.85);
        }
        wings(p, 1.35 * (1.0 - down) + 0.35 * down, 0.3);
        p.squash *= 1.0 - 0.20 * hold(t - DOWN, 0.26, 0.03, 0.20);
        face(p, &mien::STARTLED, 0.6 * dir, 0.2, 1.0);
        if turns {
            mien::dizzy(t).on(p, hold(t - DOWN, BUMPS - DOWN, 0.05, 0.03));
        } else {
            face(p, &mien::SURPRISED.shut(), 0.0, 0.0, hold(t - DOWN, 0.25, 0.03, 0.06));
        }
        // Its bottom is hit from behind. It says nothing; it does not even look.
        let hit = hold(t - BUMPS, 0.24, 0.03, 0.18);
        p.lean.x += 0.20 * hit;
        p.at.y += 0.07 * hit;
        face(p, &mien::SURPRISED, 0.0, 0.2, hold(t - BUMPS, 0.22, 0.03, 0.05));
        face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(BUMPS + 0.20, BUMPS + 0.30, t));
        let talks = smooth(SAYS - 0.05, SAYS + 0.10, t);
        face(p, &mien::HUFFY, -0.7 * dir, 0.1, talks);
        p.head.y -= 0.25 * dir * talks;
        p.curious = 0.0;
        p.life = 1.0 - hold(t - BUMPS - 0.2, 0.75, 0.05, 0.05);
        self.notes(c, &[
            (0.02, Sound::Whoosh, 1.0, 0.7), (DOWN, Sound::Thud, 0.8, 1.0), (DOWN + 0.02, Sound::DuangBelly, 0.9, 0.9),
            (BUMPS, Sound::Bonk, 1.1, 0.7), (BUMPS + 0.02, Sound::DuangTail, 1.3, 0.6), (BUMPS + 0.10, Sound::Ga, 1.3, 0.4),
        ]);
        if self.now(DOWN) {
            c.soft.bounce(-4.0);
            for (x, _) in [(-0.6, 0), (0.6, 0), (-0.3, 0), (0.3, 0)] {
                c.fx.pop(Bit::Puff, vec2(self.x + x, 0.08), c.rng);
            }
            c.fx.pop(Bit::Feather, vec2(self.x, 1.3), c.rng);
            self.both.earn(c, if self.hands { 10.0 } else { 6.0 });
        }
        if self.now(BUMPS) {
            c.soft.kick(Node::Butt, vec3(2.4 * dir, 0.8, 0.0));
        }
        if self.hands {
            self.tells(c, "again", SAYS, SAYS + 0.8);
        }
        let on = if self.hands { RISES } else { SAYS + 0.5 };
        if t > on {
            self.pose = *c.pose;
            self.go(At::Again, 0.15);
        }
    }
    /// It hops up, and the cart is under it, the other way round.
    #[optimize(size)]
    fn mounts(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const UP: [f32; 2] = [0.20, 0.72];
        let k = part(UP[0], UP[1], t);
        let e = smooth(0.10, 0.80, k);
        let near = self.long - 1.53;
        self.x = s * self.long;
        self.cart = Cart { at: vec3(s * lerp(near, self.long, e), 0.0, -0.75 * bump(e)), turn: lerp(cart::turn(s), cart::turn(-s), e), gone: self.cart.gone, ..Cart::new(s) };
        let p = &mut *c.pose;
        p.at = vec2(self.x, SEAT * smooth(0.0, 0.7, k) + 0.85 * bump(k));
        p.yaw = lerp(0.55 * s, PI * 0.5 + cart::turn(-s), smooth(0.0, 0.9, k));
        sit(p, 1.0 - 0.6 * bump(k));
        p.squash *= 1.0 - 0.16 * hold(t, UP[0], 0.12, 0.04) + 0.10 * bump(k);
        wings(p, 0.35 + 0.9 * bump(k), 0.3);
        face(p, &mien::KEEN, -0.5 * s, 0.0, smooth(0.0, 0.12, t));
        self.notes(c, &[(UP[0], Sound::Whoosh, 1.2, 0.4), (0.40, Sound::Slide, 1.3, 0.4), (UP[1], Sound::Thud, 1.0, 0.6), (UP[1] + 0.02, Sound::DuangTail, 1.1, 0.4)]);
        if self.now(UP[1]) {
            c.soft.bounce(-2.4);
        }
        if t > UP[1] + 0.05 {
            (self.d, self.v, self.pushed, self.lean) = (0.0, 0.0, false, 0.0);
            self.go(At::Push(1), 0.18);
        }
    }
    /// It looks round, and there is nobody; it wobbles, and does not fall. And then nobody holds anything any more.
    #[optimize(size)]
    fn back(&mut self, c: &mut Ctx) {
        let (t, dir) = (self.u, -self.side);
        self.coasts(1.0, HOMES);
        self.stands(1);
        const SEES: f32 = 0.45;
        let round = hold(t - SEES, 0.95, 0.24, 0.20);
        let knows = hold(t - SEES - 0.60, 0.85, 0.05, 0.35);
        self.lean = 0.17 * osc(t - SEES - 0.60, 2.1) * knows;
        let p = &mut *c.pose;
        self.rides(p, dir, 1.0);
        face(p, &mien::KEEN, 0.8 * dir, 0.1, 1.0);
        p.head.y -= 1.05 * dir * round;
        face(p, &Mien { beak: 0.35, ..mien::HAPPY }, -dir, 0.0, round);
        face(p, &mien::STARTLED, -0.6 * dir, 0.0, knows);
        // Has it? It has. It always could.
        let can = smooth(SEES + 1.40, SEES + 1.60, t);
        face(p, &mien::CURIOUS, 0.0, 0.0, hold(t - SEES - 1.30, 0.40, 0.08, 0.1));
        let glad = smooth(SEES + 1.72, SEES + 1.86, t);
        face(p, if (t * 1.6).fract() < 0.75 { &mien::LAUGH } else { &mien::HAPPY }, 0.6 * dir, 0.2, glad);
        p.head.x += 0.16 * glad;
        p.head.y += 0.15 * dir * can;
        self.grip = 1.0 - glad;
        if glad > 0.0 {
            let up = 1.25 + 0.22 * osc(t, 3.2);
            for w in &mut p.wing {
                (w.raise, w.swing) = (up * glad, 0.1);
            }
        }
        p.at.y += 0.03 * osc(t, 3.2).abs() * glad;
        self.tells(c, "can", SEES + 1.35, SEES + 2.4);
        self.notes(c, &[(SEES + 0.60, Sound::Surprise, 1.2, 0.6), (SEES + 0.80, Sound::Squeak, 1.0, 0.4), (SEES + 1.05, Sound::Squeak, 1.2, 0.3), (SEES + 1.75, Sound::Proud, 1.0, 0.9)]);
        if self.now(SEES + 1.95) || self.now(SEES + 2.4) || self.now(SEES + 2.8) {
            c.fx.pop(Bit::Note, vec2(self.x - 0.4 * dir, 2.1), c.rng);
        }
        if t > HOMES {
            self.x = 0.0;
            self.both.earn(c, if self.hands { 18.0 } else { 12.0 });
            self.both.done(c, 1);
            let how = self.both.ending(c);
            self.go(At::End(how), 0.15);
        }
    }

    // ---- home ----

    /// Behind it, smaller and smaller, the cart goes.
    fn leaves(&mut self, k: f32) {
        self.cart.at = vec3(0.0, 0.0, -1.7 * smooth(0.0, 0.8, k));
        self.cart.size = 1.0 - smooth(0.35, 1.0, k);
        self.cart.gone -= self.dt * 2.0 * bump(k);
    }
    /// A plaster, at that moment. Nothing hurts.
    #[optimize(size)]
    fn sticks(&mut self, c: &mut Ctx, at: f32) {
        let t = self.u - at;
        let puts = hold(t, 0.62, 0.22, 0.20);
        if puts > 0.0 {
            // The wing on the left of the picture, on that cheek.
            let to = Rig::place(c.pose, after::CHEEK) + vec3(-0.06, -0.02, 0.16);
            self.reach[1] = Reach { to, along: vec3(0.6, 0.6, 0.1), out: vec3(-0.3, 0.2, 1.0), round: 0.3, grip: puts };
            let p = &mut *c.pose;
            p.head.z -= 0.10 * puts;
            face(p, &mien::PINCHED.flip(), -0.6, -0.3, hold(t - 0.18, 0.40, 0.06, 0.10));
        }
        if self.now(at + 0.34) {
            c.sound(Sound::SquishIn, 1.5, 0.7);
            c.soft.kick(Node::CheekR, vec3(1.0, 0.3, -0.8));
            self.both.mark(c);
            self.both.earn(c, if self.hands { 25.0 } else { 16.0 });
        }
        face(c.pose, &mien::SMUG, 0.0, 0.1, smooth(0.62, 0.78, t));
    }
    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, how: &'static str) {
        let (t, dir) = (self.u, -self.side);
        self.v *= (-9.0 * self.dt).exp();
        self.bend.step(0.0, 3.0, 0.12, self.dt);
        self.lean = 0.0;
        let on = PI * 0.5 + cart::turn(dir);
        // It gets off: `k` 0 to 1.
        let off = |p: &mut Pose, k: f32| {
            p.at.y = SEAT * (1.0 - smooth(0.1, 0.9, k)) + 0.55 * bump(k);
            p.yaw = on * (1.0 - smooth(0.0, 0.8, k));
            sit(p, 1.0 - smooth(0.0, 0.5, k));
            wings(p, 1.1 * bump(k), 0.2);
        };
        match how {
            "sits" => {
                const OFF: [f32; 2] = [0.34, 0.76];
                const DUANG: f32 = 1.85;
                const SITS: f32 = 2.45;
                const STICKS: f32 = 3.45;
                let k = part(OFF[0], OFF[1], t);
                if k <= 0.0 {
                    self.rides(c.pose, dir, 1.0);
                    self.cart.tip = -0.10 * hold(t, 0.30, 0.05, 0.15);
                    face(c.pose, &mien::SMUG, 0.4 * dir, 0.1, 1.0);
                } else {
                    self.leaves(part(0.45, 1.05, t));
                    self.grip = 0.0;
                    let p = &mut *c.pose;
                    off(p, k);
                    p.curious = 0.0;
                    // Both wings up, chin up: that is how it is done.
                    let stands = hold(t - OFF[1], DUANG - OFF[1], 0.06, 0.1);
                    for w in &mut p.wing {
                        w.raise += 1.25 * stands;
                    }
                    p.head.x += 0.16 * stands;
                    face(p, &mien::SMUG, 0.0, 0.2, 1.0);
                    // Its belly has not stopped yet.
                    let wobbles = hold(t - DUANG, SITS - DUANG, 0.05, 0.05);
                    face(p, &mien::SURPRISED.shut(), 0.0, -0.9, wobbles);
                    p.head.x -= 0.14 * wobbles;
                    p.squash *= 1.0 + 0.06 * osc(t - DUANG, 4.2) * wobbles;
                    p.lean.x -= 0.16 * smooth(DUANG + 0.25, SITS, t) * wobbles;
                    let down = smooth(SITS - 0.12, SITS, t);
                    sit(p, down);
                    p.squash *= 1.0 - 0.14 * hold(t - SITS, 0.30, 0.03, 0.22);
                    wings(p, p.wing[0].raise + 0.25 * down, 0.2 + 0.2 * down);
                    face(p, &mien::SPEECHLESS, 0.0, 0.0, down);
                    self.sticks(c, STICKS);
                }
                self.notes(c, &[
                    (0.04, Sound::Squeak, 0.8, 0.6), (OFF[0], Sound::Whoosh, 1.2, 0.4), (OFF[1], Sound::Thud, 1.2, 0.6), (OFF[1] + 0.05, Sound::Ding, 1.0, 0.5),
                    (DUANG, Sound::DuangBelly, 0.9, 1.0), (DUANG + 0.24, Sound::DuangBelly, 1.1, 0.6), (SITS, Sound::Thud, 0.8, 0.9), (SITS + 0.02, Sound::DuangTail, 0.8, 0.8),
                ]);
                if self.now(OFF[1] + 0.10) {
                    self.both.say(c, "stands");
                    self.hangs(c);
                }
                if self.now(DUANG) {
                    c.bubble.hush_read();
                    c.soft.kick(Node::Belly, vec3(0.0, -2.6, 2.4));
                }
                if self.now(SITS) {
                    c.soft.bounce(-3.4);
                    c.fx.pop(Bit::Puff, vec2(-0.6, 0.08), c.rng);
                    c.fx.pop(Bit::Puff, vec2(0.6, 0.08), c.rng);
                }
                if self.hands {
                    self.tells(c, "plaster", STICKS + 0.75, STICKS + 1.2);
                }
                self.over = t > STICKS + if self.hands { 2.7 } else { 1.7 };
            }
            "rolls" => {
                const OFF: [f32; 2] = [0.26, 0.86];
                const STICKS: f32 = 3.70;
                let k = part(OFF[0], OFF[1], t);
                if k <= 0.0 {
                    self.rides(c.pose, dir, 1.0);
                    self.cart.tip = -0.34 * smooth(0.02, 0.24, t);
                    c.pose.lean.x += 0.30 * smooth(0.02, 0.24, t);
                    face(c.pose, &mien::STARTLED, 0.8 * dir, 0.0, 1.0);
                } else {
                    self.cart.tip = -0.34 * (1.0 - smooth(0.0, 0.4, k));
                    self.leaves(part(0.45, 1.05, t));
                    self.grip = 0.0;
                    let p = &mut *c.pose;
                    // Over the bar, and once more on the ground.
                    let again = part(OFF[1], OFF[1] + 0.50, t);
                    p.at.y = SEAT * (1.0 - k) + 0.78 * bump(k) + 0.22 * bump(again);
                    p.yaw = on * (1.0 - smooth(0.2, 1.0, k));
                    (p.pitch, p.pivot) = (TAU * if k < 1.0 { smooth(0.0, 1.0, k) } else { smooth(0.0, 1.0, again) }, 0.80);
                    if again >= 1.0 {
                        p.pitch = 0.0;
                    }
                    sit(p, 1.0 - 0.5 * bump(k) - 0.4 * bump(again));
                    wings(p, 0.5 + 0.6 * bump(k), 0.3);
                    let there = t - OFF[1] - 0.50;
                    p.squash *= 1.0 - 0.10 * bump(k) - 0.18 * hold(there, 0.28, 0.03, 0.22);
                    // (What the brake has done to it does not end all at once.)
                    let still = 1.0 - smooth(0.0, 0.3, k);
                    p.lean.x += 0.35 * still;
                    p.head.y -= 0.30 * dir * still;
                    face(p, &mien::STARTLED, 0.8 * dir, 0.0, 1.0);
                    face(p, &mien::TICKLED.shut(), 0.0, 0.0, 1.0 - still);
                    mien::dizzy(t).on(p, smooth(0.0, 0.08, there));
                    let z = hold(there, 1.1, 0.1, 0.3);
                    p.lean.z += 0.10 * osc(t, 0.9) * z;
                    p.head.z += 0.16 * osc(t - 0.1, 0.9) * z;
                    face(p, &mien::SMUG, 0.0, 0.1, smooth(1.15, 1.3, there));
                    p.curious = 0.0;
                    self.sticks(c, STICKS);
                }
                self.notes(c, &[
                    (0.02, Sound::Squeak, 0.6, 0.8), (OFF[0], Sound::Whoosh, 0.9, 0.7), (OFF[1], Sound::Thud, 1.1, 0.7), (OFF[1] + 0.02, Sound::DuangHead, 1.0, 0.6),
                    (OFF[1] + 0.50, Sound::Thud, 0.8, 1.0), (OFF[1] + 0.52, Sound::DuangBelly, 0.8, 0.9),
                ]);
                if self.now(OFF[1]) || self.now(OFF[1] + 0.50) {
                    c.soft.bounce(-3.0);
                    c.fx.pop(Bit::Puff, vec2(-0.6, 0.08), c.rng);
                    c.fx.pop(Bit::Puff, vec2(0.6, 0.08), c.rng);
                }
                if self.now(OFF[1] + 0.55) {
                    c.fx.pop(Bit::Star, vec2(-0.3, 2.0), c.rng);
                    c.fx.pop(Bit::Star, vec2(0.3, 2.0), c.rng);
                }
                if self.now(OFF[1] + 1.62) {
                    self.both.say(c, "rolls");
                }
                self.over = t > STICKS + 1.6;
            }
            "brakes" => {
                const OFF: [f32; 2] = [2.95, 3.37];
                const STICKS: f32 = 3.62;
                let k = part(OFF[0], OFF[1], t);
                if k <= 0.0 {
                    self.rides(c.pose, dir, 1.0);
                    self.cart.tip = -0.16 * hold(t, 0.45, 0.06, 0.08);
                    let p = &mut *c.pose;
                    p.lean.x += 0.22 * hold(t, 0.45, 0.06, 0.12);
                    // Now it comes. ... Now. ... It does not come.
                    let waits = hold(t, 1.05, 0.05, 0.05);
                    face(p, &mien::TICKLED.shut(), 0.0, 0.0, waits);
                    p.squash *= 1.0 - 0.08 * waits;
                    face(p, &mien::PINCHED.shut(), 0.0, 0.0, hold(t - 1.0, 0.45, 0.05, 0.05));
                    let proud = smooth(1.45, 1.60, t);
                    face(p, &mien::SMUG, 0.0, 0.1, proud);
                    p.head.y -= 0.35 * dir * proud;
                    p.head.x += 0.12 * proud;
                    
                } else {
                    self.leaves(part(3.02, 3.60, t));
                    self.grip = 0.0;
                    let p = &mut *c.pose;
                    off(p, k);
                    p.curious = 0.0;
                    face(p, &mien::SMUG, 0.0, 0.1, 1.0);
                    p.squash *= 1.0 - 0.08 * hold(t - OFF[1], 0.24, 0.03, 0.18);
                    self.sticks(c, STICKS);
                }
                self.notes(c, &[(0.02, Sound::Squeak, 0.6, 0.9), (0.20, Sound::Squeak, 0.5, 0.7), (0.45, Sound::Tick, 0.8, 0.5), (1.55, Sound::Ga, 1.0, 0.5), (OFF[0], Sound::Whoosh, 1.2, 0.4), (OFF[1], Sound::Thud, 1.2, 0.5)]);
                if self.now(0.10) || self.now(0.24) {
                    c.fx.pop(Bit::Puff, vec2(0.45 * dir, 0.06), c.rng);
                }
                if self.now(1.55) {
                    self.both.say(c, "brakes");
                }
                if self.now(OFF[0]) {
                    c.bubble.hush_read();
                }
                if self.hands {
                    self.tells(c, "plaster", STICKS + 0.70, STICKS + 1.2);
                }
                self.over = t > STICKS + if self.hands { 2.6 } else { 1.6 };
            }
            // It is somebody else's turn to be taken along: once more out, and home.
            _ => {
                const SITS: f32 = 1.10;
                const GOES: [f32; 2] = [2.0, 5.6];
                const OFF: [f32; 2] = [5.9, 6.32];
                let far = 0.62 * self.long;
                let k = part(OFF[0], OFF[1], t);
                let w = part(GOES[0], GOES[1], t);
                // (There and back, and it turns in the middle.)
                let way = smooth(0.0, 0.46, w) * (1.0 - smooth(0.54, 1.0, w));
                let x = self.side * far * way;
                let turned = smooth(GOES[0] - 0.45, GOES[0] - 0.05, t) * (1.0 - smooth(0.44, 0.56, w));
                let v = (x - self.x).abs();
                self.x = x;
                self.cart.gone += v;
                self.v = v / self.dt.max(1e-3);
                if k <= 0.0 {
                    let turn = lerp(cart::turn(dir), cart::turn(-dir), turned);
                    self.rides(c.pose, dir, 1.0);
                    self.cart.turn = turn;
                    let p = &mut *c.pose;
                    let to = if turned > 0.5 { -dir } else { dir };
                    p.yaw = PI * 0.5 + turn;
                    p.head.y = -0.30 * to;
                    let looks = hold(t, 1.75, 0.2, 0.3);
                    p.head.y -= 0.7 * dir * looks;
                    face(p, &mien::SMUG, lerp(0.6 * to, -0.7 * dir, looks), 0.05, 1.0);
                    face(p, &mien::HAPPY, 0.6 * to, 0.1, hold(w, 0.95, 0.06, 0.05));
                } else {
                    self.leaves(part(6.0, 6.6, t));
                    self.grip = 0.0;
                    let p = &mut *c.pose;
                    off(p, k);
                    face(p, &mien::SMUG, 0.0, 0.1, 1.0);
                    self.sticks(c, 6.6);
                }
                // From where they were it comes to the seat behind it, in a bow.
                let seat = self.cart.place().transform_point3(vec3(-0.66, 1.02, 0.0)) + Vec3::Z * 0.30;
                let come = part(0.45, SITS, t);
                let from = vec3(-1.0 * dir, 0.25, 0.8);
                let at = from.lerp(seat, smooth(0.0, 1.0, come)) + Vec3::Y * (0.7 * bump(come) + 0.05 * osc(self.cart.gone, 1.3).abs() + 0.10 * bump(part(0.0, 0.2, t - SITS)));
                let left = smooth(OFF[0], OFF[0] + 0.3, t);
                self.guest = (come > 0.0 && left < 1.0).then_some((at + Vec3::Y * 0.5 * left, -0.25 * bump(come) + 0.10 * osc(self.cart.gone, 0.8), 0.72 * smooth(0.0, 0.2, come) * (1.0 - left)));
                self.notes(c, &[(0.45, Sound::Whoosh, 1.3, 0.4), (SITS, Sound::Plop, 1.3, 0.6), (GOES[0], Sound::Proud, 1.1, 0.8), (3.8, Sound::Squeak, 1.1, 0.4), (4.4, Sound::Chuckle, 1.0, 0.5), (GOES[1], Sound::Squeak, 0.7, 0.5), (OFF[0], Sound::Whoosh, 1.2, 0.4), (OFF[1], Sound::Thud, 1.2, 0.5)]);
                if self.now(0.30) {
                    self.both.say(c, "lift");
                }
                if self.now(2.6) || self.now(4.7) {
                    c.fx.pop(Bit::Heart, vec2(self.x, 2.3), c.rng);
                }
                self.over = t > 8.1;
            }
        }
        if self.over {
            self.both.earn(c, if self.hands { 25.0 } else { 16.0 });
        }
    }
}

impl Act for Bike {
    fn name(&self) -> &'static str {
        "bike"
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
        matches!(self.at, At::Push(_) | At::Coast(_))
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let cross = vec2((self.x + 1.30).min(c.free(1.0) - 0.25), 2.35);
        let stop = self.both.step(c, cross, 3.2);
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.pose = c.plain;
            self.begin(c);
        }
        if self.at != At::Fetch {
            self.both.stays(c, self.reaches());
        }
        self.reach = Default::default();
        self.grip = 0.0;
        match self.at {
            At::Fetch => self.fetches(c),
            At::Climb => self.climbs(c),
            At::Push(way) => self.pushed(c, way),
            At::Coast(0) => self.out(c),
            At::Coast(_) => self.back(c),
            At::Fall => self.falls(c),
            At::Again => self.mounts(c),
            At::End(how) => self.ends(c, how),
        }
        self.cart.bend = self.bend.x;
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                // (Where it is on its way it is at once.)
                let at = c.pose.at;
                *c.pose = pose.mix(c.pose, k);
                c.pose.at.x = at.x;
            } else {
                self.old = None;
            }
        }
        self.pose = *c.pose;
        self.both.wear(c.pose);
        if self.grip > 0.01 {
            for i in 0..2 {
                let side = [1.0, -1.0][i];
                let own = self.cart.place();
                self.reach[i] = Reach {
                    to: self.cart.grip(i),
                    along: own.transform_vector3(vec3(1.0, 0.1, 0.25 * side)),
                    out: own.transform_vector3(vec3(0.0, 0.7, -0.7 * side)),
                    round: 0.15,
                    grip: self.grip,
                };
            }
        }
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let left = 1.0 - smooth(0.02, 0.24, self.gone);
        self.cart.size = self.cart.size.min(left);
        if let Some(g) = &mut self.guest {
            g.2 = g.2.min(left);
        }
        self.both.packs(dt) | (self.gone < 0.26)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at) || self.pushes(at)
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        let (fore, home) = (self.long + 1.60, 1.75);
        let [right, left] = if self.side > 0.0 { [fore, home] } else { [home, fore] };
        Room { left, right, up: 3.35, down: 0.65 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        0.25 + 1.80 * p.squash.clamp(0.7, 1.1) + p.at.y
    }
    fn voice(&self) -> f32 {
        self.x
    }
    fn grounded(&self) -> f32 {
        1.0 - smooth(0.05, SEAT, self.pose.at.y)
    }
    fn pace(&self) -> f32 {
        if matches!(self.at, At::Push(_)) && self.v < 0.02 && self.hand.is_none() { crate::pace::USUAL } else { 60.0 }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, self.cart.at, 0.62 * self.cart.size, 0.75 * self.cart.size);
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.wood.draw(&self.cart, rig, cam);
        if let Some((at, lean, size)) = self.guest.filter(|g| g.2 > 0.02) {
            // (Nothing is before that: it is the guest.)
            let mut before = *cam;
            before.near += 1.0;
            cart::pointer(rig, at, lean, size, &before);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
