//! A cardboard box, large enough for a duck. It is worn upside down: it has no bottom, its two flaps are the roof, and a tuft fits
//! through the gap between them. On its front it says that it is empty; whatever is in it looks out through the hole for a hand.
//!
//! Its own axes: the origin is the middle of its open end, its roof is up, and its front looks along +z.
use super::line::Line;
use crate::canvas::{ink, round_box, tone, Canvas};
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::text;
use crate::util::smooth;
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

/// Half as wide and half as deep as it is, and how high (duck units).
pub const WIDE: f32 = 0.80;
pub const DEEP: f32 = 0.62;
pub const HIGH: f32 = 1.20;
const THICK: f32 = 0.05;
const ROUND: f32 = 0.06;
/// The middle of the hole in its front, and half of that.
pub const HOLE: Vec2 = Vec2::new(0.0, 0.84);
const HOLE_HALF: Vec2 = Vec2::new(0.215, 0.115);
/// How far each flap ends from the middle of the roof, and how thick it is.
const GAP: f32 = 0.10;
const FLAP: f32 = 0.04;

const CARD: u32 = 0xD9B285;
const DARK: u32 = 0x6E4A2C;

/// What looks out through the hole: how much of it is there, how far its lid is open (both 0 to 1), and where it looks (right, up; -1 to 1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Peep {
    pub there: f32,
    pub open: f32,
    pub look: Vec2,
}

/// What is written on its front: the lines, how high the letters are, and whether that stands on its head.
#[derive(Clone, Copy)]
pub struct Words(pub &'static [&'static str], pub f32, pub bool);
const EMPTY: Words = Words(&["空的"], 0.40, false);

pub struct CrateBox {
    words: Words,
    walls: Mesh,
    /// Its front: where there is nothing on it, and where there is.
    plain: Mesh,
    front: Mesh,
    flap: Mesh,
    line: Line,
    edge: Line,
    disc: Mesh,
    /// What is on its front, painted for the size on the screen.
    kept: RefCell<Option<(u32, Rc<Texture>)>>,
}

/// One more corner of it: where, which way it looks, and its colour.
#[inline(never)]
#[optimize(size)]
pub fn corner(m: &mut Mesh, at: Vec3, out: Vec3, colour: Vec3) {
    m.pos.push(at);
    m.nrm.push(out.normalize_or(Vec3::Y));
    m.col.push(colour);
}
/// One more piece with these four corners, against the clock.
#[inline(never)]
#[optimize(size)]
pub fn piece(m: &mut Mesh, [a, b, c, d]: [u32; 4]) {
    m.idx.extend_from_slice(&[a, b, c, a, c, d]);
}

/// Once around it, so far inside its outer wall: where, and which way it faces there. (x, z), against the clock as seen from below.
#[optimize(size)]
fn ring(inset: f32) -> Vec<(Vec2, Vec2)> {
    const ARC: usize = 3;
    let (half, r) = (vec2(WIDE, DEEP) - ROUND, (ROUND - inset).max(0.012));
    let mid = half + ROUND - inset - r;
    let corners = [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)];
    let mut all = Vec::with_capacity(4 * (ARC + 1));
    for (k, s) in corners.into_iter().enumerate() {
        for i in 0..=ARC {
            let d = Vec2::from_angle((k as f32 + i as f32 / ARC as f32) * FRAC_PI_2);
            all.push((mid * s + d * r, d));
        }
    }
    all
}
/// The side of `ring` that is its front: from this corner to the next one.
const FRONT: usize = 3;

/// How far in, how high; how much it faces out, and up; how much light gets there.
struct Row(f32, f32, Vec2, f32);

#[optimize(size)]
fn walls() -> Mesh {
    let half = THICK * 0.5;
    // Up the outside, over the brim, down the inside, and round the lower brim.
    let rows: [Row; 14] = std::array::from_fn(|k| match k {
        0 => Row(0.0, half, Vec2::X, 0.88),
        1 => Row(0.0, 0.16, Vec2::X, 1.0),
        7 => Row(THICK, HIGH * 0.5, -Vec2::X, 0.20),
        8 => Row(THICK, half, -Vec2::X, 0.46),
        _ => {
            let low = k > 8;
            let i = if low { 13 - k } else { k - 2 } as f32 / 4.0;
            let d = Vec2::from_angle(i * std::f32::consts::PI);
            let up = if low { -d.y } else { d.y };
            Row(half - d.x * half, if low { half } else { HIGH - half } + up * half, vec2(d.x, up), 0.95 - 0.10 * i)
        }
    });
    let mut m = Mesh::default();
    let n = ring(0.0).len() as u32;
    for (k, Row(inset, y, out, open)) in rows.iter().enumerate() {
        for (p, d) in ring(*inset) {
            corner(&mut m, vec3(p.x, *y, p.y), vec3(d.x * out.x, out.y, d.y * out.x), shaded(hex(CARD), *open));
        }
        for i in 0..if k > 0 { n } else { 0 } {
            // (Its front is a picture.)
            if i as usize == FRONT && k <= 2 {
                continue;
            }
            let (a, b) = ((k as u32 - 1) * n + i, (k as u32 - 1) * n + (i + 1) % n);
            piece(&mut m, [a, a + n, b + n, b]);
        }
    }
    // Under the roof it is dark, from wherever one looks in.
    let (w, d, y) = (WIDE - THICK, DEEP - THICK, HIGH - 0.03);
    for up in [1.0, -1.0] {
        let first = m.pos.len() as u32;
        for (x, z) in [(-w, d), (w, d), (w, -d), (-w, -d)] {
            corner(&mut m, vec3(x, y, z), Vec3::Y * up, shaded(hex(CARD), if up > 0.0 { 0.10 } else { 0.13 }));
        }
        piece(&mut m, if up > 0.0 { [0, 1, 2, 3] } else { [0, 3, 2, 1] }.map(|i| i + first));
    }
    m
}

/// Its front, one plate with a picture on it: what is plain, and what is not. (A picture costs five times as much to draw as a colour,
/// and two thirds of this one are bare cardboard.)
#[optimize(size)]
fn front(wide: f32) -> [Mesh; 2] {
    let (w, low, high) = (WIDE - ROUND, THICK * 0.5, HIGH - THICK * 0.5);
    let (across, up) = ([-w, -wide, -0.25, 0.25, wide, w], [(low, 0.88), (0.16, 1.0), (0.64, 1.0), (high, 1.0f32)]);
    // The words, and above them the hole and the tape.
    let painted = |i: usize, k: usize| k == 1 && (1..4).contains(&i) || k == 2 && i == 2;
    let bare = |colour: Vec3| {
        let mut m = Mesh::default();
        for (y, open) in up {
            for x in across {
                corner(&mut m, vec3(x, y, DEEP), Vec3::Z, shaded(hex(CARD), open) * colour);
                m.uv.push(vec2(0.5 + 0.5 * x / w, 1.0 - (y - low) / (high - low)));
            }
        }
        m
    };
    let mut both = [bare(Vec3::ONE), bare(hex(CARD).recip())];
    both[0].uv.clear();
    for k in 0..up.len() - 1 {
        for i in 0..across.len() - 1 {
            let (a, n) = ((k * across.len() + i) as u32, across.len() as u32);
            piece(&mut both[painted(i, k) as usize], [a, a + 1, a + n + 1, a + n]);
        }
    }
    both
}

/// A flat piece with sharp edges, and the same with corners that look outwards, for the line around it.
#[optimize(size)]
pub(super) fn plate(from: Vec3, to: Vec3, colour: Vec3) -> [Mesh; 2] {
    let (mid, half) = ((from + to) * 0.5, (to - from) * 0.5);
    let mut m = Mesh::default();
    for k in 0..6 {
        let ((n, u), side) = ([(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)][k / 2], if k % 2 == 0 { 1.0 } else { -1.0 });
        let (n, first) = (n * side, m.pos.len() as u32);
        let v = n.cross(u);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            corner(&mut m, mid + half * (n + u * a + v * b), n, colour * if n.y < -0.5 { 0.45 } else { 1.0 });
        }
        piece(&mut m, [0, 1, 2, 3].map(|i| i + first));
    }
    let round = m.pos.iter().map(|p| ((*p - mid) / half).normalize()).collect();
    let around = Mesh { nrm: round, ..m.clone() };
    [m, around]
}

/// All of it as one solid piece: around that runs its line.
#[optimize(size)]
fn solid() -> Mesh {
    let mut m = Mesh::default();
    let n = ring(0.0).len() as u32;
    for (y, up) in [(0.0, -0.6), (HIGH, 0.6)] {
        for (p, d) in ring(0.0) {
            corner(&mut m, vec3(p.x, y, p.y), vec3(d.x, up, d.y), hex(CARD));
        }
    }
    for i in 0..n {
        let j = (i + 1) % n;
        piece(&mut m, [i, i + n, j + n, j]);
        if i > 0 && i + 1 < n {
            m.idx.extend_from_slice(&[0, i, i + 1, n, n + i + 1, n + i]);
        }
    }
    m
}

impl Default for CrateBox {
    fn default() -> Self {
        CrateBox::saying(EMPTY)
    }
}

impl CrateBox {
    /// One with other words on it.
    #[optimize(size)]
    pub fn saying(words: Words) -> Self {
        // The flap on the right, its hinge at the origin.
        let [flap, round] = plate(vec3(GAP - WIDE, 0.0, 0.015 - DEEP), vec3(-0.01, FLAP, DEEP - 0.015), hex(0xE2BE93));
        let mut disc = Mesh::default();
        corner(&mut disc, Vec3::ZERO, Vec3::Z, Vec3::ONE);
        for i in 0..20 {
            corner(&mut disc, Vec2::from_angle(i as f32 / 20.0 * TAU).extend(0.0), Vec3::Z, Vec3::ONE);
            disc.idx.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % 20]);
        }
        let long = words.0.iter().map(|l| text::measure(l, 100.0).x * words.1 * 0.01).fold(0.0, f32::max);
        let [plain, front] = front((long * 0.5 + 0.02).clamp(0.38, WIDE - ROUND - 0.01));
        CrateBox { words, walls: walls(), plain, front, line: Line::around(&[&solid()]), edge: Line::around(&[&round]), flap, disc, kept: RefCell::default() }
    }
}

impl CrateBox {
    /// `place`: from its own axes to the stage. `flaps`: how far each of them stands open (radians), the right one first.
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, flaps: [f32; 2], peep: Peep, cam: &Cam) {
        rig.add(&self.walls, place, Paint::GENTLE, cam);
        rig.add(&self.plain, place, Paint::GENTLE, cam);
        rig.add(&self.front, place, Paint { skin: Some(self.skin(cam.unit)), ..Paint::SOFT }, cam);
        self.line.draw(rig, place, Vec3::ONE, cam);
        for (side, open) in [1.0, -1.0].into_iter().zip(flaps) {
            // (The left one is the right one turned round.)
            let turn = Quat::from_rotation_y(if side > 0.0 { 0.0 } else { std::f32::consts::PI }) * Quat::from_rotation_z(-open);
            let at = *place * Affine3A::from_rotation_translation(turn, vec3(side * WIDE, HIGH, 0.0));
            rig.add(&self.flap, &at, Paint::GENTLE, cam);
            self.edge.draw(rig, &at, Vec3::ONE, cam);
        }
        if peep.there > 0.01 {
            self.eye(rig, place, peep, cam);
        }
    }

    /// A round piece of one colour, there on it; it may shine by itself.
    #[inline(never)]
    #[optimize(size)]
    fn dot(&self, rig: &mut Rig, place: &Affine3A, at: Vec3, turn: Quat, half: Vec2, (colour, glow): (u32, f32), cam: &Cam) {
        let mut m = self.disc.clone();
        m.col.fill(hex(colour));
        rig.add(&m, &(*place * Affine3A::from_scale_rotation_translation(half.extend(1.0), turn, at)), Paint { glow, ..Paint::GENTLE }, cam);
    }
    /// Cream-coloured plumage behind the hole, and one eye in it.
    #[optimize(size)]
    fn eye(&self, rig: &mut Rig, place: &Affine3A, p: Peep, cam: &Cam) {
        let mut dot = |at: Vec2, half: Vec2, near: f32, colour: u32| self.dot(rig, place, (HOLE + at).extend(DEEP + near), Quat::IDENTITY, half, (colour, 0.0), cam);
        let up = HOLE_HALF.y * (1.0 - p.there);
        dot(vec2(0.0, -up), HOLE_HALF * vec2(0.86, 0.84 * p.there), 0.004, 0xF6DFC0);
        let (look, lid) = (p.look * vec2(0.075, 0.018), p.open.clamp(0.0, 1.0));
        let half = vec2(0.066 + 0.020 * (1.0 - lid), 0.084 * (0.12 + 0.88 * lid)) * p.there;
        dot(look + vec2(0.0, -up - 0.02 * (1.0 - lid)), half, 0.008, 0x3B2218);
        if lid * p.there > 0.4 {
            dot(look + vec2(-0.020, 0.030 - up), vec2(0.024, 0.030) * p.there * lid, 0.012, 0xFFFFFF);
        }
    }

    /// Two eyes, and nothing else of whoever is in there: for when its open end is turned to us. (It has to be darker around them than it
    /// is by itself.) `deep`: so far in; `two`: the one on the right of the picture first.
    #[optimize(size)]
    pub fn eyes(&self, rig: &mut Rig, place: &Affine3A, at: Vec2, deep: f32, two: [Peep; 2], cam: &Cam) {
        for (side, p) in [1.0, -1.0].into_iter().zip(two) {
            let lid = (p.open * p.there).clamp(0.0, 1.0);
            let mut dot = |by: Vec2, half: Vec2, near: f32, colour: u32, glow: f32| {
                // (Its open end looks along -y, and lying on its back it has its front up.)
                let to = vec3(at.x + 0.17 * side + by.x, deep - near, at.y + by.y);
                self.dot(rig, place, to, Quat::from_rotation_x(FRAC_PI_2), half, (colour, glow), cam);
            };
            dot(Vec2::ZERO, vec2(0.105, 0.012 + 0.118 * lid) * p.there, 0.0, 0xFFF6E8, 0.60);
            if lid > 0.15 {
                dot(p.look * vec2(0.036, 0.030), vec2(0.060, 0.078 * lid) * p.there, 0.004, 0x3B2218, 0.0);
                dot(p.look * vec2(0.036, 0.030) + vec2(-0.018, 0.026), vec2(0.020, 0.024 * lid) * p.there, 0.008, 0xFFFFFF, 0.60);
            }
        }
    }

    /// What is on its front is painted before anybody gets to see it: that takes longer than all the rest of a picture.
    pub fn warms(&self, cam: &Cam) {
        self.skin(cam.unit);
    }
    #[optimize(size)]
    fn skin(&self, unit: f32) -> Rc<Texture> {
        // A little finer than the screen, in steps: it swells and shrinks now and then.
        let fine = (64.0 * 1.25f32.powf(((unit * 1.15 / 64.0).ln() / 1.25f32.ln()).ceil())).round();
        let mut kept = self.kept.borrow_mut();
        if kept.as_ref().is_none_or(|k| k.0 != fine as u32) {
            *kept = Some((fine as u32, Rc::new(paint(fine, self.words))));
        }
        kept.as_ref().map(|k| k.1.clone()).unwrap_or_else(|| Rc::new(paint(fine, self.words)))
    }
}

/// `fine`: pixels of the picture for one duck unit.
#[optimize(size)]
fn paint(fine: f32, Words(lines, high, upside): Words) -> Texture {
    let size = vec2(2.0 * (WIDE - ROUND), HIGH - THICK);
    let (w, h) = ((size.x * fine).round() as usize, (size.y * fine).round() as usize);
    let mut c = Canvas::new(w, h);
    c.px.fill([(CARD >> 16) as u8, (CARD >> 8 & 255) as u8, (CARD & 255) as u8, 255]);
    let at = |x: f32, y: f32| vec2(size.x * 0.5 + x, HIGH - THICK * 0.5 - y) * fine;
    // A strip of tape comes over the roof.
    c.wash(at(0.0, HIGH), 0.30 * fine, |p| {
        let d = round_box(p, vec2(0.13, 0.15) * fine, 0.01 * fine);
        (0xEBD3AE, 0.85 * (0.5 - d).clamp(0.0, 1.0))
    });
    // The hole: its lower edge catches the light.
    let hole = |p: Vec2, by: f32| round_box(p, (HOLE_HALF + by) * fine, HOLE_HALF.y * 0.95 * fine);
    c.wash(at(HOLE.x, HOLE.y), 0.30 * fine, |p| {
        let (d, edge) = (hole(p, 0.0), hole(p + Vec2::Y * -0.012 * fine, 0.014));
        let deep = smooth(-HOLE_HALF.y, HOLE_HALF.y, p.y / fine);
        let k = (0.5 - d).clamp(0.0, 1.0);
        if k > 0.0 { (crate::text::tint(DARK, -0.35 * (1.0 - deep)), k) } else { (if p.y > 0.0 { 0xF1D7B0 } else { 0xB98D5E }, (0.5 - edge).clamp(0.0, 1.0)) }
    });
    // What it says: a stamp that has not taken everywhere.
    let high = high * fine;
    let mut paper = c.clone();
    for (i, words) in lines.iter().enumerate() {
        let long = text::measure(words, high).x;
        let down = (i as f32 - (lines.len() - 1) as f32 * 0.5) * high * 1.12;
        text::write(&mut paper, at(0.0, 0.40) + vec2(-long * 0.5, down), high, ink(0x7A4C26, 0.92), words);
    }
    if upside {
        // (Only the part with the words is turned round.)
        let (mid, half) = (at(0.0, 0.40), 0.23 * fine);
        for y in (mid.y - half) as usize..(mid.y + half) as usize {
            for x in 0..w {
                let from = ((2.0 * mid.y) as usize - y).min(h - 1) * w + w - 1 - x;
                c.px[y * w + x] = paper.px[from];
            }
        }
    } else {
        c = paper;
    }
    let rgb: Vec<u8> = c.px.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    debug_assert!(c.px.iter().all(|p| p[3] == 255) && tone(CARD).w == 255.0);
    Texture::new(w, h, &rgb, size.x)
}

/// For the turntable of acts/show.rs: "crate", "crate:peeps", "crate:open", "crate:tumbles".
#[optimize(size)]
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (b, with) = (CrateBox::default(), with.to_string());
    Box::new(move |rig, cam, t| {
        let turn = Affine3A::from_rotation_y((t * 0.8).sin() * 0.7);
        let peep = Peep { there: 1.0, open: if t.fract() < 0.8 { 1.0 } else { 0.0 }, look: vec2((t * 1.3).sin(), 0.0) };
        match &with[..] {
            "open" => {
                let place = Affine3A::from_translation(vec3(0.0, 0.64, 0.3)) * Affine3A::from_rotation_x(-FRAC_PI_2);
                b.draw(rig, &place, [0.1; 2], Peep::default(), cam);
                b.eyes(rig, &place, vec2(0.0, 0.1), 0.6, [peep; 2], cam);
            }
            "tumbles" => b.draw(rig, &(Affine3A::from_translation(Vec3::Y * 0.9) * Affine3A::from_rotation_x(t) * turn), [0.1; 2], Peep::default(), cam),
            _ => b.draw(rig, &turn, [0.16; 2], if with == "peeps" { peep } else { Peep::default() }, cam),
        }
    })
}
