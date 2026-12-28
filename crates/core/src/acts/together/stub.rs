//! Holds a place in the menu until the thing itself is there.
use super::Both;
use crate::acts::{Act, Ctx, Flow};
use crate::canvas::Canvas;
use crate::rig::{Cam, Region, Rig};
use glam::Vec2;

pub struct Stub {
    name: &'static str,
    both: Both,
    t: f32,
}

impl Stub {
    pub fn new(name: &'static str, with: &str) -> Self {
        Stub { name, both: Both::new(name, with), t: 0.0 }
    }
}

impl Act for Stub {
    fn name(&self) -> &'static str {
        self.name
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pads(&self) -> bool {
        true
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let stop = self.both.step(c, Vec2::new(1.2, 1.9), 2.5);
        self.t += self.both.dt(c);
        c.pose.hips.y += 0.2 * (self.t * 3.0).sin().abs();
        if c.at(12.0) {
            self.both.earn(c, 12.0);
            self.both.done(c, 1);
        }
        if c.at(18.0) {
            self.both.ending(c);
            self.both.mark(c);
        }
        self.both.wear(c.pose);
        if stop || c.t > 20.0 { Flow::Done } else { Flow::Stay }
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at)
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}

/// Holds the place of what is left on it.
pub struct Stripe;

impl super::Mark for Stripe {
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let mut b = crate::props::headband::Headband::default();
        b.step(on, true, &crate::pose::Pose::default());
        b.draw(rig, cam);
    }
}

/// Holds the place of what it does beside people who work, and of what it does when nobody looks.
pub struct Along {
    beside: super::beside::Beside,
    alone: bool,
}
impl Along {
    pub fn new(alone: bool) -> Self {
        Along { beside: Default::default(), alone }
    }
}
impl Act for Along {
    fn name(&self) -> &'static str {
        if self.alone { "stub.alone" } else { "stub.along" }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let goes = if self.alone { c.t < 12.0 } else { self.beside.step(c) };
        c.pose.head.x += 0.1 * (self.beside.t() * 2.0).sin() * self.beside.there() - 0.1 * self.beside.up();
        if goes { Flow::Stay } else { Flow::Done }
    }
}

/// Holds the place of a way to talk back that needs its things.
pub struct Own;
impl Act for Own {
    fn name(&self) -> &'static str {
        "stub.own"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        c.pose.squash -= 0.1 * crate::util::hold(c.t, 2.5, 0.2, 0.3);
        if c.t > 2.5 { Flow::Done } else { Flow::Stay }
    }
}
