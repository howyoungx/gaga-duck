//! People draw on its belly, and that speaks: the line is where their hand is, everything they draw can open its mouth, the two of them
//! take turns, and nothing of what was drawn is ever written down.
mod common;
use common::{at, clock, sane, Life};
use gaga_core::acts::by_name;
use gaga_core::acts::together::DEEDS;
use gaga_core::glam::{vec2, Vec2};
use gaga_core::menu::id;
use gaga_core::pet::{Area, Means, Pointer};
use gaga_core::synth::{Cue, Sound};

const STEP: f64 = 1.0 / 60.0;
/// By then it has come nearer, and everybody has seen where a mouth is missing.
const READY: f64 = 3.1;

fn deed() -> usize {
    DEEDS.iter().position(|d| d.name == "belly").unwrap()
}
/// What it may say there: line by line.
fn says(occasion: &str) -> &'static [&'static str] {
    DEEDS[deed()].says.iter().find(|s| s.0 == format!("belly.{occasion}")).unwrap_or_else(|| panic!("nothing for {occasion}")).1
}
/// Which occasion of its own that sentence is for, and which line of that.
fn about(words: &str) -> Option<(&'static str, usize)> {
    DEEDS[deed()].says.iter().find_map(|s| Some((&s.0["belly.".len()..], s.1.iter().position(|w| *w == words)?)))
}

/// It has begun. `with`: how it ends, and what comes in between, by name.
fn begins(with: &str) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(70.0);
    l.go(12.0);
    begins_here(&mut l, with);
    l
}
fn begins_here(l: &mut Life, with: &str) {
    l.p.play(by_name("do", &format!("belly,{with}")).unwrap(), 0.3);
    l.forget();
}
/// As on a screen: after the step there is a picture. (Where a hand draws or presses is looked up in the last one. When nobody does that
/// there are none here: they take most of the time.)
fn step(l: &mut Life) {
    l.step(STEP);
    l.p.frame();
}
fn until(l: &mut Life, most: f64, mut is: impl FnMut(&mut Life) -> bool) -> f64 {
    let start = l.now.unix;
    while !is(l) {
        assert!(l.now.unix - start < most, "waited {most} s in vain: {:?}", l.said);
        l.step(STEP);
    }
    l.now.unix - start
}
fn goes(l: &mut Life, secs: f64) {
    for _ in 0..(secs / STEP).round() as usize {
        l.step(STEP);
    }
}
/// A place on the stage (duck units from its feet, up), on the screen.
fn on(l: &Life, p: Vec2) -> Vec2 {
    l.p.spot + vec2(p.x, -p.y) * l.p.unit()
}
/// A hand draws this in so many seconds: once around in every picture, and `each` is called after that.
fn draws(l: &mut Life, path: &dyn Fn(f32) -> Vec2, secs: f64, mut each: impl FnMut(&mut Life, f32)) {
    l.p.frame();
    let to = on(l, path(0.0));
    l.p.pointer(Pointer::Down(to));
    let n = (secs / STEP).round().max(1.0) as usize;
    for i in 1..=n {
        let k = i as f32 / n as f32;
        let to = on(l, path(k));
        l.p.pointer(Pointer::Move(to));
        step(l);
        each(l, k);
    }
    let to = on(l, path(1.0));
    l.p.pointer(Pointer::Up(to));
    step(l);
}
/// Along these corners, as evenly as a hand goes. They are places on the belly of a duck of the usual size: where that is now, as near and
/// as far to the side as it stands.
fn along(l: &Life, corners: &'static [[f32; 2]]) -> impl Fn(f32) -> Vec2 {
    let (g, x) = (l.p.pose().size, l.p.pose().at.x);
    move |k| {
        let far = k * (corners.len() - 1) as f32;
        let i = (far as usize).min(corners.len() - 2);
        Vec2::from(corners[i]).lerp(Vec2::from(corners[i + 1]), far - i as f32) * g + vec2(x, 0.0)
    }
}
const SMILE: &[[f32; 2]] = &[[-0.21, 0.35], [-0.08, 0.25], [0.07, 0.25], [0.21, 0.35]];
const FISH: &[[f32; 2]] = &[[-0.24, 0.32], [-0.08, 0.41], [0.08, 0.35], [0.22, 0.43], [0.22, 0.22], [0.08, 0.32], [-0.08, 0.21], [-0.24, 0.32]];
const RING: &[[f32; 2]] = &[[0.0, 0.41], [-0.12, 0.36], [-0.14, 0.26], [0.0, 0.19], [0.14, 0.26], [0.12, 0.36], [0.0, 0.41]];
/// The letter H, stroke by stroke.
const LETTER: [&[[f32; 2]]; 3] = [&[[-0.14, 0.45], [-0.14, 0.19]], &[[0.14, 0.45], [0.14, 0.19]], &[[-0.14, 0.32], [0.14, 0.32]]];

/// Two of them are no mouth.
const DASHES: [&[[f32; 2]]; 2] = [&[[-0.06, 0.40], [-0.01, 0.41]], &[[0.07, 0.38], [0.12, 0.39]]];

/// Is that ink? And is that what is seen in an open mouth?
fn ink(p: [u8; 4]) -> bool {
    p[3] > 200 && (75..145).contains(&p[0]) && p[1] < 112 && p[2] < 90 && p[0] > p[1] + 18
}
fn throat(p: [u8; 4]) -> bool {
    p[3] > 200 && (145..205).contains(&p[0]) && (70..125).contains(&p[1]) && (55..110).contains(&p[2]) && p[0] as i32 - p[1] as i32 > 55
}
/// The pixels of the duck between these two corners of the stage that are like that, from its feet, in duck units.
fn those(l: &mut Life, lo: Vec2, hi: Vec2, is: fn([u8; 4]) -> bool) -> Vec<Vec2> {
    let (u, feet) = (l.p.unit(), l.p.spot);
    let f = l.p.frame();
    let mut all = Vec::new();
    for (i, p) in f.body.px.iter().enumerate() {
        let at = vec2((f.x + (i % f.body.w) as i32) as f32 + 0.5 - feet.x, feet.y - (f.y + (i / f.body.w) as i32) as f32 - 0.5) / u;
        if at.cmpge(lo).all() && at.cmple(hi).all() && is([p[0], p[1], p[2], p[3]]) {
            all.push(at);
        }
    }
    all
}
/// Below the two eyes it has got from the crayon, and between its wings: there people have drawn.
fn drawn(l: &mut Life) -> Vec<Vec2> {
    let g = l.p.pose().size;
    let x = l.p.pose().at.x;
    those(l, vec2(x - 0.45 * g, 0.08 * g), vec2(x + 0.45 * g, 0.53 * g), ink)
}
fn high(all: &[Vec2]) -> f32 {
    all.iter().map(|p| p.y).fold(f32::MIN, f32::max) - all.iter().map(|p| p.y).fold(f32::MAX, f32::min)
}

/// The line is there in the same picture, exactly at their fingertip, and in one piece, however quickly they draw; twenty strokes, and it
/// is still so. The skin keeps still under the crayon, though all the rest of it trembles.
#[test]
fn the_line_is_where_the_hand_is() {
    let mut l = begins("hush");
    goes(&mut l, READY);
    let (g, px) = (l.p.pose().size, 1.0 / l.p.unit());
    let mut last = 0.0;
    for i in 0..20 {
        let y = (0.20 + 0.0135 * i as f32) * g;
        let path = move |k: f32| vec2((k - 0.5) * 0.9 * if i % 2 == 0 { 1.0 } else { -1.0 }, y + 0.05 * (k * 9.0).sin());
        // (A stroke of 100 pixels in a tenth of a second. Few hands are quicker.)
        let mut far = 0.0f32;
        draws(&mut l, &path, 0.12, |l, k| {
            // (The crayon itself is over the end of the line.)
            let to = path(k);
            let near = those(l, to - 0.16, to + 0.16, ink);
            far = far.max(near.iter().map(|p| p.distance(to)).fold(f32::MAX, f32::min));
        });
        assert!(far < 7.0 * px, "stroke {i}: the line is {} pixels behind the hand", far / px);
        goes(&mut l, 0.05);
        let all = those(&mut l, vec2(-0.6, 0.1), vec2(0.6, 1.0), ink);
        let gaps = (0..=90).filter(|n| !all.iter().any(|p| p.distance(path(*n as f32 / 90.0)) < 3.5 * px)).count();
        // (Where the crayon stands nobody sees the line.)
        assert!(gaps <= 9, "stroke {i}: {gaps} of 90 places along it are bare");
        last = l.now.unix;
    }
    assert!(l.p.together() == Some(deed()) && l.now.unix - last < 1.0);
}

/// A smile, a fish, a ring, a letter: as soon as its belly speaks that moves, and its own beak is shut meanwhile. In a mouth one sees
/// something dark red; what has no mouth jumps.
#[test]
fn whatever_is_drawn_can_speak() {
    let all: [(&str, Vec<&'static [[f32; 2]]>); 4] = [("a smile", vec![SMILE]), ("a fish", vec![FISH]), ("a ring", vec![RING]), ("a letter", LETTER.to_vec())];
    for (what, strokes) in all {
        let mut l = begins("hush");
        goes(&mut l, READY);
        for s in &strokes {
            let path = along(&l, s);
            draws(&mut l, &path, 0.7, |_, _| {});
            goes(&mut l, 0.2);
        }
        until(&mut l, 6.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "sniffs")));
        goes(&mut l, 1.7);
        let (still, red) = (high(&drawn(&mut l)), those(&mut l, vec2(-0.5, 0.1), vec2(0.5, 0.7), throat).len());
        assert!(still > 0.05 && red < 12, "{what}: {still} {red}");
        until(&mut l, 3.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| ["first", "ring"].contains(&a.0))));
        let (mut most, mut reds, mut beak) = (0.0f32, 0, 0.0f32);
        for _ in 0..12 {
            goes(&mut l, 0.05);
            most = most.max(high(&drawn(&mut l)));
            reds = reds.max(those(&mut l, vec2(-0.5, 0.1), vec2(0.5, 0.7), throat).len());
            beak = beak.max(l.p.pose().beak);
        }
        // (Only the middle of a smile moves. What it says is heard from the red between its lips.)
        assert!(what == "a smile" || most > 1.1 * still && most > still + 0.05, "{what}: {still} high, and {most} when it speaks");
        assert!((reds > 120) == (what == "a smile"), "{what}: {reds} pixels of an open mouth");
        assert!(beak < 0.25, "{what}: its beak speaks, too: {beak}");
    }
}

/// Whoever only clicks has not drawn anything. All goes on as if nobody had come: the crayon shows where the mouth is missing, the duck says
/// that, and in the end it draws one itself.
#[test]
fn a_click_is_no_line() {
    let said = |clicks: usize| {
        let mut l = begins("hush");
        goes(&mut l, READY + 0.5);
        for i in 0..clicks {
            l.p.frame();
            let to = on(&l, along(&l, SMILE)(0.3 * i as f32));
            l.p.pointer(Pointer::Down(to));
            step(&mut l);
            l.p.pointer(Pointer::Up(to));
            goes(&mut l, 0.6);
        }
        until(&mut l, 60.0, |l| l.p.together().is_none());
        l.said.iter().filter_map(|w| about(&w.1)).map(|a| a.0).collect::<Vec<_>>()
    };
    let nobody = said(0);
    assert_eq!(nobody, ["ready", "nudge", "waited", "did"]);
    for clicks in [1, 3] {
        assert_eq!(said(clicks), nobody, "{clicks} clicks");
    }
}

/// But nobody is left alone with a dot: it looks down at that, and then at whoever has made it, and within a second and a half it has a word for
/// them.
#[test]
fn a_click_is_answered_at_once() {
    for k in [0.0, 0.5, 1.0] {
        let mut l = begins("hush");
        goes(&mut l, READY + 0.5);
        l.p.frame();
        let to = on(&l, along(&l, SMILE)(k));
        l.p.pointer(Pointer::Down(to));
        step(&mut l);
        l.p.pointer(Pointer::Up(to));
        let mut down = 0;
        until(&mut l, 1.5, |l| {
            down += u32::from(l.p.pose().face.look[1] < -0.6);
            l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "nudge"))
        });
        goes(&mut l, 0.5);
        let look = l.p.pose().face.look;
        assert!(down > 20 && look[0].abs() < 0.2 && look[1].abs() < 0.2, "{k}: it looks down in {down} pictures, and then to {look:?}");
    }
}

/// The crayon has got into its face: it minds that, once, and holds still all the same. Of what is drawn on its belly it says nothing.
#[test]
fn its_face_is_its_face() {
    const CHEEK: &[[f32; 2]] = &[[0.05, 0.40], [0.34, 1.10], [0.24, 1.20]];
    let mut l = begins("hush");
    goes(&mut l, READY);
    let minds = |l: &Life| l.said.iter().filter(|w| about(&w.1).is_some_and(|a| a.0 == "face")).count();
    let path = along(&l, SMILE);
    draws(&mut l, &path, 0.5, |_, _| {});
    assert_eq!(minds(&l), 0);
    for i in 0..2 {
        let path = along(&l, CHEEK);
        draws(&mut l, &path, 0.7, |_, _| {});
        assert!(minds(&l) == 1 && l.p.together() == Some(deed()), "stroke {i}: {:?}", l.said);
        goes(&mut l, 0.2);
    }
    // (And all of it goes on from there as it always does.)
    until(&mut l, 8.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "first")));
}

/// In the middle of a stroke something cuts in: Esc, which presses the cross wherever the pointer is; another window; the menu. Nobody has ended
/// that stroke. Nothing of it stays, least of all a line to where the pointer was by then; and what was drawn before that does.
#[test]
fn a_stroke_cut_short_leaves_no_line() {
    for how in ["the cross", "another window", "a meal", "hide and seek"] {
        let mut l = begins("hush");
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.6, |_, _| {});
        goes(&mut l, 0.3);
        let path = along(&l, &[[-0.25, 0.46], [0.15, 0.46]]);
        l.p.frame();
        let to = on(&l, path(0.0));
        l.p.pointer(Pointer::Down(to));
        for i in 1..=15 {
            let to = on(&l, path(i as f32 / 15.0));
            l.p.pointer(Pointer::Move(to));
            step(&mut l);
        }
        let (g, x) = (l.p.pose().size, l.p.pose().at.x);
        let half = those(&mut l, vec2(x - 0.3 * g, 0.42 * g), vec2(x + 0.3 * g, 0.50 * g), ink).len();
        assert!(half > 60, "{how}: only {half} pixels of a stroke");
        if how == "another window" {
            let far = l.p.cross().unwrap();
            l.p.pointer(Pointer::Move(far));
            l.p.pointer(Pointer::Lost);
        } else {
            off(&mut l, how);
        }
        goes(&mut l, 0.5);
        // As it is on a duck that stands there: a smile, and nothing between that and the two eyes.
        (l.p.mood.set(50.0), l.p.memory.gift = None);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        goes(&mut l, 1.5);
        let all = those(&mut l, vec2(-0.6, 0.10), vec2(0.6, 0.50), ink);
        let top = all.iter().map(|p| p.y).fold(f32::MIN, f32::max);
        assert!(all.len() > 60 && top < 0.42, "{how}: {} pixels of ink, up to {top}", all.len());
    }
}

/// Two dashes are no mouth, and its belly has something to say: it swells, once, twice, and not a word comes out. Then there is a mouth, in the
/// same colour as all the rest, and its first word comes out of that.
#[test]
fn a_belly_without_a_mouth_gets_one() {
    let mut l = begins("hush");
    goes(&mut l, READY);
    for s in DASHES {
        let path = along(&l, s);
        draws(&mut l, &path, 0.15, |_, _| {});
        goes(&mut l, 0.3);
    }
    until(&mut l, 6.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "sniffs")));
    let (mut swells, mut was) = (0, 0.0);
    let took = until(&mut l, 6.0, |l| {
        let now = l.p.pose().breath;
        swells += usize::from(was < 4.0 && now >= 4.0);
        was = now;
        l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "first"))
    });
    assert!(swells == 3 && took < 4.5, "it swells {swells} times, in {took:.1} s");
    let mut reds = 0;
    for _ in 0..12 {
        goes(&mut l, 0.05);
        reds = reds.max(those(&mut l, vec2(-0.5, 0.1), vec2(0.5, 0.7), throat).len());
    }
    assert!(reds > 120, "{reds} pixels of an open mouth");
}

/// First it wonders who that was. Then it claims something, and its belly puts exactly that right: twice, and in the end comes the
/// biggest one, in two halves, for there are wings over it. No sentence takes away the one before.
#[test]
fn its_belly_puts_right_what_it_claims() {
    for seed in 0..6 {
        let mut l = begins("hush");
        // (Other sentences every time.)
        for _ in 0..seed {
            l.p.rng.next();
        }
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.8, |_, _| {});
        until(&mut l, 60.0, |l| l.p.together().is_none());
        let said: Vec<(f64, &str, usize)> = l.said.iter().filter_map(|w| about(&w.1).map(|a| (w.0, a.0, a.1))).collect();
        let names: Vec<&str> = said.iter().map(|s| s.1).collect();
        assert_eq!(names, ["ready", "sniffs", "first", "who", "me", "mouth", "truth", "mouth", "truth", "half", "rest", "blush", "done"], "{seed}: {:?}", l.said);
        for w in said.windows(2) {
            assert!(w[1].0 - w[0].0 > 1.95, "{seed}: only {:.2} s between {:?} and {:?}", w[1].0 - w[0].0, w[0], w[1]);
        }
        assert!(said[5].2 == said[6].2 && said[7].2 == said[8].2 && said[5].2 != said[7].2, "{seed}: {:?}", l.said);
        assert_eq!(said[9].2, said[10].2, "{seed}: these are not of one sentence: {:?}", l.said);
    }
    // Nobody has come: it draws a mouth itself, and that is about nothing else.
    let mut l = begins("hush");
    until(&mut l, 60.0, |l| l.p.together().is_none());
    let said: Vec<_> = l.said.iter().filter_map(|w| about(&w.1)).collect();
    assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), ["ready", "nudge", "waited", "did"], "{:?}", l.said);
    assert_eq!(said[2].1, said[3].1);
}

/// What it claims and what its belly knows about that belong together line by line: there are as many of the one as of the other. While
/// the face is there it has more than a dozen things to say to everything.
#[test]
fn it_never_runs_out_of_the_truth() {
    assert_eq!(says("mouth").len(), says("truth").len());
    assert_eq!(says("waited").len(), says("did").len());
    for occasion in ["touched", "sassed", "fed"] {
        assert!(says(occasion).len() >= 13, "{occasion}: {}", says(occasion).len());
    }
}

/// It has just eaten: its belly is round before anybody has blown that up.
fn full(with: &str) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(60.0);
    l.go(12.0);
    l.p.command(id::EAT);
    l.go(25.0);
    begins_here(&mut l, with);
    l
}

/// It throws both wings over it, and the mouth is still there between them: for seconds everybody can see that. Then it gets out on the
/// left with one half of a sentence, and, when they are there, on the right with the other one.
#[test]
fn its_wings_are_too_short() {
    for (touch, meal) in [(false, false), (true, false), (false, true)] {
        let mut l = if touch { phone(390.0) } else if meal { full("hush") } else { begins("hush") };
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.8, |_, _| {});
        // Its second truth, and after that.
        until(&mut l, 40.0, |l| l.said.iter().filter(|w| about(&w.1).is_some_and(|a| a.0 == "truth")).count() == 2);
        goes(&mut l, 3.2);
        let g = l.p.pose().size;
        let (mut n, mut held, mut wings, mut both, mut where_is) = (0, 0, [0; 2], f32::MAX, [0.0f32; 2]);
        let half = |l: &Life| ["half", "rest"].iter().position(|h| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == *h)));
        while n < 86 {
            n += 1;
            goes(&mut l, 0.05);
            let (x, u) = (l.p.pose().at.x, l.p.unit());
            let mouth = those(&mut l, vec2(x - 0.66 * g, 0.12 * g), vec2(x + 0.66 * g, 0.58 * g), ink);
            // (When they clap on it there is hardly anything to be seen, for a moment.)
            held += (mouth.len() <= 60) as u32;
            if let Some(k) = half(&l) {
                let mid = mouth.iter().map(|p| p.x - x).sum::<f32>() / mouth.len().max(1) as f32;
                where_is[k] = if k == 0 { where_is[k].min(mid) } else { where_is[k].max(mid) };
            }
            // A wing has an edge: a line in warm brown around it. There is none on a bare belly; and where a wing sinks into that it
            // is gone, too. (So much of it there is, in square duck units: on finer pixels there are more of them. Where it leans over
            // to one side it takes the wing there along with it, out of this place.)
            let edge = |p: [u8; 4]| p[3] > 200 && p[0] > 175 && p[1] < 165 && p[2] < 135;
            let line = [-1.0, 1.0].map(|m| {
                let [a, b] = [x + m * 0.20 * g, x + m * 0.68 * g];
                those(&mut l, vec2(a.min(b), 0.20 * g), vec2(a.max(b), 0.80 * g), edge).len() as f32 / (u * u)
            });
            both = both.min(line[0] + line[1]);
            for k in 0..2 {
                wings[k] += (line[k] > 0.012) as u32;
            }
        }
        assert!(half(&l) == Some(1), "{:?}", l.said);
        assert!(held < 4, "{touch} {meal}: its mouth is covered in {held} pictures of {n}");
        let far = if touch { 0.10 } else { 0.16 } * g;
        assert!(where_is[0] < -far && where_is[1] > far, "it does not get out on both sides: {where_is:?}");
        assert!(both > 0.024 && wings.iter().all(|w| *w > n / 2), "{touch} {meal}: its wings are not there: {both} {wings:?}");
    }
}

/// Nobody has come. When its wings are tired its mouth is where it has drawn it itself: between that and the eye on its hip one sees skin
/// all the time that it speaks.
#[test]
fn its_own_mouth_keeps_off_its_third_eye() {
    let mut l = begins("hush");
    until(&mut l, 60.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "did")));
    for i in 0..10 {
        goes(&mut l, if i == 0 { 0.3 } else { 0.15 });
        let (x, g) = (l.p.pose().at.x, l.p.pose().size);
        let all = those(&mut l, vec2(x - 0.3 * g, 0.12 * g), vec2(x + 0.6 * g, 0.50 * g), |p| ink(p) || throat(p));
        let mut from_left: Vec<f32> = all.iter().map(|p| (p.x - x) / g).collect();
        from_left.sort_by(f32::total_cmp);
        let gap = from_left.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        assert!(gap > 0.03, "picture {i}: {gap} between them, from {:?} to {:?}", from_left.first(), from_left.last());
    }
}

/// A telephone, so wide: the duck stands where it stands there, on the lower edge, a little to the right.
fn phone(w: f32) -> Life {
    narrow(w, w / 300.0)
}
fn narrow(w: f32, scale: f32) -> Life {
    let mut l = Life::new(at(0, 15, 0));
    l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 740.0, scale }];
    l.p.means = Means::Touch;
    l.p.spot = vec2(0.66 * w, 740.0);
    l.p.come_home();
    l.p.home = l.p.spot;
    l.p.mood.set(70.0);
    l.go(12.0);
    begins_here(&mut l, "prone");
    l
}

/// Right below the upper edge of the screen, in its middle and in both corners: what its beak says there hangs beside its head, and not before
/// its belly. There people are to draw.
#[test]
fn what_its_beak_says_is_never_before_its_belly() {
    for (w, x) in [(1600.0, 50.0), (1600.0, 800.0), (1600.0, 1550.0), (1366.0, 1300.0)] {
        for y in [170.0, 200.0, 240.0, 300.0, 700.0] {
            let mut l = Life::new(at(0, 15, 0));
            l.p.areas = vec![Area { x: 0.0, y: 0.0, w, h: 900.0, scale: 1.0 }];
            l.p.spot = vec2(x, y);
            l.p.home = l.p.spot;
            l.p.mood.set(70.0);
            l.go(12.0);
            begins_here(&mut l, "hush");
            // All of the sentence is there, and the crayon is still in its wing.
            goes(&mut l, 1.2);
            assert_eq!(l.said.last().and_then(|w| about(&w.1)).map(|a| a.0), Some("ready"));
            assert_eq!(drawn(&mut l).len(), 0, "at {x}, {y}: letters before its belly");
        }
    }
}

/// On a telephone all of it is on the screen, whatever it does; and what its belly says stands beside the mouth that is drawn there, not
/// before it.
#[test]
fn on_a_telephone_all_of_it_can_be_seen() {
    for (w, scale) in [(360.0, 1.2), (390.0, 1.3), (430.0, 1.45), (360.0, 1.0)] {
        let mut l = narrow(w, scale);
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.8, |_, _| {});
        let (mut hidden, mut n) = (0, 0);
        while l.p.together().is_some() {
            goes(&mut l, 0.1);
            let u = l.p.unit();
            let area = l.p.area();
            let (g, x) = (l.p.pose().size, l.p.pose().at.x);
            let mouth = [on(&l, vec2(x - 0.22 * g, 0.46 * g)), on(&l, vec2(x + 0.22 * g, 0.14 * g))];
            let low = l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| ["first", "me", "truth", "half", "rest"].contains(&a.0)));
            let stands = l.p.pose().lean.x.abs() < 0.5 && l.p.pose().pitch.abs() < 0.5;
            let f = l.p.frame();
            let mut out = 0.0f32;
            for (i, p) in f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 60) {
                let x = (f.x + (i % f.body.w) as i32) as f32;
                out = out.max((area.x - x).max(x - area.x - area.w) * p[3] as f32 / 255.0);
            }
            if low && stands {
                n += 1;
                hidden += f.air.px.iter().enumerate().filter(|(i, p)| {
                    let at = vec2((f.x + (i % f.air.w) as i32) as f32, (f.y + (i / f.air.w) as i32) as f32);
                    p[3] > 40 && at.cmpge(mouth[0]).all() && at.cmple(mouth[1]).all()
                }).count();
            }
            // (For a moment, when it comes down on its belly, its beak may be.)
            assert!(out < if stands { 0.04 } else { 0.24 } * u, "{w} wide at {scale}: {} units of it are out, {:?}", out / u, l.said.last());
        }
        assert!(n > 60 && hidden == 0, "{w} wide at {scale}: {hidden} pixels before its mouth in {n} pictures");
    }
}

/// People draw their window narrower while it is at it, or turn their telephone upright: a moment later all of it is on the screen again, its
/// wings and the crayon, too. It glides there, and gets as large as fits: from one picture to the next nothing jumps.
#[test]
fn it_fits_whatever_the_window_becomes() {
    let screen = |w: f32, h: f32, scale: f32| Area { x: 0.0, y: 0.0, w, h, scale };
    let all = [
        ("a window drawn narrower", Means::Page, screen(1280.0, 700.0, 1.0), screen(380.0, 700.0, 1.0)),
        ("a telephone turned upright", Means::Touch, screen(780.0, 390.0, 1.3), screen(390.0, 740.0, 1.3)),
    ];
    for (what, means, from, to) in all {
        for (drawn, after) in [(false, 2.0), (false, 3.5), (false, 16.5), (false, 18.0), (true, 1.0), (true, 4.0), (true, 9.0), (true, 15.0)] {
            let mut l = Life::new(at(0, 15, 0));
            (l.p.areas, l.p.means) = (vec![from], means);
            l.p.spot = vec2(0.7 * from.w, from.h);
            l.p.come_home();
            l.p.home = l.p.spot;
            l.p.mood.set(70.0);
            l.go(12.0);
            begins_here(&mut l, "hush");
            if drawn {
                goes(&mut l, READY);
                let path = along(&l, SMILE);
                draws(&mut l, &path, 0.8, |_, _| {});
            }
            goes(&mut l, after);
            l.p.areas = vec![to];
            l.p.come_home();
            let mut size = l.p.pose().size;
            for i in 0..90 {
                step(&mut l);
                let now = l.p.pose().size;
                assert!((now / size - 1.0).abs() < 0.08, "{what} after {after} s, drawn: {drawn}: {} times as large in one picture", now / size);
                size = now;
                if i < 60 || i % 6 > 0 {
                    continue;
                }
                let area = l.p.area();
                let u = l.p.unit();
                let f = l.p.frame();
                let out = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 200).map(|(i, _)| (f.x + (i % f.body.w) as i32) as f32).fold(0.0, |o: f32, x| o.max(area.x - x).max(x - area.x - area.w));
                assert!(out < 0.03 * u, "{what} after {after} s, drawn: {drawn}: {} units of it are out, {:?}", out / u, l.said.last());
            }
        }
    }
}

/// A finger or a mouse that comes down near the crayon has it at once; so has one that comes down anywhere on its belly.
#[test]
fn the_crayon_is_easy_to_take() {
    for (touch, wide) in [(false, 40.0), (true, 64.0)] {
        for by in [vec2(0.0, 0.0), vec2(-0.5, -0.5), vec2(0.5, -0.5), vec2(-0.5, 0.5), vec2(0.5, 0.5)] {
            let mut l = if touch { phone(390.0) } else { begins("hush") };
            goes(&mut l, READY + 0.8);
            // Where one sees it: cream paper with two bands around it, right of the place for the mouth.
            let g = l.p.pose().size;
            let middle = on(&l, vec2(l.p.pose().at.x + 0.51 * g, 0.47 * g));
            let was = drawn(&mut l).len();
            let from = middle + by * wide;
            l.p.pointer(Pointer::Down(from));
            step(&mut l);
            assert!(!l.p.pinched(), "{by}, {}: it has been pinched instead", if touch { "a finger" } else { "a mouse" });
            // It comes along: a stroke over its belly.
            let to = on(&l, vec2(l.p.pose().at.x, 0.36 * g));
            for i in 1..=20 {
                l.p.pointer(Pointer::Move(from.lerp(to, i as f32 / 20.0)));
                step(&mut l);
            }
            l.p.pointer(Pointer::Up(to));
            goes(&mut l, 0.5);
            let now = drawn(&mut l).len();
            assert!(now > was + 100, "{by}, {}: no line, {was} and {now}", if touch { "a finger" } else { "a mouse" });
        }
    }
}

/// What people have drawn is in memory and nowhere else: whatever that was, the same lines are written down, each with one number. After a
/// new start two dots and a bow are there, as on a duck that nobody has ever drawn on.
#[test]
fn nothing_of_a_drawing_is_written_down() {
    let once = |strokes: &[&'static [[f32; 2]]]| {
        let mut l = begins("hush");
        goes(&mut l, READY);
        for s in strokes {
            let path = along(&l, s);
            draws(&mut l, &path, 0.6, |_, _| {});
            goes(&mut l, 0.2);
        }
        until(&mut l, 60.0, |l| l.p.together().is_none());
        // (It may have something for them now, and that is before its belly.)
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        until(&mut l, 3.0, |l| l.p.wears() == Some(deed()));
        sane(&l, "after a drawing");
        l
    };
    let keys = |l: &Life| l.p.save().lines().map(|w| w.split_once(' ').map_or(w, |k| k.0).to_string()).collect::<Vec<_>>();
    let (mut fish, mut letter) = (once(&[FISH]), once(&LETTER));
    let nobody = once(&[]);
    assert_eq!(keys(&fish), keys(&letter));
    assert_eq!(keys(&fish), keys(&nobody));
    let sizes = [&fish, &letter, &nobody].map(|l| l.p.save().len());
    assert!(sizes.iter().max().unwrap() - sizes.iter().min().unwrap() < 30, "{sizes:?}");
    // As long as the program runs it is there.
    let size = |l: &mut Life| {
        // (Below its eyes, and it breathes.)
        let all = those(l, vec2(-0.30, 0.17), vec2(0.30, 0.47), ink);
        vec2(all.iter().map(|p| p.x).fold(f32::MIN, f32::max) - all.iter().map(|p| p.x).fold(f32::MAX, f32::min), high(&all))
    };
    let was = [size(&mut fish), size(&mut letter)];
    assert!(was[0].x > was[1].x + 0.1 && was[1].y > was[0].y + 0.02, "a fish and a letter: {was:?}");
    let now = [&mut fish, &mut letter].map(|l| {
        l.restart(60.0);
        // (It says hello first. As happy as it is it would have a present for them then.)
        l.p.mood.set(50.0);
        l.p.memory.gift = None;
        until(l, 20.0, |l| l.p.wears() == Some(deed()) && l.p.doing() == "idle");
        goes(l, 0.3);
        size(l)
    });
    assert!(now[0].distance(now[1]) < 0.05 && (now[0] - vec2(0.45, 0.15)).abs().max_element() < 0.06, "after a new start: {now:?}");
}

/// It stays there for a while, and puts in a word when they touch the duck or feed it: three at most, two minutes apart, never before its
/// beak has done; and in quiet company not one. Rubbed, it goes.
#[test]
fn it_puts_in_a_word_now_and_then() {
    let own = |l: &Life| l.said.iter().filter(|w| about(&w.1).is_some_and(|a| ["touched", "fed", "sassed"].contains(&a.0))).map(|w| w.0).collect::<Vec<f64>>();
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(70.0);
    l.go(12.0);
    l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
    l.go(2.0);
    l.forget();
    let pinches = |l: &mut Life| {
        let to = l.belly() - Vec2::Y * 0.4 * l.p.unit();
        l.p.pointer(Pointer::Down(to));
        l.go(0.5);
        l.p.pointer(Pointer::Up(to));
        l.go(0.5);
    };
    for i in 0..44 {
        if i % 5 == 4 {
            l.p.command(id::EAT);
            l.go(20.0);
        } else {
            pinches(&mut l);
            l.go(19.0);
        }
    }
    let times = own(&l);
    assert_eq!(times.len(), 3, "{:?}", l.said);
    assert!(times.windows(2).all(|w| w[1] - w[0] >= 120.0), "{times:?}");
    for t in times {
        let before = l.said.iter().filter(|w| w.0 < t).next_back();
        assert!(before.is_none_or(|w| t - w.0 > 1.0), "it takes away {before:?}");
    }
    // Quiet company.
    l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
    l.p.command(id::QUIET);
    l.forget();
    for _ in 0..20 {
        pinches(&mut l);
        l.go(20.0);
    }
    assert!(own(&l).is_empty(), "{:?}", l.said);
}

#[test]
fn it_can_be_rubbed_off() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(70.0);
    l.go(12.0);
    l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
    l.go(3.0);
    assert_eq!(l.p.wears(), Some(deed()));
    l.p.frame();
    let mid = on(&l, vec2(0.0, 0.42));
    l.p.pointer(Pointer::Down(mid));
    let mut t = 0.0;
    while l.p.wears().is_some() {
        t += STEP;
        assert!(t < 8.0, "it does not go");
        l.p.pointer(Pointer::Move(mid + vec2(14.0 * (t as f32 * 20.0).sin(), 0.0)));
        step(&mut l);
    }
    assert!(t > 1.5, "gone after {t} s");
    l.p.pointer(Pointer::Up(mid));
    // It does not come back.
    l.go(30.0);
    assert!(l.p.wears().is_none() && l.p.memory.mark.is_none());
}

/// Sent away without a drawing it has a crayon itself: the dot is there when the tip of that touches its belly, and not before.
#[test]
fn a_dot_is_where_the_crayon_touches() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(70.0);
    l.go(12.0);
    l.p.play(by_name("balk", "belly.dot,belly").unwrap(), 0.3);
    let belly = |l: &mut Life| those(l, vec2(-0.45, 0.40), vec2(0.45, 0.74), ink);
    let mut all = Vec::new();
    for _ in 0..72 {
        goes(&mut l, STEP);
        all.push(belly(&mut l));
    }
    // By now the crayon is behind its back.
    let last = all.last().unwrap();
    let dot = last.iter().sum::<Vec2>() / last.len().max(1) as f32;
    let px = 1.0 / l.p.unit();
    assert!(last.len() > 12 && last.iter().all(|p| p.distance(dot) < 6.0 * px), "that is no dot: {last:?}");
    let near = |l: &[Vec2]| l.iter().map(|p| p.distance(dot) / px).fold(f32::MAX, f32::min);
    let first = all.iter().position(|l| near(l) < 2.0).unwrap();
    let before = near(&all[first - 1]);
    assert!(before < 8.0, "a dot out of nowhere: the tip is {before} pixels away");
}

/// Somebody does not wait until it has shown them its dot: that fades, and is not gone in one picture.
#[test]
fn its_dot_fades_when_nobody_waits_for_it() {
    for after in [1.6, 1.8, 1.95] {
        let mut l = Life::new(at(0, 15, 0));
        l.p.mood.set(70.0);
        l.go(12.0);
        l.p.play(by_name("balk", "belly.dot,belly").unwrap(), 0.3);
        goes(&mut l, after);
        l.p.frame();
        let head = on(&l, vec2(0.0, 1.2));
        l.p.pointer(Pointer::Down(head));
        goes(&mut l, 0.05);
        l.p.pointer(Pointer::Up(head));
        // How dark its belly is there: 255 for a black pixel.
        let mut all = vec![];
        for _ in 0..24 {
            let (u, spot) = (l.p.unit(), l.p.spot);
            let f = l.p.frame();
            let dark = (0..f.body.w * f.body.h).filter(|i| {
                let at = (vec2(f.x as f32 + (i % f.body.w) as f32, f.y as f32 + (i / f.body.w) as f32) - spot) / u;
                at.x.abs() < 0.45 && (0.40..0.74).contains(&-at.y)
            }).map(|i| 255 - f.body.px[i][0] as i32).filter(|d| *d > 30).sum::<i32>();
            all.push(dark / 255);
            goes(&mut l, STEP);
        }
        let (first, most) = (all[0], all.windows(2).map(|w| w[0] - w[1]).max().unwrap());
        assert!(first > 12 && all[23] < first / 4, "after {after} s: {all:?}");
        assert!(most < first / 2, "after {after} s, {most} of {first} dark pixels are gone at once: {all:?}");
    }
}

/// Its belly has fallen asleep, and it steels away: no foot comes up before that face. And it draws people as it knows them: those with a
/// mouse are an arrow, those with a finger are that.
#[test]
fn it_ends_quietly_and_knows_who_plays() {
    let plays = |with: &str, touch: bool| {
        let mut l = begins(with);
        if touch {
            l.p.means = Means::Touch;
        }
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.8, |_, _| {});
        until(&mut l, 40.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "rest")));
        l
    };
    let foot = |p: [u8; 4]| p[3] > 200 && p[0] > 215 && (80..170).contains(&p[1]) && p[2] < 80;
    let mut l = plays("asleep", false);
    let (mut high, mut n) = (0.0f32, 0);
    while l.p.together().is_some() {
        goes(&mut l, 0.05);
        let g = l.p.pose().size;
        high = those(&mut l, vec2(-0.5 * g, 0.0), vec2(0.5 * g, 0.62 * g), foot).iter().map(|p| p.y / g).fold(high, f32::max);
        n += 1;
    }
    assert!(n > 100 && high < 0.26, "its foot is {high} high");
    let [arrow, finger] = [false, true].map(|touch| {
        let mut l = plays("portrait", touch);
        until(&mut l, 20.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == "portrait")));
        goes(&mut l, 1.0);
        let g = l.p.pose().size;
        those(&mut l, vec2(-0.40 * g, 0.18 * g), vec2(0.40 * g, 0.86 * g), ink).iter().map(|p| *p / g).collect::<Vec<_>>()
    });
    let wide = |l: &[Vec2]| l.iter().filter(|p| p.y > 0.60).map(|p| p.x).fold(f32::MIN, f32::max) - l.iter().filter(|p| p.y > 0.60).map(|p| p.x).fold(f32::MAX, f32::min);
    assert!(arrow.len() > 400 && finger.len() > 400, "{} and {}", arrow.len(), finger.len());
    assert!(wide(&finger) > wide(&arrow) + 0.04, "the same picture for both: {} and {}", wide(&finger), wide(&arrow));
}

/// Whatever breaks it off, from the moment on in which there is a mouth.
fn off(l: &mut Life, how: &str) {
    let head = on(l, vec2(l.p.pose().at.x, 1.7 * l.p.pose().size));
    match how {
        "the cross" => {
            let at = l.p.cross().expect("no cross");
            l.p.pointer(Pointer::Down(at));
            l.p.pointer(Pointer::Up(at));
        }
        "a hand" => {
            l.p.pointer(Pointer::Down(head));
            for i in 1..=12 {
                l.p.pointer(Pointer::Move(head - Vec2::Y * 14.0 * i as f32));
                step(l);
            }
        }
        "a meal" => l.p.command(id::EAT),
        "bedtime" => l.p.command(id::BED),
        "hide and seek" => l.p.command(id::DO + 3),
        "goodbye" => l.p.command(id::HIDE),
        _ => unreachable!(),
    }
}

/// The face stays on it from the moment on in which there is a mouth, whatever it is called away to and whatever it is saying just then: in
/// no picture it is gone, or comes a second time. Under its quilt nobody sees it.
#[test]
fn the_face_stays_whatever_calls_it_away() {
    let count = |l: &mut Life| {
        let (x, g) = (l.p.pose().at.x, l.p.pose().size);
        those(l, vec2(x - 0.5 * g, 0.05 * g), vec2(x + 0.5 * g, 0.8 * g), ink).len() as f32 / (l.p.unit() * g).powi(2)
    };
    for how in ["the cross", "a hand", "a meal", "bedtime", "hide and seek", "goodbye"] {
        for when in ["", "first", "truth", "half"] {
            let mut l = begins("hush");
            goes(&mut l, READY);
            let path = along(&l, SMILE);
            draws(&mut l, &path, 0.6, |_, _| {});
            goes(&mut l, 0.3);
            if !when.is_empty() {
                until(&mut l, 40.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == when)));
                goes(&mut l, 0.7);
            }
            let was = count(&mut l);
            assert!(was > 0.008, "{how}, {when}: no face, {was}");
            off(&mut l, how);
            // (Then it turns, or bends down, and nobody can count any more.)
            let mut least = f32::MAX;
            for _ in 0..if how == "a hand" { 1 } else { 14 } {
                step(&mut l);
                least = least.min(count(&mut l));
            }
            // (Its mouth was open, and shuts.)
            assert!(least > 0.3 * was, "{how}, {when}: {least} of {was} are left");
            for i in 0..if how == "goodbye" { 20 } else { 150 } {
                goes(&mut l, STEP);
                assert!(l.p.wears() == Some(deed()) || i < 1 || l.p.asleep(), "{how}, {when}: it is gone {i} pictures later");
            }
            assert!(l.p.together().is_none_or(|k| k != deed()) && l.p.memory.mark.is_some_and(|m| m.0 == deed()), "{how}, {when}");
        }
    }
}

/// Called to bed while its belly is speaking it turns away: then nobody sees that any more, and what that was saying does not hang on beside its
/// tail.
#[test]
fn a_belly_that_is_turned_away_is_silent() {
    for when in ["first", "truth", "rest"] {
        let mut l = begins("hush");
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.6, |_, _| {});
        until(&mut l, 40.0, |l| l.said.last().is_some_and(|w| about(&w.1).is_some_and(|a| a.0 == when)));
        goes(&mut l, 0.1);
        off(&mut l, "bedtime");
        let (mut turned, mut hangs) = (0.0, 0.0);
        for _ in 0..180 {
            goes(&mut l, STEP);
            turned += if l.p.pose().yaw.abs() > 0.9 { STEP } else { 0.0 };
            hangs += if turned > 0.0 && l.p.words().is_some_and(|w| about(w).is_some_and(|a| a.0 == when)) { STEP } else { 0.0 };
        }
        assert!(turned > 0.5 && hangs < 0.35, "{when}: it is turned away for {turned:.2} s, and that is there for {hangs:.2} s of it");
    }
}

/// It has no mouth, and stares: two rings. Called away just then they close, and are not two dots from one picture to the next.
#[test]
fn its_eyes_close_when_it_is_called_away() {
    let eyes = |l: &mut Life| {
        let (x, g) = (l.p.pose().at.x, l.p.pose().size);
        those(l, vec2(x - 0.4 * g, 0.40 * g), vec2(x + 0.4 * g, 0.80 * g), ink).len() as f32 / (l.p.unit() * g).powi(2)
    };
    for how in ["the cross", "a meal", "hide and seek"] {
        let mut l = begins("hush");
        goes(&mut l, READY);
        let dot = eyes(&mut l);
        for s in DASHES {
            let path = along(&l, s);
            draws(&mut l, &path, 0.15, |_, _| {});
            goes(&mut l, 0.3);
        }
        until(&mut l, 9.0, |l| l.p.pose().breath > 4.0);
        goes(&mut l, 0.25);
        let ring = eyes(&mut l);
        assert!(ring > 1.6 * dot, "{how}: it does not stare: {ring} and {dot}");
        off(&mut l, how);
        let mut was = ring;
        for i in 0..5 {
            step(&mut l);
            let now = eyes(&mut l);
            assert!(now > 0.70 * was, "{how}, picture {i}: {was}, and then {now}");
            was = now;
        }
    }
}

/// Two brows are all that is on it when it is called away. What has no mouth says nothing, whatever they do with the duck; as soon as there is
/// one that has something to say about it.
#[test]
fn a_belly_without_a_mouth_says_nothing_later() {
    const BROWS: [&[[f32; 2]]; 2] = [&[[-0.26, 0.54], [-0.12, 0.56]], &[[0.12, 0.56], [0.26, 0.54]]];
    for (strokes, says) in [(BROWS.to_vec(), false), (vec![SMILE], true)] {
        let mut l = begins("hush");
        goes(&mut l, READY);
        for s in &strokes {
            let path = along(&l, s);
            draws(&mut l, &path, 0.3, |_, _| {});
        }
        goes(&mut l, 0.3);
        off(&mut l, "the cross");
        goes(&mut l, 4.0);
        assert_eq!(l.p.wears(), Some(deed()));
        l.forget();
        l.p.command(id::EAT);
        goes(&mut l, 25.0);
        let yes = l.said.iter().any(|w| about(&w.1).is_some_and(|a| ["fed", "touched"].contains(&a.0)));
        assert_eq!(yes, says, "{strokes:?}: {:?}", l.said);
    }
}

/// The second time what is drawn now counts, and not what is still there from the last time: also when they break it off after the first
/// stroke. A stroke that is not done yet goes; a finished one stays.
#[test]
fn the_new_face_stays_and_not_the_old_one() {
    let mut l = begins("hush");
    goes(&mut l, READY);
    for s in LETTER {
        let path = along(&l, s);
        draws(&mut l, &path, 0.4, |_, _| {});
        goes(&mut l, 0.2);
    }
    until(&mut l, 60.0, |l| l.p.together().is_none());
    // How wide and how high what is there is, for a duck of the usual size.
    let size = |l: &mut Life| {
        // (No present now.)
        (l.p.mood.set(50.0), l.p.memory.gift = None);
        l.p.play(by_name("idle", "").unwrap(), 0.0);
        goes(l, 1.5);
        let all = those(l, vec2(-0.30, 0.14), vec2(0.30, 0.50), ink);
        if all.is_empty() { return Vec2::ZERO }
        vec2(all.iter().map(|p| p.x).fold(f32::MIN, f32::max) - all.iter().map(|p| p.x).fold(f32::MAX, f32::min), high(&all))
    };
    let letter = size(&mut l);
    assert!(letter.y > 0.20, "{letter:?}");
    // Broken off before anybody has drawn: the old one is still there.
    begins_here(&mut l, "hush");
    goes(&mut l, READY);
    off(&mut l, "the cross");
    let same = size(&mut l);
    assert!(same.distance(letter) < 0.06, "{letter:?} and {same:?}");
    // One stroke, and off.
    begins_here(&mut l, "hush");
    goes(&mut l, READY);
    let path = along(&l, SMILE);
    draws(&mut l, &path, 0.5, |_, _| {});
    off(&mut l, "the cross");
    let smile = size(&mut l);
    assert!(smile.x > 0.25 && smile.y < 0.16, "{letter:?} has come back: {smile:?}");
    // A finished stroke, and half of another one: that one goes.
    begins_here(&mut l, "hush");
    goes(&mut l, READY);
    let path = along(&l, LETTER[0]);
    draws(&mut l, &path, 0.4, |_, _| {});
    goes(&mut l, 0.1);
    l.p.frame();
    let path = along(&l, SMILE);
    let to = on(&l, path(0.0));
    l.p.pointer(Pointer::Down(to));
    for i in 1..=20 {
        let to = on(&l, path(0.05 * i as f32));
        l.p.pointer(Pointer::Move(to));
        step(&mut l);
    }
    let one = size(&mut l);
    assert!(one.x < 0.10 && one.y > 0.20, "{one:?}");
}

/// One step, and what was heard in it.
fn hears(l: &mut Life) -> Vec<Cue> {
    l.now = clock(l.now.unix + STEP);
    l.p.tick(STEP as f32, l.now);
    l.p.cues()
}
/// When its belly begins to say something afterwards, by itself: its mouth moves from here on, and this is the voice of it.
fn speaks(cues: &[Cue]) -> bool {
    cues.iter().any(|c| c.sound == Sound::Muffled && (c.pitch - 0.78).abs() < 0.001)
}

/// Whatever it gets to eat, and however hungry it is: when its mouth moves after that there are words to it, and people can read those. No
/// new sentence of its beak takes them away.
#[test]
fn after_a_meal_its_words_can_be_read() {
    let mut l = Life::new(at(0, 15, 0));
    let mut words = 0;
    for food in 0..6 {
        for seed in 0..20 {
            l.again(at(0, 15, 0), None);
            for _ in 0..seed {
                l.p.rng.next();
            }
            l.p.mood.set(30.0 + 3.4 * seed as f32);
            l.p.memory.gift = None;
            l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
            l.go(9.0);
            l.p.command(id::EAT + food);
            // What stands there, since when; and that was from down there.
            let (mut now, mut since, mut low) = (String::new(), 0.0, false);
            for i in 0..2400 {
                let cues = hears(&mut l);
                let said = l.p.words().unwrap_or("").to_string();
                let t = i as f64 * STEP;
                if said != now {
                    assert!(!low || t - since >= 1.5, "food {food}, {seed}: {now:?} stands there for {:.2} s, and then comes {said:?}", t - since);
                    (now, since, low) = (said, t, false);
                }
                if speaks(&cues) {
                    assert!(about(&now).is_some_and(|a| a.0 == "fed") && since == t, "food {food}, {seed}: its mouth moves, and it says {now:?}");
                    (low, words) = (true, words + 1);
                } else {
                    assert!(since != t || about(&now).is_none(), "food {food}, {seed}: {now:?}, and its mouth is shut");
                }
            }
        }
        // And as people see it: as long as there is something red between its lips, its words stand there.
        l.again(at(0, 15, 0), None);
        l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
        l.go(9.0);
        l.p.command(id::EAT + food);
        let (mut open, mut mute) = (0, 0);
        for _ in 0..600 {
            goes(&mut l, 0.05);
            if l.p.doing() != "feed" && those(&mut l, vec2(-0.3, 0.1), vec2(0.3, 0.45), throat).len() > 25 {
                open += 1;
                mute += l.p.words().is_none_or(|w| about(w).is_none()) as u32;
            }
        }
        assert!(mute == 0 && (open > 4 || words == 0), "food {food}: its mouth is open in {open} pictures, in {mute} of them without a word");
    }
    assert!(words > 60, "it has something to say to {words} of 120 meals");
}

/// Two dots and a bow are gone with one small sound, however long people go on rubbing.
#[test]
fn it_goes_with_one_pop() {
    let mut l = Life::new(at(0, 15, 0));
    l.p.mood.set(70.0);
    l.go(12.0);
    l.p.memory.mark = Some((deed(), l.now.unix + 1200.0));
    l.go(3.0);
    l.p.frame();
    let mid = on(&l, vec2(0.0, 0.42));
    l.p.pointer(Pointer::Down(mid));
    let (mut pops, mut gone) = (Vec::new(), 0);
    for i in 0..480 {
        l.p.pointer(Pointer::Move(mid + vec2(14.0 * (i as f32 * 0.33).sin(), 0.0)));
        // (Flesh that is let go says duang, and a tuft that jumps up says pop: that is higher.)
        let n = hears(&mut l).iter().filter(|c| c.sound == Sound::Pop && c.pitch < 0.9).count();
        l.p.frame();
        pops.extend((0..n).map(|_| i));
        gone += l.p.wears().is_none() as u32;
    }
    assert!(gone > 60, "it is still there");
    assert_eq!(pops.len(), 1, "{pops:?}");
}

/// Its belly knows what is drawn on it as soon as it speaks for the first time: a ring says what rings say, and where there is no room left
/// it does not know where to begin. All else speaks as before. (A ring with two dots in it is one, too; and one that is open is none.)
#[test]
fn its_first_words_are_about_what_is_drawn() {
    const OVAL: &[[f32; 2]] = &[[-0.02, 0.45], [-0.18, 0.40], [-0.23, 0.30], [-0.15, 0.20], [0.0, 0.17], [0.16, 0.21], [0.22, 0.31], [0.16, 0.41], [0.01, 0.45]];
    const OPEN: &[[f32; 2]] = &[[0.12, 0.41], [0.0, 0.44], [-0.12, 0.38], [-0.15, 0.28], [-0.08, 0.19], [0.06, 0.17]];
    const DOTS: [&[[f32; 2]]; 2] = [&[[-0.05, 0.32], [-0.05, 0.32]], &[[0.05, 0.32], [0.05, 0.32]]];
    const BARS: [&[[f32; 2]]; 11] = [
        &[[-0.30, 0.46], [-0.31, 0.20]], &[[-0.24, 0.46], [-0.25, 0.20]], &[[-0.18, 0.46], [-0.19, 0.20]], &[[-0.12, 0.46], [-0.13, 0.20]],
        &[[-0.06, 0.46], [-0.07, 0.20]], &[[0.0, 0.46], [-0.01, 0.20]], &[[0.06, 0.46], [0.05, 0.20]], &[[0.12, 0.46], [0.11, 0.20]],
        &[[0.18, 0.46], [0.17, 0.20]], &[[0.24, 0.46], [0.23, 0.20]], &[[0.30, 0.46], [0.29, 0.20]],
    ];
    /// One stroke, to and fro over all of it.
    const FULL: &[[f32; 2]] = &[
        [-0.40, 0.48], [0.40, 0.46], [-0.40, 0.44], [0.40, 0.42], [-0.40, 0.40], [0.40, 0.38], [-0.40, 0.36], [0.40, 0.34], [-0.40, 0.32], [0.40, 0.30], [-0.40, 0.28], [0.40, 0.26],
    ];
    /// The same as a hand does it that has less time.
    const QUICK: &[[f32; 2]] = &[[-0.30, 0.50], [0.30, 0.48], [-0.30, 0.44], [0.30, 0.41], [-0.30, 0.37], [0.30, 0.34], [-0.28, 0.30], [0.28, 0.26], [-0.25, 0.22], [0.25, 0.19], [-0.22, 0.15]];
    /// Whoever takes pains with it: a mouth with a tongue, brows, whiskers.
    const CAREFUL: [&[[f32; 2]]; 8] = [
        SMILE, &[[0.0, 0.25], [0.0, 0.17], [0.05, 0.17], [0.05, 0.25]], &[[-0.26, 0.52], [-0.12, 0.54]], &[[0.12, 0.54], [0.26, 0.52]],
        &[[-0.40, 0.36], [-0.28, 0.33]], &[[-0.40, 0.26], [-0.28, 0.28]], &[[0.28, 0.33], [0.40, 0.36]], &[[0.28, 0.28], [0.40, 0.26]],
    ];
    let all: [(&str, Vec<&'static [[f32; 2]]>, f64, &str); 10] = [
        ("a ring", vec![RING], 0.7, "ring"),
        ("a wide one", vec![OVAL], 0.7, "ring"),
        ("a ring with two dots", [vec![RING], DOTS.to_vec()].concat(), 0.4, "ring"),
        ("a bow", vec![OPEN], 0.5, "first"),
        ("a smile", vec![SMILE], 0.7, "first"),
        ("a letter", LETTER.to_vec(), 0.3, "first"),
        ("many strokes", BARS.to_vec(), 0.15, "many"),
        ("one that covers all", vec![FULL], 2.4, "many"),
        ("a quick one", vec![QUICK], 1.6, "many"),
        ("a careful face", CAREFUL.to_vec(), 0.3, "first"),
    ];
    for (what, strokes, secs, says) in all {
        let mut l = begins("hush");
        goes(&mut l, READY);
        for s in &strokes {
            let path = along(&l, s);
            draws(&mut l, &path, secs, |_, _| {});
            goes(&mut l, 0.1);
        }
        until(&mut l, 12.0, |l| l.said.iter().any(|w| about(&w.1).is_some_and(|a| ["first", "ring", "many"].contains(&a.0))));
        assert_eq!(about(&l.said.last().unwrap().1).unwrap().0, says, "{what}: {:?}", l.said);
    }
}

/// Broken off in the middle of it its belly gets out half a sentence, and people can read that. Not on its way to bed, not where it says
/// goodbye, not with a meal before it, and not where nobody wants it to talk.
#[test]
fn it_gets_out_half_a_sentence() {
    for (how, says) in [("the cross", true), ("hide and seek", true), ("a meal", false), ("bedtime", false), ("goodbye", false), ("the cross in silence", false)] {
        let mut l = begins("hush");
        goes(&mut l, READY);
        let path = along(&l, SMILE);
        draws(&mut l, &path, 0.6, |_, _| {});
        until(&mut l, 40.0, |l| l.said.iter().filter(|w| about(&w.1).is_some_and(|a| a.0 == "truth")).count() == 2);
        // Its wings are over it, and nothing has got out yet.
        goes(&mut l, 3.6);
        l.p.settings.talk = !how.ends_with("silence");
        l.forget();
        off(&mut l, how.trim_end_matches(" in silence"));
        let (mut stands, mut open) = (0.0, 0);
        for _ in 0..200 {
            goes(&mut l, STEP);
            if l.p.words().is_some_and(|w| about(w).is_some_and(|a| a.0 == "cut")) {
                stands += STEP;
                open += (how == "the cross" && !those(&mut l, vec2(-0.4, 0.1), vec2(0.4, 0.6), throat).is_empty()) as u32;
            }
        }
        let n = l.said.iter().filter(|w| about(&w.1).is_some_and(|a| a.0 == "cut")).count();
        assert_eq!(n, usize::from(says), "{how}: {:?}", l.said);
        assert!(!says || (1.4..1.8).contains(&stands), "{how}: it stands there for {stands} s");
        assert!(how != "the cross" || open > 20, "{how}: its mouth is open in {open} pictures");
    }
    // Before anybody has said anything down there it has nothing to finish.
    let mut l = begins("hush");
    goes(&mut l, READY);
    let path = along(&l, SMILE);
    draws(&mut l, &path, 0.6, |_, _| {});
    goes(&mut l, 0.3);
    off(&mut l, "the cross");
    goes(&mut l, 3.0);
    assert!(l.said.iter().all(|w| about(&w.1).is_none_or(|a| a.0 != "cut")), "{:?}", l.said);
}
