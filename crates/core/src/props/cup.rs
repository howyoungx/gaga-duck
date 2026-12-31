//! A paper cup on a string. Not on the page.
use super::bundle::clay::turned;
use super::line::Line;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::sphere;
use crate::util::{bump, lerp};
use glam::{Affine3A, Vec3};

/// How high it is. Its own axes: in the middle of its mouth, which looks down; the string comes out of its bottom, at the top.
pub const TALL: f32 = 0.40;
const MOUTH: f32 = 0.205;
const BOTTOM: f32 = 0.142;

/// The cup. `place`: from its own axes to the stage.
#[optimize(size)]
pub fn cup(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: ([Mesh; 2], Line) = {
        let (paper, red, dark) = (hex(0xFFF7E6), hex(0xEF7B62), hex(0xC9A98C));
        let wall = |y: f32| lerp(MOUTH, BOTTOM, y / TALL);
        // Outside from the rolled rim to the bottom, with a broad stripe round it; then the inside, which one sees when it looks at us.
        let mut rows = vec![(MOUTH - 0.012, 0.0), (MOUTH + 0.010, -0.004), (MOUTH + 0.018, 0.012), (MOUTH + 0.006, 0.026)];
        rows.extend([0.10, 0.102, 0.24, 0.242, 0.36].map(|y| (wall(y), y)));
        rows.extend([(BOTTOM, TALL - 0.008), (BOTTOM - 0.012, TALL), (0.0, TALL)]);
        let out = turned(&rows, 28, &|p| if (0.101..0.241).contains(&p.y) { red } else { paper });
        let inside = turned(&[(0.0, TALL - 0.03), (BOTTOM - 0.012, TALL - 0.03), (MOUTH - 0.012, 0.0)], 28, &|p| dark.lerp(paper * 0.92, 1.0 - (p.y / TALL).min(1.0)));
        let line = Line::around(&[&out]);
        ([out, inside], line)
    });
    MADE.with(|(all, line)| {
        for m in all {
            rig.add(m, place, Paint::SOFT, cam);
        }
        line.draw(rig, place, Vec3::ONE, cam);
    });
}

/// The string: from the bottom of the cup, `from`, over `by` to `to`, where it gets lost. `hums`: how much somebody talks on it now, and `t`
/// when that is.
#[optimize(size)]
pub fn string(rig: &mut Rig, from: Vec3, by: [Vec3; 2], to: Vec3, hums: f32, t: f32, cam: &Cam) {
    const N: usize = 40;
    let line: Vec<Vec3> = (0..=N).map(|i| {
        let k = i as f32 / N as f32;
        let u = 1.0 - k;
        let p = from * (u * u * u) + by[0] * (3.0 * u * u * k) + by[1] * (3.0 * u * k * k) + to * (k * k * k);
        // What they say comes running along it to the cup.
        p + Vec3::Y * (0.045 * hums * bump(k) * (k * 34.0 + t * 38.0).sin())
    }).collect();
    let red = hex(0xD8604A);
    rig.add(&Mesh::tube(&line, &|k| 0.016 * (1.0 - k.powi(6)).max(0.05), 6, &|_| red), &Affine3A::IDENTITY, Paint::GENTLE, cam);
    thread_local!(static KNOT: Mesh = Mesh::carve(&|p| sphere(p, Vec3::ZERO, 0.034), Vec3::ZERO, Vec3::ONE, 7, 0.05, &|_, _| hex(0xD8604A)));
    KNOT.with(|m| rig.add(m, &Affine3A::from_translation(from), Paint::GENTLE, cam));
}
