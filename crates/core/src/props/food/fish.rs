//! A small fat fish.
use super::clay::{blend, egg, moved};
use super::{Made, Piece};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::Paint;
use crate::shape::{ellipsoid, round_cone, smin, ssub};
use crate::util::smooth;
use glam::{Quat, Vec3};

pub const BITES: usize = 12;
/// Its nose looks to the left; the tail begins here.
const NOSE: f32 = -0.190;
const TAIL: f32 = 0.118;

fn body(p: Vec3) -> f32 {
    let belly = ellipsoid(p, Vec3::new(-0.050, 0.0, 0.0), Vec3::new(0.140, 0.108, 0.084));
    let hips = round_cone(p, Vec3::new(0.02, 0.004, 0.0), Vec3::new(0.128, 0.012, 0.0), 0.066, 0.026);
    smin(belly, hips, 0.07)
}
fn cut(taken: usize) -> f32 {
    if taken == 0 { NOSE - 0.1 } else { NOSE + (TAIL - NOSE) * taken as f32 / BITES as f32 }
}
/// Where the next bite is, after so many.
pub fn lip(taken: usize) -> Vec3 {
    Vec3::new(cut(taken).max(NOSE), 0.0, 0.0)
}

pub fn make(taken: usize) -> Made {
    let from = cut(taken);
    let glossy = |mesh: Mesh| Piece { mesh, paint: Paint::GLOSSY };
    let mut out = Vec::new();
    if taken < BITES {
        // A round mouth leaves a round hollow.
        let gone = |p: Vec3| ellipsoid(p, Vec3::new(from - 0.075, 0.0, 0.0), Vec3::new(0.085, 0.125, 0.20)).min(p.x - from + 0.045);
        let f = |p: Vec3| ssub(body(p), gone(p), 0.012);
        let center = Vec3::new((from + 0.045).clamp(-0.045, 0.134), 0.006, 0.0);
        let colour = |p: Vec3, n: Vec3| {
            let up = p.y / 0.10 + 0.10 * (p.x * 30.0).sin();
            // The light from the ground is warm and weak: the belly answers it, or it would look brown.
            let belly = hex(0xF7FCFF) * Vec3::ONE.lerp(Vec3::new(1.38, 1.62, 2.05), smooth(0.15, -0.9, n.y));
            let c = belly.lerp(hex(0x86D0F5), smooth(-0.55, 0.02, up)).lerp(hex(0x3A9CE4), smooth(0.0, 0.85, up));
            let blush = (-((p.x + 0.088) / 0.022).powi(2) - ((p.y + 0.030) / 0.016).powi(2)).exp();
            let c = c.lerp(hex(0xFF9DA8), blush * 0.75);
            let flesh = smooth(0.012, 0.0, p.x - from - 0.012) * smooth(-0.35, -0.8, n.x);
            // Inside it is a filling, like that of a cake: nobody wants to see more.
            if taken > 0 { c.lerp(hex(0xFFF0D8), flesh) } else { c }
        };
        out.push(glossy(Mesh::carve(&f, center, Vec3::new(1.2, 1.0, 0.85), 5, 0.06, &colour)));
    }
    let mut fins = tail();
    if from < -0.05 {
        fins.append(&side_fins());
    }
    out.push(glossy(fins));
    if taken == 0 {
        out.push(glossy(egg(Vec3::new(-0.186, -0.016, 0.0), Vec3::new(0.010, 0.013, 0.017), 2, &|_| hex(0xFF93A4))));
    }
    // Its belly is white: without a line it would melt into a white desktop.
    let line = Line::around(&out.iter().map(|p| &p.mesh).collect::<Vec<_>>());
    if taken < 2 {
        out.push(glossy(eyes()));
    }
    (out, line)
}

fn tail() -> Mesh {
    let mut m = Mesh::default();
    for side in [1.0f32, -1.0] {
        let turn = Quat::from_rotation_z(0.80 * side);
        let lobe = egg(Vec3::ZERO, Vec3::new(0.064, 0.030, 0.016), 3, &|p| blend(0x4FAEE8, 0x2F86D6, smooth(-0.03, 0.06, p.x)));
        m.append(&moved(lobe, Vec3::new(0.128, 0.012, 0.0) + turn * Vec3::X * 0.048, turn));
    }
    m
}

fn side_fins() -> Mesh {
    let fin = |r: Vec3, n: usize| egg(Vec3::ZERO, r, n, &|p| blend(0x57B4EA, 0x2F86D6, smooth(-0.02, 0.04, p.x)));
    let mut m = moved(fin(Vec3::new(0.052, 0.030, 0.014), 3), Vec3::new(0.002, 0.110, 0.0), Quat::from_rotation_z(0.42));
    for z in [1.0f32, -1.0] {
        let turn = Quat::from_rotation_y(-0.55 * z) * Quat::from_rotation_z(-0.45);
        m.append(&moved(fin(Vec3::new(0.036, 0.019, 0.009), 2), Vec3::new(0.000, -0.030, 0.090 * z), turn));
    }
    m
}

fn eyes() -> Mesh {
    let mut m = Mesh::default();
    for z in [1.0f32, -1.0] {
        m.append(&egg(Vec3::new(-0.116, 0.024, 0.064 * z), Vec3::new(0.030, 0.033, 0.018), 2, &|_| hex(0x161B26)));
        m.append(&egg(Vec3::new(-0.126, 0.037, 0.080 * z), Vec3::new(0.0115, 0.0115, 0.005), 1, &|_| Vec3::splat(1.3)));
    }
    m
}
