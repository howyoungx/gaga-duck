//! Its notebook: a line a day, and photographs. Nobody may look into it; which page would they like?
//!
//! It lies open beside the duck, or on a narrow screen under its feet. The right half of a page turns on, the left one back, and so does
//! the wheel. What it would rather not have written it hides: with its wing, or, standing on the book, with all of itself.
use super::big::{fetch, grasp, held, shifted, sized, Things, FETCH};
use super::keys::{k, osc, wig, wings};
use super::together::stop::Stop;
use super::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::{capsule, ink, round_box, Canvas, Coat};
use crate::fx::Bit;
use crate::grow::{self, card, diary, Says};
use crate::memory::Memory;
use crate::mesh::Mesh;
use crate::mien;
use crate::mood::today;
use crate::paper::{self, SOFT, WARM};
use crate::pet::Pet;
use crate::pose::Pose;
use crate::props::line::Line;
use crate::raster::hex;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Paint, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::text;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth, Now};
use glam::{vec2, vec3, Affine3A, Mat2, Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// Sheet 56 is done: notebook, album and card are in the menu.
pub const READY: bool = true;

/// People have chosen it. `album`: only the pages with a photograph.
pub(crate) fn opens(_p: &mut Pet, album: bool) -> Option<Box<dyn Act>> {
    Some(Box::new(Notebook::new(if album { "album" } else { "" })))
}
/// Its card is on their clipboard: it shows them what they have got, if it has a moment.
pub(crate) fn gives(p: &mut Pet) {
    let free = !(p.busy() || p.asleep() || p.hidden || p.gone().is_some() || p.brooding().is_some());
    let words = grow::line("card.gives", &mut p.bags, &mut p.rng);
    if !free {
        return p.answers(words);
    }
    let scale = p.area().scale.max(p.letters);
    let card = card::paint(p, SMALL * scale);
    p.play(Box::new(Gives { card, words, spread: Spread::default(), t: 0.0, shown: 0.0 }), 0.15);
}

pub const SAYS: Says = &[
    ("note.opens", &["不许看。……看哪页？", "写的是别人，长得像我。", "字歪，是桌子的事。", "这页没写你，就提了三次。"]),
    ("note.album", &["这张好看，可它是我。", "那时候我就这么懂事了。", "照片里那个，比我听话。", "往前翻，我会变小。"]),
    ("note.bare", &["……是笔先动的手。", "你看错了。字也看错了。", "这句我抄的，抄谁不说。", "写的是隔壁那只。"]),
    ("note.shuts", &["没卡住。我喜欢这样。", "是它自己要进去的。", "看完了？那就忘掉。", "疼的是本子，不是我。"]),
    ("card.gives", &["名片给你，鸭不给。", "上面写的，都往少了说。", "编号是我，别打错。", "拿去吧，别说认识我。"]),
];

// ---- where it lies ----

/// A page, in 1/96 inch, and so much of its cover is to be seen around it.
const PAGE: Vec2 = vec2(220.0, 154.0);
const CLOTH: f32 = 6.0;
const EDGE: f32 = 19.0;
/// Its near edge is so far beside the duck (duck units).
const NEAR: f32 = 0.84;
/// So large is the card that it shows.
const SMALL: f32 = 0.62;

/// Where something flat lies that is to be read.
#[derive(Clone, Copy, Default)]
struct Spread {
    /// 1 right of the duck, -1 left; under its feet if `below`, and it has got up so far for that.
    side: f32,
    below: bool,
    lift: f32,
    /// Its middle, and half of it: duck units, y up.
    mid: Vec2,
    half: Vec2,
    /// Duck units for 1/96 inch.
    inch: f32,
}
impl Spread {
    /// `size`: 1/96 inch. In every step: the screen may have become another one.
    fn fits(&mut self, c: &mut Ctx, size: Vec2) {
        self.inch = c.area.scale.max(c.letters) / c.unit;
        self.half = size * 0.5 * self.inch;
        let wide = 2.0 * self.half.x;
        if self.side == 0.0 {
            self.side = c.side(NEAR + wide, 1.0);
        }
        self.below = c.free(self.side) < NEAR + wide - 0.10;
        if !self.below {
            (self.lift, self.mid) = (0.0, vec2(self.side * (NEAR + self.half.x), (self.half.y + 0.07).max(0.78)));
            return;
        }
        let floor = (c.area.y + c.area.h - c.spot.y) / c.unit;
        self.lift = (2.0 * self.half.y + 0.12 - floor).max(0.0);
        let (lo, hi) = (self.half.x + 0.04 - c.free(-1.0), c.free(1.0) - self.half.x - 0.04);
        self.mid = vec2(if lo < hi { 0.0f32.clamp(lo, hi) } else { 0.5 * (lo + hi) }, self.lift + 0.10 - self.half.y);
    }
    fn room(&self) -> Room {
        let (lo, hi) = (self.mid - self.half - 0.2, self.mid + self.half + 0.2);
        Room::default().with(Room { left: -lo.x, right: hi.x, up: (hi.y + 0.1).max(2.75 + self.lift), down: -lo.y })
    }
    fn holds(&self, p: Vec2) -> bool {
        ((p - self.mid).abs() - self.half).max_element() < 0.0
    }
}

// ---- its pages ----

struct Leaf {
    day: String,
    nth: String,
    words: String,
    shot: Option<card::Shot>,
    praise: Option<&'static str>,
}

fn leaves(m: &Memory, now: Now, album: bool) -> Vec<Leaf> {
    let g = &m.grow;
    let today = today(now);
    let dated = |day: u32| {
        let at = now.later((day as f64 - now.date() as f64) * 86_400.0);
        (format!("{}月{}日", at.month, at.day), format!("第{}天", m.days(now.unix).saturating_sub(today.saturating_sub(day)).max(1)))
    };
    let mut shots: Vec<card::Shot> = g.moments.iter().filter(|q| q.day <= today).map(|q| (*q).into()).collect();
    shots.sort_by_key(|s| (s.day, s.kind));
    let photo = |s: card::Shot| {
        let (day, nth) = dated(s.day);
        Leaf { day, nth, words: card::words(s.kind).into(), shot: Some(s), praise: None }
    };
    if album && !shots.is_empty() {
        return shots.into_iter().map(photo).collect();
    }
    let mut days: Vec<u32> = g.pages.iter().map(|q| q.day).chain(shots.iter().map(|s| s.day)).filter(|d| *d <= today).collect();
    days.sort_unstable();
    days.dedup();
    let mut written = 0;
    let mut all: Vec<Leaf> = days.into_iter().map(|d| {
        if let Some(s) = shots.iter().find(|s| s.day == d) {
            return photo(*s);
        }
        let (day, nth) = dated(d);
        let page = g.pages.iter().find(|q| q.day == d);
        // Every fifth page says more than it wanted to; and the first one.
        let praise = (written % 5 == 0).then(|| diary::PRAISE[(written / 5 + diary::dice(g.id, 0)) % diary::PRAISE.len()]);
        written += 1;
        Leaf { day, nth, words: page.map_or(String::new(), |q| diary::text(q, g.id)), shot: None, praise }
    }).collect();
    all.push(Leaf { day: "明天".into(), nth: String::new(), words: "还没编好。别催，催了也写今天。".into(), shot: None, praise: None });
    all
}

// ---- how it is painted ----

const LETTER: f32 = 14.0;
const PEN: u32 = 0x5B4030;
const TEAL: [u32; 3] = [0x5FA39C, 0x47857F, 0x2F5F5B];

/// Cover and page are painted on canvases of the same size.
fn blank(s: f32) -> (Canvas, Vec2) {
    let pad = CLOTH + SOFT;
    let size = ((PAGE + 2.0 * pad) * s).ceil();
    (Canvas::new(size.x as usize, size.y as usize), size * 0.5)
}
fn cover(s: f32) -> Canvas {
    let (mut c, mid) = blank(s);
    let half = (PAGE * 0.5 + CLOTH) * s;
    let coat = Coat { top: TEAL[0], low: TEAL[1], rim: ink(TEAL[2], 1.0), wide: 1.2 * s, soft: (SOFT - 3.0) * s, shade: 0.30 };
    c.thing(mid, half, &coat, 1.0, |p| (round_box(p, half, 9.0 * s), 0.0));
    // The leaves under the one that is open.
    for (k, rgb) in [(3.0, 0xE3CDA4), (1.5, 0xF4E6C8)] {
        let half = PAGE * 0.5 * s;
        c.shape(mid + Vec2::splat(k * s), half.max_element() + 8.0 * s, ink(rgb, 1.0), |p| round_box(p, half, 8.0 * s));
    }
    c
}
/// One page. `side`: where the duck is, seen from the page, it writes what it hides.
fn paint(l: &Leaf, print: Option<&Canvas>, side: f32, on: [bool; 2], s: f32) -> Canvas {
    let (mut c, mid) = blank(s);
    let half = (PAGE * 0.5 * s).round();
    paper::sheet(&mut c, mid, half, s, WARM);
    let from = mid - half;
    let at = |x: f32, y: f32| from + vec2(x, y) * s;
    let write = |c: &mut Canvas, p: Vec2, size: f32, rgb: u32, words: &str| text::write(c, p, (size * s).round(), ink(rgb, 1.0), words);
    // The seam at the left, where the leaves are sewn in.
    for i in 0..9 {
        let p = at(6.5, 14.0 + 15.7 * i as f32);
        c.shape(p, 6.0 * s, ink(0xC98A5A, 0.75), |q| capsule(q, vec2(0.0, -3.0) * s, vec2(0.0, 3.0) * s, 0.7 * s));
    }
    let (mut left, mut y, mut wide) = (EDGE, 14.0, PAGE.x - 2.0 * EDGE);
    if l.shot.is_some() {
        // The photograph, on the side of the duck, with a strip of tape.
        let x = if side > 0.0 { EDGE + 45.0 } else { PAGE.x - EDGE - 45.0 };
        let (spot, turn) = (at(x, 0.5 * PAGE.y), Mat2::from_angle(-0.045 * side));
        let rim = vec2(48.0, 60.0) * s;
        let back = turn.inverse();
        c.wash(spot + vec2(1.0, 3.0) * s, 85.0 * s, |q| (0x8A5A30, 0.30 * (1.0 - round_box(back * q, rim, 3.0 * s).max(0.0) / (6.0 * s)).clamp(0.0, 1.0)));
        c.shape(spot, 80.0 * s, ink(0xFFFEFA, 1.0), |q| round_box(back * q, rim, 2.0 * s));
        if let Some(p) = print {
            let size = vec2(p.w as f32, p.h as f32);
            c.place(p, size * 0.5, spot + back.inverse() * vec2(0.0, -5.0) * s, turn * Mat2::from_diagonal(card::PRINT * s / size), 1.0);
        }
        c.shape(spot + turn * vec2(0.0, -60.0) * s, 24.0 * s, ink(0xF2B872, 0.72), |q| round_box(back * q, vec2(17.0, 5.5) * s, 0.5 * s));
        (left, wide) = (if side > 0.0 { EDGE + 102.0 } else { EDGE }, 84.0);
    }
    write(&mut c, at(left, y + 9.0), 15.5, 0xB0642C, &l.day);
    let size = (15.5 * s).round();
    if l.shot.is_some() {
        y += 20.0;
        write(&mut c, at(left, y + 8.0), 13.0, 0x9A7450, &l.nth);
    } else {
        let gone = text::measure(&l.day, size).x;
        write(&mut c, at(left, y + 9.5) + vec2(gone + 8.0 * s, 0.0), 13.0, 0x9A7450, &l.nth);
    }
    y += 24.0;
    let line = if l.shot.is_some() { 19.0 } else { 21.0 };
    for w in text::wrap(&l.words, wide / LETTER, false) {
        for k in 0..(wide / 4.0) as i32 {
            c.shape(at(left + (k as f32 + 0.5) * 4.0, y + line - 2.0), 2.0 * s, ink(0xDDBB8A, 0.55), |p| p.length() - 0.55 * s);
        }
        write(&mut c, at(left, y + 9.5), LETTER, PEN, &w);
        y += line;
    }
    if let Some(w) = l.praise {
        let (x, wide) = hidden(w, side, s);
        let p = at(x, PAGE.y - 21.0);
        write(&mut c, p, LETTER, 0xCB5A3C, w);
        // It has tried to cross it out.
        let long = wide * s;
        c.wash(p + vec2(0.5 * long, 0.0), long, |q| {
            let y = q.y - 2.6 * s * (q.x / (5.0 * s)).sin() - 0.6 * s;
            (0xCB5A3C, if q.x.abs() < 0.5 * long + 2.0 * s { 0.42 * (0.5 + 0.7 * s - y.abs()).clamp(0.0, 1.0) } else { 0.0 })
        });
    }
    let far = match (side > 0.0, l.shot.is_some()) {
        (true, false) => PAGE.x - 24.0,
        (true, true) => EDGE + 110.0,
        _ => 27.0,
    };
    paper::print(&mut c, at(far, PAGE.y - 19.0), 12.0 * s, 0.30, 0.9);
    // There is more this way, and that way.
    for (more, x, m) in [(on[0], 12.5, -1.0), (on[1], PAGE.x - 9.0, 1.0)] {
        if more {
            let p = at(x, 0.5 * PAGE.y);
            for v in [-1.0, 1.0] {
                c.shape(p, 9.0 * s, ink(0xD9905A, 0.9), |q| capsule(q, vec2(2.0 * m, 0.0) * s, vec2(-1.6 * m, 5.0 * v) * s, 1.1 * s));
            }
        }
    }
    c
}
/// Where on the page those words stand that it hides, and how wide they are: 1/96 inch.
fn hidden(words: &str, side: f32, s: f32) -> (f32, f32) {
    let wide = text::measure(words, (LETTER * s).round()).x / s;
    (if side > 0.0 { EDGE } else { PAGE.x - EDGE - wide }, wide)
}

/// The book itself, shut: a cloth cover, leaves, a label. Its middle is the origin, its cover looks along +z.
const BOOK: Vec3 = vec3(0.34, 0.25, 0.060);
fn book(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static PARTS: (Vec<(Mesh, Vec3)>, Line) = {
        let slab = |half: Vec3, soft: f32, rgb: u32| {
            let f = move |p: Vec3| {
                let q = p.abs() - half + soft;
                q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - soft
            };
            Mesh::carve(&f, Vec3::ZERO, half, 8, 0.02, &|_, _| hex(rgb))
        };
        let lid = slab(vec3(BOOK.x, BOOK.y, 0.016), 0.014, TEAL[0]);
        let parts = vec![
            (lid.clone(), vec3(0.0, 0.0, 0.046)),
            (lid, vec3(0.0, 0.0, -0.046)),
            (slab(vec3(BOOK.x - 0.022, BOOK.y - 0.022, 0.034), 0.010, 0xFFF1D2), vec3(0.008, 0.0, 0.0)),
            (slab(vec3(0.030, BOOK.y, 0.060), 0.022, TEAL[1]), vec3(-BOOK.x + 0.012, 0.0, 0.0)),
            (slab(vec3(0.150, 0.085, 0.008), 0.006, 0xFFF3D6), vec3(0.03, 0.05, 0.062)),
            (slab(vec3(0.085, 0.010, 0.004), 0.003, 0xD9772B), vec3(0.03, 0.065, 0.070)),
            (slab(vec3(0.055, 0.009, 0.004), 0.003, 0xB99A70), vec3(0.03, 0.025, 0.070)),
        ];
        let whole = slab(BOOK, 0.020, TEAL[1]);
        (parts, Line::around(&[&whole]))
    });
    PARTS.with(|(parts, line)| {
        for (m, at) in parts {
            rig.add(m, &(*place * Affine3A::from_translation(*at)), Paint::SOFT, cam);
        }
        line.draw(rig, place, Vec3::ONE, cam);
    });
}

// ---- the play ----

#[derive(Clone, Copy, PartialEq)]
enum Part {
    /// Out from behind its back, hugged, and pushed over to them.
    Comes,
    Reads,
    /// It shuts on its curl.
    Snaps,
    /// Nobody is there: it sits down on it.
    Sits,
}

/// A page goes over in so many seconds.
const TURNS: f32 = 0.28;
/// It comes a little quicker than other things that it fetches.
const QUICK: f32 = 1.25;
const PUSHES: f32 = 1.75;
/// So long it stands like its photograph.
const POSES: f32 = 2.1;
/// Nobody touches it: when it turns a page itself, and when that was enough; and so long whoever has turned one may read.
const ALONE: [f32; 3] = [6.5, 12.0, 20.0];
const LONG: f32 = 45.0;
/// The curl slips out, and all is put away again.
const FREE: f32 = 2.35;
const SNAPPED: f32 = FREE + 0.55 + FETCH / QUICK;
const SAT: f32 = 3.6;

pub struct Notebook {
    album: bool,
    /// For the studio: how it ends.
    end: &'static str,
    part: Part,
    /// Seconds since that has begun.
    u: f32,
    spread: Spread,
    scale: f32,
    leaves: Vec<Leaf>,
    at: usize,
    /// The one that was open before, how far the leaf has gone over, and which way.
    was: usize,
    turn: f32,
    way: f32,
    /// So many pages more they have asked for.
    more: i32,
    /// Seconds since this page lies open; and it could not go any further.
    on: f32,
    stuck: f32,
    /// 0 folded, 1 open.
    shown: f32,
    idle: f32,
    touched: bool,
    turned: usize,
    /// How far what it hides is covered; they have moved it aside, so long ago.
    covers: f32,
    clapped: bool,
    bare: Option<f32>,
    /// It stands like its picture, since when; and has shown that for this page; and they have asked for it.
    plays: Option<f32>,
    played: bool,
    asked: bool,
    prints: Vec<(card::Shot, Canvas)>,
    stop: Stop,
    press: Option<Vec2>,
    /// The wheel: seconds since it was turned, how far, and it has had its page.
    rolled: f32,
    roll: f32,
    spent: bool,
    holds: [Reach; 2],
    /// Where the shut book is, if it is anywhere: by number, how it lies in its scene.
    out: bool,
    /// How it stood last, and how it stood when this part began.
    pose: Pose,
    old: Option<Pose>,
    lies: Vec2,
    things: Things,
}

impl Notebook {
    pub fn new(with: &str) -> Self {
        Notebook {
            album: with.contains("album"),
            end: if with.contains("sits") { "sits" } else { "" },
            part: Part::Comes,
            u: 0.0,
            spread: Spread::default(),
            scale: 1.0,
            leaves: Vec::new(),
            at: 0,
            was: 0,
            turn: 1.0,
            way: 1.0,
            more: 0,
            on: 0.0,
            stuck: 9.0,
            shown: 0.0,
            idle: 0.0,
            touched: false,
            turned: 0,
            covers: 0.0,
            clapped: false,
            bare: None,
            plays: None,
            played: false,
            asked: false,
            prints: Vec::new(),
            stop: Stop::default(),
            press: None,
            rolled: 9.0,
            roll: 0.0,
            spent: false,
            holds: Default::default(),
            out: false,
            pose: Pose::default(),
            old: None,
            lies: Vec2::ZERO,
            things: Things::default(),
        }
    }
    fn goes(&mut self, part: Part) {
        (self.part, self.u, self.more) = (part, 0.0, 0);
        self.old = Some(self.pose);
        (self.plays, self.press) = (None, None);
    }
    fn leaf(&self) -> &Leaf {
        &self.leaves[self.at]
    }
    fn hides(&self) -> bool {
        self.part == Part::Reads && self.leaf().praise.is_some() && self.bare.is_none()
    }
    /// Where on the stage the photograph is.
    fn photo(&self) -> Option<Vec2> {
        self.leaf().shot?;
        Some(self.spread.mid - Vec2::X * self.toward() * (self.spread.half.x - (EDGE + 45.0 + CLOTH) * self.spread.inch))
    }
    /// The side of the page on which the duck is: 1, and that is its left one.
    fn toward(&self) -> f32 {
        if self.spread.below { 1.0 } else { self.spread.side }
    }

    /// Their hand.
    fn hand(&mut self, c: &Ctx) {
        self.rolled += c.dt;
        let mut any = false;
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.stop.hit(p) => return self.goes(Part::Snaps),
                Touch::Down(p) => {
                    any = true;
                    if self.hides() && self.covers > 0.4 && (self.spread.below || self.over(p) || c.skin.dot(p).is_some()) {
                        self.bare = Some(0.0);
                    } else if self.spread.holds(p) {
                        self.press = Some(p);
                    }
                }
                Touch::Up(p) => {
                    let Some(from) = self.press.take() else { continue };
                    any = true;
                    let by = from.x - p.x;
                    let half = self.spread.half;
                    let photo = self.photo().is_some_and(|q| ((from - q).abs() - vec2(48.0, 60.0) * self.spread.inch).max_element() < 0.0);
                    if by.abs() > 0.30 {
                        self.more += by.signum() as i32;
                    } else if photo && !self.asked && self.turn >= 1.0 && (from.x - self.spread.mid.x).abs() < half.x - 0.2 {
                        // (The second time they mean the page.)
                        (self.plays, self.played, self.asked) = (Some(0.0), true, true);
                    } else {
                        self.more += if from.x > self.spread.mid.x { 1 } else { -1 };
                    }
                }
                Touch::Roll(p, by) => {
                    let before = std::mem::replace(&mut self.rolled, 0.0);
                    if before > 0.15 || self.on > 0.45 && by.abs() >= 0.5 {
                        (self.roll, self.spent) = (0.0, false);
                    }
                    if self.spread.holds(p) {
                        any = true;
                        self.roll -= by;
                        if self.roll.abs() >= 0.95 && !self.spent {
                            self.spent = true;
                            self.more += self.roll.signum() as i32;
                        }
                    }
                }
                Touch::Lost => self.press = None,
                _ => {}
            }
        }
        if any || c.poke.is_some() {
            (self.idle, self.touched) = (0.0, true);
        }
        self.more = self.more.clamp(-6, 6);
    }
    /// On the words that it hides, or beside them.
    fn over(&self, p: Vec2) -> bool {
        let Some(w) = self.leaf().praise else { return false };
        let (x, wide) = hidden(w, self.spread.side, self.scale);
        let i = self.spread.inch;
        let corner = self.spread.mid + vec2(-0.5 * PAGE.x, 0.5 * PAGE.y) * i;
        let mid = corner + vec2(x + 0.5 * wide, 21.0 - PAGE.y) * i;
        ((p - mid).abs() - vec2(0.5 * wide + 8.0, 17.0) * i).max_element() < 0.0
    }

    /// The next page, if there is one.
    fn turns(&mut self, c: &mut Ctx) {
        self.turn = (self.turn + c.dt / TURNS).min(1.0);
        self.stuck += c.dt;
        if self.turn < 1.0 || self.more == 0 {
            return;
        }
        let way = self.more.signum();
        let to = self.at as i32 + way;
        if to < 0 || to as usize >= self.leaves.len() {
            (self.more, self.stuck) = (0, 0.0);
            return c.sound(Tick, 0.8, 0.4);
        }
        self.more -= way;
        (self.was, self.at, self.turn, self.way) = (self.at, to as usize, 0.0, way as f32);
        (self.on, self.bare, self.clapped, self.plays) = (0.0, None, false, None);
        (self.played, self.asked) = (false, false);
        self.turned += 1;
        let up = c.rng.range(1.35, 1.65);
        c.sound(Rustle, up, 0.7);
    }

    fn reads(&mut self, c: &mut Ctx) {
        let (s, dt) = (self.spread.side, c.dt);
        self.hand(c);
        if self.part != Part::Reads {
            return;
        }
        self.turns(c);
        self.on += dt;
        self.idle += dt;
        // Nobody comes: it reads to them, two pages of it, and that was that.
        if !self.touched && self.turned < 2 && self.idle > ALONE[self.turned] && self.turn >= 1.0 {
            self.more = if self.at == 0 { 1 } else { -1 };
            if self.leaves.len() < 2 {
                (self.more, self.turned) = (0, self.turned + 1);
            }
        }
        if self.idle > if self.touched { LONG } else { ALONE[2] } {
            return self.goes(Part::Sits);
        }
        let below = self.spread.below;
        let settled = self.shown >= 1.0 && self.on > 0.42;
        let hides = self.hides() && settled;
        glide(&mut self.covers, if hides { 1.0 } else { 0.0 }, if hides { 0.045 } else { 0.07 }, dt);
        if hides && self.covers > 0.85 && !std::mem::replace(&mut self.clapped, true) {
            c.sound(Thud, 1.5, 0.7);
            c.sound(Muffled, 1.1, 0.5);
            c.soft.bounce(-1.4);
        }
        if let Some(t) = &mut self.bare {
            let was = std::mem::replace(t, *t + dt);
            if was == 0.0 {
                c.sound(Surprise, 1.1, 0.6);
                c.soft.bounce(1.0);
            }
            if was < 0.7 && *t >= 0.7 {
                grow::tell(c, "note.bare");
            }
        }
        // A photograph: it can do that again. Nearly.
        let shot = self.leaf().shot;
        if let Some(q) = shot {
            if self.prints.iter().all(|p| p.0 != q) {
                c.desk.wants = Some(q);
            } else if !self.played && self.on > 0.75 {
                (self.plays, self.played) = (Some(0.0), true);
            }
        }
        let kind = shot.map_or(0, |q| q.kind);
        let u = self.plays.unwrap_or(0.0);
        if self.plays.is_some() {
            self.plays = Some(u + dt).filter(|u| *u < POSES);
            c.score(u, u + dt, &[(0.02, Switch, 1.2, 0.5), (0.22, if self.asked { Proud } else { Ga }, 1.1, 0.5), (1.25, if self.asked { Tick } else { Trip }, 1.0, if self.asked { 0.0 } else { 0.5 })]);
        }

        let p = &mut *c.pose;
        (p.life, p.curious) = (0.8, 0.25);
        // It reads along: its eyes run, its beak moves, and not a word is heard.
        let long = 0.6 + 0.06 * self.leaf().words.chars().count() as f32;
        let line = hold(self.on - 0.30, long, 0.15, 0.25) * self.turn;
        mien::CALM.on(p, 1.0);
        p.face.smile = 0.6;
        let run = (self.on * 0.9).fract() * 2.0 - 1.0;
        if below {
            p.face.look = [0.55 * run * line, -1.0];
            p.head.x -= 0.30;
            p.head.y += 0.10 * run * line;
        } else {
            p.face.look = [0.55 * s + 0.35 * run * line, -0.55];
            p.yaw += 0.26 * s;
            p.head += vec3(-0.16, 0.30 * s + 0.05 * run * line, -0.07 * s);
            p.lean.z -= 0.05 * s;
        }
        p.beak = 0.26 * line * osc(self.on, 3.1).abs();
        p.head.x += 0.025 * line * osc(self.on, 1.55);
        p.tail.x += 0.12 * osc(self.on, 0.7);
        // There is nothing more this way.
        p.head.y += 0.16 * wig(self.stuck, 3.0, 0.0, 0.5);

        let k = self.covers;
        if k > 0.01 {
            mien::HUFFY.looking(-0.7 * s, 0.35).on(p, k);
            if below {
                p.head.x += 0.34 * k;
            } else {
                p.head.y -= 0.62 * s * k;
                p.lean.z -= 0.13 * s * k;
                p.at.x += s * self.leans() * k;
            }
        }
        if let Some(t) = self.bare {
            mien::SURPRISED.looking(0.4 * s, -0.4).on(p, hold(t, 0.55, 0.08, 0.15));
            let shy = smooth(0.55, 0.8, t);
            mien::SHY.on(p, shy);
            p.face.look = [lerp(p.face.look[0], -0.8 * s, shy), lerp(p.face.look[1], 0.3, shy)];
            p.head.y -= 0.55 * s * shy;
            p.face.blush = lerp(p.face.blush, 2.0, shy);
            p.tail.x += 0.5 * osc(t, 3.0) * shy;
        }
        if self.plays.is_some() {
            let k = hold(u, POSES, 0.18, 0.30);
            let mut like = card::posed(kind);
            if !self.asked {
                // In front of it, so that nobody sees the other one; and it does not hold out as long.
                like.roll += 0.05 * s + 0.16 * s * k!(u; 1.15 0, 1.4 1, 1.6 -0.3, 1.8 0);
                like.wing[0].raise *= 1.0 - 0.45 * smooth(1.1, 1.35, u);
                like.head.z += 0.10 * osc(u, 1.3);
                like.at.x += if below { 0.0 } else { 0.55 * s };
                like.face = like.face.mix(&mien::STARTLED.face, hold(u - 1.12, 0.5, 0.06, 0.15));
            }
            *p = p.mix(&like, k);
        }
        if below {
            // It sits down on all of it.
            let hop = bump(self.covers) * if hides { 0.30 } else { 0.18 };
            p.at.y -= (2.0 * self.spread.half.y - 0.36) * k;
            p.at.y += hop;
            p.squash *= 1.0 - 0.05 * k;
        }
        // The wing lies on those words.
        if let Some(w) = self.leaf().praise.filter(|_| !below && self.covers > 0.01) {
            let (x, wide) = hidden(w, s, self.scale);
            let i = self.spread.inch;
            let y = self.spread.mid.y - 0.5 * PAGE.y * i + 21.0 * i;
            let x = self.spread.mid.x + (x + 0.5 * wide - 0.5 * PAGE.x) * i;
            self.holds[if s > 0.0 { 0 } else { 1 }] = Reach { to: vec3(x + 0.30 * s, y + 0.04, 0.95), along: vec3(s, -0.10, 0.0), out: vec3(0.0, 0.15, 1.0).normalize(), round: 0.10, grip: self.covers };
        }
    }
    /// So far it goes to its side to get there with its wing.
    fn leans(&self) -> f32 {
        let wide = self.leaf().praise.map_or(0.0, |w| hidden(w, self.spread.side, self.scale).1);
        ((EDGE + wide) * self.spread.inch + NEAR - 1.45).clamp(0.0, 0.95)
    }

    fn comes(&mut self, c: &mut Ctx) {
        let (t, s) = (self.u, self.spread.side);
        let u = t * QUICK;
        let p = &mut *c.pose;
        self.out = fetch(p, u, s) && self.shown < 0.35;
        // Hugged; and then that way with it, and nose first after it.
        let hugs = smooth(0.95, 1.10, t) * smooth(PUSHES + 0.05, PUSHES - 0.15, t);
        let gives = smooth(PUSHES - 0.05, PUSHES + 0.20, t);
        mien::HUFFY.looking(-0.8 * s, 0.3).on(p, hugs);
        p.head.y -= 0.50 * s * hugs;
        p.squash *= 1.0 - 0.03 * hugs;
        mien::SMILE.looking(0.5 * s, -0.5).on(p, gives);
        p.head += vec3(-0.12, 0.28 * s, -0.10 * s) * gives;
        p.lean.z -= 0.10 * s * gives;
        p.yaw += 0.26 * s * gives;
        (p.life, p.curious) = (0.8, 0.0);
        let grip = smooth(0.32, 0.45, t) * smooth(PUSHES + 0.25, PUSHES + 0.10, t);
        self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.33, 0.62 + 0.10 * hugs, grip));
        c.score(t - c.dt, t, &[(0.40, Pop, 1.3, 0.35), (0.95, SquishIn, 1.1, 0.35), (PUSHES + 0.02, Slide, 1.4, 0.35), (PUSHES + 0.15, Rustle, 1.3, 0.7)]);
        if c.at(1.0) {
            grow::tell(c, if self.album { "note.album" } else { "note.opens" });
        }
        self.lies = vec2(0.25 * s, 0.55);
        if t > PUSHES {
            self.shown = (self.shown + c.dt / 0.36).min(1.0);
            if self.shown >= 1.0 {
                self.goes(Part::Reads);
                self.on = 0.0;
            }
        }
    }

    /// Shut, with a clap; and something is still in it. It has not noticed. It pulls, but only a little, and looks elsewhere.
    fn snaps(&mut self, c: &mut Ctx) -> bool {
        let (t, s) = (self.u, self.spread.side);
        self.shown = (self.shown - c.dt / 0.20).max(0.0);
        self.lies = vec2(0.0, 1.9 + self.spread.lift * smooth(0.5, 0.1, t));
        let away = t - FREE - 0.55;
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.6, 0.0);
        self.out = t > 0.14;
        mien::STARTLED.on(p, hold(t - 0.14, 0.60, 0.04, 0.15));
        // One eye goes up to it; the other one knows nothing.
        let casual = smooth(0.65, 0.85, t) * smooth(FREE + 0.02, FREE - 0.04, t);
        mien::SMUG.looking(-0.9 * s, 0.25).on(p, casual);
        p.beak = p.beak.max(0.16 * casual);
        let pulls = smooth(1.0, FREE - 0.1, t) * smooth(FREE + 0.04, FREE, t);
        p.squash *= 1.0 - 0.10 * pulls - 0.05 * hold(t - 0.14, 0.2, 0.03, 0.15);
        p.head.z += s * (0.20 * pulls + 0.05 * pulls * osc(t, 2.4));
        p.head.y -= 0.30 * s * casual;
        p.swell.tuft = 0.22 * pulls;
        wings(p, 0.45 * pulls + 0.15 * casual, -0.3 * pulls);
        mien::BLISS.on(p, hold(t - FREE, 0.5, 0.04, 0.2));
        c.score(t - c.dt, t, &[(0.14, Thud, 1.3, 0.9), (0.20, Muffled, 1.4, 0.5), (1.15, Stretch, 1.0, 0.5), (1.6, Stretch, 1.3, 0.5), (2.0, Stretch, 1.6, 0.6), (FREE, Pop, 1.0, 0.8), (FREE + 0.05, DuangHead, 1.3, 0.5)]);
        if t - c.dt < 0.14 && t >= 0.14 {
            c.soft.bounce(-1.6);
            [-0.35, 0.35].into_iter().for_each(|x| c.fx.pop(Bit::Puff, vec2(x, 2.1), c.rng));
        }
        if t - c.dt < FREE && t >= FREE {
            c.soft.kick(Node::Tuft, vec3(-3.0 * s, 2.0, 0.0));
            c.soft.bounce(1.8);
            grow::tell(c, "note.shuts");
        }
        let grip = smooth(FREE + 0.25, FREE + 0.45, t) * smooth(FETCH * 0.62, FETCH * 0.45, away * QUICK);
        self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.33, 0.62, grip));
        if away > 0.0 {
            mien::SMUG.on(c.pose, 1.0);
            self.out = fetch(c.pose, FETCH - away * QUICK, s);
        }
        t > SNAPPED
    }

    /// Nobody is looking. It is safest under its behind.
    fn sits(&mut self, c: &mut Ctx) -> bool {
        let (t, s) = (self.u, self.spread.side);
        self.shown = (self.shown - c.dt / 0.26).max(0.0);
        self.lies = vec2(0.0, 0.1);
        self.out = t > 0.12 && t < SAT - 0.15;
        let sat = back_out(part(0.45, 0.70, t)) * smooth(SAT - 0.30, SAT - 0.55, t);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.8, 0.0);
        p.at.y += 0.42 * bump(part(0.16, 0.62, t)) + 0.24 * bump(part(SAT - 0.62, SAT - 0.12, t));
        p.at.y += 0.11 * smooth(0.45, 0.6, t) * smooth(SAT - 0.12, SAT - 0.35, t);
        p.hips.y -= 0.09 * sat;
        p.squash *= 1.0 - 0.07 * sat - 0.07 * hold(t - 0.62, 0.1, 0.04, 0.2);
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            f.at += vec3(0.10 * m, -0.05, 0.42) * sat;
            f.pitch += (0.95 + 0.25 * osc(t + 0.2 * m, 0.8)) * sat;
            f.yaw += 0.25 * sat;
        }
        let glances = smooth(1.0, 1.2, t);
        mien::SMUG.looking(-0.9 * s * k!(t; 1.0 0, 1.2 1, 1.9 1, 2.1 -1, 2.7 -1, 2.9 0), 0.3).on(p, glances);
        p.head.y -= 0.35 * s * k!(t; 1.0 0, 1.25 1, 1.9 1, 2.15 -1, 2.7 -1, 2.95 0);
        p.head.z += 0.08 * osc(t, 0.9) * glances;
        wings(p, 0.18 * sat, 0.0);
        c.score(t - c.dt, t, &[(0.10, Rustle, 1.1, 0.6), (0.62, Thud, 1.0, 0.6), (1.3, Hum, 1.2, 0.4), (SAT - 0.15, Pop, 1.4, 0.3)]);
        if t - c.dt < 0.62 && t >= 0.62 {
            c.soft.bounce(-1.5);
        }
        t > SAT + 0.25
    }
    #[optimize(size)]
    fn draws(&self, i: usize, turn: Option<(f32, f32)>, c: &mut Canvas, cam: &Cam) {
        let l = &self.leaves[i];
        let print = l.shot.and_then(|q| self.prints.iter().find(|p| p.0 == q));
        let s = self.spread.inch * cam.unit;
        let side = self.toward();
        let key = format!("note {i} {} {} {side} {s}", self.album, print.is_some());
        paper::kept(key, || paint(l, print.map(|p| &p.1), side, [i > 0, i + 1 < self.leaves.len()], s), |px| match turn {
            None => paper::unfold(c, px, self.middle(cam), self.shown),
            // It stands on its seam, and gets narrow.
            Some((wide, up)) => {
                let half = vec2(px.w as f32, px.h as f32) * 0.5;
                let seam = vec2(half.x - 0.5 * PAGE.x * s, half.y);
                let by = Mat2::from_cols(vec2(wide, -up), vec2(0.0, 1.0));
                c.place(px, seam, self.middle(cam) + seam - half, by, smooth(0.0, 0.12, wide));
            }
        });
    }
    /// In pixels.
    fn middle(&self, cam: &Cam) -> Vec2 {
        let mut mid = self.lies.lerp(self.spread.mid, smooth(0.0, 0.8, self.shown));
        mid.x += 0.05 * wig(self.stuck, 5.0, 0.0, 0.4);
        vec2(cam.x + mid.x * cam.unit, cam.y - mid.y * cam.unit)
    }
}

impl Act for Notebook {
    fn name(&self) -> &'static str {
        "notebook"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn movable(&self) -> bool {
        false
    }
    fn pads(&self) -> bool {
        self.part == Part::Reads
    }
    fn pace(&self) -> f32 {
        let quick = self.part != Part::Reads || self.turn < 1.0 || self.plays.is_some() || self.on < 1.2 || self.stuck < 0.6 || self.bare.is_some_and(|t| t < 1.0);
        if quick { 60.0 } else { crate::pace::USUAL }
    }
    fn room(&self) -> Room {
        let mut r = self.spread.room();
        if matches!(self.part, Part::Snaps) {
            r.up = r.up.max(3.0);
        }
        r
    }
    fn crown(&self, p: &Pose) -> f32 {
        // (A book on its head is higher than that.)
        2.05 + p.at.y + if self.part == Part::Snaps && self.u < FREE + 0.3 { 0.45 } else { 0.0 }
    }
    fn cross(&self) -> Option<Vec2> {
        self.stop.place().filter(|_| self.part == Part::Reads)
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        if self.part != Part::Reads {
            return false;
        }
        let hides = self.hides() && self.covers > 0.4;
        self.stop.hit(at) || match on {
            None => self.spread.holds(at),
            Some(_) => hides && (self.spread.below || self.spread.holds(at)),
        }
    }
    fn rolls(&self, at: Vec2) -> bool {
        self.part == Part::Reads && (self.rolled < 0.5 || self.spread.holds(at))
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.leaves.is_empty() {
            self.leaves = leaves(c.memory, c.now, self.album);
            self.album &= self.leaves[0].shot.is_some() && self.leaves.iter().all(|l| l.shot.is_some());
            // Today's; and the last photograph.
            self.at = if self.album { self.leaves.len() - 1 } else { self.leaves.len().saturating_sub(2) };
            self.was = self.at;
        }
        self.scale = c.area.scale.max(c.letters);
        self.spread.fits(c, PAGE + 2.0 * CLOTH);
        if let Some(p) = c.desk.print.take_if(|p| self.leaves.iter().any(|l| l.shot == Some(p.0))) {
            if self.prints.len() > 2 {
                self.prints.remove(0);
            }
            self.prints.push(p);
        }
        // (The first one is there as soon as the page is.)
        if self.part == Part::Comes && self.prints.is_empty() && self.u > 0.3 {
            c.desk.wants = self.leaf().shot;
        }
        self.u += c.dt;
        self.holds = Default::default();
        let from = self.part;
        let over = match self.part {
            Part::Comes => {
                self.comes(c);
                false
            }
            Part::Reads => {
                self.out = false;
                self.reads(c);
                if self.end == "sits" && self.u > 3.0 {
                    self.goes(Part::Sits);
                }
                false
            }
            Part::Snaps => self.snaps(c),
            Part::Sits => self.sits(c),
        };
        if from == Part::Reads && self.part != from {
            (self.covers, self.bare) = (0.0, None);
            c.bubble.hush();
        }
        // It has got up on it.
        let on = match self.part {
            Part::Comes => smooth(PUSHES - 0.1, PUSHES + 0.25, self.u),
            Part::Reads => 1.0,
            Part::Snaps | Part::Sits => smooth(0.40, 0.05, self.u),
        };
        c.pose.at.y += self.spread.lift * on;
        // From one part of it to the next it glides.
        if let Some(old) = self.old {
            let k = smooth(0.0, 0.22, self.u);
            *c.pose = old.mix(c.pose, k);
            self.old = self.old.filter(|_| k < 1.0);
        }
        self.pose = *c.pose;
        let s = self.spread;
        let corner = if s.below { vec2(s.mid.x + s.half.x - 0.14, s.mid.y + s.half.y + 0.20) } else { vec2(s.mid.x + s.side * (s.half.x - 0.12), s.mid.y + s.half.y + 0.19) };
        self.stop.step(c, corner, if self.part == Part::Reads { f32::INFINITY } else { 0.0 });
        if over { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.shown = (self.shown - dt / 0.24).max(0.0);
        let (stop, things) = (self.stop.packs(dt), self.things.pack(dt));
        stop || things || self.shown > 0.0
    }
    fn parting(&mut self) -> Option<crate::synth::Cue> {
        (self.shown > 0.3).then(|| crate::synth::Cue::new(Sound::Rustle, 1.1, 0.5))
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if !self.out {
            return;
        }
        let t = self.u;
        let place = match self.part {
            Part::Sits => {
                let size = smooth(0.12, 0.30, t) * smooth(SAT - 0.15, SAT - 0.32, t);
                sized(Affine3A::from_rotation_translation(Quat::from_rotation_y(0.12) * Quat::from_rotation_x(-FRAC_PI_2 + 0.22), vec3(0.0, 0.07, 0.10)), 1.35 * size)
            }
            Part::Snaps if t < FREE + 0.55 => {
                // It has the curl between its leaves; when that slips out it hops, turns over, and drops into its wings.
                let tip = rig.hook(Hook::Tuft).translation;
                let on = Affine3A::from_rotation_translation(Quat::from_rotation_z(-0.10 * self.spread.side + 0.05 * osc(t, 2.4)) * Quat::from_rotation_x(-0.25), Vec3::from(tip) + vec3(0.0, 0.13, 0.10 + 0.10 * smooth(1.0, 2.0, t)));
                let k = part(FREE, FREE + 0.50, t);
                let to = held(rig, vec3(0.0, 0.02, 0.10));
                let mut p = super::big::between(&on, &to, smooth(0.0, 1.0, k));
                p.translation.y += 0.45 * bump(k);
                p.translation.z += 0.9 * bump(k);
                sized(p * Affine3A::from_rotation_x(std::f32::consts::TAU * smooth(0.0, 1.0, k)), smooth(0.12, 0.20, t))
            }
            _ => {
                let place = held(rig, vec3(0.0, 0.04, 0.10));
                sized(shifted(place, Vec3::ZERO, Quat::from_rotation_x(-0.10)), 1.0 - smooth(0.05, 0.35, self.shown))
            }
        };
        book(rig, &self.things.put(0, place), cam);
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.shown <= 0.0 || self.leaves.is_empty() {
            return;
        }
        let s = self.spread.inch * cam.unit;
        let mid = self.middle(cam);
        paper::kept(format!("note cover {s}"), || cover(s), |px| paper::unfold(c, px, mid, self.shown));
        if self.turn >= 1.0 || self.shown < 1.0 {
            self.draws(self.at, None, c, cam);
        } else {
            let k = smooth(0.0, 1.0, self.turn);
            let (low, high, wide) = if self.way > 0.0 { (self.at, self.was, 1.0 - k) } else { (self.was, self.at, k) };
            self.draws(low, None, c, cam);
            self.draws(high, Some((wide.max(0.02), 0.34 * (1.0 - wide) * wide.sqrt())), c, cam);
        }
        if self.spread.below {
            // It stands on it.
            let at = vec2(cam.x, cam.y - (self.spread.mid.y + self.spread.half.y - 0.12) * cam.unit);
            let u = cam.unit;
            c.wash(at, 0.8 * u, |q| (0x4A2C14, 0.20 * self.shown * (1.0 - self.covers) * (1.0 - (q / vec2(0.7, 0.10) / u).length()).clamp(0.0, 1.0)));
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.stop.draw(c, cam);
    }
}

/// It shows them the card that they have just got: so small, and yet it can be read.
struct Gives {
    card: Canvas,
    words: &'static str,
    spread: Spread,
    t: f32,
    shown: f32,
}
const GIVEN: f32 = 4.6;

impl Act for Gives {
    fn name(&self) -> &'static str {
        "card"
    }
    fn room(&self) -> Room {
        self.spread.room()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        self.spread.fits(c, vec2(380.0, 266.0) * SMALL);
        let (t, s) = (c.t, self.spread.side);
        self.shown = part(0.12, 0.48, t) * part(GIVEN, GIVEN - 0.24, t);
        c.score(t - c.dt, t, &[(0.12, Switch, 1.2, 0.5), (0.30, Proud, 1.05, 0.6), (GIVEN - 0.2, Rustle, 1.4, 0.4)]);
        if c.at(0.45) {
            c.say(self.words);
        }
        let k = hold(t, GIVEN, 0.2, 0.3);
        let p = &mut *c.pose;
        mien::SMUG.looking(-0.6 * s, 0.2).on(p, k);
        if self.spread.below {
            p.at.y += self.spread.lift * smooth(0.05, 0.35, t) * smooth(GIVEN + 0.1, GIVEN - 0.2, t);
            wings(p, 0.7 * k, -0.3);
        } else {
            // There, that is it.
            p.wing[if s > 0.0 { 0 } else { 1 }].raise += k * (0.95 + 0.10 * osc(t, 1.2));
            p.head.y -= 0.20 * s * k;
            p.lean.z += 0.05 * s * k;
        }
        p.tail.x += 0.5 * osc(t, 2.5) * k;
        p.curious *= 1.0 - k;
        if t > GIVEN + 0.2 { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.shown = (self.shown - dt / 0.24).max(0.0);
        self.shown > 0.0
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let mid = self.spread.mid;
        paper::unfold(c, &self.card, vec2(cam.x + mid.x * cam.unit, cam.y - mid.y * cam.unit), self.shown);
    }
}
