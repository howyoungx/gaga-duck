//! What goes to the pond's server and comes back from it (docs/town/池塘.md): numbers and nothing else. The first one says what it is.
//! The same number means the same thing both ways; what comes back also says who, and when.
use crate::dress::THINGS;
use crate::grow::Stage;
use crate::town::card::Card;
use crate::town::words;

/// Version of all this.
pub const V: i32 = 1;

pub const CLOCK: i32 = 0;
pub const HELLO: i32 = 1;
pub const WALK: i32 = 2;
pub const ACT: i32 = 3;
pub const SAY: i32 = 4;
pub const PULL: i32 = 5;
pub const DROP: i32 = 6;
pub const CORN: i32 = 7;
pub const GRAB: i32 = 8;
pub const ROPE: i32 = 9;
pub const TRIP: i32 = 10;
pub const HERE: i32 = 11;
pub const GONE: i32 = 12;

/// The pond, in hundredths of a duck unit: so wide, and so far from its far side (0) to the near one.
pub const WIDE: i32 = 1000;
pub const DEEP: i32 = 800;
/// So far a cheek is drawn at most, in the same.
pub const FAR: i32 = 60;
/// Hundredths of a duck unit in a second.
pub const SPEED: f32 = 220.0;

/// A whole number in this range, or this is no message at all.
pub fn whole(v: f64, from: i32, to: i32) -> Option<i32> {
    (v.fract() == 0.0 && v >= from as f64 && v <= to as f64).then_some(v as i32)
}

/// How a duck looks, as seven numbers: what kind (words::SPECIES; 0: one that we do not know), its name, what it wears (from 1; 0: nothing),
/// how old it is, its temper.
pub fn look(c: &Card) -> [i32; 6] {
    [c.species as i32, c.name[0] as i32, c.name[1] as i32, c.wear as i32, c.stage as i32, c.temper as i32]
}
pub fn card(n: &[f64]) -> Option<Card> {
    let [species, a, b, wear, stage, temper] = n else { return None };
    Some(Card {
        species: whole(*species, 0, words::SPECIES.len() as i32 - 1)? as u8,
        name: [whole(*a, 0, words::FIRST.len() as i32 - 1)? as u16, whole(*b, 0, words::SECOND.len() as i32 - 1)? as u16],
        wear: whole(*wear, 0, THINGS.len() as i32)? as u8,
        stage: [Stage::Fluff, Stage::Lanky, Stage::Grown][whole(*stage, 0, 2)? as usize],
        temper: whole(*temper, 0, 6)? as u8,
        can: 0,
        door: 0,
        visit: 0,
    })
}
