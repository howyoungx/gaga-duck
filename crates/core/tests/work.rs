//! At work: a strip with a wish on it, a stamp that people hold, and what stands there comes true. (What everything they do together has
//! to stand is in together.rs.)
mod common;
use common::{at, clock, Life};
use gaga_core::acts::by_name;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::Vec2;
use gaga_core::memory::Past;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pointer};
use gaga_core::pose::Pose;
use gaga_core::synth::Sound;

const STEP: f64 = 1.0 / 60.0;
const DAY: f64 = 86_400.0;
/// The middle of a strip on its table; its forehead, when it holds that out; and where that is as long as it sits upright.
const STRIP: Vec2 = Vec2::new(0.10, 0.62);
const BROW: Vec2 = Vec2::new(0.05, 1.40);
const HEAD: Vec2 = Vec2::new(0.0, 1.45);
/// What it asks for the first time, in this order; and what it has meant all the time.
const FIRST: [&str; 4] = ["玉米一根", "给左脚放假", "右脚也放假", "上班时躺着"];
const ME: &str = "批准我";

fn deed(name: &str) -> usize {
    DEEDS.iter().position(|d| d.name == name).unwrap()
}
fn work() -> usize {
    deed("work")
}
fn afternoon() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(3.0);
    l.forget();
    l
}
/// It begins, with these strips, slips and endings.
fn begins(l: &mut Life, with: &str) {
    l.p.play(by_name("do", &format!("work,{with}")).unwrap(), 0.3);
}
fn plays(with: &str) -> Life {
    let mut l = afternoon();
    begins(&mut l, with);
    l
}
fn secs(l: &mut Life, secs: f64) {
    for _ in 0..(secs / STEP).round() as usize {
        l.step(STEP);
    }
}
fn on(l: &Life, stage: Vec2) -> Vec2 {
    l.p.spot + Vec2::new(stage.x, -stage.y) * l.p.unit()
}
fn down(l: &mut Life, stage: Vec2) {
    // (People press what they see.)
    l.p.frame();
    let p = on(l, stage);
    l.p.pointer(Pointer::Down(p));
}
fn up(l: &mut Life, stage: Vec2) {
    let p = on(l, stage);
    l.p.pointer(Pointer::Up(p));
}
fn clicks(l: &mut Life, stage: Vec2) {
    down(l, stage);
    l.step(STEP);
    up(l, stage);
}
/// Every step until `is`, at most so many seconds; how long that took.
fn until(l: &mut Life, most: f64, what: &str, mut is: impl FnMut(&Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "{what}: waited {most} s in vain; it does {}, holds up {:?} and says {:?}", l.p.doing(), l.p.written()[0], l.said);
        l.step(STEP);
    }
    l.now.unix - start
}
fn words(l: &Life, occasion: &str) -> bool {
    let all = DEEDS[work()].says.iter().find(|s| s.0 == occasion).unwrap().1;
    l.said.iter().any(|w| all.contains(&w.1.as_str()))
}
/// This strip is up, and it waits for the stamp.
fn asks(l: &mut Life, strip: &str) {
    until(l, 9.0, strip, |l| l.p.written()[0] == strip);
    // (It comes out from under its wing first; and the last one it lays down before itself.)
    secs(l, if strip == ME { 1.4 } else { 0.35 });
}
/// People stamp all of these, and then its forehead.
fn works_through(l: &mut Life, strips: &[&str]) {
    for s in strips {
        asks(l, s);
        clicks(l, STRIP);
    }
    asks(l, ME);
    clicks(l, BROW);
}
/// So many pixels around this place are as red as the stamp is, and as nothing on the duck.
fn red(l: &mut Life, stage: Vec2) -> usize {
    let (mid, half) = (on(l, stage), 0.24 * l.p.unit());
    let f = l.p.frame();
    let mid = mid - Vec2::new(f.x as f32, f.y as f32);
    let near = |x: usize, y: usize| (Vec2::new(x as f32, y as f32) - mid).abs().max_element() < half;
    (0..f.body.w * f.body.h).filter(|i| near(i % f.body.w, i / f.body.w)).filter(|i| {
        let [r, g, b, _] = f.body.px[*i].map(i32::from);
        r > 180 && r - g > 75 && r - b > 75 && (g - b).abs() < 45
    }).count()
}

/// One strip after the other, and each comes true, at once. In the end it holds out its forehead: that is what it has come for.
#[test]
fn what_they_stamp_comes_true() {
    // What is to be seen then, and was not before.
    let shows: [fn(&Pose) -> bool; 4] = [
        |p| p.beak > 0.3,
        |p| p.foot[0].at.y > 0.30 && p.foot[1].at.y < 0.20,
        |p| p.foot[1].at.y > 0.30,
        |p| p.lean.x < -0.25,
    ];
    let mut l = plays("none+face");
    for (strip, is) in FIRST.iter().zip(shows) {
        asks(&mut l, strip);
        assert!(!is(l.p.pose()), "{strip}: and nobody has stamped that yet");
        clicks(&mut l, STRIP);
        until(&mut l, 2.0, strip, |l| is(l.p.pose()));
    }
    asks(&mut l, ME);
    let before = red(&mut l, HEAD);
    clicks(&mut l, BROW);
    // It holds still, for a whole second. Only its eyes go up to where the print is.
    secs(&mut l, 0.5);
    for _ in 0..50 {
        l.step(STEP);
        let p = l.p.pose();
        assert!(p.life < 0.05 && p.at.length() < 0.01 && p.face.look[1] > 0.8, "{p:?}");
    }
    let after = red(&mut l, HEAD);
    assert!(after > before + 40, "{before} red pixels on its forehead, and then {after}");
    until(&mut l, 2.0, "not a word", |l| words(l, "work.approved"));
    assert_eq!((l.p.memory.deeds[work()].times, l.p.memory.deeds[work()].far), (1, 5));
    until(&mut l, 15.0, "it does not go home", |l| l.p.together().is_none());
}

/// From the click to the blow it is a few pictures: that is heard, and the duck jumps.
#[test]
fn down_it_comes_in_no_time() {
    let mut l = plays("none+face");
    for strip in FIRST {
        asks(&mut l, strip);
        l.forget();
        clicks(&mut l, STRIP);
        let took = until(&mut l, 0.15, strip, |l| l.cues > 0 && l.p.pose().at.y > 0.006);
        assert!(took < 0.13, "{strip}: after {took} s");
    }
}

/// Whoever clicks and clicks is not too quick for it: one strip after the other, none of them twice, and it comes to its end.
#[test]
fn clicks_and_clicks() {
    for every in [3, 7, 12] {
        let mut l = plays("none+face");
        asks(&mut l, FIRST[0]);
        let (mut seen, start, mut n) = (Vec::<String>::new(), l.now.unix, 0);
        while l.p.memory.deeds[work()].times == 0 {
            assert!(l.now.unix - start < 25.0, "every {every} steps: {seen:?}");
            let now = l.p.written()[0].to_string();
            if !now.is_empty() && seen.last() != Some(&now) {
                seen.push(now);
            }
            let to = if seen.last().is_some_and(|s| s == ME) { BROW } else { STRIP };
            match n % every {
                0 => down(&mut l, to),
                1 => up(&mut l, to),
                _ => {}
            }
            l.step(STEP);
            n += 1;
            let p = l.p.pose();
            assert!((0.5..1.4).contains(&p.squash) && p.at.length() < 0.2, "every {every} steps: {p:?}");
        }
        assert_eq!(seen, [&FIRST[..], &[ME]].concat(), "every {every} steps");
        assert_eq!(l.p.memory.deeds[work()].far, 5);
    }
}

/// Nobody has a hand to spare: then it stamps everything by itself, and is through within forty seconds. It says what it wants once, as long
/// as people do not know how that goes.
#[test]
fn nobody_has_to_help() {
    for (times, most) in [(0, 40.0), (1, 40.0), (5, 34.0)] {
        let mut l = afternoon();
        l.p.memory.deeds[work()] = Past { times, ..Past::default() };
        begins(&mut l, "face");
        let took = until(&mut l, 60.0, "it does not end", |l| l.p.together().is_none());
        assert!(took <= most, "after {times} times: {took} s");
        assert!(words(&l, "work.solo") && !words(&l, "work.approved"), "{:?}", l.said);
        assert_eq!(words(&l, "work.nudge"), times < 2, "{:?}", l.said);
        assert_eq!(l.p.memory.deeds[work()].times, times + 1);
    }
}

/// They stamp the table, again and again, and never what it holds up; or they have taken the stamp, and stand there with it. It has patience
/// with that for a while. Then it goes on by itself, and before the minute is over so is all of it. (Every one of those presses is heard; and
/// what they press on the strip is theirs, as ever.)
#[test]
fn it_does_not_wait_for_ever() {
    const TABLE: Vec2 = Vec2::new(-0.80, 0.34);
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    down(&mut l, RESTS);
    points(&mut l, Vec2::new(0.9, 1.2), 0.1);
    until(&mut l, 56.0, "they hold the stamp", |l| l.p.together().is_none());
    assert_eq!(l.p.memory.deeds[work()].times, 1);

    // (`comes`: when it has the stamp in its beak they press where it has wanted that all the time.)
    for comes in [false, true] {
        let mut l = plays("none+face");
        asks(&mut l, FIRST[0]);
        let start = l.now.unix;
        while l.p.together().is_some() {
            let t = l.now.unix - start;
            assert!(t < 56.0, "after {t} s it still holds up {:?}", l.p.written()[0]);
            if comes && t > 24.0 && l.p.pose().beak > 0.09 {
                clicks(&mut l, STRIP);
                until(&mut l, 2.0, "no corn", |l| l.p.pose().beak > 0.3);
                works_through(&mut l, &FIRST[1..]);
                secs(&mut l, 0.1);
                break;
            }
            l.forget();
            clicks(&mut l, TABLE);
            secs(&mut l, 0.2);
            assert!(l.cues > 0 || l.p.memory.deeds[work()].times > 0, "after {t} s nobody hears that");
        }
        assert_eq!(l.p.memory.deeds[work()].times, 1);
    }
}

/// It has taken the stamp into its beak. There they are after all: then it is theirs again, and so is what is left to be stamped.
#[test]
fn whoever_comes_late_gets_the_stamp() {
    let mut l = plays("none+face");
    until(&mut l, 20.0, "it does not begin by itself", |l| words(l, "work.nudge"));
    until(&mut l, 5.0, "it does not take the stamp", |l| l.p.pose().beak > 0.09);
    clicks(&mut l, STRIP);
    until(&mut l, 2.0, "no corn", |l| l.p.pose().beak > 0.3);
    works_through(&mut l, &FIRST[1..]);
    until(&mut l, 3.0, "not a word", |l| words(l, "work.approved"));
    assert_eq!(l.p.memory.deeds[work()].far, 5);
}

/// People who mean the duck get the duck: it can be pinched while it is at work, that is no reason to go home, and for a moment it has a
/// print there.
#[test]
fn a_pinch_leaves_a_print() {
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    let bare = red(&mut l, HEAD);
    down(&mut l, HEAD);
    // (Where that is on its skin the last picture tells: here there is one after every step, as there is for people.)
    for _ in 0..12 {
        l.step(STEP);
        l.p.frame();
    }
    assert!(l.p.pinched());
    up(&mut l, HEAD);
    // (The stamp goes where their pointer goes.)
    let far = on(&l, Vec2::new(-2.5, 0.5));
    l.p.pointer(Pointer::Move(far));
    // (It has a look at whoever that was.)
    secs(&mut l, 1.4);
    let there = red(&mut l, HEAD);
    assert!(l.p.together() == Some(work()) && there > bare + 40, "{bare} red pixels, and then {there}");
    secs(&mut l, 2.0);
    let gone = red(&mut l, HEAD);
    assert!(gone < bare + 8, "{bare} red pixels, and in the end {gone}");
}

/// What may come in between. Each can be asked for, and after each it goes on.
#[test]
fn every_slip_comes_and_goes() {
    let up = |l: &Life, i: usize| l.p.pose().foot[i].at.y > 0.25;
    // Both of its feet are on the table, and nobody has allowed it that. Somebody looks: they are not. Then it asks.
    let mut l = plays("feet+face");
    asks(&mut l, FIRST[0]);
    clicks(&mut l, STRIP);
    until(&mut l, 6.0, "no feet", |l| up(l, 0) && up(l, 1) && l.p.written()[0].is_empty());
    let hand = on(&l, STRIP);
    l.p.pointer(Pointer::Move(hand));
    until(&mut l, 1.2, "its feet stay up there", |l| !up(l, 0) && !up(l, 1));
    works_through(&mut l, &FIRST[1..]);

    // There is something on this one that it does not want them to read. They stamp it all the same: that is a cart full of corn.
    let mut l = plays("covers+face");
    for s in &FIRST[..2] {
        asks(&mut l, s);
        clicks(&mut l, STRIP);
    }
    asks(&mut l, "玉米一车");
    until(&mut l, 1.0, "not a word", |l| words(l, "work.covers"));
    assert!(l.p.pose().foot[0].at.z > 0.9, "its foot is not before the words: {}", l.p.pose().foot[0].at);
    works_through(&mut l, &["玉米一车", FIRST[2], FIRST[3]]);
    until(&mut l, 1.0, "it does not count", |l| l.p.memory.deeds[work()].far == 6);

    // It nods off over it. The blow wakes it.
    let mut l = plays("naps+face");
    for s in &FIRST[..2] {
        asks(&mut l, s);
        clicks(&mut l, STRIP);
    }
    asks(&mut l, FIRST[2]);
    let shut = |l: &Life| l.p.pose().face.eye.iter().all(|e| e.upper < 0.2);
    let open = !shut(&l);
    until(&mut l, 1.5, "it stays awake", |l| shut(l));
    clicks(&mut l, STRIP);
    until(&mut l, 0.25, "it sleeps on", |l| !shut(l));
    assert!(open);
    works_through(&mut l, &FIRST[3..]);

    // It pulls the strip away in the last moment: then it has that on its belly, has a look at it, and that is just as good.
    let mut l = plays("snatch+face");
    for s in &FIRST[..2] {
        asks(&mut l, s);
        clicks(&mut l, STRIP);
    }
    asks(&mut l, FIRST[2]);
    clicks(&mut l, STRIP);
    until(&mut l, 1.3, "not a word", |l| words(l, "work.belly"));
    until(&mut l, 1.6, "it does not count", |l| up(l, 1));
    works_through(&mut l, &FIRST[3..]);
}

/// How a day at work ends: it can be told from each of them which one it is, and after each it is back where it was.
#[test]
fn every_ending_does_what_it_is_called_after() {
    let ends: [(&str, fn(&Life) -> bool); 4] = [
        // The last strip lies on its face. It lies on its back, soles up. It is not there. And there is somebody else with a strip.
        ("face", |l| l.p.written()[0] == "请假条" && l.p.pose().life < 0.05),
        ("flip", |l| l.p.pose().pitch > 1.4),
        ("ding", |l| l.p.pose().size < 0.2 && l.p.pose().at.x < -1.0),
        ("chick", |l| l.p.written()[0] == "今天我最大"),
    ];
    for (end, is) in ends {
        let mut l = plays(&format!("none+同意上一张+{end}"));
        works_through(&mut l, &["同意上一张"]);
        until(&mut l, 9.0, end, is);
        until(&mut l, 9.0, end, |l| l.p.together().is_none());
        secs(&mut l, 1.0);
        let p = l.p.pose();
        assert!(p.at.length() < 0.02 && (0.94..1.06).contains(&p.squash) && p.pitch.abs() < 0.03, "{end}: {p:?}");
    }
}

/// Whatever it is at, asleep, on its back, or not even there: half a second after something else has come it is a duck like any other, and
/// none of its things are left.
#[test]
fn cut_short_it_is_itself_again() {
    let area = |l: &mut Life| {
        let u = l.p.unit();
        l.p.frame().body.px.iter().filter(|p| p[3] > 8).count() as f32 / (u * u)
    };
    let mut l = afternoon();
    let idles = |l: &mut Life| {
        l.p.play(by_name("idle", "").unwrap(), 0.3);
        secs(l, 0.5);
    };
    idles(&mut l);
    let duck = area(&mut l);
    let check = |l: &mut Life, what: &str| {
        idles(l);
        let p = *l.p.pose();
        assert!((0.94..1.06).contains(&p.squash) && p.at.length() < 0.02 && p.pitch.abs() < 0.03, "{what}: {p:?}");
        let now = area(l);
        assert!((now - duck).abs() < 0.12, "{what}: {now} square units, and a duck has {duck}");
        l.p.memory.mark = None;
        secs(l, 0.6);
    };
    // While the table comes in, and while it waits for somebody.
    for after in [0.2, 0.5, 0.9, 1.3, 2.0, 7.0] {
        begins(&mut l, "none+face");
        secs(&mut l, after);
        check(&mut l, &format!("{after} s after the beginning"));
    }
    // While a strip comes true.
    for (strip, after) in [("玉米两根", 1.9), ("给左脚放假", 0.8), ("上班时躺着", 2.6), ("打盹带工资", 1.6), ("下雨算下班", 1.8), ("本鸭是领导", 0.9), ("玉米一车", 1.4)] {
        begins(&mut l, &format!("none+{strip}"));
        asks(&mut l, strip);
        clicks(&mut l, STRIP);
        secs(&mut l, after);
        check(&mut l, &format!("{strip}, {after} s after the stamp"));
    }
    // With its forehead on the table; approved; and while it goes home.
    for (end, times) in [("face", &[-1.0, 0.5, 4.0, 6.4, 8.2][..]), ("flip", &[3.6, 4.4, 6.5]), ("ding", &[3.2, 3.9, 5.5]), ("chick", &[3.6, 5.6, 7.0])] {
        for after in times {
            begins(&mut l, &format!("none+同意上一张+{end}"));
            asks(&mut l, "同意上一张");
            clicks(&mut l, STRIP);
            asks(&mut l, ME);
            if *after > 0.0 {
                clicks(&mut l, BROW);
                secs(&mut l, *after);
            }
            assert_eq!(l.p.together(), Some(work()), "{end}: over after {after} s");
            check(&mut l, &format!("{end}, {after} s after the last stamp"));
        }
    }
}

/// It says on its forehead that it is approved, and that stays there when it has gone home. Whoever rubs it to and fro, twice, has rubbed it
/// out. (It does not do that by itself.)
#[test]
fn what_is_on_its_forehead_can_be_rubbed_out() {
    let mut l = afternoon();
    secs(&mut l, 0.5);
    let bare = red(&mut l, HEAD);
    begins(&mut l, "none+同意上一张+face");
    works_through(&mut l, &["同意上一张"]);
    until(&mut l, 20.0, "it does not end", |l| l.p.together().is_none());
    until(&mut l, 2.0, "nothing is left", |l| l.p.wears() == Some(work()));
    l.p.play(by_name("idle", "").unwrap(), 0.3);
    secs(&mut l, 60.0);
    let there = red(&mut l, HEAD);
    assert!(there > bare + 40, "{bare} red pixels, and then {there}");
    // To and fro, and once more.
    down(&mut l, BROW);
    let mut rubs = 0.0;
    while l.p.wears().is_some() {
        rubs += STEP as f32;
        assert!(rubs < 2.0, "it is still there");
        let to = on(&l, BROW + Vec2::X * 0.24 * (rubs / 0.7 * std::f32::consts::TAU).sin());
        l.p.pointer(Pointer::Move(to));
        l.step(STEP);
    }
    assert!(rubs > 0.8, "it is gone after {rubs} s");
    up(&mut l, BROW);
    secs(&mut l, 1.0);
    let left = red(&mut l, HEAD);
    assert!(l.p.memory.mark.is_none() && left < bare + 8, "{bare} red pixels, and in the end {left}");
}

/// They have stamped that it need not wash. It remembers that, also when the program ends in this moment; and when they want to wash it, it
/// shows them the paper. That is good for once, and for three days.
#[test]
fn a_day_off_in_writing() {
    for (k, (strip, what)) in [("今天不洗澡", "bath"), ("今天不健身", "gym")].into_iter().enumerate() {
        let mut l = plays(&format!("none+{strip}"));
        asks(&mut l, strip);
        l.forget();
        clicks(&mut l, STRIP);
        until(&mut l, 0.3, "it does not keep that", |l| l.asked.contains(&Ask::Save));
        assert!(l.p.memory.leave[k] > 0.0 && l.p.memory.leave[1 - k] == 0.0);
        let (kept, then) = (l.p.save(), l.now.unix);
        assert!(kept.contains(&format!("leave.{what} ")), "{kept}");
        let wants = |l: &mut Life| {
            l.p.mood.set(60.0);
            l.forget();
            l.p.command(id::DO + deed(what) as u32);
            secs(l, 3.5);
            words(l, "work.paper")
        };
        for (later, shows) in [(60.0, true), (2.9 * DAY, true), (3.1 * DAY, false)] {
            l.again(clock(then + later), Some(&kept));
            // (The third time that they want anything of it: then it lets them wait for sure.)
            l.p.memory.sulks.asked = 2;
            secs(&mut l, 1.0);
            let waits = l.p.memory.sulks.waits;
            assert_eq!(wants(&mut l), shows, "{what}, {} days later: {:?} {:?}", later / DAY, l.did, l.said);
            if shows {
                // It has let them wait, and that counts like any other time; and now it has no such paper any more.
                assert_eq!((l.p.memory.sulks.waits, l.p.memory.leave), (waits + 1, [0.0; 2]));
                until(&mut l, 1.0, "and then it does not do it", |l| l.p.together() == Some(deed(what)));
                l.p.play(by_name("idle", "").unwrap(), 0.0);
                secs(&mut l, 1.0);
                assert!(!wants(&mut l), "{what}: twice");
            }
        }
    }
}

/// On the fifth day it is the chief; and what does a chief do? It gives them the rest of the day off, in writing: with a click it is theirs, to
/// send to whomever they like. On the same day it does not do that again, and not if nobody has stamped anything.
#[test]
fn one_day_there_is_something_for_them() {
    const GIFT: &str = "准你歇会儿";
    let round = |l: &mut Life, day: u32, hand: bool| {
        l.p.memory.deeds[work()] = Past { times: 4, far: 20, step: 3, day, last: l.now.unix - DAY };
        begins(l, "none+同意上一张+face");
        if hand {
            works_through(l, &["同意上一张"]);
        }
        let start = l.now.unix;
        while l.p.together().is_some() && l.p.written()[0] != GIFT {
            assert!(l.now.unix - start < 60.0);
            l.step(STEP);
        }
        l.p.together().is_some()
    };
    let mut l = afternoon();
    let today = gaga_core::mood::today(l.now);
    assert!(round(&mut l, today - 1, true));
    secs(&mut l, 0.5);
    l.forget();
    clicks(&mut l, Vec2::new(0.0, 0.70));
    l.step(STEP);
    assert!(l.asked.contains(&Ask::Copy), "{:?}", l.asked);
    until(&mut l, 2.5, "it does not end", |l| l.p.together().is_none());
    secs(&mut l, 1.0);
    assert!(!round(&mut l, today, true), "twice on a day");
    secs(&mut l, 1.0);
    assert!(!round(&mut l, today - 1, false), "and nobody has stamped anything");
}

/// Every other time it asks for something else. First comes something to eat, last a nap; nothing twice in a round; and sooner or later
/// people have seen most of what it can think of.
#[test]
fn it_always_thinks_of_something_else() {
    let mut l = afternoon();
    let mut all = std::collections::BTreeSet::new();
    for times in 1..26 {
        // (Another day: else it gets tired of it. What it has drawn already it knows as long as the program runs.)
        l.again(at(times as i64, 15, 0), None);
        l.p.mood.set(60.0);
        secs(&mut l, 1.0);
        l.p.memory.deeds[work()] = Past { times, far: 5 * times, step: 1, day: 1, last: l.now.unix - DAY };
        begins(&mut l, "face");
        let mut round = Vec::<String>::new();
        let mut n = 0;
        while round.last().is_none_or(|s| s != ME) {
            let now = l.p.written()[0].to_string();
            if !now.is_empty() && round.last() != Some(&now) {
                round.push(now);
            }
            // (Without pictures the skin is where it was in the last one: the strip does not need that.)
            match n % 12 {
                0 => {
                    let p = on(&l, STRIP);
                    l.p.pointer(Pointer::Down(p));
                }
                1 => up(&mut l, STRIP),
                _ => {}
            }
            l.step(STEP);
            n += 1;
            assert!(n < 1800, "round {times}: {round:?}");
        }
        round.pop();
        round.retain(|s| s != "玉米一车");
        let mut each = round.clone();
        each.sort();
        each.dedup();
        assert!(round.len() == 4 && each.len() == 4, "{round:?}");
        assert!(["玉米一根", "玉米两根", "早饭吃两回"].contains(&round[0].as_str()), "{round:?}");
        assert!(["打盹带工资", "开会改睡觉", "午觉睡到晚", "桌子换成床", "上班时躺着"].contains(&round[3].as_str()), "{round:?}");
        assert!(times != 1 || round[2].starts_with("今天不"), "{round:?}");
        all.extend(round);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        secs(&mut l, 0.5);
    }
    assert!(all.len() > 28, "{} strips: {all:?}", all.len());
}

/// On a telephone it comes to the middle first, wherever it was: nothing that people need is cut off by the edge of the screen,
/// and its cross least of all.
#[test]
fn on_a_telephone_all_of_it_is_there() {
    for (wide, scale, x) in [(360.0f32, 1.19f32, 0.6f32), (390.0, 1.30, 0.65), (360.0, 1.19, 0.9), (360.0, 1.0, 0.3), (320.0, 1.19, 0.5)] {
        let mut l = Life::new(at(0, 15, 0));
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 700.0, scale }];
        l.p.spot = Vec2::new(wide * x, 640.0);
        l.p.home = l.p.spot;
        l.p.mood.set(60.0);
        l.go(3.0);
        begins(&mut l, "none+face");
        secs(&mut l, 1.2);
        for _ in 0..600 {
            l.step(STEP);
            let (cross, u) = (l.p.cross().expect("a cross"), l.p.unit());
            assert!(cross.x + 0.165 * u <= wide, "{wide} wide, from {x}: the cross is at {cross}");
            assert!((l.p.spot.x - 0.5 * wide).abs() < 0.31 * u, "{wide} wide, from {x}: it stands at {}", l.p.spot);
            // The table, and the feet that will be on it.
            assert!(l.p.spot.x - 0.95 * u >= 0.0 && l.p.spot.x + 0.95 * u <= wide, "{wide} wide, from {x}: it stands at {}", l.p.spot);
        }
    }
}

// ---- what people see and hear of it ----

/// One step, and what is heard in it.
fn hears(l: &mut Life) -> Vec<Sound> {
    l.now = clock(l.now.unix + STEP);
    l.p.tick(STEP as f32, l.now);
    l.p.asks();
    l.p.cues().iter().map(|c| c.sound).collect()
}
/// Their pointer goes there, and stays for so many seconds.
fn points(l: &mut Life, stage: Vec2, time: f64) {
    let p = on(l, stage);
    l.p.pointer(Pointer::Move(p));
    secs(l, time);
}
/// There it is out of the way; and there the stamp is seen as long as nobody has it, the middle of its handle.
const AWAY: Vec2 = Vec2::new(-3.5, 0.5);
const RESTS: Vec2 = Vec2::new(1.26, 0.13);

/// One picture on the desktop: the duck and its things (0), and what is before them, its bubble and its cross (1).
struct Shot {
    at: Vec2,
    wide: usize,
    px: [Vec<[u8; 4]>; 2],
}
fn shot(l: &mut Life) -> Shot {
    let f = l.p.frame();
    Shot { at: Vec2::new(f.x as f32, f.y as f32), wide: f.body.w, px: [f.body.px.to_vec(), f.air.px.to_vec()] }
}
/// All pixels of a piece of the stage: its middle, and half of it.
fn piece(l: &Life, mid: Vec2, half: Vec2) -> Vec<Vec2> {
    let (u, mid) = (l.p.unit(), on(l, mid));
    let (from, n) = ((mid - half * u).floor() + 0.5, (2.0 * half * u).ceil());
    (0..n.y as usize).flat_map(|y| (0..n.x as usize).map(move |x| from + Vec2::new(x as f32, y as f32))).collect()
}
impl Shot {
    fn get(&self, at: Vec2, k: usize) -> [i32; 4] {
        let q = (at - self.at).floor();
        let inside = q.x >= 0.0 && q.y >= 0.0 && q.x < self.wide as f32;
        let px = inside.then(|| self.px[k].get(q.y as usize * self.wide + q.x as usize)).flatten();
        px.map_or([0; 4], |p| p.map(i32::from))
    }
    /// So many square units of that piece are like that.
    fn much(&self, l: &Life, mid: Vec2, half: Vec2, is: impl Fn(Vec2) -> bool) -> f32 {
        piece(l, mid, half).into_iter().filter(|p| is(*p)).count() as f32 / l.p.unit().powi(2)
    }
    /// So much of what is there now is not there any more in the next one.
    fn loses(&self, l: &Life, next: &Shot) -> f32 {
        let gone = |p: Vec2, k: usize| self.get(p, k)[3] > 200 && next.get(p, k)[3] < 30;
        self.much(l, Vec2::new(0.0, 1.2), Vec2::new(2.4, 1.9), |p| gone(p, 0) || gone(p, 1))
    }
}
fn is_red(p: [i32; 4]) -> bool {
    p[0] > 180 && p[0] - p[1] > 75 && p[0] - p[2] > 75 && (p[1] - p[2]).abs() < 45
}
fn is_corn(p: [i32; 4]) -> bool {
    p[0] > 200 && p[1] > 140 && p[2] < 110 && p[0] - p[2] > 110
}

/// Nobody helps, or nobody any more: then it stamps what is left by itself. Each strip is up once, and long enough to be read; and it rustles
/// when paper is moved, and not all the time.
#[test]
fn by_itself_it_takes_one_after_the_other() {
    for helped in [0, 1, 3] {
        let mut l = plays("none+face");
        for s in &FIRST[..helped] {
            asks(&mut l, s);
            clicks(&mut l, STRIP);
        }
        points(&mut l, AWAY, 0.0);
        let (mut seen, mut rustles) = (Vec::<(String, f64)>::new(), 0);
        while l.p.together().is_some() {
            rustles += hears(&mut l).iter().filter(|s| **s == Sound::Rustle).count();
            let now = l.p.written()[0].to_string();
            if now.is_empty() {
                continue;
            }
            if seen.last().is_none_or(|s| s.0 != now) {
                assert!(seen.iter().all(|s| s.0 != now), "people stamp {helped}: {now} is up once more, after {seen:?}");
                seen.push((now, 0.0));
            }
            seen.last_mut().unwrap().1 += STEP;
        }
        assert!(seen.iter().all(|s| s.1 > 0.5) && rustles <= 9, "people stamp {helped}: it rustles {rustles} times, and {seen:?}");
    }
}

/// The stamp waits beside the table to be taken: it stays there when their pointer comes, wherever on it that is, and what they press there
/// is theirs, and not whatever lies behind it on their desktop: also right beside its thin handle, and the second half of a double click.
/// Nothing is stamped by that.
#[test]
fn the_stamp_waits_to_be_taken() {
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    // (Its handle, its knob, and its foot on the left and on the right. And beside it, all around.)
    let on_it = [Vec2::ZERO, Vec2::new(0.0, 0.18), Vec2::new(-0.11, -0.15), Vec2::new(0.11, -0.15)];
    let beside = [Vec2::new(-0.12, 0.17), Vec2::new(0.12, 0.15), Vec2::new(-0.22, 0.02), Vec2::new(0.20, 0.02)];
    for (k, by) in on_it.into_iter().chain(beside).enumerate() {
        points(&mut l, RESTS + by, 0.5);
        let p = on(&l, RESTS + by);
        assert!(shot(&mut l).get(p, 0)[3] > 200 || k >= on_it.len(), "{by}: it is not there");
        for click in [1, 2] {
            // (The page and the window ask for that first.)
            assert!(l.p.solid(p) && l.p.pointer(Pointer::Down(p)), "{by}, click {click}: that goes to whatever lies behind it");
            assert!(hears(&mut l).contains(&Sound::Tick), "{by}, click {click}: not a sound");
            l.p.pointer(Pointer::Up(p));
            secs(&mut l, 0.12);
            l.p.frame();
        }
        secs(&mut l, 0.4);
        assert!(l.p.written()[0] == FIRST[0] && l.p.together() == Some(work()), "{by}: {:?}", l.p.written());
        points(&mut l, AWAY, 0.4);
    }
    // (And a hand further to the right there is only their desktop.)
    points(&mut l, RESTS + Vec2::X * 0.6, 0.2);
    let p = on(&l, RESTS + Vec2::X * 0.6);
    l.p.frame();
    assert!(!l.p.solid(p) && !l.p.pointer(Pointer::Down(p)));
}

/// Or they carry it, with a mouse or with a finger, and it comes down where they let go of it. If nothing is there it goes home, and nothing is
/// stamped.
#[test]
fn the_stamp_can_be_carried() {
    for means in [Means::Desk, Means::Touch] {
        let mut l = plays("none+face");
        l.p.means = means;
        asks(&mut l, FIRST[0]);
        let carries = |l: &mut Life, to: Vec2| {
            down(l, RESTS);
            for k in 1..=24 {
                points(l, RESTS.lerp(to, k as f32 / 24.0), STEP);
            }
            up(l, to);
        };
        carries(&mut l, Vec2::new(-1.35, 1.30));
        points(&mut l, AWAY, 0.8);
        let p = on(&l, RESTS);
        assert!(l.p.written()[0] == FIRST[0] && shot(&mut l).get(p, 0)[3] > 200, "{means:?}: it does not go home");
        carries(&mut l, STRIP);
        until(&mut l, 1.6, "no corn", |l| l.p.pose().beak > 0.3);
    }
}

/// Whoever points at a strip can read it, and see the place on its forehead: the stamp hangs beside that until they press.
#[test]
fn the_stamp_hangs_beside_what_it_is_for() {
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    for x in [-0.40, -0.10, 0.15, 0.40] {
        points(&mut l, Vec2::new(x, 0.62), 0.3);
        let s = shot(&mut l);
        let n = s.much(&l, Vec2::new(0.0, 0.62), Vec2::new(0.48, 0.12), |p| is_red(s.get(p, 0)));
        assert!(n < 0.002, "their pointer is at {x}, and the stamp covers {n} square units of the words");
    }
}

/// On glass there is no pointer: the stamp shows where it is wanted. It hangs right above the place that is drawn on its forehead, and that is
/// still to be seen.
#[test]
fn on_glass_the_stamp_shows_where() {
    let mut l = plays("none+同意上一张+face");
    l.p.means = Means::Touch;
    asks(&mut l, "同意上一张");
    clicks(&mut l, STRIP);
    asks(&mut l, ME);
    // (Wood, or red rubber: nothing on its forehead is like that.)
    let stamp = |p: [i32; 4]| p[3] > 200 && p[0] - p[2] > 60;
    let mut shows = 0;
    for _ in 0..240 {
        l.step(STEP);
        let s = shot(&mut l);
        if s.much(&l, Vec2::new(0.03, 1.56), Vec2::new(0.12, 0.08), |p| stamp(s.get(p, 0))) > 0.015 {
            shows += 1;
            let hides = s.much(&l, Vec2::new(0.03, 1.27), Vec2::new(0.08, 0.05), |p| stamp(s.get(p, 0)));
            assert!(hides < 0.008, "it stands on what it shows: {hides} square units");
        }
    }
    assert!(shows > 24, "it hangs there for {shows} pictures");
}

/// Somebody pokes it while something is in the air: it has a look at them, and that comes down all the same, and right onto its head.
#[test]
fn what_is_in_the_air_does_not_wait() {
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    clicks(&mut l, STRIP);
    secs(&mut l, 0.66);
    clicks(&mut l, HEAD);
    let heard: Vec<Sound> = (0..24).flat_map(|_| hears(&mut l)).collect();
    assert!(heard.contains(&Sound::Bonk), "{heard:?}");
}

/// It has pulled its strip away, and has the print on its belly: for most of a second that is all there is to be seen.
#[test]
fn it_has_been_quick_for_nothing() {
    let mut l = plays("snatch+face");
    for s in &FIRST[..2] {
        asks(&mut l, s);
        clicks(&mut l, STRIP);
    }
    asks(&mut l, FIRST[2]);
    points(&mut l, AWAY, 0.3);
    let bare = red(&mut l, STRIP);
    clicks(&mut l, STRIP);
    points(&mut l, AWAY, 0.0);
    for k in 1..=64 {
        l.step(STEP);
        let there = red(&mut l, STRIP);
        assert!(k < 5 || there > bare + 150, "{k} pictures later: {bare} red pixels before, and now {there}");
    }
}

/// It has tipped over, and its table with it. That one is on its feet again first, all by itself, and off it trots, while the duck still lies there:
/// what stands on a floor does not get smaller there until it is gone.
#[test]
fn its_table_goes_home_by_itself() {
    let mut l = plays("none+同意上一张+flip");
    works_through(&mut l, &["同意上一张"]);
    points(&mut l, AWAY, 0.0);
    until(&mut l, 6.0, "it does not tip over", |l| l.p.pose().pitch > 1.4);
    // (Notes lie there as well in the end, and those have brown words on them.)
    let brown = |[r, g, b, a]: [i32; 4]| a > 200 && (130..225).contains(&r) && r - b > 60 && g < 175;
    let wood = |l: &Life, s: &Shot| s.much(l, Vec2::new(0.0, 0.0), Vec2::new(0.9, 0.16), |p| brown(s.get(p, 0)));
    let (mut trots, mut pictures, mut was) = (0, 0, shot(&mut l));
    let lies = wood(&l, &was);
    while l.p.together().is_some() && l.p.pose().pitch > 1.4 {
        trots += hears(&mut l).iter().filter(|s| **s == Sound::Step).count();
        pictures += 1;
        let now = shot(&mut l);
        let n = was.loses(&l, &now);
        assert!(n < 0.16, "{n} square units are gone in one picture");
        // It lies behind that table as long as the table lies there: all of it, and the tip of its tail as well. (No paper is down yet.)
        let tail = now.much(&l, Vec2::new(0.0, -0.172), Vec2::new(0.12, 0.025), |p| now.get(p, 0)[3] > 200);
        assert!(!(20..60).contains(&pictures) || tail < 0.0003, "picture {pictures}: {tail} square units look out below the table");
        was = now;
    }
    let left = wood(&l, &was);
    assert!(trots >= 3 && lies > 0.08 && left < 0.25 * lies, "{trots} steps; {lies} square units of wood lay there, and {left} are left");
}

/// A whole cart of corn has come down. Whatever does not roll away lies there while it goes on, and at the end of the day it goes home with the table.
#[test]
fn what_has_come_down_lies_there() {
    let mut l = plays("none+玉米一车+给左脚放假+同意上一张+face");
    for s in ["玉米一车", "给左脚放假"] {
        asks(&mut l, s);
        clicks(&mut l, STRIP);
    }
    asks(&mut l, "同意上一张");
    let corn = |l: &mut Life| {
        let s = shot(l);
        [-1.12, 1.10].map(|x| s.much(l, Vec2::new(x, 0.05), Vec2::new(0.36, 0.26), |p| is_corn(s.get(p, 0))))
    };
    let there = corn(&mut l);
    assert!(there.iter().all(|n| *n > 0.03), "{there:?}");
    clicks(&mut l, STRIP);
    asks(&mut l, ME);
    clicks(&mut l, BROW);
    until(&mut l, 20.0, "it does not end", |l| l.p.together().is_none());
    secs(&mut l, 0.6);
    let there = corn(&mut l);
    assert!(there.iter().all(|n| *n < 0.002), "{there:?} is left of it");
}

/// Once in a long while somebody else would like something signed. It is its forehead that does that: nobody sees the print until it turns that
/// strip round. And whoever comes runs in and out again, and is not there from one picture to the next.
#[test]
fn somebody_else_wants_something() {
    let mut l = plays("none+同意上一张+chick");
    works_through(&mut l, &["同意上一张"]);
    points(&mut l, AWAY, 0.0);
    until(&mut l, 4.0, "nobody comes", |l| l.p.pose().life > 0.9 && l.p.written()[0].is_empty());
    let (mut was, mut at, mut bang, mut turned) = (shot(&mut l), 0.0, None, None);
    while l.p.together().is_some() {
        let heard = hears(&mut l);
        at += STEP;
        let now = shot(&mut l);
        let (comes, goes) = (now.loses(&l, &was), was.loses(&l, &now));
        assert!(comes < 0.12 && goes < 0.12, "{at} s: {comes} square units come in one picture, and {goes} go");
        if heard.contains(&Sound::Bonk) {
            bang = Some(at);
        }
        // (On the strip, when that is where people read it: not the stamp, nor what it has on its own forehead.)
        let print = now.much(&l, Vec2::new(0.35, 0.72), Vec2::new(0.55, 0.25), |p| is_red(now.get(p, 0)));
        if bang.is_some() && l.p.written()[0] == "今天我最大" && print > 0.004 {
            turned.get_or_insert(at);
        }
        was = now;
    }
    let (bang, turned) = (bang.expect("not a stamp"), turned.expect("nobody sees it"));
    assert!((0.25..0.9).contains(&(turned - bang)), "stamped after {bang} s, and to be seen after {turned} s");
}

/// Cut short, everything gets smaller where it is, or runs off, within a third of a second: no piece of it is gone from one picture to the next.
#[test]
fn nothing_goes_at_once() {
    const ONE: &str = "同意上一张";
    for (with, strips, after) in [
        ("none+玉米一车+face", &["玉米一车"][..], 1.3), ("none+玉米一车+face", &["玉米一车"], 2.4),
        ("none+同意上一张+ding", &[ONE, ME], 3.1), ("none+同意上一张+flip", &[ONE, ME], 4.4),
        ("none+同意上一张+chick", &[ONE, ME], 4.4), ("none+同意上一张+chick", &[ONE, ME], 6.0),
    ] {
        let mut l = plays(with);
        for s in strips {
            asks(&mut l, s);
            clicks(&mut l, if *s == ME { BROW } else { STRIP });
        }
        points(&mut l, Vec2::new(1.6, 0.4), after);
        let mut was = shot(&mut l);
        l.p.play(by_name("idle", "").unwrap(), 0.3);
        for k in 0..40 {
            l.step(STEP);
            let now = shot(&mut l);
            let n = was.loses(&l, &now);
            assert!(n < 0.16, "{with}, {after} s after the last stamp: {n} square units are gone in picture {k}");
            was = now;
        }
    }
}

/// However low it feels: at its table it looks out over its strip, as it does on other days.
#[test]
fn it_sits_up_however_it_feels() {
    let sits = |mood: f32| {
        let mut l = afternoon();
        l.p.mood.set(mood);
        secs(&mut l, 1.0);
        begins(&mut l, "none+face");
        asks(&mut l, FIRST[0]);
        secs(&mut l, 0.6);
        let p = *l.p.pose();
        (p.squash, p.head.x, p.lean.x)
    };
    let (glad, low) = (sits(60.0), sits(5.0));
    assert!((glad.0 - low.0).abs() < 0.03 && (glad.1 - low.1).abs() < 0.08 && (glad.2 - low.2).abs() < 0.05, "{glad:?}, and in a low mood {low:?}");
}

/// There is no room above its head: what it says comes beside it then, or below, and does not lie on what people are to read.
#[test]
fn what_it_says_does_not_hide_what_it_asks() {
    let mut l = afternoon();
    l.p.spot.y = 2.15 * l.p.unit();
    l.p.home = l.p.spot;
    begins(&mut l, "none+face");
    let mut both = 0;
    for _ in 0..300 {
        l.step(STEP);
        if l.p.words().is_none() || l.p.written()[0].is_empty() {
            continue;
        }
        both += 1;
        let s = shot(&mut l);
        let n = s.much(&l, Vec2::new(0.0, 0.62), Vec2::new(0.55, 0.18), |p| s.get(p, 1)[3] > 60);
        assert!(n < 0.01, "{n} square units of its strip are behind {:?}", l.p.words());
    }
    assert!(both > 30, "{both} pictures with both of them: {:?}", l.said);
}

/// While it only sits there its picture is as small as it can be, for that is what every single one costs. Also after something has come down from
/// the sky.
#[test]
fn its_picture_is_small_while_it_waits() {
    let mut l = plays("none+face");
    for s in &FIRST[..2] {
        asks(&mut l, s);
        // (What it says has to go somewhere, and does not stay.)
        until(&mut l, 6.0, "it goes on talking", |l| l.p.words().is_none());
        secs(&mut l, 0.4);
        let u = l.p.unit();
        let f = l.p.frame();
        let (w, h) = (f.body.w as f32 / u, f.body.h as f32 / u);
        assert!(w < 3.1 && h < 2.8, "{s}: {w} units wide and {h} high");
        clicks(&mut l, STRIP);
    }
}

/// Their window becomes narrower while it sits there: a second later all of it is to be seen again.
#[test]
fn it_moves_in_with_the_window() {
    let mut l = plays("none+face");
    asks(&mut l, FIRST[0]);
    let u = l.p.unit();
    l.p.areas[0].w = l.p.spot.x + 1.02 * u;
    l.p.stays_in();
    secs(&mut l, 1.2);
    let (wide, cross) = (l.p.areas[0].w, l.p.cross().expect("a cross"));
    assert!(l.p.together() == Some(work()) && cross.x + 0.165 * u <= wide && l.p.spot.x + 1.35 * u <= wide, "{wide} wide: its cross is at {cross}, and it stands at {}", l.p.spot);
}

/// What has been stamped can still be read: the print stands behind the words, and not on them.
#[test]
fn a_print_stands_behind_the_words() {
    let mut l = afternoon();
    l.p.play(by_name("balk", "paper,bath").unwrap(), 0.2);
    secs(&mut l, 0.8);
    let s = shot(&mut l);
    let strip = piece(&l, Vec2::new(0.0, 0.76), Vec2::new(0.60, 0.28));
    let red: Vec<Vec2> = strip.iter().copied().filter(|p| is_red(s.get(*p, 0))).collect();
    let (low, high) = red.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let dark = |p: &&Vec2| s.get(**p, 0)[0] < 150 && s.get(**p, 0)[3] > 200;
    let under = strip.iter().filter(dark).filter(|p| p.cmpge(low - 1.0).all() && p.cmple(high + 1.0).all()).count();
    let words = strip.iter().filter(dark).filter(|p| p.x < low.x - 1.0).count();
    assert!(red.len() > 60 && words > 100 && under < 20, "{} red pixels, {under} dark ones under them, and {words} beside them", red.len());
}

/// Esc on the page presses its cross, and no pointer is anywhere near that then, or has ever been.
#[test]
fn its_cross_can_be_pressed_from_afar() {
    let mut l = plays("none+face");
    secs(&mut l, 1.5);
    let p = l.p.cross().expect("a cross");
    l.p.pointer(Pointer::Down(p));
    l.p.pointer(Pointer::Up(p));
    until(&mut l, 0.5, "it goes on", |l| l.p.together().is_none());
}

/// It is approved for twenty minutes, whatever it does meanwhile: also while it gives them something.
#[test]
fn it_stays_approved_whatever_it_does() {
    let mut l = afternoon();
    l.p.memory.mark = Some((work(), l.now.unix + 1200.0));
    secs(&mut l, 1.0);
    l.p.play(by_name("give", "").unwrap(), 0.2);
    for k in 1..=8 {
        secs(&mut l, 1.0);
        // (In all of the picture: it turns round, and nothing else on it is as red as that.)
        let there = l.p.frame().body.px.iter().filter(|p| is_red(p.map(i32::from))).count();
        assert!(l.p.doing() == "give" && there > 100, "{k} s later it does {}, and there are {there} red pixels on it", l.p.doing());
    }
}
