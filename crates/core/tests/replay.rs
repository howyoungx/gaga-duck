//! People of all kinds live with it for weeks, told quickly. Whoever is kind to it every day must not have a duck that is
//! low most of the time; whoever never is must see it go one day, whatever hours they keep. What comes out stands in
//! docs/design.md, chapter 4. The whole table: `cargo test --test replay -- --ignored --nocapture`.
mod common;
use common::*;
use gaga_core::brain::night;
use gaga_core::mood::{Band, Care, Mood};
use gaga_core::pet::Settings;

/// Somebody who is at the computer from one hour to another, and is kind to it at a certain hour, if at all.
struct Person {
    from: f64,
    to: f64,
    /// Every day, or only from Monday to Friday.
    weekends: bool,
    kind: Option<(f64, Care)>,
}

const PINCH: Care = Care::Pinch;
const MEAL: Care = Care::Food(false);

fn office(at: f64, kind: Care) -> Person {
    Person { from: 9.0, to: 18.0, weekends: false, kind: Some((at, kind)) }
}

impl Person {
    /// Three weeks, after a first one in which they get used to each other: the part of their time together in which it
    /// is happy, calm, low, sad, without any heart; and the part in which its mood is below 50, to the point.
    fn weeks(&self, s: &Settings) -> ([f32; 5], f32) {
        let start = |day: i64| at(day, 0, 0).later(self.from * HOUR);
        let mut m = Mood::new(start(0));
        let (mut last, mut all, mut below, mut bands) = (start(0).unix, 0.0f32, 0.0f32, [0.0f32; 5]);
        for day in (0..28).filter(|d| self.weekends || d % 7 < 5) {
            // Switched off since.
            let mut now = start(day);
            m.off(now.unix - last, now);
            for minute in 0..((self.to - self.from) * 60.0) as i64 {
                now = start(day).later(minute as f64 * 60.0);
                if let Some((_, c)) = self.kind.filter(|k| ((k.0 - self.from) * 60.0) as i64 == minute) {
                    m.care(c, now);
                }
                let asleep = night(s, &now);
                m.tick(now, s, &there(20.0), asleep, false);
                if day >= 7 && !asleep {
                    all += 1.0;
                    below += (m.level < 50.0) as u8 as f32;
                    bands[4 - m.band() as usize] += 1.0;
                }
            }
            last = now.unix;
        }
        (bands.map(|b| b / all), below / all)
    }

    /// On which of their days it goes to the pond, the first one is 1. They never care.
    fn goes(&self, l: &mut Life, clingy: u8) -> Option<i64> {
        assert!(self.kind.is_none());
        let start = |day: i64| at(day, 0, 0).later(self.from * HOUR);
        l.again(start(0), None);
        let mut days = 0;
        for day in (0..60).filter(|d| self.weekends || d % 7 < 5) {
            days += 1;
            if day > 0 {
                l.restart(start(day).unix - l.now.unix);
            }
            l.p.settings.clingy = clingy;
            l.p.world = there(20.0);
            while l.now.unix < start(day).unix + (self.to - self.from) * HOUR {
                l.step(20.0);
                if l.p.memory.trips > 0 {
                    return Some(days);
                }
            }
        }
        None
    }
}

/// Low, sad or worse.
fn low(b: &[f32; 5]) -> f32 {
    b[2] + b[3] + b[4]
}

/// Nine hours a day at the computer, and one pinch: low for two fifths of the time at most, and never sad. Whenever the
/// pinch comes.
#[test]
fn one_pinch_a_day_is_enough_for_most_of_the_day() {
    let s = Settings::default();
    for hour in [9.0 + 5.0 / 60.0, 11.0, 13.0, 15.0, 17.5] {
        let (b, below) = office(hour, PINCH).weeks(&s);
        assert!(low(&b) <= 0.40 && below <= 0.40, "pinched at {hour:.2}: happy to gloomy {b:.2?}, below 50 for {below:.2} of the time");
        assert_eq!(b[3] + b[4], 0.0, "pinched at {hour:.2}: {b:.2?}");
    }
    // Twelve hours, every day of the week.
    let (b, _) = Person { from: 9.0, to: 21.0, weekends: true, kind: Some((9.0 + 5.0 / 60.0, PINCH)) }.weeks(&s);
    assert!(low(&b) <= 0.41 && b[3] + b[4] == 0.0, "twelve hours a day: {b:.2?}");
}

/// A meal at noon, or an evening of three hours with a pinch in it: it is never low.
#[test]
fn a_meal_a_day_keeps_it_content() {
    let s = Settings::default();
    let evening = Person { from: 19.0, to: 22.0, weekends: true, kind: Some((20.0, PINCH)) };
    for (what, p) in [("a meal", office(12.5, MEAL)), ("an evening", evening)] {
        let (b, _) = p.weeks(&s);
        assert!(low(&b) < 0.01, "{what}: {b:.2?}");
    }
}

/// Hours without a kind word show: it sits down and sighs. Whoever is kind to it once a day must not see that all the time:
/// twice in nine hours at most, and in less than one minute of a hundred.
#[test]
fn who_is_kind_once_a_day_hardly_ever_sees_it_wilt() {
    let mut l = Life::new(monday());
    for (hour, minute, kind) in [(9, 5, PINCH), (12, 30, MEAL), (16, 0, PINCH)] {
        l.again(at(0, 9, 0), None);
        l.p.world = there(20.0);
        let (mut wilts, mut all) = (0, 0);
        while l.now.unix < at(0, 18, 0).unix {
            if l.now.unix == at(0, hour, minute).unix {
                l.p.mood.care(kind, l.now);
            }
            l.step(0.25);
            wilts += (l.p.doing() == "wilt") as u32;
            all += 1;
        }
        let times = l.did.iter().filter(|d| d.1 == "wilt").count();
        assert!((1..=2).contains(&times) && wilts * 100 < all, "{kind:?} at {hour}:{minute:02}: {times} times, {wilts} of {all} moments");
    }
}

/// Never a kind word. Two or three hours in the evening are enough to see it go within a month, half a day within a week.
#[test]
fn who_never_cares_sees_it_go_whatever_hours_they_keep() {
    let mut l = Life::new(monday());
    for (from, to, weekends, most) in [(9.0, 18.0, false, 5), (9.0, 13.0, false, 10), (19.5, 22.5, true, 21), (20.0, 22.5, true, 21), (20.0, 22.0, true, 21), (20.0, 23.0, true, 21), (20.5, 23.0, true, 21), (21.0, 23.0, true, 21)] {
        let day = Person { from, to, weekends, kind: None }.goes(&mut l, 1);
        assert!(day.is_some_and(|d| (2..=most).contains(&d)), "at the computer from {from} to {to}: it goes on day {day:?}");
    }
}

/// The first meal counts in full, the second for a half, four more a little: it eats them all the same. The seventh it
/// pushes back. Two hours after the first there is room again.
#[test]
fn six_meals_and_no_more() {
    let mut m = Mood::new(monday());
    let at = |minutes: f64| monday().later(minutes * 60.0);
    let got: Vec<f32> = (0..8).map(|i| m.care(MEAL, at(i as f64 * 5.0))).collect();
    assert_eq!(got, [18.0, 9.0, 2.0, 2.0, 2.0, 2.0, 0.0, 0.0]);
    let mut m = Mood::new(monday());
    for i in 0..6 {
        assert!(!m.full(at(i as f64)), "full after {i} meals");
        m.care(Care::Food(true), at(i as f64));
    }
    assert!(m.full(at(6.0)) && m.full(at(119.0)));
    assert!(!m.full(at(121.0)));
    // Favourites: 24, 12 and then the same as anything else.
    let mut m = Mood::new(monday());
    assert_eq!([0.0, 1.0, 2.0].map(|i| m.care(Care::Food(true), at(i))), [24.0, 12.0, 2.0]);
}

/// Half an hour of peace in the morning; two hours after every kindness.
#[test]
fn a_day_begins_with_half_an_hour_of_peace() {
    let s = Settings::default();
    let mut m = Mood::new(at(0, 9, 0));
    m.care(PINCH, at(0, 9, 0));
    // Switched off from noon to the next morning.
    m.set(64.0);
    m.off(21.0 * HOUR, at(1, 9, 0));
    m.set(64.0);
    let go = |from: i64, to: i64, m: &mut Mood| {
        for i in from + 1..=to {
            m.tick(at(1, 9, i), &s, &there(20.0), false, false);
        }
        m.level
    };
    assert_eq!(go(0, 29, &mut m), 64.0);
    let hour = go(29, 90, &mut m);
    assert!((59.5..60.5).contains(&hour), "an hour and a half after it began the day: {hour}");
    m.care(PINCH, at(1, 10, 30));
    m.set(64.0);
    assert_eq!(go(90, 209, &mut m), 64.0);
    assert!(go(209, 270, &mut m) < 60.5);
}

/// Somebody was kind today: it sinks to 45 and no deeper, however long the day. On the next day, to 15.
#[test]
fn a_kind_day_has_a_floor() {
    let s = Settings { clingy: 2, ..Settings::default() };
    let mut m = Mood::new(at(0, 8, 0));
    m.care(PINCH, at(0, 8, 0));
    let mut lowest = 100.0f32;
    for i in 1..=14 * 60 {
        m.tick(at(0, 8, i), &s, &there(20.0), false, false);
        lowest = lowest.min(m.level);
    }
    assert_eq!(lowest, 45.0);
    // The next day nobody is.
    m.set(45.0);
    for i in 1..=14 * 60 {
        m.tick(at(1, 8, i), &s, &there(20.0), false, false);
    }
    assert_eq!(m.level, 15.0);
}

/// After a day with a kind word in it the night makes it well again, however low it was: in bed, or switched off. After
/// one without it does not.
#[test]
fn a_night_after_a_kind_day_makes_it_well() {
    let s = Settings::default();
    for (kind, off, evening, morning) in [(true, true, 45.0, 70.0), (true, false, 16.0, 70.0), (true, true, 16.0, 70.0), (false, true, 45.0, 45.0), (false, false, 45.0, 45.0)] {
        let mut m = Mood::new(at(0, 9, 0));
        // Nobody cared on the day before, and somebody was there.
        for i in 1..=60 {
            m.tick(at(0, 9, i), &s, &there(20.0), false, false);
        }
        for i in 1..=60 {
            m.tick(at(1, 9, i), &s, &there(20.0), false, false);
        }
        if kind {
            m.care(PINCH, at(1, 10, 0));
        }
        m.tick(at(1, 22, 30), &s, &there(20.0), true, false);
        m.set(evening);
        if off {
            m.off(9.0 * HOUR, at(2, 7, 30));
        } else {
            for i in 1..=540 {
                m.tick(at(1, 22, 30 + i), &s, &there(9999.0), true, false);
            }
        }
        assert!((m.level - morning).abs() < 0.3, "a kind word {kind}, switched off {off}: from {evening} to {} in the morning", m.level);
    }
}

/// There from seven in the evening until half past one, and kind to it at ten: that was today, also after midnight, and
/// the night does it good.
#[test]
fn a_day_does_not_end_while_people_are_still_up() {
    let s = Settings { bed: 60, wake: 600, ..Settings::default() };
    let mut m = Mood::new(at(0, 19, 0));
    for day in 0..14 {
        if day > 0 {
            m.off(17.5 * HOUR, at(day, 19, 0));
        }
        assert!(m.level >= 70.0, "on evening {day} it begins at {}", m.level);
        for i in 1..=390 {
            let now = at(day, 19, i);
            if i == 180 {
                m.care(PINCH, now);
            }
            m.tick(now, &s, &there(20.0), night(&s, &now), false);
            assert!(m.band() >= Band::Calm, "on evening {day}, {i} minutes later: {}", m.level);
        }
    }
}

/// For docs/design.md.
#[test]
#[ignore]
fn table() {
    let s = Settings::default();
    println!("happy calm low sad gloom | below 50");
    for (what, from, to, weekends) in [("Mon-Fri 9-18", 9.0, 18.0, false), ("every day 9-21", 9.0, 21.0, true), ("every day 19-22", 19.0, 22.0, true)] {
        for (at, kind) in [(from + 5.0 / 60.0, PINCH), ((from + to) / 2.0, PINCH), (to - 0.5, PINCH), ((from + to) / 2.0, MEAL)] {
            let (b, below) = Person { from, to, weekends, kind: Some((at, kind)) }.weeks(&s);
            let p = b.map(|v| (v * 100.0).round() as i32);
            println!("{what:16} {kind:?} at {:02.0}:{:02.0}: {p:?} | {:.0}", at.floor(), at.fract() * 60.0, below * 100.0);
        }
    }
    let mut l = Life::new(monday());
    println!("never cared for, it goes on day (easy, usual, clinging)");
    for (from, to, weekends) in [(9.0, 18.0, false), (9.0, 13.0, false), (19.5, 22.5, true), (20.0, 22.5, true), (20.0, 22.0, true), (20.0, 23.0, true), (20.5, 23.0, true), (21.0, 23.0, true), (21.25, 23.5, true)] {
        let days = [0, 1, 2].map(|c| Person { from, to, weekends, kind: None }.goes(&mut l, c));
        println!("{from}-{to} every day {weekends}: {days:?}");
    }
}
