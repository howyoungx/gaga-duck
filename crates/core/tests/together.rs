//! What everything they can do together has to stand, whatever it is: chosen from the menu, cut short at any moment, pulled about
//! all the while, left alone; on a desktop, on a telephone; on the first day, and when the duck is sad.
mod common;
#[path = "common/honest.rs"]
mod honest;
use common::{at, written, Life, HOUR};
use gaga_core::acts::by_name;
use gaga_core::acts::together::{ways, BALK, DEEDS};
use gaga_core::canvas::Canvas;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::memory::{Memory, Past, Sulks};
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Ask, Means, Pet, Pointer};
use gaga_core::pose::Pose;
use gaga_core::util::Rng;

/// So long any of them may go on without a hand (seconds), and so soon something has to be seen of it.
const LONGEST: f64 = 60.0;
const SOON: f64 = 2.0;

fn afternoon() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(3.0);
    l.forget();
    l
}
/// Sixty steps a second, as on a screen; until `is`, or so many seconds at most. Gives how long that took.
fn until(l: &mut Life, most: f64, mut is: impl FnMut(&mut Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "waited {most} s in vain, and it does {:?}: {:?}", l.p.doing(), l.did);
        l.step(1.0 / 60.0);
    }
    l.now.unix - start
}
/// How much of the desktop the two sheets cover (square units).
fn covers(l: &mut Life) -> f32 {
    let u = l.p.unit();
    let f = l.p.frame();
    f.body.px.iter().zip(&f.air.px).filter(|(a, b)| a[3] > 8 || b[3] > 8).count() as f32 / (u * u)
}
/// Another posture (or it has blown up its cheeks), and not only another breath.
fn other(a: &Pose, b: &Pose) -> bool {
    let by = 0.2 * (a.cheek[0] - b.cheek[0]).abs() + a.at.distance(b.at) + (a.hips - b.hips).length() + (a.head - b.head).length() + (a.lean - b.lean).length();
    by + (a.yaw - b.yaw).abs() + (a.pitch - b.pitch).abs() + (a.roll - b.roll).abs() + (a.squash - b.squash).abs() > 0.15
}
/// It has done things with them before, and did the last of them at once; and it lets them wait the next time that it talks back, unless
/// it has done so just now.
fn knows(p: &mut Pet) {
    p.memory.sulks = Sulks { asked: 9, ..Sulks::default() };
}
/// They choose this until it lets them wait for it.
fn waits(l: &mut Life, what: u32) {
    for _ in 0..40 {
        knows(&mut l.p);
        l.p.mood.set(60.0);
        l.forget();
        l.p.command(what);
        l.step(1.0 / 60.0);
        l.step(1.0 / 60.0);
        if l.p.doing() == BALK {
            return;
        }
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        l.go(0.5);
    }
    panic!("it never lets them wait for {what}");
}
/// Its belly, where one sees that: with a tub over its head it is further down.
fn belly(l: &mut Life) -> Vec2 {
    let (at, low) = (l.belly(), Vec2::new(0.0, 0.4 * l.p.unit()));
    let f = l.p.frame();
    let [r, g, b, _] = f.body.px[(at.y as i32 - f.y) as usize * f.body.w + (at.x as i32 - f.x) as usize].map(|v| v as i32);
    if r > g + 14 && g > b + 14 && (80..200).contains(&b) && r < 238 { at + low } else { at }
}
/// It has said that it will not.
fn mouths(l: &Life) -> bool {
    let own = |w: &str| DEEDS.iter().any(|d| d.says.iter().any(|s| s.0 == format!("{}.no", d.name) && s.1.contains(&w)));
    l.said.iter().any(|w| own(&w.1) || [Say::Mouth, Say::Bargain, Say::Feet].iter().any(|s| lines(*s).iter().any(|a| a.0 == w.1)))
}
/// All that it may answer back to.
fn wishes() -> Vec<u32> {
    [id::ROPE, id::CATCH].into_iter().chain((0..DEEDS.len()).map(|k| id::DO + k as u32)).collect()
}
/// What the studio calls that.
fn named(what: u32) -> &'static str {
    match what {
        id::ROPE => "rope",
        id::CATCH => "catch",
        _ => DEEDS[(what - id::DO) as usize].name,
    }
}
/// It does now what they have chosen.
fn does(l: &Life, what: u32) -> bool {
    match what {
        id::ROPE => l.p.doing() == "rope",
        id::CATCH => l.p.doing() == "catch",
        _ => l.p.together().is_some_and(|k| id::DO + k as u32 == what),
    }
}

#[test]
fn it_does_what_people_choose_and_ends_by_itself() {
    for (k, d) in DEEDS.iter().enumerate() {
        let mut l = afternoon();
        let (home, was, level, alone) = (l.p.spot, *l.p.pose(), l.level(), covers(&mut l));
        l.p.command(id::DO + k as u32);
        let took = until(&mut l, SOON, |l| l.p.together() == Some(k));
        assert!(took < 0.2, "{}: it begins after {took} s", d.name);
        until(&mut l, SOON, |l| other(l.p.pose(), &was) || (covers(l) - alone).abs() > 0.15);
        let took = until(&mut l, LONGEST, |l| l.p.together().is_none());
        assert!(took > 3.0, "{}: over after {took} s", d.name);
        // It comes home, and nothing of it is left.
        until(&mut l, 20.0, |l| l.p.doing() == "idle" && l.p.spot.distance(home) < 0.1 * l.p.unit());
        l.go(2.0);
        assert!(l.level() > level + 3.0, "{}: {} was {level}", d.name, l.level());
        let p = l.p.memory.deeds[k];
        assert!(p.times == 1 && p.step == 1 && p.last > 1.0, "{}: {p:?}", d.name);
        assert!(l.asked.contains(&Ask::Save) && !l.did(BALK), "{}: {:?}", d.name, l.did);
        // On the next day it still knows.
        l.restart(20.0 * HOUR);
        assert_eq!(l.p.memory.deeds[k], p, "{}", d.name);
    }
}

/// Every ending it has, also the ones that hardly ever come: all of them come to an end, and are paid; it does not talk all the while.
#[test]
fn it_ends_in_every_way() {
    for d in DEEDS {
        assert!(d.ends.len() >= 2, "{}: always the same ending", d.name);
        for end in d.ends.iter().chain(d.rare) {
            let mut l = afternoon();
            let level = l.level();
            l.p.play(by_name("do", &format!("{},{end}", d.name)).unwrap(), 0.3);
            l.forget();
            until(&mut l, LONGEST, |l| l.p.together().is_none());
            assert!(l.level() > level + 3.0, "{} {end}: {} was {level}", d.name, l.level());
            assert!(l.said.len() <= 4, "{} {end}: {:?}", d.name, l.said);
        }
    }
}

/// However often they do it in one day, it gets better at it by one step, and the next day by one more. What it was like it tells them
/// when they meet again, once; after a week it does not speak of it any more.
#[test]
fn it_gets_better_from_day_to_day_and_remembers() {
    for (k, d) in DEEDS.iter().enumerate() {
        let next = d.says.iter().find(|s| s.0 == format!("{}.next", d.name)).unwrap_or_else(|| panic!("{} has nothing to tell the next day", d.name)).1;
        let mut l = afternoon();
        let once = |l: &mut Life| {
            l.p.play(by_name("do", d.name).unwrap(), 0.3);
            until(l, LONGEST, |l| l.p.together().is_none());
        };
        once(&mut l);
        once(&mut l);
        assert_eq!((l.p.memory.deeds[k].times, l.p.memory.deeds[k].step), (2, 1), "{}", d.name);
        let tells = |l: &Life| l.said.iter().filter(|w| next.contains(&w.1.as_str())).count();
        l.p.memory.tale = Some((k, l.p.memory.deeds[k].day));
        l.quick(1200.0, 0.25);
        assert_eq!(tells(&l), 0, "{}: on the same day", d.name);
        for (days, times) in [(1, 1), (5, 1), (9, 0)] {
            let mut l = days_later(&l, days);
            l.p.mood.set(60.0);
            l.quick(240.0, 0.25);
            assert_eq!(tells(&l), times, "{} after {days} days: {:?}", d.name, l.said);
            once(&mut l);
            assert_eq!(l.p.memory.deeds[k].step, 2, "{}", d.name);
        }
    }
}
/// The same duck so many days later, at the same hour. (Somebody has looked after it meanwhile.)
fn days_later(l: &Life, days: i64) -> Life {
    let mut n = Life::new(at(days, 15, 0));
    (n.p.memory.deeds, n.p.memory.tale) = (l.p.memory.deeds, l.p.memory.tale);
    n.p.memory.knows = Memory::PINCHED | Memory::LIFTED | Memory::MENU;
    n
}

/// The third time within ten minutes it is tired: that is a short one.
#[test]
fn it_gets_tired_of_it() {
    for d in DEEDS {
        let mut l = afternoon();
        let took: Vec<f64> = (0..3).map(|_| {
            l.p.play(by_name("do", d.name).unwrap(), 0.3);
            l.step(1.0 / 60.0);
            until(&mut l, LONGEST, |l| l.p.together().is_none())
        }).collect();
        assert!(took[2] <= 32.0, "{}: {took:?}", d.name);
    }
}

/// People have worked for half an hour: it takes out something to do, too, beside them. It stays where it is, says nothing and is not
/// heard; when they stop, it stops. Not more often than four times a day.
#[test]
fn it_works_beside_whoever_works() {
    let names: Vec<_> = DEEDS.iter().filter_map(|d| Some(d.along?().name())).collect();
    if names.is_empty() {
        return;
    }
    let mut l = Life::new(at(0, 9, 0));
    (l.p.world.typing, l.p.world.quiet) = (true, 0.5);
    l.p.mood.set(70.0);
    l.go(5.0);
    l.forget();
    let (home, mut times, mut was, mut first) = (l.p.spot, 0, false, 0.0);
    for i in 0..8 * 3600 {
        l.p.mood.set(70.0);
        l.step(1.0);
        let on = names.contains(&l.p.doing());
        if on && !was {
            times += 1;
            first = if times == 1 { i as f64 } else { first };
            (l.cues, l.said) = (0, vec![]);
        }
        if on {
            assert!(l.p.spot.distance(home) < 0.3 * l.p.unit() && l.cues == 0 && l.said.is_empty(), "{:?} {}", l.said, l.cues);
        }
        was = on;
    }
    assert!((25.0 * 60.0..50.0 * 60.0).contains(&first) && times == 4, "{times} times, first after {first} s");
    // They stop: it looks up, and then it puts its things away.
    for d in DEEDS {
        let Some(along) = d.along else { continue };
        // (There they are again, after those who have just gone.)
        (l.p.world.typing, l.p.world.quiet) = (true, 0.5);
        l.p.play(along(), 0.3);
        l.go(5.0);
        let name = l.p.doing();
        for i in 0..64 {
            (l.p.world.typing, l.p.world.quiet) = (false, i as f32);
            l.go(1.0);
        }
        assert!(l.p.doing() != name, "{}: they have gone, and it is still at it", d.name);
    }
}

/// What it does by itself once it knows how it goes: that is over soon, and not a word is said.
#[test]
fn it_practises_when_nobody_looks() {
    let mut l = afternoon();
    let names: Vec<_> = DEEDS.iter().map(|d| d.alone.map(|a| a().name())).collect();
    for (k, d) in DEEDS.iter().enumerate() {
        let Some(alone) = d.alone else { continue };
        l.p.play(alone(), 0.3);
        l.forget();
        let name = l.p.doing();
        until(&mut l, 45.0, |l| l.p.doing() != name);
        assert!(l.said.is_empty(), "{}: {:?}", d.name, l.said);
        // Not before they have done it twice.
        for times in [0, 2] {
            l.again(at(0, 9, 0), None);
            l.p.memory.deeds = Default::default();
            l.p.memory.deeds[k] = Past { times, ..Past::default() };
            l.p.world.quiet = 30.0;
            l.forget();
            for _ in 0..9 * 3600 {
                l.p.mood.set(70.0);
                l.step(1.0);
            }
            assert_eq!(l.did(name), times == 2, "{} after {times} times", d.name);
            assert!(!l.did.iter().any(|a| names.contains(&Some(a.1)) && a.1 != name));
        }
    }
}

/// Takes hold of it where nothing that it holds is before its belly; gives where that is.
fn pinches(l: &mut Life) -> Option<Vec2> {
    l.p.frame();
    [0.8, 0.5, 1.1, 1.5].map(|y| l.p.spot - Vec2::Y * y * l.p.unit()).into_iter().find(|at| {
        l.p.pointer(Pointer::Down(*at));
        l.step(1.0 / 60.0);
        l.p.pinched() || {
            l.p.pointer(Pointer::Up(*at));
            false
        }
    })
}
/// Pinched in the middle of it, it goes on; lifted off the desktop, that is the end of it, and its things are gone at once.
#[test]
fn it_goes_on_when_it_is_pinched_and_not_when_it_is_lifted() {
    for (k, d) in DEEDS.iter().enumerate() {
        for after in [2.5, 9.0, 16.0] {
            let mut l = afternoon();
            // (It has said hello.)
            until(&mut l, 20.0, |l| l.p.words().is_none() && l.p.doing() == "idle");
            l.p.command(id::DO + k as u32);
            l.go(after);
            if l.p.together().is_none() {
                continue;
            }
            let Some(at) = pinches(&mut l) else { panic!("{} after {after} s: nothing of it can be pinched", d.name) };
            l.go(0.5);
            l.p.pointer(Pointer::Up(at));
            l.go(1.0);
            assert_eq!(l.p.together(), Some(k), "{} after {after} s: pinched, it forgets it", d.name);
            l.p.pointer(Pointer::Down(at));
            for i in 1..=30 {
                l.p.pointer(Pointer::Move(at - Vec2::new(5.0 * i as f32, 5.0 * i as f32)));
                l.step(1.0 / 60.0);
            }
            assert!(l.p.together().is_none() && l.p.doing() == "carry", "{} after {after} s: it does {}", d.name, l.p.doing());
            l.go(0.5);
            let mut bare = afternoon();
            bare.p.play(by_name("idle", "").unwrap(), 0.0);
            bare.p.frame();
            bare.p.pointer(Pointer::Down(at));
            for i in 1..=30 {
                bare.p.pointer(Pointer::Move(at - Vec2::new(5.0 * i as f32, 5.0 * i as f32)));
                bare.step(1.0 / 60.0);
            }
            bare.go(0.5);
            // (On the sheet that holds clicks: what it says about that is on the other one.)
            let [now, alone] = [&mut l, &mut bare].map(|l| {
                let u = l.p.unit();
                l.p.frame().body.px.iter().filter(|p| p[3] > 8).count() as f32 / (u * u)
            });
            assert!((now - alone).abs() < 0.4, "{} after {after} s: {now} square units, and a duck by itself {alone}", d.name);
        }
    }
}

/// What is left on it afterwards: there when they are done, and still there after a new start; not in bed, not in a game, and no
/// longer than it should.
#[test]
fn something_of_it_is_left_for_a_while() {
    for (k, d) in DEEDS.iter().enumerate() {
        let Some((secs, _)) = d.mark else { continue };
        let mut l = afternoon();
        l.p.command(id::DO + k as u32);
        l.go(1.0);
        until(&mut l, LONGEST, |l| l.p.together().is_none());
        until(&mut l, 2.0, |l| l.p.wears() == Some(k));
        let bare = |l: &mut Life| until(l, 2.0, |l| l.p.wears().is_none());
        // (Quiet company is for people who work, maybe with others looking at their screen.)
        for else_ in [id::ROPE, id::QUIET] {
            l.p.command(else_);
            if d.name == "belly" {
                // (That is painted on its skin, and in nobody's way.)
                l.go(2.0);
                assert_eq!(l.p.wears(), Some(k), "{}: {:?}", d.name, l.p.doing());
            } else {
                bare(&mut l);
            }
            l.p.command(id::ENOUGH);
            l.p.play(by_name("idle", "").unwrap(), 0.0);
            until(&mut l, 1.0, |l| l.p.wears() == Some(k));
        }
        l.restart(60.0);
        until(&mut l, 20.0, |l| l.p.wears() == Some(k));
        l.p.command(id::BED);
        until(&mut l, 20.0, |l| l.p.wears().is_none());
        l.go(30.0);
        assert!(l.p.wears().is_none(), "{}: in bed", d.name);
        let mut l = afternoon();
        *l.p.memory.left(k) = Some((k, l.now.unix + 20.0));
        until(&mut l, 1.0, |l| l.p.wears() == Some(k));
        until(&mut l, 21.5, |l| l.p.wears().is_none());
        assert!((300.0..=8.0 * HOUR).contains(&secs), "{}: for {secs} s", d.name);
        // A clock that was wrong when that was written down does not leave it there for good.
        *l.p.memory.left(k) = Some((k, l.now.unix + 9e6));
        l.restart(5.0);
        l.go(10.0);
        assert!(l.p.wears().is_none(), "{}: for ever", d.name);
    }
}

/// Two times it does at once what they choose, whatever that is, and the third time it lets them wait for it. From then on it is one in
/// three, and that is counted together; after the first ten hardly ever they have to wait twice within twenty minutes.
#[test]
fn it_talks_back_once_in_three_times() {
    let mut l = afternoon();
    let (all, mut words, mut waited, mut last) = (wishes(), 0, 0, false);
    let n = 180;
    for i in 0..n {
        let what = all[i * 5 % all.len()];
        l.p.mood.set(60.0);
        l.forget();
        l.p.command(what);
        let took = until(&mut l, 3.5, |l| does(l, what));
        // (What it says has to be read off its cheeks and its bubble: it begins at once.)
        let (waits, says) = (l.did(BALK), mouths(&l));
        assert!(!(waits || says) || !last, "twice in a row: {i}");
        assert!(waits && took <= 3.2 || !waits && took < 0.2, "{i}: {took} s");
        match i {
            0 | 1 => assert!(!waits && !says, "{i}: {:?} {:?}", l.did, l.said),
            2 => assert!(waits, "{:?}", l.did),
            _ => {}
        }
        (words, waited, last) = (words + (says && !waits) as usize, waited + waits as usize, waits || says);
        // Something else, and then again.
        l.p.command(id::EAT);
        l.step(1.0 / 60.0);
        l.p.command(id::SHOW);
        l.go(1.0);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        l.go(0.5);
    }
    assert!((n / 4..=5 * n / 12).contains(&(words + waited)), "{words} and {waited} of {n}");
    assert!(waited as f64 <= 4.0 + n as f64 * 6.0 / 1200.0, "{waited} times within minutes");
    // Sad, it is glad that somebody is there.
    for i in 0..30 {
        let what = all[i % all.len()];
        knows(&mut l.p);
        l.p.mood.set(12.0);
        l.forget();
        l.p.command(what);
        until(&mut l, 0.5, |l| does(l, what));
        assert!(!l.did(BALK) && !mouths(&l), "{:?}", l.said);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        l.go(0.5);
    }
}

/// They do not want to wait: a click on it, or the same choice once more, or another one, and it goes within a moment; and for ten
/// minutes it does everything at once.
#[test]
fn whoever_does_not_wait_does_not_have_to() {
    for what in wishes() {
        for (how, after) in [0.2, 1.0, 2.2].into_iter().flat_map(|t| (0..3).map(move |how| (how, t))) {
            let mut l = afternoon();
            waits(&mut l, what);
            l.go(after);
            assert_eq!(l.p.doing(), BALK);
            let mut then = what;
            match how {
                0 => {
                    let at = belly(&mut l);
                    l.p.pointer(Pointer::Down(at));
                    l.step(1.0 / 60.0);
                    l.p.pointer(Pointer::Up(at));
                }
                1 => l.p.command(what),
                _ => {
                    then = if what == id::ROPE { id::CATCH } else { id::ROPE };
                    l.p.command(then);
                }
            }
            let took = until(&mut l, 1.0, |l| does(l, then));
            assert!(took <= 0.2, "{what} after {after} s, {how}: {took} s");
            for i in 0..12 {
                l.p.play(by_name("idle", "").unwrap(), 0.0);
                l.go(40.0);
                l.p.mood.set(60.0);
                l.forget();
                l.p.command(what);
                until(&mut l, 0.2, |l| does(l, what));
                assert!(!mouths(&l), "choice {i} after that: {:?}", l.said);
            }
        }
    }
}

/// Every way to let them wait, before everything: it has heard them, that can be seen; it is over within three seconds, and it goes on
/// with what they have chosen without a jerk. (Only the first time in its life that it has the tub on its head it is a little longer: that is
/// the time they have to knock at it.)
#[test]
fn every_way_to_let_them_wait_is_soon_over() {
    let mut tried = 0;
    for (id, first) in wishes().into_iter().flat_map(|id| [(id, false), (id, true)]) {
        let name = named(id);
        for way in ways(name).filter(|w| !first || *w == "bath.lid") {
            let what = format!("{way} before {name}");
            let mut l = afternoon();
            l.p.memory.knows = if first { 0 } else { Memory::KNOCKED };
            let was = *l.p.pose();
            l.p.play(by_name("balk", &format!("{way},{name}")).expect(&what), 0.3);
            l.forget();
            until(&mut l, 0.9, |l| other(l.p.pose(), &was) || !l.said.is_empty());
            let took = until(&mut l, if first { 4.4 } else { 3.1 }, |l| does(l, id));
            // (With its own things in its wings it may leave out the words: that it judges the book by its cover is seen.)
            assert!(took > 0.5 && l.said.len() <= 2 && (way.contains('.') || !l.said.is_empty()), "{what}: {took} s, {:?}", l.said);
            l.go(1.0);
            assert!(does(&l, id), "{what}: {}", l.p.doing());
            tried += 1;
        }
    }
    assert!(tried >= 6, "only {tried} of them were tried");
}

/// What it says from now on, for so many seconds; and how long all of it stood there, from its last letter until it began to leave, or until
/// something else took its place.
fn hears(l: &mut Life, secs: f64) -> Vec<(String, f64)> {
    let (mut all, mut was, mut since) = (vec![], None::<String>, l.now.unix);
    for _ in 0..(secs * 60.0) as usize {
        l.step(1.0 / 60.0);
        let now = l.p.words().map(str::to_string);
        if now == was {
            continue;
        }
        if let Some(w) = was {
            // (It takes 0.22 s to leave.)
            let stood = l.now.unix - since - written(&w) - if now.is_none() { 0.22 } else { 0.0 };
            all.push((w, stood));
        }
        (was, since) = (now, l.now.unix);
    }
    all
}

/// The funniest thing that it says is the last before it gives in, or while it does it already. Whatever they have chosen, whichever way it
/// lets them wait, and however well they know that by now: nobody takes its words away before people have had a second for them, neither
/// it with its next ones nor the thing itself with its first ones; nor are those cut short for that.
#[test]
fn what_it_has_grumbled_is_read_before_the_deed_has_a_word() {
    let mut short = std::collections::BTreeMap::<String, (f64, usize)>::new();
    let (mut grumbles, mut said) = (0, 0);
    let mut looks = |what: &str, all: Vec<(String, f64)>| {
        for (words, stood) in all {
            said += 1;
            if stood < 0.95 {
                let e = short.entry(format!("{what}: {words}")).or_insert((9.0, 0));
                *e = (e.0.min(stood), e.1 + 1);
            }
        }
    };
    for id in wishes() {
        let name = named(id);
        for way in ways(name) {
            for seed in 0..3 {
                let mut l = afternoon();
                l.p.rng = Rng::new(seed);
                l.p.memory.knows |= Memory::KNOCKED;
                l.p.play(by_name("balk", &format!("{way},{name}")).unwrap(), 0.3);
                looks(&format!("{way} before {name}"), hears(&mut l, 14.0));
                grumbles += 1;
            }
        }
        // As people meet it: it may only say so. And whoever has often waited for it waits no longer than he has to.
        for waits in [1, 99] {
            for seed in 0..8 {
                let mut l = afternoon();
                l.p.rng = Rng::new(1000 + seed);
                l.p.memory.knows |= Memory::KNOCKED;
                knows(&mut l.p);
                l.p.memory.sulks.waits = waits;
                l.p.command(id);
                looks(&format!("{name}, waited {waits} times"), hears(&mut l, 14.0));
                grumbles += usize::from(mouths(&l) || l.did(BALK));
            }
        }
    }
    assert!(short.is_empty(), "{short:#?}");
    assert!(grumbles > 100 && said > 2 * grumbles, "{grumbles} times, {said} lines");
}

/// Carried off in the middle of that: it does it where they put it down.
#[test]
fn it_does_not_forget_it_in_the_air() {
    for what in wishes() {
        let mut l = afternoon();
        waits(&mut l, what);
        l.go(0.5);
        let at = belly(&mut l);
        l.p.pointer(Pointer::Down(at));
        for i in 1..=30 {
            l.p.pointer(Pointer::Move(at - Vec2::new(5.0 * i as f32, 5.0 * i as f32)));
            l.step(1.0 / 60.0);
        }
        assert_eq!(l.p.doing(), "carry");
        l.p.pointer(Pointer::Up(at - Vec2::splat(150.0)));
        until(&mut l, 6.0, |l| does(l, what));
    }
}

/// To go, to come, to sleep, to be left in peace, to write a sign: all of that it does without a word, however often they ask.
#[test]
fn what_people_need_it_does_at_once() {
    let mut l = afternoon();
    for what in [id::HIDE, id::SHOW, id::CALL, id::QUIT, id::BED, id::UP, id::QUIET, id::ENOUGH, id::SIGN, id::SIT] {
        for _ in 0..12 {
            knows(&mut l.p);
            l.p.mood.set(60.0);
            l.forget();
            l.p.command(what);
            l.go(1.0);
            assert!(!l.did(BALK) && !mouths(&l), "{what}: {:?} {:?}", l.did, l.said);
            l.p.hidden = false;
        }
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        l.go(2.0);
    }
}

/// Whatever comes in between, at any moment: that begins at once, and the things are put away.
#[test]
fn anything_may_cut_in() {
    let (all, mut tried) = (wishes(), 0);
    for (k, &it) in all.iter().enumerate() {
        let name = named(it);
        // (The same once more is nothing else.)
        let mut others = vec![id::EAT, id::ROPE, id::CATCH, id::BED, id::SIGN, id::QUIET, id::HOURS, id::DAYS, id::EVENING, id::HIDE, id::QUIT, all[(k + 1) % all.len()]];
        others.retain(|o| *o != it);
        for what in others {
            // Below zero: so long before it is through with letting them wait for it.
            for after in [-2.3, -1.5, -0.4, 0.3, 2.0, 5.0, 11.0, 19.0, 31.0] {
                let mut l = afternoon();
                if after < 0.0 {
                    waits(&mut l, it);
                    l.go(2.6 + after);
                } else {
                    l.p.command(it);
                    l.go(after);
                }
                if !does(&l, it) && l.p.doing() != BALK {
                    continue;
                }
                tried += 1;
                l.forget();
                l.p.menu();
                l.go(0.5);
                l.p.menu_closed();
                l.p.command(what);
                let what = format!("{name} after {after} s, then {what}");
                match what.as_str() {
                    _ if l.p.hidden => unreachable!(),
                    w if w.ends_with(&format!(" {}", id::HIDE)) || w.ends_with(&format!(" {}", id::QUIT)) => {
                        let took = until(&mut l, 2.0, |l| l.asked.iter().any(|a| matches!(a, Ask::Hide | Ask::Quit)));
                        assert!(took < 1.0, "{what}: that took {took} s");
                    }
                    _ => {
                        // (For its bed it may come to its end.)
                        let most = if what.ends_with(&format!(" {}", id::BED)) || what.ends_with(&format!(" {}", id::EVENING)) { 6.0 } else { 1.0 };
                        until(&mut l, most, |l| !does(l, it) && l.p.doing() != BALK);
                    }
                }
                l.go(1.0);
                assert!(l.p.pose().at.is_finite(), "{what}");
            }
        }
    }
    assert!(tried >= 100, "only {tried} times there was something to cut into");
}

/// What it is just saying belongs to what it is doing. Asked for something else, it does not leave the old words hanging over that.
#[test]
fn its_words_go_with_what_it_did() {
    let (all, mut tried) = (wishes(), 0);
    for (k, &it) in all.iter().enumerate() {
        for what in [id::EAT, id::ROPE, id::CATCH, all[(k + 1) % all.len()]] {
            let mut l = afternoon();
            l.p.command(it);
            for _ in 0..1200 {
                if does(&l, it) && l.p.words().is_some() {
                    break;
                }
                l.step(1.0 / 60.0);
            }
            l.go(0.4);
            let Some(old) = l.p.words().map(str::to_string) else { continue };
            tried += 1;
            l.p.command(what);
            l.go(0.6);
            assert_ne!(l.p.words(), Some(old.as_str()), "{}, then {what}", named(it));
        }
    }
    assert!(tried >= 3 * all.len(), "only {tried} times it was saying something");
}

#[test]
fn its_cross_ends_it() {
    for (k, d) in DEEDS.iter().enumerate() {
        for touch in [false, true] {
            for after in [2.0, 7.0, 15.0] {
                let mut l = afternoon();
                l.p.means = if touch { Means::Touch } else { Means::Desk };
                l.p.command(id::DO + k as u32);
                l.go(after);
                if l.p.together().is_none() {
                    continue;
                }
                let what = format!("{} after {after} s, {}", d.name, if touch { "a finger" } else { "a mouse" });
                let at = l.p.cross().unwrap_or_else(|| panic!("{what}: no cross"));
                if !touch {
                    l.p.pointer(Pointer::Move(at));
                    l.go(0.5);
                }
                l.p.frame();
                assert!(l.p.solid(at), "{what}: nothing to press at {at}");
                // Twenty pixels beside it, away from the duck, a finger still means it.
                let off = if touch { (at - l.p.spot + Vec2::Y * l.p.unit()).normalize() * 20.0 } else { Vec2::ZERO };
                l.p.pointer(Pointer::Down(at + off));
                l.p.pointer(Pointer::Up(at + off));
                until(&mut l, 2.5, |l| l.p.together().is_none());
            }
        }
    }
}

/// Whoever has the pointer somewhere on it sees the way out: also where that is on its other side, as on the edge of a screen, and while
/// it is larger than usual.
#[test]
fn its_cross_shows_wherever_on_it_the_pointer_is() {
    const WIDE: f32 = 1280.0;
    let mut bad = Vec::new();
    for (k, d) in DEEDS.iter().enumerate() {
        for (place, x) in [("in the middle", 640.0), ("on the left edge", 130.0), ("on the right edge", WIDE - 130.0)] {
            for at in [Vec2::new(-0.7, 1.9), Vec2::new(0.7, 1.9), Vec2::new(-0.5, 0.6), Vec2::new(0.5, 0.6)] {
                let mut l = afternoon();
                (l.p.areas, l.p.spot) = (vec![Area { x: 0.0, y: 0.0, w: WIDE, h: 740.0, scale: 1.0 }], Vec2::new(x, 740.0));
                l.p.come_home();
                l.p.home = l.p.spot;
                l.p.play(by_name("do", d.name).unwrap(), 0.3);
                l.go(5.0);
                let hand = l.p.spot + Vec2::new(at.x, -at.y) * l.p.unit();
                l.p.pointer(Pointer::Move(hand));
                l.go(0.6);
                let Some(cross) = l.p.cross().filter(|_| l.p.together() == Some(k)) else { continue };
                let f = l.p.frame();
                let near = |i: usize| (Vec2::new((f.x + (i % f.body.w) as i32) as f32, (f.y + (i / f.body.w) as i32) as f32) - cross).length() < 11.0;
                let dots = f.body.px.iter().enumerate().filter(|(i, p)| near(*i) && p[3] > 200).count();
                if dots < 300 {
                    bad.push(format!("{} {place}, the pointer at {at}: {dots} of about 380", d.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// It goes like all the rest when it has been pressed, or when they want something else: smaller and smaller, and not from one picture
/// to the next.
#[test]
fn its_cross_does_not_vanish() {
    let mut bad = Vec::new();
    for (k, d) in DEEDS.iter().enumerate() {
        for menu in [false, true] {
            let mut l = afternoon();
            l.p.play(by_name("do", d.name).unwrap(), 0.3);
            l.go(3.0);
            let cross = l.p.cross().unwrap_or_else(|| panic!("{}: no cross", d.name));
            l.p.pointer(Pointer::Move(cross));
            l.go(0.5);
            // How much of it is there: beside what it does nothing else is so far out.
            let there = |l: &mut Life| {
                let f = l.p.frame();
                let near = |i: usize| (Vec2::new((f.x + (i % f.body.w) as i32) as f32, (f.y + (i / f.body.w) as i32) as f32) - cross).length() < 14.0;
                f.body.px.iter().enumerate().filter(|(i, _)| near(*i)).map(|(_, p)| p[3] as f32 / 255.0).sum::<f32>()
            };
            let whole = there(&mut l);
            if menu {
                l.p.command(id::ROPE);
            } else {
                l.p.pointer(Pointer::Down(cross));
                l.p.pointer(Pointer::Up(cross));
            }
            let mut all = vec![whole];
            for _ in 0..24 {
                l.step(1.0 / 60.0);
                all.push(there(&mut l));
            }
            let jump = all.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max);
            println!("{} {menu} {k}: {whole:.0}, at most {jump:.0} at once: {all:.0?}", d.name);
            if whole < 200.0 || jump > 0.4 * whole {
                bad.push(format!("{}, {}: {jump:.0} of {whole:.0} at once: {all:.0?}", d.name, if menu { "something else" } else { "pressed" }));
            }
        }
    }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// It lives as high up on the screen as it can stand, or is large on a small one: all of the cross is on the screen, whatever stands
/// over its head meanwhile, and a press on it ends it.
#[test]
fn its_cross_is_on_the_screen_however_high_it_stands() {
    let mut bad = Vec::new();
    for (k, d) in DEEDS.iter().enumerate() {
        for (w, h, scale, size) in [(1600.0, 860.0, 1.0, 0), (1600.0, 860.0, 1.0, 1), (1600.0, 860.0, 1.5, 2), (844.0, 390.0, 1.3, 1)] {
            for after in [2.0, 5.0, 9.0, 14.0] {
                let mut l = afternoon();
                l.p.settings.size = size;
                l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
                (l.p.spot, l.p.home) = (Vec2::new(0.5 * w, 0.0), Vec2::new(0.5 * w, 0.0));
                l.p.come_home();
                l.p.play(by_name("do", d.name).unwrap(), 0.3);
                l.go(after);
                let Some(at) = l.p.cross().filter(|_| l.p.together() == Some(k)) else { continue };
                if at.y < 0.17 * l.p.unit() {
                    bad.push(format!("{} after {after} s, size {size} on {w} x {h}: {:.0} pixels from the upper edge", d.name, at.y));
                    continue;
                }
                l.p.pointer(Pointer::Move(at));
                l.go(0.5);
                l.p.frame();
                l.p.pointer(Pointer::Down(at));
                l.p.pointer(Pointer::Up(at));
                until(&mut l, 2.5, |l| l.p.together().is_none());
            }
        }
    }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// It lives right above the taskbar, as most of them do, and whatever they do together, nothing of it lies on that (`Deed::low`): people
/// press its buttons all day long. Nor does it go up further for that than it has to. Beside people who work it lies there for an hour.
#[test]
fn nothing_of_it_lies_on_the_taskbar() {
    const SCREEN: Area = Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 };
    let ways: Vec<(usize, String)> = DEEDS
        .iter()
        .enumerate()
        .flat_map(|(k, d)| {
            let more = if d.name == "hide" { &["icon"][..] } else { &[] };
            let mut all: Vec<_> = d.ends.iter().chain(d.rare).chain(more).map(|e| (k, format!("{},{e}", d.name))).collect();
            all.extend(d.along.map(|_| (k, format!("{}/along", d.name))));
            all
        })
        .collect();
    let (next, out) = (std::sync::atomic::AtomicUsize::new(0), std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(16) {
            s.spawn(|| {
                while let Some((k, what)) = ways.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let mut l = afternoon();
                    (l.p.areas, l.p.spot) = (vec![SCREEN], Vec2::new(1190.0, 1040.0));
                    l.p.come_home();
                    l.p.home = l.p.spot;
                    let (stands, along) = (l.p.spot.y, what.ends_with("along"));
                    if along {
                        l.p.world.quiet = 60.0;
                    }
                    l.p.play(by_name("do", what).unwrap(), 0.3);
                    // (Something that jumps out of nowhere may be there for a moment before it has got up.)
                    let (mut over, mut low, mut n) = (0, 0.0f32, 0);
                    while n < if along { 300 } else { 1200 } && (n < 20 || l.p.doing() != "idle" && l.p.doing() != "walk") {
                        l.step(0.05);
                        n += 1;
                        if n % 2 == 0 {
                            let (u, spot) = (l.p.unit(), l.p.spot.y);
                            let f = l.p.frame();
                            let rows = f.body.px.chunks_exact(f.body.w);
                            let last = rows.enumerate().rev().find(|(_, r)| r.iter().filter(|p| p[3] > 100).count() > 3).map_or(0, |(y, _)| f.y + y as i32 + 1);
                            over += u32::from(last as f32 > SCREEN.h + 0.04 * u);
                            low = low.max((last as f32 - spot) / u);
                        }
                    }
                    out.lock().unwrap().push((*k, what.clone(), over, low, (stands - l.p.spot.y) / l.p.unit()));
                }
            });
        }
    });
    let out = out.into_inner().unwrap();
    let mut bad: Vec<String> = out.iter().filter(|o| o.2 > 3).map(|o| format!("{} lies on the taskbar in {} pictures: it reaches {:.2} below its feet", o.1, o.2, o.3)).collect();
    for (k, d) in DEEDS.iter().enumerate() {
        let low = out.iter().filter(|o| o.0 == k).map(|o| o.3).fold(0.0, f32::max);
        if !(d.low - 0.12..d.low + 0.05).contains(&low) {
            bad.push(format!("{} reaches {low:.2} below its feet, and says {:.2}", d.name, d.low));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Lifted out of the middle of it, it leaves behind all that it had there: that stays where it was, and does not hang from its feet on
/// the way up.
#[test]
fn what_it_had_stays_on_the_ground() {
    for name in ["gym", "read", "work", "bath"] {
        let mut l = afternoon();
        l.p.play(by_name("do", name).unwrap(), 0.3);
        l.go(6.0);
        // The lowest line of the desktop on which there is anything of it, and its feet.
        let low = |l: &mut Life| {
            let feet = l.p.feet().map(|f| f.y).into_iter().fold(0.0, f32::max);
            let f = l.p.frame();
            let rows = f.body.px.chunks_exact(f.body.w);
            let last = rows.enumerate().rev().find(|(_, r)| r.iter().filter(|p| p[3] > 100).count() > 3).map_or(0, |(y, _)| f.y + y as i32 + 1);
            (last as f32, feet)
        };
        let (u, ground) = (l.p.unit(), low(&mut l).0);
        let mut at = pinches(&mut l).unwrap();
        let mut seen = 0;
        for i in 0..40 {
            at += Vec2::new(0.02, -0.12) * u;
            l.p.pointer(Pointer::Move(at));
            l.step(1.0 / 60.0);
            let (last, feet) = low(&mut l);
            // (Further away than two units it would go along, see `Pet::left`.)
            if l.p.doing() == "carry" && (0.6..1.8).contains(&((ground - feet) / u)) && last > feet + 0.3 * u {
                seen += 1;
                assert!((last - ground).abs() < 0.35 * u, "{name}: {i} pictures after the press its feet are {:.2} above the ground, and what it had {:.2}", (ground - feet) / u, (ground - last) / u);
            }
        }
        l.p.pointer(Pointer::Up(at));
        assert!(seen > 2, "{name}: what it had was seen in {seen} pictures only when it was up in the air");
        l.go(1.0);
        let (last, feet) = low(&mut l);
        assert!(last < feet + 0.3 * u, "{name}: a second later something is still there");
    }
}

/// Hidden while a hand is on it (somebody chooses that with another finger, or with the keys), and called back a moment later: there is a tiny
/// duck, and it grows. Nothing of what they were doing hangs in the air before that, and no word of it.
#[test]
fn called_out_of_hiding_it_brings_nothing_along() {
    let comes = |what: Option<u32>, secs: f64, hidden: usize| {
        let mut l = afternoon();
        if let Some(what) = what {
            l.p.play(by_name("do", named(what)).or_else(|| by_name(named(what), "")).unwrap(), 0.3);
        }
        (0..(secs * 60.0) as usize).for_each(|_| l.step(1.0 / 60.0));
        let at = belly(&mut l);
        l.p.pointer(Pointer::Down(at));
        l.step(1.0 / 60.0);
        l.p.command(id::HIDE);
        until(&mut l, 0.1, |l| l.asked.contains(&Ask::Hide));
        l.p.hidden = true;
        // (Where nobody sees it, both shells take a long step now and then.)
        (0..hidden).for_each(|_| l.step(0.25));
        l.p.command(id::SHOW);
        until(&mut l, 0.1, |l| l.asked.contains(&Ask::Show));
        l.p.hidden = false;
        (0..12).map(|_| {
            let seen = (covers(&mut l), l.p.words().map(str::to_string));
            l.step(1.0 / 60.0);
            seen
        }).collect::<Vec<_>>()
    };
    for hidden in [1, 6] {
        let plain = comes(None, 1.0, hidden);
        for what in wishes() {
            for secs in [2.5, 6.0, 11.0] {
                let all = comes(Some(what), secs, hidden);
                let more = all.iter().zip(&plain).map(|(a, b)| a.0 - b.0).fold(0.0, f32::max);
                assert!(more < 0.08 && all.iter().all(|a| a.1.is_none()), "{} after {secs} s, hidden for {hidden} steps: {more} too much, {all:?}, and without it {plain:?}", named(what));
            }
        }
    }
}

/// Whoever pokes it on and on sees how it ends, too: it does not stand still for every poke for ever.
#[test]
fn it_comes_to_its_end_however_often_it_is_poked() {
    for (k, d) in DEEDS.iter().enumerate() {
        for every in [0.6, 1.1] {
            let mut l = afternoon();
            l.p.play(by_name("do", d.name).unwrap(), 0.3);
            let (start, mut next) = (l.now.unix, l.now.unix + 1.0);
            while l.p.together() == Some(k) {
                let t = l.now.unix - start;
                assert!(t < LONGEST + 20.0, "{}: poked every {every} s, it is still at it after {t:.0} s", d.name);
                if l.now.unix >= next {
                    next += every;
                    l.p.frame();
                    // (On its brow: there is nothing else to press.)
                    let at = l.p.spot - Vec2::Y * 1.45 * l.p.unit();
                    l.p.pointer(Pointer::Down(at));
                    l.step(1.0 / 30.0);
                    l.p.pointer(Pointer::Up(at));
                }
                l.step(1.0 / 30.0);
            }
        }
    }
}

/// People scroll the page while it is at it: it gets smaller, and has its place in the margin now, close to the edge of the window. A
/// moment later all of what they do is on the screen again, wherever it was cut off meanwhile, and its cross as well.
#[test]
fn it_moves_in_when_the_page_is_scrolled() {
    const WIDE: f32 = 1280.0;
    let mut bad = Vec::new();
    for (k, d) in DEEDS.iter().enumerate() {
        for after in [2.0, 4.5, 8.0, 13.0] {
            let mut l = afternoon();
            (l.p.areas, l.p.means) = (vec![Area { x: 0.0, y: 0.0, w: WIDE, h: 640.0, scale: 1.30 }], Means::Page);
            (l.p.spot, l.p.home) = (Vec2::new(947.0, 600.0), Vec2::new(947.0, 600.0));
            l.p.come_home();
            l.go(1.0);
            l.p.play(by_name("do", d.name).unwrap(), 0.3);
            until(&mut l, 9.0, |l| l.p.together() == Some(k));
            l.go(after);
            if l.p.together() != Some(k) {
                continue;
            }
            for _ in 0..15 {
                l.p.areas[0].scale -= 0.40 / 15.0;
                l.p.come_home();
                l.p.home.x += 233.0 / 15.0;
                l.p.spot.x += 233.0 / 15.0;
                l.step(1.0 / 60.0);
            }
            l.go(1.5);
            let f = l.p.frame();
            let cut = |s: &Canvas| s.px.iter().enumerate().filter(|(i, p)| p[3] > 200 && f.x + (i % s.w) as i32 >= WIDE as i32).count();
            let out = cut(&f.body) + cut(&f.air);
            let far = (WIDE - l.p.spot.x) / l.p.unit();
            let cross = l.p.cross().filter(|_| l.p.together() == Some(k)).map_or(0.0, |c| c.x + 13.0);
            if out >= 12 || cross > WIDE {
                bad.push(format!("{} after {after} s: {out} pixels are cut off, its cross ends at {cross:.0}, and it stands {far:.2} from the edge", d.name));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Pulled about, clicked, scrubbed and teased all the while, on a desktop and on a telephone: no harm done, it comes to its end,
/// every picture tells the truth about what has changed, and there is no card behind it: most of what it takes up is nothing.
#[test]
fn it_puts_up_with_every_hand() {
    for (k, d) in DEEDS.iter().enumerate() {
        for (seed, (w, h, scale)) in [(1920.0, 1040.0, 1.0), (390.0, 740.0, 1.2), (360.0, 640.0, 1.0)].into_iter().enumerate() {
            let mut l = afternoon();
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
            l.p.means = if w < 500.0 { Means::Touch } else { Means::Desk };
            l.p.spot = Vec2::new(0.6 * w, 0.86 * h);
            l.p.come_home();
            l.p.home = l.p.spot;
            let mut rng = Rng::new(40 + seed as u64);
            l.p.command(id::DO + k as u32);
            l.step(1.0 / 60.0);
            let (mut seen, mut down, mut at, mut n, mut most) = (honest::Seen::default(), false, l.p.spot, 0, 0.0f32);
            let start = l.now.unix;
            while l.p.together() == Some(k) {
                assert!(l.now.unix - start < 2.0 * LONGEST, "{}: it does not end", d.name);
                if rng.chance(0.12) {
                    down = !down;
                    let u = l.p.unit();
                    at = if rng.chance(0.3) { at } else { l.p.spot + Vec2::new(rng.range(-1.6, 1.6), rng.range(-2.2, 0.1)) * u };
                    l.p.pointer(if down { Pointer::Down(at) } else { Pointer::Up(at) });
                } else if rng.chance(0.6) {
                    at += Vec2::new(rng.range(-30.0, 30.0), rng.range(-30.0, 30.0));
                    l.p.pointer(Pointer::Move(at));
                }
                l.step(1.0 / 30.0);
                n += 1;
                if n % 7 == 0 {
                    seen.next(&l.p.frame(), &format!("{} on {w} x {h}, {:.1} s", d.name, l.now.unix - start));
                    most = most.max(covers(&mut l));
                }
            }
            l.p.pointer(Pointer::Lost);
            // The duck by itself covers 2.7 square units, and its bed with all around it 9.
            assert!(most < 9.0, "{}: {most} square units of the desktop are covered", d.name);
        }
    }
}

#[test]
fn the_menu_tells_how_far_they_have_got() {
    fn sub<'a>(all: &'a [Item], name: &str) -> &'a [Item] {
        all.iter().find_map(|i| match i { Item::Sub { text, items } if text == name => Some(&items[..]), _ => None }).expect(name)
    }
    let mut l = afternoon();
    let menu = l.p.menu();
    let words = |m: &[Item]| m.iter().map(|i| match i { Item::Do { text, .. } => text.clone(), _ => String::new() }).collect::<Vec<_>>();
    // What it learns something by stands together, school last; the rest is with the games, below "you choose" and the two old ones.
    let all = |m: &[Item]| {
        let n = DEEDS.iter().filter(|d| d.lesson).count();
        let mut all = words(&sub(m, "学本事")[..n]);
        let play = words(sub(m, "一起玩"));
        assert_eq!((play[0].as_str(), play.len()), ("随便，你挑", 4 + DEEDS.len() - n - 1));
        all.extend_from_slice(&play[4..]);
        all.push(words(sub(m, "学本事")).into_iter().find(|t| t.starts_with("上学")).unwrap());
        all
    };
    assert!(menu.iter().filter(|i| !matches!(i, Item::Line | Item::Do { on: false, .. })).count() <= 9, "the first page of the menu stays short");
    let school = |d: &&gaga_core::acts::together::Deed| d.name == "school";
    // Before the first time it boasts; afterwards it is the truth.
    let boasts = all(&menu);
    for p in &mut l.p.memory.deeds {
        *p = Past { times: 9999, far: 99_999, last: 1.0, ..Past::default() };
    }
    l.p.memory.grow.class = 5;
    let truth = all(&l.p.menu());
    assert!(boasts.len() == DEEDS.len() && truth.len() == DEEDS.len());
    for (d, (a, b)) in DEEDS.iter().filter(|d| d.lesson).chain(DEEDS.iter().filter(|d| !d.lesson && !school(d))).chain(DEEDS.iter().filter(school)).zip(boasts.iter().zip(&truth)) {
        for t in [a, b] {
            assert!(t.starts_with(d.menu) && t.chars().count() <= 14, "{t}");
        }
        assert!(a != b && b.len() > d.menu.len(), "{a}, {b}");
    }
}

/// "You choose": it takes a game or something else that is for fun, never a lesson, and not the same again.
#[test]
fn it_chooses_for_itself() {
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..24 {
        let mut l = afternoon();
        l.p.rng = gaga_core::util::Rng::new(seed);
        l.p.settings.sass = 0;
        for (i, p) in l.p.memory.deeds.iter_mut().enumerate() {
            p.last = if DEEDS[i].name == "tug" { 2.0 } else { 1.0 };
        }
        l.p.command(id::ANY);
        l.go(4.0);
        let did = l.p.doing();
        assert!(did == "rope" || did == "catch" || DEEDS.iter().any(|d| d.name == did && !d.lesson && did != "tug" && did != "school"), "{did}");
        seen.insert(did);
    }
    assert!(seen.len() > 4, "{seen:?}");
}
