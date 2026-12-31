//! Things 16 to 23 (grow/later.rs): what comes when it is grown, and what it makes itself.
//!
//! On what it makes there is always a piece that does not hold: that is a mesh of its own, and drops when somebody pokes at it.
use super::bar;
use super::board::{Board, Side, Stuff};
use super::nest::{lined, show, Made, Stir};
use super::souvenir;
use super::toys::{self, bent, disc, moved, plate, plate_around, round_rect};
use crate::acts::keys::k;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::shape::{ellipsoid, smin};
use crate::util::{bump, hold, part};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::cell::OnceCell;
use std::f32::consts::{PI, TAU};

thread_local! {
    /// The arrow, its foot, the ball of fluff, one of its eyes; then two for each that it makes: what stands, and what drops.
    static MADE: [OnceCell<Made>; 14] = const { [const { OnceCell::new() }; 14] };
    static LABELS: OnceCell<Board> = const { OnceCell::new() };
}
fn put(i: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    MADE.with(|all| show(all[i].get_or_init(|| make(i)), rig, place, &Paint::SOFT, cam));
}

/// The tip of the arrow, from the lower end of its stick.
pub const TIP: Vec3 = vec3(-0.11, 0.80, 0.0);
/// Half as wide as the ball of fluff is in the end.
const BALL: f32 = 0.165;

/// Its pieces, and the line around them.
#[optimize(size)]
fn make(i: usize) -> Made {
    let dark = hex(0x4A3428);
    let line = |all: &[(f32, f32)]| all.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>();
    let egg = |c: Vec3, r: Vec3, n: usize, rgb: u32| Mesh::carve(&|p| ellipsoid(p, c, r), c, r, n, 0.05, &|_, _| hex(rgb));
    lined(match i {
        0 => {
            // Cut out with a beak: a brown edge, and white paper on it that does not quite fit.
            let cut = |s: f32, x: f32, y: f32| line(&[(0.0, 0.0), (0.0, -1.0), (0.23, -0.78), (0.39, -1.13), (0.55, -1.06), (0.39, -0.72), (0.71, -0.70)].map(|p| ((p.0 - 0.18) * s + x, (p.1 + 0.62) * s + y)));
            let arrow = |s: f32, x: f32, y: f32, half: f32, rgb: u32| plate_around(vec2(x, y), &cut(s, x, y), half, 0.004, hex(rgb));
            let stick = bent(&[vec3(0.02, 0.0, -0.03), vec3(0.03, 0.25, -0.03), vec3(0.0, 0.55, -0.03)], 2);
            vec![
                arrow(0.46, TIP.x + 0.083, TIP.y - 0.285, 0.022, 0xB9824C),
                moved(arrow(0.345, 0.0, 0.0, 0.004, 0xFFFDF6), vec3(TIP.x + 0.088, TIP.y - 0.292, 0.026), Quat::from_rotation_z(0.035)),
                Mesh::tube(&stick, &|_| 0.016, 7, &|_| hex(0xE9C48B)),
            ]
        }
        1 => vec![moved(plate(&round_rect(vec2(0.17, 0.10), 0.03, 3), 0.020, 0.008, hex(0xC98F58)), vec3(0.02, 0.02, -0.03), Quat::from_rotation_x(PI * 0.5))],
        2 => {
            let f = |p: Vec3| p.length() - 1.0 - 0.045 * ((p.x * 7.0).sin() * (p.y * 6.0 + 1.0).sin() + (p.z * 8.0 + p.x * 3.0).sin() * 0.7);
            let ball = Mesh::carve(&f, Vec3::ZERO, Vec3::ONE, 12, 0.35, &|p, _| hex(0xFFF7E6).lerp(hex(0xF3D9A4), (0.5 - 0.5 * p.y).clamp(0.0, 1.0) * 0.8));
            // Hairs that will not lie down.
            // (Not where its eyes go.)
            let tufts = (0..46).map(|i| i as f32).filter_map(|i| {
                let (y, a) = (1.0 - (i + 0.5) / 23.0, i * 2.4);
                let d = vec3(a.sin() * (1.0 - y * y).sqrt(), y, a.cos() * (1.0 - y * y).sqrt());
                let long = 0.13 + 0.05 * (i * 4.7).sin() + 0.16 * f32::from(y > 0.93);
                let side = (d.cross(Vec3::Y) * (i * 1.7).sin() - Vec3::Y * 0.7).normalize_or(Vec3::X);
                (d.z < 0.62 || y.abs() > 0.62).then(|| Mesh::tube(&[d * 0.86, d * (1.0 + 0.6 * long), d * (1.0 + long) + side * 0.8 * long], &|u| 0.17 * (1.0 - 0.62 * u * u), 5, &|u| hex(0xF6DEAC).lerp(hex(0xFFF9EC), u)))
            });
            std::iter::once(ball).chain([toys::join(tufts.collect())]).collect()
        }
        // Of paper, cut by somebody in a hurry; its pupil is not in the middle.
        3 => vec![
            plate(&(0..14).map(|i| vec2(0.0, 1.0).rotate(glam::Vec2::from_angle(i as f32 / 14.0 * TAU)) * (1.0 + 0.06 * (i as f32 * 2.3).sin())).collect::<Vec<_>>(), 0.12, 0.04, hex(0xFFFFFF)),
            moved(plate(&disc(0.52, 14), 0.06, 0.03, dark), vec3(0.18, -0.12, 0.15), Quat::IDENTITY),
        ],
        // The book: two covers, and nothing between them.
        4 => {
            let cover = |turn: f32, rgb: u32| moved(plate(&round_rect(vec2(0.105, 0.145), 0.018, 2), 0.010, 0.005, hex(rgb)), Quat::from_rotation_y(turn) * vec3(0.105, 0.150, 0.0) + vec3(-0.115, 0.0, 0.0), Quat::from_rotation_y(turn));
            vec![cover(0.42, 0x4F8FC9), cover(-0.10, 0x6FB1E6), Mesh::tube(&[vec3(-0.115, 0.006, 0.0), vec3(-0.115, 0.294, 0.0)], &|_| 0.020, 8, &|_| hex(0x4F8FC9))]
        }
        6 => vec![Mesh::tube(&[vec3(-0.165, 0.076, 0.0), vec3(-0.12, 0.076, 0.0), vec3(0.12, 0.076, 0.0), vec3(0.165, 0.076, 0.0)], &|u| if u < 0.1 || u > 0.9 { 0.003 } else { 0.010 }, 7, &|_| hex(0xE9C48B))],
        8 => vec![moved(plate(&disc(0.15, 24), 0.014, 0.006, hex(0xB98350)), vec3(0.0, 0.014, 0.0), Quat::from_rotation_x(PI * 0.5))],
        // Corn, nibbled into somebody it admires.
        10 | 11 => {
            let head = i == 11;
            let f = move |p: Vec3| if head { ellipsoid(p, Vec3::ZERO, vec3(0.068, 0.062, 0.062)) } else { smin(ellipsoid(p, vec3(0.0, 0.085, 0.0), vec3(0.105, 0.085, 0.085)), ellipsoid(p, vec3(0.0, 0.165, 0.0), vec3(0.040, 0.05, 0.040)), 0.03) };
            // Its grains; and bare cob, where it has bitten off more than it wanted.
            let grain = |p: Vec3| {
                let g = ((p.x.atan2(p.z) * 5.0).sin() * (p.y * 105.0).sin()).abs();
                shaded(hex(0xFFD23F).lerp(hex(0xE79A1E), (1.0 - 2.6 * g).clamp(0.0, 1.0)), 1.0).lerp(hex(0xFFF0CB), f32::from(!head && (p - vec3(0.07, 0.11, 0.06)).length() < 0.045))
            };
            let mid = if head { Vec3::ZERO } else { vec3(0.0, 0.09, 0.0) };
            let mut o = vec![Mesh::carve(&f, mid, Vec3::ONE, 14, 0.04, &|p, _| grain(p))];
            if head {
                o.extend([-0.026, 0.026].map(|x| egg(vec3(x, 0.012, 0.057), vec3(0.009, 0.012, 0.007), 4, 0x4A3428)));
                o.push(egg(vec3(0.0, -0.012, 0.070), vec3(0.028, 0.010, 0.022), 5, 0xF08A3C));
            } else {
                // Two leaves of it for wings.
                o.extend([1.0f32, -1.0].map(|m| Mesh::tube(&bent(&[vec3(0.075 * m, 0.13, 0.02), vec3(0.125 * m, 0.10, 0.03), vec3(0.150 * m, 0.035, 0.03)], 3), &|u| 0.030 * bump(0.12 + 0.86 * u), 6, &|_| hex(0x86BF5B))));
            }
            o
        }
        12 => vec![Mesh::tube(&(0..=52).map(|i| i as f32 / 52.0).map(|u| {
            let (s, c) = (u * 4.0 * TAU).sin_cos();
            vec3(0.066 * c, 0.016 + 0.170 * u, 0.066 * s)
        }).collect::<Vec<_>>(), &|_| 0.013, 6, &|_| hex(0x9FB4C2))],
        // The sole of a shoe, worn through at the heel.
        13 => {
            let foot = line(&[(-0.150, 0.0), (-0.135, -0.042), (-0.07, -0.046), (0.02, -0.036), (0.10, -0.058), (0.155, -0.030), (0.165, 0.018), (0.12, 0.052), (0.03, 0.044), (-0.07, 0.044), (-0.135, 0.040)]);
            vec![
                moved(plate(&foot, 0.013, 0.006, hex(0xF2A65A)), Vec3::ZERO, Quat::from_rotation_x(-PI * 0.5)),
                moved(plate(&disc(0.022, 12), 0.004, 0.002, hex(0xA8683A)), vec3(-0.10, 0.014, 0.0), Quat::from_rotation_x(-PI * 0.5)),
            ]
        }
        // Dough, two raisins; and a beak that is a piece of carrot.
        7 => {
            let f = |p: Vec3| {
                let cheeks = ellipsoid(vec3(p.x.abs(), p.y, p.z), vec3(0.085, 0.080, 0.035), vec3(0.062, 0.050, 0.055));
                smin(smin(ellipsoid(p, vec3(0.0, 0.115, 0.0), vec3(0.128, 0.115, 0.090)), cheeks, 0.03), ellipsoid(p, vec3(0.03, 0.235, 0.0), vec3(0.020, 0.040, 0.020)), 0.03)
            };
            let mut o = vec![Mesh::carve(&f, vec3(0.0, 0.11, 0.0), Vec3::ONE, 11, 0.05, &|p, _| hex(0xF7E3BF).lerp(hex(0xF0A890), (1.0 - (vec3(p.x.abs(), p.y, 0.0) - vec3(0.095, 0.080, 0.0)).length() / 0.040).clamp(0.0, 0.6)))];
            o.extend([(-0.050, 0.150), (0.046, 0.136)].map(|(x, y)| egg(vec3(x, y, 0.080), vec3(0.015, 0.019, 0.012), 5, 0x4A3428)));
            o
        }
        _ => vec![egg(Vec3::ZERO, vec3(0.042, 0.017, 0.030), 6, 0xF08A3C)],
    })
}
/// A slip of paper with a word on it, that has been glued on. Origin in its middle.
fn label(rig: &mut Rig, place: &Affine3A, word: &str, cam: &Cam) {
    // (Its frame is as wide on every board: so it is a large one, seen from afar.)
    let p = toys::at(place, vec3(0.0, -0.065, 0.0), Quat::IDENTITY, vec3(0.25, 0.25, 0.10));
    LABELS.with(|b| b.get_or_init(|| Board::new(vec2(0.58, 0.52), 0.0, Stuff::Paper)).draw(rig, &p, Side::Words(word, 0.34), Side::Bare, cam));
}

/// What people look like, cut out of a box: an arrow on a stick, 0.8 high, by the lower end of that. `foot`: it stands by itself.
pub fn arrow(rig: &mut Rig, place: &Affine3A, foot: bool, cam: &Cam) {
    put(0, rig, place, cam);
    if foot {
        put(1, rig, place, cam);
    }
}
/// How the ball of fluff looks.
#[derive(Clone, Copy)]
pub struct Fluff {
    /// So many times it has been added to, 1 to 12: with 6 it is old enough for a hat.
    pub rings: f32,
    /// Is this one of its eyes stuck on already? The one on the left of the picture has slid down by so much.
    pub eyes: [f32; 2],
    pub askew: f32,
    /// Pressed flat (below 1), or drawn high.
    pub squash: f32,
}
/// Half as wide as it is by then.
pub fn wide(rings: f32) -> f32 {
    BALL * (0.52 + 0.48 * (rings - 1.0) / 11.0)
}
/// It lies on `place`.
pub fn fluff(rig: &mut Rig, place: &Affine3A, f: &Fluff, cam: &Cam) {
    let r = wide(f.rings);
    let flat = 1.0 / f.squash.max(0.2).sqrt();
    let ball = toys::at(place, Vec3::Y * 0.97 * r * f.squash, Quat::IDENTITY, vec3(r * flat, r * f.squash, r * flat));
    put(2, rig, &ball, cam);
    for (i, at) in [vec3(0.36, 0.24, 0.93), vec3(-0.34, 0.24 - 0.30 * f.askew, 0.95)].into_iter().enumerate().filter(|(i, _)| f.eyes[*i] > 0.0) {
        let size = 0.34 * f.eyes[i] * [1.0, 0.84][i];
        put(3, rig, &toys::at(&ball, at, Quat::from_rotation_y(0.36 * at.x.signum()) * Quat::from_rotation_z([0.0, 2.2 * f.askew][i]), vec3(size, size, size * 0.4)), cam);
    }
    if f.rings >= 6.0 {
        // Its hat is an old bottle cap.
        souvenir::draw(3, rig, &toys::at(place, vec3(0.05 * r, (1.93 * f.squash + 0.14) * r, 0.0), Quat::from_rotation_z(-0.16) * Quat::from_rotation_x(-0.55), Vec3::splat(4.3 * r * 0.72)), cam);
    }
}

/// Thing 16 + k on its foot at `place`, within 0.34 each way.
#[optimize(size)]
pub fn draw(k: usize, rig: &mut Rig, place: &Affine3A, s: &Stir, cam: &Cam) {
    let t = s.t;
    let rocks = hold(t, 1.1, 0.04, 0.9) * (t * 3.0 * TAU).sin();
    // What drops: how far it has gone. It lies there until somebody pushes it back.
    let off = k!(t; 0.05 0, 0.38 1, 1.62 1, 1.95 0);
    let loose = |from: Vec3, turn: f32, to: Vec3, lies: Quat| {
        let hop = 0.05 * bump(part(0.38, 0.60, t)) + 0.05 * bump(part(1.62, 1.95, t));
        toys::at(place, from.lerp(to, off) + Vec3::Y * hop, Quat::from_rotation_z(turn).slerp(lies, off), Vec3::ONE)
    };
    let flat = Quat::from_rotation_x(-1.25);
    match k {
        0 => arrow(rig, &toys::at(place, Vec3::ZERO, Quat::from_rotation_z(0.12 * rocks), Vec3::splat(0.40)), true, cam),
        1 => fluff(rig, place, &Fluff { rings: s.rings.clamp(1, 12) as f32, eyes: [1.0; 2], askew: 1.0, squash: 1.0 + 0.20 * rocks }, cam),
        2 => {
            put(4, rig, place, cam);
            label(rig, &loose(vec3(-0.005, 0.180, 0.030), 0.10, vec3(0.05, 0.03, 0.15), flat * Quat::from_rotation_z(0.6)), "嘎", cam);
        }
        3 => {
            let size = place.transform_vector3(Vec3::X).length();
            put(6, rig, &toys::at(place, Vec3::ZERO, Quat::from_rotation_z(0.10 * rocks), Vec3::ONE), cam);
            let rolls = k!(t; 0.05 0, 0.30 1, 0.60 1.5, 1.4 1.5, 1.95 0);
            bar::pea(rig, cam, place.transform_point3(vec3(-0.105, 0.076, 0.0)), 1.0 * size, 0.4);
            bar::pea(rig, cam, place.transform_point3(vec3(0.105 + 0.05 * rolls, 0.076, 0.10 * rolls)), 0.88 * size, -3.0 * rolls);
        }
        4 => {
            put(8, rig, place, cam);
            toys::mug(rig, &toys::at(place, vec3(0.0, 0.026 + toys::MUG * 0.98, 0.0), Quat::from_rotation_z(PI + 0.05 * rocks), Vec3::splat(0.95)), 0.0, cam);
            label(rig, &loose(vec3(0.0, 0.150, 0.150), -0.09, vec3(-0.04, 0.03, 0.17), flat * Quat::from_rotation_z(-0.5)), "一", cam);
        }
        5 => {
            put(10, rig, place, cam);
            put(11, rig, &loose(vec3(0.0, 0.245, 0.0), 0.0, vec3(0.10, 0.062, 0.12), Quat::from_rotation_z(-1.75)), cam);
        }
        6 => {
            let up = 1.0 + 0.35 * rocks;
            put(12, rig, &toys::at(place, Vec3::ZERO, Quat::IDENTITY, vec3(1.0, up, 1.0)), cam);
            put(13, rig, &loose(vec3(0.0, 0.016 + 0.170 * up + 0.022, 0.0), 0.16, vec3(0.07, 0.03, 0.13), Quat::from_rotation_z(-0.05) * Quat::from_rotation_y(0.7)), cam);
        }
        _ => {
            let p = toys::at(place, Vec3::ZERO, Quat::IDENTITY, vec3(1.0 - 0.18 * rocks, 1.0 + 0.24 * rocks, 1.0));
            put(7, rig, &p, cam);
            put(5, rig, &toys::at(&p, vec3(0.004, 0.105, 0.100).lerp(vec3(0.02, 0.015, 0.14), off), Quat::from_rotation_z(-0.08 + 0.5 * off), Vec3::ONE), cam);
        }
    }
}

/// For the studio (acts/show.rs): all of them, magnified, and poked again and again. "4": this one.
pub fn display(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let one = with.parse::<usize>().ok();
    Box::new(move |rig, cam, t| {
        let s = Stir { t: (t - 1.0).rem_euclid(3.0), lit: true, wind: 0.0, duck: -1.0, rings: 1 + (t * 1.5) as u8 % 12 };
        for k in one.map_or(0..8, |k| k..k + 1) {
            let (x, y) = if one.is_some() { (0.0, 0.3) } else { ((k % 4) as f32 * 1.1 - 1.65, 1.35 - (k / 4) as f32 * 1.15) };
            draw(k, rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(2.6), Quat::from_rotation_y(0.35 * (0.8 * t).sin()), vec3(x, y, 0.0)), &s, cam);
        }
    })
}
