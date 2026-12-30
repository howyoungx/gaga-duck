//! The pointer over the duck: a little hand, open while there is something to take hold of, shut while it holds it.
use gaga_core::canvas::{capsule, circle, ink, melt, Canvas, Coat};
use gaga_core::glam::Vec2;

/// All places are in a field of 32 by 32, as large as a pointer is at 100%. This is the one that points: what lies there
/// is seen between the open fingers, and is taken by their tips.
const TIP: Vec2 = v(7.6, 14.2);
const LINE: u32 = 0x8A5532;

const fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A finger: knuckle, joint and tip, first of the open hand, then of the one that is shut; and how thick it is.
type Finger = ([[Vec2; 3]; 2], f32);

/// The small one, the middle one, the index finger, the thumb.
const FINGERS: [Finger; 4] = [
    ([[v(23.6, 17.0), v(25.2, 13.2), v(26.4, 10.0)], [v(24.0, 18.4), v(25.3, 16.6), v(25.4, 16.4)]], 2.9),
    ([[v(19.8, 15.0), v(19.6, 9.8), v(19.4, 5.4)], [v(20.2, 15.6), v(20.8, 12.6), v(20.8, 12.4)]], 3.1),
    ([[v(15.8, 16.4), v(12.8, 11.2), v(10.4, 6.8)], [v(15.6, 13.8), v(12.4, 10.8), v(8.2, 12.2)]], 3.0),
    ([[v(15.2, 21.8), v(10.4, 20.8), v(6.2, 18.8)], [v(15.6, 21.4), v(11.2, 19.6), v(8.0, 16.6)]], 2.9),
];
/// Where the shut fingers lie side by side.
const FOLDS: [[Vec2; 3]; 3] = [
    [v(24.0, 13.2), v(23.3, 15.2), v(23.0, 17.6)],
    [v(17.5, 10.8), v(17.7, 13.2), v(18.1, 16.0)],
    [v(5.0, 14.3), v(9.0, 14.6), v(12.8, 15.7)],
];

/// The hand, `size` pixels wide and high, and the pixel that points.
pub fn hand(size: usize, shut: bool) -> (Canvas, [usize; 2]) {
    let (k, mid) = (size as f32 / 32.0, v(16.0, 16.0));
    let line = |p: Vec2, j: &[Vec2; 3], r: f32| melt(capsule(p, j[0], j[1], r), capsule(p, j[1], j[2], r), 0.3 * r);
    let palm = |p: Vec2| {
        let d = melt(circle(p - v(19.4, 20.4), 7.2), circle(p - v(20.4, 23.0), 6.0), 3.0);
        // Nothing is to be seen through the shut hand.
        if shut { d.min(circle(p - v(13.0, 15.6), 4.0)) } else { d }
    };
    let whole = |p: Vec2| FINGERS.iter().fold(palm(p), |d, (j, r)| melt(d, line(p, &j[shut as usize], *r), 1.4));
    let mut c = Canvas::new(size, size);
    let coat = Coat { top: 0xFFFDF7, low: 0xFFE6C9, rim: ink(LINE, 1.0), wide: 1.1 * k, soft: 1.6 * k, shade: 0.45 };
    c.thing(mid * k, mid * k, &coat, 1.0, |p| (whole(p / k + mid) * k, 0.0));
    for f in FOLDS.iter().filter(|_| shut) {
        c.shape(mid * k, 16.0 * k, ink(LINE, 0.9), |p| line(p / k + mid, f, 0.45) * k);
    }
    (c, [TIP.x, TIP.y].map(|v| (v * k) as usize))
}

#[cfg(windows)]
pub use pointer::Paw;

#[cfg(windows)]
mod pointer {
    use super::hand;
    use crate::wide;
    use gaga_core::canvas::unpremultiply;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// The hands as Windows has them. Each belongs to us alone: the pointers of the system stay what they are.
    #[derive(Default)]
    pub struct Paw {
        /// How large people want their pointers, at 100%.
        wish: u32,
        /// Open and shut, in the sizes that were needed last.
        made: Vec<(usize, [HCURSOR; 2])>,
    }

    impl Paw {
        /// Who sees badly may have chosen larger pointers in the settings of Windows. Ours should not be lost then.
        pub fn ask(&mut self) {
            let (mut v, mut n) = (0u32, 4);
            let ok = unsafe { RegGetValueW(HKEY_CURRENT_USER, wide(r"Control Panel\Cursors").as_ptr(), wide("CursorBaseSize").as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as _, &mut n) };
            self.wish = if ok == ERROR_SUCCESS { v } else { 0 };
        }

        /// `scale`: that of the screen.
        pub fn show(&mut self, shut: bool, scale: f32) {
            let size = ((self.wish.max(32) as f32 * scale) as usize).min(256);
            if self.made.iter().all(|m| m.0 != size) {
                self.made.push((size, [false, true].map(|s| make(size, s))));
            }
            let own = self.made.iter().find(|m| m.0 == size).map(|m| m.1[shut as usize]).filter(|c| !c.is_null());
            unsafe { SetCursor(own.unwrap_or_else(|| LoadCursorW(null_mut(), IDC_HAND))) };
            // Two screens may differ in scale, so two sizes are kept. An older one is given back, now that it is not the
            // one to be seen any more.
            if self.made.len() > 2 {
                for c in self.made.remove(0).1 {
                    unsafe { DestroyCursor(c) };
                }
            }
        }
    }

    fn make(size: usize, shut: bool) -> HCURSOR {
        let (c, tip) = hand(size, shut);
        let mut px = vec![[0; 4]; c.px.len()];
        unpremultiply(&c.px, &mut px);
        px.iter_mut().for_each(|p| p.swap(0, 2));
        // A second picture of one bit for each pixel tells what to leave out, for those who do not understand alpha:
        // old screens, and some programs that show the desktop elsewhere.
        let row = size.next_multiple_of(16) / 8;
        let mut out = vec![0u8; row * size];
        for (i, _) in px.iter().enumerate().filter(|(_, p)| p[3] < 128) {
            out[i / size * row + i % size / 8] |= 0x80 >> (i % size % 8);
        }
        let n = size as i32;
        unsafe {
            let i = ICONINFO {
                fIcon: 0,
                xHotspot: tip[0] as u32,
                yHotspot: tip[1] as u32,
                hbmMask: CreateBitmap(n, n, 1, 1, out.as_ptr() as _),
                hbmColor: CreateBitmap(n, n, 1, 32, px.as_ptr() as _),
            };
            let cursor = CreateIconIndirect(&i);
            DeleteObject(i.hbmMask as _);
            DeleteObject(i.hbmColor as _);
            cursor
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_what_it_points_at() {
        for size in [32, 40, 48, 64, 96] {
            let (open, shut) = (hand(size, false), hand(size, true));
            let at = |h: &(Canvas, [usize; 2])| h.0.px[h.1[1] * size + h.1[0]][3];
            assert_eq!(open.1, shut.1);
            // Seen between the fingers, then between their tips.
            assert!(at(&open) < 60 && at(&shut) == 255, "{size}: {} {}", at(&open), at(&shut));
        }
    }

    #[test]
    fn nothing_is_cut_off() {
        for (size, shut) in [(32, false), (32, true), (48, false), (64, true)] {
            let (c, _) = hand(size, shut);
            let edge = |i: usize| i % size == 0 || i % size == size - 1 || i / size == 0 || i / size == size - 1;
            // No more than a breath of its shade.
            let most = (0..size * size).filter(|i| edge(*i)).map(|i| c.px[i][3]).max();
            assert!(most < Some(30), "{size} {shut}: {most:?}");
        }
    }
}
