//! Sweet corn: kernels in rows around a cob, and the husk folded back from its foot.
use super::clay::{blend, chance, dye, leaf, rim, thread, Clay};
use super::{Made, Piece};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::Paint;
use crate::util::smooth;
use glam::Vec3;
use std::f32::consts::TAU;

const ROWS: usize = 9;
const RINGS: usize = 6;
/// Three lines of six bites, each from the tip to the foot; a bite takes the kernels of three rows.
pub const BITES: usize = 3 * RINGS;
/// Where the kernels begin and end.
const FOOT: f32 = -0.135;
const TIP: f32 = 0.190;

/// How thick the cob is, from its foot (0) to its tip (1).
fn girth(t: f32) -> f32 {
    0.098 * (1.0 - 0.58 * t.max(0.0).powf(3.0)) * (0.93 + 0.07 * smooth(0.0, 0.3, t))
}
fn spot(turn: f32, t: f32, lift: f32) -> Vec3 {
    let r = girth(t) + lift;
    Vec3::new(r * turn.sin(), FOOT + (TIP - FOOT) * t, r * turn.cos())
}

/// Where the next bite is, after so many: the middle of three rows, one ring lower every time.
pub fn lip(taken: usize) -> Vec3 {
    let t = taken.min(BITES - 1);
    spot((t / RINGS * 3) as f32 / ROWS as f32 * TAU, (RINGS as f32 - 0.05 - (t % RINGS) as f32) / (RINGS as f32 + 0.9), 0.0)
}

pub fn make(taken: usize) -> Made {
    let mut o = Clay::default();
    core(&mut o);
    for row in 0..ROWS {
        for ring in 0..RINGS {
            let gone = row / 3 * RINGS + RINGS - 1 - ring < taken;
            // The rows wind around the cob: after one turn they are four kernels higher, and nobody sees a seam.
            let t0 = (ring as f32 + (row * 4 % ROWS) as f32 / ROWS as f32) / (RINGS as f32 + 0.9);
            kernel(&mut o, row as f32 - 1.0, t0, gone, chance(row, ring));
        }
    }
    let (mut green, foot) = (husk(), stalk());
    let mut line = (0..LEAVES).fold(Line::around(&[&o.mesh, &foot]), |l, k| l.along(rim(2, 7, &|u, v| fold(k, u, v)), hex(0xA9DD72)));
    // Around the whole cob, not around every kernel.
    line.back = 0.05;
    green.append(&foot);
    (vec![Piece { mesh: o.mesh, paint: Paint::GLOSSY }, Piece { mesh: green, paint: Paint::SATIN }], line)
}

/// A plump kernel; or the little pit it leaves.
fn kernel(o: &mut Clay, row: f32, t0: f32, gone: bool, luck: f32) {
    let (mid, wide) = (row / ROWS as f32 * TAU, TAU / ROWS as f32);
    let high = 1.0 / (RINGS as f32 + 0.9);
    let tm = t0 + high * 0.5;
    let out = Vec3::new(mid.sin(), (girth(t0) - girth(t0 + high)) / ((TIP - FOOT) * high), mid.cos()).normalize();
    let right = Vec3::new(mid.cos(), 0.0, -mid.sin());
    let up = out.cross(right);
    let mut ring = |size: f32, lift: f32, tilt: f32, c: Vec3| {
        [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| {
            let p = spot(mid + x * wide * 0.5 * size, tm + y * high * 0.5 * size, lift);
            o.corner(p, out + (right * x + up * y) * tilt, c)
        })
    };
    if gone {
        let q = ring(1.0, 0.002, -0.30, dye(0xFFF3CE, 1.0));
        let c = o.corner(spot(mid, tm, -0.008), out, dye(0xE2B260, 0.9));
        for i in 0..4 {
            o.tri(q[i], q[(i + 1) % 4], c);
        }
        return;
    }
    let a = ring(1.0, 0.001, 1.25, dye(0xF7AE1E, 0.92));
    let b = ring(0.56, 0.024, 0.42, blend(0xFFCF33, 0xFFE682, luck * 0.55 + tm * 0.35));
    o.quad(b[0], b[1], b[2], b[3]);
    for i in 0..4 {
        let k = (i + 1) % 4;
        o.quad(a[i], a[k], b[k], b[i]);
    }
}

/// What the kernels sit on; it comes to light at the tip.
fn core(o: &mut Clay) {
    let w = ROWS as u32;
    let rings = [(0.0f32, 0.0f32), (0.5, 0.1), (0.86, 0.45), (0.985, 1.0)];
    for (t, lean) in rings {
        for i in 0..w {
            let a = (i as f32 - 0.5) / ROWS as f32 * TAU;
            o.corner(spot(a, t, 0.0), Vec3::new(a.sin(), lean, a.cos()), blend(0xF0A31A, 0xFFD95A, smooth(0.7, 1.0, t)));
        }
    }
    for r in 0..rings.len() as u32 - 1 {
        for i in 0..w {
            let (a, b) = (r * w + i, r * w + (i + 1) % w);
            o.quad(a, b, b + w, a + w);
        }
    }
    let rim = (rings.len() as u32 - 1) * w;
    let top = o.corner(Vec3::new(0.0, TIP + 0.022, 0.0), Vec3::Y, blend(0xFFE99A, 0xFFF3C4, 0.5));
    (0..w).for_each(|i| o.tri(rim + i, rim + (i + 1) % w, top));
}

const LEAVES: usize = 4;
/// Where a leaf of the husk is: `u` across it, `v` from its foot to its tip.
#[inline(never)]
fn fold(k: usize, u: f32, v: f32) -> Vec3 {
    /// Out of the stalk, up along the cob, and away from it: how far from the middle, how high, half how wide.
    const WAY: [[f32; 3]; 7] = [
        [0.020, -0.196, 0.030],
        [0.096, -0.176, 0.080],
        [0.126, -0.132, 0.102],
        [0.133, -0.080, 0.096],
        [0.149, -0.030, 0.076],
        [0.178, 0.012, 0.046],
        [0.214, 0.040, 0.004],
    ];
    let turn = (k as f32 + 0.5) * TAU / 4.0;
    let long = [1.0, 0.90, 0.96, 0.86][k];
    let [r, y, w] = thread(&WAY, v);
    let x = u * 2.0 - 1.0;
    let a = turn + x * w / r.max(0.12);
    let r = r + 0.010 * x * x * v + 0.005 * (k % 2) as f32;
    Vec3::new(a.sin() * r, -0.196 + (y + 0.196) * long, a.cos() * r)
}
fn husk() -> Mesh {
    let mut m = Mesh::default();
    for k in 0..LEAVES {
        let colour = |u: f32, v: f32, front: bool| {
            let rib = 1.0 - ((u - 0.5).abs() * 4.0).min(1.0);
            let c = blend(0xCDEB86, 0x6CC848, smooth(0.0, 0.80, v));
            if front { c.lerp(blend(0xE8F8BA, 0xB4EA7C, v), rib * 0.60) } else { blend(0xEFF9C8, 0xBCEB84, v) }
        };
        m.append(&leaf(2, 7, 0.012, &|u, v| fold(k, u, v), &colour));
    }
    m
}

fn stalk() -> Mesh {
    let line = [Vec3::new(0.0, -0.185, 0.0), Vec3::new(0.0, -0.222, 0.0)];
    Mesh::tube(&line, &|t| 0.032 - 0.008 * t, 7, &|t| blend(0xB9E27A, 0x86C64C, t))
}
