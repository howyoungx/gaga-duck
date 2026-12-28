//! A small clump of reeds with two bulrushes. Every blade bends for itself: that is what makes them rustle.
//!
//! The thin line around them is a part of each blade, its outermost band. So it costs hardly anything, while a line of its
//! own would be one more thing with two edges beside every one of forty blades. The band drops far behind: where there is
//! another blade behind this one, nothing is seen of it, and the whole clump has one line around it.
use super::clay::{rows, Shine};
use crate::light;
use crate::mesh::Mesh;
use crate::props::line::{ink, DEEP, LIT};
use crate::raster::hex;
use crate::rig::{Cam, Paint, Part, Rig};
use crate::util::{bump, lerp, smooth, Rng};
use glam::{Affine3A, Mat3, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;

/// Blades that are painted alike. They are always in motion, so they are one mesh, and every corner knows its row.
#[derive(Default)]
struct Sheaf {
    rest: Mesh,
    of: Vec<u16>,
    /// The outer corners of the line, and how many times as wide as the pen it is there. At rest they lie on the edge of
    /// their blade, and face away from it.
    rim: Vec<(u32, f32)>,
    now: RefCell<Mesh>,
}

#[derive(Default)]
pub struct Reeds {
    /// For every row of corners: how far it leans (radians) when the clump sways by one, and when it is parted; and how far
    /// its foot steps aside then.
    give: Vec<Vec3>,
    /// Its middle, at rest; and the number of the plant it is a part of.
    mids: Vec<(Vec3, u16)>,
    sheaves: Vec<Sheaf>,
    /// How much light gets to them.
    light: Vec3,
    /// How far behind its blade the line falls (duck units): behind the last blade of the clump.
    deep: f32,
    /// So close before somebody a plant already gives way to him, and goes behind him.
    near: f32,
}

/// How a blade is cut: how high its middle is above its edges, at most, and how far those look aside (radians); and how
/// dark the line around it is.
#[derive(Clone, Copy)]
struct Cut {
    across: &'static [f32],
    high: f32,
    aside: f32,
    line: f32,
}
/// A leaf with a soft ridge; a thin stalk; the head of a bulrush. Nobody ever sees the back of any.
const FLAT: Cut = Cut { across: &[-1.0, 0.0, 1.0], high: 0.012, aside: 0.64, line: 1.0 };
const THIN: Cut = Cut { aside: 1.2, high: 1.0, ..FLAT };
const FAT: Cut = Cut { across: &[-1.0, -0.5, 0.0, 0.5, 1.0], high: 1.0, aside: 1.15, line: 0.4 };
/// The line has the colour of the blade at its inner side, and at its outer one goes so many times as far as its own: then
/// it is that where one looks at it, and its inner side is as soft as any other edge.
const OVER: f32 = 1.35;

/// How it stands: from its foot (0) to its tip (1); where the whole plant comes out of the ground, and how high it is, that
/// bends the more the higher up; how easily it bends; and, from 0 to 1, how it differs from others.
struct Stem<'a> {
    way: &'a dyn Fn(f32) -> Vec3,
    foot: f32,
    high: f32,
    soft: f32,
    late: f32,
}

/// Dark at the foot, light at the tip.
const TONES: [(u32, u32); 4] = [(0x7FA65C, 0xB9CC7A), (0x93B566, 0xD3D78C), (0x6E9A5E, 0xA6C178), (0xA2BC6C, 0xE0DC96)];

/// How far towards us somebody reaches who stands in the reeds: a net of places over all of him, so far apart.
pub struct Guest {
    from: Vec2,
    front: [[f32; NET]; NET],
}
const NET: usize = 40;
const MESH: f32 = 0.08;
/// A plant that he touches goes so far back that all of it is behind him.
const AWAY: f32 = 1.8;

impl Guest {
    /// The duck as it is bent now, as far as it is where reeds stand on the ground at `at`.
    pub fn duck(rig: &Rig, at: Vec3, cam: &Cam) -> Self {
        let from = at.truncate() - Vec2::new(0.5 * NET as f32 * MESH, 0.4);
        let mut front = [[f32::MIN; NET]; NET];
        for p in rig.now(Part::Skin, cam) {
            // Each of its corners is the top of a small round hill: so nothing jumps when they move.
            let q = (p.truncate() - from) / MESH;
            for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let at = q.floor() + Vec2::new(x, y);
                if at.min_element() < 0.0 {
                    continue;
                }
                if let Some(f) = front.get_mut(at.y as usize).and_then(|r| r.get_mut(at.x as usize)) {
                    *f = f.max(p.z - 0.05 * q.distance_squared(at));
                }
            }
        }
        Guest { from, front }
    }
    /// Is this spot behind his front?
    fn hides(&self, p: Vec3) -> bool {
        let i = ((p.truncate() - self.from) / MESH).floor();
        if i.min_element() < 0.0 || i.max_element() >= NET as f32 - 1.0 {
            return false;
        }
        let (x, y) = (i.x as usize, i.y as usize);
        self.front[y..y + 2].iter().flat_map(|row| &row[x..x + 2]).any(|front| *front > p.z)
    }
}

impl Reeds {
    /// Those in front: neighbours are painted by turns, so that their edges stay clean.
    pub fn front() -> Self {
        let mut r = Rng::new(8);
        let mut all = Reeds { sheaves: (0..3).map(|_| Sheaf::default()).collect(), light: Vec3::ONE, deep: DEEP, near: 0.11, ..Reeds::default() };
        // From the back to the front, the tall ones behind; dense in the middle, where somebody may hide.
        const X: [f32; 13] = [-0.38, 0.16, 0.45, -0.10, -0.52, 0.31, 0.03, -0.26, 0.52, 0.19, -0.41, -0.07, 0.37];
        for (i, x) in X.into_iter().enumerate() {
            let depth = i as f32 / (X.len() - 1) as f32;
            all.tall(i % 2, &mut r, x, lerp(-0.26, 0.28, depth), lerp(2.12, 0.92, depth), 1.0, TONES[i % 4]);
        }
        // Young ones at the foot hide where the others come out of the ground.
        for (i, x) in [-0.50f32, -0.33, -0.15, 0.0, 0.17, 0.33, 0.49].into_iter().enumerate() {
            let high = [0.30, 0.44, 0.33, 0.40, 0.30, 0.46, 0.32][i];
            let way = |t: f32| Vec3::new(x + (x * 0.4 + if i % 2 == 0 { -0.07 } else { 0.06 }) * t * t, high * t - 0.01, 0.33 - 0.10 * (x * 2.0).powi(2));
            let wide = |t: f32| 0.036 * lerp(0.75, 1.0, smooth(0.0, 0.3, t)) * lerp(1.0, 0.42, t * t * t);
            all.grow(i % 2, &Stem { way: &way, foot: x, high, soft: 0.8, late: 0.5 }, 0.2, &rows(8, 3, [0.07, 0.05], &wide), FLAT, &|t| hex(0x7FA65C).lerp(hex(0xC6D488), t) * lerp(0.75, 1.0, t));
        }
        for (x, z, high, lean) in [(-0.17, -0.10, 2.02, -0.16), (0.20, 0.0, 1.70, 0.17)] {
            all.bulrush(2, x, z, high, lean, 1.0);
        }
        all.ready()
    }
    /// Those behind, that are hardly seen: fewer and broader ones, in their shade.
    #[inline(never)]
    pub fn back(seed: u64) -> Self {
        let mut r = Rng::new(seed);
        let mut all = Reeds { sheaves: vec![Sheaf::default()], light: Vec3::new(0.86, 0.90, 0.92), deep: 0.6, near: 0.95, ..Reeds::default() };
        for i in 0..7 {
            let x = ((i as f32 * 0.618 + 0.1).fract() - 0.5) * 1.04;
            let depth = i as f32 / 6.0;
            all.tall(0, &mut r, x, lerp(-0.2, 0.2, depth), lerp(2.12, 1.25, depth), 1.15, TONES[i % 4]);
        }
        let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
        all.bulrush(0, -0.17 * side, -0.05, 1.98, -0.14 * side, 0.92);
        all.ready()
    }
    fn ready(mut self) -> Self {
        for s in &mut self.sheaves {
            s.now = RefCell::new(s.rest.clone());
        }
        self
    }

    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, sway: f32, open: f32, guest: Option<&Guest>, cam: &Cam) {
        // Bent like a rod that is held at its foot: the tip goes furthest, and comes down as it goes aside.
        let turns: Vec<Vec3> = self.give.iter().map(|g| {
            let (sin, cos) = (sway * g.x + open * g.y).sin_cos();
            Vec3::new(sin, cos, open * g.z)
        }).collect();
        let bent = |p: Vec3, t: Vec3| Vec3::new(p.x + t.z + p.y * t.x, p.y * t.y, p.z);
        // A plant that somebody touches goes behind him as a whole: else it would be cut off where it goes into him, and its
        // tip would come out of him somewhere else. And all at once: whatever moves is painted anew, so nothing here must
        // follow his every breath.
        let mut gives = vec![0.0; self.mids.len()];
        if let Some(who) = guest {
            let touches = |(mid, t): (&(Vec3, u16), &Vec3)| who.hides(place.transform_point3(bent(mid.0, *t)) - Vec3::Z * self.near);
            let mut from = 0;
            for plant in self.mids.chunk_by(|a, b| a.1 == b.1) {
                let to = from + plant.len();
                if plant.iter().zip(&turns[from..to]).any(touches) {
                    gives[from..to].fill(AWAY);
                }
                from = to;
            }
        }
        let (back, pen) = (place.inverse(), light::pen(cam.unit));
        let lit = Mat3::from(place.matrix3).transpose() * LIT;
        for s in &self.sheaves {
            let mut now = s.now.borrow_mut();
            for (i, of) in s.of.iter().enumerate() {
                let (n, t, by) = (s.rest.nrm[i], turns[*of as usize], gives[*of as usize]);
                now.pos[i] = bent(s.rest.pos[i], t);
                if by > 0.0 {
                    // Further away, but seen at the same spot.
                    let [x, y, near, _] = cam.see(place.transform_point3(now.pos[i]));
                    now.pos[i] = back.transform_point3(cam.place(Vec2::new(x, y), near - by));
                }
                now.nrm[i] = Vec3::new(n.x * t.y + n.y * t.x, n.y * t.y - n.x * t.x, n.z);
            }
            for &(i, wide) in &s.rim {
                let i = i as usize;
                let (edge, out) = (now.pos[i], now.nrm[i]);
                let [at, to] = [edge, edge + out * 0.01].map(|p| cam.see(place.transform_point3(p)));
                let at = (Vec2::new(at[0], at[1]), at[2]);
                let out = (Vec2::new(to[0], to[1]) - at.0).normalize_or_zero();
                now.pos[i] = back.transform_point3(cam.place(at.0 + out * (0.8 + pen * wide), at.1 - self.deep));
                now.nrm[i] = lit;
            }
            Shine::NONE.add(rig, &now, place, Paint::GENTLE, cam);
        }
    }

    /// One more, in one of the sheaves, its face turned aside by `turn`.
    fn grow(&mut self, sheaf: usize, stem: &Stem, turn: f32, rows: &[(f32, f32)], cut: Cut, colour: &dyn Fn(f32) -> Vec3) {
        let Sheaf { rest: m, of, rim, .. } = &mut self.sheaves[sheaf];
        let (first, last, n) = (self.give.len(), rows.len() - 1, cut.across.len() as u32 + 2);
        let plant = self.mids.last().map_or(0, |m| m.1 + 1);
        // Those in the middle have to go the furthest: who looks out there shows both cheeks.
        let (side, mid) = (if stem.foot < 0.0 { -1.0 } else { 1.0 }, (1.0 - stem.foot.abs() / 0.45).max(0.0));
        // Its middle, which way is along it, which way is right, and out of its broad side.
        let axes: Vec<[Vec3; 4]> = rows.iter().map(|&(t, _)| {
            let along = ((stem.way)((t + 0.02).min(1.0)) - (stem.way)((t - 0.02).max(0.0))).normalize_or(Vec3::Y);
            let (s, c) = (turn * (1.0 - 0.5 * t)).sin_cos();
            let aside = along.cross(Vec3::new(s, 0.1, c)).normalize_or(Vec3::X);
            [(stem.way)(t), along, aside, aside.cross(along)]
        }).collect();
        let edge = |j: usize, k: f32| axes[j][0] + axes[j][2] * (rows[j].1 * k);
        for (j, (&(t, w), &[at, along, aside, out])) in rows.iter().zip(&axes).enumerate() {
            let (before, after) = (j.saturating_sub(1), (j + 1).min(last));
            // A pale vein in the middle, shade between the stalks.
            let tone = |k: f32| colour(t) * self.light * lerp(1.08, 0.88, k * k);
            // Where something round ends, it looks up or down as well. (Not at the ground: light from below is red.)
            let long = axes[before][0].distance(axes[after][0]).max(1e-4);
            let ends = if cut.high > w && at.y > 0.1 { along * ((rows[before].1 - rows[after].1) / long).clamp(-2.0, 2.0) } else { Vec3::ZERO };
            let line = |k: f32, m: &mut Mesh| {
                // Away from the edge there. At either end, that of the other side goes on where this one stops.
                let from = if j == 0 { edge(1, -k) } else { edge(before, k) };
                let to = if j == last { edge(last - 1, -k) } else { edge(after, k) };
                let away = (to - from).cross(out).normalize_or(aside) * k;
                let (tint, wide) = ink(Vec2::new(away.x, -away.y), colour(0.7) * cut.line);
                // It is lost in the green where the blade comes out of the ground.
                let tint = tone(1.0).lerp(tint, smooth(0.08, 0.30, at.y));
                m.pos.push(edge(j, k));
                m.nrm.push(away);
                m.col.push((tone(1.0) + (tint - tone(1.0)) * OVER).max(Vec3::ZERO));
                (m.pos.len() as u32 - 1, wide)
            };
            // From left to right: the line, the blade, the line.
            rim.push(line(-1.0, m));
            for k in cut.across {
                let (x, z) = (k * FRAC_PI_2).sin_cos();
                let (lean, face) = (k * cut.aside).sin_cos();
                m.pos.push(at + aside * (w * x) + out * (cut.high.min(w) * z));
                m.nrm.push((out * face + aside * lean + ends).normalize());
                m.col.push(tone(*k));
            }
            rim.push(line(1.0, m));
            of.extend(std::iter::repeat_n((first + j) as u16, n as usize));
            if j > 0 {
                let row = m.pos.len() as u32 - n;
                for i in 0..n - 1 {
                    let (a, b) = (row - n + i, row + i);
                    // At both ends the blade itself is but one place.
                    let blade = i > 0 && i < n - 2;
                    if j > 1 || !blade {
                        m.idx.extend([a, a + 1, b + 1]);
                    }
                    if j < last || !blade {
                        m.idx.extend([a, b + 1, b]);
                    }
                }
            }
            self.mids.push((at, plant));
            let k = 0.75 * (at.y / stem.high).clamp(0.0, 1.0);
            self.give.push(Vec3::new(k * stem.soft * lerp(1.0, 0.86, stem.late), k * side * lerp(0.62, 0.78, stem.late) * (1.0 + 0.35 * mid), (0.10 + 0.14 * mid) * side));
        }
    }

    /// A long one that droops. `wide`: broader than others by that.
    fn tall(&mut self, sheaf: usize, r: &mut Rng, x: f32, z: f32, high: f32, wide: f32, (dark, light): (u32, u32)) {
        let x = x + r.range(-0.03, 0.03);
        let high = high * r.range(0.86, 1.08) * (1.0 - 0.18 * (x / 0.5).powi(2));
        let lean = x * 0.50 + r.range(-0.12, 0.12);
        let droop = r.range(0.10, 0.34) * if r.chance(0.8) { x.signum() } else { -x.signum() };
        let way = |t: f32| Vec3::new(x + lean * t + droop * t * t * t, high * (t - 0.10 * t.powi(4)), z + 0.10 * t * t);
        let turn = r.range(-0.7, 0.7);
        let half = wide * r.range(0.050, 0.068);
        // It is slim at its foot, and at its tip still as broad as a finger.
        let body = |t: f32| half * lerp(0.55, 1.0, smooth(0.0, 0.3, t)) * lerp(1.0, 0.24, t.powi(3));
        let ends = [0.030, half * 0.42].map(|v| v / high);
        // Shorter steps where it droops. (Many of them: where a clump is parted no blade shows a corner. They cost nothing,
        // for a long triangle that lies aslant has a large box around it, and that is what one pays for.)
        let n = if self.sheaves.len() > 1 { 18 } else { 12 };
        let rows: Vec<_> = rows(n, 3, ends, &|_| 1.0).into_iter().map(|(t, k)| {
            let part = (t - ends[0]) / (1.0 - ends[0] - ends[1]);
            let t = if k < 1.0 { t } else { lerp(ends[0], 1.0 - ends[1], 1.0 - (1.0 - part).max(0.0).powf(1.25)) };
            (t, body(t) * k)
        }).collect();
        let stem = Stem { way: &way, foot: x, high, soft: r.range(0.85, 1.2), late: r.range(0.0, 1.0) };
        self.grow(sheaf, &stem, turn, &rows, FLAT, &|t| hex(dark).lerp(hex(light), smooth(0.1, 1.0, t)) * lerp(0.58, 1.0, smooth(0.0, 0.35, t)));
    }

    fn bulrush(&mut self, sheaf: usize, x: f32, z: f32, high: f32, lean: f32, light: f32) {
        let way = |t: f32| Vec3::new(x + lean * t * t, high * t, z);
        let stem = |way| Stem { way, foot: x, high, soft: 0.55, late: 0.3 };
        let (thin, first) = (|t: f32| lerp(0.024, 0.014, t), self.mids.len());
        // In short steps: where a clump is parted nobody sees a corner. And its line is steep: on a long row that leans it
        // would come out in front of the head.
        let n = if self.sheaves.len() > 1 { 2 } else { 1 };
        self.grow(sheaf, &stem(&way), 0.0, &rows(8 * n, 2, [0.024 / high, 0.014 / high], &thin), THIN, &|t| hex(0x8FAA5A).lerp(hex(0xC3BE74), t) * lerp(0.7, 1.0, smooth(0.0, 0.4, t)) * light);
        // Its head is as round at both ends as a sausage.
        const HEAD: [f32; 2] = [0.69, 0.94];
        let head = |t: f32| way(lerp(HEAD[0], HEAD[1], t));
        let end = 0.066 / ((HEAD[1] - HEAD[0]) * high);
        self.grow(sheaf, &stem(&head), 0.0, &rows(2 * n, 5, [end; 2], &|t| 0.058 + 0.009 * bump(t)), FAT, &|t| hex(0x8C5636).lerp(hex(0xA9704A), t) * light);
        // Both are one plant.
        let plant = self.mids[first].1;
        self.mids[first..].iter_mut().for_each(|m| m.1 = plant);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::soft::Soft;

    /// The largest there is: large, on a screen at 200%.
    const LARGE: f32 = 268.0;

    /// All three clumps as somebody goes through: those in front are parted, those behind lean aside as a whole.
    fn clumps(open: f32) -> [(Reeds, Affine3A, f32); 3] {
        let aside = |by: f32| Affine3A::from_mat3(Mat3::from_cols(Vec3::X, Vec3::new(by, 1.0 - 0.30 * by * by, 0.0), Vec3::Z));
        [(Reeds::front(), aside(0.0), 1.25 * open), (Reeds::back(3), aside(-0.66 * open), 0.15 * open), (Reeds::back(4), aside(0.66 * open), 0.15 * open)]
    }

    /// As it was drawn last: the number of its plant, how many corners a row of it has, and the middles of all rows from the
    /// foot to the tip. A bulrush has two of these, its stalk and its head.
    type Blade = (u16, usize, Vec<Vec3>);
    fn blades(reeds: &Reeds) -> Vec<Blade> {
        let mut all: Vec<Blade> = Vec::new();
        for s in &reeds.sheaves {
            let (now, mut from) = (s.now.borrow(), 0);
            for row in s.of.chunk_by(|a, b| a == b) {
                let (plant, n) = (reeds.mids[row[0] as usize].1, row.len());
                let mid = (now.pos[from + 1] + now.pos[from + n - 2]) * 0.5;
                match all.last_mut() {
                    Some(b) if (b.0, b.1) == (plant, n) => b.2.push(mid),
                    _ => all.push((plant, n, vec![mid])),
                }
                from += n;
            }
        }
        all
    }

    /// The clump sways and is parted: the head of a bulrush goes with its stalk, and never beside it.
    #[test]
    fn a_head_stays_on_its_stalk() {
        let (front, back, mut rig) = (Reeds::front(), Reeds::back(3), Rig::new());
        for (sway, open) in [(0.0, 0.0), (0.0, 1.25), (0.3, 0.0), (-0.3, 0.6), (0.3, 1.25)] {
            for (reeds, bulrushes) in [(&front, 2), (&back, 1)] {
                reeds.draw(&mut rig, &Affine3A::IDENTITY, sway, open, None, &Cam::new(0.0, 0.0, 100.0, 0.1));
                let (all, mut heads) = (blades(reeds), 0);
                for pair in all.windows(2).filter(|p| p[0].0 == p[1].0) {
                    let off = pair[1].2.iter().map(|at| {
                        pair[0].2.windows(2).map(|w| {
                            let k = ((*at - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared().max(1e-9)).clamp(0.0, 1.0);
                            at.truncate().distance(w[0].lerp(w[1], k).truncate())
                        }).fold(f32::MAX, f32::min)
                    }).fold(0.0, f32::max);
                    println!("sway {sway}, open {open}: the head is {off:.3} beside its stalk");
                    assert!(off < 0.033, "sway {sway}, open {open}: the head is {off:.3} beside its stalk");
                    heads += 1;
                }
                assert_eq!(heads, bulrushes);
            }
        }
    }

    /// Within a few pixels the line falls far behind its blade. The depth of a triangle is counted from a corner of the box
    /// around it, and sixteen units away the numbers end. A long row that lies aslant comes close to that, and beyond it
    /// its line would be drawn in front of everything. A plant that gives way to somebody does so row by row: that makes
    /// them steeper still.
    #[test]
    fn its_line_never_comes_to_the_front() {
        let (mut furthest, mut rig) = (0f32, Rig::new());
        for (sway, open, deep) in [(0.0, 0.0, None), (0.4, 0.0, None), (-0.4, 0.0, None), (0.0, 0.6, Some(0.0)), (0.2, 0.8, Some(-0.4)), (-0.2, 0.8, Some(-1.1)), (0.0, 0.2, Some(-0.7)), (0.0, 1.0, Some(-0.2))] {
            for ((reeds, place, open), unit) in clumps(open).iter().flat_map(|c| [74.0, 100.0, LARGE, 402.0].map(|u| (c, u))) {
                let cam = Cam::new(0.0, 0.0, unit, 0.1);
                let guest = deep.map(|z| {
                    rig.bend(&Pose { hips: Vec3::Z * z, ..Pose::default() }, &Soft::default(), &cam);
                    Guest::duck(&rig, Vec3::ZERO, &cam)
                });
                reeds.draw(&mut rig, place, sway, *open, guest.as_ref(), &cam);
                for now in reeds.sheaves.iter().map(|s| s.now.borrow()) {
                    for k in now.idx.chunks(3) {
                        let [a, b, c] = [0, 1, 2].map(|i| cam.see(place.transform_point3(now.pos[k[i] as usize]))).map(|p| Vec3::new(p[0], p[1], p[2]));
                        let (low, high, out) = (a.min(b).min(c), a.max(b).max(c), (b - a).cross(c - a));
                        // What is thinner than a sixteenth of a pixel is drawn without a slope.
                        if out.z.abs() * 16.0 <= (high - low).truncate().max_element() {
                            continue;
                        }
                        for (x, y) in [(low.x, low.y), (low.x, high.y), (high.x, low.y), (high.x, high.y)] {
                            furthest = furthest.max((a.z - (out.x * (x - a.x) + out.y * (y - a.y)) / out.z).abs());
                        }
                    }
                }
            }
        }
        println!("{furthest:.1} units away");
        assert!(furthest < 15.0, "{furthest:.1} units away");
    }

    /// Bent as far as they ever are, and as large as they ever are: the straight pieces a blade is made of stay so close to
    /// the curve they stand for that nobody sees where one ends.
    #[test]
    fn no_blade_shows_a_corner() {
        let (mut most, mut rig, cam) = ((0f32, 0f32), Rig::new(), Cam::new(0.0, 0.0, LARGE, 0.1));
        for (sway, open) in [(0.0, 0.2), (0.05, 0.8), (0.0, 1.0), (0.3, 0.0)] {
            for (reeds, place, open) in &clumps(open) {
                reeds.draw(&mut rig, place, sway, *open, None, &cam);
                for (_, _, blade) in blades(reeds) {
                    let way: Vec<Vec2> = blade.windows(2).map(|w| cam.at(place.transform_point3(w[1])) - cam.at(place.transform_point3(w[0]))).collect();
                    for (a, b) in way.iter().zip(&way[1..]) {
                        // From the middle of the one to the middle of the other the curve turns by so much. The bow it makes
                        // over the longer one is that high.
                        let (turn, long, all) = (a.angle_to(*b).abs(), a.length().max(b.length()), a.length() + b.length());
                        most = (most.0.max(turn * long * long / (4.0 * all)), most.1.max(turn.to_degrees()));
                    }
                }
            }
        }
        println!("{:.2} pixels beside its curve, {:.0} degrees at one joint", most.0, most.1);
        assert!(most.0 < 0.5, "{:.2} pixels beside its curve", most.0);
    }

    /// They are painted anew for every picture. What a triangle costs goes by the box around it, however little of that it
    /// fills, so one that is long and lies aslant is the dearest of all. And light is asked for at their corners only.
    #[test]
    fn they_are_cheap_to_paint() {
        let (mut rig, cam) = (Rig::new(), Cam::new(2.0 * LARGE, 2.4 * LARGE, LARGE, 0.1));
        for open in [0.0, 1.0] {
            let mut steps = 0.0;
            for (reeds, place, open) in &clumps(open) {
                rig.bend(&Pose::default(), &Soft::default(), &cam);
                reeds.draw(&mut rig, place, 0.0, *open, None, &cam);
                for now in reeds.sheaves.iter().map(|s| s.now.borrow()) {
                    for k in now.idx.chunks(3) {
                        let [a, b, c] = [0, 1, 2].map(|i| cam.at(place.transform_point3(now.pos[k[i] as usize])));
                        let size = a.max(b).max(c) - a.min(b).min(c);
                        // Row by row, four pixels at a time.
                        steps += (size.x / 4.0).ceil() * size.y.ceil();
                    }
                }
                let asks = rig.fronts((4.0 * LARGE) as usize, (2.7 * LARGE) as usize, |_, _, paint| [paint.is_some_and(|p| !p.gentle) as u8 as f32; 3]);
                assert!(asks.iter().all(|p| p[0] == 0), "light is asked for at every pixel");
            }
            println!("parted by {open}: {:.0} thousand steps", steps / 1000.0);
            assert!(steps < 700_000.0, "parted by {open}: {:.0} thousand steps", steps / 1000.0);
        }
    }
}
