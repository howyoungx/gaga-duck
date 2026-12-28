//! The skipping rope: the ways it goes, and how it looks. Its shape is told by points along it, from one end to the other.
use crate::canvas::Canvas;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Vec2, Vec3, Vec4};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

pub const N: usize = 49;
pub type Line = [Vec3; N];

/// Half as thick as it is.
pub const THICK: f32 = 0.036;

/// How it swings: how high its middle goes, how far to the front and back, how far the hands are ahead of it (radians).
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    pub high: f32,
    pub deep: f32,
    pub ahead: f32,
}

/// Swung by its ends. `a`: 0 at the feet, PI/2 behind, PI overhead, 3 PI/2 in front.
#[inline(never)]
pub fn swing(ends: [Vec3; 2], a: f32, how: Swing) -> Line {
    // On the ground a good piece of it lies flat.
    let flat = lerp(0.75, 0.5, smooth(0.5, 0.95, a.cos()));
    std::array::from_fn(|i| {
        let s = i as f32 / (N - 1) as f32;
        let w = (PI * s).sin().max(0.0).powf(flat);
        // The middle comes after the hands.
        let (sin, cos) = (a + how.ahead * (1.0 - w)).sin_cos();
        let b = ends[0].lerp(ends[1], s);
        let y = b.y + (0.5 * how.high * (1.0 - cos) + THICK - b.y) * w;
        Vec3::new(b.x, y.max(THICK), b.z + (-how.deep * sin - b.z) * w)
    })
}

/// Halfway from one line to another.
pub fn mix(a: &Line, b: &Line, t: f32) -> Line {
    std::array::from_fn(|i| a[i].lerp(b[i], t))
}

/// Nobody turns it: it hangs, flies, lies about.
#[derive(Clone)]
pub struct Loose {
    pub at: Line,
    was: Line,
    /// How long it is from each point to the next.
    pieces: [f32; N - 1],
}

const STEP: f32 = 1.0 / 240.0;

impl Loose {
    /// Goes on from where it is. `speed`: of all its points, units a second.
    pub fn new(at: Line, speed: &dyn Fn(usize) -> Vec3, length: f32) -> Self {
        // (The points are not equally far from each other. If they had to be, all at once, its ends would lash about.)
        let pieces = std::array::from_fn(|i| at[i].distance(at[i + 1]) * length / long(&at));
        Loose { at, was: std::array::from_fn(|i| at[i] - speed(i) * STEP), pieces }
    }
    /// `ends`: held there, or free. `solid` moves a point out of what it cannot go through.
    pub fn step(&mut self, dt: f32, ends: [Option<Vec3>; 2], solid: &dyn Fn(Vec3) -> Vec3) {
        let n = (dt / STEP).round().clamp(1.0, 40.0) as usize;
        let from = [self.at[0], self.at[N - 1]];
        for k in 1..=n {
            for i in 0..N {
                let v = (self.at[i] - self.was[i]) * 0.9945;
                self.was[i] = self.at[i];
                self.at[i] += v - Vec3::Y * (17.0 * STEP * STEP);
            }
            for _ in 0..7 {
                for (e, i) in [(0, 0), (1, N - 1)] {
                    if let Some(p) = ends[e] {
                        self.at[i] = from[e].lerp(p, k as f32 / n as f32);
                    }
                }
                for gap in [1, 2] {
                    for i in 0..N - gap {
                        let d = self.at[i + gap] - self.at[i];
                        let l = d.length().max(1e-5);
                        let all: f32 = self.pieces[i..i + gap].iter().sum();
                        // It cannot get longer, and does not bend sharply; its grips do not bend at all.
                        let least = if i < 2 || i > N - 5 { 0.985 } else { 0.90 };
                        let off = if gap == 1 { (l - all).max(0.0) } else { (l - least * all).min(0.0) * 0.5 };
                        let d = d * (0.5 * off / l);
                        self.at[i] += d;
                        self.at[i + gap] -= d;
                    }
                }
            }
            for i in 0..N {
                let p = solid(self.at[i]);
                self.at[i] = p;
                if p.y < THICK {
                    self.at[i].y = THICK;
                    self.was[i] = self.was[i].lerp(self.at[i], 0.12);
                    self.was[i].y = THICK;
                }
            }
        }
        for (e, i) in [(0, 0), (1, N - 1)] {
            if let Some(p) = ends[e] {
                self.at[i] = p;
            }
        }
    }
}

/// How it looks: 0 red with white bands, 1 golden; 0 to 1 all colours of the rainbow, which run along it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    pub gold: f32,
    pub rainbow: f32,
    pub run: f32,
    /// How long it is, if the loops at its beginning are drawn smaller than they are: the grip at its end keeps its size. 0: as long
    /// as it looks.
    pub long: f32,
}

/// Large as it is, it leaves the brightest colour of all to its beak.
pub const RED: u32 = 0xD45B4F;
/// Not quite white: the duck behind it is.
const CREAM: u32 = 0xFBE7C6;
const GOLD: u32 = 0xFFC83D;
const WOOD: u32 = 0xE9B878;
/// The rainbow, and from its last colour round again to the first: soft ones, so that none is stronger than its beak.
const BOW: [u32; 7] = [0xE8776B, 0xF0A05C, 0xF4DA62, 0x78D088, 0x55ABEC, 0xA08EEE, 0xF29BB8];

impl Look {
    fn colour(&self, s: f32, band: bool) -> Vec3 {
        let at = (s * 1.6 - self.run).rem_euclid(1.0) * BOW.len() as f32;
        let bow = |k: usize| hex(BOW[(at as usize + k) % BOW.len()]);
        if band { hex(CREAM) } else { hex(RED).lerp(hex(GOLD), self.gold).lerp(bow(0).lerp(bow(1), at.fract()), self.rainbow) }
    }
    /// Seen as a streak.
    pub fn blurred(&self) -> u32 {
        let c = |v: f32| (crate::raster::encode(v) * 255.0) as u32;
        // A strong blue or green would lie like dirt on a white face.
        let v = self.colour(0.5, false).lerp(hex(CREAM), 0.25 + 0.40 * self.rainbow);
        c(v.x) << 16 | c(v.y) << 8 | c(v.z)
    }
}

/// Between the points, along a soft curve; and which way it goes there.
pub fn along(line: &Line, s: f32) -> [Vec3; 2] {
    let x = s.clamp(0.0, 1.0) * (N - 1) as f32;
    let i = (x as usize).min(N - 2);
    let t = x - i as f32;
    let p = |k: isize| line[(i as isize + k).clamp(0, N as isize - 1) as usize];
    let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
    let (u, v, w) = (c - a, a * 2.0 - b * 5.0 + c * 4.0 - d, (b - c) * 3.0 + d - a);
    [b + (u + (v + w * t) * t) * (0.5 * t), u + (v * 2.0 + w * (3.0 * t)) * t]
}

/// Its skin is made of rings of corners, always the same ones: a frame only puts them in their places.
const SIDES: usize = 8;
/// Along a wooden grip: how far, and how fat it is there.
const GRIP: [(f32, f32); 4] = [(0.0, 0.7), (0.12, 1.0), (0.9, 0.92), (1.0, 0.6)];
/// Along a red piece with a white band in its middle: how far, and is it white? The colours meet sharply, so there are
/// two rings in one place.
const PIECE: [(f32, bool); 8] = [(0.0, false), (0.17, false), (0.35, false), (0.35, true), (0.5, true), (0.65, true), (0.65, false), (0.83, false)];
const PIECES: usize = 9;
/// How far along it the rings of its skin are between the grips, 0 to 1, and which are white. Wound round something it is a
/// very long one, and there they are as close to each other as ever; closer still where it is bent into loops, or one would see
/// corners.
fn rings(line: &Line) -> impl Iterator<Item = (f32, bool)> {
    let bent: f32 = line.windows(3).map(|w| (w[1] - w[0]).angle_between(w[2] - w[1])).sum();
    let fine = (long(line).max(0.9 * bent) / 9.0).ceil() as usize;
    (0..=PIECES * PIECE.len() * fine).map(move |k| {
        let (at, part) = (k / fine, (k % fine) as f32 / fine as f32);
        let (q, white) = PIECE[at % PIECE.len()];
        let next = PIECE.get(at % PIECE.len() + 1).map_or(1.0, |p| p.0);
        (((at / PIECE.len()) as f32 + lerp(q, next, part)) / PIECES as f32, white)
    })
}
pub fn long(line: &Line) -> f32 {
    line.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>().max(0.5)
}
/// The middles of all those rings.
#[cfg(test)]
pub fn spine(line: &Line) -> Vec<Vec3> {
    rings(line).map(|(s, _)| along(line, s)[0]).collect()
}

/// Puts it into the picture. Never thinner than four pixels: it has to be seen on any desktop.
pub fn draw(line: &Line, look: &Look, rig: &mut Rig, cam: &Cam) {
    thread_local!(static SKIN: RefCell<Mesh> = RefCell::new(Mesh::default()));
    let thick = THICK.max(2.0 / cam.unit);
    let length = long(line);
    let [grip, last] = [length, length.max(look.long)].map(|l| (0.20 / l).min(0.1));
    let (fat, wood) = ((thick * 1.55).max(0.05), hex(WOOD));
    let round: [Vec2; SIDES] = std::array::from_fn(|k| (k as f32 / SIDES as f32 * TAU).sin_cos().into());
    SKIN.with_borrow_mut(|m| {
        m.pos.clear();
        m.nrm.clear();
        m.col.clear();
        let mut side = Vec3::Z;
        let mut ring = |s: f32, r: f32, c: Vec3| {
            let [p, to] = along(line, s);
            let to = to.normalize_or(Vec3::X);
            side = (side - to * side.dot(to)).try_normalize().unwrap_or_else(|| to.any_orthonormal_vector());
            let up = to.cross(side);
            for q in round {
                let d = side * q.y + up * q.x;
                m.pos.push(p + d * r);
                m.nrm.push(d);
                m.col.push(c);
            }
        };
        for (s, r) in GRIP {
            ring(grip * s, fat * r, wood);
        }
        for (s, white) in rings(line) {
            let s = lerp(grip, 1.0 - last, s);
            ring(s, thick, look.colour(s, white));
        }
        for (s, r) in GRIP.iter().rev() {
            ring(1.0 - last * s, fat * r, wood);
        }
        // (Always two triangles for a corner, but for two of them.)
        if m.idx.len() != 6 * (m.pos.len() - 2) {
            m.idx.clear();
            let (n, last) = (SIDES as u32, (m.pos.len() - SIDES) as u32);
            for i in (0..last).step_by(SIDES) {
                for (a, b) in (0..n).map(|k| (i + k, i + (k + 1) % n)) {
                    m.idx.extend([a, b, b + n, a, b + n, a + n]);
                }
            }
            m.idx.extend((1..n - 1).flat_map(|k| [0, k + 1, k, last, last + k, last + k + 1]));
        }
        rig.add(m, &Affine3A::IDENTITY, Paint::SATIN, cam);
    });
}

/// The streak it leaves in the eye when it is fast: from where it was to where it is, only the parts in front of the
/// duck or only those behind it.
pub fn streak(c: &mut Canvas, cam: &Cam, lines: &[Line], rgb: u32, alpha: f32, front: bool) {
    let n = lines.len();
    for k in 1..n {
        let (a, b) = (alpha * (k - 1) as f32 / (n - 1) as f32, alpha * k as f32 / (n - 1) as f32);
        for i in 1..N {
            let q = [lines[k - 1][i - 1], lines[k - 1][i], lines[k][i], lines[k][i - 1]];
            if ((q[0].z + q[1].z + q[2].z + q[3].z) > 0.0) != front {
                continue;
            }
            let p = q.map(|p| cam.at(p));
            blade(c, [p[0], p[1], p[2]], [a, a, b], rgb);
            blade(c, [p[0], p[2], p[3]], [a, b, b], rgb);
        }
    }
}

/// A flat triangle, as thin air: every corner has its own opacity.
fn blade(c: &mut Canvas, p: [Vec2; 3], a: [f32; 3], rgb: u32) {
    let area = (p[1] - p[0]).perp_dot(p[2] - p[0]);
    if area.abs() < 0.01 {
        return;
    }
    // How much each corner has to say at a place: x times the first, y times the second, and the third.
    let w = [0, 1, 2].map(|k| {
        let (q, d) = (p[(k + 1) % 3], (p[(k + 2) % 3] - p[(k + 1) % 3]) / area);
        Vec3::new(-d.y, d.x, q.x * d.y - q.y * d.x)
    });
    let dark = w[0] * a[0] + w[1] * a[1] + w[2] * a[2];
    let (lo, hi) = (p[0].y.min(p[1].y).min(p[2].y), p[0].y.max(p[1].y).max(p[2].y));
    for row in (lo - 0.5).ceil().max(0.0) as usize..((hi - 0.5).ceil().max(0.0) as usize).min(c.h) {
        let y = row as f32 + 0.5;
        // From where to where none of them is below zero.
        let (mut from, mut to) = (0.0f32, c.w as f32);
        for w in &w {
            let at = -(w.y * y + w.z) / w.x;
            if w.x > 0.0 { from = from.max(at) } else if w.x < 0.0 { to = to.min(at) }
        }
        for x in (from - 0.5).ceil().max(0.0) as usize..(to - 0.5).ceil().max(0.0) as usize {
            c.blend(x, row, rgb, dark.dot(Vec3::new(x as f32 + 0.5, y, 1.0)));
        }
    }
}

/// Its shadow on the ground, straight below it: a fine line where it lies, wide and pale where it is high, and from
/// about the height of the duck's belly on there is none. It fades out at both ends.
pub fn shadow(c: &mut Canvas, cam: &Cam, line: &Line, alpha: f32) {
    let [left, right] = [f32::min, f32::max].map(|f| line.iter().map(|p| p.x).fold(line[0].x, f));
    // Where it is in the picture, half how wide, and how dark.
    let spot = |i: usize| {
        let (p, end) = (line[i], (line[i].x - left).min(right - line[i].x) / (right - left).max(0.1));
        let at = cam.at(Vec3::new(p.x, 0.0, p.z));
        Vec4::new(at.x, at.y, ((0.05 + 0.13 * p.y) * cam.unit).max(2.5), alpha * smooth(0.0, 0.10, end) * smooth(1.1, 0.0, p.y).powi(2))
    };
    for i in 1..N {
        let (mut a, mut b) = (spot(i - 1), spot(i));
        if a.x > b.x {
            std::mem::swap(&mut a, &mut b);
        }
        // Column by column: so there is neither a gap nor a dark spot where two pieces meet.
        for x in (a.x - 0.5).ceil().max(0.0) as usize..((b.x - 0.5).ceil().max(0.0) as usize).min(c.w) {
            let [_, mid, wide, dark] = a.lerp(b, (x as f32 + 0.5 - a.x) / (b.x - a.x)).to_array();
            if dark < 0.005 {
                continue;
            }
            for y in (mid - wide).max(0.0) as usize..((mid + wide + 1.0).max(0.0) as usize).min(c.h) {
                let d = (y as f32 + 0.5 - mid) / wide;
                c.blend(x, y, 0x3A2A1E, dark * (1.0 - d * d).max(0.0).powi(2));
            }
        }
    }
}

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// "gold" and "rainbow" show what good players get to see, "loose" how it falls.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let look = Look { gold: (with == "gold") as u8 as f32, rainbow: (with == "rainbow") as u8 as f32, ..Look::default() };
    let loose = with == "loose";
    Box::new(move |rig, cam, t| {
        let how = Swing { high: 2.42, deep: 1.01, ahead: 0.35 };
        let ends = |a: f32| [-1.0f32, 1.0].map(|s| Vec3::new(s * 1.95, 0.62 - 0.12 * (a + 0.45).cos(), -0.12 * (a + 0.45).sin()));
        let line = if loose {
            let mut l = Loose::new(swing(ends(PI), PI, how), &|_| Vec3::ZERO, 5.2);
            for _ in 0..(t.fract() * 60.0) as usize {
                l.step(1.0 / 60.0, [Some(ends(PI)[0]), None], &|p| p);
            }
            l.at
        } else {
            swing(ends(t * TAU / 1.6), t * TAU / 1.6, how)
        };
        draw(&line, &Look { run: t * 0.4, ..look }, rig, cam);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::TILT;
    use crate::soft::Soft;

    /// How far a colour is from grey, and which way (radians), as eyes see it (OKLCH).
    fn strong(rgb: [u8; 3]) -> (f32, f32) {
        let [r, g, b] = rgb.map(|v| hex(v as u32).z);
        let l = (0.412_221_47 * r + 0.536_332_5 * g + 0.051_445_995 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
        let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
        let (a, b) = (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s);
        (a.hypot(b), b.atan2(a).rem_euclid(TAU))
    }

    #[test]
    fn the_rainbow_has_all_colours_and_none_is_stronger_than_its_beak() {
        let line = swing([Vec3::new(-0.8, 0.6, 0.0), Vec3::new(0.8, 0.6, 0.0)], PI, Swing { high: 2.0, deep: 1.0, ahead: 0.3 });
        let (cam, w, h) = (Cam::new(268.0, 600.0, 268.0, TILT), 536, 640);
        let (mut rig, pose) = (Rig::new(), Pose::default());
        let (mut most, mut ways) = (0.0f32, [0usize; 6]);
        // As it runs along the rope, and while it comes and goes.
        for (run, gold, rainbow) in [(0.0, 1.0, 1.0), (0.3, 1.0, 1.0), (0.6, 1.0, 1.0), (0.1, 1.0, 0.7), (0.5, 0.6, 0.4), (0.8, 0.3, 0.2)] {
            rig.bend(&pose, &Soft::default(), &cam);
            draw(&line, &Look { gold, rainbow, run, long: 0.0 }, &mut rig, &cam);
            let mut px = vec![[0; 4]; w * h];
            rig.draw(&mut Raster::new(w, h), &mut px, &pose, false, cam.unit);
            for [r, g, b, _] in px.into_iter().filter(|c| c[3] > 250) {
                let (much, way) = strong([r, g, b]);
                most = most.max(much);
                if rainbow == 1.0 && much > 0.07 {
                    ways[(way / TAU * 6.0) as usize % 6] += 1;
                }
            }
        }
        println!("{most:.3} at most; {ways:?}");
        assert!(most <= 0.17, "its strongest colour is {most:.3} away from grey");
        let all: usize = ways.iter().sum();
        assert!(all > 10_000 && ways.iter().all(|&n| n > all / 50), "a rainbow goes all the way round: {ways:?}");
    }

    #[test]
    fn it_passes_under_the_feet_and_over_the_head() {
        let how = Swing { high: 2.42, deep: 1.01, ahead: 0.35 };
        let ends = [Vec3::new(-1.95, 0.62, 0.0), Vec3::new(1.95, 0.62, 0.0)];
        let mid = |a: f32| swing(ends, a, how)[N / 2];
        assert!(mid(0.0).y < 0.05 && mid(PI).y > 2.4);
        assert!(mid(0.5 * PI).z < -1.0 && mid(1.5 * PI).z > 1.0);
        for k in 0..64 {
            assert!(swing(ends, k as f32 * 0.1, how).iter().all(|p| p.y >= THICK - 1e-6));
        }
    }

    #[test]
    fn a_loose_rope_stays_whole_and_comes_to_rest() {
        let start: Line = std::array::from_fn(|i| Vec3::new(i as f32 * 0.09 - 2.2, 2.0, 0.0));
        let mut l = Loose::new(start, &|i| Vec3::new(3.0, i as f32 * 0.1, 1.0), 4.6);
        for k in 0..240 {
            l.step([1.0 / 60.0, 0.09, 0.004][k % 3], [None, (k < 100).then_some(Vec3::new(2.0, 0.6, 0.0))], &|p| p);
            let far = l.at.windows(2).map(|w| w[0].distance(w[1])).fold(0.0, f32::max);
            assert!(far < 0.20 && l.at.iter().all(|p| p.is_finite() && p.y > 0.0), "step {k}: a piece is {far} long");
        }
        let before = l.at;
        l.step(0.016, [None, None], &|p| p);
        assert!(l.at.iter().zip(&before).all(|(a, b)| a.distance(*b) < 0.02 && a.y < 0.2));
    }
}
