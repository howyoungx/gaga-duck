//! While it is small, and while it is half grown, six of the things they do together go another way: from the
//! beginning to the end, with a hand and without one, at a desk and on a telephone; the cross ends every one of them; and whoever is
//! grown up knows nothing of all this.
mod common;
use common::{at, Life};
use gaga_core::acts::by_name;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::Vec2;
use gaga_core::grow::Stage;
use gaga_core::pet::{Area, Means, Pointer};

const FLUFF: &str = "grow.young 1\ngrow.stage 0\ngrow.up 2\n";
const LANKY: &str = "grow.young 1\ngrow.stage 1\ngrow.up 9\n";
const PHONE: Area = Area { x: 0.0, y: 0.0, w: 390.0, h: 844.0, scale: 1.0 };
const SMALL: [&str; 3] = ["hide", "bath", "tug"];
const HALF: [&str; 3] = ["sing", "photo", "cake"];

fn life(age: &str, phone: bool) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    if phone {
        (l.p.areas, l.p.spot, l.p.means) = (vec![PHONE], Vec2::new(195.0, 700.0), Means::Touch);
        l.p.home = l.p.spot;
    }
    let kept = l.p.save();
    l.p.load(&(kept + age));
    l.p.memory.grow.out = false;
    l.p.mood.set(60.0);
    l.go(1.0);
    l.forget();
    l
}
fn starts(l: &mut Life, name: &str) {
    l.p.play(by_name("do", name).unwrap(), 0.3);
}
/// Until it does something else, at most so long. With `hand`: somebody rubs, presses and draws all over it. And `sees` looks at every step.
fn plays(l: &mut Life, most: f64, hand: bool, mut sees: impl FnMut(&mut Life)) -> f64 {
    let (name, from) = (l.p.doing(), l.now.unix);
    let mut n = 0;
    while l.p.doing() == name {
        let t = l.now.unix - from;
        assert!(t < most, "{name}: for {t} s already");
        if hand {
            let u = l.p.unit();
            let k = n as f32 / 60.0;
            let spots = [Vec2::new(0.3 * (k * 21.0).sin(), 1.0), Vec2::new(1.1, 0.02), Vec2::new(0.4 * (k * 9.0).sin(), 0.35), Vec2::new(1.1, 2.1)];
            let q = spots[(k / 2.0) as usize % 4];
            let at = l.p.spot + Vec2::new(q.x, -q.y) * u;
            match n % 120 {
                1 => l.p.pointer(Pointer::Down(at)),
                100 => l.p.pointer(Pointer::Up(at)),
                _ => l.p.pointer(Pointer::Move(at)),
            };
        }
        l.step(1.0 / 60.0);
        if n % 12 == 0 {
            sees(l);
        }
        n += 1;
    }
    l.p.pointer(Pointer::Lost);
    l.now.unix - from
}
/// Everything of it that can be seen: how far to the left and to the right it goes.
fn wide(l: &mut Life) -> Option<(f32, f32)> {
    let f = l.p.frame();
    let w = f.body.w;
    let mut o: Option<(f32, f32)> = None;
    for (i, p) in f.body.px.iter().enumerate() {
        if p[3] > 200 {
            let x = (f.x + (i % w) as i32) as f32;
            o = Some(o.map_or((x, x), |(a, b)| (a.min(x), b.max(x))));
        }
    }
    o
}

#[test]
fn each_of_the_six_is_played_to_its_end() {
    for (age, stage, names) in [(FLUFF, Stage::Fluff, SMALL), (LANKY, Stage::Lanky, HALF)] {
        for name in names {
            for (phone, hand) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut l = life(age, phone);
                assert_eq!(l.p.memory.grow.stage(), stage);
                starts(&mut l, name);
                let long = plays(&mut l, 95.0, hand, |l| {
                    l.p.frame();
                });
                assert!(long > 6.0, "{name}: over after {long} s");
                l.go(3.0);
                assert!(l.p.pose().at.length() < 0.2 && l.p.pose().squash > 0.8 && l.p.pose().pitch.abs() < 0.2, "{name}: it stays like {:?}", l.p.pose());
            }
        }
    }
}

#[test]
fn the_cross_ends_it_at_any_moment() {
    for (age, names) in [(FLUFF, SMALL), (LANKY, HALF)] {
        for name in names {
            for when in [2.5, 6.0, 9.0, 13.0] {
                let mut l = life(age, false);
                starts(&mut l, name);
                l.go(when);
                let Some(x) = l.p.cross() else { continue };
                l.p.pointer(Pointer::Down(x));
                l.step(1.0 / 60.0);
                l.p.pointer(Pointer::Up(x));
                l.go(1.5);
                assert_ne!(l.p.doing(), name, "after {when} s");
                l.go(1.0);
                assert!(!l.p.busy());
            }
        }
    }
}

#[test]
fn they_have_their_own_words() {
    for (age, name, own) in [(FLUFF, "hide", "small"), (FLUFF, "bath", "small"), (FLUFF, "tug", "small"), (LANKY, "sing", "half"), (LANKY, "photo", "half"), (LANKY, "cake", "half")] {
        let deed = DEEDS.iter().find(|d| d.name == name).unwrap();
        let words = deed.says.iter().find(|s| s.0 == format!("{name}.{own}")).unwrap().1;
        assert!(words.len() >= 4);
        let said = |l: &Life| l.said.iter().any(|s| words.contains(&&*s.1));
        // Somebody plays with it; and not all of them say something every time.
        let any = (0..4).any(|_| {
            let mut l = life(age, false);
            starts(&mut l, name);
            plays(&mut l, 95.0, true, |_| {});
            said(&l)
        });
        // (To make its voice break the stick has to be held up there; and to sink a ship takes a lot of foam; and who presses too soon
        // hears nothing.)
        let any = any || {
            let mut l = life(age, false);
            starts(&mut l, name);
            for i in 0..1800 {
                let (u, k) = (l.p.unit(), i as f32 / 60.0);
                let q = if name == "bath" { Vec2::new(0.3 * (k * 26.0).sin(), if k < 8.0 { -1.1 } else { -1.75 }) } else { Vec2::new(1.1 + 0.1 * (k * 7.0).sin(), -2.0) };
                l.p.pointer(Pointer::Move(l.p.spot + q * u));
                if name == "photo" && i % 180 == 179 {
                    let button = l.p.spot + Vec2::new(1.1, -0.02) * u;
                    l.p.pointer(Pointer::Down(button));
                    l.step(1.0 / 60.0);
                    l.p.pointer(Pointer::Up(button));
                }
                l.step(1.0 / 60.0);
            }
            said(&l)
        };
        assert!(any, "{name}");
        // And who is grown up never says that.
        let mut l = life("", false);
        starts(&mut l, name);
        plays(&mut l, 95.0, true, |_| {});
        assert!(!said(&l), "{name}, grown up");
    }
}

#[test]
fn the_shell_does_not_walk_off_the_telephone() {
    let mut l = life(FLUFF, true);
    starts(&mut l, "hide");
    plays(&mut l, 95.0, false, |l| {
        if let Some((a, b)) = wide(l) {
            assert!(a > -30.0 && b < PHONE.w + 30.0, "{a} to {b}");
        }
    });
}

#[test]
fn what_is_left_goes_as_ever() {
    for (age, own) in [(FLUFF, SMALL), (LANKY, HALF)] {
        for d in DEEDS.iter().filter(|d| !own.contains(&d.name)) {
            let mut l = life(age, false);
            starts(&mut l, d.name);
            l.go(5.0);
            l.p.frame();
            plays(&mut l, 95.0, false, |_| {});
        }
    }
}
