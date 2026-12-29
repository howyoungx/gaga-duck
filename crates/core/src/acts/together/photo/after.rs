//! What a photograph leaves: the worst of them as a badge on its chest; pressed, it makes that face again. And how it lets people wait:
//! first its hair has to be right.
use super::super::mark::{Mark, Near};
use super::super::{find, says};
use super::looks;
use super::print::{card, Print};
use super::DEED;
use crate::acts::{Act, Ctx, Flow};
use crate::mien;
use crate::pose::{Pose, LIMP};
use crate::rig::{Cam, Hook, Rig};
use crate::synth::Sound;
use crate::util::{bump, hold};
use glam::{vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;

/// The one it wanted to keep.
pub struct Kept {
    pub print: Option<Rc<Print>>,
    pub look: usize,
}

pub struct Badge {
    kept: Option<(Option<Rc<Print>>, usize)>,
    t: f32,
    shows: f32,
    at: Cell<Vec2>,
}
impl Default for Badge {
    fn default() -> Self {
        Badge { kept: None, t: 0.0, shows: 9.0, at: Cell::new(Vec2::splat(9.0)) }
    }
}
const AGAIN: f32 = 1.3;
impl Mark for Badge {
    fn step(&mut self, n: &mut Near) -> bool {
        if self.kept.is_none() {
            // (After a new start the paper is white: what was on it was only kept in memory.)
            self.kept = Some(n.keeps.as_ref().and_then(|k| k.downcast_ref::<Kept>()).map_or((None, 0), |k| (k.print.clone(), k.look)));
        }
        self.t += n.dt;
        self.shows += n.dt;
        if n.pressed && self.shows > AGAIN {
            self.shows = 0.0;
            n.cues.push(crate::synth::Cue::new(Sound::Switch, 1.5, 0.8));
            n.cues.push(crate::synth::Cue::new(Sound::Ga, 0.8, 0.7));
        }
        true
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let Some((print, _)) = &self.kept else { return };
        let turn = Quat::from_rotation_z(-0.05 + 0.03 * (self.t * 1.6).sin()) * Quat::from_rotation_x(-0.16);
        let place = rig.hook(Hook::Chest) * Affine3A::from_scale_rotation_translation(Vec3::splat(0.72 * on), turn, vec3(0.0, -0.27, 0.13));
        self.at.set(cam.stage(cam.at(place.translation.into())));
        if on > 0.02 {
            card(rig, print.as_deref(), &place, cam);
        }
    }
    fn wear(&self, p: &mut Pose, on: f32) {
        if let (Some((_, look)), true) = (&self.kept, self.shows < AGAIN && on > 0.0) {
            looks::again(p, *look, self.shows, AGAIN);
        }
    }
    fn over(&self, at: Vec2) -> bool {
        self.kept.is_some() && at.distance(self.at.get()) < 0.22
    }
    fn pace(&self) -> f32 {
        if self.shows < AGAIN { 60.0 } else { 0.0 }
    }
}

/// With its back to them, a wing for a mirror. One hair goes down, and another one comes up.
#[derive(Default)]
pub struct Hair;
impl Act for Hair {
    fn name(&self) -> &'static str {
        super::super::BALK
    }
    fn busy(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        if c.at(0.10) {
            says(c, find(DEED.name).unwrap_or(0), "hair", 0);
        }
        let p = &mut *c.pose;
        let away = hold(t, 2.85, 0.30, 0.30);
        p.yaw += (PI - 0.75) * away;
        mien::SMUG.looking(0.6, 0.4).on(p, away);
        p.curious = 0.0;
        p.wing[1].raise += 1.3 * away;
        p.wing[1].swing += 0.9 * away;
        // Down; and up again. Down; and up again.
        let u = t - 0.45;
        let k = (u / 0.72).fract();
        let on = f32::from(u8::from((0.0..2.16).contains(&u)));
        let strokes = bump(k / 0.6) * on;
        p.tuft += LIMP * (hold(k, 0.75, 0.25, 0.10) * on) - LIMP * 0.35 * bump((k - 0.72) / 0.28) * on;
        p.head.x += 0.10 * strokes;
        p.head.z += 0.10 * strokes;
        let w = &mut p.wing[0];
        (w.raise, w.swing) = ((2.35 + 0.35 * strokes) * away, 0.5 * strokes);
        p.squash *= 1.0 + 0.05 * strokes;
        for i in 0..3 {
            let at = 0.45 + 0.72 * i as f32;
            if c.at(at + 0.08) {
                c.sound(Sound::Rustle, 1.6, 0.4);
            }
            if c.at(at + 0.54) {
                c.sound(Sound::Pop, 1.7 + 0.1 * i as f32, 0.4);
            }
        }
        if t > 2.88 { Flow::Done } else { Flow::Stay }
    }
}
