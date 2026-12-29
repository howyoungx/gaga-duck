//! The rules of catching: what falls, when and where; how it runs about below; what it gets hold of. No picture and no
//! sound in here, and nothing left to chance but the seed. Inside, time goes by in equal small steps: the frame rate
//! changes nothing.
//!
//! Lengths are duck units, y up, the ground is at 0. Times are seconds since the game began.
use crate::util::{lerp, smooth, Rng};
use glam::Vec2;

/// How tall the duck is: the measure of what is near and what is fast.
pub const H: f32 = 1.95;
/// A whole game, and the rain of good things at its end.
pub const LEN: f32 = 40.0;
pub const RAIN: f32 = 5.0;

/// From one to the next, and from where it turns round down to the beak: at the start, and just before the rain.
const GAP: [f32; 2] = [1.25, 0.62];
const FALL: [f32; 2] = [1.5, 1.0];
const RAIN_GAP: f32 = 0.38;
const RAIN_DROPS: usize = 12;
/// The first one is at the beak by then.
const FIRST: f32 = 2.0;
/// It runs so fast at most; it follows the hand like a spring that never swings past (radians a second).
pub const RUN: f32 = 3.0 * H;
const HASTE: f32 = 11.0;
/// Two in a row are never further apart than this much of the way it could run meanwhile: all can be had.
const FAIR: f32 = 0.65;
/// It gets what is so far beside and above its beak; from so far things come a little towards it.
const WIDE: f32 = 0.26 * H;
const HIGH: f32 = 0.12 * H;
const NEAR: f32 = 0.45 * H;
const BEND: f32 = 0.3;
/// Where things lie on the ground.
pub const FLOOR: f32 = 0.15;

/// After a hot pepper it runs so much faster, from the first to the second moment after the bite.
const HOT: f32 = 1.4;
pub const FIRE: [f32; 2] = [0.5, 3.5];
/// After bubble gum: it begins to blow; its feet leave the ground; it is up; pop.
pub const GUM: [f32; 4] = [0.55, 1.0, 1.7, 3.2];
const UP: f32 = 0.95;
/// How big the bubble gets.
const BUBBLE: f32 = 0.56;
/// How it falls when the bubble has burst.
pub const G: f32 = 14.0;
/// A hop, for those who press: how long, how high.
const HOP: [f32; 2] = [0.44, 0.5];
/// What has hit its head is in the air again for so long, and flies so high, before it comes down into the beak.
const KNOCK: [f32; 2] = [0.62, 0.8];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// One of props/food.rs.
    Food(u8),
    Pepper,
    Gum,
}

/// Something on its way down.
#[derive(Clone, Copy, Debug)]
pub struct Drop {
    pub id: u32,
    pub what: What,
    /// When it begins to fall, up there, when it comes past the beak, and where that will be.
    pub born: f32,
    pub due: f32,
    pub x: f32,
    /// How far it sails to and fro on its way.
    pub sway: f32,
    /// Where it is now.
    pub at: Vec2,
    /// Aimed at the head of a duck that stands still.
    knock: bool,
    way: Way,
}

impl Drop {
    /// It got past the beak: only the ground is left for it.
    pub fn past(&self) -> bool {
        self.way == Way::Past
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Down,
    /// Too late for it.
    Past,
    /// Bounced off its head, then and there.
    Up(f32, Vec2),
}

/// How it got hold of something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Beak,
    /// Off its own head first.
    Head,
    /// It sticks to the bubble.
    Bubble,
}

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    /// The last seconds begin, in which it pours.
    Rain,
    Caught(Drop, How),
    Knock(Drop),
    Missed(Drop),
    /// A missed one reaches the ground, that fast.
    Down(Drop, f32),
    /// The bubble bursts.
    Pop,
}

/// Runs after a hand.
#[derive(Clone, Copy, Debug, Default)]
pub struct Runner {
    pub x: f32,
    pub v: f32,
}

impl Runner {
    /// `most`: no faster than this. `haste`: how hard it tries. For steps of a few milliseconds.
    pub fn step(&mut self, aim: f32, most: f32, haste: f32, dt: f32) {
        self.v += ((aim - self.x) * haste * haste - self.v * 2.0 * haste) * dt;
        self.v = self.v.clamp(-most, most);
        self.x += self.v * dt;
    }
    /// For steps of any length.
    pub fn go(&mut self, aim: f32, most: f32, haste: f32, dt: f32) {
        let n = (dt / STEP).ceil().max(1.0);
        for _ in 0..n as usize {
            self.step(aim, most, haste, dt / n);
        }
    }
}

/// The room there is: how far to the side its beak gets, and how high things begin to fall, and beak and head are.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub reach: f32,
    pub top: f32,
    pub beak: f32,
    pub crown: f32,
}

impl Field {
    /// Where something is at the time `t` if nothing comes in between.
    pub fn way(&self, d: &Drop, t: f32) -> Vec2 {
        let s = (t - d.born) / (d.due - d.born);
        Vec2::new(d.x + d.sway * ((d.due - t) * 4.2).sin(), self.top - (self.top - self.beak) * fallen(s))
    }
    /// How fast it goes down as it begins to fall. (Not from nothing: it comes from below, and has just turned round.)
    pub fn fast(&self, d: &Drop) -> f32 {
        (self.top - self.beak) * 2.0 / (3.0 * (d.due - d.born))
    }
}

/// A binary fraction: sums of it are exact.
const STEP: f32 = 1.0 / 256.0;

pub struct Game {
    pub field: Field,
    pub t: f32,
    /// Its beak.
    pub duck: Runner,
    pub caught: u32,
    pub missed: u32,
    /// In the air now.
    pub drops: Vec<Drop>,
    /// What has happened; whoever shows the game takes it out.
    pub ev: Vec<Ev>,
    plan: Vec<Drop>,
    next: usize,
    steps: u32,
    /// Time that has not filled a whole step yet, and where the hand was then.
    left: f64,
    hand: f32,
    hop: f32,
    hot: f32,
    gum: f32,
    knocks: u32,
    pours: bool,
}

/// Long ago.
const NEVER: f32 = -99.0;

impl Game {
    pub fn new(seed: u32, field: Field, x: f32) -> Self {
        let plan = plan(&mut Rng::new(seed as u64), &field, x);
        Game {
            field,
            t: 0.0,
            duck: Runner { x, v: 0.0 },
            caught: 0,
            missed: 0,
            drops: Vec::new(),
            ev: Vec::new(),
            plan,
            next: 0,
            steps: 0,
            left: 0.0,
            hand: x,
            hop: NEVER,
            hot: NEVER,
            gum: NEVER,
            knocks: 0,
            pours: false,
        }
    }

    /// Nothing more to come, and nothing left in the air: what it has missed at last has reached the ground, too.
    pub fn over(&self) -> bool {
        self.next == self.plan.len() && self.drops.is_empty() && self.gum() > GUM[3] + 0.5
    }
    /// Now it begins, and it runs from here: it may have moved since this was dealt.
    pub fn begins(&mut self, duck: Runner) {
        (self.duck, self.hand) = (duck, duck.x);
    }
    /// What will fall next: all that begins to in less than so many seconds.
    pub fn coming(&self, before: f32) -> impl Iterator<Item = &Drop> {
        let t = self.t;
        self.plan[self.next..].iter().take_while(move |d| d.born - before <= t)
    }
    /// Where something is now, or will be in so many seconds, if the duck leaves it alone.
    pub fn later(&self, d: &Drop, secs: f32) -> Vec2 {
        match d.way {
            _ if secs <= 0.0 => d.at,
            Way::Up(from, at) => self.knocked(at, (self.t + secs - from) / KNOCK[0], self.runs(self.hand, secs)),
            _ => self.field.way(d, self.t + secs) + d.at - self.field.way(d, self.t),
        }
    }
    /// What has hit its head there is up in the air again, so much of the time (0 to 1), and comes down into its beak, which is at `beak`.
    fn knocked(&self, from: Vec2, u: f32, beak: f32) -> Vec2 {
        let u = u.min(1.0);
        Vec2::new(lerp(from.x, beak, smooth(0.0, 1.0, u)), lerp(from.y, self.beak().y, u) + 4.0 * KNOCK[1] * u * (1.0 - u))
    }
    /// Where its beak will be in so many seconds if the hand stays there.
    pub fn runs(&self, hand: f32, secs: f32) -> f32 {
        let (mut duck, (most, haste)) = (self.duck, self.legs());
        duck.go(hand.clamp(-self.field.reach, self.field.reach), most, haste, secs);
        duck.x
    }
    /// How fast it can run, and how hard it tries. Under a bubble it drifts more than it runs.
    fn legs(&self) -> (f32, f32) {
        match () {
            _ if (GUM[1]..GUM[3]).contains(&self.gum()) => (RUN * 0.7, HASTE * 0.6),
            _ if (FIRE[0]..FIRE[1]).contains(&self.hot()) => (RUN * HOT, HASTE * HOT),
            _ => (RUN, HASTE),
        }
    }
    /// It pours, or is just about to.
    pub fn rain(&self) -> bool {
        self.pours
    }
    /// Seconds since it bit into the pepper, and since it got the gum.
    pub fn hot(&self) -> f32 {
        self.t - self.hot
    }
    pub fn gum(&self) -> f32 {
        self.t - self.gum
    }
    /// Seconds since it was last pressed to hop.
    fn hopped(&self) -> f32 {
        self.t - self.hop
    }

    /// How far its feet are off the ground.
    pub fn lift(&self) -> f32 {
        let g = self.gum();
        if (0.0..GUM[3] + 1.0).contains(&g) {
            let up = UP.min(self.field.top - self.field.beak - 1.6).max(0.3);
            let sway = 0.06 * ((g - GUM[2]) * 3.4).sin() * smooth(GUM[2], GUM[2] + 0.4, g);
            return if g < GUM[3] {
                up * smooth(GUM[1], GUM[2], g) + sway
            } else {
                (up - 0.5 * G * (g - GUM[3]).powi(2)).max(0.0)
            };
        }
        let u = self.hopped() / HOP[0];
        if (0.0..1.0).contains(&u) { 4.0 * HOP[1] * u * (1.0 - u) } else { 0.0 }
    }
    pub fn beak(&self) -> Vec2 {
        Vec2::new(self.duck.x, self.field.beak + self.lift())
    }
    /// The bubble: its middle and how big it is.
    pub fn bubble(&self) -> Option<(Vec2, f32)> {
        self.blown(0.0, self.duck.x)
    }
    /// The same in so many seconds, if its beak is there by then. (Once it is there it stays: what sticks to it hangs there for a while
    /// even when it has burst.)
    pub fn blown(&self, secs: f32, beak: f32) -> Option<(Vec2, f32)> {
        let g = self.gum() + secs;
        if g < GUM[0] || self.gum() >= GUM[3] {
            return None;
        }
        let r = BUBBLE * smooth(GUM[0], GUM[1] + 0.25, g).max(0.12);
        Some((Vec2::new(beak, self.beak().y + r * 0.92), r))
    }

    /// The one that will be at its beak first, and in how many seconds.
    pub fn first(&self) -> Option<(&Drop, f32)> {
        self.drops.iter().filter(|d| d.way != Way::Past).map(|d| (d, self.eta(d))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// The one to run for. (What has hit its head finds the beak by itself.)
    pub fn goal(&self) -> Option<&Drop> {
        self.drops.iter().find(|d| d.way == Way::Down)
    }
    fn eta(&self, d: &Drop) -> f32 {
        match d.way {
            Way::Up(t, _) => t + KNOCK[0] - self.t,
            _ => {
                // When it comes within reach of the beak: `fallen` the other way round.
                let q = 1.0 - HIGH / (self.field.top - self.field.beak);
                d.born + (d.due - d.born) * ((1.0 + 3.0 * q).sqrt() - 1.0) - self.t
            }
        }
    }

    /// Pressed: it hops, if its feet are on the ground.
    pub fn press(&mut self) -> bool {
        let free = self.lift() <= 0.0 && !(0.0..GUM[3]).contains(&self.gum());
        if free {
            self.hop = self.t;
        }
        free
    }

    /// Time goes on; meanwhile the hand has gone, evenly, to `hand`.
    pub fn advance(&mut self, dt: f32, hand: f32) {
        let (from, dt) = (self.hand, dt as f64);
        let mut at = -self.left;
        self.left += dt;
        while self.left >= STEP as f64 {
            self.left -= STEP as f64;
            at += STEP as f64;
            self.step(from + (hand - from) * (at / dt) as f32);
        }
        self.hand = hand;
    }

    fn step(&mut self, hand: f32) {
        self.steps += 1;
        self.t = self.steps as f32 * STEP;
        let (t, f) = (self.t, self.field);
        let hot = (FIRE[0]..FIRE[1]).contains(&self.hot());
        let (most, haste) = self.legs();
        self.duck.step(hand.clamp(-f.reach, f.reach), most, haste, STEP);
        if (0.0..STEP).contains(&(self.gum() - GUM[3])) {
            self.ev.push(Ev::Pop);
        }
        if !self.pours && t > LEN - RAIN - 0.9 {
            self.pours = true;
            self.ev.push(Ev::Rain);
        }
        while self.next < self.plan.len() && self.plan[self.next].born <= t {
            self.drops.push(self.plan[self.next]);
            self.next += 1;
        }
        let (beak, bubble, lift) = (self.beak(), self.bubble(), self.lift());
        let still = self.duck.v.abs() < 1.6 && lift <= 0.0 && !hot && bubble.is_none();
        let mut drops = std::mem::take(&mut self.drops);
        drops.retain_mut(|d| {
            if let Way::Up(t0, from) = d.way {
                let u = (t - t0) / KNOCK[0];
                d.at = self.knocked(from, u, beak.x);
                if u >= 1.0 {
                    self.got(*d, How::Head);
                }
                return u < 1.0;
            }
            let s = (t - d.born) / (d.due - d.born);
            let straight = f.way(d, t);
            let off = beak - straight;
            d.at = Vec2::new(straight.x + BEND * off.x * smooth(NEAR, NEAR * 0.5, off.length()), straight.y);
            if d.way == Way::Past {
                if d.at.y <= FLOOR {
                    d.at.y = FLOOR;
                    self.ev.push(Ev::Down(*d, (f.top - f.beak) * (2.0 + 2.0 * s) / (3.0 * (d.due - d.born))));
                }
                return d.at.y > FLOOR;
            }
            if let Some((mid, r)) = bubble {
                if r > 0.2 && d.at.distance(mid) < r + 0.1 {
                    self.got(*d, How::Bubble);
                    return false;
                }
            }
            let off = beak - d.at;
            if d.knock && self.knocks < 2 && still && d.at.y <= f.crown && off.x.abs() < WIDE * 0.7 {
                self.knocks += 1;
                d.way = Way::Up(t, d.at);
                self.ev.push(Ev::Knock(*d));
            } else if off.x.abs() <= WIDE && off.y.abs() <= HIGH {
                self.got(*d, How::Beak);
                return false;
            } else if off.y > HIGH {
                self.missed += 1;
                d.way = Way::Past;
                self.ev.push(Ev::Missed(*d));
            }
            true
        });
        self.drops = drops;
    }

    fn got(&mut self, d: Drop, how: How) {
        self.caught += 1;
        match d.what {
            What::Pepper => self.hot = self.t,
            What::Gum => self.gum = self.t,
            What::Food(_) => {}
        }
        self.ev.push(Ev::Caught(d, how));
    }
}

/// How much of the way down to the beak lies behind it after `s` of the time: it gets twice as fast.
fn fallen(s: f32) -> f32 {
    (2.0 * s + s * s) / 3.0
}

/// All that will fall in this game, in order.
fn plan(r: &mut Rng, f: &Field, x: f32) -> Vec<Drop> {
    let pours = LEN - RAIN;
    let mut o: Vec<Drop> = Vec::new();
    let mut bag: Vec<u8> = Vec::new();
    let mut add = |r: &mut Rng, due: f32, fall: f32, x: f32| {
        if bag.is_empty() {
            let last = o.last().map(|d| d.what);
            bag = (0..crate::props::food::NAMES.len() as u8).collect();
            for k in (1..bag.len()).rev() {
                bag.swap(k, r.below(k + 1));
            }
            // Never the same twice in a row; the next one is taken from the end.
            if bag.last().map(|&k| What::Food(k)) == last {
                bag.rotate_left(1);
            }
        }
        let what = What::Food(bag.pop().unwrap_or(0));
        o.push(Drop {
            id: o.len() as u32,
            what,
            born: due - fall,
            due,
            x,
            sway: r.sign() * r.range(0.04, 0.16),
            at: Vec2::new(x, f.top),
            knock: false,
            way: Way::Down,
        });
    };
    // Not just anywhere: a few in a row belong together, so that there is a way to run.
    let (mut due, mut x) = (FIRST, (x + r.sign() * f.reach.min(1.0)).clamp(-f.reach, f.reach));
    let (mut kind, mut left, mut dir) = (0, 0, r.sign());
    while due < pours + 0.1 {
        let k = due / pours;
        add(r, due, lerp(FALL[0], FALL[1], k), x);
        let gap = GAP[0] * (GAP[1] / GAP[0]).powf(k);
        let far = FAIR * RUN * gap;
        if left == 0 {
            kind = (kind + 1 + r.below(3)) % 4;
            left = 3 + r.below(3);
        }
        left -= 1;
        let step = match kind {
            // On and on the same way.
            0 => dir * r.range(0.35, 0.6),
            // To and fro.
            1 => {
                dir = -dir;
                dir * r.range(0.45, 0.9)
            }
            // One after the other into the same beak.
            2 => r.range(-0.14, 0.14),
            _ => r.range(-1.0, 1.0),
        } * far.min(f.reach * 1.7);
        if (x + step).abs() > f.reach {
            dir = -dir;
            x = (x - step).clamp(-f.reach, f.reach);
        } else {
            x += step;
        }
        due += gap;
    }
    // The rain sweeps over the stage and back: run along with it.
    dir = if x > 0.0 { -1.0 } else { 1.0 };
    let step = (FAIR * RUN * RAIN_GAP).min(f.reach * 0.7);
    for i in 0..RAIN_DROPS {
        let due = LEN - RAIN_GAP * (RAIN_DROPS - 1 - i) as f32;
        add(r, due, FALL[1], x);
        let d = dir * step * r.range(0.7, 1.0);
        if (x + d).abs() > f.reach {
            dir = -dir;
            x = (x - d).clamp(-f.reach, f.reach);
        } else {
            x += d;
        }
    }
    // A pepper and some gum, far from each other and from the rain; now and then one of them stays away.
    let near = |o: &[Drop], t: f32| (0..o.len()).min_by(|&a, &b| (o[a].due - t).abs().total_cmp(&(o[b].due - t).abs())).unwrap_or(0);
    let times = [r.range(8.0, 14.0), r.range(20.0, 27.0)];
    let first = r.chance(0.5) as usize;
    let without = if r.chance(0.25) { r.below(2) } else { 2 };
    let mut taken = [usize::MAX; 2];
    for (i, what) in [What::Pepper, What::Gum].into_iter().enumerate() {
        if i != without {
            taken[i] = near(&o, times[(i + first) % 2]);
            o[taken[i]].what = what;
        }
    }
    // A few are aimed at its head. It has to stand still for that: twice in a game at most.
    for t in [6.0, 16.5, 29.5] {
        let i = near(&o, t + r.range(-1.0, 1.0));
        if !taken.contains(&i) {
            o[i].knock = true;
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIELD: Field = Field { reach: 3.2, top: 3.6, beak: 1.45, crown: 2.0 };

    /// Plays a whole game. `hand`: where it is, a moment after what it has seen.
    fn game(seed: u32, field: Field, mut dt: impl FnMut(u32) -> f32, mut hand: impl FnMut(&Game) -> f32) -> (Game, Vec<(u32, bool)>) {
        let mut g = Game::new(seed, field, 0.0);
        let (mut log, mut i) = (Vec::new(), 0);
        while !g.over() {
            let h = hand(&g);
            g.advance(dt(i), h);
            i += 1;
            for e in g.ev.drain(..) {
                match e {
                    Ev::Caught(d, _) => log.push((d.id, true)),
                    Ev::Missed(d) => log.push((d.id, false)),
                    _ => {}
                }
            }
            assert!(g.t < LEN + 5.0, "seed {seed}: never ends");
        }
        (g, log)
    }
    fn goal(g: &Game) -> f32 {
        g.goal().map_or(g.duck.x, |d| d.x)
    }

    #[test]
    fn whoever_is_always_there_gets_them_all() {
        for seed in 0..400 {
            for reach in [3.2, 1.9, 1.0] {
                let (g, _) = game(seed, Field { reach, ..FIELD }, |_| 1.0 / 60.0, goal);
                assert_eq!(g.missed, 0, "seed {seed}, reach {reach}: {} of {}", g.missed, g.plan.len());
                assert_eq!(g.caught as usize, g.plan.len());
            }
        }
    }

    /// An ordinary hand: 200 ms behind with everything, never quite where it means to be, now and then elsewhere.
    fn ordinary(seed: u32) -> impl FnMut(&Game) -> f32 {
        let mut r = Rng::new(seed as u64 * 31 + 7);
        let mut seen: Vec<(f32, u32, f32)> = Vec::new();
        let (mut hand, mut last, mut off) = (0.0f32, u32::MAX, 0.0);
        move |g| {
            if let Some(d) = g.goal() {
                seen.push((g.t, d.id, d.x));
            }
            while seen.len() > 1 && seen[1].0 <= g.t - 0.2 {
                seen.remove(0);
            }
            if let Some(&(_, id, x)) = seen.first().filter(|s| s.0 <= g.t - 0.2) {
                if id != last {
                    last = id;
                    off = r.range(-0.3, 0.3) + if r.chance(0.06) { r.sign() * 1.2 } else { 0.0 };
                }
                // A hand needs its time, too.
                hand += (x + off - hand) * (1.0 - (-1.0f32 / 60.0 / 0.07).exp());
            }
            hand
        }
    }

    #[test]
    fn a_slow_hand_gets_three_out_of_four() {
        let (mut all, mut got, mut worst) = (0, 0, 1.0f32);
        for seed in 0..400 {
            let (g, _) = game(seed, FIELD, |_| 1.0 / 60.0, ordinary(seed));
            all += g.plan.len();
            got += g.caught as usize;
            worst = worst.min(g.caught as f32 / g.plan.len() as f32);
        }
        let share = got as f32 / all as f32;
        println!("an ordinary hand gets {:.1}% (worst game {:.1}%) of {:.1}", share * 100.0, worst * 100.0, all as f32 / 400.0);
        assert!(share > 0.75, "only {share}");
        assert!(share < 0.98, "no game at all: {share}");
    }

    #[test]
    fn the_frame_rate_changes_nothing() {
        // The hand turns every twentieth of a second and goes evenly in between.
        fn path(seed: u32, t: f32) -> f32 {
            let k = (t * 20.0 + 1e-3).floor();
            let at = |k: f32| ((k * 0.13 + seed as f32).sin() + (k * 0.071).cos()) * 1.8;
            lerp(at(k), at(k + 1.0), (t * 20.0 - k).max(0.0))
        }
        for seed in 0..40 {
            let mut first: Option<Vec<(u32, bool)>> = None;
            for fps in [240.0, 20.0, 60.0, 100.0, 140.0] {
                let mut t = 0.0f64;
                let (_, log) = game(seed, FIELD, |_| 1.0 / fps, |_| {
                    t += 1.0 / fps as f64;
                    path(seed, t as f32)
                });
                assert!(log.len() > 45);
                match &first {
                    None => first = Some(log),
                    Some(f) => assert_eq!(f, &log, "seed {seed} at {fps} frames a second"),
                }
            }
        }
    }

    #[test]
    fn stutters_do_no_harm() {
        let mut same = 0;
        for seed in 0..60 {
            let smooth_path = |t: f32| (t * 1.1 + seed as f32).sin() * 3.0;
            let play = |jitter: bool| {
                let (mut r, mut t, mut d) = (Rng::new(seed as u64), 0.0f64, 0.0f32);
                let step = std::cell::Cell::new(1.0f32 / 120.0);
                game(seed, FIELD, |_| step.get(), |_| {
                    d = if jitter { r.range(0.002, 0.05) } else { 1.0 / 120.0 };
                    step.set(d);
                    t += d as f64;
                    smooth_path(t as f32)
                }).1
            };
            let (a, b) = (play(false), play(true));
            assert_eq!(a.len(), b.len());
            same += a.iter().filter(|x| b.contains(x)).count() * 1000 / a.len();
        }
        assert!(same / 60 > 990, "{} of 1000 alike", same / 60);
    }

    #[test]
    fn what_falls_is_what_was_promised() {
        for seed in 0..300 {
            let p = plan(&mut Rng::new(seed), &FIELD, 0.0);
            assert!((46..=56).contains(&p.len()), "{} in a game", p.len());
            let count = |w: What| p.iter().filter(|d| d.what == w).count();
            assert!(count(What::Pepper) <= 1 && count(What::Gum) <= 1 && count(What::Pepper) + count(What::Gum) >= 1);
            assert!((p[p.len() - 1].due - LEN).abs() < 1e-3);
            for w in p.windows(2) {
                let gap = w[1].due - w[0].due;
                assert!((RAIN_GAP - 1e-3..=GAP[0] + 1e-3).contains(&gap), "seed {seed}: {gap}");
                assert!((w[1].x - w[0].x).abs() <= FAIR * RUN * gap + 1e-3, "seed {seed}: too far apart");
                assert!(w[1].x.abs() <= FIELD.reach && w[1].born > w[0].born - 0.2);
                assert!((0.99..=1.51).contains(&(w[1].due - w[1].born)));
            }
        }
    }

    #[test]
    fn surprises_are_no_punishment() {
        // Gum in its beak, a pepper in its throat, something on its head: whoever is there gets everything all the same.
        let (mut hot, mut gum, mut knock) = (0, 0, 0);
        for seed in 0..200 {
            let mut g = Game::new(seed, FIELD, 0.0);
            while !g.over() {
                let h = goal(&g);
                g.advance(1.0 / 60.0, h);
                for e in std::mem::take(&mut g.ev) {
                    match e {
                        Ev::Caught(d, how) => {
                            hot += (d.what == What::Pepper) as u32;
                            gum += (d.what == What::Gum) as u32;
                            assert!(how != How::Bubble || g.gum() < GUM[3] + 0.02);
                        }
                        Ev::Knock(_) => knock += 1,
                        Ev::Missed(d) => panic!("seed {seed}: missed {d:?}"),
                        _ => {}
                    }
                }
                assert!(g.duck.x.abs() <= FIELD.reach + 1e-3 && g.duck.v.abs() <= RUN * HOT + 1e-3);
                assert!((0.0..1.1).contains(&g.lift()));
            }
        }
        assert!(hot > 150 && gum > 150 && knock > 100, "{hot} peppers, {gum} gums, {knock} knocks in 200 games");
    }

    #[test]
    fn hopping_about_costs_nothing() {
        for seed in 0..60 {
            let (mut r, mut g) = (Rng::new(seed), Game::new(seed as u32, FIELD, 0.0));
            while !g.over() {
                if r.chance(0.05) {
                    g.press();
                }
                let h = goal(&g);
                g.advance(1.0 / 60.0, h);
            }
            assert_eq!(g.missed, 0, "seed {seed}");
        }
    }
}
