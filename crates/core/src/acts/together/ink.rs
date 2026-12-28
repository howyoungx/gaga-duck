//! What people draw on its skin. A line is a row of dots of that skin: whatever the flesh does, the line does with it. It goes into the
//! same picture as the duck, so its beak and its wings are before it, and the same light falls on it.
use crate::acts::Ctx;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Dot, Paint, Rig};
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::TAU;

/// So far from one another are the dots of a line (pixels at 100%).
const STEP: f32 = 4.0;
/// The pen comes so many seconds behind the hand: then nobody's line trembles.
const LAG: f32 = 0.035;
/// No more dots than that go onto one duck: a pen is empty some time.
const MOST: usize = 500;
/// So far before the skin (duck units).
const LIFT: f32 = 0.007;

/// What is drawn with.
#[derive(Clone, Copy)]
pub struct Pen {
    /// How wide its line is (duck units).
    pub wide: f32,
    pub colour: u32,
    /// 1: as it has been drawn. Less: it pales, until at 0 there is nothing but skin.
    pub fresh: f32,
}

#[derive(Clone, Default)]
pub struct Ink {
    lines: Vec<Vec<Dot>>,
    /// Where the pen is on the stage while it is on the duck, and the hand that it follows.
    pen: Option<Vec2>,
    hand: Vec2,
    /// Where it has made the last dot.
    last: Vec2,
}

impl Ink {
    /// In every step. `at`: there people hold the pen on it (on the stage); None: they do not. Gives how much longer the line has become
    /// just now (duck units). Beside the skin, and on its beak or its wings, it draws nothing.
    pub fn draw(&mut self, c: &Ctx, at: Option<Vec2>) -> f32 {
        match (at, self.pen) {
            (Some(to), None) => {
                self.lines.push(Vec::new());
                (self.pen, self.hand, self.last) = (Some(to), to, to);
                self.dot(c, to);
                0.0
            }
            (Some(to), Some(pen)) => {
                self.hand = to;
                self.go(c, pen.lerp(to, 1.0 - (-c.dt / LAG).exp()))
            }
            // Lifted: the line ends where the hand was.
            (None, Some(_)) => {
                let long = self.go(c, self.hand);
                if self.last.distance(self.hand) * c.unit > c.area.scale {
                    self.dot(c, self.hand);
                }
                self.pen = None;
                self.lines.retain(|l| !l.is_empty());
                long
            }
            (None, None) => 0.0,
        }
    }
    fn go(&mut self, c: &Ctx, to: Vec2) -> f32 {
        let step = STEP * c.area.scale / c.unit;
        let mut long = 0.0;
        while self.last.distance(to) >= step {
            self.last += (to - self.last).normalize() * step;
            self.dot(c, self.last);
            long += step;
        }
        self.pen = Some(to);
        long
    }
    fn dot(&mut self, c: &Ctx, at: Vec2) {
        let full = self.dots() >= MOST;
        match (c.skin.dot(at).filter(|_| !full), self.lines.last_mut()) {
            (Some(d), Some(l)) => l.push(d),
            // The pen has left the skin: where it comes back another line begins.
            (None, Some(l)) if !l.is_empty() => self.lines.push(Vec::new()),
            _ => {}
        }
    }
    pub fn dots(&self) -> usize {
        self.lines.iter().map(Vec::len).sum()
    }
    /// How many lines there are.
    pub fn lines(&self) -> usize {
        self.lines.iter().filter(|l| !l.is_empty()).count()
    }
    /// No more can be drawn.
    pub fn full(&self) -> bool {
        self.dots() >= MOST
    }
    /// They have rubbed over this place of the stage, with a finger so wide (duck units): there the lines are gone. Gives how many dots
    /// that were.
    pub fn rub(&mut self, c: &Ctx, at: Vec2, wide: f32) -> usize {
        let was = self.dots();
        let here = |d: &Dot| c.skin.stands(d).truncate().distance(at) < 0.5 * wide;
        let lines = std::mem::take(&mut self.lines);
        self.lines = lines.iter().flat_map(|l| l.split(here)).filter(|l| !l.is_empty()).map(<[Dot]>::to_vec).collect();
        was - self.dots()
    }

    /// Puts it into the picture (`Act::props`). `by`: what is drawn there, on this line at this place of the duck at rest, is seen so far
    /// to the right of it and so far above it (duck units, along the skin): so a mouth opens that somebody has drawn.
    pub fn show(&self, rig: &mut Rig, cam: &Cam, pen: &Pen, by: &dyn Fn(usize, Vec3) -> Vec2) {
        if pen.fresh <= 0.0 {
            return;
        }
        let mut m = Mesh::default();
        let (half, colour) = (0.5 * pen.wide, hex(pen.colour));
        for (k, line) in self.lines.iter().enumerate() {
            // Where every dot is, which way it faces, and its colour.
            let row: Vec<(Vec3, Vec3, Vec3)> = line.iter().map(|d| {
                let (at, out) = rig.stands(d, cam);
                let to = by(k, rig.lies(d));
                let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
                (at + out * LIFT + right * to.x + out.cross(right) * to.y, out, rig.hue(d).lerp(colour, pen.fresh.min(1.0)))
            }).collect();
            let way = |a: usize, b: usize| (row[b].0 - row[a].0).normalize_or_zero();
            let first = m.pos.len() as u32;
            for (i, &(at, out, col)) in row.iter().enumerate() {
                let along = way(i.saturating_sub(1), (i + 1).min(row.len() - 1));
                let side = out.cross(along).normalize_or_zero() * half;
                m.pos.extend([at - side, at + side]);
                m.nrm.extend([out; 2]);
                m.col.extend([col; 2]);
                if i > 0 {
                    let n = first + 2 * i as u32;
                    m.idx.extend([n - 2, n + 1, n - 1, n - 2, n, n + 1]);
                }
            }
            // Round at both ends, and where it turns sharply.
            for (i, &(at, out, col)) in row.iter().enumerate() {
                if i == 0 || i + 1 == row.len() || way(i - 1, i).dot(way(i, i + 1)) < 0.8 {
                    disc(&mut m, at, out, col, half);
                }
            }
        }
        if !m.idx.is_empty() {
            rig.add(&m, &Affine3A::IDENTITY, Paint::SOFT, cam);
        }
    }
}

/// The corners of a disc.
const SIDES: u32 = 10;
fn disc(m: &mut Mesh, at: Vec3, out: Vec3, col: Vec3, r: f32) {
    let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
    let up = out.cross(right);
    let n = m.pos.len() as u32;
    m.pos.push(at);
    m.pos.extend((0..SIDES).map(|i| {
        let (s, c) = (i as f32 * TAU / SIDES as f32).sin_cos();
        at + (right * c + up * s) * r
    }));
    m.nrm.extend(std::iter::repeat_n(out, SIDES as usize + 1));
    m.col.extend(std::iter::repeat_n(col, SIDES as usize + 1));
    m.idx.extend((0..SIDES).flat_map(|i| [n, n + 1 + i, n + 1 + (i + 1) % SIDES]));
}

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;
    use crate::acts::{Act, Flow, Touch};
    use crate::rig::Region;
    use std::cell::RefCell;
    use std::rc::Rc;

    const PEN: Pen = Pen { wide: 0.05, colour: 0x6B4A33, fresh: 1.0 };

    /// Whoever presses it draws on it; or, with `rubs`, rubs that out.
    #[derive(Default)]
    struct Paper {
        ink: Rc<RefCell<Ink>>,
        at: Option<Vec2>,
        rubs: Rc<RefCell<bool>>,
        /// Where every dot is seen (stage).
        seen: Rc<RefCell<Vec<Vec2>>>,
        bare: bool,
    }
    impl Act for Paper {
        fn name(&self) -> &'static str {
            "paper"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            for t in c.touches {
                match *t {
                    Touch::Down(p) | Touch::Move(p) => self.at = Some(p),
                    Touch::Up(_) => self.at = None,
                    _ => {}
                }
            }
            let mut ink = self.ink.borrow_mut();
            if *self.rubs.borrow() {
                if let Some(at) = self.at {
                    ink.rub(c, at, 0.3);
                }
            } else {
                ink.draw(c, self.at);
            }
            *self.seen.borrow_mut() = ink.lines.iter().flatten().map(|d| {
                let at = c.skin.cam.at(c.skin.stands(d));
                c.skin.cam.stage(at)
            }).collect();
            Flow::Stay
        }
        fn firm(&self) -> bool {
            true
        }
        fn wants(&self, _: Vec2, on: Option<Region>) -> bool {
            on.is_some() && !self.bare
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.ink.borrow().show(rig, cam, &PEN, &|_, _| Vec2::ZERO);
        }
    }
    fn draws(s: &mut Scene, path: impl Fn(f32) -> Vec2, secs: f64) {
        assert!(s.down(path(0.0)));
        let n = (secs * 60.0) as usize;
        for i in 1..=n {
            s.to(path(i as f32 / n as f32));
            s.go(1.0 / 60.0);
            s.p.frame();
        }
        s.up(path(1.0));
        s.go(0.1);
    }

    fn ring(k: f32) -> Vec2 {
        Vec2::new(0.0, 0.42) + Vec2::from_angle(k * TAU) * Vec2::new(0.26, 0.20)
    }

    /// The line is where the hand has been, in one piece, closed where it comes back to its beginning; and it is seen.
    #[test]
    fn a_line_goes_where_the_hand_goes() {
        let paper = Paper::default();
        let (ink, seen) = (paper.ink.clone(), paper.seen.clone());
        let mut s = Scene::new(Box::new(paper));
        s.go(0.3);
        let dark = |s: &mut Scene| s.p.frame().body.px.iter().filter(|p| p[3] > 250 && p[0] < 130 && p[2] < 90).count();
        let was = dark(&mut s);
        draws(&mut s, ring, 1.0);
        let px = 1.0 / s.p.unit();
        let (ink, seen) = (ink.borrow(), seen.borrow());
        assert_eq!(ink.lines(), 1);
        let off = |p: &Vec2| (0..400).map(|i| ring(i as f32 / 400.0).distance(*p)).fold(f32::MAX, f32::min);
        assert!(seen.iter().all(|p| off(p) < 2.5 * px), "{:?}", seen.iter().map(|p| off(p) / px).fold(0.0, f32::max));
        assert!(seen.windows(2).all(|w| w[0].distance(w[1]) < 6.0 * px) && seen[0].distance(*seen.last().unwrap()) < 4.0 * px);
        let now = dark(&mut s);
        assert!(now > was + 400, "{was} {now}");
    }

    /// Its beak is before the line, its wings are, and beside the duck there is nothing to draw on.
    #[test]
    fn nothing_is_drawn_beside_the_skin() {
        for (what, from, to, lines) in [("over the beak", Vec2::new(-0.5, 1.0), Vec2::new(0.5, 1.0), 2), ("off the duck", Vec2::new(0.0, 0.5), Vec2::new(1.6, 0.5), 1)] {
            let paper = Paper::default();
            let (ink, seen) = (paper.ink.clone(), paper.seen.clone());
            let mut s = Scene::new(Box::new(paper));
            s.go(0.3);
            draws(&mut s, |k| from.lerp(to, k), 0.8);
            assert_eq!(ink.borrow().lines(), lines, "{what}");
            assert!(seen.borrow().iter().all(|p| p.x < 0.75), "{what}: {:?}", seen.borrow());
        }
    }

    /// Fingers draw the flesh with the line on it aside, and it comes back with it.
    #[test]
    fn it_goes_with_the_flesh() {
        let mut paper = Paper::default();
        paper.bare = true;
        let (ink, seen) = (paper.ink.clone(), paper.seen.clone());
        // (Drawn first, by a paper that takes the presses; then the same line on one that leaves them to the flesh.)
        let first = Paper { ink: ink.clone(), ..Paper::default() };
        let mut s = Scene::new(Box::new(first));
        s.go(0.3);
        draws(&mut s, ring, 1.0);
        s.p.play(Box::new(paper), 0.0);
        s.go(0.3);
        let was = seen.borrow().clone();
        let from = Vec2::new(0.24, 0.42);
        assert!(s.down(from));
        for i in 1..=12 {
            s.to(from + Vec2::X * 0.03 * i as f32);
            s.go(1.0 / 60.0);
            s.p.frame();
        }
        s.go(0.2);
        s.p.frame();
        s.go(1.0 / 60.0);
        let now = seen.borrow().clone();
        let by: Vec<f32> = was.iter().zip(&now).map(|(a, b)| b.x - a.x).collect();
        assert!(by[0] > 0.10, "{by:?}");
        s.up(from + Vec2::X * 0.36);
        for _ in 0..30 {
            s.go(0.1);
            s.p.frame();
        }
        let back = seen.borrow().iter().zip(&was).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
        assert!(back < 0.05, "{back}");
    }

    #[test]
    fn it_can_be_rubbed_out_and_runs_dry() {
        let paper = Paper::default();
        let (ink, rubs) = (paper.ink.clone(), paper.rubs.clone());
        let mut s = Scene::new(Box::new(paper));
        s.go(0.3);
        draws(&mut s, ring, 1.0);
        let all = ink.borrow().dots();
        *rubs.borrow_mut() = true;
        // A little of it first: what is left is in one piece or in two.
        draws(&mut s, |_| ring(0.5), 0.2);
        let some = ink.borrow().dots();
        assert!(some < all && some > all / 2 && ink.borrow().lines() == 2, "{all} {some}");
        draws(&mut s, |k| ring(1.2 * k), 1.0);
        assert_eq!(ink.borrow().dots(), 0);
        *rubs.borrow_mut() = false;
        for _ in 0..12 {
            draws(&mut s, |k| ring(3.0 * k), 0.5);
        }
        assert!(ink.borrow().full() && ink.borrow().dots() == MOST);
    }
}
