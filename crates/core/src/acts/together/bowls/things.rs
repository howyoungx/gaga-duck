//! A small wooden bowl, upside down; what it says when it would rather not; and what it wears afterwards.
use super::super::mark::{Mark, Near};
use super::*;
use crate::mesh::Mesh;
use crate::props::desk::{corner, skin};
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{shaded, Paint};
use crate::synth::Cue;
use glam::{Affine3A, EulerRot, Quat};
use std::cell::Cell;

/// How high it is, and half as wide as its mouth.
pub const HIGH: f32 = 0.30;
pub const WIDE: f32 = 0.31;
const WOOD: u32 = 0xD98F5C;
const INSIDE: u32 = 0xF6E3C2;
const STRIPE: u32 = 0xFBF1DA;

fn made() -> (Mesh, Line) {
    const N: usize = 28;
    // From the middle of its foot, which is on top, down the outside to the brim, and up again inside: out, up, how light it is there.
    let round = |r: f32, h: f32, a: f32| vec2(r * a.sin(), h * a.cos().max(0.0).powf(0.8));
    let mut rows = vec![(vec2(0.002, HIGH), 1.0, 0), (vec2(0.115, HIGH), 1.0, 0), (vec2(0.135, HIGH - 0.012), 1.0, 0), (vec2(0.130, HIGH - 0.05), 0.85, 0)];
    for i in 0..9 {
        let a = lerp(0.42, 1.50, i as f32 / 8.0);
        rows.push((round(WIDE - 0.01, HIGH - 0.03, a), 1.0, i32::from((5..=6).contains(&i))));
    }
    rows.extend([(vec2(WIDE, 0.012), 1.0, 0), (vec2(WIDE - 0.015, 0.0), 0.9, 2), (vec2(WIDE - 0.035, 0.012), 0.9, 2)]);
    for i in 0..6 {
        rows.push((round(WIDE - 0.045, HIGH - 0.08, lerp(1.45, 0.01, i as f32 / 5.0)), lerp(0.88, 0.62, i as f32 / 5.0), 2));
    }
    let mut m = Mesh::default();
    for (q, open, tone) in rows {
        for k in 0..N {
            let d = Vec2::from_angle(k as f32 / N as f32 * TAU) * q.x.max(0.002);
            corner(&mut m, vec3(d.x, q.y, d.y), Vec3::Y, shaded(hex([WOOD, STRIPE, INSIDE][tone as usize]), open));
        }
    }
    skin(&mut m, 0, N, true, true);
    m.refresh();
    let line = Line::around(&[&m]);
    (m, line)
}
pub fn draw(rig: &mut Rig, cam: &Cam, place: &Affine3A) {
    thread_local!(static MADE: (Mesh, Line) = made());
    MADE.with(|(m, line)| {
        rig.add(m, place, Paint::SATIN, cam);
        line.draw(rig, place, Vec3::ONE, cam);
    });
}
/// `turn`: nodding, turned, leaning.
pub fn bowl(rig: &mut Rig, cam: &Cam, at: Vec3, turn: Vec3, size: f32) {
    if size > 0.02 {
        draw(rig, cam, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_euler(EulerRot::XYZ, turn.x, turn.y, turn.z), at));
    }
}
fn worn(size: f32, at: Vec3, nod: f32, lean: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_euler(EulerRot::ZXY, lean, nod, 0.0), at)
}
/// On its head, a little crooked: the curl lifts it.
pub fn on_head(rig: &Rig) -> Affine3A {
    rig.hook(Hook::Crown) * worn(1.35, vec3(-0.20, -0.10, 0.10), 0.16, 0.34)
}
/// And over both its eyes. (It is a bowl that gives.)
pub fn on_face(rig: &Rig) -> Affine3A {
    rig.hook(Hook::Crown) * worn(2.45, vec3(0.0, -0.74, 0.34), 0.34, -0.06)
}
pub fn between(a: &Affine3A, b: &Affine3A, k: f32) -> Affine3A {
    let ((s, q, t), (u, r, v)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_scale_rotation_translation(s.lerp(u, k), q.slerp(r, k), t.lerp(v, k) + Vec3::Y * 0.12 * bump(k))
}

thread_local! {
    /// When it last let people wait with them: they are there already.
    static LEFT: Cell<Option<f64>> = const { Cell::new(None) };
}
pub fn left(c: &Ctx) -> bool {
    LEFT.take().is_some_and(|t| (0.0..1.0).contains(&(c.now.unix - t)))
}

/// Bowls? It has seen no bowls. All three are on its head.
#[derive(Default)]
pub struct Stack {
    t: f32,
    falls: Option<f32>,
    gone: f32,
    over: bool,
}
const DROPS: f32 = 0.42;
impl Act for Stack {
    fn name(&self) -> &'static str {
        "bowls.balk"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let was = self.t;
        self.t += c.dt;
        let t = self.t;
        c.score(was, t, &[(0.15, Sound::Tick, 0.8, 0.7), (0.30, Sound::Tick, 0.95, 0.7), (0.45, Sound::Tick, 1.1, 0.7)]);
        if t >= 0.6 && was < 0.6 {
            if let Some(k) = super::super::find("bowls") {
                super::super::says(c, k, "stack", 0);
            }
        }
        if self.falls.is_none() && (t > 2.4 || t > 0.5 && c.touches.iter().any(|q| matches!(q, Touch::Down(_)))) {
            self.falls = Some(t);
            c.sound(Sound::Whoosh, 1.1, 0.5);
        }
        let falls = self.falls.map_or(0.0, |f| t - f);
        let p = &mut *c.pose;
        let sways = osc(t, 0.9) * smooth(0.4, 0.8, t) * f32::from(self.falls.is_none());
        p.head.z += 0.09 * sways;
        p.roll += 0.03 * sways;
        p.squash *= 1.0 - 0.05 * (0..3).map(|i| hold(t - 0.15 * (i + 1) as f32, 0.12, 0.02, 0.09)).sum::<f32>();
        wings(p, 0.35, 0.0);
        face(p, &mien::SMUG, 0.8, 0.5, smooth(0.0, 0.15, t));
        face(p, &mien::STARTLED, 0.0, -0.6, smooth(0.0, 0.08, falls));
        if falls >= DROPS {
            c.sound(Sound::Bonk, 1.2, 0.6);
            c.sound(Sound::Tick, 0.8, 0.8);
            LEFT.set(Some(c.now.unix));
            self.over = true;
            return Flow::Done;
        }
        Flow::Stay
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.t > 0.3 && at.y > 1.75 && at.y < 2.8 && at.x.abs() < 0.5
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        !self.over && self.gone < 0.2
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, up: 3.2, down: 0.70 }
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.65 + p.at.y
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn tilt(&self) -> f32 {
        lerp(TILT, 0.17, self.falls.map_or(0.0, |f| smooth(0.0, DROPS, self.t - f)))
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.over {
            return;
        }
        let head = rig.hook(Hook::Crown);
        let left = 1.0 - smooth(0.0, 0.18, self.gone);
        let k = self.falls.map_or(0.0, |f| part(0.0, DROPS, self.t - f));
        for i in 0..3 {
            let on = part(0.15 * i as f32, 0.15 * (i + 1) as f32, self.t);
            if on > 0.0 {
                let tall = 0.13 * i as f32;
                let from = head.transform_point3(vec3(0.02 * osc(self.t + 0.2 * i as f32, 0.9), -0.04 + tall + 0.5 * (1.0 - on * on), 0.0));
                let to = vec3((i as f32 - 1.0) * APART, 0.0, LANE);
                let at = from.lerp(to, k) + Vec3::Y * (0.5 * bump(k));
                bowl(rig, cam, at, vec3(-TAU * k, 0.3 * i as f32 * k, 0.0), lerp(1.15, 1.0, k) * smooth(0.0, 0.5, on) * left);
            }
        }
    }
}

/// Afterwards: one of them on its head. Knock at it.
pub struct Hat {
    knock: f32,
}
impl Default for Hat {
    fn default() -> Self {
        Hat { knock: 9.0 }
    }
}
impl Mark for Hat {
    fn step(&mut self, n: &mut Near) -> bool {
        self.knock += n.dt;
        if n.pressed || matches!(n.taken, Some(Region::Tuft)) {
            self.knock = 0.0;
            n.cues.push(Cue::new(Sound::Bonk, 1.35, 0.7));
            n.soft.bounce(-1.0);
        }
        true
    }
    fn wear(&self, pose: &mut Pose, on: f32) {
        // It looks up at that.
        face(pose, &mien::RESIGNED, 0.0, 1.0, on.min(1.0) * hold(self.knock, 1.0, 0.05, 0.15));
    }
    fn over(&self, at: Vec2) -> bool {
        (at - vec2(-0.20, 1.98)).length() < 0.38
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let rings = 0.10 * (-5.0 * self.knock).exp() * (self.knock * 22.0).cos();
        let place = on_head(rig) * Affine3A::from_scale_rotation_translation(Vec3::splat(on.max(0.01)), Quat::from_rotation_z(rings), Vec3::ZERO);
        draw(rig, cam, &place);
    }
}
