//! Skipping: a game for two, or just for itself.
//!
//! rules.rs knows when the rope comes and what counts, people.rs what people do about it. duck.rs and chicks.rs know how
//! the three of them move, stage.rs what flies about around them, beat.rs what is heard and when, ends.rs how a round
//! ends, alone.rs how the duck practises when nobody looks. Here is the order of things.
//!
//! There is no stage, only the desktop. The chicks come out from behind the duck, and at the end they slip back there and
//! are gone. The count jumps out of its head (see hud.rs).
use super::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::hud::{catches, round, strip_catches, Hud, Raised};
use crate::lines::Say;
use crate::mood::Care;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes, ACHOO, SNEEZE};
use crate::props::headband::Headband;
use crate::props::rope::{self, swing, Line, Look, Loose, Swing};
use crate::rig::{Cam, Region, Rig, TILT};
use crate::synth::Sound;
use crate::util::{back_out, glide, lerp, part};
use beat::{cue, fast, read, strike, tone, Beat, Note};
use chicks::{side, Lids, POST};
use duck::{Body, Moment, TRICKS};
use ends::{End, UP};
use glam::{Vec2, Vec3};
use people::People;
use rules::{Ev, How, Rules, St, FULL, REST, WAVES};
use stage::{arc, ring, smooth, Stage, H, HALF, MID, REACH, ROOM};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};

mod alone;
mod around;
mod beat;
#[cfg(test)]
mod check;
mod chicks;
mod duck;
mod ends;
mod people;
mod rules;
mod stage;

/// How the two of them swing it.
const SWING: Swing = Swing { high: 1.21 * H, deep: 0.52 * H, ahead: 0.35 };
/// How far the camera looks down onto them.
const DOWN: f32 = 0.21;
/// The chicks need so long to come out and bring the rope; and to take a bow and be gone, until the duck has looked for them.
const ENTER: f32 = 1.10;
const LEAVE: f32 = 2.45;
/// So high the count hangs while the rope goes round: over the rope. The larger it is, the higher.
const HANGS: f32 = 2.86;
const LARGE: f32 = 0.12;
/// So much room there has to be over the line of its feet: up there are the count, the board with the result, and the duck when
/// it is thrown into the air.
const TALL: f32 = 3.90;
/// Ended by the cross, a round has no board: so long its count stays before it goes, and only then the duck says something.
const SUMS: f32 = 0.95;
/// How far the sign leans on the shoulder of the chick that brings it (radians); and behind its back, where it is small enough not to be
/// seen. That small it is as well when it goes behind the duck in a hurry.
const CARRIED: f32 = -0.95;
const HIDDEN: f32 = -0.35;
const TUCKED: f32 = 0.55;
/// While the duck stands there the rope goes no further than this: it lies against its ankles, over its toes.
const ANKLES: f32 = TAU - 0.33;
/// After a stumble it lies on the ground for so long. Then they take it up again, within so much time.
const SLACK: f32 = 0.50;
const TAKEN: f32 = 0.38;
/// In the end it is reeled in within so much time.
const REELS: f32 = 0.43;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Scene {
    New,
    /// Too sad to play. It wants to be asked nicely.
    No,
    /// Waddles to a place where all of them are on the screen.
    Walk,
    /// The chicks bring the rope.
    Enter,
    Play,
    End(End),
    /// The chicks take a bow, and off they go.
    Leave,
    /// Waddles back to where it was.
    Home,
    /// By itself.
    Alone,
    /// Something else has taken its place: off the stage with everything, at once.
    Gone,
}

/// What the rope does in this moment.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Nowhere to be seen.
    None,
    /// The chicks swing it: it is at this angle.
    Swung(f32),
    /// Thrown from one chick to the other: so far, 0 to 1.
    Thrown(f32),
    /// Reeled in again.
    Reeled(f32),
    /// Nobody holds it, or only its ends.
    Loose,
    /// Wound round the duck: so far.
    Coil(f32),
    /// It hangs on its beak: so far.
    Beak(f32),
    /// The duck swings it itself.
    Own(f32),
}

/// A moment as it was shown: the next thing begins from there.
#[derive(Clone, Copy)]
struct Shot {
    pose: Pose,
    kids: [Chick; 2],
    line: Line,
}

struct Cut {
    from: Shot,
    t: f32,
    len: f32,
}

/// The rope is taken up from where it lies: as it lay there, since when (seconds of the scene), and how long that takes.
#[derive(Clone, Copy)]
struct Taken {
    from: Line,
    since: f32,
    len: f32,
    /// How clear a shadow it threw there. (In loops none: it would be a dark smudge.)
    shade: f32,
}

pub struct Rope {
    /// Played with people; else it skips by itself.
    pub game: bool,
    scene: Scene,
    /// Seconds in this scene; milliseconds of the game's own clock.
    t: f32,
    now: f64,

    rules: Rules,
    beat: Beat,
    body: Body,
    lids: Lids,
    stage: Stage,
    hud: Hud,
    /// The board with the result, as it is held up.
    raised: Raised,
    /// The sign as 喳喳 has it: how far it leans, how large it is, how high it is held (0 to 1). How sleepy 喳喳 has got from waiting,
    /// 0 to 1, and since when it is wide awake again.
    sign: [f32; 3],
    nods: f32,
    woke: f32,
    /// A round has been ended by the cross, and its count is still to be read.
    sums: bool,
    look: Look,
    way: Way,
    shot: Shot,
    /// The rope as it was drawn: what hangs on the duck is only known once the duck is bent.
    drawn: Cell<Line>,
    /// The same goes for how high its curl reaches.
    peak: Cell<f32>,
    cut: Option<Cut>,
    /// How everything was when it had to go.
    gone: Option<Shot>,
    /// Worn on the day of a record.
    band: Headband,
    loose: Option<Loose>,
    taken: Option<Taken>,
    /// It was wound round the duck, so far, and falls to its feet: so far, 0 to 1.
    slips: Option<(f32, f32)>,
    /// From this second of the farewell on it is reeled in: what hangs on the duck has to come off first.
    reel: f32,
    /// The streak behind a fast rope: where it was a moment ago, and how clearly it is seen.
    trail: Vec<Line>,
    blur: f32,
    /// Which chick still has its end of the rope; where the duck glances.
    held: [bool; 2],
    glance: f32,
    /// It has an end of its moustache in its wing: 0 to 1. How far both ends of it are thrown up just now.
    twirl: f32,
    flick: [f32; 2],
    tilt: f32,
    crown: f32,

    /// Where the rope is (radians); how far it is off the place the rules know; when it was let down, from where.
    a: f32,
    off: f32,
    rest: Option<(f32, f32, bool)>,
    /// It went round in the step before.
    ran: bool,

    /// The most jumps before this round; the first game ever; rounds in a row.
    best: u32,
    novice: bool,
    rounds: u32,
    /// Good jumps in a row.
    streak: u32,
    /// The chicks are beside themselves: seconds left. One of them has sneezed so long ago.
    cheer: f32,
    achoo: f32,
    /// One of them has said it the duck's way: which, and so long ago (below zero: it is about to).
    quack: Option<(usize, f32)>,
    note: f32,
    /// What this round has already brought, and hearts still to rise for it.
    paid: f32,
    got: f32,
    hearts: u32,
    heart: f32,
    last: Option<End>,

    people: People,
    /// Where it stood before the game: so far from its home, in widths of the screen. (Its home moves when a page is scrolled
    /// or gets narrower, and it goes back to where it would be standing now.)
    from: Vec2,
    /// The walk there and back: how many steps, how many seconds, and which way (1 right).
    trek: (f32, f32, f32),
    pokes: u32,
    solo: alone::Solo,
}

impl Rope {
    /// Straight to one of the ends, to look at it by itself: `studio act rope with=end:splat`.
    pub fn ending(name: &str) -> Option<Self> {
        let e = End::by_name(name)?;
        let mut r = Rope::new(true);
        r.best = 41;
        r.rules.n = match e {
            End::Toss => 42,
            End::Thump => 39,
            End::Hug => FULL,
            _ => 23,
        };
        r.hud.best = r.best;
        r.hud.count(r.rules.n);
        r.hud.nears(r.rules.n, r.best, 10);
        r.a = if e == End::Hug { TAU } else { ANKLES };
        r.shot.kids = [0, 1].map(|i| chicks::turn(i, r.a));
        r.shot.line = swing([r.shot.kids[0].tip(0), r.shot.kids[1].tip(1)], r.a, SWING);
        (r.hud.shown, r.last) = (1.0, Some(e));
        // (The count has been there for a while.)
        (0..60).for_each(|_| r.hud.step(1.0 / 60.0));
        (r.scene, r.t, r.tilt) = (Scene::End(e), -1e-4, DOWN);
        Some(r)
    }
    /// It skips by itself, and makes a parcel of itself.
    pub fn parcel() -> Self {
        let mut r = Rope::new(false);
        r.solo.parcel = true;
        r
    }
    pub fn new(game: bool) -> Self {
        let kids = [0, 1].map(|i| chicks::peeps(i, 0.0, 0.0));
        let line = [Vec3::ZERO; rope::N];
        Rope {
            game,
            scene: Scene::New,
            t: 0.0,
            now: 0.0,
            rules: Rules::default(),
            beat: Beat::default(),
            body: Body::default(),
            lids: Lids::default(),
            stage: Stage::default(),
            hud: Hud::new(MID, HALF, 0),
            raised: Raised::default(),
            sign: [CARRIED, 1.0, 0.0],
            nods: 0.0,
            woke: 9.0,
            sums: false,
            look: Look::default(),
            way: Way::None,
            shot: Shot { pose: Pose::default(), kids, line },
            drawn: Cell::new(line),
            peak: Cell::new(0.0),
            cut: None,
            gone: None,
            band: Headband::default(),
            loose: None,
            taken: None,
            slips: None,
            reel: 0.0,
            trail: Vec::new(),
            blur: 0.0,
            held: [true; 2],
            glance: 0.0,
            twirl: 0.0,
            flick: [0.0; 2],
            tilt: TILT,
            crown: 2.05,
            a: TAU - REST as f32,
            off: 0.0,
            rest: None,
            ran: false,
            best: 0,
            novice: false,
            rounds: 0,
            streak: 0,
            cheer: 0.0,
            achoo: 9.0,
            quack: None,
            note: 0.0,
            paid: 0.0,
            got: 0.0,
            hearts: 0,
            heart: 0.0,
            last: None,
            people: People::default(),
            from: Vec2::ZERO,
            trek: (2.0, 0.4, 1.0),
            pokes: 0,
            solo: alone::Solo::default(),
        }
    }

    /// Something new begins; it is blended over within `blend` seconds.
    fn go(&mut self, scene: Scene, blend: f32) {
        self.shot.line = self.seen();
        if matches!(self.scene, Scene::End(_)) {
            // The board was held up there, however high the duck was. From here on it goes up and down with that (see `lifted`).
            self.raised.at.y -= self.shot.pose.at.y.max(0.0);
        }
        self.scene = scene;
        self.t = 0.0;
        self.taken = None;
        self.look.long = 0.0;
        self.slips = match self.way {
            Way::Coil(wound) if self.game => Some(self.slips.unwrap_or((wound, 0.0))),
            _ => None,
        };
        if self.slips.is_none() {
            self.solo.down = 0.0;
        }
        self.cut = (blend > 0.0).then(|| Cut { from: self.shot, t: 0.0, len: blend });
    }
    /// The rope as people have seen it last.
    fn seen(&self) -> Line {
        let l = self.drawn.get();
        if self.way == Way::None || l[0] == l[1] { self.shot.line } else { l }
    }
    /// Are the chicks here, or just coming or going?
    fn staged(&self) -> bool {
        matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_) | Scene::Leave | Scene::Gone)
    }
    /// One, two or three short of the best: the chicks hold their breath.
    fn close_to_best(&self) -> bool {
        self.best >= 10 && self.rules.n < self.best && self.rules.n + 3 >= self.best
    }

    // ---- the order of things ----

    fn begin(&mut self, c: &mut Ctx) {
        self.from = (c.spot - *c.home) / c.area.w;
        if !self.game {
            return self.go(Scene::Alone, 0.0);
        }
        self.novice = c.memory.jumps == 0;
        self.people.bar = c.means == Means::Keys;
        self.round(c);
        if c.mood.level < 20.0 {
            c.tell(Say::RopeNo);
            self.go(Scene::No, 0.0);
        } else {
            self.start(c);
        }
    }
    /// If they would not all be on the screen here, it goes where they are.
    fn start(&mut self, c: &mut Ctx) {
        let to = place(c);
        if to.distance(c.spot) > 0.08 * c.unit {
            self.set_off(c, to, Scene::Walk);
        } else {
            self.go(Scene::Enter, 0.2);
        }
    }
    /// Where it goes when all is over (desktop pixels).
    fn homeward(&self, c: &Ctx) -> Vec2 {
        *c.home + self.from * c.area.w
    }
    /// A new round: everything to nothing, but what has been learned about this computer.
    fn round(&mut self, c: &mut Ctx) {
        self.rules = Rules::new(c.rng.next(), (c.memory.lag > 0.0).then_some(c.memory.lag as f64));
        self.best = c.memory.rope_best;
        self.rounds += 1;
        (self.streak, self.paid, self.cheer, self.quack) = (0, 0.0, 0.0, None);
        (self.people.mute, self.people.air) = (0.0, None);
        self.loose = None;
        self.taken = None;
        self.rest = None;
        self.a = TAU - REST as f32;
        self.hud.count(0);
        (self.hud.best, self.hud.board) = (self.best, None);
        self.hud.nears(0, self.best, 10);
        self.hud.note.clear();
        self.sums = false;
    }
    /// Is this scene over? What comes then?
    fn flow(&mut self, c: &mut Ctx) -> Option<Flow> {
        match self.scene {
            Scene::No if self.pokes >= 2 => {
                if self.t > 1.0 {
                    self.start(c);
                }
            }
            Scene::No if self.t > 8.0 => return Some(Flow::Done),
            Scene::Walk if self.t >= self.trek.1 => self.go(Scene::Enter, 0.1),
            Scene::Enter if self.t >= ENTER => self.go(Scene::Play, 0.12),
            Scene::Play if self.deserted(c) => self.give_up(c),
            // Whoever wants more has had time to say so.
            Scene::End(e) if self.t > e.board() + 6.0 => self.finish(c),
            Scene::Leave if self.t > LEAVE => {
                let to = self.homeward(c);
                if to.distance(c.spot) < 0.08 * c.unit || !c.on_screen(to) {
                    return Some(Flow::Done);
                }
                self.set_off(c, to, Scene::Home);
            }
            // (The last piece of the way it has gone in the step before this one, however long that was.)
            Scene::Home if self.t - c.dt >= self.trek.1 || !c.on_screen(self.homeward(c)) => return Some(Flow::Done),
            Scene::Alone => return self.practise(c),
            _ => {}
        }
        None
    }
    /// The game is over, whatever the reason.
    fn finish(&mut self, c: &mut Ctx) {
        self.lend(c, false);
        self.sums = !matches!(self.scene, Scene::End(_)) && self.rules.n > 0 && self.people.air.is_none();
        // The board sinks behind the duck again. If there was none yet, the count stays for a moment, with the best beside it.
        self.hud.board = None;
        self.hud.note.clear();
        if self.sums {
            self.pay(c);
            self.rise();
            let words = if self.hud.gold { "新纪录！".into() } else { format!("最好 {}", self.best.max(self.rules.n)) };
            self.tell_all(&words, 9.0);
        } else {
            self.hud.count(0);
        }
        self.reel = match self.way {
            Way::Coil(_) => 0.27,
            Way::Beak(_) => 0.32,
            _ => 0.02,
        };
        let hangs = matches!(self.way, Way::Beak(_));
        self.go(Scene::Leave, if hangs { 0.28 } else { 0.18 });
        if hangs {
            // They pull it off its beak, each at one end, and the folds open.
            self.way = Way::Swung(TAU - REST as f32);
        }
    }
    /// What the round has brought so far, paid with every jump: nothing of it gets lost, whatever comes in between, and
    /// wherever that comes from.
    fn earn(&mut self, c: &mut Ctx) {
        // (What it skips for the air is not theirs.)
        let n = if self.people.air.is_some() { 0 } else { self.rules.n };
        let record = n > self.best && n >= 10;
        let worth = (4.0 + n as f32 / 3.0 + if record { 5.0 } else { 0.0 }).min(25.0);
        if n > 0 && worth > self.paid {
            if self.paid > 0.0 {
                // The same round goes on. It must not count as another game: the third one within an hour is worth only
                // half.
                c.mood.games.pop();
            }
            self.got += c.mood.care(Care::Play(worth - self.paid), c.now);
            self.paid = worth;
        }
        c.memory.lag = (self.rules.lat as f32).max(1.0);
    }
    /// This may have been the end of it: that is written down, whatever happens to the computer.
    fn pay(&mut self, c: &mut Ctx) {
        self.earn(c);
        c.asks.push(Ask::Save);
    }
    /// Hearts for what has been paid.
    fn rise(&mut self) {
        // (It has come in many small parts: a hair more than five is still five.)
        self.hearts = (std::mem::take(&mut self.got) / 5.0 - 1e-3).ceil() as u32;
        self.heart = 0.0;
    }
    fn verdict(&self) -> Say {
        let (n, best) = (self.rules.n, self.best);
        if n > best && best >= 10 {
            Say::RopeRecord
        } else if self.rounds >= 5 {
            Say::RopeTired
        } else if n == best && best >= 10 {
            Say::RopeTie
        } else if self.close_to_best() {
            Say::RopeClose
        } else {
            match n {
                0..=4 => Say::RopeFew,
                5..=14 => Say::RopeSome,
                15..=29 => Say::RopeMany,
                30..=49 => Say::RopeLots,
                50..=99 => Say::RopeHot,
                _ => Say::RopeFull,
            }
        }
    }

    /// Writes beside the count.
    fn tell_all(&mut self, words: &str, secs: f32) {
        self.hud.note = words.to_string();
        self.note = secs;
    }

    // ---- the game itself ----

    fn turn(&mut self, c: &mut Ctx) {
        let mut stood = !std::mem::take(&mut self.ran);
        if self.scene != Scene::Play {
            return;
        }
        self.rules.advance(self.now);
        if self.now >= self.rules.pass_t {
            // The rules wait for presses that may still be on their way. The picture does not.
            if let Some(how) = self.rules.will() {
                self.under(c, Some(how));
            }
        }
        for e in std::mem::take(&mut self.rules.ev) {
            match e {
                Ev::Hop => {
                    if std::mem::take(&mut stood) {
                        // This jump sets the rope going, from wherever it hangs just now.
                        self.off = self.a - (TAU - REST as f32);
                        self.rest = None;
                        if self.loose.take().is_some() || self.taken.is_some() {
                            self.taken = Some(Taken { from: self.seen(), since: self.t, len: 0.09, shade: 1.0 });
                        }
                        self.beat.next(true);
                    }
                    self.people.held = false;
                    c.bubble.hush();
                    self.body.leave(c.soft);
                    self.stage.dust(0.0, 1, 0.7, c.rng);
                    c.sound(Sound::DuangFoot, 0.88 + 0.12 * fast(self.rules.base), 0.56);
                }
                Ev::Trick => {
                    let left = self.rules.hop().map_or(0.2, |(p, air, _)| (p + air - self.now) as f32 / 1000.0);
                    let how = c.bags.draw("rope trick", TRICKS, c.rng);
                    self.body.show_off(how, left.max(0.20));
                    c.sound(Sound::Flap, 1.25, 0.25);
                }
                Ev::Flutter => c.sound(Sound::Flap, 1.1, 0.4),
                Ev::Clear(n, how, off) => {
                    self.slap(c, Some((how, off)), 0.0);
                    self.under(c, Some((how, off)));
                    self.beat.next(false);
                    self.clear(c, n, how);
                }
                Ev::Warm => {
                    self.slap(c, None, 0.0);
                    self.under(c, None);
                    self.beat.next(false);
                }
                Ev::WastedLand => self.body.shock = 0.25,
                Ev::Stumble => {
                    self.rest = Some((self.a, self.t, true));
                    // Its shins push it on. Then it goes slack.
                    self.drop([true; 2], &|i| Vec3::new(0.0, 0.5, 4.6) * (PI * i as f32 / (rope::N - 1) as f32).sin());
                    self.streak = 0;
                    self.body.shock = 0.5;
                    self.hud.trip();
                    // The sign comes up where 喳喳 may just have called something out.
                    self.stage.hush();
                    const HEARD: &[Note] = &[
                        (0.00, Sound::Trip, 1.1, 0.6, 0.0),
                        (0.06, Sound::DuangBelly, 1.15, 0.6, 0.0),
                        (0.42, Sound::Peep, 1.0, 0.5, -0.6),
                        (0.55, Sound::Peep, 1.189, 0.5, 0.6),
                    ];
                    strike(c, HEARD);
                }
                Ev::Fail => {
                    self.people.mute = self.now + self.rules.base;
                    let e = End::pick(self, c);
                    self.over(c, e);
                }
                Ev::Full => {
                    self.people.mute = self.now + self.rules.base;
                    self.over(c, End::Hug);
                }
            }
        }
        self.ran = self.rules.st() == St::Run;
    }
    fn over(&mut self, c: &mut Ctx, e: End) {
        self.pay(c);
        self.last = Some(e);
        self.hud.note.clear();
        self.go(Scene::End(e), 0.05);
    }
    /// The rope goes through under its feet: what is seen of that, once.
    fn under(&mut self, c: &mut Ctx, how: Option<(How, f64)>) {
        if std::mem::replace(&mut self.beat.felt, true) {
            return;
        }
        self.stage.dust(0.0, 3, 0.9, c.rng);
        match how {
            _ if self.people.air.is_some() => {}
            Some((How::Perfect, _)) => {
                self.body.over(0.0, c.soft);
                self.stage.just_right(c.rng);
            }
            // Good all the same; but one can see which way it was off.
            Some((How::Good, off)) => {
                let late = off.signum() as f32;
                self.body.over(late, c.soft);
                self.stage.scuff(-late, c.rng);
            }
            _ => {}
        }
    }
    fn clear(&mut self, c: &mut Ctx, n: u32, how: How) {
        if self.for_the_air() {
            return;
        }
        self.hud.count(n);
        c.memory.jumps += 1;
        c.memory.rope_best = c.memory.rope_best.max(n);
        if n > self.best && n >= 10 {
            c.memory.record = c.now.date();
        }
        self.earn(c);
        match how {
            How::Perfect => {
                self.streak += 1;
                if self.streak % 5 == 0 {
                    self.body.glad = 0.30;
                }
            }
            // It does not begin again from nothing.
            How::Good => self.streak = self.streak.saturating_sub(2),
            How::Close => {
                self.streak = 0;
                self.body.shock = 0.28;
                c.fx.pop(Bit::Sweat, Vec2::new(0.55 * c.rng.sign(), 1.75 + self.body.y), c.rng);
            }
        }
        if self.streak >= 10 {
            for _ in 0..4 {
                let i = c.rng.below(rope::N);
                self.stage.spark(self.shot.line[i], c.rng);
            }
        }
        if n % 10 == 0 && (n <= 30 || n % 50 == 0) {
            self.cheer = 0.7;
            strike(c, &[(0.0, Sound::Peep, 1.35, 0.45, -0.6), (0.05, Sound::Peep, 1.35, 0.45, 0.6)]);
        }
        if self.best >= 10 {
            if self.close_to_best() {
                self.tell_all(&format!("还差 {}", self.best - n), 9.0);
            } else if n == self.best {
                self.tell_all("平了！", 9.0);
            } else if n == self.best + 1 {
                self.tell_all("新纪录！", 2.5);
                self.cheer = 0.9;
                self.stage.confetti(16, c.rng);
                for (k, step) in [0, 4, 7].into_iter().enumerate() {
                    cue(c, Sound::Ding, tone(step + 5), 0.6, 0.0, 0.075 * k as f32);
                }
            }
        }
    }

    // ---- what it looks like ----

    fn show(&mut self, c: &mut Ctx) {
        self.lids.step(c.dt, c.rng);
        let tilt = if self.staged() && self.scene != Scene::Leave { DOWN } else { TILT };
        glide(&mut self.tilt, tilt, 0.13, c.dt);
        self.crown = 2.05;
        let mut kids = self.shot.kids;
        match self.scene {
            Scene::New | Scene::Gone => {}
            Scene::No => self.sulk(c),
            Scene::Walk | Scene::Home => self.waddle(c),
            Scene::Enter => self.enter(c, &mut kids),
            Scene::Play => self.play(c, &mut kids),
            Scene::End(e) => self.end(c, e, &mut kids),
            Scene::Leave => self.leave(c, &mut kids),
            Scene::Alone => self.skip(c),
        }
        self.comes_off(c.dt);
        for k in &mut kids {
            self.lids.wear(k);
        }
        let mut blend = 1.0;
        if let Some(cut) = &mut self.cut {
            cut.t += c.dt;
            blend = smooth(0.0, cut.len, cut.t);
            let y = c.pose.at.y;
            *c.pose = cut.from.pose.mix(c.pose, blend);
            // It leaves the ground in the very moment of the press, whatever it did before.
            c.pose.at.y = c.pose.at.y.max(y);
            for (k, was) in kids.iter_mut().zip(&cut.from.kids) {
                *k = was.mix(k, blend);
            }
        }
        self.shot.pose = *c.pose;
        self.shot.kids = kids;
        let mut line = self.path(c);
        if let Some(cut) = &self.cut {
            if self.way != Way::None && cut.from.line[0] != cut.from.line[1] {
                line = rope::mix(&cut.from.line, &line, blend);
            }
        }
        self.shot.line = line;
        if blend >= 1.0 {
            self.cut = None;
        }
    }
    /// The way the rope goes.
    fn path(&mut self, c: &mut Ctx) -> Line {
        let k = &self.shot.kids;
        let ends = [k[0].tip(0), k[1].tip(1)];
        let rest = |a: f32| swing(ends, a, self.round_it());
        match self.way {
            Way::Swung(a) => match self.taken {
                Some(q) if self.t - q.since < q.len => rope::mix(&q.from, &rest(a), smooth(0.0, q.len, self.t - q.since)),
                _ => rest(a),
            },
            Way::Thrown(u) => stage::thrown(ends[0], &rest(TAU - REST as f32), u),
            Way::Reeled(u) => {
                let from = self.taken.map_or(self.shot.line, |q| q.from);
                self.look.long = rope::long(&from);
                stage::reeled(ends[0], &from, u)
            }
            Way::Loose => self.fall_loose(c, ends),
            Way::None | Way::Coil(_) | Way::Beak(_) | Way::Own(_) => self.shot.line,
        }
    }

    /// What was wound round the duck comes off first, and the duck jumps out of it: a new round does not wait.
    fn comes_off(&mut self, dt: f32) {
        let Some((wound, u)) = &mut self.slips else { return };
        let quick = self.scene != Scene::Leave;
        *u += dt / if quick { 0.085 } else { 0.25 };
        if *u < 1.0 {
            (self.way, self.solo.down) = (Way::Coil(*wound), *u * *u);
            return;
        }
        // There it lies, until somebody takes it up.
        (self.slips, self.solo.down) = (None, 1.0);
        if quick {
            self.taken = Some(Taken { from: self.seen(), since: self.t, len: 0.10, shade: 0.0 });
        }
    }

    /// How the two of them swing it now: higher if the duck is just up there.
    fn round_it(&self) -> Swing {
        let p = &self.shot.pose;
        Swing { high: SWING.high.max(p.at.y + 2.10 * p.squash), ..SWING }
    }

    /// It would rather not. Its head says so.
    fn sulk(&mut self, c: &mut Ctx) {
        self.way = Way::None;
        let p = &mut *c.pose;
        if self.pokes >= 2 {
            // Well, all right then.
            p.head.x = 0.22 * arc((self.t / 0.35).fract()) * smooth(0.75, 0.6, self.t);
            p.face.smile = 0.5;
            p.wing[0].raise = 0.5 * smooth(0.2, 0.5, self.t);
            return;
        }
        let k = smooth(0.1, 0.35, self.t) * smooth(1.9, 1.5, self.t);
        p.head.y = 0.42 * (self.t * TAU * 1.3).sin() * k;
        p.head.x = -0.10;
        p.lean.x = -0.05;
        p.face.smile = -0.6;
        p.face.brow = 0.6;
        p.face.worry = 0.8;
        p.curious = 1.0 - k;
    }

    /// Off it goes: `to` that place (desktop pixels), as it is now.
    fn set_off(&mut self, c: &Ctx, to: Vec2, scene: Scene) {
        let way = (to - c.spot) / c.unit;
        let far = way.length();
        self.trek = ((far / 0.34).ceil().max(2.0), (far / 2.3 + 0.25).clamp(0.4, 1.9), way.x / far.max(0.01));
        self.go(scene, 0.2);
    }
    fn waddle(&mut self, c: &mut Ctx) {
        self.way = Way::None;
        let (steps, len, side) = self.trek;
        let u = (self.t / len).min(1.0);
        // Gets going, goes, comes to a stop.
        let far = |u: f32| smooth(0.0, 1.0, u) * 0.55 + u * 0.45;
        let (was, gone) = (far((u - c.dt / len).max(0.0)), far(u));
        // So much of what is left of the way. (The place may have moved since.)
        let to = if self.scene == Scene::Home { self.homeward(c) } else { place(c) };
        *c.walk += (to - c.spot) / c.unit * ((gone - was) / (1.0 - was).max(1e-3)).min(1.0);
        let k = smooth(0.0, 0.12, u) * smooth(1.0, 0.9, u);
        Body::waddle(c.pose, gone * steps, k, side);
        let before = ((gone - c.dt / len) * steps).floor();
        if (gone * steps).floor() > before && u < 1.0 {
            c.sound(Sound::Step, 1.0, 0.45);
        }
    }

    /// They have been behind the duck all along. 叽叽 looks out on one side, 喳喳 on the other: nobody there? Out they run, and
    /// 叽叽 throws the other end of the rope across to 喳喳.
    fn enter(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        const PEEPS: f32 = 0.42;
        // Looks out, is off, and is there: each of them.
        const OUT: [[f32; 3]; 2] = [[0.02, 0.26, 0.56], [0.13, 0.36, 0.68]];
        const THROW: [f32; 2] = [0.58, 0.94];
        let t = self.t;
        self.hud.shown = smooth(0.0, 0.26, t);
        for (who, k) in kids.iter_mut().enumerate() {
            let [out, off, there] = OUT[who];
            let peep = smooth(out, out + 0.13, t);
            let u = ((t - off) / (there - off)).clamp(0.0, 1.0);
            let run = chicks::slips(who, lerp(PEEPS, 1.0, u * (2.0 - u)), 1.0, t, 3.6);
            *k = chicks::peeps(who, PEEPS * peep, peep).mix(&run, smooth(off - 0.02, off + 0.06, t));
            *k = k.mix(&chicks::turn(who, TAU - REST as f32), smooth(there - 0.08, there + 0.10, t));
        }
        // It winds up, throws, and looks after it.
        let [throws, catches] = THROW;
        let throw = smooth(throws - 0.12, throws, t) * smooth(throws + 0.20, throws + 0.08, t);
        kids[0].wing[0] += 0.9 * throw;
        kids[0].pitch += 0.25 * ring(t - throws - 0.02, 1.6, 6.0);
        // The other one jumps for it.
        kids[1].wing[1] += 0.8 * smooth(throws + 0.08, throws + 0.20, t) * smooth(catches + 0.17, catches - 0.03, t);
        chicks::hops(&mut kids[1], 0.16, (t - catches + 0.16) / 0.24);
        self.way = if t < OUT[0][1] {
            // (Nobody shows it before it is needed.)
            Way::None
        } else {
            Way::Thrown(smooth(throws, catches, t) * 0.4 + 0.6 * ((t - throws) / (catches - throws)).clamp(0.0, 1.0))
        };
        let m = Moment { rope: TAU - REST as f32, ..Moment::default() };
        self.body.rise(None, c.soft, c.dt);
        self.body.pose(c.pose, &m, c.dt);
        // What was that, behind it? The duck looks round on one side, then on the other; then after the rope.
        let quick = |a: f32, b: f32| smooth(a, a + 0.09, t) * smooth(b + 0.09, b, t);
        let behind = quick(0.24, 0.50) - quick(0.04, 0.17);
        let after = lerp(-1.0, 1.0, smooth(throws, catches - 0.04, t)) * smooth(throws - 0.05, throws + 0.03, t) * smooth(ENTER + 0.03, ENTER - 0.10, t);
        c.pose.head.y = 0.62 * behind + 0.55 * after;
        c.pose.face.look[0] = (behind + after).clamp(-1.0, 1.0);
        c.pose.head.x = 0.16 * arc((t - throws) / (catches - throws));
        c.pose.face.smile = 0.9;
        c.pose.beak = 0.35 * smooth(0.36, 0.54, t);
        self.holds_the_sign(c.dt, kids);
        const HEARD: &[Note] = &[
            (0.05, Sound::Peep, 1.0, 0.45, -0.6),
            (0.17, Sound::Peep, 1.189, 0.45, 0.6),
            (THROW[0] - 0.02, Sound::Whoosh, 1.0, 0.30, 0.0),
            (THROW[1] + 0.02, Sound::Peep, 1.33, 0.45, 0.6),
            (THROW[1] + 0.08, Sound::Tick, 0.9, 0.7, 0.0),
        ];
        read(c, t, HEARD);
    }
    /// 喳喳 has a wing free: with that one it holds up the sign that tells what to do. It comes out with it on its shoulder, and
    /// puts it up. Later it takes it out from behind its back, and puts it away there again; also before it takes its bow, for then
    /// nobody has to do anything any more.
    fn holds_the_sign(&mut self, dt: f32, kids: &mut [Chick; 2]) {
        let (t, there) = (self.t, self.hud.signs());
        let to = match self.scene {
            Scene::Enter => {
                let up = smooth(0.66, 0.84, t);
                [CARRIED * (1.0 - up) + 0.20 * ring(t - 0.80, 2.4, 7.0), 1.0, up]
            }
            _ => [HIDDEN * (1.0 - back_out(there)) - 0.30 * self.nods, 0.45 + 0.55 * smooth(0.0, 0.7, there), smooth(0.0, 0.6, there) * (1.0 - 0.30 * self.nods)],
        };
        // (It may have to put it up in the middle of the way, when somebody cannot wait.)
        for (is, to) in self.sign.iter_mut().zip(to) {
            glide(is, to, if there > 0.0 { 0.025 } else { 0.0 }, dt);
        }
        let (k, up) = (&mut kids[1], self.sign[2]);
        k.wing[0] = lerp(k.wing[0], lerp(1.0, 2.2, up), there);
        k.reach[0] = lerp(k.reach[0], lerp(0.2, 0.7, up), there);
    }
    /// They have been gone for so long that 喳喳 nods off, and the sign goes down with it. As soon as they are back it has never
    /// been asleep.
    fn dozes(&mut self, dt: f32, kids: &mut [Chick; 2]) {
        let p = &self.people;
        let alone = p.held && !p.there();
        if !alone && self.nods > 0.4 && self.woke > 1.0 {
            self.woke = 0.0;
            self.lids.wakes(1);
        }
        self.woke += dt;
        glide(&mut self.nods, if alone { smooth(3.0, 4.6, p.waited()) } else { 0.0 }, if alone { 0.10 } else { 0.03 }, dt);
        let k = &mut kids[1];
        if self.nods > 0.01 {
            // Down goes its head, slowly, and up again with a start; and down.
            let u = (p.waited() / 2.6).fract();
            let sinks = smooth(0.0, 0.80, u) * smooth(1.0, 0.90, u);
            k.blink = k.blink.max(self.nods);
            k.head.x -= (0.16 + 0.26 * sinks) * self.nods;
            k.pitch += 0.10 * sinks * self.nods;
            k.squash *= 1.0 - 0.05 * self.nods;
        }
        k.wide = k.wide.max(smooth(0.55, 0.35, self.woke));
        chicks::hops(k, 0.18, self.woke / 0.26);
    }

    fn play(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        self.hud.shown = 1.0;
        let on = self.rules.st() == St::Run;
        let lies = TAU - REST as f32;
        if on {
            self.off *= (-c.dt * 28.0).exp();
            self.a = self.rules.angle(self.now) as f32 + self.off;
            if self.rules.hop().is_none() && self.a > ANKLES {
                // It has not jumped. If it still does, the rope goes on from there.
                (self.off, self.a) = (self.off + ANKLES - self.a, ANKLES);
            }
        } else {
            // Let down wherever it was, over the top if need be, never through its feet.
            let (from, since, _) = *self.rest.get_or_insert((self.a, self.t, false));
            let t = self.t - since;
            let gap = from - lies;
            // With every count they swing it a little further out.
            let sway = match self.counted() {
                Some((k, u)) => -(0.16 + 0.10 * k) * arc(u),
                None => 0.105 * (self.t * TAU / 1.6).sin() * smooth(0.4, 1.2, t),
            };
            self.a = lies + sway + gap * smooth(0.22 + 0.10 * gap.abs(), 0.0, t);
            if t >= SLACK {
                if let Some(l) = self.loose.take() {
                    self.taken = Some(Taken { from: l.at, since: self.t, len: TAKEN, shade: 1.0 });
                }
            }
        }
        let a = self.a;
        self.way = if self.loose.is_some() { Way::Loose } else { Way::Swung(a) };
        self.duck(c, on);
        self.turners(c, a, on, kids);
        self.streaks(c, on);
        self.look_of_rope(c.dt);
    }
    /// The duck in the middle of it.
    fn duck(&mut self, c: &mut Ctx, on: bool) {
        let hop = self.rules.hop();
        let ideal = self.ideal();
        let air = hop.map(|_| self.rules.height(self.now) as f32 * H);
        if self.body.rise(air, c.soft, c.dt) {
            self.hud.land(0.7);
            self.stage.sides(0.5, 1, 0.8, c.rng);
            c.sound(Sound::Step, 1.05, 0.5);
        }
        let m = Moment {
            flutter: hop.is_some_and(|h| h.2),
            rope: self.a,
            on,
            tense: if on && hop.is_none() { smooth(0.0, 140.0, (self.now - ideal + 160.0) as f32) } else { 0.0 },
        };
        let tired = smooth(12.0, 70.0, self.rules.n as f32).max(if self.rounds >= 5 { 0.6 } else { 0.0 });
        glide(&mut self.body.puff, tired, 0.8, c.dt);
        self.body.pose(c.pose, &m, c.dt);
        if self.sneezing() {
            // Not now!
            let k = smooth(self.rules.prev_t as f32 + 250.0, self.rules.prev_t as f32 + 450.0, self.now as f32) * smooth(0.6, 0.0, m.tense);
            c.pose.head.y -= 0.42 * k;
            c.pose.face.look = [-0.9 * k, lerp(c.pose.face.look[1], -0.1, k)];
            c.pose.face.brow = c.pose.face.brow.max(0.8 * k);
            c.pose.face.worry = lerp(c.pose.face.worry, 1.0, k);
        }
        if on && self.novice && self.people.air.is_none() && self.beat.turns < 3 && self.now >= ideal && self.now - (c.dt as f64) * 1000.0 < ideal {
            // (Over 喳喳 is the sign, as long as it is held up. And whatever the duck was saying, now is now.)
            self.stage.call(self.people.with_keys(), if self.hud.signs() > 0.0 { -1.0 } else { 1.0 });
            c.bubble.hush();
        }
        if on && tired > 0.35 && c.rng.chance(c.dt * 1.6 * tired) {
            c.fx.pop(Bit::Sweat, Vec2::new(0.55 * c.rng.sign(), 1.7 + self.body.y), c.rng);
        }
        if let Some((_, since, tripped)) = self.rest {
            let t = self.t - since;
            if tripped {
                self.stagger(c, t);
            } else if self.people.held {
                self.body.wait(c.pose, smooth(1.2, 2.0, self.people.waited()), Vec2::ZERO);
            }
            if let Some((k, u)) = self.counted() {
                // It gets ready: deeper every time.
                c.pose.squash -= (0.03 + 0.03 * k) * arc(u);
                c.pose.head.x += 0.10 * arc(u);
                c.pose.face.brow = c.pose.face.brow.max(0.3 * k);
            }
            if let Some((to, much)) = self.looks_for_people() {
                c.pose.head.y = lerp(c.pose.head.y, 0.7 * to, much);
                c.pose.face.look = [to * much, 0.0];
                c.pose.face.smile = lerp(c.pose.face.smile, 0.0, much);
                (c.pose.life, c.pose.curious) = (0.5, 0.0);
            }
        }
    }
    /// Nearly on its beak: it rows with its wings, takes a step, and stands. The belly has the last word.
    fn stagger(&mut self, c: &mut Ctx, t: f32) {
        if t < c.dt {
            c.soft.kick(crate::soft::Node::Belly, Vec3::new(0.0, 0.6, -3.2));
            c.soft.bounce(-1.6);
        }
        let k = smooth(0.0, 0.06, t) * smooth(0.95, 0.55, t);
        if k <= 0.0 {
            return;
        }
        // (As it would stand there if nothing had happened: that is where it comes back to.)
        let ready = *c.pose;
        let p = &mut *c.pose;
        duck::startled(p, k * smooth(0.6, 0.3, t));
        p.pitch = -0.36 * ring(t, 1.1, 1.6) * k - 0.10 * k;
        p.roll += 0.16 * ring(t, 1.7, 1.5);
        for i in 0..2 {
            let a = t * 26.0 + i as f32 * PI;
            p.wing[i].raise = lerp(p.wing[i].raise, 1.35 + 0.55 * a.sin(), k);
            p.wing[i].swing = 0.7 * a.cos() * k;
        }
        // (Under its belly, not out in front of that: the rope that has caught it lies there.)
        p.foot[0].at += Rig::just(Vec3::new(0.05, 0.12 * arc((t - 0.10) / 0.22), 0.16 * smooth(0.10, 0.30, t))) * k;
        p.foot[1].at += Rig::just(Vec3::Y * 0.09 * arc((t - 0.36) / 0.20)) * k;
        *p = p.mix(&ready, smooth(0.58, 0.92, t));
    }
    fn turners(&mut self, c: &mut Ctx, a: f32, on: bool, kids: &mut [Chick; 2]) {
        self.cheer -= c.dt;
        let near = self.close_to_best();
        let waves = if on && self.rules.phrase == WAVES && self.rules.pi < 8 {
            let gap = (self.rules.pass_t - self.rules.prev_t).max(1.0);
            let u = self.rules.pi as f64 - 1.0 + ((self.now - self.rules.prev_t) / gap).clamp(0.0, 1.0);
            (u / 8.0 * 2.0 * std::f64::consts::TAU).sin() as f32
        } else {
            0.0
        };
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            *k = chicks::turn(who, a);
            // All of it sways with the waves.
            k.roll -= 0.26 * waves;
            k.at.x += 0.10 * waves;
            if let Some((_, u)) = self.counted() {
                chicks::hops(k, 0.11, u * 1.6);
                k.beak = k.beak.max(0.8 * smooth(0.5, 0.2, u));
            }
            if self.cheer > 0.0 {
                chicks::hops(k, 0.20, (self.cheer * 2.9 + who as f32 * 0.35).fract());
                (k.beak, k.eyes) = (0.8, Eyes::Laughing);
            }
            if near {
                k.wide = 1.0;
                k.squash *= 0.96;
            }
            if self.rousing() {
                let u = ((self.now - self.rules.prev_t) / (self.rules.pass_t - self.rules.prev_t)) as f32;
                k.pitch += 0.30 * smooth(0.0, 0.2, u);
                k.yaw += m * 0.15;
            }
            if let Some((_, since, true)) = self.rest {
                // "Never mind!"
                let t = self.t - since;
                *k = k.mix(&Chick { wing: k.wing, reach: k.reach, ..chicks::aghast(who, k.at.x, 1.0) }, smooth(0.0, 0.05, t) * smooth(0.55, 0.3, t));
                chicks::hops(k, 0.14, (t - 0.40 - 0.13 * who as f32) / 0.2);
            }
        }
        self.sneeze(c, kids);
        self.quacked(c, kids);
        self.dozes(c.dt, kids);
        self.holds_the_sign(c.dt, kids);
    }
    /// All look round: was that you?
    fn quacked(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let Some((who, was)) = self.quack else { return };
        let t = was + c.dt;
        self.quack = (t < 0.7).then_some((who, t));
        // (Over 喳喳 there may be a sign that tells something else.)
        if was < 0.0 && t >= 0.0 && (who == 0 || self.hud.signs() <= 0.0) {
            self.stage.quack(side(who));
        }
        let k = smooth(0.0, 0.06, t) * smooth(0.65, 0.40, t);
        chicks::quacks(&mut kids[who], k);
        let other = &mut kids[1 - who];
        let k = smooth(0.10, 0.18, t) * smooth(0.65, 0.50, t);
        other.wide = other.wide.max(k);
        other.look.x += side(who) * k;
        let p = &mut *c.pose;
        p.head.y += 0.36 * side(who) * k;
        p.face.look = [lerp(p.face.look[0], 0.9 * side(who), k), lerp(p.face.look[1], -0.3, k)];
        (p.face.brow, p.face.worry) = (p.face.brow.max(0.7 * k), lerp(p.face.worry, 0.8, k));
    }
    /// 叽叽 has to sneeze, just when the rope is overhead. All wait. It bursts out in the very moment to jump.
    fn sneeze(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let [k, other] = kids;
        let left = if self.sneezing() { (self.ideal() - self.now) as f32 / 1000.0 } else { 0.0 };
        if left > 0.0 {
            self.achoo = -1e-3;
            // The faster the rope, the less time there is for it.
            let time = ((self.ideal() - self.rules.prev_t) as f32 / 1000.0 * 0.9).min(ACHOO);
            let u = 1.0 - (left / time).min(1.0);
            *k = k.sneeze(u * ACHOO);
            other.wide = other.wide.max(smooth(0.3, 0.8, u));
            other.look.x = -1.0;
            return;
        }
        let was = self.achoo;
        self.achoo += c.dt;
        if was < 0.0 {
            let at = k.at + Vec3::new(0.25, 0.42, 0.15);
            self.stage.breath(at, Vec3::new(1.8, -0.3, 0.6), c.rng);
        }
        if self.achoo < SNEEZE - ACHOO {
            *k = k.sneeze(ACHOO + self.achoo);
            other.wide = other.wide.max(smooth(0.5, 0.2, self.achoo));
            chicks::hops(other, 0.12, self.achoo / 0.18);
        }
    }
    /// What a fast rope leaves in the eye: a thin tail close behind it, that covers nothing.
    fn streaks(&mut self, c: &mut Ctx, on: bool) {
        let k = &self.shot.kids;
        let ends = [k[0].tip(0), k[1].tip(1)];
        let at = |ago: f64| self.rules.angle(self.now - ago) as f32 + self.off;
        let speed = if on { (at(0.0) - at(12.0)) / 0.012 / TAU } else { 0.0 };
        glide(&mut self.blur, if on { smooth(1.15, 1.9, speed) } else { 0.0 }, 0.015, c.dt);
        self.trail.clear();
        if self.blur > 0.03 && on {
            let how = self.round_it();
            self.trail.extend([18.0, 13.5, 9.0, 4.5, 0.0].map(|ago| swing(ends, at(ago), how)));
        }
    }
    /// Gold after five good ones in a row, a rainbow after twenty. It fades slowly: nobody is told off.
    fn look_of_rope(&mut self, dt: f32) {
        let s = self.streak;
        let to = |x: &mut f32, on: bool| glide(x, on as u8 as f32, if on { 0.08 } else { 0.7 }, dt);
        to(&mut self.look.gold, s >= 5);
        to(&mut self.look.rainbow, s >= 20);
        self.look.run = (self.look.run + dt * 0.7).fract();
    }

    /// They take a bow and slip back behind the duck. It waves after them, and looks for them there: gone.
    fn leave(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let t = self.t;
        if self.sums && t >= SUMS {
            // The count has been read. Now the duck has something to say to that.
            self.sums = false;
            self.hud.note.clear();
            self.hud.count(0);
            if !c.world.hush {
                c.tell(self.verdict());
            }
        }
        self.hud.shown = smooth(1.60, 1.40, t);
        self.body.rise(None, c.soft, c.dt);
        glide(&mut self.body.puff, 0.0, 0.5, c.dt);
        self.body.pose(c.pose, &Moment { rope: TAU - REST as f32, ..Moment::default() }, c.dt);
        for (who, k) in kids.iter_mut().enumerate() {
            let from = 0.84 + 0.10 * who as f32;
            let u = part(from, from + 0.48, t);
            let run = chicks::slips(who, 1.0 - u * (0.6 + 0.4 * u), -1.0, t, 3.4);
            *k = chicks::stands(who, side(who) * POST).bow(t).mix(&run, smooth(from - 0.06, from + 0.10, t));
        }
        if chicks::hides(&kids[0]) {
            self.way = Way::None;
        } else if t >= self.reel {
            if !matches!(self.way, Way::Reeled(_)) {
                let loops = matches!(self.way, Way::Coil(_));
                self.taken = Some(Taken { from: self.seen(), since: t, len: REELS, shade: !loops as u8 as f32 });
            }
            self.way = Way::Reeled(smooth(self.reel, self.reel + REELS, t));
            if let Some(lay) = self.taken.filter(|q| q.shade == 0.0) {
                // The loops are pulled away from under its feet.
                c.pose.at.y += 0.36 * arc((t - lay.since) / 0.36);
            }
        } else if self.loose.is_some() {
            self.way = Way::Loose;
        }
        // It waves after them.
        let k = smooth(0.50, 0.70, t) * smooth(1.42, 1.22, t);
        let p = &mut *c.pose;
        let w = &mut p.wing[0];
        (w.raise, w.swing) = (lerp(w.raise, 1.30 + 0.38 * (t * TAU * 2.6).sin(), k), lerp(w.swing, -0.35, k));
        p.head.z += 0.10 * k;
        p.face.smile = 0.8;
        // Where are they? It turns round for them, on one side, on the other: nobody. Oh well.
        let step = |a: f32, b: f32| smooth(a, a + 0.13, t) * smooth(b + 0.13, b, t);
        let [left, right] = [step(1.36, 1.68), step(1.76, 2.08)];
        let (to, much) = (right - left, left.max(right));
        p.yaw += 0.42 * to;
        p.head.y += 0.62 * to;
        p.face.look[0] = lerp(p.face.look[0], to, much);
        p.face.smile = lerp(p.face.smile, -0.1, much);
        p.face.worry = lerp(p.face.worry, 0.5, much);
        for e in &mut p.face.eye {
            e.size = lerp(e.size, 1.08, much);
        }
        let oh = arc((t - 2.18) / 0.27);
        for w in &mut p.wing {
            w.raise = lerp(w.raise, 0.75, oh);
        }
        p.head.z += 0.14 * oh;
        self.holds_the_sign(c.dt, kids);
        glide(&mut self.look.gold, 0.0, 0.2, c.dt);
        glide(&mut self.look.rainbow, 0.0, 0.2, c.dt);
    }

    /// Where the count goes: out of the top of its head, and up over the rope. While the rope rests it sits down on its head; and
    /// there it stays at the end of a round, until the board comes. But when something is about to land up there, or its head is on
    /// its way up, it is beside all that before.
    fn hang(&mut self) {
        // (To the tip of its curl it is a little further; and somebody may sit up there.)
        let head = self.flat(ends::top(&self.shot.pose)) + Vec2::Y * (0.12 + (self.crown - 2.05).max(0.0));
        let on = head + Vec2::Y * 0.30;
        let since = match self.scene {
            Scene::Play => self.rest.filter(|r| r.2).map_or(9.0, |r| self.t - r.1),
            _ => self.t,
        };
        self.hud.head = head;
        self.hud.top = if matches!(self.scene, Scene::End(_)) { TALL } else { ROOM.up } - 0.03;
        self.hud.rest = match self.scene {
            // (The rope passes between the two; but on its way up its head gives the count a push.)
            Scene::Play if self.rules.st() == St::Run => Vec2::new(head.x, (HANGS + LARGE * self.hud.vigor).max(on.y + 0.04)),
            Scene::End(End::Splat) if self.t > 0.20 => Vec2::new(-1.45, 1.80),
            // (One of the chicks flies by between the two, and the other comes down here.)
            Scene::End(End::Fly) if self.t < 0.44 => Vec2::new(head.x, 3.50),
            Scene::End(End::Fly) => Vec2::new(-1.40, 2.05),
            Scene::End(End::Toss) if self.t > 0.25 => Vec2::new(-1.62, 2.55),
            // Somebody has tripped: up there it shakes, and only then it drops.
            Scene::Play | Scene::End(_) if since < 0.20 => Vec2::new(head.x, (HANGS - 0.14).max(on.y)),
            _ => on,
        };
    }

    /// What goes on by itself: notes, hearts, dust.
    fn after(&mut self, c: &mut Ctx) {
        self.hud.hint = self.prompt(c);
        // The key is there while it waits for them. (But of all that can be read there is only a little at a time: a count and a sign,
        // or a count and what the duck says, are enough.)
        let alone = self.rules.n == 0 || self.hud.hint.is_none() && c.bubble.words().is_none();
        let waits = match self.scene {
            Scene::Enter => true,
            Scene::Play => self.rules.st() == St::Ready && self.people.idles() && alone,
            _ => false,
        };
        self.hud.keys = (waits && !self.hud.fingers).then_some(self.people.keys);
        self.hud.closed = matches!(self.scene, Scene::Leave | Scene::Gone);
        self.hud.hand = c.hand.pointer.map(|p| (p - c.spot) / c.unit * Vec2::new(1.0, -1.0));
        self.hud.touch(c.letters, c.unit);
        if self.scene == Scene::Play {
            self.hud.nears(self.rules.n, self.best, 10);
        }
        glide(&mut self.hud.vigor, (self.streak as f32 / 12.0).min(1.0), 0.25, c.dt);
        self.hang();
        self.hud.step(c.dt);
        self.stage.step(c.dt);
        self.stage.crown = self.crown;
        self.note -= c.dt;
        if self.note < 0.0 && !self.hud.note.is_empty() {
            self.hud.note.clear();
        }
        self.heart -= c.dt;
        if self.hearts > 0 && self.heart <= 0.0 {
            self.hearts -= 1;
            self.heart = 0.16;
            c.fx.pop(Bit::Heart, Vec2::new(c.rng.range(-0.45, 0.45), self.crown + 0.05), c.rng);
        }
    }
}

impl Rope {
    /// Where something is in the picture (duck units from their feet, y up), as the camera sees it.
    fn flat(&self, p: Vec3) -> Vec2 {
        Vec2::new(p.x, p.y * self.tilt.cos() - p.z * self.tilt.sin())
    }
    /// How much of what flies about is still there: in the end it goes with the chicks.
    fn there(&self) -> f32 {
        match self.scene {
            Scene::Leave => smooth(1.45, 1.05, self.t),
            Scene::Gone => self.hud.shown,
            _ => 1.0,
        }
    }
    /// How clear a shadow the rope throws. In loops it throws none of its own: it would be a dark smudge.
    fn shade(&self) -> f32 {
        let shade = self.taken.map_or(1.0, |q| q.shade);
        match self.way {
            _ if self.scene == Scene::Gone => 0.0,
            Way::None | Way::Beak(_) | Way::Own(_) => 0.0,
            Way::Swung(_) => self.taken.map_or(1.0, |q| lerp(shade, 1.0, smooth(0.5 * q.len, q.len, self.t - q.since))),
            Way::Loose => 1.0,
            Way::Thrown(u) => smooth(0.45, 1.0, u),
            Way::Reeled(u) | Way::Coil(u) => smooth(0.5, 0.0, u) * shade,
        }
    }
    /// The board as it is held up now: its sticks end in the wings of the chicks that hold them. Put away it vanishes behind its
    /// back, and that is in the air already when somebody presses to go on.
    fn lifted(&self) -> Raised {
        let k = &self.shot.kids;
        let hands = self.raised.hands.map(|_| if self.last == Some(End::Hug) { [k[0].tip(1), k[1].tip(0)] } else { [k[0].tip(0), k[1].tip(1)] }.map(|p| self.flat(p)));
        let up = if matches!(self.scene, Scene::End(_)) { 0.0 } else { self.shot.pose.at.y.max(0.0) };
        Raised { at: self.raised.at + Vec2::Y * up, hands, ..self.raised }
    }
    /// Between them there is nothing to be seen; but from their first picture on, while the rope goes round and while a three, two,
    /// one is called, a press there is a jump, and not one on what lies behind. As soon as they do not play it lets go: when the hand
    /// has left, when the rope has been waiting for a while (for fingers at once: they want to move the page), when the round is
    /// over (but for the one beat in which a hand is still in the swing of it).
    fn keeps(&self) -> bool {
        let p = &self.people;
        match self.scene {
            _ if p.with_keys() || !p.there() || p.air.is_some() => false,
            Scene::Enter => true,
            Scene::Play => self.rules.st() == St::Run || p.count.is_some() || !p.held && !self.hud.fingers && p.waited() < people::READY,
            Scene::End(_) => self.now < p.mute,
            _ => false,
        }
    }
    /// Fingers do not hover, and come down where they hide nothing: below its feet, when it has been put down in the middle of the screen.
    /// There a press is a jump as well, down to the edge of the screen; and so is the very first one, or the next after a trip, for that is
    /// what the sign asks for. The board asks for one more at the end of a round, as long as it is held up. But when nobody has pressed for
    /// so long they may want to move the page.
    fn beneath(&self) -> bool {
        let p = &self.people;
        self.hud.fingers && self.hud.below > 0.0 && !p.with_keys() && p.air.is_none() && match self.scene {
            Scene::Enter => true,
            Scene::Play => p.count.is_some() || !p.held && p.waited() < people::ASKED,
            Scene::End(e) => self.t < e.board() + people::ASKED,
            _ => false,
        }
    }
    /// And then there is the one spot on which a hand still rests that has just pressed, wherever that is. It may be on the sign or on the
    /// board, and those are gone as soon as the rope goes round: the next press there is a jump as well. And people press once more before
    /// they have seen that it is over, or twice where once would do.
    fn rests(&self) -> Option<Vec2> {
        let p = &self.people;
        let on = match self.scene {
            Scene::Enter | Scene::Play | Scene::End(_) => p.there() && !p.with_keys(),
            Scene::Leave => self.t < 1.0,
            _ => false,
        };
        p.rests.filter(|_| on).map(|r| r.0)
    }
}

/// The nearest place where all of them are on the screen, or as much of them as there can be, with all that comes up over their
/// heads. Its feet stay on the line where they are: but for a chick that would be cut off nobody has to move, and down only if
/// there is no room up there.
fn place(c: &Ctx) -> Vec2 {
    let (a, u) = (c.area, c.full());
    let (side, x) = (REACH * u, c.spot.x - a.x);
    let x = if 2.0 * side < a.w { x.clamp(side, a.w - side) } else { 0.5 * a.w };
    Vec2::new(a.x + x, c.spot.y.max(a.y + TALL * u).min(a.y + a.h))
}

impl Act for Rope {
    fn name(&self) -> &'static str {
        "rope"
    }
    fn bare(&self) -> bool {
        true
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.scene == Scene::New {
            self.begin(c);
        }
        self.t += c.dt;
        let ms = c.dt as f64 * 1000.0;
        self.now += ms;
        if ms > 120.0 {
            // The computer stood still: so did the rope.
            self.rules.shift(ms - 16.7);
        }
        let heard = c.cues.len();
        self.hud.hands(c);
        if self.game {
            self.input(c);
        }
        self.turn(c);
        if let Some(f) = self.flow(c) {
            // It stands there as it stood: whatever comes next begins from there.
            *c.pose = self.shot.pose;
            return f;
        }
        self.show(c);
        let on = self.game && matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_));
        self.band.step(c.dt, on && c.memory.record == c.now.date(), c.pose);
        if self.staged() {
            // The page may have got narrower or lower, or another screen is there now.
            c.stand(place(c));
        }
        self.sounds(c);
        self.after(c);
        if self.people.air.is_some() {
            // Whoever is there after all has other things to do than to listen.
            c.cues.truncate(heard);
        }
        Flow::Stay
    }
    /// Something from the menu begins in the middle of a game: the chicks run for it, behind the duck, and the rope with them.
    fn pack(&mut self, dt: f32) -> bool {
        const LONG: f32 = 0.30;
        const HAS_IT: f32 = 0.16;
        // So much of that time its end needs to get into the wing.
        const PICKS: f32 = 0.45;
        if !self.game {
            return self.put_away(dt);
        }
        if self.scene != Scene::Gone {
            if !self.staged() || self.shot.kids.iter().all(chicks::hides) {
                return false;
            }
            self.go(Scene::Gone, 0.0);
            let (hand, line) = (self.shot.kids[0].tip(0), &mut self.shot.line);
            if self.way == Way::Loose && !self.held[0] && hand.distance(line[rope::N - 1]) < hand.distance(line[0]) {
                // It takes it by the end that is nearer.
                line.reverse();
            }
            self.gone = Some(self.shot);
            (self.blur, self.taken, self.sums) = (0.0, None, false);
            self.hud.packs();
        }
        self.comes_off(dt);
        let Some(from) = &self.gone else { return false };
        self.t += dt;
        let u = (self.t / LONG).min(1.0);
        self.hud.shown = self.hud.shown.min(1.0 - smooth(0.4, 1.0, u));
        self.hud.step(dt);
        self.stage.step(dt);
        self.band.step(dt, false, &from.pose);
        for (who, k) in self.shot.kids.iter_mut().enumerate() {
            let was = from.kids[who];
            *k = was.mix(&chicks::hurries(who, was.at.x, u, self.t), smooth(0.0, 0.3, u));
        }
        // It goes ahead of the chick that has it. So behind the duck it is upright, and close: it would come out on the other side else.
        for (is, to) in self.sign.iter_mut().zip([0.0, TUCKED]) {
            glide(is, to, 0.06, dt);
        }
        if self.way != Way::None && self.slips.is_none() {
            // (From where it was, or from the ground, if it had to come off the duck first. All of it is in the wing of 叽叽 before
            // that runs round the duck: it would be drawn across its belly else.)
            let (line, since) = self.taken.map_or((from.line, 0.0), |q| (q.from, q.since));
            let u = ((self.t - since) / (HAS_IT - since)).min(1.0);
            let u = stage::PICKS * (u / PICKS).min(1.0) + (1.0 - stage::PICKS) * part(PICKS, 1.0, u);
            (self.way, self.look.long) = (Way::Reeled(u), rope::long(&line));
            self.shot.line = stage::reeled(self.shot.kids[0].tip(0), &line, u);
        }
        self.t < LONG
    }
    fn firm(&self) -> bool {
        self.game && self.scene != Scene::Home
    }
    fn busy(&self) -> bool {
        self.staged() || self.scene == Scene::Walk
    }
    fn room(&self) -> Room {
        let room = Room { down: if self.hud.fingers { ROOM.down.max(self.hud.below) } else { ROOM.down }, ..ROOM };
        match self.scene {
            // Up it goes; and the board is held up there, until it has sunk again, and until the hand has gone that has pressed up there.
            Scene::End(_) => Room { up: TALL, ..room },
            _ if self.staged() && (self.hud.boards() || self.rests().is_some_and(|at| at.y > ROOM.up - self.people.palm)) => Room { up: TALL, ..room },
            _ if self.staged() => room,
            _ => Room { up: 2.95, ..Room::default() },
        }
    }
    fn stage(&self) -> Option<Vec2> {
        self.game.then_some(Vec2::new(2.0 * REACH, TALL))
    }
    fn cross(&self) -> Option<Vec2> {
        self.space().then(|| self.hud.cross())
    }
    fn grips(&self) -> bool {
        self.keeps()
    }
    /// A jump would do something.
    fn space(&self) -> bool {
        self.game && matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_))
    }
    fn written(&self) -> [&str; 3] {
        self.hud.written()
    }
    fn news(&mut self, words: &str) -> bool {
        // (At the end of a round nobody has a wing free for a sign.)
        matches!(self.scene, Scene::Enter | Scene::Play) && self.hud.tell(words)
    }
    /// All that can be hit here is part of the game: whoever is on it, what they hold, and what is between them.
    fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
        self.staged()
    }
    fn movable(&self) -> bool {
        !self.staged()
    }
    fn pace(&self) -> f32 {
        // The count is there to be read: then it is as quiet as any other moment.
        let read = matches!(self.scene, Scene::End(e) if self.t > e.board() + 1.5);
        if self.game && !self.people.calm() && !read || self.solo.busy() { 60.0 } else { 30.0 }
    }
    fn tilt(&self) -> f32 {
        self.tilt
    }
    fn crown(&self, p: &Pose) -> f32 {
        if self.staged() { self.crown } else { 2.05 + p.at.y }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.peak.set((cam.y - rig.peak()) / cam.unit);
        if self.staged() {
            for (who, k) in self.shot.kids.iter().enumerate() {
                if !chicks::hides(k) {
                    self.seat(who, k, rig).draw(rig, cam);
                }
            }
        }
        if self.way != Way::None {
            self.drawn.set(self.tied(rig, cam));
            rope::draw(&self.drawn.get(), &self.look, rig, cam);
        }
        self.trimmings(rig, cam);
        self.band.draw(rig, cam);
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        if !self.staged() {
            return;
        }
        rope::streak(c, cam, &self.trail, self.look.blurred(), 0.45 * self.blur, false);
        // Whatever is held up is behind all of them: it comes up from there, and hides nobody's face.
        self.hud.board(c, cam, &self.lifted());
        let k = &self.shot.kids[1];
        if !chicks::hides(k) {
            let [lean, size, _] = self.sign;
            self.hud.sign(c, cam, cam.at(k.tip(0)), lean, size);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if !self.staged() {
            return;
        }
        // Thinner in front: its face has to be seen.
        rope::streak(c, cam, &self.trail, self.look.blurred(), 0.28 * self.blur, true);
        if matches!(self.scene, Scene::End(_)) && self.hud.board.is_none() {
            Hud::board_comes(cam, Vec2::new(0.0, 2.05 + UP));
        }
        self.hud.front(c, cam);
        let u = cam.unit;
        if self.keeps() {
            stage::keeps(c, cam);
            // The count and what stands beside it are part of it, down to its head.
            for (mid, half) in self.hud.spots(u, self.peak.get()).into_iter().flatten() {
                catches(c, Hud::spot(cam, mid), half * u, |_| 1.0);
            }
        }
        if self.beneath() {
            let deep = self.hud.below * 0.5;
            strip_catches(c, Hud::spot(cam, -Vec2::Y * deep), Vec2::new(stage::REACH, deep) * u);
        }
        if let Some(at) = self.rests() {
            catches(c, Hud::spot(cam, at), Vec2::splat(self.people.palm * u), round);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if !self.staged() {
            return;
        }
        let there = self.there();
        self.stage.floor.lay(c, body, cam, &|c, cam| {
            for k in &self.shot.kids {
                // (Behind the duck there is the shade of the duck.)
                let shows = there * smooth(-1.02, -0.70, k.at.z);
                stage::shadow(c, cam, self.tilt, k.at, 0.42, shows);
            }
            let open = self.shade();
            if open > 0.0 {
                rope::shadow(c, cam, &self.drawn.get(), 0.20 * open);
            }
            self.stage.draw(c, cam, false, there);
        });
        self.hud.over(c, body, cam, self.peak.get());
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.staged() {
            self.stage.draw(c, cam, true, self.there());
        }
        if self.scene == Scene::Alone && self.solo.shade() > 0.0 {
            rope::shadow(c, cam, &self.solo.line.get(), 0.18 * self.solo.shade());
        }
    }
}
