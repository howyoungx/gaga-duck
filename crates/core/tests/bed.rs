//! The bed: it fits into its picture, it gives way to fingers, and it ends with the night.
use gaga_core::acts::by_name;
use gaga_core::glam::Vec2;
use gaga_core::pet::{Area, Pet, Pointer};
use gaga_core::util::Now;

const NOON: Now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };

fn pet(with: &str) -> Pet {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    p.spot = Vec2::new(800.0, 600.0);
    p.play(by_name("sleep", with).unwrap(), 0.0);
    p
}

fn run(p: &mut Pet, from: f32, secs: f32, mut each: impl FnMut(&mut Pet, usize)) {
    for f in 0..(secs * 30.0) as usize {
        p.tick(1.0 / 30.0, Now { unix: NOON.unix + (from + f as f32 / 30.0) as f64, ..NOON });
        each(p, f);
    }
}

#[test]
fn nothing_touches_the_edge_of_the_picture() {
    let mut p = pet("tuck night");
    run(&mut p, 0.0, 22.0, |p, n| {
        if n % 5 > 0 { return }
        // While it says something there is a bubble over it.
        let talks = p.words().is_some();
        let f = p.frame();
        // (Awake it lifts its head.)
        assert!(n < 240 || talks || f.body.w <= 400 && f.body.h <= 300, "{}x{}", f.body.w, f.body.h);
        for c in [f.body, f.air] {
            for (i, q) in c.px.iter().enumerate() {
                let (x, y) = (i % c.w, i / c.w);
                assert!(q[3] == 0 || x > 0 && y > 0 && x < c.w - 1 && y < c.h - 1, "at {x},{y} in picture {n}");
            }
        }
    });
}

/// However big the picture is, the lamp's glow is the same, and all of it is on it.
#[test]
fn the_glow_of_the_lamp_is_whole_and_does_not_jump() {
    let mut p = pet("asleep night");
    // The air left of the bed, by its place on the desktop: colour and strength of everything that is not quite clear.
    let mut look = |from: f32, secs: f32| -> (usize, Vec<(i32, i32, [u8; 4])>) {
        run(&mut p, from, secs, |_, _| {});
        let spot = p.spot;
        let f = p.frame();
        let near = (spot.x - 120.0) as i32;
        let all = f.air.px.iter().enumerate().map(|(i, q)| (f.x + (i % f.air.w) as i32, f.y + (i / f.air.w) as i32, *q));
        (f.air.w, all.filter(|q| q.0 < near && q.2[3] > 0).collect())
    };
    let (wide, a) = look(0.0, 0.3);
    let (narrow, b) = look(0.3, 1.0);
    assert!(wide > narrow, "both are {wide} wide");
    assert!(a.len() > 3000, "only {} pixels glow", a.len());
    assert!(a == b, "{} pixels in the wide picture, {} in the narrow one", a.len(), b.len());
}

#[test]
fn the_quilt_gives_way_and_comes_back() {
    let mut p = pet("asleep day");
    run(&mut p, 0.0, 1.0, |_, _| {});
    // The belly, under the quilt.
    let at = p.spot + Vec2::new(0.22, -0.74) * p.unit();
    // The same piece of the desktop, however big the picture is just now.
    let look = |p: &mut Pet| -> Vec<[u8; 4]> {
        let spot = p.spot;
        let f = p.frame();
        let (x, y) = ((spot.x as i32 - 200 - f.x) as usize, (spot.y as i32 - 210 - f.y) as usize);
        (0..300).flat_map(|j| f.body.px[(y + j) * f.body.w + x..][..380].to_vec()).collect()
    };
    let far = |a: &[[u8; 4]], b: &[[u8; 4]]| a.iter().zip(b).filter(|(a, b)| (0..3).any(|i| a[i].abs_diff(b[i]) > 24)).count();
    let before = look(&mut p);
    p.pointer(Pointer::Move(at));
    assert!(p.pointer(Pointer::Down(at)));
    p.pointer(Pointer::Move(at + Vec2::new(0.0, 30.0)));
    run(&mut p, 1.0, 0.4, |_, _| {});
    let held = far(&before, &look(&mut p));
    p.pointer(Pointer::Up(at + Vec2::new(0.0, 30.0)));
    run(&mut p, 1.4, 4.6, |_, _| {});
    // One breath later everything lies as before.
    let after = far(&before, &look(&mut p));
    assert!(held > 3000, "only {held} pixels changed");
    assert!(after < held / 4, "{after} pixels are still out of place, {held} were");
    assert_eq!(p.doing(), "sleep");
}

#[test]
fn it_gets_up_when_the_night_is_over() {
    let mut p = pet("asleep");
    run(&mut p, 0.0, 12.0, |_, _| {});
    assert_ne!(p.doing(), "sleep");
}
