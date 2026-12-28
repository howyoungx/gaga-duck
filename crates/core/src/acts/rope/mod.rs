//! Skipping: a game for two, or just for itself.
//!
//! rules.rs knows when the rope comes and what counts, people.rs what people do about it. duck.rs and chicks.rs know how
//! the three of them move, stage.rs what lies about on the cloth, beat.rs what is heard and when, ends.rs how a round
//! ends, alone.rs how the duck practises when nobody looks. Here is the order of things.
use super::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::hud::Hud;
use crate::lines::Say;
use crate::mood::Care;
use crate::pet::{Ask, Means};
use crate::pose::Pose;
use crate::props::chick::{Chick, Eyes, ACHOO, SNEEZE};
use crate::props::headband::Headband;
use crate::props::rope::{self, swing, Line, Look, Loose, Swing};
use crate::rig::{Cam, Region, Rig, TILT};
use crate::synth::Sound;
use crate::util::{glide, lerp};
use beat::{cue, fast, read, strike, tone, Beat, Note};
use chicks::{side, Lids, FAR, POST};
use duck::{Body, Moment, TRICKS};
use ends::End;
use glam::{Vec2, Vec3};
use people::People;
use rules::{Ev, How, Rules, St, FULL, REST, WAVES};
use stage::{arc, ring, smooth, Stage, H, HALF, MID, ROOM};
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
const SWING: Swing = Swing { high: 1.24 * H, deep: 0.52 * H, ahead: 0.35 };
/// How far the camera looks down onto the stage.
const DOWN: f32 = 0.21;
/// The chicks need so long to bring the rope.
const ENTER: f32 = 0.95;
const LEAVE: f32 = 1.75;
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
    /// Waddles to a place where the whole stage is on the screen.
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
    look: Look,
    way: Way,
    shot: Shot,
    /// The rope as it was drawn: what hangs on the duck is only known once the duck is bent.
    drawn: Cell<Line>,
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
        r.a = if e == End::Hug { TAU } else { ANKLES };
        r.shot.kids = [0, 1].map(|i| chicks::turn(i, r.a));
        r.shot.line = swing([r.shot.kids[0].tip(0), r.shot.kids[1].tip(1)], r.a, SWING);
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
        let kids = [0, 1].map(|i| chicks::runs(i, side(i) * FAR, -side(i), 0.0, 3.0));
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
            look: Look::default(),
            way: Way::None,
            shot: Shot { pose: Pose::default(), kids, line },
            drawn: Cell::new(line),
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
    /// On the cloth?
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
    /// Off to the stage, or the stage comes here.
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
        self.hud.lift(false);
        (self.hud.best, self.hud.gold) = (self.best, false);
        self.hud.note.clear();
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
            Scene::Enter if self.t >= ENTER => {
                c.tell(Say::RopeReady);
                c.bubble.or_not();
                self.go(Scene::Play, 0.12);
            }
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
        if !matches!(self.scene, Scene::End(_)) && self.rules.n > 0 && self.people.air.is_none() {
            self.pay(c);
            self.rise();
            if !c.world.hush {
                c.tell(self.verdict());
            }
        }
        self.hud.lift(false);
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
        if e != End::Hug {
            self.hud.note.clear();
        }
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
                self.stage.halo(c.rng);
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
        match n {
            10 => self.tell_all("热身鸭！", 1.6),
            30 => self.tell_all("弹簧鸭！", 1.6),
            50 => self.tell_all("风火鸭！", 1.6),
            FULL => self.tell_all("鸭中豪杰！", End::Hug.board()),
            200 => self.tell_all("鸭仙！", 9.0),
            _ => {}
        }
        if self.best >= 10 {
            if self.close_to_best() {
                self.tell_all(&format!("还差 {}", self.best - n), 9.0);
            } else if n == self.best {
                self.tell_all("平了！", 9.0);
            } else if n == self.best + 1 {
                self.tell_all("新纪录！", 2.5);
                self.hud.gold = true;
                self.cheer = 0.9;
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

    /// 叽叽 brings the rope and throws the other end across to 喳喳.
    fn enter(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let t = self.t;
        self.hud.spread(t / 0.26);
        for (who, k) in kids.iter_mut().enumerate() {
            // Not before the card is rolled out as far as there.
            let (from, to) = [(0.09, 0.47), (0.15, 0.57)][who];
            let u = ((t - from) / (to - from)).clamp(0.0, 1.0);
            let m = side(who);
            let run = chicks::runs(who, m * lerp(FAR, POST, u * (2.0 - u)), -m, t, 3.6);
            *k = run.mix(&chicks::turn(who, TAU - REST as f32), smooth(to - 0.08, to + 0.10, t));
        }
        // It winds up, throws, and looks after it.
        let throw = smooth(0.30, 0.42, t) * smooth(0.62, 0.50, t);
        kids[0].wing[0] += 0.9 * throw;
        kids[0].pitch += 0.25 * ring(t - 0.44, 1.6, 6.0);
        // The other one jumps for it.
        kids[1].wing[1] += 0.8 * smooth(0.5, 0.62, t) * smooth(0.95, 0.75, t);
        chicks::hops(&mut kids[1], 0.16, (t - 0.62) / 0.24);
        self.way = Way::Thrown(smooth(0.42, 0.78, t) * 0.4 + 0.6 * ((t - 0.42) / 0.36).clamp(0.0, 1.0));
        let m = Moment { rope: TAU - REST as f32, ..Moment::default() };
        self.body.rise(None, c.soft, c.dt);
        self.body.pose(c.pose, &m, c.dt);
        // The duck looks from one to the other.
        let to = lerp(-1.0, 1.0, smooth(0.40, 0.72, t)) * smooth(0.02, 0.15, t) * smooth(0.98, 0.84, t);
        c.pose.head.y = 0.55 * to;
        c.pose.face.look[0] = to;
        c.pose.head.x = 0.16 * arc((t - 0.42) / 0.34);
        c.pose.face.smile = 0.9;
        c.pose.beak = 0.35 * smooth(0.2, 0.4, t);
        const HEARD: &[Note] = &[
            (0.12, Sound::Peep, 1.0, 0.45, -0.6),
            (0.26, Sound::Peep, 1.189, 0.45, 0.6),
            (0.40, Sound::Whoosh, 1.0, 0.30, 0.0),
            (0.80, Sound::Peep, 1.33, 0.45, 0.6),
            (0.86, Sound::Tick, 0.9, 0.7, 0.0),
        ];
        read(c, t, HEARD);
    }

    fn play(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        self.hud.spread(1.0);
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
            self.stage.call(self.people.with_keys());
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
        let p = &mut *c.pose;
        duck::startled(p, k * smooth(0.6, 0.3, t));
        p.pitch = -0.36 * ring(t, 1.1, 1.6) * k - 0.10 * k;
        p.roll += 0.16 * ring(t, 1.7, 1.5);
        for i in 0..2 {
            let a = t * 26.0 + i as f32 * PI;
            p.wing[i].raise = lerp(p.wing[i].raise, 1.35 + 0.55 * a.sin(), k);
            p.wing[i].swing = 0.7 * a.cos() * k;
        }
        p.foot[0].at += Vec3::new(0.05, 0.12 * arc((t - 0.10) / 0.22), 0.16 * smooth(0.10, 0.30, t)) * k;
        p.foot[1].at.y += 0.09 * arc((t - 0.36) / 0.20) * k;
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
    }
    /// All look round: was that you?
    fn quacked(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let Some((who, was)) = self.quack else { return };
        let t = was + c.dt;
        self.quack = (t < 0.7).then_some((who, t));
        if was < 0.0 && t >= 0.0 {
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
    /// What a fast rope leaves in the eye.
    fn streaks(&mut self, c: &mut Ctx, on: bool) {
        let k = &self.shot.kids;
        let ends = [k[0].tip(0), k[1].tip(1)];
        let at = |ago: f64| self.rules.angle(self.now - ago) as f32 + self.off;
        let speed = if on { (at(0.0) - at(12.0)) / 0.012 / TAU } else { 0.0 };
        glide(&mut self.blur, if on { smooth(1.15, 1.9, speed) } else { 0.0 }, 0.015, c.dt);
        self.trail.clear();
        if self.blur > 0.03 && on {
            let how = self.round_it();
            self.trail.extend([45.0, 34.0, 23.0, 12.0, 0.0].map(|ago| swing(ends, at(ago), how)));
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

    fn leave(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        let t = self.t;
        // It rolls up behind them.
        self.hud.spread((1.62 - t) / 0.36);
        self.body.rise(None, c.soft, c.dt);
        glide(&mut self.body.puff, 0.0, 0.5, c.dt);
        self.body.pose(c.pose, &Moment { rope: TAU - REST as f32, ..Moment::default() }, c.dt);
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let from = 0.86 + 0.06 * who as f32;
            let u = ((t - from) / 0.72).max(0.0);
            let run = chicks::runs(who, m * lerp(POST, FAR, u * u * 0.4 + u * 0.6), m, t, 3.0);
            *k = chicks::stands(who, m * POST).bow(t).mix(&run, smooth(from - 0.06, from + 0.10, t));
        }
        if t >= 1.35 {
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
        let k = smooth(0.55, 0.75, t) * smooth(1.65, 1.4, t);
        let w = &mut c.pose.wing[0];
        (w.raise, w.swing) = (lerp(w.raise, 1.30 + 0.38 * (t * TAU * 2.6).sin(), k), lerp(w.swing, -0.35, k));
        c.pose.head.z += 0.10 * k;
        c.pose.face.smile = 0.8;
        glide(&mut self.look.gold, 0.0, 0.2, c.dt);
        glide(&mut self.look.rainbow, 0.0, 0.2, c.dt);
    }

    /// What goes on by itself: notes, hearts, dust.
    fn after(&mut self, c: &mut Ctx) {
        self.hud.keys = (c.means != Means::Touch).then_some(self.people.keys);
        // (On a page it need not be pressed first.)
        self.hud.about = [if c.means == Means::Desk { "点这里，就能用空格跳" } else { "也能跳" }, "按空格跳"];
        (self.hud.hint, self.hud.calls) = (self.prompt(c), self.people.count.is_some());
        self.hud.touch(c.letters, c.unit);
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

/// The nearest place where the whole stage is on the screen, or as much of it as there can be.
fn place(c: &Ctx) -> Vec2 {
    let (a, u) = (c.area, c.full());
    let fit = |x: f32, lo: f32, hi: f32| if lo < hi { x.clamp(lo, hi) } else { 0.5 * (lo + hi) };
    let (side, up, down) = ((HALF.x + 0.05) * u, (MID.y + HALF.y + 0.05) * u, (HALF.y - MID.y + 0.03) * u);
    Vec2::new(fit(c.spot.x, a.x + side, a.x + a.w - side), fit(c.spot.y, a.y + up, a.y + a.h - down))
}

impl Act for Rope {
    fn name(&self) -> &'static str {
        "rope"
    }
    fn bare(&self) -> bool {
        true
    }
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
    /// Something from the menu begins in the middle of a game: the chicks run for it, and the stage goes with them.
    fn pack(&mut self, dt: f32) -> bool {
        const LONG: f32 = 0.30;
        if !self.game {
            return self.put_away(dt);
        }
        if self.scene != Scene::Gone {
            if !self.staged() || self.hud.shown < 0.05 {
                return false;
            }
            self.go(Scene::Gone, 0.0);
            self.gone = Some(self.shot);
            self.hud.lift(true);
            (self.blur, self.taken) = (0.0, None);
        }
        self.comes_off(dt);
        let Some(from) = &self.gone else { return false };
        self.t += dt;
        let u = (self.t / LONG).min(1.0);
        self.hud.spread(1.0 - u);
        self.hud.step(dt);
        self.stage.step(dt);
        self.band.step(dt, false, &from.pose);
        for (who, k) in self.shot.kids.iter_mut().enumerate() {
            let m = side(who);
            let was = from.kids[who];
            *k = was.mix(&chicks::runs(who, lerp(was.at.x, m * FAR, u), m, self.t, 5.0), smooth(0.0, 0.3, u));
        }
        if self.way != Way::None && self.slips.is_none() {
            // (From where it was, or from the ground, if it had to come off the duck first.)
            let (line, since) = self.taken.map_or((from.line, 0.0), |q| (q.from, q.since));
            let u = ((self.t - since) / (LONG - since)).min(1.0);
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
        if self.staged() { ROOM } else { Room { up: 2.95, ..Room::default() } }
    }
    fn stage(&self) -> Option<Vec2> {
        self.game.then_some(Vec2::new(2.0 * ROOM.left, 2.0 * HALF.y + 0.12))
    }
    /// The whole card is there, and a jump would do something.
    fn space(&self) -> bool {
        self.game && matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_))
    }
    fn written(&self) -> [&str; 3] {
        self.hud.written()
    }
    fn news(&mut self, words: &str) -> bool {
        // (Not when all is just being rolled up.)
        self.space() && self.hud.tell(words)
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.staged() && stage::holds(at)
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
    fn casts(&self) -> bool {
        !self.staged()
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.staged() {
            for (who, k) in self.shot.kids.iter().enumerate() {
                if k.at.x.abs() < FAR - 0.1 {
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
        let shown = self.hud.laid();
        self.hud.behind(c, cam);
        self.stage.clouds(c, cam, self.a, self.hud.shown);
        self.hud.roll(c, cam);
        if self.scene != Scene::Gone {
            let p = &self.shot.pose;
            stage::shadow(c, cam, self.tilt, p.at.x, 0.0, p.at.y, self.breadth());
        }
        for k in &self.shot.kids {
            stage::shadow(c, cam, self.tilt, k.at.x, k.at.z, k.at.y, 0.42);
        }
        // In loops it throws no shadow of its own: it would be a dark smudge.
        let shade = self.taken.map_or(1.0, |q| q.shade);
        let open = match self.way {
            _ if self.scene == Scene::Gone => 0.0,
            Way::None | Way::Beak(_) | Way::Own(_) => 0.0,
            Way::Swung(_) => self.taken.map_or(1.0, |q| lerp(shade, 1.0, smooth(0.5 * q.len, q.len, self.t - q.since))),
            Way::Loose => 1.0,
            Way::Thrown(u) => smooth(0.45, 1.0, u),
            Way::Reeled(u) | Way::Coil(u) => smooth(0.5, 0.0, u) * shade,
        };
        if open > 0.0 {
            rope::shadow(c, cam, &self.drawn.get(), 0.20 * open);
        }
        rope::streak(c, cam, &self.trail, self.look.blurred(), 0.45 * self.blur, false);
        self.stage.draw(c, cam, false, shown);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if !self.staged() {
            return;
        }
        let shown = self.hud.laid();
        // Thinner in front: its face has to be seen.
        rope::streak(c, cam, &self.trail, self.look.blurred(), 0.28 * self.blur, true);
        self.stage.draw(c, cam, true, shown);
        self.hud.front(c, cam);
        stage::edge(c, cam);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.scene == Scene::Alone && self.solo.shade() > 0.0 {
            rope::shadow(c, cam, &self.solo.line.get(), 0.18 * self.solo.shade());
        }
    }
}
