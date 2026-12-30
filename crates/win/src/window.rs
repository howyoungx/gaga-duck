//! A window whose picture is handed to Windows whole, transparency and all.
use crate::screens::Rect;
use gaga_core::canvas::{Block, Canvas, Px};

/// The part of a block of a picture in which there is anything to see.
pub fn seen(c: &Canvas, [l, t, r, b]: Block) -> Rect {
    // Eight pixels at a time: beside the duck there is a lot of nothing.
    let none = |p: &&[Px]| p.iter().fold(0, |a, p| a | p[3]) == 0;
    let mut all = Rect::default();
    for y in t..b {
        let row = &c.px[y * c.w..][l..r];
        let from = row.chunks(8).take_while(none).count() * 8;
        let Some(at) = row.get(from..).and_then(|p| p.iter().position(|p| p[3] > 0)) else { continue };
        let rest = &row[..row.len() - row.rchunks(8).take_while(none).count() * 8];
        let end = rest.iter().rposition(|p| p[3] > 0).map_or(0, |e| e + 1);
        all = all.join(&Rect::new((l + from + at) as i32, y as i32, (l + end) as i32, y as i32 + 1));
    }
    all
}

/// Keeps the window as small as what is seen in it, without a new size for every breath: it comes in steps, grows at
/// once, and shrinks only after there was too much of it for a second or two.
#[derive(Clone, Debug, Default)]
struct Hug {
    /// The size of the last picture, and where on the desktop it lay.
    picture: (usize, usize),
    corner: (i32, i32),
    /// Where the steps are counted from: a place on the desktop that goes along with the picture. All the rest is seen from there.
    from: (i32, i32),
    before: Rect,
    lately: Rect,
    turn: f64,
    /// The last window it was to be, and the one it became.
    asked: Rect,
    given: Rect,
}

impl Hug {
    /// `need`: the part of the picture in which there is anything to see. The picture lies at `x`, `y` on the desktop; the window's
    /// place there is what comes back. It may reach beyond the picture.
    fn fit(&mut self, t: f64, need: Rect, picture: (usize, usize), (x, y): (i32, i32)) -> Rect {
        const STEP: i32 = 16;
        // When the duck walks, it takes its window along. A picture of another size lies elsewhere, too, but what is seen in it has
        // stayed where it was.
        if picture == self.picture {
            self.from = (self.from.0 + x - self.corner.0, self.from.1 + y - self.corner.1);
        }
        (self.picture, self.corner) = (picture, (x, y));
        // Never nothing: a window without a size cannot be shown.
        let need = if need.is_empty() { Rect::new(0, 0, 1, 1).moved(picture.0 as i32 / 2, picture.1 as i32 / 2) } else { need };
        let need = need.moved(x - self.from.0, y - self.from.1);
        let (down, up) = (|v: i32| v.div_euclid(STEP) * STEP, |v: i32| -(-v).div_euclid(STEP) * STEP);
        let need = Rect::new(down(need.l), down(need.t), up(need.r), up(need.b));
        let (last, much) = (self.before.join(&self.lately), |r: Rect| r.w() as i64 * r.h() as i64);
        if !last.meets(&need) || much(last.join(&need)) > 4 * much(need) {
            // For the first time; or it is somewhere else altogether, or what was large is gone.
            (self.before, self.lately, self.turn) = (need, need, t + 1.0);
        } else if t >= self.turn {
            (self.before, self.lately, self.turn) = (self.lately, need, t + 1.0);
        } else {
            self.lately = self.lately.join(&need);
        }
        self.before.join(&self.lately).moved(self.from.0, self.from.1)
    }

    /// Windows shows a new picture at once, but often only one frame later that the window has moved. While the duck walks that does
    /// not matter: it takes the window along, and stands in it where it stood. But when the window gets another corner round a
    /// duck that has not moved, the whole duck would be seen beside its place for that frame. Only a window that also has
    /// another size is changed in one go; one pixel is enough. (Tried 300 times each on Windows 21H2 and 24H2: of the pictures
    /// taken meanwhile four in ten were wrong without that pixel, and none with it.) `stays`: the duck takes its window along, but
    /// where it is cut off does not come with them.
    fn in_one_go(&mut self, at: Rect, stays: bool, spare: impl Fn(Rect) -> Rect) -> Rect {
        let asked = at.moved(-self.from.0, -self.from.1);
        if asked != self.asked || stays {
            let (was, mut now) = (self.given, asked);
            if (stays || (now.l, now.t) != (was.l, was.t)) && (now.w(), now.h()) == (was.w(), was.h()) {
                let wider = Rect { r: at.r + 1, ..at };
                // Not onto an edge that is to stay free.
                now = if spare(wider) == wider { Rect { r: now.r + 1, ..now } } else { Rect { l: now.l - 1, ..now } };
            }
            (self.asked, self.given) = (asked, now);
        }
        self.given.moved(self.from.0, self.from.1)
    }
}

/// Room for a picture of `need` pixels, when there is some of `have` already. None: that will do. While the duck
/// swells its picture has another size in every frame, and new memory each time would be a waste.
fn room(have: (usize, usize), need: (usize, usize)) -> Option<(usize, usize)> {
    let up = |v: usize| (v + v / 8).next_multiple_of(64);
    let fits = have.0 >= need.0 && have.1 >= need.1;
    let wasteful = have.0 * have.1 > 6 * up(need.0) * up(need.1);
    (!fits || wasteful).then(|| (up(need.0), up(need.1)))
}

/// A pixel with all four parts weaker by the same share. 256: as it is.
pub fn faded(v: u32, k: u32) -> u32 {
    const HALF: u32 = 0x00FF_00FF;
    ((v & HALF) * k >> 8) & HALF | ((v >> 8) & HALF) * k & !HALF
}

/// Brings a row of the window up to date. Returns whether anything was different.
pub fn renew(to: &mut [u32], of: &[Px], k: u32) -> bool {
    let new = |p: &Px| faded(u32::from_le_bytes([p[2], p[1], p[0], p[3]]), k);
    // Asked for the whole row at once: that goes many pixels at a time, and most rows are the same as before.
    let differs = to.iter().zip(of).fold(0, |d, (o, p)| d | *o ^ new(p)) != 0;
    if differs {
        to.iter_mut().zip(of).for_each(|(o, p)| *o = new(p));
    }
    differs
}

/// The same where there is no picture: there nothing is to be seen.
pub fn wipe(to: &mut [u32]) -> bool {
    let differs = to.iter().any(|v| *v != 0);
    if differs {
        to.fill(0);
    }
    differs
}

/// Which picture a window shows, and where: all that can be said about it without Windows.
#[derive(Debug, Default)]
struct View {
    hug: Hug,
    /// Where on the desktop the window is. None: not up.
    shown: Option<Rect>,
    /// Of the last picture: the part with anything in it, and when all of it is to be looked through again; where in it
    /// the window begins, how strong it is, and its size.
    seen: Rect,
    look: f64,
    last: ((i32, i32), u32, (usize, usize)),
}

impl View {
    /// Where the window has to be for a picture that lies at `x`, `y` on the desktop. `new`: the block of it that may be another
    /// one than in the last picture; `cut`: it may be cut off at the side of the screen (`Screen::cuts`); `spare` cuts the window to
    /// what it may cover there.
    fn place(&mut self, t: f64, c: &Canvas, new: Block, (x, y): (i32, i32), cut: bool, spare: impl Fn(Rect) -> Rect) -> Rect {
        if new[2] - new[0] == c.w && new[3] - new[1] == c.h || t >= self.look {
            (self.seen, self.look) = (seen(c, [0, 0, c.w, c.h]), t + 1.0);
        } else {
            self.seen = self.seen.join(&seen(c, new));
        }
        let stays = cut && x != self.hug.corner.0;
        let at = spare(self.hug.fit(t, self.seen, (c.w, c.h), (x, y)));
        self.hug.in_one_go(at, stays, spare)
    }

    /// Brings the pixels of the window (rows of `wide`) up to date, now that it is at `at`. `k`: how strong it is, 256 as drawn.
    /// Returns whether any of them has changed.
    fn fill(&mut self, px: &mut [u32], wide: usize, at: Rect, c: &Canvas, new: Block, (x, y): (i32, i32), k: u32) -> bool {
        let from = (at.l - x, at.t - y);
        let whole = self.shown != Some(at) || self.last != (from, k, (c.w, c.h));
        self.last = (from, k, (c.w, c.h));
        // Columns and rows of the window with a picture behind them, and those of them in which it may be another one than there is.
        let part = |lo: usize, hi: usize, from: i32, size: i32| (lo as i32 - from).clamp(0, size) as usize..(hi as i32 - from).clamp(0, size) as usize;
        let [l, t, r, b] = if whole { [0, 0, c.w, c.h] } else { new };
        let (columns, rows) = (part(l, r, from.0, at.w()), part(t, b, from.1, at.h()));
        let mut differs = false;
        for y in if whole { 0..at.h() as usize } else { rows.clone() } {
            let to = &mut px[y * wide..][..at.w() as usize];
            let columns = if rows.contains(&y) { columns.clone() } else { 0..0 };
            if !columns.is_empty() {
                let i = (from.1 + y as i32) as usize * c.w + (from.0 + columns.start as i32) as usize;
                differs |= renew(&mut to[columns.clone()], &c.px[i..i + columns.len()], k);
            }
            if whole {
                differs |= wipe(&mut to[..columns.start]);
                differs |= wipe(&mut to[columns.end..]);
            }
        }
        differs
    }
}

/// Why the mouse goes through to the program behind although it is on the picture.
#[derive(Clone, Copy, Debug)]
pub enum Past {
    /// People scroll the page there.
    Wheel = 1,
    /// There is something to be seen, but nothing of it takes a press (Pet::bare).
    Bare = 2,
}

/// All the reasons there are just now: it goes through as long as there is one of them.
#[derive(Debug, Default)]
pub struct Sieve(u8);

impl Sieve {
    /// Some(does it go through from now on?) when that is something new.
    pub fn set(&mut self, why: Past, yes: bool) -> Option<bool> {
        let was = self.0 != 0;
        self.0 = self.0 & !(why as u8) | if yes { why as u8 } else { 0 };
        (was != (self.0 != 0)).then_some(!was)
    }
    /// Is there one just now? (Asked by the shell for the Mac only.)
    #[allow(dead_code)]
    pub fn any(&self) -> bool {
        self.0 != 0
    }
}

#[cfg(windows)]
pub use layer::Layer;

#[cfg(windows)]
mod layer {
    use super::*;
    use crate::scene::is_buried;
    use crate::wide;
    use std::mem::{size_of, zeroed};
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::*;
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    pub struct Layer {
        pub hwnd: HWND,
        dc: HDC,
        bitmap: HBITMAP,
        px: *mut u32,
        room: (usize, usize),
        view: View,
        sieve: Sieve,
    }

    /// A picture that Windows has not got yet: where the window is to be, and whether it has moved.
    pub struct Ready {
        at: Rect,
        moved: bool,
    }

    /// (Those of the duck are there as long as the program. Those of a menu come and go.)
    impl Drop for Layer {
        fn drop(&mut self) {
            unsafe {
                DestroyWindow(self.hwnd);
                DeleteDC(self.dc);
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap as _);
                }
            }
        }
    }

    impl Layer {
        /// `owner`: always lies below this one. `air`: the mouse goes through everywhere.
        pub fn new(class: &str, owner: HWND, air: bool) -> Self {
            // Above others, in no list of windows, and never the one with the keyboard.
            let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | if air { WS_EX_TRANSPARENT } else { 0 };
            unsafe {
                let hwnd = CreateWindowExW(style, wide(class).as_ptr(), wide("GAGA").as_ptr(), WS_POPUP, 0, 0, 1, 1, owner, null_mut(), GetModuleHandleW(null()), null());
                let dc = CreateCompatibleDC(null_mut());
                Layer { hwnd, dc, bitmap: null_mut(), px: null_mut(), room: (0, 0), view: View::default(), sieve: Sieve::default() }
            }
        }

        /// Makes a picture ready. `x`, `y`: where it belongs on the desktop; `cut`: there it may be cut off at the side of the screen;
        /// `spare` cuts the window to what it may cover there. `strength`: 1 as drawn, 0 not to be seen. `new`: the block of it that
        /// may be another one than in the last picture (see `Frame::parts`). None: nothing is different. Else the rest is `give`'s.
        pub fn ready(&mut self, t: f64, c: &Canvas, new: Block, (x, y): (i32, i32), cut: bool, strength: f32, spare: impl Fn(Rect) -> Rect) -> Option<Ready> {
            // (Better one pixel too few than no duck at all.)
            let new = [0, 1, 2, 3].map(|i| new[i].min([c.w, c.h][i % 2]));
            let at = self.view.place(t, c, new, (x, y), cut, spare);
            if at.is_empty() || !self.make_room(at.w() as usize, at.h() as usize) {
                // The next picture will be another one than what the window has.
                self.view.last.1 = u32::MAX;
                return None;
            }
            // Windows offers to do this part for us. But Wine, when asked to, shows only the lower half of the duck.
            let px = unsafe { std::slice::from_raw_parts_mut(self.px, self.room.0 * self.room.1) };
            let differs = self.view.fill(px, self.room.0, at, c, new, (x, y), (strength * 256.0) as u32);
            // Asked anew every time: Windows moves windows when a screen goes, and some programs like to arrange them.
            // The duck would be seen where nobody can take hold of it.
            let is = unsafe {
                let mut r: RECT = zeroed();
                GetWindowRect(self.hwnd, &mut r);
                Rect::from(r)
            };
            let up = self.view.shown.is_some();
            // Told a place only when it has moved: games may lose hold of the mouse when windows move.
            let moved = (is.l, is.t) != (at.l, at.t);
            (!up || differs || is != at).then_some(Ready { at, moved })
        }

        /// Hands to Windows what is ready. Returns whether there was anything, and Windows took it.
        ///
        /// Always the whole window, although it could be told which part of it has changed. For Windows often shows a new
        /// picture while it still goes by what it was told about the last one: whatever shoots out of that part, like the
        /// number that leaps up over the duck's head, is cut off for a frame. (Tried on Windows 21H2 and 24H2 with a block
        /// that goes up and down: up to one picture in three was cut, and none when it got all of it. That takes a few
        /// hundredths of a millisecond more.)
        pub fn give(&mut self, r: Option<Ready>) -> bool {
            let Some(Ready { at, moved }) = r else { return false };
            let up = self.view.shown.is_some();
            let (place, corner, size) = (POINT { x: at.l, y: at.t }, POINT { x: 0, y: 0 }, SIZE { cx: at.w(), cy: at.h() });
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let place = if moved { &place as *const POINT } else { null() };
            let take = || unsafe { UpdateLayeredWindow(self.hwnd, null_mut(), place, &size, self.dc, &corner, 0, &blend, ULW_ALPHA) != 0 };
            unsafe { GdiFlush() };
            if !take() && !(self.recover() && take()) {
                // The screen is being rebuilt. The next picture tries again.
                self.view.shown = None;
                return false;
            }
            self.view.shown = Some(at);
            if !up {
                self.raise();
                unsafe { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE) };
            }
            true
        }

        /// After Windows has refused a picture. Some program may have given our window an opacity of its own, as tools
        /// do that make windows transparent. From then on none is taken, until the window has become a layered one anew.
        fn recover(&self) -> bool {
            unsafe {
                if GetLastError() != ERROR_INVALID_PARAMETER {
                    return false;
                }
                let s = GetWindowLongW(self.hwnd, GWL_EXSTYLE);
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, s & !(WS_EX_LAYERED as i32));
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, s) != 0
            }
        }

        /// Do others lie over all of it, and over `duck` as well? (It may have walked on since it was last drawn.) None: it
        /// has no picture. There was nothing to show, or Windows did not take it.
        pub fn is_buried(&self, duck: &Rect) -> Option<bool> {
            self.view.shown.map(|at| is_buried(self.hwnd, &at.join(duck)))
        }

        /// (Not only when it has a picture: after Windows has refused the last one, that before it is still to be seen.)
        pub fn hide(&mut self) {
            (self.view.shown, self.view.hug) = (None, Hug::default());
            unsafe {
                if IsWindowVisible(self.hwnd) != 0 {
                    ShowWindow(self.hwnd, SW_HIDE);
                }
            }
        }

        /// In front of all others. Only when it comes up or is called: done again and again, it would pull the duck
        /// over what people have opened since.
        pub fn raise(&self) {
            unsafe { SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER) };
        }

        /// The mouse goes through, or lands on it where it is not transparent.
        pub fn let_through(&mut self, why: Past, yes: bool) {
            let Some(yes) = self.sieve.set(why, yes) else { return };
            unsafe {
                let s = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32;
                let s = if yes { s | WS_EX_TRANSPARENT } else { s & !WS_EX_TRANSPARENT };
                SetWindowLongW(self.hwnd, GWL_EXSTYLE, s as i32);
            }
        }

        fn make_room(&mut self, w: usize, h: usize) -> bool {
            let Some((w, h)) = room(self.room, (w, h)) else { return true };
            unsafe {
                let mut i: BITMAPINFO = zeroed();
                i.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                i.bmiHeader.biWidth = w as i32;
                // From the top down.
                i.bmiHeader.biHeight = -(h as i32);
                i.bmiHeader.biPlanes = 1;
                i.bmiHeader.biBitCount = 32;
                let mut px = null_mut();
                let b = CreateDIBSection(null_mut(), &i, DIB_RGB_COLORS, &mut px, null_mut(), 0);
                if b.is_null() {
                    return false;
                }
                SelectObject(self.dc, b as _);
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap as _);
                }
                (self.bitmap, self.px, self.room) = (b, px as *mut u32, (w, h));
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_all_parts_alike() {
        let v = 0xFF80_4001;
        assert_eq!((faded(v, 256), faded(v, 128), faded(v, 0)), (v, 0x7F40_2000, 0));
        // No colour is ever stronger than the last part says: Windows would show it too bright.
        for k in 0..=256 {
            let [b, g, r, a] = faded(0xC8C8_C703, k).to_le_bytes();
            assert!(b <= a && g <= a && r <= a);
        }
    }

    #[test]
    fn knows_whether_anything_is_different() {
        let of: Vec<Px> = (0..40).map(|i| [i, 2 * i, 3 * i, 200]).collect();
        let mut to = vec![0; 40];
        assert!(renew(&mut to, &of, 256) && to[5] == 0xC805_0A0F);
        assert!(!renew(&mut to, &of, 256));
        let mut next = of.clone();
        next[30] = [0; 4];
        assert!(renew(&mut to, &next, 256) && to[30] == 0 && !renew(&mut to, &next, 256));
        // Fading changes all of it.
        assert!(renew(&mut to, &next, 128) && to[5] == 0x6402_0507);
    }

    #[test]
    fn finds_what_is_there() {
        let mut c = Canvas::new(50, 40);
        let all = [0, 0, 50, 40];
        assert_eq!(seen(&c, all), Rect::default());
        c.px[7 * 50 + 9] = [0, 0, 0, 1];
        assert_eq!(seen(&c, all), Rect::new(9, 7, 10, 8));
        c.px[30 * 50 + 3] = [9; 4];
        c.px[30 * 50 + 49] = [9; 4];
        assert_eq!(seen(&c, all), Rect::new(3, 7, 50, 31));
        assert_eq!(seen(&c, [4, 0, 50, 30]), Rect::new(9, 7, 10, 8));
        assert_eq!(seen(&c, [9, 7, 50, 31]), Rect::new(9, 7, 50, 31));
        assert_eq!(seen(&c, [0; 4]), Rect::default());
        assert_eq!(seen(&Canvas::default(), [0; 4]), Rect::default());
    }

    #[test]
    fn wipes_what_no_picture_covers() {
        let mut to = [0, 0, 7, 0, 9, 0];
        assert_eq!((wipe(&mut to), to, wipe(&mut to), wipe(&mut [])), (true, [0; 6], false, false));
    }

    #[test]
    fn hugs_without_fidgeting() {
        let mut h = Hug::default();
        let (size, at) = ((350, 320), (1000, 600));
        let small = Rect::new(80, 70, 270, 290);
        let fit = h.fit(0.0, small, size, at);
        // In steps, and never by more than one of them too large.
        assert!(fit.l <= 1080 && fit.t <= 670 && fit.r >= 1270 && fit.b >= 890 && fit.w() < 190 + 32 && fit.h() < 220 + 32, "{fit:?}");
        // It breathes: nothing.
        assert_eq!(h.fit(0.05, Rect::new(81, 71, 269, 290), size, at), fit);
        // A wing goes out: at once. It comes back in: not before a second has gone by, and not later than two.
        let wide = Rect { l: 40, ..small };
        assert!(h.fit(0.1, wide, size, at).l <= 1040);
        let back = (2..40).map(|i| i as f64 * 0.1).find(|t| h.fit(*t, small, size, at) == fit).unwrap();
        assert!((1.0..2.2).contains(&back), "{back}");
        // Another act has a larger picture. The duck in it stands where it stood, and so does the window.
        assert_eq!(h.fit(4.1, Rect::new(105, 105, 295, 325), (400, 385), (975, 565)), fit);
        // It walks: the window goes along.
        assert_eq!(h.fit(4.2, Rect::new(105, 105, 295, 325), (400, 385), (978, 564)), fit.moved(3, -1));
        // It is somewhere else: nothing of the old place is kept. Nor is it when a large thing goes.
        let there = h.fit(4.3, small, size, (0, 0));
        assert!(there.r <= 270 + 16 && there.w() < 190 + 32, "{there:?}");
        assert!(h.fit(4.4, Rect::new(0, 0, 350, 320), size, (0, 0)).w() >= 350);
        assert!(h.fit(4.5, Rect::new(160, 280, 200, 300), size, (0, 0)).w() < 40 + 32);
        // Never nothing.
        assert!(!Hug::default().fit(0.0, Rect::default(), size, at).is_empty());
    }

    /// Another corner and the same size: that would be seen in two halves.
    #[test]
    fn a_window_with_another_corner_has_another_size() {
        let free = |r: Rect| r;
        let (mut h, size, a) = (Hug::default(), (350, 320), Rect::new(80, 64, 272, 304));
        let show = |h: &mut Hug, need: Rect, at, spare: &dyn Fn(Rect) -> Rect| {
            let r = h.fit(0.0, need, size, at);
            h.in_one_go(spare(r), false, spare)
        };
        let first = show(&mut h, a, (0, 0), &free);
        // It walks: nothing moves in its window.
        assert_eq!(show(&mut h, a, (5, 0), &free), first.moved(5, 0));
        // It has gone elsewhere, with a window that would be as large as before.
        let mut there = h.clone();
        let next = show(&mut there, a.moved(208, 0), (5, 0), &free);
        assert_eq!((next.w(), next.h(), next.l), (first.w() + 1, first.h(), first.l + 213));
        // From then on it stays so.
        assert_eq!(show(&mut there, a.moved(208, 0), (5, 0), &free), next);
        assert_eq!(show(&mut there, a.moved(208, 0), (6, 1), &free), next.moved(1, 1));
        // On the right a hidden taskbar waits: then it grows to the left.
        let edge = first.r + 213;
        let next = show(&mut h, a.moved(208, 0), (5, 0), &|r| Rect { r: r.r.min(edge), ..r });
        assert_eq!((next.w(), next.r), (first.w() + 1, edge));
    }

    /// What Windows does with a window: it has a picture of its own, and gets ours only when we say that there is something new.
    #[derive(Default)]
    struct Screen {
        view: View,
        room: (usize, usize),
        ours: Vec<u32>,
        at: Rect,
        its: Vec<u32>,
    }
    impl Screen {
        /// Shows a picture as `Layer` does, on a desktop so wide. Whatever people see of it afterwards must be that picture, and in its place.
        fn show(&mut self, t: f64, c: &Canvas, new: Block, (x, y): (i32, i32), wide: i32) {
            let at = self.view.place(t, c, new, (x, y), x < 0 || x + c.w as i32 > wide, |r| r);
            if let Some(r) = room(self.room, (at.w() as usize, at.h() as usize)) {
                (self.room, self.ours) = (r, vec![0; r.0 * r.1]);
            }
            let differs = self.view.fill(&mut self.ours, self.room.0, at, c, new, (x, y), 256);
            let w = at.w() as usize;
            if differs || self.view.shown != Some(at) {
                self.its = self.ours.chunks_exact(self.room.0).take(at.h() as usize).flat_map(|row| &row[..w]).copied().collect();
            }
            (self.at, self.view.shown) = (at, Some(at));
            let what = format!("{t:.3} s: window {at:?}, picture at {x},{y} of {} x {}", c.w, c.h);
            let all = seen(c, [0, 0, c.w, c.h]).moved(x, y);
            assert!(all.is_empty() || at.join(&all) == at, "{what}: of {all:?} something is cut off");
            for (i, row) in self.its.chunks_exact(w).enumerate() {
                let y = at.t + i as i32 - y;
                let of = if (0..c.h as i32).contains(&y) { &c.px[y as usize * c.w..][..c.w] } else { &[] };
                let there = |column: usize| usize::try_from(at.l + column as i32 - x).ok().and_then(|i| of.get(i)).map_or(0, |p| u32::from_le_bytes([p[2], p[1], p[0], p[3]]));
                assert!((0..w).all(|column| row[column] == there(column)), "{what}: row {y} is not what was drawn");
            }
        }
    }

    /// The next picture is smaller, and the window does not follow at once: what the last one had beyond it is gone all the same.
    #[test]
    fn nothing_stays_behind_beside_a_smaller_picture() {
        let (mut s, mut large, mut small) = (Screen::default(), Canvas::new(64, 64), Canvas::new(40, 64));
        for (c, w, at) in [(&mut large, 64, vec![5, 44]), (&mut small, 40, vec![5])] {
            at.into_iter().for_each(|x| c.px[10 * w + x] = [9, 9, 9, 255]);
        }
        s.show(0.0, &large, [0, 0, 64, 64], (100, 100), 1200);
        let was = s.at;
        s.show(0.1, &small, [0, 0, 40, 64], (100, 100), 1200);
        assert_eq!(s.at, was);
    }

    /// A real duck that people press, feed, carry, play with and send to bed. Whatever is drawn is on the screen, all of it and
    /// where it belongs; and while the duck stays in its place, no window ever moves without another size.
    #[test]
    fn people_see_what_is_drawn_where_it_is_drawn() {
        use gaga_core::glam::Vec2;
        use gaga_core::menu::id;
        use gaga_core::pet::{Area, Pet, Pointer, World};
        use gaga_core::synth::Sound;
        use gaga_core::util::{Now, Rng};
        let mut now = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
        let (mut p, mut rng) = (Pet::new(7, now), Rng::new(3));
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1200.0, h: 700.0, scale: 1.0 }];
        (p.spot, p.world, p.memory.born) = (Vec2::new(800.0, 640.0), World { quiet: 1.0, typing: false, hush: false }, now.unix - 1e6);
        p.home = p.spot;
        p.begin();
        let (mut t, mut both, mut stood, mut due) = (0.0, [Screen::default(), Screen::default()], Vec2::ZERO, vec![]);
        let click = |p: &mut Pet| {
            let a = p.spot + Vec2::new(0.4, -0.5) * p.unit();
            p.pointer(Pointer::Down(a));
            p.pointer(Pointer::Up(a));
        };
        // How often a window got another corner, and another size.
        let (mut jumps, mut sizes) = (0, 0);
        let mut run = |p: &mut Pet, secs: f64| {
            let end = t + secs;
            while t < end {
                // No picture takes as long as the last one.
                let dt = rng.range(0.012, 0.042);
                t += dt as f64;
                now = now.later(dt as f64);
                // It jumps the rope as people do: when the chicks peep.
                for _ in due.extract_if(.., |d| *d <= t) {
                    click(p);
                }
                p.tick(dt, now);
                p.asks();
                for c in p.cues() {
                    if c.sound == Sound::Peep && [0.72, 0.36].iter().any(|g| (c.gain - g).abs() < 1e-3) {
                        due.push(t + c.delay as f64 + 0.03);
                    }
                }
                let (spot, area) = (p.spot, p.area());
                let f = p.frame();
                for (s, (c, new)) in both.iter_mut().zip([f.body, f.air].into_iter().zip(f.parts)) {
                    let was = s.at;
                    s.show(t, c, new, (f.x, f.y), 1200);
                    let (corner, size) = ((s.at.l, s.at.t) != (was.l, was.t), (s.at.w(), s.at.h()) != (was.w(), was.h()));
                    if stood == spot && (c.w as f32) < area.w {
                        assert!(!corner || size, "{t:.3} s: moved from {was:?} to {:?}", s.at);
                        jumps += corner as u32;
                    }
                    sizes += size as u32;
                }
                stood = spot;
            }
        };
        run(&mut p, 1.0);
        for wish in [0, id::EAT, id::SIGN, id::ROPE, id::CATCH, id::BED] {
            if wish > 0 {
                p.command(wish);
                run(&mut p, 6.0);
            }
            if wish == id::ROPE {
                // The first press begins the game.
                click(&mut p);
                run(&mut p, 16.0);
            }
            if wish == id::ROPE || wish == id::CATCH {
                continue;
            }
            // The belly, a cheek, the crown, a foot; held for a while, drawn aside, let go.
            for (x, y) in [(0.0, 0.6), (0.4, 1.3), (0.0, 1.9), (0.3, 0.05)] {
                let a = p.spot + Vec2::new(x, -y) * p.unit();
                p.pointer(Pointer::Move(a));
                run(&mut p, 0.1);
                p.pointer(Pointer::Down(a));
                run(&mut p, 0.2);
                p.pointer(Pointer::Move(a + Vec2::new(60.0, -28.0)));
                run(&mut p, 0.3);
                p.pointer(Pointer::Up(a + Vec2::new(60.0, -28.0)));
                run(&mut p, 0.8);
            }
        }
        assert!(p.memory.jumps > 4, "jumped the rope {} times", p.memory.jumps);
        println!("{t:.0} s: {jumps} times another corner, {sizes} times another size; jumped the rope {} times", p.memory.jumps);
    }

    /// People push it against the edge of the screen: it slips behind that, and peeps out. It takes its window along, but it is always cut off
    /// at the same place. If that was seen one frame before the window has moved, a strip of the desktop would flash up between the duck and
    /// the edge of the screen: so then the window always has another size.
    #[test]
    fn where_the_screen_ends_it_is_cut_off_in_one_go() {
        use gaga_core::glam::Vec2;
        use gaga_core::pet::{Area, Pet, Pointer, World};
        use gaga_core::util::Now;
        for (right, edge) in [(false, 0), (true, 1200)] {
            let mut now = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
            let mut p = Pet::new(7, now);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1200.0, h: 700.0, scale: 1.0 }];
            (p.spot, p.world, p.memory.born) = (Vec2::new(600.0, 500.0), World { quiet: 1.0, typing: false, hush: false }, now.unix - 1e6);
            p.home = p.spot;
            p.begin();
            let (mut t, mut s, mut was, mut cuts) = (0.0, Screen::default(), (0, false), 0);
            let mut run = |p: &mut Pet, secs: f64| {
                for _ in 0..(secs * 60.0) as usize {
                    t += 1.0 / 60.0;
                    now = now.later(1.0 / 60.0);
                    p.tick(1.0 / 60.0, now);
                    let f = p.frame();
                    let (size, all) = ((s.at.w(), s.at.h()), seen(f.body, [0, 0, f.body.w, f.body.h]).moved(f.x, f.y));
                    s.show(t, f.body, f.parts[0], (f.x, f.y), 1200);
                    let is = (f.x, if right { all.r == edge } else { all.l == edge });
                    if is.0 != was.0 && is.1 && was.1 {
                        assert_ne!((s.at.w(), s.at.h()), size, "{t:.3} s: it is cut off at {edge}, and its window has gone from {} to {}", was.0, is.0);
                        cuts += 1;
                    }
                    was = is;
                }
            };
            run(&mut p, 0.5);
            let from = p.spot - Vec2::new(0.0, 0.5 * p.unit());
            let to = Vec2::new(if right { 1186.0 } else { 14.0 }, from.y);
            p.pointer(Pointer::Move(from));
            p.pointer(Pointer::Down(from));
            for i in 1..=30 {
                p.pointer(Pointer::Move(from.lerp(to, i as f32 / 30.0)));
                run(&mut p, 0.02);
            }
            run(&mut p, 0.3);
            p.pointer(Pointer::Up(to));
            run(&mut p, 5.0);
            assert_eq!(p.doing(), "edge");
            assert!(cuts > 15, "it moved {cuts} times while it was cut off");
        }
    }

    /// The wheel is turned while the reeds sink: neither of the two takes away what the other one still needs, and Windows is
    /// told only when there is something to tell. After that the duck can be pressed again.
    #[test]
    fn the_mouse_goes_through_as_long_as_there_is_a_reason() {
        let mut s = Sieve::default();
        let mut tell = |why, yes| s.set(why, yes);
        assert_eq!([tell(Past::Bare, false), tell(Past::Bare, true), tell(Past::Bare, true)], [None, Some(true), None]);
        assert_eq!([tell(Past::Wheel, true), tell(Past::Wheel, false), tell(Past::Bare, false), tell(Past::Bare, false)], [None, None, Some(false), None]);
        assert_eq!([tell(Past::Wheel, true), tell(Past::Bare, true), tell(Past::Bare, false), tell(Past::Wheel, false)], [Some(true), None, None, Some(false)]);
    }

    #[test]
    fn a_growing_duck_needs_new_memory_only_now_and_then() {
        let (mut have, mut new) = ((0, 0), 0);
        // From small to large and back, a little more in every frame.
        for w in (190..=345).chain((190..=345).rev()) {
            let need = (w, w * 9 / 10);
            if let Some(r) = room(have, need) {
                (have, new) = (r, new + 1);
            }
            assert!(have.0 >= need.0 && have.1 >= need.1);
        }
        assert!(new <= 4, "{new}");
        // After a game with a stage as wide as the screen the memory is given back.
        assert_eq!(room((1920, 1088), (190, 200)), Some((256, 256)));
    }
}
