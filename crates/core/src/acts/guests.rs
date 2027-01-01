//! The book of its guests: four of them to a page, whoever came last on top. At the edge stands what it
//! thinks of them, and that is none of our business: a strip of tape is stuck over it, and wherever people press, there it sticks next.
use super::big::{fetch, grasp, held, shifted, sized, Things, FETCH};
use super::keys::osc;
use super::plate::Seam;
use super::together::stop::Stop;
use super::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::{ink, round_box, Canvas};
use crate::dress::THINGS;
use crate::grow;
use crate::mien;
use crate::paper::{self, SOFT, WARM};
use crate::pet::Pet;
use crate::props::{gifts, toys};
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::synth::Sound::*;
use crate::text;
use crate::town::{words, Visitor};
use crate::util::{glide, hold, smooth};
use glam::{vec2, vec3, Mat2, Quat, Vec2, Vec3};

/// People would like to see it.
pub(crate) fn opens(_p: &mut Pet) -> Option<Box<dyn Act>> {
    Some(Box::new(Guests::new()))
}

/// What it writes behind their names. (Which one belongs to whom never changes.)
const NOTES: &[&str] = &[
    "坐了我的位子。", "没道谢。算了。", "吃了三口。记账。", "还行。……划掉。", "走路比我响。", "脚印没擦。留着。", "夸我了。声音太小。", "嘎得没我好听。",
    "说下次还来。哼。", "盯着我的豆子。", "太有礼貌，可疑。", "站得比我直。", "笑了两次。我数的。", "没认出我。正好。", "带了风进来。", "回头看了一眼。",
];
pub fn note(v: &Visitor) -> &'static str {
    NOTES[(v.door.wrapping_mul(0x9E37_79B1) >> 20) as usize % NOTES.len()]
}
/// What it had on, and what it left; and what we do not know is said to be that.
pub fn about(v: &Visitor) -> String {
    let of = |k: u8, all: &mut dyn Iterator<Item = &'static str>, verb: &str, none: &str| match k {
        0 => none.to_string(),
        k => all.nth(k as usize - 1).map_or(format!("{verb}的认不得"), |w| format!("{verb}{w}")),
    };
    let wear = of(v.wear, &mut THINGS.iter().map(|t| t.menu), "戴", "");
    let gift = of(v.gift, &mut gifts::NAMES.iter().copied(), "留", "空手来");
    if wear.is_empty() { gift } else { format!("{wear}，{gift}") }
}

/// A page, in 1/96 inch; so high is the first line of it, and so high each guest. So wide is what its wing is to lie on.
const PAGE: Vec2 = vec2(276.0, 178.0);
const TOP: f32 = 16.0;
const ROW: f32 = 37.0;
const MANY: usize = 4;
const NOTE: f32 = 106.0;
const EDGE: f32 = 17.0;
/// It leans over the edge that is beside it: there nothing is written.
const BARE: f32 = 40.0;
const NEAR: f32 = 0.84;

fn paint(all: &[Visitor], left: bool, below: bool, more: [bool; 2], s: f32) -> Canvas {
    let size = ((PAGE + 2.0 * SOFT) * s).ceil();
    let mut c = Canvas::new(size.x as usize, size.y as usize);
    let (mid, half) = (size * 0.5, (PAGE * 0.5 * s).round());
    paper::sheet(&mut c, mid, half, s, WARM);
    let at = |x: f32, y: f32| mid - half + vec2(x, y) * s;
    let write = |c: &mut Canvas, x: f32, y: f32, size: f32, rgb: u32, words: &str| text::write(c, at(x, y), (size * s).round(), ink(rgb, 1.0), words);
    // What it thinks of them is on its own side. (On a narrow screen it stands on the book.)
    let bare = if below { EDGE } else { BARE };
    let name = if left && !below { BARE + NOTE + 4.0 } else { EDGE };
    for (i, v) in all.iter().enumerate() {
        let y = TOP + ROW * i as f32;
        write(&mut c, name, y + 9.0, 14.0, 0x5B4030, &words::name(v.name));
        write(&mut c, name, y + 25.0, 11.5, 0x9A7450, &about(v));
        let wide = text::measure(note(v), (12.5 * s).round()).x / s;
        write(&mut c, if left && !below { BARE } else { PAGE.x - bare - wide }, y + 15.0, 12.5, 0xCB5A3C, note(v));
        for k in 0..((PAGE.x - 2.0 * EDGE) / 4.0) as i32 {
            c.shape(at(EDGE + 4.0 * k as f32, y + 34.0), 2.0 * s, ink(0xDDBB8A, 0.55), |p| p.length() - 0.55 * s);
        }
    }
    if all.is_empty() {
        paper::print(&mut c, mid, 20.0 * s, 0.30, 0.25);
    }
    for (more, x, m) in [(more[0], 7.0, -1.0), (more[1], PAGE.x - 7.0, 1.0)] {
        if more {
            for v in [-1.0, 1.0] {
                c.shape(at(x, 0.5 * PAGE.y), 9.0 * s, ink(0xD9905A, 0.9), |q| crate::canvas::capsule(q, vec2(2.0 * m, 0.0) * s, vec2(-1.6 * m, 5.0 * v) * s, 1.1 * s));
            }
        }
    }
    c
}

/// It lies open from then on.
const OPENS: f32 = 1.30;
const TURNS: f32 = 0.26;
/// Nobody turns a page any more.
const ALONE: f32 = 14.0;
const LONG: f32 = 40.0;
const PUTS: f32 = 0.30 + FETCH;

#[derive(Default)]
pub struct Guests {
    /// The last one first.
    all: Option<Vec<Visitor>>,
    /// Which side it lies on (1: the right of the picture), or before its feet; its middle, half its size, and duck units for 1/96 inch.
    side: f32,
    below: bool,
    lift: f32,
    mid: Vec2,
    half: Vec2,
    inch: f32,
    page: usize,
    was: usize,
    turn: f32,
    /// The line that its wing lies on, where it is on its way there, and what it has shown us so far.
    row: usize,
    high: f32,
    /// The strip of tape is on its way to that line.
    tape: f32,
    shy: f32,
    shown: f32,
    idle: f32,
    touched: bool,
    shuts: Option<f32>,
    out: bool,
    t: f32,
    seam: Seam,
    stop: Stop,
    holds: [Reach; 2],
    things: Things,
}

impl Guests {
    pub fn new() -> Self {
        Guests { turn: 1.0, shy: 9.0, ..Default::default() }
    }
    fn here(&self) -> &[Visitor] {
        let all = self.all.as_deref().unwrap_or_default();
        &all[(self.page * MANY).min(all.len())..((self.page + 1) * MANY).min(all.len())]
    }
    fn pages(&self) -> usize {
        self.all.as_ref().map_or(1, |a| a.len().div_ceil(MANY)).max(1)
    }
    fn fits(&mut self, c: &mut Ctx) {
        self.inch = c.area.scale.max(c.letters) / c.unit;
        self.half = PAGE * 0.5 * self.inch;
        let wide = 2.0 * self.half.x;
        if self.side == 0.0 {
            // At its left the edge of the page is right beside its wing.
            self.side = if c.free(-1.0) >= NEAR + wide || c.free(-1.0) >= c.free(1.0) { -1.0 } else { 1.0 };
        }
        self.below = c.free(self.side) < NEAR + wide - 0.10;
        if !self.below {
            (self.lift, self.mid) = (0.0, vec2(self.side * (NEAR + self.half.x), (self.half.y + 0.07).max(0.80)));
            return;
        }
        let floor = (c.area.y + c.area.h - c.spot.y) / c.unit;
        self.lift = (2.0 * self.half.y + 0.12 - floor).max(0.0);
        let (lo, hi) = (self.half.x + 0.04 - c.free(-1.0), c.free(1.0) - self.half.x - 0.04);
        self.mid = vec2(if lo < hi { 0.0f32.clamp(lo, hi) } else { 0.5 * (lo + hi) }, self.lift + 0.10 - self.half.y);
    }
    fn holds_it(&self, p: Vec2) -> bool {
        ((p - self.mid).abs() - self.half).max_element() < 0.0
    }
    /// Is that where it writes what it thinks?
    fn noted(&self, p: Vec2) -> bool {
        (p.x - self.mid.x) * if self.below { 1.0 } else { -self.side } > self.half.x - (BARE + NOTE) * self.inch
    }
    fn turns(&mut self, c: &mut Ctx, by: i32) {
        let to = self.page as i32 + by;
        if to < 0 || to as usize >= self.pages() {
            return c.sound(Tick, 0.8, 0.4);
        }
        (self.was, self.page, self.turn, self.row, self.tape) = (self.page, to as usize, 0.0, 0, 0.0);
        c.sound(Rustle, 1.5, 0.7);
    }
    /// The middle of what its wing lies on.
    fn covered(&self) -> f32 {
        self.mid.y + self.half.y - (TOP + 15.0 + ROW * self.row as f32) * self.inch
    }

    fn reads(&mut self, c: &mut Ctx) {
        let s = self.side;
        self.idle += c.dt;
        self.shy += c.dt;
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.stop.hit(p) => return self.shuts = Some(0.0),
                Touch::Down(p) => {
                    (self.idle, self.touched) = (0.0, true);
                    let n = self.here().len();
                    if !self.holds_it(p) || self.noted(p) && n > 0 {
                        // All right, that one. But not this one.
                        self.row = (self.row + 1) % n.max(1);
                        self.shy = 0.0;
                        c.sound(Squeak, 1.3, 0.4);
                    } else {
                        let by = if self.pages() == 1 { 0 } else if self.page + 1 == self.pages() || p.x < self.mid.x - 0.6 * self.half.x && self.page > 0 { -1 } else { 1 };
                        if by == 0 {
                            c.sound(Tick, 0.8, 0.4);
                        } else {
                            self.turns(c, by);
                        }
                    }
                }
                Touch::Roll(_, by) if self.turn >= 1.0 => {
                    (self.idle, self.touched) = (0.0, true);
                    self.turns(c, if by < 0.0 { 1 } else { -1 });
                }
                _ => {}
            }
        }
        if self.idle > if self.touched { LONG } else { ALONE } {
            self.shuts = Some(0.0);
        }
        let empty = self.here().is_empty();
        glide(&mut self.tape, self.row as f32, 0.07, c.dt);
        let p = &mut *c.pose;
        (p.life, p.curious) = (0.8, 0.2);
        let t = self.t;
        if self.below {
            mien::CALM.looking(0.3 * osc(t, 0.4), -1.0).on(p, 1.0);
            p.head.x -= 0.26;
        } else if empty {
            // Nobody. It looks at that, and at us, and it is all the same to it.
            mien::SMUG.looking(-0.7 * s, 0.3).on(p, 1.0);
            p.head += vec3(0.05, -0.20 * s, 0.06 * osc(t, 0.7));
        } else {
            mien::HUFFY.looking(-0.6 * s, 0.1).on(p, 1.0);
            p.head += vec3(0.0, -0.18 * s, 0.0);
            p.lean.z -= 0.13 * s;
            p.at.x += 0.50 * s * smooth(0.0, 0.35, t - OPENS - 0.34);
        }
        let shy = hold(self.shy, 1.3, 0.08, 0.35);
        mien::SHY.looking(-0.7 * s, -0.2).on(p, shy);
        p.tail.x += 0.4 * osc(t, 3.0) * shy;
        if !empty && !self.below && self.turn >= 1.0 {
            let to = self.covered();
            if self.high == 0.0 {
                self.high = to;
            }
            glide(&mut self.high, to, 0.06, c.dt);
            let edge = self.mid.x - s * (self.half.x - (BARE + 0.34 * NOTE) * self.inch);
            let grip = smooth(0.1, 0.4, t - OPENS - 0.36);
            self.holds[if s > 0.0 { 0 } else { 1 }] = Reach { to: vec3(edge, self.high + 0.05, 0.95), along: vec3(s, 0.0, 0.0), out: vec3(0.0, 0.15, 1.0).normalize(), round: 0.10, grip };
        } else {
            self.high = 0.0;
        }
    }
    /// Not to be read.
    fn tapes(&self, c: &mut Canvas, cam: &Cam) {
        let Some(v) = self.here().get(self.row) else { return };
        let (s, left) = (self.inch * cam.unit, self.side > 0.0 && !self.below);
        let wide = text::measure(note(v), (12.5 * s).round()).x / s;
        let bare = if self.below { EDGE } else { BARE };
        let x = if left { BARE + 0.5 * wide } else { PAGE.x - bare - 0.5 * wide };
        let mid = vec2(cam.x + self.mid.x * cam.unit, cam.y - self.mid.y * cam.unit) + (vec2(x, TOP + 15.0 + ROW * self.tape) - 0.5 * PAGE) * s;
        let half = vec2(0.5 * wide + 6.0, 10.5);
        c.shape(mid + vec2(0.0, 1.5) * s, (half.x + 4.0) * s, ink(0x6B4326, 0.22), |p| round_box(p, half * s, 2.0 * s));
        // (Torn off at both ends.)
        c.shape(mid, (half.x + 4.0) * s, ink(0xF0BE7C, 1.0), |p| round_box(p, vec2(half.x * s - 1.6 * s * (p.y / (2.4 * s)).sin().abs(), half.y * s), 0.5 * s));
        let (words, size) = ("不许看", (12.0 * s).round());
        text::write(c, mid - vec2(0.5 * text::measure(words, size).x, 0.0), size, ink(0x8A5427, 1.0), words);
    }
    fn draws(&self, page: usize, wide: f32, c: &mut Canvas, cam: &Cam) {
        let s = self.inch * cam.unit;
        let all = self.all.as_deref().unwrap_or_default();
        let on = &all[(page * MANY).min(all.len())..((page + 1) * MANY).min(all.len())];
        let mid = vec2(cam.x + self.mid.x * cam.unit, cam.y - self.mid.y * cam.unit);
        let (left, more) = (self.side > 0.0, [page > 0, (page + 1) * MANY < all.len()]);
        paper::kept(format!("guests {page} {left} {} {s}", self.below), || paint(on, left, self.below, more, s), |px| {
            if wide >= 1.0 {
                return paper::unfold(c, px, mid, self.shown);
            }
            let half = vec2(px.w as f32, px.h as f32) * 0.5;
            let seam = half - vec2(0.5 * PAGE.x * s, 0.0);
            c.place(px, seam, mid + seam - half, Mat2::from_cols(vec2(wide, -0.3 * (1.0 - wide) * wide.sqrt()), Vec2::Y), smooth(0.0, 0.12, wide));
        });
    }
}

impl Act for Guests {
    fn name(&self) -> &'static str {
        "guests"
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
    fn room(&self) -> Room {
        let (lo, hi) = (self.mid - self.half - 0.2, self.mid + self.half + 0.3);
        Room::default().with(Room { left: -lo.x, right: hi.x, up: (hi.y + 0.1).max(2.75 + self.lift), down: -lo.y })
    }
    fn cross(&self) -> Option<Vec2> {
        self.stop.place().filter(|_| self.shown >= 1.0)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.shuts.is_none() && self.shown >= 1.0 && (self.stop.hit(at) || self.holds_it(at))
    }
    fn rolls(&self, at: Vec2) -> bool {
        self.shuts.is_none() && self.shown >= 1.0 && self.holds_it(at)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.all.is_none() {
            self.all = Some(c.memory.town.guests.iter().rev().copied().collect());
        }
        self.fits(c);
        self.t = c.t;
        self.turn = (self.turn + c.dt / TURNS).min(1.0);
        self.holds = Default::default();
        let (t, s) = (c.t, self.side);
        let mut over = false;
        if t < OPENS {
            self.out = fetch(c.pose, t * 1.2, s);
            let grip = smooth(0.40, 0.50, t) * smooth(OPENS, OPENS - 0.15, t);
            self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.40, 0.62, grip));
            c.score(t - c.dt, t, &[(0.45, Pop, 1.3, 0.35), (OPENS - 0.05, Rustle, 1.3, 0.7)]);
        } else if let Some(u) = self.shuts {
            if u == 0.0 {
                c.sound(Thud, 1.6, 0.5);
                c.bubble.hush();
            }
            self.shuts = Some(u + c.dt);
            self.shown = (self.shown - c.dt / 0.2).max(0.0);
            let back = FETCH - (u - 0.25).max(0.0);
            mien::SMUG.looking(-0.6 * s, 0.2).on(c.pose, hold(u, 1.2, 0.1, 0.2));
            self.out = fetch(c.pose, back, s) && u > 0.1;
            self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.40, 0.62, smooth(0.0, 0.2, u) * smooth(0.95, 0.75, u)));
            over = u > PUTS;
        } else {
            self.out = false;
            self.shown = (self.shown + c.dt / 0.34).min(1.0);
            if self.shown >= 1.0 {
                self.reads(c);
            }
            if c.at(OPENS + 0.55) {
                grow::tell(c, if self.here().is_empty() { "guests.none" } else { "guests.shows" });
            }
        }
        let on = if self.shuts.is_some() { smooth(0.4, 0.05, self.shuts.unwrap_or(0.0)) } else { smooth(OPENS - 0.1, OPENS + 0.25, t) };
        c.pose.at.y += self.lift * on;
        let corner = vec2(if self.below { self.mid.x + self.half.x - 0.14 } else { self.mid.x + s * (self.half.x - 0.12) }, self.mid.y + self.half.y + 0.19);
        self.stop.step(c, corner, if self.shuts.is_none() && self.shown >= 1.0 { f32::INFINITY } else { 0.0 });
        let part = if self.shuts.is_some() { 2 } else { (self.shown >= 1.0) as u8 };
        self.seam.step(part, c.pose, c.dt);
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
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if !self.out {
            return;
        }
        let place = shifted(held(rig, vec3(0.0, 0.02, 0.12)), Vec3::ZERO, Quat::from_rotation_y(-1.25) * Quat::from_rotation_z(0.1));
        let place = sized(place, 0.85 * if self.shuts.is_some() { 1.0 } else { smooth(OPENS - 0.08, OPENS - 0.26, self.t) });
        toys::book(rig, &self.things.put(0, place), [1.40, 0.0], Vec2::ZERO, [0.0; 2], 0, cam);
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.shown <= 0.0 {
            return;
        }
        let k = smooth(0.0, 1.0, self.turn);
        if self.turn >= 1.0 || self.shown < 1.0 {
            self.draws(self.page, 1.0, c, cam);
            if self.shown >= 1.0 {
                self.tapes(c, cam);
            }
        } else {
            let (low, high, wide) = if self.page > self.was { (self.page, self.was, 1.0 - k) } else { (self.was, self.page, k) };
            self.draws(low, 1.0, c, cam);
            self.draws(high, wide.clamp(0.02, 0.99), c, cam);
        }
        // Holes along its seam: it is a book.
        let s = self.inch * cam.unit;
        for i in 0..if self.shown >= 1.0 { 8 } else { 0 } {
            let at = vec2(cam.x + self.mid.x * cam.unit, cam.y - (self.mid.y + self.half.y) * cam.unit) + vec2(PAGE.x * (i as f32 / 7.0 - 0.5) * 0.86, 6.0) * s;
            c.shape(at, 5.0 * s, ink(0xB9854E, 0.8), |p| round_box(p, vec2(2.4, 1.5) * s, 1.4 * s));
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.stop.draw(c, cam);
    }
}

/// For the studio.
pub fn by_name(_with: &str) -> Option<Box<dyn Act>> {
    Some(Box::new(Guests::new()))
}
