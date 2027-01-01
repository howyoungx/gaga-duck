//! Their pointer rests on its face, and nobody has said anything about a staring match: it is in one. It holds its breath, it trembles, one
//! eye blinks for the other. Then it turns round once, and has two eyes of paper on, which can do that for as long as they like; behind
//! them it snores. Whoever moves before that has lost. Afterwards one of them does not blink, and has an eye on people.
use super::{calm, pointer};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow, Touch};
use crate::face::Eye;
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::pet::{Means, Pet};
use crate::pose::Pose;
use crate::props::popup;
use crate::rig::{Cam, Dot, Hook, Part, Region, Rig};
use crate::synth::Sound;
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Mat3A, Quat, Vec2, Vec3};
use std::cell::{Cell, OnceCell};
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "stare";

/// The pointer has to rest there for so long (seconds), within so many pixels. And from then on: so many are a move.
const RESTS: f64 = 2.5;
const STILL: f32 = 6.0;
const MOVES: f32 = 14.0;
/// So often within an hour; but whoever comes back so soon after one gets another one.
const HOUR: f64 = 3600.0;
const REVENGE: f64 = 60.0;

/// When it blinks with one eye, says something about its tears, turns round. That takes so long, and in the middle of it the paper goes on.
const BLINKS: f32 = 4.0;
const WEEPS: f32 = 6.2;
const TURNS: f32 = 8.4;
const TURN: f32 = 1.0;
/// Behind the paper: how long a breath is, how often there is one.
const BREATH: f32 = 3.3;
const SLEEPS: f32 = 3.0 * BREATH;
/// At the end: one eye is over its beak and is blown away, is up there, and wakes it; it says that this was a draw. How long the eye stays.
const BLOWN: f32 = 1.05;
const LANDS: f32 = 1.55;
const DRAW: f32 = 2.95;
const STAYS: f32 = 11.0;
/// How large the paper is, and which way each of them looks.
const R: f32 = 0.168;
const ASTRAY: [Vec2; 2] = [vec2(0.75, 0.55), vec2(-0.55, -0.50)];

type Lines = [&'static str; 4];
const BEGIN: Lines = ["比瞪眼。已经开始了。", "看什么看。比就比。", "预备。早就开始了。", "先眨的是小狗。"];
const BLINK: Lines = ["没眨。左眼替右眼眨的。", "没眨。它俩换班。", "那叫点头，不叫眨。", "左眼先去探个路。"];
const WEEP: Lines = ["这不是眼泪，是眼睛出汗。", "风大。屋里的风。", "眼睛自己洗个澡。", "没撑着。我爱这样。"];
const WON: Lines = ["你动了。我赢了。", "动了动了动了！", "手滑也算。我赢。", "赢了。眼睛一点不酸。"];
const AWAKE: Lines = ["没睡。你看，开着呢。", "两只都开着，你数。", "在看你。一直在看。", "呼……我没打呼。"];
const GONE: Lines = ["那只眼先走了，不算我。", "它下班了，我没有。", "掉了也算在看。", "那只去看脸了。"];
const EVEN: Lines = ["平手。……我让的。", "平手。我还没用力。", "没输。也没睡。", "算你一半，我一半。"];
const THIRD: Lines = ["这只不眨，专门看你。", "它值班，我歇会儿。", "别戳，它盯着你呢。", "三只眼，赢你两只。"];

/// Where the pointer rests, since when, and whether that has begun one already; when the last ones were, and when the last one was over.
#[derive(Clone, Copy, Debug)]
pub struct Tally {
    at: Vec2,
    since: f64,
    spent: bool,
    shown: [f64; 2],
    over: f64,
}
impl Default for Tally {
    fn default() -> Self {
        Tally { at: Vec2::ZERO, since: f64::MAX, spent: false, shown: [f64::MIN; 2], over: f64::MIN }
    }
}

impl Tally {
    /// As long as the pointer stays where it is, it means nothing.
    pub fn spend(&mut self) {
        self.spent = true;
    }
}

/// In every tick: does somebody stare at it?
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (now, scale) = (p.now.unix, p.area().scale);
    let at = p.hand.pointer.filter(|_| p.means != Means::Touch)?;
    let s = &mut p.brain.daily.stares;
    if s.at.distance(at) > STILL * scale {
        (s.at, s.since, s.spent) = (at, now, false);
    }
    if p.doing() == NAME {
        let s = &mut p.brain.daily.stares;
        (s.over, s.spent) = (now, true);
        return None;
    }
    // (Whoever has gone and left it lying there does not stare.)
    let s = p.brain.daily.stares;
    let rests = !s.spent && (RESTS..HOUR).contains(&(now - s.since)) && p.world.quiet < 8.0;
    if !rests || p.doing() != "idle" || p.hand.busy() || p.brain.menu > 0.0 || p.words().is_some() || p.young() || !calm(p) {
        return None;
    }
    let again = (0.0..REVENGE).contains(&(now - s.over));
    let face = |r| matches!(r, Region::Head | Region::CheekL | Region::CheekR | Region::Beak);
    let on = at - p.corner();
    if !again && now - s.shown[1] < HOUR || !p.rig.pick(on.x, on.y).is_some_and(|h| face(h.0)) {
        return None;
    }
    let s = &mut p.brain.daily.stares;
    if !again {
        s.shown = [now, s.shown[0]];
    }
    s.spent = true;
    Some(Box::new(Stare::new(Some(at))))
}

/// Where a paper eye is stuck. (0: on the right of the picture.)
#[derive(Clone, Copy, PartialEq, Debug)]
enum Seat { Eye(usize), Cheek(usize), Beak, Brow, Floor(f32) }

/// One of them: on its way from one place to the other, since so many seconds, for so long.
#[derive(Clone, Copy)]
struct Paper { from: Seat, to: Seat, t: f32, long: f32 }

#[derive(Clone, Copy, PartialEq)]
enum Leg { Stares, Turns, Sleeps, Won, Even }

pub struct Stare {
    leg: Leg,
    t: f32,
    /// Where the hand rests that it plays against, once there is one; and where one may be about to rest, for how long by now.
    hand: Option<Vec2>,
    rests: (Vec2, f32),
    touch: bool,
    paper: Option<[Paper; 2]>,
    /// How far the pointer has gone before the paper eyes, where it was; how many seconds ago it has noticed; it answers only so often.
    waved: (f32, Option<Vec2>),
    heard: Option<f32>,
    answers: u32,
    /// A paper eye was knocked off: seconds since then, and which side peeps out now.
    peeps: (f32, usize),
    /// The one on its forehead was pressed: seconds since then.
    poked: f32,
    looks: Vec2,
    from: Pose,
    /// Cut short, it shrinks: 1 to 0.
    out: f32,
    spots: OnceCell<[Dot; 5]>,
    seen: Cell<[Vec2; 2]>,
}

/// Says one of these; the very first time the first.
fn tells(c: &mut Ctx, name: &'static str, all: &Lines) {
    if c.settings.talk {
        let i = c.bags.open(name, 0, all.len(), c.rng);
        c.say(all[i]);
    }
}

impl Stare {
    /// `hand`: where the pointer rests (desktop pixels). None: somebody has asked for it, and is still on the way.
    pub fn new(hand: Option<Vec2>) -> Self {
        Stare {
            leg: Leg::Stares, t: 0.0, hand, rests: (Vec2::ZERO, 0.0), touch: false, paper: None, waved: (0.0, None), heard: None, answers: 0,
            peeps: (9.0, 0), poked: 9.0, looks: Vec2::ZERO, from: Pose::default(), out: 1.0, spots: OnceCell::new(), seen: Cell::new([Vec2::MAX; 2]),
        }
    }
    fn turn(&mut self, leg: Leg, c: &Ctx) {
        (self.leg, self.t, self.from) = (leg, 0.0, c.was);
    }
    fn put(&mut self, i: usize, to: Seat, long: f32) {
        if let Some(p) = &mut self.paper {
            p[i] = Paper { from: p[i].to, to, t: 0.0, long };
        }
    }
    /// Which paper eye is there?
    fn hit(&self, at: Vec2) -> Option<usize> {
        self.paper?;
        (0..2).find(|i| self.seen.get()[*i].distance(at) < 1.15 * R)
    }
    /// Has the one who stares back moved?
    fn moved(&mut self, c: &Ctx) -> bool {
        if self.touch {
            return c.touches.iter().any(|t| matches!(t, Touch::Down(_)));
        }
        let px = c.area.scale;
        match (self.hand, c.hand.pointer) {
            (Some(h), Some(p)) => h.distance(p) > MOVES * px,
            (Some(_), None) => true,
            (None, Some(p)) => {
                self.rests = if self.rests.0.distance(p) > STILL * px { (p, 0.0) } else { (self.rests.0, self.rests.1 + c.dt) };
                if self.rests.1 > 0.5 && pointer(c).is_some_and(|q| q.distance(vec2(0.0, look::EYE[1])) < 0.8) {
                    self.hand = Some(p);
                }
                false
            }
            _ => false,
        }
    }
    /// Its own eyes stare: so wide (0 to 1), and right at that place.
    fn stares(&self, c: &mut Ctx, wide: f32) {
        let q = pointer(c).map_or(Vec2::ZERO, |p| p - vec2(0.0, look::EYE[1]));
        let f = &mut c.pose.face;
        f.eye = [Eye { upper: lerp(1.0, 1.22, wide), lower: lerp(1.0, 1.16, wide), size: lerp(1.0, 1.12, wide), ..Eye::OPEN }; 2];
        let near = if self.touch || c.hand.pointer.is_none() { 0.0 } else { smooth(0.34, 0.12, q.x.abs()) * smooth(0.55, 0.25, q.y.abs()) };
        let way = q / (q.length() + 0.45);
        f.look = [way.x * 1.2 * (1.0 - near), way.y * 1.2];
        f.cross = 2.4 * near;
        (f.smile, f.brow, f.worry, f.pupil) = (-0.25, 0.9, -0.7, lerp(1.0, 0.82, wide));
    }

    fn goes_on(&mut self, c: &mut Ctx) -> Flow {
        let (t, was) = (self.t, self.t - c.dt);
        let at = |x: f32| t >= x && was < x;
        c.pose.curious = 0.0;
        let downs = c.touches.iter().filter_map(|q| if let Touch::Down(p) = q { Some(*p) } else { None }).last();
        let hit = downs.and_then(|p| self.hit(p));
        match self.leg {
            Leg::Stares => {
                if at(0.0) || t == c.dt {
                    c.sound(Sound::Squeak, 0.8, 0.3);
                }
                if at(0.22) { tells(c, "stare.begin", &BEGIN) }
                if at(BLINKS + 0.12) { tells(c, "stare.blink", &BLINK) }
                if at(BLINKS) { c.sound(Sound::Plop, 1.8, 0.25) }
                if at(WEEPS) { tells(c, "stare.weep", &WEEP) }
                if at(WEEPS) || at(WEEPS + 0.8) || at(WEEPS + 1.5) {
                    c.fx.pop(Bit::Drop, vec2(0.52, 1.16), c.rng);
                }
                if t > 0.3 && self.moved(c) {
                    self.turn(Leg::Won, c);
                    return self.goes_on(c);
                }
                self.stares(c, smooth(0.0, 0.25, t) * lerp(0.62, 1.0, part(0.25, 6.0, t)));
                let p = &mut *c.pose;
                p.life = 0.0;
                let hard = smooth(3.0, TURNS, t);
                p.at.x += lerp(0.004, 0.020, hard) * smooth(2.8, 3.1, t) * osc(t, 11.0);
                p.face.blush = lerp(0.7, 1.4, smooth(4.6, 6.0, t));
                p.face.tears = smooth(5.2, 7.0, t);
                p.flush = 0.55 * smooth(5.5, TURNS, t);
                p.cheek = [0.75 * smooth(4.8, 6.4, t); 2];
                p.head.x += 0.05 * hard;
                p.lean.x += 0.06 * smooth(0.0, 0.3, t);
                p.tail.y += 0.4 * hard;
                // The one on the left, for both of them.
                let shut = hold(t - BLINKS, 0.17, 0.04, 0.05);
                p.face.eye[1] = p.face.eye[1].mix(p.face.eye[1].shut(), shut);
                if t >= TURNS { self.turn(Leg::Turns, c) }
            }
            Leg::Turns => {
                if t == c.dt || at(0.0) { c.sound(Sound::Puff, 0.9, 0.5) }
                if at(0.36) || at(0.52) { c.sound(Sound::Plop, if t < 0.5 { 1.2 } else { 1.5 }, 0.5) }
                if at(TURN - 0.05) { c.soft.bounce(-0.8) }
                let round = 0.5 * (smooth(0.0, 0.30, t) + smooth(TURN - 0.32, TURN - 0.02, t));
                if round >= 0.45 && self.paper.is_none() {
                    self.paper = Some([0, 1].map(|i| Paper { from: Seat::Eye(i), to: Seat::Eye(i), t: 1.0, long: 0.1 }));
                }
                self.stares(c, 0.5);
                let p = &mut *c.pose;
                mien::HUFFY.on(p, smooth(0.0, 0.06, t) * smooth(0.5, 0.45, t));
                mien::SMUG.looking(0.0, 0.0).on(p, smooth(0.5, 0.55, t));
                p.yaw = TAU * round;
                p.at.y += 0.10 * (bump(part(0.0, 0.30, t)) + bump(part(TURN - 0.32, TURN - 0.02, t)));
                // (With its back to us it has its wings at its face, and presses.)
                let busy = hold(t - 0.26, 0.40, 0.08, 0.08);
                p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (0.9 * busy, 0.9 * busy));
                p.head.x += (0.10 + 0.08 * osc(t, 6.0)) * busy;
                if t >= TURN {
                    self.waved = (0.0, c.hand.pointer);
                    self.turn(Leg::Sleeps, c);
                }
            }
            Leg::Sleeps => {
                self.sleeps(c, hit);
                if t >= SLEEPS && self.heard.is_none() && self.peeps.0 > 2.2 {
                    // One of those that are left, else the one that has gone first.
                    let i = self.paper.map_or(0, |p| p.iter().position(|p| matches!(p.to, Seat::Eye(_))).unwrap_or(0));
                    self.put(i, Seat::Beak, 0.5);
                    self.turn(Leg::Even, c);
                }
            }
            Leg::Won => {
                if t == 0.0 {
                    c.sound(Sound::Proud, 1.05, 0.7);
                    tells(c, "stare.won", &WON);
                }
                let side = pointer(c).map_or(1.0, |p| if p.x > 0.0 { -1.0 } else { 1.0 });
                let p = &mut *c.pose;
                p.life = 0.0;
                let up = hold(t, 1.0, 0.10, 0.18);
                mien::HAPPY.on(p, up);
                p.wing[0].raise = (1.75 + 0.15 * osc(t, 5.0)) * up;
                p.wing[1].raise = 0.6 * up;
                p.at.y += 0.14 * bump(part(0.0, 0.32, t));
                p.squash -= 0.05 * bump(part(0.32, 0.50, t));
                // And now, where nobody sees it: all that was saved up.
                let away = hold(t - 1.05, 1.55, 0.16, 0.20);
                p.yaw = side * 0.62 * away;
                p.head.y += side * 0.42 * away;
                p.head.x -= 0.08 * away;
                if away > 0.5 {
                    p.face = mien::SHY.looking(side * 0.6, -0.1).face;
                    let quick = 0.5 + 0.5 * (part(1.20, 2.30, t) * 12.0 * TAU).cos();
                    let e = Eye::OPEN;
                    p.face.eye = [e.shut().mix(e, quick); 2];
                    p.head.x += 0.03 * quick;
                }
                mien::SMUG.looking(-side * 0.3, 0.1).on(p, smooth(2.45, 2.6, t));
                if (0..6).any(|k| at(1.22 + 0.18 * k as f32)) { c.sound(Sound::Tick, 1.9, 0.12) }
                *c.pose = self.from.mix(c.pose, smooth(0.0, 0.08, t));
                if t > 3.7 { return Flow::Done }
            }
            Leg::Even => {
                self.even(c, hit);
                if t > STAYS + 0.3 { return Flow::Done }
            }
        }
        Flow::Stay
    }

    /// Two eyes of paper, wide open, and what goes on behind them.
    fn sleeps(&mut self, c: &mut Ctx, hit: Option<usize>) {
        let (t, was) = (self.t, self.t - c.dt);
        if let Some(i) = hit.filter(|i| self.paper.is_some_and(|p| p[*i].to == Seat::Eye(*i))) {
            self.put(i, Seat::Cheek(i), 0.32);
            self.peeps = (0.0, i);
            c.sound(Sound::Pop, 1.3, 0.6);
        }
        self.peeps.0 += c.dt;
        if self.peeps.0 >= 0.75 && self.peeps.0 - c.dt < 0.75 { tells(c, "stare.gone", &GONE) }
        // They wave at it. The third time gets through to it, a good while later.
        if let Some(p) = c.hand.pointer {
            let far = self.waved.1.map_or(0.0, |w| w.distance(p) / c.unit);
            self.waved = (self.waved.0 + far, Some(p));
        }
        if self.waved.0 > 1.8 && self.heard.is_none() && self.answers < 2 && self.peeps.0 > 2.5 && t > 1.4 {
            self.heard = Some(0.0);
        }
        let mut up = 0.0;
        if let Some(h) = &mut self.heard {
            *h += c.dt;
            up = hold(*h - 0.55, 2.1, 0.25, 0.6);
            let says = *h >= 0.7 && *h - c.dt < 0.7;
            if *h > 2.8 { (self.heard, self.waved.0, self.answers) = (None, 0.0, self.answers + 1) }
            if says {
                c.sound(Sound::Whisper, 0.85, 0.5);
                tells(c, "stare.awake", &AWAKE);
            }
        }
        let peep = hold(self.peeps.0 - 0.35, 1.5, 0.10, 0.30);
        let sleeps = smooth(0.7, 1.9, t) * (1.0 - 0.8 * up);
        let b = breath(t);
        if t > 1.2 && breath(was) <= 0.0 && b > 0.0 && self.heard.is_none() {
            c.sound(Sound::Snore, 1.15, 0.45);
        }
        if (0..3).any(|k| { let x = (k as f32 + 0.62) * BREATH; t >= x && was < x }) { c.fx.pop(Bit::Zed, vec2(0.55, 1.75), c.rng) }
        let p = &mut *c.pose;
        p.life = 0.0;
        mien::SMUG.looking(0.0, 0.0).on(p, 1.0 - sleeps);
        mien::ASLEEP.on(p, sleeps);
        p.face.eye = [Eye::ASLEEP; 2];
        p.beak = 0.10 * b * sleeps + 0.25 * up * (0.5 + 0.5 * osc(t, 5.0));
        p.breath = b * sleeps;
        p.squash -= (0.055 - 0.05 * b) * sleeps;
        p.head += vec3(-0.13 + 0.08 * b, 0.0, 0.12 + 0.05 * osc(t, 0.21)) * sleeps;
        p.lean.z += 0.05 * osc(t, 0.21) * sleeps;
        p.tuft.y += 0.35 * sleeps;
        if peep > 0.0 {
            // A slit, and somebody is there.
            let (i, look) = (self.peeps.1, pointer(c).map_or(0.0, |q| q.x.clamp(-0.8, 0.8)));
            let p = &mut *c.pose;
            p.face.eye[i] = Eye::ASLEEP.mix(Eye { upper: 0.05, lower: 0.62, ..Eye::OPEN }, peep);
            p.face.look = [look, 0.1];
        }
    }

    /// The last one slides down over its beak; that does not breathe well.
    fn even(&mut self, c: &mut Ctx, hit: Option<usize>) {
        let (t, was) = (self.t, self.t - c.dt);
        let at = |x: f32| t >= x && was < x;
        c.score(was, t, &[(0.02, Sound::Slide, 1.5, 0.3), (0.50, Sound::Plop, 0.9, 0.5), (0.62, Sound::Muffled, 0.9, 0.5), (BLOWN, Sound::Puff, 1.2, 0.8), (LANDS, Sound::Pop, 1.1, 0.7),
            (LANDS + 0.05, Sound::Surprise, 1.1, 0.6)]);
        let beak = self.paper.map_or(0, |p| p.iter().position(|p| matches!(p.to, Seat::Beak | Seat::Brow)).unwrap_or(0));
        if at(BLOWN) { self.put(beak, Seat::Brow, LANDS - BLOWN) }
        if at(LANDS) {
            self.put(1 - beak, Seat::Floor(if beak == 0 { -0.78 } else { 0.78 }), 0.45);
            c.soft.bounce(1.6);
        }
        if at(DRAW) { tells(c, "stare.even", &EVEN) }
        if hit == Some(beak) && t > DRAW + 0.4 && self.poked > 2.0 {
            self.poked = 0.0;
            c.sound(Sound::Squeak, 1.4, 0.4);
            tells(c, "stare.third", &THIRD);
        }
        self.poked += c.dt;
        // The paper one keeps an eye on them, now that nobody has to.
        let to = pointer(c).map_or(vec2(0.8 * osc(t, 0.23), -0.3), |q| (q - vec2(0.0, 1.62)) / (q.distance(vec2(0.0, 1.62)) + 0.35));
        self.looks += (to - self.looks) * (1.0 - (-c.dt / 0.07).exp());
        let p = &mut *c.pose;
        let sleeps = smooth(BLOWN + 0.10, BLOWN, t);
        let blows = part(0.55, BLOWN, t) * sleeps;
        p.life = smooth(DRAW + 0.8, DRAW + 1.6, t);
        if t < LANDS {
            mien::ASLEEP.on(p, 1.0);
            p.squash -= 0.055 * sleeps - 0.07 * blows;
            p.head += vec3(-0.05 + 0.18 * blows, 0.0, 0.10) * sleeps;
            p.cheek = [1.0 * smooth(0.5, 0.95, t) * sleeps; 2];
            p.flush = 0.4 * blows;
            p.at.x += 0.012 * osc(t, 12.0) * blows;
            let puff = bump(part(BLOWN, BLOWN + 0.28, t));
            (p.beak, p.face.purse) = (0.45 * puff, puff);
        } else {
            mien::STARTLED.on(p, smooth(DRAW - 0.45, DRAW - 0.6, t));
            // Left, right; both blink, and at once; nothing was the matter.
            let s = if t < LANDS + 0.45 { 0.0 } else if t < LANDS + 0.75 { -1.0 } else { 1.0 } * smooth(DRAW - 0.4, DRAW - 0.5, t);
            p.face.look = [s, 0.0];
            p.head.y += 0.32 * s;
            p.at.y += 0.13 * bump(part(LANDS, LANDS + 0.28, t));
            p.wing.iter_mut().for_each(|w| w.raise = 0.9 * hold(t - LANDS, 0.5, 0.06, 0.2));
            let shut = hold(t - DRAW + 0.45, 0.15, 0.05, 0.05) + hold(t - DRAW + 0.22, 0.15, 0.05, 0.05);
            p.face.eye = p.face.eye.map(|e| e.mix(e.shut(), shut));
            mien::SMUG.looking(0.75, 0.35).on(p, hold(t - DRAW + 0.05, 3.2, 0.1, 0.4));
            p.curious = smooth(DRAW + 3.2, DRAW + 3.8, t);
            let me = hold(self.poked, 2.0, 0.08, 0.25);
            if me > 0.0 {
                p.curious *= 1.0 - me;
                mien::SURPRISED.looking(0.0, 0.0).on(p, me);
                (p.beak, p.face.purse) = (p.beak * (1.0 - me), 0.0);
            }
        }
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.10, t));
    }

    /// Where such a place is now, which way it faces, how the paper lies there, and how large it is.
    fn seat(&self, rig: &Rig, cam: &Cam, s: Seat) -> (Vec3, Vec3, f32, f32) {
        let dots = self.spots.get_or_init(|| {
            let ([ex, ey], [cx, cy]) = (look::EYE, look::CHEEK);
            [(ex, ey + 0.028), (-ex, ey - 0.022), (cx - 0.02, cy - 0.12), (-cx + 0.02, cy - 0.12), (0.0, 1.60)].map(|(x, y)| {
                // (From in front of it onto its skin.)
                let mut p = vec3(x, y, 0.6);
                for _ in 0..3 { p.z = rig.lies(&rig.near(Part::Skin, p)).z }
                rig.near(Part::Skin, p)
            })
        });
        let on = |k: usize| rig.stands(&dots[k], cam);
        let hook = rig.hook(Hook::Beak);
        let ahead: Vec3 = rig.hook(Hook::Face).matrix3.z_axis.into();
        let ((at, n), roll, size) = match s {
            Seat::Eye(i) => (on(i), [-0.12, 0.12][i], 1.0),
            Seat::Cheek(i) => (on(2 + i), [0.5, -0.6][i], 0.92),
            Seat::Beak => ((hook.transform_point3(vec3(0.0, 0.015, 0.06)), ahead), 0.25, 1.0),
            Seat::Brow => (on(4), 0.10, 0.95),
            Seat::Floor(x) => ((vec3(x, 0.05, 0.45), vec3(0.0, 0.80, 0.60)), 0.4, 0.9),
        };
        (at, if matches!(s, Seat::Floor(_)) { n } else { n.lerp(ahead, 0.35).normalize_or(Vec3::Z) }, roll, size)
    }
}

/// In and out behind the paper: 0 to 1, with a rest.
fn breath(t: f32) -> f32 {
    let x = (t - 0.9).max(0.0) % BREATH / BREATH;
    if x < 0.45 { smooth(0.0, 0.45, x) } else { smooth(0.88, 0.50, x) }
}

impl Act for Stare {
    fn name(&self) -> &'static str {
        NAME
    }
    fn pace(&self) -> f32 {
        if self.leg == Leg::Sleeps && self.heard.is_none() || self.leg == Leg::Even && self.t > 4.0 { 30.0 } else { 60.0 }
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.hit(at).is_some() || self.touch && self.leg == Leg::Stares && on.is_some()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.touch = c.means == Means::Touch;
        if c.menu {
            return Flow::Done;
        }
        self.t += c.dt;
        self.paper.iter_mut().flatten().for_each(|p| p.t += c.dt);
        self.goes_on(c)
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.out -= dt / 0.18;
        self.paper.is_some() && self.out > 0.0
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let Some(paper) = self.paper else { return };
        let even = self.leg == Leg::Even;
        let mut seen = [Vec2::MAX; 2];
        for (i, p) in paper.iter().enumerate() {
            let k = part(0.0, p.long, p.t);
            let (a, b) = (self.seat(rig, cam, p.from), self.seat(rig, cam, p.to));
            let e = smooth(0.0, 1.0, k);
            let far = if p.to == Seat::Brow { vec3(0.55, 0.45, 0.5) } else if matches!(p.to, Seat::Floor(_)) { vec3(0.25 * [1.0, -1.0][i], 0.15, 0.35) } else { vec3(0.0, 0.0, 0.10) };
            let z = a.1.lerp(b.1, e).normalize_or(Vec3::Z);
            let at = a.0.lerp(b.0, e) + far * bump(k) + z * 0.085;
            let whirl = if p.to == Seat::Brow { TAU * e } else { 0.0 };
            let x = Vec3::Y.cross(z).normalize_or(Vec3::X);
            let turn = Mat3A::from_cols(x.into(), z.cross(x).into(), z.into()) * Mat3A::from_quat(Quat::from_rotation_z(lerp(a.2, b.2, e) + whirl));
            // A little bump as it sticks; at the very end it goes as it has come.
            let sticks = 1.0 + 0.22 * bump(part(p.long, p.long + 0.16, p.t));
            let r = R * lerp(a.3, b.3, e) * sticks * self.out.clamp(0.0, 1.0) * if even { smooth(STAYS + 0.25, STAYS, self.t) } else { 1.0 };
            if r < 0.01 { continue }
            let (look, shut) = if p.to == Seat::Brow {
                (Quat::from_rotation_z(-b.2).mul_vec3(self.looks.extend(0.0)).truncate(), hold(self.poked, 2.0, 0.07, 0.10))
            } else {
                (ASTRAY[i], 0.0)
            };
            let place = Affine3A { matrix3: turn, translation: at.into() };
            if shut < 0.7 {
                popup::card(rig, popup::Card::Ring, &(place * Affine3A::from_scale(vec3(r, r * (1.0 - 0.9 * shut), r))), cam);
            }
            popup::eye(rig, &place, r, look, shut, cam);
            seen[i] = cam.stage(cam.at(at));
        }
        self.seen.set(seen);
        let b = if self.leg == Leg::Sleeps { breath(self.t) } else { 0.0 };
        if b > 0.05 && self.heard.is_none() {
            let r = 0.125 * b * (1.0 + 0.04 * (self.t * 2.2 * PI).sin());
            popup::bubble(rig, rig.hook(Hook::Beak).transform_point3(vec3(0.13, 0.03, 0.02)) + vec3(0.8, -0.35, 0.5) * r, r, cam);
        }
    }
}
