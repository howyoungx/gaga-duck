//! Holds a place in the menu until the thing itself is there.
use super::Both;
use crate::acts::{Act, Ctx, Flow};
use crate::canvas::Canvas;
use crate::rig::{Cam, Region};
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
        self.both.stays(c, [1.5; 2]);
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
