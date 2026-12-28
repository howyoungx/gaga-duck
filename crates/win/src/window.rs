//! A window whose picture is handed to Windows whole, transparency and all.
use crate::screens::Rect;
use gaga_core::canvas::{Block, Canvas, Px};

/// The part of a block of a picture in which there is anything to see.
fn seen(c: &Canvas, [l, t, r, b]: Block) -> Rect {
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
#[derive(Debug, Default)]
struct Hug {
    picture: (usize, usize),
    before: Rect,
    lately: Rect,
    turn: f64,
}

impl Hug {
    fn fit(&mut self, t: f64, need: Rect, picture: (usize, usize)) -> Rect {
        const STEP: i32 = 16;
        let (w, h) = (picture.0 as i32, picture.1 as i32);
        let up = |v: i32| (v + STEP - 1) / STEP * STEP;
        // Never nothing: a window without a size cannot be shown.
        let need = Rect::new(need.l / STEP * STEP, need.t / STEP * STEP, up(need.r).clamp(1, w), up(need.b).clamp(1, h));
        if picture != self.picture {
            // Another scene, or the duck is growing: places in the last picture mean nothing in this one.
            *self = Hug { picture, before: need, lately: need, turn: t + 1.0 };
        } else if t >= self.turn {
            (self.before, self.lately, self.turn) = (self.lately, need, t + 1.0);
        } else {
            self.lately = self.lately.join(&need);
        }
        self.before.join(&self.lately)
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
fn faded(v: u32, k: u32) -> u32 {
    const HALF: u32 = 0x00FF_00FF;
    ((v & HALF) * k >> 8) & HALF | ((v >> 8) & HALF) * k & !HALF
}

/// Brings a row of the window up to date. Returns from where to where it was different: only that is handed on.
fn renew(to: &mut [u32], of: &[Px], k: u32) -> Option<(usize, usize)> {
    let new = |p: &Px| faded(u32::from_le_bytes([p[2], p[1], p[0], p[3]]), k);
    // Asked first for the whole row: that goes many pixels at a time, and most rows are the same as before.
    if to.iter().zip(of).fold(0, |d, (o, p)| d | *o ^ new(p)) == 0 {
        return None;
    }
    let l = to.iter().zip(of).position(|(o, p)| *o != new(p))?;
    let r = to.iter().zip(of).rposition(|(o, p)| *o != new(p))? + 1;
    for (o, p) in to[l..r].iter_mut().zip(&of[l..r]) {
        *o = new(p);
    }
    Some((l, r))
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
struct Sieve(u8);

impl Sieve {
    /// Some(does it go through from now on?) when that is something new.
    fn set(&mut self, why: Past, yes: bool) -> Option<bool> {
        let was = self.0 != 0;
        self.0 = self.0 & !(why as u8) | if yes { why as u8 } else { 0 };
        (was != (self.0 != 0)).then_some(!was)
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
        hug: Hug,
        /// Where on the desktop it is. None: not up.
        shown: Option<Rect>,
        /// Of the last picture: the part with anything in it, and when all of it is to be looked through again; which corner
        /// of it the window shows, and how strong.
        seen: Rect,
        look: f64,
        last: ((i32, i32), u32),
        sieve: Sieve,
    }

    impl Layer {
        /// `owner`: always lies below this one. `air`: the mouse goes through everywhere.
        pub fn new(class: &str, owner: HWND, air: bool) -> Self {
            // Above others, in no list of windows, and never the one with the keyboard.
            let style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | if air { WS_EX_TRANSPARENT } else { 0 };
            unsafe {
                let hwnd = CreateWindowExW(style, wide(class).as_ptr(), wide("GAGA").as_ptr(), WS_POPUP, 0, 0, 1, 1, owner, null_mut(), GetModuleHandleW(null()), null());
                let dc = CreateCompatibleDC(null_mut());
                Layer { hwnd, dc, bitmap: null_mut(), px: null_mut(), room: (0, 0), hug: Hug::default(), shown: None, seen: Rect::default(), look: 0.0, last: ((0, 0), 0), sieve: Sieve::default() }
            }
        }

        /// `x`, `y`: where the picture belongs on the desktop; `spare` cuts the window to what it may cover there.
        /// `strength`: 1 as drawn, 0 not to be seen. `new`: the block of it that may be another one than in the last picture
        /// (see `Frame::parts`). Windows is only bothered if anything is different, and then only with that part. Returns
        /// whether it was.
        pub fn show(&mut self, t: f64, c: &Canvas, new: Block, x: i32, y: i32, strength: f32, spare: impl Fn(Rect) -> Rect) -> bool {
            // (Better one pixel too few than no duck at all.)
            let new = [0, 1, 2, 3].map(|i| new[i].min([c.w, c.h][i % 2]));
            if new[2] - new[0] == c.w && new[3] - new[1] == c.h || t >= self.look {
                (self.seen, self.look) = (seen(c, [0, 0, c.w, c.h]), t + 1.0);
            } else {
                self.seen = self.seen.join(&seen(c, new));
            }
            let part = self.hug.fit(t, self.seen, (c.w, c.h));
            let at = spare(Rect::new(x + part.l, y + part.t, x + part.r, y + part.b));
            if at.is_empty() || !self.make_room(at.w() as usize, at.h() as usize) {
                // The next picture will be another one than what the window has.
                self.last.1 = u32::MAX;
                return false;
            }
            let from = (at.l - x, at.t - y);
            // Windows offers to do this part for us. But Wine, when asked to, shows only the lower half of the duck.
            let k = (strength * 256.0) as u32;
            let mut differs = Rect::default();
            let whole = self.shown != Some(at) || self.last != (from, k);
            self.last = (from, k);
            // Columns and rows of the window in which it may be another one than there is.
            let part = |lo: usize, hi: usize, from: i32, size: i32| if whole { 0..size } else { (lo as i32 - from).clamp(0, size)..(hi as i32 - from).clamp(0, size) };
            let (columns, rows) = (part(new[0], new[2], from.0, at.w()), part(new[1], new[3], from.1, at.h()));
            for row in if columns.is_empty() { 0..0 } else { rows } {
                let i = (from.1 + row) as usize * c.w + (from.0 + columns.start) as usize;
                let of = &c.px[i..i + columns.len()];
                let to = unsafe { std::slice::from_raw_parts_mut(self.px.add(row as usize * self.room.0 + columns.start as usize), of.len()) };
                if let Some((l, r)) = renew(to, of, k) {
                    differs = differs.join(&Rect::new(columns.start + l as i32, row, columns.start + r as i32, row + 1));
                }
            }
            // Asked anew every time: Windows moves windows when a screen goes, and some programs like to arrange them.
            // The duck would be seen where nobody can take hold of it.
            let is = unsafe {
                let mut r: RECT = zeroed();
                GetWindowRect(self.hwnd, &mut r);
                Rect::from(r)
            };
            let up = self.shown.is_some();
            if up && differs.is_empty() && is == at {
                return false;
            }
            // Told a place only when it has moved: games may lose hold of the mouse when windows move.
            let moved = (is.l, is.t) != (at.l, at.t);
            let (place, corner, size) = (POINT { x: at.l, y: at.t }, POINT { x: 0, y: 0 }, SIZE { cx: at.w(), cy: at.h() });
            // A window of another size starts empty: then it needs everything.
            let part = differs.into();
            let all = !up || differs.is_empty() || (is.w(), is.h()) != (at.w(), at.h());
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let what = UPDATELAYEREDWINDOWINFO {
                cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: if moved { &place } else { null() },
                psize: &size,
                hdcSrc: self.dc,
                pptSrc: &corner,
                crKey: 0,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: if all { null() } else { &part },
            };
            let give = |what| unsafe { UpdateLayeredWindowIndirect(self.hwnd, what) != 0 };
            unsafe { GdiFlush() };
            if !give(&what) && !(self.recover() && give(&UPDATELAYEREDWINDOWINFO { prcDirty: null(), ..what })) {
                // The screen is being rebuilt. The next picture tries again, with everything.
                self.shown = None;
                return false;
            }
            self.shown = Some(at);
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
            self.shown.map(|at| is_buried(self.hwnd, &at.join(duck)))
        }

        /// (Not only when it has a picture: after Windows has refused the last one, that before it is still to be seen.)
        pub fn hide(&mut self) {
            self.shown = None;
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
    fn hands_on_only_what_is_different() {
        let of: Vec<Px> = (0..40).map(|i| [i, 2 * i, 3 * i, 200]).collect();
        let mut to = vec![0; 40];
        assert_eq!(renew(&mut to, &of, 256), Some((0, 40)));
        assert_eq!(to[5], 0xC805_0A0F);
        assert_eq!(renew(&mut to, &of, 256), None);
        let mut next = of.clone();
        (next[7], next[30]) = ([1, 1, 1, 1], [0; 4]);
        assert_eq!(renew(&mut to, &next, 256), Some((7, 31)));
        assert_eq!(renew(&mut to, &next, 256), None);
        assert_eq!(renew(&mut to, &of, 256), Some((7, 31)));
        // Fading changes all of it.
        assert_eq!(renew(&mut to, &of, 128), Some((0, 40)));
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
    fn hugs_without_fidgeting() {
        let mut h = Hug::default();
        let size = (350, 320);
        let small = Rect::new(80, 70, 270, 290);
        let fit = Rect::new(80, 64, 272, 304);
        assert_eq!(h.fit(0.0, small, size), fit);
        // A wing goes out: at once. It comes back in: not before a second has gone by, and not later than two.
        let wide = Rect { l: 40, ..small };
        assert_eq!(h.fit(0.1, wide, size).l, 32);
        let back = (2..40).map(|i| i as f64 * 0.1).find(|t| h.fit(*t, small, size).l == 80).unwrap();
        assert!((1.0..2.2).contains(&back), "{back}");
        assert_eq!(h.fit(4.1, small, size), fit);
        // Never larger than the picture, never nothing.
        assert_eq!(h.fit(9.0, Rect::new(0, 0, 350, 320), size), Rect::new(0, 0, 350, 320));
        assert!(!Hug::default().fit(0.0, Rect::default(), size).is_empty());
        // Another picture: what was seen in the last one means nothing.
        assert_eq!(h.fit(9.1, Rect::new(16, 16, 32, 32), (100, 100)), Rect::new(16, 16, 32, 32));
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
