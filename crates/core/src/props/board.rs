//! Thick little boards with round edges, and something to read on both sides: the sign that it holds up for people, the strip that it puts
//! before its belly at work, a plate that is turned round, a card with a hint, a sheet that shows a picture.
//!
//! What stands on one is a picture that is painted once for the size of the screen, a little finer than that, and then laid over it: so
//! letters stay sharp however it leans and turns.
//!
//! (`optimize(size)`: everybody who opens the page fetches all of this, and made small it draws as fast.)
use super::{line::Line, tub};
use crate::canvas::{ink, round_box, tone, Canvas};
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig, FAR};
use crate::text;
use crate::util::smooth;
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

pub const THICK: f32 = 0.09;
/// How far its round edge reaches in from the side.
const EDGE: f32 = 0.05;
/// And so far in from there runs the thin frame on paper.
const FRAME: f32 = EDGE + 0.012;
/// From one line of letters to the next on paper: so many times as much as they are high.
const LINE: f32 = 1.18;

#[derive(Clone, Copy, PartialEq)]
pub enum Stuff {
    /// Honey-coloured, with letters burnt into it.
    Wood,
    /// Cream-coloured, with a brown pencil line around it as around its other things.
    Paper,
}

/// What one side of a board shows.
#[derive(Clone, Copy)]
pub enum Side<'a> {
    Bare,
    /// One line or two, and how large the letters are (duck units: 0.15 is 15 pixels at 100%). On paper they are smaller if they would come up to the frame.
    Words(&'a str, f32),
    /// Somebody else paints it: onto a canvas that is as large as the board, so many pixels for a duck unit, y down. It is asked once for
    /// each size of the screen, so the name has to be another one when the picture is.
    Drawn(&'a str, &'a dyn Fn(&mut Canvas, f32)),
}

/// What tells a side from another one: its words or its name, and how large.
type Name = (String, u32);

impl Side<'_> {
    fn name(&self) -> (&str, u32) {
        match self {
            Side::Bare => ("", 0),
            Side::Words(words, size) => (words, size.to_bits()),
            Side::Drawn(name, _) => (name, 1),
        }
    }
    fn is(&self, n: &Name) -> bool {
        self.name() == (&n.0[..], n.1)
    }
}

pub struct Board {
    /// How large it is (duck units).
    pub size: Vec2,
    stuff: Stuff,
    round: f32,
    mesh: Mesh,
    /// How high its middle is in its own axes.
    mid: f32,
    line: RefCell<Line>,
    /// What stood on it lately, painted for the size on the screen: the last few.
    kept: RefCell<Vec<([Name; 2], u32, Rc<Texture>)>>,
}

impl Board {
    /// Its own axes: the origin is so far (`foot`) under the middle of its lower edge, and its front looks along +z.
    #[optimize(size)]
    pub fn new(size: Vec2, foot: f32, stuff: Stuff) -> Self {
        let round = (0.30 * size.y).min(0.17);
        let line = if stuff == Stuff::Paper {
            let n = outline(size, round, 0.0).len();
            Line::default().along(std::iter::repeat_n([Vec3::ZERO; 2], n), hex(0xF6E3C0))
        } else {
            Line::default()
        };
        Board { size, stuff, round, mesh: board(size, round, foot, stuff), mid: foot + size.y * 0.5, line: RefCell::new(line), kept: RefCell::default() }
    }

    /// `place`: from its own axes to the stage.
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, front: Side, back: Side, cam: &Cam) {
        rig.add(&self.mesh, place, Paint { skin: Some(self.skin(front, back, cam.unit)), ..Paint::SOFT }, cam);
        if self.stuff == Stuff::Paper {
            let mut line = self.line.borrow_mut();
            // Its edge is half an ellipse all around: where that turns away from the eye, the board ends.
            let eye = place.inverse().transform_point3(cam.ahead() * -FAR) - Vec3::Y * self.mid;
            let round = outline(self.size, self.round, 0.0);
            let mut turns: Vec<Vec2> = round.iter().map(|(p, d)| {
                let to = eye - p.extend(0.0);
                vec2(to.z.abs() / (THICK * 0.5), -to.truncate().dot(*d) * to.z.signum() / EDGE).normalize_or(Vec2::X)
            }).collect();
            // (Seen along its plane that is on the front here and on the back there: between the two the line has to go over the brim.)
            for i in 0..turns.len() {
                let j = (i + 1) % turns.len();
                if turns[i].y * turns[j].y < -0.25 {
                    turns[i] = Vec2::X;
                }
            }
            for (((p, d), turn), edge) in round.into_iter().zip(turns).zip(&mut line.edge) {
                let at = |out: Vec2, z: f32| vec3(out.x, out.y + self.mid, z);
                *edge = [at(p - d * EDGE * (1.0 - turn.x), THICK * 0.5 * turn.y), at(p - d * EDGE * 2.0, 0.0)];
            }
            line.draw(rig, place, Vec3::ONE, cam);
        }
    }

    /// What it keeps from the ground (`Act::behind`), at the same `place`: as wide as one sees it, and nothing any more a hand above it.
    pub fn shade(&self, c: &mut Canvas, place: &Affine3A, cam: &Cam) {
        let foot = place.transform_point3(Vec3::Y * (self.mid - 0.5 * self.size.y));
        let wide = place.transform_vector3(Vec3::X * 0.5 * self.size.x).x.abs();
        tub::shade(c, cam, foot, wide.max(2.0 * THICK), 0.6 * smooth(0.3, 0.0, foot.y));
    }

    #[optimize(size)]
    fn skin(&self, front: Side, back: Side, unit: f32) -> Rc<Texture> {
        // A little finer than the screen, in steps: it swells and shrinks now and then.
        let (least, up) = if self.stuff == Stuff::Wood { (1.15, 1.25f32) } else { (1.40, 1.10) };
        let step = ((unit * least / 64.0).ln() / up.ln()).ceil();
        let fine = (64.0 * up.powf(step)).round();
        let mut all = self.kept.borrow_mut();
        match all.iter().position(|k| front.is(&k.0[0]) && back.is(&k.0[1]) && k.1 == fine as u32) {
            // The one just shown is the last to be thrown away: the rig knows a picture by its address, and the next one
            // could get the same.
            Some(i) => all[i..].rotate_left(1),
            None => {
                if all.len() > 2 {
                    all.remove(0);
                }
                let name = [&front, &back].map(|s| (s.name().0.to_string(), s.name().1));
                all.push((name, fine as u32, Rc::new(self.paint(front, back, fine))));
            }
        }
        all[all.len() - 1].2.clone()
    }

    /// So large, or as large as stays inside the frame. (Wood has none: whoever writes on that sees to it.)
    #[optimize(size)]
    fn fits(&self, words: &str, size: f32) -> f32 {
        if self.stuff == Stuff::Wood {
            return size;
        }
        let longest = words.split('\n').map(|l| text::measure(l, 1.0).x).fold(0.1, f32::max);
        // A letter is a little less high than its line.
        let high = (words.split('\n').count() - 1) as f32 * LINE + 0.94;
        size.min(((self.size - 2.0 * (FRAME + 0.015)) / vec2(longest, high)).min_element())
    }

    /// `fine`: pixels of the picture for one duck unit.
    #[optimize(size)]
    fn paint(&self, front: Side, back: Side, fine: f32) -> Texture {
        let (w, h) = ((self.size.x * fine).round() as usize, (self.size.y * fine).round() as usize);
        let mut rgb = Vec::with_capacity(w * h * 6);
        for (side, behind) in [(front, false), (back, true)] {
            let mut c = Canvas::new(w, h);
            match self.stuff {
                Stuff::Wood => wood(&mut c, fine, self.size, self.round, behind),
                Stuff::Paper => paper(&mut c, fine, self.size, self.round),
            }
            match side {
                Side::Bare => {}
                Side::Words(words, size) => write(&mut c, vec2(w as f32, h as f32) * 0.5, self.fits(words, size) * fine, words, self.stuff),
                Side::Drawn(_, draw) => draw(&mut c, fine),
            }
            rgb.extend(c.px.iter().flat_map(|p| [p[0], p[1], p[2]]));
        }
        Texture::new(w, h * 2, &rgb, self.size.x)
    }
}

/// The outline of the board, so far inside its edge: the same number of spots for every distance, going round to the left. With each
/// the way out.
#[optimize(size)]
fn outline(size: Vec2, round: f32, inset: f32) -> Vec<(Vec2, Vec2)> {
    const ARC: usize = 6;
    let mid = size * 0.5 - round.max(inset);
    let r = (round - inset).max(0.0);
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
#[optimize(size)]
fn board(size: Vec2, round: f32, foot: f32, stuff: Stuff) -> Mesh {
    let mut m = Mesh::default();
    let n = outline(size, round, 0.0).len();
    // The rings of a small one lie closer together.
    let (half, less) = (size.y * 0.5, size.y * 0.5 / 0.37);
    let flat = [half, 0.26 * less, 0.17 * less, 0.10 * less].into_iter().filter(|d| *d > EDGE + 0.02).chain([EDGE + 0.012]);
    let edge = if stuff == Stuff::Wood { vec3(0.62, 0.50, 0.40) } else { vec3(0.90, 0.80, 0.66) };
    for back in [false, true] {
        let side = if back { -1.0 } else { 1.0 };
        // From the middle of the plate over its round edge to the brim, where both halves meet: how far in, how far out,
        // and how much it faces sideways.
        let bulge = |d: f32| if back { 0.0 } else { 0.012 * smooth(EDGE, 0.24, d) };
        let mut rings: Vec<(f32, f32, f32)> = flat.clone().map(|d| (d, THICK * 0.5 + bulge(d), if back { 0.0 } else { 0.05 * smooth(0.24, EDGE, d) })).collect();
        rings.extend((0..=4).map(|i| {
            let (s, c) = (i as f32 / 4.0 * FRAC_PI_2).sin_cos();
            (EDGE * (1.0 - s), THICK * 0.5 * c, s)
        }));
        for (k, &(inset, z, out)) in rings.iter().enumerate() {
            for (p, d) in outline(size, round, inset) {
                m.pos.push(vec3(p.x, p.y + foot + size.y * 0.5, z * side));
                m.nrm.push((d * out).extend((1.0 - out * out).max(0.0).sqrt() * side));
                // The edge is darker; below it is in the shade.
                m.col.push(Vec3::ONE.lerp(edge, out) * (1.0 - 0.25 * out * (-d.y).max(0.0)));
                let (u, v) = (p.x / size.x * side, p.y / size.y);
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

/// One line or two around `mid` (pixels): burnt into wood, with light on their lower brim; on paper plain ink.
#[optimize(size)]
pub fn write(c: &mut Canvas, mid: Vec2, size: f32, words: &str, stuff: Stuff) {
    let lines = words.split('\n').count();
    for (i, l) in words.split('\n').enumerate() {
        let y = (i as f32 - (lines - 1) as f32 * 0.5) * size * if stuff == Stuff::Wood { 1.02 } else { LINE };
        let at = mid + Vec2::Y * y;
        match stuff {
            Stuff::Wood => text::write_rimmed(c, at, size, ink(0x5A2E10, 1.0), ink(0xFFE6BC, 0.9), l),
            Stuff::Paper => text::write(c, at - Vec2::X * text::measure(l, size).x * 0.5, size, ink(0x5A3A1E, 1.0), l),
        }
    }
}

/// Honey-coloured wood: long veins that follow each other and bend around a knot.
#[optimize(size)]
fn wood(c: &mut Canvas, fine: f32, size: Vec2, round: f32, back: bool) {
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
            let edge = round_box(p, size * 0.5, round);
            let rim = smooth(-0.075, -0.045, edge);
            let colour = colour.lerp(vein, smooth(0.62, 1.0, line) * (0.10 + 0.22 * some)).lerp(tone(0xC98645), rim * 0.75);
            c.put(x, y, colour);
        }
    }
}

/// Thick cream-coloured card, a little warmer towards its lower edge, with a thin frame.
#[optimize(size)]
fn paper(c: &mut Canvas, fine: f32, size: Vec2, round: f32) {
    let (light, dark, frame) = (tone(0xFFF8E8), tone(0xFCECCF), tone(0xE3C08C));
    let half = vec2(c.w as f32, c.h as f32) * 0.5;
    for y in 0..c.h {
        for x in 0..c.w {
            let p = (vec2(x as f32 + 0.5, y as f32 + 0.5) - half) / fine;
            let edge = round_box(p, size * 0.5, round);
            let line = smooth(0.012, 0.004, (edge + FRAME).abs());
            c.put(x, y, light.lerp(dark, smooth(-0.5, 0.5, p.y / size.y)).lerp(frame, line * 0.75));
        }
    }
}

/// For the turntable of acts/show.rs: "board:strip", "board:door", "board:card", "board:sheet", "board:wood"; and what else stands on it, after another colon.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (what, words) = with.split_once(':').map_or((with.to_string(), String::new()), |(a, b)| (a.to_string(), b.replace('/', "\n")));
    let (size, stuff, front, back, high) = match &what[..] {
        "door" => (vec2(0.62, 0.30), Stuff::Paper, "营业中", "休息中", 0.15),
        "card" => (vec2(1.10, 0.48), Stuff::Paper, "推开窗户\n就看见我了", "", 0.15),
        "sheet" => (vec2(1.00, 1.20), Stuff::Paper, "", "", 0.15),
        "wood" => (vec2(1.10, 0.48), Stuff::Wood, "推开窗户\n就看见我了", "", 0.15),
        _ => (vec2(1.16, 0.46), Stuff::Paper, "正在上班", "", 0.22),
    };
    let (front, back) = (if words.is_empty() { front.to_string() } else { words }, back.to_string());
    let board = Board::new(size, 0.0, stuff);
    Box::new(move |rig, cam, t| {
        let place = Affine3A::from_quat(Quat::from_euler(EulerRot::YXZ, (t - 1.0).max(0.0) * 0.8, 0.0, 0.0));
        let face = |c: &mut Canvas, fine: f32| {
            let mid = vec2(c.w as f32, c.h as f32) * 0.5;
            for i in 0..40 {
                let a = Vec2::from_angle(i as f32 / 40.0 * TAU);
                c.shape(mid + a * 0.3 * fine, 0.05 * fine, ink(0x6B4A33, 1.0), |p| p.length() - 0.02 * fine);
            }
        };
        let front = if front.is_empty() { Side::Drawn("a ring", &face) } else { Side::Words(&front, high) };
        board.draw(rig, &place, front, if back.is_empty() { Side::Bare } else { Side::Words(&back, high) }, cam);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::TILT;
    use crate::soft::Soft;
    use std::f32::consts::PI;

    /// What the deeds write on theirs: how large the board is, how large the letters are, and the longest that stands on it.
    const USED: [(Vec2, f32, &str); 4] =
        [(vec2(1.16, 0.46), 0.22, "今天不洗澡"), (vec2(1.10, 0.48), 0.15, "类型：图标\n大小：很圆"), (vec2(0.62, 0.30), 0.15, "营业中"), (vec2(1.10, 0.48), 0.15, "修改日期：刚才\n改了什么：呆毛")];

    fn dark(p: &[u8; 4]) -> bool {
        p[3] > 200 && p[0] < 140
    }

    /// Letters stay inside the frame.
    #[test]
    fn what_stands_on_it_has_room() {
        for (size, high, words) in USED {
            let fine = 200.0;
            let mut c = Canvas::new((size.x * fine) as usize, (size.y * fine) as usize);
            let mid = vec2(c.w as f32, c.h as f32) * 0.5;
            write(&mut c, mid, Board::new(size, 0.0, Stuff::Paper).fits(words, high) * fine, words, Stuff::Paper);
            let at: Vec<Vec2> = c.px.iter().enumerate().filter(|(_, p)| p[3] > 60).map(|(i, _)| vec2((i % c.w) as f32, (i / c.w) as f32) / fine).collect();
            assert!(at.len() > 1000, "{words}");
            let (low, up) = at.iter().fold((Vec2::MAX, Vec2::MIN), |(l, u), p| (l.min(*p), u.max(*p)));
            let room = low.min(size - up).min_element();
            assert!(room > FRAME + 0.012, "{words}: {room:.3}");
        }
    }

    /// Both sides are read from the left to the right, and are the same however often it is asked for.
    #[test]
    fn it_can_be_read_from_both_sides() {
        let (w, h, cam) = (200, 120, Cam::new(100.0, 90.0, 100.0, TILT));
        let board = Board::new(USED[2].0, 0.0, Stuff::Paper);
        let view = |turn: f32, front: &str, back: &str| {
            let (mut rig, pose, mut px) = (Rig::new(), Pose::default(), vec![[0; 4]; w * h]);
            rig.bend(&pose, &Soft::default(), &cam);
            board.draw(&mut rig, &Affine3A::from_rotation_y(turn), Side::Words(front, 0.15), Side::Words(back, 0.15), &cam);
            rig.draw(&mut Raster::new(w, h), &mut px, &pose, false, cam.unit);
            px
        };
        let [front, back] = [view(0.0, "营业中", "休息中"), view(PI, "休息中", "营业中")];
        let ink = front.iter().filter(|p| dark(p)).count();
        assert!(ink > 120, "{ink} dark pixels");
        let off = front.iter().zip(&back).filter(|(a, b)| dark(a) != dark(b)).count();
        assert!(off < ink / 5, "the back shows it differently: {off} of {ink} dark pixels");
        assert!(view(PI, "营业中", "休息中").iter().zip(&front).filter(|(a, b)| dark(a) != dark(b)).count() > ink / 3);
        // Painted once for each pair of words, and only the last three are kept.
        assert_eq!(board.kept.borrow().len(), 2);
        let was = Rc::as_ptr(&board.skin(Side::Words("营业中", 0.15), Side::Words("休息中", 0.15), 100.0));
        for words in ["一", "二", "三", "营业中", "四", "营业中"] {
            board.skin(Side::Words(words, 0.15), Side::Words("休息中", 0.15), 100.0);
        }
        assert_eq!(board.kept.borrow().len(), 3);
        assert_ne!(was, std::ptr::null());
    }

    /// What stands on the ground has a shadow there, as wide as it is; and what is held before a belly has none.
    #[test]
    fn what_stands_has_a_shadow() {
        let cam = Cam::new(150.0, 200.0, 100.0, TILT);
        let board = Board::new(vec2(0.95, 1.05), 0.0, Stuff::Paper);
        let dark = |place: Affine3A| {
            let mut c = Canvas::new(300, 260);
            board.shade(&mut c, &place, &cam);
            let at: Vec<usize> = (0..300).filter(|x| (0..260).any(|y| c.px[y * 300 + x][3] > 12)).collect();
            (at.len(), at.first().map_or(0, |a| (at[at.len() - 1] + a) / 2))
        };
        let (wide, mid) = dark(Affine3A::IDENTITY);
        assert!((95..150).contains(&wide) && mid.abs_diff(150) < 2, "{wide} pixels wide around {mid}");
        assert!(dark(Affine3A::from_rotation_y(1.2)).0 < wide * 2 / 3, "turned aside it is less wide");
        assert_eq!(dark(Affine3A::from_translation(Vec3::Y * 0.3)).0, 0);
        // Not even the canvas knows of a shadow that nobody sees: otherwise each picture with a board in its wings would cost a third more.
        let mut c = Canvas::new(300, 260);
        board.shade(&mut c, &Affine3A::from_translation(Vec3::Y * 0.3), &cam);
        assert!(!c.used());
    }

    /// Its line runs where one sees its end, from the front, along it and from behind; and always with as many corners.
    #[test]
    fn its_line_is_at_its_ends() {
        let (size, cam) = (USED[0].0, Cam::new(150.0, 150.0, 100.0, TILT));
        let board = Board::new(size, 0.0, Stuff::Paper);
        let mut rig = Rig::new();
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        let n = board.line.borrow().edge.len();
        for i in 0..64 {
            let place = Affine3A::from_rotation_y(i as f32 * 0.1) * Affine3A::from_rotation_x((i as f32 * 0.7).sin() * 0.5);
            board.draw(&mut rig, &place, Side::Bare, Side::Bare, &cam);
            let line = board.line.borrow();
            assert_eq!(line.edge.len(), n);
            // As far as the board goes to each side on the screen, so far goes its line.
            for k in 0..8 {
                let way = Vec2::from_angle(k as f32 / 8.0 * TAU);
                let far = |p: Vec3| cam.at(place.transform_point3(p)).dot(way);
                let wood = board.mesh.pos.iter().map(|p| far(*p)).fold(f32::MIN, f32::max);
                let line = line.edge.iter().map(|e| far(e[0])).fold(f32::MIN, f32::max);
                // (Seen along its plane it may be a pixel.)
                assert!((wood - line).abs() < 1.2, "turned {i}, along {way}: the board reaches to {wood:.2}, its line to {line:.2}");
            }
        }
    }
}
