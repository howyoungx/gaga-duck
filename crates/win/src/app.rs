//! Runs the duck: brings it what happens on the desktop, and shows what it makes of that.
//!
//! There are three windows. `hub` is never seen; it has the icon beside the clock and the menu, and hears what Windows
//! tells everybody. `body` shows what can be touched: Windows gives it the mouse only where its picture is not
//! transparent, everything beside the duck belongs to the program behind. `air` lies above it (hearts, words, shadow)
//! and lets every click through.
//!
//! All of it happens on one thread, in beats: first what people do, then time goes on, then the picture. Windows may
//! also call us in the middle of a beat. What it says then is only noted, and the next beat sees to it.
use crate::claw;
use crate::clip;
use crate::drop;
use crate::help;
use crate::measure::{self, Meter, Tidy};
use crate::one::{self, answer, called, Answer, Called, CALL, CLASS, QUIT, VERSION};
use crate::paw::Paw;
use crate::popup;
use crate::scene::{last_input, on_battery, quiet, rate, Display, Eyes, Hands, Scene, Watch};
use crate::screens::{self, Rect, Screen, Stood};
use crate::sound::Player;
use crate::startup;
use crate::store::{Kept, Store, Trouble};
use crate::tray::{self, Icon, Tray, TRAY};
use crate::wide;
use crate::window::{Layer, Past};
use gaga_core::acts::post;
use gaga_core::glam::Vec2;
use gaga_core::lines::Say;
use gaga_core::menu::{id, Item};
use gaga_core::pet::{Area, Ask, Cursor, Pet, Pointer, World};
use gaga_core::portrait::Copied;
use gaga_core::rig::Rig;
use gaga_core::text;
use gaga_core::town::{claws, Mail};
use gaga_core::util::Now;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::mem::{size_of, zeroed};
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Diagnostics::Debug::{SetUnhandledExceptionFilter, EXCEPTION_CONTINUE_SEARCH, EXCEPTION_POINTERS};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::System::SystemInformation::*;
use windows_sys::Win32::System::SystemServices::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::Ime::ImmAssociateContext;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::NIN_SELECT;
use windows_sys::Win32::UI::TabletPC::{TABLET_DISABLE_PRESSANDHOLD, WM_TABLET_QUERYSYSTEMGESTURESTATUS};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The class of the two windows that show the duck.
const PICTURE: &str = "GAGA.picture";
/// The icon beside the clock was chosen with the keyboard.
const NIN_KEYSELECT: u32 = NIN_SELECT + 1;
/// Seconds it takes to fade in or out.
const FADE: f32 = 0.2;
/// After 退出 it may wave for so long. All has to be gone within a second, the fading included.
const WAVE: f64 = 0.76;
/// Only the disk may take longer, when nothing is to be seen any more: what it remembers is worth that.
const DISK: Duration = Duration::from_secs(4);
/// Seconds between two savings when nothing special happens, and when the last one has failed.
const KEEP: f64 = 300.0;
const AGAIN: f64 = 20.0;

mod note {
    /// The screens, their scale or the taskbar may have changed.
    pub const SCREENS: u32 = 1;
    /// The taskbar was started anew.
    pub const TASKBAR: u32 = 2;
    /// The computer goes to sleep, or the login ends.
    pub const SAVE: u32 = 4;
    /// Something took the pressed button away from us.
    pub const LOST: u32 = 8;
    /// The program was started once more.
    pub const CALLED: u32 = 16;
    pub const QUIT: u32 = 32;
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static NOTES: Cell<u32> = const { Cell::new(0) };
    /// When that start began that has called last, if it has said so.
    static CALLED: Cell<Option<f64>> = const { Cell::new(None) };
    /// The display went on (true) or off. Both may be told within one beat, as when somebody comes back at the last moment:
    /// then the later word counts.
    static LIT: Cell<Option<bool>> = const { Cell::new(None) };
    /// When the next beat is due.
    static DUE: Cell<f64> = const { Cell::new(0.0) };
    /// The left button is down on the duck.
    static PRESSED: Cell<bool> = const { Cell::new(false) };
    static MENU: Cell<bool> = const { Cell::new(false) };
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
}
fn note(n: u32) {
    NOTES.set(NOTES.get() | n);
    hurry();
}

fn date() -> Now {
    unsafe {
        let mut t: SYSTEMTIME = zeroed();
        GetLocalTime(&mut t);
        let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64());
        Now { unix, hour: t.wHour as u8, minute: t.wMinute as u8, month: t.wMonth as u8, day: t.wDay as u8, weekday: t.wDayOfWeek as u8 }
    }
}

struct App {
    pet: Pet,
    hub: HWND,
    body: Layer,
    air: Layer,
    tray: Tray,
    player: Player,
    store: Store,

    eyes: Eyes,
    scene: Scene,
    watch: Watch,
    hands: Hands,
    /// On a battery, or every picture has to go through the line of a remote desktop: fewer have to do.
    saving: bool,
    display: Display,

    screens: Vec<Screen>,
    outline: ([i32; 5], Rect),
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
    /// What people should know about its memory, and what of that it has told them.
    trouble: Option<Trouble>,
    told: Vec<Trouble>,

    /// 0: not to be seen, 1: all there.
    strength: f32,
    /// Seconds a picture takes.
    cost: f32,
    calm: bool,
    tidy: Tidy,
    /// Others lie over all of it: nobody can see it.
    buried: bool,
    meter: Option<Meter>,

    /// Where the pointer was in the last beat.
    pointer: POINT,
    paw: Paw,
    /// The pointer is over the duck; when it came there, and when it last moved there.
    near: bool,
    hovers: (f64, f64),
    /// When people last had to do with it, and when they last clicked its icon.
    touched: f64,
    clicked: f64,
    /// When the menu was closed.
    closed: f64,
    /// It lets the mouse through since the wheel was turned at this place.
    through: Option<POINT>,
    /// It has the keyboard for a game. That belongs to this window.
    keys: Option<HWND>,

    /// 退出 was chosen: by then it must begin to fade, waving or not.
    quit_by: Option<f64>,
    leaving: bool,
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
        // (While the computer is locked nobody tells us where the pointer is: it stays.)
        let was = self.pointer;
        unsafe { GetCursorPos(&mut self.pointer) };
        let (p, input) = (self.pointer, last_input());
        // It may be on its way to the duck. Some sound cards take half a second to open.
        let (belly, unit) = (self.pet.spot - Vec2::Y * self.pet.unit(), self.pet.unit());
        if (was.x, was.y) != (p.x, p.y) && self.strength > 0.0 && self.volume() > 0.0 && spot(p).distance(belly) < 4.0 * unit {
            self.player.ready();
        }
        if self.through.is_some_and(|q| (p.x - q.x).abs() + (p.y - q.y).abs() > 4 || quiet(input) > 0.7) {
            self.through = None;
            self.body.let_through(Past::Wheel, false);
        }
        if self.keys.is_some() && unsafe { GetForegroundWindow() } != self.body.hwnd {
            // People have turned to something else.
            self.keys = None;
            self.pet.pointer(Pointer::Away);
        }
        if MENU.get() || self.keys.is_some() {
            self.hands.clicked(input);
        }
        self.pet.world = World { quiet: quiet(input), typing: self.hands.typing(t, input, (p.x, p.y)), hush: self.eyes.hush };
        if self.strength > 0.0 {
            self.pet.pointer(Pointer::Move(spot(p)));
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
        self.body.let_through(Past::Bare, self.pet.bare());
        for a in self.pet.asks() {
            self.serve(a);
        }
        if self.quit_by.is_some_and(|q| t >= q) {
            self.leaving = true;
        }
        self.sing();
        self.measure(t);
        // Slowly even after a long pause: that is what the fading is for.
        let step = dt.min(0.034) / FADE;
        self.strength = if self.seen() { (self.strength + step).min(1.0) } else { (self.strength - step).max(0.0) };
        self.paint(t);
        if self.leaving && self.strength <= 0.0 {
            tray::remove(self.hub);
            // Started again meanwhile, the program finds nobody here, and waits until we have ended.
            unsafe { DestroyWindow(self.hub) };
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
        let fps = if self.strength > 0.0 && !self.seen() || self.strength < 1.0 && self.seen() {
            60.0
        } else if self.strength <= 0.0 || self.buried {
            return (self.look_at - t).clamp(0.05, 1.0);
        } else {
            let in_hand = PRESSED.get() || t - self.touched < 2.0;
            rate(self.pet.pace(), self.saving, in_hand, self.cost).clamp(1.0, 60.0)
        };
        self.be_calm(fps < 25.0 && !self.near);
        1.0 / fps as f64
    }

    /// While there is no hurry, Windows may let us work on the small cores that need little power.
    fn be_calm(&mut self, yes: bool) {
        if std::mem::replace(&mut self.calm, yes) != yes {
            let speed = THREAD_POWER_THROTTLING_EXECUTION_SPEED;
            let s = THREAD_POWER_THROTTLING_STATE { Version: THREAD_POWER_THROTTLING_CURRENT_VERSION, ControlMask: speed, StateMask: if yes { speed } else { 0 } };
            unsafe { SetThreadInformation(GetCurrentThread(), ThreadPowerThrottling, &s as *const _ as _, size_of::<THREAD_POWER_THROTTLING_STATE>() as u32) };
        }
    }

    fn read(&mut self, notes: u32, t: f64) {
        let is = |n: u32| notes & n != 0;
        if is(note::LOST) {
            self.let_go();
        }
        if let Some(on) = LIT.take() {
            self.display.told(t, on);
        }
        if is(note::TASKBAR) {
            self.tray.lost();
            self.chores_at = t;
        }
        if is(note::SCREENS) || self.list_at.is_some_and(|l| t >= l) {
            // Windows changes one thing after the other, and does not always speak of the last one: look once more.
            self.list_at = is(note::SCREENS).then_some(t + 1.5);
            self.rearrange();
        }
        if is(note::SAVE) {
            self.save(t);
        }
        if is(note::CALLED) {
            match called(CALLED.take(), self.came, self.waved, self.seen() && !self.buried) {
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

    /// The screen it is on.
    fn screen(&self) -> Option<&Screen> {
        screens::nearest(&self.screens, self.pet.spot)
    }

    fn look(&mut self, t: f64) {
        let duck = self.duck();
        self.display.step(t, quiet(last_input()));
        self.scene = self.eyes.look(t, &duck);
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
        // (Without a picture `body` is not: Windows has refused the last one, and the next must be tried. `air` often has
        // nothing to show.)
        self.buried = self.strength >= 1.0 && self.body.is_buried(&duck) == Some(true) && self.air.is_buried(&duck) != Some(false);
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
        // Windows tells everybody when the screens or the taskbar change. Were that ever missed, nobody could reach the duck.
        let outline = screens::outline();
        if std::mem::replace(&mut self.outline, outline) != outline {
            note(note::SCREENS);
        }
        self.saving = on_battery() || unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0;
        self.remember(t);
        let hung = drop::READY && self.pet.memory.town.hung();
        if std::mem::replace(&mut self.hung, hung) != hung {
            drop::watch(self.body.hwnd, hung);
        }
        let icon = if self.pet.gone().is_some() { Icon::Nest } else { Icon::Duck };
        let tip = match self.trouble {
            _ if self.pet.hidden => "GAGA 藏好了，点一下就回来".to_string(),
            Some(w) => format!("GAGA · {}", w.words()),
            None => format!("GAGA · {}", self.pet.how()),
        };
        self.tray.keep(t, icon, &tip, self.screens.first().map_or(1.0, |s| s.area.scale));
        self.paw.ask();
        if self.tidy.due(self.pet.doing(), self.pet.busy(), measure::used().own) {
            measure::give_back();
            self.tidy.done(measure::used().own);
        }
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

    /// The screens are not what they were.
    fn rearrange(&mut self) {
        let new = screens::list();
        if new.is_empty() {
            return;
        }
        let old = std::mem::replace(&mut self.screens, new);
        if screens::alike(&old, &self.screens) {
            return;
        }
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
                let done = clip::put(self.hub, &self.pet.portrait(1.0));
                self.pet.copied(if done { Copied::Clipboard } else { Copied::Nowhere });
            }
            Ask::Link => {
                let done = clip::words(self.hub, &self.pet.link());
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
            Ask::Help => help::open(&help::PLAY, self.duck()),
            Ask::Autostart(on) => {
                if on && startup::in_a_zip() {
                    help::open(&help::ZIP, self.duck());
                } else {
                    startup::set(on);
                }
                self.pet.settings.autostart = startup::is_on();
            }
            Ask::Keys(true) => unsafe {
                if self.keys.is_none() {
                    self.keys = Some(GetForegroundWindow());
                    SetForegroundWindow(self.body.hwnd);
                }
            },
            Ask::Keys(false) => unsafe {
                if self.keys.is_some_and(|k| GetForegroundWindow() == self.body.hwnd && IsWindow(k) != 0) {
                    SetForegroundWindow(self.keys.unwrap_or(null_mut()));
                }
                self.keys = None;
            },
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
            // Wherever it comes up again, it will be in front.
            self.buried = false;
            return;
        }
        if self.buried {
            return;
        }
        let began = Instant::now();
        let on = self.screen().cloned();
        let spare = |r: Rect| on.as_ref().map_or(r, |s| s.spare(r));
        let f = self.pet.frame();
        let drawn = began.elapsed();
        let (at, cut) = ((f.x, f.y), on.as_ref().is_some_and(|s| s.cuts(f.x, f.body.w)));
        let body = self.body.ready(t, f.body, f.parts[0], at, cut, self.strength, spare);
        let air = self.air.ready(t, f.air, f.parts[1], at, cut, self.strength, spare);
        // One right after the other: the shadow is cut out around the body, and nobody is to see the one without the other.
        let sent = self.body.give(body) | self.air.give(air);
        let all = began.elapsed();
        self.cost += (all.as_secs_f32() - self.cost) * 0.1;
        if let Some(m) = &mut self.meter {
            m.picture(drawn.as_secs_f64(), (all - drawn).as_secs_f64(), sent);
            m.seen(measure::age);
        }
    }

    /// Somebody wants to know what it costs.
    fn measure(&mut self, t: f64) {
        let Some(m) = &mut self.meter else { return };
        let l = self.player.lag();
        m.sounds(l.sounds, l.all, l.worst);
        if let Some(r) = m.beat(t, measure::used) {
            let text = r.to_string();
            let _ = std::fs::write(folder().join("measure.txt"), &text);
            measure::tell(&text);
            self.meter = None;
        }
    }

    fn press(&mut self, p: POINT) {
        self.touched = clock();
        // The click beside a menu that closes it comes here, too. It is not meant for the duck.
        if MENU.get() || self.touched - self.closed < 0.2 {
            return;
        }
        self.hands.clicked(last_input());
        if self.pet.pointer(Pointer::Down(spot(p))) {
            NOTES.set(NOTES.get() & !note::LOST);
            PRESSED.set(true);
            unsafe { SetCapture(self.body.hwnd) };
            self.point();
        }
        // Before the next picture: ears notice sooner than eyes when something is late.
        self.sing();
    }
    fn release(&mut self, p: POINT) {
        self.touched = clock();
        self.hands.clicked(last_input());
        if PRESSED.replace(false) {
            self.pet.pointer(Pointer::Up(spot(p)));
            unsafe { ReleaseCapture() };
            // Let go of far from the duck, the pointer is over another window: that has its own.
            if self.pet.cursor() == Cursor::Open {
                self.point();
            }
            self.sing();
        }
    }
    /// Fingers off, without the button having come up here.
    fn let_go(&mut self) {
        if PRESSED.replace(false) {
            self.pet.pointer(Pointer::Lost);
            unsafe { ReleaseCapture() };
        }
    }
    /// Shows what the pointer can do here. From press to release nobody asks for that: then it stays as it is.
    fn point(&mut self) {
        let scale = self.screen().map_or(1.0, |s| s.area.scale);
        match self.pet.cursor() {
            Cursor::Arrow => unsafe { SetCursor(LoadCursorW(null_mut(), IDC_ARROW)); },
            c => self.paw.show(c == Cursor::Closed, scale),
        }
    }
    fn hover(&mut self, p: POINT, held: bool) {
        if !held {
            self.let_go();
        }
        let (t, comes) = (clock(), !std::mem::replace(&mut self.near, true));
        // Windows also speaks of a pointer that rests, whenever something moves below it. Nobody is about to press then.
        if comes || (p.x, p.y) != (self.pointer.x, self.pointer.y) {
            self.hovers.1 = t;
            if self.volume() > 0.0 {
                self.player.ready();
            }
        }
        if comes {
            self.hovers.0 = t;
            let mut e = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.body.hwnd, dwHoverTime: 0 };
            unsafe { TrackMouseEvent(&mut e) };
            hurry();
        }
    }
    /// People scroll the page behind, and the pointer has come to lie on the duck: the wheel is not for us. What has come
    /// here goes on to the window below, so that not a notch is lost; the next ones find their way there by themselves.
    fn wheel(&mut self, p: POINT, msg: u32, wp: WPARAM, lp: LPARAM) {
        if PRESSED.get() {
            return;
        }
        // A book that people have opened: they turn its pages with it. (One notch is 120; sideways there is nothing to turn.)
        let notches = (wp >> 16) as u16 as i16 as f32 / 120.0;
        if msg == WM_MOUSEWHEEL && self.pet.pointer(Pointer::Wheel(spot(p), notches)) {
            return;
        }
        self.body.let_through(Past::Wheel, true);
        unsafe {
            let below = WindowFromPoint(p);
            if !below.is_null() && below != self.body.hwnd {
                PostMessageW(below, msg, wp, lp);
            }
        }
        // Whoever has just touched it may be about to do so again: then it lets nothing else through.
        if clock() - self.touched > 3.0 {
            self.through = Some(p);
        } else if self.through.is_none() {
            self.body.let_through(Past::Wheel, false);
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
            popup::COME => self.come(t),
            id::QUIT => self.quit(t),
            _ => self.pet.command(id),
        }
        if self.volume() <= 0.0 {
            self.player.hush();
        }
    }

    /// The icon beside the clock was clicked.
    fn toggle(&mut self) {
        let t = clock();
        // Many people double-click everything. That is meant once.
        if t - self.clicked < unsafe { GetDoubleClickTime() } as f64 / 1000.0 {
            return;
        }
        (self.clicked, self.touched) = (t, t);
        let seen = self.seen();
        self.display.off = false;
        self.pet.command(if seen { id::HIDE } else { id::SHOW });
    }
}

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

fn spot(p: POINT) -> Vec2 {
    Vec2::new(p.x as f32, p.y as f32)
}
/// Two halves of a number, as Windows packs places. They may be negative: there are screens left of the main one.
fn place(v: u32) -> POINT {
    POINT { x: v as i16 as i32, y: (v >> 16) as i16 as i32 }
}
/// Where the mouse was when the message that is worked on was sent. By now it may be elsewhere.
fn then() -> POINT {
    place(unsafe { GetMessagePos() })
}

fn beat() {
    let (due, t) = (DUE.get(), clock());
    if t < due {
        return;
    }
    DUE.set(f64::MAX);
    if let Some(period) = with(|a| a.beat(NOTES.take())) {
        // Keeps time: a beat that began a little late does not make the next one late. But none is made up for.
        let from = if due > t - period { due } else { t };
        DUE.set(DUE.get().min(from + period));
    }
    if popup::fade() {
        DUE.set(DUE.get().min(t + 1.0 / 60.0));
    }
}

/// People are on this line of the menu, and it reads along.
fn read_along(line: u32) {
    with(|a| a.pet.over(line));
    hurry();
}

fn open_menu(tray: bool, at: POINT) {
    if MENU.replace(true) {
        return;
    }
    let made = with(|a| {
        a.let_go();
        a.touched = clock();
        // People may have switched it off elsewhere.
        a.pet.settings.autostart = startup::is_on();
        let mut items = a.pet.menu();
        if let Some(w) = a.trouble {
            items.insert(0, Item::Do { id: 0, text: w.words().into(), on: false, ticked: false });
        }
        if tray {
            let come = Item::Do { id: popup::COME, text: "叫到眼前来".into(), on: true, ticked: false };
            items.splice(0..0, [come, Item::Line]);
        }
        // A click beside the clock has given the keyboard to the taskbar; people were working elsewhere.
        let front = unsafe { GetForegroundWindow() };
        let back = a.keys.take().unwrap_or(if tray { a.eyes.desk } else { front });
        (a.hub, items, back, screens::nearest(&a.screens, spot(at)).cloned())
    });
    if let Some((hub, items, back, screen)) = made {
        let face = || with(|a| a.pet.face()).flatten().map(|f| Rect::new(f.x as i32, f.y as i32, (f.x + f.w) as i32, (f.y + f.h) as i32));
        unsafe { SetTimer(hub, 1, USER_TIMER_MINIMUM, None) };
        // The page on how to play is to stay in front.
        let id = popup::choose(hub, items, at, screen, &face, &read_along, |id| if id == id::HELP { null_mut() } else { back });
        unsafe { KillTimer(hub, 1) };
        with(|a| {
            a.closed = clock();
            a.hands.clicked(last_input());
            a.pet.menu_closed();
            a.command(id);
        });
        hurry();
    }
    MENU.set(false);
}

/// Hears what is meant for the whole program.
unsafe extern "system" fn hub(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        CALL => {
            // Called while it says good-bye, it cannot stay: the caller takes its place as soon as it has gone.
            let going = with(|a| a.quit_by.is_some()) == Some(true);
            let word = answer(wp == QUIT || going, lp, VERSION);
            CALLED.set(one::ago(wp).map(|s| clock() - s));
            note(if word == Answer::Leaving { note::QUIT } else { note::CALLED });
            return word as LRESULT;
        }
        TRAY => match lp as u32 & 0xFFFF {
            NIN_SELECT | NIN_KEYSELECT => {
                with(App::toggle);
                hurry();
            }
            WM_CONTEXTMENU => open_menu(true, place(wp as u32)),
            _ => {}
        },
        // The menu is open, and with it a message loop that knows nothing of beats.
        WM_TIMER => beat(),
        WM_MENUSELECT => {
            read_along(popup::line(wp as u32, lp as HMENU));
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE | WM_DPICHANGED => note(note::SCREENS),
        WM_POWERBROADCAST => {
            match wp as u32 {
                PBT_APMSUSPEND => note(note::SAVE),
                PBT_APMRESUMEAUTOMATIC => note(note::SCREENS),
                PBT_POWERSETTINGCHANGE => {
                    LIT.set(Some((*(lp as *const POWERBROADCAST_SETTING)).Data[0] != 0));
                    hurry();
                }
                _ => {}
            }
            return 1;
        }
        WM_QUERYENDSESSION => {
            note(note::SAVE);
            return 1;
        }
        WM_ENDSESSION if wp != 0 => {
            // When we return from here, the program ends.
            with(|a| a.store.write_now(a.text()));
        }
        WM_CLOSE => note(note::QUIT),
        _ if msg == RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) => note(note::TASKBAR | note::SCREENS),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

/// Hears what is done to the duck itself.
unsafe extern "system" fn picture(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        // Never comes to the front by a click, and the click counts all the same.
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        // The second one of a quick pair has another name. Those who skip rope are quicker than that.
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            with(|a| a.press(then()));
            hurry();
        }
        WM_LBUTTONUP => {
            with(|a| a.release(then()));
            hurry();
        }
        WM_CAPTURECHANGED if PRESSED.get() => note(note::LOST),
        WM_MOUSEMOVE => {
            with(|a| a.hover(then(), wp as u32 & MK_LBUTTON != 0));
        }
        WM_MOUSELEAVE => {
            with(|a| a.near = false);
            hurry();
        }
        WM_RBUTTONUP => open_menu(false, then()),
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            with(|a| a.wheel(then(), msg, wp, lp));
        }
        // Windows asks this before it hands us the message about where the mouse has gone: what `then` tells is still the
        // place before. A pointer that leaps onto the duck would stay an arrow there.
        WM_SETCURSOR => {
            with(|a| {
                let mut p = a.pointer;
                GetCursorPos(&mut p);
                a.pet.pointer(Pointer::Move(spot(p)));
                a.point();
            });
            return 1;
        }
        // Only while people have given it the keyboard. Bit 30: the key is being held down.
        WM_KEYDOWN if wp == VK_SPACE as usize && lp & (1 << 30) == 0 => {
            with(|a| {
                a.touched = clock();
                a.pet.pointer(Pointer::Key);
            });
            hurry();
        }
        // A finger on a touch screen that stays where it is holds the duck; it does not want a menu.
        WM_TABLET_QUERYSYSTEMGESTURESTATUS => return TABLET_DISABLE_PRESSANDHOLD as LRESULT,
        // Its size is our own business. Windows 11 asks for it on the way to a screen of another scale, and would choose
        // one itself. What it brings along is the size we have just given: that is right.
        WM_GETDPISCALEDSIZE => return 1,
        WM_DPICHANGED => {}
        WM_CLOSE => note(note::QUIT),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}

/// What wakes us. (The number for "all" is from the time before there were fingers and pens.)
const ANYTHING: u32 = QS_ALLINPUT | QS_TOUCH | QS_POINTER;

/// Everything people and Windows have for us now.
fn hear() {
    unsafe {
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

/// A new rig, which may move to another thread: what in it only one thread may count is still empty.
struct New(Rig);
unsafe impl Send for New {}

/// The duck's rig, while it is being made on a thread of its own.
struct Soon(Option<JoinHandle<New>>);

impl Soon {
    fn new() -> Self {
        Soon(std::thread::Builder::new().spawn(|| New(Rig::new())).ok())
    }
    /// Until it is there this thread hears what it is told.
    fn wait(self) -> Rig {
        while let Some(t) = self.0.as_ref().filter(|t| !t.is_finished()) {
            unsafe { MsgWaitForMultipleObjectsEx(1, &t.as_raw_handle(), INFINITE, ANYTHING, MWMO_INPUTAVAILABLE) };
            hear();
        }
        self.0.and_then(|t| t.join().ok()).map_or_else(Rig::new, |n| n.0)
    }
}

/// Waits for something to happen, or for the next beat.
struct Timer(HANDLE);

impl Timer {
    fn new() -> Self {
        unsafe {
            let exact = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
            // Older ones know no exact timers.
            Timer(if exact.is_null() { CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS) } else { exact })
        }
    }
    fn rest(&self) {
        let left = DUE.get() - clock();
        if left <= 0.0 {
            return;
        }
        // Less than 0: from now on, in units of 100 ns. When there is time, Windows may put off waking us a little and
        // do it together with others: that saves power.
        let due = -((left * 1e7) as i64).max(1);
        let slack = if left > 0.03 { 10 } else { 0 };
        unsafe {
            let n = (SetWaitableTimerEx(self.0, &due, 0, None, null(), null(), slack) != 0) as u32;
            MsgWaitForMultipleObjectsEx(n, &self.0, (left * 1000.0) as u32 + 20, ANYTHING, MWMO_INPUTAVAILABLE);
        }
    }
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
    std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("GAGA")
}

/// If we ever fall over: leave a line for whoever has to find out why, and no dead icon.
fn write_down_why(folder: &Path, hub: HWND) {
    let (file, hub) = (folder.join("gaga.log"), hub as isize);
    std::panic::set_hook(Box::new(move |i| {
        if let Ok(mut f) = std::fs::File::options().create(true).append(true).open(&file) {
            let d = date();
            let _ = writeln!(f, "{} {}-{} {}:{:02} {i}", env!("CARGO_PKG_VERSION"), d.month, d.day, d.hour, d.minute);
        }
        tray::remove(hub as HWND);
        one::end(1);
    }));
    // The same for what goes wrong in the depths of Windows, where Rust does not hear of it.
    HUB.store(hub, Ordering::Relaxed);
    unsafe { SetUnhandledExceptionFilter(Some(fallen)) };
}

/// Our window with the icon, for `fallen`.
static HUB: AtomicIsize = AtomicIsize::new(0);

unsafe extern "system" fn fallen(_: *const EXCEPTION_POINTERS) -> i32 {
    tray::remove(HUB.load(Ordering::Relaxed) as HWND);
    // Then as usual: Windows notes down what it was, and ends us.
    EXCEPTION_CONTINUE_SEARCH
}

unsafe fn class(name: &str, f: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT) {
    let name = wide(name);
    let mut c: WNDCLASSW = zeroed();
    c.lpfnWndProc = Some(f);
    c.hInstance = GetModuleHandleW(null());
    c.lpszClassName = name.as_ptr();
    RegisterClassW(&c);
}

pub fn run() {
    unsafe {
        // What takes longest is done meanwhile, on another thread.
        let rig = Soon::new();
        class(CLASS, hub);
        class(PICTURE, picture);
        // From here on we answer: many people double-click more than once, and the second start asks at once.
        let hub = CreateWindowExW(WS_EX_TOOLWINDOW, wide(CLASS).as_ptr(), wide("GAGA").as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), GetModuleHandleW(null()), null());
        // When people run us as administrator, these come from programs with fewer rights.
        for m in [CALL, TRAY, RegisterWindowMessageW(wide("TaskbarCreated").as_ptr())] {
            ChangeWindowMessageFilterEx(hub, m, MSGFLT_ALLOW, null_mut());
        }
        RegisterPowerSettingNotification(hub as HANDLE, &GUID_SESSION_DISPLAY_STATUS, DEVICE_NOTIFY_WINDOW_HANDLE);
        let folder = folder();
        let _ = std::fs::create_dir_all(&folder);
        write_down_why(&folder, hub);
        let icon = hub as isize;
        one::listen(move || tray::remove(icon as HWND));

        let store = Store::new(folder);
        let screens = screens::list();
        let kept = store.read();
        let body = Layer::new(PICTURE, null_mut(), false);
        let air = Layer::new(PICTURE, body.hwnd, true);
        // In a game its keys are keys, whatever language people write in.
        ImmAssociateContext(body.hwnd, null_mut());
        startup::follow();
        text::warm();

        let mut pet = Pet::with(rig.wait(), GetTickCount64() ^ (GetCurrentProcessId() as u64) << 32, date());
        // Here people live with it: whoever comes out of its egg grows up with them.
        pet.raises = true;
        pet.can_claw = true;
        if !screens.is_empty() {
            pet.areas = screens.iter().map(|s| s.area).collect();
        }
        // Near the lower right corner, but not where Windows shows its messages.
        let a = pet.areas[0];
        pet.spot = Vec2::new(a.x + a.w - 420.0 * a.scale, a.y + a.h);
        let mut old = None;
        if let Kept::All(text) = &kept {
            pet.load(text);
            old = old_screen(text);
        }
        pet.settings.autostart = startup::is_on();
        let stood = Stood::begin(&mut pet, old, &screens);

        let app = App {
            pet, hub, body, air, tray: Tray::new(hub), player: Player::default(), store,
            eyes: Eyes::default(), scene: Scene::Free, watch: Watch::default(), hands: Hands::default(), saving: false, display: Display::default(),
            screens, outline: screens::outline(), stood, list_at: None,
            // (The last beat is said to have been a moment ago: so there is something to be seen after the first.)
            came: clock(), waved: f64::MIN, last: clock() - 0.03, look_at: 0.0, chores_at: 0.0, save_at: clock() + KEEP,
            lost: kept == Kept::Broken, trouble: None, told: Vec::new(),
            strength: 0.0, cost: 0.0, calm: false, tidy: Tidy::default(), buried: false, meter: measure::wanted(std::env::args()).map(|s| Meter::new(clock(), s)),
            pointer: zeroed(), paw: Paw::default(), near: false, hovers: (0.0, 0.0), touched: f64::MIN, clicked: f64::MIN, closed: f64::MIN, through: None, keys: None,
            quit_by: None, leaving: false, claw_at: 0.0, hung: false,
        };
        APP.with(|a| *a.borrow_mut() = Some(app));

        let timer = Timer::new();
        loop {
            hear();
            beat();
            timer.rest();
        }
    }
}
