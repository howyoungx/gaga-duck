//! It hangs up its door plate, and people turn the wheels of its name. Whatever they choose is wrong;
//! and as soon as they look away it turns them itself.
use super::big::{between, fetch, grasp, held, shifted, sized, Things, FETCH};
use super::keys::{k, osc, wings};
use super::together::stop::Stop;
use super::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::{self, Says};
use crate::mien;
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::plate::{self, Wheels, APART, HANDLE, POST, ROW, SIZE};
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::town::words;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// People have chosen "挂门牌": it has none yet, or turns it over. `again`: it is to have another name.
pub(crate) fn opens(p: &mut Pet, again: bool) -> Option<Box<dyn Act>> {
    Some(if again || p.memory.town.door == 0 { Box::new(Plate::new(again)) } else { Box::new(Turns::new(!p.memory.town.open)) })
}

pub const SAYS: Says = &[
    ("plate.ready", &["不去。……牌子在这儿。", "挂一下而已，不等谁。", "名字你转，我只管嫌。", "这不是门牌。是木头。"]),
    ("plate.new", &["换个名字，谁也不认识我。", "老朋友又得重新不熟。", "旧的那个，我也不熟。", "门牌号也换。省得找来。"]),
    ("plate.reads", &["字是歪的。留着吧。", "谁起的？算了，顺口。", "太长了，喊着喊着就饿了。", "这说的不是我。挺像。", "再转一格？随便你。"]),
    ("plate.sneaks", &["它自己转的。有风。", "我没碰。我碰的是空气。", "翅膀痒，路过了一下。", "你眨眼的时候它就这样了。"]),
    ("plate.nails", &["它自己站住的。", "钉子先动的手。", "没歪。是地歪了。", "脚不疼。它在跳舞。"]),
    ("plate.over", &["现在开始我不在。", "翻过去了。清静。", "谁找我？我也没见过我。", "不在就是不在。你别看我。"]),
    ("plate.open", &["开着通风。没别的意思。", "在是在，不一定理人。", "谁爱来谁来。几点来？", "翻回来了。它自己翻的。"]),
    ("guests.none", &["都没来过。清静。", "白纸也挺好看的。", "人太多，一个没记。", "这页留着垫桌脚。"]),
    ("guests.shows", &["谁来过？我可没记。", "评语不许看。挡着呢。", "字是路过的人写的。", "随便翻，别念出声。"]),
];

/// What it makes of each of the words: proud, sideways, as if nothing were, hungry, asleep, shy, dizzy, blissful, amused; on the second
/// wheel an office (`o`), something to eat (`f`), an insult (`x`).
const HOW: [&[u8]; 2] = [b"szcsshpccpphhcycpssspppdblzcphcyddslshzypdyyppcb", b"fxofxfoxoffffofxozoxxfofxofzofxfoyxfoxlfxofxxdfy"];

/// It does so, and has done so for `t` seconds. `s`: the side on which its plate is.
fn makes(p: &mut Pose, how: u8, t: f32, s: f32) {
    let k = hold(t, 1.7, 0.12, 0.35);
    match how {
        b'p' => {
            mien::SMUG.looking(0.0, 0.5).on(p, k);
            p.squash *= 1.0 + 0.07 * k;
            p.lean.x -= 0.12 * k;
            p.head.x += 0.18 * k;
            wings(p, 0.55 * k, -0.35 * k);
        }
        b's' => {
            mien::SPEECHLESS.on(p, k);
            p.face.look = [-0.9 * s * k, 0.1];
            p.head.y -= 0.42 * s * k;
            p.head.z += 0.07 * s * k;
        }
        b'c' => {
            mien::SMUG.looking(-0.9 * s, 0.6).on(p, k);
            p.head += vec3(0.10, -0.50 * s, 0.05 * osc(t, 2.0)) * k;
        }
        b'h' | b'f' => {
            // It smells at the word, and then nearly has a bite of it.
            mien::CRAVING.looking(0.6 * s, -0.8).on(p, k);
            let bites = hold(t - 0.55, 0.7, 0.1, 0.2);
            p.head += vec3(-0.30, 0.18 * s, -0.10 * s) * k;
            p.crane += vec3(0.05 * s, -0.04, 0.10) * bites;
            p.beak = lerp(p.beak, 0.15 + 0.75 * osc(t, 3.2).max(0.0), bites);
        }
        b'z' => mien::yawn(bump(part(0.0, 1.7, t))).on(p, k),
        b'y' => {
            mien::SHY.on(p, k);
            p.head.y -= 0.30 * s * k;
            p.roll += 0.03 * osc(t, 1.6) * k;
            p.tail.x += 0.5 * osc(t, 3.0) * k;
        }
        b'd' => {
            mien::dizzy(t).on(p, k);
            p.head.z += 0.16 * osc(t, 1.1) * k;
            p.lean.z += 0.06 * osc(t + 0.15, 1.1) * k;
        }
        b'b' => {
            mien::BLISS.on(p, k);
            p.squash *= 1.0 - 0.04 * k;
        }
        b'l' => {
            mien::laughing(t).on(p, k);
            p.at.y += 0.03 * osc(t, 5.0).abs() * k;
        }
        b'o' => {
            // Yes, chief: it salutes itself.
            mien::KEEN.looking(0.0, 0.35).on(p, k);
            p.face.tongue *= 1.0 - k;
            p.squash *= 1.0 + 0.06 * back_out(part(0.0, 0.25, t)) * k;
            p.wing[if s > 0.0 { 1 } else { 0 }].raise += 1.75 * back_out(part(0.05, 0.30, t)) * k;
        }
        _ => {
            mien::HUFFY.looking(0.7 * s, -0.5).on(p, k);
            p.head.y += 0.22 * osc(t, 2.2) * hold(t, 1.0, 0.1, 0.4);
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Comes,
    Turns,
    Nails,
}

/// Where it stands: so far to its side, so high, and before its feet.
const STANDS: Vec3 = vec3(0.55, POST, 0.90);
const COMES: f32 = 1.55;
/// One word further.
const CLICK: f32 = 0.18;
/// It reads a word as soon as the wheel has been still for so long.
const READS: f32 = 0.32;
/// Nobody goes on: when it does so itself (at most twice), and how long that takes: it looks, it reaches out, it has done it, it is back.
const SNEAKS: f32 = 3.0;
const SNEAK: [f32; 4] = [0.55, 1.10, 1.45, 1.80];
/// Nobody has touched it at all, or not any more: it nails it up.
const ALONE: f32 = 12.0;
const LEFT: f32 = 17.0;
/// Three blows, and one too many.
const BLOWS: [f32; 4] = [0.55, 1.15, 1.75, 2.45];
const WIPES: f32 = 4.0;
const LEANS: f32 = 5.35;
const GOES: f32 = 7.4;
const NAILED: f32 = GOES + 0.35 + FETCH;

/// From one part of a scene to the next its body does not jump: it goes over from how it stood.
#[derive(Default)]
pub(super) struct Seam {
    part: u8,
    u: f32,
    last: Option<Pose>,
    from: Option<Pose>,
}

impl Seam {
    pub(super) fn step(&mut self, part: u8, p: &mut Pose, dt: f32) {
        const TAKES: f32 = 0.26;
        self.u += dt;
        if part != self.part {
            (self.part, self.u, self.from) = (part, dt, self.last);
        }
        if let Some(from) = self.from.filter(|_| self.u < TAKES) {
            *p = from.mix(p, smooth(0.0, TAKES, self.u));
        }
        self.last = Some(*p);
    }
}

pub struct Plate {
    again: bool,
    part: Part,
    u: f32,
    s: f32,
    /// The words of the wheels; from where each has been going there, and since when. A wheel in somebody's fingers is where they are.
    to: [i32; 2],
    from: [f32; 2],
    since: [f32; 2],
    drag: Option<(usize, f32, f32, bool)>,
    last: usize,
    /// Seconds since anybody has done anything; and since it has read what is there now.
    idle: f32,
    touched: bool,
    read: Option<f32>,
    reads: u32,
    /// It does it itself, for so long; so often it has.
    sneak: Option<f32>,
    sneaks: u32,
    caught: f32,
    alone: bool,
    hand: Option<Vec2>,
    /// On the stage: the middle of the plate as people see it, how large it is there, and what a finger needs.
    mid: Vec2,
    large: f32,
    finger: f32,
    /// What it feels under the last blow.
    flat: f32,
    out: f32,
    seam: Seam,
    stop: Stop,
    holds: [Reach; 2],
    pose: Affine3A,
    things: Things,
}

impl Plate {
    pub fn new(again: bool) -> Self {
        Plate {
            again, part: Part::Comes, u: 0.0, s: 0.0, to: [0; 2], from: [0.0; 2], since: [9.0; 2], drag: None, last: 0, idle: 0.0, touched: false, read: None, reads: 0,
            sneak: None, sneaks: 0, caught: 9.0, alone: false, hand: None, mid: Vec2::ZERO, large: 1.0, finger: 0.48, flat: 1.0, out: 0.0, seam: Seam::default(), stop: Stop::default(), holds: Default::default(),
            pose: Affine3A::IDENTITY, things: Things::default(),
        }
    }
    fn at(&self, i: usize) -> f32 {
        match self.drag {
            Some((j, _, at, _)) if i == j => at,
            _ => lerp(self.from[i], self.to[i] as f32, back_out(self.since[i] / CLICK)),
        }
    }
    fn name(&self) -> [u16; 2] {
        [0, 1].map(|i| plate::word(i, self.to[i] as f32))
    }
    fn turns(&mut self, c: &mut Ctx, i: usize, by: i32) {
        self.from[i] = self.at(i);
        self.to[i] += by;
        (self.since[i], self.last, self.read) = (0.0, i, None);
        let up = c.rng.range(0.95, 1.15) + 0.15 * i as f32;
        c.sound(Tick, up, 0.8);
        c.sound(Switch, 1.5 * up, 0.35);
    }
    fn goes(&mut self, part: Part) {
        (self.part, self.u, self.drag, self.sneak) = (part, 0.0, None, None);
    }
    /// Which wheel is there. They are small: what lies above the upper one and below the lower one belongs to them, too.
    fn wheel(&self, p: Vec2) -> Option<usize> {
        let q = p - self.mid;
        let high = (0.5 * SIZE.y * self.large).max(self.finger);
        (q.x.abs() < 0.5 * SIZE.x * self.large + 0.05 && q.y.abs() < high).then_some((q.y < 0.0) as usize)
    }
    /// The hammer lies on the ground beside it, before its feet.
    fn lies(&self) -> Vec2 {
        vec2(self.mid.x - self.s * (0.5 * SIZE.x * self.large + 0.30), 0.02)
    }
    fn hammers(&self, p: Vec2) -> bool {
        self.part == Part::Turns && ((p - self.lies() - vec2(0.0, 0.08)).abs() - (0.5 * self.finger).max(0.26)).max_element() < 0.0
    }

    fn hand(&mut self, c: &mut Ctx) {
        let mut any = c.poke.is_some();
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.stop.hit(p) => {
                    // It was only a piece of wood.
                    self.out = GOES;
                    return;
                }
                Touch::Down(p) if self.hammers(p) => return self.nails(c),
                Touch::Down(p) => {
                    any = true;
                    if let Some(i) = self.wheel(p) {
                        self.drag = Some((i, p.y, self.at(i), false));
                    }
                }
                Touch::Move(p) => {
                    any = true;
                    if let Some((i, y, at, moved)) = self.drag {
                        let by = (y - p.y) / (ROW * self.large);
                        if moved || by.abs() > 0.35 {
                            let new = at + by;
                            if new.round() != at.round() {
                                c.sound(Tick, 1.0 + 0.15 * i as f32, 0.7);
                            }
                            self.to[i] = new.round() as i32;
                            (self.last, self.read) = (i, None);
                            self.drag = Some((i, p.y, new, true));
                        }
                    }
                }
                Touch::Up(_) => {
                    any = true;
                    if let Some((i, _, at, moved)) = self.drag.take() {
                        (self.from[i], self.since[i]) = (at, 0.0);
                        if moved {
                            self.to[i] = at.round() as i32;
                        } else {
                            self.since[i] = 9.0;
                            self.turns(c, i, 1);
                        }
                    }
                }
                Touch::Roll(p, by) => {
                    if let Some(i) = self.wheel(p) {
                        any = true;
                        self.turns(c, i, if by > 0.0 { 1 } else { -1 });
                    }
                }
                _ => {}
            }
        }
        if any {
            (self.idle, self.touched) = (0.0, true);
        }
        // Somebody stirs: it has not done anything.
        let was = std::mem::replace(&mut self.hand, c.hand.pointer);
        let stirs = any || matches!((was, self.hand), (Some(a), Some(b)) if a.distance(b) > 3.0);
        if stirs && self.sneak.is_some_and(|t| t < SNEAK[2]) {
            (self.sneak, self.caught) = (None, 0.0);
            c.sound(Squeak, 1.5, 0.4);
        }
    }

    fn nails(&mut self, c: &mut Ctx) {
        // From here on that is its name, whatever may come between.
        for i in 0..2 {
            self.from[i] = self.at(i);
            self.since[i] = 0.0;
        }
        c.memory.town.names(self.name(), c.rng);
        c.asks.push(Ask::Save);
        c.bubble.hush();
        self.goes(Part::Nails);
    }

    fn chooses(&mut self, c: &mut Ctx) {
        let (s, dt) = (self.s, c.dt);
        self.hand(c);
        if self.part != Part::Turns || self.out > 0.0 {
            return;
        }
        self.idle += dt;
        self.caught += dt;
        let still = self.drag.is_none() && self.since[self.last] > READS;
        // It reads it aloud, and finds something wrong with it.
        let how = HOW[self.last][self.name()[self.last] as usize];
        if still && self.read.is_none() && (self.touched || self.alone) {
            self.read = Some(0.0);
            self.reads += 1;
            let end = match how { b'p' | b'o' | b'l' => "！", b'z' | b'y' | b'd' => "……", b's' | b'x' => "？", _ => "。" };
            c.say(&format!("{}{end}", words::name(self.name())));
            c.sound(if matches!(how, b'p' | b'o') { Proud } else { Whisper }, 1.0, 0.45);
        }
        if let Some(t) = &mut self.read {
            let was = std::mem::replace(t, *t + dt);
            if was < 2.0 && *t >= 2.0 && self.reads % 3 == 1 && self.sneak.is_none() {
                grow::tell(c, "plate.reads");
            }
        }
        // They look elsewhere.
        if self.touched && still && self.sneaks < 2 && self.sneak.is_none() && self.idle > SNEAKS + 0.6 && self.caught > 2.0 {
            (self.sneak, self.sneaks) = (Some(0.0), self.sneaks + 1);
        }
        if let Some(t) = self.sneak {
            self.sneak = Some(t + dt).filter(|t| *t < SNEAK[3] + 1.4);
            if t < SNEAK[1] && t + dt >= SNEAK[1] {
                let i = self.sneaks as usize % 2;
                self.turns(c, i, 1);
                self.read = Some(0.0);
            }
            if t < SNEAK[3] && t + dt >= SNEAK[3] {
                grow::tell(c, "plate.sneaks");
                c.sound(Hum, 1.2, 0.4);
            }
        }
        if !self.touched && self.idle > ALONE && !self.alone {
            self.alone = true;
            self.turns(c, 1, 1);
        }
        if self.idle > if self.touched { LEFT } else { ALONE + 2.3 } {
            return self.nails(c);
        }

        let p = &mut *c.pose;
        // It stands beside it, and looks at what is there.
        mien::CALM.looking(0.55 * s, -0.75).on(p, 1.0);
        p.yaw += 0.18 * s;
        p.head += vec3(-0.12, 0.26 * s, -0.05 * s);
        // Nose first, and its beak goes with the words.
        if let Some(t) = self.read.filter(|_| self.sneak.is_none()) {
            let near = hold(t, 0.85, 0.12, 0.2);
            p.head += vec3(-0.20, 0.10 * s, -0.08 * s) * near;
            p.lean += vec3(0.10, 0.0, -0.06 * s) * near;
            p.beak = p.beak.max(0.42 * osc(t, 3.3).abs() * hold(t, 0.75, 0.05, 0.1));
            makes(p, how, t - 0.75, s);
        }
        let turned = self.since[self.last];
        p.at.y += 0.02 * bump(turned / 0.25);
        if let Some(t) = self.sneak {
            // You are not looking, are you.
            let (looks, after) = (hold(t, SNEAK[1], 0.1, 0.15), smooth(SNEAK[2], SNEAK[3], t));
            mien::SMUG.looking(0.0, 0.1).on(p, looks);
            p.head -= vec3(-0.10, 0.30 * s, 0.0) * looks;
            mien::SMUG.looking(-0.9 * s, 0.7).on(p, after);
            p.head += vec3(0.12, -0.52 * s, 0.05 * osc(t, 1.8)) * after;
            p.squash *= 1.0 - 0.04 * hold(t, SNEAK[2], 0.2, 0.2);
        }
        // Caught: both wings are behind its back, and it looks at the ceiling.
        let c_ = hold(self.caught, 1.5, 0.05, 0.3);
        mien::STARTLED.on(p, hold(self.caught, 0.35, 0.03, 0.15));
        mien::SMUG.looking(-0.7 * s, 0.9).on(p, smooth(0.25, 0.4, self.caught) * c_);
        p.at.y += 0.07 * bump(self.caught / 0.25);
        p.head.x += 0.20 * c_;
        for w in &mut p.wing {
            w.swing -= 0.7 * c_;
            w.raise += 0.15 * c_;
        }
    }

    /// Where the head of the hammer is, and where it is held; how much of the plate has gone into the ground, and how it leans.
    fn blows(&self) -> (Vec3, Vec3) {
        let (u, s) = (self.u, self.s);
        let top = STANDS.y * self.sunk() + SIZE.y;
        let hit = [vec3(0.50, top + 0.13, STANDS.z), vec3(0.90, top + 0.20, 0.62)];
        let up = [vec3(0.80, 1.55, 0.62), vec3(0.98, 1.10, 0.50)];
        let toe = [vec3(-0.33, 0.24, 0.72), vec3(-0.02, 0.52, 0.86)];
        let last = BLOWS[3];
        let k = BLOWS.iter().map(|b| hold(u - b + 0.42, 0.44, 0.26, 0.10).max(0.0)).fold(0.0, f32::max);
        let to = smooth(last - 0.42, last - 0.05, u);
        let low = |i: usize| hit[i].lerp(toe[i], to);
        // It starts from the ground, and lies there in the end.
        let first = smooth(0.0, 0.25, u);
        let on = |i: usize| (low(i).lerp(up[i], k) * vec3(s, 1.0, 1.0)).lerp(self.rests()[i], 1.0 - first);
        let (a, b) = (on(0), on(1));
        let b = a + (b - a).normalize_or(Vec3::X) * HANDLE;
        let falls = part(last + 0.10, last + 0.40, u);
        let down = self.rests();
        (a.lerp(down[0], falls * falls), b.lerp(down[1], falls))
    }
    fn rests(&self) -> [Vec3; 2] {
        let s = self.s;
        // Now and then it hops: there is something to be done with it.
        let t = (self.idle - 1.6).rem_euclid(4.0);
        let hop = if self.part == Part::Turns && self.idle > 1.6 { 0.10 * bump(t / 0.3) + 0.04 * bump((t - 0.3) / 0.2) } else { 0.0 };
        let head = vec3(-0.40 * s, 0.09 + hop, 1.02);
        [head, head + vec3(-0.35 * s, 0.03 + 0.8 * hop, 0.18).normalize() * HANDLE]
    }
    /// How much of its post still shows.
    fn sunk(&self) -> f32 {
        if self.part != Part::Nails {
            return 1.0;
        }
        1.0 - BLOWS[..3].iter().map(|b| smooth(*b, b + 0.05, self.u) * 0.30).sum::<f32>()
    }
    /// Leaning after the first blow, the other way after the second one; the third it does not wait for.
    fn leans(&self) -> f32 {
        if self.part != Part::Nails {
            return 0.0;
        }
        let u = self.u;
        let [a, b, c, _] = BLOWS;
        let wob = |t: f32| if t > 0.0 { (-t * 6.0).exp() * osc(t, 4.0) * 0.10 } else { 0.0 };
        self.s * (k!(u; 0.55 0, 0.62 0.24, 1.15 0.24, 1.22 -0.13, 1.75 -0.13, 1.92 0) + wob(u - a) + wob(u - b) + wob(u - c))
    }

    fn hits(&mut self, c: &mut Ctx) -> bool {
        let (u, s) = (self.u, self.s);
        let was = u - c.dt;
        let last = BLOWS[3];
        for (i, b) in BLOWS.iter().enumerate() {
            if was < *b && u >= *b {
                c.sound(Bonk, [1.0, 0.9, 1.15, 1.5][i], 0.8);
                c.sound(if i < 3 { Thud } else { Squeak }, [1.2, 1.1, 1.3, 0.8][i], 0.7);
                c.soft.bounce(-0.8);
                let at = if i < 3 { vec2(0.5 * s, 0.85) } else { vec2(-0.36 * s, 0.25) };
                c.fx.pop(if i < 3 { Bit::Puff } else { Bit::Star }, at, c.rng);
                c.fx.pop(if i < 3 { Bit::Puff } else { Bit::Star }, at, c.rng);
            }
        }
        // The second one goes right through the name: it is flat, and then it has had enough of that.
        let b = BLOWS[1];
        self.flat = 1.0 - 0.72 * smooth(b, b + 0.03, u) * smooth(b + 0.34, b + 0.30, u) + if u > b + 0.32 { 0.22 * (-(u - b - 0.32) * 7.0).exp() * osc(u - b - 0.32, 5.0) } else { 0.0 };
        c.score(was, u, &[
            (b + 0.31, DuangBelly, 1.4, 0.7), (last + 0.12, Surprise, 1.15, 0.8), (last + 0.45, Wronged, 1.1, 0.5), (last + 0.42, Trip, 1.2, 0.4), (WIPES + 0.2, Squeak, 1.3, 0.35), (WIPES + 0.5, Squeak, 1.5, 0.35),
            (WIPES + 1.02, Ga, 1.3, 0.5), (LEANS + 0.2, Hum, 1.1, 0.4), (GOES + 0.5, Rustle, 1.3, 0.4),
        ]);
        if was < last && u >= last {
            c.soft.kick(Node::Tuft, vec3(0.0, 4.0, 0.0));
        }
        if was < LEANS + 0.15 && u >= LEANS + 0.15 {
            grow::tell(c, "plate.nails");
        }
        let far = if s > 0.0 { 1 } else { 0 };
        let near = 1 - far;
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.6, 0.0);
        // It means business: its tongue is out, and for the last two it has its eyes shut.
        let works = smooth(0.0, 0.2, u) * smooth(last + 0.02, last - 0.02, u);
        mien::KEEN.looking(0.6 * s, -0.5).on(p, works);
        mien::BLISS.on(p, hold(u - BLOWS[2] + 0.30, 1.0, 0.1, 0.02));
        let up = BLOWS.iter().map(|b| hold(u - b + 0.42, 0.44, 0.26, 0.10)).fold(0.0, f32::max);
        let down = BLOWS.iter().map(|b| hold(u - b + 0.02, 0.25, 0.05, 0.18)).fold(0.0, f32::max);
        p.yaw += 0.22 * s * works;
        p.squash *= 1.0 + 0.07 * up - 0.09 * down;
        p.lean += vec3(0.16 * down - 0.10 * up, 0.0, 0.05 * s * up);
        p.head.x += 0.20 * up - 0.25 * down;
        // Its toe! It hops about on the other foot, and the toe is as large as a potato.
        let t = u - last;
        let hurts = smooth(0.0, 0.05, t) * smooth(WIPES - last, WIPES - last - 0.25, t);
        if hurts > 0.0 {
            mien::STARTLED.on(p, hold(t, 0.45, 0.02, 0.15));
            mien::WRONGED.on(p, smooth(0.35, 0.5, t) * hurts);
            let hop = (t - 0.12).max(0.0) / 0.34;
            let high = bump(hop.fract()) * smooth(1.45, 1.1, t) * (hop > 0.0) as u8 as f32;
            p.at.y += 0.20 * high;
            p.squash *= 1.0 + 0.05 * high * hurts;
            p.roll += 0.10 * s * hurts;
            p.swell.foot[far] = hurts * (0.75 + 0.22 * osc(t, 3.0));
            let f = &mut p.foot[far];
            f.at += vec3(-0.02 * s, 0.24, 0.16) * hurts;
            f.pitch += 0.75 * hurts;
            wings(p, 0.9 * hurts + 0.5 * high, 0.1);
        }
        // Nobody has seen that. It wipes it; somebody is looking; it only leans there.
        let wipes = hold(u - WIPES, 1.05, 0.2, 0.08);
        mien::BLISS.on(p, wipes);
        p.lean.z -= 0.09 * s * wipes;
        p.head += vec3(-0.18, 0.28 * s + 0.05 * osc(u, 2.6), -0.08 * s) * wipes;
        let seen = u - WIPES - 1.0;
        mien::STARTLED.on(p, hold(seen, 0.40, 0.04, 0.12));
        p.at.y += 0.05 * bump(seen / 0.2);
        let leans = hold(u - LEANS, GOES - LEANS, 0.22, 0.2);
        mien::SMUG.looking(-0.9 * s, 0.4).on(p, leans);
        p.lean.z -= 0.20 * s * leans;
        p.head += vec3(0.06, -0.42 * s, 0.06 * osc(u, 1.1) + 0.12 * s) * leans;
        p.foot[far].at += vec3(0.26 * s, 0.0, 0.14) * leans;
        p.foot[far].pitch -= 0.35 * leans;
        // Its wings: on the hammer; on the plate, to and fro; on its upper edge.
        let grip = smooth(0.05, 0.25, u) * smooth(last + 0.12, last, u);
        let (_, g) = self.blows();
        self.holds[near] = Reach { to: g, along: vec3(-0.4 * s, 0.5, 0.6).normalize(), out: vec3(s, 0.3, 0.3).normalize(), round: 0.05, grip };
        let rubs = wipes.max(hold(seen, 0.35, 0.05, 0.3)).max(leans);
        if rubs > 0.0 {
            let rub = vec3(s * (0.64 + 0.20 * osc(u, 2.6)), 0.46, STANDS.z + 0.20);
            let edge = vec3(0.88 * s, 0.60, STANDS.z - 0.04);
            self.holds[near] = Reach { to: rub.lerp(edge, smooth(WIPES + 1.0, WIPES + 1.2, u)), along: vec3(-0.5 * s, 0.1, 0.8).normalize(), out: vec3(0.3 * s, 0.9, 0.3).normalize(), round: 0.10, grip: rubs };
        }
        u >= GOES
    }

    /// Where the plate stands.
    fn stands(&self) -> Affine3A {
        let at = vec3(self.s * STANDS.x, STANDS.y * self.sunk(), STANDS.z);
        let dt = [0, 1].map(|i| bump(self.since[i] / 0.22)).into_iter().fold(0.0, f32::max);
        Affine3A::from_rotation_translation(Quat::from_rotation_z(self.leans()) * Quat::from_rotation_x(-0.10 + 0.05 * dt), at)
            * Affine3A::from_scale(vec3(1.0 + 0.06 * (1.0 - self.flat), 1.0 - 0.10 * (1.0 - self.flat), 1.0))
    }
}

impl Act for Plate {
    fn name(&self) -> &'static str {
        "plate"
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
    fn movable(&self) -> bool {
        false
    }
    fn pads(&self) -> bool {
        self.part == Part::Turns
    }
    fn grips(&self) -> bool {
        // (A finger that turns a wheel does not scroll the page.)
        self.part == Part::Turns
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 1.95, right: 1.95, up: 2.95, down: 0.55 }
    }
    fn cross(&self) -> Option<Vec2> {
        self.stop.place().filter(|_| self.part == Part::Turns && self.out <= 0.0)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.part == Part::Turns && self.out <= 0.0 && (self.stop.hit(at) || self.hammers(at) || self.wheel(at).is_some())
    }
    fn rolls(&self, at: Vec2) -> bool {
        self.part == Part::Turns && self.wheel(at).is_some()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let dt = c.dt;
        if self.s == 0.0 {
            // On the left, if there is room for it.
            self.s = if c.free(-1.0) < 1.25 && c.free(1.0) > c.free(-1.0) { 1.0 } else { -1.0 };
            let old = c.memory.town.name;
            let new = [0, 1].map(|i| c.rng.below(HOW[i].len()) as i32);
            self.to = [0, 1].map(|i| if self.again && (old[i] as usize) < HOW[i].len() { old[i] as i32 } else { new[i] });
            self.from = self.to.map(|n| n as f32);
        }
        self.u += dt;
        self.since.iter_mut().for_each(|t| *t += dt);
        self.holds = Default::default();
        let (u, s) = (self.u, self.s);
        self.finger = (48.0 * c.area.scale.max(c.letters) / c.unit).min(0.62);
        let cam = c.skin.cam;
        let stage = |p: Vec3| cam.stage(cam.at(p));
        let place = self.stands();
        self.mid = stage(place.transform_point3(vec3(0.0, 0.5 * SIZE.y, 0.05)));
        self.large = stage(place.transform_point3(vec3(0.5, 0.0, 0.05))).x - stage(place.transform_point3(vec3(-0.5, 0.0, 0.05))).x;

        let mut over = false;
        match self.part {
            Part::Comes => {
                if c.at(0.12) {
                    grow::tell(c, if self.again { "plate.new" } else { "plate.ready" });
                }
                fetch(c.pose, u - 0.25, s);
                let holds = smooth(0.55, 0.70, u) * smooth(COMES, COMES - 0.25, u);
                self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.50, 0.62, holds));
                mien::HUFFY.looking(-0.7 * s, 0.4).on(c.pose, hold(u, 0.45, 0.08, 0.15));
                c.score(u - dt, u, &[(0.75, Pop, 1.1, 0.4), (COMES - 0.08, Thud, 1.2, 0.7), (COMES, Bonk, 1.6, 0.3)]);
                if u > COMES {
                    self.goes(Part::Turns);
                    self.idle = 0.0;
                }
            }
            Part::Turns if self.out > 0.0 => {}
            Part::Turns => self.chooses(c),
            Part::Nails => {
                if u < GOES {
                    self.hits(c);
                } else {
                    self.out = u;
                }
                over = u > NAILED;
            }
        }
        if self.part == Part::Turns && self.out > 0.0 {
            self.out += dt;
            c.bubble.hush();
            over = self.out > NAILED;
        }
        if self.out > 0.0 {
            // Behind its back with it.
            let t = self.out - GOES;
            mien::SMUG.looking(-0.6 * s, 0.2).on(c.pose, hold(t, 1.4, 0.1, 0.2));
            fetch(c.pose, FETCH - (t - 0.30).max(0.0), s);
            let grip = smooth(0.0, 0.25, t) * smooth(0.95, 0.75, t);
            self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.50, 0.62, grip));
        }
        // One wing lies on its upper edge while they choose; or goes where it has no business.
        if self.part == Part::Turns && self.out <= 0.0 {
            let near = if s > 0.0 { 0 } else { 1 };
            let k = smooth(0.0, 0.3, u) * (1.0 - hold(self.caught, 1.5, 0.05, 0.3));
            let edge = vec3(0.86 * s, STANDS.y + SIZE.y - 0.06, STANDS.z - 0.04);
            let i = self.sneaks as usize % 2;
            let word = vec3((0.58 - 0.08 * i as f32) * s, STANDS.y + 0.5 * SIZE.y + [APART, -APART][i], STANDS.z + 0.12);
            let there = self.sneak.map_or(0.0, |t| smooth(SNEAK[0], SNEAK[1] - 0.08, t) * smooth(SNEAK[2] + 0.2, SNEAK[2], t));
            let flick = self.sneak.map_or(0.0, |t| smooth(SNEAK[1] - 0.04, SNEAK[1] + 0.08, t));
            let to = edge.lerp(word + Vec3::Y * (0.08 - 0.20 * flick), there);
            self.holds[near] = Reach { to, along: vec3(-0.5 * s, 0.1, 0.8).normalize(), out: vec3(0.3 * s, 0.9, 0.3).normalize(), round: 0.10, grip: k };
        }
        let up = vec2(s * (0.5 * SIZE.x * self.large + 0.52 + 0.08), (self.mid.y + 0.62).max(0.98));
        self.stop.step(c, up, if self.part == Part::Turns && self.out <= 0.0 { f32::INFINITY } else { 0.0 });
        self.pose = place;
        self.seam.step(if self.out > 0.0 { 3 } else { self.part as u8 }, c.pose, dt);
        if over { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        let (a, b) = (self.stop.packs(dt), self.things.pack(dt));
        a || b
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let wheels = Wheels { at: [self.at(0), self.at(1)], flat: [1.0, self.flat] };
        let hand = shifted(held(rig, vec3(0.0, -0.34, 0.14)), Vec3::ZERO, Quat::from_rotation_x(0.05));
        // It comes out from behind its back, and goes there again.
        let place = match (self.part, self.out > 0.0) {
            (Part::Comes, _) => {
                let u = self.u - 0.25;
                if u < 0.5 {
                    return;
                }
                let mut p = between(&hand, &self.pose, smooth(0.80, 1.28, u));
                p.translation.y += 0.22 * bump(part(0.80, 1.28, u));
                sized(p, smooth(0.45, 0.85, u))
            }
            (_, true) => {
                let t = self.out - GOES;
                if FETCH - (t - 0.30) < 0.5 {
                    return;
                }
                sized(between(&self.pose, &hand, smooth(0.0, 0.32, t)), smooth(0.92, 0.62, t))
            }
            _ => self.pose,
        };
        plate::draw(rig, &self.things.put(0, place), &wheels, if self.out > 0.0 { smooth(GOES + 0.3, GOES, self.out) * self.sunk() } else { self.sunk() }, cam);
        // The hammer hops out as soon as there is something to be nailed.
        let size = match self.part {
            Part::Comes => 0.0,
            Part::Turns => back_out(part(0.1, 0.4, self.u)) * if self.out > 0.0 { smooth(GOES + 0.3, GOES, self.out) } else { 1.0 },
            Part::Nails => smooth(WIPES + 0.2, WIPES - 0.1, self.u),
        };
        if size > 0.01 {
            let (head, grip) = if self.part == Part::Nails { self.blows() } else { (self.rests()[0], self.rests()[1]) };
            let put = self.things.put(1, Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_arc(Vec3::X, (grip - head).normalize_or(Vec3::X)), head));
            let (z, turn, at) = put.to_scale_rotation_translation();
            plate::hammer(rig, at, at + turn * Vec3::X, z.x, cam);
        }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.part != Part::Comes && self.out <= 0.0 {
            plate::shade(c, &self.pose, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.stop.draw(c, cam);
    }
}

// ---- turned over ----

/// It is thrown up here, and caught there; it is behind it, it looks over it, it has seen enough.
const FLIP: [f32; 2] = [1.35, 2.05];
const HIDES: f32 = 2.45;
const PEEKS: [f32; 2] = [3.30, 5.10];
const TURNED: f32 = 5.75;

/// The plate has a back: "不在". Then nobody comes, and all that is written down stays.
pub struct Turns {
    open: bool,
    t: f32,
    s: f32,
    at: [f32; 2],
    holds: [Reach; 2],
    things: Things,
}
impl Turns {
    /// `open`: with its name to the front from now on.
    pub fn new(open: bool) -> Self {
        Turns { open, t: 0.0, s: 0.0, at: [0.0; 2], holds: Default::default(), things: Things::default() }
    }
    /// Before its face, and how high its eyes are over it.
    fn high(&self) -> f32 {
        let peeks = hold(self.t - PEEKS[0], PEEKS[1] - PEEKS[0], 0.35, 0.15);
        smooth(HIDES, HIDES + 0.35, self.t) * smooth(TURNED + 0.25, TURNED, self.t) * (0.62 - 0.41 * peeks)
    }
}
impl Act for Turns {
    fn name(&self) -> &'static str {
        "plate"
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
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 1.95, right: 1.95, up: 3.0, down: 0.45 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.s == 0.0 {
            self.s = c.rng.sign();
            let t = &mut c.memory.town;
            if t.door == 0 {
                // (Only the studio gets here without one.)
                t.names([0, 0], c.rng);
            }
            t.open = self.open;
            self.at = t.name.map(|n| n as f32);
            c.asks.push(Ask::Save);
        }
        self.t = c.t;
        let (t, s) = (c.t, self.s);
        c.score(t - c.dt, t, &[
            (0.5, Pop, 1.1, 0.4), (FLIP[0], Whoosh, 1.2, 0.5), (FLIP[1], Thud, 1.3, 0.7), (FLIP[1] + 0.02, SquishIn, 1.2, 0.4), (HIDES, Slide, 1.4, 0.35),
            (PEEKS[0] + 0.1, if self.open { Hum } else { Whisper }, 1.2, 0.5), (PEEKS[1] - 0.05, Peep, 1.0, 0.25), (TURNED + 0.4, Rustle, 1.3, 0.4),
        ]);
        if c.at(PEEKS[0] + 0.35) {
            grow::tell(c, if self.open { "plate.open" } else { "plate.over" });
        }
        if c.at(FLIP[1]) {
            c.soft.bounce(-1.2);
        }
        let high = self.high();
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.7, 0.0);
        let away = (t - TURNED - 0.15).max(0.0);
        fetch(p, if away > 0.0 { FETCH - away } else { t }, s);
        // Up it goes; its head goes along, and its wings wait for it.
        let flies = hold(t - FLIP[0], FLIP[1] - FLIP[0], 0.12, 0.08);
        p.squash *= 1.0 - 0.08 * hold(t - FLIP[0] + 0.22, 0.25, 0.15, 0.08) + 0.06 * flies - 0.07 * hold(t - FLIP[1], 0.3, 0.05, 0.2);
        mien::SURPRISED.looking(0.0, 1.0).on(p, flies);
        p.head.x += 0.32 * flies;
        wings(p, p.wing[0].raise.max(0.9 * flies), 0.5 * flies);
        let shows = hold(t - FLIP[1], HIDES - FLIP[1] + 0.1, 0.1, 0.15);
        mien::SMUG.on(p, shows);
        // Nobody is here. (Only two eyes, once to this side and once to that one.) Or: is anybody coming?
        let hides = smooth(HIDES, HIDES + 0.3, t) * smooth(TURNED + 0.2, TURNED, t);
        p.squash *= 1.0 - 0.07 * hides;
        let side = k!(t; 3.55 0, 3.75 1, 4.25 1, 4.45 -1, 4.95 -1, 5.1 0) * s;
        let m = if self.open { mien::CURIOUS } else { mien::CALM };
        m.looking(0.95 * side, 0.15).on(p, hides);
        p.head.y += 0.22 * side * hides;
        p.head.x += 0.06 * hides;
        let grip = smooth(0.42, 0.58, t) * (1.0 - flies) * smooth(0.65, 0.5, away);
        self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.52, 0.62 + 0.75 * high, grip));
        if t > TURNED + 0.2 + FETCH { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let t = self.t;
        let away = (t - TURNED - 0.15).max(0.0);
        if t < 0.5 || FETCH - away < 0.5 {
            return;
        }
        let up = part(FLIP[0], FLIP[1], t);
        let turned = if self.open { PI } else { 0.0 } + PI * smooth(0.0, 1.0, up);
        let mid = held(rig, Vec3::ZERO);
        let y = lerp(0.62, 1.40, self.high() / 0.62) + 1.15 * 4.0 * up * (1.0 - up);
        // It turns about its own middle, over its side once, and head over heels, too.
        let place = Affine3A::from_rotation_translation(Quat::from_rotation_x(-0.06 + TAU * smooth(0.0, 1.0, up)) * Quat::from_rotation_y(turned), vec3(mid.translation.x, y, mid.translation.z.max(0.86) + 0.10));
        let place = Affine3A { matrix3: glam::Mat3A::from_quat(Quat::from_rotation_y(if t < 1.1 || away > 0.0 { mid.matrix3.x_axis.z.atan2(mid.matrix3.x_axis.x) * -1.0 } else { 0.0 })) * place.matrix3, ..place };
        let place = if t < 1.1 || away > 0.0 { Affine3A { translation: (mid.translation + mid.matrix3 * glam::Vec3A::new(0.0, 0.02, 0.14)).with_y(y), ..place } } else { place };
        let place = sized(place, smooth(0.45, 0.8, t) * smooth(0.62, 0.40, away)) * Affine3A::from_translation(vec3(0.0, -0.5 * SIZE.y, 0.0));
        plate::draw(rig, &self.things.put(0, place), &Wheels { at: self.at, flat: [1.0; 2] }, 0.0, cam);
    }
}

/// For the studio: "" and "new" from the start, "over" and "open" turned.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    Some(match with {
        "over" | "open" => Box::new(Turns::new(with == "open")),
        _ => Box::new(Plate::new(with == "new")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_makes_something_of_every_word() {
        for i in 0..2 {
            assert_eq!(HOW[i].len(), [words::FIRST, words::SECOND][i].len());
        }
    }
}
