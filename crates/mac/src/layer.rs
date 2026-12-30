//! A window without a frame that shows nothing but a picture, transparency and all.
//!
//! The picture goes to a layer of Core Animation, and the window hugs what is seen in it: in steps, so that it does not change with
//! every breath. When the duck walks it takes the window along. When the window gets another corner around a duck that stands still,
//! it gets another size as well: macOS keeps a window that changes its size in step with what is in it, but not one that only moves.
use crate::desk;
use crate::hear::{Panel, Sheet, Skin};
use crate::screens::Rect;
use crate::window::{renew, seen, wipe, Past, Sieve};
use gaga_core::canvas::{Block, Canvas, Px};
use gaga_core::glam::Vec2;
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::*;
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::NSData;
use objc2_quartz_core::CALayer;
use std::ffi::c_void;
use std::ptr::{null, null_mut};

/// The window comes in steps of so many pixels.
const STEP: i32 = 32;

/// Which window goes with which picture. (See `Hug` of the Windows shell, which has all of it but the whole points.)
#[derive(Default)]
struct Hug {
    picture: (usize, usize),
    corner: (i32, i32),
    /// Where the steps are counted from: a place on the desktop that goes along with the picture.
    from: (i32, i32),
    before: Rect,
    lately: Rect,
    turn: f64,
    /// The last window it was to be, seen from there, and how much wider it became.
    asked: Rect,
    wider: i32,
}

impl Hug {
    /// `need`: the part of the picture in which there is anything to see. The picture lies at `x`, `y` on the desktop, and may be cut
    /// off (`cut`) where a screen ends. The window begins and ends at whole points, `k` pixels each.
    fn fit(&mut self, t: f64, need: Rect, picture: (usize, usize), (x, y): (i32, i32), cut: bool, k: i32) -> Rect {
        let moved = picture == self.picture && x != self.corner.0;
        if picture == self.picture {
            self.from = (self.from.0 + x - self.corner.0, self.from.1 + y - self.corner.1);
        }
        (self.picture, self.corner) = (picture, (x, y));
        let need = if need.is_empty() { Rect::new(0, 0, 1, 1).moved(picture.0 as i32 / 2, picture.1 as i32 / 2) } else { need };
        let need = need.moved(x - self.from.0, y - self.from.1);
        let (down, up) = (|v: i32| v.div_euclid(STEP) * STEP, |v: i32| -(-v).div_euclid(STEP) * STEP);
        let need = Rect::new(down(need.l), down(need.t), up(need.r), up(need.b));
        let (last, much) = (self.before.join(&self.lately), |r: Rect| r.w() as i64 * r.h() as i64);
        if !last.meets(&need) || much(last.join(&need)) > 4 * much(need) {
            (self.before, self.lately, self.turn) = (need, need, t + 1.0);
        } else if t >= self.turn {
            (self.before, self.lately, self.turn) = (self.lately, need, t + 1.0);
        } else {
            self.lately = self.lately.join(&need);
        }
        let now = self.before.join(&self.lately);
        if now != self.asked || cut && moved {
            let was = self.asked;
            let same = (now.w(), now.h()) == (was.w(), was.h());
            let leaves = cut && moved || (now.l, now.t) != (was.l, was.t);
            // One that has another size anyway needs no more; else it takes turns.
            self.wider = if !same { 0 } else if leaves { k - self.wider } else { self.wider };
            self.asked = now;
        }
        // The picture may lie at half a point: then the window begins a little before. It is always as much larger, or it would
        // change its size with every other step.
        let at = now.moved(self.from.0, self.from.1);
        let whole = |v: i32| v.div_euclid(k) * k;
        let (l, t) = (whole(at.l), whole(at.t));
        Rect::new(l, t, l + whole(at.w() + k - 1) + k + self.wider, t + whole(at.h() + k - 1) + k)
    }
}

/// How the four bytes of a pixel lie. The colours are multiplied by the opacity either way.
#[derive(Clone, Copy)]
pub enum Order {
    /// As the duck draws: red first.
    Rgba,
    /// As the graphics card likes them best: blue first.
    Bgra,
}

/// A picture for macOS, which takes `px` and gives it back when nobody looks at it any more.
pub fn image<T: 'static>(px: Vec<T>, w: usize, h: usize, order: Order) -> Option<CFRetained<CGImage>> {
    let bytes = size_of_val(&px[..]);
    if w == 0 || h == 0 || bytes != w * h * 4 {
        return None;
    }
    unsafe extern "C-unwind" fn done<T>(info: *mut c_void, _: std::ptr::NonNull<c_void>, _: usize) {
        drop(unsafe { Box::from_raw(info as *mut Vec<T>) });
    }
    let how = match order {
        Order::Rgba => CGBitmapInfo(CGImageAlphaInfo::PremultipliedLast.0),
        Order::Bgra => CGBitmapInfo(CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0),
    };
    unsafe {
        let space = CGColorSpace::with_name(Some(kCGColorSpaceSRGB))?;
        let data = px.as_ptr() as *const c_void;
        let info = Box::into_raw(Box::new(px)) as *mut c_void;
        let Some(from) = CGDataProvider::with_data(info, data, bytes, Some(done::<T>)) else {
            drop(Box::from_raw(info as *mut Vec<T>));
            return None;
        };
        CGImage::new(w, h, 8, 32, w * 4, Some(&space), how, Some(&from), null(), true, CGColorRenderingIntent::RenderingIntentDefault)
    }
}
/// The same out of what the duck has drawn.
pub fn image_of(c: &Canvas) -> Option<CFRetained<CGImage>> {
    image::<Px>(c.px.to_vec(), c.w, c.h, Order::Rgba)
}
/// The same for AppKit, so many points wide and high.
pub fn picture(c: &Canvas, wide: f64, high: f64) -> Option<Retained<NSImage>> {
    Some(NSImage::initWithCGImage_size(NSImage::alloc(), &*image_of(c)?, CGSize::new(wide, high)))
}
/// Out of a file that is part of the program.
pub fn picture_in(file: &[u8], size: f64) -> Option<Retained<NSImage>> {
    let i = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(file))?;
    i.setSize(CGSize::new(size, size));
    Some(i)
}

pub struct Layer {
    pub panel: Retained<Panel>,
    pic: Retained<CALayer>,
    /// What the window shows, blue first, in rows without gaps; and its place on the desktop. None: not up.
    pub px: Vec<u32>,
    pub shown: Option<Rect>,
    hug: Hug,
    seen: Rect,
    look: f64,
    last: ((i32, i32), u32, (usize, usize)),
    fine: i32,
    sieve: Sieve,
    /// Clicks go to the program behind.
    pub past: bool,
}

impl Layer {
    /// `air`: lies above, and lets every click through.
    pub fn new(mtm: MainThreadMarker, air: bool) -> Self {
        let panel = Panel::new(mtm, false);
        // (A click brings a window in front of those of its own height: so `air` is a little higher.)
        panel.setLevel(NSFloatingWindowLevel + air as isize);
        panel.setIgnoresMouseEvents(true);
        Self::with(panel, &Skin::new(mtm))
    }
    /// One for the menu: above the duck, the Dock and the menu bar, and where a program has the screen for itself as well. It always
    /// gets the clicks.
    pub fn sheet(mtm: MainThreadMarker) -> Self {
        let panel = Panel::new(mtm, false);
        panel.setLevel(NSPopUpMenuWindowLevel);
        panel.setCollectionBehavior(panel.collectionBehavior() | NSWindowCollectionBehavior::FullScreenAuxiliary);
        panel.setIgnoresMouseEvents(false);
        Self::with(panel, &Sheet::new(mtm))
    }
    fn with(panel: Retained<Panel>, view: &NSView) -> Self {
        // The layer of the view belongs to AppKit, this one in it to us.
        view.setWantsLayer(true);
        let pic = CALayer::new();
        pic.setAnchorPoint(CGPoint::new(0.0, 0.0));
        pic.setPosition(CGPoint::new(0.0, 0.0));
        pic.setOpaque(false);
        panel.setContentView(Some(view));
        Layer {
            panel, pic, px: Vec::new(), shown: None, hug: Hug::default(), seen: Rect::default(), look: 0.0,
            last: ((0, 0), 0, (0, 0)), fine: 0, sieve: Sieve::default(), past: true,
        }
    }

    /// Shows a picture that belongs at `x`, `y` on the desktop. `new`: the block of it that may be another one than in the last;
    /// `cut`: it may be cut off at the side of the screen; `strength`: 1 as drawn, 0 not to be seen. Call it between the beginning
    /// and the end of a CATransaction.
    pub fn show(&mut self, t: f64, c: &Canvas, new: Block, (x, y): (i32, i32), cut: bool, strength: f32) {
        let k = desk::fine();
        if std::mem::replace(&mut self.fine, k) != k {
            (self.hug, self.look) = (Hug::default(), 0.0);
        }
        let new = [0, 1, 2, 3].map(|i| new[i].min([c.w, c.h][i % 2]));
        if new[2] - new[0] == c.w && new[3] - new[1] == c.h || t >= self.look {
            (self.seen, self.look) = (seen(c, [0, 0, c.w, c.h]), t + 1.0);
        } else {
            self.seen = self.seen.join(&seen(c, new));
        }
        let at = self.hug.fit(t, self.seen, (c.w, c.h), (x, y), cut, k);
        self.put(at, c, new, (x, y), (strength.clamp(0.0, 1.0) * 256.0) as u32);
    }
    /// The same for one that is another picture every time, and whose window is as large as that.
    pub fn show_whole(&mut self, c: &Canvas, (x, y): (i32, i32)) {
        let k = desk::fine();
        let (down, up) = (|v: i32| v.div_euclid(k) * k, |v: i32| (v + k - 1).div_euclid(k) * k);
        let at = Rect::new(down(x), down(y), up(x + c.w as i32), up(y + c.h as i32));
        self.put(at, c, [0, 0, c.w, c.h], (x, y), 256);
    }

    fn put(&mut self, at: Rect, c: &Canvas, new: Block, (x, y): (i32, i32), strength: u32) {
        let k = desk::fine();
        let differs = self.fill(at, c, new, (x, y), strength);
        let up = self.shown.is_some();
        // (AppKit makes its layer when it thinks fit, and may make another one.)
        if !up {
            if let Some(l) = self.panel.contentView().and_then(|v| v.layer()) {
                l.addSublayer(&self.pic);
            }
        }
        if differs || !up {
            if let Some(i) = image(self.px.clone(), at.w() as usize, at.h() as usize, Order::Bgra) {
                self.pic.setContentsScale(k as f64);
                self.pic.setBounds(CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(at.w() as f64 / k as f64, at.h() as f64 / k as f64)));
                let i: &CGImage = &i;
                let i: &objc2::runtime::AnyObject = i.as_ref();
                unsafe { self.pic.setContents(Some(i)) };
            }
        }
        // Asked anew every time: macOS moves windows when a screen goes.
        let place = desk::frame(at);
        if self.panel.frame() != place {
            self.panel.setFrame_display(place, false);
        }
        self.shown = Some(at);
        if !up {
            self.panel.orderFrontRegardless();
        }
    }

    /// Brings our pixels up to date. Returns whether any of them has changed.
    fn fill(&mut self, at: Rect, c: &Canvas, new: Block, (x, y): (i32, i32), k: u32) -> bool {
        let (w, h) = (at.w() as usize, at.h() as usize);
        let (from, size) = ((at.l - x, at.t - y), (c.w, c.h));
        let anew = self.px.len() != w * h || self.shown.is_none_or(|s| (s.w(), s.h()) != (at.w(), at.h()));
        if anew {
            self.px.clear();
            self.px.resize(w * h, 0);
        }
        let whole = anew || self.last != (from, k, size);
        self.last = (from, k, size);
        // Columns and rows of the window with a picture behind them, and those of them in which it may be another one than there is.
        let part = |lo: usize, hi: usize, from: i32, size: i32| (lo as i32 - from).clamp(0, size) as usize..(hi as i32 - from).clamp(0, size) as usize;
        let [l, t, r, b] = if whole { [0, 0, c.w, c.h] } else { new };
        let (columns, rows) = (part(l, r, from.0, at.w()), part(t, b, from.1, at.h()));
        let mut differs = anew;
        for y in if whole { 0..h } else { rows.clone() } {
            let to = &mut self.px[y * w..][..w];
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

    pub fn hide(&mut self) {
        if self.shown.take().is_some() || self.panel.isVisible() {
            self.panel.orderOut(None);
            self.hug = Hug::default();
        }
    }

    /// The same, and what it has shown is given back: the menu is open for seconds, and large.
    pub fn forget(&mut self) {
        if self.shown.is_some() {
            self.hide();
            self.px = Vec::new();
            unsafe { self.pic.setContents(None) };
        }
    }

    /// Is there anything of the picture at this place of the desktop?
    pub fn holds(&self, p: Vec2) -> bool {
        let Some(at) = self.shown else { return false };
        let (x, y) = (p.x.floor() as i32, p.y.floor() as i32);
        x >= at.l && x < at.r && y >= at.t && y < at.b && self.px[((y - at.t) * at.w() + x - at.l) as usize] >> 24 != 0
    }
    /// How far a place is from the window.
    pub fn off(&self, p: Vec2) -> f32 {
        self.shown.map_or(f32::MAX, |r| p.distance(p.clamp(Vec2::new(r.l as f32, r.t as f32), Vec2::new(r.r as f32, r.b as f32))))
    }

    pub fn let_through(&mut self, why: Past, yes: bool) {
        self.sieve.set(why, yes);
    }
    pub fn sieved(&self) -> bool {
        self.sieve.any()
    }
    /// From now on clicks go to the program behind, or come to us.
    pub fn pass(&mut self, yes: bool) {
        if std::mem::replace(&mut self.past, yes) != yes {
            self.panel.setIgnoresMouseEvents(yes);
        }
    }
}

/// What a window of ours looks like on the screen, as macOS itself has put it together: that needs no leave, for it is ours. The
/// function has gone from the headers, so it is looked up. None: this macOS does not have it any more.
pub fn photograph(panel: &NSPanel) -> Option<CFRetained<CGImage>> {
    type Take = unsafe extern "C-unwind" fn(CGRect, u32, u32, u32) -> *mut CGImage;
    let f = unsafe { dlsym(DEFAULT, c"CGWindowListCreateImage".as_ptr()) };
    if f.is_null() {
        return None;
    }
    let take: Take = unsafe { std::mem::transmute(f) };
    // No rectangle: the window's own. 8: this window alone. 1 | 8: without its frame, as fine as it is.
    let none = CGRect::new(CGPoint::new(f64::INFINITY, f64::INFINITY), CGSize::new(0.0, 0.0));
    let i = unsafe { take(none, 8, panel.windowNumber() as u32, 1 | 8) };
    std::ptr::NonNull::new(i).map(|i| unsafe { CFRetained::from_raw(i) })
}

extern "C" {
    pub fn dlsym(from: *mut c_void, name: *const std::ffi::c_char) -> *mut c_void;
    pub fn dlopen(name: *const std::ffi::c_char, how: i32) -> *mut c_void;
}
/// RTLD_DEFAULT: wherever it is.
pub const DEFAULT: *mut c_void = null_mut::<c_void>().wrapping_byte_sub(2);
