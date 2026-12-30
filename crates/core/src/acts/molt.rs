//! It gets out of its fluff, and is a size bigger; and the little mishaps of somebody that nothing fits.
use super::Act;
use crate::pet::Pet;

/// It has nothing else to do, and somebody is there (`grow::due`). While `Grow::young`: `up` has reached LANKY or GROWN, and `stage` has
/// not. Only the act itself moves `stage` (and at the end `young`): photograph, diary and shell follow from that by themselves.
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
