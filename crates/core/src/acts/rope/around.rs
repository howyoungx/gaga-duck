//! The duck is in the way: a rope that goes past it, falls on it or is pulled across it lies outside of it, however the duck
//! is bent just then. (One that is wound round it is laid by `Girth`, in ends.rs.)
use crate::look;
use crate::pose::Pose;
use crate::props::rope::{Line, N, THICK};
use crate::rig::{Cam, Part, Rig};
use crate::soft::Soft;
use crate::util::{lerp, smooth};
use glam::{Affine3A, Mat3, Vec3};

/// Which way a piece of rope goes that would be inside of the duck.
#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    /// Towards us: it passes in front, all of it.
    Front,
    /// To us or to the back, whichever is nearer for as much of it as is in the way in one place.
    Near,
}

/// How far the duck comes to the front and goes to the back, square by square of what is seen of it.
pub struct Depth {
    /// The lowest row.
    low: f32,
    far: Vec<[f32; 2]>,
    /// Row by row, how far it reaches to the left and to the right.
    wide: [[f32; 2]; HIGH],
}
/// A square is so wide; there are so many of them from left to right, and from its feet to its curl.
const CELL: f32 = 0.06;
const WIDE: usize = 52;
const HIGH: usize = 44;

/// So much the rope goes aside for the duck, at most, on every piece of its way: it comes out in time, and in a soft curve.
const SLOPE: f32 = 1.3;

impl Depth {
    /// Measured on its skin, as it is bent now.
    pub fn of(rig: &Rig, cam: &Cam) -> Self {
        use Part::*;
        let all = || [Skin, BeakTop, BeakLow, WingL, WingR, FootL, FootR].into_iter().flat_map(|p| rig.now(p, cam));
        let low = all().fold(f32::MAX, |low, p| low.min(p.y)) - 2.0 * CELL;
        let mut far = vec![[f32::MIN, f32::MAX]; WIDE * HIGH];
        let mut wide = [[0.0f32; 2]; HIGH];
        for p in all() {
            let (x, y) = (p.x / CELL + 0.5 * WIDE as f32, (p.y - low) / CELL);
            if x < 1.0 || y < 1.0 || x >= (WIDE - 1) as f32 || y >= (HIGH - 1) as f32 {
                continue;
            }
            // (In the squares around it as well: the rope is thick, and between two spots of the skin there is no hole.)
            for row in y as usize - 1..y as usize + 2 {
                wide[row] = [wide[row][0].min(p.x), wide[row][1].max(p.x)];
                for f in &mut far[row * WIDE + x as usize - 1..][..3] {
                    *f = [f[0].max(p.z), f[1].min(p.z)];
                }
            }
        }
        Depth { low, far, wide }
    }
    /// The rope goes past it on both sides, `much` of the way: what of it lies before its head or behind it, above this height, is
    /// moved out beside it.
    pub fn beside(&self, line: &Line, thick: f32, much: f32, above: f32) -> Line {
        if much <= 0.0 {
            return *line;
        }
        let mut by = line.map(|p| {
            let y = ((p.y - self.low) / CELL - 0.5).clamp(0.0, (HIGH - 2) as f32);
            let side = (p.x > 0.0) as usize;
            let edge = lerp(self.wide[y as usize][side].abs(), self.wide[y as usize + 1][side].abs(), y.fract());
            // (Over its middle the rope is up in the air.)
            (edge + thick - p.x.abs()).clamp(0.0, 0.30) * smooth(0.25, 0.45, p.x.abs()) * smooth(above, above + 0.15, p.y) * much
        });
        for _ in 0..3 {
            let was = by;
            for i in 1..N - 1 {
                by[i] = 0.25 * (was[i - 1] + 2.0 * was[i] + was[i + 1]);
            }
        }
        std::array::from_fn(|i| line[i] + Vec3::X * by[i].copysign(line[i].x))
    }
    /// Its front and its back at a place, and how much of it is there: 0 outside of it, 1 inside.
    fn at(&self, x: f32, y: f32) -> ([f32; 2], f32) {
        let (x, y) = (x / CELL + 0.5 * (WIDE - 1) as f32, (y - self.low) / CELL - 0.5);
        if x < 0.0 || y < 0.0 || x >= (WIDE - 1) as f32 || y >= (HIGH - 1) as f32 {
            return ([0.0; 2], 0.0);
        }
        let (mut sum, mut all) = ([0.0; 2], 0.0);
        for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let f = self.far[(y as usize + j) * WIDE + x as usize + i];
            if f[0] >= f[1] {
                let w = (if i == 0 { 1.0 - x.fract() } else { x.fract() }) * (if j == 0 { 1.0 - y.fract() } else { y.fract() });
                sum = [sum[0] + w * f[0], sum[1] + w * f[1]];
                all += w;
            }
        }
        (sum.map(|s| s / f32::max(all, 1e-6)), all)
    }
    /// The rope with every piece of it outside of the duck: it stays where it is in the picture and only comes to the front, or
    /// goes to the back. `free`: how much of that is asked of its points; what holds it does not count as in its way.
    pub fn clear(&self, line: &Line, side: Side, thick: f32, free: &dyn Fn(usize) -> f32) -> Line {
        // To the front, or to the back: so far. Nothing, where it is outside of the duck.
        let ways: [Option<[f32; 2]>; N] = std::array::from_fn(|i| {
            let p = line[i];
            let ([front, back], there) = self.at(p.x, p.y);
            let (out, away) = (front + thick - p.z, back - thick - p.z);
            let much = there.min(0.5) * 2.0 * free(i);
            (much > 0.0 && out > 0.0 && (away < 0.0 || side == Side::Front)).then_some([out * much, away * much])
        });
        let mut must = [0.0; N];
        let mut from = 0;
        while let Some(first) = (from..N).find(|i| ways[*i].is_some()) {
            // (Between its two feet is a gap.)
            let mut last = first;
            while let Some(next) = (last + 1..N.min(last + 7)).find(|i| ways[*i].is_some()) {
                last = next;
            }
            let all = ways[first..=last].iter().flatten().fold([0.0; 2], |s, w| [s[0] + w[0], s[1] - w[1]]);
            let back = side == Side::Near && all[1] < all[0];
            for i in first..=last {
                must[i] = ways[i].map_or(0.0, |w| w[back as usize]);
            }
            from = last + 1;
        }
        let mut by = must;
        let mut lead = |i: usize, from: usize| {
            let rest = by[from].abs() - SLOPE * line[i].distance(line[from]);
            if rest > by[i].abs() && by[i] * by[from] >= 0.0 {
                by[i] = rest.copysign(by[from]);
            }
        };
        (1..N).for_each(|i| lead(i, i - 1));
        (0..N - 1).rev().for_each(|i| lead(i, i + 1));
        for _ in 0..2 {
            let was = by;
            for i in 1..N - 1 {
                let soft = 0.25 * (was[i - 1] + 2.0 * was[i] + was[i + 1]);
                by[i] = if must[i] > 0.0 { soft.max(must[i]) } else if must[i] < 0.0 { soft.min(must[i]) } else { soft };
            }
        }
        std::array::from_fn(|i| line[i] + Vec3::Z * by[i])
    }
}

/// Head and trunk as one piece, in the pose they are about to take: what a rope falls on.
pub struct Solid {
    own: Affine3A,
    stage: Affine3A,
}

impl Solid {
    pub fn of(pose: &Pose, soft: &Soft) -> Self {
        const MID: Vec3 = Vec3::new(0.0, 0.6, 0.0);
        const STEP: f32 = 0.2;
        let at = |p: Vec3| Rig::drawn(pose, soft, p);
        let m = Mat3::from_cols_array_2d(&[Vec3::X, Vec3::Y, Vec3::Z].map(|a| ((at(MID + a * STEP) - at(MID - a * STEP)) / (2.0 * STEP)).to_array()));
        let stage = Affine3A::from_mat3_translation(m, at(MID) - m * MID);
        Solid { own: stage.inverse(), stage }
    }
    /// A spot of the rope, moved out of the flesh by the shortest way.
    pub fn clear(&self, p: Vec3) -> Vec3 {
        let q = self.own.transform_point3(p);
        if q.x.abs() > 0.85 || q.y > 2.0 || q.z.abs() > 1.05 {
            return p;
        }
        let d = look::skin(q) - THICK;
        if d >= 0.0 {
            return p;
        }
        let way = Vec3::from([Vec3::X, Vec3::Y, Vec3::Z].map(|a| look::skin(q + a * 0.01) - THICK - d)).normalize_or(Vec3::Z);
        self.stage.transform_point3(q - way * d)
    }
}
