//! What people may dress it up in: eight things, each made once around the duck at rest, and from then on fastened to its skin.
//!
//! Every corner of a thing hangs on a few spots of the skin next to it and goes where they go, turned and squashed with the head (or with
//! the trunk): so it wobbles along, gives way when fingers draw at the cheek below it, and never comes off.
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Part, Rig};
use crate::shape::{ellipsoid, smin, sphere};
use crate::util::smooth;
use glam::{vec3, Affine3A, Mat3, Quat, Vec2, Vec3};
use std::cell::{Cell, RefCell};
use std::f32::consts::{PI, TAU};

pub const HAT: usize = 0;
pub const SCARF: usize = 1;
pub const GLASSES: usize = 2;
pub const BOW: usize = 3;
pub const BEANIE: usize = 4;
pub const PHONES: usize = 5;
pub const FLOWER: usize = 6;
pub const SHEEP: usize = 7;

/// How it sits at this moment.
#[derive(Clone, Copy, Debug)]
pub struct Sits {
    /// 0: not there; 1: on. (It swings past that when it is put on.)
    pub on: f32,
    /// Moved off its place, in the duck's axes at rest.
    pub by: Vec3,
    /// What turns on it (the flower, the bow) has turned so far; and its loose end has swung to the side, and up to us (radians).
    pub spin: f32,
    pub swing: Vec2,
}

/// So many spots of the skin hold a corner.
const HOLD: usize = 8;

/// One piece in one paint. `loose`: how much a corner goes along with what turns or swings.
struct Piece {
    mesh: Mesh,
    paint: Paint,
    loose: Vec<f32>,
    tied: Vec<[u16; HOLD]>,
}

struct Kit {
    what: usize,
    pieces: Vec<Piece>,
    /// The corners of the skin that are used, and where they are at rest.
    spots: Vec<(u32, Vec3)>,
    /// It grows out of here; and what is loose turns around this, about that.
    middle: Vec3,
    hinge: (Vec3, Vec3),
}
// (Two at most: that of our duck, and that of its guest. In a pond everybody has one: `room`.)
thread_local! {
    static KITS: RefCell<Vec<Kit>> = const { RefCell::new(Vec::new()) };
    static ROOM: Cell<usize> = const { Cell::new(2) };
}

/// So many of them are kept at a time: whoever draws a whole crowd would have to make each anew for every picture.
pub fn room(n: usize) {
    ROOM.set(n);
}

/// Nobody wears it any more: gives its room back.
pub fn forget() {
    KITS.with_borrow_mut(|k| *k = Vec::new());
}
/// It goes over the top of its head: the curl comes out of it.
pub fn lifts(what: usize) -> f32 {
    match what {
        HAT => 0.13,
        BEANIE => 0.14,
        SHEEP => 0.17,
        _ => 0.0,
    }
}
/// How high a collar lies around its neck: above its tail, behind.
fn collar(a: f32) -> f32 {
    0.845 - 0.085 * a.cos()
}
fn neck(what: usize) -> bool {
    matches!(what, SCARF | BOW)
}

pub fn draw(rig: &mut Rig, cam: &Cam, what: usize, s: &Sits) {
    if s.on <= 0.0 {
        return;
    }
    KITS.with_borrow_mut(|all| {
        let i = all.iter().position(|k| k.what == what).unwrap_or_else(|| {
            if all.len() >= ROOM.get() {
                all.remove(0);
            }
            all.push(Kit::make(rig.flesh(Part::Skin), what));
            all.len() - 1
        });
        let k = &all[i];
        let hook = if neck(what) { Hook::Chest } else { Hook::Crown };
        let (turn, axes) = (Mat3::from(rig.snug(hook).matrix3), Mat3::from(rig.hook(hook).matrix3));
        let skin: Vec<Vec3> = rig.now(Part::Skin, cam).collect();
        let now: Vec<Vec3> = k.spots.iter().map(|(i, rest)| skin[*i as usize] - turn * *rest).collect();
        for p in &k.pieces {
            let mut m = p.mesh.clone();
            for i in 0..m.pos.len() {
                let (mut at, loose) = (m.pos[i], p.loose[i]);
                if loose > 0.0 {
                    let q = Quat::from_axis_angle(k.hinge.1, s.spin * loose) * Quat::from_rotation_z(s.swing.x * loose) * Quat::from_rotation_x(-s.swing.y * loose);
                    at = k.hinge.0 + q * (at - k.hinge.0);
                    m.nrm[i] = q * m.nrm[i];
                }
                at = k.middle + (at - k.middle) * s.on + s.by;
                m.pos[i] = turn * at + p.tied[i].iter().map(|t| now[*t as usize]).sum::<Vec3>() / HOLD as f32;
                m.nrm[i] = axes * m.nrm[i];
            }
            rig.add(&m, &Affine3A::IDENTITY, p.paint.clone(), cam);
        }
    });
    let up = lifts(what) * smooth(0.5, 1.0, s.on);
    if up > 0.0 {
        rig.sprouts(Vec3::from(rig.hook(Hook::Crown).matrix3.y_axis) * up, cam);
    }
}

/// The skin at rest: how far out it is.
struct Bare<'a>(&'a Mesh);
impl Bare<'_> {
    fn out(&self, from: Vec3, way: Vec3) -> Vec3 {
        let way = way.normalize();
        let mut best = 0.0f32;
        for t in self.0.idx.chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| self.0.pos[i as usize] - from);
            let (u, v) = (b - a, c - a);
            let p = way.cross(v);
            let det = u.dot(p);
            if det.abs() < 1e-9 {
                continue;
            }
            let x = -a.dot(p) / det;
            let q = (-a).cross(u);
            let y = way.dot(q) / det;
            if x >= -1e-4 && y >= -1e-4 && x + y <= 1.0002 {
                best = best.max(v.dot(q) / det);
            }
        }
        from + way * best
    }
    /// Around its trunk at this height; 0 is the front, + the right of the picture.
    fn round(&self, y: f32, a: f32) -> Vec3 {
        self.out(vec3(0.0, y, 0.0), vec3(a.sin(), 0.0, a.cos()))
    }
}

fn red(c: u32, to: u32, k: f32) -> Vec3 {
    hex(c).lerp(hex(to), k.clamp(0.0, 1.0))
}

/// A net of `n` by `m` corners, closed around the first way (and, if `ring`, around the other one); its faces look outwards.
pub(super) fn net(n: usize, m: usize, ring: bool, at: &dyn Fn(usize, usize) -> (Vec3, Vec3)) -> Mesh {
    let (mut pos, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for j in 0..m {
        for i in 0..n {
            let (p, c) = at(i, j);
            pos.push(p);
            col.push(c);
        }
    }
    let w = n as u32;
    for j in 0..(if ring { m } else { m - 1 }) as u32 {
        for i in 0..w {
            let (a, b, up) = (j * w + i, j * w + (i + 1) % w, (j + 1) % m as u32 * w);
            idx.extend([a, b, up + (i + 1) % w, a, up + (i + 1) % w, up + i]);
        }
    }
    let mid = pos.iter().sum::<Vec3>() / pos.len() as f32;
    let full: f32 = idx.chunks_exact(3).map(|t| (pos[t[0] as usize] - mid).dot((pos[t[1] as usize] - mid).cross(pos[t[2] as usize] - mid))).sum();
    if full < 0.0 {
        idx.chunks_exact_mut(3).for_each(|t| t.swap(1, 2));
    }
    let mut o = Mesh::new(pos, idx);
    o.col = col;
    o
}
/// A band or a tube along a way: for 0 to 1 its middle, which way it is wide and which way thick, and half of how much.
pub(super) fn sweep(n: usize, sides: usize, ring: bool, way: &dyn Fn(f32) -> (Vec3, Vec3, Vec3), col: &dyn Fn(f32, f32) -> Vec3) -> Mesh {
    net(sides, n, ring, &|i, j| {
        let u = j as f32 / if ring { n } else { n - 1 } as f32;
        let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
        let (c, wide, thick) = way(u);
        (c + wide * cos + thick * sin, col(u, cos))
    })
}
/// A round thing, stretched along these axes.
fn ball(c: Vec3, x: Vec3, y: Vec3, z: Vec3, n: usize, col: &dyn Fn(Vec3) -> Vec3) -> Mesh {
    net(2 * n, n + 1, false, &|i, j| {
        let ((s, k), (r, h)) = ((i as f32 / n as f32 * PI).sin_cos(), (j as f32 / n as f32 * PI).sin_cos());
        let q = vec3(r * s, h, r * k);
        (c + x * q.x + y * q.y + z * q.z, col(q))
    })
}

impl Kit {
    fn make(skin: &Mesh, what: usize) -> Kit {
        let mut k = Kit { what, pieces: Vec::new(), spots: Vec::new(), middle: Vec3::ZERO, hinge: (Vec3::ZERO, Vec3::Z) };
        let bare = Bare(skin);
        match what {
            HAT => k.hat(&bare),
            SCARF => k.scarf(&bare),
            GLASSES => k.glasses(&bare),
            BOW => k.bow(&bare),
            BEANIE => k.beanie(&bare),
            PHONES => k.phones(&bare),
            FLOWER => k.flower(&bare),
            _ => k.sheep(&bare),
        }
        k.tie(skin);
        k
    }
    fn put(&mut self, mesh: Mesh, paint: Paint, loose: impl Fn(Vec3) -> f32) {
        let loose = mesh.pos.iter().map(|p| loose(*p)).collect();
        self.pieces.push(Piece { mesh, paint, loose, tied: Vec::new() });
    }
    fn tie(&mut self, skin: &Mesh) {
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for p in self.pieces.iter().flat_map(|p| &p.mesh.pos) {
            (low, high) = (low.min(*p), high.max(*p));
        }
        // (A collar lies on its shoulders: when it nods, the head goes over that.)
        let own = |p: &Vec3| !neck(self.what) || p.y < 0.84 && p.z > -0.62;
        let mut wide = 0.1;
        let near = loop {
            let near: Vec<(u32, Vec3)> = skin.pos.iter().enumerate().filter(|(_, p)| own(p) && p.cmpge(low - wide).all() && p.cmple(high + wide).all()).map(|(i, p)| (i as u32, *p)).collect();
            if near.len() >= HOLD {
                break near;
            }
            wide += 0.1;
        };
        for p in &mut self.pieces {
            // (What is stiff goes as one: the bow, the flower, what lies on its ears, the horns.)
            let small = match self.what {
                BOW => p.loose[0] > 0.0,
                FLOWER => true,
                PHONES | SHEEP => p.mesh.pos.iter().all(|q| q.x > 0.3) || p.mesh.pos.iter().all(|q| q.x < -0.3),
                _ => false,
            };
            let mid = if matches!(self.what, PHONES | SHEEP) { p.mesh.pos.iter().sum::<Vec3>() / p.mesh.pos.len() as f32 } else { self.middle };
            let mut one = None;
            p.tied = p.mesh.pos.iter().map(|q| {
                if let Some(one) = one {
                    return one;
                }
                let q = &if small { mid } else { *q };
                let mut best = [(f32::MAX, 0u16); HOLD];
                for (i, (_, s)) in near.iter().enumerate() {
                    let far = s.distance_squared(*q);
                    if far < best[HOLD - 1].0 {
                        let at = best.partition_point(|b| b.0 <= far);
                        best[at..].rotate_right(1);
                        best[at] = (far, i as u16);
                    }
                }
                let best = best.map(|b| b.1);
                one = small.then_some(best);
                best
            }).collect();
        }
        self.spots = near;
    }

    /// A cap over its skull: from its rim up. `mid`: the middle of the rim; `lean`: so far that leans back; the line of its side, from the
    /// rim to the top: how far out of the skin at the rim, how much of that is left, how high.
    fn cap(&mut self, bare: &Bare, mid: Vec3, lean: f32, line: &[Vec3], paint: Paint, more: &dyn Fn(f32, usize) -> Vec2, col: &dyn Fn(usize, usize) -> Vec3) {
        const N: usize = 72;
        let turn = Quat::from_rotation_x(-lean);
        let rim: Vec<(Vec3, f32)> = (0..N).map(|i| {
            let a = i as f32 / N as f32 * TAU;
            let way = turn * vec3(a.sin(), 0.0, a.cos());
            (way, bare.out(mid, way).distance(mid))
        }).collect();
        self.put(net(N, line.len(), false, &|i, j| {
            let (q, m) = (line[j], more(i as f32 / N as f32 * TAU, j));
            (mid + rim[i].0 * (rim[i].1 * q.y + q.x + m.x) + turn * Vec3::Y * (q.z + m.y), col(i, j))
        }), paint, |_| 0.0);
    }

    fn hat(&mut self, bare: &Bare) {
        let (mid, lean) = (vec3(0.0, 1.60, -0.03), 0.20);
        self.middle = mid + Vec3::Y * 0.1;
        // Its brim from below and from above, its crown.
        let mut line = vec![vec3(-0.03, 1.0, 0.02)];
        line.extend((0..9).map(|i| i as f32 / 8.0).map(|u| vec3(0.02 + 0.33 * u, 1.0, -0.015 - 0.07 * u * u)));
        line.push(vec3(0.367, 1.0, -0.070));
        line.extend((0..12).map(|i| 1.0 - i as f32 / 11.0).map(|u| vec3(0.03 + 0.325 * u, 1.0, 0.020 - 0.07 * u * u)));
        line.extend((1..16).map(|i| i as f32 / 15.0).map(|u| {
            let a = u * PI * 0.5;
            vec3(0.03 * (1.0 - u), a.cos().powf(0.62), 0.02 + 0.375 * a.sin().powf(0.85))
        }));
        let weave = |i: usize, j: usize| {
            let k = if (i / 2 + j) % 2 == 0 { 0.0 } else { 0.34 } + if j < 10 { 0.5 } else { 0.0 } + if j % 3 == 0 { 0.16 } else { 0.0 };
            red(0xF1D08A, 0xC08D45, k)
        };
        // (Nobody has ever kept one flat.)
        let waves = |a: f32, j: usize| if (1..22).contains(&j) { Vec2::new(0.0, smooth(0.05, 0.36, line[j].x) * (0.026 * (2.0 * a + 0.6).sin() + 0.014 * (5.0 * a).sin())) } else { Vec2::ZERO };
        self.cap(bare, mid, lean, &line, Paint::SOFT, &waves, &weave);
        let band = [vec3(0.02, 1.0, 0.012), vec3(0.052, 1.0, 0.018), vec3(0.052, 0.995, 0.06), vec3(0.052, 0.982, 0.105), vec3(0.02, 0.975, 0.112)];
        self.cap(bare, mid, lean, &band, Paint::SOFT, &|_, _| Vec2::ZERO, &|_, j| red(0x5E9C93, 0x3F7A74, if j == 2 { 0.0 } else { 0.5 }));
        // A few straws have other plans.
        let turn = Quat::from_rotation_x(-lean);
        for (a, up, long) in [(0.75f32, 0.2f32, 0.10f32), (0.92, -0.2, 0.07), (-1.2, 0.35, 0.09), (-0.35, -0.3, 0.06), (2.4, 0.2, 0.10)] {
            let way = turn * vec3(a.sin(), 0.0, a.cos());
            let from = bare.out(mid, way) + way * 0.34 - turn * Vec3::Y * 0.055 + turn * Vec3::Y * 0.026 * (2.0 * a + 0.6).sin();
            let line = [from, from + way * long * 0.5 + Vec3::Y * up * 0.03, from + way * long + Vec3::Y * up * 0.12];
            self.put(Mesh::tube(&line, &|u| 0.010 - 0.004 * u, 5, &|_| hex(0xDDB565)), Paint::GENTLE, |_| 0.0);
        }
    }

    fn scarf(&mut self, bare: &Bare) {
        self.middle = vec3(0.0, 0.80, 0.0);
        const N: usize = 96;
        let line: Vec<Vec3> = (0..N).map(|j| {
            let a = j as f32 / N as f32 * TAU;
            bare.round(collar(a), a)
        }).collect();
        let knit = |u: f32, edge: f32| {
            // Broad stripes, and the ribs of the wool.
            let cream = smooth(0.15, 0.35, (u * TAU).sin());
            red(0xD96A55, 0xF6E3C6, cream) * (0.90 + 0.10 * (u * TAU * 6.0).cos()) * (1.0 - 0.14 * edge.abs().powi(4))
        };
        self.put(sweep(N, 14, true, &|u| {
            let (j, a) = ((u * N as f32).round() as usize % N, u * TAU);
            let way = vec3(a.sin(), 0.0, a.cos());
            let fat = 1.0 + 0.10 * (3.0 * a + 0.5).sin() + 0.05 * (a * 24.0).cos();
            (line[j] + way * 0.035, (Vec3::Y - way * 0.10) * 0.098 * fat, way * 0.066 * fat)
        }, &|u, edge| knit(u * 7.0, edge)), Paint::SOFT, |_| 0.0);
        // The knot, a little to the side, and its two ends on the belly.
        let a = 0.42;
        let knot = bare.round(0.75, a) + vec3(f32::sin(a), 0.0, f32::cos(a)) * 0.075;
        self.hinge = (knot, Vec3::Z);
        self.put(ball(knot, vec3(0.088, 0.02, -0.03), vec3(-0.02, 0.088, 0.0), vec3(0.03, 0.0, 0.066), 10, &|q| hex(0xD96A55) * (0.88 + 0.12 * (q.x * 12.0).cos())), Paint::SOFT, |_| 0.0);
        for (lean, long, off) in [(-0.10f32, 0.40f32, 0.062f32), (0.40, 0.29, 0.048)] {
            let spot = |u: f32| {
                let (y, x) = (knot.y - 0.03 - long * u * lean.cos(), knot.x + long * u * lean.sin());
                let at = bare.out(vec3(0.0, y, 0.0), vec3(x, 0.0, (0.62f32 * 0.62 - x * x).max(0.04).sqrt()));
                vec3(x, y, at.z + off + 0.015 * u)
            };
            let across = vec3(lean.cos(), lean.sin(), -0.30 * lean.signum().abs()).normalize();
            let hangs = move |p: Vec3| smooth(knot.y - 0.02, knot.y - 0.25, p.y);
            self.put(sweep(26, 12, false, &|u| {
                let wide = 0.052 + 0.042 * smooth(0.0, 0.5, u);
                let end = if u >= 1.0 || u <= 0.0 { 0.3 } else { 1.0 };
                (spot(u), across * wide * if u >= 1.0 { 0.94 } else { 1.0 }, vec3(0.1, 0.0, 1.0) * 0.024 * end)
            }, &|u, edge| knit(u * 1.9 + 0.55, edge)), Paint::SOFT, hangs);
            for i in 0..5 {
                let from = spot(0.98) + across * (i as f32 - 2.0) * 0.038;
                let down = vec3((i as f32 - 2.0) * 0.006 + lean * 0.05, -0.062, 0.004);
                self.put(Mesh::tube(&[from, from + down * 0.5, from + down], &|u| 0.0135 - 0.004 * u, 6, &|_| hex(0xF6E3C6)), Paint::GENTLE, hangs);
            }
        }
    }

    fn glasses(&mut self, bare: &Bare) {
        let wire = |u: f32| red(0x7A4B33, 0x5A3425, 0.5 + 0.5 * (u * TAU).cos());
        let eye = |s: f32| {
            let [x, y] = [0.330 * s, 1.262];
            let at = bare.out(vec3(0.0, y, 0.0), vec3(x, 0.0, 0.62));
            // It faces a little less to the side than the eye below it.
            let out = vec3(at.x * 0.62, 0.02, at.z).normalize();
            (at + out * 0.075, out)
        };
        self.middle = vec3(0.0, 1.26, 0.66);
        for s in [1.0, -1.0] {
            let (at, out) = eye(s);
            let side = Vec3::Y.cross(out).normalize();
            let up = out.cross(side);
            self.put(sweep(44, 9, true, &|u| {
                let (sin, cos) = (u * TAU).sin_cos();
                let way = side * cos + up * sin;
                let mut p = at + side * cos * 0.208 + up * sin * 0.200;
                // Never through its skin.
                let low = bare.out(vec3(0.0, p.y, 0.0), vec3(p.x, 0.0, p.z));
                let (far, own) = (Vec2::new(low.x, low.z).length() + 0.024, Vec2::new(p.x, p.z).length());
                if own < far {
                    p = vec3(p.x * far / own, p.y, p.z * far / own);
                }
                (p, way * 0.0205, out * 0.0205)
            }, &|u, _| wire(u)), Paint::SATIN, |_| 0.0);
            // A glint on the glass: two short strokes, high up on one side.
            for (k, long) in [(0.0, 0.075), (0.050, 0.045)] {
                let mid = at + out * 0.012 + side * (0.098 + k) + up * (0.108 - k);
                let way = (side + up * -1.0).normalize() * long;
                let line = [mid - way * 0.5, mid, mid + way * 0.5];
                self.put(Mesh::tube(&line, &|u| 0.0085 * (u * PI).sin().max(0.2), 6, &|_| Vec3::ONE), Paint { glow: 0.5, ..Paint::GENTLE }, |_| 0.0);
            }
            // Back to where others have an ear.
            let from = at + side * s * 0.205 + up * 0.03;
            let line: Vec<Vec3> = (0..8).map(|i| i as f32 / 7.0).map(|u| {
                let a = f32::atan2(from.x.abs(), from.z) * (1.0 - u) + 1.75 * u;
                let y = from.y + 0.03 * u;
                let q = bare.round(y, a * s);
                let on = q + vec3(a.sin() * s, 0.0, a.cos()) * 0.018;
                from.lerp(on, smooth(0.0, 0.35, u))
            }).collect();
            self.put(Mesh::tube(&line, &|_| 0.0165, 7, &|_| wire(0.2)), Paint::SATIN, |_| 0.0);
        }
        let ((a, out), (b, _)) = (eye(1.0), eye(-1.0));
        let side = Vec3::Y.cross(out).normalize();
        let (a, z) = (a - side * 0.205 + Vec3::Y * 0.03, 0.03);
        let b = vec3(-a.x, a.y, b.z + a.z - b.z);
        let line: Vec<Vec3> = (0..9).map(|i| i as f32 / 8.0).map(|u| a.lerp(b, u) + vec3(0.0, 0.045, z) * (u * PI).sin()).collect();
        self.put(Mesh::tube(&line, &|_| 0.0205, 8, &|_| wire(0.0)), Paint::SATIN, |_| 0.0);
    }

    fn bow(&mut self, bare: &Bare) {
        const N: usize = 64;
        let line: Vec<Vec3> = (0..N).map(|j| bare.round(collar(j as f32 / N as f32 * TAU) + 0.015, j as f32 / N as f32 * TAU)).collect();
        self.put(sweep(N, 8, true, &|u| {
            let way = vec3((u * TAU).sin(), 0.0, (u * TAU).cos());
            (line[(u * N as f32).round() as usize % N] + way * 0.008, Vec3::Y * 0.030, way * 0.018)
        }, &|_, _| hex(0x3F6E8C)), Paint::SOFT, |_| 0.0);
        let mid = line[0] + Vec3::Z * 0.070;
        (self.middle, self.hinge) = (mid, (mid, Vec3::Z));
        for s in [1.0f32, -1.0] {
            self.put(sweep(24, 24, false, &|u| {
                let open = smooth(0.0, 0.85, u);
                let end = (1.0 - ((u - 0.80).max(0.0) / 0.20).powi(2)).max(0.0).sqrt();
                (mid + vec3(s * (0.015 + 0.235 * u), 0.008 * open, -0.035 * u * u), Vec3::Y * (0.038 + 0.088 * open) * end.max(0.02), vec3(0.0, 0.0, 0.030 + 0.030 * (u * PI).sin()) * end.max(0.02))
            }, &|u, edge| {
                // Folds run into the knot.
                let fold = (edge * 9.0).cos() * (1.0 - u) * 0.5 + 0.5 * (1.0 - u);
                red(0x6FA6C4, 0x3F6E8C, fold)
            }), Paint::SOFT, |_| 1.0);
        }
        self.put(ball(mid + Vec3::Z * 0.012, Vec3::X * 0.046, Vec3::Y * 0.056, Vec3::Z * 0.048, 9, &|q| red(0x5E97B6, 0x3F6E8C, q.x.abs())), Paint::SOFT, |_| 1.0);
    }

    fn beanie(&mut self, bare: &Bare) {
        let (mid, lean) = (vec3(0.0, 1.545, -0.04), 0.24);
        self.middle = mid + Vec3::Y * 0.12;
        let line: Vec<Vec3> = (0..22).map(|i| i as f32 / 21.0).map(|u| {
            let a = u * PI * 0.5;
            vec3(0.045 * (1.0 - u), a.cos().powf(0.80), 0.02 + 0.445 * a.sin())
        }).collect();
        let rib = |a: f32, j: usize| Vec2::new(0.012 * (24.0 * a).cos() * (1.0 - (j as f32 / 21.0).powi(3)), 0.0);
        self.cap(bare, mid, lean, &line, Paint::SOFT, &rib, &|i, j| {
            let snow = (7..10).contains(&j) && (i / 3 + j) % 2 == 0;
            if snow { hex(0xF7E8D2) } else { red(0x8E9FD0, 0x6377B0, 0.5 - 0.5 * (i as f32 / 72.0 * TAU * 24.0).cos()) }
        });
        let cuff: Vec<Vec3> = (0..12).map(|i| i as f32 / 11.0 * TAU).map(|a| vec3(0.030 - 0.042 * a.cos(), 1.0, 0.035 - 0.080 * a.sin())).collect();
        self.cap(bare, mid, lean, &cuff, Paint::SOFT, &|a, _| Vec2::new(0.010 * (18.0 * a).cos(), 0.0), &|i, _| red(0xF7E8D2, 0xDCC3A2, 0.5 - 0.5 * (i as f32 / 72.0 * TAU * 18.0).cos()));
    }

    fn phones(&mut self, bare: &Bare) {
        let mid = vec3(0.0, 1.25, -0.045);
        self.middle = vec3(0.0, 1.5, 0.0);
        let band: Vec<(Vec3, Vec3)> = (0..41).map(|i| (i as f32 / 20.0 - 1.0) * 1.56).map(|a| {
            let way = vec3(a.sin(), a.cos(), 0.0);
            (bare.out(mid, way) + way * 0.045, way)
        }).collect();
        self.put(sweep(41, 12, false, &|u| {
            let (at, way) = band[(u * 40.0).round() as usize];
            (at, Vec3::Z * 0.052, way * 0.030)
        }, &|u, _| red(0xF08C7C, 0xD96A5E, smooth(0.36, 0.0, (u - 0.5).abs()) * 0.4)), Paint::SATIN, |_| 0.0);
        for s in [1.0f32, -1.0] {
            let ear = bare.out(vec3(0.0, 1.21, -0.03), vec3(s, 0.0, 0.05));
            let (out, up) = (vec3(s, 0.0, 0.22).normalize(), Vec3::Y);
            let side = up.cross(out);
            self.put(ball(ear + out * 0.035, out * 0.070, up * 0.210, side * 0.190, 14, &|_| hex(0xFBEBD6)), Paint::SOFT, |_| 0.0);
            self.put(ball(ear + out * 0.095, out * 0.062, up * 0.170, side * 0.152, 14, &|q| red(0xF08C7C, 0xD96A5E, smooth(0.6, 0.2, q.x))), Paint::SATIN, |_| 0.0);
            self.put(ball(ear + out * 0.142, out * 0.022, up * 0.068, side * 0.062, 10, &|_| hex(0xFBEBD6)), Paint::SATIN, |_| 0.0);
        }
    }

    fn flower(&mut self, bare: &Bare) {
        let way = vec3(0.52, 0.34, 0.62);
        let at = bare.out(vec3(0.0, 1.35, 0.0), way);
        let out = vec3(0.42, 0.38, 0.80).normalize();
        let side = Vec3::Y.cross(out).normalize();
        let up = out.cross(side);
        let mid = at + out * 0.055;
        (self.middle, self.hinge) = (mid, (mid, out));
        for a in [-0.55f32, 2.75] {
            let way = side * a.cos() + up * a.sin();
            self.put(ball(at + way * 0.235 + out * 0.012, way * 0.115, out.cross(way) * 0.058, out * 0.018, 8, &|q| red(0x8DBB6B, 0x5F9350, q.z.abs() * 0.4 + 0.4 * smooth(0.25, 0.0, q.y.abs()))), Paint::SOFT, |_| 0.0);
        }
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU + PI / 2.0;
            let way = side * a.cos() + up * a.sin();
            self.put(ball(mid + way * 0.122 + out * (0.004 * (i % 2) as f32), way * 0.112, out.cross(way) * 0.098, out * 0.030 + way * 0.012, 11, &|q| red(0xE85D52, 0xC23A3A, smooth(0.35, -0.9, q.x))), Paint::SOFT, |_| 1.0);
        }
        self.put(ball(mid + out * 0.026, side * 0.066, up * 0.066, out * 0.036, 9, &|q| red(0xFFD369, 0xE9A73C, q.x.hypot(q.y).powi(3))), Paint::SOFT, |_| 1.0);
    }

    fn sheep(&mut self, bare: &Bare) {
        let mid = vec3(0.0, 1.62, -0.02);
        self.middle = mid;
        // Curls of wool all over the top of its head, as evenly as seeds lie in a flower.
        let mut wool: Vec<(Vec3, f32)> = Vec::new();
        const N: usize = 44;
        for i in 0..N {
            let (y, a) = (1.0 - 0.98 * (i as f32 + 0.5) / N as f32, i as f32 * 2.399_963);
            let r = (1.0 - y * y).sqrt();
            let way = vec3(r * a.sin(), y, r * a.cos());
            let low = way.y < 0.25;
            wool.push((bare.out(mid, way) + way * 0.028, if low { 0.100 } else { 0.115 } + 0.012 * (i as f32 * 1.7).sin()));
        }
        let skull = bare.out(mid, Vec3::X).x;
        let shape = |p: Vec3| wool.iter().fold(ellipsoid(p, mid, vec3(skull * 0.98, 0.30, skull * 0.98)), |d, (c, r)| {
            // (Most curls are far from there, and change nothing.)
            let near = d + 0.022 + r;
            if near < 0.0 || p.distance_squared(*c) < near * near { smin(d, sphere(p, *c, *r), 0.022) } else { d }
        });
        self.put(Mesh::carve(&shape, mid + Vec3::Y * 0.02, vec3(1.0, 0.7, 1.0), 26, 0.12, &|_, _| hex(0xEBCBA8)), Paint::SOFT, |_| 0.0);
        for s in [1.0f32, -1.0] {
            // Out of the wool, up, out, down and round again.
            let mid = vec3(0.79 * s, 1.60, 0.10);
            self.put(sweep(90, 14, false, &|u| {
                let turn = |u: f32| {
                    let (a, r) = (6.7 * u - 1.45, 0.205 - 0.135 * u);
                    mid + vec3(s * r * a.sin(), r * a.cos(), 0.16 * u)
                };
                let on = (turn(u + 0.004) - turn(u - 0.004)).normalize();
                let wide = Vec3::Z.cross(on).normalize_or(Vec3::Y);
                let r = (0.088 - 0.062 * u) * (1.0 + 0.045 * (u * TAU * 11.0).cos()) * if u >= 1.0 { 0.15 } else { 1.0 };
                (turn(u), wide * r, on.cross(wide) * r)
            }, &|u, _| red(0xD9AE79, 0xA9764A, 0.5 - 0.5 * (u * TAU * 11.0).cos() + 0.2 * u)), Paint::SOFT, |_| 0.0);
        }
    }
}
