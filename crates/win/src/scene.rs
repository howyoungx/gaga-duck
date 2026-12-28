//! What is going on at the computer: a film, a game, a talk, somebody typing, nobody there.
//!
//! All of it is told by what Windows lets everybody see: which windows there are, how big and in which order, and when
//! the last input came. No hook, no keys, no titles, no look into other programs.
use crate::screens::Rect;

/// What anybody can see of a window from outside.
#[derive(Clone, Debug, Default)]
pub struct Window {
    /// Windows' number for it, and for the program it belongs to.
    pub id: isize,
    pub program: u32,
    pub ours: bool,
    /// Its window class, in lower case.
    pub class: String,
    pub style: u32,
    /// The other half of its style.
    pub ex: u32,
    /// Put to sleep, or on another virtual desktop: Windows calls it visible, and nobody can see it.
    pub cloaked: bool,
    pub at: Rect,
    /// The screen it is on.
    pub screen: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Free,
    /// Somebody cuts a picture out of the screen, perhaps of the duck: it stands still, and stays.
    Snipping,
    /// This part of the desktop belongs to a film, a game or a talk. `sure`: Windows itself says so.
    Full { at: Rect, sure: bool },
    /// Locked, or the screen saver runs: nobody can see it.
    Locked,
}

// Answers of SHQueryUserNotificationState.
const NOT_PRESENT: i32 = 1;
// 2 means busy. That is no help: it also says so when the desktop is empty.
const EXCLUSIVE: i32 = 3;
const PRESENTING: i32 = 4;

// Window styles.
const MAXIMIZED: u32 = 0x0100_0000;
const CAPTION: u32 = 0x00C0_0000;
const SIZABLE: u32 = 0x0004_0000;
// Of the other half: the mouse goes through; not in the taskbar; may be see-through, in one way or another; never
// gets the keyboard.
const THROUGH: u32 = 0x20;
const TOOL: u32 = 0x80;
const LAYERED: u32 = 0x0008_0000;
const UNPAINTED: u32 = 0x0020_0000;
const NEVER_IN_FRONT: u32 = 0x0800_0000;

/// The desktop. Moving wallpapers live in there, too.
const DESKTOP: [&str; 2] = ["progman", "workerw"];
/// Windows' own things that may lie over a screen for a moment: the taskbar, Alt+Tab and the task view, the start
/// menu, the window that lists words while Chinese is typed.
const PASSING: [&str; 5] =
    ["shell_traywnd", "shell_secondarytraywnd", "xamlexplorerhostislandwindow", "multitaskingviewframe", "windows.ui.core.corewindow"];

fn shell(class: &str) -> bool {
    DESKTOP.contains(&class) || PASSING.contains(&class)
}

/// Lies over the others without being what people look at: frames and buttons of recorders, tools that keep the
/// desktop tidy.
fn hovers(w: &Window) -> bool {
    w.ex & (THROUGH | TOOL | NEVER_IN_FRONT) != 0
}

/// What is going on, and in which window. `state`: what Windows says about notifications. `there`: all windows, from
/// top to bottom. `duck`: its place on the desktop. None: in between two windows; what was true still is.
pub fn scene(
    t: f64, state: i32, front: Option<&Window>, there: impl IntoIterator<Item = Window>, duck: &Rect, doubt: &mut Doubt,
) -> Option<(Scene, isize)> {
    let told = judge(state, front);
    if matches!(told, None | Some(Scene::Free | Scene::Full { sure: false, .. })) {
        let shows = shows(there, front.map_or(0, |f| f.id));
        // One on another screen is a reason to be quiet.
        if let Some(w) = shows.iter().find(|w| w.at.meets(duck)).or(shows.first()) {
            if doubt.believes(t, w.id, front.is_some_and(|f| f.program == w.program)) {
                return Some((Scene::Full { at: w.at, sure: false }, w.id));
            }
        }
    }
    told.map(|s| (s, if let (Scene::Full { .. }, Some(f)) = (s, front) { f.id } else { 0 }))
}

/// Told by the window in front alone.
fn judge(state: i32, front: Option<&Window>) -> Option<Scene> {
    if state == NOT_PRESENT {
        return Some(Scene::Locked);
    }
    let f = front?;
    if f.ours {
        return Some(Scene::Free);
    }
    if state == EXCLUSIVE || state == PRESENTING {
        return Some(Scene::Full { at: f.screen, sure: true });
    }
    Some(if shell(&f.class) || hovers(f) || !fills(f) {
        Scene::Free
    } else if f.class == "xamlwindow" {
        Scene::Snipping
    } else {
        Scene::Full { at: f.at, sure: false }
    })
}

fn fills(w: &Window) -> bool {
    w.at.covers(&w.screen, 2) && !only_maximized(w)
}

/// The films, games and slides that fill a screen, told by all windows from top to bottom. They need not be in front
/// (`front` is the number of the one that is): people answer a message over a film, or have their notes on another
/// screen. What counts is the first window on a screen that takes up half of it. Smaller ones may lie over it.
fn shows(windows: impl IntoIterator<Item = Window>, front: isize) -> Vec<Window> {
    let (mut decided, mut shows) = (Vec::new(), Vec::new());
    for w in windows {
        // Layered ones may be all glass, like those in which graphics cards draw into games. Nobody knows that such a
        // window is there; it counts only while people work in it.
        let glass = w.ex & LAYERED != 0 && w.id != front;
        let passes = w.ours || w.cloaked || glass || hovers(&w) || PASSING.contains(&w.class.as_str());
        if passes || decided.contains(&w.screen) || !w.at.is_half_of(&w.screen) {
            continue;
        }
        decided.push(w.screen);
        if fills(&w) && !DESKTOP.contains(&w.class.as_str()) {
            shows.push(w);
        }
    }
    shows
}

/// Nobody can see what is at this place, told by the windows above it. `desk`: all screens together.
pub fn buried(at: &Rect, desk: &Rect, above: impl IntoIterator<Item = Window>) -> bool {
    // Around most windows runs an edge of 7 pixels that belongs to them and cannot be seen. The duck may show there,
    // but not where the screens end as well.
    let covers = |w: &Rect| {
        (w.l + 8 <= at.l || w.l <= desk.l)
            && (w.t + 8 <= at.t || w.t <= desk.t)
            && (w.r - 8 >= at.r || w.r >= desk.r)
            && (w.b - 8 >= at.b || w.b >= desk.b)
    };
    above.into_iter().any(|w| !w.ours && !w.cloaked && w.ex & (LAYERED | THROUGH | UNPAINTED) == 0 && covers(&w.at))
}

/// Some program may lay a window over a whole screen that we take for a film, and that is none. To hide from it for
/// ever would be worse than to stand in front of a film.
#[derive(Debug, Default)]
pub struct Doubt {
    who: isize,
    since: f64,
    known: bool,
}

impl Doubt {
    /// `who` fills the screen. `known`: people work in that program just now, and be it in another window of it. If
    /// they never do, it is believed for ten minutes.
    pub fn believes(&mut self, t: f64, who: isize, known: bool) -> bool {
        if who != self.who {
            *self = Doubt { who, since: t, known: false };
        }
        self.known |= known;
        self.known || t - self.since < 600.0
    }
}

/// On a screen without a taskbar an ordinary maximized window covers everything, too. Programs that go full screen
/// take their frame off.
fn only_maximized(f: &Window) -> bool {
    let framed = f.style & CAPTION == CAPTION || f.style & SIZABLE != 0;
    // Those from the store keep it; but when only maximized they hang over the edges.
    f.style & MAXIMIZED != 0 && framed && !(f.class == "applicationframewindow" && f.at == f.screen)
}

/// Decides when to go out of the way, and when it is safe to come back. Times are seconds of any clock.
#[derive(Debug, Default)]
pub struct Watch {
    covered: Option<f64>,
    clear: Option<f64>,
    went: f64,
    pub away: bool,
}

impl Watch {
    /// `covered`: somebody else has the place it stands on. `sure`: no need to wait whether that lasts.
    pub fn step(&mut self, t: f64, covered: bool, sure: bool) -> bool {
        if covered {
            self.clear = None;
            let since = *self.covered.get_or_insert(t);
            // Windows that are only being switched cover the screen for a blink.
            if !self.away && (sure || t - since >= 0.4) {
                (self.away, self.went) = (true, t);
            }
        } else {
            self.covered = None;
            if self.away {
                let since = *self.clear.get_or_insert(t);
                // After a film people look for their things first.
                let wait = if since - self.went < 15.0 { 0.5 } else { 3.0 };
                self.away = t - since < wait;
            }
        }
        self.away
    }
    /// Things have changed, and it is not decided yet: look again soon.
    pub fn undecided(&self) -> bool {
        if self.away { self.clear.is_some() } else { self.covered.is_some() }
    }
}

/// Whether the display is off. Windows tells that, but were its word that it is on again ever missed, nothing people do
/// could bring the duck back. So there is a second way to find out.
#[derive(Debug, Default)]
pub struct Display {
    pub off: bool,
    since: f64,
}

impl Display {
    pub fn told(&mut self, t: f64, on: bool) {
        (self.off, self.since) = (!on, t);
    }
    /// `quiet`: seconds since the last input. Whatever people do switches the display on. (Only not at once: the key that
    /// has switched it off comes up a moment later.)
    pub fn step(&mut self, t: f64, quiet: f32) {
        self.off &= t - quiet as f64 <= self.since + 2.0;
    }
}

/// Whether somebody types, told by two numbers only: when the last input came, and where the pointer is.
#[derive(Debug, Default)]
pub struct Hands {
    input: u32,
    pointer: (i32, i32),
    key: Option<f64>,
    typed: Option<f64>,
}

impl Hands {
    pub fn typing(&mut self, t: f64, input: u32, pointer: (i32, i32)) -> bool {
        if input != self.input && pointer == self.pointer {
            // One alone may have been a click.
            if self.key.replace(t).is_some_and(|k| t - k < 2.0) {
                self.typed = Some(t);
            }
        }
        (self.input, self.pointer) = (input, pointer);
        self.typed.is_some_and(|k| t - k < 5.0)
    }
    /// This input was for the duck: a click on it, a choice in its menu, a key while it skips. Whoever does that is not
    /// typing into something else, and has stopped if they were.
    pub fn clicked(&mut self, input: u32) {
        if input != self.input {
            (self.key, self.typed) = (None, None);
        }
        self.input = input;
    }
}

/// Pictures a second. The duck knows how many are worth drawing (`wanted`). When power is to be saved, fewer have to do,
/// and a slow computer (`cost`: seconds that one takes) works on them half of its time at most. But fingers get all
/// there is.
pub fn rate(wanted: f32, save: bool, in_hand: bool, cost: f32) -> f32 {
    if in_hand {
        return wanted;
    }
    let saving = match wanted {
        _ if !save => wanted,
        w if w > 25.0 => w.min(30.0),
        w => (w * 0.6).max(8.0).min(w),
    };
    saving.min((0.5 / cost.max(1e-4)).max(12.0))
}

#[cfg(windows)]
pub use look::*;

#[cfg(windows)]
mod look {
    use super::*;
    use crate::screens::outline;
    use std::mem::{size_of, zeroed};
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::Power::*;
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// Looks around, and remembers which windows matter.
    pub struct Eyes {
        now: Scene,
        /// The window with the film, the game or the talk.
        full: isize,
        /// People called the duck out in spite of this one.
        pardoned: isize,
        doubt: Doubt,
        /// Where people were working last: the keyboard goes back there after a menu.
        pub desk: HWND,
        snipping: Option<f64>,
        /// No moment to walk about or to speak up, even when it has been called.
        pub hush: bool,
    }

    impl Default for Eyes {
        fn default() -> Self {
            Eyes { now: Scene::Free, full: 0, pardoned: 0, doubt: Doubt::default(), desk: null_mut(), snipping: None, hush: false }
        }
    }

    unsafe fn describe(h: HWND) -> Option<Window> {
        let (mut r, mut i): (RECT, MONITORINFO) = (zeroed(), zeroed());
        i.cbSize = size_of::<MONITORINFO>() as u32;
        if h.is_null() || GetWindowRect(h, &mut r) == 0 || GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut i) == 0 {
            return None;
        }
        let mut name = [0u16; 64];
        let n = GetClassNameW(h, name.as_mut_ptr(), name.len() as i32).max(0) as usize;
        let (mut program, mut cloaked) = (0, 0u32);
        GetWindowThreadProcessId(h, &mut program);
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as _, size_of::<u32>() as u32);
        Some(Window {
            id: h as isize,
            program,
            ours: program == GetCurrentProcessId(),
            class: String::from_utf16_lossy(&name[..n]).to_lowercase(),
            style: GetWindowLongW(h, GWL_STYLE) as u32,
            ex: GetWindowLongW(h, GWL_EXSTYLE) as u32,
            cloaked: cloaked != 0,
            at: r.into(),
            screen: i.rcMonitor.into(),
        })
    }

    /// The windows from `h` on, upwards or downwards, as far as they are to be seen.
    unsafe fn windows(mut h: HWND, way: GET_WINDOW_CMD) -> impl Iterator<Item = Window> {
        // They may change places while we go from one to the next: so there has to be an end to it.
        std::iter::from_fn(move || {
            let now = h;
            (!now.is_null()).then(|| {
                h = GetWindow(now, way);
                now
            })
        })
        .take(2000)
        .filter(|h| IsWindowVisible(*h) != 0 && IsIconic(*h) == 0)
        .filter_map(|h| describe(h))
    }

    /// Other windows lie over all of this place, where ours is.
    pub fn is_buried(ours: HWND, at: &Rect) -> bool {
        let ([_, x, y, w, h], _) = outline();
        unsafe { buried(at, &Rect::new(x, y, x + w, y + h), windows(GetWindow(ours, GW_HWNDPREV), GW_HWNDPREV)) }
    }

    impl Eyes {
        /// `duck`: its place on the desktop.
        pub fn look(&mut self, t: f64, duck: &Rect) -> Scene {
            unsafe {
                let mut state = 0;
                SHQueryUserNotificationState(&mut state);
                let front = describe(GetForegroundWindow());
                if let Some(f) = front.as_ref().filter(|f| !f.ours && !shell(&f.class)) {
                    self.desk = f.id as HWND;
                }
                let there = windows(GetTopWindow(null_mut()), GW_HWNDNEXT);
                let mut now;
                (now, self.full) = scene(t, state, front.as_ref(), there, duck, &mut self.doubt).unwrap_or((self.now, self.full));
                // Windows 11 cuts out pictures with a window that looks like any other that covers all: not for ever.
                if now == Scene::Snipping {
                    if t - *self.snipping.get_or_insert(t) > 60.0 {
                        now = Scene::Full { at: front.map_or(Rect::default(), |f| f.screen), sure: false };
                    }
                } else {
                    self.snipping = None;
                }
                self.hush = now != Scene::Free;
                if self.full == 0 {
                    self.pardoned = 0;
                } else if self.full == self.pardoned {
                    now = Scene::Free;
                }
                self.now = now;
                now
            }
        }
        /// People want to see it although something covers the screen.
        pub fn pardon(&mut self) {
            self.pardoned = self.full;
        }
    }

    /// The time of the last input, as Windows counts it (milliseconds, starts again every 49 days).
    pub fn last_input() -> u32 {
        let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe { GetLastInputInfo(&mut i) };
        i.dwTime
    }
    /// Seconds since then.
    pub fn quiet(input: u32) -> f32 {
        let ms = unsafe { GetTickCount() }.wrapping_sub(input) as i32;
        ms.max(0) as f32 / 1000.0
    }

    pub fn on_battery() -> bool {
        unsafe {
            let mut p: SYSTEM_POWER_STATUS = zeroed();
            // The second one: people have switched energy saving on.
            GetSystemPowerStatus(&mut p) != 0 && (p.ACLineStatus == 0 || p.SystemStatusFlag == 1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0, 0, 1920, 1080);
    const DUCK: Rect = Rect::new(1400, 800, 1600, 1040);
    const FREE: Option<Scene> = Some(Scene::Free);

    fn front(class: &str, style: u32, at: Rect) -> Window {
        Window { class: class.into(), style, at, screen: SCREEN, ..Window::default() }
    }
    fn full(at: Rect, sure: bool) -> Option<Scene> {
        Some(Scene::Full { at, sure })
    }

    #[test]
    fn a_display_is_on_when_people_do_something() {
        let mut d = Display::default();
        assert!(!d.off);
        d.told(100.0, false);
        // Nobody is there. The key comes up that has switched it off.
        for (t, quiet) in [(100.1, 30.0), (101.0, 0.0), (102.5, 1.5), (900.0, 799.0)] {
            d.step(t, quiet);
            assert!(d.off, "at {t}");
        }
        // Somebody is back, and Windows says nothing about it.
        d.step(901.0, 0.5);
        assert!(!d.off);
        // It does say so.
        d.told(950.0, false);
        d.told(951.0, true);
        d.step(951.0, 60.0);
        assert!(!d.off);
    }

    #[test]
    fn what_covers_the_screen_and_what_only_seems_to() {
        let popup = 0x9400_0000;
        let max = 0x15CF_0000;
        let hanging = Rect::new(-8, -8, 1928, 1088);
        for (f, want) in [
            (front("chrome_widgetwin_1", popup, SCREEN), full(SCREEN, false)),
            // One pixel short is as good as all.
            (front("game", popup, Rect::new(0, 0, 1920, 1079)), full(Rect::new(0, 0, 1920, 1079), false)),
            (front("notepad", 0x14CF_0000, Rect::new(100, 100, 900, 700)), FREE),
            // Maximized beside a taskbar, and on a screen without one.
            (front("notepad", max, Rect::new(-8, -8, 1928, 1048)), FREE),
            (front("notepad", max, hanging), FREE),
            // A frame of its own making, but one that can be pulled; then the same in full screen.
            (front("chrome_widgetwin_1", 0x9507_0000, SCREEN), FREE),
            (front("chrome_widgetwin_1", 0x9500_0000, SCREEN), full(SCREEN, false)),
            (front("applicationframewindow", max, hanging), FREE),
            (front("applicationframewindow", max, SCREEN), full(SCREEN, false)),
            (front("workerw", popup, SCREEN), FREE),
            (front("xamlexplorerhostislandwindow", popup, SCREEN), FREE),
            (front("multitaskingviewframe", popup, SCREEN), FREE),
            (front("windows.ui.core.corewindow", popup, SCREEN), FREE),
            (front("xamlwindow", popup, SCREEN), Some(Scene::Snipping)),
        ] {
            assert_eq!(judge(5, Some(&f)), want, "{f:?}");
        }
        assert_eq!(judge(5, Some(&Window { ours: true, ..front("gaga.duck", popup, SCREEN) })), FREE);
    }

    #[test]
    fn windows_own_word_counts_first() {
        let small = front("notepad", 0, Rect::new(0, 0, 9, 9));
        assert_eq!(judge(1, Some(&small)), Some(Scene::Locked));
        assert_eq!(judge(1, None), Some(Scene::Locked));
        assert_eq!(judge(3, Some(&small)), full(SCREEN, true));
        assert_eq!(judge(4, Some(&small)), full(SCREEN, true));
        assert_eq!(judge(3, None), None);
        assert_eq!(judge(5, None), None);
    }

    #[test]
    fn scenes_from_life() {
        const POPUP: u32 = 0x9400_0000;
        const FRAMED: u32 = 0x14CF_0000;
        const MAX: u32 = 0x15CF_0000;
        const TOP: u32 = 0x8;
        let big = Rect::new(200, 100, 1700, 1000);
        let small = Rect::new(1500, 700, 1860, 1040);
        let hanging = Rect::new(-8, -8, 1928, 1048);
        // Every program has a number of its own.
        let w = |program: u32, class: &str, style: u32, ex: u32, at: Rect| Window { id: program as isize, program, ex, ..front(class, style, at) };
        let elsewhere = |v: Window| Window { screen: Rect::new(1920, 0, 3840, 1080), at: Rect::new(1920, 0, 3840, 1040), ..v };
        let editor = |at| w(1, "notepad", FRAMED, 0, at);
        let film = || w(2, "chrome_widgetwin_1", POPUP, 0, SCREEN);
        let game = || w(3, "unitywndclass", POPUP, 0, SCREEN);
        let desktop = || w(9, "progman", POPUP, TOOL, SCREEN);
        let alt_tab = || w(9, "xamlexplorerhostislandwindow", POPUP, TOP | TOOL, SCREEN);
        let glass = || w(10, "overlay", POPUP, TOP | LAYERED, SCREEN);

        // What happens; what Windows says of it; the window in front; all windows, from the top; does the duck go?
        for (what, state, front, there, goes) in [
            ("a page in full screen", 5, film(), vec![film()], true),
            ("a game that has the screen for itself", 3, game(), vec![], true),
            ("a game without a frame", 5, game(), vec![game()], true),
            ("a click on the other screen during that", 5, elsewhere(editor(big)), vec![game()], true),
            ("a message is answered over a film", 5, w(4, "wechat", FRAMED, TOP, small), vec![w(4, "wechat", FRAMED, TOP, small), film()], true),
            ("work goes on in a big window over it", 5, editor(big), vec![editor(big), film()], false),
            ("Alt+Tab over a film", 5, alt_tab(), vec![alt_tab(), film()], true),
            ("our own menu over a film", 5, Window { ours: true, ..desktop() }, vec![Window { ours: true, ..desktop() }, film()], true),
            ("slides, the notes are on the other screen", 5, elsewhere(w(5, "podiumparent", POPUP, 0, SCREEN)), vec![w(5, "screenclass", POPUP, 0, SCREEN)], true),
            ("the notes themselves", 5, w(5, "podiumparent", POPUP, 0, SCREEN), vec![w(5, "podiumparent", POPUP, 0, SCREEN)], true),
            ("a maximized window", 5, editor(big), vec![w(1, "notepad", MAX, 0, hanging)], false),
            ("the same on a screen without a taskbar", 5, editor(big), vec![w(1, "notepad", MAX, 0, Rect::new(-8, -8, 1928, 1088))], false),
            ("Alt+Tab over work", 5, alt_tab(), vec![alt_tab(), w(1, "notepad", MAX, 0, hanging)], false),
            ("a recorder with its frame and its button", 5, editor(big),
                vec![w(6, "button", POPUP, TOP | TOOL | LAYERED, small), w(6, "frame", POPUP, TOP | THROUGH | LAYERED, SCREEN), editor(big)], false),
            ("the same recorder, and only the desktop behind", 5, desktop(), vec![w(6, "frame", POPUP, TOP | THROUGH | LAYERED, SCREEN), desktop()], false),
            ("a tool that keeps the desktop tidy", 5, desktop(), vec![w(7, "tidy", POPUP, TOOL | LAYERED, SCREEN), desktop()], false),
            ("a click on that tool", 5, w(7, "tidy", POPUP, TOOL | LAYERED, SCREEN), vec![w(7, "tidy", POPUP, TOOL | LAYERED, SCREEN), desktop()], false),
            ("a wallpaper that moves", 5, desktop(), vec![w(8, "workerw", POPUP, 0, SCREEN), desktop()], false),
            ("a program from the store that sleeps", 5, desktop(), vec![Window { cloaked: true, ..w(1, "applicationframewindow", MAX, 0, SCREEN) }, desktop()], false),
            ("nothing but the desktop, and Windows calls that busy", 2, desktop(), vec![desktop()], false),
            ("the glass of a graphics card over work", 2, editor(big), vec![glass(), editor(big), desktop()], false),
            ("the same glass over a film", 5, film(), vec![glass(), film()], true),
            ("a player whose own window is layered", 5, glass(), vec![glass(), desktop()], true),
        ] {
            let got = scene(0.0, state, Some(&front), there, &DUCK, &mut Doubt::default());
            assert_eq!(matches!(got, Some((Scene::Full { at, .. }, _)) if at.meets(&DUCK)), goes, "{what}: {got:?}");
        }
    }

    #[test]
    fn a_film_on_the_other_screen_only_keeps_it_quiet() {
        let other = Rect::new(1920, 0, 3840, 1080);
        let film = Window { id: 2, program: 2, screen: other, ..front("film", 0x9400_0000, other) };
        let work = Window { id: 1, program: 1, ..front("notepad", 0x14CF_0000, Rect::new(200, 100, 1700, 1000)) };
        // Whichever lies on top, and whichever is in front.
        for (front, there) in [(&film, [film.clone(), work.clone()]), (&work, [work.clone(), film.clone()])] {
            assert_eq!(scene(0.0, 5, Some(front), there, &DUCK, &mut Doubt::default()), Some((Scene::Full { at: other, sure: false }, 2)));
        }
        assert_eq!(scene(0.0, 5, Some(&work), [work.clone()], &DUCK, &mut Doubt::default()), Some((Scene::Free, 0)));
    }

    #[test]
    fn a_strange_window_does_not_hide_it_for_ever() {
        let desktop = front("progman", 0x9400_0000, SCREEN);
        let strange = || Window { id: 7, program: 7, ..front("strange", 0x9400_0000, SCREEN) };
        let goes = |d: &mut Doubt, t: f64, front: &Window| matches!(scene(t, 5, Some(front), [strange()], &DUCK, d), Some((Scene::Full { .. }, 7)));
        let mut d = Doubt::default();
        assert!(goes(&mut d, 0.0, &desktop) && goes(&mut d, 599.0, &desktop) && !goes(&mut d, 601.0, &desktop) && !goes(&mut d, 9e4, &desktop));
        // People do work in it after all.
        assert!(goes(&mut d, 9e4, &strange()) && goes(&mut d, 9.9e4, &desktop));
        // The slides of a talk are never in front, but the notes that belong to them are.
        let notes = Window { id: 8, program: 7, ..front("notes", 0x14CF_0000, Rect::new(0, 0, 600, 400)) };
        let mut d = Doubt::default();
        assert!(goes(&mut d, 0.0, &notes) && goes(&mut d, 7200.0, &desktop));
    }

    #[test]
    fn drawing_for_nobody() {
        let duck = Rect::new(100, 100, 300, 350);
        let over = |ex: u32, at: Rect| Window { ex, ..front("task manager", 0x14CF_0000, at) };
        let wide = Rect::new(50, 50, 900, 700);
        let buried = |at: &Rect, above: &[Window]| buried(at, &SCREEN, above.to_vec());
        assert!(buried(&duck, &[over(0, wide)]));
        assert!(!buried(&duck, &[]));
        // It reaches over the duck only with the edge nobody sees; it may be see-through; it sleeps.
        assert!(!buried(&duck, &[over(0, Rect::new(95, 50, 900, 700)), over(LAYERED, wide), over(UNPAINTED, wide)]));
        assert!(!buried(&duck, &[Window { cloaked: true, ..over(0, wide) }]));
        // Its feet are at the lower edge of the screen, and its shadow falls over that. On another screen it would be seen.
        let low = Rect::new(100, 850, 300, 1084);
        assert!(buried(&low, &[over(0, SCREEN)]) && !buried(&low, &[over(0, Rect { b: 1079, ..SCREEN })]));
        assert!(!buried(&Rect::new(1800, 100, 2000, 350), &[over(0, Rect::new(0, 0, 1900, 1080))]));
    }

    #[test]
    fn a_blink_does_not_send_it_away() {
        let mut w = Watch::default();
        for i in 0..30 {
            // Alt+Tab over and over: covered for 0.2 of every 0.6 seconds.
            let t = i as f64 * 0.1;
            assert!(!w.step(t, i % 6 < 2, false));
        }
    }

    #[test]
    fn goes_within_half_a_second_and_comes_back_later_after_a_long_film() {
        for (len, wait) in [(10.0, 0.5), (4000.0, 3.0)] {
            let mut w = Watch::default();
            assert!(!w.step(0.0, true, false) && w.undecided());
            assert!(w.step(0.45, true, false) && !w.undecided());
            let end = 0.45 + len;
            assert!(w.step(end, false, false));
            assert!(w.step(end + wait - 0.1, false, false));
            assert!(!w.step(end + wait + 0.01, false, false));
        }
        assert!(Watch::default().step(0.0, true, true));
    }

    #[test]
    fn a_gap_in_the_film_is_not_its_end() {
        let mut w = Watch::default();
        w.step(0.0, true, true);
        w.step(100.0, false, false);
        assert!(w.step(102.0, true, false));
        assert!(w.step(102.5, false, false) && w.step(105.0, false, false) && !w.step(105.6, false, false));
    }

    #[test]
    fn keys_are_not_mouse_and_not_a_click() {
        let mut h = Hands::default();
        assert!(!h.typing(0.0, 1, (5, 5)));
        // The mouse moves, then one click without moving.
        assert!(!h.typing(0.1, 2, (6, 5)));
        assert!(!h.typing(3.0, 3, (6, 5)));
        assert!(!h.typing(3.5, 3, (6, 5)));
        // Keys.
        assert!(!h.typing(9.0, 4, (6, 5)));
        assert!(h.typing(9.2, 5, (6, 5)));
        assert!(h.typing(14.0, 5, (6, 5)));
        assert!(!h.typing(14.3, 5, (6, 5)));
        // Pinched twice.
        h.clicked(6);
        assert!(!h.typing(14.4, 6, (6, 5)));
        h.clicked(7);
        assert!(!h.typing(14.6, 7, (6, 5)));
    }

    #[test]
    fn what_goes_into_its_own_menu_is_not_typed() {
        let mut h = Hands::default();
        let mut t = 0.0;
        let mut beat = |h: &mut Hands, input: u32, at: (i32, i32), menu: bool| {
            t += 0.1;
            if menu {
                h.clicked(input);
            }
            h.typing(t, input, at)
        };
        assert!(!beat(&mut h, 1, (5, 5), false));
        // The right button goes down on the duck and up again. That opens the menu, and there people walk through it
        // with the arrow keys, open the smaller menu and click.
        assert!(!beat(&mut h, 2, (5, 5), false));
        for input in 3..12 {
            assert!(!beat(&mut h, input, (5, 5), true), "input {input}");
        }
        // The menu is closed by a click no beat has seen.
        h.clicked(12);
        assert!(!beat(&mut h, 12, (5, 5), false));
        // One key afterwards may be anything. Two are typing.
        assert!(!beat(&mut h, 13, (5, 5), false));
        assert!(beat(&mut h, 14, (5, 5), false));
        // Who then turns to the duck has stopped typing. While nothing new comes in, nothing changes.
        assert!(beat(&mut h, 14, (5, 5), true));
        assert!(!beat(&mut h, 15, (5, 5), true));
    }

    #[test]
    fn saving_power_slows_it_down_but_not_under_fingers() {
        let quick = 0.001;
        for (wanted, saving) in [(60.0, 30.0), (30.0, 30.0), (26.0, 26.0), (15.0, 9.0), (10.0, 8.0), (4.0, 4.0)] {
            assert_eq!(rate(wanted, false, false, quick), wanted);
            assert_eq!(rate(wanted, true, false, quick), saving);
            assert_eq!(rate(wanted, true, true, quick), wanted);
        }
    }

    #[test]
    fn a_slow_computer_is_not_worn_out() {
        assert_eq!(rate(60.0, false, false, 0.020), 25.0);
        assert_eq!(rate(60.0, false, true, 0.020), 60.0);
        assert_eq!(rate(20.0, false, false, 0.020), 20.0);
        // However slow: still a picture that moves.
        assert_eq!(rate(60.0, false, false, 1.0), 12.0);
        assert_eq!(rate(8.0, false, false, 1.0), 8.0);
    }
}
