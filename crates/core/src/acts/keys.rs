//! Small tools for acting: keys on a line of time, wiggles, what lids and wings often do.
use crate::pose::Pose;
use crate::util::{hold, smooth};
use glam::Vec2;
use std::f32::consts::TAU;

/// `k!(t; 0 0, 0.24 1, 2.8 0)`: the value at `t` on a line of keys (second value), eased between them.
macro_rules! k {
    ($t:expr; $($s:literal $v:literal),* $(,)?) => { $crate::acts::keys::keys($t, &[$(($s as f32, $v as f32)),*]) };
}
pub(crate) use k;

pub fn keys(t: f32, a: &[(f32, f32)]) -> f32 {
    let i = a.partition_point(|q| q.0 <= t);
    if i == 0 || i == a.len() {
        return a[i.saturating_sub(1)].1;
    }
    let ((u, x), (v, y)) = (a[i - 1], a[i]);
    x + (y - x) * smooth(u, v, t)
}

#[inline(never)]
pub fn osc(t: f32, hz: f32) -> f32 {
    (t * hz * TAU).sin()
}

/// Quick to and fro from `a` to `b`: comes at once, dies away slowly.
pub fn wig(t: f32, hz: f32, a: f32, b: f32) -> f32 {
    hold(t - a, b - a, 0.06, (b - a) * 0.6) * osc(t - a, hz)
}

/// Drowsy: the LOWER lids come up (upper lids coming down look cross).
pub fn doze(p: &mut Pose, z: f32) {
    for e in &mut p.face.eye {
        (e.upper, e.lower) = (1.0 - 0.45 * z, 1.0 - 1.10 * z);
    }
}

/// Laughing eyes: the lower lids all the way up.
pub fn grin(p: &mut Pose, z: f32) {
    for e in &mut p.face.eye {
        e.lower = 1.0 - 1.74 * z;
    }
}

pub fn wings(p: &mut Pose, raise: f32, swing: f32) {
    for w in &mut p.wing {
        (w.raise, w.swing) = (raise, swing);
    }
}

/// Eyes and head turned to a place: right and up, near 1 when it is far away.
pub fn gaze(p: &mut Pose, eyes: Vec2, head: Vec2) {
    p.face.look = [eyes.x, eyes.y];
    p.head.y += head.x * 0.48;
    p.head.x += head.y * 0.32;
}

/// A wing raised so far shows best that it is up: its three tips point there. (0.7 is level; from 1.5 on so short a wing
/// disappears beside the head.)
pub const UP: f32 = 1.10;

/// Waves with a wing (0: the one on the right of the picture) for `len` seconds.
pub fn wave(p: &mut Pose, t: f32, len: f32, wing: usize) {
    let (a, s) = (hold(t, len, 0.20, 0.30), [1.0, -1.0][wing]);
    p.wing[wing].raise += a * (UP + 0.44 * osc(t - 0.12, 2.7));
    // The body gives way a little, the head makes room.
    p.lean.z += 0.05 * s * a;
    p.head.z += s * (0.13 * a + 0.03 * a * osc(t - 0.18, 2.7));
}
