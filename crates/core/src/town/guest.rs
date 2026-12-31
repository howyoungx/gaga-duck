//! A second duck, that has come to see this one. It has no body of its own: before every picture that of our duck is bent into its shape
//! and drawn by itself, and then bent back.
//!
//! The act that has it in (acts/visit/) writes its pose in every step, as it writes the one of its host. It is there as long as that goes
//! on; whatever cuts that short, it is gone within a moment.
use super::card::Card;
use crate::acts::{visit, Room};
use crate::canvas::Canvas;
use crate::dress::Dress;
use crate::fx::Fx;
use crate::grow::{body, card::aged, Grow};
use crate::life::Life;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::raster::Raster;
use crate::reach::Reach;
use crate::rig::{Cam, Rig, FAR};
use crate::soft::Soft;
use glam::{Vec2, Vec3};

/// In so many seconds it has shrunk away when nobody has it in any more.
const GOES: f32 = 0.25;

/// `Pet::guest`, and `Ctx::guest` for the act.
pub struct Guest {
    pub card: Card,
    /// Written in every step: it begins as `Pose::default()`. How it looks at its age, its breath and its springs are added.
    pub pose: Pose,
    /// What its wings hold on to (on its own stage); written in every step, too.
    pub reach: [Reach; 2],
    pub soft: Soft,
    /// So far from its host it stands: to the right, and nearer to us (in units of its host).
    pub at: Vec2,
    /// It is drawn before its host, and not behind it.
    pub front: bool,
    /// How much of it is there: 0 to 1.
    pub there: f32,
    dress: Dress,
    looks: body::Look,
    grow: Grow,
    life: Life,
    /// Its pose with all that, as it is drawn; and where it was.
    shown: Pose,
    was: Vec2,
}

impl Guest {
    pub fn new(card: Card, at: Vec2) -> Self {
        let (young, stage, up) = aged(card.stage as u8);
        let grow = Grow { young, stage, up, ..Grow::default() };
        Guest {
            card, pose: Pose::default(), reach: Default::default(), soft: Soft::default(), at, front: false, there: 1.0, dress: Dress::on(card.wear), looks: body::Look::capped(&grow, card.wear), grow,
            life: Life::default(), shown: Pose::default(), was: at,
        }
    }
    /// How big it is, against a grown one.
    pub fn size(&self) -> f32 {
        body::size(&self.grow)
    }
    /// How much picture it needs. (In steps, or that would be made anew all the time.)
    pub(crate) fn room(&self) -> Room {
        let far = |v: f32| ((v + 1.5) * 2.0).ceil().max(0.0) * 0.5;
        Room { left: far(-self.at.x), right: far(self.at.x), up: 2.75, down: 0.45 + self.at.y.max(0.0) }
    }
    pub(crate) fn pace(&self, unit: f32) -> f32 {
        self.soft.pace(unit).max(crate::pace::USUAL)
    }
    /// Its own stage: seen from right before it, as big as it is there. `host`: how big that is, against a grown one.
    fn cam(&self, cam: &Cam, host: f32) -> Cam {
        let to = cam.before(self.at.x).at(Vec3::Z * self.at.y);
        Cam::new(to.x, to.y, cam.unit * self.size() / host * self.there * FAR / (FAR - self.at.y), cam.tilt())
    }
    /// Draws it on a sheet of its own: after that the rig has to be bent for its host.
    pub(crate) fn draw(&self, rig: &mut Rig, r: &mut Raster, sheet: &mut Canvas, cam: &Cam, host: f32, scale: f32) {
        let cam = self.cam(cam, host);
        if cam.unit < 1.0 {
            return;
        }
        let reach = std::mem::replace(&mut rig.reach, self.reach);
        rig.bend(&self.shown, &self.soft, &cam);
        rig.pin(&self.shown, &self.soft);
        self.dress.draw(rig, &cam);
        self.looks.draw(rig, &cam);
        rig.draw(r, &mut sheet.px, &self.shown, true, cam.unit);
        rig.rim(sheet, scale, false, None);
        rig.reach = reach;
    }
    pub(crate) fn shade(&self, fx: &Fx, c: &mut Canvas, body: &Canvas, cam: &Cam, host: f32) {
        fx.shadow(c, body, &self.shown, &self.cam(cam, host), self.there);
    }
}

/// Before the act writes it: from nothing, as the pose of its host.
pub(crate) fn begins(p: &mut Pet) {
    let here = p.doing() == visit::NAME;
    if let Some(g) = p.guest.as_mut().filter(|_| here) {
        (g.pose, g.reach) = Default::default();
    }
}
/// After that: what it is made of moves on.
pub(crate) fn tend(p: &mut Pet, dt: f32) {
    let here = p.doing() == visit::NAME;
    let Some(g) = &mut p.guest else { return };
    if !here {
        g.there -= dt / GOES;
        if g.there <= 0.0 {
            p.guest = None;
            return;
        }
    }
    let mut pose = g.pose;
    // (It has eyes for its host, not for a mouse.)
    g.life.add(&mut pose, dt, &mut p.rng, None, 0.0, 15.0);
    body::shapes(&g.grow, &g.reach, &mut pose);
    g.life.settle(&mut pose.face, dt);
    let went = g.at - std::mem::replace(&mut g.was, g.at);
    g.soft.sway(&mut pose, dt);
    g.soft.step(dt, &Rig::anchors(&pose), Vec3::new(went.x, 0.0, went.y));
    g.shown = pose;
}
