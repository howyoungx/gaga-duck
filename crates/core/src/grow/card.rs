//! Photographs of days gone by, and its card.
use crate::pet::Pet;

/// One picture of its album: the same as `Moment`, for a photograph is made anew whenever somebody looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub kind: u16,
    pub day: u32,
    pub wear: u8,
    pub stage: u8,
}
impl From<super::Moment> for Shot {
    fn from(m: super::Moment) -> Shot {
        Shot { kind: m.kind, day: m.day, wear: m.wear, stage: m.stage }
    }
}

/// In every step: if an act waits for a photograph (`Desk::wants`), it is drawn now, and lies in `Desk::print` before the next one.
pub(crate) fn develops(_p: &mut Pet) {}

/// Its card as words, for whoever wants to visit it one day: "gaga-card 1", a line for each thing, "end".
pub fn text(_p: &Pet) -> String {
    String::new()
}
/// What stands on the card of somebody else.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    pub id: u64,
    pub stage: u8,
    pub days: u32,
    pub nature: u8,
    pub traits: [u32; 3],
    pub class: u8,
    pub wear: u8,
    pub set: Vec<u8>,
    pub made: u32,
}
/// None: that is no card. What cannot be is as good as missing.
pub fn read(_text: &str) -> Option<Card> {
    None
}
