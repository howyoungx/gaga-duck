//! How it would rather not: a rope is a noodle, and the prize comes first.
use super::cord::{medal, Cord, LONG};
use super::{face, tells};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, lerp, part, smooth};
use glam::{vec2, vec3};

#[derive(Clone, Copy, PartialEq)]
pub enum How {
    /// It eats the rope, up to the ring.
    Noodle,
    /// It gives itself the medal before anybody has pulled.
    Award,
}

pub struct Balk {
    how: How,
    side: f32,
    t: f32,
    cord: Cord,
    packs: f32,
}

impl Balk {
    pub fn new(how: How) -> Self {
        Balk { how, side: 0.0, t: 0.0, cord: Cord::default(), packs: 0.0 }
    }
    fn there(&self) -> f32 {
        back_out(part(0.10, 0.34, self.t)) * smooth(2.55, 2.38, self.t)
    }
}

impl Act for Balk {
    fn name(&self) -> &'static str {
        "tug.balk"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
        }
        let (was, s) = (self.t, self.side);
        self.t += c.dt;
        let t = self.t;
        let now = |at: f32| t >= at && was < at;
        let p = &mut *c.pose;
        p.curious = 0.0;
        match self.how {
            How::Noodle => {
                let sucks = part(0.50, 1.35, t);
                let out = smooth(2.10, 2.25, t);
                self.cord.size = smooth(0.0, 0.2, t);
                self.cord.long = lerp(LONG, 0.24, sucks * (1.0 - out));
                p.yaw += 0.25 * s;
                face(p, &mien::CRAVING, 0.0, -0.5, 1.0);
                let eats = smooth(0.45, 0.6, t);
                face(p, &mien::SQUINT, 0.0, -0.6, eats);
                p.face.purse = lerp(p.face.purse, 1.0, eats);
                p.beak = 0.08;
                p.cheek = [0.9 * smooth(0.6, 1.3, t) * (1.0 - out) + 0.10 * osc(t, 7.0) * eats; 2].map(|v| v.max(0.0));
                p.head.x += 0.10 * eats * (1.0 - out);
                // The ring does not go in.
                let stuck = smooth(1.35, 1.42, t);
                face(p, &mien::SPEECHLESS, 0.0, -0.3, stuck);
                p.squash += 0.05 * eats * (1.0 - stuck) - 0.08 * bump(part(1.35, 1.6, t)) - 0.08 * bump(part(2.05, 2.35, t));
                if now(1.36) {
                    c.sound(Sound::Bonk, 1.4, 0.6);
                    c.soft.kick(Node::Head, vec3(0.0, 1.2, 0.0));
                    c.fx.pop(Bit::Star, vec2(0.25 * s, 1.35), c.rng);
                }
                if now(1.50) {
                    tells(c, "noodle");
                }
                c.score(was, t, &[(0.52, Sound::Slide, 1.7, 0.5), (0.95, Sound::Slide, 2.0, 0.5), (2.12, Sound::Pop, 0.8, 0.6)]);
                let beak = c.skin.rig.hook(Hook::Beak).transform_point3(vec3(0.0, 0.0, -0.05));
                self.cord.step(c.dt, beak, None);
            }
            How::Award => {
                let on = smooth(0.15, 0.35, t);
                face(p, &mien::SMUG, 0.3 * s, 0.1, 1.0);
                p.head.x += 0.13 * on;
                p.lean.x += 0.10 * on;
                p.squash += 0.05 * on;
                // It thanks itself, wing on its chest, and bows to all sides.
                wings(p, 0.55 * on, 0.4);
                for (a, y) in [(1.05, 0.45 * s), (1.65, -0.45 * s)] {
                    let bow = bump(part(a, a + 0.55, t));
                    p.yaw += y * bow;
                    p.lean.x -= 0.30 * bow;
                    p.head.x -= 0.15 * bow;
                }
                if now(0.30) {
                    c.sound(Sound::Ding, 1.0, 0.5);
                    c.fx.paper(&[0xE4574A, 0xFFD04A, 0x6FB7E9], vec2(0.5 * s, 1.4), s, c.rng);
                }
                if now(0.50) {
                    tells(c, "award");
                }
            }
        }
        if t >= 2.6 { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.packs < 0.25
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = 1.0 - smooth(0.0, 0.24, self.packs);
        match self.how {
            How::Noodle => self.cord.draw(rig, cam, left),
            How::Award => {
                let k = self.there() * left;
                if k > 0.02 {
                    medal(rig, cam, k, 0.10 * osc(self.t, 1.6));
                }
            }
        }
    }
}
