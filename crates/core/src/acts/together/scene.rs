//! For the unit tests in here: a desktop with a duck on it that does this act, and a hand.
use crate::acts::Act;
use crate::pet::{Area, Pet, Pointer};
use crate::util::Now;
use glam::Vec2;

pub struct Scene {
    pub p: Pet,
    now: Now,
}

impl Scene {
    pub fn new(act: Box<dyn Act>) -> Self {
        Scene::later(act, 0.0)
    }
    /// The same so many seconds later on that day.
    pub fn later(act: Box<dyn Act>, secs: f64) -> Self {
        let now = Now { unix: 1.8e9, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }.later(secs);
        let mut p = Pet::new(1, now);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(800.0, 700.0);
        p.memory.born = 1.0;
        p.begin();
        p.play(act, 0.0);
        Scene { p, now }
    }
    pub fn go(&mut self, secs: f64) {
        for _ in 0..(secs * 60.0).round() as usize {
            self.now.unix += 1.0 / 60.0;
            self.p.tick(1.0 / 60.0, self.now);
        }
    }
    /// From the stage to the desktop.
    pub fn at(&self, on: Vec2) -> Vec2 {
        self.p.spot + Vec2::new(on.x, -on.y) * self.p.unit()
    }
    /// Places are on the stage. True: that press is for us, and not for the window below.
    pub fn down(&mut self, on: Vec2) -> bool {
        self.p.frame(); // (People press what they see.)
        self.p.pointer(Pointer::Down(self.at(on)))
    }
    pub fn up(&mut self, on: Vec2) {
        self.p.pointer(Pointer::Up(self.at(on)));
    }
    pub fn to(&mut self, on: Vec2) {
        self.p.pointer(Pointer::Move(self.at(on)));
    }
}
