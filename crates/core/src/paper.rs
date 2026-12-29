//! Words that do not come out of its beak: letters it leaves or sends, and the wooden sign beside the empty nest.
//!
//! Both are painted once and kept; what is drawn every frame is only the picture of them.
use crate::bubble::{keep_clear, Rect};
use crate::canvas::{capsule, circle, ink, round_box, tone, Canvas, Coat, SHADE};
use crate::text::{self, tint};
use crate::util::{back_out, smooth};
use glam::{Mat2, Vec2};
use std::cell::RefCell;

/// All sizes are in 1/96 inch. How far the shade reaches around them:
pub(crate) const SOFT: f32 = 12.0;

thread_local! {
    /// The last few that were painted, by what is written on them and their scale.
    static KEPT: RefCell<Vec<(String, Canvas)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn kept(key: String, paint: impl FnOnce() -> Canvas, show: impl FnOnce(&Canvas)) {
    KEPT.with_borrow_mut(|all| {
        let i = all.iter().position(|k| k.0 == key).unwrap_or_else(|| {
            if all.len() > 3 {
                all.remove(0);
            }
            all.push((key, paint()));
            all.len() - 1
        });
        show(&all[i].1);
    });
}
/// Whoever had them painted is gone: nobody will ask for them again. (Something else that is still to be seen is painted once more.)
pub(crate) fn forget() {
    // (As a thread ends they may be gone already.)
    let _ = KEPT.try_with(|all| all.borrow_mut().clear());
}
/// So many of them are there.
#[cfg(test)]
pub(crate) fn keeps() -> usize {
    KEPT.with_borrow(Vec::len)
}

/// `shown` 0 to 1: it unfolds and comes nearer; at 1 it lies still, on whole pixels. No bubble covers it.
pub(crate) fn unfold(c: &mut Canvas, px: &Canvas, mid: Vec2, shown: f32) {
    let half = Vec2::new(px.w as f32, px.h as f32) * 0.5;
    if shown > 0.3 {
        keep_clear(Rect::around(mid, half - SOFT));
    }
    if shown >= 1.0 {
        let at = (mid - half).round();
        c.lay(px, at.x as i32, at.y as i32, 1.0);
    } else if shown > 0.0 {
        let k = back_out(shown);
        // Folded in the middle at first, and not quite straight.
        let by = Mat2::from_angle((1.0 - k) * 0.35) * Mat2::from_diagonal(Vec2::new(0.55 + 0.45 * k, 0.12 + 0.88 * k));
        c.place(px, half, mid + Vec2::Y * (1.0 - k) * half.y * 0.6, by, smooth(0.0, 0.35, shown));
    }
}

/// A letter: a small sheet of warm white paper. Its text may have about sixty letters; the sheet gets as high as it needs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paper {
    pub title: Option<String>,
    pub text: String,
    /// The last line, at the right: who wrote it, or when it will be back. Its wet footprint is beside it.
    pub foot: Option<String>,
}

const WIDE: f32 = 220.0;
const EDGE: f32 = 19.0;
const LETTER: f32 = 14.0;
const LINE: f32 = 22.0;
const TITLE: f32 = 27.0;
const FOOT: f32 = 30.0;
const PEN: u32 = 0x5B4030;

impl Paper {
    fn lines(&self) -> Vec<String> {
        text::wrap(&self.text, (WIDE - 2.0 * EDGE) / LETTER, false)
    }
    /// Pixels, without the shade. `scale`: pixels per 1/96 inch.
    pub fn size(&self, scale: f32) -> Vec2 {
        self.high(self.lines().len()) * scale
    }
    fn high(&self, lines: usize) -> Vec2 {
        let title = if self.title.is_some() { TITLE } else { 4.0 };
        Vec2::new(WIDE, (15.0 + title + LINE * lines as f32 + FOOT + 9.0).max(112.0))
    }
    /// `mid`: its middle. `shown` 0 to 1: it unfolds.
    pub fn draw(&self, c: &mut Canvas, mid: Vec2, scale: f32, shown: f32) {
        kept(format!("{self:?}{scale}"), || self.paint(scale), |px| unfold(c, px, mid, shown));
    }

    fn paint(&self, s: f32) -> Canvas {
        let lines = self.lines();
        let half = (self.high(lines.len()) * s * 0.5).round();
        let pad = (SOFT * s).ceil();
        let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (2.0 * (half.y + pad)) as usize);
        let mid = half + pad;
        sheet(&mut c, mid, half, s, WARM);
        let (left, right, top) = (pad + EDGE * s, pad + 2.0 * half.x - EDGE * s, pad + 15.0 * s);
        let mut y = top;
        if let Some(t) = &self.title {
            let size = (15.5 * s).round();
            text::write(&mut c, Vec2::new(left, y + 8.0 * s), size, ink(0xB0642C, 1.0), t);
            y += TITLE * s;
        } else {
            y += 4.0 * s;
        }
        let size = (LETTER * s).round();
        for l in &lines {
            // Faint dots to write along.
            let foot = (y + LINE * s - 3.0 * s).round();
            for k in 0..((right - left) / (4.0 * s)) as i32 {
                c.shape(Vec2::new(left + (k as f32 + 0.5) * 4.0 * s, foot + 0.5), 2.0 * s, ink(0xDDBB8A, 0.55), |p| circle(p, 0.55 * s));
            }
            text::write(&mut c, Vec2::new(left, y + 9.0 * s), size, ink(PEN, 1.0), l);
            y += (LINE * s).round();
        }
        let low = pad + 2.0 * half.y - 21.0 * s;
        print(&mut c, Vec2::new(right - 8.0 * s, low - 1.0 * s), 13.0 * s, 0.30, 1.0);
        if let Some(f) = &self.foot {
            let size = (13.0 * s).round();
            let w = text::measure(f, size).x;
            text::write(&mut c, Vec2::new(right - 27.0 * s - w, low + 2.0 * s), size, ink(0x8C6A4E, 1.0), f);
        }
        c
    }
}

/// Repeats for ever, looks like chance: 0 to 1.
fn grain(x: i32, y: i32) -> f32 {
    let h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77);
    let h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D);
    ((h ^ h >> 13) & 1023) as f32 / 1023.0
}

/// Colours of a sheet: above, below, along its edge, in the shade of its folds.
pub(crate) const WARM: [u32; 4] = [0xFFFDF6, 0xFBF0DC, 0xE2C79B, 0xC79A63];

/// The sheet, with the fibres of good paper and the two folds it was sent with.
pub(crate) fn sheet(c: &mut Canvas, mid: Vec2, half: Vec2, s: f32, tones: [u32; 4]) {
    let [top, low, edge, crease] = tones.map(tone);
    let warm = tone(SHADE);
    let soft = (SOFT - 3.0) * s;
    let round = 9.0 * s;
    for y in 0..c.h {
        for x in 0..c.w {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid;
            let d = round_box(p, half, round);
            let body = (0.5 - d).clamp(0.0, 1.0);
            let k = if body < 1.0 { (1.0 - round_box(p - Vec2::Y * 3.0 * s, half, round).max(0.0) / soft).max(0.0) } else { 0.0 };
            if body == 0.0 && k == 0.0 {
                continue;
            }
            let v = p.y / half.y;
            let mut colour = top.lerp(low, (0.5 + 0.5 * v) * 0.8);
            // Fibres lie across; each is a few pixels long.
            let fibre = grain((p.x / (5.0 * s)).floor() as i32, (p.y / s).floor() as i32) + grain((p.x / (2.0 * s)).floor() as i32 + 99, (p.y / (2.0 * s)).floor() as i32);
            colour -= tone(0x1A1C22) * ((fibre - 1.0) * 0.10) * glam::Vec4::new(1.0, 1.0, 1.0, 0.0);
            // A fold: light on one side, shade on the other.
            for f in [-0.34f32, 0.34] {
                let q = (p.y - f * half.y) / s;
                let fold = if q < 0.0 { (1.0 + q / 5.0).max(0.0) * -0.022 } else { (1.0 - q / 7.0).max(0.0) * 0.030 };
                colour = if fold < 0.0 { colour.lerp(tone(0xFFFFFF), -fold * 18.0) } else { colour.lerp(crease, fold * 3.4) };
            }
            let hair = (1.0 - (d + 0.5 * s).abs() / (0.8 * s)).clamp(0.0, 1.0);
            let colour = colour.min(tone(0xFFFFFF));
            c.put(x, y, colour.lerp(edge, hair * 0.8) * body + warm * (0.26 * k * k * (1.0 - body)));
        }
    }
}

/// The print of a wet webbed foot: `r` is half its height, `turn` where its toes point (0: up). For paper, and for
/// wherever else it walks.
pub fn print(c: &mut Canvas, mid: Vec2, r: f32, turn: f32, a: f32) {
    let (sin, cos) = turn.sin_cos();
    c.wash(mid, r * 1.3, |p| {
        let q = Vec2::new(p.x * cos + p.y * sin, p.y * cos - p.x * sin) / r - Vec2::Y * 0.80;
        // Three toes from the heel, and the web that hangs between them: it ends in two shallow bows.
        let toe = |a: f32, long: f32| capsule(q, Vec2::ZERO, Vec2::new(a.sin(), -a.cos()) * long, 0.115);
        let toes = toe(0.0, 1.62).min(toe(0.62, 1.42)).min(toe(-0.62, 1.42)).min(circle(q, 0.18));
        let (far, way) = (q.length(), q.x.atan2(-q.y).abs());
        let bow = 1.20 + 1.1 * (way - 0.31).powi(2);
        let web = (far - bow).max(far * (way - 0.62).clamp(-1.0, 1.0));
        let part = |d: f32| (0.5 - d * r).clamp(0.0, 1.0);
        (0x4F8DB8, a * (part(web) * 0.34).max(part(toes) * 0.52))
    });
}

/// A small board of wood with one line on it (up to twelve letters), on a short post.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sign {
    pub words: String,
}

const POST: f32 = 24.0;

impl Sign {
    /// Pixels, with its post, without the shade.
    pub fn size(&self, scale: f32) -> Vec2 {
        Vec2::new(text::measure(&self.words, (LETTER * scale).round()).x + 34.0 * scale, (34.0 + POST) * scale)
    }
    /// `mid`: its middle. `shown` 0 to 1: it is put up.
    pub fn draw(&self, c: &mut Canvas, mid: Vec2, scale: f32, shown: f32) {
        kept(format!("{self:?}{scale}"), || self.paint(scale), |px| unfold(c, px, mid, shown));
    }
    fn paint(&self, s: f32) -> Canvas {
        let half = (self.size(s) * 0.5).ceil();
        let pad = (SOFT * s).ceil();
        let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (2.0 * (half.y + pad)) as usize);
        let board = Vec2::new(half.x, 17.0 * s);
        let mid = Vec2::new(half.x + pad, pad + board.y);
        plank(&mut c, mid + Vec2::new(0.0, board.y + POST * 0.5 * s - 4.0 * s), Vec2::new(5.0, POST * 0.5 + 4.0) * s, 3.0 * s, s, true);
        plank(&mut c, mid, board, 8.0 * s, s, false);
        for x in [-1.0, 1.0] {
            nail(&mut c, mid + Vec2::new(x * (board.x - 8.0 * s), 0.0), 1.9 * s);
        }
        let size = (LETTER * s).round();
        carve(&mut c, mid - Vec2::new(text::measure(&self.words, size).x * 0.5, 0.0), size, &self.words);
        c
    }
}

/// Words burnt into wood: dark, with light on the lower brim.
pub(crate) fn carve(c: &mut Canvas, at: Vec2, size: f32, words: &str) {
    text::write(c, at + Vec2::Y * (size * 0.06).round().max(1.0), size, ink(0xFFEBC4, 0.75), words);
    text::write(c, at, size, ink(0x55300F, 1.0), words);
}

pub(crate) fn nail(c: &mut Canvas, at: Vec2, r: f32) {
    let coat = Coat { top: 0xC98F57, low: 0x7B4A22, rim: ink(0x6A3E1A, 0.8), wide: r * 0.35, soft: r * 0.6, shade: 0.25 };
    c.thing(at, Vec2::splat(r), &coat, 1.0, |p| (circle(p, r), 0.0));
}

/// A piece of light wood with rounded edges. `up`: its grain runs up, not across.
pub(crate) fn plank(c: &mut Canvas, mid: Vec2, half: Vec2, round: f32, s: f32, up: bool) {
    let (light, dark) = (0xF3CC92, 0xDDA468);
    let coat = Coat { top: light, low: dark, rim: ink(0x9A6231, 1.0), wide: 1.2 * s, soft: 7.0 * s, shade: 0.34 };
    c.thing(mid, half, &coat, 1.0, |p| {
        let d = round_box(p, half, round);
        // Light along the upper edge.
        (d, (1.0 - (d + 2.0 * s).abs() / (1.2 * s)).clamp(0.0, 1.0) * smooth(-0.3, -0.8, p.y / half.y) * 0.55)
    });
    // The grain: lines that follow each other, and bend around a knot.
    let vein = tint(dark, -0.55);
    c.wash(mid, half.max_element(), |p| {
        let d = round_box(p, half, round);
        if d > -1.2 * s {
            return (0, 0.0);
        }
        let q = if up { Vec2::new(p.y, p.x) } else { p } / s;
        let knot = (q - Vec2::new(-0.30 * half.x / s, 5.0)) / Vec2::new(16.0, 5.0);
        let v = q.y + (q.x * 0.045).sin() * 2.2 + (q.x * 0.013 + 1.0).sin() * 3.0 + 3.4 * (-knot.length_squared()).exp() * knot.y.signum();
        let line = 1.0 - ((v / 4.6).rem_euclid(1.0) - 0.5).abs() * 2.0;
        let fade = 0.5 + 0.5 * (q.x * 0.03 + (v / 4.6).floor() * 2.4).sin();
        (vein, smooth(0.70, 1.0, line) * (0.10 + 0.16 * fade))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_as_big_as_it_says() {
        let text = "第一次自己出门，有点紧张。地方不远，芦苇塘第三丛。想叫我就叫，听不听得见看风。我把胡萝卜让给了一只乌龟，它说谢谢。";
        for (title, text) in [(None, "嘎。"), (Some("出门几天".to_string()), text)] {
            let p = Paper { title, text: text.into(), foot: Some("15:40 前一定回".into()) };
            for scale in [1.0, 1.5] {
                let size = p.size(scale);
                assert!(size.x == 220.0 * scale && size.y >= 110.0 * scale && size.y < 200.0 * scale, "{size}");
                let mut c = Canvas::new(500, 500);
                p.draw(&mut c, Vec2::splat(250.0), scale, 1.0);
                // Solid paper, but for the round corners, and nothing solid beyond.
                let solid = c.px.iter().filter(|p| p[3] == 255).count() as f32;
                assert!((solid / (size.x * size.y) - 1.0).abs() < 0.03, "{solid} {size}");
            }
        }
    }
}
