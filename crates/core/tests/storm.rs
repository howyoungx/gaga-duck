//! Everything at once: impatient hands, menus, jumping clocks, stutters. Whatever happens, the duck stays whole.
use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::menu::Item;
use gaga_core::pet::{Area, Pet, Pointer, World};
use gaga_core::util::{Now, Rng};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "common/honest.rs"]
mod honest;
use honest::Seen;

fn three_o_clock() -> Now {
    Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }
}

fn pet(seed: u64, born: bool) -> Pet {
    pet_at(seed, born, three_o_clock())
}

fn pet_at(seed: u64, born: bool, now: Now) -> Pet {
    let mut p = Pet::new(seed, now);
    p.areas = vec![
        Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 1.0 },
        Area { x: 1600.0, y: -200.0, w: 1920.0, h: 1160.0, scale: 1.5 },
    ];
    p.spot = Vec2::new(900.0, 700.0);
    if born {
        p.memory.born = now.unix - 1e6;
    }
    p.begin();
    p
}

fn check(p: &mut Pet, seen: &mut Seen, what: &str) {
    check_free(p, seen, what, f32::MAX);
}
/// `free`: for so long no hand has held it, and no screen has come or gone.
fn check_free(p: &mut Pet, seen: &mut Seen, what: &str, free: f32) {
    assert!(p.spot.is_finite() && p.mood.level.is_finite(), "{what}: lost itself");
    assert!((0.0..=100.0).contains(&p.mood.level), "{what}: mood {}", p.mood.level);
    let doing = p.doing();
    let off = p.keep(p.spot).distance(p.spot);
    // (Held by its far end a whole stage goes far into a corner, and what hangs on a hand goes with a screen that is unplugged.
    // Two seconds later it can be reached again, whatever happened.)
    assert!(off < 3.5 * p.unit() || free < 2.0, "{what}: {doing} is {off} pixels off the screens at {}", p.spot);
    let f = p.frame();
    assert_eq!((f.body.w, f.body.h), (f.air.w, f.air.h));
    seen.next(&f, what);
    // Nothing is cut off: the outermost pixels are empty.
    for (c, name) in [(f.body, "body"), (f.air, "air")] {
        let (w, h) = (c.w, c.h);
        let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
        for (x, y) in edge {
            assert!(c.px[y * w + x][3] == 0, "{what}: {doing} is cut off at {x},{y} of {w}x{h} ({name})");
        }
        // Colour is multiplied by alpha: never more of it than alpha.
        assert!(c.px.iter().all(|p| p[0].max(p[1]).max(p[2]) <= p[3]), "{what}: {doing}, {name}: colour above alpha");
    }
}

/// Thrown as hard as anybody can, unplugged, made bigger: a moment later it can be reached again.
#[test]
fn it_always_comes_back_onto_a_screen() {
    let mut r = Rng::new(9);
    for k in 0..40 {
        let mut p = pet(k + 1, true);
        let mut t = 0.0f64;
        let mut go = |p: &mut Pet, secs: f32| {
            for _ in 0..(secs * 60.0) as i32 {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, three_o_clock().later(t));
            }
        };
        go(&mut p, 1.0);
        let mut at = p.spot - Vec2::new(0.0, 0.8 * p.unit());
        // Only what has been drawn can be taken hold of.
        p.frame();
        assert!(p.pointer(Pointer::Down(at)), "throw {k}: the hand missed it");
        let way = Vec2::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize() * r.range(20.0, 120.0);
        for _ in 0..14 {
            at = (at + way).clamp(Vec2::new(0.0, -200.0), Vec2::new(3519.0, 959.0));
            p.pointer(Pointer::Move(at));
            go(&mut p, 1.0 / 60.0);
        }
        p.pointer(Pointer::Up(at));
        match k % 4 {
            0 => {
                p.areas.truncate(1);
                p.come_home();
            }
            1 => p.settings.size = 2,
            _ => {}
        }
        go(&mut p, 3.0);
        let off = p.keep(p.spot).distance(p.spot);
        // Landed at the edge it hides there, and peeps out: far enough to be reached, see moves.rs.
        let may = if p.doing() == "edge" { 1.9 * p.unit() } else { 1.0 };
        assert!(off < may, "throw {k}: still {off} pixels off the screens, {} at {}", p.doing(), p.spot);
        assert!(p.keep(p.home).distance(p.home) < 1.0, "throw {k}: its home is off the screens");
    }
}

fn ids(items: &[Item], to: &mut Vec<u32>) {
    for i in items {
        match i {
            Item::Do { id, on: true, .. } => to.push(*id),
            Item::Sub { items, .. } => ids(items, to),
            _ => {}
        }
    }
}

fn storm(seed: u64, secs: f32, start: Now) {
    let mut p = pet_at(seed, seed % 4 != 0, start);
    let mut r = Rng::new(seed * 77 + 5);
    let (mut t, mut wall) = (0.0f32, 0.0f64);
    let mut down = false;
    let (mut hand, mut seen) = (p.spot, Seen::default());
    let mut free = 0.0f32;
    while t < secs {
        // Mostly smooth, now and then a stutter.
        let dt = if r.chance(0.01) { r.range(0.1, 0.9) } else { 1.0 / 60.0 };
        t += dt;
        free = if down { 0.0 } else { free + dt };
        wall += dt as f64 + if r.chance(0.002) { 1800.0 } else { 0.0 };
        let unit = p.unit();
        if r.chance(0.03) {
            hand = p.spot + Vec2::new(r.range(-1.2, 1.2), r.range(-2.2, 0.3)) * unit;
        }
        if r.chance(0.3) {
            hand += Vec2::new(r.range(-40.0, 40.0), r.range(-40.0, 40.0));
        }
        if r.chance(0.002) {
            hand = Vec2::new(r.range(0.0, 3500.0), r.range(-200.0, 950.0));
        }
        // A real pointer never leaves the screens.
        let a = p.areas.iter().find(|a| a.holds(hand)).unwrap_or(&p.areas[0]);
        hand = hand.clamp(Vec2::new(a.x, a.y), Vec2::new(a.x + a.w, a.y + a.h));
        p.pointer(Pointer::Move(hand));
        if r.chance(0.06) {
            let e = if !down { Pointer::Down(hand) } else if r.chance(0.1) { Pointer::Lost } else { Pointer::Up(hand) };
            p.pointer(e);
            down = !down;
        }
        if r.chance(0.004) {
            let mut all = Vec::new();
            ids(&p.menu(), &mut all);
            let id = *r.pick(&all);
            p.command(id);
        }
        if r.chance(0.002) {
            p.world = World { quiet: r.range(0.0, 2000.0), typing: r.chance(0.3), hush: r.chance(0.2) };
        }
        if r.chance(0.0005) {
            // A screen is unplugged, and plugged in again.
            if p.areas.len() > 1 { p.areas.truncate(1) } else { p.areas.push(Area { x: 1600.0, y: 0.0, w: 1280.0, h: 720.0, scale: 1.25 }) }
            p.come_home();
            free = 0.0;
        }
        p.tick(dt, start.later(wall));
        p.cues();
        p.asks();
        if r.chance(0.12) {
            check_free(&mut p, &mut seen, &format!("seed {seed}, {t:.2} s"), free);
        }
    }
}

macro_rules! storms {
    ($($name:ident $k:literal)*) => { $(#[test] fn $name() { storm($k, 60.0, three_o_clock()) })* };
}
storms! { storm_1 1 storm_2 2 storm_3 3 storm_4 4 storm_5 5 storm_6 6 storm_7 7 storm_8 8 storm_9 9 storm_46 46 storm_59 59 storm_87 87 storm_121 121 storm_132 132 storm_143 143 }

/// Many more, every other one of them at bedtime; for the evening before something is given to people:
/// GAGA_STORMS=200-320 cargo test --profile quick -p gaga-core --test storm -- --ignored many
#[test]
#[ignore = "takes minutes"]
fn many_storms() {
    let range = std::env::var("GAGA_STORMS").unwrap_or("200-260".into());
    let (from, to) = range.split_once('-').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
    let (next, bad) = (AtomicU64::new(from), Mutex::new(Vec::new()));
    let bedtime = three_o_clock().later(7.48 * 3600.0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let k: u64 = next.fetch_add(1, Ordering::Relaxed);
                if k >= to {
                    break;
                }
                let start = if k % 2 == 1 { bedtime } else { three_o_clock() };
                if std::panic::catch_unwind(|| storm(k, 60.0, start)).is_err() {
                    bad.lock().unwrap().push(k);
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "these seeds fail: {bad:?}");
}

/// Hours as they really go by on one desk: every three minutes somebody pinches it three times, every ten they open its menu
/// and shut it again, and nothing else. What comes once in hours (a walk, a letter, a visit, getting up) comes here in its own
/// time; a storm of one minute never gets that far.
fn hours(seed: u64, secs: f64, start: Now) {
    let mut p = pet_at(seed, true, start);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1280.0, h: 800.0, scale: 1.0 }];
    p.spot = Vec2::new(860.0, 800.0);
    let (mut t, mut hand, mut minute, mut seen) = (0.0f64, 0.0f64, 0u64, Seen::default());
    while t < secs {
        let dt = 1.0 / p.wants().1.clamp(4.0, 60.0);
        t += dt as f64;
        p.world = World { quiet: (t - hand) as f32, typing: false, hush: false };
        p.tick(dt, start.later(t));
        p.cues();
        p.asks();
        check(&mut p, &mut seen, &format!("seed {seed}, {t:.1} s"));
        if t < minute as f64 * 60.0 {
            continue;
        }
        (minute, hand) = (minute + 1, t);
        let at = p.spot - Vec2::new(0.0, 0.9 * p.unit());
        if minute % 10 == 6 {
            let mut all = Vec::new();
            ids(&p.menu(), &mut all);
            assert!(!all.is_empty(), "seed {seed}, {t:.1} s: {} has no menu", p.doing());
        } else if minute % 3 == 2 {
            for _ in 0..3 {
                p.pointer(Pointer::Down(at));
                for i in 1..9 {
                    p.pointer(Pointer::Move(at + Vec2::new(14.0, -6.0) * (i as f32 / 8.0)));
                    t += 1.0 / 30.0;
                    p.tick(1.0 / 30.0, start.later(t));
                    check(&mut p, &mut seen, &format!("seed {seed}, {t:.1} s, a pinch"));
                }
                p.pointer(Pointer::Up(at + Vec2::new(14.0, -6.0)));
                for _ in 0..15 {
                    t += 1.0 / 30.0;
                    p.tick(1.0 / 30.0, start.later(t));
                    check(&mut p, &mut seen, &format!("seed {seed}, {t:.1} s, let go"));
                }
            }
        }
    }
}

/// GAGA_DAYS=0-24 cargo test --profile quick -p gaga-core --test storm -- --ignored whole_days
/// Eight hours each, beginning at another hour of the day every time.
#[test]
#[ignore = "takes a quarter of an hour"]
fn whole_days() {
    let range = std::env::var("GAGA_DAYS").unwrap_or("0-8".into());
    let (from, to) = range.split_once('-').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).unwrap();
    let (next, bad) = (AtomicU64::new(from), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            s.spawn(|| loop {
                let k: u64 = next.fetch_add(1, Ordering::Relaxed);
                if k >= to {
                    break;
                }
                let start = three_o_clock().later((k % 24) as f64 * 3600.0 + 900.0);
                if std::panic::catch_unwind(|| hours(k, 8.0 * 3600.0, start)).is_err() {
                    bad.lock().unwrap().push(k);
                }
            });
        }
    });
    let bad = bad.into_inner().unwrap();
    assert!(bad.is_empty(), "these seeds fail: {bad:?}");
}

/// Every act alone, at every size, and with somebody pinching all the time.
fn acts_part(part: usize) {
    let mut all: Vec<(&str, String)> = ["idle", "walk", "sleep", "gloom", "leave", "away", "back", "egg", "hello", "bye"].iter().map(|n| (*n, String::new())).collect();
    all.extend(["head", "cheek", "cheek2", "belly", "back", "butt", "wing", "wing2", "beak", "foot", "foot2", "tuft"].iter().map(|n| ("react", n.to_string())));
    all.extend((0..gaga_core::props::food::NAMES.len()).map(|i| ("feed", i.to_string())));
    all.extend([("rope", "alone".into()), ("rope", "game".into()), ("catch", String::new())]);
    all.extend(["left", "right"].iter().map(|w| ("edge", w.to_string())));
    all.extend(["low", "happy", "run"].iter().map(|w| ("walk", format!("-3,0,{w}"))));
    all.push(("follow", String::new()));
    all.extend([("sleep", "asleep".into()), ("wilt", String::new())]);
    all.extend(gaga_core::acts::gesture::ALL.iter().map(|n| ("gesture", n.to_string())));
    all.extend(gaga_core::acts::big::all().map(|n| ("big", n.to_string())));
    let sign = ["0", "3:4", "7:5", "13:6", "11:7", "turn:2", "stow", "report", "snap", "score:0", "score:1", "score:2", "hold:9:arms", "hold:3:peep", "hold:4:slip", "hold:0:read", "hold:6:wipe", "hold:5:doze", "hold:1:start"];
    all.extend(sign.iter().map(|w| ("sign", w.to_string())));
    for (k, (name, with)) in all.iter().enumerate().filter(|(k, _)| k % 6 == part) {
        let (mut p, mut seen) = (pet(k as u64 + 100, true), Seen::default());
        p.settings.size = (k / 6 % 3) as u8;
        p.play(acts::by_name(name, with).unwrap_or_else(|| panic!("no act {name} {with}")), 0.3);
        for i in 0..60 * 12 {
            if k / 6 % 2 == 1 && i % 50 == 25 {
                let at = p.spot + Vec2::new((i as f32 * 0.7).sin() * 0.5, -0.9 - (i as f32).cos() * 0.8) * p.unit();
                p.pointer(Pointer::Down(at));
                p.pointer(Pointer::Up(at));
            }
            p.tick(1.0 / 60.0, three_o_clock().later(i as f64 / 60.0));
            if i % 9 == 0 {
                check(&mut p, &mut seen, &format!("{name} {with}"));
            }
        }
    }
}
macro_rules! parts {
    ($($name:ident $k:literal)*) => { $(#[test] fn $name() { acts_part($k) })* };
}
parts! { every_act_stays_inside_its_picture_1 0 every_act_2 1 every_act_3 2 every_act_4 3 every_act_5 4 every_act_6 5 }

/// The bigger things it does by itself: to the end and at every size, or cut short with things in hand.
#[test]
fn films_stay_inside_their_pictures() {
    for name in acts::big::all() {
        for k in 0..12 {
            let (mut p, mut seen) = (pet(k as u64 + 300, true), Seen::default());
            p.settings.size = (k % 3) as u8;
            p.play(acts::by_name("big", name).expect("no such film"), 0.3);
            let whole = k < 3;
            let cut = if whole { 60 * 26 } else { 90 * k };
            for i in 0..cut + 24 {
                if i == cut {
                    p.play(acts::by_name("idle", "").expect("no idle"), 0.3);
                }
                p.tick(1.0 / 60.0, three_o_clock().later(i as f64 / 60.0));
                if i % 9 == 0 && whole || i + 1 >= cut && i % 3 == 0 {
                    check(&mut p, &mut seen, &format!("{name} {k}"));
                }
            }
        }
    }
}

/// On its egg, in all the ways this begins and ends; every third time with somebody pinching all the while.
#[test]
fn brooding_stays_inside_its_picture() {
    for (k, with) in ["12", "12:eat", "12:egg", "14:off", "5:back", "40:listen", "40:straight", "40:nod", "40:rock"].iter().enumerate() {
        let (mut p, mut seen) = (pet(k as u64 + 500, true), Seen::default());
        p.settings.size = (k % 3) as u8;
        p.play(acts::by_name("brood", with).expect("no such act"), 0.3);
        for i in 0..60 * 34 {
            if k % 3 == 2 && i % 50 == 25 {
                let at = p.spot + Vec2::new((i as f32 * 0.7).sin() * 0.5, -0.9 - (i as f32).cos() * 0.8) * p.unit();
                p.pointer(Pointer::Down(at));
                p.pointer(Pointer::Up(at));
            }
            p.tick(1.0 / 60.0, three_o_clock().later(i as f64 / 60.0));
            if i % 9 == 0 {
                check(&mut p, &mut seen, &format!("brood {with}, {:.2} s", i as f32 / 60.0));
            }
        }
    }
}
