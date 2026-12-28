//! Home in one leap. Its bed and the stage of a game stand higher than the ground, and often to the side: when people want to see
//! something else, nobody waits until it has walked back.
use super::{Act, Ctx, Flow, Room};
use crate::pose::Pose;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

pub const NAME: &str = "leap";

/// It ducks for so many seconds, flies for so many, and stands for so many more.
const DUCKS: f32 = 0.10;
const FLIES: f32 = 0.27;
const LANDS: f32 = 0.09;

pub struct Leap {
    t: f32,
    /// How far it was from home when it began (pixels).
    from: Option<Vec2>,
    then: Option<Box<dyn Act>>,
}

impl Leap {
    /// `then`: what it does when it is there.
    pub fn new(then: Option<Box<dyn Act>>) -> Self {
        Leap { t: 0.0, from: None, then }
    }
}

impl Act for Leap {
    fn name(&self) -> &'static str {
        NAME
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn room(&self) -> Room {
        Room { up: 3.6, ..Room::default() }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let was = self.t;
        self.t += c.dt;
        let t = self.t;
        let from = *self.from.get_or_insert(c.spot - *c.home);
        let k = part(DUCKS, DUCKS + FLIES, t);
        // It speaks when it has landed. Until then a stage is rolled up all around it, on which it was small: the place that its
        // words would find there is a bad one at home, and they would keep it.
        c.bubble.wait(DUCKS + FLIES + LANDS - was);
        // (Its home may move meanwhile, and the duck with it: that of a page makes room for what people scroll to.)
        *c.walk = (*c.home + from * (1.0 - k) - c.spot) / c.unit;
        let ducks = smooth(0.0, 0.8 * DUCKS, t) * smooth(DUCKS + 0.05, DUCKS, t);
        let flies = smooth(DUCKS, DUCKS + 0.08, t) * smooth(DUCKS + FLIES + 0.04, DUCKS + FLIES - 0.05, t);
        let lands = smooth(DUCKS + FLIES, DUCKS + FLIES + 0.05, t);
        let side = (-from.x / c.unit).clamp(-1.0, 1.0);
        let mut p = Pose { curious: 0.0, ..Pose::default() };
        p.squash = 1.0 - 0.18 * ducks + 0.08 * flies - 0.13 * lands;
        p.head.x = -0.20 * ducks + 0.08 * flies;
        // It turns where it goes, and flaps for all that helps.
        p.yaw = 0.45 * side * flies;
        p.roll = -0.12 * side * flies;
        let flap = 0.35 * (TAU * 8.0 * (t - DUCKS)).sin() * flies;
        for w in &mut p.wing {
            (w.raise, w.swing) = (0.25 * ducks + 1.15 * flies + flap + 0.35 * lands, -0.8 * ducks);
        }
        for f in &mut p.foot {
            f.pitch = -0.5 * flies;
        }
        p.at.y = (0.35 + 0.10 * (from.length() / c.unit).min(3.0)) * 4.0 * k * (1.0 - k);
        *c.pose = p;
        let at = |s: f32| was < s && t >= s;
        if at(DUCKS) {
            c.sound(Sound::Flap, 1.1, 0.4);
        }
        if at(DUCKS + FLIES) {
            c.soft.bounce(-0.8);
            c.soft.kick(Node::Belly, Vec3::new(0.0, -1.4, 0.0));
            c.sound(Sound::Step, 0.9, 0.5);
        }
        if t < DUCKS + FLIES + LANDS {
            return Flow::Stay;
        }
        self.then.take().map_or(Flow::Done, Flow::Then)
    }
}
