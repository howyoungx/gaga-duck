//! What it needs to ski: two short boards, a pair of goggles, the long end of a scarf, and snow. Snow comes as lumps
//! that lie, fly and stick, as dust, and as a coat all over it.
use super::dress::{net, sweep};
use super::line::Line;
use super::toys::snow;
use crate::canvas::{circle, ink, Canvas, Ink};
use crate::light;
use crate::look;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Part, Rig};
use crate::util::{lerp, smooth};
use glam::{vec2, vec3, Affine3A, Mat3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

const CORAL: u32 = 0xE0604C;
const CREAM: u32 = 0xFFF3DC;
const NAVY: u32 = 0x33405F;

/// So far before the middle of its foot the tip of a board is, and so high.
const TIP: Vec3 = vec3(0.30, 0.10, 0.62);

#[optimize(size)]
fn add(rig: &mut Rig, pieces: &[(Mesh, Paint)], line: &Line, place: &Affine3A, cam: &Cam) {
    for (m, paint) in pieces {
        rig.add(m, place, paint.clone(), cam);
    }
    line.draw(rig, place, Vec3::ONE, cam);
}

/// What is made once, and the line around it: a board, its goggles.
struct Thing(Vec<(Mesh, Paint)>, Line);
// (Kept for good, as the picture of it is wanted again every time.)
thread_local!(static GEAR: &'static [Thing; 2] = Box::leak(Box::new([a_board(), some_goggles()])));
#[optimize(size)]
#[inline(never)]
fn thing(pieces: Vec<(Mesh, Paint)>) -> Thing {
    let line = Line::around(&[&pieces[0].0, &pieces[1].0]);
    Thing(pieces, line)
}

#[optimize(size)]
#[inline(never)]
fn a_board() -> Thing {
    let m = sweep(40, 14, false, &|u| {
        let (tip, end) = ((u - 0.66).max(0.0) / 0.34, 1.0 - (2.0 * u - 1.0).abs().powi(7));
        let at = vec3(0.0, -0.022 + 0.15 * tip * tip + 0.03 * (0.12 - u).max(0.0) / 0.12, lerp(-0.50, 0.66, u));
        (at, Vec3::X * 0.150 * end.sqrt().max(0.05), vec3(0.0, 1.0, -0.8 * tip) * 0.030 * end.sqrt().max(0.3))
    }, &|u, side| {
        let band = (0.80..0.88).contains(&u) || (0.10..0.17).contains(&u) || side.abs() < 0.30 && (0.17..0.80).contains(&u);
        hex(if band { CREAM } else { CORAL })
    });
    let strap: Vec<Vec3> = (0..9).map(|i| (i as f32 / 8.0 * PI).sin_cos()).map(|(s, c)| vec3(0.165 * c, 0.125 * s.powf(0.7) - 0.02, 0.10)).collect();
    thing(vec![(m, Paint::SATIN), (Mesh::tube(&strap, &|_| 0.030, 8, &|_| hex(NAVY)), Paint::SATIN)])
}

/// Under one of its feet (0: on the right of the picture). Returns where its tip is on the stage.
#[optimize(size)]
pub fn board(rig: &mut Rig, cam: &Cam, i: usize, size: f32) -> Vec3 {
    let ski = &GEAR.with(|g| *g)[0];
    let (hook, side) = ([Hook::FootL, Hook::FootR][i], [1.0, -1.0][i]);
    let foot = rig.hook(hook) * Affine3A::from_translation(vec3(0.30 * side, 0.0, 0.0) - rig.rest(hook) * vec3(1.0, 1.0, 0.0) - Vec3::Z * rig.rest(hook).z);
    add(rig, &ski.0, &ski.1, &(foot * Affine3A::from_scale(Vec3::splat(size))), &cam.worn());
    foot.transform_point3(vec3(0.0, TIP.y, TIP.z))
}

/// On its skin at rest: at this height, and so far round its head (0: before us).
#[optimize(size)]
#[inline(never)]
fn on(y: f32, a: f32, out: f32) -> Vec3 {
    let way = vec3(a.sin(), 0.0, a.cos());
    let mut r = 1.3;
    for _ in 0..40 {
        r -= 0.9 * look::skin(Vec3::Y * y + way * r);
    }
    Vec3::Y * y + way * (r + out)
}
/// So high is the middle of its goggles.
const MID: f32 = 1.285;
/// Their rim, all the way round: wide, with round corners, and a place for the beak.
#[optimize(size)]
#[inline(never)]
fn rim(t: f32) -> Vec2 {
    let (s, c) = t.sin_cos();
    let a = 0.98 * c.signum() * c.abs().powf(0.72);
    let notch = 0.105 * (-(a / 0.24).powi(2)).exp() * (-s).max(0.0);
    vec2(a, 0.222 * s.signum() * s.abs().powf(0.70) + notch)
}
#[optimize(size)]
#[inline(never)]
fn some_goggles() -> Thing {
    let lens = net(44, 9, false, &|i, j| {
        let (r, q) = (j as f32 / 8.0, rim(i as f32 / 44.0 * TAU));
        let y = q.y * r;
        // The sky is in it, and below that the evening.
        let (low, high) = (hex(0xFFC27A).lerp(hex(0xFF7FA0), smooth(-0.22, -0.06, y)), hex(0x3E63E0));
        (on(MID + y, q.x * r, 0.085 + 0.045 * (1.0 - r * r)), low.lerp(high, smooth(-0.12, 0.17, y)))
    });
    let frame = sweep(64, 9, true, &|u| {
        let (q, next) = (rim(u * TAU), rim(u * TAU + 0.02));
        let (p, along) = (on(MID + q.y, q.x, 0.070), on(MID + next.y, next.x, 0.070) - on(MID + q.y, q.x, 0.070));
        let out = vec3(p.x, 0.0, p.z).normalize();
        (p, along.cross(out).normalize_or(Vec3::Y) * 0.040, out * 0.052)
    }, &|_, _| hex(NAVY));
    let strap = sweep(40, 8, false, &|u| {
        let a = lerp(0.95, TAU - 0.95, u);
        (on(MID, a, 0.020), Vec3::Y * 0.062, vec3(a.sin(), 0.0, a.cos()) * 0.022)
    }, &|_, side| hex(if side.abs() < 0.45 { CORAL } else { NAVY }));
    let mut all = vec![(frame, Paint::SATIN), (strap, Paint::SOFT), (lens, Paint::GLOSSY)];
    for (a, long) in [(0.50, 0.17), (0.64, 0.10)] {
        let line = [-1.0, 0.0, 1.0].map(|k| on(MID + 0.075 + 0.5 * k * long, a + 0.55 * k * long, 0.118));
        all.push((Mesh::tube(&line, &|u| 0.016 * (u * PI).sin().max(0.25), 6, &|_| Vec3::ONE), Paint { glow: 0.6, ..Paint::GENTLE }));
    }
    thing(all)
}
/// How its goggles are moved when they are pushed up onto its forehead (1), and askew. In its own axes at rest.
#[optimize(size)]
#[inline(never)]
pub fn lifted(up: f32, askew: f32) -> Affine3A {
    let hinge = vec3(0.0, 1.27, -0.22);
    Affine3A::from_translation(hinge) * Affine3A::from_rotation_z(askew) * Affine3A::from_rotation_x(-0.50 * up) * Affine3A::from_scale(vec3(1.0, 1.0, 1.0 - 0.06 * up)) * Affine3A::from_translation(-hinge)
}
#[optimize(size)]
pub fn goggles(rig: &mut Rig, cam: &Cam, up: f32, askew: f32, size: f32) {
    let worn = &GEAR.with(|g| *g)[1];
    // (It shrinks towards its lens: else it goes into its head, and only an edge of it still looks out.)
    let (cam, mid) = (&cam.worn(), vec3(0.0, MID, 0.76));
    let own = Affine3A::from_mat3_translation(Mat3::from_diagonal(Vec3::splat(size)), mid * (1.0 - size));
    let place = rig.snug(Hook::Crown) * Affine3A::from_translation(-rig.rest(Hook::Crown)) * lifted(up, askew) * own;
    add(rig, &worn.0, &worn.1, &place, cam);
}

/// The long end of its scarf: from here, blown that way (so long it is), at this moment.
#[optimize(size)]
pub fn tail(rig: &mut Rig, cam: &Cam, from: Vec3, way: Vec2, t: f32, size: f32) {
    let (long, along) = (way.length() * size, way.normalize_or(Vec2::NEG_Y));
    let side = along.perp();
    let m = sweep(26, 8, false, &|u| {
        let wave = 0.11 * u * (u * 5.5 - t * 15.0).sin();
        let p = along * (long * u) + side * wave;
        let wide = lerp(0.055, 0.115, smooth(0.0, 0.5, u)) * if u >= 1.0 || u <= 0.0 { 0.55 } else { 1.0 } * size;
        let turn = 0.5 * (u * 5.5 - t * 15.0).cos() * u;
        (from + p.extend(-0.10 * u), (side * turn.cos()).extend(turn.sin()) * wide, vec3(0.0, 0.0, 0.028 * size))
    }, &|u, _| hex(0xD96A55).lerp(hex(0xF6E3C6), smooth(0.15, 0.35, (u * TAU * 2.6 + 0.5).sin())));
    Line::around(&[&m]).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, &cam.worn());
    rig.add(&m, &Affine3A::IDENTITY, Paint::SOFT, &cam.worn());
}

/// Snow all over it, where `much` says so (0 to 1, for a spot of it at rest). Goggles and beak look out of that.
#[optimize(size)]
pub fn coat(rig: &mut Rig, cam: &Cam, much: &dyn Fn(Vec3) -> f32) {
    let cam = &cam.worn();
    for part in [Part::Skin, Part::WingL, Part::WingR] {
        let rest = rig.flesh(part).pos.clone();
        let mut m = rig.flesh(part).clone();
        m.pos = rig.now(part, cam).collect();
        m.refresh();
        for (i, q) in rest.iter().enumerate() {
            let lump = 0.5 + 0.25 * ((q.x * 9.0 + 1.0).sin() * (q.y * 10.0).sin() + (q.x * 6.0 - q.y * 7.0 + q.z * 8.0).sin());
            let round = |c: Vec2, r: Vec2| smooth(0.7, 1.25, ((vec2(q.x, q.y) - c) / r).length()).max(smooth(0.25, 0.0, q.z));
            let face = round(vec2(0.0, 1.28), vec2(0.66, 0.28)).min(round(vec2(0.0, 1.06), vec2(0.34, 0.13)));
            let thick = lerp(0.05, 0.11 + 0.12 * lump, face);
            let up = m.nrm[i];
            m.pos[i] += up * lerp(-0.07, thick, much(*q));
            m.col[i] = snow(Vec3::Y * (0.6 + 0.5 * up.y + 0.25 * lump), 1.35);
        }
        m.refresh();
        let mut line = Line::around(&[&m]).toned(Vec3::new(0.62, 0.78, 1.0));
        line.rim = true;
        rig.add(&m, &Affine3A::IDENTITY, Paint::SOFT, cam);
        line.draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
    }
}

/// Something round in one colour: with a sharp edge (`soft` is 1 pixel), or a mere breath.
#[optimize(size)]
#[inline(never)]
fn round(c: &mut Canvas, mid: Vec2, r: f32, soft: f32, tone: Ink) {
    c.shape(mid, r + soft, tone, |p| circle(p, r) / soft);
}
/// Lumps of snow in the picture (x, y, how large: pixels). Where they touch they are one: one line runs around all of them.
#[optimize(size)]
#[inline(never)]
pub fn lumps(c: &mut Canvas, unit: f32, all: &[Vec3]) {
    let pen = 1.1 * light::pen(unit);
    for (rgb, a, size, more, up) in [(0x86A6C8, 0.85, 1.0, pen, 0.0), (0xC9DFF4, 1.0, 1.0, 0.0, 0.0), (0xFCFEFF, 1.0, 0.80, 0.0, 0.17)] {
        for q in all {
            round(c, q.truncate() - vec2(0.6, 1.0) * (up * q.z), q.z * size + more, 1.0, ink(rgb, a * (q.z / 0.8).min(1.0)));
        }
    }
}
/// Snow as fine as dust.
#[optimize(size)]
#[inline(never)]
pub fn dust(c: &mut Canvas, mid: Vec2, r: f32, a: f32) {
    if r > 1.0 {
        round(c, mid, 0.62 * r, 0.75 * r, ink(0xE3EFFB, a));
    }
}
