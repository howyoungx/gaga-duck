//! On skis. Snow comes with it: only as much as is under its boards. Down it goes in wide turns, deep in the knees, over a little jump on
//! the way, and at the bottom it stops as ice hockey players do: across, leaning back, and all the snow flies on without it. It stands.
//! It looks good. Then the rest of the snow gets there.
//!
//! Its way is the line of a river: which way it heads swings to and fro (`phi` counts that), and as it always goes forward, it winds. Snow
//! stays where it has been thrown: `x` and `a.h` say where the duck is among all that.
use super::{thud, Air, Says, Way};
use crate::acts::keys::osc;
use crate::acts::{Ctx, Room};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::props::{dress, ski as things};
use crate::reach::Reach;
use crate::rig::{astride, Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth, Wob};
use glam::{vec2, vec3, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};

const SAYS: Says = [
    ("descend.ski.go", &["雪是我自带的。", "让开，我不会拐弯。", "电梯坏了，我滑下去。", "专业的，别学我。", "这山太矮，没意思。", "你松手，我起滑。"]),
    ("descend.ski.mid", &["这叫单脚，加分的。", "谁动我雪场了？", "没摔！那是花样！", "刚才那下不算。", "故意的！都看到没？"]),
    ("descend.ski.down", &["这叫冰球急停，懂？", "不冷。是雪怕我。", "我故意埋起来的。", "帅完了，不许拍照。", "雪人？没见过。", "十分。再加两分。"]),
];
/// When it has come round three times too often.
const WHIRL: Says = [("", &[]), ("", &[]), ("descend.ski.whirl", &["转三圈，是礼貌。", "我没晕，是桌子在转。", "陀螺收尾，附加分。", "停了吗？我停了吗？", "刹过头？这叫收尾。"])];

/// So far it turns away from straight down (radians).
const WIDE: f32 = 1.25;
/// So long it puts all that on.
const GEAR: f32 = 0.48;
const SNAP: f32 = 0.30;
/// A jump: so long up the little ramp, so long in the air.
const RAMP: f32 = 0.13;
const FLIES: f32 = 0.60;
/// At the bottom: its edges bite, it has stopped, it stands there and looks good; the rest of the snow arrives; it shakes that off, three
/// times; pushes up its goggles; that is all.
const BITE: f32 = 0.13;
const HALT: f32 = 0.50;
const COOL: f32 = 0.80;
const WHUMP: f32 = 1.28;
const SHAKES: f32 = 1.76;
const SHAKE: f32 = 0.21;
const UP: f32 = 2.42;
const OVER: f32 = 3.30;
/// Once in a while it has braked too hard: it has come round for the last time; sees us again.
const ROUND: f32 = 1.25;
const SEES: f32 = 1.62;

/// The fan has three sheets: how steep (from, to), how fast, and how large its lumps are.
const FAN: [[f32; 6]; 3] = [[0.50, 1.12, 5.5, 9.4, 0.09, 0.24], [0.12, 0.60, 5.0, 9.0, 0.05, 0.17], [0.70, 1.36, 6.0, 9.6, 0.025, 0.09]];
/// What hits the glass: where, how large, how late.
const GLASS: [(f32, f32, f32, f32); 5] = [(1.05, 1.95, 0.17, 0.05), (2.05, 1.35, 0.23, 0.14), (2.60, 2.25, 0.15, 0.23), (1.50, 0.85, 0.14, 0.32), (-0.98, 2.05, 0.13, 0.41)];
/// And how it bursts there: round its middle so many lumps, these large.
const BURST: [(f32, f32, f32); 11] = [
    (0.0, 0.0, 0.80), (0.25, 0.50, 0.52), (0.72, 0.10, 0.44), (0.25, 0.62, 0.50), (-0.52, 0.50, 0.36), (-0.88, -0.05, 0.28), (-0.35, -0.60, 0.48),
    (0.45, -0.72, 0.30), (1.36, 0.42, 0.13), (-0.62, 1.12, 0.17), (-1.20, -0.72, 0.11),
];

#[derive(Clone, Copy, PartialEq, Default)]
enum Turn {
    #[default]
    Gear,
    Skis,
    Stops,
}

/// What it does in the air.
#[derive(Clone, Copy, PartialEq)]
enum Trick { Grabs, Spins, Jolted }

/// Snow that flies: a lump, or dust.
struct Flake { at: Vec2, v: Vec2, r: f32, t: f32, len: f32, dust: bool }
/// Snow that it has run over: where, which way it went there.
struct Mark { at: Vec2, way: Vec2, t: f32, on: bool, lump: f32 }

#[derive(Default)]
pub struct Ski {
    turn: Turn,
    /// Seconds since it has all that on.
    t: f32,
    phi: f32,
    end: f32,
    secs: f32,
    /// To which side it goes first, how wide (1: as it likes), and to which side it goes at the end (0: nobody knows yet).
    first: f32,
    wide: f32,
    last: f32,
    x: f32,
    h: f32,
    went: Vec2,
    /// In the air, since; and where on its way it jumps, and where it nearly falls.
    hop: Option<(f32, Trick)>,
    jumps: f32,
    slips: f32,
    flips: bool,
    whirls: bool,
    /// A finger has pushed it: so fast it goes aside.
    dart: f32,
    /// Its goggles (1: on its forehead); how far it leans over as it stops (to the left), how low it is, where its scarf is blown.
    lift: Wob,
    tilt: Wob,
    low: Wob,
    blown: [Wob; 2],
    flakes: Vec<Flake>,
    marks: Vec<Mark>,
    /// Lumps on the glass before us: where, how large, since when.
    glass: Vec<(Vec2, f32, f32)>,
    due: f32,
    wears: usize,
    tips: Cell<[Vec3; 2]>,
}

/// That way, as it stands there now.
#[optimize(size)]
#[inline(never)]
fn way(p: &Pose, at: Vec3, by: Vec3) -> Vec3 {
    (Rig::place(p, at + by) - Rig::place(p, at)).normalize_or(Vec3::Z)
}

/// What is left of its way down from there on, if all of it was as long as `end`; or how far aside half a turn goes.
#[optimize(size)]
fn left(from: f32, end: f32, aside: bool) -> f32 {
    let step = (end - from) / 32.0;
    (0..32).map(|i| WIDE * (from + step * (i as f32 + 0.5)).sin()).map(|a| if aside { a.sin() } else { a.cos() }).sum::<f32>() * step
}
/// How high a jump is, so long after it began.
fn hopped(t: f32) -> f32 {
    let (ramp, up) = (0.22, 2.0 * 0.22 / RAMP);
    let u = t - RAMP;
    if u < 0.0 { ramp * (t / RAMP).powi(2) } else { (ramp + up * u - (ramp / FLIES + up) / FLIES * u * u).max(0.0) }
}

// (What stands here in many places: one copy of each will do. The page has to be fetched.)
fn side(i: usize) -> f32 {
    1.0 - 2.0 * i as f32
}
#[optimize(size)]
#[inline(never)]
fn swings(w: &mut Wob, goal: f32, hz: f32, damp: f32, dt: f32) {
    w.step(goal, hz, damp, dt);
}
#[optimize(size)]
#[inline(never)]
fn plays(c: &mut Ctx, sound: Sound, pitch: f32, gain: f32) {
    c.sound(sound, pitch, gain);
}
#[inline(never)]
fn dice(c: &mut Ctx, a: f32, b: f32) -> f32 {
    c.rng.range(a, b)
}
#[inline(never)]
fn says(c: &mut Ctx, a: &Air, what: &Says, n: usize) {
    a.tells(c, what, n);
}
/// Its belly, pulled that far.
#[optimize(size)]
#[inline(never)]
fn duang(c: &mut Ctx, pull: f32, gain: f32) {
    c.cues.push(Cue { pull, ring: None, ..Cue::new(Sound::DuangBelly, 1.0, gain) });
}
/// (Seen from the side one of its feet would point outwards.)
#[optimize(size)]
#[inline(never)]
fn astraddle(p: &mut Pose) {
    for i in 0..2 {
        p.foot[i].yaw -= astride(p.yaw, side(i))[1];
    }
}
/// Such a lump (its middle and how large), no larger than that the edge of the picture does not cut it off.
#[optimize(size)]
#[inline(never)]
fn fits(c: &Canvas, unit: f32, q: Vec3) -> Vec3 {
    let edge = q.x.min(q.y).min(c.w as f32 - q.x).min(c.h as f32 - q.y);
    vec3(q.x, q.y, q.z.min(0.8 * edge - 0.07 * unit).max(0.0))
}

impl Ski {
    /// Where that place among the snow is in the picture.
    #[optimize(size)]
    #[inline(never)]
    fn seen(&self, cam: &Cam, a: &Air, at: Vec2, z: f32) -> Vec2 {
        cam.at((at - vec2(self.x, a.h - a.up())).extend(z))
    }
    fn air(&self) -> f32 {
        self.hop.map_or(0.0, |(t, _)| smooth(RAMP - 0.03, RAMP + 0.06, t) * smooth(RAMP + FLIES + 0.02, RAMP + FLIES - 0.05, t))
    }
    /// How much it is about to fall: 0 to 1, over so much of its way.
    fn slip(&self) -> f32 {
        if self.slips > 0.0 { part(self.slips, self.slips + 1.9, self.phi) } else { 0.0 }
    }

    /// A way that fits between the edges of its screen: the narrower, the more turns.
    #[optimize(size)]
    fn plans(&mut self, a: &Air) {
        let mut n = if a.high < 4.8 { 3 } else { 4 };
        loop {
            self.end = PI * (n as f32 - 0.5);
            let odd = if n % 2 == 1 { 1.0 } else { -1.0 };
            // (At the end it goes to where there is more room: that is where its snow flies.)
            (self.last, self.first) = (a.side, a.side * odd);
            let wide = a.high / left(0.0, self.end, false) * left(0.0, PI, true);
            let room = |side: f32| a.free[(side > 0.0) as usize] - 0.1;
            self.wide = (room(self.first) / wide).min((room(self.last) - 1.7).max(0.3) / (0.6 * wide)).clamp(0.0, 1.0);
            if self.wide > 0.75 || n > 6 {
                break;
            }
            n += 1;
        }
        self.secs = (a.high / 2.3).clamp(1.9, 3.3).max(0.52 * n as f32) * if a.low { 1.2 } else { 1.0 };
    }

    #[optimize(size)]
    #[inline(never)]
    fn lump(&mut self, at: Vec2, v: Vec2, r: f32, len: f32) {
        self.flakes.push(Flake { at, v, r, t: 0.0, len, dust: false });
    }
    /// So many lumps from there, thrown that way; how far to all sides, and how large.
    #[optimize(size)]
    fn throws(&mut self, c: &mut Ctx, n: usize, from: Vec2, v: Vec2, wild: f32, r: [f32; 2]) {
        for _ in 0..n {
            let [x, y, far, up] = [0.22, 0.05, wild, wild].map(|k| k * dice(c, -1.0, 1.0));
            let (at, v) = (from + vec2(x, y), v + vec2(far, up));
            let size = c.rng.unit();
            self.lump(at, v, lerp(r[0], r[1], size * size), dice(c, 0.55, 1.05));
            self.flakes.last_mut().unwrap().dust = c.rng.chance(0.22);
        }
        let most = self.flakes.len().saturating_sub(360);
        self.flakes.drain(..most);
    }
    /// How many of so many a second are due now.
    fn now(&mut self, each: f32, dt: f32) -> usize {
        self.due += each * dt;
        let n = self.due.floor();
        self.due -= n;
        n as usize
    }

    /// Whatever flies, lies and hangs about it.
    #[optimize(size)]
    fn stirs(&mut self, c: &mut Ctx, a: &Air) {
        let dt = c.dt;
        self.x += c.walk.x;
        self.h = a.h;
        let at = vec2(self.x, a.h);
        let flies = self.air() > 0.5;
        self.went = vec2(a.v.x, a.v.y.min(0.0)).try_normalize().filter(|_| a.v.length() > 0.3).unwrap_or(self.went);
        self.marks.iter_mut().for_each(|m| m.t += dt);
        self.marks.retain(|m| m.t < 0.95);
        if self.marks.last().is_none_or(|m| m.at.distance(at) > 0.09 || m.on == flies) {
            self.marks.push(Mark { at, way: self.went, t: 0.0, on: !flies, lump: dice(c, 0.82, 1.18) });
        }
        for f in &mut self.flakes {
            f.t += dt;
            f.at += f.v * dt;
            let (drag, falls) = if f.dust { (3.4, 1.6) } else { (1.1, 12.5) };
            f.v = f.v * (-drag * dt).exp() - Vec2::Y * (falls * dt);
            if f.at.y < 0.35 * f.r && f.v.y < 0.0 {
                // It lies there, and melts.
                if f.v != Vec2::ZERO && !f.dust {
                    f.len = f.t + 0.50 + 2.0 * f.r;
                }
                (f.at.y, f.v) = (0.35 * f.r, Vec2::ZERO);
            }
        }
        self.flakes.retain(|f| f.t < f.len);
        for g in &mut self.glass {
            g.2 += dt;
            // It sticks, slips a little, sticks.
            g.0.y -= dt * (0.05 + 0.34 * smooth(0.1, 0.9, osc(g.2 + g.1 * 9.0, 0.8))) * smooth(0.25, 0.8, g.2);
        }
        self.glass.retain(|g| g.2 < 2.3);
        let goal = vec2(-0.34 * a.v.x, -0.45 - 0.36 * a.v.y).clamp_length_max(1.2);
        swings(&mut self.blown[0], goal.x, 1.9, 0.26, dt);
        swings(&mut self.blown[1], goal.y, 2.1, 0.34, dt);
    }

    #[optimize(size)]
    fn rides(&mut self, c: &mut Ctx, a: &mut Air) {
        let (phi, dt) = (self.phi, c.dt);
        // Which way it turns just now (1: to the right of the picture), and how deep it lies in that turn.
        let (head, turn, air) = (self.first * WIDE * phi.sin(), self.first * phi.cos(), self.air());
        let (inn, deep) = (turn.signum(), smooth(0.35, 0.90, turn.abs()) * smooth(0.6, 1.5, phi) * (1.0 - air));
        let slip = self.slip();
        let falls = hold(slip, 1.0, 0.16, 0.22);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.0, 0.0);
        p.yaw = 0.95 * head;
        p.pitch = -0.26;
        p.lean.x = 0.10;
        p.roll = -0.54 * inn * deep;
        p.squash = 1.05 - 0.25 * deep;
        p.hips.y = -0.05 * deep;
        // Its head stays upright, and looks where it will go.
        p.head = vec3(0.16, 0.30 * inn * deep, 0.30 * inn * deep);
        for i in 0..2 {
            let side = side(i);
            let inner = (side == inn) as u8 as f32;
            p.wing[i].raise = lerp(0.85 + 0.10 * osc(self.t + 0.2 * i as f32, 1.7), lerp(1.55, 0.55, inner), deep);
            p.wing[i].swing = lerp(-0.25, lerp(-0.35, 0.55, inner), deep);
            p.foot[i].at = vec3(0.03 * side, 0.0, 0.0);
        }
        mien::KEEN.put(p);
        if let Some((t, trick)) = self.hop {
            let u = part(RAMP, RAMP + FLIES, t);
            p.squash -= 0.20 * bump(part(0.0, RAMP + 0.02, t)) - 0.16 * bump(part(0.0, 0.35, u));
            match trick {
                Trick::Grabs => {
                    // Its tips come up, and it has hold of one.
                    p.yaw = lerp(p.yaw, 0.55 * head.signum(), air);
                    p.squash -= 0.14 * air;
                    p.pitch += 0.30 * air;
                    p.lean.x -= 0.16 * air;
                    for (i, f) in p.foot.iter_mut().enumerate() {
                        f.at += vec3(0.0, 0.13, -0.10) * air;
                        (f.pitch, f.yaw) = (0.45 * air, -0.16 * air);
                        p.wing[i].raise = lerp(p.wing[i].raise, 1.5, air);
                    }
                    mien::HAPPY.on(p, air);
                }
                Trick::Spins => {
                    p.yaw += self.first * TAU * smooth(0.02, 0.96, u);
                    p.squash += 0.06 * air;
                    p.foot.iter_mut().for_each(|f| f.at.y += 0.06 * air);
                    p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (lerp(w.raise, 0.35, air), lerp(w.swing, 1.1, air)));
                    mien::HAPPY.on(p, air);
                }
                Trick::Jolted => {
                    p.yaw = lerp(p.yaw, 0.0, air);
                    p.roll += 0.16 * air * osc(t, 3.5);
                    p.squash += 0.08 * air;
                    for i in 0..2 {
                        let side = side(i);
                        p.foot[i].at.x += 0.17 * side * air;
                        (p.foot[i].yaw, p.foot[i].pitch) = (0.45 * air, 0.25 * air);
                        p.wing[i].raise = lerp(p.wing[i].raise, 1.6 + 0.3 * osc(t + 0.04 * i as f32, 7.0), air);
                    }
                    mien::STARTLED.on(p, smooth(0.0, 0.08, t));
                }
            }
        }
        if falls > 0.0 {
            // Its boards run away from under it. One is in the air; it rows with its wings; and there it stands again.
            let back = smooth(0.78, 0.92, slip) * smooth(1.0, 0.92, slip);
            p.yaw = lerp(p.yaw, 0.72 * head.signum(), falls);
            p.pitch += falls * (0.62 + 0.13 * osc(self.t, 3.2)) - 0.30 * back;
            p.head.x = lerp(p.head.x, -0.25, falls);
            p.squash += 0.05 * falls;
            let ours = (head > 0.0) as usize;
            p.foot[ours].at += vec3(0.0, 0.20, -0.25) * falls;
            p.foot[ours].pitch = 0.55 * falls + 0.15 * falls * osc(self.t, 5.0);
            for (i, w) in p.wing.iter_mut().enumerate() {
                w.raise = lerp(w.raise, 1.15 + 0.60 * osc(self.t + 0.07 * i as f32, 6.0), falls);
                w.swing = lerp(w.swing, 0.1 + 0.5 * osc(self.t + 0.05, 6.0), falls);
            }
            mien::STARTLED.looking(0.5 * head.signum(), -0.6).on(p, falls);
        }
        astraddle(p);
        let jolted = matches!(self.hop, Some((_, Trick::Jolted)));
        swings(&mut self.lift, if jolted { 0.7 * air } else { 0.75 * falls }, 5.0, 0.35, dt);
        // Snow flies out of the turn: an arc of it; a little always.
        let n = self.now((110.0 * deep * deep + 16.0 * (1.0 - air)) * if a.low { 0.5 } else { 1.0 }, dt);
        let from = vec2(self.x - 0.34 * inn * deep, a.h + 0.02);
        let v = vec2(-inn * 3.1, 2.3) * deep + a.v * 0.35;
        self.throws(c, n, from, v, 0.5 + 1.1 * deep, [0.025, 0.05 + 0.075 * deep]);
    }

    /// It stands across, and then it stands. `s`: the side that it came towards.
    #[optimize(size)]
    fn stops(&mut self, c: &mut Ctx, a: &mut Air) -> bool {
        let (t, was, s, dt) = (a.t, a.t - c.dt, self.last, c.dt);
        let at = |x: f32| t >= x && was < x;
        let much = if a.low { 0.5 } else { 1.0 };
        let brakes = smooth(BITE - 0.02, BITE + 0.03, t) * (t < HALT) as u8 as f32;
        if at(BITE) {
            plays(c, Sound::Brake, 1.0, 1.0);
            plays(c, Sound::DuangBelly, 0.9, 0.5);
        }
        // Slower and slower, and then all at once not at all: what is soft goes on, and comes back.
        if t >= HALT {
            a.v.x = 0.0;
        } else if t > BITE {
            a.v.x -= a.v.x.signum() * (4.4 / (HALT - BITE) * 0.82 * dt).min(a.v.x.abs());
        }
        let (lean, low) = if t < BITE { (-0.10 * s, 1.08) } else if t < HALT { (0.58 * s, 0.72) } else { (0.12 * s, 1.0) };
        let stands = t >= HALT;
        swings(&mut self.tilt, lean, if stands { 2.6 } else { 4.6 }, if stands { 0.25 } else { 0.50 }, dt);
        swings(&mut self.low, low, if stands { 3.0 } else { 4.6 }, if stands { 0.24 } else { 0.50 }, dt);
        if at(HALT) {
            self.tilt.v -= 2.6 * s;
            self.low.v += 1.5;
            self.blown[0].v += 7.0 * s;
            c.soft.shake(vec3(3.2 * s, 0.6, 0.0));
            c.soft.kick(Node::Belly, vec3(3.4 * s, 0.4, 0.8));
            c.soft.kick(Node::Butt, vec3(2.6 * s, 0.0, 0.0));
            c.soft.kick(Node::Tuft, vec3(6.0 * s, 0.0, 0.0));
            duang(c, 0.9, 0.9);
        }
        // The fan: a sheet of lumps, more of them low and far, and dust that hangs in the air.
        let n = self.now(620.0 * brakes * (1.0 - 0.5 * part(BITE, HALT, t)) * much, dt);
        for k in 0..n {
            let from = vec2(self.x + s * (0.30 + 0.16 * k as f32 / n as f32), 0.04);
            let [flat, steep, slow, quick, small, large] = FAN[c.rng.below(3)];
            let (up, fast) = (dice(c, flat, steep), dice(c, slow, quick));
            self.throws(c, 1, from, vec2(s * up.cos(), up.sin()) * fast + vec2(a.v.x * 0.55, 0.0), 0.35, [small, large]);
        }
        if at(HALT - 0.12) {
            // Some of it is for us.
            self.glass.extend(GLASS.iter().map(|&(x, y, r, late)| (vec2(self.x + s * x, y), r, -late)));
        }
        if let Some(g) = self.glass.iter().find(|g| g.2 >= 0.0 && g.2 < dt) {
            plays(c, Sound::Plop, 0.55 + g.1, 0.5);
        }

        let whirl = self.whirls;
        let across = lerp(1.18 * s, -0.46 * s, back_out(part(BITE - 0.05, BITE + 0.13, t)));
        let cool = smooth(HALT + 0.05, COOL - 0.05, t);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.0, 0.0);
        p.yaw = across;
        p.roll = self.tilt.x + 0.018 * brakes * osc(t, 21.0);
        p.squash = self.low.x + 0.012 * brakes * osc(t, 26.0);
        p.pitch = -0.16 * brakes;
        // Its head is late.
        p.head = vec3(0.05 - 0.10 * brakes, 0.58 * s * smooth(BITE, BITE + 0.15, t), -0.45 * self.tilt.x - 0.030 * self.tilt.v);
        for i in 0..2 {
            p.wing[i].raise = 0.9 + 0.6 * brakes + 0.10 * (self.tilt.v * [1.0, -1.0][i]).clamp(-3.0, 3.0);
            p.wing[i].swing = -0.35 + 0.6 * brakes;
            p.foot[i].at.x = 0.05 * [1.0, -1.0][i];
        }
        mien::KEEN.put(p);
        if !whirl {
            // Nothing stirs. That is how it is done.
            p.head.x += 0.13 * cool;
            for (i, w) in p.wing.iter_mut().enumerate() {
                (w.raise, w.swing, w.twist) = (lerp(w.raise, [0.55, 0.42][i], cool), lerp(w.swing, 1.25, cool), -0.35 * cool);
            }
            mien::SMUG.on(p, cool);
            if at(COOL + 0.06) {
                c.fx.pop(Bit::Star, vec2(0.62 * s, 1.42), c.rng);
                plays(c, Sound::Tick, 2.3, 0.5);
            }
            self.buried(c, a);
        } else {
            self.spins(c, a);
        }
        let up = if whirl { SEES } else { UP };
        if at(up + 0.14) {
            plays(c, Sound::Pop, 1.2, 0.5);
            c.soft.kick(Node::Head, vec3(0.0, 1.2, -0.6));
        }
        swings(&mut self.lift, if t > up + 0.12 { 1.0 } else { 0.0 }, 4.5, 0.38, dt);
        if at(up + 0.30) {
            says(c, a, if whirl { &WHIRL } else { &SAYS }, 2);
        }
        astraddle(c.pose);
        t > if whirl { OVER - 0.35 } else { OVER }
    }

    /// The snow that it has left behind gets there, too.
    #[optimize(size)]
    fn buried(&mut self, c: &mut Ctx, a: &Air) {
        let (t, was, s) = (a.t, a.t - c.dt, self.last);
        let at = |x: f32| t >= x && was < x;
        if at(WHUMP - 0.17) {
            plays(c, Sound::Whoosh, 0.7, 0.7);
            for i in 0..26 {
                let to = vec2(self.x + dice(c, -0.5, 0.5), dice(c, 0.15, 1.7));
                let from = vec2(self.x - s * dice(c, 1.5, 1.8), dice(c, 0.1, 1.5));
                let len = 0.13 + 0.05 * i as f32 / 26.0;
                self.lump(from, (to - from) / len + Vec2::Y * 6.2 * len, dice(c, 0.12, 0.27), len + 0.04);
            }
        }
        if at(WHUMP) {
            self.tilt.v -= 2.2 * s;
            self.low.v -= 4.5;
            plays(c, Sound::Bed, 1.15, 0.9);
            plays(c, Sound::Muffled, 1.1, 0.35);
            c.soft.shake(vec3(1.8 * s, -1.5, 0.0));
            for k in 0..14 {
                let x = self.x + 0.95 * (k as f32 / 6.5 - 1.0);
                self.lump(vec2(x, 0.06), Vec2::ZERO, dice(c, 0.10, 0.20), 1.5 + 0.1 * c.rng.unit());
            }
        }
        let n = (t - SHAKES) / SHAKE;
        if (0..3).any(|k| at(SHAKES + k as f32 * SHAKE)) {
            if n < 1.0 {
                plays(c, Sound::Shake, 1.0, 0.8);
            }
            plays(c, Sound::DuangHead, 1.0 + 0.12 * n, 0.5);
            for side in [1.0, -1.0] {
                for y in [1.5, 1.0, 0.5] {
                    self.throws(c, 3, vec2(self.x + 0.62 * side, y), vec2(2.7 * side, 1.9), 1.2, [0.05, 0.19]);
                }
            }
        }
        // A snowman with goggles. It takes a moment.
        let (snowed, shakes) = (smooth(WHUMP, WHUMP + 0.06, t) * smooth(SHAKES + 0.05, SHAKES, t), hold(t - SHAKES, 3.0 * SHAKE, 0.05, 0.10));
        let p = &mut *c.pose;
        let gone = smooth(WHUMP, WHUMP + 0.10, t);
        p.yaw *= 1.0 - gone;
        p.head = p.head.lerp(vec3(-0.06, 0.0, 0.0), gone);
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing, w.twist) = (lerp(w.raise, 0.05, gone), lerp(w.swing, 0.0, gone), w.twist * (1.0 - gone)));
        p.squash -= 0.05 * snowed;
        // (Who was that? It looks there, without moving.)
        p.head.y -= 0.34 * s * hold(t - WHUMP - 0.16, SHAKES - WHUMP - 0.16, 0.10, 0.10);
        mien::CALM.on(p, gone);
        p.beak = lerp(p.beak, 0.35, hold(t - WHUMP - 0.18, 0.22, 0.05, 0.08));
        let w = shakes * (0.7 + 0.18 * n.clamp(0.0, 2.0));
        p.yaw += 0.42 * w * osc(t - SHAKES, 1.0 / SHAKE);
        p.head.y += 0.55 * w * osc(t - SHAKES - 0.03, 1.0 / SHAKE);
        p.head.z += 0.16 * w * osc(t - SHAKES - 0.05, 1.0 / SHAKE);
        p.squash += 0.05 * w;
        p.wing.iter_mut().for_each(|w2| w2.raise += 0.75 * w);
        mien::TICKLED.on(p, shakes);
        // It pushes up its goggles. Was there something?
        let proud = smooth(UP + 0.10, UP + 0.24, t);
        mien::SMUG.looking(0.8 * s, 0.1).on(p, proud);
        p.head += vec3(0.10, 0.26 * s, -0.06 * s) * (proud * smooth(OVER, OVER - 0.3, t));
        p.wing[(s > 0.0) as usize].raise += 0.35 * proud * smooth(OVER, OVER - 0.3, t);
        p.tail.x = 0.35 * osc(t, 3.0) * proud;
    }

    /// Or it has braked so hard that it goes round and round.
    #[optimize(size)]
    fn spins(&mut self, c: &mut Ctx, a: &Air) {
        let (t, was, s) = (a.t, a.t - c.dt, self.last);
        let u = part(BITE, ROUND, t);
        let round = (3.0 * TAU + 1.18) * (1.0 - (1.0 - u).powf(2.1));
        let fast = smooth(1.0, 0.75, u) * smooth(0.0, 0.1, u);
        let p = &mut *c.pose;
        p.yaw = s * (1.18 - round);
        p.head.y *= 1.0 - fast;
        p.squash += 0.10 * fast * smooth(0.25, 0.5, u);
        p.roll = lerp(p.roll, 0.07 * osc(t, 3.0), smooth(0.2, 0.4, u));
        for w in &mut p.wing {
            (w.raise, w.swing) = (lerp(w.raise, lerp(1.5, 0.45, smooth(0.2, 0.55, u)), fast), lerp(w.swing, 0.6, fast));
        }
        mien::LAUGH.on(p, fast);
        // Its boards throw snow off all the way round.
        let out = p.yaw.cos();
        for k in 1..4 {
            let x = BITE + (ROUND - BITE) * (1.0 - (1.0 - k as f32 / 3.1f32).powf(1.0 / 2.1));
            if t >= x && was < x {
                plays(c, Sound::Whoosh, 1.5 - 0.2 * k as f32, 0.5);
            }
        }
        let n = self.now(95.0 * fast, c.dt);
        self.throws(c, n, vec2(self.x + 0.55 * out, 0.10), vec2(3.0 * out, 2.3), 1.0, [0.03, 0.12]);
        if t >= ROUND && was < ROUND {
            self.low.v -= 3.0;
            c.soft.shake(vec3(-2.0 * s, -0.8, 0.0));
            plays(c, Sound::DuangBelly, 1.1, 0.7);
        }
        // It stands. The rest of the world does not.
        let p = &mut *c.pose;
        let (still, sways) = (smooth(ROUND, ROUND + 0.1, t), smooth(ROUND, ROUND + 0.15, t) * smooth(OVER - 0.4, OVER - 0.9, t));
        p.roll += 0.13 * sways * osc(t - ROUND, 1.15);
        p.head += vec3(0.05 * osc(t - ROUND, 2.3), 0.0, 0.20 * osc(t - ROUND - 0.1, 1.15)) * sways;
        p.head.y = lerp(p.head.y, 0.0, still);
        mien::dizzy(t).on(p, still);
        mien::SMUG.looking(0.7 * s, 0.0).on(p, smooth(OVER - 0.85, OVER - 0.65, t));
    }
}

impl Way for Ski {
    fn room(&self) -> Room {
        // (Most of it where its snow goes.)
        let [left, right] = if self.last > 0.0 { [1.95, 3.2] } else if self.last < 0.0 { [3.2, 1.95] } else { [2.0; 2] };
        Room { left, right, up: 3.15, down: if self.turn == Turn::Skis { 1.0 } else { 0.5 } }
    }

    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx, a: &mut Air) {
        self.plans(a);
        // (Somewhere between two of its turns.)
        let way = c.rng.chance(0.5) as u8 as f32;
        if self.end > 3.0 * PI {
            (self.jumps, self.slips) = (PI * (1.0 + way) + 0.65, if a.low { 0.0 } else { PI * (2.0 - way) + 0.75 });
        } else {
            self.jumps = PI + 0.65;
        }
        self.flips = c.bags.draw("descend.ski.trick", 2, c.rng) == 1;
        self.whirls = !a.low && c.bags.open("descend.ski.end", 1, 6, c.rng) == 0;
        self.wears = c.memory.wear as usize;
        self.lift.x = 1.0;
        self.low.x = 1.0;
        self.blown[1].x = -0.3;
        (self.went, self.h) = (Vec2::NEG_Y, a.h);
    }

    #[optimize(size)]
    fn steer(&mut self, c: &mut Ctx, a: &mut Air) {
        let (dt, was) = (c.dt, self.t);
        self.t += dt;
        let at = |x: f32| self.t >= x && was < x;
        if self.turn == Turn::Gear {
            // Clack, clack. Snap.
            for (x, pitch) in [(0.05, 1.0), (0.17, 1.15)] {
                if at(x) {
                    plays(c, Sound::Board, pitch, 0.8);
                    c.soft.bounce(1.3);
                }
            }
            if at(SNAP) {
                plays(c, Sound::Switch, 1.0, 0.9);
                c.soft.kick(Node::Head, vec3(0.0, -1.2, -0.5));
                says(c, a, &SAYS, 0);
            }
            glide(&mut a.v.y, -0.30, 0.10, dt);
            a.v.x *= (-5.0 * dt).exp();
            if self.t >= GEAR {
                self.turn = Turn::Skis;
                a.blend(0.15);
                plays(c, Sound::Whoosh, 1.0, 0.6);
            }
            return;
        }
        let phi = self.phi;
        let crosses = |x: f32, now: f32| phi < x && now >= x;
        let flies = self.air();
        let rate = self.end / self.secs * lerp(0.35, 1.0, smooth(GEAR, GEAR + 0.35, self.t)) * (1.0 - 0.25 * flies);
        self.phi = (phi + rate * dt).min(self.end);
        // (How high it is over its way down: that it has to come down again.)
        let (mut hop, mut up) = (0.0, 0.0);
        if let Some((t, _)) = &mut self.hop {
            hop = hopped(*t);
            *t += dt;
            up = (hopped(*t) - hop) / dt.max(1e-4);
            let t = *t;
            if t > RAMP + FLIES {
                self.hop = None;
                // Duang.
                c.soft.bounce(-3.4);
                c.soft.shake(vec3(0.0, -2.0, 0.0));
                plays(c, Sound::Brake, 1.5, 0.35);
                duang(c, 0.8, 0.8);
                for side in [-1.0, 1.0] {
                    self.throws(c, 9, vec2(self.x + 0.3 * side, self.h), vec2(2.4 * side, 1.9) + a.v * 0.3, 1.0, [0.04, 0.13]);
                }
            }
        }
        let head = WIDE * (0.5 * (phi + self.phi)).sin();
        let speed = (a.h - hop).max(0.06) / left(phi, self.end, false).max(0.02) * (self.phi - phi) / dt.max(1e-4);
        // It gets faster towards the end.
        let speed = speed.min(9.0);
        let wide = self.wide * (1.0 + 0.30 * smooth(self.end - 1.5, self.end - 0.3, self.phi));
        self.dart *= (-3.2 * dt).exp();
        a.v = vec2(self.first * speed * head.sin() * wide + self.dart, up - speed * head.cos() * (1.0 - 0.6 * flies));
        if self.phi >= self.end {
            a.v.y = -2.5;
        }
        if crosses(self.jumps, self.phi) && self.hop.is_none() {
            self.hop = Some((0.0, if self.flips { Trick::Spins } else { Trick::Grabs }));
            plays(c, Sound::Whoosh, 0.9, 0.7);
        }
        if self.slips > 0.0 && crosses(self.slips, self.phi) {
            plays(c, Sound::Surprise, 1.1, 0.6);
        }
        if self.slips > 0.0 && crosses(self.slips + 1.55, self.phi) {
            plays(c, Sound::Brake, 1.4, 0.35);
            c.soft.bounce(2.0);
            says(c, a, &SAYS, 1);
        }
        // Each turn is heard.
        for k in 1..8 {
            if crosses(PI * k as f32 - 0.75, self.phi) {
                plays(c, Sound::Brake, 1.25 + 0.1 * (k % 2) as f32, 0.45);
            }
        }
    }

    #[optimize(size)]
    fn pose(&mut self, c: &mut Ctx, a: &mut Air) {
        self.stirs(c, a);
        if self.turn == Turn::Skis {
            return self.rides(c, a);
        }
        let (t, p) = (self.t, &mut *c.pose);
        (p.life, p.curious) = (0.2, 0.0);
        for i in 0..2 {
            let side = side(i);
            // One foot after the other stamps into its board.
            let on = 0.05 + 0.12 * i as f32;
            p.foot[i].at = vec3(0.03 * side, 0.09 * bump(part(on - 0.10, on + 0.06, t)), 0.0);
            p.wing[i].raise = 0.55 + 0.3 * smooth(0.36, GEAR, t);
        }
        p.head.x = 0.10 - 0.22 * bump(part(SNAP - 0.04, SNAP + 0.14, t));
        p.squash = 1.0 - 0.14 * smooth(0.36, GEAR, t);
        mien::KEEN.looking(0.0, 0.4).put(p);
        swings(&mut self.lift, if t < SNAP { 1.0 } else { 0.0 }, 6.5, 0.40, c.dt);
    }

    #[optimize(size)]
    fn poked(&mut self, c: &mut Ctx, a: &mut Air, _on: Option<Region>) {
        c.soft.bounce(1.5);
        if self.turn != Turn::Skis || self.hop.is_some() {
            return;
        }
        // Away from that finger, and up. It does not fall: it does not do that.
        let from = c.hand.pointer.map_or(0.0, |q| c.spot.x - q.x);
        let way = if from.abs() < 0.10 * c.unit { c.rng.sign() } else { from.signum() };
        (self.dart, self.hop, self.slips) = (4.2 * way, Some((0.0, Trick::Jolted)), if self.slip() > 0.0 { 0.0 } else { self.slips });
        a.blend(0.08);
        plays(c, Sound::Surprise, 1.2, 0.6);
        plays(c, Sound::Whoosh, 1.3, 0.6);
        says(c, a, &SAYS, 1);
    }

    #[optimize(size)]
    fn landed(&mut self, c: &mut Ctx, a: &mut Air) {
        if self.turn == Turn::Stops {
            a.v.y = 0.0;
            return;
        }
        if self.turn == Turn::Gear {
            // (It was not that high.)
            thud(c, 0.5);
        }
        (self.turn, self.hop) = (Turn::Stops, None);
        a.v = vec2(self.last * (a.v.x * self.last).clamp(4.4, 5.6), 0.0);
        self.low = Wob { x: c.pose.squash, v: 0.0 };
        self.tilt = Wob { x: c.pose.roll, v: 0.0 };
    }

    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, a: &mut Air) -> bool {
        self.stirs(c, a);
        self.stops(c, a)
    }

    #[optimize(size)]
    fn reach(&self, a: &Air) -> [Reach; 2] {
        let mut all = [Reach::default(); 2];
        let p = a.seen();
        let t = if self.turn == Turn::Stops { a.t } else { self.t };
        let (up, i) = if self.whirls { (SEES, 0) } else { (UP, (self.last < 0.0) as usize) };
        // One wing at its goggles: down with them; up with them.
        let grip = if self.turn == Turn::Stops { hold(t - up, 0.34, 0.09, 0.10) } else { hold(t - SNAP + 0.14, 0.26, 0.08, 0.10) };
        let side = [1.0, -1.0][i];
        if self.turn != Turn::Skis && grip > 0.0 {
            let to = Rig::place(p, things::lifted(self.lift.x, 0.0).transform_point3(vec3(0.70 * side, 1.27, 0.30)));
            all[i] = Reach { to, along: vec3(-0.25 * side, 1.0, 0.15), out: vec3(side, 0.0, 0.5), round: 0.10, grip };
        }
        // Folded before its chest: one lies on the other.
        let folds = smooth(HALT + 0.10, COOL, a.t) * smooth(WHUMP + 0.04, WHUMP - 0.02, a.t);
        if self.turn == Turn::Stops && !self.whirls && folds > 0.0 {
            all = [(1.0, 0.66, 0.60), (-1.0, 0.56, 0.58)].map(|(side, y, z)| {
                let to = vec3(0.12 * side, y, z + 0.06);
                Reach { to: Rig::place(p, to), along: way(p, to, vec3(-0.28 * side, 0.0, 0.06)), out: way(p, to, Vec3::Z), round: 0.12, grip: folds }
            });
        }
        if let (Turn::Skis, Some((_, Trick::Grabs))) = (self.turn, self.hop) {
            // And one at the tip of its board.
            let i = (p.yaw > 0.0) as usize;
            let side = [1.0, -1.0][i];
            all[i] = Reach { to: self.tips.get()[i], along: vec3(0.1 * side, -0.6, 0.8), out: vec3(side, 0.3, 0.3), round: 0.15, grip: smooth(0.3, 0.9, self.air()) };
        }
        all
    }

    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam, a: &Air) {
        let (here, geared) = (a.here(), self.turn == Turn::Gear);
        if here <= 0.0 {
            return;
        }
        let worn = &cam.worn();
        let pops = |x: f32| if geared { back_out(part(x - 0.07, x + 0.05, self.t)) } else { 1.0 } * here;
        self.tips.set([0, 1].map(|i| things::board(rig, worn, i, pops(0.05 + 0.12 * i as f32).max(0.01))));
        things::goggles(rig, worn, self.lift.x, 0.10 * self.last * self.lift.x.clamp(0.0, 1.0), pops(0.06).max(0.01));
        // (With a scarf of its own it takes that; over a bow tie it takes none.)
        let scarf = pops(0.10).max(0.01);
        if self.wears != dress::BOW + 1 {
            let from = Rig::place(a.seen(), vec3(0.0, 0.82, -0.50));
            things::tail(rig, worn, from, vec2(self.blown[0].x, self.blown[1].x), self.t + a.t, scarf);
            if self.wears != dress::SCARF + 1 {
                dress::draw(rig, worn, dress::SCARF, &dress::Sits { on: scarf, by: Vec3::ZERO, spin: 0.0, swing: vec2(0.5 * self.blown[0].x, 0.3) });
            }
        }
        let (t, s) = (a.t, self.last);
        if self.turn == Turn::Stops && !self.whirls && t > WHUMP - 0.05 && t < SHAKES + 3.0 * SHAKE + 0.1 {
            let shed = (0..3).map(|k| 0.36 * smooth(0.0, 0.08, t - SHAKES - 0.03 - SHAKE * k as f32)).sum::<f32>();
            things::coat(rig, cam, &|q| {
                let comes = smooth(0.0, 0.5, 2.6 * part(WHUMP - 0.05, WHUMP + 0.07, t) - 0.9 - 0.9 * s * q.x);
                let own = 0.5 + 0.5 * (q.x * 4.1 + 1.7).sin() * (q.y * 4.9 + 0.6).cos();
                comes * smooth(shed - 0.12, shed + 0.02, own + 0.02) * here
            });
        }
    }

    /// The snow under its boards: what it has just run over melts away behind it, and there is always a little before it.
    #[optimize(size)]
    fn behind(&self, c: &mut Canvas, cam: &Cam, a: &Air) {
        let here = a.here() * if self.turn == Turn::Gear { smooth(0.18, GEAR, self.t) } else { 1.0 };
        let mut all = Vec::new();
        // (Wide where it comes towards us, and no wider than its boards are long where it goes across.)
        let mut lay = |m: &Mark, far: f32, size: f32| {
            let side = vec2(-m.way.y, m.way.x.abs() * 0.35) * (0.25 * size);
            for k in [-1.0, -0.35, 0.35, 1.0] {
                let own = (m.lump * 97.0 + far * 31.0 + k * 5.0).sin();
                let at = m.at + m.way * (far * (1.0 - 0.28 * k * k) + 0.05 * own) + side * k - Vec2::Y * 0.11;
                all.push(self.seen(cam, a, at, 0.0).extend((0.135 + 0.045 * own) * size * here * cam.unit));
            }
        };
        for m in self.marks.iter().filter(|m| m.on) {
            lay(m, 0.0, smooth(0.75, 0.15, m.t) * smooth(-0.02, 0.10, m.t) * m.lump);
        }
        // (What lies before it goes along: laid anew with every mark it would hop.)
        let m = Mark { at: vec2(self.x, a.h), way: self.went, t: 0.0, on: true, lump: 1.0 };
        let still = smooth(0.8, 0.2, self.air()) * if self.turn == Turn::Stops { smooth(HALT + 0.5, HALT, a.t) } else { 1.0 };
        (0..6).for_each(|k| lay(&m, 0.11 * k as f32, still * (1.0 - 0.02 * (k * k) as f32)));
        all.iter_mut().for_each(|q| *q = fits(c, cam.unit, *q));
        all.retain(|q| q.z > 0.035 * cam.unit);
        things::lumps(c, cam.unit, &all);
    }

    #[optimize(size)]
    fn air(&self, c: &mut Canvas, cam: &Cam, a: &Air) {
        let (here, unit) = (a.here(), cam.unit);
        let mut all = Vec::new();
        for f in &self.flakes {
            let (at, u) = (self.seen(cam, a, f.at, 0.9), f.t / f.len);
            if f.dust {
                let q = fits(c, unit, at.extend((f.r + 0.10) * (1.0 + 2.2 * u) * here * unit));
                things::dust(c, at, q.z, 0.45 * (1.0 - u) * smooth(0.02, 0.20, f.t));
            } else {
                all.push(fits(c, unit, at.extend(f.r * here * unit * (1.0 - u * u * u) * smooth(-0.03, 0.04, f.t))));
            }
        }
        all.retain(|q| q.z > 0.01 * unit);
        things::lumps(c, unit, &all);
        // And what sticks to the glass: a lump with some more around it, and where it has slid down it is wet.
        for g in self.glass.iter().filter(|g| g.2 > 0.0) {
            let at = self.seen(cam, a, g.0, 0.9);
            let hits = 1.0 + 0.5 * bump(part(0.0, 0.16, g.2));
            let r = fits(c, unit, at.extend(2.0 * g.1 * here * unit * hits * smooth(2.3, 1.2, g.2))).z / 2.0;
            // (No two of them burst the same way.)
            let turn = Vec2::from_angle(g.1 * 90.0) * (r * hits);
            let all: Vec<Vec3> = BURST.iter().map(|&(x, y, size)| (at + turn.rotate(vec2(x, y))).extend(r * size)).collect();
            things::dust(c, at - Vec2::Y * r * 0.9, r * 1.5, 0.35);
            things::lumps(c, unit, &all);
        }
    }
}
