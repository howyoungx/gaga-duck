//! What a song leaves: one note of it sticks to its tuft, and whenever somebody pinches the duck out comes the next one of the tune that
//! they have made. And how it lets people wait: first of all it has to thank them for the applause.
use super::super::mark::{Mark, Near};
use super::super::{find, says};
use super::things::things;
use super::{DEED, TONES};
use crate::acts::{Act, Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{hold, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::Cell;

/// What they have made it sing last: the steps of its scale, 0 to 5.
pub struct Score(pub Vec<u8>);

pub struct Tune {
    score: Vec<u8>,
    next: usize,
    t: f32,
    /// Since when the last note sounds.
    sings: f32,
    at: Cell<Vec2>,
}
impl Default for Tune {
    fn default() -> Self {
        Tune { score: vec![1, 3, 2, 5, 4, 0], next: 0, t: 0.0, sings: 9.0, at: Cell::default() }
    }
}
impl Mark for Tune {
    fn step(&mut self, n: &mut Near) -> bool {
        if self.t == 0.0 {
            if let Some(s) = n.keeps.as_ref().and_then(|k| k.downcast_ref::<Score>()).filter(|s| !s.0.is_empty()) {
                self.score = s.0.clone();
            }
        }
        self.t += n.dt;
        self.sings += n.dt;
        if (n.taken.is_some() || n.pressed) && self.sings > 0.15 {
            let level = self.score[self.next % self.score.len()] as usize;
            self.next += 1;
            self.sings = 0.0;
            n.cues.push(Cue::sung(Sound::Ga, TONES[level], 0.75));
            n.fx.pop(Bit::Note, self.at.get() + vec2(0.0, 0.25), n.rng);
            n.soft.kick(Node::Tuft, vec3(1.5, -2.0, 0.0));
        }
        true
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let hop = hold(self.sings, 0.30, 0.05, 0.22);
        let at = rig.hook(Hook::Tuft).transform_point3(vec3(-0.02, 0.10 + 0.10 * hop, 0.02));
        self.at.set(cam.stage(cam.at(at)));
        if on > 0.02 {
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(0.52 * on * (1.0 + 0.3 * hop)), Quat::from_rotation_z(0.16 + 0.06 * (self.t * 1.7).sin()), at);
            things().note(rig, &place, 0.0, 0.0, cam);
        }
    }
    fn wear(&self, p: &mut Pose, on: f32) {
        let k = hold(self.sings, 0.24, 0.03, 0.12) * on;
        p.beak = p.beak.max(0.9 * k);
        p.squash *= 1.0 + 0.04 * k;
    }
    fn over(&self, at: Vec2) -> bool {
        at.distance(self.at.get() + vec2(0.03, 0.08)) < 0.20
    }
}

/// It bows, for so much applause. There was none. It has not sung yet.
#[derive(Default)]
pub struct Thanks;
impl Act for Thanks {
    fn name(&self) -> &'static str {
        super::super::BALK
    }
    fn busy(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let me = find(DEED.name).unwrap_or(0);
        if c.at(0.06) {
            says(c, me, "thanks", 0);
            c.sound(Sound::Proud, 1.0, 0.6);
        }
        if c.at(2.47) {
            says(c, me, "yet", 0);
        }
        let p = &mut *c.pose;
        let bows = hold(t - 0.30, 1.05, 0.28, 0.20);
        mien::SMUG.looking(0.0, 0.2).on(p, hold(t, 0.35, 0.08, 0.08));
        mien::BLISS.on(p, bows);
        p.lean.x += 0.22 * bows;
        p.head.x -= 0.42 * bows;
        for (w, m) in p.wing.iter_mut().zip([1.0, -0.6]) {
            (w.raise, w.swing) = (0.7 * bows, 0.8 * m * bows);
        }
        // One eye: why is it so quiet?
        let up = smooth(1.42, 1.56, t);
        let around = (hold(t - 1.50, 0.30, 0.08, 0.08) - hold(t - 1.80, 0.50, 0.08, 0.10)) * up;
        mien::SURPRISED.shut().looking(around, 0.0).on(p, up);
        p.head.y += 0.30 * around;
        p.squash *= 1.0 + 0.05 * up;
        if t > 2.98 { Flow::Done } else { Flow::Stay }
    }
}
