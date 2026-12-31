//! Runs the duck: brings it what happens on the desktop, and shows what it makes of that. (The same as app.rs of the Windows shell,
//! which tells more about the reasons.)
//!
//! `body` shows what can be touched: it gets clicks only while the pointer is where its picture is not transparent, everything
//! beside the duck belongs to the program behind. `air` lies above it (hearts, words, shadow) and lets every click through. `keys` is
//! never seen; it takes the keyboard when people have asked for the space bar in a game, and while the menu is open (sheets.rs).
//!
//! All of it happens on the main thread, in beats: first what people do, then time goes on, then the picture. macOS may also call us in
//! the middle of a beat. What it says then is only noted, and the next beat sees to it.
use crate::claw;
use crate::clip;
use crate::desk;
use crate::drop;
use crate::first::{answer, called as calls, Answer, Called};
use crate::hear::{Hub, Panel};
use crate::help;
use crate::layer::Layer;
use crate::look::{self, last_input, quiet, Eyes};
use crate::menu;
use crate::mirror::{Do, Mirror};
use crate::one::{self, VERSION};
use crate::paw::Paw;
use crate::popup::{Key, Then};
use crate::scene::{rate, Display, Hands, Scene, Watch};
use crate::screens::{self, Rect, Screen, Stood};
use crate::sheets::Sheets;
use crate::sound::Player;
use crate::startup;
use crate::store::{Kept, Store, Trouble};
use crate::tray::{Icon, Tray};
use crate::window::Past;
use gaga_core::acts::post;
use gaga_core::glam::Vec2;
use gaga_core::lines::Say;
use gaga_core::menu::id;
use gaga_core::pet::{Area, Ask, Cursor, Pet, Pointer, World};
use gaga_core::portrait::Copied;
use gaga_core::rig::Rig;
use gaga_core::text;
use gaga_core::town::{claws, Mail};
use gaga_core::util::Now;
use objc2::rc::{autoreleasepool, Retained};
use objc2::MainThreadMarker;
use objc2_app_kit::*;
use objc2_foundation::{ns_string, NSActivityOptions, NSDate, NSProcessInfo, NSTimer};
use objc2_quartz_core::CATransaction;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Seconds it takes to fade in or out.
const FADE: f32 = 0.2;
/// After 退出 it may wave for so long. All has to be gone within a second, the fading included.
const WAVE: f64 = 0.76;
/// Only the disk may take longer, when nothing is to be seen any more: what it remembers is worth that.
const DISK: Duration = Duration::from_secs(4);
/// Seconds between two savings when nothing special happens, and when the last one has failed.
const KEEP: f64 = 300.0;
const AGAIN: f64 = 20.0;

pub mod note {
    /// The screens, their scale or the Dock may have changed.
    pub const SCREENS: u32 = 1;
    /// The computer goes to sleep.
    pub const SAVE: u32 = 4;
    /// The program was started once more.
    pub const CALLED: u32 = 16;
    pub const QUIT: u32 = 32;
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static NOTES: Cell<u32> = const { Cell::new(0) };
    /// When that start began that has called last, if it has said so.
    static CALLED: Cell<Option<f64>> = const { Cell::new(None) };
    /// The display went on (true) or off.
    static LIT: Cell<Option<bool>> = const { Cell::new(None) };
    /// When the next beat is due.
    static DUE: Cell<f64> = const { Cell::new(0.0) };
    /// The left button is down on the duck.
    static PRESSED: Cell<bool> = const { Cell::new(false) };
    static MENU: Cell<bool> = const { Cell::new(false) };
    static HEART: RefCell<Option<Retained<NSTimer>>> = const { RefCell::new(None) };
    /// A window that has been closed and is let go with the next beat.
    static LATER: RefCell<Vec<Retained<NSWindow>>> = const { RefCell::new(Vec::new()) };
    static START: Instant = Instant::now();
}

/// Seconds since the program began.
fn clock() -> f64 {
    START.with(|s| s.elapsed().as_secs_f64())
}
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}
/// Something has happened: no waiting for the next beat.
fn hurry() {
    DUE.set(0.0);
    arm();
}
pub fn tell(n: u32) {
    NOTES.set(NOTES.get() | n);
    hurry();
}
pub fn later(w: Retained<NSWindow>) {
    LATER.with_borrow_mut(|l| l.push(w));
}

/// As C keeps it.
#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: std::ffi::c_long,
    zone: *mut std::ffi::c_char,
}
extern "C" {
    fn localtime_r(t: *const i64, to: *mut Tm) -> *mut Tm;
    fn tzset();
}

fn date() -> Now {
    let unix = one::unix();
    let t = unsafe {
        let mut t: Tm = std::mem::zeroed();
        localtime_r(&(unix as i64), &mut t);
        t
    };
    Now { unix, hour: t.hour as u8, minute: t.min as u8, month: (t.mon + 1) as u8, day: t.mday as u8, weekday: t.wday as u8 }
}

struct App {
    mtm: MainThreadMarker,
    pet: Pet,
    hub: Retained<Hub>,
    body: Layer,
    air: Layer,
    keys: Retained<Panel>,
    /// The menu; it has had the keyboard; it has come from the menu bar.
    sheets: Sheets,
    reads: bool,
    from_tray: bool,
    tray: Tray,
    player: Player,
    store: Store,

    eyes: Eyes,
    scene: Scene,
    watch: Watch,
    hands: Hands,
    saving: bool,
    display: Display,

    screens: Vec<Screen>,
    stood: Stood,
    list_at: Option<f64>,

    /// When it came, and when it waved last.
    came: f64,
    waved: f64,
    /// The last beat, the next look around, the next small chores, the next saving.
    last: f64,
    look_at: f64,
    chores_at: f64,
    save_at: f64,
    /// When it listens for other programs next, if people let those call it. Words can be dropped on it (its plate hangs).
    claw_at: f64,
    hung: bool,
    /// It has begun anew, because nothing of what it had kept could be read.
    lost: bool,
    trouble: Option<Trouble>,
    told: Vec<Trouble>,
    /// This macOS can start it with the computer.
    autostart: bool,

    /// 0: not to be seen, 1: all there.
    strength: f32,
    /// Seconds a picture takes.
    cost: f32,

    /// Where the pointer was last, and when it last moved.
    pointer: Vec2,
    moved: f64,
    paw: Paw,
    /// The pointer is over the duck; when it came there, and when it last moved there. It is a hand now.
    near: bool,
    hovers: (f64, f64),
    pointed: bool,
    /// The button is up, although nobody has told us: since then.
    up: Option<f64>,
    /// When people last had to do with it, and when the menu was closed.
    touched: f64,
    closed: f64,
    /// It lets the mouse through since the wheel was turned at this place.
    through: Option<Vec2>,
    /// It has the keyboard for a game, since then.
    typed: Option<f64>,

    /// 退出 was chosen: by then it must begin to fade, waving or not.
    quit_by: Option<f64>,
    leaving: bool,
    mirror: Option<Mirror>,
}

impl App {
    fn beat(&mut self, notes: u32) -> f64 {
        let t = clock();
        let dt = (t - self.last) as f32;
        self.last = t;
        self.read(notes, t);
        if t >= self.look_at {
            self.look(t);
        }
        if t >= self.chores_at {
            self.chores(t);
        }
        let was = self.pointer;
        self.pointer = desk::pointer();
        let (p, input, idle) = (self.pointer, last_input(t), quiet());
        if was != p {
            self.moved = t;
        }
        // It may be on its way to the duck.
        let (belly, unit) = (self.pet.spot - Vec2::Y * self.pet.unit(), self.pet.unit());
        if was != p && self.strength > 0.0 && self.volume() > 0.0 && p.distance(belly) < 4.0 * unit {
            self.player.ready();
        }
        if self.through.is_some_and(|q| p.distance(q) > 4.0 * desk::fine() as f32 || idle > 0.7) {
            self.through = None;
            self.body.let_through(Past::Wheel, false);
        }
        if self.typed.is_some_and(|s| t - s > 0.5) && !self.keys.isKeyWindow() {
            // People have turned to something else.
            self.keyboard(false);
            self.pet.pointer(Pointer::Away);
        }
        if MENU.get() || self.typed.is_some() {
            self.hands.clicked(input);
        }
        self.leaf(t);
        self.pet.world = World { quiet: idle, typing: self.hands.typing(t, input, (p.x as i32, p.y as i32)), hush: self.eyes.hush };
        if self.strength > 0.0 {
            self.pet.pointer(Pointer::Move(p));
        }
        // One that only passes will not press.
        if self.near && t - self.hovers.0 > 0.12 && t - self.hovers.1 < 0.5 && self.volume() > 0.0 {
            self.player.warm();
        }
        if self.pet.settings.claw && claws(&self.pet) && t >= self.claw_at {
            self.claw_at = t + 0.5;
            claw::tend(&mut self.pet, &folder());
        }
        self.pet.tick(dt, date());
        // When it has gone in among the reeds, they are still there for a moment. A click on them is for the program behind.
        let bare = self.pet.bare();
        self.body.let_through(Past::Bare, bare);
        for a in self.pet.asks() {
            self.serve(a);
        }
        if self.quit_by.is_some_and(|q| t >= q) {
            self.leaving = true;
        }
        self.sing();
        // Slowly even after a long pause: that is what the fading is for.
        let step = dt.min(0.034) / FADE;
        self.strength = if self.seen() { (self.strength + step).min(1.0) } else { (self.strength - step).max(0.0) };
        self.paint(t);
        self.reflect(t);
        if self.leaving && self.strength <= 0.0 {
            self.tray.remove();
            self.store.settle(DISK);
            one::end(0);
        }
        self.period(t)
    }

    fn seen(&self) -> bool {
        !self.pet.hidden && !self.watch.away && !self.display.off && !self.leaving
    }

    /// Seconds until the next beat.
    fn period(&mut self, t: f64) -> f64 {
        let own = self.pace(t);
        self.sheets.rate(t).map_or(own, |r| own.min(1.0 / r as f64))
    }
    fn pace(&mut self, t: f64) -> f64 {
        let fps = if self.strength > 0.0 && !self.seen() || self.strength < 1.0 && self.seen() {
            60.0
        } else if self.strength <= 0.0 {
            return (self.look_at - t).clamp(0.05, 1.0);
        } else {
            let in_hand = PRESSED.get() || t - self.touched < 2.0;
            rate(self.pet.pace(), self.saving, in_hand, self.cost).clamp(1.0, 60.0)
        };
        1.0 / fps as f64
    }

    fn read(&mut self, notes: u32, t: f64) {
        let is = |n: u32| notes & n != 0;
        if let Some(on) = LIT.take() {
            self.display.told(t, on);
        }
        if is(note::SCREENS) || self.list_at.is_some_and(|l| t >= l) {
            // One thing changes after the other, and nobody speaks of the last one: look once more.
            self.list_at = is(note::SCREENS).then_some(t + 1.5);
            self.rearrange();
        }
        if is(note::SAVE) {
            self.save(t);
        }
        if is(note::CALLED) {
            match calls(CALLED.take(), self.came, self.waved, self.seen()) {
                Called::Nothing => {}
                Called::Waves if self.pet.here() => self.waved = t,
                _ => self.come(t),
            }
        }
        if is(note::QUIT) {
            self.quit(t);
        }
    }

    /// The place it takes on the desktop.
    fn duck(&self) -> Rect {
        let (s, u) = (self.pet.spot, self.pet.unit());
        Rect::new((s.x - 0.8 * u) as i32, (s.y - 2.1 * u) as i32, (s.x + 0.8 * u) as i32, s.y as i32)
    }

    fn look(&mut self, t: f64) {
        let duck = self.duck();
        self.display.step(t, quiet());
        self.scene = self.eyes.look(self.mtm, t, &duck, &self.screens);
        let (covered, sure) = match self.scene {
            Scene::Locked => (true, true),
            Scene::Full { at, sure } => (at.meets(&duck), sure),
            Scene::Free | Scene::Snipping => (false, false),
        };
        let was = self.watch.away;
        // While it is not to be seen yet, there is nothing to wait for either.
        if self.watch.step(t, covered, sure || self.strength <= 0.0) && !was {
            self.vanish();
        }
        if self.volume() <= 0.0 {
            self.player.hush();
        }
        self.look_at = t + if self.watch.undecided() { 0.1 } else if self.strength > 0.0 { 0.5 } else { 1.0 };
    }

    /// It is about to be out of sight: nobody can hold it any more, and a game has to wait.
    fn vanish(&mut self) {
        self.let_go();
        self.pet.pointer(Pointer::Away);
    }

    fn chores(&mut self, t: f64) {
        self.chores_at = t + 2.0;
        // The Dock grows and shrinks, and macOS does not always say so. Were that ever missed, nobody could reach the duck.
        self.rearrange();
        // People travel.
        unsafe { tzset() };
        self.saving = look::saving();
        self.remember(t);
        let hung = drop::READY && self.pet.memory.town.hung();
        if std::mem::replace(&mut self.hung, hung) != hung {
            if let Some(v) = self.body.panel.contentView() {
                drop::watch(&v, hung);
            }
        }
        let icon = if self.pet.gone().is_some() { Icon::Nest } else { Icon::Duck };
        let tip = match self.trouble {
            _ if self.pet.hidden => "GAGA 藏好了，点它选「叫到眼前来」就回来".to_string(),
            Some(w) => format!("GAGA · {}", w.words()),
            None => format!("GAGA · {}", self.pet.how()),
        };
        self.tray.keep(icon, &tip, self.mtm);
        if t >= self.save_at {
            self.save(t);
        }
    }

    /// Looks whether its memory works, and lets it say so if not: no window, and once each time the program runs.
    fn remember(&mut self, t: f64) {
        let failed = self.store.trouble();
        if failed.is_some() {
            // People may make room any time.
            self.save_at = self.save_at.min(t + AGAIN);
        }
        // Once may be chance.
        self.trouble = failed.filter(|f| f.1 > 1).map(|f| f.0).or(self.lost.then_some(Trouble::Broken));
        if let Some(w) = self.trouble.filter(|w| !self.told.contains(w) && self.seen()) {
            let words = match w {
                Trouble::Full => Say::DiskFull,
                Trouble::Shut => Say::Unwritten,
                Trouble::Broken => Say::Unreadable,
            };
            if self.pet.mention(words) {
                self.told.push(w);
            }
        }
    }

    /// The screens may not be what they were.
    fn rearrange(&mut self) {
        let new = desk::screens(self.mtm);
        if new.is_empty() || screens::alike(&self.screens, &new) {
            return;
        }
        self.fold();
        let old = std::mem::replace(&mut self.screens, new);
        self.stood.change(&mut self.pet, old, &self.screens);
    }

    fn text(&self) -> String {
        let a = self.pet.area();
        // The screen it stood on tells the next start what the place means.
        format!("{}screen {} {} {} {}\n", self.pet.save(), a.x, a.y, a.w, a.h)
    }
    fn save(&mut self, t: f64) {
        self.save_at = t + KEEP;
        self.store.write(self.text());
    }

    /// What only the program can do for it.
    fn serve(&mut self, a: Ask) {
        let t = self.last;
        match a {
            Ask::Save => self.save(t),
            Ask::Copy => {
                let done = clip::put(&self.pet.portrait(1.0), None);
                self.pet.copied(if done { Copied::Clipboard } else { Copied::Nowhere });
            }
            Ask::Link => {
                let done = clip::words(&self.pet.link());
                self.pet.linked(done);
            }
            Ask::Hide => {
                self.pet.hidden = true;
                self.vanish();
                self.save(t);
                self.chores_at = t;
            }
            Ask::Show => {
                self.pet.hidden = false;
                self.eyes.pardon();
                self.watch = Watch::default();
                self.chores_at = t;
            }
            Ask::Quit => self.leaving = true,
            Ask::Help => help::open(&help::PLAY, self.duck(), &self.hub, self.mtm),
            Ask::Autostart(on) => {
                if on && startup::is_visiting() {
                    help::open(&help::ZIP, self.duck(), &self.hub, self.mtm);
                } else {
                    startup::set(on);
                }
                self.pet.settings.autostart = startup::is_on();
            }
            Ask::Keys(on) => self.keyboard(on),
        }
    }

    /// Takes the keyboard for the space bar, without coming in front of the program people are in; or gives it back.
    fn keyboard(&mut self, on: bool) {
        if on {
            if self.typed.replace(self.last).is_none() {
                self.keys.orderFrontRegardless();
                self.keys.makeKeyWindow();
            }
        } else if self.typed.take().is_some() {
            // With that the window people were in has it again.
            self.keys.orderOut(None);
        }
    }

    fn volume(&self) -> f32 {
        let s = &self.pet.settings;
        if !s.sound || !self.seen() || matches!(self.scene, Scene::Full { .. } | Scene::Locked) {
            0.0
        } else {
            self.pet.volume()
        }
    }
    fn sing(&mut self) {
        let volume = self.volume();
        for c in self.pet.cues() {
            if volume > 0.0 {
                self.player.play(c, volume);
            }
        }
    }

    fn paint(&mut self, t: f64) {
        if self.strength <= 0.0 {
            self.air.hide();
            self.body.hide();
            return;
        }
        let began = Instant::now();
        let on = screens::nearest(&self.screens, self.pet.spot).cloned();
        let f = self.pet.frame();
        let (at, cut) = ((f.x, f.y), on.as_ref().is_some_and(|s| s.cuts(f.x, f.body.w)));
        // Both at once: the shadow is cut out around the body, and nobody is to see the one without the other.
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.body.show(t, f.body, f.parts[0], at, cut, self.strength);
        self.air.show(t, f.air, f.parts[1], at, cut, self.strength);
        CATransaction::commit();
        self.cost += (began.elapsed().as_secs_f32() - self.cost) * 0.1;
    }

    fn reflect(&mut self, t: f64) {
        let Some(mut m) = self.mirror.take() else { return };
        match m.choice(t) {
            Some(Do::Choose(id)) => {
                self.fold();
                self.command(id);
            }
            Some(Do::Open { tray }) => {
                self.fold();
                let belly = self.pet.spot - Vec2::Y * 0.6 * self.pet.unit();
                self.unfold((!tray).then_some(belly));
            }
            Some(Do::Lead(id)) => {
                self.sheets.lead(id);
            }
            None => {}
        }
        let done = m.look(t, &self.body, &self.air, &self.sheets.layers, || {
            let l = |l: &Layer| {
                let f = l.panel.frame();
                let there = l.panel.occlusionState().contains(NSWindowOcclusionState::Visible);
                format!("{},{} {}x{} up={} there={there} past={}", f.origin.x, f.origin.y, f.size.width, f.size.height, l.panel.isVisible(), l.past)
            };
            let s: Vec<_> = self.screens.iter().map(|s| format!("{} full={:?} area={:?}", s.name, s.full, s.area)).collect();
            format!(
                "doing={} says={:?} spot={} strength={} scene={:?} fine={} cost={:.1}ms tray={} body=[{}] air=[{}] menu={:?} keys={} pointer={} near={} quiet={:.0} screens={s:?}",
                self.pet.doing(), self.pet.words(), self.pet.spot, self.strength, self.scene, desk::fine(), self.cost * 1000.0,
                self.tray.wide(self.mtm), l(&self.body), l(&self.air),
                self.sheets.layers.iter().filter(|s| s.shown.is_some()).map(l).collect::<Vec<_>>(), self.keys.isKeyWindow(), self.pointer, self.near, quiet(),
            )
        });
        if done {
            self.save(t);
            self.leaving = true;
        }
        self.mirror = Some(m);
    }

    /// Where the pointer is, and what that means: is a click ours, and which hand is to be seen? Asked in every beat, and more often
    /// while it moves about nearby: macOS does not look for itself where our picture is transparent.
    fn feel(&mut self) {
        let (t, p) = (clock(), desk::pointer());
        if p != self.pointer {
            (self.pointer, self.moved) = (p, t);
            if self.strength > 0.0 {
                self.pet.pointer(Pointer::Move(p));
            }
        }
        let on = self.strength > 0.0 && !self.body.sieved() && self.body.holds(p);
        if PRESSED.get() {
            // Everybody is told when a button comes up; but were it ever missed, the duck would hang on the pointer for ever.
            if NSEvent::pressedMouseButtons() & 1 != 0 {
                self.up = None;
            } else if t - *self.up.get_or_insert(t) > 0.3 {
                self.let_go();
            }
        } else {
            self.body.pass(!on);
        }
        let near = on || PRESSED.get();
        let comes = near && !std::mem::replace(&mut self.near, near);
        if comes {
            self.hovers.0 = t;
        }
        if near && (comes || t - self.moved < 0.01) {
            self.hovers.1 = t;
            if self.volume() > 0.0 {
                self.player.ready();
            }
        }
        // Something else may lie over it there.
        let ours = near && (PRESSED.get() || {
            let w = NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(desk::point(p), 0, self.mtm);
            w == self.body.panel.windowNumber() || w == self.air.panel.windowNumber()
        });
        if ours && !MENU.get() {
            self.point();
        } else if std::mem::take(&mut self.pointed) {
            NSCursor::arrowCursor().set();
        }
    }
    /// Seconds until that has to be asked again.
    fn follow(&self) -> f64 {
        let close = self.strength > 0.0 && clock() - self.moved < 1.0 && self.body.off(self.pointer) < 200.0 * desk::fine() as f32;
        if close && !MENU.get() { 1.0 / 60.0 } else { f64::MAX }
    }
    /// Shows what the pointer can do here.
    fn point(&mut self) {
        self.pointed = true;
        match self.pet.cursor() {
            Cursor::Arrow => NSCursor::arrowCursor().set(),
            c => self.paw.show(c == Cursor::Closed),
        }
    }

    fn press(&mut self, p: Vec2) {
        self.touched = clock();
        // The click beside a menu that closes it comes here, too. It is not meant for the duck.
        if MENU.get() || self.touched - self.closed < 0.2 {
            return;
        }
        self.hands.clicked(last_input(self.touched));
        self.up = None;
        if self.pet.pointer(Pointer::Down(p)) {
            PRESSED.set(true);
            self.point();
        }
        // Before the next picture: ears notice sooner than eyes when something is late.
        self.sing();
    }
    fn release(&mut self, p: Vec2) {
        self.touched = clock();
        self.hands.clicked(last_input(self.touched));
        if PRESSED.replace(false) {
            self.pet.pointer(Pointer::Up(p));
            self.sing();
        }
    }
    /// Fingers off, without the button having come up here.
    fn let_go(&mut self) {
        if PRESSED.replace(false) {
            self.pet.pointer(Pointer::Lost);
        }
    }
    /// People scroll the page behind, and the pointer has come to lie on the duck: the wheel is not for us. The next that comes finds
    /// its way to the window below by itself.
    fn wheel(&mut self, p: Vec2, notches: f32) {
        // A book that people have opened: they turn its pages with it.
        if PRESSED.get() || self.pet.pointer(Pointer::Wheel(p, notches)) {
            return;
        }
        // Whoever has just touched it may be about to do so again: then it lets nothing through.
        if clock() - self.touched > 3.0 {
            self.through = Some(p);
            self.body.let_through(Past::Wheel, true);
        }
    }

    /// Somebody looks for it: to where nobody can miss it.
    fn come(&mut self, t: f64) {
        self.touched = t;
        self.display.off = false;
        self.let_go();
        self.rearrange();
        if let Some(a) = self.pet.areas.first() {
            self.pet.spot = Vec2::new(a.x + a.w * 0.5, a.y + a.h * 0.62);
            self.pet.home = self.pet.spot;
            self.pet.come_home();
        }
        // It comes up anew there, in front of all others.
        self.strength = 0.0;
        self.paint(t);
        self.pet.command(id::SHOW);
    }

    fn quit(&mut self, t: f64) {
        self.fold();
        if self.quit_by.is_none() {
            self.quit_by = Some(t + WAVE);
            self.save(t);
            // Whatever may hang then: by that time it is gone.
            let store = self.store.clone();
            let _ = std::thread::Builder::new().spawn(move || {
                std::thread::sleep(Duration::from_millis(1290));
                store.settle(DISK);
                one::end(0);
            });
        }
        self.pet.command(id::QUIT);
    }

    fn command(&mut self, id: u32) {
        let t = clock();
        self.touched = t;
        // Whoever finds its menu does see something.
        self.display.off = false;
        match id {
            0 => {}
            menu::COME => self.come(t),
            id::QUIT => self.quit(t),
            _ => self.pet.command(id),
        }
        if self.volume() <= 0.0 {
            self.player.hush();
        }
    }

    /// The menu is about to open.
    fn opens(&mut self) {
        MENU.set(true);
        self.let_go();
        self.keyboard(false);
        self.touched = clock();
    }
    fn shuts(&mut self) {
        if MENU.replace(false) {
            self.closed = clock();
            self.hands.clicked(last_input(self.closed));
            self.pet.menu_closed();
        }
    }
    fn face(&self) -> Option<Rect> {
        self.pet.face().map(|f| Rect::new(f.x as i32, f.y as i32, (f.x + f.w) as i32, (f.y + f.h) as i32))
    }
    /// Where the menu of the icon hangs. (With several screens there is an icon on each, and AppKit tells of one.)
    fn below_icon(&self) -> Vec2 {
        let (p, k) = (desk::pointer(), desk::fine() as f32);
        let icon = self.tray.place(self.mtm);
        let on = |r: &Rect| p.x >= r.l as f32 && p.x < r.r as f32 && p.y >= r.t as f32 - k && p.y < r.b as f32 + k;
        let bar = |s: &&Screen| p.x >= s.full.l as f32 && p.x < s.full.r as f32 && p.y >= s.full.t as f32 && p.y < s.area.y;
        match (icon.filter(|r| !on(r)), self.screens.iter().find(bar)) {
            (Some(_), Some(s)) => Vec2::new(p.x - 12.0 * k, s.area.y),
            _ => icon.map_or(p, |r| Vec2::new(r.l as f32, r.b as f32)),
        }
    }
    /// Our own menu opens there; without a place, from the menu bar.
    fn unfold(&mut self, at: Option<Vec2>) {
        self.opens();
        let items = self.items(at.is_none());
        let (spot, face) = (at.unwrap_or_else(|| self.below_icon()), self.face());
        let Some(s) = screens::nearest(&self.screens, spot) else { return self.shuts() };
        let a = s.area;
        let free = Rect::new(a.x as i32, a.y as i32, (a.x + a.w) as i32, (a.y + a.h) as i32);
        self.sheets.open(items, spot, free, face, at.is_some(), clock());
        (self.reads, self.from_tray) = (false, at.is_none());
        // For the arrows. The program people are in stays in front.
        self.keys.orderFrontRegardless();
        self.keys.makeKeyWindow();
    }
    fn fold(&mut self) {
        if self.sheets.is_open() {
            self.sheets.close(clock());
            self.tray.light(false, self.mtm);
            if self.typed.is_none() {
                self.keys.orderOut(None);
            }
            self.shuts();
        }
    }
    /// What has come of it, after whatever people did in our own menu.
    fn turn(&mut self, then: Then) {
        // It reads along.
        if let Some(line) = self.sheets.over() {
            self.pet.over(line);
        }
        if then != Then::Stays {
            self.fold();
        }
        if let Then::Chosen(id) = then {
            self.command(id);
        }
    }
    fn leaf(&mut self, t: f64) {
        let then = self.sheets.step(t, self.face(), self.mtm);
        self.turn(then);
        if self.sheets.is_open() {
            // Whoever turns to something else takes the keyboard along.
            let has = self.keys.isKeyWindow();
            if self.reads && !has || matches!(self.scene, Scene::Locked) || self.leaving {
                return self.fold();
            }
            self.reads = has;
            self.tray.light(self.from_tray, self.mtm);
        }
    }

    fn items(&mut self, tray: bool) -> Vec<gaga_core::menu::Item> {
        // People may have switched it off elsewhere.
        self.pet.settings.autostart = startup::is_on();
        let (all, trouble) = (self.pet.menu(), self.trouble.map(Trouble::words));
        menu::items(all, trouble, tray, self.autostart)
    }
}

/// The heart beats. Whatever AppKit makes meanwhile is let go at once: without a pool of our own it would lie about until somebody
/// moves the mouse.
pub fn wake() {
    autoreleasepool(|_| {
        LATER.take();
        beat();
        with(App::feel);
    });
    arm();
}

fn beat() {
    let (due, t) = (DUE.get(), clock());
    // (A timer may come a hair too early.)
    if t < due - 0.0005 {
        return;
    }
    DUE.set(f64::MAX);
    if let Some(period) = with(|a| a.beat(NOTES.take())) {
        // Keeps time: a beat that began a little late does not make the next one late. But none is made up for.
        let from = if due > t - period { due } else { t };
        DUE.set(DUE.get().min(from + period));
    } else {
        // In the middle of something else: soon, then.
        DUE.set(t + 0.02);
    }
}

/// Sets the heart to the next time something has to be done.
fn arm() {
    let next = with(|a| a.follow()).map_or(f64::MAX, |f| clock() + f).min(DUE.get());
    let left = (next - clock()).clamp(0.0005, 1.5);
    HEART.with_borrow(|h| {
        if let Some(h) = h {
            // When there is time, macOS may wake us together with others: that saves power.
            h.setTolerance(if left > 0.03 { 0.01 } else { 0.0 });
            h.setFireDate(&NSDate::dateWithTimeIntervalSinceNow(left));
        }
    });
}

// What hear.rs brings.

/// Words are dragged over it (`yes`), or away again (drop.rs).
pub fn nears(yes: bool) {
    with(|a| {
        a.touched = clock();
        post::nears(&mut a.pet, yes);
    });
    hurry();
}
/// People have dropped these words on it (drop.rs). False: nothing in them for the duck.
pub fn mailed(text: &str) -> bool {
    let done = with(|a| {
        a.touched = clock();
        let taken = a.pet.mail(text) != Mail::Shut;
        if !taken {
            post::refuses(&mut a.pet);
        }
        taken
    });
    hurry();
    done == Some(true)
}
pub fn press(p: Vec2) {
    with(|a| a.press(p));
    hurry();
}
pub fn release(p: Vec2) {
    with(|a| a.release(p));
    hurry();
}
pub fn wheel(p: Vec2, notches: f32) {
    with(|a| {
        a.wheel(p, notches);
        a.feel();
    });
}
pub fn key() {
    with(|a| {
        a.touched = clock();
        a.pet.pointer(Pointer::Key);
    });
    hurry();
}
pub fn lit(on: bool) {
    LIT.set(Some(on));
    hurry();
}
/// Another one was started, and has said this.
pub fn called(word: &str) {
    let Some((quit, version, ago)) = one::word(word) else { return };
    // Called while it says good-bye, it cannot stay: the caller takes its place as soon as it has gone.
    let going = with(|a| a.quit_by.is_some()) == Some(true);
    CALLED.set(Some(clock() - ago));
    tell(if answer(quit || going, version, VERSION) == Answer::Leaving { note::QUIT } else { note::CALLED });
}
pub fn called_now() {
    CALLED.set(Some(clock()));
    tell(note::CALLED);
}
pub fn save_now() {
    with(|a| {
        let text = a.text();
        a.store.write_now(text);
    });
}

// The menu as macOS makes it.
pub fn opens(m: &NSMenu) {
    if m.title().to_string() == menu::WHOLE {
        with(App::opens);
        hurry();
    }
}
pub fn closes(m: &NSMenu) {
    if m.title().to_string() == menu::WHOLE {
        shut();
    }
}
fn shut() {
    with(App::shuts);
    hurry();
}
/// It reads along.
pub fn over(line: u32) {
    with(|a| a.pet.over(line));
    hurry();
}
pub fn chosen(id: u32) {
    with(|a| a.command(id));
    hurry();
}
/// Somebody wants the menu: of the duck, here; or, without a place, that of the icon.
pub fn menu(mtm: MainThreadMarker, at: Option<Vec2>) {
    let own = with(|a| {
        if a.sheets.is_open() {
            // The icon once more: enough of it. (Beside the menu on the duck, the next beat sees to it.)
            if at.is_none() {
                a.fold();
            }
            return None;
        }
        // The click that has just closed it does not open it again.
        if MENU.get() || clock() - a.closed < 0.2 {
            return None;
        }
        if !menu::read_out() {
            a.unfold(at);
            return None;
        }
        a.let_go();
        let spot = at.unwrap_or_else(|| a.below_icon());
        let clear = a.face().filter(|_| at.is_some());
        let screen = screens::nearest(&a.screens, spot).map(|s| s.full);
        Some((a.hub.clone(), a.items(at.is_none()), spot, clear, screen))
    });
    if let Some((hub, items, spot, clear, screen)) = own.flatten() {
        NSCursor::arrowCursor().set();
        menu::native(&hub, &items, mtm, spot, clear, screen);
        shut();
    }
    hurry();
}
/// Our own menu is open, and has the keys.
pub fn browses() -> bool {
    with(|a| a.sheets.is_open()) == Some(true)
}
pub fn browse(key: Key) {
    with(|a| {
        let then = a.sheets.key(key, clock());
        a.turn(then);
    });
    hurry();
}
pub fn sheet_up(p: Vec2) {
    with(|a| {
        let then = a.sheets.release(p);
        a.turn(then);
    });
    hurry();
}
pub fn sheet_wheel(p: Vec2, by: f32) {
    with(|a| a.sheets.wheel(p, by, clock()));
    hurry();
}

/// Reads what `App::text` has added.
fn old_screen(text: &str) -> Option<Screen> {
    let line = text.lines().find_map(|l| l.strip_prefix("screen "))?;
    let n: Vec<f32> = line.split(' ').filter_map(|v| v.trim().parse().ok()).collect();
    let &[x, y, w, h] = n.as_slice() else { return None };
    let full = Rect::new(x as i32, y as i32, (x + w) as i32, (y + h) as i32);
    Some(Screen { name: String::new(), full, clear: full, area: Area { x, y, w, h, scale: 1.0 } })
}

pub fn folder() -> PathBuf {
    std::env::home_dir().map_or_else(std::env::temp_dir, |h| h.join("Library/Application Support")).join("GAGA")
}

/// If we ever fall over: leave a line for whoever has to find out why.
fn write_down_why(folder: &Path) {
    let file = folder.join("gaga.log");
    std::panic::set_hook(Box::new(move |i| {
        eprintln!("{i}");
        if let Ok(mut f) = std::fs::File::options().create(true).append(true).open(&file) {
            let d = date();
            let _ = writeln!(f, "{} {}-{} {}:{:02} {i}", env!("CARGO_PKG_VERSION"), d.month, d.day, d.hour, d.minute);
        }
        one::end(1);
    }));
}

/// A new rig, which may move to another thread: what in it only one thread may count is still empty.
struct New(Rig);
unsafe impl Send for New {}

pub fn run() {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let app = autoreleasepool(|_| begin(mtm));
    if let Some((app, _place)) = app {
        app.run();
    }
}

fn begin(mtm: MainThreadMarker) -> Option<(Retained<NSApplication>, one::Place)> {
    clock();
    let folder = folder();
    let place = one::claim(&folder)?;
    write_down_why(&folder);
    // What takes longest is done meanwhile, on another thread.
    let rig = std::thread::Builder::new().spawn(|| New(Rig::new())).ok();

    let app = NSApplication::sharedApplication(mtm);
    // No icon in the Dock, no menu bar of its own, and never in front by itself.
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let hub = Hub::new(mtm);
    hub.listen(&app);
    look::may_point();
    // Programs without a proper window are put to sleep by macOS sooner or later. A duck that stands still for seconds would look
    // dead. (The computer itself may sleep when it wants to.)
    let awake = NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, ns_string!("The duck is alive"));
    std::mem::forget(awake);

    let store = Store::new(folder);
    let screens = desk::screens(mtm);
    let kept = store.read();
    let tray = Tray::new(&hub, mtm);
    let (body, air) = (Layer::new(mtm, false), Layer::new(mtm, true));
    let keys = Panel::new(mtm, true);
    keys.setIgnoresMouseEvents(true);
    keys.setAlphaValue(0.0);
    // (The menu bar can be reached there, too.)
    keys.setCollectionBehavior(keys.collectionBehavior() | NSWindowCollectionBehavior::FullScreenAuxiliary);
    text::warm();

    let rig = rig.and_then(|t| t.join().ok()).map_or_else(Rig::new, |n| n.0);
    let mut pet = Pet::with(rig, one::unix().to_bits() ^ (std::process::id() as u64) << 32, date());
    // Here people live with it: whoever comes out of its egg grows up with them.
    pet.raises = true;
    pet.can_claw = true;
    if !screens.is_empty() {
        pet.areas = screens.iter().map(|s| s.area).collect();
    }
    let a = pet.areas[0];
    pet.spot = Vec2::new(a.x + a.w - 420.0 * a.scale, a.y + a.h);
    let mut old = None;
    if let Kept::All(text) = &kept {
        pet.load(text);
        old = old_screen(text);
    }
    pet.settings.autostart = startup::is_on();
    let stood = Stood::begin(&mut pet, old, &screens);
    let t = clock();

    let it = App {
        mtm, pet, body, air, keys, sheets: Sheets::default(), reads: false, from_tray: false, tray, player: Player::default(), store,
        eyes: Eyes::default(), scene: Scene::Free, watch: Watch::default(), hands: Hands::default(), saving: false, display: Display::default(),
        screens, stood, list_at: None,
        // (The last beat is said to have been a moment ago: so there is something to be seen after the first.)
        came: t, waved: f64::MIN, last: t - 0.03, look_at: 0.0, chores_at: 0.0, save_at: t + KEEP,
        lost: kept == Kept::Broken, trouble: None, told: Vec::new(), autostart: startup::is_known(),
        strength: 0.0, cost: 0.0,
        pointer: desk::pointer(), moved: t, paw: Paw::default(), near: false, hovers: (0.0, 0.0), pointed: false, up: None,
        touched: f64::MIN, closed: f64::MIN, through: None, typed: None,
        quit_by: None, leaving: false, claw_at: 0.0, hung: false, mirror: Mirror::wanted(t), hub: hub.clone(),
    };
    APP.set(Some(it));
    HEART.set(Some(hub.heart()));
    arm();
    Some((app, place))
}
