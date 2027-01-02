//! What it does: one act at a time. An act writes a pose for every moment; the rest (life, hand, springs) is added to it.
use crate::brain::Wish;
use crate::bubble::Bubble;
use crate::canvas::Canvas;
use crate::fx::Fx;
use crate::grow::{body, Desk};
use crate::hand::{Hand, Hold};
use crate::lines::Say;
use crate::memory::Memory;
use crate::mood::Mood;
use crate::pet::{full, Area, Ask, Means, Settings, World};
use crate::pose::Pose;
use crate::reach::Reach;
use crate::rig::{Cam, Dot, Region, Rig};
use crate::soft::Soft;
use crate::synth::{Cue, Sound};
use crate::town::{card::Slip, guest::Guest};
use crate::util::{Bags, Now, Rng};
use glam::{Vec2, Vec3};

pub mod account;
pub mod aide;
pub mod away;
pub mod big;
pub mod brood;
pub mod care;
pub mod carry;
pub mod catch;
pub mod ceiling;
#[cfg(not(target_arch = "wasm32"))]
pub mod claw;
pub mod daily;
pub mod deliver;
pub mod descend;
pub mod edge;
pub mod feed;
pub mod follow;
pub mod gesture;
pub mod gloom;
pub mod guests;
pub mod habit;
pub mod here;
pub mod idle;
pub mod keeps;
pub mod keepy;
pub mod keys;
pub mod leap;
pub mod meet;
pub mod molt;
pub mod notebook;
pub mod plate;
pub mod pond;
pub mod post;
pub mod react;
pub mod recall;
pub mod rope;
pub mod show;
pub mod sign;
pub mod skill;
pub mod sleep;
pub mod together;
pub mod trip;
pub mod visit;
pub mod walk;
pub mod weather;
pub mod year;

/// All an act may read and move.
pub struct Ctx<'a> {
    pub dt: f32,
    /// Seconds since this act began.
    pub t: f32,
    /// Starts as `Pose::default()` every time; what is written here is glided to when the act has just begun.
    pub pose: &'a mut Pose,
    /// What it looked like a moment ago: an act that takes its time begins from there.
    pub was: Pose,
    /// The same without what breath, fingers and springs had added to it: for an act that holds still, and for one that begins
    /// under somebody's hand. They will be added again.
    pub plain: Pose,
    pub soft: &'a mut Soft,
    pub mood: &'a mut Mood,
    pub memory: &'a mut Memory,
    pub fx: &'a mut Fx,
    /// The cloud over its head and the puddle: `c.sky.want(...)` in every step; else it clears up.
    pub sky: &'a mut weather::Weather,
    /// The calendar beside it, while the year turns.
    pub year: &'a mut Option<year::Year>,
    /// What acts leave there for its corner and its album (grow/mod.rs).
    pub desk: &'a mut Desk,
    /// What the assistant of the page is at (aide.rs).
    pub aide: &'a mut aide::Order,
    pub rng: &'a mut Rng,
    /// Shuffled bags, so that nothing comes twice in a row: `let k = c.bags.draw("cheek", 3, c.rng)`.
    pub bags: &'a mut Bags,
    pub cues: &'a mut Vec<Cue>,
    /// Things only the program around us can do.
    pub asks: &'a mut Vec<Ask>,
    pub settings: &'a Settings,
    /// What people have in their hands.
    pub means: Means,
    pub world: World,
    /// Its windows are taken away: nobody sees it.
    pub hidden: bool,
    /// Seconds the program had not been running when it was started.
    pub off: f64,
    /// It should be in bed now.
    pub night: bool,
    /// People want something from it that has to wait until it is out of bed.
    pub called: bool,
    /// Its menu is open.
    pub menu: bool,
    /// Quiet company, for brood.rs: so many seconds are left. Some(0.0): time is up, but nobody is there to see what is
    /// in the egg, so it sits on. None while it sits on it: now the egg opens, and then the act is over.
    pub brooding: Option<f64>,
    /// The last hours have just come over it (gloom.rs, `Pines`): meanwhile it takes up no little things.
    pub pines: bool,
    pub now: Now,
    /// Where it stands on the desktop (pixels), the free space there, and pixels per duck unit.
    pub spot: Vec2,
    /// Where people last put it down. An act that ends somewhere for good writes its place here.
    pub home: &'a mut Vec2,
    pub area: Area,
    /// All the screens.
    pub areas: &'a [Area],
    pub unit: f32,
    /// The scale of the smallest letters on a page (see `Pet::letters`).
    pub letters: f32,
    /// There is no taskbar below it that has to stay free (see `Pet::hangs`).
    pub hangs: bool,
    /// Moves it over the desktop: duck units for this moment, y down.
    pub walk: &'a mut Vec2,
    /// It ran into the edge of the screen, which pushes it back this way (duck units, y down; zero: free).
    pub wall: Vec2,
    pub hand: &'a Hand,
    /// Fingers just let go of the duck: what they held, and how far it was pulled (0 to 1). For firm acts;
    /// the others are ended by a reaction (react.rs).
    pub poke: Option<(Region, f32)>,
    /// Presses that this act asked for (see `Act::wants`), in the order they came.
    pub touches: &'a [Touch],
    /// Its skin as people see it: for what they draw on it (see `together::ink`).
    pub skin: Skin<'a>,
    pub bubble: &'a mut Bubble,
    /// The sign it holds up for people.
    pub sign: &'a mut Option<sign::Held>,
    /// What a deed leaves for its mark (together/mark.rs, `Near::keeps`).
    pub keeps: &'a mut Keeps,
    /// A second duck beside it (acts/visit/, town/guest.rs), and the slip that goes home with that.
    pub guest: &'a mut Option<Guest>,
    pub slip: &'a mut Option<Slip>,
}

/// Something that is only kept in memory, never on disk, whatever it is: what people have drawn on it, say.
pub type Keeps = Option<std::rc::Rc<dyn std::any::Any>>;

/// Its skin as it is in the last picture.
#[derive(Clone, Copy)]
pub struct Skin<'a> {
    pub(crate) rig: &'a Rig,
    /// Into that picture.
    pub(crate) cam: Cam,
}
impl Skin<'_> {
    /// The dot of its skin that is seen at this place of the stage. None: something else is seen there.
    pub fn dot(&self, on: Vec2) -> Option<Dot> {
        self.rig.dot(Vec2::new(self.cam.x + on.x * self.cam.unit, self.cam.y - on.y * self.cam.unit))
    }
    /// Where that dot is now.
    pub fn stands(&self, d: &Dot) -> Vec3 {
        self.rig.stands(d, &self.cam).0
    }
}

/// A press the act has asked for. Places are on the stage: duck units from the spot it stands on, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down(Vec2),
    Move(Vec2),
    Up(Vec2),
    /// The hand is gone in the middle of a press, and nobody knows where it has let go: another window took it, or something else cut in. An
    /// `Up` comes right after this, for whoever only has to let go.
    Lost,
    /// The wheel was turned here, by so many notches: up is more than zero (see `Act::rolls`).
    Roll(Vec2, f32),
    /// The space bar, if somebody has a keyboard on us.
    Key,
    /// While it is away: what people did about it (`Wish::{Call, Write, Snack, Lamp}`), and its answer to a call.
    Pond(Wish, Option<Say>),
    /// It is just leaving, and somebody asks it to stay.
    Stay,
    /// The menu was opened: a game waits meanwhile.
    Away,
    /// The menu is closed again, whatever was chosen there: a game goes on.
    Back,
    /// For so many seconds nobody has seen a picture of it, and that was more than one: people were in another window, or the
    /// computer slept. A game waits, and goes on as it does after the menu once this does not come any more.
    Gap(f32),
    /// It hides behind the edge of the screen, or is coming out of its shell, and something waits for which there is no
    /// room there: its bed, a meal.
    Out,
    /// People send its guest home (`id::HOME`).
    Home,
    /// It has put its sign away for this, and they have had enough of that: it does not take it out again.
    Bare,
}

/// Between the closing of the menu and the "three" of a game (seconds).
pub const BREATH: f32 = 0.3;
/// Nobody has seen a game for so long: it is over. (Till then it is as it was left, whenever they come back.)
pub const LOST: f32 = 1800.0;

impl Ctx<'_> {
    /// Is this place (desktop pixels) on a screen? One may have been unplugged since.
    pub fn on_screen(&self, p: Vec2) -> bool {
        self.areas.iter().any(|a| a.holds(p))
    }
    /// So far it is from its spot to the edge of its screen on this side (1: the right of the picture, -1: the left; duck
    /// units). A scene that goes further would lose half a face there: on a phone, say.
    pub fn free(&self, side: f32) -> f32 {
        let (a, x) = (self.area, self.spot.x);
        let far = if side > 0.0 { a.x + a.w - x } else { x - a.x };
        far / self.full()
    }
    /// `unit`, once it has grown (or shrunk) to its size on this screen: with that a scene measures whether there is room
    /// for it. On the web page everything is smaller in the games, and it is still on its way there when they begin.
    pub fn full(&self) -> f32 {
        full(self.settings, &self.area, body::size(&self.memory.grow))
    }
    /// The side (1: the right of the picture, -1: the left) for a scene that reaches so far on that side, and so far on the
    /// other one (duck units): the one on which more of it is on the screen. If that makes no difference, chance decides.
    pub fn side(&mut self, own: f32, other: f32) -> f32 {
        let lacks = |s: f32| (own - self.free(s)).max(0.0) + (other - self.free(-s)).max(0.0);
        let more = lacks(-1.0) - lacks(1.0);
        if more.abs() < 0.02 { self.rng.sign() } else { more.signum() }
    }
    /// The stage it is on belongs there (desktop pixels). When the screen has become another one it is there at once; the last
    /// bit it glides.
    pub fn stand(&mut self, at: Vec2) {
        let way = (at - self.spot) / self.unit;
        *self.walk += way - way.clamp_length_max(0.1) * (-self.dt * 7.0).exp();
    }
    /// Three, two, one, `beat` seconds each: which of them begins now, and what is heard of it. The count was at `was`, and is
    /// at `t`.
    pub fn count_in(&mut self, was: f32, t: f32, beat: f32) -> Option<&'static str> {
        let k = (0..3).find(|k| t >= *k as f32 * beat && was < *k as f32 * beat)?;
        for (pitch, pan) in [(0.84, -0.6), (1.0, 0.6)] {
            self.cues.push(Cue { pan, ..Cue::new(Sound::Peep, pitch * [1.0, 1.06, 1.12][k], 0.45) });
        }
        self.sound(Sound::Tick, 1.2 + 0.1 * k as f32, 0.5);
        // What it has said about waiting is no longer true.
        self.bubble.hush();
        Some(["3", "2", "1"][k])
    }
    /// Says a few words in a bubble. A new line replaces the old one.
    pub fn say(&mut self, words: &str) {
        self.bubble.say(words);
    }
    /// Says one of its lines for the occasion.
    pub fn tell(&mut self, s: Say) {
        crate::lines::tell(s, self.bubble, self.bags, self.rng);
    }
    /// Its belly says this, and not its beak: on this side of it (1: the right of the picture, -1: the left) if there is room for that on
    /// the screen, else on the other one, else close to what is drawn on it, else before its feet.
    pub fn mutter(&mut self, words: &str, side: f32) {
        // (It may stand a little beside its spot, where that is near the edge of the screen.)
        let spot = self.spot + Vec2::X * self.was.at.x * self.unit;
        self.bubble.mutter(words, crate::bubble::beside(words, side, self.area, spot, self.unit * self.was.size, self.letters));
    }
    #[inline(never)]
    pub fn sound(&mut self, sound: Sound, pitch: f32, gain: f32) {
        self.cues.push(Cue::new(sound, pitch, gain));
    }
    /// What is heard in a film, and when: seconds, sound, pitch, gain. The film was at `before`, and is at `now`.
    #[inline(never)]
    pub fn score(&mut self, before: f32, now: f32, notes: &[(f32, Sound, f32, f32)]) {
        for &(at, sound, pitch, gain) in notes {
            if now >= at && before < at {
                self.sound(sound, pitch, gain);
            }
        }
    }
    /// The rain: only drops that meet the puddle are heard, each in the moment its ring begins, higher on the right.
    pub fn drips(&mut self) {
        for x in std::mem::take(&mut self.sky.landed) {
            self.sound(Sound::Plop, 1.9 + 0.7 * x, 0.18);
        }
    }
    /// True in the one step in which the act passes `at` seconds.
    pub fn at(&self, at: f32) -> bool {
        self.t >= at && self.t - self.dt < at
    }
}

pub enum Flow {
    Stay,
    /// Over; the brain picks what comes next.
    Done,
    Then(Box<dyn Act>),
}

/// How much picture an act needs around the spot the duck stands on, in duck units.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
}

impl Default for Room {
    fn default() -> Self {
        Room { left: 1.75, right: 1.75, up: 2.75, down: 0.45 }
    }
}

impl Room {
    /// Enough for both.
    pub fn with(self, o: Room) -> Room {
        Room { left: self.left.max(o.left), right: self.right.max(o.right), up: self.up.max(o.up), down: self.down.max(o.down) }
    }
}

pub trait Act {
    fn name(&self) -> &'static str;
    fn step(&mut self, c: &mut Ctx) -> Flow;
    /// True: a pinch does not end it, and it is not lifted off the desktop.
    fn firm(&self) -> bool {
        false
    }
    /// True: a pinch does not end it, but it can be lifted off the desktop as ever, and that does (where it is `firm`).
    fn lifts(&self) -> bool {
        false
    }
    /// It hangs by its own beak: on this (touch.rs, `fingers`).
    fn bites(&self) -> Option<Hold> {
        None
    }
    /// True: it is in the air, let go or thrown, or has only just come down. A tap sends it up again (keepy.rs).
    fn tossed(&self) -> bool {
        false
    }
    /// True: for now it may stand off the screens (carried, peeking round the edge, on its way out).
    fn strays(&self) -> bool {
        false
    }
    /// The desktop has other pixels from now on, or another size (a page draws finer, a phone's bars go away): what stood at a
    /// place stands at `new` of it. For whoever remembers places there.
    fn finer(&mut self, _new: &dyn Fn(Vec2) -> Vec2) {}
    /// True: neither bedtime nor a mood cuts it short.
    fn busy(&self) -> bool {
        false
    }
    /// Lifted off the desktop in the middle of this, it goes on with it as soon as it stands again.
    fn owes(&self) -> Option<Wish> {
        None
    }
    /// True: it sleeps; its mood stands still.
    fn asleep(&self) -> bool {
        false
    }
    /// True: fingers on it hardly change its face. It sleeps, or has no strength for more.
    fn numb(&self) -> bool {
        self.asleep()
    }
    /// True: it sits or lies in its bed. The pillow holds its head, and the quilt is heavy: pulled at, all of it hardly
    /// comes along.
    fn bedded(&self) -> bool {
        false
    }
    /// How much of their usual reach fingers have when they draw a part of it that way (in its own axes): something may lie
    /// against it there. It changes softly.
    fn leaves(&self, _of: Region, _way: Vec3) -> f32 {
        1.0
    }
    fn room(&self) -> Room {
        Room::default()
    }
    /// So much of the screen its stage needs, in duck units: whoever can make everything smaller (the web page) does that
    /// until it fits. None: there is no stage.
    fn stage(&self) -> Option<Vec2> {
        None
    }
    /// The small cross that ends this, a game or something they do together, if there is one now: where that is, in duck units from the
    /// spot under its feet, y up.
    fn cross(&self) -> Option<Vec2> {
        None
    }
    /// A finger that comes down anywhere among all who play is meant for the game now, and does not scroll the page.
    fn grips(&self) -> bool {
        self.stage().is_some()
    }
    /// The space bar would be of use now.
    fn space(&self) -> bool {
        false
    }
    /// What is written on its stage (see `Hud::written`).
    fn written(&self) -> [&str; 3] {
        [""; 3]
    }
    /// Writes something there that people wait for and that has nothing to do with what goes on (see `Hud::tell`): the bubble
    /// has to make way in the middle of a game. False: there is no place for it.
    fn news(&mut self, _words: &str) -> bool {
        false
    }
    /// Its beak is full: for now it cannot speak.
    fn mute(&self) -> bool {
        false
    }
    /// It lets people wait, and has no words for that: what is painted on its belly may tell them at once what it thinks of it, on this side
    /// of it (1: the right of the picture, -1: the left).
    fn wordless(&self) -> Option<f32> {
        None
    }
    fn shows_duck(&self) -> bool {
        true
    }
    /// What it draws flat, behind the duck and in front of it, belongs to a picture that people take of it (see portrait.rs), as
    /// its bed does. The card of a game does not, nor do shade and water.
    fn furnished(&self) -> bool {
        false
    }
    /// So does what it draws in `air`: there is a pane of glass before the duck, and something on that.
    fn glazed(&self) -> bool {
        false
    }
    /// True: there is no room on it now for what is left of what they have done together (together/mark.rs): it wears something
    /// else there, or lies on it.
    fn bare(&self) -> bool {
        false
    }
    /// True: drawn at so far that it would be lifted off the desktop, it stays where it lies, and all of its scene comes along with the
    /// hand (it is in its bed).
    fn hauls(&self) -> bool {
        false
    }
    /// Does this act take a press at this spot of the stage for itself? `on`: the part of the duck under it.
    /// If so it gets the press, all moves until it is let go, and the end, through `Ctx::touches`.
    fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
        false
    }
    /// Fingers have taken hold of this part of the duck at one place of the stage (`from`) and have slid on to another one: is that for this
    /// act now, and no pull at its flesh? Then it has the press from there on, as if `wants` had said yes at `from`: nothing of the way is lost.
    fn slides(&self, _on: Region, _from: Vec2, _to: Vec2) -> bool {
        false
    }
    /// True: people press something in here again and again, and it does not keep still. So where they have just pressed, a press is
    /// for this act, too, for as long as they stay there (together/pad.rs).
    fn pads(&self) -> bool {
        false
    }
    /// True: a turn of the wheel at this place of the stage is for this act (`Touch::Roll`). Everywhere else it scrolls what lies
    /// behind, also on the duck.
    fn rolls(&self, _at: Vec2) -> bool {
        false
    }
    /// Is something of its scene seen at this spot of the stage, and not this part of the duck (None: nothing of that is right
    /// there)? Then fingers do not reach it there, nor what is beside: they close on what they see.
    fn hides(&self, _at: Vec2, _of: Option<Region>) -> bool {
        false
    }
    /// This part of the duck lies where the act has put it, and not where its pose would have it: fingers draw at it from where
    /// they took it.
    fn lays(&self, _of: Region) -> bool {
        false
    }
    /// Pressing on its things (not on the duck) carries the whole scene over the desktop.
    fn movable(&self) -> bool {
        true
    }
    /// Pictures a second it wants at most while nobody touches it; the rule that makes the best of that is in pace.rs. 60:
    /// it is quick, as a game is, or a shake of the head. 30: as usual. 12 or less: it only breathes, or draws a little.
    fn pace(&self) -> f32 {
        crate::pace::USUAL
    }
    /// How far the camera looks down, in radians. May change softly while the act goes on.
    fn tilt(&self) -> f32 {
        crate::rig::TILT
    }
    /// What its wings reach for, on top of the pose (with a sign in them they do what that needs). Let go of, or cut short,
    /// they come back by themselves.
    fn reach(&self) -> [Reach; 2] {
        Default::default()
    }
    /// 1 is day, 0 a dark, warm room.
    fn daylight(&self) -> f32 {
        1.0
    }
    /// Height of the top of its head on the stage: a bubble hangs above it.
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y
    }
    /// How far to the side of its spot the bubble hangs: it may call from somewhere else.
    fn voice(&self) -> f32 {
        0.0
    }
    /// Throws the usual shadow under its feet.
    fn casts(&self) -> bool {
        self.shows_duck()
    }
    /// So much of that shadow is there, 0 to 1: when the duck hops from the ground onto something else it leaves it behind, little by little.
    fn grounded(&self) -> f32 {
        1.0
    }
    /// It was cut short: from now on this is asked instead of `step`, until it says false. While it says true its things
    /// are still drawn over the next act, there where they were: they shrink or drop within a third of a second instead of vanishing.
    /// (What it wears on its head goes along with it: draw that with `cam.worn()`.)
    /// The first question comes with `dt` 0.
    fn pack(&mut self, _dt: f32) -> bool {
        false
    }
    /// What is heard of it as it is cut short. Asked once, after that first question.
    fn parting(&mut self) -> Option<Cue> {
        None
    }
    /// From how it stood last it goes over into the next act. Asked after every `pack`: while something hides it, it may be put
    /// somewhere else for that.
    fn comes(&self, _from: &mut Pose) {}
    /// Things of three dimensions in the same picture as the duck. What it holds is fastened with `rig.hook(...)`.
    fn props(&self, _rig: &mut Rig, _cam: &Cam) {}
    /// Flat things behind and in front of the duck. Clicks land on them.
    fn behind(&self, _c: &mut Canvas, _cam: &Cam) {}
    fn front(&self, _c: &mut Canvas, _cam: &Cam) {}
    /// Flat things on the ground that clicks go through, under all that is in `air`; `body` is what stands on them.
    fn ground(&self, _c: &mut Canvas, _body: &Canvas, _cam: &Cam) {}
    /// Flat things that clicks go through.
    fn air(&self, _c: &mut Canvas, _cam: &Cam) {}
}

/// Starts an act by its name: for the studio, for tests, for the page's buttons. `with` is up to the act.
#[optimize(size)]
pub fn by_name(name: &str, with: &str) -> Option<Box<dyn Act>> {
    Some(match name {
        "account" => Box::new(account::Account::new(if with == "count" { "grow.count" } else { "grow.first" })),
        "aide" => return aide::by_name(with),
        "notebook" => Box::new(notebook::Notebook::new(with)),
        "idle" => Box::new(idle::Idle::default()),
        "care" => return care::by_name(with),
        "gesture" => return gesture::by_name(with),
        "react" => return react::by_name(with),
        "skill" => return skill::by_name(with),
        "tease" => Box::new(react::Tease::new(with.parse().unwrap_or(0.0))),
        "big" => return big::by_name(with),
        "walk" => {
            // Right, down (duck units), and how: "3,0,run".
            let mut w = with.split(',');
            let mut far = |or: f32| w.next().filter(|s| !s.is_empty()).map_or(Some(or), |s| s.parse().ok());
            let by = Vec2::new(far(2.0)?, far(0.0)?);
            Box::new(walk::Walk::with(by, match w.next() {
                Some("low") => walk::LOW,
                Some("happy") => walk::HAPPY,
                Some("run") => walk::RUN,
                _ => walk::CALM,
            }))
        }
        "stroll" => Box::new(walk::Stroll::new(walk::Goal::By(Vec2::new(if with == "left" { -2.4 } else { 2.4 }, 0.0)), walk::CALM, 0)),
        "edge" => Box::new(edge::Edge::new(if with == "left" { -1.0 } else { 1.0 })),
        ceiling::NAME => Box::new(ceiling::Ceiling::new(None)),
        "follow" => Box::new(follow::Follow::new()),
        "feed" => Box::new(feed::Feed::new(with.parse().unwrap_or(0))),
        "sleep" => Box::new(sleep::Sleep::new(with)),
        "rope" if with.starts_with("end:") => return rope::Rope::ending(&with[4..]).map(|r| Box::new(r) as Box<dyn Act>),
        "rope" => Box::new(rope::Rope::new(with != "alone")),
        "catch" if with == "itself" => Box::new(catch::Catch::by_itself()),
        "catch" => Box::new(catch::Catch::new()),
        "do" => return together::by_name(with),
        "daily" => return daily::by_name(with),
        together::BALK => return together::balks(with),
        "brood" => Box::new(brood::Brood::lasting(with)),
        "gloom" => Box::new(gloom::Gloom::new()),
        "sit" => Box::new(gloom::Sit::new()),
        "low" => Box::new(gloom::Low::new(with != "low")),
        "wilt" => Box::new(gloom::Wilt::new()),
        "leave" => Box::new(trip::Leave::new()),
        "away" => Box::new(away::Away::new()),
        "back" => Box::new(trip::Back::new()),
        "give" => Box::new(trip::Give::new()),
        "madeup" => Box::new(trip::MadeUp::new()),
        "egg" => Box::new(meet::Egg::new()),
        "sign" => return sign::by_name(with),
        // Both are for looking at things in the studio. The page can have any act by its name, and would carry them along for nobody.
        #[cfg(not(target_arch = "wasm32"))]
        "show" => return show::Show::new(with).map(|s| Box::new(s) as Box<dyn Act>),
        #[cfg(not(target_arch = "wasm32"))]
        "fit" => return together::fit::Fit::new(with).map(|f| Box::new(f) as Box<dyn Act>),
        "hello" if !with.is_empty() => return meet::Hello::by_name(with).map(|h| Box::new(h) as Box<dyn Act>),
        "hello" => Box::new(meet::Hello::new()),
        "here" => Box::new(here::Here),
        "bye" => Box::new(meet::Bye::new(if with == "quit" { Ask::Quit } else { Ask::Hide })),
        molt::NAME | molt::SLIP | molt::CAP => return molt::by_name(name),
        "midnight" if with == "late" => Box::new(year::Midnight::new(false, Some(Say::NewYear))),
        "midnight" => Box::new(year::Midnight::new(true, Some(Say::Midnight))),
        "peek" => Box::new(year::Peek::default()),
        "habit" => return habit::by_name(with),
        "recall" => return recall::by_name(with),
        "keeps" => return keeps::by_name(with),
        keepy::NAME => return keepy::Keepy::by_name(with).map(|k| Box::new(k) as Box<dyn Act>),
        descend::NAME => return descend::Descend::by_name(with).map(|d| Box::new(d) as Box<dyn Act>),
        "plate" => return plate::by_name(with),
        "guests" => return guests::by_name(with),
        visit::NAME => return visit::by_name(with),
        "post" => return post::by_name(with),
        #[cfg(not(target_arch = "wasm32"))]
        "claw" => return claw::by_name(with),
        _ => return None,
    })
}
