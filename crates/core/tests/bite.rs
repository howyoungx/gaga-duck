//! The pointer dawdles before its beak, and it bites: it hangs on that by the tip of its beak, comes off in every way it should, and never
//! bites when people are busy with something else.
mod common;
use common::{at, there, Life};
use gaga_core::acts;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::pet::{Cursor, Pointer};

const DT: f64 = 1.0 / 60.0;
const TIP: Vec3 = Vec3::new(0.0, 1.085, 0.80);

/// Three in the afternoon, and nobody has touched it for a while. It stands in the middle of the screen.
fn afternoon() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.spot = Vec2::new(960.0, 620.0);
    (l.p.home, l.p.world) = (l.p.spot, there(1.0));
    l.p.mood.set(60.0);
    l.go(8.0);
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(0.5);
    l.forget();
    l
}
/// Right before its beak, and a little to the right of that (duck units).
fn beak(l: &Life) -> Vec2 {
    l.p.where_is(TIP) + Vec2::new(0.08, 0.0) * l.p.unit()
}
/// The pointer sways there slowly for so many seconds, or until it bites.
fn dawdles(l: &mut Life, to: Vec2, secs: f64) -> bool {
    for i in 0..(secs / DT) as usize {
        l.p.pointer(Pointer::Move(to + Vec2::new(12.0 * (i as f32 * 0.07).sin(), 0.0)));
        l.step(DT);
        if l.p.doing() == "bite" {
            return true;
        }
    }
    false
}
/// It hangs there by now. (The very first one never misses.)
fn hooked() -> (Life, Vec2) {
    let mut l = afternoon();
    let to = beak(&l);
    assert!(dawdles(&mut l, to, 3.0), "it does not bite: {:?}", l.did);
    l.p.pointer(Pointer::Move(to));
    (0..96).for_each(|_| l.step(DT));
    assert!(l.p.where_is(TIP).distance(to) < 1.5 && l.p.pose().at.y > 0.2, "it does not hang there");
    (l, to)
}
/// How long it takes until it is done with it.
fn over(l: &mut Life) -> f64 {
    let from = l.now.unix;
    while l.p.doing() == "bite" {
        assert!(l.now.unix - from < 15.0, "it never ends");
        l.step(DT);
    }
    l.now.unix - from
}

#[test]
fn it_hangs_on_the_very_tip_of_the_arrow_and_lets_go_by_itself() {
    let (mut l, to) = hooked();
    assert_eq!(l.p.cursor(), Cursor::Arrow, "the arrow is still an arrow");
    // Swung to and fro, its beak stays there.
    for i in 0..150 {
        let on = to + Vec2::new(130.0 * (i as f32 * 0.045).sin(), -90.0);
        l.p.pointer(Pointer::Move(on));
        l.step(DT);
        let off = l.p.where_is(TIP).distance(on);
        assert!(off < 1.5, "{off} pixels beside it after {i} pictures");
        assert!(l.said.is_empty(), "it speaks with its beak full");
    }
    let long = over(&mut l);
    assert!((3.0..9.0).contains(&long), "{long} s");
    assert!(!l.said.is_empty(), "it does not say how that was");
    // Not again so soon; and after some minutes, yes.
    l.go(5.0);
    let to = beak(&l);
    assert!(!dawdles(&mut l, to, 20.0), "twice within a minute");
    l.p.pointer(Pointer::Move(Vec2::new(20.0, 20.0)));
    l.go(200.0);
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(1.0);
    let to = beak(&l);
    assert!(dawdles(&mut l, to, 3.0), "never again: {:?}", l.did);
}

#[test]
fn it_comes_off_when_it_is_shaken_clicked_or_in_the_way() {
    // Shaken, it flies.
    let (mut l, to) = hooked();
    let from = l.p.spot;
    for i in 0..150 {
        l.p.pointer(Pointer::Move(to + Vec2::new(170.0 * (i as f32 * 0.16).sin(), -60.0)));
        l.step(DT);
    }
    assert!(l.p.pose().at.y < 0.2, "it still hangs there");
    assert!(l.p.spot.distance(from) > 100.0, "it has only dropped");
    over(&mut l);
    // A click, and nothing is pinched.
    let (mut l, to) = hooked();
    assert!(l.p.pointer(Pointer::Down(to)));
    l.p.pointer(Pointer::Up(to));
    (0..40).for_each(|_| l.step(DT));
    assert!(l.p.pose().at.y < 0.05 && !l.did("react") && !l.did("held"), "{:?}", l.did);
    // They type, or something fills the screen: at once, and without a word.
    for hush in [false, true] {
        let (mut l, _) = hooked();
        (l.p.world.typing, l.p.world.hush) = (!hush, hush);
        let long = over(&mut l);
        assert!(long < 1.5 && l.said.is_empty(), "{long} s, {:?}", l.said);
    }
}

#[test]
fn it_does_not_bite_whoever_is_busy() {
    let never: [(&str, fn(&mut Life)); 7] = [
        ("they type", |l| l.p.world.typing = true),
        ("something fills the screen", |l| l.p.world.hush = true),
        ("they do not like it cheeky", |l| l.p.settings.sass = 0),
        ("it is sad", |l| l.p.mood.set(12.0)),
        ("its menu is open", |l| { l.p.menu(); }),
        ("nobody is there", |l| l.p.world.quiet = 60.0),
        ("a finger", |l| l.p.means = gaga_core::pet::Means::Touch),
    ];
    for (why, set) in never {
        let mut l = afternoon();
        set(&mut l);
        let to = beak(&l);
        assert!(!dawdles(&mut l, to, 2.4), "{why}");
    }
    // Far from its beak; on the way past it; and just after they have pinched it.
    let mut l = afternoon();
    let to = l.p.spot - Vec2::Y * 0.4 * l.p.unit();
    assert!(!dawdles(&mut l, to, 2.4), "at its belly");
    let to = beak(&l);
    for i in 0..150 {
        l.p.pointer(Pointer::Move(to + Vec2::new(36.0 * (i as f32 * 0.25).sin(), 0.0)));
        l.step(DT);
        assert_ne!(l.p.doing(), "bite", "a quick hand");
    }
    let mut l = afternoon();
    let to = beak(&l);
    l.p.frame();
    l.p.pointer(Pointer::Down(to));
    (0..12).for_each(|_| l.step(DT));
    l.p.pointer(Pointer::Up(to));
    assert!(!dawdles(&mut l, to, 3.5), "they have just had it by its beak");
}

#[test]
fn now_and_then_its_teeth_close_on_nothing() {
    let mut l = afternoon();
    let to = beak(&l);
    l.p.pointer(Pointer::Move(to));
    l.p.play(acts::by_name("daily", "bite,misses").unwrap(), 0.1);
    let from = l.p.spot;
    let long = over(&mut l);
    assert!(long < 5.5 && !l.said.is_empty(), "{long} s, {:?}", l.said);
    assert!(l.p.spot.distance(from) < 0.6 * l.p.unit(), "it has gone off with it");
}
