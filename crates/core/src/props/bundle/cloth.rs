//! The bundle on its stick: a red cloth with white dots, its corners tied to two ears. And the straw for its beak.
use super::clay::{curve, dots, hair, moved, pieces, roll, stripe, Shine};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, round_cone, smin};
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

/// The middle of the bundle, and where it is tied to the stick.
const HEART: Vec3 = Vec3::new(0.0, -0.27, -0.46);
const KNOT: Vec3 = Vec3::new(0.0, 0.050, -0.46);
/// From the knot to the middle of an ear.
const EAR: f32 = 0.115;

pub struct Bundle {
    stick: Mesh,
    sack: Mesh,
    print: Mesh,
    creases: Mesh,
    knot: Mesh,
    ears: [Mesh; 2],
    line: Line,
}

/// Fuller on one side than on the other, as if packed by somebody without thumbs.
fn sack(p: Vec3) -> f32 {
    let q = p - HEART;
    let round = ellipsoid(q, Vec3::new(0.0, -0.01, 0.0), Vec3::new(0.255, 0.225, 0.25));
    let corn = ellipsoid(q, Vec3::new(0.10, -0.07, 0.06), Vec3::splat(0.16));
    let neck = round_cone(p, HEART + Vec3::Y * 0.10, KNOT - Vec3::Y * 0.02, 0.13, 0.055);
    smin(smin(round, corn, 0.10), neck, 0.15)
}

/// An ear in its own axes: it stands on the origin, its tip up.
fn ear(p: Vec3) -> f32 {
    let leaf = ellipsoid(p, Vec3::Y * EAR, Vec3::new(0.070, 0.105, 0.040));
    let tip = round_cone(p, Vec3::Y * EAR, Vec3::new(0.0, 0.245, 0.0), 0.040, 0.012);
    let root = round_cone(p, Vec3::ZERO, Vec3::Y * EAR, 0.024, 0.036);
    smin(smin(leaf, tip, 0.05), root, 0.05)
}

impl Bundle {
    pub fn make() -> Self {
        // (Its beak is the brightest of all it has.)
        let (red, deep) = (hex(0xD96256), hex(0xA6403E));
        let line = curve(5, &|t| Vec3::new(0.012 * (t * 5.0).sin(), lerp(-0.050, 0.135, t) + 0.010 * (t * 7.0).cos(), lerp(0.26, -0.62, t)));
        // Folds run down from where it is gathered.
        let creases = pieces(7, &|i| {
            let a = i as f32 / 7.0 * TAU + [0.0, 0.25, -0.2, 0.15, 0.3, -0.1, 0.1][i];
            let far = [0.20, 0.13, 0.17, 0.12, 0.19, 0.14, 0.16][i];
            let line = curve(6, &|t| {
                let r = 0.05 + far * t;
                HEART + Vec3::new(a.cos() * r, lerp(0.27, 0.20 - far * 0.55, t), a.sin() * r)
            });
            stripe(&sack, HEART, &line, &|t| 0.013 * (1.0 - t * t).sqrt() + 0.0005, deep)
        });
        let print = dots(&sack, HEART, 29, 0.036, 0.70, hex(0xFFF1D8));
        let ears = [1.0, -1.0].map(|s| {
            let mut m = Mesh::carve(&ear, Vec3::Y * EAR, Vec3::new(1.0, 1.5, 0.8), 5, 0.12, &|p, _| red.lerp(deep, smooth(0.10, 0.0, p.y) * 0.8));
            for z in [-1.0, 1.0] {
                let line = curve(6, &|t| Vec3::new(0.0, lerp(0.05, 0.16, t), (0.08 + 0.01 * bump(t)) * z));
                m.append(&stripe(&ear, Vec3::Y * EAR, &line, &|t| 0.0065 * bump(t) + 0.0004, deep));
            }
            for p in &mut m.pos {
                // The tips nod.
                p.x += s * 1.6 * p.y * p.y;
            }
            m.refresh();
            // Spread aside, and turned a little, so that they are seen from everywhere.
            moved(m, &Affine3A::from_rotation_translation(Quat::from_rotation_y(0.55) * Quat::from_rotation_z(-s * 0.80), KNOT + Vec3::Y * 0.02))
        });
        let stick = roll(&line, &|t| lerp(0.022, 0.029, t), 8, &|t| hex(0xB98452).lerp(hex(0xCF9E68), bump(t)));
        let sack = Mesh::carve(&sack, HEART, Vec3::new(1.0, 1.1, 1.0), 9, 0.22, &|p, _| red.lerp(deep, smooth(0.10, 0.30, p.y - HEART.y) * 0.8));
        let knot = Mesh::carve(&|p| ellipsoid(p, KNOT, Vec3::new(0.066, 0.052, 0.064)), KNOT, Vec3::ONE, 4, 0.1, &|_, _| red * 0.94);
        Bundle { line: Line::around(&[&stick, &sack, &knot, &ears[0], &ears[1]]), stick, sack, print, creases, knot, ears }
    }
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        by.add(rig, &self.stick, place, Paint::SATIN, cam);
        for m in [&self.sack, &self.creases, &self.print, &self.knot, &self.ears[0], &self.ears[1]] {
            by.add(rig, m, place, Paint::SOFT, cam);
        }
        by.line(rig, &self.line, place, cam);
    }
}

/// A foxtail: a thin stalk that nods under its furry head.
pub struct Foxtail {
    stalk: Mesh,
    line: Line,
    head: Mesh,
    fur: Mesh,
}

impl Foxtail {
    pub fn make() -> Self {
        let way = |t: f32| Vec3::new(lerp(-0.26, 0.44, t) - 0.03 * t * t, 0.07 * bump(t * 0.85) - 0.13 * smooth(0.60, 1.05, t).powi(2) - 0.012, 0.03 * t);
        // Its head begins as thin as its stalk.
        let round = |k: f32| 0.009 + 0.026 * smooth(0.0, 0.30, k) * smooth(1.12, 0.55, k);
        // Long soft hairs all around, leaning towards the tip.
        const HAIRS: usize = 190;
        let fur = pieces(HAIRS, &|i| {
            let k = i as f32 / (HAIRS - 1) as f32;
            let t = lerp(0.575, 0.995, k);
            let (s, c) = (i as f32 * 2.4).sin_cos();
            let along = (way(t + 0.02) - way(t - 0.02)).normalize();
            let out = Quat::from_rotation_arc(Vec3::X, along) * Vec3::new(0.0, c, s);
            let root = way(t) + out * round(k) * 0.8;
            let long = lerp(0.6, 1.0, smooth(0.0, 0.2, k)) * [1.0, 0.72, 0.88, 0.80][i % 4];
            hair(root, root + (out * 0.058 + along * 0.072) * long, out, 0.0045, [hex(0xB5B962), hex(0xFBF3C4)])
        });
        let stalk = roll(&curve(8, &|t| way(0.60 * t)), &|t| lerp(0.013, 0.009, t), 6, &|t| hex(0x93A84E).lerp(hex(0xB3BB62), t));
        Foxtail {
            line: Line::around(&[&stalk]),
            stalk,
            head: Mesh::tube(&curve(10, &|t| way(lerp(0.56, 1.0, t))), &round, 8, &|t| hex(0xA3AE55).lerp(hex(0xD2CB78), t)),
            fur,
        }
    }
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        for m in [&self.stalk, &self.head, &self.fur] {
            Shine::NONE.add(rig, m, place, Paint::SOFT, cam);
        }
        Shine::NONE.line(rig, &self.line, place, cam);
    }
}
