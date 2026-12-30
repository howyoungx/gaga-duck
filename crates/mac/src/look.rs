//! What is going on at the computer: a film, a game, a talk, nobody there. All of it is told by what macOS lets everybody see
//! without asking for leave: which windows there are, how big and in which order, and how long ago the last input was. No titles,
//! no keys, no look into other programs.
use crate::desk;
use crate::scene::{Doubt, Scene};
use crate::screens::{Rect, Screen};
use objc2::rc::Retained;
use objc2::runtime::NSObjectProtocol;
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::*;
use objc2_core_foundation::{CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::*;
use objc2_foundation::NSProcessInfo;
use std::cell::Cell;
use std::ffi::c_void;

/// A window as anybody can see it from outside.
struct Window {
    id: isize,
    program: i32,
    layer: i32,
    at: Rect,
}

type Book = CFDictionary<CFString, CFType>;

fn number(d: &Book, key: &CFString) -> Option<f64> {
    d.get(key)?.downcast_ref::<CFNumber>()?.as_f64()
}

/// All that are to be seen, from top to bottom.
fn windows() -> Vec<Window> {
    let how = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(all) = CGWindowListCopyWindowInfo(how, 0) else { return Vec::new() };
    // SAFETY: that is what is promised to be in it.
    let all = unsafe { CFRetained::cast_unchecked::<objc2_core_foundation::CFArray<Book>>(all) };
    all.iter()
        .filter_map(|d| unsafe {
            let at = d.get(kCGWindowBounds)?;
            let mut r = CGRect::default();
            if !CGRectMakeWithDictionaryRepresentation(at.downcast_ref::<CFDictionary>(), &mut r) {
                return None;
            }
            // Nobody sees the ones that are all glass.
            if number(&d, kCGWindowAlpha).is_some_and(|a| a < 0.05) {
                return None;
            }
            Some(Window {
                id: number(&d, kCGWindowNumber)? as isize,
                program: number(&d, kCGWindowOwnerPID)? as i32,
                layer: number(&d, kCGWindowLayer)? as i32,
                at: desk::rect_below(r),
            })
        })
        .collect()
}

/// The computer is locked, or somebody else sits at it with a login of their own.
fn locked() -> bool {
    let Some(d) = CGSessionCopyCurrentDictionary() else { return false };
    let d = unsafe { CFRetained::cast_unchecked::<Book>(d) };
    let is = |key: &str| d.get(&CFString::from_str(key)).and_then(|v| v.downcast_ref::<CFBoolean>().map(CFBoolean::as_bool));
    is("CGSSessionScreenIsLocked") == Some(true) || is("kCGSSessionOnConsoleKey") == Some(false)
}

/// The menu bar.
const BAR: i32 = 24;

/// The films, games and talks that fill a screen: on each the uppermost window that takes up half of it counts. `told`: macOS says that
/// the program in front (`front`) has the screen for itself.
fn shows(all: &[Window], screens: &[Screen], front: i32, told: bool) -> Vec<(isize, i32, Rect)> {
    let own = std::process::id() as i32;
    screens
        .iter()
        .filter_map(|s| {
            let w = all.iter().find(|w| w.program != own && (w.layer == 0 || told && w.program == front && w.layer != BAR) && w.at.is_half_of(&s.full))?;
            // Beside the camera of a laptop there is a strip that films leave out. A window that is only as large as can be leaves
            // out as much, for the menu bar.
            let bar = all.iter().any(|w| w.layer == BAR && w.at.meets(&s.full) && w.at.t <= s.full.t + 2 && w.at.w() * 2 >= s.full.w());
            let slack = 2 * desk::fine();
            let fills = w.at.covers(&s.full, slack) || (!bar || told && w.program == front) && w.at.covers(&s.clear, slack);
            fills.then_some((w.id, w.program, s.full))
        })
        .collect()
}

/// Looks around, and remembers which windows matter.
#[derive(Default)]
pub struct Eyes {
    /// The window with the film, the game or the talk; and the one in spite of which people have called the duck out.
    full: isize,
    pardoned: isize,
    doubt: Doubt,
    /// No moment to walk about or to speak up, even when it has been called.
    pub hush: bool,
}

impl Eyes {
    /// `duck`: its place on the desktop.
    pub fn look(&mut self, mtm: MainThreadMarker, t: f64, duck: &Rect, screens: &[Screen]) -> Scene {
        if locked() {
            self.hush = true;
            return Scene::Locked;
        }
        let how = NSApplication::sharedApplication(mtm).currentSystemPresentationOptions();
        let told = how.intersects(NSApplicationPresentationOptions::FullScreen | NSApplicationPresentationOptions::HideMenuBar);
        let front = front().map_or(0, |a| a.processIdentifier());
        let shows = shows(&windows(), screens, front, told);
        // One on another screen is a reason to be quiet.
        let one = shows.iter().find(|w| w.2.meets(duck)).or(shows.first());
        let full = one.filter(|w| self.doubt.believes(t, w.0, w.1 == front));
        self.full = full.map_or(0, |w| w.0);
        self.hush = full.is_some();
        if self.full == 0 {
            self.pardoned = 0;
        }
        match full {
            Some(w) if w.0 != self.pardoned => Scene::Full { at: w.2, sure: told && w.1 == front },
            _ => Scene::Free,
        }
    }
    /// People want to see it although something covers the screen.
    pub fn pardon(&mut self) {
        self.pardoned = self.full;
    }
}

/// The program people work in.
pub fn front() -> Option<Retained<NSRunningApplication>> {
    NSWorkspace::sharedWorkspace().frontmostApplication()
}

/// Seconds since anybody last touched mouse or keyboard. (~0: whatever it was.)
pub fn quiet() -> f32 {
    let s = CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType(u32::MAX));
    if s.is_finite() { s.max(0.0) as f32 } else { 0.0 }
}

/// A number that is another one after every input. `t`: now. (macOS only tells how long ago it was: that is never quite the same.)
pub fn last_input(t: f64) -> u32 {
    thread_local!(static LAST: Cell<f64> = const { Cell::new(0.0) });
    let at = t - quiet() as f64;
    if (at - LAST.get()).abs() > 0.012 {
        LAST.set(at);
    }
    ((LAST.get() + 1e6) * 1000.0) as u64 as u32
}

#[link(name = "IOKit", kind = "framework")]
extern "C" {
    fn IOPSCopyPowerSourcesInfo() -> *mut CFType;
    fn IOPSGetProvidingPowerSourceType(info: *const CFType) -> *const CFString;
}

/// On a battery, or people have switched energy saving on.
pub fn saving() -> bool {
    let p = NSProcessInfo::processInfo();
    // (Known since macOS 12.)
    if p.respondsToSelector(sel!(isLowPowerModeEnabled)) && p.isLowPowerModeEnabled() {
        return true;
    }
    unsafe {
        let Some(info) = std::ptr::NonNull::new(IOPSCopyPowerSourcesInfo()) else { return false };
        let info: CFRetained<CFType> = CFRetained::from_raw(info);
        let kind = IOPSGetProvidingPowerSourceType(&*info as *const CFType);
        kind.as_ref().is_some_and(|k| k.to_string() == "Battery Power")
    }
}

/// Only the program in front may change the pointer, and we never are that. There is a word for those that lie above all others; where macOS does not know it any more, the pointer over the duck is an arrow, and nothing else is wrong.
pub fn may_point() {
    use crate::layer::{dlsym, DEFAULT};
    type Me = unsafe extern "C" fn() -> i32;
    type Set = unsafe extern "C" fn(i32, i32, *const c_void, *const c_void) -> i32;
    unsafe {
        let (me, set) = (dlsym(DEFAULT, c"CGSMainConnectionID".as_ptr()), dlsym(DEFAULT, c"CGSSetConnectionProperty".as_ptr()));
        if me.is_null() || set.is_null() {
            return;
        }
        let (me, set): (Me, Set) = (std::mem::transmute(me), std::mem::transmute(set));
        let (key, yes) = (CFString::from_str("SetsCursorInBackground"), CFBoolean::new(true));
        set(me(), me(), &*key as *const CFString as _, yes as *const CFBoolean as _);
    }
}
