//! A small storm lantern, and a plate.
use super::clay::{biscuit, curve, roll, turned, Shine};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Where the flame is.
pub const FLAME: Vec3 = Vec3::new(0.0, 0.235, 0.0);

pub struct Lamp {
    foot: Mesh,
    roof: Mesh,
    wires: Mesh,
    globe: Mesh,
    flame: Mesh,
    lines: [Line; 2],
}

/// Corners around it.
const ROUND: usize = 28;

impl Lamp {
    pub fn make() -> Self {
        let mint = hex(0x79B5A6);
        let dark = hex(0x4F8E84);
        let foot = turned(&[(0.0, 0.0), (0.165, 0.0), (0.186, 0.014), (0.188, 0.040), (0.170, 0.058), (0.120, 0.070), (0.112, 0.090), (0.124, 0.104), (0.118, 0.116), (0.0, 0.116)], ROUND, &|p| {
            if p.y < 0.03 { dark } else { mint * lerp(0.86, 1.0, smooth(0.0, 0.06, p.y)) }
        });
        let roof = turned(&[(0.0, 0.392), (0.128, 0.392), (0.150, 0.402), (0.148, 0.418), (0.118, 0.450), (0.072, 0.478), (0.056, 0.486), (0.054, 0.508), (0.066, 0.516), (0.064, 0.530), (0.030, 0.544), (0.0, 0.546)], ROUND, &|p| {
            if p.y < 0.40 { dark } else { mint }
        });
        // The wire to carry it by, and those that guard the glass.
        let mut wires = roll(&curve(16, &|t| {
            let (s, c) = (t * PI).sin_cos();
            Vec3::new(0.142 * c, 0.415 + 0.275 * s.max(0.0).powf(0.8), 0.0)
        }), &|_| 0.0135, 6, &|_| dark);
        for s in [1.0, -1.0] {
            wires.append(&roll(&curve(8, &|t| Vec3::new(s * (0.135 + 0.062 * (t * PI).sin()), lerp(0.05, 0.42, t), 0.0)), &|_| 0.013, 6, &|_| dark));
        }
        // An egg, cut off above and below, a little longer above its middle.
        let globe: Vec<(f32, f32)> = (0..=11).map(|i| {
            let (s, c) = lerp(-0.945, 0.925, i as f32 / 11.0).sin_cos();
            (0.172 * c, 0.240 + s * if s < 0.0 { 0.158 } else { 0.193 })
        }).collect();
        let globe = turned(&globe, ROUND, &|_| Vec3::ONE);
        // A drop with its tip up.
        let rim: Vec<Vec2> = (0..20).map(|i| {
            let (s, c) = (i as f32 / 20.0 * TAU).sin_cos();
            Vec2::new(c * 0.040 * (1.0 - 0.45 * (s * 0.5 + 0.5)), if s > 0.0 { s * 0.082 } else { s * 0.040 })
        }).collect();
        let flame = biscuit(&rim, Vec2::ZERO, &[(0.0, 0.006), (0.45, 0.005), (0.70, 0.004), (1.0, 0.002)], &|p, _| {
            // As far from its middle as from its rim: so its bright heart is a drop, too.
            let y = p.y / if p.y > 0.0 { 0.082 } else { 0.040 };
            let far = y.hypot(p.x / (0.040 * (1.0 - 0.45 * (y * 0.5 + 0.5))));
            Vec3::new(1.9, 1.8, 1.35).lerp(Vec3::new(1.9, 0.62, 0.08), smooth(0.45, 1.0, far))
        });
        // Where wire and glass touch, the line of the wire is in front.
        let mut lines = [Line::around(&[&foot, &roof, &wires]), Line::around(&[&globe])];
        lines[1].back = 0.03;
        Lamp { foot, roof, wires, globe, flame, lines }
    }

    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, on: f32, cam: &Cam) {
        for m in [&self.foot, &self.roof, &self.wires] {
            Shine::NONE.add(rig, m, place, Paint::SATIN, cam);
        }
        // Milk glass: cool while it is dark; lit, it is brightest around the flame.
        let mut globe = self.globe.clone();
        for (c, p) in globe.col.iter_mut().zip(&globe.pos) {
            let near = (-((p.y - FLAME.y) / 0.075).powi(2)).exp();
            let warm = Vec3::new(1.30, 0.62, 0.14).lerp(Vec3::new(1.55, 1.12, 0.42), near);
            // The first spark colours it already; the more it burns, the brighter it gets.
            *c = (hex(0xDDE7E2) * 0.92).lerp(warm * lerp(0.80, 1.0, on), smooth(0.0, 0.35, on));
        }
        Shine::NONE.add(rig, &globe, place, Paint::GLOSSY, cam);
        if on > 0.02 {
            // Always between the glass and us.
            let at = place.transform_point3(FLAME) + Vec3::new(0.0, 0.10, 0.995) * 0.185;
            let k = lerp(0.55, 1.0, smooth(0.0, 0.5, on));
            Shine::NONE.add(rig, &self.flame, &Affine3A::from_scale_rotation_translation(Vec3::new(k, k * lerp(0.8, 1.1, on), k), Quat::IDENTITY, at), Paint::SOFT, cam);
        }
        for l in &self.lines {
            Shine::NONE.line(rig, l, place, cam);
        }
    }
}

pub struct Plate {
    clay: Mesh,
    line: Line,
}

impl Plate {
    pub fn make() -> Self {
        const ROUND: usize = 48;
        let glaze = hex(0xF8EEDB);
        // Up its outside, over its thick soft rim, and down into the hollow.
        const OUTSIDE: [(f32, f32); 8] = [(0.0, 0.0), (0.150, 0.0), (0.165, 0.012), (0.250, 0.034), (0.325, 0.064), (0.348, 0.079), (0.355, 0.090), (0.350, 0.098)];
        const INSIDE: [(f32, f32); 11] = [(0.343, 0.100), (0.337, 0.099), (0.331, 0.097), (0.325, 0.094), (0.320, 0.090), (0.313, 0.083), (0.296, 0.073), (0.275, 0.059), (0.250, 0.045), (0.200, 0.036), (0.0, 0.032)];
        let clay = turned(&[&OUTSIDE[..], &INSIDE[..]].concat(), ROUND, &|p| {
            let r = Vec2::new(p.x, p.z).length();
            // The rim itself is pale: of the blue on this side nothing is seen, not even a thread.
            if p.y > 0.070 && (0.285..0.322).contains(&r) {
                hex(0x6FA6CC)
            } else if p.y > 0.045 {
                glaze
            } else if r < 0.21 && p.y > 0.03 {
                // The light does not reach all of the hollow.
                glaze * Vec3::new(0.86, 0.82, 0.75)
            } else {
                glaze * 0.86
            }
        });
        // Its line runs around the outside. (There would be one around the hollow, too, where the near rim hides it.)
        Plate { line: Line::around(&[&turned(&OUTSIDE, ROUND, &|_| glaze)]), clay }
    }
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        by.add(rig, &self.clay, place, Paint::SATIN, cam);
        by.line(rig, &self.line, place, cam);
    }
}
