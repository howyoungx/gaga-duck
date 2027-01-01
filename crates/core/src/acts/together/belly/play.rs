//! Drawing it together, from the crayon behind its back to the last word about it.
use super::face::{self, Face, Look};
use crate::acts::gloom::Skin;
use crate::acts::keys::{k, osc, wings};
use crate::acts::together::ink::{Ink, Pen, CRAYON};
use crate::acts::together::nudge::{Nudge, Wait};
use crate::acts::together::{find, lines, Both};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::look::NECK;
use crate::fx::Bit;
use crate::mien;
use crate::pet::{Ask, Means, UNITS};
use crate::pose::{Pose, Wing};
use crate::props::board::Board;
use crate::props::crayon;
use crate::reach::Reach;
use crate::rig::{Cam, Dot, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth, Wob};
use glam::{vec2, vec3, Vec2, Vec3};
use std::cell::OnceCell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

/// What goes on, one after the other. (What is left out for those who are tired of it, or when nobody has come, `after` knows.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    /// It has a crayon behind its back. Out with it, and a look at where people are to draw: its own beak is in the way.
    Fetches,
    /// It comes nearer. The crayon does not wait for anybody: two eyes, and it begins a mouth.
    Nearer,
    /// Their turn.
    Draw,
    /// Nobody has come. It draws the mouth itself. Its wing is too short for that: so its belly comes to the crayon.
    Alone,
    /// They have drawn until nothing was left of the crayon but a stump. It holds that up, looks at it, and at them; and its belly cannot wait
    /// for what its beak will say about that.
    Stump,
    /// It says what it thinks of that, and turns up its beak. Somebody answers. Who was that? Me.
    Judges,
    /// (Its belly wants to speak, and there is nothing on it that could: it swells, and stares. Then the crayon jumps up there by itself.)
    Chokes,
    Answers,
    Asks,
    Me,
    /// It claims something, and its belly wants to say something about that: a poke, and out it comes.
    Claims,
    Truth,
    /// Now its belly takes a deep breath, for something big. It throws its wings over it, and they are too short.
    Swells,
    Covers,
    /// Out it comes all the same.
    Tells,
    Ends,
    Goes,
}

/// What comes in between while they draw: one of these, once.
pub const TRICKS: [&str; 3] = ["suck", "feet", "doze"];
const SUCK: usize = 0;
const FEET: usize = 1;
const DOZE: usize = 2;

/// So large it gets when it comes nearer: then its belly is as large as this on the screen, however small people like the duck. And so
/// large a small one gets at most, and one on a telephone.
const NEAR: f32 = 1.35;
const MOST: f32 = 1.5;
/// So far its wings reach to both sides then (for each unit of its size): where the screen ends before that, it moves over. And its belly
/// needs room on each side for so many letters in a line, beyond the end of a mouth that has got so far over there: else they would hang over
/// that. (But on a narrow screen it stays in the middle: so much of the width is there on each side.)
const WINGS: f32 = 1.10;
const WORDS: f32 = 7.0;
const MOUTH: f32 = 0.50;
const HALF: f32 = 0.48;
/// A screen that is not as wide as this (duck units) is one of a telephone. And when it lies there its spot is so far from the side of the screen
/// to which its beak points.
const PHONE: f32 = 4.0;
const BEAK: f32 = 1.25;
const UP: f32 = 4.0;
/// So high the top of its head is (for each unit of its size); and a bubble above that takes so much more (pixels at 100%).
const CROWN: f32 = 2.05;
const SKY: f32 = 70.0;
/// Between two sentences (seconds), and a little more where nobody has poked its belly.
const APART: f32 = 2.0;
const BY_ITSELF: f32 = 2.4;
/// So long the truth stands there.
const TOLD: f32 = 1.9;
/// So far they have to draw, all in all (pixels at 100%): whoever only clicks has not begun.
const LEAST: f32 = 3.0;
/// So long after they have lifted the crayon it is taken for done (seconds); at so many strokes, or pixels at 100%, it surely is.
const DONE: f32 = 1.5;
const STROKES: usize = 3;
const PIXELS: f32 = 120.0;
/// Where the hand is quick its line goes on so far the way that it has come (part of the way to where the hand is now).
const BEND: f32 = 0.4;
/// So many pixels at 100% are more than a dot: that may stay on its belly.
const MARKS: f32 = 12.0;
/// And with so many strokes, or so many pixels, its belly is full.
const MANY: usize = 10;
const MUCH: f32 = 550.0;
/// The crayon is as short as it gets after so many pixels.
const WAX: f32 = 900.0;
/// They may draw for so long (seconds): then the next time that they lift the crayon it is done, however soon they come back with it.
const LONG: f32 = 20.0;
/// So long after somebody has only clicked it has a word about that (seconds); and then the crayon shows what else could be done here.
const DOTTED: f32 = 0.80;
/// While its belly has the word a press on that is a tickle, as ever. A hand that has gone on so far without letting go draws (pixels at
/// 100%): one with a mouse, and a finger. (A click hardly moves a mouse by three, and Windows itself calls it dragging from four on. A
/// finger rolls while it presses: telephones allow it eight to ten.)
const SLIDE: [f32; 2] = [5.0, 10.0];
/// Whether a hand that has just come down is going to draw or to poke is not known before it has slid that far, or has been there for so long
/// (seconds). Until then it does not go on to where nobody could draw.
const UNSURE: f32 = 0.35;
/// The crayon has been put away by then: so soon it is in their hand all the same (seconds). They lift it, and it stays there for a moment,
/// for whoever only sets it down anew; then its wing comes for it. And so much later all goes on that has waited for that.
const LEAPS: f32 = 0.05;
const LINGERS: f32 = 0.30;
const RESTS: f32 = 0.55;
/// For so long it waits for their hand in one round, all in all (seconds): then the crayon is taken out of that, a slide is a tickle again, and it
/// comes to its end. But as often as its belly has asked for more they get at least so much of that, and wax for so many pixels at 100%:
/// what it asks for can be done.
const WAITS: f32 = 15.0;
const GIVES: f32 = 4.0;
const SPARE: f32 = 300.0;
/// So often its beak has had enough of that; after that they draw without a word. And so long what its belly says to that stands there.
const TRADES: u32 = 3;
const READS: f32 = 2.0;
/// The same where nobody could draw in what follows: people have to hear that, and to get there with their hand.
const ASKS: f32 = 4.0;
/// So high on its belly is what people draw there, as a rule (at rest).
pub const MIDDLE: f32 = 0.30;
/// So far it bends over its belly to cover that: its shoulders come to the front, and from there its wings go down to it.
pub const BENDS: f32 = 0.45;
/// When its mouth gets out from under its wings (`Beat::Covers`, seconds), and on which side; and so long after that they are on their way
/// there.
const LEAKS: [(f32, f32); 2] = [(1.45, -1.0), (3.60, 1.0)];
const CHASES: f32 = 0.55;
/// And so far its belly leans over to that side meanwhile (duck units).
const LEANS: f32 = 0.18;
/// A wing that goes for what is on its belly at this height, to cover it while it bends over that (`BENDS`): from its shoulder, at the edge
/// of its body, down to the middle, with one edge up. Only its tip does not get there. `m`: 1 the one on the right of the picture, -1 the
/// other; `g`: how large the duck is; `full`: how round its belly is just now (see `round`), for the wing lies on that and not in it.
pub fn over_it(m: f32, high: f32, g: f32, full: f32, grip: f32) -> Reach {
    let to = vec3(0.20 * m, high + 0.22, 0.80 + 0.30 * full);
    Reach { to: to * g, along: vec3(-0.9 * m, 0.0, 0.1), out: vec3(0.0, -0.7, 0.7), round: 0.2 * full, grip }
}
/// So round its belly is in this pose: blown up, or after a meal (that is in its breath, see pet.rs).
pub fn round(p: &Pose) -> f32 {
    p.belly + MEAL * p.breath
}
const MEAL: f32 = 0.085;
/// How far eyes are shut that began to blink so long ago (seconds), those of its belly and its own.
pub fn blink(t: f32) -> f32 {
    hold(t, 0.20, 0.05, 0.08)
}
/// Its own eyes are shut so far, and nothing else in its face moves with them: not its brows, and not its beak.
pub fn blinks(p: &mut Pose, shut: f32) {
    p.face.eye.iter_mut().for_each(|e| *e = e.mix(e.shut(), shut));
}
/// A quick hand is seen in a few places only, far from one another. Between two of them (`from`, `to`) its line sets out as it has come
/// (`way`), so that a ring has no corners; where the hand turns back it has one. Gives the places on the way, and in `way` how it goes on
/// from there. `px`: how large a pixel is at 100%.
fn bends(from: Vec2, to: Vec2, way: &mut Vec2, px: f32) -> impl Iterator<Item = Vec2> {
    let by = to - from;
    let bent = by.length() > 8.0 * px && way.dot(by) > 0.5 * by.length();
    let over = if bent { from + *way * BEND * by.length() } else { (from + to) * 0.5 };
    *way = (*way * 6.0 * px + (to - over)).normalize_or(*way);
    let n = (by.length() / (6.0 * px)).ceil().clamp(1.0, 24.0);
    (1..=n as usize).map(move |i| i as f32 / n).map(move |k| from.lerp(over, k).lerp(over.lerp(to, k), k))
}
/// A line that comes back to where it has begun, and goes around something: a ring, as round as a hand draws one.
fn round_about(line: &[Vec2]) -> bool {
    let mid = line.iter().sum::<Vec2>() / line.len().max(1) as f32;
    let far = line.iter().map(|p| p.distance(mid)).sum::<f32>() / line.len().max(1) as f32;
    let even = line.iter().all(|p| (0.55..1.5).contains(&(p.distance(mid) / far.max(1e-4))));
    // (Around its middle, all in all. A little may be missing where the two ends do not quite meet.)
    let turns = line.windows(2).map(|w| (w[0] - mid).angle_to(w[1] - mid)).sum::<f32>().abs();
    even && far > 0.03 && turns > 0.8 * std::f32::consts::TAU
}
/// The colours it gets one after the other, a new one for every day they do it; the last crayon has two.
const WAXES: [u32; 4] = [CRAYON.colour, 0x5E9BD6, 0xE98B4A, 0x6DBB9B];

/// The crayon: where it is, and what it does there.
struct Stick {
    /// It comes out in this wing (0: on the right of the picture, 1: on the left).
    wing: usize,
    /// Whoever comes down so near to it takes it (duck units): a finger is wide.
    near: f32,
    /// Its tip on the stage; and how it is turned: the way from there to its other end, from upright to the right (radians).
    at: Vec2,
    turn: f32,
    sway: Wob,
    /// Its wing takes it from there (`at`, when that began).
    left: Vec2,
    /// The way its line goes just now (a direction).
    way: Vec2,
    /// 0: it is in its wing; 1: it goes by itself, or with their hand.
    free: f32,
    size: f32,
    /// So firmly its wing has hold of its far end, wherever that is.
    held: f32,
    /// It is being put away, for so long already. Below 0: not yet.
    away: f32,
    /// It has slipped out of the air (`Belly::falls`); and so much of its shadow is on the ground.
    fell: bool,
    shade: f32,
    /// It is away, and so far it looks out from there (0 to 1), on this side (1: the right of the picture, -1: the left).
    peeks: f32,
    out: f32,
    /// Where its tip is while it is in nobody's wing, on the stage. And the dot of its skin that it touches just now, or how much of the
    /// way to that it has gone (0 to 1).
    tip: Vec3,
    on: Option<(Dot, f32)>,
    /// So far it is behind the place where it draws (for each unit of the size of the duck).
    deep: f32,
    /// Its skin faces this way where it touches that. Zero: it does not.
    off: Vec3,
    /// Somebody has just taken it: so it was seen then, and so much of the way from there to their hand it still has to go (1 to 0); all of
    /// that takes so long (seconds). From behind its back that way goes over this place, around its side.
    from: Option<(crayon::At, Option<Vec3>, f32)>,
    takes: f32,
}

/// What people add to the face while its belly has the word. All else waits for that; and then the two of them have a word about it.
struct More {
    /// Their hand is at it just now (where: `Belly::hand`). They have done that before in this round.
    draws: bool,
    any: bool,
    /// So long ago they have lifted the crayon; and for so long all else has waited for their hand, in this round (seconds). So long it does
    /// that, and so far they may draw in all (pixels at 100%).
    rest: f32,
    kept: f32,
    may: f32,
    wax: f32,
    /// That is used up, and the crayon has been taken out of a hand that has not let go yet.
    held: bool,
    /// Nobody has said anything about the last stroke yet; that has come in this beat, and there all had been said.
    new: Option<(Beat, bool)>,
    /// How often its beak has had enough of that. Who has the word about it just now (1: its beak, 2: its belly), and for how long.
    trades: u32,
    turn: u32,
    since: f32,
    /// They press it already, but could not draw there until now: here their hand was then (on the stage), and there their line begins.
    from: Option<Vec2>,
    /// They have drawn where its words hung: those got out of the way, and nobody has read them.
    unread: bool,
    /// It says that there is no crayon left; and which line of that it was.
    hides: bool,
    line: usize,
    /// What waits had been said.
    said: bool,
    /// So much of all else stands still; and so much of that is for their hand (0 to 1).
    waits: f32,
    still: f32,
    /// So far a hand has to slide until it draws (duck units).
    far: f32,
    /// Its own time.
    t: f32,
}
impl Default for More {
    fn default() -> Self {
        More { draws: false, any: false, rest: 9.0, kept: 0.0, may: WAITS, wax: WAX, held: false, new: None, trades: 0, turn: 0, since: 0.0, from: None, unread: false, hides: false, line: 0, said: false, waits: 0.0, still: 0.0, far: 1.0, t: 0.0 }
    }
}
impl More {
    /// For their hand, and for a moment longer: they may set the crayon down once more.
    fn hand(&self) -> bool {
        self.draws || self.rest < RESTS
    }
    /// They have had their share, `drawn` so far.
    fn enough(&self, drawn: f32) -> bool {
        self.kept >= self.may || drawn >= self.wax
    }
}

/// A line that has only just been begun: its belly moves away under it for a moment longer.
struct Early {
    /// The lines from before that.
    before: Vec<Vec<Dot>>,
    /// Where their hand has been since (on the desktop, at 100%).
    path: Vec<Vec2>,
    /// Where each of its dots was laid down (pixels).
    there: Vec<Vec2>,
    /// So long it has been as large as it gets.
    still: f32,
    /// It was getting larger just then, or in the middle of something: that goes on when they have lifted the crayon.
    grows: bool,
}

pub struct Belly {
    pub both: Both,
    pub now: Beat,
    /// For so long this goes on, in its own time, and what that was a step ago; the first step of it is still to come.
    pub t: f32,
    pub was: f32,
    fresh: bool,
    /// Its sentence for this beat has been said. And so long nobody has said anything.
    said: bool,
    quiet: f32,
    /// So often it or its belly has said something so far.
    words: u32,
    /// How it is asked for by name, for the studio and for tests.
    with: String,
    knows: bool,
    tired: bool,
    /// What its belly was about to do when it had no mouth to do it with.
    then: Beat,
    /// Nobody has drawn anything.
    pub left: bool,
    /// The side its face turns to; its belly speaks on the other one.
    pub side: f32,

    pub face: Option<Face>,
    /// The mouth that it draws itself when nobody comes, all of it, and the place on its hip; and what was on its belly before that.
    own: Vec<Dot>,
    hip: Option<Dot>,
    others: Vec<Vec<Dot>>,
    /// What the crayon had begun there by itself when somebody took it, and how much of that is still there: it pales.
    lost: Option<(Face, f32)>,
    /// And the two feet that it adds to what they have drawn.
    steps: [Vec<Dot>; 2],
    /// The mouth that the crayon only begins, and how long ago it has begun it.
    bow: Vec<Dot>,
    ghost: Ink,
    demo: f32,
    /// How long ago it has begun to come nearer: by that its two eyes come, one after the other.
    eyed: f32,
    wax: [u32; 2],
    stick: Stick,
    wait: Wait,
    /// Where their hand draws; how long this stroke has been going on; how long nobody has drawn, how long ago they have begun.
    hand: Option<Vec2>,
    /// The line has only just been begun, and its belly still moves under it.
    early: Option<Early>,
    /// Where somebody has pinched it, and how long ago: whoever does that again there does not mean to draw.
    pinched: (Vec2, f32),
    stroke: f32,
    rest: f32,
    since: f32,
    /// How it was before this stroke: how many lines there were, how far they had drawn, and whether that was nothing.
    whole: (usize, f32, bool),
    /// It has dropped off, all is drawn meanwhile, and its belly wakes up first; and speaks. It sleeps on for a moment.
    naps: bool,
    /// They have had their turn: from now on nobody draws there.
    closed: bool,
    /// And what they add to it all the same, once it speaks.
    more: More,
    /// Somebody has only clicked, and so far to the right the dot is. What they could do has been said; and that this is its face, too.
    dot: Option<f32>,
    hinted: bool,
    faced: bool,
    /// How far they have drawn, in pixels at 100%, how much of that the last shiver was about, and how many of these there were.
    drawn: f32,
    felt: f32,
    shivers: u32,
    shiver: f32,
    /// It could not hold it any longer: so long ago.
    pub laughs: f32,
    /// What comes in between, and for how long that has been going on. Below 0: not yet.
    trick: usize,
    trick_t: f32,
    /// The beat, or what comes in between, that this step belongs to, and for how long that has been going on.
    part: (Beat, bool, u32),
    begun: f32,

    rounds: u32,
    claim: Option<usize>,
    /// What it has claimed is one of those for when nobody has come.
    waited: bool,
    poked: bool,
    told: u32,
    pub end: &'static str,
    /// Who speaks just now, for how long already, and for how long: its beak, its belly.
    voices: [(f32, f32); 2],
    pub look: Look,
    /// How large it is: how much of the way to its size here.
    pub big: f32,
    pub grown: f32,
    /// So far it is off its spot when it lies.
    pub off: f32,
    /// It lies there: so far it reaches to the left and to the right of its spot, and there is its back.
    pub lies: Option<[f32; 2]>,
    pub rump: f32,
    /// Somebody has a hand on its head, or has poked it: that much its wings are lower, for its face comes down to them.
    bows: f32,
    /// How much of the way its wings have gone to where they want to be, and how they strain there.
    pub cover: f32,
    strain: [f32; 2],
    /// Its mouth has slipped out from under them: to the left (-1) or to the right (1), and so far; and there they come after it. Which of
    /// its sentences it says there, and how many halves of that are out.
    slips: f32,
    leak: f32,
    chase: f32,
    big_one: usize,
    halves: u32,
    /// How round its belly is in the last picture.
    full: f32,
    /// What it looks like, without what is only added to that.
    held: Pose,
    pub soft: f32,
    /// How high the top of its head is, if it does not stand.
    pub low: f32,
    /// How it lies flat, and what it has to do with the floor there.
    pub skin: Option<Skin>,
    pub flat: Option<Pose>,
    /// The face on its belly is no longer its own: from now on that is drawn by itself.
    marked: bool,
    /// What stays on it if it is called away now (`Belly::keeps`); and there was one from the last time, and that is gone now.
    kept: Option<Rc<Face>>,
    anew: bool,
    pub packs: f32,
    /// The sheet that it draws people on: how much of it is there, how far it has come from behind its back, how far it is turned to them,
    /// how it shakes; how far up the crayon is behind that, and whether people play with a finger; and how far its wings have got around
    /// it, or one of them before its beak.
    pub paper: OnceCell<Board>,
    pub sheet: f32,
    pub comes: f32,
    pub pen: f32,
    pub finger: bool,
    pub turned: f32,
    pub rubs: f32,
    pub holds: f32,
    pub shush: f32,
}

impl Belly {
    pub fn new(with: &str) -> Self {
        Belly {
            both: Both::new("belly", with), now: Beat::Fetches, t: 0.0, was: -1.0, fresh: true, said: false, quiet: 9.0, words: 0, with: with.to_string(),
            knows: false, tired: false, then: Beat::Draw, left: true, side: -1.0, face: None, own: Vec::new(), hip: None, others: Vec::new(), lost: None, steps: [Vec::new(), Vec::new()], bow: Vec::new(), ghost: Ink::default(), demo: 99.0, eyed: 0.0, wax: [CRAYON.colour; 2],
            stick: Stick { wing: 0, near: 0.30, at: Vec2::ZERO, turn: 3.3, sway: Wob::default(), left: Vec2::ZERO, way: Vec2::ZERO, free: 0.0, size: 0.0, held: 0.0, away: -1.0, fell: false, shade: 0.0, peeks: 0.0, out: 1.0, tip: Vec3::ZERO, on: None, deep: 0.0, off: Vec3::ZERO, from: None, takes: SLIDES }, wait: Wait::default(), hand: None, early: None, pinched: (Vec2::ZERO, 9.0), stroke: 0.0,
            whole: (0, 0.0, true), naps: false, closed: false, more: More::default(), dot: None, hinted: false, faced: false,
            rest: 0.0, since: 0.0, drawn: 0.0, felt: 0.0, shivers: 0, shiver: 0.0, laughs: 9.0, trick: usize::MAX, trick_t: -1.0, part: (Beat::Fetches, false, 0), begun: 0.0, rounds: 0, claim: None, waited: false,
            poked: false, told: 0, end: "", voices: [(9.0, 0.0); 2], look: Look::default(), big: 0.0, grown: 1.0, off: 0.0, lies: None, rump: 0.0, bows: 0.0, cover: 0.0, strain: [0.0; 2], full: 0.5,
            held: Pose::default(), soft: 0.06, low: 0.0, skin: None, flat: None, marked: false, packs: 0.0, paper: OnceCell::new(), sheet: 0.0,
            turned: 0.0, rubs: 0.0, holds: 0.0, shush: 0.0,
            kept: None, anew: false, slips: 0.0, leak: 0.33, chase: 0.0, big_one: 0, halves: 0, comes: 0.0, pen: 0.0, finger: false,
        }
    }
    pub fn goes(&mut self, to: Beat) {
        (self.now, self.t, self.fresh, self.said, self.poked) = (to, 0.0, true, false, false);
    }
    /// That moment of this beat has just come.
    pub fn at(&self, x: f32) -> bool {
        self.t >= x && self.was < x
    }
    /// How large it is now.
    pub fn size(&self) -> f32 {
        lerp(1.0, self.grown, self.big)
    }
    /// Its belly has a pen on it, or could have.
    fn draws(&self) -> bool {
        !self.closed && match self.now {
            Beat::Nearer => self.t > 0.3,
            Beat::Draw | Beat::Alone => true,
            // (It has not said anything yet: whoever goes on now goes on. And whoever sees that a mouth is missing may draw it.)
            Beat::Judges => !self.said,
            Beat::Chokes => self.t < JUMPS,
            _ => false,
        }
    }

    /// Its belly has the word, and lies open before them: whoever slides over it adds something. (Not while its wings are over it or nobody sees
    /// it, not with a stump, and not when all this has waited long enough.)
    fn takes_more(&self) -> bool {
        let there = match self.now {
            Beat::Judges => self.said,
            Beat::Answers | Beat::Asks | Beat::Me | Beat::Claims | Beat::Truth => true,
            Beat::Tells => self.said && self.cover < 0.1,
            Beat::Ends => match self.end {
                "hiccup" => true,
                "hush" => self.held.yaw.abs() < 0.2,
                _ => false,
            },
            _ => false,
        };
        there && !self.more.enough(self.drawn) && self.face.as_ref().is_some_and(|f| !f.lines.full())
    }
    /// A hand has only just come down on it, and that may become a line.
    fn may_draw(&self, c: &Ctx) -> bool {
        self.takes_more() && c.hand.hold.as_ref().is_some_and(|h| h.region == Region::Belly && h.time < UNSURE)
    }
    /// It is the turn of what the two of them have to say about a new stroke: when what was being said has been said.
    fn due(&self) -> bool {
        let Some((beat, said)) = self.more.new else { return false };
        match self.now {
            // (Nobody has heard a word from its belly yet: that wakes it up. If there is something on it that could speak.)
            Beat::Judges => self.said && !self.dumb(),
            Beat::Claims => !self.said,
            // (What hung there while they drew has been read by now, if it could be seen. Who that was is a question that its beak has: first
            // there is an answer to that.)
            Beat::Answers | Beat::Me | Beat::Truth => self.said && (self.quiet >= TOLD || beat == self.now && said && !self.more.unread),
            Beat::Tells => self.said,
            Beat::Ends => true,
            _ => false,
        }
    }
    /// What comes after this is nothing that anybody could draw on.
    fn shuts(&self) -> bool {
        matches!(self.now, Beat::Tells | Beat::Ends) || self.now == Beat::Truth && self.rounds + 1 >= self.all()
    }
    /// So often the two of them talk about what it claims.
    fn all(&self) -> u32 {
        if self.tired { 1 } else { 2 }
    }
    /// All of it waits: for their hand, or for what those two have to say about that.
    fn waits_now(&self) -> bool {
        self.more.hand() || self.more.turn > 0 || self.due()
    }

    // ---- who says what ----

    /// Its beak says one of these, and moves while it does. False: something else was said just now.
    pub fn beak(&mut self, c: &mut Ctx, occasion: &str) -> bool {
        let yes = self.both.recite(c, occasion);
        if yes {
            self.heard(c, 0);
        }
        yes
    }
    /// And this says its belly.
    pub fn belly(&mut self, c: &mut Ctx, occasion: &str) -> bool {
        self.belly_from(c, occasion, -self.side)
    }
    /// The same from a certain side (`Ctx::mutter`).
    pub fn belly_from(&mut self, c: &mut Ctx, occasion: &str, side: f32) -> bool {
        let yes = self.both.mutter(c, occasion, side);
        if yes {
            self.heard(c, 1);
        }
        yes
    }
    fn heard(&mut self, c: &mut Ctx, who: usize) {
        // (Is there no sky above its head for a bubble, that would hang before its belly: and there people are to draw, and to see who speaks.
        // Then it hangs beside its head, where that turns to; or on the other side, if the screen ends there.)
        if who == 0 && c.spot.y - c.area.y < CROWN * self.grown * c.unit + SKY * c.area.scale {
            c.bubble.no_sky((self.side < 0.0) == (c.free(self.side) > 3.0));
        }
        let long = c.bubble.words().map_or(0, |w| w.chars().filter(|c| !"。！？…，".contains(*c)).count()) as f32;
        self.voices = [(9.0, 0.0); 2];
        self.voices[who] = (0.0, 0.25 + 0.15 * long);
        (self.quiet, self.words, self.said) = (0.0, self.words + 1, true);
        // The voice of a belly comes from further down, and through a skin.
        let (sound, pitch, gain) = [(Sound::Ga, 1.0, 0.55), (Sound::Muffled, 0.74, 0.75)][who];
        let by = c.rng.range(0.96, 1.05);
        c.sound(sound, pitch * by, gain);
    }
    /// How far this mouth is open now: 0 its beak, 1 that of its belly.
    fn open(&self, who: usize) -> f32 {
        let (t, long) = self.voices[who];
        if t >= long { 0.0 } else { (0.30 + 0.70 * osc(t, face::SPEAKS).abs()) * hold(t, long, 0.04, 0.10) }
    }
    /// Its belly has something to say to that, and cannot wait: so far its mouth twitches.
    fn eager(&self) -> f32 {
        let t = self.t - 0.95;
        if self.now == Beat::Claims && t > 0.0 { 0.55 * bump((t / 0.62).fract() * 2.2) } else { 0.0 }
    }

    // ---- what comes after what ----

    /// It tells people what this will be, once. (What it has grumbled about that is read first, or what its belly thinks of the hand that was there.)
    fn invites(&mut self, c: &mut Ctx) {
        if self.words == 0 && c.bubble.free() {
            self.both.say(c, "ready");
            self.heard(c, 0);
            // (Its belly is their paper: before they hang there, on a small telephone, these are over.)
            c.bubble.or_not();
        }
    }
    fn next(&mut self, c: &mut Ctx) {
        use Beat::*;
        let t = self.t;
        match self.now {
            Fetches => {
                if self.at(0.42) {
                    c.sound(Sound::Pop, 1.15, 0.5);
                }
                if t >= 0.42 {
                    self.invites(c);
                }
                if t > 1.25 {
                    self.goes(Nearer);
                }
            }
            Nearer => {
                // (Then the crayon is at the belly already, and everybody sees what that is about.)
                if t < 0.42 {
                    self.invites(c);
                }
                if self.at(BEGINS) {
                    self.demo = 0.0;
                }
                if t > BEGINS + 0.75 {
                    self.goes(Draw);
                }
            }
            Draw => self.waits(c),
            Alone => {
                self.scribbles(c);
                if self.tired && self.at(OVER) {
                    // (Those who see it for the third time know how short its wings are.)
                    self.t = SHORT;
                }
                if t > SCRIBBLES + AWAY {
                    self.finished(c);
                    // (Those who know how it goes hear what its belly thinks of that; the others have been told what to do instead.)
                    self.goes(if self.knows && !self.tired { Answers } else { Claims });
                }
            }
            Stump => {
                if self.at(0.05) {
                    c.sound(Sound::Flap, 1.4, 0.35);
                }
                if self.at(FLIPS) {
                    c.sound(Sound::Pop, 1.35, 0.4);
                }
                if t > STARES {
                    self.speaks(Answers);
                }
            }
            Judges => {
                if !self.said && t > 0.45 {
                    self.beak(c, "sniffs");
                }
                if self.said && self.quiet >= if self.dumb() { 1.4 } else { APART } {
                    // (Its belly may have asked for more by now: then that was its first word.)
                    self.speaks(if self.more.trades == 0 { Answers } else if self.knows { Claims } else { Asks });
                }
            }
            Chokes => {
                for (i, x) in PUFFS.into_iter().enumerate() {
                    if self.at(x) {
                        c.sound(Sound::Muffled, 0.72 + 0.12 * i as f32, 0.5);
                        c.soft.kick(Node::Belly, vec3(0.0, 0.6, 2.4));
                        c.fx.pop(Bit::Sweat, vec2(-0.62 * self.side, 0.62) * self.grown, c.rng);
                    }
                }
                self.adds(c);
                if t > GONE {
                    self.goes(self.then);
                }
            }
            Answers => {
                if !self.said {
                    let first = self.first(c);
                    self.belly(c, first);
                }
                if self.naps && self.at(HEARS) {
                    c.sound(Sound::Surprise, 1.2, 0.5);
                    c.soft.bounce(2.2);
                }
                if self.said && self.quiet >= APART {
                    self.goes(if self.left || self.knows { Claims } else { Asks });
                }
            }
            Asks => {
                if !self.said {
                    self.beak(c, "who");
                }
                if self.said && self.quiet >= APART {
                    self.goes(Me);
                }
            }
            Me => {
                if !self.said {
                    self.belly(c, "me");
                }
                if self.said && self.quiet >= 2.7 {
                    self.goes(Claims);
                }
            }
            Claims => {
                if !self.said {
                    // (Whoever has just been caught asleep is never tired, if that has not been said yet.)
                    let k = if self.left {
                        self.both.claims(c, "waited").inspect(|_| self.heard(c, 0))
                    } else if std::mem::take(&mut self.naps) {
                        self.claims(c, "mouth", AWAKE)
                    } else {
                        self.both.claims(c, "mouth").inspect(|_| self.heard(c, 0))
                    };
                    if k.is_some() {
                        (self.claim, self.waited) = (k, self.left);
                    }
                    return;
                }
                if self.at(1.0) || self.at(1.6) || self.at(2.2) {
                    c.soft.kick(Node::Belly, vec3(0.0, 0.5, 0.8));
                }
                if self.left {
                    if self.quiet >= 1.3 {
                        self.goes(Swells);
                    }
                } else if self.quiet >= if self.poked { APART } else { BY_ITSELF } {
                    self.speaks(Truth);
                }
            }
            Truth => {
                // (Somebody may have come after all in the middle of what it said about that.)
                if !self.said && self.both.corrects(c, if self.waited { "did" } else { "truth" }, self.claim.unwrap_or(0), -self.side) {
                    self.told += 1;
                    self.heard(c, 1);
                }
                if self.said && self.quiet >= TOLD && !self.may_draw(c) {
                    self.rounds += 1;
                    self.goes(if self.rounds < self.all() { Claims } else { Swells });
                }
            }
            Swells => {
                if self.at(0.05) {
                    c.sound(Sound::Sniff, 0.75, 0.6);
                }
                if self.at(0.62) {
                    c.sound(Sound::Flap, 1.2, 0.6);
                }
                if t > 0.85 {
                    self.goes(Covers);
                }
            }
            Covers => {
                for (at, pitch) in [(0.30, 0.80), (0.85, 0.88)] {
                    if self.at(at) {
                        c.sound(Sound::Muffled, pitch, 0.6);
                        c.soft.kick(Node::Belly, vec3(0.0, 0.6, 1.4));
                    }
                }
                for (at, side) in LEAKS {
                    if self.at(at) {
                        self.leaks(c, side);
                    }
                    if self.at(at + CHASES) {
                        c.sound(Sound::Flap, 1.35, 0.5);
                        c.soft.bounce(-0.9);
                    }
                }
                // A poke, and they spring off. Else they get tired.
                if self.poked && t > 0.25 || self.tires() > 0.9 {
                    if self.poked {
                        c.sound(Sound::Pop, 0.9, 0.9);
                        c.soft.bounce(1.6);
                        for x in [-0.55, 0.55] {
                            c.fx.pop(Bit::Puff, vec2(x, 0.62) * self.size(), c.rng);
                        }
                    }
                    let quietly = !self.poked;
                    self.goes(Tells);
                    self.poked = !quietly;
                }
            }
            Tells => {
                if !self.said {
                    let yes = if self.left {
                        self.knows_better(c, "did", self.claim.unwrap_or(0), -self.side)
                    } else {
                        match self.halves {
                            0 => self.belly(c, "big"),
                            1 => self.knows_better(c, "rest", self.big_one, -self.side),
                            // (Both halves of it have got out already.)
                            _ => true,
                        }
                    };
                    if yes {
                        self.said = true;
                        self.told += 1;
                        (self.t, self.was) = (0.02, 0.0);
                        self.both.earn(c, 8.0 + if self.left { 0.0 } else { 6.0 });
                        self.both.done(c, self.told);
                    }
                }
                if self.said && t > 2.5 && !self.may_draw(c) {
                    self.end = if self.tired { "" } else { self.both.ending(c) };
                    self.goes(if self.tired { Goes } else { Ends });
                }
            }
            Ends => {}
            Goes => {}
        }
    }

    /// It claims one of these, as `Both::claims` does; but a bag that nobody has opened yet begins with this one.
    fn claims(&mut self, c: &mut Ctx, occasion: &str, first: usize) -> Option<usize> {
        let (bag, all) = find("belly").and_then(|k| lines(k, occasion)).filter(|_| self.both.t - self.both.spoke >= APART)?;
        let k = c.bags.open(bag, first, all.len(), c.rng);
        self.both.spoke = self.both.t;
        c.say(all[k]);
        self.heard(c, 0);
        Some(k)
    }
    /// There is something new on it. Its beak has had enough of that, and its belly never has; then all goes on where it has waited. (They have
    /// drawn until the crayon was taken out of their hand: there is none left, says its beak, and its belly knows where that is.)
    fn trades(&mut self, c: &mut Ctx, dt: f32) {
        if self.more.hand() {
            return;
        }
        self.more.since += dt;
        // (Whoever still pokes it has an answer to that, and reads it first.)
        let free = c.bubble.free();
        match self.more.turn {
            // (It may have burst out laughing: that first.)
            0 => {
                let (said, hides) = (self.said, self.more.enough(self.drawn));
                if let Some(line) = Some(()).filter(|_| self.laughs > 0.95 && free).and_then(|_| self.claims(c, if hides { "gone" } else { "enough" }, 0)) {
                    let m = &mut self.more;
                    (m.turn, m.since, m.said, m.new, m.trades, m.hides, m.line) = (1, 0.0, said, None, m.trades + 1, hides, line);
                }
            }
            1 => {
                // (Somebody who never stops poking gets no other answer.)
                if self.more.since >= APART && free && self.asks_for_more(c) || self.more.since >= 3.0 * APART {
                    (self.more.turn, self.more.since) = (2, 0.0);
                }
            }
            _ => {
                if self.more.since >= if self.shuts() { ASKS } else { READS } {
                    // (What stood there before that is gone by now, and has been read.)
                    (self.more.turn, self.said, self.quiet) = (0, self.more.said, 9.0);
                }
            }
        }
    }
    /// Its belly does not want them to stop. Whatever it says to that, they can go on now, for one good stroke at least. (On a belly without any
    /// room left for that it says that there is none.) False: something else was said just now.
    fn asks_for_more(&mut self, c: &mut Ctx) -> bool {
        let room = self.face.as_ref().map_or(0.0, |f| f.lines.room());
        let (what, line) = match self.more.hides {
            _ if room < SPARE => ("many", None),
            true => ("there", Some(self.more.line)),
            false => ("more", None),
        };
        let Some((bag, all)) = find("belly").and_then(|k| lines(k, what)).filter(|_| self.both.t - self.both.spoke >= APART) else { return false };
        let line = line.unwrap_or_else(|| c.bags.open(bag, 0, all.len(), c.rng));
        let yes = self.knows_better(c, what, line, -self.side);
        if yes && room >= SPARE {
            let m = &mut self.more;
            (m.may, m.wax) = (m.may.max(m.kept + GIVES), m.wax.max(self.drawn + SPARE));
        }
        yes
    }

    /// There is nothing on its belly that could speak.
    fn dumb(&self) -> bool {
        self.face.as_ref().is_some_and(|f| f.dumb)
    }
    /// Now its belly has the word. It needs something to say that with.
    fn speaks(&mut self, to: Beat) {
        if self.dumb() {
            self.then = to;
            self.goes(Beat::Chokes);
        } else {
            self.goes(to);
        }
    }

    /// Their turn: the crayon goes with their hand, and shows them now and then where the mouth is missing.
    fn waits(&mut self, c: &mut Ctx) {
        let dt = self.both.dt(c);
        if self.since > 0.0 || self.hand.is_some() {
            self.since += dt;
        }
        // What comes in between comes when they have lifted the crayon for the first time, not while they draw.
        if self.trick_t >= 0.0 {
            if !self.tricks(c, dt) {
                return;
            }
        } else if self.hand.is_none() && self.drawn >= LEAST && self.rest > 0.45 && self.trick < TRICKS.len() && self.trick != FEET {
            self.trick_t = 0.0;
            return;
        }
        if self.hand.is_some() {
            return;
        }
        // Whoever has only clicked has not drawn anything: they are shown it, and told, as everybody is.
        if self.drawn < LEAST {
            // (But for a click there is an answer at once, or they would think that nobody has noticed.)
            if self.dot.is_some() && self.rest >= DOTTED && self.rest - dt < DOTTED {
                self.demo = -1.1;
                self.hints(c);
            }
            if self.rest < 1.0 {
                return;
            }
            match self.wait.step(dt, false) {
                Some(Nudge::Shows) => self.demo = 0.0,
                Some(Nudge::Says) => self.hints(c),
                Some(Nudge::Alone) => self.goes(Beat::Alone),
                None if self.tired && self.t > 5.0 => self.goes(Beat::Alone),
                None => {}
            }
            return;
        }
        // (A mouth is all that was asked for. Where there is still nothing that could speak the crayon shows once more where that goes.)
        let (dumb, lines) = self.face.as_ref().map_or((true, 0), |f| (f.dumb, if f.has_mouth() { STROKES } else { f.lines.lines() }));
        if dumb && self.rest >= 1.1 && self.rest - dt < 1.1 {
            self.demo = 0.0;
        }
        let enough = !dumb && (lines >= STROKES || self.drawn >= PIXELS) || self.rest > 3.5;
        if enough && self.rest > DONE || self.closed {
            self.finished(c);
            let stump = self.drawn >= WAX;
            self.closed |= stump;
            if self.trick == FEET && self.trick_t < 0.0 && !dumb && !stump {
                self.trick_t = 0.0;
                return;
            }
            self.goes(if self.tired { Beat::Claims } else if stump { Beat::Stump } else { Beat::Judges });
        }
    }
    /// It says what they could do, once.
    fn hints(&mut self, c: &mut Ctx) {
        if !std::mem::replace(&mut self.hinted, true) {
            self.both.say(c, "nudge");
            self.heard(c, 0);
        }
    }
    /// All is drawn: where is the mouth?
    fn finished(&mut self, c: &mut Ctx) {
        if let Some(f) = &mut self.face {
            f.read(c.skin.rig);
        }
        if !self.left {
            self.both.earn(c, 8.0);
        }
    }

    /// They hold the crayon to its belly, move it, lift it. (Whoever dots two eyes quickly does that more than once in one step.)
    fn strokes(&mut self, c: &mut Ctx) {
        self.moves_under(c);
        let mut moves: Vec<Vec2> = Vec::new();
        let mut down = false;
        for t in c.touches {
            match *t {
                Touch::Down(p) if (self.draws() || self.takes_more()) && !self.both.wants(p) => {
                    let p = self.more.from.take().filter(|_| !self.draws()).unwrap_or(p);
                    if self.hand.is_some() {
                        self.line(c, std::mem::take(&mut moves), down, true);
                    }
                    (self.more.draws, self.more.held) = (!self.draws(), false);
                    (self.hand, down) = (Some(p), true);
                    moves.push(p);
                }
                Touch::Move(p) if self.hand.is_some() => moves.push(p),
                // (The crayon was taken out of a hand that has never let go; now there is more, and it is in there again.)
                Touch::Move(p) if self.more.held && self.takes_more() => {
                    (self.more.draws, self.more.held) = (true, false);
                    (self.hand, down) = (Some(p), true);
                    moves.push(p);
                }
                Touch::Up(p) if self.hand.is_some() => {
                    moves.push(p);
                    self.line(c, std::mem::take(&mut moves), std::mem::take(&mut down), true);
                }
                Touch::Lost if self.hand.is_some() => {
                    moves.clear();
                    self.breaks_off(c, std::mem::take(&mut down));
                }
                Touch::Up(_) | Touch::Lost => self.more.held = false,
                _ => {}
            }
        }
        if self.hand.is_some() {
            // (They would go on for ever: then it is as if they had lifted it.)
            let enough = self.more.draws && !down && self.more.enough(self.drawn);
            self.more.held = enough;
            self.line(c, moves, down, enough);
            if !self.more.draws {
                self.minds(c);
            }
        }
    }
    /// There the crayon draws (on the stage). What they add later goes onto its belly and nothing else: the line ends where that does.
    fn there(&self, c: &Ctx, at: Vec2) -> Option<Vec2> {
        let low = || c.skin.dot(at).is_some_and(|d| c.skin.rig.lies(&d).y < NECK.y);
        (!self.more.draws || low()).then_some(at)
    }
    /// Their hand is gone in the middle of a stroke, and nobody knows where it has let go: that one does not count. It pales, and all that was
    /// done before it stays. `down`: it has only just begun, and there is nothing of it yet.
    fn breaks_off(&mut self, c: &Ctx, down: bool) {
        self.hand = None;
        if std::mem::take(&mut self.more.draws) {
            self.more.rest = 0.0;
        }
        if down {
            return;
        }
        let (lines, drawn, left) = self.whole;
        if let Some(f) = &mut self.face {
            self.lost = Some((f.cuts(lines), 1.0));
            if self.more.any { f.read_on(c.skin.rig) } else { f.read(c.skin.rig) }
        }
        (self.early, self.drawn, self.left, self.rest) = (None, drawn, left, 0.0);
    }
    /// Has the crayon got into its face? It has something to say about that, once; and holds still.
    fn minds(&mut self, c: &mut Ctx) {
        let (Some(at), false) = (self.hand, self.faced) else { return };
        let (rig, cam) = (c.skin.rig, c.skin.cam);
        let on = rig.pick(cam.x + at.x * cam.unit, cam.y - at.y * cam.unit).map(|o| o.0);
        self.faced = matches!(on, Some(Region::Head | Region::CheekL | Region::CheekR | Region::Beak)) && self.beak(c, "face");
    }
    /// It looks round at them, gets larger under their hand, or its belly springs back: what they have drawn meanwhile is laid on its skin once
    /// more, for the line is to be where their hand was.
    fn moves_under(&mut self, c: &mut Ctx) {
        let Some(mut e) = self.early.take() else { return };
        let Some(lines) = self.face.as_ref().map(|f| f.lines.rows()) else { return };
        let there: Vec<Vec2> = lines[e.before.len().min(lines.len())..].iter().flatten().map(|d| c.skin.stands(d).truncate() * c.unit).collect();
        // (A quarter of a pixel is not seen, and to lay a long line anew takes a while.)
        let moved = there.len() < e.there.len() || there.iter().zip(&e.there).any(|(a, b)| a.distance(*b) > 0.25 * c.area.scale);
        if moved {
            let mut lines = Ink::of(e.before.clone());
            let dt = std::mem::replace(&mut c.dt, 9.0);
            for at in e.path.iter().map(|p| *p * c.area.scale) {
                lines.draw(c, self.there(c, vec2(at.x - c.spot.x, c.spot.y - at.y) / c.unit));
            }
            if self.hand.is_none() {
                lines.draw(c, None);
            }
            c.dt = dt;
            e.there = lines.rows()[e.before.len().min(lines.rows().len())..].iter().flatten().map(|d| c.skin.stands(d).truncate() * c.unit).collect();
            if let Some(f) = &mut self.face {
                f.lines = lines;
                if self.hand.is_none() {
                    f.read(c.skin.rig);
                }
            }
        }
        // (Its flesh takes a little longer than its size.)
        e.still += if (self.big - 1.0).abs() < 1e-3 { c.dt } else { 0.0 };
        self.early = Some(e).filter(|e| if self.hand.is_some() { e.still <= 0.80 } else { e.grows && e.still <= 0.30 });
    }
    /// Somebody has taken the crayon, wherever that was: before its belly, in its wing, or behind its back. Their line begins at once, and it
    /// comes there in a moment.
    fn takes(&mut self, c: &Ctx, at: Vec2) {
        let mut was = self.crayon(c.skin.rig, &c.skin.cam);
        let (cam, g, m) = (&c.skin.cam, self.size(), if at.x < 0.0 { -1.0 } else { 1.0 });
        let place = |p: Vec3| cam.place(vec2(cam.x + p.x * g * cam.unit, cam.y - p.y * g * cam.unit), p.z * g);
        // It has put that away already: out it comes from behind its back, on the side that is nearer.
        let hidden = self.more.draws && was.size < 0.5 * g;
        if hidden {
            was = crayon::At { tip: place(vec3(0.40 * m, 0.34, -0.35)), up: Vec3::Y, size: g, ..was };
        }
        let over = (hidden || self.more.draws && was.tip.z < 0.3 * g).then(|| place(vec3(1.22 * m, 0.55, 0.35)));
        let s = &mut self.stick;
        (s.from, s.at, s.way, s.on) = (Some((was, over, 1.0)), at, Vec2::ZERO, None);
        // (What they add is drawn already before it gets there: so it takes two pictures for that, or three. From the ground, where everybody sees it, it
        // comes as they come for it.)
        s.takes = if self.more.draws && !s.fell { LEAPS } else { SLIDES };
        (s.free, s.size, s.held, s.away) = (1.0, 1.0, 0.0, -1.0);
    }
    /// So the crayon goes in this step. `down`: here the line begins; `up`: here it ends.
    fn line(&mut self, c: &mut Ctx, mut moves: Vec<Vec2>, down: bool, up: bool) {
        if down {
            self.takes(c, moves[0]);
        }
        let again = self.more.draws;
        let moves_yet = self.now != Beat::Draw || self.trick_t >= 0.0 || (self.big - 1.0).abs() > 1e-3;
        let (begun, fresh) = self.shown();
        let Some(f) = self.face.as_mut() else { return };
        if down {
            // Whoever comes while it draws by itself gets the crayon.
            if begun > 0 {
                self.lost = Some((Face::of(self.ghost.rows()[..begun].to_vec(), self.wax), fresh));
            }
            // (Whoever adds something to a face that speaks takes nobody's turn away.)
            self.more.any |= again;
            if again && self.naps && self.now == Beat::Answers {
                // (As soon as the crayon touches it, it has not slept.)
                self.t = self.t.max(HEARS + 0.1);
            }
            if self.now != Beat::Draw && !again {
                if self.now == Beat::Alone {
                    self.lost = Some((f.gives_way(std::mem::take(&mut self.others).len()), 1.0));
                    self.wait = Wait::new(true);
                }
                self.eyed = self.eyed.max(EYE - 0.05);
                (self.now, self.t, self.fresh) = (Beat::Draw, 0.0, true);
            }
            self.whole = (f.lines.rows().len(), self.drawn, self.left);
            self.early = Some(Early { before: f.lines.rows().to_vec(), path: Vec::new(), there: Vec::new(), still: 0.0, grows: moves_yet && !again });
            (self.stroke, self.demo, self.rest) = (0.0, 99.0, 0.0);
            c.sound(Sound::SquishIn, 1.5, 0.25);
        }
        // The line ends exactly at the tip of the crayon, and that is a hair's breadth behind their hand: so no line trembles.
        let (dt, n) = (c.dt, moves.len().max(1) as f32);
        let hand = self.hand.unwrap_or_default();
        if moves.is_empty() {
            moves.push(hand);
        }
        let (mut long, px) = (0.0, c.area.scale / c.unit);
        let mut lines = std::mem::take(&mut f.lines);
        c.dt = 9.0;
        for (i, p) in moves.iter().enumerate() {
            let fast = p.distance(self.stick.at);
            let lag = lerp(0.024, 0.003, smooth(0.02, 0.25, fast));
            let last = up && i + 1 == moves.len();
            let to = if last || down { *p } else { self.stick.at.lerp(*p, 1.0 - (-dt / n / lag).exp()) };
            for at in bends(self.stick.at, to, &mut self.stick.way, px) {
                long += lines.draw(c, self.there(c, at));
                if let Some(e) = &mut self.early {
                    e.path.push((c.spot + vec2(at.x, -at.y) * c.unit) / c.area.scale);
                }
            }
            self.stick.at = to;
        }
        self.hand = moves.last().copied();
        if up {
            lines.draw(c, None);
            self.hand = None;
        }
        if let Some(e) = &mut self.early {
            let new = lines.rows()[e.before.len().min(lines.rows().len())..].iter().flatten().skip(e.there.len());
            e.there.extend(new.map(|d| c.skin.stands(d).truncate() * c.unit));
        }
        if let Some(f) = &mut self.face {
            f.lines = lines;
            match up {
                true if again => f.read_on(c.skin.rig),
                true => f.read(c.skin.rig),
                false => {}
            }
        }
        c.dt = dt;
        self.stroke += dt;
        let pixels = long / px;
        self.drawn += pixels.max(if down { 0.5 } else { 0.0 });
        self.left &= self.drawn < LEAST;
        self.felt += pixels;
        // That tickles: but the skin under the crayon keeps still, or the line would tell.
        if self.felt > 55.0 {
            self.felt = 0.0;
            (self.shiver, self.shivers) = (0.42, self.shivers + 1);
            let pitch = c.rng.range(1.5, 1.9);
            c.sound(Sound::Rustle, pitch, 0.20);
            if self.shivers % 3 == 0 {
                c.sound(Sound::Chuckle, 1.35, 0.25);
            }
            let x = c.rng.range(0.55, 0.95) * c.rng.sign();
            c.fx.pop(Bit::Sweat, vec2(x, 1.5) * self.grown, c.rng);
        }
        if up && again {
            // From here on that line goes where its flesh goes. (Its beak does not say for ever that it has had enough.)
            let m = &mut self.more;
            (m.draws, m.rest, self.early) = (false, 0.0, None);
            if m.trades < TRADES {
                m.new = Some((self.now, self.said));
            }
            // (Its belly has asked for that, and here it is: nobody has to wait any longer.)
            m.since += if m.turn == 2 { ASKS } else { 0.0 };
        }
        if up {
            self.rest = 0.0;
            // (There is no room left on its belly, or it has stood still for long enough.)
            self.closed |= !again && (self.since > LONG || self.face.as_ref().is_some_and(|f| f.lines.full()));
            if self.drawn < LEAST {
                self.dot = Some(self.stick.at.x);
            }
            c.soft.kick(Node::Belly, vec3(0.0, 0.3, 1.5));
            c.sound(Sound::DuangBelly, 1.25, 0.22);
            if self.stroke > 4.0 || self.shivers >= 5 && self.laughs > 6.0 {
                self.laughs = 0.0;
                self.shivers = 0;
                c.sound(Sound::Burst, 1.05, 0.75);
                for x in [-0.30, 0.30] {
                    c.fx.pop(Bit::Puff, vec2(x, 1.02) * self.grown, c.rng);
                }
            }
        }
    }

    /// What comes in between. True: it is over.
    fn tricks(&mut self, c: &mut Ctx, dt: f32) -> bool {
        let (was, wakes) = (self.trick_t, self.wakes());
        self.trick_t += dt;
        let at = |x: f32, t: f32| was < x && t >= x;
        let over = match self.trick {
            // It draws its belly in, and there is no room to draw. That does not go on for long.
            SUCK => {
                if at(0.30, self.trick_t) {
                    c.sound(Sound::Sniff, 1.1, 0.6);
                }
                // (They draw all the same: out with it.)
                if self.hand.is_some() && was < SUCKS {
                    self.trick_t = SUCKS + 0.001;
                }
                if at(SUCKS, self.trick_t) {
                    c.sound(Sound::Burst, 0.95, 0.8);
                    c.sound(Sound::DuangBelly, 0.95, 0.6);
                    c.soft.bounce(-2.2);
                    c.soft.kick(Node::Belly, vec3(0.0, 0.4, 3.0));
                }
                // It has bumped into the crayon: there it has a third eye now.
                if at(BUMPS, self.trick_t) && self.hand.is_none() {
                    self.stick.sway.v += 9.0;
                    self.hip = c.skin.dot(self.stick.at);
                    if let (Some(f), Some(d)) = (&mut self.face, &self.hip) {
                        f.squints(c.skin.rig, d);
                        c.sound(Sound::Pop, 1.6, 0.45);
                    }
                }
                self.trick_t > LOOKS
            }
            // It drops off, standing. As soon as the crayon touches it, it has not slept.
            DOZE => {
                if wakes && at(SLIPS + FALLS, self.trick_t) {
                    c.sound(Sound::Kernel, 0.7, 0.5);
                    c.soft.kick(Node::Belly, vec3(0.0, 0.5, 0.0));
                }
                if at(1.0, self.trick_t) {
                    c.sound(Sound::Hum, 0.7, 0.4);
                    c.fx.pop(Bit::Zed, vec2(0.5, 1.7) * self.grown, c.rng);
                }
                if at(1.9, self.trick_t) {
                    c.fx.pop(Bit::Zed, vec2(0.5, 1.7) * self.grown, c.rng);
                }
                if self.hand.is_some() && was < DOZES {
                    self.trick_t = DOZES + 0.001;
                }
                // Nobody draws any more, and there is a mouth on it: that has looked around by now, and has the first word.
                if wakes && at(DOZES, self.trick_t) {
                    self.finished(c);
                    (self.trick, self.trick_t, self.naps) = (usize::MAX, -1.0, true);
                    self.goes(Beat::Answers);
                    return false;
                }
                if at(DOZES, self.trick_t) {
                    c.sound(Sound::Surprise, 1.2, 0.5);
                    c.soft.bounce(2.2);
                }
                self.trick_t > DOZES + 0.8
            }
            // It gives that face two feet, one after the other, and looks the other way. Before it says whose they are the crayon is gone:
            // everybody is to see them.
            _ => {
                let t = self.trick_t;
                if let Some(f) = &mut self.face {
                    if self.steps[0].is_empty() {
                        self.steps = f.walks(c.skin.rig);
                    }
                    let some = |i: usize| self.steps[i][..(part(STEPS[i], STEPS[i] + STROKE, t) * self.steps[i].len() as f32).ceil() as usize].to_vec();
                    f.feet = Ink::of(vec![some(0), some(1)]);
                }
                for (i, x) in STEPS.into_iter().enumerate() {
                    if at(x, t) {
                        c.sound(Sound::Pop, 1.6 + 0.2 * i as f32, 0.4);
                        c.soft.kick(Node::Belly, vec3(0.0, 0.0, -0.8));
                    }
                }
                if at(1.05, t) {
                    self.both.say(c, "feet");
                    self.heard(c, 0);
                }
                if t > 2.8 {
                    self.goes(if self.tired { Beat::Claims } else { Beat::Judges });
                }
                t > 2.8
            }
        };
        if over {
            (self.trick, self.trick_t, self.rest) = (usize::MAX, -1.0, self.rest.min(0.6));
        }
        over
    }

    /// It has dropped off (`DOZE`), and what they have drawn by now is a face that can speak. (With nothing left of the crayon that comes
    /// first. And whoever goes on drawing has woken it up already: they have the crayon.)
    fn wakes(&self) -> bool {
        let some = |f: &Face| !f.dumb && (f.has_mouth() || f.lines.lines() >= STROKES || self.drawn >= PIXELS);
        self.trick == DOZE && (0.0..DOZES).contains(&self.trick_t) && self.hand.is_none() && !self.closed && self.drawn < WAX && self.face.as_ref().is_some_and(some)
    }
    /// Nobody has come. It draws the mouth itself. Its wing does not get to the middle of its belly: so its belly has to come to the crayon,
    /// and moves to and fro under that. Such a mouth gets crooked, and there is an eye on its hip.
    fn scribbles(&mut self, c: &mut Ctx) {
        let t = self.t;
        let [first, third] = [0.0, THIRD].map(|x| self.at(x));
        if self.at(OVER + 0.50) {
            c.sound(Sound::Stretch, 1.3, 0.25);
        }
        if self.at(MEETS) || self.at(MEETS + 0.6) {
            c.sound(Sound::Rustle, 1.6, 0.22);
        }
        let Some(f) = &mut self.face else { return };
        if first {
            self.stick.wing = 0;
            (self.own, self.hip) = (Face::crooked(c.skin.rig), Some(Face::hip(c.skin.rig)));
            self.others = f.lines.rows().to_vec();
        }
        if third {
            // For luck: that was its hip.
            f.squints(c.skin.rig, &Face::hip(c.skin.rig));
            c.sound(Sound::Pop, 1.6, 0.45);
            c.soft.kick(Node::Belly, vec3(0.0, 0.0, -0.9));
        }
        if t >= MEETS {
            self.puts(part(MEETS, DRAWN, t));
        }
    }
    /// So much of its own mouth is there by now (0 to 1), beside what was on its belly before.
    fn puts(&mut self, k: f32) {
        let n = (k * self.own.len() as f32).ceil() as usize;
        if let Some(f) = &mut self.face {
            f.lines = Ink::of(self.others.iter().cloned().chain([self.own[..n.max(1)].to_vec()]).collect());
        }
    }
    /// Its belly has no mouth. The crayon has seen enough of that, jumps out from behind its back by itself, and draws one: it springs open.
    fn adds(&mut self, c: &mut Ctx) {
        let t = self.t;
        if self.at(JUMPS) {
            c.sound(Sound::Flap, 1.5, 0.35);
            if let Some(f) = &self.face {
                (self.own, self.others) = (f.bow().to_vec(), f.lines.rows().to_vec());
            }
        }
        if self.at(LANDS) {
            c.sound(Sound::Rustle, 1.7, 0.3);
        }
        if t >= LANDS {
            self.puts(part(LANDS, ADDED, t));
        }
        if self.at(OPENS) {
            if let Some(f) = &mut self.face {
                f.read(c.skin.rig);
            }
            c.sound(Sound::Pop, 0.85, 0.9);
            c.soft.bounce(1.4);
        }
    }

    // ---- the crayon ----

    /// Where a dot of its skin is seen (on the stage).
    fn seen(c: &Ctx, d: &Dot) -> Vec2 {
        c.skin.cam.stage(c.skin.cam.at(c.skin.stands(d)))
    }
    /// The tip of the wing that the crayon is in, and so far beside that (duck units).
    fn wing(&self, rig: &Rig, by: Vec3) -> Vec3 {
        Vec3::from(rig.hook([Hook::WingL, Hook::WingR][self.stick.wing]).translation) + by
    }
    /// The crayon as it is seen: in its wing, or free, or held out by that.
    fn crayon(&self, rig: &Rig, cam: &Cam) -> crayon::At {
        let (s, g) = (&self.stick, self.size());
        if s.size == 0.0 && s.peeks > 0.0 {
            // (It is behind its hip, and the tip looks out.)
            let (m, k) = (s.out, back_out(s.peeks));
            let at = vec2(cam.x, cam.y) + vec2(lerp(0.62, 1.06, k) * m, -lerp(0.26, 0.47, k)) * g * cam.unit;
            return crayon::At { tip: cam.place(at, -0.35 * g), up: vec3(-0.90 * m, -0.44, 0.0), size: g, left: 1.0 - self.worn() };
        }
        let (own, up) = (s.touches(s.before(cam, g), |d| rig.stands(d, cam).0), s.up());
        // (Behind its back it goes on to the middle of that. One of its wings can be seen there: it always has a side turned to people.)
        let hides = smooth(BEHIND - 0.02, AWAY - 0.01, s.away) * g;
        let wing = self.wing(rig, vec3(0.0, 0.0, 0.08 * g) - up * self.grasp() * s.size * g) + vec3([-0.42, 0.42][s.wing], 0.0, -0.35) * hides;
        // Held at its far end it points away from there. How near to us that wing is nobody can tell: so the crayon stands on the skin at the
        // same slant all the time. It is before its belly then, however far that swells, and before its wing, and never goes through them.
        let sight = cam.place(vec2(cam.x, cam.y), 1.0) - cam.place(vec2(cam.x, cam.y), 0.0);
        let (out, on) = s.on.map_or((sight, 0.0), |(d, k)| (sight.lerp(rig.stands(&d, cam).1, k).normalize_or(sight), k));
        let mut hand = self.wing(rig, Vec3::ZERO);
        for _ in 0..3 {
            hand += sight * (CLEAR * hand.distance(own) - (hand - own).dot(out)) / out.dot(sight).max(0.4);
        }
        // And it gets no further than the wing does: a little ahead of that, where it dots something.
        let (from, held, worn) = (hand - own, smooth(0.7, 1.0, s.held), self.worn());
        let long = LAST - WORN * worn + AHEAD * on;
        let own = own.lerp(hand - from.normalize_or(Vec3::Y) * from.length().min(long * s.size * g), held);
        let up = up.lerp((hand - own).normalize_or(up), held);
        let at = crayon::At { tip: wing.lerp(own, s.free), up, size: s.size * g, left: 1.0 - worn };
        let Some((was, over, k)) = &s.from else { return at };
        let k = smooth(0.0, 1.0, *k);
        let over = over.unwrap_or((at.tip + was.tip) * 0.5);
        let tip = at.tip.lerp(over, k).lerp(over.lerp(was.tip, k), k);
        crayon::At { tip, up: at.up.lerp(was.up, k), size: lerp(at.size, was.size, k), ..at }
    }
    /// Their pointer is over its belly, and nothing is pressed. (Fingers are not to be seen before they touch it.)
    fn nears(&self, c: &Ctx) -> bool {
        let g = self.size();
        let over = |p: &Vec2| ((*p - vec2(0.0, 0.42 * g)) / vec2(0.85 * g, 0.42 * g)).length() < 1.0;
        let p = c.hand.pointer.filter(|_| c.means != Means::Touch && self.hand.is_none() && c.hand.hold.is_none());
        p.map(|p| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit).is_some_and(|p| over(&p))
    }
    /// How much of it has been used up: 0 it is new, 1 only a stump is left. And so far from its tip its wing holds it then.
    fn worn(&self) -> f32 {
        (self.drawn / WAX).min(1.0)
    }
    fn grasp(&self) -> f32 {
        lerp(GRASP, 0.12, self.worn())
    }
    /// Which of the two eyes on its belly the crayon dots first: it begins on the side that it comes from.
    fn eyes(&self) -> [usize; 2] {
        [1 - self.stick.wing, self.stick.wing]
    }
    /// So long ago the crayon has slipped out of the air, while the duck sleeps and something on its belly is about to wake up. Below 0: it has not.
    fn falls(&self) -> f32 {
        match self.now {
            Beat::Draw if self.wakes() => self.trick_t - SLIPS,
            // (Until its beak has heard who speaks there it lies where it is.)
            Beat::Answers if self.naps && self.t < HEARS && self.hand.is_none() && self.stick.fell => 9.0,
            _ => -1.0,
        }
    }
    /// The crayon's own time: 0 to 1 along the mouth that it begins; and how much of that is still to be seen.
    fn begins(&self) -> (f32, f32) {
        (smooth(0.26, 0.66, self.demo), 0.80 * smooth(1.30, 0.90, self.demo))
    }
    /// So many pieces of that mouth are to be seen, and how fresh those are.
    fn shown(&self) -> (usize, f32) {
        let (along, fresh) = self.begins();
        let n = if fresh > 0.0 && self.demo > 0.26 { (along * self.ghost.rows().len() as f32).ceil() as usize } else { 0 };
        (n, fresh)
    }
    fn guides(&mut self, c: &Ctx, dt: f32) {
        self.demo += dt;
        let (g, was, t) = (self.size(), self.stick.at, self.t);
        // Where it waits for them: beside the place where the mouth is missing, and it cannot keep still.
        let home = vec2(0.40 * g, 0.30 * g + 0.02 * osc(t, 1.1));
        let (along, _) = self.begins();
        let wing = c.skin.cam.stage(c.skin.cam.at(self.wing(c.skin.rig, self.stick.up() * -self.grasp())));
        let [near, far] = self.eyes().map(|k| self.face.as_ref().and_then(|f| f.eye(k)).map_or(home, |d| Belly::seen(c, &d)));
        let shows = if self.more.turn > 0 { self.more.turn == 2 && self.more.hides } else { self.takes_more() && !self.dumb() && self.nears(c) };
        let falls = self.falls();
        let s = &mut self.stick;
        let mut turn = TURN;
        s.deep = 0.0;
        s.fell &= falls >= 0.0;
        s.shade = smooth(0.4 * FALLS, FALLS, falls).max(s.shade - c.dt / SLIDES);
        match self.now {
            Beat::Fetches => {
                s.size = back_out(part(0.34, 0.52, t));
                (s.free, turn) = (0.0, UPRIGHT);
                s.at = wing;
            }
            // Low over its belly it comes, and lies across that: so nothing of it gets before its face.
            Beat::Nearer => {
                s.free = smooth(0.06, 0.30, t);
                turn = lerp(lerp(UPRIGHT, LOW, smooth(0.04, 0.36, t)), TURN, smooth(EYE + 0.34, BEGINS + 0.30, t));
                s.at = if t < EYE { arc(wing, near, part(0.06, EYE, t), -0.20 * g) } else { arc(near, far, part(EYE + 0.06, EYE + 0.32, t), 0.05) };
            }
            _ if self.hand.is_some() || self.more.rest < LINGERS && s.away < 0.0 => {}
            _ if falls >= 0.0 => {
                if !std::mem::replace(&mut s.fell, true) {
                    s.left = s.at;
                }
                let (k, m) = (part(0.0, FALLS, falls), if s.left.x < 0.0 { -1.0 } else { 1.0 });
                let lies = c.skin.cam.stage(c.skin.cam.at(vec3(0.44 * m, THICK, BEFORE) * g));
                let hop = 0.07 * g * bump(part(FALLS, FALLS + HOPS, falls));
                s.at = vec2(lerp(s.left.x, lies.x, k), lerp(s.left.y, lies.y, k * k) + hop);
                s.deep = lerp(0.0, 1.04 - BEFORE + 0.10 / g, k);
                turn = lerp(TURN, (FRAC_PI_2 - 0.10 * bump(part(FALLS, FALLS + HOPS, falls))) * m, k);
                s.on = None;
            }
            // Its wing has the crayon, and adds two feet to that.
            Beat::Draw if self.trick == FEET && self.trick_t >= 0.0 => {
                let t = self.trick_t;
                let [a, b] = [0, 1].map(|i| self.steps[i].get(((part(STEPS[i], STEPS[i] + STROKE, t) * self.steps[i].len() as f32) as usize).min(self.steps[i].len().max(1) - 1)));
                let seen = |d: Option<&Dot>| d.map_or(home, |d| Belly::seen(c, d));
                if s.away < 0.0 {
                    (s.wing, s.held) = (0, smooth(0.0, 0.16, t));
                    turn = lerp(TURN, 0.95, smooth(0.10, STEPS[0], t));
                    let over = part(STEPS[0] + STROKE, STEPS[1], t);
                    let (d, k) = if over < 0.5 { (a, smooth(0.14, STEPS[0], t) * smooth(0.5, 0.0, over)) } else { (b, smooth(0.5, 1.0, over)) };
                    s.on = d.map(|d| (*d, k));
                    if t < 0.12 {
                        s.left = s.at;
                    }
                    s.at = if t < STEPS[0] { arc(s.left, seen(a), part(0.12, STEPS[0], t), 0.14 * g) } else { arc(seen(a), seen(b), over, 0.06 * g) };
                }
                if t > STEPS[1] + STROKE {
                    s.away = s.away.max(0.0);
                }
            }
            Beat::Draw => {
                let p = c.hand.pointer.filter(|_| c.means != Means::Touch).map(|p| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit);
                // (It comes to their pointer before its belly, and not up to its beak: there people pinch it.)
                let near = |p: &Vec2| ((*p - vec2(0.0, 0.42 * g)) / vec2(0.95 * g, 0.48 * g)).length() < 1.0 && (p.y < 0.5 * g || c.skin.dot(*p).is_some());
                let (mut to, mut half) = p.filter(near).map_or((home, 0.09), |p| (p, 0.018));
                s.on = None;
                if self.trick == SUCK && self.trick_t >= 0.0 {
                    // Its belly is about to run into it: beside the line, or nobody would see what comes of that. There it stays for a moment,
                    // and then it springs back.
                    let (x, back) = (to.x, smooth(BUMPS + 0.10, BUMPS + 0.28, self.trick_t));
                    to.x = ((x.abs() + 0.14 * g).min(0.40 * g) + 0.12 * g * back) * if x < 0.0 { -1.0 } else { 1.0 };
                    half = 0.05;
                    let hit = hold(self.trick_t - BUMPS, 0.28, 0.01, 0.16);
                    s.on = self.hip.filter(|_| hit > 0.0).map(|d| (d, hit));
                }
                glide(&mut s.at.x, to.x, half, dt);
                glide(&mut s.at.y, to.y, half, dt);
            }
            // In its wing, over to the middle, as far as that gets; and there it stays while its belly moves under it.
            Beat::Alone => {
                let seen = |d: Option<&Dot>| d.map_or(home, |d| Belly::seen(c, d));
                let short = vec2(0.24, 0.46) * g;
                let stretches = vec2(-0.07, 0.015) * g * smooth(OVER, OVER + 0.35, t) + Vec2::Y * 0.012 * osc(t, 8.0) * smooth(OVER, OVER + 0.3, t);
                let drawn = self.face.as_ref().and_then(|f| f.lines.rows().last()).and_then(|l| l.last());
                s.held = smooth(0.0, TAKEN, t);
                if t < TAKEN {
                    s.left = s.at;
                }
                turn = lerp(TURN, 1.08, smooth(TAKEN, OVER, t));
                let hop = part(DRAWN, THIRD, t);
                let on = |d: Option<&Dot>, k: f32| d.map(|d| (*d, k));
                s.on = match t {
                    _ if t < MEETS => on(self.own.first(), smooth(SHORT + 0.10, MEETS, t)),
                    _ if t < DRAWN => on(drawn, 1.0),
                    _ if hop < 0.5 => on(self.own.last(), smooth(0.4, 0.0, hop)),
                    _ => on(self.hip.as_ref(), smooth(0.6, 1.0, hop)),
                };
                s.at = match t {
                    _ if t < TAKEN => s.at,
                    _ if t < SHORT => arc(s.left, short, part(TAKEN, OVER, t), 0.16 * g) + stretches,
                    _ if t < MEETS => arc(short + vec2(-0.07, 0.015) * g, seen(self.own.first()), part(SHORT + 0.10, MEETS, t), 0.03 * g),
                    _ if t < DRAWN => seen(drawn),
                    _ => arc(seen(self.own.last()), seen(self.hip.as_ref()), hop, 0.12 * g),
                };
                if t > SCRIBBLES {
                    s.away = s.away.max(0.0);
                }
            }
            // What is left of it: over to the wing that is nearer, and up with it, its tip on top.
            Beat::Stump => {
                if self.fresh {
                    (s.left, s.wing, s.on, s.held) = (s.at, usize::from(s.at.x < 0.0), None, 0.0);
                }
                s.free = smooth(FLIPS, 0.0, t);
                turn = lerp(TURN, [UPRIGHT, -UPRIGHT][s.wing], smooth(0.0, FLIPS, t));
                s.at = if t < FLIPS { s.left } else { wing };
            }
            // Nobody has it: it comes around its side by itself, draws what is missing, and is gone as it has come.
            Beat::Chokes if t >= JUMPS => {
                let m = [1.0, -1.0][s.wing];
                let drawn = self.face.as_ref().and_then(|f| f.lines.rows().last()).and_then(|l| l.last());
                let k = part(JUMPS, LANDS, t) * part(HIDES, ADDED, t);
                let (from, over) = (vec3(0.40 * m * g, 0.34 * g, 1.45), vec3(1.22 * m * g, 1.00 * g, 0.75));
                let to = if t < LANDS { self.own.first() } else { drawn };
                let to = to.map_or(home, |d| Belly::seen(c, d)).extend(0.0);
                let way = from.lerp(over, k).lerp(over.lerp(to, k), k);
                (s.at, s.deep) = (way.truncate(), way.z);
                turn = lerp(0.7 * m * smooth(0.0, 0.4, k), TURN, smooth(0.5, 1.0, k));
                s.on = if t < LANDS { self.own.first() } else { drawn }.map(|d| (*d, smooth(0.80, 1.0, k)));
                (s.free, s.held) = (1.0, 0.0);
                s.size = smooth(0.0, 0.22, k);
                s.away = if t < HIDES { -1.0 } else { 9.0 };
            }
            _ => s.away = s.away.max(0.0),
        }
        // It begins a mouth: that comes before all else.
        if self.demo < 0.85 && self.hand.is_none() && !self.bow.is_empty() && matches!(self.now, Beat::Nearer | Beat::Draw) {
            let k = along * (self.bow.len() - 1) as f32;
            let (a, b) = (&self.bow[k as usize], &self.bow[(k as usize + 1).min(self.bow.len() - 1)]);
            let on = Belly::seen(c, a).lerp(Belly::seen(c, b), k.fract());
            let there = smooth(0.0, 0.24, self.demo) * smooth(0.85, 0.70, self.demo);
            s.at = s.at.lerp(on, there);
        }
        // It goes the way it has come: its wing takes it by its far end, and is behind its back with it. (Whatever else goes on, and
        // whoever pokes it: nothing hangs in the air.)
        if s.away >= 0.0 {
            if s.away == 0.0 && s.held > 0.9 {
                s.away = TAKES;
            } else if s.away == 0.0 {
                s.wing = usize::from(s.at.x < 0.0);
            }
            s.away += c.dt;
            // (It may be in its wing already.)
            s.free = smooth(BEHIND, TAKES, s.away).min(s.free);
            s.held = s.held.max(smooth(0.0, TAKES, s.away)).min(s.free);
            s.size = smooth(AWAY, AWAY - 0.02, s.away).min(s.size);
            turn = s.turn;
            if s.away > 0.5 * TAKES {
                glide(&mut turn, [2.4, -2.4][s.wing], 0.05, c.dt);
            }
            if s.size == 0.0 {
                s.on = None;
            }
        }
        // Its belly says where that is: half of it is to be seen there, whatever its beak has told them. So it is, too, while a pointer is over
        // its belly and could draw there. While nobody is near nothing of it is seen.
        if s.size > 0.0 {
            s.peeks = 0.0;
        } else {
            if s.peeks == 0.0 {
                s.out = self.side;
            }
            // (First it has to be there: its wing has it until then.)
            let to = if shows && s.away > AWAY + 0.15 { 1.0 } else { 0.0 };
            s.peeks += (to - s.peeks).clamp(-c.dt / PEEKS, c.dt / PEEKS);
        }
        s.turn = turn;
        let by = (c.dt / s.takes).min(0.5);
        s.from = s.from.map(|(at, over, k)| (at, over, k - by)).filter(|f| f.2 > 1e-3);
        s.tip = s.touches(s.before(&c.skin.cam, g), |d| c.skin.stands(d));
        s.off = s.on.map_or(Vec3::ZERO, |(d, k)| c.skin.rig.stands(&d, &c.skin.cam).1 * k);
        let v = (s.at.x - was.x) / dt.max(1e-3);
        let sway = if s.free < 1.0 || s.held > 0.0 { 0.0 } else { (-0.10 * v).clamp(-0.45, 0.45) };
        s.sway.step(sway, 4.0, 0.32, dt);
    }
}

/// How the crayon is turned: in its wing with the tip up, on its way over its belly, and where it waits for people (radians). There its
/// wing holds it, so far from the tip (for each unit of its size).
const UPRIGHT: f32 = 3.30;
const LOW: f32 = 1.95;
const TURN: f32 = 0.62;
const GRASP: f32 = 0.28;
/// It puts the crayon away (seconds): it has got hold of it, that is behind its back, and gone.
const TAKES: f32 = 0.12;
const BEHIND: f32 = 0.30;
const AWAY: f32 = 0.44;
/// So long it takes to look out from there (seconds).
const PEEKS: f32 = 0.22;

/// Somebody takes it before it has come near, or while its crayon is elsewhere: so long it takes until all is in its place (seconds). And
/// what it had begun there itself is gone after so long.
const SLIDES: f32 = 0.15;
const PALES: f32 = 0.25;

/// From here to there, the middle of the way so far above the straight one.
fn arc(a: Vec2, b: Vec2, k: f32, by: f32) -> Vec2 {
    a.lerp(b, smooth(0.0, 1.0, k)) + Vec2::Y * by * bump(k)
}

impl Stick {
    /// The way from its tip to its other end: in its wing it stands upright; free, it leans towards us, as in a hand.
    fn up(&self) -> Vec3 {
        let turn = self.turn + self.sway.x;
        vec3(turn.sin(), turn.cos(), lerp(0.40, 0.20, self.held) * self.free)
    }
    /// Where its tip is while nobody but people have it: before the belly of a duck that is `g` large.
    fn before(&self, cam: &Cam, g: f32) -> Vec3 {
        cam.place(vec2(cam.x + self.at.x * cam.unit, cam.y - self.at.y * cam.unit), (1.04 - self.deep) * g + 0.10)
    }
    /// The same where it draws: there it touches the skin.
    fn touches(&self, before: Vec3, stands: impl Fn(&Dot) -> Vec3) -> Vec3 {
        self.on.map_or(before, |(d, k)| before.lerp(stands(&d), k))
    }
    /// Its wing goes for its far end.
    fn reach(&self, g: f32) -> [Reach; 2] {
        let m = [1.0, -1.0][self.wing];
        let to = self.tip + self.up().normalize_or(Vec3::Y) * END * self.size * g;
        // It lies on its belly there and not in it, or the line around it would be torn.
        let to = to + (Vec3::Z * 0.47 - self.off * 0.13);
        let r = Reach { to, along: vec3(-1.13 * m, 0.33, 0.48) + self.off * 0.53, out: vec3(0.86 * m, -0.19, 0.42), round: 0.42, grip: self.held };
        [0, 1].map(|i| if i == self.wing { r } else { Reach::default() })
    }
}
/// When the stump is up in its wing (`Beat::Stump`, seconds); when it has seen enough of that and looks at people; when it has no words for
/// it; and when its belly has some.
const FLIPS: f32 = 0.24;
const SEES: f32 = 0.90;
const FLAT: f32 = 1.42;
const STARES: f32 = 1.85;

/// So far from its tip a wing goes for it that reaches out for it, and there it holds it, at its very end. So much shorter than that is a
/// crayon of which nothing is left; so far a wing can push it ahead of itself; and so steeply it stands on the skin (for each unit of its
/// length).
const END: f32 = 0.28;
const LAST: f32 = 0.43;
const WORN: f32 = 0.25;
const AHEAD: f32 = 0.08;
const CLEAR: f32 = 0.34;

/// When the crayon dots the first eye, and when it begins the mouth (`Beat::Nearer`, seconds). So long it takes to draw its belly in, to
/// sleep.
const EYE: f32 = 0.50;
const BEGINS: f32 = 0.86;
const SUCKS: f32 = 2.1;
/// So much later its belly is out again and at the crayon; it has laughed about that, and has had a look at what has come of it.
const BUMPS: f32 = SUCKS + 0.10;
const LOOKS: f32 = SUCKS + 1.55;
const DOZES: f32 = 2.3;
/// When its belly wakes up while it sleeps (`DOZE`, seconds): it looks to the left, to the right, blinks, and speaks when that is over. So
/// long after that has begun its beak has heard it. And what that claims then: line by line in "mouth".
const LOOKS_UP: f32 = 1.10;
/// That is what the crayon does: nobody holds it any more, so it slips down there, falls for so long, and hops once. It lies on the ground beside a
/// foot then, so far before the middle of the duck (for each unit of its size).
const SLIPS: f32 = 0.46;
const FALLS: f32 = 0.30;
const HOPS: f32 = 0.20;
const BEFORE: f32 = 0.95;
const THICK: f32 = 0.056;
const HEARS: f32 = 1.15;
const AWAKE: usize = 6;
/// When it begins each of the two feet, and how long it takes to draw one.
const STEPS: [f32; 2] = [0.36, 0.60];
const STROKE: f32 = 0.13;
/// When it draws the mouth itself (`Beat::Alone`, seconds): its wing has the crayon; that is over its belly, as far as a wing gets; it
/// does not stretch any longer; its belly has come up to the crayon; the mouth is there; the third eye is there; and it puts it away.
const TAKEN: f32 = 0.28;
const OVER: f32 = 0.55;
const SHORT: f32 = 1.50;
const MEETS: f32 = 1.85;
const DRAWN: f32 = 3.05;
const THIRD: f32 = 3.40;
const SCRIBBLES: f32 = 3.66;
/// When its belly swells for want of a mouth (`Beat::Chokes`, seconds): the last time it stays so. The crayon jumps out, is there, has drawn a
/// mouth, and is behind its back again; that has sprung open; and on it goes.
const PUFFS: [f32; 3] = [0.15, 0.60, 1.05];
const JUMPS: f32 = 1.40;
const LANDS: f32 = 1.78;
const ADDED: f32 = 2.10;
const HIDES: f32 = 2.46;
const OPENS: f32 = 2.26;
const GONE: f32 = 2.50;

// ---- what it looks like ----

impl Belly {
    fn poses(&mut self) -> Pose {
        use Beat::*;
        let (t, s) = (self.t, self.side);
        let mut p = Pose { life: 0.6, curious: 0.0, belly: 0.5 * self.big, ..Pose::default() };
        let q = &mut p;
        match self.now {
            Fetches => {
                let back = hold(t, 0.50, 0.14, 0.12);
                let out = smooth(0.40, 0.56, t);
                let m = [1.0, -1.0][self.stick.wing];
                mien::CURIOUS.looking(-0.3 * m, 0.3).on(q, back);
                mien::HAPPY.strong(0.8).on(q, out);
                q.wing[self.stick.wing] = Wing { raise: 0.55 * back + 1.05 * out, swing: -1.30 * back + 0.55 * out, twist: 0.0 };
                q.lean.y = -0.26 * m * back;
                q.head.y = -0.20 * m * back;
                q.squash += 0.05 * bump(part(0.40, 0.72, t)) - 0.05 * back;
                // It looks down: where are they to draw? There is its beak.
                let down = smooth(0.78, 0.98, t);
                mien::CURIOUS.looking(0.0, -1.0).on(q, down);
                q.head.x = -0.45 * down;
                q.lean.x = 0.06 * down;
            }
            Nearer => {
                for (i, a) in [(1, 0.04), (0, 0.38)] {
                    let up = bump(part(a, a + 0.32, t));
                    q.foot[i].at += vec3(0.0, 0.11, 0.05) * up;
                    q.foot[i].pitch += 0.25 * up;
                    q.roll += [0.045, -0.045][i] * up;
                    q.squash += 0.03 * up;
                }
                mien::CURIOUS.looking(0.0, -1.0).on(q, 1.0);
                q.head.x = -0.34 * smooth(1.3, 0.8, t);
                self.arms(q, smooth(0.10, 0.45, t));
                for at in [EYE, EYE + 0.32] {
                    let ouch = hold(t - at, 0.26, 0.03, 0.16);
                    mien::TICKLED.on(q, ouch);
                    q.squash -= 0.045 * ouch;
                }
            }
            Draw => self.poses_there(q),
            Alone => {
                self.arms(q, 1.0);
                mien::CURIOUS.looking(0.1, -1.0).on(q, 1.0);
                q.head.x = -0.24;
                // Its wing does not get there. Up on its toes, as long as it can be, and with all its might: still not.
                let far = smooth(OVER - 0.05, OVER + 0.25, t) * smooth(SHORT + 0.04, SHORT - 0.06, t);
                let hard = bump(part(OVER + 0.15, OVER + 0.42, t)) + hold(t - OVER - 0.50, 0.42, 0.10, 0.06);
                mien::HUFFY.looking(0.0, -0.8).on(q, far);
                q.face.eye = q.face.eye.map(|e| e.mix(Eye::SQUEEZE, hold(t - OVER - 0.52, 0.40, 0.06, 0.06)));
                q.squash += (0.08 + 0.06 * hard + 0.010 * osc(t, 9.0) * hard) * far;
                q.head.x += 0.30 * far;
                q.hips.y += 0.05 * far;
                for f in &mut q.foot {
                    (f.pitch, f.at.y) = (-0.5 * far, 0.09 * (0.5 * far).sin());
                }
                // Well, then its belly has to go there. It moves that to and fro under the crayon, and looks at the sky: it has nothing to do
                // with it.
                q.squash -= 0.07 * hold(t - SHORT, 0.30, 0.06, 0.18);
                let up = smooth(SHORT + 0.02, MEETS - 0.10, t) * smooth(DRAWN + 0.20, DRAWN, t);
                q.belly = lerp(q.belly, 0.8, up);
                q.lean.x = 0.30 * up;
                q.lean.y = lerp(0.20, -0.34, part(MEETS, DRAWN, t)) * up;
                let sky = smooth(MEETS - 0.10, MEETS + 0.15, t);
                mien::SMUG.looking(0.7 * s, 0.9).on(q, sky);
                q.head = q.head.lerp(vec3(0.02, 0.34 * s, 0.05 * osc(t, 0.8)), sky);
                q.face.purse = lerp(q.face.purse, 0.8, sky);
                let ouch = hold(t - THIRD, 0.45, 0.05, 0.2);
                mien::TICKLED.on(q, ouch);
            }
            Stump => {
                let m = [1.0, -1.0][self.stick.wing];
                let (up, sees) = (smooth(0.02, FLIPS, t), smooth(SEES, SEES + 0.14, t));
                mien::STARTLED.looking(0.9 * m * (1.0 - sees), 0.05).on(q, 1.0);
                q.beak = 0.10 * up;
                q.head = vec3(0.02, 0.50 * m, -0.08 * m) * up * (1.0 - sees);
                q.squash += 0.035 * up;
                mien::SPEECHLESS.looking(0.0, 0.05).on(q, smooth(FLAT, FLAT + 0.12, t));
                wings(q, 0.60, -0.10);
                q.wing[self.stick.wing] = Wing { raise: 1.50 * up, swing: 0.40 * up, twist: 0.0 };
            }
            Judges => {
                mien::HUFFY.looking(0.9 * s, 0.25).on(q, 1.0);
                q.yaw = 0.14 * s;
                q.head = vec3(0.12, 0.62 * s, 0.0);
                q.squash += 0.03;
                wings(q, 0.42, 0.10);
            }
            Chokes => {
                // Not a word from down there. It could not be more pleased with itself; and what goes on under its beak nobody tells it.
                mien::SMUG.looking(0.7 * s, 0.9).on(q, 1.0);
                q.yaw = 0.14 * s;
                q.head = vec3(0.12, 0.50 * s, 0.05 * osc(t, 0.8));
                q.squash += 0.03;
                q.tail.x = 0.45 * osc(t, 2.2);
                wings(q, 0.55, -0.35);
                let full = self.swells();
                q.belly = lerp(0.5, 1.0, full);
                q.breath = 9.0 * full;
                q.squash += (0.012 * osc(t, 12.0) * smooth(PUFFS[2], PUFFS[2] + 0.2, t) - 0.08) * full;
                q.lean.x = 0.17 * full;
                q.flush = 0.14 * full;
            }
            Answers | Asks | Me => self.hears(q),
            Claims => {
                // Its chest out, its beak up. Only its eyes go down for a moment: something moves there.
                let m = if self.rounds % 2 == 0 { mien::HUFFY.strong(0.9) } else { mien::SMUG };
                m.looking(0.0, 0.20).on(q, 1.0);
                q.head = vec3(0.14, 0.10 * s, 0.0);
                q.squash += 0.035;
                wings(q, 0.60, -0.45);
                let down = hold(t - 1.05, 0.40, 0.08, 0.10).max(if self.poked { smooth(0.0, 0.1, t) } else { 0.0 });
                q.face.look = [q.face.look[0], lerp(q.face.look[1], -1.0, down)];
                q.flush = 0.30 * self.rounds as f32;
            }
            Truth => {
                // Its beak is shut. It looks down there.
                let flat = smooth(0.10, 0.22, t);
                mien::STARTLED.looking(0.0, -1.0).on(q, 1.0);
                mien::SPEECHLESS.on(q, smooth(1.25, 1.40, t));
                (q.beak, q.cheek) = (0.0, [0.45; 2]);
                q.head.x = -0.20 * flat;
                q.squash -= 0.03 * flat;
                wings(q, 0.50, -0.20);
                q.flush = 0.30 * self.rounds as f32 + 0.30 * smooth(0.3, 1.2, t);
            }
            Swells => {
                q.belly = lerp(0.5, 1.0, back_out(part(0.0, 0.55, t)));
                q.squash += 0.05 * smooth(0.0, 0.5, t);
                mien::STARTLED.looking(0.0, -1.0).on(q, smooth(0.10, 0.25, t));
                q.beak *= 0.5;
                q.head.x = -0.16;
                let up = smooth(0.35, 0.60, t);
                wings(q, lerp(0.5, 1.3, up), lerp(-0.2, 0.9, up));
                q.flush = 0.4;
            }
            Covers => {
                // It bends over it (and presses on it, too): so its wings get as far as they can.
                let (off, r) = (smooth(0.0, 0.9, self.tires()), self.chase);
                q.belly = 0.5 * off;
                q.squash -= 0.05 * (1.0 - off);
                // Then it looks at people: there is nothing to be seen here. It hears that there is, looks there, and throws itself onto it.
                let shows = hold(t - 0.62, 0.95, 0.10, 0.08) + hold(t - LEAKS[1].0 - 1.05, 0.9, 0.10, 0.2);
                let hears = LEAKS.iter().map(|(at, _)| hold(t - at - 0.16, CHASES, 0.05, 0.14)).sum::<f32>();
                mien::HUFFY.looking(0.5 * r, -0.9).on(q, 1.0);
                mien::STARTLED.strong(0.8).looking(0.0, 0.05).on(q, shows);
                mien::STARTLED.looking(0.7 * self.slips, -0.8).on(q, hears);
                (q.beak, q.cheek) = (0.0, [0.6; 2]);
                let works = (1.0 - off) * (1.0 - shows);
                q.head = vec3(-0.30 + 0.12 * shows, 0.12 * r, 0.04 * osc(t, 1.6) * works) * (1.0 - off);
                q.lean = vec3(BENDS, 0.0, -0.16 * r + 0.035 * osc(t, 1.6) * works) * (1.0 - off);
                (q.yaw, q.hips.x) = (0.25 * r * (1.0 - off), -0.03 * r * (1.0 - off));
                q.flush = lerp(0.45, 0.6, smooth(0.0, 2.0, t));
                wings(q, lerp(0.90, 0.25, off), lerp(1.1, 0.2, off));
            }
            Tells => {
                // Not a feather moves. Only the red rises, up to the top of its head; and once it blinks.
                q.belly = lerp(1.0, 0.5, smooth(0.2, 0.8, t));
                mien::STARTLED.looking(0.0, 0.0).on(q, 1.0);
                q.beak = 0.10;
                q.squash += 0.05;
                q.flush = lerp(0.55, 1.0, smooth(0.35, 1.7, t));
                if self.poked {
                    wings(q, 1.35, 0.15);
                } else {
                    wings(q, 0.25, 0.10);
                }
                blinks(q, blink(t - 1.35));
            }
            Ends | Goes => {}
        }
        p
    }
    /// Whatever else goes on, one wing puts the crayon away.
    fn puts_away(&self, p: &mut Pose) {
        let away = self.stick.away;
        if away >= 0.0 {
            let (k, back) = (hold(away, AWAY + 0.18, 0.05, 0.16), smooth(TAKES, BEHIND - 0.06, away));
            let w = &mut p.wing[self.stick.wing];
            *w = Wing { raise: lerp(w.raise, lerp(1.25, 0.55, back), k), swing: lerp(w.swing, lerp(-0.10, -1.30, back), k), twist: w.twist };
        }
    }
    /// All that goes on stands still, and it with it: they add something to the face on its belly. It must not laugh, and cannot help looking
    /// where the crayon goes. After that it has had enough; and then it hears that its belly has not.
    fn poses_more(&self, p: &mut Pose) {
        let m = &self.more;
        if m.waits < 1e-3 {
            return;
        }
        let (t, s, mut q) = (m.t, self.side, *p);
        q.life = 0.0;
        match m.turn {
            _ if m.hand() => {
                let to = self.stick.at / self.size();
                let hard = smooth(0.0, 2.5, self.stroke);
                let (shiver, full) = (smooth(0.0, 0.10, self.shiver), self.shivers % 2 == 1);
                let shakes = 0.25 + shiver * (0.30 + 0.45 * hard);
                let look = vec2((to.x / 0.42).clamp(-1.0, 1.0), lerp(-1.0, -0.45, part(0.15, 0.80, to.y)));
                mien::CURIOUS.looking(look.x, look.y).on(&mut q, 1.0);
                mien::TICKLED.on(&mut q, if full { 0.0 } else { shiver });
                // (Its beak is shut, and its cheeks are full of what must not get out.)
                (q.beak, q.cheek) = (0.0, [0.75 + 0.35 * hard.max(if full { shiver } else { 0.0 }); 2]);
                (q.face.blush, q.face.purse) = (1.4, 0.9);
                q.face.tears = 0.8 * smooth(1.5, 3.5, self.stroke);
                q.head = vec3(-0.12 + 0.10 * hard, 0.14 * look.x, 0.05 * osc(t, 9.0) * shakes);
                for (i, w) in q.wing.iter_mut().enumerate() {
                    w.raise += 0.25 * hard + 0.16 * osc(t + 0.4 * i as f32, 9.0) * shakes;
                }
                q.tail.x += 0.6 * osc(t, 6.0) * shakes;
            }
            // (There is no crayon. It looks at the sky, has both wings behind its back, and whistles.)
            1 if m.hides => {
                let whistles = smooth(0.75, 0.95, m.since);
                mien::SMUG.looking(-0.55 * s, 0.85).on(&mut q, 1.0);
                (q.beak, q.face.smile, q.face.purse) = (0.0, lerp(0.4, 0.0, whistles), 0.95 * whistles);
                q.head = vec3(0.16, -0.16 * s, 0.05 * osc(t, 1.3) * whistles);
                wings(&mut q, 0.50, -1.25);
            }
            1 => {
                mien::HUFFY.looking(0.0, 0.10).on(&mut q, 1.0);
                q.beak = 0.0;
                q.head = vec3(0.10, 0.0, 0.05 * s);
                wings(&mut q, 0.60, -0.45);
            }
            // (Found out. It looks where that sticks out, and then at people.)
            2 if m.hides => {
                let back = smooth(1.00, 1.15, m.since);
                mien::STARTLED.looking(0.95 * s, -0.45).on(&mut q, 1.0);
                mien::SPEECHLESS.looking(0.0, 0.0).on(&mut q, back);
                (q.beak, q.cheek) = (0.0, [0.45; 2]);
                q.head = vec3(-0.06, 0.26 * s * (1.0 - back), 0.0);
                wings(&mut q, 0.50, lerp(-1.25, -0.60, smooth(0.0, 0.25, m.since)));
            }
            // (A voice that it does not know. Down there is nobody whom it knows of: it looks to both sides.)
            2 if !self.knows && matches!(self.now, Beat::Judges | Beat::Answers) => {
                let to = hold(m.since - 0.45, 0.50, 0.08, 0.08) - hold(m.since - 1.10, 0.60, 0.08, 0.08);
                mien::STARTLED.looking(-0.95 * s * to, 0.0).on(&mut q, 1.0);
                q.beak = 0.08;
                q.head = vec3(0.04, -0.30 * s * to, 0.0);
                wings(&mut q, 0.75, 0.10);
            }
            2 => {
                mien::STARTLED.looking(0.0, -1.0).on(&mut q, 1.0);
                mien::SPEECHLESS.on(&mut q, smooth(0.85, 1.00, m.since));
                (q.beak, q.cheek) = (0.0, [0.45; 2]);
                q.head = vec3(-0.20, 0.0, 0.0);
                wings(&mut q, 0.50, -0.20);
            }
            _ => {}
        }
        // That was too much.
        let ha = hold(self.laughs, 0.95, 0.04, 0.25);
        if ha > 0.0 && !m.draws {
            mien::LAUGH.on(&mut q, ha);
            q.head.x = lerp(q.head.x, 0.20, ha);
            q.squash += 0.045 * osc(self.laughs, 4.2) * ha;
            q.wing.iter_mut().for_each(|w| w.raise += 0.35 * osc(self.laughs, 4.2) * ha);
        }
        *p = p.mix(&q, m.waits);
    }
    /// It has something to say and no mouth: so far its belly is blown up with that.
    fn swells(&self) -> f32 {
        let t = self.t;
        0.65 * bump(part(PUFFS[0], PUFFS[0] + 0.36, t)) + 0.8 * bump(part(PUFFS[1], PUFFS[1] + 0.36, t)) + smooth(PUFFS[2], PUFFS[2] + 0.22, t) * smooth(OPENS + 0.10, OPENS, t)
    }
    /// Its wings are out of the way.
    fn arms(&self, q: &mut Pose, k: f32) {
        wings(q, (1.15 - 0.60 * self.bows) * k, -0.35 * k);
    }
    /// They draw, or it waits for that.
    fn poses_there(&mut self, q: &mut Pose) {
        let (t, s) = (self.t, self.side);
        self.arms(q, 1.0);
        if let Some(at) = self.hand {
            // It must not laugh. It must not. All of it trembles but the skin that is drawn on.
            q.life = 0.0;
            let hard = smooth(0.0, 2.5, self.stroke);
            let shakes = smooth(0.0, 0.10, self.shiver) * (0.55 + 0.45 * hard);
            let full = self.shivers % 2 == 1;
            let m = if full { mien::HUFFY.looking(0.0, 1.0) } else { mien::TICKLED };
            m.on(q, 1.0);
            (q.beak, q.cheek) = (0.0, [if full { 1.0 } else { 0.30 + 0.5 * hard }; 2]);
            q.face.tears = 0.8 * smooth(1.5, 3.5, self.stroke);
            q.face.blush = 1.4;
            q.head = vec3(0.10 * hard, at.x * -0.10, 0.05 * osc(t, 9.0) * shakes);
            for (i, w) in q.wing.iter_mut().enumerate() {
                w.raise += 0.25 * hard + 0.16 * osc(t + 0.4 * i as f32, 9.0) * shakes;
            }
            q.tail.x = 0.6 * osc(t, 6.0) * shakes;
            q.flush = 0.35 * hard;
        } else if self.trick_t >= 0.0 {
            self.poses_trick(q);
        } else {
            // As if it had nothing to do with it. One eye asks what takes them so long.
            let peeks = hold((t + 0.6).rem_euclid(2.6) - 1.7, 0.75, 0.12, 0.14);
            mien::SMUG.looking(0.85 * s, 0.35).on(q, 1.0);
            q.face.look = [lerp(q.face.look[0], -0.35 * s, peeks), lerp(q.face.look[1], -0.9, peeks)];
            q.head = vec3(0.08 * (1.0 - peeks), 0.36 * s * (1.0 - 0.55 * peeks), 0.03 * s);
            q.tail.x = 0.35 * osc(t, 2.2) * peeks;
            // They have only clicked: it looks down at the dot, and then at them.
            if let Some(x) = self.dot.filter(|_| self.drawn < LEAST) {
                let (down, up) = (hold(self.rest - 0.06, DOTTED - 0.06, 0.12, 0.12), hold(self.rest - DOTTED, 1.70, 0.12, 0.25));
                let to = (x / (0.45 * self.grown)).clamp(-1.0, 1.0);
                mien::CURIOUS.looking(0.6 * to, -1.0).on(q, down);
                q.head = q.head.lerp(vec3(-0.30, 0.22 * to, 0.0), down);
                mien::CURIOUS.looking(0.0, 0.05).on(q, up);
                q.head = q.head.lerp(vec3(0.0, 0.0, 0.14 * s), up);
            }
        }
        // That was too much. (The skin does not count any more: nobody draws just now.)
        let ha = hold(self.laughs, 0.95, 0.04, 0.25);
        if ha > 0.0 && self.hand.is_none() {
            mien::LAUGH.on(q, ha);
            q.head.x = lerp(q.head.x, 0.20, ha);
            q.squash += 0.045 * osc(self.laughs, 4.2) * ha;
            q.wing.iter_mut().for_each(|w| w.raise += 0.35 * osc(self.laughs, 4.2) * ha);
        }
    }
    /// It sleeps standing, so deeply (0 to 1), and nods; `t`: since it has dropped off.
    fn sleeps_on(&self, q: &mut Pose, z: f32, t: f32) {
        let nods = (t - 0.8).max(0.0);
        mien::ASLEEP.on(q, smooth(0.5, 0.8, z));
        q.head = q.head * (1.0 - z) + vec3(-0.30 - 0.05 * osc(nods, 0.7), 0.0, 0.16 * self.side) * z;
        q.squash += (0.035 * osc(nods, 0.7) - 0.03) * z;
    }
    fn poses_trick(&mut self, q: &mut Pose) {
        let (t, s) = (self.trick_t, self.side);
        match self.trick {
            SUCK => {
                let inn = smooth(0.25, 0.60, t) * smooth(SUCKS + 0.04, SUCKS, t);
                mien::HUFFY.looking(0.0, 0.8).on(q, smooth(0.0, 0.2, t));
                q.cheek = [1.25 * inn; 2];
                q.belly = lerp(q.belly, 0.0, inn);
                q.squash += 0.14 * inn + 0.007 * osc(t, 12.0) * inn;
                q.head.x = 0.14 * inn;
                q.crane.y = 0.05 * inn;
                q.flush = 0.45 * smooth(0.8, SUCKS, t) * smooth(SUCKS + 0.5, SUCKS, t);
                wings(q, 0.75, -0.6);
                mien::LAUGH.on(q, hold(t - SUCKS, 0.65, 0.05, 0.25));
                // What was that? It looks down, to where the crayon is.
                let down = hold(t - SUCKS - 0.62, 0.90, 0.12, 0.16);
                let to = (self.stick.at.x / (0.45 * self.grown)).clamp(-1.0, 1.0);
                mien::CURIOUS.looking(0.7 * to, -1.0).on(q, down);
                q.head = q.head.lerp(vec3(-0.30, 0.26 * to, -0.10 * to), down);
            }
            DOZE => {
                let z = smooth(0.10, 0.75, t) * smooth(DOZES + 0.03, DOZES, t);
                mien::SLEEPY.on(q, smooth(0.0, 0.35, t));
                self.sleeps_on(q, z, t);
                wings(q, lerp(1.15, 0.15, z), lerp(-0.35, 0.0, z));
                let up = hold(t - DOZES, 0.75, 0.03, 0.25);
                mien::STARTLED.on(q, up);
                q.squash += 0.06 * up;
            }
            _ => {
                mien::KEEN.looking(0.0, -1.0).on(q, hold(t, 0.95, 0.1, 0.1));
                let away = smooth(0.82, 1.00, t);
                mien::SMUG.looking(0.95 * s, 0.6).on(q, away);
                q.head = vec3(lerp(-0.22, 0.12, away), 0.55 * s * away, 0.05 * osc(t, 0.9) * away);
                // (Its wing is short: it draws its belly in and holds that up to it. Leaning back so far it would hang below its feet.)
                let out = hold(t - 0.12, 0.72, 0.18, 0.14);
                (q.lean.x, q.lean.y, q.hips.y) = (0.55 * out, -0.10 * out, 0.065 * out);
                q.belly = lerp(q.belly, 0.0, out);
                q.squash += 0.06 * out;
                q.tail.x = 0.4 * osc(t, 2.0) * away;
            }
        }
    }
    /// Somebody has said something, and it was not its beak.
    fn hears(&mut self, q: &mut Pose) {
        let (t, s) = (self.t, self.side);
        q.squash += 0.055;
        wings(q, 0.95, 0.10);
        mien::STARTLED.looking(0.0, 0.05).on(q, 1.0);
        q.beak = 0.0;
        match self.now {
            // It has slept through that, nearly.
            Beat::Answers if self.naps => {
                let z = smooth(HEARS + 0.03, HEARS, t);
                q.squash -= 0.055 * z;
                wings(q, lerp(0.95, 0.15, z), lerp(0.10, 0.0, z));
                self.sleeps_on(q, z, DOZES + t);
                q.squash += 0.06 * hold(t - HEARS, 0.75, 0.03, 0.25);
            }
            Beat::Answers => {
                // It takes a moment until that has got to its head. (When nobody was there it had drawn that itself.)
                let not = smooth(0.42, 0.30, t);
                if self.worn() < 1.0 || self.then == Beat::Answers {
                    let m = if self.left || self.then == Beat::Answers { mien::SMUG.looking(0.7 * s, 0.9) } else { mien::HUFFY.looking(0.9 * s, 0.25) };
                    m.on(q, not);
                    q.head = vec3(0.12 * not, 0.62 * s * not, 0.0);
                } else {
                    // (It was looking at people, for there is nothing left to draw with.)
                    mien::SPEECHLESS.looking(0.0, 0.05).on(q, not);
                }
                q.squash -= 0.03 * not;
                if self.left || self.knows {
                    // It knows by now who that is.
                    let down = smooth(0.75, 0.95, t);
                    mien::SPEECHLESS.on(q, smooth(1.1, 1.25, t));
                    q.face.look = [0.0, -down];
                    q.head.x = -0.24 * down;
                }
            }
            Beat::Asks => {
                q.beak = 0.12;
                let to = k!(t; 0 0, 0.25 -0.9, 0.85 -0.9, 1.12 0.9, 1.75 0.9, 2.0 0);
                q.head.y = 0.62 * to;
                q.yaw = 0.10 * to;
                q.face.look = [to, 0.1];
            }
            _ => {
                // It does not want to look. It has to look.
                let down = smooth(0.55, 1.20, t);
                q.face.look = [0.0, 0.1 - 1.1 * down];
                q.head.x = -0.32 * down;
                q.squash -= 0.05 * down;
                q.flush = 0.25 * smooth(1.2, 2.2, t);
                wings(q, lerp(0.95, 0.45, down), 0.1);
            }
        }
    }
    /// So long its wings have been too tired for this, seconds.
    fn tires(&self) -> f32 {
        self.t - if self.left { 2.6 } else { 4.9 }
    }
    /// Its mouth has got out from under its wings on this side, and says there what it can of its big sentence: half of that. (Where
    /// nobody has come it only gets out.)
    fn leaks(&mut self, c: &mut Ctx, side: f32) {
        // (On a narrow screen what it says hangs close to it: there it does not get so far.)
        self.leak = if c.free(side) < 2.6 { 0.14 } else { 0.33 };
        c.sound(Sound::Pop, 1.3, 0.4);
        c.soft.kick(Node::Belly, vec3(1.6 * side, 0.4, 1.4));
        if self.left {
            c.sound(Sound::Muffled, 1.0, 0.6);
            self.voices[1] = (0.0, 0.6);
            return;
        }
        if self.halves == 0 {
            // (That sentence has had its turn now.)
            self.big_one = find("belly").and_then(|k| lines(k, "big")).map_or(0, |(bag, all)| c.bags.draw(bag, all.len(), c.rng));
        }
        // (There, and nowhere else, are its words.)
        if self.knows_better(c, ["half", "rest"][self.halves.min(1) as usize], self.big_one, 0.5 * side) {
            self.halves += 1;
            // (All of its flesh leans over there with it.)
            let half = self.face.as_ref().map_or(0.0, |f| f.speaker()[1].x);
            c.bubble.beyond((self.gets(half) + half) * self.size() + LEANS);
        }
    }
    /// So far to the side that mouth gets that is half as wide as this: a wide one does not get as far.
    fn gets(&self, half: f32) -> f32 {
        (0.62 - 0.6 * half).clamp(0.20, 0.33).min(self.leak)
    }
    /// What the first thing is about that its belly says: it knows what is drawn on it, as far as one can tell that without looking twice. A
    /// ring can only say one thing. And of ever so much it does not know where to begin.
    fn first(&self, c: &Ctx) -> &'static str {
        let Some(f) = self.face.as_ref().filter(|_| !self.left) else { return "lazy" };
        let mut lines = f.lines.rows().iter().filter(|l| l.len() > 2);
        let ring = match (lines.next(), lines.next()) {
            (Some(l), None) => round_about(&l.iter().map(|d| c.skin.rig.lies(d).truncate()).collect::<Vec<_>>()),
            _ => false,
        };
        match f.lines.lines() {
            _ if ring && !f.has_mouth() => "ring",
            n if n >= MANY || self.drawn >= MUCH => "many",
            _ => "first",
        }
    }
    /// Its belly says this line of these (`Both::corrects`), on that side.
    fn knows_better(&mut self, c: &mut Ctx, occasion: &str, k: usize, side: f32) -> bool {
        let yes = self.both.corrects(c, occasion, k, side);
        if yes {
            self.heard(c, 1);
        }
        yes
    }
    /// Its mouth is out, and they have not got there yet.
    fn free(&self) -> f32 {
        if self.now == Beat::Covers { LEAKS.iter().map(|(at, _)| hold(self.t - at, CHASES + 0.35, 0.08, 0.12)).sum() } else { 0.0 }
    }

    /// The last of it: back to its own size, and one more word about it.
    fn goes_home(&mut self, c: &mut Ctx, q: &mut Pose) -> bool {
        let t = self.t;
        if self.at(0.0) {
            self.marks(c);
        }
        if self.at(0.30) && !self.left {
            self.both.say(c, "done");
            self.heard(c, 0);
        }
        mien::HUFFY.strong(0.8).looking(0.8 * self.side, 0.3).on(q, smooth(0.0, 0.2, t));
        q.head = vec3(0.08, 0.30 * self.side, 0.0);
        for (i, a) in [(0, 0.05), (1, 0.30)] {
            let up = bump(part(a, a + 0.26, t));
            q.foot[i].at.y += 0.08 * up;
            q.squash += 0.025 * up;
        }
        // (How red it was goes down slowly, whatever came before this.)
        q.flush = self.held.flush * (-c.dt / 0.45).exp();
        q.life = 1.0;
        t > if self.left { 1.3 } else { 2.4 }
    }
    /// The face stays on it, whatever it is called away to in the middle of this: all of it that is done, and not the stroke that they are at
    /// just now. So the one from the last time does not come back either, once they have put the crayon to its belly. (What it draws
    /// itself counts when that is finished; and one dot of theirs is no mouth yet.)
    fn keeps(&mut self, c: &mut Ctx) {
        let done = !matches!(self.now, Beat::Fetches | Beat::Nearer | Beat::Draw | Beat::Alone);
        let (Some(f), Some(deed), Some((secs, _))) = (&self.face, find("belly"), super::DEED.mark) else { return };
        if self.marked || self.left && !done {
            return;
        }
        let old = c.memory.skin.is_some();
        if self.hand.is_some() {
            if old && self.kept.is_none() {
                (c.memory.skin, *c.keeps) = (None, None);
                self.anew = true;
            }
            return;
        }
        let enough = done || self.anew || old || f.has_mouth() || self.drawn > MARKS;
        if !enough || self.kept.as_ref().is_some_and(|k| k.dots() == f.dots()) {
            return;
        }
        let mut f = f.clone();
        f.eyes = [1.0; 2];
        if self.more.any { f.read_on(c.skin.rig) } else { f.read(c.skin.rig) }
        let f = Rc::new(f);
        *c.keeps = Some(f.clone());
        c.memory.skin = Some((deed, c.now.unix + secs));
        if self.kept.replace(f).is_none() {
            c.asks.push(Ask::Save);
        }
    }
    /// From now on it wears the face by itself.
    pub fn marks(&mut self, c: &mut Ctx) {
        if !std::mem::replace(&mut self.marked, true) {
            if let Some(f) = &self.face {
                f.handed.set(Some(self.look));
                *c.keeps = Some(Rc::new(f.clone()));
            }
            self.both.mark(c);
        }
    }
}

impl Act for Belly {
    fn name(&self) -> &'static str {
        "belly"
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
    fn room(&self) -> Room {
        let g = if self.big > 0.0 { self.grown } else { 1.0 };
        let [left, right] = self.lies.unwrap_or_default();
        Room { left: left.max(1.75), right: right.max(1.75), up: (2.12 * g).max(2.75), down: if self.low > 0.0 { 0.65 } else { 0.45 } }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // A poke at its belly is a word with that, and no reason to stop.
        // (Nor are those that somebody goes on drawing with who has had his turn.)
        let speaks = self.closed || matches!(self.now, Beat::Chokes | Beat::Claims | Beat::Truth | Beat::Covers | Beat::Swells | Beat::Tells | Beat::Ends);
        let there = |r: Region| r == Region::Belly || self.now == Beat::Covers && matches!(r, Region::WingL | Region::WingR);
        if c.poke.is_some_and(|p| there(p.0)) && speaks {
            c.poke = None;
            (self.poked, self.left) = (true, self.left && self.now == Beat::Tells);
        }
        // (The cross is on its right if there is room. But on a telephone it may have to move over later on, and that would take the cross with it
        // over the edge: there it is where there is more room from the beginning.)
        let x = if c.free(1.0) >= 1.70 && c.area.w / c.full() >= PHONE || c.free(1.0) >= c.free(-1.0) { 1.0 } else { -1.0 };
        // (It is larger than it usually is: so that the way out is there wherever on it the pointer is, that may be further away, too.)
        let stop = self.both.step(c, vec2(1.55f32.min(c.free(x) - 0.18) * x, 2.45), 2.5 * NEAR);
        self.both.huff.still = true;
        if self.face.is_none() {
            self.begins_all(c);
        }
        let dt = self.both.dt(c);
        // (While they add something to it, and while there is a word about that, the clock of all this stands still. What is being said just
        // then goes on after that.)
        if self.waits_now() {
            self.was = self.t;
        } else {
            self.was = if std::mem::take(&mut self.fresh) { -1.0 } else { self.t };
            self.t += dt;
            self.quiet += c.dt;
        }
        if self.more.hand() {
            self.more.kept += c.dt;
        } else {
            self.voices.iter_mut().for_each(|v| v.0 += c.dt);
        }
        let hands = self.more.hand();
        self.more.rest += if self.more.draws { 0.0 } else { c.dt };
        if hands && !self.more.hand() && self.now == Beat::Claims && self.said {
            // (That was a poke, and more than that: out it comes.)
            (self.poked, self.quiet) = (true, self.quiet.max(APART));
        }
        self.more.t += c.dt;
        self.more.far = SLIDE[usize::from(c.means == Means::Touch)] * c.area.scale / c.unit;
        for t in [&mut self.rest, &mut self.laughs] {
            *t += dt;
        }
        self.shiver -= c.dt;
        self.lost = self.lost.take().map(|(f, k)| (f, k - c.dt / PALES)).filter(|l| l.1 > 0.0);
        self.pinched.1 += c.dt;
        if let Some(h) = &c.hand.hold {
            self.pinched = (vec2(h.from.x - c.spot.x, c.spot.y - h.from.y) / c.unit, 0.0);
        }
        if self.now != Beat::Fetches {
            self.stays(c);
        }
        let pressed = c.hand.hold.as_ref().is_some_and(|h| matches!(h.region, Region::Head | Region::Tuft | Region::Beak | Region::CheekL | Region::CheekR));
        glide(&mut self.bows, if pressed || self.both.huff.stops() { 1.0 } else { 0.0 }, 0.03, c.dt);
        self.strokes(c);
        match c.hand.hold.as_ref().filter(|h| h.region == Region::Belly) {
            Some(h) if !self.takes_more() => self.more.from = Some(vec2(h.to.x - c.spot.x, c.spot.y - h.to.y) / c.unit),
            Some(_) => {}
            None => self.more.from = None,
        }
        if self.hand.is_some() || self.more.hand() {
            c.bubble.makes_way();
            self.more.unread = c.bubble.hidden();
        }
        if self.waits_now() {
            if self.more.turn == 0 {
                c.bubble.stands(c.dt);
            }
            self.trades(c, dt);
        } else {
            self.next(c);
        }
        let part = (self.now, self.trick_t >= 0.0, if self.more.hand() { 9 } else { self.more.turn });
        self.begun = if part == self.part && self.t > 0.0 { self.begun + c.dt } else { 0.0 };
        self.part = part;
        self.keeps(c);
        self.guides(c, dt);
        self.dots(c, dt);
        self.grows(dt);
        self.off = 0.0;
        let (waits, hand) = (self.waits_now(), self.more.hand());
        glide(&mut self.more.waits, f32::from(waits), 0.030, c.dt);
        glide(&mut self.more.still, f32::from(hand), 0.025, c.dt);

        let word = self.open(1) * (1.0 - self.more.still);
        self.looks(word, c.dt);
        let mut p = self.poses();
        let over = match self.now {
            Beat::Ends => {
                let over = self.ends(c, &mut p);
                if over {
                    self.goes(Beat::Goes);
                }
                false
            }
            Beat::Goes => self.goes_home(c, &mut p),
            _ => false,
        };
        // (Its mouth on its belly waits, too, and does not blink: but for what that says just now.)
        self.look.open = lerp(self.look.open, word, self.more.waits);
        self.look.shut *= 1.0 - self.more.waits;
        self.poses_more(&mut p);
        self.puts_away(&mut p);
        // From one thing to the next it goes softly. Its face does that by itself, as each of them has it, and is quicker; only where the next
        // one begins it takes three or four pictures to get there from what the last one has left.
        let k = |soft: f32| 1.0 - (-c.dt / soft.max(0.001)).exp();
        let face = if self.begun < 0.12 { self.held.face.mix(&p.face, k(0.03)) } else { p.face };
        self.held = Pose { face, life: p.life, curious: p.curious, ..self.held.mix(&p, k(self.soft)) };
        *c.pose = self.held;
        c.pose.beak = c.pose.beak.max(0.42 * self.open(0) * (1.0 - self.more.still));
        c.pose.at.x += self.off;
        c.pose.size *= self.size();
        // Its belly speaks with all of itself. (After a meal it is round enough as it is.)
        c.pose.belly = (c.pose.belly + 0.16 * word) * (1.0 - 0.7 * smooth(1.0, 7.0, c.was.breath));
        self.full = round(&c.was);
        self.both.wear(c.pose);
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    fn slides(&self, on: Region, from: Vec2, to: Vec2) -> bool {
        on == Region::Belly && self.more.from.unwrap_or(from).distance(to) > self.more.far && self.takes_more()
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        if self.both.wants(at) {
            return true;
        }
        if self.pinched.1 < 3.0 && self.pinched.0.distance(at) < 0.10 {
            return false;
        }
        // On its belly it draws; and the crayon itself can be taken, wherever that waits. (Its face is its face, unless the crayon is right
        // before that.)
        let s = &self.stick;
        let up = vec2(s.turn.sin(), s.turn.cos()) * crayon::LONG * self.size();
        let k = ((at - s.at).dot(up) / up.length_squared()).clamp(0.0, 1.0);
        let near = if matches!(on, Some(Region::Head | Region::CheekL | Region::CheekR | Region::Beak | Region::Tuft)) { 0.12 } else { s.near };
        self.draws() && (on == Some(Region::Belly) || s.size > 0.5 && at.distance(s.at + up * k) < near)
    }
    fn pads(&self) -> bool {
        self.draws()
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn reach(&self) -> [Reach; 2] {
        let g = self.size();
        if self.shush > 0.0 || self.holds > 0.0 {
            return self.grips();
        }
        if self.stick.held > 0.0 {
            return self.stick.reach(g);
        }
        let high = self.face.as_ref().map_or(MIDDLE, Face::high);
        [0, 1].map(|i| {
            let m = [1.0, -1.0][i];
            // (At first its belly falls under them: there they let go a little, or they would be drawn out too far.)
            let falls = if self.now == Beat::Covers { hold(self.t, 0.16, 0.02, 0.07) } else { 0.0 };
            let mut r = over_it(m, high, g, self.full, self.cover * (1.0 - 0.10 * falls));
            // (Down the side of a belly that is full, or they would bend around it, and not lie on it.)
            r.along.y -= 1.2 * (self.full - 0.5).max(0.0);
            // The one on the side where its mouth is out has not far to go: it comes down its flank, and stops right beside that. (Any shorter
            // it would point at us, and be a stump.)
            let near = (self.chase * m).max(0.0);
            r.along = r.along.lerp(vec3(-0.63 * m, r.along.y - 0.3, 0.1), near);
            // (Now the one gets a little further, now the other. And both of them go where its mouth has gone.)
            let far = lerp(0.12 - 0.16 * self.strain[i], -0.05 * self.strain[i], near);
            let out = (0.30 * self.full - 0.25) * near;
            r.to += vec3(far * m + 0.21 * self.chase, 0.05 * self.strain[i] - 0.06 * self.chase.abs(), out) * g;
            r
        })
    }
    fn voice(&self) -> f32 {
        self.off + self.rump
    }
    fn crown(&self, p: &Pose) -> f32 {
        if self.low > 0.0 {
            return self.low;
        }
        // (Whoever asks how much sky it needs asks about a duck of the usual size.)
        CROWN * if p.size == 1.0 && self.big > 0.02 { self.grown } else { p.size } + p.at.y
    }
    fn pace(&self) -> f32 {
        if self.now == Beat::Draw && self.hand.is_none() && self.falls() < 0.0 { 24.0 } else { crate::pace::USUAL }
    }
    fn pack(&mut self, dt: f32) -> bool {
        let (first, cross) = (self.packs == 0.0, self.both.packs(dt));
        self.packs += dt.max(1e-3);
        let there = self.packs < 0.30;
        if let Some(k) = self.kept.as_ref().filter(|_| !self.marked) {
            // Whoever wears it next takes it over as it looks now. (If nobody does, it goes along with the crayon.)
            if first {
                k.asleep.set(self.face.as_ref().is_some_and(|f| f.asleep.get()));
                k.handed.set(Some(self.look));
                k.cut.set(matches!(self.now, Beat::Answers | Beat::Asks | Beat::Me | Beat::Claims | Beat::Truth | Beat::Swells | Beat::Covers));
            } else if !there {
                k.handed.set(None);
            }
        }
        there | cross
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let there = 1.0 - smooth(0.0, 0.28, self.packs);
        if let Some(f) = self.face.as_ref().filter(|_| !self.marked) {
            match self.kept.as_ref().filter(|k| self.packs > 0.0 && k.handed.get().is_none()) {
                // (That has been taken over by now: only the stroke that was not done goes.)
                Some(k) => f.show_rest(rig, cam, k.lines.lines(), there),
                None => f.show(rig, cam, &Look { fresh: self.look.fresh * there, ..self.look }),
            }
            let (begun, fresh) = self.shown();
            if begun > 0 {
                let pen = Pen { colour: self.wax[0], fresh: fresh * there, ..CRAYON };
                self.ghost.paint(rig, cam, &|k| (k < begun).then_some(pen), &|_, _| Vec2::ZERO);
            }
            if let Some((own, fresh)) = &self.lost {
                own.show(rig, cam, &Look { fresh: fresh * there, ..Look::default() });
            }
        }
        let at = self.crayon(rig, cam);
        crayon::draw(rig, &crayon::At { size: at.size * there, ..at }, self.wax, cam);
        self.paper(rig, cam);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
    /// Under the crayon when that is on the ground, or near it.
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.stick.shade > 0.0 {
            let (g, m, there) = (self.size(), if self.stick.left.x < 0.0 { -1.0 } else { 1.0 }, 1.0 - smooth(0.0, 0.28, self.packs));
            let mid = cam.at(vec3((0.44 + 0.5 * crayon::LONG) * m, 0.0, BEFORE) * g);
            crate::fx::shade(c, body, mid, vec2(0.30, 0.075) * g * cam.unit, 0.24 * self.stick.shade * there);
        }
    }
}

impl Belly {
    /// First of all: how much room there is, which crayon it is, and what comes in between.
    fn begins_all(&mut self, c: &mut Ctx) {
        let past = self.both.past(c);
        self.tired = self.both.tired();
        self.knows = past.times > 0;
        self.wait = Wait::new(self.knows);
        // A new colour for every day. Those it has take turns; the last crayon has two ends.
        let n = (past.step as usize).min(WAXES.len());
        let k = match past.step as usize {
            0 => 0,
            s if s < WAXES.len() => if past.day == crate::mood::today(c.now) { s.saturating_sub(1) } else { s },
            _ => c.bags.draw("belly.wax", WAXES.len(), c.rng),
        };
        self.wax = [WAXES[k.min(WAXES.len() - 1)]; 2];
        if n >= WAXES.len() && past.step > WAXES.len() as u32 {
            self.wax[1] = WAXES[(k + 1) % WAXES.len()];
        }
        let face = Face::new(c.skin.rig, self.wax);
        self.bow = face.begun();
        self.ghost = Ink::of(self.bow.windows(2).map(<[Dot]>::to_vec).collect());
        self.face = Some(face);
        // (Where the screen ends beside its wing nobody would see the crayon in it, nor how that turns over when it is let go.)
        self.stick.wing = usize::from(c.free(1.0) < 1.75 && c.free(-1.0) > c.free(1.0));
        if c.means == Means::Touch {
            self.stick.near = 0.36;
        }
        // One thing in between, once in a round; not when it has talked back already, nor when it is tired.
        let asked = TRICKS.iter().any(|t| self.with.split('+').any(|w| w == *t));
        if asked || !c.memory.sulks.balked && !self.tired && self.with.is_empty() {
            self.trick = self.both.pick(c, "belly.trick", &TRICKS);
        }
        self.grown = Belly::fits(c);
        // Its belly speaks where there is more room for that, and it turns its face the other way.
        self.side = -c.side(1.9, 1.2);
    }
    /// So large that there is something to draw on, and no larger than the screen.
    fn fits(c: &Ctx) -> f32 {
        let u = c.full();
        let goal = if c.means == Means::Touch { MOST } else { NEAR * UNITS[1] * c.area.scale / u };
        let (wide, high) = (0.80 * c.area.w / (1.82 * u), (c.spot.y - c.area.y) / (2.2 * u));
        goal.clamp(1.2, MOST).min(wide).min(high).max(1.0)
    }
    /// In every step from then on that it comes nearer: people scroll the page, draw their window narrower, or turn their telephone. It gets
    /// as large as fits there, and glides to where both its wings are to be seen.
    fn stays(&mut self, c: &mut Ctx) {
        self.grown = lerp(Belly::fits(c), self.grown, (-8.0 * c.dt).exp());
        let wide = c.area.w / c.full();
        let words = crate::bubble::close(MOUTH * self.size() * c.unit, WORDS, c.area.scale.max(c.letters)) / c.unit;
        let mut reaches = [(WINGS * self.size()).max(words.min(HALF * wide)); 2];
        if self.low > 0.0 && self.t < UP && wide < PHONE {
            // It lies there, from one side of a telephone to the other. What is far from its spot is drawn out by the view: so that is nearer to
            // its beak. (Before it gets up it is under its feet again.)
            reaches = [wide - BEAK; 2];
            reaches[usize::from(self.side < 0.0)] = BEAK;
        }
        self.both.stays(c, reaches);
    }
    /// Its two eyes come, one after the other, also when somebody has taken the crayon meanwhile.
    fn dots(&mut self, c: &mut Ctx, dt: f32) {
        if self.now == Beat::Fetches {
            return;
        }
        let was = self.eyed;
        self.eyed = if self.now == Beat::Nearer { self.t } else { was + dt };
        for (k, at) in [EYE, EYE + 0.32].into_iter().enumerate() {
            if was < at && self.eyed >= at {
                c.sound(Sound::Pop, 1.5 + 0.25 * k as f32, 0.45);
                // (The skin under their hand keeps still.)
                if self.hand.is_none() {
                    c.soft.kick(Node::Belly, vec3(0.0, 0.0, -0.9));
                }
            }
        }
        let first = self.eyes();
        if let Some(f) = &mut self.face {
            f.eyes = first.map(|k| [EYE, EYE + 0.32][k]).map(|at| back_out(part(at, at + 0.14, self.eyed)));
        }
    }
    fn grows(&mut self, dt: f32) {
        let t = self.t;
        self.big = match self.now {
            Beat::Fetches => 0.0,
            Beat::Nearer => 0.5 * back_out(part(0.06, 0.36, t)) + 0.5 * back_out(part(0.40, 0.70, t)),
            Beat::Ends => self.big,
            Beat::Goes => (self.big - dt / 0.55).max(0.0),
            _ => self.big + (1.0 - self.big).clamp(-dt / SLIDES, dt / SLIDES),
        };
        // Its wings over its belly.
        let to = match self.now {
            Beat::Swells => smooth(0.60, 0.80, t),
            Beat::Covers => smooth(0.9, 0.0, self.tires()),
            _ => 0.0,
        };
        // (Knocked off they are gone at once, and spring up.)
        self.cover += (to - self.cover).clamp(-dt / 0.10, dt / 0.10);
        let tug = |i: usize| (0.6 * osc(t, 1.6) * [1.0, -1.0][i] + 0.35 * osc(t + 0.13 * i as f32, 8.0)) * hold(t, 99.0, 0.3, 0.1);
        self.strain = if self.now == Beat::Covers { [tug(0), tug(1)] } else { [0.0; 2] };
        // Its mouth, and they after it. (Once they are gone it is where it was drawn, and says the rest there.)
        let there = |later: f32| LEAKS.iter().rev().find(|(at, _)| self.now == Beat::Covers && t >= at + later).map_or(0.0, |l| l.1);
        let (slips, chase) = (there(0.0), there(CHASES));
        glide(&mut self.slips, slips, 0.028, dt);
        glide(&mut self.chase, chase, 0.050, dt);
        let [mid, half] = self.face.as_ref().map_or([Vec2::ZERO; 2], Face::speaker);
        let far = self.gets(half.x) * self.slips - mid.x * self.slips.abs();
        self.look.pressed = self.pinched.1 < 0.5;
        self.look.slips = vec2(far.clamp(-0.45, 0.45), (0.22 - mid.y).clamp(-0.10, 0.02) * self.slips.abs());
    }
    /// What the face on its belly does.
    fn looks(&mut self, word: f32, dt: f32) {
        let t = self.t;
        let ring = match self.now {
            Beat::Swells => 0.0,
            Beat::Covers => smooth(0.0, 0.10, t) * smooth(0.6, 0.0, self.tires()) * (1.0 - 0.9 * self.free()),
            _ => 0.0,
        };
        let full = match self.now {
            Beat::Swells => smooth(0.05, 0.5, t) * smooth(0.85, 0.75, t),
            Beat::Chokes => (0.7 * self.swells() * smooth(JUMPS, JUMPS - 0.12, t)).max(hold(t - OPENS, 0.40, 0.03, 0.12)),
            _ => 0.0,
        };
        let mumbles = if self.now == Beat::Covers { 0.22 * osc(t, 5.0) * ring } else { 0.0 };
        glide(&mut self.look.ring, ring, 0.02, dt);
        let up = if self.wakes() { self.trick_t - LOOKS_UP } else { -1.0 };
        glide(&mut self.look.glance, hold(up - 0.42, 0.36, 0.06, 0.06) - hold(up, 0.38, 0.06, 0.06), 0.02, dt);
        // (Nothing on it can speak: it can only stare.)
        glide(&mut self.look.stares, if self.now == Beat::Chokes { hold(t - 0.05, OPENS, 0.20, 0.15) } else { 0.0 }, 0.02, dt);
        self.look.open = word.max(self.eager()).max(full) + mumbles;
        self.look.shut = match self.now {
            Beat::Draw => blink(up - 0.86),
            Beat::Judges => blink(t).max(blink(t - 0.32)),
            Beat::Claims => blink(t - 0.55),
            Beat::Truth => blink(t - 1.4),
            Beat::Covers => 0.55 * self.look.ring,
            Beat::Tells => blink(t - 2.1),
            _ => 0.0,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::scene::Scene;
    use super::*;
    use std::cell::RefCell;
    use std::f32::consts::TAU;

    /// What the last picture shows: the crayon, the tips of both wings, the last line that is drawn on its belly, the last of the two feet, and the
    /// third eye (on the stage); and as it is seen, where the tip of the crayon is, so far each of its wings is from that, where that line is,
    /// and where that is when it has slipped away from there (pixels of the picture).
    #[derive(Clone)]
    struct Shot {
        crayon: crayon::At,
        tip: Vec2,
        red: f32,
        wings: [Vec3; 2],
        ink: Vec<Vec3>,
        foot: Vec<Vec3>,
        third: Option<Vec3>,
        off: [f32; 2],
        line: Vec<Vec2>,
        mouth: Vec<Vec2>,
        /// And so far the crayon is from each of the two eyes that are drawn there (on the stage, as it is seen).
        eyes: [f32; 2],
    }
    /// The act itself, and a test may look into it.
    struct Open(Rc<RefCell<Belly>>, Rc<RefCell<Option<Shot>>>);
    impl Act for Open {
        fn name(&self) -> &'static str {
            "belly"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.0.borrow_mut().step(c)
        }
        fn firm(&self) -> bool {
            true
        }
        fn room(&self) -> Room {
            self.0.borrow().room()
        }
        fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
            self.0.borrow().wants(at, on)
        }
        fn slides(&self, on: Region, from: Vec2, to: Vec2) -> bool {
            self.0.borrow().slides(on, from, to)
        }
        fn reach(&self) -> [Reach; 2] {
            self.0.borrow().reach()
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            let b = self.0.borrow();
            let last = |ink: &Ink| -> Vec<Vec3> { ink.rows().iter().rfind(|l| !l.is_empty()).into_iter().flatten().map(|d| rig.stands(d, cam).0).collect() };
            let (ink, foot) = b.face.as_ref().map_or_else(Default::default, |f| (last(&f.lines), last(&f.feet)));
            let wings = [Hook::WingL, Hook::WingR].map(|h| Vec3::from(rig.hook(h).translation));
            let seen = |p: Vec3| cam.stage(cam.at(p));
            let (crayon, line) = (b.crayon(rig, cam), ink.iter().map(|p| seen(*p)).collect());
            let low = seen(crayon.tip);
            let up = seen(crayon.tip + crayon.up.normalize() * crayon::LONG * crayon.size) - low;
            let far = |at: Vec2| (at - low).distance(up * ((at - low).dot(up) / up.length_squared().max(1e-6)).clamp(0.0, 1.0));
            let off = wings.map(|w| far(seen(w)));
            let eyes = [0, 1].map(|k| b.face.as_ref().and_then(|f| f.eye(k)).map_or(9.0, |d| far(seen(rig.stands(&d, cam).0))));
            let third = b.hip.map(|d| rig.stands(&d, cam).0);
            let slips = b.look.slips;
            let mouth = b.face.iter().flat_map(|f| f.lines.rows()).flatten().map(|d| {
                let (at, out) = rig.stands(d, cam);
                cam.at(at + Vec3::Y.cross(out).normalize_or(Vec3::X) * slips.x + Vec3::Y * slips.y)
            }).collect();
            *self.1.borrow_mut() = Some(Shot { crayon, tip: low, red: b.held.flush, wings, ink, foot, third, off, line, mouth, eyes });
            b.props(rig, cam);
        }
    }
    /// They play it. `with` as for the studio.
    struct Played {
        s: Scene,
        b: Rc<RefCell<Belly>>,
        shot: Rc<RefCell<Option<Shot>>>,
    }
    impl Played {
        fn new(with: &str) -> Self {
            let (b, shot) = (Rc::new(RefCell::new(Belly::new(with))), Rc::new(RefCell::new(None)));
            Played { s: Scene::new(Box::new(Open(b.clone(), shot.clone()))), b, shot }
        }
        /// One step, and the picture after that.
        fn next(&mut self) -> Shot {
            self.s.go(1.0 / 60.0);
            self.s.p.frame();
            self.shot.borrow().clone().unwrap()
        }
        fn now(&self) -> (Beat, f32) {
            let b = self.b.borrow();
            (b.now, b.t)
        }
        /// A hand draws a smile, to the right (1) or to the left (-1).
        fn smiles(&mut self, way: f32) {
            let g = self.b.borrow().size();
            let at = |i: i32| (i as f32 / 20.0 - 0.5) * 0.5 * way;
            let to = |x: f32| vec2(x, 0.30 + x * x) * g;
            self.s.down(to(at(0)));
            for i in 0..=20 {
                self.s.to(to(at(i)));
                self.next();
            }
            self.s.up(to(at(20)));
        }
        /// Its page has so many pixels for one of before.
        fn finer(&mut self, k: f32) {
            self.s.p.finer(k, |q| q * k);
            for a in &mut self.s.p.areas {
                (a.x, a.y, a.w, a.h, a.scale) = (a.x * k, a.y * k, a.w * k, a.h * k, a.scale * k);
            }
            self.s.p.come_home();
        }
        fn until(&mut self, beat: Beat) -> Shot {
            for _ in 0..2400 {
                let shot = self.next();
                if self.now().0 == beat {
                    return shot;
                }
            }
            panic!("no {beat:?}")
        }
    }
    impl Shot {
        /// So far this is from the crayon.
        fn away(&self, from: Vec3) -> f32 {
            let c = &self.crayon;
            let (up, to) = (c.up.normalize() * crayon::LONG * c.size, from - c.tip);
            to.distance(up * (to.dot(up) / up.length_squared()).clamp(0.0, 1.0))
        }
    }

    /// Nobody comes, and it does it itself. One of its wings has the crayon all the while: that does not fly, and its tip is where the line is
    /// just now. But a wing is too short: before anything is drawn it stretches for the middle, and gets no closer.
    #[test]
    fn its_wing_draws_and_its_belly_comes_to_the_crayon() {
        let mut p = Played::new("hush");
        p.until(Beat::Draw);
        let mut was = p.until(Beat::Alone);
        let (mut stretched, mut drawn) = (Vec::new(), 0);
        loop {
            let (shot, (now, t)) = (p.next(), p.now());
            if now != Beat::Alone {
                break;
            }
            let by = shot.crayon.tip.truncate().distance(was.crayon.tip.truncate());
            // (Where it gets smaller it is behind its back.)
            assert!(by < if t < SCRIBBLES { 0.13 } else { 0.22 } || shot.crayon.size < was.crayon.size, "after {t} s it is {by} further on, in one picture");
            if (TAKEN..SCRIBBLES).contains(&t) {
                assert!(shot.off[0] < 0.10, "after {t} s its wing is {} away from the crayon", shot.off[0]);
            }
            if (OVER + 0.3..SHORT).contains(&t) {
                stretched.push(shot.crayon.tip.x);
                assert!(shot.ink.is_empty(), "it gets there after all");
            }
            if (MEETS + 0.03..DRAWN).contains(&t) {
                let off = shot.crayon.tip.distance(*shot.ink.last().unwrap());
                assert!(off < 0.05, "after {t} s its tip is {off} away from the line");
                drawn += 1;
            }
            was = shot;
        }
        assert!(stretched.iter().all(|x| *x > 0.08) && stretched.len() > 20 && drawn > 50, "{stretched:?} {drawn}");
        let b = p.b.borrow();
        let f = b.face.as_ref().unwrap();
        assert!(f.has_mouth() && f.lines.lines() == 1);
    }

    /// Somebody cannot wait, and begins before it has come near. All goes on from where it is just then: no picture jumps, its two eyes come one
    /// after the other all the same, and the line is where their hand was, though its belly grows under that.
    #[test]
    fn whoever_begins_early_gets_no_jump() {
        for early in [0.32, 0.45, 0.60] {
            let mut p = Played::new("hush");
            let mut was = p.until(Beat::Nearer);
            while p.now().1 < early {
                was = p.next();
            }
            let path = |i: i32| vec2(-0.25 + 0.016 * i as f32, 0.42 - 0.12 * (i as f32 / 30.0 * TAU * 0.5).sin());
            p.s.down(path(0));
            let (mut size, mut eyes) = (p.b.borrow().size(), Vec::new());
            for i in 0..=30 {
                p.s.to(path(i));
                let shot = p.next();
                let by = shot.crayon.tip.truncate().distance(was.crayon.tip.truncate());
                let b = p.b.borrow();
                assert!(by < 0.25 && (b.size() / size - 1.0).abs() < 0.07, "{early}, picture {i}: the crayon is {by} further on, it is {} times as large", b.size() / size);
                (was, size) = (shot, b.size());
                eyes.push(b.face.as_ref().unwrap().eyes);
            }
            assert!(size > 1.2 && p.now().0 == Beat::Draw && p.b.borrow().hand.is_some());
            for w in eyes.windows(2) {
                let grows = |k: usize| (w[1][k] - w[0][k]).abs() > 0.01;
                assert!(!(grows(0) && grows(1)), "{early}: both eyes at once, {w:?}");
            }
            assert!(eyes.last().unwrap().iter().all(|e| *e > 0.9), "{early}: {eyes:?}");
            // (Between two dots there are a few pixels.)
            let on = |q: Vec2| was.line.iter().map(|p| p.distance(q)).fold(f32::MAX, f32::min);
            let off: Vec<f32> = (0..=28).map(|i| on(path(i))).collect();
            assert!(off.iter().all(|d| *d < 0.04), "{early}: the line is beside the way of their hand, {off:.3?}");
        }
    }

    /// It shows them where the mouth goes, or draws that itself, and somebody takes the crayon: what is there of it by then pales, and is not gone
    /// from one picture to the next. The only line on its belly is theirs.
    #[test]
    fn what_it_has_begun_itself_pales() {
        for (beat, after) in [(Beat::Draw, 0.05), (Beat::Alone, MEETS + 0.6), (Beat::Alone, THIRD + 0.2)] {
            let mut p = Played::new("hush");
            p.until(beat);
            while p.now().1 < after {
                p.next();
            }
            let g = p.b.borrow().size();
            p.s.down(vec2(-0.15, 0.32) * g);
            let (mut was, mut n) = (1.0, 0);
            loop {
                p.next();
                let b = p.b.borrow();
                let f = b.face.as_ref().unwrap();
                assert!(b.now == Beat::Draw && f.lines.lines() == 1 && f.dots() == f.lines.dots(), "{beat:?}: {} lines", f.lines.lines());
                let Some((own, fresh)) = &b.lost else { break };
                assert!(own.lines.lines() > 0 && was - fresh < if n == 0 { 0.35 } else { 0.10 }, "{beat:?}, picture {n}: {was} and {fresh}");
                (was, n) = (*fresh, n + 1);
            }
            assert!((8..20).contains(&n), "{beat:?}: gone after {n} pictures");
        }
    }

    /// Whoever has the crayon puts it away: a wing comes for it, the one that is nearer, and is behind its back with it before it is gone. That
    /// is over in less than half a second.
    #[test]
    fn its_wing_puts_the_crayon_away() {
        for way in [1.0, -1.0] {
            let mut p = Played::new("hush");
            p.until(Beat::Draw);
            let g = p.b.borrow().size();
            p.smiles(way);
            // (There their pointer stays, and with it the crayon.)
            let mut was = p.until(Beat::Judges);
            let mut steps = 0;
            while was.crayon.size > 0.0 {
                let shot = p.next();
                let c = &shot.crayon;
                let by = c.tip.truncate().distance(was.crayon.tip.truncate());
                // (It gets smaller only where its body hides it.)
                assert!(by < 0.22 || c.size < was.crayon.size, "it is {by} further on in one picture");
                assert!(c.size > 0.98 * g || c.size == 0.0 || c.tip.z < -0.4 * g && c.tip.x.abs() < 0.45 * g, "it shrinks in the open: {c:?}");
                (was, steps) = (shot, steps + 1);
            }
            assert!((18..30).contains(&steps), "that takes {steps} pictures");
            assert_eq!(p.b.borrow().stick.wing, usize::from(way < 0.0));
        }
    }

    /// It waits with its wings up, and somebody pokes its head: that goes down. So do its wings, or they would be before its face.
    #[test]
    fn its_wings_go_down_before_its_head() {
        let mut p = Played::new("hush");
        p.until(Beat::Draw);
        let high = p.next().wings.map(|w| w.y);
        let g = p.b.borrow().size();
        p.s.down(vec2(0.0, 1.55) * g);
        p.next();
        p.s.up(vec2(0.0, 1.55) * g);
        let mut n = 0;
        for i in 0..90 {
            let shot = p.next();
            if i > 12 && p.b.borrow().both.huff.stops() {
                assert!((0..2).all(|k| shot.wings[k].y < high[k] - 0.10), "{i}: {:?} {high:?}", shot.wings);
                n += 1;
            }
        }
        assert!(n > 20, "nobody has poked it: {n}");
    }

    /// They have drawn two dashes, and that is no mouth. The crayon comes out from behind its back by itself, draws one, and is gone as it has
    /// come: around its side, never through its body.
    #[test]
    fn the_crayon_adds_the_mouth_that_is_missing() {
        let mut p = Played::new("hush");
        p.until(Beat::Draw);
        let g = p.b.borrow().size();
        for x in [-0.06, 0.07] {
            p.s.down(vec2(x, 0.40) * g);
            p.next();
            p.s.to(vec2(x + 0.05, 0.41) * g);
            p.next();
            p.s.up(vec2(x + 0.05, 0.41) * g);
            p.next();
        }
        let mut was = p.until(Beat::Chokes);
        assert!(p.b.borrow().dumb() && was.crayon.size == 0.0);
        let (mut seen, mut drawn) = (0, 0);
        loop {
            let (shot, (now, t)) = (p.next(), p.now());
            if now != Beat::Chokes {
                break;
            }
            let c = &shot.crayon;
            if c.size > 0.0 && was.crayon.size > 0.0 {
                let by = c.tip.distance(was.crayon.tip);
                assert!(by < 0.28, "after {t} s it is {by} further on, in one picture");
                assert!(c.size > 0.98 * g || c.tip.z < 0.1 * g, "it shrinks in the open: {c:?}");
                assert!(vec2(c.tip.x, c.tip.z).length() > 0.55 * g, "after {t} s it is in its belly: {c:?}");
                seen += 1;
            }
            if (LANDS + 0.03..ADDED).contains(&t) {
                let off = c.tip.distance(*shot.ink.last().unwrap());
                assert!(off < 0.05, "after {t} s its tip is {off} away from the line");
                drawn += 1;
            }
            was = shot;
        }
        let b = p.b.borrow();
        let f = b.face.as_ref().unwrap();
        assert!(seen > 50 && drawn > 12 && f.has_mouth() && !f.dumb && f.lines.lines() == 3 && b.now == Beat::Answers, "{seen} {drawn}");
        assert_eq!(was.crayon.size, 0.0);
    }

    /// It adds two feet to what they have drawn: a wing draws them, one after the other. Before it says that they are a present nothing is
    /// before them any more.
    #[test]
    fn its_wing_draws_the_feet_and_makes_way_for_them() {
        let mut p = Played::new("hush+feet");
        p.until(Beat::Draw);
        p.smiles(1.0);
        let (mut drawn, mut open) = ([0; 2], 0);
        while p.now().0 == Beat::Draw {
            let shot = p.next();
            let b = p.b.borrow();
            let t = b.trick_t;
            if let Some(i) = (0..2).find(|i| (STEPS[*i] + 0.02..STEPS[*i] + STROKE).contains(&t)) {
                let off = shot.crayon.tip.distance(*shot.foot.last().unwrap());
                assert!(shot.off[0] < 0.10 && off < 0.10, "at {t} its wing is {} away from the crayon, and that {off} from the foot", shot.off[0]);
                drawn[i] += 1;
            }
            if t > 1.05 {
                assert!(shot.crayon.size == 0.0 && b.face.as_ref().unwrap().feet.lines() == 2);
                open += 1;
            }
        }
        assert!(drawn.iter().all(|n| *n > 4) && open > 90, "{drawn:?} {open}");
    }

    /// Its belly springs back and runs into the crayon: there it has a third eye, right where the tip is, and that is not on the line they have
    /// drawn. When it looks what that was nothing is before it.
    #[test]
    fn a_belly_that_springs_back_gets_an_eye_where_the_crayon_is() {
        let mut p = Played::new("hush+suck");
        p.until(Beat::Draw);
        p.smiles(1.0);
        let (mut hits, mut looks) = (0, 0);
        while p.now().0 == Beat::Draw {
            let shot = p.next();
            let t = p.b.borrow().trick_t;
            assert!(shot.third.is_some() || t < BUMPS + 0.02, "no third eye {t} s after it has begun");
            let Some(eye) = shot.third else { continue };
            if (BUMPS + 0.03..BUMPS + 0.10).contains(&t) {
                let line = shot.ink.iter().map(|p| p.distance(eye)).fold(f32::MAX, f32::min);
                assert!(shot.crayon.tip.distance(eye) < 0.03 && line > 0.12, "{:?} {eye} {line}", shot.crayon);
                hits += 1;
            }
            if (BUMPS + 0.6..BUMPS + 1.2).contains(&t) {
                assert!(shot.away(eye) > 0.09, "at {t} the crayon is before it: {}", shot.away(eye));
                looks += 1;
            }
        }
        assert!(hits > 2 && looks > 30, "{hits} {looks}");
    }

    /// At its reddest, and when both of them have had the hiccups, it blinks. Its lids go down and come up again; its brows, its beak and the
    /// size of its eyes are the same in every picture of that. And with the hiccups its belly blinks at the same moment.
    #[test]
    fn when_it_blinks_only_its_lids_move() {
        for (with, beat, from) in [("hush", Beat::Tells, 1.30), ("hiccup", Beat::Ends, 3.55)] {
            let mut p = Played::new(with);
            p.until(Beat::Draw);
            p.smiles(1.0);
            p.until(beat);
            while p.now().1 < from {
                p.next();
            }
            let was = *p.s.p.pose();
            let open = |q: &Pose| q.face.eye.map(|e| e.open()).iter().sum::<f32>() * 0.5;
            assert!(open(&was) > 0.9 && was.face.brow > 0.9 && was.face.smile < -0.5, "{with}: it does not stare, {:?}", was.face);
            let (mut shut, mut belly) = (Vec::new(), Vec::new());
            for i in 0..24 {
                p.next();
                let q = *p.s.p.pose();
                // (The longer it stands there red, the less its beak droops: a little, in all that time.)
                let same = |a: f32, b: f32| (a - b).abs() < 0.06;
                let (f, g) = (&q.face, &was.face);
                assert!(same(f.brow, g.brow) && same(f.worry, g.worry) && same(f.smile, g.smile) && same(f.purse, g.purse) && same(q.beak, was.beak), "{with}, picture {i}: {f:?}, before that {g:?}");
                assert!(same(f.eye[0].size, g.eye[0].size) && same(f.eye[1].size, g.eye[1].size) && same(f.pupil, g.pupil), "{with}, picture {i}: its eyes have another size, {f:?}");
                if open(&q) < 0.25 {
                    shut.push(i);
                }
                if p.b.borrow().look.shut > 0.75 {
                    belly.push(i);
                }
            }
            assert!((4..=10).contains(&shut.len()) && open(p.s.p.pose()) > 0.9, "{with}: its eyes are shut in the pictures {shut:?}");
            if beat == Beat::Ends {
                let mid = |l: &[i32]| (l[0] + l[l.len() - 1]) as f32 * 0.5;
                assert!(!belly.is_empty() && (mid(&shut) - mid(&belly)).abs() <= 2.0, "its own {shut:?}, those of its belly {belly:?}");
            }
        }
    }

    /// A ring that is drawn in the time of eight pictures is round (straight from one to the next it would turn by 45 degrees there, and be 3
    /// pixels off between them), and a letter with a sharp corner keeps that.
    #[test]
    fn a_quick_line_has_no_corners() {
        let px = 0.01;
        let line = |places: &[Vec2]| {
            let (mut way, mut all) = (Vec2::ZERO, vec![places[0]]);
            for w in places.windows(2) {
                all.extend(bends(w[0], w[1], &mut way, px));
            }
            all
        };
        let turns = |l: &[Vec2]| l.windows(3).map(|w| (w[1] - w[0]).angle_to(w[2] - w[1]).abs().to_degrees()).fold(0.0, f32::max);
        for n in [8, 12, 20] {
            let ring = line(&(0..=n).map(|i| Vec2::from_angle(i as f32 / n as f32 * TAU) * 0.40).collect::<Vec<_>>());
            // (The first piece of it is straight: nobody knows yet where it goes.)
            let later: Vec<Vec2> = ring.iter().copied().filter(|p| p.angle_to(Vec2::X).abs() > TAU / n as f32 + 0.01 || p.y < 0.0).collect();
            let off = later.iter().map(|p| (p.length() - 0.40).abs() / px).fold(0.0, f32::max);
            assert!(turns(&later) < 16.0 && off < 1.7, "{n}: turns by {}, {off} pixels off", turns(&later));
        }
        let corner = line(&[vec2(-0.3, 0.3), vec2(-0.15, 0.0), vec2(0.0, -0.3), vec2(0.15, 0.0), vec2(0.3, 0.3)]);
        assert!(turns(&corner) > 120.0 && corner.iter().all(|p| p.y > -0.3 - 1e-4), "{}", turns(&corner));
    }

    /// The page gets finer pixels, or coarser ones: from one picture to the next nothing on the stage is anywhere else, whether the crayon is
    /// in its wing, waits, begins a mouth, or is in their hand.
    #[test]
    fn other_pixels_move_nothing() {
        for (beat, after) in [(Beat::Fetches, 0.90), (Beat::Nearer, 0.30), (Beat::Nearer, BEGINS + 0.40), (Beat::Draw, 1.0), (Beat::Alone, MEETS + 0.5)] {
            for k in [2.0, 0.5] {
                let mut p = Played::new("hush");
                let mut was = p.next();
                while p.now().0 != beat || p.now().1 < after {
                    was = p.next();
                }
                let before = p.next();
                let usual = before.crayon.tip.distance(was.crayon.tip);
                p.finer(k);
                let now = p.next();
                let by = now.crayon.tip.distance(before.crayon.tip);
                assert!(by < 1.5 * usual + 0.02, "{beat:?} after {after} s, {k} pixels for one: the crayon is {by} further on, and not {usual}");
            }
        }
        // Early on their line is laid on its skin anew in every step; later it is not. It is the same line all the same.
        for (beat, after) in [(Beat::Nearer, 0.45), (Beat::Draw, 1.0)] {
            let line = |k: f32| {
                let mut p = Played::new("hush");
                p.until(beat);
                while p.now().1 < after {
                    p.next();
                }
                let path = |i: i32| vec2(-0.25 + 0.016 * i as f32, 0.42 - 0.12 * (i as f32 / 30.0 * TAU * 0.5).sin());
                p.s.down(path(0));
                for i in 0..=30 {
                    p.s.to(path(i));
                    p.next();
                    if i == 8 {
                        p.finer(k);
                    }
                }
                p.next().line
            };
            let (one, two) = (line(1.0), line(2.0));
            let off = one.iter().map(|a| two.iter().map(|b| a.distance(*b)).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
            assert!(one.len() > 10 && off < 0.025, "{beat:?}: on other pixels their line is {off} beside itself");
        }
    }

    /// Their hand is gone in the middle of a stroke, and nobody knows where it has let go: another window took it, or something else is pressed
    /// already. That stroke pales, all of it, and goes nowhere; what was done before that stays.
    #[test]
    fn a_stroke_that_nobody_has_ended_does_not_count() {
        for early in [false, true] {
            for how in ["lost", "the cross", "at once"] {
                let mut p = Played::new("hush");
                p.until(Beat::Draw);
                if !early {
                    p.next();
                    p.smiles(1.0);
                    p.next();
                }
                let g = p.b.borrow().size();
                let done = |p: &Played| (p.b.borrow().face.as_ref().map_or(0, |f| f.lines.dots()), p.b.borrow().drawn);
                let was = done(&p);
                p.s.down(vec2(-0.20, 0.50) * g);
                for i in 0..if how == "at once" { 0 } else { 8 } {
                    p.s.to(vec2(-0.20 + 0.03 * i as f32, 0.50) * g);
                    p.next();
                }
                match how {
                    // (Wherever the pointer is by then.)
                    "the cross" => {
                        let at = p.b.borrow().cross().unwrap();
                        p.s.down(at);
                    }
                    _ => {
                        p.s.to(vec2(0.35, 0.95) * g);
                        p.s.p.pointer(crate::pet::Pointer::Lost);
                    }
                }
                p.next();
                assert_eq!(done(&p), was, "{how}, early {early}: that stroke is still there");
                let b = p.b.borrow();
                assert!(b.hand.is_none() && b.early.is_none() && b.left == early, "{how}");
                let pales = b.lost.as_ref().map(|(f, k)| (f.lines.lines(), *k));
                assert!(if how == "at once" { pales.is_none() } else { pales.is_some_and(|(n, k)| n == 1 && k > 0.5) }, "{how}: {pales:?}");
            }
        }
    }

    /// Whoever never stops comes to an end all the same: there is no room left on its belly, or it has stood still for long enough. The next
    /// time that they lift the crayon a stump of that is all there is. It holds that up, and at last looks at them; then its belly has the
    /// first word. They may go on tapping: nobody draws there any more, and nobody minds that.
    #[test]
    fn whoever_never_stops_comes_to_an_end() {
        for dots in [false, true] {
            let mut p = Played::new("hush");
            p.until(Beat::Draw);
            let (mut n, mut was, mut beats, mut looks) = (0, p.next(), vec![Beat::Draw], Vec::new());
            while p.now().0 != Beat::Asks && n < 60 * 45 {
                let (i, g) = (n % 18, p.b.borrow().size());
                let (k, side) = (i.min(14) as f32 / 14.0, if n / 18 % 2 == 0 { 1.0 } else { -1.0 });
                let at = if dots { vec2(0.10 * side, 0.35) } else { vec2((k - 0.5) * 0.6 * side, 0.22 + 0.02 * (n / 18 % 12) as f32) } * g;
                match i {
                    0 => _ = p.s.down(at),
                    1..=14 => p.s.to(at),
                    15 => p.s.up(at),
                    _ => {}
                }
                let shot = p.next();
                let (now, t) = p.now();
                if beats.last() != Some(&now) {
                    beats.push(now);
                }
                let by = shot.crayon.tip.truncate().distance(was.crayon.tip.truncate());
                if now == Beat::Stump || now == Beat::Answers && t < AWAY {
                    // (Behind its back it is on its way to where it looks out again.)
                    assert!(by < 0.30 || shot.crayon.size < was.crayon.size || was.crayon.size == 0.0, "{now:?}, {t} s: the crayon is {by} further on in one picture");
                }
                if now == Beat::Stump && t > FLIPS {
                    let b = p.b.borrow();
                    let wing = b.stick.wing;
                    assert!(shot.crayon.size > 0.0 && shot.crayon.left == 0.0 && shot.crayon.tip.y > 0.9 * g && shot.off[wing] < 0.2, "{t} s: {:?}, {:?}", shot.crayon, shot.off);
                    looks.push((t, b.held.face.look[0] * [1.0, -1.0][wing]));
                }
                (was, n) = (shot, n + 1);
            }
            let secs = n as f32 / 60.0;
            let all: &[Beat] = if dots { &[Beat::Draw, Beat::Judges, Beat::Chokes, Beat::Answers] } else { &[Beat::Draw, Beat::Stump, Beat::Answers] };
            assert_eq!(beats[..all.len()], *all, "{dots}");
            assert!(p.now().0 == Beat::Asks && secs < 32.0, "{dots}: {secs} s, {beats:?}");
            // (It has nothing to do with the sulks of somebody who is poked.)
            assert!(!p.b.borrow().both.huff.stops());
            if !dots {
                let look = |a: f32, z: f32| looks.iter().filter(|l| (a..z).contains(&l.0)).map(|l| l.1).fold((f32::MAX, f32::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                assert!(look(FLIPS + 0.15, SEES).0 > 0.5 && look(SEES + 0.2, STARES).1.abs() < 0.12, "{looks:.2?}");
            }
        }
    }

    /// Whoever has drawn that mouth has ended it below one of the eyes on its belly: there their pointer rests, and the crayon with it. It slips down
    /// while the duck drops off, lies beside its foot, and that is what wakes its belly up. Nothing is before those two eyes when they look
    /// around. When it starts up its wing takes the crayon from there.
    #[test]
    fn the_crayon_slips_down_before_its_belly_looks_around() {
        for way in [1.0, -1.0] {
            let mut p = Played::new("hush+doze");
            p.until(Beat::Draw);
            p.smiles(way);
            let g = p.b.borrow().size();
            // (There their pointer rests. Before it wakes up it has gone: or the crayon would look out again.)
            let (mut looks, mut was, mut lay, mut n) = (0, p.next(), 0, 0);
            while p.now().0 == Beat::Draw || p.now().0 == Beat::Answers && p.now().1 < HEARS + 1.0 {
                if p.now().0 == Beat::Answers {
                    p.s.to(vec2(2.6, 1.4));
                }
                let shot = p.next();
                n += 1;
                assert!(n < 60 * 12, "{way}: it never wakes up");
                let by = shot.crayon.tip.truncate().distance(was.crayon.tip.truncate());
                assert!(by < 0.30 || shot.crayon.size < was.crayon.size || was.crayon.size == 0.0, "{way}: the crayon is {by} further on in one picture");
                let b = p.b.borrow();
                if b.look.glance.abs() > 0.1 || b.look.shut > 0.1 && b.naps {
                    looks += 1;
                    // (A drawn eye is 0.03 wide, and half of the crayon twice that.)
                    assert!(shot.eyes.iter().all(|far| *far > 0.30 * g), "{way}: it looks around, and the crayon is {:?} from its eyes", shot.eyes);
                }
                if b.stick.fell && b.falls() > FALLS + HOPS {
                    lay += 1;
                    let end = shot.crayon.tip + shot.crayon.up.normalize() * crayon::LONG * shot.crayon.size;
                    assert!(shot.crayon.tip.y.abs().max(end.y.abs()) < 0.14 * g && shot.crayon.tip.x * way > 0.3 * g, "{way}: it lies at {:?}", shot.crayon);
                }
                was = shot;
            }
            assert!(looks > 20 && lay > 90 && was.crayon.size == 0.0, "{way}: {looks} and {lay} pictures, {:?}", was.crayon);
        }
    }

    /// Somebody goes on drawing while it drops off, or while it sleeps, or while its belly speaks already, with a mouse and with a finger. The crayon
    /// is in their hand then, and stays there when they lift that: it has not slipped out of it. One that lies on the ground by then comes up to
    /// them. In no picture it jumps.
    #[test]
    fn whoever_draws_while_it_sleeps_has_the_crayon() {
        for (touch, i) in [false, true].into_iter().flat_map(|touch| (0..=12).map(move |i| (touch, i))) {
            let secs = 0.2 * i as f64;
            let mut p = Played::new("hush+doze");
            while p.now().0 != Beat::Draw {
                p.s.go(1.0 / 60.0);
            }
            p.next();
            p.smiles(1.0);
            if touch {
                p.s.p.means = Means::Touch;
            }
            while p.b.borrow().trick_t < 0.0 {
                p.s.go(1.0 / 60.0);
            }
            p.s.go(secs);
            let mut was = p.next();
            assert_eq!(p.b.borrow().stick.fell, i >= 3, "after {secs:.1} s");
            // A brow over its left eye. (With a mouse the crayon stays where that is.)
            let g = p.b.borrow().size();
            let to = |n: i32| vec2(-0.20 + 0.012 * n as f32, 0.60 + 0.004 * n as f32) * g;
            p.s.down(to(0));
            for n in 1..=72 {
                match n {
                    1..=12 => p.s.to(to(n)),
                    13 => p.s.up(to(12)),
                    _ => {}
                }
                let shot = p.next();
                let by = shot.crayon.tip.truncate().distance(was.crayon.tip.truncate());
                // (Where it gets smaller it is behind its back; and where it was nowhere, it looks out from there.)
                assert!(by < 0.30 || shot.crayon.size < was.crayon.size || was.crayon.size == 0.0, "touch {touch}, after {secs:.1} s, picture {n}: the crayon is {by} further on");
                let b = p.b.borrow();
                let off = shot.tip.distance(to(12));
                assert!(n < 13 || !b.stick.fell && (touch || b.now != Beat::Draw || off < 0.10), "touch {touch}, after {secs:.1} s, picture {n}: it is {off} from their hand");
                was = shot;
            }
        }
    }

    /// It drops off over the crayon, and there is a mouth on it already: then its belly is the first to wake up. That looks to the left and to the
    /// right, blinks, and has its first word, while the duck sleeps on for a second and starts up because of that; and then it claims that it is
    /// never tired. With no mouth on it yet it wakes up by itself, and goes on waiting for them.
    #[test]
    fn its_belly_wakes_up_before_it_does() {
        let asleep = |p: &Played| p.b.borrow().held.face.eye[0].upper < -0.3;
        let naps = |p: &mut Played| {
            for _ in 0..240 {
                p.s.go(1.0 / 60.0);
                if asleep(p) {
                    return;
                }
            }
            panic!("it does not drop off")
        };
        let mut p = Played::new("hush+doze");
        p.until(Beat::Draw);
        p.smiles(1.0);
        naps(&mut p);
        let (mut t, mut looks, mut spoke, mut woke) = (0.0, Vec::new(), None, None);
        while woke.is_none() {
            p.next();
            t += 1.0 / 60.0;
            assert!(t < 6.0, "it sleeps on");
            let b = p.b.borrow();
            looks.push((b.look.glance, b.look.shut));
            if b.now == Beat::Answers && b.said && spoke.is_none() {
                assert!(b.look.open > 0.0 || b.t < 0.10, "its mouth does not move");
                spoke = Some((t, looks.len()));
            }
            drop(b);
            woke = (!asleep(&p)).then_some(t);
        }
        let ((spoke, n), woke) = (spoke.expect("its belly has said nothing while it slept"), woke.unwrap());
        assert!((0.8..1.6).contains(&(woke - spoke)), "its belly speaks after {spoke} s, and it wakes up after {woke} s");
        let first = |is: &dyn Fn(&(f32, f32)) -> bool| looks.iter().position(is).unwrap_or(usize::MAX);
        let (left, right, blinks) = (first(&|l| l.0 < -0.8), first(&|l| l.0 > 0.8), first(&|l| l.1 > 0.8));
        assert!(left < right && right < blinks && blinks < n, "left {left}, right {right}, it blinks {blinks}, and speaks {n}");
        while p.now().0 != Beat::Claims || !p.b.borrow().said {
            p.s.go(1.0 / 60.0);
        }
        let all = find("belly").and_then(|k| lines(k, "mouth")).unwrap().1;
        assert_eq!(p.s.p.words(), Some(all[AWAKE]));
        // Two short strokes up there are its brows.
        let mut p = Played::new("hush+doze");
        p.until(Beat::Draw);
        let g = p.b.borrow().size();
        for x in [-0.06, 0.07] {
            p.s.down(vec2(x, 0.40) * g);
            p.next();
            p.s.to(vec2(x + 0.05, 0.41) * g);
            p.next();
            p.s.up(vec2(x + 0.05, 0.41) * g);
            p.next();
        }
        naps(&mut p);
        while asleep(&p) {
            p.next();
            let b = p.b.borrow();
            assert!(b.now == Beat::Draw && b.look.glance == 0.0 && !b.closed, "{:?}", b.now);
        }
        assert!(p.b.borrow().dumb());
    }

    /// They have drawn a smile, and this beat has gone on for so long; what there is to be said in it has been said. (Pictures take most of the
    /// time: there are none on the way.)
    fn speaks_in(with: &str, beat: Beat, secs: f32) -> Played {
        let mut p = Played::new(with);
        for _ in 0..240 {
            p.s.go(1.0 / 60.0);
            if p.now().0 == Beat::Draw {
                break;
            }
        }
        p.smiles(1.0);
        // (And is gone.)
        p.s.to(vec2(2.6, 1.4));
        for _ in 0..3600 {
            p.s.go(1.0 / 60.0);
            let done = p.b.borrow().said || beat == Beat::Ends;
            if p.now().0 == beat && p.now().1 >= secs && done {
                p.next();
                return p;
            }
        }
        panic!("no {beat:?}")
    }
    /// From one place of its belly to another one, in so many steps (all for a duck of the usual size); the hand stays there. What every
    /// picture shows, from the one on in which it draws.
    fn slides(p: &mut Played, from: Vec2, to: Vec2, n: i32) -> Vec<Shot> {
        let g = p.b.borrow().size();
        p.s.down(from * g);
        p.next();
        (1..=n).filter_map(|i| {
            p.s.to(from.lerp(to, i as f32 / n as f32) * g);
            let shot = p.next();
            let there = p.b.borrow().more.draws;
            there.then_some(shot)
        }).collect()
    }
    /// Which of the lines is the mouth: where that is, for no other line is there.
    fn mouth(p: &Played) -> [Vec2; 2] {
        p.b.borrow().face.as_ref().unwrap().speaker()
    }

    /// Its belly has the word, and a hand slides over that: there is one line more, from exactly where they came down to where they are, and the
    /// crayon is in their hand with the third picture. The mouth that speaks is the one that it was, though a better one has just been drawn.
    /// The clock of it stands still for so long, and the same sentence hangs there; and then all goes on from there.
    #[test]
    fn whoever_slides_over_it_while_it_speaks_adds_a_stroke() {
        use Beat::*;
        for (with, beat, secs) in [("hush", Judges, 0.8), ("hush", Answers, 0.6), ("hush", Asks, 0.9), ("hush", Me, 1.3), ("hush", Claims, 0.5), ("hush", Truth, 0.4), ("hush", Tells, 0.9), ("hiccup", Ends, 1.0)] {
            let mut p = speaks_in(with, beat, secs);
            let g = p.b.borrow().size();
            let (was, old, words) = (p.b.borrow().face.as_ref().unwrap().lines.lines(), mouth(&p), p.s.p.words().map(str::to_string));
            let ((_, t), quiet) = (p.now(), p.b.borrow().quiet);
            // (A broad bow, right below the one that is there: whoever looked for a mouth now would take that.)
            let (from, to) = (vec2(-0.30, 0.20), vec2(0.30, 0.18));
            let shots = slides(&mut p, from, to, 45);
            assert!(shots.len() > 40, "{beat:?}: it draws in {} pictures of 45", shots.len());
            let hand = |i: usize| from.lerp(to, (45 - shots.len() + 1 + i) as f32 / 45.0) * g;
            let far: Vec<f32> = shots.iter().enumerate().map(|(i, s)| s.tip.distance(hand(i))).collect();
            assert!(far[0] > 0.25 && far[1] > 0.05 && far[2..].iter().all(|d| *d < 0.05), "{beat:?}: so far the crayon is from its line, {far:.2?}");
            for (i, s) in shots.iter().enumerate() {
                // (Its skin has moved a little since the picture in which that was found.)
                let first = s.line[0].distance(from * g);
                assert!(first < 0.03, "{beat:?}, picture {i}: their line begins {first} beside the place where they came down");
                let off = s.line.iter().map(|q| (q.y - from.lerp(to, (q.x / g - from.x) / (to.x - from.x)).y * g).abs()).fold(0.0, f32::max);
                assert!(off < 0.04 && s.line.last().unwrap().distance(hand(i)) < 0.09, "{beat:?}, picture {i}: it is {off} beside their way");
            }
            {
                let b = p.b.borrow();
                // (Until the hand has gone so far it is a press like any other, and all goes on.)
                assert!(b.now == beat && (b.t - t).abs() < 0.10 && (b.quiet - quiet).abs() < 0.10, "{beat:?}: {} and {t}, {} and {quiet}", b.t, b.quiet);
                // (At its end that fades whatever they do, and does not come back.)
                let red: Vec<f32> = shots.iter().map(|s| s.red).collect();
                let steady = |w: &[f32]| if beat == Ends { (0.0..0.06).contains(&(w[0] - w[1] + 1e-4)) } else { (w[0] - red[0]).abs() < 0.03 };
                assert!(red.windows(2).all(steady), "{beat:?}: its red comes and goes, {red:.2?}");
                assert!(b.look.open < 0.02 && b.face.as_ref().unwrap().lines.lines() == was + 1, "{beat:?}: {} lines", b.face.as_ref().unwrap().lines.lines());
            }
            assert_eq!(p.s.p.words().map(str::to_string), words, "{beat:?}");
            // They stand still for three seconds, and so does everything.
            p.s.go(3.0);
            assert!(p.now().0 == beat && (p.now().1 - t).abs() < 0.10 && p.s.p.words().map(str::to_string) == words, "{beat:?}: {:?}", p.now());
            p.s.up(to * g);
            p.next();
            let b = p.b.borrow();
            let f = b.face.as_ref().unwrap();
            assert!(b.now == beat && !b.more.draws && f.lines.lines() == was + 1 && f.has_mouth(), "{beat:?}");
            assert_eq!(f.speaker(), old, "{beat:?}: another mouth");
        }
    }

    /// Somebody comes down on it in the very last moment before it takes a deep breath, or turns away, and draws slowly. That is a line all the
    /// same: it does not go on before it knows. And whoever only presses there keeps it waiting for no more than a moment.
    #[test]
    fn whoever_begins_in_the_last_moment_still_draws() {
        for (beat, slow) in [(Beat::Truth, true), (Beat::Truth, false), (Beat::Tells, true), (Beat::Tells, false)] {
            let mut p = speaks_in("hush", beat, 0.4);
            for _ in 0..1800 {
                let last = {
                    let b = p.b.borrow();
                    b.now == beat && b.said && b.shuts() && if beat == Beat::Truth { b.quiet > TOLD - 0.04 } else { b.t > 2.46 }
                };
                if last {
                    break;
                }
                p.s.go(1.0 / 60.0);
            }
            p.next();
            assert!(p.now().0 == beat && p.b.borrow().shuts(), "{beat:?}: {:?}", p.now());
            let was = p.b.borrow().face.as_ref().unwrap().lines.lines();
            let (from, to) = (vec2(-0.30, 0.22), vec2(-0.10, 0.20));
            if slow {
                let n = slides(&mut p, from, to, 40).len();
                assert!(n > 20 && p.now().0 == beat && p.b.borrow().face.as_ref().unwrap().lines.lines() == was + 1, "{beat:?}: it draws in {n} pictures of 40");
            } else {
                assert!(slides(&mut p, from, from, 30).is_empty() && p.now().0 != beat, "{beat:?}: it still waits, {:?}", p.now());
            }
        }
    }

    /// A press on it is a tickle, and so is one that trembles, or a finger that rolls: no line, no crayon, and it goes on as if they had only
    /// poked it.
    #[test]
    fn a_press_while_it_speaks_draws_nothing() {
        for (touch, by) in [(false, 0.0), (false, 4.0), (true, 9.0)] {
            for beat in [Beat::Claims, Beat::Truth, Beat::Tells] {
                let mut p = speaks_in("hush", beat, 0.6);
                if touch {
                    p.s.p.means = Means::Touch;
                    p.next();
                }
                let (g, u) = (p.b.borrow().size(), p.s.p.unit());
                let dots = p.b.borrow().face.as_ref().unwrap().dots();
                let at = vec2(-0.22, 0.52) * g;
                p.s.down(at);
                assert!(p.s.p.pinched());
                let t = p.now().1;
                for i in 0..20 {
                    p.s.to(at + Vec2::from_angle(i as f32) * by / u);
                    p.s.go(1.0 / 60.0);
                    assert!(p.b.borrow().stick.size == 0.0 && p.s.p.pinched(), "{beat:?}, {by} pixels: step {i}");
                }
                assert!(p.now().1 > t + 0.25 && !p.b.borrow().more.any, "{beat:?}, {by}: it waits");
                p.s.up(at);
                p.s.go(0.5);
                assert!(p.b.borrow().poked && p.b.borrow().face.as_ref().unwrap().dots() == dots, "{beat:?}, {by}");
            }
        }
        // (And with a sheet of paper before it, on its way down, or with its wings over it, whatever they do.)
        for (with, beat, secs) in [("portrait", Beat::Ends, 3.0), ("prone", Beat::Ends, 0.1), ("asleep", Beat::Ends, 1.0), ("hush", Beat::Ends, 2.5), ("hush", Beat::Swells, 0.0), ("hush", Beat::Covers, 0.0)] {
            let mut p = speaks_in(with, if beat == Beat::Ends { beat } else { Beat::Truth }, secs);
            while p.now().0 != beat {
                p.s.go(1.0 / 60.0);
            }
            p.s.go(0.4);
            assert!(!p.b.borrow().takes_more(), "{with}, {beat:?}");
            assert!(slides(&mut p, vec2(-0.2, 0.5), vec2(0.1, 0.5), 20).is_empty(), "{with}, {beat:?}: it draws");
        }
    }

    /// The crayon comes from behind its back, around its side, and goes there again: it is never there from one picture to the next, never
    /// gone like that either, and does not jump. In the end its wing has put it away.
    #[test]
    fn the_crayon_comes_out_once_more_and_goes_again() {
        for side in [-1.0, 1.0] {
            let mut p = speaks_in("hush", Beat::Truth, 0.6);
            let mut was = p.next();
            let g = p.b.borrow().size();
            assert_eq!(was.crayon.size, 0.0);
            // (Its first picture: it is still beside it, more than half behind that.)
            let shots = slides(&mut p, vec2(0.20 * side, 0.48), vec2(0.34 * side, 0.36), 12);
            let c = &shots[0].crayon;
            assert!(c.tip.x * side > 0.5 * g && c.size > 0.9 * g, "{side}: at first it is at {c:?}");
            p.s.up(vec2(0.34 * side, 0.36) * g);
            was.clone_from(shots.last().unwrap());
            let mut n = 0;
            while was.crayon.size > 0.0 {
                let shot = p.next();
                let c = &shot.crayon;
                let by = c.tip.truncate().distance(was.crayon.tip.truncate());
                assert!(by < 0.24 || c.size < was.crayon.size, "{side}: it is {by} further on in one picture");
                assert!(c.size > 0.98 * g || c.size == 0.0 || c.tip.z < -0.4 * g && c.tip.x.abs() < 0.45 * g, "{side}: it shrinks in the open: {c:?}");
                (was, n) = (shot, n + 1);
            }
            assert!((35..60).contains(&n) && p.b.borrow().stick.wing == usize::from(side < 0.0), "{side}: it is gone after {n} pictures");
            // Quickly once more, while its wing has it: from there it goes to them, and is not behind its back first.
            p.s.go(0.3);
            let more = |p: &mut Played, y: f32| {
                slides(p, vec2(0.20 * side, y), vec2(0.34 * side, y), 8);
                p.s.up(vec2(0.34 * side, y) * g);
            };
            more(&mut p, 0.55);
            for _ in 0..24 {
                was = p.next();
            }
            assert!(was.crayon.size > 0.9 * g && p.b.borrow().stick.away > 0.0);
            let from = was.crayon.tip.truncate();
            let first = slides(&mut p, vec2(0.20 * side, 0.30), vec2(0.34 * side, 0.30), 8)[0].crayon.tip.truncate();
            assert!(first.distance(from) < 0.6 * g, "{side}: from {from} to {first}");
        }
    }

    /// Whoever cannot stop, lifting it or not: the crayon is taken out of that, and its beak says that there is none left. And whatever its belly
    /// asks for after that, and as often as it does, the next stroke is one, at once or only some seconds later.
    #[test]
    fn what_its_belly_asks_for_can_be_drawn() {
        let one = |w: &str, of: &[&str]| of.iter().any(|o| lines(find("belly").unwrap(), o).unwrap().1.contains(&w));
        for (beat, lifts, after) in [(Beat::Judges, true, 1.6), (Beat::Me, true, 0.2), (Beat::Claims, false, 3.2), (Beat::Truth, true, 3.4), (Beat::Tells, false, 0.2), (Beat::Tells, true, 3.4)] {
            let mut p = speaks_in("hush", beat, 0.4);
            let g = p.b.borrow().size();
            let at = |n: i32| vec2(0.009 * (n % 24 - 12).abs() as f32, 0.50) * g;
            p.s.down(at(0));
            let (mut asked, mut gone, mut was, mut said) = (0, 0, String::new(), Vec::new());
            // (Then they stop, wait for what comes, and draw one stroke whenever they are asked to.)
            let stops = 60 * 17;
            for n in 1..60 * 80 {
                match n % 45 {
                    _ if n > stops => {}
                    _ if n == stops => p.s.up(at(n)),
                    30 if lifts => p.s.up(at(n)),
                    31.. if lifts => {}
                    0 if lifts => _ = p.s.down(at(n)),
                    _ => p.s.to(at(n)),
                }
                p.s.go(1.0 / 60.0);
                let words = p.s.p.words().unwrap_or_default().to_string();
                if words == was {
                    continue;
                }
                said.push((n, words.clone()));
                gone += u32::from(one(&words, &["gone"]));
                if n > stops && one(&words, &["more", "there"]) {
                    p.s.go(after);
                    let old = p.b.borrow().face.as_ref().unwrap().lines.lines();
                    let y = 0.18 + 0.05 * asked as f32;
                    let shots = slides(&mut p, vec2(-0.25, y), vec2(0.25, y), 60);
                    p.s.up(vec2(0.25, y) * g);
                    p.next();
                    let lines = p.b.borrow().face.as_ref().unwrap().lines.lines();
                    assert!(shots.len() > 50 && lines == old + 1, "{beat:?}, {lifts}, {after} s after {words}: {} pictures of 60, {lines} lines after {old}", shots.len());
                    asked += 1;
                }
                was = words;
            }
            assert!((1..=TRADES).contains(&asked) && gone > 0, "{beat:?}, {lifts}, {after}: asked {asked} times, gone {gone} times, {said:?}");
        }
    }

    /// They press it while its wings are over it, go on moving, and do not let go: when its belly lies open the line begins where their hand is by
    /// then. It does not go straight there from where they came down.
    #[test]
    fn a_line_goes_where_the_hand_goes_when_its_wings_let_go() {
        let opens = {
            let mut p = speaks_in("hush", Beat::Truth, 0.4);
            p.until(Beat::Covers);
            let mut n = 0;
            while !p.b.borrow().takes_more() {
                p.s.go(1.0 / 60.0);
                n += 1;
            }
            n
        };
        for early in [6, 14, 24] {
            let mut p = speaks_in("hush", Beat::Truth, 0.4);
            p.until(Beat::Covers);
            p.s.go((opens - early) as f64 / 60.0);
            let g = p.b.borrow().size();
            let was = p.b.borrow().face.as_ref().unwrap().lines.lines();
            // (Around like that in three quarters of a second.)
            let at = |n: i32| (vec2(0.0, 0.38) + 0.13 * Vec2::from_angle(TAU * n as f32 / 45.0)) * g;
            p.s.down(at(0));
            let mut drawn = 0;
            for n in 1..90 {
                p.s.to(at(n));
                let shot = p.next();
                drawn += i32::from(p.b.borrow().more.draws);
                // (Later its skin has moved, and the line with that.)
                if (1..8).contains(&drawn) {
                    let off: Vec<f32> = shot.line.iter().map(|q| (q.distance(vec2(0.0, 0.38) * g) / g - 0.13).abs()).collect();
                    assert!(off.iter().all(|d| *d < 0.03), "{early} pictures early, picture {drawn}: so far their line is beside their way, {off:.3?}");
                }
            }
            assert!(drawn > 30 && p.b.borrow().face.as_ref().unwrap().lines.lines() == was + 1, "{early} pictures early: it draws in {drawn} of 90");
        }
    }

    /// Before its belly has said a word there is one stroke more: its beak has had enough of that, and then a voice that nobody knows has not. Who
    /// that was is the next thing it wants to know.
    #[test]
    fn a_stroke_that_comes_early_wakes_its_belly_up() {
        let all = |o: &str| lines(find("belly").unwrap(), o).unwrap().1;
        let mut p = speaks_in("hush", Beat::Judges, 0.8);
        let g = p.b.borrow().size();
        slides(&mut p, vec2(-0.25, 0.20), vec2(0.05, 0.20), 20);
        p.s.up(vec2(0.05, 0.20) * g);
        let mut said = Vec::<(f32, String)>::new();
        for n in 0..60 * 9 {
            p.s.go(1.0 / 60.0);
            if let Some(w) = p.s.p.words().filter(|w| said.last().is_none_or(|s| s.1 != *w)) {
                said.push((n as f32 / 60.0, w.to_string()));
            }
        }
        let at = |o: &str| said.iter().find(|s| all(o).contains(&s.1.as_str())).map(|s| s.0);
        let (enough, more, who) = (at("enough").expect("enough"), at("more").expect("more"), at("who").expect("who"));
        assert!(enough < 2.2 && (1.9..2.4).contains(&(more - enough)) && (1.9..2.6).contains(&(who - more)), "{said:?}");
        assert!(at("first").is_none(), "{said:?}");
    }

    /// The crayon looks out from behind its hip while their pointer is over its belly, or while its belly says where that is. Otherwise there is
    /// nothing of it to be seen; and it is never there, nor gone, from one picture to the next.
    #[test]
    fn the_crayon_looks_out_where_it_could_draw() {
        let mut p = speaks_in("hush", Beat::Me, 0.2);
        let g = p.b.borrow().size();
        let (mut out, mut was) = (Vec::new(), p.next());
        for n in 0..180 {
            let at = if (40..100).contains(&n) { vec2(0.1, 0.4) } else { vec2(2.6, 1.4) };
            p.s.to(at * g);
            let shot = p.next();
            // (The tip is what looks out, and its side is beyond its belly there.)
            let (now, before) = (&shot.crayon, &was.crayon);
            assert!(now.size == 0.0 || now.tip.z < 0.0 && now.tip.x.abs() > 0.6 * g, "{now:?}");
            assert!(now.size == 0.0 || before.size == 0.0 || now.tip.distance(before.tip) < 0.17 * g, "{now:?} after {before:?}");
            assert!(now.size == before.size || now.tip.x.abs().max(before.tip.x.abs()) < 0.86 * g, "{now:?} after {before:?}");
            out.push(if now.size > 0.0 { now.tip.x.abs() / g } else { 0.0 });
            was = shot;
        }
        assert!(out[..39].iter().chain(&out[120..]).all(|x| *x == 0.0) && out[60..100].iter().all(|x| *x > 1.0), "{out:.2?}");
    }

    /// Their hand goes on for ever. For fifteen seconds it all waits for that; then the line is done as if they had lifted the crayon. Three times its
    /// belly gives them a little more, whatever they do after that is a tickle, and it comes to its end.
    #[test]
    fn whoever_never_stops_adding_comes_to_an_end() {
        for lifts in [false, true] {
            let mut p = speaks_in("hush", Beat::Answers, 0.3);
            let (g, mut n, mut waited, mut enough) = (p.b.borrow().size(), 0, 0, Vec::<(u32, String)>::new());
            // (To and fro on a short piece of it, slowly: neither the crayon nor the room on its belly comes to an end by that.)
            let at = |n: i32| vec2(0.12 * (n as f32 / 40.0).sin(), 0.50) * g;
            p.s.down(at(0));
            while p.s.p.doing() == "belly" && n < 60 * 90 {
                n += 1;
                match n % 50 {
                    47 if lifts => p.s.up(at(n)),
                    48 | 49 if lifts => {}
                    0 if lifts => _ = p.s.down(at(n)),
                    _ => p.s.to(at(n)),
                }
                p.s.go(1.0 / 60.0);
                waited += u32::from(p.b.borrow().more.hand());
                if let Some(w) = p.s.p.words().filter(|w| ["enough", "gone"].iter().any(|o| lines(find("belly").unwrap(), o).unwrap().1.contains(w))) {
                    if enough.last().is_none_or(|e| e.1 != w) {
                        enough.push((waited, w.to_string()));
                    }
                }
            }
            let secs = waited as f32 / 60.0;
            let most = WAITS + GIVES * TRADES as f32;
            assert!(p.s.p.doing() != "belly" && (WAITS + GIVES..most + 3.0).contains(&secs), "{lifts}: it has waited for {secs} s, {:?}", p.now());
            assert!(!enough.is_empty() && enough.len() <= TRADES as usize && (lifts || (WAITS - 0.1..WAITS + 1.0).contains(&(enough[0].0 as f32 / 60.0))), "{lifts}: {enough:?}");
            // (Whoever goes on pressing knocks its wings off: that makes it shorter.)
            assert!((60 * 38..60 * 85).contains(&n), "{lifts}: that takes {} s", n / 60);
        }
    }

    /// It gets another stroke in every beat. Three times its beak has had enough of that, and its belly has not; from then on there are only strokes.
    /// What it says besides comes as ever, line by line.
    #[test]
    fn it_has_had_enough_three_times() {
        let all = |o: &str| lines(find("belly").unwrap(), o).unwrap().1;
        let mut p = speaks_in("hiccup", Beat::Judges, 0.5);
        let g = p.b.borrow().size();
        let (mut said, mut strokes, mut last, mut hand) = (Vec::<String>::new(), 0, None, 0);
        while p.s.p.doing() == "belly" {
            let (now, t) = p.now();
            let free = hand == 0 && !p.b.borrow().waits_now() && p.b.borrow().takes_more() && t > 0.5 && last != Some((now, p.b.borrow().rounds));
            if free {
                (last, hand, strokes) = (Some((now, p.b.borrow().rounds)), 13, strokes + 1);
            }
            let at = vec2(-0.36 + 0.012 * (13 - hand) as f32, 0.19 + 0.035 * strokes as f32) * g;
            match hand {
                0 => {}
                13 => _ = p.s.down(at),
                1 => p.s.up(at),
                _ => p.s.to(at),
            }
            hand = (hand - 1).max(0);
            p.s.go(1.0 / 60.0);
            if let Some(w) = p.s.p.words() {
                if said.last().is_none_or(|s| s != w) {
                    said.push(w.to_string());
                }
            }
        }
        let count = |o: &str| said.iter().filter(|w| all(o).contains(&w.as_str())).count();
        assert!(strokes >= 8 && p.b.borrow().face.as_ref().unwrap().lines.lines() == 1 + strokes, "{strokes} strokes, {} lines", p.b.borrow().face.as_ref().unwrap().lines.lines());
        assert_eq!(count("enough"), 3, "{said:?}");
        for (i, w) in said.iter().enumerate().filter(|(_, w)| all("enough").contains(&w.as_str())) {
            assert!(all("more").contains(&said[i + 1].as_str()), "after {w}: {said:?}");
        }
        for (i, k) in said.iter().enumerate().filter_map(|(i, w)| Some((i, all("mouth").iter().position(|m| m == w)?))) {
            assert_eq!(said[i + 1], all("truth")[k], "{said:?}");
        }
    }

    /// In the middle of such a stroke their hand is gone: nothing of it stays, and nobody has had enough of it. What there was before that stays.
    #[test]
    fn an_added_stroke_that_nobody_has_ended_does_not_count() {
        for how in ["lost", "the cross"] {
            let mut p = speaks_in("hush", Beat::Truth, 0.5);
            let (old, dots) = (mouth(&p), p.b.borrow().face.as_ref().unwrap().dots());
            slides(&mut p, vec2(-0.20, 0.52), vec2(0.05, 0.52), 20);
            assert!(p.b.borrow().more.draws && p.b.borrow().face.as_ref().unwrap().dots() > dots);
            if how == "lost" {
                p.s.p.pointer(crate::pet::Pointer::Lost);
            } else {
                let at = p.b.borrow().cross().unwrap();
                p.s.down(at);
            }
            p.next();
            let b = p.b.borrow();
            let f = b.face.as_ref().unwrap();
            assert!(!b.more.draws && b.hand.is_none() && b.more.new.is_none() && f.dots() == dots && f.speaker() == old, "{how}");
            assert!(b.lost.as_ref().is_some_and(|(f, k)| f.lines.lines() == 1 && *k > 0.5), "{how}: it does not pale");
        }
    }

    /// Up from its belly into its face: the line ends where its belly does, and goes on where they come back to that.
    #[test]
    fn what_they_add_stays_on_its_belly() {
        let mut p = speaks_in("hush", Beat::Me, 1.4);
        let was = p.b.borrow().face.as_ref().unwrap().lines.lines();
        let g = p.b.borrow().size();
        slides(&mut p, vec2(0.30, 0.45), vec2(0.42, 1.25), 30);
        for i in 0..=30 {
            p.s.to(vec2(0.42, 1.25).lerp(vec2(0.10, 0.45), i as f32 / 30.0) * g);
            p.next();
        }
        p.s.up(vec2(0.10, 0.45) * g);
        p.next();
        let b = p.b.borrow();
        let rows = b.face.as_ref().unwrap().lines.rows();
        assert_eq!(rows.len(), was + 2);
        let high = rows.iter().flatten().map(|d| p.s.p.rig.lies(d).y).fold(f32::MIN, f32::max);
        assert!((NECK.y - 0.08..NECK.y).contains(&high), "it goes up to {high}");
    }

    /// Where the screen ends beside it, and on a telephone: its belly says the second half of its big sentence there, and the mouth that says
    /// it is seen all the while, from one end to the other.
    #[test]
    fn its_big_words_never_hang_over_the_mouth_that_says_them() {
        for (w, h, x, touch) in [(1366.0, 768.0, 1226.0, false), (1280.0, 720.0, 1275.0, false), (1366.0, 768.0, 60.0, false), (390.0, 740.0, 250.0, true), (360.0, 640.0, 180.0, true)] {
            let mut p = Played::new("hush");
            p.s.p.areas = vec![crate::pet::Area { x: 0.0, y: 0.0, w, h, scale: 1.0 }];
            (p.s.p.spot, p.s.p.home) = (vec2(x, 0.75 * h), vec2(x, 0.75 * h));
            if touch {
                p.s.p.means = Means::Touch;
            }
            p.until(Beat::Draw);
            // (Until it stands where it stays.)
            p.s.go(1.0);
            p.next();
            p.smiles(1.0);
            for k in 0..6 {
                {
                    let mut b = p.b.borrow_mut();
                    b.goes(Beat::Covers);
                    b.halves = 0;
                }
                let (at, side) = LEAKS[1];
                p.s.go(at as f64 - 0.1);
                p.b.borrow_mut().big_one = k;
                p.s.go(0.4);
                let (mut n, mut worst) = (0, 0);
                while p.now().1 < at + 1.7 {
                    p.s.go(0.05);
                    let shot = p.next();
                    let Some(r) = crate::bubble::around(&p.s.p.body).bubble else { continue };
                    let hidden = shot.mouth.iter().filter(|q| r.holds(**q)).count();
                    (n, worst) = (n + 1, worst.max(100 * hidden / shot.mouth.len()));
                }
                let words = p.s.p.words().unwrap_or_default().to_string();
                assert!(n > 15 && p.b.borrow().halves == 2 && words.starts_with("——"), "{w}, {x}: {n} pictures of {words}, side {side}");
                assert!(worst <= if touch { 5 } else { 0 }, "{w}, {x}: {words} hides {worst} % of the mouth");
            }
        }
    }
}
