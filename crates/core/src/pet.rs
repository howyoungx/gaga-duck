//! GAGA as a whole: takes what happens on the desktop (time, pointer, menu), and gives back pictures and sounds.
//!
//! All places on the desktop are in its real pixels. Everything on the duck is in duck units (see pose.rs).
//! What fingers do to it is in touch.rs, the menu in menu.rs, what is kept on disk in save.rs.
use crate::acts::{self, gloom::{self, Pines}, pond::Pond, sign::{self, Held}, together::{self, Pad, Worn}, weather::Weather, year::{self, Year}, Act, Ctx, Flow, Room, Skin, Touch};
use crate::book::{self, Book};
use crate::brain::{self, Brain, Wish};
use crate::bubble::{self, keep_clear, Bubble};
use crate::canvas::{join, Block, Canvas, Drawn};
use crate::face::Eye;
use crate::fx::Fx;
use crate::grow::{self, body, nest::Nest, Desk, Grow, Looks};
use crate::hand::{Hand, AROUND};
use crate::life::Life;
use crate::lines::Say;
use crate::memory::{Memory, Past};
use crate::mood::{today, Band, Mood};
use crate::pace;
use crate::pose::{Pose, Stand};
use crate::raster::Raster;
use crate::reach::Reach;
use crate::reads::{self, Reads};
use crate::rig::{Cam, Part, Region, Rig, TILT};
use crate::soft::{Feel, Node, Soft, JELLY};
use crate::synth::{Cue, Throat};
use crate::touch::Press;
use crate::town::{card::{Paper, Slip}, guest::{self, Guest}};
use crate::util::{glide, lerp, smooth, Bags, Now, Rng};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub use crate::touch::{Cursor, Pointer};

/// A screen's free space (without the taskbar), and how big things are shown there (1.0 is 96 dots per inch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub scale: f32,
}

impl Area {
    pub fn holds(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
    /// How far away a place is (0: on it).
    pub fn off(&self, p: Vec2) -> f32 {
        let (a, b) = (Vec2::new(self.x, self.y), Vec2::new(self.x + self.w, self.y + self.h));
        p.distance(p.clamp(a, b))
    }
}

/// Where it lives, and behind which edge of the screens it likes to hide there (see `Memory::edge`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub home: Vec2,
    pub edge: i8,
}

/// What the program around us knows about the computer. Told before every tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct World {
    /// Seconds since anybody last touched mouse or keyboard.
    pub quiet: f32,
    /// Somebody is typing right now: it stays where it is and holds its tongue.
    pub typing: bool,
    /// Full screen, a talk, a call: not a sound, not a word.
    pub hush: bool,
}

/// What the program around us should do now. See `Pet::asks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Take the windows away; the tray icon stays.
    Hide,
    Show,
    Quit,
    /// Start with the computer, or no longer.
    Autostart(bool),
    /// Show how it is used.
    Help,
    /// Something was changed that should be on disk now.
    Save,
    /// Give us the keyboard for the space bar (people have asked for it in a game), or give it back to whom it was.
    Keys(bool),
    /// Put its `portrait` on the clipboard, and tell it how that went (`copied`).
    Copy,
    /// Put its `link` on the clipboard, as text, and tell it how that went (`linked`).
    Link,
}

/// What people can choose, and what stays from day to day.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// 0 small, 1 medium, 2 large.
    pub size: u8,
    pub sound: bool,
    /// 0 to 1.
    pub volume: f32,
    /// Minutes since midnight: to bed, and up again.
    pub bed: u32,
    pub wake: u32,
    /// May walk about by itself.
    pub roam: bool,
    /// May say something without having been asked.
    pub talk: bool,
    /// Starts with the computer.
    pub autostart: bool,
    /// How soon it feels alone: 0 takes it easy, 1 as usual, 2 clings.
    pub clingy: u8,
    /// How often it talks back before it does what they want: 0 never, 1 now and then, 2 often.
    pub sass: u8,
    /// Other programs on this computer may call it (town/claw.rs).
    pub claw: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { size: 1, sound: true, volume: 1.0, bed: 22 * 60 + 30, wake: 7 * 60 + 30, roam: true, talk: true, autostart: false, clingy: 1, sass: 1, claw: false }
    }
}

/// What people have in their hands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Means {
    /// A mouse, and a keyboard that belongs to whatever they work with: a game gets the space bar only when they have pressed
    /// the key that is drawn below it.
    #[default]
    Desk,
    /// The same on a web page: there a game may have the space bar whenever it is of use (see `Pet::space`).
    Page,
    /// There, too, and it was a key that they have pressed last: with that they have chosen the game, say.
    Keys,
    /// Fingers, and no keyboard.
    Touch,
}

/// One moment to show: two pictures of the same size at the same place, `body` below and `air` above it.
/// Clicks go to `body` where it is not transparent; `air` (hearts, bubble, shadow) must let them through.
pub struct Frame<'a> {
    pub x: i32,
    pub y: i32,
    pub body: &'a Canvas,
    pub air: &'a Canvas,
    /// The part of `body` and that of `air` that may be another one than in the picture `Pet::frame` gave last time (left,
    /// top, right, bottom; all 0: none). Beyond them not one pixel has changed. (The place of the whole may have.)
    pub parts: [Block; 2],
    /// Nothing at all has changed.
    pub same: bool,
}

/// What the time machine only tries out: all this is as it was when people come back to now, and on disk.
#[derive(Clone)]
pub(crate) struct Before {
    pub mood: Mood,
    pub brain: Brain,
    pub memory: Memory,
    /// The sign that people have it hold up (its place in sign::TEXTS).
    pub sign: Option<u8>,
    /// It has taken out its board for the new year by itself: that belongs to the night they wanted to see.
    pub shows: bool,
}

/// Everything about one duck.
pub struct Pet {
    pub settings: Settings,
    pub mood: Mood,
    pub memory: Memory,
    pub world: World,
    pub areas: Vec<Area>,
    /// The one of them it was on in the last picture (see `area`).
    on: Area,
    /// Where its feet stand on the desktop.
    pub spot: Vec2,
    /// Where people last put it down: it never strolls far from there.
    pub home: Vec2,
    /// Desktop pixels per duck unit now, and how fast that grows: it swells and shrinks like a balloon when it is
    /// given another size or carried to another screen.
    unit: f32,
    growth: f32,
    /// What it says is written at this scale at least: on a phone, a game leaves the duck so small that nobody could
    /// read it. 0: as big as everything else on its screen.
    pub letters: f32,
    /// What stands before its feet may hang over the lower edge of the free space: on a telephone that is where the page has its own
    /// buttons, and they take presses all the same. (Everywhere else it is a taskbar; see `together::clears`.)
    pub hangs: bool,
    /// How far the edge of the screen pushed it back just now (duck units).
    wall: Vec2,
    pub now: Now,
    /// The time machine: its clock runs so many seconds ahead of the one on the wall.
    pub skew: f64,
    pub(crate) before: Option<Before>,
    pub rng: Rng,
    pub brain: Brain,
    pub hidden: bool,
    /// Seconds nobody had it running when it was started.
    pub(crate) off: f64,
    pub(crate) bags: Bags,
    pub(crate) act: Box<dyn Act>,
    pub(crate) act_t: f32,
    /// People have asked for what it is doing.
    pub asked: bool,
    /// It has taken that up by itself: nobody has touched it for that, nor asked for it.
    pub(crate) own: bool,
    /// An act that was cut short, while it packs up its things (`Act::pack`), and where the duck stood then: they stay there, whatever
    /// that does next.
    pub(crate) rest: Option<Box<dyn Act>>,
    pub(crate) stood: Vec2,
    pub(crate) pose: Pose,
    /// The pose as the acts alone make it, without life, hand and springs; and the one it glides over from.
    pub(crate) plain: Pose,
    from: Pose,
    /// So far the act has turned it since then: on and on the way round it has begun, even when the other one gets shorter.
    turned: f32,
    /// How the last act was looked at when it ended (see `eye`).
    eyed: [f32; 3],
    /// What its wings held on to when it was given a sign: they need a moment to let go of that.
    lets: [Reach; 2],
    fade: f32,
    fade_len: f32,
    /// How much picture that act had: the pose is still half of its making. Later only what is left of it that is still needed.
    old: Room,
    /// So much more picture than its act has asked for, on the left, above, on the right and below (duck units). Pulled,
    /// thrown or cut short, things fly where nobody has foreseen it (see `frame`).
    spill: [f32; 4],
    pub(crate) soft: Soft,
    /// What it is made of (see `feel`).
    stuff: u8,
    life: Life,
    pub(crate) hand: Hand,
    pub(crate) fx: Fx,
    /// The last hours have come over it where it has to stay: that is laid over whatever it does.
    pub(crate) pines: Pines,
    sky: Weather,
    pub(crate) year: Option<Year>,
    /// Its corner, with what it calls its own (grow/nest.rs).
    pub(crate) nest: Option<Nest>,
    /// Whoever comes out of its egg here is small, and is brought up (grow/body.rs). Said before `begin`.
    pub raises: bool,
    /// A second duck, that has come to see it (town/guest.rs), and the sheet that is drawn on before both of them are on one.
    pub guest: Option<Guest>,
    other: Option<Canvas>,
    /// The slip it has written for its last guest; the last paper that somebody has given it; and the one that is on its way to the
    /// clipboard (town/mod.rs).
    pub slip: Option<Slip>,
    pub(crate) caller: Option<Paper>,
    pub(crate) letter: Option<Paper>,
    pub(crate) seen: grow::Seen,
    pub(crate) desk: Desk,
    /// What the assistant of the page is at (acts/aide.rs).
    pub(crate) aide: acts::aide::Order,
    pub(crate) looks: Looks,
    /// What is left on it of what they have done together.
    pub(crate) worn: [Option<Worn>; 2],
    /// What people have drawn on it, say: that is in here and nowhere else (`Ctx::keeps`).
    pub(crate) keeps: crate::acts::Keeps,
    /// What people have dressed it up in.
    pub(crate) dress: crate::dress::Dress,
    /// Where they have just pressed what goes on between them (acts/together/pad.rs).
    pub(crate) pad: Pad,
    /// How it says that it will not while it does it already, and for how long it has done so (acts/together/balk.rs).
    pub(crate) pout: Option<together::Pout>,
    /// Its menu is open, and it reads along.
    pub(crate) reads: Reads,
    pub(crate) rig: Rig,
    /// The camera of the last picture: `rig` is bent for that. None: there was none yet.
    lens: Option<Cam>,
    raster: Raster,
    pub(crate) body: Canvas,
    air: Canvas,
    /// What was drawn last without the flat things in front, if there were any and the rest hardly moved: only so most of
    /// it can stay for the next picture.
    clean: Canvas,
    last: Last,
    /// Pictures of it asleep, that come again with every breath.
    book: Book,
    /// What lay under it when the raster last looked there, if that has a name.
    under: Option<u64>,
    /// What there was last time in front of it, and on `air`. None: whatever is there now is new.
    pub(crate) shown: Option<[Drawn; 2]>,
    /// All that the shadows depend on, as they lie on `air`: the duck's, that of its calendar, and that of its corner.
    shade: Shade,
    /// Seconds since the last picture, and how fast the duck moved from that to the one before (pixels a second, on a
    /// screen of the usual fineness). None: other things are there than before, so nobody knows.
    since: f32,
    speed: Option<f32>,
    pub(crate) cues: Vec<Cue>,
    pub(crate) throat: Throat,
    pub(crate) asks: Vec<Ask>,
    pub bubble: Bubble,
    pub(crate) press: Press,
    pub(crate) poke: Option<(Region, f32)>,
    pub(crate) touches: Vec<Touch>,
    pub(crate) sign: Option<Held>,
    /// What it still has to tell people, for they wait for it; and for how long it could not (see `answer`).
    promised: Option<(&'static str, f32)>,
    /// Its eyes without the blink: nobody blinks in a picture.
    pub(crate) awake: [Eye; 2],
    /// It may ask whether it should start with the computer. (A page cannot.)
    pub can_autostart: bool,
    /// The program around us can let others on this computer call it. (A page cannot.)
    pub can_claw: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) line: crate::town::claw::Line,
    pub means: Means,
    /// Seconds since the last picture of it, by the clock on the wall; None: this act has not been drawn yet. And for how long
    /// nobody could have seen one (`World::hush`).
    dark: Option<f32>,
    hushed: f32,
    /// Seconds since people last touched it or used its menu. After a while it makes no sound by itself any more.
    pub(crate) alone: f32,
}

type Shade = (Option<[f32; 16]>, Option<[f32; 3]>, Option<[f32; 3]>);

/// Where the last picture still is as the rig has drawn it.
#[derive(Clone, Copy, PartialEq)]
enum Last {
    Lost,
    /// There was nothing flat.
    Body,
    Clean,
}

pub const UNITS: [f32; 3] = [74.0, 100.0, 134.0];
/// Pixels per duck unit on a screen, once it has grown (or shrunk) to its size there.
/// `k`: how big it is itself, against a grown one (`body::size`).
pub(crate) fn full(settings: &Settings, area: &Area, k: f32) -> f32 {
    base(settings, k) * area.scale
}
/// The same at 100%. However small it is, one can still take hold of it.
fn base(settings: &Settings, k: f32) -> f32 {
    (UNITS[settings.size.min(2) as usize] * k).max(52.0)
}
/// So many breaths fill its belly after a meal: that makes it 1.06 times as wide as an empty one.
pub(crate) const ROUND: f32 = 8.3;
/// So many seconds after the last touch it does not make a sound any more; in the middle of something of its own, and on
/// its egg, as soon as the touch has been answered.
const ALONE: f32 = 90.0;
const ANSWER: f32 = 4.0;
/// The picture grows by so much at a time where something touches its edge, and by so much altogether (duck units).
const SPILL: f32 = 0.4;
const SPILLS: f32 = 2.4;
/// Between two pictures: whoever has seen none for longer than that has been away (seconds).
const GAP: f32 = 1.0;
/// So long a wing needs to come back from what it held.
const LETS_GO: f32 = 0.2;
/// Nobody waits longer for an answer, whatever it has in its beak (seconds).
const WAITS: f32 = 2.2;
const NOWHERE: Area = Area { x: 0.0, y: 0.0, w: 1280.0, h: 720.0, scale: 1.0 };
/// So far (pixels at 100%) it has to be over the line between two screens before it is on the other one.
const TREMBLE: f32 = 12.0;
/// So much room it has on either side, wherever it stands (duck units): its wings do not end behind the edge of the screen.
pub const BESIDE: f32 = 1.0;

impl Pet {
    /// Then: set `areas` and `spot`, `load` what was kept, and `begin`.
    pub fn new(seed: u64, now: Now) -> Self {
        Self::with(Rig::new(), seed, now)
    }
    /// Around a rig that is there already: making that is what takes long, and may be done on another thread meanwhile.
    pub fn with(rig: Rig, seed: u64, now: Now) -> Self {
        let spot = Vec2::new(900.0, 600.0);
        Pet {
            settings: Settings::default(),
            mood: Mood::new(now),
            memory: Memory::default(),
            world: World::default(),
            areas: vec![NOWHERE],
            on: NOWHERE,
            spot,
            home: spot,
            unit: UNITS[1],
            growth: 0.0,
            letters: 0.0,
            hangs: false,
            wall: Vec2::ZERO,
            now,
            skew: 0.0,
            before: None,
            rng: Rng::new(seed),
            brain: Brain::default(),
            hidden: false,
            off: 0.0,
            bags: Bags::default(),
            act: Box::new(acts::idle::Idle::default()),
            act_t: 0.0,
            asked: false,
            own: false,
            rest: None,
            stood: Vec2::ZERO,
            pose: Pose::default(),
            plain: Pose::default(),
            from: Pose::default(),
            turned: 0.0,
            eyed: [TILT, 0.0, 2.05],
            lets: Default::default(),
            fade: 0.0,
            fade_len: 0.0,
            old: Room::default(),
            spill: [0.0; 4],
            soft: Soft::default(),
            stuff: JELLY,
            life: Life::default(),
            hand: Hand::default(),
            fx: Fx::default(),
            pines: Pines::default(),
            sky: Weather::default(),
            year: None,
            nest: None,
            raises: false,
            guest: None,
            other: None,
            slip: None,
            caller: None,
            letter: None,
            seen: Default::default(),
            desk: Desk::default(),
            aide: Default::default(),
            looks: Looks::default(),
            worn: [None, None],
            keeps: None,
            dress: Default::default(),
            pad: Pad::default(),
            pout: None,
            reads: Reads::default(),
            rig,
            lens: None,
            raster: Raster::new(8, 8),
            body: Canvas::default(),
            air: Canvas::default(),
            clean: Canvas::default(),
            last: Last::Lost,
            book: Book::default(),
            under: None,
            shown: None,
            shade: (None, None, None),
            since: 0.0,
            speed: None,
            cues: Vec::new(),
            throat: Throat::default(),
            asks: Vec::new(),
            bubble: Bubble::default(),
            press: Press::None,
            poke: None,
            touches: Vec::new(),
            sign: None,
            promised: None,
            awake: [Eye::OPEN; 2],
            can_autostart: true,
            can_claw: false,
            #[cfg(not(target_arch = "wasm32"))]
            line: Default::default(),
            means: Means::default(),
            dark: None,
            hushed: 0.0,
            alone: 0.0,
        }
    }

    /// Turns its clock so many seconds on (or back). Everything it waits for comes nearer, but not what it would do of its own
    /// accord. `felt`: nobody has cared for it in all that time.
    pub fn jump(&mut self, secs: f64, felt: bool) {
        if self.before.is_none() {
            let sign = self.sign.as_ref().filter(|s| s.stays() && s.text() < sign::CHOICES).map(|s| s.text() as u8);
            self.before = Some(Before { mood: self.mood.clone(), brain: self.brain.clone(), memory: self.memory.clone(), sign, shows: false });
        }
        self.seen.on = false;
        self.skew += secs;
        self.now = self.now.later(secs);
        self.mood.last = self.now.unix;
        self.brain.jumped = Some(self.now.unix);
        self.brain.skip(secs, self.now.unix);
        // What it was just saying belongs to another hour, and so do its wet prints.
        self.bubble.hush();
        self.sky.dry();
        if felt {
            self.mood.pass((secs / 3600.0) as f32, &self.settings);
            self.brain.wilts = !matches!(self.mood.band(), Band::Happy | Band::Gloom);
        }
    }
    /// Its clock shows the time on the wall again, and it is as it was before.
    pub fn present(&mut self) {
        let small = self.memory.grow.stage();
        self.memory = self.real();
        self.desk.ahead = false;
        self.seen.on = false;
        let Some(b) = self.before.take() else { return };
        self.bubble.hush();
        self.sky.dry();
        self.pines.end();
        self.now = self.now.later(-std::mem::take(&mut self.skew));
        (self.mood, self.brain) = (b.mood, b.brain);
        self.mood.last = self.now.unix;
        self.brain.jumped = Some(self.now.unix);
        self.brain.skip(0.0, self.now.unix);
        if let Some(a) = brain::place(self) {
            self.play(a, 0.35);
        } else if matches!(self.doing(), "gloom" | "low" | "wilt" | "leave" | "away" | "back" | "give" | "sleep" | "brood" | "midnight" | "peek" | "keeps") {
            self.grounded(Box::new(acts::idle::Idle::default()));
        }
        // To sleep, or in the rain, it had to put its sign away: it takes that out again. (It has done so before: nothing goes wrong.) The one
        // that it has only shown them goes.
        let own = b.shows && self.sign.as_ref().is_some_and(|s| s.text() == sign::NEW_YEAR);
        if let Some(k) = b.sign.filter(|_| own || !self.holds()) {
            self.brain.no_slip = self.now.unix + 600.0;
            self.brain.wish = Some(Wish::Sign(k));
        } else if own {
            self.brain.wish = Some(Wish::SignDown);
        }
        body::returns(self, small);
    }
    /// Begins something else on the ground where it lives, also when it lies in its bed: that stands high above it. Out of there it
    /// comes in one leap.
    pub(crate) fn grounded(&mut self, act: Box<dyn Act>) {
        let act = if self.doing() == "sleep" { Box::new(acts::leap::Leap::new(Some(act))) } else { act };
        self.play(act, 0.35);
    }
    /// What it will remember of the time machine: all that people have done with it, and nothing that the hours have
    /// brought (a trip, a present, a good morning).
    pub(crate) fn real(&self) -> Memory {
        let m = self.memory.clone();
        let Some(b) = &self.before else { return m };
        let (now, was) = (self.now.later(-self.skew), &b.memory);
        Memory {
            born: if was.born > 0.0 || m.born <= 0.0 { was.born } else { now.unix },
            meals: m.meals,
            touched: m.touched,
            rope_best: m.rope_best,
            catch_best: m.catch_best,
            jumps: m.jumps,
            // (A step is one of a new day, and there was none.)
            deeds: std::array::from_fn(|i| Past { last: m.deeds[i].last.min(now.unix), day: was.deeds[i].day, step: was.deeds[i].step, ..m.deeds[i] }),
            lag: m.lag,
            edge: m.edge,
            wear: m.wear,
            record: if m.record != was.record { now.date() } else { was.record },
            // (That was not the end of a year: when it comes, it tells them of its board for that.)
            knows: m.knows & !Memory::WISHED | was.knows & Memory::WISHED,
            today: if m.touched > was.touched { today(now) } else { was.today },
            pinches: if m.touched > was.touched { was.pinched(now) + (m.touched - was.touched) } else { was.pinches },
            // (Its name is its name, and whoever was there was there.)
            town: m.town.clone(),
            // (Paid is paid; it has not grown by that hour, and nothing has happened. Of what it will have in a year nothing is real.)
            grow: if self.desk.ahead { was.grow.clone() } else { Grow { spent: m.grow.spent, own: m.grow.own.clone(), set: m.grow.set.clone(), out: m.grow.out, ..was.grow.clone() } },
            ..was.clone()
        }
    }
    /// Somebody has set the clock on the wall back: nothing it waits for gets any further away by that.
    fn set_back(&mut self, secs: f64) {
        let shift = |d: &mut Mood, b: &mut Brain, m: &mut Memory| {
            d.shift(secs);
            b.shift(secs);
            if let Some(t) = &mut m.trip {
                t.shift(secs);
            }
            let deeds = m.deeds.iter_mut().map(|p| &mut p.last).chain([&mut m.mark, &mut m.skin].into_iter().flatten().map(|q| &mut q.1));
            let ail = m.grow.ail.as_mut().map(|a| &mut a.1);
            for t in [&mut m.home, &mut m.quiet, &mut m.sulks.last, &mut m.sulks.told, &mut m.sulks.meek].into_iter().chain(deeds).chain(ail) {
                if *t > 0.0 {
                    *t += secs;
                }
            }
        };
        shift(&mut self.mood, &mut self.brain, &mut self.memory);
        if let Some(b) = &mut self.before {
            shift(&mut b.mood, &mut b.brain, &mut b.memory);
        }
    }

    /// What was kept may have been written while the clock was wrong. Nothing that is still to have an effect lies
    /// further ahead than it can. (The day it hatched stays as it is: some computers wake up in the wrong year every
    /// morning, until somebody tells them the time.)
    fn settle(&mut self) {
        let now = self.now.unix;
        let (d, m) = (&mut self.mood, &mut self.memory);
        d.moody = d.moody.clamp(0.0, now.max(0.0) + 86_400.0);
        d.meals.retain(|t| (1.0..=now).contains(t));
        d.games.retain(|t| (1.0..=now).contains(t));
        m.home = m.home.min(now).max(0.0);
        m.deeds.iter_mut().for_each(|p| p.last = p.last.min(now).max(0.0));
        [m.mark, m.skin] = [m.mark, m.skin].map(|q| q.filter(|q| q.1 > now && q.1 <= now + 86_400.0));
        m.sulks.settle(now);
        m.grow.ail = m.grow.ail.filter(|a| a.1 > now && a.1 <= now + 86_400.0);
        m.leave = m.leave.map(|t| t.min(now).max(0.0));
        // Over while the program was not running, or longer than a day can be.
        if m.quiet <= now || m.quiet > now + 86_400.0 {
            m.quiet = 0.0;
        }
        if m.touched > 0 {
            m.knows |= Memory::PINCHED;
        }
        if let Some(t) = &mut m.trip {
            t.step(now);
        }
    }

    /// The program has started: hatches, says hello, sleeps on or is still away, whatever time and memory say.
    pub fn begin(&mut self) {
        (self.sign, self.pines, self.worn, self.keeps, self.guest) = (None, Pines::default(), [None, None], None, None);
        let off = self.now.unix - self.mood.last;
        self.memory.turns(self.now.later(-off), self.now);
        self.off = off.max(0.0);
        if off < 0.0 {
            self.set_back(off);
        } else if self.memory.trip.is_none() {
            self.mood.off(off, self.now);
        }
        self.settle();
        grow::begins(self);
        // A new start does it good, unless nobody has cared for days: else it would never go away from people who
        // come for a few hours only.
        if self.mood.level < 8.0 && self.mood.cold < 3 {
            self.mood.set(8.0);
        }
        self.come_home();
        self.home = self.spot;
        // It comes without a sound.
        self.alone = f32::MAX;
        let a = brain::first(self);
        self.play(a, 0.0);
    }

    /// The nearest place where its feet, and enough of the rest to take hold of, are on a screen: when it has grown, that is.
    /// (On the way there it swings past its size for a moment.)
    pub fn keep(&self, at: Vec2) -> Vec2 {
        let u = self.goal_unit();
        let (head, side) = (2.1 * u, BESIDE * u);
        let on = |x: f32, y: f32| self.areas.iter().any(|a| a.holds(Vec2::new(x, y)));
        if on(at.x - side, at.y) && on(at.x + side, at.y) && on(at.x, at.y - head) && on(at.x, at.y + 0.1 * u) {
            return at;
        }
        let a = self.near(at);
        // On a screen smaller than itself it stands in the middle.
        let fit = |v: f32, low: f32, high: f32| if low < high { v.clamp(low, high) } else { (low + high) / 2.0 };
        Vec2::new(fit(at.x, a.x + side, a.x + a.w - side), fit(at.y, a.y + head, a.y + a.h - 0.1 * u))
    }
    /// The screens have changed, or somebody has let it go anywhere: back to where it can be reached, at once.
    pub fn come_home(&mut self) {
        self.unit = self.goal_unit();
        self.growth = 0.0;
        self.stays_in();
    }
    /// The same while it still grows or shrinks. Who hides behind the edge of the screen, or is on its way out, has its place there.
    pub fn stays_in(&mut self) {
        if !self.act.strays() {
            self.shift(self.keep(self.spot) - self.spot);
        }
        self.home = self.keep(self.home);
    }

    pub fn place(&self) -> Place {
        Place { home: self.home, edge: self.memory.edge }
    }
    /// The screens have changed: it lives there now, or as near to it as there is a screen.
    pub fn put(&mut self, p: Place) {
        self.shift(p.home - self.spot);
        (self.home, self.memory.edge) = (p.home, p.edge);
        self.come_home();
        if crate::acts::edge::left(self) {
            self.memory.edge = 0;
        }
    }

    pub(crate) fn near(&self, p: Vec2) -> Area {
        *self.areas.iter().min_by(|a, b| a.off(p).total_cmp(&b.off(p))).unwrap_or(&NOWHERE)
    }
    /// The screen it stands on. While it is carried, the one the fingers are on: where its feet hang depends on its
    /// size then, and its size on the screen, so between two scales it would never come to rest. Neither would it with a hand that
    /// trembles right on the line between them: so it stays with the one it was on until it is a little way inside the other.
    pub fn area(&self) -> Area {
        let p = self.hand.hold.filter(|h| h.lifted).or(self.act.bites()).map_or(self.spot, |h| h.to);
        let a = self.near(p);
        if self.on.off(p) - a.off(p) < TREMBLE * self.on.scale && self.areas.contains(&self.on) { self.on } else { a }
    }
    /// Desktop pixels per duck unit.
    pub fn unit(&self) -> f32 {
        self.unit
    }
    fn goal_unit(&self) -> f32 {
        full(&self.settings, &self.area(), body::size(&self.memory.grow))
    }
    /// Desktop pixels per duck unit on a screen at 100%, once it has its size: for whoever reckons with room (a page).
    pub fn size(&self) -> f32 {
        base(&self.settings, body::size(&self.memory.grow))
    }
    /// Pixels per 1/96 inch, for what it says.
    fn script(&self) -> f32 {
        self.area().scale.max(self.letters)
    }
    /// So far from it is what it has left behind (`rest`), duck units, y down like the desktop. (Fingers are quick, and that is gone in a
    /// moment: from there on it goes along, or the picture would have to be as large as the whole way.)
    fn left(&self) -> Vec2 {
        if self.rest.is_some() { ((self.stood - self.spot) / self.unit()).clamp_length_max(2.0) } else { Vec2::ZERO }
    }
    /// The desktop itself moves, or its screens are others now, and the duck goes along with all that is there.
    pub fn shift(&mut self, by: Vec2) {
        (self.spot, self.stood) = (self.spot + by, self.stood + by);
    }
    /// The stage of the last game is just being put away.
    pub(crate) fn rolls_up(&self) -> bool {
        self.rest.as_ref().is_some_and(|r| r.stage().is_some())
    }
    fn grow(&mut self, dt: f32) {
        let goal = self.goal_unit();
        // (Not while a stage is being rolled up: it would swell with it, over half the page.)
        if self.unit == goal || self.rolls_up() {
            return;
        }
        let n = (dt * 240.0).ceil().max(1.0);
        let (w, dt) = (TAU * 2.6, dt / n);
        for _ in 0..n as i32 {
            self.growth += ((goal - self.unit) * w * w - self.growth * 2.0 * 0.42 * w) * dt;
            self.unit += self.growth * dt;
        }
        if (self.unit - goal).abs() < 0.004 * goal && self.growth.abs() < 0.06 * goal {
            (self.unit, self.growth) = (goal, 0.0);
        }
    }

    /// Ends what it is doing and begins something else, gliding over within `fade` seconds.
    pub fn play(&mut self, act: Box<dyn Act>, fade: f32) {
        self.eyed = self.eye();
        // Cut short while it is still gliding over: then it is still where the act before that one had it.
        self.old = if self.fade < self.fade_len { self.old.with(self.act.room()) } else { self.act.room() };
        self.spill = [0.0; 4];
        let mut old = std::mem::replace(&mut self.act, act);
        let packs = old.pack(0.0);
        if packs && (matches!(old.name(), "rope" | "catch") || together::find(old.name()).is_some()) {
            // In the middle of a game: what people have won in it is written down.
            self.asks.push(Ask::Save);
        }
        if self.hidden {
            // Nobody sees how its things are put away, where the stars fly, and what it was saying: called back, it is there alone.
            (self.rest, self.bubble, self.fx) = (None, Bubble::default(), Fx::default());
        } else if packs {
            self.cues.extend(old.parting());
            (self.rest, self.stood) = (Some(old), self.spot);
        }
        self.act_t = 0.0;
        self.pines.end();
        self.dark = None;
        (self.asked, self.own) = (false, false);
        acts::trip::nears(&mut self.plain);
        (self.from, self.turned) = (self.plain, 0.0);
        self.fade = 0.0;
        self.fade_len = fade;
        self.trims();
    }
    /// As soon as it stands as the new act has it, nothing needs the picture of the old one any more but its hearts: they still fly about
    /// there for a while.
    fn trims(&mut self) {
        if self.fade >= self.fade_len {
            self.old = self.fx.holds(self.old, self.act.room());
        }
    }
    /// Quiet company: so many more seconds on its egg (see `Ctx::brooding`).
    pub fn brooding(&self) -> Option<f64> {
        (self.memory.quiet > 0.0).then(|| (self.memory.quiet - self.now.unix).max(0.0))
    }
    pub fn doing(&self) -> &'static str {
        self.act.name()
    }
    /// They are doing something together: which of together::DEEDS.
    pub fn together(&self) -> Option<usize> {
        together::find(self.act.name())
    }
    /// Of which of them something is left on it now (acts/together/mark.rs): what it wears, or else what is painted on it.
    pub fn wears(&self) -> Option<usize> {
        self.worn.iter().flatten().next().map(Worn::deed)
    }
    /// Where the small cross is that ends what it is doing, on the desktop.
    pub fn cross(&self) -> Option<Vec2> {
        self.act.cross().map(|at| self.spot + Vec2::new(at.x, -at.y) * self.unit())
    }
    /// In the middle of something that must not be cut short for bedtime or a mood: a game, a meal, being carried,
    /// and whatever people have asked for.
    pub fn busy(&self) -> bool {
        self.press != Press::None || self.asked || self.act.busy()
    }
    /// The space bar would be of use now, and nobody else needs it: a page may take it for `Pointer::Key`.
    pub fn space(&self) -> bool {
        self.act.space() && self.brain.menu == 0.0 && !self.hidden && !self.world.hush
    }
    /// So much of the screen its stage needs, in duck units (see `Act::stage`).
    pub fn stage(&self) -> Option<Vec2> {
        self.act.stage()
    }
    /// Fingers that come down among all who play are meant for the game now (see `Act::grips`).
    pub fn grips(&self) -> bool {
        self.act.grips()
    }
    /// What a game writes on the desktop: on the ground, below the key for the space bar, beside the count. For tests and
    /// demonstrations.
    pub fn written(&self) -> [&str; 3] {
        self.act.written()
    }
    /// Says something fit for the occasion.
    pub fn say(&mut self, s: Say) {
        crate::lines::tell(s, &mut self.bubble, &mut self.bags, &mut self.rng);
    }
    /// The same, but people wait for this: they have just asked for something, whatever goes on meanwhile. In a game it stands
    /// beside the count. Else its bubble says it, so that it can be read: at once, or as soon as its beak is empty and nobody
    /// holds it.
    pub(crate) fn answer(&mut self, s: Say) {
        // (Beside the count there is no room for a second sentence.)
        let plain = crate::lines::nth(s, 0).0.split('。').next().unwrap_or_default();
        if !self.act.news(plain) {
            let words = crate::lines::pick(s, &mut self.bags, &mut self.rng).0;
            self.answers(words);
        }
    }
    /// The same with these words.
    pub(crate) fn answers(&mut self, words: &'static str) {
        self.promised = Some((words, 0.0));
        self.settle_up(0.0);
    }
    fn settle_up(&mut self, dt: f32) {
        let Some((words, late)) = self.promised else { return };
        if late + dt < WAITS && (self.press != Press::None || self.act.mute()) {
            self.promised = Some((words, late + dt));
        } else {
            self.promised = None;
            self.bubble.insist(words);
        }
    }
    /// Its belly says this, on this side of it if there is room (see `Ctx::mutter`).
    pub fn mutter(&mut self, words: &str, side: f32) {
        let spot = self.spot + Vec2::X * self.act.voice() * self.unit();
        self.bubble.mutter(words, bubble::beside(words, side, self.area(), spot, self.unit() * self.pose.size, self.letters));
    }
    /// What stands in its bubble now.
    pub fn words(&self) -> Option<&str> {
        self.bubble.words()
    }
    pub fn ask(&mut self, a: Ask) {
        self.asks.push(a);
    }
    /// What the program around us should do, since the last call.
    pub fn asks(&mut self) -> Vec<Ask> {
        std::mem::take(&mut self.asks)
    }

    /// `now` is the clock on the wall.
    pub fn tick(&mut self, dt: f32, now: Now) {
        let now = now.later(self.skew);
        let gap = now.unix - self.now.unix;
        self.now = now;
        let apart = dt.max(gap as f32);
        // (Never quite nothing, for all that is divided by it: some browsers show two pictures at the same moment.)
        let dt = if dt > 1e-4 { dt.min(0.25) } else { 1e-4 };
        if gap < -1.0 {
            self.set_back(gap);
        } else if gap > 300.0 {
            self.brain.away(gap as f32, now.unix);
            self.memory.turns(now.later(-gap), now);
        }
        // Hidden, it is as good as in front of a full screen: nobody can see what it does.
        let world = World { hush: self.world.hush || self.hidden, ..self.world };
        self.miss(apart, world.hush);
        let gone = self.memory.trip.is_some();
        if let Some(t) = &mut self.memory.trip {
            t.step(now.unix);
        }
        if self.brooding().is_some() && !self.act.asleep() {
            self.mood.still(now);
        } else {
            self.mood.tick(now, &self.settings, &self.world, self.act.asleep() || gone, self.hidden || self.world.hush);
        }
        // Held by them, or in the middle of a game they play with it: that is as good as touching it.
        let together = self.press != Press::None || self.asked && self.act.busy() && self.world.quiet < 5.0 || self.doing() == acts::daily::BITE;
        self.alone = if together { 0.0 } else { self.alone + dt.max(gap as f32) };
        let (night, brooding) = (self.bedtime(), self.brooding());
        self.since += dt;
        self.act_t += dt;
        self.on = self.area();
        self.grow(dt);
        let unit = self.unit();
        let area = self.area();
        let mut goal = Pose::default();
        guest::begins(self);
        let mut step = Vec2::ZERO;
        let touches = std::mem::take(&mut self.touches);
        let before = self.cues.len();
        // One stage after the other: a game does not begin before that of the last one has been put away. (Nor with a press from before:
        // its stage would be there at once.)
        let waits = self.rolls_up() && self.act.stage().is_some();
        // (The skin is as it is in the last picture, so that is looked at through the camera of that: a page may have other pixels by now.)
        let cam = self.lens.unwrap_or_else(|| {
            let at = self.spot - self.corner();
            Cam::new(at.x, at.y, unit, self.eye()[0])
        });
        let skin = Skin { rig: &self.rig, cam };
        let flow = {
            let mut c = Ctx {
                dt,
                t: self.act_t,
                pose: &mut goal,
                was: self.pose,
                plain: self.plain,
                soft: &mut self.soft,
                mood: &mut self.mood,
                memory: &mut self.memory,
                fx: &mut self.fx,
                sky: &mut self.sky,
                year: &mut self.year,
                desk: &mut self.desk,
                aide: &mut self.aide,
                rng: &mut self.rng,
                bags: &mut self.bags,
                cues: &mut self.cues,
                asks: &mut self.asks,
                settings: &self.settings,
                means: self.means,
                world,
                hidden: self.hidden,
                off: self.off,
                night,
                called: self.brain.wish.is_some_and(|w| w.rouses()),
                menu: self.brain.menu > 0.0,
                brooding,
                pines: self.pines.on(),
                now,
                spot: self.spot,
                home: &mut self.home,
                area,
                areas: &self.areas,
                unit,
                letters: self.letters,
                hangs: self.hangs,
                walk: &mut step,
                wall: std::mem::take(&mut self.wall),
                hand: &self.hand,
                poke: self.poke.take(),
                touches: &touches,
                skin,
                bubble: &mut self.bubble,
                sign: &mut self.sign,
                keeps: &mut self.keeps,
                guest: &mut self.guest,
                slip: &mut self.slip,
            };
            if waits { Flow::Stay } else { self.act.step(&mut c) }
        };
        self.pad.step(self.act.pads(), self.hand.pointer, area.scale, dt);
        if let Some(r) = &mut self.rest {
            let some = r.pack(dt);
            r.comes(&mut self.from);
            if !some {
                self.rest = None;
            }
        }
        let was = self.spot;
        self.spot += step * unit;
        // The edges of the screens are soft walls: they give a little, and push it back.
        if self.press == Press::None && !self.act.strays() {
            self.home = self.keep(self.home);
            let out = self.keep(self.spot) - self.spot;
            if out != Vec2::ZERO {
                self.wall = out / unit;
                self.spot += if out.length() < 0.5 { out } else { out * (1.0 - (-dt * 14.0).exp()) };
            }
        }
        self.fade += dt;
        self.trims();
        let k = if self.fade_len > 0.0 { smooth(0.0, self.fade_len, self.fade) } else { 1.0 };
        let mut pose = if k < 1.0 { gloom::over(&self.from, &goal, k) } else { goal };
        if k < 1.0 {
            // (Once, and not in every picture: with its back to us both ways are as long, and it would start on one of them and end on the
            // other.)
            self.turned += (goal.yaw - self.from.yaw - self.turned + PI).rem_euclid(TAU) - PI;
            pose.yaw = self.from.yaw + self.turned * k;
            Pond::out(&self.from, &goal, k, &mut pose);
        }
        self.plain = pose;
        together::pouts(self, &mut pose, dt);
        reads::wear(self, &mut pose, dt);
        self.mood.wear(&mut pose);
        let people = gloom::toward(self.hand.pointer, self.spot, unit);
        self.pines.wear(&mut pose, &self.mood, self.act.pace(), people, dt);
        self.awake = pose.face.eye;
        let asleep = self.act.asleep();
        // Whoever stands about does not stand to attention. Held, talking or doing something, it faces us.
        self.life.idle = self.press == Press::None && self.act.name() == "idle" && self.bubble.words().is_none();
        let breaths = if asleep { 11.0 } else { 14.0 + 4.0 * smooth(20.0, 90.0, self.mood.level) };
        self.life.add(&mut pose, dt, &mut self.rng, self.hand.pointer.map(|p| (p - self.spot) / unit), 300.0 * area.scale / unit, breaths);
        // A meal leaves its belly round for a while, and the wings lie on it. Pinched, a round one swings on for longer.
        let full = self.mood.plump();
        pose.breath += ROUND * full;
        pose.wing.iter_mut().for_each(|w| w.raise += 0.15 * full);
        self.worn.iter().flatten().for_each(|w| w.wear(&mut pose));
        crate::dress::tend(self, &mut pose, dt);
        if let Some(s) = &mut self.sign {
            s.wear(&mut pose, &mut self.soft, &mut self.cues, (self.spot.y - area.y) / unit, dt);
        }
        let on = (2.5 * full * dt).exp();
        self.soft.nodes[Node::Belly as usize].v *= on;
        self.soft.pinches.iter_mut().filter(|p| p.region == Region::Belly).for_each(|p| p.pull.v *= on);
        self.hand.tick(dt, self.spot, unit);
        let wing = pose.wing;
        self.hand.shape(&mut pose, self.act.numb(), self.act.lifts() || !self.act.firm());
        // The quilt holds them down.
        if self.act.bedded() {
            pose.wing = wing;
        }
        self.amid(&mut pose, dt);
        body::wear(self, &mut pose, dt);
        crate::acts::care::wear(self, &mut pose, dt);
        self.life.settle(&mut pose.face, dt);
        // The whole duck sways, then what hangs on it swings, then the flesh is drawn to where the fingers are.
        let moved = (self.spot - was) / unit;
        let feel = Feel::of(self.stuff, self.mood.spirit(), asleep).firmer(self.worn.iter().flatten().map(Worn::firm).sum());
        // On its back it lies in bed.
        self.soft.feel = if pose.pitch > 1.0 || self.act.bedded() { feel.in_bed() } else { feel };
        self.soft.sway(&mut pose, dt);
        self.soft.step(dt, &Rig::anchors(&pose), Vec3::new(moved.x, -moved.y, 0.0));
        if let Some(s) = &mut self.sign {
            s.wait(gap, self.world.quiet);
            s.fingers(&mut self.soft, self.hand.drawn(self.spot, unit), &self.rig, dt);
            if !s.hold(&mut pose, self.act.name(), &mut self.rig, &self.soft, self.spot / unit, dt) {
                self.sign = None;
            }
            for (r, was) in self.rig.reach.iter_mut().zip(&mut self.lets) {
                was.grip -= dt / LETS_GO;
                if was.grip > r.grip {
                    *r = *was;
                }
            }
        }
        if self.sign.is_none() {
            // The next one comes out of nothing.
            self.plain.stand = Stand { size: 0.0, grip: [0.0; 2], ..Stand::default() };
            for (r, to) in self.rig.reach.iter_mut().zip(self.dress.reach(self.act.reach())) {
                // Whoever is cut short lets go at once: the wing needs a moment to come back.
                let left = r.grip - dt / LETS_GO;
                if to.grip > 0.0 {
                    *r = to;
                }
                r.grip = to.grip.max(left).max(0.0);
            }
            self.lets = self.rig.reach;
        }
        let lifted = self.fingers(&pose, dt);
        if !self.spot.is_finite() {
            return self.mend();
        }
        self.fx.step(dt);
        self.sky.step(dt, self.spot, unit, &mut self.rng);
        year::tend(self, dt, moved);
        together::tend(self, dt);
        grow::tend(self, dt, moved);
        guest::tend(self, dt);
        self.bubble.step(dt);
        self.settle_up(dt);
        glide(&mut self.rig.daylight, self.act.daylight(), 0.5, dt);
        // What it shows of its mood changes slowly: so does its colour.
        self.rig.pale = self.mood.pale();
        self.pose = pose;
        // (Here, before anything else begins: what it has done until now is what this is about.)
        if self.silent() {
            self.cues.truncate(before);
        }
        // It was over just when somebody lifted it off the desktop: what comes next is being carried.
        if lifted {
            return;
        }
        if !matches!(flow, Flow::Then(_)) {
            if let Some(a) = brain::urge(self) {
                let asked = std::mem::take(&mut self.brain.asked);
                let own = !asked && brain::own(self, a.name());
                let a = acts::sign::free(self, a, asked);
                self.play(a, 0.35);
                (self.asked, self.own) = (asked, own);
                return;
            }
        }
        match flow {
            Flow::Stay => {}
            Flow::Done => {
                let next = brain::next(self);
                self.play(next, 0.30);
                self.own = true;
            }
            Flow::Then(a) => {
                let was = (self.asked, self.own);
                self.play(a, 0.30);
                (self.asked, self.own) = was;
            }
        }
    }

    /// It is `apart` seconds later than the last time. More than a second without a picture, and a game waits for people: they
    /// were elsewhere. (Of a program that never draws, a test, only the clock counts.)
    fn miss(&mut self, apart: f32, hush: bool) {
        self.hushed = if hush { self.hushed + apart } else { 0.0 };
        self.dark = self.dark.map(|d| d + apart);
        let missed = apart > GAP || self.hushed > GAP || apart > 0.3 * GAP && self.dark.is_some_and(|d| d > GAP);
        if missed && self.act.stage().is_some() && self.brain.menu == 0.0 {
            self.touches.push(Touch::Gap(apart));
        }
    }
    /// This cannot happen. But if a number should ever break, it does not stay nowhere for good: it stands at home, in one
    /// piece, and nobody holds it.
    fn mend(&mut self) {
        (self.press, self.hand, self.soft) = (Press::None, Hand::default(), Soft::default());
        (self.pose, self.plain) = (Pose::default(), Pose::default());
        self.spot = if self.home.is_finite() { self.home } else { Vec2::ZERO };
        self.stood = self.spot;
        self.come_home();
        self.play(Box::new(acts::idle::Idle::default()), 0.0);
        self.redraw();
    }
    /// How it feels between fingers, for people to choose: 0 sticky rice, 1 jelly (as it comes), 2 firm rubber. At any
    /// time, also while it wobbles. It is not kept: whoever offers the choice tells it again when the program starts.
    pub fn feel(&mut self, stuff: u8) {
        self.stuff = stuff.min(2);
    }
    /// Where a spot of the duck (at rest, see look.rs) is seen on the desktop now, wobble and all. For tests and
    /// demonstrations.
    pub fn where_is(&self, rest: Vec3) -> Vec2 {
        let (part, way, swing) = self.rig.way(&self.pose, &self.soft, rest, None);
        self.desk_cam().at(way.transform_point3(rest + swing + self.soft.on(part).give(rest)))
    }
    pub fn pose(&self) -> &Pose {
        &self.pose
    }
    /// Where the balls of its feet are on the desktop in the picture just drawn: the foot on the right of the picture, the
    /// other one. For tests and demonstrations.
    pub fn feet(&self) -> [Vec2; 2] {
        [0, 1].map(|i| self.corner() + self.rig.sole(i))
    }

    /// Where its face is on the desktop, while it just stands about there, or lets people wait: a menu beside that lets them see how it
    /// reads along. It goes down to where its beak gets while it swallows at something to eat, and hops at a game. Who lies there flat has
    /// its face somewhere else: then it is around its eyes and its beak, with some room for it to turn its head.
    pub fn face(&self) -> Option<Area> {
        const BROW: Vec3 = Vec3::new(0.44, 1.38, 0.48);
        const BEAK: Vec3 = Vec3::new(0.23, 1.02, 0.78);
        const ROOM: f32 = 0.14;
        let (u, free) = (self.unit(), (!self.act.busy() || self.doing() == together::BALK) && !self.asleep() && !self.hidden && self.doing() != "edge" && self.gone().is_none());
        if !free {
            return None;
        }
        let area = |a: Vec2, b: Vec2| Area { x: a.x, y: a.y, w: b.x - a.x, h: b.y - a.y, scale: self.area().scale };
        let up = self.spot - Vec2::new(0.82, 2.05) * u;
        let down = up + Vec2::new(1.64, 1.37 + self.droops()) * u;
        let (cam, turned) = (self.desk_cam(), Vec3::new(-1.0, 1.0, 1.0));
        let spots = [BROW, BROW * turned, BEAK, BEAK * turned].map(|q| cam.at(Rig::place(&self.pose, q)));
        let (from, to) = spots.iter().fold((spots[0], spots[0]), |(a, b), q| (a.min(*q), b.max(*q)));
        Some(if self.pose.roll.cos() > 0.0 && from.cmpge(up).all() && to.cmple(down).all() { area(up, down) } else { area(from - ROOM * u, to + ROOM * u) })
    }
    /// So much further down than on an ordinary day the tip of its beak is, for it hangs its head when it does not feel well (duck units).
    fn droops(&self) -> f32 {
        let (well, mut worn) = (Pose::default(), Pose::default());
        self.mood.wear(&mut worn);
        // (The tip of the lower half; and the camera looks down a little.)
        let tip = |p: &Pose| Cam::new(0.0, 0.0, 1.0, self.act.tilt()).at(Rig::place(p, Vec3::new(0.0, 1.06, 0.80))).y;
        (tip(&worn) - tip(&well)).max(0.0)
    }

    /// The camera in desktop pixels (for the picture itself see `frame`).
    pub(crate) fn desk_cam(&self) -> Cam {
        Cam::new(self.spot.x, self.spot.y, self.unit(), self.eye()[0])
    }
    /// How the act is looked at: how much from above, how far beside its spot what it says hangs, and how high the top of its head is
    /// for that. Every act has its own way, and what the last one had glides over to that along with the pose: else all that is there
    /// would be somewhere else from one picture to the next.
    fn eye(&self) -> [f32; 3] {
        let own = [self.act.tilt(), self.act.voice(), self.act.crown(&self.pose)];
        // (In bed at once, for nobody has seen it get there: then nothing is left of what there was before.)
        if self.fade >= self.fade_len || self.act.asleep() {
            return own;
        }
        let k = smooth(0.0, self.fade_len, self.fade);
        std::array::from_fn(|i| lerp(self.eyed[i], own[i], k))
    }
    /// The top left corner of the picture on the desktop.
    pub(crate) fn corner(&self) -> Vec2 {
        let (r, unit) = (self.sheet(), self.unit());
        Vec2::new((self.spot.x - r.left * unit).floor(), (self.spot.y - r.up * unit).floor())
    }
    pub(crate) fn room(&self) -> Room {
        // (What it has left behind is drawn there; in steps, or the picture would be made anew all the time.)
        let (by, more) = (self.left(), |v: f32| (v.max(0.0) * 2.0).ceil() * 0.5);
        let mut r = self.rest.iter().fold(self.act.room(), |a, r| {
            let r = r.room();
            a.with(Room { left: r.left + more(-by.x), right: r.right + more(by.x), up: r.up + more(-by.y), down: r.down + more(by.y) })
        });
        for s in [self.sky.room(), self.year.as_ref().map(Year::room), self.nest.as_ref().map(Nest::room), self.guest.as_ref().map(Guest::room), self.pad.room(self.spot, self.unit)].into_iter().flatten() {
            r = r.with(s);
        }
        r = r.with(self.old);
        // Fingers draw it out further than it ever goes by itself, most of all the wings that hold a sign out.
        if !self.soft.pinches.is_empty() {
            let side = if self.sign.is_some() { 2.35 } else { 2.0 };
            r = r.with(Room { left: side, right: side, down: 0.75, ..r });
        }
        // More sky while it says something, and only then: every row of the picture costs. (Enough for its curl, too, which
        // shoots up when it yawns or bounces: else its words would jump to its side in the middle of a sentence.)
        if self.bubble.words().is_some() {
            let k = self.script() / self.unit * self.bubble.grown(self.script(), self.unit);
            let last = if self.fade < self.fade_len { self.eyed[2] } else { 0.0 };
            r.up = r.up.max(self.act.crown(&Pose::default()).max(last) + 0.25 + self.bubble.height() * k);
            // (Nothing of it is drawn off the screen.)
            let (a, x) = (self.area(), self.act.voice());
            let edge = [self.spot.x - a.x, a.x + a.w - self.spot.x].map(|e| e / self.unit);
            let far = self.bubble.sides().map(|s| if s > 0.0 { bubble::LOIN * self.pose.size + s * k } else { 0.0 });
            let side = |i: usize, x: f32| if far[i] > 0.0 { (far[i] + x).min(edge[i]).max(0.0) } else { 0.0 };
            r = r.with(Room { left: side(0, -x), right: side(1, x), up: 0.0, down: 0.0 });
        }
        r
    }

    /// The room there is, with what has been added because something went further.
    fn sheet(&self) -> Room {
        let (r, [left, up, right, down]) = (self.room(), self.spill);
        Room { left: r.left + left, right: r.right + right, up: r.up + up, down: r.down + down }
    }
    /// The sides of the picture (left, top, right, bottom) that something touches: there it may be cut off. `new`: where
    /// it may be another one than last time, on `body` and on `air`.
    fn touched(&self, new: [Block; 2]) -> [bool; 4] {
        let (w, h) = (self.body.w, self.body.h);
        let mut sides = [false; 4];
        for (c, [l, t, r, b]) in [&self.body, &self.air].into_iter().zip(new) {
            let (row, column) = (|y: usize| (l..r).any(|x| c.px[y * w + x][3] > 0), |x: usize| (t..b).any(|y| c.px[y * w + x][3] > 0));
            sides[0] |= l == 0 && column(0);
            sides[1] |= t == 0 && row(0);
            sides[2] |= r == w && column(w - 1);
            sides[3] |= b == h && row(h - 1);
        }
        // (The bubble is never cut off: it says so when there is not enough room for it.)
        sides[1] |= self.bubble.short[0];
        sides[3] |= self.bubble.short[1];
        sides
    }

    /// The pages of its flip-book, how many bytes they take, and whether people see one of them now: for measuring.
    pub fn pages(&self) -> (usize, usize, bool) {
        let (n, bytes) = self.book.size();
        (n, bytes, self.book.is_open())
    }
    /// Forgets the last picture: the next one is drawn from scratch.
    pub fn redraw(&mut self) {
        (self.last, self.under) = (Last::Lost, None);
        (self.shade, self.shown) = ((None, None, None), None);
        self.book.close();
    }

    /// Draws this moment. The pictures are kept, and only what has moved since the last call is drawn again. Where
    /// something goes up to the edge of the picture, that grows a little and is drawn once more, until nothing is cut off.
    /// It stays that large as long as the act goes on.
    pub fn frame(&mut self) -> Frame<'_> {
        let mut new = self.paint();
        loop {
            let (sides, was) = (self.touched(new), self.spill);
            for (more, _) in self.spill.iter_mut().zip(sides).filter(|s| s.1) {
                *more = (*more + SPILL).min(SPILLS);
            }
            if self.spill == was {
                break;
            }
            new = self.paint();
        }
        let Vec2 { x, y } = self.corner();
        Frame { x: x as i32, y: y as i32, body: &self.body, air: &self.air, parts: new, same: new == [[0; 4]; 2] }
    }
    /// Gives the parts of `body` and `air` that may be others than last time.
    fn paint(&mut self) -> [Block; 2] {
        let unit = self.unit();
        let scale = self.script();
        let r = self.sheet();
        let (w, h) = (((r.left + r.right) * unit).ceil() as usize, ((r.up + r.down) * unit).ceil() as usize);
        let Vec2 { x, y } = self.corner();
        let [tilt, voice, crown] = self.eye();
        let cam = Cam::new(self.spot.x - x, self.spot.y - y, unit, tilt);
        if (w, h) != (self.raster.w, self.raster.h) {
            self.raster.resize(w, h);
            self.rig.trim();
            self.redraw();
        }
        // Nobody sees less, however fine the screen is.
        self.raster.still = 0.2 * scale;
        // Its guest first, on a sheet of its own; then the same rig is bent for our duck. Nothing of the last picture is of use with that.
        let host = body::size(&self.memory.grow);
        let mut other = None;
        if self.guest.is_some() || self.other.is_some() {
            self.redraw();
            other = self.other.take();
        }
        if let Some(g) = &self.guest {
            let c = other.get_or_insert_with(Canvas::default);
            c.clear(w, h);
            g.draw(&mut self.rig, &mut self.raster, c, &cam, host, scale);
        } else if other.take().is_some() {
            crate::props::dress::forget();
        }
        self.rig.bend(&self.pose, &self.soft, &cam);
        self.lens = Some(cam);
        self.rig.pin(&self.pose, &self.soft);
        // What an act that was cut short is still putting away, there where it was, and the act itself.
        let there = cam.beside(self.left() * unit);
        let acts = || self.rest.iter().map(|r| (r, &there)).chain([(&self.act, &cam)]);
        for (a, cam) in acts() {
            a.props(&mut self.rig, cam);
        }
        if let Some(y) = &self.year {
            y.draw(&mut self.rig, &cam);
        }
        if let Some(n) = &self.nest {
            n.draw(&mut self.rig, &cam);
        }
        if self.act.shows_duck() {
            self.worn.iter().flatten().for_each(|w| w.draw(&mut self.rig, &cam));
            self.dress.draw(&mut self.rig, &cam);
            self.looks.body.draw(&mut self.rig, &cam);
            self.looks.care.draw(&mut self.rig, &cam);
        }
        if let (Some(s), true) = (&self.sign, self.act.shows_duck()) {
            s.draw(&mut self.rig, &cam);
            s.board(&cam).into_iter().for_each(keep_clear);
        }
        // Flat things behind the duck come first. After a picture without any the canvas is not wiped for that: most acts
        // have none, and then the duck stays where it is.
        let mut alone = self.last == Last::Body;
        loop {
            if !alone {
                self.body.clear(w, h);
            }
            self.body.forget();
            acts().for_each(|(a, cam)| a.behind(&mut self.body, cam));
            if !alone || !self.body.used() {
                break;
            }
            alone = false;
        }
        if let (Some(g), Some(c)) = (&self.guest, &other) {
            if !g.front {
                self.body.over(c);
            }
        }
        let under = self.body.drawn();
        let mut flat = self.body.used();
        let duck = self.act.shows_duck();
        // What moves far has to be drawn anew anyhow. But in bed, say, the duck only breathes, and all around it stands still.
        let calm = self.rig.stride.is_none_or(|s| s < 2.0 * scale) && other.is_none();
        // Awake or in somebody's hand no moment is like another one.
        let sleeps = self.act.asleep() && other.is_none() && !alone && self.press == Press::None && !self.hand.busy() && self.growth == 0.0;
        let was_page = self.book.is_open();
        if !sleeps {
            self.book.close();
        }
        // What has a name need not be looked at again to know that it is the same.
        let (named, mut below) = (under.part == [0; 4], under.names);
        if (calm && !alone || sleeps) && !(named && self.under == Some(below)) {
            let sum = self.raster.below(if flat { &self.body.px[..] } else { &[] });
            if !named {
                below = sum;
            }
            self.under = named.then_some(below);
        }
        let (rig, pose) = (&self.rig, &self.pose);
        let page = if sleeps { self.book.turn(&mut self.body, below, book::NEAR * scale, &|was, most| rig.far(was, pose, duck, unit, most)) } else { None };
        let turned = page.is_some();
        if turned && self.book.goes_by_itself() {
            // What only drawing needs is given back until then.
            self.clean = Canvas::default();
            (self.last, self.under) = (Last::Lost, None);
        }
        let part = if let Some(p) = page {
            p
        } else if alone {
            self.rig.renew(&mut self.raster, &mut self.body.px, &[], &self.pose, duck, unit)
        } else if calm {
            let under = if flat { &self.body.px[..] } else { &[] };
            let part = if self.last == Last::Clean {
                self.rig.renew(&mut self.raster, &mut self.clean.px, under, &self.pose, duck, unit)
            } else {
                self.clean = self.body.clone();
                self.rig.draw(&mut self.raster, &mut self.clean.px, &self.pose, duck, unit);
                [0, 0, w, h]
            };
            self.body.px.copy_from_slice(&self.clean.px);
            if sleeps {
                self.book.keep(self.rig.mark(&self.pose, duck), below, &self.clean);
            }
            part
        } else {
            self.rig.draw(&mut self.raster, &mut self.body.px, &self.pose, duck, unit);
            [0, 0, w, h]
        };
        // That is counted from the last picture drawn. If people saw a page since, all of it may look a little different.
        let part = if was_page && !turned { [0, 0, w, h] } else { part };
        if sleeps && !turned {
            // The next one that has to be drawn may be a long time off.
            self.raster.tidy();
        }
        self.dark = Some(0.0);
        // (With a guest here it has always just been somebody else.)
        self.speed = self.rig.stride.filter(|_| !turned && other.is_none()).map(|s| s.max(self.rig.twitch) / scale / self.since.max(1e-3));
        self.since = 0.0;
        // (Before anything in front of it: behind the edge of the screen there must be nothing, not even this.)
        let click = self.hand.clicked(self.area().scale).map(|h| (h.to - Vec2::new(x, y), AROUND * self.area().scale));
        let rims = if duck && !(alone && part == [0; 4] && self.rig.click == click) { self.rig.rim(&mut self.body, scale, alone, click) } else { [0; 4] };
        if let (Some(g), Some(c)) = (&self.guest, &other) {
            if g.front {
                self.body.over(c);
            }
        }
        self.body.forget();
        acts().for_each(|(a, cam)| a.front(&mut self.body, cam));
        self.pad.draw(&mut self.body, Vec2::new(x, y));
        // The shadow lies on the desktop, but not on the duck: it is drawn again when one of them has changed there.
        let mut stands = Pose { squash: self.pose.squash + self.soft.squash, ..self.pose };
        stands.foot.iter_mut().zip(self.soft.slipped()).for_each(|(f, by)| f.at += by);
        let shade = (self.act.casts().then(|| Fx::under(&stands, &cam, self.act.grounded())), self.year.as_ref().map(Year::under), self.nest.as_ref().map(Nest::under));
        let low = (cam.y - 0.5 * unit).max(0.0) as usize;
        let kept = shade == self.shade && !self.air.used() && part[3] <= low;
        if !kept {
            self.air.clear(w, h);
            if shade.0.is_some() {
                self.fx.shadow(&mut self.air, &self.body, &stands, &cam, self.act.grounded());
            }
            if let Some(y) = &self.year {
                y.shade(&mut self.air, &self.body, &cam);
            }
            if let Some(n) = &self.nest {
                n.shade(&mut self.air, &self.body, &cam);
            }
            if let Some(g) = &self.guest {
                g.shade(&self.fx, &mut self.air, &self.body, &cam, host);
            }
            self.fx.lying(&mut self.air, &cam);
            self.shade = shade;
        }
        let shadow = if kept { [0; 4] } else { self.air.drawn().part };
        self.air.forget();
        self.sky.floor(&mut self.air, &self.body, &cam);
        // (What was cut short has things on the ground until they are put away.)
        acts().for_each(|(a, cam)| a.ground(&mut self.air, &self.body, cam));
        acts().for_each(|(a, cam)| a.air(&mut self.air, cam));
        if duck {
            self.looks.care.air(&mut self.air, &self.rig, &self.pose, &self.soft, &cam);
        }
        self.sky.air(&mut self.air, &self.body, &cam);
        let a = self.area();
        let edge = [a.x - x, a.y - y, a.x + a.w - x];
        self.fx.beside(&mut self.air, &self.body, &self.rig, &self.pose, &self.soft, &cam, edge);
        // A bubble that can be answered has to be where clicks land.
        self.bubble.within(edge[0], edge[1], edge[2]);
        self.bubble.floor = a.y + a.h - y;
        let sheet = if self.bubble.reply().is_some() { &mut self.body } else { &mut self.air };
        let from = Cam::new(cam.x + voice * unit, cam.y, unit, tilt);
        if duck && self.bubble.words().is_some() {
            // (Head down, the curl is the lowest of it.)
            let low = |part| self.rig.now(part, &cam).map(|p| cam.at(p).y).fold(f32::MIN, f32::max);
            let beak = low(if self.pose.roll.cos() < -0.5 { Part::Tuft } else { Part::BeakLow });
            self.bubble.head(&cam, crown, self.rig.peak(), beak);
        }
        self.bubble.spare = [self.spill[1], self.spill[3]].map(|s| (SPILLS - s) * unit);
        self.bubble.large = self.pose.size;
        self.bubble.draw(sheet, &from, crown, scale);
        flat |= self.body.used();
        // (`clean` still shows what was drawn before a page was turned up.)
        self.last = match (flat, !alone && calm) {
            _ if turned => self.last,
            (false, _) => Last::Body,
            (true, true) => Last::Clean,
            (true, false) => Last::Lost,
        };
        if other.is_some() {
            self.last = Last::Lost;
            self.other = other;
        }
        if self.last != Last::Clean {
            self.clean = Canvas::default();
        }
        // Where may there be anything else than last time?
        let (front, air, all) = (self.body.drawn(), self.air.drawn(), [0, 0, w, h]);
        let parts = match self.shown {
            Some([f, a]) => [
                if f.names != front.names { all } else { [part, rims, f.part, front.part].into_iter().fold([0; 4], join) },
                if a.names != air.names { all } else if kept { air.part } else { join(join(shadow, air.part), a.part) },
            ],
            None => [all; 2],
        };
        let below = if kept { self.shown.map_or(all, |s| s[1].part) } else { shadow };
        self.shown = Some([front, Drawn { part: join(below, air.part), ..air }]);
        parts
    }

    /// What it does by itself is not to be heard, only how it answers a touch; in quiet company neither, though that is
    /// what they have asked for. All the rest is, unless nobody has touched it for a while.
    fn silent(&self) -> bool {
        let egg = self.brooding().is_some() && self.doing() == "brood";
        let heard = if self.own || egg { ANSWER } else { ALONE };
        // (Whatever they did before it began was not meant for this.)
        self.alone > heard || self.own && self.alone > self.act_t
    }
    /// Sounds that began since the last call.
    pub fn cues(&mut self) -> Vec<Cue> {
        let mut cues = std::mem::take(&mut self.cues);
        body::voice(&self.memory.grow, &mut cues, &mut self.rng);
        self.throat.tire(&mut cues, self.now.unix);
        cues
    }

    /// Pictures a second that are worth drawing now. The rule is in pace.rs.
    pub fn pace(&self) -> f32 {
        self.wants().1
    }
    /// The same, and who wants the most of them.
    pub fn wants(&self) -> pace::Ask {
        let unit = self.unit / self.area().scale;
        let some = |yes: bool| if yes { pace::USUAL } else { 0.0 };
        // While its calendar loses its last page, that is what goes on here.
        let year = self.year.as_ref().is_some_and(Year::lively);
        pace::wants(&pace::Moment {
            hidden: self.hidden,
            hand: self.press != Press::None || self.hand.busy() || self.growth != 0.0,
            company: self.alone < ANSWER || self.life.follows(),
            left: self.world.quiet > pace::WHILE && !(self.asked && self.act.busy()),
            asleep: self.act.asleep(),
            act: if year { ("year", pace::QUICK) } else { (self.act.name(), self.act.pace()) },
            speed: self.speed,
            alone: self.last == Last::Body && !self.air.used(),
            others: &[
                // A blink is small but quick. (One that is not there, or fast asleep, blinks, too, but nobody sees it.)
                ("lids", some(self.life.quick() && self.pose.life > 0.0 && self.act.shows_duck())),
                // From one act to the next all may set off; and what was cut short puts its things away.
                ("change", some(self.fade < self.fade_len || self.rest.is_some())),
                ("flesh", self.soft.pace(unit)),
                ("specks", self.fx.pace(unit)),
                ("sky", self.sky.pace()),
                ("pines", some(self.pines.lively)),
                ("menu", some(self.reads.lively())),
                ("guest", self.guest.as_ref().map_or(0.0, |g| g.pace(unit))),
                ("nest", some(self.nest.as_ref().is_some_and(Nest::lively))),
                ("sign", self.sign.as_ref().map_or(0.0, |s| s.pace(unit))),
                ("dress", self.dress.pace()),
                ("care", some(self.looks.care.lively())),
                ("worn", self.worn.iter().flatten().map(Worn::pace).fold(0.0, f32::max)),
            ],
            words: ("bubble", self.bubble.pace()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::Sound;

    /// It makes a sound in every step. By this name.
    struct Loud(&'static str);
    impl Act for Loud {
        fn name(&self) -> &'static str {
            self.0
        }
        fn busy(&self) -> bool {
            true
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            c.sound(Sound::Pop, 1.0, 1.0);
            Flow::Stay
        }
    }

    /// Nobody presses a button for minutes, and still they are playing with it. The chicks do not play for them.
    #[test]
    fn a_game_people_have_asked_for_is_heard_to_its_end() {
        let mut p = Pet::new(1, Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() });
        // So long after they have asked for it, or not: is it heard?
        let mut heard = |name, asked, quiet, secs: usize| {
            let from = p.now;
            p.play(Box::new(Loud(name)), 0.0);
            (p.asked, p.alone, p.world.quiet) = (asked, 0.0, quiet);
            for i in 1..=4 * secs {
                p.cues();
                p.tick(0.25, from.later(i as f64 / 4.0));
            }
            !p.cues().is_empty()
        };
        // Is the mouse in use?
        assert!(heard("catch", true, 0.5, 120));
        assert!(!heard("catch", true, 60.0, 120));
        assert!(!heard("catch", false, 0.5, 120));
    }

    /// In quiet company, too, a meal is heard; the egg is not, but for what a finger does to it.
    #[test]
    fn on_its_egg_it_is_silent_and_what_people_ask_for_is_not() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        for (name, secs, heard) in [("feed", 20, true), ("react", 6, true), ("brood", 3, true), ("brood", 6, false)] {
            let mut p = Pet::new(1, start);
            p.memory.quiet = start.unix + 3600.0;
            p.play(Box::new(Loud(name)), 0.0);
            p.world.quiet = 60.0;
            for i in 1..=4 * secs {
                p.cues();
                p.tick(0.25, start.later(i as f64 / 4.0));
            }
            assert_eq!(!p.cues().is_empty(), heard, "{name}, {secs} seconds after the last touch");
        }
    }

    /// They pinch it once, or stroke it, and go on with their work: whatever it takes up by itself after that is silent, for
    /// as long as they leave it alone. What they do to it in the middle of that is heard, and so is what they choose.
    #[test]
    fn left_alone_it_plays_without_a_sound() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut films = 0;
        for seed in 0..24 {
            let mut p = Pet::new(seed, start);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(800.0, 700.0);
            // Most of them have just met it: then its first film comes soon.
            p.memory.born = start.unix - if seed % 4 == 0 { 4e6 } else { 60.0 };
            p.begin();
            let mut t = 0.0;
            let mut run = |p: &mut Pet, secs: f32| {
                let mut heard = vec![];
                for _ in 0..(secs * 30.0) as usize {
                    t += 1.0 / 30.0;
                    p.world.quiet += 1.0 / 30.0;
                    p.tick(1.0 / 30.0, start.later(t));
                    heard.extend(p.cues().iter().map(|c| (p.doing(), c.sound, t)));
                }
                heard
            };
            run(&mut p, 5.0);
            p.frame();
            let at = p.spot + Vec2::new(44.0, -118.0);
            assert!(p.pointer(Pointer::Down(at)));
            run(&mut p, 0.4);
            p.pointer(Pointer::Up(at));
            p.pointer(Pointer::Move(Vec2::new(20.0, 20.0)));
            p.world.quiet = 0.0;
            assert!(!run(&mut p, 4.0).is_empty(), "seed {seed}: a pinch is heard");
            let after: Vec<_> = run(&mut p, 120.0).into_iter().collect();
            assert!(after.is_empty(), "seed {seed}: {after:?}");
            films += p.brain.film.len().min(1);
            // In the middle of something of its own: a poke is answered, and then it is silent again.
            p.play(Box::new(Loud("film")), 0.0);
            p.own = true;
            assert!(run(&mut p, 1.0).is_empty());
            p.alone = 0.0;
            assert!(!run(&mut p, 1.0).is_empty());
            run(&mut p, 4.0);
            assert!(run(&mut p, 1.0).is_empty());
            // They ask for something.
            p.play(Box::new(acts::idle::Idle::default()), 0.0);
            p.command(crate::menu::id::ROPE);
            assert!(!run(&mut p, 10.0).is_empty(), "seed {seed}: a game is heard");
        }
        assert!(films > 12, "only {films} of them have played a film: that proves nothing");
    }

    /// Its menu is open, right below its face. What people have their pointer on in there makes it swallow, hop and shrink; and it may be
    /// letting them wait already. Its beak never gets behind the menu.
    #[test]
    fn no_menu_beside_its_face_covers_its_beak() {
        use crate::menu::id::{CATCH, DO, EAT, ROPE, SIGN};
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let foods = (EAT..EAT + crate::props::food::NAMES.len() as u32).chain([ROPE, CATCH, SIGN, DO]);
        // (So far to the side the menu opens, and so far down in it their pointer is, in pixels.)
        let all = foods.map(|l| (l, "")).chain(["peeks", "deaf", "deflates"].map(|w| (ROPE, w))).flat_map(|l| [(40.0, 20.0), (40.0, 90.0), (-60.0, 90.0), (120.0, 250.0)].map(|at| (70.0, l, at)));
        // (Out of sorts it hangs its head.)
        let low = [5.0, 15.0, 30.0, 45.0].into_iter().flat_map(|mood| [(ROPE, (40.0, 20.0)), (EAT, (-60.0, 90.0)), (SIGN, (120.0, 250.0))].map(|(l, at)| (mood, (l, ""), at)));
        let mut bad = vec![];
        for (mood, (line, waits), (side, down)) in all.chain(low) {
            let mut p = Pet::new(7, start);
            p.mood.set(mood);
            (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 1200.0, scale: 1.0 }], Vec2::new(800.0, 700.0));
            p.memory.born = start.unix - 40.0 * 86_400.0;
            p.play(acts::by_name(if waits.is_empty() { "idle" } else { "balk" }, waits).unwrap(), 0.0);
            let (mut low, mut rim) = (f32::MIN, f32::MAX);
            for i in 1..=270 {
                p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                match i {
                    ..30 => continue,
                    30 => { p.menu(); }
                    36 => {
                        p.over(line);
                        let face = p.face().unwrap();
                        p.pointer(Pointer::Move(Vec2::new(p.spot.x + side, face.y + face.h + down)));
                    }
                    _ => {}
                }
                // (A third of the pictures tell as much as all.)
                if i % 3 > 0 {
                    continue;
                }
                p.frame();
                let (corner, face) = (p.corner(), p.face().expect("the menu does not know where its face is"));
                let cam = Cam::new(p.spot.x - corner.x, p.spot.y - corner.y, p.unit(), p.act.tilt());
                // (With the line around it.)
                let beak = p.rig.now(Part::BeakLow, &cam).map(|q| cam.at(q).y).fold(f32::MIN, f32::max) + corner.y + crate::light::pen(p.unit());
                let up = |y: f32| (p.spot.y - y) / p.unit();
                (low, rim) = (if up(beak) < up(low) { beak } else { low }, face.y + face.h);
            }
            if low > rim {
                bad.push(format!("mood {mood}, line {line} {waits}, {side} {down}: the menu covers {:.1} pixels of its beak", low - rim));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Flat on its belly it has its face beside the place where that is while it stands: whoever asks where it is, a menu, is told where its
    /// eyes and its beak really are. And of whoever stands there the same as ever.
    #[test]
    fn one_that_lies_there_has_its_face_somewhere_else() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        for (mood, act) in [(0.0, "gloom"), (12.0, "sit"), (12.0, "low"), (60.0, "idle")] {
            let mut p = Pet::new(7, start);
            p.mood.set(mood);
            (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 1200.0, scale: 1.0 }], Vec2::new(800.0, 700.0));
            p.home = p.spot;
            p.memory.born = start.unix - 40.0 * 86_400.0;
            p.play(acts::by_name(act, "").unwrap(), 0.0);
            let (mut out, mut asked) = (0.0f32, 0);
            for i in 1..=900 {
                p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                // (Wherever it looks, and as soon as it has got there.)
                if i < 240 || i % 6 > 0 || p.doing() != act {
                    continue;
                }
                let (Some(f), u) = (p.face(), p.unit()) else { continue };
                asked += 1;
                if act == "idle" {
                    let [x, y, w, h] = [f.x - p.spot.x, f.y - p.spot.y, f.w, f.h].map(|v| (v / u * 100.0).round() as i32);
                    assert!([x, y, w] == [-82, -205, 164] && (137..145).contains(&h), "it stands there, and its face is at {x} {y}, {w} by {h}");
                }
                for m in [1.0, -1.0] {
                    // The outer rim of its eye, the lower one, and the corner of its beak.
                    for q in [Vec3::new(0.44 * m, 1.26, 0.45), Vec3::new(0.34 * m, 1.13, 0.55), Vec3::new(0.22 * m, 1.04, 0.74)] {
                        let q = p.where_is(q);
                        out = [f.x - q.x, q.x - f.x - f.w, f.y - q.y, q.y - f.y - f.h].into_iter().fold(out, |o, v| o.max(v / u));
                    }
                }
            }
            assert!(asked > 60, "{act}: its menu can be opened in {asked} of 110 pictures");
            assert!(out < 0.04, "{act}: its eyes and its beak are up to {out} duck units outside of what the menu knows as its face");
        }
    }

    /// Whatever breaks, it is not gone for good.
    #[test]
    fn nowhere_is_no_place_to_stay() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, start);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(500.0, 700.0);
        p.come_home();
        let home = p.home;
        p.tick(0.1, start.later(0.1));
        p.soft.grab(Region::Head, Vec3::NAN, Vec3::Z);
        p.spot = Vec2::NAN;
        for i in 2..40 {
            p.tick(0.1, start.later(i as f64 * 0.1));
            assert!(p.spot == home && p.pose.head.is_finite() && p.pose.at.is_finite(), "step {i}: {} {:?}", p.spot, p.pose);
        }
        let f = p.frame();
        assert!(f.body.px.iter().filter(|c| c[3] > 0).count() > 5000, "nothing to be seen of it");
    }

    /// It has come home with wet feet, in the time machine: the prints go with the hours that have not been. Those of a real
    /// trip dry in their own time.
    #[test]
    fn what_has_not_been_leaves_no_prints() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        for turned in [true, false] {
            let mut p = Pet::new(1, start);
            p.memory.born = 1.7e9;
            p.begin();
            if turned {
                p.jump(3.0 * 3600.0, true);
            }
            p.tick(0.1, start.later(0.1));
            for i in 0..5 {
                p.sky.print(Vec2::new(0.3 * i as f32, 0.0), 0.5, 1.0);
            }
            let wet = |p: &mut Pet, from: f64, secs: f64| {
                (1..=(secs * 10.0) as usize).for_each(|i| p.tick(0.1, start.later(from + i as f64 * 0.1)));
                p.sky.room().is_some()
            };
            assert!(wet(&mut p, 0.1, 5.0));
            p.present();
            assert!(wet(&mut p, 5.1, 0.3), "they vanish at a stroke");
            assert_eq!(wet(&mut p, 5.4, 1.2), !turned);
        }
    }

    /// Three days alone, it goes away through the rain, and then it is time for it to come home. That is half an hour later: the
    /// prints of its way out are dry before it sets a wet foot on the ground again, or nobody could tell one from the other.
    #[test]
    fn its_prints_are_dry_when_it_comes_home() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let (mut p, mut t) = (Pet::new(1, start), 0.0);
        (p.memory.born, p.areas, p.spot) = (1.7e9, vec![Area { x: 0.0, y: 0.0, w: 1200.0, h: 800.0, scale: 0.5 }], Vec2::new(600.0, 600.0));
        p.begin();
        let mut go = |p: &mut Pet, secs: f64| {
            (0..(secs * 30.0) as usize).for_each(|i| p.tick(1.0 / 30.0, start.later(t + i as f64 / 30.0)));
            t += secs;
        };
        p.command(crate::menu::id::DAYS);
        while p.doing() != "away" {
            go(&mut p, 1.0);
        }
        go(&mut p, 5.0);
        assert!(p.sky.room().is_some(), "it has gone with dry feet");
        p.command(crate::menu::id::RETURN);
        go(&mut p, 1.2);
        assert!(p.sky.room().is_none(), "the old ones are still wet");
        while p.sky.room().is_none() {
            assert_eq!(p.doing(), "back", "it has come home with dry feet");
            go(&mut p, 0.2);
        }
    }

    /// It has asked for much less picture than the duck needs.
    struct Tight;
    impl Act for Tight {
        fn name(&self) -> &'static str {
            "tight"
        }
        fn step(&mut self, _: &mut Ctx) -> Flow {
            Flow::Stay
        }
        fn room(&self) -> Room {
            Room { left: 0.5, right: 0.7, up: 0.9, down: 0.1 }
        }
    }

    #[test]
    fn the_picture_grows_until_nothing_is_cut_off() {
        let start = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, start);
        p.play(Box::new(Tight), 0.0);
        let mut sizes = Vec::new();
        for i in 0..90 {
            p.tick(1.0 / 30.0, start.later(i as f64 / 30.0));
            let feet = p.feet();
            let f = p.frame();
            let (w, h) = (f.body.w, f.body.h);
            for c in [f.body, f.air] {
                let edge = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
                assert!({ edge }.all(|(x, y)| c.px[y * w + x][3] == 0), "picture {i}: something touches the edge of {w} x {h}");
            }
            sizes.push((w, h));
            // Where it stands has nothing to do with that.
            assert!(i == 0 || feet[0].distance(p.feet()[0]) < 2.0, "picture {i}: it has jumped");
        }
        // Once is enough: afterwards it is as large as it has to be.
        sizes.dedup();
        assert!(sizes.len() <= 3, "{sizes:?}");
        // The next act begins with what it has asked for.
        p.play(Box::new(Loud("idle")), 0.0);
        p.tick(1.0 / 30.0, start.later(3.0));
        let (r, f) = (Room::default(), p.frame());
        assert!((f.body.w as f32 - (r.left + r.right) * f.body.w as f32 / 3.5).abs() < 2.0 && p.spill == [0.0; 4]);
    }
}
