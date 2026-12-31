//! What it says, in a bubble by its head. Some words can be answered: a small button says it for you.
//!
//! The bubble is painted once, when words come, with crisp letters. While it pops up and shrinks away that picture is
//! stretched; at rest it is laid down as it is, on whole pixels. The letters do not just stand there: they hop in one
//! after the other, as one hears somebody talk, with a little breath after every mark.
//!
//! Who gives way to whom. What a game has to tell (its board, its count, its buttons) stays where it is. The bubble keeps
//! clear of that and of the edges of the screen: it hangs above the head, or beside it, or before the belly, and its tail
//! always points at the head. (With a face drawn on it the belly has something to say, too: then the bubble hangs beside
//! that, or on a narrow screen over the wing there, or before the feet, or over its back when it lies on that, and points there.) Hearts keep clear of both: they rise on both sides of a bubble, and end below a board or
//! the upper edge of the screen, beside its cheeks and not before its face. Acts need not care: a picture is drawn from
//! the bottom to the top (see `Pet::frame`), and whoever comes later looks up what is `TAKEN`.
use crate::brain::Wish;
use crate::canvas::{capsule, drop, ink, melt, round_box, tone, Canvas, Coat, SHADE};
use crate::pet::Area;
use crate::rig::Cam;
use crate::text::{self, tint};
use crate::util::{glide, smooth};
use glam::{Mat2, Vec2, Vec3};
use std::cell::RefCell;

/// Seconds it takes to pop up (then it swings no more), and to shrink away.
const POP: f32 = 0.50;
const GO: f32 = 0.22;
/// Other words come, or it has to go to another side of the head: so long what was there before is still seen behind it.
const OUT: f32 = 0.12;
/// Something turns up beside it that must not be covered: it does not jump out of its way, it slides, and takes so long for that.
const SLIDE: f32 = 0.22;
/// Somebody draws where it hangs: so long it takes until nothing of it is seen, and until it is there again.
const CLEARS: f32 = 0.12;
const COMES: f32 = 0.18;
/// The letters: when the first one comes, how long after it the next (or less, for all of them have to be there within
/// `TALK`), and how long one of them hops. Reading is slower than that: nobody has to wait.
const FIRST: f32 = 0.10;
const NEXT: f32 = 0.045;
const TALK: f32 = 0.62;
const HOP: f32 = 0.20;
/// So long stands what people wait for, whatever comes (see `Bubble::insist`).
const READ: f32 = 2.2;
/// By this part of its time, a little less than half of it, people have read what it says.
const KNOWN: f32 = 0.48;
/// So far above what an act calls the top of its head (`Act::crown`) the curl ends when it stands there and breathes.
const CURL: f32 = 0.07;
/// Between the tip of its tail and the curl, in 1/96 inch like all sizes here; and how far the tail sticks out. Above the head
/// a button hangs down beside it: there the tail is longer, for not even that may cover the curl.
const GAP: f32 = 3.0;
const TAIL: f32 = 9.0;
const LONG: f32 = 15.0;
/// Size of the letters, and from line to line.
const LETTER: f32 = 15.0;
const LINE: f32 = 20.0;
/// The shade: how far it falls, and how far it reaches.
const DROP: f32 = 2.0;
const SOFT: f32 = 5.0;
/// The button: height, size of its letters.
const BUTTON: f32 = 23.0;
const SMALL: f32 = 13.0;

/// What a bubble beside something takes up from there besides its letters: its tail, its paper around them, its shade.
const EDGES: f32 = GAP + TAIL + 30.0 + SOFT + 3.0;

const PAPER: [u32; 2] = [0xFFFEFA, 0xFFF5DF];
const EDGE: u32 = 0xE9CFA0;
const WORDS: u32 = 0x5A3E2B;
/// The button: from the apricot of its feathers to the orange of its beak.
const RIPE: [u32; 2] = [0xFFDDB2, 0xFFB468];

/// A piece of the picture, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub lo: Vec2,
    pub hi: Vec2,
}

impl Rect {
    pub fn around(mid: Vec2, half: Vec2) -> Self {
        Rect { lo: mid - half, hi: mid + half }
    }
    pub(crate) fn holds(self, p: Vec2) -> bool {
        p.cmpge(self.lo).all() && p.cmple(self.hi).all()
    }
    /// So many pixels lie in both.
    fn shared(self, o: Rect) -> f32 {
        (self.hi.min(o.hi) - self.lo.max(o.lo)).max(Vec2::ZERO).element_product()
    }
}

/// What is spoken for.
#[derive(Default)]
struct Taken {
    /// Words that must be read, in the picture that is being drawn, and how much of them is there (see `reserve`). The
    /// bubble comes last, and wipes this away.
    boards: Vec<(Rect, f32)>,
    /// The picture before this one: how big it was (that of somebody else is no business of ours), and what was there.
    last: Option<([usize; 2], Around)>,
}

thread_local! {
    static TAKEN: RefCell<Taken> = const { RefCell::new(Taken { boards: Vec::new(), last: None }) };
}

/// Something is written here that must not be covered. For whoever draws it, every time it is drawn. Letters and signs
/// (paper.rs) do this themselves, and so does `Hud` for all it shows.
pub fn keep_clear(r: Rect) {
    reserve(r, 1.0);
}
/// Something is being hung up here (`there`: 0 to 1), or may be at any time (0). Then the bubble does not settle here, or it
/// would have to jump aside soon; but somebody who jumps up here may speak here, and hearts may fly through.
pub(crate) fn reserve(r: Rect, there: f32) {
    TAKEN.with_borrow_mut(|t| {
        // Nobody has drawn a bubble for long: these are old.
        if t.boards.len() > 15 {
            t.boards.clear();
        }
        t.boards.push((r, there));
    });
}

/// What hearts have to know.
#[derive(Clone)]
pub(crate) struct Around {
    pub boards: Vec<Rect>,
    /// The bubble, unless it is just going.
    pub bubble: Option<Rect>,
    /// Which part of the picture is on the screen.
    pub seen: Rect,
    /// How far from the left its head is.
    pub head: f32,
}

impl Around {
    /// All that is to be read.
    pub fn solid(&self) -> impl Iterator<Item = &Rect> {
        self.boards.iter().chain(&self.bubble)
    }
    /// Something that takes up `near` on every side can go from `a` to `b`: nothing that is to be read is there.
    pub fn free(&self, a: Vec2, b: Vec2, near: f32) -> bool {
        let way = Rect { lo: a.min(b) - near, hi: a.max(b) + near };
        let on = way.lo.cmpge(self.seen.lo).all() && way.hi.x <= self.seen.hi.x;
        on && self.solid().all(|r| way.shared(*r) == 0.0)
    }
    /// Something that takes up `near` on every side sways or is pushed from `a` to `b`. It does not get behind what is to
    /// be read that way, nor out to the edges, where it would fade: it slides along them.
    pub fn slide(&self, a: Vec2, mut b: Vec2, near: f32) -> Vec2 {
        for r in self.solid() {
            let (lo, hi) = (r.lo - near, r.hi + near);
            if b.cmpgt(lo).all() && b.cmplt(hi).all() {
                // Back to the side that it came from.
                if a.x <= lo.x || a.x >= hi.x {
                    b.x = if a.x <= lo.x { lo.x } else { hi.x };
                } else if a.y <= lo.y || a.y >= hi.y {
                    b.y = if a.y <= lo.y { lo.y } else { hi.y };
                }
            }
        }
        let (lo, hi) = (self.seen.lo + 1.6 * near, self.seen.hi - 1.6 * near);
        b.max(lo.min(a)).min(hi.max(a))
    }
}

pub(crate) fn around(c: &Canvas) -> Around {
    TAKEN.with_borrow(|t| {
        let last = t.last.as_ref().filter(|l| l.0 == [c.w, c.h]).map(|l| l.1.clone());
        // What is only reserved is not there yet: hearts fly through.
        let boards = t.boards.iter().filter(|b| b.1 > 0.0).map(|b| b.0).collect();
        Around { boards, ..last.unwrap_or(Around { boards: Vec::new(), bubble: None, seen: whole(c), head: c.w as f32 * 0.5 }) }
    })
}

fn whole(c: &Canvas) -> Rect {
    Rect { lo: Vec2::ZERO, hi: Vec2::new(c.w as f32, c.h as f32) }
}

pub struct Bubble {
    words: String,
    reply: Option<String>,
    /// What the answer sets off, besides being kind.
    then: Option<Wish>,
    /// It has been answered: the button is pressed down until the bubble is gone.
    answered: bool,
    /// All of its letters are there from the beginning.
    whole: bool,
    /// These words can as well be left out (see `or_not`).
    light: bool,
    /// The sky above its head is needed for something else in a moment (see `aside`); and so is that to its right, if they are to be on
    /// its left.
    aside: bool,
    left: bool,
    /// No stage comes: beside its head they may take all the room there is (see `no_sky`).
    roomy: bool,
    /// Its belly says them (see `mutter`), and the bubble hangs there.
    low: Option<Side>,
    /// It hangs close to what is drawn there, over the wing (see `HUG`); and so far from the middle that mouth ends (see `beyond`).
    hugs: bool,
    ends: f32,
    /// How large the duck is just now (`Pose::size`): so far away from its feet its belly is.
    pub(crate) large: f32,
    t: f32,
    len: f32,
    /// Till then nothing takes these words away; and what it was to say meanwhile.
    must: f32,
    next: Option<Next>,
    /// When it popped up: with the words, or when it had to go to another side.
    born: f32,
    /// The heights it floats at, and those of the head (see `Side::float`): pushed away from it at once, it comes back slowly.
    float: Option<[(f32, f32); 3]>,
    /// Those of a head that is drawn, for the next picture (see `head`).
    heads: Option<[f32; 3]>,
    /// Which part of the picture is on the screen: its left, upper and right edge; and its lower one.
    seen: [f32; 3],
    pub(crate) floor: f32,
    /// The picture may still grow by so many pixels upwards, and downwards; and it has to, for the bubble goes further than that.
    pub(crate) spare: [f32; 2],
    pub(crate) short: [bool; 2],
    /// How its words are set, on which side of the head it hangs, and since when it is in somebody's way there. And for a while it was in
    /// nobody's.
    set: Option<(Set, Side, Option<f32>)>,
    good: bool,
    /// The scale of the last picture, and how much of it there was for a duck unit; and as long as it goes along with a duck that gets
    /// smaller or bigger (see `grown`): how much of it there was before that, and whether that was more.
    size: Option<(f32, f32)>,
    before: Option<(f32, bool)>,
    face: Option<Face>,
    /// Where it was drawn last: the tip of its tail in the picture, and how it was stretched.
    place: Option<(Vec2, Mat2)>,
    /// The same for as long as it is there, but from the spot under its feet; and what was there before (see `OUT`).
    last: Option<(Vec2, Mat2)>,
    old: Option<Old>,
    /// Where it was to hang in the last picture, seen from the spot under its feet and from the corner of the screen, and where its head
    /// alone would have had it. And so far it had to slide from where it hung, so long ago.
    hung: Option<[Vec2; 3]>,
    slide: (Vec2, f32),
    /// Somebody draws on its belly, in this step (see `makes_way`): so far it has got out of their way (0 to 1), and so much of it was not to
    /// be seen in the last picture.
    way: bool,
    dims: f32,
    gone: f32,
}

/// Something else has to be read first: this it says after that, with the answer to it, and in the place that was meant for it.
#[derive(Default)]
struct Next {
    words: String,
    reply: Option<(String, Option<Wish>)>,
    light: bool,
    aside: bool,
    left: bool,
    roomy: bool,
    /// This, too, has to be read before anything else comes (see `to_read`).
    reads: bool,
}

/// It does not vanish from one picture to the next because something else is to be said.
struct Old {
    px: Canvas,
    /// The tip of its tail in `px`; from the spot under its feet; how it was stretched, and how opaque it was.
    from: Vec2,
    tip: Vec2,
    by: Mat2,
    a: f32,
    /// Seconds since then.
    t: f32,
}

impl Default for Bubble {
    fn default() -> Self {
        text::warm();
        Bubble {
            words: String::new(), reply: None, then: None, answered: false, whole: false, light: false, aside: false, left: false, roomy: false, low: None, hugs: false, ends: 0.0, large: 1.0, t: 0.0, len: 0.0, must: 0.0, next: None, born: 0.0, float: None,
            heads: None, seen: [0.0, 0.0, f32::MAX], floor: f32::MAX, spare: [0.0; 2], short: [false; 2], set: None, good: false, size: None, before: None, face: None, place: None, last: None, old: None, hung: None, slide: (Vec2::ZERO, SLIDE), way: false, dims: 0.0, gone: 0.0,
        }
    }
}

impl Bubble {
    pub fn say(&mut self, words: &str) {
        if self.t < self.must {
            self.next = Some(Next { words: words.to_string(), ..Next::default() });
            return;
        }
        self.goes();
        self.words = words.to_string();
        (self.reply, self.then) = (None, None);
        (self.answered, self.whole, self.light, self.aside, self.left, self.roomy, self.low, self.hugs, self.ends) = (false, false, false, false, false, false, None, false, 0.0);
        (self.set, self.face, self.float, self.size, self.before) = (None, None, None, None, None);
        (self.t, self.born, self.good) = (0.0, 0.0, false);
        self.len = 1.6 + words.chars().count() as f32 * 0.16;
    }
    /// What is seen of it now makes room for what comes.
    fn goes(&mut self) {
        // (Not what is just making room itself: something else is to be seen there.)
        let stays = self.open() && self.slides() == Vec2::ZERO;
        (self.hung, self.slide) = (None, (Vec2::ZERO, SLIDE));
        let Some((tip, by)) = self.last.take().filter(|_| stays) else { return };
        let a = self.swing().1 * (1.0 - self.gone);
        if let Some(f) = self.face.take() {
            let from = f.mid + f.hang.tip;
            let px = if self.whole { None } else { f.talks(self.t) }.unwrap_or(f.px);
            self.old = Some(Old { px, from, tip, by, a, t: 0.0 });
        }
    }
    /// With a button under it that answers for you, and does `then`.
    pub fn say_and_hear(&mut self, words: &str, reply: &str, then: Option<Wish>) {
        let reply = reply.to_string();
        if self.t < self.must {
            self.next = Some(Next { words: words.to_string(), reply: Some((reply, then)), ..Next::default() });
            return;
        }
        self.say(words);
        (self.reply, self.then) = (Some(reply), then);
        self.len += 3.0;
    }
    /// Its belly says this, and not its beak: beside it on this side (1: the right of the picture, -1: the left), or, where there is
    /// too little room for that, close to what is drawn on it (0.5 and -0.5), or before its feet (0): `beside` finds out. When it lies
    /// on its belly: over its back (`OVER`). Not while something else must still be read.
    pub(crate) fn mutter(&mut self, words: &str, side: f32) {
        if self.t >= self.must {
            self.say(words);
            self.low = Some(if side == OVER { Side::Up } else if side > 0.0 { Side::Right } else if side < 0.0 { Side::Left } else { Side::Down });
            self.hugs = side != 0.0 && side.abs() < 1.0;
        }
    }
    /// The mouth on its belly that says this ends so far from the middle on that side (duck units). Where it hangs close to that there may be
    /// room for all of it beyond that end: then it hangs there, and not over it.
    pub(crate) fn beyond(&mut self, ends: f32) {
        self.ends = ends;
    }
    /// So much room its belly needs on one side to say this there, in 1/96 inch.
    fn broad(words: &str) -> f32 {
        text::measure(words, LETTER).x.min(12.0 * LETTER) + EDGES
    }
    /// The same for what its belly says just now, on the left and on the right; and for what is said beside its head.
    pub(crate) fn sides(&self) -> [f32; 2] {
        let on = |side: Side| match self.open() {
            true if self.low == Some(side) => Bubble::broad(&self.words),
            // (Its cheek is a little further out than its belly.)
            true if self.aside => Bubble::broad(&self.words) + 14.0,
            _ => 0.0,
        };
        [on(Side::Left), on(Side::Right)]
    }
    /// What people wait for, because they have just asked for something: whatever comes, it stands there until it has been read.
    /// What else is to be said meanwhile is said after that.
    pub fn insist(&mut self, words: &str) {
        self.cut();
        self.say(words);
        self.must = READ;
    }
    /// It has no time for that any more: what still had to be read is over, and the next thing is said at once.
    pub(crate) fn cut(&mut self) {
        (self.must, self.next) = (0.0, None);
    }
    /// What is said now is heard now: nothing has to be read first.
    pub(crate) fn free(&self) -> bool {
        self.t >= self.must
    }
    /// For so many seconds it says nothing new: what comes meanwhile is said after that.
    pub(crate) fn wait(&mut self, secs: f32) {
        self.must = self.must.max(self.t + secs);
    }
    /// What its belly says keeps nobody waiting for longer than that.
    pub(crate) fn brief(&mut self, secs: f32) {
        if self.low.is_some() {
            self.must = self.must.min(secs);
        }
    }
    /// Something keeps everything waiting for so long, in this step: what stands there now goes on standing there. (What is leaving already
    /// leaves.)
    pub(crate) fn stands(&mut self, dt: f32) {
        if self.len - self.t > GO {
            self.len += dt;
        }
    }
    /// Somebody draws on its belly, in this step: what hangs before that (on a telephone there is no room beside it) is not to be seen for so
    /// long. It stays where it is, and is there again when they have done.
    pub(crate) fn makes_way(&mut self) {
        self.way = true;
    }
    /// Nothing of it was to be seen for that reason: nobody has read it meanwhile.
    pub(crate) fn hidden(&self) -> bool {
        self.gone > 0.0
    }
    /// Does this hang before its belly?
    fn covers(&self, body: Rect, cam: &Cam) -> bool {
        let (wide, high) = (0.66 * self.large * cam.unit, 0.86 * self.large * cam.unit);
        body.hi.x > cam.x - wide && body.lo.x < cam.x + wide && body.hi.y > cam.y - high && body.lo.y < cam.y
    }
    /// What it has just begun to say is said above its head or beside it, or not at all: before the belly, on a small stage, it
    /// would hide the feet, the rope, and the line on the ground that tells people more than these words.
    pub(crate) fn or_not(&mut self) {
        // (What people wait for may still stand there: that is another matter, here and in the next two.)
        match &mut self.next {
            Some(n) => n.light = true,
            None => self.light = true,
        }
    }
    /// What it has just begun to say hangs beside its head from the beginning, where there is room for that: in a moment a stage unrolls
    /// around it, and what a game shows needs the sky above its head. Else these words would go somewhere else in the middle of a
    /// sentence. `left`: on that side, for on the other one something goes up in a moment, too.
    pub(crate) fn aside(&mut self, left: bool) {
        match &mut self.next {
            Some(n) => (n.aside, n.left) = (true, left),
            None => (self.aside, self.left) = (true, left),
        }
    }
    /// It stands right below the edge of the screen, and there is no sky above its head: what it has just begun to say hangs beside that as
    /// long as it is there, and not before its belly. `left`: rather on that side.
    pub(crate) fn no_sky(&mut self, left: bool) {
        self.aside(left);
        match &mut self.next {
            Some(n) => n.roomy = true,
            None => self.roomy = true,
        }
    }
    /// Its belly is turned away from people: whatever that was saying is over once it has stood there for so long, and what its beak has to say
    /// comes at once.
    pub(crate) fn turned_away(&mut self, secs: f32) {
        if self.low.is_some() && self.len - self.t > GO {
            (self.must, self.len) = (0.0, self.len.min(self.t.max(secs) + GO));
        }
    }
    /// What it has just begun to say can be read at once: there is no time to listen.
    pub fn at_once(&mut self) {
        self.whole = true;
    }
    /// The screen begins and ends here (left, top, right; in pixels of the picture): it does not leave it.
    pub fn within(&mut self, left: f32, top: f32, right: f32) {
        self.seen = [left, top, right];
    }
    /// Its head as it is drawn in the next picture: the curl reaches up to this line of it, the beak down to that. In a hop, or
    /// when somebody pulls, they get further than the top of the head (`top`, see `draw`) tells, and the bubble gives way.
    pub(crate) fn head(&mut self, cam: &Cam, top: f32, curl: f32, beak: f32) {
        let line = |side: Side| cam.at(side.spot(top)).y;
        self.heads = Some([top + (line(Side::Up) - curl).max(0.0) / cam.unit, top, top - (beak - line(Side::Down)).max(0.0) / cam.unit]);
    }
    /// The part of the picture that is on the screen. Where that is next to nothing, the whole picture has to do.
    fn on_screen(&self, c: &Canvas, s: f32) -> Rect {
        let ([left, top, right], all) = (self.seen, whole(c));
        // (Only before its feet it gets so far down.)
        let floor = if self.low.is_some() { self.floor } else { f32::MAX };
        let (lo, hi) = (all.lo.max(Vec2::new(left, top)), all.hi.min(Vec2::new(right, floor)));
        let some = (hi - lo).cmpge(Vec2::splat(6.0 * LETTER * s));
        Rect { lo: Vec2::select(some, lo, all.lo), hi: Vec2::select(some, hi, all.hi) }
    }
    pub fn hush(&mut self) {
        self.next = None;
        // (What has not even begun to open does not come at all.)
        let goes = if self.t < 0.035 { 0.0 } else { GO };
        self.len = self.len.min((self.t + goes).max(self.must));
    }
    /// So long what it says must still stand there: people have a second for it, from its last letter on. (Those come one after the other,
    /// with a little breath after every mark.)
    #[optimize(size)]
    pub(crate) fn unread(&self) -> f32 {
        let all: f32 = self.words().unwrap_or("").chars().map(|l| if "，。！？；：…～".contains(l) { 3.0 } else { 1.0 }).sum();
        if all == 0.0 { 0.0 } else { (1.35 + (all - 3.0) * (0.62 / all).min(0.045) - self.t).max(0.0) }
    }
    /// What it has just begun to say stands there until people have read it: what else is to be said meanwhile is said after that.
    pub(crate) fn to_read(&mut self) {
        match &mut self.next {
            Some(n) => n.reads = true,
            None => self.wait(self.unread()),
        }
    }
    /// What is to be said as soon as that has been read.
    pub(crate) fn to_say(&self) -> Option<&str> {
        self.next.as_ref().map(|n| n.words.as_str())
    }
    /// What it says goes as soon as people have read it.
    pub(crate) fn hush_read(&mut self) {
        let left = self.unread();
        if left > 0.0 {
            self.wait(left + GO);
        }
        self.hush();
    }
    fn open(&self) -> bool {
        self.t < self.len
    }
    pub fn words(&self) -> Option<&str> {
        self.open().then_some(&self.words)
    }
    /// They have stood there for so long (seconds).
    pub(crate) fn stood(&self) -> Option<f32> {
        self.open().then_some(self.t)
    }
    /// How much sky it wants above the head, in 1/96 inch: enough for two lines above the curl of a big duck.
    pub fn height(&self) -> f32 {
        if self.open() { 2.0 * LINE + if self.reply.is_some() { 25.0 + LONG } else { 18.0 + TAIL } + GAP + SOFT + 12.0 } else { 0.0 }
    }
    /// The answer that people can still give.
    pub fn reply(&self) -> Option<&str> {
        if self.open() && !self.answered { self.reply.as_deref() } else { None }
    }
    /// What its answer sets off.
    pub fn then(&self) -> Option<Wish> {
        self.then
    }
    /// A press at `p` (pixels of the picture): was it on a bubble that can be answered? Then it is closed.
    /// Every pixel that shows something of the bubble counts, and no other: people press what they see.
    pub fn answered(&mut self, p: Vec2) -> bool {
        let hit = self.reply().is_some() && self.shows(p);
        if hit {
            self.answered = true;
            // Painted anew, with the button pressed; it stays long enough to be seen.
            self.face = None;
            self.len = self.t + GO + 0.14;
        }
        hit
    }
    pub(crate) fn shows(&self, p: Vec2) -> bool {
        self.cover(p) > 0
    }
    /// How opaque it is at a pixel of the picture, when it has come.
    fn cover(&self, p: Vec2) -> u8 {
        let (Some(f), Some((tip, by))) = (&self.face, self.place) else { return 0 };
        let q = (by.inverse() * (p - tip) + f.mid + f.hang.tip).floor();
        if q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < f.px.w && (q.y as usize) < f.px.h { f.px.px[q.y as usize * f.px.w + q.x as usize][3] } else { 0 }
    }
    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        self.dims = (self.dims + if std::mem::take(&mut self.way) { dt / CLEARS } else { -dt / COMES }).clamp(0.0, 1.0);
        self.old = self.old.take().map(|o| Old { t: o.t + dt, ..o }).filter(|o| o.t < OUT);
        self.slide.1 += dt;
        if self.t >= self.must {
            self.must = 0.0;
            if let Some(n) = self.next.take() {
                match n.reply {
                    Some((reply, then)) => self.say_and_hear(&n.words, &reply, then),
                    None => self.say(&n.words),
                }
                (self.light, self.aside, self.left, self.roomy) = (n.light, n.aside, n.left, n.roomy);
                if n.reads {
                    self.to_read();
                }
            }
        }
        for ((at, head), out) in self.float.iter_mut().flatten().zip(AWAY) {
            let half = if *head * out > *at * out { 0.02 } else { 0.12 };
            glide(at, *head, half, dt);
        }
    }
    pub fn pace(&self) -> f32 {
        let floats = self.float.zip(self.set.as_ref()).is_some_and(|(f, (_, side, _))| (f[side.float()].0 - f[side.float()].1).abs() > 0.004);
        let still = self.t > self.born + POP && self.t > FIRST + TALK + HOP && self.len - self.t > GO + 0.05 && !floats && self.old.is_none() && self.slides() == Vec2::ZERO && self.dims.fract() == 0.0;
        if self.open() && !still { 60.0 } else { 0.0 }
    }
    /// So far it still is from where it is to hang.
    fn slides(&self) -> Vec2 {
        self.slide.0 * smooth(SLIDE, 0.0, self.slide.1)
    }
    /// Its head takes it along at once, wherever that goes. But when it goes further in one picture than its head does, something new is
    /// in its way there, or is not any more: from here it slides.
    fn makes_room(&mut self, hang: &Hang, feet: Vec2, s: f32) -> Vec2 {
        let now = [hang.mid - feet, hang.mid - Vec2::new(self.seen[0], self.seen[1]), hang.best - feet];
        if let Some(was) = self.hung.replace(now) {
            // (A stage may stay where it is while the duck runs, or go along with it.)
            let [by, over, head] = [0, 1, 2].map(|i| now[i] - was[i]);
            if by.length().min(over.length()) > head.length() + 3.0 * s {
                self.slide = (self.slides() - (by - head), 0.0);
            }
        }
        self.slides()
    }
    /// How it is stretched now, and how opaque it is.
    fn swing(&self) -> (Mat2, f32) {
        let goes = self.len - GO;
        if self.t > goes {
            // A last little breath, then it shrinks towards the beak it came from. (Cut short while it still opens, it gets no larger.)
            let (by, a) = if self.born < goes { self.opens(goes - self.born) } else { (Mat2::IDENTITY, 1.0) };
            let k = (self.t - goes) / GO;
            let s = 1.0 + 0.05 * (k * 4.0).min(1.0) - 0.5 * smooth(0.25, 1.0, k);
            return (by * s, a * (1.0 - smooth(0.35, 1.0, k)));
        }
        self.opens(self.t - self.born)
    }
    /// The same, `t` seconds after it popped up.
    fn opens(&self, t: f32) -> (Mat2, f32) {
        // (In a hurry it hangs still sooner: then its letters are sharp.)
        let pop = if self.whole { 0.6 * POP } else { POP };
        if t >= pop {
            return (Mat2::IDENTITY, 1.0);
        }
        // Out it jumps, too far, and back: like something soft it is first long, then wide, and it nods.
        let calm = smooth(pop, pop - 0.12, t);
        let ring = |t: f32| (-11.5 * t.max(0.0)).exp() * calm;
        let jump = |t: f32| 1.0 - ring(t) * (17.0 * t.max(0.0)).cos() * 0.8;
        let nod = ring(t) * (15.0 * t).sin() * 0.10;
        (Mat2::from_angle(nod) * Mat2::from_diagonal(Vec2::new(jump(t - 0.022), jump(t))), smooth(0.0, 0.07, t))
    }

    /// The desktop has got another size in the middle of a sentence, for a game, say. Its letters are set for that at once, but the duck
    /// takes a moment to get there: so long the bubble is drawn as much larger (or smaller) as the duck still is, and gets there with it.
    /// So many times as large as its letters are set.
    pub(crate) fn grown(&self, scale: f32, unit: f32) -> f32 {
        let per = scale / unit;
        // (Smaller letters: a smaller duck. By the time of the next picture that can be there already, and then so are they.)
        let before = self.size.filter(|s| s.0 != scale).map(|s| (s.1, s.0 > scale)).or(self.before);
        before.filter(|(b, more)| (b / per - 1.0).abs() > 0.01 && (*b > per) == *more).map_or(1.0, |b| b.0 / per)
    }

    /// `top`: the height of its head on the stage. `scale`: pixels per 1/96 inch, for letters that can be read.
    pub fn draw(&mut self, c: &mut Canvas, cam: &Cam, top: f32, scale: f32) {
        let scale = if self.hugs { SMALLER * scale } else { scale };
        let seen = self.on_screen(c, scale);
        let boards = TAKEN.with_borrow_mut(|t| {
            t.last = Some(([c.w, c.h], Around { boards: Vec::new(), bubble: None, seen, head: cam.x }));
            std::mem::take(&mut t.boards)
        });
        (self.place, self.short) = (None, [false; 2]);
        let (heads, feet) = (self.heads.take().unwrap_or([top; 3]), Vec2::new(cam.x, cam.y));
        if let Some(o) = &self.old {
            let k = smooth(0.0, OUT, o.t);
            c.place(&o.px, o.from, feet + o.tip, o.by * (1.0 - 0.3 * k), o.a * (1.0 - k));
        }
        if !self.open() {
            self.last = None;
            return;
        }
        // (However fast the head comes, it does not get into the tail.)
        let float = self.float.get_or_insert(heads.map(|h| (h, h)));
        for ((f, head), out) in float.iter_mut().zip(heads).zip(AWAY) {
            *f = ((f.0 * out).max(head * out - 0.02) * out, head);
        }
        // Up and down it goes as far as the screen does, not the picture: that can grow.
        let [up, down] = self.spare;
        let floor = if self.low.is_some() { self.floor } else { f32::MAX };
        let seen = Rect { lo: Vec2::new(seen.lo.x, seen.lo.y.min(self.seen[1].max(-up))), hi: Vec2::new(seen.hi.x, (seen.hi.y + down).min(floor.max(seen.hi.y))) };
        let room = Room { low: self.low, hugs: self.hugs, ends: self.ends, large: self.large, ..Room::new(seen, boards, *cam, float.map(|f| f.0), scale) };
        let room = match self.aside {
            true if self.roomy => Room { left: self.left, aside: true, ..room },
            true => Room { left: self.left, ..room.narrow() },
            false => room,
        };
        let Some((set, side)) = self.settle(&room) else { return };
        let mut hang = room.hang(&set, side, Vec2::ZERO);
        let slides = self.makes_room(&hang, feet, scale);
        if slides != Vec2::ZERO {
            hang = room.hang(&set, side, slides);
        }
        let (by, a) = self.swing();
        let (per, k) = (scale / cam.unit, self.grown(scale, cam.unit));
        (self.size, self.before) = (Some((scale, per * k)), (k != 1.0).then_some((per * k, k > 1.0)));
        let mut by = by * k;
        let face = match self.face.take() {
            // Its tail may follow the head by a pixel or two before all is painted anew.
            Some(f) if f.set == set && f.hang.like(&hang) => f,
            _ => Face::paint(set, hang.clone(), self.reply.as_deref(), self.answered, scale),
        };
        let talks = if self.whole { None } else { face.talks(self.t) };
        let px = talks.as_ref().unwrap_or(&face.px);
        let from = face.mid + face.hang.tip;
        // It must not be cut off by the edge of the picture, nor get onto the next screen; and one pixel there stays empty.
        // Where there is too little room even for that, all of it is smaller.
        let size = Vec2::new(px.w as f32, px.h as f32);
        let (low, high) = (seen.lo.ceil() + 1.0, seen.hi.floor() - 1.0);
        let small = ((high - low) / size).min_element().min(1.0);
        let mut tip = (hang.mid + face.hang.tip).min(high - (size - from) * small).max(low + from * small);
        // While it is stretched its tail is where it will be then. Where there is no room for so big a jump it is a smaller one.
        by = by * small;
        let corners = face.parts.iter().flat_map(|r| [r.lo, Vec2::new(r.hi.x, r.lo.y), Vec2::new(r.lo.x, r.hi.y), r.hi]).map(|p| by * (p - face.hang.tip));
        let (a0, a1) = corners.fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(p), b.max(p)));
        let fit = if by == Mat2::IDENTITY { 1.0 } else { ((high - tip) / a1).min((low - tip) / a0).min_element().min(1.0) };
        by = by * fit;
        self.short = [tip.y + a0.y * fit < 0.5, tip.y + a1.y * fit > c.h as f32 - 0.5];
        self.gone = if self.dims > 0.0 && self.covers(Rect::around(tip - face.hang.tip, face.set.half), cam) { self.dims } else { 0.0 };
        let a = a * (1.0 - self.gone);
        if by == Mat2::IDENTITY {
            let corner = (tip - from).round();
            tip = corner + from;
            c.lay(px, corner.x as i32, corner.y as i32, a);
        } else {
            c.place(px, from, tip, by, a);
        }
        let mut body = Rect::around(tip - face.hang.tip, face.set.half);
        body.hi.y += face.set.button.map_or(0.0, |b| b.y);
        if self.len - self.t > GO {
            TAKEN.with_borrow_mut(|t| t.last.as_mut().map(|l| l.1.bubble = Some(body)));
        }
        (self.place, self.last) = (Some((tip, by)), Some((tip - feet, by)));
        self.face = Some(face);
    }

    /// How its words are set, and where it hangs. That is settled when the words come. Only when something has been in
    /// its way for a while, and there is a better place, does it go there: it pops up anew. Not once people have read it: then it is simply
    /// over a little sooner.
    fn settle(&mut self, room: &Room) -> Option<(Set, Side)> {
        let was = self.set.take();
        let mut since = None;
        // Words that have only just come go there at once: nobody has begun to read them.
        let wait = if self.t < 0.45 && self.born == 0.0 { 0.0 } else { 0.25 };
        if let Some((set, side, bad)) = was {
            // On finer pixels than before the same lines take more of them, on coarser ones fewer.
            let set = if set.scale == room.s { set } else { Set::new(set.lines, self.reply.as_deref(), room.s) };
            let Hang { cost, head, .. } = room.hang(&set, side, Vec2::ZERO);
            let much = 900.0 * room.s * room.s;
            // (It leaps up to it, and is down again in a moment.)
            let wait = if cost - head < much { 1.8 * wait } else { wait };
            let known = self.good && self.low.is_none() && self.reply.is_none() && self.t >= self.must.max(KNOWN * self.len);
            if cost < much {
                self.good = true;
                self.set = Some((set, side, None));
            } else if known {
                self.len = self.len.min(self.t + GO);
                self.set = Some((set, side, bad.or(Some(self.t))));
            } else if self.t - bad.unwrap_or(self.t) < wait || self.len - self.t < 0.8 {
                self.set = Some((set, side, bad.or(Some(self.t))));
            } else {
                since = Some((set, side, cost));
            }
        }
        if self.set.is_none() {
            let (set, side, cost) = room.search(&self.words, self.reply.as_deref());
            let never = self.light && side == Side::Down;
            if never {
                // Nobody has seen anything of it yet; else it goes where it is.
                self.len = if since.is_some() { self.len.min(self.t + GO) } else { 0.0 };
            }
            self.set = match since {
                None if never => None,
                Some((old, at, before)) if never || cost > before * 0.6 => Some((old, at, Some(self.t))),
                Some(_) => {
                    self.goes();
                    self.born = self.t;
                    Some((set, side, None))
                }
                None => Some((set, side, None)),
            };
        }
        self.set.as_ref().map(|(set, side, _)| (set.clone(), *side))
    }
}

/// So far from the middle of its head the tail of a bubble beside that ends (duck units).
const CHEEK: f32 = 0.80;
/// How far from the middle of its belly the tail of a bubble beside that ends (duck units), and how high that is.
pub(crate) const LOIN: f32 = 0.74;
const WAIST: f32 = 0.46;
/// The same where the screen is too narrow for that, as on a phone: just beside the mouth that people have drawn. The bubble covers a
/// wing then, and it is smaller; but whoever speaks is to be seen. So many letters are in a line of it at least.
const HUG: f32 = 0.34;
const LIPS: f32 = 0.30;
const SMALLER: f32 = 0.86;
const FEW: f32 = 4.0;
/// Instead of a side: it lies on its belly, and the words come from there all the same. And so high its back is then.
pub(crate) const OVER: f32 = 2.0;
const BACK: f32 = 0.74;

/// So much room (pixels, from the middle of its belly) it takes to say something close to a mouth that ends there, `ends` pixels from the
/// middle, with so many letters in a line. `s`: the scale of its letters.
pub(crate) fn close(ends: f32, letters: f32, s: f32) -> f32 {
    ends + SMALLER * s * (letters * LETTER + EDGES)
}

/// On which side its belly says this (see `Bubble::mutter`): on this one, if there is room for that on the screen, else on the other
/// one; else close to it, where there is more room; else on neither. (±0.5: its mouth is over there just now. Then rather close to it
/// than on the other side.) `letters`: see `Pet::letters`.
pub(crate) fn beside(words: &str, side: f32, area: Area, spot: Vec2, unit: f32, letters: f32) -> f32 {
    if side == OVER {
        return side;
    }
    let s = area.scale.max(letters);
    let free = |d: f32| if d > 0.0 { area.x + area.w - spot.x } else { spot.x - area.x };
    let far = LOIN * unit + Bubble::broad(words) * s;
    let near = close(HUG * unit, (text::measure(words, LETTER).x / LETTER).min(FEW), s);
    if side.abs() == 0.5 && (near..far).contains(&free(side)) {
        return side;
    }
    if let Some(d) = [side, -side].into_iter().find(|d| *d != 0.0 && free(*d) >= far) {
        return d.signum();
    }
    let more = if free(side) >= free(-side) { side } else { -side };
    if more != 0.0 && free(more) >= near { 0.5 * more.signum() } else { 0.0 }
}

/// On which side of the head it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Up,
    Right,
    Left,
    Down,
}

/// Which way leads away from the head, for its three heights.
const AWAY: [f32; 3] = [1.0, 1.0, -1.0];

impl Side {
    /// Which height of the head counts there: the curl for a bubble above it, the beak for one below, and beside it the top.
    fn float(self) -> usize {
        match self {
            Side::Up => 0,
            Side::Right | Side::Left => 1,
            Side::Down => 2,
        }
    }
    /// The way from the head to the bubble.
    fn out(self) -> Vec2 {
        match self {
            Side::Up => -Vec2::Y,
            Side::Right => Vec2::X,
            Side::Left => -Vec2::X,
            Side::Down => Vec2::Y,
        }
    }
    /// What its tail points at, when the top of the head is at this height: the curl, a cheek, the chin.
    fn spot(self, top: f32) -> Vec3 {
        match self {
            Side::Up => Vec3::new(0.0, top + CURL, 0.0),
            Side::Right => Vec3::new(CHEEK, top - 0.86, 0.0),
            Side::Left => Vec3::new(-CHEEK, top - 0.86, 0.0),
            Side::Down => Vec3::new(0.0, top - 1.06, 0.0),
        }
    }
}

/// Its words set in lines, and how big that makes it.
#[derive(Clone, Debug, PartialEq)]
struct Set {
    lines: Vec<String>,
    /// Pixels per 1/96 inch; and then half the size of the bubble, and of its button.
    scale: f32,
    half: Vec2,
    button: Option<Vec2>,
}

impl Set {
    fn new(lines: Vec<String>, reply: Option<&str>, s: f32) -> Self {
        let wide = lines.iter().map(|l| text::measure(l, (LETTER * s).round()).x).fold(0.0, f32::max);
        let button = reply.map(|r| Vec2::new(text::measure(r, (SMALL * s).round()).x + 22.0 * s, BUTTON * s) * 0.5);
        let half = Vec2::new((wide * 0.5 + 15.0 * s).max(button.map_or(22.0 * s, |b| b.x + 24.0 * s)).ceil(), Set::high(lines.len(), reply, s));
        Set { lines, scale: s, half, button }
    }
    /// Half as high as it is with so many lines.
    fn high(lines: usize, reply: Option<&str>, s: f32) -> f32 {
        (((LINE * s).round() * lines as f32 + if reply.is_some() { 25.0 } else { 18.0 } * s) * 0.5).ceil()
    }
}

/// One way to hang it.
#[derive(Clone, Debug)]
struct Hang {
    side: Side,
    /// Its middle in the picture, and where that would be if nothing was in its way.
    mid: Vec2,
    best: Vec2,
    /// Seen from its middle: where its tail grows, and the tip of it.
    root: Vec2,
    tip: Vec2,
    /// The button is on the left: on the right is the tail.
    flip: bool,
    /// How bad that would be, in pixels that are covered or cut off. 0: nobody could wish for more. So much of that is because its head
    /// comes too close.
    cost: f32,
    head: f32,
}

impl Hang {
    fn like(&self, o: &Hang) -> bool {
        self.side == o.side && self.flip == o.flip && (self.tip - o.tip).abs().max_element() < 1.5
    }
}

/// All it has to know about its surroundings.
struct Room {
    /// What can be seen of the picture, without the pixels that its shade needs.
    seen: Rect,
    boards: Vec<(Rect, f32)>,
    cam: Cam,
    /// How high the top of the head is for each side (see `Side::float`).
    tops: [f32; 3],
    s: f32,
    /// It is the belly that speaks, on this side; the bubble is close to what is drawn there, and there that ends; and how large the duck is.
    low: Option<Side>,
    hugs: bool,
    ends: f32,
    large: f32,
    /// The sky above its head is needed for something else; and that to its right, too.
    aside: bool,
    left: bool,
}

impl Room {
    fn new(seen: Rect, boards: Vec<(Rect, f32)>, cam: Cam, tops: [f32; 3], s: f32) -> Self {
        let (pad, down) = (SOFT * s + 3.0, Vec2::Y * DROP * s);
        Room { seen: Rect { lo: seen.lo + pad - down, hi: seen.hi - pad - down }, boards, cam, tops, s, low: None, hugs: false, ends: 0.0, large: 1.0, aside: false, left: false }
    }
    /// The same for words that have to stay where they are while a stage unrolls around it (see `Bubble::aside`): on a narrow screen it
    /// goes to the middle for that, and gets so small there that the stage has room. As much as there will be beside its cheek then they
    /// may take now, and no more. (It is not quite the middle, and its head goes to and fro.)
    fn narrow(mut self) -> Self {
        let half = 0.455 * (self.seen.hi.x - self.seen.lo.x);
        let near = half + CHEEK * (self.cam.unit - half / 3.25).max(0.0);
        (self.seen.lo.x, self.seen.hi.x) = (self.seen.lo.x.max(self.cam.x - near), self.seen.hi.x.min(self.cam.x + near));
        self.aside = true;
        self
    }

    /// What the tail points at, on the stage.
    fn spot(&self, side: Side) -> Vec3 {
        match (self.low, side) {
            (None, _) => side.spot(self.tops[side.float()]),
            // Over its feet, and beside its belly below the wing.
            (_, Side::Down) => Vec3::new(0.0, 0.34, 0.0) * self.large,
            (_, Side::Up) => Vec3::new(0.0, BACK, 0.0) * self.large,
            _ if self.hugs => Vec3::new(HUG * side.out().x, LIPS, 0.0) * self.large,
            _ => Vec3::new(LOIN * side.out().x, WAIST, 0.0) * self.large,
        }
    }

    /// Tries all sides, and lines of any length, until one of them is perfect; else it takes the best.
    fn search(&self, words: &str, reply: Option<&str>) -> (Set, Side, f32) {
        let unit = self.s * self.s;
        let full = ((self.seen.hi.x - self.seen.lo.x) / self.s - 30.0) / LETTER;
        let wide = text::measure(words, LETTER).x / LETTER;
        let mut best: Option<(Set, Side, f32)> = None;
        let mut tried: Vec<Vec<String>> = Vec::new();
        // Twelve letters in a line are best, in two lines. More words make longer lines, not more of them.
        // (Beside a large head on a telephone there is room for four.)
        for most in [12.0f32, 16.0, 20.0, 24.0, 99.0, 10.0, 8.0, 7.0, 6.0, 5.0].into_iter().chain(self.aside.then_some(4.0)) {
            let lines = if most > 90.0 { vec![words.to_string()] } else { text::wrap(words, most.min(full.max(4.0)), true) };
            if tried.contains(&lines) || most > 90.0 && wide > full.min(22.0) {
                continue;
            }
            tried.push(lines.clone());
            // A long line is hard to read, and a short sentence broken in two even more so.
            let ugly = match lines.len() {
                1 => (wide - 13.0).max(0.0) * 60.0,
                2 => (9.0 - wide).max(0.0) * 200.0,
                n => 420.0 * (n - 2) as f32,
            } + (text::measure(&lines[0], LETTER).x / LETTER - 12.0).max(0.0) * 30.0;
            // Other lines than those have to be worth it if they end where nobody would breathe.
            let torn = tried.len() > 1 && lines[..lines.len() - 1].iter().any(|l| !l.ends_with(|c| text::CLOSE.contains(c)));
            let ugly = if torn { ugly + 80.0 } else { ugly };
            let set = Set::new(lines, reply, self.s);
            let (up, down) = if self.aside { (1200.0, 1000.0) } else { (0.0, 800.0) };
            let right = if self.left { 900.0 } else { 300.0 };
            let sides = [(Side::Up, up), (Side::Right, right), (Side::Left, 330.0), (Side::Down, down)];
            for (side, rank) in self.low.map_or(sides, |side| [(side, 0.0); 4]) {
                let cost = self.hang(&set, side, Vec2::ZERO).cost + (rank + ugly) * unit;
                if best.as_ref().is_none_or(|b| cost < b.2) {
                    best = Some((set.clone(), side, cost));
                }
                if cost <= 0.0 {
                    break;
                }
            }
            if best.as_ref().is_some_and(|b| b.2 <= 0.0) {
                break;
            }
        }
        best.unwrap_or_else(|| (Set::new(vec![words.to_string()], reply, self.s), Side::Up, 0.0))
    }

    /// The best place on one side of the head: right where it should be, or pushed along by the edge of the screen and by
    /// boards, or pressed onto the head by them when it jumps. Its tail goes on pointing at the head. `slides`: so far it still is
    /// from there.
    fn hang(&self, set: &Set, side: Side, slides: Vec2) -> Hang {
        let (s, half, out) = (self.s, set.half, side.out());
        let along = Vec2::new(out.y.abs(), out.x.abs());
        let mut aim = self.cam.at(self.spot(side)) + out * GAP * s;
        // (So much of the mouth that says it lies under it all the same.)
        let mut under = 0.0f32;
        if self.hugs {
            let edge = if out.x > 0.0 { self.seen.hi.x } else { self.seen.lo.x };
            let [now, room] = [aim.x, edge - (2.0 * half.x + TAIL * s) * out.x].map(|x| (x - self.cam.x) * out.x);
            let mouth = (self.ends * self.cam.unit + GAP * s).max(now);
            let there = mouth.min(room).max(now);
            aim.x += (there - now) * out.x;
            under = mouth - there;
        }
        let (left, right) = (self.seen.lo.x + 9.0 * s, self.seen.hi.x - 9.0 * s);
        if self.cam.x < left || self.cam.x > right {
            // It peeps in from behind the edge of the screen: the curl is at the edge, and below it half a face. Nothing
            // tells where exactly that is, so a bubble beside or below it keeps well away.
            let far = match side {
                Side::Up => 0.0,
                Side::Down => 0.4,
                _ => 1.0,
            };
            aim = Vec2::new(self.cam.x.clamp(left, right.max(left)), aim.y) + out * far * self.cam.unit;
        }
        // The tail may grow from here to there; not where the button is, which lies on the lower edge.
        let end = Vec2::new(half.x - 24.0 * s, (half.y - 15.0 * s).max(0.0));
        let beside = set.button.filter(|_| side == Side::Up).map_or(end.x, |b| (half.x - 2.0 * b.x - 30.0 * s).max(-end.x));
        // Where the tip is best, along the edge that it is on: a little beside the middle, for that looks alive.
        let lean = match side {
            Side::Up if set.button.is_some() => beside + 5.0 * s,
            Side::Up => 0.14 * half.x + s,
            Side::Down => 0.0,
            // Close to a mouth its upper edge is where it is with one line: more of them go down from there, and not up over that mouth.
            _ if self.hugs => {
                let more = half.y - Set::high(1, None, s);
                (end.y - more) * 0.8 + 5.0 * s - more
            }
            _ => end.y * 0.8 + 5.0 * s,
        };
        let tail = if set.button.is_some() && side == Side::Up { LONG } else { TAIL };
        let best = aim + out * ((half * out.abs()).element_sum() + tail * s) - along * lean;
        let fit = |mid: Vec2| {
            let (lo, hi) = (self.seen.lo + half, self.seen.hi - half);
            Vec2::select(lo.cmple(hi), mid.clamp(lo, hi.max(lo)), (lo + hi) * 0.5)
        };
        let boards = || self.boards.iter().filter(|(b, there)| *there > 0.0 || !b.holds(aim)).map(|b| b.0);
        let cost = |mid: Vec2| {
            let covers: f32 = boards().map(|o| Rect::around(mid, half + 3.0 * s).shared(o)).sum();
            let off = 4.0 * half.element_product() - Rect::around(mid, half).shared(self.seen);
            // Pressed onto the head: its tail may get shorter, but the curl is not to be hidden.
            let on = ((best - mid).dot(out) - 5.0 * s).max(0.0) * 2.0 * (half * along).element_sum();
            let lost = (((aim - mid) * along).element_sum().abs() - (end * along).element_sum() - 14.0 * s).max(0.0);
            // (That is worth a second line, but not a third one.)
            let on_mouth = 40.0 * s * under.min(12.0 * s);
            (4.0 * covers + 8.0 * (off - 1.0).max(0.0) + 3.0 * on + 60.0 * s * lost + 0.5 * s * (mid - best).length() + on_mouth, 3.0 * on)
        };
        let first = fit(best);
        let mut found = (cost(first), first);
        for b in boards() {
            let (lo, hi) = (b.lo - half - 5.0 * s, b.hi + half + 5.0 * s);
            let back = if out.element_sum() > 0.0 { lo } else { hi };
            for (to, way) in [(lo, along), (hi, along), (back, out.abs())] {
                let mid = fit(first * (Vec2::ONE - way) + to * way);
                let c = cost(mid);
                if c.0 < found.0.0 && (mid - first).dot(out) < 1.0 {
                    found = (c, mid);
                }
            }
        }
        let ((cost, head), mid) = (found.0, found.1 + slides);

        // The tail, seen from the middle.
        let to = aim - mid;
        let flip = match side {
            Side::Up => set.button.is_some() && to.x > beside + 13.0 * s && to.x > -beside - 13.0 * s,
            side => side == Side::Left,
        };
        let far = (half * out.abs()).element_sum();
        let long = -to.dot(out);
        let (root, tip) = if along.x > 0.0 {
            let (low, high) = if flip { (-beside, end.x) } else { (-end.x, beside) };
            let x = (to.x - 5.0 * s).clamp(low, high.max(low));
            (x, to.x.clamp(x - 14.0 * s, x + 16.0 * s))
        } else {
            let y = (to.y - 5.0 * s).clamp(-end.y, end.y);
            (y, to.y.clamp(y - 14.0 * s, y + 14.0 * s))
        };
        let (root, tip) = (along * root - out * (far - 6.0 * s), along * tip - out * long.clamp(far + 4.0 * s, far + tail * s));
        Hang { side, mid, best, root, tip, flip, cost, head }
    }
}

/// The painted bubble.
struct Face {
    px: Canvas,
    /// The same without words, for as long as they are still coming; every letter, where it stands, and when it comes.
    bare: Canvas,
    letters: Vec<(char, Vec2, f32)>,
    set: Set,
    hang: Hang,
    /// Its middle in `px`; and seen from there the bubble, and the tip of its tail, each with its shade.
    mid: Vec2,
    parts: [Rect; 2],
}

impl Face {
    fn paint(set: Set, hang: Hang, reply: Option<&str>, pressed: bool, s: f32) -> Self {
        let half = set.half;
        // Empty pixels around it for the shade; above it there is hardly any.
        let (side, over, under) = (SOFT * s + 1.0, (SOFT - DROP) * s + 1.0, (SOFT + DROP) * s + 1.0);
        let button = set.button.map(|b| (Vec2::new((half.x - b.x - 8.0 * s) * if hang.flip { -1.0 } else { 1.0 }, half.y), b));
        let hem = button.map_or(half.y, |(at, b)| at.y + b.y + 3.0 * s);
        let parts = [Rect { lo: -half, hi: Vec2::new(half.x, hem) }, Rect::around(hang.tip, Vec2::splat(1.6 * s))]
            .map(|r| Rect { lo: r.lo - Vec2::new(side, over), hi: r.hi + Vec2::new(side, under) });
        let (lo, hi) = (parts[0].lo.min(parts[1].lo), parts[0].hi.max(parts[1].hi));
        let mid = (-lo).ceil();
        let px = Canvas::new((mid.x + hi.x).ceil() as usize, (mid.y + hi.y).ceil() as usize);
        let mut f = Face { px, bare: Canvas::default(), letters: Vec::new(), set, hang, mid, parts };
        f.cloud(s);
        if let (Some((at, b)), Some(r)) = (button, reply) {
            f.button(mid + at, b, r, pressed, s);
        }
        f.bare = f.px.clone();
        let (size, line) = ((LETTER * s).round(), (LINE * s).round());
        // The last line keeps clear of the button.
        let first = mid.y - half.y + 9.0 * s + line * 0.5;
        let mut beats = 0.0;
        for (i, l) in f.set.lines.iter().enumerate() {
            // A closing mark is mostly air: without it the line looks as if it stood too far left.
            let air = if l.ends_with(['，', '。', '！', '？', '…', '～']) { 0.08 * size } else { 0.0 };
            let mut at = Vec2::new((mid.x - (text::measure(l, size).x - air) * 0.5).round(), first + line * i as f32);
            text::write(&mut f.px, at, size, ink(WORDS, 1.0), l);
            for l in l.chars() {
                f.letters.push((l, at, beats));
                beats += if "，。！？；：…～".contains(l) { 3.0 } else { 1.0 };
                at.x += text::measure(l.encode_utf8(&mut [0; 4]), size).x;
            }
        }
        let beat = NEXT.min(TALK / beats);
        f.letters.iter_mut().for_each(|l| l.2 = FIRST + l.2 * beat);
        f
    }

    /// While its words are still coming: how it looks `t` seconds after it began to talk.
    fn talks(&self, t: f32) -> Option<Canvas> {
        if self.letters.last().is_none_or(|l| t >= l.2 + HOP) {
            return None;
        }
        let (mut c, s) = (self.bare.clone(), self.set.scale);
        for &(l, at, when) in &self.letters {
            let k = (t - when) / HOP;
            if k > 0.0 {
                // From below, a little too high, and down on the line.
                let high = 2.5 * smooth(0.15, 0.55, k) * smooth(1.0, 0.60, k) - 6.0 * smooth(0.50, 0.0, k);
                text::write(&mut c, at - Vec2::Y * high * s, (LETTER * s).round(), ink(WORDS, smooth(0.0, 0.35, k)), l.encode_utf8(&mut [0; 4]));
            }
        }
        Some(c)
    }

    /// The bubble itself: a cushion with a short tail, cream white, a hair of an edge, and a soft shade below.
    fn cloud(&mut self, s: f32) {
        let (half, mid, root, tip) = (self.set.half, self.mid, self.hang.root, self.hang.tip);
        let round = half.y.min(20.0 * s);
        let along = (tip - root).normalize();
        let shape = |p: Vec2| {
            // Its sides swell a little, as if there was air inside.
            let q = p / half;
            let full = Vec2::new(1.6 * s * q.y * q.y, 2.2 * s * q.x * q.x);
            let body = round_box(p, half - full, round);
            // The tail is a drop that hangs from the edge, its tip towards the head.
            let r = p - root;
            let q = Vec2::new(r.x * along.y - r.y * along.x, -(r.x * along.x + r.y * along.y));
            melt(body, drop(q, 8.0 * s, 1.6 * s, (tip - root).length() - 1.6 * s), 7.0 * s)
        };
        let (top, low, edge, warm) = (tone(PAPER[0]), tone(PAPER[1]), tone(EDGE), tone(SHADE));
        for y in 0..self.px.h {
            for x in 0..self.px.w {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid;
                let d = shape(p);
                let body = (0.5 - d).clamp(0.0, 1.0);
                // The shade is that of the same shape, a little lower.
                let k = if body < 1.0 { (1.0 - shape(p - Vec2::Y * DROP * s).max(0.0) / (SOFT * s)).max(0.0) } else { 0.0 };
                if body == 0.0 && k == 0.0 {
                    continue;
                }
                let light = top.lerp(low, ((p.y / half.y + 0.2) * 0.7).clamp(0.0, 1.0));
                // An edge one hair wide, inside.
                let hair = (1.0 - (d + 0.5 * s).abs() / (0.75 * s)).clamp(0.0, 1.0);
                let colour = light.lerp(edge, hair * 0.85);
                self.px.put(x, y, colour * body + warm * (0.20 * k * k * (1.0 - body)));
            }
        }
    }

    /// A little cushion that lies on the lower edge.
    fn button(&mut self, mid: Vec2, half: Vec2, words: &str, pressed: bool, s: f32) {
        let mid = if pressed { mid + Vec2::Y * s } else { mid }.round();
        let size = (SMALL * s).round();
        let ends = Vec2::new(half.x - half.y, 0.0);
        let [top, low] = if pressed { [RIPE[1]; 2] } else { RIPE };
        let coat = Coat { top, low, rim: ink(PAPER[0], 1.0), wide: 1.8 * s, soft: 4.0 * s, shade: if pressed { 0.16 } else { 0.30 } };
        self.px.thing(mid, half, &coat, 1.0, |p| {
            let d = capsule(p, -ends, ends, half.y);
            // Light along its upper edge.
            let glow = if pressed { 0.0 } else { (1.0 - (d + 2.6 * s).abs() / (1.1 * s)).clamp(0.0, 1.0) * smooth(-0.25, -0.75, p.y / half.y) * 0.75 };
            (d, glow)
        });
        let w = text::measure(words, size).x;
        text::write(&mut self.px, Vec2::new(mid.x - w * 0.5, mid.y), size, ink(tint(WORDS, -0.15), 1.0), words);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, Pointer};
    use crate::rig::Part;
    use crate::util::Now;

    fn shown(words: &str, reply: &str, t: f32, w: usize, h: usize, x: f32) -> (Bubble, Canvas) {
        let mut b = Bubble::default();
        if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, Some(Wish::Rope)) }
        b.step(t);
        let mut c = Canvas::new(w, h);
        b.draw(&mut c, &Cam::new(x, h as f32 - 10.0, 100.0, 0.1), 0.0, 1.0);
        (b, c)
    }

    /// However early it is hushed, it goes on from what one has seen of it.
    #[test]
    fn hushed_while_it_opens_it_goes_from_there() {
        let seen = |b: &Bubble| if b.open() { let (by, a) = b.swing(); a * by.determinant().abs() } else { 0.0 };
        for n in 0..40 {
            let mut b = Bubble::default();
            b.say("先说好，就泡一会儿。");
            (0..n).for_each(|_| b.step(1.0 / 60.0));
            let was = if n == 0 { 0.0 } else { seen(&b) };
            b.hush();
            b.step(1.0 / 60.0);
            assert!((seen(&b) - was).abs() < 0.2, "hushed after {n} pictures it goes from {was:.2} to {:.2}", seen(&b));
        }
    }

    #[test]
    fn a_press_counts_where_something_is_seen() {
        for t in [0.12, 0.2, 1.0] {
            let (b, c) = shown("去摇绳子吗？", "走！", t, 260, 120, 130.0);
            let seen = |x: i32, y: i32| x >= 0 && y >= 0 && x < 260 && y < 120 && c.px[y as usize * 260 + x as usize][3] > 0;
            let mut hits = 0;
            for y in 0..120 {
                for x in 0..260 {
                    let hit = b.shows(Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                    hits += hit as i32;
                    // While it pops up its rim is a blend of two pixels: one of them may be off.
                    let near = (-1..=1).any(|i| (-1..=1).any(|j| seen(x + i, y + j)));
                    let all = (-1..=1).all(|i| (-1..=1).all(|j| seen(x + i, y + j)));
                    assert!(if t < 0.5 { (!hit || near) && (hit || !all) } else { hit == seen(x, y) }, "{t}: {x},{y}");
                }
            }
            assert!(hits > 1500, "{hits}");
        }
    }

    /// What people wait for is there until it has been read. A question that comes meanwhile is asked after that; what is taken back
    /// meanwhile is never said.
    #[test]
    fn an_answer_is_not_talked_over() {
        let answer = || {
            let mut b = Bubble::default();
            b.say("今天也很圆。");
            b.insist("拍好了。");
            b.step(0.5);
            b
        };
        let mut b = answer();
        b.hush();
        b.step(READ - 0.6);
        assert_eq!(b.words(), Some("拍好了。"));
        b.step(0.2);
        assert_eq!(b.words(), None);
        let mut b = answer();
        b.say_and_hear("再来一局？", "来", None);
        assert!(b.words() == Some("拍好了。") && b.reply().is_none());
        b.step(READ - 0.4);
        assert!(b.words() == Some("再来一局？") && b.reply() == Some("来"));
        let mut b = answer();
        b.say("今天也很圆。");
        b.hush();
        b.step(READ);
        assert_eq!(b.words(), None);
    }

    #[test]
    fn it_can_be_answered_once() {
        let (mut b, _) = shown("去摇绳子吗？", "走！", 1.0, 260, 120, 130.0);
        assert!(!b.answered(Vec2::new(3.0, 3.0)));
        let (tip, _) = b.place.unwrap();
        assert!(b.answered(tip - Vec2::Y * 20.0));
        assert_eq!((b.then(), b.reply()), (Some(Wish::Rope), None));
        assert!(!b.answered(tip - Vec2::Y * 20.0));
        b.step(0.5);
        assert!(b.words().is_none());
        // Words that want no answer let presses through.
        let (mut b, _) = shown("嘎！", "", 1.0, 260, 120, 130.0);
        let (tip, _) = b.place.unwrap();
        assert!(!b.answered(tip - Vec2::Y * 20.0));
    }

    #[test]
    fn it_moves_in_when_there_is_no_room() {
        let long = "嘎".repeat(48);
        for (words, reply) in [("嘎！", ""), ("今天的风是橘子味的，你闻到了没有呀", ""), ("我刚跳了 38 个，你要不要也来一个？", "陪它跳绳"), (&long, "")] {
            for (x, t) in [(-40.0, 1.0), (10.0, 0.2), (150.0, 0.2), (150.0, 1.0), (295.0, 1.0), (400.0, 0.25)] {
                for h in [120, 160] {
                    let (_, c) = shown(words, reply, t, 300, h, x);
                    for (i, p) in c.px.iter().enumerate() {
                        let edge = i % 300 == 0 || i % 300 == 299 || i / 300 == 0 || i / 300 == h - 1;
                        assert!(!edge || p[3] == 0, "{words} at {x}: cut off at {},{}", i % 300, i / 300);
                    }
                }
            }
        }
    }

    const TALKS: [(&str, &str); 6] = [
        ("嘎！", ""), ("上一个纪录，辛苦它了。", ""), ("去摇绳子吗？", "走！"), ("今天的风是橘子味的，你闻到了没有呀", ""),
        ("我刚跳了 38 个，你要不要也来一个？", "陪它跳绳"), ("别走，就再坐一会儿嘛，一小会儿。", "好"),
    ];

    /// Something is seen of the bubble in this piece of the picture. Its shade may touch it.
    fn shows_in(c: &Canvas, r: Rect) -> bool {
        (0..c.px.len()).any(|i| c.px[i][3] > 60 && r.holds(Vec2::new((i % c.w) as f32 + 0.5, (i / c.w) as f32 + 0.5)))
    }

    #[test]
    fn a_board_goes_before_a_bubble() {
        // `front` draws so many things that have to be read. `high`: so far it jumps meanwhile.
        let talk = |cam: &Cam, s: f32, all: usize, high: f32, front: &dyn Fn(&mut Canvas)| {
            for (words, reply) in TALKS {
                let mut c = Canvas::new((6.5 * cam.unit) as usize, (4.5 * cam.unit) as usize);
                let mut b = Bubble::default();
                if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, None) }
                b.step(1.0);
                for k in 0..if high > 0.0 { 30 } else { 1 } {
                    front(&mut c);
                    let boards = TAKEN.with_borrow(|t| t.boards.clone());
                    assert_eq!(boards.len(), all);
                    c.clear(c.w, c.h);
                    b.draw(&mut c, cam, 2.05 + high * (k as f32 * 0.12).sin().max(0.0), s);
                    for (r, _) in &boards {
                        assert!(!shows_in(&c, *r), "{words} at {} covers {r:?}, {k}", cam.unit);
                    }
                    b.step(1.0 / 60.0);
                }
            }
        };
        // The first one is a phone: there it is small, but its words are not.
        for (u, s) in [(60.0, 0.85), (74.0, 1.0), (100.0, 1.0), (134.0, 1.0), (201.0, 1.5)] {
            // A game: the count over its head, chip and key when a hand is there, and the board over its head at the end.
            let cam = Cam::new(3.25 * u, 3.75 * u, u, 0.21);
            let mut hud = crate::hud::Hud::new(Vec2::new(0.0, 1.13), Vec2::new(2.13, 1.30), 41);
            (hud.shown, hud.keys, hud.hand) = (1.0, Some(false), Some(hud.cross()));
            hud.count(128);
            (0..120).for_each(|_| hud.step(1.0 / 60.0));
            let nobody = Canvas::new((6.5 * u) as usize, (4.5 * u) as usize);
            talk(&cam, s, 3, 0.0, &|c| {
                hud.over(c, &nobody, &cam, 2.1);
                hud.front(c, &cam);
            });
            hud.keys = None;
            hud.board = Some(("128 个！".into(), "有点东西吧。".into()));
            (0..120).for_each(|_| hud.step(1.0 / 60.0));
            let up = crate::hud::Raised { at: Vec2::new(0.0, 2.2), size: 1.0, ..Default::default() };
            talk(&cam, s, 2, 0.8, &|c| {
                hud.board(c, &cam, &up);
                hud.front(c, &cam);
            });
            // A letter that is held up right above its head.
            let letter = crate::paper::Paper { text: "嘎。".into(), ..Default::default() };
            talk(&cam, s, 1, 0.3, &|c| letter.draw(c, Vec2::new(cam.x, 0.85 * u), s, 1.0));
        }
    }

    #[test]
    fn it_stays_on_the_screen_and_points_at_the_head() {
        for (u, s) in [(60.0, 0.85), (74.0, 1.0), (100.0, 1.0), (134.0, 1.0), (268.0, 2.0)] {
            // How much screen there is to the left of the feet, above them, and to the right, in duck units.
            for seen in [[9.0, 2.1, 9.0], [0.8, 9.0, 9.0], [9.0, 9.0, 0.8], [0.8, 2.1, 9.0], [9.0, 2.1, 0.8], [9.0, 2.6, 0.9]] {
                for (words, reply) in TALKS {
                    let mut b = Bubble::default();
                    if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, None) }
                    let feet = Vec2::new(1.75, 2.05 + b.height() * s / u) * u;
                    let mut c = Canvas::new((3.5 * u) as usize, (feet.y + 0.45 * u) as usize);
                    let edge = [feet.x - seen[0] * u, feet.y - seen[1] * u, feet.x + seen[2] * u];
                    b.within(edge[0], edge[1], edge[2]);
                    let cam = Cam::new(feet.x, feet.y, u, 0.21);
                    let what = format!("{words} at {u}, {seen:?}");
                    // Not even its shade falls over the edge, nor does it get there while it pops up.
                    for dt in [0.06, 0.05, 0.05, 0.05, 0.79] {
                        b.step(dt);
                        c.clear(c.w, c.h);
                        b.draw(&mut c, &cam, 2.05, s);
                        let out = |x: f32, y: f32| x < edge[0] || y < edge[1] || x > edge[2];
                        let n = (0..c.px.len()).filter(|i| c.px[*i][3] > 0 && out((i % c.w) as f32 + 0.5, (i / c.w) as f32 + 0.5)).count();
                        assert!(n == 0, "{what}: {n} pixels are out at {}", b.t);
                    }
                    let Some((_, side, _)) = b.set else { unreachable!() };
                    let (tip, _) = b.place.unwrap();
                    assert!(tip.distance(cam.at(side.spot(2.05)) + side.out() * GAP * s) < 18.0 * s, "{what}: {side:?} {tip}");
                }
            }
        }
    }

    /// What its belly says hangs beside that or before its feet, on the screen, and hides nothing of what is drawn on it.
    #[test]
    fn its_belly_has_a_voice_of_its_own() {
        let words = ["我。", "楼上说的不算。", "它刚才偷偷练了三遍，我数的。"];
        for (u, s) in [(60.0, 0.85), (74.0, 1.0), (109.0, 1.0), (201.0, 1.5)] {
            for words in words {
                // (Where the duck is small and stands on the lower edge of a screen as narrow as itself, the bubble gets a little higher.)
                for (side, low) in [(1.0, 9.0), (-1.0, 9.0), (0.0, 9.0), (0.0, 0.1)].into_iter().filter(|o| o.1 > 1.0 || u > 100.0) {
                    let mut b = Bubble::default();
                    b.say("画得……一般。");
                    b.step(0.6);
                    b.mutter(words, side);
                    let [left, right] = b.sides().map(|w| if w > 0.0 { LOIN + w * s / u } else { 1.75 });
                    let feet = Vec2::new(left, 3.5) * u;
                    let mut c = Canvas::new(((left + right) * u).ceil() as usize, (feet.y + 1.2 * u) as usize);
                    b.within(0.0, 0.0, c.w as f32);
                    b.floor = feet.y + low * u;
                    let cam = Cam::new(feet.x, feet.y, u, 0.21);
                    let what = format!("{words} at {u}, side {side}, {low} below its feet");
                    // Its chest and its belly, but for the hem; its face.
                    let drawn = Rect { lo: feet + Vec2::new(-0.50, -1.95) * u, hi: feet + Vec2::new(0.50, -0.40) * u };
                    for dt in [0.06, 0.05, 0.05, 0.05, 0.79] {
                        b.step(dt);
                        c.clear(c.w, c.h);
                        b.draw(&mut c, &cam, 2.05, s);
                        assert!(!shows_in(&c, drawn), "{what}: it hides what is drawn there at {}", b.t);
                        let out = (0..c.px.len()).filter(|i| c.px[*i][3] > 0 && (i / c.w) as f32 >= b.floor).count();
                        assert_eq!(out, 0, "{what}: below the screen at {}", b.t);
                    }
                    let (tip, by) = b.place.unwrap();
                    let at = (tip - feet) / u * Vec2::new(1.0, -1.0);
                    assert!(by == Mat2::IDENTITY && (at - Vec2::new(LOIN * side, 0.45)).abs().cmple(Vec2::new(0.12, 0.22)).all(), "{what}: it points at {at}");
                    // Then the beak speaks again.
                    b.say("刚才谁说话？");
                    assert!(b.low.is_none() && b.sides() == [0.0; 2]);
                }
            }
        }
    }

    /// Where there is room for it, on the side it was meant for; else on the other one, else on neither.
    #[test]
    fn its_belly_finds_a_side_with_room() {
        let area = Area { x: 100.0, y: 0.0, w: 1000.0, h: 800.0, scale: 1.0 };
        let on = |x: f32, side: f32, area: Area| beside("楼上说的不算。", side, area, Vec2::new(x, 780.0), 74.0, 0.0);
        assert_eq!([on(600.0, 1.0, area), on(600.0, -1.0, area), on(1000.0, 1.0, area), on(200.0, -1.0, area)], [1.0, -1.0, -1.0, 1.0]);
        // On a phone it is close to its belly, where there is more room; and where not even four letters fit there it is before its feet.
        let phone = Area { w: 390.0, ..area };
        assert_eq!([on(295.0, 1.0, phone), on(295.0, -1.0, phone), on(300.0, 1.0, phone), on(290.0, -1.0, phone)], [0.5, -0.5, -0.5, 0.5]);
        assert_eq!(on(210.0, 1.0, Area { w: 220.0, ..area }), 0.0);
        // Where its mouth is just now its words are, too, if they fit there at all.
        assert_eq!([on(600.0, 0.5, area), on(980.0, 0.5, area), on(310.0, 0.5, phone), on(1050.0, 0.5, area)], [1.0, 0.5, 0.5, -1.0]);
        assert_eq!(on(210.0, OVER, Area { w: 220.0, ..area }), OVER);
    }

    /// On a narrow screen that is close to the mouth that is drawn on it, and hides nothing of that; and when it lies on its belly, over
    /// its back.
    #[test]
    fn its_belly_is_heard_where_there_is_little_room() {
        for (u, s) in [(120.0, 1.2), (130.0, 1.3), (180.0, 1.3)] {
            for words in ["我。", "楼上说的不算。", "它刚才偷偷练了三遍，我数的。"] {
                for (side, at, free) in [
                    (0.5, Vec2::new(HUG, LIPS), Rect { lo: Vec2::new(-0.9, -0.70), hi: Vec2::new(0.30, -0.10) }),
                    (-0.5, Vec2::new(-HUG, LIPS), Rect { lo: Vec2::new(-0.30, -0.70), hi: Vec2::new(0.9, -0.10) }),
                    (OVER, Vec2::new(0.0, BACK), Rect { lo: Vec2::new(-0.9, -0.60), hi: Vec2::new(0.9, 0.0) }),
                ] {
                    let mut b = Bubble::default();
                    b.mutter(words, side);
                    let feet = Vec2::new(1.5 * u, 3.0 * u);
                    let mut c = Canvas::new((3.0 * u) as usize, (3.4 * u) as usize);
                    b.within(0.0, 0.0, c.w as f32);
                    let cam = Cam::new(feet.x, feet.y, u, 0.21);
                    let what = format!("{words} at {u}, side {side}");
                    let free = Rect { lo: feet + free.lo * u, hi: feet + free.hi * u };
                    for dt in [0.06, 0.05, 0.05, 0.05, 0.79] {
                        b.step(dt);
                        c.clear(c.w, c.h);
                        b.draw(&mut c, &cam, 2.05, s);
                        assert!(!shows_in(&c, free), "{what}: it hides the mouth at {}", b.t);
                        let out = (0..c.px.len()).filter(|i| c.px[*i][3] > 0 && ([0, c.w - 1].contains(&(i % c.w)) || i / c.w == 0)).count();
                        assert_eq!(out, 0, "{what}: over the edge at {}", b.t);
                    }
                    let (tip, _) = b.place.unwrap();
                    let to = (tip - feet) / u * Vec2::new(1.0, -1.0);
                    assert!((to - at).abs().max_element() < 0.24, "{what}: it points at {to}");
                }
            }
        }
    }

    /// Close to its mouth they get longer only downwards: with two lines, or three, their upper edge is where it is with one, below that mouth.
    #[test]
    fn beside_its_mouth_more_lines_go_down() {
        for (u, s) in [(120.0, 1.2), (150.0, 1.2), (180.0, 1.3)] {
            for side in [0.5, -0.5] {
                let edges = ["我。", "楼上说的不算。", "它刚才偷偷练了三遍，我数的。"].map(|words| {
                    let mut b = Bubble::default();
                    b.mutter(words, side);
                    let mut c = Canvas::new((3.0 * u) as usize, (3.6 * u) as usize);
                    b.within(0.0, 0.0, c.w as f32);
                    b.step(1.0);
                    b.draw(&mut c, &Cam::new(1.5 * u, 3.0 * u, u, 0.21), 2.05, s);
                    let rows: Vec<usize> = (0..c.h).filter(|y| c.px[y * c.w..(y + 1) * c.w].iter().any(|p| p[3] > 200)).collect();
                    (b.set.as_ref().unwrap().0.lines.len(), rows[0] as f32, rows[rows.len() - 1] as f32)
                });
                assert!(edges[0].0 == 1 && edges[2].0 >= 2 && edges[2].2 > edges[0].2 + 0.8 * LINE * s, "{u}, {side}: {edges:?}");
                assert!(edges.iter().all(|e| (e.1 - edges[0].1).abs() <= 1.0), "{u}, {side}: lines, upper and lower edge {edges:?}");
            }
        }
    }

    /// Its belly is turned away from people: what that was saying is over at once, or as soon as it could be read, and what its beak says is
    /// not.
    #[test]
    fn a_belly_that_nobody_sees_is_silent() {
        let after = |low: bool, read: f32, secs: f32| {
            let mut b = Bubble::default();
            if low { b.mutter("它脸红了。", 1.0) } else { b.say("今天也很圆。") }
            b.step(0.5);
            for _ in 0..(secs * 60.0) as usize {
                b.turned_away(read);
                b.step(1.0 / 60.0);
            }
            b.words().is_some()
        };
        assert_eq!([after(true, 0.0, 0.5), after(false, 0.0, 0.5)], [false, true]);
        assert_eq!([after(true, 1.5, 0.9), after(true, 1.5, 1.5)], [true, false]);
    }

    /// What its belly says keeps its beak waiting for less long where that is asked for; what its beak says stands as long as ever.
    #[test]
    fn its_belly_makes_way_for_its_beak() {
        let comes = |low: bool| {
            let mut b = Bubble::default();
            if low { b.mutter("它脸红了。", 1.0) } else { b.say("今天也很圆。") }
            b.wait(2.2);
            b.say("你盖章，我点头。");
            (0..180).find(|_| {
                b.brief(1.5);
                b.step(1.0 / 60.0);
                b.words() == Some("你盖章，我点头。")
            })
        };
        let [low, high] = [comes(true), comes(false)].map(|n| n.unwrap() as f32 / 60.0);
        assert!((1.4..1.6).contains(&low) && high > 2.1, "{low} {high}");
    }

    /// When it jumps out, too far and back, its tail does not move: where there is no room for so big a jump it is a smaller one. And
    /// that makes it only a little smaller, or it would be there all at once when the jump is over.
    #[test]
    fn it_jumps_out_on_the_spot() {
        let mut bad = Vec::new();
        for (u, s) in [(60.0, 0.85), (74.0, 1.0), (134.0, 1.0), (201.0, 1.5)] {
            // (The last ones: its feet or its beak are still on the screen, its head is not.)
            for seen in [[9.0, 9.0, 9.0], [9.0, 2.1, 9.0], [0.8, 9.0, 9.0], [9.0, 9.0, 0.8], [0.8, 2.1, 9.0], [9.0, 2.1, 0.8], [-0.5, 9.0, 9.0], [9.0, 9.0, -0.5], [9.0, 0.5, 9.0], [0.3, 0.5, 9.0], [9.0, 0.5, 0.3]] {
                for (words, reply) in TALKS {
                    let mut b = Bubble::default();
                    if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, None) }
                    let feet = Vec2::new(2.5, 2.05 + b.height() * s / u) * u;
                    let mut c = Canvas::new((5.0 * u) as usize, (feet.y + 0.45 * u) as usize);
                    b.within(feet.x - seen[0] * u, feet.y - seen[1] * u, feet.x + seen[2] * u);
                    let mut jump = Vec::new();
                    for _ in 0..40 {
                        b.step(1.0 / 60.0);
                        c.clear(c.w, c.h);
                        b.draw(&mut c, &Cam::new(feet.x, feet.y, u, 0.21), 2.05, s);
                        let (tip, by) = b.place.unwrap();
                        jump.push((tip, by.determinant().abs().sqrt() / b.swing().0.determinant().abs().sqrt()));
                    }
                    if b.place.unwrap().1 != Mat2::IDENTITY {
                        bad.push(format!("{words} at {u}, {seen:?}, {:?}: stretched at rest by {:?}", b.set.as_ref().unwrap().1, b.place.unwrap().1));
                    }
                    let rest = jump.last().unwrap().0;
                    let (off, small) = jump.iter().fold((0.0f32, 1.0f32), |(o, k), j| (o.max(j.0.distance(rest)), k.min(j.1)));
                    if off > 1.0 || small < 0.8 {
                        bad.push(format!("{words} at {u}, {seen:?}, {:?}: its tail moves by {off:.1}, it is {small:.2} times as big", b.set.as_ref().unwrap().1));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    const NOON: Now = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };

    /// Small, medium or large, it begins to do something.
    fn duck(size: u8, name: &str, with: &str) -> Pet {
        let mut p = Pet::new(7, NOON);
        p.settings.size = size;
        p.come_home();
        p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
        p
    }

    /// So many pixels of its curl, and of its beak, are behind the bubble in the picture that people see. (The shade may touch them.)
    fn covered(p: &mut Pet) -> [usize; 2] {
        let (w, h) = (p.frame().body.w, p.frame().body.h);
        let beak = [Part::BeakTop as u8, Part::BeakLow as u8];
        let there = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::Tuft as u8) as u8 as f32, beak.contains(&mat) as u8 as f32, 0.0]);
        let behind = |i: usize| there[i][..2].iter().any(|t| *t > 128) && p.bubble.cover(Vec2::new((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)) > 60;
        let hidden: Vec<usize> = (0..w * h).filter(|i| behind(*i)).collect();
        [0, 1].map(|k| hidden.iter().filter(|i| there[**i][k] > 128).count())
    }

    #[test]
    fn it_does_not_cover_the_curl() {
        for size in 0..3 {
            // It hops for joy while it talks, and its curl shoots up; two of these can be answered. When it has laid something down
            // before their feet and stands up again, the curl whips up just as the bubble pops out.
            for with in ["hop", "long", "pop", "give"] {
                let (mut p, mut seen) = (if with == "give" { duck(size, with, "") } else { duck(size, "hello", with) }, 0);
                for i in 1..=300 {
                    p.tick(1.0 / 60.0, NOON.later(i as f64 / 60.0));
                    if with == "give" && i == 154 {
                        p.bubble.say_and_hear("不是礼物，是多了一个。", "那我收下", None);
                    }
                    if p.words().is_some() && i % 3 == 0 {
                        let n = covered(&mut p);
                        assert!(n == [0; 2], "size {size}, {with}, {:.2} s: {n:?} pixels", i as f32 / 60.0);
                        seen += 1;
                    }
                }
                assert!(seen > 20, "{with}: {seen}");
            }
            // It hops where there is room for the bubble only while it stands: that goes elsewhere before the curl gets there.
            let mut p = duck(size, "hello", "long");
            p.spot.y = p.area().y + [3.05, 2.85, 2.70][size as usize] * p.unit();
            p.home = p.spot;
            for i in 1..=200 {
                p.tick(1.0 / 60.0, NOON.later(i as f64 / 60.0));
                if p.words().is_some() {
                    let n = covered(&mut p);
                    assert!(n == [0; 2], "size {size}, near the edge, {:.2} s: {n:?} pixels", i as f32 / 60.0);
                }
            }
            // It stands there, nearer and nearer to the upper edge of the screen (`sky`: so far is that above its feet).
            for (words, reply) in TALKS {
                for sky in [9.0, 3.0, 2.8, 2.7, 2.6, 2.5, 2.3, 2.12] {
                    let mut p = duck(size, "idle", "");
                    p.spot.y = p.area().y + sky * p.unit();
                    if reply.is_empty() { p.bubble.say(words) } else { p.bubble.say_and_hear(words, reply, None) }
                    for t in [0.6, 1.2] {
                        p.tick(0.6, NOON.later(t));
                        let n = covered(&mut p);
                        assert!(n == [0; 2], "size {size}, {words} with the edge at {sky}, {t} s: {n:?} pixels");
                    }
                }
            }
        }
    }

    /// A duck that people take hold of by the curl; and that is pulled up by so much, in so many steps.
    fn pull(p: &mut Pet, from: Vec2, up: f32, step: usize) {
        let to = from - Vec2::Y * up * (step as f32 / 20.0).min(1.0);
        assert!(p.pointer(if step == 0 { Pointer::Down(to) } else { Pointer::Move(to) }) || step > 0);
    }

    /// Somebody pulls the curl up, or lifts it off the desktop by that, while it says something.
    #[test]
    fn a_curl_that_is_pulled_up_takes_it_along() {
        for size in 0..3 {
            for up in [0.4, 0.8, 1.6] {
                let mut p = duck(size, "idle", "");
                p.spot.y = p.area().y + p.area().h;
                let (u, from) = (p.unit(), p.spot - Vec2::Y * 1.93 * p.unit());
                for i in 0..130 {
                    if i == 10 {
                        p.bubble.say_and_hear(TALKS[4].0, TALKS[4].1, None);
                    }
                    if i >= 50 {
                        pull(&mut p, from, up * u, i - 50);
                    }
                    p.tick(1.0 / 60.0, NOON.later(i as f64 / 60.0));
                    if i >= 48 && i % 3 == 0 {
                        let n = covered(&mut p);
                        assert!(n[0] == 0, "size {size}, pulled up by {up}, picture {i}: {n:?} pixels");
                    }
                }
            }
        }
    }

    /// Where there is no room above its head it hangs before the belly: below the beak, however far that is open, however low it nods
    /// in a hop, and whoever pulls the curl.
    #[test]
    fn before_the_belly_it_keeps_below_the_beak() {
        for with in ["hop", "pop", "pull"] {
            let mut seen = 0;
            for (size, sky) in [(0, 2.8), (0, 2.5), (1, 2.8), (1, 2.65), (2, 2.45)] {
                let mut p = if with == "pull" { duck(size, "idle", "") } else { duck(size, "hello", with) };
                p.spot.y = p.area().y + sky * p.unit();
                p.home = p.spot;
                let (u, from) = (p.unit(), p.spot - Vec2::Y * 1.93 * p.unit());
                for i in 0..130 {
                    if with == "pull" && i == 10 {
                        p.bubble.say_and_hear(TALKS[4].0, TALKS[4].1, None);
                    }
                    if with == "pull" && i >= 50 {
                        pull(&mut p, from, 0.4 * u, i - 50);
                    }
                    p.tick(1.0 / 60.0, NOON.later(i as f64 / 60.0));
                    if p.words().is_some() && i % 3 == 0 {
                        let n = covered(&mut p);
                        if p.bubble.set.as_ref().is_some_and(|s| s.1 == Side::Down) {
                            assert!(n[1] == 0, "size {size}, {with} with the edge at {sky}, picture {i}: {n:?} pixels");
                            seen += 1;
                        }
                    }
                }
            }
            assert!(seen > 60, "{with}: {seen}");
        }
    }

    /// The page draws with fewer pixels where that takes too long, or it is carried to a finer screen: in the middle of a sentence.
    #[test]
    fn on_other_pixels_its_box_still_fits_its_words() {
        let mut other = Vec::new();
        for (words, reply) in TALKS {
            for (from, to) in [(2.0, 1.5), (2.0, 1.0), (1.0, 1.25), (1.0, 2.0)] {
                // Said on one kind of screen and seen on another; and on that all the time.
                let [mut b, mut c] = [from, to].map(|first: f32| {
                    let mut b = Bubble::default();
                    if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, None) }
                    let show = |b: &mut Bubble, s: f32| {
                        let mut c = Canvas::new((350.0 * s) as usize, (320.0 * s) as usize);
                        b.draw(&mut c, &Cam::new(175.0 * s, 300.0 * s, 100.0 * s, 0.1), 2.05, s);
                        c
                    };
                    b.step(0.6);
                    show(&mut b, first);
                    b.step(0.6);
                    let c = show(&mut b, to);
                    (b, c)
                });
                let size = |b: &(Bubble, Canvas)| b.0.set.as_ref().unwrap().0.half * 2.0 / to;
                if b.1.px.iter().ne(c.1.px.iter()) {
                    other.push(format!("{words} from {from} to {to}: {} instead of {}", size(&b), size(&c)));
                }
                // Nor does it pop up once more for that.
                b.0.step(0.05);
                c.0.step(0.05);
                assert_eq!((b.0.born, b.0.pace()), (c.0.born, c.0.pace()));
            }
        }
        assert!(other.is_empty(), "{other:#?}");
    }

    /// With the whole screen round it, its words hang above its head: not beside it, not over its belly and its beak, and they
    /// do not go from one place to another in the middle of a sentence. Not even at midnight, when it speaks while it hops.
    #[test]
    fn in_the_open_it_hangs_above_the_head() {
        let day = Now { unix: 1.77e9, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 };
        let night = Now { hour: 0, month: 1, day: 1, ..day };
        let talks = ["hello", "back", "give", "madeup", "peek", "here", "egg", "leave", "bye", "sit", "low", "brood", "sleep"];
        let once = talks.map(|n| (n, "")).into_iter().chain(crate::acts::big::all().map(|w| ("big", w))).map(|a| (a, 0, 7));
        let midnight = (0..3).flat_map(|size| (7..13).map(move |seed| (("midnight", ""), size, seed)));
        for ((name, with), size, seed) in once.chain(midnight) {
            let now = if name == "midnight" { night } else { day };
            let mut p = Pet::new(seed, now);
            p.settings.size = size;
            p.memory.born = 1.7e9;
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
            p.spot = Vec2::new(960.0, 700.0);
            p.come_home();
            p.home = p.spot;
            p.play(crate::acts::by_name(name, with).unwrap(), 0.0);
            for i in 1..450 {
                p.tick(1.0 / 30.0, now.later(i as f64 / 30.0));
                if p.words().is_some() && i % 3 == 0 {
                    p.frame();
                    let at = p.bubble.set.as_ref().map(|s| s.1);
                    assert!(at.is_none_or(|a| a == Side::Up), "{name} {with}, size {size}, seed {seed}, {:.1} s: {at:?}, {:?}", i as f32 / 30.0, p.words());
                }
            }
        }
    }

    /// A page on a telephone (crates/web), or a desktop: how wide it is, how far down its ground, how many pixels a duck unit has,
    /// and how many in a game, where all of the stage has to be seen.
    #[derive(Clone, Copy, Debug)]
    struct Screen(f32, f32, f32, f32);
    const PHONES: [Screen; 4] =
        [Screen(390.0, 785.0, 130.0, 60.0), Screen(360.0, 681.0, 119.0, 55.4), Screen(360.0, 581.0, 80.0, 40.2), Screen(390.0, 605.0, 105.0, 55.2)];
    /// Low ones: there the stage is so small that a bubble before the belly hides most of it.
    const LOW: [Screen; 4] =
        [Screen(360.0, 541.0, 80.0, 32.5), Screen(375.0, 494.0, 80.0, 27.0), Screen(360.0, 501.0, 80.0, 27.0), Screen(320.0, 509.0, 80.0, 28.0)];
    const DESK: Screen = Screen(1600.0, 860.0, 100.0, 100.0);

    /// The duck on a screen, as the program around it keeps it there.
    struct There(Pet, Screen, f64);

    impl There {
        fn new() -> Self {
            There(Pet::new(7, NOON), DESK, 0.0)
        }
        /// Another day, on this one.
        fn go(&mut self, on: Screen, seed: u64) {
            let p = &mut self.0;
            p.present();
            (p.now, p.rest, p.bubble, p.rng) = (NOON, None, Bubble::default(), crate::util::Rng::new(seed));
            (p.mood, p.memory, p.brain) = (crate::mood::Mood::new(NOON), Default::default(), Default::default());
            p.memory.born = 1.7e9;
            p.letters = if on.0 < 1000.0 { 0.85 } else { 0.0 };
            p.areas = vec![Area { x: 0.0, y: 0.0, w: on.0, h: on.1, scale: on.2 / 100.0 }];
            p.spot = Vec2::new(on.0 * 0.66, on.1);
            p.play(crate::acts::by_name("idle", "").unwrap(), 0.0);
            p.rest = None;
            p.come_home();
            p.home = p.spot;
            (self.1, self.2) = (on, 0.0);
        }
        fn tick(&mut self) {
            let (p, on) = (&mut self.0, self.1);
            p.areas[0].scale = if p.stage().is_some() { on.3 } else { on.2 } / 100.0;
            self.2 += 1.0 / 60.0;
            p.tick(1.0 / 60.0, NOON.later(self.2));
        }
        /// A line of its menu, or a button of the page. That takes it home out of a game in one leap.
        fn choose(&mut self, id: u32) {
            let (p, page) = (&mut self.0, self.1.0 < 1000.0);
            let staged = p.stage().is_some();
            p.command(id);
            if page && staged && matches!(p.doing(), "idle" | "gloom") {
                p.play(Box::new(crate::acts::leap::Leap::new(None)), 0.12);
                p.bubble.hush();
            }
        }
        /// Where its bubble hangs in the picture that people see now.
        fn side(&mut self) -> Option<Side> {
            self.0.frame();
            self.0.words()?;
            self.0.bubble.set.as_ref().map(|s| s.1)
        }
    }

    /// People turn its clock in the middle of a game, by any of the buttons and at any moment, also while its stage is being rolled
    /// up already: what it says to that hangs where it does without a game, above its head, and stays there.
    #[test]
    fn out_of_a_game_it_speaks_where_it_always_does() {
        use crate::menu::id::{CATCH, DAYS, EVE, EVENING, HOURS, MORNING, NOW, ROPE};
        let (mut duck, mut bad, mut said) = (There::new(), Vec::new(), 0);
        // So long after the stage has begun; below zero: after the cross has been pressed.
        let moments = [0.05f32, -0.2, 0.7, -0.5, 1.3, -1.4, 4.0];
        let mut nth = 0;
        for on in PHONES.into_iter().chain([DESK]) {
            for game in [0, ROPE, CATCH] {
                for what in [HOURS, DAYS, EVENING, MORNING, EVE, NOW] {
                    for _ in 0..if game == 0 { 1 } else { 2 } {
                        nth += 1;
                        let when = moments[nth % moments.len()];
                        duck.go(on, nth as u64);
                        if what == NOW {
                            duck.choose(MORNING);
                            (0..300).for_each(|_| duck.tick());
                        }
                        if game > 0 {
                            duck.choose(game);
                            assert!((0..600).any(|_| {
                                duck.tick();
                                duck.0.stage().is_some()
                            }));
                            let played = if when > 0.0 { when } else { 4.0 };
                            (0..(played * 60.0) as usize).for_each(|_| duck.tick());
                            if when < 0.0 {
                                let (size, p) = (duck.0.stage().unwrap(), &mut duck.0);
                                let cross = Vec2::new(size.x * 0.5 - if game == ROPE { 0.24 } else { 0.32 }, 2.24);
                                p.pointer(Pointer::Down(p.spot + cross * Vec2::new(1.0, -1.0) * p.unit()));
                                p.pointer(Pointer::Lost);
                                (0..(-when * 60.0) as usize).for_each(|_| duck.tick());
                            }
                        }
                        let (staged, was) = (duck.0.stage().is_some(), duck.0.words().map(str::to_string));
                        duck.choose(what);
                        let mut sides = Vec::new();
                        for i in 0..100 {
                            duck.tick();
                            if duck.0.words().is_some() && duck.0.words() != was.as_deref() && (sides.is_empty() || i % 6 == 0) {
                                sides.push(duck.side());
                            }
                        }
                        said += !sides.is_empty() as i32;
                        if sides.iter().any(|s| *s != Some(Side::Up)) {
                            bad.push(format!("{on:?}, game {game}, {what} at {when} (a stage: {staged}): {sides:?}"));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} of {said}: {bad:#?}", bad.len());
        // (After three hours it has nothing to say. It shows how it is.)
        assert!(said >= nth as i32 * 5 / 6, "{said} of {nth}");
    }

    /// The first words of a game hang above its head or beside it. On a low telephone, where there is no room for that, they are not
    /// said: before its belly they would hide its feet, the rope, and the line on the ground that tells people how it is played.
    #[test]
    fn the_first_words_of_a_game_stay_off_the_belly() {
        let (mut duck, mut bad) = (There::new(), Vec::new());
        for on in PHONES.into_iter().chain(LOW).chain([DESK]) {
            let (mut said, mut all) = (0, 0);
            for (name, with) in [("rope", "game"), ("catch", "")] {
                for seed in 0..7 {
                    duck.go(on, seed);
                    // (Whoever skips for the first time gets to read what to do on a sign, and the duck says nothing to that.)
                    duck.0.memory.jumps = 200;
                    duck.0.play(crate::acts::by_name(name, with).unwrap(), 0.0);
                    all += 1;
                    let mut seen = Vec::new();
                    for i in 0..330 {
                        duck.tick();
                        let words = duck.0.words().is_some();
                        if words && (seen.is_empty() || i % 8 == 0) {
                            let side = duck.side();
                            seen.push(side);
                            // Not over the line on the ground, nor over the edge of the stage below that.
                            let feet = duck.0.spot.y - duck.0.corner().y;
                            let low = around(duck.0.frame().body).bubble.map_or(0.0, |b| b.hi.y);
                            if side == Some(Side::Down) || side.is_some() && low > feet {
                                bad.push(format!("{on:?}, {name}, {:.2} s: {side:?}, down to {:.0} below its feet, {:?}", i as f32 / 60.0, low - feet, duck.0.words()));
                            }
                        }
                    }
                    said += seen.iter().any(|s| s.is_some()) as i32;
                }
            }
            if on.3 > 50.0 && said < all {
                bad.push(format!("{on:?}: it says only {said} of {all}"));
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
    }

    /// What it says when it has talked back hangs where it can stay: in a moment the stage of a game comes, or is there already. As soon as
    /// the first letter can be read it does not go anywhere else.
    #[test]
    fn what_it_says_on_its_way_into_a_game_stays_where_it_is() {
        use crate::acts::together::says_no;
        let (mut duck, mut bad, mut said) = (There::new(), Vec::new(), std::collections::HashSet::new());
        let desks = (0..3).map(|size| (DESK, size));
        for (on, size) in desks.chain(PHONES.map(|on| (on, 1))) {
            for (game, with) in [("rope", "game"), ("catch", "")] {
                // (Four of each: that is as many lines as each of them has.)
                for (how, nth) in ["will not", "bargains", "feet", "peeks", "deaf", "deflates"].into_iter().flat_map(|how| (0..4).map(move |n| (how, n))) {
                    duck.go(on, nth);
                    duck.0.settings.size = size;
                    (0..12).for_each(|_| duck.tick());
                    let only = !matches!(how, "peeks" | "deaf" | "deflates");
                    if only {
                        duck.0.play(crate::acts::by_name(game, with).unwrap(), 0.35);
                        assert!(says_no(&mut duck.0, how));
                    } else {
                        duck.0.play(crate::acts::by_name("balk", &format!("{how},{game}")).unwrap(), 0.35);
                    }
                    let mut was: Option<(String, Side)> = None;
                    for i in 0..if only { 120 } else { 230 } {
                        duck.tick();
                        // (Fifteen pictures a second, as on a slow computer.)
                        let Some(side) = (i % 4 == 0).then(|| duck.side()).flatten() else { continue };
                        let b = &duck.0.bubble;
                        if was.as_ref().is_none_or(|w| w.0 != b.words) {
                            was = Some((b.words.clone(), side));
                            said.insert(b.words.clone());
                        }
                        if b.t > FIRST && b.born > 0.0 {
                            bad.push(format!("{on:?}, size {size}, {how} before {game}, {:.2} s: 「{}」 from {:?} to {side:?}", i as f32 / 60.0, b.words, was.as_ref().unwrap().1));
                            break;
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
        assert!(said.len() >= 24, "{}: {said:?}", said.len());
    }

    /// The same on telephones for as long as they do something together: the ceiling is a button of the page, or a card.
    const CARDS: [Screen; 5] =
        [Screen(390.0, 486.0, 130.0, 60.0), Screen(360.0, 394.0, 119.4, 55.4), Screen(390.0, 312.0, 104.7, 55.2), Screen(360.0, 298.0, 80.0, 40.2), Screen(320.0, 260.0, 80.0, 28.0)];

    /// Under a low ceiling it leaps into its tub, and there is no room for a bubble above its head any more. By then people have read what it
    /// says: it does not open once more before its belly for the rest of its time.
    #[test]
    fn words_that_have_been_read_do_not_open_again_somewhere_else() {
        use crate::acts::together::DEEDS;
        let (mut duck, mut bad, mut said) = (There::new(), Vec::new(), 0);
        for on in CARDS.into_iter().chain([PHONES[0], DESK]) {
            for deed in DEEDS {
                for nth in 0..3 {
                    duck.go(on, nth);
                    duck.0.means = if on.0 < 1000.0 { crate::pet::Means::Touch } else { crate::pet::Means::Desk };
                    duck.0.play(crate::acts::by_name("do", deed.name).unwrap(), 0.3);
                    let mut was: Option<(String, Side, f32)> = None;
                    for i in 0..2700 {
                        duck.tick();
                        // (What it says when that is over, and it brings them something from the pond, is no part of it.)
                        if i > 60 && duck.0.together().is_none() {
                            break;
                        }
                        // (A picture now and then is enough to see where they hang.)
                        let Some(side) = (duck.0.words().is_some() && i % 4 == 0).then(|| duck.side()).flatten() else { continue };
                        let b = &duck.0.bubble;
                        match &mut was {
                            Some(w) if w.0 == b.words && b.t > w.2 => {
                                if w.1 != side {
                                    bad.push(format!("{on:?}, {} {nth}, {:.2} s: 「{}」 from {:?} to {side:?}; it has stood for {:.2} of {:.2} s", deed.name, i as f32 / 60.0, b.words, w.1, b.t, b.len));
                                }
                                (w.1, w.2) = (side, b.t);
                            }
                            _ => {
                                said += 1;
                                was = Some((b.words.clone(), side, b.t));
                            }
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} of {said}: {bad:#?}", bad.len());
        assert!(said > 200, "{said}");
    }

    /// The page shows it smaller while it plays. Its letters are set for that at once, but the duck takes a moment to get there, and the
    /// bubble goes along with it: at no moment it is all at once another one.
    #[test]
    fn it_gets_smaller_together_with_the_duck() {
        for (on, every) in [(Screen(1600.0, 860.0, 162.0, 100.0), 1), (Screen(1600.0, 860.0, 194.0, 100.0), 1), (PHONES[0], 1), (PHONES[3], 1), (PHONES[3], 4), (PHONES[0], 4)] {
            // (Every fourth picture, as on a slow computer: there the duck can be as small as it gets before the next one is drawn.)
            for how in ["peeks", "deflates"] {
                let mut duck = There::new();
                duck.go(on, 0);
                (0..12).for_each(|_| duck.tick());
                duck.0.play(crate::acts::by_name("balk", &format!("{how},rope")).unwrap(), 0.35);
                let (mut was, mut turns): (Option<(String, f32, f32)>, _) = (None, 0);
                for i in 0..240 {
                    duck.tick();
                    if i % every != 0 || duck.side().is_none() {
                        continue;
                    }
                    let (b, unit) = (&duck.0.bubble, duck.0.unit());
                    let wide = (b.place.unwrap().1 * b.set.as_ref().unwrap().0.half).x * 2.0;
                    // (While it pops up it swings by itself.)
                    if let Some((_, w, u)) = was.filter(|w| w.0 == b.words && b.t - b.born > POP && b.len - b.t > GO) {
                        assert!(wide > w * (unit / u).min(1.0) - 3.0 && wide < w + 3.0, "{on:?}, {how}, picture {i}: its words were {w} wide and are {wide}, the duck goes from {u} to {unit}");
                        turns += (unit < 0.98 * u) as usize;
                    }
                    was = Some((b.words.clone(), wide, unit));
                }
                assert!(turns > 4 / every, "{on:?}, {how}: it says nothing while it gets smaller");
                // And there it is as it would have been from the beginning.
                assert_eq!(duck.0.bubble.before, None);
            }
        }
    }

    #[test]
    fn half_a_face_at_the_edge_of_the_screen_stays_free() {
        for (u, s) in [(60.0, 0.85), (74.0, 1.0), (100.0, 1.0), (134.0, 1.0), (268.0, 2.0)] {
            // The edge is on this side, the duck so far behind it, and so much sky is above its curl (see acts/edge.rs).
            for (side, out, sky) in [(1.0f32, 0.5, 9.0), (1.0, 1.1, 9.0), (-1.0, 0.5, 9.0), (-1.0, 1.1, 9.0), (1.0, 1.1, 0.05), (-1.0, 1.1, 0.05)] {
                // A small duck in the upper corner has no room for that: there a long sentence covers a bit of its beak.
                for (words, reply) in TALKS.into_iter().filter(|t| sky > 1.0 || u >= 100.0 || t.0.len() < 40) {
                    let mut b = Bubble::default();
                    if reply.is_empty() { b.say(words) } else { b.say_and_hear(words, reply, None) }
                    b.step(1.0);
                    let top = 1.95;
                    let feet = Vec2::new(if side > 0.0 { 3.2 } else { 1.2 }, (top + b.height() * s / u).max(3.1)) * u;
                    let mut c = Canvas::new((4.4 * u) as usize, (feet.y + 0.45 * u) as usize);
                    let edge = feet.x - side * out * u;
                    let (left, right) = if side > 0.0 { (-9.0 * u, edge) } else { (edge, 9.0 * u) };
                    b.within(left, feet.y - (top + sky) * u, right);
                    b.draw(&mut c, &Cam::new(feet.x, feet.y, u, 0.1), top, s);
                    let body = around(&c).bubble.unwrap();
                    // From above its eye to its beak.
                    let face = Rect::around(Vec2::new(edge - side * 0.35 * u, feet.y - 0.92 * u), Vec2::new(0.35, 0.27) * u);
                    let what = format!("{words} at {u}, {side} {out} {sky}: {body:?}, {face:?}");
                    let behind = |i: usize| !(left..right).contains(&((i % c.w) as f32 + 0.5));
                    assert!((0..c.px.len()).all(|i| c.px[i][3] == 0 || !behind(i)), "{what}");
                    assert!(body.shared(face) == 0.0, "{what}");
                    // It hangs above the curl, unless there is no room: at the upper edge, or for much to say in a small picture.
                    let Some((_, at, _)) = b.set else { unreachable!() };
                    let (tip, _) = b.place.unwrap();
                    assert!((left..right).contains(&tip.x) && (at != Side::Up || (edge - tip.x).abs() < 30.0 * s), "{what}: {tip}");
                    assert!(at == Side::Up || sky < 1.0 || u < 100.0, "{what}: {at:?}");
                }
            }
        }
    }

    #[test]
    fn its_words_come_letter_by_letter() {
        for (words, reply) in TALKS {
            let (b, _) = shown(words, reply, 0.01, 300, 120, 150.0);
            let face = b.face.unwrap();
            let dark = |c: &Canvas| c.px.iter().map(|p| 255 - p[0] as usize).sum::<usize>();
            let mut last = dark(&face.bare);
            for t in [0.05, 0.14, 0.25, 0.40, 0.6, 0.8] {
                let now = face.talks(t).map_or(dark(&face.px), |c| dark(&c));
                assert!(if t < FIRST { now == last } else { now >= last }, "{words}: {t}");
                last = now;
            }
            assert!(face.talks(FIRST + TALK + HOP).is_none() && dark(&face.px) > dark(&face.bare));
        }
        for t in [0.05, 0.6, 0.95] {
            assert_eq!(shown("嘎，嘎嘎嘎嘎嘎嘎嘎嘎嘎嘎嘎嘎！", "", t, 300, 120, 150.0).0.pace(), if t > 0.9 { 0.0 } else { 60.0 });
        }
    }
}
