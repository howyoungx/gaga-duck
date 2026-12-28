//! Signed distance shapes, and a mesher that shrink-wraps a round grid onto them.
use crate::mesh::Mesh;
use glam::{Vec2, Vec3};
use std::cell::Cell;
use wide::f32x4;

// After Inigo Quilez, https://iquilezles.org/articles/distfunctions/ (MIT, see docs/第三方许可.txt).

pub fn ellipsoid(p: Vec3, c: Vec3, r: Vec3) -> f32 {
    // `r` is nearly always known beforehand: then this is all of the dividing there is.
    let i = Vec3::ONE / r;
    let q = (p - c) * i;
    let k0 = q.length();
    let k1 = (q * i).length();
    if k1 < 1e-5 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
}

pub fn sphere(p: Vec3, c: Vec3, r: f32) -> f32 {
    (p - c).length() - r
}

/// A capsule whose two ends have different radii.
pub fn round_cone(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b - a;
    let l2 = ba.length_squared();
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / l2;
    let pa = p - a;
    let y = pa.dot(ba);
    let z = y - l2;
    let x2 = (pa * l2 - ba * y).length_squared();
    let y2 = y * y * l2;
    let z2 = z * z * l2;
    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        return (x2 + z2).sqrt() * il2 - r2;
    }
    if y.signum() * a2 * y2 < k {
        return (x2 + y2).sqrt() * il2 - r1;
    }
    ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
}

/// Smooth union: the seam is filled over a width of `k`.
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Smooth subtraction of `b` from `a`.
pub fn ssub(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, b, k)
}

/// Smooth intersection: what is inside of both.
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

pub fn gradient(f: &dyn Fn(Vec3) -> f32, p: Vec3) -> Vec3 {
    let e = 0.002;
    Vec3::new(
        f(p + Vec3::X * e) - f(p - Vec3::X * e),
        f(p + Vec3::Y * e) - f(p - Vec3::Y * e),
        f(p + Vec3::Z * e) - f(p - Vec3::Z * e),
    )
    .normalize_or_zero()
}

/// How sharply a surface bends at a spot that faces n, as 1 / radius: at most inwards, and at most outwards.
pub fn bends(f: &dyn Fn(Vec3) -> f32, p: Vec3, n: Vec3) -> (f32, f32) {
    const STEP: f32 = 0.03;
    let t = n.any_orthonormal_vector() * STEP;
    let b = n.cross(t);
    let (here, deep) = (f(p) * 2.0, std::f32::consts::FRAC_1_SQRT_2);
    [t, b, (t + b) * deep, (t - b) * deep]
        .map(|d| (f(p + d) + f(p - d) - here) / (STEP * STEP))
        .into_iter()
        .fold((0.0, 0.0), |(i, o), k| (f32::max(i, -k), f32::max(o, k)))
}

/// Slope (not normalised) and distance at once, from four places around: good enough to walk to the surface with.
fn slope(f: &dyn Fn(Vec3) -> f32, p: Vec3) -> (Vec3, f32) {
    const E: f32 = 0.0008;
    const FOUR: [Vec3; 4] = [Vec3::new(1.0, -1.0, -1.0), Vec3::new(-1.0, -1.0, 1.0), Vec3::new(-1.0, 1.0, -1.0), Vec3::ONE];
    let d = FOUR.map(|e| f(p + e * E));
    let g = FOUR[0] * d[0] + FOUR[1] * d[1] + FOUR[2] * d[2] + FOUR[3] * d[3];
    (g / (4.0 * E), (d[0] + d[1] + d[2] + d[3]) * 0.25)
}

/// A shape that is remembered: slope and distance are worked out at the nodes of a lattice, each when it is first needed,
/// and blended in between. Pulling a mesh onto a shape and shading it ask many times about the same few places, and the
/// shape's own function is dear.
pub struct Field<'a> {
    shape: &'a dyn Fn(Vec3) -> f32,
    low: Vec3,
    /// Nodes to a unit, and nodes along each axis.
    fine: f32,
    size: [usize; 3],
    /// The slope, and the distance less half of what the slope makes of the node's own place. Blended, and with the slope
    /// times half the place added again, bent surfaces come out right as well as flat ones. NaN: not asked yet.
    nodes: Vec<Cell<[f32; 4]>>,
}

impl<'a> Field<'a> {
    /// Over all `spots` with some `room` around them; beyond that it asks the shape itself.
    pub fn new(shape: &'a dyn Fn(Vec3) -> f32, spots: &[Vec3], room: f32, step: f32) -> Self {
        let low = spots.iter().fold(Vec3::MAX, |a, p| a.min(*p)) - Vec3::splat(room);
        let high = spots.iter().fold(Vec3::MIN, |a, p| a.max(*p)) + Vec3::splat(room);
        let size = ((high - low) / step).to_array().map(|n| n as usize + 2);
        Field { shape, low, fine: 1.0 / step, size, nodes: vec![Cell::new([f32::NAN; 4]); size.iter().product()] }
    }

    /// Does the lattice reach to within `far` of a place?
    pub fn near(&self, p: Vec3, far: f32) -> bool {
        let size = Vec3::from(self.size.map(|n| n as f32)) / self.fine;
        let q = p - self.low;
        (q + far).min_element() > 0.0 && (size + far - q).min_element() > 0.0
    }

    /// Slope (not normalised) and distance.
    pub fn slope(&self, p: Vec3) -> (Vec3, f32) {
        self.find(p).unwrap_or_else(|| slope(self.shape, p))
    }

    /// The same, but nothing beyond the lattice.
    pub fn find(&self, p: Vec3) -> Option<(Vec3, f32)> {
        let q = (p - self.low) * self.fine;
        let at = q.to_array().map(|v| v as usize);
        if q.min_element() < 0.0 || (0..3).any(|k| at[k] + 1 >= self.size[k]) {
            return None;
        }
        let (row, sheet) = (self.size[0], self.size[0] * self.size[1]);
        let first = at[2] * sheet + at[1] * row + at[0];
        let [x, y, z] = std::array::from_fn(|k| f32x4::splat(q[k] - at[k] as f32));
        let blend = || {
            let node = |k: usize| f32x4::from(self.nodes[first + k].get());
            let mix = |a: f32x4, b: f32x4, t: f32x4| a + (b - a) * t;
            let edge = |k: usize| mix(node(k), node(k + 1), x);
            let side = |k: usize| mix(edge(k), edge(k + row), y);
            mix(side(0), side(sheet), z).to_array()
        };
        let mut v = blend();
        if v[3].is_nan() {
            for k in 0..8 {
                let (i, j, l) = (k & 1, k >> 1 & 1, k >> 2);
                let node = &self.nodes[first + i + j * row + l * sheet];
                if node.get()[3].is_nan() {
                    let place = Vec3::new((at[0] + i) as f32, (at[1] + j) as f32, (at[2] + l) as f32) / self.fine;
                    let (g, d) = slope(self.shape, self.low + place);
                    node.set([g.x, g.y, g.z, d - 0.5 * g.dot(place)]);
                }
            }
            v = blend();
        }
        let g = Vec3::new(v[0], v[1], v[2]);
        Some((g, v[3] + 0.5 * g.dot(p - self.low)))
    }
}

/// Points of a cube blown up to a sphere: even triangles, no poles. `n` cells along a cube edge.
fn round_grid(n: usize) -> (Vec<Vec3>, Vec<u32>) {
    let (mut pts, mut idx) = (Vec::new(), Vec::new());
    // Faces share the corners along their edges: found again by their place in the cube.
    let mut seen = vec![u32::MAX; (n + 1).pow(3)];
    let faces = [
        (Vec3::Z, Vec3::X, Vec3::Y),
        (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        (Vec3::X, Vec3::NEG_Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    ];
    for (w, u, v) in faces {
        let mut grid = Vec::with_capacity((n + 1) * (n + 1));
        for j in 0..=n {
            for i in 0..=n {
                let [a, b] = [i, j].map(|i| i as f32 / n as f32 * 2.0 - 1.0);
                let place = ((w + u * a + v * b + Vec3::ONE) * (n as f32 * 0.5)).round();
                let k = &mut seen[(place.z as usize * (n + 1) + place.y as usize) * (n + 1) + place.x as usize];
                if *k == u32::MAX {
                    *k = pts.len() as u32;
                    let q = std::f32::consts::FRAC_PI_4;
                    pts.push((w + u * (a * q).tan() + v * (b * q).tan()).normalize());
                }
                grid.push(*k);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = grid[j * (n + 1) + i];
                let b = grid[j * (n + 1) + i + 1];
                let c = grid[(j + 1) * (n + 1) + i + 1];
                let d = grid[(j + 1) * (n + 1) + i];
                idx.extend(if (i + j) % 2 == 0 { [a, b, c, a, c, d] } else { [a, b, d, b, c, d] });
            }
        }
    }
    (pts, idx)
}

/// Where a ray from `center` leaves the shape: walks in from outside, each time as far as nothing can be.
fn cast(f: &dyn Fn(Vec3) -> f32, center: Vec3, d: Vec3) -> Vec3 {
    let mut t = 4.0f32;
    for _ in 0..60 {
        let far = f(center + d * t);
        t = (t - far).max(0.0);
        if far.abs() < 1e-3 {
            break;
        }
    }
    center + d * t
}

/// Swaps the diagonal of two neighbouring triangles wherever that makes them rounder: long thin ones show as creases.
fn swap(pos: &[Vec3], idx: &mut [u32]) {
    // The edges that start at corner i are `edges[from[i]..from[i + 1]]`; edge t * 3 + k leaves corner k of triangle t.
    let mut from = vec![0u32; pos.len() + 1];
    for &i in idx.iter() {
        from[i as usize + 1] += 1;
    }
    let mut fans: Vec<u32> = from[1..].to_vec();
    for i in 0..pos.len() {
        from[i + 1] += from[i];
    }
    let (mut next, mut edges) = (from.clone(), vec![0u32; idx.len()]);
    for (e, &i) in idx.iter().enumerate() {
        edges[next[i as usize] as usize] = e as u32;
        next[i as usize] += 1;
    }
    let mut fresh = vec![true; idx.len() / 3];
    for t in 0..idx.len() / 3 {
        for k in 0..3 {
            let [a, b, c] = [0, 1, 2].map(|i| idx[t * 3 + (k + i) % 3]);
            if fans[a as usize] < 5 || fans[b as usize] < 5 {
                continue;
            }
            // The triangle beyond this edge has it the other way round.
            let turn = |e: usize, by: usize| e / 3 * 3 + (e + by) % 3;
            let mut beyond = edges[from[b as usize] as usize..from[b as usize + 1] as usize].iter().map(|e| *e as usize);
            let Some(e) = beyond.find(|&e| e < t * 3 && fresh[e / 3] && idx[turn(e, 1)] == a) else { continue };
            let (o, d) = (e / 3, idx[turn(e, 2)]);
            let [pa, pb, pc, pd] = [a, b, c, d].map(|i| pos[i as usize]);
            // Only where it is worth it: an even grid shades more smoothly than a mixed one. No two right angles are.
            if (pa - pc).dot(pb - pc) >= 0.0 && (pa - pd).dot(pb - pd) >= 0.0 {
                continue;
            }
            let wide = |p: Vec3| (pa - p).normalize_or_zero().dot((pb - p).normalize_or_zero()).clamp(-1.0, 1.0).acos();
            if wide(pc) + wide(pd) < std::f32::consts::PI + 0.6 {
                continue;
            }
            let (m, n) = ((pd - pa).cross(pc - pa).normalize_or_zero(), (pb - pd).cross(pc - pd).normalize_or_zero());
            let was = ((pb - pa).cross(pc - pa) + (pa - pb).cross(pd - pb)).normalize_or_zero();
            if m.dot(was) < 0.5 || n.dot(was) < 0.5 {
                continue;
            }
            idx[t * 3..t * 3 + 3].copy_from_slice(&[a, d, c]);
            idx[o * 3..o * 3 + 3].copy_from_slice(&[d, b, c]);
            (fresh[t], fresh[o]) = (false, false);
            fans[a as usize] -= 1;
            fans[b as usize] -= 1;
            fans[c as usize] += 1;
            fans[d as usize] += 1;
            break;
        }
    }
}

/// Evens the triangles out while their corners stay on the surface. Where the surface bends sharply (rims, tips)
/// they are drawn closer together, so that no outline shows its corners.
/// `draw`: how strongly a place draws them on top of that (1 is as everywhere).
fn settle(f: &Field, draw: &dyn Fn(Vec3) -> f32, mut pos: Vec<Vec3>, mut idx: Vec<u32>, relax: usize) -> Mesh {
    /// Bent tighter than this radius, a surface gets more than its share.
    const BEND: f32 = 0.22;
    // Onto the surface, and which way it faces there.
    let drop = |p: Vec3, (g, d): (Vec3, f32)| {
        let n = g.normalize_or_zero();
        (p - n * d, n)
    };
    let mut out: Vec<Vec3> = pos.iter().map(|p| f.slope(*p).0.normalize_or_zero()).collect();
    // Corners keep some of their speed: that carries them to a far tip in a few rounds instead of hundreds.
    let mut speed = vec![Vec3::ZERO; pos.len()];
    for round in 0..relax {
        if round % 2 == 0 {
            swap(&pos, &mut idx);
        }
        // Every corner is drawn to its neighbours: each is at the far end of an edge of one triangle.
        let mut pull = vec![(Vec3::ZERO, 0.0f32); pos.len()];
        let want: Vec<f32> = pos.iter().map(|p| draw(*p)).collect();
        for t in idx.chunks_exact(3) {
            for k in 0..3 {
                let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
                let e = pos[j] - pos[i];
                let w = (e.length_squared() + BEND * BEND * (out[j] - out[i]).length_squared()) * want[j];
                pull[i].0 += e * w;
                pull[i].1 += w;
            }
        }
        for i in 0..pos.len() {
            let v = speed[i] * 0.72 + pull[i].0 / pull[i].1.max(1e-12) * 0.5;
            speed[i] = v - out[i] * v.dot(out[i]);
            let p = pos[i] + speed[i];
            let (p, _) = drop(p, f.slope(p));
            (pos[i], out[i]) = drop(p, f.slope(p));
        }
    }
    // What is remembered is a little off: the last steps are taken on the shape itself.
    for p in &mut pos {
        for _ in 0..2 {
            (*p, _) = drop(*p, slope(f.shape, *p));
        }
    }
    swap(&pos, &mut idx);
    swap(&pos, &mut idx);
    Mesh::new(pos, idx)
}

/// A lattice for a mesh that is to be pulled onto a shape: about as fine as its triangles, which cannot show more.
fn around<'a>(f: &'a dyn Fn(Vec3) -> f32, pos: &[Vec3], idx: &[u32]) -> Field<'a> {
    let long: f32 = idx.chunks_exact(3).map(|t| pos[t[0] as usize].distance(pos[t[1] as usize])).sum();
    let step = long / (idx.len() / 3) as f32;
    Field::new(f, pos, step * 2.0, step)
}

/// Wraps a round grid around the outside of `f`, seen from `center`; then evens the triangles out.
pub fn wrap(f: &dyn Fn(Vec3) -> f32, center: Vec3, scale: Vec3, n: usize, relax: usize) -> Mesh {
    let (dirs, idx) = round_grid(n);
    let pos: Vec<Vec3> = dirs.iter().map(|d| cast(f, center, (*d * scale).normalize())).collect();
    settle(&around(f, &pos, &idx), &|_| 1.0, pos, idx, relax)
}

/// A limb that the center of a body cannot see, like a tail that turns up.
#[derive(Clone, Copy)]
pub struct Limb {
    /// Where it grows, and from there to near its tip.
    pub root: Vec3,
    pub out: Vec3,
    /// How far around the root the body is drawn out.
    pub reach: f32,
}

/// Like `wrap`, for a body with a limb: the grid is wrapped around the `bare` body, closer where the limb grows,
/// drawn out along it, and settled onto the whole shape `f`. So the limb grows out of the skin without a seam or a fold.
pub fn wrap_limb(f: &dyn Fn(Vec3) -> f32, bare: &dyn Fn(Vec3) -> f32, limb: Limb, center: Vec3, scale: Vec3, n: usize, relax: usize) -> Mesh {
    let (dirs, idx) = round_grid(n);
    let axis = (limb.root - center).normalize();
    let wide = 2.2 * limb.reach / (limb.root - center).length();
    let mut pos: Vec<Vec3> = dirs
        .iter()
        .map(|d| {
            let d = (*d * scale).normalize();
            let a = d.dot(axis).clamp(-1.0, 1.0).acos();
            let side = (d - axis * d.dot(axis)).normalize_or_zero();
            let (s, c) = (a * (1.0 - 0.62 * (-(a / wide).powi(2)).exp())).sin_cos();
            let p = cast(bare, center, (axis * c + side * s).normalize());
            let k = (p - limb.root).length_squared() / (limb.reach * limb.reach);
            p + limb.out * (-k * 1.4).exp()
        })
        .collect();
    let field = around(f, &pos, &idx);
    for p in &mut pos {
        *p = sink(&|p| field.slope(p), *p);
    }
    let tip = limb.root + limb.out;
    settle(&field, &|p| 1.0 + 3.0 * (-(p - tip).length_squared() / (limb.reach * limb.reach)).exp(), pos, idx, relax)
}

/// The spot of a shape's surface nearest to one that is close to it.
pub fn cling(f: &dyn Fn(Vec3) -> f32, p: Vec3) -> Vec3 {
    sink(&|p| slope(f, p), p)
}

fn sink(slope: &dyn Fn(Vec3) -> (Vec3, f32), mut p: Vec3) -> Vec3 {
    for _ in 0..8 {
        let (g, d) = slope(p);
        p -= g.normalize_or_zero() * d * 0.8;
        if d.abs() < 1e-4 {
            break;
        }
    }
    p
}

/// A soft finger along a curved line of points, each with its thickness: open at the root (which hides in a body),
/// round at the tip.
pub fn finger(line: &[(Vec3, f32)], rings: usize, sides: usize) -> Mesh {
    let last = line.len() - 1;
    let at = |t: f32| {
        let i = (t as usize).min(last - 1);
        let t = t - i as f32;
        let q = |k: isize| line[k.clamp(0, last as isize) as usize];
        let (a, b, c, d) = (q(i as isize - 1), q(i as isize), q(i as isize + 1), q(i as isize + 2));
        let w = [-t * (1.0 - t) * (1.0 - t), 2.0 - 5.0 * t * t + 3.0 * t * t * t, t * (1.0 + 4.0 * t - 3.0 * t * t), -t * t * (1.0 - t)].map(|x| x * 0.5);
        (a.0 * w[0] + b.0 * w[1] + c.0 * w[2] + d.0 * w[3], a.1 * w[0] + b.1 * w[1] + c.1 * w[2] + d.1 * w[3])
    };
    // Even steps over its skin, not from point to point: as it widens or bends, the way along its outside is longer.
    const FINE: usize = 96;
    let fine: Vec<(Vec3, f32)> = (0..=FINE).map(|i| at(i as f32 / FINE as f32 * last as f32)).collect();
    let mut way = vec![0.0f32];
    let dir = |i: usize| (fine[i + 1].0 - fine[i].0).normalize_or_zero();
    for i in 0..FINE {
        let ((a, r), (b, q)) = (fine[i], fine[i + 1]);
        way.push(way[i] + a.distance(b).hypot(q - r) + (dir(i) - dir(i.max(1) - 1)).length() * r);
    }
    let (long, tip) = (way[FINE], fine[FINE].1);
    let spot = |s: f32| {
        let i = way.partition_point(|w| *w < s).clamp(1, FINE);
        let t = ((s - way[i - 1]) / (way[i] - way[i - 1]).max(1e-6)).clamp(0.0, 1.0);
        (fine[i - 1].0.lerp(fine[i].0, t), fine[i - 1].1 + (fine[i].1 - fine[i - 1].1) * t)
    };
    const DOME: usize = 3;
    let (mut pos, mut idx) = (Vec::new(), Vec::new());
    let mut side = Vec3::X;
    for i in 0..rings + DOME {
        // The last rings close like the end of a ball.
        let (s, thin) = if i < rings {
            ((long - tip) * i as f32 / (rings - 1) as f32, 1.0)
        } else {
            let a = (i + 1 - rings) as f32 / (DOME + 1) as f32 * std::f32::consts::FRAC_PI_2;
            (long - tip + tip * a.sin(), a.cos())
        };
        let (c, r) = spot(s);
        let along = (spot((s + 0.004).min(long)).0 - spot((s - 0.004).max(0.0)).0).normalize_or(Vec3::Y);
        side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
        let up = along.cross(side);
        for k in 0..sides {
            let (y, x) = (k as f32 / sides as f32 * std::f32::consts::TAU).sin_cos();
            pos.push(c + (side * x + up * y) * r * thin);
        }
    }
    let s = sides as u32;
    let all = (rings + DOME) as u32;
    for i in 0..all - 1 {
        for k in 0..s {
            let (a, b) = (i * s + k, i * s + (k + 1) % s);
            idx.extend([a, b, b + s, a, b + s, a + s]);
        }
    }
    pos.push(fine[FINE].0);
    for k in 0..s {
        idx.extend([(all - 1) * s + k, (all - 1) * s + (k + 1) % s, all * s]);
    }
    Mesh::new(pos, idx)
}

/// Evens out a value that every corner of a mesh has: takes the grain out of a baked shade.
pub fn blur(m: &Mesh, v: &mut [f32], rounds: usize) {
    for _ in 0..rounds {
        // Every edge is met twice, once from either side: that weighs all neighbours of a corner the same.
        let mut near = vec![(0.0, 0.0); v.len()];
        for t in m.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| t[k] as usize);
            for (i, j, k) in [(a, b, c), (b, c, a), (c, a, b)] {
                near[i].0 += v[j] + v[k];
                near[i].1 += 2.0;
            }
        }
        for (v, (sum, n)) in v.iter_mut().zip(near) {
            *v = 0.4 * *v + 0.6 * sum / f32::max(n, 1.0);
        }
    }
}

/// How much of the sky a surface point sees, 0 to 1, read from the distances above it.
pub fn occlusion(f: &dyn Fn(Vec3) -> f32, p: Vec3, n: Vec3, reach: f32) -> f32 {
    occlusions(&|p| [f(p)], p, n, reach)[0]
}

/// The same for several shapes at once.
pub fn occlusions<const N: usize>(f: &dyn Fn(Vec3) -> [f32; N], p: Vec3, n: Vec3, reach: f32) -> [f32; N] {
    let up = if n.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let t = n.cross(up).normalize();
    let b = n.cross(t);
    let rays = [Vec2::ZERO, Vec2::new(0.8, 0.0), Vec2::new(-0.8, 0.0), Vec2::new(0.0, 0.8), Vec2::new(0.0, -0.8),
                Vec2::new(0.55, 0.55), Vec2::new(-0.55, 0.55), Vec2::new(0.55, -0.55), Vec2::new(-0.55, -0.55)];
    let steps: [f32; 6] = std::array::from_fn(|i| reach * ((i + 1) as f32 / 6.0).powf(1.5));
    let (mut open, mut sum) = ([0.0; N], 0.0);
    for r in rays {
        let d = (n + t * r.x + b * r.y).normalize();
        let w = d.dot(n);
        let mut o = [1.0f32; N];
        for h in steps {
            for (o, f) in o.iter_mut().zip(f(p + n * 0.01 + d * h)) {
                *o = o.min((f / (h * 0.62)).clamp(0.0, 1.0));
            }
        }
        for (open, o) in open.iter_mut().zip(o) {
            *open += o * w;
        }
        sum += w;
    }
    open.map(|o| o / sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look;
    type Shape = fn(Vec3) -> f32;

    /// The skin, both halves of the beak, a wing and a foot: as the duck has them.
    fn parts() -> [(Shape, Mesh); 5] {
        [(look::skin as Shape, 0), (look::beak_top, 1), (look::beak_low, 2), (look::wing, 3), (look::foot, 5)].map(|(f, k)| {
            let g = &look::GRIDS[k];
            (f, if k == 0 {
                wrap_limb(&f, &look::bare, look::TAIL_LIMB, g.center, g.stretch, g.cells, g.relax)
            } else {
                wrap(&f, g.center, g.stretch, g.cells, g.relax)
            })
        })
    }

    #[test]
    fn meshes_lie_on_their_shapes() {
        for (f, m) in parts() {
            let long: f32 = m.idx.chunks_exact(3).map(|t| m.pos[t[0] as usize].distance(m.pos[t[1] as usize])).sum::<f32>() / (m.idx.len() / 3) as f32;
            for (p, n) in m.pos.iter().zip(&m.nrm) {
                assert!(f(*p).abs() < 3e-4, "a corner at {p} is off by {}", f(*p));
                assert!(gradient(&f, *p).dot(*n) > 0.6, "at {p} it faces {n}");
            }
            // The middles of the sides hang through by as much as a bent surface must, and no more.
            let sag: f32 = m.idx.chunks_exact(3).map(|t| f((m.pos[t[0] as usize] + m.pos[t[1] as usize]) * 0.5).abs()).sum::<f32>() / (m.idx.len() / 3) as f32;
            assert!(sag < long * 0.03, "{sag} with sides of {long}");
        }
    }

    /// Every side has a triangle on either side of it, whatever was swapped.
    #[test]
    fn meshes_stay_closed() {
        for (_, m) in parts() {
            let mut sides: Vec<(u32, u32)> = m.idx.chunks_exact(3).flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).collect();
            let mut other: Vec<(u32, u32)> = sides.iter().map(|(a, b)| (*b, *a)).collect();
            sides.sort_unstable();
            other.sort_unstable();
            assert_eq!(sides, other);
            sides.dedup();
            assert_eq!(sides.len(), m.idx.len());
        }
    }

    #[test]
    fn a_remembered_shape_is_the_shape() {
        for (f, m) in parts() {
            let field = around(&f, &m.pos, &m.idx);
            let step = 1.0 / field.fine;
            let (mut sum, mut worst, mut turned) = (0.0, 0.0f32, 0.0);
            for (i, p) in m.pos.iter().enumerate() {
                let p = *p + m.nrm[i] * step * ((i % 5) as f32 * 0.25 - 0.5);
                let (g, d) = field.slope(p);
                let off = (d - f(p)).abs() / step;
                (sum, worst, turned) = (sum + off, worst.max(off), turned + 1.0 - g.normalize_or_zero().dot(gradient(&f, p)));
            }
            let n = m.pos.len() as f32;
            assert!(sum / n < 0.03 && worst < 0.5 && turned / n < 0.03, "{} {worst} {}", sum / n, turned / n);
            // Beyond the lattice it asks the shape itself.
            assert!((field.slope(Vec3::splat(5.0)).1 - f(Vec3::splat(5.0))).abs() < 1e-3);
        }
    }
}
