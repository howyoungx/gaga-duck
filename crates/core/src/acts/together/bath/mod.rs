//! A bath. It would rather not, and then it does not want to come out. What people rub there is foam, and whoever the foam makes of it, that
//! is who it is: with a heap at its chin it is a grandfather, with a ring around its face a lion, with a point on its head a king.
//!
//! Who it is, and what it does then, is in who.rs; how it ends in ends.rs; what it does with the tub instead of washing, and what is left of
//! all that afterwards, in aside.rs.
use super::nudge::{Nudge, Wait};
use super::{makes_room, Both, Deed, NONE};
use crate::acts::keys::{k, osc, wings};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::look;
use crate::memory::Memory;
use crate::mien::{self, Mien};
use crate::pet::Means;
use crate::pose::{Pose, LIMP};
use crate::reach::Reach;
use crate::props::foam::{self, Ball, Heap, How};
use crate::props::suds::{self, Lump};
use crate::props::toys;
use crate::props::tub::{self, Tub, THICK, TUB, WATER};
use crate::rig::{Cam, Dot, Hook, Part, Region, Rig, FAR, TILT};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{self, bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::{Cell, OnceCell, RefCell};
use std::f32::consts::{PI, TAU};

mod aside;
mod ends;
mod small;
mod who;

pub const DEED: Deed = Deed {
    name: "bath",
    menu: "洗澡",
    far: |p| if p.times > 0 { format!("（变过 {} 位）", p.far) } else { "（它说昨天洗了）".into() },
    feels: ["在洗澡，先洗了水", "泡着呢，一会儿就起"],
    says: &[
        ("bath.ready", &["水我来试。", "先说好，就泡一会儿。", "我是看水，不是怕水。", "烫。凉。烫。……刚好。"]),
        ("bath.nudge", &["来回搓搓。", "这块归你。", "搓这儿。", "差一只手。"]),
        ("bath.where", &["水呢？", "水刚才还在。", "这盆是干的。", "它去哪儿了？"]),
        ("bath.beard", &["年轻人，坐。", "想当年，我也这么圆。", "慢点，我岁数大了。", "这事要从一颗蛋说起。"]),
        ("bath.mane", &["嗷……嘎。", "我是狮子，吃素的。", "听见没，刚才那声。", "别跑，我不追。"]),
        ("bath.hat", &["平身。", "今天都放假。", "玉米归我管。", "戴上就拿不下来了。"]),
        ("bath.stay", &["我还没泡软。", "水刚认识我。", "盆说再坐会儿。", "还差一只脚没泡。"]),
        ("bath.splash", &["洗着呢。你听这水声。", "正搓背，别看。", "水在响，就是在洗。", "洗得很认真，听。"]),
        ("bath.spare", &["那边不用搓，是新的。", "肚皮自己会干净。", "留一点，明天洗。", "这块我舍不得洗。"]),
        ("bath.off", &["搓澡的下班了。", "搓澡的先走了，我没。", "不是我不走，是盆抱我。", "盆没松手，不怪我。"]),
        ("bath.skirt", &["这个盆，我穿着正好。", "是盆舍不得我。", "新裙子，木头的。", "盆跟我走了。"]),
        ("bath.fluff", &["我脚呢？", "别碰，刚蓬好。", "圆得找不到边了。", "风一吹，我就飘了。"]),
        ("bath.tower", &["上面风景不错。", "我在山上，说话慢。", "这山有点软。", "山自己会矮，不急。"]),
        ("bath.double", &["刚才那位是谁？", "它走得真快。", "长得还行，像我。", "它比我白一点。"]),
        ("bath.solo", &["洗好了。屁股很干净。", "自己洗的，看不出吧。", "我没动，是它在动。", "洗完了，它累了。"]),
        // (The first of these comes first of all, and only that one tells people what there is to do.)
        ("bath.lid", &["没人。请不要敲盆。", "家里没人。", "没有鸭。这是个盆。", "盆里是空的。"]),
        ("bath.nobody", &["说了没人。", "敲也没人。", "……是风吹的。", "盆不会开门。"]),
        ("bath.home", &["刚回来。", "好吧，在家。", "你怎么知道的。", "……进来坐。"]),
        ("bath.hangs", &["我就看看，不下去。", "脚说太湿了。", "盆太小，水太大。", "再等等，水还没醒。"]),
        ("bath.washed", &["还差一粒。", "这粒是备用的。", "就漏了这里。", "好吧，洗第二遍。"]),
        ("bath.no", &["我是水鸟。", "就洗脚。", "我自带防水。", "昨天下过雨，算洗了。"]),
        ("bath.small", &["船长不洗澡。", "水太高，不是我矮。", "船没沉，它在潜水。", "这叫靠岸，很稳。"]),
        ("bath.next", &["昨天的香，我还没用完。", "不是怕水，是水怕我。", "盆今天也想我了。", "泡泡还住在我肚子里。"]),
    ],
    ends: &["skirt", "fluff", "tower"],
    rare: &["double"],
    low: 0.35,
    balks: &[("bath.lid", || aside::balk(aside::Way::Lid)), ("bath.hangs", || aside::balk(aside::Way::Hangs)), ("bath.washed", || aside::balk(aside::Way::Washed))],
    seen: aside::seen,
    mark: Some((20.0 * 60.0, || Box::<aside::Fresh>::default())),
    next: Some(|| Box::<aside::Next>::default()),
    alone: Some(|| Box::<aside::Rows>::default()),
    new: |with| Box::new(Bath::new(with)),
    ..NONE
};

// What acting is full of. As in util.rs, but there is one copy of each: whoever opens the page waits until all of it is there. (For the
// same reason all of this is built for size: a picture costs what it draws, and not what is thought about it.)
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
/// This face, `k` of the way, and it looks there: right and up, -1 to 1.
#[inline(never)]
fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}

/// Where the cross is.
const CROSS: Vec2 = Vec2::new(1.35, 2.05);
/// The tub stands so far before it until it jumps in; and what is left of its skin above the water then.
const LANE: f32 = 1.75;
const CUT: f32 = WATER - 0.02;
/// So far (duck units; 450 pixels at 100%) people have to rub until it is somebody; so far they rub for one bubble; and so far away from
/// what it is until that has to go. When there is only so little of that (1 is all), the foam just moves over.
const FULL: f32 = 4.5;
const ONE: f32 = 0.40;
const OTHER: f32 = 0.55;
const LITTLE: f32 = 0.2;
/// They have rubbed so far for somebody who had to go again: from then on it goes twice as quickly. Whoever does not aim gets there, too.
const LOST: f32 = 2.0;
/// So close to where the next one begins it is still the one it is.
const EDGE: f32 = 0.07;
/// A hand that turns back after less than that only trembles. One that has gone so far without turning back goes round in circles.
const SHAKY: f32 = 0.15;
const ROUND: f32 = 2.4;
/// A hand so close to it rubs it; for a finger a little more will do.
const CLOSE: [f32; 2] = [0.40, 0.55];
/// The sponge is so far above the tip of a finger, where people can see it.
const LIFTED: f32 = 0.40;
/// They have not rubbed for so many seconds, and there is so much of it: that is meant. The rest comes by itself, in so many seconds.
const STOPS: f32 = 0.45;
const NEARLY: f32 = 0.30;
const FILLS: f32 = 0.40;
/// A hand that rests for so long keeps the sponge no longer, or that would hide the face that all of this is about: while it is rubbed,
/// and while it plays something.
const RESTS: [f32; 2] = [0.60, 0.20];
/// In the tub it is never flatter than that: it would be wider than the tub.
const FLAT: f32 = 0.72;

/// Where the tub is, and how it lies.
#[derive(Clone, Copy, Debug)]
struct Vat {
    at: Vec3,
    /// Tipped to us, leaning to the left of the picture, turned around itself.
    tip: f32,
    lean: f32,
    turn: f32,
    size: f32,
}
impl Vat {
    const HERE: Vat = Vat { at: Vec3::ZERO, tip: 0.0, lean: 0.0, turn: 0.0, size: 1.0 };
    const AHEAD: Vat = Vat { at: Vec3::new(0.0, 0.0, LANE), ..Vat::HERE };
    fn place(&self) -> Affine3A {
        Affine3A::from_translation(self.at) * Affine3A::from_rotation_x(self.tip) * Affine3A::from_rotation_z(self.lean) * Affine3A::from_rotation_y(self.turn) * Affine3A::from_scale(Vec3::splat(self.size))
    }
    /// It comes from behind the duck, round this side of it, and stops before it. `k`: 0 to 1.
    #[optimize(size)]
    fn comes(side: f32, k: f32) -> Vat {
        let k = smooth(0.0, 1.0, k);
        let (from, by, to) = (vec3(0.0, 0.10, -1.0), vec3(2.05 * side, 0.0, 0.45), Vat::AHEAD.at);
        let at = from * (1.0 - k) * (1.0 - k) + by * 2.0 * k * (1.0 - k) + to * k * k;
        Vat { at, size: lerp(0.30, 1.0, smooth(0.0, 0.75, k)), turn: -2.0 * side * (1.0 - k), lean: -0.10 * side * bump(k), ..Vat::HERE }
    }
    /// It gets out of the way behind it, smaller and smaller. `k`: 0 to 1.
    fn goes(k: f32) -> Vat {
        Vat { at: vec3(0.0, 0.0, -1.7 * smooth(0.0, 0.8, k)), size: 1.0 - smooth(0.35, 1.0, k), ..Vat::HERE }
    }
}

/// Who it is just now, or is about to be: which one (who.rs), how much of the foam is there, how far it has slid off again.
#[derive(Clone, Copy, Debug)]
struct Figure {
    who: usize,
    grown: f32,
    goal: f32,
    slid: f32,
    /// It does not slide off: it goes under with the duck, and there it melts.
    melts: bool,
    /// People have rubbed until it was complete, and it has shown what it can do now.
    done: bool,
}
impl Figure {
    fn new(who: usize) -> Self {
        Figure { who, grown: 0.0, goal: 0.0, slid: 0.0, melts: false, done: false }
    }
}

/// What the sponge does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sponge {
    /// It is not there yet, or not any more.
    Gone,
    /// It sits on the brim and waits for a hand.
    Brim,
    /// In somebody's hand.
    Hand,
    /// It shows how that goes, all by itself, since so many seconds.
    Shows(f32),
    /// The duck has it under itself, or in its wing: whoever moves it says where (`held`).
    Duck,
}

/// A soap bubble in the air: where, how large, for how long already.
struct Soap {
    at: Vec2,
    v: Vec2,
    r: f32,
    t: f32,
    long: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    /// The tub comes; it tries the water with one foot; it jumps in.
    Fetch,
    Toe,
    Jump,
    /// It sits in a dry tub. All the water is above its head; and then it is not any more.
    Where,
    Falls,
    /// People rub. It is somebody.
    Rub,
    Plays(usize),
    /// It does what it should not (`SLIPS`).
    Slip(usize),
    /// A mane comes off. It cannot reach the top of its own head. Nobody helps: it dives.
    Sheds,
    Crown,
    Dive,
    /// Nobody has come: it does it alone.
    Solo,
    /// They are to have a crown, too.
    Yours,
    End(&'static str),
}
const SLIPS: [&str; 3] = ["sinks", "splash", "spare"];

pub struct Bath {
    both: Both,
    at: At,
    /// Seconds since that began, in its own time; how much of it this step is; and all of it.
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    over: bool,
    /// What it glides from, and for how long.
    old: Option<(Pose, f32)>,
    side: f32,
    /// So far it goes aside first: there is no room at the edge of the screen.
    hops: f32,
    /// People know how it goes. All the water leaves the tub this time.
    knows: bool,
    long: bool,
    /// Seconds of rubbing are over; how often it was somebody, and whether it was a king.
    rubbed: f32,
    turns: u32,
    king: bool,
    slipped: bool,
    crowned: bool,
    wait: Wait,
    shown: u32,

    tub: Tub,
    skirt: OnceCell<Tub>,
    vat: Vat,
    /// The tub around its hips is a skirt.
    worn: bool,
    /// How high the water stands in it, and what is not drawn of the duck: all that is lower than this.
    full: f32,
    cut: f32,
    ripple: f32,
    lump: Option<Lump>,
    /// It has hit its head, and runs down there: so much of that is over (0 to 1).
    cap: f32,
    poked: bool,

    sponge: Sponge,
    /// Where it is, how it is turned, how flat it is pressed, how large it is; and where the duck holds it.
    bar: (Vec3, f32, f32, f32),
    held: Vec3,
    /// For so long it has not been seen any more.
    missed: f32,

    /// Somebody's hand: where it is on the stage, how far it has gone since the last step, how long it has been still. The press: where it
    /// began, for how long, whether it has gone further than a click.
    hand: Option<Vec2>,
    moved: Vec2,
    still: f32,
    press: Option<(Vec2, f32, bool)>,
    /// How long it is since they have rubbed it, and where on it that was. And since when it has been getting the rest of its foam by itself.
    rest: f32,
    place: Vec2,
    fills: Option<f32>,
    /// What was last asked about was on the duck, and not beside it.
    on_it: Cell<bool>,
    /// They have put the sponge down: it does not come to them by itself any more. They have rubbed it at least once.
    put: bool,
    /// They have pinched the duck, and that hand is still there: it wants that, and not the sponge.
    pinches: bool,
    hands: bool,
    touch: bool,
    away: f32,
    /// Fingers draw at it (1), or have let go so long ago that nothing of that is left (0).
    drawn: f32,

    on: Option<Figure>,
    off: Option<Figure>,
    askew: Wob,
    suds: f32,
    /// How far they have rubbed since the last bubble, and since the last sound; which way; and how it gives.
    path: f32,
    noise: f32,
    way: Vec2,
    turn: bool,
    push: Vec2,
    /// Around which place their hand goes to and fro: the middle between where it has turned back the last two times. The last of those
    /// two, and how far it has gone since then.
    mid: Vec2,
    turned: Vec2,
    since: f32,
    /// Where they rub instead: who that would be, and how far they have rubbed there.
    elsewhere: (usize, f32),
    /// How far they have rubbed for those who had to go before they were complete.
    lost: f32,
    /// Bubbles that stick where people have rubbed: on which dot of its skin, how large, for how long.
    loose: [Option<(Dot, f32, f32)>; LOOSE],
    next: usize,
    soaps: Vec<Soap>,
    /// Its tuft sticks to its forehead.
    wet: f32,
    /// What its wings hold on to just now.
    reach: [Reach; 2],
    /// For so long it has been rubbing itself on the sponge in their hand (`LEANS`: not at all).
    leans: f32,
    tale: ends::Tale,
    boat: small::Boat,
    heaps: RefCell<[Heap; 4]>,
    pose: Pose,
    gone: f32,
}
const LOOSE: usize = 8;

impl Bath {
    #[optimize(size)]
    pub fn new(with: &str) -> Self {
        Bath {
            both: Both::new("bath", with), at: At::Fetch, u: 0.0, dt: 0.0, t: 0.0, begun: false, over: false, old: None, side: 1.0, hops: 0.0,
            knows: false, long: true, rubbed: 0.0, turns: 0, king: false, slipped: false, crowned: false, wait: Wait::new(false), shown: 0,
            tub: Tub::new(TUB), skirt: OnceCell::new(), vat: Vat { size: 0.0, ..Vat::comes(1.0, 0.0) }, worn: false, full: 0.0, cut: f32::MIN, ripple: 9.0, lump: None, cap: 0.0, poked: false,
            sponge: Sponge::Gone, bar: (BRIM.0, BRIM.1, 0.0, 0.0), held: Vec3::ZERO, missed: 9.0,
            hand: None, moved: Vec2::ZERO, still: 9.0, press: None, rest: 9.0, place: Vec2::ZERO, fills: None, on_it: Cell::new(false), put: false, pinches: false, hands: false, touch: false, away: 0.0, drawn: 0.0,
            on: None, off: None, askew: Wob::default(), suds: 0.0, path: 0.0, noise: 0.0, way: Vec2::X, turn: false, push: Vec2::ZERO, mid: Vec2::ZERO, turned: Vec2::ZERO, since: 0.0, elsewhere: (0, 0.0), lost: 0.0,
            loose: Default::default(), next: 0, soaps: Vec::new(), wet: 0.0, reach: Default::default(), leans: LEANS, tale: ends::Tale::default(), boat: small::Boat::default(), heaps: RefCell::default(), pose: Pose::default(), gone: 0.0,
        }
    }
    fn go(&mut self, at: At, glides: f32) {
        (self.at, self.u) = (at, 0.0);
        self.old = (glides > 0.0).then_some((self.pose, glides));
    }
    /// The same, and what it has just said belongs to what was before that.
    fn turns_to(&mut self, c: &mut Ctx, at: At, glides: f32) {
        c.bubble.hush_read();
        self.go(at, glides);
    }
    /// True in the one step in which its own clock passes this.
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.knows = past.times >= 2;
        self.wait = Wait::new(self.knows);
        // The first time the water always leaves; later once in four times.
        self.long = self.both.pick(c, "bath.water", &["stays", "stays again", "stays there", "flies"]) == 3 || past.times == 0;
        self.side = c.side(1.7, 1.2);
        self.hops = makes_room(c, [REACHES; 2]);
        // It has talked back with the tub: that is still there.
        match aside::left(c) {
            Some((aside::Way::Hangs, vat, ..)) => {
                (self.vat, self.long) = (vat, true);
                self.go(At::Jump, 0.0);
                self.u = LANDS - 0.02;
            }
            Some((_, vat, lid, knocked)) => {
                // (Whoever has found that out need not be told.)
                c.memory.knows |= if knocked { Memory::KNOCKED } else { 0 };
                self.vat = vat;
                self.old = None;
                (self.tale.from, self.tale.lid) = (Some(vat), lid);
                (self.tale.knocked, self.tale.told) = (knocked, c.bubble.words().is_some());
            }
            None => {}
        }
    }

    // ---- in and under the water ----

    /// How it sits in there: a little lower, its wings on the brim.
    fn sits(p: &mut Pose, t: f32) {
        p.squash *= 0.95 + 0.008 * osc(t, 0.32);
        wings(p, 0.9, 0.6);
        p.hips.x += 0.012 * osc(t, 0.21);
    }

    #[optimize(size)]
    fn fetches(&mut self, c: &mut Ctx) {
        if aside::answers(self, c) {
            return;
        }
        let (t, s) = (self.u, self.side);
        const COMES: [f32; 2] = [0.22, 0.95];
        let k = part(COMES[0], COMES[1], t);
        self.vat = match self.tale.from {
            // It turns the one it has had on its head over, and puts it before it.
            Some(v) => {
                let k = smooth(0.0, 0.42, t);
                // (High enough over its beak.)
                let over = v.tip > 1.0;
                Vat { at: v.at.lerp(Vat::AHEAD.at, k) + Vec3::Y * if over { 1.0 } else { 0.55 } * bump(k), tip: lerp(v.tip, if over { TAU } else { 0.0 }, k), lean: v.lean * (1.0 - k), turn: 0.0, size: 1.0 }
            }
            None => Vat { size: if k > 0.0 { Vat::comes(s, k).size } else { 0.0 }, ..Vat::comes(s, k) },
        };
        let lands = if self.tale.from.is_some() { 0.42 } else { COMES[1] };
        self.full = WATER * smooth(lands - 0.05, lands + 0.16, t);
        c.walk.x += self.hops * self.dt / lands * if t < lands { 1.0 } else { 0.0 };
        let p = &mut *c.pose;
        // It reaches behind itself, leans into it, and looks at them: this is going to be good.
        let pulls = hold(t, lands, 0.14, 0.18);
        // (With the tub on its head it has just pulled a face, and goes straight from that to this one.)
        face(p, &mien::SMUG, 0.2 * s, 0.05, if self.tale.from.is_some() { 1.0 } else { smooth(0.0, 0.12, t) });
        p.yaw = -0.45 * s * pulls;
        p.head.y = 0.35 * s * pulls;
        p.squash *= 1.0 - 0.07 * hold(t, 0.30, 0.10, 0.12);
        let near = (s < 0.0) as usize;
        p.wing[near].raise += lerp(0.7, 1.0, k) * pulls;
        p.wing[near].swing += lerp(-0.9, 0.9, k) * pulls;
        p.lean.z += 0.10 * s * pulls;
        p.hips.x -= 0.06 * s * pulls;
        p.at.y += 0.07 * bump(part(0.0, 0.20, t - lands));
        if self.now(COMES[0]) && self.tale.from.is_none() {
            c.sound(Sound::Slide, 0.85, 0.6);
        }
        if self.now(lands) {
            c.sound(Sound::Thud, 0.9, 0.7);
            c.sound(Sound::Plop, 0.7, 0.4);
            c.soft.bounce(-1.6);
            self.ripple = 0.0;
            for x in [-0.5, 0.1, 0.6] {
                c.fx.drop(vec2(x, 0.42), 0.30, c.rng);
            }
        }
        // (Whoever had to knock has just heard something from it.)
        if self.now(lands + 0.18) && !(self.knows && !self.long) && self.tale.out.is_none() {
            self.both.say(c, "ready");
        }
        let on = lands + if self.knows && !self.long { 0.10 } else { 0.42 };
        if t > on {
            self.go(if self.knows && !self.long { At::Jump } else { At::Toe }, 0.12);
        }
    }

    /// One toe, and only the tip of it.
    #[optimize(size)]
    fn tries(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.vat = Vat::AHEAD;
        let up = hold(t, 1.42, 0.22, 0.16);
        let dips = hold(t - 0.34, 0.22, 0.10, 0.05);
        let shakes = hold(t - 0.62, 0.62, 0.05, 0.16);
        let p = &mut *c.pose;
        p.foot[0].at += vec3(-0.12, 0.54 - 0.17 * dips + 0.12 * shakes, -0.62) * up;
        p.foot[0].pitch += (-0.30 - 0.25 * dips + 0.95 * shakes) * up;
        p.foot[0].yaw += (0.45 * osc(t - 0.62, 4.8) * shakes) * up;
        p.foot[0].at.x += 0.07 * osc(t - 0.62, 4.8) * shakes;
        p.roll += 0.06 * up;
        p.hips.x -= 0.07 * up;
        p.head.x -= 0.30 * hold(t, 0.62, 0.16, 0.06);
        face(p, &mien::CURIOUS, 0.1, -0.9, hold(t, 0.62, 0.12, 0.05));
        mien::TICKLED.shut().on(p, hold(t - 0.57, 0.72, 0.04, 0.10));
        p.squash *= 1.0 + 0.07 * shakes;
        wings(p, 0.55 * up + 0.5 * shakes, -0.1 * up);
        // It looks at them; it shuts its beak tight; so be it.
        face(p, &mien::KEEN, 0.0, 0.0, smooth(1.32, 1.42, t));
        if self.now(0.42) {
            c.sound(Sound::Plop, 1.5, 0.5);
            self.ripple = 0.0;
        }
        if self.now(0.60) {
            c.sound(Sound::Squeak, 1.3, 0.5);
            c.soft.bounce(1.2);
        }
        for (i, at) in [0.72, 0.92, 1.12].into_iter().enumerate() {
            if self.now(at) {
                c.sound(Sound::Flap, 1.6 + 0.1 * i as f32, 0.25);
                c.fx.drop(vec2(0.16 * [1.0, -1.2, 1.1][i], 0.45), 0.05, c.rng);
            }
        }
        if t > 1.52 {
            self.go(At::Jump, 0.10);
        }
    }

    #[optimize(size)]
    fn jumps(&mut self, c: &mut Ctx) {
        let t = self.u;
        let k = part(OFF, LANDS, t);
        let p = &mut *c.pose;
        p.squash *= 1.0 - 0.17 * hold(t, OFF + 0.05, 0.12, 0.06) + 0.13 * bump(k);
        p.at.y = 4.0 * 1.02 * k * (1.0 - k);
        mien::TICKLED.shut().on(p, hold(t, LANDS + 0.10, 0.06, 0.05));
        wings(p, 1.35 * bump(k.powf(0.7)), 0.2);
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.10 * m, 0.05, -0.1) * bump(k);
            f.pitch += 0.5 * bump(k);
        }
        if t < LANDS {
            // The tub is under it before it comes down.
            self.vat = Vat { at: Vat::AHEAD.at * (1.0 - smooth(0.16, 0.78, k)), ..self.vat };
            self.cut = if k > 0.5 && p.at.y < CUT { CUT } else { f32::MIN };
        } else {
            self.vat = Vat::HERE;
            self.cut = CUT;
            Self::sits(p, t);
            p.squash *= 1.0 - 0.16 * hold(t - LANDS, 0.26, 0.03, 0.2);
        }
        if self.now(0.04) {
            c.sound(Sound::Stretch, 0.8, 0.3);
        }
        if self.now(OFF) {
            c.sound(Sound::Whoosh, 1.1, 0.5);
        }
        if self.now(LANDS) {
            c.sound(Sound::Plop, 0.55, 1.0);
            c.sound(Sound::Burst, 0.9, if self.long { 0.8 } else { 0.4 });
            c.soft.bounce(-3.0);
            self.ripple = 0.0;
            self.splash(c, if self.long { 6 } else { 9 });
            if self.long {
                self.full = 0.0;
                self.lump = Some(Lump { at: vec3(0.0, 0.5, -0.75), half: vec2(0.45, 0.275), t: 0.0, wild: 2.2 });
            } else {
                self.suds = 0.25;
                self.wet = 1.0;
            }
        }
        if let Some(l) = &mut self.lump {
            let up = smooth(LANDS, LANDS + 0.42, t);
            l.at = vec3(0.0, lerp(0.5, HANGS, back_out(up)), lerp(-0.75, 0.0, up));
        }
        if t > LANDS + 0.36 {
            if self.long {
                self.go(At::Where, 0.15);
            } else {
                self.opens();
            }
        }
    }
    /// From now on people may rub it.
    fn opens(&mut self) {
        (self.sponge, self.bar) = (Sponge::Brim, (BRIM.0 - Vec3::Y * 0.35, BRIM.1, 0.0, 0.0));
        self.go(At::Rub, 0.2);
    }

    /// Where is all the water?
    #[optimize(size)]
    fn seeks(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        let l = self.lump.get_or_insert(Lump { at: vec3(0.0, HANGS, 0.0), half: vec2(0.45, 0.275), t: 0.0, wild: 1.0 });
        // It trembles the more the nearer a hand comes: one touch, and there it is.
        let near = self.hand.map_or(0.0, |p| smooth(1.1, 0.4, p.distance(l.at.truncate())));
        glide(&mut l.wild, 1.0 + 1.2 * near + 1.4 * smooth(LOOKS, LOOKS + 0.6, t), 0.12, self.dt);
        l.at = vec3(0.02 * osc(t, 0.7), HANGS + 0.03 * osc(t, 0.9) - 0.10 * smooth(LOOKS + 0.2, DROPS, t), 0.0);
        let p = &mut *c.pose;
        Self::sits(p, t);
        // It has shut its eyes, and nothing comes. One eye; to the left, to the right, under itself.
        mien::TICKLED.shut().on(p, 1.0 - smooth(0.30, 0.38, t));
        let one = hold(t - 0.30, 0.34, 0.06, 0.06);
        face(p, &mien::SURPRISED.shut(), 0.0, 0.0, one);
        let look = k!(t; 0.62 0.0, 0.76 -1.0, 1.12 -1.0, 1.30 1.0, 1.66 1.0, 1.82 0.0);
        let down = hold(t - 1.72, 0.52, 0.12, 0.12);
        face(p, &mien::CURIOUS, look, -0.2 - 0.8 * down, hold(t - 0.62, DROPS - 0.62, 0.08, 0.05));
        p.head.y += 0.42 * look;
        p.yaw += 0.16 * look;
        p.head.x -= 0.34 * down;
        p.crane.y += 0.05 * down;
        let asks = hold(t - 2.14, 0.74, 0.10, 0.08);
        face(p, &mien::SPEECHLESS, 0.0, 0.0, asks);
        p.head.z += 0.16 * asks;
        p.wing.iter_mut().for_each(|w| w.raise += 0.30 * asks);
        // One drop. And then it looks up, eyes first.
        let hit = hold(t - LOOKS, 0.30, 0.03, 0.12);
        p.squash *= 1.0 - 0.05 * hit;
        face(p, &mien::SURPRISED.shut(), 0.0, 1.0, smooth(LOOKS + 0.02, LOOKS + 0.10, t));
        p.head.x += 0.36 * smooth(LOOKS + 0.34, LOOKS + 0.62, t);
        self.wet = self.wet.max(0.5 * smooth(LOOKS, LOOKS + 0.06, t));
        if self.now(2.18) {
            self.both.say(c, "where");
        }
        if self.now(LOOKS - 0.26) {
            c.fx.drop(vec2(0.02, HANGS - 0.30), 1.80, c.rng);
        }
        if self.now(LOOKS) {
            c.sound(Sound::Plop, 1.9, 0.5);
            c.soft.kick(Node::Tuft, vec3(1.5, -2.0, 0.0));
        }
        if self.poked || t > DROPS {
            if self.poked {
                c.sound(Sound::Pop, 0.8, 0.5);
            }
            self.go(At::Falls, 0.10);
        }
    }
    /// There it is.
    #[optimize(size)]
    fn falls(&mut self, c: &mut Ctx) {
        let t = self.u;
        const HITS: f32 = 0.20;
        // It hits its head, lies on that like a cap for a moment, and runs down on both sides.
        const CAP: f32 = 0.20;
        self.cap = part(0.0, CAP, t - HITS);
        if let Some(l) = &mut self.lump {
            // (Down from wherever it hung.)
            let (k, was) = (part(0.0, HITS, t), part(0.0, HITS, t - self.dt));
            l.at.y = lerp(l.at.y, HANGS - 0.62, ((k * k - was * was) / (1.0 - was * was).max(1e-3)).min(1.0));
            l.half = vec2(lerp(0.45, 0.42, k), lerp(0.275, 0.33, k));
            if self.cap > 0.0 {
                let flat = smooth(0.0, 0.35, self.cap);
                l.half = vec2(lerp(0.50, 0.92, flat), lerp(0.24, 0.12, flat)) * (1.0 - 0.8 * smooth(0.55, 1.0, self.cap));
                l.wild = 2.2;
            }
        }
        if self.cap >= 1.0 {
            self.lump = None;
        }
        // (Drops need a moment until they are seen: they are on their way when it hits.)
        if self.now(HITS - 0.10) {
            for x in [-0.62, -0.38, 0.40, 0.66] {
                c.fx.drop(vec2(x, 1.78 - 0.35 * x * x), 0.03, c.rng);
            }
        }
        let p = &mut *c.pose;
        Self::sits(p, t);
        face(p, &mien::SURPRISED.shut(), 0.0, 1.0, 1.0 - smooth(HITS, HITS + 0.03, t));
        p.head.x += 0.30 * (1.0 - smooth(HITS, HITS + 0.08, t));
        let after = t - HITS;
        p.squash *= 1.0 - 0.20 * hold(after, 0.40, 0.03, 0.30);
        mien::TICKLED.shut().on(p, hold(after + 0.01, 0.22, 0.02, 0.05));
        // So be it. For one second nothing moves but a bubble that comes out of its beak.
        mien::RESIGNED.on(p, smooth(0.18, 0.26, after));
        p.head.x -= 0.06 * smooth(0.2, 0.5, after);
        p.life *= 1.0 - 0.6 * hold(after, 1.4, 0.2, 0.2);
        p.curious *= 1.0 - hold(after, 1.4, 0.2, 0.2);
        if self.now(HITS) {
            c.sound(Sound::Burst, 0.7, 1.0);
            c.sound(Sound::Plop, 0.5, 1.0);
            c.sound(Sound::SquishIn, 0.8, 0.5);
            c.soft.bounce(-3.5);
            c.soft.shake(vec3(0.0, -1.2, 0.0));
            (self.ripple, self.wet) = (0.0, 1.0);
            self.splash(c, 8);
            self.suds = 0.25;
        }
        self.full = WATER * smooth(HITS, HITS + 0.10, t);
        if self.now(HITS + 0.62) {
            self.soap(vec2(0.20, 0.98), vec2(0.10, 0.05), 0.085, 0.80);
        }
        if self.now(HITS + 1.42) {
            c.sound(Sound::Pop, 1.9, 0.4);
        }
        face(p_of(c), &mien::SPEECHLESS, 0.0, 0.0, hold(t - HITS - 1.42, 0.5, 0.06, 0.1));
        if t > HITS + 1.62 {
            self.opens();
        }
    }
    /// So many drops fly out to both sides.
    #[optimize(size)]
    fn splash(&mut self, c: &mut Ctx, n: usize) {
        for i in 0..n {
            let x = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            c.fx.drop(vec2(1.05 * x, 0.55 + 0.35 * (1.0 - x * x) * c.rng.unit()), 0.03, c.rng);
        }
    }

    // ---- the hand ----

    /// Does foam come now where people rub it?
    fn open(&self) -> bool {
        matches!(self.at, At::Rub | At::Plays(_) | At::Slip(1..) | At::Sheds | At::Crown | At::Solo)
    }
    /// It goes under, or it dives: there is nothing to rub, but the sponge is still there, and whoever has that keeps it.
    fn under(&self) -> bool {
        matches!(self.at, At::Slip(0) | At::Dive)
    }
    /// All of it is under, for so long that people can pull at its tuft.
    fn tufted(&self) -> bool {
        self.at == At::Slip(0) && self.u > 0.35 + 0.62 && self.u < 0.35 + UP && self.tale.pulled.is_none()
    }
    /// How far a place of the stage is from it, as it is seen (duck units; below 0: on it).
    fn off_it(&self, at: Vec2) -> f32 {
        let (mid, r) = (vec2(self.pose.at.x, 0.93 * self.pose.squash + self.pose.at.y.max(-0.6)), vec2(0.88, 0.95));
        let q = (at - mid) / r;
        (q.length() - 1.0) * r.min_element()
    }
    /// The place in space on it that is seen there, a little before its skin.
    #[optimize(size)]
    fn front(&self, at: Vec2) -> Vec3 {
        let q = (at - vec2(self.pose.at.x, 0.93 * self.pose.squash)) / vec2(0.90, 0.97);
        // (What is on its head already does not hide it either.)
        let z = (0.80 * (1.0 - q.length_squared()).max(0.0).sqrt() + 0.12).max(0.72);
        vec3(at.x, at.y + 0.10 * z, z)
    }
    #[optimize(size)]
    fn hand(&mut self, c: &mut Ctx) {
        let px = c.area.scale / c.unit;
        let touch = c.means == Means::Touch;
        self.touch = touch;
        self.rest += self.dt;
        let (mut click, mut comes) = (false, false);
        for t in c.touches {
            match *t {
                Touch::Down(p) => {
                    self.press = Some((p, 0.0, false));
                    self.hand = Some(p);
                    self.moved = Vec2::ZERO;
                    comes = true;
                    if let Some(l) = self.lump.filter(|_| self.at == At::Where) {
                        self.poked |= p.distance(l.at.truncate()) < 0.62;
                    }
                    if self.tufted() && !(self.bar.3 > 0.3 && p.distance(seen(self.bar.0)) < GRASP) {
                        self.tale.grip = Some(p);
                        c.sound(Sound::SquishIn, 1.4, 0.4);
                    }
                }
                Touch::Move(p) => {
                    if let Some((from, _, far)) = &mut self.press {
                        *far |= p.distance(*from) > STILL * px;
                    }
                }
                Touch::Up(_) => {
                    if let Some((_, long, far)) = self.press.take() {
                        click = !far && long < CLICK;
                    }
                }
                _ => {}
            }
        }
        if let Some(q) = &mut self.press {
            q.1 += c.dt;
        }
        let was = self.hand;
        let point = c.hand.pointer.map(|p| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit);
        // (A finger is only there while it is down.)
        self.hand = c.touches.iter().rev().find_map(|t| match t { Touch::Move(p) | Touch::Down(p) => Some(*p), _ => None }).or(point).filter(|_| !touch || self.press.is_some());
        self.moved = match (was, self.hand) {
            (Some(a), Some(b)) => (b - a).clamp_length_max(0.45),
            _ => Vec2::ZERO,
        };
        self.still = if comes || self.moved.length() > 0.004 { 0.0 } else { self.still + c.dt };
        let near = self.hand.map_or(9.0, |p| self.off_it(p));
        // (Where it sits, and not where it is: on its way home from a hand it is still under that.)
        let over = |at: Vec3| self.hand.is_some_and(|p| p.distance(seen(at)) < GRASP);
        let pressed = comes && over(self.bar.0);
        self.pinches = c.hand.hold.is_some() || self.pinches && near < 1.0;
        self.drawn = (self.drawn + if c.hand.hold.is_some() { c.dt / 0.05 } else { -c.dt }).clamp(0.0, 1.0);
        match self.sponge {
            Sponge::Brim | Sponge::Shows(_) | Sponge::Duck if self.open() || self.under() => {
                // It comes to their hand by itself as soon as that moves; only when they have put it down it waits to be taken. So it does
                // while the duck is under water, or has it: pressed, it is theirs whatever the duck is doing. (Fingers that are closed on
                // the duck have no room for it, wherever they draw that.)
                let follows = self.open() && self.sponge != Sponge::Duck && !self.put && c.hand.hold.is_none();
                if pressed || follows && self.still == 0.0 && (over(BRIM.0) || !self.pinches && near < CLOSE[touch as usize]) {
                    (self.sponge, self.put, self.away) = (Sponge::Hand, false, 0.0);
                    // (That was the click that has taken it.)
                    if let Some(q) = &mut self.press {
                        q.2 = true;
                    }
                    c.sound(Sound::Squeak, 1.5, 0.3);
                }
            }
            Sponge::Hand => {
                // (A hand that rests beside it does not want to rub it any more.)
                let there = near < if self.still > 1.0 { CLOSE[touch as usize] + 0.08 } else { 1.0 };
                self.away = if there && (!touch || self.press.is_some()) { 0.0 } else { self.away + c.dt };
                // (While it rubs itself on the sponge that has to stay where the hand is.)
                let rests = self.still > RESTS[(self.at != At::Rub) as usize] && self.leans >= LEANS && (touch || self.press.is_none());
                // (Once all of the duck is under water the hand is free for its tuft; but whoever holds on to the sponge has that.)
                let free = !self.open() && (!self.under() || self.press.is_none() && self.pose.at.y < -0.60);
                if click && !touch || self.away > if touch { 0.9 } else { 0.35 } || rests || free {
                    self.put = click && !touch;
                    self.sponge = Sponge::Brim;
                    c.sound(Sound::Plop, 1.4, 0.25);
                }
            }
            _ => {}
        }
        let rubs = self.sponge == Sponge::Hand && self.open() && near < CLOSE[touch as usize];
        let far = if rubs { self.moved.length() } else { 0.0 };
        if far > 0.0 {
            self.rub(c, far);
        }
        // It gives that way, and comes back softly.
        let goal = if far > 0.0 { (self.moved / self.dt.max(1e-3) * 0.35).clamp_length_max(1.0) } else { Vec2::ZERO };
        glide(&mut self.push.x, goal.x, 0.07, c.dt);
        glide(&mut self.push.y, goal.y, 0.07, c.dt);
        self.bars(c, near, far);
    }

    /// People have rubbed it so far in this step.
    #[optimize(size)]
    fn rub(&mut self, c: &mut Ctx, far: f32) {
        let Some(at) = self.hand else { return };
        let at = if c.means == Means::Touch { at + Vec2::Y * LIFTED * 0.6 } else { at };
        if !self.hands || self.on.is_none() || self.rest > 1.2 {
            (self.mid, self.turned, self.since) = (at, at, 0.0);
        } else if self.place.distance(at) > far + SHAKY {
            // (A finger has been lifted: that is where it has turned back, and here again.)
            self.turns_back(self.place);
            self.turns_back(at);
        }
        self.hands = true;
        (self.rest, self.place) = (0.0, at);
        // To and fro, it squeaks one way and the other.
        self.noise += far;
        let back = self.moved.dot(self.way) < 0.0;
        if back {
            self.way = self.moved.normalize_or(Vec2::X);
        } else {
            self.way = (self.way * 0.8 + self.moved.normalize_or_zero() * 0.2).normalize_or(self.way);
        }
        if back && self.noise > 0.22 || self.noise > 0.75 {
            self.noise = 0.0;
            self.turn = !self.turn;
            let pitch = 1.0 + 0.10 * at.y + c.rng.range(-0.05, 0.05);
            c.sound(if self.turn { Sound::SquishIn } else { Sound::SquishOut }, pitch, 0.34);
        }
        let node = if at.y < 0.85 { Node::Belly } else if at.y > 1.55 { Node::Head } else if at.x > 0.25 { Node::CheekL } else if at.x < -0.25 { Node::CheekR } else { Node::Head };
        c.soft.kick(node, (self.moved * 3.2).extend(0.0));
        self.path += far;
        while self.path > ONE {
            self.path -= ONE;
            self.bubble(c, at);
        }
        self.since += far;
        if back && self.since > SHAKY || self.since > ROUND {
            self.turns_back(at);
        }
        // Who it is, is where they rub. (But first people want to see who that has been.)
        if matches!(self.at, At::Slip(_)) || matches!(self.at, At::Plays(_)) && self.u < 1.0 {
            return;
        }
        // That is around the middle of where the hand goes to and fro: people go across its whole face, and mean neither one cheek nor the
        // other. (And a hand that only passes on its way out has not turned back anywhere: it takes nothing along.)
        let step = self.both.past(c).step;
        let there = |d: Vec2| who::there(self.mid + d * EDGE, self.pose.squash, step);
        let still = self.on.map(|f| f.who).filter(|who| [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].iter().any(|d| there(*d) == *who));
        let who = still.unwrap_or(there(Vec2::ZERO));
        let quick = 1.0 + self.lost / LOST;
        match &mut self.on {
            Some(f) if f.who == who => {
                f.goal = (f.goal + quick * far / FULL).min(1.0);
                self.elsewhere.1 = (self.elsewhere.1 - far).max(0.0);
                if f.done {
                    self.askew.v += 1.2 * self.moved.x;
                }
            }
            Some(f) => {
                let (goal, done) = (f.goal, f.done);
                self.elsewhere = (who, far + if self.elsewhere.0 == who { self.elsewhere.1 } else { 0.0 });
                if self.elsewhere.1 > OTHER {
                    let moves = if done || goal >= LITTLE { 0.0 } else { goal };
                    self.lost += if done { 0.0 } else { (goal - moves) * FULL / quick };
                    self.becomes(who, moves + self.elsewhere.1 / FULL);
                    self.elsewhere.1 = 0.0;
                    c.bubble.hush_read();
                    c.sound(Sound::Slide, 1.5, 0.35);
                }
            }
            None => self.becomes(who, far / FULL),
        }
    }
    /// The hand that rubs it turns back here.
    fn turns_back(&mut self, at: Vec2) {
        (self.mid, self.turned, self.since) = ((self.turned + at) * 0.5, at, 0.0);
    }
    /// From now on the foam makes that one of it. Whoever it was before slides off.
    fn becomes(&mut self, who: usize, goal: f32) {
        self.off = self.on.take().or(self.off.take());
        self.on = Some(Figure { goal, ..Figure::new(who) });
        self.fills = None;
    }
    /// One more in the air: there, that fast, so large, for so many seconds.
    #[inline(never)]
    fn soap(&mut self, at: Vec2, v: Vec2, r: f32, long: f32) {
        self.soaps.push(Soap { at, v, r, t: 0.0, long });
    }
    /// One more bubble, where they rub.
    #[optimize(size)]
    fn bubble(&mut self, c: &mut Ctx, at: Vec2) {
        if let Some(dot) = c.skin.dot(at) {
            // None sticks on an eye: it has to see what they are doing there.
            let p = c.skin.rig.lies(&dot);
            if vec2(p.x.abs() - look::EYE[0], p.y - look::EYE[1]).length() > 0.22 {
                self.loose[self.next] = Some((dot, c.rng.range(0.055, 0.10), 0.0));
                self.next = (self.next + 1) % LOOSE;
            }
        }
        self.suds = (self.suds + 0.02).min(1.0);
        c.fx.pop(if c.rng.chance(0.5) { Bit::Crumb(0xF4FBFD) } else { Bit::Drop }, at + Vec2::Y * 0.05, c.rng);
        if c.rng.chance(0.35) && self.soaps.len() < 5 {
            let r = c.rng.range(0.05, 0.10);
            let v = vec2(c.rng.range(-0.25, 0.25), c.rng.range(0.35, 0.6));
            self.soap(at, v, r, c.rng.range(0.9, 1.6));
        }
    }

    /// Where the sponge sits: before a mane, which hangs over the brim there. (What is nearer to us is lower in the picture.)
    fn home(&self) -> Vec3 {
        let mane = self.on.map_or(0.0, |f| if f.who == who::MANE { smooth(0.3, 0.8, f.grown) } else { 0.0 });
        BRIM.0 + vec3(0.04, 0.036, 0.36) * mane
    }
    /// Where the sponge shows how it goes: there where they have begun, or else on its chin.
    fn begun_at(&self) -> Vec2 {
        let side = if self.place.x < 0.0 { -1.0 } else { 1.0 };
        match self.on.map(|f| f.who) {
            Some(who::MANE) => vec2(0.70 * side, 1.15),
            Some(who::EARS) => vec2(0.44 * side, 1.66),
            Some(who::HAT) => vec2(0.0, 1.66),
            Some(who::TRUNK) => vec2(0.0, 1.12),
            Some(who::PEARLS | who::NOBODY) => vec2(0.0, 0.70),
            _ => vec2(0.0, 0.83),
        }
    }
    /// Where the sponge is.
    #[optimize(size)]
    fn bars(&mut self, c: &mut Ctx, near: f32, far: f32) {
        let touch = c.means == Means::Touch;
        let home = self.home();
        // On its way home it goes down before the brim, and not across its eyes or through the wood.
        let back = smooth(0.15, 0.70, self.bar.0.distance(home));
        let (mut goal, mut turn, mut press, mut half) = (home + vec3(0.10, -0.06, 0.24) * back, BRIM.1, 0.0, 0.05);
        let there = if self.sponge == Sponge::Gone { 0.0 } else { 1.0 };
        match self.sponge {
            Sponge::Hand => {
                if let Some(p) = self.hand {
                    // (From a hand that runs away with it, it falls behind: it would not be drawn any more where that goes.)
                    let mid = vec2(0.0, 0.9);
                    let out = p + Vec2::Y * if touch { LIFTED } else { 0.0 } - mid;
                    let along = out.clamp_length_max(ALONG[0]);
                    goal = self.front(mid + along + crate::hand::give(out - along, ALONG[1]));
                    half = 0.018;
                    turn = -0.35 * goal.x - 0.25 * self.push.x;
                    press = if near > 0.12 || !self.open() { 0.0 } else if far > 0.0 || self.press.is_some() { 1.0 } else { 0.45 };
                }
            }
            Sponge::Shows(t) => {
                // There, to and fro twice, and home again.
                let on = hold(t, SHOWS, 0.28, 0.25);
                let rubs = hold(t - 0.26, 0.86, 0.08, 0.10);
                let hops = 0.25 * (bump(part(0.0, 0.28, t)) + bump(part(SHOWS - 0.25, SHOWS, t)));
                let p = self.begun_at() + vec2(0.24 * osc(t - 0.26, 2.35), 0.02 * osc(t, 4.7));
                goal = home.lerp(self.front(p), on) + Vec3::Y * hops;
                (turn, press, half) = (BRIM.1 * (1.0 - on), 0.9 * rubs, 0.012);
                match self.shows() {
                    // From its chin it slips up, right into its beak.
                    1 => goal += vec3(0.0, 0.24, 0.10) * smooth(0.55, 0.70, t) * on,
                    // It hops to where they are, as far as it gets, and bows; and back.
                    2 => {
                        let to = self.hand.unwrap_or(vec2(1.9, 0.9)) - home.truncate();
                        let far = to.clamp_length_max(0.50).extend(0.15) * hold(t, SHOWS, 0.55, 0.30);
                        goal = home + far + Vec3::Y * 0.17 * bump((t / SHOWS * 5.0).fract());
                        goal.x = goal.x.max(0.24 - c.free(-1.0)).min((c.free(1.0) - 0.24).max(0.0));
                        (turn, press) = (BRIM.1 + 0.30 * osc(t, 1.9), 0.0);
                    }
                    _ => {}
                }
            }
            // It would like to: half a step to the duck, and back.
            Sponge::Brim if self.at == At::Rub && !self.hands && self.shown == 0 => {
                let k = hold(self.u - WINKS, 0.75, 0.18, 0.20);
                goal += vec3(-0.17, 0.05, 0.06) * k + Vec3::Y * 0.10 * bump((k * 2.0).fract()) * k;
                turn -= 0.22 * k;
            }
            // It knows the way to the top of its head, too: up beside that, and not over its eyes.
            Sponge::Brim if self.at == At::Crown => {
                let (k, by) = (0.92 * self.tale.asks, vec3(1.22, 1.30, 0.60));
                goal = home * (1.0 - k) * (1.0 - k) + by * 2.0 * k * (1.0 - k) + self.front(vec2(0.30, 1.66)) * k * k;
                turn -= 0.5 * k;
            }
            Sponge::Duck => (goal, turn, half) = (self.held, 0.0, 0.03),
            _ => {}
        }
        let k = 1.0 - (-self.dt.max(0.5 * c.dt) * std::f32::consts::LN_2 / half).exp();
        // (Any faster than that nobody sees where it goes; only their hand may.)
        let most = if self.sponge == Sponge::Hand { f32::MAX } else { FAST * c.dt };
        self.bar.0 += ((goal - self.bar.0) * k).clamp_length_max(most);
        self.bar.1 += (turn - self.bar.1) * k;
        glide(&mut self.bar.2, press, 0.03, c.dt);
        glide(&mut self.bar.3, there, 0.05, c.dt);
        self.missed = if self.bar.3 > 0.3 { 0.0 } else { self.missed + c.dt };
        if let Sponge::Shows(t) = &mut self.sponge {
            *t += self.dt;
            if *t > SHOWS {
                self.sponge = Sponge::Brim;
            }
        }
    }

    // ---- in the water ----

    /// Which of its three ways to show it the sponge takes. (Once they have begun there is only one: it goes on where they were.)
    fn shows(&self) -> u32 {
        if self.hands || self.shown == 0 { 0 } else { (self.shown - 1) % 3 }
    }
    /// They have stopped, and that looks like somebody already. It shakes its head twice, and all the rest of the foam is there.
    #[optimize(size)]
    fn fills(&mut self, c: &mut Ctx) {
        let theirs = self.hands || self.hand.is_some_and(|p| self.off_it(p) < CLOSE[1]);
        let stopped = theirs && self.rest > STOPS && self.leans >= LEANS && !matches!(self.sponge, Sponge::Shows(_));
        let Some(f) = self.on.as_mut().filter(|f| !f.done) else {
            self.fills = None;
            return;
        };
        if self.fills.is_none() && stopped && f.goal >= NEARLY {
            self.fills = Some(0.0);
            c.sound(Sound::Shake, 1.35, 0.35);
        }
        if let Some(t) = &mut self.fills {
            *t += self.dt;
            f.goal = (f.goal + self.dt * (1.0 - NEARLY) / FILLS).min(1.0);
            let shakes = hold(*t, FILLS + 0.10, 0.04, 0.10);
            let p = &mut *c.pose;
            p.yaw += 0.30 * osc(*t, 4.4) * shakes;
            p.head.y -= 0.26 * osc(*t - 0.04, 4.4) * shakes;
            mien::TICKLED.shut().on(p, shakes);
        }
    }
    /// It sits in the water, and people rub it, or somebody should.
    #[optimize(size)]
    fn rubs(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        self.rubbed += self.dt;
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        let busy = self.still < 0.5 && self.sponge == Sponge::Hand;
        if busy {
            // That is good, and they are not to know it.
            let good = smooth(0.3, 1.6, t);
            mien::BLISS.on(p, 0.9 * good);
            if let Some(Figure { who: who::NOBODY, .. }) = self.on {
                mien::TICKLED.on(p, 1.0);
                p.hips.x += 0.05 * osc(self.t, 3.4);
            }
        } else {
            face(p, &mien::SMUG.strong(0.7), 0.0, 0.05, smooth(0.0, 0.3, t));
        }
        if self.shown == 0 && !self.hands && !busy {
            // That sponge has moved. It has seen that; and now it has not.
            let sees = hold(t - WINKS - 0.12, 0.55, 0.08, 0.08);
            face(p, &mien::SURPRISED.shut(), 0.75, -0.7, sees);
            let not = hold(t - WINKS - 0.70, 0.95, 0.10, 0.15);
            face(p, &mien::SPEECHLESS, -0.8, 0.9, not);
            p.head += vec3(0.10, -0.30, 0.0) * not;
            p.face.purse = p.face.purse.max(0.9 * not);
        }
        if let Sponge::Shows(q) = self.sponge {
            let looks = hold(q, 0.95, 0.10, 0.10);
            match self.shows() {
                // Right into its beak. It spits a bubble out.
                1 => {
                    mien::SQUINT.on(p, hold(q, 0.62, 0.10, 0.06));
                    face(p, &mien::STARTLED.shut(), 0.0, 0.0, hold(q - 0.62, 0.40, 0.04, 0.06));
                    p.cheek = p.cheek.map(|x| x.max(0.9 * hold(q - 0.66, 0.40, 0.08, 0.05)));
                    face(p, &mien::SURPRISED, 0.2, 0.2, smooth(1.02, 1.07, q));
                    if q >= 1.06 && q - self.dt < 1.06 {
                        self.soap(vec2(0.10, 1.03), vec2(0.42, 0.18), 0.10, 1.3);
                        c.sound(Sound::Pop, 1.2, 0.4);
                        c.soft.bounce(-0.8);
                    }
                }
                // It looks at the sponge, and at them. Somebody is wanted over there.
                2 => {
                    face(p, &mien::CURIOUS, 0.8, -0.6, hold(q, 0.72, 0.10, 0.10));
                    p.head.y += 0.22 * hold(q, 0.72, 0.10, 0.12);
                    face(p, &mien::TOUCHED.shut(), 0.0, 0.0, smooth(0.70, 0.82, q));
                }
                // It looks at the sponge, and then at them: see?
                _ => {
                    mien::SQUINT.on(p, looks);
                    face(p, &mien::SMILE, 0.0, 0.0, smooth(0.98, 1.08, q));
                    p.hips.x += 0.05 * osc(q - 0.26, 2.35) * looks;
                }
            }
            // It has foam there before anybody has lifted a finger.
            if q > 0.30 && q < 1.10 && self.shows() < 2 {
                let f = self.on.get_or_insert(Figure::new(who::BEARD));
                f.goal = (f.goal + self.dt * 0.36 / 0.80).min(1.0);
                if (q * 6.0).fract() < ((q - self.dt).max(0.0) * 6.0).fract() {
                    c.sound(if (q * 6.0) as u32 % 2 == 0 { Sound::SquishIn } else { Sound::SquishOut }, 1.1, 0.25);
                }
            }
        }
        if busy {
            self.leans = LEANS;
        }
        if self.leans < LEANS {
            self.leans += self.dt;
            self.leans_on(c);
        }
        // (Whoever pinches it has found something to do, too: the sponge gets out of the way.)
        let held = c.hand.hold.is_some();
        if held && matches!(self.sponge, Sponge::Shows(_)) {
            self.sponge = Sponge::Brim;
        }
        self.fills(c);
        let there = self.hand.is_some_and(|p| self.off_it(p) < CLOSE[self.touch as usize]) && !self.put;
        match self.wait.step(self.dt, busy || held) {
            // Their hand is on it, and does nothing. Then the sponge comes to that, and the duck does the rubbing.
            Some(Nudge::Shows) if there => {
                (self.leans, self.sponge) = (0.0, Sponge::Hand);
                self.shown += 1;
            }
            Some(Nudge::Shows) => {
                self.sponge = Sponge::Shows(0.0);
                self.shown += 1;
            }
            Some(Nudge::Says) => self.both.say(c, "nudge"),
            Some(Nudge::Alone) => {
                self.go(At::Solo, 0.2);
                return;
            }
            None => {}
        }
        // Complete: now it is somebody.
        if let Some(f) = self.on.as_mut().filter(|f| !f.done && f.grown > 0.97) {
            f.done = true;
            let who = f.who;
            self.lost = 0.0;
            self.turns += (who != who::NOBODY) as u32;
            self.king |= who == who::HAT;
            c.sound(Sound::Puff, 1.1, 0.6);
            c.sound(Sound::Pop, 0.9, 0.5);
            c.soft.bounce(-1.6);
            self.both.earn(c, 8.0 + 2.0 * self.turns.min(3) as f32 * self.hands as u32 as f32);
            self.turns_to(c, At::Plays(who), 0.18);
            return;
        }
        // What comes next. Nothing does while the foam has only begun to grow; and it does not take its time when people have stopped, or
        // go on where nothing new can come.
        let half = self.on.is_some_and(|f| !f.done && f.grown > 0.25) && (busy || self.fills.is_some());
        let enough = self.turns > 0 && self.rest > 2.4 && t > 1.2;
        let old = self.on.is_some_and(|f| f.done) && t > if self.slipped { 1.0 } else { 2.2 };
        let [slip, crown] = if self.both.tired() { [99.0, 5.0] } else if self.knows { [5.0, 10.5] } else { [6.0, 12.0] };
        if self.hands && !half {
            if !self.slipped && slip < 99.0 && (self.turns > 0 && (self.rubbed > slip || enough) || old) && t > 0.5 {
                self.slipped = true;
                let k = if self.boat.small { 0 } else { self.both.pick(c, "bath.slip", &SLIPS) };
                self.turns_to(c, At::Slip(k), 0.18);
            } else if self.rubbed > crown || self.turns > 3 || enough || old {
                self.finishes(c);
            }
        } else if self.rubbed > crown + 9.0 {
            self.finishes(c);
        }
    }
    /// Somebody has the sponge, and only holds it there. Then it does the rubbing: it leans over to that, and foam comes.
    #[optimize(size)]
    fn leans_on(&mut self, c: &mut Ctx) {
        let (q, Some(hand)) = (self.leans, self.hand.filter(|_| self.sponge == Sponge::Hand)) else { return };
        let (on, side) = (hold(q, LEANS, 0.22, 0.25), (hand.x / 0.5).clamp(-1.0, 1.0));
        let p = &mut *c.pose;
        mien::BLISS.on(p, on);
        let rubs = osc(q - 0.2, 2.2) * hold(q - 0.2, LEANS - 0.4, 0.05, 0.10);
        p.hips.x += 0.10 * side * on;
        p.crane += vec3(0.07 * side * on, 0.05 * rubs, 0.0);
        p.head.z -= 0.20 * side * on;
        p.squash *= 1.0 + 0.045 * rubs;
        let at = if self.touch { hand + Vec2::Y * LIFTED * 0.6 } else { hand };
        let who = who::there(at, self.pose.squash, self.both.past(c).step);
        if self.on.is_none_or(|f| f.who != who && f.goal < LITTLE) {
            self.becomes(who, 0.0);
        }
        if let Some(f) = self.on.as_mut().filter(|f| f.who == who && !f.done && q > 0.25) {
            f.goal = (f.goal + 0.35 * self.dt).min(0.6);
        }
        for i in 0..4 {
            let when = 0.30 + 0.225 * i as f32;
            if q >= when && q - self.dt < when {
                c.sound(if i % 2 == 0 { Sound::SquishIn } else { Sound::SquishOut }, 1.05, 0.25);
                self.bubble(c, vec2(at.x.clamp(-0.6, 0.6), at.y));
            }
        }
    }
    /// All that is left is the top of its head; and if that has been washed, it is clean.
    #[optimize(size)]
    fn finishes(&mut self, c: &mut Ctx) {
        if self.crowned || self.king {
            self.closes(c);
        } else {
            self.crowned = true;
            if self.sponge == Sponge::Gone {
                (self.sponge, self.bar) = (Sponge::Brim, (BRIM.0 - Vec3::Y * 0.35, BRIM.1, 0.0, 0.0));
            }
            // (Nobody would see its wings behind a mane.)
            self.turns_to(c, if self.on.is_some_and(|f| f.who == who::MANE) { At::Sheds } else { At::Crown }, 0.1);
        }
    }
    #[optimize(size)]
    fn closes(&mut self, c: &mut Ctx) {
        if self.king && self.hands && !self.tale.crowned && self.both.past(c).step >= 4 && ends::takes(self) {
            self.tale.crowned = true;
            ends::goes_home(self);
            self.go(At::Yours, 0.2);
            return;
        }
        self.both.earn(c, 8.0 + 2.0 * self.turns.min(3) as f32 * self.hands as u32 as f32);
        self.both.done(c, self.turns.max(1));
        let how = self.both.ending(c);
        ends::goes_home(self);
        self.turns_to(c, At::End(how), 0.2);
    }

    /// It is somebody now.
    #[optimize(size)]
    fn plays(&mut self, c: &mut Ctx, who: usize) {
        self.cut = CUT;
        let long = who::plays(self, c, who);
        // Whoever goes on rubbing somewhere else does not have to wait for the end of that.
        let other = self.on.is_none_or(|f| f.who != who);
        if self.u > long || other && self.u > 0.4 {
            if self.crowned && self.king {
                self.closes(c);
            } else {
                self.go(At::Rub, 0.2);
                self.wait = Wait::new(self.knows || self.hands || self.shown > 2);
                if !self.hands {
                    self.go(At::Solo, 0.2);
                }
            }
        }
    }

    // ---- what goes wrong ----

    #[optimize(size)]
    fn slips(&mut self, c: &mut Ctx, k: usize) {
        self.cut = CUT;
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        // Its eyes go there first, and its tail stands still.
        let t = self.u - 0.35;
        face(p, &mien::SMUG, [0.0, -0.7, 0.3][k], -0.8, hold(self.u, 0.42, 0.10, 0.06));
        match k {
            0 => self.sinks(c, t),
            1 => {
                // Splish, splash. Somebody is washing very thoroughly here.
                let slaps = hold(t, 2.0, 0.10, 0.15);
                face(p, &mien::SMUG, 0.0, 0.0, slaps);
                for (w, m) in p.wing.iter_mut().zip([0.0, 0.5]) {
                    w.raise += (0.42 * osc(t + 0.17 * m, 3.0)) * slaps;
                    w.swing += 0.25 * slaps;
                }
                p.hips.x += 0.03 * osc(t, 3.0) * slaps;
                p.head.y += 0.18 * osc(t, 0.5) * slaps;
                for i in 0..6 {
                    if self.now(0.35 + 0.10 + 0.33 * i as f32) {
                        c.sound(if i % 2 == 0 { Sound::Plop } else { Sound::Flap }, 1.2 + 0.08 * (i % 3) as f32, 0.45);
                        self.ripple = 0.0;
                        let x = [0.92, -0.92][i % 2];
                        for by in [0.0, 0.12] {
                            c.fx.drop(vec2(x + by, 0.62 + by), 0.05, c.rng);
                        }
                    }
                }
                if self.now(0.35 + 0.55) {
                    self.both.say(c, "splash");
                }
                // One eye: do they believe it?
                mien::WINK.shut().on(p_of(c), hold(t - 1.35, 0.42, 0.08, 0.08));
                if t > 2.45 {
                    self.go(At::Rub, 0.25);
                }
            }
            _ => {
                // Not there! It has nothing on its chin any more, so that people see how serious it is. But its wing is wet.
                if self.now(0.02) {
                    self.washes(c);
                }
                let p = p_of(c);
                let covers = smooth(0.0, 0.20, t);
                let slides = [smooth(1.15, 1.42, t), smooth(1.75, 1.95, t)];
                face(p, &mien::HUFFY.strong(0.8), 0.0, 0.1, hold(t, 1.2, 0.12, 0.10));
                // Both wings lie on its belly. They are wet, and so is that: one after the other slides off.
                for (i, s) in slides.into_iter().enumerate() {
                    let side = [1.0, -1.0][i];
                    let to = vec3(side * lerp(0.17, 0.46, s), lerp(0.71, 0.56, s), lerp(0.90, 0.84, s));
                    self.reach[i] = Reach { to, along: vec3(-0.85 * side, lerp(0.10, -0.60, s), 0.35), out: vec3(0.35 * side, 0.35, 1.0), round: 0.25, grip: covers * (1.0 - smooth(0.7, 1.0, s)) };
                    p.wing[i].raise = lerp(p.wing[i].raise, 0.35, covers * s);
                }
                face(p, &mien::SURPRISED.shut(), 0.5, -0.8, hold(t - 1.20, 0.50, 0.06, 0.08));
                p.head += vec3(-0.18, 0.20, 0.0) * hold(t - 1.20, 0.55, 0.10, 0.12);
                mien::RESIGNED.on(p, hold(t - 1.78, 0.75, 0.08, 0.10));
                if self.now(0.35 + 0.15) {
                    self.both.say(c, "spare");
                    c.sound(Sound::Flap, 1.1, 0.4);
                }
                for at in [1.20, 1.78] {
                    if self.now(0.35 + at) {
                        c.sound(Sound::Slide, 1.6, 0.35);
                        c.fx.drop(vec2(0.5, 0.7), 0.4, c.rng);
                    }
                }
                if t > 2.45 {
                    self.go(At::Rub, 0.25);
                }
            }
        }
    }
    /// Deeper, and deeper. Only its tuft is left. People can pull at that.
    #[optimize(size)]
    fn sinks(&mut self, c: &mut Ctx, t: f32) {
        // Somebody has it by the tuft. That gives a little; and then all of it comes up, as a cork does.
        if let Some(from) = self.tale.grip {
            let by = self.hand.map_or(Vec2::ZERO, |p| crate::hand::give(p - from, 0.45));
            c.soft.lies(Node::Tuft, vec3(by.x, by.y, 0.0), c.dt);
            if by.length() > 0.17 || self.press.is_none() || t > UP + 1.5 {
                (self.tale.grip, self.tale.pulled) = (None, Some(t));
            }
        }
        let up = self.tale.pulled.unwrap_or(if self.tale.grip.is_some() { f32::MAX } else { UP });
        let deep = if t < up { k!(t; 0.0 0.0, 0.25 0.30, 0.62 0.32, 0.85 0.56, 1.32 0.58, 1.58 0.98) } else { 0.98 * (1.0 - back_out(part(up, up + 0.26, t))).max(-0.12) };
        let low = smooth(0.30, 0.50, deep);
        let p = &mut *c.pose;
        p.at.y -= deep;
        p.squash *= lerp(1.0, 0.97, low);
        p.crane.z -= 0.10 * low;
        p.head.x += 0.16 * low;
        wings(p, lerp(lerp(0.9, 1.7, smooth(0.0, 0.25, deep)), 0.3, low), 0.6);
        mien::BLISS.on(p, hold(t, 0.80, 0.12, 0.08));
        face(p, &mien::SQUINT, 0.0, 0.1, smooth(0.80, 0.90, t) * smooth(up + 0.3, up + 0.2, t));
        // The foam does not come along: it stays on the water.
        if self.now(0.35 + 0.20) {
            self.sheds(c, true);
        }
        for (i, at) in [0.10, 0.70, 1.40].into_iter().enumerate() {
            if self.now(0.35 + at) {
                c.sound(Sound::Plop, 0.9 - 0.12 * i as f32, 0.4);
                self.ripple = 0.0;
            }
        }
        if self.now(0.35 + 1.66) {
            self.both.say(c, "stay");
        }
        // It breathes down there; and its tuft says where it is.
        for (i, at) in [1.85, 2.10, 2.75, 3.00, 3.65].into_iter().enumerate() {
            if self.now(0.35 + at) && t < up {
                self.soap(vec2([0.16, -0.14, 0.02][i % 3], 0.52), vec2(0.05, 0.40), 0.05, 0.6);
                c.sound(Sound::Pop, 1.6, 0.2);
                if self.tale.grip.is_none() {
                    c.soft.kick(Node::Tuft, vec3([2.2, -2.2][i % 2], 0.6, 0.0));
                }
            }
        }
        if t >= up && t - self.dt < up {
            c.sound(Sound::Pop, 0.7, 0.8);
            c.soft.bounce(3.0);
            self.ripple = 0.0;
            self.splash(c, 6);
        }
        if t > up {
            mien::SURPRISED.shut().on(p_of(c), hold(t - up, 0.5, 0.05, 0.12));
        }
        if t > up + 0.55 {
            self.tale.pulled = None;
            self.go(At::Rub, 0.25);
        }
    }
    /// All that is on it slides off.
    fn washes(&mut self, c: &mut Ctx) {
        self.sheds(c, false);
    }
    /// It slides off, or it stays on the water when the duck goes under.
    #[optimize(size)]
    fn sheds(&mut self, c: &mut Ctx, melts: bool) {
        if let Some(f) = self.on.filter(|f| f.grown > 0.02) {
            self.off = Some(Figure { melts, ..f });
            c.sound(if melts { Sound::Puff } else { Sound::Slide }, 1.4, 0.3);
            for x in if melts { [-0.7, -0.35, 0.0, 0.35, 0.7].as_slice() } else { &[] } {
                c.fx.pop(Bit::Crumb(0xF4FBFD), vec2(*x, 0.62 + 0.06 * x.abs()), c.rng);
            }
        }
        self.on = None;
        self.loose.iter_mut().flatten().for_each(|b| b.2 = b.2.max(LASTS - 0.3));
    }

    /// It shakes a mane off, as wet animals do.
    #[optimize(size)]
    fn shakes(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        let wet = hold(t, SHAKEN, 0.06, 0.12);
        p.yaw += 0.42 * osc(t, 5.0) * wet;
        p.head.y -= 0.35 * osc(t - 0.04, 5.0) * wet;
        p.hips.x += 0.04 * osc(t, 5.0) * wet;
        mien::TICKLED.shut().on(p, wet);
        if self.now(0.02) {
            c.sound(Sound::Shake, 1.0, 0.7);
        }
        if self.now(0.30) && self.on.is_some_and(|f| f.who == who::MANE) {
            self.sheds(c, false);
        }
        for i in 0..5 {
            if self.now(0.10 + 0.13 * i as f32) {
                let s = [1.0, -1.0][i % 2];
                for (x, y) in [(0.85, 1.3), (0.90, 0.9), (0.45, 1.75)] {
                    c.fx.pop(if i % 3 == 2 { Bit::Crumb(0xF4FBFD) } else { Bit::Sweat }, vec2(s * x, y), c.rng);
                }
            }
        }
        if t > SHAKEN {
            self.go(At::Crown, 0.15);
        }
    }
    /// The top of its head! It cannot reach that, whatever it does. So it asks: it bows its head to whoever is there, and the sponge
    /// shows the way.
    #[optimize(size)]
    fn crowns(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        // (Only what is going to be a crown gets the rest by itself now. Rubbing anywhere else is no help: it goes on asking, and pushes
        // its head there.)
        let hat = self.on.is_some_and(|f| f.who == who::HAT);
        if hat {
            self.fills(c);
        }
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        let done = hat && self.on.is_some_and(|f| f.grown > 0.97);
        let busy = self.rest < 0.5;
        let helps = busy && self.place.y > 1.45 * self.pose.squash || hat && self.fills.is_some();
        let alone = if helps { 0.0 } else { 1.0 };
        // Its eyes go up to its own tuft. One wing goes up beside its head, as far as that gets, and the head leans over to it. That is
        // not far enough: it swipes, and misses. The other one is just as short.
        face(p, &mien::SQUINT, 0.0, 1.0, hold(t, 0.42, 0.08, 0.10) * alone);
        p.head.x += 0.13 * hold(t, SWIPES, 0.10, 0.12) * alone;
        for (i, (m, from)) in [(1.0, TRIES[0]), (-1.0, TRIES[1])].into_iter().enumerate() {
            let q = t - from;
            let tries = hold(q, 0.66, 0.15, 0.13) * alone;
            let strains = tries * smooth(0.16, 0.30, q);
            let swipe = bump(part(0.38, 0.64, q)) * alone;
            let p = p_of(c);
            face(p, &mien::HUFFY.strong(0.9), 0.45 * m, 1.0, tries * (1.0 - swipe));
            mien::TICKLED.shut().on(p, smooth(0.35, 0.8, swipe));
            p.head.z -= (0.25 + 0.05 * swipe) * m * tries;
            p.hips.x -= (0.04 * m - 0.010 * osc(t, 9.0)) * strains;
            p.squash *= 1.0 + 0.05 * tries + 0.04 * swipe;
            let to = vec3(m * (0.86 - 0.34 * swipe), 1.42 + 0.05 * osc(q, 8.0) * strains + 0.18 * swipe, 0.50);
            self.reach[i] = Reach { to, along: vec3((-0.15 - 0.8 * swipe) * m, 1.0, 0.0), out: vec3(0.5 * m, 0.0, 1.0), round: 0.12, grip: tries };
            if self.u >= from + 0.46 && self.u - self.dt < from + 0.46 && !helps {
                c.sound(Sound::Whoosh, 1.7 - 0.15 * i as f32, 0.3);
                c.soft.kick(Node::Tuft, vec3(-2.6 * m, 0.6, 0.0));
            }
        }
        // Very well: it bows, and holds that under their hand, or to them. And it looks up from there: please?
        let p = p_of(c);
        let asks = smooth(SWIPES + 0.15, SWIPES + 0.45, t) * alone;
        self.tale.asks = asks * (0.55 + 0.45 * osc(t - SWIPES, 0.8));
        let to = self.hand.filter(|p| self.off_it(*p) < 0.8).map_or(0.0, |p| (p.x / 0.9).clamp(-1.0, 1.0));
        let pushes = if busy { bump((t * 1.6).fract()) } else { 0.0 };
        p.head.x -= (0.34 + 0.10 * pushes) * asks;
        p.head.z -= 0.16 * to * asks;
        p.hips.x += 0.08 * to * asks * (0.6 + 0.4 * pushes);
        face(p, &mien::WRONGED.strong(0.8), 0.35 * to, 0.9, asks);
        if helps {
            mien::BLISS.on(p, 0.9);
        }
        if self.now(TRIES[0] + 0.05) || self.now(TRIES[1] + 0.05) {
            c.sound(Sound::Stretch, 1.2, 0.25);
        }
        if self.now(SWIPES + 0.45) && !self.hands {
            self.both.say(c, "nudge");
        }
        if done {
            if let Some(f) = &mut self.on {
                f.done = true;
            }
            (self.king, self.turns) = (true, self.turns + 1);
            c.sound(Sound::Puff, 1.1, 0.6);
            c.sound(Sound::Pop, 0.9, 0.5);
            c.soft.bounce(-1.6);
            self.turns_to(c, At::Plays(who::HAT), 0.18);
        } else if t > if self.hands { 4.8 } else { 3.6 } && !helps || t > 11.0 {
            self.turns_to(c, At::Dive, 0.15);
        }
    }
    /// Then it goes down, and comes up with its head full of foam.
    #[optimize(size)]
    fn dives(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        let deep = 1.05 * smooth(0.10, 0.36, t) * (1.0 - back_out(part(0.95, 1.20, t))).max(-0.10);
        let low = smooth(0.30, 0.50, deep);
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        p.at.y -= deep;
        p.squash *= 1.0 - 0.10 * hold(t, 0.14, 0.06, 0.06) + 0.06 * hold(t - 0.95, 0.3, 0.05, 0.2);
        p.crane.z -= 0.10 * low;
        wings(p, lerp(0.9, 0.3, low), 0.6);
        mien::TICKLED.shut().on(p, hold(t, 1.25, 0.05, 0.10));
        if self.now(0.18) {
            c.sound(Sound::Plop, 0.6, 0.7);
            self.ripple = 0.0;
            self.splash(c, 5);
            self.sheds(c, true);
        }
        for at in [0.5, 0.68, 0.84] {
            if self.now(at) {
                c.sound(Sound::Pop, 1.5 + at, 0.2);
                self.soap(vec2(0.6 * (at - 0.67), 0.55), vec2(0.0, 0.45), 0.06, 0.7);
            }
        }
        if self.now(0.95) {
            c.sound(Sound::Burst, 1.1, 0.6);
            c.sound(Sound::Pop, 0.8, 0.6);
            c.soft.bounce(2.5);
            self.splash(c, 7);
            self.on = Some(Figure { grown: 1.0, goal: 1.0, done: true, ..Figure::new(who::HAT) });
            self.off = None;
            (self.king, self.suds, self.ripple) = (true, 0.7, 0.0);
            self.turns += 1;
        }
        if t > 1.35 {
            self.go(At::Plays(who::HAT), 0.15);
        }
    }

    /// With the sponge under it one does not have to do anything at all.
    #[optimize(size)]
    fn alone(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.cut = CUT;
        if self.sponge == Sponge::Hand {
            // There somebody is after all.
            self.wait = Wait::new(true);
            self.go(At::Rub, 0.2);
            return;
        }
        self.sponge = if t < 0.9 { Sponge::Duck } else { Sponge::Gone };
        self.held = BRIM.0.lerp(vec3(0.10, 0.10, 0.3), smooth(0.2, 0.6, t)) + Vec3::Y * 0.35 * bump(part(0.15, 0.6, t));
        let p = &mut *c.pose;
        Self::sits(p, self.t);
        let sways = hold(t - 0.75, 1.9, 0.15, 0.2);
        p.at.y += 0.10 * hold(t - 0.35, 0.40, 0.12, 0.12) - 0.06 * smooth(0.65, 0.8, t);
        p.hips.x += 0.11 * osc(t - 0.75, 2.4) * sways;
        p.roll += 0.05 * osc(t - 0.80, 2.4) * sways;
        p.squash *= 1.0 - 0.035 * osc(t - 0.75, 4.8) * sways;
        face(p, &mien::RESIGNED, 0.0, 0.1, hold(t, 0.75, 0.10, 0.10));
        mien::BLISS.on(p, hold(t - 0.75, 1.95, 0.12, 0.10));
        let turns = smooth(2.75, 3.75, t);
        p.yaw = TAU * turns;
        face(p, &mien::SMUG, 0.2, 0.0, smooth(2.65, 2.8, t));
        self.suds = self.suds.max(smooth(0.8, 2.7, t));
        for i in 0..9 {
            if self.now(0.80 + 0.21 * i as f32) {
                c.sound(if i % 2 == 0 { Sound::SquishIn } else { Sound::SquishOut }, 0.85 + 0.02 * i as f32, 0.35);
                let x = [0.75, -0.75][i % 2];
                c.fx.pop(Bit::Crumb(0xF4FBFD), vec2(x, 0.62), c.rng);
                self.ripple = if i % 3 == 0 { 0.0 } else { self.ripple };
            }
        }
        if self.now(2.75) {
            c.sound(Sound::Whoosh, 1.2, 0.35);
        }
        // (It says so while it shows them all sides of it: that can be read by the time it goes on.)
        if self.now(2.80) {
            self.both.say(c, "solo");
        }
        if t > if self.both.tired() { 3.9 } else { 4.6 } {
            if self.both.tired() {
                self.closes(c);
            } else {
                self.finishes(c);
            }
        }
    }

    // ---- all the time ----

    /// What goes on by itself: foam grows and slides, bubbles rise, the water comes to rest.
    #[optimize(size)]
    fn flows(&mut self, c: &mut Ctx) {
        let dt = self.dt;
        self.ripple += c.dt;
        if let Some(f) = &mut self.on {
            glide(&mut f.grown, f.goal, 0.06, dt);
            if f.goal > 0.999 && f.grown > 0.97 {
                f.grown = f.grown.max(f.goal - 0.002);
            }
        }
        if let Some(f) = &mut self.off {
            // (A mane is as wide as the tub. It is gone before it gets down to where that is.)
            if f.melts || f.who == who::MANE {
                f.grown -= dt / if f.melts { 0.45 } else { 0.32 };
                self.suds = (self.suds + 1.2 * dt).min(1.0);
            }
            if !f.melts {
                f.slid += dt / 0.55;
            }
            if f.slid >= 1.0 || f.grown <= 0.0 {
                self.off = None;
            }
        }
        ends::wears(self, c.dt);
        self.askew.step(0.0, 1.6, 0.22, c.dt);
        self.askew.x = self.askew.x.clamp(-0.5, 0.5);
        if let Some(l) = &mut self.lump {
            l.t += c.dt;
        }
        for b in self.loose.iter_mut() {
            if let Some(q) = b {
                q.2 += c.dt;
                if q.2 > LASTS {
                    *b = None;
                }
            }
        }
        for s in &mut self.soaps {
            s.t += c.dt;
            s.at += s.v * c.dt * smooth(0.0, 0.25, s.t);
            s.at.x += 0.05 * osc(s.t + s.r * 40.0, 0.9) * c.dt * 4.0;
        }
        self.soaps.retain(|s| s.t < s.long + 0.35);
        // Under a hat nobody sees its tuft; everywhere else it is wet.
        let hat = self.on.is_some_and(|f| f.who == who::HAT && f.grown > 0.3);
        c.pose.tuft += LIMP * 0.85 * self.wet * if hat { 0.0 } else { 1.0 };
        c.pose.hips.x += 0.075 * self.push.x;
        c.pose.crane += vec3(0.05 * self.push.x, 0.03 * self.push.y, 0.0);
        c.pose.squash *= 1.0 - 0.04 * self.push.length().min(1.0);
    }
    /// The figures it wears, for the picture.
    #[optimize(size)]
    fn figures(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.16, self.gone);
        // What slides off in the tub, or stays up when the duck goes under, lies on the water. (What is in its place hangs over the brim a
        // little.)
        let wet = self.cut >= CUT && !self.worn;
        let deep = smooth(0.0, 0.25, -self.pose.at.y);
        for (f, on) in self.off.iter().map(|f| (f, 1.0)).chain(self.on.iter().map(|f| (f, deep))) {
            let low = if wet && on > 0.0 { lerp(0.20, WATER + 0.02, on) } else { f32::MIN };
            let how = How { grown: f.grown * left, askew: self.askew.x, slid: f.slid, low };
            who::draw(f.who, rig, &how, &mut self.heaps.borrow_mut()[0], cam);
        }
    }
    /// So much nearer to us than it looks is what sits on the brim, the foam and the sponge, while fingers draw at the duck: whatever they
    /// draw there, it does not come before that, and nothing bites into the sponge.
    #[optimize(size)]
    fn nearer(&self, rig: &Rig, cam: &Cam) -> [f32; 2] {
        let much = self.brims();
        if much == 0.0 {
            return [0.0; 2];
        }
        let (sits, half) = (self.bar.0 - self.vat.at, suds::SPONGE * 1.2 + 0.02);
        let mut by = [0.0f32; 2];
        // (The line around a piece lies a little before that, and the one around a wing further than the others.)
        for (part, line) in [(Part::Skin, 0.10), (Part::BeakTop, 0.10), (Part::BeakLow, 0.10), (Part::WingL, 0.22), (Part::WingR, 0.22)] {
            for p in rig.now(part, cam) {
                let q = p - self.vat.at;
                // The foam lies along the brim, on both sides of its middle. (What is only beside foam or sponge is not in the way of that; but
                // neither of them jumps when it comes near.)
                let beside = ((q.x.abs() - 0.62).abs() - 0.18).max((q.y + 0.1 * q.z - 0.52).abs() - 0.12).max(0.0);
                by[0] = by[0].max(q.z - (0.90 - q.x * q.x).max(0.0).sqrt() + line - 1.5 * beside);
                let d = q - sits;
                let beside = (d.x.abs() - half.x).max((d.y + 0.1 * d.z).abs() - half.y).max(0.0);
                by[1] = by[1].max(half.z - d.dot(cam.ahead()) + line - 1.5 * beside);
            }
        }
        // What it wears hangs before the foam; and the sponge is there only as long as it sits there, and the duck does not have it.
        let worn = self.on.iter().chain(&self.off).fold(0.0, |k, f| f.grown.max(k));
        let there = if self.sponge == Sponge::Duck { 0.0 } else { smooth(0.6, 0.2, self.bar.0.distance(self.home())) };
        let foam = by[0] * (1.0 - worn.min(1.0));
        [foam * much, foam.max(by[1]) * there * much]
    }
    /// So much (0 to 1) does flesh come to the brim that never gets there by itself: fingers draw it there, and when they let go it takes a
    /// moment until it is back.
    fn brims(&self) -> f32 {
        smooth(0.0, 0.6, self.drawn)
    }
    #[optimize(size)]
    fn lies(&self, at: Vec2) -> bool {
        // The near brim is lower in the picture than the far one.
        let (p, s) = (self.vat.at, self.vat.size);
        let q = (at - vec2(p.x, p.y - 0.1 * p.z)) / s.max(0.1);
        let brim = 0.465 + 0.09 * (q.x / 0.95).powi(2);
        self.vat.tip == 0.0 && q.y > -0.10 && q.y < brim && q.x.abs() < lerp(0.86, 0.98, (q.y / 0.56).clamp(0.0, 1.0))
    }
}

/// Draws nothing of the duck that is lower than `cut` in the tub that stands there. What comes out over the brim (its tail, a cheek that
/// people draw there) lies on that: so it is seen, and it is never before the wood. The tips of its wings hang over it (`hangs`), but not
/// when it goes under.
fn above(rig: &mut Rig, cut: f32, vat: &Vat, hangs: bool, cam: &Cam) {
    rims(rig, cut, vat, hangs, 0.0, cam);
}
/// The same while fingers draw at it, so much (0 to 1, see `Bath::brims`). What they draw to us swells behind the near side of the tub: that
/// hides it, and nothing hangs over it in rags. Only at both sides, where the brim goes away from us, flesh lies on it, as far as it is well
/// out; and a wing that is out hangs over it with a round end.
fn rims(rig: &mut Rig, cut: f32, vat: &Vat, hangs: bool, drawn: f32, cam: &Cam) {
    let at = vat.at;
    let far = move |p: Vec3| vec2(p.x - at.x, p.z - at.z).length();
    // (When the tub is on its way, or gets smaller, there is no brim any more. And when it leans over the brim is higher on one side.)
    let there = smooth(0.15, CUT - 0.02, cut);
    let steep = vat.lean.sin();
    let slope = move |p: Vec3| (p.x - at.x) * steep;
    // (Somebody has pulled it out of the tub, which stays where it is and gets smaller: that hides nothing any more but what is still in it.
    // And what is not seen until it has got up is what is under its own ground: that goes along with it, however low they pull it.)
    let (gone, down) = pulled(cam);
    let mouth = TUB.mouth * lerp(1.0, vat.size, smooth(0.0, 0.2, gone));
    rig.rests(cam, &|part, p| {
        let q = p - at - Vec3::Y * slope(p);
        let (r, side, wall) = (far(p), q.x.abs(), lerp(TUB.foot, TUB.mouth, (q.y / TUB.high).clamp(0.0, 1.0)));
        // It comes out of the wood where that is round, and a little higher the further out it is: we look down on it.
        let (mut high, mut low) = (-0.04 + 0.06 * smooth(TUB.mouth - 0.05, TUB.mouth + 0.02, r), -0.08);
        let (mut much, mut near) = (smooth(wall - THICK, wall - 0.01, r), f32::MAX);
        let out = smooth(TUB.mouth, TUB.mouth + 0.12, r);
        match part {
            Part::WingL | Part::WingR => {
                low = lerp(-0.01, -0.10, out) - 1.2 * (r - TUB.mouth - 0.06).clamp(0.0, 0.25);
                high = low + lerp(0.05, 0.11, out);
                much *= if hangs { drawn } else { 0.0 };
            }
            Part::Skin if drawn > 0.0 => {
                // (Where it comes over the brim it only lies on that, and further to the side it hangs over: so its line has no corner there.)
                let (away, over) = (smooth(0.62, 0.72, side), smooth(0.60, 0.88, side));
                high = lerp(high, lerp(0.02, lerp(0.05, 0.02, out), over), drawn);
                low = lerp(low, lerp(-0.02, lerp(-0.02, -0.08, out), over), drawn);
                much = lerp(much, smooth(wall - 0.02, wall + 0.05, r) * smooth(0.56, 0.64, side), drawn);
                if q.z > 0.0 {
                    // (What is above the brim, or lies on it, is seen where it is. The line around it lies before it: so it goes well back.)
                    let inside = ((wall - THICK - 0.02).powi(2) - side * side).max(0.0).sqrt();
                    let behind = inside - (2.0 * (q.z - inside)).clamp(0.0, 0.25);
                    let free = smooth(lerp(0.66, 0.55, away), lerp(0.76, 0.62, away), q.y).max(away * smooth(TUB.mouth + 0.02, TUB.mouth + 0.10, r));
                    near = p.z + (behind - q.z).min(0.0) * (1.0 - free) * there * drawn;
                }
            }
            _ => {}
        }
        let edge = at.lerp(p, (TUB.mouth - 0.5 * THICK) / r.max(0.1));
        let edge = edge.with_y(at.y + TUB.high + low + slope(edge));
        (at.y + TUB.high + high + slope(p) + 0.1 * (r - TUB.mouth).max(0.0), edge, there * much, near)
    });
    rig.only(cam, Box::new(move |p| {
        let seen = if hangs { far(p) - mouth } else { f32::MIN }.max(p.y - slope(p) - cut);
        if down > 0.0 { seen.max((at.y - p.y).min(p.y - at.y + down)) } else { seen }
    }));
}
/// How far (duck units) the duck has gone from what it has left behind, and how much of that is down.
fn pulled(cam: &Cam) -> (f32, f32) {
    let own = cam.worn();
    let by = vec2(own.x - cam.x, own.y - cam.y) / cam.unit;
    (by.length(), by.y)
}
/// Where on the stage a place in space is seen: we look down on it a little.
fn seen(at: Vec3) -> Vec2 {
    vec2(at.x, at.y - 0.1 * at.z)
}

/// (So that a line may borrow the pose for a moment.)
fn p_of<'a>(c: &'a mut Ctx<'_>) -> &'a mut Pose {
    &mut *c.pose
}

/// It leaves the ground, and is in the tub (seconds of the jump).
const OFF: f32 = 0.20;
const LANDS: f32 = 0.68;
/// So high above it the water hangs; when a drop falls out of it, and when all of it does.
const HANGS: f32 = 2.62;
const LOOKS: f32 = 2.94;
const DROPS: f32 = 3.98;
/// So long it shakes itself until its mane is off.
const SHAKEN: f32 = 0.85;
/// When it reaches for the top of its own head with this wing and with that; and when it has given that up.
const TRIES: [f32; 2] = [0.34, 1.00];
const SWIPES: f32 = 1.62;
/// So long after the water is in the sponge cannot wait any longer, and makes half a step.
const WINKS: f32 = 0.90;
/// So long after it has begun to sink it needs some air.
const UP: f32 = 4.2;
/// Where the sponge sits, and how it leans there. So near to it a hand has it; and for so long people still press where it has been.
const BRIM: (Vec3, f32) = (Vec3::new(0.60, 0.62, 0.78), -0.18);
const GRASP: f32 = 0.36;
const LATE: f32 = 0.6;
/// So far from the middle of the duck a hand has the sponge right under it, and so much further it gets at all: the picture does not grow any
/// larger than that (pet.rs).
const ALONG: [f32; 2] = [2.2, 1.4];
/// On its own it goes no more than so far in a second.
const FAST: f32 = 16.0;
/// So long it takes the sponge to show how it goes, and the duck to rub itself on one that is only held; so long a bubble sticks.
const SHOWS: f32 = 1.35;
const LEANS: f32 = 1.45;
const LASTS: f32 = 2.6;
/// A click: so many seconds, so many pixels.
const CLICK: f32 = 0.25;
const STILL: f32 = 6.0;
/// It needs so much room to both sides.
const REACHES: f32 = 1.25;

impl Act for Bath {
    fn name(&self) -> &'static str {
        "bath"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        !ends::holds_on(self)
    }
    fn pads(&self) -> bool {
        // (While it can be rubbed the last click has only put the sponge down, and the next one, at the same place, pinches it.
        // The water above and the tuft move away under a pointer; and who clicks the cross twice, or beside its cheek, does not mean what
        // lies behind.)
        !self.open() || !self.on_it.get() || self.hand.is_some_and(|p| self.both.wants(p))
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // (On a telephone there is not always room for it so far out. Then it is higher up: the page has a button of its own beside its head.)
        let x = CROSS.x.min(c.free(1.0) - 0.25).max(0.30);
        let cross = vec2(x, CROSS.y + 0.7 * (CROSS.x - x));
        let stop = self.both.step(c, cross, 2.5);
        self.both.huff.still = true;
        self.dt = self.both.dt(c) * ends::goes_on(self);
        self.u += self.dt;
        self.t += self.dt;
        if !std::mem::replace(&mut self.begun, true) {
            self.pose = c.plain;
            self.begin(c);
        }
        if self.at != At::Fetch {
            self.both.stays(c, [REACHES; 2]);
        }
        self.hand(c);
        self.reach = Default::default();
        match self.at {
            At::Fetch => self.fetches(c),
            At::Toe => self.tries(c),
            At::Jump => self.jumps(c),
            At::Where => self.seeks(c),
            At::Falls => self.falls(c),
            At::Rub => self.rubs(c),
            At::Plays(who) => self.plays(c, who),
            At::Slip(k) => self.slips(c, k),
            At::Sheds => self.shakes(c),
            At::Crown => self.crowns(c),
            At::Dive => self.dives(c),
            At::Solo => self.alone(c),
            At::Yours => {
                self.cut = CUT;
                ends::yours(self, c);
                if self.u > 1.7 {
                    self.closes(c);
                }
            }
            At::End(how) => ends::step(self, c, how),
        }
        self.flows(c);
        if let Some((pose, glides)) = &self.old {
            let k = smooth(0.0, *glides, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        small::floats(self, c);
        ends::tugs(self, c);
        self.pose = *c.pose;
        self.both.wear(c.pose);
        if self.cut > f32::MIN && !self.worn {
            c.pose.squash = c.pose.squash.max(FLAT);
        }
        if stop || self.over { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let cross = self.both.packs(dt);
        if let Some(under) = &mut self.tale.under {
            aside::pops(&mut self.vat, under, self.gone, dt);
            return cross | (self.vat.size > 0.0);
        }
        self.vat.size = self.vat.size.min(1.0 - smooth(0.04, 0.20, self.gone));
        // (What it wears comes down while it gets smaller: it stands on the ground when it is gone.)
        glide(&mut self.vat.at.y, 0.0, 0.03, dt);
        // It gets up first: until then what is under the ground is not seen. (Unless it has stood on that anyway.)
        if self.cut > f32::MIN {
            self.cut = lerp(self.cut.max(0.0), 0.0, smooth(0.0, 0.18, self.gone));
        }
        cross | (self.gone < 0.30)
    }
    #[optimize(size)]
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.on_it.set(on.is_some() || self.off_it(at) < 0.0);
        if self.both.wants(at) {
            return true;
        }
        if self.tale.lid.is_some() {
            return aside::on(&self.vat, at);
        }
        // Whatever the duck is doing: who presses on the sponge means that, and not what is behind it.
        if self.missed < LATE && at.distance(seen(self.bar.0)) < GRASP {
            return true;
        }
        match self.at {
            At::Where => self.lump.is_some_and(|l| at.distance(seen(l.at)) < 0.62),
            _ if self.tufted() && at.x.abs() < 0.6 && at.y > 0.3 && at.y < 1.5 => true,
            _ if !self.open() && !self.under() => false,
            _ if self.sponge == Sponge::Hand => self.off_it(at) < 0.8,
            // (A finger strokes the duck itself, and goes on with that while it is under water.)
            _ => self.touch && !self.put && self.off_it(at) < CLOSE[1] && !self.lies(at),
        }
    }
    fn hides(&self, at: Vec2, _of: Option<Region>) -> bool {
        self.lies(at)
    }
    fn leaves(&self, of: Region, way: Vec3) -> f32 {
        // (Its wings lie on the brim: nobody draws them down through that.)
        let side = match of {
            Region::WingL => 1.0,
            Region::WingR => -1.0,
            Region::Belly | Region::Back | Region::Butt => return ends::room_in_skirt(self),
            _ => return 1.0,
        };
        let down = -(Quat::from_rotation_z(side * self.pose.wing[(side < 0.0) as usize].raise) * way).y;
        if self.cut > f32::MIN && !self.worn { 1.0 - 0.8 * smooth(0.0, 0.8, down) } else { 1.0 }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        let base = Room { left: 1.62, right: 1.62, up: 2.75, down: 0.45 };
        match self.at {
            At::Fetch | At::Toe | At::Jump | At::Where | At::Falls => Room { left: 1.75, right: 1.75, up: 3.10, down: 0.75 },
            At::End(how) => ends::room(how),
            _ => base,
        }
    }
    fn crown(&self, p: &Pose) -> f32 {
        let hat = self.on.map_or(0.0, |f| if f.who == who::HAT { 0.42 * f.grown } else if f.who == who::MANE { 0.10 * f.grown } else { 0.0 });
        let own = 0.20 + 1.85 * p.squash.clamp(0.7, 1.15) + p.at.y.max(-0.75) + hat;
        // (With the tub on its head that is the top of it.)
        let own = if self.tale.lid.is_some() { lerp(self.vat.at.y + 0.12, own, smooth(0.2, 1.0, self.tale.off)) } else { own };
        self.lump.map_or(own, |l| own.max(l.at.y + l.half.y + 0.05))
    }
    fn pace(&self) -> f32 {
        let calm = self.at == At::Rub && self.still > 0.6 && self.sponge == Sponge::Brim && self.off.is_none() && self.u > 0.6;
        if calm { crate::pace::USUAL } else { 60.0 }
    }
    #[optimize(size)]
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let v = self.vat;
        if v.size > 0.02 {
            tub::shade(c, cam, v.at, TUB.foot * v.size, (1.0 - v.at.y / if self.worn { 0.5 } else { 0.9 }).clamp(0.0, 1.0) * v.size);
        }
        ends::behind(self, c, cam);
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.16, self.gone);
        if self.cut > f32::MIN {
            rims(rig, self.cut, &self.vat, self.pose.at.y > -0.12, self.brims(), cam);
        }
        let [mut foam, mut sponge] = [*cam; 2];
        [foam.near, sponge.near] = self.nearer(rig, cam).map(|by| cam.near + by);
        let place = self.vat.place();
        if let Some(under) = self.tale.under {
            // (Its head is still in it, and takes it along wherever it goes.)
            let cam = &cam.worn();
            aside::roofed(rig, &self.vat, under, cam);
            if self.vat.size > 0.02 {
                self.tub.draw(rig, &place, false, cam);
            }
        } else if self.worn {
            ends::skirt(self, rig, cam);
        } else if self.vat.size > 0.02 {
            let inside = self.vat.at == Vec3::ZERO && self.cut > f32::MIN;
            self.tub.draw(rig, &place, self.full > 0.2 || inside, cam);
            // (Of all that is there the water goes first.)
            if self.full > 0.12 && self.gone < 0.05 {
                tub::water(rig, &place, &TUB, self.full, cam);
                suds::ring(rig, place.transform_point3(vec3(0.0, self.full, if self.vat.at.z > 0.5 { -0.35 } else { 0.0 })), if self.vat.at.z > 0.5 { 0.45 } else { TUB.mouth - THICK }, self.ripple / 0.9, cam);
            }
            if self.suds > 0.0 && left > 0.0 {
                foam::suds(rig, &place, self.suds * left, &foam);
            }
        }
        if let Some(mut l) = self.lump.filter(|_| left > 0.0) {
            if self.cap > 0.0 {
                // It lies where the top of its head is, however flat that has become.
                l.at = rig.snug(Hook::Crown).transform_point3(vec3(0.0, 1.88 - 0.22 * self.cap, 0.15) - rig.rest(Hook::Crown));
            }
            suds::lump(rig, &Lump { half: l.half * left, ..l }, cam);
        }
        self.figures(rig, cam);
        // What sticks where people have rubbed.
        if self.loose.iter().any(|b| b.is_some()) && left > 0.0 {
            let balls: [Ball; LOOSE] = std::array::from_fn(|i| match &self.loose[i] {
                Some((dot, r, t)) => {
                    let (at, out) = rig.stands(dot, cam);
                    Ball { at: at + out * 0.4 * *r - Vec3::Y * 0.10 * smooth(1.6, LASTS, *t), r: *r, grown: left * back_out(part(0.0, 0.18, *t)) * smooth(LASTS, LASTS - 0.6, *t) }
                }
                None => Ball { at: Vec3::ZERO, r: 0.08, grown: 0.0 },
            });
            self.heaps.borrow_mut()[1].draw(rig, &balls, cam);
        }
        if self.bar.3 > 0.02 && left > 0.0 {
            let place = Affine3A::from_translation(self.bar.0) * Affine3A::from_rotation_z(self.bar.1) * Affine3A::from_scale(Vec3::splat(self.bar.3 * left));
            suds::sponge(rig, &place, self.bar.2, &sponge);
        }
        ends::props(self, rig, cam);
        small::props(self, rig, cam);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
    #[optimize(size)]
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        for s in &self.soaps {
            let mid = cam.at(vec3(s.at.x, s.at.y, 0.9));
            if s.t < s.long {
                let r = s.r * back_out(part(0.0, 0.22, s.t)) * cam.unit;
                if r > 1.0 {
                    toys::soap(c, mid, Vec2::splat(r), s.t + s.r * 30.0, None);
                }
            } else {
                toys::burst(c, mid, s.r * cam.unit, cam.unit, s.t - s.long);
            }
        }
    }
}
