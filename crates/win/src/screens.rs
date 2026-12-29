//! The screens there are, and what becomes of a place on them when they change.
use gaga_core::glam::Vec2;
use gaga_core::pet::{Area, Pet, Place};

/// A piece of the desktop or of a picture. Right and bottom are the first pixels outside of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

impl Rect {
    pub const fn new(l: i32, t: i32, r: i32, b: i32) -> Self {
        Rect { l, t, r, b }
    }
    pub fn w(&self) -> i32 {
        self.r - self.l
    }
    pub fn h(&self) -> i32 {
        self.b - self.t
    }
    pub fn is_empty(&self) -> bool {
        self.r <= self.l || self.b <= self.t
    }
    /// The smallest one around both.
    pub fn join(&self, o: &Rect) -> Rect {
        if self.is_empty() {
            *o
        } else if o.is_empty() {
            *self
        } else {
            Rect::new(self.l.min(o.l), self.t.min(o.t), self.r.max(o.r), self.b.max(o.b))
        }
    }
    pub fn moved(&self, x: i32, y: i32) -> Rect {
        Rect::new(self.l + x, self.t + y, self.r + x, self.b + y)
    }
    pub fn meets(&self, o: &Rect) -> bool {
        self.l < o.r && o.l < self.r && self.t < o.b && o.t < self.b
    }
    /// Takes up at least half of `o`.
    pub fn is_half_of(&self, o: &Rect) -> bool {
        let (w, h) = (self.r.min(o.r) - self.l.max(o.l), self.b.min(o.b) - self.t.max(o.t));
        w.max(0) as i64 * h.max(0) as i64 * 2 >= o.w() as i64 * o.h() as i64
    }
    /// Covers all of `o`; every side may miss by `slack` pixels.
    pub fn covers(&self, o: &Rect, slack: i32) -> bool {
        self.l <= o.l + slack && self.t <= o.t + slack && self.r >= o.r - slack && self.b >= o.b - slack
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// What it is called; empty when only its place is known (from the file of last time).
    pub name: String,
    pub full: Rect,
    /// The screen without the edges behind which a hidden taskbar waits for the mouse: under a window of ours it
    /// would never come out.
    pub clear: Rect,
    /// Without the taskbar: where GAGA may stand.
    pub area: Area,
}

impl Screen {
    /// Cuts off the part of a window that would lie on such an edge.
    pub fn spare(&self, w: Rect) -> Rect {
        let (f, c) = (&self.full, &self.clear);
        Rect {
            l: if c.l > f.l { w.l.max(c.l) } else { w.l },
            t: if c.t > f.t { w.t.max(c.t) } else { w.t },
            r: if c.r < f.r { w.r.min(c.r) } else { w.r },
            b: if c.b < f.b { w.b.min(c.b) } else { w.b },
        }
    }
    /// Does a picture that begins at `x` and is so wide go beyond the side of the screen? What hides there is cut off at that side.
    pub fn cuts(&self, x: i32, wide: usize) -> bool {
        (x as f32) < self.area.x || x as f32 + wide as f32 > self.area.x + self.area.w
    }
}

/// Where a window so wide has to begin to stand beside something: on the side with more room, and not off the screen.
pub fn beside(wide: i32, at: &Rect, screen: &Rect) -> i32 {
    let gap = at.w() / 8;
    if at.l - screen.l > screen.r - at.r {
        (at.l - gap - wide).max(screen.l)
    } else {
        (at.r + gap).min(screen.r - wide)
    }
}

/// The screen a place belongs to. It may lie a little beside all of them: where the duck hides behind an edge, or hangs from
/// somebody's fingers.
pub fn nearest(all: &[Screen], p: Vec2) -> Option<&Screen> {
    all.iter().min_by(|a, b| a.area.off(p).total_cmp(&b.area.off(p)))
}

/// Nothing has moved: at most Windows calls them by other names.
pub fn alike(old: &[Screen], new: &[Screen]) -> bool {
    old.len() == new.len() && old.iter().all(|o| new.iter().any(|n| (n.full, n.clear, n.area) == (o.full, o.clear, o.area)))
}

/// The one of `now` that was there before as `old`.
fn again<'a>(old: &Screen, now: &'a [Screen]) -> Option<&'a Screen> {
    let mid = Vec2::new(old.area.x + old.area.w * 0.5, old.area.y + old.area.h * 0.5);
    now.iter().find(|s| !s.name.is_empty() && s.name == old.name).or(now.iter().find(|s| s.area.holds(mid)))
}

/// Where a place is after the screens have changed: in the same part of the same screen, or of the main one (the
/// first) if that is gone.
pub fn resettle(p: Vec2, old: &[Screen], new: &[Screen]) -> Vec2 {
    let Some(from) = nearest(old, p) else { return p };
    let to = again(from, new).or(new.first());
    let (Some(a), b) = (to.map(|s| s.area), from.area) else { return p };
    if a == b {
        return p;
    }
    let part = |v: f32, x: f32, w: f32| ((v - x) / w.max(1.0)).clamp(0.0, 1.0);
    Vec2::new(a.x + part(p.x, b.x, b.w) * a.w, a.y + part(p.y, b.y, b.h) * a.h)
}

/// Where the duck stood before the screens changed. One that comes back, like that at the desk every morning, has its duck
/// again.
#[derive(Debug, Default)]
pub struct Stood {
    /// Where, on which screens, and what has become of it.
    before: Option<(Place, Vec<Screen>, Place)>,
}

impl Stood {
    /// The program begins, and the duck knows where it was last time: on the screen `old`. If that is not lit yet, or not yet as
    /// large as it is going to be, it will be missed.
    pub fn begin(pet: &mut Pet, old: Option<Screen>, new: &[Screen]) -> Self {
        let was = Place { home: pet.spot, ..pet.place() };
        if let Some(old) = &old {
            pet.put(Place { home: resettle(was.home, std::slice::from_ref(old), new), ..was });
        }
        pet.begin();
        let room = |s: &Screen| (s.area.x, s.area.y, s.area.w, s.area.h);
        let lost = old.filter(|o| new.iter().all(|n| room(n) != room(o)));
        Stood { before: lost.map(|o| (was, vec![o], pet.place())) }
    }
    /// The screens were `old` and are `new` now.
    pub fn change(&mut self, pet: &mut Pet, old: Vec<Screen>, new: &[Screen]) {
        let is = pet.place();
        let (was, old) = match self.before.take() {
            // Only who has taken it further than a step has moved it: it may have come out from behind the edge, and gone back.
            // For lack of an edge it may have lost its hiding place, too. But if people have taken it out, it stays out.
            Some((was, old, put)) if is.home.distance(put.home) < pet.unit() => (Place { edge: if is.edge == put.edge { was.edge } else { is.edge }, ..was }, old),
            _ => (is, old),
        };
        pet.areas = new.iter().map(|s| s.area).collect();
        pet.put(Place { home: resettle(was.home, &old, new), ..was });
        // The one from the file has no name. Once it is there it has one, and is known by that from now on: the next to come
        // may be another one at the same place.
        let found = |o: &Screen| o.name.is_empty() && new.iter().any(|n| (n.area.x, n.area.y, n.area.w, n.area.h) == (o.area.x, o.area.y, o.area.w, o.area.h));
        let (was, old) = if old.iter().all(found) { (pet.place(), new.to_vec()) } else { (was, old) };
        self.before = Some((was, old, pet.place()));
    }
}

/// All screens, the main one first. Empty while Windows is rearranging them.
#[cfg(windows)]
pub fn list() -> Vec<Screen> {
    use std::mem::{size_of, zeroed};
    use std::ptr::{null, null_mut};
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::HiDpi::*;
    use windows_sys::Win32::UI::Shell::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{EDD_GET_DEVICE_INTERFACE_NAME, MONITORINFOF_PRIMARY};

    /// How much of an edge belongs to a hidden taskbar; and how far above it feet stay, in 1/96 inch.
    const EDGE: i32 = 2;
    const STEP: f32 = 4.0;

    /// A screen, and the name of the socket it is on.
    type Found = Vec<(Screen, String)>;

    fn text(s: &[u16]) -> String {
        String::from_utf16_lossy(s).trim_end_matches('\0').to_string()
    }
    /// The monitor's own name, or nothing.
    unsafe fn own(socket: &[u16; 32]) -> String {
        let mut d: DISPLAY_DEVICEW = zeroed();
        d.cb = size_of::<DISPLAY_DEVICEW>() as u32;
        EnumDisplayDevicesW(socket.as_ptr(), 0, &mut d, EDD_GET_DEVICE_INTERFACE_NAME);
        text(&d.DeviceID)
    }
    unsafe extern "system" fn each(m: HMONITOR, _: HDC, _: *mut RECT, to: LPARAM) -> BOOL {
        let mut i: MONITORINFOEXW = zeroed();
        i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(m, &mut i as *mut _ as *mut MONITORINFO) == 0 {
            return 1;
        }
        let (mut dx, mut dy) = (96, 96);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        let scale = dx as f32 / 96.0;
        let (full, mut clear) = (Rect::from(i.monitorInfo.rcMonitor), Rect::from(i.monitorInfo.rcMonitor));
        let mut work = Rect::from(i.monitorInfo.rcWork);
        let step = (STEP * scale) as i32;
        let hides = |edge: u32| {
            let mut d: APPBARDATA = zeroed();
            d.cbSize = size_of::<APPBARDATA>() as u32;
            d.uEdge = edge;
            d.rc = i.monitorInfo.rcMonitor;
            SHAppBarMessage(ABM_GETAUTOHIDEBAREX, &mut d) != 0
        };
        if hides(ABE_LEFT) {
            (clear.l, work.l) = (full.l + EDGE, work.l + step);
        }
        if hides(ABE_TOP) {
            (clear.t, work.t) = (full.t + EDGE, work.t + step);
        }
        if hides(ABE_RIGHT) {
            (clear.r, work.r) = (full.r - EDGE, work.r - step);
        }
        if hides(ABE_BOTTOM) {
            (clear.b, work.b) = (full.b - EDGE, work.b - step);
        }
        let area = Area { x: work.l as f32, y: work.t as f32, w: work.w() as f32, h: work.h() as f32, scale };
        let s = (Screen { name: own(&i.szDevice), full, clear, area }, text(&i.szDevice));
        let v = &mut *(to as *mut Found);
        if i.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0 { v.insert(0, s) } else { v.push(s) }
        1
    }
    let mut v = Found::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(each), &mut v as *mut Found as LPARAM) };
    // Windows numbers the sockets, and does so anew now and then. So they are only for monitors that cannot be told apart.
    let same = |i: usize| v[i].0.name.is_empty() || v[..i].iter().any(|s| s.0.name == v[i].0.name);
    let by_socket = (0..v.len()).any(same);
    v.into_iter().map(|(s, socket)| if by_socket { Screen { name: socket, ..s } } else { s }).collect()
}

/// How many screens there are, what they cover together, and what the taskbar leaves of the main one. Costs nothing to
/// ask.
#[cfg(windows)]
pub fn outline() -> ([i32; 5], Rect) {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    let all = [SM_CMONITORS, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN];
    let mut free = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut free as *mut RECT as _, 0);
        (all.map(|m| GetSystemMetrics(m)), free.into())
    }
}

#[cfg(windows)]
impl From<windows_sys::Win32::Foundation::RECT> for Rect {
    fn from(r: windows_sys::Win32::Foundation::RECT) -> Self {
        Rect::new(r.left, r.top, r.right, r.bottom)
    }
}
#[cfg(windows)]
impl From<Rect> for windows_sys::Win32::Foundation::RECT {
    fn from(r: Rect) -> Self {
        Self { left: r.l, top: r.t, right: r.r, bottom: r.b }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaga_core::pet::Pointer;
    use gaga_core::util::Now;

    fn screen(name: &str, x: i32, y: i32, w: i32, h: i32) -> Screen {
        let area = Area { x: x as f32, y: y as f32, w: w as f32, h: (h - 40) as f32, scale: 1.0 };
        let full = Rect::new(x, y, x + w, y + h);
        Screen { name: name.into(), full, clear: full, area }
    }

    #[test]
    fn a_lost_screen_sends_it_to_the_main_one() {
        let both = [screen("1", 0, 0, 1920, 1080), screen("2", 1920, 0, 1000, 1040)];
        let left = &both[..1];
        // A quarter from the left and half way down of screen 2.
        let p = resettle(Vec2::new(2170.0, 500.0), &both, left);
        assert_eq!(p, Vec2::new(480.0, 520.0));
        assert_eq!(resettle(Vec2::new(700.0, 900.0), &both, left), Vec2::new(700.0, 900.0));
    }

    #[test]
    fn a_screen_is_known_by_its_name_even_when_it_moved() {
        let was = [screen("1", 0, 0, 1920, 1080), screen("2", 1920, 0, 1920, 1080)];
        // Screen 2 has become the main one.
        let is = [screen("2", 0, 0, 1920, 1080), screen("1", -1920, 0, 1920, 1080)];
        assert_eq!(resettle(Vec2::new(500.0, 900.0), &was, &is), Vec2::new(-1420.0, 900.0));
    }

    #[test]
    fn a_new_resolution_keeps_the_corner() {
        // As read from the file of last time: no name.
        let was = [screen("", 0, 0, 1920, 1080)];
        let is = [screen("1", 0, 0, 3840, 2160)];
        let p = resettle(Vec2::new(1920.0, 1040.0), &was, &is);
        assert_eq!(p, Vec2::new(3840.0, 2120.0));
    }

    #[test]
    fn a_place_beside_a_screen_belongs_to_it() {
        // The second one reaches further down. There the duck hides behind the outer edge, and hangs below the main one.
        let all = [screen("1", 0, 0, 1920, 1080), screen("2", 1920, 0, 2560, 1440)];
        for (x, y, name) in [(4548.0, 1400.0, "2"), (2500.0, 1500.0, "2"), (1000.0, 1070.0, "1"), (-60.0, 900.0, "1"), (1000.0, 500.0, "1")] {
            assert_eq!(nearest(&all, Vec2::new(x, y)).map(|s| s.name.as_str()), Some(name), "{x} {y}");
        }
    }

    /// A duck and its screens, as the program brings them together; only the windows are missing.
    struct Desk {
        pet: Pet,
        screens: Vec<Screen>,
        stood: Stood,
        t: f64,
        pointer: Vec2,
    }
    /// The second screen, beside a laptop whose own one has more pixels and shows everything larger.
    fn desk() -> [Screen; 2] {
        let laptop = screen("1", 0, 0, 2560, 1600);
        [Screen { area: Area { scale: 1.5, ..laptop.area }, ..laptop }, screen("2", 2560, 0, 2560, 1440)]
    }
    fn now(t: f64) -> Now {
        let m = 14 * 60 + (t / 60.0) as u32;
        Now { unix: 1_797_000_000.0 + t, hour: (m / 60) as u8, minute: (m % 60) as u8, month: 12, day: 10, weekday: 4 }
    }

    impl Desk {
        /// `last`: what it has kept, and the screen it was on then.
        fn new(screens: &[Screen], last: Option<(&str, Screen)>) -> Self {
            let mut pet = Pet::new(11, now(0.0));
            pet.areas = screens.iter().map(|s| s.area).collect();
            pet.spot = Vec2::new(1500.0, 1500.0);
            let old = last.map(|(text, old)| {
                pet.load(text);
                Screen { name: String::new(), ..old }
            });
            let stood = Stood::begin(&mut pet, old, screens);
            Desk { pet, screens: screens.to_vec(), stood, t: 0.0, pointer: Vec2::new(5.0, 5.0) }
        }
        fn tick(&mut self, dt: f32) {
            self.t += dt as f64;
            self.pet.pointer(Pointer::Move(self.pointer));
            self.pet.tick(dt, now(self.t));
            (self.pet.asks(), self.pet.cues());
        }
        fn run(&mut self, secs: f64) {
            let end = self.t + secs;
            while self.t < end {
                self.tick(0.05);
            }
        }
        /// Somebody carries it over there.
        fn carry(&mut self, to: Vec2) {
            self.pet.frame();
            let from = self.pet.spot - Vec2::new(0.0, 0.9 * self.pet.unit());
            self.pointer = from;
            self.tick(0.017);
            self.pet.frame();
            assert!(self.pet.pointer(Pointer::Down(from)));
            for i in 0..240 {
                self.pointer = from.lerp(to, (i as f32 / 90.0).min(1.0));
                self.tick(0.017);
            }
            self.pet.pointer(Pointer::Up(to));
            self.pointer = Vec2::new(5.0, 5.0);
        }
        fn change(&mut self, new: &[Screen]) {
            let old = std::mem::replace(&mut self.screens, new.to_vec());
            self.stood.change(&mut self.pet, old, new);
        }
    }

    #[test]
    fn a_screen_that_comes_back_has_its_duck_again() {
        // Standing about; hidden behind the outer edge. In the second case it comes out and goes back, there where it is meanwhile.
        for (at, edge) in [(3600.0, 0), (5110.0, 1)] {
            let mut d = Desk::new(&desk(), None);
            d.run(12.0);
            d.carry(Vec2::new(at, 1200.0));
            d.run(30.0);
            let was = d.pet.place();
            assert!(was.edge == edge && was.home.x > 2560.0, "{was:?}");
            for away in [2.0, 120.0] {
                d.change(&desk()[..1]);
                d.run(away);
                assert!(d.pet.home.x < 2560.0);
                d.change(&desk());
                assert!(d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == edge, "{was:?} -> {:?}", d.pet.place());
                d.run(120.0);
                assert!(edge == 0 || d.pet.doing() == "edge", "{}", d.pet.doing());
            }
        }
    }

    #[test]
    fn one_screen_made_small_and_large_again_changes_nothing() {
        // Somebody looks in from a small computer for a while.
        let (large, small) = ([screen("1", 0, 0, 2560, 1440)], [screen("1", 0, 0, 1024, 768)]);
        let mut d = Desk::new(&large, None);
        d.run(12.0);
        d.carry(Vec2::new(2550.0, 1200.0));
        d.run(30.0);
        let was = d.pet.place();
        d.change(&small);
        d.run(300.0);
        d.change(&large);
        assert!(was.edge == 1 && d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == 1, "{was:?} -> {:?}", d.pet.place());
    }

    #[test]
    fn who_has_moved_it_meanwhile_has_the_last_word() {
        let mut d = Desk::new(&desk(), None);
        d.run(12.0);
        d.carry(Vec2::new(5110.0, 1200.0));
        d.run(30.0);
        d.change(&desk()[..1]);
        d.run(20.0);
        d.carry(Vec2::new(900.0, 1200.0));
        d.run(5.0);
        let there = d.pet.place();
        d.change(&desk());
        assert_eq!(d.pet.place(), there);
        assert_eq!(there.edge, 0);
    }

    #[test]
    fn a_screen_may_light_up_later_than_the_duck_comes() {
        for (at, edge) in [(3600.0, 0), (5110.0, 1)] {
            let mut d = Desk::new(&desk(), None);
            d.run(12.0);
            d.carry(Vec2::new(at, 1200.0));
            d.run(30.0);
            let (was, text) = (d.pet.place(), d.pet.save());
            // The next morning.
            let mut d = Desk::new(&desk()[..1], Some((&text, desk()[1].clone())));
            d.run(8.0);
            assert!(d.pet.home.x < 2560.0);
            d.change(&desk());
            assert!(d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == edge, "{was:?} -> {:?}", d.pet.place());
        }
    }

    #[test]
    fn a_screen_may_grow_while_people_sign_in() {
        let (large, small) = ([screen("1", 0, 0, 1920, 1080)], [screen("1", 0, 0, 1024, 768)]);
        let mut d = Desk::new(&large, None);
        d.run(12.0);
        d.carry(Vec2::new(1910.0, 900.0));
        d.run(30.0);
        let (was, text) = (d.pet.place(), d.pet.save());
        let mut d = Desk::new(&small, Some((&text, large[0].clone())));
        d.run(8.0);
        d.change(&large);
        assert!(was.edge == 1 && d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == 1, "{was:?} -> {:?}", d.pet.place());
    }

    #[test]
    fn other_names_alone_are_no_change() {
        let was = [screen("1", 0, 0, 1920, 1080), screen("2", 1920, 0, 2560, 1440)];
        let is = [screen("2", 0, 0, 1920, 1080), screen("3", 1920, 0, 2560, 1440)];
        assert!(alike(&was, &is) && alike(&was, &was));
        assert!(!alike(&was, &is[..1]) && !alike(&was, &[is[0].clone(), screen("3", 1920, 0, 2560, 1400)]));
    }

    #[test]
    fn no_screens_change_nothing() {
        let p = Vec2::new(3.0, 4.0);
        assert_eq!(resettle(p, &[], &[]), p);
        assert_eq!(resettle(p, &[screen("1", 0, 0, 800, 600)], &[]), p);
    }

    #[test]
    fn a_page_does_not_cover_the_duck() {
        let full = Rect::new(1000, 0, 2280, 760);
        // Room on the right, on the left, and nowhere enough.
        assert_eq!(beside(500, &Rect::new(1500, 300, 1660, 500), &full), 1680);
        assert_eq!(beside(500, &Rect::new(1800, 300, 1960, 500), &full), 1280);
        assert_eq!(beside(900, &Rect::new(1500, 300, 1660, 500), &full), 1380);
        assert_eq!(beside(900, &Rect::new(1800, 300, 1960, 500), &full), 1000);
    }

    #[test]
    fn a_hidden_taskbar_keeps_its_edge() {
        let mut s = screen("1", 0, 0, 1000, 800);
        // Hangs over the lower edge; nothing hides there, so nothing is cut.
        let duck = Rect::new(-5, 600, 200, 805);
        assert_eq!(s.spare(duck), duck);
        s.clear.b = 798;
        assert_eq!(s.spare(duck), Rect::new(-5, 600, 200, 798));
        s.clear = Rect { l: 2, ..s.full };
        assert_eq!(s.spare(duck), Rect::new(2, 600, 200, 805));
    }

    /// The main screen is twice as wide as the second, behind whose outer edge it hides. That is lit only later.
    #[test]
    fn hidden_on_the_smaller_screen_it_is_there_again_when_that_lights_up_late() {
        let all = [screen("1", 0, 0, 3840, 2160), screen("2", 3840, 0, 1920, 1080)];
        let mut d = Desk::new(&all, None);
        d.run(12.0);
        d.carry(Vec2::new(5750.0, 900.0));
        d.run(30.0);
        let (was, text) = (d.pet.place(), d.pet.save());
        assert!(was.edge == 1 && was.home.x > 3840.0, "{was:?}");
        let mut d = Desk::new(&all[..1], Some((&text, all[1].clone())));
        d.run(20.0);
        d.change(&all);
        assert!(d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == 1, "{was:?} -> {:?}", d.pet.place());
    }

    /// The same two; the second goes and comes back while the program runs.
    #[test]
    fn a_far_wider_main_screen_does_not_break_its_habit() {
        let all = [screen("1", 0, 0, 3840, 2160), screen("2", 3840, 0, 1920, 1080)];
        let mut d = Desk::new(&all, None);
        d.run(12.0);
        d.carry(Vec2::new(5750.0, 900.0));
        d.run(30.0);
        let was = d.pet.place();
        d.change(&all[..1]);
        d.run(600.0);
        d.change(&all);
        assert!(d.pet.place().home.distance(was.home) < 1.0 && d.pet.memory.edge == 1, "{was:?} -> {:?}", d.pet.place());
    }

    #[test]
    fn called_out_while_its_screen_was_gone_it_does_not_hide_again() {
        let all = [screen("1", 0, 0, 1920, 1080), screen("2", 1920, 0, 2560, 1440)];
        let mut d = Desk::new(&all, None);
        d.run(12.0);
        d.carry(Vec2::new(4470.0, 1200.0));
        d.run(30.0);
        assert_eq!(d.pet.memory.edge, 1);
        d.change(&all[..1]);
        d.run(60.0);
        d.pet.command(gaga_core::menu::id::SHOW);
        d.run(60.0);
        assert_eq!(d.pet.memory.edge, 0);
        d.change(&all);
        d.run(60.0);
        assert!(d.pet.memory.edge == 0 && d.pet.doing() != "edge", "{:?} {}", d.pet.place(), d.pet.doing());
    }

    /// Signed in before the taskbar was there. Hours later a big screen becomes the main one, and the laptop is beside it.
    #[test]
    fn it_stays_with_the_laptop_when_that_is_put_beside_a_bigger_screen() {
        let lap = [screen("lap", 0, 0, 1920, 1080)];
        let mut d = Desk::new(&lap, None);
        d.run(12.0);
        d.carry(Vec2::new(900.0, 800.0));
        d.run(30.0);
        let text = d.pet.save();
        let bare = Screen { area: Area { h: 1080.0, ..lap[0].area }, ..lap[0].clone() };
        let mut d = Desk::new(&[bare], Some((&text, lap[0].clone())));
        d.run(8.0);
        d.change(&lap);
        d.run(60.0);
        d.change(&[screen("big", 0, 0, 2560, 1440), screen("lap", 2560, 0, 1920, 1080)]);
        assert!(d.pet.home.x > 2560.0, "{:?}", d.pet.place());
    }
}
