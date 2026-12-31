//! The bath: a tub that loses all its water, a sponge that follows a hand, and the foam that makes somebody of it.
//! (What everything they do together has to stand is in together.rs.)
mod common;
use common::{at, written, Life};
use gaga_core::acts::by_name;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::{vec2, Vec2};
use gaga_core::memory::{Memory, Past, Sulks};
use gaga_core::menu::id;
use gaga_core::mood::Care;
use gaga_core::pet::{Area, Ask, Means, Pointer};
use gaga_core::util::Rng;

const STEP: f64 = 1.0 / 60.0;

fn bath() -> usize {
    DEEDS.iter().position(|d| d.name == "bath").unwrap()
}
fn afternoon() -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(3.0);
    l.forget();
    l
}
/// It begins, with these slips and endings: the first time (0), or when they have done it so often, on so many days.
fn plays(with: &str, times: u32, step: u32) -> Life {
    let mut l = afternoon();
    l.p.memory.deeds[bath()] = Past { times, step, ..Past::default() };
    l.p.play(by_name("do", &format!("bath,{with}")).unwrap(), 0.3);
    l
}
fn secs(l: &mut Life, secs: f64) {
    for _ in 0..(secs / STEP).round() as usize {
        l.step(STEP);
    }
}
/// Until that is so; or fails after so many seconds. Gives how long it took.
fn until(l: &mut Life, most: f64, what: &str, mut is: impl FnMut(&mut Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "waited {most} s in vain: {what}; it said {:?}", l.said);
        l.step(STEP);
    }
    l.now.unix - start
}
fn on(l: &Life, stage: Vec2) -> Vec2 {
    l.p.spot + vec2(stage.x, -stage.y) * l.p.unit()
}
fn to(l: &mut Life, stage: Vec2) {
    let p = on(l, stage);
    l.p.pointer(Pointer::Move(p));
}
/// To and fro around this place, as people do: twice a second, eighty pixels wide.
fn rubs(l: &mut Life, stage: Vec2, time: f64) {
    for i in 0..(time / STEP).round() as usize {
        let t = i as f32 / 60.0;
        to(l, stage + vec2(0.40 * (t * 2.0 * std::f32::consts::TAU).sin(), 0.06 * (t * 5.0).sin()));
        l.step(STEP);
    }
}
/// It has said one of the lines it has for that occasion.
fn told(l: &Life, occasion: &str) -> bool {
    let all = DEEDS[bath()].says.iter().find(|s| s.0 == format!("bath.{occasion}")).unwrap().1;
    l.said.iter().any(|w| all.contains(&w.1.as_str()))
}
/// How much of this part of the stage (square units) is painted like that: red, green, blue.
fn paint(l: &mut Life, low: Vec2, high: Vec2, is: impl Fn(i32, i32, i32) -> bool) -> f32 {
    let (u, spot) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let mut n = 0;
    for y in 0..f.body.h {
        for x in 0..f.body.w {
            let at = (vec2(f.x as f32 + x as f32, f.y as f32 + y as f32) - spot) / u;
            let q = f.body.px[y * f.body.w + x];
            let [r, g, b] = [q[0], q[1], q[2]].map(|v| v as i32);
            n += (q[3] > 200 && at.x > low.x && at.x < high.x && -at.y > low.y && -at.y < high.y && is(r, g, b)) as usize;
        }
    }
    n as f32 / (u * u)
}
/// Foam is the only thing here that is so bright, and rather blue than yellow.
fn foam(l: &mut Life, low: Vec2, high: Vec2) -> f32 {
    paint(l, low, high, |r, _, b| b > r + 3 && r > 175)
}
/// Its beak and its feet are.
fn orange(l: &mut Life, low: Vec2, high: Vec2) -> f32 {
    paint(l, low, high, |r, g, b| r > 215 && g < 175 && b < 110 && r - b > 130)
}
fn body(l: &mut Life) -> f32 {
    let u = l.p.unit();
    l.p.frame().body.px.iter().filter(|p| p[3] > 8).count() as f32 / (u * u)
}
/// How high the top of it all is, on the sheet that takes clicks, on this side or that of the middle.
fn top(l: &mut Life, wide: f32) -> f32 {
    let (u, spot) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let mut high = 0.0f32;
    for y in 0..f.body.h {
        for x in 0..f.body.w {
            let at = (vec2(f.x as f32 + x as f32, f.y as f32 + y as f32) - spot) / u;
            if f.body.px[y * f.body.w + x][3] > 200 && at.x.abs() < wide {
                high = high.max(-at.y);
            }
        }
    }
    high
}
/// So long it takes those who know it until they can rub it.
const READY: f64 = 2.2;
const CHIN: Vec2 = vec2(0.0, 0.95);
const CHEEK: Vec2 = vec2(0.66, 1.15);
const CROWN: Vec2 = vec2(0.0, 1.72);

/// Where people rub it, foam comes; and what it is then it says itself. (Its belly is only tickled.)
#[test]
fn it_is_whoever_the_foam_makes_of_it() {
    // (Where that has to be foam then, and how much at least.)
    for (place, who, low, high, much) in [
        (CHIN, "beard", vec2(-0.5, 0.45), vec2(0.5, 0.95), 0.10),
        (CHEEK, "mane", vec2(-1.1, 0.8), vec2(-0.55, 2.0), 0.10),
        (CROWN, "hat", vec2(-0.5, 1.75), vec2(0.5, 2.6), 0.10),
    ] {
        let mut l = plays("skirt+stays+splash", 3, 1);
        secs(&mut l, READY);
        let none = foam(&mut l, low, high);
        rubs(&mut l, place, 1.0);
        let some = foam(&mut l, low, high);
        rubs(&mut l, place, 3.0);
        let all = foam(&mut l, low, high);
        assert!(told(&l, who), "{who}: {:?}", l.said);
        assert!(none < 0.03 && all > much && all > some, "{who}: {none}, {some}, {all} square units of foam");
        for other in ["beard", "mane", "hat"].iter().filter(|o| **o != who) {
            assert!(!told(&l, other), "{who}: {:?}", l.said);
        }
    }
}

/// They rub somewhere else: within a second the old one goes, and another one comes.
#[test]
fn it_becomes_another_one_when_they_rub_elsewhere() {
    let mut l = plays("skirt+stays+splash", 3, 1);
    secs(&mut l, READY);
    rubs(&mut l, CHIN, 3.6);
    let (low, high) = (vec2(-0.35, 0.60), vec2(0.35, 0.90));
    let beard = foam(&mut l, low, high);
    assert!(beard > 0.06, "{beard}");
    rubs(&mut l, CROWN, 1.0);
    let (left, hat) = (foam(&mut l, low, high), foam(&mut l, vec2(-0.6, 1.75), vec2(0.6, 2.6)));
    assert!(left < 0.3 * beard && hat > 0.03, "{left} of the {beard} are still there, and {hat} of a hat");
}

/// It has a trunk, and they rub its cheek: with every stroke the hand also comes across the place of the beard, between the two.
#[test]
fn a_stroke_across_two_places_makes_one_of_them() {
    let mane = |l: &mut Life| foam(l, vec2(-1.3, 1.2), vec2(-0.8, 1.8));
    for speed in [5.0, 6.5, 8.0, 9.5, 11.0] {
        let mut l = plays("skirt+stays+splash", 3, 2);
        secs(&mut l, READY);
        for i in 0..150 {
            to(&mut l, vec2(0.13 * (i as f32 * 0.7).sin(), 1.16));
            l.step(STEP);
        }
        assert!(mane(&mut l) < 0.01, "that is no trunk");
        // (Their mouse only tells twenty times a second where it is.)
        for i in 0..37 {
            let a = i as f32 * speed / 20.0;
            to(&mut l, CHEEK + vec2(0.30 * a.sin(), 0.075 * (0.37 * a).sin()));
            secs(&mut l, 0.05);
        }
        assert!(mane(&mut l) > 0.02, "at {speed}: {} square units of a mane", mane(&mut l));
    }
}

/// Most people do not rub one small place: they go across its whole face, or all around it. That makes somebody of it as well, and in good
/// time: it is not one and then the other with every stroke.
#[test]
fn a_hand_across_its_whole_face_gets_there() {
    // (On which day; how far to both sides, and up and down.)
    for (step, reach) in [(0, vec2(0.5, 0.1)), (0, vec2(0.8, 0.1)), (0, vec2(1.05, 0.1)), (0, vec2(0.6, 0.5)), (2, vec2(0.25, 0.06)), (2, vec2(0.8, 0.1)), (4, vec2(0.35, 0.06)), (4, vec2(0.8, 0.1))] {
        let mut l = plays("skirt+stays+splash", 3, step);
        secs(&mut l, READY);
        // (With a trunk it does not say anything: it fills its cheeks and blows that.)
        let mut blows = false;
        for i in 0..(3.4 / STEP) as usize {
            // Three and a half units in a second at the most: 350 pixels.
            let a = i as f32 / 60.0 * 3.5 / reach.x;
            let up = if reach.y > 0.3 { a.cos() } else { (0.37 * a).sin() };
            to(&mut l, CHIN + vec2(reach.x * a.sin(), reach.y * up));
            l.step(STEP);
            blows |= l.p.pose().cheek[0] > 0.5;
        }
        assert!(blows || ["beard", "mane", "hat"].iter().any(|who| told(&l, who)), "day {step}, {reach}: it is nobody yet; {:?}", l.said);
    }
}

/// A finger that goes the same way again and again, and is lifted in between, rubs it too.
#[test]
fn strokes_of_a_finger_that_all_go_one_way_count_as_well() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    l.p.means = Means::Touch;
    secs(&mut l, READY);
    let place = |k: f32| vec2(-0.75 + 1.5 * k, 0.80);
    for _ in 0..6 {
        l.p.frame();
        let p = on(&l, place(0.0));
        l.p.pointer(Pointer::Down(p));
        for i in 0..=14 {
            to(&mut l, place(i as f32 / 14.0));
            l.step(STEP);
        }
        let p = on(&l, place(1.0));
        l.p.pointer(Pointer::Up(p));
        secs(&mut l, 0.2);
    }
    assert!(told(&l, "beard"), "{:?}", l.said);
}

/// A hand that goes away straight across its cheek takes nothing along: it stays the king it is.
#[test]
fn a_hand_that_leaves_takes_nothing_along() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CROWN, 3.2);
    let hat = |l: &mut Life| foam(l, vec2(-0.5, 1.85), vec2(0.5, 2.6));
    let was = hat(&mut l);
    assert!(was > 0.08, "{was}");
    for i in 0..=24 {
        to(&mut l, CROWN.lerp(vec2(2.4, 0.4), i as f32 / 24.0));
        l.step(STEP);
    }
    secs(&mut l, 0.6);
    let now = hat(&mut l);
    assert!(now > 0.7 * was, "{was} square units of a crown, and {now} when the hand is gone");
}

/// They have the sponge, and only hold it there: it leans over to that and rubs itself. So they see what it is for, and foam comes.
#[test]
fn it_rubs_itself_on_a_sponge_that_is_only_held() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    for i in 0..=12 {
        to(&mut l, vec2(1.9, 1.3).lerp(vec2(0.72, 1.15), i as f32 / 12.0));
        l.step(STEP);
    }
    secs(&mut l, 0.5);
    let some = |l: &mut Life| foam(l, vec2(-1.2, 0.7), vec2(1.2, 2.3));
    let (none, stands) = (some(&mut l), l.p.pose().hips.x);
    let mut leans = 0.0f32;
    for _ in 0..(5.0 / STEP) as usize {
        l.step(STEP);
        leans = leans.max(l.p.pose().hips.x - stands);
    }
    let foam = some(&mut l);
    assert!(leans > 0.05 && foam > none + 0.05, "it leaned over by {leans}; {none} square units of foam, and then {foam}");
}

/// A hand that rests beside it does not keep the sponge, and one that goes away does not take it along: that goes home, once.
#[test]
fn the_sponge_goes_home_by_itself() {
    let sponge = |l: &mut Life, at: Vec2| paint(l, at - 0.3, at + 0.3, |r, g, b| r > 225 && g > 178 && b < 150);
    for (hand, rests) in [(vec2(1.60, 1.30), true), (vec2(2.70, 1.20), false)] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        secs(&mut l, READY);
        rubs(&mut l, CHEEK, 0.8);
        to(&mut l, hand);
        secs(&mut l, 0.2);
        if rests {
            assert!(sponge(&mut l, hand) > 0.02, "it is not where their hand is");
        }
        until(&mut l, 2.0, "the sponge is on the brim", |l| sponge(l, vec2(0.60, 0.55)) > 0.02);
        l.forget();
        secs(&mut l, 1.0);
        assert!(l.cues < 2, "{hand}: {} sounds while nothing goes on", l.cues);
        assert!(sponge(&mut l, vec2(0.60, 0.55)) > 0.02, "{hand}: it has left again");
    }
}

/// However fast they run away with it, and however far, the sponge is there in every picture: it falls behind their hand, and then it goes home.
#[test]
fn a_sponge_that_is_flung_away_is_always_seen() {
    let everywhere = |l: &mut Life| paint(l, Vec2::splat(-9.0), Vec2::splat(9.0), |r, g, b| r > 225 && g > 178 && b < 150);
    for (size, scale) in [(0, 1.0), (1, 1.0), (2, 1.5)] {
        for (way, means) in [(vec2(6.4, 3.2), Means::Desk), (vec2(-7.0, 0.5), Means::Desk), (vec2(0.4, 6.5), Means::Desk), (vec2(5.0, 0.5), Means::Touch)] {
            let mut l = plays("skirt+stays+splash", 3, 0);
            (l.p.means, l.p.settings.size) = (means, size);
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w: 4000.0, h: 2600.0, scale }];
            l.p.spot = vec2(2000.0, 2300.0);
            secs(&mut l, READY + 0.4);
            l.p.frame();
            let from = on(&l, HOME);
            l.p.pointer(Pointer::Down(from));
            for i in 0..95 {
                to(&mut l, HOME + way * (i as f32 / 20.0).min(1.0));
                l.step(STEP);
                let much = everywhere(&mut l);
                assert!(much > 0.03, "size {size} at {scale}, {way}, {means:?}: {much} square units of a sponge after {i} steps");
            }
            assert!(sponge(&mut l, HOME) > 0.03, "size {size} at {scale}, {way}, {means:?}: it has not come home");
        }
    }
}

/// Every day on which they do it there is one more it can be.
#[test]
fn every_day_there_is_one_more() {
    let belly = vec2(0.0, 0.70);
    let mut pearls = vec![];
    for step in [0, 1] {
        let mut l = plays("skirt+stays+splash", 3, step);
        secs(&mut l, READY);
        rubs(&mut l, belly, 3.2);
        // (The hand and the sponge are where they do not hide them.)
        to(&mut l, vec2(2.6, 0.5));
        secs(&mut l, 0.8);
        pearls.push(foam(&mut l, vec2(-0.75, 0.66), vec2(0.75, 0.98)));
    }
    assert!(pearls[1] > pearls[0] + 0.02, "{pearls:?}");
    // On the third day a trunk, from its beak down; on the fourth ears, above its head.
    for (step, place, low, high) in [(2, vec2(0.0, 1.16), vec2(-0.2, 0.62), vec2(0.6, 0.95)), (3, vec2(0.45, 1.70), vec2(-0.75, 1.95), vec2(0.75, 2.5))] {
        let mut much = vec![];
        for step in [step - 1, step] {
            let mut l = plays("skirt+stays+splash", 3, step);
            secs(&mut l, READY);
            for _ in 0..5 {
                // (Not so wide: the next place is close.)
                for i in 0..45 {
                    to(&mut l, place + vec2(0.13 * (i as f32 * 0.7).sin(), 0.04 * (i as f32 * 0.3).cos()));
                    l.step(STEP);
                }
            }
            to(&mut l, vec2(2.6, 0.5));
            secs(&mut l, 0.8);
            much.push(foam(&mut l, low, high));
        }
        assert!((much[1] - much[0]).abs() > 0.03, "day {step}: {much:?}");
    }
}

/// Nobody lifts a finger, and it is done in less than fifty seconds all the same, the first time and later; and it is funny by itself.
#[test]
fn it_gets_clean_by_itself() {
    for (times, most) in [(0, 50.0), (3, 32.0)] {
        for end in ["skirt", "fluff", "tower", "double"] {
            let mut l = plays(end, times, 0);
            l.step(STEP);
            let took = until(&mut l, most, end, |l| l.p.together().is_none());
            assert!(took > 15.0 && told(&l, end), "{end}: {took} s, {:?}", l.said);
            assert!(l.p.memory.mark.is_some(), "{end}: nothing is left of it");
        }
    }
}

/// All the water hangs above its head: whoever pokes that lets it down at once. Nobody does, and it comes by itself.
#[test]
fn the_water_comes_down_when_somebody_pokes_it() {
    let water = |l: &mut Life| paint(l, vec2(-0.6, 2.25), vec2(0.6, 3.1), |r, g, b| b > r + 8 && g > 120);
    for poke in [true, false] {
        let mut l = plays("skirt+flies", 0, 0);
        until(&mut l, 8.0, "it hangs there", |l| water(l) > 0.25);
        secs(&mut l, 0.6);
        let hangs = vec2(0.0, 2.6);
        if poke {
            to(&mut l, hangs);
            l.step(STEP);
            let p = on(&l, hangs);
            l.p.pointer(Pointer::Down(p));
            l.step(STEP);
            l.p.pointer(Pointer::Up(p));
        }
        let took = until(&mut l, 8.0, "it comes down", |l| water(l) < 0.03);
        if poke { assert!(took < 0.5, "{took} s") } else { assert!(took > 1.5, "{took} s") }
        assert_eq!(l.p.together(), Some(bath()));
    }
}

/// It does not want to come out: only its tuft is left. They pull at that, and it comes up like a cork; until then it stays down there
/// for a good while. Nothing of its beak or its feet is seen through the wall of the tub.
#[test]
fn it_goes_under_and_comes_up_by_its_tuft() {
    for pulls in [true, false] {
        let mut l = plays("skirt+stays+sinks", 3, 0);
        secs(&mut l, READY);
        rubs(&mut l, CHEEK, 5.0);
        to(&mut l, vec2(1.0, 1.5));
        let mut through = 0.0f32;
        let mut look = |l: &mut Life| {
            let much = orange(l, vec2(-0.72, 0.05), vec2(0.72, 0.40));
            through = through.max(much);
        };
        until(&mut l, 6.0, "it goes under", |l| {
            look(l);
            top(l, 0.35) < 1.15
        });
        for _ in 0..60 {
            l.step(STEP);
            look(&mut l);
        }
        assert!(told(&l, "stay") && top(&mut l, 0.35) < 1.25, "{} high", top(&mut l, 0.35));
        let up = |l: &mut Life| top(l, 0.35) > 1.6;
        if pulls {
            let tuft = vec2(0.05, 0.95);
            to(&mut l, tuft);
            let p = on(&l, tuft);
            l.p.pointer(Pointer::Down(p));
            l.step(STEP);
            assert!(!l.p.pinched(), "that press is for the scene");
            for i in 1..=12 {
                to(&mut l, tuft + vec2(0.0, 0.03 * i as f32));
                l.step(STEP);
            }
            let p = on(&l, tuft + vec2(0.0, 0.36));
            l.p.pointer(Pointer::Up(p));
            let took = until(&mut l, 1.0, "it comes up", up);
            assert!(took < 0.4, "{took} s");
        } else {
            let took = until(&mut l, 4.0, "it needs some air", up);
            assert!(took > 1.0, "{took} s");
        }
        // (As long as it sits in there. When it gets up, its feet are seen.)
        for _ in 0..60 {
            l.step(STEP);
            look(&mut l);
        }
        assert!(through < 0.01, "{through} square units of beak on the wall of the tub");
    }
}

/// The sponge comes to the hand by itself, and foam comes wherever that goes. A click puts it down: then fingers have the duck again.
#[test]
fn a_click_puts_the_sponge_down() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CHEEK, 1.2);
    let click = |l: &mut Life, stage: Vec2| {
        let p = on(l, stage);
        l.p.pointer(Pointer::Move(p));
        l.step(STEP);
        l.p.pointer(Pointer::Down(p));
        let pinched = l.p.pinched();
        secs(l, 0.06);
        l.p.pointer(Pointer::Up(p));
        secs(l, 0.4);
        pinched
    };
    let cheek = vec2(0.55, 1.05);
    assert!(!click(&mut l, cheek), "it is in their hand: that click is for the sponge");
    l.p.frame();
    assert!(click(&mut l, cheek), "their next press, at the very same place, is for the duck");
    let was = foam(&mut l, vec2(-1.1, 0.6), vec2(1.1, 2.3));
    // Now they may stroke it without any foam.
    for i in 0..60 {
        to(&mut l, cheek + vec2(0.25 * (i as f32 * 0.2).sin(), 0.0));
        l.step(STEP);
    }
    assert!(foam(&mut l, vec2(-1.1, 0.6), vec2(1.1, 2.3)) < was + 0.06);
    l.p.frame();
    assert!(click(&mut l, vec2(0.1, 1.45)), "nobody can pinch it");
    assert_eq!(l.p.together(), Some(bath()));
}

/// Who clicks its cross twice does not click with the second one on what lies behind.
#[test]
fn a_second_click_on_its_cross_goes_nowhere_else() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CHEEK, 1.0);
    let at = l.p.cross().unwrap();
    l.p.pointer(Pointer::Move(at));
    secs(&mut l, 0.4);
    l.p.frame();
    for click in 1..=2 {
        assert!(l.p.pointer(Pointer::Down(at)), "click {click} goes through");
        secs(&mut l, 0.06);
        l.p.pointer(Pointer::Up(at));
        secs(&mut l, 0.12);
    }
    assert_eq!(l.p.together(), None);
}

/// A finger rubs it directly: the sponge is above its tip, where people can see it.
#[test]
fn a_finger_rubs_it_directly() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    l.p.means = Means::Touch;
    secs(&mut l, READY);
    // (The sponge goes above the finger, and the foam comes where the sponge is: so a finger on its belly gives it a beard.)
    let place = vec2(0.0, 0.80);
    let p = on(&l, place);
    l.p.frame();
    l.p.pointer(Pointer::Down(p));
    assert!(!l.p.pinched());
    rubs(&mut l, place, 4.0);
    l.p.pointer(Pointer::Up(p));
    secs(&mut l, 0.3);
    assert!(told(&l, "beard"), "{:?}", l.said);
    // On its cheek it can be pinched as soon as the finger does not rub: not at all in vain is a tap beside the tub.
    assert_eq!(l.p.together(), Some(bath()));
}

/// Cut short while it is under water, or with the tub on its head: after half a second nothing is there but a duck.
#[test]
fn nothing_of_it_stays_on_the_desktop() {
    let bare = body(&mut afternoon());
    for (what, with, after) in [("under water", "skirt+stays+sinks", 0.0), ("with the water above it", "skirt+flies", 5.6), ("on a hill of foam", "tower+stays", 0.0)] {
        for how in ["hide", "stop", "lifted"] {
            let mut l = plays(with, if after > 0.0 { 0 } else { 3 }, 0);
            match what {
                "under water" => {
                    secs(&mut l, READY);
                    rubs(&mut l, CHEEK, 5.0);
                    to(&mut l, vec2(1.6, 1.5));
                    until(&mut l, 6.0, what, |l| top(l, 0.35) < 1.15);
                }
                "on a hill of foam" => _ = until(&mut l, 40.0, what, |l| told(l, "tower")),
                _ => secs(&mut l, after),
            }
            assert_eq!(l.p.together(), Some(bath()), "{what}");
            l.asked.clear();
            match how {
                "hide" => {
                    l.p.command(id::HIDE);
                    let took = until(&mut l, 1.5, what, |l| l.asked.contains(&Ask::Hide));
                    assert!(took < 1.0, "{what}: {took} s until it is hidden");
                    continue;
                }
                "stop" => {
                    let at = l.p.cross().unwrap();
                    l.p.pointer(Pointer::Move(at));
                    secs(&mut l, 0.4);
                    l.p.frame();
                    l.p.pointer(Pointer::Down(at));
                    l.p.pointer(Pointer::Up(at));
                    until(&mut l, 2.5, what, |l| l.p.together().is_none());
                }
                _ => l.p.play(by_name("idle", "").unwrap(), 0.3),
            }
            secs(&mut l, 0.5);
            let now = body(&mut l);
            assert!((now - bare).abs() < 0.25, "{what}, {how}: {now} square units, and a duck by itself {bare}");
            let foam = foam(&mut l, vec2(-2.0, -0.2), vec2(2.0, 3.0));
            assert!(foam < 0.05 + 0.03, "{what}, {how}: {foam} square units of foam");
        }
    }
}

/// It lets them wait, a foot on either side of the brim: there they stand until one of them slips off, and the other one longer than that.
#[test]
fn its_feet_stand_on_the_brim_it_hangs_on() {
    let mut l = afternoon();
    l.p.frame();
    let ground = l.p.feet().map(|f| f.y);
    l.p.play(by_name("balk", "bath.hangs,bath").unwrap(), 0.0);
    let (mut bad, mut looked) = (vec![], 0);
    for n in 1..130 {
        l.step(STEP);
        l.p.frame();
        let t = n as f64 * STEP;
        // How high above the ground they are. (The tub is so high, and they stand a little nearer to us than at rest.)
        let up = [0, 1].map(|i| (ground[i] - l.p.feet()[i].y) / l.p.unit());
        for i in (0..2).filter(|i| (0.85..[1.80, 2.10][*i]).contains(&t)) {
            looked += 1;
            // (All of it trembles.)
            if (up[i] - 0.545).abs() > 0.05 {
                bad.push(format!("{t:.2} s: foot {i} is {:.3} up", up[i]));
            }
        }
    }
    assert!(looked > 120 && bad.is_empty(), "{} of {looked}: {bad:#?}", bad.len());
}

/// It talks back with the tub on its head, or hangs on the brim: when it gives in, that same tub is the one it gets into. Nothing blinks.
#[test]
fn the_tub_it_talks_back_with_is_the_one_it_uses() {
    for way in ["bath.lid", "bath.hangs"] {
        let mut l = afternoon();
        l.p.play(by_name("balk", &format!("{way},bath")).unwrap(), 0.3);
        secs(&mut l, 1.0);
        let wood = |l: &mut Life| paint(l, vec2(-1.7, -0.6), vec2(1.7, 3.2), |r, g, b| r > g + 14 && g > b + 14 && (60..200).contains(&b));
        let (mut was, mut least) = (wood(&mut l), f32::MAX);
        assert!(was > 0.5, "{way}: {was} square units of wood");
        let start = l.now.unix;
        while l.now.unix - start < 5.0 {
            l.step(STEP);
            let now = wood(&mut l);
            assert!((now - was).abs() < 0.45, "{way}: from {was} to {now} square units of wood in one picture");
            (was, least) = (now, least.min(now));
        }
        assert_eq!(l.p.together(), Some(bath()), "{way}");
        assert!(least > 0.4, "{way}: the tub was gone in between ({least})");
    }
}

/// Afterwards there is a bubble on the tip of its tuft. A click bursts it, and nobody has pinched the duck; some time later there is
/// another one.
#[test]
fn the_bubble_on_its_tuft_can_be_burst() {
    let mut l = afternoon();
    until(&mut l, 20.0, "it has said hello", |l| l.p.words().is_none() && l.p.doing() == "idle");
    l.p.memory.mark = Some((bath(), l.now.unix + 1000.0));
    secs(&mut l, 1.0);
    // (It is the highest thing there.)
    let high = |l: &mut Life| top(l, 0.5);
    let there = high(&mut l);
    let at = on(&l, vec2(0.07, there - 0.07));
    l.p.pointer(Pointer::Down(at));
    assert!(!l.p.pinched(), "that click was for the duck; the bubble's top is at {there}");
    l.p.pointer(Pointer::Up(at));
    secs(&mut l, 0.6);
    let bare = high(&mut l);
    assert!(bare < there - 0.05 && l.cues > 0, "{there}, and then {bare}");
    assert_eq!(l.p.wears(), Some(bath()), "it is still as fluffy as before");
    // The next click there is for the duck again.
    l.p.pointer(Pointer::Down(on(&l, vec2(0.0, 1.5))));
    assert!(l.p.pinched());
    l.p.pointer(Pointer::Up(on(&l, vec2(0.0, 1.5))));
    l.go(45.0);
    l.p.play(by_name("idle", "").unwrap(), 0.0);
    secs(&mut l, 1.0);
    let again = high(&mut l);
    assert!(again > bare + 0.05, "{there}, {bare}, {again}");
}

/// On the fifth day it is their turn: the pointer that has made it a king wears a crown, too, for a few seconds.
#[test]
fn on_the_fifth_day_the_pointer_wears_a_crown() {
    for step in [3, 4] {
        let mut l = plays("skirt+stays+splash", 9, step);
        secs(&mut l, READY);
        rubs(&mut l, CROWN, 4.0);
        assert!(told(&l, "hat"), "{:?}", l.said);
        let hand = vec2(1.15, 1.35);
        to(&mut l, hand);
        let above = |l: &mut Life| foam(l, hand + vec2(-0.2, -0.15), hand + vec2(0.3, 0.4));
        let mut most = 0.0f32;
        let start = l.now.unix;
        while l.now.unix - start < 14.0 && l.p.together().is_some() {
            secs(&mut l, 0.1);
            most = most.max(above(&mut l));
        }
        assert!(if step == 4 { most > 0.028 } else { most < 0.018 }, "day {}: {most} square units", step + 1);
    }
}

/// It rows in an empty tub when it thinks that nobody looks, and nobody hears it. A pointer comes close: it sits there as if on a chair.
#[test]
fn it_rows_when_nobody_looks() {
    let mut l = afternoon();
    l.p.play((DEEDS[bath()].alone.unwrap())(), 0.3);
    let name = by_name("do", "bath/alone").unwrap().name();
    l.p.pointer(Pointer::Move(on(&l, vec2(6.0, 4.0))));
    secs(&mut l, 2.0);
    l.forget();
    let moves = |l: &mut Life| {
        let (mut far, mut was) = (0.0f32, *l.p.pose());
        for _ in 0..60 {
            l.step(STEP);
            let now = *l.p.pose();
            far += (now.roll - was.roll).abs() + (now.wing[0].raise - was.wing[0].raise).abs();
            was = now;
        }
        far
    };
    let rows = moves(&mut l);
    to(&mut l, vec2(1.6, 0.9));
    secs(&mut l, 0.5);
    let sits = moves(&mut l);
    assert_eq!(l.p.doing(), name);
    assert!(rows > 0.5 && sits < 0.1 * rows, "{rows}, and then {sits}");
    assert!(l.cues == 0 && l.said.is_empty(), "{} sounds, {:?}", l.cues, l.said);
}

/// On a telephone all of it is on the screen: the tub, the foam on its head, and the water above that.
#[test]
fn a_telephone_has_room_for_it() {
    for (w, h, scale) in [(360.0, 640.0, 1.0), (390.0, 740.0, 1.2)] {
        for with in ["skirt+flies", "tower+stays", "fluff+stays", "double+stays"] {
            let mut l = afternoon();
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
            l.p.means = Means::Touch;
            l.p.spot = vec2(0.8 * w, 0.86 * h);
            l.p.come_home();
            l.p.memory.deeds[bath()] = Past { times: if with.ends_with("flies") { 0 } else { 3 }, ..Past::default() };
            l.p.play(by_name("do", &format!("bath,{with}")).unwrap(), 0.3);
            l.step(STEP);
            // (It hops aside first, where there is room.)
            secs(&mut l, 1.2);
            let start = l.now.unix;
            while l.p.together().is_some() {
                assert!(l.now.unix - start < 60.0);
                secs(&mut l, 0.15);
                let (u, spot, now) = (l.p.unit(), l.p.spot, l.now.unix - start);
                let f = l.p.frame();
                let off: Vec<Vec2> = (0..f.body.w * f.body.h).filter(|i| f.body.px[*i][3] > 128).map(|i| vec2(f.x as f32 + (i % f.body.w) as f32, f.y as f32 + (i / f.body.w) as f32)).filter(|p| {
                    p.x < 0.0 || p.y < 0.0 || p.x >= w || p.y >= h
                }).collect();
                let (low, high) = off.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
                assert!((off.len() as f32) < 0.02 * u * u, "{with} at {w} x {h}, {now:.2} s: {} pixels are off the screen, from {low} to {high}; it stands at {spot}, {u} pixels a unit", off.len());
            }
        }
    }
}

// ---- what somebody has seen who had not made it ----

/// The yellow of the sponge, around this place of the stage.
fn sponge(l: &mut Life, at: Vec2) -> f32 {
    paint(l, at - 0.32, at + 0.32, |r, g, b| r > 225 && g > 178 && b < 150)
}
const HOME: Vec2 = vec2(0.60, 0.55);
/// The black of its eyes.
fn eyes(l: &mut Life) -> f32 {
    paint(l, vec2(-0.9, 0.2), vec2(0.9, 1.7), |r, g, b| r < 95 && g < 80 && b < 80)
}

/// They rub its cheek for a good second, and stop: that looks like a lion already. Whether the pointer rests there, is gone, or was a
/// finger: the rest of the foam comes by itself, and it is one.
#[test]
fn whoever_stops_halfway_gets_the_rest() {
    for how in ["rests", "goes", "a finger"] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        if how == "a finger" {
            l.p.means = Means::Touch;
        }
        secs(&mut l, READY);
        let place = if how == "a finger" { CHEEK - vec2(0.0, 0.24) } else { CHEEK };
        if how == "a finger" {
            let p = on(&l, place);
            l.p.frame();
            l.p.pointer(Pointer::Down(p));
        }
        rubs(&mut l, place, 1.25);
        assert!(!told(&l, "mane"), "{how}: that was no stop yet");
        match how {
            "goes" => to(&mut l, vec2(2.8, 0.6)),
            "a finger" => _ = l.p.pointer(Pointer::Up(on(&l, place))),
            _ => {}
        }
        let took = until(&mut l, 3.0, how, |l| told(l, "mane"));
        assert!(took < 2.4, "{how}: {took} s");
    }
}

/// They have only just begun, on the top of its head, and stop. The sponge goes on there, and not at its chin.
#[test]
fn it_is_shown_where_they_have_begun() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CROWN, 0.35);
    to(&mut l, vec2(2.8, 0.6));
    secs(&mut l, 0.5);
    let hat = |l: &mut Life| foam(l, vec2(-0.6, 1.75), vec2(0.6, 2.6));
    let begun = hat(&mut l);
    assert!(begun < 0.12, "{begun} square units: that is no beginning");
    until(&mut l, 7.0, "it is a king", |l| told(l, "hat"));
    assert!(!told(&l, "beard") && hat(&mut l) > begun + 0.10);
}

/// Their hand rests on its face. The sponge does not stay there and hide that: it goes home, and is back as soon as the hand moves.
#[test]
fn a_hand_that_rests_does_not_hide_its_face() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    let face = vec2(0.10, 1.20);
    rubs(&mut l, face, 0.5);
    to(&mut l, face);
    secs(&mut l, 0.1);
    assert!(sponge(&mut l, face) > 0.02 && sponge(&mut l, HOME) < 0.02, "it is not in their hand");
    secs(&mut l, 1.0);
    let (there, home) = (sponge(&mut l, face), sponge(&mut l, HOME));
    assert!(there < 0.01 && home > 0.02, "{there} square units of it on its face, and {home} on the brim");
    for i in 0..15 {
        to(&mut l, face + vec2(0.02 * i as f32, 0.0));
        l.step(STEP);
    }
    assert!(sponge(&mut l, face + vec2(0.28, 0.05)) > 0.02, "it does not come back");
}

/// Somebody rubs its chin, and nothing but its chin. It does not wait for them for ever: there is something new every few seconds, and
/// rubbing its chin is no help when it asks for the top of its head. So it gets that done by itself.
#[test]
fn rubbing_only_its_chin_is_not_the_end_of_it() {
    let mut l = plays("skirt+stays+spare", 3, 0);
    secs(&mut l, READY);
    let mut i = 0;
    let mut rubs = |l: &mut Life| {
        i += 1;
        let t = i as f32 / 60.0;
        to(l, CHIN + vec2(0.35 * (t * 7.0).sin(), 0.05 * (t * 2.6).sin()));
    };
    let asks = until(&mut l, 19.0, "it bows the top of its head to them", |l| {
        rubs(l);
        let p = l.p.pose();
        p.head.x < -0.25 && p.face.look[1] > 0.5
    });
    let dives = until(&mut l, 5.0, "it does that by itself", |l| {
        rubs(l);
        top(l, 0.35) < 1.15
    });
    assert!(asks > 8.0 && dives > 1.0 && !told(&l, "hat"), "after {asks} s, and after {dives} more; it said {:?}", l.said);
}

/// It cannot reach the top of its own head: it leans over to one wing and to the other, and then it bows that head and looks up from there.
/// The sponge goes ahead. Whoever rubs there now makes a king of it.
#[test]
fn it_asks_for_the_top_of_its_head() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CHIN, 3.0);
    to(&mut l, vec2(1.75, 0.8));
    let (mut left, mut right) = (0.0f32, 0.0f32);
    until(&mut l, 20.0, "it bows its head", |l| {
        let head = l.p.pose().head;
        (left, right) = (left.max(head.z), right.min(head.z));
        left > 0.15 && right < -0.15 && head.x < -0.25
    });
    let asks = l.p.pose().face.look[1];
    let mut goes = 0.0f32;
    for _ in 0..9 {
        secs(&mut l, 0.1);
        goes = goes.max(sponge(&mut l, vec2(0.62, 1.55)));
    }
    assert!(asks > 0.3 && goes > 0.02, "it looks {asks} up, and {goes} square units of sponge beside its head");
    rubs(&mut l, CROWN, 1.4);
    let took = until(&mut l, 3.0, "it is a king", |l| told(l, "hat"));
    assert!(took < 2.0, "{took} s");
}

/// It asks for the top of its head; they rub its chin or its cheek for a second, and stop. That is no crown: it does not sit there and wait
/// for one, it gets that done by itself.
#[test]
fn a_rub_somewhere_else_does_not_hold_it_up() {
    for place in [CHIN, CHEEK] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        secs(&mut l, READY);
        rubs(&mut l, CHIN, 3.0);
        to(&mut l, vec2(1.75, 0.8));
        let (mut left, mut right) = (0.0f32, 0.0f32);
        until(&mut l, 20.0, "it bows its head", |l| {
            let head = l.p.pose().head;
            (left, right) = (left.max(head.z), right.min(head.z));
            left > 0.15 && right < -0.15 && head.x < -0.25
        });
        rubs(&mut l, place, 1.0);
        to(&mut l, vec2(2.4, 0.6));
        let took = until(&mut l, 12.0, "it goes under", |l| top(l, 0.35) < 1.15);
        assert!(took < 4.0, "rubbed at {place}: {took} s");
    }
}

/// It goes under with a beard, or with a mane: foam does not sink. Nothing of it comes down the outside of the tub.
#[test]
fn foam_does_not_sink() {
    for place in [CHIN, CHEEK] {
        let mut l = plays("skirt+stays+sinks", 3, 0);
        secs(&mut l, READY);
        rubs(&mut l, place, 3.0);
        to(&mut l, vec2(1.9, 1.7));
        let mut most = 0.0f32;
        until(&mut l, 12.0, "it goes under", |l| {
            most = most.max(foam(l, vec2(-1.2, -0.3), vec2(1.2, 0.36)));
            top(l, 0.35) < 1.15
        });
        for _ in 0..40 {
            l.step(STEP);
            most = most.max(foam(&mut l, vec2(-1.2, -0.3), vec2(1.2, 0.36)));
        }
        assert!(most < 0.02, "{place}: {most} square units of foam on the outside of the tub");
    }
}

/// It gets up out of the tub, and that comes along. Until then it is the tub it has been: neither its water nor its foam is gone in one
/// picture.
#[test]
fn the_tub_is_a_tub_until_it_is_lifted() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    let brim = |l: &mut Life| foam(l, vec2(-1.2, 0.40), vec2(1.2, 1.0));
    until(&mut l, 40.0, "it is a king", |l| told(l, "solo") && l.p.pose().head.x > 0.2);
    let (mut was, mut leaps, mut left) = (brim(&mut l), 0.0f32, vec![]);
    assert!(was > 0.03, "{was} square units on the brim");
    until(&mut l, 12.0, "it lifts it", |l| {
        l.step(STEP);
        let now = brim(l);
        (leaps, was) = (leaps.max(was - now), now);
        left.push(now);
        told(l, "skirt")
    });
    assert!(leaps < 0.04 && was < 0.02, "{leaps} square units of foam were gone from one picture to the next; at the end there are {was}");
}

/// Dry again it is a ball: as wide as it is high, and there are no feet under it any more. A little later they are back.
#[test]
fn it_is_a_ball_and_has_no_feet() {
    let mut l = plays("fluff+stays+splash", 3, 0);
    until(&mut l, 45.0, "it is fluffy", |l| told(l, "fluff"));
    let wide = |l: &mut Life| {
        let (u, ground) = (l.p.unit(), l.p.spot.y);
        let f = l.p.frame();
        let row = |y: f32| {
            let y = (ground - y * u - f.y as f32) as usize;
            f.body.px[y * f.body.w..(y + 1) * f.body.w].iter().filter(|p| p[3] > 200).count() as f32 / u
        };
        // (Its wings stick out at 0.7, a feather flies here and there.)
        [row(0.20), row(1.05), row(1.70)]
    };
    let feet = |l: &mut Life| orange(l, vec2(-0.8, -0.3), vec2(0.8, 0.35));
    let (round, gone) = (wide(&mut l), feet(&mut l));
    assert!(gone < 0.01, "{gone} square units of feet");
    until(&mut l, 6.0, "its feet are back", |l| feet(l) > 0.05);
    secs(&mut l, 1.2);
    let slim = wide(&mut l);
    // (Its head goes down into the ball: where that was there is only its tuft.)
    assert!(round[1] > slim[1] && round[0] < round[1] - 0.35 && round[2] < 0.4 * slim[2], "from the bottom to the top it is {round:?} wide, and later {slim:?}");
}

/// With the tub over its head nobody is at home: no eye, no beak. Then that opens in front, and it looks out; and bang.
#[test]
fn nobody_is_at_home_under_the_tub() {
    let mut l = hidden(0.0);
    let beak = |l: &mut Life| orange(l, vec2(-0.7, 0.35), vec2(0.7, 1.7));
    // (Its head is higher than the tub: nothing of that comes out at the top.)
    let head = |l: &mut Life| paint(l, vec2(-1.1, 1.27), vec2(1.1, 1.62), |r, g, b| r > 225 && g > 205 && b > 180);
    secs(&mut l, 0.45);
    for _ in 0..7 {
        let (e, b, h) = (eyes(&mut l), beak(&mut l), head(&mut l));
        assert!(e < 0.004 && b < 0.01 && h < 0.003, "{e} square units of eyes, {b} of its beak, {h} of its head above the tub");
        secs(&mut l, 0.08);
    }
    let start = l.now.unix;
    until(&mut l, 1.5, "it looks out", |l| eyes(l) > 0.03);
    until(&mut l, 1.6, "and shuts it again", |l| eyes(l) < 0.004 && beak(l) < 0.01);
    assert!(l.now.unix - start > 0.6, "nobody has seen that");
}

/// With the tub on its head it is still a duck: at its belly it is picked up, and the tub goes; a knock on the tub, wherever, and it gives in
/// at once.
#[test]
fn with_the_tub_on_its_head_it_can_be_picked_up_and_knocked_at() {
    for (after, low) in [(0.5, 0.70), (0.9, 0.70), (1.5, 1.38), (2.1, 0.70)] {
        for (y, what) in [(BELLY, "carry"), (low, "bath"), (wood(after), "bath")] {
            let mut l = hidden(after);
            l.p.frame();
            let at = on(&l, vec2(0.0, y));
            l.p.pointer(Pointer::Down(at));
            for i in 1..=20 {
                l.p.pointer(Pointer::Move(at - vec2(0.0, 5.0 * i as f32)));
                l.step(STEP);
            }
            assert_eq!(l.p.doing(), what, "pressed at {y} after {after} s");
        }
    }
}

/// From the moment the tub is on its head until it goes off again whoever taps in the middle of that has knocked, and gets an answer: also when it
/// looks out just then, and there are two eyes where the wood has been.
#[test]
fn a_tap_on_the_eyes_that_look_out_is_a_knock() {
    let said = |l: &Life, o: &str| DEEDS[bath()].says.iter().find(|s| s.0 == o).unwrap().1.iter().any(|w| l.said.iter().any(|s| s.1 == *w));
    for (first, last) in [(true, 3.6), (false, 2.1)] {
        for i in 7..=(last * 10.0) as usize {
            for place in [vec2(0.0, 0.95), vec2(0.3, 0.85), vec2(-0.4, 1.05)] {
                let after = i as f64 * 0.1;
                let mut l = under(first, after);
                l.p.frame();
                let at = on(&l, place);
                l.p.pointer(Pointer::Down(at));
                secs(&mut l, 0.08);
                l.p.pointer(Pointer::Up(at));
                secs(&mut l, 1.2);
                assert!(l.p.together() == Some(bath()) && (said(&l, "bath.nobody") || after < 0.9 && said(&l, "bath.lid")), "tapped at {place} after {after} s, and it says {:?}", l.said);
            }
        }
    }
}

/// How much of the duck there is above wood, or on it (square units), in the middle of the picture: with the tub on its head none, wherever
/// that has just gone.
fn through(l: &mut Life) -> f32 {
    let (u, spot) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let (w, x) = (f.body.w, spot.x - f.x as f32);
    let mut n = 0;
    for x in (x - 0.6 * u) as usize..(x + 0.6 * u) as usize {
        let line: Vec<[i32; 3]> = (0..f.body.h).map(|y| f.body.px[y * w + x]).map(|q| if q[3] > 200 { [q[0], q[1], q[2]].map(|v| v as i32) } else { [0; 3] }).collect();
        // (The line around its belly is as brown, but thin. Its beak is redder, and the shade on its down is brighter.)
        let wood = |[r, g, b]: &[i32; 3]| *r > g + 14 && *g > b + 14 && (80..200).contains(b) && *r < 238 && r - b < 125;
        let low = line.windows(8).rposition(|w| w.iter().all(wood));
        // Its down, and its beak.
        n += line[..low.unwrap_or(0)].iter().filter(|[r, g, b]| *r > 240 && (*b > 200 || *g < 175 && *b < 90)).count();
    }
    n as f32 / (u * u)
}

/// It has the tub on its head for so long, and they press there: on the tub, or lower, on its belly.
fn hidden(after: f64) -> Life {
    under(false, after)
}
/// The same, and it is the first time in its life.
fn under(first: bool, after: f64) -> Life {
    let mut l = afternoon();
    l.p.memory.knows = if first { 0 } else { Memory::KNOCKED };
    l.p.play(by_name("balk", "bath.lid,bath").unwrap(), 0.3);
    secs(&mut l, after);
    l
}
fn press(l: &mut Life, up: f32) {
    l.p.frame();
    let at = on(l, vec2(0.0, up));
    l.p.pointer(Pointer::Down(at));
    secs(l, 0.05);
    l.p.pointer(Pointer::Up(at));
}
const TUB: f32 = 1.15;
const BELLY: f32 = 0.42;
/// The same, when it has had that on its head for so long: while it looks out there is a face, and the wood is further up.
fn wood(after: f64) -> f32 {
    TUB + if (1.12..2.0).contains(&after) { 0.30 } else { 0.0 }
}

/// Whoever knocks at that tub gets an answer, and does not see its head come through the wood: not when it looks out in front, not when it
/// bangs that down again, and not when it takes it off.
#[test]
fn a_knock_at_the_tub_does_not_let_its_head_through() {
    for (i, after) in [0.5, 0.7, 1.0, 1.3, 1.6, 1.9, 2.1].into_iter().enumerate() {
        for up in [wood(after), BELLY] {
            let mut l = hidden(after);
            press(&mut l, up);
            let (mut all, mut out) = (vec![], 0);
            // (Once that is off it goes down before it, and hides whatever it hides.)
            for t in 0..if up == BELLY { 34 } else { 200 } {
                // (Some of them knock once more, others wait.)
                if up != BELLY && t == 45 + 12 * i && i % 3 > 0 {
                    press(&mut l, TUB);
                }
                out += told(&l, "home") as u32;
                if out > 8 {
                    break;
                }
                if t % 2 == 0 || t < 24 || out > 0 {
                    all.push(through(&mut l));
                }
                l.step(STEP);
            }
            let most = all.iter().copied().fold(0.0, f32::max);
            assert!(most < 0.04, "pressed at {up} after {after} s, {most} square units of it come through the wood: {all:.3?}");
            assert_eq!(l.p.together(), Some(bath()));
        }
    }
}

/// They knock at the tub: it looks who that is, and nobody is at home. They knock once more, or poke the belly that they see down there: it
/// has just come back. Whoever waits is let in as well. Nobody has been impatient with it, so it goes on talking back.
#[test]
fn nobody_is_at_home_until_they_knock_again() {
    for again in [None, Some((0.75, TUB)), Some((1.2, TUB)), Some((1.45, BELLY))] {
        let mut l = hidden(1.0);
        l.p.memory.sulks.cut = true;
        press(&mut l, TUB);
        secs(&mut l, 0.35);
        assert!(eyes(&mut l) > 0.03, "{again:?}: it does not look out");
        secs(&mut l, 0.30);
        assert!(eyes(&mut l) < 0.004, "{again:?}: it does not shut that again");
        let from = l.now.unix - 0.70;
        if let Some((at, up)) = again {
            while l.now.unix - from < at {
                l.step(STEP);
            }
            assert!(eyes(&mut l) < 0.004 && !told(&l, "home"), "{again:?}: it is out before they have knocked");
            assert_eq!(told(&l, "nobody"), at > 0.8, "{again:?}: {:?}", l.said);
            press(&mut l, up);
            secs(&mut l, 0.28);
            // (Its eyes are half shut: it is found out.)
            let e = eyes(&mut l);
            assert!(e > 0.015, "{again:?}: it is still under there: {e} square units of eyes");
        } else {
            let secs = until(&mut l, 2.4, "it comes out", |l| told(l, "home"));
            assert!(secs > 1.4 && told(&l, "nobody"), "after {secs} s it is out: nobody could read that; {:?}", l.said);
        }
        secs(&mut l, 1.5);
        assert!(told(&l, "home") && !told(&l, "ready"), "{again:?}: {:?}", l.said);
        let s = &l.p.memory.sulks;
        assert!(!s.cut && s.meek < l.now.unix, "{again:?}: they are thought to be impatient");
        assert_eq!(l.p.together(), Some(bath()));
    }
}

/// Whatever is seen of the wood is the tub, down to the last of its brim: while nobody is at home, while it looks out, and after a knock. What
/// is seen below that is the duck. (But for its face as long as it looks out by itself: see `a_tap_on_the_eyes_that_look_out_is_a_knock`.)
#[test]
fn all_of_the_tub_can_be_knocked_at() {
    // (How long it has that on its head; and how long ago they have knocked.)
    for (after, knocked) in [(0.5, 0.0), (0.9, 0.0), (1.5, 0.0), (2.12, 0.0), (0.9, 0.15), (0.9, 0.4), (0.9, 1.2), (1.5, 1.2)] {
        let ready = || {
            let mut l = hidden(after);
            if knocked > 0.0 {
                press(&mut l, wood(after));
                // (Whoever presses twice at the same place means the same: that hand is somewhere else by now.)
                to(&mut l, vec2(3.0, 1.0));
                secs(&mut l, knocked - 0.05);
            }
            l
        };
        let mut l = ready();
        let (w, h, corner) = { let f = l.p.frame(); (f.body.w, f.body.h, vec2(f.x as f32, f.y as f32)) };
        let px = l.p.frame().body.px.to_vec();
        let wood = |x: usize, y: usize| {
            let [r, g, b] = [0, 1, 2].map(|i| px[y * w + x][i] as i32);
            r > g + 14 && g > b + 14 && (80..200).contains(&b) && r < 238 && r - b < 125
        };
        // (The lines around it are as brown, but thin. So is what is round its eyes.)
        let down = |q: [u8; 4]| q[0] > 235 && q[1] > 215 && q[2] > 180;
        let all_round = |x: usize, y: usize| wood(x, y) && [(3, 0), (0, 3)].iter().all(|(a, b)| wood(x - a, y - b) && wood(x + a, y + b));
        let (mut tub, mut duck) = (vec![], vec![]);
        for x in (8..w - 8).step_by(3) {
            let low = (8..h - 8).rev().find(|y| all_round(x, *y));
            for y in (8..h - 8).step_by(3) {
                if all_round(x, y) {
                    tub.push(corner + vec2(x as f32 + 0.5, y as f32 + 0.5));
                } else if low.is_some_and(|low| y > low + 7) && [x - 4, x, x + 4].iter().all(|x| down(px[y * w + x])) {
                    duck.push(corner + vec2(x as f32 + 0.5, y as f32 + 0.5));
                }
            }
        }
        assert!(tub.len() > 500 && duck.len() > 500, "{after}, {knocked}: {} spots of wood, {} of the duck", tub.len(), duck.len());
        if (after, knocked) == (1.5, 0.0) {
            duck.retain(|p| (l.p.spot.y - p.y) / l.p.unit() < 0.5);
        }
        let click = |l: &mut Life, p: Vec2| {
            l.p.pointer(Pointer::Down(p));
            let duck = l.p.pinched();
            l.p.pointer(Pointer::Up(p));
            duck
        };
        // (From one side to the other and back: a second press right beside the last one is always for the same.)
        let half = tub.len() / 2;
        let missed: Vec<Vec2> = (0..half).flat_map(|i| [tub[i], tub[i + half]]).filter(|p| click(&mut l, *p)).collect();
        // (After a poke its picture may have another size.)
        let mut l = ready();
        let mut pokes = |p: Vec2| {
            l.p.frame();
            click(&mut l, p)
        };
        let caught: Vec<Vec2> = duck.iter().step_by(7).filter(|p| !pokes(**p)).copied().collect();
        assert!(missed.is_empty(), "{after} s, and {knocked} s after a knock: on {} of {} spots of the wood they pinch the duck, first at {:?}", missed.len(), tub.len(), missed[0]);
        assert!(caught.is_empty(), "{after} s, and {knocked} s after a knock: on {} of {} spots of the duck they knock, first at {:?}", caught.len(), duck.len().div_ceil(7), caught[0]);
    }
}

/// They have knocked, and their pointer is anywhere, also down at its feet: who is not there does not look after that. As long as it is shut
/// no beak comes out through the wood. (Also not when it has just eaten.)
#[test]
fn nobody_who_is_not_there_nods() {
    for (i, place) in [vec2(0.0, -1.0), vec2(0.0, -0.4), vec2(1.5, -1.0), vec2(-1.5, -1.0), vec2(0.0, -2.5), vec2(0.0, 3.0)].into_iter().enumerate() {
        let mut l = hidden(0.9);
        if i % 2 == 1 {
            let then = l.p.now.later(-3.0);
            l.p.mood.care(Care::Food(false), then);
        }
        press(&mut l, TUB);
        to(&mut l, place);
        secs(&mut l, 0.62);
        // (Then it looks whether they are still there.)
        for t in 0..54 {
            let beak = orange(&mut l, vec2(-0.7, 0.45), vec2(0.7, 1.6));
            assert!(beak < 0.0003, "pointer at {place}, picture {t}: {beak} square units of its beak on the wood");
            l.step(STEP);
        }
    }
}

/// They have knocked, and before that is off its head they want something else, or have enough: the tub goes, and the duck is in every picture.
#[test]
fn it_never_blinks_out_of_the_picture() {
    for after in (0..16).map(|i| 0.30 + 0.15 * i as f64) {
        for what in ["feed", "cross"] {
            let mut l = hidden(0.9);
            press(&mut l, TUB);
            secs(&mut l, after);
            if what == "feed" {
                l.p.command(id::EAT);
            } else if let Some(at) = l.p.cross() {
                l.p.pointer(Pointer::Down(at));
                l.p.pointer(Pointer::Up(at));
            } else {
                // (That comes a little later.)
                assert!(after < 1.2, "no cross {after} s after they have knocked");
                continue;
            }
            for t in 0..36 {
                l.step(STEP);
                let duck = paint(&mut l, vec2(-1.3, 0.0), vec2(1.3, 2.1), |r, g, b| r > 235 && g > 215 && b > 180);
                assert!(duck > 0.4, "{what} {after:.2} s after they have knocked, picture {t}: {duck} square units of a duck");
            }
        }
    }
}

/// Whoever has knocked and waits is not kept waiting for long. It looks out once more, first where they are not, and there they are. Those who
/// have seen all of that often see it faster. (And whatever it says before they knock, it says that nobody is there: what comes then goes on
/// from that.)
#[test]
fn it_looks_whether_they_have_gone() {
    // (How far to the right the middle of its beak is.)
    let beak = |l: &mut Life| {
        let left = orange(l, vec2(-1.0, 0.6), vec2(0.0, 1.5));
        let right = orange(l, vec2(0.0, 0.6), vec2(1.0, 1.5));
        assert!(left + right > 0.03, "it does not look out: {left} and {right} square units of its beak");
        (right - left) / (left + right)
    };
    for side in [1.0, -1.0] {
        let mut l = hidden(0.9);
        press(&mut l, TUB);
        to(&mut l, vec2(1.4 * side, 1.0));
        secs(&mut l, 1.80);
        let away = beak(&mut l) * side;
        assert!(away < -0.25, "they are at {side}: it looks {away} their way");
        // (One look more, and it is found out.)
        secs(&mut l, 0.35);
        let back = beak(&mut l) * side;
        assert!(back > -0.10 && !told(&l, "home"), "they are at {side}: it looks {back} their way");
        assert!(until(&mut l, 0.6, "it comes out", |l| told(l, "home")) > 0.1);
    }
    let long = |waits: u32| {
        let mut l = hidden(0.9);
        l.p.memory.sulks.waits = waits;
        press(&mut l, TUB);
        until(&mut l, 3.0, "it comes out", |l| told(l, "home"))
    };
    let (first, known) = (long(0), long(30));
    // (They have to read it all the same.)
    assert!(first < 2.6 && known < 0.85 * first, "it takes {first} s, and {known} s when they know that");
    let all = DEEDS[bath()].says.iter().find(|s| s.0 == "bath.lid").unwrap().1;
    assert!(all.iter().all(|w| w.contains("没") || w.contains("空的")), "{all:?}");
}

/// They knock twice, and poke its belly right after that: it comes out all the same. Nobody would see the look that such a poke is worth.
#[test]
fn a_poke_after_the_second_knock_does_not_keep_it_in_there() {
    for (wait, times) in [(0.02, 1), (0.08, 1), (0.05, 3)] {
        let mut l = hidden(0.9);
        press(&mut l, TUB);
        secs(&mut l, 0.8);
        press(&mut l, TUB);
        secs(&mut l, wait);
        for _ in 0..times {
            press(&mut l, BELLY);
        }
        let took = until(&mut l, 2.5, "it is out", |l| told(l, "home"));
        assert!(took < 0.45, "{times} pokes {wait} s after the second knock: {took} s more");
    }
}

/// The first time in its life that it has the tub on its head it tells people what not to do with that, and leaves them the time to do it: the line
/// has long been read, and one can still knock. Whoever knows that by then sees it as short as ever, also when the program was started again
/// meanwhile; and whoever has found out by himself need not be told.
#[test]
fn the_first_time_there_is_time_to_knock() {
    let all = DEEDS[bath()].says.iter().find(|s| s.0 == "bath.lid").unwrap().1;
    // They want it to wash, for the third time: it lets them wait, and when it does that for its bath for the first time since the program was
    // started it is with the tub on its head. What it says; how long after that it begins to wash; and how long all of it takes. (For somebody
    // who has waited for it so often.)
    let sees = |l: &mut Life, waits: u32| {
        l.p.memory.sulks = Sulks { asked: 2, waits, ..Sulks::default() };
        l.p.mood.set(60.0);
        l.forget();
        l.p.command(id::DO + bath() as u32);
        let from = l.now.unix;
        let took = until(l, 6.0, "it begins to wash", |l| l.p.together() == Some(bath()));
        let words = l.said.iter().find(|w| all.contains(&w.1.as_str())).unwrap_or_else(|| panic!("it does not say that nobody is there: {:?}, {:?}", l.said, l.did));
        (words.1.clone(), from + took - words.0, took)
    };
    for waits in [1, 9, 30] {
        for seed in 0..6 {
            let mut l = afternoon();
            (l.p.memory.knows, l.p.rng) = (0, Rng::new(seed));
            let first = sees(&mut l, waits);
            assert_eq!(first.0, "没人。请不要敲盆。", "{waits} waits, seed {seed}");
            // (Another program: only what was kept is the same.)
            l.go(60.0);
            let kept = l.p.save();
            let mut l = afternoon();
            l.again(l.now, Some(&kept));
            (l.p.rng, l.p.memory.mark) = (Rng::new(seed), None);
            l.go(5.0);
            let then = sees(&mut l, waits);
            assert!((1.4..1.6).contains(&(first.1 - then.1)), "{waits} waits, seed {seed}: {first:?}, and then {then:?}");
            assert!(first.2 < 4.3 && then.2 < 2.8, "{waits} waits, seed {seed}: {first:?}, and then {then:?}");
        }
    }
    // The line stands there as long as nobody is at home, and whoever knocks then hears that this was said. Until that is on its way off its head
    // they can. (It looks out twice.)
    for (after, up) in [(1.5, wood(1.5)), (2.2, TUB), (2.7, TUB), (3.1, wood(1.5)), (3.5, TUB), (3.7, TUB)] {
        let mut l = under(true, after);
        assert_eq!(l.p.words(), Some(all[0]), "after {after} s");
        press(&mut l, up);
        assert!(!l.p.pinched(), "after {after} s they pinch it");
        secs(&mut l, 0.95);
        assert!(told(&l, "nobody") && !told(&l, "home"), "knocked at after {after} s: {:?}", l.said);
        assert!(l.p.memory.knows & Memory::KNOCKED != 0);
        press(&mut l, TUB);
        until(&mut l, 0.4, "it is found out", |l| told(l, "home"));
    }
    // They knock before it has said a word.
    let mut l = under(true, 0.5);
    press(&mut l, TUB);
    until(&mut l, 1.0, "nobody is there", |l| told(l, "lid"));
    assert!(l.p.memory.knows & Memory::KNOCKED != 0);
}

/// They only want it to begin, and press on its belly: it looks who that is, and gets out of there.
#[test]
fn whoever_pokes_its_belly_need_not_knock() {
    let mut l = hidden(1.0);
    press(&mut l, BELLY);
    until(&mut l, 0.3, "it looks out", |l| eyes(l) > 0.03);
    until(&mut l, 1.6, "it is ready", |l| told(l, "ready"));
    assert!(!told(&l, "nobody") && !told(&l, "home"), "{:?}", l.said);
}

/// While nobody is at home it can be picked up by its belly as ever, and the tub goes.
#[test]
fn while_nobody_is_at_home_it_can_be_picked_up() {
    let mut l = hidden(1.0);
    press(&mut l, TUB);
    secs(&mut l, 1.0);
    l.p.frame();
    let at = on(&l, vec2(0.0, BELLY));
    l.p.pointer(Pointer::Down(at));
    for i in 1..=20 {
        l.p.pointer(Pointer::Move(at - vec2(0.0, 5.0 * i as f32)));
        l.step(STEP);
    }
    assert_eq!(l.p.doing(), "carry");
}

/// A click beside its cheek puts the sponge down. The second one, right after that, goes nowhere else either; on its cheek it pinches it
/// (`a_click_puts_the_sponge_down`).
#[test]
fn a_second_click_beside_it_goes_nowhere_else() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CHEEK, 0.8);
    let beside = on(&l, vec2(1.22, 1.45));
    l.p.pointer(Pointer::Move(beside));
    secs(&mut l, 0.05);
    for click in 1..=2 {
        // (What was drawn last is what a press can be on.)
        l.p.frame();
        assert!(l.p.pointer(Pointer::Down(beside)), "click {click} goes through");
        assert!(!l.p.pinched(), "click {click} pinches");
        secs(&mut l, 0.06);
        l.p.pointer(Pointer::Up(beside));
        secs(&mut l, 0.12);
    }
    assert_eq!(l.p.together(), Some(bath()));
}

/// The one that has come off it takes the crown along, and has it on its head when it greets.
#[test]
fn the_other_one_takes_the_crown_along() {
    let mut l = plays("double+stays+splash", 3, 0);
    until(&mut l, 45.0, "it is a king", |l| foam(l, vec2(-0.5, 1.9), vec2(0.5, 2.7)) > 0.10);
    until(&mut l, 12.0, "somebody else has a crown", |l| {
        let all = [-1.0, 1.0].map(|s| foam(l, vec2(1.35 * s - 0.45, 1.52), vec2(1.35 * s + 0.45, 2.1)));
        all[0].max(all[1]) > 0.03 && foam(l, vec2(-0.4, 1.7), vec2(0.4, 2.7)) < 0.01
    });
}

/// Something else is chosen while it has the tub on its head: that goes up and off its head as it is, and only then it is gone. It does not
/// shrink around its face until nothing but a splinter lies before that.
#[test]
fn whatever_they_choose_the_tub_goes_up_off_its_head() {
    for after in [0.6, 0.8, 1.0, 1.4, 1.8, 2.0, 2.2] {
        for what in [id::EAT, id::BED, id::HIDE] {
            let mut l = afternoon();
            l.p.play(by_name("balk", "bath.lid,bath").unwrap(), 0.3);
            secs(&mut l, after);
            l.p.command(what);
            let mut all = vec![];
            for _ in 0..24 {
                l.step(STEP);
                all.push(through(&mut l));
            }
            assert_ne!(l.p.doing(), "balk");
            let most = all.iter().copied().fold(0.0, f32::max);
            assert!(most < 0.04, "{what} after {after} s: {most} square units of it are seen above the wood: {all:.3?}");
        }
    }
}

/// It has said something as a grandfather. It is one no longer: that is not to hang above a king.
#[test]
fn what_a_grandfather_says_goes_with_him() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    rubs(&mut l, CHIN, 2.4);
    until(&mut l, 3.0, "it is a grandfather", |l| told(l, "beard"));
    // (People can read that first.)
    rubs(&mut l, CHIN, 1.0);
    let old = l.p.words().map(String::from).expect("it says nothing");
    let hat = |l: &mut Life| foam(l, vec2(-0.6, 1.80), vec2(0.6, 2.6));
    for _ in 0..12 {
        if hat(&mut l) > 0.02 {
            break;
        }
        rubs(&mut l, CROWN, 0.25);
    }
    rubs(&mut l, CROWN, 0.35);
    assert_ne!(l.p.words(), Some(old.as_str()), "it is a king already");
}

/// Until all of that is over: every line it begins to say, and how long all of its letters stood there before it began to leave again, or
/// before another one came.
fn reads(l: &mut Life, mut hand: impl FnMut(&mut Life, f64)) -> Vec<(String, f64)> {
    let (start, mut all, mut idle) = (l.now.unix, vec![], 0);
    let mut was = l.p.words().map(|w| (w.to_string(), f64::MIN));
    while idle < 120 {
        let t = l.now.unix - start;
        assert!(t < 150.0, "it never ends: {:?}", l.said);
        hand(l, t);
        l.step(STEP);
        let now = l.p.words().map(str::to_string);
        if was.as_ref().map(|w| &w.0) != now.as_ref() {
            // (It takes 0.22 s to leave.)
            let leaves = if now.is_none() { 0.22 } else { 0.0 };
            all.extend(was.map(|(words, since)| (l.now.unix - since - leaves - written(&words), words)).map(|(stood, words)| (words, stood)));
            was = now.map(|w| (w, l.now.unix));
        }
        idle = if l.p.together().is_none() && l.p.doing() != "balk" && was.is_none() { idle + 1 } else { 0 };
    }
    all
}

/// Whatever it says in its bath, people have a second to read it once all of it is there: when nobody touches it, when they only hold the sponge
/// there, when they rub here or there or everywhere, when it is tired, and when it lets them wait before that.
#[test]
fn every_line_stands_there_until_it_has_been_read() {
    let mut short = std::collections::BTreeMap::<String, (f64, usize, String)>::new();
    let mut heard = std::collections::BTreeSet::new();
    let mut looks = |what: String, all: Vec<(String, f64)>| {
        for (words, stood) in all {
            let occasion = DEEDS[bath()].says.iter().find(|s| s.1.contains(&words.as_str())).map_or("?", |s| s.0);
            heard.insert(occasion);
            if stood < 1.0 {
                let e = short.entry(format!("{occasion} {words}")).or_insert((9.0, 0, String::new()));
                e.1 += 1;
                if stood < e.0 {
                    (e.0, e.2) = (stood, what.clone());
                }
            }
        }
    };
    for k in 0..48 {
        // Nobody; the sponge is held at its cheek; they rub its chin, its cheek, the top of its head, or here and there.
        let (how, i) = (k % 6, k / 6 % 4);
        let (end, slip) = (["skirt", "fluff", "tower", "double"][i], ["sinks", "splash", "spare"][(k / 3 + how) % 3]);
        let (times, tired) = ([0, 3][(how + k / 24) % 2], (i + k / 24) % 2 == 1);
        let mut l = plays(&format!("{end}+{}+{slip}", if times == 0 { "flies" } else { "stays" }), times, i as u32 + times);
        l.p.rng = Rng::new(k as u64);
        for _ in 0..if tired { 2 } else { 0 } {
            l.p.mood.care(Care::Play(8.0), l.now);
        }
        let all = reads(&mut l, |l, t| {
            if how == 0 || t < READY || l.p.together().is_none() {
                return;
            }
            let place = [CHIN, vec2(0.72, 1.15), CHIN, CHEEK, CROWN, [CHIN, CROWN, CHEEK][(t / 2.3) as usize % 3]][how];
            let t = t as f32;
            to(l, place + if how == 1 { Vec2::ZERO } else { vec2(0.40 * (t * 2.0 * std::f32::consts::TAU).sin(), 0.06 * (t * 5.0).sin()) });
        });
        looks(format!("{end} {slip} times {times} tired {tired} hand {how}"), all);
    }
    for way in ["bath.lid", "bath.hangs", "bath.washed"] {
        for (waits, first) in [(1, true), (1, false), (30, false)] {
            for knocks in [false, true] {
                for seed in 0..4 {
                    let mut l = afternoon();
                    l.p.rng = Rng::new(seed);
                    l.p.memory.knows = if first { 0 } else { u8::MAX };
                    l.p.memory.sulks = Sulks { waits, ..Sulks::default() };
                    l.p.play(by_name("balk", &format!("{way},bath")).unwrap(), 0.3);
                    if knocks && way == "bath.lid" {
                        until(&mut l, 2.0, "nobody is there", |l| told(l, "lid"));
                        secs(&mut l, 1.2);
                        press(&mut l, wood(1.6));
                    }
                    let all = reads(&mut l, |_, _| {});
                    looks(format!("{way} waits {waits} first {first} knocks {knocks} seed {seed}"), all);
                }
            }
        }
    }
    // They draw at it where the sponge has been, right before it has something else to say.
    for (end, says) in [("skirt", 2.62), ("tower", 2.2)] {
        for before in [0.1, 0.5, 1.0, 1.5] {
            let mut l = plays(&format!("{end}+stays+splash"), 3, 0);
            until(&mut l, 60.0, "the end begins", |l| l.p.memory.deeds[bath()].times > 3);
            secs(&mut l, says - before);
            l.p.frame();
            let at = on(&l, HOME + vec2(0.02, 0.29));
            l.p.pointer(Pointer::Down(at));
            for i in 0..24 {
                l.p.pointer(Pointer::Move(at + vec2(0.05 * i as f32, 0.0) * l.p.unit()));
                l.step(STEP);
            }
            l.p.pointer(Pointer::Up(at));
            let all = reads(&mut l, |_, _| {});
            looks(format!("{end} drawn at {before} s before that"), all);
        }
    }
    assert!(short.is_empty(), "stood there for less than a second: {short:#.2?}");
    // (All of its lines have been there, but for what it says when there is no bath, or only the day after; or while it is small: tests/tiny.rs.)
    assert_eq!(heard.len(), DEEDS[bath()].says.len() - 3, "{heard:?}");
}

/// Whatever is poked while it sits in there, and whatever it thinks of that: its head does not come down before the wall of the tub, where
/// it would be cut off at the brim. (In the dry tub, and in the water.)
#[test]
fn poked_in_the_tub_it_stays_in_the_tub() {
    let skin = |l: &mut Life| paint(l, vec2(-0.85, 0.04), vec2(0.85, 0.40), |r, g, b| r > 235 && g > 210 && b > 185);
    let places = [vec2(0.5, 1.05), vec2(0.0, 1.62), vec2(-0.1, 0.78)];
    for i in 0..24 {
        let (place, dry) = (places[i % 3], i % 2 == 0);
        let mut l = afternoon();
        l.p.rng = gaga_core::util::Rng::new(1 + i as u64);
        l.p.memory.deeds[bath()] = Past { times: if dry { 0 } else { 3 }, ..Past::default() };
        l.p.play(by_name("do", if dry { "bath,skirt+flies+splash" } else { "bath,skirt+stays+splash" }).unwrap(), 0.3);
        secs(&mut l, if dry { 4.6 } else { READY });
        // (With the sponge on the brim: that is a pinch.)
        let p = on(&l, place);
        l.p.frame();
        l.p.pointer(Pointer::Down(p));
        // (Held and drawn, or only tapped.)
        let (pull, long) = if i % 4 < 2 { (vec2(2.0, -0.6), 12) } else { (Vec2::ZERO, 4) };
        for k in 0..long {
            l.p.pointer(Pointer::Move(p + pull * k as f32));
            l.step(STEP);
        }
        l.p.pointer(Pointer::Up(p + pull * long as f32));
        let (mut most, mut flat) = (0.0f32, 1.0f32);
        for step in 0..150 {
            l.step(STEP);
            flat = flat.min(l.p.pose().squash);
            if step % 12 == 0 {
                most = most.max(skin(&mut l));
            }
        }
        assert!(most < 0.006 && flat > 0.7, "poke {i} at {place}: {most} square units of duck before the tub, and it was {flat} high");
    }
}

/// The window gets small while it sits in there: its cross is on the picture all the same, all of it.
#[test]
fn its_cross_is_there_in_a_small_window() {
    let (w, h) = (420.0, 500.0);
    for (x, scale) in [(70.0, 1.0), (350.0, 1.0), (380.0, 1.25)] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        secs(&mut l, READY);
        l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h, scale }];
        l.p.spot = vec2(x, 440.0);
        l.p.come_home();
        for i in 0..20 {
            to(&mut l, vec2(0.02 * i as f32, 1.2));
            secs(&mut l, 0.1);
            let at = l.p.cross().expect("no cross");
            let r = 16.0 * scale;
            assert!(at.x > r && at.x < w - r && at.y > r && at.y < h - r, "after {} s it is at {at}, and the duck at {}", 0.1 * (i + 1) as f32, l.p.spot);
        }
    }
}

/// The bubble on its tuft is burst: it has noticed. It looks up there, and then at whoever that was.
#[test]
fn it_notices_that_its_bubble_is_gone() {
    let mut l = afternoon();
    until(&mut l, 20.0, "it has said hello", |l| l.p.words().is_none() && l.p.doing() == "idle");
    l.p.memory.mark = Some((bath(), l.now.unix + 1000.0));
    secs(&mut l, 1.0);
    let there = top(&mut l, 0.5);
    let at = on(&l, vec2(0.07, there - 0.07));
    l.p.pointer(Pointer::Down(at));
    l.p.pointer(Pointer::Up(at));
    secs(&mut l, 0.35);
    let up = l.p.pose().face.look[1];
    secs(&mut l, 0.80);
    let after = l.p.pose().face.look[1];
    assert!(up > 0.7 && after < 0.4, "it looked {up} up, and then {after}");
}

/// Nobody touches it. The sponge shows three times what is to be done, and each time in another way: at its chin; in its beak; and then it
/// hops towards whoever sits there.
#[test]
fn the_sponge_has_three_ways_to_ask() {
    let mut l = plays("skirt+stays+splash", 0, 0);
    l.p.memory.deeds[bath()] = Past::default();
    let (mut beak, mut chin, mut out) = (0.0f32, 0.0f32, 0.0f32);
    until(&mut l, 14.0, "it can be rubbed", |l| sponge(l, HOME) > 0.02);
    let start = l.now.unix;
    let mut when = [0.0; 3];
    while l.now.unix - start < 12.0 {
        secs(&mut l, 0.05);
        let t = l.now.unix - start;
        let [b, c, o] = [vec2(0.0, 1.18), vec2(0.0, 0.80), vec2(1.12, 0.78)].map(|at| sponge(&mut l, at));
        for (now, most, w) in [(b, &mut beak, 0), (c, &mut chin, 1), (o, &mut out, 2)] {
            if now > *most {
                (*most, when[w]) = (now, t);
            }
        }
    }
    assert!(beak > 0.02 && chin > 0.02 && out > 0.02, "at its beak {beak}, at its chin {chin}, away from it {out}");
    assert!(when[0] > 5.0 && when[2] > when[0] + 2.0, "at its beak after {} s, away from it after {} s", when[0], when[2]);
}

/// Whoever presses on the sponge has the sponge, whatever the duck is doing just then: it sits there, goes under, dives, or takes the sponge
/// for itself. They draw that far away, and it is never the duck that is lifted out of its bath.
#[test]
fn who_takes_the_sponge_does_not_lift_the_duck() {
    for (with, times, means, idle) in [("skirt+stays+sinks", 3, Means::Desk, false), ("skirt+stays+sinks", 3, Means::Touch, false), ("tower+stays+sinks", 0, Means::Desk, false), ("skirt+stays+splash", 3, Means::Desk, true)] {
        let (mut taken, mut under) = (0, 0);
        for late in 0..13 {
            let mut l = plays(with, times, 0);
            l.p.means = means;
            // (They come late: it has rubbed itself on the sponge before.)
            secs(&mut l, if idle { 11.0 } else { READY } + 0.1 * late as f64);
            for _ in 0..30 {
                if l.p.together().is_none() {
                    break;
                }
                if sponge(&mut l, HOME) > 0.05 {
                    taken += 1;
                    under += (top(&mut l, 0.35) < 1.3) as u32;
                    let press = on(&l, HOME);
                    l.p.pointer(Pointer::Move(press));
                    l.p.pointer(Pointer::Down(press));
                    assert!(!l.p.pinched(), "{with}, {times}, {late}: fingers have the duck, and not the sponge; {:?}", l.said);
                    for i in 1..=14 {
                        to(&mut l, HOME + vec2(-1.3, 0.75) * i as f32 / 14.0);
                        l.step(STEP);
                        assert_ne!(l.p.doing(), "carry", "{with}, {times}, {late}: {:?}", l.said);
                    }
                    let lets = on(&l, HOME + vec2(-1.3, 0.75));
                    l.p.pointer(Pointer::Up(lets));
                    l.step(STEP);
                    l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
                }
                secs(&mut l, 1.0);
            }
        }
        assert!(taken > 40 && (idle || under > 3), "{with}, {times}: only {taken} times, {under} of them while it was under water");
    }
}

/// But fingers that take the duck itself still lift it out of there.
#[test]
fn who_takes_the_duck_lifts_it_out() {
    let mut l = plays("skirt+stays+splash", 3, 0);
    secs(&mut l, READY);
    l.p.frame();
    let cheek = on(&l, vec2(-0.45, 1.05));
    l.p.pointer(Pointer::Down(cheek));
    assert!(l.p.pinched());
    for i in 1..=14 {
        l.p.pointer(Pointer::Move(cheek + vec2(-15.0, -12.0) * i as f32));
        l.step(STEP);
    }
    assert_eq!(l.p.doing(), "carry");
}

/// Whatever they draw at while it sits in there, wherever to and as far as that goes: what comes out over the brim lies on that. Nothing
/// of the duck is seen on the front of the wood, or below the brim beside it: no toes, no belly.
#[test]
fn what_is_drawn_out_of_the_tub_lies_on_its_brim() {
    // (The brim is round, and as thick as that.)
    let (low, high) = (vec2(-1.5, 0.04), vec2(1.5, 0.37));
    let skin = |l: &mut Life| paint(l, low, high, |r, g, b| r > 235 && g > 200 && b > 170 && r > b + 6);
    for (what, place) in [("cheek", vec2(-0.52, 1.05)), ("cheek", vec2(0.52, 1.05)), ("belly", vec2(0.0, 0.72)), ("beak", vec2(0.0, 1.02)), ("head", vec2(0.1, 1.55)), ("wing", vec2(-1.08, 0.80)), ("wing", vec2(1.08, 0.80)), ("flank", vec2(-0.78, 0.66))] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        secs(&mut l, READY);
        for i in 0..8 {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0);
            l.p.frame();
            let press = on(&l, place);
            l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
            l.p.pointer(Pointer::Down(press));
            let mut most = [0.0f32; 2];
            for k in 0..60 {
                // (As far as it goes without lifting the duck out of there; then it is held, and then let go.)
                let far = 0.88 * (k as f32 / 12.0).min(1.0);
                if k < 28 {
                    let p = press + vec2(way.x, -way.y) * far * l.p.unit();
                    l.p.pointer(Pointer::Move(p));
                } else if k == 28 {
                    l.p.pointer(Pointer::Up(press + vec2(way.x, -way.y) * far * l.p.unit()));
                    l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
                }
                l.step(STEP);
                if k % 8 == 7 {
                    most = [most[0].max(skin(&mut l)), most[1].max(orange(&mut l, low, high))];
                }
            }
            assert!(l.p.doing() != "carry", "{what} at {place}, {way:.1}: it was lifted");
            // (A crumb or two may fall down there.)
            assert!(most[0] < 0.006 && most[1] < 0.006, "{what} at {place}, drawn {way:.1}: {} square units of skin and {} of beak or toes below the brim", most[0], most[1]);
            secs(&mut l, 0.3);
        }
    }
}

/// The sponge sits on the brim, and they draw at the duck, here and there, wherever to and as far as that goes: its flesh swells behind the
/// wood and the sponge, and bites nothing off that. (When their hand comes by there, the sponge goes along with that: so it is looked for
/// everywhere.)
#[test]
fn whatever_they_draw_at_its_sponge_stays_whole() {
    let yellow = |l: &mut Life| paint(l, vec2(-1.5, 0.1), vec2(1.5, 2.2), |r, g, b| r > 225 && g > 178 && b < 150);
    for (what, place) in [("flank", vec2(-0.60, 0.72)), ("flank", vec2(0.62, 0.98)), ("belly", vec2(-0.20, 0.70)), ("cheek", vec2(-0.52, 1.05)), ("cheek", vec2(0.52, 1.05)), ("beak", vec2(0.0, 1.02)), ("wing", vec2(-1.08, 0.80)), ("wing", vec2(1.08, 0.80))] {
        let mut l = plays("skirt+stays+splash", 3, 0);
        secs(&mut l, READY + 0.6);
        let whole = yellow(&mut l);
        assert!(whole > 0.06, "there is no sponge on the brim: {whole}");
        for i in 0..8 {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0);
            l.p.frame();
            let press = on(&l, place);
            l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
            l.p.pointer(Pointer::Down(press));
            for k in 1..=26 {
                let far = 0.80 * (k as f32 / 12.0).min(1.0);
                l.p.pointer(Pointer::Move(press + vec2(way.x, -way.y) * far * l.p.unit()));
                l.step(STEP);
            }
            let left = yellow(&mut l) / whole;
            l.p.pointer(Pointer::Up(press));
            l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
            secs(&mut l, 0.5);
            assert!(l.p.doing() != "carry", "{what} at {place}, {way:.1}: it was lifted");
            // (It trembles, and makes half a step now and then: that looks a little smaller.)
            assert!(left > 0.88, "{what} at {place}, drawn {way:.1}: only {left:.2} of the sponge is left");
        }
    }
}

/// The pixels of a face that somebody has drawn on it, there on the stage where they are seen: the same picture is there twice, and only the first
/// of the two has that face.
fn drawn(both: &mut [Life; 2]) -> Vec<Vec2> {
    let (u, spot) = (both[0].p.unit(), both[0].p.spot);
    let [(a, wide, drawn), (b, other, bare)] = both.each_mut().map(|l| {
        let f = l.p.frame();
        (vec2(f.x as f32, f.y as f32), f.body.w, f.body.px.to_vec())
    });
    let mut all = vec![];
    for (i, p) in drawn.iter().enumerate() {
        let on = a + vec2((i % wide) as f32, (i / wide) as f32);
        let (x, y) = ((on.x - b.x) as usize, (on.y - b.y) as usize);
        // (Beyond the edge of the other picture there is nothing.)
        let q = if on.x >= b.x && on.y >= b.y && x < other { bare.get(y * other + x).copied().unwrap_or_default() } else { [0; 4] };
        if p[3] > 120 && (0..4).any(|c| p[c].abs_diff(q[c]) > 40) {
            all.push((on - spot) / u * vec2(1.0, -1.0));
        }
    }
    all
}

/// Two of them in the tub, as people see them on a screen like that; and somebody has drawn a face on the belly of the first one.
fn twins(scale: f32) -> [Life; 2] {
    let belly = DEEDS.iter().position(|d| d.name == "belly").unwrap();
    [true, false].map(|face| {
        let mut l = afternoon();
        l.p.areas = vec![Area { w: 1920.0 * scale, h: 1040.0 * scale, scale, ..common::DESK }];
        l.p.spot *= scale;
        l.p.home = l.p.spot;
        l.p.memory.skin = face.then_some((belly, l.now.unix + 1200.0));
        l.p.memory.deeds[bath()] = Past { times: 3, ..Past::default() };
        secs(&mut l, 1.0);
        l.p.play(by_name("do", "bath,skirt+stays+sinks").unwrap(), 0.3);
        secs(&mut l, READY);
        l
    })
}

/// Somebody has drawn a face on its belly. That goes under with the duck: nothing of its lines is ever seen on the front of the tub, or on the
/// desktop below, whether they hold the sponge all the time or nobody is there; and what is above the brim is seen.
#[test]
fn what_is_drawn_on_it_goes_under_with_it() {
    for (scale, held) in [(1.0, false), (1.0, true), (2.0, false), (2.0, true)] {
        let mut both = twins(scale).map(|mut l| {
            if held {
                l.p.frame();
                l.p.pointer(Pointer::Down(on(&l, HOME)));
                assert!(!l.p.pinched(), "that is the sponge");
            }
            l
        });
        let (mut lost, mut seen, mut deep) = (vec![], 0, 0);
        for n in 0..3000 {
            for l in &mut both {
                if held {
                    to(l, HOME + vec2(-0.2, 0.1) + 0.05 * Vec2::from_angle(n as f32 * 0.1));
                }
                // (The same drops fall in both.)
                l.p.rng = Rng::new(n);
                l.step(STEP);
            }
            // (It leaps out of there.)
            if both[0].p.pose().at.y > 0.3 {
                break;
            }
            let under = both[0].p.pose().at.y < -0.8;
            if n % if under { 5 } else { 20 } == 0 {
                let all = drawn(&mut both);
                let low = all.iter().filter(|p| p.y <= 0.40).count();
                seen += all.len() - low;
                deep += under as u32;
                if low > 0 {
                    lost.push((n as f32 / 60.0, low));
                }
            }
        }
        assert!(lost.is_empty(), "{scale}, held: {held}: pixels of it that nobody should see (after so many seconds): {lost:?}");
        assert!(seen > 1000 && deep > 5, "{scale}, held: {held}: {seen} pixels of it above the brim; {deep} looks at it under water");
    }
}

/// It comes up out of the water, and the face on its belly has held its breath as well: that still has its eyes shut when the duck looks round
/// already, and opens them half a second later. (While the duck only sits in its tub they are above the water, and as they always are.)
#[test]
fn what_is_drawn_on_it_holds_its_breath() {
    let mut both = twins(2.0);
    // How wide its left eye is (duck units; shut it is a line, and longer than the dot is wide): before it dives, right after that, and later.
    let (mut deep, mut eyes) = (None, [vec![], vec![], vec![]]);
    for n in 0..3000 {
        for l in &mut both {
            l.p.rng = Rng::new(n);
            l.step(STEP);
        }
        let y = both[0].p.pose().at.y;
        if y > 0.3 {
            break;
        }
        deep = if y < -0.8 { Some(n) } else { deep };
        // (There is a picture for every step of that.)
        if y < -0.1 {
            both[0].p.frame();
        }
        let k = match deep.map(|d| n - d) {
            None => 0,
            Some(27..=40) => 1,
            Some(57..=80) => 2,
            _ => continue,
        };
        if n % [15, 3, 3][k] == 0 {
            let all: Vec<Vec2> = drawn(&mut both).into_iter().filter(|p| (0.40..0.75).contains(&p.y) && (0.1..0.35).contains(&p.x)).collect();
            let [left, right] = all.iter().fold([9.0f32, 0.0], |[l, r], p| [l.min(p.x), r.max(p.x)]);
            eyes[k].extend((all.len() > 80).then_some(right - left));
        }
    }
    let shut = |k: usize| eyes[k].iter().filter(|e| **e > 0.112).count() as f32 / eyes[k].len() as f32;
    assert!(eyes.iter().all(|e| e.len() > 3) && shut(0) < 0.3 && shut(1) == 1.0 && shut(2) == 0.0, "{eyes:.3?}");
}

/// It wears its tub, and people draw at what is in there: that swells behind the wood, and does not come out through it.
#[test]
fn whatever_they_draw_at_it_its_skirt_stays_whole() {
    // (Feet are more yellow, and the lines around it all are thin.)
    let wood = |l: &mut Life| paint(l, vec2(-1.3, 0.0), vec2(1.4, 0.95), |r, g, b| r > 150 && (55..115).contains(&(r - b)) && (22..70).contains(&(r - g)));
    for place in [vec2(0.64, 0.84), vec2(0.0, 0.75)] {
        for way in [vec2(1.1, 0.2), vec2(0.8, -0.24), vec2(-0.4, -0.4)] {
            let mut l = plays("skirt+stays+splash", 3, 0);
            until(&mut l, 60.0, "the end begins", |l| l.p.memory.deeds[bath()].times > 3);
            secs(&mut l, 2.7);
            let whole = wood(&mut l);
            assert!(whole > 0.5, "it wears no tub: {whole}");
            l.p.frame();
            let press = on(&l, place);
            l.p.pointer(Pointer::Down(press));
            assert!(l.p.pinched(), "nothing to hold at {place}");
            for i in 0..36 {
                l.p.pointer(Pointer::Move(press + vec2(way.x, -way.y) * (i as f32 / 18.0).min(1.0) * l.p.unit()));
                l.step(STEP);
                if i % 6 == 5 && l.p.doing() == "bath" {
                    let left = wood(&mut l) / whole;
                    assert!(left > 0.85, "drawn {way:.1} at {place}, picture {i}: {left:.2} of its tub is left");
                }
            }
        }
    }
}

/// Somebody pulls it out of its tub, out of its skirt, out of its boat, and be it down: the tub stays behind, and all of the duck comes along.
/// Nothing of it is missing there where the tub has been, or below that, to be back all at once when that is gone.
#[test]
fn it_comes_out_of_its_tub_in_one_piece() {
    // (Foam is not so yellow, and wood is more so.)
    let skin = |l: &mut Life| paint(l, vec2(-2.4, -1.2), vec2(2.4, 3.0), |r, g, b| r > 215 && g > 185 && b > 150 && (4..70).contains(&(r - b)));
    for (what, begins, soon) in [("tub", 9.0, 25.0), ("skirt", 2.7, 25.0), ("boat", 5.0, 7.0)] {
        for (place, way) in [(vec2(0.0, 1.0), vec2(0.6, -1.4)), (vec2(0.0, 1.0), vec2(-0.3, -1.2)), (vec2(0.5, 1.0), vec2(2.1, -0.5)), (vec2(-0.5, 1.0), vec2(-2.1, -0.7)), (vec2(0.0, 1.3), vec2(0.0, 1.7))] {
            let mut l = plays("skirt+stays+splash", 3, 0);
            match what {
                "boat" => l.p.play(by_name("do", "bath/alone").unwrap(), 0.3),
                "skirt" => _ = until(&mut l, 60.0, "the end begins", |l| l.p.memory.deeds[bath()].times > 3),
                _ => {}
            }
            secs(&mut l, begins);
            l.p.frame();
            let press = on(&l, place);
            l.p.pointer(Pointer::Down(press));
            let mut seen = vec![];
            for i in 1..75 {
                l.p.pointer(Pointer::Move(press + vec2(way.x, -way.y) * (i as f32 / soon).min(1.0) * l.p.unit()));
                l.step(STEP);
                if l.p.doing() == "carry" {
                    seen.push(skin(&mut l));
                }
            }
            let whole = seen[seen.len() - 12..].iter().sum::<f32>() / 12.0;
            let seen: Vec<f32> = seen.iter().take(24).map(|s| s / whole).collect();
            let leaps = seen.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
            // (For the first 0.2 s the tub is still around it. Thrown up it is small for a moment.)
            assert!(leaps < 0.22 && seen[12..].iter().all(|s| *s > 0.72), "out of its {what}, from {place} by {way:.1}, so much of it is seen: {seen:.2?}");
        }
    }
}

/// The sponge has gone home, and their hand is still there where that has been, and draws. That does not lift the duck out of its bath, and
/// how it ends is not lost: it holds on to its tub, says something about that, once, and when they let go it ends as it always does. Only
/// from twice as far does it come along; and from anywhere else at once.
#[test]
fn a_hand_that_looks_for_the_sponge_does_not_end_the_bath() {
    // (How it ends; so long after the sponge has gone they press there; and how often it talks about that: not where it is out of its tub by
    // then, and not when it has only just said something. A little above the brim: whoever takes the wood moves all of the scene.)
    let there = HOME + vec2(0.02, 0.29);
    for (how, after, means, talks) in [("skirt", 0.75, Means::Desk, 1), ("skirt", 0.75, Means::Touch, 1), ("skirt", 1.6, Means::Desk, 1), ("tower", 0.8, Means::Desk, 1), ("tower", 2.0, Means::Touch, 0), ("fluff", 1.0, Means::Desk, 0), ("double", 0.9, Means::Desk, 0), ("skirt", 5.0, Means::Desk, 0), ("fluff", 4.0, Means::Touch, 0)] {
        for (way, far) in [(vec2(1.0, 0.1), 1.5), (vec2(0.2, 1.0), 1.5), (vec2(-0.8, 0.6), 1.5), (vec2(1.0, 0.1), 2.3)] {
            let mut l = plays(&format!("{how}+stays+splash"), 3, 0);
            l.p.means = means;
            let times = l.p.memory.deeds[bath()].times;
            until(&mut l, 60.0, "the end begins", |l| l.p.memory.deeds[bath()].times > times);
            secs(&mut l, after);
            l.p.frame();
            let press = on(&l, there);
            l.p.pointer(Pointer::Move(press));
            l.p.pointer(Pointer::Down(press));
            assert!(l.p.pinched(), "{how}, {after} s: nothing to hold there");
            let mut lifted = false;
            for i in 0..75 {
                let k = far * (i as f32 / 20.0).min(1.0);
                l.p.pointer(Pointer::Move(press + vec2(way.x, -way.y) * k * l.p.unit()));
                l.step(STEP);
                lifted |= l.p.doing() == "carry";
                assert!(!lifted || k > 1.7, "{how}, {after} s after the sponge has gone, drawn {k} units {way}: it was lifted; {:?}", l.said);
            }
            assert_eq!(lifted, far > 2.0, "{how}, {after} s, {far} units {way}");
            if lifted {
                continue;
            }
            l.p.pointer(Pointer::Up(press + vec2(way.x, -way.y) * far * l.p.unit()));
            l.p.pointer(Pointer::Move(on(&l, vec2(2.7, 0.5))));
            let off = DEEDS[bath()].says.iter().find(|s| s.0 == "bath.off").unwrap().1;
            let words = |l: &Life| l.said.iter().filter(|w| off.contains(&w.1.as_str())).count();
            assert_eq!(words(&l), talks, "{how}, {after} s: {:?}", l.said);
            let said = l.said.last().unwrap().0;
            until(&mut l, 12.0, "its last word", |l| told(l, how) && l.p.together().is_none());
            assert_eq!(words(&l), talks);
            // (There is time to read that.)
            let next = l.said.iter().find(|w| w.0 > said).map_or(9.0, |w| w.0 - said);
            assert!(next > 1.7, "{how}, {after} s: it stood there for {next:.1} s only: {:?}", l.said);
        }
    }
    // From its head it comes along as it always does.
    let mut l = plays("tower+stays+splash", 3, 0);
    until(&mut l, 60.0, "the end begins", |l| l.p.memory.deeds[bath()].times > 3);
    secs(&mut l, 1.6);
    l.p.frame();
    let press = on(&l, vec2(-0.3, 1.75));
    l.p.pointer(Pointer::Down(press));
    for i in 0..20 {
        l.p.pointer(Pointer::Move(press + vec2(-1.2, -0.3) * i as f32 / 19.0 * l.p.unit()));
        l.step(STEP);
    }
    assert_eq!(l.p.doing(), "carry");
}
