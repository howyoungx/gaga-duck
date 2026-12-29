//! Whatever the sleeper does, and however far the quilt is up: its body never shows through it. Not even if somebody pulls
//! at it while it draws the quilt up.
use super::*;
use crate::acts::by_name;
use crate::menu::id;
use crate::pet::{Area, Pet, Pointer};
use crate::soft::Soft;
use crate::synth::Sound;
use crate::util::Now;
use std::f32::consts::TAU;

const NOON: Now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };

/// How large the quilt's two pictures are: by that it is known among the props.
fn cloth() -> [usize; 2] {
    [now(prints::patches()), now(prints::lining(quilt::lining()))].map(|t| t.bytes())
}

/// Pixels of the trunk or the far wing with some of the quilt above them: that is a hole in the quilt. (Where the quilt
/// ends, there is only the rest of the duck above.) Of the picture that was drawn last; `front`: what lies over that.
fn holes(rig: &Rig, front: &Canvas, cloth: &[usize; 2]) -> usize {
    let (w, h) = (front.w, front.h);
    let px = rig.fronts(w, h, |mat, at, paint| {
        let quilt = paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| cloth.contains(&t.bytes()));
        let trunk = mat == Part::Skin as u8 && at.y < look::NECK.y - 0.05 || mat == Part::WingL as u8;
        [trunk as u8 as f32, quilt as u8 as f32, 0.0]
    });
    assert!(px.iter().filter(|p| p[1] > 200).count() > w * h / 40, "where is the quilt?");
    (0..w).map(|x| {
        let mut under = false;
        (0..h).filter(|y| {
            let p = px[y * w + x];
            under |= p[1] > 200;
            under && p[0] > 100 && front.px[y * w + x][3] == 0
        }).count()
    }).sum()
}

#[test]
fn the_body_stays_under_the_quilt_while_it_is_drawn_up() {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    p.spot = Vec2::new(800.0, 600.0);
    p.play(by_name("sleep", "tuck day").unwrap(), 0.0);
    let cloth = cloth();
    for n in 0..75 {
        p.tick(1.0 / 30.0, Now { unix: NOON.unix + n as f64 / 30.0, ..NOON });
        let f = p.frame();
        let mut front = Canvas::new(f.body.w, f.body.h);
        let at = p.spot - p.corner();
        p.act.front(&mut front, &Cam::new(at.x, at.y, p.unit(), tilt()));
        let k = holes(&p.rig, &front, &cloth);
        assert!(k == 0, "{k} pixels of its body in picture {n}");
    }
}

#[test]
fn the_body_stays_under_the_quilt_wherever_that_ends() {
    let (mut rig, soft, cam) = (Rig::new(), Soft::default(), Cam::new(220.0, 210.0, 100.0, tilt()));
    let kit = Kit::new(&rig, false, Scene::Asleep);
    let mut front = Canvas::new(400, 300);
    kit.still(&mut front, &cam, true);
    let cloth = cloth();
    for k in 0..=25 {
        let now = Moment { pull: k as f32 / 25.0, ..Moment::default() };
        rig.bend(&lying(), &soft, &cam);
        rig.pin(&lying(), &soft);
        kit.draw(&mut rig, &cam, &now);
        let n = holes(&rig, &front, &cloth);
        assert!(n == 0, "{n} pixels of its body, {} down", now.pull);
    }
}

/// Three more things that must not be, in the picture that was drawn last. Pixels of the quilt that lie on an eye; those with
/// its face or its beak right below them, for there it has come through; and columns in which its forehead comes right
/// after the stripes of its cap: there it has come through the brim.
fn slips(p: &Pet, front: &Canvas, cloth: &[usize; 2]) -> [usize; 3] {
    let (w, h, wool) = (front.w, front.h, [now(prints::stripes()).bytes(), prints::plain().bytes()]);
    let ask = |who: &dyn Fn(u8, Vec3, usize) -> [bool; 3]| {
        p.rig.fronts(w, h, |mat, at, paint| who(mat, at, paint.and_then(|p| p.skin.as_ref()).map_or(0, |t| t.bytes())).map(|b| b as u8 as f32))
    };
    let skin = |mat: u8, at: Vec3| mat == Part::Skin as u8 && at.y > look::NECK.y + 0.30;
    let a = ask(&|mat, at, print| [cloth.contains(&print), skin(mat, at) || mat == Part::BeakTop as u8 && at.y > look::JAW.y + 0.03, false]);
    let b = ask(&|mat, at, print| [print == wool[0], print == wool[1], skin(mat, at)]);
    let at = |x: usize, y: usize| y * w + x;
    let eyes = [-1.0, 1.0].map(|side| {
        let mut eye = Vec3::new(side * look::EYE[0], look::EYE[1], 1.0);
        for _ in 0..60 { eye.z -= 0.7 * look::skin(eye).max(0.0) }
        p.where_is(eye) - p.corner()
    });
    let (mut blind, mut through, mut bald) = (0, 0, 0);
    for x in 0..w {
        let mut run = 0;
        for y in 0..h {
            let quilt = a[at(x, y)][0] > 128;
            blind += (quilt && eyes.iter().any(|e| e.distance(Vec2::new(x as f32, y as f32)) < 0.06 * p.unit())) as usize;
            if !quilt && a[at(x, y)][1] > 200 && front.px[at(x, y)][3] == 0 { through += run }
            run = if quilt { run + 1 } else { 0 };
        }
        let Some(y) = (0..h).rev().find(|y| b[at(x, *y)][0] > 200) else { continue };
        let below = || (y..(y + 8).min(h)).map(|y| b[at(x, y)]);
        bald += (below().any(|p| p[2] > 200) && !below().any(|p| p[1] > 100)) as usize;
    }
    [blind, through, bald]
}

/// Taken by its cheek, its belly or the top of its head and drawn up, down or to a side, at eight moments of it. It is as soft
/// as ever then: it gives and is heard at once, comes along, and swings when it is let go.
#[test]
fn nothing_comes_through_when_it_is_pulled_at_while_it_draws_the_quilt_up() {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    let (cloth, mut n, mut bad) = (cloth(), 0, vec![]);
    let mut step = |p: &mut Pet, k: usize| for _ in 0..k {
        n += 1;
        p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON });
    };
    let parts = [("cheek", Vec3::new(0.46, 1.10, 0.45)), ("belly", Vec3::new(0.0, 0.42, 0.7)), ("top", Vec3::new(0.0, 1.62, 0.4))];
    let ways = [("up", Vec2::new(0.0, -1.2)), ("left", Vec2::new(-1.2, -0.1)), ("right", Vec2::new(1.2, -0.1)), ("down", Vec2::new(0.0, 1.2))];
    for (m, t) in [0.05, 0.4, 0.8, 1.2, 1.7, 2.0, 2.3, 2.7].into_iter().enumerate() {
        for (k, ((part, at), (way, to))) in parts.into_iter().flat_map(|p| ways.map(|w| (p, w))).enumerate() {
            let case = format!("its {part} {way}, {t} s after it began");
            p.soft = Soft::default();
            p.spot = Vec2::new(800.0, 600.0);
            p.play(by_name("sleep", "tuck day").unwrap(), 0.0);
            step(&mut p, (t * 60.0) as usize);
            p.frame();
            p.cues.clear();
            let from = p.where_is(at);
            assert!(p.pointer(Pointer::Down(from)), "{case}: nobody notices");
            step(&mut p, 1);
            assert!(p.cues.iter().any(|c| c.sound == Sound::SquishIn), "{case}: nothing is heard at once");
            assert!(p.soft.pinches.iter().any(|p| p.dent > 0.0), "{case}: it does not give at once");
            // On its way there, or when it is there.
            for i in 1..=if (m + k) % 2 == 0 { 40 } else { 16 } {
                p.pointer(Pointer::Move(from + to * ((i as f32 / 24.0).min(1.0) * p.unit())));
                step(&mut p, 1);
            }
            let f = p.frame();
            let mut front = Canvas::new(f.body.w, f.body.h);
            let at = p.spot - p.corner();
            p.act.front(&mut front, &Cam::new(at.x, at.y, p.unit(), p.act.tilt()));
            let ([blind, through, bald], bare) = (slips(&p, &front, &cloth), holes(&p.rig, &front, &cloth));
            // (Where it has the hem in its beak, that may lie over the rim of it by the breadth of a thread.)
            if blind > 0 || through > 30 || bald > 0 || bare > 0 {
                bad.push(format!("{case}: {blind} pixels of the quilt on its eyes, {through} in its face, {bare} of its body in the quilt, no brim in {bald} columns"));
            }
            assert!(p.soft.pinches[0].pull.x.length() > 0.04, "{case}: it does not come along");
            p.pointer(Pointer::Up(from + to * p.unit()));
            step(&mut p, 6);
            let left = p.soft.pinches[0].pull;
            assert!(10.0 * left.x.length() + left.v.length() > 0.4, "{case}: it does not swing");
        }
    }
    assert!(bad.is_empty(), "{} of 96:\n{}", bad.len(), bad.join("\n"));
}

/// What of the duck and of its quilt is where it must not be, in the picture that was drawn last.
#[derive(Clone, Copy, Debug, Default)]
struct Slips {
    /// Pixels of its feet, of its trunk and the far wing, and of the near one, with some of the quilt above them.
    feet: usize,
    body: usize,
    wing: usize,
    /// Pixels of its eyes, and of its face above the mouth, that the quilt hides.
    eyes: usize,
    face: usize,
    /// So many hundredths of the upper half of its beak are hidden by the quilt; and pixels of that with some of the beak right
    /// above them and right below.
    beak: usize,
    split: usize,
}

/// (Afterwards there is only the duck itself in the rig, until it is bent again.)
fn found(p: &mut Pet, cloth: &[usize; 2]) -> Slips {
    let f = p.frame();
    let (w, h) = (f.body.w, f.body.h);
    let mut front = Canvas::new(w, h);
    let at = p.spot - p.corner();
    p.act.front(&mut front, &Cam::new(at.x, at.y, p.unit(), p.act.tilt()));
    let ask = |rig: &Rig, who: &dyn Fn(Part, Vec3, usize) -> [bool; 3]| -> Vec<[bool; 3]> {
        let part = |mat: u8| [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR].into_iter().find(|p| *p as u8 == mat).unwrap_or(Part::Tuft);
        let px = rig.fronts(w, h, |mat, at, paint| who(part(mat), at, paint.and_then(|p| p.skin.as_ref()).map_or(0, |t| t.bytes())).map(|b| b as u8 as f32));
        px.iter().zip(&front.px).map(|(p, f)| [0, 1, 2].map(|i| p[i] > 128 && f[3] == 0)).collect()
    };
    let trunk = |part: Part, at: Vec3| part == Part::Skin && at.y < look::NECK.y - 0.05 || part == Part::WingL;
    let eye = |part: Part, at: Vec3| part == Part::Skin && at.z > 0.0 && Vec2::new(at.x.abs() - look::EYE[0], at.y - look::EYE[1]).length() < 0.11;
    let a = ask(&p.rig, &|part, at, print| [cloth.contains(&print), matches!(part, Part::FootL | Part::FootR), trunk(part, at)]);
    let b = ask(&p.rig, &|part, _, _| [part == Part::BeakTop, matches!(part, Part::BeakTop | Part::BeakLow), part == Part::WingR]);
    p.rig.strip();
    let bare = ask(&p.rig, &|part, at, _| [part == Part::BeakTop, eye(part, at), part == Part::Skin && at.z > 0.1 && at.y > look::JAW.y + 0.10]);
    let mut o = Slips::default();
    let all = bare.iter().filter(|p| p[0]).count();
    o.beak = 100 - 100 * b.iter().zip(&bare).filter(|(b, d)| b[0] && d[0]).count() / all.max(1);
    for x in 0..w {
        let (mut under, mut run, mut above) = (false, 0, false);
        for k in (0..h).map(|y| y * w + x) {
            let quilt = a[k][0];
            under |= quilt;
            o.feet += (under && a[k][1]) as usize;
            o.body += (under && a[k][2]) as usize;
            o.wing += (under && b[k][2]) as usize;
            o.eyes += (quilt && bare[k][1]) as usize;
            o.face += (quilt && bare[k][2]) as usize;
            // Beak, quilt, beak.
            if b[k][1] {
                if above { o.split += run }
                (above, run) = (true, 0);
            } else if quilt { run += 1 } else { (above, run) = (false, 0) }
        }
    }
    o
}

/// From its jump into bed until it sleeps, when it covers itself up again at midnight, and from the moment it wakes up until it
/// jumps out: whatever is under the quilt is not to be seen, and its face looks out of it, with the upper half of its beak.
#[test]
fn whoever_is_under_the_quilt_stays_there_and_its_face_stays_out() {
    let cloth = cloth();
    let mut bad = vec![];
    for (with, skip, long) in [("night", 0.0, 19.0), ("short night", 0.0, 6.0), ("kicks night", 600.0, 7.0), ("morning day", 0.0, 6.5), ("groggy night", 0.0, 6.5)] {
        let mut p = Pet::new(7, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(700.0, 600.0);
        p.play(by_name("sleep", with).unwrap(), 0.0);
        let mut t = 0.0;
        let mut step = |p: &mut Pet, dt: f32| {
            t += dt;
            p.cues.clear();
            p.tick(dt, Now { unix: NOON.unix + t as f64, ..NOON });
            t
        };
        while step(&mut p, 0.25) < skip {}
        let evening = with == "night" || with == "short night";
        // It lies there, or sits: from the moment it has come down with all its weight until it jumps out. On its way there its
        // feet pass close by the quilt, not through it. Its near wing stays under that until it is up.
        let (mut flies, mut lies, mut up) = (false, !evening, !evening);
        for _ in 0..(long * 30.0) as usize {
            let t = step(&mut p, 1.0 / 30.0);
            for q in &p.cues {
                match q.sound {
                    Sound::DuangBelly if q.gain > 0.9 => lies = true,
                    Sound::Flap => (flies, lies) = (evening && q.gain > 0.42, false),
                    Sound::Thud => up = true,
                    _ => {}
                }
            }
            if !(lies || flies) || evening && p.asleep() { continue }
            let mut s = found(&mut p, &cloth);
            if !lies { s = Slips { feet: s.feet.saturating_sub(40), ..Slips::default() } }
            // (By the breadth of a thread the edge may lie over the beak that holds it.)
            if s.feet + s.body + s.eyes + s.face > 0 || s.wing > 0 && !up || s.beak > 10 || s.split > 3 { bad.push(format!("{with}, {t:.2} s: {s:?}")) }
        }
    }
    assert!(bad.is_empty(), "{} pictures:\n{}", bad.len(), bad.join("\n"));
}

/// It draws its feet into its feathers for the jump: they go in and come out below its belly, and no toes look out of that.
#[test]
fn no_toes_look_out_of_its_belly_when_it_jumps() {
    let mut bad = vec![];
    for with in ["night", "short night", "morning day", "groggy night"] {
        let mut p = Pet::new(7, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(700.0, 600.0);
        p.play(by_name("sleep", with).unwrap(), 0.0);
        let (mut n, mut flies, mut seen) = (0, None, 0);
        while flies.is_none_or(|m| n < m + 30) {
            n += 1;
            assert!(n < 900, "{with}: it never jumps");
            p.cues.clear();
            p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON });
            if flies.is_none() && p.cues.iter().any(|c| c.sound == Sound::Flap && c.gain > 0.42) { flies = Some(n) }
            if flies.is_none() { continue }
            let f = p.frame();
            let (w, h) = (f.body.w, f.body.h);
            let px = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::Skin as u8) as u8 as f32, (mat == Part::FootL as u8 || mat == Part::FootR as u8) as u8 as f32, 0.0]);
            seen += px.iter().filter(|p| p[1] > 128).count();
            // Belly, toes, belly.
            let mut toes = 0;
            for x in 0..w {
                let (mut run, mut above) = (0, false);
                for p in (0..h).map(|y| px[y * w + x]) {
                    if p[0] > 128 {
                        if above { toes += run }
                        (above, run) = (true, 0);
                    } else if p[1] > 128 { run += 1 } else { (above, run) = (false, 0) }
                }
            }
            if toes > 12 { bad.push(format!("{with}, {:.2} s: {toes}", n as f32 / 60.0)) }
        }
        assert!(seen > 500, "{with}: where are its feet?");
    }
    assert!(bad.is_empty(), "pixels of its toes on its belly: {bad:?}");
}

/// It lands right beside the bed: the wing on that side does not end in the quilt, but is down already.
#[test]
fn its_wing_does_not_go_into_the_quilt_as_it_lands() {
    let cloth = cloth();
    for with in ["morning day", "groggy night"] {
        let mut p = Pet::new(7, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(700.0, 600.0);
        p.play(by_name("sleep", with).unwrap(), 0.0);
        let (mut n, mut landed) = (0, None);
        while landed.is_none_or(|m| n < m + 15) {
            n += 1;
            assert!(n < 300, "{with}: it never lands");
            p.cues.clear();
            p.tick(1.0 / 30.0, Now { unix: NOON.unix + n as f64 / 30.0, ..NOON });
            if p.cues.iter().any(|c| c.sound == Sound::Step) { landed = Some(n) }
            if landed.is_none() { continue }
            let f = p.frame();
            let (w, h) = (f.body.w, f.body.h);
            let wing = |rig: &Rig| rig.fronts(w, h, |mat, _, paint| [(mat == Part::WingL as u8) as u8 as f32, paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| cloth.contains(&t.bytes())) as u8 as f32, 0.0]);
            let all = wing(&p.rig);
            p.rig.strip();
            let bare = wing(&p.rig);
            // Some of the wing is seen, and right below it the quilt hides the rest.
            let cut = (0..w * (h - 1)).filter(|k| all[*k][0] > 128 && all[k + w][1] > 128 && bare[k + w][0] > 128).count();
            assert!(cut <= 12, "{with}, {:.2} s: the quilt cuts {cut} columns of its wing", n as f32 / 30.0);
        }
    }
}

/// Its near wing goes under the quilt when it wakes up, and comes out beside it: the shade it had on the quilt goes away with it,
/// and does not come back.
#[test]
fn the_shade_of_its_wing_goes_with_the_wing() {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    p.spot = Vec2::new(700.0, 600.0);
    p.play(by_name("sleep", "morning day").unwrap(), 0.0);
    let cloth = cloth();
    let mut was: Option<f32> = None;
    for n in 0..60 {
        p.tick(1.0 / 30.0, Now { unix: NOON.unix + n as f64 / 30.0, ..NOON });
        if n < 34 { continue }
        let f = p.frame();
        let (w, h, px) = (f.body.w, f.body.h, f.body.px.to_vec());
        let quilt = p.rig.fronts(w, h, |_, _, paint| [paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| cloth.contains(&t.bytes())) as u8 as f32, 0.0, 0.0]);
        // Where the wing has lain.
        let at = p.spot - p.corner() + Vec2::new(-0.33, -0.80) * p.unit();
        let (mut sum, mut count) = (0.0, 0.0);
        for (k, c) in px.iter().enumerate() {
            let q = Vec2::new((k % w) as f32, (k / w) as f32);
            if quilt[k][0] > 250 && q.distance(at) < 0.13 * p.unit() { (sum, count) = (sum + c[1] as f32, count + 1.0) }
        }
        if count < 200.0 { continue }
        let light = sum / count;
        if let Some(was) = was { assert!(light > was - 5.0, "{:.2} s: from {was:.0} to {light:.0}", n as f32 / 30.0) }
        was = Some(light);
    }
    assert!(was.is_some(), "where is the quilt?");
}

/// Poked again and again it turns its back to us, and that altogether: its beak does not come through the folds of its neck.
#[test]
fn the_back_of_its_head_has_no_beak() {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    p.spot = Vec2::new(700.0, 600.0);
    p.play(by_name("sleep", "asleep night").unwrap(), 0.0);
    let mut n = 0;
    let mut step = |p: &mut Pet, k: usize| for _ in 0..k {
        n += 1;
        p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON });
    };
    step(&mut p, 60);
    let face = p.spot + Vec2::new(-0.25, -0.95) * p.unit();
    for _ in 0..5 {
        p.frame();
        assert!(p.pointer(Pointer::Down(face)), "nobody notices");
        step(&mut p, 5);
        p.pointer(Pointer::Up(face));
        step(&mut p, 37);
    }
    let seen: Vec<usize> = (0..20).map(|_| {
        step(&mut p, 15);
        let f = p.frame();
        let (w, h) = (f.body.w, f.body.h);
        p.rig.fronts(w, h, |mat, _, _| [(mat == Part::BeakTop as u8 || mat == Part::BeakLow as u8) as u8 as f32, 0.0, 0.0]).iter().filter(|p| p[0] > 100).count()
    }).collect();
    assert!(seen.iter().all(|n| *n == 0), "pixels of its beak: {seen:?}");
}

/// The colour of its plumage in the picture, wherever nothing lies over it: the median of red, of green and of blue. And how much
/// brighter (0 to 255) its right half is there than its left one.
fn plumage(p: &mut Pet) -> ([i32; 3], f32) {
    let f = p.frame();
    let (w, h, px) = (f.body.w, f.body.h, f.body.px.to_vec());
    let skin = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::Skin as u8) as u8 as f32, 0.0, 0.0]);
    let mut own: Vec<(usize, [u8; 4])> = (0..w * h).filter(|k| skin[*k][0] > 250 && px[*k][3] == 255).map(|k| (k % w, px[k])).collect();
    assert!(own.len() > 2000, "where is it?");
    let mid = own.iter().map(|c| c.0).sum::<usize>() / own.len();
    let half = |right: bool| { let (n, sum) = own.iter().filter(|c| (c.0 > mid) == right).fold((0, 0), |(n, sum), c| (n + 1, sum + c.1[1] as usize)); sum as f32 / n as f32 };
    let more = half(true) - half(false);
    (std::array::from_fn(|i| { own.sort_by_key(|c| c.1[i]); own[own.len() / 2].1[i] as i32 }), more)
}

/// Cream, with a glow on the side of the lamp: not the pink of a plucked one. That stands to its right at first, and then at the
/// near side of the bed.
#[test]
fn by_lamplight_it_is_still_a_white_duck() {
    for (with, at, side) in [("night", 3.4, 1.0), ("night", 14.5, -1.0), ("asleep night", 3.0, -1.0)] {
        let mut p = Pet::new(7, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(700.0, 600.0);
        p.play(by_name("sleep", with).unwrap(), 0.0);
        for n in 0..(at * 60.0) as usize { p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON }) }
        let ([r, g, b], right) = plumage(&mut p);
        assert!(r - g <= 20 && r - b <= 50, "{with}, {at} s: {r} {g} {b} is the colour of flesh");
        assert!(g >= if with.starts_with("asleep") { 205 } else { 225 }, "{with}, {at} s: {r} {g} {b} is no white any more");
        assert!(right * side > 1.0, "{with}, {at} s: its right half is brighter by {right}");
    }
}

/// The blue cord on the brim of its nightcap: from a little left of the middle of its head to far on its right, how many pixels
/// of blue lie above each other where the first ones come over the fleece.
fn cord(p: &mut Pet) -> Vec<usize> {
    let mid = p.where_is(Vec3::new(0.0, look::EYE[1] + 0.45, 0.4)) - p.corner();
    let u = p.unit();
    let f = p.frame();
    let (w, h, px) = (f.body.w, f.body.h, f.body.px.to_vec());
    let plain = prints::plain().bytes();
    let fleece = p.rig.fronts(w, h, |_, _, paint| [paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| t.bytes() == plain) as u8 as f32, 0.0, 0.0]);
    let blue = |x: usize, y: usize| { let c = px[y * w + x]; c[2] as i32 > c[0] as i32 + 10 };
    ((mid.x - 0.25 * u) as usize..(mid.x + 0.50 * u) as usize).map(|x| {
        let low = (0..(mid.y + 0.3 * u) as usize).rev().find(|y| fleece[y * w + x][0] > 200).expect("where is the brim?");
        (0..low).rev().skip_while(|y| !blue(x, *y)).take_while(|y| blue(x, *y)).count()
    }).collect()
}

#[test]
fn the_cord_on_its_cap_is_whole_and_as_thick_everywhere() {
    for size in 0..3 {
        let mut p = Pet::new(7, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.settings.size = size;
        p.spot = Vec2::new(700.0, 600.0);
        p.play(by_name("sleep", "night").unwrap(), 0.0);
        for n in 0..252 { p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON }) }
        let cord = cord(&mut p);
        let (least, most) = (cord.iter().min().unwrap(), cord.iter().max().unwrap());
        assert!(*least >= 2 && most - least <= 2 && (*most as f32) < 0.06 * p.unit(), "size {size}: {cord:?}");
    }
}

/// It pulls the cap down over its eyes: then its beak looks out below the brim, and does not come through the wool.
#[test]
fn over_its_eyes_the_cap_lies_on_its_beak() {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
    p.spot = Vec2::new(700.0, 600.0);
    p.play(by_name("sleep", "night").unwrap(), 0.0);
    let wool = [now(prints::stripes()).bytes(), prints::plain().bytes()];
    let mut bad = vec![];
    for n in 0..230 {
        p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, ..NOON });
        if n < 150 { continue }
        let f = p.frame();
        let (w, h) = (f.body.w, f.body.h);
        let px = p.rig.fronts(w, h, |mat, _, paint| [(mat == Part::BeakTop as u8 || mat == Part::BeakLow as u8) as u8 as f32, paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| wool.contains(&t.bytes())) as u8 as f32, 0.0]);
        let through: usize = (0..w).map(|x| {
            let mut brim = false;
            (0..h).rev().filter(|y| {
                let p = px[y * w + x];
                brim |= p[1] > 200;
                brim && p[0] > 100
            }).count()
        }).sum();
        if through > 0 { bad.push(format!("{:.2} s: {through}", n as f32 / 60.0)) }
    }
    assert!(bad.is_empty(), "pixels of its beak above the brim: {bad:?}");
}

/// A screen that is so wide and so high, and where the duck stands on it.
const DESK: [Vec2; 2] = [Vec2::new(1600.0, 900.0), Vec2::new(700.0, 600.0)];
const PHONE: [Vec2; 2] = [Vec2::new(390.0, 700.0), Vec2::new(195.0, 600.0)];

/// There, with this ahead of it.
fn begins(with: &str, [screen, at]: [Vec2; 2]) -> Pet {
    let mut p = Pet::new(7, NOON);
    p.areas = vec![Area { x: 0.0, y: 0.0, w: screen.x, h: screen.y, scale: 1.0 }];
    p.spot = at;
    p.play(by_name("sleep", with).unwrap(), 0.0);
    p
}
/// A 60th of a second later: the `n`th picture of it.
fn later(p: &mut Pet, n: &mut usize) {
    *n += 1;
    p.cues.clear();
    p.tick(1.0 / 60.0, Now { unix: NOON.unix + *n as f64 / 60.0, ..NOON });
}
/// Who is where in the picture that is due now: its width, and three times yes or no for each pixel. `who` is asked with the
/// part of the duck, the spot on that, and the paint if it is a prop.
fn who(p: &mut Pet, who: impl Fn(Option<Part>, Vec3, Option<&Paint>) -> [bool; 3]) -> (usize, Vec<[bool; 3]>) {
    let f = p.frame();
    let (w, h) = (f.body.w, f.body.h);
    let part = |mat: u8| [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR].into_iter().find(|p| *p as u8 == mat);
    (w, p.rig.fronts(w, h, |mat, at, paint| who(part(mat), at, paint).map(|b| b as u8 as f32)).into_iter().map(|p| [0, 1, 2].map(|i| p[i] > 128)).collect())
}
fn printed(paint: Option<&Paint>, with: &[usize]) -> bool {
    paint.and_then(|p| p.skin.as_ref()).is_some_and(|t| with.contains(&t.bytes()))
}

/// The cap comes down onto its head: that goes into it, and not through it.
#[test]
fn its_head_does_not_come_through_the_cap() {
    let wool = [now(prints::stripes()).bytes(), prints::plain().bytes()];
    let mut bad = vec![];
    for size in 0..3 {
        let begin = || {
            let mut p = begins("night", DESK);
            p.settings.size = size;
            (p, 0)
        };
        // When does it land? (Just after the bed's own puffs.)
        let (mut p, mut lands) = begin();
        while lands < 120 || !p.cues.iter().any(|c| c.sound == Sound::Puff) {
            later(&mut p, &mut lands);
            assert!(lands < 300, "size {size}: it has no cap");
        }
        let (mut p, mut n) = begin();
        while n < lands + 15 {
            later(&mut p, &mut n);
            // (Before that the cap is still beside it, or behind.)
            if n + 5 < lands { continue }
            let (w, px) = who(&mut p, |part, _, paint| [part == Some(Part::Skin), printed(paint, &wool), false]);
            // From below: its face, the brim, and from there on nothing but wool.
            let through: usize = (0..w).map(|x| {
                let mut brim = false;
                px[x..].iter().step_by(w).rev().filter(|p| {
                    brim |= p[1];
                    brim && p[0]
                }).count()
            }).sum();
            if through > 40 { bad.push(format!("size {size}, {:.2} s: {through}", n as f32 / 60.0)) }
        }
    }
    assert!(bad.is_empty(), "pixels of its head above the brim: {bad:?}");
}

/// Somebody taps on it while its cap is in its wing, in the air, or down over its eyes: it jumps into bed at once, and the cap
/// gets onto its head from there. It is never gone from one picture to the next, nor suddenly elsewhere; and as soon as it sits in
/// its bed it can see again.
#[test]
fn hurried_into_bed_it_does_not_lose_its_cap() {
    let wool = [now(prints::stripes()).bytes(), prints::plain().bytes()];
    let eye = |at: Vec3| at.z > 0.0 && (at.y - look::EYE[1]).abs() < 0.10 && (at.x.abs() - look::EYE[0]).abs() < 0.10;
    let mut bad = vec![];
    for at in [2.72, 2.80, 2.90, 3.00, 3.10, 3.20, 3.30, 3.45, 3.60, 3.75] {
        let (mut p, mut n) = (begins("night", DESK), 0);
        let tap = (at * 60.0) as usize;
        let mut was: Option<(usize, Vec2)> = None;
        while n < tap + 60 {
            later(&mut p, &mut n);
            if n == tap {
                let belly = p.spot - Vec2::Y * 0.8 * p.unit();
                p.frame();
                for e in [Pointer::Move(belly), Pointer::Down(belly), Pointer::Up(belly)] { p.pointer(e); }
            }
            if n < tap { continue }
            let (w, px) = who(&mut p, |part, at, paint| [printed(paint, &wool), part == Some(Part::Skin) && eye(at), false]);
            let all: Vec<usize> = (0..px.len()).filter(|k| px[*k][0]).collect();
            let mid = p.corner() + all.iter().map(|k| Vec2::new((k % w) as f32, (k / w) as f32)).sum::<Vec2>() / all.len().max(1) as f32;
            let when = format!("tapped after {at} s, {:.2} s later", (n - tap) as f32 / 60.0);
            if let Some((much, place)) = was {
                if all.len() < much * 3 / 4 - 20 { bad.push(format!("{when}: {} pixels of it, and there were {much}", all.len())) }
                if mid.distance(place) > 40.0 { bad.push(format!("{when}: it goes {:.0} pixels at once", mid.distance(place))) }
            }
            was = Some((all.len(), mid));
            if n == tap + 48 {
                let sees = px.iter().filter(|p| p[1]).count();
                if sees < 200 { bad.push(format!("{when}: it is still over its eyes, {sees}")) }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// In the evening and for a nap, in a hurry or not: nothing is to be seen of the bed before it falls from the sky. It comes down
/// and never up again; only when it has landed its rug spreads out, for the bed's shade is on that. And then it hops until it
/// stands, whatever the duck does meanwhile.
#[test]
fn the_bed_falls_from_the_sky_and_is_nowhere_before() {
    let (ticking, braid) = ([now(prints::ticking()).bytes()], [now(prints::braid(bits::rug_half(), &|_| 0.0)).bytes()]);
    let mut bad = vec![];
    for (name, with, place) in [("evening", "night", DESK), ("in a hurry", "short night", DESK), ("nap", "day", DESK), ("phone", "night", PHONE)] {
        let (mut p, mut n, mut lands, mut was, mut rugs) = (begins(with, place), 0, None, [None::<f32>; 2], 0);
        while lands.is_none_or(|m| n < m + 48) {
            later(&mut p, &mut n);
            assert!(n < 240, "{name}: it never comes");
            if p.cues.iter().any(|c| c.sound == Sound::Bed) { lands = Some(n) }
            let (w, px) = who(&mut p, |_, _, paint| {
                let rug = printed(paint, &braid);
                [paint.is_some() && !rug, printed(paint, &ticking), rug]
            });
            let row = |k: usize| p.corner().y + (k / w) as f32;
            // The lowest of it, and where its pillow is the highest.
            let now = [px.iter().rposition(|p| p[0]).map(row), px.iter().position(|p| p[1]).map(row)];
            let rug = px.iter().filter(|p| p[2]).count();
            rugs += rug;
            let t = n as f32 / 60.0;
            match lands {
                None => {
                    if was[0].is_some_and(|a| now[0].is_none_or(|b| b < a - 4.0)) { bad.push(format!("{name}, {t:.2} s: it is up from {:?} to {:?}", was[0], now[0])) }
                    if rug > 0 { bad.push(format!("{name}, {t:.2} s: {rug} pixels of its rug, and it is still in the air")) }
                }
                // (What is soft comes down last.)
                Some(m) if n > m + 8 => if let [Some(a), Some(b)] = [was[1], now[1]] {
                    if (a - b).abs() > 7.0 { bad.push(format!("{name}, {t:.2} s: its pillow jumps by {} pixels", b - a)) }
                },
                _ => {}
            }
            was = now;
        }
        assert!(rugs > 0, "{name}: where is its rug?");
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// On a narrow screen it stands right before the place where the bed comes down: that comes down behind it, and no post of it
/// goes through between us and its face.
#[test]
fn the_falling_bed_does_not_hide_its_face_on_a_narrow_screen() {
    let face = |part: Option<Part>, at: Vec3| part == Some(Part::BeakTop) || part == Some(Part::Skin) && at.z > 0.1 && at.y > look::JAW.y + 0.10;
    let mut bad = vec![];
    for (screen, size, with) in [[390.0, 700.0], [360.0, 640.0]].into_iter().flat_map(|s| [(s, 0, "night"), (s, 1, "night"), (s, 2, "night"), (s, 1, "short night")]) {
        let (mut p, mut n, mut lands) = (begins(with, [screen.into(), Vec2::new(0.5 * screen[0], screen[1] - 90.0)]), 0, None);
        p.settings.size = size;
        while lands.is_none_or(|m| n < m + 15) {
            later(&mut p, &mut n);
            assert!(n < 240, "{screen:?}: it never comes");
            if p.cues.iter().any(|c| c.sound == Sound::Bed) { lands = Some(n) }
            if n % 3 != 0 { continue }
            let (w, seen) = who(&mut p, |part, at, _| [face(part, at), false, false]);
            p.rig.strip();
            let all = p.rig.fronts(w, seen.len() / w, |mat, at, _| [face([Part::Skin, Part::BeakTop].into_iter().find(|p| *p as u8 == mat), at) as u8 as f32, 0.0, 0.0]);
            let hidden = all.iter().zip(&seen).filter(|(a, s)| a[0] > 128 && !s[0]).count();
            if hidden > 20 { bad.push(format!("{with} on {screen:?}, size {size}, {:.2} s: {hidden}", n as f32 / 60.0)) }
        }
    }
    assert!(bad.is_empty(), "pixels of its face behind the bed:\n{}", bad.join("\n"));
}

/// When its cap is not on its head, one looks into it, and not through it.
#[test]
fn nobody_looks_through_its_cap() {
    use stage::{Cap, Stage};
    let (mut rig, soft, cam) = (Rig::new(), Soft::default(), Cam::new(200.0, 500.0, 100.0, tilt()));
    let kit = Kit::new(&rig, false, Scene::Asleep);
    // The middle of its brim, from the top of the head.
    let brim = Vec3::new(0.0, -0.34, -0.03);
    for lean in [-0.7f32, -1.0, -1.3] {
        // High up in the air, its opening to us.
        let place_of = Affine3A::from_translation(Vec3::new(0.0, 3.2, 0.0)) * Affine3A::from_rotation_x(lean);
        let cap = place_of * Affine3A::from_translation(-brim);
        for (what, cap) in [("on its way", Cap::Near(cap)), ("in the bed", Cap::Bed(place().inverse() * cap))] {
            rig.bend(&lying(), &soft, &cam);
            rig.pin(&lying(), &soft);
            kit.perform(&mut rig, &cam, &Moment { pull: LOOSE, ..Moment::default() }, &Stage { cap, ..Stage::default() });
            let px = rig.fronts(400, 560, |_, _, _| [1.0; 3]);
            let open = (0..80).filter(|k| {
                let (r, a) = (0.30 * (*k as f32 / 80.0).sqrt(), *k as f32 * 2.4);
                let q = cam.at(place_of.transform_point3(Vec3::new(r * a.cos(), 0.0, r * a.sin())));
                px[q.y as usize * 400 + q.x as usize][3] < 200
            }).count();
            assert!(open == 0, "{what}, leaning by {lean}: nothing at {open} of 80 places in it");
        }
    }
}

/// The pompom hangs on the end of the cap: from no side does one look through between the two.
#[test]
fn its_pompom_is_sewn_on() {
    use stage::{Cap, Stage};
    let (mut rig, soft, cam) = (Rig::new(), Soft::default(), Cam::new(200.0, 500.0, 100.0, tilt()));
    let kit = Kit::new(&rig, false, Scene::Asleep);
    let mid = |p: &[Vec3]| p.iter().sum::<Vec3>() / p.len() as f32;
    // The middle of the wool, ring after ring to its end, and that of the pompom.
    let (wool, pom) = (&kit.cap[0].0.pos, mid(&kit.cap[3].0.pos));
    let line: Vec<Vec3> = wool.chunks(27).skip(wool.len() / 27 - 4).map(mid).chain([pom]).collect();
    let mut bad = vec![];
    for turn in 0..12 {
        for lean in [-1.2f32, -0.4, 0.4, 1.2] {
            let cap = Affine3A::from_translation(Vec3::Y * 2.6) * Affine3A::from_rotation_x(lean) * Affine3A::from_rotation_y(turn as f32 * TAU / 12.0) * Affine3A::from_translation(-pom);
            rig.bend(&lying(), &soft, &cam);
            rig.pin(&lying(), &soft);
            kit.perform(&mut rig, &cam, &Moment { pull: LOOSE, ..Moment::default() }, &Stage { cap: Cap::Near(cap), ..Stage::default() });
            let px = rig.fronts(400, 560, |_, _, _| [1.0; 3]);
            let open = line.windows(2).flat_map(|l| {
                let [a, b] = [l[0], l[1]].map(|p| cam.at(cap.transform_point3(p)));
                let across = (b - a).perp().normalize_or_zero() * 100.0;
                (0..=50).map(move |i| a.lerp(b, (i / 5) as f32 / 10.0) + across * (0.025 * (i % 5) as f32 - 0.05))
            }).filter(|q| px[q.y as usize * 400 + q.x as usize][3] < 200).count();
            if open > 0 { bad.push(format!("turned by {turn}/12, leaning by {lean}: nothing at {open} places")) }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The middle of its near wing in the picture that is due now, that of its far eye (desktop pixels), and how many pixels the
/// wing has.
fn wing_and_eye(p: &mut Pet) -> (Vec2, Vec2, usize) {
    let eye = |at: Vec3| at.z > 0.0 && at.truncate().distance(Vec2::from(look::EYE)) < 0.10;
    let (w, px) = who(p, |part, at, _| [part == Some(Part::WingR), part == Some(Part::Skin) && eye(at), false]);
    let mid = |i: usize| {
        let all: Vec<usize> = (0..px.len()).filter(|k| px[*k][i]).collect();
        (p.corner() + all.iter().map(|k| Vec2::new((k % w) as f32, (k / w) as f32)).sum::<Vec2>() / all.len().max(1) as f32, all.len())
    };
    (mid(0).0, mid(1).0, mid(0).1)
}

/// Asleep, its near wing lies on the quilt. Fingers draw at that, and at nothing else: it goes along with them and not into the
/// quilt, its head stays on the pillow, and let go it swings back.
#[test]
fn asleep_a_hand_draws_at_its_wing_and_not_at_its_head() {
    let mut bad = vec![];
    for way in [Vec2::new(-0.8, 0.5), Vec2::new(0.6, -0.65), Vec2::new(0.0, 0.7), Vec2::new(-0.2, -0.8)] {
        // The one in the hand, and another one that nobody touches.
        let [(mut a, mut n), (mut b, mut m)] = [0, 1].map(|_| (begins("asleep night", DESK), 0));
        let ([mut far, mut back, mut left], mut least) = ([0.0f32; 3], f32::MAX);
        let mut from = Vec2::ZERO;
        while n < 60 * 5 {
            later(&mut a, &mut n);
            later(&mut b, &mut m);
            if n == 60 {
                from = wing_and_eye(&mut a).0;
                for e in [Pointer::Move(from), Pointer::Down(from)] { a.pointer(e); }
            }
            if (60..84).contains(&n) { a.pointer(Pointer::Move(from + way * a.unit() * ((n - 60) as f32 / 24.0))); }
            if n == 120 { a.pointer(Pointer::Up(from + way * a.unit())); }
            if n < 84 || n % 3 > 0 { continue }
            let [x, y] = [&mut a, &mut b].map(wing_and_eye);
            let (goes, head) = ((x.0 - y.0).dot(way.normalize()), x.1.distance(y.1));
            match n {
                ..=120 => {
                    far = goes;
                    if head > 2.5 { bad.push(format!("drawn {way}, {n}: its head goes {head:.1} pixels")) }
                }
                121..=160 => back = back.min(goes),
                _ => left = left.max(if n > 220 { x.0.distance(y.0) } else { 0.0 }),
            }
            least = least.min(x.2 as f32 / y.2 as f32);
        }
        if far < 8.0 { bad.push(format!("drawn {way} it goes {far:.1} pixels")) }
        if back > -1.0 { bad.push(format!("let go from {way} it does not swing: {back:.1}")) }
        if left > 1.0 { bad.push(format!("let go from {way} it is {left:.1} pixels beside its place")) }
        if least < 0.6 { bad.push(format!("drawn {way} there is only {least:.2} of it")) }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Sitting in bed, before the quilt is up in the evening and when that is off in the morning, it has a wing at its side: small and
/// round, and not the thin edge of one.
#[test]
fn sitting_in_bed_it_shows_us_a_round_wing() {
    let mut bad = vec![];
    for (when, with, from, to) in [("evening", "night", 10.15, 11.5), ("morning", "morning day", 3.75, 4.75)] {
        let (mut p, mut n) = (begins(with, DESK), 0);
        while (n as f32) < to * 60.0 {
            later(&mut p, &mut n);
            if (n as f32) < from * 60.0 || n % 6 > 0 { continue }
            let (w, px) = who(&mut p, |part, _, _| [part == Some(Part::WingR), false, false]);
            let all: Vec<Vec2> = (0..px.len()).filter(|k| px[*k][0]).map(|k| Vec2::new((k % w) as f32, (k / w) as f32)).collect();
            let mid = all.iter().sum::<Vec2>() / all.len().max(1) as f32;
            let [xx, yy, xy] = all.iter().map(|q| *q - mid).fold([0.0; 3], |s, d| [s[0] + d.x * d.x, s[1] + d.y * d.y, s[2] + d.x * d.y]);
            // How wide it is against its length.
            let (half, more) = ((xx + yy) / 2.0, ((xx - yy) / 2.0).hypot(xy));
            let round = ((half - more) / (half + more)).sqrt();
            if round < 0.52 { bad.push(format!("{when}, {:.2} s: {round:.2} as wide as it is long, {} pixels", n as f32 / 60.0, all.len())) }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// That wing lies on the mattress. As it sits up, and before it jumps out of bed, the duck is pressed flat for a moment: its wing
/// does not sink into the mattress then, so that the piping of that would lie across it.
#[test]
fn sitting_in_bed_it_does_not_put_its_wing_through_the_mattress() {
    let (cloth, mut bad) = (cloth(), vec![]);
    for (when, with, from, to) in [("morning", "morning day", 3.55, 5.0), ("woken too early", "groggy night", 2.1, 4.0)] {
        let (mut p, mut n, mut most) = (begins(with, DESK), 0, 0);
        while (n as f32) < to * 60.0 {
            later(&mut p, &mut n);
            if (n as f32) < from * 60.0 { continue }
            let (w, bed) = who(&mut p, |_, _, paint| [paint.is_some() && !printed(paint, &cloth), false, false]);
            // The same picture without the bed.
            p.rig.strip();
            let bare = p.rig.fronts(w, bed.len() / w, |mat, _, _| [(mat == Part::WingR as u8) as u8 as f32, 0.0, 0.0]);
            most = most.max(bare.iter().filter(|q| q[0] > 200).count());
            // (A corner of it always does, a dozen pixels.)
            let sunk = (0..bed.len()).filter(|k| bed[*k][0] && bare[*k][0] > 200).count();
            if sunk > 30 { bad.push(format!("{when}, {:.2} s: {sunk}", n as f32 / 60.0)) }
        }
        assert!(most > 300, "{when}: where is its wing? {most}");
    }
    assert!(bad.is_empty(), "pixels of its wing that the bed hides:\n{}", bad.join("\n"));
}

/// It kicks its quilt off, and a hand draws that up again, bit by bit: its near wing lies on the quilt, or goes under the edge of
/// it, but never right through the cloth.
#[test]
fn its_wing_does_not_go_through_the_quilt_that_a_hand_draws_up() {
    let (cloth, mut p, mut n) = (cloth(), begins("kicks night", DESK), 0);
    // The triangles of the duck without those of that wing, and all of them.
    let count = |part: Part| p.rig.flesh(part).idx.len() as u32 / 3;
    let [before, wing, after] = [&[Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL][..], &[Part::WingR], &[Part::FootL, Part::FootR, Part::Tuft]].map(|l| l.iter().map(|q| count(*q)).sum::<u32>());
    let all: Rc<[u32]> = (0..before + wing + after).collect();
    let rest: Rc<[u32]> = all.iter().copied().filter(|t| !(before..before + wing).contains(t)).collect();
    let (mut bad, mut most) = (vec![], 0);
    let mut look = |p: &mut Pet, n: usize, what: &str| {
        let ask = |part: Option<Part>, paint: Option<&Paint>| [part == Some(Part::WingR), printed(paint, &cloth), false];
        let (w, seen) = who(p, |part, _, paint| ask(part, paint));
        let again = |rig: &Rig| rig.fronts(w, seen.len() / w, |mat, _, paint| ask((mat == Part::WingR as u8).then_some(Part::WingR), paint).map(|b| b as u8 as f32));
        p.rig.veil(&rest);
        let quilt = again(&p.rig);
        p.rig.strip();
        p.rig.veil(&all);
        let bare = again(&p.rig);
        // Wing here and quilt there; but the quilt goes on behind that wing, and the wing behind that quilt.
        let through = |a: usize, b: usize| seen[a][0] && seen[b][1] && quilt[a][1] > 250 && bare[b][0] > 250;
        let cut = (0..seen.len() - w - 1).filter(|k| [k + 1, k + w].iter().any(|q| through(*k, *q) || through(*q, *k))).count();
        most = most.max(seen.iter().filter(|p| p[0]).count());
        if cut > 4 { bad.push(format!("{what}, {:.2} s: {cut}", n as f32 / 60.0)) }
    };
    while n < 72 {
        later(&mut p, &mut n);
        if n % 2 == 0 { look(&mut p, n, "the kick") }
    }
    while n < 240 { later(&mut p, &mut n) }
    let hand = |p: &Pet, up: f32| p.spot + Vec2::new(0.55 - 0.64 * up, -0.45 - 0.77 * up) * p.unit();
    p.pointer(Pointer::Down(hand(&p, 0.0)));
    for k in 1..=25 {
        // A bit further, and then it keeps still.
        for i in 1..=30 {
            let up = 0.04 * (k as f32 - 1.0 + (i as f32 / 10.0).min(1.0));
            p.pointer(Pointer::Move(hand(&p, up)));
            later(&mut p, &mut n);
        }
        look(&mut p, n, &format!("held at {:.2}", 0.04 * k as f32));
    }
    p.pointer(Pointer::Up(hand(&p, 1.0)));
    for _ in 0..24 {
        for _ in 0..3 { later(&mut p, &mut n) }
        look(&mut p, n, "let go");
    }
    assert!(most > 1500, "where is its wing? {most}");
    assert!(bad.is_empty(), "the edge along which its wing goes through the quilt, in pixels:\n{}", bad.join("\n"));
}

/// On its way under the quilt its near wing gets there altogether: no tip of it is gone from one picture to the next.
#[test]
fn its_wing_goes_all_the_way_under_the_quilt() {
    let (mut p, mut n, mut was) = (begins("morning day", DESK), 0, usize::MAX);
    while was > 0 {
        later(&mut p, &mut n);
        assert!(n < 120, "it stays out");
        if n < 60 { continue }
        let (_, px) = who(&mut p, |part, _, _| [part == Some(Part::WingR), false, false]);
        let now = px.iter().filter(|p| p[0]).count();
        assert!(now > 0 || was < 60, "{:.2} s: {was} pixels of it are gone at once", n as f32 / 60.0);
        was = now;
    }
}

/// Put away in the middle of it, on its way under the quilt or out from there: when the bed is gone, its feet are there.
#[test]
fn it_has_feet_as_soon_as_its_bed_is_gone() {
    let bed = [cloth()[0], cloth()[1], now(prints::wood()).bytes()];
    let mut bad = vec![];
    for (with, at) in [("night", 9.95), ("night", 10.6), ("night", 11.6), ("night", 12.6), ("morning day", 1.8), ("morning day", 2.4), ("morning day", 3.0), ("morning day", 3.6)] {
        let (mut p, mut n) = (begins(with, DESK), 0);
        let hides = (at * 60.0) as usize;
        while n < hides { later(&mut p, &mut n) }
        p.command(crate::menu::id::HIDE);
        let mut gone = 0;
        while n < hides + 27 {
            later(&mut p, &mut n);
            let (_, px) = who(&mut p, |part, _, paint| [matches!(part, Some(Part::FootL | Part::FootR)), printed(paint, &bed), false]);
            let [feet, rest] = [0, 1].map(|i| px.iter().filter(|p| p[i]).count());
            if rest > 60 { continue }
            gone += 1;
            if feet < 300 { bad.push(format!("{with}, {:.2} s: {feet}", n as f32 / 60.0)) }
        }
        assert!(gone > 3, "{with}, {at} s: the bed stays");
    }
    assert!(bad.is_empty(), "pixels of its feet:\n{}", bad.join("\n"));
}

/// Put away while its bed is still up in the air, or not there at all yet: that goes from where it is, and does not come down for
/// it. In the morning it is the same with a bed that is half gone already.
#[test]
fn a_bed_that_is_put_away_goes_from_where_it_is() {
    let mut bad = vec![];
    for (with, at) in [("night", 1.40), ("night", 1.60), ("night", 1.75), ("morning day", 7.50)] {
        let (mut p, mut n, mut was) = (begins(with, DESK), 0, None);
        let hides = (at * 60.0) as usize;
        while n < hides + 24 {
            if n == hides { p.command(crate::menu::id::HIDE) }
            later(&mut p, &mut n);
            if n < hides { continue }
            let (w, px) = who(&mut p, |_, _, paint| [paint.is_some(), false, false]);
            // How much there is of it, and how far down it goes.
            let much = px.iter().filter(|p| p[0]).count();
            let low = px.iter().rposition(|p| p[0]).map_or(0.0, |k| p.corner().y + (k / w) as f32);
            let (most, floor) = *was.get_or_insert((much, low));
            if much > most + most / 4 + 40 || much > 0 && low > floor + 20.0 { bad.push(format!("{with}, {:.2} s: {much} pixels of it, down to {low}; it was {most}, down to {floor}", n as f32 / 60.0)) }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Food is there, or somebody plays with it: up at once. Its belly does not come through the quilt for that, not in one picture;
/// and a quilt that it has kicked off lies where it is, and does not jump back to its chin.
#[test]
fn called_out_of_bed_it_leaves_the_quilt_as_it_is() {
    let cloth = cloth();
    let mut bad = vec![];
    for (with, at) in [("asleep", 1.0), ("kicks", 2.5)] {
        let mut p = begins(with, DESK);
        let night = |n: usize| Now { unix: NOON.unix + n as f64 / 60.0, hour: 3, ..NOON };
        let (calls, mut was, mut flies) = ((at * 60.0) as usize, None::<f32>, false);
        for n in 1..calls + 90 {
            p.cues.clear();
            p.tick(1.0 / 60.0, night(n));
            if n == calls { p.command(crate::menu::id::SNACK) }
            if n < calls { continue }
            flies |= p.cues.iter().any(|c| c.sound == Sound::Flap);
            if flies { break }
            let t = n as f32 / 60.0;
            let (w, px) = who(&mut p, |_, _, paint| [printed(paint, &cloth), false, false]);
            let top = p.corner().y + (px.iter().position(|p| p[0]).unwrap() / w) as f32;
            if was.is_some_and(|a| top < a - 6.0) { bad.push(format!("{with}, {t:.2} s: the quilt is up by {:.0} pixels", was.unwrap() - top)) }
            was = Some(top);
            let s = found(&mut p, &cloth);
            if s.body > 0 { bad.push(format!("{with}, {t:.2} s: {} pixels of its body in the quilt", s.body)) }
        }
        assert!(flies, "{with}: it does not get up");
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Drawn at and let go, its face swings back into the pillow: that gives way. And its belly sinks with the hem of the quilt:
/// that leaves no hole at its chin.
#[test]
fn the_pillow_never_shows_in_its_face() {
    let (ticking, quilt) = ([now(prints::ticking()).bytes()], cloth());
    // How it begins, at what hour, seconds until a hand draws at it; from where and where to (from its spot, right and up): by
    // the cheek, the chin, the belly; and the belly while it is being covered up.
    let pulls = [
        ("asleep", 1, 0.6, [-0.77, 0.80], [0.60, 1.60]),
        ("asleep", 1, 0.6, [-0.50, 1.35], [0.90, 1.80]),
        ("asleep", 1, 0.6, [0.10, 0.75], [0.10, 1.90]),
        ("asleep", 1, 0.6, [0.10, 1.10], [0.30, 2.20]),
        ("night", 22, 12.9, [0.00, 0.60], [0.00, 1.75]),
        ("night", 22, 13.2, [0.00, 1.00], [0.00, 2.15]),
    ];
    let mut bad = vec![];
    for (with, hour, wait, from, to) in pulls {
        let (mut p, mut n) = (begins(with, DESK), 0);
        p.settings.size = 2;
        let mut go = |p: &mut Pet| {
            n += 1;
            p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, hour, ..NOON });
        };
        for _ in 0..(wait * 60.0) as usize { go(&mut p) }
        // Pixels of the pillow, or of nothing (there the still picture shows, with all of the pillow), between plumage and
        // plumage, or between that and the quilt to its right.
        let shows = |p: &mut Pet| {
            let (w, px) = who(p, |part, _, paint| [part == Some(Part::Skin), !printed(paint, &ticking), printed(paint, &quilt)]);
            let near = |at: usize, dx: i32, dy: i32, what: usize| (1..=24).any(|k| {
                let (x, y) = ((at % w) as i32 + k * dx, (at / w) as i32 + k * dy);
                x >= 0 && y >= 0 && x < w as i32 && px.get(y as usize * w + x as usize).is_some_and(|p| p[what])
            });
            (0..px.len()).filter(|i| !px[*i][1] && (near(*i, -1, 0, 0) && (near(*i, 1, 0, 0) || near(*i, 1, 0, 2)) || near(*i, 0, -1, 0) && near(*i, 0, 1, 0))).count()
        };
        let rest = shows(&mut p);
        let hand = |p: &Pet, at: [f32; 2]| p.spot + Vec2::new(at[0], -at[1]) * p.unit();
        p.pointer(Pointer::Down(hand(&p, from)));
        for i in 1..=36 {
            let k = (i as f32 / 15.0).min(1.0);
            p.pointer(Pointer::Move(hand(&p, from).lerp(hand(&p, to), k)));
            go(&mut p);
        }
        p.pointer(Pointer::Up(hand(&p, to)));
        let seen: Vec<usize> = (0..30).map(|_| { go(&mut p); shows(&mut p) }).collect();
        let worst = seen.into_iter().max().unwrap();
        if worst > rest + 2 { bad.push(format!("{with}, drawn at {from:?}: {worst} pixels of the pillow; at rest {rest}")) }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Touched, its chest does not shine through the quilt before anybody has drawn it out of there.
#[test]
fn the_first_touch_draws_no_line_on_the_quilt() {
    let quilt = cloth();
    let mut bad = vec![];
    for size in 0..3 {
        for (at, by) in [([0.1, 1.1], [0.0, -0.3]), ([0.1, 1.1], [-0.3, -0.3]), ([0.0, 0.95], [0.3, -0.3]), ([0.2, 0.8], [0.0, 0.3])] {
            let (mut p, mut n) = (begins("asleep", DESK), 0);
            p.settings.size = size;
            let mut go = |p: &mut Pet| {
                n += 1;
                p.tick(1.0 / 60.0, Now { unix: NOON.unix + n as f64 / 60.0, hour: 1, ..NOON });
            };
            for _ in 0..90 { go(&mut p) }
            // Pixels of its plumage with the quilt close above and below them.
            let line = |p: &mut Pet| {
                let (w, px) = who(p, |part, _, paint| [part == Some(Part::Skin), printed(paint, &quilt), false]);
                let cloth = |at: usize, dy: i32| (1..=8).any(|k| px.get((at as i32 + dy * k * w as i32) as usize).is_some_and(|p| p[1]));
                (0..px.len()).filter(|i| px[*i][0] && cloth(*i, -1) && cloth(*i, 1)).count()
            };
            let rest = line(&mut p);
            let hand = |p: &Pet, k: f32| p.spot + Vec2::new(at[0] + by[0] * k, -at[1] - by[1] * k) * p.unit();
            assert!(p.pointer(Pointer::Down(hand(&p, 0.0))));
            let seen: Vec<usize> = (0..60).map(|i| {
                go(&mut p);
                p.pointer(if i < 30 { Pointer::Move(hand(&p, (i as f32 / 12.0).min(1.0))) } else { Pointer::Up(hand(&p, 1.0)) });
                line(&mut p)
            }).collect();
            if seen.iter().any(|k| *k > rest + 3) { bad.push(format!("size {size}, touched at {at:?}, drawn by {by:?}: {seen:?} pixels, at rest {rest}")) }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// There are three ways to draw it. As long as somebody sleeps in it quietly, most of it is a photograph; when the quilt moves, all that lies
/// on it and its near side are drawn anew; and so is what can be in the way of somebody who gets in and out. Where one of them takes over
/// from another nothing may jump: the lamp stands before that side, and a corner of the quilt hangs down behind it.
#[test]
fn it_is_the_same_bed_however_it_is_drawn() {
    let (mut rig, soft, cam) = (Rig::new(), Soft::default(), Cam::new(440.5, 420.5, 200.0, tilt()));
    let whole = stage::Stage { slippers: Some([Affine3A::IDENTITY; 2]), cap: stage::Cap::On(Affine3A::IDENTITY), body: 1.0, head: 1.0, ..Default::default() };
    let lamp = cam.at(place().transform_point3(bulb()));
    let mut bad = vec![];
    // (By day, by the light of the lamp, and when that is turned down for the night: then the photograph is mixed of two.)
    for (night, burns) in [(false, 1.0), (true, 1.0), (true, 0.7), (true, 0.4)] {
        let mut kit = Kit::new(&rig, night, Scene::Asleep);
        kit.between(lights_at(night), burns);
        let mut picture = |pull: f32, gets_in: bool| {
            let (mut c, now) = (Canvas::new(880, 640), Moment { pull, ..Moment::default() });
            rig.bend(&lying(), &soft, &cam);
            rig.pin(&lying(), &soft);
            if gets_in { kit.perform(&mut rig, &cam, &now, &whole) } else { kit.draw(&mut rig, &cam, &now) }
            for front in [false, true] {
                if front { rig.draw(&mut crate::raster::Raster::new(c.w, c.h), &mut c.px, &lying(), true, cam.unit) }
                if gets_in { kit.scenery(&mut c, &cam, &whole, front, false) } else { kit.still(&mut c, &cam, front) }
            }
            c
        };
        let quiet = picture(0.0, false);
        // Its near side is that of the photograph, all along to where the quilt hangs down over it.
        let mut still = Canvas::new(quiet.w, quiet.h);
        for front in [false, true] { kit.still(&mut still, &cam, front) }
        let by = (0..60).map(|k| {
            let at = cam.at(place().transform_point3(Vec3::new(-HALF - 0.04, 0.34, -0.30 + 0.01 * k as f32)));
            let i = at.y as usize * quiet.w + at.x as usize;
            (0..3).map(|c| quiet.px[i][c].abs_diff(still.px[i][c])).max().unwrap()
        }).max().unwrap();
        if by > 2 { bad.push(format!("night: {night}, the lamp at {burns}: along its near side there is another colour, by {by}")) }
        // (Whoever gets in has the quilt off: then it is only around the lamp that all has to be the same.)
        for (how, c, far) in [("the quilt moves", picture(1e-4, false), f32::MAX), ("somebody gets in", picture(LOOSE, true), 0.45 * cam.unit)] {
            // (An edge may be a pixel further: only where nothing like it is beside it there is something else.)
            let alike = |i: usize, j: usize| (0..3).all(|k| quiet.px[i][k].abs_diff(c.px[j][k]) <= 48);
            let other = (0..c.px.len()).filter(|i| quiet.px[*i][3] == 255 && Vec2::new((i % c.w) as f32, (i / c.w) as f32).distance(lamp) < far);
            let other = other.filter(|i| !(0..9).any(|k| (i + k % 3 + k / 3 * c.w).checked_sub(1 + c.w).is_some_and(|j| j < c.px.len() && alike(*i, j)))).count();
            if other > 60 { bad.push(format!("night: {night}, the lamp at {burns}, when {how}: {other} pixels are not those of the bed it sleeps in quietly")) }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Made little by little it is the very same bed; and that takes as many steps as whoever waits for it reckons with.
#[test]
fn a_bed_made_little_by_little_is_the_same_bed() {
    let (rig, cam) = (Rig::new(), Cam::new(220.3, 210.6, 100.0, tilt()));
    let (mut work, mut steps) = (Kit::slowly(&rig, lights_at(true), 1.0), 1);
    let mut kit = loop {
        if let Some(k) = work.go() { break k }
        steps += 1;
    };
    assert_eq!(steps, STEPS);
    let more = (0..).map_while(|n| kit.more(&rig, cam.unit, &daylight(), true, -stage::seen_at(Vec3::ZERO), n));
    assert_eq!(more.sum::<usize>(), MORE);
    kit.lies();
    let once = Kit::new(&rig, true, Scene::Asleep);
    let [a, b] = [&kit, &once].map(|k| [false, true].map(|front| {
        let mut c = Canvas::new(480, 360);
        k.still(&mut c, &cam, front);
        c.px.to_vec()
    }));
    assert!(a == b, "what stands still");
    let moves = |k: &Kit| k.soft.iter().chain(&k.rest).chain(&k.small).chain(&k.wing).chain(k.cap.iter().map(|c| &c.1)).map(|t| (t.m.pos.clone(), t.m.col.clone(), t.sees.clone())).collect::<Vec<_>>();
    assert!(moves(&kit) == moves(&once), "what moves");
    assert!((&kit.shade, &kit.ease) == (&once.shade, &once.ease), "what the duck needs");
}

/// Called away on its way to bed, or when it grows light just then: the bed has not been there yet, so there is nothing to put away.
#[test]
fn no_bed_shows_up_after_it_has_been_called_away() {
    let quilt = cloth();
    for (goes, away) in [(id::BED, id::EAT), (id::EVENING, id::MORNING)] {
        let (mut p, mut n) = (Pet::new(7, NOON), 0);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: DESK[0].x, h: DESK[0].y, scale: 1.0 }];
        (p.spot, p.home, p.memory.born) = (DESK[1], DESK[1], 1.0);
        p.play(by_name("idle", "").unwrap(), 0.0);
        for i in 0..150 {
            if i == 30 { p.command(goes) }
            if i == 75 {
                assert_eq!(p.doing(), "sleep");
                p.command(away);
            }
            later(&mut p, &mut n);
            let cloth = who(&mut p, |_, _, paint| [printed(paint, &quilt), false, false]).1.iter().filter(|q| q[0]).count();
            assert!(cloth == 0, "{goes}, then {away}: {cloth} pixels of the quilt in picture {i}");
        }
    }
}

/// On a telephone it becomes smaller while it goes to its bed, so that all of that has room. The photographs of the bed are taken on
/// the way, for the size that it is going to have: taken again when it lands, everything would stand still for a moment. That holds
/// where the way is no more than a step, too.
#[test]
fn its_photographs_are_taken_for_the_size_it_is_going_to_have() {
    use crate::menu::id;
    use crate::pet::{Area, Pet};
    use crate::util::Now;
    for (x, scale) in [(0.6, 1.0), (0.6, 0.75), (0.47, 0.75), (0.44, 0.75), (0.41, 0.75), (0.38, 0.75), (0.3, 0.75)] {
        let mut now = Now { unix: 1.79e9, hour: 14, minute: 0, month: 12, day: 26, weekday: 6 };
        let mut p = Pet::new(1, now);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 390.0, h: 844.0, scale: 1.0 }];
        (p.spot, p.memory.born) = (Vec2::new(x * 390.0, 820.0), 1.78e9);
        p.come_home();
        for n in 0..330 {
            if n == 60 {
                p.command(id::EVENING);
                LATE.take();
            }
            if p.doing() == "sleep" { p.areas[0].scale = scale }
            now = now.later(1.0 / 60.0);
            p.world.quiet = 10.0;
            p.tick(1.0 / 60.0, now);
            p.frame();
        }
        assert_eq!(p.doing(), "sleep");
        assert_eq!(LATE.take(), [], "from {x}, {scale} times as large: taken when they were needed already");
    }
}
