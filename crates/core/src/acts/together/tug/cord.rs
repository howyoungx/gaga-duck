//! The rope of a tug of war: one end is in its beak, the other one is a wooden ring for people. In its middle there is a bow, and that
//! shows who is winning. And what it makes of all that when it has won: a belt and a medal.
use crate::acts::together::mark::{Mark, Near};
use crate::canvas::{circle, ink, Canvas};
use crate::mesh::Mesh;
use crate::pose::Pose;
use crate::props::rope::{along, Line, Loose, N};
use crate::raster::hex;
use crate::rig::{Cam, Dot, Hook, Paint, Part, Rig};
use crate::shape::{ellipsoid, round_cone, smin};
use crate::util::{glide, lerp, smooth};
use glam::{vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::{Cell, RefCell};
use std::f32::consts::TAU;

/// From its beak to the middle of the ring (duck units).
pub const LONG: f32 = 1.0;
/// The ring: from its middle to the middle of the wood, and to its edge.
const ROUND: f32 = 0.125;
pub const RING: f32 = 0.165;
const THICK: f32 = 0.036;

struct Kit {
    ring: Mesh,
    bow: Mesh,
    gold: Mesh,
}
thread_local!(static KIT: Kit = Kit::make());

impl Kit {
    #[optimize(size)]
    fn make() -> Kit {
        let circle: Vec<Vec3> = (0..=28).map(|i| {
            let (sin, cos) = (i as f32 / 28.0 * TAU).sin_cos();
            vec3(sin, cos, 0.0) * ROUND
        }).collect();
        let ring = Mesh::tube(&circle, &|_| RING - ROUND, 10, &|t| hex(0xE3A75F).lerp(hex(0xC98743), 0.5 + 0.5 * (t * 5.0 * TAU).sin()));
        let red = |p: Vec3, _: Vec3| hex(0xE4574A).lerp(hex(0xBE3A34), smooth(0.05, 0.0, p.length()));
        let bow = Mesh::carve(&|p| {
            let q = vec3(p.x.abs(), p.y, p.z);
            let loops = ellipsoid(q, vec3(0.085, 0.030, 0.0), vec3(0.075, 0.058, 0.034));
            let ends = round_cone(q, vec3(0.012, -0.02, 0.0), vec3(0.075, -0.125, 0.012), 0.014, 0.026);
            smin(loops.min(ends), p.length() - 0.042, 0.012)
        }, Vec3::ZERO, vec3(1.3, 1.0, 0.5), 9, 0.17, &red);
        let gold = Mesh::carve(&|p| {
            let coin = ellipsoid(p, Vec3::ZERO, vec3(0.118, 0.118, 0.030));
            // (Number one, whoever was there.)
            let one = round_cone(p, vec3(0.0, -0.052, 0.032), vec3(0.0, 0.052, 0.032), 0.017, 0.017);
            coin.min(one).min(round_cone(p, vec3(0.0, 0.052, 0.032), vec3(-0.030, 0.026, 0.032), 0.015, 0.011))
        }, Vec3::ZERO, vec3(1.0, 1.0, 0.4), 12, 0.13, &|p, _| if p.z > 0.034 { hex(0xB9721C) } else { hex(0xFFD04A) });
        Kit { ring, bow, gold }
    }
}

/// Hemp, laid in strands.
fn hemp(t: f32) -> Vec3 {
    hex(0xEBC98E).lerp(hex(0xB9874C), smooth(-0.2, 0.9, (t * TAU).sin()))
}
fn at(p: Vec3, turn: Quat, k: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(k.max(1e-3)), turn, p)
}

/// The rope from one end to the other, and the ring.
pub struct Cord {
    loose: Option<Loose>,
    pub ring: Vec3,
    pub v: Vec3,
    /// From the beak to the ring; and how much of all this is there, 0 to 1.
    pub long: f32,
    pub size: f32,
    /// Its beak has let go of it.
    pub free: bool,
    /// Where on the rope the bow is.
    pub bow: f32,
    /// How hard it is pulled, 0 to 1: then it is straight.
    pub taut: f32,
    /// It lies up to this side of the duck, and does not go through it.
    pub duck: f32,
}

impl Default for Cord {
    fn default() -> Self {
        Cord { loose: None, ring: Vec3::ZERO, v: Vec3::ZERO, long: LONG, size: 0.0, free: false, bow: 0.5, taut: 0.0, duck: 0.0 }
    }
}

impl Cord {
    /// Where the rope is tied to the ring.
    fn tied(&self, from: Vec3) -> Vec3 {
        self.ring + (from - self.ring).normalize_or(Vec3::Y) * ROUND
    }
    /// `beak`: where its other end is held. `hand`: where the ring is held, or None: it swings.
    #[optimize(size)]
    pub fn step(&mut self, dt: f32, beak: Vec3, hand: Option<Vec3>) {
        let dt = dt.min(0.05);
        if dt <= 0.0 {
            return;
        }
        if self.loose.is_none() {
            self.ring = beak + vec3(0.0, -self.long, 0.05);
        }
        match hand {
            Some(h) => {
                self.v = ((h - self.ring) / dt).clamp_length_max(7.0);
                self.ring = h;
            }
            None => {
                for _ in 0..4 {
                    let h = dt / 4.0;
                    self.v.y -= 11.0 * h;
                    self.v *= 1.0 - 0.9 * h;
                    self.ring += self.v * h;
                    self.ring.z += (0.95 - self.ring.z) * 6.0 * h;
                    let off = self.ring - beak;
                    let far = off.length();
                    if !self.free && far > self.long {
                        let way = off / far;
                        self.ring = beak + way * self.long;
                        self.v -= way * self.v.dot(way).max(0.0) * 1.15;
                    }
                    if self.ring.y < RING {
                        self.ring.y = RING;
                        self.v = vec3(self.v.x * 0.86, self.v.y.abs() * 0.35, 0.0);
                    }
                }
            }
        }
        let duck = self.duck;
        let solid = move |p: Vec3| {
            let x = (p.x - duck) / 0.86;
            if x.abs() < 1.0 && p.y < 1.8 { vec3(p.x, p.y, p.z.max(0.92 * (1.0 - x * x).sqrt())) } else { p }
        };
        let from = if self.free { self.loose.as_ref().map_or(beak, |l| l.at[N / 2]) } else { beak };
        let end = self.tied(from);
        let long = (self.long - ROUND).max(0.10);
        let new = self.loose.as_ref().is_none_or(|l| (crate::props::rope::long(&l.at) - long).abs() > 0.02 && self.long < LONG);
        if new {
            // (It gets shorter while it is eaten.)
            let line: Line = match &self.loose {
                Some(l) => std::array::from_fn(|i| l.at[i]),
                None => std::array::from_fn(|i| beak.lerp(end, i as f32 / (N - 1) as f32)),
            };
            let whole = crate::props::rope::long(&line).max(0.1);
            self.loose = Some(Loose::new(line, &|_| Vec3::ZERO, whole * (long / whole)));
        }
        let ends = [(!self.free).then_some(beak), Some(end)];
        if let Some(l) = &mut self.loose {
            l.step(dt, ends, &solid);
        }
    }
    /// Its beak opens, and off it goes, that way.
    pub fn flies(&mut self, way: Vec3) {
        self.free = true;
        if let Some(l) = &mut self.loose {
            let line = l.at;
            *l = Loose::new(line, &|i| way * (1.0 - i as f32 / N as f32), crate::props::rope::long(&line));
        }
    }
    /// How far that place is from the ring, and from the rope.
    pub fn near(&self, p: Vec2) -> [f32; 2] {
        let rope = self.loose.as_ref().map_or(9.0, |l| l.at.iter().map(|q| q.truncate().distance(p)).fold(9.0, f32::min));
        [self.ring.truncate().distance(p), rope]
    }
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, k: f32) {
        let (Some(l), k) = (&self.loose, k * self.size) else { return };
        if k < 0.02 {
            return;
        }
        let mut line = l.at;
        let beak = rig.hook(Hook::Beak).transform_point3(vec3(0.0, 0.0, -0.05));
        if !self.free && beak.distance(line[0]) < 0.35 {
            let off = beak - line[0];
            line.iter_mut().enumerate().for_each(|(i, p)| *p += off * (1.0 - i as f32 / (N - 1) as f32));
        }
        let (hub, end, k1) = (line[0], line[N - 1], smooth(0.02, 0.25, self.taut));
        line.iter_mut().enumerate().for_each(|(i, p)| *p = p.lerp(hub.lerp(end, i as f32 / (N - 1) as f32), k1));
        line.iter_mut().for_each(|p| *p = hub.lerp(*p, k));
        let fine: Vec<Vec3> = (0..=96).map(|i| along(&line, i as f32 / 96.0)[0]).collect();
        let long = crate::props::rope::long(&line);
        let thick = THICK.max(2.0 / cam.unit) * k.sqrt();
        rig.add(&Mesh::tube(&fine, &|t| thick * (1.0 + 0.10 * (t * long / 0.075 * TAU).sin()), 8, &|t| hemp(t * long / 0.075)), &Affine3A::IDENTITY, Paint::SOFT, cam);
        KIT.with(|m| {
            let [p, way] = along(&line, self.bow);
            let tilt = (way.y / way.x.abs().max(0.25) * way.x.signum()).atan().clamp(-0.7, 0.7);
            rig.add(&m.bow, &at(p + vec3(0.0, 0.0, 0.055), Quat::from_rotation_z(tilt), 1.15 * k), Paint::SOFT, cam);
            rig.add(&m.ring, &at(hub.lerp(self.ring, k), Quat::from_rotation_y(0.18), k), Paint::SATIN, cam);
        });
    }
    /// The air in the ring, and a little around it, is for fingers, too.
    pub fn pad(&self, c: &mut Canvas, cam: &Cam) {
        if self.size > 0.5 {
            let r = 0.27 * cam.unit;
            c.shape(cam.at(self.ring), r + 1.0, ink(0xFFFFFF, 1.5 / 255.0), |p| circle(p, r));
        }
    }
}

/// Before its chest: the ring, and what is in it now.
#[optimize(size)]
pub fn medal(rig: &mut Rig, cam: &Cam, k: f32, swing: f32) -> Vec3 {
    let place = rig.hook(Hook::Chest) * at(vec3(0.0, -0.13, 0.075), Quat::from_rotation_z(swing) * Quat::from_rotation_x(-0.10), 1.05 * k);
    KIT.with(|m| {
        rig.add(&m.ring, &place, Paint::SATIN, cam);
        rig.add(&m.gold, &place, Paint::SATIN, cam);
        rig.add(&m.bow, &(place * at(vec3(0.0, 0.165, 0.02), Quat::IDENTITY, 0.95)), Paint::SOFT, cam);
    });
    place.translation.into()
}

/// The rope is its belt, the ring is its medal: twenty minutes long it is the champion.
#[derive(Default)]
pub struct Champion {
    belt: RefCell<Vec<Dot>>,
    at: Cell<Vec2>,
    /// Seconds since somebody has pulled at the ring; what it has said about that.
    spun: Option<f32>,
    said: usize,
    swing: f32,
}

/// Before it turns, and after.
const TURNS: [&str; 2] = ["第一名不转圈。", "……转了。"];

impl Mark for Champion {
    fn step(&mut self, n: &mut Near) -> bool {
        if n.pressed && self.spun.is_none_or(|t| t > 1.9) {
            (self.spun, self.said) = (Some(0.0), 0);
        }
        if let Some(t) = &mut self.spun {
            *t += n.dt;
            if self.said < 2 && n.heard && *t > [0.05, 1.9][self.said] {
                n.mutters = Some((TURNS[self.said], 1.0));
                self.said += 1;
            }
            if *t > 6.0 {
                self.spun = None;
            }
        }
        let t = self.spun.unwrap_or(9.0);
        glide(&mut self.swing, 0.5 * (t * 14.0).sin() * (-2.2 * t).exp(), 0.02, n.dt);
        true
    }
    fn wear(&self, p: &mut Pose, _on: f32) {
        let t = self.spun.unwrap_or(9.0);
        if t < 1.8 {
            p.yaw += TAU * smooth(0.75, 1.65, t);
            let up = smooth(0.75, 0.95, t) * smooth(1.70, 1.45, t);
            p.wing.iter_mut().for_each(|w| w.raise += 0.8 * up);
            p.at.y += 0.06 * up;
        }
    }
    fn over(&self, at: Vec2) -> bool {
        self.at.get().distance(at) < 0.22
    }
    fn pace(&self) -> f32 {
        if self.spun.is_some_and(|t| t < 2.2) { crate::pace::QUICK } else { 0.0 }
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        const M: usize = 40;
        let mut belt = self.belt.borrow_mut();
        let spot = |a: f32| vec3(0.86 * a.sin(), 0.50 + 0.03 * a.cos(), 0.80 * a.cos());
        if belt.is_empty() {
            for q in 0..5 {
                let here = |k: usize| spot((q * M / 5 + k) as f32 / M as f32 * TAU);
                let around = rig.around(Part::Skin, here(M / 10), 0.75);
                belt.extend((0..M / 5).map(|k| rig.near_in(&around, here(k))));
            }
        }
        let k = on.clamp(0.0, 1.15);
        let mut line: Vec<Vec3> = belt.iter().map(|d| {
            let (p, out) = rig.stands(d, cam);
            p + out * lerp(0.35, 0.012, k)
        }).collect();
        line.push(line[0]);
        // Half way between each two of them, too: it is a rope, and has no corners.
        let fine: Vec<Vec3> = (0..=2 * M).map(|i| if i % 2 == 0 { line[i / 2] } else { (line[i / 2] + line[i / 2 + 1]) * 0.5 }).collect();
        rig.add(&Mesh::tube(&fine, &|_| 0.044 * k, 7, &|t| hemp(t * 20.0)), &Affine3A::IDENTITY, Paint::SOFT, cam);
        let p = medal(rig, cam, k, self.swing);
        self.at.set(cam.stage(cam.at(p)));
    }
}
