//! They have pinched it again and again, and now they stop. It has had enough, and walks away with its head held high, three steps.
//! And there it puts itself into reverse: step by step it backs up until its bottom is at their hand, shuts its eyes and waits. If they do
//! pinch it there, that is wonderful for one moment; and then it only happened to come by.
use super::{tells, CAUGHT};
use crate::acts::keys::osc;
use crate::acts::walk::{Gait, Legs, CALM};
use crate::acts::{Act, Ctx, Flow};
use crate::lines::{lines, Say};
use crate::mien;
use crate::pet::Means;
use crate::pose::Pose;
use crate::rig::Rig;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, lerp, part, smooth};
use glam::{Quat, Vec2, Vec3};

pub const NAME: &str = "backs";
/// So often pinched within so many seconds, it may do that.
pub const OFTEN: usize = 6;
pub const LATELY: f64 = 120.0;
/// They have only just stopped (seconds since the last pinch: its answer to that is over by then), and their hand is still so near:
/// beside it, and above its feet (duck units).
pub const JUST: f64 = 7.0;
pub const NEAR: [f32; 2] = [1.5, 2.3];

/// Its nose in the air.
const PROUD: Gait = Gait { hz: 3.0, step: 0.30, head: 0.26, lean: -0.02, wing: 0.12, ..CALM };
/// So far it goes: three steps (duck units).
pub const GOES: f32 = 0.92;
/// Turned so far, its back is to them and its face to nobody.
const YAW: f32 = 2.2;
/// How long it takes to turn round, on the spot, in one hop.
const HOP: f32 = 0.26;
/// One step back: how long it takes, and for how much of that it moves at all; how far it gets. A lorry that backs up takes its time: it
/// is never less than so many of them, and where the hand is near they are shorter.
const STEP: f32 = 0.44;
const MOVES: f32 = 0.52;
const BACK: f32 = 0.27;
const LEAST: f32 = 3.0;
/// How far its bottom is behind it, as it is seen then.
const BOTTOM: f32 = 0.62;
/// So long it waits there. And if they have pinched it: for so long that is wonderful, and when that is over, too.
const WAITS: f32 = 4.0;
const BLISS: f32 = 0.42;
const STERN: f32 = 1.35;
/// It does not go over from one thing to the next in no time.
const GLIDES: f32 = 0.15;
/// The pointer has gone so far (duck units): it does not go after it.
const GONE: f32 = 0.45;
/// It never backs up further than this.
const MOST: f32 = 2.2;

#[derive(Clone, Copy, PartialEq)]
enum Leg { Goes, Turns, Backs, Waits, Caught, Over }

pub struct Backs {
    /// Where the hand is: 1 to the right of it, -1 to the left; and its place on the desktop.
    side: f32,
    hand: Option<Vec2>,
    /// Where it is to go first.
    to: Option<Vec2>,
    legs: Legs,
    leg: Leg,
    /// Seconds in this one.
    t: f32,
    /// How many steps back there are, how long each is, and how far it has got.
    steps: u32,
    long: f32,
    gone: f32,
    /// Nobody is there any more: it has not been waiting for anybody.
    alone: bool,
    /// They have pinched it there.
    caught: bool,
    /// What it looked like when this one began.
    from: Pose,
}

impl Backs {
    /// `side`: where the hand is, 1 to the right of it; `hand`: its place on the desktop. (In the studio nobody holds a pointer: then there
    /// is one beside it.)
    pub fn new(side: f32, hand: Option<Vec2>) -> Self {
        Backs { side, hand, to: None, legs: Legs::new(), leg: Leg::Goes, t: 0.0, steps: 0, long: 0.0, gone: 0.0, alone: false, caught: false, from: Pose::default() }
    }
    /// They have pinched it while it had its back turned to them, and let go now.
    pub fn caught(side: f32) -> Self {
        Backs { leg: Leg::Caught, caught: true, ..Backs::new(side, None) }
    }
    /// Is its back turned to them, as it stands there?
    pub fn turned(yaw: f32) -> bool {
        yaw.abs() > 0.8 * YAW
    }
    fn turn(&mut self, leg: Leg) {
        (self.leg, self.t) = (leg, 0.0);
    }
    /// Step by step now one foot goes, now the other: half a step ahead of the body, and in the last two they come to rest under it.
    /// Where the one that goes in step `n` is put down, from where it began.
    fn lands(&self, n: u32) -> f32 {
        self.long * if n + 1 >= self.steps { self.steps as f32 } else { n as f32 + 1.5 }
    }
    /// Where this foot stands when step `n` begins.
    fn stood(&self, i: usize, n: u32) -> f32 {
        (0..n.min(self.steps + 1)).rev().find(|m| *m as usize % 2 == i).map_or(0.0, |m| self.lands(m))
    }
    /// How it stands with its back to them, and how it looks over its shoulder: not at them, of course.
    fn stands(&self, p: &mut Pose) {
        let s = self.side;
        p.yaw = -s * YAW;
        p.head = Vec3::new(0.20, s * 1.34, s * 0.08);
        p.lean.x = -0.10;
        p.curious = 0.0;
        p.tail.y = 0.55;
        mien::SMUG.looking(-s * 0.7, 0.35).put(p);
    }
}

impl Act for Backs {
    fn name(&self) -> &'static str {
        if self.caught { CAUGHT } else { NAME }
    }
    fn pace(&self) -> f32 {
        if self.leg == Leg::Waits && self.t > 0.5 { 30.0 } else { 60.0 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let leg = self.leg;
        let flow = self.goes_on(c);
        if self.leg != leg {
            self.from = *c.pose;
        }
        flow
    }
}

impl Backs {
    fn goes_on(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        if self.to.is_none() {
            self.to = Some(c.spot - Vec2::X * (self.side * GOES * c.unit));
        }
        let hand = *self.hand.get_or_insert(c.hand.pointer.unwrap_or(c.spot + Vec2::new(self.side * 0.5, -0.5) * c.unit));
        // Gone, or they have something better to do. (On glass there is no hand that could go.)
        let there = c.means == Means::Touch || c.hand.pointer.is_none_or(|p| p.distance(hand) < GONE * c.unit);
        let left = !there || c.world.typing;
        let (s, t) = (self.side, self.t);
        match self.leg {
            Leg::Goes => {
                let to = self.to.filter(|_| t < 1.6);
                let way = self.legs.go(c, to, PROUD);
                let p = &mut *c.pose;
                mien::HUFFY.looking(-s * 0.7, 0.5).on(p, smooth(0.0, 0.12, t));
                p.head.x += 0.10;
                if way.there > 0.0 && way.left < 0.05 || t > 1.9 {
                    // How far it is back from here, to where its bottom is at the hand.
                    let far = ((hand.x - c.spot.x) / c.unit * s - BOTTOM).clamp(BACK, MOST);
                    self.steps = (far / BACK).round().max(LEAST) as u32;
                    self.long = far / self.steps as f32;
                    self.turn(Leg::Turns);
                }
            }
            Leg::Turns => {
                let k = smooth(0.0, HOP, t);
                let p = &mut *c.pose;
                self.stands(p);
                p.yaw = -s * lerp(0.98, YAW, k);
                p.head *= k;
                p.at.y = 0.11 * bump(part(0.0, HOP, t));
                *p = self.from.mix(p, smooth(0.0, 0.10, t));
                if t >= HOP {
                    c.soft.bounce(-0.8);
                    self.turn(if left { Leg::Over } else { Leg::Backs });
                    if self.leg == Leg::Backs && c.settings.talk {
                        tells(c, Say::Backs);
                    }
                }
            }
            Leg::Backs => {
                let n = (t / STEP) as u32;
                let x = t / STEP - n as f32;
                let far = (n.min(self.steps) as f32 + if n < self.steps { smooth(0.0, MOVES, x) } else { 0.0 }) * self.long;
                c.walk.x += s * (far - self.gone);
                self.gone = far;
                let p = &mut *c.pose;
                self.stands(p);
                // The feet stand on the desktop, and it moves over them: so far each of them is from its place under the body.
                let goes = smooth(0.0, MOVES * 1.1, x);
                for i in 0..2 {
                    let swings = n as usize % 2 == i && n <= self.steps;
                    let from = self.stood(i, n);
                    let at = if swings { lerp(from, self.lands(n), goes) } else { from };
                    let off = Quat::from_rotation_y(-p.yaw) * Vec3::X * (s * (at - far));
                    p.foot[i].at = Rig::just(off + Vec3::Y * if swings { 0.055 * bump(goes) } else { 0.0 });
                }
                let push = if n < self.steps { bump(part(0.0, MOVES, x)) } else { 0.0 };
                let to = if n % 2 == 0 { 1.0 } else { -1.0 };
                p.lean.z += 0.07 * to * push;
                p.hips.y += 0.02 * push;
                p.squash -= 0.03 * bump(part(MOVES * 0.8, 1.0, x));
                // Its tail blinks: now on this side, now on the other.
                p.tail.x = 1.15 * to * lerp(if n == 0 { 0.0 } else { -1.0 }, 1.0, smooth(0.0, 0.12, x));
                p.tail.y = lerp(p.tail.y, 0.75, smooth(0.0, 0.10, t));
                // Now and then its eyes go where it goes.
                if n % 2 == 1 {
                    p.face.look = [s * 0.95, 0.0];
                }
                if (0..self.steps).any(|k| t - c.dt < (k as f32 + MOVES) * STEP && t >= (k as f32 + MOVES) * STEP) {
                    c.soft.kick(Node::Butt, Vec3::new(0.0, -1.0, -1.0));
                }
                if left {
                    self.alone = true;
                    self.turn(Leg::Over);
                } else if n > self.steps {
                    c.soft.kick(Node::Butt, Vec3::new(0.0, 0.5, 3.0));
                    self.turn(Leg::Waits);
                }
            }
            Leg::Waits => {
                let p = &mut *c.pose;
                self.stands(p);
                // Here. Well?
                let on = smooth(0.0, 0.25, t);
                p.lean.x -= 0.14 * on;
                p.tail = Vec2::new(0.35 * osc(t, 1.4) * on, lerp(0.75, 0.95, on));
                p.squash -= 0.02 * bump(part(0.0, 0.3, t));
                mien::BLISS.strong(0.9).on(p, smooth(0.10, 0.2, t));
                p.beak = 0.0;
                // It takes a while. One eye opens.
                let peeks = smooth(2.3, 2.38, t) * smooth(3.2, 3.12, t);
                if peeks > 0.0 {
                    let i = (s < 0.0) as usize;
                    p.face.eye[i] = p.face.eye[i].mix(mien::SMUG.face.eye[i], peeks);
                    p.face.look = [s * 0.95, 0.1];
                }
                *p = self.from.mix(p, smooth(0.0, GLIDES, t));
                if left || t > WAITS {
                    self.alone = left;
                    self.turn(Leg::Over);
                }
            }
            Leg::Caught => {
                let on = smooth(0.0, 0.06, t) * smooth(BLISS, BLISS - 0.06, t);
                let p = &mut *c.pose;
                self.stands(p);
                mien::HUFFY.looking(-s * 0.7, 0.4).on(p, smooth(BLISS, BLISS + 0.06, t));
                mien::BLISS.on(p, on);
                // Up with its tail, and all of it quivers; then it stands there as straight as a post.
                p.tail = Vec2::new(0.30 * osc(t, 9.0) * on, lerp(0.35, 1.10, on));
                p.lean.x -= 0.16 * on;
                p.head += Vec3::new(0.10, 0.0, s * 0.05) * on;
                p.squash += 0.05 * on - 0.03 * bump(part(BLISS, BLISS + 0.16, t));
                if t - c.dt < 0.06 && t >= 0.06 {
                    c.sound(Sound::Chuckle, 1.35, 0.45);
                }
                if t - c.dt < BLISS && t >= BLISS && c.settings.talk {
                    c.say(lines(Say::Backs)[1].0);
                }
                if t >= STERN {
                    self.turn(Leg::Over);
                }
            }
            Leg::Over => {
                // Round again to us. Whoever has gone was not the reason for anything.
                let late = if self.alone { 0.75 } else { 0.10 };
                let k = smooth(late, late + HOP, t);
                let p = &mut *c.pose;
                self.stands(p);
                if self.alone {
                    mien::SURPRISED.looking(s * 0.95, 0.1).on(p, smooth(0.05, 0.10, t));
                }
                mien::HUFFY.looking(-s * 0.6, 0.4).on(p, k);
                p.tail.y *= 1.0 - k;
                p.yaw = -s * YAW * (1.0 - k);
                p.head *= 1.0 - k;
                p.lean *= 1.0 - k;
                p.at.y = 0.11 * bump(part(late, late + HOP, t));
                *p = self.from.mix(p, smooth(0.0, GLIDES, t));
                if t > late + HOP + 0.7 {
                    return Flow::Done;
                }
            }
        }
        Flow::Stay
    }
}
