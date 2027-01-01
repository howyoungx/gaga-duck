//! Biting the arrow, keepy-uppy, being wound up and telling the hour: one thing that a hand does is never taken for two of them, and as
//! long as the duck is in the air none of the others begins.
mod common;
use common::{at, there, Life};
use gaga_core::acts;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::pet::Pointer;
use std::f32::consts::TAU;

const DT: f64 = 1.0 / 60.0;
const TIP: Vec3 = Vec3::new(0.0, 1.085, 0.80);
const BELLY: Vec3 = Vec3::new(0.0, 0.75, 0.6);

/// It stands in the middle of the screen, some seconds before this hour, and nobody has touched it for a while.
fn before(hour: i64, secs: f64) -> Life {
    let mut l = Life::new(at(0, hour - 1, 59));
    l.p.spot = Vec2::new(960.0, 620.0);
    (l.p.home, l.p.world) = (l.p.spot, there(1.0));
    l.p.mood.set(60.0);
    l.go(59.5 - secs);
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    l.go(0.5);
    l.forget();
    l
}
/// The pointer goes along this way for so many seconds (pixels).
fn hand(l: &mut Life, secs: f64, way: &dyn Fn(f32) -> Vec2) {
    for i in 0..(secs / DT) as usize {
        l.p.pointer(Pointer::Move(way(i as f32 * DT as f32)));
        l.step(DT);
    }
}
fn none(l: &Life, names: &[&str]) {
    assert!(!names.iter().any(|n| l.did(n)), "{:?}", l.did);
}

/// A small quick circle stays close to its beak all the time: that winds it up, and is no bait. Nor is the hand that rests there after it.
#[test]
fn who_goes_round_it_does_not_get_bitten() {
    let mut l = before(15, 40.0);
    let (to, u) = (l.p.spot - Vec2::Y * 0.95 * l.p.unit(), l.p.unit());
    hand(&mut l, 2.4, &|t| to + 0.38 * u * Vec2::from_angle(t * TAU * 1.1));
    assert!(l.did("dizzy"), "{:?}", l.did);
    let beak = l.p.home - (l.p.spot - l.p.where_is(TIP));
    for _ in 0..1200 {
        l.p.pointer(Pointer::Move(beak));
        l.step(DT);
        if l.p.doing() != "dizzy" {
            break;
        }
    }
    assert_ne!(l.p.doing(), "dizzy");
    hand(&mut l, 5.0, &|_| beak);
    none(&l, &["bite"]);
}

/// It hangs on the arrow, and that goes round and round over the hour: no dizziness, no clock, not even when it has come off.
#[test]
fn on_the_hook_it_has_no_other_business() {
    let mut l = before(15, 5.0);
    let beak = l.p.where_is(TIP);
    hand(&mut l, 1.8, &|t| beak + Vec2::new(6.0 * (t * 3.0).sin(), 0.0));
    assert_eq!(l.p.doing(), "bite", "{:?}", l.did);
    let from = l.p.spot - Vec2::Y * 0.95 * l.p.unit();
    let r = 1.1 * l.p.unit();
    let mut t = 0.0f32;
    while l.p.doing() == "bite" {
        l.p.pointer(Pointer::Move(from + r * Vec2::from_angle(t * TAU * 0.9)));
        l.step(DT);
        t += DT as f32;
        assert!(t < 15.0, "it never ends");
        none(&l, &["dizzy", "chime"]);
    }
    l.go(0.5);
    none(&l, &["dizzy"]);
}

/// Carried round in circles over the hour, let go, and tapped up again and again: it neither bites nor gets dizzy, and tells no hour.
#[test]
fn in_the_air_it_has_no_other_business() {
    let mut l = before(12, 4.0);
    let q = l.p.where_is(BELLY);
    l.p.frame();
    assert!(l.p.pointer(Pointer::Down(q)));
    let up = q - Vec2::Y * 180.0;
    hand(&mut l, 0.5, &|t| q.lerp(up, t * 2.0));
    hand(&mut l, 4.5, &|t| up + 60.0 * (Vec2::from_angle(t * TAU * 1.3) - Vec2::X));
    assert_eq!(l.p.doing(), "carry", "{:?}", l.did);
    l.p.pointer(Pointer::Up(up));
    l.step(DT);
    let ground = l.p.spot.y;
    for _ in 0..8 {
        l.p.frame();
        let q = l.p.where_is(BELLY);
        l.p.pointer(Pointer::Down(q));
        hand(&mut l, 4.0 * DT, &|_| q);
        l.p.pointer(Pointer::Up(q));
        let was = l.p.spot.y;
        hand(&mut l, 0.9, &|t| q + 30.0 * Vec2::from_angle(t * TAU * 2.0));
        assert_eq!(l.p.doing(), "keepy", "{was} {ground} {:?}", l.did);
    }
    none(&l, &["bite", "dizzy", "chime"]);
}

/// Whoever opens the page for the first time has a duck that is a minute old: what a hand does is answered then, too, by day and by night.
#[test]
fn a_fresh_duck_answers_the_hand_at_once() {
    for hour in [4, 15, 23] {
        for bites in [false, true] {
            let mut l = Life::new(at(0, hour, 20));
            l.p.memory.born = l.now.unix - 20.0;
            l.p.begin();
            (l.p.spot, l.p.world) = (Vec2::new(960.0, 620.0), there(1.0));
            l.p.home = l.p.spot;
            l.p.mood.set(70.0);
            l.go(40.0);
            l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
            l.go(0.5);
            l.forget();
            let (to, r) = (l.p.spot - Vec2::Y * 0.95 * l.p.unit(), 1.3 * l.p.unit());
            if bites {
                let beak = l.p.where_is(TIP);
                hand(&mut l, 2.5, &|t| beak + Vec2::new(6.0 * (t * 3.0).sin(), 0.0));
            } else {
                hand(&mut l, 2.6, &|t| to + r * Vec2::from_angle(t * TAU));
            }
            assert!(l.did(if bites { "bite" } else { "dizzy" }), "at {hour}: {:?}", l.did);
        }
    }
}
