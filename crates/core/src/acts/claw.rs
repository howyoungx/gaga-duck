//! Another program calls it, and it picks up its paper cup (who may, and how often: town/claw.rs). Not on the page.
//!
//! The cup hops up beside it and rings. It takes it, listens, does what is to be done, in its own way, and hangs up: whoever is at the other
//! end pulls the string in, and the cup is off with it. So people see at once that this was not its own idea.
use super::keys::{osc, wave, wig};
use super::{gesture, Act, Ctx, Flow, Room};
use crate::fx::Bit;
use crate::grow::Says;
use crate::mien;
use crate::pose::Pose;
use crate::props::cup;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::town::claw::{said, ACTS, BECAUSE};
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};

pub const NAME: &str = "claw";

/// (The first six in the order of town::claw::BECAUSE. New lines go to the end of the last one: others know them by their numbers.)
pub const SAYS: Says = &[
    ("claw.done", &["哦，做完了。一般。", "它说做完了，我没鼓掌。", "行，挂了。……还不错。", "做完啦？我是说，哦。", "收工了。我听累了。", "它挺得意。别夸它。"]),
    ("claw.failed", &["砸了？我早就没说。", "它说再试一次，我说随便。", "没成。线没断就行。", "出事了。不是我踩的。", "它喊得比我还响。"]),
    ("claw.need", &["找你的。我不转接第二遍。", "叫你过去，它急，我不急。", "接一下，我翅膀酸。", "它问你，不问我。哼。", "你的电话。话费算你的。"]),
    ("claw.still", &["还在弄。催也没用。", "它在忙，我替它坐着。", "没好呢。我先眯一会。", "它说快了，上回也这么说。", "还没完。反正不是我干。"]),
    ("claw.hello", &["喂。……推销的？", "听见了，别喊。", "打错了。……没打错？", "你好什么好，说事。", "哪位？声音挺小。"]),
    ("claw.night", &["它说晚安。我没说。", "挂了。它话真多。", "晚什么安，我不困。", "它先睡了。真不行。", "晚安。……刚才那句不算。"]),
    ("claw.act", &["听见了。就这一次。", "让我动我就动？……好吧。", "行行行，看好了。", "电话里还点节目。", "做就做，别到处说。"]),
    ("claw.not", &["占线。", "这根线我拿来晾毛了。", "听不见，我戴着帽子。", "信号不好。帽子挺好。", "它叫我动。我就不。"]),
    ("claw.on", &["喂？没人。等着。", "线很长，别踩。", "杯子我的，线也是我的。", "谁打来，我都说不在。", "通了。……又没声了。"]),
    ("claw.off", &["线收了。清净。", "杯子洗洗，喝水用。", "早该挂了，吵。", "谁也别找我。", "断了？断了好。"]),
];

#[derive(Clone, Copy, PartialEq)]
pub enum Then {
    /// Places in town::claw::ACTS and BECAUSE.
    Act(u8),
    Because(u8),
    /// It has heard what it is to do, and puts the cup on its head.
    Hat,
    /// People have just let others call: it tries whether anybody is there.
    On,
}

/// It takes the cup, has it at its ear, and has heard enough.
const TAKES: f32 = 0.72;
const EAR: f32 = 1.05;
const HEARD: f32 = 2.05;
/// How long the cup takes to be off.
const HANGS: f32 = 0.75;
/// Where the cup waits beside it, and where it lies against its head at rest (the middle of its mouth). To the right of the picture.
const BESIDE: Vec3 = vec3(1.02, 0.02, 0.45);
const CHEEK: Vec3 = vec3(0.67, 1.27, 0.26);
/// That way the bottom of the cup points there.
const OUT: Vec3 = vec3(0.90, -0.10, 0.42);
/// Where the string leaves the scene.
const END: f32 = 2.45;

pub struct Call {
    then: Then,
    words: u8,
    /// 1: the cup is on the right of the picture. 0: it has not begun.
    s: f32,
    t: f32,
    gone: f32,
    reach: [Reach; 2],
    /// How far the cup is on its way to its ear; to `spot` (where, and which way its bottom points there); onto its head; and off.
    ear: f32,
    out: f32,
    spot: (Vec3, Vec3),
    hat: f32,
    off: f32,
    hums: f32,
}

impl Call {
    pub fn new(then: Then, words: u8) -> Self {
        Call { then, words, s: 0.0, t: 0.0, gone: 0.0, reach: Default::default(), ear: 0.0, out: 0.0, spot: (Vec3::ZERO, Vec3::Y), hat: 0.0, off: 0.0, hums: 0.0 }
    }
    /// When it hangs up.
    fn over(&self) -> f32 {
        HEARD + match self.then {
            Then::Act(a) => 0.35 + lasts(ACTS[a as usize % ACTS.len()]),
            Then::Because(5) => 2.5,
            Then::Because(_) => 2.3,
            Then::Hat => 2.5,
            Then::On => 1.9,
        }
    }
    #[optimize(size)]
    fn listens(&mut self, c: &mut Ctx) {
        let (t, s, i) = (self.t, self.s, (self.s < 0.0) as usize);
        let on = self.then == Then::On;
        if !on {
            c.score(t - c.dt, t, &[(0.02, Sound::Pop, 1.3, 0.5), (0.16, Sound::Ding, 1.5, 0.45), (0.44, Sound::Tick, 2.0, 0.5), (TAKES, Sound::Flap, 1.2, 0.4)]);
            // Somebody very small talks in there.
            for k in 0..7 {
                if c.at(EAR + 0.12 + 0.12 * k as f32) {
                    let pitch = [1.9, 2.2, 1.8, 2.4, 2.0, 2.3, 1.7][k] * if self.then == Then::Because(1) { 0.75 } else { 1.0 };
                    c.sound(Sound::Peep, pitch, 0.22);
                }
            }
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        // It rings. That again.
        let rings = hold(t, TAKES + 0.2, 0.10, 0.2) * !on as u8 as f32;
        p.head.y += 0.35 * s * rings;
        mien::RESIGNED.looking(s, -0.8).on(p, rings);
        let talks = hold(t - EAR, HEARD - EAR, 0.15, 0.2);
        self.hums = if on { 0.0 } else { talks };
        // Its head leans against the cup, its eyes go to the ceiling.
        let at = smooth(TAKES, EAR, t);
        p.head.z -= 0.13 * s * at;
        p.lean.z -= 0.03 * s * at;
        mien::RESIGNED.looking(-0.4 * s, 0.9).on(p, smooth(EAR, EAR + 0.12, t));
        p.head.x -= 0.09 * (bump(part(1.45, 1.65, t)) + bump(part(1.72, 1.92, t))) * !on as u8 as f32;
        p.wing[i].raise += 0.5 * at;
    }
    #[optimize(size)]
    fn tells(&mut self, c: &mut Ctx, k: u8) {
        let (s, u) = (self.s, self.t - HEARD);
        let all = self.over() - HEARD;
        let was = u - c.dt;
        let at = |x: f32| u >= x && was < x;
        let away = |a: f32| smooth(a, a + 0.12, u) * smooth(all + 0.35, all, u);
        let p = &mut *c.pose;
        match k {
            0 => {
                // Done! Its whole behind is glad, and its face is, until it remembers who is looking. Behind it goes on.
                let glad = hold(u, 0.62, 0.08, 0.05);
                mien::HAPPY.on(p, glad);
                p.at.y += 0.13 * bump(part(0.04, 0.34, u)) + 0.07 * bump(part(0.34, 0.56, u));
                p.squash *= 1.0 + 0.06 * bump(part(0.0, 0.3, u));
                mien::RESIGNED.looking(-1.0 * s, 0.15).on(p, away(0.62));
                let w = osc(u, 4.6) * hold(u - 0.1, all - 0.1, 0.1, 0.5) * (1.0 - 0.7 * hold(u - 0.62, 0.45, 0.05, 0.2));
                p.tail.x += 1.4 * w;
                p.tail.y += 0.5 * hold(u, all, 0.1, 0.4);
                p.hips.x += 0.085 * w;
                p.lean.y -= 0.24 * w;
                p.head.y += 0.20 * w;
                if at(0.04) {
                    c.sound(Sound::Ga, 1.35, 0.6);
                    c.soft.bounce(1.2);
                }
                if at(0.1) {
                    c.fx.pop(Bit::Star, vec2(-0.7 * s, 1.9), c.rng);
                }
            }
            1 => {
                // It shouts in there. Away with it, as far as a wing goes; and there it goes on shouting.
                let far = hold(u, 1.55, 0.10, 0.3);
                self.out = far;
                self.spot = (vec3(1.00 * s + 0.03 * osc(u, 17.0) * far, 0.80 + 0.03 * osc(u, 13.0) * far, 0.62), vec3(0.9 * s, 0.25, 0.3));
                self.hums = 1.6 * far;
                p.lean.z += 0.16 * s * far;
                p.head.z += 0.20 * s * far;
                p.head.y -= 0.25 * s * far;
                p.tuft.x += 0.5 * osc(u, 9.0) * far;
                let mut loud = mien::TICKLED;
                (loud.beak, loud.face.smile, loud.face.purse) = (0.12, -0.7, 0.6);
                loud.on(p, hold(u, 1.05, 0.05, 0.1));
                // Is it over? One eye has a look.
                let mut peeps = mien::PINCHED.looking(s, 0.0);
                (peeps.beak, peeps.face.smile) = (0.05, -0.4);
                if s < 0.0 {
                    peeps.face.eye.swap(0, 1);
                }
                peeps.on(p, hold(u - 1.05, 0.5, 0.05, 0.1));
                mien::RESIGNED.looking(-0.3 * s, 0.0).on(p, away(1.5));
                if [0.05, 0.35, 0.65, 0.95].iter().any(|x| at(*x)) {
                    c.sound(Sound::Squeak, 1.5, 0.4);
                    c.fx.pop(Bit::Sweat, vec2(0.9 * s, 1.35), c.rng);
                }
            }
            2 => {
                // For you. It holds it out, and looks elsewhere. And once more: well?
                let gives = hold(u, all - 0.1, 0.22, 0.3);
                let shoves = bump(part(1.0, 1.3, u)) + bump(part(1.45, 1.75, u));
                self.out = gives;
                self.spot = (vec3(0.42 * s, 0.86 + 0.05 * shoves, 1.42 + 0.28 * shoves), vec3(0.42 * s, 0.10, -0.9));
                self.hums = 0.7 * gives;
                p.lean.x -= 0.10 * gives + 0.06 * shoves;
                p.head.y -= 0.55 * s * hold(u - 0.25, 1.75, 0.2, 0.2);
                p.head.x += 0.10 * gives;
                mien::RESIGNED.looking(-0.9 * s, 0.6).on(p, away(0.0));
                mien::HUFFY.looking(0.4 * s, 0.2).on(p, hold(u - 0.95, 0.95, 0.08, 0.1));
                if at(1.0) || at(1.45) {
                    c.sound(Sound::Tick, 0.9, 0.5);
                }
            }
            3 => {
                // It goes on and on. Its lids get heavy, its head too; that wakes it.
                let z = smooth(0.0, 1.35, u) * smooth(1.62, 1.55, u);
                self.hums = 0.5 * smooth(1.55, 0.2, u);
                mien::drowsy(0.45 + 0.55 * z).on(p, hold(u, 1.6, 0.2, 0.05));
                p.head.z -= 0.22 * s * z;
                p.head.x -= 0.20 * z;
                p.squash *= 1.0 - 0.06 * z;
                p.at.y += 0.05 * bump(part(1.55, 1.72, u));
                mien::SURPRISED.on(p, hold(u - 1.55, 0.35, 0.04, 0.1));
                mien::RESIGNED.looking(-0.8 * s, 0.2).on(p, away(1.85));
                if at(0.9) {
                    c.fx.pop(Bit::Zed, vec2(-0.6 * s, 1.75), c.rng);
                }
                if at(1.55) {
                    c.sound(Sound::Ga, 1.5, 0.4);
                    c.soft.bounce(1.5);
                }
            }
            4 => {
                // Who is that? It has a look into the cup, with one eye and with both.
                let looks = hold(u, 1.6, 0.2, 0.3);
                self.out = looks;
                self.spot = (vec3(0.40 * s, 0.84, 1.22), vec3(0.80 * s, -0.70, 0.35));
                p.lean.x -= 0.12 * looks;
                p.head.x -= 0.14 * looks;
                p.head.z += 0.16 * s * osc(u, 0.9) * looks;
                mien::SQUINT.looking(0.3 * s, -0.8).on(p, looks);
                mien::RESIGNED.looking(-0.9 * s, 0.1).on(p, away(1.6));
                if at(0.7) {
                    c.sound(Sound::Sniff, 1.1, 0.5);
                }
            }
            _ => {
                // It yawns into the cup: that is catching. And something soft, that nobody was meant to see.
                mien::YAWN.on(p, hold(u, 0.95, 0.25, 0.25));
                p.head.x += 0.18 * hold(u, 0.95, 0.3, 0.3);
                p.squash *= 1.0 + 0.05 * hold(u, 0.95, 0.3, 0.3);
                let soft = hold(u - 1.05, 0.95, 0.12, 0.10);
                mien::BLISS.on(p, soft);
                p.head.z -= 0.12 * s * soft;
                mien::HUFFY.looking(-0.8 * s, 0.2).on(p, away(2.0));
                if at(0.1) {
                    c.sound(Sound::Yawn, 1.1, 0.5);
                }
                if at(1.15) {
                    c.fx.pop(Bit::Heart, vec2(0.95 * s, 1.75), c.rng);
                }
            }
        }
    }
}

/// The way of its own cup from behind its back, on the right of the picture.
fn behind(t: f32) -> Vec3 {
    vec3(0.55, 0.60, -0.70).lerp(vec3(1.0, 0.68, 0.15), smooth(0.2, 0.6, t))
}

/// How long it takes for one of town::claw::ACTS.
fn lasts(act: &str) -> f32 {
    match act {
        "wave" | "shake" => 1.5,
        "nod" => 1.7,
        "hop" => 1.3,
        "flap" => 2.1,
        "shrug" => 1.2,
        "curl" => 1.3,
        _ => 1.6,
    }
}
/// And how it goes: with the cup between its cheek and its shoulder, for it needs its wings.
#[optimize(size)]
fn does(act: &str, p: &mut Pose, t: f32, s: f32) {
    let len = lasts(act);
    if !(0.0..len).contains(&t) {
        return;
    }
    let on = hold(t, len, 0.15, 0.2);
    match act {
        "wave" => wave(p, t, 1.4, (s > 0.0) as usize),
        "nod" | "flap" => _ = gesture::pose(act, p, t, s),
        "shake" => {
            let w = wig(t, 1.9, 0.1, 1.4);
            p.head.y += 0.80 * w;
            p.lean.y += 0.18 * w;
        }
        "hop" => {
            let (a, b) = (part(0.12, 0.55, t), part(0.62, 1.05, t));
            p.at.y += 0.34 * bump(a) + 0.26 * bump(b);
            p.squash *= 1.0 - 0.13 * (bump(part(0.0, 0.16, t)) + bump(part(0.52, 0.66, t)) + bump(part(1.02, 1.25, t))) + 0.09 * (bump(a) + bump(b));
            for w in &mut p.wing {
                w.raise += 0.8 * (bump(a) + bump(b));
            }
        }
        "shrug" => {
            for w in &mut p.wing {
                w.raise += 0.75 * on;
                w.swing += 0.5 * on;
            }
            p.squash *= 1.0 - 0.05 * on;
            p.crane.y -= 0.06 * on;
        }
        "curl" => {
            p.tuft.x += 1.1 * wig(t, 2.6, 0.15, 1.2);
            p.head.z += 0.16 * wig(t, 1.6, 0.1, 1.1);
        }
        _ => {
            // Down to its feet, nearly; the cup hears it all.
            p.lean.x -= 0.42 * on;
            p.head.x -= 0.35 * on;
            p.tail.y += 0.8 * on;
            p.wing[(s > 0.0) as usize].swing += 0.9 * on;
            p.wing[(s > 0.0) as usize].raise += 0.35 * on;
        }
    }
}

impl Act for Call {
    fn name(&self) -> &'static str {
        NAME
    }
    fn busy(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.s == 0.0 {
            self.s = c.side(2.4, 1.1);
        }
        let (was, s) = (self.t, self.s);
        self.t = c.t;
        let (t, over) = (self.t, self.over());
        let at = |x: f32| t >= x && was < x;
        (self.out, self.hat) = (0.0, 0.0);
        self.ear = smooth(if self.then == Then::On { 0.55 } else { TAKES }, EAR, t);
        self.listens(c);
        let speaks;
        let on = self.then == Then::On;
        let takes = if on { 0.35 } else { TAKES };
        let mut grip = smooth(takes - 0.25, takes, t);
        match self.then {
            Then::Because(k) => {
                self.tells(c, k % BECAUSE.len() as u8);
                speaks = HEARD + [0.75, 0.9, 0.35, 1.9, 0.75, 1.5][k as usize % BECAUSE.len()];
            }
            Then::Act(a) => {
                let act = ACTS[a as usize % ACTS.len()];
                let u = t - HEARD - 0.25;
                speaks = HEARD - 0.1;
                let free = smooth(HEARD, HEARD + 0.2, t);
                let p = &mut *c.pose;
                p.head.z -= 0.16 * s * free * smooth(over, over - 0.2, t);
                mien::RESIGNED.looking(0.0, -0.1).on(p, free);
                does(act, p, u, s);
                if act == "curl" {
                    mien::SMUG.on(p, hold(u, 1.3, 0.1, 0.1));
                }
                grip *= 1.0 - free * smooth(over + 0.1, over - 0.1, t);
                match act {
                    "hop" => c.score(was, t, &[(HEARD + 0.37, Sound::Flap, 1.1, 0.4), (HEARD + 0.8, Sound::Thud, 1.3, 0.5), (HEARD + 1.3, Sound::Thud, 1.4, 0.4)]),
                    "flap" => c.score(was, t, &[(HEARD + 0.7, Sound::Flap, 1.0, 0.5), (HEARD + 0.95, Sound::Flap, 1.06, 0.5), (HEARD + 1.2, Sound::Flap, 1.0, 0.5), (HEARD + 1.45, Sound::Flap, 1.0, 0.4)]),
                    _ => {}
                }
            }
            Then::Hat => {
                // Yes, yes. And up it goes.
                let u = t - HEARD;
                self.hat = smooth(0.0, 0.35, u);
                grip *= smooth(0.55, 0.38, u);
                speaks = HEARD + 0.6;
                let p = &mut *c.pose;
                p.wing[(s < 0.0) as usize].raise += 0.9 * hold(u, 0.7, 0.2, 0.25);
                mien::SMUG.looking(0.7 * s, 0.1).on(p, smooth(0.35, 0.5, u) * smooth(2.5, 2.4, u));
                p.squash *= 1.0 - 0.06 * bump(part(0.33, 0.5, u));
                p.head.z += 0.07 * osc(u - 0.6, 0.9) * hold(u - 0.6, 1.8, 0.2, 0.2);
                // They pull at it at the other end. Its hat!
                mien::SURPRISED.looking(s, 0.4).on(p, smooth(2.45, 2.55, u));
                p.head.y += 0.4 * s * smooth(2.5, 2.7, u);
                p.head.z -= 0.18 * s * bump(part(2.42, 2.75, u));
                if at(HEARD + 0.35) {
                    c.sound(Sound::Bonk, 1.5, 0.4);
                    c.soft.kick(Node::Head, vec3(0.0, -1.0, 0.0));
                }
            }
            Then::On => {
                let u = t - HEARD;
                speaks = HEARD - 0.35;
                self.out = hold(u - 0.35, 1.3, 0.25, 0.25);
                self.spot = (vec3(0.40 * s, 0.84, 1.22), vec3(0.80 * s, -0.70, 0.35));
                let p = &mut *c.pose;
                mien::CURIOUS.looking(0.5 * s, 0.6).on(p, hold(t - EAR, 1.3, 0.1, 0.1));
                // Not a sound. It has a look inside.
                p.head.x -= 0.14 * self.out;
                p.lean.x -= 0.12 * self.out;
                mien::SQUINT.looking(0.3 * s, -0.8).on(p, self.out);
                mien::SMUG.looking(-0.6 * s, 0.1).on(p, smooth(1.75, 1.9, u));
                if at(0.1) {
                    c.sound(Sound::Rustle, 1.2, 0.5);
                }
            }
        }
        if at(speaks) {
            if let Some(words) = said(self.words) {
                c.say(words);
            }
        }
        // It hangs up. (Its own cup it puts away behind itself.)
        self.off = part(over, over + HANGS, t);
        grip *= smooth(over + 0.12, over, t);
        if at(over + 0.05) && self.then != Then::On {
            c.sound(Sound::Whoosh, 1.5, 0.5);
        }
        let p = &mut *c.pose;
        let bye = hold(t - over, HANGS, 0.08, 0.3);
        if self.then != Then::Hat {
            p.wing[(s < 0.0) as usize].raise += 0.7 * bye;
            p.head.z += 0.10 * s * bye;
        }
        // The wing holds it from below, a little further out than its mouth.
        let ear = Rig::place(&c.was, (CHEEK + OUT * 0.22) * vec3(s, 1.0, 1.0)) - Vec3::Y * 0.14;
        let spot = self.spot.0 + self.spot.1.normalize_or(Vec3::Y) * cup::TALL * 0.5 - Vec3::Y * 0.12;
        let beside = if on { behind(t) * vec3(s, 1.0, 1.0) } else { vec3(BESIDE.x * s, 0.35, BESIDE.z) };
        let mut to = beside.lerp(ear, self.ear).lerp(spot, self.out);
        to = to.lerp(Rig::place(&c.was, vec3(0.30 * s, 1.85, 0.2)), self.hat);
        let one = Reach { to, along: vec3(0.35 * s, 0.75, 0.35), out: vec3(0.75 * s, -0.3, 0.6), round: 0.15, grip };
        self.reach = if s > 0.0 { [one, Reach::default()] } else { [Reach::default(), one] };
        if t < over + HANGS + 0.15 { Flow::Stay } else { Flow::Done }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.s != 0.0 && self.off < 1.0 && self.gone < 0.2
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    /// (With a hat it is taller.)
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y + 0.22 * self.hat * (1.0 - self.off)
    }
    fn room(&self) -> Room {
        let far = |s: f32| if self.s == s { 2.7 } else { 1.75 };
        Room { left: far(-1.0), right: far(1.0), ..Room::default() }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let (t, s) = (self.t, self.s);
        if s == 0.0 || self.off >= 1.0 {
            return;
        }
        let side = vec3(s, 1.0, 1.0);
        let on = self.then == Then::On;
        let up = |to: Vec3| Quat::from_rotation_arc(Vec3::Y, to.normalize_or(Vec3::Y));
        let mut size = smooth(0.2, 0.0, self.gone);
        // It hops up beside it, and rings; or comes out from behind its back.
        let (mut at, mut turn) = if on {
            size *= smooth(0.1, 0.35, t);
            (behind(t) * side, up(vec3(0.6 * s, 0.6, 0.0)))
        } else {
            size *= back_out(part(0.0, 0.22, t));
            let rings = hold(t - 0.14, 0.56, 0.05, 0.1);
            (BESIDE * side + Vec3::Y * 0.20 * (bump(part(0.0, 0.2, t)) + 0.7 * bump(part(0.22, 0.42, t)) + 0.5 * bump(part(0.44, 0.62, t))), Quat::from_rotation_z(0.30 * osc(t, 7.0) * rings))
        };
        let head = rig.hook(Hook::Face);
        let ear = head.transform_point3(CHEEK * side - rig.rest(Hook::Face));
        let k = self.ear;
        at = at.lerp(ear, k) + vec3(0.10 * s, 0.05, 0.25) * bump(k);
        turn = turn.slerp(Quat::from_mat3a(&head.matrix3).normalize() * up(OUT * side), k);
        if self.hums > 0.0 {
            turn *= Quat::from_rotation_x(0.05 * self.hums * osc(t, 15.0));
        }
        (at, turn) = (at.lerp(self.spot.0, self.out), turn.slerp(up(self.spot.1), self.out));
        if self.hat > 0.0 {
            let crown = rig.hook(Hook::Crown);
            let k = self.hat;
            at = at.lerp(crown.transform_point3(vec3(0.10 * s, -0.04, 0.05)), k) + vec3(0.25 * s, 0.25, 0.25) * bump(k);
            turn = turn.slerp(Quat::from_mat3a(&crown.matrix3).normalize() * Quat::from_rotation_z(-0.16 * s), k);
        }
        let end = vec3(END * s, 0.03, 0.25);
        let e = self.off;
        if on {
            // Back to where it was.
            at = at.lerp(vec3(0.55 * s, 0.75, -0.75), smooth(0.0, 0.6, e));
            size *= smooth(0.75, 0.35, e);
        } else if e > 0.0 {
            // First the string gets tight, then it goes.
            let go = part(0.12, 1.0, e).powi(2);
            at = at.lerp(end + Vec3::Y * 0.1, go) + Vec3::Y * 0.35 * bump(go.sqrt());
            turn = turn.slerp(up(vec3(s, 0.15, 0.0)), smooth(0.0, 0.3, e)) * Quat::from_rotation_y(9.0 * go);
            size *= smooth(1.0, 0.82, e);
        }
        if size < 0.03 {
            return;
        }
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
        cup::cup(rig, &place, cam);
        let (from, way) = (place.transform_point3(Vec3::Y * cup::TALL), place.transform_vector3(Vec3::Y).normalize_or(Vec3::Y));
        // It hangs down and trails off over the ground; pulled, it is a straight line.
        let far = from.distance(end);
        let tight = smooth(0.0, 0.15, e) * !on as u8 as f32;
        let by = [(from + way * 0.45 * far).max(vec3(-9.0, 0.03, -9.0)).lerp(from.lerp(end, 0.33), tight), vec3(lerp(from.x, end.x, 0.55), 0.03, end.z).lerp(from.lerp(end, 0.66), tight)];
        let end = if on { end * vec3(smooth(0.2, 0.7, t), 1.0, 1.0) } else { end };
        if size > 0.5 && !(on && t < 0.5) {
            cup::string(rig, from, by, end, self.hums, t, cam);
        }
    }
}

/// For the studio: one of town::claw::ACTS or BECAUSE, "refused" or "on"; ":3" behind it is which of its lines it says (1: the first of all).
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (what, words) = with.split_once(':').unwrap_or((with, "1"));
    let then = match what {
        "on" => Then::On,
        crate::town::claw::REFUSED => Then::Hat,
        "" => Then::Because(0),
        _ => match ACTS.iter().position(|a| *a == what) {
            Some(i) => Then::Act(i as u8),
            None => Then::Because(BECAUSE.iter().position(|b| *b == what)? as u8),
        },
    };
    Some(Box::new(Call::new(then, words.parse().ok()?)))
}
