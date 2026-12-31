//! Somebody comes to see it: a duck with a card, or a box with two feet. Both of them are only passing by, and
//! neither of them goes. A duck is `Ctx::guest` (town/guest.rs); a box is a prop like any other (props/parcel.rs). A scene writes what a duck
//! would do in its place, and `boxed` makes of that what a box can do.
//!
//! Nothing but these comes of it: a line in its book (`Town::notes`), a little present (`Grow::gain`, 24 + k), and the slip for its guest
//! (`Ctx::slip`). `Town::day` tells when a neighbour was here last.
use super::keys::{k, osc};
use super::together::stop::Stop;
use super::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::{self, Bit};
use crate::grow::{self, body, Says, Stage};
use crate::mien;
use crate::mood::{today, Band};
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::chick::Chick;
use crate::props::food::Food;
use crate::props::gifts;
use crate::props::parcel::{Carton, Door, Parcel};
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::town::card::{Card, Slip};
use crate::town::guest::Guest;
use crate::town::{words, Visitor};
use crate::util::{back_out, bump, glide, hold, lerp, Rng};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use guest::*;
use std::f32::consts::FRAC_PI_2;

mod boxed;
pub(crate) mod guest;
mod pair;

/// Sheet 86 is done: somebody comes, and people can call for them.
pub const READY: bool = true;
/// By this name everybody knows that it has a guest (`Pet::doing`).
pub const NAME: &str = "visit";

pub const SAYS: Says = &[
    ("visit.knock", &["我没请。", "谁？……我不在。", "敲错门了吧。敲得还行。", "没人。……你听错了。"]),
    ("visit.host", &["我也路过。", "我不认识它。", "这是我家，我路过。", "站着吧。地板不收钱。"]),
    ("visit.guest", &["路过。", "腿自己走来的。", "不坐了。坐一下。", "我来看看地板。"]),
    ("visit.box", &["没人。", "我是空的。", "签收？不签。", "箱子自己来的。"]),
    ("visit.fluff", &["谁家的毛掉了。", "刚才谁敲的？没人啊。", "地上有团棉花。会敲门。", "脚边热热的。奇怪。"]),
    ("visit.mirror", &["镜子坏了！", "早操。一，二。", "我在练翅膀。没别的。", "这面镜子，慢半拍。"]),
    ("visit.back", &["是地板歪。", "它靠的我，我没动。", "借它挡风。没别的。", "背热。可能是天气。"]),
    ("visit.corn", &["你吃。", "我饱了。早就饱了。", "它硌脚，你拿走。", "你先。我不急。"]),
    ("visit.gone", &["本来就不饿。", "它替我们吃了。省事。", "刚才那根，是样品。", "没了好。清静。"]),
    ("visit.empty", &["空的。", "没人。没人在看我。", "里面很黑，很安静。", "看过了。没什么。"]),
    ("visit.inside", &["箱子里是箱子。", "不数了。会困。", "里面也没人。都没人。", "它家，挺深的。"]),
    ("visit.found", &["捡的。", "地上长的。", "它掉的。我扫地。", "一直在这儿的吧。"]),
    ("visit.after", &["下回别来了。门没锁。", "它走路声音挺大。", "它太斯文，不熟。", "总算清静。……真静。"]),
    ("visit.busy", &["有人了。", "满了。站不下。", "排队？不排。改天。", "今天只接一位路过的。"]),
];

/// So far they stand from each other, if there is room; for two that are grown.
const APART: f32 = 1.75;
/// That much of the way from one to the other lies the corn, and so near to us.
const MIDDLE: f32 = 0.52;
const NEAR: f32 = 0.58;
/// The door stands so far behind them.
const BEHIND: f32 = -0.72;
/// So many seconds a guest needs that is sent home; and the things that are left over.
const HURRY: f32 = 1.35;
const PACKS: f32 = 0.24;
/// Neighbours come every so many days, at most.
const DAYS: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Enter,
    /// The one of `plan` that is on.
    Plays(usize),
    Gift,
    Leaves,
    /// They have been sent home.
    Sent,
    After,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Play { Mirror, Back, Corn, Peek, Inside }
use Play::*;
impl Play {
    /// 1 + which of words::DID.
    fn number(self) -> u8 {
        let name = match self { Mirror => "mirror", Back => "back", Corn => "corn", Peek => "peek", Inside => "inside" };
        words::DID.iter().position(|d| *d == name).map_or(0, |i| i as u8 + 1)
    }
}

/// The corn, from its place in the middle; and what lies there afterwards.
#[derive(Clone, Copy, Default)]
struct Thing {
    x: f32,
    y: f32,
    z: f32,
    spin: f32,
    size: f32,
    /// Trodden on.
    flat: f32,
}

pub struct Visit {
    card: Card,
    crate_: Option<Parcel>,
    door: Door,
    food: Food,
    plan: Vec<Play>,
    at: At,
    u: f32,
    t: f32,
    dt: f32,
    /// The guest stands on this side; so far away; it is so much larger than its host; and so far its host has gone aside for that.
    side: f32,
    apart: f32,
    much: f32,
    moved: f32,
    goes: f32,
    /// How it was in the last step, and when a new part began: over so many seconds it goes from one to the other.
    last: Duo,
    old: Option<(Duo, f32)>,
    /// Who is to say what in so many seconds.
    waits: Option<(bool, String, f32)>,
    /// As it is drawn.
    carton: Carton,
    front: bool,
    /// The door is there; it is open.
    shown: f32,
    open: f32,
    corn: Thing,
    gift: Thing,
    what: u8,
    chick: Option<Chick>,
    /// Who spoke last (the guest?), since when, and what it said; and when that is to go.
    talks: (bool, f32),
    said: String,
    hush: f32,
    /// Seconds since somebody poked the guest, and the box.
    shy: f32,
    shaken: f32,
    done: bool,
    stop: Stop,
    gone: f32,
}

impl Visit {
    fn new(card: Card, plan: Vec<Play>) -> Self {
        Visit {
            card, crate_: (card.species != 1).then(|| boxed::parcel(&card)), door: Door::default(), food: Food::new(0), plan, at: At::Enter, u: 0.0, t: 0.0, dt: 0.0, side: 0.0, apart: APART, much: 1.0, moved: 0.0, goes: 0.0,
            last: Duo::new(), old: None, waits: None, carton: Carton { size: 0.0, ..Carton::default() }, front: false, shown: 0.0, open: 0.0, corn: Thing::default(), gift: Thing::default(), what: 0, chick: None,
            talks: (false, 9.0), said: String::new(), hush: 0.0, shy: 9.0, shaken: 9.0, done: false, stop: Stop::default(), gone: 0.0,
        }
    }
    /// What they are going to do: the first time it takes a duck for its mirror.
    fn plans(p: &mut Pet, card: &Card) -> Vec<Play> {
        let new = card.door == 0 || p.memory.town.guests.iter().all(|g| g.door != card.door);
        let mut pick = |bag, all: &[Play]| all[p.bags.draw(bag, all.len(), &mut p.rng)];
        if card.species != 1 {
            return vec![if new { Peek } else { pick("visit.a", &[Inside, Peek]) }, Corn];
        }
        // (It is after the corn; it is set against all of this.)
        let then = match card.temper { 4 => Corn, 0 => Back, _ => pick("visit.b", &[Corn, Back]) };
        if new { vec![Mirror, then] } else { pick("visit.c", &[Back, Corn, Mirror]); vec![Back, Corn] }
    }
    fn go(&mut self, at: At) {
        (self.at, self.u) = (at, 0.0);
        if at == At::Sent {
            self.waits = None;
        }
        self.old = Some((self.last, 0.28));
    }
    /// What comes after this.
    fn next(&mut self) {
        let at = match self.at {
            At::Enter if !self.plan.is_empty() => At::Plays(0),
            At::Plays(i) if i + 1 < self.plan.len() => At::Plays(i + 1),
            At::Enter | At::Plays(_) => At::Gift,
            At::Gift => At::Leaves,
            _ => At::After,
        };
        self.go(at);
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn voice_of(&self, guest: bool) -> f32 {
        if guest { 1.0 + 0.32 / self.much.max(0.5) } else { 1.0 }
    }
    fn speaks(&mut self, c: &mut Ctx, guest: bool, words: &str) {
        // One after the other: what this one has said is gone before the other one says something. (There is one bubble for the two.)
        if self.talks.0 != guest && c.bubble.words().is_some() {
            c.bubble.hush();
            (self.hush, self.waits) = (0.0, Some((guest, words.into(), 0.30)));
            return;
        }
        self.talks = (guest, 0.0);
        self.hush = 1.15 + 0.13 * words.chars().count() as f32;
        c.say(words);
        self.said = words.into();
        let sound = if guest && self.crate_.is_some() { Sound::Muffled } else { Sound::Ga };
        c.cues.push(Cue { pan: if guest { 0.4 * self.side } else { 0.0 }, ..Cue::new(sound, self.voice_of(guest), 0.5) });
    }
    fn says(&mut self, c: &mut Ctx, guest: bool, occasion: &str) {
        let words = grow::line(occasion, c.bags, c.rng);
        self.speaks(c, guest, words);
    }
    /// The guest says the very same.
    fn echoes(&mut self, c: &mut Ctx) {
        let words = std::mem::take(&mut self.said);
        self.speaks(c, true, &words);
    }
    /// The guest comes down on its feet.
    fn lands(&mut self, c: &mut Ctx, by: f32) {
        if let Some(g) = c.guest {
            g.soft.bounce(by);
            g.soft.kick(Node::Belly, vec3(0.0, by * 0.5, 0.6));
        }
    }

    // ---- how it goes ----

    /// Three knocks. It has not asked anybody. Through the door comes somebody who is a little too wide for it.
    #[optimize(size)]
    fn enters(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        const KNOCKS: [f32; 3] = [0.55, 0.80, 1.05];
        const OPENS: f32 = 3.05;
        const STUCK: f32 = 3.65;
        const POPS: f32 = 4.45;
        const LANDS: f32 = 4.75;
        const GREETS: f32 = 5.95;
        let t = self.u;
        self.corn.size = back_out(part(0.0, 0.25, t));
        // (It was its corn. It lay right at its feet.)
        self.corn.x = lerp(0.62 - MIDDLE * self.apart, 0.0, smooth(2.35, 2.95, t));
        self.corn.spin = 0.4 * smooth(2.35, 2.95, t);
        // (It is not there before there is room for it.)
        let room = if self.goes.abs() > 0.05 { 0.2 } else { 0.0 };
        self.shown = back_out(part(0.05 + room, 0.35 + room, t)) * (1.0 - smooth(5.45, 5.7, t));
        self.open = 1.75 * smooth(OPENS, OPENS + 0.3, t) * (1.0 - smooth(LANDS + 0.25, LANDS + 0.55, t));
        self.shaken = KNOCKS.iter().map(|k| t - k).filter(|s| *s >= 0.0).fold(9.0, f32::min);
        // Stock-still. Then it is not at home.
        d.h.yaw = k!(t; 0 0.05, 0.6 0.05, 0.75 0.55, 1.75 0.55, 2.0 -0.55, 2.4 -0.45, 3.1 0.40);
        let fright = hold(t - KNOCKS[0], 1.35, 0.05, 0.2);
        face(&mut d.h, &mien::STARTLED, 0.7, 0.1, fright);
        d.h.beak *= 1.0 - 0.8 * fright;
        d.h.squash *= 1.0 + 0.07 * fright;
        d.h.tuft.x -= 0.4 * fright;
        face(&mut d.h, &mien::SPEECHLESS, -0.7, 0.4, smooth(1.75, 1.95, t));
        // Its corn goes over there; its face has nothing to do with that.
        let push = hold(t - 2.2, 0.85, 0.18, 0.2);
        d.h.foot[0].at += vec3(0.05, 0.05, 0.24) * push;
        d.h.lean.z += 0.10 * push;
        d.h.wing[0].raise += 0.7 * push;
        d.h.wing[0].swing += 0.7 * push;
        // Somebody.
        let see = smooth(3.0, 3.2, t);
        face(&mut d.h, &mien::CURIOUS, 0.7, 0.1, see);
        d.there = 0.80 * smooth(OPENS + 0.08, OPENS + 0.45, t) + 0.20 * back_out(part(POPS, LANDS, t));
        d.gz = k!(t; 3.2 -1.3, 3.65 -0.9, 4.45 -0.9, 4.75 -0.12);
        d.front = t > POPS + 0.05 && t < LANDS + 1.0;
        waddles(&mut d.g, t * 1.6, hold(t - OPENS, 0.55, 0.1, 0.1));
        d.g.yaw = k!(t; 3.0 0.0, 4.75 0.0, 5.3 -0.5);
        let stuck = hold(t - STUCK, POPS - STUCK, 0.06, 0.03);
        d.g.roll += 0.12 * osc(t - STUCK, 3.2) * stuck;
        d.g.squash *= 1.0 + 0.10 * stuck;
        d.g.head.x += 0.18 * stuck;
        d.g.wing.iter_mut().for_each(|w| w.raise += 0.9 * stuck);
        face(&mut d.g, &mien::TICKLED, 0.0, 0.0, stuck);
        d.g.face.smile = lerp(d.g.face.smile, -0.8, stuck);
        d.g.beak *= 1.0 - 0.7 * stuck;
        d.g.at.y += 0.34 * bump(part(POPS, LANDS, t));
        face(&mut d.g, &mien::STARTLED, 0.0, 0.1, hold(t - POPS, 0.45, 0.03, 0.2));
        face(&mut d.h, &mien::STARTLED, 0.9, 0.1, hold(t - POPS, 0.6, 0.04, 0.2));
        // The first thing it looks at is the floor.
        let floor = hold(t - LANDS - 0.25, 0.85, 0.12, 0.15);
        face(&mut d.g, &mien::SPEECHLESS, -0.4, -1.0, floor);
        d.g.head.x -= 0.26 * floor;
        self.manners(d, t - GREETS + 0.9);
        c.score(t - self.dt, t, &[
            (KNOCKS[0], Sound::Bonk, 0.7, 0.6), (KNOCKS[1], Sound::Bonk, 0.7, 0.6), (KNOCKS[2], Sound::Bonk, 0.66, 0.8), (2.4, Sound::Slide, 1.0, 0.5), (OPENS, Sound::Squeak, 0.7, 0.5),
            (STUCK, Sound::Stretch, 0.9, 0.8), (STUCK + 0.3, Sound::Stretch, 1.1, 0.8), (STUCK + 0.6, Sound::Stretch, 1.3, 0.8), (POPS, Sound::Pop, 0.8, 1.0), (LANDS, Sound::Thud, 0.9, 0.8), (LANDS + 0.5, Sound::Tick, 0.6, 0.8),
        ]);
        if self.now(POPS) {
            for x in [-0.5, 0.5] {
                c.fx.pop(Bit::Puff, vec2(self.side * self.apart + x, 0.5), c.rng);
            }
        }
        if self.now(LANDS) {
            self.lands(c, -3.2);
        }
        if self.now(1.95) {
            self.says(c, false, "visit.knock");
        }
        if self.now(GREETS) {
            self.says(c, true, if self.crate_.is_some() { "visit.box" } else { "visit.guest" });
        }
        // It is so small that nobody is to be seen there: not here, not there. Oh. Down there.
        let small = self.card.stage == Stage::Fluff && self.crate_.is_none();
        let answers = GREETS + if small { 2.6 } else { 2.3 };
        if small {
            let seeks = hold(t - GREETS - 0.5, 2.0, 0.15, 0.1);
            face(&mut d.h, &mien::CURIOUS, k!(t; 6.5 0.3, 6.8 1.0, 7.3 1.0, 7.6 -0.8, 8.1 -0.8, 8.4 0.8), 0.6, seeks);
            d.h.head.y += 0.35 * k!(t; 6.5 0, 6.8 1.0, 7.3 1.0, 7.6 -1.0, 8.1 -1.0, 8.4 0) * seeks;
            d.h.head.x += 0.14 * seeks;
            let down = smooth(answers - 0.2, answers, t);
            face(&mut d.h, &mien::SURPRISED, 0.8, -0.9, down);
            d.h.head.x -= 0.22 * down;
            d.h.lean.x -= 0.14 * down;
        }
        if self.now(answers) {
            self.says(c, false, if small { "visit.fluff" } else { "visit.host" });
        }
        t > answers + 1.6
    }
    /// Each has its own way to come in; one second.
    #[optimize(size)]
    fn manners(&self, d: &mut Duo, t: f32) {
        let k = hold(t, 0.95, 0.2, 0.25);
        let g = &mut d.g;
        match self.card.temper {
            // It has its beak full of books: it reads what stands on the floor. It shows how strong it is. It bows, very low.
            1 => g.head.y += 0.22 * osc(t, 1.4) * k,
            2 => {
                g.wing.iter_mut().for_each(|w| w.raise += (1.15 + 0.25 * osc(t, 3.0)) * k);
                g.squash *= 1.0 + 0.05 * k;
            }
            3 => {
                g.lean.x -= 0.27 * k;
                g.head.x -= 0.16 * k;
                g.wing[0].raise += 0.9 * k;
            }
            // It has seen the corn. It cannot stand still. All of it is soft. And this one has not come here at all.
            4 => {
                face(g, &mien::CRAVING, -0.8, -0.7, smooth(0.0, 0.2, t));
                g.head.x -= 0.10 * k;
            }
            5 => g.at.y += 0.16 * bump((t * 2.4).rem_euclid(1.0)) * (0.0..0.83).contains(&t) as u8 as f32,
            6 => g.squash *= 1.0 + 0.07 * osc(t, 4.0) * k,
            _ => g.yaw += 1.0 * k,
        }
    }

    /// It has lost something. It looks at the sky. And its host has something under its foot, and looks at the sky.
    #[optimize(size)]
    fn gives(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const DROPS: f32 = 0.95;
        const DOWN: f32 = 1.22;
        const TREADS: f32 = 2.75;
        let looks = hold(t - 0.1, 0.65, 0.12, 0.12);
        face(&mut d.g, &mien::SHY, k!(t; 0 -0.9, 0.35 -0.9, 0.5 0.9), 0.1, looks);
        whistles(&mut d.g, t, 1.0, smooth(DROPS + 0.1, DROPS + 0.3, t));
        d.g.wing[1].raise += 0.8 * hold(t - 0.55, 0.6, 0.15, 0.2);
        let fall = part(DROPS, DOWN, t);
        let to = self.falls();
        self.gift = Thing {
            x: lerp(self.apart - 0.62, to, fall),
            y: 0.55 * (1.0 - fall * fall) + 0.10 * bump(part(DOWN, DOWN + 0.2, t)) * (t > DOWN) as u8 as f32,
            z: 0.55,
            spin: 2.0 * fall,
            size: back_out(part(DROPS - 0.12, DROPS + 0.05, t)),
            flat: smooth(TREADS - 0.02, TREADS + 0.03, t),
        };
        // It has not seen anything. Only its foot has.
        let sees = hold(t - 1.55, 0.75, 0.10, 0.12);
        face(&mut d.h, &mien::SURPRISED, 0.6, -0.9, sees);
        d.h.head.x -= 0.18 * sees;
        let goes = smooth(1.95, 2.6, t);
        let far = (to - 0.48).max(0.0);
        d.h.at.x += far * goes;
        waddles(&mut d.h, far * goes * 1.5, bump(part(1.95, 2.6, t)));
        let lifts = hold(t - 2.35, TREADS - 2.35, 0.18, 0.10);
        d.h.foot[0].at += vec3(0.0, 0.18, 0.06) * lifts;
        let on = smooth(TREADS - 0.12, TREADS, t);
        d.h.foot[0].at += vec3(0.05, 0.05, 0.16) * on;
        d.h.lean.z += 0.10 * lifts;
        whistles(&mut d.h, t, -1.0, smooth(TREADS, TREADS + 0.2, t));
        c.score(t - self.dt, t, &[(DOWN, Sound::Tick, 1.2, 0.8), (DOWN + 0.2, Sound::Tick, 1.4, 0.4), (TREADS, Sound::Squeak, 1.3, 0.9), (1.4, Sound::Hum, 1.3, 0.35), (3.2, Sound::Hum, 1.0, 0.4)]);
        if self.now(1.6) || self.now(3.9) {
            c.fx.pop(Bit::Note, vec2(self.side * (self.apart + 0.35), 1.75), c.rng);
        }
        if self.now(3.3) {
            c.fx.pop(Bit::Note, vec2(-self.side * 0.45, 1.85), c.rng);
        }
        if self.now(TREADS) {
            c.soft.bounce(-1.2);
            self.settles(c);
        }
        t > 4.9
    }
    /// This is all that is left of it.
    #[optimize(size)]
    fn settles(&mut self, c: &mut Ctx) {
        if std::mem::replace(&mut self.done, true) {
            return;
        }
        let q = &self.card;
        c.memory.town.notes(Visitor { day: today(c.now), species: q.species, name: q.name, wear: q.wear, stage: q.stage as u8, temper: q.temper, gift: self.what + 1, door: q.door });
        c.memory.grow.gain(24 + self.what);
        if q.visit > 0 && q.door > 0 {
            let mut did = [0; 4];
            did.iter_mut().zip(&self.plan).for_each(|(d, p)| *d = p.number());
            let (gift, say) = (1 + c.rng.below(words::GIFTS.len()) as u8, c.rng.below(words::SLIPS.len()) as u8);
            *c.slip = Some(Slip { to: q.door, visit: q.visit, species: 1, name: c.memory.town.name, did, gift, say });
        }
        c.asks.push(Ask::Save);
    }

    /// Nobody says goodbye. Both turn away, both turn round, and each has seen that the other one has.
    #[optimize(size)]
    fn leaves(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const TURNS: f32 = 1.35;
        const CAUGHT: f32 = 2.05;
        const WALKS: f32 = 2.85;
        const IN: f32 = 3.75;
        self.shown = back_out(part(0.1, 0.4, t));
        self.open = 1.75 * smooth(0.35, 0.7, t) * (1.0 - smooth(IN + 0.1, IN + 0.35, t));
        d.h.at.x += self.last.h.at.x;
        for (p, m) in [(&mut d.h, 1.0), (&mut d.g, -1.0)] {
            // (Away from each other.)
            p.yaw = m * k!(t; 0 0.4, 0.3 0.4, 0.75 -1.15, 2.4 -1.15, 2.7 -1.2);
            waddles(p, t * 0.9, hold(t - 0.25, 0.55, 0.1, 0.1));
            face(p, &mien::SPEECHLESS, -0.7 * m, 0.3, smooth(0.3, 0.5, t));
            let back = hold(t - TURNS, CAUGHT + 0.42 - TURNS, 0.40, 0.09);
            p.yaw += m * 1.05 * back;
            p.head.y += m * 0.55 * back;
            face(p, &mien::SHY, 0.95 * m, 0.0, back);
            let caught = hold(t - CAUGHT + 0.05, 0.42, 0.04, 0.10);
            face(p, &mien::STARTLED, 0.95 * m, 0.0, caught);
            p.squash *= 1.0 + 0.09 * caught;
            p.tuft.x -= 0.5 * caught * m;
        }
        let out = smooth(WALKS, IN, t);
        d.gz = lerp(-0.12, -1.35, out);
        d.there = 1.0 - 0.22 * out - 0.78 * smooth(IN - 0.05, IN + 0.18, t);
        d.front = t < WALKS + 0.45;
        d.g.yaw = lerp(d.g.yaw, -3.0, smooth(WALKS - 0.1, WALKS + 0.25, t));
        waddles(&mut d.g, t * 1.7, hold(t - WALKS, IN + 0.2 - WALKS, 0.1, 0.1));
        d.g.squash *= 1.0 + 0.10 * bump(part(WALKS + 0.3, IN, t));
        c.score(t - self.dt, t, &[
            (0.12, Sound::Pop, 0.7, 0.4), (0.4, Sound::Squeak, 0.7, 0.4), (CAUGHT, Sound::Ga, 1.3, 0.4), (CAUGHT + 0.06, Sound::Ga, 1.6, 0.4), (WALKS + 0.1, Sound::Step, 1.0, 0.4), (WALKS + 0.4, Sound::Step, 1.1, 0.4),
            (WALKS + 0.7, Sound::Step, 1.0, 0.3), (IN + 0.33, Sound::Thud, 1.0, 0.7),
        ]);
        // (Where nobody is looking.)
        self.gift.size = 1.0;
        t > IN + 0.75
    }
    /// Home with them, and quickly.
    #[optimize(size)]
    fn hurries(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        let (from, there) = self.old.as_ref().map_or((d.gz, 0.0), |o| (o.0.gz, o.0.there));
        self.shown = self.shown.max(part(0.0, 0.15, t));
        // (It may stand open as it is.)
        self.open = self.open.max(1.75 * smooth(0.0, 0.25, t)).min(1.75 * (1.0 - smooth(HURRY - 0.2, HURRY - 0.02, t)));
        for x in [&mut self.corn, &mut self.gift] {
            x.size = x.size.min(1.0 - smooth(0.2, 0.5, t));
        }
        let out = smooth(0.15, 0.95, t);
        d.gz = lerp(from, -1.3, out);
        d.front = d.gz > -0.6;
        d.there = there.min(1.0 - 0.2 * out - 0.8 * smooth(0.90, 1.1, t));
        d.g.yaw = -3.0;
        waddles(&mut d.g, t * 3.2, 1.0);
        d.g.wing.iter_mut().for_each(|w| w.raise += 0.9);
        face(&mut d.h, &mien::SURPRISED, 0.8, 0.0, 1.0);
        c.score(t - self.dt, t, &[(0.02, Sound::Pop, 0.7, 0.4), (0.25, Sound::Step, 1.3, 0.4), (0.5, Sound::Step, 1.4, 0.4), (0.75, Sound::Step, 1.3, 0.4), (HURRY - 0.05, Sound::Thud, 1.1, 0.7)]);
        t >= HURRY
    }

    /// It has found something. Whoever that was need not come again. The door is not locked.
    #[optimize(size)]
    fn after(&mut self, c: &mut Ctx, d: &mut Duo) -> bool {
        let t = self.u;
        const PICKS: f32 = 1.05;
        const TUCKS: f32 = 1.75;
        const AJAR: f32 = 5.35;
        let got = self.gift.size > 0.0 || self.gift.flat > 0.5;
        // (Sent home before that: there is nothing on the floor.)
        let end = if got { 6.6 } else { 2.9 };
        let far = if got { (self.falls() - 0.48).max(0.0) * (1.0 - smooth(end - 1.6, end - 1.0, t)) } else { 0.0 };
        d.there = 0.0;
        d.h.yaw = k!(t; 0 0.3, 0.5 0.1);
        d.h.at.x += far;
        self.shown = 1.0 - smooth(end - 0.3, end - 0.05, t);
        if !got {
            face(&mut d.h, &mien::SPEECHLESS, -0.6, 0.3, 1.0);
            if self.now(0.3) {
                self.says(c, false, "visit.after");
            }
        } else {
            // Left, right. Nobody.
            let look = k!(t; 0 0, 0.15 -1, 0.40 -1, 0.60 1, 0.85 1, 1.0 0);
            face(&mut d.h, &mien::SHY, look, 0.0, hold(t, 0.95, 0.1, 0.1));
            d.h.head.y += 0.40 * look;
            let bow = hold(t - PICKS + 0.22, 0.55, 0.20, 0.18);
            d.h.lean.x -= 0.45 * bow;
            d.h.lean.z -= 0.18 * bow;
            d.h.head.x -= 0.35 * bow;
            d.h.foot[0].at += vec3(0.05, 0.05, 0.16) * (1.0 - smooth(0.7, 0.9, t));
            // Up, and away under its wing.
            let (up, in_) = (smooth(PICKS, PICKS + 0.4, t), smooth(TUCKS - 0.25, TUCKS, t));
            d.h.wing[0].raise += 1.1 * hold(t - PICKS + 0.1, TUCKS - PICKS + 0.15, 0.2, 0.15);
            d.h.wing[0].swing += 0.9 * hold(t - PICKS + 0.1, TUCKS - PICKS, 0.2, 0.15);
            let from = vec3(self.falls(), 0.0, 0.55);
            let to = vec3(d.h.at.x + 0.72, 0.62, 0.45);
            let q = from.lerp(to, up).lerp(vec3(d.h.at.x + 0.60, 0.55, 0.0), in_);
            (self.gift.x, self.gift.y, self.gift.z) = (q.x, q.y, q.z);
            self.gift.flat = 1.0 - smooth(0.7, 0.95, t);
            self.gift.size = 1.0 - smooth(TUCKS - 0.12, TUCKS, t);
            // (Or it would be for good.)
            if self.gift.size <= 0.0 {
                self.gift = Thing { flat: 1.0, ..self.gift };
            }
            face(&mut d.h, &mien::SMUG, -0.7, 0.4, smooth(TUCKS - 0.1, TUCKS + 0.1, t));
            if self.now(TUCKS + 0.10) {
                self.says(c, false, "visit.found");
            }
            if self.now(TUCKS + 2.1) {
                self.says(c, false, "visit.after");
            }
            // What was that? Nothing.
            self.open = 0.42 * smooth(AJAR, AJAR + 0.5, t);
            let hears = hold(t - AJAR - 0.12, 0.9, 0.08, 0.2);
            face(&mut d.h, &mien::SHY, 0.9, 0.1, hears);
            c.score(t - self.dt, t, &[(PICKS, Sound::Pop, 1.5, 0.4), (TUCKS, Sound::Rustle, 1.2, 0.5), (AJAR, Sound::Squeak, 0.6, 0.6)]);
        }
        // Back to where it stood.
        let k = smooth(end - 1.6, end - 0.9, t);
        let to = self.goes * (1.0 - k);
        c.walk.x += to - self.moved;
        self.moved = to;
        if self.goes.abs() + far > 0.1 {
            waddles(&mut d.h, k * 2.0 * (self.goes.abs() + 0.3), bump(part(end - 1.6, end - 0.9, t)));
        }
        t > end
    }

    /// Which side, how far, and whether there is room: it goes aside for that.
    #[optimize(size)]
    fn begins(&mut self, c: &mut Ctx) {
        let host = body::size(&c.memory.grow);
        let mut g = Guest::new(self.card, Vec2::ZERO);
        self.much = if self.crate_.is_some() { (1.0 / host).min(1.25) } else { g.size() / host };
        let all = c.free(1.0) + c.free(-1.0);
        let half = 0.95 * self.much.max(0.9);
        let wide = (0.5 + 0.5 * self.much).max(0.86);
        self.apart = APART * wide;
        // (On a telephone they stand right at both edges, or one would have its face behind the other.)
        self.apart = self.apart.min(all - 0.84 - 0.87 * self.much.max(0.9)).max(1.10);
        self.side = c.side(self.apart + half, 0.90);
        // (To the left is less than nothing.)
        let lacks = |s: f32, needs: f32| (needs - c.free(s)).max(0.0);
        self.goes = (lacks(-self.side, 0.92) - lacks(self.side, self.apart + half)) * self.side;
        self.what = c.rng.below(8) as u8;
        self.corn.z = NEAR;
        if self.crate_.is_none() {
            (g.there, g.at) = (0.0, vec2(self.side * self.apart, BEHIND));
            *c.guest = Some(g);
        }
    }
    /// Its present lies here.
    fn falls(&self) -> f32 {
        0.47 * self.apart
    }
    /// Where the guest stands, on the stage.
    fn stands(&self) -> f32 {
        self.side * (self.apart + self.last.gx)
    }
    fn over(&self, at: Vec2) -> bool {
        let x = (at.x - self.stands()).abs();
        self.last.there > 0.9 && x < 0.62 * self.much && (0.0..1.75 * self.much).contains(&at.y)
    }
    fn on_corn(&self, at: Vec2) -> bool {
        self.corn.size > 0.9 && at.distance(vec2(self.side * (MIDDLE * self.apart + self.corn.x), 0.12 + self.corn.y)) < 0.30
    }
}

impl Act for Visit {
    fn name(&self) -> &'static str {
        NAME
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.begins(c);
        }
        // Somebody fills the screen: no time for guests.
        if c.world.hush {
            return Flow::Done;
        }
        self.dt = c.dt;
        self.t += c.dt;
        self.u += c.dt;
        for t in [&mut self.talks.1, &mut self.shy, &mut self.shaken] {
            *t += c.dt;
        }
        let top = (c.spot.y - c.area.y) / c.unit - 0.2;
        self.stop.step(c, vec2(self.side * (self.apart + 0.30), (2.42f32).min(top)), 2.0);
        for q in c.touches {
            match *q {
                Touch::Home if !matches!(self.at, At::Sent | At::After) => self.go(At::Sent),
                Touch::Down(p) if self.stop.hit(p) => match self.at {
                    At::Sent | At::After => return Flow::Done,
                    _ => self.go(At::Sent),
                },
                Touch::Down(p) if self.over(p) => {
                    (self.shy, self.shaken) = (0.0, 0.0);
                    let sound = if self.crate_.is_some() { Sound::Thud } else { Sound::DuangCheek };
                    c.cues.push(Cue { pan: 0.4 * self.side, ..Cue::new(sound, 0.8 * self.voice_of(true), 0.8) });
                    if let Some(g) = c.guest {
                        g.soft.shake(vec3(1.2, 0.5, 0.0));
                    }
                }
                Touch::Down(p) if self.on_corn(p) => {
                    self.corn.flat = 1.0;
                    c.sound(Sound::Kernel, 1.0, 0.7);
                }
                _ => {}
            }
        }
        let mut d = Duo::new();
        let over = match self.at {
            At::Enter => self.enters(c, &mut d),
            At::Plays(i) => match self.plan[i] {
                Mirror => self.mirror(c, &mut d),
                Back => self.back(c, &mut d),
                Corn => self.corn(c, &mut d),
                Peek => self.peek(c, &mut d),
                Inside => self.inside(c, &mut d),
            },
            At::Gift => self.gives(c, &mut d),
            At::Leaves => self.leaves(c, &mut d),
            At::Sent => self.hurries(c, &mut d),
            At::After => self.after(c, &mut d),
        };
        // From one part to the next they do not jump.
        if let Some((old, takes)) = self.old.as_ref().filter(|o| self.u < o.1) {
            let mixed = old.mix(&d, smooth(0.0, *takes, self.u));
            d = if self.at == At::Sent { Duo { gz: d.gz, there: d.there, ..mixed } } else { mixed };
        }
        // First it makes room, step by step.
        if self.at == At::Enter {
            let to = self.goes * smooth(0.0, 0.5, self.u);
            c.walk.x += to - self.moved;
            self.moved = to;
            waddles(&mut d.h, 1.4 * to.abs(), if self.goes.abs() > 0.05 { bump(part(0.0, 0.5, self.u)) } else { 0.0 });
        }
        if self.at == At::After {
            self.corn.size = 0.0;
        } else if matches!(self.at, At::Gift | At::Leaves) {
            // (What is left of the corn it has taken back while they looked at the sky.)
            glide(&mut self.corn.size, 0.0, 0.05, c.dt);
        }
        glide(&mut self.corn.flat, 0.0, 0.10, c.dt);
        self.last = d;
        // Poked: it looks at people, and gets half a step behind its host. In a box somebody says "bump".
        let shy = hold(self.shy, 1.5, 0.15, 0.3);
        face(&mut d.g, &mien::STARTLED, 0.2, 0.1, shy);
        d.g.beak *= 1.0 - shy;
        d.g.yaw *= 1.0 - 0.7 * shy;
        if self.crate_.is_none() {
            d.gx -= 0.32 * shy;
            d.gz -= 0.45 * shy;
            waddles(&mut d.g, self.shy, hold(self.shy, 0.4, 0.1, 0.1));
        }
        talks(if self.talks.0 { &mut d.g } else { &mut d.h }, self.talks.1);
        if let Some((guest, words, left)) = self.waits.take() {
            if left > c.dt {
                self.waits = Some((guest, words, left - c.dt));
            } else {
                self.speaks(c, guest, &words);
            }
        }
        self.hush -= c.dt;
        if self.hush < 0.0 && self.hush + c.dt >= 0.0 {
            c.bubble.hush();
        }
        // (With every knock the door shakes, and so does a box.)
        let shakes = 0.05 * (-10.0 * self.shaken).exp() * osc(self.shaken, 9.0);
        if self.side < 0.0 {
            (d.h, d.g) = (flipped(&d.h), flipped(&d.g));
            d.b.flaps.swap(0, 1);
        }
        *c.pose = d.h;
        let at = vec2(self.side * (self.apart + d.gx), d.gz);
        self.front = d.front;
        self.carton = Carton { at: vec3(at.x, d.g.at.y, d.gz - 0.10), size: d.there * self.much, ..guest::boxed(&d.g, &d.b, self.t) };
        if self.crate_.is_some() {
            self.carton.roll += shakes * (self.at != At::Enter) as u8 as f32;
            if d.there <= 0.01 {
                self.carton.size = 0.0;
            }
        } else if let Some(g) = c.guest {
            (g.pose, g.at, g.there, g.front) = (d.g, at, d.there, d.front);
        }
        if self.at == At::After {
            *c.guest = None;
        }
        if over {
            if self.at == At::After {
                return Flow::Done;
            }
            // (What it stood on it stands on still.)
            self.next();
        }
        Flow::Stay
    }
    fn firm(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.stop.hit(at) || on.is_none() && (self.over(at) || self.on_corn(at))
    }
    fn cross(&self) -> Option<Vec2> {
        self.stop.place()
    }
    fn room(&self) -> Room {
        let far = self.apart + 0.95 * self.much.max(0.9);
        let (left, right) = if self.side < 0.0 { (far, 1.25) } else { (1.25, far) };
        Room { left, right, up: 2.75, down: 0.45 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        let tall = if self.crate_.is_some() { 1.62 } else { 2.05 };
        if self.talks.0 { tall * self.much } else { 2.05 + p.at.y }
    }
    fn voice(&self) -> f32 {
        if self.talks.0 { self.stands() } else { self.side * self.last.h.at.x }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let stop = self.stop.packs(dt);
        stop || self.gone < PACKS && self.at != At::After
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let there = 1.0 - smooth(0.0, PACKS, self.gone);
        if there <= 0.0 || self.side == 0.0 {
            return;
        }
        let (s, apart) = (self.side, self.apart);
        let shakes = 0.05 * (-10.0 * self.shaken).exp() * osc(self.shaken, 9.0) * (self.at == At::Enter) as u8 as f32;
        if self.shown > 0.01 {
            let tall = (self.much * 1.02).max(0.9) * self.shown * there;
            let at = Affine3A::from_scale_rotation_translation(Vec3::splat(tall), Quat::from_rotation_z(shakes), vec3(s * apart, 0.0, BEHIND));
            self.door.draw(rig, &at, self.open, cam);
        }
        if self.corn.size > 0.01 {
            let q = &self.corn;
            let turn = Quat::from_rotation_y(s * q.spin + 9.0 * q.flat) * Quat::from_rotation_z(FRAC_PI_2 - 0.12);
            let at = vec3(s * (MIDDLE * apart + q.x), 0.15 + q.y + 0.14 * bump(q.flat), q.z);
            self.food.draw(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(1.45 * q.size * there), turn, at), 0.0, cam);
        }
        if self.gift.size > 0.01 {
            let q = &self.gift;
            let flat = 1.0 - 0.45 * q.flat;
            let at = Affine3A::from_scale_rotation_translation(vec3(1.1, flat, 1.1) * q.size * there, Quat::from_rotation_y(0.3 * q.spin), vec3(s * q.x, q.y, q.z));
            gifts::draw(self.what as usize, rig, &at, cam);
        }
        if let Some(q) = &self.chick {
            let q = if s < 0.0 { Chick { at: vec3(-q.at.x, q.at.y, q.at.z), yaw: -q.yaw, ..*q } } else { *q };
            q.draw(rig, cam);
        }
        if let Some(b) = &self.crate_ {
            b.warms(cam);
            b.draw(rig, &Carton { size: self.carton.size * there, ..self.carton }, cam);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let there = 1.0 - smooth(0.0, PACKS, self.gone);
        let mut dark = |x: f32, z: f32, wide: f32, k: f32| fx::shade(c, body, cam.at(vec3(x, 0.0, z)), vec2(wide, wide * 0.20) * cam.unit, 0.30 * k * there);
        if self.crate_.is_some() {
            dark(self.carton.at.x, self.carton.at.z, 0.92 * self.carton.size, 1.0 - 1.4 * self.carton.at.y.min(0.6));
        }
        let (s, corn) = (self.side, &self.corn);
        dark(s * (MIDDLE * self.apart + corn.x), corn.z, 0.32 * corn.size, 1.0 - corn.y.min(1.0));
        if let Some(q) = &self.chick {
            dark(s * q.at.x, q.at.z, 0.30, 1.0);
        }
        if self.shown > 0.5 {
            dark(s * self.apart, BEHIND, 0.8 * self.shown, 0.7);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.stop.draw(c, cam);
    }
}

// ---- who comes, and when ----

/// They let somebody in: that has begun.
fn neighbour(p: &mut Pet) -> Option<Box<dyn Act>> {
    let t = &p.memory.town;
    // Who was not here last; and nobody to whom its door is shut.
    let last = t.guests.iter().rev().map(|g| g.door).find(|d| (1..=boxed::MANY).contains(d));
    let mut all: Vec<u32> = (1..=boxed::MANY).filter(|d| !t.shut.contains(d)).collect();
    if all.len() > 1 {
        all.retain(|d| Some(*d) != last);
    }
    let door = if all.is_empty() { return None } else { *p.rng.pick(&all) };
    p.memory.town.day = today(p.now);
    let card = boxed::neighbour(door);
    let plan = Visit::plans(p, &card);
    p.slip = None;
    Some(Box::new(Visit::new(card, plan)))
}
/// It stands about, and somebody is there (`town::due`): does a neighbour come?
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (t, unix) = (&p.memory.town, p.now.unix);
    if !t.hung() || p.young() {
        return None;
    }
    // The first one comes within a minute after its plate was hung up. Later there is a chance every ten minutes, and nobody waits in line.
    let comes = if t.day == 0 {
        unix.rem_euclid(40.0) < 1.5
    } else {
        today(p.now) >= t.day.saturating_add(DAYS) && unix.rem_euclid(600.0) < 3.0 && Rng::new((unix / 600.0) as u64 ^ t.door as u64).chance(1.0 / 6.0)
    };
    if comes { neighbour(p) } else { None }
}
/// People have called for one.
pub(crate) fn knocks(p: &mut Pet) -> Option<Box<dyn Act>> {
    neighbour(p)
}
/// Somebody has come with this card (`Pet::mail`). True: they are let in, and that has begun (`Pet::play`).
pub(crate) fn comes(p: &mut Pet, c: Card) -> bool {
    let unix = p.now.unix;
    if p.doing() == NAME || (0.0..60.0).contains(&(unix - p.brain.visited)) {
        // Whoever comes too late hears it through the door.
        if p.words().is_none() && !p.hidden && !p.busy() || p.doing() == NAME && p.words().is_none() {
            grow::says(p, "visit.busy");
        }
        return false;
    }
    if p.hidden || p.world.hush || p.gone().is_some() || p.asleep() || p.busy() || p.held() || p.act.strays() || matches!(p.doing(), "egg" | "bye" | "leave") || p.mood.band() == Band::Gloom {
        return false;
    }
    p.brain.visited = unix;
    let plan = Visit::plans(p, &c);
    p.play(Box::new(Visit::new(c, plan)), 0.35);
    true
}

/// For the studio and for tests: what they do ("mirror", "back", "corn", "peek", "inside"; or "+" between them; "" for nothing), and who comes
/// ("fluff", "lanky", "box", "box2", "box3", or a kind of animal; else a grown duck): "mirror", "corn:box2", "peek:cat".
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (what, who) = with.split_once(':').unwrap_or((with, ""));
    let mut plan = Vec::new();
    for w in what.split('+').filter(|w| !w.is_empty()) {
        plan.push(match w { "mirror" => Mirror, "back" => Back, "corn" => Corn, "peek" => Peek, "inside" => Inside, _ => return None });
    }
    let boxes = plan.iter().any(|p| matches!(p, Peek | Inside));
    let friend = Card { species: 1, name: [1, 1], wear: 2, stage: Stage::Grown, temper: 3, can: 31, door: 123_456, visit: 77 };
    let card = match who {
        "fluff" => Card { stage: Stage::Fluff, wear: 0, temper: 5, ..friend },
        "lanky" => Card { stage: Stage::Lanky, wear: 3, temper: 4, ..friend },
        "" if boxes => boxed::neighbour(1),
        "" => friend,
        "box" => boxed::neighbour(1),
        "box2" => boxed::neighbour(2),
        "box3" => boxed::neighbour(3),
        _ => Card { species: words::SPECIES.iter().position(|s| *s == who).unwrap_or(0) as u8, ..friend },
    };
    if boxes && card.species == 1 {
        return None;
    }
    Some(Box::new(Visit::new(card, plan)))
}
