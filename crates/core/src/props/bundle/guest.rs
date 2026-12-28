//! Who and what comes by while it is away: a ladybird, a leaf on the wind.
use super::clay::{blade, curve, dots, edge, roll, rows, stripe, Lined, Shine};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::ellipsoid;
use crate::util::{bump, lerp};
use glam::{Affine3A, Vec3};

/// Sits on its origin and looks along +x; its back is up. About 0.13 long.
pub struct Ladybird {
    shell: Mesh,
    dark: Mesh,
    face: Mesh,
    line: Line,
}

fn shell(p: Vec3) -> f32 {
    ellipsoid(p, Vec3::new(-0.010, 0.020, 0.0), Vec3::new(0.062, 0.052, 0.054)).max(-p.y)
}

fn head(p: Vec3) -> f32 {
    ellipsoid(p, HEAD, Vec3::new(0.026, 0.024, 0.032))
}
const HEAD: Vec3 = Vec3::new(0.050, 0.026, 0.0);

impl Ladybird {
    pub fn make() -> Self {
        let black = hex(0x3A2B2A);
        let mid = Vec3::new(-0.010, 0.022, 0.0);
        let back = Mesh::carve(&shell, mid, Vec3::ONE, 4, 0.05, &|_, _| hex(0xDD5D4D));
        let mut dark = Mesh::carve(&head, HEAD, Vec3::ONE, 3, 0.05, &|_, _| black);
        let line = Line::around(&[&back, &dark]);
        dark.append(&dots(&shell, mid, 13, 0.0125, 0.9, black));
        let seam = curve(9, &|t| {
            let (s, c) = lerp(0.65, 2.55, t).sin_cos();
            mid + Vec3::new(c, s, 0.0) * 0.08
        });
        dark.append(&stripe(&shell, mid, &seam, &|_| 0.0035, black));
        for s in [-1.0, 1.0] {
            dark.append(&Mesh::tube(&[(0.062, 0.042, 0.012), (0.078, 0.058, 0.020), (0.090, 0.060, 0.026)].map(|(x, y, z)| Vec3::new(x, y, z * s)), &|_| 0.0028, 4, &|_| black));
        }
        Ladybird { shell: back, dark, face: dots(&head, HEAD, 6, 0.0075, 0.5, hex(0xFFF6E6)), line }
    }
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        by.add(rig, &self.shell, place, Paint::SATIN, cam);
        by.add(rig, &self.dark, place, Paint::SATIN, cam);
        by.add(rig, &self.face, place, Paint::SOFT, cam);
        by.line(rig, &self.line, place, cam);
    }
}

/// A dry leaf, curled, its stalk still on it, about 0.34 long; origin in its middle, lies along x.
pub fn leaf() -> Lined {
    let all = |t: f32| Vec3::new(lerp(-0.17, 0.17, t), 0.055 * bump(t) - 0.03 * t, 0.02 * (t * 5.0).sin());
    let way = |t: f32| all(lerp(0.17, 1.0, t));
    let face = |t: f32| Vec3::new(0.0, 0.6 - 0.5 * t, 1.0);
    // Broad in the middle, slim at both ends. One half looks away from the light, and between them runs a pale rib.
    let wide = rows(10, 3, [0.03, 0.03], &|t| 0.050 * bump(0.05 + 0.90 * t.powf(0.80)));
    let colour = |t: f32| hex(0x9DB25A).lerp(hex(0xE3D27E), t);
    let mut m = blade(&wide, &way, &face, 0.014, &|t, k| colour(t) * [1.06, 1.02, 0.80, 0.80][(k + 1.0) as usize]);
    let above = |t: f32| way(lerp(0.0, 0.86, t)) + face(t).normalize() * 0.0155;
    m.append(&blade(&rows(9, 2, [0.03, 0.03], &|t| lerp(0.0065, 0.0034, t)), &above, &face, 0.004, &|_, _| hex(0xF6F0BC)));
    let stalk = roll(&curve(4, &|t| all(lerp(0.02, 0.20, t))), &|_| 0.0080, 6, &|_| hex(0xA9A45C));
    m.append(&stalk);
    (m, Line::around(&[&stalk]).along(edge(&wide, &way, &face), colour(0.6)))
}
