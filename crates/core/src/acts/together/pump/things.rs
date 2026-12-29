//! A small wooden pump with a bar across, and the hose from there to its beak.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, round_cone, smin};
use crate::util::{bump, part, smooth};
use glam::{vec3, Affine3A, Vec3};
use std::f32::consts::PI;

/// The bar is so high above the ground, and goes down by so much.
pub const HIGH: f32 = 1.02;
pub const DEEP: f32 = 0.36;
/// Where the hose comes out of it.
const MOUTH: Vec3 = Vec3::new(-0.14, 0.20, 0.10);

struct Thing(Mesh, Line, Paint);
impl Thing {
    fn new(m: Mesh, paint: Paint) -> Self {
        let line = Line::around(&[&m]);
        Thing(m, line, paint)
    }
    fn draw(&self, rig: &mut Rig, at: &Affine3A, cam: &Cam) {
        rig.add(&self.0, at, self.2.clone(), cam);
        self.1.draw(rig, at, Vec3::ONE, cam);
    }
}
struct Made {
    body: Thing,
    bar: Thing,
}

#[optimize(size)]
fn make() -> Made {
    let (wood, dark, red) = (hex(0xE3A566), hex(0xB9743F), hex(0xE8705A));
    let solid = |p: Vec3| {
        let foot = ellipsoid(p, vec3(0.0, 0.045, 0.0), vec3(0.27, 0.065, 0.22));
        smin(foot, round_cone(p, vec3(0.0, 0.10, 0.0), vec3(0.0, 0.53, 0.0), 0.135, 0.125), 0.05)
    };
    let mut body = Mesh::carve(&solid, vec3(0.0, 0.30, 0.0), vec3(0.24, 0.34, 0.21), 16, 0.08, &|_, _| wood);
    // Two hoops around the barrel.
    for y in [0.24, 0.50] {
        let ring: [Vec3; 17] = std::array::from_fn(|i| {
            let a = i as f32 / 16.0 * 2.0 * PI;
            vec3(0.130 * a.sin(), y, 0.130 * a.cos())
        });
        body.append(&Mesh::tube(&ring, &|_| 0.026, 6, &|_| dark));
    }
    body.append(&Mesh::tube(&[vec3(-0.08, 0.20, 0.06), MOUTH + vec3(-0.02, 0.0, 0.015)], &|_| 0.055, 8, &|_| dark));
    // The bar: its middle is the origin, and the rod hangs from it.
    let mut bar = Mesh::carve(&|p| {
        let grip = round_cone(p, vec3(-0.24, 0.0, 0.0), vec3(0.24, 0.0, 0.0), 0.070, 0.070);
        smin(grip, ellipsoid(p, Vec3::ZERO, vec3(0.10, 0.085, 0.085)), 0.04)
    }, Vec3::ZERO, vec3(0.30, 0.08, 0.08), 9, 0.06, &|_, _| red);
    bar.append(&Mesh::tube(&[vec3(0.0, 0.0, 0.0), vec3(0.0, -0.25, 0.0), vec3(0.0, 0.42 - HIGH, 0.0)], &|_| 0.034, 7, &|_| hex(0xF6E7CC)));
    Made { body: Thing::new(body, Paint::SATIN), bar: Thing::new(bar, Paint::SATIN) }
}
thread_local!(static MADE: Made = make());

/// How it all stands just now.
#[derive(Clone, Copy, Debug)]
pub struct Pump {
    pub at: Vec3,
    pub size: f32,
    /// How far the bar is down, 0 to 1.
    pub down: f32,
    /// The end of the hose.
    pub end: Vec3,
    /// A breath on its way through that, 0 to 1.
    pub lump: f32,
}
impl Pump {
    pub fn bar(&self) -> Vec3 {
        self.at + Vec3::Y * (HIGH - DEEP * self.down) * self.size
    }
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.size < 0.03 {
            return;
        }
        MADE.with(|m| {
            // (It gives a little, too.)
            let fat = 1.0 + 0.10 * self.down;
            let place = |at| Affine3A::from_scale_rotation_translation(vec3(self.size * fat, self.size * (2.0 - fat), self.size * fat), glam::Quat::IDENTITY, at);
            m.body.draw(rig, &place(self.at), cam);
            m.bar.draw(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(self.size), glam::Quat::IDENTITY, self.bar()), cam);
        });
        const N: usize = 15;
        let from = self.at + MOUTH * self.size;
        // It hangs down before the belly, and comes up to the beak from the front.
        let (a, b) = (from + vec3(-0.12, -0.10, 0.75), self.end + vec3(0.12, -0.52, 0.42));
        let line: [Vec3; N] = std::array::from_fn(|i| {
            let k = i as f32 / (N - 1) as f32;
            let q = 1.0 - k;
            from * (q * q * q) + a * (3.0 * q * q * k) + b * (3.0 * q * k * k) + self.end * (k * k * k)
        });
        let thick = |k: f32| {
            let lump = if self.lump > 0.0 && self.lump < 1.0 { bump(part(self.lump - 0.16, self.lump + 0.16, k)) } else { 0.0 };
            (0.040 + 0.052 * lump + 0.014 * smooth(0.93, 0.97, k)) * self.size
        };
        let hose = Mesh::tube(&line, &thick, 8, &|k| hex(if k > 0.94 { 0xB9743F } else { 0x7FC4B8 }));
        rig.add(&hose, &Affine3A::IDENTITY, Paint::SATIN, cam);
        Line::around(&[&hose]).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
    }
}

/// How round its wobble is after so many seconds.
pub fn rings(t: f32, hz: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (-5.0 * t).exp() * (t * hz * 2.0 * PI).sin() }
}
