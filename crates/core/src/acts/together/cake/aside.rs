//! What belongs to the pounding and is none: how it gets out of it, and the red dot that it keeps on its forehead.
use super::super::mark::{Mark, Near};
use super::things::{self, Dough, Set, BED};
use super::*;
use crate::rig::Dot;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// This dough looks like somebody.
    Twin,
    /// It has to rest, and somebody has to do that.
    Rest,
    /// One foot has been on it.
    Foot,
}
thread_local! {
    /// When it last let people wait with that: the tub is still there.
    static LEFT: Cell<Option<f64>> = const { Cell::new(None) };
}
pub fn left(c: &Ctx) -> bool {
    LEFT.take().is_some_and(|t| (0.0..1.5).contains(&(c.now.unix - t)))
}

pub struct Balks {
    way: Way,
    set: Set,
    dough: Dough,
    k: f32,
    gone: f32,
    packs: bool,
    /// How much of a face the dough has.
    face: f32,
}
pub fn balk(way: Way) -> Box<dyn Act> {
    LEFT.set(None);
    Box::new(Balks { way, set: Set::new(), dough: Dough::HERE, k: 0.0, gone: 0.0, packs: false, face: 1.0 })
}
impl Act for Balks {
    fn name(&self) -> &'static str {
        "cake.balk"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        self.k = back_out(part(0.0, 0.35, t));
        self.dough = Dough { at: vec3(0.0, BED * self.k, LANE), size: self.k, sway: 0.10 * osc(t, 2.2) * (1.0 - smooth(0.3, 1.0, t)), ..Dough::HERE };
        if c.at(0.05) {
            c.sound(Sound::Slide, 0.85, 0.5);
        }
        if c.at(0.33) {
            c.sound(Sound::Thud, 0.9, 0.5);
        }
        let p = &mut *c.pose;
        let (long, gives) = match self.way {
            Way::Twin => {
                // They look at each other. It tilts its head; so does the dough.
                self.dough.high = 0.30;
                self.dough.dent = -0.08;
                let looks = hold(t - 0.35, 1.0, 0.12, 0.10);
                face(p, &mien::CURIOUS, 0.0, -0.9, looks);
                let tilt = 0.20 * hold(t - 0.65, 0.75, 0.12, 0.12);
                p.head.x -= 0.32 * looks;
                p.head.z += tilt;
                self.dough.sway -= 0.9 * 0.20 * hold(t - 0.85, 0.70, 0.12, 0.2);
                face(p, &mien::TOUCHED, 0.0, 0.0, smooth(1.35, 1.45, t));
                wings(p, 0.45 * smooth(1.35, 1.5, t), 0.5);
                (2.75, 1.45)
            }
            Way::Rest => {
                let down = smooth(0.4, 0.85, t) * (1.0 - smooth(2.55, 2.65, t));
                face(p, &mien::ASLEEP, 0.0, 0.0, smooth(0.45, 0.6, t));
                face(p, &mien::SURPRISED, 0.0, 0.0, smooth(2.55, 2.60, t));
                p.squash *= 1.0 - (0.10 + 0.03 * osc(t, 0.5)) * down;
                p.head += vec3(-0.22, 0.0, 0.26) * down;
                self.dough.high += 0.04 * osc(t, 0.5) * down;
                if c.at(1.5) {
                    c.fx.pop(Bit::Zed, vec2(0.45, 1.75), c.rng);
                }
                (2.75, 0.75)
            }
            Way::Foot => {
                // One foot: up, down, up. That was it.
                let up = hold(t - 0.35, 0.95, 0.18, 0.16);
                let dips = hold(t - 0.62, 0.36, 0.07, 0.10);
                let p = &mut *c.pose;
                p.foot[0].at += vec3(-0.10, 0.72 - 0.22 * dips, 0.62) * up;
                p.foot[0].pitch -= 0.1 * up;
                p.roll += 0.06 * up;
                p.hips.x -= 0.07 * up;
                face(p, &mien::KEEN, 0.0, -0.6, up);
                face(p, &mien::SMUG, 0.0, 0.1, smooth(1.35, 1.45, t));
                self.dough.dent += 0.10 * smooth(0.62, 0.69, t);
                self.dough.ring = 0.08 * dips;
                if c.at(0.68) {
                    c.sound(Sound::SquishIn, 0.8, 0.8);
                }
                (2.70, 1.40)
            }
        };
        if c.at(gives) {
            if let Some(k) = super::super::find("cake") {
                super::super::says(c, k, match self.way { Way::Twin => "twin", Way::Rest => "rest", Way::Foot => "foot" }, 0);
            }
        }
        LEFT.set(Some(c.now.unix));
        self.face = 1.0 - smooth(long - 0.30, long - 0.05, t);
        if self.way == Way::Twin {
            // (It sinks back into its tub, and was only dough.)
            self.dough.high = lerp(Dough::HERE.high, self.dough.high, self.face);
            self.dough.dent = lerp(Dough::HERE.dent, self.dough.dent, self.face);
        }
        if t > long { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        // (The pounding has taken it over.)
        if LEFT.get().is_none() {
            self.packs = true;
            return false;
        }
        self.gone += dt;
        self.k = self.k.min(1.0 - smooth(0.0, 0.18, self.gone));
        self.dough.size = self.k;
        self.dough.at.y = BED * self.k;
        self.gone < 0.2
    }
    fn tilt(&self) -> f32 {
        lerp(TILT, AHEAD, smooth(0.0, 1.0, self.k))
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        at.x.abs() < 1.0 && at.y < 0.35
    }
    fn hides(&self, at: Vec2, of: Option<Region>) -> bool {
        self.wants(at, of)
    }
    fn room(&self) -> Room {
        ROOM
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, vec3(0.0, 0.0, LANE), MORTAR.foot * self.k, self.k);
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.packs || self.gone > 0.0 && LEFT.get().is_none() {
            return;
        }
        self.set.draw(rig, vec3(0.0, 0.0, LANE), 0.0, self.k, cam);
        self.dough.draw(rig, cam);
        if self.way == Way::Twin && self.face > 0.02 {
            let d = &self.dough;
            let up = (d.high - d.dent * 0.8) * d.size;
            things::likeness(rig, d.at + vec3(d.sway * (up + d.high), up, 0.0), 0.0, d.size * self.face, cam);
        }
    }
}

/// Afterwards: a red dot on its forehead, until somebody rubs it off.
#[derive(Default)]
pub struct Red {
    dot: RefCell<Option<Dot>>,
    rubbed: f32,
    was: f32,
}
const RUBS: f32 = 2.0;
const FOREHEAD: Vec3 = Vec3::new(0.0, 1.56, 0.50);
impl Mark for Red {
    fn step(&mut self, n: &mut Near) -> bool {
        let rubbed = n.hold.filter(|h| matches!(h.region, Region::Head | Region::Tuft) && !h.lifted).map_or(0.0, |h| h.rubbed);
        self.rubbed += (rubbed - self.was).max(0.0);
        self.was = rubbed;
        self.rubbed < RUBS
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let mut dot = self.dot.borrow_mut();
        let dot = dot.get_or_insert_with(|| rig.near(Part::Skin, FOREHEAD));
        if rig.shows(dot) {
            let (at, out) = rig.stands(dot, cam);
            things::dot(rig, at, out, on * (1.0 - 0.7 * self.rubbed / RUBS), cam);
        }
    }
}
/// Its forehead is there now, and faces that way.
pub fn forehead(rig: &Rig, cam: &Cam) -> (Vec3, Vec3) {
    rig.stands(&rig.near(Part::Skin, FOREHEAD), cam)
}
