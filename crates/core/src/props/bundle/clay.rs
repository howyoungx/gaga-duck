//! Tools for kneading small props, beside `Mesh::carve` and `Mesh::tube`: things from the potter's wheel, blades, flat
//! biscuits, folded paper; and the light of a lamp that falls on them.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::shape::{gradient, occlusion};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Turned on a potter's wheel: `outline` holds (radius, height) from the bottom up its outer side; `n` corners around.
#[inline(never)]
pub fn turned(outline: &[(f32, f32)], n: usize, colour: &dyn Fn(Vec3) -> Vec3) -> Mesh {
    let (mut pos, mut idx) = (Vec::new(), Vec::new());
    for &(r, y) in outline {
        for i in 0..n {
            let (s, c) = (i as f32 / n as f32 * TAU).sin_cos();
            pos.push(Vec3::new(r * c, y, r * s));
        }
    }
    let n = n as u32;
    for j in 0..outline.len() as u32 - 1 {
        for i in 0..n {
            let (a, b) = (j * n + i, j * n + (i + 1) % n);
            if outline[j as usize].0 > 0.0 {
                idx.extend([a, a + n, b]);
            }
            if outline[j as usize + 1].0 > 0.0 {
                idx.extend([a + n, b + n, b]);
            }
        }
    }
    let mut m = Mesh::new(pos, idx);
    // All corners of a pole look the same way.
    for (j, &(r, _)) in outline.iter().enumerate() {
        if r <= 0.0 {
            let ring = j * n as usize..(j + 1) * n as usize;
            let up = m.nrm[ring.clone()].iter().map(|v| v.y).sum::<f32>().signum();
            m.nrm[ring].fill(Vec3::Y * up);
        }
    }
    for (c, p) in m.col.iter_mut().zip(&m.pos) {
        *c = colour(*p);
    }
    m
}

/// Rolled between the palms: thick as `radius` says, and round at both ends like a ball. `line` is what runs through its
/// middle; the ends go beyond it by as much as it is thick there. `radius` and `colour`: along it, 0 to 1.
#[inline(never)]
pub fn roll(line: &[Vec3], radius: &dyn Fn(f32) -> f32, sides: usize, colour: &dyn Fn(f32) -> Vec3) -> Mesh {
    // One copy of this is enough: as in `Mesh::tube`.
    let (radius, colour) = std::hint::black_box((radius, colour));
    let (last, dome) = (line.len() - 1, sides.div_ceil(4));
    let (mut pos, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    let mut side = Vec3::X;
    let (n, rings) = (sides as u32, (line.len() + 2 * (dome - 1)) as u32);
    for j in 0..rings as usize {
        // The rings before the first point and after the last one get smaller, as those of a ball do.
        let i = (j + 1).saturating_sub(dome).min(last);
        let up = (j + 1).min(dome) as f32 - (rings as usize - j).min(dome) as f32;
        let (s, c) = (up / dome as f32 * FRAC_PI_2).sin_cos();
        let t = i as f32 / last as f32;
        let along = (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize_or(Vec3::Y);
        side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
        let (r, over) = (radius(t), along.cross(side));
        for k in 0..sides {
            let (y, x) = (k as f32 / sides as f32 * TAU).sin_cos();
            pos.push(line[i] + along * (s * r) + (side * x + over * y) * (c * r));
            col.push(colour(t));
        }
    }
    for j in 0..rings - 1 {
        for k in 0..n {
            let (a, b) = (j * n + k, j * n + (k + 1) % n);
            idx.extend([a, b, b + n, a, b + n, a + n]);
        }
    }
    for (i, near, ring) in [(0, 1, 0), (last, last - 1, (rings - 1) * n)] {
        let c = pos.len() as u32;
        let t = i as f32 / last as f32;
        pos.push(line[i] + (line[i] - line[near]).normalize_or(Vec3::Y) * radius(t));
        col.push(colour(t));
        for k in 0..n {
            let (a, b) = (ring + k, ring + (k + 1) % n);
            idx.extend(if i > 0 { [a, b, c] } else { [b, a, c] });
        }
    }
    let mut m = Mesh::new(pos, idx);
    m.col = col;
    m
}

/// The rows of something flat and long that has round ends: how far along it they are (0 to 1), and half its width there.
/// `ends`: so much of its length each end takes to become round, in `round` steps; `n` steps between them.
#[inline(never)]
pub fn rows(n: usize, round: usize, [foot, tip]: [f32; 2], wide: &dyn Fn(f32) -> f32) -> Vec<(f32, f32)> {
    let mut o = Vec::new();
    for i in 0..=n + 2 * round {
        let turn = |k: usize| (k as f32 / round as f32 * FRAC_PI_2).sin_cos();
        let (t, k) = if i < round {
            let (s, c) = turn(i);
            (foot * (1.0 - c), s)
        } else if i > n + round {
            let (s, c) = turn(n + 2 * round - i);
            (1.0 - tip * (1.0 - c), s)
        } else {
            (lerp(foot, 1.0 - tip, (i - round) as f32 / n as f32), 1.0)
        };
        o.push((t, wide(t) * k));
    }
    o
}

/// At a spot of a blade: where its middle is, which way is right, and out of its broad side.
fn ridge(way: &dyn Fn(f32) -> Vec3, face: &dyn Fn(f32) -> Vec3, t: f32) -> [Vec3; 3] {
    let along = (way((t + 0.02).min(1.0)) - way((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
    let side = along.cross(face(t)).normalize_or(Vec3::X);
    [way(t), side, side.cross(along)]
}

/// A blade of grass, a leaf, a ribbon along `way`. Its broad side looks towards `face`, `rows` tell how wide it is, and
/// `thick` is half its thickness. `colour(t, across)`: along it 0 to 1; across it -1, 0, 1 (and 2: the middle of its back).
#[inline(never)]
pub fn blade(rows: &[(f32, f32)], way: &dyn Fn(f32) -> Vec3, face: &dyn Fn(f32) -> Vec3, thick: f32, colour: &dyn Fn(f32, f32) -> Vec3) -> Mesh {
    let (mut pos, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for &(t, w) in rows {
        let [mid, side, out] = ridge(way, face, t);
        let h = thick * (w / thick.max(1e-4)).min(1.0);
        for (q, k) in [(-side * w, -1.0), (out * h, 0.0), (side * w, 1.0), (-out * h, 2.0)] {
            pos.push(mid + q);
            col.push(colour(t, k));
        }
    }
    for i in 0..rows.len() as u32 - 1 {
        for k in 0..4 {
            let (a, b) = (i * 4 + k, i * 4 + (k + 1) % 4);
            idx.extend([a, b, b + 4, a, b + 4, a + 4]);
        }
    }
    let mut m = Mesh::new(pos, idx);
    m.col = col;
    m
}

/// The edge of such a blade, for the line around it: up its left side, and down its right one.
#[inline(never)]
pub fn edge(rows: &[(f32, f32)], way: &dyn Fn(f32) -> Vec3, face: &dyn Fn(f32) -> Vec3) -> Vec<[Vec3; 2]> {
    let at = |&(t, w): &(f32, f32), s: f32| {
        let [mid, side, _] = ridge(way, face, t);
        [mid + side * (w * s), way(lerp(t, 0.5, 0.1))]
    };
    // (Where it comes to a point, one place is enough.)
    rows.iter().map(|r| at(r, -1.0)).chain(rows.iter().rev().filter(|r| r.1 > 1e-4).map(|r| at(r, 1.0))).collect()
}

/// A flat thing with a soft rim, like a biscuit: `rim` is its outline from the front (+z), counterclockwise, every bit of
/// it in sight of `mid`. `steps`: from the middle outwards, how far (0 to 1) and how thick it is there (half of it);
/// the last one is the rim itself. `colour(place, front)`.
#[inline(never)]
pub fn biscuit(rim: &[Vec2], mid: Vec2, steps: &[(f32, f32)], colour: &dyn Fn(Vec2, bool) -> Vec3) -> Mesh {
    let n = rim.len() as u32;
    let (mut pos, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    let mut ring = |k: f32, z: f32, front: bool| {
        for q in rim {
            let p = mid + (*q - mid) * k;
            pos.push(p.extend(z));
            col.push(colour(p, front));
        }
    };
    let (edge, inner) = steps.split_last().expect("a biscuit has a rim");
    for s in inner.iter().filter(|s| s.0 > 0.0) {
        ring(s.0, s.1, true);
    }
    ring(edge.0, edge.1.max(0.0) * 0.5, true);
    ring(edge.0, -edge.1.max(0.0) * 0.5, false);
    for s in inner.iter().rev().filter(|s| s.0 > 0.0) {
        ring(s.0, -s.1, false);
    }
    let rings = pos.len() as u32 / n;
    for j in 0..rings - 1 {
        for i in 0..n {
            let (a, b) = (j * n + i, j * n + (i + 1) % n);
            idx.extend([a, a + n, b, a + n, b + n, b]);
        }
    }
    // The middle of its front and of its back.
    let h = steps[0].1;
    for (z, front, j) in [(h, true, 0), (-h, false, rings - 1)] {
        let c = pos.len() as u32;
        pos.push(mid.extend(z));
        col.push(colour(mid, front));
        for i in 0..n {
            let (a, b) = (j * n + i, j * n + (i + 1) % n);
            idx.extend(if front { [c, a, b] } else { [c, b, a] });
        }
    }
    let mut m = Mesh::new(pos, idx);
    m.col = col;
    m
}

/// A feather along `way` (its foot is at 0, its tip at 1), its broad side to `face`: the vane and the quill in it, and the
/// line around them. The barbs slant towards the tip; in one place on either side they have come apart.
#[inline(never)]
pub fn feather(way: &dyn Fn(f32) -> Vec3, face: Vec3, wide: &dyn Fn(f32) -> f32, colour: &dyn Fn(f32) -> Vec3) -> ([Mesh; 2], Line) {
    /// Where they have come apart, on the left and on the right.
    const APART: [f32; 2] = [0.62, 0.40];
    /// Across it from one edge to the other.
    const ACROSS: [f32; 5] = [-1.0, -0.55, 0.0, 0.55, 1.0];
    const FOOT: f32 = 0.12;
    let (way, wide, colour) = std::hint::black_box((way, wide, colour));
    let long = way(0.0).distance(way(1.0));
    let mut at: Vec<f32> = rows(24, 3, [0.10, 0.08], &|_| 1.0).iter().map(|r| lerp(FOOT, 1.0, r.0)).collect();
    for t in APART.iter().flat_map(|t| [-0.035, -0.022, -0.011, 0.0, 0.011, 0.022, 0.035].map(|d| t + d)) {
        at.insert(at.partition_point(|u| *u < t), t);
    }
    let spot = |t: f32, x: f32| {
        let part = (t - FOOT) / (1.0 - FOOT);
        let ends = [part / 0.10, (1.0 - part) / 0.08].iter().fold(1.0, |k, q| k * (1.0 - (1.0 - q.clamp(0.0, 1.0)).powi(2)).sqrt());
        let apart = 1.0 - 0.38 * (-((t - APART[(x > 0.0) as usize]) / 0.017).powi(2)).exp();
        let w = wide(t) * ends * apart * x;
        // (Less so at the tip: that is round.)
        let slant = 0.55 * smooth(1.0, 0.75, part);
        let [mid, side, out] = ridge(way, &|_| face, (t + slant * w.abs() / long).min(1.0));
        // Both halves of it fall off a little, like a roof.
        [mid + side * w - out * (0.22 * w.abs()), side, out]
    };
    let (mut vane, n) = (Mesh::default(), ACROSS.len() as u32);
    for back in [false, true] {
        let first = vane.pos.len() as u32;
        for (j, &t) in at.iter().enumerate() {
            for (i, &x) in ACROSS.iter().enumerate() {
                let [p, side, out] = spot(t, x);
                let out = if back { -out } else { out };
                vane.pos.push(p + out * (0.007 * (1.0 - x * x)));
                vane.nrm.push((out + side * (0.55 * x)).normalize());
                vane.col.push(colour(t) * (1.03 - 0.07 * x * x));
                if i > 0 && j > 0 {
                    let b = first + j as u32 * n + i as u32;
                    let (a, d, c) = (b - 1, b - n, b - n - 1);
                    vane.idx.extend(if back { [a, c, b, b, c, d] } else { [a, b, c, b, d, c] });
                }
            }
        }
    }
    let quill = |to: f32| roll(&curve(6, &|t| way(lerp(0.03, to, t)) + face.normalize() * 0.004), &|t| lerp(0.0085, 0.0038, t * to), 6, &|_| hex(0xFFF6E2));
    // Up its left side and down its right one: both have the same foot and the same tip.
    let around: Vec<(f32, f32)> = at.iter().map(|t| (*t, -1.0)).chain(at[1..at.len() - 1].iter().rev().map(|t| (*t, 1.0))).collect();
    let rim = around.iter().map(|&(t, x)| [spot(t, x)[0], spot(lerp(t, 0.5, 0.2), 0.0)[0]]);
    // Where the quill lies on the vane, it needs no line of its own.
    let mut line = Line::around(&[&quill(FOOT + 0.02)]).along(rim, Vec3::ONE);
    for (tone, (t, _)) in line.tones.iter_mut().zip(&around) {
        *tone = colour(0.15).lerp(colour(0.6), smooth(0.15, 0.45, *t));
    }
    ([vane, quill(0.88)], line)
}

/// A polygon without its corners: each of its sides loses `cut` at both ends (nearly half of it at most), and a soft bend of
/// `steps` pieces takes over there. What stays straight has no piece longer than `long`. A corner that is named twice stays
/// as it is.
#[inline(never)]
pub fn rounded(corners: &[(f32, f32)], cut: f32, steps: usize, long: f32) -> Vec<Vec2> {
    let n = corners.len();
    let at = |i: usize| Vec2::from(corners[i % n]);
    let near = |i: usize, j: usize| at(i).lerp(at(j), (cut / at(i).distance(at(j))).min(0.49));
    let mut o = Vec::new();
    for i in 0..n {
        let (from, p, to, next) = (near(i, i + n - 1), at(i), near(i, i + 1), near(i + 1, i));
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            o.push(from.lerp(p, t).lerp(p.lerp(to, t), t));
        }
        let parts = (to.distance(next) / long).ceil().max(1.0) as usize;
        o.extend((1..parts).map(|k| to.lerp(next, k as f32 / parts as f32)));
    }
    // One place of each: between two that are nearly the same, light would come through.
    o.dedup_by(|a, b| a.distance(*b) < 1e-5);
    o
}

/// The line around a biscuit, or around anything flat that faces +z.
pub fn outline(rim: &[Vec2], mid: Vec2, tone: Vec3) -> Line {
    Line::default().along(rim.iter().map(|p| [p.extend(0.0), mid.extend(0.0)]), tone)
}

/// The rim of a rounded box, for `biscuit`; `round` corners between the straight sides.
#[inline(never)]
pub fn frame(half: Vec2, r: f32, round: usize) -> Vec<Vec2> {
    let mut o = Vec::new();
    for (q, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate() {
        for k in 0..=round {
            let (s, c) = ((q as f32 + k as f32 / round as f32) * TAU / 4.0).sin_cos();
            o.push(Vec2::new(sx * (half.x - r), sy * (half.y - r)) + Vec2::new(c, s) * r);
        }
    }
    o
}

/// Moves a finished piece to its place in a bigger one.
#[inline(never)]
pub fn moved(mut m: Mesh, to: &Affine3A) -> Mesh {
    for p in &mut m.pos {
        *p = to.transform_point3(*p);
    }
    for n in &mut m.nrm {
        *n = to.transform_vector3(*n).normalize_or_zero();
    }
    m
}

/// `n` pieces that are painted alike, as one.
#[inline(never)]
pub fn pieces(n: usize, make: &dyn Fn(usize) -> Mesh) -> Mesh {
    let mut all = Mesh::default();
    for i in 0..n {
        all.append(&make(i));
    }
    all
}

/// `n` steps along a curve, from its beginning (0) to its end (1).
#[inline(never)]
pub fn curve(n: usize, at: &dyn Fn(f32) -> Vec3) -> Vec<Vec3> {
    (0..=n).map(|i| at(i as f32 / n as f32)).collect()
}

/// Something flat: its corners, counterclockwise as we look at it. Its smallest corner is cut off first, then the smallest
/// of what is left, and so on. So there are no long splinters: from picture to picture they would lie now before, now
/// behind what they are printed on.
#[inline(never)]
pub fn flat(rim: Vec<Vec3>, tone: Vec3) -> Mesh {
    let out = (0..rim.len()).map(|i| rim[i].cross(rim[(i + 1) % rim.len()])).sum::<Vec3>().normalize_or(Vec3::Z);
    let (mut left, mut idx): (Vec<u32>, Vec<u32>) = ((0..rim.len() as u32).collect(), Vec::new());
    while left.len() > 2 {
        let n = left.len();
        let corner = |i: usize| [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
        // Those that point inwards wait until enough around them is gone.
        let size = |i: usize| {
            let [a, b, c] = corner(i).map(|k| rim[k as usize]);
            let size = (b - a).cross(c - b).dot(out);
            if size < 0.0 { f32::MAX } else { size }
        };
        let i = (0..n).min_by(|a, b| size(*a).total_cmp(&size(*b))).unwrap_or(0);
        idx.extend(corner(i));
        left.remove(i);
    }
    let mut m = Mesh::new(rim, idx);
    m.nrm.fill(out);
    m.col.fill(tone);
    m
}

/// Darkens the corners where little light gets in, `f` being the shape of everything around (the ground, too).
#[inline(never)]
pub fn shade(m: &mut Mesh, f: &dyn Fn(Vec3) -> f32, reach: f32) {
    for i in 0..m.pos.len() {
        m.col[i] = shaded(m.col[i], occlusion(f, m.pos[i], m.nrm[i], reach).max(0.2));
    }
}

/// How far out the skin of a shape is, seen from `mid` along `d`.
#[inline(never)]
fn skin(f: &dyn Fn(Vec3) -> f32, mid: Vec3, d: Vec3) -> Vec3 {
    let mut t = 1.0;
    for _ in 0..60 {
        t -= f(mid + d * t) * 0.8;
    }
    mid + d * t
}

/// Round dots printed on a shape, about `n` of them spread over it, none higher than `top` (1: straight up from `mid`).
#[inline(never)]
pub fn dots(f: &dyn Fn(Vec3) -> f32, mid: Vec3, n: usize, r: f32, top: f32, tone: Vec3) -> Mesh {
    // Large ones need more of them to look round.
    let corners = (80.0 * r.sqrt()).ceil() as u32;
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        // Points of a sunflower, wound around a ball.
        let y = 1.0 - (2 * i + 1) as f32 / n as f32;
        if y > top {
            continue;
        }
        let (s, c) = (i as f32 * 2.399_963).sin_cos();
        let d = Vec3::new(c * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt());
        let at = skin(f, mid, d);
        let out = gradient(f, at);
        let side = out.cross(if out.y.abs() < 0.9 { Vec3::Y } else { Vec3::X }).normalize();
        let up = side.cross(out);
        let first = pos.len() as u32;
        for k in 0..=corners {
            let (s, c) = (k as f32 / corners as f32 * TAU).sin_cos();
            let q = if k == corners { at } else { at + (side * c + up * s) * r };
            let q = skin(f, mid, (q - mid).normalize());
            let n = gradient(f, q);
            pos.push(q + n * 0.0035);
            nrm.push(n);
        }
        for k in 0..corners {
            idx.extend([first + corners, first + (k + 1) % corners, first + k]);
        }
    }
    let col = vec![tone; pos.len()];
    Mesh { pos, nrm, col, uv: Vec::new(), idx }
}

/// A stripe drawn onto a shape along `line`, which may float off it: it is seen from `mid`. `half(t)`: half its width.
#[inline(never)]
pub fn stripe(f: &dyn Fn(Vec3) -> f32, mid: Vec3, line: &[Vec3], half: &dyn Fn(f32) -> f32, tone: Vec3) -> Mesh {
    let on = |p: Vec3| skin(f, mid, (p - mid).normalize());
    let last = line.len() - 1;
    let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=last {
        let at = on(line[i]);
        let side = gradient(f, at).cross(line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize();
        let row = [-1.0, 0.0, 1.0].map(|k| on(at + side * half(i as f32 / last as f32) * k));
        // A wide one is lifted by as much as the shape bulges between its edge and its middle.
        let between = (row[0] + row[1]) * 0.5;
        let lift = 0.003 + on(between).distance(between);
        for q in row {
            let out = gradient(f, q);
            pos.push(q + out * lift);
            nrm.push(out);
        }
        if i > 0 {
            for a in [3 * i as u32 - 3, 3 * i as u32 - 2] {
                idx.extend([a, a + 3, a + 1, a + 1, a + 3, a + 4]);
            }
        }
    }
    let col = vec![tone; pos.len()];
    Mesh { pos, nrm, col, uv: Vec::new(), idx }
}

/// A flat straw from `a` to `b` that is shaded as if it was round; seen only from where `out` points.
#[inline(never)]
pub fn stalk(a: Vec3, b: Vec3, out: Vec3, half: f32, tone: Vec3) -> Mesh {
    let side = out.cross(b - a).normalize_or(Vec3::X);
    let nrm = [(out - side * 0.8).normalize(), (out + side * 0.8).normalize()];
    Mesh {
        pos: vec![a - side * half, a + side * half, b - side * half, b + side * half],
        nrm: vec![nrm[0], nrm[1], nrm[0], nrm[1]],
        col: vec![tone; 4], uv: Vec::new(), idx: vec![0, 2, 1, 1, 2, 3],
    }
}

/// A single hair: one triangle, seen from both sides, that looks as round as what it grows on. `tones`: root and tip.
#[inline(never)]
pub fn hair(root: Vec3, tip: Vec3, out: Vec3, half: f32, tones: [Vec3; 2]) -> Mesh {
    let side = (tip - root).cross(out).normalize_or(Vec3::X) * half;
    Mesh { pos: vec![root - side, root + side, tip], nrm: vec![out; 3], col: vec![tones[0], tones[0], tones[1]], uv: Vec::new(), idx: vec![0, 1, 2, 0, 2, 1] }
}

/// The print of its foot, flat, toes up (+y), facing +z; `r`: from its middle to the tips of the toes.
pub fn foot(r: f32, tone: Vec3) -> Mesh {
    flat(rounded(&super::PRINT, 0.16, 3, 1.0).iter().map(|q| q.extend(0.0) * r).collect(), tone)
}

/// A piece, and the line around it.
pub type Lined = (Mesh, Line);

/// The light of a small lamp nearby. It falls on whatever is put onto the stage through it.
#[derive(Clone, Copy, Debug)]
pub struct Shine {
    /// Where the flame is, on the stage.
    pub at: Vec3,
    /// 0 is dark, 1 as bright as it gets.
    pub on: f32,
}

impl Shine {
    pub const NONE: Shine = Shine { at: Vec3::ZERO, on: 0.0 };

    /// Puts a piece onto the stage; the sides that face the lamp get some of its warm light.
    #[inline(never)]
    pub fn add(&self, rig: &mut Rig, m: &Mesh, place: &Affine3A, paint: Paint, cam: &Cam) {
        #[cfg(test)]
        tests::COUNT.with(|n| n.set(n.get() + m.idx.len() / 3));
        if self.on < 0.01 {
            return rig.add(m, place, paint, cam);
        }
        let warm = hex(0xFFB45C) * 2.6 * self.on;
        let mut lit = m.clone();
        for i in 0..lit.pos.len() {
            let to = self.at - place.transform_point3(m.pos[i]);
            let far = to.length();
            let out = place.transform_vector3(m.nrm[i]).normalize_or_zero();
            // Soft things take light from a little behind the edge, too.
            let faces = ((out.dot(to / far.max(1e-3)) + 0.35) / 1.35).max(0.0);
            lit.col[i] *= Vec3::ONE + warm * faces * smooth(2.6, 0.1, far).powi(2);
        }
        rig.add(&lit, place, paint, cam);
    }

    /// A piece with the line around it.
    pub fn lined(&self, rig: &mut Rig, piece: &Lined, place: &Affine3A, paint: Paint, cam: &Cam) {
        self.add(rig, &piece.0, place, paint, cam);
        self.line(rig, &piece.1, place, cam);
    }

    /// The line around a piece. It is as much brighter beside the lamp as the piece itself, about.
    #[inline(never)]
    pub fn line(&self, rig: &mut Rig, line: &Line, place: &Affine3A, cam: &Cam) {
        #[cfg(test)]
        tests::COUNT.with(|n| n.set(n.get() + line.triangles()));
        let far = self.at.distance(place.translation.into());
        line.draw(rig, place, Vec3::ONE + hex(0xFFB45C) * (self.on * smooth(2.6, 0.1, far).powi(2)), cam);
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::{pose::Pose, soft::Soft};
    use std::cell::Cell;

    thread_local! {
        pub static COUNT: Cell<usize> = const { Cell::new(0) };
    }

    /// How many triangles it puts onto the stage.
    pub fn triangles(draw: impl FnOnce(&mut Rig, &Cam)) -> usize {
        COUNT.with(|n| n.set(0));
        let (mut rig, cam) = (Rig::new(), Cam::new(0.0, 0.0, 100.0, 0.1));
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        draw(&mut rig, &cam);
        COUNT.with(|n| n.get())
    }
}
