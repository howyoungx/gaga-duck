//! What it has learned at school, and performs. It is there as soon as `together::school::READY` is.
//!
//! One thing for each class: it signs its name, a pea is gone, it holds a lecture. And three little moves of whoever is strong, grand, or
//! clever by now. By itself it does that without a sound; when people ask for it (`shows`) it is heard, and has a word to say about it.
use super::keys::osc;
use super::together::school::{self, things::{self, Kit}};
use super::{Act, Ctx, Flow, Room};
use crate::canvas::{ink, Canvas};
use crate::fx::Bit;
use crate::grow::{self, Says};
use crate::mien;
use crate::pet::Pet;
use crate::props::bar::pea;
use crate::props::board::{Board, Side, Stuff};
use crate::props::chick::Chick;
use crate::props::{crayon, popup};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::synth::Sound;
use crate::text;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
enum What {
    Signs,
    Pea,
    Teaches,
    Muscle,
    Curl,
    Glasses,
}
use What::*;
const LEARNT: [What; 3] = [Signs, Pea, Teaches];
/// Whoever has so much of something shows it now and then.
const MUCH: u32 = 8;

/// By itself, now and then (`big::pick`): it throws its own dice for that, and only if it has learned something.
pub(crate) fn plays(p: &mut Pet) -> Option<Box<dyn Act>> {
    let [clever, strong, grand] = grow::traits(&p.memory);
    let mut may = LEARNT[..(p.memory.grow.class as usize / 4).min(3)].to_vec();
    may.extend([(clever, Glasses), (strong, Muscle), (grand, Curl)].iter().filter(|q| q.0 >= MUCH).map(|q| q.1));
    if !school::READY || may.is_empty() || !p.rng.chance(0.2) {
        return None;
    }
    let what = *p.rng.pick(&may);
    Some(Box::new(Skill::new(what, false)))
}
/// People would like to see it.
pub(crate) fn shows(p: &mut Pet) -> Option<Box<dyn Act>> {
    let n = (p.memory.grow.class as usize / 4).min(3);
    if n == 0 {
        return None;
    }
    let k = p.bags.draw("skill", n, &mut p.rng);
    Some(Box::new(Skill::new(LEARNT[k], true)))
}
/// There is something to show: only then the menu has a line for that.
pub fn learned(p: &Pet) -> bool {
    p.memory.grow.class >= 4
}
/// For the studio: "signs", "pea", "teaches", "muscle", "curl", "glasses".
pub fn by_name(name: &str) -> Option<Box<dyn Act>> {
    let k = ["signs", "pea", "teaches", "muscle", "curl", "glasses"].iter().position(|n| *n == name)?;
    Some(Box::new(Skill::new([Signs, Pea, Teaches, Muscle, Curl, Glasses][k], true)))
}

/// What it says at school stands in the `DEED` of that.
pub const SAYS: Says = &[
    ("skill.signs", &["签名。很贵的，拿好。", "笔画多，你慢慢认。", "这是草书。鸭子书。", "反的才是真的。"]),
    ("skill.pea", &["没了。不许看脸。", "豆？什么豆。", "这叫本事，不叫偷吃。", "它去旅行了。很近。"]),
    ("skill.teaches", &["听懂了吧？都闭眼想呢。", "这节讲圆。讲完了。", "讲得太好，都睡了。", "圆，就是我这样的。"]),
];

pub struct Skill {
    what: What,
    loud: bool,
    kit: Option<Kit>,
    paper: Option<Board>,
    reach: [Reach; 2],
    t: f32,
    gone: f32,
}
const PAPER: Vec2 = vec2(0.84, 0.66);
/// Up with what it has written; and once more, the right way round.
const UP: f32 = 3.0;
const TURNS: f32 = 5.2;
/// It covers the pea; blows; opens its wings.
const COVERS: f32 = 1.2;
const BLOWS: f32 = 2.4;
const OPENS: f32 = 2.9;
const SLEEPS: f32 = 5.4;

impl Skill {
    fn new(what: What, loud: bool) -> Self {
        Skill {
            what, loud, kit: (what == Teaches).then(Kit::new), paper: (what == Signs).then(|| Board::new(PAPER, -0.5 * PAPER.y, Stuff::Paper)), reach: Default::default(), t: 0.0, gone: 0.0,
        }
    }
    fn lasts(&self) -> f32 {
        match self.what { Signs => 7.6, Pea => 6.6, Teaches => 8.6, _ => 2.3 }
    }
    /// How much of its things is there.
    fn there(&self) -> f32 {
        smooth(0.0, 0.3, self.t) * smooth(0.0, 0.3, self.lasts() - self.t) * (1.0 - smooth(0.0, 0.2, self.gone))
    }
    #[optimize(size)]
    fn says(&self, c: &mut Ctx, at: f32, what: &str) {
        if self.loud && c.at(at) {
            grow::tell(c, what);
        }
    }
    fn hears(&self, c: &mut Ctx, notes: &[(f32, Sound, f32, f32)]) {
        if self.loud {
            c.score(c.t - c.dt, c.t, notes);
        }
    }
    #[optimize(size)]
    fn signs(&mut self, c: &mut Ctx) {
        let t = self.t;
        self.hears(c, &[(0.05, Sound::Rustle, 1.1, 0.5), (0.7, Sound::Tick, 1.7, 0.4), (0.95, Sound::Tick, 1.8, 0.4), (1.25, Sound::Tick, 1.6, 0.4), (1.6, Sound::Tick, 1.8, 0.4), (2.0, Sound::Tick, 1.7, 0.4), (2.4, Sound::Tick, 1.5, 0.5), (UP, Sound::Board, 1.1, 0.6), (UP + 0.4, Sound::Ga, 1.0, 0.6), (TURNS, Sound::Whoosh, 1.3, 0.4)]);
        self.says(c, UP + 0.7, "skill.signs");
        let writes = hold(t - 0.35, UP - 0.55, 0.25, 0.2);
        let holds = smooth(UP - 0.1, UP + 0.12, t) * (1.0 - smooth(self.lasts() - 0.4, self.lasts() - 0.15, t));
        let p = &mut *c.pose;
        p.curious = 0.0;
        p.lean.x -= 0.34 * writes;
        p.head.x -= 0.30 * writes;
        p.squash *= 1.0 - 0.09 * writes + 0.04 * bump(part(UP, UP + 0.4, t));
        p.tail.x += 0.5 * osc(t, 2.0) * writes;
        p.wing[0].raise += (0.6 + 0.12 * osc(t, 4.5)) * writes;
        p.wing[0].swing += (1.2 + 0.15 * osc(t, 3.1)) * writes;
        mien::KEEN.looking(0.2 * osc(t, 0.8), -1.0).on(p, writes);
        mien::SMUG.looking(0.0, 0.2).on(p, holds);
        // It has a look at it itself. Then it turns it round. Better.
        mien::CURIOUS.looking(0.0, -1.0).on(p, hold(t - 4.5, 0.8, 0.1, 0.1));
        p.head.x -= 0.16 * hold(t - 4.5, 0.8, 0.1, 0.1);
        mien::HAPPY.on(p, smooth(TURNS + 0.45, TURNS + 0.6, t));
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.40 * m, 0.66, 1.16), along: vec3(-0.6 * m, 0.4, 0.5), out: vec3(0.5 * m, 0.1, 0.8), round: 0.2, grip: holds });
    }
    #[optimize(size)]
    fn pea(&mut self, c: &mut Ctx) {
        let t = self.t;
        self.hears(c, &[(0.1, Sound::Tick, 1.5, 0.5), (COVERS, Sound::Slide, 1.3, 0.4), (BLOWS - 0.25, Sound::Gulp, 1.5, 0.3), (BLOWS, Sound::Puff, 1.0, 0.7), (OPENS, Sound::Flap, 1.1, 0.5), (OPENS + 0.1, Sound::Ding, 1.3, 0.5), (5.7, Sound::Gulp, 0.9, 0.6)]);
        self.says(c, OPENS + 0.4, "skill.pea");
        let shut = hold(t - 0.2, OPENS - 0.35, 0.2, 0.15);
        let open = hold(t - OPENS, 2.2, 0.15, 0.3);
        // While everybody looks at the wings its beak has been there.
        let dips = hold(t - 1.75, 0.35, 0.10, 0.10);
        let p = &mut *c.pose;
        p.curious = 0.0;
        mien::SMILE.looking(0.0, -0.9).on(p, shut);
        mien::SHY.looking(0.8, 0.9).on(p, dips);
        p.head.x -= 0.38 * dips;
        let blows = hold(t - BLOWS + 0.05, 0.3, 0.06, 0.1);
        p.face.purse = lerp(p.face.purse, 1.0, blows);
        p.beak = lerp(p.beak, 0.25, blows);
        mien::SURPRISED.looking(0.0, -0.6).on(p, hold(t - OPENS, 0.45, 0.05, 0.1));
        mien::SMUG.looking(-0.7, 0.4).on(p, smooth(OPENS + 0.5, OPENS + 0.65, t));
        for w in &mut p.wing {
            w.raise += 1.25 * open;
            w.swing += 0.5 * open;
        }
        p.roll += 0.05 * osc(t, 1.4) * open;
        p.squash *= 1.0 + 0.04 * open;
        // Only one side of its face is rounder than the other.
        p.cheek = [0.05, 0.0];
        p.cheek[0] = 1.7 * smooth(1.95, 2.10, t) * (1.0 - smooth(5.6, 5.8, t));
        mien::BLISS.on(p, smooth(5.75, 5.9, t));
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.10 * m, 0.66 + 0.10 * f32::from(m < 0.0) * smooth(COVERS, COVERS + 0.2, t), 1.05), along: vec3(-0.9 * m, 0.1, 0.4), out: vec3(0.1 * m, 0.4, 0.9), round: 0.15, grip: shut });
        if c.at(BLOWS) {
            c.fx.pop(Bit::Puff, vec2(0.0, 0.95), c.rng);
        }
    }
    #[optimize(size)]
    fn teaches(&mut self, c: &mut Ctx) {
        let t = self.t;
        self.hears(c, &[(0.1, Sound::Board, 1.0, 0.5), (0.3, Sound::Peep, 1.1, 0.4), (0.45, Sound::Peep, 1.3, 0.4), (1.2, Sound::Tick, 0.9, 0.7), (1.6, Sound::Tick, 0.9, 0.7), (2.0, Sound::Tick, 0.9, 0.7), (6.0, Sound::Snore, 1.1, 0.4)]);
        self.says(c, 3.6, "skill.teaches");
        let points = hold(t - 0.9, 1.4, 0.15, 0.25);
        let sleeps = smooth(SLEEPS, SLEEPS + 0.6, t) * (1.0 - smooth(self.lasts() - 0.5, self.lasts() - 0.3, t));
        let p = &mut *c.pose;
        p.curious = 0.0;
        mien::SMUG.looking(-0.9, 0.4).on(p, smooth(0.2, 0.4, t));
        p.wing[1].raise += (1.3 + 0.25 * osc(t - 0.95, 2.5)) * points;
        p.head.y -= 0.25 * points;
        mien::HAPPY.looking(0.0, -0.3).on(p, smooth(2.5, 2.7, t));
        p.beak = lerp(p.beak, 0.5 + 0.4 * osc(t, 3.2), hold(t - 2.6, 1.2, 0.1, 0.1));
        // Nobody says anything. Oh.
        mien::SURPRISED.looking(-0.7, -0.8).on(p, hold(t - 4.2, 0.55, 0.06, 0.06));
        mien::SPEECHLESS.looking(0.7, -0.8).on(p, smooth(4.8, 4.9, t));
        mien::ASLEEP.on(p, sleeps);
        p.head.x -= 0.22 * sleeps;
        p.squash *= 1.0 - (0.06 - 0.02 * osc(t, 0.4)) * sleeps;
        if [3.2, 4.0, 5.0, 6.4, 7.3].iter().any(|a| c.at(*a)) {
            let x = if t > 6.0 { 0.5 } else if t < 3.5 { -0.75 } else { 0.95 };
            c.fx.pop(Bit::Zed, vec2(x, if t > 6.0 { 1.7 } else { 0.9 }), c.rng);
        }
    }
    #[optimize(size)]
    fn small(&mut self, c: &mut Ctx) {
        let t = self.t;
        let on = hold(t, self.lasts() - 0.1, 0.2, 0.25);
        let p = &mut *c.pose;
        p.curious *= 1.0 - on;
        match self.what {
            Muscle => {
                // Look at that! And there it goes, down into its belly.
                let slips = smooth(1.05, 1.40, t);
                p.wing[0].raise += 1.9 * on - 0.7 * slips * on;
                p.swell.wing[0] = 0.75 * smooth(0.25, 0.5, t) * (1.0 - slips);
                p.belly = p.belly.max(0.8 * slips * smooth(0.0, 0.3, self.lasts() - t));
                mien::HUFFY.looking(0.9, 0.3).on(p, on);
                p.at.x += 0.008 * osc(t, 13.0) * hold(t - 0.3, 0.7, 0.1, 0.05);
                mien::SURPRISED.looking(0.3, -1.0).on(p, hold(t - 1.15, 0.8, 0.08, 0.2));
            }
            Curl => {
                // With a toss of its curl, and rather more than that.
                let turn = smooth(0.55, 1.0, t);
                p.tuft.x += 1.0 * hold(t - 0.2, 0.3, 0.12, 0.10) - 1.1 * hold(t - 0.55, 0.2, 0.05, 0.4);
                p.head.z += 0.22 * hold(t - 0.15, 0.35, 0.15, 0.1);
                p.yaw += PI * turn + PI * smooth(1.55, 1.95, t);
                mien::SMUG.on(p, on);
                mien::SPEECHLESS.on(p, smooth(1.0, 1.1, t));
                mien::SHY.on(p, hold(t - 1.75, 0.5, 0.05, 0.2));
            }
            _ => {
                let up = hold(t - 0.15, 1.1, 0.2, 0.2);
                self.reach[0] = Reach { to: vec3(0.10, 1.30 + 0.05 * bump(part(0.6, 0.9, t)), 0.98), along: vec3(-0.6, 0.7, 0.3), out: vec3(0.2, 0.2, 1.0), round: 0.2, grip: up };
                mien::KEEN.looking(0.0, 0.3).on(p, on);
                p.head.x += 0.10 * up;
                // There is nothing there. It has a look: right.
                mien::SQUINT.on(p, hold(t - 1.35, 0.55, 0.08, 0.15));
            }
        }
    }
}

impl Act for Skill {
    fn name(&self) -> &'static str {
        "skill"
    }
    fn bare(&self) -> bool {
        self.what != Curl
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        self.reach = Default::default();
        match self.what {
            Signs => self.signs(c),
            Pea => self.pea(c),
            Teaches => self.teaches(c),
            _ => self.small(c),
        }
        if self.t > self.lasts() { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.t < self.lasts() && self.gone < 0.2
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 1.8, ..Room::default() }
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let (t, k) = (self.t, self.there());
        if k < 0.03 {
            return;
        }
        match self.what {
            Signs => {
                let up = back_out(part(UP - 0.12, UP + 0.2, t));
                let round = PI * smooth(TURNS, TURNS + 0.35, t);
                let at = vec3(0.0, 0.08, 1.25).lerp(vec3(0.0, 0.62, 1.10), up);
                // It is all there: one letter, looked at from its side.
                let gaga = |c: &mut Canvas, f: f32| {
                    let mut o = Canvas::new(c.w, c.h);
                    let size = 0.44 * f;
                    let at = vec2(c.w as f32 - text::measure("嘎", size).x, c.h as f32) * 0.5;
                    text::write_heavy(&mut o, at, size, ink(0xE2685C, 1.0), "嘎");
                    for (i, q) in o.px.iter().enumerate().filter(|q| q.1[3] > 0) {
                        c.blend(c.w - 1 - i % o.w, i / o.w, 0xE2685C, q[3] as f32 / 255.0);
                    }
                };
                if let Some(b) = &self.paper {
                    let front = if t > UP - 0.1 { Side::Drawn("嘎", &gaga) } else { Side::Bare };
                    b.draw(rig, &things::place(at, vec3(lerp(-1.25, -0.10, up), 0.0, 0.05 + round), k), front, Side::Bare, cam);
                }
                let writes = hold(t - 0.2, UP - 0.4, 0.2, 0.15);
                let tip = vec3(0.14 + 0.14 * osc(t, 1.7), 0.17, 1.22 + 0.06 * osc(t, 2.6));
                let wing = rig.hook(Hook::WingL).transform_point3(Vec3::ZERO);
                crayon::draw(rig, &crayon::At { tip, up: (wing - tip).normalize_or(Vec3::Y) + vec3(0.3, 0.8, 0.0), size: 1.1 * writes, left: 0.8 }, [0xE2685C; 2], cam);
            }
            Pea => {
                let mid = vec3(0.0, 0.80, 1.12);
                let beak: Vec3 = rig.hook(Hook::Beak).translation.into();
                let at = mid + Vec3::Y * 0.5 * (1.0 - smooth(0.0, 0.3, t));
                let e = smooth(1.85, 2.0, t);
                if e < 1.0 {
                    pea(rig, cam, at.lerp(beak, e), 1.5 * smooth(0.0, 0.15, t) * k, 2.0 * t);
                }
            }
            Teaches => {
                let board = vec3(-1.24, 0.86, -0.40);
                if let Some(kit) = &self.kit {
                    kit.legs(rig, cam, board * vec3(1.0, 0.0, 1.0), 0.85 * k);
                    kit.slate(rig, cam, board, vec3(-0.06, 0.12, 0.02 * osc(t, 8.0) * hold(t - 1.2, 0.9, 0.05, 0.1)), k, "*3");
                }
                let tip: Vec3 = rig.hook(Hook::WingR).translation.into();
                let points = hold(t - 0.9, 1.4, 0.15, 0.25);
                if points > 0.3 {
                    popup::stick(rig, tip, tip + vec3(-0.20, 0.26, -0.10) * points, cam);
                }
                let left = smooth(0.0, 0.3, self.lasts() - t) * (1.0 - smooth(0.0, 0.2, self.gone));
                for (who, x) in [-0.72f32, 0.80].into_iter().enumerate() {
                    let on = part(0.10 + 0.12 * who as f32, 0.45 + 0.12 * who as f32, t);
                    let z = smooth(2.6, 3.1, t - 0.6 * who as f32);
                    let off = smooth(0.35, 0.15, self.lasts() - t);
                    let q = Chick {
                        // (When it is over they run behind it.)
                        at: vec3(x, 0.45 * bump(on), 1.0).lerp(vec3(0.0, 0.0, -1.0), 1.0 - left),
                        yaw: lerp(-1.4, 0.35 - 0.7 * who as f32, z),
                        squash: (1.0 - (0.10 + 0.03 * osc(t, 0.4)) * z) * lerp(0.4, 1.0, on) * (1.0 - 0.5 * off),
                        blink: z,
                        roll: if who == 0 { -0.16 } else { 0.16 } * z,
                        head: vec3(-0.25 * z, 0.0, 0.10 * z),
                        ..Chick::new(who)
                    };
                    if on > 0.0 {
                        q.draw(rig, cam);
                    }
                }
            }
            _ => {}
        }
    }
}
