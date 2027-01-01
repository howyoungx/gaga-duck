//! What it tells the hour with (acts/daily/chime.rs): a cuckoo's door that is just as wide as its beak, a clock for its head, and a stick
//! to beat its belly with. All of them are far too small, and it does not see that.
use super::line::Line;
use super::toys::{self, disc, lathe, moved, plate, round_rect};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::{FRAC_PI_2, TAU};

const WOOD: u32 = 0xD69A62;
const DARK: u32 = 0x8A5836;
const ROOF: u32 = 0xE9695A;
const LEAF: u32 = 0x86BF8E;
const CREAM: u32 = 0xFFF6E2;
/// Half as wide and half as high is the hole for its beak.
pub const HOLE: Vec2 = vec2(0.255, 0.165);
/// How high the middle of its clock is, above its head.
const DIAL: Vec3 = vec3(0.0, 0.150, 0.085);

/// Pieces that move together, with a line around them.
type Made = (Vec<Mesh>, Line);
thread_local!(static MADE: [OnceCell<Made>; 5] = const { [const { OnceCell::new() }; 5] });
const MAKES: [fn() -> Vec<Mesh>; 5] = [frame, leaf, hut, hand, stick];

#[inline(never)]
fn draw(k: usize, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    MADE.with(|all| {
        let (parts, line) = all[k].get_or_init(|| {
            let parts = MAKES[k]();
            let line = Line::around(&parts.iter().collect::<Vec<_>>());
            (parts, line)
        });
        toys::add(rig, parts, place, Paint::SATIN, cam);
        line.draw(rig, place, Vec3::ONE, cam);
    });
}

/// A board: half of it each way, where, and how it lies.
#[inline(never)]
fn board(x: f32, y: f32, z: f32, rgb: u32, at: Vec3, turn: f32) -> Mesh {
    moved(plate(&round_rect(vec2(x, y), 0.3 * x.min(y), 2), z, 0.008, hex(rgb)), at, Quat::from_rotation_z(turn))
}
#[optimize(size)]
fn frame() -> Vec<Mesh> {
    let (x, y) = (HOLE.x + 0.024, HOLE.y + 0.024);
    let mut all = vec![board(0.028, y + 0.02, 0.030, WOOD, vec3(x, 0.0, 0.0), 0.0), board(0.028, y + 0.02, 0.030, WOOD, vec3(-x, 0.0, 0.0), 0.0), board(x + 0.06, 0.026, 0.050, DARK, vec3(0.0, -y, 0.0), 0.0)];
    all.push(moved(plate(&[vec2(-x, 0.0), vec2(x, 0.0), vec2(0.0, 0.155)], 0.024, 0.008, hex(WOOD)), Vec3::Y * (y - 0.01), Quat::IDENTITY));
    all.extend([1.0, -1.0].map(|m| board(0.195, 0.026, 0.058, ROOF, vec3(0.165 * m, y + 0.092, 0.0), -0.50 * m)));
    // Number one: that is its address.
    all.push(moved(plate(&disc(0.042, 14), 0.012, 0.006, hex(CREAM)), vec3(0.0, y + 0.055, 0.030), Quat::IDENTITY));
    all
}
/// It hangs at its left edge.
#[optimize(size)]
fn leaf() -> Vec<Mesh> {
    let half = HOLE.x * 0.5;
    vec![board(half, HOLE.y, 0.012, LEAF, vec3(half, 0.0, 0.0), 0.0), board(0.014, 0.014, 0.020, CREAM, vec3(2.0 * half - 0.035, 0.0, 0.010), 0.0)]
}
#[optimize(size)]
fn hut() -> Vec<Mesh> {
    let wall = [vec2(-0.150, 0.0), vec2(0.150, 0.0), vec2(0.150, 0.220), vec2(0.0, 0.345), vec2(-0.150, 0.220)];
    let mut all = vec![moved(plate(&wall, 0.075, 0.010, hex(WOOD)), Vec3::ZERO, Quat::IDENTITY), board(0.185, 0.020, 0.100, DARK, Vec3::Y * 0.006, 0.0)];
    all.extend([1.0, -1.0].map(|m| board(0.135, 0.021, 0.105, ROOF, vec3(0.098 * m, 0.290, 0.0), -0.69 * m)));
    all.push(moved(lathe(&[vec2(0.0, -0.01), vec2(0.108, -0.01), vec2(0.108, 0.006), vec2(0.098, 0.010), vec2(0.0, 0.010)], 24, &|i| hex(if i < 3 { DARK } else { CREAM })), DIAL - Vec3::Z * 0.005, Quat::from_rotation_x(FRAC_PI_2)));
    all
}
/// It points up from where it is fastened.
fn hand() -> Vec<Mesh> {
    vec![board(0.010, 0.036, 0.004, 0x5B3A22, Vec3::Y * 0.028, 0.0)]
}
/// It is held at its origin, and its head is up.
#[optimize(size)]
fn stick() -> Vec<Mesh> {
    let ball = [(0.0, -0.062), (0.034, -0.056), (0.058, -0.030), (0.064, 0.0), (0.058, 0.030), (0.034, 0.056), (0.0, 0.062)].map(|p| vec2(p.0, p.1));
    vec![Mesh::tube(&[vec3(0.0, -0.05, 0.0), vec3(0.0, LONG, 0.0)], &|_| 0.017, 8, &|_| hex(WOOD)), moved(lathe(&ball, 18, &|_| hex(ROOF)), Vec3::Y * LONG, Quat::IDENTITY)]
}
/// From the wing to the middle of its head.
pub const LONG: f32 = 0.27;

/// The door, around the middle of its hole. `open`: 0 shut, 1 both of its leaves have flown open.
pub fn door(rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam) {
    draw(0, rig, place, cam);
    for m in [1.0f32, -1.0] {
        let hinge = Quat::from_rotation_y(if m > 0.0 { std::f32::consts::PI } else { 0.0 } - 2.0 * m * -open);
        draw(1, rig, &toys::at(place, vec3(HOLE.x * m, 0.0, 0.015), hinge, Vec3::ONE), cam);
    }
}
/// The clock on its head shows this hour. (So late it is always: on the dot.)
pub fn clock(rig: &mut Rig, place: &Affine3A, hour: f32, cam: &Cam) {
    draw(2, rig, place, cam);
    for (turn, long) in [(hour / 12.0, 1.0), (0.0, 1.45)] {
        draw(3, rig, &toys::at(place, DIAL + Vec3::Z * 0.012, Quat::from_rotation_z(-turn * TAU), vec3(1.0, long, 1.0)), cam);
    }
}
pub fn beater(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    draw(4, rig, place, cam);
}
