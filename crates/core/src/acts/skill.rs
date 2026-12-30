//! What it has learned at school, and performs. It is there as soon as `together::school::READY` is.
use super::Act;
use crate::grow::Says;
use crate::pet::Pet;

/// By itself, now and then (`big::pick`): it throws its own dice for that, and only if it has learned something.
pub(crate) fn plays(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
/// People would like to see it.
pub(crate) fn shows(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
/// There is something to show: only then the menu has a line for that.
pub fn learned(p: &Pet) -> bool {
    p.memory.grow.class >= 4
}

/// What it says at school stands in the `DEED` of that.
pub const SAYS: Says = &[];
