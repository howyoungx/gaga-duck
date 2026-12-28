//! A shrimp, curled up, with stripes and a red fan for a tail.
use super::clay::{blend, egg, moved, thread, Clay};
use super::{Made, Piece};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::Paint;
use crate::util::smooth;
use glam::{Quat, Vec3};

pub const BITES: usize = 8;
const SIDES: usize = 10;
/// From its nose over the hump to where the tail begins: x, y, and half as thick as it is there.
const LINE: [[f32; 3]; 10] = [
    [-0.172, 0.052, 0.016],
    [-0.130, 0.075, 0.056],
    [-0.064, 0.099, 0.075],
    [0.010, 0.103, 0.077],
    [0.076, 0.078, 0.073],
    [0.116, 0.022, 0.067],
    [0.117, -0.043, 0.059],
    [0.080, -0.099, 0.050],
    [0.020, -0.130, 0.040],
    [-0.040, -0.134, 0.030],
];
/// Where its plates begin: five of them behind the head.
const HEAD: f32 = 0.30;
const PLATES: usize = 5;

/// Middle and thickness, `s` from the nose (0) to the tail (1).
fn along(s: f32) -> (Vec3, f32) {
    let [x, y, r] = thread(&LINE, s);
    (Vec3::new(x, y, 0.0), r)
}
/// Where the next bite is, after so many.
pub fn lip(taken: usize) -> Vec3 {
    along(cut(taken)).0
}
/// It breaks between two plates, or in the middle of one.
fn cut(taken: usize) -> f32 {
    if taken == 0 { 0.0 } else { HEAD + (1.0 - HEAD) * (taken as f32 - 0.5) / BITES as f32 }
}

pub fn make(taken: usize) -> Made {
    let from = cut(taken);
    // Every plate has four rings: a pale groove, twice the broad back, and just before the next groove.
    let head = [0.0, 0.045, 0.11, 0.19, 0.265];
    let body = (0..PLATES).flat_map(|k| [0.0, 0.16, 0.50, 0.86].map(|q| HEAD + (1.0 - HEAD) * (k as f32 + q) / PLATES as f32));
    let mut at: Vec<f32> = head.into_iter().chain(body).chain([1.0]).filter(|s| *s > from + 0.01).collect();
    at.insert(0, from);
    let mut o = Clay::default();
    at.iter().for_each(|s| ring(&mut o, *s));
    let w = SIDES as u32;
    for i in 0..at.len() as u32 - 1 {
        for k in 0..w {
            let (a, b) = (i * w + k, i * w + (k + 1) % w);
            o.quad(a, b, b + w, a + w);
        }
    }
    // Its nose, or the cut.
    let (p, r) = along(from);
    let back = (along(from + 0.02).0 - p).normalize();
    if taken == 0 {
        let c = o.corner(p - back * r * 0.8, -back, hex(0xF39273));
        (0..w).for_each(|k| o.tri((k + 1) % w, k, c));
    } else {
        let rim: Vec<u32> = (0..SIDES).map(|k| {
            let at = o.mesh.pos[k];
            o.corner(at, -back + (at - p).normalize() * 0.4, hex(0xFFCDB8))
        }).collect();
        let c = o.corner(p + back * r * 0.18, -back, hex(0xFFF8F2));
        (0..SIDES).for_each(|k| o.tri(rim[(k + 1) % SIDES], rim[k], c));
    }
    let mut out = vec![o.mesh, fan()];
    if taken == 0 {
        out.push(feelers());
    }
    let line = Line::around(&out.iter().collect::<Vec<_>>());
    if taken == 0 {
        out.push(eyes());
    }
    (out.into_iter().map(|mesh| Piece { mesh, paint: Paint::GLOSSY }).collect(), line)
}

/// Where in its plate a spot is, 0 to 1; nothing on the head.
fn plate(s: f32) -> f32 {
    ((s - HEAD) / (1.0 - HEAD) * PLATES as f32).max(0.0).fract()
}

fn ring(o: &mut Clay, s: f32) {
    let (p, r) = along(s);
    let e = 0.012;
    let ((a, ra), (b, rb)) = (along(s - e), along(s + e));
    let on = (b - a).normalize();
    let bulge = |s: f32| if s > HEAD { 0.955 + 0.095 * (plate(s) * std::f32::consts::PI).sin().max(0.0).sqrt() } else { 1.0 - 0.045 * smooth(0.2, HEAD, s) };
    let slope = (rb * bulge(s + e) - ra * bulge(s - e)) / (b - a).length().max(1e-4);
    let out = Vec3::new(-on.y, on.x, 0.0);
    for k in 0..SIDES {
        let (sin, cos) = (k as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
        let d = out * cos + Vec3::Z * sin;
        // Coral on its back with pale grooves, cream below.
        let groove = if s >= HEAD - 0.001 { 1.0 - smooth(0.02, 0.15, plate(s + 0.0005)) } else { 0.0 };
        let back = blend(0xF38060, 0xFFE3D6, groove);
        let c = back.lerp(hex(0xFFEFE4), smooth(0.10, -0.70, cos));
        o.corner(p + d * r * bulge(s) * Vec3::new(1.0, 1.0, 0.94), d - on * slope.clamp(-1.2, 1.2), c);
    }
}

fn fan() -> Mesh {
    let mut m = Mesh::default();
    let root = along(1.0).0;
    for (turn, long, z) in [(0.66f32, 0.052f32, 0.010f32), (-0.66, 0.052, -0.010), (0.0, 0.060, 0.0)] {
        let colour = |p: Vec3| blend(0xF37556, 0xD54C3B, smooth(0.3, -0.9, p.x / long));
        let petal = egg(Vec3::ZERO, Vec3::new(long, 0.029, 0.013), 2, &colour);
        let to = Quat::from_rotation_z(turn + 0.10);
        m.append(&moved(petal, root + to * Vec3::new(-long * 0.80, 0.0, 0.0) + Vec3::Z * z, to));
    }
    m
}

fn eyes() -> Mesh {
    let mut m = Mesh::default();
    for z in [1.0f32, -1.0] {
        m.append(&egg(Vec3::new(-0.112, 0.098, 0.054 * z), Vec3::new(0.021, 0.023, 0.017), 2, &|_| hex(0x1B1416)));
        m.append(&egg(Vec3::new(-0.119, 0.107, 0.068 * z), Vec3::new(0.0078, 0.0078, 0.005), 1, &|_| Vec3::splat(1.3)));
    }
    m
}

/// The way of one of its feelers, `z` 1 or -1: up from its brow, and back over its hump. Its corners lie closer together
/// where it bends.
fn feeler(z: f32) -> [Vec3; 10] {
    [0.0, 0.14, 0.23, 0.32, 0.42, 0.51, 0.62, 0.74, 0.84, 1.0].map(|t| over(t, z))
}
fn over(t: f32, z: f32) -> Vec3 {
    const WAY: [[f32; 2]; 5] = [[-0.150, 0.082], [-0.196, 0.130], [-0.178, 0.196], [-0.104, 0.232], [-0.020, 0.226]];
    let [x, y] = thread(&WAY, t);
    Vec3::new(x + 0.02 * t * z, y - 0.012 * t * z, z * (0.012 + 0.050 * t))
}
fn feelers() -> Mesh {
    let mut m = Mesh::default();
    for z in [1.0f32, -1.0] {
        m.append(&Mesh::tube(&feeler(z), &|t| 0.0087 - 0.0044 * t, 3, &|t| blend(0xEB7455, 0xDA543D, t)));
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A feeler is hardly anything but its own outline. Shown as large as it ever is, the straight pieces it is made of
    /// stay so close to the curve they stand for that nobody sees where one ends.
    #[test]
    fn its_feelers_show_no_corner() {
        const LARGE: f32 = 268.0 * 1.35;
        let mut most = 0f32;
        for z in [1.0, -1.0] {
            let line = feeler(z);
            for p in (0..=500).map(|i| over(i as f32 / 500.0, z)) {
                let beside = line.windows(2).map(|w| {
                    let along = w[1] - w[0];
                    p.distance(w[0] + along * ((p - w[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0))
                });
                most = most.max(beside.fold(f32::MAX, f32::min) * LARGE);
            }
        }
        println!("{most:.2} pixels beside its curve");
        assert!(most < 0.6, "{most:.2} pixels beside its curve");
    }
}
