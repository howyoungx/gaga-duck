//! Three green peas in an open pod.
use super::clay::{blend, egg, leaf, rim, thread};
use super::{Made, Piece};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::Paint;
use crate::util::smooth;
use glam::Vec3;

pub const BITES: usize = 3;
/// Half as long as the pod is; half as thick as a pea.
const LONG: f32 = 0.212;
const PEA: f32 = 0.062;

/// The pod's middle line sags like a hammock; `s` from -1 to 1.
fn line(s: f32) -> f32 {
    -0.046 + 0.118 * s * s
}
/// Where a pea sits, 0 to 2 from the left.
fn seat(k: usize) -> Vec3 {
    let s = (k as f32 - 1.0) * 0.53;
    Vec3::new(s * LONG, line(s) + 0.008, 0.026)
}

/// Where the next bite is, after so many.
pub fn lip(taken: usize) -> Vec3 {
    seat(taken.min(2))
}

pub fn make(taken: usize) -> Made {
    let (pod, ends) = (pod(), ends());
    let peas: Vec<Mesh> = (taken..3).map(|k| pea(seat(k), [0.86, 1.06, 0.90][k])).collect();
    let line = Line::around(&[&pod, &ends].into_iter().chain(&peas).collect::<Vec<_>>()).along(rim(WIDE, HIGH, &wall), hex(0x74C94C));
    let mut out = vec![Piece { mesh: pod, paint: Paint::SATIN }, Piece { mesh: ends, paint: Paint::SATIN }];
    out.extend(peas.into_iter().map(|mesh| Piece { mesh, paint: Paint::GLOSSY }));
    (out, line)
}

/// One of them.
pub fn pea(at: Vec3, size: f32) -> Mesh {
    egg(at, Vec3::splat(PEA * size), 3, &|p| {
        let up = (p.y - at.y) / PEA;
        blend(0x9BDB3A, 0xD6F47C, 0.5 + 0.5 * up)
    })
}

/// The wall of the pod: `u` along it, `v` around it from its lower lip to the upper one; so many pieces each way.
const WIDE: usize = 16;
const HIGH: usize = 7;
#[inline(never)]
fn wall(u: f32, v: f32) -> Vec3 {
    let s = u * 2.0 - 1.0;
    let h = 0.071 * (1.0 - s * s).max(0.0).powf(0.72) + 0.003;
    // Open towards us, shut at both ends; the lips curl outwards.
    let x = v * 2.0 - 1.0;
    let a = x * (1.80 + 1.2 * s.powi(4));
    let lip = 1.0 + 0.24 * x.abs().powi(5) * (1.0 - s * s);
    // Across the way it bends, not straight up.
    let (sin, cos) = (1.05 * s).atan().sin_cos();
    let up = h * a.sin() * lip;
    Vec3::new(s * LONG - up * sin, line(s) + up * cos, -h * a.cos() * 0.95 + 0.004)
}
fn pod() -> Mesh {
    let colour = |u: f32, v: f32, front: bool| {
        let s = (u * 2.0 - 1.0).abs();
        let x = v * 2.0 - 1.0;
        if front {
            // Light falls through the wall that hangs over the peas.
            hex(0xBDE97C).lerp(Vec3::new(0.62, 1.28, 0.34), smooth(-0.25, 0.65, x)) + Vec3::splat(0.10) * smooth(0.8, 1.0, x.abs())
        } else {
            blend(0x3FA03C, 0x74C94C, smooth(0.2, 1.0, x.abs())).lerp(hex(0x8ED75A), s * s * 0.35)
        }
    };
    leaf(WIDE, HIGH, 0.018, &wall, &colour)
}

/// The little stalk at one end, the tip at the other.
fn ends() -> Mesh {
    /// Out of the end of the pod, and up.
    const WAY: [[f32; 3]; 4] = [[0.196, 0.056, 0.0], [0.216, 0.078, 0.004], [0.226, 0.108, 0.006], [0.214, 0.132, 0.000]];
    let green = |t: f32| blend(0x57B344, 0x9FDC62, t);
    let line: Vec<Vec3> = (0..7).map(|i| Vec3::from(thread(&WAY, i as f32 / 6.0))).collect();
    let mut m = Mesh::tube(&line, &|t| 0.0155 - 0.006 * t, 6, &green);
    let tip = [Vec3::new(-0.194, 0.054, 0.0), Vec3::new(-0.214, 0.076, 0.0), Vec3::new(-0.222, 0.098, 0.0)];
    m.append(&Mesh::tube(&tip, &|t| 0.0145 - 0.011 * t, 6, &green));
    m
}
