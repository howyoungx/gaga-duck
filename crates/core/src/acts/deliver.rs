//! Two chicks bring what they have bought.
use super::Act;
use crate::pet::Pet;

/// Thing `no` has just been paid for, and is its own already.
pub(crate) fn brings(_p: &mut Pet, _no: u8) -> Option<Box<dyn Act>> {
    None
}
/// It has nothing else to do, and somebody is there (`grow::due`).
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
