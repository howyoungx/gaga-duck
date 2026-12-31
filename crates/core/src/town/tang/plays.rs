//! One corn for all of them, and one long rope: what follows from the few numbers that the server has sent, the same on every screen.
//! Nobody is told who gets the corn, nor when the rope comes round: everybody knows.

/// From the first one that wants it, so long others may come running; and so long it takes to eat it, in milliseconds.
pub const RUN: f64 = 1600.0;
pub const EATS: f64 = 3200.0;
/// The last word of those who came running is so long on its way, at most.
pub const LATE: f64 = 350.0;

pub struct Corn {
    pub n: i32,
    pub at: [f32; 2],
    seed: u32,
    /// Since when it lies there, and since when they run for it.
    pub since: f64,
    pub first: f64,
    /// Who wants it, in the order in which the server has heard of it.
    pub who: Vec<usize>,
}

impl Corn {
    pub fn new(n: i32, at: [f32; 2], seed: u32, since: f64) -> Self {
        Corn { n, at, seed, since, first: 0.0, who: Vec::new() }
    }
    /// 0 it lies there, 1 they run for it and pull at it, 2 somebody has it, 3 it is gone.
    pub fn stage(&self, now: f64) -> u8 {
        let t = now - self.first;
        if self.who.is_empty() { 0 } else if t < RUN + LATE { 1 } else if t < RUN + LATE + EATS { 2 } else { 3 }
    }
    /// The neighbour in its box would like it, too, when there is but one who does.
    pub fn boxed(&self) -> bool {
        self.who.len() == 1
    }
    /// Who gets it: one of `who`, or the neighbour (None).
    pub fn wins(&self) -> Option<usize> {
        self.who.get(self.seed as usize % (self.who.len() + self.boxed() as usize).max(1)).copied()
    }
}

/// The rope gets faster, and after so many times round it has had enough itself.
pub const ROUNDS: i32 = 60;
/// How long a leap lasts, and how close to its beginning and its end the rope may come, in milliseconds.
pub const LEAP: f64 = 480.0;
const EDGE: f64 = 40.0;
/// Four of them and more: two of those turn it, and else the neighbour does and a post.
pub const TWO: usize = 4;

pub struct Rope {
    pub n: i32,
    /// When it begins to turn.
    pub from: f64,
    /// Who is at it, in the order in which they came.
    pub who: Vec<usize>,
    /// Somebody has tripped: who, at which time round, when.
    pub over: Option<(usize, i32, f64)>,
}

impl Rope {
    /// From the time before it to this one, in milliseconds.
    pub fn gap(k: i32) -> f64 {
        (1300.0 - 20.0 * k as f64).max(620.0)
    }
    /// When it comes under their feet for the kth time (from 1).
    pub fn beat(&self, k: i32) -> f64 {
        self.from + (1..=k).map(Self::gap).sum::<f64>()
    }
    /// How often it has done that by now; and how far it is on its way to the next time, 0 to 1.
    pub fn round(&self, now: f64) -> (i32, f32) {
        let (mut k, mut t) = (0, self.from);
        while k < ROUNDS && t + Self::gap(k + 1) <= now {
            k += 1;
            t += Self::gap(k);
        }
        (k, ((now - t) / Self::gap(k + 1)).clamp(0.0, 1.0) as f32)
    }
    pub fn turning(&self, now: f64) -> bool {
        self.over.is_none() && !self.who.is_empty() && now >= self.from && now < self.beat(ROUNDS)
    }
    /// 0: not at it; 1: turns it, on the right; 2: on the left; 3: leaps.
    pub fn role(&self, who: usize) -> u8 {
        match self.who.iter().position(|w| *w == who) {
            None => 0,
            Some(i) if self.who.len() >= TWO && i < 2 => 2 - i as u8,
            _ => 3,
        }
    }
    /// Has one that leapt at that time got over it?
    pub fn clears(leapt: f64, beat: f64) -> bool {
        (EDGE..=LEAP - EDGE).contains(&(beat - leapt))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rope_comes_when_all_expect_it() {
        let r = Rope { n: 1, from: 5000.0, who: vec![3], over: None };
        for k in 1..ROUNDS {
            assert_eq!(r.round(r.beat(k)).0, k);
            assert_eq!(r.round(r.beat(k + 1) - 1.0).0, k);
        }
        assert!(r.round(r.beat(7) + Rope::gap(8) * 0.5).1 > 0.49 && !r.turning(4999.0) && r.turning(5000.0));
        assert!(Rope::clears(1000.0, 1240.0) && !Rope::clears(1000.0, 1500.0) && !Rope::clears(1000.0, 1010.0));
        assert_eq!([0, 3].map(|w| r.role(w)), [0, 3]);
        let many = Rope { who: vec![4, 5, 6, 7], ..r };
        assert_eq!([4, 5, 6, 7].map(|w| many.role(w)), [2, 1, 3, 3]);
    }
    #[test]
    fn somebody_gets_the_corn() {
        for seed in 0..20 {
            let mut c = Corn::new(1, [0.0; 2], seed, 0.0);
            assert_eq!(c.stage(1e6), 0);
            (c.who, c.first) = (vec![7], 100.0);
            assert_eq!((c.stage(150.0), c.stage(100.0 + RUN + LATE), c.stage(1e6)), (1, 2, 3));
            assert_eq!(c.wins(), (seed % 2 == 0).then_some(7));
            c.who = vec![7, 2, 9];
            assert!(c.wins().is_some());
        }
    }
}
