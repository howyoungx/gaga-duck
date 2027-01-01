//! The little contrary scenes of its days: each of them comes when it should and stays away when it should not; there are few of them,
//! nothing is heard of them unless somebody has touched it, and people never wait for one.
mod common;
use common::{at, clock, there, Life, HOUR};
use gaga_core::acts;
use gaga_core::face::Style;
use gaga_core::glam::Vec2;
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::mood::{Care, Mood};
use gaga_core::pet::{Area, Ask, Means, Pet, Pointer, World};
use gaga_core::pose::Pose;
use gaga_core::props::food::NAMES;
use gaga_core::synth::Sound;
use std::f32::consts::TAU;

const DT: f64 = 1.0 / 60.0;
/// The three that are acts of their own and end by themselves, the two that last until somebody comes, and how those end that somebody has
/// pressed: with their names in the studio.
const SCENES: [&str; 11] = [
    "stuck,pops", "stuck,falls", "stuck,late", "backs", "so", "melts,flat", "waits,sits", "waits,sits,left", "backs,caught", "melts,caught", "waits,caught",
];

/// Three in the afternoon. They have said hello, and it feels like that.
fn afternoon(level: f32) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    rest(&mut l, level);
    l
}
/// It stands there again, as if nothing had been.
fn rest(l: &mut Life, level: f32) {
    l.p.pointer(Pointer::Lost);
    l.p.world = there(1.0);
    l.p.mood.set(level);
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(3.0);
    l.forget();
}
/// The program has been started again, at the same time of the day: it does not know any more what it has shown them. (What takes turns
/// goes on from where it was.)
fn fresh(l: &mut Life, day: i64) {
    l.again(at(day, 15, 0), None);
    rest(l, 60.0);
}
/// From its feet, in duck units, y up.
fn spot(l: &Life, x: f32, y: f32) -> Vec2 {
    l.p.spot + Vec2::new(x, -y) * l.p.unit()
}
fn until(l: &mut Life, most: f64, mut is: impl FnMut(&mut Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "waited {most} s in vain, and it does {:?}: {:?}", l.p.doing(), l.did);
        l.step(DT);
    }
    l.now.unix - start
}
/// A hand rubs its head for so many seconds, and opens. (If its head is there.)
fn rub(l: &mut Life, secs: f64) {
    let from = spot(l, 0.22, 1.62);
    l.p.frame();
    if !l.p.pointer(Pointer::Down(from)) {
        return;
    }
    for i in 0..(secs / DT) as usize {
        let way = Vec2::X * 0.20 * l.p.unit() * (i as f32 * DT as f32 * TAU / 0.8).sin();
        l.p.pointer(Pointer::Move(from + way));
        l.step(DT);
    }
    l.p.pointer(Pointer::Up(from));
    l.step(DT);
}
/// It is pinched in the belly so often, and the hand stays there.
fn pinch(l: &mut Life, times: usize) {
    for _ in 0..times {
        let at = spot(l, 0.1, 0.75);
        l.p.frame();
        l.p.pointer(Pointer::Down(at));
        (0..18).for_each(|_| l.step(DT));
        l.p.pointer(Pointer::Up(at));
        (0..60).for_each(|_| l.step(DT));
    }
}
/// It has had one meal, so many seconds ago, and no game yet today.
fn fed(l: &mut Life, ago: f64) {
    let then = clock(l.now.unix - ago);
    l.p.mood = Mood::new(then);
    l.p.mood.care(Care::Food(false), then);
    l.step(DT);
    l.p.mood.set(60.0);
}
/// It says one of its lines for this occasion.
fn said(l: &Life, what: Say) -> bool {
    l.said.iter().any(|w| lines(what).iter().any(|a| a.0 == w.1))
}
/// All that keeps every one of them away, whatever people do.
const NEVER: [(&str, fn(&mut Life)); 5] = [
    ("they do not like it cheeky", |l| l.p.settings.sass = 0),
    ("it is sad", |l| l.p.mood.set(12.0)),
    ("quiet company", |l| {
        l.p.command(id::QUIET);
        l.go(12.0);
        assert_eq!(l.p.doing(), "brood");
    }),
    ("they work", |l| l.p.world.typing = true),
    ("something fills the screen", |l| l.p.world.hush = true),
];

/// Rubbed for more than three seconds, its head sticks to the hand once in four times: it is drawn after it, comes off, and it was nothing.
#[test]
fn a_head_that_is_rubbed_sticks_to_the_hand() {
    let mut l = afternoon(60.0);
    let (mut n, mut last) = (0, -9);
    for i in 0..24 {
        rub(&mut l, 3.6);
        if l.p.doing() == "stuck" {
            assert!(i - last >= 2, "twice in a row");
            (n, last) = (n + 1, i);
            // The hand goes away, and the head after it.
            let head = l.p.pose().head.z;
            for k in 0..20 {
                let at = spot(&l, 0.3 + 0.03 * k as f32, 1.7);
                l.p.pointer(Pointer::Move(at));
                l.step(DT);
            }
            assert!((l.p.pose().head.z - head).abs() > 0.1 && l.cues > 0);
            until(&mut l, 6.0, |l| l.p.doing() != "stuck");
            assert!(said(&l, Say::Stuck), "{:?}", l.said);
        }
        fresh(&mut l, 0);
    }
    assert_eq!(n, 6);
    // Not after a short one, not after its belly was rubbed.
    for _ in 0..8 {
        rub(&mut l, 1.5);
        assert_ne!(l.p.doing(), "stuck", "rubbed for a second");
        rest(&mut l, 60.0);
    }
}
/// Their hand goes away to the other side of its head, at once, after a moment, or slowly: the head goes there as well, not the other way,
/// and that is where it falls. If there is no room for that, it pops off. A hand that stays on its side changes nothing. And nothing of it
/// leaps.
#[test]
fn a_sticking_head_goes_where_the_hand_goes() {
    // Rubbed on this side, the hand goes to that side, after so many seconds, in so many; then the head has to be over there. And so much
    // room there is for it.
    for (way, s, to, rests, takes, then, room) in [
        ("pops", 1.0, -1.0, 0.0, 0.6, 0.45, 9.0), ("pops", -1.0, 1.0, 0.0, 0.6, 0.45, 9.0), ("falls", 1.0, -1.0, 0.0, 0.6, 0.45, 9.0),
        ("falls", -1.0, 1.0, 0.0, 0.6, 0.45, 9.0), ("late", 1.0, -1.0, 0.0, 0.6, 0.45, 9.0), ("late", -1.0, 1.0, 0.0, 0.6, 0.45, 9.0),
        ("falls", 1.0, -1.0, 0.45, 0.5, 0.90, 9.0), ("falls", -1.0, 1.0, 0.45, 0.5, 0.90, 9.0), ("late", 1.0, -1.0, 0.3, 0.5, 0.75, 9.0),
        ("falls", 1.0, -1.0, 0.0, 1.6, 0.75, 9.0), ("falls", 1.0, 1.0, 0.0, 0.6, 0.45, 9.0), ("falls", -1.0, -1.0, 0.0, 0.6, 0.45, 9.0),
        ("falls", 1.0, -1.0, 0.0, 0.6, 0.45, 1.2), ("falls", 1.0, -1.0, 0.45, 0.5, 0.90, 1.2),
    ] {
        let what = format!("{way}, from {s} to {to}, after {rests} s, in {takes}, room {room}");
        let mut l = afternoon(60.0);
        if room < 9.0 {
            l.p.spot.x = room * l.p.unit();
            l.p.home = l.p.spot;
        }
        let home = l.p.spot;
        l.p.pointer(Pointer::Move(spot(&l, 0.35 * s, 1.75)));
        l.p.play(acts::by_name("daily", &format!("stuck,{way}{}", if s < 0.0 { ",left" } else { "" })).unwrap(), 0.08);
        let (mut leans, mut falls, mut was) = (0.0f32, 0.0f32, *l.p.pose());
        for i in 1..=150 {
            let t = i as f32 * DT as f32;
            let k = ((t - rests) / takes).clamp(0.0, 1.0);
            l.p.pointer(Pointer::Move(home + Vec2::new(0.35 * s + (1.2 * to - 0.35 * s) * k, -1.75 - 0.25 * k) * l.p.unit()));
            l.step(DT);
            let p = *l.p.pose();
            let [head, body] = [p.head.z - was.head.z, p.roll + p.lean.z - was.roll - was.lean.z];
            assert!(head.abs() < 0.12 && body.abs() < 0.22, "{what}: it leaps by {body}, and its head by {head}, after {t:.2} s");
            (was, falls) = (p, falls + p.roll);
            if (t - then).abs() < 0.5 * DT as f32 {
                leans = p.head.z;
            }
        }
        // (It leans to the left of the picture: more than 0.)
        assert!(leans * -to > 0.15, "{what}: its head goes the other way: {leans}");
        let lies = way == "falls" && room > 2.0;
        assert_eq!(falls * -to > 20.0, lies, "{what}: {falls}");
        assert!(lies || falls.abs() < 6.0, "{what}: it falls: {falls}");
        until(&mut l, 5.0, |l| l.p.doing() != "stuck");
        assert!(said(&l, Say::Stuck) && l.p.spot.distance(home) < 0.1 * l.p.unit(), "{what}: {:?}", l.said);
    }
}
#[test]
fn a_head_does_not_stick_when_it_should_not() {
    for (why, set) in NEVER {
        let mut l = afternoon(60.0);
        set(&mut l);
        for _ in 0..8 {
            l.p.mood.set(if why == "it is sad" { 12.0 } else { 60.0 });
            rub(&mut l, 3.6);
            assert_ne!(l.p.doing(), "stuck", "{why}");
            l.go(4.0);
        }
    }
}

/// Pinched again and again, it walks off, and backs up to the hand. A hand that goes away is not followed. On glass it backs up to where
/// the finger was.
#[test]
fn it_backs_up_to_a_hand_that_has_stopped() {
    for (goes, glass) in [(false, false), (true, false), (false, true)] {
        let mut l = afternoon(60.0);
        let from = l.p.spot;
        l.p.means = if glass { Means::Touch } else { Means::Desk };
        pinch(&mut l, 8);
        if glass {
            l.p.pointer(Pointer::Move(Vec2::splat(-1e5)));
        }
        until(&mut l, 4.0, |l| l.p.doing() == "backs");
        let far = until(&mut l, 3.0, |l| said(l, Say::Backs));
        assert!(far > 0.5 && (l.p.spot.x - from.x).abs() > 0.6 * l.p.unit(), "it has not gone away");
        let gone = l.p.spot;
        if goes {
            l.p.pointer(Pointer::Move(from + Vec2::new(500.0, -300.0)));
            until(&mut l, 2.5, |l| l.p.doing() != "backs");
            assert!(l.p.spot.distance(gone) < 0.4 * l.p.unit(), "it goes after them");
        } else {
            let took = until(&mut l, 9.0, |l| l.p.doing() != "backs");
            assert!(took > 4.0 && l.p.spot.distance(from) < 0.7 * l.p.unit(), "{took} s, {}", l.p.spot - from);
        }
        l.go(3.0);
        assert!(l.p.pose().yaw.abs() < 0.3, "its back is still turned on them");
    }
}
/// It backs up to a hand that is so far away, on this side. In every picture: so far it has gone since the last one, and how it stands.
fn backs(x: f32, side: f32) -> Vec<(f32, Pose)> {
    let mut l = afternoon(60.0);
    let hand = spot(&l, x * side, 0.7);
    l.p.pointer(Pointer::Move(hand));
    l.p.play(acts::by_name("daily", if side < 0.0 { "backs,left" } else { "backs" }).unwrap(), 0.1);
    until(&mut l, 3.0, |l| said(l, Say::Backs));
    let (mut all, mut was) = (vec![], l.p.spot.x);
    while l.p.doing() == "backs" {
        l.step(DT);
        all.push(((l.p.spot.x - was).abs() / l.p.unit(), *l.p.pose()));
        was = l.p.spot.x;
    }
    all
}
/// Where their hand has pinched it.
const HANDS: [(f32, f32); 5] = [(0.05, 1.0), (0.4, 1.0), (0.4, -1.0), (0.9, 1.0), (1.4, -1.0)];

/// Wherever their hand is, it is a lorry that backs up: three steps at least, one after the other, it stops in between, and with each its
/// tail blinks on the other side.
#[test]
fn it_backs_up_step_by_step() {
    for (x, side) in HANDS {
        // How far each step goes, on which side its tail is then, and for how many pictures it has stood still before that.
        let mut steps: Vec<(f32, f32, usize)> = vec![];
        let mut still = 0;
        for (far, p) in backs(x, side) {
            if far < 0.0005 {
                still += 1;
                continue;
            }
            if still > 0 || steps.is_empty() {
                steps.push((0.0, 0.0, still));
            }
            let step = steps.last_mut().unwrap();
            (step.0, step.1, still) = (step.0 + far, step.1 + p.tail.x, 0);
        }
        assert!(steps.len() >= 3, "{x} on {side}: only {steps:?}");
        assert!(steps.iter().all(|s| (0.08..0.32).contains(&s.0)), "{x} on {side}: {steps:?}");
        assert!(steps[1..].iter().all(|s| s.2 >= 6), "{x} on {side}: it does not stop: {steps:?}");
        assert!(steps.windows(2).all(|s| s[0].1 * s[1].1 < -0.5), "{x} on {side}: its tail does not blink: {steps:?}");
    }
}
/// Nobody pinches it: when it has waited for long enough it turns round, and nothing of it leaps.
#[test]
fn it_does_not_leap_out_of_its_wait() {
    for (x, side) in HANDS {
        let all = backs(x, side);
        let came = all.iter().rposition(|a| a.0 > 0.0005).unwrap() + 20;
        assert!(all.len() > came + 200, "{x} on {side}: it does not wait");
        for (i, w) in all[came..].windows(2).enumerate() {
            let [lean, tail] = [(w[1].1.lean.y - w[0].1.lean.y).abs(), (w[1].1.tail.y - w[0].1.tail.y).abs()];
            assert!(lean < 0.04 && tail < 0.12, "{x} on {side}: after {i} pictures it leans by {lean}, and its tail goes by {tail}");
        }
    }
}
#[test]
fn it_does_not_back_up_when_it_should_not() {
    for (why, times) in [("only four times", 4), ("the hand has gone", 7), ("it is not to walk about", 8)] {
        let mut l = afternoon(60.0);
        l.p.settings.roam = why != "it is not to walk about";
        pinch(&mut l, times);
        if why == "the hand has gone" {
            // (Just as it lets go for the last time.)
            let on = spot(&l, 0.1, 0.75);
            l.p.frame();
            l.p.pointer(Pointer::Down(on));
            l.go(0.25);
            l.p.pointer(Pointer::Up(on));
            l.p.pointer(Pointer::Move(Vec2::new(30.0, 30.0)));
        }
        l.go(8.0);
        assert!(!l.did("backs"), "{why}");
    }
    for (why, set) in NEVER {
        let mut l = afternoon(60.0);
        set(&mut l);
        pinch(&mut l, 8);
        if why == "it is sad" {
            // (So many pinches have cheered it up.)
            l.p.mood.set(12.0);
        }
        l.go(8.0);
        assert!(!l.did("backs"), "{why}");
    }
    // Eight times, but over ten minutes.
    let mut l = afternoon(60.0);
    for _ in 0..8 {
        pinch(&mut l, 1);
        l.go(75.0);
    }
    assert!(!l.did("backs"));
}

/// It has eaten, but not too much: once in three times it plays it cool. And whatever it plays, it is fed: if nobody does anything, if they
/// press the food at once, if they pull it away.
#[test]
fn it_is_cool_about_a_meal_and_eats_it() {
    let mut l = afternoon(60.0);
    let mut cool = vec![];
    for i in 0..12 {
        fed(&mut l, 1800.0);
        l.forget();
        let meals = l.p.memory.meals;
        l.p.command(id::EAT + (i % NAMES.len()) as u32);
        until(&mut l, 1.0, |l| l.p.doing() == "feed");
        until(&mut l, 25.0, |l| l.p.doing() != "feed");
        assert_eq!(l.p.memory.meals, meals + 1, "not fed");
        cool.push(said(&l, Say::So));
        fresh(&mut l, 0);
    }
    // (There is one among the eight that it likes too much for that.)
    let n = cool.iter().filter(|c| **c).count();
    assert!((3..=4).contains(&n) && !cool.windows(2).any(|w| w[0] && w[1]), "{cool:?}");
}
#[test]
fn it_is_not_cool_about_a_meal_when_it_should_not_be() {
    let feeds = |l: &mut Life, ago: f64, why: &str| {
        for i in 0..6 {
            fed(l, ago);
            if why == "it is sad" {
                l.p.mood.set(12.0);
            }
            l.forget();
            l.p.command(id::EAT + i);
            l.go(20.0);
            assert!(l.did("feed") && !said(l, Say::So), "{why}: {:?} {:?}", l.did, l.said);
        }
    };
    feeds(&mut afternoon(60.0), 9.0 * HOUR, "it is hungry");
    for (why, set) in NEVER {
        let mut l = afternoon(60.0);
        set(&mut l);
        feeds(&mut l, 1800.0, why);
    }
}
/// The rules of every meal hold for this one, too (tests/feed.rs): it helps itself if nobody does anything, it takes what is held out to
/// it, and all of that hardly later than ever.
#[test]
fn a_cool_meal_is_a_meal() {
    for (food, name) in NAMES.iter().enumerate() {
        for pressed in [None, Some(0.3), Some(0.8), Some(1.3)] {
            let [plain, cool] = [format!("{food}"), format!("so,{food}")].map(|with| {
                let mut l = afternoon(60.0);
                let (home, meals) = (l.p.spot, l.p.memory.meals);
                l.p.play(acts::by_name(if with.starts_with("so") { "daily" } else { "feed" }, &with).unwrap(), 0.2);
                let (mut t, mut fed) = (0.0, 0.0);
                while l.p.doing() == "feed" {
                    assert!(t < 25.0, "{with}: never finished");
                    if pressed.is_some_and(|x| t < x && t + DT >= x) {
                        let on = spot(&l, 1.6, 1.6);
                        l.p.pointer(Pointer::Move(on));
                        l.step(DT);
                        l.p.frame();
                        l.p.pointer(Pointer::Down(on));
                        l.p.pointer(Pointer::Up(on));
                    }
                    l.step(DT);
                    t += DT;
                    if l.p.memory.meals == meals {
                        fed = t;
                    }
                    whole(&mut l, (t / DT) as usize, &with);
                }
                assert_eq!(l.p.memory.meals, meals + 1, "{with}");
                l.go(6.0);
                assert!(l.p.spot.distance(home) < 0.4 * l.p.unit(), "{with}: it does not go home");
                fed
            });
            assert!(cool < plain + 1.3, "{name}, pressed {pressed:?}: fed after {cool} s, and else after {plain}");
        }
    }
}
/// Told to go to bed while it plays it cool, it does not tidy up first: it is in there as soon as after any other meal.
#[test]
fn its_bed_does_not_wait_for_crumbs() {
    for asked in [0.4, 2.5, 5.0, 6.5] {
        let [plain, cool] = ["1", "so,1"].map(|with| {
            let mut l = afternoon(60.0);
            let meals = l.p.memory.meals;
            l.p.play(acts::by_name(if with.starts_with("so") { "daily" } else { "feed" }, with).unwrap(), 0.2);
            for _ in 0..(asked / DT) as usize {
                l.step(DT);
            }
            assert_eq!(l.p.doing(), "feed", "{with}");
            l.p.command(id::BED);
            let secs = until(&mut l, 20.0, |l| l.p.doing() == "sleep");
            assert_eq!(l.p.memory.meals, meals + 1, "{with}: not fed");
            assert!(with == "1" || said(&l, Say::So), "{:?}", l.said);
            secs
        });
        assert!(cool < plain + 0.1, "asked after {asked} s: in bed after {cool} s, and else after {plain}");
    }
}
/// Nothing is cut off at the edge of the canvas (every seventh picture).
fn whole(l: &mut Life, n: usize, what: &str) {
    if n % 7 > 0 {
        return;
    }
    let f = l.p.frame();
    for c in [f.body, f.air] {
        let rows = (0..c.w).flat_map(|x| [(x, 0), (x, c.h - 1)]);
        let edge = rows.chain((0..c.h).flat_map(|y| [(0, y), (c.w - 1, y)]));
        assert!(edge.into_iter().all(|(x, y)| c.px[y * c.w + x][3] == 0), "{what}: cut off");
    }
}

/// They are away for a while, and it goes flat; they come near, and it has never lain there. Twice a day, and not when they are there, or
/// away for a moment, or for so long that it waits for them.
#[test]
fn it_melts_while_they_are_away() {
    let mut l = afternoon(60.0);
    let mut says = 0;
    for day in 0..6 {
        fresh(&mut l, day);
        for time in 0..3 {
            let mut s = 0;
            while l.p.doing() != "melts" && s < 1500 {
                l.p.world.quiet = s as f32;
                l.step(1.0);
                s += 1;
            }
            if time == 2 {
                assert_eq!(s, 1500, "three times on one day");
                break;
            }
            assert!((301..1500).contains(&s), "after {s} s it does {:?}: {:?}", l.p.doing(), l.did);
            (l.cues, l.said) = (0, vec![]);
            l.go(27.0);
            assert!(l.p.pose().squash < 0.65, "as flat as {}", l.p.pose().squash);
            // Here comes the pointer.
            l.p.world.quiet = 0.0;
            let near = spot(&l, 1.0, 1.0);
            l.p.pointer(Pointer::Move(near));
            until(&mut l, 0.45, |l| l.p.pose().squash > 0.95);
            until(&mut l, 5.0, |l| l.p.doing() != "melts");
            // Nothing of all this was heard. They were away for long: this was their greeting.
            assert_eq!(l.cues, 0, "nobody has touched it");
            says += said(&l, Say::Melts) as usize;
            l.go(60.0);
            assert!(!l.did("hello"), "{:?}", l.did);
            // Another one comes in between.
            rest(&mut l, 60.0);
            pinch(&mut l, 8);
            until(&mut l, 4.0, |l| l.p.doing() == "backs");
            rest(&mut l, 60.0);
        }
    }
    assert_eq!(says, 3, "of twelve times");
}
/// It counts when somebody has seen it, and not before: it lies there flat twice, and is up again before they are back; and then it still
/// lies there for them twice on that day.
#[test]
fn a_pancake_that_nobody_has_seen_does_not_count() {
    let mut l = afternoon(60.0);
    let (mut seen, mut unseen) = (0, 0);
    for time in 0..5 {
        // (After so long it does something else.)
        let back = if time < 2 { 1795 } else { 700 };
        l.forget();
        for s in 0..back {
            l.p.world.quiet = s as f32;
            l.step(1.0);
        }
        let lies = l.p.doing() == "melts";
        unseen += (l.did("melts") && !lies) as u32;
        seen += lies as u32;
        l.p.world.quiet = 0.0;
        let near = spot(&l, 1.0, 1.0);
        l.p.pointer(Pointer::Move(near));
        l.go(12.0);
        l.p.pointer(Pointer::Lost);
        l.p.mood.set(60.0);
        // Another one comes in between.
        if lies {
            pinch(&mut l, 8);
            until(&mut l, 4.0, |l| l.p.doing() == "backs");
            rest(&mut l, 60.0);
        }
    }
    assert_eq!((unseen, seen), (2, 2));
}
/// Whoever is back may press it at once, as one does on a telephone. Then all of that comes when they let go: it has never lain there, or
/// waited, or backed up for that. It is their greeting, and it counts. Whoever holds it for longer gets the answer to that.
#[test]
fn pressed_in_the_middle_of_it_it_is_caught() {
    // Where they press it, and which of its lines comes then. (The middle of a pancake is its beak, and that quacks when it is pinched.)
    for (name, away, quiet, x, first) in [("melts,flat", 1.5, 400.0, 0.0, 0), ("melts,flat", 1.5, 400.0, 0.7, 0), ("waits,sits", 1.5, 1900.0, 0.0, 0), ("backs", 3.0, 0.5, 0.0, 1)] {
        for (long, comes) in [(0.12, true), (0.4, true), (2.5, false)] {
            let what = format!("{name}, held for {long} s at {x}");
            let mut l = afternoon(60.0);
            l.p.world.quiet = quiet;
            let hand = spot(&l, 0.9, 0.6);
            l.p.pointer(Pointer::Move(hand));
            l.p.play(acts::by_name("daily", name).unwrap(), 0.1);
            for _ in 0..(away / DT) as usize {
                l.step(DT);
            }
            l.forget();
            l.p.world.quiet = 0.0;
            l.p.frame();
            let on = spot(&l, x, 0.45);
            assert!(l.p.pointer(Pointer::Down(on)), "{what}");
            for _ in 0..(long / DT) as usize {
                l.step(DT);
            }
            assert_eq!(l.p.doing(), "held", "{what}");
            l.p.pointer(Pointer::Up(on));
            l.p.tick(DT as f32, l.now);
            assert_eq!(l.p.cues().iter().any(|c| matches!(c.sound, Sound::Ga | Sound::Burst)), name == "melts,flat" && x == 0.0, "{what}");
            l.step(DT);
            assert_eq!(l.p.doing() == "caught", comes, "{what}: {:?}", l.did);
            if !comes {
                continue;
            }
            until(&mut l, 6.0, |l| l.p.doing() != "caught");
            let say = [Say::Melts, Say::Waits, Say::Backs][["melts,flat", "waits,sits", "backs"].iter().position(|n| *n == name).unwrap()];
            assert_eq!(l.said.iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), [lines(say)[first].0], "{what}");
            l.go(40.0);
            assert!(!l.did("hello"), "{what}: {:?}", l.did);
        }
    }
    // And that was one of the two of this day.
    let mut l = afternoon(60.0);
    let mut times = 0;
    for _ in 0..4 {
        l.forget();
        for s in 0..700 {
            l.p.world.quiet = s as f32;
            l.step(1.0);
        }
        if l.p.doing() == "melts" {
            times += 1;
            l.p.world.quiet = 0.0;
            l.p.frame();
            let on = spot(&l, 0.0, 0.4);
            l.p.pointer(Pointer::Down(on));
            l.go(0.25);
            l.p.pointer(Pointer::Up(on));
            l.p.pointer(Pointer::Lost);
            l.step(DT);
            assert_eq!(l.p.doing(), "caught");
            l.go(12.0);
            // Another one comes in between.
            pinch(&mut l, 8);
            until(&mut l, 4.0, |l| l.p.doing() == "backs");
        }
        rest(&mut l, 60.0);
    }
    assert_eq!(times, 2);
}
#[test]
fn it_does_not_melt_when_it_should_not() {
    for (why, set) in NEVER {
        let mut l = afternoon(60.0);
        set(&mut l);
        for s in 0..900 {
            l.p.world.quiet = s as f32;
            l.step(1.0);
        }
        assert!(!l.did("melts"), "{why}: {:?}", l.did);
    }
    // At bedtime it goes to bed.
    let mut l = Life::new(at(0, 22, 31));
    for s in 0..900 {
        l.p.world.quiet = s as f32;
        l.step(1.0);
    }
    assert!(!l.did("melts") && l.p.asleep(), "{:?}", l.did);
}

/// Away for half an hour: it sits there and looks the way they went. They move, and it looks somewhere else; that is their greeting, and
/// no other one follows.
#[test]
fn it_has_not_waited_for_them() {
    for (x, side) in [(300.0, -1.0), (1800.0, 1.0)] {
        let mut l = afternoon(60.0);
        l.p.pointer(Pointer::Move(Vec2::new(x, 200.0)));
        for s in 0..2700 {
            l.p.world.quiet = s as f32;
            l.step(1.0);
            assert!(s > 1800 || l.p.doing() != "waits", "after {s} s");
        }
        assert_eq!(l.p.doing(), "waits", "{:?}", l.did);
        assert!(l.p.pose().yaw * side > 0.8 && l.cues == 0 && l.said.is_empty(), "{} {:?}", l.p.pose().yaw, l.said);
        l.forget();
        l.p.world.quiet = 0.0;
        l.p.pointer(Pointer::Move(Vec2::new(x, 240.0)));
        // At once it looks the other way.
        until(&mut l, 0.25, |l| l.p.pose().yaw * side < 0.4);
        until(&mut l, 5.0, |l| l.p.doing() != "waits");
        assert!(said(&l, Say::Waits), "{:?}", l.said);
        for s in 0..90 {
            l.p.world.quiet = (s % 7) as f32;
            l.step(1.0);
        }
        assert!(!l.did("hello") && l.said.len() == 1 && l.cues == 0, "{:?} {:?}", l.did, l.said);
    }
}
#[test]
fn it_does_not_wait_when_it_should_not() {
    for (why, set) in NEVER {
        let mut l = afternoon(60.0);
        set(&mut l);
        for s in 0..2700 {
            if why == "it is sad" && s % 100 == 0 {
                l.p.mood.set(12.0);
            }
            l.p.world.quiet = s as f32;
            l.step(1.0);
        }
        assert!(!l.did("waits"), "{why}: {:?}", l.did);
    }
    // They were only away for ten minutes; and there it says hello as ever.
    let mut l = afternoon(60.0);
    l.p.settings.sass = 0;
    for s in 0..2700 {
        l.p.world.quiet = s as f32;
        l.step(1.0);
    }
    l.p.world.quiet = 0.0;
    l.go(20.0);
    assert!(l.did("hello") && !l.did("waits"), "{:?}", l.did);
}

/// Whatever people do all afternoon, there are four of them within an hour at most, and never the same one twice in a row.
#[test]
fn there_are_four_an_hour_at_most() {
    let mut l = afternoon(60.0);
    let (mut seen, mut was): (Vec<(f64, &str)>, bool) = (vec![], false);
    let mut look = |l: &Life, seen: &mut Vec<(f64, &'static str)>| {
        let so = l.p.words().is_some_and(|w| lines(Say::So).iter().any(|a| a.0 == w));
        let name = if so { "so" } else { l.p.doing() };
        // (Nobody is there, or it has hardly begun to sink: there is nothing to be seen of that one.)
        let shows = !matches!(name, "melts" | "waits") || was || l.p.world.quiet < 1.0 && l.p.pose().squash < 0.85;
        let on = ["stuck", "backs", "so", "melts", "waits"].contains(&name) && shows;
        if on && !was {
            seen.push((l.now.unix, ["stuck", "backs", "so", "melts", "waits"].into_iter().find(|n| *n == name).unwrap()));
        }
        was = on;
    };
    let mut round = 0;
    while l.now.unix < at(0, 21, 0).unix {
        round += 1;
        l.p.mood.set(60.0);
        match round % 4 {
            0 => rub(&mut l, 3.6),
            1 => pinch(&mut l, 8),
            2 => {
                fed(&mut l, 1800.0);
                l.p.command(id::EAT);
            }
            _ => {
                for s in 0..400 {
                    l.p.world.quiet = s as f32;
                    l.step(1.0);
                    look(&l, &mut seen);
                }
                l.p.world.quiet = 0.0;
                look(&l, &mut seen);
                let near = spot(&l, 1.0, 1.0);
                l.p.pointer(Pointer::Move(near));
            }
        }
        for _ in 0..120 {
            l.step(0.25);
            look(&l, &mut seen);
        }
    }
    assert!(seen.len() >= 16, "only {}: {seen:?}", seen.len());
    for w in seen.windows(5) {
        assert!(w[4].0 - w[0].0 > HOUR - 45.0, "five within {} s: {w:?}", w[4].0 - w[0].0);
    }
    for w in seen.windows(2) {
        assert!(w[0].1 != w[1].1, "twice in a row: {w:?}");
    }
    for name in ["stuck", "backs", "so", "melts"] {
        assert!(seen.iter().any(|s| s.1 == name), "{name} never comes: {seen:?}");
    }
}

/// Nobody has touched it: nothing is heard of any of them, from the first moment to the last. (`so` and `stuck` only come from a hand.)
#[test]
fn nothing_is_heard_unless_it_is_touched() {
    for name in ["melts,flat", "waits,sits", "backs"] {
        let mut l = afternoon(60.0);
        l.p.play(acts::by_name("daily", name).unwrap(), 0.2);
        l.p.world.quiet = 900.0;
        l.go(6.0);
        l.p.world.quiet = 0.0;
        let near = spot(&l, 0.9, 1.0);
        l.p.pointer(Pointer::Move(near));
        l.go(12.0);
        assert_eq!(l.cues, 0, "{name}");
    }
}

/// At any moment of any of them: a finger, a hand that lifts it, the menu. None of that waits.
#[test]
fn everything_people_want_comes_first() {
    // So many seconds of this scene. False: it is over by then.
    let begin = |l: &mut Life, name: &str, after: f64| {
        l.again(at(0, 15, 0), None);
        rest(l, 60.0);
        l.p.play(acts::by_name("daily", name).unwrap(), 0.1);
        l.p.world.quiet = if name.contains("flat") || name.contains("sits") { 900.0 } else { 0.5 };
        let near = spot(l, 0.6, 1.0);
        for i in 0..(after / DT) as usize {
            // (Those who were away come back after a second.)
            if i == 60 {
                l.p.world.quiet = 0.0;
                l.p.pointer(Pointer::Move(near));
            }
            l.step(DT);
        }
        l.p.world.quiet = 0.0;
        l.p.doing() != "idle"
    };
    // Fingers on its belly.
    let take = |l: &mut Life| {
        l.p.frame();
        [0.75, 0.5, 0.3, 1.0].map(|y| spot(l, l.p.pose().at.x, y)).into_iter().find(|q| {
            l.p.pointer(Pointer::Down(*q));
            l.step(DT);
            l.p.pinched()
        })
    };
    let mut l = afternoon(60.0);
    for name in SCENES {
        for after in [0.07, 0.4, 0.8, 1.15, 1.4, 1.9, 2.6, 3.3, 4.5] {
            let what = |it: &str| format!("{name} after {after} s, {it}");
            if !begin(&mut l, name, after) {
                continue;
            }
            // (What it does while it eats is the business of feed.rs.)
            let own = l.p.doing();
            if own != "feed" {
                let on = take(&mut l).unwrap_or_else(|| panic!("{}", what("nothing of it can be pinched")));
                l.go(0.25);
                l.p.pointer(Pointer::Up(on));
                l.step(DT);
                l.step(DT);
                assert_ne!(l.p.doing(), own, "{}", what("pinched"));
                // Lifted.
                begin(&mut l, name, after);
                let on = take(&mut l).unwrap_or_else(|| panic!("{}", what("nothing of it can be lifted")));
                for i in 1..=30 {
                    l.p.pointer(Pointer::Move(on - Vec2::new(5.0 * i as f32, 6.0 * i as f32)));
                    l.step(DT);
                }
                assert_eq!(l.p.doing(), "carry", "{}", what("lifted"));
                for (wish, does) in [(id::EAT, "feed"), (id::BED, "sleep"), (id::ROPE, "rope"), (id::QUIET, "brood")] {
                    begin(&mut l, name, after);
                    l.p.command(wish);
                    // (It may talk back to a game: that is balk.rs.)
                    let took = until(&mut l, 3.5, |l| l.p.doing() == does);
                    assert!(took < 0.2 || l.did("balk"), "{}: {took} s", what(does));
                    l.go(1.5);
                    assert!(l.p.pose().squash > 0.6 && l.p.pose().yaw.abs() < 1.7, "{}", what(does));
                }
            }
            for (wish, ask) in [(id::HIDE, Ask::Hide), (id::QUIT, Ask::Quit)] {
                begin(&mut l, name, after);
                l.p.command(wish);
                until(&mut l, 1.5, |l| l.asked.contains(&ask));
            }
        }
    }
}

/// On a desktop and on a telephone, large and small, with a hand that pulls: nothing is cut off, and it ends where it began.
#[test]
fn they_fit_on_every_screen() {
    for name in SCENES {
        for (w, h, scale, size) in [(1920.0, 1040.0, 1.0, 1), (390.0, 700.0, 1.0, 1), (1920.0, 1040.0, 2.0, 2)] {
            let mut l = afternoon(60.0);
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
            l.p.settings.size = size;
            l.p.means = if w < 500.0 { Means::Touch } else { Means::Desk };
            l.p.spot = Vec2::new(0.5 * w, 0.86 * h);
            l.p.come_home();
            l.p.home = l.p.spot;
            l.go(1.0);
            let home = l.p.spot;
            l.p.play(acts::by_name("daily", name).unwrap(), 0.1);
            l.p.world.quiet = 900.0;
            let hand = spot(&l, 0.7, 1.7);
            for i in 0..14 * 60 {
                if i == 60 {
                    l.p.world.quiet = 0.0;
                }
                if i >= 60 && w > 500.0 {
                    l.p.pointer(Pointer::Move(hand + Vec2::new(0.004 * i.min(200) as f32, 0.0) * l.p.unit()));
                }
                l.step(DT);
                whole(&mut l, i, &format!("{name} on {w} x {h} at {scale}, {:.2} s", i as f64 * DT));
            }
            assert!(l.p.spot.distance(home) < 1.0 * l.p.unit(), "{name}: it stands {} from where it was", l.p.spot - home);
        }
    }
}

/// How far it reaches over the edge of its screen (duck units), and how much of it is lost there.
fn lost(l: &mut Life) -> (f32, f32) {
    let (a, u) = (l.p.areas[0], l.p.unit());
    let f = l.p.frame();
    let (mut far, mut all, mut n) = (0.0f32, 0, 0);
    for (i, _) in f.body.px.iter().enumerate().filter(|(_, q)| q[3] > 120) {
        let x = (f.x + (i % f.body.w) as i32) as f32;
        let out = (a.x - x).max(x + 1.0 - a.x - a.w).max(0.0);
        (far, all, n) = (far.max(out / u), all + 1, n + (out > 0.0) as u32);
    }
    (far, n as f32 / all.max(1) as f32)
}

/// Close to the edge of the screen, as it stands on a phone, all of it stays on that: its head sticks to the hand, and its feet slip away
/// to the other side; flat, it runs to where there is room; and it only falls over where it can lie.
#[test]
fn close_to_the_edge_of_the_screen_nothing_of_it_is_lost() {
    const WIDE: f32 = 390.0;
    for name in SCENES.into_iter().chain(["stuck,pops,left", "stuck,falls,left", "stuck,late,left", "backs,left", "melts"]) {
        for (x, room) in [(0.0, 1.0), (WIDE, 1.0), (WIDE - 160.0, 1.6), (WIDE - 190.0, 1.9)] {
            if room > 1.0 && !name.starts_with("stuck") {
                continue;
            }
            let mut l = afternoon(60.0);
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w: WIDE, h: 700.0, scale: 1.0 }];
            l.p.spot = Vec2::new(x, 600.0);
            l.p.come_home();
            l.p.home = l.p.spot;
            l.go(1.0);
            let from = l.p.spot;
            assert!((from.x.min(WIDE - from.x) / l.p.unit() - room).abs() < 0.01, "it stands at {from}");
            l.p.play(acts::by_name("daily", name).unwrap(), 0.1);
            l.p.world.quiet = if name == "melts" { 400.0 } else { 900.0 };
            for i in 0..if name == "melts" { 30 * 60 } else { 7 * 60 } {
                if i == 90 && name != "melts" {
                    l.p.world.quiet = 0.0;
                }
                l.step(DT);
                if i % 6 == 0 {
                    let (far, share) = lost(&mut l);
                    assert!(far < 0.15 && share < 0.01, "{name}, {room} from the edge, at {from}: {far:.2} over it after {:.2} s, {:.1} % of it", i as f64 * DT, 100.0 * share);
                }
            }
        }
    }
}

/// What it does when it is poked in the middle of something (together/huff.rs), told from its pose at half time.
fn huff(p: &Pose) -> &'static str {
    match () {
        _ if p.yaw.abs() > 1.0 => "slaps",
        _ if p.face.eye.iter().any(|e| e.style == Style::Squeeze) => "hides",
        _ if p.lean.y.abs() > 0.25 => "keeps",
        _ if p.tuft.x > 0.4 && p.face.look[1] > 0.5 => "blows",
        _ if p.face.look[1] > 0.6 && p.face.eye[0].upper < 0.5 => "sighs",
        _ if p.beak > 0.6 => "laughs",
        _ if p.cheek[0] > 0.4 => "askance",
        _ => "nothing",
    }
}
fn poke(l: &mut Life, x: f32, y: f32) -> &'static str {
    let on = spot(l, x, y);
    l.p.frame();
    assert!(l.p.pointer(Pointer::Down(on)));
    (0..6).for_each(|_| l.step(DT));
    l.p.pointer(Pointer::Up(on));
    (0..26).for_each(|_| l.step(DT));
    let was = huff(&l.p.pose().clone());
    (0..60).for_each(|_| l.step(DT));
    was
}
/// Six ways, one after the other, and every third time it laughs. What does not go together with how it is just then does not come: it does
/// not turn round with its wings full, nor lying down.
#[test]
fn it_takes_a_poke_in_six_ways() {
    for (with, x, y, all) in [
        ("huff", 0.3, 0.9, &["askance", "blows", "hides", "sighs", "slaps"][..]),
        ("huff", -0.3, 0.9, &["askance", "blows", "hides", "sighs", "slaps"][..]),
        ("huff,holds", 0.3, 1.1, &["askance", "blows", "hides", "keeps", "sighs"][..]),
        ("huff,lies", 0.3, 0.6, &["askance", "blows", "hides", "sighs"][..]),
    ] {
        let mut l = afternoon(60.0);
        l.p.play(acts::by_name("daily", with).unwrap(), 0.0);
        l.go(1.0);
        let mut seen: Vec<&str> = vec![];
        for i in 1..=36 {
            l.p.mood.set(60.0);
            let was = poke(&mut l, x, y);
            assert_eq!(was == "laughs", i % 3 == 0, "{with}, poke {i}: {was}, after {seen:?}");
            assert_ne!(was, "nothing", "{with}, poke {i}");
            seen.push(was);
        }
        let mut kinds = seen.clone();
        kinds.sort();
        kinds.dedup();
        let mut want = all.to_vec();
        want.push("laughs");
        want.sort();
        assert_eq!(kinds, want, "{with}: {seen:?}");
        // It is over after a second, and nothing is left of it.
        l.go(2.0);
        let p = l.p.pose();
        assert!(p.yaw.abs() < 0.1 && p.crane.length() < 0.01 && p.tuft.length() < 0.1 && (p.squash - 1.0).abs() < 0.05, "{with}: {p:?}");
        // They do not like it cheeky, or it is sad: then it only laughs.
        for (sass, level) in [(0, 60.0), (1, 12.0)] {
            l.p.settings.sass = sass;
            l.go(9.0);
            let all: Vec<_> = (0..3).map(|_| {
                l.p.mood.set(level);
                poke(&mut l, x, y)
            }).collect();
            assert_eq!(all, ["nothing", "nothing", "laughs"], "{with}, {sass}, {level}");
        }
    }
}

/// It shuts both eyes tight, and whoever sees nobody is not seen. One of them has to know whether that has worked: the one on the side of
/// whoever has poked it. They are still there: shut again.
#[test]
fn it_hides_behind_its_lids() {
    for (with, y) in [("huff,hides", 0.9), ("huff,hides,holds", 1.1), ("huff,hides,lies", 0.6)] {
        for s in [1.0, -1.0] {
            let mut l = afternoon(60.0);
            l.p.play(acts::by_name("daily", with).unwrap(), 0.0);
            l.go(1.0);
            let on = spot(&l, 0.3 * s, y);
            l.p.frame();
            assert!(l.p.pointer(Pointer::Down(on)));
            (0..6).for_each(|_| l.step(DT));
            l.p.pointer(Pointer::Up(on));
            let mut at = |secs: f64| {
                (0..(secs / DT) as usize).for_each(|_| l.step(DT));
                let f = &l.p.pose().face;
                (f.eye.map(|e| e.style == Style::Squeeze), f.eye.map(|e| e.open()), f.look[0])
            };
            let (near, far) = ((s < 0.0) as usize, (s > 0.0) as usize);
            assert_eq!(at(0.30).0, [true; 2], "{with}, {s}: its eyes are open");
            let (shut, open, look) = at(0.35);
            assert!(shut[far] && !shut[near] && open[near] > 0.8 && look * s > 0.5, "{with}, {s}: {shut:?} {open:?} {look}");
            assert_eq!(at(0.30).0, [true; 2], "{with}, {s}: it still looks");
            assert_eq!(at(0.45).0, [false; 2], "{with}, {s}: they are still shut");
        }
    }
}

/// What it breathes out never gets into its eyes, on whichever side they have poked it, standing and lying down. A sigh goes to the side on
/// which they are not; what it blows goes up to its curl.
#[test]
fn no_breath_gets_into_its_eyes() {
    for (with, y) in [("huff,blows", 0.9), ("huff,sighs", 0.9), ("huff,blows,lies", 0.6), ("huff,sighs,lies", 0.6), ("huff,sighs,holds", 1.1)] {
        for s in [1.0, -1.0] {
            let mut l = afternoon(60.0);
            l.p.play(acts::by_name("daily", with).unwrap(), 0.0);
            l.go(1.0);
            let on = spot(&l, 0.3 * s, y);
            l.p.frame();
            assert!(l.p.pointer(Pointer::Down(on)));
            (0..6).for_each(|_| l.step(DT));
            l.p.pointer(Pointer::Up(on));
            let (mut most, mut seen, mut high, mut last) = (0, 0, 0.0f32, 0.0);
            for _ in 0..84 {
                l.step(DT);
                let (spot, unit) = (l.p.spot, l.p.unit());
                let f = l.p.frame();
                // The cloud (what is close to the ground is its shadow), and the dark of its eyes under that.
                let (mut over, mut cloud, mut mid) = (0, 0, 0.0);
                for (i, b) in f.body.px.iter().enumerate().filter(|(i, _)| f.air.px[*i][3] > 60) {
                    let at = (Vec2::new((f.x + (i % f.air.w) as i32) as f32, (f.y + (i / f.air.w) as i32) as f32) - spot) / unit;
                    if at.y < -0.25 {
                        over += (b[3] == 255 && b[..3].iter().all(|v| *v < 80)) as u32;
                        (cloud, mid, high) = (cloud + 1, mid + at.x, high.max(-at.y));
                    }
                }
                most = most.max(over);
                if cloud > 0 {
                    (seen, last) = (seen + 1, mid / cloud as f32);
                }
            }
            assert!(seen > 12, "{with}, {s}: nothing of it is seen");
            assert!(most < 6, "{with}, {s}: {most} dark pixels of its eyes are under it");
            if with == "huff,blows" {
                assert!(high > 1.72, "{with}, {s}: it only gets up to {high}");
            } else if with == "huff,sighs" {
                assert!(last * s < -0.7, "{with}, {s}: it ends at {last}");
            }
        }
    }
}

/// None of them is a loud one: what is heard of them belongs to its body, and it hardly quacks.
#[test]
fn it_does_not_shout_about_it() {
    for name in SCENES {
        let mut p = Pet::new(7, at(0, 15, 0));
        p.begin();
        p.mood.set(60.0);
        p.world = World { quiet: 1.0, typing: false, hush: false };
        let mut now = at(0, 15, 0);
        p.play(acts::by_name("daily", name).unwrap(), 0.1);
        for _ in 0..10 * 60 {
            now.unix += DT;
            p.tick(DT as f32, now);
            for c in p.cues() {
                assert!(!matches!(c.sound, Sound::Quack | Sound::Gagaga | Sound::Fanfare), "{name}: {:?}", c.sound);
            }
        }
    }
}

/// The pointer goes along this way for so many seconds: duck units from where its feet were, y up.
fn hovers(l: &mut Life, secs: f64, way: &dyn Fn(f32) -> Vec2) {
    let (from, unit) = (l.p.spot, l.p.unit());
    for i in 0..(secs / DT) as usize {
        let q = way(i as f32 * DT as f32);
        l.p.pointer(Pointer::Move(from + Vec2::new(q.x, -q.y) * unit));
        l.step(DT);
    }
}
/// Round its belly, so often in a second (more than zero: counter-clockwise).
fn round(hz: f32) -> impl Fn(f32) -> Vec2 {
    move |t| Vec2::new(0.0, 0.95) + Vec2::new(1.25, 1.0) * Vec2::from_angle(t * hz * TAU + 0.6)
}
fn has_said(l: &Life, any: &[&str]) -> bool {
    l.said.iter().any(|w| any.iter().any(|a| w.1.contains(a)))
}

/// Twice round it, and it goes along, staggers off, sits down, gets up, and stands where it stood. More of that makes it dizzier. Then it
/// has to rest for a while.
#[test]
fn who_goes_round_it_makes_it_dizzy() {
    for hz in [1.0f32, -1.5] {
        let mut longest = 0.0;
        for turns in [2.4, 5.0, 9.5] {
            let mut l = afternoon(60.0);
            let from = l.p.spot;
            hovers(&mut l, turns / hz.abs() as f64, &round(hz));
            assert_eq!(l.p.doing(), "dizzy", "{turns} turns at {hz}");
            let (mut sat, mut spirals, mut far) = (false, false, 0.0f32);
            let t = until(&mut l, 20.0, |l| {
                let p = l.p.pose();
                sat |= p.foot[0].pitch > 0.9;
                spirals |= p.face.eye[0].style == Style::Spiral;
                far = far.max((l.p.spot.x - from.x).abs() / l.p.unit());
                l.p.doing() != "dizzy"
            });
            assert!(sat && spirals && far > 0.3, "{turns} turns at {hz}: sits {sat}, dizzy {spirals}, went {far}");
            assert!(l.p.spot.distance(from) < 0.03 * l.p.unit(), "it is not back: {} and {from}", l.p.spot);
            assert!(t > longest, "{turns} turns are over as soon as fewer: {t}");
            longest = t;
            assert!(l.said.len() >= 2, "{:?}", l.said);
            hovers(&mut l, 4.0, &round(hz));
            assert_ne!(l.p.doing(), "dizzy", "it has had no rest");
        }
    }
}

/// Wound up the other way it is well again, at once or when it reels already, and thanks somebody else.
#[test]
fn the_other_way_round_mends_it() {
    for waits in [0.0, 2.6] {
        let mut l = afternoon(60.0);
        hovers(&mut l, 3.0, &round(1.2));
        l.go(waits);
        assert_eq!(l.p.doing(), "dizzy");
        hovers(&mut l, 2.6, &round(-1.2));
        l.p.pointer(Pointer::Lost);
        until(&mut l, 5.0, |l| l.p.doing() != "dizzy");
        assert!(has_said(&l, &["谢"]), "after {waits} s it thanks nobody: {:?}", l.said);
        assert!(!l.said.iter().any(|w| w.1.contains("地在转")), "{:?}", l.said);
    }
}

/// A mouse that is only used: to and fro, past it, slowly round it, once round, beside it. And nobody makes it dizzy who is at work, or
/// whom it does not want to be cheeky with.
#[test]
fn a_mouse_at_work_makes_nobody_dizzy() {
    let ways: [(&str, &dyn Fn(f32) -> Vec2); 7] = [
        ("to and fro", &|t| Vec2::new(1.6 * (t * TAU * 1.5).sin(), 0.9 + 0.1 * (t * 7.0).sin())),
        ("up and down beside it", &|t| Vec2::new(1.0, 1.0 + 1.4 * (t * TAU * 1.3).sin())),
        ("round and back", &|t| Vec2::new(0.0, 0.95) + 1.3 * Vec2::from_angle(3.6 * (t * TAU * 0.5).sin())),
        ("past it", &|t| Vec2::new(-4.0 + 3.0 * (t % 2.6), 1.3)),
        ("slowly", &round(0.45)),
        ("once and a half, and a rest", &|t| round(1.5)((t % 2.0).min(1.0))),
        ("circles beside it", &|t| Vec2::new(1.9, 1.0) + 0.7 * Vec2::from_angle(t * TAU * 1.5)),
    ];
    for (name, way) in ways {
        let mut l = afternoon(60.0);
        hovers(&mut l, 9.0, way);
        assert!(!l.did.iter().any(|d| d.1 == "dizzy"), "{name}: {:?}", l.did);
    }
    for (name, never) in NEVER {
        let mut l = afternoon(60.0);
        never(&mut l);
        hovers(&mut l, 4.0, &round(1.4));
        assert!(!l.did.iter().any(|d| d.1 == "dizzy"), "{name}: {:?}", l.did);
    }
}

/// Whatever they want instead, it is over at once: nobody waits for it to come to its senses.
#[test]
fn nobody_waits_for_a_dizzy_duck() {
    let stops: [(&str, fn(&mut Life)); 5] = [
        ("the menu", |l| { l.p.menu(); }),
        ("they type", |l| l.p.world.typing = true),
        ("a film", |l| l.p.world.hush = true),
        ("bed", |l| l.p.command(id::BED)),
        ("a finger", |l| { l.p.frame(); let at = spot(l, 0.1, 0.6); assert!(l.p.pointer(Pointer::Down(at))); }),
    ];
    for (name, stop) in stops {
        for wait in [0.0, 1.6, 5.0] {
            let mut l = afternoon(60.0);
            hovers(&mut l, 3.0, &round(1.2));
            l.go(wait);
            assert_eq!(l.p.doing(), "dizzy", "{wait}");
            stop(&mut l);
            until(&mut l, 0.5, |l| l.p.doing() != "dizzy");
            l.go(0.7);
            assert!(l.p.pose().face.eye.iter().all(|e| e.style != Style::Spiral), "{name} after {wait} s: it is still dizzy");
        }
    }
}
