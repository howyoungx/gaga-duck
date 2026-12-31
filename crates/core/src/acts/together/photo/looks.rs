//! How it stands for its photograph, and what is on the photograph.
use crate::acts::keys::osc;
use crate::face::Eye;
use crate::look;
use crate::mien;
use crate::pose::{Pose, LIMP};
use crate::rig::Rig;
use crate::util::{bump, lerp};
use glam::{vec2, Vec2};
use std::f32::consts::PI;

/// What the button does to it, by name for the studio; and what only comes when it has held its breath for too long, or has laughed.
pub const WAYS: &[&str] = &["halfshut", "sneeze", "back", "close", "flies", "scratch"];
pub const SNEEZE: usize = 1;
pub const BACK: usize = 2;
pub const CLOSE: usize = 3;
pub const FLIES: usize = 4;
const SCRATCH: usize = 5;
pub const FLAT: usize = 10;
pub const GOOD: usize = 11;

/// The pose: the better side of its face, chin up, a wing on its hip, and not one hair out of place.
pub fn strikes(p: &mut Pose, k: f32, side: f32) {
    p.yaw += 0.35 * side * k;
    p.head.x += 0.10 * k;
    p.head.z -= 0.06 * side * k;
    p.squash *= 1.0 + 0.03 * k;
    let w = &mut p.wing[usize::from(side > 0.0)];
    w.raise += 0.62 * k;
    w.swing -= 0.35 * k;
    w.twist += 0.5 * k;
    p.tuft += LIMP * 0.45 * k;
    p.tail.y += 0.25 * k;
    mien::SMUG.looking(-0.25 * side, 0.05).on(p, k.clamp(0.0, 1.0));
    p.curious *= 1.0 - k.clamp(0.0, 1.0);
}
/// It gets better still; and a wink.
pub fn shines(p: &mut Pose, k: f32, wink: f32) {
    mien::TOUCHED.looking(-0.2, 0.1).on(p, 0.8 * k);
    p.face.tears *= 0.4;
    p.head.x += 0.05 * k;
    if wink > 0.0 {
        mien::WINK.looking(-0.2, 0.05).on(p, (1.6 * wink).min(1.0));
        p.face.tongue = 0.0;
        p.head.z += 0.12 * wink;
    }
}
/// Beauty is held breath.
pub fn strains(p: &mut Pose, k: f32, t: f32) {
    if k <= 0.0 {
        return;
    }
    let on = (3.0 * k).min(1.0);
    mien::TICKLED.on(p, crate::util::smooth(0.45, 0.65, k));
    p.beak *= 1.0 - on;
    p.face.brow = on;
    p.face.worry = on;
    p.face.pupil = lerp(p.face.pupil, 0.7, on);
    p.cheek = [0.95 * on; 2];
    p.flush = 0.25 + 0.75 * k;
    p.squash *= 1.0 + 0.07 * k;
    p.hips.x += (0.008 + 0.018 * k) * osc(t, 15.0);
    p.head.y += 0.03 * k * osc(t, 12.0);
    p.wing[0].raise += 0.25 * k + 0.05 * osc(t, 14.0) * k;
}
/// Nobody looks, and so it looks like this.
pub fn lovely(p: &mut Pose, k: f32, t: f32) {
    mien::LAUGH.on(p, k);
    p.beak = lerp(p.beak, 0.62, k);
    p.head.z += 0.13 * k;
    p.head.x += 0.10 * k + 0.03 * osc(t, 3.0) * k;
    p.yaw -= 0.16 * k;
    p.wing.iter_mut().for_each(|w| w.raise += 0.45 * k);
    p.squash *= 1.0 + 0.02 * osc(t, 3.0) * k;
}

/// `u` seconds after the button. It is all there at 0.
#[optimize(size)]
pub fn ruined(p: &mut Pose, look: usize, u: f32) {
    let shiver = osc(u, 11.0) * (-6.0 * u).exp();
    p.life = 0.0;
    p.curious = 0.0;
    match look {
        SNEEZE => {
            mien::TICKLED.put(p);
            p.beak = 1.0;
            p.face.smile = -0.8;
            p.head.x -= 0.34;
            p.head.y -= 0.35 + 0.10 * shiver;
            p.head.z += 0.42;
            p.lean.x += 0.24;
            p.squash *= 0.90 + 0.05 * shiver;
            p.tuft += vec2(-0.9, 0.5);
            p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (1.0, -0.7));
        }
        BACK => {
            p.yaw += PI - 0.12;
            p.lean.x += 0.48;
            p.head.x -= 0.5;
            p.tail = vec2(0.35 * osc(u, 5.0), 0.9);
            p.squash *= 0.93 + 0.04 * shiver;
            p.wing.iter_mut().for_each(|w| w.raise += 0.5);
        }
        CLOSE => {
            mien::SQUINT.looking(0.0, -0.4).put(p);
            p.face.cross = 2.4;
            p.beak = 0.75;
            p.face.tongue = 0.7;
            p.size = 1.24;
            p.lean.x += 0.22;
            p.head.x += 0.16;
            p.head.z -= 0.16;
            p.squash *= 1.0 + 0.04 * shiver;
        }
        FLIES => {
            mien::STARTLED.looking(0.5, -0.1).put(p);
            p.head.x += 0.18;
            p.head.y -= 0.25;
            p.lean.z += 0.12;
            p.wing.iter_mut().for_each(|w| w.raise += 1.5 + 0.1 * shiver);
            p.squash *= 1.06;
        }
        SCRATCH => {
            mien::STARTLED.looking(-0.9, 0.5).put(p);
            p.beak = 0.9;
            p.roll += 0.42 + 0.22 * u + 0.03 * shiver;
            p.head.z += 0.25;
            p.foot[0].at = glam::vec3(0.20, 0.42, 0.42);
            p.foot[0].pitch = 0.9;
            p.foot[0].yaw = 0.5;
            p.wing[0].raise += 1.9;
            p.wing[1].raise += 1.2;
        }
        FLAT => {
            let up = 0.30 * crate::util::smooth(0.70, 1.0, u);
            mien::DIZZY.put(p);
            p.face.eye = [Eye { upper: 0.10, lower: 0.12, tilt: 0.0, ..Eye::OPEN }; 2];
            p.beak = 0.30;
            p.squash = 0.50 + up + 0.05 * shiver;
            p.wing.iter_mut().for_each(|w| w.raise += 1.35);
            p.tuft += LIMP;
            p.foot.iter_mut().for_each(|f| f.yaw += 0.5);
        }
        20..=29 => super::half::ruined(p, look, u),
        _ => {
            // Between two blinks, and it was just about to say something.
            let lid = |upper, lower, tilt| Eye { upper, lower, tilt, size: 1.06, ..Eye::OPEN };
            mien::DIZZY.put(p);
            p.face.eye = [lid(-0.02, 0.62, 0.22), lid(0.34, 0.86, -0.10)];
            p.face.look = [0.3, 1.0];
            p.face.tongue = 1.6;
            p.face.heavy = 0.9;
            p.face.wry = 1.0;
            p.beak = 0.50;
            p.cheek = [0.65, 0.0];
            p.head.z += 0.30 + 0.03 * shiver;
            p.head.x -= 0.06;
            p.squash *= 0.95 + 0.03 * shiver;
            p.tuft += vec2(-0.75, 0.55);
            p.wing[0].raise += 0.35;
        }
    }
}
/// Where the camera sees nothing but beak.
pub fn close() -> Vec2 {
    let mut p = Pose::default();
    ruined(&mut p, CLOSE, 0.0);
    Rig::place(&p, look::JAW).truncate() + vec2(0.0, 0.12)
}
/// It makes that face once more: for its badge.
pub fn again(p: &mut Pose, look: usize, t: f32, long: f32) {
    if look == GOOD {
        lovely(p, bump(t / long).min(0.4) * 2.5, t);
        return;
    }
    let mut to = *p;
    // (Falling over for every press would be too much.)
    let look = if (20..30).contains(&look) { FLIES } else { look };
    ruined(&mut to, if look < 100 { look } else { BACK }, t);
    *p = p.mix(&to, crate::util::hold(t, long, 0.06, 0.25));
}
