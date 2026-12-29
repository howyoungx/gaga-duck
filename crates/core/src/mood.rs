//! How it feels, and what the hours do to it. The rules are in docs/design.md, chapter 4; the numbers live here
//! and nowhere else.
use crate::mien;
use crate::pet::{Settings, World};
use crate::pose::{Pose, LIMP};
use crate::util::{glide, smooth, Now};

/// Kindness, by kind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Care {
    /// Pinched, pulled, carried about.
    Pinch,
    /// Stroked for a good while.
    Rub,
    /// Got something to eat; true: its favourite.
    Food(bool),
    /// Played a game to its end: what that was worth, 0 to 25 (the game knows, see chapter 4). Losing counts too.
    Play(f32),
    /// Somebody answered what it said.
    Answer,
    /// Somebody sat with it for a minute.
    Sit,
}

/// Moods as people see them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Band {
    Gloom,
    Sad,
    Low,
    #[default]
    Calm,
    Happy,
}

const HOUR: f64 = 3600.0;
/// After a kindness nothing gets worse for so long, and at the beginning of every day for so long.
const GRACE: f64 = 2.0 * HOUR;
const MORNING: f64 = 0.5 * HOUR;
/// Small kindnesses together, within ten minutes.
pub(crate) const SMALL: f32 = 15.0;
const SMALL_TIME: f64 = 600.0;
/// Where it stops falling while nobody is at the computer, the screen is full or it is hidden: it misses people,
/// no more than that.
const MISSES: f32 = 50.0;
/// It sinks no deeper on a day on which somebody was kind to it; and on the day after: a pinch a day keeps it at home.
const KIND: f32 = 45.0;
const LOW: f32 = 15.0;
/// What a night's rest brings back at most, and how much in an hour: from LOW nearly to there in nine hours, so that whoever
/// was kind yesterday, however late, begins the day with a duck that is well.
const RESTED: f32 = 70.0;
const REST: f32 = 6.0;
/// So many meals within two hours; the next one it pushes back. The first counts in full, the second for a half, and
/// each of the others for so much.
const FULL: usize = 6;
const MORSEL: f32 = 2.0;
/// What the first kindness gives back when it had lost all heart (getting better takes a while), what a trip does,
/// and what making up again does.
const RESCUED: f32 = 10.0;
pub const REFRESHED: f32 = 50.0;
const MADE_UP: f32 = 75.0;
/// Below this it is still calm, but has no go left in it. When it comes down so far people can see that, once (see
/// `acts::gloom::Wilt`), and no more often than so many times a day.
const WILTS: f32 = 65.0;
const WILTINGS: u8 = 2;
/// So long it waits at zero, with somebody there, before it goes (seconds).
pub const WAIT: f64 = 600.0;
/// But somebody who has only just come back to the computer sees it for so long at least; and who has only hidden it for a
/// while, or has turned its clock on by days, for so long.
const AGAIN: f64 = 180.0;
const SOON: f64 = 20.0;

/// Its days begin at five in the morning: whoever is still up at one has been there since yesterday.
pub fn today(now: Now) -> u32 {
    now.later(-5.0 * HOUR).date()
}

/// Points lost in an hour: the happier, the faster. Between 80 and 50 it decides how much of a working day it is low for
/// somebody who is kind to it once: two fifths at most (tests/replay.rs).
fn loss(level: f32) -> f32 {
    match level {
        l if l > 80.0 => 8.0,
        l if l > 20.0 => 4.0,
        _ => 3.0,
    }
}

/// The band this level belongs to, whatever came before.
fn at(level: f32) -> Band {
    let edges = [(Band::Sad, 0.01), (Band::Low, 20.0), (Band::Calm, 50.0), (Band::Happy, 80.0)];
    edges.iter().rev().find(|e| level >= e.1).map_or(Band::Gloom, |e| e.0)
}

#[derive(Clone, Debug)]
pub struct Mood {
    /// 0 to 100.
    pub level: f32,
    pub(crate) last: f64,
    /// Which day it is (see `today`), whether anybody was kind on it, and how many days in a row nobody was.
    pub(crate) day: u32,
    pub(crate) kind: bool,
    pub(crate) cold: u8,
    /// Hours together today, and since the last kindness.
    pub(crate) seen: f32,
    pub(crate) since: f32,
    /// Seconds at zero with somebody there.
    pub(crate) blue: f64,
    /// Trips in a row after which nobody was kind: from the second on it amuses itself instead.
    pub(crate) snub: u8,
    /// Since it came back: which kinds of kindness it has had (bits). None: nothing to make up for.
    pub(crate) mend: Option<u8>,
    /// It has come down below WILTS since anybody was last kind to it, and has not shown that yet; and how often it has today.
    pub(crate) minds: bool,
    pub(crate) wilted: u8,
    /// Until when a little sadness may still come over it now and then (unix seconds).
    pub(crate) moody: f64,
    /// Points it has got but not yet felt: they come up softly.
    pub(crate) due: f32,
    /// Since when it has been looking forward to a meal (unix seconds; see `hopes`).
    lent: Option<f64>,
    /// How often anybody was kind to it since the program started: brain.rs watches it.
    pub(crate) cares: u32,
    /// Small kindnesses of the last ten minutes: when, and how many points.
    pub(crate) small: Vec<(f64, f32)>,
    pub(crate) meals: Vec<f64>,
    pub(crate) games: Vec<f64>,
    /// Until when it has no more to say about its hiccups (unix seconds).
    pub(crate) hics: f64,
    band: Band,
    /// The level as the body shows it: comes after the real one.
    shown: f32,
    /// How round its belly is with food, 0 to 1. Whatever it does next, half a minute later that is gone again.
    pub belly: f32,
}

impl Mood {
    pub fn new(now: Now) -> Self {
        Mood {
            level: 70.0,
            last: now.unix,
            day: today(now),
            kind: false,
            cold: 0,
            seen: 0.0,
            since: 0.0,
            blue: 0.0,
            snub: 0,
            mend: None,
            minds: false,
            wilted: 0,
            moody: 0.0,
            due: 0.0,
            lent: None,
            cares: 0,
            small: vec![],
            meals: vec![],
            games: vec![],
            hics: 0.0,
            band: Band::Calm,
            shown: 70.0,
            belly: 0.0,
        }
    }

    /// The mood as people see it. Goes to and fro between two bands only when it is clearly in the other one.
    pub fn band(&self) -> Band {
        self.band
    }
    /// Still calm, but nobody has cared for it for a good while, and that shows.
    pub fn down(&self) -> bool {
        self.band == Band::Calm && self.level < WILTS
    }
    /// It has just come down so far, and may show it now. True once for every time.
    pub(crate) fn wilts(&mut self) -> bool {
        let yes = self.minds && self.down() && self.wilted < WILTINGS;
        if yes {
            (self.minds, self.wilted) = (false, self.wilted + 1);
        }
        yes
    }
    /// Nobody cares: it comes down to this.
    fn sink(&mut self, to: f32) {
        self.minds |= self.level >= WILTS && to < WILTS;
        self.level = to;
    }

    fn sort(&mut self) {
        const M: f32 = 3.0;
        let l = self.level;
        // The bands it would be in with a little more and a little less.
        self.band = if l <= 0.0 { Band::Gloom } else { self.band.clamp(at((l - M).max(0.01)), at(l + M)) };
    }

    /// Time goes by. `asleep`: nothing gets worse in bed. `alone`: nobody could see it even if they wanted to.
    pub fn tick(&mut self, now: Now, s: &Settings, w: &World, asleep: bool, alone: bool) {
        let gone = now.unix - self.last;
        if gone > 300.0 {
            // The computer slept.
            self.off(gone, now);
        } else if gone > 0.0 && asleep {
            self.rest(gone);
            self.blue = self.blue.min(WAIT - AGAIN);
        } else if gone > 0.0 {
            let away = alone || w.quiet > 600.0;
            let h = (gone / HOUR) as f32 * if away { 0.5 } else { 1.0 };
            self.since += h;
            if !away {
                self.seen += h;
                self.blue = if self.level <= 0.0 { self.blue + gone } else { 0.0 };
            } else {
                // They are there and only do not want to see it now: they know how it is.
                let hidden = !w.hush && w.quiet <= 600.0;
                self.blue = self.blue.min(WAIT - if hidden { SOON } else { AGAIN });
            }
            if self.since as f64 * HOUR > GRACE {
                let k = [0.5, 1.0, 2.0][s.clingy.min(2) as usize];
                let low = if away || self.snub >= 2 {
                    MISSES
                } else if self.kind {
                    KIND
                } else if self.cold == 0 {
                    LOW
                } else {
                    0.0
                };
                self.sink((self.level - loss(self.level) * k * h).max(self.level.min(low)));
            }
        }
        self.feel(now, gone, asleep);
    }
    /// Quiet company (see brain.rs): its mood stands still, for good and for bad. What people do for it still counts.
    pub fn still(&mut self, now: Now) {
        let gone = now.unix - self.last;
        if gone > 300.0 {
            self.off(gone, now);
        }
        self.feel(now, gone, false);
    }
    /// What belongs to every moment, whatever it does: the calendar, and what it has got but not yet felt.
    fn feel(&mut self, now: Now, gone: f64, asleep: bool) {
        self.last = now.unix;
        // The clock set back or on: a new day, nothing else.
        self.turn(now, !asleep);
        let dt = gone.clamp(0.0, 1.0) as f32;
        self.lent = self.lent.filter(|t| (0.0..GRACE).contains(&(now.unix - t)));
        let mut left = self.due;
        glide(&mut left, 0.0, 0.45, dt);
        if left < 0.05 {
            left = 0.0;
        }
        self.level = (self.level + self.due - left).clamp(0.0, 100.0);
        self.due = left;
        glide(&mut self.shown, self.level, 0.6, dt);
        glide(&mut self.belly, 0.0, 8.0, dt);
        self.sort();
    }

    /// In bed, or switched off: never worse. After a day with some kindness in it, a night does it good.
    fn rest(&mut self, secs: f64) {
        if (self.kind || self.cold == 0 && self.seen <= 0.5) && self.level < RESTED {
            self.level = (self.level + REST * (secs / HOUR) as f32).min(RESTED);
        }
    }
    /// A new day. One on which nobody was there does not count as a cold one. `up`: it has not slept in between; then
    /// a kindness of an hour ago still is one.
    fn turn(&mut self, now: Now, up: bool) {
        let day = today(now);
        if day != self.day {
            self.cold = if self.kind { 0 } else { self.cold.saturating_add((self.seen > 0.5) as u8) };
            (self.day, self.kind, self.seen) = (day, false, 0.0);
            (self.minds, self.wilted) = (false, 0);
            let begins = ((GRACE - MORNING) / HOUR) as f32;
            self.since = if up { self.since.min(begins) } else { begins };
        }
    }

    /// The program was not running, or the computer slept, for `gone` seconds.
    pub fn off(&mut self, gone: f64, now: Now) {
        self.rest(gone);
        self.blue = self.blue.min(WAIT - AGAIN);
        self.turn(now, false);
        self.last = now.unix;
        self.shown = self.level;
        self.sort();
    }

    /// So many hours go by at once with somebody there who does not care for it (the time machine).
    pub fn pass(&mut self, hours: f32, s: &Settings) {
        let k = [0.5, 1.0, 2.0][s.clingy.min(2) as usize];
        for _ in 0..(hours * 20.0) as usize {
            self.sink((self.level - loss(self.level) * k * 0.05).max(0.0));
        }
        (self.due, self.lent) = (0.0, None);
        self.since = self.since.max((GRACE / HOUR) as f32);
        // There was no going to and fro in between.
        self.band = at(self.level);
    }
    /// Three days nobody cared (the time machine): no heart left, and it will not wait much longer.
    pub fn forsake(&mut self, now: Now) {
        (self.day, self.kind, self.cold, self.snub) = (today(now), false, 3, 0);
        self.set(0.0);
        self.blue = WAIT - SOON;
    }
    /// It is back from a trip.
    pub fn home(&mut self, now: Now) {
        self.set(REFRESHED);
        (self.kind, self.cold, self.minds, self.mend, self.moody) = (true, 0, false, Some(0), now.unix + 24.0 * HOUR);
    }
    /// Three different kindnesses since it came back: friends again. True once.
    pub fn made_up(&mut self) -> bool {
        let yes = self.mend.is_some_and(|m| m.count_ones() >= 3);
        if yes {
            self.mend = None;
            self.due += (MADE_UP - self.level - self.due).max(0.0);
        }
        yes
    }

    /// The clock on the wall was set, and nothing else has happened: all it remembers is as long ago as before.
    pub(crate) fn shift(&mut self, secs: f64) {
        self.last += secs;
        self.hics += secs;
        if self.moody > 0.0 {
            self.moody += secs;
        }
        self.lent = self.lent.map(|t| t + secs);
        self.small.iter_mut().for_each(|q| q.0 += secs);
        self.meals.iter_mut().chain(&mut self.games).for_each(|q| *q += secs);
    }

    pub fn set(&mut self, level: f32) {
        (self.level, self.due, self.lent) = (level, 0.0, None);
        self.sort();
    }

    /// How full its belly still is, 0 to 1: a meal goes down there within a second, and wears off in ten minutes.
    pub fn plump(&self) -> f32 {
        let one = |t: &f64| {
            let since = (self.last - t).max(0.0) as f32;
            smooth(0.35, 0.75, since) * (1.0 - since / 600.0).max(0.0)
        };
        self.meals.iter().map(one).fold(0.0, f32::max)
    }
    /// Had something within the last hours.
    pub fn fed(&self, now: Now) -> bool {
        self.meals.last().is_some_and(|t| now.unix - t < 5.0 * HOUR)
    }
    /// Had a game within the last hours.
    pub fn played(&self, now: Now) -> bool {
        self.games.last().is_some_and(|t| now.unix - t < 5.0 * HOUR)
    }
    /// No room for more: whatever it is offered, it pushes it back.
    pub fn full(&self, now: Now) -> bool {
        self.had(now) >= FULL
    }
    /// Meals of the last two hours.
    fn had(&self, now: Now) -> usize {
        self.meals.iter().filter(|&&t| (0.0..GRACE).contains(&(now.unix - t))).count()
    }

    /// What every kindness does, however small it is.
    fn cared(&mut self) {
        (self.kind, self.cold, self.since, self.snub, self.blue, self.minds) = (true, 0, 0.0, 0, 0.0, false);
        self.cares = self.cares.wrapping_add(1);
    }
    /// It had lost all heart, and somebody has chosen a meal for it. That is a kindness by itself: whatever comes between, it
    /// stays. What it gets for it now it does not get again when it eats, so all in all the meal is worth as much as ever.
    pub(crate) fn hopes(&mut self, now: Now) {
        self.turn(now, true);
        self.cared();
        (self.level, self.due, self.lent) = (0.5, self.due.max(RESCUED), Some(now.unix));
        self.sort();
    }
    /// It has no heart left, or had none when they chose its meal, and nothing else has done it good since: a single bite is
    /// all it can manage.
    pub fn weak(&self) -> bool {
        self.band == Band::Gloom || self.band == Band::Sad && self.lent.is_some()
    }

    /// Somebody was kind to it. Returns how much better it feels.
    pub fn care(&mut self, c: Care, now: Now) -> f32 {
        let t = now.unix;
        self.turn(now, true);
        let small = |m: &mut Self, v: f32| {
            m.small.retain(|q| (0.0..SMALL_TIME).contains(&(t - q.0)));
            let v = v.min(SMALL - m.small.iter().map(|q| q.1).sum::<f32>()).max(0.0);
            if v > 0.0 {
                m.small.push((t, v));
            }
            v
        };
        let v = match c {
            Care::Pinch => small(self, 2.0),
            Care::Rub => small(self, 4.0),
            Care::Answer => small(self, 3.0),
            Care::Sit => small(self, 3.0),
            Care::Food(favourite) => {
                self.meals.retain(|q| (0.0..5.0 * HOUR).contains(&(t - q)));
                let v = if favourite { 24.0 } else { 18.0 };
                let v = match self.had(now) {
                    0 => v,
                    1 => v * 0.5,
                    n if n < FULL => MORSEL,
                    _ => 0.0,
                };
                // What it pushes back it has not eaten.
                if v > 0.0 {
                    self.meals.push(t);
                }
                v
            }
            Care::Play(n) => {
                self.games.retain(|q| (0.0..HOUR).contains(&(t - q)));
                self.games.push(t);
                let v = n.clamp(0.0, 25.0);
                if self.games.len() > 2 { v * 0.5 } else { v }
            }
        };
        self.cared();
        if let Some(m) = &mut self.mend {
            *m |= match c {
                Care::Pinch => 1,
                Care::Rub => 2,
                Care::Food(_) => 4,
                Care::Play(_) => 8,
                Care::Answer => 16,
                Care::Sit => 32,
            };
        }
        if self.level <= 0.0 {
            self.level = 0.5;
            self.due = self.due.max(RESCUED - v);
        }
        let had = if matches!(c, Care::Food(_)) && v > 0.0 && self.lent.take().is_some() { RESCUED } else { 0.0 };
        self.due += (v - had).max(0.0);
        self.sort();
        v
    }

    /// How springy its flesh is: 0.9 on an ordinary day, at 70; from there on down it gets limp, at first hardly, and
    /// then with every point more.
    pub fn spirit(&self) -> f32 {
        let down = 1.0 - ((self.shown - 5.0) / 65.0).clamp(0.0, 1.0);
        0.9 - 0.35 * down * down + 0.2 * smooth(75.0, 90.0, self.shown)
    }
    /// How much colour has gone out of it, 0 to 1.
    pub fn pale(&self) -> f32 {
        0.75 * smooth(32.0, 0.0, self.shown)
    }

    /// The mood in its face and its posture, under whatever it is doing: seen all the way down, long before it is bad.
    /// Weighs as much as the act leaves to life.
    pub fn wear(&self, p: &mut Pose) {
        let k = p.life;
        let (low, sad, glad) = (smooth(75.0, 35.0, self.shown), smooth(34.0, 4.0, self.shown), smooth(76.0, 90.0, self.shown));
        mien::SMILE.under(p, glad * k);
        mien::LOW.under(p, low * (1.0 - sad) * k);
        mien::SAD.under(p, sad * k);
        // It hangs its head, and there is less and less air in it. (On an ordinary day it stands as it always does.)
        let low = smooth(70.0, 35.0, self.shown);
        p.head.x -= (0.10 * low + 0.14 * sad - 0.04 * glad) * k;
        p.crane.y -= (0.012 * low + 0.018 * sad) * k;
        p.lean.x -= (0.02 * low + 0.05 * sad) * k;
        p.squash *= 1.0 - (0.020 * low + 0.045 * sad) * k;
        p.tuft = p.tuft.max(LIMP * (0.85 * sad * k));
        p.tail.y += (0.35 * glad - 0.25 * low) * k;
        p.tail.x *= 1.0 + 0.8 * glad * k;
        // It has only one belly. If a meal has made it round before (see pet.rs), a game adds half as much to that; and the
        // wings, which no longer hang down straight beside it, go up by what is really to be seen.
        p.belly = p.belly.max(self.belly * (1.0 - 0.5 * self.plump()));
        for w in &mut p.wing {
            w.raise += 0.40 * p.belly * smooth(0.9, 0.2, w.raise);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// So many hours after a Monday began for it at nine. Days on this calendar have 24 hours of their own.
    fn at(h: f64) -> Now {
        Now { unix: 1.8e9 + h * HOUR, day: 1 + (h / 24.0) as u8, month: 3, ..Now::default() }
    }
    /// Somebody is there and does not care: hours until it is at zero.
    fn hours(from: f32, clingy: u8) -> f64 {
        let s = Settings { clingy, ..Settings::default() };
        let mut m = Mood::new(at(0.0));
        m.level = from;
        let mut h = 0.0;
        while m.level > 0.0 && h < 400.0 {
            h += 0.05;
            m.tick(at(h), &s, &World::default(), false, false);
        }
        h
    }
    fn wait(m: &mut Mood, from: f64, to: f64, w: World, asleep: bool, hidden: bool) {
        let mut h = from;
        while h < to {
            h += 0.05;
            m.tick(at(h), &Settings::default(), &w, asleep, hidden);
        }
    }

    /// Whoever leaves it alone for three hours can see that it minds, not only read it: every ten points less show.
    #[test]
    fn every_ten_points_show() {
        let worn = |level: f32| {
            let m = Mood { shown: level, ..Mood::new(at(0.0)) };
            let mut p = Pose::default();
            m.wear(&mut p);
            (p.head.x, p.face.smile, p.face.eye[0].open(), p.face.blush, m.spirit())
        };
        let mut was = worn(92.0);
        for level in [73.0, 63.0, 53.0, 43.0, 33.0, 23.0, 13.0, 3.0] {
            let p = worn(level);
            assert!(p.0 < was.0 && p.1 < was.1 && p.4 <= was.4, "at {level}: {p:?} after {was:?}");
            let seen = (was.0 - p.0) * 5.0 + (was.1 - p.1) + (was.2 - p.2) + (was.3 - p.3);
            assert!(seen > 0.10, "at {level} nobody sees a difference: {seen}");
            was = p;
        }
    }

    #[test]
    fn some_hours_alone_make_it_sadder_and_days_make_it_go() {
        let mut m = Mood::new(at(0.0));
        let mut was = 0.0;
        for (h, level) in [(2.0, 70.0), (3.0, 66.0), (4.0, 62.0), (6.0, 54.0), (7.0, 50.0), (8.0, 46.0)] {
            wait(&mut m, was, h, World::default(), false, false);
            was = h;
            assert!((m.level - level).abs() < 0.6, "after {h} hours: {} and not {level}", m.level);
        }
        let h = hours(70.0, 1);
        assert!((24.0..36.0).contains(&h), "{h}");
        assert!(hours(70.0, 2) < h && hours(70.0, 0) > h);
    }

    #[test]
    fn nobody_there_asleep_or_switched_off_never_ends_in_gloom() {
        let nobody = World { quiet: 9999.0, ..World::default() };
        let mut m = Mood::new(at(0.0));
        wait(&mut m, 0.0, 200.0, nobody, false, false);
        assert_eq!(m.level, MISSES);
        let mut m = Mood::new(at(0.0));
        wait(&mut m, 0.0, 200.0, World::default(), false, true);
        assert_eq!(m.level, MISSES);
        let mut m = Mood::new(at(0.0));
        wait(&mut m, 0.0, 200.0, World::default(), true, false);
        assert_eq!(m.level, 70.0);
        for from in [70.0, 40.0, 3.0] {
            let mut m = Mood::new(at(0.0));
            m.level = from;
            m.tick(at(400.0), &Settings::default(), &World::default(), false, false);
            assert!(m.level >= from && m.level <= from.max(RESTED), "{from} became {}", m.level);
        }
    }

    #[test]
    fn the_clock_may_be_set_anyhow() {
        for jump in [12.0, 24.0 * 365.0, -24.0 * 365.0, -3.0] {
            let mut m = Mood::new(at(0.0));
            wait(&mut m, 0.0, 1.0, World::default(), false, false);
            for i in 0..100 {
                let n = Now { unix: at(1.0).unix + jump * HOUR + i as f64, day: 9, month: 7, ..Now::default() };
                m.tick(n, &Settings::default(), &World::default(), false, false);
            }
            assert_eq!(m.level, 70.0, "after a jump of {jump} hours");
        }
    }

    #[test]
    fn one_pinch_a_day_keeps_it_at_home() {
        for clingy in 0..3 {
            let s = Settings { clingy, ..Settings::default() };
            let mut m = Mood::new(at(0.0));
            for day in 0..25 {
                let morning = day as f64 * 24.0;
                m.care(Care::Pinch, at(morning));
                let mut h = morning;
                while h < morning + 9.0 {
                    h += 0.05;
                    m.tick(at(h), &s, &World::default(), false, false);
                    assert!(m.level >= KIND - 0.01, "day {day}: {}", m.level);
                }
            }
        }
    }

    #[test]
    fn kindness_counts_but_cannot_be_farmed() {
        let mut m = Mood::new(at(0.0));
        m.level = 30.0;
        let got: f32 = (0..40).map(|_| m.care(Care::Pinch, at(0.0))).sum();
        assert_eq!(got, SMALL);
        assert_eq!(m.care(Care::Food(false), at(0.0)), 18.0);
        assert_eq!(m.care(Care::Food(false), at(0.5)), 9.0);
        assert_eq!([m.care(Care::Food(true), at(0.6)), m.care(Care::Food(false), at(0.6))], [MORSEL; 2]);
        // The computer has not slept in between: that would do it good, too.
        m.last = at(0.6).unix;
        for i in 0..200 {
            m.tick(Now { unix: at(0.6).unix + i as f64 * 0.05, ..at(0.6) }, &Settings::default(), &World::default(), false, false);
        }
        assert!((m.level - 76.0).abs() < 1.5, "{}", m.level);
    }

    #[test]
    fn any_kindness_lifts_it_out_of_gloom_but_not_all_the_way() {
        let mut m = Mood::new(at(0.0));
        m.set(0.0);
        assert_eq!(m.band(), Band::Gloom);
        m.care(Care::Pinch, at(0.0));
        for i in 0..200 {
            m.tick(Now { unix: at(0.0).unix + i as f64 * 0.05, ..at(0.0) }, &Settings::default(), &World::default(), false, false);
        }
        assert!((m.level - RESCUED).abs() < 0.6, "{}", m.level);
        assert_eq!(m.band(), Band::Sad);
    }

    #[test]
    fn three_kindnesses_make_up_for_everything() {
        let mut m = Mood::new(at(0.0));
        m.home(at(0.0));
        for c in [Care::Pinch, Care::Pinch, Care::Food(false)] {
            m.care(c, at(0.1));
            assert!(!m.made_up());
        }
        m.care(Care::Rub, at(0.2));
        assert!(m.made_up() && !m.made_up());
        for i in 0..200 {
            m.tick(Now { unix: at(0.2).unix + i as f64 * 0.05, ..at(0.2) }, &Settings::default(), &World::default(), false, false);
        }
        assert!(m.level > MADE_UP - 1.0, "{}", m.level);
    }

    #[test]
    fn a_band_does_not_flicker() {
        let mut m = Mood::new(at(0.0));
        m.set(51.0);
        let mut changes = 0;
        let mut was = m.band();
        for i in 0..100 {
            m.set(50.0 + if i % 2 == 0 { 1.5 } else { -1.5 });
            changes += (m.band() != was) as u32;
            was = m.band();
        }
        assert_eq!(changes, 0);
        m.set(40.0);
        assert_eq!(m.band(), Band::Low);
        m.set(90.0);
        assert_eq!(m.band(), Band::Happy);
    }
}
