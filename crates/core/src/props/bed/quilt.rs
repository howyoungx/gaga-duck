//! The quilt: a sheet that follows the sleeper's body, puffed up between its seams, with a few folds that were each
//! put where they are on purpose.
use super::clay::weave;
use super::field::Field;
use super::light::Tri;
use super::prints::{noise, ACROSS, ALONG, KINDS, PATCH, PATCHES};
use super::{Thing, FOOT, HALF, TOP};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::util::smooth;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Corners along one patch: close together at the seams, where the cloth dips.
const STEPS: [f32; CELL] = [0.0, 0.045, 0.13, 0.24, 0.37, 0.50, 0.63, 0.76, 0.87, 0.955];
const CELL: usize = 10;
pub const COLS: usize = ACROSS * CELL + 1;
pub const ROWS: usize = ALONG * CELL + 1;
const LONG: f32 = ALONG as f32 * PATCH.y;
const WIDE: f32 = ACROSS as f32 * PATCH.x;

/// The feet under the quilt: how far from the middle, and where along the bed.
pub const FEET: Vec2 = Vec2::new(0.29, 0.76);

/// How high it lies on the bare mattress.
pub const LOW: f32 = TOP + 0.03;

/// How high things reach above the floor, looked at from straight above.
#[derive(Clone)]
pub struct Hill(Field);

impl Hill {
    pub fn flat(low: f32) -> Hill {
        Hill(Field::new(Vec2::new(-1.04, -0.90), Vec2::new(1.04, 1.18), 0.04, low))
    }
    pub fn of(tris: &[Tri], low: f32) -> Hill {
        let mut h = Self::flat(low);
        h.0.stamp(tris.iter().copied(), |v, y| *v = v.max(y));
        h
    }
    /// Heavy cloth laid over it: from whatever sticks up it falls away like a tent, never steeper than `steep`.
    pub fn cover(mut self, steep: f32) -> Hill {
        let (h, wide, long) = (&mut self.0.v, self.0.w as i32, self.0.h as i32);
        let (a, b) = (steep * 0.04, steep * 0.04 * std::f32::consts::SQRT_2);
        // Down and up again: the highest of all slopes that reach a place.
        for back in [false, true] {
            for n in 0..h.len() {
                let k = if back { h.len() - 1 - n } else { n };
                let (i, j) = (k as i32 % wide, k as i32 / wide);
                let s = if back { 1 } else { -1 };
                let mut top = h[k];
                for (di, dj, d) in [(s, 0, a), (0, s, a), (s, s, b), (-s, s, b)] {
                    let (u, v) = (i + di, j + dj);
                    if u >= 0 && v >= 0 && u < wide && v < long { top = top.max(h[(v * wide + u) as usize] - d) }
                }
                h[k] = top;
            }
        }
        Hill(self.0.blur(4, 2).blur(1, 2))
    }
    /// Below the belly the cloth sinks down between the legs, and the two feet push it up again.
    pub fn feet(mut self) -> Hill {
        for k in 0..self.0.v.len() {
            let p = self.0.spot(k);
            let x = p.x.abs();
            let toes = (-((x - FEET.x) / 0.165).powi(2) - ((p.y - FEET.y) / 0.150).powi(2)).exp();
            let legs = 0.215 * smooth(1.05, 0.55, x) - 0.035 * smooth(0.12, 0.0, x);
            let h = &mut self.0.v[k];
            *h += (TOP + legs + 0.235 * toes - *h) * smooth(0.38, 0.66, p.y);
        }
        self
    }
    /// Two feet under it of somebody who sits in the bed.
    pub fn toes(mut self) -> Hill {
        for k in 0..self.0.v.len() {
            let p = self.0.spot(k);
            let d = Vec2::new((p.x.abs() - 0.27) / 0.21, (p.y - 0.80) / 0.20);
            self.0.v[k] = self.0.v[k].max(LOW + 0.15 * (-d.length_squared()).exp());
        }
        self
    }
    /// Its lower end is tucked in between mattress and foot board.
    pub fn tuck(mut self) -> Hill {
        for k in 0..self.0.v.len() {
            let z = self.0.spot(k).y;
            let h = &mut self.0.v[k];
            let over = ((z - FOOT) / 0.18 + 1.0).clamp(0.0, 1.0);
            *h = TOP + 0.02 + (*h - TOP - 0.02).max(0.0) * (1.0 - over * over).max(0.0).sqrt();
        }
        self
    }
    /// Raised to wherever `o` is higher; `k`: how far (0 not at all, 1 all the way).
    pub fn raised(mut self, o: &Hill, k: f32) -> Hill {
        for (a, b) in self.0.v.iter_mut().zip(&o.0.v) { *a += (b - *a).max(0.0) * k }
        self
    }
    /// Under a quilt that is `pull` of the way down to the foot of the bed the feet have less to lift.
    pub fn sunk(mut self, pull: f32) -> Hill {
        for h in &mut self.0.v { *h += (LOW - *h) * 0.62 * pull.max(0.0) }
        self
    }
    pub fn at(&self, x: f32, z: f32) -> f32 {
        self.0.at(x, z)
    }
}

/// Where a corner of the sheet lies on the cloth, in duck units: across (0 in the middle), and up from the foot.
pub fn cloth(i: usize, j: usize) -> Vec2 {
    let f = |k: usize| (k / CELL) as f32 + STEPS[k % CELL];
    Vec2::new(f(i) - ACROSS as f32 * 0.5, f(j)) * PATCH
}

/// Which row or column of corners a place is at, `v` patches from the first one.
fn step(v: f32, n: usize) -> f32 {
    let p = v.clamp(0.0, n as f32);
    let a = (p as usize).min(n - 1);
    let f = p - a as f32;
    let k = STEPS.iter().rposition(|s| *s <= f).unwrap_or(0);
    let next = STEPS.get(k + 1).copied().unwrap_or(1.0);
    (a * CELL + k) as f32 + (f - STEPS[k]) / (next - STEPS[k])
}

/// The line on the bed where the quilt ends below the chin; `u` across the cloth.
fn hem(u: f32) -> f32 {
    0.02 + 0.05 * (u / 0.6).powi(2).min(3.0) + 0.16 * (-u).clamp(-0.8, 0.5)
}
/// Where it ends when it lies folded at the foot of the bed.
const FOLDED: f32 = 0.60;

/// The smooth sheet, before puffs and folds: place and outward direction of every corner.
pub struct Sheet {
    pub pos: Vec<Vec3>,
    pub out: Vec<Vec3>,
    /// How firmly a beak holds its upper edge (at `HELD`), 0 to 1: there it is squeezed flat.
    held: f32,
}

/// Where a beak takes hold of the upper edge: the middle of that, so far across the cloth, and so much to either side.
pub const HELD: f32 = -0.36;
const GRIP: f32 = 0.15;

/// How far a place of the cloth is from the piece that is in a beak: `x` across the cloth, so far below its upper edge; in
/// parts of `wide` and `long`.
fn off(x: f32, far: f32, wide: f32, long: f32) -> f32 {
    Vec2::new(((x - HELD).abs() - GRIP).max(0.0) / wide, far.max(0.0) / long).length()
}

pub fn directions(pos: &[Vec3], cols: usize) -> Vec<Vec3> {
    let rows = pos.len() / cols;
    let mut o = Vec::with_capacity(pos.len());
    for j in 0..rows {
        for i in 0..cols {
            let a = pos[j * cols + (i + 1).min(cols - 1)] - pos[j * cols + i.saturating_sub(1)];
            let b = pos[(j + 1).min(rows - 1) * cols + i] - pos[j.saturating_sub(1) * cols + i];
            o.push(a.cross(b).normalize_or(Vec3::Y));
        }
    }
    o
}

impl Sheet {
    /// `pull`: 0 it is drawn up to the chin, 1 it lies in folds at the foot.
    pub fn over(hill: &Hill, pull: f32) -> Sheet {
        const FINE: usize = 60;
        let foot = FOOT + 0.01;
        let end = |u: f32| hem(u) + (FOLDED - hem(u) * 0.6) * pull;
        let high = |x: f32, z: f32| hill.at(x, z);
        // How far up the bed each row comes: the cloth is as long over the hills as it is flat.
        let ways = |end: f32| {
            let mut way = vec![0.0f32];
            let z = |k: usize| foot + (end - foot) * k as f32 / FINE as f32;
            for k in 1..=FINE {
                let (a, b) = (z(k - 1), z(k));
                let d = |x: f32| (Vec2::new(a, high(x, a)) - Vec2::new(b, high(x, b))).length();
                way.push(way[k - 1] + 0.5 * d(0.0) + 0.25 * (d(0.45) + d(-0.45)));
            }
            way
        };
        let way = ways(end(0.0));
        let whole = if pull > 0.0 { ways(end(0.0) - (FOLDED - hem(0.0) * 0.6) * pull)[FINE] } else { way[FINE] };
        let mut pos = vec![Vec3::ZERO; COLS * ROWS];
        let edge = HALF - 0.12;
        let r = 0.16;
        // What does not fit any more rises in three soft folds.
        const FOLDS: f32 = 3.0;
        let rise = 0.5 * ((whole / FOLDS).powi(2) - (way[FINE] / FOLDS).powi(2)).max(0.0).sqrt();
        for j in 0..ROWS {
            let v = cloth(0, j).y / LONG;
            let goal = v * way[FINE];
            let k = way.iter().position(|w| *w >= goal - 1e-5).unwrap_or(FINE).max(1);
            let f = (k as f32 - 1.0 + (goal - way[k - 1]) / (way[k] - way[k - 1]).max(1e-5)) / FINE as f32;
            let a = v * FOLDS * TAU;
            let calm = smooth(1.0, 0.86, v);
            let (up, over) = (rise * (0.5 - 0.5 * a.cos()) * calm, 0.30 * rise * a.sin() * calm);
            for side in [1.0f32, -1.0] {
                let (mut x, mut e, mut u) = (0.0f32, 0.0f32, 0.0f32);
                let mid = COLS / 2;
                for n in 0..=mid {
                    let i = if side > 0.0 { mid + n } else { mid - n };
                    let goal = cloth(i, j).x.abs();
                    let z = foot + (end(goal * side) - foot) * f;
                    let slope = |x: f32| (high((x + 0.02) * side, z) - high((x - 0.02) * side, z)) / 0.04;
                    while u < goal - 1e-6 {
                        let d = (goal - u).min(0.02);
                        u += d;
                        let steep = (1.0 + slope(x).powi(2)).sqrt();
                        let room = (edge - x) * steep;
                        x += d.min(room) / steep;
                        e += (d - room).max(0.0);
                    }
                    // Over the edge it goes on as it came, and bends down.
                    let a0 = if e > 0.0 { (-slope(edge)).max(0.0).atan() } else { 0.0 };
                    let top = high(x * side, z) + r * (1.0 - a0.cos());
                    let a = (a0 + e / r).min(FRAC_PI_2);
                    let down = (e - r * (FRAC_PI_2 - a0)).max(0.0);
                    // What hangs over the edge falls in soft flutes.
                    let flute = [(0.20f32, 1.0f32), (0.52, 0.75), (0.83, 1.0)].iter().map(|(c, k)| k * (-((z - c) / 0.085).powi(2)).exp()).sum::<f32>() - 0.35;
                    let sway = 0.05 * smooth(0.0, 0.25, down) + 0.03 * flute * smooth(0.0, 0.22, e);
                    let fall = 1.0 - smooth(0.0, 0.30, e) * 0.8;
                    pos[j * COLS + i] = Vec3::new((x + r * (a.sin() - a0.sin()) + sway) * side, top - r * (1.0 - a.cos()) - down + up * fall, z + over * fall);
                }
            }
        }
        let out = directions(&pos, COLS);
        Sheet { pos, out, held: 0.0 }
    }
    /// Somebody has its upper edge in its beak. `to`: where that is, so far to the side of the middle of the beak; `k`: how
    /// firmly. Around that the cloth hangs down like a tent.
    pub fn drawn(mut self, to: impl Fn(f32) -> Vec3, k: f32) -> Sheet {
        let ways: Vec<Vec3> = (0..COLS).map(|i| {
            let side = (cloth(i, 0).x - HELD).clamp(-GRIP, GRIP);
            to(side) - self.on(HELD + side, 0.0).0
        }).collect();
        for (n, p) in self.pos.iter_mut().enumerate() {
            let c = cloth(n % COLS, n / COLS);
            *p += ways[n % COLS] * (k * (0.29 - 1.7 * off(c.x, LONG - c.y, 0.34, 0.42).hypot(0.17)).exp())
        }
        Sheet { out: directions(&self.pos, COLS), held: k, ..self }
    }
    /// How thick the quilt still is at a place across the cloth, so far from its upper edge: 1 as it was stuffed. A beak
    /// squeezes it flat.
    fn thick(&self, x: f32, far: f32) -> f32 {
        if self.held <= 0.0 { return 1.0 }
        1.0 - 0.80 * self.held * (-off(x, far, 0.13, 0.24).powi(2)).exp()
    }
    /// A place on the sheet: across the cloth, and so far below its upper edge (above it, it goes on straight).
    pub fn on(&self, x: f32, far: f32) -> (Vec3, Vec3) {
        let col = step(x / PATCH.x + ACROSS as f32 * 0.5, ACROSS);
        let row = if far > 0.0 { step((LONG - far) / PATCH.y, ALONG) } else { (ROWS - 1) as f32 - far / (PATCH.y * (1.0 - STEPS[CELL - 1])) };
        let j = (row as usize).min(ROWS - 2);
        let i = (col as usize).min(COLS - 2);
        let (s, t) = (col - i as f32, row - j as f32);
        let k = j * COLS + i;
        let mix = |v: &[Vec3], t: f32| v[k].lerp(v[k + 1], s).lerp(v[k + COLS].lerp(v[k + COLS + 1], s), t);
        (mix(&self.pos, t), mix(&self.out, t.min(1.0)).normalize_or(Vec3::Y))
    }
    /// A place on the quilt with its turned-down head: `x` across the cloth, `far` from the fold; and its direction.
    pub fn over_cuff(&self, x: f32, far: f32) -> (Vec3, Vec3) {
        // How high the head stands above the sheet, so far below its fold: what lies on it follows that.
        const LAP: [(f32, f32); 13] = [
            (-0.40, -0.22), (-0.16, -0.02), (-0.08, 0.07), (-0.03, 0.125), (0.03, 0.155), (0.09, 0.172), (0.16, 0.176), (0.22, 0.170),
            (0.28, 0.158), (0.33, 0.142), (0.39, 0.118), (0.47, 0.098), (0.70, 0.09),
        ];
        let k = LAP.iter().rposition(|p| p.0 <= far).unwrap_or(0).min(LAP.len() - 2);
        let (a, b) = (LAP[k], LAP[k + 1]);
        let h = a.1 + (b.1 - a.1) * ((far - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let (p, out) = self.on(x, far);
        (p + out * h, out)
    }
}

/// How plump a spot of the cloth is: 0 on the seams, about 1 in the middle of a patch.
fn plump(c: Vec2) -> f32 {
    let q = Vec2::new(c.x / PATCH.x + ACROSS as f32 * 0.5, c.y / PATCH.y);
    let f = |v: f32| (PI * v).sin().abs();
    // No two patches were stuffed alike.
    let (a, b) = (q.x.floor().min(ACROSS as f32 - 1.0), q.y.floor().min(ALONG as f32 - 1.0));
    let more = noise(a * 3.7 + 1.3, b * 5.1 + 0.7);
    // Nor evenly: the down has gathered on one side.
    let lump = 1.0 + 0.22 * ((q.x - a) * 5.0 + b * 2.0).sin() * ((q.y - b) * 4.0 + a * 1.7).cos();
    (f(q.x) * f(q.y)).powf(0.42) * (0.62 + 0.72 * more) * lump
}

/// The folds, each drawn on the bed by hand (x and z): from, to, how it bows out, how wide, how high (below 0: a furrow).
/// Those at the sides end where the hanging cloth falls in flutes (see `Sheet::over`).
const FOLDS: [(Vec2, Vec2, f32, f32, f32); 9] = [
    (Vec2::new(-0.40, 0.10), Vec2::new(-1.02, 0.21), 0.03, 0.062, 0.070),
    (Vec2::new(-0.34, 0.47), Vec2::new(-1.02, 0.53), -0.03, 0.066, 0.078),
    (Vec2::new(-0.42, 0.72), Vec2::new(-1.02, 0.83), 0.02, 0.052, 0.050),
    (Vec2::new(0.42, 0.14), Vec2::new(1.02, 0.21), -0.03, 0.060, 0.060),
    (Vec2::new(0.36, 0.50), Vec2::new(1.02, 0.53), 0.03, 0.062, 0.066),
    (Vec2::new(0.44, 0.74), Vec2::new(1.02, 0.83), -0.02, 0.050, 0.044),
    // Between belly and feet; and between the feet.
    (Vec2::new(-0.80, 0.60), Vec2::new(0.78, 0.60), -0.05, 0.070, -0.050),
    (Vec2::new(0.02, 0.62), Vec2::new(0.0, 1.00), 0.0, 0.075, -0.050),
    // Where it was drawn up in a hurry.
    (Vec2::new(-0.16, 0.44), Vec2::new(0.26, 0.24), 0.05, 0.045, 0.030),
];

/// How far the folds lift a place of the bed.
fn fold(p: Vec2) -> f32 {
    FOLDS.iter().map(|&(a, b, bow, w, h)| {
        let d = b - a;
        let l = d.length();
        let d = d / l;
        let q = p - a;
        let t = q.dot(d) / l;
        if !(0.0..=1.0).contains(&t) { return 0.0 }
        let off = (d.perp_dot(q) - bow * 4.0 * t * (1.0 - t)) / w;
        let ends = smooth(0.0, 0.35, t) * smooth(1.0, 0.86, t);
        h * ends * ((-off * off).exp() - 0.42 * (-(off.abs() - 1.8).powi(2)).exp())
    }).sum()
}

/// The patchwork itself. Every patch has its own corners: the seams stay crisp. `calm`: how much of its folds is
/// smoothed out, while it is drawn up.
pub fn top(s: &Sheet, calm: f32) -> Thing {
    let mut grid = Vec::with_capacity(COLS * ROWS);
    let mut deep = Vec::with_capacity(COLS * ROWS);
    for j in 0..ROWS {
        for i in 0..COLS {
            let c = cloth(i, j);
            let k = j * COLS + i;
            let edge = (WIDE * 0.5 - c.x.abs()).min(0.05) / 0.05;
            let round = (1.0 - (1.0 - edge) * (1.0 - edge)).max(0.0).sqrt();
            let f = fold(Vec2::new(s.pos[k].x, s.pos[k].z)) * edge * (1.0 - calm);
            grid.push(s.pos[k] + s.out[k] * (((0.034 + 0.062 * plump(c)) * round + f) * s.thick(c.x, LONG - c.y)));
            // Light does not reach the bottom of a furrow, and falls full on the back of a fold.
            deep.push(1.0 + (f * 5.0).clamp(-0.30, 0.07));
        }
    }
    let (mut m, mut dye) = (Mesh::default(), Vec::new());
    for b in 0..ALONG {
        for a in 0..ACROSS {
            let kind = PATCHES[b][a] as f32;
            let base = m.pos.len() as u32;
            let k = |i: usize, j: usize| (b * CELL + j) * COLS + a * CELL + i;
            for j in 0..=CELL {
                for i in 0..=CELL {
                    let along = grid[k((i + 1).min(CELL), j)] - grid[k(i.saturating_sub(1), j)];
                    let up = grid[k(i, (j + 1).min(CELL))] - grid[k(i, j.saturating_sub(1))];
                    m.pos.push(grid[k(i, j)]);
                    m.nrm.push(along.cross(up).normalize_or(Vec3::Y));
                    let f = |k: usize| STEPS.get(k).copied().unwrap_or(1.0);
                    let (u, v) = (0.010 + 0.980 * f(i), 0.010 + 0.980 * f(j));
                    m.uv.push(Vec2::new((kind + u) / KINDS as f32, 1.0 - v));
                    let seam = i % CELL == 0 || j % CELL == 0;
                    dye.push(Vec3::splat(if seam { 0.72 } else { 0.95 } * deep[k(i, j)]));
                }
            }
            m.idx.extend(weave(CELL, CELL, false).iter().map(|k| k + base));
        }
    }
    m.col = vec![Vec3::ONE; m.pos.len()];
    Thing::new(m, dye).cloth(0.32)
}

/// The triangles of `top` with only six steps along a patch: enough for the usual size.
pub fn fewer() -> Vec<u32> {
    const KEEP: [u32; 7] = [0, 1, 3, 5, 7, 9, 10];
    const N: u32 = CELL as u32 + 1;
    let cell = weave(6, 6, false);
    (0..(ACROSS * ALONG) as u32).flat_map(|p| cell.iter().map(move |k| p * N * N + KEEP[*k as usize / 7] * N + KEEP[*k as usize % 7])).collect()
}

/// The binding along its two sides: a thick, soft edge.
pub fn binding(s: &Sheet) -> Thing {
    let mut m = Mesh::default();
    for i in [0, COLS - 1] {
        let line: Vec<Vec3> = (0..ROWS).step_by(2).map(|j| s.pos[j * COLS + i] + s.out[j * COLS + i] * 0.014).collect();
        m.append(&Mesh::tube(&line, &|_| 0.034, 7, &|_| Vec3::ONE));
    }
    let dye = vec![hex(0xF6E3C2); m.pos.len()];
    Thing::new(m, dye).cloth(0.3)
}

pub const LOOP: usize = 15;
/// The turned-down head of the quilt: how far from the fold, how high above the sheet; from the hem round the fold to
/// the sleeper's side.
const CUFF: [(f32, f32); LOOP] = [
    (0.340, 0.046), (0.364, 0.074), (0.360, 0.106), (0.334, 0.132), (0.284, 0.152), (0.220, 0.165), (0.155, 0.173),
    (0.090, 0.172), (0.030, 0.158), (-0.024, 0.130), (-0.054, 0.094), (-0.062, 0.052), (-0.044, 0.014), (0.0, -0.012), (0.06, -0.03),
];

/// Its lining is a picture of this size: across the bed, and once around the fold.
pub fn lining() -> Vec2 {
    Vec2::new(WIDE, CUFF.windows(2).map(|c| Vec2::from(c[0]).distance(c[1].into())).sum())
}

/// `press`: how deep something that lies on it sinks in, at (x across the cloth, far from the fold).
pub fn cuff(s: &Sheet, press: &dyn Fn(f32, f32) -> f32) -> Thing {
    let (mut pos, mut uv) = (Vec::new(), Vec::new());
    // Corners across: close together at both ends, which are rounded like the end of a sausage, and under the wing.
    let half = WIDE * 0.5;
    let mut across = vec![0.0f32, 0.006, 0.020, 0.042, 0.072, 0.115, 0.17, 0.24, 0.32, 0.40, 0.47];
    across.extend((0..=22).map(|k| 0.53 + 0.034 * k as f32));
    across.extend((1..=11).map(|k| 1.278 + 0.098 * k as f32));
    across.extend([half * 2.0 - 0.072, half * 2.0 - 0.042, half * 2.0 - 0.020, half * 2.0 - 0.006, half * 2.0]);
    let n = across.len();
    let mid = CUFF.iter().fold(Vec2::ZERO, |a, c| a + Vec2::from(*c)) / LOOP as f32;
    let (long, mut way) = (lining().y, 0.0);
    for (k, c) in CUFF.iter().enumerate() {
        if k > 0 { way += Vec2::from(*c).distance(CUFF[k - 1].into()) }
        for d in &across {
            let x = d - half;
            let edge = ((half - x.abs()) / 0.085).clamp(0.0, 1.0);
            let round = (1.0 - (1.0 - edge) * (1.0 - edge)).max(0.0).sqrt();
            let c = mid + (Vec2::from(*c) - mid) * round;
            let thick = s.thick(x, c.x);
            let c = c * Vec2::new(0.6 + 0.4 * s.thick(x, 0.0), thick);
            // Gathered a little: the hem runs in soft waves, no two of them alike.
            let wave = 0.5 + 0.5 * (x * 17.0 + 2.2 * (x * 2.3).sin()).sin();
            let far = c.x + 0.030 * wave * smooth(0.0, 0.3, c.x);
            let (p, out) = s.on(x, far);
            let soft = 0.024 * wave * smooth(0.02, 0.25, c.x) - 0.016 * noise(x * 6.0, way * 9.0);
            pos.push(p + out * (c.y + (soft * thick - press(x, far) * smooth(0.0, 0.08, c.y)) * round));
            uv.push(Vec2::new(x / WIDE + 0.5, 1.0 - way / long));
        }
    }
    let nrm = directions(&pos, n);
    let dye = vec![Vec3::splat(0.95); pos.len()];
    Thing::new(Mesh { col: vec![Vec3::ONE; pos.len()], pos, nrm, uv, idx: weave(n - 1, LOOP - 1, false) }, dye).cloth(0.38)
}
