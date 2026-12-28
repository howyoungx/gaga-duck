//! People are at work, and it works beside them. Of all that companions do this is what people come back for: I am at it, it is at it;
//! I stop, it stops. It goes by the time of their last press only, and never looks at what they
//! press. It stays in its place, makes no sound, says nothing, and nothing of it moves far.
use crate::acts::Ctx;
use crate::util::{glide, smooth};

/// They have stopped for so many seconds: it stops, too, and looks up. So much longer, and it puts its things away.
const RESTS: f32 = 20.0;
const LEAVES: f32 = 60.0;
/// Longer than this it is not at it either.
const LONG: f32 = 150.0;
/// Seconds to put its things away.
const AWAY: f32 = 0.8;

#[derive(Default)]
pub struct Beside {
    t: f32,
    up: f32,
    away: f32,
}

impl Beside {
    /// In every step. False: its things are put away, and it is over.
    pub fn step(&mut self, c: &Ctx) -> bool {
        let quiet = c.world.quiet;
        let looks = quiet > RESTS;
        glide(&mut self.up, if looks { 1.0 } else { 0.0 }, 0.25, c.dt);
        self.t += c.dt * (1.0 - self.up);
        let over = self.t > LONG || quiet > LEAVES || c.world.hush || self.away > 0.0;
        self.away += if over { c.dt } else { 0.0 };
        self.away < AWAY
    }
    /// The seconds it has been at it: they stand still while it looks up.
    pub fn t(&self) -> f32 {
        self.t
    }
    /// How far it has looked up from it, to see what they do: 0 to 1.
    pub fn up(&self) -> f32 {
        self.up
    }
    /// How much of its things is there: 1, and down to 0 when it puts them away.
    pub fn there(&self) -> f32 {
        1.0 - smooth(0.0, AWAY, self.away)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::{Act, Flow};
    use crate::acts::together::scene::Scene;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Works(Beside, Rc<RefCell<[f32; 3]>>);
    impl Act for Works {
        fn name(&self) -> &'static str {
            "works"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            let goes = self.0.step(c);
            *self.1.borrow_mut() = [self.0.t(), self.0.up(), self.0.there()];
            if goes { Flow::Stay } else { Flow::Done }
        }
    }

    #[test]
    fn it_stops_when_they_stop() {
        let log = Rc::new(RefCell::new([0.0; 3]));
        let mut s = Scene::new(Box::new(Works(Beside::default(), log.clone())));
        let mut quiet = 0.0f32;
        let mut go = |s: &mut Scene, secs: f32, works: bool| {
            for _ in 0..(secs * 10.0) as usize {
                quiet = if works { 0.5 } else { quiet + 0.1 };
                (s.p.world.quiet, s.p.world.typing) = (quiet, works);
                s.go(0.1);
            }
            *log.borrow()
        };
        let [t, up, there] = go(&mut s, 30.0, true);
        assert!((t - 30.0).abs() < 0.2 && up < 0.01 && there == 1.0);
        // A short breath is none.
        let [t, up, _] = go(&mut s, 15.0, false);
        assert!((t - 45.0).abs() < 0.4 && up < 0.01);
        let [t, up, there] = go(&mut s, 15.0, false);
        assert!(t < 52.0 && up > 0.99 && there == 1.0, "{t} {up}");
        // They go on, and so does it.
        let [_, up, _] = go(&mut s, 5.0, true);
        assert!(up < 0.01 && s.p.doing() == "works");
        go(&mut s, 62.0, false);
        assert!(s.p.doing() != "works", "they have gone, and it is still at it");
    }
}
