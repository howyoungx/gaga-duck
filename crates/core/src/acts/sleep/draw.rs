//! What is drawn flat: the letters of its sleep, the bubble at its nose, a tear, its shadow on the rug.
use super::night::BREATH;
use super::*;
use crate::canvas::{capsule, circle, drop, tone, SHADE};
use crate::rig::Rig;
use crate::util::lerp;

impl Sleep {
    pub(super) fn still(&self, c: &mut Canvas, cam: &Cam, front: bool) {
        if !self.there() { return }
        let kit = self.kit.borrow();
        let Some(k) = &*kit else { return };
        if let Some(t) = self.packing {
            k.scenery(c, cam, &self.away(t), front, true);
        } else if self.plain() {
            k.still(c, cam, front);
        } else {
            k.scenery(c, cam, &self.stage, front, !self.in_bed());
            if front || self.stage.loose.is_some() { return }
            if let Some(two) = &self.stage.slippers {
                let bed = self.stage.cam(cam);
                for (at, way) in k.slippers().into_iter().zip(two) {
                    // On the floor under it: fainter while it is up in the air.
                    let to = way.transform_point3(at);
                    shade(c, &bed, bed::place().transform_point3(Vec3::new(to.x, 0.03, to.z)), Vec2::new(0.27, 0.15), 0.62 * (-to.y.max(0.0) * 7.0).exp() * way.matrix3.x_axis.length());
                }
            }
            shadow(c, cam, &self.last, self.grounded());
        }
    }

    pub(super) fn flat(&self, c: &mut Canvas, cam: &Cam) {
        if !self.there() { return }
        let (there, r) = (self.night.zs, self.night.bubble());
        if there > 0.0 { self.letters(c, cam, there) }
        let blown = |c: &mut Canvas, r: f32| if r > 0.01 && self.play.turned < 0.3 { bubble(c, cam.at(self.nose) + Vec2::new(0.0, -0.75 * r * cam.unit), r * cam.unit, 1.0) };
        if self.packing.is_some() { return blown(c, r * there) }
        if let Some(k) = &*self.kit.borrow() {
            if self.plain() { k.haze(c, cam) } else if self.in_bed() { k.glimmer(c, cam, &self.stage) }
        }
        if let Some(t) = self.tear { tear(c, cam, &self.last, t) }
        self.drops(c, cam);
        if self.beat == Beat::Asleep { blown(c, r) }
    }

    /// Two with every breath out; they grow on their way, and stay inside the picture (see `Sleep::room`).
    fn letters(&self, c: &mut Canvas, cam: &Cam, there: f32) {
        const LIFE: f32 = 6.4;
        let t = self.night.t;
        for back in 0..3 {
            let from = ((t / BREATH).floor() - back as f32) * BREATH + BREATH * 0.46;
            for (k, late) in [0.0, 1.5].into_iter().enumerate() {
                let age = t - from - late;
                if from < 0.0 || !(0.0..LIFE).contains(&age) { continue }
                let way = age / LIFE;
                let at = cam.at(self.mouth) / cam.unit + Vec2::new(0.58 + 0.82 * way + 0.045 * (age * 1.7 + k as f32).sin(), -0.06 - 0.47 * way);
                let size = lerp(0.16, 0.31, way) * smooth(-0.1, 0.5, age);
                letter(c, at * cam.unit, size * cam.unit, 0.20 * (age * 1.3 + k as f32 * 2.0).sin(), there * smooth(0.0, 0.4, age) * smooth(LIFE, LIFE - 1.3, age), cam.unit / 100.0);
            }
        }
    }
}

/// A soft shade on whatever is drawn there already.
fn shade(c: &mut Canvas, cam: &Cam, at: Vec3, half: Vec2, dark: f32) {
    let (mid, half) = (cam.at(at), half * cam.unit);
    let warm = tone(SHADE);
    let (a, b) = ((mid - half).floor().max(Vec2::ZERO), (mid + half).ceil().max(Vec2::ZERO));
    for y in a.y as usize..(b.y as usize).min(c.h) {
        for x in a.x as usize..(b.x as usize).min(c.w) {
            let on = c.px[y * c.w + x][3];
            let k = 1.0 - ((Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid) / half).length_squared();
            if on > 0 && k > 0.0 { c.put(x, y, warm * (dark * k * k * on as f32 / 255.0)) }
        }
    }
}

/// Under its body and its feet, and so much of it (see `Act::grounded`).
fn shadow(c: &mut Canvas, cam: &Cam, p: &Pose, much: f32) {
    if much <= 0.0 { return }
    let up = p.at.y.max(0.0);
    let far = 1.0 / (1.0 + 1.7 * up);
    shade(c, cam, Vec3::new(p.at.x, 0.0, 0.0), Vec2::new(0.82, 0.36) * lerp(0.6, 1.0, far), 0.42 * far * much);
    for (f, side) in p.foot.iter().zip([1.0, -1.0]) {
        let foot = Rig::place(p, look::ANKLE * Vec3::new(side, 1.0, 1.0)) + f.at * Vec3::new(1.0, 0.0, 1.0) + Vec3::Z * 0.10;
        shade(c, cam, Vec3::new(foot.x, 0.0, foot.z), Vec2::new(0.24, 0.12), 0.34 * much * (-(up + f.at.y.max(0.0)) * 7.0).exp());
    }
}

/// It wells up at the corner of the eye, runs down the cheek, and is gone.
fn tear(c: &mut Canvas, cam: &Cam, p: &Pose, t: f32) {
    if t > 1.5 { return }
    let eye = Vec3::new(look::EYE[0] + 0.13, look::EYE[1] - 0.03, 0.0);
    let run = smooth(0.45, 1.4, t) * 0.20;
    let mut q = eye - Vec3::Y * run + Vec3::X * (0.05 * run / 0.20);
    // Onto the skin.
    q.z = 1.0;
    while look::skin(q) > 0.004 && q.z > 0.0 { q.z -= look::skin(q).max(0.004) }
    let mid = cam.at(Rig::place(p, q));
    let r = 0.040 * cam.unit * smooth(0.0, 0.35, t) * smooth(1.5, 1.25, t);
    if r < 0.4 { return }
    c.wash(mid, r * 3.0, |p| {
        let d = drop(p, r, r * 0.2, r * 1.7);
        let glint = circle(p - Vec2::new(-0.35, 0.15) * r, r * 0.28);
        if glint < 0.0 { return (0xFFFFFF, 0.95) }
        if d < -r * 0.22 { (0x9ED8FF, 0.92) } else { (0x4FA3E8, 0.85 * (0.5 - d).clamp(0.0, 1.0)) }
    });
}

/// The bubble at its nose: thin, with a rim, and the window in it. `a`: so much of it is there.
pub(in crate::acts) fn bubble(c: &mut Canvas, mid: Vec2, r: f32, a: f32) {
    c.wash(mid, r + 2.0, |p| {
        let d = p.length() - r;
        let inside = (0.5 - d).clamp(0.0, 1.0);
        let rim = (1.0 - (d + 0.9).abs() / 1.5).clamp(0.0, 1.0);
        let spot = (0.5 - circle((p - Vec2::new(-0.36, -0.40) * r) * Vec2::new(1.0, 1.35), r * 0.20)).clamp(0.0, 1.0);
        let low = (0.5 - circle((p - Vec2::new(0.42, 0.44) * r) * Vec2::new(1.0, 1.2), r * 0.10)).clamp(0.0, 1.0) * 0.6;
        // Clearer in the middle: it is a ball.
        let k = (p.length() / r).min(1.0);
        if spot.max(low) > 0.3 { return (0xFFFFFF, 0.92 * a * spot.max(low)) }
        if rim > 0.35 { return (0x5B78B8, 0.60 * a * rim) }
        (0xDCEEFF, a * inside * (0.26 + 0.30 * k * k * k))
    });
}

/// A round, chubby z.
fn letter(c: &mut Canvas, mid: Vec2, size: f32, lean: f32, a: f32, px: f32) {
    let turn = Vec2::from_angle(-lean);
    let (w, h, r) = (size * 0.36, size * 0.38, size * 0.115);
    let edge = 1.5 * px.max(0.7);
    c.wash(mid, size * 0.75 + edge + 1.0, |p| {
        let p = turn.rotate(p);
        let v = Vec2::new;
        let d = capsule(p, v(-w, -h), v(w, -h), r).min(capsule(p, v(w, -h), v(-w, h), r)).min(capsule(p, v(-w, h), v(w, h), r));
        let (body, all) = ((0.5 - d).clamp(0.0, 1.0), (0.5 + edge - d).clamp(0.0, 1.0));
        let mix = |a: u32, b: u32| (0..3).fold(0u32, |o, i| {
            let s = 16 - 8 * i;
            let (x, y) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
            o | ((x + (y - x) * body) as u32) << s
        });
        (mix(0x4A3A5C, 0xFFF6E2), a * (all * 0.62).max(body))
    });
}
