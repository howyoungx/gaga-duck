//! The duck as the body of an assistant (acts/aide.rs): it shows what that is at, does nothing else meanwhile, and whatever people do with
//! the duck comes first.
mod common;
use common::{at, takes_hold, there, Life};
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::Pointer;

/// It stands there at this time of the day, and people have been gone for so long.
fn stands(hour: i64, quiet: f32) -> Life {
    let mut l = Life::new(at(0, hour, 0));
    l.go(15.0);
    l.p.world = there(quiet);
    l.forget();
    l
}

#[test]
fn busy_it_neither_walks_nor_plays_nor_talks() {
    for state in 1..=5 {
        let mut l = stands(14, 40.0);
        assert!(l.p.aide(state));
        l.go(1.0);
        let spot = l.p.spot;
        l.forget();
        l.go(2400.0);
        assert!(l.did.iter().all(|d| d.1 == "aide"), "{state}: {:?}", l.did);
        assert!(l.p.spot == spot && l.said.is_empty() && l.cues == 0, "{state}: {} {:?} {}", l.p.spot - spot, l.said, l.cues);
        // And then it is the duck it always was.
        assert!(!l.p.aide(0));
        l.go(1.0);
        assert_eq!(l.p.doing(), "idle");
        l.go(3600.0);
        assert!(!l.did("sleep") && l.did.len() > 4, "{:?}", l.did);
    }
}

#[test]
fn it_goes_to_bed_when_the_work_is_done() {
    let mut l = Life::new(at(0, 21, 0));
    l.go(15.0);
    l.p.world = there(400.0);
    assert!(l.p.aide(2));
    l.quick(3.0 * 3600.0, 1.0);
    assert!(l.p.bedtime() && l.p.doing() == "aide", "{:?}", l.did);
    l.p.aide(0);
    l.go(60.0);
    assert!(l.p.asleep(), "{:?}", l.did);
    // In its bed it stays, whatever goes on; and in the morning that is no news any more.
    let was = l.did.len();
    assert!(!l.p.aide(2) && !l.p.aide(6));
    l.go(120.0);
    assert!(l.p.asleep() && l.did.len() == was, "{:?}", l.did);
    l.forget();
    l.p.world = there(1.0);
    l.quick(9.0 * 3600.0, 1.0);
    assert!(!l.p.asleep() && !l.did("aide"), "{:?}", l.did);
    // Sent to bed by people, it goes, work or not.
    assert!(l.p.aide(3));
    l.go(2.0);
    l.p.command(id::BED);
    l.go(20.0);
    assert!(l.p.asleep() && !l.p.aide(3), "{:?}", l.did);
}

#[test]
fn carried_about_it_goes_on_by_itself() {
    let mut l = stands(15, 1.0);
    assert!(l.p.aide(5));
    for _ in 0..90 {
        l.step(1.0 / 60.0);
    }
    let q = l.belly();
    let q = takes_hold(&mut l, q);
    assert!(!l.p.aide(5), "it is in a hand");
    for i in 1..=60 {
        l.p.pointer(Pointer::Move(q + Vec2::new(-3.0, -1.5) * i as f32));
        l.step(1.0 / 60.0);
    }
    assert_eq!(l.p.doing(), "carry");
    l.p.pointer(Pointer::Up(q + Vec2::new(-180.0, -90.0)));
    l.go(12.0);
    assert!(l.p.doing() == "aide" && l.p.aide(5), "{:?}", l.did);
    // A meal comes first, too. And nobody has to say it again.
    l.p.command(id::EAT);
    l.go(1.0);
    assert!(l.p.doing() != "aide" && !l.p.aide(5), "{:?}", l.did);
    l.go(60.0);
    assert_eq!(l.p.doing(), "aide", "{:?}", l.did);
    // Before a full screen it is not in the way.
    l.p.world.hush = true;
    l.go(1.0);
    assert!(l.p.doing() != "aide" && !l.p.aide(5));
    l.p.world.hush = false;
    l.go(1.0);
    assert_eq!(l.p.doing(), "aide");
}

#[test]
fn what_is_played_once_is_over_by_itself() {
    for state in 6..=8 {
        let mut l = stands(15, 1.0);
        assert!(l.p.aide(2));
        l.go(2.0);
        assert!(l.p.aide(state) && l.p.aide(state));
        l.go(1.5);
        // Nothing goes on now: that does not cut it short, and said twice it does not come twice.
        assert!(l.p.doing() == "aide" && l.p.aide(0));
        l.go(2.5);
        assert!(l.p.doing() != "aide" && !l.p.aide(0), "{state}: {:?}", l.did);
        assert!(l.p.aide(state));
        l.go(4.0);
        assert!(l.p.doing() != "aide" && !l.p.aide(state), "{state}: {:?}", l.did);
        assert!(!l.p.aide(99));
    }
}
