//! What lies about: the cap of a bottle, a shell, a marble.
use super::Made;
use crate::mesh::Mesh;
use crate::props::bundle::clay::{biscuit, curve, flat, moved, rounded, stripe, turned};
use crate::props::line::Line;
use crate::raster::hex;
use crate::shape::sphere;
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The cap of a lemonade bottle, a little bent, a star on it.
pub fn cap() -> Made {
    const TEETH: usize = 21;
    let teal = hex(0x3FA9A5);
    let mut tin = turned(&[(0.0, 0.002), (0.146, -0.002), (0.152, 0.006), (0.143, 0.030), (0.132, 0.050), (0.118, 0.060), (0.104, 0.064), (0.0, 0.068)], TEETH * 4, &|p| {
        if p.y < 0.005 { hex(0xB9C4C2) } else { teal }
    });
    for p in &mut tin.pos {
        // Crimped below, smooth above.
        let k = 1.0 + 0.042 * (p.z.atan2(p.x) * TEETH as f32).cos() * smooth(0.056, 0.018, p.y) * smooth(0.10, 0.14, Vec2::new(p.x, p.z).length());
        *p = Vec3::new(p.x * k, p.y, p.z * k);
    }
    tin.refresh();
    let tips: Vec<(f32, f32)> = (0..10).map(|i| {
        let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
        let r = if i % 2 == 0 { 0.068 } else { 0.036 };
        (s * r, c * r)
    }).collect();
    let star = rounded(&tips, 0.017, 4, 1.0).iter().map(|p| Vec3::new(-p.x, 0.0745, -p.y)).collect();
    let line = Line::around(&[&tin]);
    (vec![tin, turned(&[(0.086, 0.0690), (0.0, 0.0720)], 32, &|_| hex(0xFFF4DC)), flat(star, hex(0xF2B23A))], line)
}

/// A fan of nine ribs, two small ears where the other half hung on.
pub fn shell() -> Made {
    const RIBS: f32 = 9.0;
    const ROUND: u32 = 54;
    const OUT: u32 = 6;
    let mut all = Mesh::default();
    for back in [false, true] {
        let mut m = Mesh::default();
        for j in 0..=OUT {
            for i in 0..=ROUND {
                // Closer together at both sides, where its corners are.
                let (v, r) = (i as f32 / ROUND as f32 * 2.0 - 1.0, j as f32 / OUT as f32);
                let u = v * (1.25 - 0.25 * v * v);
                let rib = 0.5 + 0.5 * (u * RIBS * PI).cos();
                let turn = ((u.abs() - 0.86) / 0.14).clamp(0.0, 1.0);
                let long = 0.250 * (1.0 - 0.13 * u * u) * (1.0 + 0.035 * rib * r) - 0.034 * (1.0 - (1.0 - turn * turn).sqrt());
                let (s, c) = (u * 1.12 * lerp(0.75, 1.0, r)).sin_cos();
                let dome = 0.075 * bump((0.12 + 0.86 * r).powf(0.8)) * (1.0 - 0.55 * u * u) + 0.012 * rib * smooth(0.0, 0.5, r);
                m.pos.push(Vec3::new(s * long * r * 1.02, c * long * r - 0.115, if back { dome * 0.35 - 0.012 } else { dome }));
                // Paler and pinker by turns, as it grew.
                let ring = 0.5 + 0.5 * (r * 11.0).cos();
                m.col.push(hex(0xF29C8E).lerp(hex(0xFFE9D8), (0.30 + 0.70 * rib) * lerp(0.72, 1.0, ring) * smooth(0.0, 0.35, r)));
                if i < ROUND && j < OUT {
                    let (a, b) = (j * (ROUND + 1) + i, (j + 1) * (ROUND + 1) + i);
                    m.idx.extend(if back { [a, b, a + 1, a + 1, b, b + 1] } else { [a, a + 1, b, a + 1, b + 1, b] });
                }
            }
        }
        m.refresh();
        all.append(&m);
    }
    // Its edge: up the left side, around, and down the right one.
    let at = |j: u32, i: u32| [all.pos[(j * (ROUND + 1) + i) as usize], all.pos[(3 * (ROUND + 1) + ROUND / 2) as usize]];
    let edge = (0..OUT).map(|j| at(j, 0)).chain((0..=ROUND).map(|i| at(OUT, i))).chain((1..OUT).rev().map(|j| at(j, ROUND))).collect::<Vec<_>>();
    // Wider above than below, their upper edge a little hollow.
    let rim = rounded(&[(0.068, 0.032), (0.0, 0.022), (-0.068, 0.032), (-0.050, -0.002), (-0.020, -0.024), (0.020, -0.024), (0.050, -0.002)], 0.014, 3, 1.0);
    let ears = biscuit(&rim, Vec2::ZERO, &[(0.0, 0.020), (0.6, 0.016), (1.0, 0.009)], &|p, _| hex(0xF29C8E).lerp(hex(0xFFDCCB), smooth(0.02, 0.06, p.x.abs())));
    let on = Affine3A::from_translation(Vec3::new(0.0, -0.100, 0.006));
    let pink = hex(0xF8C4B4);
    let line = Line::default().along(edge, pink).along(rim.iter().map(|p| [*p, *p * 0.7].map(|p| on.transform_point3(p.extend(0.0)))), pink);
    (vec![moved(ears, &on), all], line)
}

/// Clear glass; three bands are twisted in it.
pub fn marble() -> Made {
    const R: f32 = 0.135;
    let f = |p: Vec3| sphere(p, Vec3::ZERO, R);
    // The light gathers on the side away from the lamp.
    let glass = Mesh::carve(&f, Vec3::ZERO, Vec3::ONE, 7, 0.0, &|_, d| hex(0x69B7C4).lerp(hex(0xDDF8EF), smooth(-0.55, 1.0, d.dot(Vec3::new(0.50, -0.70, 0.50)))));
    let mut bands = Mesh::default();
    for (at, half, tone) in [(0.0, 0.030, 0xFF9446), (2.0, 0.030, 0xFFFFFF), (4.0, 0.030, 0xFFD75A), (1.0, 0.010, 0x4A86D8)] {
        let line = curve(20, &|t| {
            let (s, c) = (at * TAU / 6.0 + 2.6 * t).sin_cos();
            let (r, y) = (lerp(0.12, PI - 0.12, t)).sin_cos();
            Vec3::new(r * c, y, r * s) * R
        });
        bands.append(&stripe(&f, Vec3::ZERO, &line, &|t| half * bump(t).sqrt() + 0.001, hex(tone)));
    }
    let line = Line::around(&[&glass]);
    (vec![glass, moved(bands, &Affine3A::from_quat(Quat::from_rotation_z(0.45) * Quat::from_rotation_x(0.25)))], line)
}
