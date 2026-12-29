//! Hide and seek: nobody is found out by moving the mouse, nobody has to be quick, and nobody can lose. An icon is an icon: easy to
//! press, with nothing around it that would be in the way of what lies behind. And whoever leaves the pointer on themselves is as well
//! hidden as one can be.
mod common;
use common::{at, Life};
use gaga_core::acts;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::{vec2, vec3, Vec2};
use gaga_core::memory::Past;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Means, Pointer};
use gaga_core::util::Rng;

/// So long it hides in one place at most, and so long it takes until it stands there.
const HIDES: f64 = 9.0;
const LOOKS: f64 = 1.75;

fn number() -> usize {
    DEEDS.iter().position(|d| d.name == "hide").expect("it is on the list")
}
/// All that it can say there and then.
fn says(what: &str) -> &'static [&'static str] {
    DEEDS[number()].says.iter().find(|s| s.0 == format!("hide.{what}")).expect(what).1
}
fn said(l: &Life, what: &str) -> bool {
    l.said.iter().any(|w| says(what).contains(&w.1.as_str()))
}
/// In the afternoon, on a desktop or on a telephone, it begins. (`with`: which ending, which slips.)
fn begins(with: &str, area: Area, means: Means) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    (l.p.areas, l.p.means) = (vec![area], means);
    l.p.spot = vec2(area.x + 0.55 * area.w, area.y + 0.80 * area.h);
    l.p.come_home();
    l.p.home = l.p.spot;
    l.p.mood.set(60.0);
    l.go(3.0);
    l.p.play(acts::by_name("do", &format!("hide,{with}")).unwrap(), 0.3);
    l.step(1.0 / 60.0);
    l.forget();
    l
}
fn desk(with: &str) -> Life {
    begins(with, common::DESK, Means::Desk)
}
/// Sixty steps a second until that is so; gives how long it took.
fn until(l: &mut Life, most: f64, mut is: impl FnMut(&mut Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "waited {most} s in vain: {:?} {:?} {:?}", l.p.pose(), l.did, l.said);
        l.step(1.0 / 60.0);
    }
    l.now.unix - start
}
fn runs(l: &mut Life, secs: f64) {
    for _ in 0..(secs * 60.0).round() as usize {
        l.step(1.0 / 60.0);
    }
}
/// A place on the stage (duck units, y up), as one on the desktop.
fn spot(l: &Life, x: f32, y: f32) -> Vec2 {
    l.p.spot + vec2(x, -y) * l.p.unit()
}
fn points(l: &mut Life, x: f32, y: f32) {
    let to = spot(l, x, y);
    l.p.pointer(Pointer::Move(to));
}
fn presses(l: &mut Life, at: Vec2) {
    l.p.frame();
    l.p.pointer(Pointer::Down(at));
    l.step(1.0 / 60.0);
    l.step(1.0 / 60.0);
    l.p.pointer(Pointer::Up(at));
    // (A finger is gone then: so the page tells it.)
    if l.p.means == Means::Touch {
        l.p.pointer(Pointer::Move(Vec2::splat(-1e5)));
    }
}
fn small(l: &Life) -> bool {
    l.p.pose().size < 0.5
}
/// It throws its wings up: it is found, or it bursts out laughing, or it has won.
fn cheers(l: &Life) -> bool {
    l.p.pose().wing.iter().all(|w| w.raise > 0.5)
}
/// They find it at once wherever it hides, and then it is their turn: it has turned its back to count, and turns round again.
fn hides_them(l: &mut Life) {
    until(l, 3.0, |l| l.p.pose().head.x < -0.2);
    runs(l, 0.4);
    let at = spot(l, 0.0, 0.8);
    presses(l, at);
    until(l, 0.4, |l| cheers(l));
    until(l, 9.0, |l| small(l));
    runs(l, 0.9);
    // The icon says no once. (And it has to have been there for a moment.)
    for _ in 0..2 {
        let at = spot(l, 0.0, 0.3);
        presses(l, at);
        runs(l, 0.4);
    }
    until(l, 0.6, |l| l.p.pose().size > 0.9);
    until(l, 3.0, |l| l.p.pose().yaw.abs() > 3.0);
    until(l, 3.0, |l| l.p.pose().yaw.abs() < 0.05);
    l.forget();
}

#[test]
fn left_alone_it_finds_itself_within_forty_seconds() {
    for with in ["", "box", "early", "screen", "chicks", "foot", "leak", "peek", "walk"] {
        let mut l = desk(with);
        // What nobody finds gives itself away.
        let took = until(&mut l, LOOKS + HIDES + 0.5, |l| cheers(l));
        assert!(took > 6.0, "{with}: it does not hide for more than {took} s");
        let level = l.level();
        let took = took + until(&mut l, 40.0, |l| l.p.together().is_none());
        assert!(took < 40.0 && l.level() > level + 8.0, "{with}: {took} s, {level}, {}", l.level());
    }
    // It has a line for that, and it is not one that blames them.
    let mut l = desk("");
    until(&mut l, 40.0, |l| l.p.together().is_none());
    assert!(said(&l, "solo"), "{:?}", l.said);
}

/// However long people take over everything: in a minute it is over.
#[test]
fn nobody_can_draw_it_out_for_more_than_a_minute() {
    for with in ["foot", "leak", "peek", "walk"] {
        for end in DEEDS[number()].ends.iter().chain(DEEDS[number()].rare) {
            let mut l = desk(&format!("{end}+{with}"));
            let (mut found, start) = (0, l.now.unix);
            while l.p.together().is_some() {
                let t = l.now.unix - start;
                assert!(t < 60.0, "{end}, {with}: it does not end");
                // At its feet, all the time, and never still; and they press it at the very last moment.
                points(&mut l, 0.25 * (7.0 * t as f32).sin(), 0.35);
                if found == 0 && t > LOOKS + 8.6 || found == 1 && small(&l) && t > LOOKS + 8.6 + 14.0 {
                    found += 1;
                    let at = spot(&l, 0.0, 0.35);
                    presses(&mut l, at);
                }
                l.step(1.0 / 60.0);
            }
            assert!(found > 0);
        }
    }
}

/// The pointer goes over it, up and down and across; it stays on it. That may make it laugh, and look, but nobody has found it: for
/// that they have to press.
#[test]
fn a_mouse_that_only_moves_finds_nothing() {
    for (moves, with) in [(true, "peek"), (false, "peek"), (true, "leak"), (false, "leak")] {
        let mut l = desk(with);
        let start = l.now.unix;
        while l.now.unix - start < LOOKS + HIDES - 0.3 {
            let t = (l.now.unix - start) as f32;
            points(&mut l, if moves { 0.5 * (5.0 * t).sin() } else { 0.1 }, if moves { 0.9 + 0.6 * (3.1 * t).sin() } else { 0.9 });
            l.step(1.0 / 60.0);
            assert!(t < 1.7 || !cheers(&l) && !small(&l), "{moves} {with}: found after {t} s");
        }
        assert!(l.level() <= 60.5);
    }
}

/// They are on it: that is the best place of all. It looks left and right and under its foot, and never there; whatever they do on it,
/// it does not go for them. After twelve seconds at most it has won.
#[test]
fn it_never_finds_who_stops_on_it() {
    let still = |_: f32| vec2(0.15, 0.9);
    let face = |_: f32| vec2(0.05, 1.35);
    let lively = |t: f32| vec2(0.55 * (6.0 * t).sin(), 0.9 + 0.5 * (4.3 * t).cos());
    let nervous = |t: f32| vec2(0.2 + 0.02 * (40.0 * t).sin(), 0.7);
    for (how, on) in [still, face, lively, nervous].into_iter().enumerate() {
        let mut l = desk("box+leak");
        hides_them(&mut l);
        let (home, level, start) = (l.p.spot, l.level(), l.now.unix);
        let took = until(&mut l, 12.0, |l| {
            let p = on((l.now.unix - start) as f32);
            points(l, p.x, p.y);
            assert!(l.p.spot.distance(home) < 0.05 * l.p.unit(), "{how}: it goes for them");
            l.level() > level + 5.0
        });
        assert!(took > 8.0, "{how}: it gives up after {took} s");
        assert!(!said(&l, "cross"), "{how}: {:?}", l.said);
    }
}

/// Not on it but beside it, that is another matter: it comes on tiptoe and pecks at them. And where nobody is at all there is still a
/// small wooden cross.
#[test]
fn it_finds_who_is_beside_it_and_a_piece_of_wood() {
    for x in [1.75, -1.75] {
        let mut l = desk("box+leak");
        hides_them(&mut l);
        let (home, level) = (l.p.spot, l.level());
        let to = spot(&l, x, 1.0);
        l.p.pointer(Pointer::Move(to));
        until(&mut l, 9.0, |l| l.level() > level + 8.0);
        let way = (l.p.spot.x - home.x) / l.p.unit();
        assert!(way * x.signum() > 0.4 && way.abs() < 2.05, "it has gone {way}");
        assert!((to.x - l.p.spot.x).abs() < 1.3 * l.p.unit() && !said(&l, "cross"));
    }
    let mut l = desk("box+leak");
    hides_them(&mut l);
    let (home, level) = (l.p.spot, l.level());
    // (In the corner of the screen.)
    l.p.pointer(Pointer::Move(vec2(30.0, 30.0)));
    until(&mut l, 9.0, |l| l.level() > level + 8.0);
    assert!(said(&l, "cross") && l.p.spot.distance(home) < 0.05 * l.p.unit(), "{:?}", l.said);
}

/// As large as those around it, whatever size the duck is; what counts as a press on it is no smaller than sixty pixels; and beside
/// that people get at what is behind.
#[test]
fn an_icon_is_as_easy_to_press_as_any_other() {
    for (scale, size, means) in [(1.0, 1, Means::Desk), (1.0, 0, Means::Desk), (1.0, 2, Means::Desk), (2.0, 1, Means::Desk), (1.0, 1, Means::Touch)] {
        let area = Area { x: 0.0, y: 0.0, w: 1600.0 * scale, h: 1000.0 * scale, scale };
        let mut l = begins("box+leak", area, means);
        l.p.command(id::SIZE + size);
        let tap = |l: &mut Life, at: Vec2| {
            presses(l, at);
            if means == Means::Touch {
                runs(l, 0.4);
                presses(l, at);
            }
        };
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.6);
        let at = spot(&l, 0.0, 0.8);
        tap(&mut l, at);
        until(&mut l, 9.0, |l| small(l));
        // (Nobody is near: there is no hint beside it.)
        l.p.pointer(Pointer::Move(vec2(30.0, 30.0)));
        runs(&mut l, 0.9);
        let high = l.p.pose().size * l.p.unit() * 1.9 / scale;
        assert!((44.0..=64.0).contains(&high), "size {size}: it is {high} px high");
        l.p.frame();
        let foot = l.p.spot;
        for x in [-30.0, 0.0, 30.0] {
            for y in [1.0, 30.0, 60.0] {
                assert!(l.p.solid(foot + vec2(x, -y) * scale), "size {size} at {scale}: nothing to press at {x}, {y}");
            }
        }
        for (x, y) in [(-46.0, 20.0), (46.0, 20.0), (0.0, 90.0), (0.0, 140.0), (0.0, -34.0), (100.0, 60.0)] {
            assert!(!l.p.solid(foot + vec2(x, -y) * scale), "size {size} at {scale}: something is in the way at {x}, {y}");
        }
        // In the farthest corner of it.
        let at = foot + vec2(-29.0, -58.0) * scale;
        presses(&mut l, at);
        runs(&mut l, 0.6);
        assert!(small(&l), "size {size} at {scale}: it gives in at once");
        presses(&mut l, at);
        until(&mut l, 0.6, |l| l.p.pose().size > 0.9);
    }
}

/// Called to a meal, to a game or to bed, lifted, or sent away while it is small or sits in something: half a second later it is as
/// large as ever, and stands where it belongs.
#[test]
fn it_does_not_stay_small() {
    for (with, moment) in [("box+leak", None), ("early", Some(3.0)), ("early", Some(4.2)), ("chicks", Some(4.0)), ("box", Some(4.4)), ("box", Some(1.6))] {
        for what in [Some(id::EAT), Some(id::ROPE), Some(id::BED), Some(id::SIGN), None] {
            let mut l = desk(with);
            until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
            runs(&mut l, 0.4);
            if let Some(t) = moment {
                // (Not found at all, it comes to its end that much later.)
                until(&mut l, HIDES, |l| cheers(l));
                runs(&mut l, 1.2 + t);
            } else {
                let at = spot(&l, 0.0, 0.8);
                presses(&mut l, at);
                until(&mut l, 3.0, |l| small(l));
                runs(&mut l, 1.0);
            }
            match what {
                Some(w) => l.p.command(w),
                None => {
                    let all = l.p.pose();
                    let at = l.p.spot + vec2(all.at.x, -(all.at.y + 0.25 * all.size).max(0.5 * all.size)) * l.p.unit();
                    l.p.frame();
                    l.p.pointer(Pointer::Down(at));
                    for i in 1..=30 {
                        l.p.pointer(Pointer::Move(at - Vec2::splat(6.0 * i as f32)));
                        l.step(1.0 / 60.0);
                    }
                }
            }
            runs(&mut l, 0.5);
            let (p, what) = (*l.p.pose(), format!("{with} at {moment:?}, then {what:?} ({})", l.p.doing()));
            assert!(p.size > 0.93 && p.at.y > -0.1 && p.at.x.abs() < 0.8, "{what}: {} {}", p.size, p.at);
        }
    }
    // Quitting and hiding do not wait for anything.
    for what in [id::HIDE, id::QUIT] {
        let mut l = desk("box+leak");
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.4);
        let at = spot(&l, 0.0, 0.8);
        presses(&mut l, at);
        until(&mut l, 3.0, |l| small(l));
        l.forget();
        l.p.command(what);
        until(&mut l, 1.0, |l| l.asked.iter().any(|a| matches!(a, Ask::Hide | Ask::Quit)));
    }
}

/// On glass there is no resting: the first tap makes it open an eye, and the second one has found it. The icon shows its hint first, and
/// says no; the second tap opens it, and if there is none it gives in by itself.
#[test]
fn a_finger_looks_first_and_then_finds() {
    for w in [360.0, 390.0] {
        let mut l = begins("box+leak", Area { x: 0.0, y: 0.0, w, h: 740.0, scale: 1.0 }, Means::Touch);
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.6);
        let at = spot(&l, 0.0, 0.8);
        presses(&mut l, at);
        for _ in 0..80 {
            l.step(1.0 / 60.0);
            assert!(!cheers(&l) && !small(&l), "one tap, and it is found");
        }
        let at = spot(&l, 0.0, 0.8);
        presses(&mut l, at);
        until(&mut l, 0.4, |l| cheers(l));
        until(&mut l, 5.0, |l| small(l));
        runs(&mut l, 0.8);
        let bare = covers(&mut l);
        let at = spot(&l, 0.0, 0.3);
        presses(&mut l, at);
        runs(&mut l, 1.2);
        assert!(small(&l) && covers(&mut l) > bare + 0.35, "one tap, and there is no hint");
        if w < 380.0 {
            presses(&mut l, at);
            until(&mut l, 0.6, |l| l.p.pose().size > 0.9);
        } else {
            until(&mut l, 2.0, |l| l.p.pose().size > 0.9);
        }
        // Now they hide: a finger put on it, and lifted again, stays there for a while as far as it is concerned.
        until(&mut l, 3.0, |l| l.p.pose().yaw.abs() > 3.0);
        until(&mut l, 3.0, |l| l.p.pose().yaw.abs() < 0.05);
        let (home, start) = (l.p.spot, l.now.unix);
        while l.now.unix - start < 6.0 {
            let at = spot(&l, 0.1, 0.8);
            presses(&mut l, at);
            runs(&mut l, 0.8);
            assert!(l.p.spot.distance(home) < 0.05 * l.p.unit() && !said(&l, "cross"), "it finds the finger on its own belly");
        }
    }
}

/// On a telephone there is hardly more room than the crate and the pot need: still none of it leaves the screen, wherever the duck
/// stood before, and whichever way the crate goes. Pressed against the glass it is as large as the screen lets it be, and no larger.
#[test]
fn on_a_telephone_all_of_it_stays_on_the_screen() {
    for (w, scale) in [(390.0, 1.39), (360.0, 1.30)] {
        for (k, with) in ["", "leak", "foot", "walk", "yours+box", "yours+early", "yours+chicks", "yours+screen"].into_iter().enumerate() {
            let area = Area { x: 0.0, y: 0.0, w, h: 740.0, scale };
            let mut l = begins(with, area, Means::Touch);
            // (To see it walk in there it has to be found first; then nobody touches it any more.)
            if with == "walk" {
                until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
                runs(&mut l, 0.4);
                for _ in 0..2 {
                    let at = spot(&l, 0.0, 0.8);
                    presses(&mut l, at);
                    runs(&mut l, 0.5);
                }
            }
            while l.p.together().is_some() {
                runs(&mut l, 0.1 + 0.01 * k as f64);
                let far = beyond(&mut l, w);
                // (The tip of a wing may be, when it is thrown up; but neither its cheeks nor its palms on the glass.)
                let most = if with == "yours+screen" && l.p.pose().size > 1.0 { 0.5 } else { 0.12 * l.p.unit() };
                assert!(far < most, "{w}, {with}: {far} pixels too far after {:.1} s", l.now.unix - at(0, 15, 0).unix - 3.0);
            }
        }
    }
}

/// Its laugh leaks out of it, and that pushes it along: to where there is room for it, also when it stands right beside an edge.
#[test]
fn its_laugh_does_not_push_it_off_the_screen() {
    for right in [true, false] {
        let mut l = desk("leak");
        let w = common::DESK.w;
        l.p.spot.x = if right { w - 1.1 * l.p.unit() } else { 1.1 * l.p.unit() };
        l.p.home = l.p.spot;
        l.p.play(acts::by_name("do", "hide,leak").unwrap(), 0.3);
        let (mut most, mut far) = (0.0f32, 0.0f32);
        for _ in 0..80 {
            runs(&mut l, 0.1);
            (far, most) = (far.max(l.p.pose().at.x.abs()), most.max(beyond(&mut l, w)));
        }
        assert!(far > 0.25, "it is not pushed at all: {far}");
        assert!(most < 0.06 * l.p.unit(), "{most} pixels of it are gone at the {} edge", if right { "right" } else { "left" });
    }
}

/// So many pixels it reaches beyond the left or the right edge of a screen so wide.
fn beyond(l: &mut Life, w: f32) -> f32 {
    let f = l.p.frame();
    let out = |x: usize| (-(f.x as f32) - x as f32).max(f.x as f32 + x as f32 + 1.0 - w);
    f.body.px.chunks_exact(f.body.w).flat_map(|row| row.iter().enumerate()).filter(|(_, p)| p[3] > 100).map(|(x, _)| out(x)).fold(0.0, f32::max)
}

/// How much of the desktop is covered (square units).
fn covers(l: &mut Life) -> f32 {
    let u = l.p.unit();
    let f = l.p.frame();
    f.body.px.iter().zip(&f.air.px).filter(|(a, b)| a[3] > 60 || b[3] > 60).count() as f32 / (u * u)
}

/// For a while afterwards a hint comes up beside it, as beside every icon: for those who leave the pointer on it for a second, and
/// for nobody else; a moment after they have gone, so is the hint. Quiet company is quiet.
#[test]
fn the_hint_is_for_those_who_rest_on_it() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(3.0);
    l.p.memory.deeds[number()] = Past { times: 2, step: 2, last: 1.0, ..Past::default() };
    l.p.memory.mark = Some((number(), l.now.unix + 1200.0));
    until(&mut l, 20.0, |l| l.p.words().is_none() && l.p.doing() == "idle");
    l.p.settings.roam = false;
    // (What it covers by itself, while it breathes and looks about.)
    let bare = covers(&mut l);
    let card = |l: &mut Life| covers(l) - bare > 0.24;
    for i in 0..60 {
        runs(&mut l, 0.5);
        assert!(l.p.doing() != "idle" || !card(&mut l), "nobody is near, and it comes up after {i} half seconds");
    }
    l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
    // Somebody passes over it, up and down.
    for i in 0..120 {
        points(&mut l, 0.4 * (0.12 * i as f32).sin(), 0.9 + 0.3 * (0.1 * i as f32).cos());
        l.step(1.0 / 60.0);
        assert!(i % 5 != 0 || !card(&mut l), "they are only passing");
    }
    for _ in 0..3 {
        l.p.play(acts::by_name("idle", "").unwrap(), 0.0);
        let to = spot(&l, 0.1, 1.0);
        l.p.pointer(Pointer::Move(to));
        runs(&mut l, 0.8);
        assert!(!card(&mut l), "it does not wait for a second");
        until(&mut l, 1.0, card);
        runs(&mut l, 1.0);
        assert!(card(&mut l), "it does not stay");
        let to = spot(&l, 3.0, 2.0);
        l.p.pointer(Pointer::Move(to));
        until(&mut l, 0.5, |l| !card(l));
    }
    // People work, and maybe somebody looks at their screen.
    l.p.command(id::QUIET);
    until(&mut l, 2.0, |l| l.p.wears().is_none());
}

/// When they come back to it, it does not look round for so long; and when it is tired it plays it once, and that is that.
#[test]
fn it_wastes_no_time_on_those_who_know_it() {
    let first = |times: u32| {
        let mut l = Life::new(at(0, 15, 0));
        l.p.mood.set(60.0);
        l.go(3.0);
        l.p.memory.deeds[number()] = Past { times, step: 1, last: 1.0, ..Past::default() };
        l.p.play(acts::by_name("do", "hide,peek").unwrap(), 0.3);
        l.step(1.0 / 60.0);
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2)
    };
    let (new, old) = (first(0), first(5));
    assert!(old < new - 0.25, "{new} s, and {old} s for old friends");
}

/// What people see of it: where its top left corner is on the desktop, how wide it is, and its pixels (red, green, blue, opacity).
fn picture(l: &mut Life) -> (Vec2, usize, Vec<[i32; 4]>) {
    let f = l.p.frame();
    let over = |(a, b): (&[u8; 4], &[u8; 4])| std::array::from_fn(|i| b[i] as i32 + a[i] as i32 * (255 - b[3] as i32) / 255);
    (vec2(f.x as f32, f.y as f32), f.body.w, f.body.px.iter().zip(&f.air.px).map(over).collect())
}
/// How many of those are like that, and where people see them on the desktop.
fn count(l: &mut Life, is: impl Fn(Vec2, [i32; 4]) -> bool) -> usize {
    let (from, w, px) = picture(l);
    px.iter().enumerate().filter(|(i, p)| is(from + vec2((i % w) as f32, (i / w) as f32), **p)).count()
}
/// The clay of the flower pot, the cardboard, its beak and its feet, and the ink of its eyes.
fn clay(p: [i32; 4]) -> bool {
    p[3] > 240 && p[0] > 200 && (90..=150).contains(&p[2]) && (88..=150).contains(&(p[0] - p[2])) && p[1] < 180
}
fn board(p: [i32; 4]) -> bool {
    p[3] > 240 && (180..=236).contains(&p[0]) && (140..=190).contains(&p[1]) && (95..=140).contains(&p[2])
}
fn beak(p: [i32; 4]) -> bool {
    p[3] > 240 && p[0] > 225 && (100..=175).contains(&p[1]) && p[2] < 80
}
fn eyes(p: [i32; 4]) -> bool {
    p[3] > 240 && p[0] < 84 && p[1] < 52 && p[2] < 46
}

/// Whatever it feels like, and from whichever side one looks at it: what is behind its wings is not to be seen.
#[test]
fn its_eyes_are_covered_in_every_mood() {
    for mood in [5.0, 12.0, 20.0, 30.0, 70.0, 95.0] {
        let mut l = desk("peek");
        l.p.mood.set(mood);
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.6);
        // (When nobody comes at all one of them has to know why, a little later.)
        for i in 0..14 {
            runs(&mut l, 0.1);
            let n = count(&mut l, |_, p| eyes(p));
            assert!(n < 6, "mood {mood}, picture {i}: {n} dark pixels, and it covers its eyes");
        }
        // Somebody stops on it: one of them opens, and only one.
        points(&mut l, 0.2, 1.0);
        until(&mut l, 1.5, |l| count(l, |_, p| eyes(p)) > 80);
        runs(&mut l, 0.3);
        let (from, x) = (l.p.unit(), l.p.spot.x);
        let sides = [1.0, -1.0].map(|m| count(&mut l, |at, p| eyes(p) && (at.x - x) * m > 0.04 * from));
        assert!(sides[0].min(sides[1]) < 12 && sides[0].max(sides[1]) > 80, "mood {mood}: {sides:?} dark pixels on the two sides");
        // And at the end it turns away with its laugh. (The pointer has gone.)
        l.p.pointer(Pointer::Move(vec2(30.0, 30.0)));
        until(&mut l, HIDES, |l| l.p.pose().yaw.abs() > 1.15);
        for i in 0..8 {
            let n = count(&mut l, |_, p| eyes(p));
            assert!(n < 30, "mood {mood}, from the side, {i}: {n} dark pixels");
            runs(&mut l, 0.08);
        }
    }
}

/// They find it while it has its wings before its eyes, from the front or when it has turned aside for its laugh: up it leaps from the way it
/// stands, and is not another duck in the next picture.
#[test]
fn found_it_leaps_from_the_way_it_stood() {
    for (aside, waits) in [(false, 0.3), (false, 1.0), (true, 0.0), (true, 0.2), (true, 0.5)] {
        let mut l = desk("screen");
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        if aside {
            until(&mut l, HIDES, |l| l.p.pose().yaw.abs() > 1.15);
        }
        runs(&mut l, waits);
        l.p.frame();
        // (Its forehead: there one sees that it turns about as well.)
        let brow = |l: &Life| l.p.where_is(vec3(0.0, 1.45, 0.62));
        let (at, mut was) = (spot(&l, 0.0, 1.0), brow(&l));
        l.p.pointer(Pointer::Down(at));
        let mut all = vec![];
        for i in 0..8 {
            if i == 3 {
                l.p.pointer(Pointer::Up(at));
            }
            l.step(1.0 / 60.0);
            let now = brow(&l);
            all.push(now.distance(was) / l.p.unit());
            was = now;
        }
        assert!(all[0] < 0.15, "aside: {aside}, after {waits} s: in the first picture its forehead goes {all:.2?} duck units");
        until(&mut l, 0.6, |l| cheers(l));
    }
}

/// It goes as long as nobody stirs, a body's length, and stands still when somebody does: they need not go away for that. And when it
/// has been found it has nothing more to say about not being there.
#[test]
fn the_crate_goes_when_nobody_stirs() {
    let found = || {
        let mut l = desk("walk+box");
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.6);
        let at = spot(&l, 0.1, 0.9);
        l.p.pointer(Pointer::Move(at));
        presses(&mut l, at);
        until(&mut l, 0.4, |l| cheers(l));
        until(&mut l, 3.0, |l| count(l, |_, p| board(p)) > 8000);
        assert!(l.p.words().is_none(), "{:?}", l.p.words());
        l
    };
    let far = |l: &Life| l.p.pose().at.x.abs();
    // They have clicked, and that is all they do.
    let mut l = found();
    until(&mut l, 4.0, |l| far(l) > 0.8);
    // Now they move: it stops where it is.
    let mut l = found();
    until(&mut l, 4.0, |l| far(l) > 0.3);
    let wiggle = |l: &mut Life, secs: f64| {
        for i in 0..(secs * 60.0) as usize {
            points(l, 0.3 + 0.12 * (0.4 * i as f32).sin(), 0.9);
            l.step(1.0 / 60.0);
        }
    };
    wiggle(&mut l, 0.3);
    let at = far(&l);
    wiggle(&mut l, 1.0);
    assert!((far(&l) - at).abs() < 0.03, "somebody moves, and it goes on: {at}, {}", far(&l));
    let at = far(&l);
    until(&mut l, 2.5, |l| (far(l) - at).abs() > 0.15);
}

/// When it lifts the crate off its head, that goes up over it and not through its face: under its beak there is no cardboard any more.
#[test]
fn it_does_not_come_through_the_crate() {
    let mut l = desk("");
    until(&mut l, 16.5, |l| cheers(l));
    until(&mut l, 7.0, |l| count(l, |_, p| board(p)) > 8000);
    runs(&mut l, 1.5);
    let mut n = 0;
    while !cheers(&l) || count(&mut l, |_, p| board(p)) > 300 {
        l.step(1.0 / 60.0);
        n += 1;
        assert!(n < 400, "it does not come out of it");
        let foot = l.p.spot.y - 0.24 * l.p.unit();
        let (from, w, px) = picture(&mut l);
        let rows = px.len() / w;
        for x in 0..w {
            let is = |what: fn([i32; 4]) -> bool| (0..rows).filter(|y| from.y + (*y as f32) < foot && what(px[y * w + x])).collect::<Vec<_>>();
            let (beak, board) = (is(beak), is(board));
            let under = beak.iter().min().map_or(0, |top| board.iter().filter(|y| *y > top).count());
            assert!(under < 6, "{n}: {under} pixels of the crate are lower than its beak, {} px beside its middle", from.x + x as f32 - l.p.spot.x);
        }
    }
}

/// An icon's name has to be read on a white page full of black letters as well: it brings its own paper.
#[test]
fn its_name_can_be_read_everywhere() {
    let mut l = desk("icon+peek");
    runs(&mut l, 1.2);
    let foot = l.p.spot;
    let all = (48 * 15) as f32;
    let on = |at: Vec2| (at.x - foot.x).abs() <= 24.0 && (7.0..22.0).contains(&(at.y - foot.y));
    let paper = count(&mut l, |at, p| on(at) && p[3] > 235) as f32;
    let light = count(&mut l, |at, p| on(at) && p[3] > 235 && p[0] > 225) as f32;
    let dark = count(&mut l, |at, p| on(at) && p[3] > 235 && p[0] < 150) as f32;
    assert!(paper > 0.95 * all && light > 0.4 * all && dark > 0.08 * all, "{paper} {light} {dark} of {all}");
}

/// Whoever clicks as fast as they can sees the icon all the same, and when it is found it jumps once.
#[test]
fn a_quick_hand_misses_nothing() {
    for means in [Means::Desk, Means::Touch] {
        let mut l = begins("box+leak", common::DESK, means);
        until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
        runs(&mut l, 0.6);
        // Eight clicks a second, on its feet: they are always there.
        let (mut held, mut seen) = (0, 0.0);
        let mut clicks = |l: &mut Life| {
            held += 1;
            let at = spot(l, 0.05, 0.25);
            match held % 8 {
                1 => {
                    l.p.frame();
                    l.p.pointer(Pointer::Down(at));
                }
                4 => {
                    l.p.pointer(Pointer::Up(at));
                }
                _ => {}
            }
            l.step(1.0 / 60.0);
        };
        for i in 0.. {
            assert!(i < 300, "it does not become an icon");
            clicks(&mut l);
            if small(&l) {
                break;
            }
        }
        while small(&l) {
            clicks(&mut l);
            seen += 1.0 / 60.0;
            assert!(seen < 4.0, "it does not give in");
        }
        assert!(seen > 1.3, "one sees the icon for {seen} s");
        // From here it takes a second until it turns round, however often they click.
        let mut n = 0;
        while l.p.pose().yaw.abs() < 1.0 {
            clicks(&mut l);
            n += 1;
            assert!(n < 135, "it jumps again with every click");
        }
    }
}

/// The Esc key presses the cross from wherever the pointer is, or without one: within a second all of it is over, whatever they do
/// together. (What does not know of it at first knows of it a second later.)
#[test]
fn a_key_ends_it_wherever_the_pointer_is() {
    for (k, d) in DEEDS.iter().enumerate() {
        for after in [1.5, 4.0, 9.0] {
            for pointer in [Some(vec2(30.0, 30.0)), None] {
                let mut l = Life::new(at(0, 15, 0));
                l.p.mood.set(60.0);
                l.go(3.0);
                l.p.command(id::DO + k as u32);
                l.p.pointer(pointer.map_or(Pointer::Lost, Pointer::Move));
                until(&mut l, 9.0, |l| l.p.together().is_some());
                runs(&mut l, after);
                if l.p.together().is_none() {
                    continue;
                }
                let start = l.now.unix;
                while l.p.together().is_some() {
                    assert!(l.now.unix - start < 1.0, "{} after {after} s, {pointer:?}: the key does nothing", d.name);
                    if let Some(at) = l.p.cross() {
                        l.p.pointer(Pointer::Down(at));
                        l.p.pointer(Pointer::Up(at));
                        l.p.pointer(Pointer::Move(Vec2::splat(-1e5)));
                    }
                    l.step(1.0 / 60.0);
                }
            }
        }
    }
}

/// The piece of wood that it finds is there for everybody, also for those whose pointer is at the other end of the screen, and for
/// those who have none. (What it points at must not be nothing.)
#[test]
fn everybody_sees_what_it_points_at() {
    for pointer in [Some(vec2(20.0, 20.0)), Some(vec2(-1e5, -1e5)), None] {
        let mut l = desk("yours+box");
        l.p.pointer(pointer.map_or(Pointer::Lost, Pointer::Move));
        until(&mut l, 9.0, |l| said(l, "cross"));
        let at = l.p.cross().expect("there is a cross");
        let n = count(&mut l, |p, q| p.distance(at) < 8.0 && q[3] > 250);
        assert!(n > 180, "{pointer:?}: {n} pixels of it are there");
    }
}

/// Wherever it stands when it comes to the end, the pot stands on the screen, all of it and all the time: also when it has gone up to the
/// edge for somebody, and when the screen is turned just then.
#[test]
fn the_pot_stands_on_the_screen() {
    let pot = |l: &mut Life, w: f32| (count(l, |at, p| clay(p) && (at.x < 0.0 || at.x >= w)), count(l, |at, p| clay(p) && at.x >= 0.0 && at.x < w));
    for end in ["box", "early", "chicks"] {
        for x in [1.0, 1.7, 2.3, 3.0, 4.0, -1.0, -1.7, -2.3, -3.0] {
            let mut l = desk(&format!("yours+{end}"));
            let w = common::DESK.w;
            // Somebody has lured it there: that is where it stands when it has won.
            until(&mut l, 9.0, |l| said(l, "cross"));
            l.p.spot.x = if x > 0.0 { w - x * l.p.unit() } else { -x * l.p.unit() };
            runs(&mut l, 2.4);
            let mut most = 0;
            for i in 0..36 {
                runs(&mut l, 0.1);
                let (out, on) = pot(&mut l, w);
                assert!(out < 40, "{end}, {x} from the edge: {out} pixels of the pot are off the screen after {i} tenths");
                most = most.max(on);
            }
            assert!(most > 1500, "{end}, {x}: there is no pot ({most})");
        }
        // A telephone is turned round, both ways, while the pot stands there.
        for (from, to) in [((740.0, 360.0), (360.0, 740.0)), ((360.0, 740.0), (740.0, 360.0))] {
            let area = |(w, h): (f32, f32)| Area { x: 0.0, y: 0.0, w, h, scale: 1.3 };
            let mut l = begins(&format!("yours+{end}"), area(from), Means::Touch);
            until(&mut l, 9.0, |l| said(l, "cross"));
            runs(&mut l, 3.2);
            l.p.areas = vec![area(to)];
            l.p.come_home();
            runs(&mut l, 0.7);
            for i in 0..10 {
                runs(&mut l, 0.1);
                let (out, on) = pot(&mut l, to.0);
                assert!(out < 40 && on > 1500, "{end}, turned to {to:?}: {out} pixels off the screen, {on} on it, after {i} tenths");
            }
        }
    }
}

/// On a telephone, too, its cheeks have room when it runs into the glass: in every single picture of that.
#[test]
fn its_cheeks_have_room_in_the_moment_it_runs_into_the_glass() {
    for (w, scale) in [(390.0, 1.39), (360.0, 1.30), (320.0, 1.15)] {
        let mut l = begins("yours+screen", Area { x: 0.0, y: 0.0, w, h: 740.0, scale }, Means::Touch);
        until(&mut l, 14.0, |l| l.p.pose().size > 1.05);
        for i in 0..30 {
            let far = beyond(&mut l, w);
            assert!(far < 1.0, "{w} wide: {far} pixels of it are off the screen, picture {i}");
            l.step(1.0 / 60.0);
        }
    }
}

/// Before the glass there is room for both its cheeks, also where it stood beside the edge of a large screen.
#[test]
fn before_the_glass_it_has_room_for_its_cheeks() {
    for x in [1.0, 1.4, -1.0, -1.4] {
        let mut l = desk("yours+screen");
        let w = common::DESK.w;
        until(&mut l, 9.0, |l| said(l, "cross"));
        l.p.spot.x = if x > 0.0 { w - x * l.p.unit() } else { -x * l.p.unit() };
        until(&mut l, 6.0, |l| l.p.pose().size > 1.3);
        runs(&mut l, 0.1);
        while l.p.pose().size > 1.3 {
            runs(&mut l, 0.1);
            let out = count(&mut l, |at, p| p[3] > 100 && (at.x < 0.0 || at.x >= w));
            assert!(out == 0, "{x} from the edge: {out} pixels of it are off the screen");
        }
    }
}

/// When it leaps out of the pot on a telephone its face comes past the cross: that is not there then, and a finger on its face is one on
/// its face.
#[test]
fn it_leaps_past_the_cross() {
    let mut l = begins("yours+early", Area { x: 0.0, y: 0.0, w: 390.0, h: 740.0, scale: 1.39 }, Means::Touch);
    until(&mut l, 14.0, |l| (0.35..0.45).contains(&l.p.pose().size));
    until(&mut l, 4.0, |l| l.p.pose().size > 0.45);
    let at = l.p.cross().expect("a cross");
    presses(&mut l, at);
    runs(&mut l, 0.1);
    assert!(l.p.together().is_some(), "it has been sent away with a finger on its face");
    // And there it is again.
    until(&mut l, 6.0, |l| said(l, "early"));
    let at = l.p.cross().expect("a cross");
    presses(&mut l, at);
    until(&mut l, 1.0, |l| l.p.together().is_none());
}

/// A bubble hangs where it is itself. So what it says of the piece of wood is over before it is in the pot, which is somewhere else from
/// one picture to the next; and there has been time to read it, whichever line it was.
#[test]
fn it_has_said_that_before_it_is_in_the_pot() {
    for end in ["early", "chicks"] {
        for seed in 1..=8 {
            let mut l = desk(&format!("yours+{end}"));
            l.p.rng = Rng::new(seed);
            until(&mut l, 9.0, |l| said(l, "cross"));
            let read = until(&mut l, 6.0, |l| l.p.words().is_none());
            assert!(read > 2.2, "{end}: {:?} is there for {read} s", l.said);
            assert!(l.p.pose().at.y > -0.3, "{end}: it is in the pot, and {:?} has jumped there with it", l.said);
            until(&mut l, 3.0, |l| l.p.pose().at.y < -0.3);
        }
    }
}

/// Under the crate there have been two others: it speaks about those. And all of that comes and goes in a cloud: nothing large changes from
/// one picture to the next that is not behind one.
#[test]
fn the_two_chicks_come_and_go_in_a_cloud() {
    // So much is there in one picture (and no cloud: that is light, and the same everywhere), and nothing at all in the other one.
    let differs = |a: &[[i32; 4]], b: &[[i32; 4]]| a.iter().zip(b).filter(|(a, b)| a[3] > 200 && !(a[0] > 236 && a[2] > 178) && b[3] < 60).count();
    let mut l = desk("yours+chicks");
    until(&mut l, 9.0, |l| said(l, "cross"));
    until(&mut l, 6.0, |l| l.p.words().is_none());
    let mut last = picture(&mut l);
    let mut most = 0;
    while l.p.pose().at.y > -0.3 {
        l.step(1.0 / 60.0);
        let now = picture(&mut l);
        // (The picture may have grown.)
        if (now.0, now.1, now.2.len()) == (last.0, last.1, last.2.len()) {
            most = most.max(differs(&now.2, &last.2));
        }
        last = now;
    }
    assert!(most < 600, "{most} pixels come in one picture");
    until(&mut l, 9.0, |l| said(l, "chicks"));
    assert!(!said(&l, "box"), "{:?}", l.said);
    let mut last = picture(&mut l);
    let mut most = 0;
    while l.p.pose().size < 0.95 {
        // (It has said that by the time it is somewhere else.)
        assert!(l.p.pose().size < 0.5 || l.p.words().is_none(), "{:?}", l.p.words());
        l.step(1.0 / 60.0);
        let now = picture(&mut l);
        if (now.0, now.1, now.2.len()) == (last.0, last.1, last.2.len()) {
            most = most.max(differs(&last.2, &now.2));
        }
        last = now;
    }
    assert!(most < 600, "{most} pixels are gone in one picture");
    until(&mut l, 3.0, |l| l.p.together().is_none());
}

/// So much of the first of two pictures is bare in the second one, wherever those are on the desktop.
fn bares(a: &(Vec2, usize, Vec<[i32; 4]>), b: &(Vec2, usize, Vec<[i32; 4]>)) -> usize {
    let by = a.0 - b.0;
    let there = |i: usize| {
        let (x, y) = ((i % a.1) as f32 + by.x, (i / a.1) as f32 + by.y);
        if x >= 0.0 && y >= 0.0 && (x as usize) < b.1 { b.2.get(y as usize * b.1 + x as usize).map_or(0, |p| p[3]) } else { 0 }
    };
    a.2.iter().enumerate().filter(|(i, p)| p[3] > 200 && there(*i) < 60).count()
}

/// It is wanted elsewhere while it is in the pot, or while a cloud hides how it gets in there. What is there already goes by in its own time;
/// the cloud that it comes out of stands on the ground, before the pot; and out of that comes a duck that stands there, and none that
/// comes up out of the ground.
#[test]
fn out_of_the_pot_it_comes_in_a_cloud_on_the_ground() {
    for end in ["early", "chicks"] {
        for (waits, what) in [(0.0, id::HIDE), (0.03, id::HIDE), (0.08, id::HIDE), (0.08, id::BED), (0.7, id::HIDE), (1.1, id::HIDE), (1.1, id::BED)] {
            let mut l = desk(&format!("yours+{end}"));
            until(&mut l, 9.0, |l| said(l, "cross"));
            until(&mut l, 6.0, |l| l.p.words().is_none());
            until(&mut l, 3.0, |l| l.p.pose().at.y < -0.3);
            runs(&mut l, waits);
            let (u, ground) = (l.p.unit(), l.p.spot.y);
            let mut last = picture(&mut l);
            l.p.command(what);
            let (mut gone, mut low, mut deep) = (0, 0, 0.0f32);
            for i in 0..22 {
                l.step(1.0 / 60.0);
                let now = picture(&mut l);
                gone = gone.max(bares(&last, &now));
                low = low.max(now.2.iter().enumerate().filter(|(i, p)| p[3] > 200 && now.0.y + (i / now.1) as f32 > ground + 0.40 * u).count());
                // (As soon as one can see it, it stands there.)
                if i > 6 {
                    deep = deep.min(l.p.pose().at.y);
                }
                last = now;
            }
            let how = format!("{end}, {waits} s after it has got in there, {what}");
            assert!(gone < 12_000, "{how}: {gone} pixels are bare from one picture to the next");
            // (The two who were under the crate have a cloud of their own.)
            assert!(low < 4000, "{how}: {low} pixels are far below the ground");
            assert!(deep > -0.12, "{how}: it comes up out of the ground, from {deep}");
        }
    }
}

/// Being found is worth something there and then: whoever sends it away in the middle has played with it all the same.
#[test]
fn it_is_paid_as_it_goes() {
    let mut l = desk("box+leak");
    until(&mut l, 3.0, |l| l.p.pose().head.x < -0.2);
    runs(&mut l, 0.6);
    let (at, level) = (spot(&l, 0.0, 0.8), l.level());
    presses(&mut l, at);
    until(&mut l, 0.4, |l| cheers(l));
    runs(&mut l, 0.5);
    let at = l.p.cross().expect("a cross");
    presses(&mut l, at);
    until(&mut l, 1.0, |l| l.p.together().is_none());
    runs(&mut l, 1.0);
    assert!(l.level() > level + 2.0, "{level}, {}", l.level());
}

/// The next day it speaks of their pointer only when it stands behind that, and else of nothing that need not be so.
#[test]
fn the_next_day_it_tells_the_truth() {
    for l in ["鼠标", "箭头", "图标"] {
        assert!(says("next").iter().all(|w| !w.contains(l)), "{l}");
    }
    for (means, x, own) in [(Means::Touch, None, false), (Means::Desk, None, false), (Means::Desk, Some(8.0), false), (Means::Desk, Some(0.4), true), (Means::Desk, Some(-1.5), true)] {
        let mut l = begins("", common::DESK, means);
        l.p.play(acts::by_name("do", "hide/next").unwrap(), 0.3);
        l.p.pointer(Pointer::Lost);
        if let Some(x) = x {
            let to = spot(&l, x, 1.0);
            l.p.pointer(Pointer::Move(to));
        }
        l.forget();
        until(&mut l, 3.5, |l| !l.said.is_empty());
        assert!(said(&l, "behind") == own && said(&l, "next") != own, "{means:?} {x:?}: {:?}", l.said);
    }
}

/// What comes from above its head needs a larger picture, and every row of that costs. Once the crate has come down, once it sticks to
/// the glass, the picture is as small as before. (One that turns out too small is drawn twice, and stays large until all of it is over.)
#[test]
fn its_picture_is_no_larger_than_it_has_to_be() {
    for (with, after, secs, high) in [("yours+box", "cross", 5.0, 3.20), ("yours+screen", "cross", 4.9, 3.40), ("yours+early", "cross", 8.85, 3.20), ("", "solo", 3.6, 3.20)] {
        let mut l = desk(with);
        until(&mut l, 30.0, |l| {
            l.p.frame();
            said(l, after)
        });
        for _ in 0..(secs * 60.0) as usize {
            l.step(1.0 / 60.0);
            l.p.frame();
        }
        assert!(l.p.together().is_some(), "{with}: that was too late");
        let (unit, h) = (l.p.unit(), l.p.frame().body.h as f32);
        assert!(h < (high + 0.03) * unit, "{with}: it is {} high, and not {high}", h / unit);
    }
}

/// Somebody has drawn a face on its belly, and at the end it sits in the pot up to its neck: no line of that face is on the front of the pot, or
/// on the ground before it.
#[test]
fn what_is_drawn_on_it_stays_in_the_pot() {
    let belly = DEEDS.iter().position(|d| d.name == "belly").unwrap();
    for (end, scale) in [("early", 1.0), ("early", 2.0), ("chicks", 1.0), ("chicks", 2.0)] {
        // The same picture twice, and only one of the two has a face there.
        let mut both = [true, false].map(|face| {
            let mut l = begins(&format!("yours+{end}"), Area { w: 1920.0 * scale, h: 1040.0 * scale, scale, ..common::DESK }, Means::Desk);
            l.p.memory.skin = face.then_some((belly, l.now.unix + 1200.0));
            l
        });
        let lines = |both: &mut [Life; 2]| {
            let [a, b] = both.each_mut().map(picture);
            let by = a.0 - b.0;
            a.2.iter().enumerate().filter(|(i, p)| {
                let (x, y) = ((i % a.1) as f32 + by.x, (i / a.1) as f32 + by.y);
                let q = if x >= 0.0 && y >= 0.0 && (x as usize) < b.1 { b.2.get(y as usize * b.1 + x as usize).copied().unwrap_or_default() } else { [0; 4] };
                p[3] > 120 && (0..4).any(|c| (p[c] - q[c]).abs() > 40)
            }).count()
        };
        let (mut lost, mut seen, mut looks) = (vec![], 0, 0);
        for n in 0..2400 {
            for l in &mut both {
                l.p.rng = Rng::new(n);
                l.step(1.0 / 60.0);
            }
            let there = both[0].p.pose().at.y < -0.3;
            if there && n % 6 == 0 {
                looks += 1;
                lost.extend(Some((n as f32 / 60.0, lines(&mut both))).filter(|l| l.1 > 0));
            } else if n % 40 == 0 {
                seen = seen.max(lines(&mut both));
            }
            if looks > 0 && !there {
                break;
            }
        }
        assert!(lost.is_empty(), "{end}, {scale}: pixels of it that nobody should see (after so many seconds): {lost:?}");
        assert!(seen > 100 && looks > 8, "{end}, {scale}: {seen} pixels of it before; {looks} looks at it in the pot");
    }
}
