//! Down on skis (src/acts/descend/ski.rs): it winds, it stops dead and across, and a finger does it no harm.
mod common;
use common::*;
use gaga_core::acts::by_name;
use gaga_core::acts::descend::NAME;
use gaga_core::glam::Vec2;
use gaga_core::pet::Pointer;

const FRAME: f64 = 1.0 / 60.0;
const TEXT: &str = include_str!("../src/acts/descend/ski.rs");

fn up_there(l: &mut Life) {
    l.p.spot = Vec2::new(900.0, 900.0);
    l.p.home = l.p.spot;
    l.p.play(by_name(NAME, "ski,6").unwrap(), 0.1);
    l.forget();
}
/// The words for when it has come round three times too often.
fn whirls() -> Vec<&'static str> {
    let row = TEXT.split_once("\"descend.ski.whirl\", &[").unwrap().1.split_once("])];").unwrap().0;
    row.split('"').skip(1).step_by(2).collect()
}

/// It goes to both sides on its way, never jumps, and at the bottom it is fast, and half a second later it is not.
#[test]
fn it_winds_and_then_it_stops_dead() {
    let mut l = Life::new(at(0, 15, 0));
    up_there(&mut l);
    // (Then it is where it has been let go.)
    l.step(FRAME);
    let (mut x, mut all) = (vec![], 0.0);
    while l.p.doing() == NAME {
        let was = l.p.spot;
        l.step(FRAME);
        all += FRAME;
        assert!(all < 10.0 && was.distance(l.p.spot) < 0.25 * l.p.unit(), "{was} {} after {all:.2}", l.p.spot);
        x.push(l.p.spot.x);
    }
    let v: Vec<f32> = x.windows(2).map(|w| (w[1] - w[0]) * 60.0 / l.p.unit()).collect();
    let turns = v.iter().filter(|v| v.abs() > 0.8).collect::<Vec<_>>().windows(2).filter(|w| w[0] * w[1] < 0.0).count();
    assert!(turns >= 2, "{turns} turns");
    // The last time that it was fast, and when it stood.
    let (fast, stood) = (v.iter().rposition(|v| v.abs() > 3.0).unwrap(), v.iter().rposition(|v| v.abs() > 0.05).unwrap());
    println!("{all:.1} s, {turns} turns, from 3 to 0 in {:.2} s", (stood - fast) as f64 * FRAME);
    assert!(stood - fast < 24 && v.len() - stood > 120, "{fast} {stood} {}", v.len());
    assert!(l.p.home.distance(l.p.spot) < 1.5);
}

/// A finger from one side: it is off to the other side, and up; it still gets down, as happy as before.
#[test]
fn it_darts_away_from_a_finger() {
    let mut l = Life::new(at(0, 15, 0));
    let aside = |l: &mut Life, side: f32| {
        l.p.rng = gaga_core::util::Rng::new(11);
        up_there(l);
        l.quick(1.5, FRAME);
        let from = l.p.spot;
        if side != 0.0 {
            l.p.frame();
            let q = from + Vec2::new(0.3 * side, -0.55) * l.p.unit();
            assert!(l.p.pointer(Pointer::Down(q)), "nothing there on side {side}");
            l.quick(0.05, FRAME);
            l.p.pointer(Pointer::Up(q));
        } else {
            l.quick(0.05, FRAME);
        }
        l.quick(0.35, FRAME);
        let (went, glad) = ((l.p.spot.x - from.x) / l.p.unit(), l.level());
        l.quick(8.0, FRAME);
        assert!(l.p.doing() != NAME && l.p.spot.y > 900.0 && l.level() > glad - 1.0, "{} {} {glad} {}", l.p.doing(), l.p.spot, l.level());
        went
    };
    let (none, right, left) = (aside(&mut l, 0.0), aside(&mut l, 1.0), aside(&mut l, -1.0));
    println!("{none:.2}, from the right {right:.2}, from the left {left:.2}");
    assert!(right < left - 0.8, "{none} {right} {left}");
}

/// Now and then it goes round and round at the bottom: not the first time, and about once in six. It has words of its own for that.
#[test]
fn now_and_then_it_brakes_too_hard() {
    let all = whirls();
    assert!(all.len() >= 5, "{all:?}");
    for w in &all {
        assert!(w.chars().count() <= 16 && w.ends_with(['。', '！', '？', '…', '—']) && !w.contains("小黄鸭"), "{w}");
    }
    let mut l = Life::new(at(0, 15, 0));
    let mut rare = vec![];
    for n in 0..24 {
        up_there(&mut l);
        while l.p.doing() == NAME {
            l.step(1.0 / 30.0);
        }
        if l.said.iter().any(|s| all.contains(&s.1.as_str())) {
            rare.push(n);
        }
    }
    println!("{rare:?} of 24");
    assert!(!rare.contains(&0) && (2..=7).contains(&rare.len()), "{rare:?}");
}
