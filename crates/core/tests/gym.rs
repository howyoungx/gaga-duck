//! The gym: a stick with something to eat on both ends, a hand that presses it down and lets go, and one pea.
//! (What everything they do together has to stand is in together.rs.)
mod common;
use common::{at, Life};
use gaga_core::acts::by_name;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::memory::Past;
use gaga_core::mood::Care;
use gaga_core::pet::{Area, Means, Pointer};
use gaga_core::pose::Pose;

const STEP: f64 = 1.0 / 60.0;
/// Where the stick rests, and somebody's hand on it: beside the middle, where neither beak nor wing is.
const STICK: Vec2 = Vec2::new(0.25, 0.80);

fn gym() -> usize {
    DEEDS.iter().position(|d| d.name == "gym").unwrap()
}
fn afternoon() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(3.0);
    l.forget();
    l
}
/// It begins, with these slips and endings.
fn plays(with: &str) -> Life {
    let mut l = afternoon();
    l.p.play(by_name("do", &format!("gym,{with}")).unwrap(), 0.3);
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
/// Every step until `is`, at most so many seconds; how long that took.
fn until(l: &mut Life, most: f64, what: &str, mut is: impl FnMut(&Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "{what}: waited {most} s in vain; it does {} and says {:?}", l.p.doing(), l.said);
        l.step(STEP);
    }
    l.now.unix - start
}
/// Presses the stick down, holds it for a moment, lets go, and waits until it stands again. How deep it has gone in the very first
/// picture, how soon after that it was off the ground, and how high it went.
fn lift(l: &mut Life) -> (f32, f64, f32) {
    let was = l.p.pose().squash;
    down(l, STICK);
    l.step(STEP);
    let gives = was - l.p.pose().squash;
    secs(l, 0.40);
    up(l, STICK - Vec2::Y * 0.2);
    let off = until(l, 1.0, "it does not take off", |l| l.p.pose().at.y > 0.01);
    let mut high = 0.0f32;
    until(l, 2.0, "it does not come down", |l| {
        high = high.max(l.p.pose().at.y);
        l.p.pose().at.y <= 0.0
    });
    (gives, off, high)
}
/// It has it before its chest, and nothing goes on.
fn ready(l: &mut Life) {
    secs(l, 3.7);
}
fn words(l: &Life, occasion: &str) -> bool {
    let all = DEEDS[gym()].says.iter().find(|s| s.0 == occasion).unwrap().1;
    l.said.iter().any(|w| all.contains(&w.1.as_str()))
}
/// It gets there by itself, however it ends.
fn ends_with(end: &str) -> Life {
    let mut l = plays(end);
    until(&mut l, 45.0, "no ten", |l| l.p.memory.deeds[gym()].times == 1);
    l
}

/// In the picture in which they press it, it gives way; they let go, and a quarter of a second later it is in the air: each time higher,
/// for it gets lighter and lighter.
#[test]
fn a_hand_presses_it_down_and_up_it_goes_higher_every_time() {
    let mut l = plays("sit");
    ready(&mut l);
    let mut before = 0.0;
    for k in 0..6 {
        let (gives, off, high) = lift(&mut l);
        assert!(gives > 0.03, "lift {k}: in the first picture it gives way by {gives}");
        assert!(off <= 0.25, "lift {k}: off the ground after {off} s");
        assert!(high > before + 0.005, "lift {k}: {high} high, and {before} the time before");
        before = high;
        secs(&mut l, 0.50);
        // (Half way through it sits down. A hand on the stick brings it back.)
        if words(&l, "gym.sit") {
            l.forget();
            lift(&mut l);
            secs(&mut l, 0.50);
        }
    }
    assert!(before > 0.30, "the last one was {before} high");
    // One end is gone now; the other one pulls it over.
    until(&mut l, 1.5, "it does not lean over", |l| l.p.pose().roll > 0.08);
}

/// Nobody has to wait for anything: whoever clicks and clicks gets there as well, and so does whoever only holds it down.
#[test]
fn quick_clicks_and_a_hand_that_never_lets_go_count_too() {
    for (what, down_for, every) in [("clicks", 1, 14), ("holds", 100_000, 100_001)] {
        let mut l = plays("sit");
        ready(&mut l);
        let (mut hops, mut air, mut n) = (0, false, 0);
        let start = l.now.unix;
        while l.p.pose().roll < 0.08 {
            assert!(l.now.unix - start < 25.0, "{what}: {hops} hops in 25 s");
            match n % every {
                0 => down(&mut l, STICK),
                k if k == down_for => up(&mut l, STICK),
                // (It springs up all the same after a while; and there it is pressed again.)
                _ if what == "holds" && n % 200 == 199 => {
                    up(&mut l, STICK);
                    down(&mut l, STICK);
                }
                _ => {}
            }
            l.step(STEP);
            n += 1;
            let flies = l.p.pose().at.y > 0.05;
            hops += (flies && !air) as usize;
            air = flies;
        }
        assert!(hops >= 6, "{what}: one end is gone after {hops} hops");
        assert_eq!(l.p.together(), Some(gym()));
    }
}

/// Whoever presses the duck itself means the stick, too: wherever that is, however quickly, up it goes when they let go. And it goes up
/// each time, so it does not look at them askance.
#[test]
fn a_press_anywhere_on_the_duck_is_a_lift() {
    for (what, x, y) in [
        ("its belly", 0.0, 0.45), ("right below the stick", 0.1, 0.58), ("its beak", 0.0, 1.05), ("a cheek", -0.45, 1.10), ("its brow", 0.0, 1.35),
        ("its head", 0.1, 1.60), ("a wing", 0.55, 0.62), ("a foot", 0.27, 0.05),
    ] {
        for held in [0.0, 0.12, 1.5] {
            let mut l = plays("sit");
            ready(&mut l);
            for k in 0..2 {
                let at = Vec2::new(x, y);
                down(&mut l, at);
                secs(&mut l, held);
                assert!(l.p.pose().at.y == 0.0, "{what}, held for {held} s: off the ground, and still in their fingers");
                up(&mut l, at);
                let took = until(&mut l, 0.5, what, |l| l.p.pose().at.y > 0.05);
                assert!(took < 0.35, "{what}, held for {held} s, time {k}: it takes {took} s");
                until(&mut l, 1.0, what, |l| l.p.pose().at.y == 0.0);
                secs(&mut l, 0.5);
            }
            assert_eq!(l.p.together(), Some(gym()));
        }
    }
}

/// A click beside the stick is meant for the duck: that is a pinch, and the thing goes on.
#[test]
fn its_belly_can_be_pinched_below_the_stick() {
    let mut l = plays("sit");
    // (Also in the moments in which it shows how that goes.)
    ready(&mut l);
    for _ in 0..24 {
        down(&mut l, Vec2::new(0.0, 0.30));
        l.step(STEP);
        assert!(l.p.pinched());
        up(&mut l, Vec2::new(0.0, 0.30));
        secs(&mut l, 0.20);
        assert_eq!(l.p.together(), Some(gym()));
    }
}

/// Nobody has a hand to spare: it comes to its end by itself, sooner when they know how it goes.
#[test]
fn nobody_has_to_help() {
    for (times, most) in [(0, 40.0), (1, 40.0), (5, 30.0)] {
        let mut l = afternoon();
        l.p.memory.deeds[gym()] = Past { times, ..Past::default() };
        l.p.play(by_name("do", "gym").unwrap(), 0.3);
        let took = until(&mut l, 60.0, "it does not end", |l| l.p.together().is_none());
        assert!(took <= most, "after {times} times: {took} s");
        assert!(words(&l, "gym.lazy"), "{:?}", l.said);
        assert!(words(&l, "gym.nudge") == (times < 2), "{:?}", l.said);
    }
}

/// The picture of this moment: red, green, blue at a place of the stage, and how much of that covers the desktop.
fn picture(l: &mut Life) -> impl Fn(f32, f32) -> [i32; 4] {
    layer(l, false)
}
/// The same; or `air`: what flies above it, and no click lands on.
fn layer(l: &mut Life, air: bool) -> impl Fn(f32, f32) -> [i32; 4] {
    let (u, spot) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let c = if air { f.air } else { f.body };
    let (corner, w, h, px) = (Vec2::new(f.x as f32, f.y as f32), c.w, c.h, c.px.clone());
    move |x, y| {
        let q = spot + Vec2::new(x, -y) * u - corner;
        if q.min_element() < 0.0 || q.x as usize >= w || q.y as usize >= h {
            return [0; 4];
        }
        let p = px[q.y as usize * w + q.x as usize].map(i32::from);
        // (Red and blue change places on the page.)
        [p[0].max(p[2]), p[1], p[0].min(p[2]), p[3]]
    }
}
fn wood([red, green, blue, all]: [i32; 4]) -> bool {
    all > 200 && red - blue > 62 && red < 236 && green > blue + 24
}

/// How much of the way across its front something of the stick is to be seen, or its beak, which may hang down over it.
fn whole(l: &mut Life) -> f32 {
    let (u, spot) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let (w, corner) = (f.body.w, Vec2::new(f.x as f32, f.y as f32));
    let at = |x: f32, y: f32| ((spot.y - y * u - corner.y) as usize) * w + (spot.x + x * u - corner.x) as usize;
    let cols: Vec<bool> = (-60..=60).map(|x| (30..=135).any(|y| {
        let p = f.body.px[at(0.01 * x as f32, 0.01 * y as f32)].map(i32::from);
        let (red, green, blue) = (p[0].max(p[2]), p[1], p[0].min(p[2]));
        let (wood, beak) = (red - blue > 62 && red < 236 && green > blue + 24, red > 225 && blue < 110);
        wood || beak
    })).collect();
    cols.iter().filter(|c| **c).count() as f32 / cols.len() as f32
}
/// However it stands there, squashed, stuffed, bent or sad: the stick lies before its belly from one end to the other, and never goes into
/// it.
#[test]
fn the_stick_is_in_one_piece() {
    // (And so many seconds after a meal.)
    for (mood, meal) in [(12.0, None), (45.0, None), (60.0, None), (95.0, None), (60.0, Some(0.0)), (60.0, Some(60.0)), (60.0, Some(180.0))] {
        let mut l = afternoon();
        l.p.mood.set(mood);
        if let Some(ago) = meal {
            let then = l.now.later(-ago);
            l.p.mood.care(Care::Food(false), then);
        }
        let mood = format!("{mood}, meal {meal:?}");
        l.p.play(by_name("do", "gym,sit").unwrap(), 0.3);
        ready(&mut l);
        for k in 0..6 {
            let there = whole(&mut l);
            assert!(there > 0.95, "mood {mood}, before lift {k}: {there} of it");
            down(&mut l, STICK);
            secs(&mut l, 0.40);
            let there = whole(&mut l);
            assert!(there > 0.95, "mood {mood}, lift {k}, as deep as it goes: {there} of it");
            up(&mut l, STICK);
            secs(&mut l, 1.60);
        }
    }
}
/// And while they poke it, however it takes that, and until its belly hangs still again.
#[test]
fn a_poke_does_not_push_its_belly_over_the_stick() {
    let brow = Vec2::new(0.1, 1.45);
    for k in 0..6 {
        let mut l = plays("sit");
        ready(&mut l);
        // (Each of them somewhat later than the one before, and every third one makes it laugh.)
        secs(&mut l, 0.07 * k as f64);
        for n in 0..4 {
            down(&mut l, brow);
            secs(&mut l, 0.08);
            up(&mut l, brow);
            for i in 0..80 {
                l.step(STEP);
                let there = whole(&mut l);
                assert!(there > 0.95, "life {k}, poke {n}, picture {i}: {there} of it");
            }
        }
    }
}

/// What may go wrong half way through: each of them can be asked for, and a hand on the stick ends it at once.
#[test]
fn every_slip_comes_and_goes() {
    for (slip, says) in [("hang", "gym.hang"), ("count", "gym.count"), ("tuft", ""), ("sit", "gym.sit")] {
        let mut l = plays(slip);
        ready(&mut l);
        l.forget();
        let mut lifts = 0;
        // It stands still between two lifts, or it is at something else: that can be told by what it says; the tuft says nothing.
        while lifts < 4 && !(says != "" && words(&l, says)) {
            lift(&mut l);
            secs(&mut l, 1.4);
            lifts += 1;
        }
        assert!(says == "" || words(&l, says), "{slip}: it says {:?}", l.said);
        let (_, off, high) = lift(&mut l);
        assert!(off < 0.6 && high > 0.1, "{slip}: pressed, it goes up after {off} s, {high} high");
    }
}

/// One pea, and it is as flat as a pancake. For a second nothing is heard and nothing moves; it blinks, once.
#[test]
fn it_is_flat_and_not_a_sound() {
    let mut l = ends_with("pancake");
    until(&mut l, 8.0, "it is not flat", |l| l.p.pose().squash < 0.59);
    secs(&mut l, 0.15);
    l.forget();
    let (mut blinks, mut shut) = (0, false);
    for i in 0..60 {
        l.step(STEP);
        let p = l.p.pose();
        assert!((0.58..=0.62).contains(&p.squash), "{} after {} s", p.squash, i as f64 * STEP);
        assert!(p.at.y.abs() < 0.01 && p.roll.abs() < 0.01);
        let now = p.face.eye[0].upper < 0.0;
        blinks += (now && !shut) as usize;
        shut = now;
    }
    assert!(l.cues == 0 && l.said.is_empty(), "{} sounds, {:?}", l.cues, l.said);
    assert_eq!(blinks, 1);
}

/// Somebody flicks the pea off, or pinches the poor thing: in the next picture it is up again, and off the ground at once. Nobody does:
/// it has to sneeze.
#[test]
fn whoever_touches_it_sets_it_free() {
    for (what, place) in [("the pea", Some(Vec2::new(0.0, 1.15))), ("its belly", Some(Vec2::new(0.3, 0.45))), ("nothing", None)] {
        let mut l = ends_with("pancake");
        until(&mut l, 8.0, "it is not flat", |l| l.p.pose().squash < 0.59);
        secs(&mut l, 1.2);
        if let Some(place) = place {
            down(&mut l, place);
            if what != "the pea" {
                // (Fingers hold it; it springs up when they let go of it.)
                secs(&mut l, 0.1);
                up(&mut l, place);
            }
            secs(&mut l, 2.0 * STEP);
            assert!(l.p.pose().squash > 0.68, "{what}: it is still as flat as {}", l.p.pose().squash);
            up(&mut l, place);
            until(&mut l, 0.12, what, |l| l.p.pose().squash > 1.05);
            until(&mut l, 0.40, what, |l| l.p.pose().at.y > 0.30);
        } else {
            let took = until(&mut l, 4.0, what, |l| l.p.pose().at.y > 0.30);
            assert!(took > 2.0, "it has waited for {took} s only");
        }
        until(&mut l, 2.0, "not a word", |l| words(l, "gym.flat"));
        until(&mut l, 5.0, "it does not end", |l| l.p.together().is_none());
    }
}

/// They cannot wait: they press the pea, or poke it, as soon as that has landed, and again and again. None of that is lost: it goes down
/// all the faster, and is up again as soon as it is flat.
#[test]
fn whoever_helps_too_early_is_heard_all_the_same() {
    // (Left alone it is flat so many seconds after the pea has landed.)
    let lies = until(&mut ends_with("pancake"), 8.0, "it is not flat", |l| l.p.pose().squash < 0.59) - 1.70;
    for (what, place) in [("the pea", None), ("its belly", Some(Vec2::new(0.3, 0.45)))] {
        for first in [0.1, 0.5, 1.2] {
            let mut l = ends_with("pancake");
            secs(&mut l, lies + first);
            let (mut waited, mut flat) = (0.0, false);
            while l.p.pose().at.y < 0.20 {
                assert!(waited < 1.9, "{what}, pressed after {first} s: {waited} s later it lies there");
                // (Every six tenths of a second, for a tenth.)
                let k = (waited / STEP).round() as usize % 36;
                let place = place.unwrap_or(Vec2::new(0.0, 1.88 * l.p.pose().squash));
                match k {
                    0 => down(&mut l, place),
                    6 => up(&mut l, place),
                    _ => {}
                }
                flat |= l.p.pose().squash < 0.64;
                l.step(STEP);
                waited += STEP;
            }
            assert!(flat, "{what}, pressed after {first} s: it was never flat");
        }
    }
}

/// The other endings: up goes the stick; its belly gives way; a chick comes and helps; it floats away.
#[test]
fn every_ending_does_what_it_is_called_after() {
    let most = |end: &str, of: fn(&Pose) -> f32| {
        let mut l = ends_with(end);
        let mut most = f32::MIN;
        until(&mut l, 20.0, end, |l| {
            most = most.max(of(l.p.pose()));
            l.p.together().is_none()
        });
        most
    };
    assert!(most("rocket", |p| p.at.y) > 0.30);
    let belly = most("flex", |p| p.belly);
    assert!(belly > 0.80, "{belly}");
    assert!(most("floats", |p| p.at.y) > 0.95);
    let flat = -most("chick", |p| -p.squash);
    // (The chick is one more that stands on it.)
    assert!((0.53..0.62).contains(&flat), "{flat}");
}

/// Whatever it is at, flat or up in the air or on its side: half a second after something else has come it is a duck like any other.
#[test]
fn cut_short_it_is_itself_again() {
    let area = |l: &mut Life| {
        let u = l.p.unit();
        l.p.frame().body.px.iter().filter(|p| p[3] > 8).count() as f32 / (u * u)
    };
    let mut bare = afternoon();
    bare.p.play(by_name("idle", "").unwrap(), 0.0);
    bare.go(0.5);
    let duck = area(&mut bare);
    for with in ["pancake", "rocket", "floats", "chick"] {
        for after in [0.5, 1.0, 2.6, 6.0, 18.4, 20.5, 22.3, 23.5, 25.0, 27.0, 28.2, 29.5, 31.0] {
            let mut l = plays(with);
            secs(&mut l, after);
            if l.p.together().is_none() {
                continue;
            }
            l.p.play(by_name("idle", "").unwrap(), 0.3);
            secs(&mut l, 0.5);
            let p = l.p.pose();
            assert!((0.94..1.06).contains(&p.squash) && p.at.length() < 0.02 && p.roll.abs() < 0.02, "{with} after {after} s: {p:?}");
            let now = area(&mut l);
            assert!((now - duck).abs() < 0.12, "{with} after {after} s: {now} square units, and a duck has {duck}");
        }
    }
}

/// It practises, and somebody comes: within a moment the stick is behind its back, both ends to be seen. It has not made a sound, and
/// does not begin to now.
#[test]
fn it_has_never_seen_that_stick() {
    let yellow = |l: &mut Life, side: f32| {
        let (u, spot) = (l.p.unit(), l.p.spot);
        let f = l.p.frame();
        let (x, y, w) = (f.x as f32, f.y as f32, f.body.w);
        f.body.px.iter().enumerate().filter(|(i, p)| {
            let at = (Vec2::new(x + (i % w) as f32, y + (i / w) as f32) - spot) / u;
            // (Neither its feet nor its beak: those are further in, or redder.)
            at.x * side > 0.62 && p[3] > 200 && p[0].max(p[2]) > 150 && p[1] > 120 && p[0].min(p[2]) < 110
        }).count() as f32 / (u * u)
    };
    let mut sticks = 0;
    for seed in 0..6 {
        let mut l = afternoon();
        l.p.rng = gaga_core::util::Rng::new(seed);
        l.p.pointer(Pointer::Move(l.p.spot - Vec2::new(600.0, 100.0)));
        l.p.play(by_name("do", "gym/alone").unwrap(), 0.3);
        l.forget();
        secs(&mut l, 4.0);
        assert_eq!(l.p.doing(), "gym.alone");
        let held = yellow(&mut l, 1.0) > 0.02;
        l.p.pointer(Pointer::Move(l.p.spot - Vec2::new(200.0, 80.0)));
        secs(&mut l, 0.20);
        let wings = l.p.pose().wing;
        assert!(wings.iter().all(|w| w.swing < -0.7), "seed {seed}: its wings are not behind its back: {wings:?}");
        secs(&mut l, 0.6);
        if held {
            sticks += 1;
            assert!([1.0, -1.0].iter().all(|s| yellow(&mut l, *s) > 0.02), "seed {seed}: nothing stands out behind it");
        }
        until(&mut l, 4.0, "it does not stop", |l| l.p.doing() != "gym.alone");
        assert!(l.cues == 0 && l.said.is_empty(), "{} sounds, {:?}", l.cues, l.said);
    }
    assert!((1..6).contains(&sticks), "the stick {sticks} times of six");
}

/// Close to the edge of the screen, and on a telephone, it makes room for the stick first; and afterwards it goes home.
#[test]
fn it_makes_room_for_itself_and_goes_home() {
    for (w, x) in [(1920.0, 1860.0), (1920.0, 60.0), (390.0, 300.0), (360.0, 100.0)] {
        let mut l = afternoon();
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 740.0, scale: 1.0 }];
        l.p.means = if w < 500.0 { Means::Touch } else { Means::Desk };
        l.p.spot = Vec2::new(x, 600.0);
        l.p.come_home();
        l.p.home = l.p.spot;
        l.go(1.0);
        let home = l.p.spot;
        l.p.play(by_name("do", "gym").unwrap(), 0.3);
        secs(&mut l, 3.0);
        let (left, right) = (l.p.spot.x / l.p.unit(), (w - l.p.spot.x) / l.p.unit());
        // (It needs more of it on the left: on that side the stick stands out when what is on the other end is at its beak.)
        let half = 0.5 * w / l.p.unit() - 0.01;
        assert!(left >= 1.74f32.min(half) && right >= 1.49f32.min(half), "from {x} of {w}: {left} and {right} units");
        // Its cross, too, and for a finger as well.
        assert!(l.p.cross().is_some_and(|c| c.x + 22.0 <= w), "{:?} of {w}", l.p.cross());
        until(&mut l, 60.0, "it does not end", |l| l.p.together().is_none());
        // (When nobody is at the mouse just then.)
        l.p.world.quiet = 8.0;
        until(&mut l, 90.0, "it does not go home", |l| l.p.doing() == "idle" && l.p.spot.distance(home) < 0.26 * l.p.unit());
    }
}

/// Nothing of it is cut off by the edge of the screen, with a hand and without: not even on the page on a telephone, where there is room
/// for three units and no more.
#[test]
fn all_of_it_stays_on_the_screen() {
    for (w, x, hand, end) in [
        (1920.0, 1860.0, true, "pancake"), (1920.0, 70.0, false, "pancake"), (300.0, 200.0, true, "pancake"), (300.0, 120.0, false, "pancake"),
        (1920.0, 1860.0, false, "floats"), (300.0, 150.0, true, "floats"), (300.0, 150.0, false, "chick"), (300.0, 150.0, true, "flex"),
    ] {
        let mut l = afternoon();
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 740.0, scale: 1.0 }];
        l.p.spot = Vec2::new(x, 600.0);
        l.p.come_home();
        l.p.home = l.p.spot;
        l.go(1.0);
        l.p.play(by_name("do", &format!("gym,{end}")).unwrap(), 0.3);
        let mut k = 0;
        for step in 0..2400 {
            l.step(STEP);
            let t = step as f64 * STEP;
            if hand && t > 4.2 + 1.7 * k as f64 {
                k += 1;
                let place = if k > 6 { Vec2::new(0.9, 1.0) } else { STICK };
                down(&mut l, place);
                up(&mut l, place);
            }
            if step % 5 > 0 {
                continue;
            }
            let f = l.p.frame();
            for (n, q) in f.body.px.iter().enumerate().filter(|(_, q)| q[3] > 200) {
                let x = (f.x + (n % f.body.w) as i32) as f32;
                assert!((-5.0..=w + 4.0).contains(&x), "{end}, {w} pixels: after {t:.1} s something {q:?} is at {x}, hand {hand}");
            }
        }
    }
}

/// Its ears are something to eat: whoever takes hold of one gets what they have come for.
#[test]
fn whoever_takes_hold_of_the_thing_need_not_wait() {
    for (way, place) in [("gym.ears", Vec2::new(0.50, 1.95)), ("gym.behind", Vec2::new(0.95, 0.62))] {
        let mut l = afternoon();
        l.p.play(by_name("balk", &format!("{way},gym")).unwrap(), 0.3);
        secs(&mut l, 0.8);
        down(&mut l, place);
        let took = until(&mut l, 1.0, way, |l| l.p.together() == Some(gym()));
        assert!(took <= 0.2, "{way}: {took} s");
    }
}

/// While it stands there and holds the thing, its belly keeps its colour: no rosy spots that come and go.
#[test]
fn its_belly_does_not_flicker() {
    let mut l = plays("sit");
    ready(&mut l);
    let rosy = |l: &mut Life| {
        let seen = picture(l);
        (0..45).map(|i| seen(0.08 * (i % 9) as f32 - 0.32, 0.36 + 0.05 * (i / 9) as f32)).map(|p| (p[0] - p[1]) as f32 / 45.0).sum::<f32>()
    };
    let all: Vec<f32> = (0..100).map(|_| {
        l.step(STEP);
        rosy(&mut l)
    }).collect();
    let (least, most) = all.iter().fold((f32::MAX, f32::MIN), |m, q| (m.0.min(*q), m.1.max(*q)));
    assert!(most - least < 1.2, "from {least} to {most}: {all:?}");
}

/// Ten! There the stick lies on its head, on the front edge of it, and all of that is to be seen in every picture: it does not get behind
/// its head, nor into it.
#[test]
fn on_its_head_all_of_the_stick_is_seen() {
    for end in ["rocket", "pancake", "flex"] {
        let mut l = ends_with(&format!("{end}+sit"));
        // It goes up there, past its face; and it stands there until it has something else to do.
        for i in 0..85 {
            l.step(STEP);
            let seen = picture(&mut l);
            // (Once it is past that, only what is above its eyes counts: the edges of its beak are as brown as the stick.)
            let from = if i < 12 { 70 } else { 155 };
            let there = (-70..=70).filter(|x| (from..=205).any(|y| wood(seen(0.01 * *x as f32, 0.01 * y as f32)))).count();
            assert!(there >= 138, "{end}, picture {i}: {there} of 141 columns");
        }
    }
}

/// What it says goes with what it does: only who dozes says that it is awake, only who sits speaks of that, and it does not explain why its
/// belly has dropped before that has.
#[test]
fn it_speaks_of_what_people_see() {
    let of = |occasion: &str| DEEDS[gym()].says.iter().find(|s| s.0 == occasion).unwrap_or_else(|| panic!("{occasion}")).1;
    for (slip, says, not) in [("hang", "gym.hang", "gym.sit"), ("sit", "gym.sit", "gym.hang")] {
        for _ in 0..4 {
            let mut l = plays(slip);
            ready(&mut l);
            l.forget();
            (0..4).for_each(|_| {
                lift(&mut l);
                secs(&mut l, 1.4);
            });
            assert!(words(&l, says) && !words(&l, not), "{slip}: {:?}", l.said);
        }
    }
    // Two, and then ten: that is what it has counted.
    assert!(of("gym.count").iter().all(|w| !w.contains('九') || w.starts_with('前')), "{:?}", of("gym.count"));
    for way in ["brags", "explains"] {
        let mut l = ends_with(&format!("flex+{way}"));
        l.forget();
        let mut dropped = false;
        until(&mut l, 20.0, "not a word", |l| {
            dropped |= l.p.pose().belly > 0.3;
            words(l, "gym.flex") || words(l, "gym.drop")
        });
        assert_eq!(dropped, way == "explains", "{:?}", l.said);
    }
}

/// A number is as red as that.
fn red([red, green, blue, all]: [i32; 4]) -> bool {
    all > 200 && red > 225 && (75..130).contains(&green) && blue < 95
}
/// All places in this part of the stage where a number is to be seen.
fn numbers(l: &mut Life, xs: std::ops::Range<i32>, ys: std::ops::Range<i32>) -> Vec<Vec2> {
    let seen = layer(l, true);
    let all = ys.step_by(2).flat_map(|y| xs.clone().step_by(2).map(move |x| 0.01 * Vec2::new(x as f32, y as f32)));
    all.filter(|q| red(seen(q.x, q.y))).collect()
}

/// Its tuft counts as well, with small numbers at its tip. There is never more than one number: nobody would know which of them is whose.
#[test]
fn it_shows_one_number_at_a_time() {
    // (It begins with that after two lifts, or after four. Then the large number is still there.)
    let mut soon = [0, 0];
    for k in 0..6 {
        let mut l = afternoon();
        l.go(0.7 * k as f64);
        l.p.play(by_name("do", "gym,pancake+tuft").unwrap(), 0.3);
        ready(&mut l);
        let (mut counted, mut lifts) = (0, 0);
        while counted == 0 {
            lift(&mut l);
            lifts += 1;
            for _ in 0..25 {
                secs(&mut l, 4.0 * STEP);
                let [large, small] = [numbers(&mut l, -170..-60, 130..215), numbers(&mut l, 25..70, 185..240)].map(|n| !n.is_empty());
                assert!(!(large && small), "two at once");
                counted += small as u32;
            }
        }
        assert!(counted > 9, "its tuft counts in {counted} pictures");
        soon[(lifts > 2) as usize] += 1;
    }
    assert!(soon.iter().all(|n| *n > 0), "{soon:?}");
}

/// Bent over to its heavy side, it does not have the number before its face; and what rises while it sits there and hums does not fly before
/// the cross.
#[test]
fn nothing_flies_before_its_face_or_its_cross() {
    let mut l = plays("pancake+sit");
    ready(&mut l);
    let mut sits = 0;
    while sits == 0 {
        lift(&mut l);
        // (Their pointer has gone, and the cross with it.)
        l.p.pointer(Pointer::Move(Vec2::ZERO));
        for _ in 0..240 {
            l.step(STEP);
            if words(&l, "gym.sit") {
                sits += 1;
                let seen = layer(&mut l, true);
                let there = (0..1600).filter(|i| seen(1.15 + 0.01 * (i % 40) as f32, 1.85 + 0.01 * (i / 40) as f32)[3] > 8).count();
                assert_eq!(there, 0, "picture {sits}: something is where its cross will be");
            }
        }
        assert!(l.p.pose().roll < 0.08, "it never sits down");
    }
    till_it_tips(&mut l, false);
    let mut read = 0;
    for _ in 0..90 {
        l.step(STEP);
        // Between the eye on that side and its brow.
        let eye = (l.p.where_is(Vec3::new(-0.338, 1.35, 0.60)) - l.p.spot) / l.p.unit() * Vec2::new(1.0, -1.0);
        let number = numbers(&mut l, -170..0, 115..215);
        assert!(number.iter().all(|q| q.distance(eye) > 0.15), "it is before its eye");
        read += !number.is_empty() as u32;
    }
    assert!(read > 30, "in {read} pictures");
}

/// On the narrowest telephone all of every number is on the screen, up to the longest: a "9.9" of which only the end is there is no joke.
#[test]
fn its_numbers_are_whole_on_a_telephone() {
    let mut l = afternoon();
    l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 360.0, h: 640.0, scale: 1.0 }];
    l.p.spot = Vec2::new(180.0, 560.0);
    l.p.come_home();
    l.go(1.0);
    l.p.play(by_name("do", "gym,pancake+sit").unwrap(), 0.3);
    ready(&mut l);
    let (mut read, mut tips) = (0, 0);
    for n in 0..30 * 60 {
        match n % 15 {
            0 if tips == 0 => down(&mut l, STICK),
            1 => up(&mut l, STICK),
            _ => {}
        }
        l.step(STEP);
        tips += (l.p.pose().roll > 0.08) as u32;
        if n % 6 == 0 {
            let edge = (2.0 - l.p.spot.x) / l.p.unit();
            let number = numbers(&mut l, -220..0, 115..215);
            assert!(number.iter().all(|q| q.x > edge), "after {n} pictures a part of the number is off the screen");
            read += !number.is_empty() as u32;
        }
        if tips > 90 {
            break;
        }
    }
    assert!(tips > 90 && read > 40, "it tips over for {tips} pictures, and {read} times a number is there");
}

/// The stick by itself is thin. A click right beside it is still for it, and not for the window behind, as soon as the pointer comes near;
/// and when that has gone again nothing is there.
#[test]
fn a_click_right_beside_the_thin_stick_is_ours() {
    let mut l = plays("pancake+sit");
    ready(&mut l);
    for _ in 0..6 {
        lift(&mut l);
        secs(&mut l, 0.5);
        if words(&l, "gym.sit") {
            l.forget();
            lift(&mut l);
            secs(&mut l, 0.5);
        }
    }
    until(&mut l, 2.0, "it does not lean over", |l| l.p.pose().roll > 0.08);
    secs(&mut l, 0.6);
    // There it stands out on the right, bare. (Further out hangs what is left of the thing that was stuck on it.)
    let x = 0.78;
    let edges = |l: &mut Life| {
        let seen = picture(l);
        let ys: Vec<f32> = (60..170).map(|y| 0.01 * y as f32).filter(|y| wood(seen(x, *y))).collect();
        [ys[0], ys[ys.len() - 1]]
    };
    let mid = edges(&mut l).iter().sum::<f32>() * 0.5;
    let near = on(&l, Vec2::new(x, mid));
    for (at, ours) in [(near, true), (near + Vec2::new(300.0, 0.0), false)] {
        l.p.pointer(Pointer::Move(at));
        secs(&mut l, 0.1);
        let [low, high] = edges(&mut l);
        let u = l.p.unit();
        for y in [low - 8.0 / u, high + 8.0 / u] {
            let p = on(&l, Vec2::new(x, y));
            assert_eq!(l.p.solid(p), ours, "at {y}, the stick from {low} to {high}");
        }
    }
    // Pressed there, it is held level.
    l.p.pointer(Pointer::Move(near));
    secs(&mut l, 0.1);
    let y = edges(&mut l)[1] + 8.0 / l.p.unit();
    down(&mut l, Vec2::new(x, y));
    until(&mut l, 0.5, "it is not held level", |l| l.p.pose().roll < 0.04);
}

/// Whatever it is at, up in the air, half asleep, on its side or with the stick on its head: a press on that is answered with a sound in the
/// very next picture.
#[test]
fn every_press_on_the_stick_is_answered_at_once() {
    let (mut presses, mut late) = (0, Vec::new());
    for (seed, with) in ["pancake+hang", "rocket+sit", "floats+tuft", "flex+count", "pancake+sit"].into_iter().enumerate() {
        let mut rng = gaga_core::util::Rng::new(seed as u64);
        let mut l = plays(with);
        secs(&mut l, 1.6);
        while l.p.together().is_some() {
            // Some click and click, some take their time, and some only look on.
            secs(&mut l, rng.range(0.08, 1.8) as f64);
            let x = rng.range(-0.85, 0.85);
            let seen = picture(&mut l);
            let ys: Vec<f32> = (20..260).map(|y| 0.01 * y as f32).filter(|y| wood(seen(x, *y))).collect();
            let Some(y) = ys.get(ys.len() / 2) else { continue };
            down(&mut l, Vec2::new(x, *y));
            if l.p.pinched() {
                // (That was something else as brown as that.)
                up(&mut l, Vec2::new(x, *y));
                continue;
            }
            let heard = l.cues;
            l.step(STEP);
            presses += 1;
            if l.cues == heard {
                late.push((with, l.now.unix as i64 % 100, x, *y));
            }
            up(&mut l, Vec2::new(x, *y));
        }
    }
    assert!(presses > 60 && late.is_empty(), "{} of {presses}: {late:?}", late.len());
}

/// They click four times a second until the right end is gone, and the left one pulls it over. `early`: while it is in the air as well.
fn till_it_tips(l: &mut Life, early: bool) {
    let start = l.now.unix;
    let mut last = start;
    while l.p.pose().roll < 0.10 {
        assert!(l.now.unix - start < 30.0, "the right end is not gone");
        let high = l.p.pose().at.y;
        if l.now.unix - last > 0.24 && (high == 0.0 || early && high > 0.08) {
            last = l.now.unix;
            down(l, STICK);
            up(l, STICK);
        }
        l.step(STEP);
    }
}

/// The last bite of the right end is taken in mid-air. Whoever has pressed once more by then has a hand on the stick when it tips over:
/// that is to be seen, and then it is held.
#[test]
fn a_press_that_comes_too_early_is_not_lost() {
    let mut l = plays("pancake+sit");
    ready(&mut l);
    till_it_tips(&mut l, true);
    let took = until(&mut l, 2.0, "nobody holds it", |l| l.p.pose().roll < 0.03);
    assert!(took < 1.0, "{took} s");
}

/// They have held it level once, and now they wait what comes of that: they do not have to wait long until it falls over.
#[test]
fn whoever_waits_soon_sees_it_fall_over() {
    let mut l = plays("pancake+sit");
    ready(&mut l);
    till_it_tips(&mut l, false);
    secs(&mut l, 0.8);
    let right = Vec2::new(0.9, 1.05);
    down(&mut l, right);
    up(&mut l, right);
    let took = until(&mut l, 8.0, "it does not fall over", |l| l.p.pose().roll > 1.0);
    assert!((2.5..4.6).contains(&took), "{took} s");
}

/// Its eyes go from one thing to the next, they do not jump there from one picture to the next: not even when it is as flat as it can be.
#[test]
fn its_eyes_do_not_jump() {
    let mut l = ends_with("pancake");
    let mut was = l.p.pose().face.look;
    for i in 0..480 {
        l.step(STEP);
        let now = l.p.pose().face.look;
        let far = (now[0] - was[0]).hypot(now[1] - was[1]);
        assert!(far < 0.42, "picture {i}: from {was:?} to {now:?}");
        was = now;
    }
}

/// People draw their window narrower while it is at it: it goes to where there is room, and nothing of it is cut off, nor its cross.
#[test]
fn it_goes_on_in_a_window_that_gets_narrower() {
    let mut l = afternoon();
    let desk = |w: f32| vec![Area { x: 0.0, y: 0.0, w, h: 740.0, scale: 1.0 }];
    l.p.areas = desk(1280.0);
    l.p.spot = Vec2::new(1000.0, 600.0);
    l.p.come_home();
    l.go(1.0);
    l.p.play(by_name("do", "gym,pancake+sit").unwrap(), 0.3);
    ready(&mut l);
    for w in [420.0, 340.0] {
        l.p.areas = desk(w);
        l.p.come_home();
        secs(&mut l, 1.5);
        let f = l.p.frame();
        let out = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 200).map(|(i, _)| f.x + (i % f.body.w) as i32).filter(|x| *x < 0 || *x >= w as i32).count();
        assert!(out == 0, "{w} wide: {out} pixels of it are cut off");
        assert!(l.p.cross().is_some_and(|c| c.x + 15.0 <= w), "{:?} of {w}", l.p.cross());
    }
}

/// Its cross goes like all the rest when it has been pressed: smaller and smaller, and not from one picture to the next.
#[test]
fn its_cross_does_not_vanish() {
    let mut l = plays("sit");
    ready(&mut l);
    let cross = l.p.cross().expect("a cross");
    l.p.pointer(Pointer::Move(cross));
    secs(&mut l, 0.5);
    // How many of its pixels are there: on both sides of its middle nothing else is.
    let there = |l: &mut Life| {
        let f = l.p.frame();
        let near = |i: usize| (Vec2::new((f.x + (i % f.body.w) as i32) as f32, (f.y + (i / f.body.w) as i32) as f32) - cross).length() < 24.0;
        f.body.px.iter().enumerate().filter(|(i, p)| p[3] > 100 && near(*i)).count()
    };
    let whole = there(&mut l);
    l.p.pointer(Pointer::Down(cross));
    l.p.pointer(Pointer::Up(cross));
    let mut all = vec![whole];
    for _ in 0..30 {
        l.step(STEP);
        all.push(there(&mut l));
    }
    assert!(whole > 300 && all[30] == 0, "{all:?}");
    let jump = all.windows(2).map(|w| w[0].abs_diff(w[1])).max().unwrap();
    assert!(jump < whole / 3, "{jump} pixels at once: {all:?}");
}
