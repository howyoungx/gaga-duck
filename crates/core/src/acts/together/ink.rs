//! What people draw on its skin. A line is a row of dots of that skin: whatever the flesh does, the line does with it. It goes into the
//! same picture as the duck, so its beak and its wings are before it, and the same light falls on it.
//!
//! Two things are not drawn by hand, and always look alike: the print of a stamp, and the face that is on its belly when nobody has drawn
//! one. They are lines as well: they pale and are rubbed out as those are.
use crate::acts::{Ctx, Skin};
use crate::canvas::{capsule, ink, Canvas};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Dot, Paint, Part, Region, Rig};
use glam::{vec2, vec3, Vec2, Vec3};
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
    /// How much more can be (pixels at 100%).
    pub fn room(&self) -> f32 {
        MOST.saturating_sub(self.dots()) as f32 * STEP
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

    /// Lines that somebody else has laid down on the duck.
    pub fn of(lines: Vec<Vec<Dot>>) -> Self {
        Ink { lines, ..Ink::default() }
    }
    /// All of its lines, dot by dot: for whoever looks for a mouth among them.
    pub fn rows(&self) -> &[Vec<Dot>] {
        &self.lines
    }

    /// Puts it into the picture (`Act::props`). `by`: what is drawn there, on this line at this place of the duck at rest, is seen so far
    /// to the right of it and so far above it (duck units, along the skin): so a mouth opens that somebody has drawn.
    pub fn show(&self, rig: &mut Rig, cam: &Cam, pen: &Pen, by: &dyn Fn(usize, Vec3) -> Vec2) {
        self.paint(rig, cam, &|_| Some(*pen), by);
    }
    /// The same with a pen of its own for each line. None: that line is left out.
    pub fn paint(&self, rig: &mut Rig, cam: &Cam, pens: &dyn Fn(usize) -> Option<Pen>, by: &dyn Fn(usize, Vec3) -> Vec2) {
        let mut m = Mesh::default();
        // (Under a quilt there is nothing to be seen of it.)
        for (k, line) in self.lines.iter().enumerate().flat_map(|(k, l)| l.split(|d| !rig.shows(d)).map(move |l| (k, l))) {
            let Some(pen) = pens(k).filter(|p| p.fresh > 0.0) else { continue };
            let (half, colour) = (0.5 * pen.wide, hex(pen.colour));
            // Where every dot is, which way it faces, and its colour.
            let row: Vec<(Vec3, Vec3, Vec3)> = line.iter().map(|d| {
                let (at, out) = rig.stands(d, cam);
                let to = by(k, rig.lies(d));
                let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
                (at + out * LIFT + right * to.x + out.cross(right) * to.y, out, rig.hue(d).lerp(colour, pen.fresh.min(1.0)))
            }).collect();
            let row = bent(&row);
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
            rig.stick(m, Paint::GENTLE, cam);
        }
    }
}

// ---- what always looks alike ----

/// Red ink, on paper and on skin.
pub const STAMP: Pen = Pen { wide: 0.0185, colour: 0xE06A5E, fresh: 1.0 };
/// How wide and how high the print of a stamp is (duck units).
pub const PRINT: f32 = 0.26;
/// The same on its feet: they are orange themselves.
pub const STAMP_ON_FEET: Pen = Pen { colour: 0xAE3426, ..STAMP };
/// What a face is drawn with.
pub const CRAYON: Pen = Pen { wide: 0.05, colour: 0x6B4A33, fresh: 1.0 };

/// The word on the stamp, from the lower left corner (0, 0) to the upper right one (1, 1) of its field, as one writes it.
const WORD: [&[[f32; 2]]; 10] = [
    &[[0.06, 0.88], [0.20, 0.72]],
    &[[0.04, 0.22], [0.23, 0.54]],
    &[[0.53, 0.99], [0.46, 0.80], [0.33, 0.60]],
    &[[0.45, 0.74], [0.45, 0.02]],
    &[[0.67, 0.99], [0.75, 0.84]],
    &[[0.45, 0.76], [0.97, 0.76]],
    &[[0.45, 0.52], [0.92, 0.52]],
    &[[0.45, 0.29], [0.92, 0.29]],
    &[[0.70, 0.76], [0.70, 0.05]],
    &[[0.45, 0.05], [1.00, 0.05]],
];

/// All lines of its print: from its middle, right and up (duck units).
pub fn print() -> Vec<Vec<Vec2>> {
    let half = 0.5 * (PRINT - STAMP.wide);
    // A frame with round corners, once around and a little further.
    let frame = (0..=20).map(|i| {
        let (corner, by) = ((i / 5) % 4, (i % 5) as f32 / 4.0);
        let mid = [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)][corner] * (half - 0.035);
        mid + Vec2::from_angle((corner as f32 + by) * TAU / 4.0) * 0.035
    });
    let word = WORD.iter().map(|l| l.iter().map(|p| (vec2(p[0], p[1]) - 0.5) * vec2(0.152, 0.158)).collect());
    [frame.collect()].into_iter().chain(word).collect()
}

/// A place on the duck where something can be printed.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    part: Part,
    /// Its middle, and the way that is up there, on the duck at rest.
    at: Vec3,
    up: Vec3,
    /// Which way it faces there.
    out: Vec3,
}

impl Spot {
    pub const FOREHEAD: Spot = Spot { part: Part::Skin, at: vec3(0.0, 1.52, 0.52), up: vec3(0.0, 0.88, -0.48), out: vec3(0.0, 0.48, 0.88) };
    pub const BELLY: Spot = Spot { part: Part::Skin, at: vec3(0.0, 0.44, 0.90), up: Vec3::Y, out: Vec3::Z };
    /// On top of its foot on the right of the picture (0), or on the left (1).
    pub const FEET: [Spot; 2] = [foot(Part::FootL, 1.0), foot(Part::FootR, -1.0)];
    /// And under it: one sees that when it lies on its back.
    pub const SOLES: [Spot; 2] = [sole(Part::FootL, 1.0), sole(Part::FootR, -1.0)];

    /// What prints there so that one can read it.
    pub fn pen(&self) -> Pen {
        if self.part == Part::Skin { STAMP } else { STAMP_ON_FEET }
    }

    /// Where people have put the stamp down (on the stage). None: beside the duck, or on its beak, its wings or its curl, where no ink stays.
    pub fn under(skin: &Skin, on: Vec2) -> Option<Self> {
        let (of, at, out) = skin.rig.pick(skin.cam.x + on.x * skin.cam.unit, skin.cam.y - on.y * skin.cam.unit)?;
        let part = match of {
            Region::Beak | Region::WingL | Region::WingR | Region::Tuft => return None,
            Region::FootL => Part::FootL,
            Region::FootR => Part::FootR,
            _ => Part::Skin,
        };
        // Upright for whoever looks at it. (On a foot what is further back is higher.)
        let up = if part == Part::Skin { Vec3::Y } else { -Vec3::Z };
        Some(Spot { part, at, up: up.reject_from(out).normalize_or(Vec3::Y), out })
    }
}
const fn foot(part: Part, side: f32) -> Spot {
    Spot { part, at: vec3(0.27 * side, 0.12, 0.24), up: vec3(0.0, 0.30, -0.954), out: vec3(0.0, 0.954, 0.30) }
}
const fn sole(part: Part, side: f32) -> Spot {
    Spot { part, at: vec3(0.278 * side, 0.0, 0.172), up: Vec3::Z, out: vec3(0.0, -1.0, 0.0) }
}

impl Ink {
    /// The print of a stamp: a frame with a word in it. `askew`: turned to the left by so many radians, as a hand does it (0.14 at most).
    pub fn stamp(rig: &Rig, spot: &Spot, askew: f32) -> Self {
        Ink { lines: print().iter().map(|l| laid(rig, spot, &l.iter().map(|p| Vec2::from_angle(askew).rotate(*p)).collect::<Vec<_>>())).collect(), ..Ink::default() }
    }
    /// Only where such a print is to go: its frame, in dashes.
    pub fn frame(rig: &Rig, spot: &Spot) -> Self {
        Ink { lines: laid(rig, spot, &print()[0]).chunks(3).step_by(2).map(<[Dot]>::to_vec).collect(), ..Ink::default() }
    }
    /// Two eyes and a mouth on its belly. The mouth is the last of its lines (2).
    pub fn smile(rig: &Rig) -> Self {
        let eye = |x: f32| (0..=12).map(|i| vec2(x, 0.15) + Vec2::from_angle(i as f32 / 12.0 * TAU) * 0.022).collect::<Vec<_>>();
        let mouth = (0..=12).map(|i| {
            let x = i as f32 / 6.0 - 1.0;
            vec2(x * 0.20, -0.125 + 0.10 * x * x)
        });
        Ink { lines: [eye(-0.20), eye(0.20), mouth.collect()].iter().map(|l| laid(rig, &Spot::BELLY, l)).collect(), ..Ink::default() }
    }
}

/// So close to each other lie the dots of such a line (duck units): then it stays on the skin wherever that is round.
const CLOSE: f32 = 0.03;
/// A line that is drawn on the plane before a spot, laid down on the duck.
pub fn laid(rig: &Rig, spot: &Spot, line: &[Vec2]) -> Vec<Dot> {
    let right = spot.up.cross(spot.out);
    let here = rig.around(spot.part, spot.at, line.iter().map(|p| p.length()).fold(0.0, f32::max) + 0.30);
    let mid = rig.lies(&rig.near_in(&here, spot.at)) + spot.out * 0.02;
    let on = |p: Vec2| {
        // Straight down: where it is round the nearest place is a little beside that, and a row of them would have kinks.
        let at = mid + right * p.x + spot.up * p.y;
        let (mut from, mut dot) = (at, rig.near_in(&here, at));
        for _ in 0..3 {
            from += (at - rig.lies(&dot)).reject_from(spot.out);
            dot = rig.near_in(&here, from);
        }
        dot
    };
    let steps = line.windows(2).flat_map(|w| {
        let n = (w[0].distance(w[1]) / CLOSE).ceil().max(1.0);
        (0..n as usize).map(move |i| w[0].lerp(w[1], i as f32 / n))
    });
    steps.chain(line.last().copied()).map(on).collect()
}

/// The same print on paper. `mid`: its middle there; `unit`: how many pixels of the paper are a duck unit; `askew` as in `Ink::stamp`.
pub fn stamp_on(c: &mut Canvas, mid: Vec2, unit: f32, askew: f32) {
    let half = 0.5 * STAMP.wide * unit;
    for line in print() {
        let line: Vec<Vec2> = line.iter().map(|p| mid + Vec2::from_angle(askew).rotate(*p) * vec2(1.0, -1.0) * unit).collect();
        // (In one go: where two pieces of it meet the ink is no darker.)
        let (low, high) = line.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
        let to = (low + high) * 0.5;
        c.shape(to, (high - low).max_element() * 0.5 + half + 1.0, ink(STAMP.colour, STAMP.fresh), |p| {
            line.windows(2).map(|w| capsule(p + to, w[0], w[1], half)).fold(f32::MAX, f32::min)
        });
    }
}

/// Where a dot is, which way it faces, and its colour.
type Place = (Vec3, Vec3, Vec3);
/// A small circle has a few dots only: where a line bends from one to the next, it is bent between them as well. (Where somebody has drawn a
/// corner, it stays one.)
fn bent(row: &[Place]) -> Vec<Place> {
    let last = row.len().saturating_sub(1);
    let way = |a: usize, b: usize| (row[b].0 - row[a].0).normalize_or_zero();
    // How far it goes on straight at a dot (1: all the way), and which way it runs there.
    let straight = |i: usize| if i == 0 || i == last { 1.0 } else { way(i - 1, i).dot(way(i, i + 1)) };
    let along = |i: usize| (row[i + 1].0 - row[i - 1].0) * 0.5;
    let mut all = Vec::with_capacity(row.len());
    for (i, a) in row.iter().enumerate() {
        all.push(*a);
        let Some(b) = row.get(i + 1) else { break };
        let bends = straight(i).min(straight(i + 1));
        if (0.45..0.98).contains(&bends) {
            // (At its ends it goes on as it was bent before.)
            let (from, to) = if i == 0 { ((b.0 - a.0) * 1.5 - along(1) * 0.5, along(1)) } else { (along(i), if i + 1 == last { (b.0 - a.0) * 1.5 - along(i) * 0.5 } else { along(i + 1) }) };
            for t in [1.0 / 3.0, 2.0 / 3.0] {
                let mid = a.0.lerp(b.0, t * t * (3.0 - 2.0 * t)) + from * t * (1.0 - t) * (1.0 - t) - to * t * t * (1.0 - t);
                all.push((mid, a.1.lerp(b.1, t).normalize_or(a.1), a.2.lerp(b.2, t)));
            }
        }
    }
    all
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

    /// The smallest circle that people draw has a dozen dots, and is round all the same. A corner stays a corner, and a straight line is
    /// what it was.
    #[test]
    fn a_small_circle_is_round() {
        let place = |p: Vec2| (p.extend(0.9), Vec3::Z, Vec3::ONE);
        let turns = |row: &[Place]| row.windows(3).map(|w| (w[1].0 - w[0].0).angle_between(w[2].0 - w[1].0)).fold(0.0, f32::max);
        for r in [0.06, 0.09, 0.15] {
            let n = (TAU * r / 0.04).round();
            let row: Vec<Place> = (0..=n as usize).map(|i| place(Vec2::from_angle(i as f32 / n * TAU) * r)).collect();
            let round = bent(&row);
            assert!(turns(&row) > 0.25 && turns(&round) < 0.5 * turns(&row), "{r}: {:.2} and still {:.2}", turns(&row), turns(&round));
            assert!(round.iter().all(|p| (p.0.truncate().length() - r).abs() < 0.03 * r), "{r}: beside the circle");
        }
        let corner = [vec2(0.0, 0.0), vec2(0.04, 0.0), vec2(0.08, 0.0), vec2(0.08, 0.04), vec2(0.08, 0.08)].map(place);
        assert_eq!(bent(&corner).len(), corner.len());
        assert!(bent(&[]).is_empty() && bent(&corner[..1]).len() == 1);
    }

    fn standing() -> (Rig, Cam) {
        let cam = Cam::new(170.0, 300.0, 100.0, crate::rig::TILT);
        let mut rig = Rig::new();
        rig.bend(&crate::pose::Pose::default(), &crate::soft::Soft::default(), &cam);
        (rig, cam)
    }

    /// Of a duck that stands in the water nothing is drawn below that, and nothing of the lines on it either: each of them ends right there, and
    /// a little above it is what it was. While the duck only breathes, only what moves is drawn again. Under a quilt there is no line at all.
    #[test]
    fn a_line_ends_where_the_skin_does() {
        use crate::pose::Pose;
        use crate::raster::Raster;
        use crate::soft::Soft;
        let pen = Pen { wide: 0.05, colour: 0x2038E8, fresh: 1.0 };
        let still = |_: usize, _: Vec3| Vec2::ZERO;
        let blue = |p: &[u8; 4]| p[2] as i32 > p[0] as i32 + 60;
        for unit in [100.0, 200.0] {
            let (w, h) = ((3.4 * unit) as usize, (3.2 * unit) as usize);
            let (cam, y) = (Cam::new(1.7 * unit, 3.0 * unit, unit, crate::rig::TILT), 0.5);
            let (mut rig, mut other) = ((Rig::new(), Raster::new(w, h)), (Rig::new(), Raster::new(w, h)));
            rig.1.still = 0.0;
            rig.0.bend(&Pose::default(), &Soft::default(), &cam);
            // Up and down through the water, and along it.
            let dot = |p: Vec2| rig.0.dot(cam.at(p.extend(0.0))).expect("its belly");
            let ink = Ink::of(vec![(0..=60).map(|i| i as f32 / 60.0).map(|k| dot(vec2(-0.4 + 0.8 * k, 0.5 + 0.2 * (k * 5.0 * TAU).sin()))).collect(), (0..=20).map(|i| dot(vec2(-0.3 + 0.03 * i as f32, 0.505))).collect()]);
            let mut kept = vec![[0; 4]; w * h];
            for n in 0..41 {
                let pose = Pose { squash: 1.0 + 0.008 * (n as f32 * 0.2).sin(), ..Pose::default() };
                rig.0.bend(&pose, &Soft::default(), &cam);
                rig.0.above(y, &cam);
                ink.show(&mut rig.0, &cam, &pen, &still);
                rig.0.renew(&mut rig.1, &mut kept, &[], &pose, true, unit);
                assert!(n < 25 || rig.0.stride.is_some(), "{unit}, picture {n}: all of it is drawn anew");
                if n % 20 != 0 {
                    continue;
                }
                let mut whole = vec![[0; 4]; w * h];
                other.0.bend(&pose, &Soft::default(), &cam);
                ink.show(&mut other.0, &cam, &pen, &still);
                other.0.draw(&mut other.1, &mut whole, &pose, true, unit);
                let mut seen = [0; 2];
                for (i, (now, all)) in kept.iter().zip(&whole).enumerate().filter(|(_, p)| blue(p.1) || blue(p.0)) {
                    let at = vec2((i % w) as f32 + 0.5, (i / w) as f32 + 0.5);
                    let high = (other.0.stands(&other.0.dot(at).expect("its skin"), &cam).0.y - y) * unit;
                    seen[(high > 0.0) as usize] += 1;
                    let same = (0..4).all(|c| now[c].abs_diff(all[c]) < 12);
                    // (By so much it may be narrower there: less than it is wide.)
                    assert!(same || high < pen.wide * unit, "{unit}, picture {n}: {high:.1} pixels above the water {now:?}, and without any water {all:?}");
                    assert!(!blue(now) || high > -2.0, "{unit}, picture {n}: {high:.1} pixels above the water {now:?}");
                }
                assert!(seen.iter().all(|n| *n as f32 > 0.05 * unit * unit), "{unit}: {seen:?} pixels of lines below and above the water");
            }
            rig.0.bend(&Pose::default(), &Soft::default(), &cam);
            rig.0.veil(&std::rc::Rc::from([0u32; 0]));
            ink.show(&mut rig.0, &cam, &pen, &still);
            let mut bed = vec![[0; 4]; w * h];
            rig.0.draw(&mut rig.1, &mut bed, &Pose::default(), true, unit);
            assert!(!bed.iter().any(blue), "{unit}: a line without any skin");
        }
    }

    /// The print of a stamp is as large everywhere, lies on the skin, and has its head where one looks for it.
    #[test]
    fn a_print_is_a_print_wherever_it_lands() {
        let (rig, _) = standing();
        for (name, spot) in [("forehead", Spot::FOREHEAD), ("belly", Spot::BELLY), ("foot", Spot::FEET[0]), ("other foot", Spot::FEET[1]), ("sole", Spot::SOLES[1])] {
            for askew in [-0.14, 0.0, 0.14] {
                let ink = Ink::stamp(&rig, &spot, askew);
                assert_eq!(ink.lines(), 11, "{name}: a frame and ten strokes");
                let mid = rig.lies(&rig.near(spot.part, spot.at));
                let right = spot.up.cross(spot.out);
                let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
                for d in ink.lines.iter().flatten() {
                    let by = rig.lies(d) - mid;
                    let on = Vec2::from_angle(-askew).rotate(vec2(by.dot(right), by.dot(spot.up)));
                    assert!(by.dot(spot.out).abs() < 0.075, "{name}: {:.3} off the plane", by.dot(spot.out));
                    (low, high) = (low.min(on), high.max(on));
                }
                let size = high - low + STAMP.wide;
                // (A foot is hardly wider than that: there the frame bends down at its sides.)
                assert!((0.85..1.25).contains(&(size.x / PRINT)) && (0.85..1.10).contains(&(size.y / PRINT)), "{name}: {size}");
                // The first stroke of the word is at its upper left, the last one along its lower edge.
                let at = |l: usize, d: usize| { let by = rig.lies(&ink.lines[l][d]) - mid; vec2(by.dot(right), by.dot(spot.up)) };
                assert!(at(1, 0).x < 0.0 && at(1, 0).y > 0.03 && at(10, 0).y < -0.03, "{name}: {} {}", at(1, 0), at(10, 0));
            }
        }
    }

    /// Whoever looks for the mouth of a face finds this one: the lowest line, at least twice as wide as it is high.
    #[test]
    fn its_smile_has_a_mouth() {
        let (rig, cam) = standing();
        let ink = Ink::smile(&rig);
        assert_eq!(ink.lines(), 3);
        let of = |l: &Vec<Dot>| {
            let at: Vec<Vec2> = l.iter().map(|d| cam.stage(cam.at(rig.stands(d, &cam).0))).collect();
            let (low, high) = at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
            (at.iter().map(|p| p.y).sum::<f32>() / at.len() as f32, high - low, at)
        };
        let [left, right, mouth] = [0, 1, 2].map(|i| of(&ink.lines[i]));
        assert!(mouth.2.len() >= 3 && mouth.1.x > 2.0 * mouth.1.y && mouth.0 < left.0 - 0.1 && mouth.0 < right.0 - 0.1);
        assert!((left.0 - right.0).abs() < 0.01 && (left.2[0].x + right.2[0].x).abs() < 0.06);
        // It smiles: its corners are higher than its middle, and it bends evenly.
        let m = &mouth.2;
        assert!(m[0].y > m[m.len() / 2].y + 0.05 && m[m.len() - 1].y > m[m.len() / 2].y + 0.05);
        let turns: Vec<f32> = m.windows(3).map(|w| (w[1] - w[0]).angle_to(w[2] - w[1])).collect();
        assert!(turns.iter().all(|t| (-0.22..0.32).contains(t)), "it has kinks: {turns:.2?}");
    }

    /// It pales and is rubbed out as what people draw.
    #[test]
    fn a_print_can_be_rubbed_out() {
        let (rig, _) = standing();
        let paper = Paper::default();
        let (ink, rubs) = (paper.ink.clone(), paper.rubs.clone());
        *ink.borrow_mut() = Ink::stamp(&rig, &Spot::BELLY, 0.1);
        *rubs.borrow_mut() = true;
        let mut s = Scene::new(Box::new(paper));
        s.go(0.3);
        assert!(ink.borrow().dots() > 60);
        draws(&mut s, |k| Vec2::new(0.4 * (k * 12.0).sin(), 0.42 + 0.2 * (k - 0.5)), 1.0);
        assert_eq!(ink.borrow().dots(), 0);
    }

    /// People put the stamp down where they like: on its skin and its feet it prints, on its beak and its wings it does not.
    #[test]
    fn it_prints_where_people_press() {
        let (rig, cam) = standing();
        let skin = Skin { rig: &rig, cam };
        let on = |x: f32, y: f32| Spot::under(&skin, Vec2::new(x, y));
        let belly = on(0.05, 0.50).expect("on its belly");
        assert!(belly.part == Part::Skin && belly.out.z > 0.8 && belly.up.y > 0.8);
        assert!(belly.pen().colour == STAMP.colour && Ink::stamp(&rig, &belly, 0.0).lines() == 11);
        let foot = on(0.28, 0.06).expect("on its foot");
        assert!(foot.part == Part::FootL && foot.pen().colour == STAMP_ON_FEET.colour);
        assert!(on(0.0, 1.02).is_none(), "on its beak");
        assert!(on(1.4, 0.6).is_none(), "beside it");
    }
}
