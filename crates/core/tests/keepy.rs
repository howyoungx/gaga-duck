//! Keepy-uppy with the duck: let go or thrown up, and tapped on its way down (src/acts/keepy.rs).
mod common;
use common::*;
use gaga_core::acts::keepy::NAME;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::lines::{lines, Say};
use gaga_core::menu::id;
use gaga_core::pet::Pointer;

const FRAME: f64 = 1.0 / 60.0;
/// The middle of its belly, on the duck at rest.
const BELLY: Vec3 = Vec3::new(0.0, 0.75, 0.6);

fn life() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.spot = Vec2::new(900.0, 800.0);
    l.p.come_home();
    l.p.home = l.p.spot;
    l.p.world = there(0.0);
    l.go(5.0);
    l.forget();
    l
}
/// Up off the desktop with it, and let go: at rest, or on its way up.
fn let_go(l: &mut Life, fast: f32) {
    let mut q = l.belly();
    assert!(l.p.pointer(Pointer::Down(q)));
    for _ in 0..30 {
        q.y -= 6.0;
        l.p.pointer(Pointer::Move(q));
        l.step(FRAME);
    }
    l.quick(0.8, FRAME);
    if fast > 0.0 {
        for _ in 0..8 {
            q.y -= fast;
            l.p.pointer(Pointer::Move(q));
            l.step(FRAME);
        }
    }
    l.p.pointer(Pointer::Up(q));
    l.quick(3.0 * FRAME, FRAME);
}
/// A short tap, so far beside its middle (duck units).
fn tap(l: &mut Life, beside: f32) -> bool {
    l.p.frame();
    let q = l.p.where_is(BELLY) + Vec2::X * beside * l.p.unit();
    let hit = l.p.pointer(Pointer::Down(q));
    l.quick(4.0 * FRAME, FRAME);
    l.p.pointer(Pointer::Up(q));
    l.step(FRAME);
    hit
}
/// Until it comes down and is this near to the ground (pixels).
fn falls(l: &mut Life, ground: f32, near: f32) {
    for _ in 0..200 {
        let y = l.p.spot.y;
        l.step(FRAME);
        if l.p.spot.y > y && l.p.spot.y > ground - near {
            return;
        }
    }
    panic!("it does not come down: {} at {}", l.p.doing(), l.p.spot);
}

/// Let go and tapped it goes up, again and again, each time as another duck; its window stays as small as it was. Down at last it has been
/// flying all by itself, and lives where it is.
#[test]
fn tapped_it_goes_up_again_and_again() {
    let mut l = life();
    let_go(&mut l, 0.0);
    assert_eq!(l.p.doing(), "drop");
    let ground = l.p.spot.y;
    for n in 0..12 {
        if n > 0 {
            falls(&mut l, ground, 90.0);
        }
        assert!(tap(&mut l, 0.0), "tap {n} goes past it");
        assert_eq!(l.p.doing(), NAME, "tap {n}");
        l.quick(0.45, FRAME);
        assert!(l.p.spot.y < ground - 60.0, "tap {n}: only {} high", ground - l.p.spot.y);
        let f = l.p.frame();
        assert!(f.body.w <= 480 && f.body.h <= 480, "tap {n}: its window is {} x {}", f.body.w, f.body.h);
    }
    l.forget();
    l.quick(5.0, FRAME);
    assert_eq!(l.p.doing(), "idle");
    assert!(lines(Say::KeptUp).iter().any(|w| l.said.iter().any(|s| s.1 == w.0)), "{:?}", l.said);
    assert!((l.p.spot.y - ground).abs() < 2.0 && l.p.home.distance(l.p.spot) < 1.0, "{} {} {ground}", l.p.spot, l.p.home);
}

/// On its left it flies to the right, and the other way round; the edge of the screen sends it back, and it is never off that. Tapped once
/// it says what it thinks of their hands.
#[test]
fn it_flies_away_from_the_finger_and_off_the_wall() {
    for side in [-1.0f32, 1.0] {
        let mut l = life();
        let_go(&mut l, 0.0);
        let x = l.p.spot.x;
        assert!(tap(&mut l, 0.4 * side));
        l.quick(0.6, FRAME);
        assert!((l.p.spot.x - x) * side < -30.0, "tapped at {side} it goes by {}", l.p.spot.x - x);
        l.quick(4.5, FRAME);
        assert!(lines(Say::KeptDown).iter().any(|w| l.said.iter().any(|s| s.1 == w.0)), "{:?}", l.said);
        // Close to the edge, and towards it.
        let mut l = life();
        l.p.spot.x = if side < 0.0 { 1800.0 } else { 120.0 };
        l.p.come_home();
        l.p.play(gaga_core::acts::by_name(NAME, "").unwrap(), 0.0);
        l.quick(0.4, FRAME);
        assert!(tap(&mut l, 0.45 * side));
        let (mut far, mut back) = (0.0f32, 0.0f32);
        for _ in 0..240 {
            l.step(FRAME);
            far = far.max(l.p.spot.distance(l.p.keep(l.p.spot)));
            back = back.max((l.p.spot.x - if side < 0.0 { 1800.0 } else { 120.0 }) * side);
        }
        assert!(far < 40.0 && back > 20.0, "{side}: {far} off the screen, {back} back");
    }
}

/// Thrown up it comes down again where it was, and from there to the ground; nobody taps it, and it makes nothing of that.
#[test]
fn thrown_up_it_comes_down_by_itself() {
    let mut l = life();
    let_go(&mut l, 30.0);
    assert_eq!(l.p.doing(), NAME);
    let (from, mut top) = (l.p.spot.y, f32::MAX);
    for _ in 0..90 {
        l.step(FRAME);
        top = top.min(l.p.spot.y);
    }
    assert!(top < from - 60.0, "it does not go up");
    // (That is too high to stay: in a way of its own it goes on, all the way down.)
    let mut comes = false;
    for _ in 0..900 {
        l.step(FRAME);
        comes |= l.p.doing() == "descend";
    }
    assert!(comes && l.p.spot.y > 1000.0 && l.p.home.distance(l.p.spot) < 2.0, "{} {:?}", l.p.spot, l.did);
    assert_eq!(l.p.doing(), "idle");
    assert!(!l.said.iter().any(|s| lines(Say::KeptDown).iter().chain(lines(Say::KeptUp)).any(|w| w.0 == s.1)), "{:?}", l.said);
}

/// Whoever holds on has caught it: it hangs from the fingers.
#[test]
fn held_it_is_caught() {
    let mut l = life();
    l.p.play(gaga_core::acts::by_name(NAME, "2,3").unwrap(), 0.0);
    l.quick(0.5, FRAME);
    l.p.frame();
    let q = l.p.where_is(BELLY);
    assert!(l.p.pointer(Pointer::Down(q)));
    l.quick(0.4, FRAME);
    assert_eq!(l.p.doing(), "carry");
}

/// Something else is wanted, or a film begins: it is down in a moment without a word, and does that. With a sign in its wings, in front of a
/// film, with its menu open and in quiet company a tap is a tap as ever.
#[test]
fn it_makes_way_and_does_not_begin_where_it_may_not() {
    let mut l = life();
    l.p.play(gaga_core::acts::by_name(NAME, "3,7").unwrap(), 0.0);
    l.quick(0.6, FRAME);
    l.p.command(id::SIGN);
    l.quick(1.2, FRAME);
    assert!(l.p.doing() == "sign" && l.said.is_empty(), "{} {:?}", l.p.doing(), l.said);
    type Case = (&'static str, fn(&mut Life));
    let cases: [Case; 4] = [
        ("a sign", |l| l.p.command(id::SIGN)),
        ("a film", |l| l.p.world.hush = true),
        ("quiet company", |l| l.p.command(id::QUIET)),
        ("sad", |l| l.p.mood.set(10.0)),
    ];
    for (what, begins) in cases {
        let mut l = life();
        begins(&mut l);
        l.quick(4.0, FRAME);
        let_go(&mut l, 0.0);
        tap(&mut l, 0.0);
        assert_ne!(l.p.doing(), NAME, "{what}");
        l.quick(3.0, FRAME);
        let_go(&mut l, 30.0);
        assert_ne!(l.p.doing(), NAME, "{what}, thrown");
    }
}
