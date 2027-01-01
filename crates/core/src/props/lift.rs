//! A lift for one duck (acts/descend/lift.rs): a cabin of wood and brass that is only a little larger than it, with half doors, over which
//! one sees a face, and under which one sees feet; over its front a small window with a number, and on its roof a bell.
//!
//! Its own axes: the origin is the middle of its floor, and its front looks along +z.
use super::line::Line;
use super::toys::{self, lathe, moved, plate, round_rect};
use crate::canvas::MILK;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::lerp;
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::FRAC_PI_2;

const WOOD: u32 = 0xE0A46A;
const WALL: u32 = 0xA9683F;
const DOOR: u32 = 0xEDB77C;
const BRASS: u32 = 0xFFCB57;
const DARK: u32 = 0x4A2C22;
const LIT: u32 = 0xFFB23A;

/// Half as wide as its doorway, and half as deep as it is.
const WIDE: f32 = 0.88;
pub const DEEP: f32 = 0.74;
/// The top of its doors, in the middle; and of all of it.
const EDGE: f32 = 0.74;
pub const HIGH: f32 = 2.62;
/// The middle of its little window.
const SIGN: Vec3 = vec3(0.0, 2.25, DEEP + 0.085);

/// How it is just now.
#[derive(Clone, Copy)]
pub struct Look {
    /// Each of its doors: 0 open, 1 shut.
    pub shut: [f32; 2],
    /// Its light: 1 as it is, 0 off.
    pub lit: f32,
    /// The bars of the number that are on, as on a pocket calculator (from the top, with the clock, the one in the middle last).
    pub bars: u8,
    /// How far its bell has hopped.
    pub bell: f32,
}

/// The bars of 0 to 9.
pub const BARS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];

type Made = (Vec<Mesh>, Line);
thread_local!(static MADE: [OnceCell<Made>; 7] = const { [const { OnceCell::new() }; 7] });
const MAKES: [fn() -> Vec<Mesh>; 7] = [cabin, leaf, other, bell, bar, eye, tip];

#[inline(never)]
#[optimize(size)]
fn draw(k: usize, rig: &mut Rig, place: &Affine3A, lit: f32, paint: Paint, cam: &Cam) {
    MADE.with(|all| {
        let (parts, line) = all[k].get_or_init(|| {
            let parts = MAKES[k]();
            let line = Line::around(&parts.iter().collect::<Vec<_>>());
            (parts, line)
        });
        for m in parts {
            let mut m = m.clone();
            m.col.iter_mut().for_each(|c| *c *= lit);
            rig.add(&m, place, paint.clone(), cam);
        }
        // (What shines has no line.)
        if k < 4 || k == 6 {
            line.draw(rig, place, Vec3::splat(lit), cam);
        }
    });
}

#[inline(never)]
#[optimize(size)]
fn board(x: f32, y: f32, z: f32, rgb: u32, at: Vec3, turn: Quat) -> Mesh {
    moved(plate(&round_rect(vec2(x, y), (0.6 * x.min(y)).min(0.16), 4), z, 0.014, hex(rgb)), at, turn)
}
#[optimize(size)]
fn cabin() -> Vec<Mesh> {
    let (no, side, flat) = (Quat::IDENTITY, Quat::from_rotation_y(FRAC_PI_2), Quat::from_rotation_x(FRAC_PI_2));
    let (out, up) = (WIDE + 0.08, 1.08);
    let mut all = vec![
        board(out, up + 0.03, 0.03, WALL, vec3(0.0, up, -DEEP), no),
        board(out, DEEP, 0.045, WOOD, vec3(0.0, -0.045, 0.0), flat),
        board(out, DEEP, 0.045, WOOD, vec3(0.0, 2.14, 0.0), flat),
        // A rail to hold on to, where it cannot reach it.
        board(0.72, 0.026, 0.02, BRASS, vec3(0.0, 1.20, 0.07 - DEEP), no),
        board(out + 0.07, 0.20, 0.06, WOOD, vec3(0.0, SIGN.y, DEEP), no),
        board(out + 0.05, 0.05, 0.07, BRASS, vec3(0.0, -0.045, DEEP), no),
        board(0.30, 0.160, 0.02, BRASS, SIGN - Vec3::Z * 0.020, no),
        board(0.265, 0.125, 0.02, DARK, SIGN - Vec3::Z * 0.012, no),
    ];
    for m in [1.0, -1.0] {
        all.push(board(DEEP, up + 0.02, 0.035, WOOD, vec3(out * m, up, 0.0), side));
        // (And a window on either side, painted on as well.)
        for (r, rgb, by) in [(0.30, BRASS, 0.030), (0.235, WALL, 0.036)] {
            all.push(moved(plate(&toys::disc(r, 28), 0.02, 0.01, hex(rgb)), vec3((out + by) * m, 1.30, 0.0), side));
        }
        all.push(board(0.085, up + 0.04, 0.06, WOOD, vec3(out * m, up - 0.02, DEEP), no));
        all.push(board(0.045, 0.045, 0.03, BRASS, vec3((out - 0.02) * m, SIGN.y, DEEP + 0.06), no));
    }
    // It only goes down.
    all.push(moved(plate(&[vec2(-0.045, 0.03), vec2(0.0, -0.04), vec2(0.045, 0.03)], 0.004, 0.002, hex(LIT)), SIGN + vec3(-0.12, 0.0, 0.016), no));
    // Two buttons beside the door. It has never found out what they are for.
    all.extend([1.10, 0.97].map(|y| board(0.034, 0.034, 0.03, BRASS, vec3(out, y, DEEP + 0.06), no)));
    all
}
/// The right one, from its outer edge (x = 0) to the middle: its top swings down to there.
#[optimize(size)]
fn leaf() -> Vec<Mesh> {
    let top = |k: f32, by: f32| vec2(-WIDE * k, lerp(1.14, EDGE, k * k * (3.0 - 2.0 * k)) + by);
    let edge: Vec<Vec2> = (0..=7).map(|i| top(0.95 * i as f32 / 7.0, 0.0)).collect();
    let mut line = vec![vec2(-WIDE, 0.23), vec2(-WIDE + 0.03, 0.20), vec2(0.0, 0.20)];
    line.extend(&edge);
    line.push(vec2(-WIDE, EDGE - 0.05));
    let rail: Vec<Vec3> = edge.iter().map(|p| p.extend(0.012)).collect();
    let mut all = vec![plate(&line, 0.035, 0.016, hex(DOOR)), Mesh::tube(&rail, &|_| 0.034, 6, &|_| hex(BRASS))];
    // A porthole that is only painted on, and a handle.
    all.push(moved(plate(&toys::disc(0.155, 20), 0.02, 0.01, hex(BRASS)), vec3(-0.47, 0.54, 0.028), Quat::IDENTITY));
    all.push(moved(plate(&toys::disc(0.115, 20), 0.02, 0.01, hex(WALL)), vec3(-0.47, 0.54, 0.036), Quat::IDENTITY));
    all.push(board(0.020, 0.10, 0.02, BRASS, vec3(0.09 - WIDE, 0.50, 0.05), Quat::IDENTITY));
    all
}
#[optimize(size)]
fn other() -> Vec<Mesh> {
    leaf().iter().map(toys::mirrored).collect()
}
/// Somebody is in there.
#[optimize(size)]
fn eye() -> Vec<Mesh> {
    let dot = |r: f32, rgb: u32, at: Vec3| moved(plate(&toys::disc(r, 14), 0.006, 0.004, hex(rgb)), at, Quat::IDENTITY);
    vec![dot(0.026, 0x3A2218, Vec3::ZERO), dot(0.009, 0xFFFFFF, vec3(-0.007, 0.010, 0.004))]
}
/// Two of them, there on a piece of food (in its own axes). It looks to this side.
#[inline(never)]
#[optimize(size)]
pub fn eyes(rig: &mut Rig, place: &Affine3A, at: Vec2, side: f32, cam: &Cam) {
    for m in [1.0, -1.0] {
        draw(5, rig, &toys::at(place, vec3(at.x + 0.045 * m + 0.012 * side, at.y, 0.105), Quat::IDENTITY, Vec3::ONE), 1.0, Paint::GLOSSY, cam);
    }
}
/// Three feathers that lie over the edge of a door.
#[optimize(size)]
fn tip() -> Vec<Mesh> {
    let back = [vec2(0.0, 0.055), vec2(0.060, 0.045), vec2(0.105, 0.010), vec2(0.105, -0.06), vec2(-0.105, -0.06), vec2(-0.105, 0.010), vec2(-0.060, 0.045)];
    let back = back.iter().rev().copied().collect::<Vec<_>>();
    let mut all = vec![plate(&back, 0.037, 0.016, hex(MILK))];
    all.extend([-0.070, 0.0, 0.070].map(|x| board(0.046, 0.085, 0.035, MILK, vec3(x, -0.085 - 0.02 * (x == 0.0) as i32 as f32, 0.0), Quat::IDENTITY)));
    all
}
/// Somebody in there holds on to its doors with both of them. `k`: how much; `by`: they tremble.
#[inline(never)]
#[optimize(size)]
pub fn tips(rig: &mut Rig, place: &Affine3A, k: f32, by: f32, cam: &Cam) {
    for m in [1.0, -1.0] {
        let at = toys::at(place, vec3(0.50 * m, 1.00 + by * m, DEEP + 0.075), Quat::from_rotation_z(0.25 * m), vec3(1.15, 1.15 * k.max(0.01), 1.0));
        if k > 0.02 { draw(6, rig, &at, 1.0, Paint::SOFT, cam) }
    }
}
#[optimize(size)]
fn bell() -> Vec<Mesh> {
    let line = [(0.0, 0.0), (0.125, 0.0), (0.128, 0.022), (0.105, 0.065), (0.060, 0.098), (0.022, 0.108), (0.022, 0.135), (0.0, 0.145)].map(|p| vec2(p.0, p.1));
    vec![lathe(&line, 20, &|_| hex(BRASS))]
}
#[optimize(size)]
fn bar() -> Vec<Mesh> {
    vec![plate(&round_rect(vec2(0.046, 0.0125), 0.012, 2), 0.004, 0.002, hex(LIT))]
}

/// `place`: from its own axes to the stage.
#[optimize(size)]
pub fn lift(rig: &mut Rig, place: &Affine3A, l: &Look, cam: &Cam) {
    let dim = lerp(0.45, 1.0, l.lit);
    draw(0, rig, place, dim, Paint::GENTLE, cam);
    for (i, m) in [1.0f32, -1.0].into_iter().enumerate() {
        // (Open it is pushed together like a concertina, behind its post.)
        let wide = vec3(lerp(0.10, 1.0, l.shut[i]), 1.0, 1.0);
        draw(1 + i, rig, &toys::at(place, vec3(WIDE * m, 0.0, DEEP - 0.01 * m), Quat::IDENTITY, wide), dim, Paint::GENTLE, cam);
    }
    draw(3, rig, &toys::at(place, vec3(0.0, SIGN.y + 0.19 + l.bell, DEEP - 0.05), Quat::from_rotation_z(2.0 * l.bell), Vec3::ONE), dim, Paint::SATIN, cam);
    let shines = Paint { glow: 0.9, ..Paint::GENTLE };
    let mid = SIGN + vec3(0.07, 0.0, 0.016);
    for (i, (x, y, up)) in [(0.0, 1.0, 0.0), (1.0, 0.5, 1.0), (1.0, -0.5, 1.0), (0.0, -1.0, 0.0), (-1.0, -0.5, 1.0), (-1.0, 0.5, 1.0), (0.0, 0.0, 0.0)].into_iter().enumerate() {
        if l.bars >> i & 1 == 1 {
            draw(4, rig, &toys::at(place, mid + vec3(0.053 * x, 0.088 * y, 0.0), Quat::from_rotation_z(FRAC_PI_2 * up), vec3(1.0 - 0.12 * up, 1.0, 1.0)), 1.0, shines.clone(), cam);
        }
    }
}
