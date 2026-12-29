//! What the games show besides the duck and its friends. There is no stage behind it, only people's own desktop: so every
//! word brings its own ground along, a thick pale rim or a piece of wood or paper, and is small enough to be somebody's
//! prop. The count jumps out of its head. What to do is on a small sign that somebody holds, the result on a board that is
//! held up when all is over. A round chip of wood ends the game, and a wooden key is for people who would rather press the
//! space bar: both keep out of sight until a hand comes near, and then they are there, solid, not a pale shadow of
//! themselves.
//!
//! None of this ever makes way for anything: the bubble keeps clear of it, and hearts of the bubble (see bubble.rs). And of
//! all that can be read there is only a little at a time: the old count is gone before the next one comes, the count before
//! the board, and at the board the key.
use crate::acts::Ctx;
use crate::bubble::{keep_clear, reserve, Rect};
use crate::canvas::{capsule, circle, ink, put, round_box, Canvas, Coat};
use crate::paper::{carve, forget, kept, nail, plank};
use crate::pet::Means;
use crate::rig::Cam;
use crate::text;
use crate::util::{back_out, smooth};
use glam::{Mat2, Vec2, Vec4};
use std::cell::{Cell, RefCell};

/// Places are on the stage: duck units from the spot under the duck's feet, y up.
#[derive(Clone, Debug)]
pub struct Hud {
    /// Middle and half size of the place that all of them take up. The chip is in its upper right corner.
    pub mid: Vec2,
    pub half: Vec2,
    /// Up to here the picture reaches: the count jumps no higher.
    pub top: f32,
    /// 0 to 1: how much of all this is there.
    pub shown: f32,
    pub count: u32,
    /// The best so far, for the board. 0: none yet.
    pub best: u32,
    /// A word on a slip of paper beside the count, like "还差 3". On its left (-1), or on its right (1); it changes sides by going away
    /// here and coming up there: so much of it is there, times its side.
    pub note: String,
    pub outer: f32,
    turns: f32,
    /// The count is golden: a record.
    pub gold: bool,
    /// How near the record is (see `nears`): the count is red then, and the nearer, the less can it keep still.
    pub close: f32,
    /// So many good ones in a row, 0 to 1: the count gets larger, warmer, and jumps higher.
    pub vigor: f32,
    /// The top of its head, out of which the count jumps, and where it hangs then: over it, or beside it when something else
    /// is about to land there.
    pub head: Vec2,
    pub rest: Vec2,
    /// Whoever shows the game leads the count by the hand: sideways it is exactly where `rest` is, and it only bounces up and down.
    /// And the next one jumps out from there, and not out of its head.
    pub led: bool,
    from: Option<Vec2>,
    /// How large it is where there is too little room for it; 1: as ever.
    tight: f32,
    /// How high the top of its head was in the step before.
    was: f32,
    /// A key beside the chip, for those who want to play with the space bar; true: it has been pressed, and the keyboard is
    /// ours. None: nobody needs it now.
    pub keys: Option<bool>,
    /// What to do next: on the sign, or, as soon as that is there, on the board. It comes and goes by itself, too.
    pub hint: Option<&'static str>,
    /// Something that has nothing to do with the game: it is on the sign for so long, and what to do next has to wait.
    news: (String, f32),
    /// The result on a board: "23 个！", and what it says to that. The count makes way for it.
    pub board: Option<(String, String)>,
    /// Where the hand of whoever plays is, if there is one that hovers. `fingers`: there is none, but fingers; then the chip is
    /// always there. `closed`: nothing is left to be pressed.
    pub hand: Option<Vec2>,
    pub fingers: bool,
    pub closed: bool,
    /// So far down below its feet the screen goes, but no further than a hand may be there (`BENEATH`). 0: it stands at the lower edge, as
    /// ever. Where it has been put down higher up there is room for a hand, and fingers like to be there, for there they hide nothing.
    pub below: f32,
    /// A finger may miss the chip by so much (duck units), letters are no smaller than this (pixels; see `touch`), and so large
    /// is the key then (half of it, duck units).
    finger: f32,
    least: f32,
    cap: Vec2,
    ball: Ball,
    /// Where the count was seen last.
    seen: Cell<Vec2>,
    /// What stood there before, on its way out: it is pressed flat, and gone when the next one comes.
    out: Option<(String, Dress, Ball)>,
    /// A word that stands where the count is, and for how long: three, two, one.
    call: Option<(&'static str, f32)>,
    /// Seconds since a count with a nought at its end has come, and since somebody has tripped.
    tens: f32,
    shock: f32,
    chip: Pop,
    said: (String, f32),
    /// Seconds since all this began; and the slip of paper beside the count as it was drawn last.
    t: f32,
    slip: RefCell<Slip>,
    key: Key,
    line: Line,
    held: Held,
}

/// A slip of paper beside the count: its words and their colour, where its middle was (duck units), how much of it was there, and when
/// that was.
#[derive(Clone, Debug, Default)]
struct Slip {
    words: String,
    rgb: u32,
    at: Vec2,
    there: f32,
    t: f32,
}

/// Something that pops up: how much of it there is, and how fast that changes. It goes a little too far, and comes back.
#[derive(Clone, Copy, Debug, Default)]
struct Pop {
    x: f32,
    v: f32,
}

/// The board as it is, and while it goes: what is written on it (how many, the best so far, what it says to that), how much of it
/// is there; what to do next, on the strip that is stuck to its lower edge, and since when it is there; the ceiling over it, which
/// stays the same until it is gone; and if it was held up by two sticks, where those ended when somebody had them last (from the middle
/// of its lower edge, pixels).
#[derive(Clone, Debug, Default)]
struct Held {
    says: (String, String),
    best: String,
    gold: bool,
    there: f32,
    again: &'static str,
    since: f32,
    top: f32,
    sticks: Cell<Option<[Vec2; 2]>>,
}

/// The count hangs on a spring: where it is, how fast it goes there; how far it leans, and how fast that changes; and since when
/// it is there (below zero: it is still to come).
#[derive(Clone, Copy, Debug, Default)]
struct Ball {
    at: Vec2,
    v: Vec2,
    lean: f32,
    spin: f32,
    t: f32,
}

/// The count as it is drawn: the words, their middle and half size (duck units), and how they are stretched and turned.
struct Stand {
    words: String,
    at: Vec2,
    half: Vec2,
    by: Mat2,
}

/// How the count looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Dress {
    Plain,
    Warm,
    Close,
    Gold,
    /// Three, two, one.
    Call,
}

/// How the key is doing.
#[derive(Clone, Copy, Debug)]
struct Key {
    pop: Pop,
    /// It is golden: it works.
    on: bool,
    /// Seconds since it went down.
    hit: f32,
}

/// How the sign is doing: what it says, how much of it is there, and seconds since it was to hop.
#[derive(Clone, Debug, Default)]
struct Line {
    words: String,
    there: f32,
    hop: f32,
}

/// How the board is held up: where the middle of its lower edge is, how far it leans, how large it is (0: put away), and the hands
/// that have its two sticks. None: it is on one stick, and that ends behind the duck.
#[derive(Clone, Copy, Debug, Default)]
pub struct Raised {
    pub at: Vec2,
    pub lean: f32,
    pub size: f32,
    pub hands: Option<[Vec2; 2]>,
}

const BROWN: u32 = 0x5B3A1E;
const RED: u32 = 0xB33A22;
const GOLD: u32 = 0xFFC83D;
/// The rim of golden letters.
const BARK: u32 = 0x6B3A10;
/// The pale rim of the count, and the thin warm line around that: on a white desktop one sees by it that this is a thing.
const CREAM: u32 = 0xFFF9EC;
const SEAM: u32 = 0xB98550;
/// The sign reaches no further out than this beyond its stick: if it has to be wider, then towards the duck.
const OUTER: f32 = 0.16;
/// How large the count is, how much larger after many good ones, and with a nought at its end, for one beat.
const SIZE: f32 = 0.60;
const MORE: f32 = 0.30;
const TENS: f32 = 0.30;
/// How large small letters are: on the sign, the key, the slip beside the count; on the board. (Duck units.) And never smaller
/// than this, times the scale of the smallest letters on a page: 13 of its pixels.
const SMALL: f32 = 0.185;
const LEAST: f32 = 15.0;
/// What the key says.
const SPACE: &str = "用空格跳";
/// So long an answer to something else stays on the sign.
const NEWS: f32 = 3.0;
/// Half the size of the chip. A finger needs more: then it is as wide as that may miss it.
const CROSS: f32 = 0.165;
/// So near the chip is as good as on it. And by so much a finger may miss it, times the scale of the smallest letters on a
/// page: 20 of its pixels.
const NEAR: f32 = 0.27;
const FINGER: f32 = 24.0;
/// Where a finger is as large as that, it is a small telephone.
const TINY: f32 = 0.30;
/// A hand anywhere around the game brings chip and key out; one so near makes the chip as large as it gets.
const BESIDE: f32 = 0.75;
const AROUND: f32 = 0.80;
/// So long the board needs to come down again.
const DOWN: f32 = 0.16;
/// The sign leans no more than this (radians), and is so nearly as large as it was painted: it is at rest.
const CALM: f32 = 0.004;
/// So much of the board, below all that is written there, is for the strip with what to do next (of its small letters); and so
/// far that sticks out at its side (duck units).
const STRIP: f32 = 0.97;
const OUT: f32 = 0.42;
/// A hand that is no further below its feet than this (duck units) is still there.
pub const BENEATH: f32 = 2.5;

impl Hud {
    /// Where it stands, and whether there is a mouse or a finger.
    pub fn hands(&mut self, c: &Ctx) {
        self.fingers = c.means == Means::Touch;
        self.below = ((c.area.y + c.area.h - c.spot.y) / c.unit).clamp(0.0, BENEATH);
    }
    pub fn new(mid: Vec2, half: Vec2, best: u32) -> Self {
        Hud {
            mid, half, top: mid.y + half.y + 1.10, shown: 0.0, count: 0, best, note: String::new(), outer: -1.0, turns: -1.0, gold: false, close: 0.0, vigor: 0.0, head: Vec2::new(0.0, 2.0), rest: Vec2::new(0.0, 2.7), led: false, from: None, tight: 1.0, was: 2.0,
            keys: None, hint: None, news: (String::new(), 0.0), board: None, hand: None, fingers: false, closed: false, below: 0.0, finger: 0.0, least: 0.0, cap: cap(100.0, 0.0), ball: Ball::default(),
            seen: Cell::new(Vec2::new(0.0, 2.7)), out: None, call: None, tens: 9.0, shock: 9.0, chip: Pop::default(), said: (String::new(), 9.0), t: 0.0, slip: RefCell::default(), key: Key { pop: Pop::default(), on: false, hit: 9.0 },
            line: Line::default(), held: Held::default(),
        }
    }
    /// The next one: the last one goes flat, and this one jumps out of its head. 0: the last one only goes.
    pub fn count(&mut self, n: u32) {
        self.leaves();
        self.count = n;
        self.tens = if n > 0 && n % 10 == 0 { 0.0 } else { 9.0 };
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        self.jumps(5.0 + 3.0 * self.vigor, 0.16 * side);
    }
    /// The same one goes flat, and comes up once more: somewhere else.
    pub fn again(&mut self) {
        self.leaves();
        self.jumps(5.0 + 3.0 * self.vigor, 0.0);
    }
    /// For so long the one that is there now has been there.
    pub fn since(&self) -> f32 {
        self.ball.t
    }
    /// How far from the record it is: `n` now, and `best` before this round (fewer than `least` were none). As many as that is as
    /// near as it gets: with the next one the record is broken, and the count is golden.
    pub fn nears(&mut self, n: u32, best: u32, least: u32) {
        self.gold = best >= least && n > best;
        self.close = if best >= least && (1..=best).contains(&n) && best - n <= 3 { 1.0 - 0.22 * (best - n) as f32 } else { 0.0 };
    }
    /// The duck has come down, so hard (0 to 1): the count comes down with it, and bounces.
    pub fn land(&mut self, hard: f32) {
        self.ball.v.y -= (2.2 + 1.8 * self.vigor) * hard;
        self.ball.spin += 1.6 * (0.4 + self.vigor) * if self.count % 2 == 0 { 1.0 } else { -1.0 };
    }
    /// Somebody has tripped: that goes right through the count.
    pub fn trip(&mut self) {
        self.shock = 0.0;
        self.ball.spin += if self.count % 2 == 0 { 6.0 } else { -6.0 };
    }
    /// Three, two, one: each of them jumps out of its head like the count, for so many seconds.
    pub fn call(&mut self, word: &'static str, secs: f32) {
        self.leaves();
        self.call = Some((word, secs));
        self.jumps(self.leaps(), 0.0);
    }
    /// How fast they do that: less so beside its head, where there may be something above them.
    fn leaps(&self) -> f32 {
        if self.from.is_some() { 2.7 } else { 6.0 }
    }
    /// What stands there now makes room for what comes.
    fn leaves(&mut self) {
        let words = match self.call {
            _ if self.ball.t <= 0.0 => return,
            Some((word, _)) => word.to_string(),
            None if self.count > 0 => self.count.to_string(),
            None => return,
        };
        self.out = Some((words, self.dress(), Ball { at: self.seen.get(), t: 0.0, ..self.ball }));
    }
    /// It comes out of its head, so fast, as soon as nothing stands there any more.
    fn jumps(&mut self, fast: f32, lean: f32) {
        self.ball = Ball { at: self.begins(), v: Vec2::Y * fast, lean, spin: 0.0, t: if self.out.is_some() { -AWAY } else { 0.0 } };
    }
    fn begins(&self) -> Vec2 {
        self.from.unwrap_or(self.head) - Vec2::Y * DEEP
    }
    fn dress(&self) -> Dress {
        match () {
            _ if self.call.is_some() => Dress::Call,
            _ if self.gold => Dress::Gold,
            _ if self.close > 0.0 || self.tens < 0.36 => Dress::Close,
            _ if self.vigor >= 0.4 => Dress::Warm,
            _ => Dress::Plain,
        }
    }
    /// The space bar went down: so does the key.
    pub fn tap(&mut self) {
        self.key.hit = 0.0;
    }
    /// The sign hops once, gently: somebody may not have seen it.
    pub fn nudge(&mut self) {
        self.line.hop = 0.0;
    }
    /// Writes a few words on the sign that have nothing to do with the game. False: nobody is there to hold it up.
    pub fn tell(&mut self, words: &str) -> bool {
        let free = self.shown >= 1.0 && !self.closed && self.board.is_none() && self.held.there <= 0.0;
        if free {
            self.news = (words.to_string(), NEWS);
        }
        free
    }
    /// Something else is wanted of the duck, and all this has to go at once. Only the sign that is held up just now stays as it is:
    /// whoever has it in its wing takes it along. (One that has hardly come up goes back.)
    pub fn packs(&mut self) {
        self.hint = self.hint.filter(|w| self.line.there > 0.5 && self.line.words == **w && self.board.is_none());
        (self.board, self.keys, self.closed) = (None, None, true);
        self.note.clear();
        self.count(0);
    }
    /// Is there a board, or what is left of it on its way down?
    pub fn boards(&self) -> bool {
        self.held.there > 0.0
    }
    /// How much of the sign there is: somebody has to hold it up.
    pub fn signs(&self) -> f32 {
        self.line.there
    }
    /// What is written there just now: what to do; what is on the key, as long as that is to be seen; and beside the count, or on
    /// the sign, but not of the game.
    pub fn written(&self) -> [&str; 3] {
        let (sign, news) = (if self.line.there > 0.0 { self.line.words.as_str() } else { "" }, &self.news.0);
        let other = !sign.is_empty() && sign == news;
        let note = if sign.is_empty() { self.note.as_str() } else { "" };
        [if self.held.there > 0.0 { self.held.again } else if other { "" } else { sign }, if self.key.pop.x > 0.0 { SPACE } else { "" }, if other { news } else { note }]
    }
    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.said.1 += dt;
        if self.said.0 != self.note {
            self.said = (self.note.clone(), 0.0);
        }
        (self.tens, self.shock) = (self.tens + dt, self.shock + dt);
        let to = self.outer - self.turns;
        self.turns += to.clamp(-dt / 0.06, dt / 0.06);
        // As soon as it is out it does not get into its head again: when the duck jumps, that gives the count a push. (Unless it
        // hangs beside it.)
        let up = (self.head.y - self.was) / dt.max(1e-3);
        self.was = self.head.y;
        let begins = self.begins();
        let b = &mut self.ball;
        if b.t < 0.0 {
            (b.t, b.at) = (b.t + dt, begins);
        } else {
            b.step(self.rest, dt);
            if self.led {
                (b.at.x, b.v.x) = (self.rest.x, 0.0);
            }
            let least = self.head.y - DEEP + (DEEP + CLEAR) * (b.t / 0.10).min(1.0);
            if b.at.y < least && b.over(self.head.x) > 0.5 && self.rest.y > self.head.y {
                (b.at.y, b.v.y) = (least, b.v.y.max(up.min(6.0)));
            }
        }
        if let Some((_, _, b)) = &mut self.out {
            b.t += dt;
        }
        self.out.take_if(|o| o.2.t >= AWAY);
        if let Some((_, left)) = &mut self.call {
            *left -= dt;
        }
        if self.call.as_ref().is_some_and(|c| c.1 <= 0.0) {
            self.leaves();
            self.call = None;
            self.jumps(self.leaps(), 0.0);
        }
        let hand = self.hand;
        let near = |mid: Vec2, half: Vec2| hand.is_some_and(|h| ((h - mid).abs() - half).max(Vec2::ZERO).length() < BESIDE);
        let goal = match hand {
            _ if self.closed => 0.0,
            _ if self.fingers => 1.0,
            _ if near(self.cross(), Vec2::ZERO) || self.keys.is_some() && near(self.key(), self.cap) => 1.0,
            Some(h) if self.around(h) => AROUND,
            _ => 0.0,
        };
        self.chip.to(goal, dt);
        let k = &mut self.key;
        k.hit += dt;
        if let Some(on) = self.keys.filter(|on| *on != k.on) {
            (k.on, k.hit) = (on, 0.0);
        }
        let goal = match self.keys {
            // Whoever plays with the space bar has to see what gives it back.
            Some(true) if !self.closed => 1.0,
            Some(false) if !self.fingers && goal > 0.0 => 1.0,
            _ => 0.0,
        };
        k.pop.to(goal, dt);
        let fade = |v: &mut f32, to: bool, secs: [f32; 2]| *v = (*v + if to { dt / secs[0] } else { -dt / secs[1] }).clamp(0.0, 1.0);
        let (hint, l) = (self.hint.unwrap_or_default(), &mut self.line);
        l.hop += dt;
        self.news.1 -= dt;
        // As soon as there is a board, nobody needs a sign.
        let says = if self.board.is_some() || self.held.there > 0.0 { "" } else if self.news.1 > 0.0 { &self.news.0 } else { hint };
        if l.there <= 0.0 && l.words != says {
            l.words = says.to_string();
        }
        fade(&mut l.there, !says.is_empty() && l.words == says, [0.26, 0.18]);
        if self.board.is_some() && self.count > 0 {
            self.count(0);
        }
        let h = &mut self.held;
        h.since += dt;
        if let Some(b) = &self.board {
            if h.says != *b {
                let best = if self.gold { "新纪录！".into() } else if self.best > 0 { format!("最好 {}", self.best) } else { String::new() };
                *h = Held { says: b.clone(), best, gold: self.gold, ..Held::default() };
            }
            h.top = self.top;
            if h.again != hint {
                (h.again, h.since) = (hint, 0.0);
            }
        }
        // (The count is gone first.)
        fade(&mut h.there, self.board.is_some() && self.out.is_none(), [0.12, DOWN]);
        if h.there <= 0.0 && self.board.is_none() {
            *h = Held::default();
        }
    }
    /// Is this hand near what goes on here?
    fn around(&self, at: Vec2) -> bool {
        ((at - self.mid).abs() - self.half).max_element() < 0.45
    }
    /// On a page (see `Pet::letters`) all this may be small, but a finger is not, nor are eyes any better: how many duck units a
    /// finger is, and how many pixels a letter needs.
    pub fn touch(&mut self, letters: f32, unit: f32) {
        (self.finger, self.least) = (FINGER * letters / unit, LEAST * letters);
        self.cap = cap(unit, self.least);
    }
    /// So far around a press (duck units) the next one may land that is meant for the same spot: `mouse`; a finger needs more where all
    /// is small.
    pub fn palm(&self, mouse: f32) -> f32 {
        if self.fingers { mouse.max(1.4 * self.finger) } else { mouse }
    }
    /// Is this press on the chip? It may miss by a little; by more where all is small, but not where the key is.
    pub fn closes(&self, at: Vec2) -> bool {
        let by = at.distance(self.cross());
        by < NEAR.max(self.rim() + 0.05) || by < 1.3 * self.finger && !self.keyed(at)
    }
    /// Is it on the key?
    pub fn keyed(&self, at: Vec2) -> bool {
        self.key.pop.x > 0.5 && self.keys.is_some() && ((at - self.key()).abs() - self.cap - 0.05).max_element() < 0.0 && at.distance(self.cross()) >= NEAR
    }
    /// All this is flat on the picture, however far the camera looks down: people press it where they see it (the other
    /// way round it is `Cam::stage`).
    pub(crate) fn spot(cam: &Cam, p: Vec2) -> Vec2 {
        Vec2::new(cam.x + p.x * cam.unit, cam.y - p.y * cam.unit)
    }
    pub fn cross(&self) -> Vec2 {
        self.mid + self.half - Vec2::splat(IN)
    }
    fn key(&self) -> Vec2 {
        self.cross() - Vec2::new(self.rim() + APART + self.cap.x, 0.0)
    }
    /// Half the size of the chip.
    fn rim(&self) -> f32 {
        CROSS.max(0.5 * self.finger)
    }
    /// How large the letters are that are `part` duck units high.
    fn small(&self, u: f32, part: f32) -> f32 {
        letters(u, part, self.least)
    }

    /// For `Act::ground`: the count, and the word beside it. They hang behind whatever is on `body`: so it comes out of the
    /// duck's head, and the rope goes by in front of it. Clicks go through. `peak`: how high its curl reaches in this very picture
    /// (duck units): as soon as the count is out it stands on that, at least.
    pub fn over(&self, c: &mut Canvas, body: &Canvas, cam: &Cam, peak: f32) {
        let (u, size) = (cam.unit, self.size() * cam.unit);
        if self.finger > TINY {
            // The words of the page are right above all this, and what it says is large here: it stays below the ceiling, too.
            reserve(Rect { lo: Vec2::new(0.0, -99.0 * u), hi: Vec2::new(c.w as f32, cam.y - self.top * u) }, 0.0);
        }
        if let Some((words, dress, b)) = &self.out {
            // It goes flat where it is.
            let k = 1.0 - b.t / AWAY;
            numeral(c, body, Self::spot(cam, b.at), words, *dress, size, Mat2::from_angle(b.lean) * Mat2::from_diagonal(Vec2::new(0.7 + 0.3 * k, k)), self.shown.min(1.0));
        }
        let stands = self.stands(u, peak);
        if let Some(s) = &stands {
            self.seen.set(s.at);
            let (mid, half) = (Self::spot(cam, s.at), s.half * u);
            keep_clear(Rect::around(mid, half));
            // It trembles: the nearer the record, the more; and all of it when somebody trips.
            let much = if self.call.is_some() { 0.0 } else { 0.020 * self.close + 0.045 * smooth(0.42, 0.0, self.shock) };
            let shiver = Vec2::new((self.ball.t * 61.0).sin(), (self.ball.t * 47.0).cos()) * much * u;
            numeral(c, body, mid + shiver, &s.words, self.dress(), size, s.by, self.shown.min(1.0));
        }
        self.slips(c, cam, stands.and_then(|s| self.beside(&s, u)));
    }
    /// The slip of paper beside the count, if it has a place there: it pops up, and goes along with that. As soon as it has none any more
    /// it goes flat where it was, just as the count does.
    fn slips(&self, c: &mut Canvas, cam: &Cam, beside: Option<(Vec2, Vec2)>) {
        let (small, mut last) = (self.small(cam.unit, 0.21), self.slip.borrow_mut());
        let Some((at, wide)) = beside else {
            let left = 1.0 - (self.t - last.t) / AWAY;
            if left > 0.0 && last.there > 0.5 {
                let flat = Mat2::from_diagonal(Vec2::new(0.7 + 0.3 * left, left)) * last.there;
                kept(format!("slip {} {} {small}", last.words, last.rgb), || noted(&last.words, small, last.rgb), |px| {
                    c.place(px, Vec2::new(px.w as f32, px.h as f32) * 0.5, Self::spot(cam, last.at), flat, 1.0);
                });
            }
            return;
        };
        let (rgb, mid) = (if self.gold { 0xA8501A } else { RED }, Self::spot(cam, at));
        let there = self.slip_there();
        keep_clear(Rect::around(mid, wide * cam.unit));
        slip(c, mid.round(), small, &self.note, rgb, there);
        if last.words != self.note {
            last.words.clone_from(&self.note);
        }
        (last.rgb, last.at, last.there, last.t) = (rgb, at, there, self.t);
    }
    /// How much there is of that slip: none at first, and none while it goes over to the other side.
    fn slip_there(&self) -> f32 {
        back_out(self.said.1 / 0.16) * smooth(0.0, 0.05, self.ball.t) * smooth(0.6, 0.0, self.line.there) * self.turns.abs()
    }
    /// Which way it is from the count: to the right (1) or to the left (-1). None: it is not there, or hardly.
    #[cfg(test)]
    pub fn sided(&self, u: f32) -> Option<f32> {
        let s = self.stands(u, 0.0)?;
        self.beside(&s, u).filter(|_| self.slip_there() > 0.3).map(|(at, _)| (at.x - s.at.x).signum())
    }
    /// What stands over its head, and half the size of that.
    fn stood(&self, u: f32) -> Option<(String, Vec2)> {
        let words = match self.call {
            Some((word, _)) => word.to_string(),
            None if self.count > 0 => self.count.to_string(),
            None => return None,
        };
        let size = self.size();
        let half = Vec2::new(text::measure_rimmed(&words, size * u).x * 0.5 / u + 0.08 * size, 0.47 * size);
        Some((words, half))
    }
    /// Where the count is, if there is one, and how it looks there.
    fn stands(&self, u: f32, peak: f32) -> Option<Stand> {
        let (words, half) = self.stood(u)?;
        let b = &self.ball;
        let there = back_out(self.shown) * smooth(-0.02, 0.05, b.t);
        if b.t < 0.0 || there < 0.05 {
            return None;
        }
        let size = self.size();
        // It is drawn long as it flies, and pressed flat as it turns round; and with a nought at its end it is larger, for one beat.
        let long = (1.0 + 0.045 * b.v.y.abs().min(7.0) - 0.05 * (b.at.y - self.rest.y).min(0.0).abs().min(1.0)).clamp(0.8, 1.35);
        let large = there * self.tight * (1.0 + TENS * smooth(0.0, 0.08, self.tens) * smooth(0.46, 0.28, self.tens));
        // (However high it jumps, there is a ceiling; and walls on both sides.)
        let most = self.top - (half.y * long * large + half.x * large * b.lean.abs().min(1.0) + 0.20 * size);
        let wall = (self.half.x - 0.02 - (half.x + half.y * b.lean.abs().min(1.0)) * large).max(0.0);
        let out = (b.t / 0.10).min(1.0);
        let least = peak + 0.50 * size * large.max(1.0) * (2.0 * out - 1.0) - DEEP * (1.0 - out);
        let least = if self.rest.y > self.head.y { least - 3.0 * (1.0 - b.over(self.head.x)) } else { f32::MIN };
        let at = Vec2::new(b.at.x.clamp(self.mid.x - wall, self.mid.x + wall), b.at.y.max(least).min(most));
        Some(Stand { words, at, half: half * Vec2::new(1.0, long.max(1.0)) * large.max(self.tight), by: Mat2::from_angle(b.lean) * Mat2::from_diagonal(Vec2::new(1.0 / long.sqrt(), long) * large) })
    }
    /// Where the slip of paper beside the count is, its middle and half its size (duck units). It makes way for a sign: there would be
    /// too much to read.
    fn beside(&self, s: &Stand, u: f32) -> Option<(Vec2, Vec2)> {
        let wide = paper(&self.note, self.small(u, 0.21)) / u;
        let side = if self.turns > 0.0 { 1.0 } else { -1.0 };
        // (Between the walls, as the count is.)
        let wall = (self.half.x + 0.15 - wide.x).max(0.0);
        let x = (s.at.x + side * (s.half.x + wide.x + 0.05)).clamp(self.mid.x - wall, self.mid.x + wall);
        (!self.note.is_empty() && self.call.is_none() && self.line.there < 0.6).then(|| (Vec2::new(x, s.at.y + 0.05), wide))
    }
    /// So long until the next one is there, when the last one is on its way out.
    pub fn between(&self) -> f32 {
        (-self.ball.t).max(0.0)
    }
    /// The next one jumps out of its head, or, less high, from there.
    pub fn starts(&mut self, from: Option<Vec2>) {
        if from.is_some() && self.from.is_none() {
            self.ball.v.y *= 0.45;
        }
        self.from = from;
    }
    /// Something goes by close to it: it draws itself in, down to that size, and lets go again more slowly.
    pub fn squeezed(&mut self, size: f32, dt: f32) {
        let size = size.clamp(0.62, 1.0);
        self.tight += (size - self.tight) * (1.0 - (-dt / if size < self.tight { 0.015 } else { 0.09 }).exp());
    }
    /// How the count will bounce in the next moments, `every` so many seconds: how far above its place it is then (x), and how fast it
    /// goes (y). It is still to come: out of its head (true), or from there.
    pub fn bounces<const N: usize>(&self, every: f32, inside: Option<bool>) -> [Vec2; N] {
        let wait = self.between();
        let mut b = match inside {
            Some(true) => Ball { at: Vec2::Y * (-DEEP - 0.68), v: self.ball.v, ..Ball::default() },
            Some(false) => Ball { at: Vec2::Y * -DEEP, v: self.ball.v * 0.45, ..Ball::default() },
            None => Ball { at: self.ball.at - self.rest, v: self.ball.v, ..Ball::default() },
        };
        std::array::from_fn(|k| {
            let t = k as f32 * every;
            if k > 0 && t > wait {
                b.step(Vec2::ZERO, every.min(t - wait));
            }
            Vec2::new(b.at.y, b.v.y)
        })
    }
    /// Where the count hangs now; None: there is none. And half the size of it and of the word beside it, for whoever looks for a place
    /// for them.
    pub fn hangs(&self, u: f32) -> Option<Vec2> {
        self.stood(u).map(|_| self.ball.at)
    }
    pub fn takes(&self, u: f32) -> (Vec2, Option<Vec2>) {
        let half = self.stood(u).map_or(Vec2::new(0.3, 0.3), |s| s.1);
        let slip = !self.note.is_empty() && self.call.is_none() && self.line.there < 0.6;
        // (With a nought at its end it is larger, for one beat.)
        (half * if self.tens < 0.42 { 1.0 + TENS } else { 1.0 }, slip.then(|| paper(&self.note, self.small(u, 0.21)) / u))
    }
    /// Where it is drawn, and half its size.
    #[cfg(test)]
    pub fn drawn(&self, u: f32) -> Option<(Vec2, Vec2)> {
        self.stands(u, 0.0).map(|s| (s.at, s.half))
    }
    /// The count and the word beside it are there to be pressed as well, like all that goes on here, but they are drawn where clicks
    /// go through. So for whoever catches those: where they are, down to its head (the middle and half the size of each, duck units).
    /// The place where they hang belongs to them also while they are on their way there, and in the moment in which there is nothing
    /// until the next one comes: a hand cannot wait for that.
    pub fn spots(&self, u: f32, peak: f32) -> [Option<(Vec2, Vec2)>; 2] {
        let Some((words, half)) = self.stood(u) else { return [None; 2] };
        let calm = Stand { words, at: self.rest, half, by: Mat2::IDENTITY };
        let now = self.stands(u, peak);
        let mut all = [self.beside(&calm, u), Some((calm.at, calm.half))].map(|b| b.map(|(mid, half)| [mid - half, mid + half]));
        if let Some(s) = &now {
            for (b, (mid, half)) in all.iter_mut().zip([self.beside(s, u), Some((s.at, s.half))]).filter_map(|(b, is)| Some((b.as_mut()?, is?))) {
                *b = [b[0].min(mid - half), b[1].max(mid + half)];
            }
        }
        if let Some([lo, _]) = &mut all[1] {
            // (Between it and the head nothing is seen.)
            lo.y = lo.y.min(peak.max(lo.y - 0.40 * self.ball.over(self.head.x)));
        }
        all.map(|b| b.map(|[lo, hi]| ((lo + hi) * 0.5, (hi - lo) * 0.5)))
    }
    fn size(&self) -> f32 {
        SIZE * (1.0 + MORE * smooth(0.0, 1.0, self.vigor))
    }

    /// The sign with what to do next, on a stick that somebody has in his hand at `hand` (pixels): how far it leans (to the right),
    /// and how large it is, for whoever only just takes it out from behind his back. It reaches to the left from its stick.
    pub fn sign(&self, c: &mut Canvas, cam: &Cam, hand: Vec2, lean: f32, size: f32) {
        self.sign_to(c, cam, hand, lean, size, false);
    }
    /// How far it reaches from its stick to that side with these words on it (duck units).
    pub fn sign_wide(&self, words: &str, u: f32) -> f32 {
        let small = self.small(u, SMALL);
        // (Its picture has a rim for its shade.)
        2.0 * plated(words.split('，'), u, small).x / u + 0.08 - OUTER
    }
    /// How far the sign that is up now reaches to that side, with all its shade.
    pub fn sign_reaches(&self, u: f32) -> f32 {
        self.sign_wide(&self.line.words, u) + 0.08
    }
    /// The same; to the right from its stick if `right`.
    pub fn sign_to(&self, c: &mut Canvas, cam: &Cam, hand: Vec2, lean: f32, size: f32, right: bool) {
        let l = &self.line;
        let k = size * smooth(0.0, 0.5, self.shown);
        if k < 0.05 || l.there <= 0.0 {
            return;
        }
        let u = cam.unit;
        // It hops once, and a little once more.
        let up = |t: f32| (4.0 * t * (1.0 - t)).max(0.0);
        let hop = 0.10 * (up(l.hop / 0.34) + 0.35 * up((l.hop - 0.34) / 0.22));
        let (words, small) = (&l.words, self.small(u, SMALL));
        kept(format!("sign {words} {u} {small} {right}"), || plate(words, u, small, right), |px| {
            let size = Vec2::new(px.w as f32, px.h as f32);
            let (by, foot) = (Mat2::from_angle(lean) * k, Vec2::new(planted(size.x, u, right), size.y));
            let hand = hand - Vec2::Y * hop * u;
            let mid = hand + by * (size * 0.5 - foot);
            if k > 0.9 {
                keep_clear(Rect::around(mid, size * 0.5 - 0.05 * u));
            }
            // (Nearly straight is straight: its letters are as sharp as they were painted only on whole pixels. Whoever holds it comes to
            // rest ever more slowly, and never quite.)
            if lean.abs() < CALM && (k - 1.0).abs() < CALM {
                let at = (hand - foot).round();
                c.lay(px, at.x as i32, at.y as i32, 1.0);
            } else {
                c.place(px, foot, hand, by, 1.0);
            }
        });
    }
    /// How large the sign is while it pops up in somebody's hand. (Only a little beyond its size: the edge of the picture is near.)
    pub fn risen(&self) -> f32 {
        let pop = back_out(self.line.there);
        pop - 0.6 * (pop - 1.0).max(0.0)
    }

    /// The board with the result. For `Act::behind` if it is held up from behind the duck, else for `Act::front`.
    pub fn board(&self, c: &mut Canvas, cam: &Cam, r: &Raised) {
        let Held { says: (big, line), best, gold, there, again, since, top, sticks: held } = &self.held;
        // It sinks as it goes: behind the duck, where it came from, with all that belongs to it.
        let gone = 1.0 - smooth(0.0, 1.0, *there);
        let stays = self.board.is_some();
        let size = r.size * if stays { self.shown } else { 1.0 - 0.55 * gone };
        if big.is_empty() || size < 0.05 || *there <= 0.0 {
            return;
        }
        let u = cam.unit;
        let mut foot = Self::spot(cam, r.at - Vec2::Y * if stays { 0.0 } else { 1.5 * gone * gone });
        let turn = Mat2::from_angle(r.lean * if stays { 1.0 } else { 1.0 - gone });
        let (small, mut half) = (self.small(u, SMALL), 0.0);
        kept(format!("board {big} {best} {line} {gold} {u} {small}"), || result(big, best, line, *gold, u, small), |px| {
            let whole = Vec2::new(px.w as f32, px.h as f32);
            half = 0.5 * whole.x - pad(u);
            // (Around it there is room for its shade.)
            let up = turn * Vec2::Y * (0.5 * whole.y - pad(u)) * size;
            // However high it shoots up, there is a ceiling.
            let high = 0.5 * (whole.x * turn.x_axis.y.abs() + whole.y * turn.y_axis.y) * size;
            foot.y = foot.y.max(cam.y - top * u + high + up.y);
            let mid = foot - up;
            if stays {
                keep_clear(Rect::around(mid, whole * 0.5 - 0.06 * u));
            }
            if stays {
                held.set(r.hands.map(|h| h.map(|h| Self::spot(cam, h) - foot)));
            }
            let sticks = match held.get() {
                // From the lower edge of the board into their hands; and as they let go of it both go down with it.
                Some(ends) => [-0.50, 0.50].iter().zip(ends).map(|(x, end)| (foot + turn * Vec2::new(*x * u, -0.12 * u) * size, foot + end * if stays { 1.0 } else { size })).collect(),
                None => vec![(foot - turn * Vec2::new(0.0, 0.12 * u) * size, foot + turn * Vec2::new(0.0, 0.60 * u) * size)],
            };
            for (a, mut b) in sticks {
                // It ends behind the duck: not below its feet; and as the board goes not below its belly, for then it may be on its way up
                // already, with the first jump of the next round.
                b.y = b.y.min(cam.y - (0.45 + 0.50 * gone) * u);
                if b.y > a.y {
                    stick(c, a, b, 0.045 * u);
                }
            }
            if size == 1.0 && r.lean == 0.0 {
                let at = (mid - whole * 0.5).round();
                c.lay(px, at.x as i32, at.y as i32, 1.0);
            } else {
                c.place(px, whole * 0.5, mid, turn * size, 1.0);
            }
        });
        if !again.is_empty() {
            // It is slapped onto the lower corner, a little askew, once there has been time to read what is above it. (In the middle
            // the curl of the duck would be before it.)
            let k = (*since / 0.12).min(1.0);
            let slap = 1.0 + 0.8 * (1.0 - k) * (1.0 - k) + 0.05 * (k * std::f32::consts::PI).sin();
            kept(format!("strip {again} {small}"), || strip(again, small), |px| {
                let mid = Vec2::new(px.w as f32, px.h as f32) * 0.5;
                let at = foot + turn * Vec2::new(half + OUT * u - mid.x, -0.01 * u) * size;
                c.place(px, mid, at, turn * Mat2::from_angle(-0.06) * (size * slap), smooth(0.0, 0.35, k));
            });
        }
    }
    /// The board will soon be here: the bubble does not settle there.
    pub fn board_comes(cam: &Cam, at: Vec2) {
        reserve(Rect::around(Self::spot(cam, at), Vec2::new(0.8, 0.5) * cam.unit), 0.5);
    }

    /// For `Act::front`: the chip that ends the game, and the key.
    pub fn front(&self, c: &mut Canvas, cam: &Cam) {
        let (u, shown) = (cam.unit, smooth(0.0, 1.0, self.shown));
        let (cross, key) = (Self::spot(cam, self.cross()), Self::spot(cam, self.key()));
        let (chip, there) = (self.chip.x * shown, self.key.pop.x * shown);
        if chip > 0.2 {
            let r = self.rim() * chip * u;
            keep_clear(Rect::around(cross, Vec2::splat((self.rim() + 0.05) * u)));
            if self.fingers {
                // A finger that comes down beside it has hit it all the same, and nothing behind it.
                catches(c, cross, Vec2::splat(self.finger * u), round);
            }
            // A slice of a branch: bark around it, two rings, and the cross burnt in.
            let coat = Coat { top: 0xF8DDB0, low: 0xE6B87C, rim: ink(0x9A6231, 1.0), wide: (0.024 * u).max(1.2), soft: 0.05 * u, shade: 0.30 };
            c.thing(cross, Vec2::splat(r), &coat, 1.0, |p| (circle(p, r), 0.0));
            c.shape(cross, r, ink(0xC98F57, 0.55), |p| (circle(p, 0.76 * r)).abs() - 0.35);
            let arm = Vec2::splat(r * 0.36);
            c.shape(cross, r, ink(0x5B3110, 1.0), |p| capsule(p, -arm, arm, r * 0.15).min(capsule(p, arm.perp(), -arm.perp(), r * 0.15)));
        }
        if there > 0.2 {
            self.keycap(c, key, u, there, SPACE);
        }
    }
    fn keycap(&self, c: &mut Canvas, key: Vec2, u: f32, there: f32, words: &str) {
        let k = &self.key;
        keep_clear(Rect::around(key, (self.cap + 0.05) * u));
        // It goes down as the space bar does, and when it begins to work.
        let down = smooth(0.0, 0.05, k.hit) * smooth(0.22, 0.10, k.hit);
        let (half, v) = (self.cap * u * there, u * there);
        let (side, face, edge) = if k.on { ([0xF0A92C, 0xD88A16], [0xFFEDA6, 0xFFCB45], 0xA8660E) } else { ([0xDDA468, 0xC98F57], [0xFBE6C2, 0xF1CD98], 0x9A6231) };
        let body = Coat { top: side[0], low: side[1], rim: ink(edge, 1.0), wide: (0.012 * v).max(1.0), soft: 0.05 * v, shade: 0.28 };
        c.thing(key, half, &body, 1.0, |p| (round_box(p, half, 0.080 * v), 0.0));
        let plate = half - Vec2::new(0.026, 0.034) * v;
        let at = key + Vec2::Y * (0.030 * down - 0.022) * v;
        let top = Coat { top: face[0], low: face[1], rim: ink(edge, 0.0), wide: 0.0, soft: 0.022 * v, shade: 0.16 * (1.0 - down) };
        c.thing(at, plate, &top, 1.0, |p| (round_box(p, plate, 0.062 * v), 0.0));
        let size = (self.small(u, SMALL) * there).round();
        text::write(c, at - Vec2::X * text::measure(words, size).x * 0.5, size, ink(0x5B3110, 1.0), words);
    }
}

/// Its words were painted on wood and paper; when the game is over nobody needs that any more.
impl Drop for Hud {
    fn drop(&mut self) {
        forget();
    }
}

/// How large letters are that are `part` duck units high, and no smaller than `least` pixels.
fn letters(u: f32, part: f32, least: f32) -> f32 {
    (part * u).max(least).max(13.0).round()
}
/// Half the size of the key (duck units): what is written on it has to fit.
fn cap(u: f32, least: f32) -> Vec2 {
    let small = letters(u, SMALL, least);
    Vec2::new(text::measure(SPACE, small).x * 0.5 + 0.55 * small, 0.86 * small) / u
}
/// So much room there is around a board for its shade (pixels).
fn pad(u: f32) -> f32 {
    (0.13 * u).ceil()
}

/// The count begins so deep in its head, and then its middle stays so far above it.
const DEEP: f32 = 0.22;
const CLEAR: f32 = 0.30;
/// The last count is gone after so many seconds, and then the next one comes.
pub const AWAY: f32 = 0.065;
/// So far inside of the corner the chip is, and so much is free between it and the key.
const IN: f32 = 0.19;
const APART: f32 = 0.19;

impl Pop {
    fn to(&mut self, goal: f32, dt: f32) {
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as u32 {
            self.v += ((goal - self.x) * 900.0 - self.v * 38.0) * h;
            self.x += self.v * h;
        }
        if goal == 0.0 && self.x < 0.2 {
            *self = Pop::default();
        } else if (goal - self.x).abs() < 0.002 && self.v.abs() < 0.02 {
            *self = Pop { x: goal, v: 0.0 };
        }
    }
}

impl Ball {
    fn step(&mut self, goal: Vec2, dt: f32) {
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as u32 {
            self.v += ((goal - self.at) * 400.0 - self.v * 14.0) * h;
            self.at += self.v * h;
            self.spin -= (self.lean * 330.0 + self.spin * 8.0) * h;
            self.lean += self.spin * h;
        }
        self.t += dt;
    }
    /// 1: it hangs over a head at `x`, 0: beside it.
    fn over(&self, x: f32) -> f32 {
        smooth(0.80, 0.40, (self.at.x - x).abs())
    }
}

/// Large round letters with a pale rim that can be read on any desktop, behind whatever is on `body`. `by`: how they are
/// stretched and turned around their middle.
#[allow(clippy::too_many_arguments)]
fn numeral(c: &mut Canvas, body: &Canvas, mid: Vec2, words: &str, dress: Dress, size: f32, by: Mat2, a: f32) {
    let size = size.round();
    kept(format!("{words} {dress:?} {size}"), || paint(words, dress, size), |px| {
        let from = Vec2::new(px.w as f32, px.h as f32) * 0.5;
        // (On whole pixels as soon as it is calm, or its edges would never be sharp.)
        let calm = by.x_axis.distance(Vec2::X) + by.y_axis.distance(Vec2::Y) < 0.02;
        let (to, by) = if calm { ((mid - from).round() + from, Mat2::IDENTITY) } else { (mid, by) };
        tuck(c, body, px, from, to, by, a);
    });
}
fn paint(words: &str, dress: Dress, size: f32) -> Canvas {
    let wide = text::measure_rimmed(words, size).x;
    let pad = 0.26 * size + 3.0;
    let mut c = Canvas::new((wide + 2.0 * pad).ceil() as usize, (0.86 * size + 2.0 * pad).ceil() as usize);
    let mid = Vec2::new(c.w as f32, c.h as f32) * 0.5;
    let none = ink(0, 0.0);
    let (fill, far) = match dress {
        Dress::Plain => (BROWN, 0.105),
        Dress::Warm => (0x94430F, 0.105),
        Dress::Close | Dress::Call => (0xAE3014, 0.105),
        Dress::Gold => (GOLD, 0.135),
    };
    let mut bare = Canvas::new(c.w, c.h);
    text::write_rimmed(&mut bare, mid, size, ink(fill, 1.0), none, words);
    // From the outside to the inside: the soft shade, the warm line, the rim, the letters.
    text::write_rimmed(&mut c, mid, size, ink(CREAM, 1.0), ink(CREAM, 1.0), words);
    for (r, of) in [(far * size + (0.018 * size).max(1.1), SEAM), (far * size, CREAM)] {
        c.stamp(0, 0, bare.w, &thicker(&bare, r), ink(of, 1.0));
    }
    if dress == Dress::Gold {
        text::write_rimmed(&mut c, mid, size, ink(fill, 1.0), ink(BARK, 1.0), words);
    } else {
        c.lay(&bare, 0, 0, 1.0);
    }
    c
}
/// How much of each pixel is covered when all that is on `c` gets `r` pixels thicker all round. (There is room for that.) It is
/// pushed to all sides, between the pixels as well: that is so much quicker than to write the words for every side again, and
/// there is a new number in the very picture in which it jumps.
fn thicker(c: &Canvas, r: f32) -> Vec<u8> {
    let (w, rows) = (c.w, c.h - 1);
    let from: Vec<u16> = c.px.iter().map(|p| p[3] as u16).collect();
    let mut all = vec![0u8; c.px.len()];
    for k in 0..14 {
        let by = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 14.0) * r;
        let (whole, f) = (by.ceil().as_ivec2(), (by.ceil() - by) * 16.0);
        let (x, y) = (f.x as u16, f.y as u16);
        let part = [(16 - x) * (16 - y), x * (16 - y), (16 - x) * y, x * y];
        let (right, left) = (whole.x.max(0) as usize, (-whole.x).max(0) as usize);
        let n = w - 1 - right.max(left);
        for y in 0..rows {
            let to = y as i32 + whole.y;
            if !(0..c.h as i32).contains(&to) {
                continue;
            }
            let (a, b) = (&from[y * w + left..][..n + 1], &from[(y + 1) * w + left..][..n + 1]);
            let o = &mut all[to as usize * w + right..][..n];
            for i in 0..n {
                let v = a[i] * part[0] + a[i + 1] * part[1] + b[i] * part[2] + b[i + 1] * part[3];
                o[i] = o[i].max((v >> 8) as u8);
            }
        }
    }
    all
}
/// Like `Canvas::place`, but it is only seen where nothing is on `body`.
fn tuck(c: &mut Canvas, body: &Canvas, o: &Canvas, from: Vec2, to: Vec2, by: Mat2, a: f32) {
    if by.determinant().abs() < 1e-3 || a <= 0.0 {
        return;
    }
    let size = Vec2::new(o.w as f32, o.h as f32);
    let corners = [Vec2::ZERO, Vec2::new(size.x, 0.0), Vec2::new(0.0, size.y), size].map(|p| to + by * (p - from));
    let (lo, hi) = corners.iter().fold((Vec2::MAX, Vec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)));
    let (lo, hi) = (lo.floor().max(Vec2::ZERO), hi.ceil().max(Vec2::ZERO).min(Vec2::new(c.w as f32, c.h as f32)));
    let (w, back) = (c.w, by.inverse());
    let [x0, y0, x1, y1] = [lo.x, lo.y, hi.x, hi.y].map(|v| v as usize);
    let px = c.on([x0, y0, x1, y1]);
    let v = |c: [u8; 4]| Vec4::from_array(c.map(f32::from));
    for y in y0..y1 {
        for x in x0..x1 {
            let q = back * (Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - to) + from - 0.5;
            // (What only catches a press hides nothing.)
            let hides = Some(body.px[y * w + x][3]).filter(|a| *a > 2).unwrap_or(0);
            if q.x < 0.0 || q.y < 0.0 || q.x >= size.x - 1.0 || q.y >= size.y - 1.0 || hides == 255 {
                continue;
            }
            let (at, f) = (q.y as usize * o.w + q.x as usize, q.fract());
            let all = [at, at + 1, at + o.w, at + o.w + 1].map(|i| o.px[i]);
            if all[0][3] | all[1][3] | all[2][3] | all[3][3] == 0 {
                continue;
            }
            let all = all.map(v);
            let p = all[0].lerp(all[1], f.x).lerp(all[2].lerp(all[3], f.x), f.y);
            put(&mut px[y * w + x], p * (a * (1.0 - hides as f32 / 255.0)));
        }
    }
}

/// Half the size of the paper that a few small words need, a line for each half of them.
fn paper(words: &str, size: f32) -> Vec2 {
    let wide = words.split('，').map(|l| text::measure(l, size).x).fold(0.0, f32::max);
    Vec2::new(wide * 0.5 + 0.42 * size, (0.18 + 0.62 * words.split('，').count() as f32) * size)
}
/// A few small words on a slip of warm white paper. `k`: how much of it is there.
pub fn slip(c: &mut Canvas, mid: Vec2, size: f32, words: &str, rgb: u32, k: f32) {
    if k < 0.1 {
        return;
    }
    let half = paper(words, size) * k;
    let coat = Coat { top: 0xFFFEFA, low: 0xFFF1D8, rim: ink(SEAM, 1.0), wide: (0.07 * size).max(1.0), soft: 0.35 * size, shade: 0.28 };
    c.thing(mid, half, &coat, k.min(1.0), |p| (round_box(p, half, 0.42 * size), 0.0));
    if k > 0.85 {
        let rows = words.split('，').count() as f32;
        for (i, l) in words.split('，').enumerate() {
            let at = mid + Vec2::new(-text::measure(l, size).x * 0.5, (i as f32 - (rows - 1.0) * 0.5) * 1.24 * size);
            text::write(c, at, size, ink(rgb, 1.0), l);
        }
    }
}
/// The same as a picture of its own.
fn noted(words: &str, size: f32, rgb: u32) -> Canvas {
    let half = (paper(words, size) + 0.7 * size).ceil();
    let mut c = Canvas::new(2 * half.x as usize, 2 * half.y as usize);
    slip(&mut c, half, size, words, rgb, 1.0);
    c
}
/// Somebody calls out a word: a slip with a tail that points down to whoever it is, for `len` seconds, `t` of them ago.
pub fn shout(c: &mut Canvas, at: Vec2, size: f32, t: f32, len: f32, shown: f32, words: &str) {
    let k = back_out(t / 0.10) * smooth(0.0, 0.08, len - t) * shown;
    if k > 0.1 {
        let foot = Vec2::new(0.0, 1.35 * size) * k;
        let r = 0.22 * size * k;
        // (The tail comes and goes with the paper: alone it would be a dot in the air.)
        let there = k.min(1.0);
        c.shape(at, 2.0 * size, ink(SEAM, there), |p| capsule(p, Vec2::Y * 0.6 * size * k, foot, r + (0.07 * size).max(1.0)) + r * (p.y / (1.35 * size * k)).clamp(0.0, 1.0));
        slip(c, at, size, words, RED, k);
        c.shape(at, 2.0 * size, ink(0xFFF1D8, there), |p| capsule(p, Vec2::Y * 0.6 * size * k, foot, r) + r * (p.y / (1.35 * size * k)).clamp(0.0, 1.0));
    }
}

/// A round stick of wood from one spot to another.
fn stick(c: &mut Canvas, a: Vec2, b: Vec2, r: f32) {
    let (mid, half) = ((a + b) * 0.5, (b - a).abs() * 0.5 + r);
    let coat = Coat { top: 0xE9B878, low: 0xC98A4B, rim: ink(0x8A5529, 1.0), wide: (0.25 * r).max(0.9), soft: 0.8 * r, shade: 0.22 };
    c.thing(mid, half, &coat, 1.0, |p| (capsule(p, a - mid, b - mid, r), 0.0));
}
/// Half the size of the small sign, for these lines in letters that large.
fn plated<'a>(lines: impl Iterator<Item = &'a str>, u: f32, size: f32) -> Vec2 {
    let (n, wide) = lines.fold((0.0, 0.0f32), |(n, w), l| (n + 1.0, w.max(text::measure(l, size).x)));
    Vec2::new(wide * 0.5 + 0.13 * u, (n * 1.28 * size + 0.15 * u) * 0.5).round()
}
/// Where the stick is in the picture of a sign that is `wide` pixels wide: near its right end, or near its left one if it reaches to
/// the `right`.
fn planted(wide: f32, u: f32, right: bool) -> f32 {
    let x = (wide * 0.5).max(wide - OUTER * u);
    if right { wide - x } else { x }
}
/// The small sign with what to do next, a line for each half of it, on its stick. `size`: how large its letters are.
fn plate(words: &str, u: f32, size: f32, right: bool) -> Canvas {
    let lines: Vec<&str> = words.split('，').collect();
    let half = plated(lines.iter().copied(), u, size);
    // (The stick is long enough to hold it over the head of a chick.)
    let (pad, long) = ((0.08 * u).ceil(), (0.56 * u).round());
    let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (pad + 2.0 * half.y + long) as usize);
    let mid = half + pad;
    let (x, foot) = (planted(c.w as f32, u, right), c.h as f32 - 0.06 * u);
    stick(&mut c, Vec2::new(x, mid.y), Vec2::new(x, foot), 0.034 * u);
    plank(&mut c, mid, half, 0.11 * u, 0.010 * u, false);
    for (i, l) in lines.iter().enumerate() {
        let y = mid.y + (i as f32 - (lines.len() - 1) as f32 * 0.5) * 1.28 * size;
        carve(&mut c, Vec2::new(mid.x - text::measure(l, size).x * 0.5, y), size, l);
    }
    c
}
/// The board with the result: how many, large; below it the best so far, and what it says to that; and room for the strip.
/// After a record it has a golden rim.
fn result(big: &str, best: &str, line: &str, gold: bool, u: f32, small: f32) -> Canvas {
    let large = 0.44 * u;
    let lines = text::wrap(line, 8.0, true);
    let wide = lines.iter().map(|l| text::measure(l, small).x).fold(text::measure_rimmed(big, large).x + 0.36 * u, f32::max);
    let rows = lines.len() as f32 + !best.is_empty() as u8 as f32;
    let half = Vec2::new((wide + 0.30 * u).max(1.36 * u) * 0.5, (0.53 * u + (rows * 1.20 + STRIP) * small) * 0.5).round();
    let pad = pad(u);
    let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (2.0 * (half.y + pad)) as usize);
    let mid = half + pad;
    if gold {
        let out = half + 0.045 * u;
        let coat = Coat { top: 0xFFE27A, low: 0xF0A92C, rim: ink(0x9A5A10, 1.0), wide: (0.012 * u).max(1.0), soft: 0.05 * u, shade: 0.30 };
        c.thing(mid, out, &coat, 1.0, |p| (round_box(p, out, 0.19 * u), 0.0));
    }
    plank(&mut c, mid, half, 0.15 * u, 0.012 * u, false);
    for x in [-1.0, 1.0] {
        nail(&mut c, mid + Vec2::new(x * (half.x - 0.12 * u), -half.y + 0.12 * u), 0.028 * u);
    }
    let mut y = mid.y - half.y + 0.285 * u;
    text::write_rimmed(&mut c, Vec2::new(mid.x, y), large, ink(if gold { GOLD } else { 0xFFFDF4 }, 1.0), ink(BARK, 1.0), big);
    y += 0.245 * u + 0.60 * small;
    for l in [best].into_iter().filter(|b| !b.is_empty()).chain(lines.iter().map(String::as_str)) {
        carve(&mut c, Vec2::new(mid.x - text::measure(l, small).x * 0.5, y), small, l);
        y += 1.20 * small;
    }
    c
}
/// The strip that is stuck to the board: what to do next, in red on white paper.
fn strip(words: &str, small: f32) -> Canvas {
    let wide = text::measure(words, small).x;
    let half = Vec2::new(0.5 * wide + 0.42 * small, 0.72 * small).round();
    let pad = (0.42 * small).ceil();
    let mut c = Canvas::new((2.0 * (half.x + pad)) as usize, (2.0 * (half.y + pad)) as usize);
    let mid = half + pad;
    let coat = Coat { top: 0xFFFEFA, low: 0xFFF3DC, rim: ink(SEAM, 1.0), wide: (0.06 * small).max(1.0), soft: 0.30 * small, shade: 0.30 };
    c.thing(mid, half, &coat, 1.0, |p| (round_box(p, half, 0.14 * small), 0.0));
    text::write(&mut c, mid - Vec2::X * wide * 0.5, small, ink(0x952A10, 1.0), words);
    c
}

/// What lies flat on the ground: shade, dust. It is painted here first, and then laid only where nobody stands on it.
#[derive(Default)]
pub struct Floor(RefCell<Canvas>);

impl Floor {
    /// For `Act::ground`: as `paint` lays it there, but not over whatever of `body` stands on it.
    pub fn lay(&self, c: &mut Canvas, body: &Canvas, cam: &Cam, paint: &dyn Fn(&mut Canvas, &Cam)) {
        // Nothing of it is further up than this.
        let up = (cam.y - 0.62 * cam.unit).floor().max(0.0);
        let (w, h) = (c.w, c.h - (up as usize).min(c.h));
        let mut floor = self.0.borrow_mut();
        floor.clear(w, h);
        let mut low = *cam;
        low.y -= up;
        paint(&mut floor, &low);
        let up = up as usize;
        let px = c.on([0, up, w, up + h]);
        for ((p, q), o) in floor.px.iter().zip(&body.px[up * w..]).zip(&mut px[up * w..]) {
            let left = 255 - q[3] as u32;
            if p[3] == 0 || left == 0 {
                continue;
            }
            let p = p.map(|v| v as u32 * left / 255);
            for i in 0..4 {
                o[i] = (p[i] + (o[i] as u32 * (255 - p[3]) + 127) / 255) as u8;
            }
        }
    }
}

/// How wide something round is there (see `catches`).
pub fn round(v: f32) -> f32 {
    (1.0 - v * v).max(0.0).sqrt()
}
/// Nothing is to be seen here, and yet a press lands on us and not on what lies behind: every pixel that is empty in the rows
/// `half.y` above and below `mid`, and as far to both sides as `half.x` times what `wide` says for each row, -1 at the top to 1
/// (pixels of the picture; the outermost ones stay empty, as everywhere).
pub fn catches(c: &mut Canvas, mid: Vec2, half: Vec2, wide: impl Fn(f32) -> f32) {
    let end = Vec2::new(c.w as f32, c.h as f32) - 1.0;
    // The first pixel whose middle is not before this.
    let next = |v: f32, end: f32| (v - 0.5).ceil().clamp(1.0, end.max(1.0)) as usize;
    let [x0, y0] = [next(mid.x - half.x, end.x), next(mid.y - half.y, end.y)];
    let [x1, y1] = [next(mid.x + half.x, end.x), next(mid.y + half.y, end.y)];
    let w = c.w;
    let px = c.on([x0, y0, x1, y1]);
    for y in y0..y1 {
        let r = half.x * wide((y as f32 + 0.5 - mid.y) / half.y).clamp(0.0, 1.0);
        let (from, to) = (next(mid.x - r, end.x), next(mid.x + r, end.x));
        for p in &mut px[y * w + from..y * w + to] {
            p[3] = p[3].max(1);
        }
    }
}

/// The same for a whole rectangle that stays where it is as long as somebody plays: nobody has to look whether anything has changed
/// there.
pub fn strip_catches(c: &mut Canvas, mid: Vec2, half: Vec2) {
    let end = Vec2::new(c.w as f32, c.h as f32) - 1.0;
    let next = |v: f32, end: f32| (v - 0.5).ceil().clamp(1.0, end.max(1.0)) as usize;
    let ([x0, y0], [x1, y1]) = ([next(mid.x - half.x, end.x), next(mid.y - half.y, end.y)], [next(mid.x + half.x, end.x), next(mid.y + half.y, end.y)]);
    let w = c.w;
    let px = c.named([x0, y0, x1, y1].into_iter().fold(0x5321, |n, v| n << 13 ^ n >> 51 ^ v as u64));
    for row in px[y0 * w..y1 * w].chunks_exact_mut(w) {
        for p in &mut row[x0..x1.max(x0)] {
            *p = if *p == [0; 4] { [0, 0, 0, 1] } else { *p };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Area, Means, Pet, Pointer};
    use crate::util::Now;

    /// How clearly letters stand out from what is around them: 1 not at all, 21 black on white; people who do not see well
    /// need 4.5 (WCAG 2). `other` is the same picture, but for those letters. Half the pixels of small letters are only half a
    /// letter: so it is the darkest and the lightest quarter of them that count.
    fn plain(one: &Canvas, other: &Canvas) -> f32 {
        let light = |p: &[u8; 4]| {
            let part = |v: u8| if v < 11 { v as f32 / 255.0 / 12.92 } else { ((v as f32 / 255.0 + 0.055) / 1.055).powf(2.4) };
            0.2126 * part(p[0]) + 0.7152 * part(p[1]) + 0.0722 * part(p[2]) + 0.05
        };
        let mut all: Vec<f32> = one.px.iter().zip(other.px.iter()).filter(|(a, b)| a != b).map(|(a, _)| light(a)).collect();
        all.sort_by(f32::total_cmp);
        all[all.len() * 7 / 8] / all[all.len() / 8]
    }

    /// Three desktops: a white page full of small black words, dark code with coloured ones, a meadow in full bloom.
    const DESKS: [&str; 3] = ["a white page", "dark code", "a meadow"];
    fn desk(which: &str, w: usize, h: usize) -> Canvas {
        let mut c = Canvas::new(w, h);
        let hash = |x: usize, y: usize| (x * 7919 + y * 104_729 + 13) * 2_654_435_761 % 4_294_967_291 >> 7;
        for (i, p) in c.px.iter_mut().enumerate() {
            let (x, y) = (i % w, i / w);
            // (Strokes as wide as those of small letters, in lines.)
            let stroke = y % 24 < 14 && hash(x / 2, y / 2) % 5 < 2;
            let rgb: [u8; 3] = match which {
                "a white page" => if stroke { [0x20; 3] } else { [0xFF; 3] },
                "dark code" => if stroke { [[0x9C, 0xDC, 0xFE], [0xCE, 0x91, 0x78], [0x6A, 0x99, 0x55], [0xD4, 0xD4, 0xD4]][hash(x / 60, y / 24) % 4] } else { [0x1E, 0x1E, 0x1E] },
                _ => [[0xE8, 0x5A, 0x3C], [0xF7, 0xD9, 0x4C], [0x2F, 0x5D, 0x2B], [0xF4, 0xE9, 0xF2], [0x8A, 0x6B, 0xD1], [0x6E, 0x7C, 0xB4]][hash(x / 9, y / 9) % 6],
            };
            *p = [rgb[0], rgb[1], rgb[2], 255];
        }
        c
    }
    /// A picture on a desktop, as people see it.
    fn seen(on: &str, paint: &dyn Fn(&mut Canvas)) -> Canvas {
        let mut c = Canvas::new(520, 440);
        paint(&mut c);
        let mut d = desk(on, c.w, c.h);
        d.lay(&c, 0, 0, 1.0);
        d
    }

    fn stage(u: f32) -> (Hud, Cam) {
        let (mid, half) = (Vec2::new(0.0, 1.13), Vec2::new(2.13, 1.30));
        let mut h = Hud::new(mid, half, 41);
        h.shown = 1.0;
        (h, Cam::new(260.0, 400.0, u, 0.0))
    }
    /// So long that whatever comes or goes has come or gone.
    fn rests(h: &mut Hud) {
        (0..240).for_each(|_| h.step(1.0 / 60.0));
    }

    /// There is no card behind the words any more. So each brings its own ground: whatever lies on the desktop, black on white,
    /// colours on black or a photograph of flowers, all that is to be read stands out from it; at full size, for the small duck,
    /// and as small as a narrow telephone makes it.
    #[test]
    fn what_is_written_can_be_read_on_every_desktop() {
        let none = Canvas::new(520, 440);
        for on in DESKS {
            for u in [100.0, 82.0, 74.0] {
                // (The same letters in another order take up the same room.)
                type Told = (&'static str, [&'static str; 2], fn(&mut Hud, &str));
                let all: [Told; 11] = [
                    ("the count", ["68", "86"], |h, n| h.count(n.parse().unwrap())),
                    ("the count after many good ones", ["68", "86"], |h, n| {
                        h.vigor = 1.0;
                        h.count(n.parse().unwrap());
                    }),
                    ("the count just before the record", ["68", "86"], |h, n| {
                        h.close = 1.0;
                        h.count(n.parse().unwrap());
                    }),
                    ("the count of a record", ["68", "86"], |h, n| {
                        h.gold = true;
                        h.count(n.parse().unwrap());
                    }),
                    ("the word beside the count", ["还差 3", "差还 3"], |h, w| {
                        h.count(38);
                        h.note = w.into();
                    }),
                    ("the word at a record", ["新纪录！", "录纪新！"], |h, w| {
                        (h.gold, h.note) = (true, w.into());
                        h.count(42);
                    }),
                    ("the sign", ["点一下，跳一下", "一点下，一跳下"], |h, w| h.hint = Some(if w.starts_with('点') { "点一下，跳一下" } else { "一点下，一跳下" })),
                    ("how many, on the board", ["68 个！", "86 个！"], |h, w| h.board = Some((w.into(), "有点东西吧。".into()))),
                    ("how many, on the board at a record", ["68 个！", "86 个！"], |h, w| {
                        h.gold = true;
                        h.board = Some((w.into(), "有点东西吧。".into()));
                    }),
                    ("what it says, on the board", ["有点东西吧。", "点有西东吧。"], |h, w| h.board = Some(("23 个！".into(), w.into()))),
                    ("what to do next, stuck to the board", ["点一下再来", "一点下来再"], |h, w| {
                        h.board = Some(("23 个！".into(), "有点东西吧。".into()));
                        h.hint = Some(if w.starts_with('点') { "点一下再来" } else { "一点下来再" });
                    }),
                ];
                for (what, words, tell) in all {
                    let [one, other] = words.map(|w| {
                        let (mut h, cam) = stage(u);
                        tell(&mut h, w);
                        rests(&mut h);
                        seen(on, &|c| {
                            h.over(c, &none, &cam, 2.1);
                            h.sign(c, &cam, Vec2::new(320.0, 330.0), 0.0, 1.0);
                            h.board(c, &cam, &Raised { at: Vec2::new(0.0, 2.2), size: 1.0, ..Raised::default() });
                        })
                    });
                    let k = plain(&one, &other);
                    assert!(k >= 4.5, "{what} on {on}, {u} pixels for a unit: {k:.2}");
                }
                // The key, before it works and after.
                for works in [false, true] {
                    let key = |words: &'static str| {
                        let (mut h, _) = stage(u);
                        h.keys = Some(works);
                        h.hand = Some(h.key());
                        rests(&mut h);
                        seen(on, &|c| h.keycap(c, Vec2::new(260.0, 200.0), u, 1.0, words))
                    };
                    let k = plain(&key("用空格跳"), &key("空用跳格"));
                    assert!(k >= 4.5, "what is on the key ({works}), on {on}, {u} pixels for a unit: {k:.2}");
                }
            }
        }
    }

    /// A pale rim runs all round the letters of the count, and is so wide that nothing of the desktop touches them.
    #[test]
    fn the_rim_of_the_count_keeps_the_desktop_off_its_letters() {
        for u in [100.0, 74.0] {
            for gold in [false, true] {
                let (mut h, cam) = stage(u);
                h.gold = gold;
                h.count(86);
                rests(&mut h);
                let mut c = Canvas::new(520, 440);
                h.over(&mut c, &Canvas::new(520, 440), &cam, 2.1);
                let is = |x: i32, y: i32| c.px[y as usize * c.w + x as usize];
                // (Where the letters are: dark, or of gold; the rim is neither.)
                let letter = |p: [u8; 4]| p[3] == 255 && if gold { p[2] < 0x50 && p[0] > 0xF0 } else { p[0] < 0x70 };
                let r = (0.09 * SIZE * u) as i32;
                let mut looked = 0;
                for y in r..c.h as i32 - r {
                    for x in r..c.w as i32 - r {
                        if letter(is(x, y)) {
                            looked += 1;
                            for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
                                assert!(is(x + dx, y + dy)[3] >= 250, "gold {gold}, {u} pixels for a unit: at {x}, {y} the desktop is {r} pixels from a letter");
                            }
                        }
                    }
                }
                assert!(looked > 200, "{looked}");
            }
        }
    }

    /// The count comes out of the duck's head and stands over it: never before its face, nor before anything else that somebody
    /// stands there with.
    #[test]
    fn the_count_hangs_behind_the_duck() {
        let (mut h, cam) = stage(100.0);
        let mut duck = Canvas::new(520, 440);
        for y in 190..400 {
            duck.px[y * 520 + 180..y * 520 + 340].fill([240, 230, 210, 255]);
        }
        h.head = Vec2::new(0.0, 2.05);
        h.rest = Vec2::new(0.0, 2.35);
        for n in [1, 2, 38, 100] {
            h.count(n);
            for i in 0..40 {
                h.step(1.0 / 60.0);
                let [mut c, mut alone] = [0, 1].map(|_| Canvas::new(520, 440));
                h.over(&mut c, &duck, &cam, 2.1);
                h.over(&mut alone, &Canvas::new(520, 440), &cam, 2.1);
                assert!(c.px.iter().zip(duck.px.iter()).all(|(c, d)| d[3] == 0 || c[3] == 0), "{n}, picture {i}: it lies on the duck");
                // A tenth of a second (and what the last one needs to be gone), and it is out: all of it can be seen.
                let [some, all] = [&c, &alone].map(|c| c.px.iter().filter(|p| p[3] > 200).count());
                assert!(i <= 13 || all > 700 && some * 100 > 94 * all, "{n}, picture {i}: one sees {some} of its {all} pixels");
            }
        }
    }

    /// The next one does not come before the last one is gone, and that is in no time: nobody has to ask which of two is right, nor
    /// to read 5 and 6 as fifty-six. Neither when somebody is quicker than that, nor when it counts three, two, one meanwhile.
    #[test]
    fn there_is_only_one_count() {
        let (mut h, _) = stage(100.0);
        h.count(7);
        rests(&mut h);
        let mut n = 7;
        for (i, wait) in [30, 2, 1, 9, 5, 3, 40].into_iter().cycle().take(60).enumerate() {
            if i % 9 == 8 { h.call("3", 0.2) } else { h.count({ n += 1; n }) }
            for k in 0..wait {
                assert!(h.out.is_none() || h.stands(100.0, 2.1).is_none(), "{n}, picture {k}: two at once");
                h.step(1.0 / 60.0);
            }
        }
        rests(&mut h);
        h.count(8);
        assert!(h.out.as_ref().is_some_and(|o| o.0 == n.to_string()));
        (0..6).for_each(|_| h.step(1.0 / 60.0));
        assert!(h.out.is_none() && h.stands(100.0, 2.1).is_some_and(|s| s.words == "8"));
        h.count(0);
        (0..6).for_each(|_| h.step(1.0 / 60.0));
        let mut c = Canvas::new(520, 440);
        h.over(&mut c, &Canvas::new(520, 440), &Cam::new(260.0, 400.0, 100.0, 0.0), 2.1);
        assert!(c.px.iter().all(|p| p[3] == 0), "nothing has been counted, and yet something stands there");
    }

    /// When the board is up it tells the count, and nothing else does: of the word that stood beside the count nothing is left
    /// either. It sinks with all that is written on it when it goes.
    #[test]
    fn the_board_tells_the_count() {
        let (mut h, cam) = stage(60.0);
        let up = Raised { at: Vec2::new(0.0, 2.2), size: 1.0, ..Raised::default() };
        let paint = |h: &mut Hud, n: u32, board: bool| {
            h.count = n;
            let mut c = Canvas::new(520, 440);
            h.over(&mut c, &Canvas::new(520, 440), &cam, 2.1);
            if board {
                h.board(&mut c, &cam, &up);
            }
            c.px.to_vec()
        };
        h.count(128);
        h.note = "还差 2".into();
        rests(&mut h);
        h.board = Some(("128 个！".into(), "有点东西吧。".into()));
        // The count goes first, and then the board comes.
        for i in 0..30 {
            h.step(1.0 / 60.0);
            let counts = h.out.is_some() || h.stands(60.0, 2.1).is_some();
            assert!(!counts || h.held.there == 0.0, "picture {i}: it stands there twice");
        }
        assert!(h.held.there == 1.0 && h.spots(60.0, 2.1).iter().all(Option::is_none));
        rests(&mut h);
        let beside = paint(&mut h, 0, true);
        h.note.clear();
        assert!(beside == paint(&mut h, 0, true), "a piece of the word beside the count is left");
        // What to do next is stuck to its lower corner, and hides nothing of what stands there.
        h.hint = Some("点一下再来");
        rests(&mut h);
        let (with, foot) = (paint(&mut h, 0, true), 400 - (2.2 * 60.0) as usize);
        let other: Vec<usize> = with.iter().zip(&beside).enumerate().filter(|(_, (a, b))| a != b).map(|(i, _)| i / 520).collect();
        // (Letters end 14 pixels over that edge, and its soft shade is three pixels wide.)
        assert!(other.len() > 600 && other[0] + 17 > foot, "it begins {} pixels over the lower edge", foot - other[0]);
        let high = |px: &[[u8; 4]]| px.iter().position(|p| p[3] > 200).map(|i| i / 520);
        let (full, mut last) = (paint(&mut h, 0, true), 0);
        h.board = None;
        for _ in 0..8 {
            h.step(1.0 / 60.0);
            let Some(top) = high(&paint(&mut h, 0, true)) else { continue };
            assert!(top >= last && top >= high(&full).unwrap(), "it does not sink");
            last = top;
        }
        assert!(last > high(&full).unwrap() + 20, "it is gone from one picture to the next");
        rests(&mut h);
        assert!(high(&paint(&mut h, 0, true)).is_none());
    }

    /// Two chicks hold the board up between them, by a stick each. When it goes both sticks go down with it, picture by picture, though
    /// nobody has them in his wing any more: they are not gone at once, for one in the middle.
    #[test]
    fn its_two_sticks_go_down_with_the_board() {
        let (mut h, cam) = stage(60.0);
        let up = Raised { at: Vec2::new(0.0, 2.2), size: 1.0, hands: Some([Vec2::new(-1.5, 1.2), Vec2::new(1.5, 1.2)]), ..Raised::default() };
        h.board = Some(("5 个！".into(), "热身而已。".into()));
        rests(&mut h);
        // So far out something of it is seen, and so far above the ground (duck units): there the sticks end, and the board is not so wide.
        let ends = |h: &Hud| {
            let mut c = Canvas::new(520, 440);
            h.board(&mut c, &cam, &up);
            let seen = c.px.iter().enumerate().filter(|(_, p)| p[3] > 200).map(|(i, _)| Vec2::new(((i % 520) as f32 + 0.5 - cam.x).abs(), cam.y - (i / 520) as f32) / cam.unit);
            seen.fold(Vec2::new(0.0, 9.0), |a, p| Vec2::new(a.x.max(p.x), a.y.min(p.y)))
        };
        let mut all = vec![ends(&h)];
        h.board = None;
        for _ in 0..9 {
            h.step(1.0 / 60.0);
            all.push(ends(&h));
        }
        // (Nearer than 0.8 all of it is behind the duck.)
        let most = all.windows(2).filter(|w| w[0].x > 0.8).map(|w| w[0].x - w[1].x).fold(0.0, f32::max);
        assert!(all[0].x > 1.45 && all[9].x < 0.8 && most < 0.2, "from picture to picture it reaches so far out, and up: {all:.2?}");
        // The next round may have begun, and the duck is in the air: nothing sticks out below its belly.
        assert!(all.iter().all(|p| p.y > 0.7), "from picture to picture it reaches so far out, and up: {all:.2?}");
    }

    /// The slip of paper beside the count goes as the count does: pressed flat where it was, within a few pictures, whatever has sent it
    /// away. It is not gone from one picture to the next.
    #[test]
    fn the_slip_goes_flat_as_the_count_does() {
        type Goes = (&'static str, fn(&mut Hud));
        let all: [Goes; 4] = [
            ("there is no more to say", |h| h.note.clear()),
            ("the count goes", |h| h.count(0)),
            ("the next one comes", |h| {
                h.note.clear();
                h.count(39);
            }),
            ("the board comes", |h| h.board = Some(("38 个！".into(), "有点东西吧。".into()))),
        ];
        for (what, goes) in all {
            for side in [-1.0, 1.0] {
                let (mut h, cam) = stage(100.0);
                h.outer = side;
                h.count(38);
                h.note = "还差 3".into();
                rests(&mut h);
                // So many rows of its paper are seen: further out than any count reaches.
                let high = |h: &Hud| {
                    let mut c = Canvas::new(520, 440);
                    h.over(&mut c, &Canvas::new(520, 440), &cam, 2.1);
                    let paper = |x: usize, y: usize| (0.6..1.1).contains(&((x as f32 - cam.x) * side / cam.unit)) && c.px[y * 520 + x][3] > 200;
                    (0..440).filter(|y| (0..520).any(|x| paper(x, *y))).count()
                };
                let mut all = vec![high(&h)];
                goes(&mut h);
                for _ in 0..6 {
                    h.step(1.0 / 60.0);
                    all.push(high(&h));
                }
                let most = all.windows(2).map(|w| w[0].saturating_sub(w[1])).max().unwrap();
                assert!(all[0] > 25 && all[6] == 0 && most * 2 < all[0], "{what}, side {side}: so many rows of it are there: {all:?}");
            }
        }
    }

    /// As long as somebody holds the sign still its letters are as dark as they were painted, pixel for pixel. (Laid between the pixels
    /// thin strokes turn pale.)
    #[test]
    fn the_sign_is_as_dark_as_it_was_painted() {
        for wide in [1600.0, 390.0] {
            let (mut p, mut go) = amid("rope", "", 2.5, wide);
            let (u, words) = (p.unit(), p.written()[0].to_string());
            let dark = |p: &[u8; 4]| p[3] == 255 && [0x55, 0x30, 0x0F].iter().zip(p).all(|(a, b)| b.abs_diff(*a) < 4);
            let painted = plate(&words, u, letters(u, SMALL, 0.0), false).px.iter().filter(|p| dark(p)).count();
            for i in 0..90 {
                go(&mut p);
                let spot = p.spot;
                let f = p.frame();
                // (Up there, on the right, there is nothing else.)
                let on = |i: usize| (i % f.body.w) as f32 + f.x as f32 > spot.x + 0.6 * u && (i / f.body.w) as f32 + (f.y as f32) < spot.y - 0.9 * u;
                let seen = f.body.px.iter().enumerate().filter(|(i, p)| dark(p) && on(*i)).count();
                assert!(painted > 60 && seen >= painted, "{wide} wide, {words}, picture {i}: {seen} dark pixels, and {painted} were painted");
            }
        }
    }

    /// Something else is wanted of the duck: the sign that is up stays as it is for whoever takes it along, and one that has hardly come up
    /// goes back.
    #[test]
    fn only_a_sign_that_is_up_is_taken_along() {
        for (pictures, stays) in [(3, false), (30, true)] {
            let (mut h, _) = stage(60.0);
            h.hint = Some("点一下，跳一下");
            (0..pictures).for_each(|_| h.step(1.0 / 60.0));
            let was = h.signs();
            h.packs();
            h.step(1.0 / 60.0);
            assert!(was > 0.0 && (h.signs() >= was) == stays, "after {pictures} pictures: {was}, and then {}", h.signs());
        }
    }

    /// What was written on wood and paper is not kept when the game is over: nobody will ask for it again.
    #[test]
    fn nothing_of_it_is_kept_when_all_is_over() {
        for (name, with, secs) in [("rope", "end:fly", 3.5), ("catch", "itself", 47.0)] {
            let (mut p, mut go) = amid(name, with, secs, 1600.0);
            p.frame();
            assert!(crate::paper::keeps() > 0, "{name}: nothing was written");
            p.play(crate::acts::by_name("idle", "").unwrap(), 0.3);
            for _ in 0..60 {
                go(&mut p);
                p.frame();
            }
            assert_eq!(crate::paper::keeps(), 0, "{name}");
        }
    }

    /// Chip and key keep out of sight until a hand comes near. Then they are there, solid, and never a pale shadow of themselves; and
    /// close by the chip is somewhat larger. For fingers, which do not hover, the chip is always there, and there is no key. When
    /// nothing is left to be pressed both are gone.
    #[test]
    fn the_chip_and_the_key_show_when_a_hand_comes_near() {
        let look = |hand: Option<Vec2>, fingers: bool, keys: Option<bool>, closed: bool| {
            let (mut h, cam) = stage(100.0);
            (h.hand, h.fingers, h.keys) = (hand, fingers, keys);
            rests(&mut h);
            h.closed = closed;
            let mut last = (0, 0, 0);
            for _ in 0..60 {
                h.step(1.0 / 60.0);
                let mut c = Canvas::new(520, 440);
                h.front(&mut c, &cam);
                let at = |p: Vec2| c.px[(cam.y - p.y * 100.0) as usize * 520 + (cam.x + p.x * 100.0) as usize][3];
                last = (at(h.cross()), at(h.key()), c.px.iter().enumerate().filter(|(i, p)| p[3] == 255 && i % 520 > 435).count());
                assert!([last.0, last.1].iter().all(|a| [0, 255].contains(a)), "{last:?}");
            }
            last
        };
        let far = look(Some(Vec2::new(-6.0, 1.0)), false, Some(false), false);
        let around = look(Some(Vec2::new(-1.2, 0.8)), false, Some(false), false);
        let near = look(Some(Vec2::new(1.6, 1.9)), false, Some(false), false);
        assert_eq!(far, (0, 0, 0));
        assert_eq!((around.0, around.1, near.0, near.1), (255, 255, 255, 255));
        assert!(around.2 > 400 && near.2 > around.2 * 5 / 4, "the chip is {} pixels large, and {} close by", around.2, near.2);
        assert!(matches!(look(None, true, None, false), (255, 0, _)));
        // With the space bar the hand may be anywhere; but how to give that back can still be seen.
        assert_eq!(look(None, false, Some(true), false).1, 255);
        for (hand, fingers, keys) in [(Some(Vec2::new(1.9, 2.2)), false, Some(false)), (None, true, None), (None, false, Some(true))] {
            assert_eq!(look(hand, fingers, keys, true), (0, 0, 0));
        }
    }

    /// The nearer the record, the less can the count keep still; as many as the record is as near as it gets, and never something to
    /// be sad about. With the next one it is golden.
    #[test]
    fn the_count_knows_how_near_the_record_is() {
        let (mut h, _) = stage(100.0);
        let mut last = 0.0;
        for n in 0..14 {
            h.nears(n, 12, 10);
            assert_eq!(h.gold, n > 12, "{n}");
            assert_eq!(h.close > 0.0, (9..=12).contains(&n), "{n}");
            assert!(h.close > last || !(9..=12).contains(&n), "{n}: {} after {last}", h.close);
            h.count = n;
            assert_eq!(h.dress(), if n > 12 { Dress::Gold } else if n >= 9 { Dress::Close } else { Dress::Plain }, "{n}");
            last = h.close;
        }
        // Fewer than so many were no record.
        h.nears(8, 9, 10);
        assert!(h.close == 0.0 && !h.gold);
        h.nears(10, 9, 10);
        assert!(!h.gold);
    }

    /// Whoever catches presses for the count and for the word beside it knows where they are: all of it, and what lies between it and
    /// the head.
    #[test]
    fn a_press_on_the_count_can_be_caught() {
        for (n, vigor) in [(7, 0.0), (38, 0.0), (40, 1.0), (108, 1.0)] {
            let (mut h, cam) = stage(100.0);
            (h.head, h.rest, h.vigor) = (Vec2::new(0.1, 2.05), Vec2::new(0.1, 2.86), vigor);
            h.count(n);
            h.note = "还差 3".into();
            for i in 0..60 {
                h.step(1.0 / 60.0);
                let mut c = Canvas::new(520, 440);
                h.over(&mut c, &Canvas::new(520, 440), &cam, 2.1);
                let spots = h.spots(100.0, 2.1);
                let (mut all, mut out) = (0, 0);
                for (k, _) in c.px.iter().enumerate().filter(|p| p.1[3] > 200) {
                    let at = Vec2::new((k % 520) as f32 + 0.5 - cam.x, cam.y - (k / 520) as f32 - 0.5) / 100.0;
                    all += 1;
                    out += !spots.iter().flatten().any(|(mid, half)| ((at - *mid).abs() - *half).max_element() < 0.0) as u32;
                }
                // (It may lean as it flies.)
                assert!(all == 0 || out * 100 < if i < 24 { 25 } else { 9 } * all, "{n}, picture {i}: {out} of {all} pixels are not caught");
            }
            let low = h.spots(100.0, 2.1)[1].map(|(mid, half)| mid.y - half.y);
            assert!(low.is_some_and(|y| y < 2.2), "between the count and the head nothing is caught: {low:?}");
        }
    }

    #[test]
    fn a_press_on_the_chip_ends_it_and_one_on_the_key_does_not() {
        let (mut h, cam) = stage(100.0);
        assert!(h.closes(h.cross() + Vec2::new(0.17, -0.17)) && !h.closes(h.mid) && !h.keyed(h.key()));
        h.keys = Some(false);
        assert!(!h.keyed(h.key()), "nobody sees it");
        h.hand = Some(h.cross());
        rests(&mut h);
        assert!(h.keyed(h.key()) && !h.closes(h.key()) && !h.keyed(h.cross()) && !h.keyed(h.mid));
        // Both can be pressed wherever they are seen.
        let mut c = Canvas::new(520, 440);
        h.front(&mut c, &cam);
        let mut on = 0;
        for (i, _) in c.px.iter().enumerate().filter(|p| p.1[3] == 255) {
            let at = Vec2::new((i % 520) as f32 + 0.5 - cam.x, cam.y - (i / 520) as f32 - 0.5) / 100.0;
            assert!(h.closes(at) || h.keyed(at), "{at}");
            on += 1;
        }
        assert!(on > 1500, "{on}");
    }

    /// On a telephone everything is small, and its chip no larger than a crumb. A finger that comes down 20 pixels beside it has hit
    /// it all the same, in both games; anywhere else among them a press is one for the game.
    #[test]
    fn a_finger_finds_the_cross_when_all_is_small() {
        let noon = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let (mut p, mut t, mut bad) = (Pet::new(7, noon), 0.0f64, Vec::new());
        // Presses so many pixels beside the cross, or at a place beside the feet of the duck: is the game over soon after that, and
        // how high has the duck jumped meanwhile?
        let mut press = |name: &str, with: &str, u: f32, by: Vec2, at: Option<Vec2>, between: bool| {
            p.means = Means::Touch;
            p.letters = 0.85;
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 6.6 * u.max(56.0), h: 600.0, scale: u / 100.0 }];
            p.spot = Vec2::new(p.areas[0].w * 0.5, 600.0);
            p.come_home();
            p.home = p.spot;
            p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
            let mut run = |p: &mut Pet, secs: f32| (0..(secs * 60.0) as usize).fold(0.0f32, |high, _| {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, noon.later(t));
                high.max(p.pose().at.y)
            });
            run(&mut p, 3.0);
            let (feet, unit) = (p.spot, p.unit());
            let on = |q: Vec2| feet + Vec2::new(q.x, -q.y) * unit;
            if between {
                // (Fingers have what lies between them only while the rope goes round.)
                p.pointer(Pointer::Down(on(Vec2::Y)));
                p.pointer(Pointer::Up(on(Vec2::Y)));
                run(&mut p, 0.34);
            }
            let at = at.map_or(p.cross().unwrap() + by, on);
            assert!(p.pointer(Pointer::Down(at)), "{name} at {u} pixels: nothing is there to press, {by:.0} beside the cross");
            p.pointer(Pointer::Up(at));
            let high = run(&mut p, 0.6);
            run(&mut p, 3.4);
            (p.stage().is_none(), high)
        };
        for (name, with) in [("rope", "game"), ("catch", "")] {
            for u in [32.5, 40.2, 60.0, 82.0, 100.0] {
                for i in 0..16 {
                    let by = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0) * 19.9;
                    if !press(name, with, u, by, None, false).0 {
                        bad.push(format!("{name} at {u} pixels: {by:.0} beside the cross"));
                    }
                }
                // The duck, a chick, the rope beside its feet, and where between them there is nothing to be seen.
                for (i, at) in [Vec2::new(0.0, 1.0), Vec2::new(-1.62, 0.35), Vec2::new(1.62, 0.35), Vec2::new(0.0, 0.1), Vec2::new(-1.2, 0.05), Vec2::new(1.15, 0.8), Vec2::new(-1.1, 1.3)].into_iter().enumerate() {
                    let (over, high) = press(name, with, u, Vec2::ZERO, Some(at), name == "rope" && i > 3);
                    if over || name == "rope" && high < 0.2 {
                        bad.push(format!("{name} at {u} pixels, a press at {at}: over {over}, it jumps {high:.2} high"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// So many seconds after it was asked to play, on a screen so wide: it and those who play with it; and what makes the clock go on by
    /// 1/60 s.
    fn amid(name: &str, with: &str, secs: f32, wide: f32) -> (Pet, impl FnMut(&mut Pet)) {
        let noon = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let (mut p, mut t) = (Pet::new(7, noon), 0.0);
        (p.memory.born, p.memory.catch_best, p.memory.rope_best) = (1.7e9, 41, 41);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 860.0, scale: (wide / 650.0).min(1.0) }];
        p.spot = Vec2::new(wide * 0.5, 700.0);
        p.come_home();
        p.home = p.spot;
        p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
        let mut go = move |p: &mut Pet| {
            t += 1.0 / 60.0;
            p.tick(1.0 / 60.0, noon.later(t));
        };
        (0..(secs * 60.0) as usize).for_each(|_| go(&mut p));
        (p, go)
    }
    /// How much there is of the yellow of chicks (square duck units; a little of the beak is as yellow), and one spot of it to the left
    /// of the duck, near the ground.
    fn yellow(p: &mut Pet) -> (f32, Vec2) {
        let (u, spot) = (p.unit(), p.spot);
        let f = p.frame();
        let all = f.body.px.iter().enumerate().filter(|(_, q)| q[3] == 255 && q[0] > 235 && (170..232).contains(&q[1]) && q[2] < 120);
        let all: Vec<Vec2> = all.map(|(i, _)| Vec2::new(f.x as f32 + (i % f.body.w) as f32, f.y as f32 + (i / f.body.w) as f32)).collect();
        let left: Vec<Vec2> = all.iter().copied().filter(|q| q.x < spot.x - 0.7 * u && q.y > spot.y - 0.8 * u).collect();
        (all.len() as f32 / (u * u), left.get(left.len() / 2).copied().unwrap_or_default())
    }

    /// The other game is chosen, or the same one again, while those of the last one are still there, with the board or in the middle of
    /// it: they go behind the duck first, picture by picture, and then the next ones come. There are never four chicks, and none of them
    /// is gone at once.
    #[test]
    fn one_game_is_put_away_before_the_next_one_comes() {
        let mut bad = Vec::new();
        for (name, with, secs) in [("rope", "end:fly", 3.0), ("rope", "", 3.0), ("catch", "itself", 47.0), ("catch", "itself", 12.0)] {
            for (next, wide) in [("rope", 1600.0), ("catch", 1600.0), ("rope", 390.0), ("catch", 390.0)] {
                let (mut p, mut go) = amid(name, with, secs, wide);
                let (mut all, mut packs) = (vec![yellow(&mut p).0], 0);
                p.play(crate::acts::by_name(next, "").unwrap(), 0.3);
                for i in 1..=150 {
                    go(&mut p);
                    all.push(yellow(&mut p).0);
                    if p.rolls_up() {
                        packs = i;
                    }
                }
                let least = all.iter().copied().fold(f32::MAX, f32::min);
                let gone = all.iter().position(|w| *w < least + 0.01).unwrap();
                let most = all[..=gone].iter().copied().fold(0.0, f32::max);
                let falls = all[..=gone].windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max);
                // Until all is put away nobody new is there.
                let early = all[gone..=packs.max(gone)].iter().copied().fold(0.0, f32::max);
                let what = format!("{name} {with} for {secs} s, then {next}, {wide} wide: {:.2} yellow, at most {most:.2}, falls by {falls:.2} at once, to {least:.3} after {gone} pictures, is {early:.3} until the {packs}th, and in the end {:.2}", all[0], all[150]);
                println!("{what}");
                // (Those who gather what is left of the snacks have a longer way home, and run.)
                let fast = if name == "rope" { 0.12 } else { 0.22 };
                if all[0] < 0.25 || most > all[0] + 0.1 || falls > fast || early > 0.03 || !(8..24).contains(&gone) || !(12..40).contains(&packs) || all[150] < 0.4 {
                    bad.push(what);
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Fingers close on a chick that just runs off because something else has been chosen, and pull: the duck stays where it is, and so
    /// does its home. The press is ours all the same, and not that of what lies below.
    #[test]
    fn those_who_are_put_away_take_nobody_along() {
        for (name, with, secs) in [("rope", "", 3.0), ("catch", "itself", 12.0)] {
            for next in ["rope", "catch", "feed"] {
                let (mut p, mut go) = amid(name, with, secs, 1600.0);
                p.play(crate::acts::by_name(next, "").unwrap(), 0.3);
                (0..6).for_each(|_| go(&mut p));
                let (home, at) = (p.home, yellow(&mut p).1);
                assert!(p.solid(at) && p.pointer(Pointer::Down(at)), "{name}, then {next}: nothing is there at {at:.0}");
                for i in 1..40 {
                    p.pointer(Pointer::Move(at + 4.0 * i as f32 * Vec2::X));
                    go(&mut p);
                }
                p.pointer(Pointer::Up(at + 160.0 * Vec2::X));
                let far = p.home.distance(home);
                println!("{name}, then {next}: its home is {far:.0} pixels away");
                assert!(far < 1.0 && p.doing() == next, "{name}, then {next}: its home has gone {far:.0} pixels, and it does {}", p.doing());
            }
        }
    }

    /// On a small telephone the words of the page are right above a game, and what the duck says is large there. No picture reaches
    /// further up than the game does.
    #[test]
    fn on_a_small_telephone_it_speaks_below_the_ceiling() {
        let noon = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        for (name, with, top) in [("rope", "game", 3.56f32), ("catch", "", 3.9)] {
            for u in [28.0f32, 32.5, 47.8, 60.0] {
                for seed in 0..6 {
                    let mut p = Pet::new(seed, noon);
                    (p.means, p.letters) = (Means::Touch, 0.85);
                    p.areas = vec![Area { x: 0.0, y: 0.0, w: 6.6 * u.max(56.0), h: 600.0, scale: u / 100.0 }];
                    p.spot = Vec2::new(p.areas[0].w * 0.5, 600.0);
                    p.come_home();
                    p.home = p.spot;
                    p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
                    for i in 0..240 {
                        p.tick(1.0 / 60.0, noon.later(i as f64 / 60.0));
                        // (Till then it has not begun, and may say what it always says.)
                        if p.stage().is_none() || i % 4 > 0 {
                            continue;
                        }
                        let (feet, said) = (p.spot.y, p.words().map(str::to_string));
                        let f = p.frame();
                        let high = [f.body, f.air].iter().filter_map(|c| c.px.iter().position(|p| p[3] > 60).map(|i| i / c.w)).min().unwrap_or(0);
                        let up = (feet - (f.y as f32 + high as f32)) / u;
                        assert!(up < top + 2.0 / u, "{name} at {u} pixels, {seed}: after {i} pictures it reaches {up:.2} up, and says {said:?}");
                    }
                }
            }
        }
    }

    /// With a mouse there is a key beside the cross. However small or large all is, a press on the key is for the key, one on the cross
    /// for the cross, and none for both; and where all is small a press near the cross is one on it.
    #[test]
    fn beside_a_small_cross_the_key_keeps_its_presses() {
        for (letters, unit) in [(0.0, 74.0), (0.0, 100.0), (0.0, 134.0), (0.85, 100.0), (1.7, 200.0), (0.85, 60.0), (0.85, 40.0), (0.85, 27.0)] {
            let (mut h, _) = stage(100.0);
            h.touch(letters, unit);
            (h.keys, h.hand) = (Some(false), Some(h.key()));
            rests(&mut h);
            let (mut keys, mut chips) = (0, 0);
            for i in 0..120 * 60 {
                let at = h.mid + h.half + Vec2::new(0.4 - (i % 120) as f32 * 0.04, 0.4 - (i / 120) as f32 * 0.04);
                let (closes, keyed) = (h.closes(at), h.keyed(at));
                assert!(!(closes && keyed), "{unit} pixels: {at} is for both");
                let on = ((at - h.key()).abs() - h.cap).max_element() < 0.0;
                assert!(keyed || !on, "{unit} pixels: {at} is on the key");
                assert!(closes || keyed || at.distance(h.cross()) > h.rim().max(h.finger), "{unit} pixels: {at} is on the cross");
                (keys, chips) = (keys + keyed as u32, chips + closes as u32);
            }
            assert!(keys > 100 && chips > 100, "{unit} pixels: {keys} and {chips}");
        }
    }

    /// An answer to something else that people wait for comes on the sign, for as long as it takes to read it. Then that says again
    /// what to do. While the board is up, or nobody is there, somebody else has to tell it.
    #[test]
    fn an_answer_stands_on_the_sign_for_a_while() {
        let (mut h, _) = stage(100.0);
        h.hint = Some("点一下，跳一下");
        rests(&mut h);
        assert_eq!(h.written(), ["点一下，跳一下", "", ""]);
        assert!(h.tell("拍好了，在下载里"));
        let read = (0..600).filter(|_| {
            h.step(1.0 / 60.0);
            h.written() == ["", "", "拍好了，在下载里"]
        });
        let read = read.count();
        assert!((150..200).contains(&read), "it can be read for {read} pictures");
        assert_eq!(h.written(), ["点一下，跳一下", "", ""]);
        h.board = Some(("5 个！".into(), "热身而已。".into()));
        assert!(!h.tell("拍好了，在下载里"));
        h.board = None;
        h.shown = 0.4;
        assert!(!h.tell("拍好了，在下载里"));
    }

    /// Where a press is only kept from what lies behind there is nothing to be seen: no colour, and the least there is of anything.
    #[test]
    fn what_catches_a_press_cannot_be_seen() {
        let mut c = Canvas::new(100, 80);
        c.px[40 * 100 + 50] = [90, 80, 70, 255];
        catches(&mut c, Vec2::new(25.0, 105.0), Vec2::new(45.0, 95.0), |v| if v * 95.0 + 105.0 > 20.0 { 1.0 } else { 0.0 });
        for (i, p) in c.px.iter().enumerate() {
            let (x, y) = (i % 100, i / 100);
            let inside = (1..70).contains(&x) && (20..79).contains(&y);
            let want = if (x, y) == (50, 40) { [90, 80, 70, 255] } else { [0, 0, 0, inside as u8] };
            assert_eq!(*p, want, "{x}, {y}");
        }
    }

    /// Dust and shade lie on the ground: not on whoever stands there.
    #[test]
    fn what_lies_on_the_ground_does_not_lie_on_anybody() {
        let cam = Cam::new(100.0, 150.0, 60.0, 0.21);
        let (mut c, mut body) = (Canvas::new(200, 200), Canvas::new(200, 200));
        for y in 120..160 {
            body.px[y * 200 + 80..y * 200 + 120].fill([200, 200, 200, 255]);
        }
        Floor::default().lay(&mut c, &body, &cam, &|c, cam| c.wash(Vec2::new(cam.x, cam.y), 60.0, |_| (0x402010, 0.4)));
        let on = |x: usize, y: usize| c.px[y * 200 + x][3];
        assert!(on(60, 150) > 90 && on(140, 150) > 90 && on(100, 165) > 90);
        assert!(body.px.iter().zip(c.px.iter()).all(|(b, c)| b[3] == 0 || c[3] == 0));
    }
}
