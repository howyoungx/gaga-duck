//! The night: all the way to bed, what people can do to it while it sleeps, and up again in the morning.
mod common;
use common::*;
use gaga_core::acts::by_name;
use gaga_core::brain::Wish;
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::lines::{lines, Say};
use gaga_core::look;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Cursor, Pointer, World};
use gaga_core::synth::Sound;
use gaga_core::util::Rng;

const FRAME: f64 = 1.0 / 30.0;

/// It is up in the middle of the evening, stands here, and goes to bed now.
fn evening(area: Area, spot: Vec2, hour: i64) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.areas = vec![area];
    l.p.spot = spot;
    l.p.home = spot;
    l.p.come_home();
    l.now = at(0, hour, 45);
    l.p.now = l.now;
    // Somebody has just stroked it: else it would do all this without a sound.
    let q = l.belly();
    tap(&mut l, q);
    l.p.play(by_name("sleep", "").unwrap(), 0.3);
    l.forget();
    l
}
fn desk() -> Life {
    evening(DESK, Vec2::new(900.0, 1030.0), 23)
}
/// In bed since long ago.
fn asleep(hour: i64, minute: i64) -> Life {
    let mut l = Life::new(at(1, hour, minute));
    l.step(FRAME);
    assert!(l.p.asleep(), "at {hour}:{minute} it does {}", l.p.doing());
    l.forget();
    l
}
/// Until it is so, but no longer than that. How long it took.
fn until(l: &mut Life, most: f64, so: impl Fn(&Life) -> bool) -> f64 {
    let from = l.now.unix;
    while !so(l) {
        assert!(l.now.unix - from < most, "after {most} s it does {}, asleep: {}", l.p.doing(), l.p.asleep());
        l.step(FRAME);
    }
    l.now.unix - from
}
fn secs(l: &mut Life, long: f64) {
    for _ in 0..(long / FRAME).round() as usize {
        l.step(FRAME);
    }
}
/// The sounds of so many seconds.
fn hears(l: &mut Life, long: f64) -> Vec<Sound> {
    let mut o = Vec::new();
    for _ in 0..(long / FRAME).round() as usize {
        l.now = clock(l.now.unix + FRAME);
        l.p.tick(FRAME as f32, l.now);
        o.extend(l.p.cues().iter().map(|c| c.sound));
    }
    o
}
/// A place on its stage (duck units from its spot, y up).
fn on(l: &Life, x: f32, y: f32) -> Vec2 {
    l.p.spot + Vec2::new(x, -y) * l.p.unit()
}
fn tap(l: &mut Life, q: Vec2) {
    l.p.pointer(Pointer::Move(q));
    l.p.pointer(Pointer::Down(q));
    l.step(FRAME);
    l.p.pointer(Pointer::Up(q));
}
/// The part of the desktop that its picture covers: left, top, right, bottom. What is as thin as a shadow does not count.
fn covers(l: &mut Life) -> [f32; 4] {
    let f = l.p.frame();
    let (w, h) = (f.body.w, f.body.h);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for y in 0..h {
        let row = &f.body.px[y * w..][..w];
        let Some(a) = row.iter().position(|q| q[3] > 200) else { continue };
        let z = w - row.iter().rev().position(|q| q[3] > 200).unwrap();
        b = [b[0].min((f.x + a as i32) as f32), b[1].min((f.y + y as i32) as f32), b[2].max((f.x + z as i32) as f32), b[3].max((f.y + y as i32 + 1) as f32)];
    }
    b
}

/// How many pixels of its picture are what is left of a bubble: drops, or the damp spots they make (see `Sleep::drops`).
fn water(l: &mut Life) -> [usize; 2] {
    let mut much = [0; 2];
    for q in &l.p.frame().air.px {
        let [r, g, b, a] = q.map(|v| v as i32);
        // (Its colour, however thin it lies there.)
        let is = |c: i32| a > 40 && [(r, c >> 16), (g, c >> 8 & 255), (b, c & 255)].iter().all(|(v, of)| (v * 255 / a - of).abs() < 12);
        if is(0x51688C) { much[1] += 1 } else if is(0x9ED8FF) || is(0x4FA3E8) { much[0] += 1 }
    }
    much
}

/// Nothing of it is cut off: the outermost pixels of the picture are empty.
fn whole(l: &mut Life, when: &str) {
    let doing = l.p.doing();
    let f = l.p.frame();
    for c in [f.body, f.air] {
        let (w, h) = (c.w, c.h);
        let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
        let cut: Vec<_> = edge.filter(|(x, y)| c.px[y * w + x][3] > 0).collect();
        assert!(cut.is_empty(), "{when}: {doing} is cut off at {:?} of {w}x{h}", cut[0]);
    }
}

/// Rug, bed and duck, from the moment the bed is there until it has been put away.
#[test]
fn the_whole_bed_stays_on_its_screen() {
    let screen = Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 1.0 };
    let second = Area { x: -1280.0, y: 100.0, w: 1280.0, h: 700.0, scale: 1.0 };
    for (size, area, x, y) in [
        (1, screen, 1500.0, 850.0),
        (1, screen, 90.0, 850.0),
        (1, screen, 800.0, 300.0),
        (1, second, -80.0, 790.0),
        (0, screen, 1510.0, 850.0),
        (2, screen, 1450.0, 840.0),
        (2, screen, 150.0, 840.0),
    ] {
        let mut l = evening(area, Vec2::new(x, y), 23);
        l.p.settings.size = size;
        let home = l.p.home;
        let start = l.now.unix;
        let (mut worst, mut came) = ((0.0f32, 0.0, [0.0; 4]), None);
        let mut look = |l: &mut Life| {
            for _ in 0..2 { l.step(FRAME) }
            let [a, b, c, d] = covers(l);
            // So wide is no duck. (The bed falls down from above.)
            if c - a < 2.7 * l.p.unit() { return }
            let falls = l.now.unix - *came.get_or_insert(l.now.unix) < 0.6;
            let off = [area.x - a, if falls { 0.0 } else { area.y - b }, c - area.x - area.w, d - area.y - area.h];
            for v in off { if v > worst.0 { worst = (v, l.now.unix, off) } }
        };
        while !l.p.asleep() {
            look(&mut l);
            assert!(l.now.unix - start < 30.0, "it is not in bed yet: {:?}", l.did);
        }
        // And up again, and home.
        l.now = at(1, 7, 31);
        while l.p.doing() == "sleep" {
            look(&mut l);
            assert!(l.now.unix - at(1, 7, 31).unix < 15.0, "it does not get up");
        }
        // (For a moment it is pressed a little flat as it hits the floor.)
        assert!(worst.0 < 8.0, "size {size}, from {x},{y}: {:?} pixels are off the screen (left, top, right, bottom) after {} s", worst.2, worst.1 - start);
        until(&mut l, 12.0, |l| l.p.spot.distance(home) < 2.0);
        assert_eq!(l.p.home, home, "its home has moved");
    }
}

/// On its way to bed everything becomes twice as big: a game is over, or somebody has chosen another size. The bed goes
/// where there is room for it as big as it is going to be, and in the morning it is at home all the same.
#[test]
fn the_bed_stays_on_its_screen_while_it_grows() {
    let screen = Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 0.7 };
    for (x, after) in [(1540.0, 0.05), (1540.0, 1.5), (1540.0, 4.0), (1540.0, 9.0), (1540.0, 15.0), (60.0, 0.05), (60.0, 9.0)] {
        let mut l = evening(screen, Vec2::new(x, 850.0), 23);
        let home = l.p.home;
        secs(&mut l, after);
        let bed = l.p.spot;
        l.p.areas[0].scale = 1.4;
        secs(&mut l, 1.2);
        let mut jumps = 0.0f32;
        loop {
            let [a, b, c, d] = covers(&mut l);
            let worst = (-a).max(-b).max(c - screen.w).max(d - screen.h);
            assert!(worst < 15.0, "from {x}, bigger after {after} s (then at {bed}): {worst} pixels are off the screen, at {}", l.p.spot);
            if l.p.asleep() { break }
            for _ in 0..6 {
                let was = l.p.spot;
                l.step(FRAME);
                jumps = jumps.max(l.p.spot.distance(was));
            }
        }
        // (It hops into its bed, but nothing ever leaps across the screen.)
        assert!(jumps < 0.5 * l.p.unit(), "from {x}, bigger after {after} s: {jumps} pixels at once");
        l.now = at(1, 7, 31);
        // (As big as it is now, it cannot stand quite so near the edge.)
        until(&mut l, 40.0, |l| l.p.doing() != "sleep" && l.p.spot.distance(home) < 0.9 * l.p.unit());
    }
}

/// A telephone is too narrow for a bed: then its face and the pillow come first.
#[test]
fn on_a_narrow_screen_its_face_can_be_seen() {
    let phone = Area { x: 0.0, y: 0.0, w: 390.0, h: 760.0, scale: 1.0 };
    let mut l = evening(phone, Vec2::new(300.0, 700.0), 23);
    until(&mut l, 26.0, |l| l.p.asleep());
    secs(&mut l, 1.0);
    for x in [-0.5, 0.0, 0.5] {
        let q = l.p.where_is(Vec3::new(x, look::EYE[1], 0.3));
        assert!(phone.holds(q), "a part of its face is at {q}");
    }
    let [left, ..] = covers(&mut l);
    assert!(left > -80.0, "the pillow is off the screen, at {left}");
}

#[test]
fn it_is_asleep_after_seventeen_seconds_or_four() {
    let bed = |l: &mut Life| {
        for _ in 0..200 {
            if hears(l, FRAME).contains(&Sound::Bed) { return }
        }
        panic!("no bed has come down");
    };
    let mut l = desk();
    l.p.pointer(Pointer::Move(Vec2::new(10.0, 10.0)));
    bed(&mut l);
    // The bed has fallen for half a second by then.
    let whole = until(&mut l, 20.0, |l| l.p.asleep()) + 0.5;
    assert!((14.0..=17.0).contains(&whole), "the evening takes {whole} s");
    // A tap at any moment.
    for wait in [0.5, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0] {
        let mut l = desk();
        bed(&mut l);
        secs(&mut l, wait);
        let q = l.belly();
        tap(&mut l, q);
        let short = until(&mut l, 6.0, |l| l.p.asleep());
        assert!(short <= 4.5, "tapped {wait} s after the bed came down, it takes {short} s more");
    }
}

/// The same from the button of the time machine on, as people count it, in each size and wherever it stands. From the edge of
/// the screen it has to walk first, for there has to be room for all of the bed.
#[test]
fn from_the_button_on_it_takes_seventeen_seconds_too() {
    for size in 0..3 {
        for (x, most) in [(100.0, 17.9), (960.0, 17.9), (1500.0, 17.9), (1840.0, 19.0)] {
            let mut l = Life::new(at(0, 15, 0));
            l.p.areas = vec![DESK];
            l.p.settings.size = size;
            l.p.spot = Vec2::new(x, 1030.0);
            l.p.home = l.p.spot;
            l.p.come_home();
            secs(&mut l, 1.0);
            l.p.command(id::EVENING);
            let whole = until(&mut l, 30.0, |l| l.p.asleep());
            assert!((16.0..=most).contains(&whole), "size {size}, from {x} it takes {whole} s");
        }
    }
}

/// Started at three at night, or woken from standby, it lies there at once; nothing is played that nobody has seen begin.
#[test]
fn in_the_middle_of_the_night_it_is_in_bed_already() {
    let mut l = asleep(3, 0);
    let lies = covers(&mut l);
    assert!(lies[2] - lies[0] > 300.0, "there is no bed: {lies:?}");
    assert!(lies[0] >= DESK.x && lies[3] <= DESK.y + DESK.h, "{lies:?}");
    // The computer sleeps in the middle of the evening.
    let mut l = desk();
    secs(&mut l, 6.0);
    assert!(!l.p.asleep());
    l.now = clock(l.now.unix + 3.0 * HOUR);
    secs(&mut l, 0.2);
    assert!(l.p.asleep(), "three hours later it still goes to bed");
}

#[test]
fn no_poking_wakes_it() {
    let mut l = asleep(23, 30);
    secs(&mut l, 1.0);
    let mut open = 0;
    let mut turned = false;
    for i in 0..10 {
        let q = on(&l, -0.2 + 0.03 * i as f32, 0.95);
        let before = covers(&mut l);
        l.p.pointer(Pointer::Move(q));
        l.p.pointer(Pointer::Down(q));
        assert_eq!(covers(&mut l), before);
        l.step(FRAME);
        l.p.pointer(Pointer::Up(q));
        for _ in 0..9 {
            l.step(FRAME);
            let eyes = l.p.pose().face.eye.iter().filter(|e| e.upper > -0.5).count();
            assert!(eyes < 2, "both its eyes are open");
            open += eyes;
        }
        turned |= l.p.pose().head.y.abs() > 1.2;
        assert!(l.p.asleep(), "{} pokes, and it does {}", i + 1, l.p.doing());
    }
    assert!(open > 5, "it does not even look");
    assert!(turned, "it does not turn its back to them");
    secs(&mut l, 5.0);
    assert!(l.p.pose().face.eye.iter().all(|e| e.upper < -0.5), "its eye is still open");
    assert!(l.said.len() < 3, "{:?}", l.said);
}

/// The flesh goes in where the finger is, in the very next picture; and grunts.
#[test]
fn asleep_it_is_as_soft_as_ever() {
    let mut l = asleep(23, 30);
    secs(&mut l, 1.0);
    let cheek = l.p.where_is(Vec3::new(-0.45, 1.05, 0.5));
    let see = |l: &mut Life| l.p.frame().body.px.to_vec();
    let before = see(&mut l);
    l.p.pointer(Pointer::Move(cheek));
    assert!(l.p.pointer(Pointer::Down(cheek)));
    let heard = hears(&mut l, 2.0 * FRAME);
    let after = see(&mut l);
    // (The picture grows a little for that.)
    assert!(before.len() != after.len() || before.iter().zip(&after).filter(|(a, b)| a != b).count() > 300, "nothing gives way");
    assert!(heard.contains(&Sound::Hum), "{heard:?}");
}

#[test]
fn the_lamp_can_be_switched_off_and_on() {
    let mut l = asleep(23, 30);
    secs(&mut l, 1.0);
    let bright = |l: &mut Life| {
        let f = l.p.frame();
        f.body.px.iter().filter(|q| q[3] > 200).map(|q| q[0] as f64).sum::<f64>() / f.body.px.iter().filter(|q| q[3] > 200).count() as f64
    };
    let on_ = bright(&mut l);
    let lamp = on(&l, -1.56, 0.81);
    l.p.pointer(Pointer::Move(lamp));
    assert!(l.p.pointer(Pointer::Down(lamp)));
    let heard = hears(&mut l, 0.1);
    l.p.pointer(Pointer::Up(lamp));
    assert!(heard.contains(&Sound::Switch), "{heard:?}");
    secs(&mut l, 2.0);
    let off = bright(&mut l);
    assert!(off < 0.9 * on_, "with the lamp off it is as bright as {off}, before {on_}");
    tap(&mut l, lamp);
    secs(&mut l, 2.0);
    assert!((bright(&mut l) / on_ - 1.0).abs() < 0.04, "{} and not {on_}", bright(&mut l));
    assert!(l.p.asleep());
}

/// It kicks its quilt off; whoever covers it up again is kind.
#[test]
fn it_can_be_tucked_in() {
    // Wherever they take hold of the quilt: by its turned-down head on the left, in the middle, on the right, or by the
    // patchwork below.
    for (x, y) in [(-0.25, 0.45), (0.16, 0.73), (0.78, 0.92), (0.56, 0.60), (1.10, 0.59)] {
        let mut l = asleep(23, 30);
        l.p.play(by_name("sleep", "kicks").unwrap(), 0.0);
        secs(&mut l, 3.0);
        // (The bed is made when it is first drawn.)
        l.p.frame();
        l.forget();
        l.p.mood.set(50.0);
        // From the foot of the bed to its chin.
        let from = on(&l, x, y);
        l.p.pointer(Pointer::Move(from));
        assert!(l.p.pointer(Pointer::Down(from)), "nothing is there at {x} {y}");
        for i in 0..=20 {
            l.p.pointer(Pointer::Move(from + Vec2::new(-0.64, -0.77) * l.p.unit() * (i as f32 / 20.0)));
            l.step(FRAME);
        }
        l.p.pointer(Pointer::Up(from + Vec2::new(-0.64, -0.77) * l.p.unit()));
        secs(&mut l, 1.2);
        assert!(l.said.iter().any(|s| lines(Say::TuckedIn).iter().any(|t| t.0 == s.1)), "drawn from {x} {y} the quilt does not come up: {:?}", l.said);
        assert!(l.level() > 50.5, "it does it no good: {}", l.level());
        assert!(l.p.asleep());
    }
}

/// Asleep, it can be carried off by the wood of its bed as by the rug: board, heart, post and side that are nearer to us, and
/// the floor under them. Its tail is behind all that, but nobody pinches it through the wood; and a tap there wakes nothing.
#[test]
fn by_its_wood_the_whole_bed_comes_along() {
    let mut l = asleep(23, 30);
    secs(&mut l, 1.0);
    let wood = [("the rug", -1.30, -0.60), ("the slippers", -1.20, -0.45), ("the heart", 0.67, -0.27), ("the board", 0.10, -0.40), ("its right end", 1.20, 0.10), ("the near post", -0.38, -0.25), ("the near side", -0.87, -0.06), ("the floor under it", 0.30, -0.63)];
    for (what, x, y) in wood {
        for far in [0.0, 150.0] {
            l.p.frame();
            let (from, spot) = (on(&l, x, y), l.p.spot);
            l.p.pointer(Pointer::Move(from));
            assert_eq!(l.p.cursor(), Cursor::Open, "over {what}");
            assert!(l.p.pointer(Pointer::Down(from)), "nothing is there: {what}");
            assert_eq!(l.p.cursor(), Cursor::Closed, "on {what}");
            let mut heard = vec![];
            for i in 1..=10 {
                l.p.pointer(Pointer::Move(from - Vec2::X * (far * i as f32 / 10.0)));
                heard.extend(hears(&mut l, FRAME));
            }
            let way = l.p.spot - spot;
            l.p.pointer(Pointer::Up(from - Vec2::X * far));
            heard.extend(hears(&mut l, 1.0));
            assert!(way.distance(Vec2::new(-far, 0.0)) < 1.0, "drawn {far} pixels by {what} the bed goes {way}");
            // (Its own sounds in between; and when it has come along for a good bit a hum, and what it mumbles about that. Nothing else.)
            let hums = heard.iter().filter(|s| **s == Sound::Hum).count();
            assert_eq!(hums, (far > l.p.unit()) as usize, "drawn {far} pixels by {what} it hums {hums} times");
            assert!(heard.iter().all(|s| matches!(s, Sound::Snore | Sound::Chew | Sound::Plop | Sound::Hum | Sound::Whisper)), "{what} sounds like {heard:?}");
            // And back again.
            let rug = on(&l, -1.30, -0.60);
            for e in [Pointer::Down(rug), Pointer::Move(rug + Vec2::X * far), Pointer::Up(rug + Vec2::X * far)] { l.p.pointer(e); }
        }
    }
    // What is soft gives way as ever, and the bed stays.
    for (what, x, y) in [("its cheek", -0.80, 0.80), ("its brow", -0.40, 1.60), ("its cap", -0.90, 1.80), ("its beak", -0.35, 1.27), ("its wing", -0.35, 0.80), ("its belly under the quilt", 0.10, 0.80), ("the quilt right over the board", 0.60, 0.30), ("the quilt right over the side", -0.68, 0.05)] {
        l.p.frame();
        let (from, spot) = (on(&l, x, y), l.p.spot);
        assert!(l.p.pointer(Pointer::Down(from)), "nothing is there: {what}");
        let mut heard = vec![];
        for i in 1..=10 {
            l.p.pointer(Pointer::Move(from - Vec2::X * 6.0 * i as f32));
            heard.extend(hears(&mut l, FRAME));
        }
        assert!(l.p.spot.distance(spot) < 1.0, "drawn by {what} the bed goes away");
        assert!(heard.contains(&Sound::SquishIn), "{what} sounds like {heard:?}");
        l.p.pointer(Pointer::Up(from));
        secs(&mut l, 3.0);
    }
    assert!(l.p.asleep());
}

/// Asleep it is in the way: they take it by its face, by its belly, wherever they like, and draw. A little of that is only a pinch. As far
/// as by day, where it comes off the desktop, all of its bed comes along; it keeps its eyes shut and has something to say about it. Where
/// they let go it lives from now on, and no part of the bed is off the screen.
#[test]
fn drawn_too_far_its_whole_bed_comes_along() {
    for (what, x, y) in [("cheek", -0.45, 1.0), ("beak", 0.05, 1.05), ("belly", 0.2, 0.7)] {
        let mut l = asleep(23, 30);
        l.p.frame();
        let (unit, bed) = (l.p.unit(), l.p.spot);
        let from = on(&l, x, y);
        let draw = |l: &mut Life, far: Vec2| {
            l.p.pointer(Pointer::Move(from));
            assert!(l.p.pointer(Pointer::Down(from)) && l.p.pinched(), "nobody can pinch its {what}");
            for i in 1..=28 {
                l.p.pointer(Pointer::Move(from + far * (i as f32 / 28.0)));
                l.step(FRAME);
                assert!(l.p.asleep() && l.p.doing() == "sleep", "{what}: it does {}", l.p.doing());
            }
            // (Pinched again and again it opens one eye for a moment.)
            secs(l, 0.4);
            assert!(l.p.pose().face.eye.iter().all(|e| e.upper < -0.5), "{what}: it has opened an eye");
        };
        draw(&mut l, Vec2::new(-0.6, -0.2) * unit);
        l.p.pointer(Pointer::Up(from + Vec2::new(-0.6, -0.2) * unit));
        assert!(l.p.spot.distance(bed) < 1.0, "{what}: a pinch has moved its bed");
        secs(&mut l, 2.0);
        l.p.frame();
        l.forget();
        draw(&mut l, Vec2::new(-4.2, -1.6) * unit);
        let went = (l.p.spot - bed) / unit;
        assert!((went - Vec2::new(-4.2, -1.6)).length() < 0.6, "{what}: the hand has gone 4.2 units to the left and 1.6 up, its bed {went}");
        assert!(l.said.iter().any(|s| lines(Say::Hauled).iter().any(|t| t.0 == s.1)), "{what}: {:?}", l.said);
        l.p.pointer(Pointer::Up(from + Vec2::new(-4.2, -1.6) * unit));
        secs(&mut l, 2.0);
        assert!(l.p.spot.distance(bed + went * unit) < 2.0 && l.p.home.distance(l.p.spot) < 2.0, "{what}: it does not stay there");
        // Off the screen with it.
        let bed = l.p.spot;
        l.p.frame();
        let from = on(&l, x, y);
        l.p.pointer(Pointer::Down(from));
        for i in 1..=28 {
            l.p.pointer(Pointer::Move(from + Vec2::new(-60.0, 40.0) * i as f32));
            l.step(FRAME);
        }
        l.p.pointer(Pointer::Up(from + Vec2::new(-60.0, 40.0) * 28.0));
        secs(&mut l, 4.0);
        assert!(l.p.asleep() && l.p.spot.distance(bed) > unit);
        whole(&mut l, what);
    }
}

/// Drawn by its flesh the bed is a little behind the hand, and by another bit in every picture. On its way it lies on whole pixels all the
/// same: its wood is not drawn anew all the time, or it would go by jerks.
#[test]
fn on_its_way_only_what_moves_in_it_is_drawn() {
    for scale in [1.0, 2.0] {
        let mut l = evening(Area { x: 0.0, y: 0.0, w: 1920.0 * scale, h: 1040.0 * scale, scale }, Vec2::new(960.0, 700.0) * scale, 23);
        until(&mut l, 60.0, |l| l.p.asleep());
        secs(&mut l, 3.0);
        l.p.frame();
        let from = on(&l, -0.45, 1.0);
        l.p.pointer(Pointer::Down(from));
        let (mut all, mut much) = (0, 0);
        for i in 1..=60 {
            l.p.pointer(Pointer::Move(from + Vec2::new(-6.0, -2.0) * scale * i as f32));
            l.step(FRAME);
            let spot = l.p.spot;
            let f = l.p.frame();
            let [left, top, right, bottom] = f.parts[0];
            if i > 30 {
                (all, much) = (all + f.body.w * f.body.h, much + (right - left) * (bottom - top));
                assert_eq!(spot, spot.round(), "between two pixels");
            }
        }
        assert!(l.p.asleep() && much * 10 < all * 6, "{much} of {all} pixels are drawn anew");
    }
}

/// Drawn along by its cheek, asleep, it has mumbled something about this journey. The bed is put down; a moment later it asks whether this
/// is its stop: once, with its eyes shut, and nobody has woken it up. Whoever only pinches it, takes hold of it again at once, or has told
/// it not to talk by itself hears nothing of that.
#[test]
fn put_down_with_its_bed_it_has_one_more_thing_to_say() {
    let of = |s: Say, w: &str| lines(s).iter().any(|t| t.0 == w);
    for (what, far, talk, again, says) in [("carried off", 4.2, true, false, true), ("carried a little way", 1.3, true, false, true), ("pinched", 0.6, true, false, false), ("told not to talk", 4.2, false, false, false), ("taken again", 4.2, true, true, false)] {
        for (at, place) in [("cheek", (-0.45, 1.0)), ("belly", (0.2, 0.7))] {
            let mut l = asleep(23, 20);
            l.p.settings.talk = talk;
            l.p.frame();
            let (from, to) = (on(&l, place.0, place.1), Vec2::new(-far, -0.2 * far) * l.p.unit());
            l.p.pointer(Pointer::Move(from));
            assert!(l.p.pointer(Pointer::Down(from)) && l.p.pinched());
            for i in 1..=28 {
                l.p.pointer(Pointer::Move(from + to * (i as f32 / 28.0)));
                l.step(FRAME);
            }
            secs(&mut l, 0.5);
            l.p.pointer(Pointer::Up(from + to));
            let put = l.now.unix;
            assert_eq!(l.said.iter().any(|s| of(Say::Hauled, &s.1)), far > 1.0, "{what} by its {at}: {:?}", l.said);
            if again {
                secs(&mut l, 0.4);
                l.p.pointer(Pointer::Down(from + to));
            }
            for _ in 0..(20.0 / FRAME) as usize {
                l.step(FRAME);
                assert!(l.p.asleep() && l.p.doing() == "sleep", "{what} by its {at}: it does {}", l.p.doing());
                let after = l.now.unix - put;
                assert!(!says || !(0.4..4.0).contains(&after) || l.p.pose().face.eye.iter().all(|e| e.upper < -0.5), "{what} by its {at}: {after:.1} s later it has opened an eye");
            }
            let asks: Vec<f64> = l.said.iter().filter(|s| of(Say::Arrived, &s.1)).map(|s| s.0 - put).collect();
            assert_eq!(asks.len(), says as usize, "{what} by its {at}: {:?}", l.said);
            assert!(asks.iter().all(|t| (0.9..2.6).contains(t)), "{what} by its {at}: it has asked {asks:?} s after that");
        }
    }
    // A film in full screen: not a word.
    let mut l = asleep(23, 20);
    l.p.world.hush = true;
    l.p.frame();
    let from = on(&l, -0.45, 1.0);
    l.p.pointer(Pointer::Down(from));
    for i in 1..=28 {
        l.p.pointer(Pointer::Move(from - Vec2::X * 16.0 * i as f32));
        l.step(FRAME);
    }
    l.p.pointer(Pointer::Up(from - Vec2::X * 16.0 * 28.0));
    secs(&mut l, 6.0);
    assert!(l.said.is_empty(), "{:?}", l.said);
}

/// Without its quilt, or with half of it, it sprawls, and its near wing hangs over the side of the bed. By that side and the rug
/// below the bed can be carried all the same, however near the wing is; and by the wing it cannot.
#[test]
fn uncovered_its_bed_can_be_carried_by_the_side_too() {
    let mut bad = vec![];
    for half in [false, true] {
        let mut l = asleep(23, 30);
        l.p.play(by_name("sleep", "kicks").unwrap(), 0.0);
        secs(&mut l, 3.0);
        if half {
            // A hand draws it up, and lets go too soon.
            l.p.frame();
            let from = on(&l, 0.56, 0.60);
            l.p.pointer(Pointer::Down(from));
            let to = from + Vec2::new(-0.64, -0.77) * l.p.unit() * 0.45;
            for i in 1..=15 {
                l.p.pointer(Pointer::Move(from.lerp(to, i as f32 / 15.0)));
                l.step(FRAME);
            }
            l.p.pointer(Pointer::Up(to));
        }
        secs(&mut l, 1.5);
        let side = |z: f32, low: f32| (-0.90 + 0.50 * z, -0.04 - 0.42 * z - low);
        for (what, (x, y), goes) in [
            ("its upper end", side(-0.8, 0.0), true), ("the side above the wing", side(-0.5, 0.0), true), ("the side under the wing", side(-0.2, 0.05), true),
            ("the side below that", side(0.1, 0.0), true), ("the rug under it", side(-0.3, 0.22), true), ("the rug further down", side(0.1, 0.20), true), ("the wing", (-0.96, 0.33), false),
        ] {
            l.p.frame();
            let (from, spot) = (on(&l, x, y), l.p.spot);
            l.p.pointer(Pointer::Move(from));
            assert!(l.p.pointer(Pointer::Down(from)), "nothing is there: {what}");
            let mut heard = vec![];
            for i in 1..=10 {
                l.p.pointer(Pointer::Move(from + Vec2::new(-7.0, 3.5) * i as f32));
                heard.extend(hears(&mut l, FRAME));
            }
            let way = l.p.spot - spot;
            l.p.pointer(Pointer::Up(from + Vec2::new(-70.0, 35.0)));
            heard.extend(hears(&mut l, 2.0));
            let wing = heard.contains(&Sound::SquishIn);
            if goes != (way.distance(Vec2::new(-70.0, 35.0)) < 1.0) || goes == wing { bad.push(format!("half of the quilt: {half}, by {what} the bed goes {way}, and that sounds like {heard:?}")) }
            // And back again.
            let rug = on(&l, -1.30, -0.60);
            for e in [Pointer::Down(rug), Pointer::Move(rug - way), Pointer::Up(rug - way)] { l.p.pointer(e); }
            secs(&mut l, 0.8);
        }
        assert!(l.p.asleep());
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Carried off in its bed, it lies there as well when the program is closed and opened again, and gets up there.
#[test]
fn where_its_bed_was_carried_it_stays() {
    let mut l = asleep(6, 40);
    secs(&mut l, 1.0);
    for (x, y) in [(0.67, -0.27), (-1.30, -0.60)] {
        l.p.frame();
        let (from, spot, way) = (on(&l, x, y), l.p.spot, Vec2::new(-260.0, -80.0));
        for e in [Pointer::Move(from), Pointer::Down(from), Pointer::Move(from + way * 0.5), Pointer::Move(from + way), Pointer::Up(from + way)] {
            l.p.pointer(e);
            secs(&mut l, 0.2);
        }
        assert!((l.p.spot - spot).distance(way) < 1.0, "it goes {}", l.p.spot - spot);
        let bed = l.p.spot;
        l.restart(60.0);
        secs(&mut l, 2.0);
        assert!(l.p.asleep() && l.p.spot.distance(bed) < 1.0, "it was carried to {bed}, and opened again its bed is at {}", l.p.spot);
    }
    let bed = l.p.spot;
    l.now = at(1, 7, 30);
    l.p.world = there(0.5);
    until(&mut l, 60.0, |l| l.p.doing() != "sleep");
    secs(&mut l, 1.0);
    assert!(l.p.spot.distance(bed) < 1.5 * l.p.unit(), "it gets up at {}, and its bed was at {bed}", l.p.spot);
}

/// People take its bed by the wood or by its cheek and pull it so far (pixels), and let go of it there.
fn pulls(l: &mut Life, by: Vec2, way: Vec2) {
    l.p.frame();
    let from = on(l, by.x, by.y);
    l.p.pointer(Pointer::Move(from));
    assert!(l.p.pointer(Pointer::Down(from)), "nothing is there");
    for i in 1..=28 {
        l.p.pointer(Pointer::Move(from + way * (i as f32 / 28.0)));
        l.step(FRAME);
    }
    secs(l, 0.3);
    l.p.pointer(Pointer::Up(from + way));
    secs(l, 3.0);
    assert!(l.p.asleep());
}
const WOOD: Vec2 = Vec2::new(-1.30, -0.60);
const CHEEK: Vec2 = Vec2::new(-0.45, 1.0);

/// Where they have pulled its bed it lies the next night, too, to the pixel: whatever they have pulled it by, near the edges of the screen,
/// on a phone, and when the program has been closed meanwhile. Only at the very left edge it needs room enough to get in.
#[test]
fn where_they_have_pulled_its_bed_it_lies_the_next_night() {
    let phone = Area { x: 0.0, y: 0.0, w: 390.0, h: 760.0, scale: 1.0 };
    let mut bad = vec![];
    for (what, area, spot, by, way, closed) in [
        ("by the wood", DESK, (1500.0, 1000.0), WOOD, (-700.0, -260.0), false), ("by its cheek", DESK, (1500.0, 1000.0), CHEEK, (-700.0, -260.0), false),
        ("closed meanwhile", DESK, (1500.0, 1000.0), WOOD, (-700.0, -260.0), true), ("a little way", DESK, (900.0, 900.0), WOOD, (60.0, -20.0), false),
        ("to the right edge", DESK, (900.0, 900.0), WOOD, (900.0, -100.0), false), ("up to the top", DESK, (900.0, 900.0), WOOD, (100.0, -800.0), false),
        ("near the left edge", DESK, (900.0, 900.0), WOOD, (-520.0, 0.0), false), ("to the left edge", DESK, (900.0, 900.0), WOOD, (-900.0, 0.0), false),
        ("on a phone", phone, (195.0, 700.0), WOOD, (0.0, -300.0), false),
    ] {
        let mut l = asleep(23, 30);
        l.p.areas = vec![area];
        (l.p.spot, l.p.home) = (Vec2::from(spot), Vec2::from(spot));
        secs(&mut l, 4.0);
        pulls(&mut l, by, Vec2::from(way));
        let mut bed = l.p.spot;
        for day in 2..5 {
            // A day passes; nobody carries it anywhere.
            l.now = at(day, 7, 29);
            l.p.world = there(0.5);
            until(&mut l, 180.0, |l| l.p.doing() == "idle");
            if closed {
                l.restart(8.0 * 3600.0);
            }
            l.now = at(day, 22, 29);
            l.p.world = there(100.0);
            until(&mut l, 240.0, |l| l.p.asleep());
            secs(&mut l, 2.0);
            let far = (l.p.spot - bed) / l.p.unit();
            let free = (bed.x - area.x) / l.p.unit() > 3.1;
            if if free { far.length() * l.p.unit() > 1.5 } else { !(-0.02..0.9).contains(&far.x) || far.y.abs() > 0.02 } {
                bad.push(format!("{what}: in the evening of day {day} it is {far} units off, {bed} was its place"));
            }
            // (There it stays from the second time on.)
            bed = l.p.spot;
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Its bed they have never pulled, it comes down beside it as ever, with the duck on the left of it. And what it does with the time machine
/// counts, too: back in the present it knows where they want its bed.
#[test]
fn its_bed_comes_down_beside_it_as_long_as_nobody_has_pulled_it() {
    for pulled in [false, true] {
        let mut l = Life::new(at(0, 15, 0));
        l.p.areas = vec![DESK];
        (l.p.spot, l.p.home) = (Vec2::new(900.0, 900.0), Vec2::new(900.0, 900.0));
        l.go(2.0);
        l.p.command(id::EVENING);
        until(&mut l, 60.0, |l| l.p.asleep());
        secs(&mut l, 2.0);
        if pulled {
            pulls(&mut l, WOOD, Vec2::new(-300.0, -100.0));
        }
        l.p.command(id::NOW);
        l.go(20.0);
        let home = l.p.home;
        l.now = at(0, 22, 29);
        l.p.world = there(100.0);
        until(&mut l, 240.0, |l| l.p.asleep());
        secs(&mut l, 2.0);
        let far = (l.p.spot - home) / l.p.unit();
        let right = if pulled { 0.0 } else { 3.55 };
        assert!((far.x - right).abs() < 0.05, "pulled: {pulled}; it lives at {home}, and its bed is {far} units from there");
    }
}

/// Up in the morning it finds itself somewhere else: that is what it speaks of, and not of a good morning. When all is where it has fallen
/// asleep it has nothing to wonder about. By the wood they pull it as well as by its cheek: it mumbles something, and asks when it is there.
#[test]
fn up_somewhere_else_it_wonders_about_that() {
    let of = |s: Say, w: &str| lines(s).iter().any(|t| t.0 == w);
    for (what, by, ways, told, wonders) in [
        ("by the wood", WOOD, &[-420.0][..], true, true), ("by its cheek", CHEEK, &[-420.0], true, true), ("there and back", WOOD, &[-420.0, 420.0], true, false),
        ("a little way", WOOD, &[-60.0], false, false), ("not at all", WOOD, &[], false, false),
    ] {
        let mut l = asleep(23, 30);
        l.p.memory.greeted = 0;
        l.forget();
        for way in ways {
            pulls(&mut l, by, Vec2::new(*way, 0.0));
        }
        for says in [Say::Hauled, Say::Arrived] {
            assert_eq!(l.said.iter().any(|s| of(says, &s.1)), told, "{what}: {:?}", l.said);
        }
        l.now = at(2, 7, 29);
        l.p.world = there(0.5);
        l.forget();
        until(&mut l, 180.0, |l| l.p.doing() == "idle");
        assert_eq!(l.said.iter().any(|s| of(Say::Elsewhere, &s.1)), wonders, "{what}: {:?}", l.said);
        assert_eq!(l.said.iter().any(|s| of(Say::GoodMorning, &s.1)), !wonders, "{what}: {:?}", l.said);
    }
}

/// Fingers hold its bed, its wing or its cheek, and just then it kicks the quilt off, the morning comes, it is hidden, or called
/// to eat. Nothing sticks to them: let go, it is all as ever, and can be pressed.
#[test]
fn whatever_the_night_brings_fingers_let_go() {
    for (what, x, y) in [("its wing", -0.35, 0.80), ("the heart", 0.67, -0.27), ("its cheek", -0.80, 0.80), ("the hem", 0.30, 1.05)] {
        for comes in ["kicks", "morning", "hidden", "called", "back to now"] {
            for lets_go in [0.1, 0.9, 6.0] {
                let when = format!("{what} is held, and then: {comes}; let go after {lets_go} s");
                let mut l = asleep(7, 29);
                secs(&mut l, 1.0);
                l.p.frame();
                let from = on(&l, x, y);
                for e in [Pointer::Move(from), Pointer::Down(from)] { l.p.pointer(e); }
                for i in 1..=10 {
                    l.p.pointer(Pointer::Move(from + Vec2::new(-5.0, -2.0) * i as f32));
                    l.step(FRAME);
                }
                match comes {
                    "kicks" => l.p.play(by_name("sleep", "kicks").unwrap(), 0.0),
                    "morning" => l.now = at(1, 7, 30),
                    "hidden" => l.p.hidden = true,
                    "called" => l.p.command(id::EAT),
                    _ => l.p.present(),
                }
                secs(&mut l, lets_go);
                l.p.pointer(Pointer::Up(from + Vec2::new(-50.0, -20.0)));
                l.p.hidden = false;
                secs(&mut l, 12.0);
                // It goes on living, whole and on the screen, and nothing is held any more.
                let f = l.p.frame();
                let (a, b, c, d) = (f.x as f32, f.y as f32, f.x as f32 + f.body.w as f32, f.y as f32 + f.body.h as f32);
                assert!(c - a > 80.0 && d - b > 80.0 && a > -400.0 && c < 2320.0 && b > -400.0 && d < 1440.0, "{when}: its picture is {a} {b} {c} {d}");
                assert_ne!(l.p.cursor(), Cursor::Closed, "{when}: still held");
                assert!(l.p.spot.x > 0.0 && l.p.spot.x < 1920.0 && l.p.spot.y > 100.0 && l.p.spot.y <= 1040.0, "{when}: it is at {}", l.p.spot);
                let mark = target(&mut l.p, DESK);
                l.p.pointer(Pointer::Move(mark));
                assert!(l.p.pointer(Pointer::Down(mark)), "{when}: it cannot be pressed any more, and does {}", l.p.doing());
                l.p.pointer(Pointer::Up(mark));
            }
        }
    }
}

/// How much of a bubble there is at its nose (pixels, no further away than that).
fn bubble(l: &mut Life, r: f32) -> usize {
    let (at, r) = (on(l, -0.40, 1.42), r * l.p.unit());
    let f = l.p.frame();
    let at = at - Vec2::new(f.x as f32, f.y as f32);
    (0..f.air.w * f.air.h).filter(|i| f.air.px[*i][3] > 0 && Vec2::new((i % f.air.w) as f32, (i / f.air.w) as f32).distance(at) < r).count()
}

/// Uncovered for ten minutes it sits up and covers itself. With that the bubble at its beak bursts, and is not simply gone.
#[test]
fn covering_itself_up_it_bursts_its_bubble() {
    let (mut burst, mut bad) = (0, vec![]);
    for seed in 1..=5 {
        let mut l = asleep(23, 30);
        l.p.rng = Rng::new(seed);
        l.p.play(by_name("sleep", "kicks").unwrap(), 0.0);
        l.go(597.0);
        let (mut was, lay) = (bubble(&mut l, 0.22), l.p.pose().pitch);
        let mut sits = false;
        for i in 0..300 {
            l.step(FRAME);
            sits |= (l.p.pose().pitch - lay).abs() > 0.3;
            let now = bubble(&mut l, 0.22);
            if was > 60 && now < was / 2 {
                burst += 1;
                if water(&mut l)[0] == 0 { bad.push(format!("{seed}: after {:.1} s a bubble of {was} pixels is gone, and there are no drops", i as f64 * FRAME)) }
            }
            was = now;
        }
        assert!(sits, "{seed}: it does not sit up to cover itself");
    }
    assert!(burst >= 2, "there was a bubble only {burst} times");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Its wing lies on the quilt. Pressed there it does not creak, as nobody has drawn at it; drawn out it does.
#[test]
fn only_a_wing_that_is_drawn_out_creaks() {
    let mut l = asleep(23, 30);
    secs(&mut l, 1.0);
    for (far, creaks) in [(0.0, false), (110.0, true)] {
        l.p.frame();
        let from = on(&l, -0.30, 0.82);
        l.p.pointer(Pointer::Move(from));
        l.p.pointer(Pointer::Down(from));
        let mut heard = hears(&mut l, 0.2);
        assert!(heard.contains(&Sound::SquishIn) && !heard.contains(&Sound::Stretch), "only pressed it sounds like {heard:?}");
        for i in 1..=10 {
            l.p.pointer(Pointer::Move(from - Vec2::X * (far * i as f32 / 10.0)));
            heard.extend(hears(&mut l, FRAME));
        }
        l.p.pointer(Pointer::Up(from - Vec2::X * far));
        heard.extend(hears(&mut l, 1.5));
        assert_eq!(heard.contains(&Sound::Stretch), creaks, "drawn {far} pixels it sounds like {heard:?}");
        assert!(l.p.asleep());
    }
}

/// The bubble at its nose bursts, and what is left of it falls onto the hem of the quilt: a little splash, and damp spots that dry.
/// It does not fall on through wing, quilt and wood.
#[test]
fn the_drops_of_its_bubble_stay_on_the_quilt() {
    let mut l = asleep(23, 30);
    // How much lies on the picture here: left, right, bottom, top.
    let much = |l: &mut Life, [a, b, c, d]: [f32; 4]| {
        let (from, to) = (on(l, a, d), on(l, b, c));
        let f = l.p.frame();
        let at = Vec2::new(f.x as f32, f.y as f32);
        let [x, y] = [0, 1].map(|i| (from - at)[i].max(0.0) as usize..(to - at)[i] as usize);
        y.map(|y| x.clone().filter(|x| f.air.px[y * f.air.w + x][3] > 0).count()).sum::<usize>()
    };
    let (below, hem) = ([-0.9, 1.5, -0.75, 0.80], [-0.15, 0.42, 0.98, 1.24]);
    secs(&mut l, 9.0);
    let before = [below, hem].map(|a| much(&mut l, a));
    let q = on(&l, -0.77, 0.80);
    l.p.pointer(Pointer::Move(q));
    l.p.pointer(Pointer::Down(q));
    let heard = hears(&mut l, FRAME);
    l.p.pointer(Pointer::Up(q));
    assert!(heard.contains(&Sound::Plop), "there was no bubble: {heard:?}");
    let mut wet = 0;
    for i in 0..90 {
        hears(&mut l, FRAME);
        let now = [below, hem].map(|a| much(&mut l, a));
        assert!(now[0] <= before[0], "{:.2} s later there are drops on the quilt or in front of the bed: {} pixels", i as f64 * FRAME, now[0]);
        if (9..18).contains(&i) { wet = wet.max(now[1]) }
    }
    assert!(wet > before[1] + 20, "the drops do not land on the hem: {wet} pixels");
    let left = much(&mut l, hem);
    assert!(left <= before[1], "the hem is still wet: {left} pixels");
    assert!(l.p.asleep());
}

/// No quilt, no damp spots: not on its face, when it has kicked that off, nor when that flies away because somebody calls. There
/// the bubble only sprays, and that has gone in a moment.
#[test]
fn its_bubble_never_leaves_its_face_wet() {
    let mut bad = vec![];
    for (with, wait, deed) in [("", 12.0, id::EAT), ("", 12.0, id::ROPE), ("kicks", 9.5, 0), ("kicks", 9.5, id::EAT)] {
        let mut l = asleep(23, 30);
        if !with.is_empty() { l.p.play(by_name("sleep", with).unwrap(), 0.0); }
        secs(&mut l, wait);
        l.p.frame();
        let q = on(&l, -0.77, 0.80);
        if deed == 0 { for e in [Pointer::Move(q), Pointer::Down(q)] { l.p.pointer(e); } } else { l.p.command(deed) }
        let (mut pops, mut most) = (None, 0);
        for i in 0..75 {
            if hears(&mut l, FRAME).contains(&Sound::Plop) { pops = Some(i) }
            if i == 3 { l.p.pointer(Pointer::Up(q)); }
            if l.p.doing() != "sleep" { break }
            let ([drops, damp], late) = (water(&mut l), pops.map_or(0.0, |p| (i - p) as f64 * FRAME));
            most = most.max(drops);
            if damp > 0 || late > 0.4 && drops > 0 { bad.push(format!("{with} {deed}: {late:.2} s after it has burst there are {drops} pixels of drops, {damp} of damp spots")) }
        }
        assert!(pops.is_some(), "{with} {deed}: there was no bubble");
        if most < 60 { bad.push(format!("{with} {deed}: nothing is seen of it, {most} pixels")) }
    }
    // They are on the quilt already when somebody calls: with that they go.
    let mut l = asleep(23, 30);
    secs(&mut l, 9.0);
    l.p.frame();
    let q = on(&l, -0.77, 0.80);
    tap(&mut l, q);
    secs(&mut l, 0.6);
    assert!(water(&mut l)[1] > 100, "there are no damp spots on the quilt");
    l.p.command(id::EAT);
    let mut flies = None;
    for i in 0..60 {
        if hears(&mut l, FRAME).contains(&Sound::Flap) { flies = Some(i) }
        if l.p.doing() != "sleep" { break }
        let damp = water(&mut l)[1];
        if flies.is_some() && damp > 0 { bad.push(format!("the quilt is off, and there are {damp} pixels of damp spots")) }
    }
    assert!(flies.is_some(), "it does not get up");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn up_in_eight_seconds_or_at_once() {
    // Nobody has touched anything: it sleeps on.
    let mut l = asleep(7, 0);
    l.p.world = there(4000.0);
    l.go(3600.0);
    assert!(l.p.asleep(), "at {}:{:02} nobody is there, and it does {}", l.now.hour, l.now.minute, l.p.doing());
    l.p.world = there(0.5);
    l.forget();
    let said = until(&mut l, 10.0, |l| !l.said.is_empty());
    let whole = said + until(&mut l, 10.0, |l| l.p.doing() != "sleep");
    assert!(said < 7.0 && whole <= 8.3, "good morning after {said} s, all of it takes {whole} s");
    // One tap.
    for wait in [0.4, 1.5, 3.0, 4.0] {
        let mut l = asleep(7, 29);
        l.now = at(1, 7, 30);
        secs(&mut l, wait);
        let q = l.belly();
        tap(&mut l, q);
        let up = until(&mut l, 3.0, |l| l.p.pose().at.y < 0.01 && l.p.pose().pitch.abs() < 0.1);
        assert!(up < 1.2, "tapped after {wait} s, it stands there {up} s later");
        until(&mut l, 2.5, |l| l.p.doing() != "sleep");
    }
}

/// Whatever cuts in, and whenever: half a second later there is a duck, and no bed.
#[test]
fn nothing_of_the_bed_stays_behind() {
    for tenths in [3, 12, 18, 24, 30, 45, 60, 75, 90, 100, 110, 130, 150, 170, 200, 230] {
        for morning in [false, true] {
            let mut l = if morning { asleep(7, 29) } else { desk() };
            if morning { l.now = at(1, 7, 30) }
            for _ in 0..tenths { l.go(0.0); secs(&mut l, 0.1) }
            if l.p.doing() != "sleep" { continue }
            l.p.now = at(1, 12, 0);
            l.now = at(1, 12, 0);
            l.p.play(by_name("idle", "").unwrap(), 0.3);
            secs(&mut l, 0.8);
            let (spot, unit) = (l.p.spot, l.p.unit());
            let [a, b, c, _] = covers(&mut l);
            let far = [spot.x - a, spot.y - b, c - spot.x].map(|v| v / unit);
            assert!(far[0] < 1.25 && far[2] < 1.25 && far[1] < 3.0, "cut short after {tenths} tenths (morning: {morning}), something is left: {far:?}");
        }
    }
}

/// On its way to bed somebody taps on it, carries it off, looks at its menu, or the computer is switched off and on again:
/// it is in bed all the same soon after, with all of the bed on the screen.
#[test]
fn whatever_cuts_in_it_gets_to_bed() {
    for deed in ["tap", "carry", "menu", "restart"] {
        for tenths in [4, 21, 38, 55, 72, 89, 106, 123, 140, 157] {
            let mut l = desk();
            secs(&mut l, tenths as f64 * 0.1);
            // (What can be touched is what is in the picture.)
            if matches!(deed, "tap" | "carry") { l.p.frame(); }
            let q = l.belly();
            match deed {
                "tap" => tap(&mut l, q),
                "carry" => {
                    l.p.pointer(Pointer::Move(q));
                    l.p.pointer(Pointer::Down(q));
                    for i in 1..=20 {
                        l.p.pointer(Pointer::Move(q + Vec2::new(-22.0, -20.0) * i as f32));
                        l.step(FRAME);
                    }
                    l.p.pointer(Pointer::Up(q + Vec2::new(-440.0, -400.0)));
                }
                "menu" => {
                    assert!(!l.p.menu().is_empty());
                    secs(&mut l, 1.0);
                    l.p.menu_closed();
                }
                _ => {
                    l.restart(4.0);
                    l.step(FRAME);
                    assert!(l.p.asleep(), "switched off after {tenths} tenths and on again, it does {}", l.p.doing());
                }
            }
            // And they leave it alone.
            l.p.world = there(40.0);
            let from = l.now.unix;
            while !l.p.asleep() {
                assert!(l.now.unix - from < 90.0, "{deed} after {tenths} tenths: it does {} and not sleep: {:?}", l.p.doing(), l.did);
                l.step(FRAME);
            }
            secs(&mut l, 0.5);
            let [a, b, c, d] = covers(&mut l);
            let on = a >= DESK.x - 5.0 && b >= DESK.y && c <= DESK.x + DESK.w + 5.0 && d <= DESK.y + DESK.h + 5.0;
            assert!(on && c - a > 300.0 && d - b > 180.0, "{deed} after {tenths} tenths: its bed covers {a} {b} {c} {d}");
        }
    }
}

/// Somebody has food for it, whatever it is doing on its way to bed, or asleep: it is there soon, and all of it is to be seen
/// on the way.
#[test]
fn called_it_comes_soon() {
    for tenths in [4, 14, 24, 40, 60, 75, 85, 92, 95, 98, 101, 104, 108, 114, 122, 131, 140, 150, 158, 164, 200] {
        let mut l = desk();
        secs(&mut l, tenths as f64 * 0.1);
        l.p.wish(Wish::Eat(Wish::ANY));
        let from = l.now.unix;
        while l.p.doing() != "feed" {
            assert!(l.now.unix - from < 3.0, "called after {tenths} tenths it still does {}", l.p.doing());
            for _ in 0..2 { l.step(FRAME) }
            let when = format!("called after {tenths} tenths, {:.1} s later", l.now.unix - from);
            whole(&mut l, &when);
        }
    }
}

/// Up in the dark for a word, then back: the hands of a clock do it all.
#[test]
fn hidden_in_the_evening_it_is_in_bed_when_it_comes_back() {
    let mut l = desk();
    secs(&mut l, 5.0);
    l.p.hidden = true;
    secs(&mut l, 0.5);
    l.p.hidden = false;
    secs(&mut l, 0.1);
    assert!(l.p.asleep());
}

#[test]
fn settled_it_needs_few_pictures_and_no_sound() {
    let mut l = asleep(23, 30);
    l.p.world = there(2000.0);
    l.go(700.0);
    l.forget();
    // As the program does it: a picture, then a rest for as long as it says.
    let (mut pictures, from) = (0.0, l.now.unix);
    while l.now.unix - from < 300.0 {
        l.p.frame();
        pictures += 1.0;
        l.step(1.0 / l.p.pace().max(4.0) as f64);
    }
    // (When it rows with its feet, or the bubble at its nose bursts, it takes some more: that is in here.)
    assert!(pictures <= 8.0 * 300.0, "it wants {} pictures a second", pictures / 300.0);
    assert_eq!(l.cues, 0, "nobody is there, and it makes sounds");
}

/// Whoever is up late hears from it twice at most, and not while typing.
#[test]
fn it_does_not_nag_people_to_go_to_bed() {
    let mut l = asleep(23, 0);
    l.p.world = there(3.0);
    l.quick(6.0 * HOUR, 1.0);
    assert!(l.said.len() <= 2, "{:?}", l.said);
    if let [a, b] = &l.said[..] {
        assert!(b.0 - a.0 >= 5400.0, "{:?}", l.said);
    }
    let mut l = asleep(23, 0);
    l.p.world = World { typing: true, ..there(1.0) };
    l.quick(6.0 * HOUR, 1.0);
    assert!(l.said.is_empty(), "{:?}", l.said);
    assert!(l.p.asleep());
}

/// All that is seen of it, and of its bed: colours times alpha, on the desktop.
fn picture(l: &mut Life) -> (Vec2, usize, Vec<[u8; 4]>) {
    let f = l.p.frame();
    let mut px = f.body.px.to_vec();
    for (q, o) in px.iter_mut().zip(&f.air.px) {
        *q = std::array::from_fn(|c| o[c].saturating_add((q[c] as u32 * (255 - o[3] as u32) / 255) as u8));
    }
    (Vec2::new(f.x as f32, f.y as f32), f.body.w, px)
}

/// Woken from the menu, neither the letters that rise from its beak nor the bubble at its nose are gone from one picture to the next. And
/// that bubble bursts: it is not away for one picture and there again in the next one.
#[test]
fn woken_its_sleep_goes_slowly() {
    let mut bubbles = 0;
    for after in [14.0, 16.0, 18.0, 20.0, 22.0, 24.0] {
        let mut l = asleep(23, 50);
        secs(&mut l, after);
        let all = |l: &mut Life| picture(l).2.iter().map(|p| p[3] as u32).sum::<u32>() as f32 / 255.0;
        let nose = |l: &mut Life| bubble(l, 0.30);
        let (mut was, mut noses) = (all(&mut l), vec![nose(&mut l)]);
        l.p.command(id::UP);
        for k in 0..12 {
            l.step(1.0 / 60.0);
            let now = all(&mut l);
            assert!((now - was).abs() < 300.0, "{after}: in picture {k} after that {:.0} pixels are gone at once", was - now);
            was = now;
            noses.push(nose(&mut l));
        }
        if noses[0] > 60 {
            bubbles += 1;
            assert!(noses.windows(3).all(|w| w[1] as f32 > 0.5 * w[0].min(w[2]) as f32), "{after}: it is gone, and there again: {noses:?}");
        }
    }
    assert!(bubbles > 0, "it never had a bubble");
}

/// The line about it (in the tray, in the menu, below the page) keeps up with it: whoever wakes it, whoever turns its clock to the morning, or is
/// there when its hour comes, reads a moment later that it gets up, and not how deeply it sleeps. Sent to bed it is on its way there.
/// Asleep, it is asleep.
#[test]
fn the_line_about_it_wakes_up_with_it() {
    let sleeps = |l: &Life| l.p.how().contains("· 睡");
    for (what, id) in [("called", id::UP), ("its clock says morning", id::MORNING), ("back from the time machine", id::NOW), ("its hour comes", 0)] {
        let mut l = if id == id::NOW { desk() } else { asleep(7, 29) };
        if id == id::NOW {
            // (It is noon, and they have made that a night.)
            l = Life::new(at(0, 12, 0));
            l.go(3.0);
            l.p.command(id::EVENING);
            secs(&mut l, 0.2);
            assert!(!l.p.asleep() && !sleeps(&l) && l.p.how().contains('床') | l.p.how().contains("要睡"), "sent to bed: {}", l.p.how());
            until(&mut l, 40.0, |l| l.p.asleep());
            secs(&mut l, 1.0);
        }
        assert!(sleeps(&l), "{what}, before that: {}", l.p.how());
        l.p.world = there(0.5);
        if id > 0 {
            l.p.command(id);
        } else {
            l.now = at(1, 7, 30);
        }
        secs(&mut l, 0.2);
        for _ in 0..60 {
            assert!(!sleeps(&l), "{what}: {}, and it does {}", l.p.how(), l.p.doing());
            secs(&mut l, 0.1);
        }
        assert!(!l.p.asleep(), "{what}: it does not get up");
    }
}

/// Called away on its way to bed: the quilt has lain there turned down, and so it is put away. It does not draw itself up first. (In the
/// first picture after that all looks nearly as if nobody had called it. The quilt alone would be ten thousand pixels.)
#[test]
fn called_away_from_its_bed_the_quilt_stays_as_it_lies() {
    for before in [3.6, 4.8, 6.0, 7.2] {
        let mut steps = 0;
        let [now, else_] = [true, false].map(|called| {
            let mut l = desk();
            // (The bed is there as soon as somebody looks.)
            secs(&mut l, before - 0.5);
            for _ in 0..15 {
                l.step(FRAME);
                l.p.frame();
            }
            if called {
                l.p.command(id::EAT + 1);
            }
            while if called { l.p.doing() == "sleep" } else { steps > 0 } {
                l.step(1.0 / 60.0);
                steps = if called { steps + 1 } else { steps - 1 };
                assert!(steps < 30, "it does not come");
            }
            picture(&mut l)
        });
        let by = (else_.0 - now.0).as_ivec2();
        let other = now.2.iter().enumerate().filter(|(i, p)| {
            let (x, y) = ((i % now.1) as i32 - by.x, (i / now.1) as i32 - by.y);
            let q = if x >= 0 && x < else_.1 as i32 && y >= 0 { else_.2.get(y as usize * else_.1 + x as usize).copied().unwrap_or_default() } else { [0; 4] };
            (0..4).any(|c| p[c].abs_diff(q[c]) > 80)
        }).count();
        println!("after {before} s: {other}");
        assert!(other < 7500, "called away after {before} s, {other} pixels are others at once");
    }
}
