//! The pointer over the duck: a little hand, open while there is something to take hold of, shut while it holds it.
use crate::hand::hand;
use crate::layer::picture;
use objc2::rc::Retained;
use objc2::AnyThread;
use objc2_app_kit::NSCursor;
use objc2_foundation::NSPoint;

/// Points. (Who wants larger pointers has told macOS, and that makes ours larger as well.)
const SIZE: usize = 32;

#[derive(Default)]
pub struct Paw {
    /// Open and shut.
    made: [Option<Retained<NSCursor>>; 2],
}

impl Paw {
    pub fn show(&mut self, shut: bool) {
        let c = self.made[shut as usize].get_or_insert_with(|| make(shut).unwrap_or_else(NSCursor::pointingHandCursor));
        c.set();
    }
}

fn make(shut: bool) -> Option<Retained<NSCursor>> {
    // Twice as fine, for Retina screens.
    let (c, tip) = hand(2 * SIZE, shut);
    let p = picture(&c, SIZE as f64, SIZE as f64)?;
    Some(NSCursor::initWithImage_hotSpot(NSCursor::alloc(), &p, NSPoint::new(tip[0] as f64 / 2.0, tip[1] as f64 / 2.0)))
}
