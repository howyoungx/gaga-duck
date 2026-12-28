//! Something people take into their hand: a sponge, a pen, the end of a rope. There are two ways to do that, and nobody has to
//! know which is meant: pressed and drawn to where it belongs; or clicked, carried along without a button, and put down with a
//! second click. Whoever has to keep a button down makes three mistakes where a click makes one, and on a touchpad it is worse
//! still. A finger does the same, only that the thing stays where it is until the next tap.
use crate::acts::{Ctx, Touch};
use glam::Vec2;

/// Let go within so many seconds, and moved no further than so many pixels (at 100%): that was a click, and it stays in the hand.
const CLICK: f32 = 0.25;
const STILL: f32 = 6.0;
/// The second press of a double click does not put it down again.
const TWICE: f32 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    /// They have just taken it.
    Took,
    /// They have just let go of it.
    Left,
}

#[derive(Default)]
pub struct Grab {
    /// In somebody's hand; and the button is still down.
    on: bool,
    down: bool,
    /// Where that hand is, on the stage; where it was when they took it; for how long they have had it.
    at: Vec2,
    from: Vec2,
    t: f32,
    /// It has gone further than a click does.
    far: bool,
}

impl Grab {
    /// In every step. `reach`: does a press at this place of the stage take hold of it?
    pub fn step(&mut self, c: &Ctx, reach: &dyn Fn(Vec2) -> bool) -> Option<Hand> {
        self.t += c.dt;
        let still = STILL * c.area.scale / c.unit;
        let mut news = None;
        for t in c.touches {
            match *t {
                Touch::Down(p) if !self.on && reach(p) => {
                    *self = Grab { on: true, down: true, at: p, from: p, t: 0.0, far: false };
                    news = Some(Hand::Took);
                }
                Touch::Down(p) if self.on && self.t > TWICE => {
                    (self.on, self.down, self.at) = (false, false, p);
                    news = Some(Hand::Left);
                }
                Touch::Move(p) if self.down => {
                    self.at = p;
                    self.far |= p.distance(self.from) > still;
                }
                Touch::Up(p) if self.down => {
                    self.down = false;
                    if self.far || self.t > CLICK {
                        (self.on, self.at) = (false, p);
                        news = Some(Hand::Left);
                    }
                }
                _ => {}
            }
        }
        // Without a button nobody tells us where the hand goes: that is looked up.
        if let (true, false, Some(p)) = (self.on, self.down, c.hand.pointer) {
            self.at = Vec2::new(p.x - c.spot.x, c.spot.y - p.y) / c.unit;
        }
        news
    }
    /// For `Act::wants`: while they have it every press is meant for it.
    pub fn wants(&self, at: Vec2, reach: &dyn Fn(Vec2) -> bool) -> bool {
        self.on || reach(at)
    }
    /// Somebody has it.
    pub fn held(&self) -> bool {
        self.on
    }
    /// Where their hand is, or was when they let go (on the stage).
    pub fn at(&self) -> Vec2 {
        self.at
    }
    /// It is taken out of their hand: that part of it is over.
    pub fn drop(&mut self) {
        (self.on, self.down) = (false, false);
    }
}

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;
    use crate::acts::{Act, Flow};
    use crate::rig::Region;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// There is something at this place, and people play with it.
    const THING: Vec2 = Vec2::new(1.5, 0.6);
    fn there(at: Vec2) -> bool {
        at.distance(THING) < 0.2
    }
    type Log = Rc<RefCell<Vec<(Hand, Vec2)>>>;
    #[derive(Default)]
    struct Holds {
        grab: Grab,
        log: Log,
    }
    impl Act for Holds {
        fn name(&self) -> &'static str {
            "holds"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            if let Some(news) = self.grab.step(c, &there) {
                self.log.borrow_mut().push((news, self.grab.at()));
            }
            Flow::Stay
        }
        fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
            self.grab.wants(at, &there)
        }
    }

    #[test]
    fn it_is_drawn_or_carried() {
        let act = Holds::default();
        let log = act.log.clone();
        let mut s = Scene::new(Box::new(act));
        let news = || log.borrow_mut().drain(..).map(|n| n.0).collect::<Vec<_>>();
        s.go(0.2);
        let to = Vec2::new(-1.0, 1.2);
        // Pressed, drawn to its place, let go.
        assert!(s.down(THING));
        s.go(0.1);
        assert_eq!(news(), [Hand::Took]);
        s.to(to);
        s.go(0.1);
        s.up(to);
        s.go(0.1);
        assert!(log.borrow()[0].1.distance(to) < 0.01);
        assert_eq!(news(), [Hand::Left]);
        // Clicked: it stays in the hand, a double click later as well; and then it is put down where they click.
        for again in [false, true] {
            s.down(THING);
            s.go(0.05);
            s.up(THING);
            if again {
                s.go(0.1);
                s.down(THING);
                s.up(THING);
            }
            s.go(0.5);
            assert_eq!(news(), [Hand::Took]);
            s.to(to);
            s.go(0.5);
            assert_eq!(news(), []);
            assert!(s.down(to), "that goes to the window below");
            s.go(0.1);
            s.up(to);
            s.go(0.1);
            assert!(log.borrow()[0].1.distance(to) < 0.01);
            assert_eq!(news(), [Hand::Left]);
        }
        // Held for long, and not moved: they have thought better of it.
        s.down(THING);
        s.go(1.0);
        s.up(THING);
        s.go(0.1);
        assert_eq!(news(), [Hand::Took, Hand::Left]);
        // Beside it there is nothing to take.
        s.down(Vec2::new(-1.5, 0.6));
        s.go(0.1);
        assert_eq!(news(), []);
    }
}
