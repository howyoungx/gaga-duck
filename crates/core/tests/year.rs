//! The turn of the year: a calendar with one page left stands beside the duck, at midnight that comes off, and the next day
//! it shows the new year. The rules are in docs/design.md; each name says what is promised.
mod common;
use common::*;
use gaga_core::acts::{self, sign::TEXTS};
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::mood::today;
use gaga_core::pet::{Area, Ask, Pointer, World};
use gaga_core::util::Rng;

/// The first of January 2027 is a Friday, seventeen days before the Monday.
const NEW: i64 = -17;
const EVE: i64 = NEW - 1;

/// It hatched weeks ago, knows all hints, and people sit there with a hand near the mouse. Bedtime: one at night.
fn begin(l: &mut Life, day: i64, hour: i64, minute: i64) {
    l.again(at(day, hour, minute), None);
    (l.p.memory.born, l.p.memory.knows, l.p.settings.bed) = (at(-60, 12, 0).unix, u8::MAX, 60);
    l.p.world = there(3.0);
    l.p.begin();
    l.forget();
}
fn torn(l: &Life) -> bool {
    l.p.memory.torn == at(NEW, 12, 0).date()
}
/// How often it has done or said it.
fn did(l: &Life, what: &str) -> usize {
    l.did.iter().filter(|d| d.1 == what).count()
}
fn told(l: &Life, s: Say) -> usize {
    l.said.iter().filter(|q| lines(s).iter().any(|w| w.0 == q.1)).count()
}
/// From where to where the red board of the calendar reaches, in pixels of the desktop. (On the duck only its tongue is
/// so red.)
fn board(l: &mut Life) -> Option<(i32, i32)> {
    let high = (0.25 * l.p.unit()) as usize;
    let f = l.p.frame();
    let red = |x: usize, y: usize| {
        let p = f.body.px[y * f.body.w + x];
        p[3] == 255 && p[0] > 190 && p[1] < 110 && p[2] < 100
    };
    let all: Vec<i32> = (0..f.body.w).filter(|x| (0..f.body.h).filter(|y| red(*x, *y)).count() > high).map(|x| x as i32 + f.x).collect();
    Some((*all.first()?, *all.last()?))
}
fn stands(l: &mut Life) -> bool {
    board(l).is_some()
}

#[test]
fn it_stands_there_on_the_last_day_and_on_the_first() {
    let mut l = Life::new(at(0, 15, 0));
    for (day, hour, yes) in [(EVE - 1, 15, false), (EVE, 10, true), (EVE, 21, true), (NEW, 10, true), (NEW, 21, true), (NEW + 1, 10, false)] {
        begin(&mut l, day, hour, 0);
        l.go(12.0);
        assert_eq!(stands(&mut l), yes, "{}/{} at {hour}", l.now.month, l.now.day);
    }
    // It is not there beside its bed, nor beside an egg, and goes when the duck is carried off.
    begin(&mut l, EVE, 15, 0);
    l.p.command(id::BED);
    l.go(40.0);
    assert!(l.p.asleep() && !stands(&mut l));
    // (It gets up, and walks back to where it stood.)
    l.p.command(id::UP);
    l.go(16.0);
    assert!(stands(&mut l));
    let q = l.belly();
    l.p.pointer(Pointer::Down(q));
    for i in 0..8 {
        l.p.pointer(Pointer::Move(q - Vec2::new(40.0, 40.0) * i as f32));
        l.go(0.25);
    }
    assert_eq!((l.p.doing(), stands(&mut l)), ("carry", false));
    l.p.pointer(Pointer::Up(q - Vec2::new(300.0, 0.0)));
    l.go(12.0);
    assert!(stands(&mut l), "where it was put down, {:?}", l.did);
}

/// At midnight the page comes off, once; it says so, once; and that was not its greeting for the new year.
#[test]
fn at_midnight_the_page_comes_off() {
    let mut l = Life::new(at(0, 15, 0));
    begin(&mut l, EVE, 23, 58);
    l.go(119.0);
    assert!(!torn(&l) && did(&l, "midnight") == 0 && stands(&mut l));
    l.go(5.0);
    assert!(torn(&l), "{:?}", l.did);
    assert!(l.asked.contains(&Ask::Save));
    l.go(600.0);
    assert_eq!((did(&l, "midnight"), told(&l, Say::Midnight), told(&l, Say::NewYear)), (1, 1, 0), "{:?} {:?}", l.did, l.said);
    assert!(stands(&mut l));
    assert_ne!(l.p.memory.greeted, today(at(NEW, 12, 0)));
    // The next start, the same day.
    l.restart(9.0 * HOUR);
    l.go(120.0);
    assert!(did(&l, "midnight") == 0 && torn(&l) && stands(&mut l), "{:?}", l.did);
}

/// Whoever was not there sees it when they meet for the first time in the new year; whoever has just met it has had no
/// old year with it.
#[test]
fn who_was_not_there_sees_it_later() {
    let mut l = Life::new(at(0, 15, 0));
    begin(&mut l, NEW, 9, 0);
    l.go(12.0);
    assert_eq!((did(&l, "midnight"), told(&l, Say::NewYear), told(&l, Say::Midnight)), (1, 1, 0), "{:?} {:?}", l.did, l.said);
    assert!(torn(&l) && l.p.memory.greeted == today(l.now));
    l.go(3600.0);
    assert_eq!((did(&l, "midnight"), told(&l, Say::NewYear)), (1, 1), "{:?}", l.said);
    // It was on all night, and nobody was there; in the morning somebody comes.
    begin(&mut l, EVE, 23, 50);
    l.p.settings.bed = 22 * 60 + 30;
    for i in 0..36 {
        l.p.world = there(300.0 + 900.0 * i as f32);
        l.quick(900.0, 1.0);
    }
    assert!(!torn(&l) && told(&l, Say::Midnight) + told(&l, Say::NewYear) == 0, "{:?} {:?}", l.did, l.said);
    l.p.world = there(1.0);
    l.go(60.0);
    assert!(torn(&l) && told(&l, Say::NewYear) == 1, "{:?} {:?}", l.did, l.said);
    // Born that morning.
    begin(&mut l, NEW, 9, 0);
    l.p.memory.born = at(NEW, 8, 0).unix;
    l.go(120.0);
    assert!(did(&l, "midnight") == 0 && stands(&mut l), "{:?}", l.did);
}

/// The computer is on all night, and in the morning it climbs out of its bed. A good morning is not yet what the day is
/// about: people get to hear of that all the same, once.
#[test]
fn a_great_day_may_begin_in_bed() {
    let mut l = Life::new(at(0, 15, 0));
    for (eve, n) in [(EVE, None), (3, Some(100))] {
        begin(&mut l, eve, 23, 55);
        if let Some(n) = n {
            l.p.memory.born = at(eve + 2 - n, 12, 0).unix;
        }
        let heard = |l: &Life| if let Some(n) = n { l.said.iter().filter(|s| s.1.contains(&n.to_string())).count() } else { told(l, Say::NewYear) };
        // They see midnight together, and go to bed. (Its days begin at five.)
        l.go(600.0);
        for i in 0..32 {
            l.p.world = there(300.0 + 900.0 * i as f32);
            l.quick(900.0, 1.0);
        }
        assert!(l.p.asleep(), "at {}:{:02} it does {}", l.now.hour, l.now.minute, l.p.doing());
        assert_eq!(heard(&l), 0, "{n:?}, at night: {:?}", l.said);
        l.p.world = there(1.0);
        l.go(60.0);
        assert_eq!(heard(&l), 1, "{n:?}: {:?} {:?}", l.did, l.said);
        l.go(3.0 * HOUR);
        assert_eq!(heard(&l), 1, "{n:?}, later: {:?} {:?}", l.did, l.said);
    }
}

/// Nothing people are doing is cut short for it. Afterwards the page comes off.
#[test]
fn it_waits_for_people() {
    let mut l = Life::new(at(0, 15, 0));
    let film = World { hush: true, ..there(30.0) };
    let types = World { typing: true, ..there(0.0) };
    let cases: [(&str, fn(&mut Life), World); 6] = [
        ("full screen", |_| {}, film),
        ("typing", |_| {}, types),
        ("nobody", |_| {}, there(500.0)),
        ("hidden", |l| l.p.hidden = true, there(3.0)),
        ("quiet company", |l| l.p.command(id::QUIET), there(30.0)),
        ("a game", |l| l.p.command(id::ROPE), there(1.0)),
    ];
    for (what, f, w) in cases {
        begin(&mut l, EVE, 23, 59);
        f(&mut l);
        l.go(1.0);
        let doing = l.p.doing();
        l.p.world = w;
        l.go(63.0);
        assert_eq!((torn(&l), did(&l, "midnight"), told(&l, Say::Midnight)), (false, 0, 0), "{what}: {:?} {:?}", l.did, l.said);
        if matches!(what, "quiet company" | "a game") {
            assert_eq!(l.p.doing(), doing, "{what}");
        }
        (l.p.world, l.p.hidden) = (there(3.0), false);
        l.p.command(id::ENOUGH);
        l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
        l.go(20.0);
        assert!(torn(&l) && told(&l, Say::Midnight) == 1, "{what}, later: {:?} {:?}", l.did, l.said);
    }
    // Until a quarter past twelve it still has its word for midnight, later its greeting for the day.
    for (minutes, s) in [(9.0, Say::Midnight), (30.0, Say::NewYear)] {
        begin(&mut l, EVE, 23, 59);
        l.p.world = types;
        l.go(60.0 * (minutes + 1.0));
        l.p.world = there(3.0);
        l.go(20.0);
        assert!(torn(&l) && l.said.len() == 1 && told(&l, s) == 1, "{minutes} minutes later: {:?} {:?}", l.did, l.said);
    }
    // It holds up a sign that says that they are at lunch: then they are, however lately they were here. One that is meant
    // for whoever is there it puts away.
    for (text, yes) in [(0, false), (7, true)] {
        begin(&mut l, EVE, 23, 58);
        l.p.command(id::SIGN + text);
        l.p.world = there(30.0);
        l.go(119.0);
        assert!(stands(&mut l), "{:?}", l.did);
        l.go(30.0);
        assert_eq!((torn(&l), told(&l, Say::Midnight)), (yes, yes as usize), "{}: {:?} {:?}", TEXTS[text as usize], l.did, l.said);
        l.p.command(id::SIGN_DOWN);
        l.go(20.0);
        assert!(torn(&l), "{}: {:?}", TEXTS[text as usize], l.did);
    }
    // At the pond (it does not go there so shortly before bedtime), and without any heart left.
    begin(&mut l, EVE, 23, 40);
    l.p.settings.bed = 240;
    l.leaves();
    l.go(1500.0);
    assert!(l.now.month == 1 && !torn(&l) && l.p.gone().is_some(), "{:?}", l.did);
    begin(&mut l, EVE, 23, 59);
    l.p.mood.set(5.0);
    l.go(120.0);
    assert!(!torn(&l) && told(&l, Say::Midnight) == 0);
    // It is not to speak: it does it without a word.
    begin(&mut l, EVE, 23, 59);
    l.p.settings.talk = false;
    l.go(120.0);
    assert!(torn(&l) && l.said.is_empty(), "{:?}", l.said);
}

/// Pinched at any moment: the page comes off by then or a little later, and it has its say.
#[test]
fn fingers_do_not_stop_the_year() {
    let mut l = Life::new(at(0, 15, 0));
    for i in 0..18 {
        begin(&mut l, EVE, 23, 59);
        l.go(60.25 + 0.4 * i as f64);
        let q = l.belly();
        l.p.pointer(Pointer::Down(q));
        l.go(0.5);
        l.p.pointer(Pointer::Up(q));
        l.go(40.0);
        assert!(torn(&l) && told(&l, Say::Midnight) == 1, "after {i}: {:?} {:?}", l.did, l.said);
    }
}

/// Now and then it looks under the last page; and the first thing it says that day is about it.
#[test]
fn it_cannot_wait() {
    let mut l = Life::new(at(0, 15, 0));
    begin(&mut l, EVE, 9, 0);
    l.go(6.0 * HOUR);
    let n = did(&l, "peek");
    assert!((4..=9).contains(&n), "{n} times in six hours");
    assert!(lines(Say::YearsEnd).iter().any(|w| w.0 == l.said[0].1), "{:?}", l.said);
    assert_eq!(told(&l, Say::YearsEnd), 1, "{:?}", l.said);
    assert!(!torn(&l));
    // Asleep and on any other day there is nothing to look under.
    begin(&mut l, EVE - 1, 9, 0);
    l.go(3.0 * HOUR);
    assert_eq!((did(&l, "peek"), told(&l, Say::YearsEnd)), (0, 0));
}

/// The time machine shows it on any day and at any hour, and back in the present nothing of that has happened.
#[test]
fn the_time_machine_shows_it() {
    let mut l = Life::new(at(0, 15, 0));
    for (day, hour) in [(0, 15), (0, 3), (40, 23), (150, 9), (EVE, 14), (NEW, 10), (NEW, 0)] {
        begin(&mut l, day, hour, 7);
        l.go(20.5);
        let (was, real) = (l.p.memory.clone(), l.p.mood.level);
        l.p.command(id::EVE);
        assert_eq!((l.p.now.month, l.p.now.day, l.p.now.hour, l.p.now.minute), (12, 31, 23, 59), "from {day}, {hour}");
        l.forget();
        l.go(9.0);
        // On the first of January the calendar has to change first, and there may be no time to look under the page.
        let peeks = if l.now.month == 1 { 0..=1 } else { 1..=1 };
        assert!(stands(&mut l) && did(&l, "midnight") == 0 && peeks.contains(&did(&l, "peek")), "from {day}, {hour}: {:?}", l.did);
        l.go(12.0);
        assert_eq!((did(&l, "midnight"), told(&l, Say::Midnight)), (1, 1), "from {day}, {hour}: {:?} {:?}", l.did, l.said);
        assert_eq!((l.p.now.month, l.p.now.day, l.p.now.hour), (1, 1, 0));
        assert!(l.cues > 5, "it is heard: people have just asked for it");
        l.p.command(id::NOW);
        l.go(5.0);
        assert_eq!((l.p.skew, l.p.memory.torn, l.p.memory.greeted), (0.0, was.torn, was.greeted), "from {day}, {hour}");
        assert!((l.level() - real).abs() < 2.0);
        assert_eq!(stands(&mut l), matches!((l.now.month, l.now.day), (12, 31) | (1, 1)), "from {day}, {hour}");
    }
    // With a sign that says they are not there, in bed, sad, in quiet company, hidden: people want to see it.
    let cases: [(&str, fn(&mut Life)); 5] = [
        ("with a sign", |l| l.p.command(id::SIGN)),
        ("in bed", |l| l.p.command(id::BED)),
        ("sad", |l| l.p.mood.set(4.0)),
        ("quiet company", |l| l.p.command(id::QUIET)),
        ("hidden", |l| l.p.hidden = true),
    ];
    for (what, f) in cases {
        begin(&mut l, 3, 15, 0);
        f(&mut l);
        l.go(5.0);
        l.p.command(id::EVE);
        l.go(1.0);
        assert!(!l.p.hidden || l.asked.contains(&Ask::Show), "{what}");
        l.p.hidden = false;
        l.go(20.0);
        assert!(did(&l, "midnight") == 1 && told(&l, Say::Midnight) == 1, "{what}: {:?} {:?}", l.did, l.said);
    }
}

/// On a phone, where the duck is as big as a third of the screen, the calendar stands closer. Where there is no room at all it
/// still has a word for the new year.
#[test]
fn it_is_seen_on_a_phone() {
    let mut l = Life::new(at(0, 15, 0));
    for (w, room) in [(390.0, true), (320.0, true), (240.0, false)] {
        begin(&mut l, 0, 15, 0);
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 560.0, scale: if room { w / 300.0 } else { 1.0 } }];
        l.p.spot = Vec2::new(w / 2.0, 540.0);
        l.p.come_home();
        l.p.command(id::EVE);
        l.forget();
        l.go(9.0);
        let at = board(&mut l);
        assert_eq!(at.is_some(), room, "{w} wide");
        assert!(at.is_none_or(|(low, high)| low >= 0 && high < w as i32), "{w} wide: it stands at {at:?}");
        l.go(12.0);
        assert_eq!((did(&l, "midnight"), told(&l, Say::Midnight)), (room as usize, 1), "{w} wide: {:?} {:?}", l.did, l.said);
    }
}

/// Somebody sets the clock on the wall back into the old year: that midnight comes once more.
#[test]
fn a_clock_set_back_brings_the_page_back() {
    let mut l = Life::new(at(0, 15, 0));
    begin(&mut l, NEW, 9, 0);
    l.go(12.0);
    assert!(torn(&l));
    l.now = at(EVE, 23, 58);
    l.go(60.0);
    assert!(!torn(&l) && stands(&mut l));
    l.go(90.0);
    assert!(torn(&l), "{:?}", l.did);
}

/// Whatever size it is, on whatever side the calendar stands, calm or with somebody's fingers and menus in between:
/// nothing is cut off, and the calendar does not stand off the screen. (It takes a moment to go when the duck is made
/// bigger; and whoever takes hold of it can pull both of them over the edge, until they let go.)
#[test]
fn nothing_of_it_is_cut_off() {
    let mut l = Life::new(at(0, 15, 0));
    for i in 0..16u64 {
        let (n, storm) = (i as usize, i >= 8);
        let (size, scale) = [(0, 1.0), (1, 1.5), (2, 1.0), (1, 1.0)][n % 4];
        begin(&mut l, EVE, 23, 59);
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale }];
        l.p.settings.size = size;
        // A bubble needs more sky than the paper it throws; without one that has to fit, too.
        l.p.settings.talk = n % 3 != 0;
        // In the middle, by the right edge, by the left one, in the lower right corner.
        l.p.spot = Vec2::new([900.0, 1900.0, 20.0, 1800.0][n / 2 % 4], [700.0, 900.0, 600.0, 1038.0][n / 2 % 4]);
        l.p.home = l.p.spot;
        l.p.come_home();
        l.p.rng = Rng::new(i + 1);
        let mut r = Rng::new(i + 100);
        if n % 5 == 4 {
            l.p.play(acts::by_name("peek", "").unwrap(), 0.0);
        }
        l.go(56.0);
        let (mut off, mut down) = (0, false);
        for k in 0..16 * 30 {
            if storm && r.chance(0.12) {
                let q = l.p.spot + Vec2::new(r.range(-1.6, 1.6), r.range(-2.0, 0.1)) * l.p.unit();
                let q = q.clamp(Vec2::ZERO, Vec2::new(1919.0, 1039.0));
                let all = if down { [Pointer::Move(q), Pointer::Move(q), Pointer::Up(q), Pointer::Lost] } else { [Pointer::Move(q), Pointer::Down(q), Pointer::Down(q), Pointer::Down(q)] };
                let e = *r.pick(&all);
                down = if matches!(e, Pointer::Move(_)) { down } else { matches!(e, Pointer::Down(_)) };
                l.p.pointer(e);
            }
            if storm && r.chance(0.006) {
                // (Meals and games have storms of their own.)
                let all: Vec<u32> = choices(&l.p.menu()).into_iter().map(|c| c.0).filter(|i| !matches!(*i, id::ROPE | id::CATCH | 40..=45)).collect();
                l.p.command(*r.pick(&all));
            }
            l.step(1.0 / 30.0);
            if k % 2 == 1 {
                continue;
            }
            let (doing, area) = (l.p.doing(), l.p.areas[0]);
            let f = l.p.frame();
            let what = format!("size {size}, scale {scale}, seed {i}, {k}: {doing}");
            for (c, name) in [(f.body, "body"), (f.air, "air")] {
                let (w, h) = (c.w, c.h);
                let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
                for (x, y) in edge {
                    assert!(c.px[y * w + x][3] == 0, "{what} is cut off at {x},{y} of {w}x{h} ({name})");
                }
            }
            let at = if !down && matches!(doing, "midnight" | "peek" | "idle") { board(&mut l) } else { None };
            off = if at.is_some_and(|(low, high)| low < 0 || high >= area.w as i32) { off + 1 } else { 0 };
            assert!(off < 8, "{what}: it stands at {at:?}");
        }
        l.p.pointer(Pointer::Lost);
        assert!(storm || torn(&l), "seed {i}: {:?}", l.did);
    }
}

/// The page that has come off lies before the calendar, and when that is put away it gets smaller with it: and so does its shade.
#[test]
fn the_page_takes_its_shade_along() {
    let mut l = Life::new(at(0, 15, 0));
    begin(&mut l, EVE, 23, 0);
    l.go(6.0);
    assert!(stands(&mut l));
    l.p.play(acts::by_name("midnight", "").unwrap(), 0.3);
    // (It is not that late, and so the old page is there again in a moment.)
    let mut there = vec![];
    for _ in 0..60 * 6 {
        l.step(1.0 / 60.0);
        let (from, f) = (l.p.spot.x + 1.0 * l.p.unit(), l.p.frame());
        let beside = |i: usize| (f.x + (i % f.body.w) as i32) as f32 > from;
        there.push([&f.body, &f.air].iter().flat_map(|c| c.px.iter().enumerate()).filter(|(i, _)| beside(*i)).map(|(_, p)| p[3] as f32 / 255.0).sum::<f32>());
    }
    let gone: Vec<usize> = (1..there.len()).filter(|k| there[*k] < 1.0 && there[k - 1] >= 1.0).collect();
    assert!(!gone.is_empty(), "it does not go: {there:?}");
    for k in gone {
        assert!(there[k - 1] < 40.0, "after {:.2} s {:.0} pixels of it are gone at once", k as f32 / 60.0, there[k - 1]);
    }
}
