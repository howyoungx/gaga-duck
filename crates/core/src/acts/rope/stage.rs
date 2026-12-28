//! What lies and flies about on the stage: shadows, dust, confetti, stars, a word now and then.
use crate::acts::Room;
use crate::canvas::{self, ink, round_box, Canvas, Ink};
use crate::hud::{cloud, shout};
use crate::props::rope::{self, Line, N};
use crate::rig::Cam;
use crate::util::{self, hold, Rng};
use glam::{Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

/// The duck's height. All measures of the game were found in it, whatever the duck looks like in the end.
pub const H: f32 = 1.95;
/// The card: its middle, half its size (with the shade around it, see hud.rs), and the picture around it: people and ropes
/// come on through that margin.
pub const MID: Vec2 = Vec2::new(0.0, 0.75 * H);
pub const HALF: Vec2 = Vec2::new(1.45 * H + 0.08, H + 0.08);
pub const ROOM: Room = Room { left: 3.25, right: 3.25, up: 3.75, down: 0.75 };
/// Gravity, as the jumps have it at the beginning.
pub const G: f32 = 33.0;

const SHADE: u32 = 0x3A2A1E;
const PAPER: [u32; 6] = [0xFF6F86, 0xFFC83D, 0x4F8EDB, 0x7ED08A, 0xB58AE6, 0xFF9A2E];
/// The clouds in its sky: where, half how wide, and how long after the rope each of them bobs (radians).
const CLOUDS: [(Vec2, f32, f32); 3] = [(Vec2::new(2.04, 2.08), 0.42, 0.3), (Vec2::new(-2.12, 1.70), 0.30, 0.6), (Vec2::new(0.62, 2.97), 0.22, 0.9)];

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Dust,
    Paper(u32),
    Spark,
    /// A sneeze: puffs of breath that fly to the side.
    Breath,
    /// A golden ring that runs out over the ground.
    Halo,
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

/// A word that pops up for a moment.
struct Word {
    text: &'static str,
    at: Vec3,
    size: f32,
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
    /// The clouds, painted once: for so many pixels per duck unit.
    sky: RefCell<(f32, Vec<Canvas>)>,
}

impl Stage {
    /// The clouds over the meadow, behind everybody. They bob with the rope (it is at the angle `a`): up while it is up.
    pub fn clouds(&self, c: &mut Canvas, cam: &Cam, a: f32, shown: f32) {
        let mut sky = self.sky.borrow_mut();
        if sky.0 != cam.unit {
            *sky = (cam.unit, CLOUDS.iter().zip(0..).map(|(o, k)| painted(o.1 * cam.unit, k as f32)).collect());
        }
        for (o, (at, _, late)) in sky.1.iter().zip(CLOUDS) {
            let at = cam.at((at + Vec2::Y * 0.045 * (1.0 - (a - late).cos())).extend(0.0)) - Vec2::new(o.w as f32, o.h as f32) * 0.5;
            c.lay(o, at.x.round() as i32, at.y.round() as i32, shown);
        }
    }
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
    /// Just right! A ring from under its feet, and sparks to its sides.
    pub fn halo(&mut self, rng: &mut Rng) {
        self.put(Kind::Halo, Vec3::new(0.0, 0.0, -0.01), Vec3::ZERO, 0.26, 1.0, rng);
        for side in [-1.0, 1.0] {
            let v = Vec3::new(side * rng.range(1.6, 2.4), rng.range(1.2, 2.0), 0.0);
            self.put(Kind::Spark, Vec3::new(side * 0.55, 0.12, 0.1), v, rng.range(0.22, 0.32), rng.range(0.07, 0.10), rng);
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
    /// Now! For those who jump for the first time, with the space bar (`keys`) or with a tap.
    pub fn call(&mut self, keys: bool) {
        self.word = Some(Word { text: if keys { "按！" } else { "点！" }, at: Vec3::new(1.02, 2.15, 0.6), size: 0.36, t: 0.0, len: 0.32 });
    }
    /// Three, two, one: over its head, for so many seconds.
    pub fn shout(&mut self, text: &'static str, len: f32) {
        self.word = Some(Word { text, at: Vec3::new(0.0, 2.72, 0.6), size: 0.80, t: 0.0, len });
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

    /// The word of a duck, out of the beak of a chick.
    pub fn quack(&mut self, side: f32) {
        self.word = Some(Word { text: "嘎！", at: Vec3::new(side * 1.95, 1.22, 0.6), size: 0.34, t: 0.0, len: 0.55 });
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
                Kind::Halo => {}
            }
        }
        self.motes.retain(|m| m.t < m.len);
    }

    /// Everything flat that is behind (`front` false) or before the duck. Dust is behind it even if it was thrown up before its
    /// toes: it looks out on both sides and below them, and hides neither its feet nor its belly.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, front: bool, shown: f32) {
        for m in &self.motes {
            if (m.at.z > 0.0 && m.kind != Kind::Dust) != front {
                continue;
            }
            let mid = cam.at(m.at);
            let k = m.t / m.len;
            let r = m.size * cam.unit;
            match m.kind {
                Kind::Dust | Kind::Breath => {
                    // Soft all over, and thinner as it spreads.
                    let (rgb, a) = if m.kind == Kind::Dust { (0xFFF9EA, 0.95) } else { (0xFFFFFF, 1.0) };
                    // It does not fly out of the picture.
                    let a = a * (1.0 - k) * shown * smooth(HALF.x, HALF.x - 0.35, m.at.x.abs());
                    ellipse(c, mid, Vec2::splat(r * (0.8 + 1.1 * k)), [0.0, 1.0], rgb, &|d| a * (1.0 - d).sqrt() * (1.0 - d));
                }
                Kind::Halo => {
                    let far = 0.42 + 0.72 * k.sqrt();
                    // It lies on the ground, so it is thinner before and behind.
                    ellipse(c, mid, Vec2::new(r, r * GROUND) * far, [0.915, 1.085], 0xFFCB45, &|d| {
                        (1.0 - (d.sqrt() - 1.0).abs() / 0.085).max(0.0).sqrt() * (1.0 - k * k) * shown
                    });
                }
                Kind::Spark => star(c, mid, r, 0.0, ink(0xFFD75A, hold(m.t, m.len, 0.08, 0.2) * shown)),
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
            let u = cam.unit;
            if let Some(w) = &self.word {
                shout(c, cam.at(w.at), w.size * u, w.t, w.len, shown, w.text);
            }
        }
    }

    fn stars(&self, c: &mut Canvas, cam: &Cam, shown: f32) {
        if self.dizzy < 0.02 {
            return;
        }
        for i in 0..4 {
            let a = self.t * 5.2 + i as f32 * TAU / 4.0;
            let at = Vec3::new(a.cos() * 0.62, self.crown + 0.10 + 0.05 * (a * 2.0).sin(), a.sin() * 0.45);
            // Farther ones are smaller.
            let r = (0.085 + 0.025 * a.sin()) * cam.unit;
            let mid = cam.at(at);
            star(c, mid, r, 0.22 * r, ink(0xFFFFFF, 0.9 * self.dizzy * shown));
            star(c, mid, r, 0.0, ink(0xFFC93C, self.dizzy * shown));
        }
    }
}

/// A cloud, a picture of its own. `half`: half how wide it is, in pixels; `who`: no two are alike.
fn painted(half: f32, who: f32) -> Canvas {
    let size = Vec2::new(2.3, 1.4) * half;
    let mut c = Canvas::new(size.x.ceil() as usize, size.y.ceil() as usize);
    cloud(&mut c, size * 0.5, half, who, 0.95);
    c
}

#[inline(never)]
fn star(c: &mut Canvas, mid: Vec2, r: f32, rim: f32, ink: Ink) {
    c.shape(mid, r * 1.8 + rim, ink, |p| canvas::star(p, r) - rim);
}

fn darker(rgb: u32) -> u32 {
    [16, 8, 0].iter().fold(0, |o, s| o << 8 | (rgb >> s & 255) * 3 / 4)
}

/// The soft shade under feet, `up` above the ground. The duck's own (`size` 1) looks as it always does (fx.rs).
pub fn shadow(c: &mut Canvas, cam: &Cam, tilt: f32, x: f32, z: f32, up: f32, size: f32) {
    let k = 1.0 / (1.0 + up.max(0.0) * 1.6);
    let grow = 0.62 * size * (0.75 + 0.25 * k) * cam.unit;
    ellipse(c, cam.at(Vec3::new(x, 0.0, z + 0.05)), Vec2::new(1.0, 0.11 + tilt.sin()) * grow, [0.0, 1.27], SHADE, &|d| (-d * 2.2).exp() * 0.30 * k);
}

/// How flat a circle on the ground looks, as the camera sees this stage.
const GROUND: f32 = 0.32;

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

/// Whatever crosses the edge of the cloth comes out of nothing, and goes there again: also, the edge of the picture
/// has to stay empty.
pub fn edge(c: &mut Canvas, cam: &Cam) {
    let lo = Vec2::new(cam.x + (MID.x - HALF.x) * cam.unit, cam.y - (MID.y + HALF.y) * cam.unit);
    let hi = Vec2::new(cam.x + (MID.x + HALF.x) * cam.unit, cam.y - (MID.y - HALF.y) * cam.unit);
    let size = Vec2::new(c.w as f32, c.h as f32);
    // How much is left at a place outside: 1 at the cloth, 0 on the last pixels.
    let left = |x: f32, lo: f32, hi: f32, end: f32| {
        let k = if x < lo { (x - 1.5) / (lo - 1.5) } else if x > hi { (end - 1.5 - x) / (end - 1.5 - hi) } else { 1.0 };
        smooth(0.0, 1.0, k)
    };
    let across: Vec<f32> = (0..c.w).map(|x| left(x as f32 + 0.5, lo.x, hi.x, size.x)).collect();
    // On the cloth nothing fades: most of the picture need not be looked at.
    let mid = across.iter().position(|a| *a >= 1.0).unwrap_or(c.w)..across.iter().rposition(|a| *a >= 1.0).map_or(c.w, |x| x + 1);
    for y in 0..c.h {
        let down = left(y as f32 + 0.5, lo.y, hi.y, size.y);
        let mut fade = |from: usize, to: usize| {
            for (p, a) in c.px[y * c.w..][from..to].iter_mut().zip(&across[from..]) {
                let k = (down * a * 256.0) as u32;
                *p = p.map(|v| (v as u32 * k >> 8) as u8);
            }
        };
        if down < 1.0 {
            fade(0, c.w);
        } else {
            fade(0, mid.start);
            fade(mid.end, c.w);
        }
    }
}

/// Inside the cloth?
pub fn holds(at: Vec2) -> bool {
    (at - MID).abs().cmple(HALF).all()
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

/// Reeled in from where it is, so far: its end flies up to the wing at `hand` first, and draws the piece next to it straight; then
/// all of it runs into the loops there, the way it lay. So it goes nowhere where it has not been, and no bend gets sharper.
#[inline(never)]
pub fn reeled(hand: Vec3, from: &Line, u: f32) -> Line {
    const PICKS: f32 = 0.18;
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
