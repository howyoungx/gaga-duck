//! Places on the desktop. macOS counts in points from the lower left corner of the main screen, upwards; the duck counts in
//! pixels from its upper left corner, downwards, as on Windows. Nobody else needs to know: all places go through here.
//!
//! A point has as many pixels as on the finest screen there is (2 with a Retina one). So the desktop is one plain sheet, however
//! different its screens are, and on a coarse screen beside a fine one the picture is made smaller by macOS, which looks good.
use crate::screens::{Rect, Screen};
use gaga_core::glam::Vec2;
use gaga_core::pet::Area;
use objc2::runtime::NSObjectProtocol;
use objc2::{sel, MainThreadMarker};
use objc2_app_kit::{NSEvent, NSScreen};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{NSPoint, NSRect, NSSize};
use std::cell::Cell;

thread_local! {
    /// The height of the main screen in points, and pixels to a point.
    static SHEET: Cell<(f64, f64)> = const { Cell::new((0.0, 1.0)) };
}

/// Pixels to a point.
pub fn fine() -> i32 {
    SHEET.get().1 as i32
}
fn sheet() -> (f64, f64) {
    SHEET.get()
}

/// A place as AppKit tells it.
pub fn spot(p: NSPoint) -> Vec2 {
    let (h, k) = sheet();
    Vec2::new((p.x * k) as f32, ((h - p.y) * k) as f32)
}
/// A place as Core Graphics tells it: that counts from the top as we do.
pub fn spot_below(p: CGPoint) -> Vec2 {
    let k = sheet().1;
    Vec2::new((p.x * k) as f32, (p.y * k) as f32)
}
/// Where the mouse is now.
pub fn pointer() -> Vec2 {
    spot(NSEvent::mouseLocation())
}
/// Our place as AppKit wants it.
pub fn point(p: Vec2) -> NSPoint {
    let (h, k) = sheet();
    NSPoint::new(p.x as f64 / k, h - p.y as f64 / k)
}
pub fn frame(r: Rect) -> NSRect {
    let (h, k) = sheet();
    NSRect::new(NSPoint::new(r.l as f64 / k, h - r.b as f64 / k), NSSize::new(r.w() as f64 / k, r.h() as f64 / k))
}
pub fn rect(r: NSRect) -> Rect {
    let (h, k) = sheet();
    let v = |v: f64| (v * k).round() as i32;
    Rect::new(v(r.origin.x), v(h - r.origin.y - r.size.height), v(r.origin.x + r.size.width), v(h - r.origin.y))
}
/// The same for places as Core Graphics tells them.
pub fn rect_below(r: NSRect) -> Rect {
    let k = sheet().1;
    let v = |v: f64| (v * k).round() as i32;
    Rect::new(v(r.origin.x), v(r.origin.y), v(r.origin.x + r.size.width), v(r.origin.y + r.size.height))
}

/// All screens, the one with the menu bar first; from then on places are counted as they are now. Empty while macOS is
/// rearranging them. (`Screen::clear` is the screen without the strip beside a camera: films in full screen leave that out.)
pub fn screens(mtm: MainThreadMarker) -> Vec<Screen> {
    let all = NSScreen::screens(mtm).to_vec();
    let Some(main) = all.first().map(|s| s.frame()).filter(|f| f.size.width > 0.0 && f.size.height > 0.0) else { return Vec::new() };
    let k = all.iter().map(|s| s.backingScaleFactor()).fold(1.0, f64::max).round();
    SHEET.set((main.size.height, k));
    let mut names: Vec<String> = Vec::new();
    all.iter()
        .map(|s| {
            let (full, free) = (rect(s.frame()), rect(s.visibleFrame()));
            let mut clear = full;
            // (Known since macOS 12.)
            if s.respondsToSelector(sel!(safeAreaInsets)) {
                clear.t += (s.safeAreaInsets().top * k).round() as i32;
            }
            // Two of the same make have the same name.
            let own = s.localizedName().to_string();
            let same = names.iter().filter(|n| **n == own).count();
            names.push(own.clone());
            let name = if same > 0 { format!("{own} {}", same + 1) } else { own };
            let area = Area { x: free.l as f32, y: free.t as f32, w: free.w() as f32, h: free.h() as f32, scale: k as f32 };
            Screen { name, full, clear, area }
        })
        .collect()
}
