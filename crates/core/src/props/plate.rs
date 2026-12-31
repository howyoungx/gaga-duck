//! Its door plate, with two wheels of words, and the hammer that belongs to it.
use super::board::{Board, Side, Stuff};
use super::line::Line;
use super::toys::{self, join, lathe, moved, plate, round_rect};
use crate::canvas::{capsule, ink, round_box, tone, Canvas};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::text;
use crate::town::words::{FIRST, SECOND};
use glam::{vec2, vec3, Affine3A, Mat2, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// How large the board is; how far above and below its middle the two wheels are, and half of what is seen of each.
pub const SIZE: Vec2 = vec2(1.10, 0.62);
pub const APART: f32 = 0.132;
const HALF: [Vec2; 2] = [vec2(0.500, 0.118), vec2(0.345, 0.118)];
const LETTER: f32 = 0.20;
/// From one word of a wheel to the next.
pub const ROW: f32 = 0.23;
/// So far it goes into the ground: its post.
pub const POST: f32 = 0.15;
/// The handle of the hammer.
pub const HANDLE: f32 = 0.40;

/// How the wheels stand: which word, and how far on the way to the next one; and how flat somebody has hit each of them (1: as it is).
#[derive(Clone, Copy, PartialEq)]
pub struct Wheels {
    pub at: [f32; 2],
    pub flat: [f32; 2],
}

/// The word that is seen there, and there are so many of them on a wheel.
pub fn word(wheel: usize, at: f32) -> u16 {
    (at.round() as i32).rem_euclid(all(wheel).len() as i32) as u16
}
fn all(wheel: usize) -> &'static [&'static str] {
    [FIRST, SECOND][wheel]
}

/// `fine`: pixels for a duck unit.
fn face(c: &mut Canvas, fine: f32, w: &Wheels) {
    let mid = vec2(c.w as f32, c.h as f32) * 0.5;
    for i in 0..2 {
        let half = (HALF[i] * fine).round();
        let mut slot = Canvas::new(2 * half.x as usize, 2 * half.y as usize);
        let (light, dark) = (tone(0xFFF8E6), tone(0xC79A63));
        for y in 0..slot.h {
            // Round as a drum: it turns away above and below.
            let v = (y as f32 + 0.5) / half.y - 1.0;
            let c = light.lerp(dark, 0.85 * v.abs().powi(4) + if v < 0.0 { 0.12 * v * v } else { 0.0 });
            (0..slot.w).for_each(|x| slot.put(x, y, c));
        }
        // Its teeth, left and right.
        for (x, k) in [-1.0f32, 1.0].into_iter().flat_map(|x| (-3..=3).map(move |k| (x, k))) {
            let y = (k as f32 + w.at[i].rem_euclid(1.0)) * ROW / 3.0;
            slot.shape(half + vec2(x * (half.x - 0.012 * fine), y * fine), 0.05 * fine, ink(0xC58E54, 0.9), |p| capsule(p, vec2(-0.012, 0.0) * fine, vec2(0.012, 0.0) * fine, 0.008 * fine));
        }
        for k in [-1, 0, 1] {
            let at = w.at[i].round() + k as f32;
            let s = all(i)[word(i, at) as usize];
            let size = LETTER.min(0.93 / s.chars().count() as f32) * fine;
            let y = half.y + (w.at[i] - at) * ROW * fine;
            text::write_rimmed(&mut slot, vec2(half.x, y), size, ink([0x6B3414, 0xA8431F][i], 1.0), ink(0xFFFFFF, 0.6), s);
        }
        let (at, k) = (mid + vec2(0.0, [-1.0, 1.0][i] * APART * fine), w.flat[i]);
        let half = half * vec2(1.0 + 0.04 * (1.0 - k), k);
        c.shape(at, half.x + 6.0, ink(0x5A2E10, 1.0), |p| round_box(p, half + 0.018 * fine, 0.05 * fine * k));
        c.place(&slot, vec2(slot.w as f32, slot.h as f32) * 0.5, at, Mat2::from_diagonal(vec2(1.0, k)), 1.0);
        c.shape(at, half.x + 0.1 * fine, ink(0x8A4E22, 1.0), |p| round_box(p, half + 0.006 * fine, 0.045 * fine * k).abs() - 0.012 * fine);
    }
    // Two screws beside the lower one.
    for x in [-1.0, 1.0] {
        let at = mid + vec2(x * 0.445, APART) * fine;
        c.shape(at, 0.06 * fine, ink(0x9C6A34, 1.0), |p| p.length() - 0.030 * fine);
        c.shape(at, 0.06 * fine, ink(0xFFE0A0, 1.0), |p| p.length() - 0.021 * fine);
        c.shape(at, 0.06 * fine, ink(0x8A4E22, 1.0), |p| capsule(p, vec2(-0.012, 0.008 * x) * fine, vec2(0.012, -0.008 * x) * fine, 0.005 * fine));
    }
}

type Made = (Vec<Mesh>, Line);
struct Kit {
    board: Board,
    post: Made,
    hammer: Made,
}
thread_local!(static KIT: Kit = Kit::make());

fn lined(all: Vec<Mesh>) -> Made {
    let line = Line::around(&all.iter().collect::<Vec<_>>());
    (all, line)
}
fn show((all, line): &Made, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    all.iter().for_each(|m| rig.add(m, place, Paint::SATIN, cam));
    line.draw(rig, place, Vec3::ONE, cam);
}
impl Kit {
    #[optimize(size)]
    fn make() -> Kit {
        let post = plate(&[vec2(0.0, -POST), vec2(0.055, -POST + 0.07), vec2(0.055, 0.04), vec2(-0.055, 0.04), vec2(-0.055, -POST + 0.07)], 0.022, 0.012, hex(0xC98F58));
        // Its head goes up and down, its handle to the right.
        let l = |all: &[(f32, f32)]| all.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>();
        let head = lathe(&l(&[(0.0, -0.13), (0.070, -0.13), (0.088, -0.115), (0.088, -0.075), (0.066, -0.055), (0.066, 0.055), (0.088, 0.075), (0.088, 0.115), (0.070, 0.13), (0.0, 0.13)]), 20, &|i| hex(if (3..=6).contains(&i) { 0xC2452F } else { 0xEF6B4E }));
        let handle = moved(plate(&round_rect(vec2(HANDLE * 0.5, 0.030), 0.028, 4), 0.026, 0.022, hex(0xF0C68A)), vec3(HANDLE * 0.5, 0.0, 0.0), Quat::IDENTITY);
        let grip = moved(plate(&round_rect(vec2(0.055, 0.036), 0.02, 3), 0.032, 0.02, hex(0x6FB7C8)), vec3(HANDLE - 0.075, 0.0, 0.0), Quat::IDENTITY);
        Kit { board: Board::new(SIZE, 0.0, Stuff::Wood), post: lined(vec![join(vec![post])]), hammer: lined(vec![head, handle, grip]) }
    }
}

/// Its own origin is under the middle of its lower edge, its front looks along +z. `post`: so much of that is still to be seen (0 to 1).
pub fn draw(rig: &mut Rig, place: &Affine3A, w: &Wheels, post: f32, cam: &Cam) {
    KIT.with(|k| {
        if post > 0.02 {
            show(&k.post, rig, &toys::at(place, vec3(0.0, 0.0, -0.03), Quat::IDENTITY, vec3(1.0, post, 1.0)), cam);
        }
        // (While it stands still it is painted once.)
        let name = format!("plate {:.2} {:.2} {:.2} {:.2}", w.at[0], w.at[1], w.flat[0], w.flat[1]);
        k.board.draw(rig, place, Side::Drawn(&name, &|c, fine| face(c, fine, w)), Side::Words("不在", 0.30), cam);
    });
}
/// What it keeps from the ground.
pub fn shade(c: &mut Canvas, place: &Affine3A, cam: &Cam) {
    KIT.with(|k| k.board.shade(c, place, cam));
}
/// Its head is at `head`, and whoever holds it holds it at `grip`.
pub fn hammer(rig: &mut Rig, head: Vec3, grip: Vec3, size: f32, cam: &Cam) {
    let x = (grip - head).normalize_or(Vec3::X);
    let y = (Vec3::Y - x * x.y).normalize_or(-Vec3::X * x.y.signum());
    let place = Affine3A::from_mat3_translation(glam::Mat3::from_cols(x, y, x.cross(y)) * size, head);
    KIT.with(|k| show(&k.hammer, rig, &place, cam));
}

/// For the turntable of acts/show.rs.
pub fn show_all(rig: &mut Rig, cam: &Cam, t: f32) {
    let turn = Quat::from_rotation_y((t * 0.9).sin() * PI);
    draw(rig, &Affine3A::from_rotation_translation(turn, vec3(0.0, 0.2, 0.0)), &Wheels { at: [t, t * 0.5], flat: [1.0; 2] }, 1.0, cam);
    hammer(rig, vec3(0.0, 1.4, 0.0), Vec3::new(0.0, 1.4, 0.0) + Quat::from_rotation_z(FRAC_PI_2 * t.sin()) * Vec3::X, 1.0, cam);
}
