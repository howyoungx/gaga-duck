//! Let go too high up it comes down all the way, by itself, and in a way of its own (src/acts/descend/).
mod common;
use common::*;
use gaga_core::acts::descend::{NAME, NAMES};
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pointer};
use gaga_core::util::Now;

const FRAME: f64 = 1.0 / 60.0;

fn life(now: Now, areas: Vec<Area>, at: Vec2) -> Life {
    let mut l = Life::new(now);
    (l.p.areas, l.p.spot, l.p.world) = (areas, at, there(1.0));
    l.p.come_home();
    l.p.home = l.p.spot;
    l.go(4.0);
    for _ in 0..60 {
        if l.p.words().is_some() {
            l.go(0.5);
        }
    }
    l.forget();
    l
}
/// Carried there by its belly, held still, and let go.
fn put(l: &mut Life, to: Vec2) {
    let from = l.belly();
    assert!(l.p.pointer(Pointer::Down(from)), "nothing to take hold of: {}", l.p.doing());
    for n in 1..=40 {
        l.p.pointer(Pointer::Move(from + (to - from) * (n as f32 / 40.0)));
        l.step(FRAME);
    }
    l.quick(0.6, FRAME);
    l.p.pointer(Pointer::Up(to));
    l.quick(3.0 * FRAME, FRAME);
}
fn floor(a: &Area, l: &Life) -> f32 {
    a.y + a.h - 0.1 * l.p.unit()
}
/// Until it has stopped coming down. Returns how long that took. All the while it is on that screen, and its window is a small one.
fn comes_down(l: &mut Life, a: Area, what: &str) -> f64 {
    let (mut t, most) = (0.0, 525.0 * l.p.unit() / 100.0);
    while l.p.doing() == NAME {
        l.step(FRAME);
        t += FRAME;
        assert!(t < 12.0, "{what}: it never gets there");
        let f = l.p.frame();
        let (w, h) = (f.body.w, f.body.h);
        assert!(w as f32 <= most && h as f32 <= most, "{what}: {w} x {h} after {t:.2}, {:?} {}", l.p.words(), l.p.spot);
        if t > 1.5 {
            let (gap, s) = (0.9 * l.p.unit(), l.p.spot);
            assert!(s.x > a.x + gap && s.x < a.x + a.w - gap && s.y > a.y && s.y < a.y + a.h, "{what}: out at {s}");
        }
    }
    t
}

/// Too high it comes down, and lives there; lower it stays where it is put. All four ways come, and never one twice running.
#[test]
fn let_go_too_high_it_comes_down_and_lives_there() {
    let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
    put(&mut l, Vec2::new(900.0, 620.0));
    l.quick(3.0, FRAME);
    assert!(!l.did(NAME), "{:?}", l.did);
    assert!(l.p.spot.y < 800.0, "{}", l.p.spot);
    for n in 0..9 {
        put(&mut l, Vec2::new(500.0 + 100.0 * n as f32, 300.0));
        assert_eq!(l.p.doing(), NAME, "{n}");
        let t = comes_down(&mut l, DESK, &format!("trip {n}"));
        println!("{n}: {t:.1} s");
        assert!(t > 1.5, "{n}: {t}");
        l.quick(0.5, FRAME);
        assert!((l.p.spot.y - floor(&DESK, &l)).abs() < 1.5 && l.p.home.distance(l.p.spot) < 1.5, "{n}: {} {}", l.p.spot, l.p.home);
        l.go(1.0);
    }
}

/// On a page, which is only five units high, it is enough to hold it in the upper third; all four ways fit in there.
#[test]
fn on_a_small_page_it_comes_down_too() {
    let page = Area { x: 0.0, y: 0.0, w: 900.0, h: 506.0, scale: 1.0 };
    for n in 0..8 {
        let mut l = life(at(0, 15, n), vec![page], Vec2::new(450.0, 480.0));
        // (Held by its belly: its feet hang some way below that.)
        put(&mut l, Vec2::new(450.0, 160.0));
        assert_eq!(l.p.doing(), NAME, "{n}: {}", l.p.spot);
        comes_down(&mut l, page, "page");
    }
    for way in NAMES {
        let mut l = life(at(0, 15, 0), vec![page], Vec2::new(450.0, 480.0));
        l.p.play(gaga_core::acts::by_name(NAME, &format!("{way},1.8")).unwrap(), 0.1);
        let t = comes_down(&mut l, page, way);
        println!("{way}: {t:.1} s");
        assert!(t > 2.0 && t < 9.0 && (l.p.spot.y - floor(&page, &l)).abs() < 1.5 && l.p.home.distance(l.p.spot) < 1.5, "{way}: {t} {}", l.p.spot);
    }
}

/// Two screens of different size, and their edges: it gets down on the one where it was let go.
#[test]
fn it_stays_on_its_screen() {
    let big = Area { x: 1920.0, y: -300.0, w: 2560.0, h: 1400.0, scale: 1.5 };
    for way in NAMES {
        for (a, x) in [(DESK, 40.0), (DESK, 1880.0), (big, 1960.0), (big, 4440.0), (big, 3000.0)] {
            let what = format!("{way} at {x}");
            let mut l = life(at(0, 15, 0), vec![DESK, big], Vec2::new(x, a.y + 500.0));
            l.p.play(gaga_core::acts::by_name(NAME, &format!("{way},5")).unwrap(), 0.1);
            comes_down(&mut l, a, &what);
            l.quick(0.3, FRAME);
            assert!((l.p.spot.y - floor(&a, &l)).abs() < 2.0 && l.p.home.distance(l.p.spot) < 2.0, "{what}: {} {}", l.p.spot, l.p.home);
        }
    }
}

/// Something else is wanted: down it goes at once, without a word, and then it does that. Caught, it hangs from the fingers; a short tap
/// only makes it stumble. A press beside it is none of its business.
#[test]
fn it_hurries_when_something_else_is_wanted() {
    for way in NAMES {
        let set_out = || {
            let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
            l.p.play(gaga_core::acts::by_name(NAME, &format!("{way},6")).unwrap(), 0.1);
            l.quick(1.8, FRAME);
            assert_eq!(l.p.doing(), NAME);
            l.forget();
            l
        };
        let down = |l: &Life| (l.p.home.y - floor(&DESK, l)).abs() < 2.0;
        let mut l = set_out();
        l.p.command(id::SIGN);
        l.quick(2.0, FRAME);
        assert!(l.p.doing() != NAME && down(&l), "{way}: {} {}", l.p.doing(), l.p.spot);
        let mut l = set_out();
        l.p.world.hush = true;
        l.quick(1.6, FRAME);
        assert!(l.p.doing() != NAME && down(&l) && l.said.is_empty(), "{way}, film: {} {:?}", l.p.doing(), l.said);
        let mut l = set_out();
        l.p.hidden = true;
        l.quick(0.5, FRAME);
        l.p.hidden = false;
        l.quick(1.5, FRAME);
        assert!(l.p.doing() != NAME && down(&l) && l.p.spot.distance(l.p.home) < 2.0, "{way}, hidden: {} {} {}", l.p.doing(), l.p.spot, l.p.home);

        let mut l = set_out();
        l.p.frame();
        assert!(!l.p.pointer(Pointer::Down(l.p.spot + Vec2::new(420.0, 0.0))), "{way}");
        let q = target(&mut l.p, DESK);
        l.p.pointer(Pointer::Down(q));
        l.quick(0.07, FRAME);
        l.p.pointer(Pointer::Up(q));
        l.quick(0.1, FRAME);
        assert_eq!(l.p.doing(), NAME, "{way}: a tap is no catch");
        let q = l.belly() - Vec2::Y * 0.42 * l.p.unit();
        assert!(l.p.pointer(Pointer::Down(q)), "{way}");
        l.quick(0.5, FRAME);
        assert_eq!(l.p.doing(), "carry", "{way}");
    }
}

/// With its sign, in quiet company, at night it stays there, as ever. And it can hold its beak.
#[test]
fn now_and_then_it_stays_up_there() {
    for (what, hour) in [("sign", 15), ("film", 15), ("night", 23)] {
        let mut l = life(at(0, hour, 30), vec![DESK], Vec2::new(900.0, 900.0));
        if what == "sign" {
            l.p.command(id::SIGN);
            l.quick(4.0, FRAME);
        }
        l.p.world.hush = what == "film";
        put(&mut l, Vec2::new(900.0, 300.0));
        l.quick(1.0, FRAME);
        assert!(!l.did(NAME), "{what}: {:?}", l.did);
    }
    for sad in [false, true] {
        let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
        l.p.settings.talk = sad;
        if sad {
            l.p.mood.set(12.0);
        }
        l.forget();
        put(&mut l, Vec2::new(900.0, 300.0));
        comes_down(&mut l, DESK, "silent");
        assert!(l.did(NAME) && l.said.is_empty(), "{:?} {:?}", l.did, l.said);
    }
}

/// Short words with an end. (A way that has all its words goes on the list.)
#[test]
fn its_words_are_short() {
    for (way, text) in [
        ("heli", include_str!("../src/acts/descend/heli.rs")),
        ("chute", include_str!("../src/acts/descend/chute.rs")),
        ("ski", include_str!("../src/acts/descend/ski.rs")),
        ("lift", include_str!("../src/acts/descend/lift.rs")),
    ] {
        let says = text.split_once("const SAYS").unwrap().1.split_once("];\n").unwrap().0;
        let rows: Vec<Vec<&str>> = says.lines().filter(|l| l.contains("descend.")).map(|l| l.split('"').skip(1).step_by(2).skip(1).collect()).collect();
        assert_eq!(rows.len(), 3, "{way}");
        for lines in rows {
            assert!(lines.len() >= 5, "{way}: {lines:?}");
            for l in lines {
                assert!(l.chars().count() <= 16 && l.ends_with(['。', '！', '？', '…', '—']) && !l.contains("小黄鸭"), "{l}");
            }
        }
    }
}

/// How fast it comes down at most within so many seconds (duck units a second).
fn falls(l: &mut Life, secs: f64) -> f32 {
    let (mut most, mut was) = (0.0f32, l.p.spot.y);
    for _ in 0..(secs / FRAME) as usize {
        l.step(FRAME);
        most = most.max((l.p.spot.y - was) / l.p.unit() / FRAME as f32);
        was = l.p.spot.y;
    }
    most
}
/// Under its parachute it sails. A finger on the cloth lets the air out: a bit of the way it drops, blows it up again, and sails on. Beside
/// the cloth a press is none of its business.
#[test]
fn a_finger_on_the_parachute_lets_the_air_out() {
    let set_out = || {
        let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
        l.p.play(gaga_core::acts::by_name(NAME, "chute,7").unwrap(), 0.1);
        l.quick(3.3, FRAME);
        assert_eq!(l.p.doing(), NAME);
        l.p.frame();
        l
    };
    let sails = falls(&mut set_out(), 0.5);
    let mut l = set_out();
    let cloth = l.p.spot - Vec2::Y * 3.05 * l.p.unit();
    assert!(!l.p.pointer(Pointer::Down(cloth + Vec2::X * 1.9 * l.p.unit())), "that is air");
    assert!(l.p.pointer(Pointer::Down(cloth)), "nothing there");
    l.p.pointer(Pointer::Up(cloth));
    let drops = falls(&mut l, 0.5);
    println!("{sails:.1} {drops:.1}");
    assert!(drops > sails + 1.5 && drops < 7.0, "{sails} {drops}");
    l.quick(1.0, FRAME);
    let again = falls(&mut l, 0.3);
    assert!(again < drops - 1.0, "{again} after {drops}");
    comes_down(&mut l, DESK, "with a hole in it");
}

/// It takes as long as it may, however high it was; what it takes out of its bag first is another thing every time it looks; and when it
/// is done nothing of all that is left: it looks as it did before.
#[test]
fn the_parachute_takes_its_time_and_leaves_nothing() {
    for high in [2.6, 4.0, 7.0] {
        let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
        l.p.play(gaga_core::acts::by_name(NAME, &format!("chute,{high}")).unwrap(), 0.1);
        let t = comes_down(&mut l, DESK, "chute");
        println!("{high}: {t:.1} s, {:?}", l.said);
        assert!((5.0..8.9).contains(&t), "{high}: {t}");
        assert_eq!(l.said.len(), 3, "{:?}", l.said);
    }
}

/// By lift: the bell rings at the top, half way and at the bottom; it hums; a tap makes it fall two floors and hang there, and then it goes on
/// as before, down to the ground. Nobody is left in there.
#[test]
fn a_lift_rings_hums_and_falls_when_it_is_poked() {
    use gaga_core::synth::Sound;
    for poked in [false, true] {
        let mut l = life(at(0, 15, 0), vec![DESK], Vec2::new(900.0, 900.0));
        // (What it does all by itself is not to be heard.)
        put(&mut l, Vec2::new(900.0, 300.0));
        l.p.play(gaga_core::acts::by_name(NAME, "lift,6").unwrap(), 0.1);
        let (mut heard, mut falls, mut was) = (vec![], 0.0f32, l.p.spot.y);
        for n in 0..720 {
            if poked && n == 180 {
                l.p.frame();
                let q = l.belly() - Vec2::Y * 0.3 * l.p.unit();
                assert!(l.p.pointer(Pointer::Down(q)));
                l.quick(4.0 * FRAME, FRAME);
                l.p.pointer(Pointer::Up(q));
            }
            l.now = l.now.later(FRAME);
            l.p.tick(FRAME as f32, l.now);
            heard.extend(l.p.cues().iter().map(|c| c.sound));
            if n > 120 && l.p.doing() == NAME {
                falls = falls.max(l.p.spot.y - was);
            }
            was = l.p.spot.y;
        }
        let count = |s: Sound| heard.iter().filter(|h| **h == s).count();
        assert!(l.p.doing() != NAME && (l.p.spot.y - floor(&DESK, &l)).abs() < 1.5, "{} {}", l.p.doing(), l.p.spot);
        assert_eq!(poked, falls > 7.0, "{falls}");
        assert_eq!((count(Sound::Ding), count(Sound::Plop)), (3 + poked as usize, 1), "{poked} {heard:?}");
        assert!(count(Sound::Muffled) >= 5, "{heard:?}");
    }
}
