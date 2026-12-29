//! What acting is full of. Here each of them is there once, and not in every one of the hundreds of lines that need it: whoever opens the
//! page has to wait until all of it is loaded.
use crate::mien::Mien;
pub use crate::props::popup::{spot, within};
use crate::pose::Pose;
use crate::util;
use glam::{Affine3A, Quat, Vec3};

#[inline(never)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}
#[inline(never)]
pub fn part(a: f32, b: f32, x: f32) -> f32 {
    util::part(a, b, x)
}
#[inline(never)]
pub fn back_out(t: f32) -> f32 {
    util::back_out(t)
}
/// Turned about its upright axis (y), then nodding (x), then leaning over to a side (z).
#[inline(never)]
pub fn turned(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_rotation_z(z) * Quat::from_rotation_x(x) * Quat::from_rotation_y(y)
}
/// So large, turned like that, there.
#[inline(never)]
pub fn put(size: Vec3, turn: Quat, at: Vec3) -> Affine3A {
    Affine3A::from_scale_rotation_translation(size, turn, at)
}
/// The same place, and what is there is larger or smaller.
#[inline(never)]
pub fn sized(at: &Affine3A, size: f32) -> Affine3A {
    within(at, Affine3A::from_scale(Vec3::splat(size)))
}
/// This face, `k` of the way, and it looks there: right and up, -1 to 1. (A face is long: it is only pointed at.)
#[inline(never)]
pub fn face(p: &mut Pose, m: &Mien, right: f32, up: f32, k: f32) {
    m.looking(right, up).on(p, k);
}
/// Its head nods, turns and leans over as well (`Pose::head`), `k` of the way.
#[inline(never)]
pub fn nods(p: &mut Pose, x: f32, y: f32, z: f32, k: f32) {
    p.head += Vec3::new(x, y, z) * k;
}
