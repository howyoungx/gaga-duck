//! Mail: a sheet that is held up to be read, and a letter on its way to the pond.
use super::camp::{Camp, Thing};
use super::picture::{self, Picture};
use crate::canvas::{circle, ink, round_box, Canvas, Coat};
use crate::paper::{self, Paper, SOFT};
use crate::props::bundle::{self, Card, Shine};
use crate::rig::{Cam, Rig};
use crate::text;
use crate::util::{back_out, bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// What is written on a sheet.
#[derive(Debug)]
pub enum Page {
    /// Its own paper.
    Letter(Paper),
    /// A picture, what it wrote under it, and the day it was stamped (month, day).
    Card(Picture, String, [u8; 2]),
    /// The aunt takes the good blue paper.
    Aunt(String),
}

// In 1/96 inch, like the paper of its letters: width, margin, size of the letters, from line to line, the last line.
const WIDE: f32 = 220.0;
const EDGE: f32 = 19.0;
const LETTER: f32 = 14.0;
const LINE: f32 = 22.0;
const FOOT: f32 = 29.0;
/// The picture on a card, and the white around it.
const PICTURE: Vec2 = Vec2::new(202.0, 111.0);
const FRAME: f32 = 9.0;
/// Paper of the aunt: above, below, along its edge, in the shade of its folds.
const BLUE: [u32; 4] = [0xF6FAFE, 0xDDE9F5, 0xA9BFD6, 0x86A3C4];

/// One sheet, held up to be read.
pub struct Sheet {
    pub what: Thing,
    page: Page,
    /// 0 folded, 1 open.
    pub shown: f32,
    pub closing: bool,
    /// Where it lay, where its middle is, half its size: duck units on the stage, as pointers see it.
    from: Vec2,
    pub mid: Vec2,
    pub half: Vec2,
}

impl Sheet {
    pub fn new(what: Thing, page: Page, from: Vec2) -> Self {
        Sheet { what, page, shown: 0.0, closing: false, from, mid: from, half: Vec2::ZERO }
    }
    /// Pixels, without the shade. `scale`: pixels for 1/96 inch.
    pub fn size(&self, scale: f32) -> Vec2 {
        let high = |words: &str| LINE * lines(words).len() as f32 + FOOT;
        match &self.page {
            Page::Letter(p) => p.size(scale),
            Page::Card(_, words, _) => Vec2::new(WIDE, FRAME + PICTURE.y + 6.0 + high(words) + 3.0) * scale,
            Page::Aunt(words) => Vec2::new(WIDE, 17.0 + high(words) + 8.0) * scale,
        }
    }
    pub fn holds(&self, p: Vec2) -> bool {
        self.shown > 0.3 && ((p - self.mid).abs() - self.half).max_element() < 0.0
    }
    /// It is on its way in or out.
    pub fn lively(&self) -> bool {
        self.closing || self.shown < 1.0
    }
    pub fn step(&mut self, dt: f32) {
        self.shown = (self.shown + if self.closing { -dt / 0.26 } else { dt / 0.42 }).clamp(0.0, 1.0);
    }

    /// `inch`: duck units for 1/96 inch.
    pub fn draw(&self, c: &mut Canvas, cam: &Cam, inch: f32) {
        let scale = inch * cam.unit;
        let mid = self.from.lerp(self.mid, smooth(0.0, 0.8, self.shown));
        let mid = Vec2::new(cam.x + mid.x * cam.unit, cam.y - mid.y * cam.unit);
        match &self.page {
            Page::Letter(p) => p.draw(c, mid, scale, self.shown),
            page => paper::kept(format!("{page:?}{scale}"), || self.paint(scale), |px| paper::unfold(c, px, mid, self.shown)),
        }
    }

    fn paint(&self, s: f32) -> Canvas {
        let half = (self.size(s) * 0.5).round();
        let pad = (SOFT * s).ceil();
        let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (2.0 * (half.y + pad)) as usize);
        let mid = half + pad;
        let right = pad + 2.0 * half.x - EDGE * s;
        let low = pad + 2.0 * half.y;
        match &self.page {
            Page::Letter(_) => {}
            Page::Card(what, words, day) => {
                let coat = Coat { top: 0xFFFEFA, low: 0xFAF1E0, rim: ink(0xE2C79B, 0.9), wide: 0.7 * s, soft: (SOFT - 3.0) * s, shade: 0.24 };
                c.thing(mid, half, &coat, 1.0, |p| (round_box(p, half, 4.0 * s), 0.0));
                let (w, h) = ((PICTURE.x * s).round() as usize, (PICTURE.y * s).round() as usize);
                let at = ((c.w - w) / 2, (pad + FRAME * s).round() as usize);
                for (row, px) in picture::paint(*what, w, h).chunks_exact(w).enumerate() {
                    c.px[(at.1 + row) * c.w + at.0..][..w].copy_from_slice(px);
                }
                write(&mut c, words, Vec2::new(pad, at.1 as f32 + h as f32 + 6.0 * s), s);
                sign(&mut c, "芦苇塘", Vec2::new(right + 4.0 * s, low - 16.0 * s), s, 0x8C6A4E);
                let (side, tone) = what.mark();
                stamp(&mut c, Vec2::new(mid.x + side * (0.5 * w as f32 - 24.0 * s), at.1 as f32 + 24.0 * s), *day, s, tone);
            }
            Page::Aunt(words) => {
                paper::sheet(&mut c, mid, half, s, BLUE);
                write(&mut c, words, Vec2::new(pad, pad + 17.0 * s), s);
                sign(&mut c, "大鹅姨妈", Vec2::new(right, low - 21.0 * s), s, 0x5B7BA3);
            }
        }
        c
    }
}

fn lines(words: &str) -> Vec<String> {
    text::wrap(words, (WIDE - 2.0 * EDGE) / LETTER, false)
}
/// The words, line by line; `at`: the upper left corner of their part of the sheet.
fn write(c: &mut Canvas, words: &str, at: Vec2, s: f32) {
    for (i, l) in lines(words).iter().enumerate() {
        text::write(c, at + Vec2::new(EDGE, LINE * (i as f32 + 0.45)) * s, (LETTER * s).round(), ink(0x5B4030, 1.0), l);
    }
}
/// Whoever sent it: a name, and a wet foot on the paper. `at`: its right end.
fn sign(c: &mut Canvas, name: &str, at: Vec2, s: f32, tone: u32) {
    let size = (13.0 * s).round();
    paper::print(c, at + Vec2::new(-8.0, -1.0) * s, 11.5 * s, 0.30, 1.0);
    text::write(c, at + Vec2::new(-25.0 * s - text::measure(name, size).x, s), size, ink(tone, 1.0), name);
}
/// The postmark: two rings with the day between them, a little faint and not quite straight.
fn stamp(c: &mut Canvas, mid: Vec2, day: [u8; 2], s: f32, tone: u32) {
    c.wash(mid, 19.0 * s, |p| {
        let ring = |r: f32, half: f32| (0.5 + half * s - (circle(p, r * s)).abs()).clamp(0.0, 1.0);
        let bar = (0.5 + 0.55 * s - (p.y.abs() - 6.5 * s).abs()).clamp(0.0, 1.0) * (0.5 - circle(p, 13.5 * s)).clamp(0.0, 1.0);
        // Ink does not take everywhere.
        let worn = 0.62 + 0.38 * (p.x * 0.31 / s + p.y * 0.17 / s + 0.6).sin();
        (tone, 0.92 * worn * ring(16.5, 0.65).max(ring(13.5, 0.4)).max(bar))
    });
    let day = format!("{}.{}", day[0], day[1]);
    let size = (10.0 * s).round();
    text::write(c, mid - Vec2::new(0.5 * text::measure(&day, size).x, 0.0), size, ink(tone, 0.95), &day);
}

/// People's letter on its way: folded to a boat or to a plane, and off to the pond.
pub struct Sent {
    plane: bool,
    /// The side it goes to: 1 right, -1 left.
    side: f32,
    pub t: f32,
}

/// Until it is folded; until the boat lies on the water; until it is out of sight.
const FOLDED: f32 = 0.85;
const AFLOAT: f32 = 1.65;
const GONE: f32 = 5.2;

impl Sent {
    pub fn new(plane: bool, side: f32) -> Self {
        Sent { plane, side, t: 0.0 }
    }
    pub fn over(&self) -> bool {
        self.t > GONE
    }
    /// True in the one step in which it is folded; in which the boat touches the water.
    pub fn folds(&self, dt: f32) -> bool {
        self.t >= 0.5 && self.t - dt < 0.5
    }
    pub fn dips(&self, dt: f32) -> bool {
        !self.plane && self.t >= AFLOAT && self.t - dt < AFLOAT
    }
    /// Where the boat is on the water (right, towards us), and how large it still looks. It is launched beside the nest,
    /// and nothing stands in front of it.
    fn sail(&self, t: f32) -> (Vec2, f32) {
        let k = ((t - AFLOAT) / (GONE - AFLOAT)).clamp(0.0, 1.0).powf(1.2);
        (Vec2::new(self.side * lerp(1.20, 2.40, k), lerp(0.55, -1.75, k)), lerp(1.0, 0.30, k) * smooth(1.0, 0.9, k))
    }
    /// Where the plane is on the stage.
    fn fly(&self, t: f32) -> Vec3 {
        let k = (t - FOLDED - 0.25) / (GONE - 1.2 - FOLDED);
        let back = -0.16 * bump((t - FOLDED) / 0.5);
        let k = k.max(0.0);
        Vec3::new(self.side * (1.55 * k + back), 1.10 - 0.30 * bump(k * 1.6) + 0.75 * k * k, 0.4 - 2.6 * k)
    }
    /// How far its nose points upwards: a little until it flies, and from then on to where it will be in a moment.
    fn nose(&self) -> f32 {
        let way = self.fly(self.t + 0.25) - self.fly(self.t);
        lerp(0.15, way.y.atan2(way.x.abs()), smooth(FOLDED + 0.20, FOLDED + 0.50, self.t))
    }
    pub fn props(&self, camp: &Camp, rig: &mut Rig, cam: &Cam) {
        let by = &Shine::NONE;
        let up = camp.shift.extend(0.0);
        // It rises out of the nest and folds itself.
        let hold = up + Vec3::new(0.0, lerp(0.45, 1.10, back_out(self.t / 0.45)), 0.4);
        if self.t < 0.68 {
            let k = back_out(self.t / 0.35) * 1.3;
            let flat = Vec3::new(k * smooth(0.68, 0.48, self.t), k, k);
            return bundle::card(Card::Reply, rig, &Affine3A::from_scale_rotation_translation(flat, Quat::from_rotation_z(-0.06), hold), cam, by);
        }
        let open = back_out((self.t - 0.68) / 0.25);
        let turn = if self.side > 0.0 { 0.0 } else { PI };
        if self.plane {
            let (at, rise) = (self.fly(self.t), self.nose());
            let small = lerp(1.0, 0.30, smooth(1.2, GONE - 0.4, self.t)) * smooth(GONE - 0.5, GONE - 1.0, self.t);
            let turned = Quat::from_rotation_y(turn + 0.35 * self.side) * Quat::from_rotation_z(rise) * Quat::from_rotation_x(0.35 + 0.25 * (self.t * 2.6).sin());
            return bundle::plane(rig, &Affine3A::from_scale_rotation_translation(Vec3::new(open, 1.0, 1.0) * small, turned, up + at), cam, by);
        }
        let (at, small) = self.sail(self.t);
        let next = self.sail(self.t + 0.05).0 - at;
        let sails = smooth(AFLOAT - 0.1, AFLOAT + 0.8, self.t);
        let yaw = if self.side > 0.0 { 0.0 } else { PI } + sails * (((-next.y).atan2(next.x.abs())) * self.side * 0.55);
        // It glides down beside the nest, dips in, and rocks from then on.
        let down = smooth(FOLDED, AFLOAT, self.t);
        let dip = (self.t - AFLOAT).max(0.0);
        let rock = Quat::from_rotation_z(0.10 * (dip * 4.2).sin() * smooth(0.0, 0.3, dip) - 0.22 * bump(down) * smooth(AFLOAT, FOLDED, self.t)) * Quat::from_rotation_x(0.07 * (dip * 3.1).sin());
        let on = camp.ground(at) + Vec3::Y * (-0.05 * (-3.0 * dip).exp() * (dip * 9.0).sin());
        let at = hold.lerp(on, down).with_y(lerp(hold.y, on.y, down * down));
        bundle::boat(rig, &Affine3A::from_scale_rotation_translation(Vec3::new(open, 1.0, 1.0) * small, Quat::from_rotation_x(0.22) * Quat::from_rotation_y(yaw) * rock, at), cam, by);
    }
    /// Rings on the water where it has been.
    pub fn air(&self, camp: &Camp, c: &mut Canvas, cam: &Cam) {
        if self.plane {
            return;
        }
        for k in 0..6 {
            let from = AFLOAT + 0.50 * k as f32;
            let age = self.t - from;
            if (0.0..1.8).contains(&age) {
                let (at, small) = self.sail(from);
                // The first one is the splash.
                camp.ring(c, cam, at, (0.16 + 0.34 * age) * small, 0.034 * small, if k == 0 { 0.9 } else { 0.55 } * smooth(1.8, 0.2, age) * small);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plane_does_not_turn_at_once() {
        let nose = |k: usize| Sent { t: 0.68 + k as f32 / 60.0, ..Sent::new(true, 1.0) }.nose();
        let most = (0..240).map(|k| (nose(k + 1) - nose(k)).abs()).fold(0.0, f32::max);
        assert!(most < 0.08, "it turns by {most:.2} from one picture to the next");
    }
}
