//! What still comes once it is grown (grow/later.rs, acts/keeps.rs): all of it comes, one thing on a day, nobody hears of it before; it is
//! caught at what it does in secret; and what is to be seen a year ahead is gone when they come back.
use gaga_core::acts::{by_name, together::find};
use gaga_core::glam::Vec2;
use gaga_core::grow::later::{EGG, FLUFF, RINGS, SHELL, YOU};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pet, World};
use gaga_core::util::Now;

const TEN: Now = Now { unix: 1.8e9, hour: 10, minute: 0, month: 1, day: 15, weekday: 5 };
/// Grown, with its corner; hatched a hundred days before `TEN`.
const GROWN: &str = "gaga 1\nborn 1791360000\ngrow 1\ngrow.id 5\ngrow.days 0\nown 0\nown 5\nset 5\nnest 1\npea.made 80\n";

fn pet(text: &str) -> Pet {
    let mut p = Pet::new(7, TEN);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
    (p.spot, p.home) = (Vec2::new(900.0, 900.0), Vec2::new(900.0, 900.0));
    p.load(text);
    p.begin();
    p.settings.roam = false;
    p.memory.grow.owes = false;
    p
}
/// The seconds go by, until it does (or does not do) that; `quiet`: nobody has touched anything for so long.
fn until(p: &mut Pet, secs: f64, quiet: f32, mut over: impl FnMut(&Pet) -> bool) -> bool {
    let from = p.now;
    for i in 1..=(secs * 15.0) as usize {
        p.world = World { quiet: if quiet < 60.0 { quiet } else { quiet + i as f32 / 15.0 }, ..World::default() };
        p.tick(1.0 / 15.0, from.later(i as f64 / 15.0 - p.skew));
        if over(p) {
            return true;
        }
    }
    false
}
fn go(p: &mut Pet, secs: f64) {
    until(p, secs, 1.0, |_| false);
}
/// It is up to something in its corner of the world, and ready for that.
fn starts(p: &mut Pet, quiet: f32) -> bool {
    p.mood.level = 80.0;
    until(p, 240.0, quiet, |p| p.doing() == "keeps")
}
fn ends(p: &mut Pet) {
    assert!(until(p, 20.0, 1.0, |p| p.doing() != "keeps"), "it never ends");
}

#[test]
fn in_four_hundred_days_all_of_it_comes_one_thing_on_a_day() {
    for wide in [true, false] {
        let mut p = pet(GROWN);
        if !wide {
            // A phone: there is no room for its corner. What it gets is its own all the same.
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 390.0, h: 800.0, scale: 1.0 }];
            (p.spot, p.home) = (Vec2::new(195.0, 700.0), Vec2::new(195.0, 700.0));
        }
        p.memory.grow.gain(EGG);
        p.memory.grow.gain(SHELL);
        p.memory.deeds[find("gym").unwrap()].step = 40;
        let (mut most, mut shells, mut came) = (0, 0, vec![]);
        for day in 0..400u32 {
            p.tick(0.05, TEN.later(day as f64 * 86_400.0));
            p.memory.grow.days = day + 1;
            let (own, rings, tried) = (p.memory.grow.own.len(), p.memory.grow.came[1], p.memory.grow.late[0]);
            // (Every fourth day is enough to see them all: whatever has been missed comes on another day.)
            if day % 4 == 0 || (262..270).contains(&day) {
                for quiet in [1.0, 400.0] {
                    p.mood.level = 80.0;
                    if until(&mut p, 45.0, quiet, |p| p.doing() == "keeps") {
                        go(&mut p, 1.0);
                        ends(&mut p);
                    }
                }
            }
            let g = &p.memory.grow;
            let new = g.own.len() - own;
            most = most.max(new + usize::from(g.came[1] > rings && new == 0));
            came.extend(g.own[own..].iter().map(|no| (day, *no)));
            shells += u32::from(g.late[0] > tried);
        }
        let g = &p.memory.grow;
        assert!(g.has(YOU) && g.has(FLUFF) && came.iter().any(|c| (18..24).contains(&c.1)), "wide {wide}: {came:?}");
        assert!(g.came[1] == RINGS && most == 1 && came.iter().all(|c| c.0 >= 8 || c.1 >= 18), "wide {wide}: {:?}, {most} on a day, {came:?}", g.came);
        assert_eq!(shells, 1, "wide {wide}: once a year it tries its shell on");
        assert!(g.set.len() <= 4, "{:?}", g.set);
    }
}

#[test]
fn it_is_caught_when_somebody_comes() {
    let mut p = pet(GROWN);
    p.memory.grow.days = 20;
    p.memory.grow.came[1] = 1;
    p.memory.grow.late[1] = 99_999;
    assert!(!starts(&mut p, 1.0), "while they are there it does not");
    assert!(starts(&mut p, 310.0));
    until(&mut p, 30.0, 600.0, |_| false);
    assert!(p.doing() == "keeps" && !p.memory.grow.has(YOU), "it goes on while nobody comes");
    ends(&mut p);
    assert!(p.memory.grow.has(YOU) && p.memory.grow.set.contains(&YOU));
    // A pea: it was only counting. None is missing, and it leaves them alone for three days.
    let mut p = pet(GROWN);
    let peas = p.memory.grow.peas();
    go(&mut p, 5.0);
    assert!(starts(&mut p, 310.0));
    until(&mut p, 6.0, 600.0, |_| false);
    ends(&mut p);
    assert!(p.memory.grow.peas() == peas && p.memory.grow.late[1] > 0);
    go(&mut p, 1300.0);
    assert!(!starts(&mut p, 310.0));
}

#[test]
fn a_year_ahead_and_back_not_a_letter_is_different() {
    for kept in [GROWN, "gaga 1\nborn 1799000000\ntouched 345\nrope 37\n"] {
        let mut p = pet(kept);
        go(&mut p, 5.0);
        let was = p.save();
        p.command(id::AHEAD);
        assert!(p.memory.grow.has(YOU) && p.memory.grow.has(FLUFF));
        for (i, secs) in [4.0, 12.0, 4.0].into_iter().enumerate() {
            go(&mut p, secs);
            if i == 1 {
                p.mood.level = 80.0;
                until(&mut p, 20.0, 400.0, |p| p.doing() == "keeps");
            }
        }
        p.command(id::NOW);
        p.world.quiet = 1.0;
        // (But for the clock on the wall.)
        let lines = |s: &str| s.lines().filter(|l| !l.starts_with("last ")).map(str::to_string).collect::<Vec<_>>();
        let (a, b) = (lines(&was), lines(&p.save()));
        assert_eq!(a, b);
        go(&mut p, 5.0);
        assert!(!p.memory.grow.has(YOU));
    }
}

#[test]
fn every_film_ends_and_a_pinch_in_the_middle_of_it_does_no_harm() {
    let mut p = pet(GROWN);
    for with in ["you", "play", "peas", "fluff", "fluff:6", "made:18", "made:23", "shell", "shell:2", "egg"] {
        for cut in [None, Some(0.6), Some(2.4), Some(4.9)] {
            p.play(by_name("keeps", with).unwrap(), 0.2);
            if let Some(cut) = cut {
                go(&mut p, cut);
                p.frame();
                p.play(by_name("react", "").unwrap_or_else(|| by_name("idle", "").unwrap()), 0.1);
                go(&mut p, 0.4);
                p.frame();
                assert_ne!(p.doing(), "keeps", "{with}");
            } else {
                go(&mut p, 5.0);
                p.frame();
                ends(&mut p);
            }
            go(&mut p, 3.0);
        }
    }
}
