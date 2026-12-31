//! Somebody comes to see it (acts/visit/): each visit comes to its end, whenever it is stopped nothing of it stays,
//! and nothing but a line in its book, a present and a slip comes of it.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::grow::Stage;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pointer};
use gaga_core::town::card::{self, Card, Paper};
use gaga_core::town::Mail;
use gaga_core::util::Rng;

const FRAME: f64 = 1.0 / 30.0;

fn friend() -> Card {
    Card { species: 1, name: [12, 40], wear: 2, stage: Stage::Grown, temper: 1, can: 31, door: 123_456, visit: 77 }
}
fn life() -> Life {
    let mut l = Life::new(monday());
    l.p.world.quiet = 60.0;
    l
}
fn begins(l: &mut Life, with: &str) {
    l.p.play(acts::by_name("visit", with).unwrap_or_else(|| panic!("{with}")), 0.0);
}
/// So many seconds until it is over.
fn ends(l: &mut Life, what: &str) -> f64 {
    for i in 0..3600 {
        if l.p.doing() != "visit" {
            return i as f64 * FRAME;
        }
        l.step(FRAME);
        if i % 40 == 0 {
            l.p.frame();
        }
    }
    panic!("{what} does not end");
}
/// What it keeps, without its clock and its mood: only what a visit may change.
fn kept(l: &Life) -> Vec<String> {
    let clock = ["x.town ", "x.guest", "own", "level", "mood", "seen", "now", "last", "since", "grow.day "];
    l.p.save().lines().filter(|q| !clock.iter().any(|c| q.starts_with(c))).map(String::from).collect()
}
fn presents(l: &Life) -> Vec<String> {
    l.p.save().lines().filter(|q| q.starts_with("own")).map(String::from).collect()
}

#[test]
fn every_visit_comes_to_its_end() {
    for with in ["mirror", "back", "corn", "", "mirror+corn:fluff", "back+corn:lanky", "peek+corn:box", "inside:box2", "corn:box3", "peek:cat", "corn:robot", "inside:unheard"] {
        let mut l = life();
        let (home, before, own) = (l.p.spot, kept(&l), presents(&l).len());
        begins(&mut l, with);
        let took = ends(&mut l, with);
        assert!((18.0..75.0).contains(&took), "{with}: {took} s");
        assert!(l.p.guest.is_none() && l.p.spot.distance(home) < 1.5, "{with}: it stands at {}, not at {home}", l.p.spot);
        assert_eq!(l.p.memory.town.guests.len(), 1, "{with}");
        assert_eq!(presents(&l).len(), own + 1, "{with}");
        assert_eq!(kept(&l), before, "{with}");
        // A neighbour has no door in the reeds: nothing is written to it.
        assert_eq!(l.p.slip.is_some(), !with.contains("box"), "{with}");
        if let Some(s) = l.p.slip {
            assert_eq!((s.to, s.visit, s.species), (123_456, 77, 1), "{with}");
            assert!((s.did[0] > 0) == !with.is_empty() && s.did[3] == 0, "{with}: {:?}", s.did);
        }
        assert!(l.said.len() >= 3, "{with}: {:?}", l.said);
    }
}

/// People send it home, by the menu or by the cross, or something else begins: in a moment there is nobody, and nothing is counted twice.
#[test]
fn whenever_it_is_stopped_nothing_of_it_stays() {
    for with in ["mirror", "corn:box2"] {
        for (i, at) in (0..14).map(|i| (i, 0.4 + 2.9 * i as f64)) {
            let what = format!("{with}, way {} after {at} s", i % 4);
            let mut l = life();
            let (home, had) = (l.p.spot, presents(&l).len());
            begins(&mut l, with);
            l.quick(at, FRAME);
            let was = l.p.doing() == "visit";
            match i % 4 {
                0 => l.p.command(id::HOME),
                1 => {
                    if let Some(c) = l.p.cross() {
                        l.p.pointer(Pointer::Down(c));
                        l.step(FRAME);
                        l.p.pointer(Pointer::Up(c));
                    }
                }
                2 => l.p.play(acts::by_name("yawn", "").or_else(|| acts::by_name("idle", "")).unwrap(), 0.2),
                _ => l.p.world.hush = true,
            }
            if i % 4 < 2 && was {
                let took = ends(&mut l, &what);
                assert!(took < 9.0, "{what}: {took} s");
            }
            l.quick(1.0, FRAME);
            assert!(l.p.guest.is_none() && l.p.doing() != "visit", "{what}");
            let (n, own) = (l.p.memory.town.guests.len(), presents(&l).len() - had);
            assert!(n <= 1 && n == own && l.p.slip.is_some() == (n == 1 && with == "mirror"), "{what}: {n} lines, {own} presents, {:?}", l.p.slip);
            l.p.world.hush = false;
            assert!(l.p.spot.distance(home) < 0.8 * l.p.unit(), "{what}");
            sane(&l, &what);
        }
    }
}

/// On a telephone, in both corners: neither of them stands outside of the picture, and the host is back where it was.
#[test]
fn both_are_in_the_picture() {
    for with in ["back", "corn:lanky", "peek:box3"] {
        for x in [0.0, 195.0, 390.0] {
            let mut l = life();
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 390.0, h: 844.0, scale: 1.0 }];
            (l.p.spot, l.p.home) = (Vec2::new(x, 800.0), Vec2::new(x, 800.0));
            l.p.come_home();
            let home = l.p.spot;
            begins(&mut l, with);
            l.quick(8.0, FRAME);
            for _ in 0..12 {
                l.quick(1.0, FRAME);
                let f = l.p.frame();
                for px in [0, f.body.w - 1] {
                    let seen = (0..f.body.h).any(|y| f.body.px[y * f.body.w + px][3] > 200);
                    let at = f.x + px as i32;
                    assert!(!seen || at > 0 && at < 389, "{with} from {x}: it is cut off at {at}");
                }
            }
            ends(&mut l, with);
            assert!(l.p.spot.distance(home) < 1.5, "{with} from {x}: {} is not {home}", l.p.spot);
        }
    }
}

/// With a card in the post: it is let in; a second one, and one whose door is shut, are not.
#[test]
fn a_card_brings_a_guest() {
    let mut l = life();
    l.quick(1.0, 0.1);
    let link = card::link(&Paper::Card(friend()));
    l.p.memory.town.shuts(friend().door);
    assert_eq!((l.p.mail(&link), l.p.doing() == "visit"), (Mail::Shut, false));
    l.p.memory.town.shut.clear();
    assert_eq!((l.p.mail(&link), l.p.doing()), (Mail::Card, "visit"));
    l.quick(6.0, FRAME);
    assert_eq!(l.p.visited(), 1);
    assert!(l.p.guest.is_some());
    assert_eq!(l.p.mail(&link), Mail::Shut);
    ends(&mut l, "a card");
    assert_eq!((l.p.visited(), l.p.memory.town.guests.len()), (2, 1));
    // Whoever is no duck, or nobody has ever heard of, comes in a box.
    for species in [0, 2, 255] {
        let mut l = life();
        l.quick(1.0, 0.1);
        l.p.mail(&card::link(&Paper::Card(Card { species, ..friend() })));
        l.quick(6.0, FRAME);
        assert!(l.p.guest.is_none() && l.p.doing() == "visit", "{species}");
    }
}

/// Its plate hangs there: before a minute is over a neighbour comes. Then no other one for three days; and without a plate nobody at all.
#[test]
fn neighbours_come_now_and_then() {
    // (Whoever comes wants to be seen: somebody is at the computer.)
    let mut l = Life::new(monday());
    l.quick(90.0, 0.25);
    assert!(!l.did("visit"));
    l.p.memory.town.names([3, 4], &mut Rng::new(1));
    l.forget();
    // (It may be in the middle of something of its own when somebody would come.)
    l.quick(400.0, 0.25);
    assert!(l.did("visit"), "{:?}", l.did);
    let days = l.p.memory.town.day;
    assert!(days > 0);
    l.quick(200.0, 0.25);
    l.forget();
    l.quick(2.0 * 86_400.0, 2.0);
    assert!(!l.did("visit") && l.p.memory.town.day == days);
    // People need not wait.
    let mut l = life();
    l.p.memory.town.names([3, 4], &mut Rng::new(1));
    l.quick(1.0, 0.1);
    l.p.command(id::KNOCK);
    l.quick(3.0, 0.1);
    assert_eq!(l.p.doing(), "visit");
}
