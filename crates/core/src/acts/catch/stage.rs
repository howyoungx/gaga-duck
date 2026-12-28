//! What is painted flat on the stage: the clouds that good things fall out of, shade on the ground, crumbs, dust, fire,
//! smoke and paper in the air.
use crate::canvas::{capsule, circle, ink, round_box, Canvas};
use crate::hud::cloud;
use crate::rig::Cam;
use crate::util::{hold, lerp, smooth, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// Between two colours (0xRRGGBB).
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = |s: u32| lerp((a >> s & 255) as f32, (b >> s & 255) as f32, t.clamp(0.0, 1.0)) as u32;
    f(16) << 16 | f(8) << 8 | f(0)
}

/// The shade of something round that is `up` above the ground, at a spot of it (x, z).
pub fn shade(c: &mut Canvas, cam: &Cam, x: f32, z: f32, half: f32, up: f32, dark: f32) {
    let k = 1.0 / (1.0 + up.max(0.0) * 0.9);
    let mid = cam.at(Vec3::new(x, 0.0, z));
    let (rx, ry) = (half * cam.unit * (0.7 + 0.3 * k), half * cam.unit * 0.24 * (0.7 + 0.3 * k));
    c.wash(mid, rx * 1.35, |p| {
        let d = (p.x / rx).powi(2) + (p.y / ry).powi(2);
        (0x4A2C14, if d < 1.8 { (-d * 2.0).exp() * dark * k * smooth(1.8, 1.2, d) } else { 0.0 })
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Crumb(u32),
    /// Kicked up from the ground: dust, and blades of grass.
    Dust,
    Grass,
    /// Flies out of the fire.
    Spark,
    Smoke,
    /// What is left of a bubble.
    Goo,
    Paper(u32),
}

/// The colours of paper snips, as in the rope game.
const PAPER: [u32; 6] = [0xFF6F86, 0xFFC83D, 0x4F8EDB, 0x7ED08A, 0xB58AE6, 0xFF9A2E];

#[derive(Clone, Copy)]
struct Bit {
    kind: Kind,
    at: Vec2,
    v: Vec2,
    size: f32,
    t: f32,
    len: f32,
    spin: f32,
}

/// Small things in the air that come to rest on the ground.
#[derive(Default)]
pub struct Bits(Vec<Bit>);

/// More than so many at a time nobody can count.
const MOST: usize = 130;

impl Bits {
    pub fn add(&mut self, kind: Kind, at: Vec2, v: Vec2, r: &mut Rng) {
        if self.0.len() >= MOST {
            self.0.remove(0);
        }
        let (size, len) = match kind {
            Kind::Crumb(_) => (r.range(0.012, 0.027), r.range(0.35, 0.60)),
            Kind::Dust => (r.range(0.05, 0.10), r.range(0.28, 0.50)),
            Kind::Grass => (r.range(0.035, 0.06), r.range(0.7, 1.1)),
            Kind::Spark => (r.range(0.018, 0.034), r.range(0.20, 0.38)),
            Kind::Smoke => (r.range(0.11, 0.15), r.range(0.8, 1.1)),
            Kind::Goo => (r.range(0.03, 0.07), r.range(0.6, 1.0)),
            Kind::Paper(_) => (r.range(0.055, 0.08), r.range(1.5, 2.3)),
        };
        self.0.push(Bit { kind, at, v, size, t: 0.0, len, spin: r.range(0.0, TAU) });
    }
    /// So many of one kind, thrown apart from one spot.
    pub fn throw(&mut self, n: usize, kind: Kind, at: Vec2, v: Vec2, wild: f32, r: &mut Rng) {
        for _ in 0..n {
            let to = Vec2::from_angle(r.range(0.0, TAU)) * r.range(0.2, 1.0) * wild;
            self.add(kind, at, v + to, r);
        }
    }
    /// Paper snips, thrown up on both sides of the duck.
    pub fn confetti(&mut self, n: usize, r: &mut Rng) {
        for i in 0..n {
            let m = if i % 2 == 0 { -1.0 } else { 1.0 };
            let (at, v) = (Vec2::new(m * r.range(0.5, 1.0), r.range(1.6, 2.2)), Vec2::new(m * r.range(0.2, 2.0), r.range(2.0, 4.0)));
            self.add(Kind::Paper(PAPER[i % PAPER.len()]), at, v, r);
        }
    }
    /// What is further out than this is gone: the cloth has been rolled up, and all that lay on it.
    pub fn sweep(&mut self, half: f32) {
        self.0.retain(|b| b.at.x.abs() < half);
    }
    pub fn step(&mut self, dt: f32) {
        for b in &mut self.0 {
            b.t += dt;
            b.at += b.v * dt;
            let (fall, drag) = match b.kind {
                Kind::Crumb(_) | Kind::Goo | Kind::Grass => (6.0, 0.4),
                Kind::Dust => (-0.2, 5.0),
                Kind::Spark => (-1.0, 1.8),
                Kind::Smoke => (-0.9, 1.6),
                // It sails down, swinging from side to side.
                Kind::Paper(_) => (3.4, 2.2),
            };
            if let Kind::Paper(_) = b.kind {
                b.at.x += (b.t * 5.0 + b.spin).sin() * 0.5 * dt;
            }
            b.v.y -= fall * dt;
            b.v *= (-drag * dt).exp();
            if b.at.y < 0.03 && b.v.y < 0.0 {
                b.at.y = 0.03;
                b.v = if b.v.y < -0.6 && matches!(b.kind, Kind::Crumb(_)) { b.v * Vec2::new(0.5, -0.35) } else { Vec2::ZERO };
            }
        }
        self.0.retain(|b| b.t < b.len);
    }
    /// What flies before the duck (`front`), or its dust: that is behind it, and does not hide its feet.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, front: bool) {
        let u = cam.unit;
        for b in self.0.iter().filter(|b| (b.kind != Kind::Dust) == front) {
            let (k, mid) = (b.t / b.len, cam.at(b.at.extend(0.75)));
            let a = smooth(1.0, 0.65, k);
            // Which way it flies, in the picture.
            let along = Vec2::new(b.v.x, -b.v.y) * u;
            match b.kind {
                Kind::Crumb(rgb) => {
                    // No two are alike, and none is round.
                    let half = Vec2::new(1.0, 0.62 + 0.3 * b.spin.sin()) * (b.size * u).max(1.0);
                    let turn = Vec2::from_angle(b.spin + b.t * 9.0);
                    c.shape(mid, half.x * 2.0 + 1.0, ink(rgb, a), |p| round_box(turn.rotate(p), half, half.y * 0.6));
                }
                Kind::Grass => {
                    let half = Vec2::from_angle(b.spin + b.t * 7.0 * b.v.x.signum()) * b.size * u;
                    let w = (0.011 * u).max(0.8);
                    c.shape(mid, half.length() + w + 1.0, ink(0x86BD6A, a), |p| capsule(p, -half, half, w));
                }
                Kind::Dust => {
                    let r = b.size * u * (0.7 + 0.9 * k);
                    c.shape(mid, r + 2.0, ink(0xE8D9BD, 0.75 * (1.0 - k)), |p| circle(p, r));
                }
                Kind::Spark => {
                    let (r, tail) = (b.size * u * (1.0 - 0.6 * k), along * -0.025);
                    c.wash(mid, r * 3.5, |p| (0xFFA030, 0.45 * a * smooth(1.0, 0.0, p.length() / (r * 3.5)).powi(2)));
                    c.shape(mid, r + tail.length() + 1.0, ink(mix(0xFFE46B, 0xF4511E, k * 1.3), a), |p| capsule(p, tail, Vec2::ZERO, r));
                }
                // Little clouds, like those above.
                Kind::Smoke => cloud(c, mid, b.size * u * (0.5 + 1.3 * k.sqrt()), b.spin * 3.0, 0.95 * a),
                Kind::Goo => {
                    let r = b.size * u;
                    c.shape(mid, r + 1.0, ink(0xFF7FB0, a), |p| circle(p, r));
                    c.shape(mid - Vec2::splat(r * 0.35), r, ink(0xFFD6E6, a), |p| circle(p, r * 0.3));
                }
                Kind::Paper(rgb) => {
                    // It turns over and over, and is darker on its back.
                    let (over, r) = ((b.t * 9.0 + b.spin).cos(), b.size * u);
                    let (half, turn) = (Vec2::new(r, r * 0.62 * over.abs().max(0.12)), Vec2::from_angle(-b.t * 2.4 - b.spin));
                    let rgb = if over > 0.0 { rgb } else { mix(rgb, 0x000000, 0.25) };
                    c.shape(mid, r * 1.4, ink(rgb, hold(b.t, b.len, 0.02, 0.4)), |p| round_box(turn.rotate(p), half, 1.0));
                }
            }
        }
    }
}

/// Whatever crosses the edge of the cloth comes out of nothing, and goes there again: the edge of the picture has to stay
/// empty. The cloth: half its width, how far it goes up and down from the ground.
pub fn edge(c: &mut Canvas, cam: &Cam, half: f32, top: f32, low: f32) {
    let (lo, hi) = (Vec2::new(cam.x - half * cam.unit, cam.y - top * cam.unit), Vec2::new(cam.x + half * cam.unit, cam.y + low * cam.unit));
    // How much is left at a place outside: all at the cloth, nothing on the last pixels.
    let left = |x: usize, lo: f32, hi: f32, end: usize| {
        let (x, end) = (x as f32 + 0.5, end as f32);
        (smooth(1.0, lo.max(2.0), x) * smooth(end - 1.0, hi.min(end - 2.0), x) * 256.0) as u32
    };
    let across: Vec<u32> = (0..c.w).map(|x| left(x, lo.x, hi.x, c.w)).collect();
    for y in 0..c.h {
        let down = left(y, lo.y, hi.y, c.h);
        for (p, a) in c.px[y * c.w..(y + 1) * c.w].iter_mut().zip(&across) {
            let k = down * a >> 8;
            if k < 256 && p[3] > 0 {
                *p = p.map(|v| (v as u32 * k >> 8) as u8);
            }
        }
    }
}

/// Fire from outside to inside: how much of its size, and the colour.
const FIRE: [(f32, u32); 3] = [(1.0, 0xF4511E), (0.74, 0xFF9A1F), (0.46, 0xFFE46B)];

/// A tongue of fire out of a beak: thin where it begins, never still, drawn upwards by its own heat. `from`, `to`: the
/// tip of the beak, and where it points; `wind`: what its run does to it; `power` 0 to 1; `t`: seconds.
pub fn fire(c: &mut Canvas, cam: &Cam, from: Vec2, to: Vec2, wind: Vec2, power: f32, t: f32) {
    if power < 0.05 {
        return;
    }
    let (u, across, long) = (cam.unit, to.perp(), 1.25 * power * (1.0 + 0.10 * (t * 27.0).sin()));
    let on = |k: f32| {
        let wave = k * (0.11 * (t * 24.0 - k * 6.5).sin() + 0.05 * (t * 41.0 - k * 11.0).sin());
        from + to * long * k + across * wave * power + (wind + Vec2::Y * 0.26) * long * k * k
    };
    let (glow, r) = (cam.at(on(0.5).extend(0.75)), 0.95 * long * u);
    c.wash(glow, r, |p| (0xFFA030, 0.26 * power * smooth(1.0, 0.0, p.length() / r).powi(2)));
    for (grow, rgb) in FIRE {
        for i in 0..22 {
            let k = i as f32 / 21.0;
            let fat = 0.05 * (1.0 - k) + 0.185 * (k.powf(0.75) * 3.05).sin().max(0.0);
            let r = fat * (0.55 + 0.45 * power) * grow * (1.0 + 0.12 * (t * 33.0 + i as f32 * 2.1).sin()) * u;
            let mid = cam.at(on(k * (0.45 + 0.55 * grow)).extend(0.75));
            if r > 0.6 {
                c.shape(mid, r + 1.0, ink(rgb, 1.0), |p| circle(p, r));
            }
        }
    }
}
