//! How the menu looks, and where its parts go: as the page shows it (site/menu.js, and .menu in site/style.css). All that can be said
//! about it without Windows. Sizes are those of the page, times the scale of the screen.
use crate::screens::Rect;
use gaga_core::canvas::{capsule, heart, ink, round_box, Canvas};
use gaga_core::glam::{Mat2, Vec2};
use gaga_core::menu::{id, Item};
use gaga_core::text;

const INK: u32 = 0x45301F;
const SOFT: u32 = 0x7D6450;
const PAPER: u32 = 0xFBF0D8;
const BUTTER: u32 = 0xFFDC85;
const BEAK: u32 = 0xDD5418;
const SHADE: u32 = 0x2B1B10;
const FULL: u32 = 0xE8603C;
const EMPTY: u32 = 0xD9BFA4;

const PAD: f32 = 8.0;
const ROW: f32 = 36.0;
const NOTE: f32 = 35.0;
const HEARTS: f32 = 19.0;
const LINE: f32 = 15.0;
const LETTER: f32 = 15.0;
/// Between the side of a line and its words; and what a tick takes of that.
const SIDE: f32 = 14.0;
const TICK: f32 = 27.0;
/// It keeps so far from the edges of the screen.
const EDGE: f32 = 8.0;
/// Seconds it takes to unfold.
const UNFOLD: f64 = 0.28;

/// The spring of the page: `linear()` with these stops.
fn spring(t: f32) -> f32 {
    const AT: [(f32, f32); 10] =
        [(0.0, 0.0), (0.07, 0.28), (0.19, 1.12), (0.25, 1.27), (0.32, 1.21), (0.47, 0.95), (0.53, 0.92), (0.72, 1.01), (0.80, 1.02), (1.0, 1.0)];
    AT.windows(2).find(|w| t < w[1].0).map_or(1.0, |w| w[0].1 + (w[1].1 - w[0].1) * (t.max(0.0) - w[0].0) / (w[1].0 - w[0].0))
}

/// Something that is on or off, or one of several: room is kept for its tick.
fn ticks(id: u32) -> bool {
    matches!(id, id::TALK | id::ROAM | id::AUTOSTART) || (id::SIZE..id::WRITE).contains(&id) || (id::SASS..id::HOURS).contains(&id) || (id::WEAR..id::SIGN_DOWN).contains(&id)
}

/// What the pointer or the keys can stand on.
pub fn takes(item: &Item) -> bool {
    match item {
        Item::Do { on, .. } => *on,
        Item::Sub { .. } => true,
        Item::Line => false,
    }
}

/// The number by which the duck knows a line: for one that opens others, that of the first of them.
pub fn first(item: &Item) -> u32 {
    match item {
        Item::Do { id, .. } => *id,
        Item::Sub { items, .. } => items.iter().map(first).find(|id| *id != 0).unwrap_or(0),
        Item::Line => 0,
    }
}

/// Hearts, how many of them are full, and the words after them.
fn hearts(text: &str) -> (usize, usize, &str) {
    let words = text.trim_start_matches(['♥', '♡']);
    let all = &text[..text.len() - words.len()];
    (all.chars().count(), all.matches('♥').count(), words.trim_start())
}

/// Which lines are marked: the one that has been pointed at, and the one whose menu is open. `ring`: that was done with the keys.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marks {
    pub focus: Option<usize>,
    pub open: Option<usize>,
    pub ring: bool,
}

pub struct Panel {
    pub items: Vec<Item>,
    /// Where on the desktop it is, once unfolded.
    pub at: Rect,
    /// The line whose menu is open.
    pub open: Option<usize>,
    s: f32,
    /// Top and height of every line, from its own top.
    rows: Vec<(f32, f32)>,
    /// How much of it is above what is to be seen, and the most that can be.
    scroll: f32,
    most: f32,
    /// It unfolds from here (from its corner), since then.
    pivot: Vec2,
    born: f64,
    /// The empty one with its shadow; the same with all that stands on it; and that on its way.
    back: Canvas,
    face: Canvas,
    pub out: Canvas,
    /// How far the picture reaches beyond it to the left and up.
    rim: (i32, i32),
    drawn: Option<(Marks, f32)>,
    settled: bool,
}

impl Panel {
    /// `screen`: what may be covered of it.
    pub fn new(items: Vec<Item>, s: f32, screen: &Rect, t: f64) -> Self {
        let signed = items.iter().any(|i| matches!(i, Item::Do { ticked: true, .. }));
        let (mut rows, mut y, mut wide) = (Vec::new(), PAD * s, 196.0 * s);
        for i in &items {
            let words = |t: &str| text::measure(t, LETTER * s).x + 2.0 * (PAD + SIDE) * s;
            let h = match i {
                Item::Line => LINE,
                Item::Sub { text, .. } => {
                    wide = wide.max(words(text) + 22.0 * s);
                    ROW
                }
                Item::Do { id, text, on, .. } => {
                    let (n, _, rest) = hearts(text);
                    wide = wide.max(words(rest) + if *on && Self::ticks(signed, *id) { TICK * s } else { 0.0 });
                    if *on { ROW } else { NOTE + if n > 0 { HEARTS } else { 0.0 } }
                }
            };
            let h = (h * s).round();
            rows.push((y, h));
            y += h;
        }
        let all = (y + PAD * s).ceil();
        let (w, h) = (wide.ceil(), all.min(screen.h() as f32 - 2.0 * EDGE * s).floor());
        let mut p = Panel {
            items, s, rows, scroll: 0.0, most: all - h, at: Rect::new(0, 0, w as i32, h as i32), open: None, pivot: Vec2::ZERO, born: t,
            back: Canvas::default(), face: Canvas::default(), out: Canvas::default(), rim: (0, 0), drawn: None, settled: false,
        };
        p.paper();
        p
    }

    fn ticks(signed: bool, id: u32) -> bool {
        ticks(id) || signed && (id >= id::SIGN && id < id::SIGN + gaga_core::acts::sign::CHOICES as u32 || id == id::ENOUGH)
    }

    /// The empty panel: its shadow, a thin edge, and the paper.
    fn paper(&mut self) {
        let s = self.s;
        let (w, h) = (self.at.w() as f32, self.at.h() as f32);
        // (While it unfolds it is a twelfth higher for a moment.)
        let more = (0.09 * h).ceil();
        let (left, up, down) = ((36.0 * s).ceil(), (12.0 * s).ceil() + more, (58.0 * s).ceil() + more);
        self.rim = (left as i32, up as i32);
        let mut c = Canvas::new((w + 2.0 * left) as usize, (h + up + down) as usize);
        // The shadow of a box is that of its width times that of its height.
        let (blur, inset, drop) = (25.0 * s, 18.0 * s, 24.0 * s);
        let step = |v: f32| 1.0 / (1.0 + (-1.702 * v / blur).exp());
        let soft = |v: f32, size: f32| (step(v - inset) - step(v - size + inset)).max(0.0);
        let across: Vec<f32> = (0..c.w).map(|x| soft(x as f32 + 0.5 - left, w)).collect();
        for y in 0..c.h {
            let a = 0.6 * soft(y as f32 + 0.5 - up - drop, h);
            for (x, b) in across.iter().enumerate() {
                // To nothing at the edge of the picture.
                let a = a * b - 0.008;
                if a > 0.004 {
                    c.blend(x, y, SHADE, a);
                }
            }
        }
        let half = Vec2::new(w, h) * 0.5;
        let mid = Vec2::new(left, up) + half;
        let reach = half.max_element() + 2.0 * s;
        c.shape(mid, reach, ink(INK, 0.08), |p| round_box(p, half + s, 21.0 * s));
        c.shape(mid, reach, ink(PAPER, 1.0), |p| round_box(p, half, 20.0 * s));
        self.back = c;
    }

    /// Puts it there. `pivot`: where it unfolds from, on the desktop.
    pub fn put(&mut self, x: i32, y: i32, pivot: Vec2) {
        self.at = self.at.moved(x - self.at.l, y - self.at.t);
        self.pivot = (pivot - Vec2::new(x as f32, y as f32)).clamp(Vec2::ZERO, Vec2::new(self.at.w() as f32, self.at.h() as f32));
    }

    /// The corner of its picture on the desktop.
    pub fn corner(&self) -> (i32, i32) {
        (self.at.l - self.rim.0, self.at.t - self.rim.1)
    }

    /// Where a line is on the desktop.
    pub fn row(&self, i: usize) -> Rect {
        let (y, h) = self.rows[i];
        let pad = (PAD * self.s) as i32;
        let top = self.at.t + (y - self.scroll) as i32;
        Rect::new(self.at.l + pad, top, self.at.r - pad, top + h as i32)
    }

    pub fn holds(&self, x: i32, y: i32) -> bool {
        (self.at.l..self.at.r).contains(&x) && (self.at.t..self.at.b).contains(&y)
    }

    /// Which line is there that does something.
    pub fn hit(&self, x: i32, y: i32) -> Option<usize> {
        if !self.holds(x, y) {
            return None;
        }
        (0..self.rows.len()).find(|i| takes(&self.items[*i]) && { let r = self.row(*i); (r.l..r.r).contains(&x) && (r.t..r.b).contains(&y) })
    }

    /// The line that is marked at first: the one that is chosen there, or else the first.
    pub fn start(&self) -> Option<usize> {
        self.items.iter().position(|i| matches!(i, Item::Do { ticked: true, .. })).or_else(|| self.next(None, 1))
    }

    /// The next line that does something, round and round. From nowhere: the first, or the last.
    pub fn next(&self, from: Option<usize>, by: i32) -> Option<usize> {
        let n = self.items.len() as i32;
        let from = from.map_or(if by > 0 { -1 } else { n }, |i| i as i32);
        (1..=n).map(|k| (from + by * k).rem_euclid(n) as usize).find(|i| takes(&self.items[*i]))
    }

    pub fn wheel(&mut self, by: f32) {
        self.scroll = (self.scroll + by * self.s).clamp(0.0, self.most).round();
    }

    /// The pointer rests on its upper or its lower edge, and there is more: which way.
    pub fn more(&self, x: i32, y: i32) -> f32 {
        let edge = (22.0 * self.s) as i32;
        if !self.holds(x, y) {
            0.0
        } else if self.scroll > 0.0 && y < self.at.t + edge {
            -1.0
        } else if self.scroll < self.most && y >= self.at.b - edge {
            1.0
        } else {
            0.0
        }
    }

    /// Scrolls until all of a line is to be seen.
    pub fn reveal(&mut self, i: usize) {
        let ((y, h), high, edge) = (self.rows[i], self.at.h() as f32, 24.0 * self.s);
        self.scroll = self.scroll.max(y + h + edge - high).min(y - edge).clamp(0.0, self.most).round();
    }

    /// Brings `out` up to date. Returns whether it is another picture than before.
    pub fn draw(&mut self, t: f64, marks: Marks) -> bool {
        let new = self.drawn != Some((marks, self.scroll));
        if new {
            self.write(marks);
            self.drawn = Some((marks, self.scroll));
        }
        let k = ((t - self.born) / UNFOLD) as f32;
        if k >= 1.0 {
            if new || !self.settled {
                self.out.clone_from(&self.face);
            }
            return !std::mem::replace(&mut self.settled, true) || new;
        }
        let e = spring(k);
        let by = Mat2::from_diagonal(Vec2::new(0.86 + 0.14 * e, 0.7 + 0.3 * e));
        let from = Vec2::new(self.rim.0 as f32, self.rim.1 as f32) + self.pivot;
        self.out.clear(self.face.w, self.face.h);
        self.out.place(&self.face, from, from, by, spring(k / 0.4).min(1.0));
        true
    }

    fn write(&mut self, marks: Marks) {
        let s = self.s;
        let (w, h) = (self.at.w() as usize, self.at.h() as usize);
        let signed = self.items.iter().any(|i| matches!(i, Item::Do { ticked: true, .. }));
        let mut c = Canvas::new(w, h);
        for (i, (item, &(y, high))) in self.items.iter().zip(&self.rows).enumerate() {
            let (y, left) = (y - self.scroll, (PAD + SIDE) * s);
            if y + high < 0.0 || y > h as f32 {
                continue;
            }
            let mid = y + high * 0.5;
            if marks.focus == Some(i) || marks.open == Some(i) {
                let half = Vec2::new(w as f32 * 0.5 - PAD * s, high * 0.5);
                let at = Vec2::new(w as f32 * 0.5, mid);
                c.shape(at, half.x + 1.0, ink(BUTTER, 1.0), |p| round_box(p, half, 13.0 * s));
                if marks.ring && marks.focus == Some(i) {
                    c.shape(at, half.x + 1.0, ink(BEAK, 1.0), |p| (round_box(p, half, 13.0 * s) + s).abs() - s);
                }
            }
            // Two strokes with round ends.
            let hook = |c: &mut Canvas, at: Vec2, turn: f32, all: [Vec2; 3], r: f32, colour| {
                let [a, b, d] = all.map(|p| Vec2::from_angle(turn).rotate(p) * s);
                c.shape(at, 13.0 * s, colour, |p| capsule(p, a, b, r * s).min(capsule(p, b, d, r * s)));
            };
            match item {
                Item::Line => {
                    let thick = s.round().max(1.0);
                    let top = (y + 7.0 * s).round();
                    for y in 0..thick as usize {
                        let y = top as i32 + y as i32;
                        if (0..h as i32).contains(&y) {
                            (((PAD + 12.0) * s) as usize..w - ((PAD + 12.0) * s) as usize).for_each(|x| c.blend(x, y as usize, INK, 0.11));
                        }
                    }
                }
                Item::Sub { text, .. } => {
                    text::write(&mut c, Vec2::new(left, mid), LETTER * s, ink(INK, 1.0), text);
                    let p = [Vec2::new(-3.75, -3.5), Vec2::new(3.5, -3.5), Vec2::new(3.5, 3.75)];
                    hook(&mut c, Vec2::new(w as f32 - left - 5.5 * s, mid), std::f32::consts::FRAC_PI_4, p, 1.25, ink(INK, 0.55));
                }
                Item::Do { id, text, on, ticked } => {
                    let (n, full, words) = hearts(text);
                    let x = left + if *on && Self::ticks(signed, *id) { TICK * s } else { 0.0 };
                    if *ticked {
                        let p = [Vec2::new(-6.5, -3.0), Vec2::new(-6.5, 3.5), Vec2::new(6.5, 3.5)];
                        hook(&mut c, Vec2::new(left + 8.0 * s, mid - 2.0 * s), -std::f32::consts::FRAC_PI_4, p, 1.5, ink(BEAK, 1.0));
                    }
                    let mut line = mid;
                    if !*on && n > 0 {
                        line = y + high - NOTE * 0.5 * s;
                        for k in 0..n {
                            let at = Vec2::new(left + (8.5 + 20.0 * k as f32) * s, y + (7.0 + 7.6) * s);
                            let (r, thick) = (7.6 * s, 0.68 * s);
                            if k < full {
                                c.shape(at, 12.0 * s, ink(FULL, 1.0), |p| heart(p, r) - thick);
                            } else {
                                c.shape(at, 12.0 * s, ink(EMPTY, 1.0), |p| heart(p, r).abs() - thick);
                            }
                        }
                    }
                    let (at, colour) = (Vec2::new(x, line), ink(if *on { INK } else { SOFT }, 1.0));
                    if *ticked {
                        text::write_heavy(&mut c, at, LETTER * s, colour, words);
                    } else {
                        text::write(&mut c, at, LETTER * s, colour, words);
                    }
                }
            }
        }
        // There is more above or below: there it fades into the paper, and a small arrow says so.
        let deep = (34.0 * s) as usize;
        for (there, up) in [(self.scroll > 0.0, true), (self.scroll < self.most, false)] {
            if !there {
                continue;
            }
            for d in 0..deep.min(h) {
                let k = (d as f32 / deep as f32 * 1.6 - 0.6).clamp(0.0, 1.0);
                let y = if up { d } else { h - 1 - d };
                for p in &mut c.px[y * w..(y + 1) * w] {
                    *p = p.map(|v| (v as f32 * k) as u8);
                }
            }
            let (at, way) = (11.0 * s, if up { -1.0 } else { 1.0 });
            let [a, b, d] = [Vec2::new(-4.5, -2.0 * way), Vec2::new(0.0, 2.5 * way), Vec2::new(4.5, -2.0 * way)].map(|p| p * s);
            let at = Vec2::new(w as f32 * 0.5, if up { at } else { h as f32 - at });
            c.shape(at, 9.0 * s, ink(INK, 0.55), |p| capsule(p, a, b, 1.25 * s).min(capsule(p, b, d, 1.25 * s)));
        }
        self.face.clone_from(&self.back);
        self.face.lay(&c, self.rim.0, self.rim.1, 1.0);
    }
}

// ---- where they go ----

/// As near to there as it is all on the screen.
fn fit(p: &Rect, screen: &Rect, s: f32, x: i32, y: i32) -> (i32, i32) {
    let edge = (EDGE * s) as i32;
    (x.min(screen.r - p.w() - edge).max(screen.l + edge), y.min(screen.b - p.h() - edge).max(screen.t + edge))
}

/// Where the first one goes, and whether the next ones open to the right. The duck reads along, and that is to be seen: a menu that would
/// cover its face stands beside that instead, on the side where there is room for what opens behind it as well.
pub fn beside(p: &Rect, screen: &Rect, s: f32, (x, y): (i32, i32), face: Option<Rect>) -> (i32, i32, bool) {
    let (x, y) = fit(p, screen, s, x, y);
    let Some(f) = face else { return (x, y, true) };
    let right = x + p.w() / 2 > (f.l + f.r) / 2;
    if !p.moved(x - p.l, y - p.t).meets(&f) {
        return (x, y, right);
    }
    let (gap, edge) = ((4.0 * s) as i32, (EDGE * s) as i32);
    let (after, before) = (f.r + gap, f.l - p.w() - gap);
    let fits = |right: bool, n: i32| if right { after + n * p.w() + edge < screen.r } else { before - (n - 1) * p.w() > screen.l + edge };
    match [(true, 2), (false, 2), (true, 1), (false, 1)].into_iter().find(|(r, n)| fits(*r, *n)) {
        Some((right, _)) => (if right { after } else { before }, y, right),
        None => (x, y, right),
    }
}

/// Where a further one goes: beside its line `r`, and on to the side where the last one went. It leaves the face free that reads along; for
/// that it goes up or down, as far as its line still leads into it. And where there is no room for it on either side it lies above or below
/// its line, over as little as possible of the menus it comes from.
pub fn seat(p: &Rect, screen: &Rect, s: f32, r: &Rect, from: &[Rect], face: Option<Rect>, right: bool) -> (i32, i32, bool) {
    let px = |v: f32| (v * s) as i32;
    let (wide, high, mid) = (p.w(), p.h(), (r.t + r.b) / 2);
    let mut best = (f32::MAX, (r.r, r.t, right));
    for side in [right, !right] {
        let at = if side { r.r + px(2.0) } else { r.l - wide - px(2.0) };
        let tops = [Some(r.t - px(PAD)), face.map(|f| f.b + px(4.0)), face.map(|f| f.t - high - px(4.0)), Some(r.b + px(2.0)), Some(r.t - high - px(2.0))];
        for to in tops.into_iter().flatten() {
            let (x, y) = fit(p, screen, s, at, to);
            if x == at && (y > mid - px(6.0) || y + high < mid + px(6.0)) {
                continue;
            }
            // (In the pixels of the page.)
            let over = |b: &Rect| ((x + wide).min(b.r) - x.max(b.l)).max(0) as f32 * ((y + high).min(b.b) - y.max(b.t)).max(0) as f32 / (s * s);
            let cost = from.iter().map(&over).sum::<f32>() + face.map_or(0.0, |f| 4.0 * over(&f)) + 3.0 * over(r)
                + 12.0 * ((y - r.t) as f32 / s + PAD).abs() + if side == right { 0.0 } else { 1500.0 };
            if cost < best.0 {
                best = (cost, (x, y, side));
            }
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0, 0, 1280, 760);

    #[test]
    fn it_leaves_the_face_free_and_stays_on_the_screen() {
        let p = Rect::new(0, 0, 200, 500);
        let face = Rect::new(900, 560, 1000, 640);
        let (x, y, _) = beside(&p, &SCREEN, 1.0, (950, 600), Some(face));
        let first = p.moved(x, y);
        assert!(!first.meets(&face) && first.b <= 752 && first.r <= 1272, "{first:?}");
        // In the corner there is room on the left only.
        let (x, y, right) = beside(&p, &SCREEN, 1.0, (1270, 100), None);
        assert_eq!((x, y, right), (1072, 100, true));
        let line = Rect::new(1080, 200, 1264, 236);
        let next = seat(&p, &SCREEN, 1.0, &line, &[p.moved(x, y)], None, right);
        assert_eq!(next, (878, 192, false));
    }

    #[test]
    fn arrows_go_round_and_skip_what_only_is_read() {
        let note = Item::Do { id: 0, text: "♥♥♡♡♡ 心情 40".into(), on: false, ticked: false };
        let line = |id| Item::Do { id, text: "喂它".into(), on: true, ticked: id == 2 };
        let mut p = Panel::new(vec![note, Item::Line, line(1), line(2)], 1.5, &SCREEN, 0.0);
        assert_eq!((p.next(None, 1), p.next(None, -1), p.next(Some(3), 1), p.next(Some(2), -1), p.start()), (Some(2), Some(3), Some(2), Some(3), Some(3)));
        p.put(100, 100, Vec2::ZERO);
        let r = p.row(2);
        assert_eq!((p.hit(r.l + 5, r.t + 5), p.hit(110, 115)), (Some(2), None));
        assert!(p.draw(0.05, Marks::default()) && p.draw(1.0, Marks::default()) && !p.draw(1.1, Marks::default()));
        assert_eq!(hearts("♥♥♡♡♡ 心情 40"), (5, 2, "心情 40"));
    }
}
