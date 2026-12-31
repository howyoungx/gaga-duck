//! What it has become shows in what it does by itself: which one it is most, how much so, and what that changes.
//! It is worked out from what they have done together (`super::nature`); only the day it became that one is kept (`Grow::temper`).
use super::Says;
use crate::acts::Act;
use crate::memory::Memory;
use crate::pet::Pet;

/// Sheet 81 is done: people can see what it is like.
pub const READY: bool = false;

/// Is it time for its little habit? It throws its own dice for that (`gesture::small`).
pub(crate) fn habit(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
/// So many times as often as anybody else it does that: a gesture (acts/gesture.rs) or a little film (acts/big).
pub(crate) fn leans(_m: &Memory, _name: &str) -> f32 {
    1.0
}
/// It would say something by itself now (`brain::next`). True: it has, and that was about what it is like.
pub(crate) fn talks(_p: &mut Pet) -> bool {
    false
}
/// It stands about, and somebody is there (`grow::due`): it has become another one, say.
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}

pub const SAYS: Says = &[];
