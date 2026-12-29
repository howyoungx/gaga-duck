//! The letter it leaves: folded, closed with the print of its foot, a round stone on it so that the wind lets it lie.
use super::clay::{biscuit, curve, foot, moved, outline, pieces, rounded, stripe, Lined, Shine};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, smin};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Half the size of the folded letter. All its pieces are made standing upright, their front to us.
const HALF: Vec2 = Vec2::new(0.32, 0.205);
/// Where the stone lies on it.
const ON_IT: Vec2 = Vec2::new(-0.180, 0.0);

pub struct Letter {
    back: Lined,
    /// The page inside, that shows when it opens.
    page: Lined,
    ink: Mesh,
    /// What is folded over, hinged at the far edge; and the shade under it.
    flap: Lined,
    under: Mesh,
    seal: Mesh,
    stone: Lined,
    vein: Mesh,
}

fn pebble(p: Vec3) -> f32 {
    let a = ellipsoid(p, Vec3::ZERO, Vec3::new(0.108, 0.066, 0.092));
    let b = ellipsoid(p, Vec3::new(0.030, -0.004, 0.012), Vec3::new(0.084, 0.060, 0.080));
    smin(a, b, 0.05)
}

/// So much of each side its round corners take.
const ROUND: f32 = 0.075;
/// Its outline, from where the upper corner on the right begins.
fn paper(half: Vec2) -> Vec<Vec2> {
    rounded(&[(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(x, y)| (x * half.x, y * half.y)), ROUND, 5, 0.09)
}
/// The three-cornered piece that is folded over. Above it ends where the letter does, and leaves its edge in a soft bend;
/// its tip is down, and soft, too.
fn corner(tip: f32) -> Vec<Vec2> {
    let mut rim: Vec<Vec2> = paper(HALF).into_iter().filter(|p| p.y > HALF.y - ROUND - 0.001).collect();
    let (right, left, tip) = (rim[0], rim[rim.len() - 1], Vec2::new(0.0, tip));
    let [turn_left, turn_right] = [left, right].map(|p| p - Vec2::Y * 0.030);
    let toward = |p: Vec2, q: Vec2, far: f32| p + (q - p).normalize() * far;
    let bend = |from: Vec2, over: Vec2, to: Vec2| (1..=5).map(move |k| k as f32 / 5.0).map(move |t| from.lerp(over, t).lerp(over.lerp(to, t), t));
    let [a, b, c, d] = [toward(turn_left, tip, 0.060), toward(tip, turn_left, 0.085), toward(tip, turn_right, 0.085), toward(turn_right, tip, 0.060)];
    rim.extend(bend(left, turn_left, a));
    rim.extend([a.lerp(b, 0.5), b]);
    rim.extend(bend(b, tip, c));
    rim.extend([c.lerp(d, 0.5), d]);
    rim.extend(bend(d, turn_right, right).take(4));
    rim
}
/// How bright paper is at a place of its front: a little less so towards its rim.
fn bright(p: Vec2) -> f32 {
    lerp(1.0, 0.92, smooth(0.6, 1.0, (p.x / HALF.x).abs().max((p.y / HALF.y).abs())))
}
fn sheet(half: Vec2, tone: u32) -> Lined {
    let rim = paper(half);
    let steps = [(0.0, 0.008), (0.30, 0.008), (0.62, 0.008), (0.92, 0.008), (1.0, 0.007)];
    let m = biscuit(&rim, Vec2::ZERO, &steps, &|p, front| hex(tone) * if front { bright(p) } else { 0.72 });
    (m, outline(&rim, Vec2::ZERO, hex(tone)))
}
/// The soft shade that the flap casts on the paper below: it begins under its edge, and gets lost a little further out.
fn cast(flap: &[Vec2], tone: u32) -> Mesh {
    let side: Vec<Vec2> = flap.iter().copied().filter(|p| p.y < HALF.y - ROUND - 0.005).collect();
    let mut m = Mesh::default();
    for i in 0..side.len() {
        let out = -(side[(i + 1).min(side.len() - 1)] - side[i.saturating_sub(1)]).perp().normalize_or_zero();
        const DARK: Vec3 = Vec3::new(0.78, 0.66, 0.50);
        for (far, shade) in [(-0.034, DARK), (-0.006, DARK), (0.034, Vec3::ONE)] {
            let p = side[i] + out * far;
            m.pos.push(Vec3::new(p.x.clamp(-HALF.x, HALF.x), p.y, 0.0105));
            m.nrm.push(Vec3::Z);
            m.col.push(hex(tone) * bright(p) * shade);
        }
        if i > 0 {
            for k in [3 * i as u32, 3 * i as u32 + 1] {
                m.idx.extend([k - 3, k - 2, k + 1, k - 3, k + 1, k]);
            }
        }
    }
    m
}
/// The stone keeps the light away from the paper around it. `there`: 1 while it lies on it, 0 when it has gone.
fn dimmed(paper: &Mesh, there: f32) -> Mesh {
    let mut m = paper.clone();
    for (c, p) in m.col.iter_mut().zip(&paper.pos) {
        let far = Vec2::new(p.x - ON_IT.x, (p.y - ON_IT.y) * 1.1).length();
        *c *= lerp(1.0, lerp(0.62, 1.0, smooth(0.05, 0.20, far)), there);
    }
    m
}
/// Paper that was folded springs up a little: so far in front of the letter it lies there. `z`: at the fold.
fn sprung(y: f32, z: f32) -> f32 {
    z + 0.030 * ((HALF.y - y) / 0.26).powi(2)
}
fn spring(mut m: Mesh, z: f32) -> Mesh {
    for p in &mut m.pos {
        p.z += sprung(p.y, z);
    }
    m.refresh();
    m
}

impl Letter {
    pub fn make() -> Self {
        // (Its soft end is a good deal higher than that.)
        let (tip, mid) = (-0.074, Vec2::new(0.0, 0.10));
        let rim = corner(tip);
        let flap = biscuit(&rim, mid, &[(0.0, 0.005), (0.5, 0.005), (1.0, 0.004)], &|_, front| hex(0xFFF7E6) * if front { 1.0 } else { 0.78 });
        let mut fold = Line::default().along(rim.iter().map(|p| [*p, *p * 0.5 + mid * 0.5].map(|p| p.extend(sprung(p.y, 0.012)))), hex(0xFFF7E6));
        // In front of the letter, too, on which it lies.
        fold.back = -0.012;
        let ink = pieces(3, &|i| {
            let (mid, half) = [(Vec2::new(-0.01, 0.11), 0.20), (Vec2::new(0.0, 0.045), 0.21), (Vec2::new(-0.045, -0.02), 0.165)][i];
            let line = rounded(&[(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].map(|(x, y)| (mid.x + half * x, mid.y + 0.007 * y)), 0.007, 3, 1.0);
            moved(biscuit(&line, mid, &[(0.0, 0.002), (1.0, 0.001)], &|_, _| hex(0xB9A07E)), &Affine3A::from_translation(Vec3::Z * 0.009))
        });
        // Higher than wide: it lies on the ground, where it is seen shortened.
        let seal = moved(foot(0.078, hex(0xEC7F3A)), &Affine3A::from_scale_rotation_translation(Vec3::new(1.0, 1.35, 1.0), Quat::from_rotation_z(0.16), Vec3::new(0.012, -0.028, 0.0082)));
        // Not drawn with a ruler.
        let ring = curve(30, &|t| {
            let (s, c) = (t * TAU).sin_cos();
            Vec3::new(0.06 * c + 0.030, 0.12 * s, -0.09 * c + 0.012 * (t * 30.6).sin() * s)
        });
        let stone = Mesh::carve(&pebble, Vec3::ZERO, Vec3::new(1.0, 0.8, 1.0), 7, 0.1, &|p, _| hex(0xA9AFC3).lerp(hex(0x8E93AD), smooth(0.0, -0.06, p.y)));
        let mut round = Line::around(&[&stone]);
        // In front of the flap, that springs up beside it.
        round.back = -0.05;
        Letter {
            under: cast(&rim, 0xF8ECD2),
            back: sheet(HALF, 0xF8ECD2),
            page: sheet(HALF * Vec2::new(0.93, 0.92), 0xFFFAEE),
            ink,
            flap: (spring(flap, 0.012), fold),
            seal: spring(seal, 0.012),
            stone: (stone, round),
            vein: stripe(&pebble, Vec3::ZERO, &ring, &|_| 0.0105, hex(0xEDEFF5)),
        }
    }

    /// `open` 0 to 1: the stone rolls off to the left; then the flap goes up, and the page comes out towards us.
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam, by: &Shine) {
        let roll = smooth(0.0, 0.5, open);
        let up = smooth(0.35, 0.80, open);
        let out = smooth(0.55, 1.0, open);
        // Laid down: its upper edge is away from us now. It leans a little on the ground, so that we see its face.
        let lie = *place * Affine3A::from_rotation_translation(Quat::from_rotation_y(-0.12) * Quat::from_rotation_x(-FRAC_PI_2 + 0.28 + 0.45 * up), Vec3::Y * (0.055 + 0.10 * up));
        let there = smooth(0.25, 0.05, open);
        by.add(rig, &dimmed(&self.back.0, there), &lie, Paint::SOFT, cam);
        by.line(rig, &self.back.1, &lie, cam);
        if up < 0.05 {
            by.add(rig, &dimmed(&self.under, there), &lie, Paint::SOFT, cam);
        }
        if out > 0.0 {
            let page = lie * Affine3A::from_rotation_translation(Quat::from_rotation_x(0.35 * out), Vec3::new(0.0, 0.30 * out, 0.012 + 0.10 * out));
            by.lined(rig, &self.page, &page, Paint::SOFT, cam);
            by.add(rig, &self.ink, &page, Paint::SOFT, cam);
        }
        // Around its upper edge.
        let (fold, edge) = (Quat::from_rotation_x(-2.5 * up), Vec3::Y * HALF.y);
        let flap = lie * Affine3A::from_rotation_translation(fold, edge - fold * edge);
        by.add(rig, &dimmed(&self.flap.0, there), &flap, Paint::SOFT, cam);
        by.line(rig, &self.flap.1, &flap, cam);
        if up < 0.5 {
            by.add(rig, &self.seal, &flap, Paint::SOFT, cam);
        }
        // It rolls without sliding: a turn for every round of its edge. At last it lies on the ground.
        let way = -0.36 * roll;
        let on = lie.transform_point3(ON_IT.extend(0.066));
        let down = place.transform_point3(Vec3::new(ON_IT.x + way, 0.064, 0.10));
        let at = on.lerp(down, smooth(0.25, 0.8, roll)) + Vec3::X * (way * (1.0 - smooth(0.25, 0.8, roll)));
        // (It comes and goes with the letter, as large as that is.)
        let size = place.matrix3.x_axis.length().max(1e-3);
        let turn = Quat::from_mat3a(&(place.matrix3 * (1.0 / size))) * Quat::from_rotation_z(-way / 0.086) * Quat::from_rotation_x(0.12 * (1.0 - roll)) * Quat::from_rotation_y(0.4);
        let stone = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
        by.lined(rig, &self.stone, &stone, Paint::SATIN, cam);
        by.add(rig, &self.vein, &stone, Paint::SATIN, cam);
    }
}
