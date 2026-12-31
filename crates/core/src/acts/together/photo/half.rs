//! Half grown it does not fit into the picture: it grows while people press the button. A long neck; then it makes itself small, and
//! there is a curl; then it steps back, and falls over its own feet, and there are those. The last one fits, and that is the moment it
//! sneezes. How it stands otherwise nobody touches.
use super::looks::SNEEZE;
use crate::acts::keys::osc;
use crate::mien;
use crate::props::line::Line;
use crate::mesh::Mesh;
use crate::pose::Pose;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Rig};
use crate::synth::{Cue, Sound};
use crate::util::{bump, lerp, smooth};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};

pub const NECK: usize = 20;
pub const TUFT: usize = 21;
pub const FEET: usize = 22;

/// What the button does to it this time: `n` of `all` have come out already.
pub fn look(n: usize, all: usize) -> usize {
    if all < 4 { [NECK, FEET][n.min(1)] } else { [NECK, TUFT, FEET, SNEEZE][n.min(3)] }
}
/// The frame goes where it has been the last time: so much higher.
pub fn aims(posed: bool, n: usize, all: usize) -> f32 {
    if posed && n == 1 && all > 2 { 0.86 } else { 0.0 }
}
/// What of it gets into the picture, when that is not what the frame says.
pub fn part(look: usize) -> Option<(Vec2, Vec2)> {
    match look {
        NECK => Some((vec2(0.0, 1.16), vec2(0.95, 1.05))),
        TUFT => Some((vec2(0.04, 1.34), vec2(0.52, 0.575))),
        FEET => Some((vec2(0.0, 0.58), vec2(0.60, 0.663))),
        _ => None,
    }
}
/// It stands on its toes, and its legs do what they like.
fn grows(p: &mut Pose, up: f32) {
    p.at.y += up;
    let own = up / p.squash.max(0.1);
    p.foot.iter_mut().for_each(|f| f.at.y -= own);
}
/// Before the second one it is still as long as it was. That has to be got into the picture first.
pub fn poses(p: &mut Pose, n: usize, all: usize, u: f32) {
    if n == 1 && all > 2 {
        let k = smooth(0.0, 0.5, u);
        p.squash *= 1.0 + 0.14 * k;
        grows(p, 0.42 * k);
        p.roll += 0.03 * osc(u, 0.7) * k;
    }
}
pub fn sounds(look: usize) -> Option<Cue> {
    Some(match look {
        NECK => Cue { pull: 1.0, ..Cue::new(Sound::Stretch, 1.5, 1.0) },
        TUFT => Cue::new(Sound::Puff, 1.4, 0.9),
        FEET => Cue::new(Sound::Thud, 0.8, 0.9),
        _ => return None,
    })
}

/// `u` seconds after the button. It is all there at 0.
#[optimize(size)]
pub fn ruined(p: &mut Pose, look: usize, u: f32) {
    let shiver = osc(u, 7.0) * (-6.0 * u).exp();
    match look {
        NECK => {
            // It has grown. Just now.
            mien::STARTLED.looking(0.0, -1.0).put(p);
            p.squash = 1.46 + 0.10 * shiver;
            grows(p, 0.80 + 0.05 * shiver);
            p.head.x -= 0.10;
            p.wing.iter_mut().for_each(|w| w.raise += 0.25);
        }
        TUFT => {
            mien::SQUINT.looking(0.0, 1.0).put(p);
            p.squash = 0.52 + 0.04 * shiver;
            p.wing.iter_mut().for_each(|w| w.raise += 0.7);
            p.foot.iter_mut().for_each(|f| f.yaw += 0.5);
            p.swell.tuft += 0.35;
        }
        _ => {
            // Over backwards. The feet are on time.
            mien::DIZZY.put(p);
            p.beak = 0.5;
            p.pitch = 1.20 + 0.08 * shiver;
            p.at.y += 0.20 + 0.20 * bump((u / 0.3).min(1.0));
            p.wing.iter_mut().for_each(|w| w.raise += 1.2);
            for (i, f) in p.foot.iter_mut().enumerate() {
                let m = [1.0, -1.0][i];
                f.at.x += 0.05 * m;
                f.yaw += lerp(0.12, 0.30, 0.5 + 0.5 * osc(u + 0.2 * i as f32, 2.4));
            }
            p.swell.foot.iter_mut().for_each(|s| *s += 0.55);
        }
    }
}
/// All of that is leg.
#[optimize(size)]
pub fn legs(rig: &mut Rig, p: &Pose, cam: &Cam) {
    if p.foot[0].at.y > -0.06 || p.at.y < 0.06 {
        return;
    }
    for (hook, m) in [(Hook::FootL, 1.0), (Hook::FootR, -1.0)] {
        let from = Vec3::from(rig.hook(hook).translation);
        let to = vec3(p.at.x + 0.22 * m, p.at.y + 0.30, from.z - 0.05);
        let from = from + vec3(0.0, 0.10, -0.08);
        let knee = from.lerp(to, 0.45) + Vec3::X * 0.05 * m;
        let line: [Vec3; 7] = std::array::from_fn(|i| {
            let t = i as f32 / 6.0;
            from.lerp(knee, t).lerp(knee.lerp(to, t), t)
        });
        let leg = Mesh::tube(&line, &|_| 0.062, 8, &|_| hex(0xF58A2C));
        rig.add(&leg, &Affine3A::IDENTITY, Paint::GENTLE, cam);
        Line::around(&[&leg]).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
    }
}
