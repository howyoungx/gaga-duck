//! They have been away for three days or more: dust lies on its head, a web hangs from its curl to its wing, and somebody sleeps in that.
//! Whatever they touch, one of it goes. It says nothing of days.
use super::*;
use crate::acts::idle::Idle;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Hook, Paint};
use crate::shape::{ellipsoid, smin};
use std::rc::Rc;

const DAYS: f64 = 3.0 * 86_400.0;
/// It shakes all of it off by itself after so many seconds.
const ALONE: f32 = 120.0;

pub(super) struct Web {
    t: f32,
    /// How many times they have touched it: the dust goes first, then the web, then the spider. And since when.
    n: u32,
    u: f32,
    /// It does it by itself: all at once.
    alone: bool,
    pressed: bool,
    side: f32,
    shown: f32,
    /// Where the pointer is on the stage, and where the spider was let down.
    hand: Vec2,
}

/// For looking at it: as if they had been away.
pub(super) struct Returns;
impl Act for Returns {
    fn name(&self) -> &'static str {
        "idle"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        c.desk.webs = true;
        Flow::Then(Box::new(Idle::default()))
    }
}

pub(super) fn tend(p: &mut Pet, _dt: f32) {
    let first = !std::mem::replace(&mut p.looks.care.looked, true);
    let gone = first && p.off > DAYS || p.world.quiet as f64 > DAYS;
    if gone && p.memory.born > 0.0 && p.memory.trip.is_none() || std::mem::take(&mut p.desk.webs) {
        let side = -side(p);
        p.looks.care.web = Some(Web { t: 0.0, n: 0, u: 9.0, alone: false, pressed: false, side, shown: 0.0, hand: Vec2::ZERO });
    }
}

pub(super) fn wear(p: &mut Pet, l: &mut Look, pose: &mut Pose, free: bool, dt: f32) {
    let Some(w) = &mut l.web else { return };
    glide(&mut w.shown, free as u8 as f32, 0.08, dt);
    w.u += dt;
    if p.world.quiet < 60.0 && free {
        w.t += dt;
    }
    if let Some(q) = p.hand.pointer {
        w.hand = (q - p.spot) / p.unit() * vec2(1.0, -1.0);
    }
    let pressed = p.pinched();
    let taps = pressed && !std::mem::replace(&mut w.pressed, pressed) && free;
    w.pressed = pressed;
    let alone = w.t > ALONE && !w.alone;
    if taps && w.n < 3 && w.u > 0.35 || alone {
        w.n = if alone { 3 } else { w.n + 1 };
        (w.u, w.alone) = (0.0, w.alone || alone);
        if w.n == 1 || alone {
            for x in [-0.45, -0.15, 0.2, 0.5, 0.0] {
                p.fx.pop(Bit::Puff, vec2(x, 1.95), &mut p.rng);
            }
            p.cues.push(Cue::new(Sound::Puff, 0.8, 0.6));
        }
        if w.n == 1 && !alone && p.settings.talk {
            grow::says(p, "care.back");
        }
        if alone {
            p.cues.push(Cue::new(Sound::Shake, 1.0, 0.6));
        } else if w.n == 2 {
            p.cues.push(Cue::new(Sound::Tear, 1.8, 0.25));
        }
    }
    let (u, s) = (w.u, w.side);
    // (Its wing is held out by it.)
    let holds = w.shown * if w.n < 2 { 1.0 } else { 0.0 };
    let i = (s < 0.0) as usize;
    pose.wing[i].raise = lerp(pose.wing[i].raise, pose.wing[i].raise.max(1.10), holds);
    if w.alone {
        if u < 1.7 {
            let mut q = Pose::default();
            gesture::pose("shake", &mut q, u, 1.0);
            *pose = pose.mix(&q, hold(u, 1.7, 0.1, 0.25));
        }
    } else if w.n == 1 {
        // It got up its nose.
        let v = u - 0.55;
        if v > 0.0 && v < 1.4 {
            let mut q = Pose::default();
            gesture::pose("sneeze", &mut q, v, 1.0);
            *pose = pose.mix(&q, hold(v, 1.4, 0.15, 0.3));
        }
        if v > 0.45 && v - dt <= 0.45 {
            p.cues.push(Cue::new(Sound::Sneeze, 1.1, 0.8));
        }
    } else if w.n == 3 {
        // Off with you.
        let i = (s < 0.0) as usize;
        let k = hold(u - 0.7, 1.7, 0.2, 0.3);
        pose.wing[i].raise = lerp(pose.wing[i].raise, 0.95 + 0.35 * osc(u, 3.2), k);
        pose.wing[i].swing = lerp(pose.wing[i].swing, 0.5, k);
        mien::HUFFY.looking(0.8 * s, -0.8).on(pose, k);
        pose.head += vec3(-0.12, 0.35 * s, 0.0) * k;
    }
    if w.n >= 3 && u > 3.2 {
        l.web = None;
    }
}

impl Web {
    fn dust(&self) -> f32 {
        self.shown * if self.n == 0 { 1.0 } else { 0.0 }
    }
    pub(super) fn draw(&self, rig: &mut Rig, cam: &Cam) {
        let much = self.dust();
        if much < 0.02 {
            return;
        }
        thread_local!(static DUST: Rc<Mesh> = Rc::new({
            const LUMPS: [(f32, f32, f32, f32); 7] = [(0.0, 0.0, 0.05, 0.20), (0.24, -0.05, 0.05, 0.17), (-0.25, -0.05, 0.02, 0.18), (0.10, -0.03, 0.22, 0.16), (-0.14, -0.04, 0.20, 0.15), (0.42, -0.17, 0.05, 0.12), (-0.42, -0.17, 0.08, 0.13)];
            Mesh::carve(
                &|p| LUMPS.iter().map(|&(x, y, z, r)| ellipsoid(p, vec3(x, y, z), vec3(r, 0.42 * r, r))).fold(9.0, |a, b| smin(a, b, 0.05)),
                vec3(0.0, -0.05, 0.08), vec3(1.4, 0.5, 0.9), 14, 0.3,
                &|p, _| hex(0xC9C6CC).lerp(hex(0xA9A6B0), smooth(-0.02, -0.14, p.y)),
            )
        }));
        let dust = DUST.with(Clone::clone);
        rig.add(&dust, &(rig.snug(Hook::Crown) * Affine3A::from_scale_rotation_translation(Vec3::splat(much), Quat::IDENTITY, vec3(0.0, 0.02, 0.0))), Paint::SOFT, cam);
    }
    /// The web, nine threads of it, and the spider.
    pub(super) fn air(&self, c: &mut Canvas, rig: &Rig, pose: &Pose, soft: &Soft, cam: &Cam) {
        let (s, t, u) = (self.side, self.t, self.u);
        let mut a = self.shown;
        if self.n >= 2 {
            a *= if self.n > 2 || self.alone { smooth(0.3, 0.0, u) } else { smooth(1.5, 1.1, u) };
        }
        let on = |x: f32, y: f32, z: f32| cam.at(Rig::drawn(pose, soft, vec3(x * s, y, z)));
        let wing = cam.at(Vec3::from(rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR }).translation));
        let mut ends = [on(0.76, 1.34, 0.05), on(0.78, 1.06, 0.05), on(0.66, 0.78, 0.05).lerp(wing, 0.45), wing];
        let mut top = cam.at(Vec3::from(rig.hook(Hook::Tuft).translation));
        let unit = cam.unit;
        if self.n == 2 {
            // It sticks to the hand.
            let k = smooth(0.0, 0.12, u);
            let hand = vec2(cam.x + self.hand.x * unit, cam.y - self.hand.y * unit) + vec2(0.10 * osc(u, 5.0), 0.05) * unit;
            top = top.lerp(hand, k);
            for (i, e) in ends.iter_mut().enumerate() {
                *e = e.lerp(hand + vec2((0.12 + 0.07 * i as f32) * s + 0.06 * osc(u - 0.05 * i as f32, 5.0), 0.12 + 0.13 * i as f32) * unit, k);
            }
        }
        // Out from the head it hangs a little.
        let out = vec2(0.42 * s, -0.10) * unit;
        let spoke = |i: usize, k: f32| {
            let mid = top.lerp(ends[i], 0.5) + out * (i as f32 / 3.0);
            top.lerp(mid, k).lerp(mid.lerp(ends[i], k), k)
        };
        let thread = |c: &mut Canvas, p: &dyn Fn(f32) -> Vec2, a: f32| {
            for (rgb, w) in [(0x7F86A0, 0.0105), (0xFFFFFF, 0.0050)] {
                for i in 0..5 {
                    let (from, to) = (p(i as f32 / 5.0), p((i + 1) as f32 / 5.0));
                    let mid = (from + to) * 0.5;
                    c.shape(mid, from.distance(to) * 0.5 + 0.03 * unit + 2.0, ink(rgb, a * if w > 0.006 { 0.75 } else { 1.0 }), |d| capsule(d, from - mid, to - mid, (w * unit).max(0.45)));
                }
            }
        };
        if a > 0.02 {
            for i in 0..4 {
                thread(c, &|k| spoke(i, k), a);
            }
            for (k, from) in [(0.42, 0), (0.42, 1), (0.42, 2), (0.72, 1), (0.72, 2)] {
                let (p, q) = (spoke(from, k), spoke(from + 1, k));
                thread(c, &|v| p.lerp(q, v) + vec2(0.0, 0.05 * unit * (4.0 * v * (1.0 - v))) , a);
            }
        }
        // It sleeps in there; without its web it hangs on a thread; and then it lets itself down, and runs.
        let home = spoke(2, 0.57) * 0.5 + spoke(3, 0.57) * 0.5 + vec2(0.0, 0.02 * osc(t, 0.3)) * unit;
        let ground = vec2(cam.x + (1.05 + 0.9 * smooth(1.5, 3.0, u)) * s * unit, cam.y - 0.05 * unit);
        let (at, b) = match self.n {
            0 | 1 => (home, self.shown),
            2 => {
                let swing = vec2(0.12 * osc(u, 0.8), 0.10) * unit * smooth(0.0, 0.3, u);
                (vec2(cam.x + 1.05 * s * unit, cam.y - 1.25 * unit) + swing, self.shown)
            }
            _ => {
                let from = vec2(cam.x + 1.05 * s * unit, cam.y - 1.15 * unit);
                (from.lerp(ground, smooth(0.0, 0.9, u)), self.shown * smooth(3.1, 2.7, u))
            }
        };
        if b < 0.02 {
            return;
        }
        if self.n == 2 || self.n >= 3 && u < 0.9 {
            let up = vec2(cam.x + 1.0 * s * unit, cam.y - 1.95 * unit);
            thread(c, &|k| up.lerp(at, k), b * 0.9);
        }
        let run = if self.n >= 3 && u > 1.4 { osc(u, 9.0) } else { 0.0 };
        let r = 0.062 * unit;
        for m in [-1.0, 1.0] {
            for i in 0..3 {
                let y = (i as f32 - 1.0) * 0.55 + 0.25 * run * if i % 2 == 0 { 1.0 } else { -1.0 };
                let (knee, foot) = (vec2(1.35 * m, y - 0.45) * r, vec2(1.95 * m, y + 0.45) * r);
                c.shape(at, 3.0 * r, ink(0x54496B, b), |d| capsule(d, Vec2::ZERO, knee, 0.13 * r).min(capsule(d, knee, foot, 0.13 * r)));
            }
        }
        c.shape(at, 2.0 * r, ink(0x54496B, b), |d| d.length() - r);
        for m in [-1.0, 1.0] {
            let eye = at + vec2(0.36 * m, 0.05) * r;
            if self.n < 2 {
                // Fast asleep.
                c.shape(eye, r, ink(0xFFFFFF, b), |d| capsule(d, vec2(-0.2, 0.0) * r, vec2(0.2, 0.0) * r, 0.07 * r));
            } else {
                c.shape(eye, r, ink(0xFFFFFF, b), |d| d.length() - 0.27 * r);
                c.shape(eye + vec2(0.08 * s, 0.0) * r, r, ink(0x201828, b), |d| d.length() - 0.13 * r);
            }
        }
    }
}
