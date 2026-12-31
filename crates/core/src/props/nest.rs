//! Its corner, and what stands in it: a wooden box that lies on its side, a jar for its peas, a paper windmill, a blanket, small flags.
//! All else it has from other places, and there it is larger: here everything fits into a third of a duck unit.
//!
//! The box: its own origin is on the ground under its middle, its open side looks along +z.
use super::bar::{self, Bar, Plate};
use super::board::{Board, Side, Stuff};
use super::bundle;
use super::line::Line;
use super::toys::{self, disc, join, lathe, moved, plate, round_rect, sheet};
use super::tub::{self, Tub, TUB};
use super::{egg, souvenir};
use crate::acts::keys::k;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::util::{bump, hold, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How wide it is, how high, how deep; and its boards.
pub const WIDE: f32 = 0.96;
pub const HIGH: f32 = 0.62;
const DEEP: f32 = 0.34;
const THICK: f32 = 0.05;
/// How high the jar is; so many peas are seen in it at most.
pub const JAR: f32 = 0.30;
pub const FULL: u32 = 14;
/// Where things stand: on top, left; inside, left and right; and the jar.
pub const SPOTS: [Vec3; 4] = [vec3(-0.23, HIGH, 0.0), vec3(-0.215, THICK, 0.02), vec3(0.215, THICK, 0.02), vec3(0.27, HIGH, 0.0)];
/// A poke at one of its things is over after so many seconds.
pub const STIRS: f32 = 2.4;

/// Pieces of one colour each, and the line around them.
pub(super) type Made = (Vec<Mesh>, Line);
struct Kit {
    crate_box: Made,
    glass: Made,
    shine: Mesh,
    blanket: Made,
    mill: Made,
    sails: Made,
    flags: [Made; 3],
}
thread_local! {
    static KIT: Kit = Kit::make();
    static WASH: OnceCell<Tub> = const { OnceCell::new() };
    static DOOR: OnceCell<Board> = const { OnceCell::new() };
}

pub(super) fn lined(all: Vec<Mesh>) -> Made {
    let line = Line::around(&all.iter().collect::<Vec<_>>());
    (all, line)
}
pub(super) fn show((all, line): &Made, rig: &mut Rig, place: &Affine3A, paint: &Paint, cam: &Cam) {
    all.iter().for_each(|m| rig.add(m, place, paint.clone(), cam));
    line.draw(rig, place, Vec3::ONE, cam);
}

impl Kit {
    #[optimize(size)]
    fn make() -> Kit {
        let (wood, light, dark) = (hex(0xE2B47C), hex(0xEFC791), hex(0xB98350));
        // A board: half as wide, as high and as thick as it is, where, and turned how.
        let slab = |x: f32, y: f32, z: f32, at: Vec3, turn: Quat, c: Vec3| moved(plate(&round_rect(vec2(x, y), 0.022, 2), z, 0.012, c), at, turn);
        let (lies, stands) = (Quat::from_rotation_x(FRAC_PI_2), Quat::from_rotation_y(FRAC_PI_2));
        let (t, w, d) = (THICK * 0.5, WIDE * 0.5, DEEP * 0.5);
        let inner = HIGH * 0.5 - THICK;
        let nail = |x: f32, y: f32| moved(plate(&disc(0.013, 8), 0.006, 0.004, dark), vec3(x, y, d + 0.004), Quat::IDENTITY);
        let boards = vec![
            slab(w - t, 0.125, 0.012, vec3(0.0, THICK + 0.125, -d + 0.02), Quat::IDENTITY, shaded(wood, 0.42)),
            slab(w - t, 0.125, 0.012, vec3(0.0, THICK + 0.385, -d + 0.02), Quat::IDENTITY, shaded(wood, 0.52)),
            slab(d - 0.01, inner + 0.01, t, vec3(t - w, HIGH * 0.5, 0.0), stands, wood),
            slab(d - 0.01, inner + 0.01, t, vec3(w - t, HIGH * 0.5, 0.0), stands, wood),
            slab(d - 0.03, inner + 0.01, 0.012, vec3(0.0, HIGH * 0.5, 0.0), stands, shaded(wood, 0.85)),
            slab(w, d, t, vec3(0.0, t, 0.0), lies, light),
            slab(w + 0.012, d + 0.008, t, vec3(0.0, HIGH - t, 0.0), lies, light),
            join([(t - w, t), (w - t, t), (t - w, HIGH - t), (w - t, HIGH - t)].map(|p| nail(p.0, p.1)).to_vec()),
        ];
        // The jar: of glass one sees its foot, its brim, and what is behind the peas.
        let r = 0.118;
        let line = |all: &[(f32, f32)]| all.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>();
        let foot = lathe(&line(&[(0.0, 0.0), (r - 0.02, 0.0), (r, 0.012), (r, 0.030), (r - 0.01, 0.032), (0.0, 0.034)]), 20, &|_| hex(0xA9D3D6));
        let brim = lathe(&line(&[(r - 0.026, JAR - 0.045), (r - 0.008, JAR - 0.040), (r - 0.002, JAR - 0.020), (r - 0.010, JAR), (r - 0.028, JAR), (r - 0.034, JAR - 0.02), (r - 0.028, JAR - 0.040)]), 20, &|_| hex(0xC4E6E6));
        let back = sheet(&[0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 1.0], 1, &|u, v| {
            let (s, c) = (PI * u).sin_cos();
            vec3(-c * (r - 0.008), 0.03 + v * (JAR - 0.07), -s * (r - 0.008))
        }, &|_, _| hex(0xDDF1EF));
        let whole = lathe(&line(&[(r - 0.02, 0.0), (r, 0.012), (r, JAR - 0.06), (r - 0.02, JAR - 0.04), (r - 0.008, JAR - 0.02), (r - 0.012, JAR)]), 20, &|_| hex(0x7FB4B8));
        let glass = (vec![foot, brim, back], Line::around(&[&whole]));
        let shine = sheet(&[0.0, 0.5, 1.0], 1, &|u, v| {
            let (s, c) = (2.20 + 0.13 * u).sin_cos();
            vec3(c, 0.0, s) * (r + 0.002) + Vec3::Y * (0.13 + 0.08 * v)
        }, &|_, _| Vec3::splat(1.0));
        // A round blanket, folded thick, with a hem. (It is seen nearly from the side: flat, it would be nothing but a line.)
        let cloth = lathe(&line(&[(0.0, 0.0), (0.56, 0.0), (0.585, 0.008), (0.585, 0.011)]), 44, &|_| hex(0xE98C7C));
        let hem = lathe(&line(&[(0.588, 0.010), (0.600, 0.018), (0.600, 0.028), (0.588, 0.036)]), 44, &|_| hex(0xFFE9C9));
        let ring = lathe(&line(&[(0.585, 0.035), (0.580, 0.048), (0.550, 0.058), (0.0, 0.060)]), 44, &|_| hex(0xF09C8A));
        // The windmill: a stick on a round foot, and four sails of paper.
        let stick = Mesh::tube(&[Vec3::ZERO, vec3(0.0, 0.29, 0.0)], &|_| 0.012, 8, &|_| hex(0xFFF3DC));
        let base = lathe(&line(&[(0.0, 0.0), (0.075, 0.0), (0.080, 0.012), (0.060, 0.030), (0.0, 0.036)]), 18, &|_| hex(0xC98F58));
        let sail = |i: usize| {
            let k = i as f32 * FRAC_PI_2;
            let (c, deep) = if i.is_multiple_of(2) { (hex(0xFF8B73), hex(0xD9604A)) } else { (hex(0x6FC3E8), hex(0x3E97C0)) };
            let turn = Quat::from_rotation_z(k) * Quat::from_rotation_x(-0.22);
            let half = |all: &[(f32, f32)], z: f32, c: Vec3| moved(plate(&line(all), 0.005, 0.003, c), turn * vec3(0.0, 0.0, z), turn);
            join(vec![half(&[(0.0, 0.0), (0.165, 0.012), (0.120, 0.118)], 0.0, c), half(&[(0.0, 0.0), (0.120, 0.118), (0.052, 0.088)], 0.004, deep)])
        };
        let pin = moved(plate(&disc(0.026, 12), 0.012, 0.008, hex(0xFFC63D)), vec3(0.0, 0.0, 0.016), Quat::IDENTITY);
        // Flags for what it has learnt.
        let flag = |rgb: u32| {
            let cloth = plate(&line(&[(-0.042, 0.0), (0.0, -0.100), (0.042, 0.0)]), 0.006, 0.004, hex(rgb));
            let spot = moved(plate(&disc(0.014, 10), 0.004, 0.002, hex(0xFFFDF8)), vec3(0.0, -0.030, 0.006), Quat::IDENTITY);
            lined(vec![cloth, spot])
        };
        Kit {
            crate_box: lined(boards),
            glass,
            shine,
            blanket: lined(vec![cloth, hem, ring]),
            mill: lined(vec![stick, base]),
            sails: lined((0..4).map(sail).chain([pin]).collect()),
            flags: [0x7ED08A, 0x5CC4F0, 0xF0705C].map(flag),
        }
    }
}

/// The box by itself, with the certificates (`flags`, bit by bit) on its edge.
pub fn draw(rig: &mut Rig, place: &Affine3A, flags: u8, cam: &Cam) {
    KIT.with(|k| {
        show(&k.crate_box, rig, place, &Paint::SOFT, cam);
        for (i, f) in k.flags.iter().enumerate().filter(|(i, _)| flags >> i & 1 == 1) {
            show(f, rig, &toys::at(place, vec3(-0.10 + 0.10 * i as f32, HIGH - 0.015, DEEP * 0.5 + 0.022), Quat::from_rotation_z([0.06, -0.05, 0.08][i]), Vec3::ONE), &Paint::SOFT, cam);
        }
    });
}
/// Lies under the box. `t`: seconds since somebody has poked it: it curls up on one side.
pub fn blanket(rig: &mut Rig, place: &Affine3A, t: f32, cam: &Cam) {
    let lift = 0.10 * hold(t, 0.5, 0.12, 0.35);
    KIT.with(|k| show(&k.blanket, rig, &toys::at(place, vec3(0.0, 0.55 * lift, 0.04), Quat::from_rotation_z(-lift), vec3(1.0, 1.0, 0.44)), &Paint::SOFT, cam));
}
/// Its jar, with so many peas in it. `t`: seconds since it was shaken.
pub fn jar(rig: &mut Rig, place: &Affine3A, peas: u32, t: f32, cam: &Cam) {
    let shakes = hold(t, 0.75, 0.05, 0.4) * (t * 5.0 * TAU).sin();
    let place = *place * Affine3A::from_rotation_z(0.16 * shakes);
    KIT.with(|k| {
        show(&k.glass, rig, &place, &Paint::GLOSSY, cam);
        rig.add(&k.shine, &place, Paint::SOFT, cam);
    });
    for i in 0..peas.min(FULL) {
        let (row, n) = (i / 5, i as f32);
        let round = Vec2::from_angle(n * TAU / 5.0 + 0.6 * row as f32 + 0.3) * if row == 2 { 0.050 } else { 0.064 };
        let hops = 0.05 * hold(t, 0.8, 0.05, 0.4) * (t * 9.0 + n * 1.9).sin().abs();
        bar::pea(rig, cam, place.transform_point3(vec3(round.x, 0.070 + 0.056 * row as f32 + 0.004 * (n * 2.3).sin() + hops, round.y)), PEA, n + 6.0 * shakes);
    }
}
/// So large is a pea here.
pub const PEA: f32 = 0.48;

/// What has been done to a thing.
#[derive(Clone, Copy)]
pub struct Stir {
    /// Seconds since somebody poked it: more than `STIRS`, and it is at rest.
    pub t: f32,
    /// The lamp is on. The door plate shows its back.
    pub lit: bool,
    /// How far the windmill has turned.
    pub wind: f32,
    /// On which side of it the duck is.
    pub duck: f32,
    /// So many times it has added to its ball of fluff.
    pub rings: u8,
}

/// One of its things (grow/mod.rs has the numbers), on its foot at `place`.
#[optimize(size)]
pub fn thing(rig: &mut Rig, place: &Affine3A, no: u8, s: &Stir, cam: &Cam) {
    let t = s.t;
    let sized = |k: f32| toys::at(place, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(k));
    let hop = |high: f32| high * bump(part(0.0, 0.34, t)) + 0.4 * high * bump(part(0.34, 0.58, t));
    let rocks = |much: f32| much * hold(t, 1.0, 0.04, 0.8) * (t * 3.2 * TAU).sin();
    match no {
        1 => {
            // It hides in its pot, waits, and is there again.
            let up = k!(t; 0 1, 0.14 0.05, 0.85 0.05, 1.05 1.16, 1.25 0.94, 1.45 1);
            let p = sized(0.56);
            toys::pot(rig, &p, 1.0, cam);
            let grown = toys::at(&p, Vec3::Y * (toys::EARTH - 0.004), Quat::IDENTITY, vec3(up.sqrt(), up, up.sqrt()));
            let (top, size) = toys::plant(rig, &grown, 7.0, 0.03 + rocks(0.06), cam);
            toys::bloom(rig, &(top * Affine3A::from_scale(Vec3::splat(size))), 0, smooth(0.3, 1.0, up), cam);
        }
        2 => toys::mug(rig, &toys::at(place, vec3(-0.025, hop(0.05), 0.0), Quat::from_rotation_z(rocks(0.10)), Vec3::splat(0.92)), 1.0, cam),
        3 => toys::snow_duck(rig, &toys::at(place, Vec3::ZERO, Quat::from_rotation_z(rocks(0.12)) * Quat::from_rotation_y(-0.25 * s.duck), Vec3::splat(0.84)), cam),
        4 => bundle::lamp(rig, &toys::at(place, Vec3::ZERO, Quat::from_rotation_z(rocks(0.10)), Vec3::splat(0.55)), s.lit as u8 as f32, cam),
        5 => {
            // It rolls to the edge, and somebody puts his foot there.
            let way = s.duck * 0.10 * k!(t; 0 0, 0.55 1, 0.75 0.8, 1.4 0.8, 1.9 0);
            let (_, turn, at) = place.to_scale_rotation_translation();
            let size = place.transform_vector3(Vec3::X).length();
            let b = Bar { size: 0.185 * size, ..Bar::new(at + turn * vec3(way, 0.068, 0.0) * size, rocks(0.10), 0.30, 0.0) };
            b.draw(rig, cam);
            for end in [-1.0, 1.0] {
                Plate::of(1).draw(rig, cam, &b, end, 0, 14.0 * way);
            }
        }
        6 => {
            let open = k!(t; 0 0, 0.25 1, 1.35 1, 1.65 0);
            let wink = k!(t; 0.55 0, 0.65 1, 0.95 1, 1.05 0);
            let turn = Quat::from_rotation_y(0.62 * (1.0 - open));
            let p = toys::at(place, vec3(0.03 * (1.0 - open), 0.156, 0.13 * open), turn, Vec3::splat(0.56));
            let how = [1.42 - 0.62 * open, toys::SHUT * (1.0 - open)];
            toys::book(rig, &p, how, Vec2::ZERO, [wink, 0.0], 3, cam);
            toys::book_line(rig, &p, how, 3, cam);
        }
        7 => {
            let p = toys::at(place, vec3(0.0, hop(0.04), 0.0), Quat::from_rotation_z(rocks(0.12)), vec3(0.18, 0.24, 0.15));
            WASH.with(|w| w.get_or_init(|| Tub::new(TUB)).draw(rig, &p, true, cam));
            tub::water(rig, &p, &TUB, tub::WATER, cam);
        }
        8 => toys::duck_egg(rig, &toys::at(place, Vec3::ZERO, Quat::from_rotation_z(rocks(0.22)) * Quat::from_rotation_y(k!(t; 0 0, 0.5 2.6, 1.5 2.6, 1.9 0)), Vec3::splat(0.56)), 0, None, cam),
        10 => KIT.with(|k| {
            show(&k.mill, rig, place, &Paint::SOFT, cam);
            show(&k.sails, rig, &toys::at(place, vec3(0.0, 0.29, 0.030), Quat::from_rotation_z(-s.wind + 0.3), Vec3::ONE), &Paint::SOFT, cam);
        }),
        11 => {
            // It turns once around itself, and says something else for a while.
            let turn = PI * (k!(t; 0 0, 0.35 1, 1.6 1, 1.95 2));
            let p = toys::at(place, vec3(0.0, 0.01 + hop(0.03), 0.0), Quat::from_rotation_y(turn), Vec3::ONE);
            DOOR.with(|d| d.get_or_init(|| Board::new(vec2(0.37, 0.23), 0.0, Stuff::Wood)).draw(rig, &p, Side::Words("GAGA", 0.115), Side::Words("不在", 0.115), cam));
        }
        12 => egg::cap(rig, &toys::at(place, vec3(0.0, 0.01 + hop(0.05), 0.0), Quat::from_rotation_z(0.10 + rocks(0.15)), Vec3::splat(0.20)), cam),
        16..=23 if crate::grow::later::READY => super::later::draw(no as usize - 16, rig, place, s, cam),
        24..=31 if super::gifts::READY => super::gifts::draw(no as usize - 24, rig, place, cam),
        _ if no >= 32 => souvenir::draw(no as usize - 32, rig, &toys::at(place, vec3(0.0, 0.155 + hop(0.12), 0.0), Quat::from_rotation_z(rocks(0.15)), Vec3::splat(0.95)), cam),
        _ => {}
    }
}
