//! The sculptor's tools: shapes by formula. Bed axes everywhere: x across the bed, y up, z towards its foot.
use crate::mesh::Mesh;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Triangles between rows of corners: `n` cells in a row, `m` rows of cells. Faces along (next in row) x (next row).
/// `round`: the end of a row is joined to its beginning.
pub fn weave(n: usize, m: usize, round: bool) -> Vec<u32> {
    let w = if round { n } else { n + 1 };
    let mut idx = Vec::with_capacity(n * m * 6);
    for j in 0..m {
        for i in 0..n {
            let (a, b) = (j * w + i, j * w + (i + 1) % w);
            let (c, d) = (a + w, b + w);
            // Alternating diagonals: no grain in one direction.
            let t = if (i + j) % 2 == 0 { [a, b, d, a, d, c] } else { [a, b, c, b, d, c] };
            idx.extend(t.map(|k| k as u32));
        }
    }
    idx
}

fn mesh(pos: Vec<Vec3>, nrm: Vec<Vec3>, idx: Vec<u32>) -> Mesh {
    let col = vec![Vec3::ONE; pos.len()];
    Mesh { pos, nrm, col, uv: Vec::new(), idx }
}

/// A box with round edges around `mid`. `n`: cells along x, y, z between the edges; `b`: cells around an edge.
pub fn block(mid: Vec3, half: Vec3, r: f32, n: [usize; 3], b: usize) -> Mesh {
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    // Along one side: where the middle of the round edge is, and how steep it leans outwards there.
    let list = |a: usize| {
        let h = half[a] - r;
        let bend = |k: usize| (FRAC_PI_4 * k as f32 / b as f32).tan();
        let mut l: Vec<(f32, f32)> = (1..=b).rev().map(|k| (-h, -bend(k))).collect();
        l.extend((0..=n[a]).map(|i| (-h + 2.0 * h * i as f32 / n[a] as f32, 0.0)));
        l.extend((1..=b).map(|k| (h, bend(k))));
        l
    };
    for (w, u, v) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
        let (lu, lv) = (list(u), list(v));
        for s in [1.0f32, -1.0] {
            let base = pos.len() as u32;
            for &(cv, tv) in &lv {
                for &(cu, tu) in &lu {
                    let mut c = Vec3::ZERO;
                    let mut d = Vec3::ZERO;
                    (c[w], c[u], c[v]) = ((half[w] - r) * s, cu * s, cv);
                    (d[w], d[u], d[v]) = (s, tu * s, tv);
                    let d = d.normalize();
                    pos.push(mid + c + d * r);
                    nrm.push(d);
                }
            }
            idx.extend(weave(lu.len() - 1, lv.len() - 1, false).iter().map(|i| i + base));
        }
    }
    mesh(pos, nrm, idx)
}

/// A soft line through points, `n` steps between each two (Catmull-Rom).
pub fn curve<T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>>(p: &[T], n: usize, closed: bool) -> Vec<T> {
    let k = p.len() as i32;
    let at = |i: i32| if closed { p[i.rem_euclid(k) as usize] } else { p[i.clamp(0, k - 1) as usize] };
    let mut o = Vec::new();
    for i in 0..if closed { k } else { k - 1 } {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for s in 0..n {
            let t = s as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            o.push(a * (-0.5 * t + t2 - 0.5 * t3) + b * (1.0 - 2.5 * t2 + 1.5 * t3) + c * (0.5 * t + 2.0 * t2 - 1.5 * t3) + d * (0.5 * t3 - 0.5 * t2));
        }
    }
    if !closed {
        o.push(p[p.len() - 1]);
    }
    o
}

/// Turned on a lathe: `line` is (radius, height) from the bottom to the top.
pub fn turned(foot: Vec3, line: &[Vec2], sides: usize) -> Mesh {
    let (mut pos, mut nrm) = (Vec::new(), Vec::new());
    let last = line.len() - 1;
    for (j, p) in line.iter().enumerate() {
        let d = line[(j + 1).min(last)] - line[j.saturating_sub(1)];
        let out = Vec2::new(d.y, -d.x).normalize_or(Vec2::X);
        for i in 0..sides {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            pos.push(foot + Vec3::new(p.x * c, p.y, -p.x * s));
            nrm.push(Vec3::new(out.x * c, out.y, -out.x * s));
        }
    }
    mesh(pos, nrm, weave(sides, last, true))
}

/// A board sawn out along an outline (counter-clockwise as seen from its front, +z), its rim rounded by `r`.
/// `mid` must see all of the outline. `puff`: how much its faces bulge.
pub fn board(outline: &[Vec2], mid: Vec2, z: f32, thick: f32, r: f32, puff: f32, rings: usize) -> Mesh {
    const B: usize = 5;
    let n = outline.len();
    let (mut pos, mut nrm) = (Vec::new(), Vec::new());
    let out: Vec<Vec2> = (0..n).map(|i| {
        let d = outline[(i + 1) % n] - outline[(i + n - 1) % n];
        Vec2::new(d.y, -d.x).normalize_or(Vec2::X)
    }).collect();
    let mut ring = |at: &dyn Fn(usize) -> (Vec2, f32, Vec3)| {
        for i in 0..n {
            let (p, h, d) = at(i);
            pos.push(Vec3::new(p.x, p.y, z + h));
            nrm.push(d);
        }
    };
    // From the middle of the front over the rim to the middle of the back.
    let face = thick * 0.5;
    let flat = |i: usize, t: f32| (outline[i] - out[i] * r).lerp(mid, t);
    let bulge = |t: f32| puff * (1.0 - (1.0 - t) * (1.0 - t));
    for j in 0..rings {
        let t = (1.0 - j as f32 / rings as f32).powf(1.3);
        ring(&|i| (flat(i, t), face + bulge(t), (Vec3::Z + (out[i] * (puff * 2.0 * (1.0 - t) / 0.6)).extend(0.0)).normalize()));
    }
    for s in [1.0f32, -1.0] {
        for k in 0..=B {
            let a = FRAC_PI_2 * if s > 0.0 { 1.0 - k as f32 / B as f32 } else { k as f32 / B as f32 };
            ring(&|i| (outline[i] - out[i] * (r * (1.0 - a.cos())), s * (face - r + r * a.sin()), Vec3::new(out[i].x * a.cos(), out[i].y * a.cos(), s * a.sin())));
        }
    }
    for j in (0..rings).rev() {
        let t = (1.0 - j as f32 / rings as f32).powf(1.3);
        ring(&|i| (flat(i, t), -face - bulge(t), Vec3::NEG_Z));
    }
    let rows = pos.len() / n - 1;
    let mut idx = weave(n, rows, true);
    // Rows run counter-clockwise from the front's middle outwards: that faces inwards.
    idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    mesh(pos, nrm, idx)
}
