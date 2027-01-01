//! Everything at once and in any order: fingers, the menu, films, other screens, clocks that jump, the power that goes.
//! Whatever has come over it: its numbers are sane, it is never stuck, and afterwards it is a duck like before.
//! A seed that fails is replayed with `SEED=17 cargo test --test attack_storm`; what it has found is a test of its own.
mod common;
use common::*;
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Pointer, World};
use gaga_core::util::Rng;

/// One thing that happens. Written down, so that a failure can be read.
#[derive(Clone, Debug)]
enum Blow {
    /// Seconds in short steps; in steps of so many seconds.
    Wait(f64),
    Quick(f64, f64),
    /// The clock jumps, and the wall alone.
    Leap(f64),
    Zone(f64),
    People(World),
    Choose(u32),
    Finger(Pointer),
    Screens(Vec<Area>),
    /// The program ends and starts again after so many seconds.
    Restart(f64),
    Mood(f32),
}

fn blow(r: &mut Rng, l: &mut Life) -> Blow {
    let near = |r: &mut Rng, l: &Life| l.p.spot + Vec2::new(r.range(-1.2, 1.2), r.range(-2.2, 0.3)) * l.p.unit();
    match r.below(20) {
        0..=3 => Blow::Wait(r.range(0.25, 6.0) as f64),
        4 | 5 => Blow::Quick(r.range(60.0, 3000.0) as f64, *r.pick(&[1.0, 5.0, 60.0])),
        6 => Blow::Leap(*r.pick(&[-86_400.0 * 400.0, -86_400.0, -3600.0, -30.0, 30.0, 400.0, 3600.0, 30_000.0, 86_400.0, 86_400.0 * 5.0, 86_400.0 * 400.0])),
        7 => Blow::Zone(*r.pick(&[0.0, 0.0, 1.0, -1.0, -13.0, 11.0, 5.5])),
        8 | 9 => Blow::People(World { quiet: *r.pick(&[0.0, 1.0, 1.0, 30.0, 100.0, 700.0, 9999.0]), typing: r.chance(0.2), hush: r.chance(0.2) }),
        10..=13 => {
            let c = choices(&l.p.menu());
            // Mostly what stands there, sometimes what stood there before.
            Blow::Choose(if r.chance(0.9) { r.pick(&c).0 } else { r.below(140) as u32 })
        }
        14 => Blow::Finger(Pointer::Down(near(r, l))),
        15 => Blow::Finger(Pointer::Move(near(r, l) + Vec2::new(r.range(-900.0, 900.0), r.range(-600.0, 300.0)) * r.chance(0.5) as u8 as f32)),
        16 => Blow::Finger(*r.pick(&[Pointer::Up(l.p.spot), Pointer::Up(l.p.spot), Pointer::Lost, Pointer::Key, Pointer::Away])),
        17 => Blow::Screens(match r.below(5) {
            0 => vec![Area { x: -1080.0, y: -500.0, w: 1080.0, h: 1880.0, scale: 1.5 }, DESK],
            1 => vec![Area { x: 0.0, y: 0.0, w: 3840.0, h: 2080.0, scale: 2.5 }],
            2 => vec![Area { x: 5.0, y: 5.0, w: 60.0, h: 60.0, scale: 1.0 }],
            _ => vec![DESK],
        }),
        18 => Blow::Restart(*r.pick(&[1.0, 60.0, 4000.0, 40_000.0, 400_000.0, -5000.0])),
        _ => Blow::Mood(*r.pick(&[0.0, 0.0, 10.0, 49.0, 100.0])),
    }
}

/// How long one act may take before we call it stuck (seconds).
fn patience(doing: &str, hidden: bool) -> f64 {
    match doing {
        // It has waved, and is not there.
        "bye" if hidden => f64::MAX,
        // As long as it takes, as long as fingers hold it, or until somebody finds it.
        "idle" | "nap" | "sleep" | "gloom" | "away" | "held" | "carry" | "egg" | "brood" | "edge" | "sign" | "melts" | "waits" => f64::MAX,
        // Sad, it sits down at its puddle again and again, until somebody is kind.
        "low" => f64::MAX,
        // Games wait for people, but not for ever; and a storm may press now and then.
        "rope" | "catch" => 1200.0,
        // All alone it goes on with its secret for a quarter of an hour (grow/later.rs).
        "keeps" => 1000.0,
        _ => 400.0,
    }
}

struct Storm {
    l: Life,
    since: (f64, &'static str),
}

impl Storm {
    fn step(&mut self, dt: f64) {
        let l = &mut self.l;
        l.step(dt);
        // While somebody types it may wait where it is.
        self.since.0 += if l.p.world.typing { 0.0 } else { dt.min(0.25) };
        if l.p.doing() != self.since.1 {
            self.since = (0.0, l.p.doing());
        }
        assert!(self.since.0 < patience(self.since.1, l.p.hidden), "stuck in {}", self.since.1);
        assert!(l.p.spot.is_finite() && l.p.home.is_finite() && (10.0..2000.0).contains(&l.p.unit()), "{} {}", l.p.spot, l.p.unit());
        // What breaks in its springs stays broken, and would show only when somebody lifts it.
        let p = l.p.pose();
        assert!([p.hips, p.lean, p.head, p.crane].iter().all(|v| v.is_finite()) && p.at.is_finite() && p.squash.is_finite(), "{} {p:?}", l.p.doing());
        assert!((0.0..=100.0).contains(&l.level()) && (0.0..=60.0).contains(&l.p.pace()), "{} {}", l.level(), l.p.pace());
        assert!(l.p.gone().is_none() || matches!(l.p.doing(), "leave" | "away" | "back"), "it is away and does {}", l.p.doing());
        assert!(l.p.gone().is_some() || l.p.doing() != "away", "it is here and does nothing but be away");
        for a in std::mem::take(&mut l.asked) {
            match a {
                Ask::Hide => l.p.hidden = true,
                Ask::Show => l.p.hidden = false,
                Ask::Quit => l.restart(5.0),
                _ => {}
            }
        }
    }
    fn go(&mut self, secs: f64, step: f64) {
        for _ in 0..(secs / step).ceil() as usize {
            self.step(step);
        }
    }
    fn suffer(&mut self, b: &Blow) {
        let l = &mut self.l;
        match b.clone() {
            Blow::Wait(s) => return self.go(s, 0.25),
            Blow::Quick(s, step) => return self.go(s, step),
            Blow::Leap(s) => l.now = l.now.later(s),
            Blow::Zone(h) => l.wall = h * HOUR,
            Blow::People(w) => l.p.world = w,
            Blow::Choose(i) => l.p.command(i),
            Blow::Finger(e) => {
                l.p.pointer(e);
            }
            Blow::Screens(a) => {
                l.p.areas = a;
                l.p.spot = l.p.home;
                l.p.come_home();
            }
            Blow::Restart(s) => l.restart(s),
            Blow::Mood(m) => l.p.mood.set(m),
        }
        self.step(0.25);
    }
    /// The sun comes out again: everything is as it was, and so is it.
    fn calm(&mut self) {
        let l = &mut self.l;
        l.p.pointer(Pointer::Lost);
        // Far from any stage: that is how people end a game.
        l.p.pointer(Pointer::Move(Vec2::new(-9000.0, 0.0)));
        l.p.world = there(1.0);
        l.p.areas = vec![DESK];
        l.p.come_home();
        l.p.command(id::NOW);
        self.step(0.25);
        sane(&self.l, "after the storm");
        self.l.p.command(id::SHOW);
        self.go(500.0, 0.25);
        // When the egg of quiet company opens, the duck stands beside it for a while: not where its belly is looked for.
        for _ in 0..240 {
            if self.l.p.doing() == "brood" && self.l.p.brooding().is_none() {
                self.step(0.25);
            }
        }
        let l = &mut self.l;
        assert!(!l.p.hidden);
        if l.p.gone().is_none() {
            let touched = l.p.memory.touched;
            // (Gloomy it lies flat, and beside its place where the screen ends: there is only air where its belly would be.)
            let q = if l.p.doing() == "gloom" { target(&mut l.p, DESK) } else { l.belly() };
            let q = common::takes_hold(l, q);
            self.go(0.5, 0.25);
            self.l.p.pointer(Pointer::Up(q));
            assert_eq!(self.l.p.memory.touched, touched + 1, "it does {}", self.l.p.doing());
        }
        self.go(5.0, 0.25);
        self.l.p.command(id::QUIT);
        let mut quits = false;
        for _ in 0..12 {
            self.l.step(0.25);
            quits |= self.l.asked.contains(&Ask::Quit);
        }
        assert!(quits, "it does not go, it does {}", self.l.p.doing());
    }
}

/// What the storms have found, each as short as it can be.
///
/// One act was over in the very moment in which it was lifted off the desktop: it did the next thing, in mid-air.
#[test]
fn lifted_just_when_an_act_is_over_it_is_carried_all_the_same() {
    let mut l = Life::new(at(0, 15, 0));
    for i in 0..8 {
        l.again(at(0, 15, 0), None);
        l.go(3.0);
        l.p.play(Box::new(gaga_core::acts::idle::Idle::new(1.0)), 0.0);
        let q = l.belly();
        l.p.pointer(Pointer::Down(q));
        for _ in 0..i {
            l.step(0.25);
        }
        l.p.pointer(Pointer::Move(q - Vec2::new(0.0, 300.0)));
        l.step(0.25);
        assert_eq!(l.p.doing(), "carry", "after {i} quarters of a second");
        l.p.pointer(Pointer::Lost);
        l.go(4.0);
        assert!(!matches!(l.p.doing(), "carry" | "drop"));
    }
}

/// The clock on the wall was set back while the time machine was on: back in the present, what had been kept lay a year
/// ahead, and it neither went away nor stopped feeling moody until then.
#[test]
fn a_clock_set_back_reaches_what_the_time_machine_keeps_too() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.home(l.now);
    l.p.memory.home = l.now.unix - 50.0 * HOUR;
    l.p.command(id::HOURS);
    l.go(1.0);
    l.now = l.now.later(-365.0 * 24.0 * HOUR);
    l.go(1.0);
    l.p.command(id::NOW);
    l.go(1.0);
    sane(&l, "a year back");
    assert!((l.now.unix - l.p.memory.home - 50.0 * HOUR).abs() < 60.0, "home {} s ago", l.now.unix - l.p.memory.home);
}

/// So many blows each, one storm after the other.
fn storm(seeds: std::ops::Range<u64>, blows: usize) {
    let only = std::env::var("SEED").ok().and_then(|s| s.parse::<u64>().ok());
    let mut s = Storm { l: Life::new(at(0, 9, 0)), since: (0.0, "") };
    for seed in seeds {
        if only.is_some_and(|o| o != seed) {
            continue;
        }
        let mut r = Rng::new(seed);
        s.l.again(at(r.below(7) as i64, r.below(24) as i64, r.below(60) as i64), None);
        s.since = (0.0, "");
        let mut log = Vec::new();
        let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for _ in 0..blows {
                let b = blow(&mut r, &mut s.l);
                log.push(b);
                let b = log.last().unwrap();
                s.suffer(b);
            }
            log.push(Blow::Wait(0.0));
            s.calm();
        }));
        if let Err(e) = ok {
            eprintln!("seed {seed}, blow {}:", log.len());
            for b in &log[log.len().saturating_sub(if only.is_some() { 9999 } else { 14 })..] {
                eprintln!("  {b:?}");
            }
            std::panic::resume_unwind(e);
        }
    }
}

#[test]
fn it_outlives_every_storm_1() {
    storm(0..25, 150);
}
#[test]
fn it_outlives_every_storm_2() {
    storm(25..50, 150);
}
#[test]
fn it_outlives_every_storm_3() {
    storm(50..75, 150);
}
#[test]
fn it_outlives_a_very_long_storm() {
    storm(1000..1003, 1200);
}
/// For the hunt: `FROM=5000 SEEDS=2000 cargo test --test attack_storm -- --ignored`.
#[test]
#[ignore]
fn it_outlives_as_many_storms_as_you_like() {
    let n = |k: &str, or: u64| std::env::var(k).map_or(or, |s| s.parse().unwrap());
    let from = n("FROM", 2000);
    storm(from..from + n("SEEDS", 100), 200);
}

/// Two pictures at the same moment, or seconds apart, while fingers pull at it: some browsers do that. No number may come
/// out of it that is none: such a duck would never be seen again.
#[test]
fn moments_of_no_length_and_very_long_ones() {
    let steps = [0.0, 0.0, 1e-6, 1e-4, 1.0 / 240.0, 1.0 / 144.0, 1.0 / 60.0, 1.0 / 30.0, 0.1, 0.25, 0.5, 2.0, 20.0];
    for seed in 0..60 {
        let mut r = Rng::new(seed);
        let mut l = Life::new(at(0, 15, 0));
        let mut log = Vec::new();
        for i in 0..400 {
            let b = match r.below(12) {
                0 | 1 => Blow::Finger(Pointer::Down(l.p.spot + Vec2::new(r.range(-0.6, 0.6), r.range(-1.7, 0.0)) * l.p.unit())),
                2..=5 => Blow::Finger(Pointer::Move(l.p.spot + Vec2::new(r.range(-500.0, 500.0), r.range(-500.0, 300.0)))),
                6 => Blow::Finger(Pointer::Up(l.p.spot)),
                7 if i % 20 == 0 => Blow::Choose(r.pick(&choices(&l.p.menu())).0),
                _ => Blow::Wait(*r.pick(&steps)),
            };
            match b {
                Blow::Finger(p) => drop(l.p.pointer(p)),
                Blow::Choose(id) => l.p.command(id),
                Blow::Wait(s) => l.step(s),
                _ => {}
            }
            log.push(b);
            if i % 50 == 0 {
                l.p.frame();
            }
            let p = l.p.pose();
            let sane = l.p.spot.is_finite() && l.p.home.is_finite() && l.p.unit().is_finite() && p.at.is_finite() && p.head.is_finite() && p.yaw.is_finite();
            assert!(sane, "seed {seed}: at {} at home {} it does {} after {:?}", l.p.spot, l.p.home, l.p.doing(), &log[log.len().saturating_sub(12)..]);
        }
    }
}
