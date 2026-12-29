//! What lies and flies about around them: shadows, dust, confetti, stars, a word now and then. There is no floor under it but
//! the desktop: so all of it is small, and belongs to somebody. Clicks go through it.
use super::chicks::POST;
use super::SWING;
use crate::acts::Room;
use crate::canvas::{self, ink, round_box, Canvas, Ink};
use crate::hud::{catches, round, shout, Floor};
use crate::props::rope::{self, Line, N};
use crate::rig::Cam;
use crate::util::{self, hold, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The duck's height. All measures of the game were found in it, whatever the duck looks like in the end.
pub const H: f32 = 1.95;
/// What they take up, from the ground to over the rope: its middle, half its size.
pub const MID: Vec2 = Vec2::new(0.0, 1.13);
pub const HALF: Vec2 = Vec2::new(POST + 0.45, 1.30);
/// So far out the chicks get when they sway with the rope, lean back and stretch a wing out: all of that has to be on the screen.
pub const REACH: f32 = POST + 0.68;
/// The picture around all this, with room for the count that hangs over the rope.
pub const ROOM: Room = Room { left: REACH + 0.04, right: REACH, up: 3.56, down: 0.42 };
/// Gravity, as the jumps have it at the beginning.
pub const G: f32 = 33.0;

const SHADE: u32 = 0x3A2A1E;
const PAPER: [u32; 6] = [0xFF6F86, 0xFFC83D, 0x4F8EDB, 0x7ED08A, 0xB58AE6, 0xFF9A2E];
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dust,
    Paper(u32),
    Spark,
    /// A sneeze: puffs of breath that fly to the side.
    Breath,
}

#[derive(Clone, Copy)]
struct Mote {
    kind: Kind,
    at: Vec3,
    v: Vec3,
    t: f32,
    len: f32,
    size: f32,
    spin: f32,
}

/// A word that a chick calls out: which, on which side it stands, and for how long.
struct Word {
    text: &'static str,
    side: f32,
    t: f32,
    len: f32,
}

#[derive(Default)]
pub struct Stage {
    motes: Vec<Mote>,
    word: Option<Word>,
    /// Stars that go round its head, 0 to 1, and how high they are.
    pub dizzy: f32,
    pub crown: f32,
    t: f32,
    /// The ground under them.
    pub floor: Floor,
}

impl Stage {
    #[inline(never)]
    fn put(&mut self, kind: Kind, at: Vec3, v: Vec3, len: f32, size: f32, rng: &mut Rng) {
        if self.motes.len() > 90 {
            self.motes.remove(0);
        }
        self.motes.push(Mote { kind, at, v, t: 0.0, len, size, spin: rng.range(0.0, TAU) });
    }
    /// Dust from the ground: `n` puffs before the feet and `n` behind them, flying off with `force`.
    pub fn dust(&mut self, x: f32, n: usize, force: f32, rng: &mut Rng) {
        for i in 0..n * 2 {
            let front = if i % 2 == 0 { 1.0 } else { -1.0 };
            let side = (i / 2) as f32 - (n as f32 - 1.0) * 0.5 + rng.range(-0.3, 0.3);
            let at = Vec3::new(x + side * 0.34, 0.03, front * 0.32);
            let v = Vec3::new(side * 1.5 + rng.range(-0.3, 0.3), rng.range(0.3, 0.7), front * 0.9) * force;
            self.put(Kind::Dust, at, v, rng.range(0.28, 0.42), rng.range(0.10, 0.15) * (0.6 + 0.4 * force), rng);
        }
    }
    /// Dust that comes out from under whoever comes down, on both sides: `n` puffs on each, `wide` from the middle, flying off with
    /// `force`.
    pub fn sides(&mut self, wide: f32, n: usize, force: f32, rng: &mut Rng) {
        for i in 0..n * 2 {
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = Vec3::new(way * (wide + rng.range(-0.08, 0.08)), 0.03, 0.0);
            let v = Vec3::new(way * 1.5 + rng.range(-0.3, 0.3), rng.range(0.3, 0.7), 0.0) * force;
            self.put(Kind::Dust, at, v, rng.range(0.28, 0.42), rng.range(0.10, 0.15) * (0.6 + 0.4 * force), rng);
        }
    }
    /// Something heavy came down, `wide` to both sides of its middle: a ring of dust all round it.
    pub fn crash(&mut self, x: f32, wide: f32, force: f32, rng: &mut Rng) {
        for i in 0..14 {
            let a = (i as f32 + rng.range(-0.3, 0.3)) / 14.0 * TAU;
            let d = Vec3::new(a.cos(), 0.0, a.sin() * 0.7);
            let v = d * rng.range(1.6, 2.6) * force + Vec3::Y * rng.range(0.3, 0.9);
            self.put(Kind::Dust, Vec3::new(x, 0.05, 0.0) + d * wide, v, rng.range(0.4, 0.65), rng.range(0.10, 0.17), rng);
        }
    }
    /// So many snips of paper are there.
    #[cfg(test)]
    pub fn papers(&self) -> usize {
        self.motes.iter().filter(|m| matches!(m.kind, Kind::Paper(_))).count()
    }
    pub fn confetti(&mut self, n: usize, rng: &mut Rng) {
        for i in 0..n {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let at = Vec3::new(side * rng.range(0.5, 1.0), rng.range(1.6, 2.2), 0.4);
            let v = Vec3::new(side * rng.range(0.2, 2.0), rng.range(2.0, 4.0), rng.range(-0.3, 0.3));
            self.put(Kind::Paper(PAPER[i % PAPER.len()]), at, v, rng.range(1.5, 2.3), rng.range(0.055, 0.08), rng);
        }
    }
    pub fn spark(&mut self, at: Vec3, rng: &mut Rng) {
        let v = Vec3::new(rng.range(-0.4, 0.4), rng.range(-0.2, 0.5), 0.0);
        self.put(Kind::Spark, at, v, rng.range(0.3, 0.5), rng.range(0.06, 0.09), rng);
    }
    /// Just right! Small golden stars fly out from under its feet, to both sides.
    pub fn just_right(&mut self, rng: &mut Rng) {
        for i in 0..6 {
            let (side, far) = (if i % 2 == 0 { -1.0 } else { 1.0 }, (i / 2) as f32);
            let v = Vec3::new(side * (1.1 + 0.75 * far + rng.range(-0.2, 0.2)), 2.1 - 0.55 * far + rng.range(-0.2, 0.2), 0.0);
            self.put(Kind::Spark, Vec3::new(side * 0.55, 0.10, 0.1), v, rng.range(0.30, 0.42), rng.range(0.075, 0.105), rng);
        }
    }
    /// The rope brushes the ground on one side only: before its toes (1) or behind its heels (-1).
    pub fn scuff(&mut self, z: f32, rng: &mut Rng) {
        for x in [-0.5, -0.18, 0.18, 0.5] {
            let v = Vec3::new(x * 3.0, rng.range(0.5, 1.0), z * 1.4);
            self.put(Kind::Dust, Vec3::new(x, 0.04, z * 0.40), v, rng.range(0.32, 0.45), rng.range(0.15, 0.20), rng);
        }
    }
    pub fn breath(&mut self, at: Vec3, way: Vec3, rng: &mut Rng) {
        for _ in 0..5 {
            let v = way * rng.range(0.6, 1.2) + Vec3::new(0.0, rng.range(-0.4, 0.4), rng.range(-0.2, 0.2));
            self.put(Kind::Breath, at, v, rng.range(0.3, 0.5), rng.range(0.07, 0.12), rng);
        }
    }
    /// Now! For those who jump for the first time, with the space bar (`keys`) or with a tap: the chick on that `side` calls it.
    pub fn call(&mut self, keys: bool, side: f32) {
        self.word = Some(Word { text: if keys { "按！" } else { "点！" }, side, t: 0.0, len: 0.34 });
    }

    /// Takes its dust away, to see the same picture without it. What comes back puts it there again.
    #[cfg(test)]
    pub fn swept(&mut self) -> impl FnOnce(&mut Self) {
        let all = self.motes.clone();
        self.motes.retain(|m| m.kind != Kind::Dust);
        |s| s.motes = all
    }

    #[cfg(test)]
    pub fn word(&self) -> &'static str {
        self.word.as_ref().map_or("", |w| w.text)
    }
    /// The side on which that is; 0: nobody calls out anything.
    #[cfg(test)]
    pub fn side(&self) -> f32 {
        self.word.as_ref().map_or(0.0, |w| w.side)
    }

    /// The word of a duck, out of the beak of a chick.
    pub fn quack(&mut self, side: f32) {
        self.word = Some(Word { text: "嘎！", side, t: 0.0, len: 0.55 });
    }

    /// Whatever is called out just now is over at once: something else is about to come up there.
    pub fn hush(&mut self) {
        if let Some(w) = &mut self.word {
            w.len = w.len.min(w.t + 0.08);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        if let Some(w) = &mut self.word {
            w.t += dt;
        }
        self.word.take_if(|w| w.t >= w.len);
        for m in &mut self.motes {
            m.t += dt;
            m.at += m.v * dt;
            match m.kind {
                // Paper sails down, swinging from side to side.
                Kind::Paper(_) => {
                    m.v *= 1.0 - (2.2 * dt).min(1.0);
                    m.v.y -= 3.4 * dt;
                    m.at.x += (m.t * 5.0 + m.spin).sin() * 0.5 * dt;
                    if m.at.y < 0.0 {
                        (m.at.y, m.v) = (0.0, Vec3::ZERO);
                    }
                }
                Kind::Dust | Kind::Breath => m.v *= 1.0 - (5.0 * dt).min(1.0),
                Kind::Spark => m.v.y -= 6.0 * dt,
            }
        }
        self.motes.retain(|m| m.t < m.len);
    }

    /// Everything flat that is behind (`front` false) or before the duck. Dust is behind it even if it was thrown up before its
    /// toes: it looks out on both sides and below them, and hides neither its feet nor its belly.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, front: bool, shown: f32) {
        for m in &self.motes {
            if (m.kind == Kind::Dust) == front {
                continue;
            }
            let mid = cam.at(m.at);
            let k = m.t / m.len;
            let r = m.size * cam.unit;
            // It does not fly out of the picture.
            let far = (mid - Vec2::new(cam.x, cam.y)) / cam.unit;
            let shown = shown * smooth(ROOM.left - 0.18, ROOM.left - 0.50, far.x.abs()) * smooth(ROOM.up - 0.18, ROOM.up - 0.50, -far.y);
            match m.kind {
                Kind::Dust | Kind::Breath => {
                    // Soft all over, and thinner as it spreads.
                    let (rgb, a) = if m.kind == Kind::Dust { (0xE9D8BC, 0.95) } else { (0xFFFFFF, 1.0) };
                    let a = a * (1.0 - k) * shown;
                    // (Before its toes there is not much left of the picture.)
                    let wide = (r * (0.8 + 1.1 * k)).min((ROOM.down - 0.02 - far.y) * cam.unit);
                    if wide > 1.0 {
                        ellipse(c, mid, Vec2::splat(wide), [0.0, 1.0], rgb, &|d| a * (1.0 - d).sqrt() * (1.0 - d));
                    }
                }
                Kind::Spark => {
                    let shown = shown * smooth(ROOM.down - 0.18, ROOM.down - 0.28, far.y);
                    star(c, mid, r, 0.0, ink(0xFFD75A, hold(m.t, m.len, 0.08, 0.2) * shown));
                }
                Kind::Paper(rgb) => {
                    // A bit of paper that turns over and over as it falls.
                    let (turn, roll) = ((m.t * 9.0 + m.spin).cos(), m.t * 2.4 + m.spin);
                    let half = Vec2::new(r, r * 0.62 * turn.abs().max(0.12));
                    let (sin, cos) = roll.sin_cos();
                    let rgb = if turn > 0.0 { rgb } else { darker(rgb) };
                    c.shape(mid, r * 1.4, ink(rgb, hold(m.t, m.len, 0.02, 0.4) * shown), |p| {
                        round_box(Vec2::new(p.x * cos + p.y * sin, p.y * cos - p.x * sin), half, 1.0)
                    });
                }
            }
        }
        if front {
            self.stars(c, cam, shown);
            if let Some(w) = &self.word {
                shout(c, cam.at(Vec3::new(w.side * (POST + 0.02), 1.62, 0.2)), (0.25 * cam.unit).max(17.0), w.t, w.len, shown, w.text);
            }
        }
    }

    fn stars(&self, c: &mut Canvas, cam: &Cam, shown: f32) {
        if self.dizzy < 0.02 {
            return;
        }
        for i in 0..4 {
            let a = self.t * 5.2 + i as f32 * TAU / 4.0;
            let at = Vec3::new(a.cos() * 0.66, self.crown - 0.12 + 0.05 * (a * 2.0).sin(), a.sin() * 0.45);
            // Farther ones are smaller; and behind its head they are not to be seen.
            let r = (0.085 + 0.025 * a.sin()) * cam.unit;
            if a.sin() < 0.0 && at.x.abs() < 0.50 {
                continue;
            }
            let mid = cam.at(at);
            star(c, mid, r, 0.22 * r, ink(0xFFFFFF, 0.9 * self.dizzy * shown));
            star(c, mid, r, 0.0, ink(0xFFC93C, self.dizzy * shown));
        }
    }
}

#[inline(never)]
fn star(c: &mut Canvas, mid: Vec2, r: f32, rim: f32, ink: Ink) {
    c.shape(mid, r * 1.8 + rim, ink, |p| canvas::star(p, r) - rim);
}

fn darker(rgb: u32) -> u32 {
    [16, 8, 0].iter().fold(0, |o, s| o << 8 | (rgb >> s & 255) * 3 / 4)
}

/// The soft shade under the feet of a chick at `at`: like that of the duck (fx.rs), times `size`. `shown`: how much of it there is.
pub fn shadow(c: &mut Canvas, cam: &Cam, tilt: f32, at: Vec3, size: f32, shown: f32) {
    let k = 1.0 / (1.0 + at.y.max(0.0) * 1.6);
    let grow = 0.62 * size * (0.75 + 0.25 * k) * cam.unit;
    if shown > 0.0 {
        ellipse(c, cam.at(Vec3::new(at.x, 0.0, at.z + 0.05)), Vec2::new(1.0, 0.11 + tilt.sin()) * grow, [0.0, 1.27], SHADE, &|d| (-d * 2.2).exp() * 0.30 * k * shown);
    }
}

/// Something flat on the ground: `alpha` for the square of the distance from its middle, 1 on the ellipse; painted from
/// `reach[0]` to `reach[1]` times its size.
fn ellipse(c: &mut Canvas, mid: Vec2, half: Vec2, reach: [f32; 2], rgb: u32, alpha: &dyn Fn(f32) -> f32) {
    let rows = |v: f32| (mid.y + half.y * v).max(0.0) as usize;
    for y in rows(-reach[1])..(rows(reach[1]) + 1).min(c.h) {
        let v = ((y as f32 + 0.5 - mid.y) / half.y).powi(2);
        // Half as wide as it is here, and as the hole in it.
        let [hole, wide] = reach.map(|r| (r * r - v).max(0.0).sqrt() * half.x);
        let mut paint = |from: f32, to: f32| {
            for x in (from - 0.5).ceil().max(0.0) as usize..((to - 0.5).ceil().max(0.0) as usize).min(c.w) {
                c.blend(x, y, rgb, alpha(v + ((x as f32 + 0.5 - mid.x) / half.x).powi(2)));
            }
        };
        paint(mid.x - wide, mid.x - hole);
        paint(mid.x + hole, mid.x + wide);
    }
}

/// Between them a press is meant for the game and kept from what lies behind, though there is nothing to be seen: from one chick to
/// the other, a little below the line of its feet, and from `LOW` on under an arch that is somewhat wider than the rope ever gets.
pub fn keeps(c: &mut Canvas, cam: &Cam) {
    let (mid, half) = ((TOP - UNDER) * 0.5, (TOP + UNDER) * 0.5);
    let wide = |v: f32| round(((mid - v * half - LOW) / (TOP - LOW)).max(0.0));
    catches(c, Vec2::new(cam.x, cam.y - mid * cam.unit), Vec2::new(WIDE, half) * cam.unit, wide);
}
const TOP: f32 = SWING.high + 0.06;
const WIDE: f32 = POST - 0.06;
const LOW: f32 = 0.55;
const UNDER: f32 = 0.08;
/// How far a hand is from where it counts as there (0: it is). Nobody sees where that ends: so it goes further than anything that
/// is to be seen, to the chip in the corner and past the count; and so far `below` its feet it is there as well.
pub fn beyond(at: Vec2, below: f32) -> f32 {
    let at = at.with_y(if at.y < 0.0 { (at.y + below).min(0.0) } else { at.y });
    ((at - MID - Vec2::Y * 0.25).abs() - HALF - Vec2::new(0.50, 0.75)).max(Vec2::ZERO).length()
}

/// The one of util.rs. This and other small sums are called here, not copied to every place where they are needed: there
/// are more than a hundred of them, and people have to wait for the page.
#[inline(never)]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    util::smooth(a, b, x)
}

/// Up and down on a path like a thrown ball's: 0 at both ends, 1 in the middle.
#[inline(never)]
pub fn arc(t: f32) -> f32 {
    if (0.0..=1.0).contains(&t) { 4.0 * t * (1.0 - t) } else { 0.0 }
}

/// Swings and dies away: `t` seconds after a shove.
#[inline(never)]
pub fn ring(t: f32, hz: f32, fade: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (t * hz * 2.0 * PI).sin() * (-t * fade).exp() }
}

/// A spot of the rope, 0 to 1, in the loops on the wing at `hand`, when it is in them up to `left`. They turn round as it runs in
/// or out, and it always leaves them at the same spot.
#[inline(never)]
fn coil(hand: Vec3, left: f32, s: f32) -> Vec3 {
    let (sin, cos) = ((s - left) * 3.0 * TAU - 0.3).sin_cos();
    // It begins in the wing itself.
    hand + Vec3::new(0.16 * sin, 0.16 * (cos - 0.6), 0.06 + 0.05 * s) * smooth(0.0, 0.10, s)
}

/// The rope on its way from one wing to the other: so much of it, 0 to 1, has left the loops on the wing at `hand`. Its far end
/// flies ahead, past the duck and below its beak, to where it belongs on the line `to`. (A line behind the duck stays behind it.)
#[inline(never)]
pub fn thrown(hand: Vec3, to: &Line, u: f32) -> Line {
    let left = 1.0 - u;
    let loops = coil(hand, left, left) - hand;
    let past = Vec3::new(0.0, 0.40, if to[N / 2].z < -0.4 { -1.15 } else { 1.15 }) * arc(u);
    std::array::from_fn(|i| {
        let s = i as f32 / (N - 1) as f32;
        if s <= left {
            return coil(hand, left, s);
        }
        let q = (s - left) / u;
        let x = q * (N - 1) as f32;
        let k = (x as usize).min(N - 2);
        let there = to[k].lerp(to[k + 1], x - k as f32) - hand;
        hand + there * u + loops * (1.0 - q).powi(3) + past * q
    })
}

/// So much of the reeling is the first part of it (see below).
pub const PICKS: f32 = 0.18;
/// Reeled in from where it is, so far: its end flies up to the wing at `hand` first, and draws the piece next to it straight; then
/// all of it runs into the loops there, the way it lay. So it goes nowhere where it has not been, and no bend gets sharper.
#[inline(never)]
pub fn reeled(hand: Vec3, from: &Line, u: f32) -> Line {
    const STRAIGHT: f32 = 1.6;
    let far = lengths(from);
    let there = spot(from, &far, STRAIGHT);
    let picked = smooth(0.0, PICKS, u);
    let up = Vec3::Y * (0.6 * hand.distance(from[0]) * arc(picked));
    let way = std::array::from_fn(|i| {
        let x = (far[i] / STRAIGHT).min(1.0);
        from[i].lerp(hand.lerp(there, x), picked * smooth(1.0, 0.5, x)) + up * (1.0 - x).powi(2)
    });
    let (long, now) = (far[N - 1].max(1e-6), lengths(&way));
    let left = ((u - PICKS) / (1.0 - PICKS)).max(0.0);
    let loops = coil(hand, left, left) - hand;
    std::array::from_fn(|i| {
        let s = far[i] / long;
        if s < left {
            return coil(hand, left, s);
        }
        let p = spot(&way, &now, (s - left) * long.min(now[N - 1]));
        p + loops * smooth(0.5, 0.0, p.distance(hand))
    })
}
/// How far along the line each of its points is.
fn lengths(line: &Line) -> [f32; N] {
    let mut far = [0.0; N];
    for i in 1..N {
        far[i] = far[i - 1] + line[i].distance(line[i - 1]);
    }
    far
}
/// The spot so far along it.
fn spot(line: &Line, far: &[f32; N], x: f32) -> Vec3 {
    let i = far.partition_point(|f| *f < x).clamp(1, N - 1);
    let part = (x - far[i - 1]) / (far[i] - far[i - 1]).max(1e-6);
    rope::along(line, ((i - 1) as f32 + part) / (N - 1) as f32)[0]
}
