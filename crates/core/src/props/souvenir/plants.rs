//! What grows: a jay's feather, the pod of a lotus, a red leaf, a clover, a pine cone.
use super::Made;
use crate::mesh::Mesh;
use crate::props::bundle::clay::{biscuit, blade, curve, feather, moved, pieces, roll, rounded, rows, turned};
use crate::props::line::{Line, DEEP};
use crate::raster::hex;
use crate::shape::ellipsoid;
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Blue with dark bars, white down at its foot.
pub fn jay() -> Made {
    let way = |t: f32| Vec3::new(lerp(-0.135, 0.120, t) + 0.035 * bump(t), lerp(-0.120, 0.135, t) - 0.030 * bump(t), 0.030 * bump(t));
    let blue = |t: f32| {
        let bar = smooth(0.20, 0.85, 0.5 - 0.5 * ((t - 0.10) * 9.0 / 0.90 * PI).cos()) * smooth(0.34, 0.46, t);
        hex(0xFBF7EE).lerp(hex(0x7DB9EC), smooth(0.20, 0.44, t)).lerp(hex(0x4A7BC0), bar)
    };
    let (made, line) = feather(&way, Vec3::new(0.05, 0.1, 1.0), &|t| 0.062 * bump((0.10 + 0.84 * t).powf(0.80)).powf(0.7), &blue);
    (made.into(), line)
}

/// The pod of a lotus: a green cup, a plump seed in each of its rooms. No room is empty: many people cannot bear holes.
pub fn pod() -> Made {
    const SEEDS: usize = 7;
    let mut cup = turned(&[(0.0, -0.092), (0.022, -0.088), (0.040, -0.062), (0.078, -0.018), (0.112, 0.022), (0.121, 0.040), (0.115, 0.053), (0.100, 0.057), (0.0, 0.060)], 28, &|p| {
        // Paler on top, and veins up its sides.
        let vein = 0.5 + 0.5 * (p.z.atan2(p.x) * 14.0).cos();
        hex(0x7DA648).lerp(hex(0xA6CB62), smooth(-0.08, 0.03, p.y) * lerp(0.75, 1.0, vein)).lerp(hex(0xC3DE83), smooth(0.050, 0.056, p.y))
    });
    for p in &mut cup.pos {
        // Its rim swells a little between the seeds. (More of it, and it has six straight sides.)
        let k = 1.0 + 0.010 * (p.z.atan2(p.x) * 6.0).cos() * smooth(-0.03, 0.03, p.y) * smooth(0.0, 0.09, p.x.hypot(p.z));
        *p = Vec3::new(p.x * k, p.y, p.z * k);
    }
    cup.refresh();
    // One in the middle, the others around it; each in a room of its own.
    let all = |ring: &[(f32, f32)], n: usize, tones: [u32; 2]| pieces(SEEDS, &|i| {
        let (s, c) = (i as f32 / 6.0 * TAU).sin_cos();
        let far = if i == 0 { 0.0 } else { 0.069 };
        moved(turned(ring, n, &|p| hex(tones[0]).lerp(hex(tones[1]), smooth(0.016, 0.0, p.y))), &Affine3A::from_translation(Vec3::new(c * far, 0.0595, s * far)))
    });
    let stalk = [(0.0, -0.080, 0.0), (0.003, -0.110, 0.008), (0.010, -0.137, 0.022), (0.022, -0.160, 0.046), (0.040, -0.180, 0.078)].map(Vec3::from);
    let stalk = roll(&stalk, &|t| 0.0130 + 0.003 * t, 8, &|t| hex(0x7DA648).lerp(hex(0x9DB65C), t));
    let seeds = all(&[(0.026, 0.001), (0.0235, 0.012), (0.014, 0.021), (0.0, 0.024)], 12, [0xF6F0C2, 0xD9DF93]);
    let line = Line::around(&[&cup, &stalk]);
    (vec![cup, all(&[(0.033, 0.0), (0.0, 0.002)], 14, [0x86AC4A; 2]), seeds, stalk], line)
}

/// The right half of a maple leaf, from its tip down to the stalk. All of its tips are blunt: they get round.
const MAPLE: [(f32, f32); 15] = [
    (0.055, 0.985), (0.13, 0.70), (0.28, 0.74), (0.20, 0.38), (0.46, 0.55), (0.83, 0.68), (0.90, 0.56), (0.65, 0.33),
    (0.76, 0.16), (0.38, 0.05), (0.53, -0.09), (0.74, -0.22), (0.67, -0.34), (0.34, -0.31), (0.07, -0.25),
];

pub fn maple() -> Made {
    const SIZE: f32 = 0.150;
    // Counterclockwise: down the left side, up the right one.
    let half = MAPLE.map(|p| (p.0 * SIZE, p.1 * SIZE));
    let all: Vec<(f32, f32)> = half.iter().map(|p| (-p.0, p.1)).chain(half.iter().rev().copied()).collect();
    let rim = rounded(&all, 0.013, 3, 1.0);
    let curl = |p: Vec3| Vec3::new(p.x, p.y, p.z + 0.030 - 1.9 * p.x * p.x - 1.2 * (p.y - 0.03) * (p.y - 0.03) + 0.012 * (p.x * 30.0 + p.y * 14.0).sin());
    let mid = Vec2::new(0.0, 0.012);
    let (red, deep) = (hex(0xE7704A), hex(0xC74A41));
    let mut leaf = biscuit(&rim, mid, &[(0.0, 0.006), (0.5, 0.006), (1.0, 0.005)], &|p, front| red.lerp(deep, smooth(0.02, 0.10, p.length())) * if front { 1.0 } else { 0.85 });
    let root = Vec3::new(0.0, -0.215 * SIZE, 0.0);
    let mut veins = pieces(5, &|i| {
        let (x, y, half) = [(0.0, 0.98, 0.0056), (0.86, 0.55, 0.0050), (-0.86, 0.55, 0.0050), (0.68, -0.29, 0.0040), (-0.68, -0.29, 0.0040)][i];
        let way = |t: f32| root.lerp(Vec3::new(x, y, 0.0) * SIZE, t * 0.84) + Vec3::Z * 0.0055;
        blade(&rows(4, 2, [0.05, 0.05], &|t| half * (1.0 - 0.55 * t)), &way, &|_| Vec3::Z, 0.004, &|_, _| hex(0xF6A880))
    });
    for m in [&mut leaf, &mut veins] {
        m.pos.iter_mut().for_each(|p| *p = curl(*p));
        m.refresh();
    }
    let stalk = roll(&curve(5, &|t| curl(root) + Vec3::new(0.030 * t * t, -0.086 * t, 0.012 * t)), &|t| 0.0070 + 0.002 * t, 6, &|_| hex(0xB85044));
    let line = Line::around(&[&stalk]).along(rim.iter().map(|p| [*p, p.lerp(mid, 0.3)].map(|p| curl(p.extend(0.0)))), deep);
    (vec![leaf, veins, stalk], line)
}

/// Four leaves, each with a pale chevron.
pub fn clover() -> Made {
    // Its foot at the origin, its far end up. The notch there is shallow: only the gaps between the leaves are deep, or
    // nobody could count to four.
    const LONG: f32 = 0.058;
    let rim: Vec<Vec2> = (0..30).map(|i| {
        let a = i as f32 / 30.0 * TAU;
        let notch = 0.017 * (-(a.min(TAU - a) / 0.40).powi(2)).exp();
        Vec2::new(-0.060 * a.sin() * (0.80 + 0.20 * a.cos()), LONG * (1.12 + a.cos()) - notch)
    }).collect();
    let mid = Vec2::new(0.0, LONG * 1.12);
    // A fold along the middle; the far end hangs a little.
    let fold = |p: Vec3| p + Vec3::Z * (0.30 * p.x.abs() + 0.014 - 1.7 * p.y * p.y);
    let chevron = |t: f32| Vec3::new(lerp(-0.036, 0.036, t), 0.043 + 0.025 * (2.0 * t - 1.0).powi(2), 0.0055);
    let stalk = roll(&curve(7, &|t| Vec3::new(0.050 * t * t, -0.160 * t, 0.012 - 0.034 * t.sqrt())), &|_| 0.0085, 6, &|t| hex(0x63AD4A).lerp(hex(0x9CC46A), t));
    let (mut leaves, mut marks, mut line) = (Mesh::default(), Mesh::default(), Line::around(&[&stalk]));
    for k in 0..4 {
        // None is just like the next.
        let (size, turn, light) = [(1.0, 0.0, 1.0), (0.94, 0.07, 0.92), (1.03, -0.04, 1.0), (0.96, 0.05, 0.94)][k];
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z((k as f32 + 0.5) * PI * 0.5 + turn), Vec3::ZERO);
        let leaf = biscuit(&rim, mid, &[(0.0, 0.006), (0.72, 0.006), (1.0, 0.005)], &|p, front| {
            let edge = smooth(0.80, 1.0, ((p - mid) / Vec2::new(0.052, LONG)).length());
            hex(0x63AD4A).lerp(hex(0x8CCB68), smooth(0.02, 0.10, p.y)).lerp(hex(0x4A9A50), 0.75 * edge) * if front { light } else { 0.8 }
        });
        let mark = blade(&rows(5, 3, [0.10, 0.10], &|_| 0.0068), &chevron, &|_| Vec3::Z, 0.004, &|_, _| hex(0xE2F3BC));
        for (all, mut m) in [(&mut leaves, leaf), (&mut marks, mark)] {
            m.pos.iter_mut().for_each(|p| *p = fold(*p));
            m.refresh();
            all.append(&moved(m, &place));
        }
        line = line.along(rim.iter().map(|p| [*p, p.lerp(mid, 0.3)].map(|p| place.transform_point3(fold(p.extend(0.0))))), hex(0x63AD4A) * light);
    }
    (vec![stalk, leaves, marks], line)
}

/// Plump scales around a core, row upon row like the tiles of a roof, and the end of a twig. Three paints take turns.
pub fn cone() -> Made {
    // How far up (degrees from its middle), how many, how large.
    const ROWS: [(f32, usize, f32); 6] = [(-68.0, 3, 0.74), (-43.0, 6, 0.90), (-17.0, 6, 1.15), (11.0, 6, 1.26), (38.0, 6, 1.18), (64.0, 3, 1.06)];
    const HEART: Vec3 = Vec3::new(0.0, 0.004, 0.0);
    const WIDE: f32 = 0.074;
    const HIGH: f32 = 0.112;
    // An egg, slim where it ends below.
    let slim = |up: f32| lerp(0.70, 1.0, smooth(-1.0, 0.35, up));
    let mut core = Mesh::carve(&|p| ellipsoid(p, HEART, Vec3::new(WIDE, HIGH, WIDE)), HEART, Vec3::new(0.7, 1.2, 0.7), 4, 0.05, &|_, _| hex(0x7A4C2E));
    for p in &mut core.pos {
        let k = slim((p.y - HEART.y) / HIGH);
        *p *= Vec3::new(k, 1.0, k);
    }
    let mut all = vec![core, Mesh::default(), Mesh::default(), Mesh::default()];
    let one = scale();
    for (j, (up, n, size)) in ROWS.into_iter().enumerate() {
        let (s, c) = up.to_radians().sin_cos();
        let wide = WIDE * slim(s);
        for i in 0..n {
            let a = (i as f32 + 0.5 * (j % 2) as f32) / n as f32 * TAU + j as f32 * 0.09 + 0.30;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            // Off the core, and down along it: each opens a little.
            let (off, down) = ((out * (c / wide) + Vec3::Y * (s / HIGH)).normalize(), (out * (s * wide) - Vec3::Y * (c * HIGH)).normalize());
            let (long, face) = (down * 0.965 + off * 0.262, off * 0.965 - down * 0.262);
            let turn = glam::Mat3::from_cols(long.cross(face), long, face) * size;
            // No two that touch are painted at once: so their edges stay clean.
            all[1 + (i + 2 * (j % 2)) % 3].append(&moved(one.clone(), &Affine3A::from_mat3_translation(turn, HEART + out * (c * wide * 0.92) + Vec3::Y * (s * HIGH))));
        }
    }
    all.push(roll(&[(0.0, 0.10), (0.004, 0.130), (0.012, 0.148)].map(|(x, y)| Vec3::new(x, y, 0.0)), &|_| 0.0135, 8, &|_| hex(0x8D5B38)));
    // One line around all of them, none around each.
    let mut line = Line::around(&all.iter().collect::<Vec<_>>());
    line.back = DEEP;
    (all, line)
}

/// One of the scales: a button of clay, its root at the origin, its round end at +y; its dome faces +z.
fn scale() -> Mesh {
    const N: u32 = 12;
    // From its rim to its middle: how far out, how high, and how far it looks aside.
    const RINGS: [(f32, f32, f32); 2] = [(1.0, 0.0, 1.10), (0.76, 0.0155, 0.55)];
    let mut m = Mesh::default();
    let mut corner = |far: f32, a: f32, high: f32, aside: f32| {
        let ((s, c), (lean, face)) = (a.sin_cos(), aside.sin_cos());
        let p = Vec3::new(0.041 * c * far, 0.038 + 0.038 * s * far, high);
        m.pos.push(p);
        m.nrm.push(Vec3::new(c * lean, s * lean, face));
        m.col.push(hex(0x8D5B38).lerp(hex(0xE3B783), smooth(0.026, 0.074, p.y)));
    };
    for (far, high, aside) in RINGS {
        (0..N).for_each(|i| corner(far, i as f32 / N as f32 * TAU, high, aside));
    }
    corner(0.0, 0.0, 0.021, 0.0);
    corner(0.0, 0.0, -0.004, PI);
    for i in 0..N {
        let j = (i + 1) % N;
        m.idx.extend([i, j, N + j, i, N + j, N + i, N + i, N + j, 2 * N, j, i, 2 * N + 1]);
    }
    m
}
