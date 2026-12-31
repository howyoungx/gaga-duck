//! Other programs call it: only if people let them, not when it has something else to do, and not all the time.
mod common;
use common::*;
use gaga_core::acts;
use gaga_core::menu::id;
use gaga_core::pet::Pet;
use gaga_core::town::claw::{said, Reply, ACTS, BECAUSE, OFTEN, WHY};

fn duck() -> Life {
    let mut l = Life::new(monday());
    l.p.memory.born = l.p.now.unix - 1e7;
    l.p.can_claw = true;
    l.p.settings.claw = true;
    l.go(8.0);
    l
}
fn why(r: Option<Reply>) -> &'static str {
    match r {
        Some(Reply::No(w)) => WHY[w as usize],
        _ => panic!("{r:?}"),
    }
}
fn free(p: &mut Pet, n: u64) -> bool {
    matches!(p.rings(n, [0; 3]), Some(Reply::Is { free: true, .. }))
}

#[test]
fn it_comes_when_it_may() {
    let mut l = duck();
    l.p.settings.claw = false;
    assert_eq!(why(l.p.rings(1, [2, 0, 1])), "off");
    assert_ne!(l.p.doing(), "claw");
    l.p.settings.claw = true;
    assert!(free(&mut l.p, 2));
    l.p.world.typing = true;
    assert_eq!(why(l.p.rings(3, [2, 0, 1])), "busy");
    l.p.world.typing = false;
    l.p.hidden = true;
    assert_eq!(why(l.p.rings(4, [2, 0, 1])), "hidden");
    l.p.hidden = false;
    // Nothing that is not in the lists.
    for ask in [[3, 0, 0], [1, 0, 1], [1, 9, 0], [2, 0, 7], [2, 0, 0]] {
        assert_eq!(l.p.rings(5, ask), None, "{ask:?}");
    }
    let Some(Reply::Did { act: None, said: n }) = l.p.rings(5, [2, 0, 1]) else { panic!() };
    assert_eq!((l.p.doing(), said(n).is_some()), ("claw", true));
    // The same call once more is none.
    assert_eq!(l.p.rings(5, [2, 0, 1]), None);
    assert_eq!(why(l.p.rings(6, [2, 0, 1])), "busy");
    l.go(3.4);
    assert_eq!(l.p.words(), said(n));
    l.go(4.0);
    assert_ne!(l.p.doing(), "claw");
}

#[test]
fn it_counts_for_itself() {
    let mut l = duck();
    let mut came = 0;
    for k in 0..20 {
        came += matches!(l.p.rings(k, [1, 2, 0]), Some(Reply::Did { .. })) as usize;
        if k == 19 {
            assert_eq!(why(l.p.rings(99, [1, 2, 0])), "too_often");
        }
        l.go(2.9);
    }
    assert_eq!(came, OFTEN);
}

#[test]
fn one_time_in_ten_it_does_not() {
    let mut l = duck();
    let mut hats = 0;
    for k in 0..300 {
        let Some(Reply::Did { act: Some(a), .. }) = l.p.rings(k, [1, 1, 1]) else { panic!() };
        hats += (a as usize == ACTS.len()) as usize;
        l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
        l.p.now = l.p.now.later(61.0);
    }
    assert!((12..60).contains(&hats), "{hats}");
}

/// Every one of them ends, leaves nothing behind, and can be cut short at any moment.
#[test]
fn whatever_it_hears_it_hangs_up() {
    for with in ACTS.iter().chain(&BECAUSE).chain(&["refused", "on"]) {
        let mut l = duck();
        l.p.play(acts::by_name("claw", with).unwrap(), 0.3);
        let mut secs = 0.0;
        while l.p.doing() == "claw" {
            l.go(0.25);
            l.p.frame();
            secs += 0.25;
            assert!(secs < 7.0, "{with}");
        }
        assert!(secs > 3.0, "{with}: {secs}");
        for cut in [0.3, 1.0, 2.6, 4.4] {
            let mut l = duck();
            l.p.play(acts::by_name("claw", with).unwrap(), 0.3);
            l.go(cut);
            l.p.play(acts::by_name("idle", "").unwrap(), 0.3);
            for _ in 0..4 {
                l.go(0.1);
                l.p.frame();
            }
            sane(&l, with);
        }
    }
}

#[test]
fn people_let_them_in_the_menu() {
    let mut l = duck();
    l.p.settings.claw = false;
    l.p.command(id::CLAW);
    assert!(l.p.settings.claw && l.p.doing() == "claw");
    l.go(8.0);
    l.p.command(id::CLAW);
    assert!(!l.p.settings.claw && l.p.words().is_some());
    // A program that cannot be called has no such line.
    l.p.can_claw = false;
    l.p.command(id::CLAW);
    assert!(!l.p.settings.claw);
}
