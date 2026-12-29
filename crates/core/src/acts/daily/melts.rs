//! Nobody has been there for some minutes: it sinks down, little by little, until it is a pancake with a face, and very happy. As soon
//! as the pointer comes near it stands there as if it always had. Only its tuft is late. A finger comes near nothing, it is on the pancake at
//! once: then all of that is there when it lets go.
use super::{looks_away, pointer, Beat, CAUGHT};
use crate::acts::keys::{k, osc};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::lines::Say;
use crate::mien;
use crate::soft::Node;
use crate::pose::Pose;
use crate::synth::Sound;
use crate::util::{bump, lerp, part, smooth};
use glam::{Vec2, Vec3};

pub const NAME: &str = "melts";
/// How flat it gets, and how long that takes.
const FLAT: f32 = 0.52;
const SINKS: f32 = 26.0;
/// So far it reaches to either side then (duck units). Close to the edge of the screen it runs to where there is room for that.
const WIDE: f32 = 1.52;
/// How near the pointer comes before it is found out (duck units).
const NEAR: f32 = 2.4;
/// People are back, but their hand is somewhere else: after so many seconds it has a look by itself.
const LOOKS: f32 = 7.0;
/// It takes a moment to settle.
const SETTLES: f32 = 1.0;
/// How fast it stands, and how much later its tuft does.
const SPRINGS: f32 = 0.15;
const TUFT: f32 = 0.42;
/// How long it all takes from then on; and so much longer it stands to attention under a finger that has just let go of it.
const OVER: f32 = 2.3;
const STANDS: f32 = 0.18;
/// They are away for so long that it does something else (seconds).
pub const ENOUGH: f32 = 1790.0;
/// So flat (`Pose::squash`), there is something to be seen.
pub const SEEN: f32 = 0.85;
/// One in so many times it is found it has something to say about that.
const EXPLAINS: usize = 4;

pub struct Melts {
    /// How flat it is, 0 to 1.
    flat: f32,
    /// How flat it was when somebody came, and seconds since then.
    was: f32,
    up: Option<f32>,
    /// Seconds people have been back.
    back: f32,
    says: bool,
    /// Somebody has pressed it as it lay there, and lets go now. Was that on its beak?
    caught: bool,
    beak: bool,
    side: f32,
    /// So far it runs: to the right of the picture, or to the left (less than 0).
    runs: f32,
}

impl Melts {
    /// `flat`: it lies there already. `says`: it has something to say about it when it is found, whatever chance thinks of that.
    pub fn new(flat: bool, says: bool) -> Self {
        Melts { flat: if flat { 1.0 } else { 0.0 }, was: 0.0, up: None, back: 0.0, says, caught: false, beak: false, side: 1.0, runs: 0.0 }
    }
    /// They have pressed it, on this side of it, perhaps on its beak, and let go now. (Under the finger it was up already.)
    pub fn caught(side: f32, beak: bool) -> Self {
        Melts { was: 1.0, up: Some(SPRINGS * 0.5), caught: true, beak, side, ..Melts::new(true, true) }
    }
}

impl Act for Melts {
    fn name(&self) -> &'static str {
        if self.caught { CAUGHT } else { NAME }
    }
    fn room(&self) -> Room {
        let r = Room::default();
        Room { left: r.left + (-self.runs).max(0.0), right: r.right + self.runs.max(0.0), ..r }
    }
    fn pace(&self) -> f32 {
        if self.up.is_some() || self.back > LOOKS - 1.0 { 60.0 } else { 12.0 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let near = pointer(c).filter(|p| Vec2::new(p.x, p.y - 0.6).length() < NEAR);
        if !self.caught {
            self.runs = (WIDE - c.free(-1.0)).max(0.0) - (WIDE - c.free(1.0)).max(0.0);
        }
        self.back = if c.world.quiet < 3.0 && !c.world.typing { self.back + c.dt } else { 0.0 };
        if self.up.is_none() {
            if c.world.quiet > ENOUGH && self.flat >= 1.0 {
                return Flow::Done;
            }
            self.flat = (self.flat + c.dt / SINKS).min(1.0);
            // (It does not stir while they type; and for the first moment it has not settled yet.)
            let seen = c.t > SETTLES && !c.world.typing && (c.world.quiet < 1.0 && near.is_some() || self.back > LOOKS);
            if seen && self.flat < 0.25 {
                // Hardly anything to be seen yet: then there was nothing.
                return Flow::Done;
            }
            if seen {
                (self.up, self.was) = (Some(0.0), self.flat);
                self.says |= c.bags.draw("melts", EXPLAINS, c.rng) == 0;
                self.side = near.map_or(self.side, |p| if p.x < 0.0 { -1.0 } else { 1.0 });
            }
        }
        // It goes down in three soft sighs, and each stays for a while.
        let sinks = |f: f32| (0..3).map(|i| smooth(i as f32 / 3.0, i as f32 / 3.0 + 0.24, f)).sum::<f32>() / 3.0;
        let Some(u) = &mut self.up else {
            let f = sinks(self.flat);
            let p = &mut *c.pose;
            lies(p, f, c.t);
            p.at.x = self.runs * f;
            // Shortly before it looks by itself, an eye opens.
            if self.back > LOOKS - 0.8 {
                p.face.eye[0] = mien::SURPRISED.face.eye[0];
                p.face.look = [0.0, 0.5];
            }
            return Flow::Stay;
        };
        let was = *u;
        *u += c.dt;
        let u = *u;
        let at = |x: f32| was < x && u >= x;
        let more = if self.caught { STANDS } else { 0.0 };
        if std::mem::take(&mut self.beak) {
            c.sound(Sound::Ga, 1.0, 0.85);
        }
        // Up like a cork: a little too far, and then it stands there.
        let f = if self.caught { 0.0 } else { sinks(self.was) * smooth(SPRINGS, 0.0, u) };
        let p = &mut *c.pose;
        lies(p, f, c.t);
        let over = bump(part(SPRINGS * 0.6, 0.42, u)) - 0.45 * bump(part(0.42, 0.66, u));
        // (Whoever lets go of it makes it wobble as well.)
        p.squash += if self.caught { 0.06 } else { 0.16 } * over * lerp(0.4, 1.0, self.was);
        p.at = Vec2::new(self.runs * sinks(self.was) * smooth(0.36, 0.04, u), 0.10 * bump(part(SPRINGS * 0.5, 0.38, u)));
        for w in &mut p.wing {
            w.raise += 0.5 * bump(part(0.0, 0.40, u));
        }
        // Stands to attention, and is not to blame for anything.
        mien::SURPRISED.looking(self.side * 0.6, 0.2).on(p, smooth(0.0, 0.05, u) * smooth(0.9, 0.6, u - more));
        // Half a beat late: up, too.
        let limp = sinks(self.was) * k!(u - TUFT - more; 0 1, 0.10 -0.35, 0.22 0.15, 0.34 0);
        p.tuft = Vec2::new(0.5, -1.0) * limp;
        if at(SPRINGS) {
            c.soft.kick(Node::Belly, Vec3::Y * 2.0);
        }
        if at(TUFT + more) {
            c.soft.kick(Node::Tuft, Vec3::Y * 3.0);
        }
        looks_away(c, Beat { t: u - more - 0.62, len: OVER - 0.62, side: self.side, says: self.says.then_some(Say::Melts) });
        if u < OVER + more { Flow::Stay } else { Flow::Done }
    }
}

/// So flat, 0 to 1: a pancake with a face.
fn lies(p: &mut Pose, f: f32, t: f32) {
    p.squash = lerp(1.0, FLAT, f);
    // Its belly touches the ground, and its toes look out from under it.
    p.hips.y = -0.06 * f;
    // Breath goes through it like through a quilt.
    p.breath = 0.4 * f * (0.5 + 0.5 * osc(t, 0.16));
    mien::BLISS.on(p, smooth(0.05, 0.35, f));
    p.beak *= 0.6;
    p.tuft = Vec2::new(0.5, -1.0) * smooth(0.35, 0.95, f);
    p.curious = 1.0 - f;
    p.head = Vec3::new(-0.04 * f, 0.0, 0.05 * f);
    for w in &mut p.wing {
        (w.raise, w.swing) = (0.45 * f, 0.10 * f);
    }
    for (q, side) in p.foot.iter_mut().zip([1.0, -1.0]) {
        q.yaw = 0.30 * f;
        q.at.x = 0.05 * side * f;
    }
    p.tail.y = -0.2 * f;
}
