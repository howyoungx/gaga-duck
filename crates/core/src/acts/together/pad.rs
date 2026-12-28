//! A cushion under the fingertip that nobody sees. Where people press again and again on something that hops, squats or swings, the tip
//! of the pointer is beside it now and then, and that press would go to the window behind. So where they have just pressed there is an
//! alpha of one: enough for a press to be ours, too little for any eye. It is there only while they do something together
//! (`Act::pads`), only where they have pressed before, and gone as soon as they move away from it. When it is over it stays a moment
//! longer: whoever is just clicking for the last time does not click on what lies behind.
use crate::acts::Room;
use crate::canvas::Canvas;
use glam::Vec2;

/// How large it is, and how far away from it the pointer may go (pixels at 100%).
const HALF: f32 = 24.0;
const GONE: f32 = 40.0;
/// So many seconds it stays when it is over.
const AFTER: f32 = 0.6;

#[derive(Default)]
pub struct Pad {
    /// Where it lies on the desktop, and how large it is there.
    at: Option<Vec2>,
    half: f32,
    /// Since when what they have pressed there is over.
    over: f32,
}

impl Pad {
    /// They have pressed something here, or let go of it, that belongs to what goes on. `px`: this screen's pixels to one at 100%.
    pub fn press(&mut self, at: Vec2, px: f32) {
        *self = Pad { at: Some(at), half: HALF * px, over: 0.0 };
    }
    /// In every step. `on`: it still goes on. `pointer`: where that is, on the desktop.
    pub fn step(&mut self, on: bool, pointer: Option<Vec2>, px: f32, dt: f32) {
        self.over = if on { 0.0 } else { self.over + dt };
        let near = |at: &Vec2| pointer.is_some_and(|p| p.distance(*at) < GONE * px);
        self.at = self.at.filter(|at| self.over < AFTER && near(at));
    }
    /// A press at this place of the desktop is meant like the one before.
    pub fn holds(&self, p: Vec2) -> bool {
        self.at.is_some_and(|at| at.distance(p) < self.half)
    }
    /// How much picture it needs around the spot the duck stands on.
    pub fn room(&self, spot: Vec2, unit: f32) -> Option<Room> {
        let (at, half) = ((self.at? - spot) / unit, self.half / unit);
        Some(Room { left: half - at.x, right: half + at.x, up: half - at.y, down: half + at.y })
    }
    /// `corner`: where the picture begins on the desktop.
    pub fn draw(&self, c: &mut Canvas, corner: Vec2) {
        let Some(at) = self.at else { return };
        let (mid, r) = (at - corner, self.half);
        let clip = |v: f32, most: usize| (v.max(0.0) as usize).min(most);
        let part = [clip(mid.x - r, c.w), clip(mid.y - r, c.h), clip(mid.x + r + 1.0, c.w), clip(mid.y + r + 1.0, c.h)];
        let w = c.w;
        let px = c.on(part);
        for y in part[1]..part[3] {
            for x in part[0]..part[2] {
                let p = &mut px[y * w + x];
                if p[3] == 0 && Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(mid) < r {
                    p[3] = 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;
    use crate::acts::{Act, Ctx, Flow, Touch};
    use crate::rig::Region;
    use std::cell::Cell;
    use std::rc::Rc;

    /// Something that is pressed again and again, and hops: every other half second it is out of reach.
    #[derive(Default)]
    struct Hops {
        up: bool,
        ends: f32,
        hits: Rc<Cell<u32>>,
        turns: Rc<Cell<f32>>,
    }
    const THING: Vec2 = Vec2::new(1.8, 0.4);
    impl Act for Hops {
        fn name(&self) -> &'static str {
            "hops"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.up = c.t % 1.0 > 0.5;
            self.hits.set(self.hits.get() + c.touches.iter().filter(|t| matches!(t, Touch::Down(_))).count() as u32);
            self.turns.set(self.turns.get() + c.touches.iter().map(|t| if let Touch::Roll(_, by) = t { *by } else { 0.0 }).sum::<f32>());
            if c.t > self.ends { Flow::Done } else { Flow::Stay }
        }
        fn pads(&self) -> bool {
            true
        }
        fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
            !self.up && at.distance(THING) < 0.15
        }
        fn rolls(&self, at: Vec2) -> bool {
            self.wants(at, None)
        }
    }
    fn hops(ends: f32) -> (Scene, Rc<Cell<u32>>) {
        let act = Hops { ends, ..Hops::default() };
        let hits = act.hits.clone();
        (Scene::new(Box::new(act)), hits)
    }

    #[test]
    fn it_is_there_where_they_have_pressed_and_gone_when_they_leave() {
        let (mut s, hits) = hops(99.0);
        let px = 1.0 / s.p.unit();
        let (beside, away) = (THING + Vec2::new(18.0, 0.0) * px, THING + Vec2::new(60.0, 0.0) * px);
        s.go(0.7);
        s.p.frame();
        // It has hopped away, and nobody has pressed there yet: that is for the window behind.
        assert!(!s.down(THING) && !s.p.solid(s.at(THING)));
        s.go(0.5);
        // They press it, and once more when it is not there, and a little beside.
        assert!(s.down(THING));
        s.up(THING);
        s.go(0.5);
        s.p.frame();
        for at in [THING, beside] {
            assert!(s.p.solid(s.at(at)), "a click there would go to the window behind");
            assert!(s.down(at));
            s.up(at);
            s.go(0.05);
        }
        assert_eq!(hits.get(), 3);
        // Nobody sees it.
        let here = s.at(THING);
        let f = s.p.frame();
        let here = here - Vec2::new(f.x as f32, f.y as f32);
        assert_eq!(f.body.px[here.y as usize * f.body.w + here.x as usize], [0, 0, 0, 1]);
        // Gone with them, and it does not come back with them.
        s.to(away);
        s.go(0.05);
        s.to(THING);
        s.go(0.05);
        s.p.frame();
        assert!(!s.p.solid(s.at(THING)));
        assert!(!s.down(THING));
    }

    /// The wheel is for it only over that thing, and as long as that is there: everywhere else it scrolls what lies behind.
    #[test]
    fn the_wheel_turns_what_lies_under_it() {
        let act = Hops { ends: 1.4, ..Hops::default() };
        let turns = act.turns.clone();
        let mut s = Scene::new(Box::new(act));
        let wheel = |s: &mut Scene, on: Vec2, by: f32| {
            let at = s.at(on);
            let ours = s.p.pointer(crate::pet::Pointer::Wheel(at, by));
            s.go(0.05);
            ours
        };
        s.go(0.2);
        assert!(wheel(&mut s, THING, 1.0) && wheel(&mut s, THING, -0.25) && turns.get() == 0.75);
        assert!(!wheel(&mut s, Vec2::new(0.0, 0.8), 1.0) && !wheel(&mut s, THING, f32::NAN));
        s.go(0.4);
        assert!(!wheel(&mut s, THING, 1.0), "it is not there");
        s.go(1.0);
        assert!(s.p.doing() == "idle" && !wheel(&mut s, THING, 1.0) && turns.get() == 0.75);
    }

    /// The last click comes when all is over: it is not for the window behind, and nothing happens. The one after that is.
    #[test]
    fn it_catches_the_last_click() {
        let (mut s, hits) = hops(1.4);
        s.go(1.2);
        assert!(s.down(THING));
        s.up(THING);
        s.go(0.4);
        assert!(s.p.doing() != "hops" && hits.get() == 1);
        s.p.frame();
        assert!(s.p.solid(s.at(THING)), "that click goes to the window behind");
        assert!(s.down(THING));
        s.up(THING);
        s.go(0.1);
        assert!(s.p.doing() == "idle" && hits.get() == 1);
        s.go(0.6);
        s.p.frame();
        assert!(!s.p.solid(s.at(THING)) && !s.down(THING), "it is still there");
    }
}
