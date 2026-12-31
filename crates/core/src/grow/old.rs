//! Old accounts: which page of its diary it brings up again, and what it says to that. What it has told
//! already is in `Grow::told`: the day it did so last, and the days of the last eight pages.
use super::Says;
use crate::acts::Act;
use crate::pet::Pet;

/// Sheet 81 is done: now and then it settles an old account.
pub const READY: bool = false;

/// It stands about, and somebody is there (`grow::due`).
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}

pub const SAYS: Says = &[];
