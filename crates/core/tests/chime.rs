//! On the hour it quacks as often as a clock strikes, and once too often (acts/daily/chime.rs): when it does that, when it does not, and
//! that it is soon over.
mod common;
use common::{at, there, Life};
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::pet::Pointer;

const DT: f64 = 1.0 / 60.0;
/// So many seconds before the hour they begin to look.
const SOON: f64 = 12.0;
const SAYS: [Say; 6] = [Say::ChimeMore, Say::ChimeLess, Say::ChimeAgain, Say::ChimeTap, Say::ChimeNoon, Say::ChimeSix];

/// It stands there since shortly before this hour, has nothing else to do, and has said nothing for a long while.
fn before(l: &mut Life, day: i64, hour: i64, set: impl Fn(&mut Life)) {
    l.again(at(day, hour, -40), None);
    l.p.settings.talk = false;
    l.quick(40.0 * 60.0 - SOON, 6.0);
    l.p.settings.talk = true;
    rest(l);
    set(l);
}
fn rest(l: &mut Life) {
    l.p.world = there(1.0);
    l.p.mood.set(60.0);
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.step(DT);
    l.forget();
}
/// Until so many seconds past the hour: does it tell it?
fn tells(l: &mut Life, secs: f64) -> bool {
    l.go(SOON + secs);
    l.did("chime")
}

#[test]
fn it_tells_the_hour_and_is_soon_done_with_it() {
    let mut l = Life::new(at(0, 11, 59));
    let (mut told, mut worded) = (0, 0);
    for (day, hour) in [(0, 12), (0, 18), (1, 12), (1, 18), (2, 12), (2, 18)] {
        before(&mut l, day, hour, |_| {});
        // (Now and then it has just begun something else.)
        if !tells(&mut l, 20.0) {
            continue;
        }
        told += 1;
        let i = l.did.iter().position(|d| d.1 == "chime").unwrap();
        let (from, to) = (l.did[i].0, l.did[i + 1].0);
        assert!((0.0..10.0).contains(&(from - at(day, hour, 0).unix)) && to - from < 9.0, "{from} {to}");
        // (If it has said something a short while ago, it does this without a word.)
        let says = |s: &str| SAYS.iter().any(|w| lines(*w).iter().any(|a| a.0 == s));
        let (own, other) = (l.said.iter().any(|s| says(&s.1)), l.said.iter().any(|s| !says(&s.1) && s.0 < from));
        assert!(own || other, "{:?}", l.said);
        assert!(!(own && other), "{:?}", l.said);
        worded += own as u32;
    }
    assert!(told >= 4 && worded >= 3, "{told} {worded}");
}

#[test]
fn it_tells_few_of_them() {
    let mut l = Life::new(at(0, 8, 59));
    for day in 0..4 {
        l.again(at(day, 7, 59), None);
        let mut n = 0;
        for hour in 8..22 {
            l.quick(at(day, hour, 0).unix - SOON - l.now.unix, 6.0);
            rest(&mut l);
            n += tells(&mut l, 20.0) as u32;
        }
        assert!((3..=6).contains(&n), "{n} on day {day}");
    }
}

#[test]
fn it_keeps_quiet_when_it_should() {
    let mut l = Life::new(at(0, 11, 59));
    let never: [(&str, fn(&mut Life)); 6] = [
        ("it is to hold its tongue", |l| l.p.settings.talk = false),
        ("they type", |l| l.p.world.typing = true),
        ("something fills the screen", |l| l.p.world.hush = true),
        ("nobody is there", |l| l.p.world.quiet = 900.0),
        ("quiet company", |l| {
            l.p.command(id::QUIET);
        }),
        ("it holds a sign", |l| {
            l.p.command(id::SIGN);
        }),
    ];
    for (why, set) in never {
        before(&mut l, 0, 12, set);
        assert!(!tells(&mut l, 150.0), "{why}: {:?}", l.did);
    }
    // The program starts just after the hour; they have typed for two minutes, and it does not make up for that.
    l.again(at(0, 12, 0), None);
    rest(&mut l);
    assert!(!tells(&mut l, 60.0));
    before(&mut l, 0, 12, |l| l.p.world.typing = true);
    l.go(SOON + 121.0);
    l.p.world.typing = false;
    assert!(!tells(&mut l, 60.0));
}

/// They type, open its menu, or press a button somewhere else: it is over at once. Touched, it goes on, and counts that.
#[test]
fn it_makes_way_and_counts_a_finger() {
    let mut l = Life::new(at(0, 15, 10));
    let cuts: [(&str, fn(&mut Life)); 3] = [("typing", |l| l.p.world.typing = true), ("a talk", |l| l.p.world.hush = true), ("a click", |l| l.p.world.quiet = 0.0)];
    for with in ["chime,door", "chime,belly", "chime,forgets", "chime,springs", "chime,noon", "chime,six"] {
        for (why, cut) in cuts {
            rest(&mut l);
            l.p.play(acts::by_name("daily", with).unwrap(), 0.0);
            (0..150).for_each(|_| l.step(DT));
            assert_eq!(l.p.doing(), "chime");
            cut(&mut l);
            (0..3).for_each(|_| l.step(DT));
            assert_ne!(l.p.doing(), "chime", "{with}, {why}");
        }
        rest(&mut l);
        l.p.play(acts::by_name("daily", with).unwrap(), 0.0);
        (0..100).for_each(|_| l.step(DT));
        l.p.frame();
        let on = l.p.spot - Vec2::Y * 0.5 * l.p.unit();
        assert!(l.p.pointer(Pointer::Down(on)));
        (0..6).for_each(|_| l.step(DT));
        l.p.pointer(Pointer::Up(on));
        l.step(DT);
        assert_eq!(l.p.doing(), "chime", "{with}");
        l.go(9.0);
        assert!(l.did.iter().skip_while(|d| d.1 != "chime").nth(1).is_some(), "{with} does not end");
        assert!(l.said.iter().any(|s| lines(Say::ChimeTap).iter().any(|a| a.0 == s.1)), "{with}: {:?}", l.said);
    }
}
