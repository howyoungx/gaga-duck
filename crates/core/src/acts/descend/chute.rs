//! Its parachute. In no hurry at all it reaches behind its back and pulls: a sock. Well. It pulls once more, and with a jerk there is a
//! parachute, smaller than itself. Under that it swings down like an expert, and steers, the wrong way. It cannot stop in time, the cloth
//! comes down over it, something knocks about in there, and then its head comes through a hole: that is a cape, and it was meant to be.
//!
//! The cloth and how it moves: props/chute.rs.
use super::{thud, Air, Says, Way};
use crate::acts::keys::{k, osc};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::props::bed::{prints::patches, slow::Slow};
use crate::props::chute::{bag, cord, Cloth, Shape};
use crate::props::food::Food;
use crate::props::gifts;
use crate::raster::hex;
use crate::mesh::{Mesh, Texture};
use crate::reach::Reach;
use crate::rig::{Cam, Dot, Part, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use crate::acts::Room;
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::cell::{Cell, OnceCell};
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

const SAYS: Says = [
    ("descend.chute.go", &["拿错了。你没看见。", "这个不是。再来。", "谁塞进来的？", "伞呢？我明明带了。", "别催，在找了。", "备用的。备用零食。"]),
    ("descend.chute.mid", &["往左！我说往左！", "看，我会控方向。", "风不听我的。", "我是专业的。", "方向没错，地错了。", "别学，练过的。"]),
    ("descend.chute.down", &["披风。早就想要了。", "看什么，这叫造型。", "洞是我故意留的。", "稳稳落地。别笑。", "谁关的灯？哼。", "我没迷路，在试衣服。"]),
];

/// It has the wrong thing out; has it before its eyes; has seen enough; reaches again; pulls; and there it is.
const OUT: f32 = 0.30;
const SEES: f32 = 0.48;
const TOSS: f32 = 0.92;
const TUG: f32 = 1.16;
const OPEN: f32 = 1.42;
/// So many seconds for once to and fro.
const SWING: f32 = 2.0;
/// Hit, its air goes out for so long; then it blows; then it is full again.
const LEAKS: f32 = 0.45;
const BLOWS: f32 = 1.02;
const FULL: f32 = 1.35;
/// On the ground: it stands; it is in the dark; its head comes out; off with the cape; that is stowed away.
const STOPS: f32 = 0.56;
const DARK: f32 = 0.78;
const HEAD: f32 = 1.52;
const OFF: f32 = 2.46;
const STOWED: f32 = 2.96;
const OVER: f32 = 3.28;

pub struct Chute {
    cloth: Option<Cloth>,
    /// What came out first.
    wrong: usize,
    /// Since it was hit, if it was; and where: 1 on the right, -1 on the left.
    leak: Option<f32>,
    at: Cell<f32>,
    /// How fast it comes down under its parachute, and where in its swing it is (radians).
    cruise: f32,
    swing: f32,
    wide: f32,
    /// How the cloth hangs just now: times a second, and how soon it is still.
    feels: (f32, f32),
    shape: Shape,
    lean: f32,
    /// On the ground it runs that way.
    way: f32,
    high: f32,
    /// Where its belt lies on its skin.
    belt: OnceCell<Vec<Dot>>,
    /// The cloth of its quilt: that takes a while to print, and nobody waits for it.
    sews: Option<Slow<Texture>>,
    print: Option<Rc<Texture>>,
}

impl Default for Chute {
    fn default() -> Self {
        Chute { cloth: None, wrong: 0, leak: None, at: Cell::new(1.0), cruise: 2.0, swing: 0.0, wide: 1.0, feels: (4.2, 0.20), shape: Shape::default(), lean: 0.0, way: 1.0, high: 0.0, belt: OnceCell::new(), sews: None, print: None }
    }
}

/// A spot of the duck, seen from its feet.
#[inline(never)]
fn on(p: &Pose, rest: Vec3) -> Vec3 {
    Rig::place(p, rest) - Vec3::Y * p.at.y
}
const BAG: Vec3 = Vec3::new(0.0, 1.08, -0.76);

impl Chute {
    /// It steers: so much. That is when it has swung out the second time.
    #[optimize(size)]
    fn paddles(&self, a: &Air) -> f32 {
        if self.leak.is_some() || a.h < 0.3 { 0.0 } else { smooth(1.28 * PI, 1.40 * PI, self.swing) * smooth(2.02 * PI, 1.86 * PI, self.swing) }
    }
    /// The cloth, a moment later: this is where its body is now.
    #[optimize(size)]
    fn hangs(&mut self, c: &Ctx, a: &Air) {
        let (p, s) = (a.seen(), &mut self.shape);
        s.bag = on(p, BAG);
        // (It is held from above, and not by the top of a head that nods.)
        let body = Pose { head: Vec3::ZERO, crane: Vec3::ZERO, yaw: 0.0, squash: 1.0, hips: Vec3::ZERO, lean: Vec3::ZERO, pitch: 0.0, ..*p };
        s.mid = on(&body, Vec3::new(0.0, 2.30, 0.0));
        s.hips = on(p, Vec3::Y * 0.5);
        s.crown = on(p, Vec3::Y * 1.87);
        s.lean = -self.lean;
        let moves = a.v;
        let cloth = self.cloth.get_or_insert_with(|| Cloth::new(*s));
        cloth.shape = *s;
        cloth.step(self.feels.0, self.feels.1, moves, c.dt);
    }
    /// The wrong thing: where it is, how large, and how far it has turned.
    fn thing(&self, a: &Air) -> (Vec3, f32, f32) {
        let (t, p, side) = (a.t, a.seen(), a.side);
        let (from, eyes) = (on(p, BAG + Vec3::Y * 0.1), on(p, Vec3::new(-side * 0.60, 0.98, 0.62)));
        let u = smooth(OUT, SEES, t);
        let round = on(p, Vec3::new(-side * 1.15, 1.25, -0.2));
        let mut at = from.lerp(round, u).lerp(round.lerp(eyes, u), u);
        let f = (t - TOSS).max(0.0);
        at += Vec3::new(-side * 2.6 * f, 3.4 * f - 6.0 * f * f, 0.5 * f);
        (at, smooth(OUT - 0.04, OUT + 0.10, t) * smooth(0.52, 0.34, f), 0.25 * osc(t, 1.6) + side * f * 9.0)
    }
}

impl Way for Chute {
    fn room(&self) -> Room {
        Room { left: 2.1, right: 2.1, up: 3.95, down: 0.5 }
    }
    fn crown(&self) -> f32 {
        // (Over the cloth, while that is up there.)
        2.05 + 1.05 * self.high
    }
    fn bare(&self, a: &Air) -> bool {
        a.falls > 0 && !a.rush
    }
    fn begin(&mut self, c: &mut Ctx, _a: &mut Air) {
        self.wrong = c.bags.draw("descend.chute.wrong", 4, c.rng);
        c.sound(Sound::Hum, 1.2, 0.3);
        self.sews = Some(Slow::new(patches()));
    }

    #[optimize(size)]
    fn steer(&mut self, c: &mut Ctx, a: &mut Air) {
        let (t, was, dt) = (a.t, a.t - c.dt, c.dt);
        let at = |x: f32| t >= x && was < x;
        while let Some(s) = &mut self.sews {
            if let Some(t) = s.go() {
                (self.print, self.sews) = (Some(Rc::new(t)), None);
            } else if t < OPEN {
                break;
            }
        }
        if t < OPEN {
            // (It falls, but it has all the time in the world.)
            let fast = k!(t; 0 -0.3, 0.9 -0.9, 1.16 -1.2, 1.42 -3.0);
            glide(&mut a.v.y, fast, 0.06, dt);
            a.v.x *= (-4.0 * dt).exp();
            if at(0.05) { c.sound(Sound::Rustle, 1.2, 0.6) }
            if at(OUT) {
                c.sound(Sound::Pop, 1.3, 0.5);
                c.soft.bounce(1.0);
            }
            if at(SEES + 0.06) {
                c.sound(Sound::Squeak, 0.9, 0.3);
                a.tells(c, &SAYS, 0);
            }
            if at(TOSS) { c.sound(Sound::Whoosh, 1.5, 0.5) }
            if at(TUG) {
                c.sound(Sound::Rustle, 1.0, 0.7);
                a.blend(0.10);
            }
            return;
        }
        if at(OPEN) {
            // Whoomp!
            a.v.y = 2.3;
            a.blend(0.06);
            self.cruise = a.h / (a.h / 1.9).clamp(1.5, if a.low { 3.0 } else { 2.6 });
            c.soft.bounce(4.2);
            c.soft.shake(Vec3::new(0.0, 2.6, 0.0));
            c.soft.kick(Node::Belly, Vec3::new(0.0, -2.6, 0.0));
            c.sound(Sound::Pop, 0.7, 1.0);
            c.sound(Sound::Whoosh, 0.8, 0.7);
            c.sound(Sound::DuangBelly, 0.95, 0.8);
        }
        glide(&mut self.shape.open, 1.0, 0.05, dt);
        self.high = smooth(0.0, 0.5, self.shape.open);
        let flies = t - OPEN;
        self.swing += TAU / SWING * dt;
        if a.wall != 0.0 {
            // (Off the edge of the screen it goes back.)
            self.swing = if a.wall > 0.0 { PI * 0.5 } else { PI * 1.5 };
        }
        glide(&mut self.wide, if self.leak.is_some() { 0.45 } else { 1.0 }, 0.2, dt);
        let wide = self.wide * smooth(0.0, 0.5, flies) * if a.low { 0.6 } else { 1.0 };
        // (Sideways it goes as a thing on a string does; and the more it paddles, the more the wrong way.)
        let wrong = self.paddles(a);
        let goes = a.side * 2.5 * self.swing.cos() * wide * smooth(0.15, 0.9, a.h) - a.side * 1.2 * wrong;
        glide(&mut a.v.x, goes, 0.05, dt);
        self.lean = a.side * (0.36 + 0.10 * wrong) * self.swing.sin() * wide;
        let mut fast = -self.cruise * (1.0 + 0.16 * (2.0 * self.swing).cos());
        if wrong > 0.0 && ((t * 3.4).floor() > (was * 3.4).floor()) {
            c.sound(Sound::Flap, 1.15, 0.45);
        }
        if (self.swing - dt * TAU / SWING) < 1.32 * PI && self.swing >= 1.32 * PI && self.leak.is_none() {
            a.tells(c, &SAYS, 1);
        }
        let s = &mut self.shape;
        if let Some(l) = self.leak {
            let now = l + dt;
            self.leak = (now < FULL).then_some(now);
            let at = |x: f32| now >= x && l < x;
            s.side = self.at.get();
            if now < LEAKS {
                fast = -4.6;
                glide(&mut s.limp, 1.0, 0.05, dt);
            } else {
                fast = lerp(-1.9, -0.6, smooth(LEAKS, BLOWS, now));
                // Three puffs of its own.
                let u = part(LEAKS + 0.14, BLOWS, now) * 3.0;
                let goal = if now > BLOWS { 0.0 } else { 1.0 - 0.17 * (u.floor() + back_out((u.fract() * 1.6).min(1.0))) };
                glide(&mut s.limp, goal, 0.03, dt);
            }
            for n in 0..3 {
                if at(LEAKS + 0.14 + n as f32 * (BLOWS - LEAKS - 0.14) / 3.0) {
                    c.sound(Sound::Puff, 1.0 + 0.15 * n as f32, 0.8);
                    c.soft.bounce(-1.2);
                    c.fx.pop(Bit::Breath, Vec2::new(0.15 * s.side, a.up() + 1.5), c.rng);
                }
            }
            if at(BLOWS) {
                a.v.y = 1.7;
                c.sound(Sound::Pop, 0.85, 0.9);
                c.sound(Sound::DuangBelly, 1.1, 0.6);
                c.soft.bounce(3.2);
            }
        } else {
            glide(&mut s.limp, 0.0, 0.03, dt);
        }
        glide(&mut a.v.y, fast, if flies < 0.5 { 0.13 } else { 0.07 }, dt);
        self.hangs(c, a);
    }

    #[optimize(size)]
    fn pose(&mut self, c: &mut Ctx, a: &mut Air) {
        let (t, side) = (a.t, a.side);
        let p = &mut *c.pose;
        (p.pivot, p.life, p.curious) = (1.15, 0.3, 0.0);
        // Its feet side by side: that is how it is done.
        for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
            p.foot[i].at = Vec3::new(-0.09 * x, -0.03, 0.06);
            (p.foot[i].pitch, p.foot[i].yaw) = (-0.30, -0.25);
        }
        // The wing on our side is the one that reaches back.
        let near = if side > 0.0 { 1 } else { 0 };
        if t < OPEN {
            let (back, pulls) = (smooth(0.0, 0.16, t) * smooth(SEES, OUT, t) + smooth(TOSS + 0.10, TUG, t), smooth(TUG, OPEN, t));
            let sees = smooth(SEES - 0.1, SEES, t) * smooth(TOSS + 0.04, TOSS, t);
            p.yaw = side * (1.18 - 0.60 * sees - 0.25 * pulls);
            p.roll = 0.04 * osc(t, 0.8) + side * 0.16 * pulls;
            p.wing[near].raise = lerp(0.35, 0.95, back.max(sees)) + 1.5 * bump(part(TOSS - 0.05, TOSS + 0.20, t));
            p.wing[near].swing = lerp(0.0, -1.35, back) + 0.15 * osc(t, 5.0) * back;
            p.wing[1 - near].raise = 0.30;
            p.squash = 1.0 + 0.05 * bump(part(OUT, SEES, t)) - 0.17 * pulls - 0.03 * bump(part(0.0, OUT, t));
            p.head.y = -side * (0.45 * back - 0.10 * sees);
            p.head.x = -0.16 * sees + 0.10 * back;
            mien::SMUG.looking(-side * 0.9 * back, 0.2).put(p);
            mien::SPEECHLESS.looking(-side * 0.5, -0.5).on(p, sees);
            mien::SQUINT.looking(-side * 0.5, -0.4).on(p, hold(t - SEES + 0.08, 0.24, 0.05, 0.06));
            mien::PINCHED.on(p, pulls);
            if side < 0.0 { p.face.eye.swap(0, 1) }
            return;
        }
        let f = t - OPEN;
        // It is pulled up by the scruff of its neck: long, short, long.
        p.squash = k!(f; 0 0.83, 0.10 1.30, 0.26 0.93, 0.42 1.10, 0.60 1.0, 0.9 1.04) + 0.025 * osc(f, 1.9) * smooth(0.8, 1.2, f);
        let jerk = smooth(0.55, 0.0, f);
        p.roll = self.lean;
        p.yaw = side * lerp(0.30 * self.swing.cos(), 0.55, jerk);
        for (i, x) in [1.0f32, -1.0].into_iter().enumerate() {
            p.wing[i].raise = lerp(1.02 + 0.08 * osc(f + 0.3 * i as f32, 1.0), 2.1, bump(part(0.0, 0.5, f)));
            p.foot[i].at += Vec3::new(0.10 * x, -0.10, 0.0) * jerk;
            p.foot[i].pitch = lerp(-0.18 + 0.10 * osc(f, 1.0), -0.9, jerk);
        }
        p.tail.x = 0.25 * osc(f, 1.3);
        // Chin up, eyes half shut: it does that every day.
        p.head.x = 0.10;
        p.head.z = -0.5 * self.lean;
        mien::SMUG.looking(0.5 * side * self.swing.cos(), 0.15).put(p);
        mien::STARTLED.looking(0.0, 0.8).on(p, smooth(0.50, 0.30, f));
        let wrong = self.paddles(a);
        if wrong > 0.0 {
            // Two strokes with both wings. The other way! The other way!
            let stroke = osc(t, 3.4);
            p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (lerp(w.raise, 1.15 + 0.75 * stroke, wrong), lerp(w.swing, 0.55 * stroke, wrong)));
            p.yaw += side * 0.55 * wrong;
            p.head.y += side * 0.35 * wrong;
            p.squash += 0.04 * stroke * wrong;
            mien::KEEN.looking(side, 0.0).on(p, wrong);
            mien::STARTLED.looking(-side, -0.5).on(p, smooth(1.72 * PI, 1.85 * PI, self.swing) * wrong);
        }
        if let Some(l) = self.leak {
            let (falls, blows) = (smooth(LEAKS + 0.06, LEAKS - 0.06, l), smooth(LEAKS, LEAKS + 0.12, l) * smooth(BLOWS + 0.05, BLOWS, l));
            let s = self.at.get();
            for (i, w) in p.wing.iter_mut().enumerate() {
                w.raise = lerp(w.raise, 1.5 + 0.5 * osc(l + 0.06 * i as f32, 8.0), falls);
                p.foot[i].pitch = lerp(p.foot[i].pitch, 0.5 * osc(l + 0.1 * i as f32, 5.0), falls);
            }
            mien::STARTLED.looking(0.4 * s, 1.0).on(p, falls);
            // Cheeks full, and up with it.
            let u = part(LEAKS + 0.14, BLOWS, l) * 3.0;
            let puff = if u > 0.0 { smooth(0.45, 0.0, u.fract()) } else { 0.0 };
            mien::PINCHED.looking(0.5 * s, 1.0).on(p, 0.3 * blows);
            p.head.x = lerp(p.head.x, 0.42, blows);
            p.head.y += 0.25 * s * blows;
            p.cheek = [lerp(1.15, 0.45, puff) * blows; 2];
            p.beak = lerp(p.beak, 0.06 + 0.16 * puff, blows);
            p.face.purse = blows;
            p.squash += blows * (0.06 - 0.12 * puff) + 0.10 * falls;
        }
        // There is the ground.
        mien::STARTLED.looking(0.0, -0.9).on(p, smooth(0.85, 0.45, a.h));
    }

    #[optimize(size)]
    fn poked(&mut self, c: &mut Ctx, a: &mut Air, _on: Option<Region>) {
        c.soft.bounce(1.5);
        if a.t > OPEN + 0.25 && self.leak.is_none_or(|l| l > BLOWS) {
            self.leak = Some(0.0);
            a.blend(0.08);
            c.sound(Sound::Puff, 0.7, 1.0);
            c.sound(Sound::Surprise, 1.15, 0.6);
            c.fx.pop(Bit::Puff, Vec2::new(0.6 * self.at.get(), a.up() + 2.7), c.rng);
        }
    }
    #[optimize(size)]
    fn holds(&self, at: Vec2, _a: &Air) -> bool {
        let on = self.cloth.as_ref().is_some_and(|c| c.holds(at));
        if on {
            self.at.set(if at.x < self.shape.mid.x { -1.0 } else { 1.0 });
        }
        on
    }

    #[optimize(size)]
    fn landed(&mut self, c: &mut Ctx, a: &mut Air) {
        thud(c, 0.6);
        let go = if a.v.x.abs() > 0.3 { a.v.x.signum() } else { a.side };
        self.way = if a.free[(go > 0.0) as usize] < 0.8 { -go } else { go };
        a.v = Vec2::new(2.3 * self.way, 0.0);
        self.leak = None;
    }

    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, a: &mut Air) -> bool {
        let (t, was, way) = (a.t, a.t - c.dt, self.way);
        let at = |x: f32| t >= x && was < x;
        // One, two, three. No.
        a.v.x = if t < STOPS { way * 2.3 * (1.0 - 0.75 * part(0.0, STOPS, t)) } else { a.v.x * (-16.0 * c.dt).exp() };
        for x in [0.14, 0.30, 0.46] {
            if at(x) {
                c.sound(Sound::Step, 1.0 + x, 0.8);
                c.soft.bounce(-1.2);
            }
        }
        if at(0.42) { c.sound(Sound::Rustle, 0.8, 0.8) }
        if at(DARK) {
            c.sound(Sound::Puff, 0.8, 0.7);
            c.soft.bounce(-1.6);
        }
        if at(0.98) { c.sound(Sound::Muffled, 1.15, 0.7) }
        if at(1.22) { c.sound(Sound::Rustle, 1.25, 0.8) }
        if at(HEAD) {
            c.sound(Sound::Pop, 1.15, 1.0);
            c.sound(Sound::DuangHead, 1.1, 0.7);
            c.soft.bounce(3.6);
            a.blend(0.08);
            if !a.low { c.fx.pop(Bit::Star, Vec2::new(0.5, 1.9), c.rng) }
        }
        if at(HEAD + 0.24) { a.tells(c, &SAYS, 2) }
        if at(OFF) { c.sound(Sound::Whoosh, 1.2, 0.6) }
        if at(STOWED - 0.06) {
            c.sound(Sound::Squeak, 1.3, 0.3);
            c.sound(Sound::DuangTail, 1.2, 0.6);
            c.soft.bounce(-1.8);
        }

        // The cloth still comes down when it has long stopped.
        let s = &mut self.shape;
        s.open = 1.0;
        glide(&mut s.limp, 0.0, 0.05, c.dt);
        s.over = part(0.22, DARK, t);
        s.worn = smooth(HEAD - 0.02, HEAD + 0.16, t);
        s.packed = part(OFF, STOWED - 0.05, t);
        self.high = smooth(0.5, 0.0, s.over);
        glide(&mut self.lean, 0.0, 0.08, c.dt);
        self.feels = if t < HEAD { (3.4, 0.24) } else if t < OFF { (4.2, 0.22) } else { (7.0, 0.45) };
        // Who is in there, and where is the way out?
        let (dark, flaps) = (hold(t - DARK, HEAD - DARK - 0.02, 0.10, 0.22), smooth(HEAD, HEAD + 0.3, t) * smooth(OFF, OFF - 0.1, t));
        let hits = |from: f32| bump(part(from, from + 0.24, t));
        let front = PI * 0.5 - 0.9 * way * smooth(DARK + 0.2, DARK, t);
        s.knocks = [
            Vec3::new(1.06, front - 0.5 * osc(t, 1.7) * dark, 0.24 * smooth(0.5, DARK, t) * smooth(HEAD + 0.05, HEAD - 0.04, t)),
            Vec3::new(0.75, 0.15, 0.36 * (hits(0.86) + hits(1.12))),
            Vec3::new(0.95, PI - 0.15, 0.36 * (hits(0.99) + hits(1.25))),
        ];
        if flaps > 0.0 {
            // (A cape moves in the wind. There is no wind.)
            s.knocks[1] = Vec3::new(0.25, 0.3, 0.13 * flaps * osc(t, 1.9));
            s.knocks[2] = Vec3::new(0.25, PI - 0.3, 0.13 * flaps * osc(t + 0.2, 1.9));
        }

        let p = &mut *c.pose;
        (p.life, p.curious) = (0.3, 0.0);
        let (runs, packs) = (smooth(STOPS + 0.08, STOPS - 0.08, t), smooth(OFF - 0.08, OFF + 0.12, t) * smooth(OVER, OVER - 0.25, t));
        p.yaw = way * (1.05 * smooth(DARK + 0.1, STOPS, t) + 1.10 * packs + 0.25 * flaps);
        for (i, f) in p.foot.iter_mut().enumerate() {
            let u = (t * 3.1 + 0.5 * i as f32) * TAU;
            f.at = Vec3::new(0.0, 0.10 * u.sin().max(0.0), 0.20 * u.cos()) * runs;
            f.pitch = 0.45 * u.sin() * runs;
        }
        // It leans back, and brakes with its wings.
        p.roll = way * 0.17 * runs;
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise = (1.3 + 0.5 * osc(t + 0.07 * i as f32, 6.0)) * runs;
        }
        mien::STARTLED.looking(0.7 * way, 0.0).put(p);
        if t > STOPS {
            mien::SURPRISED.looking(0.0, 1.0).put(p);
        }
        p.squash = k!(t; 0 0.88, 0.14 1.04, 0.56 1.02, 0.66 0.90, 0.80 1.0);
        // To and fro, up and down: where was it?
        p.head.z = 0.34 * osc(t - DARK, 2.3) * dark;
        p.head.y = 0.5 * osc(t - DARK, 1.7) * dark;
        p.hips.x = 0.10 * osc(t - DARK, 3.1) * dark;
        p.squash += 0.09 * osc(t - DARK, 4.2) * dark + k!(t; 1.40 0, 1.52 -0.16, 1.60 0.20, 1.74 -0.07, 1.90 0.03, 2.05 0);
        if t > HEAD {
            mien::HAPPY.looking(0.0, 0.3).put(p);
            mien::SMUG.looking(0.8 * way, 0.15).on(p, smooth(HEAD + 0.16, HEAD + 0.34, t));
            p.head.x = 0.12 * flaps;
            p.head.y += 0.30 * way * flaps;
            p.head.z += 0.06 * osc(t, 1.9) * flaps;
        }
        let near = if way > 0.0 { 1 } else { 0 };
        // (Its wing comes out when the cloth is past it.)
        let tucks = packs * smooth(OFF + 0.22, OFF + 0.34, t);
        p.wing[near].raise += 0.90 * tucks;
        p.wing[near].swing = -1.35 * tucks * smooth(OVER - 0.1, OFF, t).max(0.5);
        p.head.y -= 0.4 * way * packs * smooth(STOWED + 0.1, STOWED - 0.05, t);
        p.squash -= 0.09 * bump(part(STOWED - 0.10, STOWED + 0.12, t));
        p.tail.x = 0.35 * osc(t, 3.0) * smooth(STOWED, STOWED + 0.1, t);
        self.hangs(c, a);
        t > OVER
    }

    #[optimize(size)]
    fn reach(&self, a: &Air) -> [Reach; 2] {
        let mut all = <[Reach; 2]>::default();
        if a.falls == 0 && a.t < OPEN {
            let (at, _, _) = self.thing(a);
            let p = a.seen();
            let near = (a.side < 0.0) as usize ^ 1;
            let grip = smooth(OUT - 0.02, SEES, a.t) * smooth(TOSS + 0.03, TOSS - 0.03, a.t);
            let from = on(p, Vec3::new(-0.6 * a.side, 0.7, 0.1));
            all[near] = Reach { to: at - Vec3::Y * 0.12 + Vec3::Y * a.up(), along: (at - from).normalize_or(Vec3::Z), out: Vec3::new(0.0, -0.8, 0.6), round: 0.1, grip };
        }
        all
    }

    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam, a: &Air) {
        let (p, size, up) = (a.seen(), a.here(), Vec3::Y * a.up());
        if size < 0.01 {
            return;
        }
        let down = a.falls > 0;
        let air = !down && a.t < OPEN;
        // The bag is there when somebody looks, and then it never was.
        let hid = down && a.t > DARK && a.t < OFF;
        let big = size * if down { back_out(part(OVER, STOWED + 0.06, a.t)) * (1.0 + 0.5 * bump(part(STOWED - 0.14, STOWED + 0.1, a.t))) } else { back_out(part(0.0, 0.16, a.t)) };
        let pulls = if air { hold(a.t - TUG, OPEN - TUG + 0.02, 0.2, 0.02) } else { 0.0 };
        if !hid && big > 0.02 {
            let turn = Quat::from_rotation_y(p.yaw) * Quat::from_rotation_x(-0.12 - 0.2 * pulls);
            let fat = Vec3::new(1.25, 1.25 + 0.3 * pulls, 1.25) * big * p.size;
            bag(rig, &Affine3A::from_scale_rotation_translation(fat, Quat::from_rotation_z(p.roll) * turn, on(p, BAG) + up), cam);
        }
        // And its belt: that lies on the skin, whatever the skin does. (Under the cloth nobody sees it.)
        let tied = big.min(1.0) * smooth(0.55, 0.35, self.shape.over).max(smooth(0.5, 0.9, self.shape.packed));
        if tied > 0.05 {
            let dots = self.belt.get_or_init(|| {
                (0..30).map(|i| {
                    let (s, c) = (i as f32 / 30.0 * TAU).sin_cos();
                    rig.near(Part::Skin, Vec3::new(0.80 * c, 0.84 + 0.04 * s, if s > 0.0 { 0.68 } else { 0.62 } * s))
                }).collect()
            });
            let line: Vec<Vec3> = (0..=30).map(|i| {
                let (at, out) = rig.stands(&dots[i % 30], cam);
                at + out * 0.012
            }).collect();
            let m = Mesh::tube(&line, &|_| 0.030 * tied, 7, &|_| hex(0xE8715F));
            cord(rig, &m, &Affine3A::IDENTITY, cam);
        }
        if air {
            let (at, big, turn) = self.thing(a);
            if big > 0.02 {
                let place = |s: f32, low: f32| Affine3A::from_scale_rotation_translation(Vec3::splat(s * big * size), Quat::from_rotation_z(turn) * Quat::from_rotation_y(0.3), at + up) * Affine3A::from_translation(Vec3::Y * low);
                match self.wrong {
                    0 => gifts::draw(7, rig, &place(1.7, -0.14), cam),
                    n => Food::new([3, 0, 5][n - 1]).draw(rig, &place(1.35, 0.0), 0.0, cam),
                }
            }
            return;
        }
        if let (Some(cloth), Some(print), true) = (&self.cloth, &self.print, !down || a.t < STOWED + 0.05) {
            let belt = [-1.0, 1.0].map(|x| on(p, Vec3::new(0.66 * x, 0.92, -0.16)));
            cloth.draw(rig, cam, a.up(), size, belt, print);
        }
    }
}
