//! The duck among the reeds: it goes in, it looks out when it is called, it looks out when it comes home. A blade is before
//! it or behind it, and never comes out of it; and one sees its face. Then the duck in its nest: no straw comes out of it.
use super::{nest, stand};
use crate::acts::trip::nests;
use crate::look::{BLUSH, CHEEK, EYE};
use crate::pose::Pose;
use crate::rig::{Cam, Part, Rig, TILT};
use crate::soft::Soft;
use crate::util::smooth;
use glam::{Affine3A, Quat, Vec2, Vec3};

/// The reeds: where they stand, how they sway, how far they are parted.
type Grass = (Vec3, f32, f32);

/// Turned as it is, it stands so far behind its spot.
fn deeper(mut p: Pose, z: f32) -> Pose {
    let d = Vec3::new(-z * p.yaw.sin(), 0.0, z * p.yaw.cos()) / p.size;
    p.hips = d;
    p.foot.iter_mut().for_each(|f| f.at = d);
    p
}
/// Its back to us, `t` seconds after it has come to the reeds (`Leg::In` in acts/trip.rs). `s`: to which side it goes.
fn goes(s: f32, t: f32) -> (Pose, Grass) {
    let sinks = smooth(1.0, 1.9, t);
    let p = Pose {
        at: Vec2::new(0.0, -0.28 * sinks),
        yaw: 2.62 * s,
        squash: 0.95 * (1.0 - 0.30 * sinks),
        size: 1.0 - 0.80 * ((t - 1.50) / 0.62).clamp(0.0, 1.0).powf(1.3),
        lean: Vec3::new(-0.18, 0.0, 0.0),
        head: Vec3::new(-0.30, 0.05 * s, 0.08 * s),
        crane: Vec3::new(0.0, -0.05, 0.04),
        ..Pose::default()
    };
    let open = if t < 0.6 { smooth(0.1, 0.6, t) } else if t < 1.15 { 1.0 - 0.1 * smooth(0.6, 1.15, t) } else { 0.9 * smooth(1.75, 1.15, t) };
    (deeper(p, -2.5 * smooth(0.45, 2.0, t).powf(1.2)), (Vec3::ZERO, 0.05 * (4.0 * t).sin() * smooth(1.6, 0.9, t), open))
}
/// Home again it looks out first (`Back`, there). `breath`: a little taller or smaller.
fn peeps(s: f32, breath: f32) -> (Pose, Grass) {
    let p = Pose { squash: 0.88 + breath, lean: Vec3::new(-0.34, 0.0, 0.0), head: Vec3::new(0.30, 0.0, 0.12 * s), crane: Vec3::new(0.0, 0.02, 0.16), ..Pose::default() };
    (deeper(p, -0.70), (Vec3::ZERO, 3.0 * breath, 0.20))
}
/// Somebody called it (`Scene::Peek` in acts/away/call.rs). That is so far from the middle of the stage (`x`) that what
/// stands further away is seen clearly further inwards.
fn looks(x: f32, sway: f32) -> (Pose, Grass) {
    let s = x.signum();
    let p = Pose { at: Vec2::new(x + s * (0.13 + (x.abs() - 2.65).clamp(0.0, 0.08 * x.abs())), -0.22), yaw: -0.30 * s, head: Vec3::new(0.10, 0.0, 0.10 * s), ..Pose::default() };
    (deeper(p, -1.1), (Vec3::new(x, 0.0, 0.25), sway, 0.80))
}

/// Its parts as one sees them, by the spot at rest.
type Asks<'a> = &'a dyn Fn(Vec3) -> bool;

/// Who is seen at every pixel, row by row: somebody; a reed; the part of the duck that was asked for.
struct Seen {
    w: usize,
    px: Vec<[bool; 3]>,
}
impl Seen {
    fn new(rig: &mut Rig, pose: &Pose, grass: Option<Grass>, part: Asks) -> Self {
        Self::with(rig, pose, &|rig, cam| if let Some((at, sway, open)) = grass { stand(rig, at, 1.0, sway, open, cam) }, part)
    }
    fn with(rig: &mut Rig, pose: &Pose, put: &dyn Fn(&mut Rig, &Cam), part: Asks) -> Self {
        const UNIT: f32 = 100.0;
        let cam = Cam::new((1.8 - pose.at.x) * UNIT, 2.6 * UNIT, UNIT, TILT);
        let (w, h) = ((3.6 * UNIT) as usize, (3.2 * UNIT) as usize);
        rig.bend(pose, &Soft::default(), &cam);
        put(rig, &cam);
        let px = rig.fronts(w, h, |mat, at, paint| [0.0, paint.is_some() as u8 as f32, (mat == Part::Skin as u8 && part(at)) as u8 as f32]);
        Seen { w, px: px.iter().map(|p| [p[3], p[1], p[2]].map(|v| v > 127)).collect() }
    }
    fn count(&self) -> usize {
        self.px.iter().filter(|p| p[2]).count()
    }
    /// So many pixels of the reeds have only the duck around them. `alone`: without any reeds. Where one sees through it
    /// (the curl on its head, the gaps between its toes) they may be seen as well.
    fn lost(&self, alone: &Seen) -> usize {
        let (w, h) = (self.w, self.px.len() / self.w);
        // From the rim of the picture to all that can be reached without crossing the duck.
        let mut out = vec![false; w * h];
        let mut next: Vec<usize> = (0..w * h).filter(|i| i % w == 0 || i % w == w - 1 || i / w == 0 || i / w == h - 1).collect();
        while let Some(i) = next.pop() {
            let [there, reed, _] = self.px[i];
            if there && !reed || std::mem::replace(&mut out[i], true) {
                continue;
            }
            let (x, y) = (i % w, i / w);
            next.extend((y.max(1) - 1..=(y + 1).min(h - 1)).flat_map(|v| (x.max(1) - 1..=(x + 1).min(w - 1)).map(move |u| v * w + u)));
        }
        (0..w * h).filter(|&i| self.px[i][1] && alone.px[i][0] && !out[i]).count()
    }
}

#[test]
fn no_blade_comes_out_of_it() {
    let mut scenes: Vec<(String, (Pose, Grass))> = Vec::new();
    for s in [1.0, -1.0] {
        scenes.extend((0..17).map(|i| 0.35 + 0.1 * i as f32).map(|t| (format!("it goes in ({s}), {t:.2}"), goes(s, t))));
        scenes.extend([-0.010, -0.005, 0.0, 0.005, 0.010].map(|b| (format!("it is home ({s}), {b}"), peeps(s, b))));
        scenes.extend([-0.05, -0.02, 0.0, 0.02, 0.05].map(|b| (format!("it was called ({s}), {b}"), looks(2.7 * s, b))));
    }
    let (mut rig, mut bad) = (Rig::new(), Vec::new());
    for (name, (pose, grass)) in scenes {
        let [alone, seen] = [None, Some(grass)].map(|g| Seen::new(&mut rig, &pose, g, &|_| false));
        let lost = seen.lost(&alone);
        println!("{name}: {lost} pixels of a reed come out of it");
        if lost > 0 {
            bad.push(format!("{name}: {lost}"));
        }
    }
    assert!(bad.is_empty(), "so many pixels of a reed come out of it: {bad:?}");
}

#[test]
fn its_face_is_free_when_it_was_called() {
    let (mut rig, mut bad) = (Rig::new(), Vec::new());
    for (x, sway) in [2.4, 2.9, 3.0, -2.4, -2.9, -3.0].into_iter().flat_map(|x| [-0.05, 0.0, 0.05].map(|sway| (x, sway))) {
        let (pose, grass) = looks(x, sway);
        // Close to the edge of the screen it cannot stand further out: there one cheek stays behind the reeds.
        let cheek = if x.abs() > 2.8 { 0.15 } else { 1.0 };
        for (what, mid, half, most) in [("eye", EYE, [0.10, 0.14], 0.03), ("cheek", CHEEK, [BLUSH[0], BLUSH[1]], cheek)] {
            for side in [-1.0, 1.0] {
                let part = |p: Vec3| p.z > 0.0 && ((p.x * side - mid[0]) / half[0]).powi(2) + ((p.y - mid[1]) / half[1]).powi(2) < 1.0;
                let [all, left] = [None, Some(grass)].map(|g| Seen::new(&mut rig, &pose, g, &part).count() as f32);
                let hidden = 1.0 - left / all;
                println!("at {x}, sway {sway}: {:.0}% of the {what} {side} is hidden", hidden * 100.0);
                if all < 60.0 || hidden > most {
                    bad.push(format!("at {x}, sway {sway}: {what} {side} {:.0}%", hidden * 100.0));
                }
            }
        }
    }
    assert!(bad.is_empty(), "the reeds hide so much of its face: {bad:?}");
}

#[test]
fn no_straw_comes_out_of_it() {
    // Under it the nest is a little wider (acts/away/camp.rs).
    let lies = Quat::from_rotation_x(0.30);
    let place = Affine3A::from_scale_rotation_translation(Vec3::new(1.16, 1.0, 1.16), lies, lies * Vec3::new(0.0, 0.0, -0.12));
    let (mut rig, mut bad) = (Rig::new(), Vec::new());
    for (s, t) in [1.0, -1.0].into_iter().flat_map(|s| (0..16).map(move |i| (s, 0.75 + 0.1 * i as f32))) {
        let (pose, _) = nests(s, t);
        let [alone, seen] = [false, true].map(|there| Seen::with(&mut rig, &pose, &|rig, cam| if there { nest(rig, &place, cam) }, &|_| false));
        let lost = seen.lost(&alone);
        println!("it sits in its nest ({s}), {t:.2}: {lost} pixels of a straw come out of it");
        if lost > 0 {
            bad.push(format!("({s}), {t:.2}: {lost}"));
        }
    }
    assert!(bad.is_empty(), "so many pixels of a straw come out of it: {bad:?}");
}
