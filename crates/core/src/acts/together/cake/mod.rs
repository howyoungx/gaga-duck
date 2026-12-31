//! Rice cakes. It jumps up and comes down on the dough with its behind; while it is in the air somebody has to turn that over. It never
//! comes down on a hand: then it flaps about up there, and has not been waiting for anybody. After five times it loses count, and then it
//! sticks to it, and that is not true either.
//!
//! How it gets out of it, and what is left on its forehead, is in aside.rs; tub, dough and cakes are in things.rs.
use super::nudge::{Nudge, Wait};
use super::{hangs, makes_room, Both, Deed, NONE};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::Stage;
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes};
use crate::props::{desk, tub};
use crate::rig::{Cam, Part, Region, Rig, TILT};
use crate::synth::Sound;
use crate::util::{self, bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::{Cell, RefCell};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use things::{Dough, Set, BED, CAKE, MORTAR};

mod aside;
mod half;
mod things;

pub const DEED: Deed = Deed {
    name: "cake",
    menu: "打年糕",
    far: |p| if p.times > 0 { format!("（翻 {} 次）", p.far) } else { "（它说全靠屁股）".into() },
    feels: ["屁股很忙", "在打年糕，不是在坐"],
    says: &[
        ("cake.ready", &["我打，你翻。手快点。", "我跳起来，你就翻面。", "这个得用屁股。你翻面。", "我出屁股，你出手。"]),
        ("cake.nudge", &["翻个面。", "点一下面团。", "该你翻了。", "手呢？"]),
        ("cake.hover", &["我想扑腾，没在等手。", "上面凉快，多待会儿。", "你先忙，我不急。", "风大，下不去。"]),
        ("cake.aside", &["我本来就要落这儿。", "没躲你。换个地方站。", "手比面软，不好打。", "这叫散步。"]),
        ("cake.count", &["三！八！二！十！", "第九下。也可能第四。", "一百。剩下的省了。", "数到七，又回到二。"]),
        ("cake.stuck", &["粘上了？哪儿？没有。", "没粘。是我抱着它。", "是它舍不得我。", "我就想再坐会儿。"]),
        ("cake.tug", &["往上拽。随便拽。", "你闲着就拉我一下。", "拉我。锻炼你的手。", "可以拉了。我准了。"]),
        ("cake.sunk", &["我没掉进去。它长高了。", "里面挺暖的。", "别看，我在检查。", "……它先动的手。"]),
        ("cake.dot", &["红点是它弹给我的。", "我头上没东西。没有。", "盖了章，我也是年糕。", "它先弹我的。"]),
        ("cake.flat", &["顺手了。没停住。", "三块变一块，省地方。", "这叫饼。新做法。", "它自己趴下的。"]),
        ("cake.twin", &["它长得像我，下不去。", "打它？它刚认识我。", "这块跟我是一家。", "你看它，也不想动。"]),
        ("cake.rest", &["面要醒，我替它睡。", "嘘。面在睡。", "等它醒。我不急。", "它醒了叫我。"]),
        ("cake.foot", &["打好了。一个脚印的。", "一下就够。收工。", "脚印也是花纹。", "踩过了，算打过了。"]),
        ("cake.no", &["不打。……坐一下不算。", "屁股今天放假。", "让它自己打自己。", "年糕放着会自己好。"]),
        ("cake.half", &["新鞋。软的。", "脚自己先到的。", "合脚。就是有点粘。", "这叫增高鞋。"]),
        ("cake.next", &["昨天那块还粘着我。", "屁股说它想年糕了。", "面团问你手酸不酸。", "昨天我数到一百了。"]),
    ],
    ends: &["dot", "flat"],
    low: 0.35,
    balks: &[("cake.twin", || aside::balk(aside::Way::Twin)), ("cake.rest", || aside::balk(aside::Way::Rest)), ("cake.foot", || aside::balk(aside::Way::Foot))],
    mark: Some((20.0 * 60.0, || Box::<aside::Red>::default())),
    new: |with| Box::new(Pound::new(with)),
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

const CROSS: Vec2 = Vec2::new(1.35, 2.05);
/// So much of the screen it wants on both sides; the chicks stand there.
const REACHES: f32 = 1.75;
const ROOM: Room = Room { left: 2.0, right: 2.0, up: 3.6, down: 0.80 };
/// So steeply we look down on it: to see what is in the tub.
const LOOKS: f32 = 0.24;
const AHEAD: f32 = 0.15;
/// The tub stands so far before it until it jumps in.
const LANE: f32 = 1.35;
/// One round: it sits, gathers itself, and is in the air from here on, for so long.
const OFF: f32 = 0.80;
const AIR: f32 = 0.70;
/// So high above the ground it sits on the dough; nothing of it is drawn that is lower than that: it is in there.
const SIT: f32 = 0.24;
const CUT: f32 = 0.42;
/// To its eyes in it.
const DEEP: f32 = -0.55;
const DROWNS: f32 = 0.62;
/// So high the top of its head gets in a jump, with its curl.
const CROWN: f32 = 3.0;
/// It waits in the air until a hand has gone, but not for ever.
const HOVERS: f32 = 2.5;
/// The dough is over again after so many seconds.
const TURNS: f32 = 0.42;
/// So often it is turned until it begins to count, and so often it comes down after that.
const ENOUGH: u32 = 5;
const MORE: u32 = 2;
/// It is drawn up so far (duck units) until the threads give.
const GIVES: f32 = 0.62;
const TUGS: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Fetch,
    Jump,
    /// Up and down.
    Pound,
    /// There is a hand: it comes down beside it.
    Aside,
    /// Its feet were there first: it wears it.
    Shoes,
    /// It cannot get up. Then it can, and that is worse.
    Stuck,
    Fly,
    Sunk,
    Out,
    End(bool),
}

pub struct Pound {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    over: bool,
    old: Option<(Pose, f32)>,
    side: f32,
    hops: f32,
    /// How high it jumps: its face stays on the screen.
    high: f32,
    wait: Wait,

    set: Set,
    /// Where the tub is, how it is turned, how large it is.
    tub: (Vec3, f32, f32),
    dough: Dough,
    jelly: Wob,
    /// It is sat on: 1; and what is left of the last blow.
    sat: f32,
    /// Since when the dough is in the air, and how often it goes round there.
    turn: Option<(f32, f32)>,
    turned: bool,
    /// They have pressed a little early: that counts.
    early: f32,
    flips: u32,
    blows: u32,
    /// For so long it has been up there because of a hand; that has been said.
    hovers: f32,
    /// The nudge: the dough shows how it goes.
    shows: f32,
    helps: bool,
    /// So often it has had to come down beside it.
    asides: u32,

    hand: Option<Vec2>,
    swipe: f32,
    press: Option<Vec2>,
    lift: Wob,
    tugs: u32,
    cut: f32,
    beat: f32,
    /// How far the chicks have come out (1: they stand there), and how glad they are.
    out: f32,
    cheer: f32,
    /// The leaf: where, how large; how flat each of the cakes is; and where the red dot is on its way (0 to 1: 1 it is on its forehead).
    leaf: (Vec3, f32),
    cakes: [(f32, f32); 3],
    flat: f32,
    dot: Option<f32>,
    shoes: half::Shoes,
    pose: Pose,
    gone: f32,
}

impl Pound {
    #[optimize(size)]
    fn new(with: &str) -> Self {
        Pound {
            both: Both::new("cake", with), at: At::Fetch, u: 0.0, dt: 0.0, t: 0.0, begun: false, over: false, old: None, side: 1.0, hops: 0.0, high: 0.9, wait: Wait::new(false),
            set: Set::new(), tub: (vec3(0.0, 0.0, LANE), 0.0, 0.0), dough: Dough { size: 0.0, ..Dough::HERE }, jelly: Wob::default(), sat: 0.0, turn: None, turned: false, early: 0.0, flips: 0, blows: 0,
            hovers: 0.0, shows: 9.0, helps: false, asides: 0, hand: None, swipe: 0.0, press: None, lift: Wob::default(), tugs: 0, cut: f32::MIN, beat: 9.0, out: 0.0, cheer: 0.0,
            leaf: (Vec3::ZERO, 0.0), cakes: [(0.0, 1.0); 3], flat: 0.0, dot: None, shoes: half::Shoes::default(), pose: Pose::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u) = (at, 0.0);
        self.old = (glides > 0.0).then_some((self.pose, glides));
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.wait = Wait::new(past.times >= 2);
        self.shoes.half = c.memory.grow.stage() == Stage::Lanky;
        self.side = c.side(1.6, 1.4);
        self.hops = makes_room(c, [REACHES; 2]);
        self.high = ((c.spot.y - c.area.y) / c.full() - 2.45).clamp(0.35, 0.92);
        if aside::left(c) {
            (self.tub.2, self.dough.size, self.dough.at) = (1.0, 1.0, vec3(0.0, BED, LANE));
            c.walk.x += self.hops;
            self.go(At::Jump, 0.15);
        }
    }

    // ---- the hand ----

    fn over(&self, at: Vec2) -> bool {
        (at.x - self.tub.0.x).abs() < 1.05 && at.y > -0.35 && at.y < 0.85
    }
    /// It is in the air, over the dough.
    fn flies(&self) -> bool {
        self.at == At::Pound && self.u > OFF
    }
    #[optimize(size)]
    fn hands(&mut self, c: &mut Ctx) {
        self.early -= c.dt;
        let was = self.hand;
        for t in c.touches {
            match *t {
                Touch::Down(p) if !self.both.wants(p) => {
                    self.press = Some(p);
                    match self.at {
                        At::Pound => {
                            self.early = OFF + 0.05;
                            self.jelly.v += 1.6 * if p.x < 0.0 { 1.0 } else { -1.0 };
                            if !self.flies() {
                                c.sound(Sound::SquishIn, 1.3, 0.35);
                            }
                        }
                        At::Stuck if self.u > 0.6 => {
                            self.tugs += 1;
                            self.lift.v += 5.0;
                            self.helps = true;
                            c.sound(Sound::Stretch, 0.9 + 0.15 * self.tugs as f32, 0.8);
                        }
                        _ => {}
                    }
                }
                Touch::Up(_) | Touch::Lost => self.press = None,
                _ => {}
            }
        }
        let point = c.hand.pointer.map(|p| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit);
        self.hand = c.touches.iter().rev().find_map(|t| match t { Touch::Move(p) | Touch::Down(p) => Some(*p), _ => None }).or(point);
        if c.means == crate::pet::Means::Touch && self.press.is_none() {
            self.hand = None;
        }
        // A quick stroke over it turns it as well.
        self.swipe = match (was, self.hand) {
            (Some(a), Some(b)) => a.distance(b) / c.dt.max(1e-3),
            _ => 0.0,
        };
        if self.flies() && !self.turned && self.swipe > 5.0 && self.hand.is_some_and(|p| self.over(p)) {
            self.early = 0.1;
        }
    }

    // ---- what it says ----

    fn tells(&mut self, c: &mut Ctx, occasion: &str) {
        self.both.say(c, occasion);
        hangs(c, CROWN, self.side < 0.0);
    }
    fn recites(&mut self, c: &mut Ctx, occasion: &str) {
        if self.both.recite(c, occasion) {
            hangs(c, CROWN, self.side < 0.0);
        }
    }

    // ---- the dough ----

    #[optimize(size)]
    fn turns(&mut self, c: &mut Ctx, helped: bool) {
        // Right at the top of its jump it goes round twice.
        let best = helped && (self.u - OFF - 0.5 * AIR).abs() < 0.11;
        (self.turn, self.turned, self.early) = (Some((0.0, if best { 3.0 } else { 1.0 })), true, 0.0);
        self.flips += 1;
        half::turned(self);
        c.sound(Sound::Whoosh, 1.3, 0.5);
        c.sound(Sound::Pop, 0.9 + 0.09 * self.flips.min(8) as f32, 0.6);
        if helped {
            self.helps = true;
            self.cheer = 1.0;
        }
        if best {
            c.sound(Sound::Ding, 1.2, 0.4);
            for x in [-0.7, 0.0, 0.7] {
                c.fx.pop(Bit::Star, vec2(x, 0.95), c.rng);
            }
        }
        let n = self.flips.min(6) as f32;
        self.both.earn(c, 1.5 * n + if self.helps { 3.0 } else { 0.0 });
    }
    #[optimize(size)]
    fn kneads(&mut self) {
        self.jelly.step(0.0, 2.6, 0.12, self.dt);
        self.beat += self.dt;
        self.shows += self.dt;
        let mut flown = None;
        if let Some((t, rounds)) = &mut self.turn {
            *t += self.dt;
            let k = (*t / TURNS).min(1.0);
            flown = Some((k, *rounds));
            if k >= 1.0 {
                self.turn = None;
                self.jelly.v += 1.5;
                self.dough.dent = 0.0;
                flown = None;
            }
        }
        let ring = (-7.0 * self.beat).exp() * (self.beat * 15.0).cos();
        let d = &mut self.dough;
        let up = -self.lift.x * 0.55 * if self.at == At::Stuck { 1.0 } else { 0.0 };
        // Sat on it is wide, and wells up over the brim all around.
        d.at = self.tub.0 + Vec3::Y * BED * self.tub.2;
        d.flip = 0.0;
        d.wide = 0.80 + (0.11 + 0.05 * ring) * self.sat;
        d.high = 0.21 - 0.05 * self.sat;
        glide(&mut d.dent, if self.sat > 0.5 { 0.20 } else { 0.09 }, if self.sat > 0.5 { 0.03 } else { 0.35 }, self.dt);
        d.ring = (0.15 + 0.05 * ring) * self.sat;
        d.sway = 0.10 * self.jelly.x;
        if up < 0.0 {
            d.dent = up;
        }
        // It would like to be turned: like that.
        let shows = bump(part(0.0, 0.5, self.shows));
        d.at += vec3(0.0, 0.40, 0.05) * shows;
        d.flip += 0.75 * shows;
        if let Some((k, rounds)) = flown {
            let air = 4.0 * k * (1.0 - k);
            d.at += vec3(0.0, 0.62, 0.36) * air;
            d.flip = PI * rounds * smooth(0.0, 1.0, k);
            d.wide -= 0.16 * air;
            d.high += 0.03 * air;
        }
    }
    /// Down it comes on it.
    #[optimize(size)]
    fn blow(&mut self, c: &mut Ctx, hard: f32) {
        self.beat = 0.0;
        self.jelly.v += 1.2 * c.rng.sign();
        c.soft.bounce(-1.7 * hard);
        c.sound(Sound::Thud, 0.75, 0.6 * hard);
        c.sound(Sound::SquishIn, 0.65 + 0.05 * (self.blows % 3) as f32, 0.9);
        for i in 0..6 {
            let x = (i as f32 - 2.5) / 2.5;
            c.fx.pop(if i % 3 == 0 { Bit::Puff } else { Bit::Crumb(0xFFFAF4) }, vec2(0.95 * x + self.tub.0.x, 0.55), c.rng);
        }
    }

    // ---- what it does ----

    /// On the dough: its feet stick out over the brim.
    #[optimize(size)]
    fn sits(p: &mut Pose, k: f32) {
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.13 * m, 0.30, 0.42) * k;
            f.pitch += 0.95 * k;
            f.yaw += 0.25 * k;
        }
        p.pitch -= 0.06 * k;
    }
    #[optimize(size)]
    fn fetches(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        const HERE: f32 = 0.70;
        let k = smooth(0.12, HERE, t);
        // Out from behind it, round its side, and the dough drops in.
        let (from, by, to) = (vec3(0.0, 0.05, -1.0), vec3(2.0 * s, 0.0, 0.4), vec3(0.0, 0.0, LANE));
        self.tub = (from * (1.0 - k) * (1.0 - k) + by * 2.0 * k * (1.0 - k) + to * k * k, -2.0 * s * (1.0 - k), if t > 0.12 { lerp(0.3, 1.0, smooth(0.0, 0.7, k)) } else { 0.0 });
        let falls = part(HERE, HERE + 0.26, t);
        self.dough.size = back_out(part(HERE - 0.10, HERE + 0.10, t));
        self.dough.at += Vec3::Y * 0.55 * (1.0 - falls * falls);
        c.walk.x += self.hops * if t < HERE { self.dt / HERE } else { 0.0 };
        let p = &mut *c.pose;
        let pulls = hold(t, HERE, 0.14, 0.18);
        face(p, &mien::SMUG, 0.2 * s, 0.0, smooth(0.0, 0.12, t));
        p.yaw = -0.40 * s * pulls;
        p.head.y = 0.35 * s * pulls;
        let near = usize::from(s < 0.0);
        p.wing[near].raise += 0.9 * pulls;
        p.wing[near].swing += lerp(-0.9, 0.9, k) * pulls;
        face(p, &mien::KEEN, 0.0, -0.8, smooth(HERE + 0.1, HERE + 0.2, t));
        p.at.y += 0.06 * bump(part(0.0, 0.2, t - HERE - 0.26));
        if self.now(0.12) {
            c.sound(Sound::Slide, 0.85, 0.6);
        }
        if self.now(HERE) {
            c.sound(Sound::Thud, 1.0, 0.4);
        }
        if self.now(HERE + 0.26) {
            self.jelly.v = 2.5;
            self.beat = 0.0;
            c.sound(Sound::SquishIn, 0.7, 0.9);
            for x in [-0.6, 0.0, 0.6] {
                c.fx.pop(Bit::Puff, vec2(x, 0.35), c.rng);
            }
        }
        if self.now(HERE + 0.40) {
            self.tells(c, "ready");
        }
        if t > HERE + 0.62 {
            self.go(At::Jump, 0.10);
        }
    }
    /// In it goes, and the tub gets under it.
    #[optimize(size)]
    fn jumps(&mut self, c: &mut Ctx) {
        const UP: f32 = 0.22;
        const LANDS: f32 = 0.86;
        let t = self.u;
        let k = part(UP, LANDS, t);
        self.tub.0 = Vec3::Z * LANE * (1.0 - smooth(0.12, 0.72, k));
        let p = &mut *c.pose;
        p.squash *= 1.0 - 0.16 * hold(t, UP + 0.04, 0.12, 0.05) + 0.10 * bump(k);
        p.at.y = 4.0 * 1.0 * self.high.max(0.7) * k * (1.0 - k) + SIT * smooth(0.5, 1.0, k);
        Self::sits(p, smooth(0.4, 0.9, k));
        wings(p, 1.35 * bump(k), 0.2);
        face(p, &mien::HAPPY, 0.0, 0.0, bump(k));
        if self.now(UP) {
            c.sound(Sound::Flap, 1.0, 0.6);
        }
        if t >= LANDS {
            self.blow(c, 0.8);
            self.go(At::Pound, 0.0);
        }
    }
    #[optimize(size)]
    fn pounds(&mut self, c: &mut Ctx) {
        let sure = self.flips >= if self.both.tired() { 3 } else { ENOUGH };
        // Somebody's hand is on the dough, and has not done what it is there for; or it is still pressing.
        let hand = self.hand.is_some_and(|p| self.over(p)) && (self.press.is_some() || !self.turned);
        if self.flies() {
            let alone = self.wait.alone() || sure;
            if !self.turned && self.early > 0.0 {
                self.turns(c, true);
            } else if !self.turned && alone && !hand && self.u > OFF + 0.18 {
                self.turns(c, false);
            }
            // (It comes down when the dough is down, and no hand is there.)
            const WAITS: f32 = OFF + 0.74 * AIR;
            let busy = hand || self.turn.is_some_and(|q| q.0 < TURNS - 0.14);
            if self.u >= WAITS && busy {
                self.u = WAITS;
                self.hovers += self.dt;
                if hand && self.hovers > 0.40 && self.hovers - self.dt <= 0.40 {
                    self.tells(c, "hover");
                }
                if (self.hovers * 5.0).fract() < self.dt * 5.0 {
                    c.sound(Sound::Flap, 1.2, 0.35);
                }
                if hand && self.hovers > HOVERS {
                    self.go(At::Aside, 0.0);
                    return;
                }
            }
        }
        let t = self.u;
        let k = part(OFF, OFF + AIR, t);
        let floats = smooth(0.0, 0.2, self.hovers);
        self.sat = if k > 0.0 { 1.0 - smooth(0.0, 0.08, k) } else { 1.0 };
        let p = &mut *c.pose;
        p.at.y = SIT + 4.0 * self.high * k * (1.0 - k) + 0.05 * osc(self.hovers, 2.2) * floats - 0.05 * hold(t - 0.52, OFF - 0.52, 0.20, 0.03);
        p.at.x += 0.05 * osc(self.hovers, 0.9) * floats;
        Self::sits(p, 1.0);
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.pitch += 0.5 * m * osc(self.hovers, 3.0) * floats;
        }
        let flat = hold(t, 0.34, 0.03, 0.26);
        p.foot.iter_mut().for_each(|f| f.at.y += 0.16 * flat);
        p.squash *= 1.0 - 0.13 * flat - 0.10 * hold(t - 0.50, OFF - 0.46, 0.20, 0.04) + 0.07 * bump(k) * (1.0 - floats);
        // Up with a swing of its wings; it looks what becomes of the dough; and shuts its eyes before it hits.
        wings(p, lerp(0.35 + 0.35 * flat, 1.25 + 0.25 * osc(t, 3.4), bump(k)) + (0.35 * osc(self.hovers, 5.0)) * floats, 0.35);
        let up = hold(t - OFF, AIR, 0.08, 0.10);
        mien::TICKLED.shut().on(p, hold(t, 0.32, 0.02, 0.10));
        face(p, &mien::KEEN, 0.0, -0.7, hold(t - 0.36, OFF - 0.36, 0.12, 0.05));
        face(p, if self.turned { &mien::HAPPY } else { &mien::CURIOUS }, 0.0, -1.0, up);
        p.head.x -= 0.18 * up;
        // No, it is not waiting. It looks somewhere else.
        face(p, &mien::SMUG, 0.9, 0.4, smooth(0.30, 0.5, self.hovers));
        p.head.x += 0.26 * smooth(0.30, 0.5, self.hovers);
        if sure {
            // Now it counts. (On its toes, for all that anybody knows.)
            face(p, &mien::SMUG, osc(t, 0.7), 0.6, hold(t - 0.34, OFF - 0.30, 0.1, 0.1));
        }
        if self.now(OFF) {
            c.sound(Sound::Flap, 1.1, 0.5);
            c.sound(Sound::SquishOut, 1.0, 0.5);
        }
        if self.now(0.30) && sure && self.helps && self.blows == 1 {
            self.recites(c, "count");
        }
        if t >= OFF + AIR {
            self.u = (t - OFF - AIR).min(0.02);
            self.hovers = 0.0;
            self.blows += u32::from(sure);
            self.turned = false;
            self.blow(c, 1.0);
            if half::lands(self) {
                self.go(At::Shoes, 0.06);
                return;
            }
            if self.blows > if self.both.tired() { 0 } else { MORE } {
                c.bubble.hush_read();
                self.wait = Wait::new(true);
                self.go(At::Stuck, 0.08);
            }
            return;
        }
        if !sure {
            let there = self.turned || self.early > 0.0 || hand;
            // (Whoever has turned it once has seen how it goes.)
            match self.wait.step(self.dt, there && self.helps || self.early > 0.0) {
                Some(Nudge::Shows) => self.shows = 0.0,
                Some(Nudge::Says) => {
                    self.tells(c, "nudge");
                }
                _ => {}
            }
        }
    }
    /// The hand does not go. So it comes down where there is none.
    #[optimize(size)]
    fn drifts(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.side);
        if t > 0.0 && t - self.dt <= 0.0 {
            self.asides += 1;
        }
        const DOWN: f32 = 0.95;
        const BACK: f32 = 2.25;
        const IN: f32 = 2.95;
        let far = smooth(0.0, 0.8, t) * (1.0 - smooth(BACK + 0.1, IN - 0.1, t));
        self.sat = 0.0;
        self.tub.0.x = -0.95 * s * far;
        let from = SIT + 4.0 * self.high * 0.74 * 0.26;
        let k = part(BACK, IN, t);
        let p = &mut *c.pose;
        p.at.x = 0.85 * s * far;
        p.at.y = if t < BACK { from * (1.0 - smooth(0.35, DOWN, t)) } else { 4.0 * self.high * k * (1.0 - k) + SIT * smooth(0.5, 1.0, k) };
        p.roll = -0.10 * s * bump(part(0.0, DOWN, t));
        Self::sits(p, (1.0 - smooth(0.5, DOWN, t)) + smooth(0.3, 0.8, k));
        wings(p, 0.35 + 0.8 * (1.0 - smooth(0.7, DOWN, t)) + 0.35 * osc(t, 5.0) * hold(t, DOWN, 0.05, 0.1) + 1.0 * bump(k), 0.3);
        p.squash *= 1.0 - 0.10 * hold(t - DOWN, 0.25, 0.04, 0.18) - 0.14 * hold(t - BACK + 0.2, 0.22, 0.12, 0.05);
        face(p, &mien::SMUG, -0.9 * s, 0.1, 1.0);
        self.cut = if t < 0.3 || k > 0.6 { CUT } else { f32::MIN };
        if self.now(DOWN) {
            c.sound(Sound::Step, 0.9, 0.6);
            c.bubble.hush_read();
        }
        if self.now(DOWN + 0.25) {
            self.recites(c, "aside");
        }
        if self.asides >= 2 && t > BACK - 0.2 {
            // That hand lives there. So these will have to be enough.
            let away = smooth(BACK - 0.2, BACK + 0.25, t);
            *c.pose = Pose { at: vec2(0.85 * s * (1.0 - away), 0.0), ..Pose::default() };
            face(c.pose, &mien::SMUG, -0.9 * s, 0.1, 1.0);
            self.cut = f32::MIN;
            self.tub = (vec3(-0.95 * s * (1.0 - away), 0.0, -1.7 * away), 0.0, 1.0 - smooth(0.2, 1.0, away));
            self.dough.size = self.tub.2;
            if away >= 1.0 {
                self.closes(c);
            }
            return;
        }
        if t >= IN {
            (self.hovers, self.turned, self.tub.0.x) = (0.0, false, 0.0);
            self.blow(c, 0.8);
            self.go(At::Pound, 0.0);
        }
    }
    #[optimize(size)]
    fn sticks(&mut self, c: &mut Ctx) {
        let t = self.u;
        // It tries by itself, and comes down again; and each time it gets a little further.
        const EVERY: f32 = 1.5;
        let n = ((t - 0.9) / EVERY).floor();
        let try_ = if t > 0.9 { hold((t - 0.9).rem_euclid(EVERY), 0.55, 0.28, 0.10) * (0.26 + 0.045 * n) } else { 0.0 };
        let pulls = match (self.press, self.hand) {
            (Some(a), Some(b)) if t > 0.6 => ((b - a).length() * 0.75).min(0.75),
            _ => 0.0,
        };
        let was = self.lift.x;
        self.lift.step(try_.max(pulls), 3.6, 0.30, self.dt);
        self.lift.x = self.lift.x.clamp(-0.05, 0.8);
        let up = self.lift.x.max(0.0);
        self.sat = 1.0 - smooth(0.05, 0.4, up);
        let p = &mut *c.pose;
        Self::sits(p, 1.0 - 0.5 * smooth(0.1, 0.5, up));
        p.at.y = SIT + up;
        p.at.x += 0.05 * osc(t, 1.7) * smooth(0.0, 0.3, up);
        if let (Some(a), Some(b)) = (self.press, self.hand) {
            p.roll -= 0.16 * (b.x - a.x).clamp(-1.0, 1.0);
        }
        p.squash *= 1.0 + 0.24 * up;
        wings(p, 0.5 + 0.9 * smooth(0.05, 0.3, up) + 0.25 * osc(t, 6.0) * smooth(0.05, 0.2, up), 0.3);
        // It strains; and in between nothing is the matter at all.
        face(p, &mien::SURPRISED.shut(), 0.0, -1.0, hold(t - 0.15, 0.45, 0.05, 0.1));
        face(p, &mien::SMUG, 0.8, 0.2, smooth(0.55, 0.70, t));
        mien::TICKLED.shut().on(p, smooth(0.10, 0.22, up));
        p.head.x += 0.15 * smooth(0.10, 0.3, up);
        if up > 0.12 && was <= 0.12 {
            c.sound(Sound::Stretch, 0.8, 0.8);
        }
        if up < 0.05 && was >= 0.05 {
            self.blow(c, 0.4);
        }
        if self.now(0.72) {
            self.tells(c, "stuck");
        }
        if self.now(4.2) && self.helps && self.tugs == 0 {
            self.recites(c, "tug");
        }
        if up > GIVES || self.tugs >= TUGS && up > 0.35 || t > if self.both.tired() { 5.4 } else { 8.4 } && up > 0.34 {
            c.sound(Sound::Pop, 0.7, 1.0);
            c.sound(Sound::DuangTail, 1.0, 0.9);
            c.bubble.hush_read();
            for i in 0..8 {
                c.fx.pop(Bit::Crumb(0xFFFAF4), vec2(0.18 * (i as f32 - 3.5), 0.8), c.rng);
            }
            self.both.earn(c, 14.0 + if self.helps { 3.0 } else { 0.0 });
            self.press = None;
            self.go(At::Fly, 0.0);
        }
    }
    /// Free! Up, and down again, all the way.
    #[optimize(size)]
    fn plunges(&mut self, c: &mut Ctx) {
        let t = self.u;
        const TOP: f32 = 0.30;
        const HITS: f32 = 0.72;
        let from = SIT + self.lift.x;
        let top = SIT + self.high + 0.18;
        let down = part(TOP + 0.10, HITS, t);
        let p = &mut *c.pose;
        p.at.y = if t < TOP + 0.10 { lerp(from, top, (part(0.0, TOP, t) * FRAC_PI_2).sin()) } else { lerp(top, DEEP, down * down) };
        Self::sits(p, 0.6);
        wings(p, lerp(1.5, 1.2, down), 0.1);
        p.squash *= 1.0 + 0.08 * bump(t / HITS);
        face(p, &mien::HAPPY, 0.0, 0.2, 1.0);
        face(p, &mien::STARTLED, 0.0, -1.0, smooth(TOP, TOP + 0.08, t));
        self.sat = 0.0;
        // (The lower it gets the higher the dough stands around it.)
        let deep = smooth(0.72, 1.0, down);
        self.cut = lerp(CUT, DROWNS, deep);
        if self.now(TOP + 0.12) {
            c.sound(Sound::Surprise, 1.0, 0.6);
        }
        if t >= HITS {
            self.lift = Wob::default();
            self.blow(c, 1.0);
            c.sound(Sound::Plop, 0.5, 1.0);
            self.go(At::Sunk, 0.0);
        }
    }
    /// Two eyes and a curl.
    #[optimize(size)]
    fn drowns(&mut self, c: &mut Ctx) {
        let t = self.u;
        const POPS: f32 = 3.1;
        let swells = smooth(POPS - 0.75, POPS, t);
        self.cut = DROWNS + 0.05 * swells;
        let p = &mut *c.pose;
        p.at.y = DEEP + 0.10 * hold(t, 0.30, 0.02, 0.2) - 0.03 * swells + 0.012 * osc(t, 11.0) * swells;
        wings(p, 0.2, 0.0);
        p.life = 0.6;
        mien::TICKLED.shut().on(p, 1.0 - smooth(0.35, 0.42, t));
        let look = -hold(t - 0.75, 0.55, 0.10, 0.10) + hold(t - 1.35, 0.55, 0.10, 0.10);
        face(p, &mien::SURPRISED, 0.95 * look, 0.0, smooth(0.35, 0.42, t));
        face(p, &mien::SPEECHLESS, 0.0, 0.0, hold(t - 1.95, 0.45, 0.06, 0.1));
        face(p, &mien::STARTLED, 0.0, -0.6, smooth(POPS - 0.6, POPS - 0.5, t));
        p.curious = 0.0;
        if self.now(0.62) {
            self.tells(c, "sunk");
        }
        if self.now(POPS - 0.7) {
            c.sound(Sound::Stretch, 0.6, 0.9);
        }
        if t > POPS {
            c.bubble.hush_read();
            c.sound(Sound::DuangBelly, 0.8, 1.0);
            c.sound(Sound::Gagaga, 1.0, 0.7);
            self.jelly.v += 3.0;
            self.beat = 0.0;
            for i in 0..8 {
                c.fx.pop(Bit::Crumb(0xFFFAF4), vec2(0.2 * (i as f32 - 3.5), 0.8), c.rng);
            }
            self.go(At::Out, 0.0);
        }
    }
    /// The dough does not want it. Over it goes, and where the tub was it stands.
    #[optimize(size)]
    fn leaves(&mut self, c: &mut Ctx) {
        let t = self.u;
        const LANDS: f32 = 0.95;
        let k = part(0.0, LANDS, t);
        let p = &mut *c.pose;
        // (Fast through the dough, round once at the top, and down on its feet.)
        p.at.y = DEEP * (1.0 - k) + 4.0 * (self.high + 0.45) * k * (1.0 - k);
        p.pivot = 0.95;
        p.pitch = -TAU * smooth(0.16, 0.84, k);
        wings(p, 1.4 * bump(k), 0.0);
        p.squash *= 1.0 + 0.10 * bump(part(0.0, 0.3, k));
        mien::DIZZY.on(p, 1.0);
        self.cut = if k < 0.24 { lerp(DROWNS, 0.3, k / 0.24) } else { f32::MIN };
        let away = smooth(0.18, 0.62, t);
        self.tub = (vec3(0.0, 0.0, -1.7 * away), 0.0, 1.0 - smooth(0.25, 1.0, away));
        self.dough.size = self.tub.2;
        self.cheer = 1.0;
        if t >= LANDS {
            c.sound(Sound::Thud, 1.0, 0.6);
            c.soft.bounce(-2.2);
            self.closes(c);
        }
    }
    fn closes(&mut self, c: &mut Ctx) {
        (self.tub.2, self.dough.size) = (0.0, 0.0);
        self.both.done(c, self.flips);
        let flat = self.both.ending(c) == "flat";
        self.go(At::End(flat), 0.12);
    }
    /// Three cakes on a leaf.
    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, flat: bool) {
        let t = self.u;
        const DOTS: f32 = 1.62;
        // When the dot sets off for its forehead, and when it is there.
        let off = if flat { 2.62 } else { DOTS + 0.42 };
        let there = off + 0.40;
        let last = there + 2.9;
        let under = if flat { smooth(1.80, 2.20, t) } else { 0.0 };
        let goes = smooth(last - 0.05, last + 0.25, t);
        self.leaf = (vec3(0.0, 0.03, LEAFS - LEAFS * under), back_out(part(0.25, 0.50, t)) * (1.0 - goes));
        for (i, q) in self.cakes.iter_mut().enumerate() {
            let lands = 0.62 + 0.20 * i as f32;
            let k = part(lands - 0.22, lands, t);
            let hit = t - lands;
            *q = (1.6 * (1.0 - k * k), if k > 0.0 { (1.0 - 0.28 * (-6.0 * hit.max(0.0)).exp() * (hit.max(0.0) * 17.0).cos() * f32::from(hit > 0.0)) * smooth(0.0, 0.5, k) * (1.0 - goes) } else { 0.0 });
            if self.u >= lands && self.u - self.dt < lands {
                c.sound(Sound::Plop, 0.8 + 0.15 * i as f32, 0.7);
            }
        }
        let p = &mut *c.pose;
        mien::DIZZY.on(p, if self.asides < 2 { 1.0 - smooth(0.30, 0.42, t) } else { 0.0 });
        face(p, &mien::CURIOUS, 0.0, -0.9, hold(t - 0.36, DOTS - 0.30, 0.10, 0.10));
        p.head.x -= 0.15 * hold(t - 0.36, DOTS - 0.30, 0.10, 0.10);
        // The last touch: a red dot, with the tip of a wing.
        let dabs = hold(t - 1.12, 0.62, 0.22, 0.14);
        p.wing[0].raise += 0.75 * dabs;
        p.wing[0].swing += 1.3 * dabs;
        p.lean.x -= 0.08 * dabs;
        face(p, &mien::KEEN, 0.1, -0.9, dabs);
        if self.now(DOTS - 0.12) {
            self.dot = Some(0.0);
            c.sound(Sound::Tick, 1.2, 0.6);
        }
        if !flat {
            // It gives way; and gives it back.
            let q = &mut self.cakes[2].1;
            *q *= 1.0 - 0.45 * hold(t - DOTS + 0.12, 0.54, 0.40, 0.03);
        } else {
            // It has got into the habit.
            let p = &mut *c.pose;
            const UP: f32 = 1.95;
            let k = part(UP, off, t);
            face(p, &mien::SMUG, 0.0, 0.0, smooth(1.70, 1.80, t));
            p.squash *= 1.0 - 0.15 * hold(t - 1.72, UP - 1.70, 0.14, 0.04) - 0.20 * hold(t - off, 0.4, 0.03, 0.3);
            let seat = smooth(0.4, 0.9, k) * (1.0 - goes);
            p.at.y = 4.0 * self.high * k * (1.0 - k) - 0.02 * seat;
            Self::sits(p, 0.9 * seat);
            wings(p, 1.3 * bump(k) + 0.4 * seat, 0.3);
            face(p, &mien::HAPPY, 0.0, -0.4, bump(k));
            self.flat = if k >= 1.0 { 1.0 } else { 0.0 };
            if self.now(UP) {
                c.sound(Sound::Flap, 1.1, 0.5);
            }
            if self.now(off) {
                self.tub.0 = Vec3::ZERO;
                self.blow(c, 1.0);
            }
        }
        if t >= off {
            self.dot = Some(part(off, there, t));
        }
        if self.now(off) {
            c.sound(Sound::DuangHead, 1.5, 0.6);
        }
        if self.now(there) {
            c.sound(Sound::Bonk, 1.6, 0.4);
            c.soft.bounce(-1.0);
            self.cheer = 1.0;
            self.both.mark(c);
            self.both.earn(c, 19.0 + if self.helps { 6.0 } else { 0.0 });
        }
        // What was that? It looks up at it, with both eyes. No. Nothing.
        let p = &mut *c.pose;
        mien::TICKLED.shut().on(p, hold(t - there, 0.24, 0.02, 0.06));
        face(p, &mien::SQUINT, 0.0, 1.0, hold(t - there - 0.22, 0.80, 0.08, 0.10));
        p.head.x += 0.10 * hold(t - there - 0.22, 0.80, 0.08, 0.10);
        face(p, &mien::SMUG, 0.7, 0.05, smooth(there + 1.0, there + 1.12, t));
        if self.now(there + 1.05) {
            self.tells(c, if flat { "flat" } else { "dot" });
        }
        self.over = t > last + 0.30;
    }

    /// The two that clap in time.
    #[optimize(size)]
    fn chicks(&self) -> Option<[Chick; 2]> {
        if self.out < 0.02 {
            return None;
        }
        // They come out from behind it, and go back there.
        let k = self.out;
        Some([0, 1].map(|who| {
            let m = if who == 0 { -1.0 } else { 1.0 };
            let way = smooth(0.0, 0.62, k);
            let front = smooth(0.45, 1.0, k);
            let beats = self.at == At::Pound && self.out > 0.99;
            // They hop when it comes down; and clap when it is up.
            let hop = bump(part(0.0, 0.30, self.beat));
            let push = if self.at == At::Aside { 1.0 } else { 0.0 };
            let at = vec3(m * (1.36 * way + 0.75 * push * hold(self.u, 2.9, 0.3, 0.3)), 0.10 * hop, lerp(-1.0, 0.55, front));
            let q = Chick { at, yaw: -m * lerp(-1.2, 0.55, smooth(0.8, 1.0, k)), ..Chick::new(who) };
            if k < 0.98 {
                return q.run(self.t, 3.0);
            }
            let up = bump(part(0.0, 0.26, self.beat)).max(if beats { bump(part(OFF + 0.05, OFF + 0.40, self.u)) } else { 0.0 });
            let glad = smooth(0.0, 0.4, self.cheer);
            let gapes = matches!(self.at, At::Fly | At::Sunk | At::Stuck);
            Chick {
                wing: [0.25 + 1.2 * up + 0.4 * glad; 2],
                reach: [0.9 * up; 2],
                squash: 1.0 - 0.10 * bump(part(0.26, 0.5, self.beat)),
                beak: 0.7 * glad.max(hop),
                eyes: if glad > 0.4 { Eyes::Laughing } else { Eyes::Open },
                wide: if gapes { 0.8 } else { 0.0 },
                look: vec2(-m * 0.6, if self.flies() { 0.8 } else { 0.0 }),
                blink: bump(((self.t + 1.3 * who as f32).rem_euclid(3.1) - 2.9) / 0.15),
                ..q
            }
        }))
    }
    /// Where the red dot is now, and which way it faces.
    #[optimize(size)]
    fn spot(&self, rig: &Rig, cam: &Cam) -> Option<(Vec3, Vec3)> {
        let k = self.dot.filter(|k| *k < 1.0)?;
        let from = if self.flat > 0.0 { vec3(0.0, 0.25, 0.95) } else { self.leaf.0 + self.seat(2) + Vec3::Y * (CAKE.y * self.cakes[2].1 + 0.012) };
        let (to, out) = aside::forehead(rig, cam);
        // (Before its beak, in a high bow.)
        let at = from.lerp(to, k) + vec3(0.0, 0.55, 0.45) * bump(k);
        Some((at, Vec3::Y.lerp(out, k).normalize_or(Vec3::Y)))
    }
    /// Where on the leaf each of the cakes lies.
    fn seat(&self, i: usize) -> Vec3 {
        [vec3(-0.21, CAKE.y, 0.0), vec3(0.21, CAKE.y, 0.02), vec3(0.0, 3.0 * CAKE.y - 0.03, 0.02)][i]
    }
}
const LEAFS: f32 = 1.10;

impl Act for Pound {
    fn name(&self) -> &'static str {
        "cake"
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
        let stop = self.both.step(c, vec2(x, CROSS.y + 0.7 * (CROSS.x - x)), 2.5);
        self.both.huff.still = true;
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.pose = c.plain;
            self.begin(c);
        }
        if self.at != At::Fetch {
            self.both.stays(c, [REACHES; 2]);
        }
        self.hands(c);
        self.kneads();
        self.cut = if matches!(self.at, At::Pound | At::Stuck) { CUT } else { f32::MIN };
        match self.at {
            At::Fetch => self.fetches(c),
            At::Jump => self.jumps(c),
            At::Pound => self.pounds(c),
            At::Aside => self.drifts(c),
            At::Shoes => half::wears(self, c),
            At::Stuck => self.sticks(c),
            At::Fly => self.plunges(c),
            At::Sunk => self.drowns(c),
            At::Out => self.leaves(c),
            At::End(flat) => self.ends(c, flat),
        }
        if self.cut >= DROWNS {
            // All of it is in there: so much higher stands the dough.
            let k = smooth(CUT, DROWNS, self.cut) + 2.0 * (self.cut - DROWNS).max(0.0);
            (self.dough.wide, self.dough.high, self.dough.dent, self.dough.ring) = (0.86, 0.30 + 0.05 * k, 0.16, 0.10 * k);
        }
        let stays = self.t > 0.9 && !matches!(self.at, At::End(_) if self.u > 4.4);
        self.out = (self.out + if stays { self.dt / 0.75 } else { -self.dt / 0.6 }).clamp(0.0, 1.0);
        self.cheer = (self.cheer - self.dt / 1.2).max(0.0);
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        self.pose = *c.pose;
        self.both.wear(c.pose);
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let left = 1.0 - smooth(0.0, 0.22, self.gone);
        self.tub.2 = self.tub.2.min(left);
        self.dough.size = self.dough.size.min(left);
        // (What is in the air comes down first.)
        let low = self.tub.0.y + (BED + 0.3) * left;
        if self.dough.at.y > low {
            glide(&mut self.dough.at.y, low, 0.05, dt);
        }
        self.leaf.1 = self.leaf.1.min(left);
        self.out = (self.out - dt / 0.28).max(0.0);
        if self.cut > f32::MIN {
            self.cut = lerp(self.cut.max(0.0), 0.0, smooth(0.0, 0.18, self.gone));
        }
        self.both.packs(dt) | (self.gone < 0.30)
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.both.wants(at) || match self.at {
            // (Whoever takes its belly means that.)
            At::Pound => self.over(at) && (at.y < 0.62 || on.is_none_or(|r| matches!(r, Region::FootL | Region::FootR | Region::Butt))),
            At::Shoes => self.over(at),
            At::Stuck => at.x.abs() < 1.15 && at.y < 2.7,
            _ => false,
        }
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        if self.at == At::Aside { Room { left: 2.9, right: 2.9, ..ROOM } } else { ROOM }
    }
    fn tilt(&self) -> f32 {
        lerp(lerp(TILT, AHEAD, smooth(0.1, 0.9, self.tub.2.max(self.leaf.1))), LOOKS, self.tub.2 * smooth(LANE, 0.0, self.tub.0.z.abs()))
    }
    fn crown(&self, p: &Pose) -> f32 {
        0.20 + 1.85 * p.squash.clamp(0.7, 1.15) + p.at.y.min(1.0)
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn grounded(&self) -> f32 {
        if self.tub.2 > 0.5 && self.tub.0.z < 0.5 { 0.0 } else { 1.0 }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, self.tub.0, MORTAR.foot * self.tub.2, self.tub.2);
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.2, self.gone);
        if self.cut > f32::MIN {
            rig.above(self.cut, cam);
        }
        self.set.draw(rig, self.tub.0, self.tub.1, self.tub.2, cam);
        self.dough.draw(rig, cam);
        half::props(self, rig, left, cam);
        if self.at == At::Stuck && self.lift.x > 0.06 && left > 0.9 {
            // From its behind and from both its feet.
            let (p, up) = (&self.pose, self.lift.x);
            for (i, x) in [-0.44, 0.02, 0.46].into_iter().enumerate() {
                let to = vec3(p.at.x + 0.86 * x, p.at.y + 0.22 + 0.25 * x * x, 0.42 - 0.5 * x * x);
                things::thread(rig, vec3(x, BED + 0.13 + 0.25 * up * (1.0 - x.abs()), 0.44 - 0.4 * x * x), to, 0.105 + 0.02 * (i % 2) as f32, cam);
            }
            for m in [1.0, -1.0] {
                let f = p.foot[usize::from(m < 0.0)].at;
                things::thread(rig, vec3(0.44 * m, BED + 0.12, 0.60), vec3(p.at.x + 0.27 * m + f.x, p.at.y + 0.10 + f.y, 0.26 + f.z), 0.085, cam);
            }
        }
        if let Some(q) = self.chicks() {
            q.iter().for_each(|k| k.draw(rig, cam));
        }
        if self.leaf.1 > 0.02 {
            let (at, size) = self.leaf;
            desk::leaf(rig, &(Affine3A::from_scale_rotation_translation(vec3(1.5, 1.0, 1.15) * size, Quat::IDENTITY, at) * Affine3A::from_rotation_x(-FRAC_PI_2)), cam);
            if self.flat > 0.0 {
                let ring = (-6.0 * self.beat).exp() * (self.beat * 17.0).cos();
                Dough { at: at + vec3(0.0, 0.10, 0.12) * size, wide: 0.86 + 0.06 * ring, high: 0.09, dent: 0.0, ring: 0.04 * ring, size, ..Dough::HERE }.draw(rig, cam);
            } else {
                for (i, (up, flat)) in self.cakes.iter().enumerate() {
                    let q = self.seat(i);
                    things::cake(rig, at + vec3(q.x, q.y + up, q.z) * vec3(1.0, 1.0, 1.0), flat * left, cam);
                }
            }
        }
        if let Some((at, out)) = self.spot(rig, cam) {
            things::dot(rig, at, out, left * if self.leaf.1 > 0.0 { 1.0 } else { 0.0 }, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
