//! Little things for its own hours: a butterfly, a bubble wand, a picture book, something to drink, a flower in a pot.
//!
//! `place` always leads from a thing's own axes (y up, z towards us, lengths in duck units) to the stage. Meshes are made
//! when they are first seen, and then kept; whatever moves (wings, pages, stalks) is a mesh of its own that is turned
//! and stretched.
use crate::canvas::{self, ink, Canvas};
use crate::look;
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::shape::{ellipsoid, smax, smin};
use crate::util::{lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::{OnceCell, RefCell};
use std::f32::consts::{PI, TAU};
use std::rc::Rc;

/// A mesh that is made once.
macro_rules! once {
    ($make:expr) => {{
        thread_local!(static MESH: Rc<Mesh> = Rc::new($make));
        MESH.with(Rc::clone)
    }};
}

/// A thing of several colours, made once. Within one mesh a pixel has one colour only, so every colour that ends at a
/// hard edge becomes a mesh of its own: then the edges are soft.
macro_rules! dyed {
    ($make:expr) => {{
        thread_local!(static PARTS: Rc<[Mesh]> = by_colour(&$make).into());
        PARTS.with(Rc::clone)
    }};
}

/// Triangles whose corners have different colours stay together.
pub(super) fn by_colour(m: &Mesh) -> Vec<Mesh> {
    let dye = |t: &[u32]| {
        let [a, b, c] = [0, 1, 2].map(|k| m.col[t[k] as usize]);
        (a == b && b == c).then_some(a)
    };
    let mut dyes = Vec::new();
    for t in m.idx.chunks_exact(3) {
        if !dyes.contains(&dye(t)) {
            dyes.push(dye(t));
        }
    }
    let part = |d: Option<Vec3>| {
        let (mut o, mut new) = (Mesh::default(), vec![u32::MAX; m.pos.len()]);
        for &k in m.idx.chunks_exact(3).filter(|t| dye(t) == d).flatten() {
            let i = k as usize;
            if new[i] == u32::MAX {
                new[i] = o.pos.len() as u32;
                o.pos.push(m.pos[i]);
                o.nrm.push(m.nrm[i]);
                o.col.push(m.col[i]);
            }
            o.idx.push(new[i]);
        }
        o
    };
    dyes.into_iter().map(part).collect()
}

pub(super) fn add(rig: &mut Rig, parts: &[Mesh], place: &Affine3A, paint: Paint, cam: &Cam) {
    parts.iter().for_each(|m| rig.add(m, place, paint.clone(), cam));
}

/// Somewhere in a thing's own axes: moved, turned, stretched.
#[inline(never)]
pub fn at(place: &Affine3A, p: Vec3, turn: Quat, size: Vec3) -> Affine3A {
    *place * Affine3A::from_scale_rotation_translation(size, turn, p)
}

// ---- tools ----

/// Turned on a wheel around the y axis. `line`: radius and height, up the outside (and down the inside, if it is hollow).
pub(super) fn lathe(line: &[Vec2], sides: usize, colour: &dyn Fn(usize) -> Vec3) -> Mesh {
    let (n, mut m) = (line.len(), Mesh::default());
    for (i, p) in line.iter().enumerate() {
        let (a, b) = ((*p - line[i.max(1) - 1]).normalize_or_zero(), (line[(i + 1).min(n - 1)] - *p).normalize_or_zero());
        let along = a + b;
        for k in 0..sides {
            let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
            m.pos.push(vec3(p.x * c, p.y, p.x * s));
            m.nrm.push(vec3(along.y * c, -along.x, along.y * s).normalize_or(Vec3::Y));
            m.col.push(colour(i));
        }
    }
    let s = sides as u32;
    for i in 0..n as u32 - 1 {
        for k in 0..s {
            let (a, b) = (i * s + k, i * s + (k + 1) % s);
            // Where it closes, two of the corners are one.
            if line[i as usize + 1].x > 0.0 {
                m.idx.extend([a, a + s, b + s]);
            }
            if line[i as usize].x > 0.0 {
                m.idx.extend([a, b + s, b]);
            }
        }
    }
    m
}

/// A sheet with two sides. `at` and `colour` take 0 to 1 along and across; `u`: where along it has corners.
pub(super) fn sheet(u: &[f32], nv: usize, at: &dyn Fn(f32, f32) -> Vec3, colour: &dyn Fn(f32, f32) -> Vec3) -> Mesh {
    let (mut m, w, e) = (Mesh::default(), u.len() as u32, 0.01);
    for front in [1.0, -1.0] {
        let base = m.pos.len() as u32;
        for j in 0..=nv {
            let v = j as f32 / nv as f32;
            for &u in u {
                let (du, dv) = (at((u + e).min(1.0), v) - at((u - e).max(0.0), v), at(u, (v + e).min(1.0)) - at(u, (v - e).max(0.0)));
                m.pos.push(at(u, v));
                m.nrm.push(du.cross(dv).normalize_or(Vec3::Z) * front);
                m.col.push(colour(u, v));
            }
        }
        for j in 0..nv as u32 {
            for i in 0..w - 1 {
                let (a, b) = (base + j * w + i, base + (j + 1) * w + i);
                m.idx.extend(if front > 0.0 { [a, a + 1, b + 1, a, b + 1, b] } else { [a, b + 1, a + 1, a, b, b + 1] });
            }
        }
    }
    m
}

/// A plate with a soft edge, cut along `line` (against the clock, seen from the front); `half` its thickness.
pub(super) fn plate(line: &[Vec2], half: f32, soft: f32, colour: Vec3) -> Mesh {
    plate_around(middle(line), line, half, soft, colour)
}
fn middle(line: &[Vec2]) -> Vec2 {
    line.iter().sum::<Vec2>() / line.len() as f32
}
/// The same, filled from this place on: from there all of the outline has to be seen.
#[optimize(size)]
pub(super) fn plate_around(mid: Vec2, line: &[Vec2], half: f32, soft: f32, colour: Vec3) -> Mesh {
    let (n, mut m) = (line.len(), Mesh::default());
    let out = |i: usize| {
        let d = (line[(i + 1) % n] - line[(i + n - 1) % n]).normalize_or(Vec2::X);
        vec2(d.y, -d.x)
    };
    let e = soft.min(half);
    for (inset, z, side) in [(e, half, 0.0), (0.0, half - e, 0.9), (0.0, e - half, 0.9), (e, -half, 0.0f32)] {
        for (i, p) in line.iter().enumerate() {
            m.pos.push((*p - out(i) * inset).extend(z));
            m.nrm.push((out(i) * side).extend(z.signum() * (1.0 - side * side).sqrt()));
        }
    }
    let k = n as u32;
    for r in 0..3 {
        for i in 0..k {
            let (a, b) = (r * k + i, r * k + (i + 1) % k);
            m.idx.extend([a, a + k, b + k, a, b + k, b]);
        }
    }
    for (ring, z) in [(0, half), (3 * k, -half)] {
        let c = m.pos.len() as u32;
        m.pos.push(mid.extend(z));
        m.nrm.push(vec3(0.0, 0.0, z.signum()));
        for i in 0..k {
            let (a, b) = (ring + i, ring + (i + 1) % k);
            m.idx.extend(if z > 0.0 { [a, b, c] } else { [b, a, c] });
        }
    }
    m.col = vec![colour; m.pos.len()];
    m
}

pub(super) fn round_rect(half: Vec2, r: f32, each: usize) -> Vec<Vec2> {
    let mut o = Vec::new();
    for (q, s) in [vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0)].into_iter().enumerate() {
        for i in 0..=each {
            let a = (q as f32 - 1.0 + i as f32 / each as f32) * PI * 0.5;
            o.push(s * (half - r) + Vec2::from_angle(a) * r);
        }
    }
    o
}

pub(super) fn disc(r: f32, n: usize) -> Vec<Vec2> {
    (0..n).map(|i| Vec2::from_angle(i as f32 / n as f32 * TAU) * r).collect()
}

/// The same thing somewhere else.
pub(super) fn moved(mut m: Mesh, p: Vec3, turn: Quat) -> Mesh {
    m.pos.iter_mut().for_each(|q| *q = turn * *q + p);
    m.nrm.iter_mut().for_each(|n| *n = turn * *n);
    m
}

/// As in a mirror: right becomes left.
pub(super) fn mirrored(m: &Mesh) -> Mesh {
    let mut o = m.clone();
    o.pos.iter_mut().chain(&mut o.nrm).for_each(|p| p.x = -p.x);
    o.idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    o
}

pub(super) fn join(parts: Vec<Mesh>) -> Mesh {
    let mut m = Mesh::default();
    parts.iter().for_each(|p| m.append(p));
    m
}

/// A ball, stretched. 12 * n * n triangles.
fn egg(c: Vec3, r: Vec3, n: usize, colour: Vec3) -> Mesh {
    Mesh::carve(&|p| ellipsoid(p, c, r), c, r, n, 0.1, &|_, _| colour)
}

/// A bent stick through some points: `n` corners between two of them.
pub(super) fn bent(line: &[Vec3], n: usize) -> Vec<Vec3> {
    let p = |i: i32| line[i.clamp(0, line.len() as i32 - 1) as usize];
    let mut o = Vec::new();
    for i in 0..line.len() as i32 - 1 {
        for k in 0..n {
            let t = k as f32 / n as f32;
            let (a, b, c, d) = (p(i - 1), p(i), p(i + 1), p(i + 2));
            o.push(b + ((c - a) + ((a * 2.0 - b * 5.0 + c * 4.0 - d) + (b * 3.0 - a - c * 3.0 + d) * t) * t) * t * 0.5);
        }
    }
    o.push(p(i32::MAX));
    o
}

/// The same around a loop, for `plate`.
pub(super) fn closed(line: &[Vec2], n: usize) -> Vec<Vec2> {
    let k = line.len();
    let round: Vec<Vec3> = (0..k + 3).map(|i| line[(i + k - 1) % k].extend(0.0)).collect();
    bent(&round, n)[n..n * (k + 1)].iter().map(|p| p.truncate()).collect()
}

// ---- the butterfly ----

/// How far the edge of its right wings is from the hinge, by direction (0 to the side, + up).
fn wing_edge(a: f32) -> f32 {
    let d = Vec2::from_angle(a);
    let lobe = |p: Vec2, c: Vec2, r: Vec2, turn: f32| ellipsoid(Vec2::from_angle(-turn).rotate(p - c).extend(0.0), Vec3::ZERO, r.extend(1.0));
    let f = |p: Vec2| smin(lobe(p, vec2(0.125, 0.095), vec2(0.140, 0.092), 0.70), lobe(p, vec2(0.090, -0.070), vec2(0.100, 0.074), -0.75), 0.02);
    let mut r = 0.32;
    while r > 0.02 && f(d * r) > 0.0 {
        r -= 0.002;
    }
    r
}

fn right_wing() -> Mesh {
    const N: usize = 18;
    let (blue, rim, dot) = (hex(0x93CCFA), hex(0x4E91DE), hex(0xFFF6E0));
    let edge: Vec<f32> = (0..=N).map(|j| wing_edge(lerp(-1.45, 1.40, j as f32 / N as f32))).collect();
    let r = |v: f32| {
        let x = v.clamp(0.0, 1.0) * N as f32;
        let i = (x as usize).min(N - 1);
        lerp(edge[i], edge[i + 1], x - i as f32)
    };
    // Hollow like a spoon.
    let bowl = |p: Vec2| p.extend(0.35 * p.length_squared());
    let mut m = sheet(&[0.0, 0.40, 0.76, 0.79, 1.0], N, &|u, v| bowl(Vec2::from_angle(lerp(-1.45, 1.40, v)) * r(v) * u), &|u, _| {
        if u > 0.78 { rim } else { blue.lerp(dot, smooth(0.55, 0.0, u) * 0.75) }
    });
    for (p, r) in [(vec2(0.170, 0.128), 0.030), (vec2(0.112, -0.090), 0.023)] {
        m.append(&moved(plate(&disc(r, 8), 0.008, 0.002, dot), bowl(p), Quat::IDENTITY));
    }
    m
}

/// Its body stands along y, its back is towards +z. `flap`: how far its wings are folded over its back (0 flat, 1.4 nearly shut).
pub fn butterfly(rig: &mut Rig, place: &Affine3A, flap: f32, cam: &Cam) {
    let right = dyed!(right_wing());
    let body = once!({
        let dark = hex(0x5A3A35);
        let trunk = Mesh::carve(
            &|p| {
                let head = ellipsoid(p, vec3(0.0, 0.088, 0.0), Vec3::splat(0.030));
                smin(head, ellipsoid(p, vec3(0.0, 0.0, 0.0), vec3(0.023, 0.085, 0.024)), 0.02)
            },
            vec3(0.0, 0.03, 0.0),
            vec3(0.5, 1.0, 0.5),
            5,
            0.03,
            &|_, _| dark,
        );
        let mut m = trunk;
        for s in [1.0, -1.0] {
            let line = bent(&[vec3(0.008 * s, 0.10, 0.0), vec3(0.030 * s, 0.150, 0.0), vec3(0.068 * s, 0.180, 0.0)], 2);
            m.append(&Mesh::tube(&line, &|t| if t > 0.95 { 0.014 } else { 0.0075 }, 4, &|_| dark));
        }
        m
    });
    let left = dyed!(mirrored(&right_wing()));
    for (wing, s) in [(right, 1.0), (left, -1.0)] {
        add(rig, &wing, &at(place, vec3(0.012 * s, 0.01, 0.0), Quat::from_rotation_y(-flap * s), Vec3::ONE), Paint::SOFT, cam);
    }
    rig.add(&body, place, Paint::SOFT, cam);
}

// ---- the picture book ----

/// Half its height, and how wide each cover is.
pub const BOOK: Vec2 = vec2(0.43, 0.28);

/// Whenever the two of them have read in it together (acts/together/read) one more bite is missing at the same corner of it: the lower
/// right one, for those who read. With the sixth it is all eaten up, and there is a new book, of another colour.
pub const BITES: u32 = 6;
/// The cover, the ears, the spine, the lids of the owl. The first book is the one it has always had.
const VOLUMES: [[u32; 4]; 5] = [
    [0x7FB9EE, 0xB9DDFA, 0x5E9BD6, 0x9CCBF5],
    [0x98C79A, 0xC9E4C5, 0x73A877, 0xB2D8B0],
    [0xEDA89E, 0xF8D2CA, 0xD1847B, 0xF4BFB6],
    [0xB5A8DD, 0xDAD0F1, 0x9486C4, 0xC9BDE9],
    [0xE6BE78, 0xF5DEAE, 0xC59A55, 0xEFCF95],
];
/// Of a cover that is not bitten: how large a bite is, and how far from one to the next.
const BITE: f32 = 0.048;
const NEXT: f32 = 0.082;

/// One of its books: its two halves, the right one first (as seen from the covers), its spine, and the lid of an owl's eye.
struct Volume {
    halves: [Vec<Mesh>; 2],
    lines: OnceCell<([Line; 2], Mesh)>,
    spine: Mesh,
    lid: Vec<Mesh>,
}

/// The book that it has after they have read together so many times.
#[optimize(size)]
fn volume(times: u32) -> Rc<Volume> {
    thread_local!(static SHELF: RefCell<Option<(u32, Rc<Volume>)>> = const { RefCell::new(None) });
    let key = times % (BITES * VOLUMES.len() as u32);
    SHELF.with_borrow_mut(|shelf| {
        if let Some((_, v)) = shelf.as_ref().filter(|s| s.0 == key) {
            return v.clone();
        }
        let dyes = VOLUMES[(key / BITES) as usize];
        let v = Rc::new(Volume {
            halves: [by_colour(&half_book(dyes, 0)), by_colour(&mirrored(&half_book(dyes, key % BITES)))],
            lines: OnceCell::new(),
            spine: Mesh::tube(&[vec3(0.0, -BOOK.y, 0.0), vec3(0.0, BOOK.y, 0.0)], &|_| 0.030, 8, &|_| hex(dyes[2])),
            // Down it is a round lid with a line that laughs.
            lid: by_colour(&{
                let cap = lathe(&[(0.128, -0.004), (0.122, 0.018), (0.080, 0.040), (0.0, 0.048)].map(|p| vec2(p.0, p.1)), 16, &|_| hex(dyes[3]));
                let line = bent(&[vec3(-0.084, -0.020, 0.038), vec3(0.0, 0.030, 0.052), vec3(0.084, -0.020, 0.038)], 3);
                join(vec![moved(cap, Vec3::ZERO, Quat::from_rotation_x(PI * 0.5)), Mesh::tube(&line, &|_| 0.013, 6, &|_| hex(0x3A2A24))])
            }),
        });
        *shelf = Some((key, v.clone()));
        v
    })
}

/// Its spine stands along y; its covers are towards +z: the face of an owl, all but the beak. `open`: how far each
/// cover is folded back (0 lies flat, 1.57 is shut). `apart`: so far from each other its halves are at the spine; shut all the way they
/// need `SHUT`, or the pages of one would come through the other. `look`: where the owl looks, to the right and up, -1 to 1; `shut`: its
/// eyes, the one on the right first (`ON_IT`: the book lies on that one). (An owl on paper does neither, as everybody knows.) `times`: so
/// often the two of them have read in it together.
#[optimize(size)]
pub fn book(rig: &mut Rig, place: &Affine3A, [open, apart]: [f32; 2], look: Vec2, shut: [f32; 2], times: u32, cam: &Cam) {
    let v = volume(times);
    let eye = dyed!({
        let ball = lathe(&[(0.098, 0.0), (0.096, 0.002), (0.078, 0.018), (0.045, 0.030), (0.0, 0.034)].map(|p| vec2(p.0, p.1)), 14, &|_| hex(0x1A0F0C));
        let glint = lathe(&[(0.030, -0.012), (0.030, 0.002), (0.020, 0.007), (0.0, 0.009)].map(|p| vec2(p.0, p.1)), 9, &|_| Vec3::ONE);
        let glint = moved(glint, vec3(-0.030, 0.036, 0.028), Quat::from_rotation_arc(Vec3::Y, vec3(-0.22, 0.27, 1.0).normalize()));
        join(vec![moved(ball, Vec3::ZERO, Quat::from_rotation_x(PI * 0.5)), glint])
    });
    for ((half, s), shut) in v.halves.iter().zip([1.0, -1.0]).zip(shut) {
        let place = half_place(place, [open, apart], s);
        add(rig, half, &place, Paint::GENTLE, cam);
        let mid = vec3(OWL.x * s, OWL.y, 0.041);
        if (0.0..0.98).contains(&shut) {
            add(rig, &eye, &at(&place, mid + (look * 0.055).extend(0.0), Quat::IDENTITY, Vec3::ONE), Paint::SOFT, cam);
        }
        if shut > 0.02 {
            // It comes down from above.
            add(rig, &v.lid, &at(&place, mid + Vec3::Y * 0.12 * (1.0 - shut), Quat::IDENTITY, vec3(1.0, shut, 1.0)), Paint::SOFT, cam);
        }
    }
    if apart <= 0.0 {
        rig.add(&v.spine, place, Paint::SOFT, cam);
    }
}
/// See `book`.
pub const SHUT: f32 = 0.050;
pub const ON_IT: f32 = -1.0;
/// From the axes of one of its halves (`s`: 1 the right one, -1 the other) to the stage.
fn half_place(place: &Affine3A, [open, apart]: [f32; 2], s: f32) -> Affine3A {
    at(place, vec3((0.012 + apart) * s, 0.0, 0.0), Quat::from_rotation_y(open * s), Vec3::ONE)
}
/// The line around its covers, for where it stands by itself on the desktop; and between them, where they are apart, its broad back.
#[optimize(size)]
pub fn book_line(rig: &mut Rig, place: &Affine3A, [open, apart]: [f32; 2], times: u32, cam: &Cam) {
    let v = volume(times);
    let (lines, back) = v.lines.get_or_init(|| {
        let back = plate(&round_rect(vec2(1.0, BOOK.y), 0.02, 2), 0.013, 0.006, v.spine.col[0]);
        ([0, 1].map(|i| Line::around(&[&v.halves[i][0]])), back)
    });
    for (line, s) in lines.iter().zip([1.0, -1.0]) {
        line.draw(rig, &half_place(place, [open, apart], s), Vec3::ONE, cam);
    }
    if apart > 0.0 {
        let place = at(place, vec3(0.0, 0.0, 0.004), Quat::IDENTITY, vec3(apart + 0.022, 1.0, 1.0));
        rig.add(back, &place, Paint::SOFT, cam);
    }
}
/// The middle of the owl's eye on its cover.
const OWL: Vec2 = vec2(0.215, -0.012);

/// Old paper: darker than the duck, or nobody would see a page turn.
const PAPER: u32 = 0xFFE9BE;

/// Its right half, in these colours (see `VOLUMES`); so many bites are missing at the lower corner that is far from the spine.
#[optimize(size)]
fn half_book([blue, light, ..]: [u32; 4], bites: u32) -> Mesh {
    let (blue, light, cream) = (hex(blue), hex(light), hex(0xFFF6E0));
    let half = vec2(BOOK.x * 0.5, BOOK.y);
    let eaten = |line: Vec<Vec2>, x: f32, half: f32, soft: f32, dye: Vec3| plate_around(middle(&line), &bitten(&line, vec2(x, -BOOK.y), bites), half, soft, dye);
    let cover = moved(eaten(round_rect(half, 0.05, 3), half.x, 0.014, 0.008, blue), vec3(half.x, 0.0, 0.0), Quat::IDENTITY);
    // (The middle of the paper is a little nearer to the spine.)
    let paper = eaten(round_rect(half - vec2(0.012, 0.020), 0.03, 2), half.x + 0.008, 0.022, 0.003, hex(PAPER));
    let pages = moved(paper, vec3(half.x - 0.008, 0.0, -0.035), Quat::IDENTITY);
    // An owl looks at us: a big round eye (see `book`), and an ear that sticks out at the top.
    let eye = lathe(&[(0.166, 0.0), (0.158, 0.014), (0.098, 0.030), (0.0, 0.030)].map(|p| vec2(p.0, p.1)), 18, &|_| cream);
    let ear = |size: f32, n: usize| {
        let line = [vec2(0.02, 0.0), vec2(0.150, 0.0), vec2(0.168, 0.075), vec2(0.158, 0.148), vec2(0.132, 0.152), vec2(0.060, 0.075)].map(|p| p * size);
        closed(&line, n)
    };
    let ears = [(ear(1.0, 3), 0.013, 0.0, vec2(0.238, BOOK.y - 0.045), blue), (ear(0.55, 2), 0.008, 0.010, vec2(0.304, BOOK.y - 0.004), light)]
        .map(|(line, half, z, p, dye)| moved(plate(&line, half, 0.006, dye), p.extend(z), Quat::IDENTITY));
    let mut m = join(vec![cover, pages, moved(eye, OWL.extend(0.012), Quat::from_rotation_x(PI * 0.5))]);
    ears.iter().for_each(|e| m.append(e));
    m
}

/// The outline of a plate with so many round bites out of its `corner`: the first one takes that itself, the next ones follow by turns
/// up the side and along the foot. Seen from the middle of the whole plate no spot of it is behind another one (`plate_around`).
#[optimize(size)]
pub(super) fn bitten(line: &[Vec2], corner: Vec2, bites: u32) -> Vec<Vec2> {
    if bites == 0 {
        return line.to_vec();
    }
    let round = |k: u32| {
        let far = NEXT * k.div_ceil(2) as f32 + if k > 0 { 0.010 } else { 0.0 };
        (corner + if k % 2 == 1 { vec2(0.0, far) } else { vec2(-far, 0.0) }, BITE)
    };
    let mid = middle(line);
    let (mut o, n) = (Vec::new(), line.len());
    for i in 0..n {
        let (a, b) = (line[i], line[(i + 1) % n]);
        // Only where there are bites the outline needs more corners.
        let near = (0..bites).any(|k| {
            let ((c, r), along) = (round(k), b - a);
            let t = ((c - a).dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
            (a + along * t).distance(c) < 1.3 * r
        });
        let cuts = if near { (a.distance(b) / 0.012).ceil().max(1.0) as usize } else { 1 };
        for j in 0..cuts {
            let p = a.lerp(b, j as f32 / cuts as f32);
            let (far, way) = ((p - mid).length(), (p - mid).normalize_or(Vec2::X));
            // Where the way there first runs into a bite, it ends.
            let ends = (0..bites).filter_map(|k| {
                let (c, r) = round(k);
                let (t, off) = ((c - mid).dot(way), (c - mid).perp_dot(way));
                let into = (r * r - off * off).max(0.0).sqrt();
                (t > 0.0 && into > 0.0 && t - into < far).then_some(t - into)
            }).fold(far, f32::min);
            o.push(mid + way * ends);
        }
    }
    o
}

/// A page of the book on its way over: `turn` from 0 (it lies on the left half, as seen from the covers) to 1.
#[optimize(size)]
pub fn page(rig: &mut Rig, place: &Affine3A, open: f32, turn: f32, cam: &Cam) {
    // It is lifted by its edge, and the edge comes down last. Halfway it is rolled up: there is a beak above it.
    // (Too thin and too short-lived to be kept.)
    let (side, up) = ((turn * PI).cos(), (turn * PI).sin());
    let small = 1.0 - 0.7 * up * up;
    let page = sheet(
        &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
        1,
        &|u, v| vec3(u * (BOOK.x - 0.022) * small, (v - 0.5) * (BOOK.y * 2.0 - 0.045) + 0.14 * up, u * u * 0.18 * side * small),
        &|_, _| hex(PAPER),
    );
    rig.add(&page, &at(place, vec3(0.0, 0.0, -0.050), Quat::from_rotation_y(lerp(PI - open, open, turn)), Vec3::ONE), Paint::SOFT, cam);
}

// ---- breath on a window ----

/// How far breath goes on the glass, from its middle, at most.
pub const MIST: f32 = 0.50;
/// A pane is a square of so many cells; it is a little larger than the mist.
const CELLS: usize = 100;
const HALF: f32 = 0.55;

/// The glass of the screen, and what has been drawn on it: for every cell how far it is from the nearest line.
pub struct Pane(Vec<f32>);

impl Default for Pane {
    fn default() -> Self {
        Pane(vec![1.0; CELLS * CELLS])
    }
}

impl Pane {
    /// Where a cell is, from the middle, y up.
    fn cell(i: usize) -> Vec2 {
        let f = |k: usize| ((k as f32 + 0.5) / CELLS as f32 * 2.0 - 1.0) * HALF;
        vec2(f(i % CELLS), -f(i / CELLS))
    }
    /// Every cell not further than `r` from a line.
    fn around(&mut self, a: Vec2, b: Vec2, r: f32, f: impl Fn(f32, &mut f32)) {
        let k = |v: f32| (((v / HALF + 1.0) * 0.5 * CELLS as f32).max(0.0) as usize).min(CELLS);
        let (lo, hi) = (a.min(b) - r, a.max(b) + r);
        for y in k(-hi.y)..k(-lo.y) {
            for x in k(lo.x)..k(hi.x) {
                let i = y * CELLS + x;
                let far = canvas::capsule(Self::cell(i), a, b, 0.0);
                if far < r {
                    f(far, &mut self.0[i]);
                }
            }
        }
    }
    /// A line as wide as 2 `r`.
    pub fn draw(&mut self, a: Vec2, b: Vec2, r: f32) {
        self.around(a, b, r + 0.05, |far, v| *v = v.min(far - r));
    }
    /// Breath covers what is drawn within `r` around a spot; the lines there get thinner by `k`.
    pub fn mend(&mut self, at: Vec2, r: f32, k: f32) {
        self.around(at, at, r, |far, v| *v += k * smooth(r, 0.6 * r, far));
    }
    /// How far a spot is from the nearest line.
    #[inline(always)]
    fn far(&self, p: Vec2) -> f32 {
        let q = (vec2(p.x, -p.y) / HALF + 1.0) * (0.5 * CELLS as f32) - 0.5;
        let (x, y) = (q.x.clamp(0.0, CELLS as f32 - 1.01), q.y.clamp(0.0, CELLS as f32 - 1.01));
        let (i, u, v) = (y as usize * CELLS + x as usize, x.fract(), y.fract());
        lerp(lerp(self.0[i], self.0[i + 1], u), lerp(self.0[i + CELLS], self.0[i + CELLS + 1], u), v)
    }
}

/// Breath on a pane with its middle at `at` (pixels), as far as `r`; `much` 0 to 1. Where somebody has drawn, one looks
/// out into the dusk. `drop`: a drop that runs down, and how big it is; `blush`: how pink the cheeks are.
pub fn mist(c: &mut Canvas, at: Vec2, unit: f32, pane: &Pane, r: f32, much: f32, drop: Option<(Vec2, f32)>, blush: f32) {
    let px = 1.0 / unit;
    c.wash(at, (r + 0.05).min(HALF - 0.01) * unit, |q| {
        let p = vec2(q.x, -q.y) * px;
        // Its edge is soft, and not quite round.
        let far = p.length().max(1e-4);
        let (a, turn) = (p / far, |a: Vec2, b: Vec2| vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x));
        let (two, three) = (turn(a, a), turn(turn(a, a), a));
        let edge = r * (1.0 + 0.020 * two.y + 0.014 * three.x + 0.008 * turn(two, three).y) - far;
        let there = much * smooth(0.0, 0.16, edge);
        if there < 0.004 {
            return (0, 0.0);
        }
        let mut far = pane.far(p);
        let mut glint = 0.0;
        if let Some((d, big)) = drop {
            // Round below, pointed above.
            let e = p - d;
            let out = vec2(e.x, e.y * if e.y > 0.0 { 0.55 } else { 1.0 }).length() - big;
            far = smin(far, out, 0.02);
            glint = smooth(0.45, 0.25, (e - vec2(-0.3, 0.1) * big).length() / big.max(1e-3)) * smooth(0.5, 0.9, big * 40.0);
        }
        let line = (0.5 - far * unit).clamp(0.0, 1.0);
        // Water has been pushed to both sides of it.
        let brim = smooth(0.026, 0.008, (far - 0.004).abs()) * (1.0 - line);
        let mut rgb = mix(0xD3E4F1, 0x9DBBD3, 0.85 * brim);
        if blush > 0.0 {
            rgb = mix(rgb, 0xFF8FA6, 0.85 * blush * smooth(0.075, 0.02, (vec2(p.x.abs(), p.y) - vec2(0.245, 0.025)).length()));
        }
        // Thicker where it is wet through, and beaded at its edge.
        let bead = smooth(0.0, 0.05, edge) * smooth(0.13, 0.07, edge);
        let fog = 0.66 + 0.20 * brim + 0.08 * bead;
        let deep = mix(0x5B7A98, 0xFFFFFF, glint);
        (mix(rgb, deep, line), there * lerp(fog, 0.72 + 0.28 * glint, line))
    });
}

// ---- ducks of snow ----

/// How high one is.
pub const SNOW: f32 = 0.42;
/// From the pin of the tongs down to the ground they stand on.
pub const TONGS: f32 = 0.64;

/// Snow is blue where it is not in the light; so it can be told from the duck, and from white wallpaper.
pub(super) fn snow(p: Vec3, high: f32) -> Vec3 {
    hex(0xBFD7EE).lerp(hex(0xF8FCFF), smooth(0.0, 0.85 * high, p.y))
}

/// A little heap of snow, on its origin.
pub fn heap(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let heap = once!({
        let f = |p: Vec3| {
            let lumps = smin(ellipsoid(p, vec3(-0.07, 0.0, 0.0), vec3(0.15, 0.17, 0.15)), ellipsoid(p, vec3(0.08, 0.0, 0.03), vec3(0.14, 0.13, 0.14)), 0.06);
            smax(lumps, 0.004 - p.y, 0.02)
        };
        Mesh::carve(&f, vec3(0.0, 0.05, 0.0), vec3(1.0, 0.7, 0.9), 5, 0.08, &|p, _| snow(p, 0.17))
    });
    rig.add(&heap, place, Paint::SOFT, cam);
}

/// A small duck of snow, as the tongs make them: it stands on its origin, and looks like somebody.
pub fn snow_duck(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    const K: f32 = SNOW / 1.87;
    let body = once!(Mesh::carve(&|p| look::bare(p / K) * K, vec3(0.0, 0.85 * K, 0.0), vec3(0.72, 0.95, 0.64), 7, 0.10, &|p, _| snow(p, SNOW)));
    let more = dyed!({
        // Two currants, a chip of carrot, and a twig.
        let skin = |x: f32, y: f32| (0..60).map(|i| 0.9 - 0.012 * i as f32).find(|&z| look::bare(vec3(x, y, z)) < 0.0).unwrap_or(0.5);
        let [x, y] = look::EYE;
        let eye = |s: f32| egg(vec3(s * x, y, skin(x, y)) * K, vec3(0.085, 0.115, 0.06) * K, 3, hex(0x3A2622));
        let beak = egg(vec3(0.0, 1.08, skin(0.0, 1.08) + 0.06) * K, vec3(0.24, 0.085, 0.20) * K, 4, hex(0xFF9A3C));
        let twig = [vec3(0.0, 1.78, 0.02), vec3(0.02, 2.02, 0.03), vec3(0.12, 2.16, 0.03), vec3(0.25, 2.10, 0.03)].map(|p| p * K);
        join(vec![eye(1.0), eye(-1.0), beak, Mesh::tube(&bent(&twig, 3), &|t| lerp(0.050, 0.030, t) * K, 6, &|_| hex(0xA9764C))])
    });
    rig.add(&body, place, Paint::SOFT, cam);
    add(rig, &more, place, Paint::SOFT, cam);
}

/// Tongs with a duck in their jaws. Their pin is the origin, the jaws hang down from it. `open`: 0 shut, 1 wide.
pub fn tongs(rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam) {
    fn half() -> Mesh {
        const K: f32 = SNOW / 1.87;
        let (blue, dark) = (hex(0x8CC8F4), hex(0x5E9FD6));
        let jaw = |p: Vec3| smax(look::bare(p / K) * K - 0.030, 0.003 - p.x, 0.012);
        let jaw = Mesh::carve(&jaw, vec3(0.075, 0.86 * K, 0.0), vec3(0.55, 0.95, 0.64), 7, 0.06, &|_, n| if n.x < -0.6 { dark } else { blue });
        let arm = bent(&[vec3(0.10, 0.36, 0.03), vec3(0.085, 0.49, 0.03), vec3(0.0, TONGS, 0.03), vec3(-0.060, TONGS + 0.10, 0.02)], 3);
        let m = join(vec![jaw, Mesh::tube(&arm, &|_| 0.026, 6, &|_| dark)]);
        moved(m, vec3(0.0, -TONGS, 0.0), Quat::IDENTITY)
    }
    let right = dyed!(half());
    let left = dyed!(mirrored(&half()));
    let pin = once!(egg(vec3(0.0, 0.0, 0.05), Vec3::splat(0.036), 2, hex(0xFFD37A)));
    for (m, s) in [(right, 1.0), (left, -1.0)] {
        add(rig, &m, &at(place, Vec3::ZERO, Quat::from_rotation_z(0.42 * open * s), Vec3::ONE), Paint::SATIN, cam);
    }
    rig.add(&pin, place, Paint::SATIN, cam);
}

/// Snow in the air: soft, and a little blue, so that it can be seen before white as well. `much`: 0 none, 1 all there is.
/// `near`: those before the duck, or those behind it.
pub fn flakes(c: &mut Canvas, cam: &Cam, t: f32, much: f32, near: bool) {
    for i in (0..26).filter(|i| (i % 2 == 0) == near) {
        // Each has its own way, its own haste, its own size.
        let own = |k: f32| ((i as f32 * 12.9898 + k * 78.233).sin() * 43758.547).rem_euclid(1.0);
        let way = t * (0.36 + 0.20 * own(1.0)) / 2.7 + own(2.0);
        let (x, y) = (-1.6 + 3.2 * own(3.0) + 0.12 * (t * (0.8 + own(4.0)) + 6.0 * own(5.0)).sin(), 2.40 - 2.55 * way.fract());
        let there = much * smooth(2.40, 2.05, y) * smooth(-0.10, 0.10, y);
        if there < 0.02 {
            continue;
        }
        let r = (0.026 + 0.022 * own(6.0)) * cam.unit;
        c.wash(cam.at(vec3(x, y, if near { 1.2 } else { -0.8 })), r + 2.0, |p| {
            let d = p.length() / r;
            (0xAFD0F0, there * smooth(1.25, 0.40, d))
        });
    }
}

/// Where a small thing stands on the desktop, half as wide as `wide` pixels: a soft shade, only below it, for it is
/// painted after the thing itself.
pub fn stands(c: &mut Canvas, mid: Vec2, wide: f32, much: f32) {
    let high = 0.26 * wide;
    c.wash(mid, wide + 1.0, |p| {
        let k = (1.0 - (p.x / wide).powi(2) - (p.y / high).powi(2)).max(0.0);
        (canvas::SHADE, 0.30 * much * k * k.sqrt() * smooth(-0.25, 0.35, p.y / high))
    });
}

// ---- something to drink ----

/// How high the mug is.
pub const MUG: f32 = 0.27;

/// A mug of cocoa, standing on its origin, its ear to the right. `full`: 1 to the rim, 0 empty.
pub fn mug(rig: &mut Rig, place: &Affine3A, full: f32, cam: &Cam) {
    let cup = dyed!({
        let (red, white) = (hex(0xF58274), hex(0xFFF6E6));
        let line = [
            (0.0, 0.0), (0.080, 0.0), (0.106, 0.008), (0.124, 0.030), (0.137, 0.084), (0.138, 0.088), (0.145, 0.140), (0.145, 0.144), (0.149, 0.255), (0.145, 0.268), (0.133, 0.268),
            (0.128, 0.255), (0.112, 0.090), (0.0, 0.080),
        ];
        let mut m = lathe(&line.map(|p| vec2(p.0, p.1)), 24, &|i| if (5..=6).contains(&i) || i >= 10 { white } else { red });
        let ear = bent(&[vec3(0.140, 0.212, 0.0), vec3(0.202, 0.222, 0.0), vec3(0.232, 0.165, 0.0), vec3(0.200, 0.106, 0.0), vec3(0.134, 0.090, 0.0)], 5);
        m.append(&Mesh::tube(&ear, &|_| 0.021, 8, &|_| red));
        m
    });
    let cocoa = once!(lathe(&[vec2(1.0, 0.0), vec2(0.0, 0.002)], 20, &|_| hex(0x8A5638)));
    // Three marshmallows look over the rim.
    let sweets = dyed!({
        let one = |at: Vec3, lies: f32, turn: f32, rgb: u32| {
            let line = [(0.0, -0.036), (0.036, -0.036), (0.047, -0.026), (0.047, 0.026), (0.036, 0.036), (0.0, 0.036)];
            moved(lathe(&line.map(|p| vec2(p.0, p.1)), 14, &|_| hex(rgb)), at, Quat::from_rotation_y(turn) * Quat::from_rotation_z(lies))
        };
        join(vec![one(vec3(-0.056, 0.050, 0.030), 0.45, 0.3, 0xFFAFC0), one(vec3(0.052, 0.044, 0.040), 1.35, 0.5, 0xFFFDF8), one(vec3(0.006, 0.062, -0.040), -0.30, 0.0, 0xFFAFC0)])
    });
    let level = lerp(0.100, 0.226, full);
    let wide = lerp(0.113, 0.125, full);
    add(rig, &cup, place, Paint::SATIN, cam);
    if full <= 0.0 {
        return;
    }
    rig.add(&cocoa, &at(place, vec3(0.0, level, 0.0), Quat::IDENTITY, vec3(wide, 1.0, wide)), Paint::SATIN, cam);
    add(rig, &sweets, &at(place, vec3(0.0, level, 0.0), Quat::IDENTITY, Vec3::ONE), Paint::SOFT, cam);
}

/// Over something hot, from the spot `at`: white ribbons with a brown hem, for the duck is white, and so are many
/// wallpapers. `free`: so high is the air above it; there they end, for before a face they would look like tears. `much` 0
/// to 1; when somebody blows (`blown` 0 to 1), they give way to both sides.
pub fn steam(c: &mut Canvas, cam: &Cam, at: Vec3, free: f32, t: f32, much: f32, blown: f32) {
    // Where each one rises, how much of the air it takes, and how it sways.
    const WISPS: [[f32; 3]; 3] = [[-0.17, 1.10, 0.0], [0.02, 0.80, 2.1], [0.19, 1.00, 4.0]];
    let (mid, u) = (cam.at(at), cam.unit);
    for [x0, high, own] in WISPS {
        let high = high * free;
        let away = x0 * 0.7 + x0.signum() * 0.36 * blown;
        // (A short one is not a long one pressed together: it has fewer turns.)
        let line = |h: f32| away * h + 0.085 * (h * high).sqrt() * (h * high * 20.0 - t * 3.0 + own).sin();
        c.wash(mid + vec2(x0 + 0.5 * away, -0.5 * high) * u, (0.5 * high).max(0.5 * away.abs() + 0.12) * u, |p| {
            let h = 0.5 - p.y / u / high;
            if !(0.02..1.0).contains(&h) {
                return (0, 0.0);
            }
            let slope = (line(h + 0.02) - line(h - 0.02)) / (0.04 * high);
            let off = ((p.x / u + 0.5 * away - line(h)) / (1.0 + slope * slope).sqrt()).abs();
            let wide = 0.010 + 0.022 * h.sqrt();
            let cover = |wide: f32| (0.5 + (wide - off) * u).clamp(0.0, 1.0);
            let there = much * (1.0 - blown) * smooth(0.0, 0.30, h) * smooth(1.0, 0.45, h);
            let (white, hem) = (0.85 * cover(wide), 0.75 * cover(wide + 0.013));
            let all = white + hem * (1.0 - white);
            // How much of it is hem.
            let k = 1.0 - white / all.max(1e-3);
            (mix(0xFFFFFF, 0xA98268, k), all * there)
        });
    }
}

/// Between two colours.
fn mix(a: u32, b: u32, k: f32) -> u32 {
    [16, 8, 0].iter().fold(0, |o, s| o | (lerp((a >> s & 255) as f32, (b >> s & 255) as f32, k) as u32) << s)
}

/// Cocoa on a beak: it has the shape of a fine moustache. Origin in the middle of it, its ends turn up.
pub fn moustache(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let whole = once!({
        let line = bent(&[(0.0, 0.006, 0.0), (0.075, -0.004, -0.004), (0.155, -0.018, -0.040), (0.228, -0.006, -0.100), (0.285, 0.036, -0.160), (0.284, 0.076, -0.165)].map(Vec3::from), 4);
        let thick = |t: f32| {
            const R: [f32; 6] = [0.036, 0.058, 0.050, 0.036, 0.022, 0.010];
            let i = ((t * 5.0) as usize).min(4);
            lerp(R[i], R[i + 1], t * 5.0 - i as f32)
        };
        let half = Mesh::tube(&line, &thick, 10, &|_| hex(0x8F5638));
        join(vec![mirrored(&half), half])
    });
    rig.add(&whole, place, Paint::SOFT, cam);
}

/// A little paper umbrella; its origin is where its stick meets the paper, the stick goes down.
pub fn umbrella(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let paper = dyed!({
        let mut m = Mesh::default();
        for k in 0..8 {
            let (a, dye) = (k as f32 / 8.0 * TAU, hex(if k % 2 == 0 { 0xFF8C86 } else { 0xFFF3DC }));
            // Between its ribs the paper hangs in.
            let point = |u: f32, v: f32| {
                let r = 0.165 * u * (1.0 - 0.10 * (v * PI).sin() * u);
                let (s, c) = (a + v * TAU / 8.0).sin_cos();
                vec3(s * r, 0.062 * (1.0 - u * u) - 0.02 * u - 0.012 * (v * PI).sin() * u, c * r)
            };
            m.append(&sheet(&[0.02, 0.5, 1.0], 3, &|u, v| point(u, v), &|_, _| dye));
        }
        m.append(&egg(vec3(0.0, 0.066, 0.0), Vec3::splat(0.014), 3, hex(0xFF8C86)));
        m.append(&Mesh::tube(&[vec3(0.0, -0.24, 0.0), vec3(0.0, 0.05, 0.0)], &|_| 0.0095, 6, &|_| hex(0xE9BF85)));
        m
    });
    add(rig, &paper, place, Paint::SOFT, cam);
}

// ---- soap bubbles ----

/// A bubble wand: its origin is in the middle of the ring, which looks towards +z; the stick hangs down from it.
pub fn wand(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let wand = dyed!({
        let (pink, straw) = (hex(0xFF8FA8), hex(0xFFD27A));
        let ring: Vec<Vec3> = (0..=22).map(|i| Vec2::from_angle(i as f32 / 22.0 * TAU - PI * 0.5).extend(0.0) * WAND_RING).collect();
        let mut m = Mesh::tube(&ring, &|_| 0.019, 7, &|_| pink);
        m.append(&egg(vec3(0.0, -WAND_RING, 0.0), Vec3::splat(0.030), 4, pink));
        m.append(&Mesh::tube(&[vec3(0.0, -WAND_RING, 0.0), vec3(0.0, -WAND, 0.0)], &|_| 0.0165, 8, &|_| straw));
        m.append(&egg(vec3(0.0, -WAND, 0.0), Vec3::splat(0.032), 4, pink));
        m
    });
    add(rig, &wand, place, Paint::SATIN, cam);
}
/// How wide its ring is (the radius), and how far it is from there to the end of the stick.
pub const WAND_RING: f32 = 0.125;
pub const WAND: f32 = 0.82;

/// A soap bubble in the picture: hardly there in the middle, with a shimmering hem and a dusky line around it, so that it
/// can be seen on any wallpaper. `mid`, `half`: pixels. `neck`: somebody's head is in it, so it is open below: how far
/// down from the middle, how wide to each side, how far its front edge hangs down.
pub fn soap(c: &mut Canvas, mid: Vec2, half: Vec2, t: f32, neck: Option<Vec3>) {
    const DUSK: u32 = 0x8089BE;
    let r = half.min_element();
    let (hem, line) = ((0.17 * r).clamp(2.2, 11.0), (0.016 * r).clamp(0.9, 1.5));
    // The window that glints in it: how thick, half how long.
    let (thick, long) = ((1.1 / r).max(0.050), 0.36);
    c.wash(mid, half.max_element() + 1.5, |p| {
        let q = p / half;
        let d2 = q.length_squared();
        if d2 > (1.0 + 1.0 / r).powi(2) {
            return (0, 0.0);
        }
        // How far it is to the edge, or to the edge around the neck.
        let mut edge = f32::MAX;
        if let Some(n) = neck {
            let k = 1.0 - (p.x / n.y).powi(2);
            edge = n.x + n.z * k.max(0.0).sqrt() - p.y;
            if edge < -0.5 {
                return (0, 0.0);
            }
        }
        if d2 < 0.42 && edge > hem {
            return (0xDDEBFF, 0.075);
        }
        let d = d2.sqrt();
        let n = q / d.max(1e-3);
        let near = edge.min((1.0 - d) * r);
        // Pink, blue and green run around in it.
        let hue = 1.0 + (2.3 * n.x - 1.7 * n.y + 0.9 * t + 1.6 * d).sin();
        let film = if hue < 1.0 { mix(0xFFA6CF, 0xA9C6FF, hue) } else { mix(0xA9C6FF, 0x9FF0D2, hue - 1.0) };
        let k = (1.0 - near / hem).clamp(0.0, 1.0);
        let (mut rgb, mut a) = (film, 0.075 + 0.52 * k * k);
        // The line around it.
        let l = (line + 0.5 - near).clamp(0.0, 1.0);
        (rgb, a) = (mix(rgb, DUSK, l), lerp(a, 0.72, l));
        let mut light = |ray: Vec2, at: f32, long: f32, thick: f32, bright: f32| {
            let along = (2.0 - 2.0 * n.dot(ray)).max(0.0).sqrt() * at;
            let far = vec2((along - long).max(0.0), d - at).length();
            let g = ((thick - far) * r + 0.5).clamp(0.0, 1.0) * bright;
            (rgb, a) = (mix(rgb, 0xFFFFFF, g), lerp(a, 0.96, g));
        };
        light(vec2(-0.62, -0.785), 0.74, long, thick, 1.0);
        if r > 14.0 {
            light(vec2(-0.93, -0.36), 0.74, 0.02, thick * 0.9, 1.0);
            light(vec2(0.62, 0.785), 0.80, 0.20, thick * 0.55, 0.6);
        }
        (rgb, a * (near + 0.5).clamp(0.0, 1.0))
    });
}

/// What is left of a bubble in the moment after it has burst: a ring of fine drops. `t`: seconds since then, up to `BURST`.
pub fn burst(c: &mut Canvas, mid: Vec2, r: f32, unit: f32, t: f32) {
    let k = part(0.0, BURST, t);
    if k >= 1.0 {
        return;
    }
    let (n, far) = (if r > 0.3 * unit { 16 } else { 7 }, r * (1.0 + 0.22 * k * (2.0 - k)) + 0.05 * unit * k);
    for i in 0..n {
        let big = [1.0, 0.6, 0.8][i % 3] * (1.0 - 0.8 * k) * if r > 0.3 * unit { 1.5 } else { 1.0 };
        let at = mid + Vec2::from_angle((i as f32 + 0.3 * (i % 2) as f32) / n as f32 * TAU + 0.5) * far * (1.0 + 0.05 * (i % 3) as f32) + vec2(0.0, 2.4 * unit * t * t);
        let dot = (0.021 * unit * big).max(0.7);
        c.shape(at, dot + 3.0, ink(0x7F9FD6, 0.75 * (1.0 - k)), |p| p.length() - dot - 0.012 * unit);
        c.shape(at, dot + 1.0, ink(0xF4FAFF, 1.0 - 0.5 * k), |p| p.length() - dot);
    }
}
pub const BURST: f32 = 0.34;

// ---- the egg it looks after for a friend ----

/// How high it is, and half as wide.
pub const EGG: f32 = 0.60;
pub const EGG_WIDE: f32 = 0.235;
/// How high up it breaks.
pub const EGG_RIM: f32 = 0.345;
const WAIST: f32 = 0.25;
/// The corners of its crack: so many, and how high each is (1 at the top of the egg).
const TEETH: usize = 22;
fn tooth(i: usize) -> f32 {
    const UP: [f32; TEETH] = [
        1.0, -0.8, 0.7, -1.0, 0.9, -0.5, 1.0, -0.9, 0.5, -1.0, 0.8, -0.7, 1.0, -0.6, 0.6, -1.0, 0.9, -0.8, 0.5, -0.9, 1.0, -0.7,
    ];
    0.585 + 0.042 * UP[i % TEETH]
}
/// In front there is a corner in the middle.
fn turn(i: usize) -> f32 {
    i as f32 / TEETH as f32 * TAU
}

/// A spot of its shell, and which way that faces. `up`: 0 at its foot, 1 at its top; `deep`: so far in.
fn shell(turn: f32, up: f32, deep: f32) -> (Vec3, Vec3) {
    let ((s, c), (x, z)) = ((up * PI).sin_cos(), turn.sin_cos());
    let high = if c > 0.0 { WAIST } else { EGG - WAIST };
    let r = EGG_WIDE * s * (1.0 - 0.09 * (-c).max(0.0).powi(2));
    let n = vec3(x * r / EGG_WIDE.powi(2), -c / high, z * r / EGG_WIDE.powi(2)).normalize();
    (vec3(r * x, WAIST - c * high, r * z) - n * deep, n)
}

/// Corners in rows; every triangle is turned to where its first corner faces.
fn knit(rows: &[Vec<(Vec3, Vec3)>], colour: &dyn Fn(Vec3) -> Vec3) -> Mesh {
    let mut m = Mesh::default();
    for (p, n) in rows.iter().flatten() {
        m.pos.push(*p);
        m.nrm.push(*n);
        m.col.push(colour(*p));
    }
    let w = rows[0].len() as u32;
    for j in 0..rows.len() as u32 - 1 {
        for i in 0..w - 1 {
            let (a, b) = (j * w + i, (j + 1) * w + i);
            for [i, j, k] in [[a, a + 1, b + 1], [a, b + 1, b]] {
                let [p, q, r] = [i, j, k].map(|i| m.pos[i as usize]);
                let out = (q - p).cross(r - p).dot(m.nrm[i as usize]);
                if out.abs() > 1e-9 {
                    m.idx.extend(if out > 0.0 { [i, j, k] } else { [i, k, j] });
                }
            }
        }
    }
    m
}

/// One half of it: the outside; what is seen when it is open.
fn half_egg(upper: bool) -> [Vec<Mesh>; 2] {
    let far = if upper { 1.0 } else { 0.0 };
    let rows = |n: usize, deep: f32, side: f32| -> Vec<Vec<(Vec3, Vec3)>> {
        let row = |j: usize| (0..=TEETH).map(|i| {
            let (p, n) = shell(turn(i), lerp(far, tooth(i), j as f32 / n as f32), deep);
            (p, n * side)
        }).collect();
        (0..=n).map(row).collect()
    };
    const DEEP: f32 = 0.018;
    let blue = |p: Vec3| hex(0x9CD3D6).lerp(hex(0xCFECE7), smooth(0.02, 0.50, p.y));
    let mut out = vec![knit(&rows(6, 0.0, 1.0), &blue)];
    // Freckles.
    let mut spots = Mesh::default();
    let mut r = crate::util::Rng::new(5);
    for i in 0..26 {
        let (t, up) = (i as f32 * 2.4 + r.range(-0.3, 0.3), r.range(0.14, 0.92));
        let size = r.range(0.009, 0.021);
        if (up > 0.585) != upper || (up - 0.585).abs() < 0.085 {
            continue;
        }
        let round = (EGG_WIDE * (up * PI).sin()).max(0.05);
        let rim = (0..=7).map(|k| {
            let d = Vec2::from_angle(k as f32 / 7.0 * TAU) * size * vec2(1.0, 0.8);
            shell(t + d.x / round, up + d.y / (PI * 0.3), -0.0025)
        }).collect::<Vec<_>>();
        spots.append(&knit(&[vec![shell(t, up, -0.0025); 8], rim], &|_| hex(0xB79C7B)));
    }
    out.push(spots);
    let (edge, inner) = (rows(6, 0.0, 1.0).pop().unwrap_or_default(), rows(5, DEEP, -1.0));
    let flat = |r: &[(Vec3, Vec3)]| r.iter().map(|q| (q.0, if upper { -Vec3::Y } else { Vec3::Y })).collect::<Vec<_>>();
    let broken = knit(&[flat(&edge), flat(&inner[5])], &|_| hex(0xFFFDF6));
    [out, vec![knit(&inner, &|_| hex(0xFFF3DC)), broken]]
}

/// It stands on its origin. `cracks`: how much of the crack runs around it, 0 to 3; `lid`: its upper half has come off,
/// and is so far from where it fits.
pub fn duck_egg(rig: &mut Rig, place: &Affine3A, cracks: usize, lid: Option<&Affine3A>, cam: &Cam) {
    thread_local! {
        static HALVES: [[Vec<Mesh>; 2]; 2] = [half_egg(false), half_egg(true)];
        static CRACK: [Mesh; 3] = [(0, 3), (3, 8), (8, 11)].map(|(from, to)| {
            let mut m = Mesh::default();
            // To the right and to the left of the middle.
            for side in [0, 1] {
                let row = |wide: f32| (from..=to).map(|i| {
                    let i = if side == 0 { i } else { TEETH - i };
                    shell(turn(i), tooth(i) + wide, -0.002)
                }).collect::<Vec<_>>();
                m.append(&knit(&[row(-0.008), row(0.008)], &|_| hex(0x6A564A)));
            }
            m
        });
    }
    let top = lid.map_or(*place, |l| *place * *l);
    HALVES.with(|h| {
        for (half, place) in h.iter().zip([place, &top]) {
            add(rig, &half[0], place, Paint::SATIN, cam);
            if lid.is_some() {
                add(rig, &half[1], place, Paint::SOFT, cam);
            }
        }
    });
    if lid.is_none() {
        CRACK.with(|c| add(rig, &c[..cracks.min(3)], place, Paint::SOFT, cam));
    }
}

/// A grain of sweet corn, its pale tip down; origin in its middle, as high as `KERNEL`.
pub fn kernel(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let grain = once!(Mesh::carve(
        &|p| {
            let crown = ellipsoid(p, vec3(0.0, 0.022, 0.0), vec3(0.098, 0.088, 0.066));
            // A dent on top, as all of them have.
            let dent = ellipsoid(p, vec3(0.0, 0.128, 0.0), vec3(0.050, 0.030, 0.045));
            smax(smin(crown, ellipsoid(p, vec3(0.0, -0.070, 0.0), vec3(0.042, 0.046, 0.036)), 0.05), -dent, 0.03)
        },
        Vec3::ZERO,
        vec3(0.9, 1.0, 0.7),
        7,
        0.05,
        &|p, _| hex(0xFFF0C4).lerp(hex(0xFFC83A), smooth(-0.095, -0.035, p.y)),
    ));
    rig.add(&grain, place, Paint::GLOSSY, cam);
}
pub const KERNEL: f32 = 0.22;

// ---- the flower ----

/// How high the earth is in the pot.
pub const EARTH: f32 = 0.250;

fn earth(rgb: u32) -> Mesh {
    lathe(&[vec2(0.158, 0.238), vec2(0.105, 0.250), vec2(0.0, 0.256)], 18, &|_| hex(rgb))
}
/// A flower pot, standing on its origin. `wet`: its earth has just been watered, 0 to 1.
pub fn pot(rig: &mut Rig, place: &Affine3A, wet: f32, cam: &Cam) {
    let pot = dyed!({
        let (clay, edge) = (hex(0xEE9F74), hex(0xF6B48C));
        let line = [
            (0.0, 0.0), (0.108, 0.0), (0.122, 0.014), (0.152, 0.186), (0.152, 0.190), (0.176, 0.192), (0.186, 0.204), (0.188, 0.262), (0.180, 0.276), (0.166, 0.276),
            (0.160, 0.262), (0.157, 0.235),
        ];
        let line: Vec<Vec2> = line.iter().map(|p| vec2(p.0, p.1)).collect();
        lathe(&line, 24, &|i| match i {
            3 => shaded(clay, 0.6),
            0..=3 => clay,
            4 => shaded(clay, 0.6),
            _ => edge,
        })
    });
    let (dry, damp) = (once!(earth(0x8A6248)), once!(earth(0x5E3F30)));
    add(rig, &pot, place, Paint::SATIN, cam);
    // The dark spot grows.
    rig.add(&dry, place, Paint::SOFT, cam);
    if wet > 0.02 {
        rig.add(&damp, &at(place, vec3(0.0, 0.008, 0.0), Quat::IDENTITY, vec3(wet, 1.0, wet)), Paint::SOFT, cam);
    }
}

/// A watering can; origin at the top of its handle, its spout to the right.
pub fn can(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    let can = dyed!({
        let (blue, light) = (hex(0x86C1F2), hex(0xC4E3FB));
        let line = [(0.0, 0.0), (0.112, 0.0), (0.124, 0.012), (0.112, 0.150), (0.106, 0.164), (0.096, 0.164), (0.094, 0.150), (0.094, 0.120), (0.0, 0.120)];
        let line: Vec<Vec2> = line.iter().map(|p| vec2(p.0, p.1)).collect();
        let mut m = lathe(&line, 20, &|i| if i == 4 || i == 5 { light } else if i > 6 { shaded(blue, 0.35) } else { blue });
        m.append(&Mesh::tube(&bent(&[vec3(0.100, 0.045, 0.0), vec3(0.185, 0.095, 0.0), vec3(0.255, 0.205, 0.0)], 3), &|t| 0.028 - 0.010 * t, 8, &|_| blue));
        let rose = lathe(&[vec2(0.0, -0.004), vec2(0.017, 0.0), vec2(0.048, 0.034), vec2(0.048, 0.044), vec2(0.0, 0.050)], 14, &|i| if i < 3 { blue } else { light });
        m.append(&moved(rose, vec3(0.249, 0.195, 0.0), Quat::from_rotation_z(-0.60)));
        m.append(&Mesh::tube(&bent(&[vec3(0.092, 0.150, 0.0), vec3(0.030, 0.270, 0.0), vec3(-0.110, 0.262, 0.0), vec3(-0.190, 0.160, 0.0), vec3(-0.108, 0.060, 0.0)], 4), &|_| 0.017, 7, &|_| light));
        moved(m, vec3(0.040, -0.272, 0.0), Quat::IDENTITY)
    });
    add(rig, &can, place, Paint::SATIN, cam);
}
/// Where the water comes out of it.
pub const SPOUT: Vec3 = vec3(0.318, -0.036, 0.0);

/// The kinds of flowers it may get.
pub const FLOWERS: usize = 3;

struct Bloom {
    petals: usize,
    /// Length and width of a petal, how far it lies back when it is open (0 up, 1.57 flat).
    size: Vec2,
    lies: f32,
    rgb: [u32; 2],
    heart: (f32, u32),
}
const BLOOMS: [Bloom; FLOWERS] = [
    Bloom { petals: 6, size: vec2(0.150, 0.160), lies: 1.25, rgb: [0xFF8FA8, 0xFFCDD3], heart: (0.062, 0xFFC63C) },
    Bloom { petals: 6, size: vec2(0.150, 0.150), lies: 1.20, rgb: [0x7FB2FA, 0xDCEBFF], heart: (0.056, 0xFFD45E) },
    Bloom { petals: 12, size: vec2(0.130, 0.085), lies: 1.35, rgb: [0xFFC933, 0xFFA92E], heart: (0.086, 0x8A5638) },
];

/// Stands up along y, its inner side towards +z; round at its end.
fn petal(b: &Bloom) -> Mesh {
    let (out, base) = (hex(b.rgb[0]), hex(b.rgb[1]));
    let high = |v: f32| 1.0 - (1.0 - v).powf(1.7);
    sheet(
        &[0.0, 0.5, 1.0],
        7,
        &|u, v| {
            let (y, x) = (high(v), (u - 0.5) * 2.0);
            let wide = lerp(0.30, 1.0, smooth(0.0, 0.6, y)) * (1.0 - part(0.6, 1.0, y).powi(2)).sqrt();
            vec3(x * wide * b.size.y * 0.5, y * b.size.x, 0.20 * b.size.y * x * x - 0.18 * b.size.x * (y * PI).sin())
        },
        &|_, v| base.lerp(out, smooth(0.05, 0.55, high(v))),
    )
}

/// The head of a flower: origin where the stalk ends, it opens towards +y. `open`: 0 a bud, 1 in full bloom.
pub fn bloom(rig: &mut Rig, place: &Affine3A, kind: usize, open: f32, cam: &Cam) {
    thread_local!(static PARTS: Vec<[Rc<Mesh>; 2]> = BLOOMS.iter().map(|b| {
        let r = b.heart.0;
        let heart = lathe(&[vec2(0.0, -0.012), vec2(r * 0.8, -0.006), vec2(r, r * 0.22), vec2(r * 0.7, r * 0.52), vec2(0.0, r * 0.62)], 14, &|_| hex(b.heart.1));
        [Rc::new(petal(b)), Rc::new(heart)]
    }).collect());
    let (b, [petal, heart]) = (&BLOOMS[kind % FLOWERS], PARTS.with(|p| p[kind % FLOWERS].clone()));
    let small = lerp(0.62, 1.0, open);
    for k in 0..b.petals {
        // Two rings, one behind the other; in the bud they lean together.
        let inner = (k % 2) as f32;
        let (round, lies) = (Quat::from_rotation_y(k as f32 / b.petals as f32 * TAU), lerp(-0.16, b.lies - 0.14 * inner, open));
        let foot = round * vec3(0.0, 0.004 * inner, -b.heart.0 * 0.75 * lerp(0.4, 1.0, open));
        rig.add(&petal, &at(place, foot, round * Quat::from_rotation_x(-lies), vec3(lerp(0.75, 1.0, open), small, 1.0)), Paint::SOFT, cam);
    }
    rig.add(&heart, &at(place, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(lerp(0.4, 1.0, open))), Paint::SOFT, cam);
}

/// How high the stalk is when it has grown so far.
pub fn stalk(grown: f32) -> f32 {
    const H: [f32; 8] = [0.0, 0.085, 0.150, 0.230, 0.315, 0.390, 0.450, 0.480];
    let i = (grown.max(0.0) as usize).min(6);
    lerp(H[i], H[i + 1], (grown - i as f32).clamp(0.0, 1.0))
}

/// What grows in the pot, its origin on the earth. `grown`: 0 only a seed, 1 a sprout, 6 a fat bud, 7 there is room for
/// what was in it. `lean`: the top is this far to the side. Tells where a flower goes, and how large that is by then.
pub fn plant(rig: &mut Rig, place: &Affine3A, grown: f32, lean: f32, cam: &Cam) -> (Affine3A, f32) {
    let stem = once!({
        let line: Vec<Vec3> = (0..=6).map(|i| i as f32 / 6.0).map(|y| vec3(0.0, y, 0.0)).collect();
        Mesh::tube(&line, &|t| 0.017 - 0.004 * t, 7, &|t| hex(0x6FB65A).lerp(hex(0x8CCB6A), t))
    });
    // Round like a spoon, along x.
    let leaf = once!(sheet(
        &[0.0, 0.5, 1.0],
        8,
        &|u, v| {
            let (x, z) = (0.5 - 0.5 * (v * PI).cos(), (u - 0.5) * 2.0);
            vec3(x, 0.60 * x - 0.42 * x * x + 0.08 * z * z, z * (0.31 * (v * PI).sin() + 0.02))
        },
        &|u, v| hex(0x7CC463).lerp(hex(0xB6E38C), smooth(0.5, 0.0, (u - 0.5).abs()) * smooth(1.0, 0.0, v)),
    ));
    let bud = once!(egg(vec3(0.0, 0.045, 0.0), vec3(0.045, 0.062, 0.045), 5, hex(0x86C66A)));
    // Leaning: the whole plant is sheared, its foot stays.
    let mut skew = *place;
    skew.matrix3.y_axis += place.matrix3.x_axis * (lean / 0.5);
    let h = stalk(grown);
    let top = at(&skew, vec3(0.0, h - 0.004, 0.0), Quat::from_rotation_x(0.75 * smooth(5.6, 6.6, grown)), Vec3::ONE);
    if grown <= 0.02 {
        return (top, 0.0);
    }
    let fat = lerp(0.8, 1.25, part(1.0, 6.0, grown));
    rig.add(&stem, &at(&skew, Vec3::ZERO, Quat::IDENTITY, vec3(fat, h, fat)), Paint::SOFT, cam);
    // Pairs of leaves: when they come out, how high, how big, turned how far. Their upper sides look at us, or there would be
    // nothing but edges to see.
    for (when, y, size, turn) in [(0.2, 0.082f32, 0.150, 0.0), (1.9, 0.150, 0.175, 0.35), (3.2, 0.245, 0.170, -0.30)] {
        let out = smooth(when, when + 1.0, grown);
        for (side, up) in [(0.0, 1.0), (PI, -1.0)] {
            if out > 0.02 {
                let turn = Quat::from_rotation_y(turn + side) * Quat::from_rotation_x(0.95 * up);
                let foot = vec3(0.0, (y + 0.012 * up).min(h * 0.96), 0.0);
                rig.add(&leaf, &at(&skew, foot, turn, Vec3::splat(size * out)), Paint::SOFT, cam);
            }
        }
    }
    let fat = smooth(4.0, 5.6, grown);
    if fat > 0.02 {
        // Its green cup stays under the petals.
        let cup = 1.0 - 0.45 * smooth(5.0, 6.0, grown);
        rig.add(&bud, &at(&top, Vec3::ZERO, Quat::IDENTITY, vec3(lerp(0.75, 1.0, cup), cup, lerp(0.75, 1.0, cup)) * fat), Paint::SOFT, cam);
    }
    (at(&top, vec3(0.0, 0.030, 0.0), Quat::IDENTITY, Vec3::ONE), if grown > 5.0 { lerp(0.55, 1.0, smooth(5.0, 6.6, grown)) } else { 0.0 })
}

// ---- for looking at them ----

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// `with`: the name of a toy; "pot:5" or "bloom:2": when it has grown so far, of the second kind.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (what, k) = with.split_once(':').map_or((with.to_string(), None), |(a, b)| (a.to_string(), b.parse::<f32>().ok()));
    Box::new(move |rig, cam, t| {
        let mut put = |x: f32, y: f32, size: f32, turn: Quat| {
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, vec3(x, y, 0.0));
            draw(&what, k, rig, &place, t, cam);
        };
        // Large, from the front and going round; as large as life.
        put(-1.4, 1.0, 4.0, Quat::from_rotation_x(0.25));
        put(1.0, 1.0, 4.0, Quat::from_rotation_y(t * 1.3 + 0.6));
        put(2.6, 2.6, 1.0, Quat::from_rotation_y((t * 1.1).sin() * 0.6));
    })
}

fn draw(what: &str, k: Option<f32>, rig: &mut Rig, place: &Affine3A, t: f32, cam: &Cam) {
    let wave = 0.5 - 0.5 * (t * 3.0).cos();
    match what {
        "book" => {
            book(rig, place, [0.35, 0.0], vec2((t * 1.7).sin(), 0.0), [k.unwrap_or(0.0), 0.0], 0, cam);
            page(rig, place, 0.35, wave, cam);
        }
        "mug" => mug(rig, place, 1.0 - wave, cam),
        "moustache" => moustache(rig, place, cam),
        "umbrella" => umbrella(rig, place, cam),
        "wand" => wand(rig, place, cam),
        "egg" => match k {
            Some(n) => duck_egg(rig, place, n as usize, None, cam),
            None => duck_egg(rig, place, 3, Some(&Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.5 * wave), vec3(0.2, 0.25, 0.0) * wave)), cam),
        },
        "kernel" => kernel(rig, place, cam),
        "can" => can(rig, place, cam),
        "pot" => {
            pot(rig, place, wave, cam);
            let grown = k.unwrap_or(t);
            let (top, size) = plant(rig, &at(place, vec3(0.0, EARTH, 0.0), Quat::IDENTITY, Vec3::ONE), grown, 0.0, cam);
            if size > 0.0 {
                bloom(rig, &(top * Affine3A::from_scale(Vec3::splat(size))), 0, smooth(6.0, 7.0, grown), cam);
            }
        }
        "bloom" => bloom(rig, place, k.unwrap_or(0.0) as usize, wave, cam),
        _ => butterfly(rig, place, wave, cam),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever has never read in it with them sees the book it has always had: the same corners, at the same places, in the same colours.
    #[test]
    fn unread_the_book_is_as_it_was() {
        // This is how it was made before there were any bites.
        let (blue, light, cream) = (hex(0x7FB9EE), hex(0xB9DDFA), hex(0xFFF6E0));
        let half = vec2(BOOK.x * 0.5, BOOK.y);
        let cover = moved(plate(&round_rect(half, 0.05, 3), 0.014, 0.008, blue), vec3(half.x, 0.0, 0.0), Quat::IDENTITY);
        let pages = moved(plate(&round_rect(half - vec2(0.012, 0.020), 0.03, 2), 0.022, 0.003, hex(PAPER)), vec3(half.x - 0.008, 0.0, -0.035), Quat::IDENTITY);
        let eye = lathe(&[(0.166, 0.0), (0.158, 0.014), (0.098, 0.030), (0.0, 0.030)].map(|p| vec2(p.0, p.1)), 18, &|_| cream);
        let ear = |size: f32, n: usize| {
            let line = [vec2(0.02, 0.0), vec2(0.150, 0.0), vec2(0.168, 0.075), vec2(0.158, 0.148), vec2(0.132, 0.152), vec2(0.060, 0.075)].map(|p| p * size);
            closed(&line, n)
        };
        let ears = [(ear(1.0, 3), 0.013, 0.0, vec2(0.238, BOOK.y - 0.045), blue), (ear(0.55, 2), 0.008, 0.010, vec2(0.304, BOOK.y - 0.004), light)]
            .map(|(line, half, z, p, dye)| moved(plate(&line, half, 0.006, dye), p.extend(z), Quat::IDENTITY));
        let mut was = join(vec![cover, pages, moved(eye, OWL.extend(0.012), Quat::from_rotation_x(PI * 0.5))]);
        ears.iter().for_each(|e| was.append(e));
        let now = half_book(VOLUMES[0], 0);
        assert!(was.pos == now.pos && was.nrm == now.nrm && was.col == now.col && was.idx == now.idx);
        assert_eq!([0x5E9BD6, 0x9CCBF5], [VOLUMES[0][2], VOLUMES[0][3]]);
    }

    /// Every time there is one bite more, where the last one was not; the rest of it is left alone, and no bite reaches the owl.
    #[test]
    fn every_time_one_bite_more() {
        let (half, corner) = (vec2(BOOK.x * 0.5, BOOK.y), vec2(BOOK.x * 0.5, -BOOK.y));
        let whole = round_rect(half, 0.05, 3);
        let holds = |line: &[Vec2], p: Vec2| (0..line.len()).filter(|&i| {
            let (a, b) = (line[i], line[(i + 1) % line.len()]);
            (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
        }).count() % 2 == 1;
        // In the middle of each of them, a little way into the cover.
        let bite = |k: u32| {
            let far = NEXT * k.div_ceil(2) as f32 + 0.010;
            corner + match (k, k % 2) { (0, _) => vec2(-0.025, 0.025), (_, 1) => vec2(-0.025, far), _ => vec2(-far, 0.025) }
        };
        for n in 0..BITES {
            let line = bitten(&whole, corner, n);
            for k in 0..BITES {
                assert_eq!(holds(&line, bite(k)), k >= n, "bite {k} of {n}");
            }
            assert!(line.iter().all(|p| p.x.abs() <= half.x + 1e-5 && p.y.abs() <= half.y + 1e-5), "{n}");
            assert!(line.iter().all(|p| p.distance(vec2(0.0, OWL.y)) > 0.17), "{n}: the owl is bitten");
        }
    }
}
