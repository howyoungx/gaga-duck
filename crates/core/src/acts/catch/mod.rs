//! Good things fall from the sky, and it runs to and fro under the pointer to catch them in its beak.
//!
//! What falls, and what is caught, is decided in rules.rs; how the duck goes about it is in duck.rs. Here is what makes
//! it a game: the stage and its place on the screen, the hand, waiting for somebody who has gone away, and what it was
//! worth in the end.
use super::walk::Walk;
use super::{Act, Ctx, Flow, Room, Touch, BREATH, LOST};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::hud::{cloud, shout, Hud};
use crate::lines::Say;
use crate::look;
use crate::mood::Care;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::props::headband::Headband;
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, part, smooth};
use board::Board;
use chicks::{Around, Yard};
use duck::{Aim, Duck};
use glam::{Quat, Vec2, Vec3};
use rules::{Drop, Ev, Field, Game, How, Runner, What, FIRE, GUM, RUN};
use stage::{Bits, Kind};
use std::cell::Cell;
use treats::Treats;

mod board;
mod chicks;
mod duck;
pub mod rules;
mod stage;
pub(crate) mod treats;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// On its way to where there is room for the stage.
    Arrive,
    /// The cloth is spread; it looks up at the sky, and swallows.
    Open,
    Play,
    /// Full and happy: it sits down, and the board with the result comes.
    End,
    /// The cloth is folded, everybody goes home.
    Close,
}

/// The stage, from the spot under the duck's feet: half its width, and how high it is. (It goes `LOW` down.)
#[derive(Clone, Copy, PartialEq, Debug)]
struct Size {
    half: f32,
    top: f32,
}

/// Something it has just got, on its way into the beak: from where, how long ago; below 0 it still waits.
struct Bite {
    what: What,
    from: Vec2,
    turn: Quat,
    t: f32,
    /// This long it takes.
    len: f32,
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
    board: Option<Board>,
    treats: Treats,
    bites: Vec<Bite>,
    /// What sticks to the bubble: what, where from its middle (1: at its rim).
    stuck: Vec<(What, Vec2, Quat)>,
    /// So many in a row.
    row: u32,
    /// The hand, on the plane where things fall, and where it was seen last (duck units); how fast time goes; for how
    /// long it has been off the stage, and for how long of that above or below it; the menu is open.
    hand: f32,
    seen: Vec2,
    rate: f32,
    gone: f32,
    off: f32,
    waits: bool,
    menu: bool,
    /// They were in the menu, or elsewhere: three, two, one, and it goes on. Below zero it still takes a breath. The word that
    /// is to be seen, and since when; and for how long nobody has seen anything of the stage.
    count: Option<f32>,
    word: (&'static str, f32),
    lost: f32,
    /// How far their hand has moved on this stage (duck units), and for how long it has not.
    moved: f32,
    still: f32,
    /// The best before this game; what has been paid for it already, and what came of that.
    best: u32,
    paid: f32,
    got: f32,
    /// How near things fall, and how much larger they look for that.
    z: f32,
    near: f32,
    /// Seconds since it began to pour, and since the game was over or stopped: the clouds go on without it.
    fire: f32,
    dry: f32,
    /// Fire comes out of its beak: which way, how strong; to the right (1) or to the left (-1). And where the tips of its
    /// beak were in the last picture.
    torch: Option<(Vec2, f32)>,
    spits: f32,
    tip: Cell<Vec2>,
    /// It has sat down: since when.
    sat: f32,
    /// How far it has hopped on its way.
    hop: f32,
    /// How far the cloth is unrolled, 0 to 1; the same when it has to go in a hurry.
    open: f32,
    packs: Option<f32>,
    /// Worn on the day of a record.
    band: Headband,
    /// Its neck shoots out to what comes down a little beside its beak: so far. And so far it hangs beside its bubble.
    dart: duck::Bend,
    aside: f32,
    /// What it says hangs at the top of the stage while it runs about below: there. Seconds since it said that.
    banner: Option<f32>,
    said: f32,
}

/// The stage as it should be; a small screen makes it smaller.
const HALF: f32 = 4.2;
const TOP: f32 = 3.9;
const LOW: f32 = 0.5;
/// Around the cloth nothing is drawn but a soft edge.
const EDGE: f32 = 0.3;
/// To the sides there is room for a wing that reaches out over the cloth; only behind that does the picture fade, within
/// so much.
const WING: f32 = 0.52;
const SOFT: f32 = 0.13;
/// Above or below the stage for so long, or off it at all for so long: the game waits. (Who swings a mouse to and fro
/// gets past the sides again and again. Till then the edge counts.) For so long it waits; longer when nothing has fallen,
/// and longest while the menu is open.
const AWAY: [f32; 2] = [0.25, 1.5];
const PATIENCE: [f32; 3] = [8.0, 18.0, 32.0];
/// So much of the screen it asks for before it knows how much it gets: width and height.
const LEAST: Vec2 = Vec2::new(6.5, 4.0);
/// Three, two, one: so long is each of them to be seen.
const BEAT: f32 = 0.6;
/// How it is played stands on the ground until a hand has moved so far and something has been falling for so long, the first
/// time. Everybody else reads it when their hand has not moved for so long.
const LEARNT: [f32; 2] = [1.0, 1.7];
const STILL: f32 = 3.0;
/// After so long it says so.
const CALLS: f32 = 0.55;
/// What it says in the middle of a game is read in so long.
const READ: f32 = 1.8;
/// Clicks are kept from the desktop for so long when all is over.
const GUARD: f32 = 0.6;
/// How high the top of its head is, and the curl on it.
const HEAD: f32 = look::CURL[0].0.y;
const CURL: f32 = look::NODES[Node::Tuft as usize].0.y;

/// After it has sat down: the board falls into view; it burps; it says what it thinks of it. (As in the rope game, with a
/// burp in between.) So long after the board came everybody goes home.
const BOARD: f32 = 0.90;
const BURP: f32 = 1.30;
const WORDS: f32 = 1.75;
const STAYS: f32 = 6.0;

impl Catch {
    pub fn new() -> Self {
        let (beak, z) = Duck::reach();
        let field = Field { reach: Self::reach(HALF), top: TOP, beak, crown: HEAD };
        let mut hud = Hud::new(Vec2::ZERO, Vec2::ONE, 0);
        hud.checks = true;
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
            board: None,
            treats: Treats::new(),
            bites: Vec::new(),
            stuck: Vec::new(),
            row: 0,
            hand: 0.0,
            seen: Vec2::ZERO,
            rate: 1.0,
            gone: 0.0,
            off: 0.0,
            waits: false,
            menu: false,
            count: None,
            word: ("", BEAT),
            lost: 0.0,
            moved: 0.0,
            still: 0.0,
            best: 0,
            paid: 0.0,
            got: 0.0,
            z,
            near: grown(beak, z),
            fire: 0.0,
            dry: 0.0,
            torch: None,
            spits: 1.0,
            tip: Cell::new(Vec2::ZERO),
            sat: -1.0,
            hop: 0.0,
            open: 0.0,
            packs: None,
            band: Headband::default(),
            dart: duck::Bend::default(),
            aside: 0.0,
            banner: None,
            said: 0.0,
        }
    }
    /// Nobody has to be there: it gets nearly everything.
    pub fn by_itself() -> Self {
        Catch { auto: true, ..Catch::new() }
    }

    fn turn_to(&mut self, p: Phase) {
        (self.phase, self.t) = (p, 0.0);
    }
    /// While it runs its words hang at the top, over the place where it said them: there they can be read, and hide
    /// neither its beak nor what comes next. Otherwise they go with its head.
    fn tell(&mut self, c: &mut Ctx, s: Say) {
        c.tell(s);
        let letters = c.bubble.words().map_or(0, |w| w.chars().count()).min(12) as f32;
        let wide = (8.6 * letters + 17.0) * c.area.scale / c.unit;
        // What gathers on a gum bubble would grow right into them: they make room on the side where it will not go next.
        let aside = if matches!(s, Say::CatchGum) {
            (wide + 0.4) * if self.game.goal().is_some_and(|d| d.x > self.duck.x) { -1.0 } else { 1.0 }
        } else {
            0.0
        };
        // The count and the cross are to be seen as well.
        let count = if self.hud.written()[2].is_empty() { 1.4 } else { 2.6 };
        let at = within(self.duck.x + aside, count + wide - self.size.half, self.size.half - 0.55 - wide);
        (self.banner, self.said) = ((self.phase == Phase::Play && !self.waits).then_some(at), 0.0);
    }

    // ---- the stage and its place ----

    /// So far from the middle its beak gets on a cloth that wide: there all of it is on the cloth, but for a wing.
    fn reach(half: f32) -> f32 {
        let (beak, z) = Duck::reach();
        ((half - 1.0) / grown(beak, z)).max(0.7)
    }
    fn fit(c: &Ctx) -> Size {
        let (w, h) = (c.area.w / c.full(), c.area.h / c.full());
        Size { half: (w * 0.5 - 0.1).clamp(1.7, HALF), top: (h - LOW - 0.05).clamp(3.1, TOP) }
    }
    /// The nearest place where all of the stage is on the screen (desktop pixels).
    fn place(&self, c: &Ctx) -> Vec2 {
        let (a, u, s) = (c.area, c.full(), self.size);
        Vec2::new(within(c.spot.x, a.x + s.half * u, a.x + a.w - s.half * u), within(c.spot.y, a.y + s.top * u, a.y + a.h - LOW * u))
    }
    /// The cloth is unrolled from the middle to both sides, like a scroll: so far.
    fn spread(&mut self, k: f32) {
        self.hud.spread(k);
        self.open = self.hud.open;
    }
    /// It lies there, with the count and the cross on it.
    fn laid(&self) -> bool {
        self.open > 0.97
    }

    fn deal(&mut self, c: &mut Ctx) {
        let s = self.size;
        (self.hud.mid, self.hud.half) = (Vec2::new(0.0, (s.top - LOW) * 0.5), Vec2::new(s.half, (s.top + LOW) * 0.5));
        // What it bumps its head against is as thick as a snack.
        let field = Field { reach: Self::reach(s.half), top: s.top - 0.52, beak: Duck::reach().0, crown: HEAD + 0.08 };
        self.game = Game::new(c.rng.next(), field, self.nose.x);
        self.best = c.memory.catch_best;
        (self.paid, self.got, self.row) = (0.0, 0.0, 0);
        self.hud.best = self.best;
        (self.hud.note, self.hud.gold, self.hud.hangs) = (String::new(), false, false);
        self.hud.count(0);
    }

    // ---- the hand ----

    /// None: nobody knows. (A web page that the mouse has left puts it where no screen is.)
    fn pointer(&self, c: &Ctx) -> Option<Vec2> {
        let p = c.hand.pointer.filter(|p| p.abs().max_element() < 5e4)?;
        Some(Vec2::new((p.x - c.spot.x) / c.unit, (c.spot.y - p.y) / c.unit))
    }
    fn beside(&self, p: Vec2) -> bool {
        p.x.abs() >= self.size.half + EDGE
    }
    fn on(&self, p: Vec2) -> bool {
        !self.beside(p) && p.y < self.size.top + EDGE && p.y > -LOW - EDGE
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
                Touch::Away => {
                    self.stop(c);
                    (self.menu, self.count) = (true, None);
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
    /// Here they are again: on it goes, after a three, two, one, if anything has fallen yet. It is patient anew, but does not
    /// say again that it waits.
    fn back(&mut self) {
        (self.menu, self.gone) = (false, self.gone.min(CALLS));
        self.count = (self.phase == Phase::Play && self.waits && self.game.t > 0.1).then_some(-BREATH);
    }
    fn press(&mut self, c: &mut Ctx, p: Vec2) {
        if self.laid() && matches!(self.phase, Phase::Open | Phase::Play | Phase::End) && self.hud.closes(p) {
            c.sound(Sound::Pop, 0.9, 0.4);
            self.pay(c);
            self.leave(c);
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
            Phase::End if self.board.as_ref().is_some_and(|b| b.t > 0.25) => self.again(c),
            _ => {}
        }
    }
    fn wait(&mut self) {
        if !self.waits {
            (self.waits, self.gone) = (true, 0.0);
        }
    }
    fn go_on(&mut self, c: &mut Ctx) {
        if self.gone > CALLS {
            // It is no longer true that it waits.
            c.bubble.hush();
        }
        (self.waits, self.menu, self.gone, self.off, self.count) = (false, false, 0.0, 0.0, None);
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
            self.word = (word, 0.0);
        }
        self.count = (t < 3.0 * BEAT).then_some(t);
        self.count.is_some()
    }
    /// What stands on the ground: how it is played. Whoever has never caught anything reads it until they have moved it about;
    /// everybody else only when nothing moves.
    fn prompt(&self, c: &Ctx) -> Option<&'static str> {
        // (It counts, but for the hand, which is not back yet.)
        let counts = self.count.is_some() && self.gone < AWAY[0];
        // (Nor where the board has just said something else.)
        let on = self.phase == Phase::Play && !counts || self.phase == Phase::Open && self.laid() && self.board.is_none();
        let new = self.best == 0 && (self.moved < LEARNT[0] || self.game.t < LEARNT[1]);
        let words = if c.means == Means::Touch { "手指到哪，我跑到哪" } else { "鼠标到哪，我跑到哪" };
        (on && !self.auto && (new || self.still > STILL)).then_some(words)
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
        self.lift(false);
        self.yard.come(self.post());
        self.turn_to(Phase::Open);
        // The cloth lies there already.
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
            self.bits.sweep(0.0);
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
            self.yard.come(self.post());
        }
        if self.open < 1.0 {
            self.yard.push(self.open * self.size.half);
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
            // Who has never been on the stage has not swung past its edge either: it waits at once.
            let here = self.here(c);
            (self.rate, self.gone, self.off, self.waits) = (here as u8 as f32, 0.0, 0.0, !here);
            self.hand = self.nose.x;
        }
    }

    fn play(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let (at, here) = (self.pointer(c), self.here(c));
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
            // (Whoever slips past the edge for a moment does not have to wait for the three again.)
            if here || self.count.is_some_and(|t| t > 0.0) && self.gone < AWAY[0] {
                if self.counts(c) {
                    self.gone = if here { 0.0 } else { self.gone + dt };
                } else {
                    self.go_on(c);
                }
            } else {
                self.count = self.count.map(|t| t.min(-1e-3));
                self.gone += if self.lost > 0.0 { 0.0 } else { dt };
                if self.gone > PATIENCE[if self.menu || self.count.is_some() { 2 } else { (self.game.t < 1.5) as usize }] {
                    self.pay(c);
                    self.leave(c);
                    return;
                }
                if passed(self.gone, dt, CALLS) && self.game.t > 1.5 {
                    self.tell(c, Say::RopeWait);
                }
            }
        } else if here {
            (self.gone, self.off) = (0.0, 0.0);
        } else {
            self.gone += dt;
            // Beside the stage, or lost at full speed, a hand is back in no time; above and below nobody plays.
            if c.world.hush || !self.on(self.seen) && !self.beside(self.seen) {
                self.off += dt;
            }
            if self.off > AWAY[0] || self.gone > AWAY[1] {
                self.wait();
            }
        }
        self.said += dt;
        // Its first words go along with it until it runs in earnest. Later ones hang where things fall from: no longer than
        // it takes to read them.
        let enough = if self.banner.is_some() { self.said > READ } else { !self.waits && self.duck.x.abs() > 0.6 };
        if enough {
            c.bubble.hush();
        }
        self.rate = if self.waits { (self.rate - dt / 0.15).max(0.0) } else { (self.rate + dt / 0.35).min(1.0) };
        if self.auto {
            self.itself(dt);
        } else if let Some(p) = at.filter(|_| !self.waits) {
            self.hand = p.x.clamp(-self.size.half, self.size.half) / self.near;
        }
        // Under a bubble it hangs to one side: there has to be cloth under it there, too.
        let reach = self.game.field.reach;
        self.game.advance(dt * self.rate, self.hand.clamp(-reach - self.aside.min(0.0), reach - self.aside.max(0.0)));
        let (yard, t) = (&mut self.yard, self.game.t);
        self.game.drops.retain(|d| !d.past() || !yard.struck(c, d, t));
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
        if self.best >= 5 {
            let record = n > self.best;
            if record && !self.hud.gold {
                c.sound(Sound::Fanfare, 1.0, 0.5);
                self.yard.cheer(c);
            }
            self.hud.gold = record;
            self.hud.note = match self.best as i32 - n as i32 {
                k @ 1..=3 => format!("还差 {k} 个"),
                0 => "平了！".into(),
                k if k < 0 => "新纪录！".into(),
                _ => String::new(),
            };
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
        self.bites.push(Bite { what: d.what, from: d.at, turn: chicks::turn(d, self.game.t), t: 0.0, len: 0.07 });
    }

    /// The bubble is gone; what stuck to it falls into the beak, one after the other.
    fn burst(&mut self, c: &mut Ctx) {
        let (mid, r) = (self.game.beak() + Vec2::Y * 0.5, 0.56);
        self.duck.burst();
        c.cues.push(Cue { pan: duck::pan(mid.x), ..Cue::new(Sound::Pop, 0.8, 0.9) });
        for _ in 0..16 {
            let to = Vec2::from_angle(c.rng.range(0.0, std::f32::consts::TAU));
            self.bits.add(Kind::Goo, mid + to * r * 0.9, to * c.rng.range(0.8, 2.2) + Vec2::Y * 0.6, c.rng);
        }
        for (k, (what, off, turn)) in std::mem::take(&mut self.stuck).into_iter().enumerate() {
            self.bites.push(Bite { what, from: mid + off * r, turn, t: -0.10 * k as f32, len: 0.30 });
        }
    }

    /// So far to each side there is a stage now. (Those who roll it up walk before the rolls, or behind them.)
    fn wide(&self) -> f32 {
        if self.packs.is_some() { self.open * self.size.half } else { f32::MAX }
    }

    /// Where the chicks stand while they look on.
    fn post(&self) -> f32 {
        (self.size.half - 0.5).max(1.2)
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
        let record = n > self.best && n >= 10;
        if now(BOARD) {
            let below = if record { "新纪录！".into() } else { format!("最好 {}", n.max(self.best)) };
            (self.board, self.hud.hangs) = (Some(Board::new(n, below, record)), true);
            if record {
                c.sound(Sound::Fanfare, 1.0, 0.8);
                self.bits.confetti(24, c.rng);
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
        // On a low stage there is no room for words between its head and the board.
        if now(WORDS) && Board::foot(self.size.top, record) > CURL + 50.0 * c.area.scale / c.unit {
            self.tell(c, match n {
                _ if record => Say::CatchRecord,
                0..=14 => Say::CatchFew,
                15..=29 => Say::CatchSome,
                _ => Say::CatchMany,
            });
        }
        if self.sat > BOARD + STAYS {
            self.leave(c);
        }
    }

    /// Everybody goes home, whatever is going on just now.
    fn leave(&mut self, c: &mut Ctx) {
        self.turn_to(Phase::Close);
        if self.game.bubble().is_some() {
            self.burst(c);
        }
        if self.banner.is_some() {
            // Soon there is no top of the stage any more where it could hang.
            c.bubble.hush();
        }
        self.lift(false);
        self.yard.go();
        self.bites.clear();
        self.stuck.clear();
    }
    /// The board goes up again; nobody waits for that.
    fn lift(&mut self, hurry: bool) {
        if let Some(b) = &mut self.board {
            b.lift(hurry);
        }
    }
    fn close(&mut self, c: &mut Ctx) -> Flow {
        self.nose.go(0.0, RUN * 0.75, 8.0, c.dt);
        self.spread(1.0 - part(FOLD[0], FOLD[1], self.t));
        if self.t < FOLD[1] {
            self.yard.push(self.open * self.size.half);
        }
        let home = self.duck.x.abs() < 0.02 && self.nose.v.abs() < 0.1;
        if self.t < FOLD[1] + GUARD || !home && self.t < 3.0 {
            return Flow::Stay;
        }
        let home = *c.home + self.from * c.area.w;
        // (On a page the ground goes back to its place only now, and takes its home along.)
        if home.distance(c.spot) > 0.3 * c.unit && c.on_screen(home) { Flow::Then(Box::new(Walk::home(self.from))) } else { Flow::Done }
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
                let prey = self.game.first().filter(|_| on && !self.waits).map(|(d, eta)| (d.at, eta.max(0.0)));
                // What fell off the bubble comes next.
                let prey = self.bites.iter().filter(|b| b.len > 0.1).map(|b| (b.from, (b.len - b.t).max(0.0))).min_by(|a, b| a.1.total_cmp(&b.1)).or(prey);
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
                // It jumps for joy, and lands on the end of the cloth.
                let u = part(0.10, SPREAD[0], self.t);
                let lift = 0.45 * 4.0 * u * (1.0 - u);
                let sky = Vec2::new(0.35, self.size.top);
                let prey = (self.t > 0.95).then_some((sky, 9.0));
                Aim { lift, beak: base.beak + Vec2::Y * lift, prey, ..base }
            }
            Phase::Close => {
                // From wherever it was in the air when the game stood still.
                let lift = (self.game.lift() - 0.5 * rules::G * self.t * self.t).max(0.0);
                Aim { lift, beak: base.beak + Vec2::Y * lift, ..base }
            }
        }
    }
    /// What falls, and the clouds it falls from: 1 while the game is on; when it is stopped they shrink away.
    fn sky(&self) -> f32 {
        match self.phase {
            Phase::Play => 1.0,
            Phase::Close if !self.game.over() => part(0.15, 0.0, self.t),
            _ => 0.0,
        }
    }

    /// What goes on besides: chicks, crumbs, fire, the count, the board.
    fn around(&mut self, c: &mut Ctx) {
        let dt = c.dt;
        let see = match self.phase {
            Phase::Play => self.game.first().map_or(self.game.beak(), |(d, _)| d.at),
            _ => Vec2::new(self.duck.x, look::EYE[1]),
        };
        self.yard.step(c, &mut self.bits, &Around { see, duck: self.duck.x, half: self.size.half });
        for b in &mut self.bites {
            b.t += dt * self.rate;
        }
        let beak = self.game.beak();
        while let Some(i) = self.bites.iter().position(|b| b.t >= b.len) {
            let b = self.bites.remove(i);
            if b.len > 0.1 {
                self.duck.bite(c, &mut self.bits, beak, chicks::crumb(b.what));
            }
        }
        self.flames(c);
        self.bits.step(dt * if self.phase == Phase::Play { self.rate.max(0.15) } else { 1.0 });
        if self.phase == Phase::Close {
            self.bits.sweep(self.open * self.size.half);
        }
        (self.hud.hint, self.hud.calls) = (self.prompt(c), self.count.is_some());
        self.hud.touch(c.letters, c.unit);
        self.hud.step(dt);
        self.word.1 += dt;
        self.board.take_if(|b| !b.step(dt));
        // On a narrow stage the board hangs where the count is.
        let narrow = self.size.half < 2.6;
        glide(&mut self.hud.tally, if narrow && self.board.is_some() { 0.0 } else { 1.0 }, 0.04, dt);
    }

    /// Fire out of its beak, and at last some smoke.
    fn flames(&mut self, c: &mut Ctx) {
        self.fire = if self.game.rain() { self.fire + c.dt } else { 0.0 };
        self.torch = None;
        let hot = self.game.hot();
        if self.phase != Phase::Play || hot > FIRE[1] + 0.9 || self.rate < 0.5 {
            return;
        }
        let (p, tip) = (&*c.pose, self.tip.get());
        // Towards us it could not be seen: it always spits to one side, to the other as soon as its beak points there.
        let side = (p.yaw + p.head.y).sin();
        if side.abs() > 0.15 || hot <= c.dt {
            self.spits = side.signum();
        }
        let to = Vec2::new(self.spits * side.abs().max(0.5), 0.10 + 0.55 * (p.head.x + p.lean.x)).normalize();
        let every = |hz: f32| (hot * hz).floor() > ((hot - c.dt).max(0.0) * hz).floor();
        if (FIRE[0]..FIRE[1]).contains(&hot) {
            // (Less of it is seen while it turns from one side to the other.)
            let seen = 0.45 + 0.55 * smooth(0.05, 0.45, side.abs());
            let power = smooth(FIRE[0], FIRE[0] + 0.15, hot) * smooth(FIRE[1], FIRE[1] - 0.3, hot) * smooth(0.12, 0.45, p.beak) * seen;
            self.torch = Some((to, power));
            if every(20.0) && power > 0.3 {
                // (They are as fast as the duck to begin with, or it would run into them.)
                let v = to * c.rng.range(2.6, 4.2) + Vec2::new(self.nose.v * 1.2, c.rng.range(0.0, 1.4));
                self.bits.add(Kind::Spark, tip + to * c.rng.range(0.6, 1.0), v, c.rng);
            }
            if every(3.0) {
                c.cues.push(Cue { pan: duck::pan(tip.x), ..Cue::new(Sound::Puff, 0.60, 0.55) });
            }
        } else if hot >= FIRE[1] && every(4.5) {
            self.bits.add(Kind::Smoke, tip + to * 0.10, to * 0.7 + Vec2::new(self.nose.v * 0.6, 0.6), c.rng);
        }
    }
}

/// When the cloth is spread, after the jump; and when the game begins.
const SPREAD: [f32; 2] = [0.40, 1.05];
const READY: f32 = 1.85;
/// In the end it is rolled up again; and how long that takes in a hurry.
const FOLD: [f32; 2] = [0.10, 0.60];
const HURRY: f32 = 0.30;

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
        if self.phase == Phase::Play && self.waits && self.rate <= 0.0 && self.count.is_none() { 30.0 } else { 60.0 }
    }
    fn room(&self) -> Room {
        if self.phase == Phase::Arrive {
            return Room { up: 3.0, ..Room::default() };
        }
        let s = self.size;
        let side = s.half + WING + SOFT;
        Room { left: side, right: side, up: s.top + EDGE, down: LOW + EDGE }
    }
    fn stage(&self) -> Option<Vec2> {
        let s = self.size;
        Some(if self.phase == Phase::Arrive { LEAST } else { Vec2::new(2.0 * s.half + 0.2, s.top + LOW + 0.05) })
    }
    fn written(&self) -> [&str; 3] {
        self.hud.written()
    }
    fn news(&mut self, words: &str) -> bool {
        // (Not when all is just being rolled up, nor when its board tells what has come of it.)
        matches!(self.phase, Phase::Open | Phase::Play) && self.hud.tell(words)
    }
    /// Something else is wanted of it: the cloth is rolled up in no time, with all that is on it.
    fn pack(&mut self, dt: f32) -> bool {
        if self.packs.is_none() {
            self.torch = None;
            self.lift(true);
            self.turn_to(Phase::Close);
        }
        self.board.take_if(|b| !b.step(dt));
        self.t += dt;
        let k = self.packs.unwrap_or(self.open) - dt / HURRY;
        self.packs = Some(k);
        self.spread(k);
        self.band.step(dt, false, &Pose::default());
        self.bits.sweep(self.open * self.size.half);
        k > 0.0
    }
    /// All of the stage is ours: nobody is to pinch it now by mistake, or click on what lies below.
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.phase != Phase::Arrive && at.x.abs() <= self.size.half && at.y <= self.size.top && at.y >= -LOW
    }
    fn movable(&self) -> bool {
        self.phase == Phase::Arrive
    }
    /// On the desktop it throws the usual shadow; on the cloth there is one that belongs to it.
    fn casts(&self) -> bool {
        self.open <= 0.0
    }
    fn crown(&self, p: &Pose) -> f32 {
        // (While it waits it hops now and then, and its head shoots up further than its feet.)
        if self.banner.is_some() { self.size.top - 0.72 } else { CURL + p.at.y + 0.9 * p.hips.y + 0.14 * self.calm }
    }
    fn voice(&self) -> f32 {
        self.banner.unwrap_or(self.duck.x)
    }

    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.begun {
            (self.begun, self.from) = (true, (c.spot - *c.home) / c.area.w);
        }
        self.t += c.dt;
        self.all += c.dt;
        self.dry = if self.phase == Phase::Play { 0.0 } else { self.dry + c.dt };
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
                // It grows out of its cloud.
                let size = (0.3 + 0.7 * smooth(0.0, 0.22, t - d.born)) * sky;
                chicks::draw(rig, cam, &self.treats, d.what, d.at.extend(self.z), chicks::turn(d, t), size, 0.0);
            }
        }
        if let Some((mid, r)) = self.game.bubble() {
            for (what, off, turn) in &self.stuck {
                chicks::draw(rig, cam, &self.treats, *what, (mid + *off * r).extend(self.z - 0.1), *turn, 0.9, 0.0);
            }
        }
        // Between the tips of its beak, and gone.
        let beak = Vec3::from(rig.hook(Hook::Beak).translation);
        self.tip.set(beak.truncate());
        for b in &self.bites {
            let k = (b.t / b.len).clamp(0.0, 1.0);
            let at = b.from.extend(self.z).lerp(beak - Vec3::Z * 0.10, k * k) + Vec3::Y * if b.len > 0.1 { 0.35 * bump(k) } else { 0.0 };
            chicks::draw(rig, cam, &self.treats, b.what, at, b.turn, 1.0 - 0.45 * k * k, 0.0);
        }
        self.yard.draw(rig, cam, &self.treats, self.wide());
        self.band.draw(rig, cam);
    }

    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        // Not a hole anywhere on the stage, not even before the cloth lies there or after it has gone.
        let s = self.size;
        let (a, b) = (Vec2::new(cam.x - s.half * cam.unit, cam.y - s.top * cam.unit), Vec2::new(cam.x + s.half * cam.unit, cam.y + LOW * cam.unit));
        let (x0, x1) = ((a.x.max(1.0) as usize).min(c.w), (b.x.max(0.0) as usize).min(c.w.saturating_sub(1)));
        for y in (a.y.max(1.0) as usize)..(b.y.max(0.0) as usize).min(c.h.saturating_sub(1)) {
            c.px[y * c.w + x0..y * c.w + x1.max(x0)].fill([0, 0, 0, 1]);
        }
        if self.hud.shown > 0.0 {
            self.hud.behind(c, cam);
            self.hud.roll(c, cam);
        }
        if !self.casts() && self.packs.is_none() {
            stage::shade(c, cam, self.duck.x, 0.05, 0.72, self.duck.up, 0.34);
        }
        let k = self.hud.shown;
        for (x, z, half, up) in self.yard.shades(self.wide()) {
            stage::shade(c, cam, x, z, half, up, 0.30 * k);
        }
        if self.phase == Phase::Play {
            // Where things will come down.
            for d in &self.game.drops {
                let near = part(d.born, d.due, self.game.t);
                stage::shade(c, cam, d.x, self.z, 0.12 + 0.12 * near, 0.0, 0.06 + 0.22 * near * near);
            }
        }
        self.bits.draw(c, cam, false);
    }

    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.phase == Phase::Arrive {
            return;
        }
        let (u, g, sky) = (cam.unit, &self.game, self.sky());
        let y = g.field.top + 0.04;
        // It pours out of a whole bank of clouds. Its last pieces are caught while that is still shrinking.
        if g.rain() {
            let left = smooth(rules::LEN + 0.5, rules::LEN - 0.4, g.t + self.dry) * if self.phase == Phase::Close { part(0.15, 0.0, self.t) } else { 1.0 };
            let n = (g.field.reach * 2.0 / 0.58).ceil() as i32;
            for i in 0..=n {
                let k = i as f32 / n as f32 * 2.0 - 1.0;
                let late = 0.05 * i as f32;
                let grow = back_out((self.fire - late) / 0.3) * left;
                let at = Vec3::new(k * (g.field.reach + 0.25), y - 0.08 + 0.04 * (i as f32 * 2.3 + self.all * 1.3).sin(), self.z);
                cloud(c, cam.at(at), 0.56 * u * grow, i as f32, 0.97);
            }
        }
        if sky > 0.0 {
            for d in g.clouds(CLOUD[0]).chain(&g.drops) {
                let t = g.t - d.born + CLOUD[0];
                if t < CLOUD[1] {
                    let grow = back_out(t / 0.16) * smooth(CLOUD[1], CLOUD[1] - 0.22, t) * sky;
                    let big = 0.46 + 0.06 * bump((t - CLOUD[0]) / 0.2);
                    cloud(c, cam.at(Vec3::new(d.x, y, self.z)), big * u * grow, d.id as f32, 0.97);
                }
            }
        }
        if let Some((mid, r)) = self.game.bubble().filter(|_| self.phase == Phase::Play) {
            treats::bubble(c, cam.at(mid.extend(self.z)), r * u * self.near, self.all);
        }
        if self.laid() {
            self.hud.front(c, cam);
        }
        if let Some((to, power)) = self.torch {
            // It comes from inside, not from the tips.
            stage::fire(c, cam, self.tip.get() - to * 0.08, to, Vec2::new(self.nose.v * -0.07, 0.0), power, self.all);
        }
        self.bits.draw(c, cam, true);
        if let Some(b) = &self.board {
            b.draw(c, cam, [self.size.top, LOW, self.size.half * self.open], self.hud.shown);
        }
        shout(c, cam.at(Vec3::new(0.0, self.size.top - 1.05, 0.0)), 0.8 * u, self.word.1, BEAT, self.hud.shown, self.word.0);
        stage::edge(c, cam, self.size.half + WING, self.size.top, LOW);
    }
}

/// How much bigger than on the line of its feet something is seen that is so high up and so near to us; and by as much
/// further from the middle.
fn grown(high: f32, z: f32) -> f32 {
    Cam::new(0.0, 0.0, 1.0, TILT).see(Vec3::new(1.0, high, z))[0]
}

/// A cloud shows so long before it lets go; and so long in all.
const CLOUD: [f32; 2] = [0.28, 0.72];

#[cfg(test)]
mod tests {
    use super::*;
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
                self.t += 1.0 / 60.0;
                if let Some(p) = hand(self.t) {
                    self.pet.pointer(Pointer::Move(p));
                }
                self.pet.tick(1.0 / 60.0, now(self.t));
                self.heard.extend(self.pet.cues());
                self.saved += self.pet.asks().iter().filter(|a| matches!(a, Ask::Save)).count() as u32;
            }
            self.pet.doing() != "catch"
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
    const CROSS: Vec2 = Vec2::new(HALF - 0.40, TOP - 0.40);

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
        for (off, free) in [(low, AWAY[0]), (high, AWAY[0]), (left, AWAY[1]), (right, AWAY[1]), (NOWHERE, AWAY[1])] {
            let cost = long(5.0, off) - still;
            assert!((cost - 5.0 + free).abs() < 0.4, "5 s at {off} cost {cost} s");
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

    /// Who swings the mouse hard gets past the sides again and again: that is as good as at the edge.
    #[test]
    fn past_the_sides_the_edge_counts() {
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

    /// With the last bite the game is over, and it has stopped raining: the clouds go on getting smaller until they are gone, none
    /// vanishes from one picture to the next.
    #[test]
    fn the_clouds_shrink_away_after_the_last_bite() {
        let mut full = 0;
        for seed in [1, 7] {
            let mut e = Evening::of(seed, Catch::by_itself(), DESK);
            // White pixels in the middle of the sky, where they float.
            let clouds = |e: &mut Evening| {
                let (u, at) = (e.pet.unit(), e.pet.spot);
                let f = e.pet.frame();
                let rows = ((at.y - (TOP - 0.17) * u) as i32 - f.y) as usize..((at.y - (TOP - 0.85) * u) as i32 - f.y) as usize;
                let from = ((at.x - 1.9 * u) as i32 - f.x) as usize;
                let white = |p: &&[u8; 4]| p[0] > 214 && p[2] > 247;
                rows.map(|y| f.body.px[y * f.body.w + from..][..(3.8 * u) as usize].iter().filter(white).count()).sum::<usize>()
            };
            let mut last = 0;
            while e.saved == 0 {
                last = if e.t > 40.0 { clouds(&mut e) } else { 0 };
                full = full.max(last);
                assert!(!e.go(0.01, |_| None), "it never ends");
            }
            assert!(last > full / 3, "seed {seed}: with the last bite they are gone anyway, {last} of {full} pixels");
            for _ in 0..60 {
                let now = clouds(&mut e);
                assert!(last < now + full / 10, "seed {seed}: {last} pixels of the clouds, and in the next picture {now}; at most there were {full}");
                last = now;
                assert!(!e.go(0.01, |_| None));
            }
            assert!(last < full / 100, "seed {seed}: a second later there are still clouds, {last} pixels");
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
        // The first time the cloth is still being spread.
        let menus = [1.2, 12.0, 10.0];
        for secs in menus {
            e.go(secs, hand);
            e.pet.menu();
            assert!(!e.go(15.0, hand), "the menu ended the game");
            e.pet.menu_closed();
        }
        assert!(e.go(60.0, hand));
        let played = e.t - 15.0 * menus.len() as f32;
        assert!((44.0..56.0).contains(&played), "it took {played} s besides the menus");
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
            e.pet.command(crate::menu::id::CATCH);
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
        assert!(e.go(4.0, |_| Some(on)), "the cloth still lies there");
        assert_eq!((e.pet.memory.catch_best, e.pet.mood.games.len()), (best, 1));
    }

    /// Who has never played it reads on the ground how it is done: before anything falls, and until it runs after the hand.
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
        assert!(from.unwrap() < 1.6 && (3.6..6.0).contains(&to.unwrap()), "from {from:?} to {to:?}");
        assert_eq!(told(0, Means::Touch, sways).0, "手指到哪，我跑到哪");
        // Nobody has moved a thing: there it stays.
        assert!(told(0, Means::Page, |_| None).2.unwrap() > 8.9);
        // They know how.
        assert_eq!(told(23, Means::Desk, sways).1, None);
        let still = told(23, Means::Desk, |_| Some(0.5));
        assert!((4.0..6.0).contains(&still.1.unwrap()) && still.2.unwrap() > 8.9, "{still:?}");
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

    /// Dust that it kicks up when it runs and brakes is painted behind it, for it must not lie on its feet.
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
                        self.0.behind(&mut under, &cam);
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

    /// The window gets narrower and lower in the middle of the game, or is another one altogether: the stage is on it as soon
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
            assert!(l > -1.0 && r > -1.0 && e.pet.spot.y <= to.y + to.h - LOW * u + 1.0, "{to:?}: {} of {u}", e.pet.spot);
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
        use crate::menu::id;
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

    /// Fire at the edge of the stage, paper snips, a bubble full of things: the outermost pixels stay empty.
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

    /// The hand is at the rim, or far beyond it: whoever stands there is on the cloth and seen whole. Only a wing reaches out
    /// over it, and even that does not fade away.
    #[test]
    fn nobody_fades_away_at_the_rim() {
        for (w, seed) in [(1600.0, 1), (1600.0, 2), (420.0, 3)] {
            for side in [-1.0, 1.0] {
                let mut e = Evening::of(seed, Catch::new(), Area { w, ..DESK });
                e.go(1.0, |_| None);
                let half = (w / e.pet.unit() * 0.5 - 0.1).clamp(1.7, HALF);
                let to = e.at(side * 0.95 * half, 1.5);
                while !e.go(0.13, |_| Some(to)) && e.t < 34.0 {
                    let (u, spot) = (e.pet.unit(), e.pet.spot);
                    let f = e.pet.frame();
                    // Where the picture begins to fade: from the height of its cheeks down to the ground nobody is there.
                    let rim = f.body.w as f32 * 0.5 + side * (f.body.w as f32 * 0.5 - SOFT * u);
                    let rows = (spot.y - f.y as f32 - 1.3 * u) as usize..(spot.y - f.y as f32) as usize;
                    let there = rows.filter(|y| f.body.px[y * f.body.w + rim as usize][3] > 200).count();
                    assert!(there < 4, "{w} wide, game {seed}, side {side}, {:.1} s: {there} pixels of somebody are fading", e.t);
                }
            }
        }
    }

    /// Cut short at any moment it does not vanish at once, nor leave anything behind.
    #[test]
    fn it_packs_up_in_a_hurry() {
        for secs in [0.6, 1.5, 9.0, 16.4, 29.5, 37.0, 46.0] {
            let mut e = Evening::new(Catch::by_itself(), DESK);
            assert!(!e.go(secs, |_| None));
            let wide = e.pet.frame().body.w;
            e.pet.play(Box::new(crate::acts::idle::Idle::default()), 0.3);
            for i in 0..30 {
                e.t += 1.0 / 60.0;
                e.pet.tick(1.0 / 60.0, now(e.t));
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
                // The cloth ends inside the screen; only what is round it may go beyond that.
                let (wide, edge) = (((WING + SOFT) * unit) as i32 + 2, (EDGE * unit) as i32 + 2);
                assert!(f.x + wide >= 0 && f.x + fw - wide <= w as i32, "{w}x{h}@{scale}, size {size}: {}..{} of {w}", f.x, f.x + fw);
                assert!(f.y + fh - edge <= h as i32, "{w}x{h}@{scale}, size {size}: its feet at {spot}");
                assert!(f.y + edge >= 0 || h / unit < 3.4, "{w}x{h}@{scale}, size {size}: the top is {} above the screen", -f.y);
            }
        }
    }
}
