//! Little things it brings back from the pond.
mod plants;
mod stones;

use crate::mesh::Mesh;
use crate::props::bundle::Shine;
use crate::props::line::Line;
use crate::rig::{Cam, Paint, Rig};
use glam::{Affine3A, EulerRot, Quat, Vec3};

/// As the menu calls them; the place in the list is the number in the memory.
pub const NAMES: [&str; 8] = ["羽毛", "莲蓬", "红树叶", "瓶盖", "四叶草", "小贝壳", "松果", "玻璃珠"];

/// The same for `show`; how each is made and painted; how it is turned (around z, then y, then x) and shifted, so that
/// its best side is to us.
type Kind = (&'static str, fn() -> Made, Paint, [f32; 3], [f32; 3]);
/// Its pieces, and the line around them.
type Made = (Vec<Mesh>, Line);
const KINDS: [Kind; 8] = [
    ("feather", plants::jay, Paint::SOFT, [0.0; 3], [0.0; 3]),
    // Both the seeds and the cup are to be seen.
    ("pod", plants::pod, Paint::SOFT, [-0.10, 0.60, 0.74], [-0.018, 0.024, 0.0]),
    ("leaf", plants::maple, Paint::SOFT, [-0.25, 0.0, 0.0], [0.0; 3]),
    // It lies aslant: one sees both its face and its teeth.
    ("cap", stones::cap, Paint::SATIN, [-0.16, 0.0, 0.78], [-0.004, -0.0245, -0.0245]),
    ("clover", plants::clover, Paint::SOFT, [0.0; 3], [0.0, 0.022, 0.0]),
    ("shell", stones::shell, Paint::SATIN, [-0.22, 0.0, -0.12], [0.0; 3]),
    ("cone", plants::cone, Paint::SOFT, [-0.30, 0.0, 0.0], [0.0; 3]),
    ("marble", stones::marble, Paint::GLOSSY, [0.0; 3], [0.0; 3]),
];

thread_local! {
    static MADE: [std::cell::OnceCell<Made>; 8] = const { [const { std::cell::OnceCell::new() }; 8] };
}

/// One of them; origin in its middle, about 0.3 long. `place`: from its own axes to the stage.
pub fn draw(kind: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let kind = kind % KINDS.len();
    let (_, make, paint, [z, y, x], shift) = &KINDS[kind];
    let place = *place * Affine3A::from_rotation_translation(Quat::from_euler(EulerRot::ZYX, *z, *y, *x), Vec3::from(*shift));
    MADE.with(|all| {
        let (pieces, line) = all[kind].get_or_init(make);
        for m in pieces {
            Shine::NONE.add(rig, m, &place, paint.clone(), cam);
        }
        Shine::NONE.line(rig, line, &place, cam);
    });
}

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// `with`: one of them by its name in `KINDS`; nothing: all of them, magnified; "small": as they are.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let one = KINDS.iter().position(|k| k.0 == with);
    let size = if with == "small" { 1.0 } else { 2.4 };
    Box::new(move |rig, cam, t| {
        let turn = Quat::from_rotation_x(0.12) * Quat::from_rotation_y((t * 0.9).sin() * 1.2);
        let mut put = |k: usize, x: f32, y: f32, size: f32| draw(k, rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, Vec3::new(x, y, 0.0)), cam);
        match one {
            Some(k) => put(k, 0.0, 0.5, 1.0),
            None => (0..8).for_each(|k| put(k, (k % 4) as f32 * 0.85 - 1.28, 1.75 - (k / 4) as f32 * 0.95, size)),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::props::bundle::clay::tests::triangles;

    #[test]
    fn each_is_small() {
        for (k, kind) in KINDS.iter().enumerate() {
            let n = triangles(|rig, cam| draw(k, rig, &Affine3A::IDENTITY, cam));
            println!("{}: {n} triangles", kind.0);
            assert!((40..=3500).contains(&n), "{}: {n} triangles", kind.0);
        }
    }
}
