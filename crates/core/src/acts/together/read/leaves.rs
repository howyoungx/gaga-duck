//! The leaves of the book, and the hand that turns them: a click on a half of it, a corner drawn over, the wheel, a finger that wipes
//! across. Each leaf is lifted, and from halfway on it falls by itself: then the hand has nothing to hold any more.
use crate::acts::{Ctx, Touch};
use crate::util::{glide, smooth};
use glam::Vec2;

/// At most so many.
pub const MOST: usize = 8;
/// How fast a leaf sets out (whole ways a second), and how much faster it gets: it is over in 0.35 s, and lands with a clap.
const SETS: f32 = 1.6;
const FALLS: f32 = 7.2;
/// Seconds from one page to the next: however fast somebody clicks, each of them is seen.
const APART: f32 = 0.15;
/// Drawn so far (duck units) a leaf stands upright, and goes over by itself.
const DRAWN: f32 = 0.42;
/// Moved no further than so many pixels (at 100%): that was a click.
const STILL: f32 = 7.0;
/// From here on what is on the next page has been seen.
const SEEN: f32 = 0.30;
/// Notches closer together than this are one flick of the wheel. Who goes on notch by notch without a rest gets a page this often.
const REST: f32 = 0.15;
const NOTCH: f32 = 0.45;

#[derive(Clone, Copy)]
struct Held {
    /// Where they have pressed; and from where on they draw at the leaf they have now.
    from: Vec2,
    at: Vec2,
    far: bool,
    /// That one has gone over, to this side: their hand is empty until it comes back for it.
    gone: f32,
}

#[derive(Default)]
pub struct Leaves {
    /// So many there are; so many of them are to lie on the left.
    n: usize,
    goal: usize,
    /// How far each of them has gone over: 0 it lies on the right, 1 on the left; and how fast it goes.
    p: [f32; MOST],
    v: [f32; MOST],
    held: Option<Held>,
    /// Seconds since the last one set out. Somebody has clicked before the next one could go: it does as soon as it can.
    since: f32,
    next: f32,
    /// Seconds since the wheel was turned; what is left of that turn; how large its last bit was; and it has had its page.
    rolled: f32,
    roll: f32,
    bit: f32,
    spent: bool,
    /// The lower corner is bent up so far, and to where it goes.
    pub lift: f32,
    lifts: f32,
    /// In this step: one has set out, 1 to the left, -1 back; one has landed there; they have pressed or wiped.
    pub went: f32,
    pub fell: f32,
    pub hand: bool,
}

impl Leaves {
    pub fn new(n: usize) -> Self {
        Leaves { n: n.min(MOST), since: 9.0, rolled: 9.0, ..Leaves::default() }
    }
    /// They turn the wheel, or have just done so. A flick of it has many notches, and the last of them come when the last page is over:
    /// they are for the book as well, and do not push away what lies behind it.
    pub fn rolls(&self) -> bool {
        self.rolled < 0.5
    }
    /// In every step, before anything asks: their hand. `reach`: is this place of the stage on the book? Returns which way they want to
    /// turn a page now: 1 on, -1 back, 0 not at all.
    #[optimize(size)]
    pub fn hand(&mut self, c: &Ctx, reach: &dyn Fn(Vec2) -> bool) -> f32 {
        self.hand = false;
        self.rolled += c.dt;
        let mut want = 0.0;
        for t in c.touches {
            match *t {
                Touch::Down(p) if reach(p) => (self.held, self.hand) = (Some(Held { from: p, at: p, far: false, gone: 0.0 }), true),
                Touch::Move(p) => {
                    if let Some(h) = &mut self.held {
                        h.at = p;
                        h.far |= p.distance(h.from) > STILL * c.area.scale / c.unit;
                        self.hand = true;
                        let by = h.from.x - p.x;
                        if by * h.gone > 0.0 {
                            h.from.x = p.x;
                        } else if by.abs() > DRAWN {
                            (h.from.x, h.gone, want) = (p.x, by.signum(), by.signum());
                        }
                    }
                }
                Touch::Up(_) => {
                    if let Some(h) = self.held.take() {
                        self.hand = true;
                        let by = h.from.x - h.at.x;
                        want = if !h.far { if h.at.x >= 0.0 { 1.0 } else { -1.0 } } else if by.abs() > 0.45 * DRAWN && by * h.gone <= 0.0 { by.signum() } else { 0.0 };
                    }
                }
                Touch::Roll(p, by) => {
                    let (before, last) = (std::mem::replace(&mut self.rolled, 0.0), std::mem::replace(&mut self.bit, by.abs()));
                    // One flick turns one page, however many notches it has, and however long a touchpad lets it run out. The next one
                    // begins after a rest; or its first bit is larger again; or somebody goes on and on, notch by notch.
                    let anew = before > REST || self.since > NOTCH && (by.abs() >= 0.5 || by.abs() > 2.0 * last);
                    if anew || self.roll * -by < 0.0 {
                        (self.roll, self.spent) = (0.0, self.spent && !anew);
                    }
                    if reach(p) {
                        self.hand = true;
                        // (A touchpad turns by many small bits.) Down is on, as on every page.
                        self.roll -= by;
                        if self.roll.abs() >= 0.95 && !self.spent {
                            (want, self.spent) = (self.roll.signum(), true);
                        }
                    }
                }
                _ => {}
            }
        }
        if want == 0.0 && self.since >= APART { std::mem::take(&mut self.next) } else { want }
    }
    /// One more goes over, or comes back. False: there is none, or the last one has only just set out.
    #[optimize(size)]
    pub fn turn(&mut self, way: f32) -> bool {
        let goal = self.goal as f32 + way;
        if self.since < APART {
            self.next = way;
            return false;
        }
        if !(0.0..=self.n as f32).contains(&goal) {
            return false;
        }
        let k = if way > 0.0 { self.goal } else { self.goal - 1 };
        (self.goal, self.since, self.went) = (goal as usize, 0.0, way);
        self.v[k] = SETS * way;
        true
    }
    /// How far this one has gone over.
    pub fn over(&self, i: usize) -> f32 {
        self.p[i]
    }
    /// They go on. Afterwards `went` and `fell` tell what has happened; whoever reads them sets them back with `news`.
    #[optimize(size)]
    pub fn step(&mut self, dt: f32) {
        self.since += dt;
        let drawn = self.held.filter(|h| h.far).map_or(0.0, |h| ((h.from.x - h.at.x) / DRAWN).clamp(-1.0, 1.0));
        for i in 0..self.n {
            let way: f32 = if i < self.goal { 1.0 } else { -1.0 };
            let end = way.max(0.0);
            // The one they have between their fingers goes where those go.
            let mine = drawn > 0.0 && i == self.goal || drawn < 0.0 && i + 1 == self.goal;
            if mine {
                let to = if drawn > 0.0 { 0.5 * drawn } else { 1.0 + 0.5 * drawn };
                glide(&mut self.p[i], to, 0.02, dt);
                self.v[i] = 0.0;
                continue;
            }
            if self.p[i] == end {
                continue;
            }
            // (Turned round in the air it does not have to come to rest first.)
            self.v[i] = if self.v[i] * way < SETS { SETS * way } else { self.v[i] };
            self.p[i] += (self.v[i] + 0.5 * FALLS * way * dt) * dt;
            self.v[i] += FALLS * way * dt;
            if (self.p[i] - end) * way >= 0.0 {
                (self.p[i], self.v[i], self.fell) = (end, 0.0, way);
            }
        }
        let near = if self.held.is_some() { 0.7 } else { self.lifts };
        glide(&mut self.lift, near, 0.045, dt);
    }
    /// The corner is bent up so far, and stays like that until somebody asks for something else.
    pub fn bend(&mut self, k: f32) {
        self.lifts = k;
    }
    /// What has happened since somebody last asked: one has set out; one has landed.
    pub fn news(&mut self) -> [f32; 2] {
        [std::mem::take(&mut self.went), std::mem::take(&mut self.fell)]
    }
    /// The page that is open: so many leaves are, or will soon be, on the left.
    pub fn page(&self) -> usize {
        (0..self.n).filter(|&i| if i < self.goal { self.p[i] > SEEN } else { self.p[i] > 1.0 - SEEN }).count()
    }
    pub fn goal(&self) -> usize {
        self.goal
    }
    /// All of them lie still.
    pub fn rest(&self) -> bool {
        (0..self.n).all(|i| self.p[i] == if i < self.goal { 1.0 } else { 0.0 })
    }
    /// Those that are in the air: which, and how far each has gone over.
    pub fn flying(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        (0..self.n).map(|i| (i, self.p[i])).filter(|q| q.1 > 0.0 && q.1 < 1.0)
    }
    /// So many lie on the left; the first one that lies on the right. In between they fly.
    pub fn lie(&self) -> [usize; 2] {
        [(0..self.n).take_while(|&i| self.p[i] >= 1.0).count(), self.n - (0..self.n).rev().take_while(|&i| self.p[i] <= 0.0).count()]
    }
    /// What they hold is taken from them.
    pub fn drop(&mut self) {
        self.held = None;
    }
    /// One leaf is blown up a little way, and falls back. (The last bit of that it falls by itself: so it claps down once.)
    #[optimize(size)]
    pub fn blown(&mut self, k: f32) {
        let up = 0.42 * smooth(0.0, 1.0, k);
        if self.goal < self.n && up > 0.02 {
            (self.p[self.goal], self.v[self.goal]) = (up, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goes(l: &mut Leaves, secs: f32, fps: f32) {
        for _ in 0..(secs * fps).round() as usize {
            l.step(1.0 / fps);
        }
    }

    /// One takes a third of a second, whatever the pictures a second; and of what is on the next page something is seen much sooner.
    #[test]
    fn a_leaf_goes_over_in_a_third_of_a_second() {
        for fps in [240.0, 60.0, 30.0, 20.0] {
            let mut l = Leaves::new(6);
            assert!(!l.turn(-1.0) && l.turn(1.0) && !l.turn(1.0), "one after the other");
            let (mut t, mut seen, mut last) = (0.0, 0.0, 0.0);
            while !l.rest() {
                l.step(1.0 / fps);
                t += 1.0 / fps;
                assert!(l.p[0] >= last && t < 1.0);
                last = l.p[0];
                if l.page() == 1 && seen == 0.0 {
                    seen = t;
                }
            }
            assert!((0.33..=0.40).contains(&t) && seen < 0.21, "{t} {seen} at {fps}");
            assert_eq!(l.news(), [1.0, 1.0]);
            assert_eq!(l.news(), [0.0, 0.0]);
        }
    }

    /// Turned back in the middle of its way it comes back from there, and the page before it counts again at once.
    #[test]
    fn it_is_turned_round_in_the_air() {
        let mut l = Leaves::new(6);
        l.turn(1.0);
        goes(&mut l, 0.2, 60.0);
        assert_eq!(l.page(), 1);
        assert!(l.turn(-1.0) && l.page() == 0 && !l.rest());
        goes(&mut l, 0.3, 60.0);
        assert!(l.rest() && l.page() == 0);
    }

    /// Two that set out one after the other never go through each other.
    #[test]
    fn they_stay_in_their_order() {
        let mut l = Leaves::new(6);
        let mut n = 0;
        for i in 0..400 {
            if i % 11 == 0 {
                n += l.turn(if i % 90 < 60 { 1.0 } else { -1.0 }) as u32;
            }
            l.step(1.0 / 60.0);
            assert!(l.p.windows(2).all(|w| w[0] >= w[1]), "{:?}", l.p);
        }
        assert!(n > 20);
    }
}
