//! Little things it does when nobody asks for anything. Angles were looked at on the model: look again when its shape changes.
use super::keys::{doze, grin, k, osc, wig, wings};
use super::pond::{Pond, DIVE};
use super::{Act, Ctx, Flow};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::grow::temper;
use crate::mien;
use crate::mood::Band;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{glide, hold, smooth};
use glam::{vec2, vec3};
use std::f32::consts::TAU;

/// The pose of `name` at `t` seconds. `s` 1: with the side on the right of the picture, -1: the other. Returns its length.
pub fn pose(name: &str, p: &mut Pose, t: f32, s: f32) -> f32 {
    let (i, j) = if s > 0.0 { (0, 1) } else { (1, 0) };
    match name {
        "weight" => {
            let a = k!(t; 0 0, 0.45 1, 2.6 1, 3.1 0) * s;
            (p.hips.x, p.lean.z, p.head.z) = (0.055 * a, -0.055 * a, 0.045 * a);
            3.1
        }
        "shrug" => {
            for q in 0..2 {
                let u = t - if q == i { 0.0 } else { 0.10 };
                (p.wing[q].raise, p.wing[q].swing) = (k!(u; 0 0, 0.14 0.42, 0.26 0.1, 0.38 0.3, 0.6 0), -0.25 * k!(u; 0 0, 0.2 1, 0.6 0));
            }
            p.squash = k!(t; 0 1, 0.12 0.97, 0.36 1.02, 0.8 1);
            0.9
        }
        "smack" => {
            p.beak = k!(t; 0 0, 0.07 0.22, 0.16 0, 0.26 0.18, 0.35 0, 0.46 0.1, 0.55 0);
            p.head.x = 0.05 * k!(t; 0 0, 0.2 1, 0.7 0);
            0.7
        }
        "alert" => {
            let a = k!(t; 0 0, 0.18 1, 1 1, 1.4 0);
            (p.crane.y, p.squash) = (0.10 * a, 1.0 + 0.05 * a);
            for e in &mut p.face.eye {
                (e.upper, e.lower, e.size) = (1.0 + 0.06 * a, 1.0 + 0.04 * a, 1.0 + 0.06 * a);
            }
            1.4
        }
        "wag" => {
            // from the front the tail is hidden: the whole behind has to do it
            let (w, h) = (wig(t, 6.0, 0.0, 0.70), hold(t, 0.75, 0.08, 0.25));
            p.tail = vec2(w * 1.1, 0.35 * h);
            p.hips.x = w * 0.055;
            p.lean = vec3(0.0, -w * 0.18, w * 0.05);
            p.head = vec3(0.0, w * 0.14, -w * 0.05);
            p.squash = 1.0 - 0.03 * h;
            0.8
        }
        "wagback" => {
            // turns its back, looks over its shoulder, wags twice
            let (a, w) = (k!(t; 0 0, 0.45 1, 2 1, 2.5 0), wig(t, 6.0, 0.62, 1.15) + wig(t, 6.0, 1.35, 1.95));
            p.yaw = 2.2 * a * s;
            p.head = vec3(0.0, k!(t; 0 0, 0.12 0.3, 0.6 -1.22, 1.9 -1.22, 2.4 0) * s, 0.12 * a * s);
            p.tail = vec2(w * 1.2, 0.5 * a);
            p.lean = vec3(-0.10 * a, -w * 0.14, 0.0);
            (p.face.smile, p.curious) = (0.25 + 0.6 * a, 1.0 - a);
            2.7
        }
        "eyelook" => {
            // one eye, then the other
            let g = |u: f32| k!(u; 0 0, 0.24 1, 1.35 1, 1.62 -1, 2.55 -1, 2.8 0) * s;
            p.head = vec3(0.0, 0.62 * g(t), 0.24 * g(t - 0.06));
            p.lean.z = 0.08 * g(t - 0.06);
            p.face.look = [-0.8 * g(t), 0.2];
            p.curious = 0.0;
            2.9
        }
        "lookup" => {
            let a = k!(t; 0 0, 0.35 1, 1.9 1, 2.3 0);
            p.head = vec3(0.24, 0.42 * s, 0.20 * s) * a;
            p.lean = vec3(0.05, 0.0, 0.06 * s) * a;
            p.curious = 1.0 - a;
            2.4
        }
        "nod" => {
            for (n, a) in [1.0, 0.85, 0.65, 0.45].into_iter().enumerate() {
                // down quickly, up slowly, less every time
                let u = (t - 0.10 - n as f32 * 0.38) / 0.38;
                let d = if u < 0.38 { smooth(0.0, 0.38, u) } else { smooth(1.0, 0.38, u) } * a;
                p.head.x -= 0.30 * d;
                p.squash -= 0.02 * d;
            }
            p.face.smile = 0.7;
            1.7
        }
        "shake" => {
            let e = k!(t; 0.28 0, 0.46 1, 0.9 0.85, 1.3 0);
            let w = |late: f32| osc(t - 0.30 - late, 6.0) * e * s;
            p.head = vec3(0.0, w(0.0) * 0.55, w(0.03) * 0.16);
            p.lean.y = w(0.035) * 0.24;
            p.tail.x = wig(t, 8.0, 0.0, 0.32) + w(0.06) + wig(t, 6.0, 1.28, 1.75) * 0.8;
            for q in 0..2 {
                p.wing[q].raise = 0.50 * e + w(0.05) * [0.22, -0.22][q];
            }
            p.squash = k!(t; 0.08 1, 0.3 0.9, 0.5 0.98, 1.15 0.98, 1.38 1.07, 1.7 1);
            p.breath = k!(t; 0.08 0, 0.3 1, 1.3 1, 1.75 0);
            if t > 0.16 && t < 1.22 {
                p.face.eye = [Eye::SQUEEZE; 2];
            }
            p.curious = 0.0;
            1.8
        }
        "preen" => {
            // the shoulder, then the chest; nibbles come in bursts
            let (a, b) = (k!(t; 0 0, 0.12 -0.12, 0.45 1, 2.3 1, 2.65 0), k!(t; 2.75 0, 3.05 1, 4.6 1, 4.9 0));
            let n = if (t * 1.3).fract() < 0.72 { hold(t - 0.5, 1.75, 0.1, 0.1) + hold(t - 3.1, 1.45, 0.1, 0.1) } else { 0.0 };
            let (z, slide) = (osc(t, 8.0) * n, smooth(0.5, 2.2, t));
            p.yaw = -0.25 * a * s;
            p.lean = vec3(-0.08 * b, 0.12 * a * s, 0.0);
            p.head = vec3(-(0.28 + 0.12 * slide) * a - 0.52 * b + z * 0.03, 0.95 * a * s, -0.20 * a * s);
            p.crane = vec3(0.06 * a * s, -0.06 * slide * a + z * 0.008, 0.0);
            (p.wing[i].raise, p.wing[i].swing) = (0.50 * a, 0.20 * a);
            let y = (a.max(0.0) + b).min(1.0);
            p.beak = 0.18 * n + 0.12 * z;
            doze(p, y);
            p.curious = 1.0 - y;
            5.2
        }
        "legwing" => {
            // backwards, and that side turned to us, or nobody sees it
            let (on, a) = (k!(t; 0 0, 0.4 1, 2.75 1, 3.2 0), k!(t; 0.3 0, 0.42 -0.06, 1.35 1, 2.25 1, 2.75 0));
            let (b, shiver) = (k!(t - 0.12; 0.35 0, 1.35 1, 2.25 1, 2.8 0), osc(t, 10.0) * hold(t - 1.35, 0.95, 0.15, 0.2));
            p.yaw = -0.95 * on * s;
            p.hips = vec3(-0.10 * on * s, 0.0, 0.03 * a);
            p.lean = vec3(-0.12 * a, 0.0, (0.13 * on + shiver * 0.010) * s);
            p.head = vec3(0.08 * a, 0.40 * on * s, -0.10 * on * s);
            p.foot[i].at = vec3(0.05 * s, 0.05, -0.27) * a;
            p.foot[i].pitch = -0.80 * a;
            p.foot[j].at.x = 0.07 * on * s;
            (p.wing[i].raise, p.wing[i].swing) = (0.80 * b + shiver * 0.02, -1.35 * b);
            p.tail = vec2(0.7 * a * s, 0.3 * a);
            p.squash = k!(t; 0 1, 0.3 0.97, 1.35 1.03, 2.25 1.03, 2.95 0.95, 3.3 1.02, 3.6 1);
            p.breath = k!(t; 0.35 0, 1.35 0.9, 2.25 0.9, 3 0);
            grin(p, k!(t; 0.45 0, 1.2 0.85, 2.3 0.85, 2.8 0));
            p.curious = 1.0 - on;
            3.6
        }
        "wingsup" => {
            let a = k!(t; 0 0, 0.25 -0.15, 0.9 1, 1.55 1, 2.05 0);
            let shiver = osc(t, 10.0) * hold(t - 0.9, 0.65, 0.1, 0.2);
            // (Out to the sides: straight up, so short a wing is behind its cheek.)
            wings(p, 1.25 * a + shiver * 0.03, 0.10 * a.max(0.0));
            p.squash = k!(t; 0 1, 0.25 0.94, 0.9 1.09, 1.55 1.09, 1.95 0.95, 2.3 1);
            p.crane.y = 0.04 * a;
            p.face.smile = 0.25 + 0.6 * a.max(0.0);
            grin(p, k!(t; 0.4 0, 0.9 1, 1.6 1, 2 0));
            2.3
        }
        "flap" => {
            // crouches, stands tall, five beats and a slow last one, folds one wing after the other
            let (up, x) = (k!(t; 0.22 0, 0.48 1, 1.3 1, 1.6 0), ((t - 0.40) * 6.5).clamp(0.0, 5.5));
            for q in 0..2 {
                let late = if q == i { 0.0 } else { 1.0 };
                let y = (x - 0.06 * late) * TAU;
                let fold = k!(t - 0.08 * late; 0.22 0, 0.46 1, 1.28 1, 1.62 0);
                p.foot[q].pitch = -0.25 * up;
                (p.wing[q].raise, p.wing[q].swing) = (fold * (0.92 + 0.42 * (y + 0.45 * y.sin()).cos()), fold * 0.10);
            }
            p.squash = k!(t; 0 1, 0.22 0.86, 0.48 1.12, 1.3 1.08, 1.55 0.93, 1.8 1.03, 2.05 1);
            p.at.y = 0.03 * up * (0.5 - 0.5 * (x * TAU).cos());
            p.lean.x = 0.10 * up;
            p.crane.y = 0.05 * up;
            p.tail.x = wig(t, 6.0, 1.55, 2.05);
            p.face.smile = 0.25 + 0.6 * up;
            2.1
        }
        "oneleg" => {
            // rests at 1.2 s
            let (on, up) = (k!(t; 0 0, 0.45 1, 1.7 1, 2.1 0), k!(t; 0.3 0, 0.8 1, 1.5 1, 1.8 0));
            p.hips.x = -0.13 * on * s;
            p.lean.z = 0.15 * on * s;
            p.head.z = -0.09 * on * s;
            // (Pulled up under the edge of its belly, not out in front of it.)
            p.foot[i].at = Rig::just(vec3(-0.05 * s, 0.18, -0.02)) * up;
            p.foot[i].pitch = -0.30 * up;
            p.foot[j].at.x = 0.10 * on * s;
            p.wing[i].raise = 0.16 * up;
            2.2
        }
        "squat" => {
            // rests at 1.4 s
            let (a, w) = (k!(t; 0 0, 0.12 -0.1, 0.55 1, 1.6 1, 2.1 0), wig(t, 3.5, 0.5, 1.15));
            p.hips = vec3(w * 0.03, -0.05 * a, 0.0);
            p.lean.z = -w * 0.05;
            p.squash = 1.0 - 0.10 * a;
            for f in &mut p.foot {
                f.at.z = -0.17 * a;
            }
            wings(p, 0.12 * a, 0.0);
            2.2
        }
        "nap" => {
            // lids rise and sink, it sits, turns its back and lays the bill on it: the face stays in sight. Rests at 5.2 s
            let (a, y) = (k!(t; 1.6 0, 1.75 -0.08, 2.2 1, 6.6 1, 7.1 0), k!(t; 2.4 0, 3.2 1, 6 1, 6.8 0));
            let (b, snug) = (k!(t; 2.6 0, 3.8 1, 5.6 1, 6.2 0), wig(t, 2.2, 3.75, 4.9));
            p.yaw = 2.15 * y * s;
            p.hips.y = -0.05 * a;
            p.squash = 1.0 - 0.10 * a;
            p.lean.y = -0.15 * b * s;
            p.head = vec3(-0.20 * b - 0.03 * snug, -1.30 * b * s, (-0.08 * b + 0.05 * snug) * s);
            p.crane = vec3(0.0, -0.17, -0.06) * b;
            for f in &mut p.foot {
                f.at.z = -0.17 * a;
            }
            wings(p, 0.10 * a, 0.0);
            p.tail.y = 0.2 * a;
            mien::drowsy(k!(t; 0 0, 0.4 0.45, 0.8 0.1, 1.3 0.55, 1.7 0.3, 2.5 0.62, 3.3 0.62, 3.7 1, 5.3 1, 5.7 0.6, 6 0.3, 6.3 0.5, 6.9 0)).put(p);
            p.curious = 1.0 - y;
            7.2
        }
        "dabble" => {
            // one eye on the ground, then nibbles and sweeps like a duck, not pecking like a hen; swallows
            let (first, a) = (k!(t; 0 0, 0.2 1, 0.45 1, 0.65 0), k!(t; 0.45 0, 0.6 -0.1, 0.95 1, 2.7 1, 3 0));
            let (up, go) = (k!(t; 2.95 0, 3.2 1, 3.55 1, 3.8 0), hold(t - 0.95, 1.75, 0.1, 0.15));
            let z = osc(t, 10.0) * go;
            p.yaw = 0.62 * s * k!(t; 0 0, 0.35 1, 3.5 1, 4 0);
            // So fat a belly does not fold: it leans forward from its feet and stretches its neck.
            p.hips = vec3(0.0, -0.05, -0.10) * a;
            p.lean.x = -0.46 * a + 0.05 * up;
            p.crane = vec3(0.0, -0.10, 0.12) * a;
            p.head = vec3(-0.20 * a + 0.35 * up - 0.12 * first + z * 0.02, go * 0.24 * osc(t, 0.8) + 0.45 * first * s, -0.15 * first * s);
            p.beak = 0.16 * go + 0.14 * z + 0.05 * up * (1.0 - (t * 5.0 * TAU).cos());
            p.tail = vec2(wig(t, 6.0, 3.3, 3.95), 0.9 * a);
            wings(p, 0.22 * a, 0.0);
            p.curious = 0.0;
            4.0
        }
        "toes" => {
            // counts them: one foot, a nod, the other foot, a nod, and is puzzled by the sum
            let (a, g) = (k!(t; 0 0, 0.3 1, 2.5 1, 2.8 0), k!(t; 0.3 0, 0.5 1, 1.2 1, 1.5 -1, 2.2 -1, 2.5 0) * s);
            p.head = vec3(
                -0.42 * a - 0.10 * (hold(t - 0.75, 0.3, 0.1, 0.18) + hold(t - 1.75, 0.3, 0.1, 0.18)),
                0.32 * g,
                0.24 * s * k!(t; 2.5 0, 2.75 1, 3.3 1, 3.6 0),
            );
            (p.lean.x, p.hips.x) = (-0.10 * a, -0.05 * g);
            (p.foot[0].pitch, p.foot[1].pitch) = (0.65 * g.max(0.0), 0.65 * (-g).max(0.0));
            p.curious = 1.0 - a;
            3.7
        }
        "upend" => {
            // tips over into the pond under it (see pond.rs): belly to us, paddles to keep its balance, nearly falls, pops out and has eaten something
            let (on, slip) = (k!(t; 0.62 0, 0.75 -0.03, 1.1 1.04, 1.3 1, 4.7 1, 5.15 -0.03, 5.4 0), hold(t - 3.3, 0.8, 0.1, 0.3));
            let up = on.clamp(0.0, 1.0);
            p.yaw = s * k!(t; 0 0, 0.4 0.98, 0.75 0.98, 1.1 2.3, 4.7 2.3, 5.1 0.98, 5.7 0.98, 6.2 0);
            (p.pivot, p.pitch) = (0.6, -2.85 * on);
            p.roll = up * (0.06 * osc(t, 0.9) + 0.16 * slip * osc(t, 2.5));
            p.at.y = up * (0.04 * osc(t, 0.8) - 0.30) - 0.12 * hold(t - 4.45, 0.3, 0.15, 0.15)
                + 0.35 * (hold(t - 0.7, 0.4, 0.2, 0.2) + hold(t - 4.8, 0.42, 0.2, 0.2));
            for q in 0..2 {
                let z = [1.0, -1.0][q] * osc(t, if t < 3.3 { 2.6 } else { 5.0 });
                p.foot[q].at = vec3(0.0, 0.03, 0.10 * z) * up;
                p.foot[q].pitch = (0.45 * z - 0.15) * up;
            }
            p.at.x = 0.7 * p.yaw.sin() * p.pitch.sin();
            p.head = vec3(-0.35 * k!(t; 0.1 0, 0.4 1, 0.6 1, 0.9 0), 0.0, -0.15 * s * k!(t; 0.1 0, 0.4 1, 0.6 1, 0.9 0));
            wings(p, 0.15 * up + 0.75 * slip * up, 0.0);
            p.tail.x = wig(t, 6.0, 5.4, 6.1);
            p.squash = k!(t; 0.4 1, 0.65 0.9, 0.9 1.06, 1.2 1, 4.7 1, 5 1.06, 5.25 0.86, 5.5 1.03, 5.8 1);
            p.beak = 0.18 * k!(t; 5.6 0, 5.7 1, 5.8 0, 5.9 1, 6 0, 6.1 1, 6.2 0);
            p.curious = 0.0;
            6.5
        }
        "yawn" => {
            // the head goes up only a little: further, and the open mouth is hidden behind the upper beak
            let a = k!(t; 0.25 0, 0.95 1, 1.28 1, 1.55 0);
            mien::yawn(t * 0.52).put(p);
            p.beak = k!(t; 0.15 0, 0.5 0.35, 0.95 1, 1.28 1, 1.45 0, 1.6 0.22, 1.7 0, 1.82 0.16, 1.92 0);
            p.head = vec3(
                k!(t; 0 0, 0.18 -0.06, 0.95 0.1, 1.28 0.12, 1.52 -0.08, 1.9 0),
                0.0,
                0.10 * a * s + 0.012 * osc(t, 11.0) * hold(t - 0.95, 0.33, 0.05, 0.05),
            );
            p.crane.y = 0.06 * a;
            p.squash = k!(t; 0 1, 0.18 0.98, 0.95 1.07, 1.28 1.07, 1.52 0.95, 1.9 1);
            p.breath = a;
            wings(p, 0.35 * a, 0.0);
            2.0
        }
        "hiccup" => {
            for (n, at) in [0.4, 1.9, 3.1, 4.0].into_iter().enumerate() {
                // higher every time
                let u = t - at;
                if !(0.0..0.9).contains(&u) {
                    continue;
                }
                let h = k!(u; 0 0, 0.05 -0.3, 0.12 1, 0.34 0) * (0.7 + 0.15 * n as f32);
                p.crane.y = 0.09 * h;
                p.head.x = 0.12 * h;
                p.squash = 1.0 + 0.06 * h;
                p.beak = 0.40 * h.max(0.0);
                wings(p, 0.5 * h.max(0.0), 0.0);
                p.face.blush = 1.0;
                if u < 0.55 {
                    for e in &mut p.face.eye {
                        (e.upper, e.lower, e.size) = (1.08, 1.05, 1.08);
                    }
                }
            }
            5.0
        }
        "sneeze" => {
            // two breaths in, a stop (the joke is in the stop), out
            p.head = vec3(k!(t; 0 0, 0.22 0.12, 0.34 0.07, 0.58 0.24, 0.82 0.26, 0.9 -0.52, 1.05 -0.42, 1.3 0), wig(t, 7.0, 1.12, 1.55) * 0.35, 0.0);
            p.crane.z = k!(t; 0.82 0, 0.9 0.1, 1.2 0);
            p.beak = k!(t; 0 0, 0.58 0.28, 0.82 0.32, 0.89 1, 1.02 0.3, 1.15 0);
            wings(p, k!(t; 0.4 0, 0.82 0.3, 0.92 0.9, 1.3 0), 0.0);
            p.squash = k!(t; 0 1, 0.58 1.05, 0.82 1.06, 0.9 0.86, 1.15 1.02, 1.35 1);
            p.breath = k!(t; 0 0, 0.22 0.5, 0.34 0.4, 0.6 1, 0.82 1, 0.9 0);
            doze(p, k!(t; 0.1 0, 0.58 0.55, 0.82 0.8, 0.83 0));
            if (0.84..1.12).contains(&t) {
                p.face.eye = [Eye::SQUEEZE; 2];
                p.face.smile = 0.0;
            }
            p.curious = 0.0;
            1.9
        }
        "scratch" => {
            // its legs are too short for this: the tip of the wing does it
            let (a, z) = (k!(t; 0 0, 0.3 1, 1.45 1, 1.8 0), osc(t, 7.0) * hold(t - 0.32, 1.1, 0.06, 0.1));
            p.lean.z = -0.06 * a * s;
            p.face.smile = 0.25 + 0.6 * a;
            (p.wing[i].raise, p.wing[i].swing) = (-0.30 * a + z * 0.14, 2.30 * a + z * 0.12);
            p.head = vec3(0.0, 0.15 * a * s, -0.20 * a * s + z * 0.025);
            p.face.eye[i].lower = 1.0 - 1.74 * a;
            1.9
        }
        _ => {
            // shy: both wings to the cheeks
            let a = k!(t; 0 0, 0.25 1, 1.7 1, 2.1 0);
            wings(p, -0.30 * a, 2.30 * a);
            p.head.x = -0.12 * a;
            p.lean.y = 0.10 * a * osc(t, 1.6);
            p.squash = 1.0 - 0.04 * a;
            (p.face.smile, p.face.blush) = (0.25 + 0.75 * a, 0.7 + 0.8 * a);
            grin(p, a);
            2.2
        }
    }
}

/// The little ones, and the chance of each to get into a round when it is happy, calm, low, sad. Nothing comes twice in a round.
const SMALL: &[(&str, [f32; 4])] = &[
    ("weight", [1.0, 1.0, 1.0, 0.6]),
    ("eyelook", [1.0, 1.0, 0.6, 0.2]),
    ("wag", [1.0, 0.8, 0.2, 0.05]),
    ("preen", [0.9, 0.9, 0.5, 0.2]),
    ("shrug", [0.8, 0.8, 0.4, 0.1]),
    ("shake", [0.35, 0.35, 0.3, 0.1]),
    ("dabble", [0.8, 0.5, 0.2, 0.0]),
    ("legwing", [0.6, 0.6, 0.3, 0.1]),
    ("smack", [0.6, 0.6, 0.3, 0.1]),
    ("wingsup", [0.5, 0.5, 0.2, 0.0]),
    ("wagback", [0.7, 0.4, 0.0, 0.0]),
    ("nod", [0.7, 0.3, 0.0, 0.0]),
    ("toes", [0.4, 0.4, 0.3, 0.0]),
    ("lookup", [0.4, 0.4, 0.4, 0.3]),
    ("oneleg", [0.4, 0.4, 0.3, 0.0]),
    ("scratch", [0.3, 0.3, 0.2, 0.1]),
    ("yawn", [0.2, 0.25, 0.5, 0.4]),
    ("alert", [0.3, 0.2, 0.1, 0.0]),
    ("squat", [0.15, 0.35, 0.8, 1.0]),
    ("sneeze", [0.06, 0.06, 0.06, 0.03]),
];
/// All of them. The last five want a reason: nobody is there; eaten too fast; praised; time for something bigger.
pub const ALL: &[&str] = &[
    "weight", "eyelook", "wag", "preen", "shrug", "shake", "dabble", "legwing", "smack", "wingsup", "wagback", "nod", "toes", "lookup", "oneleg",
    "scratch", "yawn", "alert", "squat", "sneeze", "nap", "hiccup", "shy", "flap", "upend",
];

pub fn by_name(name: &str) -> Option<Box<dyn Act>> {
    let name = ALL.iter().find(|n| **n == name)?;
    Some(Box::new(Gesture { name, side: 0.0, rate: 1.0, size: 1.0, rest: 0.0, eye: 0.0, still: false, wakes: false, pond: Pond::default() }))
}
pub fn small(p: &mut Pet) -> Option<Box<dyn Act>> {
    if p.world.quiet > 300.0 {
        return by_name("nap");
    }
    let ahead = |a: u32, b: u32| (a + 1440 - b) % 1440; // minutes from b to a, round the clock
    let (now, band) = (
        p.now.minutes(),
        match p.mood.band() {
            Band::Happy => 0,
            Band::Calm => 1,
            Band::Low => 2,
            _ => 3,
        },
    );
    let (up, bed) = (ahead(now, p.settings.wake), ahead(p.settings.bed, now));
    if bed < 10 && p.rng.chance(0.5) {
        return by_name("yawn");
    }
    if let Some(a) = temper::habit(p) {
        return Some(a);
    }
    for _ in 0..4 * SMALL.len() {
        let (name, w) = SMALL[p.bags.draw("small", SMALL.len(), &mut p.rng)];
        let hour = match name {
            "legwing" | "wingsup" if up < 60 => 2.5,
            "yawn" if up < 30 || bed < 60 => 3.0,
            "preen" if up < 60 || bed < 60 => 2.0,
            "squat" | "yawn" if (750..870).contains(&now) => 2.5,
            _ => 1.0,
        };
        if p.rng.unit() < w[band] * hour * temper::leans(&p.memory, name) && !p.brain.recent.contains(&name) {
            p.brain.recent.rotate_right(1);
            p.brain.recent[0] = name;
            return by_name(name);
        }
    }
    None
}
/// What often follows: that is what makes an act look meant.
fn after(name: &str) -> &'static [(&'static str, f32)] {
    match name {
        "nap" => &[("legwing", 0.6), ("yawn", 0.6)],
        "squat" => &[("legwing", 0.3), ("wag", 0.5)],
        "preen" => &[("shake", 0.3), ("wag", 0.5)],
        "upend" => &[("shake", 0.8)],
        "flap" => &[("wag", 0.7)],
        "dabble" => &[("smack", 0.5)],
        "oneleg" => &[("weight", 0.6)],
        _ => &[],
    }
}

/// What is heard (`Ctx::score`) of the two bigger ones: what it has found down there; and its wings, beat by beat.
const MEAL: &[(f32, Sound, f32, f32)] = &[(5.72, Chew, 1.2, 0.80), (5.92, Chew, 1.3, 0.70), (6.12, Chew, 1.2, 0.60)];
const BEATS: &[(f32, Sound, f32, f32)] = &[
    (0.42, Flap, 1.00, 0.50), (0.57, Flap, 1.06, 0.50), (0.73, Flap, 1.00, 0.50), (0.88, Flap, 1.06, 0.50), (1.04, Flap, 1.00, 0.50), (1.19, Flap, 0.90, 0.40),
    (1.60, Step, 0.90, 0.70),
];

pub struct Gesture {
    name: &'static str,
    side: f32,
    rate: f32,
    size: f32,
    rest: f32,
    eye: f32,
    still: bool,
    wakes: bool,
    pond: Pond,
}

impl Act for Gesture {
    fn name(&self) -> &'static str {
        self.name
    }
    fn pace(&self) -> f32 {
        if self.still {
            // It only breathes; asleep, more slowly.
            if self.name == "nap" { 8.0 } else { 12.0 }
        } else if matches!(self.name, "shake" | "flap" | "sneeze" | "hiccup" | "upend") {
            60.0
        } else {
            30.0
        }
    }
    /// First the one eye, only then whatever is due.
    fn busy(&self) -> bool {
        self.wakes
    }
    fn casts(&self) -> bool {
        self.pond.open == 0.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // Poses that last: the second at which its clock stands still, and for how long.
        let (stop, least, most) = match self.name {
            "squat" => (1.4, 60.0, 240.0),
            "oneleg" => (1.2, 6.0, 20.0),
            "nap" => (5.2, 9e3, 9e3),
            _ => (99.0, 0.0, 0.0),
        };
        // Never twice quite the same.
        if self.side == 0.0 {
            let whole = self.name == "upend";
            // Those that lean or tip over do that to where there is room for it.
            let side = match self.name {
                "upend" => c.side(1.0, 1.5),
                "oneleg" => c.side(1.0, 1.15),
                "dabble" | "preen" => c.side(1.15, 1.0),
                _ => c.rng.sign(),
            };
            (self.side, self.rate, self.size) = (side, c.rng.range(0.90, 1.12), if whole { 1.0 } else { c.rng.range(0.88, 1.12) });
            self.rest = c.rng.range(least, most);
        }
        let over = (c.t * self.rate - stop).max(0.0);
        // Somebody is back.
        if self.name == "nap" && over > 0.0 && !self.wakes && c.world.quiet < 2.0 {
            (self.wakes, self.rest) = (true, over + 1.6);
        }
        self.still = over > 0.0 && over < self.rest;
        self.wakes &= self.still;
        let clock = |t: f32| t.min(stop) + (t - stop - self.rest).max(0.0);
        let (t, before) = (clock(c.t * self.rate), clock((c.t - c.dt).max(0.0) * self.rate));
        let mut full = Pose::default();
        let len = pose(self.name, &mut full, t, self.side);
        *c.pose = Pose::default().mix(&full, self.size);
        (c.pose.face, c.pose.curious) = (full.face, full.curious);
        if self.name == "nap" {
            // half of its brain is awake: now and then the eye on the pointer's side opens
            glide(&mut self.eye, (self.still && (over % 41.0 > 39.8 || self.wakes)) as u8 as f32, 0.07, c.dt);
            let e = &mut c.pose.face.eye[c.hand.pointer.is_some_and(|q| q.x < c.spot.x) as usize];
            e.upper += (0.75 - e.upper) * self.eye;
        }
        if self.name == "upend" {
            self.pond.dive(c, t, k!(t; 0.5 0, 0.85 1, 5.2 1, 5.9 0));
            for at in [0.93, 4.86] {
                if t >= at && before < at {
                    self.pond.splash(c);
                }
            }
        }
        for notes in match self.name {
            "upend" => &[DIVE, MEAL][..],
            "flap" => &[BEATS],
            _ => &[],
        } {
            c.score(before, t, notes);
        }
        for &(at, v) in match self.name {
            "shake" => &[(1.30, 1.0)][..],
            "flap" => &[(1.60, -1.2)],
            "squat" => &[(0.50, -1.2)],
            "nap" => &[(2.15, -1.0)],
            "sneeze" => &[(0.86, -2.2)],
            "upend" => &[(5.22, -2.0)],
            "hiccup" => &[(0.46, 1.2), (1.96, 1.3), (3.16, 1.4), (4.06, 1.6)],
            _ => &[],
        } {
            if t >= at && before < at {
                c.soft.bounce(v);
                c.soft.kick(Node::Belly, vec3(0.0, 0.5 * v, 0.0));
            }
        }
        if t <= len {
            return Flow::Stay;
        }
        after(self.name).iter().find(|f| c.rng.chance(f.1)).and_then(|f| by_name(f.0)).map_or(Flow::Done, Flow::Then)
    }
    /// The desktop is its pond: a round of water opens under it.
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.pond.front(c, cam, None);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.pond.air(c, cam);
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.pond.pack(dt)
    }
}
