//! What there is in that school: a blackboard on two legs, a pile of books for whoever is too small, slips of paper, a satchel, and a hat out
//! of cardboard.
use crate::canvas::{capsule, circle, ink, melt, round_box, Canvas};
use crate::mesh::Mesh;
use crate::props::board::{Board, Side, Stuff};
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::text;
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};

/// The blackboard; a slip of paper; and a certificate.
pub const SLATE: Vec2 = vec2(0.98, 0.74);
pub const SLIP: Vec2 = vec2(0.52, 0.46);
pub const SHEET: Vec2 = vec2(1.24, 0.60);
/// How high the books are; how high the hat.
pub const BOOKS: f32 = 0.30;

pub struct Kit {
    slate: Board,
    slip: Board,
    sheet: Board,
}
impl Kit {
    pub fn new() -> Kit {
        Kit { slate: Board::new(SLATE, 0.0, Stuff::Wood), slip: Board::new(SLIP, 0.0, Stuff::Paper), sheet: Board::new(SHEET, 0.0, Stuff::Paper) }
    }
    /// `words`: "*3" is the picture with that number.
    #[optimize(size)]
    pub fn slate(&self, rig: &mut Rig, cam: &Cam, at: Vec3, turn: Vec3, size: f32, words: &str) {
        if size > 0.02 {
            let front = |c: &mut Canvas, fine: f32| chalk(c, fine, words);
            let back = |c: &mut Canvas, fine: f32| chalk(c, fine, "？");
            self.slate.draw(rig, &place(at, turn, size), Side::Drawn(words, &front), Side::Drawn("？", &back), cam);
        }
    }
    /// The legs it stands on.
    #[optimize(size)]
    pub fn legs(&self, rig: &mut Rig, cam: &Cam, at: Vec3, size: f32) {
        thread_local!(static MADE: (Mesh, Line) = {
            let mut m = Mesh::default();
            for x in [-1.0f32, 1.0] {
                m.append(&Mesh::tube(&[vec3(0.36 * x, 1.10, 0.0), vec3(0.39 * x, 0.55, 0.0), vec3(0.43 * x, 0.02, 0.0)], &|_| 0.034, 8, &|_| hex(0xC99B62)));
            }
            m.refresh();
            let line = Line::around(&[&m]);
            (m, line)
        });
        MADE.with(|(m, line)| put(rig, cam, m, line, Paint::SATIN, &place(at, Vec3::ZERO, size)));
    }
    pub fn slip(&self, rig: &mut Rig, cam: &Cam, at: Vec3, turn: Vec3, size: f32, words: &str) {
        if size > 0.02 {
            self.slip.draw(rig, &place(at, turn, size), if words.is_empty() { Side::Bare } else { Side::Words(words, 0.30) }, Side::Bare, cam);
        }
    }
    /// `sealed`: the stamp has been on it.
    #[optimize(size)]
    pub fn sheet(&self, rig: &mut Rig, cam: &Cam, at: Vec3, turn: Vec3, size: f32, words: &str, sealed: bool) {
        if size <= 0.02 {
            return;
        }
        let name = format!("{words}{}", if sealed { "！" } else { "" });
        let draw = |c: &mut Canvas, fine: f32| {
            let (big, small) = words.split_once('\n').unwrap_or((words, ""));
            let red = |a| ink(0xD9483B, a);
            let mid = |c: &mut Canvas, x: f32, y: f32, size: f32, col, w: &str| {
                let wide = text::measure(w, size * fine).x;
                text::write_heavy(c, vec2(x * fine - 0.5 * wide, y * fine), size * fine, col, w);
            };
            mid(c, 0.48, 0.22, 0.25, red(1.0), big);
            mid(c, 0.62, 0.45, 0.120, ink(0x5A3A1E, 1.0), small);
            if sealed {
                let at = vec2(1.02, 0.215) * fine;
                c.shape(at, 0.2 * fine, red(0.85), |p| (circle(p, 0.125 * fine)).abs() - 0.013 * fine);
                mid(c, 1.02, 0.215, 0.14, red(0.85), "准");
            }
        };
        self.sheet.draw(rig, &place(at, turn, size), Side::Drawn(&name, &draw), Side::Bare, cam);
    }
}

/// `turn`: nodding, turned, leaning.
pub fn place(at: Vec3, turn: Vec3, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(0.001)), Quat::from_euler(EulerRot::YXZ, turn.y, turn.x, turn.z), at)
}
#[inline(never)]
fn put(rig: &mut Rig, cam: &Cam, m: &Mesh, line: &Line, paint: Paint, place: &Affine3A) {
    if place.matrix3.x_axis.length() > 0.02 {
        rig.add(m, place, paint, cam);
        line.draw(rig, place, Vec3::ONE, cam);
    }
}
fn boxed(p: Vec3, half: Vec3, r: f32) -> f32 {
    let q = p.abs() - half + r;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
}

const WHITE: u32 = 0xFFFBEF;
/// Green slate in its wooden frame, and chalk on it.
#[optimize(size)]
fn chalk(c: &mut Canvas, f: f32, words: &str) {
    let (w, mid) = (ink(WHITE, 0.96), vec2(c.w as f32, c.h as f32) * 0.5);
    c.shape(mid, f, ink(0x3F6B57, 1.0), |p| round_box(p, (SLATE * 0.5 - 0.075) * f, 0.05 * f));
    let Some(k) = words.strip_prefix('*') else {
        let size = (0.36 * f).min((SLATE.x - 0.24) * f / text::measure(words, 1.0).x);
        text::write_heavy(c, mid - Vec2::X * 0.5 * text::measure(words, size).x, size, w, words);
        return;
    };
    let pen = 0.013 * f;
    let v = |x: f32, y: f32| vec2(x, y) * f;
    let orange = ink(0xFFB45C, 1.0);
    let dot = |c: &mut Canvas, x: f32, y: f32| c.shape(mid + v(x, y), 0.05 * f, w, |p| circle(p, 0.020 * f));
    let bar = |c: &mut Canvas, a: Vec2, b: Vec2, r: f32, col| c.shape(mid, f, col, |p| capsule(p, a, b, r));
    match k {
        // A duck, all belly.
        "0" | "8" => {
            c.shape(mid, f, w, |p| melt(circle(p - v(0.0, 0.07), 0.155 * f), circle(p - v(0.0, -0.07), 0.13 * f), 0.05 * f).abs() - pen);
            bar(c, v(0.0, -0.20), v(0.04, -0.245), pen, w);
            if k == "0" {
                dot(c, -0.06, -0.09);
                dot(c, 0.06, -0.09);
                c.shape(mid + v(0.0, -0.035), 0.1 * f, orange, |p| circle(p * vec2(0.55, 1.0), 0.026 * f));
            } else {
                // Nobody is at home there.
                bar(c, v(-0.085, -0.09), v(-0.035, -0.09), pen, w);
                bar(c, v(0.085, -0.09), v(0.035, -0.09), pen, w);
                c.shape(mid + v(0.0, -0.025), 0.1 * f, orange, |p| circle(p * vec2(0.8, 1.0), 0.030 * f));
                bar(c, v(0.035, 0.0), v(0.035, 0.05), pen, ink(0xA9DBF2, 1.0));
            }
        }
        // A goose, all neck.
        "1" => {
            c.shape(mid, f, w, |p| melt((p / f - vec2(-0.05, 0.12)).length() * 0.9 * f - 0.12 * f, capsule(p, v(0.05, 0.10), v(0.07, -0.16), 0.045 * f), 0.05 * f).abs() - pen);
            bar(c, v(0.14, -0.165), v(0.21, -0.15), 0.022 * f, orange);
            dot(c, 0.075, -0.17);
        }
        // What it says: one beak, wide open.
        "2" => {
            bar(c, v(-0.24, -0.02), v(-0.03, -0.12), 0.036 * f, orange);
            bar(c, v(-0.24, 0.04), v(-0.03, 0.14), 0.036 * f, orange);
            for y in [-1.0, 0.0, 1.0] {
                bar(c, v(0.06, 0.055 * y), v(0.23, 0.15 * y), pen, w);
            }
        }
        "3" => c.shape(mid, f, w, |p| circle(p, 0.18 * f).abs() - pen),
        "4" => c.shape(mid, f, w, |p| round_box(p, v(0.17, 0.17), 0.01 * f).abs() - pen),
        // It has been put down there, and has given way.
        "5" => {
            c.shape(mid, f, w, |p| melt(melt(circle(p - v(-0.14, 0.07), 0.09 * f), circle(p - v(0.0, 0.0), 0.12 * f), 0.08 * f), circle(p - v(0.15, 0.08), 0.08 * f), 0.08 * f).abs() - pen);
            bar(c, v(0.0, -0.24), v(0.0, -0.17), pen, w);
        }
        // You there, before the glass.
        "6" => {
            bar(c, v(0.0, -0.20), v(0.0, 0.10), 0.030 * f, orange);
            bar(c, v(-0.12, 0.02), v(0.0, 0.16), 0.030 * f, orange);
            bar(c, v(0.12, 0.02), v(0.0, 0.16), 0.030 * f, orange);
        }
        // The teacher, by himself.
        _ => {
            c.shape(mid, f, w, |p| circle(p - v(0.0, -0.05), 0.15 * f).abs() - pen);
            dot(c, -0.06, -0.06);
            dot(c, 0.06, -0.06);
            c.shape(mid + v(0.0, -0.01), 0.1 * f, orange, |p| circle(p * vec2(1.0, 0.8), 0.022 * f));
            bar(c, v(-0.12, 0.12), v(0.12, 0.12), 0.022 * f, ink(0xF59BA6, 1.0));
            bar(c, v(0.07, 0.12), v(0.10, 0.20), 0.022 * f, ink(0xF59BA6, 1.0));
        }
    }
}

type Made = (Mesh, Line);
fn made(m: Mesh) -> Made {
    let line = Line::around(&[&m]);
    (m, line)
}
#[optimize(size)]
pub fn books(rig: &mut Rig, cam: &Cam, at: Vec3, size: f32) {
    thread_local!(static MADE: Made = {
        let mut m = Mesh::default();
        for (y, half, turn, colour) in [(0.05, 0.30, 0.06, 0xE58A6Bu32), (0.15, 0.27, -0.16, 0x7FB2C9), (0.25, 0.25, 0.10, 0xF2C75C)] {
            let one = Mesh::carve(&|p| boxed(p, vec3(half, 0.05, 0.20), 0.018), Vec3::ZERO, vec3(1.0, 0.2, 0.7), 7, 0.02, &|p, _| hex(if p.y.abs() < 0.028 && p.x > -half + 0.03 { WHITE } else { colour }));
            let q = Quat::from_rotation_y(turn);
            let (pos, nrm) = (one.pos.iter().map(|p| q * *p + Vec3::Y * y).collect(), one.nrm.iter().map(|n| q * *n).collect());
            m.append(&Mesh { pos, nrm, ..one });
        }
        made(m)
    });
    MADE.with(|(m, line)| put(rig, cam, m, line, Paint::SOFT, &place(at, Vec3::ZERO, size)));
}
/// The origin is where it is carried.
#[optimize(size)]
pub fn satchel(rig: &mut Rig, cam: &Cam, at: &Affine3A) {
    thread_local!(static MADE: Made = {
        let mut m = Mesh::carve(&|p| boxed(p, vec3(0.23, 0.18, 0.075), 0.06), Vec3::ZERO, vec3(1.0, 0.8, 0.35), 9, 0.04, &|p, n| {
            let flap = p.y > -0.02 - 0.04 * (1.0 - (p.x / 0.23).powi(2)) && n.z > -0.3;
            hex(if (p - vec3(0.0, -0.05, 0.08)).length() < 0.04 { 0xF9DE8C } else if flap { 0xE2685C } else { 0xC9524A })
        });
        m.pos.iter_mut().for_each(|p| p.y -= 0.26);
        let arch: Vec<Vec3> = (0..=8).map(|i| { let (s, c) = (i as f32 / 8.0 * std::f32::consts::PI).sin_cos(); vec3(0.09 * c, 0.09 * s - 0.09, 0.0) }).collect();
        m.append(&Mesh::tube(&arch, &|_| 0.018, 6, &|_| hex(0xC9524A)));
        made(m)
    });
    MADE.with(|(m, line)| put(rig, cam, m, line, Paint::SATIN, at));
}
/// Cardboard with a thread. Its own axes: under the middle of its rim.
#[optimize(size)]
pub fn hat(rig: &mut Rig, cam: &Cam, at: &Affine3A) {
    thread_local!(static MADE: Made = {
        let card = hex(0xD3A56C);
        let mut m = Mesh::carve(&|p| (vec2(p.x, p.z).length() - 0.23).max(p.y.abs() - 0.08), Vec3::ZERO, vec3(1.0, 0.4, 1.0), 9, 0.03, &|_, _| card * 0.86);
        m.pos.iter_mut().for_each(|p| p.y += 0.08);
        let mut top = Mesh::carve(&|p| boxed(Quat::from_rotation_y(0.62) * p, vec3(0.31, 0.022, 0.31), 0.02), Vec3::ZERO, vec3(1.0, 0.1, 1.0), 9, 0.02, &|_, _| card);
        top.pos.iter_mut().for_each(|p| p.y += 0.17);
        m.append(&top);
        let red = |_: f32| hex(0xE2685C);
        m.append(&Mesh::tube(&[vec3(0.0, 0.20, 0.0), vec3(0.16, 0.21, 0.15), vec3(0.27, 0.18, 0.25), vec3(0.28, 0.02, 0.27)], &|_| 0.014, 6, &red));
        m.append(&Mesh::tube(&[vec3(0.28, 0.03, 0.27), vec3(0.28, -0.07, 0.27)], &|t| 0.022 + 0.018 * t, 7, &red));
        made(m)
    });
    MADE.with(|(m, line)| put(rig, cam, m, line, Paint::SOFT, at));
}
