//! What it does by itself, when, and what it keeps from doing: its first minutes with somebody new, going to bed, quiet
//! company, presents. The rules are in docs/design.md, chapters 2, 6, 7 and 9; each name says what is promised.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::glam::{vec3, Vec2};
use gaga_core::lines::{lines, Say};
use gaga_core::menu::{id, Item};
use gaga_core::mood::Band;
use gaga_core::pet::{Area, Ask, Pointer, World};
use gaga_core::pond::Trip;
use gaga_core::props::food;
use gaga_core::touch::Cursor;
use gaga_core::util::{Now, Rng};

/// The bigger things it takes up by itself (acts/big).
const BIG: &[&str] = gaga_core::acts::big::BAG;

fn count(l: &Life, what: &str) -> usize {
    l.did.iter().filter(|d| d.1 == what).count()
}
/// When it said something of this kind, and how often.
fn told(l: &Life, s: Say) -> Vec<f64> {
    l.said.iter().filter(|q| lines(s).iter().any(|w| w.0 == q.1)).map(|q| q.0).collect()
}
fn pinch(l: &mut Life) {
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of, it does {}", l.p.doing());
    l.go(0.25);
    l.p.pointer(Pointer::Up(q));
    l.go(0.25);
}
/// Out of the egg, just now.
fn born(l: &mut Life, seed: u64) {
    l.again(at(0, 15, 0), None);
    (l.p.memory.born, l.p.rng) = (0.0, Rng::new(seed));
    l.p.begin();
    while l.p.doing() == "egg" {
        l.step(0.25);
    }
    l.forget();
}

// ---- Not a sound

/// Nobody has touched it for a minute and a half, or not at all since the program started: whatever it does by itself, it
/// does without a sound. (Here the chicks come with their rope, and nobody has asked for them.)
#[test]
fn by_itself_it_does_not_make_a_sound() {
    let mut l = Life::new(at(0, 15, 0));
    let heard = |l: &mut Life| {
        l.cues = 0;
        l.p.play(acts::by_name("rope", "game").unwrap(), 0.0);
        l.go(4.0);
        l.cues
    };
    assert_eq!(heard(&mut l), 0, "the program has just started, and nobody has touched it yet");
    l.p.command(0);
    assert!(heard(&mut l) > 0, "somebody has just used its menu");
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(80.0);
    assert!(heard(&mut l) > 0, "that was less than a minute and a half ago");
    l.go(10.0);
    assert_eq!(heard(&mut l), 0, "a minute and a half ago somebody used its menu");
    // A finger on it, and it is heard at once, and for a while.
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.cues = 0;
    pinch(&mut l);
    assert!(l.cues > 0);
    assert!(heard(&mut l) > 0);
    // The computer slept: that was long ago.
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.now = l.now.later(3600.0);
    l.go(0.5);
    assert_eq!(heard(&mut l), 0, "an hour later");
    l.p.menu();
    assert!(heard(&mut l) > 0, "the menu is open");
}

// ---- The first minutes

/// Whoever has just met it gets to see something: a bigger thing within two minutes, a little walk within five.
#[test]
fn the_first_minutes_are_not_empty() {
    let mut l = Life::new(at(0, 15, 0));
    for seed in 0..12 {
        born(&mut l, seed);
        let start = l.now.unix;
        for i in 0..4 * 300 {
            // They move the mouse now and then.
            l.p.world = there((i % 48) as f32 / 4.0);
            l.step(0.25);
        }
        let first = |of: &[&str]| l.did.iter().find(|d| of.contains(&d.1)).map(|d| d.0 - start);
        let (big, walk) = (first(BIG), first(&["walk", "stroll"]));
        assert!(big.is_some_and(|t| t < 120.0), "{seed}: the first bigger thing after {big:?} s");
        assert!(walk.is_some_and(|t| t < 300.0), "{seed}: the first walk after {walk:?} s");
    }
}

/// People read its menu: it waits beside it, whatever it had in mind, and goes on with its day afterwards. A menu of which nobody says
/// that it is closed does not keep it for ever.
#[test]
fn it_begins_nothing_while_its_menu_is_open() {
    let mut l = Life::new(at(0, 15, 0));
    for seed in 0..8 {
        born(&mut l, seed);
        while l.p.doing() != "idle" {
            l.step(0.25);
        }
        l.p.menu();
        l.forget();
        l.go(110.0);
        assert!(l.did.iter().all(|d| d.1 == "idle"), "{seed}: {:?}", l.did);
        if seed % 2 == 0 {
            l.p.menu_closed();
        }
        l.go(180.0);
        assert!(l.did.iter().any(|d| d.1 != "idle"), "{seed}: it stands there for ever");
    }
}

/// Three hints, each once in its life: that it can be pinched, lifted, and that it has a menu.
#[test]
fn it_shows_once_how_it_is_played_with() {
    const HINTS: [Say; 3] = [Say::HintPinch, Say::HintLift, Say::HintMenu];
    let mut l = Life::new(at(0, 15, 0));
    for seed in 0..6 {
        born(&mut l, seed);
        l.go(600.0);
        let mut when: Vec<f64> = HINTS.iter().flat_map(|&s| told(&l, s)).collect();
        assert_eq!(when.len(), 3, "{seed}: {:?}", l.said);
        when.sort_by(f64::total_cmp);
        assert!(when.windows(2).all(|w| w[1] - w[0] >= 60.0), "{seed}: {when:?}");
        // Not again, on the next day either.
        for _ in 0..2 {
            l.restart(12.0 * HOUR);
            l.p.world = there(3.0);
            l.go(400.0);
            assert!(HINTS.iter().all(|&s| told(&l, s).is_empty()), "{seed}, on another day: {:?}", l.said);
        }
    }
}

#[test]
fn whoever_has_found_out_is_not_told() {
    let mut l = Life::new(at(0, 15, 0));
    let hints = |l: &mut Life, does: &dyn Fn(&mut Life)| {
        born(l, 1);
        does(l);
        l.go(600.0);
        [Say::HintPinch, Say::HintLift, Say::HintMenu].map(|s| told(l, s).len())
    };
    assert_eq!(hints(&mut l, &pinch), [0, 1, 1]);
    assert_eq!(hints(&mut l, &|l| {
        l.p.menu();
    }), [1, 1, 0]);
    // Lifted off the desktop: then it was pinched, too.
    assert_eq!(hints(&mut l, &|l| {
        let q = l.belly();
        l.p.pointer(Pointer::Down(q));
        for i in 1..=8 {
            l.p.pointer(Pointer::Move(q - Vec2::new(0.0, 40.0 * i as f32)));
            l.go(0.25);
        }
        assert_eq!(l.p.doing(), "carry");
        l.p.pointer(Pointer::Up(q - Vec2::new(0.0, 320.0)));
    }), [0, 0, 1]);
    // Nobody hears it, or they do not want to.
    for f in [(|l| l.p.settings.talk = false) as fn(&mut Life), |l| l.p.world.typing = true, |l| l.p.world.hush = true, |l| l.p.world.quiet = 200.0, |l| l.p.mood.set(30.0)] {
        assert_eq!(hints(&mut l, &f), [0, 0, 0]);
    }
}

/// Each hint comes once in its life, and so does its question: not while people have hidden it, and nobody can see it ask.
#[test]
fn hidden_it_keeps_its_words_for_later() {
    let mut l = Life::new(at(0, 15, 0));
    let hide = |l: &mut Life, yes: bool| {
        l.p.command(if yes { id::HIDE } else { id::SHOW });
        l.go(3.0);
        assert!(l.asked.contains(&if yes { Ask::Hide } else { Ask::Show }));
        l.p.hidden = yes;
        l.forget();
    };
    born(&mut l, 1);
    hide(&mut l, true);
    l.go(900.0);
    assert!(l.said.is_empty(), "nobody can see it, and it says {:?}", l.said);
    hide(&mut l, false);
    l.go(600.0);
    assert_eq!([Say::HintPinch, Say::HintLift, Say::HintMenu].map(|s| told(&l, s).len()), [1, 1, 1], "{:?}", l.said);
    // On the third day it has a question.
    l.again(at(0, 10, 0), None);
    (l.p.memory.born, l.p.memory.knows) = (at(-2, 22, 0).unix, 7);
    hide(&mut l, true);
    l.p.world = there(3.0);
    l.go(900.0);
    assert!(l.said.is_empty(), "{:?}", l.said);
    hide(&mut l, false);
    l.go(900.0);
    assert_eq!(told(&l, Say::AskAutostart).len(), 1, "{:?}", l.said);
}

/// Later on, something bigger comes every twelve to twenty minutes. (It ends what it does before; that may take a while.)
#[test]
fn a_bigger_thing_comes_every_quarter_of_an_hour() {
    let mut l = Life::new(at(0, 10, 0));
    let mut n = 0;
    for seed in 0..2 {
        l.again(at(0, 10, 0), None);
        (l.p.rng, l.p.world) = (Rng::new(seed), there(30.0));
        for _ in 0..5 * 12 {
            l.p.mood.set(65.0);
            l.go(300.0);
        }
        let when: Vec<f64> = l.did.iter().filter(|d| BIG.contains(&d.1)).map(|d| (d.0 - at(0, 10, 0).unix) / 60.0).collect();
        assert!((4.0..13.0).contains(&when[0]), "the first after {} minutes", when[0]);
        for w in when.windows(2) {
            assert!((12.0..27.0).contains(&(w[1] - w[0])), "after {:.0} minutes another one: {when:.0?}", w[1] - w[0]);
        }
        n += when.len();
    }
    assert!(n >= 26, "{n} in ten hours");
}

// ---- To bed

/// Its hour has come, and somebody is at the computer: it yawns three times, and waits until their hands rest for a
/// while. It neither drops its bed onto their work nor goes for a walk meanwhile.
#[test]
fn it_yawns_three_times_and_waits_for_a_quiet_moment() {
    let mut l = Life::new(at(0, 22, 26));
    for typing in [false, true] {
        l.again(at(0, 22, 26), None);
        l.p.world = World { typing, ..there(1.0) };
        l.go(239.0);
        // Whatever it does in the last second before, it is no yawn that will be counted.
        l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
        l.go(1.0);
        l.forget();
        l.go(100.0);
        assert_eq!(count(&l, "yawn"), 3, "typing {typing}: {:?}", l.did);
        l.go(8.0 * 60.0);
        assert!(!l.p.asleep(), "typing {typing}: they were busy, and it went to bed");
        assert!(!l.did.iter().any(|d| d.1 == "walk" || BIG.contains(&d.1)), "typing {typing}: {:?}", l.did);
        assert!(l.said.len() <= 1, "{:?}", l.said);
        l.p.world = there(18.0);
        l.go(1.0);
        assert!(!l.p.asleep());
        l.p.world = there(20.5);
        l.go(1.0);
        assert_eq!(l.p.doing(), "sleep");
        l.go(BED);
        assert!(l.p.asleep(), "typing {typing}: their hands rest, and it does {}", l.p.doing());
    }
    // Their hands do not rest at all. Half an hour is enough.
    l.again(at(0, 22, 26), None);
    l.p.world = World { typing: true, ..there(0.5) };
    l.go(33.5 * 60.0);
    assert!(!l.p.asleep());
    l.go(90.0);
    assert!(l.p.asleep(), "a minute after eleven it does {}", l.p.doing());
}

#[test]
fn it_goes_to_bed_without_ado_when_nobody_is_there_or_people_send_it() {
    let mut l = Life::new(at(0, 22, 29));
    // Nobody is there.
    l.p.world = there(400.0);
    l.go(62.0);
    assert_eq!(l.p.doing(), "sleep");
    l.go(BED);
    assert!(l.p.asleep(), "nobody is there, and it does {}", l.p.doing());
    // Sent to bed: in the night, for a nap, by the time machine.
    for (hour, minute, first, then) in [(23, 40, id::UP, id::BED), (15, 0, 0, id::BED), (15, 0, 0, id::EVENING)] {
        l.again(at(0, hour, minute), None);
        l.go(2.0);
        l.p.command(first);
        l.go(5.0);
        assert!(!l.p.asleep());
        l.p.command(then);
        l.go(1.0);
        assert_eq!(l.p.doing(), "sleep", "{hour}:{minute}, {then}");
        l.go(BED);
        assert!(l.p.asleep(), "{hour}:{minute}, {then}: it does {}", l.p.doing());
    }
    // Just out of the egg, late in the evening, it would stay up for half an hour with somebody it has only begun to know. But
    // whoever turns its clock on to the night wants to see its bed.
    for (minute, out, then) in [(1, 0.0, id::EVENING), (14, 20.0, id::EVENING), (20, 600.0, id::EVENING), (29, 60.0, id::EVENING), (40, 30.0, id::BED)] {
        l.again(at(0, 22, minute), None);
        l.p.memory.born = l.p.now.unix - out;
        l.go(5.0);
        assert!(!l.p.asleep());
        l.p.command(then);
        l.go(1.0);
        assert_eq!(l.p.doing(), "sleep", "22:{minute}, {out} s old, {then}");
        l.go(BED);
        assert!(l.p.asleep(), "22:{minute}, {out} s old, {then}: it does {}", l.p.doing());
        // And there it stays: it does not get up in the middle of the night.
        l.go(3600.0);
        assert!(l.p.asleep(), "22:{minute}, {out} s old, {then}: an hour later it does {}", l.p.doing());
    }
    // In the middle of a game it is not tired.
    l.again(at(0, 22, 29), None);
    l.p.command(id::ROPE);
    let spot = l.p.spot;
    for i in 0..4 * 100 {
        l.p.pointer(Pointer::Move(spot + Vec2::new((i % 7) as f32 * 3.0, -80.0)));
        l.step(0.25);
    }
    assert_eq!((l.p.doing(), count(&l, "yawn")), ("rope", 0));
}

/// Somebody has its menu open and thinks about it: no bed comes down on that, however still the mouse is.
#[test]
fn it_does_not_go_to_bed_while_its_menu_is_open() {
    let mut l = Life::new(at(0, 22, 29));
    l.p.world = there(3.0);
    l.go(300.0);
    assert!(count(&l, "yawn") >= 3, "{:?}", l.did);
    l.p.menu();
    for i in 0..4 * 100 {
        l.p.world = there(i as f32 / 4.0);
        l.step(0.25);
        assert_ne!(l.p.doing(), "sleep", "the menu is open, and after {} s its bed comes down", i / 4);
    }
    l.p.menu_closed();
    l.p.world = there(20.5);
    l.go(1.0);
    assert_eq!(l.p.doing(), "sleep", "{:?}", l.did);
    // They have gone, and left it open.
    l.again(at(0, 22, 29), None);
    l.p.world = there(3.0);
    l.go(300.0);
    l.p.menu();
    l.p.world = there(301.0);
    l.go(1.0);
    assert_eq!(l.p.doing(), "sleep", "{:?}", l.did);
}

/// Past its hour somebody holds it, or plays with it, for longer than it would have waited. When that is over it does not
/// drop its bed there and then: once more it waits for a quiet moment.
#[test]
fn after_a_long_game_it_waits_for_a_quiet_moment_again() {
    let mut l = Life::new(at(0, 22, 29));
    for held in [true, false] {
        l.again(at(0, 22, 29), None);
        l.p.world = there(3.0);
        l.go(300.0);
        assert!(count(&l, "yawn") >= 3, "{:?}", l.did);
        if held {
            let q = l.belly();
            assert!(l.p.pointer(Pointer::Down(q)));
            l.go(0.25);
            l.p.pointer(Pointer::Move(q - Vec2::new(300.0, 200.0)));
            l.go(2100.0);
            assert_eq!(l.p.doing(), "carry");
            l.p.pointer(Pointer::Up(q - Vec2::new(300.0, 200.0)));
        } else {
            while l.now.unix < at(0, 23, 6).unix {
                l.p.command(id::SIT);
                l.go(303.0);
            }
        }
        l.go(300.0);
        assert_ne!(l.p.doing(), "sleep", "held {held}: they are still at it, and there is its bed");
        l.p.world = there(20.5);
        l.go(10.0 + BED);
        assert!(l.p.asleep(), "held {held}: {:?}", l.did);
    }
}

/// Asleep it can still be fed and played with: it gets up first. It stays up for twenty minutes, and every kindness begins
/// them anew.
#[test]
fn asleep_it_gets_up_for_whatever_people_want_with_it() {
    let mut l = Life::new(at(0, 23, 40));
    for (minute, wake) in [(40, id::UP), (40, id::EAT), (40, id::ROPE), (40, id::CATCH), (40, id::DO), (40, id::SIT)].into_iter().filter(|w| offered(w.1)) {
        l.again(at(0, 23, minute), None);
        l.p.mood.set(30.0);
        l.go(2.0);
        assert!(l.p.asleep());
        let may: Vec<u32> = choices(&l.p.menu()).iter().map(|c| c.0).collect();
        assert!(may.contains(&wake), "asleep, and the menu has no {wake}: {may:?}");
        assert!(!may.contains(&id::BED));
        l.forget();
        l.p.command(wake);
        l.go(4.0);
        assert!(!l.p.asleep(), "{wake}: it sleeps on");
        let does = match wake { id::EAT => "feed", id::ROPE => "rope", id::CATCH => "catch", id::DO => "gym", id::SIT => "sit", _ => "hello" };
        assert!(l.did(does) || wake == id::UP, "{wake}: {:?}", l.did);
    }
    // A quarter of an hour later somebody pinches it.
    l.again(at(0, 23, 40), None);
    l.p.command(id::UP);
    l.p.world = there(30.0);
    l.go(900.0);
    pinch(&mut l);
    l.go(19.0 * 60.0);
    assert!(!l.p.asleep(), "pinched nineteen minutes ago, it is in bed: {:?}", l.did);
    // What it was just doing may first come to its end, and that takes it up to a minute.
    l.go(180.0);
    assert!(l.p.asleep(), "pinched twenty-two minutes ago, it does {}", l.p.doing());
    // Pinched in its sleep it sleeps on.
    l.go(60.0);
    let q = l.belly();
    l.p.pointer(Pointer::Down(q));
    l.go(0.25);
    l.p.pointer(Pointer::Up(q));
    l.go(20.0);
    assert!(l.p.asleep());
    // By day a nap is over then.
    l.again(at(0, 15, 0), None);
    l.p.command(id::BED);
    l.go(BED);
    assert!(l.p.asleep());
    l.p.command(id::EAT);
    l.go(5.0);
    assert!(l.did("feed") && !l.p.asleep());
    l.go(300.0);
    assert!(!l.p.asleep(), "it goes on with its nap");
}

// ---- Hours without a kind word

/// What people can see of it without opening its menu: it sits there with its feet in front of it, and its tuft hangs.
fn droops(l: &Life) -> bool {
    let p = l.p.pose();
    p.foot.iter().all(|f| f.pitch > 0.6) && p.tuft.length() > 0.2
}

/// In the time machine three hours go by at once, and nobody has cared for it in them. Whoever looks at it, and not at its
/// menu, sees within moments that it minds: it sits down, its tuft hangs, and so it stays for a while. However close
/// something cheerful had been before, for a good minute it takes up nothing of the kind.
#[test]
fn three_hours_alone_can_be_seen() {
    let mut l = Life::new(at(0, 15, 0));
    for seed in 0..60 {
        l.again(at(0, 15, 0), None);
        l.p.rng = Rng::new(seed);
        // It stands about, or is in the middle of some little thing; or of a bigger one.
        l.go(12.0 + (seed % 20) as f64 * 4.0);
        if seed >= 50 {
            l.p.play(acts::by_name("big", BIG[seed as usize % BIG.len()]).unwrap(), 0.0);
            l.go(3.0);
        }
        // Some have been in the best of moods.
        l.p.mood.set(if seed % 3 == 0 { 100.0 } else { 70.0 });
        l.p.command(id::HOURS);
        l.forget();
        let mut seen = 0;
        for i in 0..4 * 60 {
            l.step(0.25);
            seen += (i < 4 * 20 && droops(&l)) as usize;
        }
        assert!(seen >= 4 * 15, "{seed}: of the first twenty seconds it droops in {}, {:?}", seen / 4, l.did);
        assert!(l.did.iter().all(|d| matches!(d.1, "wilt" | "idle")) && l.said.is_empty(), "{seed}: {:?} {:?}", l.did, l.said);
        // Three hours more, and it is low: it sits by its rope, and does not get up for that in between.
        if seed % 3 == 1 {
            l.p.command(id::HOURS);
            l.go(2.0);
            assert_eq!((l.p.doing(), l.p.mood.band()), ("low", Band::Low), "{seed}: {:?}", l.did);
        }
    }
    // However deep it is in a game, or in a meal: the game is over then, and they see it there and then.
    for (i, what) in [id::ROPE, id::CATCH, id::EAT].into_iter().enumerate() {
        for secs in [0.5, 3.0, 5.0, 9.0] {
            l.again(at(0, 15, 0), None);
            l.p.rng = Rng::new(i as u64);
            l.go(3.0);
            l.p.mood.set(70.0);
            l.p.command(what);
            // (They skip a few times, and miss one; or they catch what falls.)
            let spot = l.p.spot;
            for n in 0..(secs * 60.0) as usize {
                if what == id::ROPE && n > 90 && n % 41 == 0 {
                    l.p.pointer(Pointer::Key);
                }
                l.p.pointer(Pointer::Move(spot + Vec2::new((n % 90) as f32 - 45.0, -120.0)));
                l.step(1.0 / 60.0);
            }
            assert!(l.p.busy(), "{what}, {secs} s: it does {}", l.p.doing());
            l.p.command(id::HOURS);
            l.go(0.25);
            assert_eq!((l.p.doing(), l.p.stage()), ("wilt", None), "{what}, {secs} s");
            l.go(3.0);
            assert!(droops(&l), "{what}, {secs} s: it does {}", l.p.doing());
        }
    }
    // Whoever has told it to take things easy has a duck that does not mind, in high spirits.
    l.again(at(0, 15, 0), None);
    // (The hand from that game is not left before its beak: it would bite.)
    l.p.pointer(Pointer::Move(Vec2::new(20.0, 20.0)));
    l.p.command(id::CLINGY);
    l.go(12.0);
    l.p.mood.set(100.0);
    l.p.command(id::HOURS);
    l.forget();
    l.go(20.0);
    assert!(l.p.mood.band() == Band::Happy && !l.did("wilt") && l.said.len() == 1, "{:?} {:?}", l.did, l.said);
}

/// How it looks in one picture: head raised (radians), tuft hanging, eyes open, the corners of its beak, where it looks
/// (up), and the air in it.
#[derive(Clone, Copy, Debug)]
struct Looks {
    head: f32,
    tuft: f32,
    eyes: f32,
    smile: f32,
    up: f32,
    air: f32,
}
/// So many seconds, thirty pictures in each.
fn watch(l: &mut Life, secs: f64) -> Vec<Looks> {
    (0..(secs * 30.0) as usize).map(|_| {
        l.step(1.0 / 30.0);
        let p = l.p.pose();
        Looks { head: p.head.x, tuft: p.tuft.length(), eyes: p.face.eye[0].upper.max(p.face.eye[1].upper), smile: p.face.smile, up: p.face.look[1], air: p.breath }
    }).collect()
}
fn mean(all: &[Looks], of: fn(&Looks) -> f32) -> f32 {
    all.iter().map(of).sum::<f32>() / all.len() as f32
}
/// What it comes back to whenever nothing is going on: of all values the one to which most others are close.
fn usual(all: &[Looks], of: fn(&Looks) -> f32) -> f32 {
    let close = |v: f32| all.iter().filter(|p| (of(p) - v).abs() < 0.03).count();
    all.iter().map(of).max_by_key(|v| close(*v)).unwrap()
}

/// On its egg, behind the edge of the screen, or with a sign for people in its wings it does not get up for that, nor does it
/// say anything. But whoever looks sees that the hours have not left it cold: its head sinks, its tuft goes soft, it heaves a
/// sigh, and looks up at them. A minute later it has pulled itself together; and a finger on it is enough at any time.
#[test]
fn where_it_has_to_stay_it_can_be_seen_too() {
    let mut l = Life::new(at(0, 15, 0));
    // So many seconds after it has begun with that.
    let when: [(&str, &[f64]); 3] = [("brood", &[1.0, 12.0, 20.0, 50.0, 400.0]), ("sign", &[2.0, 12.0, 36.0, 200.0]), ("edge", &[3.0, 11.0, 66.0])];
    for (what, after) in when {
        let begins = |l: &mut Life| {
            l.again(at(0, 15, 0), None);
            l.go(2.0);
            match what {
                "brood" => l.p.command(id::QUIET + 2),
                "sign" => l.p.command(id::SIGN),
                _ => {
                    l.p.spot.x = 1870.0;
                    l.p.come_home();
                    l.p.play(acts::by_name("edge", "right").unwrap(), 0.0);
                }
            }
        };
        begins(&mut l);
        l.go(20.0);
        let before = watch(&mut l, 60.0);
        let (well, open) = (usual(&before, |p| p.head), usual(&before, |p| p.eyes));
        for (after, touched) in after.iter().flat_map(|a| [(*a, false), (*a, true)]) {
            begins(&mut l);
            l.go(after);
            let told = format!("{what} {after} s, touched {touched}");
            l.p.command(id::HOURS);
            l.forget();
            // (It may still be in the middle of something.)
            let first = watch(&mut l, 32.0);
            // (Its beak is not to vanish behind the board.)
            let nod = if what == "sign" { 0.02 } else { 0.10 };
            let low: Vec<Looks> = first.iter().filter(|p| p.head < well - nod && p.tuft > 0.25 && p.smile < 0.0 && p.eyes < open - 0.2).copied().collect();
            assert!(low.len() > 30 * 10, "{told}: it is low in {} of 32 seconds, {well} {open}", low.len() / 30);
            let air = low.iter().map(|p| p.air).fold(f32::MIN, f32::max);
            assert!(air > mean(&low, |p| p.air) + 0.9, "{told}: no sigh, {air}");
            assert!(first.iter().any(|p| p.tuft > 0.25 && p.up > 0.2), "{told}: it does not look up at people");
            // (What it says and does while it settles down there is another matter.)
            let settled = after > 10.0;
            assert!(l.did.iter().all(|d| d.1 == what) && (l.said.is_empty() || !settled), "{told}: {:?} {:?}", l.did, l.said);
            if touched {
                pinch(&mut l);
                watch(&mut l, 2.0);
                assert!(watch(&mut l, 1.0).iter().all(|p| p.tuft < 0.1), "{told}: a finger on it does not help");
                continue;
            }
            assert!(l.cues == 0 || !settled, "{told}: it can be heard");
            l.go(40.0);
            let after = watch(&mut l, 20.0);
            // (In a low mood it does not hold it quite as high as before.)
            assert!(usual(&after, |p| p.head) > well - 0.08 && after.iter().all(|p| p.tuft < 0.25), "{told}: a minute later it still hangs its head");
            assert!(l.did.iter().all(|d| d.1 == what), "{told}: {:?}", l.did);
            assert!(what != "brood" || ticked(&mut l).as_deref() == Some("安静陪着，到 22:30"));
            // And that was that: it does not begin again when it is free to.
            l.forget();
            match what {
                "brood" => l.p.command(id::ENOUGH),
                "sign" => l.p.command(id::SIGN_DOWN),
                _ => l.p.command(id::SHOW),
            }
            l.go(150.0);
            assert!(!l.did("wilt"), "{told}: {:?}", l.did);
        }
    }
}

/// A finger on it, or something to eat, and it is well again at once; it does not go on with that afterwards. Back in the
/// present nothing of the kind has happened.
#[test]
fn a_touch_or_a_bite_and_it_is_well_again() {
    let mut l = Life::new(at(0, 15, 0));
    for what in ["a pinch", "a meal", "back to now"] {
        l.again(at(0, 15, 0), None);
        l.go(12.0);
        l.p.command(id::HOURS);
        l.go(10.0);
        assert!(droops(&l), "{:?}", l.did);
        match what {
            "a pinch" => pinch(&mut l),
            "a meal" => l.p.command(id::EAT),
            _ => l.p.command(id::NOW),
        }
        l.go(1.5);
        assert!(!droops(&l), "{what}: it still sits there, {:?}", l.did);
        assert!(what != "a meal" || l.p.doing() == "feed", "{:?}", l.did);
        l.forget();
        l.go(300.0);
        assert!(!l.did("wilt"), "{what}: {:?}", l.did);
    }
}

/// It is not made for the time machine. Somebody is there for hours and has no kind word for it: when its mood has come
/// down below 65 it shows them once, without a sound, and not while they write. Fed and forgotten again, it does so twice a
/// day at most, however often the program is started; and on the next day again.
#[test]
fn nobody_has_cared_for_hours_and_it_shows() {
    let mut l = Life::new(at(0, 9, 0));
    l.p.world = World { typing: true, ..there(1.0) };
    l.quick(3.5 * HOUR, 2.0);
    assert!((60.0..65.0).contains(&l.level()), "{}", l.level());
    assert!(!l.did("wilt"), "they write, and it begins to move: {:?}", l.did);
    l.p.world = there(20.0);
    l.forget();
    let after = (0..4 * 200).find(|_| {
        l.step(0.25);
        droops(&l)
    });
    assert!(after.is_some(), "at {:.1}: {:?}", l.level(), l.did);
    l.go(60.0);
    assert!(!droops(&l) && count(&l, "wilt") == 1 && l.cues == 0, "{:?}, {} sounds", l.did, l.cues);
    // From above 65 down again, four times.
    l.forget();
    for i in 0..4 {
        if i == 2 {
            l.restart(5.0);
        }
        l.p.mood.set(66.0);
        l.quick(0.6 * HOUR, 1.0);
        assert!(l.level() < 65.0);
        assert_eq!(count(&l, "wilt"), (i == 0) as usize, "{i}: {:?}", l.did);
        l.forget();
    }
    l.restart(at(1, 9, 0).unix - l.now.unix);
    l.p.mood.set(66.0);
    l.quick(3.0 * HOUR, 1.0);
    assert_eq!(count(&l, "wilt"), 1, "{:?}", l.did);
}

/// What its menu says of it is true then, too: between 50 and 65 it does not say how well it is. Not a word of blame.
#[test]
fn between_fifty_and_sixty_five_its_menu_does_not_say_that_all_is_well() {
    const WELL: [&str; 8] = [
        "挺好的，圆圆的", "没什么事，正好", "在发呆，快发完了", "很稳，四平八圆", "在想玉米，也可能没想", "桌面看着呢，没人偷",
        "心情和肚子一样圆", "稳稳的，没漏气",
    ];
    let mut l = Life::new(at(0, 9, 0));
    let mut says = |level: f32| {
        l.p.mood.set(70.0);
        l.p.mood.set(level);
        let mut all: Vec<String> = (0..40).map(|i| {
            l.p.now = at(0, 9, 15 * i);
            match &l.p.menu()[1] {
                Item::Do { text, .. } => text.clone(),
                _ => panic!("no line on how it feels"),
            }
        }).collect();
        all.sort();
        all.dedup();
        all
    };
    for level in [70.0, 65.0, 79.0] {
        assert!(says(level).iter().all(|t| WELL.contains(&&t[..])), "at {level}: {:?}", says(level));
    }
    let down = says(58.0);
    assert!((5..=6).contains(&down.len()), "{down:?}");
    for level in [64.9, 58.0, 50.5] {
        assert_eq!(says(level), down, "at {level}");
        assert!(down.iter().all(|t| !WELL.contains(&&t[..]) && !t.contains('你')), "at {level}: {down:?}");
    }
}

// ---- Leaving

/// A picture at sixty a second.
const PICTURE: f64 = 1.0 / 60.0;

/// It has lain in the rain for a while: three days, and nobody has cared for it.
fn rains(l: &mut Life) {
    l.again(at(0, 14, 0), None);
    l.p.command(id::DAYS);
    l.go(15.0);
    assert_eq!((l.p.doing(), l.level()), ("gloom", 0.0));
}
/// It has got up out of its puddle, just now, and means to go.
fn sets_out(l: &mut Life) {
    l.again(at(0, 14, 0), None);
    l.p.command(id::DAYS);
    while l.p.doing() != "leave" {
        l.step(0.25);
    }
}
/// Fingers close on it, wherever anything of it can still be reached.
fn grabs(l: &mut Life) -> Option<Vec2> {
    l.p.frame();
    let places = [(0.0, 0.8), (0.0, 1.3), (0.35, 1.0), (-0.35, 1.0), (0.4, 0.5), (-0.4, 0.5), (0.0, 1.7)];
    places.map(|(x, y)| l.p.where_is(vec3(x, y, 0.0))).into_iter().find(|q| l.p.pointer(Pointer::Down(*q)))
}

/// On its way out one touch keeps it here, up to the last moment: as long as anything of it is seen between the reeds,
/// fingers can reach it, and it stays. When nothing keeps it any more there is nothing to be touched either. It never
/// takes a kindness and goes all the same.
#[test]
fn whoever_can_still_reach_it_keeps_it_here() {
    let mut l = Life::new(monday());
    sets_out(&mut l);
    let goes = (0..3000_usize).find(|_| {
        l.step(PICTURE);
        l.p.gone().is_some()
    });
    let goes = goes.expect("it does not go");
    let mut last = [0; 2];
    // Every picture right before and after that moment, and some more on either side; a poke, and a hand that holds it for a while.
    for i in (goes - 120..goes + 90).filter(|i| i % 6 == 0 || i.abs_diff(goes) < 4) {
        for holds in [false, true] {
            sets_out(&mut l);
            (0..i).for_each(|_| l.step(PICTURE));
            let hand = grabs(&mut l);
            assert!(hand.is_some() || l.p.cursor() == Cursor::Arrow, "an open hand over reeds with nobody in them");
            if let Some(q) = hand {
                if holds {
                    l.go(1.5);
                }
                l.p.pointer(Pointer::Up(q));
                last[holds as usize] = i;
            }
            l.go(2.0);
            let level = l.level();
            l.go(60.0);
            let what = format!("{} pictures before it goes, {}: mood {level}", goes as i64 - i as i64, if holds { "held" } else { "poked" });
            if hand.is_some() {
                assert!(l.p.gone().is_none() && level > 9.0, "{what}, and it is {:?}", l.did);
            } else {
                assert!(l.p.gone().is_some() && level == 0.0, "{what}, and nobody could touch it: {:?}", l.did);
            }
        }
    }
    assert_eq!(last, [goes; 2], "it can be reached until it goes");
}

/// Where Windows would give it the mouse, that is, where there is anything to be seen: every ninth place, and so in every
/// ninth row.
fn solid(l: &mut Life) -> Vec<Vec2> {
    let f = l.p.frame();
    let (w, x, y) = (f.body.w, f.x as f32, f.y as f32);
    (0..f.body.px.len()).filter(|i| i % w % 9 == 4 && i / w % 9 == 4 && f.body.px[*i][3] > 0).map(|i| Vec2::new(x + (i % w) as f32, y + (i / w) as f32)).collect()
}
/// With the pointer there, is it an open hand?
fn opens(l: &mut Life, q: Vec2) -> bool {
    l.p.pointer(Pointer::Move(q));
    l.p.cursor() == Cursor::Open
}

/// On its way out there is more in the picture than the duck: its nest, its letter, the reeds. The hand opens over what it
/// can take hold of, and nowhere else: where a press does nothing there is a plain arrow.
#[test]
fn the_hand_opens_only_where_a_press_does_something() {
    let mut l = Life::new(monday());
    sets_out(&mut l);
    let goes = (0..3000_usize).find(|_| {
        l.step(PICTURE);
        l.p.gone().is_some()
    });
    let goes = goes.expect("it does not go");
    let mut idle = 0;
    // As it was so many pictures before it goes.
    let bring = |l: &mut Life, before: usize| {
        sets_out(l);
        (0..goes - before).for_each(|_| l.step(PICTURE));
    };
    for before in [600, 300, 120, 80, 40, 20, 4] {
        bring(&mut l, before);
        let (open, plain): (Vec<Vec2>, Vec<Vec2>) = solid(&mut l).into_iter().partition(|q| opens(&mut l, *q));
        idle += plain.len();
        assert!(!open.is_empty(), "{before} pictures before it goes nothing can be taken hold of");
        for q in plain {
            assert!(!l.p.pointer(Pointer::Down(q)), "{before} pictures before it goes: an arrow at {q}, and a press there does something");
        }
        for k in 0..12 {
            // (Every time it breathes a little differently.)
            bring(&mut l, before);
            l.p.frame();
            let q = open[open.len() * k / 12..].iter().copied().find(|q| opens(&mut l, *q)).expect("an open hand");
            assert!(l.p.pointer(Pointer::Down(q)), "{before} pictures before it goes: an open hand at {q}, and a press there does nothing");
        }
    }
    assert!(idle > 100, "the reeds are in {idle} places only: that proves nothing");
}

/// Once the reeds have closed behind it there is nobody in them for a while, and when it comes home they are up before it is
/// there. A click on them is for whatever lies behind: whoever shows the picture is told so (`bare`), and lets the mouse
/// through, just as long as not one place takes a press. It gets every other click.
#[test]
fn reeds_with_nobody_in_them_keep_no_click() {
    let mut l = Life::new(monday());
    // For so many seconds, picture by picture; returns for how many of them it was bare.
    let look = |l: &mut Life, secs: f64| {
        (0..(secs * 15.0) as usize).filter(|_| {
            l.step(1.0 / 15.0);
            let told = l.p.bare();
            let all: Vec<Vec2> = solid(l).into_iter().step_by(7).collect();
            if told {
                assert!(!all.iter().any(|q| l.p.pointer(Pointer::Down(*q))), "{}: a click that would do something goes through it", l.p.doing());
            } else {
                assert!(all.iter().any(|q| opens(l, *q)), "{}: none of {} places takes a press, and the click is lost", l.p.doing(), all.len());
            }
            told
        }).count() as f64 / 15.0
    };
    sets_out(&mut l);
    while l.p.gone().is_none() {
        l.step(0.1);
        assert_eq!(l.p.doing(), "leave");
    }
    let goes = look(&mut l, 4.0);
    assert_eq!(l.p.doing(), "away");
    l.p.memory.trip.as_mut().unwrap().until = l.now.unix;
    let comes = look(&mut l, 6.0);
    assert_eq!(l.p.doing(), "back");
    assert!((1.5..2.5).contains(&goes) && (0.2..2.5).contains(&comes), "{goes} seconds when it goes, {comes} when it comes");
    // Whatever else it does can be pressed.
    for (what, with) in [("idle", ""), ("egg", ""), ("bye", ""), ("sleep", ""), ("rope", "game"), ("catch", ""), ("feed", "corn"), ("edge", "right"), ("brood", ""), ("sign", ""), ("low", ""), ("gloom", "")] {
        l.p.play(acts::by_name(what, with).unwrap(), 0.0);
        for _ in 0..20 {
            l.go(0.5);
            assert!(!l.p.bare(), "{what} lets clicks through");
        }
    }
}

/// So many seconds, or until it has gone. The program around it hides it and shows it again whenever it asks for that.
fn until_it_goes(l: &mut Life, secs: f64) -> Option<f64> {
    let from = l.now.unix;
    while l.now.unix < from + secs {
        l.asked.clear();
        l.step(0.25);
        for a in &l.asked {
            match a {
                Ask::Hide => l.p.hidden = true,
                Ask::Show => l.p.hidden = false,
                _ => {}
            }
        }
        if l.p.gone().is_some() {
            return Some(l.now.unix - from);
        }
    }
    None
}

/// What people choose from its menu while it is on its way is a reason to stay, like a touch: whatever they want with it, and
/// however little comes of that. A game nobody plays, a word it holds up for them: when that is over it does not take up
/// its bundle again. To have its picture copied, or a setting changed, is nothing to stay for.
#[test]
fn whatever_people_want_with_it_keeps_it_here() {
    let mut l = Life::new(monday());
    sets_out(&mut l);
    let mut all: Vec<u32> = choices(&l.p.menu()).into_iter().map(|c| c.0).filter(|i| !(id::HOURS..=id::EVE).contains(i) && !(id::SMALL..=id::HALF).contains(i)).collect();
    // From the icon beside the clock; and from a menu that has been open since it was at the pond.
    all.extend([id::SHOW, id::CALL, id::SNACK, id::UP]);
    let mut kept = 0;
    // It packs, it walks, it steps between the reeds.
    for after in [1.0, 10.0, 15.5] {
        for &i in &all {
            let wants = matches!(i, id::BOOK | id::ALBUM | id::CURE | id::SHOW_OFF | id::BUY..id::PUT | id::SHOW | id::CALL | id::BED | id::UP | id::ANY | id::ROPE | id::CATCH | id::SIT | id::SNACK | id::EAT..=49 | id::QUIET..=id::ENOUGH | id::SIGN..=149 | id::DO..=179 | id::PLATE | id::NAME | id::KNOCK | id::GUESTS);
            if matches!(i, id::HIDE | id::QUIT) {
                continue;
            }
            sets_out(&mut l);
            l.go(after);
            l.p.command(i);
            let gone = until_it_goes(&mut l, if wants { 300.0 } else { 30.0 });
            assert_eq!(gone.is_none(), wants, "{i}, chosen after {after} s: its mood is {}, {:?}", l.level(), l.did);
            assert!(!wants || l.level() > 9.0, "{i}, chosen after {after} s: its mood is {}", l.level());
            kept += wants as usize;
        }
    }
    assert!(kept > 60, "only {kept} of them were tried");
}

/// Lying in the rain it takes heart from that as well.
#[test]
fn whatever_people_want_with_it_in_the_rain_is_a_kindness() {
    let mut l = Life::new(monday());
    for i in [id::ROPE, id::CATCH, id::DO, id::SIT, id::SIGN, id::SIGN + 6, id::QUIET, id::EAT].into_iter().filter(|i| offered(*i)) {
        rains(&mut l);
        l.p.command(i);
        assert_eq!(until_it_goes(&mut l, 300.0), None, "{i}: {:?}", l.did);
        assert!(l.level() > 9.0, "{i}: its mood is {}", l.level());
    }
}

/// The same with a meal it has not even tasted yet. They choose it, in the rain or when it is on its way, and put it away
/// before the first bite: whenever they call it back, it stays.
#[test]
fn a_meal_counts_from_the_moment_it_is_chosen() {
    let mut l = Life::new(monday());
    for food in 0..food::NAMES.len() as u32 {
        for on_its_way in [false, true] {
            for (after, long) in [(0.0, 3.0), (1.0, 600.0), (2.5, 3.0), (6.0, 600.0)] {
                rains(&mut l);
                if on_its_way {
                    sets_out(&mut l);
                    l.go(5.0);
                }
                assert_eq!(l.level(), 0.0);
                l.p.command(id::EAT + food);
                l.go(after);
                l.p.command(id::HIDE);
                assert_eq!(until_it_goes(&mut l, 2.0 + long), None);
                assert!(l.p.hidden);
                l.p.command(id::SHOW);
                let goes = until_it_goes(&mut l, 240.0);
                let what = format!("food {food}, on its way {on_its_way}, hidden {after} s later for {long} s");
                assert!(goes.is_none() && l.level() > 9.0, "{what}: its mood is {}, and it goes after {goes:?} s", l.level());
            }
        }
    }
}

/// And it is worth a meal, not more: from nothing to 18, or to 24 with what it likes best; also when it is offered twice
/// because they have put it away in between. Without any heart left it manages a single bite, and says thank you.
#[test]
fn a_meal_at_zero_is_worth_one_meal() {
    let mut l = Life::new(monday());
    for best in [false, true] {
        for again in [None, Some(5.0), Some(600.0)] {
            rains(&mut l);
            let likes = food::favourite(l.p.memory.born) as u32;
            let food = id::EAT + if best { likes } else { (likes + 1) % food::NAMES.len() as u32 };
            l.p.command(food);
            if let Some(long) = again {
                l.go(2.0);
                l.p.command(id::HIDE);
                assert_eq!(until_it_goes(&mut l, 2.0 + long), None);
                l.p.command(id::SHOW);
                l.go(3.0);
                l.p.command(food);
            }
            l.forget();
            l.go(25.0);
            let (worth, says) = if best { (24.5, Say::Favourite) } else { (18.5, Say::Rescued) };
            assert!((l.level() - worth).abs() < 0.8, "best {best}, offered again after {again:?} s: {}", l.level());
            assert_eq!((l.p.memory.meals, told(&l, says).len()), (1, 1), "best {best}, offered again after {again:?} s: {:?}", l.said);
        }
    }
}

/// Three days alone, chosen while it is hidden: it comes out, and is on its way as soon as if it had been there. So it is
/// when they put it away in the rain and call it back. Hidden it does not go: nobody would see it.
#[test]
fn hidden_and_called_back_it_does_not_wait_longer() {
    let mut l = Life::new(monday());
    // It is chosen, and nobody does anything.
    l.again(at(0, 14, 0), None);
    l.go(5.0);
    l.p.command(id::DAYS);
    let usual = until_it_goes(&mut l, 600.0).expect("it does not go");
    assert!((30.0..45.0).contains(&usual), "after {usual} s");
    for (hides, then) in [("before", 0.0), ("in the rain", 8.0), ("on its way", 26.0)] {
        for long in [3.0, 100.0, 500.0] {
            l.again(at(0, 14, 0), None);
            l.go(5.0);
            if hides != "before" {
                l.p.command(id::DAYS);
                assert_eq!(until_it_goes(&mut l, then), None);
            }
            l.p.command(id::HIDE);
            assert_eq!(until_it_goes(&mut l, 2.0 + long), None, "hidden {hides}, it goes behind their back");
            assert!(l.p.hidden);
            l.p.command(if hides == "before" { id::DAYS } else { id::SHOW });
            l.forget();
            let took = until_it_goes(&mut l, 600.0).expect("it does not go");
            assert!(took < 45.0, "hidden {hides} for {long} s, and it takes {took} s until it goes, not {usual}: {:?}", l.did);
        }
    }
    // Somebody who has watched a film meanwhile, or was not there, has only just come back.
    for (what, w) in [("a film", World { hush: true, ..there(1.0) }), ("nobody there", there(700.0))] {
        l.again(at(0, 14, 0), None);
        l.go(5.0);
        l.p.command(id::DAYS);
        l.go(8.0);
        l.p.world = w;
        l.go(60.0);
        l.p.world = there(1.0);
        let took = until_it_goes(&mut l, 600.0).expect("it does not go");
        assert!((180.0..260.0).contains(&took), "after {what} it takes {took} s");
    }
}

/// The buttons of the time machine can be pressed with a key as well; or a key has just closed a menu before they click. That
/// is not typing: it is on its way as soon as after a click. Whoever does type is left alone until a minute after that.
#[test]
fn a_key_for_a_button_is_not_typing() {
    let mut l = Life::new(monday());
    // For so long they are told to type; it goes so long after that.
    let mut goes = |typed: f64| {
        l.again(at(0, 14, 0), None);
        l.go(5.0);
        l.p.world = World { typing: typed > 0.0, ..there(0.5) };
        l.p.command(id::DAYS);
        l.go(typed);
        l.p.world = there(1.0);
        until_it_goes(&mut l, 600.0).expect("it does not go")
    };
    let click = goes(0.0);
    assert!((30.0..45.0).contains(&click), "after {click} s");
    let key = 2.0 + goes(2.0);
    assert!((key - click).abs() < 1.0, "after a click it takes {click} s, after a key {key} s");
    for typed in [4.0, 15.0, 50.0] {
        let took = goes(typed);
        assert!((60.0 + click - 21.0..60.0 + click - 19.0).contains(&took), "they have typed for {typed} s, and it goes {took} s after that");
    }
}

// ---- Sitting together

/// It has sat with them for so many seconds in all.
fn sat(l: &Life) -> f64 {
    let ends = l.did.iter().skip(1).map(|d| d.0).chain([l.now.unix]);
    l.did.iter().zip(ends).filter(|(d, _)| d.1 == "sit").map(|(d, end)| end - d.0).sum()
}
/// Picked up, carried a little way, and put down again.
fn lifts(l: &mut Life) {
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of, it does {}", l.p.doing());
    for i in 1..=8 {
        l.p.pointer(Pointer::Move(q - Vec2::new(12.0, 20.0) * i as f32));
        l.go(0.25);
    }
    assert_eq!(l.p.doing(), "carry");
    l.p.pointer(Pointer::Up(q - Vec2::new(96.0, 160.0)));
}

/// They have asked it to sit with them for five minutes, and pick it up in the middle of that: put down again it sits on, as
/// long as was left; also the second time. In the end it has sat with them for as long as they wanted, and says thank you if
/// they have helped it out of the rain.
#[test]
fn picked_up_and_put_down_it_sits_on() {
    let mut l = Life::new(at(0, 15, 0));
    for sad in [false, true] {
        for when in [&[1.0][..], &[100.0], &[285.0], &[40.0, 90.0], &[3.0, 3.0, 200.0]] {
            l.again(at(0, 15, 0), None);
            l.p.mood.set(if sad { 0.0 } else { 70.0 });
            l.go(4.0);
            l.p.command(id::SIT);
            l.forget();
            for secs in when {
                l.go(*secs);
                lifts(&mut l);
                l.go(4.0);
                assert_eq!(l.p.doing(), "sit", "sad {sad}, {when:?}: {:?}", l.did);
            }
            let from = l.now.unix;
            while l.p.doing() == "sit" && l.now.unix < from + 400.0 {
                l.step(0.25);
            }
            let (all, spent) = (sat(&l), if sad { 306.0 } else { 320.0 });
            assert!((spent - 3.0..spent + 14.0).contains(&all), "sad {sad}, {when:?}: it has sat for {all} s");
            assert_eq!(told(&l, Say::Rescued).len(), sad as usize, "sad {sad}, {when:?}: {:?}", l.said);
            assert!(told(&l, Say::Sitting).len() <= 3);
            l.forget();
            l.go(60.0);
            assert!(!l.did("sit"), "sad {sad}, {when:?}: it begins again, {:?}", l.did);
        }
    }
}

/// Unless they have chosen something else since, or turned its clock. Chosen anew it begins anew.
#[test]
fn it_sits_on_only_if_they_still_want_that() {
    let mut l = Life::new(at(0, 15, 0));
    for (then, in_hand) in [(id::EAT, false), (id::ROPE, true), (id::HOURS, false), (id::HOURS, true), (id::BED, false), (id::HIDE, true), (id::SIT, false)] {
        l.again(at(0, 15, 0), None);
        l.p.command(id::SIT);
        l.go(100.0);
        lifts(&mut l);
        if in_hand {
            // Once more, and they choose while they hold it.
            l.go(0.5);
            let q = l.belly();
            l.p.pointer(Pointer::Down(q));
            l.go(0.25);
            l.p.command(then);
            l.p.pointer(Pointer::Up(q));
        } else {
            l.go(0.5);
            l.p.command(then);
        }
        l.forget();
        l.go(600.0);
        if then == id::SIT {
            assert!((315.0..330.0).contains(&sat(&l)), "chosen anew it sits for {} s", sat(&l));
        } else {
            assert!(!l.did("sit"), "{then}, in their hand {in_hand}: {:?}", l.did);
        }
    }
}

// ---- Quiet company

fn ticked(l: &mut Life) -> Option<String> {
    l.p.menu().iter().find_map(|i| match i {
        Item::Do { id: id::ENOUGH, text, ticked: true, on: true } => Some(text.clone()),
        _ => None,
    })
}

/// It sits on its egg, and that is all it does. A finger on it is answered. Its mood stands still.
#[test]
fn quiet_company_is_quiet() {
    let mut l = Life::new(at(0, 15, 10));
    // It has every reason to do something else: people have just come back to it, in high spirits, on the third day.
    l.p.memory.born = at(-2, 12, 0).unix;
    l.p.mood.set(90.0);
    l.p.command(id::QUIET);
    // Until it has settled down on it.
    l.go(12.0);
    assert_eq!(l.p.doing(), "brood");
    assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 15:40"));
    let level = l.level();
    l.forget();
    for i in 0..4 * 60 * 20 {
        // They read, they type, they are away for a while and come back.
        let s = i as f32 / 4.0;
        l.p.world = if s < 300.0 { there(s % 40.0) } else if s < 1000.0 { there(s - 300.0) } else { World { typing: s % 60.0 < 30.0, ..there(0.5) } };
        l.step(0.25);
    }
    assert_eq!((l.did.len(), l.said.len(), l.cues), (1, 0, 0), "{:?} {:?}", l.did, l.said);
    assert_eq!(l.level(), level, "its mood was {level}");
    // Pinched.
    pinch(&mut l);
    assert!(l.cues > 0);
    l.go(20.0);
    assert_eq!(l.p.doing(), "brood", "{:?}", l.did);
    l.forget();
    l.go(60.0);
    assert_eq!((l.did.len(), l.said.len(), l.cues), (1, 0, 0), "{:?} {:?}", l.did, l.said);
    // Time is up: the egg opens, once. Then it is a duck like before.
    l.p.world = there(2.0);
    while l.now.unix < at(0, 15, 40).unix {
        l.step(0.25);
        assert_eq!(l.p.doing(), "brood");
    }
    l.go(30.0);
    assert!(l.p.doing() != "brood" && ticked(&mut l).is_none(), "{:?}", l.did);
    // It has kept nothing back all the while that would come out of it now.
    l.go(120.0);
    assert_eq!(count(&l, "brood"), 1);
    let egg = [Say::Brood, Say::BroodDone].iter().map(|&s| told(&l, s).len()).sum::<usize>();
    assert!(l.said.len() == egg && !l.did.iter().any(|d| BIG.contains(&d.1)), "{:?} {:?}", l.did, l.said);
}

/// The egg does not open before somebody who is not there, or before a film.
#[test]
fn the_egg_waits_for_somebody_to_see_it_open() {
    let mut l = Life::new(at(0, 15, 0));
    for (what, w) in [("nobody", there(900.0)), ("a film", World { hush: true, ..there(1.0) }), ("typing", World { typing: true, ..there(1.0) })] {
        l.again(at(0, 15, 0), None);
        l.p.command(id::QUIET + 1);
        l.go(5.0);
        l.p.world = w;
        l.go(4500.0);
        assert_eq!(l.p.doing(), "brood", "{what}: {:?}", l.did);
        l.p.world = there(1.0);
        l.go(30.0);
        assert!(l.p.doing() != "brood" && ticked(&mut l).is_none(), "{what}: {:?}", l.did);
    }
}

/// The time machine turns the clock past the end of it when it has only just brought its egg, and is still going round it or
/// sitting down: the egg opens all the same, as it does a little later. What the hours have done to it comes after that.
#[test]
fn an_egg_it_has_only_just_sat_down_on_opens_too() {
    let mut l = Life::new(at(0, 15, 0));
    for k in 1..=30 {
        let after = k as f64 * 0.5;
        l.again(at(0, 15, 0), None);
        l.p.command(id::QUIET + k % 2);
        l.go(after);
        assert_eq!(l.p.doing(), "brood");
        l.p.command(id::HOURS);
        l.forget();
        l.go(60.0);
        let (opens, up) = (told(&l, Say::BroodDone), l.did.iter().find(|d| d.1 != "brood").copied());
        let what = format!("{after} s after they have chosen it: {:?} {:?}", l.did, l.said);
        assert_eq!(opens.len(), 1, "no egg opens, {what}");
        assert!(up.is_some_and(|u| u.0 > opens[0]) && count(&l, "wilt") == 1 && count(&l, "brood") == 1, "{what}");
    }
}

/// Chosen again it is over at once.
#[test]
fn quiet_company_can_be_ended() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.command(id::QUIET + 2);
    l.go(60.0);
    assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 22:30"));
    l.p.command(id::ENOUGH);
    l.go(6.0);
    assert!(l.p.doing() != "brood" && ticked(&mut l).is_none());
    // Out of a menu that was opened while it was still sitting there.
    l.forget();
    l.p.command(id::ENOUGH);
    l.go(6.0);
    assert!(l.did("hello") || !l.asked.is_empty());
}

/// What people ask for in between it does, and sits down again. The program may be started anew meanwhile.
#[test]
fn quiet_company_outlives_what_comes_between() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.command(id::QUIET + 1);
    l.go(5.0);
    // The pointer is far from the stage: soon the chicks see that nobody wants to jump.
    l.p.pointer(Pointer::Move(Vec2::new(100.0, 100.0)));
    for (what, id, secs) in [("feed", id::EAT, 14.0), ("rope", id::ROPE, 80.0), ("sleep", id::BED, 2760.0)] {
        l.forget();
        l.p.command(id);
        l.go(secs);
        assert!(l.did(what), "{what}: {:?}", l.did);
        assert_eq!(l.p.doing(), "brood", "after {what}: {:?}", l.did);
    }
    // Pulled somewhere else it does not get up: it comes along with its egg, and stays there.
    let (q, was) = (l.belly(), l.p.spot);
    l.p.pointer(Pointer::Down(q));
    for i in 1..=8 {
        l.p.pointer(Pointer::Move(q - Vec2::new(40.0 * i as f32, 0.0)));
        l.go(0.25);
        assert_eq!(l.p.doing(), "brood");
    }
    l.p.pointer(Pointer::Lost);
    l.go(6.0);
    assert_eq!(l.p.doing(), "brood");
    assert!(was.x - l.p.spot.x > 150.0 && l.p.home == l.p.spot, "{was} {} {}", l.p.spot, l.p.home);
    l.restart(60.0);
    l.go(2.0);
    assert_eq!((l.p.doing(), l.did("hello")), ("brood", false));
    assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 16:00"));
    // Started again on another day it has forgotten it.
    l.restart(18.0 * HOUR);
    assert_eq!((l.p.doing(), ticked(&mut l)), ("hello", None));
}

/// At its hour it goes to bed all the same; woken at night it keeps company as long as people have asked for.
#[test]
fn quiet_company_ends_at_bedtime() {
    let mut l = Life::new(at(0, 22, 20));
    for there_is_somebody in [true, false] {
        l.again(at(0, 22, 20), None);
        l.p.command(id::QUIET + 1);
        l.go(5.0);
        assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 22:30"));
        l.p.world = there(if there_is_somebody { 25.0 } else { 700.0 });
        l.go(590.0);
        assert_eq!(l.p.doing(), "brood");
        l.forget();
        l.go(90.0);
        assert!(l.p.asleep(), "somebody there {there_is_somebody}: {:?}", l.did);
        assert_eq!(count(&l, "yawn"), if there_is_somebody { 3 } else { 0 }, "{:?}", l.did);
        // And in the morning it does not go on with it.
        l.forget();
        l.quick(11.0 * HOUR, 5.0);
        l.p.world = there(1.0);
        l.go(60.0);
        assert!(!l.p.asleep() && !l.did("brood"), "{:?}", l.did);
    }
    l.again(at(0, 23, 40), None);
    l.p.command(id::UP);
    l.go(5.0);
    l.p.command(id::QUIET);
    l.p.world = there(30.0);
    l.go(29.0 * 60.0);
    assert_eq!(l.p.doing(), "brood", "{:?}", l.did);
    l.go(180.0);
    assert!(l.p.asleep(), "{:?}", l.did);
}

/// Midnight is nothing to it: chosen at twenty to twelve for an hour, it is over at twenty to one.
#[test]
fn quiet_company_goes_on_after_midnight() {
    let mut l = Life::new(at(0, 23, 40));
    l.p.settings.bed = 60;
    l.go(1.0);
    l.p.command(id::QUIET + 1);
    l.go(5.0);
    assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 0:40"));
    l.go(3590.0);
    assert_eq!((l.p.doing(), ticked(&mut l).is_some()), ("brood", true), "{:?}", l.did);
    l.go(40.0);
    assert!(l.p.doing() != "brood" && ticked(&mut l).is_none(), "{:?}", l.did);
}

/// The computer sleeps, and with it a night goes by. That egg was yesterday's: what people get to see is a good morning.
#[test]
fn an_egg_does_not_outlive_the_night() {
    let mut l = Life::new(at(0, 17, 0));
    let wakes = |l: &mut Life, from: Now, id: u32, to: Now| {
        l.again(from, None);
        l.p.command(id);
        l.go(60.0);
        assert_eq!(l.p.doing(), "brood");
        l.now = to;
        l.p.world = there(0.5);
        l.forget();
        l.go(0.5);
        (l.p.doing(), l.did("hello"), ticked(l).is_some())
    };
    let (does, hello, on) = wakes(&mut l, at(0, 17, 0), id::QUIET + 2, at(1, 9, 0));
    assert!(does != "brood" && hello && !on, "next morning: {:?}", l.did);
    // On the same day it opens as soon as they are back; or it is not time yet.
    assert_eq!(wakes(&mut l, at(0, 15, 0), id::QUIET, at(0, 18, 0)), ("brood", false, false));
    assert_eq!(wakes(&mut l, at(0, 15, 0), id::QUIET + 2, at(0, 18, 0)), ("brood", false, true));
}

/// It has lost all heart, and somebody chooses it for company: that is a kindness.
#[test]
fn quiet_company_is_company() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(0.0);
    l.go(2.0);
    assert_eq!(l.p.doing(), "gloom");
    l.p.command(id::QUIET);
    l.go(10.0);
    assert_eq!(l.p.doing(), "brood");
    assert!(l.level() > 9.0, "{}", l.level());
    // The time machine: hours go by at once, the egg opens. Back in the present it sits on it as before.
    l.p.command(id::HOURS);
    l.go(30.0);
    assert_ne!(l.p.doing(), "brood");
    l.p.command(id::NOW);
    l.go(3.0);
    assert_eq!(l.p.doing(), "brood");
    assert_eq!(ticked(&mut l).as_deref(), Some("安静陪着，到 15:30"));
}

// ---- Presents, and one question

/// So many things it has brought by now. What it still holds in its wings is given here.
fn has(l: &mut Life) -> usize {
    let gift = l.p.memory.gift.take();
    l.p.memory.souvenirs.extend(gift);
    l.p.memory.souvenirs.len()
}

/// In high spirits, right after they have met for the first time that day, it has something for people: every fourth day
/// at most.
#[test]
fn in_high_spirits_it_brings_something_now_and_then() {
    let mut l = Life::new(at(0, 9, 0));
    let mut days = vec![];
    for day in 0..14 {
        let had = has(&mut l);
        l.p.mood.set(90.0);
        l.p.world = there(1.0);
        l.go(60.0);
        if has(&mut l) > had {
            days.push(day);
        }
        // Not a second time that day.
        let had = has(&mut l);
        l.quick(3.0 * HOUR, 2.0);
        assert_eq!(has(&mut l), had, "again on day {day}");
        l.restart(at(day + 1, 9, 0).unix - l.now.unix);
    }
    assert_eq!(days, [0, 4, 8, 12]);
    let kinds: std::collections::HashSet<u8> = l.p.memory.souvenirs.iter().copied().collect();
    assert_eq!(kinds.len(), 4, "the same twice, and it knows eight kinds");
    // Not when it is only content, not when they have been together for a while, and not on the day it was born.
    for (what, level, later) in [("content", 70.0, 90.0), ("born today", 90.0, 90.0)] {
        l.again(at(0, 9, 0), None);
        if what == "born today" {
            l.p.memory.born = at(0, 8, 0).unix;
        }
        l.p.mood.set(level);
        l.go(600.0);
        l.p.mood.set(later);
        l.go(120.0);
        assert_eq!(has(&mut l), 0, "{what}");
    }
}

/// It has found something on a day that is still to come: the clock was wrong then. That does not keep it from finding more.
#[test]
fn a_clock_that_was_wrong_costs_no_presents() {
    let mut l = Life::new(at(400, 9, 0));
    for started_again in [true, false] {
        l.again(at(400, 9, 0), None);
        l.p.mood.set(90.0);
        l.go(60.0);
        assert_eq!(has(&mut l), 1);
        if started_again {
            l.restart(-400.0 * 24.0 * HOUR);
        } else {
            l.now = at(0, 9, 0);
        }
        for day in 1..=4 {
            l.p.world = there(1.0);
            l.go(60.0);
            l.restart(at(day, 9, 0).unix - l.now.unix);
            l.p.mood.set(90.0);
        }
        assert_eq!(has(&mut l), 2, "started again {started_again}");
    }
}

/// On the third day it asks whether it may start with the computer, and never again.
#[test]
fn it_asks_once_whether_it_may_start_with_the_computer() {
    let mut l = Life::new(at(0, 10, 0));
    let asks = |l: &mut Life, day: i64, f: fn(&mut Life)| {
        l.again(at(day, 10, 0), None);
        // Late in the evening, two days before the Monday; people know what it can do.
        l.p.memory.born = at(-2, 22, 0).unix;
        l.p.memory.knows = 7;
        f(l);
        l.p.world = there(3.0);
        for i in 0..4 * 900 {
            l.step(0.25);
            if !told(l, Say::AskAutostart).is_empty() {
                return i;
            }
        }
        -1
    };
    assert!(asks(&mut l, -1, |_| {}) < 0, "on the second day");
    assert!(asks(&mut l, 0, |l| l.p.can_autostart = false) < 0, "a page cannot start with the computer");
    l.p.can_autostart = true;
    assert!(asks(&mut l, 0, |l| l.p.settings.autostart = true) < 0, "it does already");
    assert!(asks(&mut l, 0, |_| {}) >= 0, "on the third day");
    assert!(!l.p.settings.autostart);
    // Nobody answers. It does not ask again.
    for _ in 0..3 {
        l.restart(24.0 * HOUR);
        l.p.world = there(3.0);
        l.go(900.0);
        assert!(told(&l, Say::AskAutostart).is_empty());
    }
    // This time somebody presses the button under its words. It promises to come when that has worked out: the program
    // around it puts the setting right if it has not.
    for works in [true, false] {
        assert!(asks(&mut l, 5, |_| {}) >= 0, "not seen for some days, it asks then");
        l.go(1.0);
        l.p.frame();
        let (spot, unit) = (l.p.spot, l.p.unit());
        // (From above its curl on: what is lower belongs to the duck.)
        let button = (0..400).map(|i| spot + Vec2::new((i % 20) as f32 * 8.0 - 76.0, -2.3 * unit - (i / 20) as f32 * 5.0)).find(|q| l.p.solid(*q));
        assert!(l.p.pointer(Pointer::Down(button.expect("no bubble to press"))));
        l.asked.clear();
        for _ in 0..8 {
            l.step(0.25);
            if l.asked.contains(&Ask::Autostart(true)) && !works {
                l.p.settings.autostart = false;
            }
        }
        assert!(l.asked.contains(&Ask::Autostart(true)) && l.asked.contains(&Ask::Save), "{:?}", l.asked);
        assert_eq!((l.p.settings.autostart, told(&l, Say::AutostartYes).len()), (works, works as usize), "{:?}", l.said);
    }
}

// ---- Behind the edge of the screen

/// Somebody has put it at this edge, and it peeps out from there.
fn hides(l: &mut Life, now: Now, side: &str) {
    l.again(now, None);
    l.p.spot.x = if side == "left" { 50.0 } else { 1870.0 };
    l.p.come_home();
    l.p.play(acts::by_name("edge", side).unwrap(), 0.0);
    l.go(5.0);
    assert!(hidden(l, side), "{side}: it does {} at {}", l.p.doing(), l.p.spot);
    l.forget();
}
/// It is behind this edge now.
fn hidden(l: &Life, side: &str) -> bool {
    l.p.doing() == "edge" && l.p.keep(l.p.spot) != l.p.spot && (l.p.spot.x < 960.0) == (side == "left")
}
/// People are busy elsewhere again. After so many seconds it is behind this edge, if it is within a quarter of an hour.
fn hides_again(l: &mut Life, side: &str) -> Option<f64> {
    let from = l.now.unix;
    l.p.pointer(Pointer::Move(Vec2::new(960.0, 200.0)));
    (0..4 * 900).find(|_| {
        l.step(0.25);
        hidden(l, side)
    }).map(|_| l.now.unix - from)
}
/// Takes hold of it and puts it down there.
fn carry(l: &mut Life, to: Vec2) {
    let q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of, it does {}", l.p.doing());
    for i in 1..=30 {
        l.p.pointer(Pointer::Move(q.lerp(to, i as f32 / 30.0)));
        l.step(1.0 / 60.0);
    }
    l.go(1.5);
    assert_eq!(l.p.doing(), "carry");
    l.p.pointer(Pointer::Up(to));
    l.go(5.0);
}

/// There it stays: people who have been away for lunch, or have written all morning, find it where they have put it.
#[test]
fn where_people_have_hidden_it_there_it_stays() {
    let mut l = Life::new(at(0, 15, 0));
    hides(&mut l, at(0, 11, 0), "right");
    for quiet in [3.0, 2400.0, 1.0, 90.0, 700.0, 2.0] {
        l.p.world = there(quiet);
        l.go(120.0);
        assert!(l.did.iter().all(|d| d.1 == "edge"), "after {quiet} s without anybody: {:?}", l.did);
    }
}

/// To go to bed it comes out by itself, and it does not get there by magic.
#[test]
fn at_its_hour_it_jumps_out_of_hiding() {
    let mut l = Life::new(at(0, 15, 0));
    hides(&mut l, at(0, 22, 29), "right");
    l.p.world = there(30.0);
    let (mut last, mut worst, mut hidden) = (l.p.spot, (0.0f32, ""), 0.0);
    for _ in 0..180 * 60 {
        l.step(1.0 / 60.0);
        if l.p.spot.distance(last) > worst.0 {
            worst = (l.p.spot.distance(last), l.p.doing());
        }
        last = l.p.spot;
        if l.now.minutes() >= 22 * 60 + 30 && l.p.doing() == "edge" {
            hidden += 1.0 / 60.0;
        }
    }
    assert!(worst.0 < 12.0, "it moves {} pixels at once, as {}", worst.0, worst.1);
    assert!(hidden < 10.0, "it takes {hidden} s to come out");
    assert!(count(&l, "yawn") == 3 && l.p.asleep(), "{:?}", l.did);
}

/// A night, another start of the program, a meal, a game: whatever has come between, when nobody needs it any more it goes
/// back to where people have hidden it.
#[test]
fn it_goes_back_into_hiding() {
    let mut l = Life::new(at(0, 15, 0));
    for side in ["left", "right"] {
        for secs in [5.0, 18.0 * HOUR] {
            hides(&mut l, at(0, 15, 0), side);
            l.restart(secs);
            l.go(5.0);
            assert!(hidden(&l, side) && l.did.iter().all(|d| d.1 == "edge"), "{side}, started again after {secs} s: {:?}", l.did);
        }
        hides(&mut l, at(0, 22, 20), side);
        l.p.world = there(30.0);
        l.go(1200.0);
        assert!(l.p.asleep(), "{side}: {:?}", l.did);
        l.p.world = there(9000.0);
        l.quick(9.0 * HOUR, 5.0);
        l.p.world = there(1.0);
        let after = hides_again(&mut l, side);
        assert!(after.is_some_and(|t| (10.0..300.0).contains(&t)), "{side}, in the morning: after {after:?} s, {:?}", l.did);
    }
    for (i, (id, what)) in [(id::EAT, "feed"), (id::ROPE, "rope"), (id::DO, "gym"), (id::SIT, "sit"), (id::QUIET, "brood"), (id::BED, "sleep")].into_iter().filter(|w| offered(w.0)).enumerate() {
        let side = ["left", "right"][i % 2];
        hides(&mut l, at(0, 15, 0), side);
        l.p.command(id);
        l.go(5.0);
        assert!(l.p.doing() == what && !hidden(&l, side), "{what}: {:?}", l.did);
        while l.p.doing() == what {
            l.step(0.25);
        }
        let after = hides_again(&mut l, side);
        assert!(after.is_some_and(|t| (4.0..300.0).contains(&t)), "{side}, {what}: after {after:?} s, {:?}", l.did);
    }
    // The time machine: tomorrow it hides as well, and back in the present.
    hides(&mut l, at(0, 15, 0), "left");
    for id in [id::EVENING, id::MORNING, id::NOW] {
        l.p.command(id);
        l.go(3.0);
    }
    assert!(hides_again(&mut l, "left").is_some(), "{:?}", l.did);
}

/// Clicked, pulled out, called, or its bed carried off: then it stays out.
#[test]
fn out_of_hiding_it_stays_out() {
    let mut l = Life::new(at(0, 15, 0));
    let ways: [(&str, fn(&mut Life)); 4] = [
        ("clicked", |l| {
            let q = target(&mut l.p, DESK);
            assert!(l.p.pointer(Pointer::Down(q)));
            l.go(0.25);
            l.p.pointer(Pointer::Up(q));
        }),
        ("pulled out", |l| {
            let q = target(&mut l.p, DESK);
            assert!(l.p.pointer(Pointer::Down(q)));
            for i in 1..=60 {
                l.p.pointer(Pointer::Move(q - Vec2::new(12.0, 2.0) * i as f32));
                l.step(1.0 / 60.0);
            }
            assert_eq!(l.p.doing(), "carry");
            l.p.pointer(Pointer::Lost);
        }),
        ("called", |l| l.p.command(id::SHOW)),
        ("its bed is carried off", |l| {
            l.p.command(id::BED);
            l.go(BED);
            assert!(l.p.asleep());
            l.p.frame();
            // The foot of the bed, not the duck.
            let spot = l.p.spot;
            let q = (0..400).map(|i| spot + Vec2::new((i % 20) as f32 * 18.0 - 170.0, (i / 20) as f32 * 6.0 - 60.0)).find(|q| {
                let holds = l.p.pointer(Pointer::Down(*q));
                l.p.pointer(Pointer::Move(*q - Vec2::new(700.0, 0.0)));
                l.p.pointer(Pointer::Lost);
                holds && l.p.spot.x < 1500.0
            });
            assert!(q.is_some(), "it cannot be carried off");
            l.go(2760.0);
        }),
    ];
    for (what, f) in ways {
        hides(&mut l, at(0, 15, 0), "right");
        f(&mut l);
        l.p.pointer(Pointer::Move(Vec2::new(300.0, 300.0)));
        l.go(6.0);
        assert!(!hidden(&l, "right"), "{what}: it does not come out, {:?}", l.did);
        l.forget();
        l.go(900.0);
        assert!(!l.did("edge"), "{what}: {:?}", l.did);
        l.restart(60.0);
        l.go(5.0);
        assert!(!l.did("edge"), "{what}, started again: {:?}", l.did);
    }
}

/// The pointer comes to see it again and again: in the end it cannot hold back its laughter, and is out. Nobody has asked
/// it to come: when it has had its fun it slips back to where people have hidden it.
#[test]
fn betrayed_by_its_laughter_it_slips_back() {
    let mut l = Life::new(at(0, 15, 0));
    for side in ["right", "left"] {
        hides(&mut l, at(0, 15, 0), side);
        let near = Vec2::new(if side == "right" { 1880.0 } else { 40.0 }, l.p.spot.y - 1.1 * l.p.unit());
        let far = Vec2::new(960.0, near.y);
        // (Not every visit counts: it may still be getting back from the last one.)
        let visits = (1..=8).find(|_| {
            for i in 0..=30 {
                l.p.pointer(Pointer::Move(far.lerp(near, i as f32 / 30.0)));
                l.step(1.0 / 60.0);
            }
            l.go(2.0);
            l.p.pointer(Pointer::Move(far));
            l.go(4.0);
            !hidden(&l, side)
        });
        assert!(visits.is_some_and(|n| (3..6).contains(&n)), "{side}: out after {visits:?} visits, {:?}", l.did);
        let after = hides_again(&mut l, side);
        assert!(after.is_some_and(|t| (5.0..150.0).contains(&t)), "{side}: after {after:?} s, {:?}", l.did);
    }
}

/// Whatever people want with it while it hides, it jumps out first: nothing draws it back onto the screen by magic.
#[test]
fn it_jumps_out_of_hiding_for_whatever_people_want() {
    let mut l = Life::new(at(0, 15, 0));
    let all = [(id::EAT, "feed"), (id::ROPE, "rope"), (id::CATCH, "catch"), (id::DO, "gym"), (id::SIT, "sit"), (id::QUIET, "brood"), (id::BED, "sleep"), (id::SHOW, "hello"), (0, "gloom")];
    for (i, (id, what)) in all.into_iter().filter(|w| offered(w.0)).enumerate() {
        let side = ["left", "right"][i % 2];
        hides(&mut l, at(0, 15, 0), side);
        if id == 0 {
            l.p.mood.set(0.0);
        }
        l.p.command(id);
        let (mut last, mut began) = (l.p.spot, None);
        for frame in 1..=90 {
            l.step(1.0 / 60.0);
            let far = l.p.spot.distance(last);
            // (To where it has room to catch things it runs as fast as it can.)
            assert!(far < 16.0, "{what}: it moves {far} pixels at once, and does {}", l.p.doing());
            last = l.p.spot;
            if l.p.doing() != "edge" {
                assert!(l.p.keep(l.p.spot).distance(l.p.spot) < 1.0, "it does {} at {}", l.p.doing(), l.p.spot);
            }
            if l.p.doing() == what && began.is_none() {
                began = Some(frame);
            }
        }
        assert!(began.is_some_and(|f| f < 60), "{what}: after {began:?} pictures, {:?}", l.did);
    }
}

/// Past its hour people still need the place: it may hide until their hands rest, like it would stand there and wait.
#[test]
fn in_the_evening_it_can_still_be_hidden() {
    let mut l = Life::new(at(0, 15, 0));
    for late in [false, true] {
        if late {
            l.again(at(0, 22, 29), None);
            l.p.world = there(3.0);
            l.go(300.0);
            carry(&mut l, Vec2::new(1890.0, 860.0));
        } else {
            hides(&mut l, at(0, 22, 20), "right");
            l.p.world = there(3.0);
        }
        l.forget();
        l.go(1200.0);
        assert!(hidden(&l, "right") && l.did.len() == 1, "put there at night {late}: {:?}", l.did);
        l.p.world = there(20.5);
        l.go(45.0);
        assert!(l.p.asleep(), "put there at night {late}: {:?}", l.did);
        l.p.world = there(9000.0);
        l.quick(9.5 * HOUR, 5.0);
        l.p.world = there(1.0);
        assert!(hides_again(&mut l, "right").is_some(), "put there at night {late}: {:?}", l.did);
    }
    // Their hands do not rest at all: after half an hour it comes out all the same.
    hides(&mut l, at(0, 22, 29), "right");
    l.p.world = World { typing: true, ..there(0.5) };
    l.go(30.0 * 60.0);
    assert!(hidden(&l, "right"));
    l.go(120.0);
    assert!(l.p.asleep(), "{:?}", l.did);
}

/// A second screen stands beside the edge it hides behind: there is nothing to hide behind any more. It lives like any
/// other duck until that screen is gone.
#[test]
fn it_hides_only_where_there_is_an_edge() {
    let mut l = Life::new(at(0, 15, 0));
    hides(&mut l, at(0, 15, 0), "right");
    let screens = |l: &mut Life, all: Vec<Area>| {
        l.p.areas = all;
        l.p.come_home();
        l.forget();
    };
    screens(&mut l, vec![DESK, Area { x: 1920.0, ..DESK }]);
    l.go(1200.0);
    assert!(count(&l, "edge") <= 1 && l.did.len() < 80, "{:?}", l.did);
    let kept = l.p.save();
    screens(&mut l, vec![DESK]);
    assert!(hides_again(&mut l, "right").is_some(), "{:?}", l.did);
    // The same when the program starts.
    l.again(at(0, 16, 0), Some(&kept));
    screens(&mut l, vec![Area { x: -1920.0, ..DESK }, DESK, Area { x: 1920.0, ..DESK }]);
    l.go(300.0);
    assert!(!hidden(&l, "right") && l.did.len() < 40, "{:?}", l.did);
}

// ---- The night the year turns

/// The first day of January is a Friday, seventeen days before the Monday.
const MIDNIGHT: i64 = -17;
/// Ten minutes before that.
fn eve(l: &mut Life, bed: u32, w: World) {
    l.again(at(MIDNIGHT - 1, 23, 50), None);
    (l.p.memory.born, l.p.memory.knows) = (at(-60, 12, 0).unix, u8::MAX);
    l.p.settings.bed = bed;
    l.p.world = w;
    l.p.begin();
    l.forget();
}
/// So many seconds after midnight it has said that it is.
fn midnight(l: &Life) -> Vec<f64> {
    told(l, Say::Midnight).iter().map(|t| t - at(MIDNIGHT, 0, 0).unix).collect()
}

/// At midnight they have it in their hands, play with it, type, or watch fireworks on the whole screen: it says it as soon
/// as they have a moment, if that is soon.
#[test]
fn the_new_year_waits_until_they_have_a_moment() {
    let mut l = Life::new(at(0, 15, 0));
    let until = |l: &mut Life, hour: i64, minute: i64| while l.now.unix < at(MIDNIGHT, hour, minute).unix {
        l.step(0.25);
    };
    let hold = |l: &mut Life| {
        let q = l.belly();
        assert!(l.p.pointer(Pointer::Down(q)));
        l.go(0.25);
        l.p.pointer(Pointer::Move(q - Vec2::new(300.0, 200.0)));
    };
    for (what, over) in [("held", 6), ("a game", 7), ("typing", 9), ("full screen", 9)] {
        eve(&mut l, 60, there(3.0));
        until(&mut l, 0, -1);
        match what {
            "held" => hold(&mut l),
            "typing" => l.p.world.typing = true,
            "full screen" => l.p.world.hush = true,
            _ => {}
        }
        while l.now.unix < at(MIDNIGHT, 0, over).unix {
            if what == "a game" && l.p.doing() != "sit" {
                l.p.command(id::SIT);
            }
            l.step(0.25);
        }
        assert!(midnight(&l).is_empty(), "{what}: {:?}", l.said);
        l.p.pointer(Pointer::Lost);
        l.p.world = there(3.0);
        l.go(330.0);
        let after = 60.0 * over as f64;
        assert!(matches!(midnight(&l)[..], [t] if (after..after + 320.0).contains(&t)), "{what}: {:?}", l.said);
        // Once a year.
        l.go(900.0);
        assert_eq!(midnight(&l).len(), 1, "{what}: {:?}", l.said);
    }
    // It is long past midnight; or it has gone to bed meanwhile.
    eve(&mut l, 60, there(3.0));
    until(&mut l, 0, -1);
    hold(&mut l);
    until(&mut l, 0, 20);
    l.p.pointer(Pointer::Lost);
    l.go(900.0);
    assert!(midnight(&l).is_empty(), "{:?}", l.said);
    eve(&mut l, 22 * 60 + 30, World { typing: true, ..there(1.0) });
    until(&mut l, 0, 7);
    l.p.world = there(1.0);
    l.go(900.0);
    assert!(l.p.asleep() && midnight(&l).is_empty() && count(&l, "sleep") == 1, "{:?} {:?}", l.did, l.said);
    // It is on its way home from the pond: it says so if it is here in time.
    for back in [2, 40] {
        eve(&mut l, 60, there(3.0));
        l.p.memory.trip = Some(Trip { until: at(MIDNIGHT, 0, back).unix, ..Trip::new(l.now.unix - 600.0, false) });
        until(&mut l, 0, back);
        assert!(midnight(&l).is_empty() && matches!(l.p.doing(), "away" | "back"), "{:?} {:?}", l.did, l.said);
        l.go(600.0);
        assert!(l.p.gone().is_none() && midnight(&l).len() == (back < 5) as usize, "back at 0:{back}: {:?} {:?}", l.did, l.said);
    }
}

/// Once a year it is awake at midnight and says so, if somebody is there; it gets up for that, and goes back to bed.
#[test]
fn it_is_there_when_the_year_turns() {
    let mut l = Life::new(at(0, 15, 0));
    let (begin, secs) = (eve, midnight);
    // It has been in bed for more than an hour.
    begin(&mut l, 22 * 60 + 30, there(30.0));
    assert_eq!((l.now.month, l.now.day, l.p.asleep()), (12, 31, true));
    l.go(599.0);
    assert!(l.p.asleep() && l.said.is_empty(), "{:?} {:?}", l.did, l.said);
    l.go(120.0);
    assert!(matches!(secs(&l)[..], [t] if (0.0..30.0).contains(&t)), "{:?}", l.said);
    assert!(!l.p.asleep());
    l.go(1800.0);
    assert!(l.p.asleep() && secs(&l).len() == 1, "{:?} {:?}", l.did, l.said);
    // It will wish them a happy new year in the morning: this was not its greeting.
    assert_ne!(l.p.memory.greeted, l.p.now.date());
    // Still up. First the last page comes off its calendar, and it speaks when it sees the new one (tests/year.rs).
    begin(&mut l, 60, there(3.0));
    l.go(900.0);
    assert!(matches!(secs(&l)[..], [t] if (0.0..8.0).contains(&t)), "{:?}", l.said);
    // Somebody writes to all their friends. It waits until they have finished.
    begin(&mut l, 60, World { quiet: 0.0, typing: true, hush: false });
    l.go(720.0);
    assert!(secs(&l).is_empty(), "{:?}", l.said);
    l.p.world.typing = false;
    l.go(10.0);
    assert_eq!(secs(&l).len(), 1, "{:?}", l.said);
    // Nobody is there; they watch the fireworks in full screen; it is not to speak; quiet company; it has lost all heart.
    let not: [(&str, f32, fn(&mut Life)); 5] = [
        ("nobody", 3000.0, |_| {}),
        ("full screen", 30.0, |l| l.p.world.hush = true),
        ("not to speak", 30.0, |l| l.p.settings.talk = false),
        ("quiet company", 30.0, |l| l.p.command(id::QUIET + 1)),
        ("no heart", 30.0, |l| {
            l.p.settings.bed = 60;
            l.p.mood.set(0.0);
        }),
    ];
    for (what, quiet, f) in not {
        begin(&mut l, 22 * 60 + 30, there(quiet));
        f(&mut l);
        l.go(1200.0);
        assert!(secs(&l).is_empty(), "{what}: {:?}", l.said);
        assert!(what == "quiet company" || what == "no heart" || !l.did("idle"), "{what}: it gets up, {:?}", l.did);
    }
    // Any other night it sleeps.
    l.again(at(3, 23, 50), None);
    l.p.world = there(30.0);
    l.forget();
    l.go(1200.0);
    assert!(l.p.asleep() && l.did.len() == 1 && l.said.is_empty(), "{:?} {:?}", l.did, l.said);
}

// ---- What the menu says, and what the diary counts

#[test]
fn the_first_line_of_the_menu_changes() {
    let mut l = Life::new(at(0, 10, 0));
    for (level, band) in [(90.0, Band::Happy), (65.0, Band::Calm), (35.0, Band::Low), (10.0, Band::Sad), (0.0, Band::Gloom)] {
        let mut seen = std::collections::HashSet::new();
        for quarter in 0..12 {
            l.again(at(0, 10, quarter * 15), None);
            l.p.mood.set(level);
            l.go(1.0);
            assert_eq!(l.p.mood.band(), band);
            let Item::Do { text, .. } = l.p.menu().remove(1) else { panic!() };
            assert!(l.p.how().ends_with(&text), "the icon says {:?}, the menu {text:?}", l.p.how());
            seen.insert(text);
        }
        assert!(seen.len() >= 5, "{band:?}: {seen:?}");
    }
    // What it is doing comes first.
    l.again(at(0, 10, 0), None);
    l.p.command(id::QUIET);
    l.go(3.0);
    assert!(l.p.how().contains('蛋'), "{}", l.p.how());
}

/// Its days end at five in the morning: at one at night it still counts yesterday's pinches.
#[test]
fn it_counts_the_pinches_of_a_day() {
    let mut l = Life::new(at(0, 22, 0));
    for _ in 0..3 {
        pinch(&mut l);
    }
    l.now = at(1, 0, 30);
    pinch(&mut l);
    pinch(&mut l);
    assert_eq!(l.p.memory.pinched(l.p.now), 5);
    l.restart(8.0 * HOUR);
    assert_eq!(l.p.memory.pinched(l.p.now), 0);
    l.p.world = there(1.0);
    l.go(2.0);
    pinch(&mut l);
    assert_eq!(l.p.memory.pinched(l.p.now), 1);
    // Tomorrow in the time machine is today.
    l.p.command(id::EVENING);
    l.p.command(id::MORNING);
    l.go(1.0);
    pinch(&mut l);
    pinch(&mut l);
    let kept = l.p.save();
    l.p.command(id::NOW);
    l.go(1.0);
    assert_eq!(l.p.memory.pinched(l.p.now), 3);
    l.again(l.now, Some(&kept));
    assert_eq!(l.p.memory.pinched(l.p.now), 3);
}
