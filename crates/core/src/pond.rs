//! While it is away at the reed pond: when it comes home, and what people can do to make it hurry. Only the rules;
//! the pictures are in acts/trip.rs. See docs/design.md, chapter 5.
use crate::lines::Say;
use crate::util::Rng;

/// The first trip is short, later ones are longer (seconds).
const FIRST: f64 = 30.0 * 60.0;
const LATER: f64 = 60.0 * 60.0;

/// What people can write to it, and what it writes back.
pub const LETTERS: [(&str, &str); 5] = [
    ("想你了", "我也想。想的时候就嘎一声。"),
    ("不急，慢慢回", "那我再看一会儿云。灯别关。"),
    ("对不起", "不用对不起。雨又不是你下的。"),
    ("今天有好吃的", "什么馅的？……我在收拾了。"),
    ("寄张白纸", "你寄了张白纸。我看懂了。"),
];

/// One trip. Times are unix seconds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trip {
    pub from: f64,
    pub until: f64,
    /// How long it was meant to take.
    pub total: f64,
    /// Calls so far, those it heard but did not follow, and the last one.
    pub calls: u8,
    pub missed: u8,
    pub called: f64,
    /// Letters so far; the last of them (its place in LETTERS), and when the answer is here (0: nothing to wait for).
    pub letters: u8,
    pub letter: u8,
    pub answer: f64,
    /// Something to eat was put out for it; a lamp was lit.
    pub snack: bool,
    pub lamp: bool,
    /// What has happened on the desktop meanwhile: `CARD` and the others below, added up.
    pub marks: u8,
}

/// People have read the postcard, the aunt's note, its last answer.
pub const CARD: u8 = 1;
pub const AUNT: u8 = 2;
pub const REPLY: u8 = 4;
/// Somebody has eaten from the plate.
pub const BITTEN: u8 = 8;

impl Trip {
    pub fn new(now: f64, first: bool) -> Self {
        let total = if first { FIRST } else { LATER };
        Trip { from: now, until: now + total, total, ..Trip::default() }
    }
    /// Seconds until it is home.
    pub fn left(&self, now: f64) -> f64 {
        (self.until - now).clamp(0.0, self.total)
    }
    /// How far it has come: 0 has just left, 1 is at the door.
    pub fn near(&self, now: f64) -> f64 {
        1.0 - self.left(now) / self.total.max(1.0)
    }
    /// The clock on the wall was set back: it does not stay away longer than it meant to.
    pub fn step(&mut self, now: f64) {
        if self.until > now + self.total {
            self.until = now + self.total;
            self.from = now;
            self.called = 0.0;
        }
        // What has happened does not lie ahead.
        self.from = self.from.min(now);
        self.called = self.called.min(now);
        self.answer = self.answer.min(self.until);
    }
    fn hurry(&mut self, part: f64) {
        self.until -= part * self.total;
    }

    /// Somebody calls it. Each call is heard; the nearer it is, and the more often it was called, the likelier it
    /// comes at once. Returns the answer; `late`: it is past its bedtime.
    pub fn call(&mut self, now: f64, late: bool, rng: &mut Rng) -> Say {
        if self.calls > 0 && now - self.called < self.total / 9.0 {
            return Say::CallWait;
        }
        self.called = now;
        if self.calls < 5 {
            self.hurry(0.03);
        }
        self.calls = self.calls.saturating_add(1);
        if now - self.from < self.total / 3.0 {
            return Say::NotHere;
        }
        let near = self.near(now);
        if rng.chance((0.05 + 0.5 * (near - 0.3) + 0.07 * self.missed as f64).min(0.9) as f32) {
            self.until = self.until.min(now + 45.0);
            return Say::Comes;
        }
        self.missed = self.missed.saturating_add(1);
        if late {
            Say::CallNight
        } else if near < 0.7 {
            Say::CallFar
        } else {
            Say::CallNear
        }
    }
    /// A letter goes off; the answer comes after a while.
    pub fn write(&mut self, letter: u8, now: f64, rng: &mut Rng) {
        self.hurry([0.20, 0.05, 0.05, 0.0][self.letters.min(3) as usize]);
        self.letters = self.letters.saturating_add(1);
        self.letter = letter;
        // One more letter does not keep it from answering the first, and it answers before it is home itself.
        if self.answer <= now {
            self.answer = (now + self.total * rng.range(0.06, 0.14) as f64).min(self.until - 60.0).max(now + 5.0);
        }
    }
    pub fn feed(&mut self) {
        if !std::mem::replace(&mut self.snack, true) {
            self.hurry(0.15);
        }
    }
    pub fn light(&mut self) {
        if !std::mem::replace(&mut self.lamp, true) {
            self.hurry(0.10);
        }
    }
    /// The clock on the wall was set: it is as far away as before.
    pub fn shift(&mut self, secs: f64) {
        for t in [&mut self.from, &mut self.until, &mut self.called, &mut self.answer] {
            if *t > 0.0 {
                *t = (*t + secs).max(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long trips take when people call this often (seconds; 0: never), and do all the rest or not.
    fn typical(every: f64, all: bool) -> f64 {
        let mut r = Rng::new(5);
        let mut out: Vec<f64> = (0..2000).map(|_| {
            let mut t = Trip::new(1e9, false);
            if all {
                t.write(0, 1e9, &mut r);
                t.feed();
                t.light();
            }
            let mut now = 1e9;
            while t.left(now) > 0.0 {
                now += 10.0;
                if every > 0.0 && (now - 1e9) % every < 10.0 {
                    t.call(now, false, &mut r);
                }
            }
            (now - 1e9) / LATER
        }).collect();
        out.sort_by(f64::total_cmp);
        out[1000]
    }

    #[test]
    fn it_can_be_called_home_but_not_at_once() {
        let (alone, called, both) = (typical(0.0, false), typical(LATER / 9.0, false), typical(LATER / 9.0, true));
        assert!((alone - 1.0).abs() < 0.01, "{alone}");
        assert!((0.45..0.7).contains(&called), "{called}");
        assert!((0.33..0.5).contains(&both), "{both}");
        // Whatever people do, in the first ten minutes it stays away.
        let mut r = Rng::new(1);
        for _ in 0..500 {
            let mut t = Trip::new(1e9, false);
            t.write(1, 1e9, &mut r);
            t.feed();
            t.light();
            for m in 0..19 {
                assert_ne!(t.call(1e9 + m as f64 * 60.0, false, &mut r), Say::Comes);
            }
            assert!(t.left(1e9 + 600.0) > 0.0);
        }
    }

    #[test]
    fn a_clock_set_back_does_not_keep_it_away() {
        let mut t = Trip::new(1e9, false);
        t.step(1e9 - 86400.0 * 365.0);
        assert!(t.left(1e9 - 86400.0 * 365.0) <= LATER);
    }
}
