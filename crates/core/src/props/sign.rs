//! A thick little board of wood on a short stick, with a few big words: it holds it up for people.
use crate::canvas::{ink, round_box, tone, Canvas};
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::text;
use crate::util::smooth;
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

/// Its measures in duck units. Its own axes: the stick stands on their origin, the words look along +z.
pub const WIDE: f32 = 1.56;
pub const HIGH: f32 = 0.74;
pub const THICK: f32 = 0.09;
/// So much of the stick is seen below the board.
pub const STICK: f32 = 0.15;
const ROUND: f32 = 0.17;
/// How far its round edge reaches in from the side.
const EDGE: f32 = 0.05;

pub struct Sign {
    board: Mesh,
    stick: Mesh,
    /// Its words, painted for the size on the screen: the last few.
    kept: RefCell<Vec<(String, u32, Rc<Texture>)>>,
}

impl Sign {
    pub fn new() -> Self {
        let wood = |t: f32| shaded(hex(0xC98A4B).lerp(hex(0xA9692F), t), 0.9 - 0.45 * smooth(0.15, 0.5, t));
        let line: Vec<Vec3> = (0..=24).map(|i| vec3(0.0, i as f32 / 24.0 * (STICK + 0.48), -THICK * 0.5 - 0.02)).collect();
        let round = |t: f32| 0.054 * (1.0 - (1.0 - t.min(1.0 - t) / 0.05).max(0.0).powi(2)).max(0.12).sqrt();
        Sign { board: board(), stick: Mesh::tube(&line, &round, 12, &wood), kept: RefCell::default() }
    }

    /// `place`: from its own axes to the stage. `words`: one or two lines.
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, words: &str, cam: &Cam) {
        rig.add(&self.stick, place, Paint::SATIN, cam);
        rig.add(&self.board, place, Paint { skin: Some(self.skin(words, cam.unit)), ..Paint::SOFT }, cam);
    }

    fn skin(&self, words: &str, unit: f32) -> Rc<Texture> {
        // A little finer than the screen, in steps: it swells and shrinks now and then.
        let step = ((unit * 1.15 / 64.0).ln() / 1.25f32.ln()).ceil();
        let fine = (64.0 * 1.25f32.powf(step)).round();
        let mut all = self.kept.borrow_mut();
        match all.iter().position(|k| k.0 == words && k.1 == fine as u32) {
            // The one just shown is the last to be thrown away: the rig knows a picture by its address, and the next one
            // could get the same.
            Some(i) => all[i..].rotate_left(1),
            None => {
                if all.len() > 2 {
                    all.remove(0);
                }
                all.push((words.into(), fine as u32, Rc::new(paint(words, fine))));
            }
        }
        all[all.len() - 1].2.clone()
    }
}

/// The outline of the board, so far inside its edge: the same number of spots for every distance, going round to the left.
fn outline(inset: f32) -> Vec<(Vec2, Vec2)> {
    const ARC: usize = 6;
    let mid = vec2(WIDE, HIGH) * 0.5 - ROUND.max(inset);
    let r = (ROUND - inset).max(0.0);
    let mut o = Vec::new();
    for (k, s) in [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)].into_iter().enumerate() {
        for i in 0..=ARC {
            let a = (k as f32 + i as f32 / ARC as f32) * FRAC_PI_2;
            let d = Vec2::from_angle(a);
            o.push((mid * s + d * r, d));
        }
        // Spots along the straight side that follows.
        let next = mid * [vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0)][k];
        let d = Vec2::from_angle((k + 1) as f32 * std::f32::consts::FRAC_PI_2);
        let n = if k % 2 == 0 { 7 } else { 3 };
        for i in 1..n {
            o.push(((mid * s).lerp(next, i as f32 / n as f32) + d * r, d));
        }
    }
    o
}

/// The front is painted with the upper half of the picture, the back with the lower one.
fn board() -> Mesh {
    let mut m = Mesh::default();
    let n = outline(0.0).len();
    for back in [false, true] {
        let side = if back { -1.0 } else { 1.0 };
        // From the middle of the plate over its round edge to the brim, where both halves meet: how far in, how far out,
        // and how much it faces sideways.
        let bulge = |d: f32| if back { 0.0 } else { 0.012 * smooth(EDGE, 0.24, d) };
        let mut rings: Vec<(f32, f32, f32)> = [HIGH * 0.5, 0.26, 0.17, 0.10, EDGE + 0.012].iter().map(|&d| (d, THICK * 0.5 + bulge(d), if back { 0.0 } else { 0.05 * smooth(0.24, EDGE, d) })).collect();
        rings.extend((0..=4).map(|i| {
            let (s, c) = (i as f32 / 4.0 * FRAC_PI_2).sin_cos();
            (EDGE * (1.0 - s), THICK * 0.5 * c, s)
        }));
        for (k, &(inset, z, out)) in rings.iter().enumerate() {
            for (p, d) in outline(inset) {
                m.pos.push(vec3(p.x, p.y + STICK + HIGH * 0.5, z * side));
                m.nrm.push((d * out).extend((1.0 - out * out).max(0.0).sqrt() * side));
                // The edge is darker wood; below it is in the shade.
                m.col.push(Vec3::ONE.lerp(vec3(0.62, 0.50, 0.40), out) * (1.0 - 0.25 * out * (-d.y).max(0.0)));
                let (u, v) = (p.x / WIDE * side, p.y / HIGH);
                m.uv.push(vec2(0.5 + u, 0.5 - side * 0.25 - v * 0.5));
            }
            for i in 0..if k > 0 { n } else { 0 } {
                let end = m.pos.len() - 2 * n;
                let (a, b) = ((end + i) as u32, (end + (i + 1) % n) as u32);
                let (c, d) = (a + n as u32, b + n as u32);
                m.idx.extend(if back { [a, d, c, a, b, d] } else { [a, c, d, a, d, b] });
            }
        }
    }
    m
}

/// `fine`: pixels of the picture for one duck unit.
fn paint(words: &str, fine: f32) -> Texture {
    let (w, h) = ((WIDE * fine).round() as usize, (HIGH * fine).round() as usize);
    let mut rgb = Vec::with_capacity(w * h * 6);
    for back in [false, true] {
        let mut c = Canvas::new(w, h);
        wood(&mut c, fine, back);
        let mid = vec2(w as f32, h as f32) * 0.5;
        if back {
            for (l, x) in [("背", -0.34), ("面", 0.34)] {
                write(&mut c, mid + vec2(x, 0.0) * fine, 0.20 * fine, l);
            }
        } else {
            front(&mut c, mid, fine, words);
        }
        rgb.extend(c.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
    }
    Texture::new(w, h * 2, &rgb, WIDE)
}

fn front(c: &mut Canvas, mid: Vec2, fine: f32, words: &str) {
    let lines: Vec<&str> = words.split('\n').collect();
    let wide = lines.iter().map(|l| text::measure(l, 1.0).x).fold(0.5, f32::max);
    // As big as fits between the wings. Figures are narrow.
    let most = if lines.len() > 1 { 0.32 } else if words.is_ascii() { 0.60 } else { 0.42 };
    let size = (1.26 / wide).min(most) * fine;
    for (i, l) in lines.iter().enumerate() {
        let y = (i as f32 - (lines.len() - 1) as f32 * 0.5) * size * 1.02;
        write(c, mid + Vec2::Y * y, size, l);
    }
}

/// Letters burnt into the wood, with light on their lower brim.
fn write(c: &mut Canvas, mid: Vec2, size: f32, words: &str) {
    text::write_rimmed(c, mid, size, ink(0x5A2E10, 1.0), ink(0xFFE6BC, 0.9), words);
}

/// Honey-coloured wood: long veins that follow each other and bend around a knot.
fn wood(c: &mut Canvas, fine: f32, back: bool) {
    let (light, dark, vein) = (tone(0xF6CF97), tone(0xE9B473), tone(0xC4813F));
    let half = vec2(c.w as f32, c.h as f32) * 0.5;
    let turn = if back { -1.0 } else { 1.0 };
    for y in 0..c.h {
        for x in 0..c.w {
            let p = (vec2(x as f32 + 0.5, y as f32 + 0.5) - half) / fine;
            let q = vec2(p.x * turn, p.y);
            let knot = (q - vec2(-0.52, 0.17)) / vec2(0.17, 0.055);
            let v = q.y + (q.x * 3.6).sin() * 0.022 + (q.x * 1.3 + 1.0).sin() * 0.035 + 0.040 * (-knot.length_squared()).exp() * knot.y.signum();
            let line = 1.0 - ((v / 0.068).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let some = 0.5 + 0.5 * (q.x * 2.6 + (v / 0.068).floor() * 2.4).sin();
            let colour = light.lerp(dark, smooth(-0.4, 0.4, p.y));
            let edge = round_box(p, vec2(WIDE, HIGH) * 0.5, ROUND);
            let rim = smooth(-0.075, -0.045, edge);
            let colour = colour.lerp(vein, smooth(0.62, 1.0, line) * (0.10 + 0.22 * some)).lerp(tone(0xC98645), rim * 0.75);
            c.put(x, y, colour);
        }
    }
}

/// For the turntable of acts/show.rs.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let sign = Sign::new();
    let words = if with.is_empty() { "去吃饭了".to_string() } else { with.replace('/', "\n") };
    Box::new(move |rig, cam, t| {
        let place = Affine3A::from_quat(Quat::from_euler(EulerRot::YXZ, t * 0.8, 0.0, 0.0));
        sign.draw(rig, &place, &words, cam);
    })
}
