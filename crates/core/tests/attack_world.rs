//! What happens to the computer around it: screens come and go, clocks jump, it is switched off, a film begins; at home
//! and while it is away at the pond.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::mood::Care;
use gaga_core::pet::{Area, Ask, Pointer, World};
use gaga_core::util::Now;

const fn area(x: f32, y: f32, w: f32, h: f32, scale: f32) -> Area {
    Area { x, y, w, h, scale }
}

/// What the program around it does when Windows says that the screens have changed.
fn screens(l: &mut Life, areas: &[Area]) {
    l.p.areas = areas.to_vec();
    l.p.spot = l.p.home;
    l.p.come_home();
}

/// How much of it a mouse can take hold of, in pixels.
fn reach(l: &mut Life) -> usize {
    let areas = l.p.areas.clone();
    let f = l.p.frame();
    let (w, h) = (f.body.w as i32, f.body.h as i32);
    let mut n = 0;
    for a in &areas {
        let (x0, x1) = ((a.x as i32 - f.x).clamp(0, w), ((a.x + a.w) as i32 - f.x).clamp(0, w));
        let (y0, y1) = ((a.y as i32 - f.y).clamp(0, h), ((a.y + a.h) as i32 - f.y).clamp(0, h));
        for y in y0..y1 {
            n += f.body.px[(y * w + x0) as usize..(y * w + x1).max(y * w + x0) as usize].iter().filter(|p| p[3] > 0).count();
        }
    }
    n
}

const SCREENS: [(&str, &[Area]); 11] = [
    ("a portrait one", &[area(0.0, 0.0, 1080.0, 1880.0, 1.0)]),
    ("the taskbar on top", &[area(0.0, 48.0, 1920.0, 1032.0, 1.0)]),
    ("the taskbar on the left", &[area(62.0, 0.0, 1858.0, 1080.0, 1.0)]),
    ("a small one to the left, higher up", &[area(-1366.0, -300.0, 1366.0, 728.0, 1.25)]),
    ("two of different scale", &[area(0.0, 0.0, 1920.0, 1040.0, 1.0), area(1920.0, -400.0, 3840.0, 2080.0, 2.0)]),
    ("a big one of high scale", &[area(0.0, 0.0, 3840.0, 2010.0, 3.0)]),
    ("two above one another", &[area(0.0, 1080.0, 1920.0, 1040.0, 1.0), area(300.0, 0.0, 1280.0, 1040.0, 1.0)]),
    ("less high than it is", &[area(0.0, 0.0, 800.0, 150.0, 1.0)]),
    ("less wide than it is", &[area(500.0, 500.0, 90.0, 600.0, 1.0)]),
    ("smaller than its head", &[area(10.0, 10.0, 40.0, 40.0, 1.0)]),
    ("the one it knows", &[DESK]),
];

/// In the middle of these the screens change.
const MIDDLE: [(&str, &str); 15] = [
    ("idle", ""), ("gesture", "shake"), ("gesture", "nap"), ("react", "belly"), ("walk", "-6,0"), ("walk", "9,-1"), ("edge", "left"), ("edge", "right"),
    ("sleep", "asleep"), ("gloom", ""), ("sit", ""), ("hello", ""), ("feed", "1"), ("madeup", ""),
    ("brood", ""),
];

/// Wherever it was and whatever it did: a moment later it can be taken hold of, and still can after that.
fn unplug(part: usize) {
    let mut l = Life::new(at(0, 15, 0));
    for (i, &(name, with)) in MIDDLE.iter().enumerate().filter(|(i, _)| i % 2 == part) {
        for (what, to) in SCREENS {
            l.again(if name == "sleep" { at(0, 23, 40) } else { at(0, 15, 0) }, None);
            l.p.spot = [Vec2::new(1800.0, 1030.0), Vec2::new(60.0, 1000.0), Vec2::new(1000.0, 220.0)][i % 3];
            l.p.come_home();
            if name == "gloom" {
                l.p.mood.set(0.0);
            }
            if name == "brood" {
                l.p.memory.quiet = l.now.unix + HOUR;
            }
            l.p.play(acts::by_name(name, with).unwrap_or_else(|| panic!("{name} {with}")), 0.0);
            l.go(1.25);
            screens(&mut l, to);
            for wait in [0.25, 2.0, 7.0] {
                l.go(wait);
                assert!(l.p.spot.is_finite(), "{name} {with}: {what}: {}", l.p.spot);
                let n = reach(&mut l);
                assert!(n > 20, "{name} {with}: then {what}: {n} pixels to take hold of after {wait} s, at {}, it does {}", l.p.spot, l.p.doing());
            }
        }
    }
}
#[test]
fn it_can_be_reached_when_the_screens_change_1() {
    unplug(0);
}
#[test]
fn it_can_be_reached_when_the_screens_change_2() {
    unplug(1);
}

/// The screen goes while it hangs in the air: let go of, it lands where it can be reached.
#[test]
fn it_can_be_reached_when_the_screen_goes_that_it_is_carried_over() {
    let mut l = Life::new(at(0, 15, 0));
    let two = [DESK, area(1920.0, 0.0, 2560.0, 1400.0, 1.5)];
    for (what, to) in SCREENS {
        l.again(at(0, 15, 0), None);
        screens(&mut l, &two);
        let q = l.belly();
        assert!(l.p.pointer(Pointer::Down(q)));
        for i in 1..=8 {
            l.p.pointer(Pointer::Move(q + Vec2::new(250.0 * i as f32, -40.0 * i as f32)));
            l.go(0.25);
        }
        assert_eq!(l.p.doing(), "carry");
        screens(&mut l, to);
        l.go(0.5);
        assert!(l.p.spot.is_finite());
        l.p.pointer(Pointer::Lost);
        l.go(4.0);
        let n = reach(&mut l);
        assert!(n > 20, "{what}: {n} pixels to take hold of, at {}, it does {}", l.p.spot, l.p.doing());
    }
}

/// Nobody tells it about any screen (they sleep, or somebody is there from afar): it lives, and is there afterwards.
#[test]
fn no_screen_at_all_does_no_harm() {
    let mut l = Life::new(at(0, 15, 0));
    l.again(at(0, 15, 0), None);
    screens(&mut l, &[]);
    l.go(5.0);
    for bad in [area(0.0, 0.0, 0.0, 0.0, 1.0), area(0.0, 0.0, 1920.0, 1040.0, 0.0), area(0.0, 0.0, -5.0, -5.0, 1.0)] {
        screens(&mut l, &[bad]);
        l.go(5.0);
        l.p.frame();
        assert!(l.p.spot.is_finite() && l.p.unit().is_finite(), "{bad:?}");
    }
    screens(&mut l, &[DESK]);
    l.go(5.0);
    assert!(reach(&mut l) > 1000);
}

/// What can happen while it is away, twenty minutes after it has left.
const MEANWHILE: [&str; 14] = [
    "nothing", "it is made small", "it is made big", "bedtime is moved to now", "a film begins", "it is hidden", "a day passes switched off",
    "ten minutes pass switched off", "the clock is set back a day", "the clock is set a day on", "another screen", "the computer sleeps for a night",
    "three letters and calls", "the zone of the clock changes",
];

fn meanwhile(l: &mut Life, what: &str) {
    match what {
        "nothing" => {}
        "it is made small" => l.p.command(id::SIZE),
        "it is made big" => l.p.command(id::SIZE + 2),
        "bedtime is moved to now" => {
            l.p.command(id::BEDS);
            l.p.command(id::WAKES + 6);
            l.wall = 7.0 * HOUR;
        }
        "a film begins" => l.p.world.hush = true,
        "it is hidden" => {
            l.p.command(id::HIDE);
            l.go(1.0);
            assert!(l.asked.contains(&Ask::Hide));
            l.p.hidden = true;
        }
        "a day passes switched off" => l.restart(24.0 * HOUR),
        "ten minutes pass switched off" => l.restart(600.0),
        "the clock is set back a day" => l.now = l.now.later(-24.0 * HOUR),
        "the clock is set a day on" => l.now = l.now.later(24.0 * HOUR),
        "another screen" => screens(l, &[area(-3000.0, 0.0, 1500.0, 900.0, 2.0)]),
        "the computer sleeps for a night" => l.now = l.now.later(10.0 * HOUR),
        "three letters and calls" => {
            for i in 0..3 {
                l.p.command(id::WRITE + i);
                l.p.command(id::CALL);
                l.quick(60.0, 1.0);
            }
            l.p.command(id::SNACK);
            l.p.command(id::LAMP);
        }
        "the zone of the clock changes" => l.wall = -5.0 * HOUR,
        _ => unreachable!(),
    }
}

/// It comes home once, when it is time, to where it can be reached, with half its heart, and goes to bed if it is late.
#[test]
fn it_comes_home_whatever_happens_meanwhile() {
    let mut l = Life::new(at(0, 14, 0));
    for first in [true, false] {
        for what in MEANWHILE {
            l.again(at(0, 14, 0), None);
            l.p.memory.trips = !first as u32 * 3;
            l.leaves();
            let (trips, long) = (l.p.memory.trips, if first { 1800.0 } else { 3600.0 });
            let had = l.p.memory.souvenirs.len();
            l.quick(1200.0, 1.0);
            let left = l.p.gone().expect("still away");
            // (It counts from when the reeds close behind it. The clock has run quicker than its body then.)
            assert!((left - (long - 1200.0)).abs() < 20.0, "{left}");
            meanwhile(&mut l, what);
            let mut t = 0.0;
            while l.p.gone().is_some() {
                l.step(0.5);
                t += 0.5;
                assert!(t < left + 90.0, "{what}: after {t} s it is still away, {:?} left", l.p.gone());
            }
            // Time for the way in, for what it has brought, and to go to bed.
            l.quick(120.0, 0.25);
            let m = &l.p.memory;
            assert_eq!(m.trips, trips, "{what}");
            assert!(m.home > 0.0 && m.home <= l.now.unix, "{what}: home at {}", m.home);
            assert!(m.souvenirs.len() <= had + 1, "{what}: {:?}", m.souvenirs);
            assert!((45.0..=60.0).contains(&l.level()), "{what}: {}", l.level());
            if what == "bedtime is moved to now" {
                assert!(l.p.asleep(), "{what}: it does {}", l.p.doing());
            }
            let n = reach(&mut l);
            assert!(n > 20, "{what}: {n} pixels to take hold of, it does {}", l.p.doing());
            // And it does not go again at once.
            l.p.world = there(1.0);
            l.p.mood.set(0.0);
            l.quick(3.0 * HOUR, 5.0);
            assert_eq!(l.p.memory.trips, trips, "{what}: it goes again");
        }
    }
}

/// Every trip brings one present: not two, and none gets lost, whatever happens on the way home and while it is given.
#[test]
fn one_trip_one_present() {
    let mut l = Life::new(at(0, 14, 0));
    let more = ["it is late when the computer is switched on again", "something is chosen while it comes in", "the power goes while it comes in", "tried out in the time machine first"];
    for what in MEANWHILE.into_iter().chain(more) {
        l.again(at(0, 14, 0), None);
        l.leaves();
        l.quick(600.0, 1.0);
        match what {
            "it is late when the computer is switched on again" => l.restart(at(0, 23, 30).unix - l.now.unix),
            "tried out in the time machine first" => {
                l.p.command(id::RETURN);
                l.go(40.0);
                l.p.command(id::NOW);
            }
            _ if MEANWHILE.contains(&what) => meanwhile(&mut l, what),
            _ => {}
        }
        while l.p.gone().is_some() {
            l.step(0.25);
        }
        for i in 0..240 {
            l.step(0.25);
            match what {
                "something is chosen while it comes in" if i % 40 == 39 => l.p.command([id::EAT, id::BED, id::ROPE, id::SIT, id::HIDE, id::SHOW][i / 40]),
                "the power goes while it comes in" if i % 30 == 29 => l.restart(20.0),
                _ => {}
            }
        }
        // The film ends, somebody calls it out of hiding, and the next day comes.
        (l.p.world, l.p.hidden, l.wall) = (there(1.0), false, 0.0);
        let day = 24.0 * HOUR;
        while l.now.unix < at(0, 12, 0).unix + day || !(11..13).contains(&l.now.hour) {
            l.step(10.0);
        }
        l.go(120.0);
        assert_eq!(l.p.memory.souvenirs.len(), 1, "{what}: {:?}", l.p.memory.souvenirs);
    }
}

/// What it has found by itself it hands over, too: once, and with a word. A pinch does not disturb it; if somebody lifts
/// it off the desktop before it has put the thing down, or the power goes, it begins again later.
#[test]
fn what_it_has_found_it_gives() {
    let mut l = Life::new(at(0, 14, 0));
    for what in ["nothing happens", "pinched", "lifted", "the power goes"] {
        l.again(at(0, 14, 0), None);
        l.p.mood.set(90.0);
        while l.p.doing() != "give" {
            l.step(0.25);
            assert!(l.now.unix < at(0, 14, 1).unix, "{what}: {:?}", l.did);
        }
        l.go(1.0);
        let q = l.belly();
        match what {
            "pinched" => {
                l.p.pointer(Pointer::Down(q));
                l.go(0.5);
                l.p.pointer(Pointer::Up(q));
            }
            "lifted" => {
                l.p.pointer(Pointer::Down(q));
                for i in 1..9 {
                    l.p.pointer(Pointer::Move(q - Vec2::new(0.0, 40.0 * i as f32)));
                    l.step(0.05);
                }
                assert_eq!(l.p.doing(), "carry");
                l.p.pointer(Pointer::Up(q - Vec2::new(0.0, 320.0)));
            }
            "the power goes" => l.restart(20.0),
            _ => {}
        }
        l.go(60.0);
        let m = &l.p.memory;
        assert_eq!((m.souvenirs.len(), m.gift), (1, None), "{what}: {:?}", l.did);
        let words = l.said.iter().filter(|s| lines(Say::Found).iter().any(|w| w.0 == s.1)).count();
        assert_eq!(words, 1, "{what}: {:?}", l.said);
        assert_eq!(l.did("carry"), what == "lifted", "{what}: {:?}", l.did);
    }
}

/// It has lain there without any heart while somebody wrote for an hour. They stop, get up, and are not there to see it
/// go: then it waits for them. Neither does it go in front of a film, nor in the first minute after.
#[test]
fn it_does_not_go_behind_the_back_of_somebody_who_has_just_got_up() {
    let mut l = Life::new(at(0, 14, 0));
    for film in [false, true] {
        l.again(at(0, 14, 0), None);
        l.p.mood.set(0.0);
        l.p.world = World { typing: !film, hush: film, ..there(0.5) };
        l.quick(HOUR, 1.0);
        assert_eq!(l.p.memory.trips, 0, "film {film}");
        // The last touch, and nobody from then on.
        for i in 0..3600 {
            l.p.world = there(i as f32);
            l.step(1.0);
        }
        assert_eq!((l.p.memory.trips, l.p.doing()), (0, "gloom"), "film {film}");
        // They are back, and see it for three minutes at least.
        l.p.world = there(1.0);
        l.quick(175.0, 1.0);
        assert_eq!(l.p.memory.trips, 0, "film {film}");
        l.quick(400.0, 1.0);
        assert_eq!(l.p.memory.trips, 1, "film {film}");
    }
}

/// There are hours in which it cannot go, however little heart it has left. Then it says three things at most, ten
/// minutes apart; after that there is only the rain.
#[test]
fn it_does_not_complain_for_hours() {
    let mut l = Life::new(at(0, 14, 0));
    for (why, from, home, hours) in [("it will be in bed soon", at(0, 21, 20), 0.0, 1.1), ("it has only just been away", at(0, 14, 0), HOUR, 3.0)] {
        l.again(from, None);
        l.p.memory.home = if home > 0.0 { from.unix - home } else { 0.0 };
        l.p.mood.set(0.0);
        l.go(hours * HOUR);
        assert_eq!((l.p.memory.trips, l.p.doing()), (0, "gloom"), "{why}");
        let said: Vec<f64> = l.said.iter().filter(|s| lines(Say::Gloom).iter().any(|w| w.0 == s.1)).map(|s| s.0 - from.unix).collect();
        assert!((1..=3).contains(&said.len()), "{why}: it spoke at {said:?}");
        assert!(said.windows(2).all(|w| w[1] - w[0] >= 600.0), "{why}: it spoke at {said:?}");
    }
}

/// What the time machine tries out has never happened, but what people do meanwhile has.
#[test]
fn the_time_machine_gives_nothing_and_takes_nothing() {
    let mut l = Life::new(at(0, 14, 0));
    l.leaves();
    l.quick(300.0, 1.0);
    let was = l.p.memory.clone();
    l.p.command(id::RETURN);
    l.go(60.0);
    assert!(l.p.gone().is_none());
    // Coming home it has brought something, and said good morning on another day.
    l.p.memory.souvenirs.push(5);
    l.p.memory.greeted = l.p.now.date();
    l.p.memory.rope_best = 12;
    l.p.memory.record = l.p.now.date() + 3;
    let kept = l.p.save();
    l.p.command(id::NOW);
    l.go(1.0);
    let m = l.p.memory.clone();
    assert_eq!((&m.souvenirs, m.greeted, m.trips, m.home), (&was.souvenirs, was.greeted, was.trips, was.home));
    assert_eq!(m.trip.as_ref().map(|t| t.until), was.trip.as_ref().map(|t| t.until));
    assert_eq!((m.rope_best, m.record), (12, l.now.date()));
    // The same after a power cut in between.
    l.again(clock(l.now.unix), Some(&kept));
    let k = &l.p.memory;
    assert_eq!((&k.souvenirs, k.greeted, k.trips, k.rope_best, k.record), (&was.souvenirs, was.greeted, was.trips, 12, l.now.date()));
    assert!(k.trip.is_some());
}

/// Summer time begins and ends in the night, somebody flies to another zone and back: the hours on the wall jump, the
/// seconds do not. All it feels goes on as if nothing had happened.
#[test]
fn an_hour_lost_or_won_does_nothing_to_it() {
    let mut l = Life::new(at(0, 9, 0));
    let mut run = |jumps: &[(f64, f64)]| {
        // Somebody is there from nine to five, five days long, and pinches it once, at ten.
        l.again(at(0, 9, 0), None);
        let mut lowest = 100.0f32;
        while l.now.unix < at(5, 9, 0).unix {
            for &(when, wall) in jumps {
                if l.now.unix >= monday().unix + when * HOUR {
                    l.wall = wall * HOUR;
                }
            }
            let h = l.p.now.minutes() as f64 / 60.0;
            l.p.world = there(if (9.0..17.0).contains(&h) { 1.0 } else { 9999.0 });
            if (10.0..10.0 + 4.0 / 3600.0).contains(&h) {
                l.p.mood.care(Care::Pinch, l.p.now);
            }
            l.step(5.0);
            lowest = lowest.min(l.level());
        }
        assert_eq!(l.p.memory.trips, 0, "{jumps:?}");
        lowest
    };
    let plain = run(&[]);
    for jumps in [
        // At two, and at midnight, on and back.
        &[(17.0, 1.0)][..], &[(17.0, -1.0)], &[(15.0, 1.0)], &[(15.0, -1.0)],
        // Back an hour each midnight; to America, to Europe and home again.
        &[(15.0, -1.0), (17.0, 0.0), (39.0, -1.0), (41.0, 0.0), (63.0, -1.0)],
        &[(26.0, -13.0)], &[(26.0, 13.0)], &[(28.0, -6.0), (52.0, 0.0), (76.0, -13.0), (90.0, 0.0)],
    ] {
        let low = run(jumps);
        // Whoever flies far has another day than the others, but nothing breaks.
        let far = jumps.iter().any(|j| j.1.abs() > 1.0);
        assert!(if far { low >= 14.9 } else { (low - plain).abs() < 6.0 }, "{jumps:?}: down to {low} and not {plain}");
    }
}

/// The night of the change it sleeps through, and gets up by the new clock.
#[test]
fn it_sleeps_through_the_change_to_summer_time_and_back() {
    let mut l = Life::new(at(0, 23, 0));
    for (hour, wall) in [(2, 1.0), (2, -1.0), (0, 1.0), (0, -1.0)] {
        l.again(at(0, 23, 0), None);
        l.go(5.0);
        assert!(l.p.asleep());
        l.forget();
        let change = at(1, hour, 0).unix;
        let mut up = None;
        while up.is_none() {
            if l.now.unix >= change {
                l.wall = wall * HOUR;
            }
            l.step(5.0);
            up = (!l.p.asleep()).then_some(l.p.now.minutes());
            assert!(l.now.unix < at(1, 12, 0).unix, "at {hour} by {wall}: it never gets up");
        }
        assert!((450..452).contains(&up.unwrap()), "at {hour} by {wall}: it gets up at {} minutes", up.unwrap());
        assert_eq!(l.p.mood.level, 70.0);
    }
}

/// Now::date must not mistake the year around New Year, in any zone.
#[test]
fn every_day_has_its_own_number_in_every_zone() {
    for zone in [-12.0, -5.0, 0.0, 8.0, 14.0] {
        let mut was = None;
        // From December 2027 on (a leap year follows), 1200 days.
        let start = Now { unix: 1_828_000_000.0, ..monday().later(1_828_000_000.0 - monday().unix) };
        for d in 0..1200 {
            let n = Now { unix: start.unix + d as f64 * 86_400.0 - (zone - 8.0) * HOUR, ..start.later(d as f64 * 86_400.0) };
            if let Some(w) = was {
                assert_eq!(n.date(), w + 1, "zone {zone}, {}/{}", n.month, n.day);
            }
            was = Some(n.date());
        }
    }
}

/// The computer is locked while nobody is there; the hand is on the mouse again before the desktop is.
#[test]
fn it_greets_whoever_comes_back_through_the_lock() {
    let mut l = Life::new(monday());
    l.go(60.0);
    for lock in [true, false] {
        for quiet in 0..1500 {
            l.p.world = World { hush: lock && quiet > 600, ..there(quiet as f32) };
            l.step(1.0);
        }
        l.p.world = World { hush: lock, ..there(0.2) };
        l.go(8.0);
        l.forget();
        l.p.world = there(0.5);
        l.go(20.0);
        assert!(l.did("hello") || !lock, "locked {lock}: {:?}", l.did);
        // Not twice.
        l.forget();
        l.go(60.0);
        assert!(!l.did("hello"), "again, locked {lock}: {:?}", l.did);
    }
}
