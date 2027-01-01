//! How it feels, measured from outside: on what is seen and heard, as a hand on the mouse would judge it.
//! Pixels are those of a medium duck at 100%: a hundred to a duck unit.
use gaga_core::acts::{self, react};
use gaga_core::glam::{Vec2, Vec3};
use gaga_core::hand::{LIFT, PROTEST, SPEAKS};
use gaga_core::look;
use gaga_core::pet::{Area, Cursor, Pet, Pointer};
use gaga_core::rig::{Cam, Rig, TILT};
use gaga_core::soft::SCALP;
use gaga_core::synth::{self, Sound};
use gaga_core::util::{Now, Rng};

const UNIT: f32 = 100.0;

fn afternoon() -> Now {
    Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 }
}

struct Play {
    p: Pet,
    t: f64,
    /// Seconds of a picture.
    dt: f32,
    hand: Vec2,
}

impl Play {
    fn new() -> Play {
        let mut p = Pet::new(3, afternoon());
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(800.0, 700.0);
        p.settings.talk = false;
        p.come_home();
        let mut s = Play { p, t: 0.0, dt: 1.0 / 60.0, hand: Vec2::ZERO };
        s.run(1.0);
        s
    }
    fn tick(&mut self) {
        self.t += self.dt as f64;
        self.p.tick(self.dt, afternoon().later(self.t));
    }
    fn run(&mut self, secs: f32) {
        for _ in 0..(secs / self.dt).round() as usize {
            self.tick();
        }
    }
    /// Fingers close on this spot.
    fn take(&mut self, rest: Vec3) {
        self.p.frame();
        self.hand = self.p.where_is(rest);
        self.p.pointer(Pointer::Move(self.hand));
        assert!(self.p.pointer(Pointer::Down(self.hand)), "nothing there to take hold of");
    }
    /// The hand goes so many pixels, so many of them a second. True as soon as the duck is off the desktop.
    fn go(&mut self, by: Vec2, speed: f32) -> bool {
        let (from, n) = (self.hand, (by.length() / speed / self.dt).ceil().max(1.0));
        for i in 1..=n as usize {
            self.hand = from + by * (i as f32 / n);
            self.p.pointer(Pointer::Move(self.hand));
            self.tick();
            if self.p.doing() == "carry" {
                return true;
            }
        }
        false
    }
    fn up(&mut self) {
        self.p.pointer(Pointer::Up(self.hand));
    }
    /// How far a spot is seen from where it would be on a duck of wood.
    fn off(&self, rest: Vec3) -> Vec2 {
        let cam = Cam::new(self.p.spot.x, self.p.spot.y, self.p.unit(), TILT);
        self.p.where_is(rest) - cam.at(Rig::place(self.p.pose(), rest))
    }
    fn heard(&mut self) -> Vec<Sound> {
        self.p.cues().iter().map(|c| c.sound).collect()
    }
    /// Nothing of it is cut off: the outermost pixels of the picture are empty.
    fn whole(&mut self) -> bool {
        let f = self.p.frame();
        [f.body, f.air].iter().all(|c| {
            let (w, h) = (c.w, c.h);
            let mut rim = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
            rim.all(|(x, y)| c.px[y * w + x][3] == 0)
        })
    }
}

/// From there towards the middle of the duck until skin is met.
fn onto(from: Vec3, to: Vec3) -> Vec3 {
    let (mut p, way) = (from, (to - from).normalize());
    for _ in 0..200 {
        p += way * look::skin(p) * 0.8;
    }
    p
}
fn cheek(side: f32) -> Vec3 {
    onto(Vec3::new(side * 1.4, look::CHEEK[1], 1.0), Vec3::new(side * 0.15, look::CHEEK[1], 0.1))
}
fn belly() -> Vec3 {
    onto(Vec3::new(0.1, look::HIP.y + 0.24, 2.0), Vec3::new(0.0, look::HIP.y + 0.24, 0.0))
}
fn crown() -> Vec3 {
    onto(Vec3::new(0.05, look::NECK.y + 2.0, 0.8), Vec3::new(0.0, look::NECK.y + 0.4, 0.0))
}

/// The outline of its head at the height of its cheeks: how far left and right it goes, in hundredths of its width when
/// nobody touches it.
struct Rim {
    row: i32,
    rest: Vec2,
    wide: f32,
}

impl Rim {
    fn new(s: &mut Play) -> Rim {
        let row = s.p.where_is(cheek(1.0)).y.round() as i32;
        let rest = Rim::at(s, row);
        Rim { row, rest, wide: rest.y - rest.x }
    }
    fn at(s: &mut Play, row: i32) -> Vec2 {
        let f = s.p.frame();
        let alpha = |x: usize| f.body.px[(row - f.y) as usize * f.body.w + x][3] as f32 / 255.0;
        let (a, b) = ((0..f.body.w).find(|&x| alpha(x) > 0.5).unwrap(), (0..f.body.w).rfind(|&x| alpha(x) > 0.5).unwrap());
        Vec2::new(f.x as f32 + a as f32 + 1.0 - alpha(a) - alpha(a - 1), f.x as f32 + b as f32 + alpha(b) + alpha(b + 1))
    }
    fn off(&self, s: &mut Play) -> Vec2 {
        (Rim::at(s, self.row) - self.rest) / self.wide * 100.0
    }
}

/// It answers nothing and does not even breathe: to see the wobble alone.
struct Stand;
impl acts::Act for Stand {
    fn name(&self) -> &'static str {
        "stand"
    }
    fn step(&mut self, c: &mut acts::Ctx) -> acts::Flow {
        (c.pose.life, c.pose.curious) = (0.0, 0.0);
        acts::Flow::Stay
    }
}

/// It stands there turned to one side.
struct Turned(f32);
impl acts::Act for Turned {
    fn name(&self) -> &'static str {
        "turned"
    }
    fn step(&mut self, c: &mut acts::Ctx) -> acts::Flow {
        c.pose.yaw = self.0;
        acts::Flow::Stay
    }
}

/// Like rice cake: at 55 pixels a round lump stands out, let go it goes in, out and in again for all to see, and after
/// seven tenths of a second it is over. The other cheek swings along, a moment later.
#[test]
fn a_cheek_is_drawn_out_like_rice_cake_and_swings_three_times() {
    let mut s = Play::new();
    s.p.play(Box::new(Stand), 0.0);
    s.run(1.0);
    let rim = Rim::new(&mut s);
    s.take(cheek(1.0));
    s.go(Vec2::new(55.0, 0.0), 400.0);
    s.run(0.35);
    let out = rim.off(&mut s).y;
    s.up();
    s.p.play(Box::new(Stand), 0.08);
    // Outline here and on the other side, in hundredths of the head's width; how often it turns back, and when it is still.
    let (mut here, mut there, mut still) = (vec![], vec![], 0.0);
    for i in 1..=60 {
        s.tick();
        let o = rim.off(&mut s);
        here.push(o.y);
        there.push(-o.x);
        if o.y.abs() * rim.wide > 100.0 {
            still = i as f32 / 60.0;
        }
    }
    let turns = |x: &[f32]| (1..x.len() - 1).filter(|&i| x[i] != x[i - 1] && (x[i] - x[i - 1]) * (x[i + 1] - x[i]) <= 0.0 && x[i].abs() > 1.2).map(|i| (i + 1, x[i])).collect::<Vec<_>>();
    let (a, b) = (turns(&here), turns(&there));
    println!("{out:.1} % out, then {}, still after {still:.2} s; other side {}", say(&a), say(&b));
    assert!((16.0..=20.5).contains(&out), "{out} % out");
    let near = |k: usize, low: f32, high: f32| assert!((low..=high).contains(&a[k].1), "swing {k} is {:?}, not {low} to {high}", a[k]);
    near(0, -10.5, -8.0);
    near(1, 4.7, 6.5);
    near(2, -3.2, -2.0);
    assert!((0.55..=0.80).contains(&still), "still after {still} s");
    // Drawn along, the other side is let go as well; it swings out half a beat later.
    let b: Vec<_> = b.into_iter().skip_while(|t| t.1 < 0.0).collect();
    assert!(b.len() >= 2 && b[0].0 > a[0].0 + 3 && b[0].1 > 1.5, "the other side: {b:?}");
}
fn say(x: &[(usize, f32)]) -> String {
    x.iter().map(|(i, v)| format!("{v:+.1} % at {} ms", i * 1000 / 60)).collect::<Vec<_>>().join(", ")
}

#[test]
fn a_cheek_swings_back_past_its_place_and_does_not_stop_there() {
    let mut s = Play::new();
    let c = cheek(1.0);
    s.take(c);
    s.go(Vec2::new(68.0, -4.0), 400.0);
    s.run(0.4);
    let out = s.off(c);
    let (way, out) = (out.normalize(), out.length());
    assert!(out > 22.0, "drawn out {out} pixels only");
    s.up();
    s.dt = 1.0 / 240.0;
    let (mut far, mut when, mut side, mut turns) = (0.0f32, 0.0, 1.0, 0);
    for i in 1..=100 {
        s.tick();
        // Along the way it was drawn: above 0 it is still out, below it has gone too far.
        let x = s.off(c).dot(way);
        if x < far && turns < 2 {
            (far, when) = (x, i as f32 / 240.0);
        }
        // Every time it goes through its place, with a pixel to be seen on both sides.
        if x.signum() != side && x.abs() > 1.0 {
            (turns, side) = (turns + 1, x.signum());
        }
    }
    assert!((when - 0.118).abs() < 0.025, "furthest back after {when} s");
    assert!(-far > 0.45 * out, "{far} back after {out} out");
    assert!(turns >= 3, "{turns} swings are no duang");
}

/// How tall its picture is, from the topmost pixel of it to the lowest.
fn tall(s: &mut Play) -> f32 {
    let f = s.p.frame();
    let seen = |y: &usize| f.body.px[y * f.body.w..][..f.body.w].iter().any(|p| p[3] > 128);
    let (top, bottom) = ((0..f.body.h).find(seen), (0..f.body.h).rfind(seen));
    (bottom.unwrap() - top.unwrap()) as f32
}

/// Lifted it is no block of wood: it gets longer towards the fingers, its shadow stays behind on the ground and gets small.
/// It is no noodle either.
#[test]
fn lifted_it_is_drawn_out_towards_the_fingers() {
    let trunk = Vec3::new(0.0, look::HIP.y + 0.2, 0.0);
    for held in [crown(), cheek(1.0), belly()] {
        let mut s = Play::new();
        let stands = tall(&mut s);
        s.take(held);
        assert!(s.go(Vec2::new(0.0, -150.0), 700.0));
        let mut most = 0.0f32;
        for _ in 0..40 {
            most = most.max(tall(&mut s) / stands);
            s.tick();
        }
        s.run(5.0);
        let hangs = tall(&mut s) / stands;
        println!("{held}: at first {most:.2} times as tall as it stands, then {hangs:.2}");
        assert!(most < 1.42 && hangs < 1.30, "{held}: a noodle, {most} times as tall, then {hangs}");
    }
    for held in [crown(), cheek(1.0)] {
        let mut s = Play::new();
        // From the fingers through the middle of its trunk to the skin on the other side.
        let other = onto(trunk - (held - trunk).normalize() * 2.0, trunk);
        let long = |s: &Play| s.p.where_is(held).distance(s.p.where_is(other));
        let shade = |s: &mut Play| {
            let f = s.p.frame();
            f.air.px.iter().map(|p| p[3] as u32).sum::<u32>()
        };
        let (was, dark) = (long(&s), shade(&mut s));
        s.take(held);
        assert!(s.go(Vec2::new(0.0, -150.0), 700.0));
        let mut most = 0.0f32;
        for _ in 0..30 {
            s.tick();
            most = most.max(long(&s) / was);
        }
        s.run(5.0);
        let (hangs, pale) = (long(&s) / was, shade(&mut s) as f32 / dark as f32);
        println!("{held}: {most:.2} times as long when it comes off, then {hangs:.2}; shade {pale:.2}");
        // (Held by a cheek, that is drawn out besides, and its trunk swings below the head.)
        assert!((1.12..=1.30).contains(&hangs) && most > hangs + 0.1 && most < 1.5, "{held}: {hangs} times as long, at first {most}");
        assert!(pale < 0.76, "{held}: the shade does not get smaller: {pale}");
    }
}

#[test]
fn it_gives_way_in_the_very_first_picture() {
    // (A dent in the belly goes straight away from us.)
    for rest in [cheek(1.0), cheek(-1.0), crown()] {
        let mut s = Play::new();
        s.take(rest);
        assert!(s.heard().contains(&Sound::SquishIn), "nothing is heard at once");
        s.tick();
        let first = s.off(rest).length();
        s.run(0.3);
        let later = s.off(rest).length();
        assert!(first > 0.5 * later && later > 1.0, "{rest}: {first} pixels at once, {later} later");
    }
}

/// How much darker its plumage is under the fingers than left and right of them (of 255): the pit they press into it.
fn pit(s: &mut Play) -> f32 {
    let hand = s.hand;
    let f = s.p.frame();
    let at = |dx: f32| {
        let (x, y) = ((hand.x + dx - f.x as f32) as usize, (hand.y - f.y as f32) as usize);
        let px = |i: usize| f.body.px[(y + i / 5 - 2) * f.body.w + x + i % 5 - 2];
        (0..25).map(|i| px(i)[..3].iter().map(|v| *v as f32).sum::<f32>()).sum::<f32>() / 75.0
    };
    (at(-42.0) + at(42.0)) * 0.5 - at(0.0)
}

/// Rubbed quickly or slowly, to and fro or round and round: the first stroke could still be a pull. But once they have turned
/// back the pit stays where the fingers are.
#[test]
fn the_pit_under_rubbing_fingers_stays_there() {
    let mut bad = vec![];
    for (secs, round) in [(0.67, false), (0.9, false), (1.5, false), (2.2, false), (2.6, false), (3.2, false), (1.2, true), (2.4, true)] {
        let mut s = Play::new();
        s.run(3.0);
        s.take(belly());
        let from = s.hand;
        let seen: Vec<f32> = (0..300).map(|i| {
            let a = i as f32 / 60.0 * std::f32::consts::TAU / secs;
            s.hand = from + if round { 20.0 * Vec2::new(a.sin(), a.cos() - 1.0) } else { 28.0 * Vec2::X * a.sin() };
            s.p.pointer(Pointer::Move(s.hand));
            s.tick();
            pit(&mut s)
        }).collect();
        // So long it takes until they have turned, and are half way back.
        let since = ((secs * if round { 0.88 } else { 0.42 } + 0.10) * 60.0) as usize;
        let low = seen[since..].iter().filter(|d| **d < 7.0).count();
        if low > 0 { bad.push(format!("{secs} s for once to and fro{}: for {low} pictures there is none: {seen:.0?}", if round { ", round" } else { "" })) }
    }
    assert!(bad.is_empty(), "it comes and goes:\n{}", bad.join("\n"));
}

/// Also when it leans aside under them.
#[test]
fn drawn_to_either_side_the_pit_goes_as_soon() {
    let deep = [22.0f32, 30.0].map(|far| [-1.0f32, 1.0].map(|side| {
        let mut s = Play::new();
        s.run(3.0);
        s.take(belly());
        s.run(0.1);
        s.go(Vec2::new(side * far, 0.0), 6.0 * far);
        s.run(0.35);
        pit(&mut s)
    }));
    assert!(deep.iter().all(|d| (d[0] - d[1]).abs() < 10.0), "to the left and to the right: {deep:.1?}");
}

#[test]
fn it_creaks_as_it_is_drawn_and_not_on_its_way_back() {
    for (rest, way) in [(cheek(1.0), Vec2::new(60.0, 0.0)), (belly(), Vec2::new(0.0, 60.0))] {
        let mut s = Play::new();
        s.take(rest);
        // Before the next picture: ears notice sooner than eyes when something is late.
        assert!(s.heard().contains(&Sound::SquishIn));
        let creaks = |s: &mut Play| s.p.cues().iter().filter(|c| c.sound == Sound::Stretch).map(|c| c.pull).collect::<Vec<_>>();
        s.go(way, 120.0);
        let out = creaks(&mut s);
        assert!((4..=7).contains(&out.len()) && out.windows(2).all(|w| w[1] - w[0] > 0.14), "{out:?}");
        s.go(way * -0.8, 120.0);
        assert_eq!(creaks(&mut s), []);
        // Drawn once more it begins again, from where it has got back to. (To and fro at once would be rubbing.)
        s.run(0.8);
        s.go(way * 0.8, 120.0);
        let again = creaks(&mut s);
        assert!(!again.is_empty() && again.len() < out.len(), "{again:?}");
        // The duang snaps back from where the last notch was.
        s.up();
        let duang = s.p.cues().into_iter().find(|c| format!("{:?}", c.sound).starts_with("Duang")).unwrap();
        let last = again[again.len() - 1];
        assert!((last..last + 0.15).contains(&duang.pull), "drawn {last}, let go at {}", duang.pull);
    }
}

/// It stands there again as if nothing had been.
fn calm(s: &mut Play) {
    s.p.play(Box::new(Stand), 0.0);
    s.run(1.5);
    s.heard();
    s.p.frame();
}

#[test]
fn a_small_foot_is_hit_without_aiming() {
    // A quick click on something small is off by six pixels or so, now and then by a dozen.
    let mut r = Rng::new(4);
    let mut off = move || Vec2::from_angle(r.range(0.0, std::f32::consts::TAU)) * 6.0 * (-2.0 * r.unit().max(1e-6).ln()).sqrt();
    let mut s = Play::new();
    s.p.settings.size = 0;
    s.p.come_home();
    let mut hits = 0;
    for k in 0..200 {
        calm(&mut s);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        s.hand = s.p.where_is(Vec3::new(side * look::ANKLE.x, 0.05, look::ANKLE.z + 0.16)) + off();
        s.p.pointer(Pointer::Down(s.hand));
        s.tick();
        s.heard();
        s.up();
        hits += s.heard().contains(&Sound::DuangFoot) as u32;
    }
    println!("{hits} of 200 clicks");
    assert!(hits >= 180, "only {hits} of 200 clicks hit it");
}

#[test]
fn what_holds_a_click_answers_it_and_nobody_sees_it() {
    let mut s = Play::new();
    for size in 0..3 {
        s.p.settings.size = size;
        s.p.come_home();
        calm(&mut s);
        let f = s.p.frame();
        assert!(f.same, "nothing has moved, and yet it is all drawn again");
        let (x, y, w) = (f.x, f.y, f.body.w);
        let thin: Vec<usize> = (0..f.body.px.len()).filter(|&i| f.body.px[i][3] == 1).collect();
        assert!(thin.len() > 300 && thin.iter().all(|&i| f.body.px[i][..3].iter().all(|c| *c <= 1)), "{} pixels of rim", thin.len());
        for i in thin.into_iter().step_by(17) {
            calm(&mut s);
            let at = Vec2::new((x + (i % w) as i32) as f32 + 0.5, (y + (i / w) as i32) as f32 + 0.5);
            // (The last click may have moved it by a hair still; and as long as the curl swings the picture is wider.)
            let f = s.p.frame();
            if f.body.px[(at.y as i32 - f.y) as usize * f.body.w + (at.x as i32 - f.x) as usize][3] == 0 {
                continue;
            }
            assert!(s.p.pointer(Pointer::Down(at)), "a click at {at} gets lost, size {size}, it stands at {}", s.p.spot);
            s.p.pointer(Pointer::Lost);
        }
    }
}

/// Most pictures are the last one, brought up to date where something has moved. A rim that stayed behind there would hold
/// clicks beside the duck.
#[test]
fn no_rim_is_left_where_a_limb_has_been() {
    let mut both = [Play::new(), Play::new()];
    for i in 0..320 {
        for s in &mut both {
            if i % 80 == 0 {
                s.p.play(acts::by_name("react", ["wing", "foot", "tuft", "butt"][i / 80]).unwrap(), 0.1);
            }
            s.tick();
        }
        // This one is always drawn from scratch.
        both[1].p.redraw();
        let [a, b] = both.each_mut().map(|s| s.p.frame().body.px.iter().map(|p| p[3] > 0).collect::<Vec<_>>());
        let off = a.iter().zip(&b).filter(|(a, b)| a != b).count();
        assert!(off < 60, "picture {i}: {off} pixels hold clicks in one of them only");
    }
}

/// People keep the mouse where it is and click on and on. By then the wing is off beating, and the foot up in the air: it
/// counts all the same, every time, and no click goes through to what is below.
#[test]
fn clicked_on_and_on_at_one_place_it_answers_every_time() {
    let other = Vec3::new(-1.0, 1.0, 1.0);
    let mut bad = vec![];
    for (name, spot, duang) in [
        ("wing", wing(), Sound::DuangWing), ("other wing", wing() * other, Sound::DuangWing),
        ("foot", foot(), Sound::DuangFoot), ("other foot", foot() * other, Sound::DuangFoot),
    ] {
        for gap in [0.12f32, 0.25, 0.40] {
            let mut s = Play::new();
            calm(&mut s);
            s.hand = s.p.where_is(spot);
            s.p.pointer(Pointer::Move(s.hand));
            let before = s.p.memory.touched;
            let (mut through, mut notes) = (0, vec![]);
            for _ in 0..12 {
                // A window gets only those clicks that land where its picture is not empty.
                let ours = s.p.solid(s.hand);
                if ours && s.p.pointer(Pointer::Down(s.hand)) {
                    s.run(0.05);
                    s.up();
                    s.tick();
                } else {
                    through += 1;
                    s.run(0.05);
                }
                notes.extend(s.p.cues().into_iter().filter(|c| c.sound == duang).map(|c| c.pitch));
                for _ in 0..((gap - 0.05) * 60.0).round() as usize {
                    s.p.frame();
                    s.tick();
                }
                s.p.frame();
            }
            let counted = s.p.memory.touched - before;
            // Up the scale it goes, and as long as they go on it does not begin anew.
            let on = notes.iter().skip(1).all(|n| *n > notes[0]);
            println!("{name}, every {gap} s: {through} of 12 clicks go through, {counted} count, {} notes, in one go: {on}", notes.len());
            if through > 0 || counted != 12 || notes.len() != 12 || !on {
                bad.push(format!("{name}, every {gap} s: {through} of 12 clicks go through, {counted} count, it sings {notes:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// All of it is up in the air, and nothing moves.
struct Aloft;
impl acts::Act for Aloft {
    fn name(&self) -> &'static str {
        "aloft"
    }
    fn room(&self) -> acts::Room {
        acts::Room { up: 4.0, ..acts::Room::default() }
    }
    fn step(&mut self, c: &mut acts::Ctx) -> acts::Flow {
        (c.pose.life, c.pose.curious, c.pose.at.y) = (0.0, 0.0, 1.5);
        acts::Flow::Stay
    }
}

/// Where it has just been clicked, and nowhere else, clicks are held although nothing is there any more: for a second, and
/// no further around than a fingertip. All others belong to whatever is below. Nor is one held where it was drawn to.
#[test]
fn the_place_of_a_click_is_held_for_a_moment_and_no_wider_than_a_fingertip() {
    for size in 0..3 {
        for (name, spot) in [("wing", wing()), ("foot", foot()), ("cheek", cheek(-1.0))] {
            for drawn in [0.0, 30.0] {
                let mut s = Play::new();
                s.p.settings.size = size;
                s.p.come_home();
                calm(&mut s);
                s.take(spot);
                s.run(0.05);
                if drawn > 0.0 {
                    s.go(Vec2::new(drawn, 0.0), 400.0);
                }
                s.up();
                s.p.play(Box::new(Aloft), 0.0);
                let (hand, mut until) = (s.hand, 0.0);
                for i in 1..=90 {
                    s.tick();
                    let t = i as f32 / 60.0;
                    let f = s.p.frame();
                    // Around the hand, further than anything of the duck comes down.
                    let near = (0..f.body.px.len()).filter(|&k| f.body.px[k][3] > 0).map(|k| Vec2::new((f.x + (k % f.body.w) as i32) as f32 + 0.5, (f.y + (k / f.body.w) as i32) as f32 + 0.5));
                    let near: Vec<f32> = near.map(|q| q.distance(hand)).filter(|d| *d < 22.0).collect();
                    let far = near.iter().fold(0.0f32, |a, b| a.max(*b));
                    assert!(near.is_empty() || drawn == 0.0 && t < 1.05, "{name}, size {size}, drawn {drawn}: after {t:.2} s {} pixels still hold clicks", near.len());
                    if !near.is_empty() {
                        until = t;
                        assert!((280..350).contains(&near.len()) && far < 10.8, "{name}, size {size}: {} pixels, up to {far:.1} away", near.len());
                    }
                }
                assert!(drawn > 0.0 || until > 0.9, "{name}, size {size}: it holds clicks for {until:.2} s only");
                // By now they all go through.
                assert!(!s.p.pointer(Pointer::Down(hand)), "{name}, size {size}, drawn {drawn}: a click that is not meant for it");
            }
        }
    }
}

#[test]
fn people_can_choose_how_it_feels() {
    let mut first = vec![];
    for stuff in 0..3 {
        let mut s = Play::new();
        s.p.feel(stuff);
        s.p.play(Box::new(Stand), 0.0);
        s.run(1.0);
        let rim = Rim::new(&mut s);
        s.take(cheek(1.0));
        s.go(Vec2::new(55.0, 0.0), 400.0);
        s.run(0.3);
        s.up();
        s.p.play(Box::new(Stand), 0.08);
        let swing: Vec<f32> = (0..120).map(|_| { s.tick(); rim.off(&mut s).y }).collect();
        let deep = (0..40).min_by(|&a, &b| swing[a].total_cmp(&swing[b])).unwrap();
        let rest = swing.iter().rposition(|v| v.abs() > 0.8).unwrap_or(0);
        println!("feel {stuff}: {:.1} % in at {:.0} ms, still after {:.2} s", swing[deep], (deep + 1) as f32 / 0.06, rest as f32 / 60.0);
        assert!(swing[deep] < -5.0 && rest < 75, "feel {stuff}: {} % in, still after {rest} pictures", swing[deep]);
        first.push(deep);
    }
    assert!(first[0] > first[1] && first[1] > first[2], "{first:?}");
}

/// People choose by what is written beside the three (site/pick.js), so that has to be true. Its cheek can be drawn out about
/// as far in all of them; they differ in how fast it swings then, and how often.
#[test]
fn what_is_said_of_the_three_feels_is_true() {
    let all: Vec<_> = (0..3).map(|stuff| {
        let mut s = Play::new();
        s.p.feel(stuff);
        calm(&mut s);
        let cheek = cheek(1.0);
        s.take(cheek);
        s.go(Vec2::new(85.0, 0.0), 300.0);
        s.run(0.5);
        let far = s.off(cheek).x;
        s.up();
        s.p.play(Box::new(Stand), 0.0);
        s.dt = 1.0 / 120.0;
        let x: Vec<f32> = (0..240).map(|_| { s.tick(); s.off(cheek).x }).collect();
        // Where it turns back, as long as people can see that: a pixel or more from where it comes to rest.
        let turns: Vec<usize> = (1..x.len() - 1).filter(|&i| x[i].abs() > 1.0 && (x[i] - x[i - 1]) * (x[i + 1] - x[i]) <= 0.0).collect();
        let swing = (turns[2] - turns[0]) as f32 / 120.0;
        println!("feel {stuff}: drawn out by {far:.1} px, {swing:.2} s to and fro, it turns back {} times, the last time after {:.2} s", turns.len(), turns[turns.len() - 1] as f32 / 120.0);
        (far, swing, turns.len())
    }).collect();
    let [sticky, jelly, firm] = all[..] else { unreachable!() };
    assert!(sticky.0 >= firm.0 && sticky.0 < 1.1 * firm.0, "one of them can be drawn out further: {all:?}");
    assert!(sticky.1 > 1.15 * jelly.1 && jelly.1 > 1.15 * firm.1, "how fast they swing: {all:?}");
    assert!(sticky.2 + 1 < jelly.2 && jelly.2 <= firm.2, "how often they swing: {all:?}");

    let page = include_str!("../../../site/pick.js");
    let row = page.lines().find(|l| l.contains("['手感'")).expect("the row of the feels");
    let words: Vec<&str> = row.rsplit_once('[').expect("what is said of them").1.split("', '").collect();
    assert!(!row.contains("拉得长") && words.len() == 3, "{words:?}");
    assert!(words[0].contains('慢') && words[1].contains("不快不慢") && words[2].contains('快') && !words[2].contains('慢'), "{words:?}");
    assert!(page.contains("长短看着一样"));
}

#[test]
fn whatever_comes_of_it_a_pinched_beak_quacks_at_once() {
    let beak = onto(Vec3::new(0.05, look::JAW.y + 0.05, 2.0), look::JAW);
    for mood in [15.0, 45.0, 90.0] {
        let mut s = Play::new();
        s.p.mood.set(mood);
        for nth in 0..8 {
            s.take(beak);
            s.run(0.1);
            s.heard();
            s.up();
            s.run(0.05);
            let first: Vec<_> = s.p.cues().iter().filter(|c| c.sound != Sound::DuangHead).map(|c| (c.sound, c.gain)).collect();
            assert!(matches!(first[..], [(Sound::Ga, g)] if g > 0.75), "mood {mood}, pinch {nth}: at first it says {first:?}");
            s.run(0.4);
            if nth == 0 && mood > 40.0 {
                assert!(s.heard().contains(&Sound::Quack), "the very first time it is ga-ga");
            }
            s.run(3.0);
            s.p.mood.set(mood);
        }
    }
}

/// Tapped once a second, for more than a minute: it gets hoarse, but each tap is answered with a quack, and the joke that
/// there is no holding its beak comes once a minute, not with every third tap.
#[test]
fn tapped_on_and_on_a_beak_answers_each_time() {
    let mut s = Play::new();
    s.p.mood.set(70.0);
    let mut jokes = vec![];
    for nth in 0..75 {
        s.p.mood.set(70.0);
        s.take(beak());
        s.run(0.1);
        s.heard();
        s.up();
        s.run(0.1);
        let first: Vec<_> = s.p.cues().iter().filter(|c| c.sound == Sound::Ga).map(|c| c.gain).collect();
        assert!(first.first().is_some_and(|g| *g > 0.25), "tap {nth}: {first:?}");
        s.run(0.8);
        let more = s.heard();
        if more.iter().filter(|c| **c == Sound::Ga).count() > 1 {
            jokes.push(nth);
        }
    }
    assert!(matches!(jokes[..], [2, b] if b >= 62), "there was no holding it after the taps {jokes:?}");
}

/// Pulled hard and let go it is startled first, and then does something about it: from the one to the other nothing jerks.
#[test]
fn out_of_its_surprise_it_goes_softly() {
    let mut bad = vec![];
    for (name, spot, way) in [("cheek", cheek(1.0), Vec2::new(70.0, 0.0)), ("other cheek", cheek(-1.0), Vec2::new(-70.0, 0.0)), ("belly", belly(), Vec2::new(0.0, 60.0)), ("crown", crown(), Vec2::new(0.0, -50.0))] {
        let mut s = Play::new();
        for nth in 0..8 {
            s.p.mood.set(70.0);
            s.take(spot);
            s.go(way, 900.0);
            s.run(0.3);
            s.up();
            assert_eq!(s.p.doing(), "react");
            s.dt = 1.0 / 120.0;
            s.run(0.25);
            // How it stands, moment for moment. It may go fast, but not in a single step.
            let stands: Vec<[f32; 6]> = (0..60).map(|_| {
                s.tick();
                let p = s.p.pose();
                [p.wing[0].raise, p.wing[1].raise, p.head.x, p.head.y, p.head.z, p.face.blush]
            }).collect();
            for (what, i) in (0..6).flat_map(|w| (1..58).map(move |i| (w, i))) {
                let step = |i: usize| (stands[i + 1][what] - stands[i][what]).abs();
                if step(i) > 0.06 && step(i) > 2.5 * step(i - 1).max(step(i + 1)) {
                    bad.push(format!("{name}, pull {nth}, {:.3} s after it was let go: {what} goes {:.2} in one step, {:.2} before and {:.2} after", 0.26 + i as f32 / 120.0, step(i), step(i - 1), step(i + 1)));
                }
            }
            s.dt = 1.0 / 60.0;
            s.run(3.0);
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// It has a present for them in its beak, or a mouthful of corn: that is no reason not to quack.
#[test]
fn a_beak_quacks_in_the_middle_of_something_else() {
    let beak = onto(Vec3::new(0.05, look::JAW.y + 0.05, 2.0), look::JAW);
    for name in ["give", "feed"] {
        let mut s = Play::new();
        s.p.memory.gift = Some(0);
        s.p.play(acts::by_name(name, "").unwrap(), 0.0);
        s.run(0.7);
        s.take(beak);
        s.run(0.1);
        s.heard();
        s.up();
        let all = s.heard();
        assert!(s.p.doing() == name && all.contains(&Sound::Ga), "{name}: now {}, it says {all:?}", s.p.doing());
    }
}

#[test]
fn a_beak_held_shut_bursts_out_when_it_is_let_go() {
    let mut s = Play::new();
    let beak = onto(Vec3::new(0.05, look::JAW.y + 0.05, 2.0), look::JAW);
    s.take(beak);
    for _ in 0..100 {
        s.tick();
        assert!(s.p.pose().beak < 0.05 || s.p.doing() != "held", "it speaks through your fingers");
    }
    let heard = s.heard();
    assert!(heard.contains(&Sound::Muffled) && !heard.contains(&Sound::Quack), "{heard:?}");
    s.up();
    s.run(0.05);
    let heard = s.heard();
    assert!(heard.contains(&Sound::DuangHead) && heard.contains(&Sound::Burst), "{heard:?}");
    s.run(0.05);
    assert!(s.p.pose().beak > 0.7, "its beak is open {} only", s.p.pose().beak);
    s.run(2.0);
    // Then it says the rest. Only pinched, it does so at once.
    assert!(s.heard().contains(&Sound::Quack));
    s.run(3.0);
    s.take(beak);
    s.run(0.1);
    s.up();
    s.run(0.1);
    assert!(!s.heard().contains(&Sound::Burst));
}

/// The same in the middle of what a pinch does not end, sad or not: words that do not get out, its cheeks full of them, and all
/// at once when it is let go. Only pinched, it quacks. And it goes on with what it does.
#[test]
fn whatever_it_is_in_the_middle_of_a_beak_held_shut_bursts_out() {
    let mut bad = vec![];
    for (name, with, mood, wait) in [
        ("low", "low", 40.0, 5.0), ("low", "", 15.0, 5.0), ("sit", "", 60.0, 5.0), ("sit", "", 15.0, 5.0), ("gloom", "", 0.0, 6.0),
        ("brood", "", 70.0, 7.0), ("feed", "0", 70.0, 1.3), ("give", "", 90.0, 0.5),
    ] {
        for held in [0.1, 1.6, 2.7] {
            let what = format!("{name} {with}, mood {mood}, held for {held} s");
            let mut s = Play::new();
            s.p.memory.gift = (name == "give").then_some(0);
            s.p.mood.set(mood);
            s.p.play(acts::by_name(name, with).unwrap(), 0.2);
            s.run(wait);
            s.take(beak());
            s.heard();
            let (mut said, mut open) = (0, 0.0f32);
            for k in 0..(held / s.dt).round() as usize {
                s.tick();
                said += s.heard().iter().filter(|c| **c == Sound::Muffled).count();
                if k > 12 {
                    open = open.max(s.p.pose().beak);
                }
            }
            let due = if held < SPEAKS { 0 } else { 1 + ((held - SPEAKS) / PROTEST) as usize };
            s.up();
            let mut heard: Vec<(f32, Sound)> = s.heard().into_iter().map(|c| (0.0, c)).collect();
            let mut wide = 0.0f32;
            for k in 1..=40 {
                s.tick();
                heard.extend(s.heard().into_iter().map(|c| (k as f32 * s.dt, c)));
                wide = wide.max(s.p.pose().beak);
            }
            let when = |x: Sound| heard.iter().filter(|h| h.1 == x).map(|h| h.0).collect::<Vec<_>>();
            let (burst, ga) = (when(Sound::Burst), when(Sound::Ga));
            println!("{what}: {said} words of {due}, open {open:.2}; then Burst {burst:.2?}, Ga {ga:.2?}, open {wide:.2}; now {}", s.p.doing());
            let right = if held < SPEAKS {
                burst.is_empty() && matches!(ga[..], [t] if t < 0.05)
            } else {
                matches!(burst[..], [t] if t < 0.05) && matches!(ga[..], [t] if (0.25..0.45).contains(&t)) && wide > 0.6
            };
            if said != due || open > 0.05 || !right || wide < 0.3 || s.p.doing() != name {
                bad.push(format!("{what}: {said} words of {due}, open {open:.2}; then Burst {burst:.2?}, Ga {ga:.2?}, open {wide:.2}; now {}", s.p.doing()));
            }
        }
    }
    assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
}

/// Held shut, its beak tries to speak soon, and from then on a little less than once a second. That is heard every time, and
/// every time once, however long a picture takes: now eight thousandths of a second, now a tenth, now and then a third.
#[test]
fn what_it_says_through_your_fingers_is_heard_on_time_and_only_once() {
    let mut r = Rng::new(21);
    let mut s = Play::new();
    let mut bad = vec![];
    for nth in 0..1000 {
        s.p.mood.set(70.0);
        s.p.play(Box::new(Stand), 0.0);
        s.dt = 0.1;
        s.run(1.0);
        s.heard();
        s.take(beak());
        let (long, mut held, mut said, mut off) = (r.range(0.05, 4.0), 0.0f32, 0, 0);
        while held < long {
            s.dt = if r.chance(0.05) { 0.3 } else { r.range(0.008, 0.120) };
            s.tick();
            // (More than a quarter of a second never counts at once.)
            held += s.dt.min(0.25);
            said += s.heard().iter().filter(|c| **c == Sound::Muffled).count();
            let due = if held < SPEAKS { 0 } else { 1 + ((held - SPEAKS) / PROTEST) as usize };
            off += (said != due) as usize;
        }
        let due = if held < SPEAKS { 0 } else { 1 + ((held - SPEAKS) / PROTEST) as usize };
        if off > 0 {
            bad.push(format!("hold {nth}, {held:.2} s long: heard {said} times, not {due}; wrong in {off} pictures"));
        }
        // Let go, it says it all.
        s.dt = 1.0 / 60.0;
        s.up();
        s.run(0.05);
        let heard = s.heard();
        assert!(heard.contains(if held > SPEAKS { &Sound::Burst } else { &Sound::Ga }), "hold {nth}, {held:.2} s long, then {heard:?}");
    }
    assert!(bad.is_empty(), "{} of 1000 times: {:#?}", bad.len(), &bad[..bad.len().min(20)]);
}

#[test]
fn all_of_the_duck_swings_along() {
    let mut s = Play::new();
    let rim = |s: &mut Play| {
        // The outline on the other side, at the height of its cheeks, and the top of its head without the hairs.
        let (y, x) = (s.p.where_is(cheek(-1.0)).y as i32, s.p.spot.x as i32 + 25);
        let f = s.p.frame();
        let solid = |x: i32, y: i32| f.body.px[(y - f.y) as usize * f.body.w + (x - f.x) as usize][3];
        let left = (f.x..).find(|&x| solid(x, y) > 127).unwrap() as f32 - solid((f.x..).find(|&x| solid(x, y) > 127).unwrap() - 1, y) as f32 / 255.0;
        let top = (f.y..).find(|&y| solid(x, y) > 127).unwrap() as f32;
        Vec2::new(left, top)
    };
    let rest = rim(&mut s);
    s.take(cheek(1.0));
    s.go(Vec2::new(68.0, -4.0), 400.0);
    s.run(0.2);
    s.up();
    let (mut a, mut b) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for _ in 0..24 {
        s.tick();
        let r = rim(&mut s) - rest;
        (a, b) = (a.min(r), b.max(r));
    }
    let swing = b - a;
    assert!(swing.x >= 4.0 && swing.y >= 4.0, "the rest of it moves by {swing} pixels only");
    assert!(b.x > 1.0 && a.x < -1.0, "the other cheek goes one way only: {} to {}", a.x, b.x);
}

#[test]
fn slowly_or_with_a_jerk_it_comes_off_the_desktop_and_into_the_hand() {
    for (speed, soonest, latest) in [(180.0, 0.45, 0.70), (500.0, 0.10, 0.25), (1400.0, 0.0, 0.10)] {
        for rest in [cheek(1.0), belly(), crown()] {
            let mut s = Play::new();
            s.take(rest);
            let t = s.t;
            assert!(s.go(Vec2::new(0.6, -0.8) * 260.0, speed), "{speed} px/s: it stays down");
            let took = (s.t - t) as f32;
            assert!((soonest..=latest).contains(&took), "{speed} px/s: off after {took} s");
            assert!(s.heard().contains(&Sound::Pop));
            // The hand stands still: the spot it holds is there soon.
            s.run(0.17);
            let gap = s.p.where_is(rest).distance(s.hand);
            assert!(gap < 8.0, "{speed} px/s: {gap} pixels from the hand");
        }
    }
}

#[test]
fn nothing_drops_out_of_the_hand() {
    // Lifted, then back to where it was taken: it hangs on until it is let go.
    let mut s = Play::new();
    s.take(cheek(1.0));
    assert!(s.go(Vec2::new(90.0, -90.0), 600.0));
    s.go(Vec2::new(-90.0, 90.0), 600.0);
    for _ in 0..120 {
        s.tick();
        assert_eq!(s.p.doing(), "carry");
    }
    s.up();
    s.run(1.6);
    assert_eq!(s.p.doing(), "idle");
    assert_eq!(s.p.home, s.p.spot, "it lives where it was put down");
}

#[test]
fn its_feet_stand_until_it_is_about_to_fly() {
    let mut s = Play::new();
    let sole = Vec3::new(look::ANKLE.x, 0.01, look::ANKLE.z + 0.08);
    let at = s.p.where_is(sole);
    s.take(cheek(1.0));
    s.go(Vec2::new(0.76 * LIFT * UNIT, 0.0), 300.0);
    s.run(0.3);
    assert!(s.p.where_is(sole).distance(at) < 1.0, "a foot slips by {}", s.p.where_is(sole).distance(at));
    assert!(s.p.pose().foot.iter().all(|f| f.at.y == 0.0));
    s.go(Vec2::new(0.12 * LIFT * UNIT, 0.0), 300.0);
    s.run(0.2);
    let up = s.p.pose().foot.iter().filter(|f| f.at.y > 0.05).count();
    assert_eq!(up, 1, "one foot leaves the ground when it can feel what comes");
    // A little back, and it calms down again.
    s.go(Vec2::new(-0.30 * LIFT * UNIT, 0.0), 300.0);
    s.run(0.3);
    assert!(s.p.pose().foot.iter().all(|f| f.at.y < 0.01));
}

#[test]
fn not_far_enough_it_always_springs_back() {
    for rest in [cheek(1.0), cheek(-1.0), belly(), crown()] {
        for k in 0..8 {
            let mut s = Play::new();
            let spot = s.p.spot;
            s.take(rest);
            let way = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
            assert!(!s.go(way * 0.96 * LIFT * UNIT, 900.0), "{rest}, way {k}: it flies too soon");
            s.up();
            assert_eq!(s.p.doing(), "react", "{rest}, way {k}");
            assert!(s.heard().iter().any(|c| format!("{c:?}").starts_with("Duang")));
            s.run(0.4);
            assert_eq!(s.p.spot, spot);
        }
    }
}

#[test]
fn one_part_rings_on_while_another_is_taken() {
    let mut s = Play::new();
    let c = cheek(1.0);
    s.take(c);
    s.go(Vec2::new(68.0, 0.0), 500.0);
    s.run(0.2);
    s.up();
    s.dt = 1.0 / 120.0;
    s.run(0.05);
    let before = s.off(c).x;
    s.take(belly());
    let (mut last, mut turns, mut side) = (before, 0, before.signum());
    for _ in 0..60 {
        s.tick();
        let x = s.off(c).x;
        assert!((x - last).abs() < 12.0, "the cheek jumps from {last} to {x}");
        if x.signum() != side && x.abs() > 2.0 {
            (turns, side) = (turns + 1, x.signum());
        }
        last = x;
    }
    assert!(turns >= 2, "the cheek stops dead");
}

#[test]
fn a_stutter_does_not_blow_it_up() {
    let mut s = Play::new();
    let c = cheek(1.0);
    s.take(c);
    s.go(Vec2::new(68.0, 0.0), 500.0);
    let out = s.off(c).length();
    s.up();
    s.run(0.05);
    s.dt = 0.5;
    s.tick();
    assert!(s.off(c).length() < out, "{} pixels off after a stutter", s.off(c));
    s.dt = 1.0 / 60.0;
    s.run(2.5);
    assert!(s.off(c).length() < 1.0);
}

#[test]
fn thirty_or_a_hundred_and_forty_four_pictures_a_second_feel_the_same() {
    let mut seen: Vec<Vec<Vec2>> = Vec::new();
    for hz in [30.0f32, 60.0, 144.0] {
        let mut s = Play::new();
        let c = cheek(1.0);
        s.take(c);
        s.go(Vec2::new(68.0, 0.0), 500.0);
        s.run(0.6);
        s.up();
        s.dt = 1.0 / hz;
        // Every tenth of a second: a whole number of pictures at 30 and 60, and nearly one at 144.
        let mut all = Vec::new();
        let mut t = 0.0;
        for k in 1..=4 {
            while t < k as f32 * 0.1 - 1e-4 {
                let rest = k as f32 * 0.1 - t;
                s.dt = (1.0 / hz).min(rest);
                s.tick();
                t += s.dt;
            }
            all.push(s.off(c));
        }
        seen.push(all);
    }
    for other in &seen[1..] {
        for (a, b) in seen[0].iter().zip(other) {
            assert!(a.distance(*b) < 0.5, "{a} here, {b} there");
        }
    }
}

#[test]
fn when_it_is_quiet_nothing_is_drawn_for_nothing() {
    let mut s = Play::new();
    s.take(cheek(1.0));
    s.go(Vec2::new(60.0, 0.0), 500.0);
    s.up();
    assert_eq!(s.p.pace(), 60.0);
    // By then it has done with its answer, and a pointer that lies still is no news any more.
    s.run(9.0);
    let (mut quiet, mut busy) = (0, 0);
    for _ in 0..600 {
        s.tick();
        // It may scratch itself in between; a hop or two after that it has to be still again.
        if s.p.doing() == "idle" {
            (quiet, busy) = (quiet + 1, busy + (s.p.pace() > 30.0) as u32);
        }
    }
    assert!(quiet > 100 && busy * 4 < quiet, "{busy} of {quiet} pictures at full pace, though nothing happens");
}

#[test]
fn fingers_never_stick() {
    let mut s = Play::new();
    s.take(cheek(1.0));
    s.go(Vec2::new(40.0, 0.0), 500.0);
    assert_eq!(s.p.cursor(), Cursor::Closed);
    // Another window took the button.
    s.p.pointer(Pointer::Lost);
    s.tick();
    assert_eq!(s.p.doing(), "react");
    assert_ne!(s.p.cursor(), Cursor::Closed);
    // Down and up within one picture still count as a poke; twice down, or up without down, do no harm.
    s.run(3.0);
    s.take(belly());
    s.up();
    assert!(s.heard().contains(&Sound::DuangBelly));
    s.p.pointer(Pointer::Up(s.hand));
    s.take(belly());
    s.p.pointer(Pointer::Down(s.hand));
    s.up();
    s.run(4.0);
    assert_eq!(s.p.doing(), "idle");
    // Nonsense from a broken driver.
    assert!(!s.p.pointer(Pointer::Down(Vec2::new(f32::NAN, 3.0))));
    s.run(0.1);
    assert!(s.p.where_is(belly()).is_finite());
}

#[test]
fn caught_in_the_air_it_hangs_on() {
    let mut s = Play::new();
    s.take(crown());
    s.go(Vec2::new(0.0, -300.0), 1500.0);
    s.go(Vec2::new(0.0, -200.0), 1500.0);
    s.run(0.5);
    s.up();
    s.run(0.05);
    assert_eq!(s.p.doing(), "drop");
    s.take(crown());
    // (A short press would send it up again: acts/keepy.rs.)
    s.run(0.27);
    assert_eq!(s.p.doing(), "carry");
    let mut last = s.p.where_is(belly());
    for _ in 0..30 {
        s.tick();
        let now = s.p.where_is(belly());
        assert!(now.distance(last) < 25.0, "it jumps by {}", now.distance(last));
        last = now;
    }
}

#[test]
fn made_bigger_in_the_hand_it_stays_in_the_hand() {
    let mut s = Play::new();
    let c = crown();
    s.take(c);
    s.go(Vec2::new(0.0, -200.0), 800.0);
    s.run(1.5);
    s.p.settings.size = 2;
    for _ in 0..90 {
        s.tick();
        let gap = s.p.where_is(c).distance(s.hand) / s.p.unit();
        assert!(gap < 0.32, "{gap} units from the hand");
    }
    assert!((s.p.unit() - 134.0).abs() < 1.0);
}

#[test]
fn thrown_against_the_edge_it_bounces_off_and_lands_on_its_feet() {
    let mut s = Play::new();
    s.take(crown());
    // It is carried on to the hand's place, then thrown to the right.
    s.go(Vec2::new(0.0, -160.0), 900.0);
    s.run(0.4);
    for _ in 0..12 {
        s.hand.x += 45.0;
        s.p.pointer(Pointer::Move(s.hand));
        s.tick();
    }
    s.heard();
    s.up();
    let (mut most, mut back) = (0.0f32, false);
    for _ in 0..180 {
        let x = s.p.spot.x;
        s.tick();
        most = most.max(s.p.spot.x);
        back |= s.p.spot.x < x - 1.0;
    }
    assert!(most > 1500.0 && most < 1600.0, "it got to {most}");
    assert!(back, "it does not bounce");
    let cues = s.p.cues();
    let hit = cues.iter().find(|c| c.sound == Sound::DuangBelly).expect("it hits the edge without a duang");
    assert!(hit.pull > 0.5 && hit.ring.is_some(), "so hard a throw, and only {hit:?}");
    assert!(cues.iter().any(|c| c.sound == Sound::Thud));
    assert!(s.p.pose().roll.abs() < 1e-3 && s.p.spot == s.p.keep(s.p.spot));
}

#[test]
fn put_down_at_the_edge_it_goes_and_hides_there() {
    for side in [1.0f32, -1.0] {
        let mut s = Play::new();
        s.take(crown());
        s.go(Vec2::new(0.0, -120.0), 900.0);
        let edge = if side > 0.0 { 1600.0 } else { 0.0 };
        for _ in 0..90 {
            s.hand.x += (edge - side * 30.0 - s.hand.x) * 0.2;
            s.p.pointer(Pointer::Move(s.hand));
            s.tick();
        }
        s.up();
        let mut hid = false;
        for _ in 0..90 {
            s.tick();
            hid |= s.p.doing() == "edge";
        }
        assert!(hid, "side {side}: it stays in the open");
        assert!((s.p.home.x - edge).abs() < 140.0);
    }
}

/// Behind the edge it gets away without a word: it would take that back before anybody has read it. Elsewhere it goes on talking when it
/// has been put down.
#[test]
fn it_slips_behind_the_edge_without_a_word() {
    let mut said = [0, 0];
    for seed in 0..40 {
        for (k, x) in [1570.0, 800.0].into_iter().enumerate() {
            let mut s = Play::new();
            s.p.settings.talk = true;
            s.p.rng = Rng::new(seed);
            s.take(crown());
            s.go(Vec2::new(0.0, -120.0), 900.0);
            // (What it says while it hangs there is over by then.)
            for i in 0.. {
                s.hand.x += (x - s.hand.x) * 0.1;
                s.p.pointer(Pointer::Move(s.hand));
                s.tick();
                if i > 60 && s.p.words().is_none() {
                    break;
                }
            }
            s.up();
            let mut hid = false;
            for _ in 0..90 {
                s.tick();
                hid |= s.p.doing() == "edge";
                said[k] += s.p.words().is_some() as usize;
            }
            assert_eq!(hid, k == 0, "seed {seed}, put down at {x}");
        }
    }
    assert!(said[0] == 0, "on its way behind the edge there are words for {} pictures", said[0]);
    assert!(said[1] > 200, "in the middle of the screen it has nothing to say either: {said:?}");
}

/// Wings beat, the beak quacks, feet slap, whichever of its answers it gives.
#[test]
fn every_part_has_its_own_voice() {
    for name in react::names() {
        let mut s = Play::new();
        s.p.play(react::by_name(&name).unwrap(), 0.08);
        let mut heard = Vec::new();
        for _ in 0..240 {
            s.tick();
            heard.extend(s.heard());
        }
        assert_eq!(s.p.doing(), "idle", "{name} never ends");
        let must = match name.split(':').next().unwrap() {
            "wing" | "wing2" => Some(Sound::Flap),
            "beak" => Some(Sound::Quack),
            "chain" => Some(Sound::Ga),
            "foot" | "foot2" => Some(Sound::Step),
            _ => None,
        };
        assert!(must.is_none_or(|m| heard.contains(&m)), "{name}: {heard:?}");
    }
}

#[test]
fn put_down_in_a_corner_it_stands_on_the_ground() {
    let mut s = Play::new();
    s.take(crown());
    let corner = Vec2::new(15.0, 895.0);
    s.go(corner - s.hand, 1500.0);
    for _ in 0..60 {
        s.p.pointer(Pointer::Move(corner));
        s.tick();
    }
    let floor = 900.0 - 0.1 * s.p.unit();
    assert!(s.p.spot.y > floor + 50.0, "its feet hang below the screen: {}", s.p.spot);
    s.hand = corner;
    s.up();
    s.tick();
    let mut last = s.p.spot;
    while s.p.doing() == "drop" {
        last = s.p.spot;
        s.tick();
    }
    assert!((last.y - floor).abs() < 2.0 && last.x < 60.0, "it stands at {last}, the ground is at {floor}");
    s.run(1.0);
    assert!(s.p.keep(s.p.home).distance(s.p.home) < 1.0, "it lives off the screen, at {}", s.p.home);
}

#[test]
fn no_answer_is_cut_off_by_the_edge_of_the_picture() {
    for (k, name) in react::names().iter().enumerate() {
        let mut s = Play::new();
        s.p.settings.size = (k % 3) as u8;
        s.p.come_home();
        s.p.play(react::by_name(name).unwrap(), 0.08);
        for i in 0..220 {
            s.tick();
            if i % 4 > 0 {
                continue;
            }
            assert!(s.whole(), "{name} is cut off after {} s", i as f32 / 60.0);
        }
    }
}

#[test]
fn nothing_is_cut_off_however_it_is_drawn_and_shaken() {
    let parts = [
        ("cheek", cheek(1.0)), ("belly", belly()), ("head", crown()), ("curl", SCALP + Vec3::new(0.07, 0.14, 0.06)),
        ("wing", look::SHOULDER + Vec3::new(0.20, -0.20, 0.03)), ("foot", look::ANKLE + Vec3::new(0.0, -0.03, 0.25)), ("beak", look::JAW + Vec3::new(0.0, 0.08, 0.31)),
    ];
    for (name, spot) in parts {
        for k in 0..8 {
            let mut s = Play::new();
            s.p.settings.size = (k % 3) as u8;
            // Cheerful, it is at its most springy.
            s.p.mood.level = 95.0;
            s.p.come_home();
            s.run(0.3);
            let (unit, way) = (s.p.unit(), Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4));
            let look = |s: &mut Play, secs: f32, what: &str| {
                for i in 0..(secs * 30.0) as usize {
                    s.run(1.0 / 30.0);
                    assert!(s.whole(), "drawn by the {name} at {}°, {what}: cut off after {:.2} s", k * 45, i as f32 / 30.0);
                }
            };
            // With a jerk, as far as it goes, and let go.
            s.take(spot);
            s.go(way * 0.95 * LIFT * unit, 20.0 * unit);
            look(&mut s, 0.2, "held");
            s.up();
            look(&mut s, 0.7, "let go");
            s.run(3.0);
            // Off the desktop, to and fro as fast as a hand can, and thrown.
            s.take(spot);
            s.go(way * 1.6 * LIFT * unit, 20.0 * unit);
            for i in 0..8 {
                let to = s.hand + if i % 2 == 0 { way * -3.0 * unit } else { way * 3.0 * unit };
                for _ in 0..8 {
                    s.hand += (to - s.hand) * 0.35;
                    s.p.pointer(Pointer::Move(s.hand));
                    look(&mut s, 1.0 / 30.0, "shaken");
                }
            }
            s.up();
            look(&mut s, 1.2, "thrown");
        }
    }
}

/// How many pieces the duck is in, as people see it: patches of the picture that do not touch each other. (Its shadow and what
/// flies about are on another sheet.)
fn pieces(s: &mut Play) -> Vec<usize> {
    let f = s.p.frame();
    let (w, h) = (f.body.w, f.body.h);
    let mut on: Vec<bool> = f.body.px.iter().map(|p| p[3] > 60).collect();
    let mut sizes = vec![];
    for i in 0..w * h {
        if !std::mem::take(&mut on[i]) {
            continue;
        }
        let (mut size, mut next) = (0, vec![i]);
        while let Some(i) = next.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            for (x, y) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                if x < w && y < h && std::mem::take(&mut on[y * w + x]) {
                    next.push(y * w + x);
                }
            }
        }
        sizes.push(size);
    }
    sizes.sort();
    sizes.into_iter().filter(|n| *n > 8).collect()
}

/// Caught in the middle of a walk, or while it looks round, and drawn to every side: its feet and wings stay on it.
fn in_one_piece(spot: Vec3) {
    let mut bad = vec![];
    for turn in -4..=4 {
        for k in 0..8 {
            let (yaw, way) = (turn as f32 * 0.3, Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4));
            let mut s = Play::new();
            s.p.play(Box::new(Turned(yaw)), 0.0);
            s.run(0.4);
            s.p.frame();
            s.hand = s.p.where_is(spot);
            // (On its other side nobody can take hold of it.)
            if !s.p.pointer(Pointer::Down(s.hand)) {
                continue;
            }
            for secs in [0.1, 0.5] {
                s.go(way * 0.45 * LIFT * s.p.unit(), 9.0 * s.p.unit());
                s.run(secs);
                let n = pieces(&mut s);
                if n.len() != 1 {
                    bad.push(format!("turned by {yaw:.1}, drawn to {}° ({}): {n:?}", k * 45, s.p.doing()));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} times it is in pieces:\n{}", bad.len(), bad.join("\n"));
}
macro_rules! in_one_piece {
    ($($name:ident $spot:expr;)*) => { $(#[test] fn $name() { in_one_piece($spot) })* };
}
in_one_piece! {
    in_one_piece_by_its_cheek cheek(1.0);
    in_one_piece_by_its_other_cheek cheek(-1.0);
    in_one_piece_by_its_belly belly();
    in_one_piece_by_its_head crown();
    in_one_piece_by_its_wing wing();
    in_one_piece_by_its_foot foot();
    in_one_piece_by_its_beak beak();
}

#[test]
fn a_dozen_pinches_blow_it_up() {
    let mut s = Play::new();
    for _ in 0..12 {
        s.take(cheek(1.0));
        s.run(0.05);
        s.up();
        s.run(0.4);
    }
    let heard = s.heard();
    assert_eq!(heard.iter().filter(|c| **c == Sound::DuangCheek).count(), 12);
    assert!(heard.ends_with(&[Sound::Squeak, Sound::Squeak]), "{heard:?}");
    // A needle in a balloon.
    s.run(0.6);
    s.heard();
    s.take(belly());
    assert!(s.heard().contains(&Sound::Puff));
}

/// Eyes and ears count the same wobbles: when the pinched spot turns back, the note of its duang turns with it. In low
/// spirits, on an ordinary day, and happy; whatever people have chosen it to be made of; five times in a row.
/// A beak is made of horn: it is back with one jerk, and does not wobble. There only the beginning of its sound counts.
/// It knows nothing of the shape that is drawn out. Whoever changes that, or a spring, reads here what it did to the sound
/// (`-- --nocapture`), and sets it right in `Soft::ring`.
#[test]
fn a_duang_turns_when_the_spot_is_seen_to() {
    // Every turn: how much later it is heard than seen (ms), how much alike the two are then, and which one it is.
    let mut all: Vec<(f32, f32, String)> = vec![];
    // (The last number: its note.)
    for (part, rest, way, hz) in [
        ("cheek", cheek(1.0), Vec2::new(60.0, 0.0), 330.0), ("belly", belly(), Vec2::new(0.0, 60.0), 220.0),
        ("head", crown(), Vec2::new(0.0, -50.0), 262.0), ("wing", wing(), Vec2::new(45.0, 0.0), 392.0),
        ("brow, to the side", brow(), Vec2::new(50.0, 0.0), 262.0), ("brow, to the other", brow(), Vec2::new(-50.0, 0.0), 262.0),
        ("brow, up and aside", brow(), Vec2::new(35.0, -35.0), 262.0),
        ("foot", foot(), Vec2::new(45.0, 0.0), 523.0), ("beak", beak(), Vec2::new(0.0, 40.0), 262.0),
    ] {
        let from = all.len();
        for (stuff, mood) in (0..3).flat_map(|k| [10.0, 65.0, 95.0].map(|m| (k, m))) {
            let mut s = Play::new();
            s.p.mood.set(mood);
            s.p.feel(stuff);
            s.run(4.0);
            for pinch in 1..=5 {
                s.p.play(Box::new(Stand), 0.0);
                s.run(0.05);
                s.take(rest);
                s.go(way, 900.0);
                s.run(0.12);
                s.p.cues();
                s.up();
                let cue = s.p.cues().into_iter().find(|c| c.ring.is_some()).expect("a duang");
                s.p.play(Box::new(Stand), 0.0);
                // The sound begins with the first picture. From then on we look 240 times a second.
                s.tick();
                s.dt = 1.0 / 240.0;
                let seen: Vec<f32> = (0..200).map(|_| { let x = s.off(rest).dot(way.normalize()); s.tick(); x }).collect();
                s.dt = 1.0 / 60.0;
                s.run(0.4);
                let sound = synth::render(&cue, pinch);
                if part == "beak" {
                    assert!(seen.iter().all(|x| x.abs() < 7.0), "it does wobble, and has to be heard to: {seen:?}");
                    let top = sound.iter().fold(0.0f32, |a, v| a.max(v.abs()));
                    let starts = cue.delay + sound.iter().position(|v| v.abs() > 0.1 * top).unwrap() as f32 / synth::RATE as f32;
                    all.push((starts * 1000.0, 1.0, format!("{part}, feel {stuff}, mood {mood}, pinch {pinch}")));
                    continue;
                }
                let notes = melody(&sound, hz * cue.pitch);
                let near = 0.3 / cue.ring.unwrap().hz;
                for i in (9..seen.len() - 1).filter(|&i| (seen[i] - seen[i - 1]) * (seen[i + 1] - seen[i]) <= 0.0 && seen[i].abs() > 3.0) {
                    let turn = i as f32 / 240.0;
                    // Around it the notes go the other way than the flesh. How much alike are the two, `ms` later?
                    let alike = |ms: i32| {
                        let lag = ms as f32 / 1000.0;
                        let two: Vec<_> = notes.iter().filter(|n| (n.0 - lag - turn).abs() < near).filter_map(|n| {
                            let at = ((n.0 - lag) * 240.0).max(0.0);
                            let (a, b) = (seen.get(at as usize)?, seen.get(at as usize + 1)?);
                            Some([-(a + (b - a) * at.fract()), n.1])
                        }).collect();
                        let mean = [0, 1].map(|i| two.iter().map(|p| p[i]).sum::<f32>() / two.len() as f32);
                        let with = |i: usize, j: usize| two.iter().map(|p| (p[i] - mean[i]) * (p[j] - mean[j])).sum::<f32>();
                        with(0, 1) / (with(0, 0) * with(1, 1)).sqrt()
                    };
                    let lag = (-70..=70).max_by(|a, b| alike(*a).total_cmp(&alike(*b))).unwrap();
                    all.push((lag as f32, alike(lag), format!("{part}, feel {stuff}, mood {mood}, pinch {pinch}, its turn at {turn:.3} s")));
                }
            }
        }
        let (of, n) = (&all[from..], all.len() - from);
        let (soon, late, sum, like) = of.iter().fold((99.0f32, -99.0f32, 0.0, 1.0f32), |a, t| (a.0.min(t.0), a.1.max(t.0), a.2 + t.0, a.3.min(t.1)));
        println!("{part}: {n} turns, heard {soon} to {late} ms after they are seen, {:.0} on average, alike {like:.2} or more", sum / n as f32);
        // Of a wing not much is seen, but the others swing back each time.
        assert!(part == "wing" || n >= 45, "{part}: only {n} turns are seen");
    }
    // So far apart, a sound and what makes it are still one thing.
    let off: Vec<_> = all.iter().filter(|t| t.0.abs() > 40.0 || t.1 < 0.9).collect();
    assert!(off.is_empty(), "{} of {} turns are not heard when they are seen: {off:#?}", off.len(), all.len());
}
fn brow() -> Vec3 {
    onto(Vec3::new(0.05, look::EYE[1] + 0.32, 2.0), Vec3::new(0.0, look::NECK.y + 0.4, 0.0))
}
fn wing() -> Vec3 {
    onto(Vec3::new(1.6, look::HIP.y + 0.30, 0.1), Vec3::new(0.0, look::HIP.y + 0.30, 0.0))
}
fn beak() -> Vec3 {
    onto(Vec3::new(0.05, look::JAW.y + 0.05, 2.0), look::JAW)
}
fn foot() -> Vec3 {
    look::ANKLE + Vec3::new(0.0, 0.05 - look::ANKLE.y, 0.16)
}

/// The melody of a sound: when (s), and how high (semitones above `hz`). Taken from the time between two rises through
/// zero, once everything above the lowest tone is taken away. Ears follow no single swing: what lies within 12 ms is one note.
fn melody(x: &[f32], hz: f32) -> Vec<(f32, f32)> {
    let k = 1.0 - (-std::f32::consts::PI * hz / synth::RATE as f32).exp();
    let (mut low, mut last, mut rise) = ([0.0f32; 4], 0.0, None);
    let mut all = vec![];
    for (i, v) in x.iter().enumerate() {
        let mut v = *v;
        for l in &mut low {
            *l += k * (v - *l);
            v = *l;
        }
        if last <= 0.0 && v > 0.0 {
            let at = (i as f32 - v / (v - last)) / synth::RATE as f32;
            all.extend(rise.map(|r: f32| ((at + r) / 2.0, 12.0 * (1.0 / (at - r) / hz).log2())));
            rise = Some(at);
        }
        last = v;
    }
    all.iter().map(|n: &(f32, f32)| {
        let near = all.iter().filter(|m| (m.0 - n.0).abs() < 0.012);
        let (sum, many) = near.fold((0.0, 0.0), |a, m| (a.0 + m.1, a.1 + 1.0));
        (n.0, sum / many)
    }).collect()
}

/// Rubbed to and fro for five seconds, slowly or quickly, a little way or a long one, it is the happier for it.
#[test]
fn slow_rubbing_does_it_good_too() {
    let mut bad = vec![];
    for reach in [28.0f32, 45.0, 60.0] {
        for secs in [0.8f32, 1.6, 2.2, 2.6, 3.2] {
            let mut s = Play::new();
            s.p.mood.set(60.0);
            s.run(3.0);
            let was = s.p.mood.level;
            s.take(belly());
            let from = s.hand;
            for i in 0..300 {
                s.hand = from + Vec2::X * reach * (i as f32 / 60.0 * std::f32::consts::TAU / secs).sin();
                s.p.pointer(Pointer::Move(s.hand));
                s.tick();
            }
            s.up();
            s.run(2.0);
            let more = s.p.mood.level - was;
            if !(5.0..15.0).contains(&more) { bad.push(format!("{reach} pixels to and fro in {secs} s: {more:.1} points")) }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
