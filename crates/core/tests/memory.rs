//! How much it keeps. The whole program has 25 MB; Windows takes about 3 of them for itself, and the pictures in the two
//! windows up to 1. (`studio memory` tells more.)
#[path = "common/heap.rs"]
mod heap;

use gaga_core::acts;
use gaga_core::glam::Vec2;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::util::Now;
use std::sync::Mutex;

#[global_allocator]
static HEAP: heap::Heap = heap::Heap;
/// Only one test counts at a time.
static COUNTS: Mutex<()> = Mutex::new(());

/// One day, and the most it keeps from one picture to the next in each part of it, in megabytes. Last, the most it has had
/// at any moment.
fn day(scale: f32) -> [f32; 7] {
    let before = heap::live();
    heap::peak();
    let mut now = Now { unix: 1.79e9, hour: 14, minute: 0, month: 12, day: 26, weekday: 6 };
    let mut p = Pet::new(1, now);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0 * scale, h: 1040.0 * scale, scale }];
    p.spot = Vec2::new(1500.0, 1000.0) * scale;
    p.memory.born = 1.78e9;
    p.come_home();
    let mut go = |p: &mut Pet, secs: f32| {
        let (mut t, mut most) = (0.0, 0);
        while t < secs {
            let dt = 1.0 / p.pace().max(1.0);
            (t, now) = (t + dt, now.later(dt as f64));
            p.world.quiet = 10.0;
            p.tick(dt, now);
            p.frame();
            most = most.max(heap::live() - before);
        }
        most as f32 / 1e6
    };
    let awake = go(&mut p, 20.0);
    p.play(acts::by_name("sleep", "asleep night").unwrap(), 0.0);
    go(&mut p, 5.0);
    let asleep = go(&mut p, 30.0);
    let at = p.spot - Vec2::new(0.4, 0.6) * p.unit();
    p.pointer(Pointer::Down(at));
    let pinched = go(&mut p, 0.5);
    p.pointer(Pointer::Up(at));
    p.play(acts::by_name("idle", "").unwrap(), 0.3);
    let gets_up = go(&mut p, 5.0);
    let up = go(&mut p, 5.0);
    assert_eq!(p.pages(), (0, 0, false));
    p.play(acts::by_name("sleep", "").unwrap(), 0.0);
    let to_bed = go(&mut p, 12.0);
    [awake, asleep, pinched, gets_up, up, to_bed, (heap::peak() - before) as f32 / 1e6]
}

#[test]
fn it_needs_little() {
    let _one = COUNTS.lock().unwrap_or_else(|e| e.into_inner());
    // (On a screen of twice the fineness each picture is four times as big.)
    for (scale, most) in [(1.0, [7.5, 17.5, 18.5, 28.5, 7.5, 28.5, 32.0]), (2.0, [11.0, 27.0, 29.0, 42.0, 11.0, 42.0, 48.0])] {
        let has = day(scale);
        println!("at {scale}: awake {:.1} MB, asleep {:.1}, pinched {:.1}, gets up {:.1}, up again {:.1}, goes to bed {:.1}, at most {:.1}", has[0], has[1], has[2], has[3], has[4], has[5], has[6]);
        assert!(has.iter().zip(most).all(|(a, b)| *a < b), "at {scale}: {has:.1?} MB, and no more than {most:?} may it be");
    }
}

/// Its bed is made while it walks there, a little in every picture. If much of it came at once, that picture would have to wait for
/// it, and everything would stand still. (How long it takes depends on the computer; how much is new in a picture does not.)
#[test]
fn no_picture_has_to_make_much_of_the_bed() {
    let _one = COUNTS.lock().unwrap_or_else(|e| e.into_inner());
    for (does, wide) in [(id::BED, 1920.0), (id::EVENING, 1920.0), (id::EVENING, 390.0)] {
        let mut now = Now { unix: 1.79e9, hour: 14, minute: 0, month: 12, day: 26, weekday: 6 };
        let mut p = Pet::new(1, now);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 1040.0, scale: 1.0 }];
        (p.spot, p.memory.born) = (Vec2::new(0.6 * wide, 1000.0), 1.78e9);
        p.come_home();
        let mut most = (0, 0.0);
        for n in 0..1500 {
            if n == 60 { p.command(does) }
            now = now.later(1.0 / 60.0);
            p.world.quiet = 10.0;
            let before = heap::live();
            heap::peak();
            p.tick(1.0 / 60.0, now);
            p.frame();
            let new = heap::peak() - before;
            if n >= 60 && new > most.0 { most = (new, (n - 60) as f32 / 60.0) }
        }
        assert!(p.asleep(), "{does}: not asleep yet");
        println!("{does}, {wide} wide: at most {:.1} MB in one picture, after {:.2} s", most.0 as f32 / 1e6, most.1);
        assert!(most.0 < 9_000_000, "{does}, {wide} wide: {:.1} MB in one picture, after {:.2} s", most.0 as f32 / 1e6, most.1);
    }
}
