//! `GAGA.exe --measure 60`: what it costs a computer to have the duck standing there, in numbers. It takes the place of
//! the GAGA that runs, lets itself be for so many seconds, writes down the result, and goes on as usual. The result
//! goes to the window with the command, and into the folder with everything it remembers.
use std::fmt::{Display, Formatter, Result};

/// Seconds at the beginning that do not count: it is still busy with starting, and says hello.
const SETTLE: f64 = 10.0;

/// How long to measure, if that was asked for.
pub fn wanted(mut args: impl Iterator<Item = String>) -> Option<f64> {
    args.find(|a| a == "--measure")?;
    Some(args.next().and_then(|n| n.parse().ok()).filter(|n: &f64| n.is_finite()).unwrap_or(60.0).clamp(1.0, 3600.0))
}

/// What a program has used so far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Used {
    /// Seconds of processor time.
    pub cpu: f64,
    /// Bytes that belong to it alone: now, and at most.
    pub own: u64,
    pub most: u64,
}

#[derive(Debug, Default, PartialEq)]
pub struct Meter {
    from: f64,
    until: f64,
    /// Seconds from the start of the program until there was something to be seen of it.
    came: Option<f64>,
    start: Option<Used>,
    beats: u32,
    drawn: u32,
    /// Pictures that were handed to Windows, because they were different.
    sent: u32,
    /// Seconds spent on drawing and on handing over; the longest picture.
    draw: f64,
    hand: f64,
    worst: f64,
    /// Sounds that were heard, seconds from the wish for them to the card, and the longest.
    sounds: u32,
    lag: f32,
    late: f32,
}

impl Meter {
    pub fn new(now: f64, secs: f64) -> Self {
        Meter { from: now + SETTLE, until: now + SETTLE + secs, ..Meter::default() }
    }
    /// It is to be seen now. `age`: seconds since the program was started.
    pub fn seen(&mut self, age: impl FnOnce() -> f64) {
        self.came.get_or_insert_with(age);
    }
    pub fn picture(&mut self, draw: f64, hand: f64, sent: bool) {
        if self.start.is_some() {
            self.drawn += 1;
            self.sent += sent as u32;
            self.draw += draw;
            self.hand += hand;
            self.worst = self.worst.max(draw + hand);
        }
    }
    /// `sounds` more, which took `lag` seconds together to get to the card, and `late` the slowest of them.
    pub fn sounds(&mut self, sounds: u32, lag: f32, late: f32) {
        if self.start.is_some() {
            self.sounds += sounds;
            self.lag += lag;
            self.late = self.late.max(late);
        }
    }
    /// Asked in every beat. The result, once it is there.
    pub fn beat(&mut self, now: f64, used: impl FnOnce() -> Used) -> Option<Report<'_>> {
        self.beats += self.start.is_some() as u32;
        match self.start {
            None if now >= self.from => {
                (self.from, self.start) = (now, Some(used()));
                None
            }
            Some(start) if now >= self.until => Some(Report { meter: self, secs: now - self.from, start, end: used() }),
            _ => None,
        }
    }
}

/// What a big scene gives back, Windows keeps at hand for the next one, and it counts as ours: some megabytes once the bed is
/// gone. This says when to ask for it.
#[derive(Debug, Default)]
pub struct Tidy {
    doing: &'static str,
    /// Bytes that were ours when it was asked the last time.
    had: u64,
}

impl Tidy {
    /// Asked every two seconds, with what the duck does and the bytes that are ours. Yes, when the scene is over for good, and
    /// they are not about as many as the last time.
    pub fn due(&mut self, doing: &'static str, busy: bool, own: u64) -> bool {
        std::mem::replace(&mut self.doing, doing) == doing && !busy && own.abs_diff(self.had) > 1 << 20
    }
    pub fn done(&mut self, own: u64) {
        self.had = own;
    }
}

pub struct Report<'a> {
    meter: &'a Meter,
    secs: f64,
    start: Used,
    end: Used,
}

impl Display for Report<'_> {
    fn fmt(&self, f: &mut Formatter) -> Result {
        let (m, s) = (self.meter, self.secs);
        let ms = |secs: f64| secs * 1000.0 / m.drawn.max(1) as f64;
        let mb = |b: u64| b as f64 / 1_048_576.0;
        let cpu = self.end.cpu - self.start.cpu;
        writeln!(f, "GAGA {}，量了 {s:.0} 秒", env!("CARGO_PKG_VERSION"))?;
        writeln!(f, "启动      从打开到看得见 {:.2} 秒", m.came.unwrap_or(0.0))?;
        writeln!(f, "画面      每秒画 {:.1} 帧，其中 {:.1} 帧有变化、交给了系统；每秒醒 {:.1} 次", m.drawn as f64 / s, m.sent as f64 / s, m.beats as f64 / s)?;
        writeln!(f, "每帧      平均 {:.2} 毫秒（画 {:.2}，交 {:.2}），最慢 {:.2} 毫秒", ms(m.draw + m.hand), ms(m.draw), ms(m.hand), m.worst * 1000.0)?;
        writeln!(f, "处理器    用了 {cpu:.2} 秒，合一个核的 {:.2}%", cpu * 100.0 / s)?;
        writeln!(f, "私有内存  {:.1} MB（最高 {:.1} MB）", mb(self.end.own), mb(self.end.most))?;
        if m.sounds > 0 {
            writeln!(f, "声音      响了 {} 声，从该响到交给声卡平均 {:.1} 毫秒，最慢 {:.1} 毫秒", m.sounds, m.lag * 1000.0 / m.sounds as f32, m.late * 1000.0)?;
        }
        Ok(())
    }
}

#[cfg(windows)]
pub use windows::*;

#[cfg(windows)]
mod windows {
    use super::Used;
    use std::mem::{size_of, zeroed};
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
    use windows_sys::Win32::System::Memory::{GetProcessHeap, HeapCompact, HeapOptimizeResources, HeapSetInformation};
    use windows_sys::Win32::System::ProcessStatus::*;
    use windows_sys::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;
    use windows_sys::Win32::System::SystemServices::{HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, HEAP_OPTIMIZE_RESOURCES_INFORMATION};
    use windows_sys::Win32::System::Threading::*;

    /// When it was started, and the processor time it has used since: in seconds.
    fn times() -> (f64, f64) {
        unsafe {
            let mut t: [FILETIME; 4] = zeroed();
            let [born, dead, kernel, user] = &mut t;
            GetProcessTimes(GetCurrentProcess(), born, dead, kernel, user);
            (secs(born), secs(kernel) + secs(user))
        }
    }
    /// Windows counts in units of 100 ns.
    fn secs(t: &FILETIME) -> f64 {
        ((t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64) as f64 / 1e7
    }

    /// Seconds since the program was started. That was before it could look at any clock itself.
    pub fn age() -> f64 {
        unsafe {
            let mut now = zeroed();
            GetSystemTimePreciseAsFileTime(&mut now);
            secs(&now) - times().0
        }
    }

    pub fn used() -> Used {
        unsafe {
            let mut m: PROCESS_MEMORY_COUNTERS = zeroed();
            K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
            // Not what is in the page file, as the names say, but all that would have to go there.
            Used { cpu: times().1, own: m.PagefileUsage as u64, most: m.PeakPagefileUsage as u64 }
        }
    }

    /// Windows may have the memory that nobody uses just now. (What it does not know, before 8.1, it refuses.)
    pub fn give_back() {
        let how = HEAP_OPTIMIZE_RESOURCES_INFORMATION { Version: HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, Flags: 0 };
        unsafe {
            HeapSetInformation(null_mut(), HeapOptimizeResources, &how as *const _ as _, size_of::<HEAP_OPTIMIZE_RESOURCES_INFORMATION>());
            HeapCompact(GetProcessHeap(), 0);
        }
    }

    /// Into the window the command was typed into. A program like ours is not connected with it by itself.
    pub fn tell(text: &str) {
        unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
        // From a shortcut there is none. The file has it, too.
        let _ = std::io::Write::write_all(&mut std::io::stdout(), format!("\n{text}").as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_long() {
        let of = |s: &str| wanted(s.split(' ').map(str::to_string));
        assert_eq!(of("GAGA.exe"), None);
        assert_eq!(of("GAGA.exe --measure 60"), Some(60.0));
        assert_eq!(of("GAGA.exe --measure"), Some(60.0));
        assert_eq!(of("GAGA.exe --measure soon"), Some(60.0));
        assert_eq!(of("GAGA.exe --measure 0"), Some(1.0));
    }

    #[test]
    fn gives_back_what_a_scene_has_left() {
        const MB: u64 = 1 << 20;
        let mut t = Tidy::default();
        assert!(!t.due("idle", false, 9 * MB), "it has only just begun");
        assert!(t.due("idle", false, 9 * MB));
        t.done(9 * MB);
        // It goes to bed. Nothing is asked for while that goes on, and once when it lies.
        assert!(!t.due("sleep", true, 40 * MB) && !t.due("sleep", true, 40 * MB));
        assert!(t.due("sleep", false, 24 * MB));
        t.done(20 * MB);
        assert!(!t.due("sleep", false, 20 * MB) && !t.due("sleep", false, 20 * MB + 1000));
        // Up again, and the bed is gone.
        assert!(!t.due("idle", false, 17 * MB) && t.due("idle", false, 17 * MB));
        t.done(17 * MB);
        assert!(!t.due("idle", false, 17 * MB), "there was no more to be had, and it does not ask again and again");
    }

    #[test]
    fn counts_only_its_time() {
        let mut m = Meter::new(0.0, 20.0);
        let mut out = String::new();
        for i in 0..400 {
            let now = i as f64 * 0.1;
            m.seen(|| 0.25 + now);
            m.picture(0.002, 0.001, i % 2 == 0);
            if i % 50 == 0 {
                let lag = if i == 150 { 0.03 } else { 0.01 };
                m.sounds(1, lag, lag);
            }
            let used = Used { cpu: 7.0 + now * 0.01, own: 14 << 20, most: 16 << 20 };
            if let Some(r) = m.beat(now, || used) {
                out = r.to_string();
                break;
            }
        }
        let parts = [
            "量了 20 秒",
            "从打开到看得见 0.25 秒",
            "每秒画 10.0 帧，其中 5.0 帧",
            "平均 3.00 毫秒（画 2.00，交 1.00）",
            "用了 0.20 秒，合一个核的 1.00%",
            "14.0 MB（最高 16.0 MB）",
            "响了 4 声，从该响到交给声卡平均 15.0 毫秒，最慢 30.0 毫秒",
        ];
        for part in parts {
            assert!(out.contains(part), "{part} in {out}");
        }
    }
}
