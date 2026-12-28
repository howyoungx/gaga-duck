//! Whole days with GAGA, told quickly: the clock runs twenty times as fast as its body.
use gaga_core::pet::{Pet, World};
use gaga_core::util::Now;

struct Days {
    pet: Pet,
    now: Now,
    log: Vec<(f64, &'static str)>,
}

/// Monday, 9 o'clock.
fn monday() -> Now {
    Now { unix: 1_800_262_800.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 }
}

impl Days {
    fn new(seed: u64) -> Self {
        let mut pet = Pet::new(seed, monday());
        pet.memory.born = monday().unix - 1e6;
        pet.begin();
        Days { pet, now: monday(), log: vec![] }
    }
    fn hours(&self) -> f64 {
        (self.now.unix - monday().unix) / 3600.0
    }
    /// Lives on for so many hours; people sit at the computer from 9 to 18 on weekdays.
    fn live(&mut self, hours: f64, mut each: impl FnMut(&mut Pet, &Now)) {
        let until = self.now.unix + hours * 3600.0;
        let mut quiet = 0.0;
        while self.now.unix < until {
            self.now = clock(self.now.unix + 5.0);
            let work = (9..18).contains(&self.now.hour) && (1..=5).contains(&self.now.weekday);
            quiet = if work { 30.0 } else { quiet + 5.0 };
            self.pet.world = World { quiet, typing: false, hush: false };
            each(&mut self.pet, &self.now);
            self.pet.tick(0.25, self.now);
            self.pet.cues();
            self.pet.asks();
            assert!(self.pet.mood.level.is_finite() && self.pet.spot.is_finite());
            let d = self.pet.doing();
            if self.log.last().is_none_or(|l| l.1 != d) {
                self.log.push((self.hours(), d));
            }
        }
    }
    fn first(&self, what: &str) -> Option<f64> {
        self.log.iter().find(|l| l.1 == what).map(|l| l.0)
    }
}

/// The clock at a moment, to the second.
fn clock(unix: f64) -> Now {
    let m = monday();
    Now { unix, ..m.later(((unix - m.unix) / 60.0).floor() * 60.0) }
}

#[test]
fn it_does_not_sleep_in_all_day() {
    // Friday evening until Saturday noon, and nobody comes.
    let mut d = Days::new(4);
    d.live(4.0 * 24.0 + 12.0, |_, _| {});
    let mut up = None;
    d.live(18.0, |p, n| {
        if up.is_none() && n.weekday == 6 && !p.asleep() {
            up = Some(n.minutes());
        }
    });
    let up = up.expect("it never got up");
    assert!((11 * 60 + 25..11 * 60 + 40).contains(&up), "it got up at {}:{:02}", up / 60, up % 60);
}

#[test]
fn it_sleeps_at_night_and_gets_up_in_the_morning() {
    let mut d = Days::new(1);
    let mut wrong = 0;
    d.live(48.0, |p, n| {
        let m = n.minutes();
        // It sleeps in until somebody comes at nine. A quarter of an hour for the way to bed and out of it.
        let deep = !(8 * 60 + 45..22 * 60 + 45).contains(&m);
        let day = (9 * 60 + 15..22 * 60 + 15).contains(&m);
        if deep && !p.asleep() || day && p.asleep() {
            wrong += 1;
        }
    });
    assert_eq!(wrong, 0, "{:?}", d.log);
}

#[test]
fn left_alone_for_days_it_goes_away_and_comes_back() {
    let mut d = Days::new(2);
    let mut lowest = 100.0f32;
    d.live(24.0 * 7.0, |p, _| lowest = lowest.min(p.mood.level));
    let (gloom, leave, back) = (d.first("gloom"), d.first("leave").or(d.first("away")), d.first("back"));
    assert!(lowest <= 0.0, "never at zero: {lowest}");
    let (gloom, leave) = (gloom.expect("gloom"), leave.expect("leave"));
    assert!((20.0..100.0).contains(&gloom), "gloom after {gloom} hours");
    assert!(leave >= gloom);
    let out = back.expect("back") - leave;
    assert!((0.3..1.2).contains(&out), "away for {out} hours");
    assert!(d.pet.memory.trips >= 1);
}

#[test]
fn a_little_care_every_day_is_enough() {
    use gaga_core::mood::Care;
    let mut d = Days::new(3);
    d.live(24.0 * 14.0, |p, n| {
        if n.minutes() == 12 * 60 + 30 && n.unix % 60.0 < 5.0 && (1..=5).contains(&n.weekday) {
            p.mood.care(Care::Food(false), *n);
            for _ in 0..5 {
                p.mood.care(Care::Pinch, *n);
            }
        }
    });
    assert_eq!(d.pet.memory.trips, 0);
    assert!(d.pet.mood.level > 25.0, "{}", d.pet.mood.level);
}

/// Working days on which the computer is on from 9 to 18 and switched off at night and at weekends.
/// Returns the day of the first trip.
fn office(seed: u64, clingy: u8, days: u32, mut each: impl FnMut(&mut Pet, &Now)) -> Option<u32> {
    let mut kept: Option<String> = None;
    for day in 0..days {
        if day % 7 >= 5 {
            continue;
        }
        let start = clock(monday().unix + day as f64 * 86_400.0);
        let mut d = Days { pet: Pet::new(seed + day as u64, start), now: start, log: vec![] };
        match &kept {
            Some(k) => d.pet.load(k),
            None => d.pet.memory.born = start.unix - 1e6,
        }
        d.pet.settings.clingy = clingy;
        d.pet.begin();
        d.live(9.0, &mut each);
        if d.pet.memory.trips > 0 {
            return Some(day);
        }
        kept = Some(d.pet.save());
    }
    None
}

#[test]
fn a_pinch_a_day_keeps_it_at_home() {
    use gaga_core::mood::Care;
    for clingy in 0..3 {
        let gone = office(40, clingy, 28, |p, n| {
            if (n.hour, n.minute) == (9, 5) && n.unix % 60.0 < 5.0 {
                p.mood.care(Care::Pinch, *n);
            }
        });
        assert_eq!(gone, None, "clingy {clingy}");
    }
}

#[test]
fn not_cared_for_at_all_it_goes_in_the_first_week() {
    let day = office(50, 1, 12, |_, _| {});
    assert!(matches!(day, Some(2..=4)), "{day:?}");
    let clinging = office(60, 2, 12, |_, _| {});
    assert!(clinging < day, "{clinging:?}");
}
