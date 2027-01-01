//! The two chicks throw good things up into the air, and it runs to and fro under the pointer to catch them in its beak.
//!
//! What comes down, and what is caught, is decided in rules.rs; how the duck goes about it is in duck.rs, how the chicks do in
//! chicks.rs. Here is what makes it a game: how far it runs, the hand, waiting for somebody who has gone away, and what it was
//! worth in the end.
//!
//! There is no stage, only the desktop, as in the rope game: the chicks come out from behind the duck, and at the end they slip back
//! there and are gone. The count goes along beside its head, and keeps out of the way of whatever flies there (see hud.rs).
use super::walk::Walk;
use super::{Act, Ctx, Flow, Room, Touch, BREATH, LOST};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::hud::{catches, round, strip_catches, Floor, Hud, Raised, AWAY, BENEATH};
use crate::lines;
use crate::lines::Say;
use crate::look;
use crate::mood::Care;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::props::headband::Headband;
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, lerp, part, smooth, Rng};
use chicks::{Around, Yard, LEAD, RISE};
use duck::{Aim, Duck};
use glam::{Quat, Vec2, Vec3};
use rules::{Drop, Ev, Field, Game, How, Runner, What, FIRE, GUM, RUN};
use stage::{Bits, Kind};
use std::cell::Cell;
use tied::{Sky, Tied, EVERY};
use treats::Treats;

mod board;
mod chicks;
mod duck;
pub mod rules;
mod stage;
mod tied;
pub(crate) mod treats;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// On its way to where there is room to run.
    Arrive,
    /// The chicks come out from behind it; one of them shows it the first good thing, and it swallows.
    Open,
    Play,
    /// Full and happy: it sits down, and holds up the board with the result.
    End,
    /// The chicks take a bow, and slip behind it. Where are they?
    Close,
}

/// How far the game goes, from the spot under the duck's feet: to each side, and up. (It goes `LOW` down.)
#[derive(Clone, Copy, PartialEq, Debug)]
struct Size {
    half: f32,
    top: f32,
}

/// Something it has just got, on its way into the beak: from where, how it was turned there and how large it was, and how long ago that
/// was; below 0 it still waits.
struct Bite {
    what: What,
    from: Vec3,
    turn: Quat,
    size: f32,
    t: f32,
    /// This long it takes.
    len: f32,
}
impl Bite {
    /// Where it is after this part of its way (0 to 1) to a beak that is there.
    fn at(&self, k: f32, beak: Vec3) -> Vec3 {
        let k = k.clamp(0.0, 1.0);
        self.from.lerp(beak, k * k) + Vec3::Y * if self.len > 0.1 { 0.35 * bump(k) } else { 0.0 }
    }
}

pub struct Catch {
    /// Plays by itself: for demonstrations and for tests.
    auto: bool,
    begun: bool,
    phase: Phase,
    /// Seconds in this phase, and in all.
    t: f32,
    all: f32,
    size: Size,
    /// Where it stood when it was asked to play: so far from its home, in widths of the screen. (Its home moves when a page is
    /// scrolled or gets narrower, and it goes back to where it would be standing now.)
    from: Vec2,
    game: Game,
    duck: Duck,
    /// Its beak while no game is on.
    nose: Runner,
    /// 1: it stands ready to run; and how much it waits for us.
    ready: f32,
    calm: f32,
    yard: Yard,
    bits: Bits,
    hud: Hud,
    floor: Floor,
    treats: Treats,
    bites: Vec<Bite>,
    /// What sticks to the bubble: what, where from its middle (1: at its rim).
    stuck: Vec<(What, Vec2, Quat)>,
    /// So many in a row.
    row: u32,
    /// The hand, on the plane where things fall, and where it was seen last (duck units); how fast time goes; for how long it has been
    /// patient with those who are not there; for how long nobody has been there, whatever else has happened meanwhile; the menu is open.
    hand: f32,
    seen: Vec2,
    rate: f32,
    gone: f32,
    away: f32,
    waits: bool,
    /// Because the hand has left, not for anything else.
    slipped: bool,
    menu: bool,
    /// Where somebody has pressed last, and how long ago, as long as the hand is still there. And where a finger has come down on the
    /// cross in the middle of the game: only if it is a short tap that was meant to be the end.
    rests: Option<(Vec2, f32)>,
    taps: Option<(Vec2, f32)>,
    /// They were in the menu, or elsewhere: three, two, one, and it goes on. Below zero it still takes a breath. And for how long
    /// nobody has seen anything of the game.
    count: Option<f32>,
    lost: f32,
    /// How far their hand has moved in this game (duck units), and for how long it has not.
    moved: f32,
    still: f32,
    /// The best before this game; what has been paid for it already, and what came of that.
    best: u32,
    paid: f32,
    got: f32,
    /// How near things fall, and how much larger they look for that.
    z: f32,
    near: f32,
    /// Seconds since it began to pour.
    fire: f32,
    /// Fire comes out of its beak: which way, and how much of it there is; to the right (1) or to the left (-1). And where the tips of
    /// its beak were in the last picture.
    torch: (Vec2, f32),
    spits: f32,
    tip: Cell<Vec2>,
    /// What was in the air when the game ended: what tells where that would have come down goes little by little.
    told: Vec<Drop>,
    /// It has sat down: since when; and for how long the board has been there.
    sat: f32,
    hung: f32,
    /// How far it has hopped on its way.
    hop: f32,
    /// How much of what belongs to the game is there, 0 to 1; and the same when it has to go in a hurry.
    open: f32,
    packs: Option<f32>,
    /// What is heard of it as it is cut short.
    last: Option<Cue>,
    /// Where its body is in the picture: when something else is wanted of it, that is not up to the game any more. And where the top of
    /// its head is.
    body: Cell<f32>,
    curl: Cell<f32>,
    /// Worn on the day of a record.
    band: Headband,
    /// Its neck shoots out to what comes down a little beside its beak: so far. And so far it hangs beside its bubble.
    dart: duck::Bend,
    aside: f32,
    /// What it has to say while its beak is busy: one of the chicks holds that up for it, for so many seconds more.
    quip: Option<(&'static str, f32)>,
    /// What stands beside the count, and for how long already.
    note: (String, f32),
    /// The count goes along beside its head; a new one has just come, and where from: out of its head, or from where the last one was.
    tied: Tied,
    fresh: bool,
    inside: bool,
    /// While the game waits: so far beside its head the count hangs.
    parks: Option<f32>,
    /// The sign reaches to the right from its stick.
    right: bool,
    /// It was ended by the cross, and its count is still to be read.
    sums: bool,
}

/// So far it goes; a small screen makes it smaller.
const HALF: f32 = 4.2;
const TOP: f32 = 3.9;
/// Below the line of its feet there is only shade, and what has rolled towards us. To the sides there is room for a wing that is held
/// out, and for what flies about; so much of that has to be on the screen.
const LOW: f32 = 0.42;
const WING: f32 = 0.30;
const RIM: f32 = 0.13;
/// So high are the duck, its friends, and what they hold; and so far down the place goes that all of them take up.
const CREW: f32 = 2.43;
const FEET: f32 = 0.50;
/// The chicks stand so far from the middle: beside the duck when it stands there.
const POST: f32 = 2.35;
/// Nobody sees how far the game goes. Who swings a mouse to and fro gets past its sides again and again: up to so far beyond them a
/// hand is still there, and further out as well, for so many seconds. Above it (or below it) nobody plays: but it has to be so far
/// off, and for so long; `FAR` away for not so long. (Below its feet there is only the taskbar, and people push the mouse down to the
/// edge of the screen, where it slides along by itself: for the smallest duck that is nearly as far down as this. Put down in the middle
/// of the screen it has all that lies between as well, up to `BENEATH`.)
const SIDE: f32 = 1.6;
const SWUNG: f32 = 2.0;
const OVER: [f32; 2] = [0.35, 0.95];
const SLIP: [f32; 2] = [0.9, 0.3];
const FAR: f32 = 1.2;
/// Then it waits for so long; longer when nothing has fallen, and longest while the menu is open.
const PATIENCE: [f32; 3] = [8.0, 18.0, 32.0];
/// So much of the screen it asks for before it knows how much it gets: width and height.
const LEAST: Vec2 = Vec2::new(6.5, 4.0);
/// Three, two, one: so long is each of them to be seen.
const BEAT: f32 = 0.6;
/// How it is played stands on the sign until a hand has moved so far and something has been falling for so long, the first time; less
/// long if it has moved three times as far, or has led the duck right up to the sign.
/// Everybody else reads it when their hand has not moved for so long.
const LEARNT: [f32; 2] = [1.0, 1.7];
const STILL: f32 = 3.0;
/// So long the sign tells what it has to say in the middle of a game; and what stands beside the count is read in so long.
const QUIP: f32 = 2.4;
const NOTED: f32 = 2.2;
/// While it plays all that is no higher than this is there to be pressed, though nothing is to be seen: whoever plays with a mouse does
/// not press what lies behind. Higher up there is only as much around the pointer; and after a press for so long where that was.
const STRIP: f32 = 2.30;
const UNDER: f32 = 0.08;
const HAND: f32 = 0.28;
const RESTS: f32 = 1.0;
/// A finger on the cross is a tap if it is gone within so many seconds, and has not moved further than this.
const TAP: [f32; 2] = [0.35, 0.35];
/// A star shows where something will come down as soon as that is thrown, for so long: until it is nearly there.
const STAR: f32 = 0.34;
/// So large is a snack to each side of its middle, for the count that keeps out of its way. And for so long it stays where it is before
/// it comes up elsewhere.
const SNACK: f32 = 0.25;
const SHY: f32 = 0.30;
/// If a new count still hangs over its head after so long, its slip of paper goes to the side to which it will go.
const SETTLES: f32 = 0.20;
/// How high the top of its head is, and the curl on it.
const HEAD: f32 = look::CURL[0].0.y;
const CURL: f32 = look::NODES[Node::Tuft as usize].0.y;

/// After it has sat down: up goes the board; it burps. So long after the board came everybody goes home.
const BOARD: f32 = 0.90;
const BURP: f32 = 1.30;
const STAYS: f32 = 6.0;

impl Catch {
    pub fn new() -> Self {
        let (beak, z) = Duck::reach();
        let field = Field { reach: Self::reach(HALF), top: TOP, beak, crown: HEAD };
        let hud = Hud::new(Vec2::ZERO, Vec2::ONE, 0);
        Catch {
            auto: false,
            begun: false,
            phase: Phase::Arrive,
            t: 0.0,
            all: 0.0,
            size: Size { half: HALF, top: TOP },
            from: Vec2::ZERO,
            game: Game::new(0, field, 0.0),
            duck: Duck::new(),
            nose: Runner::default(),
            ready: 0.0,
            calm: 0.0,
            yard: Yard::new(z),
            bits: Bits::default(),
            hud,
            floor: Floor::default(),
            treats: Treats::new(),
            bites: Vec::new(),
            stuck: Vec::new(),
            row: 0,
            hand: 0.0,
            seen: Vec2::ZERO,
            rate: 1.0,
            gone: 0.0,
            away: 0.0,
            waits: false,
            slipped: false,
            menu: false,
            rests: None,
            taps: None,
            count: None,
            lost: 0.0,
            moved: 0.0,
            still: 0.0,
            best: 0,
            paid: 0.0,
            got: 0.0,
            z,
            near: grown(beak, z),
            fire: 0.0,
            torch: (Vec2::X, 0.0),
            spits: 1.0,
            tip: Cell::new(Vec2::ZERO),
            told: Vec::new(),
            sat: -1.0,
            hung: 0.0,
            hop: 0.0,
            open: 0.0,
            packs: None, last: None, body: Cell::new(0.0), curl: Cell::new(0.0),
            band: Headband::default(),
            dart: duck::Bend::default(),
            aside: 0.0,
            quip: None,
            note: (String::new(), 9.0),
            tied: Tied::default(), fresh: false, inside: true, parks: None,
            right: false,
            sums: false,
        }
    }
    /// Nobody has to be there: it gets nearly everything.
    pub fn by_itself() -> Self {
        Catch { auto: true, ..Catch::new() }
    }

    fn turn_to(&mut self, p: Phase) {
        (self.phase, self.t) = (p, 0.0);
    }
    /// While it runs its beak is busy, and a bubble at its head would hide what comes next. Then one of the chicks holds up for it what
    /// it has to say, if that one has a wing free, nothing stands on the sign yet, and it can stand clear of the duck. If not, it keeps
    /// it to itself. Otherwise its words go with its head.
    fn tell(&mut self, c: &mut Ctx, s: Say) {
        let words = lines::pick(s, c.bags, c.rng).0;
        if self.phase != Phase::Play || self.waits {
            c.say(words);
        } else if self.hud.hint.is_none() && self.hud.signs() <= 0.0 && self.yard.bears(self.duck.x, 0.0, false) && self.clear(words, c.unit) {
            self.quip = Some((words, QUIP));
        }
    }
    /// Is there room for a sign with these words on the far side of whoever holds it? Then nobody runs past in front of it. On the screen
    /// of a phone there is not.
    fn clear(&self, words: &str, u: f32) -> bool {
        self.yard.stands() + self.hud.sign_wide(words, u) < self.size.half + RIM
    }

    // ---- how far it goes, and where ----

    /// So far from the middle its beak gets if the game goes that far: there all of it is, but for a wing.
    fn reach(half: f32) -> f32 {
        let (beak, z) = Duck::reach();
        ((half - 1.0) / grown(beak, z)).max(0.7)
    }
    fn fit(c: &Ctx) -> Size {
        let (w, h) = (c.area.w / c.full(), c.area.h / c.full());
        Size { half: (w * 0.5 - RIM).clamp(1.7, HALF), top: (h - 0.05).clamp(3.1, TOP) }
    }
    /// The nearest place where all of them are on the screen (desktop pixels). It stays on the line on which it always stands, unless
    /// there is not enough room above that.
    fn place(&self, c: &Ctx) -> Vec2 {
        let (a, u, s) = (c.area, c.full(), self.size);
        let side = (s.half + RIM) * u;
        Vec2::new(within(c.spot.x, a.x + side, a.x + a.w - side), c.spot.y.max(a.y + s.top * u).min(a.y + a.h))
    }
    /// So much of what belongs to the game is there.
    fn spread(&mut self, k: f32) {
        (self.hud.shown, self.open) = (k.clamp(0.0, 1.0), k.clamp(0.0, 1.0));
    }
    /// All of it is there, count and cross and all.
    fn laid(&self) -> bool {
        self.open > 0.97
    }

    fn deal(&mut self, c: &mut Ctx) {
        let s = self.size;
        // (The chip with the cross is beside whoever plays, and not up where the snacks come down.)
        (self.hud.mid, self.hud.half) = (Vec2::new(0.0, (CREW - FEET) * 0.5), Vec2::new(s.half, (CREW + FEET) * 0.5));
        self.hud.top = s.top;
        // What it bumps its head against is as thick as a snack.
        let field = Field { reach: Self::reach(s.half), top: s.top - 0.52, beak: Duck::reach().0, crown: HEAD + 0.08 };
        self.game = Game::new(c.rng.next(), field, self.nose.x);
        self.best = c.memory.catch_best;
        (self.paid, self.got, self.row) = (0.0, 0.0, 0);
        self.hud.best = self.best;
        (self.hud.note, self.hud.gold, self.hud.board) = (String::new(), false, None);
        (self.note, self.sums, self.quip) = ((String::new(), 9.0), false, None);
        self.hud.count(0);
    }

    // ---- the hand ----

    /// None: nobody knows. (A web page that the mouse has left puts it where no screen is.)
    fn pointer(&self, c: &Ctx) -> Option<Vec2> {
        let p = c.hand.pointer.filter(|p| p.abs().max_element() < 5e4)?;
        Some(Vec2::new((p.x - c.spot.x) / c.unit, (c.spot.y - p.y) / c.unit))
    }
    /// How far a hand is from where it counts as there: beside that, and above or below it.
    fn out(&self, p: Vec2) -> Vec2 {
        let below = (self.hud.below + OVER[1]).min(BENEATH);
        Vec2::new(p.x.abs() - self.size.half - SIDE, (p.y - self.size.top - OVER[0]).max(-below - p.y)).max(Vec2::ZERO)
    }
    fn on(&self, p: Vec2) -> bool {
        self.out(p) == Vec2::ZERO
    }
    /// So long it may be away until the game waits. (Whoever swings a mouse to and fro is back in no time; and so is a hand that was
    /// lost at full speed.)
    fn slips(&self, c: &Ctx) -> f32 {
        match self.out(self.seen).y {
            _ if c.world.hush => SLIP[1],
            y if y > 0.0 => lerp(SLIP[0], SLIP[1], (y / FAR).min(1.0)),
            _ => SWUNG,
        }
    }
    /// Somebody plays, or it plays by itself. (In the menu a hand moves about too, but not for this.)
    fn here(&self, c: &Ctx) -> bool {
        (self.auto || self.pointer(c).is_some_and(|p| self.on(p))) && !c.world.hush && !self.menu
    }
    /// Follows what falls, like a hand that is good at this.
    fn itself(&mut self, dt: f32) {
        let goal = self.game.goal().map_or(self.hand, |d| d.x);
        glide(&mut self.hand, goal, 0.07, dt);
    }

    fn touched(&mut self, c: &mut Ctx) {
        let lost = self.lost;
        for t in c.touches {
            match *t {
                Touch::Down(p) => self.press(c, p),
                Touch::Up(p) => {
                    if self.taps.take().is_some_and(|(at, t)| t < TAP[0] && at.distance(p) < TAP[1]) {
                        self.quit(c);
                    }
                }
                Touch::Away => {
                    let runs = self.phase == Phase::Play && !self.waits;
                    self.stop(c);
                    (self.menu, self.count) = (true, None);
                    if runs && self.game.t > 1.5 && !c.world.hush {
                        self.tell(c, Say::RopeWait);
                    }
                }
                Touch::Back => self.back(),
                // They were elsewhere. It does not go on behind their backs.
                Touch::Gap(secs) => {
                    if self.lost == 0.0 {
                        self.stop(c);
                    }
                    self.lost += secs;
                    self.back();
                }
                _ => {}
            }
        }
        if self.lost == lost {
            self.lost = 0.0;
        }
    }
    /// People turn to something else.
    fn stop(&mut self, c: &mut Ctx) {
        if self.phase == Phase::Play {
            self.pay(c);
            self.wait();
        }
    }
    /// Here they are again: on it goes, after a three, two, one, if anything has fallen yet. It is patient anew.
    fn back(&mut self) {
        (self.menu, self.gone, self.slipped) = (false, 0.0, false);
        self.count = (self.phase == Phase::Play && self.waits && self.game.t > 0.1).then_some(-BREATH);
    }
    fn press(&mut self, c: &mut Ctx, p: Vec2) {
        self.rests = Some((p, 0.0));
        // (It counts as soon as it is to be seen, and not only when all is laid out.)
        if self.open > 0.2 && matches!(self.phase, Phase::Open | Phase::Play | Phase::End) && self.hud.closes(p) {
            if c.means == Means::Touch && self.phase == Phase::Play && !self.waits {
                // A finger comes down there as well to lead it that way.
                self.taps = Some((p, 0.0));
            } else {
                self.quit(c);
            }
            return;
        }
        match self.phase {
            // Nobody has to wait for the curtain twice.
            Phase::Open if self.t > 0.45 => self.t = self.t.max(READY),
            // Nobody has told us that the menu was closed.
            Phase::Play if self.menu => self.back(),
            // The press that has closed the menu was not meant for the game. Later ones want it to go on at once.
            Phase::Play if self.count.is_some_and(|t| t < 0.0) => {}
            Phase::Play if self.waits => self.go_on(c),
            Phase::Play => {
                if self.game.press() {
                    c.cues.push(Cue { pan: duck::pan(self.duck.x), ..Cue::new(Sound::Flap, 1.1, 0.35) });
                    c.soft.bounce(1.6);
                }
            }
            // Not by mistake, with a click that was meant for the game.
            Phase::End if self.sat > BOARD + 0.25 => self.again(c),
            _ => {}
        }
    }
    /// It was the cross.
    fn quit(&mut self, c: &mut Ctx) {
        c.sound(Sound::Pop, 0.9, 0.4);
        self.pay(c);
        self.leave(c);
    }
    fn wait(&mut self) {
        if !self.waits {
            (self.waits, self.gone) = (true, 0.0);
        }
    }
    fn go_on(&mut self, c: &mut Ctx) {
        // Whatever it has said meanwhile is no longer true.
        c.bubble.hush();
        (self.waits, self.slipped, self.menu, self.gone, self.count) = (false, false, false, 0.0, None);
    }
    /// It is about to go on, and somebody is there for that.
    fn counting(&self) -> bool {
        self.count.is_some() && self.away < SLIP[1]
    }
    /// The three, two, one before it goes on; true: it has not come to its end yet.
    fn counts(&mut self, c: &mut Ctx) -> bool {
        let Some(was) = self.count else { return false };
        let mut t = was + c.dt;
        if was < 0.0 {
            // It no longer waits. What it has said about that may hang just where the numbers come: they come after it is gone.
            c.bubble.hush();
            t = if c.bubble.words().is_some() { t.min(-1e-3) } else { t };
        }
        if let Some(word) = c.count_in(was, t, BEAT) {
            self.hud.call(word, BEAT);
        }
        self.count = (t < 3.0 * BEAT).then_some(t);
        self.count.is_some()
    }
    /// What is to be on the sign: how it is played. Whoever has never caught anything reads it until they have moved it about;
    /// everybody else only when nothing moves. That it waits, when they have gone; and what the duck has to say. Not if nobody has a
    /// wing free for it now.
    fn prompt(&mut self, c: &Ctx) -> Option<&'static str> {
        if self.phase == Phase::End {
            return (self.sat > BOARD + 2.6).then_some("点一下再来");
        }
        let on = self.phase == Phase::Play && !self.counting() || self.phase == Phase::Open && self.laid();
        let new = self.best == 0 && self.moved < if self.game.t < LEARNT[1] { 3.0 * LEARNT[0] } else { LEARNT[0] };
        let words = match () {
            // (While the menu is open the duck itself says that it waits.)
            _ if !on || self.menu => None,
            _ if self.quip.is_some() => self.quip.map(|q| q.0),
            _ if self.auto => None,
            _ if self.waits && self.game.t > 0.1 => Some("等你回来"),
            _ if !new && self.still <= STILL => None,
            _ if c.means == Means::Touch => Some("手指到哪，我跑到哪"),
            _ => Some("鼠标到哪，我跑到哪"),
        };
        // (What it has to say stands clear of the duck, however near that comes.)
        let free = self.yard.bears(self.duck.x, if self.quip.is_some() { 0.0 } else { 1.35 }, self.waits && self.gone > 1.0);
        if !free && !self.waits && self.hud.signs() > 0.5 {
            // It has run after them right up to the sign: there is no more to know, and nobody else has to hold it up.
            self.moved = self.moved.max(3.0 * LEARNT[0]);
        }
        // (What it had to say does not come up again somewhere else.)
        self.quip = self.quip.filter(|_| free);
        words.filter(|_| free)
    }

    // ---- what it was worth ----

    /// Pays for what has been caught so far, and for nothing twice. With every bite: nothing of it gets lost, whatever comes
    /// in between, and wherever that comes from.
    fn earn(&mut self, c: &mut Ctx) {
        let n = self.game.caught;
        if n == 0 && self.game.t < 10.0 {
            return;
        }
        if n > self.best && n >= 10 {
            c.memory.record = c.now.date();
        }
        c.memory.catch_best = c.memory.catch_best.max(n);
        c.desk.caught = n;
        // (Never more than that, in however many parts it is paid.)
        let worth = (4.0 + n as f32 / 2.5).min(25.0);
        if worth > self.paid {
            if self.paid > 0.0 {
                // The same game goes on. As a game of its own it would make the next one worth only half.
                c.mood.games.pop();
            }
            self.got += c.mood.care(Care::Play(worth - self.paid), c.now);
            self.paid = worth;
        }
    }
    /// This may have been the end of it: that is written down.
    fn pay(&mut self, c: &mut Ctx) {
        self.earn(c);
        if self.paid > 0.0 {
            c.asks.push(Ask::Save);
        }
    }
    fn again(&mut self, c: &mut Ctx) {
        self.deal(c);
        self.sat = -1.0;
        self.yard.come(self.post(), self.duck.x);
        self.turn_to(Phase::Open);
        // They are here already.
        self.t = SPREAD[1];
        c.soft.bounce(1.8);
        c.sound(Sound::Ga, 1.08, 0.6);
    }

    // ---- the phases ----

    fn arrive(&mut self, c: &mut Ctx) {
        // (A page makes everything smaller for it only now.)
        self.size = Self::fit(c);
        let way = (self.place(c) - c.spot) / c.unit;
        // Along the ground it runs; up and down it hops, or it would seem to fly.
        let high = way.y.abs() > 0.03;
        if high || self.hop > 0.0 {
            let was = self.hop;
            self.hop += c.dt / 0.42;
            let left = (way.y / 1.1).abs().ceil().max(1.0);
            let k = |u: f32| smooth(0.12, 0.88, u.min(1.0));
            let (a, b) = (k(was), k(self.hop));
            c.walk.y = if a < 1.0 { way.y / left * ((b - a) / (1.0 - a)).clamp(0.0, 1.0) } else { 0.0 };
            if self.hop >= 1.0 {
                self.hop = 0.0;
            }
        }
        let far = way.x.abs();
        self.nose.go(way.x + self.duck.stand(1.0) * smooth(0.1, 0.8, far), RUN * 0.62, 7.0, c.dt);
        if (far < 0.03 && self.nose.v.abs() < 0.3 && !high && self.hop <= 0.0) || self.t > 6.0 {
            self.turn_to(Phase::Open);
            self.deal(c);
            // The dust of its way here lies somewhere else.
            self.bits.sweep();
        }
    }

    fn open(&mut self, c: &mut Ctx) {
        let t = self.t;
        if t < SPREAD[1] + 0.1 {
            self.spread(part(SPREAD[0], SPREAD[1], t));
        } else {
            self.spread(1.0);
        }
        if passed(t, c.dt, 0.02) {
            c.soft.bounce(-1.8);
        }
        if passed(t, c.dt, SPREAD[0]) {
            c.sound(Sound::Rustle, 1.1, 0.5);
            self.yard.come(self.post(), self.duck.x);
        }
        if passed(t, c.dt, 1.10) {
            self.tell(c, Say::CatchReady);
            c.bubble.or_not();
        }
        if passed(t, c.dt, 1.32) {
            // It can taste them already.
            self.duck.swallow(c, 0.35);
        }
        if t > READY {
            self.turn_to(Phase::Play);
            // Who has never been here has not swung past its sides either: it waits at once.
            let here = self.here(c);
            (self.rate, self.gone, self.waits) = (here as u8 as f32, 0.0, !here);
            self.game.begins(self.nose);
            self.hand = self.nose.x;
        }
    }

    fn play(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let (at, here) = (self.pointer(c), self.here(c));
        self.away = if here { 0.0 } else { self.away + dt };
        let way = at.map_or(0.0, |p| (p.x - self.seen.x).abs());
        self.still = if here && way > 0.005 { 0.0 } else { self.still + dt };
        // (It has not come all the way from where nobody saw it.)
        self.moved += if here { way.min(0.4) } else { 0.0 };
        self.seen = at.unwrap_or(self.seen);
        if self.lost > LOST {
            self.leave(c);
            return;
        }
        if self.waits {
            if here && self.slipped && self.count.is_none() {
                // Here it is again: on it goes, after a three, two, one. (Whoever presses need not wait for that.)
                self.count = Some(-BREATH);
            }
            // (Whoever slips out for a moment does not have to wait for the three again.)
            if here || self.count.is_some_and(|t| t > 0.0) && self.gone < SLIP[1] {
                if self.counts(c) {
                    self.gone = if here { 0.0 } else { self.gone + dt };
                } else {
                    self.go_on(c);
                }
            } else {
                self.count = self.count.filter(|_| !self.slipped).map(|t| t.min(-1e-3));
                self.gone += if self.lost > 0.0 { 0.0 } else { dt };
                if self.gone > PATIENCE[if self.menu || self.count.is_some() { 2 } else { (self.game.t < 1.5) as usize }] {
                    self.pay(c);
                    self.leave(c);
                    return;
                }
            }
        } else if here {
            self.gone = 0.0;
        } else {
            self.gone += dt;
            if self.gone > self.slips(c) {
                self.wait();
                self.slipped = self.game.t > 0.1;
            }
        }
        // Its first words go along with it until it runs in earnest, and until they have been read: some run off at once. What it has to
        // say later is on the sign for a while.
        if !self.waits && self.duck.x.abs() > 0.6 {
            c.bubble.hush_read();
        }
        self.quip = self.quip.map(|(words, left)| (words, left - dt)).filter(|q| q.1 > 0.0 && !self.waits);
        self.rate = if self.waits { (self.rate - dt / 0.15).max(0.0) } else { (self.rate + dt / 0.35).min(1.0) };
        if self.auto {
            self.itself(dt);
        } else if let Some(p) = at.filter(|_| !self.waits) {
            self.hand = p.x.clamp(-self.size.half, self.size.half) / self.near;
        }
        // Under a bubble it hangs to one side: there it must not get too far out either.
        let reach = self.game.field.reach;
        self.game.advance(dt * self.rate, self.hand.clamp(-reach - self.aside.min(0.0), reach - self.aside.max(0.0)));
        let (yard, t, half) = (&mut self.yard, self.game.t, self.size.half);
        self.game.drops.retain(|d| !d.past() || !yard.struck(c, d, t, half));
        for e in std::mem::take(&mut self.game.ev) {
            match e {
                Ev::Rain => {
                    self.tell(c, Say::CatchRain);
                    c.sound(Sound::Ding, 1.5, 0.5);
                    self.yard.cheer(c);
                }
                Ev::Caught(d, how) => self.caught(c, &d, how),
                Ev::Knock(d) => self.duck.knock(c, d.at),
                Ev::Missed(d) => {
                    self.row = 0;
                    self.duck.lose(d.at.x);
                }
                Ev::Down(d, v) => self.yard.fall(c, &d, t, v),
                Ev::Pop => self.burst(c),
            }
        }
        self.earn(c);
        self.nose = self.game.duck;
        if self.game.over() && self.bites.is_empty() {
            self.pay(c);
            self.turn_to(Phase::End);
        }
    }

    fn caught(&mut self, c: &mut Ctx, d: &Drop, how: How) {
        let n = self.game.caught;
        self.row += 1;
        self.hud.count(n);
        self.fresh = true;
        if self.best >= 5 {
            let record = n > self.best;
            if record && !self.hud.gold {
                c.sound(Sound::Fanfare, 1.0, 0.5);
                self.yard.cheer(c);
                // (Not so far out that a snip would fly out of the picture.)
                let far = (self.size.half - 2.0).max(0.0);
                self.bits.confetti(24, self.duck.x.clamp(-far, far), c.rng);
            }
            self.hud.gold = record;
            let words = match self.best as i32 - n as i32 {
                k @ 1..=3 => format!("还差 {k} 个"),
                0 => "平了！".into(),
                k if k < 0 => "新纪录！".into(),
                _ => String::new(),
            };
            if words != self.note.0 {
                self.note = (words, 0.0);
            }
        }
        if n % 10 == 0 {
            self.yard.cheer(c);
        }
        // Several in a row climb a scale.
        let scale = [1.0, 1.122, 1.26, 1.498, 1.682, 2.0];
        let step = scale[(self.row as usize).saturating_sub(2).min(5)];
        c.cues.push(Cue { pan: duck::pan(d.at.x), delay: 0.03, ..Cue::new(Sound::Ding, 0.75 * step, 0.13 + 0.03 * (self.row.min(6) as f32)) });
        if how == How::Bubble {
            if let Some((mid, r)) = self.game.bubble() {
                self.stuck.push((d.what, (d.at - mid) / r, chicks::turn(d, self.game.t)));
                c.cues.push(Cue { pan: duck::pan(d.at.x), ..Cue::new(Sound::SquishIn, 1.3, 0.4) });
            }
            return;
        }
        match d.what {
            What::Pepper => self.tell(c, Say::CatchPepper),
            What::Gum => self.tell(c, Say::CatchGum),
            What::Food(_) => {}
        }
        if how == How::Head {
            c.cues.push(Cue { pan: duck::pan(d.at.x), delay: 0.12, ..Cue::new(Sound::Surprise, 1.1, 0.6) });
        }
        self.duck.bite(c, &mut self.bits, self.game.beak(), chicks::crumb(d.what));
        self.bites.push(Bite { what: d.what, from: d.at.extend(self.z), turn: chicks::turn(d, self.game.t), size: 1.0, t: 0.0, len: 0.07 });
    }

    /// The bubble is gone; what stuck to it falls into the beak, one after the other.
    fn burst(&mut self, c: &mut Ctx) {
        self.duck.burst();
        let (mid, r) = self.pops(c.rng);
        c.cues.push(self.bang(mid));
        for (k, (what, off, turn)) in std::mem::take(&mut self.stuck).into_iter().enumerate() {
            self.bites.push(Bite { what, from: (mid + off * r).extend(self.z - 0.1), turn, size: 0.9, t: -0.10 * k as f32, len: 0.30 });
        }
    }
    /// What the bubble was made of flies apart, from where its rim was. There its middle was, and so large was it.
    fn pops(&mut self, r: &mut Rng) -> (Vec2, f32) {
        let (mid, big) = self.game.bubble().unwrap_or((self.game.beak() + Vec2::Y * 0.5, 0.56));
        for _ in 0..(16.0 * (big / 0.56).min(1.0)).ceil() as usize {
            let to = Vec2::from_angle(r.range(0.0, std::f32::consts::TAU));
            self.bits.add(Kind::Goo, mid + to * big * 0.9, to * r.range(0.8, 2.2) + Vec2::Y * 0.6, r);
        }
        (mid, big)
    }
    fn bang(&self, mid: Vec2) -> Cue {
        Cue { pan: duck::pan(mid.x), ..Cue::new(Sound::Pop, 0.8, 0.9) }
    }

    /// Where the chicks stand while they look on.
    fn post(&self) -> f32 {
        (self.size.half - 0.6).clamp(1.2, POST)
    }
    fn verdict(&self) -> Say {
        match self.game.caught {
            n if n > self.best && n >= 10 => Say::CatchRecord,
            0..=14 => Say::CatchFew,
            15..=29 => Say::CatchSome,
            _ => Say::CatchMany,
        }
    }
    fn end(&mut self, c: &mut Ctx) {
        self.nose.go(0.0, RUN * 0.6, 6.0, c.dt);
        if self.sat < 0.0 {
            if (self.nose.x.abs() < 0.04 && self.nose.v.abs() < 0.3 && self.t > 0.7) || self.t > 2.4 {
                self.sat = 0.0;
            }
            return;
        }
        let was = self.sat;
        self.sat += c.dt;
        let now = |at: f32| was < at && self.sat >= at || at == 0.0 && was == 0.0;
        let n = self.game.caught;
        if now(0.12) {
            self.duck.swallow(c, 1.0);
        }
        if now(0.62) {
            c.soft.bounce(-2.4);
            c.sound(Sound::DuangBelly, 0.8, 0.45);
        }
        if now(BOARD - 0.10) {
            // It is gone before the board comes: there it stands again.
            self.hud.count(0);
        }
        let record = n > self.best && n >= 10;
        if now(BOARD) {
            let says = self.verdict();
            (self.hud.best, self.hud.gold) = (n.max(self.best), record);
            self.hud.board = Some((format!("{n} 个！"), lines::pick(says, c.bags, c.rng).0.to_string()));
            if record {
                c.sound(Sound::Fanfare, 1.0, 0.8);
                self.bits.confetti(24, self.duck.x, c.rng);
            } else {
                c.sound(Sound::Pop, 1.0, 0.5);
            }
            c.bubble.hush();
            self.yard.join();
        }
        if now(BURP) && n > 0 {
            self.duck.burp();
        }
        // With the burp come the hearts, one after the other, on both sides of what it says.
        // (It has got that in many small parts: a hair more than five is still five.)
        for i in 0..(self.got / 5.0 - 1e-3).ceil() as i32 {
            if now(BURP + 0.20 + 0.09 * i as f32) {
                let out = look::SHOULDER.x + 0.24 + 0.12 * (i / 2) as f32;
                c.fx.pop(Bit::Heart, Vec2::new(out * [1.0, -1.0][i as usize % 2], look::EYE[1] - 0.06 + 0.06 * i as f32), c.rng);
            }
        }
        if self.sat > BOARD + STAYS {
            self.leave(c);
        }
    }

    /// Everybody goes home, whatever is going on just now. What is still in the air goes into its beak, all at once; that no longer
    /// counts. And if there is no board yet the count stays for a moment, with the best beside it.
    fn leave(&mut self, c: &mut Ctx) {
        if self.game.bubble().is_some() {
            self.burst(c);
        }
        self.tells();
        let (t, z) = (self.game.t, self.z);
        let falls = self.game.drops.iter().map(|d| (d.what, d.at.extend(z), chicks::turn(d, t), 1.0));
        for (k, (what, from, turn, size)) in falls.chain(self.yard.thrown()).enumerate() {
            self.bites.push(Bite { what, from, turn, size, t: -0.08 * k as f32, len: 0.30 });
        }
        self.game.drops.clear();
        self.sums = self.game.caught > 0 && self.hud.board.is_none();
        self.turn_to(Phase::Close);
        (self.hud.board, self.hud.closed, self.taps) = (None, true, None);
        if self.sums {
            self.hud.note = if self.hud.gold { "新纪录！".into() } else { format!("最好 {}", self.best.max(self.game.caught)) };
        } else {
            self.hud.note.clear();
            self.hud.count(0);
        }
        self.yard.go();
    }
    /// The game is over just now: what is in the air is remembered, for the sake of all that tells where it would have come down.
    fn tells(&mut self) {
        if self.phase == Phase::Play {
            let all = self.airs().0.copied().collect();
            self.told = all;
        }
    }
    /// All that has a star up there, and shade on the ground: what is in the air, or was when the game ended; and how much of that is
    /// still to be seen.
    fn airs(&self) -> (impl Iterator<Item = &Drop>, f32) {
        let on = self.phase == Phase::Play;
        let there = if on { 1.0 } else { smooth(FADES, 0.0, self.t) };
        let now = self.game.drops.iter().chain(self.yard.rising(0.0).map(|(_, d)| d)).filter(move |_| on);
        (now.chain(&self.told).filter(move |_| there > 0.0), there)
    }
    fn close(&mut self, c: &mut Ctx) -> Flow {
        self.nose.go(0.0, RUN * 0.75, 8.0, c.dt);
        if self.sums && self.t >= SUMS {
            // The count has been read. Now it has something to say to that.
            self.sums = false;
            self.hud.note.clear();
            self.hud.count(0);
            if !c.world.hush {
                c.tell(self.verdict());
            }
        }
        self.spread(1.0 - part(LEAVE - 1.10, LEAVE - 0.85, self.t));
        let home = self.duck.x.abs() < 0.02 && self.nose.v.abs() < 0.1;
        if self.t < LEAVE || !home && self.t < LEAVE + 1.0 {
            return Flow::Stay;
        }
        let home = *c.home + self.from * c.area.w;
        // (On a page the ground goes back to its place only now, and takes its home along.)
        if home.distance(c.spot) > 0.3 * c.unit && c.on_screen(home) { Flow::Then(Box::new(Walk::home(self.from))) } else { Flow::Done }
    }
    /// Where are they? It turns round for them, on one side, on the other: nobody. Oh well. (As in the rope game.)
    fn seeks(&self, p: &mut Pose) {
        let t = self.t - (LEAVE - 1.09);
        let step = |a: f32, b: f32| smooth(a, a + 0.13, t) * smooth(b + 0.13, b, t);
        let [left, right] = [step(0.0, 0.32), step(0.40, 0.72)];
        let (to, much) = (right - left, left.max(right));
        p.yaw += 0.42 * to;
        p.head.y += 0.62 * to;
        p.face.look[0] = lerp(p.face.look[0], to, much);
        p.face.smile = lerp(p.face.smile, -0.1, much);
        p.face.worry = lerp(p.face.worry, 0.5, much);
        for e in &mut p.face.eye {
            e.size = lerp(e.size, 1.08, much);
        }
        let oh = bump((t - 0.82) / 0.27);
        for w in &mut p.wing {
            w.raise = lerp(w.raise, 0.75, oh);
        }
        p.head.z += 0.14 * oh;
    }

    // ---- the moment as a whole ----

    fn aim(&self) -> Aim {
        let on = self.phase == Phase::Play;
        let beak = Vec2::new(self.nose.x + self.aside, self.game.field.beak);
        let base = Aim { beak, aside: self.aside, v: self.nose.v, side: self.ready, waits: self.calm, ..Aim::default() };
        match self.phase {
            Phase::Play | Phase::End => {
                let (hot, gum) = (self.game.hot(), self.game.gum());
                let lift = if on { self.game.lift() } else { 0.0 };
                let next = || self.yard.next().map(|at| (at.truncate(), 9.0));
                let prey = self.game.first().map(|(d, eta)| (d.at, eta.max(0.0))).or_else(next).filter(|_| on && !self.waits);
                // What fell off the bubble comes next.
                let prey = self.bitten().or(prey);
                Aim {
                    beak: base.beak + Vec2::Y * lift,
                    v: self.nose.v * self.rate,
                    lift,
                    prey,
                    hot: smooth(0.12, FIRE[0] + 0.1, hot) * smooth(FIRE[1] + 0.5, FIRE[1] - 0.1, hot),
                    floats: smooth(GUM[1] - 0.1, GUM[1] + 0.25, gum) * smooth(GUM[3] + 0.3, GUM[3], gum),
                    rain: if on && self.game.rain() { smooth(0.0, 0.6, self.fire) } else { 0.0 },
                    sits: smooth(0.55, 0.80, self.sat),
                    ..base
                }
            }
            Phase::Arrive => {
                let u = part(0.10, 0.90, self.hop);
                let lift = 0.42 * 4.0 * u * (1.0 - u);
                Aim { lift, beak: base.beak + Vec2::Y * lift, ..base }
            }
            Phase::Open => {
                // It jumps for joy; and behind it two come out. Then it has eyes only for what one of them has in its wing.
                let u = part(0.10, SPREAD[0], self.t);
                let lift = 0.45 * 4.0 * u * (1.0 - u);
                let prey = self.yard.next().filter(|_| self.t > 1.0).map(|at| (at.truncate(), 9.0));
                Aim { lift, beak: base.beak + Vec2::Y * lift, prey, ..base }
            }
            Phase::Close => {
                // From wherever it was in the air when the game stood still.
                let lift = (self.game.lift() - 0.5 * rules::G * self.t * self.t).max(0.0);
                Aim { lift, beak: base.beak + Vec2::Y * lift, prey: self.bitten(), ..base }
            }
        }
    }
    /// What is on its way into its beak of itself: where that comes from, and when it is there.
    fn bitten(&self) -> Option<(Vec2, f32)> {
        self.bites.iter().filter(|b| b.len > 0.1).map(|b| (b.from.truncate(), (b.len - b.t).max(0.0))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// How much there is of all that flies: when something else is wanted of it, that shrinks away.
    fn sky(&self) -> f32 {
        1.0 - smooth(0.0, 0.5, self.hurries())
    }
    /// Everything to eat that is in the air in `secs` seconds, when its beak will be at `beak`, as it is seen: places on the picture
    /// (duck units). A bubble of gum is there as well, as if it was some more of that.
    fn flying(&self, secs: f32, beak: f32) -> impl Iterator<Item = Vec2> + '_ {
        let (g, z) = (&self.game, self.z);
        // (What gets down to its beak it has got by then.)
        let falls = g.drops.iter().map(move |d| (d, g.later(d, secs))).filter(move |(d, at)| d.past() || at.y > g.field.beak - 0.1).map(|(_, at)| at);
        let begins = g.coming(secs).map(move |d| g.field.way(d, g.t + secs));
        let ball = g.blown(secs, beak).into_iter().flat_map(move |(mid, r)| {
            let far = (r - SNACK).max(0.0);
            [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].into_iter().map(move |way| mid + way * far).chain(self.stuck.iter().map(move |s| mid + s.1 * r))
        });
        // (What has fallen off it hangs there until it is its turn.)
        let rest = self.bites.iter().filter(|b| b.len > 0.1).map(move |b| (b, (b.t + secs) / b.len)).filter(|(_, k)| *k < 1.0).map(move |(b, k)| b.at(k, Vec3::new(beak, g.beak().y, z)));
        falls.chain(begins).chain(ball).map(move |at| at.extend(z)).chain(rest).chain(self.yard.rising(secs).map(|q| q.0)).map(flat)
    }
    /// So far to the side the count may get.
    fn wall(&self, c: &Ctx) -> f32 {
        self.size.half - self.hud.takes(c.unit).0.x
    }
    /// How far beside its head there is room for the count while nothing moves.
    fn free(&self, c: &Ctx) -> f32 {
        let (half, all) = (self.hud.takes(c.unit).0, self.flying(0.0, self.game.beak().x).chain([self.hud.cross()]).collect::<Vec<_>>());
        tied::free(self.hud.head, half, self.wall(c), &all, SNACK, -self.duck.way())
    }
    /// While it runs the count goes along beside its head, and out of the way of all that flies.
    fn leads(&mut self, c: &Ctx) {
        let (now, rate) = (self.hud.head, self.rate);
        if !self.hud.led {
            let at = self.hud.hangs(c.unit).unwrap_or(now);
            self.tied = Tied { off: at.x - now.x, v: 0.0, to: at.x - now.x };
        }
        let (half, slip) = self.hud.takes(c.unit);
        let beaks = std::array::from_fn(|k| self.game.runs(self.hand, k as f32 * EVERY * rate));
        let sky = Sky {
            head: self.duck.follows(beaks, EVERY).map(|x| Vec2::new(x, now.y)),
            // (The cross is not to be covered either.)
            flies: std::array::from_fn(|k| self.flying(k as f32 * EVERY * rate, beaks[k]).chain([self.hud.cross()]).collect()),
            snack: SNACK,
            way: self.duck.way(),
            half,
            slip,
            wall: self.wall(c),
            wait: self.hud.between(),
        };
        if std::mem::take(&mut self.fresh) {
            self.inside = self.tied.jumps(&sky, &self.hud.bounces(EVERY, Some(true)), &self.hud.bounces(EVERY, Some(false)));
        }
        let bounce = self.hud.bounces(EVERY, None);
        if sky.wait <= 0.0 {
            self.tied.step(&sky, &bounce, c.dt);
            // Between a bubble and what comes down beside it it may get into a corner.
            self.fresh = self.hud.since() > SHY && self.tied.shut_in(&sky, &bounce, &self.hud.bounces(EVERY, Some(false)), AWAY);
            if self.fresh {
                self.hud.again();
            }
        }
        self.hud.squeezed(self.tied.room(&sky, &bounce), c.dt);
        self.hud.rest = self.tied.at(&sky);
        self.hud.starts((!self.inside).then_some(self.hud.rest));
    }
    /// Those who come down here are meant for the game, and so is every press between them: from the moment in which they come out
    /// until nothing falls any more; but not while the game waits for somebody, nor while nobody can see it.
    fn keeps(&self) -> bool {
        self.phase == Phase::Open && self.lost == 0.0 || self.phase == Phase::Play && (!self.waits || self.counting())
    }

    /// And so far down below its feet: a mouse is not caught there, but fingers are, wherever there is room for them.
    fn low(&self) -> f32 {
        if self.hud.fingers { self.hud.below.max(UNDER) } else { UNDER }
    }

    /// What goes on besides: chicks, crumbs, fire, the count, the board.
    fn around(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        // The chicks throw up what comes next. (Before the game begins one of them has the first one in its wing for a while already.)
        match self.phase {
            Phase::Open if self.t > SHOWS => self.yard.throws(self.game.coming(1.2), &self.game.field, self.t - READY),
            Phase::Play => self.yard.throws(self.game.coming(LEAD), &self.game.field, self.game.t),
            _ => {}
        }
        let see = match self.phase {
            Phase::Play => self.game.first().map_or(self.game.beak(), |(d, _)| d.at),
            _ => Vec2::new(self.duck.x, look::EYE[1]),
        };
        let alone = if self.waits && self.count.is_none() && !self.menu && self.game.t > 0.1 { self.gone } else { 0.0 };
        self.yard.step(c, &mut self.bits, &Around { see, duck: self.duck.x, v: self.nose.v * self.rate, half: self.size.half, alone });
        for b in &mut self.bites {
            b.t += dt * if self.phase == Phase::Play { self.rate } else { 1.0 };
        }
        let beak = self.game.beak();
        while let Some(i) = self.bites.iter().position(|b| b.t >= b.len) {
            let b = self.bites.remove(i);
            if b.len > 0.1 {
                self.duck.bite(c, &mut self.bits, beak, chicks::crumb(b.what));
            }
        }
        self.flames(c);
        // (Only what is thrown and caught stands still while the game waits: crumbs come down, and smoke is gone.)
        self.bits.step(dt);
        self.hud.hint = self.prompt(c);
        let there = self.hud.signs();
        // (Who is to hold it up has that to do from now on, and does not run off after a snack before it is there.)
        self.yard.holds(if self.hud.hint.is_some() { there.max(1e-3) } else { there });
        if let Some(words) = self.hud.hint.filter(|_| there <= 0.0) {
            // It reaches away from the duck, if there is room for it on that side; else towards the duck.
            self.right = (self.yard.holder(self.duck.x, 0.0).1 > 0.0) == self.clear(words, c.unit);
        }
        self.hud.hand = self.pointer(c);
        self.rests = self.rests.map(|(at, t)| (at, t + dt)).filter(|(at, t)| *t < RESTS && self.hud.hand.is_none_or(|h| h.distance(*at) < HAND));
        self.taps = self.taps.map(|(at, t)| (at, t + dt));
        self.hud.touch(c.letters, c.unit);
        glide(&mut self.hud.vigor, (self.row as f32 / 12.0).min(1.0), 0.25, dt);
        if self.phase == Phase::Play {
            self.hud.nears(self.game.caught, self.best, 5);
        }
        // There is never more to read than two things: beside the count there is a word only for a moment, and none while it speaks.
        self.note.1 += dt;
        if self.phase != Phase::Close {
            self.hud.note = if self.note.1 < NOTED && c.bubble.words().is_none() { self.note.0.clone() } else { String::new() };
        }
        // While the game waits the count hangs over its head, however that is held, and so do three, two, one: or beside that, if
        // something stands still in the air just there.
        let led = self.phase == Phase::Play && (!self.waits || self.rate > 0.0);
        self.hud.head = Vec2::new(if led { self.duck.x } else { self.curl.get() }, HEAD + c.pose.at.y);
        let comes = self.fresh;
        if led {
            self.leads(c);
            self.parks = None;
        } else {
            if self.phase == Phase::Play && self.parks.is_none() {
                self.parks = Some(self.free(c));
            }
            let off = self.parks.filter(|_| self.phase == Phase::Play).unwrap_or(0.0);
            (self.hud.rest, self.fresh) = (if off == 0.0 { self.hud.head + Vec2::Y * OVER_IT } else { tied::hangs(off, self.hud.head, self.wall(c)) }, false);
            // (Three, two, one come up beside its head, too.)
            self.hud.starts((off != 0.0).then_some(self.hud.rest));
            self.hud.squeezed(1.0, dt);
        }
        self.hud.led = led;
        // (The slip of paper beside it is on its outer side. With a new count it waits until it is seen which side that will be, or it
        // would come up on one side and go over to the other at once.)
        let out = self.hud.rest.x - self.hud.head.x;
        let (to, since) = (if led { self.tied.to } else { out }, self.hud.since());
        if comes || since < 0.0 {
            self.hud.outer = 0.0;
        } else if out.abs() > 0.1 && out * to > 0.0 {
            self.hud.outer = out.signum();
        } else if since < SETTLES {
            self.hud.outer = 0.0;
        } else if self.hud.outer == 0.0 && out.abs() <= 0.1 {
            self.hud.outer = if to.abs() > 0.1 { to } else { -self.duck.way() }.signum();
        }
        self.hud.step(dt);
        self.hung = if !self.hud.boards() { 0.0 } else { self.hung + if self.hud.board.is_some() { dt } else { 0.0 } };
    }
    /// The board, as it is held up now.
    fn raised(&self) -> Raised {
        board::raised(self.duck.x, HEAD - 0.12, self.hung, self.sat - BURP)
    }
    /// Behind what the chicks hide.
    fn home(&self) -> f32 {
        if self.packs.is_some() { self.body.get() } else { self.duck.x }
    }
    /// Something else is wanted of it, and everybody hurries home.
    fn hurries(&self) -> f32 {
        self.packs.map_or(0.0, |k| 1.0 - k.clamp(0.0, 1.0))
    }

    /// Fire out of its beak, and at last some smoke.
    fn flames(&mut self, c: &mut Ctx) {
        self.fire = if self.game.rain() { self.fire + c.dt } else { 0.0 };
        let power = self.blows(c);
        self.burns(power, c.dt);
    }
    /// The tongue of fire comes and goes in a few pictures, never in one: its beak shuts on something, or the game is over, and it is
    /// drawn back in.
    fn burns(&mut self, power: f32, dt: f32) {
        self.torch.1 += (power - self.torch.1).clamp(-dt / FLAME, dt / FLAME);
    }
    /// How strong its fire is to be now.
    fn blows(&mut self, c: &mut Ctx) -> f32 {
        let hot = self.game.hot();
        if self.phase != Phase::Play || hot > FIRE[1] + 0.9 || self.rate < 0.5 {
            return 0.0;
        }
        let (p, tip) = (&*c.pose, self.tip.get());
        // Towards us it could not be seen: it always spits to one side, to the other as soon as its beak points there.
        let side = (p.yaw + p.head.y).sin();
        if side.abs() > 0.15 || hot <= c.dt {
            self.spits = side.signum();
        }
        let to = Vec2::new(self.spits * side.abs().max(0.5), 0.10 + 0.55 * (p.head.x + p.lean.x)).normalize();
        self.torch.0 = to;
        let every = |hz: f32| (hot * hz).floor() > ((hot - c.dt).max(0.0) * hz).floor();
        if (FIRE[0]..FIRE[1]).contains(&hot) {
            // (Less of it is seen while it turns from one side to the other.)
            let seen = 0.45 + 0.55 * smooth(0.05, 0.45, side.abs());
            let power = smooth(FIRE[0], FIRE[0] + 0.15, hot) * smooth(FIRE[1], FIRE[1] - 0.3, hot) * smooth(0.12, 0.45, p.beak) * seen;
            if every(20.0) && power > 0.3 {
                // (They are as fast as the duck to begin with, or it would run into them.)
                let v = to * c.rng.range(2.6, 4.2) + Vec2::new(self.nose.v * 1.2, c.rng.range(0.0, 1.4));
                self.bits.add(Kind::Spark, tip + to * c.rng.range(0.6, 1.0), v, c.rng);
            }
            if every(3.0) {
                c.cues.push(Cue { pan: duck::pan(tip.x), ..Cue::new(Sound::Puff, 0.60, 0.55) });
            }
            return power;
        }
        if hot >= FIRE[1] && every(4.5) {
            self.bits.add(Kind::Smoke, tip + to * 0.10, to * 0.7 + Vec2::new(self.nose.v * 0.6, 0.6), c.rng);
        }
        0.0
    }
}

/// From when to when the chicks come out, after the jump; when one of them takes out the first good thing; and when the game begins.
const SPREAD: [f32; 2] = [0.40, 1.05];
const SHOWS: f32 = 1.00;
const READY: f32 = 1.85;
/// So high the count hangs over its head while the game waits.
const OVER_IT: f32 = 0.62;
/// Ended by the cross, a game has no board: so long its count stays, and only then the duck says something. And so long it takes until
/// the chicks are gone, and it has looked for them. And in a hurry.
const SUMS: f32 = 0.95;
const LEAVE: f32 = 2.62;
const HURRY: f32 = 0.30;
/// So long the fire takes to come out as far as it gets, or to go back in; and so long a star is seen when the game is over.
const FLAME: f32 = 0.09;
const FADES: f32 = 0.12;

/// Where something is seen: flat on the picture, in duck units from the spot under the duck's feet.
fn flat(at: Vec3) -> Vec2 {
    Cam::new(0.0, 0.0, 1.0, TILT).at(at) * Vec2::new(1.0, -1.0)
}

/// `x`, but not beyond `from` or `to`; half-way if there is no room between them.
fn within(x: f32, from: f32, to: f32) -> f32 {
    if from < to { x.clamp(from, to) } else { (from + to) * 0.5 }
}

/// True in the one step in which `t` passes `at`.
fn passed(t: f32, dt: f32, at: f32) -> bool {
    t >= at && t - dt < at
}

impl Act for Catch {
    fn name(&self) -> &'static str {
        "catch"
    }
    fn bare(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        if self.phase == Phase::Play && self.waits && self.rate <= 0.0 && !self.counting() { 30.0 } else { 60.0 }
    }
    fn room(&self) -> Room {
        if self.phase == Phase::Arrive {
            return Room { up: 3.0, ..Room::default() };
        }
        // (A snack that turns round up there reaches a little higher. If it touched the edge, the picture would grow by much more than is
        // missing, and stay so.)
        let side = self.size.half + WING;
        Room { left: side, right: side, up: self.size.top + 0.18, down: LOW.max(self.low()) }
    }
    fn stage(&self) -> Option<Vec2> {
        let s = self.size;
        Some(if self.phase == Phase::Arrive { LEAST } else { Vec2::new(2.0 * (s.half + RIM), s.top + 0.05) })
    }
    fn cross(&self) -> Option<Vec2> {
        matches!(self.phase, Phase::Open | Phase::Play | Phase::End).then(|| self.hud.cross())
    }
    fn grips(&self) -> bool {
        self.keeps()
    }
    fn written(&self) -> [&str; 3] {
        self.hud.written()
    }
    fn news(&mut self, words: &str) -> bool {
        matches!(self.phase, Phase::Open | Phase::Play) && self.hud.tell(words)
    }
    /// Something else is wanted of it: the chicks are behind the duck in no time.
    fn pack(&mut self, dt: f32) -> bool {
        if self.packs.is_none() {
            if self.phase == Phase::Play && self.game.bubble().is_some() {
                // (Nobody is there to ask for other dice.)
                let (mid, _) = self.pops(&mut Rng::new(self.all.to_bits() as u64));
                self.last = Some(self.bang(mid));
            }
            self.tells();
            self.sums = false;
            self.hud.packs();
            if self.phase != Phase::Close {
                self.turn_to(Phase::Close);
            }
        }
        self.t += dt;
        self.burns(0.0, dt);
        // (They set out from where they are, also if they have only just come out themselves.)
        let k = self.packs.unwrap_or((self.open > 0.0) as u8 as f32) - dt / HURRY;
        self.packs = Some(k);
        self.spread(k.min(self.open));
        self.band.step(dt, false, &Pose::default());
        self.hud.step(dt);
        self.bits.step(dt);
        k > 0.0
    }
    fn parting(&mut self) -> Option<Cue> {
        self.last.take()
    }
    /// All that can be hit here is ours: nobody is to pinch it now by mistake.
    fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
        self.phase != Phase::Arrive
    }
    fn movable(&self) -> bool {
        self.phase == Phase::Arrive
    }
    fn crown(&self, p: &Pose) -> f32 {
        // (While it waits it hops now and then, and its head shoots up further than its feet.)
        CURL + p.at.y + 0.9 * p.hips.y + 0.14 * self.calm
    }
    fn voice(&self) -> f32 {
        self.duck.x
    }

    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.begun {
            (self.begun, self.from) = (true, (c.spot - *c.home) / c.area.w);
        }
        self.t += c.dt;
        self.all += c.dt;
        self.hud.hands(c);
        self.touched(c);
        let mut flow = Flow::Stay;
        match self.phase {
            Phase::Arrive => self.arrive(c),
            Phase::Open => self.open(c),
            Phase::Play => self.play(c),
            Phase::End => self.end(c),
            Phase::Close => flow = self.close(c),
        }
        let ready = matches!(self.phase, Phase::Play) || self.phase == Phase::Open && self.t > 0.95;
        glide(&mut self.ready, ready as u8 as f32, 0.10, c.dt);
        glide(&mut self.calm, (self.phase == Phase::Play && self.waits) as u8 as f32, 0.08, c.dt);
        if self.phase == Phase::Open {
            self.nose.go(self.duck.stand(self.ready), RUN, 9.0, c.dt);
        }
        let beside = match self.game.first() {
            Some((d, eta)) if self.phase == Phase::Play => (d.at.x - self.nose.x) * smooth(0.24, 0.08, eta),
            _ => 0.0,
        };
        // As far as it can get hold of it; what is out of reach it leaves alone.
        self.dart.to(if beside.abs() < 0.56 { beside } else { 0.0 }, 7.0, 0.8, c.dt);
        // It hangs at the lower edge of its bubble, on one side: or it could not see a thing.
        let bubble = self.game.bubble().filter(|_| self.phase == Phase::Play);
        glide(&mut self.aside, bubble.map_or(0.0, |b| -0.52 * b.1 * self.duck.way()), 0.10, c.dt);
        let mut aim = self.aim();
        aim.beak.x += self.dart.x;
        aim.dart = self.dart.x;
        self.duck.step(c, &mut self.bits, &aim);
        if self.phase == Phase::Close {
            self.seeks(c.pose);
        }
        let on = matches!(self.phase, Phase::Open | Phase::Play | Phase::End);
        self.band.step(c.dt, on && c.memory.record == c.now.date(), c.pose);
        if self.phase == Phase::Arrive {
            // On its way the whole picture goes along with it.
            let dx = c.pose.at.x;
            c.walk.x = dx;
            c.pose.at.x = 0.0;
            self.nose.x -= dx;
            self.duck.shift(-dx);
        } else {
            // The page may have got narrower or lower, or another screen is there now.
            c.stand(self.place(c));
        }
        self.around(c);
        flow
    }

    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        let (t, sky) = (self.game.t, self.sky());
        if sky > 0.0 {
            for d in &self.game.drops {
                chicks::draw(rig, cam, &self.treats, d.what, d.at.extend(self.z), chicks::turn(d, t), sky, 0.0);
            }
        }
        if let Some((mid, r)) = self.game.bubble() {
            for (what, off, turn) in &self.stuck {
                chicks::draw(rig, cam, &self.treats, *what, (mid + *off * r).extend(self.z - 0.1), *turn, 0.9 * sky, 0.0);
            }
        }
        self.body.set(rig.beside(Vec3::Y * 0.6).translation.x);
        self.curl.set(rig.hook(Hook::Crown).translation.x);
        // Between the tips of its beak, and gone.
        let beak = Vec3::from(rig.hook(Hook::Beak).translation);
        self.tip.set(beak.truncate());
        for b in &self.bites {
            let k = (b.t / b.len).clamp(0.0, 1.0);
            chicks::draw(rig, cam, &self.treats, b.what, b.at(k, beak - Vec3::Z * 0.10), b.turn, lerp(b.size, 1.0, k) * (1.0 - 0.45 * k * k), 0.0);
        }
        self.yard.draw(rig, cam, &self.treats, self.home(), self.hurries(), sky);
        self.band.draw(rig, cam);
    }

    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        self.hud.board(c, cam, &self.raised());
        // The sign is behind all of them: it hides nobody's face, whoever comes by there. It leans to where it reaches, and more as
        // whoever holds it falls asleep. (In a hurry it is taken along behind the duck: upright, and close.)
        let (there, m, hurry) = (self.hud.signs(), if self.right { 1.0 } else { -1.0 }, self.hurries());
        let hand = cam.at(self.yard.holder(self.home(), hurry).0);
        let lean = m * (0.35 * (1.0 - back_out(there)) + 0.30 * self.yard.sleepy()) * (1.0 - hurry);
        let size = lerp(0.1, 1.0, smooth(0.0, 0.8, there)) * (1.0 - 0.45 * smooth(0.0, 0.6, hurry));
        // (Whoever holds it steps aside when the duck comes running: near the edge of the picture it takes the sign down, so that nothing
        // of it is cut off there.)
        let room = self.size.half + WING - 0.05 - m * (hand.x - cam.x) / cam.unit;
        let most = room / (self.hud.sign_reaches(cam.unit) + 1.3 * lean.abs());
        self.hud.sign_to(c, cam, hand, lean, size.min(most), self.right);
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        let k = self.open;
        self.floor.lay(c, body, cam, &|c, cam| {
            for (x, z, half, up) in self.yard.shades(self.home(), self.hurries()) {
                stage::shade(c, cam, x, z, half, up, 0.30 * k);
            }
            // Where things will come down: as soon as they are on their way up.
            let (all, there) = self.airs();
            for d in all {
                let (up, near) = ((1.0 + (self.game.t - d.born) / RISE).min(1.0), part(d.born, d.due, self.game.t));
                stage::shade(c, cam, d.x, self.z, 0.12 + 0.14 * near, 0.0, (0.10 * up + 0.24 * near * near) * there);
            }
            self.bits.draw(c, cam, false, [self.size.half + WING, LOW], k);
        });
        self.hud.over(c, body, cam, 0.0);
    }

    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        let u = cam.unit;
        if let Some((mid, r)) = self.game.bubble().filter(|_| self.phase == Phase::Play) {
            treats::bubble(c, cam.at(mid.extend(self.z)), r * u * self.near, self.all);
        }
        self.hud.front(c, cam);
        // It comes from inside, not from the tips; and it does not get out of the picture.
        let ((to, power), tip) = (self.torch, self.tip.get());
        let room = (self.size.half + WING - 0.30) / self.near - tip.x * to.x.signum();
        stage::fire(c, cam, tip - to * 0.08, to, (room / to.x.abs().max(0.1)).max(0.35), Vec2::new(self.nose.v * -0.07, 0.0), power, self.all);
        if self.keeps() {
            // (A finger comes down wherever it wants the duck to go.)
            let (low, high) = (self.low(), if self.hud.fingers { self.size.top - 0.05 } else { STRIP });
            strip_catches(c, Hud::spot(cam, Vec2::Y * (high - low) * 0.5), Vec2::new(self.size.half, (high + low) * 0.5) * u);
            if let Some(h) = self.hud.hand.filter(|h| !self.hud.fingers && h.y > high - HAND) {
                catches(c, Hud::spot(cam, h), Vec2::splat(HAND * u), round);
            }
        } else if let Some((at, _)) = self.rests {
            // A hand that has just pressed presses once more before it has seen that this is over.
            catches(c, Hud::spot(cam, at), Vec2::splat(HAND * u), round);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        // A small star where something will turn round and come down.
        let (t, f, (all, there)) = (self.game.t, &self.game.field, self.airs());
        for d in all.filter(|d| t - d.born + RISE < STAR + stage::TIPS) {
            stage::twinkle(c, cam.at(f.way(d, d.born).extend(self.z)), cam.unit, t - d.born + RISE, STAR, there);
        }
        self.bits.draw(c, cam, true, [self.size.half + WING, LOW], self.open);
    }
}

/// How much bigger than on the line of its feet something is seen that is so high up and so near to us; and by as much
/// further from the middle.
fn grown(high: f32, z: f32) -> f32 {
    Cam::new(0.0, 0.0, 1.0, TILT).see(Vec3::new(1.0, high, z))[0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::id;
    use crate::pet::{Area, Pet, Pointer};
    use crate::util::Now;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// An afternoon, `t` seconds after it began.
    fn now(t: f32) -> Now {
        Now { unix: 1.77e9 + t as f64, hour: 15, minute: 0, month: 3, day: 12, weekday: 4 }
    }

    /// Somebody plays, or nobody: the whole pet with this act, and what came of it.
    struct Evening {
        pet: Pet,
        t: f32,
        saved: u32,
        heard: Vec<Cue>,
    }

    impl Evening {
        fn new(act: Catch, area: Area) -> Self {
            Self::of(7, act, area)
        }
        fn of(seed: u64, act: Catch, area: Area) -> Self {
            let mut pet = Pet::new(seed, now(0.0));
            pet.memory.born = 1.7e9;
            pet.areas = vec![area];
            pet.spot = Vec2::new(area.x + area.w * 0.5, area.y + area.h * 0.75);
            pet.come_home();
            pet.home = pet.spot;
            pet.mood.set(60.0);
            // (They have been playing this today: the first game of a day is saved for the sake of its diary, too, grow/mod.rs.)
            let day = crate::mood::today(now(0.0));
            let g = &mut pet.memory.grow;
            (g.day, g.got, g.did) = (day, 7, u32::MAX);
            g.note(day, 31, 1);
            pet.play(Box::new(act), 0.3);
            Evening { pet, t: 0.0, saved: 0, heard: Vec::new() }
        }
        fn at(&self, x: f32, y: f32) -> Vec2 {
            self.pet.spot + Vec2::new(x, -y) * self.pet.unit()
        }
        /// Until the act is over or `secs` have passed; true: it is over. `hand`: where the pointer is at a time.
        fn go(&mut self, secs: f32, hand: impl Fn(f32) -> Option<Vec2>) -> bool {
            let until = self.t + secs;
            while self.t < until && self.pet.doing() == "catch" {
                if let Some(p) = hand(self.t + 1.0 / 60.0) {
                    self.pet.pointer(Pointer::Move(p));
                }
                self.on();
            }
            self.pet.doing() != "catch"
        }
        /// One picture more, whatever it does by now.
        fn on(&mut self) {
            self.t += 1.0 / 60.0;
            self.pet.tick(1.0 / 60.0, now(self.t));
            self.heard.extend(self.pet.cues());
            self.saved += self.pet.asks().iter().filter(|a| matches!(a, Ask::Save)).count() as u32;
        }
        fn tap(&mut self, x: f32, y: f32) {
            let p = self.at(x, y);
            self.pet.pointer(Pointer::Down(p));
            self.pet.pointer(Pointer::Up(p));
        }
        /// Until the game is over and the board hangs there.
        fn to_the_board(&mut self) {
            let late = self.t + 60.0;
            while self.saved == 0 {
                assert!(!self.go(0.1, |_| None) && self.t < late, "there was no result");
            }
            assert!(!self.go(4.0, |_| None));
        }
    }

    const DESK: Area = Area { x: 0.0, y: 0.0, w: 1600.0, h: 860.0, scale: 1.0 };
    const CROSS: Vec2 = Vec2::new(HALF - 0.19, CREW - 0.19);

    #[test]
    fn a_game_is_played_paid_for_saved_and_over() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        let home = e.pet.spot;
        assert!(e.go(70.0, |_| None), "it never ends");
        assert!((44.0..56.0).contains(&e.t), "it took {} s", e.t);
        assert!(e.pet.memory.catch_best > 40, "it caught {}", e.pet.memory.catch_best);
        assert_eq!(e.pet.memory.record, now(0.0).date(), "a first game that good is a record");
        assert_eq!(e.saved, 1);
        assert!(e.pet.mood.level > 75.0, "mood {}", e.pet.mood.level);
        assert!(e.pet.mood.belly > 0.3, "nobody sees that it has eaten");
        assert!(e.pet.spot.distance(home) < 2.0, "it stands somewhere else");
    }

    #[test]
    fn nobody_there_it_waits_and_packs_up() {
        let mut e = Evening::new(Catch::new(), DESK);
        assert!(!e.go(12.0, |_| None), "it did not wait");
        assert!(e.go(16.0, |_| None), "it waits for ever");
        assert_eq!((e.pet.memory.catch_best, e.pet.memory.record), (0, 0));
        assert!(e.pet.mood.level < 61.0, "for nothing it got {}", e.pet.mood.level);
    }

    /// A web page that the mouse has left says that it is there.
    const NOWHERE: Vec2 = Vec2::splat(-1e5);

    #[test]
    fn a_hand_that_goes_away_stops_the_time() {
        let long = |away: f32, off: Vec2| {
            let mut e = Evening::new(Catch::new(), DESK);
            let on = e.at(0.3, 1.5);
            assert!(e.go(90.0, |t| Some(if (10.0..10.0 + away).contains(&t) { on + off } else { on })));
            e.t
        };
        let still = long(0.0, Vec2::ZERO);
        let (low, high, left, right) = (Vec2::Y * 700.0, Vec2::Y * -500.0, Vec2::X * -700.0, Vec2::X * 700.0);
        // (When it is back it counts to three first.)
        let count = BREATH + 3.0 * BEAT;
        // (Below its feet there is a good deal of the screen: only then it is just out of there.)
        for (off, free) in [(low, SLIP[1]), (high, SLIP[1]), (low * 0.58, SLIP[0]), (left, SWUNG), (right, SWUNG), (NOWHERE, SWUNG)] {
            let cost = long(5.0, off) - still;
            assert!((cost - 5.0 + free - count).abs() < 0.4, "5 s at {off} cost {cost} s");
        }
        // Whoever slips out for a moment has not left.
        for (away, off) in [(0.2, low), (0.7, low * 0.58), (9.0, low * 0.50), (1.8, left), (9.0, Vec2::X * 540.0)] {
            let cost = long(away, off) - still;
            assert!(cost.abs() < 0.1, "{away} s at {off} cost {cost} s");
        }
        // Longer than 8 s: that was it, and what has been caught counts.
        let mut e = Evening::new(Catch::new(), DESK);
        let on = e.at(0.3, 1.5);
        e.go(15.0, |_| Some(on));
        e.pet.pointer(Pointer::Move(on + Vec2::new(0.0, 700.0)));
        assert!(!e.go(7.5, |_| None));
        assert!(e.go(4.0, |_| None));
        assert_eq!(e.saved, 1);
    }

    /// Whoever pushes the mouse down to the very edge of the screen and swings it to and fro there is as good as anybody: however large
    /// the duck and the taskbar are, it runs along just as it does for a hand higher up, and does not wait for a moment.
    #[test]
    fn at_the_lower_edge_of_the_screen_a_hand_is_still_there() {
        for size in 0..3 {
            for (bar, scale) in [(40.0, 1.0), (48.0, 1.0), (48.0, 1.5)] {
                // The hand swings to and fro on this line of the screen.
                let play = |y: f32| {
                    let mut e = Evening::new(Catch::new(), Area { scale, ..DESK });
                    // It stands on the taskbar, as ever.
                    (e.pet.settings.size, e.pet.spot) = (size, Vec2::new(0.5 * DESK.w, DESK.h));
                    e.pet.come_home();
                    e.pet.home = e.pet.spot;
                    let mut waited = 0;
                    while !e.go(0.01, |t| Some(Vec2::new(0.5 * DESK.w + (t * 1.3).sin() * 220.0 * scale, y))) {
                        assert!(e.t < 90.0);
                        waited += (e.pet.written()[0] == "等你回来") as u32;
                    }
                    (e.t, e.pet.memory.catch_best, waited)
                };
                let (low, high) = (play(DESK.h + bar * scale - 1.0), play(DESK.h - 150.0 * scale));
                assert_eq!(low, high, "size {size}, a taskbar of {bar} pixels at {scale}: seconds, snacks, and pictures in which it waited");
                assert!(low.1 > 5 && low.2 == 0, "{low:?}");
            }
        }
    }

    /// Who swings the mouse hard gets past the sides again and again: that is as good as at the end of the way.
    #[test]
    fn past_the_sides_the_end_of_the_way_counts() {
        let play = |past: bool| {
            let mut e = Evening::new(Catch::new(), DESK);
            let (mid, half) = (e.at(0.0, 1.5), HALF * e.pet.unit());
            assert!(e.go(90.0, |t| {
                // (Not before the snacks are dealt, or it would be another game.)
                let x = ((t - 2.5).max(0.0) * 2.2).sin() * 2.2 * half;
                Some(mid + Vec2::X * if past { x } else { x.clamp(-half, half) })
            }));
            (e.t, e.pet.memory.catch_best, e.pet.mood.level)
        };
        let (free, held) = (play(true), play(false));
        assert_eq!(free, held);
        assert!(free.1 > 5, "it caught only {}", free.1);
    }

    #[test]
    fn a_lost_mouse_pulls_it_nowhere() {
        let mut e = Evening::new(Catch::new(), DESK);
        let on = e.at(2.0, 1.5);
        e.go(12.0, |_| Some(on));
        let x = e.pet.pose().at.x;
        e.go(1.2, |_| Some(NOWHERE));
        assert!(x > 1.0 && (e.pet.pose().at.x - x).abs() < 0.6, "it ran from {x} to {}", e.pet.pose().at.x);
    }

    #[test]
    fn the_cross_stops_it_at_once_and_nothing_is_lost() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.go(20.0, |_| None);
        e.tap(CROSS.x, CROSS.y);
        assert!(e.go(3.5, |_| None), "it goes on");
        assert!(e.pet.memory.catch_best > 8 && e.saved == 1);
    }

    /// As soon as the cross is to be seen it can be pressed, also while the rest is still unfolding.
    #[test]
    fn the_cross_counts_from_the_moment_it_is_seen() {
        let mut n = 0;
        for i in 0..26 {
            let (at, mut e) = (0.40 + 0.04 * i as f32, Evening::new(Catch::by_itself(), DESK));
            let place = e.at(CROSS.x, CROSS.y);
            e.go(at, |_| Some(place + Vec2::new(-9.0, 9.0)));
            let (r, f) = (0.08 * e.pet.unit(), e.pet.frame());
            let mid = place - Vec2::new(f.x as f32, f.y as f32);
            let near = |i: usize| (Vec2::new((i % f.body.w) as f32, (i / f.body.w) as f32) - mid).length() < r;
            let [all, on] = [0, 200].map(|a| f.body.px.iter().enumerate().filter(|(i, p)| near(*i) && p[3] >= a).count());
            if on * 10 > all * 9 {
                n += 1;
                e.tap(CROSS.x, CROSS.y);
                assert!(e.go(3.5, |_| None), "it goes on, though its cross was pressed after {at:.2} s");
            }
        }
        assert!(n > 12, "it was seen only {n} times");
    }

    /// Stopped in mid-air it falls like anything else, and red-hot it does not turn pale in an instant.
    #[test]
    fn stopped_at_a_bad_moment_it_does_not_jump() {
        let moments: [(&str, fn(&Pose) -> bool); 2] = [("in the air", |p| p.at.y > 0.25), ("red", |p| p.flush > 0.9)];
        for (what, now) in moments {
            let mut e = Evening::new(Catch::by_itself(), DESK);
            // (It begins with a jump for joy: there is nothing to stop yet.)
            e.go(3.0, |_| None);
            while !now(e.pet.pose()) {
                assert!(!e.go(0.1, |_| None), "it was never {what}");
            }
            let was = |e: &Evening| (e.pet.pose().at, e.pet.pose().flush);
            let mut last = was(&e);
            e.tap(CROSS.x, CROSS.y);
            while !e.go(0.01, |_| None) {
                let is = was(&e);
                let step = (is.0 - last.0).abs().max_element().max((is.1 - last.1).abs());
                assert!(step < 0.16, "{what}: from {last:?} to {is:?} at once");
                last = is;
            }
        }
    }

    /// It changes sides under its bubble, its neck shoots out, it stops dead: all of that is movement. A jump from one
    /// picture to the next, and back again, would be a flicker.
    #[test]
    fn from_one_picture_to_the_next_it_never_jumps() {
        for seed in [1, 2, 4, 7] {
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            let now = |e: &Evening| e.pet.pose().at.extend(e.pet.pose().yaw);
            let mut last = now(&e);
            while !e.go(0.01, |_| None) {
                let step = (now(&e) - last).abs();
                assert!(step.cmplt(Vec3::new(0.16, 0.11, 0.20)).all(), "seed {seed}, {:.2} s: {step} at once", e.t);
                last = now(&e);
            }
        }
    }

    #[test]
    fn one_tap_on_the_board_and_it_begins_again() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.to_the_board();
        let (mood, best) = (e.pet.mood.level, e.pet.memory.catch_best);
        e.tap(0.2, 1.6);
        assert!(!e.go(35.0, |_| None), "there was no second game");
        e.saved = 0;
        e.to_the_board();
        assert_eq!(e.saved, 1);
        assert!(e.pet.mood.level > mood && e.pet.memory.catch_best >= best);
        // This time it is enough.
        let mood = e.pet.mood.level;
        e.tap(CROSS.x, CROSS.y);
        assert!(e.go(3.0, |_| None), "it goes on");
        assert!(e.pet.mood.level <= mood, "it was paid twice");
    }

    /// Fed and then full of snacks it has still only one belly, and lifts its wings only once for it.
    #[test]
    fn a_meal_before_the_game_makes_it_no_rounder() {
        let after = |fed: bool| {
            let mut e = Evening::new(Catch::by_itself(), DESK);
            if fed {
                e.pet.mood.care(Care::Food(false), now(0.0));
            }
            assert!(e.go(70.0, |_| None));
            // How wide its belly is in the picture, below its wings; how high it lifts one; and what it is full of.
            let foot = e.at(0.0, 0.30).y as i32;
            let f = e.pet.frame();
            let row = f.body.px.chunks(f.body.w).nth((foot - f.y) as usize).unwrap();
            let wide = row.iter().filter(|p| p[3] > 128).count();
            (wide as f32, e.pet.pose().wing[0].raise, e.pet.mood.plump())
        };
        let (played, both) = (after(false), after(true));
        println!("{played:?}, with a meal {both:?}");
        assert!(played.2 == 0.0 && both.2 > 0.9, "{played:?} {both:?}");
        assert!(both.0 < played.0 * 1.02, "its belly: {played:?}, with a meal {both:?}");
        assert!(both.1 < played.1 + 0.03, "its wings: {played:?}, with a meal {both:?}");
    }

    /// Anything softer is lost among the other sounds; and feet that all sound the same are a machine.
    #[test]
    fn its_steps_are_heard_and_no_two_are_alike() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.go(40.0, |_| None);
        let steps: Vec<Cue> = e.heard.iter().filter(|c| c.sound == Sound::Step).copied().collect();
        assert!(steps.len() > 60, "only {} steps", steps.len());
        assert!(steps.iter().all(|s| s.gain >= 0.3), "{:?}", steps.iter().find(|s| s.gain < 0.3));
        for w in steps.windows(2) {
            assert!((w[0].gain - w[1].gain).abs() > 1e-4 && (w[0].pitch - w[1].pitch).abs() > 1e-4, "{w:?}");
        }
        // One foot is louder than the other.
        let loud: Vec<f32> = steps.iter().map(|s| s.gain).collect();
        let (odd, even): (Vec<_>, Vec<_>) = loud.windows(2).map(|w| w[1] - w[0]).enumerate().partition(|(i, _)| i % 2 == 0);
        let turns = |v: &[(usize, f32)]| v.windows(2).filter(|w| w[0].1 * w[1].1 > 0.0).count() as f32 / v.len() as f32;
        assert!(turns(&odd) > 0.6 && turns(&even) > 0.6, "left and right sound the same");
    }

    /// Who looks for a line in the menu moves the hand about all over the stage. When it is closed the game goes on by
    /// itself, and it is still the same game.
    #[test]
    fn it_waits_while_the_menu_is_open() {
        let mut e = Evening::new(Catch::new(), DESK);
        let on = e.at(0.3, 1.5);
        let hand = |t: f32| Some(on + Vec2::X * (t * 3.0).sin() * 60.0);
        // The first time the chicks are only just coming.
        let menus = [1.2, 12.0, 10.0];
        for secs in menus {
            e.go(secs, hand);
            e.pet.menu();
            assert!(!e.go(15.0, hand), "the menu ended the game");
            e.pet.menu_closed();
        }
        assert!(e.go(60.0, hand));
        let played = e.t - 15.0 * menus.len() as f32;
        assert!((44.0..59.0).contains(&played), "it took {played} s besides the menus");
        assert!(e.pet.memory.catch_best > 5);
        assert_eq!(e.pet.mood.games.len(), 1, "every menu counts as a game");
    }

    /// Another tab, another window, the lid of the computer: whoever comes back finds the game as it was, and after a three,
    /// two, one it goes on. It is still the same game.
    #[test]
    fn nothing_falls_while_nobody_sees_it() {
        for (away, ticks) in [(5.0, 1), (300.0, 1), (8.0, 8), (300.0, 300)] {
            let mut e = Evening::new(Catch::new(), DESK);
            // (What nobody has asked for falls silent after a while.)
            e.pet.command(id::CATCH);
            let on = e.at(0.3, 1.5);
            let hand = |t: f32| Some(on + Vec2::X * (t * 3.0).sin() * 60.0);
            e.go(15.0, hand);
            e.pet.frame();
            e.heard.clear();
            let before = e.pet.memory.catch_best;
            // A page stands still meanwhile; a program goes on without drawing.
            for _ in 0..ticks {
                e.t += away / ticks as f32;
                e.pet.tick(0.25, now(e.t));
                e.heard.extend(e.pet.cues());
            }
            e.go(1.9, hand);
            let counted = e.heard.iter().filter(|c| c.sound == Sound::Tick).count();
            assert_eq!(counted, 3, "{away} s away in {ticks} steps: it did not count");
            assert!(e.pet.memory.catch_best <= before + 1, "{away} s away in {ticks} steps: it went on before the three, two, one");
            let back = e.t;
            assert!(e.go(60.0, hand));
            assert!((28.0..40.0).contains(&(e.t - back)), "{away} s away in {ticks} steps: it took {} s more", e.t - back);
            assert_eq!((e.pet.mood.games.len(), e.pet.memory.catch_best > before), (1, true));
        }
        // Half an hour is enough.
        let mut e = Evening::new(Catch::new(), DESK);
        let on = e.at(0.3, 1.5);
        e.go(15.0, |_| Some(on));
        let best = e.pet.memory.catch_best;
        e.t += 1900.0;
        assert!(e.go(4.0, |_| Some(on)), "they are still there");
        assert_eq!((e.pet.memory.catch_best, e.pet.mood.games.len()), (best, 1));
    }

    /// Who has never played it reads on the sign how it is done: before anything falls, and until it runs after the hand.
    /// Whoever knows that does not read it, as long as the hand moves.
    #[test]
    fn it_tells_a_newcomer_how_it_is_played() {
        let told = |best: u32, means: Means, hand: fn(f32) -> Option<f32>| {
            let mut e = Evening::new(Catch::new(), DESK);
            (e.pet.memory.catch_best, e.pet.means) = (best, means);
            let mid = e.at(0.0, 1.5);
            let mut all = Vec::new();
            while e.t < 9.0 {
                e.go(0.05, |t| hand(t).map(|x| mid + Vec2::X * x * 100.0));
                all.push((e.t, e.pet.written()[0].to_string()));
            }
            let when = |i: Option<usize>| i.map(|i| all[i].0);
            let words = all.iter().find(|a| !a.1.is_empty()).map(|a| a.1.clone()).unwrap_or_default();
            (words, when(all.iter().position(|a| !a.1.is_empty())), when(all.iter().rposition(|a| !a.1.is_empty())))
        };
        let sways = |t: f32| Some((t * 2.0).sin() * 1.5);
        let (words, from, to) = told(0, Means::Desk, sways);
        assert_eq!(words, "鼠标到哪，我跑到哪");
        assert!(from.unwrap() < 1.6 && (3.2..6.0).contains(&to.unwrap()), "from {from:?} to {to:?}");
        assert_eq!(told(0, Means::Touch, sways).0, "手指到哪，我跑到哪");
        // Nobody has moved a thing: there it stays.
        assert!(told(0, Means::Page, |_| None).2.unwrap() > 8.9);
        // They know how.
        assert_eq!(told(23, Means::Desk, sways).1, None);
        let still = told(23, Means::Desk, |_| Some(0.5));
        assert!((4.0..6.0).contains(&still.1.unwrap()) && still.2.unwrap() > 8.9, "{still:?}");
    }

    /// The game as it is, and somebody who looks at it after every step.
    struct Watched<F: FnMut(&Catch, &Ctx)>(Catch, F);
    impl<F: FnMut(&Catch, &Ctx)> Act for Watched<F> {
        fn name(&self) -> &'static str {
            "catch"
        }
        fn room(&self) -> Room {
            self.0.room()
        }
        fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
            self.0.wants(at, on)
        }
        fn grips(&self) -> bool {
            self.0.grips()
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            let flow = self.0.step(c);
            self.1(&self.0, c);
            flow
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.0.props(rig, cam);
        }
        fn behind(&self, c: &mut Canvas, cam: &Cam) {
            self.0.behind(c, cam);
        }
        fn front(&self, c: &mut Canvas, cam: &Cam) {
            self.0.front(c, cam);
        }
        fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
            self.0.ground(c, body, cam);
        }
        fn air(&self, c: &mut Canvas, cam: &Cam) {
            self.0.air(c, cam);
        }
    }
    /// A whole game, with somebody who looks on.
    fn watch(seed: u64, best: u32, auto: bool, area: Area, hand: impl Fn(&Evening, f32) -> Option<Vec2>, look: impl FnMut(&Catch, &Ctx) + 'static) -> Evening {
        let mut e = Evening::of(seed, Catch::by_itself(), area);
        e.pet.memory.catch_best = best;
        e.pet.play(Box::new(Watched(if auto { Catch::by_itself() } else { Catch::new() }, look)), 0.0);
        while e.pet.doing() == "catch" && e.t < 70.0 {
            let to = hand(&e, e.t);
            e.go(0.01, |_| to);
        }
        e
    }
    /// Hands that play: one that gets nearly everything, a slow one, and one that swings about.
    fn sways(e: &Evening, t: f32) -> Option<Vec2> {
        Some(e.at((t * 1.1).sin() * 2.6 + (t * 2.7).sin() * 0.6, 1.4))
    }

    /// Nothing comes out of nothing: whatever falls was in the wing of a chick first, and flew up from there. From one picture to the
    /// next it goes on from where it was. And for a good while before it begins to fall a star shows where that will be.
    #[test]
    fn all_that_falls_is_thrown_up_first() {
        for seed in 1..7 {
            let (mut last, mut all) = (std::collections::HashMap::<u32, (Vec3, f32)>::new(), 0);
            let e = watch(seed, 0, seed % 2 == 0, DESK, sways, move |g, c| {
                if g.phase != Phase::Play {
                    return;
                }
                let t = g.game.t;
                let now: Vec<(u32, Vec3, f32)> = g.yard.rising(0.0).map(|(at, d)| (d.id, at, d.born)).chain(g.game.drops.iter().map(|d| (d.id, d.at.extend(g.z), d.born))).collect();
                for (id, at, born) in now {
                    match last.insert(id, (at, t)) {
                        None => {
                            all += 1;
                            assert!(born - t > RISE - 0.03, "game {seed}, {id}: it is seen only {} s before it falls", born - t);
                            let near = g.yard.places().iter().map(|(chick, _)| (at - *chick - Vec3::Y * 0.6).length()).fold(9.0, f32::min);
                            assert!(near < 0.95, "game {seed}, {id}: it comes out of nothing, {near} from a chick");
                        }
                        Some((was, before)) => {
                            let (step, secs) = ((at - was).length(), (t - before).max(c.dt));
                            assert!(step < 26.0 * secs + 0.02, "game {seed}, {id}: it jumps by {step} in {secs} s");
                        }
                    }
                }
                assert!(all < 60);
            });
            assert!(e.pet.memory.catch_best > 5, "game {seed}");
        }
    }

    /// The count keeps out of the way of all that flies, of a bubble of gum with all that sticks to it, and of the cross: next to never
    /// does it meet something in a whole game, whoever plays; and it hangs near its head all the time, on the picture.
    #[test]
    fn nothing_ever_lies_on_the_count() {
        let mut worst = 0;
        for (area, seeds) in [(DESK, 1..9), (Area { w: 640.0, ..DESK }, 11..14)] {
            for seed in seeds {
                let seen = Rc::new(RefCell::new((0, 0, 0.0f32, 0.0f32)));
                let all = seen.clone();
                watch(seed, if seed % 2 == 0 { 20 } else { 0 }, seed % 3 != 0, area, sways, move |g, c| {
                    if g.phase != Phase::Play || g.waits {
                        return;
                    }
                    let Some((at, half)) = g.hud.drawn(c.unit) else { return };
                    // (The letters themselves are smaller than their place, and a snack is not a square.)
                    let all_there = g.flying(0.0, g.game.beak().x).chain([g.hud.cross()]);
                    let deep = all_there.map(|f| (half * Vec2::new(0.94, 0.90) + 0.17 - (f - at).abs()).min_element()).fold(-9.0, f32::max);
                    let mut s = all.borrow_mut();
                    s.0 += 1;
                    s.1 += (deep > 0.0) as u32;
                    s.2 = s.2.max(deep);
                    s.3 = s.3.max((at - g.hud.head).length());
                });
                let (all, on, deep, far) = *seen.borrow();
                let bad = all < 1500 || on * 200 > all || deep > 0.4 || far > 2.0;
                worst += bad as u32;
                println!("game {seed}: something lies on it in {on} of {all} pictures, {deep:.2} deep; it is up to {far:.2} from its head{}", if bad { ": no!" } else { "" });
            }
        }
        assert_eq!(worst, 0);
    }

    /// Whoever plays looks at the bottom of the screen for it: there it stays, however low that is.
    #[test]
    fn its_feet_stay_on_their_line() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.pet.spot.y = DESK.h;
        // (It settles there by itself.)
        e.go(0.5, |_| None);
        let line = e.pet.spot.y;
        assert!(line > DESK.h - 12.0);
        while !e.go(0.05, |_| None) {
            assert!((e.pet.spot.y - line).abs() < 0.5, "{:.1} s: they are at {} instead of {line}", e.t, e.pet.spot.y);
        }
    }

    /// How many pixels of its picture catch a press, though there is nothing to be seen; and does one of them at this place?
    fn unseen(e: &mut Evening, at: Vec2) -> (usize, bool) {
        let p = e.at(at.x, at.y);
        let f = e.pet.frame();
        let all = f.body.px.iter().filter(|p| (1..=2).contains(&p[3])).count();
        let (x, y) = ((p.x as i32 - f.x) as usize, (p.y as i32 - f.y) as usize);
        (all, f.body.px[y * f.body.w + x][3] > 0)
    }

    /// While it plays a press between them is meant for the game, from one end to the other. As soon as nobody is there, or all is
    /// over, whatever lies behind has it again, and a finger can move the page.
    #[test]
    fn between_them_presses_are_caught_only_while_it_plays() {
        for means in [Means::Desk, Means::Touch] {
            let mut e = Evening::new(Catch::new(), DESK);
            e.pet.means = means;
            let on = e.at(-0.2, 1.5);
            let (left, right) = (Vec2::new(-3.6, 1.7), Vec2::new(3.4, 1.7));
            let all = |e: &mut Evening| [left, right].map(|p| unseen(e, p));
            let mut last = 0;
            for t in [0.5, 1.5, 4.0, 14.0, 37.0] {
                e.go(t - e.t, |_| Some(on));
                let is = all(&mut e);
                assert!(is[0].1 && is[1].1 && e.pet.grips(), "{means:?}, after {t} s: a press falls through");
                last = is[0].0;
            }
            assert!(last > 100_000, "{last}");
            // They leave: at once it is free, but for those who are there. (There are always a few pixels at the rim of whatever is
            // drawn that nobody sees.)
            let off = on - Vec2::Y * 700.0;
            e.go(0.6, |_| Some(off));
            assert!(all(&mut e).iter().all(|a| a.0 < 5000 && !a.1) && !e.pet.grips(), "{means:?}: it waits, and still holds {:?}", all(&mut e));
            // They are back: it counts, and that is part of it.
            e.go(0.5, |_| Some(on));
            assert!(all(&mut e).iter().all(|a| a.1) && e.pet.grips(), "{means:?}: it counts, and a press falls through");
            e.go(12.0, |_| Some(on));
            assert!(all(&mut e).iter().all(|a| a.0 < 5000 && !a.1) && !e.pet.grips(), "{means:?}: all is over, and it holds {:?}", all(&mut e));
            // The board is there: a tap on the duck, and on it goes; then the cross ends it.
            e.tap(0.0, 1.2);
            e.go(1.5, |_| Some(on));
            assert!(all(&mut e).iter().all(|a| a.1) && e.pet.grips(), "{means:?}: the second game");
            e.tap(CROSS.x, CROSS.y);
            e.go(0.1, |_| None);
            let held = unseen(&mut e, CROSS);
            // (A hand that has just pressed may press once more.)
            assert!(held.0 < 8000 && held.1 && !e.pet.grips(), "{means:?}: {held:?}");
            e.go(1.2, |_| None);
            assert!(!unseen(&mut e, CROSS).1, "{means:?}");
        }
    }

    /// Put down in the middle of the screen it has a good deal of that below its feet, and a hand down there leads it like any other. For
    /// fingers there is something to come down on, to the very edge of the screen, as long as it plays; a mouse has what lies behind.
    #[test]
    fn a_hand_below_its_feet_leads_it_too() {
        let caught = |e: &mut Evening, x: f32, y: f32| {
            e.pet.frame();
            e.pet.solid(e.at(x, y))
        };
        for means in [Means::Desk, Means::Touch] {
            let mut e = Evening::new(Catch::new(), DESK);
            e.pet.means = means;
            let (on, low) = (e.at(0.0, 1.5), (DESK.h - e.pet.spot.y) / e.pet.unit());
            assert!((1.8..2.4).contains(&low), "it stands {low} above the edge");
            e.go(6.0, |_| Some(on));
            for (i, deep) in [0.5, 1.2, 1.8, low - 0.03, low + 0.2].into_iter().enumerate() {
                let to = Vec2::new(if i % 2 == 0 { 2.2 } else { -2.2 }, -deep);
                assert_eq!(caught(&mut e, to.x, to.y), means == Means::Touch && deep < low, "{means:?}, {deep} below its feet: is a press caught there?");
                let p = e.at(to.x, to.y);
                e.go(1.2, |_| Some(p));
                let at = e.pet.pose().at.x;
                assert!(at * to.x > 0.0 && at.abs() > 1.2, "{means:?}, {deep} below its feet: the hand is at {}, and it is at {at}", to.x);
                assert!(e.pet.written()[0] != "等你回来", "{means:?}, {deep} below its feet: it waits for them");
            }
            // They leave: at once whatever lies there has it back.
            e.go(1.0, |_| Some(on - Vec2::Y * 700.0));
            assert!(!caught(&mut e, 0.0, -1.0) && !caught(&mut e, -2.2, -1.8), "{means:?}: it waits, and still holds that");
        }
        // Where it stands on the taskbar it is as ever.
        let mut e = Evening::new(Catch::new(), DESK);
        (e.pet.means, e.pet.spot.y, e.pet.home.y) = (Means::Touch, DESK.h, DESK.h);
        let on = e.at(0.0, 1.5);
        e.go(6.0, |_| Some(on));
        assert!(caught(&mut e, 2.2, 0.1) && !caught(&mut e, 2.2, -0.15), "on the taskbar");
    }

    /// Another screen is taken up by a film, and the hand is there: nobody can play, for however long. Whatever lies behind the game has
    /// every press meanwhile, and the sign tells for whom it waits. When they are back it counts to three, and goes on.
    #[test]
    fn while_a_film_fills_another_screen_it_holds_nothing() {
        let mut e = Evening::new(Catch::new(), DESK);
        let (on, free) = (e.at(-0.2, 1.5), Vec2::new(-3.6, 1.7));
        e.go(9.0, |_| Some(on));
        assert!(unseen(&mut e, free).1 && e.pet.grips(), "it does not even play");
        e.pet.world.hush = true;
        for secs in [0.6, 1.0, 1.4, 2.0, 3.0, 8.0, 40.0] {
            e.go(9.0 + secs - e.t, |_| Some(on));
            let held = unseen(&mut e, free);
            assert!(held.0 < 5000 && !held.1 && !e.pet.grips(), "after {secs} s it holds {held:?}");
            assert!(secs < 1.0 || e.pet.written()[0] == "等你回来", "after {secs} s the sign says {:?}", e.pet.written()[0]);
        }
        e.pet.world.hush = false;
        e.go(0.6, |_| Some(on));
        assert!(unseen(&mut e, free).1 && e.pet.grips() && e.pet.written()[0].is_empty(), "they are back, and it does not count");
        let best = e.pet.memory.catch_best;
        assert!(e.go(60.0, |_| Some(on)) && e.pet.memory.catch_best > best, "it did not go on");
    }

    /// Whoever leaves reads once that it waits for them: the sign comes up, and stays there until they are back, whatever has just
    /// fallen beside the duck.
    #[test]
    fn that_it_waits_is_told_once() {
        for seed in 1..13 {
            for (from, off) in [(7.3, 5.0), (11.9, -3.0), (16.7, 5.0)] {
                let mut e = Evening::of(seed, Catch::new(), DESK);
                e.pet.memory.catch_best = 30;
                let (away, mut last, mut ups) = (from + 0.13 * seed as f32, false, 0);
                while e.t < away + 6.0 {
                    let to = if e.t < away { sways(&e, e.t) } else { Some(e.at(0.4, off)) };
                    e.go(0.01, |_| to);
                    let up = e.pet.written()[0] == "等你回来";
                    ups += (up && !last) as u32;
                    last = up;
                }
                assert!(ups == 1 && last, "game {seed}, away at {away:.1} s: it came up {ups} times, and is up at last: {last}");
            }
        }
    }

    /// How much of the light wood of a sign is to be seen, in square duck units.
    fn wood(p: &mut Pet) -> f32 {
        let u = p.unit();
        let is = |p: &&[u8; 4]| {
            let [r, g, b, a] = p.map(u32::from);
            a == 255 && (200..=250).contains(&r) && (72 * r..86 * r).contains(&(100 * g)) && (44 * r..62 * r).contains(&(100 * b))
        };
        p.frame().body.px.iter().filter(is).count() as f32 / (u * u)
    }

    /// Something else is chosen while a chick holds the sign up: it runs behind the duck with it. From one picture to the next there is a
    /// little less of it, until nothing is left; it is not gone all at once.
    #[test]
    fn the_sign_is_taken_along_when_something_else_is_chosen() {
        for (best, secs) in [(0, 1.7), (0, 2.6), (30, 16.0)] {
            for next in [id::EAT, id::ROPE, id::BED] {
                let mut e = Evening::new(Catch::new(), DESK);
                e.pet.memory.catch_best = best;
                let (on, off) = (e.at(0.1, 1.5), e.at(0.1, 6.0));
                e.go(secs, |t| Some(if t > 14.0 { off } else { on }));
                assert!(!e.pet.written()[0].is_empty(), "after {secs} s there is no sign");
                let mut all = vec![wood(&mut e.pet)];
                e.pet.command(next);
                for _ in 0..18 {
                    e.t += 1.0 / 60.0;
                    e.pet.tick(1.0 / 60.0, now(e.t));
                    all.push(wood(&mut e.pet));
                }
                let least = all.iter().copied().fold(f32::MAX, f32::min);
                let most = all.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max) / (all[0] - least);
                println!("after {secs} s, then {next}: {all:.2?}");
                assert!(all[0] - least > 0.2, "after {secs} s, then {next}: it was not there: {all:.2?}");
                assert!(most < 0.24, "after {secs} s, then {next}: {:.0} % of it is gone in one picture: {all:.2?}", 100.0 * most);
            }
        }
    }

    /// The game, for somebody who looks at it while it is put away, too.
    struct Shared(Rc<RefCell<Catch>>);
    impl Act for Shared {
        fn name(&self) -> &'static str {
            "catch"
        }
        fn room(&self) -> Room {
            self.0.borrow().room()
        }
        fn stage(&self) -> Option<Vec2> {
            self.0.borrow().stage()
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.0.borrow_mut().step(c)
        }
        fn pack(&mut self, dt: f32) -> bool {
            self.0.borrow_mut().pack(dt)
        }
        fn parting(&mut self) -> Option<Cue> {
            self.0.borrow_mut().parting()
        }
        fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
            self.0.borrow().wants(at, on)
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.0.borrow().props(rig, cam);
        }
        fn behind(&self, c: &mut Canvas, cam: &Cam) {
            self.0.borrow().behind(c, cam);
        }
        fn front(&self, c: &mut Canvas, cam: &Cam) {
            self.0.borrow().front(c, cam);
        }
        fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
            self.0.borrow().ground(c, body, cam);
        }
        fn air(&self, c: &mut Canvas, cam: &Cam) {
            self.0.borrow().air(c, cam);
        }
    }
    /// It plays by itself, and that can be looked into from outside.
    fn shared(seed: u64) -> (Evening, Rc<RefCell<Catch>>) {
        let game = Rc::new(RefCell::new(Catch::by_itself()));
        let mut e = Evening::of(seed, Catch::by_itself(), DESK);
        e.pet.play(Box::new(Shared(game.clone())), 0.0);
        (e, game)
    }
    /// What may come in between: the cross, or something else that is chosen.
    const ELSE: [Option<u32>; 6] = [None, Some(id::EAT), Some(id::BED), Some(id::ROPE), Some(id::SIGN), Some(id::HIDE)];
    fn cuts(e: &mut Evening, what: Option<u32>) {
        match what {
            None => e.tap(CROSS.x, CROSS.y),
            Some(id) => e.pet.command(id),
        }
    }

    /// Whatever comes in between while it blows a bubble: that goes bang, which is heard, and what it was made of flies apart. It is
    /// not simply gone.
    #[test]
    fn a_bubble_that_is_cut_short_goes_bang() {
        for what in ELSE {
            for large in [0.15, 0.40] {
                let (mut e, game) = shared(7);
                while !game.borrow().game.bubble().is_some_and(|b| b.1 > large) {
                    assert!(!e.go(0.01, |_| None), "it never blows one");
                }
                e.heard.clear();
                cuts(&mut e, what);
                e.on();
                // (The cross makes a sound of its own.)
                let (goo, bangs) = (game.borrow().bits.many(|k| k == Kind::Goo), e.heard.iter().filter(|c| c.sound == Sound::Pop && c.gain > 0.6).count());
                assert!(goo >= 4 && (goo >= 10 || large < 0.4) && bangs == 1, "then {what:?}, {large} large: {goo} drops of it, and {bangs} bangs");
            }
        }
    }

    /// How much fire is to be seen, in square duck units.
    fn blaze(p: &mut Pet) -> f32 {
        let u = p.unit();
        p.frame().body.px.iter().filter(|p| [[0xF4, 0x51, 0x1E, 255], [0xFF, 0x9A, 0x1F, 255], [0xFF, 0xE4, 0x6B, 255]].contains(p)).count() as f32 / (u * u)
    }
    /// Fire comes out of its beak in a few pictures, and goes back into it in a few: when it bites something meanwhile, and whatever comes
    /// in between.
    #[test]
    fn fire_is_never_there_or_gone_at_once() {
        for (seed, what) in [(7, None), (11, None)].into_iter().chain(ELSE.map(|w| (7, Some(w)))) {
            let (mut e, game) = shared(seed);
            while blaze(&mut e.pet) < 0.05 {
                assert!(!e.go(0.05, |_| None), "it never spits fire");
            }
            let mut all = vec![blaze(&mut e.pet)];
            for i in 0..if what.is_some() { 60 } else { 190 } {
                if let (40, Some(what)) = (i, what) {
                    cuts(&mut e, what);
                }
                e.on();
                all.push(blaze(&mut e.pet));
            }
            let most = all.iter().copied().fold(0.0, f32::max);
            let step = all.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            println!("game {seed}, then {what:?}: at most {most:.2}, and {step:.2} of that at once");
            assert!(most > 0.25 && all[all.len() - 1] < 0.02, "game {seed}, then {what:?}: {all:.2?}");
            assert!(step < 0.45 * most, "game {seed}, then {what:?}: {step:.2} of {most:.2} in one picture: {all:.2?}");
            drop(game);
        }
    }

    /// The board is not simply there: it is raised from behind the duck, a little more in every picture.
    #[test]
    fn the_board_comes_up_little_by_little() {
        for (seed, best) in [(3, 0), (5, 90), (7, 12)] {
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            e.pet.memory.catch_best = best;
            while !e.pet.written()[0].contains("再来") {
                assert!(!e.go(0.5, |_| None) && e.t < 60.0, "there is no board");
            }
            // Once more, and now with a look at every picture of it.
            let until = e.t;
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            e.pet.memory.catch_best = best;
            e.go(until - 3.0, |_| None);
            let mut all = vec![];
            while e.t < until {
                e.on();
                all.push(wood(&mut e.pet));
            }
            let most = all.iter().copied().fold(0.0, f32::max);
            let step = all.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
            println!("game {seed}: {most:.2} of it, {step:.2} at once");
            assert!(most > 0.5 && step < 0.35 * most, "game {seed}: {step:.2} of {most:.2} in one picture: {all:.2?}");
        }
    }

    /// The first snack flies up, and it sets off: from where it stands, and as it stands there. It does not twitch, wherever the hand is,
    /// however large it is, nor when it begins again.
    #[test]
    fn it_sets_off_from_where_it_stands() {
        let calm = |e: &mut Evening, hand: f32, secs: f32| {
            let mid = e.at(hand, 1.5);
            let mut all: Vec<Vec2> = vec![];
            let until = e.t + secs;
            while e.t < until {
                e.go(0.01, |_| Some(mid));
                all.push(Vec2::new(e.pet.pose().at.x, e.pet.pose().head.y));
            }
            // How much faster, or slower, it is from one picture to the next.
            all.windows(3).map(|w| ((w[2] - w[1]) - (w[1] - w[0])).abs()).fold(Vec2::ZERO, Vec2::max)
        };
        for size in 0..3 {
            for (seed, hand) in [(1, -2.4), (2, -0.6), (3, 0.3), (7, 2.4)] {
                let mut e = Evening::of(seed, Catch::new(), DESK);
                e.pet.settings.size = size;
                e.go(1.5, |_| None);
                let first = calm(&mut e, hand, 0.7);
                e.to_the_board();
                e.tap(0.2, 1.6);
                let again = calm(&mut e, hand, 3.0);
                println!("size {size}, game {seed}: {first:.3} {again:.3}");
                assert!(first.max(again).cmplt(Vec2::splat(0.12)).all(), "size {size}, game {seed}, a hand at {hand}: it jerks by {first} and {again}");
            }
        }
    }

    /// The cross ends it, and whatever is in the air goes on from where it is, turned as it is there, and as large: also what has only
    /// just been thrown.
    #[test]
    fn what_is_in_the_air_at_the_end_goes_on_from_there() {
        let (mut thrown, mut all) = (0, 0);
        for i in 0..48 {
            let (mut e, game) = shared(1 + i % 6);
            e.go(5.0 + 0.73 * i as f32, |_| None);
            let there = |g: &Catch| g.game.drops.iter().map(|d| (d.what, d.at.extend(g.z), chicks::turn(d, g.game.t), 1.0)).chain(g.yard.thrown()).collect::<Vec<_>>();
            let was = there(&game.borrow());
            thrown += game.borrow().yard.thrown().count();
            all += was.len();
            e.tap(CROSS.x, CROSS.y);
            e.on();
            let g = game.borrow();
            assert!(g.phase == Phase::Close && there(&g).is_empty());
            for (what, at, turn, size) in was {
                let on = g.bites.iter().any(|b| b.what == what && b.from.distance(at) < 0.45 && b.turn.angle_between(turn).abs() < 0.5 && (b.size - size).abs() < 0.12);
                assert!(on, "game {}, {:.1} s: {what:?} at {at}, {size} large, is gone, or somewhere else", 1 + i % 6, e.t);
            }
        }
        assert!(thrown > 8 && all > 60, "only {thrown} of {all} had just been thrown");
    }

    /// The small star that tells where something will turn round fades when the game is over. It is not gone from one picture to the next.
    #[test]
    fn a_star_fades_when_the_game_is_over() {
        let shine = |g: &mut Catch| {
            let (r, u, bits) = (g.room(), 100.0, std::mem::take(&mut g.bits));
            let mut px = Canvas::new(((r.left + r.right) * u) as usize, ((r.up + r.down) * u) as usize);
            g.air(&mut px, &Cam::new(r.left * u, r.up * u, u, g.tilt()));
            g.bits = bits;
            px.px.iter().map(|p| p[3] as f32 / 255.0).sum::<f32>()
        };
        for (i, what) in ELSE.into_iter().enumerate() {
            let (mut e, game) = shared(7);
            e.go(8.0 + 1.7 * i as f32, |_| None);
            while shine(&mut game.borrow_mut()) < 60.0 {
                assert!(!e.go(0.01, |_| None), "there is no star");
            }
            cuts(&mut e, what);
            let mut all = vec![shine(&mut game.borrow_mut())];
            for _ in 0..14 {
                e.on();
                all.push(shine(&mut game.borrow_mut()));
            }
            let (most, step) = (all.iter().copied().fold(0.0, f32::max), all.windows(2).map(|w| w[0] - w[1]).fold(0.0, f32::max));
            assert!(step < 0.45 * most && all[14] == 0.0, "then {what:?}: {all:.0?}");
        }
    }

    /// Nobody plays, and everything stands still in the air: the count can be read all the while, and so can three, two, one.
    #[test]
    fn nothing_lies_on_the_count_while_it_waits() {
        let (mut worst, mut held) = (0.0f32, 0);
        for seed in 1..13 {
            for away in [7.3, 9.9, 12.4, 17.7, 24.6, 33.1] {
                let seen = Rc::new(RefCell::new((0.0f32, 0.0f32)));
                let all = seen.clone();
                let away = away + 0.17 * seed as f32;
                watch(seed, 0, false, DESK, move |e, t| if (away..away + 4.0).contains(&t) { Some(e.at(0.4, 5.0)) } else { sways(e, t).filter(|_| t < away + 9.0) }, move |g, c| {
                    let mut s = all.borrow_mut();
                    s.0 = if g.waits && g.phase == Phase::Play { s.0 + c.dt } else { 0.0 };
                    // (It is on its way there for a moment.)
                    if s.0 < 0.5 {
                        return;
                    }
                    let Some((at, half)) = g.hud.drawn(c.unit) else { return };
                    let deep = g.flying(0.0, g.game.beak().x).map(|f| (half * Vec2::new(0.94, 0.90) + 0.17 - (f - at).abs()).min_element()).fold(-9.0, f32::max);
                    s.1 = s.1.max(deep);
                });
                let deep = seen.borrow().1;
                held += (deep > 0.05) as u32;
                worst = worst.max(deep);
            }
        }
        println!("something lies on it in {held} of 72 pauses, {worst:.2} deep");
        assert!(held == 0, "something lies on it in {held} of 72 pauses, {worst:.2} deep");
    }

    /// It stops because nobody plays: only what has been thrown stands still. Crumbs come down as ever, and smoke is gone after a while.
    #[test]
    fn crumbs_come_down_and_smoke_goes_while_it_waits() {
        for (what, is) in [("crumbs", (|k| matches!(k, Kind::Crumb(_))) as fn(Kind) -> bool), ("smoke", |k| k == Kind::Smoke)] {
            for seed in [7, 11] {
                let (mut e, game) = shared(seed);
                e.go(4.0, |_| None);
                while game.borrow().bits.many(is) < if what == "smoke" { 2 } else { 5 } {
                    assert!(!e.go(0.02, |_| None), "game {seed}: there is no {what}");
                }
                e.pet.world.hush = true;
                e.go(1.4, |_| None);
                let g = game.borrow();
                let left = g.bits.many(|_| true);
                assert!(g.waits && left == 0, "game {seed}, after some {what}: {left} pieces still hang in the air");
            }
        }
    }

    /// The count comes up on one side of its head, and its slip of paper is on the outer side from the first moment on: it does not come
    /// up on one side, and go over to the other at once.
    #[test]
    fn the_slip_comes_up_on_the_side_where_it_stays() {
        let seen = Rc::new(RefCell::new((0, vec![])));
        for (seed, best) in (1..15).flat_map(|s| [(s, 8), (s, 20)]) {
            let (all, mut now) = (seen.clone(), (0, 0.0f32, None::<f32>));
            watch(seed, best, seed % 2 == 0, DESK, sways, move |g, c| {
                if g.phase != Phase::Play || g.waits || g.hud.count == 0 {
                    return;
                }
                if g.hud.count != now.0 {
                    now = (g.hud.count, 0.0, None);
                }
                let Some(side) = g.hud.sided(c.unit) else { return };
                match now.2 {
                    None => {
                        now = (now.0, 0.0, Some(side));
                        all.borrow_mut().0 += 1;
                    }
                    Some(was) if was != side && now.1 < 0.30 => {
                        all.borrow_mut().1.push((seed, g.game.t, now.1));
                        now.2 = Some(side);
                    }
                    _ => now.1 += c.dt,
                }
            });
        }
        let (all, turned) = seen.take();
        assert!(all > 60 && turned.len() * 20 < all, "{} of {all} slips go over at once: {turned:.2?}", turned.len());
    }

    /// Whoever misses the last ones, too: they come down, and a chick has them. Only when nothing is in the air any more does it sit down,
    /// and has its board brought.
    #[test]
    fn what_is_missed_at_last_comes_down_before_the_board_goes_up() {
        let mut missed = 0;
        for seed in 1..10 {
            for hand in [sways as fn(&Evening, f32) -> Option<Vec2>, |e, t| Some(e.at((t * 0.5).sin() * 1.5, 1.4)), |e, _| Some(e.at(0.2, 1.4))] {
                let seen = Rc::new(RefCell::new((0u32, false, 0.0f32)));
                let all = seen.clone();
                watch(seed, 0, false, DESK, hand, move |g, c| {
                    let mut s = all.borrow_mut();
                    if g.phase == Phase::Play {
                        s.1 = g.yard.busy();
                    }
                    if g.phase == Phase::End {
                        s.0 += 1;
                        s.2 += if g.yard.busy() { c.dt } else { 0.0 };
                        let flies = g.flying(0.0, g.game.beak().x).count();
                        assert!(flies == 0 && g.yard.next().is_none() && g.game.drops.is_empty(), "game {seed}: it sits, and {flies} of them are still in the air");
                    }
                });
                let (ends, last, busy) = *seen.borrow();
                assert!(ends > 300, "game {seed}: it ends after {ends} pictures");
                missed += last as u32;
                assert!(busy < 3.0, "game {seed}: something lies there for {busy} s");
            }
        }
        assert!(missed > 9, "in only {missed} of 27 games something was missed at last");
    }
    /// Something else is chosen, and the two have only just come out, or are here for long: they go back from where they are. None of them
    /// is somewhere else in the next picture, or nowhere, but behind the duck.
    #[test]
    fn they_go_back_from_where_they_are() {
        for secs in [0.45, 0.55, 0.65, 0.75, 0.85, 0.95, 1.1, 1.6, 12.0] {
            let game = Rc::new(RefCell::new(Catch::by_itself()));
            let mut e = Evening::new(Catch::by_itself(), DESK);
            e.pet.play(Box::new(Shared(game.clone())), 0.0);
            e.go(secs, |_| None);
            // Where they stand, from the duck, as far as they are to be seen. (A chick has a wider shade than what lies there.)
            let places = |e: &mut Evening| {
                e.pet.frame();
                let g = game.borrow();
                g.yard.shades(g.home(), g.hurries()).filter(|s| s.2 == 0.30).map(|s| Vec2::new(s.0 - g.home(), s.1)).collect::<Vec<_>>()
            };
            let mut was = places(&mut e);
            assert_eq!(was.len(), 2, "after {secs} s: {was:?}");
            e.pet.play(Box::new(crate::acts::idle::Idle::default()), 0.3);
            for i in 0..24 {
                e.t += 1.0 / 60.0;
                e.pet.tick(1.0 / 60.0, now(e.t));
                if !e.pet.rolls_up() {
                    break;
                }
                let is = places(&mut e);
                if is.len() == was.len() {
                    let step = is.iter().zip(&was).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max);
                    assert!(step < 0.35, "after {secs} s, picture {i}: one of them jumps by {step:.2}: {was:.2?}, {is:.2?}");
                } else {
                    let far = was.iter().map(|a| a.x.abs()).fold(9.0, f32::min);
                    assert!(far < 0.45, "after {secs} s, picture {i}: one of them is gone, {far:.2} from the duck: {was:.2?}");
                }
                was = is;
            }
        }
    }

    /// A finger leads the duck wherever it wants, also to where the cross is: there it may come down, and stay, and go on. Only a tap
    /// ends the game. With a mouse one presses there for nothing else.
    #[test]
    fn a_finger_that_leads_it_does_not_end_it() {
        let game = || {
            let mut e = Evening::new(Catch::new(), DESK);
            e.pet.means = Means::Touch;
            let on = e.at(0.0, 1.5);
            e.go(8.0, |_| Some(on));
            e
        };
        let (mut e, at) = (game(), |e: &Evening| e.at(CROSS.x, CROSS.y));
        let p = at(&e);
        e.pet.pointer(Pointer::Down(p));
        e.go(0.6, |_| None);
        e.pet.pointer(Pointer::Up(p));
        assert!(!e.go(4.0, |_| None), "it stayed there, and that ended the game");
        assert!(e.pet.pose().at.x > 1.5, "it does not come along: {}", e.pet.pose().at.x);
        e.pet.pointer(Pointer::Down(p));
        e.go(0.1, |_| None);
        e.pet.pointer(Pointer::Move(p - Vec2::X * 90.0));
        e.go(0.05, |_| None);
        e.pet.pointer(Pointer::Up(p - Vec2::X * 90.0));
        assert!(!e.go(4.0, |_| None), "it went on from there, and that ended the game");
        e.tap(CROSS.x, CROSS.y);
        assert!(e.go(3.5, |_| None), "a tap does not end it");
        assert_eq!(e.saved, 1);
    }

    /// The sign with what to do is held by whoever stands where there is room. That one stands still with it, far from the duck.
    #[test]
    fn whoever_holds_the_sign_stands_still() {
        for (best, x, off) in [(0, 0.0, None), (0, 1.9, None), (30, -1.9, None), (30, 1.5, Some(Vec2::Y * -700.0)), (30, -2.0, Some(Vec2::Y * -700.0)), (30, 0.0, Some(Vec2::Y * -700.0))] {
            let seen = Rc::new(RefCell::new(Vec::<(Vec3, f32, bool)>::new()));
            let all = seen.clone();
            watch(5, best, false, DESK, move |e, t| {
                // (Nobody moves; or everybody has left.)
                let on = e.at(x, 1.5);
                Some(if t > 9.0 { on + off.unwrap_or_default() } else { on })
            }, move |g, _| {
                if matches!(g.phase, Phase::Open | Phase::Play) && g.hud.signs() >= 1.0 {
                    let words = g.hud.written()[0];
                    all.borrow_mut().push((g.yard.holder(g.duck.x, 0.0).0, g.duck.x, words == "等你回来"));
                }
            });
            let all = seen.borrow();
            assert!(all.len() > 120 && all.iter().any(|a| a.2) == off.is_some(), "best {best}, at {x}: it was up for {} steps", all.len());
            for w in all.windows(2) {
                let step = w[0].0.distance(w[1].0);
                // (It may be put up again somewhere else.)
                assert!(step < 0.16 || step > 1.0, "best {best}, at {x}: it jumps by {step}");
                assert!((w[1].0.x - w[1].1).abs() > 1.1, "best {best}, at {x}: it is right beside the duck, at {} and {}", w[1].0.x, w[1].1);
            }
        }
    }

    /// They come out from behind the duck, and go back there: nobody appears or vanishes anywhere else. Also when something else is
    /// wanted of it, and when the cross ends it in the middle.
    #[test]
    fn the_chicks_come_from_behind_it_and_go_there() {
        for (seed, stop) in [(1, None), (2, Some(17.0)), (3, Some(36.5)), (4, Some(46.0))] {
            let was = Rc::new(RefCell::new(([false; 2], 0)));
            let all = was.clone();
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            e.pet.play(Box::new(Watched(Catch::by_itself(), move |g: &Catch, _: &Ctx| {
                let mut a = all.borrow_mut();
                for (i, at) in g.yard.seen(g.duck.x).into_iter().enumerate() {
                    if at.is_some() != a.0[i] {
                        a.1 += 1;
                        let far = (g.yard.places()[i].0.x - g.duck.x).abs();
                        assert!(far < 0.45, "game {seed}: chick {i} is {} at {far} from the duck, in {:?}", if at.is_some() { "there" } else { "gone" }, g.phase);
                    }
                    a.0[i] = at.is_some();
                }
            })), 0.0);
            e.go(stop.unwrap_or(99.0), |_| None);
            if stop.is_some() {
                e.tap(CROSS.x, CROSS.y);
                assert!(e.go(4.0, |_| None), "game {seed}: it goes on");
            }
            assert_eq!(*was.borrow(), ([false; 2], 4), "game {seed}");
        }
    }

    /// The last bite is the end of it: nothing is in the air then, nor in the wing of a chick.
    #[test]
    fn after_the_last_bite_nothing_is_in_the_air() {
        for seed in 1..6 {
            let seen = Rc::new(Cell::new(0));
            let all = seen.clone();
            watch(seed, 0, true, DESK, |_, _| None, move |g, _| {
                if g.phase == Phase::End {
                    all.set(all.get() + 1);
                    assert!(g.flying(0.0, g.game.beak().x).next().is_none() && g.yard.next().is_none() && g.game.drops.is_empty(), "game {seed}");
                }
            });
            assert!(seen.get() > 100);
        }
    }

    /// Ended by the cross it has no board: its count stays where it is, with the best beside it, until that has been read. Only then
    /// does the duck say something.
    #[test]
    fn ended_by_the_cross_its_count_can_be_read() {
        let seen = Rc::new(RefCell::new((0.0f32, 0.0f32)));
        let all = seen.clone();
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.pet.memory.catch_best = 60;
        e.pet.play(Box::new(Watched(Catch::by_itself(), move |g: &Catch, c: &Ctx| {
            if g.phase == Phase::Close {
                let (mut a, talks) = (all.borrow_mut(), c.bubble.words().is_some());
                let reads = g.hud.count == g.game.caught && g.hud.written()[2] == "最好 60";
                assert!(!(reads && talks && g.t > 0.15), "it talks into that, {} s after the end", g.t);
                a.0 += if reads { c.dt } else { 0.0 };
                a.1 += if talks && !reads { c.dt } else { 0.0 };
            }
        })), 0.0);
        e.go(25.0, |_| None);
        e.tap(CROSS.x, CROSS.y);
        assert!(e.go(4.0, |_| None));
        let (reads, talks) = *seen.borrow();
        assert!((0.75..1.1).contains(&reads) && talks > 0.8, "{reads} s to read, {talks} s of talk");
    }

    /// What is seen behind all of them, picture by picture, in a game that it plays by itself: the sign, and nothing else. On a canvas as
    /// large as the picture of the game.
    fn signs(seed: u64, mut look: impl FnMut(f32, &Canvas) + 'static) {
        let mut px = Canvas::default();
        watch(seed, 8, true, DESK, |_, _| None, move |g, _| {
            if g.phase == Phase::Play {
                let (r, u) = (g.room(), 100.0);
                px.clear(((r.left + r.right) * u).ceil() as usize, ((r.up + r.down) * u).ceil() as usize);
                g.behind(&mut px, &Cam::new(r.left * u, r.up * u, u, g.tilt()));
                look(g.game.t, &px);
            }
        });
    }
    /// Whoever holds up what it has to say steps aside when the duck comes running, sign and all: nothing of that touches the edge of
    /// the picture.
    #[test]
    fn whoever_steps_aside_keeps_the_sign_in_the_picture() {
        for seed in [12, 21, 22, 23] {
            signs(seed, move |t, px| {
                let cut = (0..px.h).filter(|y| px.px[y * px.w][3] > 0 || px.px[(y + 1) * px.w - 1][3] > 0).count();
                assert!(cut == 0, "game {seed}, {t:.2} s: {cut} pixels of the sign are at the edge of the picture");
            });
        }
    }
    /// The sign comes and goes little by little: there is not much of it in its first picture, nor in its last.
    #[test]
    fn the_sign_is_never_there_or_gone_at_once() {
        let turns = Rc::new(Cell::new(0));
        for seed in [1, 2, 3, 4, 5] {
            let (mut was, turns) = (0, turns.clone());
            signs(seed, move |t, px| {
                let now = px.px.iter().filter(|p| p[3] > 100).count();
                if (was == 0) != (now == 0) {
                    turns.set(turns.get() + 1);
                    assert!(was.max(now) < 500, "game {seed}, {t:.2} s: {was} pixels of it, and then {now}");
                }
                was = now;
            });
        }
        assert!(turns.get() >= 8, "it has come or gone only {} times", turns.get());
    }
    /// The picture is as large from the beginning as the game needs it: if something touched its edge, it would be drawn twice, and be much
    /// larger for the rest of the game.
    #[test]
    fn a_snack_at_the_very_top_is_in_the_picture() {
        // (In these games the first one that is thrown up is large, and turns over right at the top.)
        for seed in [2, 3, 5] {
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            let mut tall = None;
            while e.t < 3.0 {
                e.go(1.0 / 60.0, |_| None);
                if e.t > 2.1 {
                    let h = e.pet.frame().body.h;
                    assert_eq!(h, *tall.get_or_insert(h), "game {seed}, after {:.2} s", e.t);
                }
            }
        }
    }

    /// Never more than two things to read. What it says hangs at its head, wherever that is; or, when its beak is busy, it stands on the
    /// sign that a chick holds: long enough to be read, and nowhere behind the duck. (On a phone there is no such place.)
    #[test]
    fn what_it_says_is_at_its_head_or_on_the_sign() {
        let all = Rc::new(RefCell::new(Vec::<(u64, String, f32)>::new()));
        for seed in 1..18 {
            let (told, area) = (all.clone(), if seed < 14 { DESK } else { Area { w: 390.0, ..DESK } });
            watch(seed, [0, 8, 14][seed as usize % 3], seed % 2 == 0, area, sways, move |g, c| {
                let (talks, sign) = (c.bubble.words().is_some(), g.hud.written()[0]);
                let off = Vec2::new(g.voice() - g.duck.x, g.crown(c.pose) - CURL - c.pose.at.y);
                assert!(!talks || off.abs().cmplt(Vec2::new(0.2, 0.7)).all(), "game {seed}, {:.1} s: what it says hangs {off} from its head", g.game.t);
                if g.phase != Phase::Play || g.waits {
                    return;
                }
                let there = [!sign.is_empty(), !g.hud.written()[2].is_empty(), g.hud.count > 0, talks].iter().filter(|a| **a).count();
                assert!(there <= 2 || g.hud.signs() < 1.0, "game {seed}, {:.1} s: {there} things to read", g.game.t);
                if g.quip.is_some() && !sign.is_empty() {
                    // From the wing that has it the sign reaches to one side.
                    let (wing, side) = g.yard.holder(g.duck.x, 0.0);
                    let inward = if g.right == (side > 0.0) { 0.0 } else { g.hud.sign_wide(sign, c.unit) };
                    let far = (wing.x - g.duck.x) * side - inward;
                    assert!(far > 1.0, "game {seed}, {:.1} s: “{sign}” begins {far} from the middle of the duck", g.game.t);
                }
                if !sign.is_empty() && !sign.contains('到') && g.hud.signs() >= 1.0 {
                    let mut told = told.borrow_mut();
                    match told.last_mut().filter(|w| w.0 == seed && w.1 == sign) {
                        Some(w) => w.2 += c.dt,
                        None => told.push((seed, sign.to_string(), c.dt)),
                    }
                }
            });
        }
        let all = all.borrow();
        println!("{all:?}");
        assert!(all.len() > 13, "in thirteen games it has said only {all:?}");
        let short = all.iter().filter(|w| w.2 < 0.16 * w.1.chars().count() as f32).count();
        assert!(short * 8 < all.len(), "{short} of {} were gone before they could be read: {all:?}", all.len());
    }

    /// Whoever cannot wait runs off with it as soon as it is ready, as far as it goes. What it says at the beginning can be read all the same:
    /// it stands there for a second after its last letter.
    #[test]
    fn whoever_runs_off_at_once_can_read_its_first_words() {
        for seed in 0..12 {
            let mut e = Evening::of(seed, Catch::new(), DESK);
            let (mid, mut words, mut stood) = (e.at(0.0, 1.5), String::new(), 0.0);
            while e.t < 6.0 {
                e.go(1.0 / 60.0, |t| Some(mid + Vec2::X * if (t / 1.2) as u64 % 2 == seed % 2 { 250.0 } else { -250.0 }));
                if let Some(w) = e.pet.words() {
                    if words.is_empty() {
                        words = w.to_string();
                    }
                    stood += if w == words { 1.0 / 60.0 } else { 0.0 };
                }
            }
            // (A mark takes as long as three letters: see `Bubble::unread`.)
            let all: f32 = words.chars().map(|l| if "，。！？；：…～".contains(l) { 3.0 } else { 1.0 }).sum();
            let last = 0.35 + (all - 3.0) * (0.62 / all).min(0.045);
            println!("{seed}: {words} stands there for {stood:.2} s, its last letter comes after {last:.2}");
            assert!(!words.is_empty() && stood - last > 1.0, "{seed}: {words} is gone {:.2} s after its last letter", stood - last);
        }
    }

    /// At the right edge of the screen the cross is as whole as anywhere, and all of them are on the screen.
    #[test]
    fn at_the_edge_of_the_screen_the_cross_is_whole() {
        for w in [1600.0, 800.0, 390.0] {
            for right in [false, true] {
                let area = Area { w, ..DESK };
                let mut e = Evening::new(Catch::by_itself(), area);
                e.pet.means = Means::Touch;
                e.pet.spot = Vec2::new(if right { w - 100.0 } else { 100.0 }, area.h);
                e.pet.home = e.pet.spot;
                e.go(6.0, |_| None);
                let (at, u) = (e.pet.cross().unwrap(), e.pet.unit());
                assert!(at.x + 0.24 * u <= w + 0.5 && at.x > 0.5 * w, "{w} wide, right {right}: it is at {at}, with {u} pixels a unit");
            }
        }
    }

    /// The game is at the edge of the screen, or where another screen begins, and nobody catches what comes down there. In these two games something
    /// falls on the head of a chick over there, and hops off to the side: it comes to rest on this screen, and all of it is seen.
    #[test]
    fn what_is_missed_at_the_edge_of_the_screen_stays_on_it() {
        for seed in [1, 12] {
            let mut e = Evening::of(seed, Catch::new(), DESK);
            (e.pet.spot.x, e.pet.home.x) = (DESK.w, DESK.w);
            e.go(1.0, |_| None);
            let to = e.at(-2.4, 1.5);
            while !e.go(0.1, |_| Some(to)) && e.t < 40.0 {
                let f = e.pet.frame();
                let ends = [f.body, f.air].map(|c| (0..c.px.len()).filter(|i| c.px[*i][3] > 60).map(|i| f.x + (i % c.w) as i32 + 1).max().unwrap_or(0));
                assert!(ends.iter().all(|x| *x as f32 <= DESK.w + 1.0), "game {seed}, {:.1} s: something goes on to {ends:?}, and the screen ends at {}", e.t, DESK.w);
            }
        }
    }

    /// However narrow the screen is, nothing of the sign is beyond its edge.
    #[test]
    fn the_sign_is_whole_on_a_narrow_screen() {
        for w in [480.0, 570.0, 650.0, 700.0, 740.0, 760.0, 800.0, 900.0] {
            let mut e = Evening::new(Catch::new(), Area { w, ..DESK });
            (e.pet.spot.x, e.pet.home.x) = (0.66 * w, 0.66 * w);
            let mut read = 0;
            while e.t < 7.0 {
                e.go(0.1, |_| None);
                read += !e.pet.written()[0].is_empty() as usize;
                let f = e.pet.frame();
                let (x, wide) = (f.x, f.body.w);
                let off = f.body.px.iter().enumerate().filter(|(i, p)| p[3] > 200 && !(0..w as i32).contains(&(x + (i % wide) as i32))).count();
                assert!(off == 0, "on a screen {w} wide, after {:.1} s: {off} pixels are beside it", e.t);
            }
            assert!(read > 40, "on a screen {w} wide it is there in {read} pictures of 70");
        }
    }

    /// The game, and where the two chicks are in it: to the side of the duck, and before it. The last: do they celebrate?
    struct Seen(Catch, Rc<RefCell<Vec<(Phase, Vec2, bool)>>>);
    impl Act for Seen {
        fn name(&self) -> &'static str {
            "catch"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            let flow = self.0.step(c);
            let (phase, x) = (self.0.phase, self.0.duck.x);
            self.1.borrow_mut().extend(self.0.yard.places().map(|(at, joins)| (phase, Vec2::new(at.x - x, at.z), joins)));
            flow
        }
    }
    /// A game in which much falls beside it: so they run about a lot.
    fn busy_chicks(seed: u64) -> Vec<(Phase, Vec2, bool)> {
        let seen = Rc::new(RefCell::new(vec![]));
        let mut e = Evening::of(seed, Catch::by_itself(), DESK);
        e.pet.play(Box::new(Seen(Catch::new(), seen.clone())), 0.0);
        let mid = e.at(0.0, 1.5);
        e.go(70.0, |t| Some(mid + Vec2::X * 150.0 * (t * 0.7 + seed as f32).sin()));
        seen.take()
    }

    /// Paper flies when the old best is beaten, in the very moment; and once more with the board that tells of it. However much it
    /// catches after that, it is no party again.
    #[test]
    fn a_record_is_a_party_once() {
        struct Party(Catch, usize, Rc<RefCell<Vec<(bool, u32, usize)>>>);
        impl Act for Party {
            fn name(&self) -> &'static str {
                "catch"
            }
            fn step(&mut self, c: &mut Ctx) -> Flow {
                let flow = self.0.step(c);
                let now = self.0.bits.many(|k| matches!(k, Kind::Paper(_)));
                if now > self.1 {
                    self.2.borrow_mut().push((self.0.phase == Phase::Play, self.0.game.caught, now - self.1));
                }
                self.1 = now;
                flow
            }
        }
        for (best, first) in [(12, Some(13)), (900, None)] {
            let seen = Rc::new(RefCell::new(vec![]));
            let mut e = Evening::new(Catch::by_itself(), DESK);
            e.pet.memory.catch_best = best;
            e.pet.play(Box::new(Party(Catch::by_itself(), 0, seen.clone())), 0.0);
            assert!(e.go(70.0, |_| None));
            let (all, caught) = (seen.take(), e.pet.memory.catch_best);
            match first {
                Some(n) => assert!(all == [(true, n, 24), (false, caught, 24)] && caught > n + 10, "the best was {best}, it caught {caught}: {all:?}"),
                None => assert!(all.is_empty(), "the best was {best}: {all:?}"),
            }
        }
    }

    /// Dust that it kicks up when it runs and brakes lies on the ground, below everything: it must not lie on its feet.
    #[test]
    fn its_dust_does_not_lie_on_its_feet() {
        struct Dusty(Catch, Rc<Cell<bool>>);
        impl Act for Dusty {
            fn name(&self) -> &'static str {
                "catch"
            }
            fn step(&mut self, c: &mut Ctx) -> Flow {
                let flow = self.0.step(c);
                if self.0.phase == Phase::Play && !self.1.replace(true) {
                    let cam = Cam::new(150.0, 150.0, 60.0, self.tilt());
                    let mut paint = |bits: Bits| {
                        self.0.bits = bits;
                        let [mut over, mut under] = [0, 1].map(|_| Canvas::new(300, 200));
                        self.0.front(&mut over, &cam);
                        self.0.ground(&mut under, &Canvas::new(300, 200), &cam);
                        [over, under]
                    };
                    let (mut dust, bare) = (Bits::default(), paint(Bits::default()));
                    (0..9).for_each(|_| dust.add(Kind::Dust, Vec2::new(0.0, 0.3), Vec2::ZERO, c.rng));
                    let dusty = paint(dust);
                    assert!(dusty[0].px[..] == bare[0].px[..], "it lies on the duck");
                    assert!(dusty[1].px[..] != bare[1].px[..], "there is none");
                }
                flow
            }
        }
        let seen = Rc::default();
        let mut e = Evening::new(Catch::by_itself(), DESK);
        e.pet.play(Box::new(Dusty(Catch::by_itself(), Rc::clone(&seen))), 0.0);
        e.go(12.0, |_| None);
        assert!(seen.get());
    }

    /// In the end one of them is on either side of it. Whoever comes from elsewhere runs round it, not through its belly.
    #[test]
    fn the_chicks_run_round_the_duck() {
        for seed in 1..9 {
            let ways: Vec<Vec2> = busy_chicks(seed).iter().filter(|a| a.0 == Phase::End && a.2).map(|a| a.1).collect();
            assert!(ways.len() > 600);
            for at in &ways {
                assert!((*at / Vec2::new(0.95, 0.75)).length() > 0.9, "game {seed}: a chick is in the duck, at {at}");
            }
            let last = &ways[ways.len() - 2..];
            assert!((last[0].x + last[1].x).abs() < 0.05 && (last[0].x.abs() - 1.16).abs() < 0.05, "game {seed}: they stand at {last:?}");
        }
    }

    /// During the game they are before its wings, or behind them. In between one lies across a chick's face.
    #[test]
    fn no_wing_lies_on_a_chick() {
        let all: Vec<_> = (1..9).flat_map(busy_chicks).filter(|a| a.0 == Phase::Play).collect();
        let on = all.iter().filter(|a| (0.7..1.4).contains(&a.1.x.abs()) && (0.1..0.8).contains(&a.1.y)).count();
        assert!(on * 100 < all.len(), "for {on} of {} moments", all.len());
    }

    /// The window gets narrower and lower in the middle of the game, or is another one altogether: all of them are on it as soon
    /// as that. At the end it goes to where it would be standing now.
    #[test]
    fn the_stage_goes_along_with_the_screen() {
        let mut e = Evening::new(Catch::by_itself(), DESK);
        let home = e.pet.home;
        e.go(12.0, |_| None);
        for to in [Area { w: 1000.0, ..DESK }, Area { x: 300.0, w: 900.0, h: 600.0, ..DESK }, DESK] {
            // (Its home is where the program around it says.)
            e.pet.areas = vec![to];
            e.go(0.6, |_| None);
            let u = e.pet.unit();
            let (l, r) = (e.pet.spot.x - HALF * u - to.x, to.x + to.w - e.pet.spot.x - HALF * u);
            assert!(l > -1.0 && r > -1.0 && e.pet.spot.y <= to.y + to.h + 1.0, "{to:?}: {} of {u}", e.pet.spot);
        }
        e.pet.home = home + Vec2::X * 200.0;
        assert!(e.go(60.0, |_| None));
        for _ in 0..400 {
            e.t += 1.0 / 60.0;
            e.pet.tick(1.0 / 60.0, now(e.t));
        }
        assert!(e.pet.spot.distance(home + Vec2::X * 200.0) < 0.2 * e.pet.unit(), "it went to {} instead of {home} and 200", e.pet.spot);
    }

    /// Nobody has said that the menu is closed: a press will do.
    #[test]
    fn a_press_ends_the_waiting_too() {
        let mut e = Evening::new(Catch::new(), DESK);
        let on = e.at(0.3, 1.5);
        e.go(12.0, |_| Some(on));
        e.pet.menu();
        e.go(3.0, |_| Some(on));
        e.tap(0.3, 1.5);
        let went = e.t;
        assert!(e.go(60.0, |_| Some(on)));
        assert!((34.0..46.0).contains(&(e.t - went)), "it took {} s more", e.t - went);
    }

    /// Something else is chosen in the middle of it, in its menu or with a button of the page: what it has caught counts, and
    /// it counts once.
    #[test]
    fn however_it_ends_it_is_paid_for() {
        let after = |what: u32, menu: bool| {
            let mut e = Evening::new(Catch::by_itself(), DESK);
            e.pet.mood.set(40.0);
            e.go(25.0, |_| None);
            let n = e.pet.memory.catch_best;
            if menu {
                e.pet.menu();
                e.go(0.02, |_| None);
            }
            e.pet.command(what);
            if menu {
                e.pet.menu_closed();
            }
            for i in 0..240 {
                // Back from the time machine, if it was that.
                if i == 180 {
                    e.pet.command(id::NOW);
                }
                e.t += 1.0 / 60.0;
                e.pet.tick(1.0 / 60.0, now(e.t));
            }
            let m = &e.pet.memory;
            assert!(n >= 10 && m.catch_best >= n, "{what}: {n} caught, {} written down", m.catch_best);
            (e.pet.mood.level, (m.record, e.pet.mood.games.len()))
        };
        for what in [id::EAT, id::ROPE, id::HIDE, id::QUIT, id::BED, id::HOURS, id::EVENING, id::EVE] {
            let (menu, straight) = (after(what, true), after(what, false));
            assert_eq!((menu.1, straight.1), ((now(0.0).date(), 1), (now(0.0).date(), 1)), "{what}");
            assert!(menu.0 > 47.0 && (menu.0 - straight.0).abs() < 0.3, "{what}: {} from its menu, {} from elsewhere", menu.0, straight.0);
        }
    }

    /// Fire at the end of its way, paper snips, a bubble full of things: the outermost pixels stay empty.
    #[test]
    fn nothing_is_cut_off_in_a_whole_game() {
        for (w, seed) in [(1600.0, 7), (500.0, 8), (1600.0, 9)] {
            let mut e = Evening::new(Catch::by_itself(), Area { w, ..DESK });
            e.pet.settings.size = 0;
            e.pet.memory.catch_best = seed;
            while !e.go(0.13, |_| None) && e.t < 70.0 {
                let f = e.pet.frame();
                for c in [f.body, f.air] {
                    let edge = (0..c.w).flat_map(|x| [(x, 0), (x, c.h - 1)]).chain((0..c.h).flat_map(|y| [(0, y), (c.w - 1, y)]));
                    for (x, y) in edge {
                        assert!(c.px[y * c.w + x][3] == 0, "cut off at {x},{y} of {}x{}, {:.1} s after the start", c.w, c.h, e.t);
                    }
                }
            }
        }
    }

    /// The hand is at the rim of the game, or far beyond it: whoever stands there is seen whole. The picture has no soft edge any
    /// more behind which somebody could fade; and nobody is cut off by it, not even a wing, nor the paper that flies when the old
    /// best is beaten over there.
    #[test]
    fn nobody_is_cut_off_at_the_rim() {
        let mut records = 0;
        for (w, seed) in [(1600.0, 1), (1600.0, 2), (420.0, 3)] {
            for side in [-1.0, 1.0] {
                let mut e = Evening::of(seed, Catch::new(), Area { w, ..DESK });
                e.pet.memory.catch_best = 5;
                e.go(1.0, |_| None);
                let half = (w / e.pet.unit() * 0.5 - RIM).clamp(1.7, HALF);
                let to = e.at(side * 0.95 * half, 1.5);
                while !e.go(0.13, |_| Some(to)) && e.t < 34.0 {
                    let f = e.pet.frame();
                    let rim = if side > 0.0 { f.body.w - 1 } else { 0 };
                    let there = [f.body, f.air].map(|c| (0..c.h).filter(|y| c.px[y * c.w + rim][3] > 0).count());
                    assert!(there == [0; 2], "{w} wide, game {seed}, side {side}, {:.1} s: {there:?} pixels of somebody are cut off", e.t);
                }
                records += e.heard.iter().any(|q| q.sound == Sound::Fanfare) as u32;
            }
        }
        assert!(records >= 3, "the old best was beaten in {records} of 6 games");
    }

    /// Cut short at any moment it does not vanish at once, nor leave anything behind.
    #[test]
    fn it_packs_up_in_a_hurry() {
        for secs in [0.6, 1.5, 9.0, 16.4, 29.5, 37.0, 43.0, 44.0, 46.0] {
            let mut e = Evening::new(Catch::by_itself(), DESK);
            assert!(!e.go(secs, |_| None));
            let wide = e.pet.frame().body.w;
            e.pet.play(Box::new(crate::acts::idle::Idle::default()), 0.3);
            for i in 0..30 {
                e.t += 1.0 / 60.0;
                e.pet.tick(1.0 / 60.0, now(e.t));
                if e.pet.doing() != "idle" {
                    // (By itself it has begun something large.)
                    break;
                }
                let f = e.pet.frame();
                assert!(f.body.w < wide || i < 20, "{secs}: after {i} steps the stage is still there");
                assert!(f.body.w == wide || i > 14 || secs < 1.2, "{secs}: after {i} steps it is gone already");
                for c in [f.body, f.air] {
                    assert!((0..c.w).all(|x| c.px[x][3] == 0 && c.px[(c.h - 1) * c.w + x][3] == 0), "{secs}: cut off");
                    assert!((0..c.h).all(|y| c.px[y * c.w][3] == 0 && c.px[(y + 1) * c.w - 1][3] == 0), "{secs}: cut off");
                }
            }
        }
    }

    /// On no screen, at no size is a part of the stage out of sight.
    #[test]
    fn a_small_screen_makes_the_stage_smaller() {
        for (w, h, scale) in [(1366.0, 720.0, 1.0), (1280.0, 680.0, 1.25), (1024.0, 700.0, 1.25), (1920.0, 1160.0, 1.5)] {
            for size in 0..3 {
                let area = Area { x: 0.0, y: 0.0, w, h, scale };
                let mut e = Evening::new(Catch::by_itself(), area);
                e.pet.settings.size = size;
                e.pet.come_home();
                e.go(9.0, |_| None);
                let unit = e.pet.unit();
                let spot = e.pet.spot;
                let f = e.pet.frame();
                let (fw, fh) = (f.body.w as i32, f.body.h as i32);
                // As far as the game goes it is on the screen; only the room around that may go beyond it.
                let (wide, edge) = ((WING * unit) as i32 + 2, (LOW * unit) as i32 + 2);
                assert!(f.x + wide >= 0 && f.x + fw - wide <= w as i32, "{w}x{h}@{scale}, size {size}: {}..{} of {w}", f.x, f.x + fw);
                assert!(f.y + fh - edge <= h as i32, "{w}x{h}@{scale}, size {size}: its feet at {spot}");
                assert!(f.y + edge >= 0 || h / unit < 3.4, "{w}x{h}@{scale}, size {size}: the top is {} above the screen", -f.y);
            }
        }
    }
}
