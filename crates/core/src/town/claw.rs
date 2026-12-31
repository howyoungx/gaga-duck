//! Other programs on this computer call it, and it answers on a paper cup. Not on the page.
//!
//! What they can ask for, and what they get to know, is all in here, and all of it are numbers: places in the lists below. There are no words of
//! theirs, and nothing about its guests, its diary or its hours.
use super::words;
use crate::acts::claw::{Call, Then, SAYS};
use crate::acts::gesture;
use crate::grow;
use crate::mood::Band;
use crate::pet::Pet;

/// Sheet 88 is done: the setting for that is in the menu (where the program around us can do it, `Pet::can_claw`).
pub const READY: bool = true;

/// What it can be asked to do; and one more that it may do instead.
pub const ACTS: [&str; 8] = ["wave", "nod", "shake", "hop", "flap", "shrug", "curl", "bow"];
pub const REFUSED: &str = "refused";
/// Why it is called. (Its lines for that: acts/claw.rs, `SAYS`, in the same order.)
pub const BECAUSE: [&str; 6] = ["task_done", "task_failed", "need_you", "still_working", "hello", "good_night"];
/// Why it does not come to its cup. The first and the last one are for whoever finds nobody at the other end (win/src/claw.rs).
pub const WHY: [&str; 7] = ["off", "asleep", "away", "hidden", "busy", "too_often", "not_running"];
pub const DOING: [&str; 6] = ["idle", "busy", "on_the_cup", "asleep", "away", "hidden"];
pub const MOODS: [&str; 5] = ["gloom", "sad", "low", "calm", "happy"];

/// So many times a minute it comes to its cup, and not once more.
pub const OFTEN: usize = 6;
/// One in so many times it hears what it is to do, and does not.
const STUBBORN: f32 = 0.1;
/// So many of the numbers of the last calls it remembers: nothing is done twice.
const KNOWN: usize = 32;

/// A call: 0, how it is; 1, do this; 2, say this. The other two are places in `ACTS` and `BECAUSE`, from 1 on; 0: nothing.
pub type Ask = [u32; 3];

/// What becomes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Places in `DOING`, `MOODS`, words::STAGES and words::TEMPERS; and whether it would come to its cup now.
    Is { doing: u8, mood: u8, stage: u8, temper: u8, free: bool },
    /// Which of `ACTS` it does (one more: it does not), if it was asked for one; and what it says (see `said`; 0: nothing).
    Did { act: Option<u8>, said: u8 },
    /// Which of `WHY`.
    No(u8),
}

impl Reply {
    pub fn numbers(self) -> Vec<u32> {
        match self {
            Reply::Is { doing, mood, stage, temper, free } => vec![0, doing as u32, mood as u32, stage as u32, temper as u32, free as u32],
            Reply::Did { act, said } => vec![1, act.map_or(0, |a| 1 + a as u32), said as u32],
            Reply::No(why) => vec![2, why as u32],
        }
    }
    /// None: none of ours.
    pub fn of(n: &[u32]) -> Option<Reply> {
        let fits = |n: u32, all: usize| ((n as usize) < all).then_some(n as u8);
        Some(match *n {
            [0, doing, mood, stage, temper, free] => Reply::Is {
                doing: fits(doing, DOING.len())?, mood: fits(mood, MOODS.len())?, stage: fits(stage, words::STAGES.len())?, temper: fits(temper, words::TEMPERS.len())?,
                free: fits(free, 2)? == 1,
            },
            [1, act, words] => Reply::Did { act: fits(act, ACTS.len() + 2)?.checked_sub(1), said: fits(words, 256).filter(|w| *w == 0 || said(*w).is_some())? },
            [2, why] => Reply::No(fits(why, WHY.len())?),
            _ => return None,
        })
    }
}

/// The words with this number: all that it says on its cup in one row, from 1 on.
pub fn said(n: u8) -> Option<&'static str> {
    SAYS.iter().flat_map(|s| s.1).nth((n as usize).checked_sub(1)?).copied()
}
/// One of its lines for the occasion, by its number.
fn says(p: &mut Pet, occasion: &str) -> u8 {
    let words = grow::line(occasion, &mut p.bags, &mut p.rng);
    SAYS.iter().flat_map(|s| s.1).position(|w| *w == words).map_or(0, |i| 1 + i as u8)
}

/// Who has called, and when: of that it counts for itself, whatever they say at the other end.
#[derive(Default)]
pub struct Line {
    known: Vec<u64>,
    came: Vec<f64>,
}

fn doing(p: &Pet) -> usize {
    match p.doing() {
        _ if p.hidden => 5,
        "leave" | "away" | "back" => 4,
        _ if p.gone().is_some() => 4,
        _ if p.asleep() => 3,
        "sleep" => 3,
        crate::acts::claw::NAME => 2,
        // Some little thing of its own: it lets go of that at once.
        "idle" | "low" | "walk" if !p.busy() => 0,
        d if !p.busy() && gesture::ALL.contains(&d) => 0,
        _ => 1,
    }
}
/// Why it would not come now: a place in `WHY`.
fn not(p: &Pet) -> Option<u8> {
    let now = p.now.unix - p.skew;
    Some(match doing(p) {
        _ if !p.settings.claw => 0,
        5 => 3,
        4 => 2,
        3 => 1,
        1 | 2 => 4,
        // It holds something up for people, reads along in its menu, sits on its egg, or somebody has other things on his mind.
        _ if p.world.hush || p.world.typing || p.sign.is_some() || p.brain.menu > 0.0 || p.brain.wish.is_some() || p.brooding().is_some() || p.guest.is_some() || p.bedtime() => 4,
        _ if p.line.came.iter().filter(|t| (0.0..60.0).contains(&(now - **t))).count() >= OFTEN => 5,
        _ => return None,
    })
}

impl Pet {
    /// Somebody calls. `number`: that of this call. None: we have had that one already, or it is nothing that one can ask for.
    #[optimize(size)]
    pub fn rings(&mut self, number: u64, ask: Ask) -> Option<Reply> {
        if self.line.known.contains(&number) {
            return None;
        }
        let [what, act, because] = ask.map(|n| n as usize);
        if what > 2 || act > ACTS.len() || because > BECAUSE.len() || what == 1 && act == 0 || what == 2 && because == 0 {
            return None;
        }
        if self.line.known.len() >= KNOWN {
            self.line.known.remove(0);
        }
        self.line.known.push(number);
        let no = not(self);
        if what == 0 {
            let mood = match self.mood.band() { Band::Gloom => 0, Band::Sad => 1, Band::Low => 2, Band::Calm => 3, Band::Happy => 4 };
            let g = &self.memory;
            return Some(Reply::Is { doing: doing(self) as u8, mood, stage: g.grow.stage() as u8, temper: grow::nature(g) as u8, free: no.is_none() });
        }
        if let Some(why) = no {
            return Some(Reply::No(why));
        }
        let now = self.now.unix - self.skew;
        self.line.came.retain(|t| (0.0..60.0).contains(&(now - t)));
        self.line.came.push(now);
        let stubborn = what == 1 && self.rng.chance(STUBBORN);
        let then = match (stubborn, what) {
            (true, _) => Then::Hat,
            (_, 1) => Then::Act(act as u8 - 1),
            _ => Then::Because(because as u8 - 1),
        };
        // (Who has turned its words off hears none on the cup either.)
        let words = match (self.settings.talk, stubborn, because) {
            (false, ..) => 0,
            (_, true, _) => says(self, "claw.not"),
            (_, _, 0) => says(self, "claw.act"),
            (_, _, k) => says(self, SAYS[k - 1].0),
        };
        self.bubble.hush();
        self.play(Box::new(Call::new(then, words)), 0.3);
        Some(Reply::Did { act: (what == 1).then_some(if stubborn { ACTS.len() } else { act - 1 } as u8), said: words })
    }
}

/// People have just let them, or do not any more (`Settings::claw`).
pub(crate) fn turned(p: &mut Pet) {
    // (In its bed, or away, it does not get up for that. They have their menu open; that does not keep it.)
    if doing(p) != 0 || p.sign.is_some() || p.brooding().is_some() {
        return;
    }
    if p.settings.claw {
        let words = says(p, "claw.on");
        p.play(Box::new(Call::new(Then::On, words)), 0.3);
    } else {
        grow::says(p, "claw.off");
    }
}
