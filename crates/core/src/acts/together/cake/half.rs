//! Half grown its feet are too long for this: the third time it comes down they are there before its behind is. Out of the dough it gets,
//! but the dough comes along. New shoes. Soft ones. Somebody has to hold them; and what is left are two large footprints in the cake.
use super::things::{thread, Dough, BED};
use super::{back_out, face, lerp, osc, part, smooth, wings, At, Pound, CUT, SIT};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::mesh::Mesh;
use crate::mien;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Rig};
use crate::synth::{Cue, Sound};
use crate::util::{bump, hold};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::cell::Cell;

/// This time, counted with the jump into the tub.
const THIRD: u32 = 2;
/// It draws twice; out it comes; it stands in front of the tub.
const OUT: f32 = 1.30;
const STANDS: f32 = OUT + 0.42;
/// Two steps in them: when a foot goes up, and for so long.
const STEPS: [f32; 2] = [STANDS + 0.50, STANDS + 1.05];
const STEP: f32 = 0.42;
/// If nobody holds them it steps on one with the other.
const ITSELF: f32 = STANDS + 2.55;
/// They let go so much later, and it is back on the dough after that.
const GIVES: f32 = 0.42;
const BACK: f32 = GIVES + 0.72;
/// So thick are the soles.
const SOLE: f32 = 0.17;

#[derive(Default)]
pub struct Shoes {
    pub half: bool,
    hits: u32,
    /// Seconds since somebody holds them.
    off: Option<f32>,
    prints: bool,
    stood: Cell<[Vec3; 2]>,
}

/// It comes down. True: on its feet.
pub fn lands(b: &mut Pound) -> bool {
    b.shoes.hits += 1;
    b.shoes.half && b.shoes.hits == THIRD
}

#[optimize(size)]
pub fn wears(b: &mut Pound, c: &mut Ctx) {
    let (t, dt) = (b.u, b.dt);
    b.sat = 0.0;
    if b.shoes.off.is_none() && t > STANDS && (t > ITSELF || b.press.is_some_and(|q| b.over(q))) {
        if t <= ITSELF {
            b.helps = true;
        }
        b.shoes.off = Some(0.0);
        c.cues.push(Cue { pull: 0.9, ..Cue::new(Sound::Stretch, 1.1, 0.9) });
    }
    if let Some(f) = &mut b.shoes.off {
        *f += dt;
    }
    let now = |at: f32| t >= at && t - dt < at;
    // The tub waits behind it.
    let away = back_away(b);
    b.tub.0.z = -1.05 * away;
    b.dough.size = if t < OUT { 1.0 } else { b.shoes.off.map_or(0.0, |f| smooth(BACK - 0.16, BACK - 0.02, f)) };
    b.cut = if t < OUT { CUT } else { f32::MIN };
    let p = &mut *c.pose;
    if t < OUT {
        // In up to its ankles. It draws; and once more.
        let draws = hold(t - 0.42, 0.34, 0.20, 0.08) * 0.6 + hold(t - 0.86, 0.50, 0.32, 0.05);
        p.at.y = BED + 0.02 + 0.24 * draws;
        p.squash *= 1.0 - 0.16 * hold(t, 0.30, 0.02, 0.22) + 0.14 * draws;
        p.lean.z += 0.05 * osc(t, 3.0) * draws;
        wings(p, 0.4 + 1.0 * draws + 0.5 * hold(t, 0.3, 0.02, 0.2), 0.2);
        face(p, &mien::STARTLED, 0.0, -1.0, 1.0);
        mien::TICKLED.shut().on(p, smooth(0.25, 0.45, draws));
        b.dough.dent = lerp(b.dough.dent, -0.10, draws);
    } else {
        let hops = part(OUT, STANDS, t);
        let on = 1.0;
        p.at.y = SOLE * on + (BED + 0.10) * (1.0 - hops) + 1.15 * hops * (1.0 - hops);
        p.squash *= 1.0 - 0.14 * hold(t - STANDS, 0.30, 0.03, 0.22) + 0.06 * bump(hops);
        wings(p, 0.25 + 1.1 * bump(hops), 0.2);
        face(p, &mien::DIZZY, 0.0, 0.0, 1.0 - smooth(STANDS, STANDS + 0.08, t));
        // What is that down there?
        face(p, &mien::SURPRISED, 0.0, -1.0, smooth(STANDS, STANDS + 0.08, t));
        let struts = smooth(STEPS[0] - 0.10, STEPS[0], t);
        face(p, &mien::SMUG, 0.0, -0.5 + 0.7 * smooth(STEPS[1] + STEP, STEPS[1] + STEP + 0.3, t), struts);
        p.head.x -= 0.16 * (1.0 - struts) * hops;
        for (i, at) in STEPS.into_iter().enumerate() {
            let k = part(at, at + STEP, t);
            let (lifts, m) = (hold(k, 1.0, 0.45, 0.22), [1.0, -1.0][i]);
            let f = &mut p.foot[i];
            f.at.y += 0.34 * lifts;
            f.at.z += 0.22 * lifts;
            f.pitch += 0.30 * lifts;
            p.roll += 0.13 * m * lifts;
            p.at.x -= 0.07 * m * lifts;
            p.head.z -= 0.08 * m * lifts;
            p.squash *= 1.0 - 0.07 * hold(t - at - STEP, 0.22, 0.02, 0.18);
        }
        // They are admired from both sides.
        let shows = smooth(STEPS[1] + STEP + 0.15, STEPS[1] + STEP + 0.4, t);
        p.lean.z += 0.07 * osc(t, 1.3) * shows;
        p.foot.iter_mut().for_each(|f| f.yaw += 0.28 * shows * (0.5 + 0.5 * osc(t, 1.3)));
    }
    if t >= OUT {
        // (They are wide.)
        let wide = 0.09 * smooth(OUT, STANDS, t) * b.shoes.off.map_or(1.0, |f| 1.0 - smooth(GIVES, BACK, f));
        c.pose.foot[0].at.x += wide;
        c.pose.foot[1].at.x -= wide;
    }
    let p = &mut *c.pose;
    if let Some(f) = b.shoes.off {
        // They are held: up it goes without them.
        let up = smooth(0.0, GIVES, f);
        let k = part(GIVES, BACK, f);
        p.at.y = if f < GIVES { SOLE + 0.42 * up } else { (SOLE + 0.42) * (1.0 - k) + SIT * k + 4.0 * b.high * 0.8 * k * (1.0 - k) };
        p.foot.iter_mut().for_each(|q| q.pitch -= 0.5 * up * (1.0 - k));
        Pound::sits(p, smooth(0.35, 0.8, k));
        p.squash *= 1.0 + 0.16 * up * (1.0 - smooth(0.0, 0.2, k));
        wings(p, 1.3 * up, 0.1);
        face(p, &mien::STARTLED, 0.0, -1.0, 1.0);
        face(p, &mien::WRONGED, 0.0, -1.0, smooth(0.25, 0.4, k));
        if k > 0.7 {
            b.cut = CUT;
        }
        if f >= GIVES && f - dt < GIVES {
            c.sound(Sound::Pop, 0.7, 1.0);
            c.sound(Sound::DuangFoot, 1.0, 0.8);
            c.bubble.hush_read();
            for i in 0..6 {
                c.fx.pop(Bit::Crumb(0xFFFAF4), vec2(0.2 * (i as f32 - 2.5), 0.3), c.rng);
            }
            b.both.earn(c, if b.helps { 6.0 } else { 3.0 });
        }
        if f >= BACK {
            (b.shoes.off, b.shoes.prints, b.turned, b.hovers) = (None, true, false, 0.0);
            (b.tub.0.z, b.dough.size) = (0.0, 1.0);
            b.blow(c, 1.0);
            b.go(At::Pound, 0.0);
        }
        return;
    }
    if now(0.42) || now(0.90) {
        c.sound(Sound::Stretch, 0.9, 0.7);
    }
    if now(OUT) {
        c.sound(Sound::SquishOut, 0.8, 1.0);
        c.sound(Sound::Pop, 0.8, 0.8);
        for i in 0..6 {
            c.fx.pop(Bit::Crumb(0xFFFAF4), vec2(0.2 * (i as f32 - 2.5), 0.6), c.rng);
        }
    }
    for (i, at) in [STANDS, STEPS[0] + STEP, STEPS[1] + STEP].into_iter().enumerate() {
        if now(at) {
            // Flap.
            c.sound(Sound::SquishIn, 1.0 + 0.15 * i as f32, 1.0);
            c.sound(Sound::Plop, 0.7 + 0.1 * i as f32, 0.7);
            c.soft.bounce(-0.9);
            c.fx.pop(Bit::Puff, vec2([0.0, 0.4, -0.4][i], 0.10), c.rng);
        }
    }
    if now(STEPS[0] - 0.15) {
        b.both.recite(c, "half");
    }
}
/// How far the tub is behind it.
fn back_away(b: &Pound) -> f32 {
    smooth(OUT - 0.05, OUT + 0.30, b.u) * b.shoes.off.map_or(1.0, |f| 1.0 - smooth(GIVES - 0.05, BACK - 0.15, f))
}
/// The dough goes over: that was all there was to see of it.
pub fn turned(b: &mut Pound) {
    b.shoes.prints = false;
}

#[optimize(size)]
pub fn props(b: &Pound, rig: &mut Rig, left: f32, cam: &Cam) {
    let s = &b.shoes;
    if b.at == At::Shoes && b.u >= OUT && left > 0.02 {
        let f = s.off.unwrap_or(0.0);
        for (i, hook) in [Hook::FootL, Hook::FootR].into_iter().enumerate() {
            let m = [1.0, -1.0][i];
            let mut foot = Vec3::from(rig.hook(hook).translation);
            foot.y -= SOLE;
            if s.off.is_none() {
                let mut all = s.stood.get();
                all[i] = foot;
                s.stood.set(all);
            }
            // Down flat, and it wells up; in the air it hangs a little.
            let since = b.u - [STEPS[0] + STEP, STEPS[1] + STEP][i];
            let since = if since < 0.0 { b.u - STANDS } else { since };
            let flat = if since > 0.0 { (-6.0 * since).exp() * (since * 16.0).cos() } else { -0.3 };
            let home = smooth(GIVES + 0.05, BACK - 0.10, f);
            let at = s.stood.get()[i].lerp(vec3(0.15 * m, BED, b.tub.0.z), home) + Vec3::Y * 0.5 * bump(home);
            let grown = back_out(part(OUT, OUT + 0.12, b.u)) * (1.0 - smooth(BACK - 0.10, BACK, f)) * left;
            let up = smooth(0.0, GIVES, f) * f32::from(u8::from(f < GIVES));
            Dough { at: at + vec3(0.0, 0.09, 0.02), wide: 0.35 + 0.05 * flat, high: 0.13 - 0.03 * flat, dent: -0.12 * up, ring: 0.03, sway: 0.25 * osc(b.u, 2.2) * (1.0 - flat.abs()).max(0.0) * 0.3, size: grown, ..Dough::HERE }.draw(rig, cam);
            if up > 0.05 {
                thread(rig, at + Vec3::Y * 0.20, foot + Vec3::Y * (SOLE + 0.06), 0.13, cam);
            }
        }
    }
    if s.prints && b.turn.is_none() && b.sat < 0.6 && b.dough.size * left > 0.9 {
        // Two feet, three toes each.
        thread_local!(static FOOT: Mesh = Mesh::carve(
            &|p| [(-0.10, 0.09), (0.0, 0.13), (0.10, 0.09)].into_iter().map(|(x, z)| {
                let (heel, toe) = (vec3(0.0, 0.0, -0.10), vec3(x, 0.0, z + 0.10));
                (p - heel - toe * ((p - heel).dot(toe) / toe.length_squared()).clamp(0.0, 1.0)).length() - 0.052
            }).fold(9.0, f32::min),
            Vec3::ZERO, vec3(0.8, 0.4, 1.0), 6, 0.03, &|_, _| hex(0xE2C9AE)));
        let d = &b.dough;
        for m in [1.0, -1.0] {
            let place = Affine3A::from_scale_rotation_translation(vec3(1.5, 0.25, 1.5), Quat::from_rotation_y(0.22 * m), vec3(0.27 * m + d.sway * 0.3, d.high - 0.045, 0.20));
            let whole = Affine3A::from_rotation_translation(Quat::from_rotation_x(d.flip), d.at) * place;
            FOOT.with(|q| rig.add(q, &whole, Paint::SATIN, cam));
        }
    }
}
