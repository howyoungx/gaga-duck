//! What it is like shows in what it does by itself, and it never forgets an old account: all of that is
//! played to its end, can be broken off, is true, comes once a day and not twice; and with nothing behind it nothing comes.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::acts::together::find;
use gaga_core::glam::Vec2;
use gaga_core::grow::{Moment, Page};
use gaga_core::menu::id;
use gaga_core::mood::today;
use gaga_core::pet::Pointer;

const NAMES: [&str; 6] = ["read", "strong", "grand", "eat", "hop", "soft"];

/// They have known each other for months, and have done that so often.
fn friend(deeds: &[(&str, u32)]) -> Life {
    let mut l = Life::new(at(0, 10, 0));
    settle(&mut l);
    let day = today(l.now);
    l.p.memory.born = l.now.unix - 200.0 * 86400.0;
    l.p.memory.grow = Default::default();
    (l.p.memory.grow.id, l.p.memory.grow.day) = (77, day);
    l.p.memory.greeted = day;
    for (name, n) in deeds {
        l.p.memory.deeds[find(name).unwrap()].step = *n;
    }
    l
}
fn settle(l: &mut Life) {
    for _ in 0..400 {
        l.step(0.25);
        if l.p.doing() == "idle" && l.p.words().is_none() {
            break;
        }
    }
}
/// It plays that now; so many seconds until it stands there again.
fn plays(l: &mut Life, name: &str, with: &str, mut each: impl FnMut(&mut Life, f32)) -> f32 {
    l.p.play(acts::by_name(name, with).unwrap(), 0.1);
    l.forget();
    let mut t = 0.0f32;
    while l.p.doing() == name {
        l.step(1.0 / 30.0);
        t += 1.0 / 30.0;
        if (t * 30.0).round() as u32 % 15 == 0 {
            l.p.frame();
        }
        each(l, t);
        assert!(t < 13.0, "{name} {with} does not end");
    }
    t
}

#[test]
fn six_habits_without_a_sound_and_the_deeper_the_longer() {
    let mut l = friend(&[]);
    for what in NAMES {
        settle(&mut l);
        let once = plays(&mut l, "habit", &format!("{what}:1"), |_, _| {});
        assert!(l.said.is_empty() && l.cues == 0, "{what}: {:?}, {} sounds", l.said, l.cues);
        settle(&mut l);
        let lost = plays(&mut l, "habit", &format!("{what}:3"), |_, _| {});
        assert!((2.0..5.5).contains(&once) && lost > once + 0.5, "{what}: {once} s, {lost} s");
        // Lifted in the middle of it.
        settle(&mut l);
        l.p.play(acts::by_name("habit", &format!("{what}:3")).unwrap(), 0.1);
        l.go(1.5);
        let on = l.belly();
        assert!(l.p.pointer(Pointer::Down(on)));
        for k in 0..20 {
            l.p.pointer(Pointer::Move(on - Vec2::new(0.0, 12.0 * k as f32)));
            l.step(1.0 / 30.0);
        }
        assert_ne!(l.p.doing(), "habit", "{what}");
        l.p.pointer(Pointer::Up(on - Vec2::new(0.0, 240.0)));
        l.p.pointer(Pointer::Move(Vec2::splat(-1e5)));
        l.go(4.0);
    }
}

#[test]
fn caught_with_its_beak_full_it_waits_until_nobody_looks() {
    let mut l = friend(&[]);
    let free = plays(&mut l, "habit", "eat:1", |_, _| {});
    settle(&mut l);
    let looked = plays(&mut l, "habit", "eat:1", |l, t| {
        let on = l.belly();
        l.p.pointer(Pointer::Move(if (1.0..4.0).contains(&t) { on } else { Vec2::splat(-1e5) }));
    });
    assert!((free + 2.5..free + 4.5).contains(&looked), "{free} s, {looked} s");
    // And its cheek? That was an itch.
    settle(&mut l);
    let t = plays(&mut l, "habit", "soft:3", |l, _| {
        let on = l.belly();
        l.p.pointer(Pointer::Move(on));
    });
    assert!((2.5..3.5).contains(&t), "{t} s");
}

#[test]
fn three_ways_to_bring_it_up_and_a_poke_settles_it() {
    let mut l = friend(&[]);
    for (way, longest) in [("passing", 7.0), ("book", 11.0), ("photo", 11.0)] {
        settle(&mut l);
        let t = plays(&mut l, "recall", way, |_, _| {});
        assert!(t < longest && !l.said.is_empty(), "{way}: {t} s, {:?}", l.said);
    }
    // At any time while its book is out.
    for when in [0.3, 1.5, 3.5, 6.2, 7.5, 8.6] {
        settle(&mut l);
        let mut left = 1;
        plays(&mut l, "recall", "book", |l, t| {
            if t > when && left > 0 {
                left = 0;
                let on = l.belly();
                l.p.pointer(Pointer::Down(on));
                l.step(0.05);
                l.p.pointer(Pointer::Up(on));
                l.p.pointer(Pointer::Lost);
            }
        });
        assert_eq!(left, 0, "{when}");
        settle(&mut l);
    }
}

/// Whether it brought something up in the next hours, with somebody there.
fn hours(l: &mut Life, n: f64) -> usize {
    l.forget();
    l.quick(n * HOUR, 0.25);
    l.did.iter().filter(|d| d.1 == "recall").count()
}
#[test]
fn an_account_comes_once_a_day_and_is_true() {
    let mut l = friend(&[]);
    let day = today(l.now);
    // With nothing behind them there is nothing; nor with what cannot be made anything of.
    assert_eq!(hours(&mut l, 1.5), 0);
    l.p.memory.grow.pages = vec![Page { day: day - 7, what: 1, n: 0 }, Page { day: day - 7, what: 999, n: 3 }];
    assert_eq!(hours(&mut l, 0.5), 0);
    // A week ago to the day.
    let mut l = friend(&[]);
    l.p.memory.grow.pages = vec![Page { day: day - 7, what: 1, n: 37 }];
    assert_eq!(hours(&mut l, 2.5), 1);
    assert!(l.said.iter().any(|w| w.1.contains("37")), "{:?}", l.said);
    assert_eq!((l.p.memory.grow.told[0] / 4, l.p.memory.grow.told[1]), (day, day - 7));
    // It is kept; and that page is not told again, on no day.
    l.restart(5.0);
    assert_eq!(hours(&mut l, 2.0), 0);
    // In the time machine there are no accounts.
    let mut l = friend(&[]);
    l.p.memory.grow.pages = vec![Page { day: day - 7, what: 1, n: 37 }];
    l.p.memory.grow.moments = vec![Moment { day: day - 60, kind: 1, wear: 0, stage: 0 }];
    l.p.command(id::HOURS);
    assert!(hours(&mut l, 2.0) == 0 && l.p.memory.grow.told == [0; 9]);
}

#[test]
fn it_shows_what_it_is_like_and_turns_into_another_one_before_them() {
    // Nothing has come of it yet.
    let mut l = friend(&[("read", 2)]);
    l.quick(3.0 * HOUR, 0.25);
    assert!(!l.did("habit") && l.p.memory.grow.temper == (0, 0), "{:?}", l.p.memory.grow.temper);
    // A month of books. That is written down, and nobody makes a fuss about it.
    let mut l = friend(&[("read", 30)]);
    l.go(5.0);
    let day = today(l.now);
    assert_eq!(l.p.memory.grow.temper, (1, day));
    assert!(!l.did("habit"));
    l.quick(4.0 * HOUR, 0.25);
    assert!(l.did("habit"), "{:?}", l.did);
    // Now it is a strong one; but it was another one only yesterday.
    l.p.memory.deeds[find("gym").unwrap()].step = 40;
    settle(&mut l);
    l.go(20.0);
    assert_eq!(l.p.memory.grow.temper, (1, day));
    // A month later.
    l.p.memory.grow.temper.1 = day - 30;
    l.forget();
    l.go(60.0);
    assert_eq!(l.p.memory.grow.temper, (2, day));
    assert!(l.did("habit") && !l.said.is_empty(), "{:?} {:?}", l.did, l.said);
}
