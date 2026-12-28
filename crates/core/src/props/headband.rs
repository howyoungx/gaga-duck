//! The red headband. Whoever breaks a record ties it on, and wears it for the rest of that day whenever it plays.
//!
//! It is a narrow stripe of cloth. Every corner of it belongs to a spot of the skin and goes where that goes, however the head is
//! turned, squashed or stretched: so it can neither sink into it nor hang in the air.
use crate::mesh::Mesh;
use crate::pose::Pose;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Part, Rig};
use crate::shape::ellipsoid;
use crate::util::{part, smooth, Wob};
use glam::{Affine3A, Quat, Vec3};
use std::cell::RefCell;
use std::f32::consts::TAU;

/// It goes round the head below the curl, which stands in front of it and clear of it: high on the forehead, and lower behind.
/// The middle of that ring, and how far it leans back (radians).
const MIDDLE: Vec3 = Vec3::new(0.0, 1.50, 0.0);
const LEANS: f32 = 0.36;
/// Half as wide as it is, and how thick.
const HALF: f32 = 0.028;
const THICK: f32 = 0.016;
/// Where it is tied: on the left of the picture, just out of the way (radians from the front).
const TIED: f32 = -1.72;
const KNOT: Vec3 = Vec3::new(-0.70, 1.46, -0.10);
/// So many pieces make the ring.
const PIECES: usize = 48;
/// A warm red out of the shade of its beak, quieter than that; and that of its edges.
const RED: u32 = 0xDE6240;
const EDGE: u32 = 0xC04A2B;
/// Seconds: it is tied that fast.
const TIES: f32 = 0.45;

/// On its head, or on its way there.
#[derive(Default)]
pub struct Headband {
    /// 0: there is none; 1: it is tied.
    on: f32,
    /// How far its ends have swung out of their place, and where the knot was a moment ago.
    sway: Wob,
    was: Vec3,
}

impl Headband {
    /// `worn`: it plays, and this is the day.
    pub fn step(&mut self, dt: f32, worn: bool, pose: &Pose) {
        let knot = Rig::place(pose, KNOT);
        self.on = (self.on + if worn { dt } else { -2.0 * dt } / TIES).clamp(0.0, 1.0);
        let v = (knot - self.was) / dt.max(1e-3);
        self.was = knot;
        if self.on <= 0.0 {
            self.sway = Wob::default();
            return;
        }
        // Up they stay behind, down they fly; and to the side as well.
        let to = (0.22 * v.y - 0.16 * v.x).clamp(-0.7, 0.7);
        self.sway.step(to, 3.2, 0.32, dt);
    }

    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.on <= 0.0 {
            return;
        }
        KIT.with_borrow_mut(|k| {
            let k = k.get_or_insert_with(|| Kit::make(rig.flesh(Part::Skin)));
            // Once round the head, then the knot.
            let n = (PIECES as f32 * smooth(0.0, 0.75, self.on)).ceil() as usize;
            rig.add(&k.ring(rig, cam, n), &Affine3A::IDENTITY, Paint::SOFT, cam);
            let tied = smooth(0.70, 1.0, self.on) * (1.0 + 0.5 * (part(0.70, 1.0, self.on) * TAU * 0.5).sin());
            if tied > 0.0 {
                let at = rig.hook(Hook::Crown).matrix3;
                let knot = k.row(rig, cam, 0)[1];
                let place = |turn: Quat| Affine3A { matrix3: at * glam::Mat3A::from_quat(turn) * tied, translation: knot.into() };
                rig.add(&k.knot, &place(Quat::IDENTITY), Paint::SOFT, cam);
                for (i, rest) in [0.42f32, -0.62].into_iter().enumerate() {
                    let swing = rest + self.sway.x * [0.8, 1.1][i];
                    rig.add(&k.end, &place(Quat::from_rotation_z(-swing)), Paint::SOFT, cam);
                }
            }
        });
    }
}

/// A spot of the skin: three corners of its mesh, and how much of each.
type Spot = ([u32; 3], Vec3);

/// Where a ray from inside leaves the skin, by one of these triangles of it.
fn hit(skin: &Mesh, by: &[[u32; 3]], from: Vec3, way: Vec3) -> Spot {
    let mut best = (0.0, ([0; 3], Vec3::X));
    for t in by {
        let [a, b, c] = t.map(|i| skin.pos[i as usize]);
        let (u, v) = (b - a, c - a);
        let (p, o) = (way.cross(v), from - a);
        let det = u.dot(p);
        if det.abs() < 1e-9 {
            continue;
        }
        let x = o.dot(p) / det;
        let q = o.cross(u);
        let (y, far) = (way.dot(q) / det, v.dot(q) / det);
        if x >= -1e-4 && y >= -1e-4 && x + y <= 1.0002 && far > best.0 {
            best = (far, (*t, Vec3::new(1.0 - x - y, x, y)));
        }
    }
    best.1
}

/// Made when it is needed for the first time.
struct Kit {
    /// Round the head, from the knot on: its lower edge, its middle, its upper edge.
    ring: Vec<[Spot; 3]>,
    knot: Mesh,
    /// One of its two ends, from the knot to the left of the picture.
    end: Mesh,
}
thread_local!(static KIT: RefCell<Option<Kit>> = const { RefCell::new(None) });

impl Kit {
    fn make(skin: &Mesh) -> Self {
        let turn = Quat::from_rotation_x(-LEANS);
        // Nothing but what is near that ring is looked through: this happens in the middle of a game.
        let near: Vec<[u32; 3]> = skin.idx.chunks_exact(3).map(|t| [t[0], t[1], t[2]])
            .filter(|t| t.iter().any(|i| (skin.pos[*i as usize] - MIDDLE).dot(turn * Vec3::Y).abs() < 5.0 * HALF)).collect();
        let ring = (0..PIECES).map(|k| {
            let a = TIED + k as f32 * TAU / PIECES as f32;
            [-HALF, 0.0, HALF].map(|s| hit(skin, &near, MIDDLE + turn * Vec3::Y * s, turn * Vec3::new(a.sin(), 0.0, a.cos())))
        }).collect();
        let red = |t: f32| hex(RED).lerp(hex(EDGE), t);
        let knot = Mesh::carve(&|p| ellipsoid(p, Vec3::ZERO, Vec3::new(0.050, 0.055, 0.042)), Vec3::ZERO, Vec3::ONE, 5, 0.05, &|_, _| red(0.15));
        let line: Vec<Vec3> = (0..7).map(|i| {
            let u = i as f32 / 6.0;
            Vec3::new(-0.19 * u, 0.025 * (u * std::f32::consts::PI).sin(), 0.0)
        }).collect();
        let mut end = Mesh::tube(&line, &|u| 0.018 + 0.022 * u, 8, &|u| red(0.35 * (1.0 - u)));
        end.pos.iter_mut().for_each(|p| p.z *= 0.35);
        end.nrm.iter_mut().for_each(|n| *n = Vec3::new(n.x, n.y, n.z / 0.35).normalize_or(Vec3::Z));
        Kit { ring, knot, end }
    }
    /// Where the lower edge, the middle and the upper edge of a piece are now, on the stage.
    fn row(&self, rig: &Rig, cam: &Cam, k: usize) -> [Vec3; 3] {
        self.ring[k % PIECES].map(|(i, w)| (0..3).map(|c| rig.now(Part::Skin, cam).nth(i[c] as usize).unwrap_or_default() * w[c]).sum())
    }
    /// Its first `n` pieces.
    fn ring(&self, rig: &Rig, cam: &Cam, n: usize) -> Mesh {
        // Across it: so far from its lower edge to its upper one, how thick it is there, and how far its outside is turned that way.
        const ACROSS: [(f32, f32, f32); 5] = [(0.0, 0.0, -0.8), (0.16, 0.8, -0.35), (0.5, 1.0, 0.0), (0.84, 0.8, 0.35), (1.0, 0.0, 0.8)];
        let rows: Vec<[Vec3; 3]> = (0..PIECES).map(|k| self.row(rig, cam, k)).collect();
        let (red, edge) = (hex(RED), hex(EDGE));
        let mut m = Mesh::default();
        for k in 0..=n {
            let [low, mid, high] = rows[k % PIECES];
            let along = rows[(k + 1) % PIECES][1] - rows[(k + PIECES - 1) % PIECES][1];
            let up = (high - low).normalize_or(Vec3::Y);
            let out = along.cross(up).normalize_or(Vec3::Z);
            for (s, thick, tips) in ACROSS {
                let on = if s < 0.5 { low.lerp(mid, 2.0 * s) } else { mid.lerp(high, 2.0 * s - 1.0) };
                m.pos.push(on + out * (THICK * (1.25 * thick - 0.25)));
                m.nrm.push((out + up * tips).normalize());
                m.col.push(red.lerp(edge, 0.8 * (1.0 - thick)));
            }
        }
        let w = ACROSS.len() as u32;
        for k in 0..n as u32 {
            for i in 0..w - 1 {
                let (a, b) = (k * w + i, (k + 1) * w + i);
                m.idx.extend([a, b, b + 1, a, b + 1, a + 1]);
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::TILT;
    use crate::soft::Soft;

    /// Pressed flat, drawn long, turned round, thrown on its back, its head askew: the band lies on the skin, all the way round.
    #[test]
    fn it_lies_on_the_skin() {
        let (mut rig, cam) = (Rig::new(), Cam::new(200.0, 300.0, 100.0, TILT));
        let kit = Kit::make(rig.flesh(Part::Skin));
        let idx = rig.flesh(Part::Skin).idx.clone();
        let still = Pose::default();
        for (name, pose) in [
            ("at rest", still.clone()),
            ("flat", Pose { squash: 0.4, ..still.clone() }),
            ("long", Pose { squash: 1.3, ..still.clone() }),
            ("turned round", Pose { yaw: 2.6, squash: 0.8, ..still.clone() }),
            ("on its back", Pose { pitch: -1.6, pivot: 0.5, ..still.clone() }),
            ("on its side", Pose { roll: 1.4, pivot: 0.5, ..still.clone() }),
            ("looking up", Pose { head: Vec3::new(0.6, 0.7, 0.0), ..still.clone() }),
            ("askew", Pose { head: Vec3::new(-0.4, -0.5, 0.4), crane: Vec3::new(0.1, 0.1, 0.0), ..still.clone() }),
        ] {
            rig.bend(&pose, &Soft::default(), &cam);
            let mut skin = Mesh { idx: idx.clone(), ..Mesh::default() };
            skin.pos.extend(rig.now(Part::Skin, &cam));
            let band = kit.ring(&rig, &cam, PIECES);
            // So far above the skin, looking at it from outside.
            let above = |p: Vec3, out: Vec3| {
                let from = p + out * 0.1;
                let near = skin.idx.chunks_exact(3).filter_map(|t| {
                    let ([a, b, c], way) = ([t[0], t[1], t[2]].map(|i| skin.pos[i as usize]), -out);
                    let (u, v, o) = (b - a, c - a, from - a);
                    let (p, q) = (way.cross(v), o.cross(u));
                    let det = u.dot(p);
                    let (x, y, far) = (o.dot(p) / det, way.dot(q) / det, v.dot(q) / det);
                    (x >= -1e-3 && y >= -1e-3 && x + y <= 1.002 && far > 0.0).then_some(far)
                }).fold(1.0f32, f32::min);
                near - 0.1
            };
            for k in 0..PIECES {
                let row = |k: usize, i: usize| (band.pos[5 * k + i], band.nrm[5 * k + 2]);
                let (mid, next) = (row(k, 2), row(k + 1, 2));
                let (high, between) = (above(mid.0, mid.1), above(mid.0.lerp(next.0, 0.5), mid.1));
                assert!(high > 0.7 * THICK && high < 1.3 * THICK && between > 0.4 * THICK, "{name}, piece {k}: {high} and {between} above the skin");
                for i in [0, 4] {
                    let edge = above(row(k, i).0, mid.1);
                    assert!(edge.abs() < 0.6 * THICK, "{name}, piece {k}: its edge is {edge} above the skin");
                }
            }
        }
    }
}
