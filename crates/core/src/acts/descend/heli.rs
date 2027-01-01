//! Its curl is a helicopter. It draws that down beside its head, cranks it up, lets go, and folds its wings: this is perfectly normal. Half
//! way down the thing has run out. At the end it sits down with a duang, duang, and there is a knot in its curl.
//!
//! The curl is the one on its head, bent anew for every picture: a line of thirteen points, as in look.rs, and its skin goes after that.
use super::{thud, Air, Says, Way, HEAVY};
use crate::acts::keys::{k, osc};
use crate::acts::Ctx;
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::look::{curl_colour, CURL};
use crate::mesh::Mesh;
use crate::mien;
use crate::pose::Pose;
use crate::props::line::Line;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Paint, Part, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{Affine3A, Mat3A, Quat, Vec2, Vec3};
use std::cell::{Cell, RefCell};
use std::f32::consts::{PI, TAU};

const SAYS: Says = [
    ("descend.heli.go", &["本机准点起飞。", "头发长，就是方便。", "别鼓掌，会分心。", "让让，这是航线。", "很正常，鸭都这样。", "不用扶，我有桨。"]),
    ("descend.heli.mid", &["没油了？等等！", "谁拧的！才两圈！", "没事，这叫漂移。", "小故障。别往下看。", "再拧两圈，不加钱。"]),
    ("descend.heli.down", &["完美着陆。没摔。", "屁股先到，也算到。", "我故意坐下的。", "打结？这叫发型。", "下次请走楼梯。", "颠簸属于正常现象。"]),
];

/// It cranks for so long in the air, and for so long when the thing has run out.
const CRANKS: [f32; 2] = [0.74, 0.46];
const COUGHS: f32 = 0.56;
/// So much of the way is behind it then.
const HALF: f32 = 0.38;
/// Until it flies again it falls through so much more of it.
const FALLS: f32 = 0.27;
/// Half a duck above the ground it stops.
const LAST: f32 = 0.95;
/// A poke stops it for so long, and for so long it stares.
const SKIPS: f32 = 0.30;
const STARES: f32 = 1.0;
/// On the ground: it notices the knot, shakes its head, the knot comes undone, it gets up.
const KNOT: f32 = 0.62;
const SHAKES: f32 = 1.10;
const LOOSE: f32 = 1.58;
const UP: f32 = 1.95;
const OVER: f32 = 2.75;
/// Where its wing has the end of its curl, at rest: beside its head.
const CRANK: Vec3 = Vec3::new(1.02, 1.34, 0.36);
const LONG: f32 = 0.60;

#[derive(Clone, Copy, PartialEq, Default)]
enum Turn {
    #[default]
    Cranks,
    Flies,
    /// It has run out.
    Coughs,
    /// Only the last bit is left.
    Drops,
}

#[derive(Default)]
pub struct Heli {
    turn: Turn,
    /// Seconds in this turn; how often it has been wound up.
    t: f32,
    wound: usize,
    /// How fast the curl goes round (radians a second), and where it is.
    fast: f32,
    at: f32,
    /// How much of a propeller it is, how much of it is in its wing, and how much of a knot.
    blade: f32,
    wing: f32,
    knot: f32,
    /// Since it was poked (seconds), if it was.
    poked: Option<f32>,
    yaw: f32,
    bent: RefCell<Option<Bent>>,
    /// Where the middle of the propeller is in this picture.
    hub: Cell<Vec3>,
}

/// The curl at rest: for each corner of its skin where along the line it is, and how far off that, in the axes of the line there.
struct Bent {
    skin: Mesh,
    rest: Vec<(f32, Vec3)>,
}

/// There on the curl at rest (0 to 12, from point to point): where that is, and how thick it is.
fn rest(s: f32) -> (Vec3, f32) {
    let (line, last) = (&CURL, CURL.len() - 1);
    let i = (s.max(0.0) as usize).min(last - 1);
    let t = s - i as f32;
    let q = |k: isize| line[(i as isize + k).clamp(0, last as isize) as usize];
    let [a, b, c, d] = [-1, 0, 1, 2].map(q);
    let at = a.0 * (-t * (1.0 - t) * (1.0 - t)) + b.0 * (2.0 - 5.0 * t * t + 3.0 * t * t * t) + c.0 * (t * (1.0 + 4.0 * t - 3.0 * t * t)) + d.0 * (-t * t * (1.0 - t));
    (at * 0.5, lerp(b.1, c.1, t))
}

/// Spots along a line, each with its axes (the last one leads on) and how thick it is there. From one to the next they turn no more than they
/// have to: so the skin around them is not wrung.
const FINE: usize = 96;
#[optimize(size)]
fn axes(line: &dyn Fn(f32) -> (Vec3, f32), first: Vec3) -> Vec<(Affine3A, f32)> {
    let mut side = first;
    (0..=FINE).map(|i| {
        let s = |i: usize| i as f32 * 12.0 / FINE as f32;
        let ((at, r), way) = (line(s(i)), (line(s((i + 1).min(FINE))).0 - line(s(i.max(1) - 1)).0).normalize_or(Vec3::Y));
        side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        (Affine3A { matrix3: Mat3A::from_cols(side.into(), way.cross(side).into(), way.into()), translation: at.into() }, r)
    }).collect()
}

impl Bent {
    #[optimize(size)]
    fn new(rig: &Rig) -> Bent {
        let skin = rig.flesh(Part::Tuft).clone();
        let line = axes(&rest, Vec3::X);
        let rest = skin.pos.iter().map(|p| {
            let far = |i: &usize| Vec3::from(line[*i].0.translation).distance_squared(*p);
            // (Its tip comes back to its foot: the corners down there are none of that.)
            let i = (0..=if p.y < 1.91 { FINE / 3 } else { FINE }).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0);
            (i as f32, line[i].0.inverse().transform_point3(*p) / line[i].1)
        }).collect();
        Bent { skin, rest }
    }
}

impl Heli {
    fn goes(&mut self, turn: Turn, a: &mut Air) {
        (self.turn, self.t) = (turn, 0.0);
        a.blend(0.14);
    }
    /// How far it has come round once, while this thing holds. It dwells where its face is seen.
    fn round(&self, a: &Air) -> f32 {
        let u = if self.wound < 2 { part(0.04, HALF, a.gone()) } else { part(HALF + FALLS, 1.0 - LAST / a.high, a.gone()) };
        u * TAU - 0.55 * (u * TAU).sin()
    }

    /// Where its curl goes, in the axes of its head. `hand`: where its wing has the end of it.
    #[optimize(size)]
    fn stalk(&self, hand: Vec3, turned: f32, s: f32) -> (Vec3, f32) {
        let root = CURL[3].0;
        let own = Quat::from_rotation_y(turned);
        let winds = if self.turn == Turn::Cranks { part(0.0, CRANKS[self.wound.min(1)], self.t) } else { 0.0 };
        let (sin, cos) = self.at.sin_cos();
        let (rest, r) = rest(s);
        if s < 3.0 {
            return (rest, r);
        }
        let u = (s - 3.0) / 9.0;
        let mut p = root + own * (rest - root);
        let mut thick = r;
        // A propeller: a short stalk, and then flat out.
        if self.blade > 0.0 {
            let far = part(0.25, 1.0, u);
            let lags = -0.5 * far * far;
            let (s, c) = (sin * lags.cos() + cos * lags.sin(), cos * lags.cos() - sin * lags.sin());
            let out = LONG * far;
            let up = 0.13 * part(0.0, 0.3, u) + 0.035 * (far * PI).sin() + 0.02 * osc(self.t, 9.0) * far;
            let b = root + Vec3::new(out * c, up + 0.20 * out * s, out * s * 0.9);
            p = p.lerp(b, self.blade);
            thick = lerp(thick, 0.040 + 0.022 * (far * PI).sin(), self.blade);
        }
        // In its wing: over the side of its head, twisted more and more.
        if self.wing > 0.0 {
            let mut b = root.lerp(hand, u) + Vec3::new(0.10, 0.34, 0.06) * (u * PI).sin().max(0.0).powf(0.7);
            let twist = u * TAU * 2.0 * winds + self.at;
            b += Vec3::new(0.5 * twist.cos(), twist.sin(), 0.8 * twist.cos()) * 0.030 * winds * (u * PI).sin();
            p = p.lerp(b, self.wing);
            thick = lerp(thick, lerp(0.045, 0.036, winds), self.wing);
        }
        if self.knot > 0.0 {
            // (A trefoil, and its end sticks up.)
            let a = lerp(0.3, 0.3 + TAU * 0.93, part(0.16, 0.90, u));
            let b = Vec3::new(a.sin() + 2.0 * (2.0 * a).sin(), a.cos() - 2.0 * (2.0 * a).cos(), -1.4 * (3.0 * a).sin()) * 0.052;
            let b = root + Vec3::new(0.01, 0.20, 0.03) + b.lerp(Vec3::new(0.17, 0.19, 0.0), smooth(0.86, 1.0, u));
            p = p.lerp(b, self.knot);
            thick = lerp(thick, 0.036, self.knot);
        }
        (p, thick)
    }
    /// The other blade: it grows out of the first one.
    fn other(&self) -> [Vec3; 7] {
        let (sin, cos) = (self.at + PI).sin_cos();
        std::array::from_fn(|i| {
            let far = i as f32 / 6.0;
            let (lags, out) = (-0.5 * far * far, LONG * far * self.blade);
            let (s, c) = (sin * lags.cos() + cos * lags.sin(), cos * lags.cos() - sin * lags.sin());
            CURL[3].0 + Vec3::new(out * c, 0.13 + 0.035 * (far * PI).sin() + 0.20 * out * s, out * s * 0.9)
        })
    }
    /// How much it is no curl just now.
    fn odd(&self) -> f32 {
        self.blade.max(self.wing).max(self.knot).min(1.0)
    }

    /// Its wings lie before its chest: what are you looking at?
    fn folds(p: &mut Pose, k: f32) {
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise = lerp(w.raise, [0.55, 0.42][i], k);
            w.swing = lerp(w.swing, 1.25, k);
            w.twist = lerp(w.twist, -0.35, k);
        }
    }
    fn sits(p: &mut Pose, k: f32) {
        p.hips.y = -0.06 * k;
        p.squash *= 1.0 - 0.08 * k;
        for (f, side) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
            f.at += Vec3::new(0.05 * side, 0.05, 0.10) * k;
            (f.pitch, f.yaw) = (lerp(f.pitch, 0.85, k), lerp(f.yaw, 0.40, k));
        }
    }
}

impl Way for Heli {
    fn things(&self) -> bool {
        false
    }
    fn begin(&mut self, c: &mut Ctx, _a: &mut Air) {
        c.sound(Sound::Chuckle, 1.1, 0.35);
    }

    #[optimize(size)]
    fn steer(&mut self, c: &mut Ctx, a: &mut Air) {
        let (dt, was) = (c.dt, self.t);
        self.t += dt;
        let (t, slow) = (self.t, if a.low { 0.8 } else { 1.0 });
        let at = |x: f32| t >= x && was < x;
        let n = self.wound.min(1);
        // (However high it was: so long, and so long.)
        let cruise = -a.high * HALF / (a.high / 4.5).clamp(1.15, 1.55) * slow;
        let drops = -a.high * FALLS / (COUGHS + CRANKS[1]) * 1.25;
        let (mut blade, mut wing, mut spin) = (0.0, 0.0, 0.0);
        match self.turn {
            Turn::Cranks => {
                let len = CRANKS[n];
                wing = 1.0;
                // (Round and round, twice, with its wing.)
                spin = TAU * 2.0 / (len - 0.14) * smooth(0.06, 0.14, t) * smooth(len, len - 0.06, t);
                let falls = if n == 0 { -0.10 } else { drops };
                glide(&mut a.v.y, falls, if n == 0 { 0.10 } else { 0.06 }, dt);
                for i in 0..4 {
                    if at(0.10 + (len - 0.16) * i as f32 / 4.0) {
                        c.cues.push(Cue { pull: 0.2 + 0.2 * i as f32, ..Cue::new(Sound::Stretch, 1.1 + 0.15 * i as f32, 1.0) });
                        c.sound(Sound::Tick, 1.2 + 0.12 * i as f32, 0.45);
                    }
                }
                if t >= len {
                    // Let go!
                    self.wound += 1;
                    self.fast = 30.0;
                    a.v.y = if n == 0 { 1.5 } else { 0.9 };
                    c.soft.bounce(3.0);
                    c.soft.kick(Node::Belly, Vec3::new(0.0, -1.8, 0.0));
                    c.sound(Sound::Pop, 1.25, 0.8);
                    c.sound(Sound::DuangHead, 1.2, 0.5);
                    self.goes(Turn::Flies, a);
                    if n == 0 {
                        a.tells(c, &SAYS, 0);
                    }
                }
            }
            Turn::Flies => {
                blade = 1.0;
                spin = 34.0;
                // It bobs under it like something on a string.
                glide(&mut a.v.y, cruise * (1.0 + 0.10 * osc(t, 1.3)), 0.13, dt);
                a.v.x = 0.16 * osc(t, 0.6) * a.side;
                if let Some(p) = self.poked {
                    self.poked = (p < STARES).then_some(p + dt);
                    if p < SKIPS {
                        (spin, blade) = (0.0, 0.8);
                        a.v.y -= 16.0 * dt;
                    } else if p - dt < SKIPS {
                        (self.fast, a.v.y) = (30.0, 1.1);
                        c.soft.bounce(2.6);
                        c.sound(Sound::Pop, 1.35, 0.6);
                    }
                }
                let beat = 0.13;
                if (t / beat).floor() > (was / beat).floor() && spin > 0.0 {
                    c.sound(Sound::Whoosh, 1.75 + 0.1 * osc(t, 0.9), 0.20);
                }
                if a.h < LAST {
                    self.poked = None;
                    c.sound(Sound::Puff, 0.9, 0.5);
                    self.goes(Turn::Drops, a);
                } else if self.wound < 2 && a.gone() > HALF && self.poked.is_none() {
                    self.goes(Turn::Coughs, a);
                }
            }
            Turn::Coughs => {
                // Puff. Puff-puff. Nothing.
                blade = smooth(0.62, 0.34, t);
                spin = 22.0 * smooth(0.30, 0.0, t) + 9.0 * bump(part(0.24, 0.40, t));
                glide(&mut a.v.y, lerp(0.7 * cruise, drops, smooth(0.15, COUGHS, t)), 0.07, dt);
                a.v.x *= (-5.0 * dt).exp();
                for (x, pitch) in [(0.03, 1.1), (0.25, 0.9)] {
                    if at(x) {
                        c.sound(Sound::Puff, pitch, 0.8);
                        c.soft.bounce(-1.3);
                        c.fx.pop(Bit::Puff, Vec2::new(0.1, a.up() + 2.15), c.rng);
                    }
                }
                if at(0.40) {
                    c.sound(Sound::Surprise, 1.1, 0.5);
                    a.tells(c, &SAYS, 1);
                }
                if t >= COUGHS {
                    self.goes(Turn::Cranks, a);
                }
            }
            Turn::Drops => {
                blade = smooth(0.16, 0.05, t);
                a.v.y -= 0.75 * HEAVY * dt;
                a.v.x = 0.0;
            }
        }
        glide(&mut self.blade, blade, 0.035, dt);
        glide(&mut self.wing, wing, 0.035, dt);
        let half = if spin > self.fast { 0.05 } else { 0.03 };
        glide(&mut self.fast, spin, half, dt);
        self.at = (self.at + self.fast * dt) % TAU;
    }

    #[optimize(size)]
    fn pose(&mut self, c: &mut Ctx, a: &mut Air) {
        let (t, side) = (self.t, a.side);
        let p = &mut *c.pose;
        (p.pivot, p.life, p.curious) = (0.9, 0.3, 0.0);
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.at = Vec3::new(0.0, -0.04, 0.02);
            f.pitch = -0.55 + 0.12 * osc(a.t + 0.4 * i as f32, 0.9);
        }
        match self.turn {
            Turn::Cranks => {
                let n = self.wound.min(1);
                let round = self.at;
                p.head.z = 0.15 + 0.05 * round.sin();
                p.head.y = 0.14;
                p.head.x = -0.05 + 0.03 * round.cos();
                p.lean.z = -0.05 * round.sin();
                p.squash = 1.0 - 0.06 * smooth(0.0, CRANKS[n], t) - 0.02 * round.cos();
                p.wing[1].raise = if n == 0 { 0.35 } else { 1.2 + 0.4 * osc(t, 8.0) };
                if n == 0 {
                    // Its tongue helps.
                    mien::KEEN.looking(0.75, 0.75).put(p);
                } else {
                    mien::STARTLED.looking(0.6, if t < 0.2 { -0.6 } else { 0.6 }).put(p);
                    p.beak = 0.5;
                    for (i, f) in p.foot.iter_mut().enumerate() {
                        f.pitch = -0.3 + 0.5 * osc(t + 0.12 * i as f32, 4.5);
                    }
                }
            }
            Turn::Flies => {
                self.yaw = -side * self.round(a);
                p.yaw = self.yaw;
                p.roll = 0.05 * osc(t, 0.9);
                // It hangs from that: long, and its weight below.
                p.squash = 1.06 + 0.02 * osc(t, 2.6);
                p.head.x = 0.06;
                p.head.z = 0.012 * osc(t, 13.0);
                p.tail.x = 0.25 * osc(t, 1.6);
                Self::folds(p, 1.0);
                mien::SMUG.mix(&mien::RESIGNED, 0.45).looking(0.25 * osc(t, 0.35), 0.05).put(p);
                p.face.smile = 0.5;
                if let Some(s) = self.poked {
                    // What was that?
                    let k = hold(s, STARES, 0.10, 0.25);
                    let front = (p.yaw / TAU).round() * TAU;
                    p.yaw = lerp(p.yaw, front, k);
                    p.squash += 0.10 * bump(part(0.0, 0.34, s));
                    mien::HUFFY.looking(0.0, 0.05).on(p, k);
                    if s < SKIPS {
                        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (1.25, 0.2));
                        mien::STARTLED.put(p);
                    }
                }
            }
            Turn::Coughs => {
                // It looks down. That is far.
                let looks = smooth(0.22, 0.32, t);
                p.head.x = lerp(0.10, -0.36, looks);
                p.crane.y = 0.06 * looks;
                p.squash = 1.03 - 0.05 * bump(part(0.0, 0.14, t)) - 0.05 * bump(part(0.24, 0.38, t));
                Self::folds(p, smooth(0.45, 0.30, t));
                mien::CALM.looking(0.0, 0.9).put(p);
                mien::STARTLED.looking(0.0, -1.0).on(p, looks);
            }
            Turn::Drops => {
                for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
                    p.wing[i].raise = 1.35 + 0.4 * osc(t + 0.05 * i as f32, 7.0);
                    p.foot[i].at = Vec3::new(0.05 * side, 0.02, 0.10);
                    p.foot[i].pitch = 0.5;
                }
                p.lean.x = 0.06;
                mien::STARTLED.looking(0.0, -0.8).put(p);
            }
        }
    }

    fn poked(&mut self, c: &mut Ctx, a: &mut Air, _on: Option<Region>) {
        if self.turn == Turn::Flies && self.poked.is_none_or(|p| p > SKIPS) {
            self.poked = Some(0.0);
            a.blend(0.08);
            c.sound(Sound::Puff, 1.2, 0.7);
            c.sound(Sound::Ga, 1.25, 0.5);
        }
        c.soft.bounce(1.5);
    }

    #[optimize(size)]
    fn landed(&mut self, c: &mut Ctx, a: &mut Air) {
        // Duang. Duang. Dng.
        let n = a.falls as usize;
        let hard = [1.0, 0.68, 0.40][(n - 1).min(2)];
        thud(c, hard);
        c.soft.kick(Node::Butt, Vec3::new(0.0, 2.4 * hard, 0.0));
        a.v = Vec2::new(0.0, [3.2, 1.9, 0.0][(n - 1).min(2)]);
        if n == 1 {
            self.blade = 0.0;
            self.t = 0.0;
        }
    }

    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, a: &mut Air) -> bool {
        let (t, was) = (a.t, a.t - c.dt);
        let at = |x: f32| t >= x && was < x;
        let slow = if a.low { 0.5 } else { 1.0 };
        // It gets a knot as it comes down, and out of that it comes with a snap.
        self.wing = 0.0;
        self.knot = if t < LOOSE { back_out(part(0.02, 0.22, t)) } else { 1.0 - back_out(part(LOOSE, LOOSE + 0.20, t)) };
        if at(KNOT) { c.sound(Sound::Squeak, 1.2, 0.35) }
        if at(SHAKES) { c.sound(Sound::Shake, 1.1, 0.6) }
        if at(LOOSE) {
            c.sound(Sound::Pop, 1.3, 0.8);
            c.sound(Sound::DuangHead, 1.15, 0.5);
            c.soft.kick(Node::Tuft, Vec3::new(3.0, 1.5, 0.0));
            if !a.low { c.fx.pop(Bit::Star, Vec2::new(0.1, 2.2), c.rng) }
        }
        if at(UP) {
            c.soft.bounce(1.9);
            a.tells(c, &SAYS, 2);
        }
        let (sits, shakes) = (smooth(0.0, 0.08, t) * smooth(UP + 0.20, UP, t), hold(t - SHAKES, LOOSE - SHAKES, 0.08, 0.06) * slow);
        let hops = (a.h / 0.20).min(1.0);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.3, 0.0);
        Self::sits(p, sits);
        p.squash += 0.05 * hops + k!(t - UP; 0 0, 0.10 -0.06, 0.28 0.06, 0.5 0);
        p.roll = 0.10 * a.side * hops * if a.falls > 1 { -1.0 } else { 1.0 };
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise = lerp(0.30, 1.15, hops) * sits + 0.45 * shakes * (0.5 + 0.5 * osc(t - SHAKES + 0.1 * i as f32, 5.2));
        }
        mien::TICKLED.strong(0.9).put(p);
        // What is that on its head?
        let sees = smooth(KNOT - 0.12, KNOT, t);
        mien::SQUINT.looking(0.0, 1.0).on(p, sees);
        p.head.x += 0.16 * sees * smooth(SHAKES, SHAKES - 0.1, t);
        if shakes > 0.0 {
            p.head.y = 0.55 * osc(t - SHAKES, 5.2) * shakes;
            p.head.z = 0.10 * osc(t - SHAKES + 0.05, 5.2) * shakes;
            mien::TICKLED.strong(0.7).on(p, shakes);
        }
        // Nothing has happened.
        let proud = smooth(LOOSE + 0.08, LOOSE + 0.25, t);
        mien::SMUG.looking(0.8 * a.side, 0.1).on(p, proud);
        p.head.y += 0.28 * a.side * proud * smooth(OVER, OVER - 0.3, t);
        p.tail.x = 0.35 * osc(t, 3.0) * proud;
        t > OVER
    }

    #[optimize(size)]
    fn reach(&self, a: &Air) -> [Reach; 2] {
        if a.falls > 0 {
            return Default::default();
        }
        match self.turn {
            Turn::Cranks => {
                // (Its wing goes round and round.)
                let (len, to) = (CRANKS[self.wound.min(1)], self.hand() + Vec3::Y * a.up());
                let grip = smooth(0.0, 0.12, self.t) * smooth(len, len - 0.05, self.t);
                [Reach { to, along: Vec3::new(0.25, 0.95, 0.1), out: Vec3::X, round: 0.1, grip }, Reach::default()]
            }
            // One lies on the other, before its chest.
            Turn::Flies => {
                let p = a.seen();
                let grip = smooth(0.10, 0.30, self.t) * self.poked.map_or(1.0, |s| smooth(SKIPS, SKIPS + 0.2, s) + smooth(0.06, 0.0, s));
                [(1.0, 0.66, 0.60), (-1.0, 0.56, 0.58)].map(|(side, y, z)| {
                    let (from, to) = (Rig::place(p, Vec3::new(0.40 * side, y, z)), Rig::place(p, Vec3::new(0.12 * side, y, z + 0.06)));
                    let out = Rig::place(p, Vec3::new(0.12 * side, y, z + 1.0)) - to;
                    Reach { to, along: (to - from).normalize_or(Vec3::X), out: out.normalize_or(Vec3::Z), round: 0.12, grip }
                })
            }
            _ => Default::default(),
        }
    }

    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam, a: &Air) {
        let odd = self.odd() * a.here();
        if odd < 0.01 {
            return;
        }
        let cam = &cam.worn();
        let mut bent = self.bent.borrow_mut();
        let b = bent.get_or_insert_with(|| Bent::new(rig));
        let head = rig.hook(Hook::Crown) * Affine3A::from_translation(-rig.rest(Hook::Crown));
        let (back, turned) = (head.inverse(), rig.curl);
        // (So short a wing does not get everywhere: the end of it is where that is.)
        let hand = back.transform_point3(Vec3::from(rig.hook(Hook::WingL).translation) + Vec3::new(-0.03, -0.05, 0.06));
        // What is no longer odd is where its springs have it.
        let real: Vec<Vec3> = rig.now(Part::Tuft, cam).map(|p| back.transform_point3(p)).collect();
        let mix = smooth(0.0, 0.35, odd);
        let line = axes(&|s| self.stalk(hand, turned, s), Quat::from_rotation_y(turned) * Vec3::X);
        let foot = 3.0 / 12.0 * FINE as f32;
        for (i, (s, off)) in b.rest.iter().enumerate() {
            let (own, r) = line[*s as usize];
            b.skin.pos[i] = real[i].lerp(own.transform_point3(*off * r), mix * smooth(0.7 * foot, foot, *s));
        }
        b.skin.refresh();
        // (Its root lies in the skin of the head, and faces as that does.)
        for (n, (p, (s, _))) in b.skin.nrm.iter_mut().zip(b.skin.pos.iter().zip(&b.rest)) {
            let out = Vec3::new(p.x, 0.10, p.z).normalize();
            *n = out.lerp(*n, smooth(0.5 * foot, 1.3 * foot, *s)).normalize_or(Vec3::Y);
        }
        self.hub.set(head.transform_point3(CURL[3].0 + Vec3::Y * 0.17));
        rig.lay(Part::Tuft, &b.skin, &head, cam);
        if self.blade > 0.15 {
            let k = self.blade * a.here();
            let m = Mesh::tube(&self.other(), &|u| (0.040 + 0.022 * (u * PI).sin()) * k, 8, &|u| curl_colour(0.4 + 0.6 * u));
            rig.add(&m, &head, Paint::SOFT, cam);
            Line::around(&[&m]).draw(rig, &head, Vec3::ONE, cam);
        }
    }

    /// Nobody can see a blade that is so fast: only where it has been.
    fn air(&self, c: &mut Canvas, cam: &Cam, a: &Air) {
        let fast = smooth(9.0, 24.0, self.fast) * self.blade * a.here();
        if fast < 0.02 || a.falls > 0 {
            return;
        }
        let mid = cam.worn().at(self.hub.get());
        let (wide, high) = (LONG * cam.unit, 0.17 * cam.unit);
        let at = self.at;
        c.wash(mid, wide * 1.05, |q| {
            let e = Vec2::new(q.x / wide, q.y / high);
            let r = e.length();
            let edge = smooth(1.0, 0.94, r);
            // Streaks run after both of the blades.
            let round = ((e.y.atan2(e.x) + at) / PI).rem_euclid(1.0);
            let streak = 0.20 + 0.34 * round * round;
            (0xFFB44A, fast * edge * streak * smooth(0.05, 0.45, r) + 0.30 * fast * smooth(0.10, 0.03, (r - 0.96).abs()))
        });
    }
}

impl Heli {
    /// Where its wing is as it cranks, on a duck whose feet stand at 0.
    fn hand(&self) -> Vec3 {
        CRANK + Vec3::new(0.06 * self.at.cos(), 0.11 * self.at.sin(), 0.06 * self.at.cos())
    }
}
