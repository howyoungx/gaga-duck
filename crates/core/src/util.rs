//! Small tools: chance, easing, time.

/// Small, fast and repeatable: the same seed plays the same afternoon.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut r = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
        r.next();
        r.next();
        r
    }
    pub fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let x = (((self.0 >> 18) ^ self.0) >> 27) as u32;
        x.rotate_right((self.0 >> 59) as u32)
    }
    /// 0 up to, not including, 1.
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f32) as usize % n.max(1)
    }
    pub fn pick<'a, T>(&mut self, a: &'a [T]) -> &'a T {
        &a[self.below(a.len())]
    }
    /// -1 or 1.
    pub fn sign(&mut self) -> f32 {
        if self.chance(0.5) { 1.0 } else { -1.0 }
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// 0 below `a`, 1 above `b`, gently in between. Works backwards too (`a` > `b`). (It stands in 1500 places: with a copy of it in every
/// one of them the program on the page is 100 KB larger, and no picture is there any sooner.)
#[inline(never)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    smooth_inlined(a, b, x)
}
/// The same for what asks at every dot of the duck, in every picture: there a copy pays.
#[inline(always)]
pub fn smooth_inlined(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Where `x` is between `a` and `b`, 0 to 1.
#[inline(never)]
pub fn part(a: f32, b: f32, x: f32) -> f32 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Shoots a little past the goal and comes back.
#[inline(never)]
pub fn back_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + t * t * (2.70158 * t + 1.70158)
}

/// Up and down again: 0 at both ends, 1 in the middle.
#[inline(never)]
pub fn bump(t: f32) -> f32 {
    if (0.0..=1.0).contains(&t) { (t * std::f32::consts::PI).sin() } else { 0.0 }
}

/// Comes in over `i`, stays, goes out over `o`; `len` in all. (Acts are full of it: one copy will do.)
#[inline(never)]
pub fn hold(t: f32, len: f32, i: f32, o: f32) -> f32 {
    smooth(0.0, i, t).min(smooth(len, len - o, t))
}

/// Moves `x` towards `goal`; after `half` seconds half the way is left, whatever the frame rate.
#[inline(never)]
pub fn glide(x: &mut f32, goal: f32, half: f32, dt: f32) {
    *x += (goal - *x) * (1.0 - (-dt * std::f32::consts::LN_2 / half.max(1e-4)).exp());
}

/// A spring that moves one number: where it is, and how fast it goes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wob {
    pub x: f32,
    pub v: f32,
}

impl Wob {
    /// It swings around `goal`, `hz` times a second; `damp`: 0 for ever, 1 not even once.
    pub fn step(&mut self, goal: f32, hz: f32, damp: f32, dt: f32) {
        let n = (dt * 240.0).ceil().max(1.0);
        let (w, h) = (std::f32::consts::TAU * hz, dt / n);
        for _ in 0..n as usize {
            self.v += ((goal - self.x) * w * w - self.v * 2.0 * damp * w) * h;
            self.x += self.v * h;
        }
    }
}

/// Shuffled bags: everything comes once before anything comes again, and never twice in a row.
#[derive(Clone, Debug, Default)]
pub struct Bags(Vec<(&'static str, Vec<u8>, u8)>);

impl Bags {
    /// One of 0..n from the bag called `name`.
    pub fn draw(&mut self, name: &'static str, n: usize, rng: &mut Rng) -> usize {
        let i = match self.0.iter().position(|b| b.0 == name) {
            Some(i) => i,
            None => {
                self.0.push((name, Vec::new(), u8::MAX));
                self.0.len() - 1
            }
        };
        let (_, left, last) = &mut self.0[i];
        left.retain(|&k| (k as usize) < n);
        if left.is_empty() {
            left.extend(0..n.clamp(1, 255) as u8);
            shuffle(left, rng);
            // The next one is taken from the end.
            if left.len() > 1 && left.last() == Some(last) {
                let k = left.len() - 1;
                left.swap(0, k);
            }
        }
        *last = left.pop().unwrap_or(0);
        *last as usize
    }
    /// The same, but from a bag that has never been opened comes `first`.
    pub fn open(&mut self, name: &'static str, first: usize, n: usize, rng: &mut Rng) -> usize {
        if self.0.iter().any(|b| b.0 == name) {
            return self.draw(name, n, rng);
        }
        let mut left: Vec<u8> = (0..n.clamp(1, 255) as u8).filter(|&k| k as usize != first).collect();
        shuffle(&mut left, rng);
        self.0.push((name, left, first as u8));
        first
    }
}

fn shuffle(v: &mut [u8], rng: &mut Rng) {
    for k in (1..v.len()).rev() {
        v.swap(k, rng.below(k + 1));
    }
}

/// The wall clock, told by whoever runs us.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Now {
    /// Seconds since 1970, UTC.
    pub unix: f64,
    pub hour: u8,
    pub minute: u8,
    pub month: u8,
    pub day: u8,
    /// 0 is Sunday.
    pub weekday: u8,
}

impl Now {
    /// The clock so many seconds later (or earlier).
    pub fn later(&self, secs: f64) -> Now {
        if secs == 0.0 {
            return *self;
        }
        // So much of its minute is over: moved by half a minute it does not strike half a minute early.
        let m = self.minutes() as i64 + ((self.unix.rem_euclid(60.0) + secs) / 60.0).floor() as i64;
        let (_, month, day) = civil(self.days() + m.div_euclid(1440));
        let (m, on) = (m.rem_euclid(1440), m.div_euclid(1440));
        Now { unix: self.unix + secs, hour: (m / 60) as u8, minute: (m % 60) as u8, month: month as u8, day: day as u8, weekday: (self.weekday as i64 + on).rem_euclid(7) as u8 }
    }
    /// A number for the day on the wall calendar: the next day has the next one.
    pub fn date(&self) -> u32 {
        self.days().max(0) as u32
    }
    /// Days since 1970, by the wall. Nobody tells us the year: it is the one that brings this date nearest to `unix`.
    fn days(&self) -> i64 {
        let day = |y: i64| days(y, self.month as i64, self.day as i64);
        let (year, today) = (1970 + (self.unix / 31_556_952.0) as i64, (self.unix / 86_400.0) as i64);
        (year - 1..=year + 1).map(day).min_by_key(|d| (d - today).abs()).unwrap_or(today)
    }
    /// Minutes since midnight, local time.
    pub fn minutes(&self) -> u32 {
        self.hour as u32 * 60 + self.minute as u32
    }
}

/// Days since 1970 of a date, and back. (After Howard Hinnant's public domain calendar notes.)
fn days(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}
fn civil(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_can_be_moved() {
        // Thursday, 31 December 2026, 22:15.
        let n = Now { unix: 1_798_755_300.0, hour: 22, minute: 15, month: 12, day: 31, weekday: 4 };
        let m = n.later(3.0 * 3600.0);
        assert_eq!((m.hour, m.minute, m.month, m.day, m.weekday), (1, 15, 1, 1, 5));
        assert_eq!(m.later(-3.0 * 3600.0), n);
        let f = Now { unix: 1_835_308_800.0, hour: 0, minute: 0, month: 2, day: 28, weekday: 1 };
        let g = f.later(86_400.0);
        assert_eq!((g.month, g.day, g.weekday), (2, 29, 2));
        // 22:15:40, and 20 seconds later.
        let h = n.later(40.0);
        assert_eq!([h, h.later(19.0), h.later(20.0)].map(|t| t.minutes() - n.minutes()), [0, 0, 1]);
        assert_eq!(h.later(20.0).later(-20.0), h);
    }

    #[test]
    fn a_bag_gives_everything_once_and_never_twice_in_a_row() {
        let (mut b, mut r) = (Bags::default(), Rng::new(3));
        let mut last = 99;
        for _ in 0..200 {
            let mut seen = [false; 5];
            for _ in 0..5 {
                let k = b.draw("x", 5, &mut r);
                assert_ne!(k, last);
                assert!(!seen[k]);
                seen[k] = true;
                last = k;
            }
        }
        assert_eq!(b.draw("one", 1, &mut r), 0);
        assert_eq!(b.draw("one", 1, &mut r), 0);
    }
}
