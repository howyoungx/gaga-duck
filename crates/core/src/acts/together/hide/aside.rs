//! What belongs to hide and seek and is not the game: how it talks itself out of it, and how it comes back to it on another day.
use super::super::{find, says, tale};
use super::icon::blinks;
use super::things::hush;
use super::{face, part, smooth};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::reach::Reach;
use crate::synth::Sound;
use crate::util::{bump, hold};
use glam::{vec2, vec3};
use std::f32::consts::PI;

/// The menu has its pointer on it: it has shut its eyes, so it is not there. Only once in a while one of them has to know.
#[optimize(size)]
pub fn seen(p: &mut Pose, t: f32, k: f32, side: f32) {
    let k = smooth(0.0, 0.22, t) * k;
    let asks = hold((t + 1.4) % 2.6 - 2.1, 0.5, 0.10, 0.10) * k;
    let eye = p.face.eye;
    mien::ASLEEP.on(p, k);
    let open = usize::from(side < 0.0);
    p.face.eye[open] = p.face.eye[open].mix(eye[open], 0.8 * asks);
    p.face.look = [p.face.look[0] + (0.9 * side - p.face.look[0]) * asks, p.face.look[1]];
    p.head.x -= 0.16 * k;
    p.squash -= 0.06 * k;
    p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.30 * k, w.swing + 0.30 * k));
    p.cheek = p.cheek.map(|q| q + 0.35 * k);
}

/// Its own ways to let people wait.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// It has hidden already. It stands where it stood.
    Already,
    /// It is the one who seeks, and has begun to count.
    First,
    /// It looks for a place: behind its foot, behind a wing, under its own shadow. All of that is too small.
    Spot,
}
pub struct Balks {
    way: Way,
    reach: [Reach; 2],
}

impl Balks {
    pub fn new(way: Way) -> Self {
        Balks { way, reach: Default::default() }
    }
    #[optimize(size)]
    fn already(&mut self, c: &mut Ctx) {
        let t = c.t;
        if c.at(0.32) {
            tells(c, "already");
            c.sound(Sound::Whisper, 1.1, 0.4);
        }
        if c.at(1.78) {
            c.sound(Sound::Ga, 0.72, 0.35);
            c.fx.pop(Bit::Breath, vec2(0.98, 1.05), c.rng);
        }
        let p = &mut *c.pose;
        let k = hold(t, 2.4, 0.14, 0.16);
        mien::ASLEEP.on(p, k);
        // As stiff as a post. (Its tail has not been told.)
        p.squash += 0.05 * k;
        p.head.x += 0.07 * k;
        p.yaw = 0.42 * smooth(0.0, 0.25, t) * smooth(2.4, 2.1, t);
        p.tail.x += 0.9 * osc(t, 3.0) * hold(t - 0.3, 1.3, 0.1, 0.2);
        // Are they still there?
        let slit = hold(t - 1.32, 0.42, 0.08, 0.06);
        p.face.eye[1] = p.face.eye[1].mix(mien::SMUG.face.eye[1], slit);
        p.face.look = [-0.55 * slit, 0.10 * slit];
        // Ahem.
        let cough = hold(t - 1.74, 0.24, 0.05, 0.12);
        p.beak = p.beak.max(0.45 * cough);
        p.head.x -= 0.16 * cough;
        p.squash -= 0.06 * cough;
    }
    #[optimize(size)]
    fn first(&mut self, c: &mut Ctx) {
        let t = c.t;
        if c.at(0.42) {
            tells(c, "first");
            c.sound(Sound::Ga, 1.15, 0.5);
        }
        for at in [0.72, 1.02, 1.32] {
            if c.at(at) {
                c.sound(Sound::Tick, 0.9, 0.3);
            }
        }
        let p = &mut *c.pose;
        // Round it goes, and counts: that is what its head nods for. Then it has to know whether they have gone.
        let turns = smooth(0.06, 0.40, t) - 0.40 * smooth(1.48, 1.70, t) - 0.60 * smooth(2.05, 2.42, t);
        p.yaw = PI * turns;
        p.at.y += 0.10 * bump(part(0.08, 0.36, t)) + 0.08 * bump(part(2.08, 2.38, t));
        for at in [0.72, 1.02, 1.32] {
            p.head.x -= 0.20 * bump(part(at - 0.10, at + 0.16, t));
        }
        let peeps = hold(t - 1.52, 0.62, 0.12, 0.12);
        p.head.y -= 0.45 * peeps;
        face(p, &mien::CURIOUS, -0.9, 0.0, peeps);
        // They have not even moved. Well then.
        face(p, &mien::SPEECHLESS, 0.0, 0.0, smooth(2.02, 2.14, t) * smooth(2.6, 2.45, t));
        p.squash -= 0.05 * hold(t - 2.36, 0.24, 0.06, 0.12);
    }
    #[optimize(size)]
    fn spot(&mut self, c: &mut Ctx) {
        let t = c.t;
        for (at, sound, pitch) in [(0.16, Sound::Step, 1.2), (0.80, Sound::Flap, 1.2), (1.42, Sound::Slide, 1.3), (2.12, Sound::Pop, 0.9)] {
            if c.at(at) {
                c.sound(sound, pitch, 0.4);
            }
        }
        // Behind one foot, held up before its face: that is nowhere near enough.
        let foot = hold(t - 0.04, 0.72, 0.20, 0.10);
        // Behind one wing: there is another eye.
        let wing = hold(t - 0.78, 0.66, 0.16, 0.10);
        // Under its own shadow, head first: that is stuck to the ground.
        let down = hold(t - 1.42, 0.78, 0.22, 0.14);
        let p = &mut *c.pose;
        p.foot[0].at += vec3(-0.16, 0.44, 0.30) * foot;
        p.foot[0].pitch += 1.25 * foot;
        p.head += vec3(-0.42, 0.0, -0.08) * foot;
        p.lean.x -= 0.12 * foot;
        p.roll -= 0.05 * foot;
        p.squash -= 0.08 * foot;
        face(p, &mien::SQUINT, 0.1, -0.7, foot);
        p.head += vec3(-0.10, 0.18, 0.06) * wing;
        face(p, &mien::CURIOUS, -0.8, 0.1, wing);
        p.lean.x -= 0.55 * down;
        p.head.x -= 0.62 * down;
        p.squash -= 0.20 * down;
        p.hips.y -= 0.05 * down;
        p.tail.x += 0.8 * osc(t, 4.0) * hold(t - 1.62, 0.5, 0.08, 0.1);
        mien::TICKLED.on(p, down);
        blinks(p, hold(t - 0.56, 0.16, 0.05, 0.06) + hold(t - 1.22, 0.16, 0.05, 0.06));
        p.life = 1.0 - foot.max(down);
        self.reach = hush(c, wing, 1.0);
        self.reach[0].to.y += 0.34 * wing;
        self.reach[0].to.x += 0.22 * wing;
    }
}
fn tells(c: &mut Ctx, occasion: &str) {
    if let Some(k) = find("hide") {
        says(c, k, occasion, 0);
    }
}

impl Act for Balks {
    fn name(&self) -> &'static str {
        "hide.balks"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        c.pose.curious = 0.0;
        let secs = match self.way {
            Way::Already => 2.4,
            Way::First => 2.6,
            Way::Spot => 2.4,
        };
        match self.way {
            Way::Already => self.already(c),
            Way::First => self.first(c),
            Way::Spot => self.spot(c),
        }
        if c.t > secs { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
}

/// Another day: it walks up behind their pointer, shuts its eyes, and is gone.
#[derive(Default)]
pub struct Behind {
    /// So far it has to go for that (duck units), and so far it has come.
    way: Option<f32>,
    gone: f32,
}
const LONG: f32 = 3.0;

impl Act for Behind {
    fn name(&self) -> &'static str {
        "hide.behind"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let (right, left) = (c.free(1.0) - 1.0, c.free(-1.0) - 1.0);
        // (Two steps at most: it never runs all over the place.)
        let way = *self.way.get_or_insert_with(|| {
            let far = c.hand.pointer.map_or(0.0, |p| (p.x - c.spot.x) / c.unit);
            if far.abs() > 4.0 { 0.0 } else { far.clamp(-1.8, 1.8).clamp(-left.max(0.0), right.max(0.0)) }
        });
        let secs = 0.25 + 0.36 * way.abs();
        let went = way * smooth(0.10, secs, t);
        c.walk.x += went - self.gone;
        self.gone = went;
        if c.at(secs + 0.25) {
            // It speaks of their pointer only if that really is in front of it.
            match c.hand.pointer.map(|p| (p - c.spot) / c.unit) {
                Some(p) if p.x.abs() < 0.8 && (-2.1..0.1).contains(&p.y) => tells(c, "behind"),
                _ => tale::tell(c, "hide"),
            }
        }
        let p = &mut *c.pose;
        let goes = hold(t - 0.05, secs, 0.10, 0.10) * (way.abs() * 2.0).min(1.0);
        // On tiptoe.
        p.at.y += 0.07 * goes * osc(t, 1.9).abs();
        p.roll += 0.05 * goes * osc(t, 1.9);
        p.yaw = 0.55 * way.clamp(-1.0, 1.0) * goes;
        face(p, &mien::KEEN, way.signum() * 0.8, 0.0, goes);
        let k = hold(t - secs, LONG - secs, 0.14, 0.16);
        mien::ASLEEP.on(p, k);
        p.squash -= 0.05 * k;
        p.head.x -= 0.06 * k;
        p.tail.x += 0.7 * osc(t, 3.0) * hold(t - secs - 0.3, 1.0, 0.1, 0.2);
        let slit = hold(t - 2.25, 0.45, 0.08, 0.08);
        p.face.eye[0] = p.face.eye[0].mix(mien::SMUG.face.eye[0], slit);
        p.curious = 0.0;
        if t > LONG { Flow::Done } else { Flow::Stay }
    }
}
