//! What stands in its diary. Not the words are kept, but the day, what has happened, and how often:
//! the words come from its number and the day, so the same page always reads the same.
use super::Page;

/// What it has written on that day. `id`: `Grow::id`.
pub fn text(_page: &Page, _id: u64) -> String {
    String::new()
}
