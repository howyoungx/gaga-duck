//! The rules of skipping: when the rope comes, what a press does, whether it was in time. Draws nothing, makes no
//! sound. All times are real moments in milliseconds; how late presses arrive on this computer is found out while
//! playing and taken off in here. The numbers were found with
//! simulated people (at the end of this file), so that somebody's first round goes to 8 to 20, a practised hand gets to
//! 40 to 80, and a hundred is an event. Turn these first if real people are different: PACE, AIR, GRACE, OFTEN.
use std::f64::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    /// The rope lies before its feet; the next press starts it.
    Ready,
    Run,
    /// A hundred. It may go on from here.
    Full,
    Fail,
}

/// How well a jump was timed.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How {
    Perfect,
    Good,
    Close,
}

impl How {
    /// So many milliseconds beside the best moment; `close`: it only just made it.
    fn of(off: f64, close: bool) -> How {
        if close {
            How::Close
        } else if off.abs() <= PERFECT {
            How::Perfect
        } else {
            How::Good
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ev {
    Hop,
    /// Pressed again in the air: showing off.
    Trick,
    /// Jumped too early: it beats its wings to stay up until the rope is through.
    Flutter,
    /// The rope is through: so many now, and by so many milliseconds the jump was too early (-) or too late (+).
    Clear(u32, How, f64),
    /// The first jump after a stop is a present: it counts nothing.
    Warm,
    /// Came down before the rope was there.
    WastedLand,
    Stumble,
    Fail,
    Full,
}

/// `p`: when it left the ground in the picture. `t0`, `land`: what counts, without the lag.
#[derive(Clone, Copy)]
struct Hop {
    p: f64,
    air: f64,
    t0: f64,
    land: f64,
    used: bool,
    flutter: bool,
}

const CLEAR: f64 = 13.0;
const PERFECT: f64 = 36.0;
const RECOVER: f64 = 220.0;
/// Up to this many jumps the first trip is only a stumble.
const SAVE_UNTIL: u32 = 8;
pub const FULL: u32 = 100;

/// One turn of the rope at the beginning, after 45 jumps, after 95 (ms); and it never gets quicker than the last.
pub const PACE: [f64; 4] = [800.0, 440.0, 350.0, 310.0];
/// A jump lasts so much of a turn, at least and at most so long.
const AIR: (f64, f64, f64) = (0.35, 160.0, 280.0);
/// Too late: so long after the rope has touched its feet it can still be saved, at the beginning and at full speed.
const GRACE: [f64; 2] = [40.0, 8.0];
/// Too early: so much longer it can stay up.
const FLUTTER: [f64; 2] = [20.0, 8.0];

/// Phrases of eight turns: how long every turn takes, times the tempo.
pub const PAT: [[f64; 8]; 4] = [
    // Steady.
    [1.0; 8],
    // Quick, quick, slow.
    [1.0, 1.0, 0.78, 0.78, 1.44, 1.0, 1.0, 1.0],
    // A sneeze: the rope waits overhead.
    [1.0, 1.0, 1.0, 1.75, 1.0, 1.0, 1.0, 1.0],
    // Waves.
    [0.95, 0.9, 0.86, 0.9, 0.95, 1.05, 1.12, 1.05],
];
pub const QUICK: usize = 1;
pub const SNEEZE: usize = 2;
pub const WAVES: usize = 3;
/// How often each of them comes, from so many jumps on.
const OFTEN: [(u32, [u32; 4]); 3] = [(10, [3, 4, 0, 0]), (20, [5, 3, 2, 2]), (50, [0, 3, 4, 4])];

/// One turn of the rope after so many jumps: a little quicker with every fifth.
pub fn tempo(n: u32) -> f64 {
    let step = (n.min(FULL - 1) / 5) as f64;
    let t = if step <= 9.0 { PACE[0] * (PACE[1] / PACE[0]).powf(step / 9.0) } else { PACE[1] + (PACE[2] - PACE[1]) * (step - 9.0) / 10.0 };
    if n >= FULL { (t - 5.0 * ((n - FULL) / 10 + 1) as f64).max(PACE[3]) } else { t }
}
/// 1 at the tempo of the beginning, 0 at full speed.
fn slow(t: f64) -> f64 {
    ((t - PACE[1]) / (PACE[0] - PACE[1])).clamp(0.0, 1.0)
}
/// How long a jump lasts at that tempo.
pub fn air(t: f64) -> f64 {
    (AIR.0 * t).clamp(AIR.1, AIR.2)
}
/// The best moment to jump is so long before the rope is at its feet: it passes just when they are highest.
pub fn lead(t: f64) -> f64 {
    0.5 * air(t)
}
fn flutter(t: f64) -> f64 {
    FLUTTER[1] + (FLUTTER[0] - FLUTTER[1]) * slow(t)
}
/// It shrinks quickly: only the very first jumps are forgiven much.
fn grace(t: f64) -> f64 {
    GRACE[1] + (GRACE[0] - GRACE[1]) * slow(t).powf(2.5)
}

#[derive(Default)]
pub struct Rules {
    pub n: u32,
    /// When the rope was and will be at its feet; the tempo of this turn.
    pub prev_t: f64,
    pub pass_t: f64,
    pub base: f64,
    /// How late presses arrive. In the first round ever that is only a guess: it is found out quickly then.
    pub lat: f64,
    fresh: bool,
    pub endless: bool,
    pub ev: Vec<Ev>,
    /// For the chicks, who know what comes: this turn is `PAT[phrase][pi - 1]`, the next one `[pi]`.
    pub phrase: usize,
    pub pi: usize,
    st: Option<St>,
    hop: Option<Hop>,
    pending: Option<f64>,
    queue: bool,
    warm: bool,
    ready_at: f64,
    now: f64,
    saved: bool,
    slow: u32,
    rng: u32,
}

impl Rules {
    /// `lat`: what is known from earlier rounds; None: nothing.
    pub fn new(seed: u32, lat: Option<f64>) -> Self {
        Rules { rng: seed | 1, pi: 8, base: PACE[0], lat: lat.unwrap_or(35.0), fresh: lat.is_none(), ..Default::default() }
    }
    pub fn st(&self) -> St {
        self.st.unwrap_or(St::Ready)
    }
    /// One turn takes so long now, but for the pattern.
    pub fn speed(&self) -> f64 {
        tempo(self.n.saturating_sub(self.slow))
    }
    fn hop_at(&mut self, t0: f64, p: f64) {
        let a = air(self.base);
        self.queue = false;
        self.ev.push(Ev::Hop);
        self.hop = Some(Hop { p, air: a, t0, land: t0 + a, used: false, flutter: false });
    }
    fn cleared(&mut self, tk: f64, close: bool) {
        let ideal = tk - lead(self.base);
        let h = self.hop.as_mut().unwrap();
        h.used = true;
        self.pending = None;
        let off = h.t0 - ideal;
        // A rope held up by its ankles goes on from the moment it is let go.
        self.prev_t = tk.max(h.p);
        let quick = if self.fresh { 0.4 * 0.75f64.powi(self.n as i32) } else { 0.0 };
        let learn = quick.max(0.15);
        self.lat = (self.lat + (learn * off).clamp(-40.0 * learn, 40.0 * learn)).clamp(0.0, 160.0);
        if self.warm {
            self.warm = false;
            self.ev.push(Ev::Warm)
        } else {
            self.n += 1;
            self.ev.push(Ev::Clear(self.n, How::of(off, close), off))
        }
        if self.n == FULL && !self.endless {
            self.st = Some(St::Full);
            self.ev.push(Ev::Full);
            return;
        }
        let mut m = 1.0;
        if let Some((_, often)) = OFTEN.iter().rev().find(|o| self.n >= o.0) {
            if self.pi >= 8 {
                self.pi = 0;
                self.phrase = 0;
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                let mut r = (self.rng >> 8) % often.iter().sum::<u32>();
                while r >= often[self.phrase] {
                    r -= often[self.phrase];
                    self.phrase += 1
                }
            }
            m = PAT[self.phrase][self.pi];
            self.pi += 1;
        }
        self.base = self.speed();
        self.pass_t = tk + self.base * m;
    }
    /// Once a frame, after its presses. What comes of it does not depend on the frame rate.
    pub fn advance(&mut self, now: f64) {
        while self.st() == St::Run {
            // The earliest of the things that can happen next.
            let mut e = match self.pending {
                Some(d) => (d, 3),
                None => (self.pass_t, 2),
            };
            if let Some(h) = self.hop {
                if (h.land, 1) < e {
                    e = (h.land, 1)
                }
            } else if self.queue {
                let q = self.ready_at.max(self.now);
                if (q, 0) < e {
                    e = (q, 0)
                }
            }
            if e.0 > now - self.lat {
                break;
            }
            self.now = self.now.max(e.0);
            match e.1 {
                // The jump that was asked for while it was still in the air.
                0 => {
                    self.hop_at(e.0, e.0 + self.lat);
                    if self.pending.is_some() {
                        self.cleared(self.pass_t, true)
                    }
                }
                // Comes down. What has jumped over the rope in the picture has jumped over it.
                1 => {
                    let near = self.pending.is_none() && self.pass_t - e.0 <= flutter(self.base).max(self.lat);
                    let h = self.hop.as_mut().unwrap();
                    if !h.used && !h.flutter && near {
                        h.land = self.pass_t + CLEAR;
                        h.flutter = true;
                        self.ev.push(Ev::Flutter)
                    } else {
                        let used = h.used;
                        self.hop = None;
                        self.ready_at = e.0;
                        if !used {
                            // It has to catch its breath: else wild tapping would do.
                            self.ready_at += RECOVER;
                            self.ev.push(Ev::WastedLand)
                        }
                    }
                }
                // The rope is at its feet.
                2 => match self.hop.as_mut() {
                    Some(h) => {
                        let c = h.flutter || e.0 < h.t0 + CLEAR;
                        h.land = h.land.max(e.0 + CLEAR);
                        self.cleared(e.0, c)
                    }
                    None => self.pending = Some(e.0 + grace(self.base)),
                },
                // Caught.
                _ => {
                    self.pending = None;
                    self.hop = None;
                    self.queue = false;
                    if self.n < SAVE_UNTIL && !self.saved {
                        self.saved = true;
                        self.slow = 5;
                        self.stop(900.0);
                        self.ev.push(Ev::Stumble)
                    } else {
                        self.st = Some(St::Fail);
                        self.ev.push(Ev::Fail)
                    }
                }
            }
        }
        self.now = self.now.max(now - self.lat);
    }
    /// Somebody presses at that moment.
    pub fn press(&mut self, now: f64) {
        self.advance(now);
        let t = now - self.lat;
        match (self.st(), self.hop) {
            // It jumps, and the rope starts: this one cannot fail.
            (St::Ready, _) if now >= self.ready_at => {
                self.st = Some(St::Run);
                self.warm = self.n > 0;
                self.base = self.speed();
                self.hop_at(now, now);
                self.prev_t = now;
                self.pass_t = now + lead(self.base)
            }
            (St::Run, Some(h)) => {
                // Pressed in the air: kept for the landing if a jump from there would do; else it shows off.
                let wait = self.pass_t - h.land;
                if h.used && wait >= CLEAR && wait <= air(self.speed()) {
                    self.queue = true
                } else if h.air >= 200.0 && t - h.t0 >= 70.0 && h.land - t >= 40.0 {
                    self.ev.push(Ev::Trick)
                }
            }
            (St::Run, None) if t < self.ready_at => self.queue = true,
            (St::Run, None) => {
                self.hop_at(t, now);
                if self.pending.is_some() {
                    self.cleared(self.pass_t, true)
                }
            }
            _ => {}
        }
    }
    fn stop(&mut self, wait: f64) {
        self.st = Some(St::Ready);
        self.hop = None;
        self.pending = None;
        self.queue = false;
        self.ready_at = self.now + self.lat + wait
    }
    /// The pointer has left, a menu is open: the count stays.
    pub fn pause(&mut self) {
        if self.st() == St::Run {
            self.stop(250.0)
        }
    }
    /// On from a hundred.
    pub fn overtime(&mut self) {
        if self.st() == St::Full {
            self.endless = true;
            self.stop(0.0)
        }
    }
    /// The computer stood still for so long: everything comes so much later.
    pub fn shift(&mut self, d: f64) {
        self.prev_t += d;
        self.pass_t += d;
        self.ready_at += d;
        self.now += d;
        if let Some(h) = self.hop.as_mut() {
            h.p += d;
            h.t0 += d;
            h.land += d
        }
        if let Some(p) = self.pending.as_mut() {
            *p += d
        }
    }

    /// Its jump: when it left the ground, how long it takes, whether it beats its wings to stay up.
    pub fn hop(&self) -> Option<(f64, f64, bool)> {
        self.hop.map(|h| (h.p, h.air, h.flutter))
    }
    /// It is in the air, and will be when the rope comes.
    pub fn over(&self) -> bool {
        self.hop.is_some_and(|h| !h.used && h.land + self.lat >= self.pass_t)
    }
    /// It will be up when the rope comes, and that jump will count: how good it is, and how far beside the best moment.
    /// Known before the rope is there, so that the bell can be ordered in time.
    pub fn will(&self) -> Option<(How, f64)> {
        let h = self.hop.filter(|h| self.st() == St::Run && !h.used && !self.warm && h.land + self.lat >= self.pass_t)?;
        let off = h.t0 - (self.pass_t - lead(self.base));
        Some((How::of(off, h.flutter || h.land < self.pass_t || self.pass_t < h.t0 + CLEAR), off))
    }
    /// How high it is, in its own heights. The quicker the rope, the lower and shorter it jumps, as people do.
    pub fn height(&self, now: f64) -> f64 {
        let Some(h) = self.hop else { return 0.0 };
        let u = ((now - h.p) / h.air).clamp(0.0, 1.0);
        let y = 4.0 * u * (1.0 - u) * (0.17 + 0.10 * (h.air - AIR.1) / (AIR.2 - AIR.1));
        if h.flutter { y.max(0.07) } else { y }
    }
    /// Where the rope is: 0 at its feet, PI overhead, TAU at its feet again. It waits overhead when it has to be slow;
    /// on its way down it never changes its pace.
    pub fn angle(&self, now: f64) -> f64 {
        let (left, gap, start) = (self.pass_t - now, self.pass_t - self.prev_t, self.n == 0 || self.warm);
        if self.st() == St::Ready {
            return TAU - REST;
        }
        if start && left > 0.0 {
            return TAU - REST * left / gap;
        }
        let half = 0.5 * if start || left <= 0.0 { self.base } else { self.base.min(gap) };
        let p = if left > 0.0 {
            if gap - left < half { (gap - left) / half } else { (2.0 - left / half).max(1.0) }
        } else if let Some(h) = self.hop {
            (now - self.pass_t.max(h.p)) / half
        } else {
            // It still stands there: the rope hangs at its ankles and waits for what comes.
            return TAU - CAUGHT;
        };
        let a = 0.5 * TAU * p;
        a + 0.30 * a.sin()
    }
}

/// How far before its feet the rope lies at rest, and where it is caught (radians).
pub const REST: f64 = 0.7;
pub const CAUGHT: f64 = 0.15;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    /// Somebody plays. All in milliseconds, but for the shares.
    #[derive(Clone, Copy, Default)]
    struct Human {
        /// How unsteady hand and eye are: always, and as a share of the time from one jump to the next.
        hand: f64,
        clock: f64,
        /// How much of a change of pace they allow for once they have seen it; how often they overlook it.
        eye: f64,
        miss: f64,
        /// How often they do not press, or anywhere.
        lapse: f64,
        /// At first they jump when the rope is there: too late by so much, and less every time.
        lost: f64,
        /// The computer adds so much.
        late: f64,
    }
    const FIRST: Human = Human { hand: 38.0, clock: 0.060, eye: 0.45, miss: 0.25, lapse: 0.022, lost: 90.0, late: 20.0 };
    const SKILLED: Human = Human { hand: 18.0, clock: 0.034, eye: 0.78, miss: 0.05, lapse: 0.005, lost: 0.0, late: 20.0 };

    struct Player {
        h: Human,
        rng: Rng,
        pass: f64,
        /// When they last meant to jump, and how long they think a turn takes.
        last: f64,
        turn: f64,
        jumps: i32,
        at: Option<f64>,
    }

    impl Player {
        fn new(seed: u64, h: Human) -> Self {
            Player { h, rng: Rng::new(seed), pass: -1.0, last: 0.0, turn: 0.0, jumps: 0, at: None }
        }
        fn bell(&mut self) -> f64 {
            (0..6).map(|_| self.rng.range(-1.0, 1.0) as f64).sum::<f64>() / 1.414
        }
        /// Does a press arrive in this millisecond?
        fn presses(&mut self, r: &Rules, now: f64) -> bool {
            if r.st() == St::Ready {
                (self.at, self.pass) = (None, -1.0);
                return now >= r.ready_at + 120.0;
            }
            if r.st() == St::Run && r.pass_t != self.pass {
                let ideal = r.pass_t - lead(r.base);
                if self.pass < 0.0 {
                    // The jump that has started the rope.
                    (self.pass, self.last, self.turn) = (r.pass_t, ideal, r.base);
                    return false;
                }
                self.pass = r.pass_t;
                let gap = ideal - self.last;
                let new = gap - self.turn;
                // It takes a moment to see how quick this turn is. The quick ones are called one turn before.
                let called = if r.phrase == QUICK && (2..=4).contains(&r.pi) { r.base } else { 0.0 };
                let time = (gap - lead(r.base) + called - 180.0).max(0.0);
                let blind = new.abs() > 0.1 * self.turn && self.rng.chance(self.h.miss as f32);
                let eye = if blind { 0.0 } else { self.h.eye * (1.0 - (-time / 130.0).exp()) };
                let wobble = self.h.hand.hypot(self.h.clock * gap) * self.bell();
                let mut at = ideal - (1.0 - eye) * new + wobble + self.h.lost * 0.6f64.powi(self.jumps) + self.h.late;
                if self.rng.chance(self.h.lapse as f32) {
                    at = if self.rng.chance(0.5) { f64::MAX } else { ideal + self.rng.range(-0.45, 0.45) as f64 * gap };
                }
                self.jumps += 1;
                self.turn += 0.7 * new;
                (self.last, self.at) = (ideal, Some(at));
            }
            let yes = self.at.is_some_and(|t| now >= t);
            if yes {
                self.at = None;
            }
            yes
        }
    }

    /// One round, told millisecond by millisecond: when it was pressed, and what became of it.
    fn round(seed: u64, h: Human, lat: Option<f64>, mut each: impl FnMut(&Rules, f64)) -> (Rules, Vec<f64>) {
        let mut r = Rules::new((seed as u32).wrapping_mul(2_654_435_761), lat);
        let mut p = Player::new(seed, h);
        let mut hits = Vec::new();
        let mut now = 0.0;
        while !matches!(r.st(), St::Fail | St::Full) && now < 200_000.0 {
            now += 1.0;
            if p.presses(&r, now) {
                hits.push(now);
                r.press(now);
            }
            r.advance(now);
            each(&r, now);
        }
        (r, hits)
    }

    #[test]
    fn the_frame_rate_changes_nothing() {
        for seed in 1..=60 {
            let (r, hits) = round(seed, if seed % 2 == 0 { FIRST } else { SKILLED }, Some(35.0), |_, _| {});
            let end = hits.last().unwrap() + 1500.0;
            let mut rng = Rng::new(seed + 1000);
            for fps in [20.0, 30.0, 60.0, 144.0, 240.0, 0.0] {
                let mut q = Rules::new((seed as u32).wrapping_mul(2_654_435_761), Some(35.0));
                let (mut now, mut next) = (0.0, 0);
                while now < end {
                    now += if fps > 0.0 { 1000.0 / fps } else { rng.range(1.0, 90.0) as f64 };
                    while next < hits.len() && hits[next] <= now {
                        q.press(hits[next]);
                        next += 1;
                    }
                    q.advance(now);
                }
                assert!(q.ev == r.ev, "seed {seed} at {fps} frames a second");
            }
        }
    }

    #[test]
    fn what_is_over_the_rope_in_the_picture_has_passed_it() {
        let (mut turns, mut caught, mut bells) = (0, 0, 0);
        for seed in 1..=700 {
            let h = Human { late: (seed % 7) as f64 * 20.0, hand: 20.0 + (seed % 9) as f64 * 8.0, ..if seed % 3 == 0 { FIRST } else { SKILLED } };
            let (mut pass, mut up, mut seen, mut told) = (0.0, false, 0, None);
            round(seed, h, Some(35.0), |r, now| {
                let lost = r.ev[seen..].iter().any(|e| matches!(e, Ev::Fail | Ev::Stumble));
                if let Some(Ev::Clear(_, how, off)) = r.ev[seen..].iter().find(|e| matches!(e, Ev::Clear(..))) {
                    // What the bell has told before was the truth.
                    assert!(told.take().is_none_or(|t| t == (*how, *off)), "seed {seed} at {pass:.0}");
                    bells += 1;
                }
                caught += lost as u32;
                assert!(!(lost && up), "seed {seed}: at {pass:.0} it was in the air, and lost");
                seen = r.ev.len();
                if r.pass_t != pass || r.st() != St::Run {
                    (pass, up) = (if r.st() == St::Run { r.pass_t } else { 0.0 }, false);
                    turns += 1;
                }
                if pass > 0.0 && now >= pass && now < pass + 1.0 {
                    up = r.height(pass) > 0.0;
                    told = r.will();
                }
            });
        }
        assert!(turns > 9_000 && caught > 600 && bells > 9_000, "{turns} turns, caught {caught} times, {bells} bells");
    }

    #[test]
    fn stopping_gains_nothing() {
        let mut r = Rules::new(5, Some(35.0));
        let mut now = 0.0;
        for _ in 0..200 {
            now += 400.0;
            r.press(now);
            now += 260.0;
            r.advance(now);
            r.pause();
        }
        assert_eq!(r.n, 1);
        assert_eq!(r.ev.iter().filter(|e| **e == Ev::Warm).count(), 199);
    }

    #[test]
    fn the_first_jump_after_a_stop_always_passes() {
        for lat in 0..=160 {
            let mut r = Rules::new(lat + 1, Some(lat as f64));
            r.press(100.0);
            for t in 100..1000 {
                r.advance(t as f64);
                if r.n > 0 {
                    break;
                }
            }
            assert!(matches!(r.ev[..], [Ev::Hop, Ev::Clear(1, How::Perfect, _)]), "lag {lat}: {:?}", r.ev);
        }
    }

    #[test]
    fn wild_tapping_leads_nowhere() {
        for rate in [6.0, 8.0, 10.0, 12.0, 15.0] {
            let mut all: Vec<u32> = (0..200)
                .map(|seed| {
                    let mut rng = Rng::new(seed);
                    let mut r = Rules::new(seed as u32, Some(35.0));
                    let mut now = 0.0;
                    while !matches!(r.st(), St::Fail | St::Full) && now < 200_000.0 {
                        now += 1000.0 / rate * rng.range(0.85, 1.15) as f64;
                        r.press(now);
                    }
                    r.n
                })
                .collect();
            all.sort();
            assert!(all[100] <= 15, "{rate} taps a second: {}", all[100]);
        }
    }

    /// The whole point of the numbers above.
    #[test]
    fn people_get_as_far_as_they_should() {
        const ROUNDS: u64 = 600;
        let play = |h: Human, lat: Option<f64>| {
            let all: Vec<u32> = (1..=ROUNDS).map(|s| round(s, h, lat, |_, _| {}).0.n).collect();
            let mean = all.iter().sum::<u32>() as f64 / ROUNDS as f64;
            (mean, 100.0 * all.iter().filter(|n| **n >= FULL).count() as f64 / ROUNDS as f64)
        };
        // With a mouse, and with a finger, which arrives later.
        for late in [20.0, 65.0] {
            let (first, full) = play(Human { late, ..FIRST }, None);
            assert!((12.0..=20.0).contains(&first) && full == 0.0, "the first round, {late} ms late: {first:.1}, {full:.1} % to the end");
            let (skilled, full) = play(Human { late, ..SKILLED }, Some(late));
            assert!((40.0..=60.0).contains(&skilled) && full < 6.0, "skilled, {late} ms late: {skilled:.1}, {full:.1} % to the end");
            // What is not known yet, or is wrong, is found out soon enough.
            let (wrong, _) = play(Human { late, ..SKILLED }, Some(85.0 - late));
            assert!(wrong > 0.75 * skilled, "learning costs too much: {wrong:.1} instead of {skilled:.1}");
        }
    }

    /// Whoever hits every jump exactly can go on for ever: no phrase is impossible, not even at full speed.
    #[test]
    fn a_hundred_is_not_the_end() {
        let mut r = Rules::new(3, Some(35.0));
        let mut now = 0.0;
        while r.n < 600 && r.st() != St::Fail {
            if r.st() == St::Full {
                assert_eq!(r.n, FULL);
                r.overtime();
            }
            now = if r.st() == St::Ready { now + 1000.0 } else { r.pass_t - lead(r.base) + 35.0 };
            r.press(now);
            now = r.pass_t + 36.0;
            r.advance(now);
        }
        assert_eq!((r.n, r.st()), (600, St::Run));
        assert_eq!((tempo(99), tempo(600)), (PACE[2], PACE[3]));
    }
}
