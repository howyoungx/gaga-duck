//! The bridge to the browser: plain numbers in; pictures, texts and sounds out, as addresses into our memory.
//! The other side is site/gaga.js. Places are pixels of the canvas the page draws on: `fine` of them make one
//! pixel of the page's own (a CSS pixel).
mod snap;
mod tang;

use gaga_core::acts::idle::Idle;
use gaga_core::acts::leap::{self, Leap};
use gaga_core::acts::{self, Act};
use gaga_core::canvas::{Canvas, Px};
use gaga_core::glam::Vec2;
use gaga_core::memory::Memory;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Ask, Cursor, Means, Pet, Pointer, World, UNITS};
use gaga_core::synth::{self, Cue, Ring, Sound};
use gaga_core::town::{self, Mail};
use gaga_core::util::Now;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

struct Shell {
    pet: Pet,
    /// Pixels of the canvas per pixel of the page; how much bigger than on a real desktop it is shown; and how wide and
    /// high the desktop is, in pixels of the page.
    fine: f32,
    zoom: f32,
    room: Vec2,
    begun: bool,
    /// It has just come out of the egg that the page showed while all this was loaded.
    hatched: bool,
    /// There was a stage when the page spoke of all that last (see `desktop`).
    staged: bool,
    /// What people want to see, while it still has to get up for that, to come out, to put its sign away, or to come home.
    wanted: Option<Wanted>,
    /// The stage of a game, or its bed, has left it somewhere else than where it lives.
    astray: bool,
    /// They have had enough of the game: for so many seconds its cross is pressed as soon as there is one.
    stops: f32,
    /// For so many seconds it has been hiding behind the edge of the screen.
    hides: f32,
    cues: Vec<Cue>,
    told: [f32; 12],
    asks: VecDeque<Ask>,
    sheet: Sheet,
    /// The last text the page has asked for.
    text: String,
    /// Address and length of the text, for the page to read.
    span: [u32; 2],
    state: [f64; 17],
    aimed: [f32; 3],
    /// Where its face is (`face`).
    face: [f32; 4],
}

impl Shell {
    fn new(seed: u32, now: Now) -> Self {
        let mut pet = Pet::new(seed as u64, now);
        // A page does not start with the computer. And what is typed there is typed there.
        (pet.can_autostart, pet.means) = (false, Means::Page);
        Shell {
            pet,
            fine: 1.0,
            zoom: 1.0,
            room: Vec2::new(1280.0, 720.0),
            begun: false,
            hatched: false,
            staged: false,
            wanted: None,
            astray: false,
            stops: 0.0,
            hides: 0.0,
            cues: Vec::new(),
            told: [0.0; 12],
            asks: VecDeque::new(),
            sheet: Sheet::default(),
            text: String::new(),
            span: [0; 2],
            state: [0.0; 17],
            aimed: [0.0; 3],
            face: [0.0; 4],
        }
    }
    /// In a game it stays as large as it is, and its friends and what they play with come to it. Only where there is no room for all
    /// of them, on a phone or in a window that gets narrower meanwhile, everything is so small that they are all to be seen: the
    /// duck itself swells and shrinks for that (see `Pet::unit`). Its bed has to fit, too, and so have the way to the reeds with
    /// its nest at the other end, itself when it lies flat, what it is given to eat, the ducks it makes of snow, and the rope with
    /// which it skips by itself: for that it stays where it stands.
    fn fit(&mut self) {
        let p = &mut self.pet;
        // Everything is as wide (or as high) as the screen that has room for just so many duck units.
        let holds = |units: f32, long: f32| long / (units * p.size());
        let zoom = match (p.stage(), p.doing()) {
            (Some(s), _) => self.zoom.min(holds(s.x, self.room.x)).min(holds(s.y, self.room.y)),
            (_, "sleep" | "wilt" | "leave" | "away" | "back") => self.zoom.min(holds(BED, self.room.x)),
            (_, "gloom" | "feed") => self.zoom.min(holds(LIES, self.room.x)),
            (_, "snow") => self.zoom.min(holds(SNOW, self.room.x)),
            (_, "rope") => self.zoom.min(holds(SKIPS, (p.spot.x / self.fine).min(self.room.x - p.spot.x / self.fine))),
            _ => self.zoom,
        };
        p.areas[0].scale = zoom * self.fine;
        // What a large one says is written no smaller than with one of middle size: where it has to fit, it is no larger than that.
        let middle = (zoom * (p.size() / UNITS[1])).min(self.zoom);
        p.letters = LETTERS.max(middle) * self.fine;
    }
    fn held(&self) -> bool {
        self.pet.cursor() == Cursor::Closed
    }
    /// The stage of a game stands where there is room for it, and its bed where all of it is to be seen: both higher than the ground,
    /// and often to the side.
    fn out(&self) -> bool {
        self.pet.stage().is_some() || self.pet.doing() == "sleep"
    }
    /// It stands where it lives, as well as anybody can see.
    fn home(&self) -> bool {
        let off = (self.pet.spot - self.pet.home) / self.pet.unit();
        off.length() < 0.25 && off.y.abs() < 0.05
    }
    /// People want to see something: that begins as soon as it sits beside them. For that it gets up, comes out, puts its sign away,
    /// or ends its game, as for everything that they ask of it; and nobody has to sit down for that.
    fn wants(&mut self, what: Wanted) {
        (self.wanted, self.stops) = (Some(what), 0.0);
        if self.pet.doing() != leap::NAME {
            self.pet.command(id::SIT);
        }
    }
    /// Home, in one leap, and then on with `then`.
    fn leaps(&mut self, then: Option<Box<dyn Act>>) {
        self.astray = false;
        self.pet.play(Box::new(Leap::new(then)), 0.12);
        self.pet.bubble.hush();
    }
    /// It sits beside them, or is back home: now it does what they want to see. Out of a game or its bed it goes home first.
    fn begins(&mut self) {
        match self.wanted.take() {
            None => {}
            w if self.astray => {
                self.leaps(None);
                self.wanted = w;
            }
            Some(Wanted::Line(id)) => self.pet.command(id),
            Some(Wanted::Act(a)) => {
                self.pet.play(a, 0.35);
                self.pet.asked = self.pet.doing() != "idle";
                // (What it was just saying belongs to what it was doing.)
                self.pet.bubble.hush();
            }
        }
    }
    /// The next moment of its life.
    fn live(&mut self, dt: f32) {
        let (was, out) = (self.pet.doing(), self.out());
        // Out of that egg it says hello where it lay, and does not come running from the side: nobody runs about while people
        // write, and for this one moment they do.
        self.pet.world.typing |= std::mem::take(&mut self.hatched);
        self.pet.tick(dt, NOW.get());
        if self.pet.gone().is_some() || self.held() {
            self.wanted = None;
        }
        self.astray = (self.astray || out) && !self.out() && !self.home();
        // (Not in the moment in which it begins to sit: its brain still has to put that wish away.)
        let now = self.pet.doing();
        if was == "sit" && now == "sit" || was == leap::NAME && now != leap::NAME {
            self.begins();
        }
        // Whatever people have asked for is played to its end. But it may hide for hours, and has other things to do meanwhile.
        self.hides = if self.pet.doing() == "edge" { self.hides + dt } else { 0.0 };
        self.pet.asked &= self.hides < 4.0;
    }
    /// Presses the cross that ends a game, if one is still to be stopped.
    fn stop(&mut self, dt: f32) {
        self.stops = (self.stops - dt).max(0.0);
        let Some(at) = self.pet.cross().filter(|_| self.stops > 0.0) else { return };
        // (There is no hand there: it does not look that way afterwards.)
        for e in [Pointer::Down(at), Pointer::Up(at), Pointer::Move(Vec2::splat(-1e5))] {
            self.pet.pointer(e);
        }
    }
    /// A sound to be played, for the page. The address of: which sound, how fast to play it, gain, from where (-1 left,
    /// 1 right), in how many seconds; 1 if it has to be made for itself, 0 if a take that lies ready will do; and what
    /// `wave` wants to know to make it.
    fn tell(&mut self, c: Cue) -> *const f32 {
        self.told = sounds_like(&c);
        self.told.as_ptr()
    }
    fn write(&mut self, text: String) -> *const u32 {
        self.text = text;
        self.span = [self.text.as_ptr() as usize as u32, self.text.len() as u32];
        self.span.as_ptr()
    }
}

/// See `Shell::tell`.
fn sounds_like(c: &Cue) -> [f32; 12] {
    let ring = c.ring.map_or([0.0; 3], |r| [r.hz, r.damp, r.snap]);
    [c.sound as u32 as f32, c.speed(), c.gain, c.pan, c.delay, c.special() as u32 as f32, c.pitch, c.pull, c.dull, ring[0], ring[1], ring[2]]
}

/// What people want to see: an act that a card shows, or what a line of the menu does.
enum Wanted {
    Act(Box<dyn Act>),
    Line(u32),
}

/// How wide its bed is with all that stands around it, and the duck beside it with a wing stretched out (duck units). It is
/// as far from the outer wing between the reeds to the far side of its nest.
const BED: f32 = 4.27;
/// It, flat on its belly; or with its food beside its face, as large as that is, and both eyes free. (No more than there is on any
/// telephone when it is of middle size: only a large one has to be smaller for that.)
const LIES: f32 = 2.98;
/// Two small ducks of snow on either side of it, when they have fallen over.
const SNOW: f32 = 4.56;
/// Its own rope, from its feet to the side.
const SKIPS: f32 = 1.34;
/// The smallest scale for what it says: the smallest letters (13 high at scale 1) are still 11 pixels of the page.
const LETTERS: f32 = 0.85;

thread_local! {
    static SHELL: RefCell<Option<Shell>> = const { RefCell::new(None) };
    // These two come before there is a duck, and making one takes a tenth of a second.
    static NOW: Cell<Now> = Cell::new(Now::default());
    static LETTER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    // Nor does it take a duck to make a sound. Its address and length come along.
    static WAVE: RefCell<(Vec<f32>, [u32; 2])> = const { RefCell::new((Vec::new(), [0; 2])) };
}

fn with<R>(f: impl FnOnce(&mut Shell) -> R) -> R {
    SHELL.with_borrow_mut(|s| f(s.get_or_insert_with(|| Shell::new(1, NOW.get()))))
}
/// The last text the page has sent.
fn read() -> String {
    String::from_utf8(LETTER.take()).unwrap_or_default()
}

/// The wall clock. Comes first.
#[no_mangle]
pub extern "C" fn clock(unix: f64, hour: u32, minute: u32, month: u32, day: u32, weekday: u32) {
    NOW.set(Now { unix, hour: hour as u8, minute: minute as u8, month: month as u8, day: day as u8, weekday: weekday as u8 });
}

/// Room for a text from the page; the call after this one reads it.
#[no_mangle]
pub extern "C" fn letter(len: usize) -> *mut u8 {
    LETTER.with_borrow_mut(|l| {
        *l = vec![0; len];
        l.as_mut_ptr()
    })
}

/// A duck that remembers what `kept` once gave (the letter; empty: we have not met yet). This takes a while, so the page
/// lets a worker do it and takes over that program's memory: nothing else may be kept outside of it.
#[no_mangle]
pub extern "C" fn start(seed: u32) {
    let mut s = Shell::new(seed, NOW.get());
    s.pet.load(&read());
    // The page itself shows people how to open the menu: a phone has no right button to speak of.
    s.pet.memory.knows |= Memory::MENU;
    SHELL.set(Some(s));
}

/// The free space of the desktop (without the taskbar), in pixels of the page. `zoom`: how much bigger than on a
/// real desktop everything is shown. May change at any time: it keeps its place, and has its new size at once. But when it
/// needs another one for what it does it swells or shrinks (see `Pet::unit`): when a game begins, and when that is over.
#[no_mangle]
pub extern "C" fn desktop(w: f32, h: f32, fine: f32, zoom: f32) {
    with(|s| {
        s.fit();
        let (old, k) = (s.pet.areas[0], fine / s.fine);
        let staged = s.pet.stage().is_some();
        let turns = std::mem::replace(&mut s.staged, staged) != staged;
        let grows = turns || s.pet.unit() != s.pet.size() * old.scale;
        (s.fine, s.zoom, s.room) = (fine, zoom, Vec2::new(w, h));
        let new = Area { x: 0.0, y: 0.0, w: w * fine, h: h * fine, scale: old.scale };
        // The same way across, the same height above the ground.
        s.pet.finer(k, |q| Vec2::new(q.x / old.w.max(1.0) * new.w, new.h - (old.h - q.y) * k));
        s.pet.areas = vec![new];
        s.fit();
        if s.begun && !s.held() {
            if grows {
                s.pet.stays_in();
            } else {
                s.pet.come_home();
            }
        }
    });
}

/// What stands before its feet may hang over what is below the desktop (1), or has to stay above it, as above a taskbar (0).
#[no_mangle]
pub extern "C" fn hangs(on: u32) {
    with(|s| s.pet.hangs = on > 0);
}

/// The page needs the room: it moves over, so many pixels of the canvas to the right. In a game the stage stays where it is,
/// all of it in sight, and it goes to its new place when that is over.
#[no_mangle]
pub extern "C" fn aside(by: f32) {
    with(|s| {
        if !s.held() {
            s.pet.home.x += by;
            if s.pet.stage().is_none() {
                s.pet.shift(Vec2::new(by, 0.0));
            }
        }
    });
}

/// What people have in their hands: 0 a mouse, and a keyboard with a space bar; 1 only their fingers; 2 the same as 0, but it was
/// a key that they have pressed last.
#[no_mangle]
pub extern "C" fn means(kind: u32) {
    with(|s| s.pet.means = [Means::Page, Means::Touch, Means::Keys][kind.min(2) as usize]);
}
/// 1: a game would like to have the space bar (`pointer` 4). Else it belongs to the page.
#[no_mangle]
pub extern "C" fn space() -> u32 {
    with(|s| s.pet.space()) as u32
}

/// Puts it down there, and its life begins.
#[no_mangle]
pub extern "C" fn begin(x: f32, y: f32) {
    with(|s| {
        let p = &mut s.pet;
        p.spot = Vec2::new(x, y);
        // The page has an egg of its own: the one that rocks while all this is loaded.
        if p.memory.born <= 0.0 {
            p.memory.born = NOW.get().unix;
        }
        // Somebody came to see it: then it does not stay out any longer, nor hide where it did last time.
        if let Some(t) = &mut p.memory.trip {
            t.until = NOW.get().unix;
        }
        p.memory.edge = 0;
        // Nor does it lie in bed when people meet it. It stays up for a while, as if they had woken it.
        let late = p.bedtime();
        let clock = p.now;
        if late {
            (p.now.hour, p.now.minute) = (12, 0);
        }
        p.begin();
        p.now = clock;
        if late {
            p.command(id::UP);
        }
        s.begun = true;
    });
}

/// The page has had an egg lying there, and out of that it comes. Called before `begin`.
#[no_mangle]
pub extern "C" fn hatched() {
    with(|s| s.hatched = true);
}

/// 0 moved, 1 pressed, 2 released, 3 lost, 4 the space bar. Returns 1 if it was meant for the duck.
#[no_mangle]
pub extern "C" fn pointer(kind: u32, x: f32, y: f32) -> u32 {
    let at = Vec2::new(x, y);
    let e = match kind {
        0 => Pointer::Move(at),
        1 => Pointer::Down(at),
        2 => Pointer::Up(at),
        3 => Pointer::Lost,
        _ => Pointer::Key,
    };
    with(|s| s.pet.pointer(e)) as u32
}

/// The wheel was turned here, by so many notches (away from people is up). Returns 1 if it was meant for something the duck does
/// with them, and the page is to stay where it is.
#[no_mangle]
pub extern "C" fn wheel(x: f32, y: f32, by: f32) -> u32 {
    with(|s| s.pet.pointer(Pointer::Wheel(Vec2::new(x, y), by))) as u32
}

/// Fingers are thick: the spot to take hold of within `slop` pixels. Returns the address of three numbers:
/// 1 if there is one (else 0), and where.
#[no_mangle]
pub extern "C" fn aim(x: f32, y: f32, slop: f32) -> *const f32 {
    with(|s| {
        let at = Vec2::new(x, y);
        let on = |p: Vec2| s.pet.solid(p);
        let mut found = on(at).then_some(at);
        for i in 0..48 {
            if found.is_some() || slop == 0.0 {
                break;
            }
            let (r, way) = (slop * (1 + i / 16) as f32 / 3.0, Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0));
            if on(at + way * r) {
                // The rim itself is too thin to hold: a little further in, if there is more.
                let deep = at + way * (r + 3.0 * s.fine);
                found = Some(if on(deep) { deep } else { at + way * r });
            }
        }
        s.aimed = found.map_or([0.0; 3], |p| [1.0, p.x, p.y]);
        s.aimed.as_ptr()
    })
}

/// 0 an arrow, 1 an open hand, 2 a closed one.
#[no_mangle]
pub extern "C" fn cursor() -> u32 {
    with(|s| match s.pet.cursor() {
        Cursor::Arrow => 0,
        Cursor::Open => 1,
        Cursor::Closed => 2,
    })
}

/// Seconds since anybody touched mouse, screen or keys; are they typing; is something full screen.
#[no_mangle]
pub extern "C" fn world(quiet: f32, typing: u32, hush: u32) {
    with(|s| s.pet.world = World { quiet, typing: typing != 0, hush: hush != 0 });
}

/// Returns how many sounds began; read them with `cue`.
#[no_mangle]
pub extern "C" fn tick(dt: f32) -> u32 {
    with(|s| {
        s.fit();
        s.stop(dt);
        s.live(dt);
        s.cues = s.pet.cues();
        s.cues.len() as u32
    })
}

/// One of them; see `Shell::tell`.
#[no_mangle]
pub extern "C" fn cue(i: usize) -> *const f32 {
    with(|s| s.tell(s.cues[i]))
}

/// What the page should do for it: 1 hide it, 2 show it, 3 it has left, 4 show how it is used, 5 store what it
/// remembers, 6 let it have the space bar, 7 no longer, 8 put its `portrait` where people can paste it, 9 the same with the words of
/// `link`. 0: nothing more.
#[no_mangle]
pub extern "C" fn ask() -> u32 {
    with(|s| {
        s.asks.extend(s.pet.asks());
        loop {
            return match s.asks.pop_front() {
                None => 0,
                Some(Ask::Hide) => 1,
                Some(Ask::Show) => 2,
                Some(Ask::Quit) => 3,
                Some(Ask::Help) => 4,
                Some(Ask::Save) => 5,
                Some(Ask::Keys(yes)) => if yes { 6 } else { 7 },
                Some(Ask::Copy) => 8,
                Some(Ask::Link) => 9,
                // A page does not start with the computer.
                Some(Ask::Autostart(_)) => continue,
            };
        }
    })
}

#[no_mangle]
pub extern "C" fn hide(yes: u32) {
    with(|s| s.pet.hidden = yes != 0);
}

/// Draws. Returns the address of nine numbers: x, y, width, height, address of the picture (red, green, blue, alpha;
/// the colour is not multiplied by alpha), and the part of it that has changed: left, top, right, bottom (0: none).
#[no_mangle]
pub extern "C" fn frame() -> *const i32 {
    with(|s| {
        let f = s.pet.frame();
        if f.same {
            s.sheet.out[5..].fill(0);
        } else {
            s.sheet.lay(f.body, f.air);
        }
        (s.sheet.out[0], s.sheet.out[1]) = (f.x, f.y);
        s.sheet.out.as_ptr()
    })
}

/// Frames per second that are worth drawing now.
#[no_mangle]
pub extern "C" fn pace() -> f32 {
    with(|s| s.pet.pace())
}

/// The address of: hour, minute (on its own clock), seconds that clock is ahead, is it bedtime, is it asleep, seconds
/// until it is back (-1: it is here), mood, volume (0: mute), is it hidden, how it feels (0 worst, 4 best), pixels per
/// duck unit, where it stands (x, y), do fingers hold it, does it play a game that needs a stage (not when it skips by itself),
/// do they do something together, and are fingers that come down anywhere among all who play meant for the game now (else they may
/// move the page).
#[no_mangle]
pub extern "C" fn state() -> *const f64 {
    with(|s| {
        let p = &s.pet;
        let is = |b: bool| b as u32 as f64;
        s.state = [
            p.now.hour as f64,
            p.now.minute as f64,
            p.skew,
            is(p.bedtime()),
            is(p.asleep()),
            p.gone().unwrap_or(-1.0),
            p.mood.level as f64,
            if p.settings.sound { p.volume() as f64 } else { 0.0 },
            is(p.hidden),
            p.mood.band() as u32 as f64,
            p.unit() as f64,
            p.spot.x as f64,
            p.spot.y as f64,
            is(s.held()),
            is(p.stage().is_some()),
            is(p.together().is_some()),
            is(p.grips()),
        ];
        s.state.as_ptr()
    })
}

/// The menu as JSON: `{id, text, off?, tick?, kind?}`, `{text, items}` or `{}` for a line.
#[no_mangle]
pub extern "C" fn menu() -> *const u32 {
    with(|s| {
        let mut o = String::new();
        list(&s.pet.menu(), &mut o);
        s.write(o)
    })
}

/// The address of four numbers: where its face is, left, top, wide, high (`Pet::face`); 0: it does not just stand about.
#[no_mangle]
pub extern "C" fn face() -> *const f32 {
    with(|s| match s.pet.face() {
        Some(f) => {
            s.face = [f.x, f.y, f.w, f.h];
            s.face.as_ptr()
        }
        None => std::ptr::null(),
    })
}

/// The menu is open, and this line of it is marked (`Pet::over`).
#[no_mangle]
pub extern "C" fn marked(line: u32) {
    with(|s| s.pet.over(line));
}

/// The menu is closed again.
#[no_mangle]
pub extern "C" fn menu_closed() {
    with(|s| s.pet.menu_closed());
}

/// A line of the menu was chosen, or a button of the page stands for one.
#[no_mangle]
pub extern "C" fn command(id: u32) {
    with(|s| {
        s.pet.chose();
        // The last wish counts. (To switch off its sound is none.)
        if kind(id).is_none() && ![0, id::HELP, id::COPY, id::CARD].contains(&id) {
            (s.wanted, s.stops) = (None, 0.0);
        }
        // Out of a game or its bed it comes home first, for whatever it does with them there.
        let (staged, ahead) = (s.pet.stage().is_some(), s.pet.skew != 0.0);
        let here = matches!(id, id::SIT | id::ROPE | id::CATCH | id::EAT..id::ENOUGH | id::SIGN..id::CARD | id::CURE..id::SMALL) || id == id::BED && staged || rises(id);
        if here && (s.out() || s.pet.doing() == leap::NAME) {
            return s.wants(Wanted::Line(id));
        }
        s.pet.command(id);
        // At another hour, too; but its clock shows that at once. And back at this one, for it may have made room for its puddle.
        if (staged || ahead && id == id::NOW && !s.home()) && matches!(s.pet.doing(), "idle" | "gloom") {
            // (On the last evening of the year it is about to look at its calendar.)
            s.leaps((id == id::EVE).then(|| Box::new(Idle::new(1.6)) as Box<dyn Act>));
        }
    });
}

/// Lines of the town for which it has to be at home and on its feet. (What goes onto the clipboard goes at once: a browser allows that only
/// while people click.)
fn rises(id: u32) -> bool {
    matches!(id, id::PLATE | id::NAME | id::KNOCK | id::GUESTS) && town::ready(id)
}

/// Words from outside, as the letter says: what stands behind the # of a link that people have opened. Returns what became of it: 0 nothing,
/// 1 somebody comes in, 2 its own slip has come back.
#[no_mangle]
pub extern "C" fn mail() -> u32 {
    let text = read();
    with(|s| match s.pet.mail(&text) {
        Mail::Shut => 0,
        Mail::Card => 1,
        Mail::Slip => 2,
    })
}
/// The words it wants to have on the clipboard (`ask` has said 9); and whether they are there now.
#[no_mangle]
pub extern "C" fn link() -> *const u32 {
    with(|s| {
        let t = s.pet.link();
        s.write(t)
    })
}
#[no_mangle]
pub extern "C" fn linked(done: u32) {
    with(|s| s.pet.linked(done != 0));
}
/// 0: nobody is here; 1: it has a guest; 2: that has just gone, and there is a slip for it. What the guest is called; what stands on the
/// slip.
#[no_mangle]
pub extern "C" fn guest() -> u32 {
    with(|s| s.pet.visited() as u32)
}
#[no_mangle]
pub extern "C" fn who() -> *const u32 {
    with(|s| {
        let t = s.pet.who();
        s.write(t)
    })
}
#[no_mangle]
pub extern "C" fn note() -> *const u32 {
    with(|s| {
        let t = s.pet.note().to_string();
        s.write(t)
    })
}

/// The act that the letter names ("react beak").
fn named() -> Option<Box<dyn Act>> {
    let what = read();
    let (name, with) = what.split_once(' ').unwrap_or((&what, ""));
    acts::by_name(name, with)
}

/// Begins an act by its name, as the letter says, if there is one and it has nothing else to do. Returns 1 then. (It is only a nod
/// to what people do on the page: for that nobody has to get out of bed.)
#[no_mangle]
pub extern "C" fn play() -> u32 {
    with(|s| {
        match named() {
            Some(a) if !s.pet.busy() && !s.pet.asleep() => {
                // Somebody has pressed a button for it: then it is heard, as if they had used its menu.
                s.pet.command(0);
                s.pet.play(a, 0.2);
                1
            }
            _ => 0,
        }
    })
}

/// The same for a card that people press to see just that: whatever it is doing is over then, a game, too (what they have won
/// in it is theirs), and out of its bed it gets up first. The last card counts. Returns 0 if it cannot be, for it is not here, or
/// in somebody's hand; else it begins as soon as `waits` says 0.
#[no_mangle]
pub extern "C" fn perform() -> u32 {
    with(|s| {
        let Some(a) = named().filter(|_| s.pet.gone().is_none() && !s.held()) else { return 0 };
        s.wants(Wanted::Act(a));
        1
    })
}
/// 1: what people have pressed a card for is still to come.
#[no_mangle]
pub extern "C" fn waits() -> u32 {
    with(|s| matches!(s.wanted, Some(Wanted::Act(_)))) as u32
}

/// What the assistant of the page is at, for the duck to show that: 0 nothing, 1 it thinks, 2 it works, 3 it writes its answer, 4 it tries
/// again, 5 it waits for people; until another one is said. 6 done, 7 stopped, 8 it has failed: each is played once. Returns 1 if that is to
/// be seen now or in a moment; 0 if the duck cannot just now: then it is kept in mind.
#[no_mangle]
pub extern "C" fn aide(state: u32) -> u32 {
    with(|s| s.pet.aide(state)) as u32
}

/// The game is over, as if its cross had been pressed: whoever has only a keyboard cannot get there. One that it lets them wait for does
/// not begin.
#[no_mangle]
pub extern "C" fn stop() {
    with(|s| {
        if !s.pet.never_mind() {
            s.stops = 2.5;
        }
    });
}

/// For showing how it looks: its mood jumps there (0 to 100).
#[no_mangle]
pub extern "C" fn feel(level: f32) {
    with(|s| s.pet.mood.set(level));
}

/// What it is made of: 0 sticky rice, 1 jelly, 2 firm rubber.
#[no_mangle]
pub extern "C" fn stuff(n: u32) {
    with(|s| s.pet.feel(n as u8));
}

/// Its voice: 0 a wild duck's, 1 a rounder one, 2 a small one's. The program that makes the sounds has to be told, too.
#[no_mangle]
pub extern "C" fn voice(n: usize) {
    synth::speak(n);
}

/// How it is, in a line; what it is doing; what it is saying.
#[no_mangle]
pub extern "C" fn how() -> *const u32 {
    with(|s| {
        let t = s.pet.how();
        s.write(t)
    })
}
#[no_mangle]
pub extern "C" fn doing() -> *const u32 {
    with(|s| {
        let t = s.pet.doing().to_string();
        s.write(t)
    })
}
#[no_mangle]
pub extern "C" fn words() -> *const u32 {
    with(|s| {
        let t = s.pet.words().unwrap_or_default().to_string();
        s.write(t)
    })
}

/// What it wants to remember until next time: a text for `start`.
#[no_mangle]
pub extern "C" fn kept() -> *const u32 {
    with(|s| {
        let t = s.pet.save();
        s.write(t)
    })
}

/// The sound the letter names, to be played by the page itself: like `cue`. Null if there is none.
#[no_mangle]
pub extern "C" fn sound(pitch: f32, gain: f32, delay: f32, pull: f32) -> *const f32 {
    let name = read();
    let found = Sound::all().find(|k| format!("{k:?}") == name);
    found.map_or(std::ptr::null(), |k| with(|s| s.tell(Cue { delay, pull, ..Cue::new(k, pitch, gain) })))
}

/// How many sounds there are; how many takes of one should lie ready (0: it is made when it is needed).
#[no_mangle]
pub extern "C" fn sounds() -> usize {
    Sound::COUNT
}
#[no_mangle]
pub extern "C" fn stock(sound: usize) -> u32 {
    Sound::all().nth(sound).map_or(0, synth::keep)
}
/// Makes a sound: address and length of the samples (-1 to 1, one channel). What it depends on are the last six numbers
/// `cue` has given; the last three are how the flesh rings, `hz` 0: as it usually does.
#[no_mangle]
pub extern "C" fn wave(sound: usize, take: u32, pitch: f32, pull: f32, dull: f32, hz: f32, damp: f32, snap: f32) -> *const u32 {
    let ring = (hz > 0.0).then_some(Ring { hz, damp, snap });
    WAVE.with_borrow_mut(|(wave, span)| {
        *wave = Sound::all().nth(sound).map_or(Vec::new(), |k| synth::render(&Cue { pull, ring, dull, ..Cue::new(k, pitch, 1.0) }, take));
        *span = [wave.as_ptr() as usize as u32, wave.len() as u32];
        span.as_ptr()
    })
}
/// Samples a second.
#[no_mangle]
pub extern "C" fn rate() -> u32 {
    synth::RATE
}

fn list(items: &[Item], o: &mut String) {
    o.push('[');
    let mut first = true;
    for i in items {
        // A page does not start with the computer.
        if matches!(i, Item::Do { id: id::AUTOSTART, .. }) {
            continue;
        }
        if !std::mem::take(&mut first) {
            o.push(',');
        }
        match i {
            Item::Line => o.push_str("{}"),
            Item::Do { id, text, on, ticked } => {
                o.push_str(&format!("{{\"id\":{id},\"text\":{}", quoted(text)));
                if !on {
                    o.push_str(",\"off\":1");
                }
                if let Some(k) = kind(*id) {
                    o.push_str(&format!(",\"kind\":\"{k}\",\"tick\":{}", *ticked as u8));
                }
                o.push('}');
            }
            Item::Sub { text, items } => {
                o.push_str(&format!("{{\"text\":{},\"items\":", quoted(text)));
                list(items, o);
                o.push('}');
            }
        }
    }
    o.push(']');
}

/// Settings stay open when they are chosen: one of several, or on and off. Everything else is a thing to do.
fn kind(id: u32) -> Option<&'static str> {
    match id {
        id::TALK | id::ROAM | id::NEST | id::PUT..id::TOWN | id::GUEST..=id::LAST_GUEST => Some("check"),
        // It has a tick as well, but the duck gets up for it: then the menu is in the way.
        id::PLATE => Some("flip"),
        id::SIZE..id::WRITE | id::SASS..id::HOURS => Some("radio"),
        _ => None,
    }
}

fn quoted(t: &str) -> String {
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The two pictures of a moment laid into one, as a canvas element wants it. Only what is drawn on is touched.
#[derive(Default)]
struct Sheet {
    w: usize,
    h: usize,
    px: Vec<Px>,
    /// Left, top, right, bottom of what the last picture covered.
    used: [usize; 4],
    out: [i32; 9],
}

const EMPTY: [usize; 4] = [usize::MAX, usize::MAX, 0, 0];

impl Sheet {
    fn lay(&mut self, body: &Canvas, air: &Canvas) {
        if (self.w, self.h) != (body.w, body.h) {
            (self.w, self.h, self.used) = (body.w, body.h, EMPTY);
            self.px = vec![[0; 4]; body.w * body.h];
        }
        let (w, old) = (self.w, self.used);
        for y in old[1]..old[3] {
            self.px[y * w + old[0]..y * w + old[2]].fill([0; 4]);
        }
        let mut now = EMPTY;
        for y in 0..self.h {
            let (b, a) = (&body.px[y * w..(y + 1) * w], &air.px[y * w..(y + 1) * w]);
            let some = |r: &[Px]| r.iter().fold(0u32, |o, p| o | u32::from_ne_bytes(*p)) != 0;
            let (in_body, in_air) = (some(b), some(a));
            if !in_body && !in_air {
                continue;
            }
            let there = |x: usize| b[x][3] | a[x][3] != 0;
            let Some(x0) = (0..w).find(|&x| there(x)) else { continue };
            let x1 = (x0..w).rev().find(|&x| there(x)).unwrap_or(x0) + 1;
            now = [now[0].min(x0), now[1].min(y), now[2].max(x1), y + 1];
            let to = &mut self.px[y * w + x0..y * w + x1];
            for ((o, b), a) in to.iter_mut().zip(&b[x0..x1]).zip(&a[x0..x1]) {
                *o = plain(if in_air && a[3] != 0 { over(*a, *b) } else { *b });
            }
        }
        self.used = now;
        let all = [now[0].min(old[0]), now[1].min(old[1]), now[2].max(old[2]), now[3].max(old[3])];
        let all = if all[2] == 0 { [0; 4] } else { all };
        self.out = [0, 0, w as i32, self.h as i32, self.px.as_ptr() as usize as i32, all[0] as i32, all[1] as i32, all[2] as i32, all[3] as i32];
    }
}

fn over(a: Px, b: Px) -> Px {
    let k = 255 - a[3] as u32;
    std::array::from_fn(|i| (a[i] as u32 + (b[i] as u32 * k + 127) / 255).min(255) as u8)
}

/// 255 divided by an alpha, times 65536.
const SHARE: [u32; 256] = {
    let mut t = [0; 256];
    let mut a = 1;
    while a < 256 {
        t[a] = (255 * 65536 + a as u32 / 2) / a as u32;
        a += 1;
    }
    t
};

/// Takes the alpha out of the colour again.
#[inline(always)]
fn plain(p: Px) -> Px {
    if p[3] == 255 || p[3] == 0 {
        return p;
    }
    let k = SHARE[p[3] as usize];
    let f = |c: u8| ((c as u32 * k + 32768) >> 16).min(255) as u8;
    [f(p[0]), f(p[1]), f(p[2]), p[3]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_is_json_without_what_a_page_cannot_do() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        start(3);
        desktop(390.0, 700.0, 2.0, 1.0);
        begin(400.0, 1400.0);
        menu();
        let t = with(|s| s.text.clone());
        assert!(t.starts_with('[') && t.ends_with(']') && t.contains("\"items\":[") && t.contains("甜玉米"));
        assert!(!t.contains("开机") && !t.contains(",]") && !t.contains("[,"));
        assert!(t.contains("\"kind\":\"radio\",\"tick\":1") && t.contains("\"kind\":\"check\""));
        // Letters are things to do, although their numbers lie among those of the settings.
        with(|s| s.pet.memory.trip = Some(gaga_core::pond::Trip::new(1.8e9, true)));
        menu();
        let t = with(|s| s.text.clone());
        assert!(t.contains(&format!("{{\"id\":{},\"text\":\"想你了\"}}", id::WRITE)), "{t}");
    }

    /// What can be chosen in its settings is marked as well, and stays open to be tried: in every group there one line has its tick, and
    /// that goes along with what they choose.
    #[test]
    fn every_choice_in_its_settings_has_its_tick() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        start(3);
        desktop(1280.0, 700.0, 1.0, 1.0);
        begin(600.0, 690.0);
        // What the page is told about a line: which kind of choice that is, and whether it is ticked.
        let told = |id: u32| {
            menu();
            let t = with(|s| s.text.clone());
            let line = t.split(&format!("{{\"id\":{id},")).nth(1).and_then(|r| r.split('}').next()).unwrap_or_default();
            (["radio", "check"].into_iter().find(|k| line.contains(&format!("\"kind\":\"{k}\""))), line.contains("\"tick\":1"))
        };
        let of = |items: &[Item], name: &str| items.iter().find_map(|i| match i {
            Item::Sub { text, items } if text == name => Some(items.clone()),
            _ => None,
        });
        let ids = |items: &[Item]| items.iter().filter_map(|i| if let Item::Do { id, .. } = i { Some(*id) } else { None }).collect::<Vec<_>>();
        let set = of(&with(|s| s.pet.menu()), "设置").unwrap();
        for name in ["大小", "声音", "几点睡", "几点起", "黏人程度", "嘴硬"] {
            let all = ids(&of(&set, name).unwrap());
            assert_eq!(all.iter().filter(|id| told(**id).1).count(), 1, "{name}: {:?}", all.iter().map(|id| told(*id)).collect::<Vec<_>>());
            for &id in &all {
                command(id);
                assert!(all.iter().all(|o| told(*o) == (Some("radio"), *o == id)), "{name}, {id}: {:?}", all.iter().map(|id| told(*id)).collect::<Vec<_>>());
            }
        }
        // (No other group is in there but its time machine.)
        assert_eq!(set.iter().filter(|i| matches!(i, Item::Sub { .. })).count(), 7);
        for id in ids(&set).into_iter().filter(|id| !matches!(*id, id::AUTOSTART | id::HELP)) {
            let was = told(id);
            command(id);
            assert_eq!((was.0, told(id)), (Some("check"), (Some("check"), !was.1)), "{id}");
        }
    }

    #[test]
    fn it_does_not_speak_of_a_button_a_phone_does_not_have() {
        use gaga_core::lines::{lines, Say};
        clock(1.8e9, 15, 0, 1, 15, 5);
        start(3);
        desktop(390.0, 700.0, 2.0, 1.0);
        begin(400.0, 1200.0);
        let mut said = std::collections::HashSet::new();
        for i in 0..4 * 1200 {
            let m = 15 * 60 + i / 240;
            clock(1.8e9 + i as f64 * 0.25, m / 60, m % 60, 1, 15, 5);
            world(5.0, 0, 0);
            tick(0.25);
            words();
            said.insert(with(|s| s.text.clone()));
        }
        let told = |s: Say| lines(s).iter().any(|l| said.contains(l.0));
        assert!(told(Say::HintPinch) && told(Say::HintLift), "{said:?}");
        assert!(!told(Say::HintMenu), "{said:?}");
    }

    #[test]
    fn it_is_up_and_here_when_people_come() {
        // Two in the morning, and it had gone away.
        clock(1.8e9, 2, 0, 1, 15, 5);
        LETTER.set(b"gaga 1\nborn 1700000000\nmood 40\ntrip 1799999000\ntrip.until 1800003000\ntrip.total 3600\n".to_vec());
        start(3);
        desktop(1000.0, 700.0, 1.0, 1.0);
        begin(500.0, 700.0);
        for _ in 0..200 {
            tick(1.0 / 60.0);
        }
        with(|s| assert!(s.pet.gone().is_none() && !s.pet.asleep() && s.pet.memory.home > 0.0));
    }

    /// The page's egg fades where it will stand: there it says hello, whatever the hour, and does not come running from the side.
    /// When people call it back later, there is no egg, and it may.
    #[test]
    fn out_of_its_egg_it_is_where_that_lay() {
        let (mut bad, mut ran) = (vec![], 0);
        for egg in [true, false] {
            for hour in 0..24 {
                for hellos in 0..6 {
                    clock(1.8e9, hour, 10, 1, 15, 5);
                    // (`hellos`: which of its ways by day has its turn. See `turn` in acts/meet/hello.rs.)
                    LETTER.set(format!("gaga 1\nborn 1700000000\nmood 70\nlast 1799990000\nhellos {}\n", hellos * 216).into_bytes());
                    start(3);
                    desktop(1280.0, 743.0, 1.0, 1.44);
                    if egg {
                        hatched();
                    }
                    begin(947.0, 743.0);
                    let (mut off, mut size) = (0f32, 0f32);
                    for i in 0..30 {
                        world(0.0, 0, 0);
                        tick(if i == 0 { 0.0 } else { 1.0 / 60.0 });
                        with(|s| off = off.max((s.pet.spot.x - 947.0).abs()));
                        size = size.max(with(|s| s.pet.unit()));
                    }
                    match egg {
                        true if off > 0.2 * size => bad.push(format!("at {hour}, {hellos}: {off:.0}")),
                        false if off > size => ran += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(bad.is_empty() && ran > 6, "{ran} {bad:?}");
    }

    #[test]
    fn a_changed_desktop_keeps_its_place() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        start(3);
        desktop(1000.0, 700.0, 1.0, 1.0);
        begin(750.0, 690.0);
        desktop(500.0, 600.0, 2.0, 1.0);
        with(|s| assert!(s.pet.spot.distance(Vec2::new(750.0, 1180.0)) < 1.0, "{}", s.pet.spot));
    }

    /// Shortly after the page has opened it draws everything finer, in the middle of an answer to a click. The place of that click
    /// is held all the same, and the next one there is not lost to what lies below. Nor does a duck in the hand fly off.
    #[test]
    fn drawn_finer_it_still_holds_the_place_of_a_click() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        let mut bad = vec![];
        for (wide, high, zoom, x) in [(390.0, 844.0, 1.3, 257.0), (1280.0, 752.0, 1.44, 1000.0)] {
            for side in [1.0, -1.0] {
                for held in [false, true] {
                    start(3);
                    desktop(wide, high, 1.0, zoom);
                    begin(x, high);
                    let mut fine = 1.0;
                    let run = |ticks: u32| (0..ticks).for_each(|_| {
                        tick(1.0 / 60.0);
                        frame();
                    });
                    run(60);
                    // The tip of a wing, in pixels of the page.
                    let tip = with(|s| s.pet.where_is(gaga_core::glam::Vec3::new(0.86 * side, 0.36, 0.0)));
                    for nth in 0..12 {
                        let what = format!("{wide} wide, side {side}, held {held}, click {nth}, drawn {fine} as fine");
                        let hit = unsafe { *aim(tip.x * fine, tip.y * fine, 0.0) };
                        if hit == 0.0 || pointer(1, tip.x * fine, tip.y * fine) == 0 {
                            bad.push(format!("{what}: it goes through"));
                        }
                        // As the page does it: finer by a quarter, now while nothing is pressed, now in the middle of a press.
                        let finer = |fine: &mut f32| if nth % 3 == 2 && *fine < 2.0 {
                            *fine = (*fine * 1.25).min(2.0);
                            desktop(wide, high, *fine, zoom);
                        };
                        run(2);
                        if held {
                            finer(&mut fine);
                        }
                        run(2);
                        let doing = with(|s| s.pet.doing());
                        if !matches!(doing, "held" | "react") {
                            bad.push(format!("{what}: between fingers that do not move it does {doing}"));
                        }
                        pointer(2, tip.x * fine, tip.y * fine);
                        run(3);
                        if !held {
                            finer(&mut fine);
                        }
                        run(4);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Carried to the edge of the page it hides there, and goes on hiding when the page draws it finer just then, or changes its
    /// size a little, as a phone does when its bars come and go.
    #[test]
    fn drawn_finer_it_goes_on_hiding() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        for wait in [2, 12, 30, 60, 90, 150, 300] {
            for (high, finer) in [(844.0, 1.25), (844.0, 0.8), (790.0, 1.0)] {
                start(3);
                desktop(390.0, 844.0, 1.6, 1.3);
                begin(257.0 * 1.6, 844.0 * 1.6);
                let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
                run(60);
                frame();
                let to = |k: f32| (1.6 * (257.0 + 92.0 * k), 1.6 * (770.0 - 120.0 * k));
                assert_eq!(pointer(1, to(0.0).0, to(0.0).1), 1);
                for i in 1..=36 {
                    pointer(0, to(i as f32 / 36.0).0, to(i as f32 / 36.0).1);
                    run(1);
                }
                run(20);
                pointer(2, to(1.0).0, to(1.0).1);
                run(wait);
                desktop(390.0, high, 1.6 * finer, 1.3);
                run(150);
                with(|s| assert_eq!(s.pet.doing(), "edge", "{wait} pictures after it was let go, {high} high, {finer} as fine: it stands at {}", s.pet.spot));
            }
        }
    }

    /// Whatever it does when the page begins to draw finer, it goes on with that, at the same place of the page.
    #[test]
    fn drawn_finer_it_goes_on_with_whatever_it_does() {
        let mut bad = vec![];
        for (name, with) in [("walk", "-4,0"), ("walk", "3,0,run"), ("stroll", "left"), ("follow", ""), ("edge", "left"), ("edge", "right"), ("feed", "0"), ("sleep", "night"), ("sleep", "asleep"),
            ("sleep", "morning"), ("rope", ""), ("rope", "alone"), ("catch", ""), ("catch", "itself"), ("brood", ""), ("gloom", ""), ("sit", ""), ("low", ""), ("wilt", ""), ("leave", ""), ("back", ""),
            ("give", ""), ("madeup", ""), ("sign", "0"), ("hello", ""), ("bye", ""), ("midnight", ""), ("big", "snow"), ("big", "bubbles"), ("big", "book"), ("big", "cocoa"), ("big", "hat")] {
            for (wide, high, zoom, x) in [(390.0, 844.0, 1.3, 257.0), (1280.0, 752.0, 1.44, 900.0)] {
                for when in [20usize, 70, 160, 330] {
                    // Once as it is, once drawn finer from that moment on.
                    let [plain, finer] = [1.0f32, 1.25].map(|k| {
                        clock(1.8e9, 15, 0, 1, 15, 5);
                        start(3);
                        desktop(wide, high, 1.0, zoom);
                        begin(x, high - 20.0);
                        (0..90).for_each(|_| { tick(1.0 / 60.0); });
                        let Some(a) = acts::by_name(name, with) else { panic!("{name} {with}?") };
                        super::with(|s| s.pet.play(a, 0.2));
                        let mut seen = vec![];
                        for i in 0..when + 150 {
                            if i == when { desktop(wide, high, k, zoom) }
                            tick(1.0 / 60.0);
                            let k = if i < when { 1.0 } else { k };
                            seen.push(super::with(|s| (s.pet.doing(), s.pet.spot / k)));
                        }
                        seen
                    });
                    // (It may take a step more or less on its way from there; and to the snacks it runs, ten pixels from one picture to the next.)
                    let off = plain.iter().zip(&finer).skip(when).take(4).map(|(a, b)| a.1.distance(b.1)).fold(0.0, f32::max);
                    let (then, now) = (plain[when + 149], finer[when + 149]);
                    if off > if name == "catch" { 10.0 } else { 3.0 } || then.0 != now.0 || then.1.distance(now.1) > 60.0 { bad.push(format!("{name} {with}, {wide} wide, after {when}: {off:.0} pixels off at once; then {now:?} and not {then:?}")) }
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// So many pixels of it are off a desktop of this size: to the left, to the right, below.
    fn missing(wide: f32, high: f32) -> [i32; 3] {
        with(|s| {
            let f = s.pet.frame();
            let (w, x, y) = (f.body.w as i32, f.x, f.y);
            let mut off = [0; 3];
            for (i, _) in f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 60) {
                let (px, py) = (x + i as i32 % w, y + i as i32 / w);
                off = [off[0].max(-px), off[1].max(px + 1 - wide as i32), off[2].max(py - high as i32)];
            }
            off
        })
    }

    /// Flat on its belly it is nearly twice as wide as on its feet: on a phone, or close to the edge of a screen, some of it
    /// was cut off.
    #[test]
    fn all_of_it_is_there_when_it_lies_flat() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom, x) in [
            (360.0, 728.0, 1.2, 238.0), (390.0, 772.0, 1.3, 257.0), (430.0, 860.0, 1.4, 284.0), (1280.0, 752.0, 1.44, 1150.0), (1280.0, 752.0, 1.44, 130.0),
        ] {
            start(3);
            desktop(wide, high, 1.0, zoom);
            begin(x, high);
            let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
            run(2 * 60);
            with(|s| s.pet.command(id::DAYS));
            run(5 * 60);
            for t in 5..45 {
                assert_eq!(with(|s| s.pet.doing()), "gloom", "on {wide} at {x}, after {t} s");
                // Now and then it turns over: a few pixels for a moment are all that may be missing.
                for part in 0..6 {
                    let off = missing(wide, high);
                    let most = with(|s| (0.11 * s.pet.unit()) as i32);
                    assert!(off[0] <= most && off[1] <= most, "on {wide} at {x}, after {} s: {off:?} are missing", t as f32 + part as f32 / 6.0);
                    run(10);
                }
            }
        }
    }

    /// On a phone there is not much room on either side of it. Whatever it does, its face stays on the screen: it steps out of
    /// its shell to the side where there is room, and what it runs after does not roll away further than that.
    #[test]
    fn its_face_stays_on_a_phone() {
        use gaga_core::{glam::vec3, look};
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom, x) in [(360.0, 728.0, 1.2, 238.0), (390.0, 772.0, 1.3, 257.0), (430.0, 860.0, 1.4, 284.0)] {
            for (what, how) in [("egg", ""), ("feed", "0"), ("feed", "2"), ("feed", "3"), ("feed", "4"), ("feed", "5"), ("react", "puffed")] {
                start(3);
                desktop(wide, high, 1.0, zoom);
                begin(x, high);
                let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
                run(60);
                with(|s| s.pet.play(acts::by_name(what, how).unwrap(), 0.0));
                for part in 0..16 * 10 {
                    run(6);
                    for eye in [-1.0, 1.0] {
                        let at = with(|s| s.pet.where_is(vec3(eye * look::EYE[0], look::EYE[1], 0.6))).x;
                        assert!(at > 8.0 && at < wide - 8.0, "{what} {how} on {wide}, after {} s: an eye at {at}", part as f32 / 10.0);
                    }
                    if how == "puffed" {
                        // As a ball it is wider than ever, and pushes itself off the edge.
                        let (off, most) = (missing(wide, high), with(|s| (0.1 * s.pet.unit()) as i32));
                        assert!(off[0] <= most && off[1] <= most, "{what} {how} on {wide}, after {} s: {off:?} are missing", part as f32 / 10.0);
                    }
                }
            }
        }
    }

    /// Going away it looks back from the reeds, and coming home it peeps out of them for a while: all of it is to be seen then.
    #[test]
    fn it_goes_and_comes_home_on_a_phone() {
        use gaga_core::glam::vec3;
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom, x) in [(360.0, 728.0, 1.2, 238.0), (390.0, 772.0, 1.3, 257.0), (430.0, 860.0, 1.4, 284.0), (1280.0, 752.0, 1.44, 960.0)] {
            start(3);
            desktop(wide, high, 1.0, zoom);
            begin(x, high);
            let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
            run(60);
            with(|s| s.pet.mood.level = 0.0);
            for what in ["leave", "back"] {
                with(|s| s.pet.play(acts::by_name(what, "").unwrap(), 0.2));
                let mut part = 0;
                while with(|s| s.pet.doing()) == what {
                    run(6);
                    part += 1;
                    assert!(part < 600, "{what} on {wide} does not end");
                    for side in [-0.95, 0.95] {
                        let at = with(|s| s.pet.where_is(vec3(side, 0.6, 0.0))).x;
                        // It waddles: for a moment the tip of a wing may touch the edge.
                        assert!(at > -5.0 && at < wide + 5.0, "{what} on {wide}, after {} s: its side at {at}", part as f32 / 10.0);
                    }
                }
                run(60);
            }
        }
    }

    /// So many pixels of its face are beside a page of this width: temples, cheeks, or the corners of its eyes.
    fn beside(wide: f32) -> f32 {
        use gaga_core::{glam::vec3, look::EYE};
        let spots = [vec3(0.74, 1.31, 0.0), vec3(0.76, 1.06, 0.17), vec3(EYE[0] + 0.08, EYE[1], 0.55)];
        let both = spots.into_iter().flat_map(|q| [q, q * vec3(-1.0, 1.0, 1.0)]);
        both.map(|q| with(|s| s.pet.where_is(q)).x).fold(0.0, |off, x| off.max(-x).max(x - wide))
    }
    /// Telephones: how wide the page is, how far down the ground, and how big the duck is shown there.
    const PHONES: [(f32, f32, f32); 6] = [(390.0, 772.0, 1.3), (412.0, 713.0, 1.373), (360.0, 668.0, 1.2), (360.0, 568.0, 0.8), (390.0, 592.0, 1.05), (375.0, 595.0, 0.86)];

    /// The card that shows how it comes home, pressed while it is at home: nobody has seen it go. On a telephone all of this has
    /// to become smaller first, and still it stands between the reeds where it does after a real trip, and all of its face is on
    /// the page from there into its nest: large or small, whatever it was doing, and however often they press.
    #[test]
    fn it_comes_home_on_a_phone_and_has_not_been_away() {
        let mut bad = vec![];
        for (wide, high, zoom) in PHONES {
            for size in 0..3 {
                // Up to the moment in which it looks out of the reeds; and then to the end. Where it stood there, and what was missing.
                let peeps = |p: &mut Page| {
                    assert!((0..5 * 60).any(|_| {
                        p.tick();
                        with(|s| s.pet.doing()) == "back" && waits() == 0
                    }));
                    (0..90).for_each(|_| p.tick());
                    with(|s| s.pet.spot.x)
                };
                let comes = |p: &mut Page| {
                    let mut worst = 0.0f32;
                    while with(|s| s.pet.doing()) == "back" {
                        worst = worst.max(beside(wide));
                        p.tick();
                    }
                    worst
                };
                let open = || {
                    let mut p = Page::open(wide, high, high, zoom);
                    command(id::SIZE + size);
                    (0..90).for_each(|_| p.tick());
                    p
                };
                let mut p = open();
                with(|s| {
                    s.pet.mood.set(0.0);
                    s.pet.play(acts::by_name("leave", "").unwrap(), 0.2);
                });
                assert!((0..30 * 60).any(|_| {
                    p.tick();
                    with(|s| s.pet.doing()) == "away"
                }));
                command(id::RETURN);
                let real = peeps(&mut p);
                for (state, first) in [("stands", 0), ("sleeps", id::BED), ("skips", id::ROPE), ("catches", id::CATCH), ("is pressed twice", 0), ("has just come", 0)] {
                    let mut p = open();
                    if first > 0 {
                        command(first);
                        (0..if first == id::BED { 25 * 60 } else { 5 * 60 }).for_each(|_| p.tick());
                    }
                    assert_eq!(card("back"), 1);
                    if state == "is pressed twice" {
                        (0..12).for_each(|_| p.tick());
                        assert_eq!(card("back"), 1);
                    }
                    if state == "has just come" {
                        peeps(&mut p);
                        comes(&mut p);
                        assert_eq!(card("back"), 1);
                    }
                    let x = peeps(&mut p);
                    let worst = comes(&mut p);
                    if (x - real).abs() > 1.0 || worst > 0.0 {
                        bad.push(format!("on {wide} by {high}, size {size}, it {state}: it stands at {x:.0} and not at {real:.0}, and {worst:.0} pixels of its face are missing"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Nobody has looked after it for three days: it sits down, lies flat, gets up again when it is touched, or else goes away. A
    /// large one becomes smaller for that on a telephone, right in the beginning and not when it is halfway down; the others
    /// never do, and neither does what it says. All of its face is on the page the whole time, and nearly all the rest of it.
    #[test]
    fn a_large_one_lies_flat_on_a_phone() {
        use gaga_core::glam::vec3;
        let mut bad = vec![];
        for (wide, high, zoom) in PHONES {
            for (size, touched) in [(0, 0), (1, 0), (2, 0), (2, 90), (2, 20 * 60)] {
                let mut p = Page::open(wide, high, high, zoom);
                command(id::SIZE + size);
                (0..90).for_each(|_| p.tick());
                let (own, script) = (with(|s| s.pet.unit()), || with(|s| s.pet.areas[0].scale.max(s.pet.letters)));
                command(id::DAYS);
                let (mut face, mut rest, mut sizes, mut up) = (0.0f32, 0.0f32, vec![], 0);
                // Of the smaller ones the first seconds are enough.
                for t in 1..if size < 2 { 5 * 60 } else { 75 * 60 } {
                    clock(1.8e9 + (t / 60) as f64, 15, 0, 1, 15, 5);
                    p.tick();
                    let (now, unit) = with(|s| (s.pet.doing(), s.pet.unit()));
                    if t == touched {
                        let at = with(|s| s.pet.where_is(vec3(0.0, 0.9, 0.5)));
                        assert_eq!((now, pointer(1, at.x, at.y)), ("gloom", 1));
                        pointer(2, at.x, at.y);
                    }
                    if now == "gloom" && (t > 60 || size < 2) && sizes.last() != Some(&unit) {
                        sizes.push(unit);
                    }
                    if now == "gloom" && t % 10 == 0 {
                        let off = missing(wide, high);
                        rest = rest.max(off[0].max(off[1]) as f32 / unit);
                        assert_eq!(script(), zoom.max(LETTERS));
                    }
                    face = face.max(beside(wide));
                    up += (now == "low") as i32;
                    if now == "leave" || up > 5 * 60 {
                        break;
                    }
                }
                let (now, unit) = with(|s| (s.pet.doing(), s.pet.unit()));
                let right = match (size, touched) {
                    (2, 0) => now == "leave",
                    (2, _) => now == "low" && unit == own,
                    _ => sizes == [own],
                };
                if !right || sizes.len() != 1 || face > 0.0 || rest > 0.15 {
                    bad.push(format!("on {wide} by {high}, size {size}, touched {touched}: {face:.0} pixels of its face are missing, and {rest:.2} of the rest; it is {own}, lying {sizes:?}, and at last {now} and {unit}"));
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// So many pixels of the round of its head and its body are beside a page of this width.
    fn cut_off(wide: f32) -> f32 {
        use gaga_core::{glam::vec3, look::TRUNK};
        let mut off = 0.0f32;
        for (mid, r) in [(vec3(0.0, 1.31, 0.0), vec3(0.74, 0.56, 0.63)), (TRUNK[0], TRUNK[1])] {
            for i in 0..5 * 24 {
                let ((up, wide_there), (x, z)) = ((0.5 * (i / 24) as f32 - 1.0).sin_cos(), (i as f32 / 24.0 * std::f32::consts::TAU).sin_cos());
                let at = with(|s| s.pet.where_is(mid + r * vec3(x * wide_there, up, z * wide_there))).x;
                off = off.max(-at).max(at - wide);
            }
        }
        off
    }

    /// Going into the reeds it turns its back on people, and reaches further to the side for that than it does walking. All of it
    /// stays on the page, on a telephone and wherever else the reeds come up close to the edge.
    #[test]
    fn it_turns_round_in_the_reeds_and_is_not_cut_off() {
        for (wide, high, zoom, size) in [(390.0, 772.0, 1.3, 1), (390.0, 772.0, 1.3, 2), (360.0, 668.0, 1.2, 1), (320.0, 484.0, 1.067, 0), (1280.0, 752.0, 1.44, 1)] {
            let mut p = Page::open(wide, high, high, zoom);
            command(id::SIZE + size);
            (0..90).for_each(|_| p.tick());
            with(|s| {
                s.pet.mood.set(0.0);
                s.pet.play(acts::by_name("leave", "").unwrap(), 0.2);
            });
            let mut t = 0;
            while with(|s| s.pet.doing()) == "leave" {
                p.tick();
                t += 1;
                assert!(t < 30 * 60, "on {wide} by {high}: it does not go");
                let off = if t > 10 * 60 && t % 3 == 0 { cut_off(wide) } else { 0.0 };
                assert!(off <= 0.0, "on {wide} by {high}, size {size}, after {:.1} s: {off:.1} pixels of it are cut off", t as f32 / 60.0);
            }
            assert_eq!(with(|s| s.pet.doing()), "away");
        }
    }

    /// All six foods, one after the other, as whoever wants to see them all gives them to it: when it has eaten up, or while it still
    /// eats. It goes back to its place each time. (A little short of it, and always on the same side: else it would come to the edge
    /// of the page bit by bit.) So it does when it has just come home, and stands a little higher than it lives, where its nest was.
    /// The browser arranges the page anew meanwhile, and the ground is a little higher then. And all of the food is on the page as
    /// long as it waits beside it.
    #[test]
    fn six_meals_do_not_lead_it_to_the_edge_of_a_phone() {
        let mut bad = vec![];
        for (wide, high, zoom) in PHONES {
            for (size, hasty, trip) in [
                (0, false, ""), (1, false, ""), (1, true, ""), (2, false, ""),
                (1, false, "back"), (1, true, "back"), (2, false, "back"), (1, false, "leave"),
            ] {
                let mut p = Page::open(wide, high, high, zoom);
                command(id::SIZE + size);
                (0..90).for_each(|_| p.tick());
                let mut until = |what: &str| {
                    p.tick();
                    assert!((0..60 * 60).any(|_| {
                        p.tick();
                        with(|s| s.pet.doing()) == what
                    }));
                };
                match trip {
                    "" => {}
                    "back" => {
                        card("back");
                        until("idle");
                    }
                    _ => {
                        with(|s| {
                            s.pet.mood.set(0.0);
                            s.pet.play(acts::by_name("leave", "").unwrap(), 0.2);
                        });
                        until("away");
                        command(id::RETURN);
                        until("idle");
                    }
                }
                let (home, unit) = with(|s| (s.pet.home.x, s.pet.unit()));
                for food in 0..6 {
                    command(id::EAT + food);
                    let (mut cut, mut t) = (0, 0);
                    while t < 30 || with(|s| s.pet.doing()) == "feed" && !(hasty && food < 5 && t > 5 * 60) {
                        p.tick();
                        t += 1;
                        if t < 2 * 60 && t % 10 == 0 {
                            cut = cut.max(missing(wide, high)[0]);
                        }
                        if t == 4 * 60 {
                            p.turn(wide, high, high - (food % 2) as f32, zoom);
                        }
                    }
                    let off = with(|s| (s.pet.spot.x - home) / unit);
                    if cut as f32 > 0.12 * unit || off.abs() > 0.08 && !(hasty && food < 5) {
                        bad.push(format!("on {wide} by {high}, size {size}, hasty {hasty}, {trip:?} before: after food {food} it stands {off:.2} beside its place, and {cut} pixels were cut off"));
                    }
                    (0..if hasty { 0 } else { 40 }).for_each(|_| p.tick());
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// What it is given to eat waits beside its face until it snaps: all of that is on the page, and neither of its eyes behind it.
    /// For that a large one becomes smaller on a telephone, right in the beginning, and grows back when it has eaten up. The others
    /// never do.
    #[test]
    fn its_food_is_not_cut_off_and_hides_no_eye() {
        use gaga_core::{glam::vec3, look::EYE};
        // So much of this eye is seen: how much there is dark, in hundredths of a square duck unit.
        let eye = |side: f32| with(|s| {
            let (at, unit, f) = (s.pet.where_is(vec3(side * EYE[0], EYE[1], 0.58)), s.pet.unit(), s.pet.frame());
            let dark = f.body.px.iter().enumerate().filter(|(i, q)| {
                let p = Vec2::new((f.x + (i % f.body.w) as i32) as f32, (f.y + (i / f.body.w) as i32) as f32);
                q[3] > 200 && q[0].max(q[1]).max(q[2]) < 80 && p.distance(at) < 0.13 * unit
            });
            100.0 * dark.count() as f32 / (unit * unit)
        });
        let mut bad = vec![];
        for (wide, high, zoom) in PHONES {
            for size in 0..3 {
                let mut p = Page::open(wide, high, high, zoom);
                command(id::SIZE + size);
                (0..90).for_each(|_| p.tick());
                let own = with(|s| s.pet.unit());
                for food in 0..6 {
                    command(id::EAT + food);
                    let (mut cut, mut seen, mut sizes, mut t) = (0, [0, 0], vec![], 0);
                    while t < 30 || with(|s| s.pet.doing()) == "feed" {
                        p.tick();
                        t += 1;
                        let unit = with(|s| s.pet.unit());
                        if (size < 2 || t > 45 && with(|s| s.pet.doing()) == "feed") && sizes.last() != Some(&unit) {
                            sizes.push(unit);
                        }
                        // (In the first moments it is held out, and swings a little.)
                        if (30..160).contains(&t) && t % 10 == 0 {
                            let off = missing(wide, high);
                            cut = cut.max(off[0]).max(off[1]);
                            // (It may blink.)
                            seen = [seen[0] + (eye(-1.0) > 0.3) as i32, seen[1] + (eye(1.0) > 0.3) as i32];
                        }
                    }
                    (0..60).for_each(|_| p.tick());
                    let after = with(|s| s.pet.unit());
                    if cut > 0 || seen[0].min(seen[1]) < 10 || sizes.len() != 1 || size < 2 && sizes != [own] || after != own {
                        bad.push(format!("on {wide} by {high}, size {size}, food {food}: {cut} pixels are cut off, its eyes are seen {seen:?} times of 13; it is {own}, eating {sizes:?}, and then {after}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Cut short while it comes out of the reeds, it comes straight nearer, through between them, whatever they want of it: its head
    /// stays above its place, and all of its face on the page. (It stands deep in the picture there: turning round it must not swing
    /// out to the side.) And it neither jumps out before the reeds nor back behind them.
    #[test]
    fn it_does_not_swing_out_of_the_reeds() {
        use gaga_core::glam::vec3;
        let green = || with(|s| s.pet.frame().body.px.iter().filter(|q| q[3] > 200 && q[1] > q[0].max(q[2]).saturating_add(24)).count() as f32);
        let mut bad = vec![];
        for (wide, high, zoom, size) in [(390.0, 772.0, 1.3, 1), (390.0, 772.0, 1.3, 2), (360.0, 568.0, 0.8, 0), (1280.0, 752.0, 1.44, 1)] {
            for what in ["big flower", "big bubbles", "big cocoa"] {
                for cut in [40, 70, 100, 130, 160] {
                    let mut p = Page::open(wide, high, high, zoom);
                    command(id::SIZE + size);
                    (0..90).for_each(|_| p.tick());
                    card("back");
                    (0..cut).for_each(|_| p.tick());
                    let before = green();
                    card(what);
                    let (mut off, mut face, mut reeds) = (0.0f32, 0.0f32, 0.0f32);
                    for t in 0..40 {
                        p.tick();
                        if t < 2 {
                            reeds = reeds.max((green() / before - 1.0).abs());
                        }
                        off = off.max(with(|s| (s.pet.where_is(vec3(0.0, 1.31, 0.0)).x - s.pet.spot.x).abs() / s.pet.unit()));
                        face = face.max(beside(wide));
                    }
                    assert_eq!(with(|s| s.pet.doing()), called(what));
                    if off > 0.3 || face > 0.0 || reeds > 0.25 {
                        bad.push(format!("on {wide} by {high}, size {size}, after {cut} pictures {what}: its head swings {off:.2} to the side, {face:.0} pixels of its face are missing, and at once {reeds:.2} of the reeds are hidden or seen again"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// From the button of the time machine on it takes 17 to 18 seconds until it is asleep, as people are told (docs/design.md):
    /// where the page has put it, too, for there it has a longer way to its bed than from the middle of a screen. (On a
    /// telephone the bed falls down right behind it.)
    #[test]
    fn it_is_asleep_as_soon_as_people_are_told() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom, x, least) in [
            (1280.0, 743.0, 1.44, 947.0, 17.0), (1440.0, 843.0, 1.62, 1066.0, 17.0), (1920.0, 1023.0, 1.94, 1421.0, 17.0),
            (844.0, 339.0, 0.93, 625.0, 17.0), (390.0, 785.0, 1.3, 257.0, 15.0),
        ] {
            start(3);
            desktop(wide, high, 1.0, zoom);
            begin(x, high);
            // (It goes a few steps to say hello.)
            assert!((0..60 * 60).any(|_| {
                tick(1.0 / 60.0);
                with(|s| s.pet.doing() == "idle" && s.pet.words().is_none())
            }));
            with(|s| s.pet.command(id::EVENING));
            let awake = (0..60 * 30).take_while(|_| {
                tick(1.0 / 60.0);
                !with(|s| s.pet.asleep())
            });
            let secs = awake.count() as f32 / 60.0;
            assert!((least..18.0).contains(&secs), "on {wide} by {high} it takes {secs} s");
        }
    }

    /// Straight to bed, out of a game (everything is smaller there, and still has to grow), and just after one.
    #[test]
    fn all_of_its_bed_is_on_the_desktop() {
        clock(1.8e9, 23, 0, 1, 15, 5);
        for (wide, high, zoom, x, game, after) in [
            (360.0, 728.0, 1.2, 238.0, 0, false),
            (360.0, 728.0, 1.2, 238.0, id::CATCH, false),
            (390.0, 772.0, 1.3, 257.0, 0, false),
            (390.0, 772.0, 1.3, 257.0, id::ROPE, false),
            (390.0, 772.0, 1.3, 257.0, id::CATCH, true),
            (430.0, 860.0, 1.4, 284.0, 0, false),
            (430.0, 860.0, 1.4, 284.0, id::ROPE, true),
            (1280.0, 752.0, 1.44, 947.0, id::ROPE, false),
            (1280.0, 752.0, 1.44, 947.0, id::CATCH, false),
            (1280.0, 752.0, 1.44, 640.0, id::ROPE, false),
            (1280.0, 752.0, 1.44, 947.0, id::CATCH, true),
            (1280.0, 650.0, 0.9, 1184.0, 0, false),
        ] {
            start(3);
            desktop(wide, high, 1.0, zoom);
            begin(x, high);
            let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
            run(2 * 60);
            if game != 0 {
                let plays = || with(|s| matches!(s.pet.doing(), "rope" | "catch"));
                with(|s| s.pet.command(game));
                run(4 * 60);
                assert!(plays());
                if after {
                    // It puts everything away, and has hardly begun to grow.
                    with(|s| s.pet.command(game));
                    (0..600).take_while(|_| plays()).for_each(|_| run(1));
                    run(3);
                }
            }
            let from = format!("on {wide} by {high}, game {game}, over: {after}");
            with(|s| s.pet.command(id::BED));
            let off = || missing(wide, high);
            // The game has been put away by then. The bed falls down, it hits the floor, and the duck stands beside it with its
            // wings out: a few pixels for a moment are all that may be missing.
            run(24);
            let mut wait = 0;
            while !with(|s| s.pet.asleep()) {
                run(6);
                wait += 1;
                assert!(wait < 250, "{from}: it does {}", with(|s| s.pet.doing()));
                let (gone, most) = (off(), with(|s| (0.06 * s.pet.unit()) as i32));
                assert!(gone[0] <= 3 && gone[1] <= 3 && gone[2] <= most, "{from}: {gone:?} are missing after {} s", 0.4 + wait as f32 * 0.1);
            }
            assert_eq!(off(), [0; 3], "{from}: asleep");
            // It stretches, climbs out, packs its bed away and walks home.
            with(|s| s.pet.command(id::UP));
            run(24 * 60);
            with(|s| assert!(s.pet.spot.distance(Vec2::new(x, high)) < 0.2 * s.pet.unit(), "{} at the end, {}", s.pet.spot, s.pet.doing()));
        }
    }

    /// Its own little scenes that need the most room, on telephones: what is seen of them is on the page.
    #[test]
    fn its_films_fit_on_a_telephone() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom) in [(360.0, 728.0, 1.2), (430.0, 860.0, 1.4)] {
            for what in ["big snow", "big watched", "big window", "big flower", "big corn", "big bubbles", "gesture upend", "brood 8"] {
                start(3);
                desktop(wide, high, 1.0, zoom);
                begin(wide * 0.66, high);
                let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
                let begins = || {
                    LETTER.set(what.as_bytes().to_vec());
                    play() == 1
                };
                run(2 * 60);
                assert!((0..60).any(|_| { run(15); begins() }), "{what} does not begin");
                let (doing, mut n) = (with(|s| s.pet.doing()), 0);
                while with(|s| s.pet.doing()) == doing && n < 160 {
                    run(15);
                    n += 1;
                    let share = with(|s| {
                        let f = s.pet.frame();
                        let w = f.body.w;
                        let seen = f.body.px.iter().zip(&f.air.px).enumerate().filter(|(_, (b, a))| b[3].max(a[3]) > 120);
                        let (all, out) = seen.fold((0, 0), |(n, o), (i, _)| (n + 1, o + !(0..wide as i32).contains(&(f.x + (i % w) as i32)) as u32));
                        out as f32 / all.max(1) as f32
                    });
                    assert!(share < 0.10, "{what} on a page {wide} wide: {:.0} % of it are beside the page after {} s", 100.0 * share, 0.25 * n as f32);
                }
            }
        }
    }

    /// Where there is not enough room for all of them everything is smaller in the games, and it is still on its way there when they
    /// begin: they measure the page with the size it is going to have, or on a telephone the snacks would fall on half of it only.
    /// Where there is room, it is as large as ever.
    #[test]
    fn the_games_take_up_the_room_they_need() {
        clock(1.8e9, 15, 0, 1, 15, 5);
        for (wide, high, zoom) in [(390.0, 772.0, 1.3), (768.0, 900.0, 1.3), (1280.0, 650.0, 1.3)] {
            for (game, name) in [(id::CATCH, "catch"), (id::ROPE, "rope")] {
                start(3);
                desktop(wide, high, 1.0, zoom);
                begin(wide * 0.66, high);
                let run = |ticks: u32| (0..ticks).for_each(|_| { tick(1.0 / 60.0); });
                run(2 * 60);
                let first = with(|s| s.pet.unit());
                with(|s| s.pet.command(game));
                run(8 * 60);
                with(|s| {
                    assert_eq!(s.pet.doing(), name);
                    let (u, runs) = (s.pet.unit(), s.pet.stage().unwrap().x);
                    let f = s.pet.frame();
                    let w = f.body.w;
                    let xs = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 200).map(|(i, _)| f.x + (i % w) as i32);
                    let (l, r) = xs.fold((i32::MAX, i32::MIN), |(l, r), x| (l.min(x), r.max(x + 1)));
                    assert!(l >= 0 && r <= wide as i32, "{name} from {l} to {r} on a page {wide} wide");
                    // (From one chick to the other. They stand there with their wings out.)
                    let full = (wide / u - 0.4).min(if game == id::CATCH { 5.6 } else { 3.9 });
                    assert!((r - l) as f32 > 0.93 * full * u, "{name} from {l} to {r} on a page {wide} wide, {u} pixels for a unit");
                    // (To the snacks it runs further than that.)
                    assert!(game == id::ROPE || runs > 0.98 * (wide / u).min(8.6), "it runs {runs} units on a page {wide} wide, {u} pixels for a unit");
                    if game == id::ROPE && wide > 500.0 {
                        assert_eq!(u, first, "on a page {wide} wide it changes its size to skip");
                    }
                });
            }
        }
    }

    /// People scroll, make the window narrower or lower, or turn their telephone round while it plays: all of them stay
    /// on the page, and do not run about there. When the game is over it goes to where it should be standing by now.
    #[test]
    fn a_stage_stays_on_the_page() {
        let run = |p: &mut Page, ticks: u32| (0..ticks).for_each(|_| p.tick());
        for (game, name) in [(id::ROPE, "rope"), (id::CATCH, "catch")] {
            let p = &mut Page::open(1280.0, 740.0, 740.0, 1.35);
            let (beside, home) = with(|s| (s.pet.spot - s.pet.home, s.pet.home.x));
            with(|s| s.pet.command(game));
            run(p, 8 * 60);
            let on = |wide: f32, high: f32| with(|s| {
                assert_eq!(s.pet.doing(), name);
                let f = s.pet.frame();
                let w = f.body.w;
                let at = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 200).map(|(i, _)| (f.x + (i % w) as i32, f.y + (i / w) as i32));
                let (l, r, t, b) = at.fold((9999, -9999, 9999, -9999), |(l, r, t, b), (x, y)| (l.min(x), r.max(x + 1), t.min(y), b.max(y + 1)));
                assert!(l >= 0 && r <= wide as i32 && t >= 0 && b <= high as i32, "{name} on {wide} by {high}: from {l}, {t} to {r}, {b}");
                assert!(r - l > 250, "{name} on {wide} by {high} is only {} wide", r - l);
                s.pet.spot.x
            });
            let x = on(1280.0, 740.0);
            for _ in 0..30 {
                aside(5.0);
                run(p, 2);
                assert!((on(1280.0, 740.0) - x).abs() < 1.0, "{name} runs along when people scroll");
            }
            let to = home + 150.0;
            with(|s| assert!((s.pet.home.x - to).abs() < 1.0, "its home is at {}", s.pet.home.x));
            for (wide, high) in [(700.0, 740.0), (1100.0, 380.0), (390.0, 700.0), (844.0, 330.0), (1280.0, 740.0)] {
                p.turn(wide, high, high, 1.35);
                run(p, 2);
                on(wide, high);
                run(p, 60);
                on(wide, high);
            }
            // Nobody plays any more.
            pointer(0, -1e5, -1e5);
            let over = (0..60 * 60).find(|_| {
                run(p, 1);
                with(|s| ![name, "walk"].contains(&s.pet.doing()))
            });
            assert!(over.is_some(), "{name} never ends");
            with(|s| {
                let (at, home, u) = (s.pet.spot, s.pet.home, s.pet.unit());
                // (On a narrow page it cannot stand quite as far to the side, and nobody has moved it since.)
                assert!(home.x > to - 0.5 * u && at.distance(home + beside) < 0.1 * u, "{name}: it stands at {at}, its home is at {home}, and it stood {beside} beside that");
            });
        }
    }

    /// The page around it, as page.js has it: how wide and high its window is, how far down the ground is on its first screen
    /// (that may be higher than the window), and how big it is shown there.
    struct Page {
        wide: f32,
        high: f32,
        deep: f32,
        zoom: f32,
        plays: bool,
    }

    impl Page {
        fn open(wide: f32, high: f32, deep: f32, zoom: f32) -> Self {
            clock(1.8e9, 15, 0, 1, 15, 5);
            start(3);
            let mut p = Page { wide, high, deep, zoom, plays: false };
            p.tell();
            begin(wide * 0.66, deep);
            // (It goes a few steps to say hello.)
            assert!((0..1200).any(|_| {
                p.tick();
                with(|s| s.pet.doing() == "idle")
            }));
            p
        }
        /// In a game the ground is in the window. On a telephone that is held upright everything gets smaller for it, where there is
        /// not much room below the words.
        fn tell(&self) {
            let h = if self.plays { self.deep.min(self.high) } else { self.deep };
            let tall = if with(|s| s.pet.doing() == "catch") { 405.0 } else { 245.0 };
            let zoom = if self.plays && self.wide < 900.0 && self.high > 540.0 { self.zoom.min((h - 200.0) / tall).max(0.27) } else { self.zoom };
            desktop(self.wide, h, 1.0, zoom);
        }
        /// The next picture. When a game has begun or is over the page makes room; and says so again as soon as the browser has
        /// arranged everything.
        fn tick(&mut self) {
            tick(1.0 / 60.0);
            if with(|s| s.pet.stage().is_some()) != self.plays {
                self.plays = !self.plays;
                self.tell();
                self.tell();
            }
        }
        /// The window is another one, or the telephone has been turned round.
        fn turn(&mut self, wide: f32, high: f32, deep: f32, zoom: f32) {
            (self.wide, self.high, self.deep, self.zoom) = (wide, high, deep, zoom);
            self.tell();
        }
        /// They have had enough of the game, and press the chip of wood with the cross. (It shows when a hand comes near.)
        fn close(&mut self) {
            let at = with(|s| s.pet.cross()).expect("no game is on");
            pointer(0, at.x, at.y);
            (0..20).for_each(|_| self.tick());
            let (at, name, dark) = with(|s| {
                let (at, u, name) = (s.pet.cross().unwrap(), s.pet.unit(), s.pet.doing());
                let f = s.pet.frame();
                // Its cross is burnt into the wood, dark brown.
                let r = (0.07 * u) as i32;
                let dark = (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))).filter(|(x, y)| {
                    let (x, y) = (at.x as i32 + x - f.x, at.y as i32 + y - f.y);
                    let p = f.body.px[y as usize * f.body.w + x as usize];
                    p[3] > 240 && p[0] < 0x90 && p[2] < 0x50
                });
                let (dark, all) = (dark.count() as i32, (2 * r + 1) * (2 * r + 1));
                (at, name, dark * 5 > all)
            });
            assert!(dark, "{name}: at {at} no cross is to be seen");
            assert_eq!((pointer(1, at.x, at.y), self.plays), (1, true), "{name}: there is no cross at {at}");
            pointer(2, at.x, at.y);
        }
    }

    /// The window may be lower than the first screen of the page: then the ground is in the window for a game, and further down
    /// again after it. And people may turn their telephone round at any time. However that goes, it ends up where it was.
    #[test]
    fn after_a_game_it_stands_where_it_stood() {
        // Not at all; while it is on its way home; and long after that.
        for turned in [None, Some(0), Some(40), Some(600)] {
            for (wide, high, deep, zoom, to) in [
                (844.0, 390.0, 484.0, 0.8, (390.0, 844.0, 772.0, 1.3)),
                (640.0, 360.0, 484.0, 0.8, (360.0, 640.0, 573.0, 0.8)),
                (900.0, 430.0, 547.0, 1.15, (900.0, 860.0, 804.0, 1.15)),
            ] {
                for (game, name) in [(id::ROPE, "rope"), (id::CATCH, "catch")] {
                    let mut p = Page::open(wide, high, deep, zoom);
                    let beside = with(|s| (s.pet.spot - s.pet.home) / Vec2::new(wide, 1.0));
                    with(|s| s.pet.command(game));
                    (0..5 * 60).for_each(|_| p.tick());
                    with(|s| assert_eq!(s.pet.doing(), name));
                    p.close();
                    assert!((0..8 * 60).any(|_| {
                        p.tick();
                        !p.plays
                    }), "{name} on {wide} by {high} does not end");
                    for i in 0..15 * 60 {
                        if turned == Some(i) {
                            p.turn(to.0, to.1, to.2, to.3);
                        }
                        p.tick();
                    }
                    let (at, home, u) = with(|s| (s.pet.spot, s.pet.home, s.pet.unit()));
                    let off = (at - home - beside * Vec2::new(p.wide, 1.0)) / u;
                    assert!(p.deep - home.y < 0.15 * u && off.length() < 0.15, "{name} on {wide} by {high}, turned {turned:?}: it stands at {at}, its home is at {home}, the ground at {}", p.deep);
                }
            }
        }
    }

    /// Where there is little room it has another size in the games. It gets there like a balloon, picture by picture, and back again.
    /// Where there is enough it keeps the size it has: the desktop is its own, and its friends come to it.
    #[test]
    fn it_never_changes_its_size_at_once() {
        for (wide, high, deep, zoom) in [(1280.0, 860.0, 804.0, 1.44), (390.0, 844.0, 772.0, 1.3), (844.0, 390.0, 484.0, 0.8)] {
            for game in [id::ROPE, id::CATCH] {
                let mut p = Page::open(wide, high, deep, zoom);
                let unit = || with(|s| s.pet.unit());
                let first = unit();
                let mut most = 0.0f32;
                let mut run = |p: &mut Page, ticks: u32| for _ in 0..ticks {
                    let was = unit();
                    p.tick();
                    most = most.max((unit() - was).abs());
                };
                with(|s| s.pet.command(game));
                run(&mut p, 5 * 60);
                let there = unit();
                let same = (there - first).abs() < 0.01 * first;
                assert!(p.plays && if wide < 500.0 { there < 0.96 * first } else { same || game == id::CATCH && wide < 1000.0 }, "{game} on {wide}: {first} and {there}");
                p.close();
                run(&mut p, 12 * 60);
                assert!(!p.plays && (unit() - first).abs() < 1.0, "{game} on {wide}: it was {first}, and is {}", unit());
                assert!(same || most < 0.25 * (there - first).abs(), "{game} on {wide}: between {first} and {there} it jumps by {most}");
            }
        }
    }

    /// A meal ends a game at once, and what stood there is still on its way out when it swells again: nobody of them swells
    /// with it, or on a telephone they would stand over the buttons for a moment.
    #[test]
    fn a_stage_does_not_swell_on_its_way_out() {
        for (wide, high, deep, zoom) in [(390.0, 844.0, 772.0, 1.3), (360.0, 740.0, 668.0, 1.2)] {
            for game in [id::ROPE, id::CATCH] {
                let mut p = Page::open(wide, high, deep, zoom);
                with(|s| s.pet.command(game));
                (0..4 * 60).for_each(|_| p.tick());
                let size = || with(|s| {
                    let f = s.pet.frame();
                    let w = f.body.w;
                    let seen = f.body.px.iter().enumerate().filter(|(_, p)| p[3] > 40).map(|(i, _)| ((i % w) as i32, (i / w) as i32));
                    let (l, r, t, b) = seen.fold((9999, -9999, 9999, -9999), |(l, r, t, b), (x, y)| (l.min(x), r.max(x + 1), t.min(y), b.max(y + 1)));
                    (r - l, b - t, s.pet.unit())
                });
                // (They hop, and look about: as large as they get within a second.)
                let was = (0..60).fold((0, 0, 0.0), |(w, h, _), _| {
                    p.tick();
                    let now = size();
                    (now.0.max(w), now.1.max(h), now.2)
                });
                with(|s| s.pet.command(id::EAT));
                for i in 0..60 {
                    p.tick();
                    let (w, h, unit) = size();
                    // (Wider or higher than that is no duck with a cob of corn in the air.)
                    let stage = w as f32 > 3.2 * unit || h as f32 > 4.6 * unit;
                    // (Chicks run off, and what it is to eat comes from the side.)
                    assert!(!stage || (w as f32) < 1.25 * was.0 as f32 && (h as f32) < 1.25 * was.1 as f32, "{game} on {wide}, picture {i}: {w} by {h}, and it was {was:?}");
                }
                with(|s| assert!(s.pet.unit() > 1.2 * was.2, "{game} on {wide}: it does not grow again"));
            }
        }
    }

    /// After a game it grows again, and swings past its size first: that must not shove its home away from the edge that it
    /// stands close to.
    #[test]
    fn a_game_leaves_its_home_where_it_was() {
        for (wide, high, deep, zoom) in [(390.0, 844.0, 772.0, 1.3), (360.0, 740.0, 668.0, 1.2), (1280.0, 860.0, 804.0, 1.44)] {
            for game in [id::ROPE, id::CATCH] {
                let mut p = Page::open(wide, high, deep, zoom);
                let first = with(|s| {
                    // As close to the right edge as it can stand.
                    let at = s.pet.keep(s.pet.home + gaga_core::glam::Vec2::new(wide, 0.0));
                    (s.pet.home, s.pet.spot) = (at, at);
                    at
                });
                with(|s| s.pet.command(game));
                (0..4 * 60).for_each(|_| p.tick());
                with(|s| s.pet.command(id::EAT));
                (0..4 * 60).for_each(|_| p.tick());
                let home = with(|s| s.pet.home);
                assert!(home.distance(first) < 0.6, "{game} on {wide}: it lived at {first}, and now at {home}");
            }
        }
    }

    /// When it skips by itself that is no game: nobody needs a stage or the space bar, and the page leaves it where it is. On a
    /// telephone there is not much room beside it, nor where people have put it close to the edge.
    #[test]
    fn it_skips_by_itself_where_it_stands() {
        for (wide, high, zoom, moved) in [(320.0, 480.0, 0.8, 0.0), (360.0, 573.0, 0.8, 0.0), (390.0, 772.0, 1.3, 0.0), (430.0, 860.0, 1.4, 0.0), (1280.0, 804.0, 1.44, 291.0)] {
            for what in ["rope alone", "big parcel"] {
                let mut p = Page::open(wide, high, high, zoom);
                with(|s| {
                    s.pet.spot.x += moved;
                    s.pet.home.x += moved;
                });
                p.tick();
                let first = with(|s| s.pet.unit());
                LETTER.set(what.as_bytes().to_vec());
                assert_eq!(play(), 1);
                let mut secs = 0.0;
                while secs < 1.0 || with(|s| s.pet.doing()) == "rope" {
                    (0..3).for_each(|_| p.tick());
                    secs += 0.05;
                    let (unit, [.., plays, _, _]) = (with(|s| s.pet.unit()), unsafe { *state().cast::<[f64; 17]>() });
                    assert!(plays == 0.0 && unit <= first && secs < 20.0, "{what} on {wide}, after {secs} s: a game: {plays}, {unit} instead of {first}");
                    // (While it still shrinks nothing of the rope is to be seen.)
                    let off = missing(wide, high);
                    assert!(off[0] <= 3 && off[1] <= 3, "{what} on {wide}, after {secs} s: {off:?} are missing");
                }
            }
        }
    }

    /// Whatever people may find it at when they press a card: so many seconds after it has begun, and what it is called.
    const AT: [(&str, u32, f32, &str); 12] = [
        ("free", 0, 0.0, "idle"), ("skips", id::ROPE, 4.0, "rope"), ("skips, and has just begun", id::ROPE, 0.1, "rope"), ("catches", id::CATCH, 6.0, "catch"),
        ("eats", id::EAT, 1.0, "feed"), ("goes to bed", id::BED, 5.0, "sleep"), ("sleeps", id::BED, 30.0, "sleep"), ("holds a sign", id::SIGN, 4.0, "sign"),
        ("sits on its egg", id::QUIET, 9.0, "brood"), ("hides", u32::MAX, 5.0, "edge"), ("packs its bundle", u32::MAX - 1, 4.0, "leave"),
        ("has lost all heart", id::DAYS, 6.0, "gloom"),
    ];
    /// A page on which it is at that.
    fn at(wide: f32, high: f32, zoom: f32, what: (&str, u32, f32, &str)) -> Page {
        let mut p = Page::open(wide, high, high, zoom);
        let (which, id, secs, name) = what;
        match id {
            0 => {}
            u32::MAX => with(|s| s.pet.play(acts::by_name("edge", "right").unwrap(), 0.2)),
            0xFFFF_FFFE => with(|s| {
                s.pet.mood.set(0.0);
                s.pet.play(acts::by_name("leave", "").unwrap(), 0.2);
            }),
            _ => command(id),
        }
        (0..(secs * 60.0) as u32).for_each(|_| p.tick());
        assert_eq!(with(|s| s.pet.doing()), name, "it {which}");
        p
    }
    /// What it is doing then: its films and its gestures have names of their own.
    fn called(what: &str) -> &str {
        let (kind, own) = what.split_once(' ').unwrap_or((what, ""));
        if matches!(kind, "big" | "gesture") { own } else { kind }
    }
    fn card(what: &str) -> u32 {
        LETTER.set(what.as_bytes().to_vec());
        perform()
    }

    /// A card, a photo or an hour of its day: people press it to see just that, and see it within moments, whatever it was doing. A
    /// game is rolled up for it, and it gets up.
    #[test]
    fn what_a_card_says_is_what_people_see() {
        let mut bad = vec![];
        for (wide, high, zoom) in [(1280.0, 752.0, 0.95), (390.0, 785.0, 1.3)] {
            for state in AT {
                for what in ["react cheek", "react head", "edge right", "gesture toes", "wilt", "big flower", "big book", "back"] {
                    let name = called(what);
                    let mut p = at(wide, high, zoom, state);
                    let from = format!("on {wide} it {}, and {what}", state.0);
                    let words = || with(|s| s.pet.words().map(str::to_owned));
                    let (said, may) = (words(), card(what));
                    // Out of its bed it takes longest: first it has to come to its senses.
                    let begins = (0..60 * 4).find(|_| {
                        p.tick();
                        with(|s| s.pet.doing()) == name && waits() == 0
                    });
                    let Some(ticks) = begins.filter(|_| may > 0) else {
                        bad.push(format!("{from} is never seen, after 4 s it does {}", with(|s| s.pet.doing())));
                        continue;
                    };
                    // Out of a game it comes home in one leap.
                    let most = match state.3 {
                        "sleep" => 2.5,
                        "sign" | "edge" => 1.6,
                        "rope" | "catch" => 0.6,
                        _ => 0.1,
                    };
                    if ticks as f32 / 60.0 > most {
                        bad.push(format!("{from} takes {} s", ticks as f32 / 60.0));
                    }
                    // (What it does is not cut short, and nothing else is on the page by then.)
                    (0..36).for_each(|_| p.tick());
                    if with(|s| s.pet.doing()) != name || p.plays {
                        bad.push(format!("{from}: 0.6 s later it does {}", with(|s| s.pet.doing())));
                    }
                    if said.is_some() && words() == said {
                        bad.push(format!("{from}: 0.6 s later it still says {said:?}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Two cards one right after the other, or a card and a button of the bar: the last one counts.
    #[test]
    fn the_last_card_counts() {
        for state in AT {
            let run = |p: &mut Page, ticks: u32| {
                let mut seen = vec![];
                (0..ticks).for_each(|_| {
                    p.tick();
                    let now = with(|s| s.pet.doing());
                    if seen.last() != Some(&now) {
                        seen.push(now);
                    }
                });
                seen
            };
            let p = &mut at(1280.0, 752.0, 0.95, state);
            card("big flower");
            run(p, 2);
            card("gesture toes");
            let seen = run(p, 4 * 60);
            assert!(seen.contains(&"toes") && waits() == 0, "it {}: {seen:?}", state.0);
            assert!(state.0 == "free" || !seen.contains(&"flower"), "it {}: {seen:?}", state.0);
            // A button of the bar, and what the card had asked for does not come after all.
            let p = &mut at(1280.0, 752.0, 0.95, state);
            card("big flower");
            run(p, 1);
            command(id::ROPE);
            let seen = run(p, 5 * 60);
            assert!(seen.last() == Some(&"rope") && !seen[1..].contains(&"flower") && waits() == 0, "it {}, and then the rope: {seen:?}", state.0);
            // The other way round.
            card("big flower");
            let seen = run(p, 60);
            assert_eq!((seen.last(), waits()), (Some(&"flower"), 0), "it {}, the rope, and then the flower: {seen:?}", state.0);
            // Its sound is switched off meanwhile: that is no other wish.
            let p = &mut at(1280.0, 752.0, 0.95, state);
            card("big flower");
            command(id::LOUD);
            let seen = run(p, 4 * 60);
            assert_eq!((seen.last(), waits()), (Some(&"flower"), 0), "it {}, and it is mute: {seen:?}", state.0);
        }
    }

    /// The hours of its day, and the buttons of the time machine: a game does not go on through that, nor does a meal. What people
    /// have won in it is theirs.
    #[test]
    fn at_another_hour_no_game_goes_on() {
        let mut bad = vec![];
        for state in AT.into_iter().filter(|a| ["rope", "catch", "feed"].contains(&a.3)) {
            for (id, name) in [(id::HOURS, "wilt"), (id::DAYS, "gloom"), (id::EVENING, "sleep"), (id::MORNING, "idle"), (id::EVE, "idle")] {
                let mut p = at(1280.0, 752.0, 0.95, state);
                command(id);
                let begins = (0..60).find(|_| {
                    p.tick();
                    with(|s| s.pet.doing()) == name
                });
                if begins.is_none() || p.plays {
                    bad.push(format!("it {}, and {id}: after a second it does {}", state.0, with(|s| s.pet.doing())));
                }
            }
        }
        // And back to this hour, out of the one before.
        let mut p = at(1280.0, 752.0, 0.95, AT[0]);
        command(id::HOURS);
        (0..2 * 60).for_each(|_| p.tick());
        command(id::ROPE);
        (0..4 * 60).for_each(|_| p.tick());
        assert!(p.plays);
        command(id::NOW);
        (0..30).for_each(|_| p.tick());
        if p.plays {
            bad.push("now it still skips".into());
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Points are paid as they are won: a card takes none of them away.
    #[test]
    fn a_card_costs_no_points() {
        for (wide, high, zoom) in [(1280.0, 752.0, 0.95), (390.0, 785.0, 1.3)] {
            let mut p = Page::open(wide, high, high, zoom);
            let mood = with(|s| s.pet.mood.level);
            command(id::CATCH);
            // It runs to and fro, and something falls onto it.
            for i in 0..34 * 60 {
                let x = with(|s| s.pet.spot.x) + (i as f32 * 0.02).sin() * 0.3 * wide;
                pointer(0, x, high - 60.0);
                p.tick();
            }
            card("big flower");
            // (Its mood rises by the clock on the wall.)
            clock(1.8e9 + 3.0, 15, 0, 1, 15, 5);
            (0..60).for_each(|_| p.tick());
            let (best, now, doing) = with(|s| (s.pet.memory.catch_best, s.pet.mood.level, s.pet.doing()));
            assert!(best > 1 && now > mood && doing == "flower", "on {wide}: {best} caught, its mood was {mood} and is {now}, it does {doing}");
            // What it remembers is written down there and then.
            assert!(std::iter::from_fn(|| Some(ask()).filter(|a| *a > 0)).any(|a| a == 5));
        }
    }

    /// How far it stands from its home, in duck units: to the right, and down.
    fn off() -> Vec2 {
        with(|s| (s.pet.spot - s.pet.home) / s.pet.unit())
    }
    /// It stands where it lives, and on the ground there.
    fn home() -> bool {
        off().x.abs() < 0.3 && off().y.abs() < 0.1
    }

    /// The stage of a game is where there is room for it, and above the ground; and while people scroll down the page the duck
    /// that they come back to has moved to the side. Cut short for something else they want to see, it is back where it lives
    /// before that begins, and does not stay behind in front of what is written there: not even after many times.
    #[test]
    fn out_of_a_game_it_is_back_where_it_lives() {
        let mut bad = vec![];
        for (wide, high, zoom, by) in [(1280.0, 729.0, 1.44, 237.0), (1280.0, 650.0, 1.3, 210.0), (390.0, 772.0, 1.3, 0.0)] {
            for (game, name) in [(id::ROPE, "rope"), (id::CATCH, "catch")] {
                for (what, then) in [("react cheek", 0), ("gesture toes", 0), ("big flower", 0), ("", id::EAT), ("", id::HOURS), ("", id::DAYS), ("", id::MORNING), ("", id::EVE), ("", id::CATCH + id::ROPE - game)] {
                    let mut p = Page::open(wide, high, high, zoom);
                    let lives = with(|s| s.pet.home);
                    for round in 0..3 {
                        let from = format!("on {wide} by {high}, {name} and then {what}{then}, round {round}");
                        command(game);
                        (0..4 * 60).for_each(|_| p.tick());
                        assert!(p.plays, "{from}: there is no game");
                        aside(by);
                        if then == 0 { assert_eq!(card(what), 1) } else { command(then) }
                        let begins = (0..60).find(|_| {
                            p.tick();
                            !p.plays && waits() == 0 && home()
                        });
                        match begins {
                            None => bad.push(format!("{from}: after a second it does {} at {}", with(|s| s.pet.doing()), off())),
                            Some(t) if t > 36 => bad.push(format!("{from}: it takes {} s", t as f32 / 60.0)),
                            _ => {}
                        }
                        // Another game goes on as if it had begun from there, and ends as any other.
                        (0..3 * 60).for_each(|_| p.tick());
                        if [id::ROPE, id::CATCH].contains(&then) {
                            stop();
                        }
                        // Back at the top of the page.
                        aside(-by);
                        if then >= id::HOURS && then <= id::EVE {
                            command(id::NOW);
                        }
                        (0..25 * 60).find(|_| {
                            p.tick();
                            !p.plays && with(|s| s.pet.doing()) == "idle"
                        });
                        (0..3 * 60).for_each(|_| p.tick());
                        if !home() || with(|s| s.pet.home).distance(lives) > 1.0 {
                            bad.push(format!("{from}: in the end it does {} at {}, and lives at {} instead of {lives}", with(|s| s.pet.doing()), off(), with(|s| s.pet.home)));
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Its bed stands high above the ground. People turn its clock back while it sleeps, or on by days, or to the last evening of
    /// the year, or press a card: it gets down from it then, and is never seen standing where its bed was, however often they do
    /// that.
    #[test]
    fn it_never_stands_where_its_bed_was() {
        let mut bad = vec![];
        for (wide, high, zoom) in [(1280.0, 729.0, 1.44), (390.0, 772.0, 1.3)] {
            for (what, then) in [("", id::NOW), ("", id::DAYS), ("", id::EVE), ("gesture toes", id::NOW), ("big flower", 0), ("", id::EAT)] {
                let mut p = Page::open(wide, high, high, zoom);
                let lives = with(|s| s.pet.home);
                for round in 0..5 {
                    let from = format!("on {wide}, asleep, and then {what}{then}, round {round}");
                    command(id::EVENING);
                    let slept = (0..20 * 60).any(|_| {
                        p.tick();
                        with(|s| s.pet.asleep())
                    });
                    assert!(slept, "{from}: it does not go to bed, but does {}", with(|s| s.pet.doing()));
                    (0..60).for_each(|_| p.tick());
                    if then > 0 { command(then) }
                    if !what.is_empty() { assert_eq!(card(what), 1) }
                    // (It may be in the air for a moment, or still on its way. For its puddle it makes a little room.)
                    let (mut high, mut most) = (0, 0);
                    for _ in 0..12 * 60 {
                        p.tick();
                        let now = with(|s| s.pet.doing());
                        let floats = !["sleep", "walk"].contains(&now) && off().y.abs() > if now == "gloom" { 0.25 } else { 0.1 };
                        high = if floats { high + 1 } else { 0 };
                        most = most.max(high);
                    }
                    if most > 36 {
                        bad.push(format!("{from}: for {} s it stands in the air, and does {} at {}", most as f32 / 60.0, with(|s| s.pet.doing()), off()));
                    }
                    command(id::NOW);
                    (0..20 * 60).for_each(|_| p.tick());
                    if !home() || with(|s| s.pet.home).distance(lives) > 1.0 {
                        bad.push(format!("{from}: in the end it does {} at {}", with(|s| s.pet.doing()), off()));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Who is at the pond, or in somebody's hand, cannot do it: the page is told, and nothing comes of it later on.
    #[test]
    fn what_cannot_be_is_said() {
        let mut p = Page::open(1280.0, 752.0, 752.0, 0.95);
        frame();
        let tip = with(|s| s.pet.where_is(gaga_core::glam::Vec3::new(0.86, 0.36, 0.0)));
        assert_eq!(pointer(1, tip.x, tip.y), 1);
        p.tick();
        assert_eq!((card("big flower"), waits()), (0, 0));
        pointer(2, tip.x, tip.y);
        assert_eq!(card("nothing of the kind"), 0);
        with(|s| s.pet.memory.trip = Some(gaga_core::pond::Trip::new(1.8e9, true)));
        (0..60).for_each(|_| p.tick());
        assert_eq!((card("big flower"), waits()), (0, 0));
        (0..60).for_each(|_| p.tick());
        assert_eq!(with(|s| s.pet.doing()), "away");
    }

    /// What is only a nod to something that people do on the page does not get it out of its bed, nor out of a game.
    #[test]
    fn a_nod_waits_for_nobody() {
        for state in AT.into_iter().filter(|a| ["sleep", "rope", "catch", "feed"].contains(&a.3)) {
            let mut p = at(1280.0, 752.0, 0.95, state);
            LETTER.set(b"react wing".to_vec());
            assert_eq!(play(), 0, "it {}", state.0);
            (0..60).for_each(|_| p.tick());
            assert_eq!(with(|s| s.pet.doing()), state.3, "it {}", state.0);
        }
    }

    /// Whoever has only a keyboard cannot reach the cross: Esc does the same, at any moment of a game.
    #[test]
    fn a_key_ends_a_game_like_its_cross() {
        for (wide, high, deep, zoom) in [(1280.0, 740.0, 740.0, 1.35), (1280.0, 650.0, 650.0, 0.95), (390.0, 844.0, 772.0, 1.3), (844.0, 390.0, 484.0, 0.8)] {
            for (game, name) in [(id::ROPE, "rope"), (id::CATCH, "catch")] {
                for secs in [0.0, 0.3, 0.7, 1.2, 2.0, 6.0] {
                    let mut ends = [0; 2];
                    for (way, end) in ends.iter_mut().enumerate() {
                        let mut p = Page::open(wide, high, deep, zoom);
                        command(game);
                        (0..(secs * 60.0) as u32).for_each(|_| p.tick());
                        if way == 0 { stop() } else if secs >= 2.0 { p.close() } else { continue }
                        *end = (0..8 * 60).take_while(|_| {
                            p.tick();
                            p.plays || with(|s| s.pet.doing()) == name
                        }).count();
                    }
                    let [key, cross] = ends;
                    assert!(key < 4 * 60 && (cross == 0 || key.abs_diff(cross) < 3), "{name} on {wide} by {high}, after {secs} s: over in {key} pictures, by its cross in {cross}");
                }
            }
        }
        // There is no game: then it is no wish of theirs.
        let mut p = Page::open(1280.0, 740.0, 740.0, 1.35);
        stop();
        p.tick();
        assert_eq!(with(|s| s.pet.doing()), "idle");
    }

    /// It lets them wait for a game: the same key says that they do not want it any more.
    #[test]
    fn a_key_calls_off_a_game_that_they_wait_for() {
        for (game, secs) in [id::ROPE, id::CATCH].into_iter().flat_map(|g| [0.1, 1.0, 2.0].map(|t| (g, t))) {
            let mut p = Page::open(1280.0, 740.0, 740.0, 1.35);
            // (Two times it has done at once what they wanted.)
            with(|s| {
                s.pet.mood.set(60.0);
                s.pet.memory.sulks.asked = 2;
            });
            command(game);
            (0..(secs * 60.0) as u32).for_each(|_| p.tick());
            assert_eq!(with(|s| s.pet.doing()), "balk");
            stop();
            for i in 0..5 * 60 {
                p.tick();
                assert!(!p.plays && with(|s| s.pet.doing()) != "balk", "{game} after {secs} s: it does {} {i} pictures later", with(|s| s.pet.doing()));
            }
            // They have not clicked at it for that: nothing of that is remembered.
            assert!(with(|s| s.pet.memory.sulks.told == 0.0 && !s.pet.memory.sulks.cut));
        }
    }

    /// Above a taskbar it goes up a little for what reaches down below its feet. On a telephone it stays where it is: what it says there
    /// ends right below the button for the download.
    #[test]
    fn on_a_telephone_it_does_not_hop_up_to_what_is_to_be_read() {
        for (k, deed) in gaga_core::acts::together::DEEDS.iter().enumerate() {
            for on in [0, 1] {
                let mut p = Page::open(390.0, 595.0, 664.0, 1.05);
                hangs(on);
                let (from, unit) = with(|s| (s.pet.spot.y, s.pet.unit()));
                command(id::DO + k as u32);
                (0..3 * 60).for_each(|_| p.tick());
                let up = (from - with(|s| s.pet.spot.y)) / unit;
                assert_eq!(with(|s| s.pet.together()), Some(k), "{}", deed.name);
                assert!(if on == 1 { up.abs() < 0.02 } else { up > deed.low - 0.15 }, "{}, {on}: it stands {up:.2} higher", deed.name);
            }
        }
    }

    /// The same goes for whatever they do together, also where no pointer has ever come near its cross.
    #[test]
    fn a_key_ends_what_they_do_together_like_its_cross() {
        for (k, deed) in gaga_core::acts::together::DEEDS.iter().enumerate() {
            for secs in [0.0, 0.3, 1.2, 4.0, 12.0] {
                let mut p = Page::open(1280.0, 740.0, 740.0, 1.35);
                command(id::DO + k as u32);
                (0..(secs * 60.0) as u32 + 1).for_each(|_| p.tick());
                stop();
                let took = (0..8 * 60).take_while(|_| {
                    p.tick();
                    with(|s| s.pet.together()).is_some()
                }).count();
                assert!(took < 2 * 60, "{} after {secs} s: over in {took} pictures", deed.name);
            }
        }
    }

    /// They are drawing a mouth on its belly, and press Esc before they let go: no line goes from there to the cross, over its wing and its
    /// cheek, which it would wear for the next twenty minutes.
    #[test]
    fn a_key_in_the_middle_of_a_stroke_draws_no_line() {
        let mut p = Page::open(1366.0, 716.0, 716.0, 1.0);
        let belly = gaga_core::acts::together::DEEDS.iter().position(|d| d.name == "belly").unwrap();
        command(id::DO + belly as u32);
        (0..264).for_each(|_| p.tick());
        // Where its belly is now, near as it has come. How much of the crayon's brown there is anywhere but on that?
        let size = with(|s| s.pet.pose().size);
        let on = |x: f32, y: f32| with(|s| s.pet.spot + Vec2::new(x, -y) * size * s.pet.unit());
        let brown = || with(|s| {
            let (feet, u) = (s.pet.spot, s.pet.unit() * size);
            let f = s.pet.frame();
            let wax = |p: &[u8; 4]| p[3] > 200 && (75..145).contains(&p[0]) && p[1] < 112 && p[2] < 90 && p[0] > p[1] + 18;
            f.body.px.iter().enumerate().filter(|(i, p)| {
                let at = Vec2::new((f.x + (i % f.body.w) as i32) as f32 - feet.x, feet.y - (f.y + (i / f.body.w) as i32) as f32) / u;
                (0.30..0.62).contains(&at.x) && (0.42..1.0).contains(&at.y) && wax(p)
            }).count()
        });
        let (before, from) = (brown(), on(-0.26, 0.44));
        assert_eq!(pointer(1, from.x, from.y), 1);
        for i in 1..=24 {
            let k = i as f32 / 24.0;
            let to = on(-0.26 + 0.40 * k, 0.44 - 0.14 * (std::f32::consts::PI * 0.75 * k).sin());
            pointer(0, to.x, to.y);
            p.tick();
        }
        stop();
        (0..90).for_each(|_| p.tick());
        assert!(with(|s| s.pet.together()).is_none());
        let after = brown();
        assert!(after <= before + 12, "beside its belly there are {after} brown pixels, and there were {before}");
    }

    #[test]
    fn colours_come_out_as_they_went_in() {
        for a in 1..=255u32 {
            for c in [0, 1, 77, 128, 254, 255u32] {
                let m = ((c * a + 127) / 255) as u8;
                let back = plain([m, m, m, a as u8])[0] as i32;
                assert!((back - c as i32).abs() <= (128 / a + 1) as i32, "{c} at {a}: {back}");
            }
        }
    }

    #[test]
    fn only_the_changed_part_is_handed_over() {
        let mut s = Sheet::default();
        let (mut b, a) = (Canvas::new(40, 30), Canvas::new(40, 30));
        b.px[5 * 40 + 7] = [9, 9, 9, 255];
        s.lay(&b, &a);
        assert_eq!(s.out[5..], [7, 5, 8, 6]);
        b.clear(40, 30);
        b.px[20 * 40 + 30] = [9, 9, 9, 255];
        s.lay(&b, &a);
        assert_eq!(s.out[5..], [7, 5, 31, 21]);
        assert_eq!((s.px[5 * 40 + 7], s.px[20 * 40 + 30]), ([0; 4], [9, 9, 9, 255]));
        s.lay(&a, &a);
        assert_eq!(s.out[5..], [30, 20, 31, 21]);
        s.lay(&a, &a);
        assert_eq!(s.out[5..], [0, 0, 0, 0]);
    }
}
