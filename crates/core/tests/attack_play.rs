//! Attacks on what people do with it: games, sitting with it, quiet company, presents, and its going away. Can its mood be
//! pumped up, does it get stuck between two things, does anything get lost or come twice?
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::{Ask, Pointer, Settings, World};
use gaga_core::pond::Trip;
use gaga_core::util::{Now, Rng};

/// Something is chosen from its menu.
fn choose(l: &mut Life, id: u32) {
    l.p.menu();
    l.go(0.5);
    l.p.command(id);
    l.p.menu_closed();
}
/// Seconds until it does that, up to so many.
fn until(l: &mut Life, most: f64, f: impl Fn(&Life) -> bool) -> Option<f64> {
    let from = l.now.unix;
    while l.now.unix - from < most {
        if f(l) {
            return Some(l.now.unix - from);
        }
        l.step(0.25);
    }
    None
}
/// No heart left, and it has just begun to go: so many seconds ago.
fn packs(l: &mut Life, now: Now, secs: f64) {
    l.again(now, None);
    l.p.mood.set(0.0);
    l.p.play(acts::by_name("leave", "").unwrap(), 0.3);
    l.go(secs);
    assert_eq!(l.p.doing(), "leave");
    l.forget();
}

/// In the middle of a game, or of an hour with it, they choose bed for it: it does not play on for minutes.
#[test]
fn sent_to_bed_it_stops_playing() {
    let mut l = Life::new(at(0, 15, 0));
    for (id, what) in [(id::ROPE, "rope"), (id::CATCH, "catch"), (id::DO, "gym"), (id::SIT, "sit")].into_iter().filter(|w| offered(w.0)) {
        for (hour, after) in [(15, 1.0), (15, 7.0), (23, 3.0), (23, 14.0)] {
            l.again(at(0, hour, 0), None);
            l.p.mood.set(30.0);
            if hour == 23 {
                l.go(5.0);
                assert!(l.p.asleep());
            }
            l.p.command(id);
            assert!(until(&mut l, 20.0, |l| l.p.doing() == what).is_some(), "{:?}", l.did);
            let q = l.p.spot - Vec2::new(0.0, 1.5 * l.p.unit());
            l.p.pointer(Pointer::Move(q));
            l.go(after);
            assert_eq!(l.p.doing(), what);
            l.forget();
            choose(&mut l, id::BED);
            let t = until(&mut l, 400.0, |l| l.p.doing() == "sleep");
            assert!(t.is_some_and(|t| t < 4.0), "{what} at {hour}: off to bed after {t:?} s, {:?}", l.did);
            l.go(60.0);
            assert!(l.p.asleep(), "{what} at {hour}: {:?}", l.did);
            // They have thought better of it: that holds, too.
            for id in [id::UP, id, id::BED, id] {
                l.p.command(id);
                l.step(0.25);
            }
            l.go(9.0);
            assert_eq!(l.p.doing(), what, "{what} at {hour}: {:?}", l.did);
        }
    }
}

/// It shoulders its bundle, and they choose something for it that has nothing to do with that: it is not to stay for four
/// seconds, and then go after all.
#[test]
fn whoever_keeps_it_here_has_kept_it() {
    let mut l = Life::new(at(0, 14, 0));
    for after in [0.5, 6.0, 12.0, 14.0] {
        for id in [id::BED, id::UP, id::SIT, id::EAT, id::QUIET] {
            packs(&mut l, at(0, 14, 0), after);
            choose(&mut l, id);
            // (Sitting with it counts by the minute, a meal when it is down.)
            l.go(if id == id::SIT { 65.0 } else if id == id::EAT { 15.0 } else { 8.0 });
            assert!(l.level() >= 9.0, "{id} after {after} s: {}", l.level());
            if id == id::BED {
                assert!(until(&mut l, BED, |l| l.p.asleep()).is_some(), "after {after} s: {:?}", l.did);
            }
            l.go(5400.0);
            assert_eq!((l.p.memory.trips, l.did("away")), (0, false), "{id} after {after} s: {:?}", l.did);
        }
    }
}

/// Once the reeds have closed behind it, it is gone: a meal does not pull it out of thin air again. What people do then
/// reaches it at the pond, and it is at the pond when the program starts again.
#[test]
fn among_the_reeds_it_is_gone() {
    let mut l = Life::new(at(0, 14, 0));
    for id in [id::EAT, id::SIT, id::ROPE, id::CATCH, id::DO, id::QUIET, id::BED, id::SHOW].into_iter().filter(|i| offered(*i)) {
        packs(&mut l, at(0, 14, 0), 14.0);
        assert!(until(&mut l, 9.0, |l| l.p.gone().is_some()).is_some() && l.p.doing() == "leave", "{:?}", l.did);
        l.p.command(id);
        l.go(30.0);
        assert!(l.p.doing() == "away" && l.did.len() <= 2, "{id}: {:?}", l.did);
        let t = l.p.memory.trip.as_ref().unwrap();
        assert_eq!((t.snack, t.calls), (id == id::EAT, !matches!(id, id::EAT | id::SHOW) as u8), "{id}");
    }
    packs(&mut l, at(0, 14, 0), 14.0);
    until(&mut l, 9.0, |l| l.p.gone().is_some());
    l.restart(20.0);
    l.go(5.0);
    assert_eq!((l.p.doing(), l.p.memory.trips), ("away", 1), "{:?}", l.did);
}

/// It has found something for them, and before it could give it, it goes to the pond and brings something else: two things.
#[test]
fn a_present_that_had_to_wait_is_not_lost() {
    let mut l = Life::new(at(0, 14, 0));
    for k in 0..8 {
        l.again(at(0, 14, 0), None);
        l.p.memory.gift = Some(k);
        l.p.memory.trip = Some(Trip { until: l.now.unix + 1.0, ..Trip::new(l.now.unix - 3600.0, false) });
        l.go(90.0);
        let m = &l.p.memory;
        assert!(l.did("back") && l.did("give") && m.gift.is_none(), "{:?}", l.did);
        assert!(m.souvenirs.len() == 2 && m.souvenirs.contains(&k) && m.souvenirs[0] != m.souvenirs[1], "{k}: {:?}", m.souvenirs);
    }
}

/// What a game is worth does not depend on how often they look into the menu meanwhile.
#[test]
fn a_game_in_pieces_is_one_game() {
    let mut l = Life::new(at(0, 14, 0));
    let mut gains = vec![];
    // (After every look it counts to three before it goes on.)
    for every in [600.0, 9.0, 4.0] {
        l.again(at(0, 14, 0), None);
        l.p.mood.set(30.0);
        l.p.play(acts::by_name("catch", "itself").unwrap(), 0.3);
        let (from, mut last) = (l.now.unix, l.now.unix);
        while l.p.doing() == "catch" {
            l.step(1.0 / 30.0);
            assert!(l.now.unix - from < 400.0, "every {every} s: it does not come to an end");
            if l.now.unix - last > every {
                last = l.now.unix;
                choose(&mut l, u32::MAX);
            }
        }
        l.go(5.0);
        assert_eq!(l.p.save().matches("\ngame ").count(), 1, "every {every} s");
        gains.push((l.level() - 30.0, l.p.memory.catch_best));
    }
    // (It gets nearly everything, so that this is nearly the most there is.)
    for (gain, n) in &gains {
        assert!((gain - (4.0 + *n as f32 / 2.5).min(25.0)).abs() < 0.5 && *n > 40, "{gains:?}");
    }
}

/// All the small things at once, for ten minutes: sitting with it over and over, quiet company on and off, the kernels in
/// the egg. More than fifteen points there are not.
#[test]
fn small_things_do_not_add_up() {
    let mut l = Life::new(at(0, 14, 0));
    l.p.mood.set(30.0);
    let (from, before) = (l.now.unix, l.level());
    while l.now.unix - from < 540.0 {
        for id in [id::SIT, id::QUIET, id::ENOUGH, id::QUIET + 1] {
            l.p.command(id);
            l.go(3.0);
        }
        l.p.memory.quiet = l.now.unix;
        for _ in 0..40 {
            let q = l.belly() + Vec2::new(((l.now.unix * 7.0) as f32).sin() * 90.0, 40.0);
            l.p.pointer(Pointer::Down(q));
            l.step(0.25);
            l.p.pointer(Pointer::Up(q));
            l.step(0.25);
        }
    }
    l.go(3.0);
    assert!((10.0..=15.5).contains(&(l.level() - before)), "{} points", l.level() - before);
}

/// Sad, it keeps to its puddle; low, it sits about more than others do. Somebody was kind: then it gets up.
#[test]
fn how_it_feels_can_be_seen() {
    let mut l = Life::new(at(0, 10, 0));
    let mut sits = |level: f32, w: World| {
        l.again(at(0, 10, 0), None);
        l.p.world = w;
        l.p.mood.set(level);
        // It has been some time since anybody was kind to it.
        l.p.mood.pass(0.0, &Settings::default());
        let mut n = 0;
        for _ in 0..4 * 3600 {
            l.step(0.25);
            n += (l.p.doing() == "low") as usize;
            l.p.mood.level = level;
        }
        n as f32 / (4.0 * 3600.0)
    };
    let (sad, low, calm) = (sits(10.0, there(3.0)), sits(35.0, there(3.0)), sits(65.0, there(3.0)));
    assert!(sad > 0.9 && (0.1..0.6).contains(&low) && calm == 0.0, "of its time it sits there: {sad}, {low}, {calm}");
    // Nobody sees it in front of a film, and it does not move while they write.
    let (film, writes) = (sits(35.0, World { hush: true, ..there(3.0) }), sits(35.0, World { typing: true, ..there(0.5) }));
    assert_eq!((film, writes), (0.0, 0.0));
    // Pinched, it does not go on as if nothing had happened.
    l.again(at(0, 10, 0), None);
    l.p.mood.set(10.0);
    l.p.mood.pass(0.0, &Settings::default());
    l.go(120.0);
    assert_eq!(l.p.doing(), "low", "{:?}", l.did);
    let q = l.belly();
    l.p.pointer(Pointer::Down(q));
    l.go(0.25);
    l.p.pointer(Pointer::Up(q));
    assert!(until(&mut l, 60.0, |l| l.p.doing() != "low").is_some(), "{:?}", l.did);
    l.forget();
    l.go(600.0);
    assert!(!l.did("low"), "{:?}", l.did);
}

/// Behind the edge of the screen it loses all heart while they write: it does not leap onto their page for that.
#[test]
fn it_does_not_leap_into_their_writing() {
    let mut l = Life::new(at(0, 14, 0));
    l.p.spot.x = 1870.0;
    l.p.come_home();
    l.p.play(acts::by_name("edge", "right").unwrap(), 0.0);
    l.go(5.0);
    l.p.world = World { typing: true, ..there(0.5) };
    l.p.mood.set(0.0);
    l.forget();
    l.go(300.0);
    assert!(l.did.iter().all(|d| d.1 == "edge"), "{:?}", l.did);
    l.p.world = there(3.0);
    l.go(5.0);
    assert_eq!(l.p.doing(), "gloom", "{:?}", l.did);
}

/// Two days with somebody who tries everything, again and again, and shuts the computer down in the middle of it. Every trip
/// and every find is one present, neither more nor less; every night it is in bed, or at the pond; every morning it is up.
#[test]
fn two_days_with_somebody_restless() {
    let (mut l, mut trips) = (Life::new(at(0, 9, 0)), 0);
    for seed in 0..4 {
        let mut r = Rng::new(seed * 31 + 5);
        l.again(at(0, 9, 0), None);
        l.p.rng = Rng::new(seed);
        let (mut due, mut seen) = (0, (0.0, 0));
        let mut told = vec![];
        for day in 0..2 {
            let mut heartless = r.range(1.0, 8.0) as f64 * HOUR;
            while l.now.unix < at(day, 24, 30).unix {
                let what = r.below(20);
                match what {
                    0..=8 => {
                        // (All but its hours, and the time machine.)
                        let all: Vec<_> = choices(&l.p.menu()).into_iter().map(|c| c.0).filter(|c| *c < id::BEDS).collect();
                        let c = *r.pick(&all);
                        l.p.command(c);
                        l.p.menu_closed();
                        told.push((l.now.unix, c));
                    }
                    9..=11 => {
                        let q = l.belly();
                        l.p.pointer(Pointer::Down(q));
                        if what == 11 {
                            for i in 1..=8 {
                                l.p.pointer(Pointer::Move(q - Vec2::new(30.0, 40.0) * i as f32));
                                l.step(0.1);
                            }
                        }
                        l.step(0.25);
                        l.p.pointer(Pointer::Up(l.p.spot));
                    }
                    12..=15 => l.p.world = World { quiet: *r.pick(&[0.5, 3.0, 20.0, 60.0, 400.0, 5000.0]), typing: r.chance(0.2), hush: r.chance(0.1) },
                    16 => {
                        let gone = *r.pick(&[5.0, 90.0, 2000.0]);
                        l.restart(gone);
                    }
                    _ => l.p.world = there(1.0),
                }
                if l.now.unix > at(day, 9, 0).unix + heartless {
                    // The two days that must lie between two trips are over at once.
                    heartless = 1e9;
                    l.p.mood.set(0.0);
                    (l.p.memory.home, seen.0) = (0.0, 0.0);
                    l.p.world = there(1.0);
                    l.quick(1500.0, 1.0);
                }
                for _ in 0..r.below(400) {
                    l.step(1.0);
                    for a in std::mem::take(&mut l.asked) {
                        match a {
                            Ask::Hide => l.p.hidden = true,
                            Ask::Show => l.p.hidden = false,
                            Ask::Quit => l.restart(300.0),
                            _ => {}
                        }
                    }
                    let m = &l.p.memory;
                    let now = (m.home, m.found);
                    due += (now.0 != seen.0) as usize + (now.1 != seen.1) as usize;
                    trips += (now.0 != seen.0) as usize;
                    seen = now;
                    let has = m.souvenirs.len() + m.gift.is_some() as usize;
                    assert_eq!(has, due, "seed {seed}, {}: {:?}, {:?} and {:?}, last chosen {:?}", l.now.minutes() as f32 / 60.0, l.did.last(), m.souvenirs, m.gift, told.last());
                }
                sane(&l, "restless");
                l.did.clear();
            }
            (l.p.world, l.p.hidden) = (there(5000.0), false);
            l.quick(3.0 * HOUR, 5.0);
            assert!(l.p.asleep() || l.p.gone().is_some(), "seed {seed}, night {day}: it does {}", l.p.doing());
            l.quick(at(day + 1, 8, 50).unix - l.now.unix, 5.0);
            l.p.world = there(1.0);
            l.go(300.0);
            assert!(!l.p.asleep(), "seed {seed}, after night {day}: it does {}", l.p.doing());
        }
    }
    // (It does not go while it is hidden, or sits on its egg.)
    assert!(trips >= 3, "it went {trips} times only");
}

/// Sad, it says so and asks for company; then somebody turns its clock on to the night. In bed it does not say it any more.
#[test]
fn what_it_was_saying_stays_in_the_hour_it_was_said_in() {
    let mut l = Life::new(at(0, 15, 0));
    choose(&mut l, id::DAYS);
    let sad = until(&mut l, 120.0, |l| l.p.words().is_some()).map(|_| l.p.words().unwrap().to_string()).expect("not a word for two minutes");
    for hour in [id::EVENING, id::NOW] {
        l.p.command(hour);
        l.go(0.5);
        assert_ne!(l.p.words(), Some(sad.as_str()), "still said after the jump");
    }
}
