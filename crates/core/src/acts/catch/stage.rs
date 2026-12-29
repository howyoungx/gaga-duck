//! What is painted flat around them: shade on the ground, the small star where something is about to come down, crumbs, dust, fire,
//! smoke and paper in the air. There is nothing behind it but the desktop: so all of it is small, and belongs to somebody.
use crate::canvas::{capsule, circle, ink, round_box, star, Canvas};
use crate::rig::Cam;
use crate::util::{back_out, hold, lerp, smooth, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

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

/// Here something is about to turn round and come down: a small star twinkles there until it comes, for `t` seconds of `len`, and
/// then it bursts. A third of what it stands for, so that nobody runs for the star itself; with a dark edge and a pale one around
/// that, it is seen on any desktop.
pub fn twinkle(c: &mut Canvas, mid: Vec2, u: f32, t: f32, len: f32, shown: f32) {
    let (r, a) = (0.095 * u, shown.clamp(0.0, 1.0));
    if t < 0.0 || a <= 0.0 {
        return;
    }
    if t < len {
        let k = back_out((t / 0.14).min(1.0)) * (1.0 + 0.14 * (t * 17.0).sin());
        let turn = Vec2::from_angle(0.5 * (t * 6.0).sin());
        let r = r * k;
        for (grow, rgb) in [(0.030, 0xFFF6DC), (0.014, 0x9A5A10), (0.0, 0xFFC93C)] {
            let grow = grow * u.max(60.0) * k;
            c.shape(mid, r * 1.6 + grow + 1.0, ink(rgb, a), |p| star(turn.rotate(p), r) - grow);
        }
    } else {
        // Five of its tips fly apart.
        let k = (t - len) / TIPS;
        for i in 0..5 {
            let to = Vec2::from_angle((i as f32 * 0.4 - 0.5) * PI);
            let (from, half) = (to * r * (0.9 + 1.7 * k.sqrt()), to * r * 0.34 * (1.0 - k));
            for (grow, rgb) in [(0.013 * u, 0x9A5A10), (0.0, 0xFFC93C)] {
                let w = 0.022 * u * (1.0 - 0.5 * k) + grow;
                c.shape(mid + from, half.length() + w + 1.0, ink(rgb, a * smooth(1.0, 0.6, k)), |p| capsule(p, -half, half, w));
            }
        }
    }
}
/// So long they fly.
pub const TIPS: f32 = 0.20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Crumb(u32),
    /// Kicked up from the ground.
    Dust,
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
            Kind::Dust => (r.range(0.09, 0.15), r.range(0.28, 0.46)),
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
    /// Paper snips, thrown up on both sides of the duck, which is at `x`.
    pub fn confetti(&mut self, n: usize, x: f32, r: &mut Rng) {
        for i in 0..n {
            let m = if i % 2 == 0 { -1.0 } else { 1.0 };
            let (at, v) = (Vec2::new(x + m * r.range(0.5, 1.0), r.range(1.6, 2.2)), Vec2::new(m * r.range(0.2, 2.0), r.range(2.0, 4.0)));
            self.add(Kind::Paper(PAPER[i % PAPER.len()]), at, v, r);
        }
    }
    /// So many of these are there.
    #[cfg(test)]
    pub fn many(&self, of: fn(Kind) -> bool) -> usize {
        self.0.iter().filter(|b| of(b.kind)).count()
    }
    /// All of it is gone.
    pub fn sweep(&mut self) {
        self.0.clear();
    }
    pub fn step(&mut self, dt: f32) {
        for b in &mut self.0 {
            b.t += dt;
            b.at += b.v * dt;
            let (fall, drag) = match b.kind {
                Kind::Crumb(_) | Kind::Goo => (6.0, 0.4),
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
    /// What flies before the duck (`front`), or its dust: that is behind it, and does not hide its feet. The picture reaches so far to
    /// each side and `down`: nothing flies out of it.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, front: bool, [side, down]: [f32; 2], shown: f32) {
        let u = cam.unit;
        for b in self.0.iter().filter(|b| (b.kind != Kind::Dust) == front) {
            let (k, mid) = (b.t / b.len, cam.at(b.at.extend(if front { 0.75 } else { 0.10 })));
            let far = (mid - Vec2::new(cam.x, cam.y)) / u;
            let shown = shown * smooth(side - 0.10, side - 0.40, far.x.abs());
            let a = smooth(1.0, 0.65, k) * shown;
            // Which way it flies, in the picture.
            let along = Vec2::new(b.v.x, -b.v.y) * u;
            match b.kind {
                Kind::Crumb(rgb) => {
                    // No two are alike, and none is round.
                    let half = Vec2::new(1.0, 0.62 + 0.3 * b.spin.sin()) * (b.size * u).max(1.0);
                    let turn = Vec2::from_angle(b.spin + b.t * 9.0);
                    c.shape(mid, half.x * 2.0 + 1.0, ink(rgb, a), |p| round_box(turn.rotate(p), half, half.y * 0.6));
                }
                Kind::Dust => {
                    // Soft all over, and thinner as it spreads. (Below the ground there is not much left of the picture.)
                    let r = (b.size * u * (0.8 + 1.1 * k)).min((down - 0.02 - far.y) * u);
                    if r > 1.0 {
                        c.wash(mid, r, |p| {
                            let left = (1.0 - p.length_squared() / (r * r)).max(0.0);
                            (0xE9D8BC, 0.95 * (1.0 - k) * shown * left * left.sqrt())
                        });
                    }
                }
                Kind::Spark => {
                    // Yellow inside, and red around that: so it is seen on white paper as well.
                    let (r, tail) = (b.size * u * (1.0 - 0.6 * k), along * -0.025);
                    for (grow, rgb) in [(0.010 * u, 0xF4511E), (0.0, mix(0xFFE46B, 0xFF9A1F, k * 1.3))] {
                        c.shape(mid, r + tail.length() + grow + 1.0, ink(rgb, a), |p| capsule(p, tail, Vec2::ZERO, r + grow));
                    }
                }
                Kind::Smoke => {
                    // Three soft puffs that swell as they rise.
                    let r = b.size * u * (0.4 + 0.8 * k.sqrt());
                    for i in 0..3 {
                        let off = Vec2::from_angle(b.spin + i as f32 * TAU / 3.0) * 0.55 * r;
                        c.shape(mid + off, r + 1.0, ink(0xEDE6DD, 0.80 * a), |p| circle(p, 0.8 * r));
                    }
                }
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

/// Fire from outside to inside: how much of its size, and the colour.
const FIRE: [(f32, u32); 3] = [(1.0, 0xF4511E), (0.74, 0xFF9A1F), (0.46, 0xFFE46B)];

/// A tongue of fire out of a beak: thin where it begins, never still, drawn upwards by its own heat. `from`, `to`: the
/// tip of the beak, and where it points; `most`: so far there is room for it; `wind`: what its run does to it; `power` 0 to 1; `t`:
/// seconds.
#[allow(clippy::too_many_arguments)]
pub fn fire(c: &mut Canvas, cam: &Cam, from: Vec2, to: Vec2, most: f32, wind: Vec2, power: f32, t: f32) {
    if power < 0.05 {
        return;
    }
    let (u, across, long) = (cam.unit, to.perp(), (1.25 * power * (1.0 + 0.10 * (t * 27.0).sin())).min(most));
    // A weak one is thin as well as short: it comes out of the beak and goes back into it, and never ends as a ball.
    let thick = (0.55 + 0.45 * power) * smooth(0.0, 0.40, power);
    let on = |k: f32| {
        let wave = k * (0.11 * (t * 24.0 - k * 6.5).sin() + 0.05 * (t * 41.0 - k * 11.0).sin());
        from + to * long * k + across * wave * power + (wind + Vec2::Y * 0.26) * long * k * k
    };
    for (grow, rgb) in FIRE {
        for i in 0..22 {
            let k = i as f32 / 21.0;
            let fat = 0.05 * (1.0 - k) + 0.185 * (k.powf(0.75) * 3.05).sin().max(0.0);
            let r = fat * thick * grow * (1.0 + 0.12 * (t * 33.0 + i as f32 * 2.1).sin()) * u;
            let mid = cam.at(on(k * (0.45 + 0.55 * grow)).extend(0.75));
            if r > 0.6 {
                c.shape(mid, r + 1.0, ink(rgb, 1.0), |p| circle(p, r));
            }
        }
    }
}
