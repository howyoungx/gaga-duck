//! The other side of the reeds: its door plate, whoever has been to see it, and how others get at it (docs/architecture.md,
//! "成长和串门的骨架"). The duck's own accounts are kept in grow/, and nothing that comes from outside touches them.
//!
//! What comes in here has been written by somebody else, or by nobody knows whom. There is one way in, `Pet::mail`; behind it there are
//! only numbers.
//!
//! | part | its files | its switch |
//! |---|---|---|
//! | plate, book of guests, little presents | here, words.rs, acts/plate.rs, acts/guests.rs, props/gifts.rs | `READY` |
//! | somebody comes to see it | acts/visit/, guest.rs | `acts::visit::READY` |
//! | the link, and the slip that comes back | card.rs, acts/post.rs, site/town.js | `acts::post::READY` |
//! | many ducks in one pond, on a page of its own | tang/, crates/web/src/tang.rs, site/tang.html, pond/ | none: nothing in here leads there |
//! | other programs on this computer call it | claw.rs, acts/claw.rs, crates/win/src/claw.rs | `claw::READY` |
use crate::acts::{guests, plate, post, visit, Act};
use crate::menu::id;
use crate::pet::{Ask, Pet};
use crate::util::Rng;
use card::{Card, Paper, Slip};

pub mod card;
#[cfg(not(target_arch = "wasm32"))]
pub mod claw;
pub mod guest;
pub mod json;
pub mod tang;
pub mod words;

/// Sheet 85 is done: its plate, the book of its guests and their presents are in the menu.
pub const READY: bool = true;

/// Where the links go that people send each other.
pub const PAGE: &str = "https://nm-technology.com/gaga/";

/// Longest lists: guests, visits of its own that have not been answered, doors that stay shut to it.
pub const GUESTS: usize = 20;
pub const SENT: usize = 8;
pub const SHUT: usize = 16;

/// What it remembers of all this (kept on disk in the lines `x.town`, `x.sent`, `x.shut`, `x.guest`). `Default`: it has no plate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Town {
    /// Which of words::FIRST and SECOND.
    pub name: [u16; 2],
    /// Its plate hangs with the right side to the front: neighbours may come.
    pub open: bool,
    /// The number at its door (card.rs, `letters`). 0: it has no plate yet.
    pub door: u32,
    /// The day (mood::today) on which a neighbour came last.
    pub day: u32,
    /// The visits it has been sent on, the oldest first; and the doors whose pets are not let in any more.
    pub sent: Vec<u32>,
    pub shut: Vec<u32>,
    /// Who has been here, the last one at the end.
    pub guests: Vec<Visitor>,
}

/// A line of its book of guests. The numbers are those of a `Card`, and may be beyond every list that we know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visitor {
    pub day: u32,
    pub species: u8,
    pub name: [u16; 2],
    pub wear: u8,
    pub stage: u8,
    pub temper: u8,
    /// What it has left here: 1 + which of words::GIFTS; 0: nothing.
    pub gift: u8,
    pub door: u32,
}

impl Town {
    pub fn hung(&self) -> bool {
        self.door > 0 && self.open
    }
    /// Another name, and another number: nobody knows it any more. (That has nothing to do with `Grow::id`.)
    pub fn names(&mut self, name: [u16; 2], rng: &mut Rng) {
        (self.name, self.open) = (name, true);
        // (The first few belong to the neighbours: acts/visit/boxed.rs.)
        self.door = number(rng, card::DOOR).max(100);
    }
    /// A line for its book. Whoever has been here before has only one.
    pub fn notes(&mut self, v: Visitor) {
        self.guests.retain(|g| v.door == 0 || g.door != v.door);
        self.guests.push(v);
        let many = self.guests.len().saturating_sub(GUESTS);
        self.guests.drain(..many);
    }
    /// Its door is shut to that one from now on; or it is not any more.
    pub fn shuts(&mut self, door: u32) {
        if door == 0 {
            return;
        }
        if let Some(i) = self.shut.iter().position(|d| *d == door) {
            self.shut.remove(i);
            return;
        }
        if self.shut.len() >= SHUT {
            self.shut.remove(0);
        }
        self.shut.push(door);
    }
    fn sends(&mut self, visit: u32) {
        if self.sent.len() >= SENT {
            self.sent.remove(0);
        }
        self.sent.push(visit);
    }
    /// What it writes to disk: the name of each line, and its numbers.
    pub(crate) fn rows(&self) -> Vec<(&'static str, Vec<u32>)> {
        let mut o = Vec::new();
        if self.door > 0 || self.day > 0 {
            o.push(("x.town", vec![self.name[0] as u32, self.name[1] as u32, self.open as u32, self.door, self.day]));
        }
        o.extend([("x.sent", &self.sent), ("x.shut", &self.shut)].into_iter().filter(|q| !q.1.is_empty()).map(|(k, all)| (k, all.clone())));
        o.extend(self.guests.iter().map(|g| {
            ("x.guest", vec![g.day, g.species as u32, g.name[0] as u32, g.name[1] as u32, g.wear as u32, g.stage as u32, g.temper as u32, g.gift as u32, g.door])
        }));
        o
    }
    /// Such a line has been read. False: it is none of these. (With one number wrong in it, it is as good as none.)
    pub(crate) fn takes(&mut self, name: &str, n: &[u32]) -> bool {
        let (doors, visits, days) = (card::most(card::DOOR), card::most(card::VISIT), 1_000_000);
        match (name, n) {
            ("x.town", &[a, b, open, door, day]) => {
                if a <= 9999 && b <= 9999 && open <= (door > 0) as u32 && door <= doors && day <= days {
                    (self.name, self.open, self.door, self.day) = ([a as u16, b as u16], open == 1, door, day);
                }
            }
            ("x.sent", all) if all.len() <= SENT && all.iter().all(|v| (1..=visits).contains(v)) => self.sent = all.to_vec(),
            ("x.shut", all) if all.len() <= SHUT && all.iter().all(|d| (1..=doors).contains(d)) => self.shut = all.to_vec(),
            ("x.guest", &[day, species, a, b, wear, stage, temper, gift, door]) => {
                if day <= days && [species, wear, temper, gift].iter().all(|k| *k <= 255) && a <= 9999 && b <= 9999 && stage <= 2 && door <= doors && self.guests.len() < GUESTS {
                    let [species, wear, stage, temper, gift] = [species, wear, stage, temper, gift].map(|k| k as u8);
                    self.guests.push(Visitor { day, species, name: [a as u16, b as u16], wear, stage, temper, gift, door });
                }
            }
            ("x.town" | "x.sent" | "x.shut" | "x.guest", _) => {}
            _ => return false,
        }
        true
    }
}

fn number(rng: &mut Rng, long: usize) -> u32 {
    1 + rng.next() % card::most(long)
}

/// What has become of it (`Pet::mail`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mail {
    /// Somebody comes in. Its own slip has come back.
    Card,
    Slip,
    /// Nothing happens: it was not for us, or this is not the moment.
    Shut,
}

/// It stands about, somebody is there, and there is nothing else (`brain::urge`).
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    if visit::READY { visit::due(p) } else { None }
}
/// Is what this line of the menu stands for there already?
pub fn ready(line: u32) -> bool {
    match line {
        id::PLATE | id::NAME | id::GUESTS | id::GUEST..=id::LAST_GUEST => READY,
        id::KNOCK | id::HOME => visit::READY,
        id::SEND | id::REPLY => post::READY,
        _ => false,
    }
}
/// Can other programs call it here at all, if people let them?
pub fn claws(p: &Pet) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    let ready = claw::READY;
    #[cfg(target_arch = "wasm32")]
    let ready = false;
    ready && p.can_claw
}
/// People have just let them, or do not any more (`Settings::claw`).
pub(crate) fn clawed(_p: &mut Pet) {
    #[cfg(not(target_arch = "wasm32"))]
    claw::turned(_p);
}
/// They have chosen a line that it has to get up for (`Wish::Town`).
pub(crate) fn grant(p: &mut Pet, line: u32) -> Option<Box<dyn Act>> {
    match line {
        _ if !ready(line) => None,
        id::PLATE | id::NAME => plate::opens(p, line == id::NAME),
        id::KNOCK => visit::knocks(p),
        id::GUESTS => guests::opens(p),
        _ => None,
    }
}
/// A line of the menu for the town was chosen (`Pet::command`). What goes at once goes at once: a page may use the clipboard only while
/// people click on it.
pub(crate) fn command(p: &mut Pet, line: u32) {
    if !ready(line) {
        return;
    }
    match line {
        id::HOME => p.touches.push(crate::acts::Touch::Home),
        id::SEND if p.memory.town.door > 0 => {
            let visit = number(&mut p.rng, card::VISIT);
            p.letter = card::mine(&p.memory, visit).map(Paper::Card);
            p.ask(Ask::Link);
        }
        // (It has no name yet.)
        id::SEND => p.wish(crate::brain::Wish::Town(id::PLATE)),
        id::REPLY => {
            p.letter = p.slip.map(Paper::Slip);
            if p.letter.is_some() {
                p.ask(Ask::Link);
            }
        }
        id::GUEST..=id::LAST_GUEST => {
            let t = &mut p.memory.town;
            if let Some(g) = t.guests.iter().rev().nth((line - id::GUEST) as usize).copied() {
                t.shuts(g.door);
                p.ask(Ask::Save);
            }
        }
        _ => p.wish(crate::brain::Wish::Town(line)),
    }
}

impl Pet {
    /// Words from outside: a link that people have opened, or dropped on it. This is the only way in, and nothing on disk changes by it.
    pub fn mail(&mut self, text: &str) -> Mail {
        let Some(paper) = card::unfold(text) else { return Mail::Shut };
        let (came, what) = match paper {
            Paper::Card(c) if visit::READY && !self.memory.town.shut.contains(&c.door) => (visit::comes(self, c), Mail::Card),
            Paper::Slip(s) if post::READY => (post::comes(self, s), Mail::Slip),
            _ => (false, Mail::Shut),
        };
        if !came {
            return Mail::Shut;
        }
        if what == Mail::Card {
            self.slip = None;
        }
        self.caller = Some(paper);
        what
    }
    /// What it has written for them to send on, when it asks for that (`Ask::Link`). Empty: nothing.
    pub fn link(&mut self) -> String {
        self.letter.as_ref().map_or(String::new(), card::link)
    }
    /// That is on their clipboard now; or it could not be put there.
    pub fn linked(&mut self, done: bool) {
        let Some(paper) = self.letter.take() else { return };
        if let (Paper::Card(c), true) = (paper, done) {
            self.memory.town.sends(c.visit);
            self.ask(Ask::Save);
        }
        post::sent(self, paper, done);
    }
    /// 0: nobody is here; 1: it has a guest; 2: that has just gone, and there is a slip for it (`note`).
    pub fn visited(&self) -> u8 {
        if self.doing() == visit::NAME { 1 } else { 2 * self.slip.is_some() as u8 }
    }
    /// What the last one is called that has come, or has written back.
    pub fn who(&self) -> String {
        self.caller.map_or(String::new(), |p| words::name(match p { Paper::Card(c) => c.name, Paper::Slip(s) => s.name }))
    }
    /// What stands on the slip that it has written, or has got back.
    pub fn note(&self) -> &'static str {
        let got = |p| match p { Paper::Slip(s) => Some(s), _ => None };
        self.slip.or(self.caller.and_then(got)).map_or("", |s: Slip| words::slip(s.say))
    }
    /// The card of whoever is here.
    pub fn caller(&self) -> Option<Card> {
        match self.caller { Some(Paper::Card(c)) => Some(c), _ => None }
    }
}
