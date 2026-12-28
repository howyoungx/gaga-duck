//! Tools for modelling food. Every corner knows exactly where its surface faces, so few triangles look round.
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::shaded;
use crate::shape::{ellipsoid, wrap};
use glam::{Affine3A, Quat, Vec2, Vec3};

/// Puts corners and triangles together by hand.
#[derive(Default)]
pub struct Clay {
    pub mesh: Mesh,
}

impl Clay {
    pub fn corner(&mut self, p: Vec3, n: Vec3, c: Vec3) -> u32 {
        self.mesh.pos.push(p);
        self.mesh.nrm.push(n.normalize_or(Vec3::Y));
        self.mesh.col.push(c);
        self.mesh.pos.len() as u32 - 1
    }
    /// Corners as they are seen from outside: the other way round than a clock.
    pub fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.mesh.idx.extend([a, b, c, a, c, d]);
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.mesh.idx.extend([a, b, c]);
    }
}

/// `open`: how much light gets there, 0 to 1.
pub fn dye(rgb: u32, open: f32) -> Vec3 {
    shaded(hex(rgb), open)
}

/// Between two colours: 0 is `a`, 1 is `b`.
pub fn blend(a: u32, b: u32, t: f32) -> Vec3 {
    hex(a).lerp(hex(b), t.clamp(0.0, 1.0))
}

/// An egg along the axes, `r` its three half-widths; 12 * n * n triangles.
pub fn egg(c: Vec3, r: Vec3, n: usize, colour: &dyn Fn(Vec3) -> Vec3) -> Mesh {
    let mut m = wrap(&|p| ellipsoid(p, c, r), c, r, n, 1);
    m.nrm = m.pos.iter().map(|p| ((*p - c) / (r * r)).normalize_or(Vec3::Y)).collect();
    m.col = m.pos.iter().map(|p| colour(*p)).collect();
    m
}

/// The same thing somewhere else.
pub fn moved(mut m: Mesh, at: Vec3, turn: Quat) -> Mesh {
    let a = Affine3A::from_rotation_translation(turn, at);
    m.pos.iter_mut().for_each(|p| *p = a.transform_point3(*p));
    m.nrm.iter_mut().for_each(|n| *n = turn * *n);
    m
}

/// A thin leaf with two sides that meet at its edges. `at(u, v)` with both 0 to 1: u to the right, v up as seen from
/// its front. `colour(u, v, front)`.
pub fn leaf(nu: usize, nv: usize, thick: f32, at: &dyn Fn(f32, f32) -> Vec3, colour: &dyn Fn(f32, f32, bool) -> Vec3) -> Mesh {
    let mut o = Clay::default();
    let e = 0.01;
    for front in [true, false] {
        let base = o.mesh.pos.len() as u32;
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
                let (u0, u1, v0, v1) = ((u - e).max(0.0), (u + e).min(1.0), (v - e).max(0.0), (v + e).min(1.0));
                let n = (at(u1, v) - at(u0, v)).cross(at(u, v1) - at(u, v0)).normalize_or(Vec3::Z);
                let n = if front { n } else { -n };
                let inside = i > 0 && i < nu && j > 0 && j < nv;
                o.corner(at(u, v) + n * if inside { thick * 0.5 } else { 0.0 }, n, colour(u, v, front));
            }
        }
        let w = nu as u32 + 1;
        for j in 0..nv as u32 {
            for i in 0..nu as u32 {
                let a = base + j * w + i;
                if front { o.quad(a, a + 1, a + w + 1, a + w) } else { o.quad(a + 1, a, a + w, a + w + 1) }
            }
        }
    }
    o.mesh
}

/// The edge of such a leaf, once around it: a place there, and one further in.
#[inline(never)]
pub fn rim(nu: usize, nv: usize, at: &dyn Fn(f32, f32) -> Vec3) -> Vec<[Vec3; 2]> {
    let at = std::hint::black_box(at);
    let up = |i: usize, n: usize| i as f32 / n as f32;
    let around = (0..nu).map(|i| (up(i, nu), 0.0)).chain((0..nv).map(|j| (1.0, up(j, nv))))
        .chain((0..nu).map(|i| (1.0 - up(i, nu), 1.0))).chain((0..nv).map(|j| (0.0, 1.0 - up(j, nv))));
    around.map(|(u, v)| [at(u, v), at(u * 0.7 + 0.15, v * 0.7 + 0.15)]).collect()
}

/// A slab with a soft round edge. `at(u, v)`, both 0 to 1, spreads a square over its face (u to the right, v up);
/// `half`: half its thickness; `soft`: how wide the edge is. Its corners know where they are on a picture of `span`
/// duck units around the origin.
pub fn slab(nu: usize, nv: usize, at: &dyn Fn(f32, f32) -> Vec2, half: f32, soft: f32, span: f32) -> Mesh {
    let mut o = Clay::default();
    // The outline, once around against the clock, its corners rounded off.
    let mut line: Vec<Vec2> = Vec::new();
    let part = |i: usize, n: usize| i as f32 / n as f32;
    line.extend((0..nu).map(|i| at(part(i, nu), 0.0)));
    line.extend((0..nv).map(|j| at(1.0, part(j, nv))));
    line.extend((0..nu).map(|i| at(1.0 - part(i, nu), 1.0)));
    line.extend((0..nv).map(|j| at(0.0, 1.0 - part(j, nv))));
    let n = line.len();
    for _ in 0..2 {
        let old = line.clone();
        for i in 0..n {
            line[i] = old[i] * 0.5 + (old[(i + n - 1) % n] + old[(i + 1) % n]) * 0.25;
        }
    }
    let out: Vec<Vec2> = (0..n).map(|i| (line[(i + 1) % n] - line[(i + n - 1) % n]).normalize_or(Vec2::X)).map(|d| Vec2::new(d.y, -d.x)).collect();
    // Where it is narrow, the edge is too: no wider than the largest ball that touches it there from inside.
    let soft: Vec<f32> = (0..n).map(|i| {
        (0..n).filter(|&j| j != i).fold(soft, |s, j| {
            let d = line[i] - line[j];
            let h = d.dot(out[i]);
            if h > 1e-6 { s.min(0.8 * d.length_squared() / (2.0 * h)) } else { s }
        })
    }).collect();
    // From the front around the edge to the back.
    let rings = [(1.0f32, 1.0f32), (0.30, 0.71), (0.0, 0.0), (0.30, -0.71), (1.0, -1.0)];
    for (inset, z) in rings {
        for i in 0..n {
            let p = line[i] - out[i] * soft[i] * inset;
            // Even the flat faces are a little round: a mirror as large as that would flash.
            let side = (1.0 - z * z).max(0.0).sqrt();
            o.corner(p.extend(z * half), (out[i] * side + p * (1.6 * z.abs())).extend(z), Vec3::ONE);
        }
    }
    for r in 0..rings.len() as u32 - 1 {
        for i in 0..n as u32 {
            let (a, b) = (r * n as u32 + i, r * n as u32 + (i + 1) % n as u32);
            o.quad(a, a + n as u32, b + n as u32, b);
        }
    }
    // The two faces: their rims are the first and the last ring, and what is between is stretched like a skin.
    for front in [true, false] {
        let rim = if front { 0 } else { (rings.len() as u32 - 1) * n as u32 };
        let mut grid = vec![0u32; (nu + 1) * (nv + 1)];
        for j in 0..=nv {
            for i in 0..=nu {
                grid[j * (nu + 1) + i] = if j == 0 {
                    rim + i as u32
                } else if i == nu {
                    rim + (nu + j) as u32
                } else if j == nv {
                    rim + (2 * nu + nv - i) as u32
                } else if i == 0 {
                    rim + ((2 * nu + 2 * nv - j) % n) as u32
                } else {
                    let r = |k: usize| o.mesh.pos[rim as usize + k % n].truncate();
                    let (u, v) = (part(i, nu), part(j, nv));
                    let (low, high) = (r(i), r(2 * nu + nv - i));
                    let (left, right) = (r(2 * nu + 2 * nv - j), r(nu + j));
                    let square = r(0).lerp(r(nu), u).lerp(r(2 * nu + nv).lerp(r(nu + nv), u), v);
                    let p = low.lerp(high, v) + left.lerp(right, u) - square;
                    let z = if front { 1.0 } else { -1.0 };
                    o.corner(p.extend(half * z), (p * 1.6).extend(z), Vec3::ONE)
                };
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let k = |i: usize, j: usize| grid[j * (nu + 1) + i];
                let (a, b, c, d) = (k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1));
                if front { o.quad(a, b, c, d) } else { o.quad(b, a, d, c) }
            }
        }
    }
    o.mesh.uv = o.mesh.pos.iter().map(|p| Vec2::new(0.5 + p.x / span, 0.5 - p.y / span)).collect();
    o.mesh
}

/// A smooth way through points, `t` from the first (0) to the last (1).
pub fn thread<const K: usize>(line: &[[f32; K]], t: f32) -> [f32; K] {
    let x = t.clamp(0.0, 1.0) * (line.len() - 1) as f32;
    let i = (x as usize).min(line.len() - 2);
    let t = x - i as f32;
    let p = |k: isize| &line[(i as isize + k).clamp(0, line.len() as isize - 1) as usize];
    std::array::from_fn(|k| {
        let (a, b, c, d) = (p(-1)[k], p(0)[k], p(1)[k], p(2)[k]);
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    })
}

/// A number between 0 and 1 for every pair of numbers, always the same.
pub fn chance(a: usize, b: usize) -> f32 {
    let x = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    let x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((x ^ (x >> 13)) >> 8) as f32 / 16_777_216.0
}
