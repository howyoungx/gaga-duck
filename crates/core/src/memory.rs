//! What it remembers from one day to the next (kept on disk by save.rs).
use crate::acts::together::painted;
use crate::grow::Grow;
use crate::lines::new_year;
use crate::mood::today;
use crate::pond::Trip;
use crate::town::Town;
use crate::util::Now;

/// There is room for so many things to do together.
pub const DEEDS: usize = 16;
/// One thing they have done together (acts/together): how often, how far they have got with it (pages, lifts: that is up to it),
/// and when they did it last (unix seconds; 0: never).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Past {
    pub times: u32,
    pub far: u32,
    pub last: f64,
    /// One step on, but no more than one on a day, however often they do it: that is how it gets better at it, and people always have
    /// something new to see on another day. And the day of the last one (mood::today).
    pub step: u32,
    pub day: u32,
}

/// How it has talked back lately: that has its measure (acts/together/balk.rs). Times are unix seconds; 0: never.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sulks {
    /// So often people have wanted something of it to which it may talk back.
    pub asked: u32,
    /// When it last let them wait, the day of that (mood::today), and how often it has on it.
    pub last: f64,
    pub day: u32,
    pub times: u32,
    /// How often it has let them wait in all: they know that by now, and it makes it shorter.
    pub waits: u32,
    /// It did so the last time; and so many times in a row since then it has done at once what they wanted. (That is not kept.)
    pub balked: bool,
    pub row: u32,
    /// When they clicked last instead of waiting for it; the last time that it let them wait it was like that; and twice in a row:
    /// until then it leaves it at words.
    pub told: f64,
    pub cut: bool,
    pub meek: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Memory {
    /// When it hatched, unix seconds; 0: still in the egg.
    pub born: f64,
    pub meals: u32,
    /// How often it was pinched or stroked.
    pub touched: u32,
    /// Most jumps in one go; most good things caught in one game.
    pub rope_best: u32,
    pub catch_best: u32,
    /// Jumps of all games together.
    pub jumps: u32,
    /// What they have done together, in the order of together::DEEDS.
    pub deeds: [Past; DEEDS],
    /// What is left on it of one of them: of which, and until when (unix seconds). What is painted on its skin is in nobody's way: that has
    /// a place of its own, and stays there whatever they do next.
    pub mark: Option<(usize, f64)>,
    pub skin: Option<(usize, f64)>,
    /// What it is going to tell when they meet on another day: about which of them, and the day it was (mood::today).
    pub tale: Option<(usize, u32)>,
    /// So many times more, and one of them ends in a way that people hardly ever see; 0: they have not begun.
    pub rare: u32,
    pub sulks: Sulks,
    /// People have stamped a paper for it: when it got off washing, and when it got off lifting things (unix seconds; 0: never, or it
    /// has shown them that paper since: acts/together/balk.rs).
    pub leave: [f64; 2],
    /// How much later than meant a press arrives on this computer (ms), as the skipping game has found out; 0: unknown.
    pub lag: f32,
    /// The day (Now::date) of its last record: whenever it plays on that day it wears a red headband.
    pub record: u32,
    /// Times it went away; the trip it is on; when it came home from the last one (unix seconds; 0: never).
    pub trips: u32,
    pub trip: Option<Trip>,
    pub home: f64,
    /// Little things it brought back, the oldest first. The numbers are up to props/souvenir.rs.
    pub souvenirs: Vec<u8>,
    /// One it has for them but has not given yet: from the pond, or it has found it by itself.
    pub gift: Option<u8>,
    /// The day (mood::today) on which it last said hello for the first time that day: only then it stretches in the
    /// morning, and speaks of a festival or of the days they have been together.
    pub greeted: u32,
    /// Which ways to say hello have had their turn (acts/meet/hello.rs), so that tomorrow brings another one.
    pub hellos: u32,
    /// The first of January (Now::date) on which it last tore the old year off its calendar.
    pub torn: u32,
    /// What people have found out about it, or have been told, and what it has asked them: see PINCHED and the others
    /// (bits). It says each of its hints once in its life, and only to somebody who needs it.
    pub knows: u8,
    /// Quiet company: until when it sits on its egg (unix seconds; 0: it does not).
    pub quiet: f64,
    /// People have hidden it behind the edge of the screen, 1 the right one, -1 the left (acts/edge.rs). It goes back there
    /// after a night, a meal, another start, until they take it out. 0: it does not hide.
    pub edge: i8,
    /// One of its days (mood::today), and how often it was pinched on it: `pinched` reads it.
    pub today: u32,
    pub pinches: u32,
    /// The day (mood::today) on which it last found something for people by itself.
    pub found: u32,
    /// What people have dressed it up in: 1 + which of dress::THINGS; 0: nothing.
    pub wear: u8,
    /// How far it has grown up, what it has earned and learned, its diary (grow/mod.rs).
    pub grow: Grow,
    /// Its door plate, and who has been to see it (town/mod.rs).
    pub town: Town,
}

impl Memory {
    /// Where that is written down for this one of them.
    pub fn left(&mut self, deed: usize) -> &mut Option<(usize, f64)> {
        if painted(deed) { &mut self.skin } else { &mut self.mark }
    }
    pub const PINCHED: u8 = 1;
    pub const LIFTED: u8 = 2;
    pub const MENU: u8 = 4;
    /// Asked whether it may start with the computer.
    pub const ASKED: u8 = 8;
    /// They know of its board for the new year. Every new year is a new one: afterwards this is forgotten.
    pub const WISHED: u8 = 16;
    /// They know that one can knock at the tub on its head: they have, or it has told them not to (acts/together/bath/aside.rs).
    pub const KNOCKED: u8 = 32;
    /// They have pulled its bed elsewhere while it lay in it. It knows now where they want that: right where it lives, and not beside it.
    pub const BERTH: u8 = 64;

    /// From `then` to `now` it has not seen anything of the days between: the program was not running, or the computer has slept. If the year
    /// has turned meanwhile, or the lunar one, nobody knows of its board for that yet.
    pub(crate) fn turns(&mut self, then: Now, now: Now) {
        if new_year(then) != new_year(now) {
            self.knows &= !Memory::WISHED;
        }
    }

    /// Fingers have let go of it.
    pub(crate) fn pinch(&mut self, now: Now) {
        (self.today, self.pinches) = (today(now), self.pinched(now) + 1);
        self.touched += 1;
        self.knows |= Memory::PINCHED;
    }
    /// How often it was pinched today: for its diary. Its days begin at five in the morning, so at one at night it is
    /// still counting.
    pub fn pinched(&self, now: Now) -> u32 {
        if self.today == today(now) { self.pinches } else { 0 }
    }
    /// Days together, the first one is 1.
    pub fn days(&self, unix: f64) -> u32 {
        if self.born <= 0.0 { 1 } else { 1 + ((unix - self.born).max(0.0) / 86_400.0) as u32 }
    }
}
