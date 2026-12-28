//! Around the bed: stool and lamp, slippers, rug.
use super::clay::{board, curve, turned};
use super::{prints, Thing};
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::shape::{ellipsoid, wrap};
use crate::util::smooth;
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

/// Where the stool stands (bed axes), and how high the bulb is.
pub fn stand() -> Vec3 {
    Vec3::new(-1.36, 0.0, -0.62)
}
pub const SEAT: f32 = 0.46;
pub const BULB: f32 = SEAT + 0.34;

pub fn stool() -> Vec<Thing> {
    let at = stand();
    let l = [(0.0, SEAT - 0.10), (0.15, SEAT - 0.10), (0.225, SEAT - 0.095), (0.262, SEAT - 0.07), (0.268, SEAT - 0.045), (0.258, SEAT - 0.018), (0.225, SEAT), (0.12, SEAT + 0.004), (0.0, SEAT + 0.004)];
    let mut o = vec![Thing::of(turned(at, &curve(&l.map(|p| Vec2::new(p.0, p.1)), 3, false), 28), 0xF1C792).polished(0.25)];
    for k in 0..3 {
        let (s, c) = (k as f32 / 3.0 * TAU + 0.5).sin_cos();
        let d = Vec3::new(c, 0.0, s);
        let line = [at + d * 0.14 + Vec3::Y * (SEAT - 0.08), at + d * 0.17 + Vec3::Y * 0.26, at + d * 0.21 + Vec3::Y * 0.03];
        o.push(Thing::of(Mesh::tube(&line, &|t| 0.036 + 0.010 * t, 9, &|_| Vec3::ONE), 0xE2AD74).polished(0.2));
    }
    o
}

/// A little toadstool of a lamp: its shade lets the light through.
pub fn lamp() -> Vec<Thing> {
    let at = stand() + Vec3::Y * SEAT;
    let l = [(0.0, 0.0), (0.10, 0.0), (0.128, 0.012), (0.132, 0.036), (0.108, 0.068), (0.070, 0.115), (0.056, 0.18), (0.060, 0.26), (0.07, 0.34)];
    let foot = Thing::of(turned(at, &curve(&l.map(|p| Vec2::new(p.0, p.1)), 3, false), 20), 0xFFF3DE).polished(0.5);
    // From under the rim over the dome.
    let l = [(0.12, 0.262), (0.19, 0.242), (0.232, 0.246), (0.252, 0.266), (0.254, 0.300), (0.238, 0.362), (0.198, 0.424), (0.134, 0.468), (0.062, 0.488), (0.0, 0.492)];
    let mut m = turned(at, &curve(&l.map(|p| Vec2::new(p.0, p.1)), 3, false), 40);
    // Its hem is scalloped.
    for p in &mut m.pos {
        let q = *p - at;
        let k = smooth(0.38, 0.25, q.y) * smooth(0.16, 0.23, Vec2::new(q.x, q.z).length());
        let a = q.z.atan2(q.x);
        p.y -= 0.011 * k * (a * 12.0).cos();
        *p += Vec3::new(a.cos(), 0.0, a.sin()) * (0.007 * k * (a * 12.0).cos());
    }
    m.refresh();
    let dye = m.pos.iter().map(|p| hex(0xFFE3A8).lerp(hex(0xFFF6E0), smooth(0.46, 0.27, p.y - at.y))).collect();
    let mut shade = Thing::new(m, dye).cloth(0.3);
    shade.lamp = true;
    shade.solid = false;
    vec![foot, shade]
}

/// A pair of bunnies, kicked off in front of the bed, looking up at us: ears, face, and the dark opening for the foot.
pub fn slippers() -> Vec<Thing> {
    let mut o = Vec::new();
    // Where they stand, which way their noses point, and how far the ears hang.
    for (x, z, way, lop) in [(-1.45f32, 0.33f32, -1.02f32, [0.10f32, 0.62f32]), (-1.30, 0.67, -0.62, [0.30, 0.14])] {
        let put = Affine3A::from_translation(Vec3::new(x, 0.03, z)) * Affine3A::from_rotation_y(way);
        let mut add = |t: Thing| o.push(t.moved(&put));
        let sole = wrap(&|p| ellipsoid(Vec3::new(p.x * (1.0 - 0.25 * p.z), p.y, p.z), Vec3::new(0.0, 0.0, -0.01), Vec3::new(0.150, 0.044, 0.246)), Vec3::ZERO, Vec3::new(1.0, 0.5, 1.5), 8, 1);
        // Where the foot goes in it is pink, and dark towards the toes.
        let dye = sole.pos.iter().zip(&sole.nrm).map(|(p, n)| {
            let within = smooth(0.4, 0.8, n.y) * smooth(0.13, 0.09, Vec2::new(p.x, (p.z + 0.07) * 0.75).length());
            hex(0xFFF3E2).lerp(hex(0xF7AFA6) * (1.0 - 0.55 * smooth(-0.10, 0.02, p.z)), within)
        }).collect();
        add(Thing::new(sole, dye).cloth(0.4));
        // The toe cap: half a dome over the front, open to the heel.
        let (n, m) = (22usize, 11usize);
        let at = |t: f32, w: f32| {
            // Arches across, from the opening (t = 0) to the toe.
            let k = (t * FRAC_PI_2).cos().max(0.0).powf(0.62);
            Vec3::new(0.146 * k.max(0.02) * w.cos(), 0.166 * k * w.sin().max(0.0).powf(0.75) - 0.012, -0.045 + 0.262 * (t * FRAC_PI_2).sin())
        };
        let pos: Vec<Vec3> = (0..=m).flat_map(|j| (0..=n).map(move |i| (j, i))).map(|(j, i)| at(j as f32 / m as f32, i as f32 / n as f32 * PI)).collect();
        let cap = Mesh::new(pos.clone(), super::clay::weave(n, m, false));
        // Rosy cheeks.
        let dye = pos.iter().map(|p| hex(0xFFF8EC).lerp(hex(0xF9B4A6), 0.75 * [1.0f32, -1.0].iter().map(|s| (-p.distance_squared(at(0.58, FRAC_PI_2 - 0.78 * s)) / 0.0012).exp()).sum::<f32>().min(1.0))).collect();
        add(Thing::new(cap, dye).cloth(0.45));
        // A fleecy rim around the opening; its ends go into the sole.
        let rim: Vec<Vec3> = (0..=n).map(|i| pos[i] * Vec3::new(1.0 - 0.05 * (i % n == 0) as u8 as f32, 1.0, 1.0)).collect();
        add(Thing::of(Mesh::tube(&rim, &|t| 0.013 + 0.015 * smooth(0.0, 0.10, t.min(1.0 - t)), 8, &|_| Vec3::ONE), 0xF8B2A8).cloth(0.5));
        for (side, lop) in [1.0f32, -1.0].into_iter().zip(lop) {
            // Eyes like buttons.
            let eye = at(0.50, FRAC_PI_2 - 0.36 * side);
            add(Thing::of(wrap(&|p| ellipsoid(p, eye, Vec3::new(0.0165, 0.0200, 0.0150)), eye, Vec3::ONE, 4, 0), 0x4A3230).polished(0.9).slight());
            // Ears: long, soft, pink inside; one hangs.
            let line = [Vec3::ZERO, Vec3::new(0.012, 0.075, -0.012), Vec3::new(0.026 + 0.05 * lop, 0.142 - 0.05 * lop, 0.004 + 0.05 * lop), Vec3::new(0.034 + 0.14 * lop, 0.190 - 0.17 * lop, 0.034 + 0.12 * lop)];
            let line: Vec<Vec3> = curve(&line, 4, false);
            let mut ear = Mesh::tube(&line, &|t| 0.012 + 0.030 * (t * PI).sin().max(0.0).powf(0.7) * (1.25 - 0.5 * t), 12, &|_| Vec3::ONE);
            // Flat: it is only half as thick as it is wide.
            let k = line.len();
            let rings = ear.pos.len() / k;
            let mut pink = vec![0.0f32; ear.pos.len()];
            for (i, p) in ear.pos.iter_mut().enumerate() {
                let c = line[(i / rings).min(k - 1)];
                let out = Vec3::new(0.25 * 1.0, 0.0, 1.0).normalize();
                let d = *p - c;
                let thick = d.dot(out);
                pink[i] = smooth(0.2, 0.7, thick / d.length().max(1e-4));
                *p -= out * thick * if thick > 0.0 { 0.75 } else { 0.45 };
            }
            ear.refresh();
            let dye = pink.iter().map(|k| hex(0xFFF8EC).lerp(hex(0xF5A79C), *k)).collect();
            let root = Affine3A::from_translation(at(0.06, FRAC_PI_2 - 0.40 * side)) * Affine3A::from_scale(Vec3::new(side, 1.0, 1.0));
            let mut ear = Thing::new(ear, dye).cloth(0.45).moved(&root).slight();
            // Mirrored, its triangles look the other way.
            if side < 0.0 { ear.m.idx.chunks_exact_mut(3).for_each(|t| t.swap(0, 1)) }
            ear.m.refresh();
            add(ear);
        }
        let nose = at(0.66, FRAC_PI_2);
        add(Thing::of(wrap(&|p| ellipsoid(p, nose, Vec3::new(0.0185, 0.0130, 0.0130)), nose, Vec3::ONE, 4, 0), 0xEE8078).polished(0.5).slight());
    }
    o
}

/// Half the size of the rug, and its middle on the stage.
pub fn rug_half() -> Vec2 {
    Vec2::new(1.74, 1.44)
}
pub fn rug_mid() -> Vec3 {
    Vec3::new(-0.13, 0.0, 0.06)
}

/// Its print. `shade`: how much of the light is kept from a spot of the stage (x and z) by what stands there.
pub async fn plaits(shade: impl Fn(Vec2) -> f32) -> Rc<Texture> {
    let mid = Vec2::new(rug_mid().x, rug_mid().z);
    Rc::new(prints::braid(rug_half(), &|p| shade(p + mid)).await)
}

/// The rug itself, still without a print.
pub fn rug() -> Thing {
    let half = rug_half();
    let n = 72;
    let line: Vec<Vec2> = (0..n).map(|i| {
        let a = i as f32 / n as f32 * TAU;
        Vec2::new(a.cos(), a.sin()) * half * 0.985
    }).collect();
    let mut m = board(&line, Vec2::ZERO, 0.0, 0.05, 0.024, 0.0, 14);
    // Laid down flat.
    for p in &mut m.pos { *p = Vec3::new(p.x, p.z - 0.026, -p.y) }
    for p in &mut m.nrm { *p = Vec3::new(p.x, p.z, -p.y) }
    // It lies square to us, not to the bed.
    let turn = Affine3A::from_rotation_y(-super::yaw()) * Affine3A::from_translation(rug_mid());
    m.uv = m.pos.iter().map(|p| Vec2::new(p.x / half.x * 0.5 + 0.5, p.z / half.y * 0.5 + 0.5)).collect();
    Thing::of(m, 0xF6F6F6).cloth(0.2).moved(&turn)
}
