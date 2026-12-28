//! The two surprises: a hot little pepper and a piece of bubble gum, and what becomes of the gum.
use crate::canvas::Canvas;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, round_cone, smin};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Vec2, Vec3};

/// Both are about 0.35 long, like all food: origin in the middle, y up, z towards us.
pub struct Treats {
    pepper: Mesh,
    stalk: Mesh,
    gum: Mesh,
    paper: Mesh,
}

impl Treats {
    pub fn new() -> Self {
        // A pepper: fat at the shoulder, bent, with a tip that turns up again.
        let spine = |t: f32| Vec3::new(lerp(-0.125, 0.20, t), 0.045 - 0.13 * (t * 2.6).sin() * 0.62, 0.0);
        let thick = |t: f32| 0.070 * (1.0 - t).powf(0.55) * smooth(-0.35, 0.12, t) + 0.011;
        let body = move |p: Vec3| {
            let mut d = 9.0f32;
            for k in 0..5 {
                let (a, b) = (k as f32 / 5.0, (k + 1) as f32 / 5.0);
                d = smin(d, round_cone(p, spine(a), spine(b), thick(a), thick(b)), 0.012);
            }
            d
        };
        let red = |p: Vec3, _: Vec3| hex(0xD15245).lerp(hex(0xEC7550), smooth(0.05, 0.20, p.x));
        let pepper = Mesh::carve(&body, Vec3::new(0.0, -0.005, 0.0), Vec3::new(1.0, 0.55, 0.5), 11, 0.12, &red);
        let line: Vec<Vec3> = (0..5).map(|i| i as f32 / 4.0).map(|t| spine(0.0) + Vec3::new(-0.045 - 0.085 * t, 0.012 + 0.075 * t * t, 0.0)).collect();
        let green = |t: f32| hex(0x4E9A2E).lerp(hex(0x8CC152), t);
        let mut stalk = Mesh::tube(&line, &|t| 0.020 - 0.006 * t + 0.006 * smooth(0.7, 1.0, t), 8, &green);
        let cap = |p: Vec3| ellipsoid(p, spine(0.0) + Vec3::new(-0.045, 0.008, 0.0), Vec3::new(0.030, 0.052, 0.052));
        stalk.append(&Mesh::carve(&cap, spine(0.0) + Vec3::new(-0.045, 0.008, 0.0), Vec3::new(0.6, 1.0, 1.0), 5, 0.05, &|_, _| hex(0x5AA636)));

        // Gum in striped paper, twisted at both ends.
        let candy = |p: Vec3| ellipsoid(p, Vec3::ZERO, Vec3::new(0.118, 0.092, 0.092));
        let stripes = |p: Vec3, _: Vec3| {
            let k = ((p.x * 26.0 + p.y * 14.0).sin() * 3.0 + 0.5).clamp(0.0, 1.0);
            hex(0xF978A7).lerp(hex(0xFFF3F7), k)
        };
        let gum = Mesh::carve(&candy, Vec3::ZERO, Vec3::new(1.2, 1.0, 1.0), 9, 0.05, &stripes);
        let mut paper = Mesh::default();
        for m in [1.0f32, -1.0] {
            // A fan with folds.
            let (n, mut pos, mut idx) = (18u32, Vec::new(), Vec::new());
            for ring in 0..3 {
                let t = ring as f32 / 2.0;
                for i in 0..n {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU;
                    let fold = 1.0 + 0.20 * t * (a * 6.0).cos();
                    let r = [0.030, 0.052, 0.088][ring] * fold;
                    pos.push(Vec3::new(m * (0.100 + 0.085 * t), r * a.sin(), r * a.cos() * 0.75));
                }
            }
            for ring in 0..2 {
                for i in 0..n {
                    let (a, b) = (ring * n + i, ring * n + (i + 1) % n);
                    let f = if m > 0.0 { [a, a + n, b + n, a, b + n, b] } else { [a, b + n, a + n, a, b, b + n] };
                    idx.extend(f);
                    // Paper has an inside, too.
                    idx.extend([f[0], f[2], f[1], f[3], f[5], f[4]]);
                }
            }
            let mut fan = Mesh::new(pos, Vec::new());
            fan.nrm = fan.pos.iter().map(|p| Vec3::new(m * 0.35, p.y * 9.0, p.z * 9.0 + 0.25).normalize()).collect();
            fan.col = (0..fan.pos.len()).map(|i| hex(0xFF9CC2).lerp(hex(0xFFE9F1), (i as u32 / n) as f32 * 0.5)).collect();
            fan.idx = idx;
            paper.append(&fan);
        }
        Treats { pepper, stalk, gum, paper }
    }
    pub fn pepper(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.pepper, place, Paint::GLOSSY, cam);
        rig.add(&self.stalk, place, Paint::SATIN, cam);
    }
    pub fn gum(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.gum, place, Paint::GLOSSY, cam);
        rig.add(&self.paper, place, Paint::SATIN, cam);
    }
}

/// A bubble of gum: we see through it, it shines, and it is never quite round. `mid` and `r` in pixels; `t`: seconds.
pub fn bubble(c: &mut Canvas, mid: Vec2, r: f32, t: f32) {
    if r < 1.5 {
        return;
    }
    let (s, k) = (0.030 * (t * 7.0).sin(), 0.022 * (t * 5.2 + 1.0).sin());
    let line = (r * 0.035).max(1.0);
    c.wash(mid, r * 1.08 + 1.0, |p| {
        let q = p / Vec2::new(1.0 + s, 1.0 - s);
        let l = q.length();
        let d = l - r * (1.0 + k * (q.x * q.y / (l * l + 1.0)) * 2.0);
        if d > 1.0 {
            return (0, 0.0);
        }
        let (u, v) = (q.x / r, q.y / r);
        let inside = (0.5 - d).clamp(0.0, 1.0);
        let rim = (l / r).powi(4);
        // The window it mirrors, a small light below, and light that comes through from behind.
        let g = ((u + 0.40).powi(2) / 0.040 + (v + 0.46 - (u + 0.40) * 0.55).powi(2) / 0.016).sqrt();
        let small = ((u + 0.62).powi(2) + (v + 0.10).powi(2)).sqrt() / 0.060;
        let shine = (smooth(1.0, 0.55, g) * 0.92).max(smooth(1.0, 0.5, small) * 0.75);
        let back = smooth(0.42, 0.95, l / r) * smooth(-0.1, 0.8, (u + v) * 0.7);
        let edge = smooth(-2.2 * line, -0.4 * line, d);
        let rgb = super::stage::mix(super::stage::mix(0xFF9CC4, 0xFF6FA8, rim), 0xFFD9E8, back * 0.75);
        let rgb = super::stage::mix(rgb, 0xF0508F, edge * 0.55);
        let a = (0.36 + 0.34 * rim + 0.20 * edge).max(shine);
        (super::stage::mix(rgb, 0xFFFFFF, shine), a * inside)
    });
}
