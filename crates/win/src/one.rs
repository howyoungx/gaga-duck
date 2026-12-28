//! There is only one GAGA. Started again, the program calls the one that is there.
use std::time::Duration;

/// A number that is greater in every later version, out of "1.2.3".
pub const fn number(version: &str) -> isize {
    let (b, mut i, mut all, mut part) = (version.as_bytes(), 0, 0, 0);
    while i < b.len() {
        if b[i] == b'.' {
            (all, part) = (all * 1000 + part, 0);
        } else if b[i].is_ascii_digit() {
            part = part * 10 + (b[i] - b'0') as isize;
        } else {
            break;
        }
        i += 1;
    }
    all * 1000 + part
}

/// What the one that is running does when it is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(isize)]
pub enum Answer {
    Here = 1,
    /// It goes: that was the wish, or the caller is a newer version and takes its place.
    Leaving = 2,
}

pub fn answer(quit: bool, caller: isize, me: isize) -> Answer {
    if quit || caller > me { Answer::Leaving } else { Answer::Here }
}

/// So long a second start waits for the first. Many people double-click more than once, and on a busy computer it may
/// take seconds until the first one answers: nobody is to be told then that something is wrong.
const PATIENCE: Duration = Duration::from_secs(8);

/// What a second start can find out about the first.
pub trait First {
    /// It has ended. If not: waits a moment.
    fn is_gone(&mut self) -> bool;
    /// Calls it. None: it has no window yet, or no word came for so long.
    fn call(&mut self, wait: Duration) -> Option<Answer>;
    /// Its window is there, and Windows as well thinks that nobody is at home.
    fn hangs(&mut self) -> bool;
    /// How long we have been waiting here.
    fn waited(&self) -> Duration;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Word(Answer),
    /// It has ended meanwhile.
    Free,
    /// People have to be asked what to do with it.
    Stuck,
    /// No word, but nothing that could be called stuck: it may still be starting.
    Quiet,
}

pub fn wait(first: &mut impl First) -> Reply {
    loop {
        if let Some(a) = first.call(PATIENCE.saturating_sub(first.waited())) {
            return Reply::Word(a);
        }
        if first.is_gone() {
            return Reply::Free;
        }
        if first.waited() >= PATIENCE {
            return if first.hangs() { Reply::Stuck } else { Reply::Quiet };
        }
    }
}

/// Clicked again within so many seconds after it has come or waved, people were only impatient.
const EAGER: f64 = 2.0;
/// Clicked again so soon after it has waved, they still look for it.
const LOST: f64 = 12.0;

/// What the duck does when the program is started once more.
#[derive(Debug, PartialEq, Eq)]
pub enum Called {
    Nothing,
    /// It is there to be seen: it waves, and says so.
    Waves,
    /// It goes where nobody can miss it.
    Comes,
}

/// All times are in seconds. `clicked`: when that start began (None: it does not say). `came`, `waved`: when the duck did
/// so last. `seen`: it can be seen where it is.
pub fn called(clicked: Option<f64>, came: f64, waved: f64, seen: bool) -> Called {
    let Some(t) = clicked.filter(|_| seen) else { return Called::Comes };
    match t - came.max(waved) {
        d if d < EAGER => Called::Nothing,
        d if d < LOST && waved > came => Called::Comes,
        _ => Called::Waves,
    }
}

#[cfg(windows)]
pub use calls::*;

#[cfg(windows)]
mod calls {
    use super::*;
    use crate::{measure, wide};
    use std::ptr::{null, null_mut};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::System::SystemInformation::GetTickCount64;
    use windows_sys::Win32::System::Threading::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// The class of the window that answers.
    pub const CLASS: &str = "GAGA.duck";
    /// Is sent to it: `wp` is SHOW or QUIT, `lp` the version of the caller. Its answer is an `Answer`. (Above its lowest
    /// byte `wp` says when the caller was started, see `show`.)
    pub const CALL: u32 = WM_APP + 2;
    pub const SHOW: WPARAM = 1;
    pub const QUIT: WPARAM = 2;
    pub const VERSION: isize = number(env!("CARGO_PKG_VERSION"));

    /// These are known within one login only: everybody at this computer may have a duck of their own.
    const MUTEX: &str = "GAGA.duck.one";
    const ASKS: &str = "GAGA.duck.asks";
    const END: &str = "GAGA.Quit";

    /// True: go ahead, there is no other. False: somebody is there and knows, or there is nothing to do.
    pub fn claim() -> bool {
        let quit = std::env::args().any(|a| a == "--quit");
        // To be measured, it has to be a new one.
        let instead = quit || measure::wanted(std::env::args()).is_some();
        // Belongs to the process until it ends, whichever way it does. (`--show` needs no word here: calling the duck
        // is what a second start does, and without one there is nothing to call.)
        let mut mine = Place::new(MUTEX);
        if mine.own(0) {
            return !quit;
        }
        let mut there = Other { place: &mut mine, what: if instead { QUIT } else { show() }, window: null_mut(), since: Instant::now() };
        match wait(&mut there) {
            Reply::Free => return !quit,
            Reply::Word(Answer::Here) => return false,
            // (Longer than it ever takes, with the slowest disk.)
            Reply::Word(Answer::Leaving) if mine.own(7000) => return !quit,
            Reply::Quiet if !quit => return false,
            Reply::Word(Answer::Leaving) | Reply::Stuck | Reply::Quiet => {}
        }
        // After many clicks many of us have waited here. One question will do.
        let mut asks = Place::new(ASKS);
        if !quit && !asks.own(0) {
            return false;
        }
        let free = wake(&mut mine, quit);
        // One that goes on lives long, and may be stuck itself one day.
        unsafe { ReleaseMutex(asks.handle) };
        free && !quit
    }

    /// Ends the one that is stuck, if people want that. True: its place is free.
    fn wake(mine: &mut Place, quit: bool) -> bool {
        if !quit && !ask("GAGA 好像卡住了，要重新叫醒它吗？", MB_YESNO | MB_ICONQUESTION) {
            return false;
        }
        unsafe {
            let e = OpenEventW(EVENT_MODIFY_STATE, 0, wide(END).as_ptr());
            if !e.is_null() {
                SetEvent(e);
                // It lives as long as somebody holds it, and we shall wait for one of that name ourselves.
                CloseHandle(e);
            }
        }
        let free = mine.own(3000);
        if !free && !quit {
            ask("叫不醒它。请按 Ctrl + Shift + Esc，在列表里找到 GAGA，点「结束任务」，再双击一次。", MB_OK | MB_ICONINFORMATION);
        }
        free
    }

    /// Asks the duck to show itself, and says when we were started: a busy computer may have needed long to get here.
    /// That is told by the clock that all programs have in common, in milliseconds.
    fn show() -> WPARAM {
        let clicked = unsafe { GetTickCount64() }.saturating_sub((measure::age() * 1000.0) as u64);
        SHOW | (clicked as usize) << 8
    }
    /// So many seconds ago the start began that has called with this `wp`. None: it does not say.
    pub fn ago(wp: WPARAM) -> Option<f64> {
        let clicked = (wp >> 8) as u64;
        (clicked > 0).then(|| unsafe { GetTickCount64() }.saturating_sub(clicked) as f64 / 1000.0)
    }

    /// What only one can have.
    struct Place {
        name: &'static str,
        handle: HANDLE,
    }

    impl Place {
        fn new(name: &'static str) -> Self {
            Place { name, handle: null_mut() }
        }
        /// Waits for it so long.
        fn own(&mut self, ms: u32) -> bool {
            let since = Instant::now();
            let left = || ms.saturating_sub(since.elapsed().as_millis() as u32);
            loop {
                if self.handle.is_null() {
                    self.handle = unsafe { CreateMutexW(null(), 0, wide(self.name).as_ptr()) };
                }
                if !self.handle.is_null() {
                    return matches!(unsafe { WaitForSingleObject(self.handle, left()) }, WAIT_OBJECT_0 | WAIT_ABANDONED);
                }
                // The one that has it runs as administrator: others may not even wait for its end. So we ask now and then.
                if left() == 0 {
                    return false;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }

    /// The one that is there, seen from a second start.
    struct Other<'a> {
        place: &'a mut Place,
        what: WPARAM,
        window: HWND,
        since: Instant,
    }

    impl First for Other<'_> {
        fn is_gone(&mut self) -> bool {
            self.place.own(0) || {
                std::thread::sleep(Duration::from_millis(30));
                false
            }
        }
        fn call(&mut self, wait: Duration) -> Option<Answer> {
            self.window = unsafe { FindWindowW(wide(CLASS).as_ptr(), null()) };
            if self.window.is_null() {
                return None;
            }
            let mut word = 0;
            // Without SMTO_ABORTIFHUNG: Windows calls one that is busy with starting a stuck one after five seconds.
            let ms = wait.as_millis().max(100) as u32;
            let ok = unsafe { SendMessageTimeoutW(self.window, CALL, self.what, VERSION, SMTO_ERRORONEXIT, ms, &mut word) };
            match word {
                1 if ok != 0 => Some(Answer::Here),
                2 if ok != 0 => Some(Answer::Leaving),
                _ => None,
            }
        }
        fn hangs(&mut self) -> bool {
            unsafe { IsHungAppWindow(self.window) != 0 }
        }
        fn waited(&self) -> Duration {
            self.since.elapsed()
        }
    }

    fn ask(text: &str, how: MESSAGEBOX_STYLE) -> bool {
        unsafe { MessageBoxW(null_mut(), wide(text).as_ptr(), wide("GAGA").as_ptr(), how | MB_SETFOREGROUND | MB_TOPMOST) == IDYES }
    }

    /// Ends this process here and now. Everything worth keeping is on the disk already, and nothing that hangs (a sound
    /// card, a network drive) can hold it back.
    pub fn end(code: u32) -> ! {
        unsafe { TerminateProcess(GetCurrentProcess(), code) };
        std::process::exit(code as i32)
    }

    /// If we get stuck one day: a thread that waits for nothing but the word of a second start, and ends us then.
    /// So nobody has to reach into another process for that.
    pub fn listen(last_words: impl FnOnce() + Send + 'static) {
        let _ = std::thread::Builder::new().stack_size(64 * 1024).spawn(move || unsafe {
            let e = CreateEventW(null(), 0, 0, wide(END).as_ptr());
            if !e.is_null() && WaitForSingleObject(e, INFINITE) == WAIT_OBJECT_0 {
                // The taskbar may be stuck as well.
                let _ = std::thread::Builder::new().spawn(last_words);
                std::thread::sleep(Duration::from_millis(300));
                end(0);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_versions_have_greater_numbers() {
        let all = ["0.9.9", "1.0.0", "1.0.1", "1.0.12", "1.2.0", "1.10.0", "2.0.0", "11.0.3"].map(number);
        assert!(all.windows(2).all(|w| w[0] < w[1]), "{all:?}");
        assert_eq!(number("1.2.3-beta4"), number("1.2.3"));
    }

    #[test]
    fn a_newer_one_takes_the_place_of_an_older_one() {
        assert_eq!(answer(false, 5, 5), Answer::Here);
        assert_eq!(answer(false, 4, 5), Answer::Here);
        assert_eq!(answer(false, 6, 5), Answer::Leaving);
        assert_eq!(answer(true, 5, 5), Answer::Leaving);
    }
    /// One that does what it does at certain seconds.
    struct Plan {
        t: f64,
        window: f64,
        hears: f64,
        ends: f64,
        hung: bool,
    }

    impl First for Plan {
        fn is_gone(&mut self) -> bool {
            self.t += 0.03;
            self.t >= self.ends
        }
        fn call(&mut self, wait: Duration) -> Option<Answer> {
            if self.t < self.window {
                return None;
            }
            let end = (self.t + wait.as_secs_f64()).min(self.ends);
            let answers = self.hears < end;
            self.t = if answers { self.t.max(self.hears) } else { end };
            answers.then_some(Answer::Here)
        }
        fn hangs(&mut self) -> bool {
            self.hung
        }
        fn waited(&self) -> Duration {
            Duration::from_secs_f64(self.t)
        }
    }

    const NEVER: f64 = f64::MAX;

    /// What a second start learns, and after how many seconds.
    fn learns(window: f64, hears: f64, ends: f64, hung: bool) -> (Reply, f64) {
        let mut p = Plan { t: 0.0, window, hears, ends, hung };
        (wait(&mut p), p.t)
    }
    #[track_caller]
    fn like((r, t): (Reply, f64), reply: Reply, after: f64) {
        assert!(r == reply && (after - 0.01..after + 0.05).contains(&t), "{r:?} after {t} s, not {reply:?} after {after} s");
    }

    #[test]
    fn nobody_is_asked_about_one_that_is_only_slow() {
        let here = || Reply::Word(Answer::Here);
        like(learns(0.0, 0.0, NEVER, false), here(), 0.0);
        // Double-clicked twice, on a computer that is busy: it has been seen to take five seconds.
        like(learns(0.0, 5.0, NEVER, true), here(), 5.0);
        like(learns(3.0, 7.9, NEVER, true), here(), 7.9);
        // The time is over, but Windows does not call it stuck, or there is no window yet: nobody can tell, so nobody asks.
        like(learns(0.0, NEVER, NEVER, false), Reply::Quiet, 8.0);
        like(learns(NEVER, NEVER, NEVER, false), Reply::Quiet, 8.0);
    }

    #[test]
    fn one_that_is_stuck_gets_eight_seconds() {
        for window in [0.0, 1.0] {
            like(learns(window, NEVER, NEVER, true), Reply::Stuck, 8.0);
        }
    }

    #[test]
    fn the_place_of_one_that_ends_is_taken() {
        for (window, ends) in [(0.0, 3.0), (NEVER, 1.0), (0.0, 0.0)] {
            like(learns(window, NEVER, ends, false), Reply::Free, ends);
        }
    }

    #[test]
    fn started_once_more_it_waves() {
        use Called::*;
        // It came at 100 s, and has not waved yet.
        let first = |t: f64| called(Some(t), 100.0, f64::MIN, true);
        // Double-clicked twice, or the second start took so long that it was begun before the duck was there.
        assert_eq!([99.0, 100.3, 101.9].map(first), [Nothing, Nothing, Nothing]);
        assert_eq!([102.1, 105.0, 9e4].map(first), [Waves, Waves, Waves]);
        // It has waved at 500 s. Impatient again; not found yet; much later.
        let then = |t: f64| called(Some(t), 100.0, 500.0, true);
        assert_eq!([500.4, 503.0, 511.0, 513.0].map(then), [Nothing, Comes, Comes, Waves]);
        // Hidden, or behind something: whenever that was.
        assert_eq!([100.3, 105.0, 501.0].map(|t| called(Some(t), 100.0, 500.0, false)), [Comes, Comes, Comes]);
        // An older version does not say when it was started.
        assert_eq!(called(None, 100.0, 500.0, true), Comes);
    }
}
