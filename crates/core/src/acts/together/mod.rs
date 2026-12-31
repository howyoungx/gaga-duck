//! Things to do together. People choose one from the menu; now and then it talks back first (balk.rs), and then the two of them
//! do it.
//!
//! Each of them has a file or a folder of its own here, and all that anybody else knows of it is the `DEED` in there: the menu,
//! what is kept on disk, the studio, what it does by itself, and the tests that all of them have to pass (tests/together.rs) go by
//! that. What they have in common while they go on is in `Both`; how things are lifted, taken into the hand, put on, how it shows
//! what to do, is in the other files here (docs/architecture.md tells which).
use super::{Act, Ctx, Touch};
use crate::canvas::Canvas;
use crate::memory::{Past, DEEDS as SLOTS};
use crate::mood::{today, Care};
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::reads;
use crate::rig::Cam;
use crate::util::{bump, smooth};
use glam::Vec2;

mod balk;
mod beside;
pub mod fit;
#[allow(dead_code)] // (Until the first deed that needs it.)
pub(crate) mod grab;
#[allow(dead_code)]
mod heft;
pub mod huff;
#[allow(dead_code)]
mod ink;
mod mark;
#[allow(dead_code)]
pub(crate) mod nudge;
mod pad;
#[cfg(test)]
mod scene;
#[allow(dead_code)]
pub(crate) mod stop;
mod stub;
#[allow(dead_code)]
mod tale;

mod gym;
mod read;
mod belly;
mod hide;
mod work;
mod bath;
mod tug;
mod bike;
mod cake;
mod sing;
mod pump;
mod bowls;
pub(crate) mod photo;
pub mod school;

pub use balk::{says_no, ways, NAME as BALK};
pub(crate) use balk::{asked, pouts, Pout};
use huff::Huff;
pub(crate) use mark::{painted, tend, Worn};
use mark::Mark;
pub(crate) use pad::Pad;
use stop::Stop;
pub(crate) use tale::due as tale;

/// One thing they can do together.
pub struct Deed {
    /// What it is called in here, as an act, and on disk: that never changes.
    pub name: &'static str,
    /// What the menu calls it.
    pub menu: &'static str,
    /// What the menu adds to that: how far they have got with it; and before the first time, what it boasts about it.
    pub far: fn(&Past) -> String,
    /// It stands in the menu itself, where nobody has to look for it; the others open to the side, under one line.
    pub first: bool,
    /// What the menu says while they are at it, where it says else how it feels.
    pub feels: [&'static str; 2],
    /// What it says on the way, by occasion: "gym.ready", and at least four lines for that. The rules are those of lines.rs, and
    /// tested there; "%" is where a number goes (`Both::count`). "gym.next" is what it says about it when they meet on another day;
    /// "gym.no", where there is such a thing, how it says that it will not, on its way already (balk.rs).
    pub says: &'static [(&'static str, &'static [&'static str])],
    /// How it may end (`Both::ending`), the funniest first: that is what people see the first time. They take turns.
    pub ends: &'static [&'static str],
    /// And endings that hardly ever come: all deeds together have one every ten times or so.
    pub rare: &'static [&'static str],
    /// Ways of its own to let people wait when it talks back, with its own things (balk.rs): their names, "gym.warm", and what it does;
    /// three seconds at most. The first time it is the first of these. What they draw has to be where this deed begins: that follows at
    /// once.
    pub balks: &'static [(&'static str, fn() -> Box<dyn Act>)],
    /// People have their pointer on it in the menu, and nobody has chosen it yet: what that does to it (reads.rs). Seconds; how much of
    /// it, 0 to 1; on which side of it the menu is, -1 or 1.
    pub seen: fn(&mut Pose, f32, f32, f32),
    /// What is left on it afterwards, and for how many seconds (mark.rs).
    pub mark: Option<(f64, fn() -> Box<dyn Mark>)>,
    /// So far below the spot where it stands something of this reaches, duck units: its feet when it sits, the foot of the tub (`clears`).
    /// tests/together.rs measures it.
    pub low: f32,
    /// A little scene for "gym.next", three seconds at most; without one it only says it (tale.rs).
    pub next: Option<fn() -> Box<dyn Act>>,
    /// Once they have done it twice it practises by itself now and then: a little play without a word or a sound, and when somebody
    /// comes near it was nothing.
    pub alone: Option<fn() -> Box<dyn Act>>,
    /// People have been at work for a while, and it works beside them (beside.rs).
    pub along: Option<fn() -> Box<dyn Act>>,
    /// `with` is for the studio and for tests: names of what is to come, joined by "+" (`Both::pick`). Else it is empty.
    new: fn(with: &str) -> Box<dyn Act>,
}

/// What most of them do not have: `Deed { name: ..., ..NONE }`.
const NONE: Deed = Deed {
    name: "",
    menu: "",
    far: |_| String::new(),
    first: false,
    feels: ["", ""],
    says: &[],
    ends: &[],
    rare: &[],
    balks: &[],
    seen: reads::shrinks,
    mark: None,
    low: 0.0,
    next: None,
    alone: None,
    along: None,
    new: |_| Box::new(stub::Stub::new("", "")),
};

/// All of them, as they stand in the menu. Those that are still being made stand at the end, behind the first `READY`: nobody gets
/// to see them. New ones come last: diary and album (grow/mod.rs) know them by their place.
const ALL: &[Deed] = &[
    gym::DEED,
    read::DEED,
    hide::DEED,
    work::DEED,
    bath::DEED,
    belly::DEED,
    tug::DEED,
    bike::DEED,
    cake::DEED,
    sing::DEED,
    pump::DEED,
    bowls::DEED,
    photo::DEED,
    school::DEED,
];
// (School has a switch of its own.)
const READY: usize = 13 + school::READY as usize;
// (The unit tests know them all: they borrow one to try what all have in common.)
pub const DEEDS: &[Deed] = ALL.split_at(if cfg!(test) { ALL.len() } else { READY }).0;
const _: () = assert!(DEEDS.len() <= SLOTS);

/// Which of them has this name.
pub fn find(name: &str) -> Option<usize> {
    DEEDS.iter().position(|d| d.name == name)
}

/// For the studio, tests and the page: "gym", or "gym,another ending"; it does not talk back. And what else belongs to it:
/// "gym/alone", "gym/along", "gym/next".
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (name, with) = with.split_once(',').unwrap_or((with, ""));
    let (name, part) = name.split_once('/').unwrap_or((name, ""));
    let k = find(name)?;
    let d = &DEEDS[k];
    Some(match part {
        "" => (d.new)(with),
        "alone" => d.alone?(),
        "along" => d.along?(),
        "next" => tale::of(k),
        _ => return None,
    })
}
/// It talks back in this way (`ways`), and then it does it: "peeks,gym", or "peeks,rope".
pub fn balks(with: &str) -> Option<Box<dyn Act>> {
    let (way, what) = with.split_once(',').unwrap_or((with, "rope"));
    Some(Box::new(balk::Balk::named(way, by_name(what).or_else(|| super::by_name(what, ""))?)?))
}

/// The one that people have chosen from the menu.
pub fn by_number(k: usize) -> Option<Box<dyn Act>> {
    Some((DEEDS.get(k)?.new)(""))
}

/// Its lines for the occasion ("ready" of "gym": "gym.ready"), and what the bag is called out of which they come.
fn lines(deed: usize, occasion: &str) -> Option<(&'static str, &'static [&'static str])> {
    let d = &DEEDS[deed];
    d.says.iter().find(|s| s.0.strip_prefix(d.name).and_then(|o| o.strip_prefix('.')) == Some(occasion)).copied()
}
/// One of them, with this number in it; all come once before one comes again.
fn line(c: &mut Ctx, deed: usize, occasion: &str, n: u32) -> String {
    let Some((name, all)) = lines(deed, occasion) else {
        debug_assert!(false, "{}.{occasion}", DEEDS[deed].name);
        return String::new();
    };
    all[c.bags.draw(name, all.len(), c.rng)].replace('%', &n.to_string())
}
fn says(c: &mut Ctx, deed: usize, occasion: &str, n: u32) {
    let words = line(c, deed, occasion, n);
    c.say(&words);
}

/// By itself, once they have done it twice: it practises. (big::pick asks for that; `last`: what it did the last time.)
pub(crate) fn alone(p: &mut Pet, last: &str) -> Option<(&'static str, Box<dyn Act>)> {
    let may: Vec<&Deed> = DEEDS.iter().zip(&p.memory.deeds).filter(|(d, q)| q.times >= 2 && d.name != last && d.alone.is_some()).map(|q| q.0).collect();
    let d = if may.is_empty() { return None } else { *p.rng.pick(&may) };
    Some((d.name, d.alone?()))
}
/// People are at work, and have been for a while: it takes out something to do, too.
pub(crate) fn along(p: &mut Pet) -> Option<Box<dyn Act>> {
    let may: Vec<_> = DEEDS.iter().filter_map(|d| d.along).collect();
    if may.is_empty() {
        return None;
    }
    let k = p.bags.draw("along", may.len(), &mut p.rng);
    Some(may[k]())
}

/// Two times within so many seconds they have done something together, and here they are again: then it is tired.
const TIRED: f64 = 600.0;
/// So many sentences at most in one round, and the last of them only when it has come to its end (`Both::ending`): there the joke is.
/// What belongs to the thing itself does not count (`Both::recite`), but so many seconds have to
/// be between two sentences then.
const TALKS: u32 = 4;
const APART: f32 = 2.0;
/// The first rare ending comes the third to the seventh time that they do something together, the next ones so much later.
const FIRST: [f32; 2] = [3.0, 8.0];
const LATER: [f32; 2] = [7.0, 14.0];

/// So far it has to go (+: to the right of the picture) until that much is on the screen on its right and on its left (duck units); or as
/// much of both as there is: on a telephone it stands in the middle. Afterwards it walks home, as after everything.
#[inline(never)]
fn makes_room(c: &Ctx, reaches: [f32; 2]) -> f32 {
    let lacks = [reaches[0] - c.free(1.0), reaches[1] - c.free(-1.0)];
    if lacks[0] + lacks[1] > 0.0 { 0.5 * (lacks[1] - lacks[0]) } else { lacks[1].max(0.0) - lacks[0].max(0.0) }
}

/// What it has just begun to say, in a deed in which the top of its head gets so high (duck units, with its curl). Is there no sky above that
/// for a bubble, as on a telephone: then the bubble hangs beside its head from the beginning, and does not go there while people read it.
/// `left`: rather on that side.
fn hangs(c: &mut Ctx, crown: f32, left: bool) {
    if c.spot.y - c.area.y < crown * c.unit + 70.0 * c.area.scale {
        c.bubble.no_sky(left);
    }
}

/// Where the free part of the screen ends the taskbar begins, and people press its buttons all day long. For what reaches `low` below its
/// feet it goes further up, as much as it takes, and later home again, as after a walk. `t`: seconds since it has begun with that. Returns
/// how far it still has to go. (On a telephone there is no taskbar, and no room above it either: see `Pet::hangs`.)
fn clears(c: &mut Ctx, low: f32, t: f32) -> f32 {
    if c.hangs {
        return 0.0;
    }
    let (up, down) = ((c.spot.y - c.area.y) / c.full(), (c.area.y + c.area.h - c.spot.y) / c.full());
    // (Its curl has to stay on the screen, too.)
    let by = (low - down).min(up - 2.1).max(0.0);
    c.walk.y -= by * (1.0 - (-12.0 * smooth(0.0, 0.2, t) * c.dt).exp());
    by
}
/// It does that with a hop, so many seconds long and so high.
const HOP: f32 = 0.42;
const HOPS: f32 = 0.13;

/// The middle of the cross is never closer to the upper edge of the screen (duck units).
const TOP: f32 = 0.20;

/// What all of them have in common while they go on: the cross that ends it, how it takes it when it is poked meanwhile, how it
/// ends, what it is worth, and how far they have got with it.
pub struct Both {
    deed: usize,
    with: String,
    stop: Stop,
    huff: Huff,
    /// How far they had got with it before this time; and whether it is tired. From the first step on.
    past: Option<Past>,
    tired: bool,
    said: u32,
    /// It is on its way to the end (`ending`).
    closes: bool,
    /// Seconds since it has begun, and when the last thing was said.
    t: f32,
    spoke: f32,
    /// How much of a hop it takes to stand clear of the taskbar: 1 a whole one, 0 it stands high enough already.
    hops: f32,
    /// What it has been worth so far, 0 to 25; it has been counted; and what is left of it is on.
    paid: f32,
    done: bool,
    marked: bool,
}

impl Both {
    pub fn new(name: &str, with: &str) -> Self {
        Both {
            deed: find(name).expect("a deed without a line in DEEDS"),
            with: with.to_string(),
            stop: Stop::default(),
            huff: Huff::default(),
            past: None,
            tired: false,
            said: 0,
            closes: false,
            t: 0.0,
            spoke: -APART,
            hops: 0.0,
            paid: 0.0,
            done: false,
            marked: false,
        }
    }
    /// How often they had done it before this time, and how far they had got with it (`Past::step`: one more on every new day).
    pub fn past(&self, c: &Ctx) -> Past {
        self.past.unwrap_or(c.memory.deeds[self.deed])
    }
    /// It is the third time within ten minutes: it is tired, says so, and makes it short (twenty seconds).
    pub fn tired(&self) -> bool {
        self.tired
    }
    /// First thing in every step. The cross stands there (on the stage), and shows when the pointer is not further away from that
    /// than `near` (duck units). True: somebody has pressed it. All else they do is in `c.touches`.
    pub fn step(&mut self, c: &mut Ctx, at: Vec2, near: f32) -> bool {
        if self.past.is_none() {
            self.past = Some(c.memory.deeds[self.deed]);
            self.tired = c.mood.games.iter().filter(|t| (0.0..TIRED).contains(&(c.now.unix - **t))).count() >= 2;
        }
        let first = self.t == 0.0;
        self.t += c.dt;
        let up = clears(c, DEEDS[self.deed].low, self.t);
        if first {
            self.hops = (up / 0.15).min(1.0);
        }
        self.huff.step(c);
        // (It stands as high up on the screen as it can, or is large on a small one: then the cross comes down with the edge.)
        let top = (c.spot.y - c.area.y) / c.unit - TOP;
        self.stop.step(c, Vec2::new(at.x, at.y.min(top)), near);
        c.touches.iter().any(|t| matches!(t, Touch::Down(p) if self.stop.hit(*p)))
    }
    /// For every step in which it does not go anywhere by itself. People scroll the page, or draw their window narrower, while all this
    /// stands there: then it glides back to where so much of it on its right and on its left is to be seen.
    pub fn stays(&self, c: &mut Ctx, reaches: [f32; 2]) {
        c.walk.x += makes_room(c, reaches) * (1.0 - (-8.0 * c.dt).exp());
    }
    /// So much of its own time goes by in this step: none while it looks at somebody who has poked it.
    pub fn dt(&self, c: &Ctx) -> f32 {
        if self.huff.stops() { 0.0 } else { c.dt }
    }
    /// Last thing in every step: lays how it looks at them over whatever it does.
    pub fn wear(&self, pose: &mut Pose) {
        self.huff.wear(pose);
        let hop = self.hops * bump(self.t / HOP);
        pose.at.y += HOPS * hop;
        pose.squash += 0.03 * hop;
        pose.wing.iter_mut().for_each(|w| w.raise += 0.30 * hop);
    }
    /// For `Act::wants`: that press is for the cross.
    pub fn wants(&self, at: Vec2) -> bool {
        self.stop.hit(at)
    }
    /// For `Act::cross`.
    pub fn cross(&self) -> Option<Vec2> {
        self.stop.place()
    }
    /// For `Act::pack`: the cross goes. True: it still shows.
    pub fn packs(&mut self, dt: f32) -> bool {
        self.stop.packs(dt)
    }
    /// For `Act::front`, last of all.
    pub fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.stop.draw(c, cam);
    }
    /// Says one of its lines for the occasion: "ready" for "gym.ready". All come once before one comes again. After three in one round
    /// it has said enough; one more it has for the end, after `ending`.
    pub fn say(&mut self, c: &mut Ctx, occasion: &str) {
        self.count(c, occasion, 0);
    }
    /// The same, with this number in it.
    pub fn count(&mut self, c: &mut Ctx, occasion: &str, n: u32) {
        if self.said < TALKS - u32::from(!self.closes) {
            self.said += 1;
            self.spoke = self.t;
            says(c, self.deed, occasion, n);
        }
    }
    /// What belongs to the thing itself and is no chatter: what it reads out to people. That does not count as one of the four. False:
    /// something else was said just now, and this is left out.
    pub fn recite(&mut self, c: &mut Ctx, occasion: &str) -> bool {
        let may = self.t - self.spoke >= APART;
        if may {
            self.spoke = self.t;
            says(c, self.deed, occasion, 0);
        }
        may
    }
    /// The same, but its belly says it, on this side of it (`Ctx::mutter`).
    pub fn mutter(&mut self, c: &mut Ctx, occasion: &str, side: f32) -> bool {
        let may = self.t - self.spoke >= APART;
        if may {
            self.spoke = self.t;
            let words = line(c, self.deed, occasion, 0);
            c.mutter(&words, side);
        }
        may
    }
    /// It claims something, as `recite` does, and somebody else knows better: which line that was, for `corrects`. None: something else
    /// was said just now.
    pub fn claims(&mut self, c: &mut Ctx, occasion: &str) -> Option<usize> {
        let (bag, all) = lines(self.deed, occasion).filter(|_| self.t - self.spoke >= APART)?;
        let k = c.bags.draw(bag, all.len(), c.rng);
        self.spoke = self.t;
        c.say(all[k]);
        Some(k)
    }
    /// And its belly tells how it really is: the line with this number for that occasion. The two lists go line by line.
    pub fn corrects(&mut self, c: &mut Ctx, occasion: &str, k: usize, side: f32) -> bool {
        let Some((_, all)) = lines(self.deed, occasion).filter(|_| self.t - self.spoke >= APART) else { return false };
        self.spoke = self.t;
        c.mutter(all[k % all.len()], side);
        true
    }
    /// Which of these it is this time, what goes wrong in the middle, say. All of them come once before one comes again. `bag`: what
    /// that choice is called, "gym.slip". (The studio and tests may ask for one by its name.)
    pub fn pick(&self, c: &mut Ctx, bag: &'static str, all: &[&str]) -> usize {
        self.asked(all).unwrap_or_else(|| c.bags.draw(bag, all.len(), c.rng))
    }
    fn asked(&self, all: &[&str]) -> Option<usize> {
        self.with.split('+').find_map(|w| all.iter().position(|a| *a == w))
    }
    /// How it ends this time: one of `Deed::ends`, or once in a long while of `Deed::rare`. Ask once in a round.
    pub fn ending(&mut self, c: &mut Ctx) -> &'static str {
        self.closes = true;
        let d = &DEEDS[self.deed];
        let late = |c: &mut Ctx, [a, b]: [f32; 2]| c.rng.range(a, b) as u32;
        if c.memory.rare == 0 {
            c.memory.rare = late(c, FIRST);
        }
        if let Some(k) = self.asked(d.ends) {
            return d.ends[k];
        }
        let due = c.memory.rare <= 1 || self.asked(d.rare).is_some();
        if due && !d.rare.is_empty() {
            c.memory.rare = late(c, LATER);
            return d.rare[self.pick(c, d.name, d.rare)];
        }
        c.memory.rare = (c.memory.rare - 1).max(1);
        match self.past(c).times {
            0 => d.ends[0],
            _ => d.ends[c.bags.draw(d.menu, d.ends.len(), c.rng)],
        }
    }
    /// By now it has been worth so much in all (0 to 25, never less than before; 8 for having done it, up to 6 for their hand). That
    /// is paid at once: nothing of it is lost, whatever comes in between. Returns how much better it feels.
    pub fn earn(&mut self, c: &mut Ctx, worth: f32) -> f32 {
        if worth <= self.paid {
            return 0.0;
        }
        if self.paid > 0.0 {
            // It is still the same one: the third within an hour is worth only half.
            c.mood.games.pop();
        }
        let by = c.mood.care(Care::Play(worth - self.paid), c.now);
        self.paid = worth;
        by
    }
    /// They have done it. `far`: so much further they have got with it (pages, lifts). Counts once. True: that was one step on
    /// (`Past::step`), and there is only one a day.
    pub fn done(&mut self, c: &mut Ctx, far: u32) -> bool {
        if std::mem::replace(&mut self.done, true) {
            return false;
        }
        let day = today(c.now);
        let p = &mut c.memory.deeds[self.deed];
        (p.times, p.far, p.last) = (p.times.saturating_add(1), p.far.saturating_add(far), c.now.unix);
        let on = p.day != day;
        if on {
            (p.step, p.day) = (p.step.saturating_add(1), day);
        }
        // The first time it surely has something to tell the next day.
        if p.times == 1 || c.rng.chance(0.5) {
            c.memory.tale = Some((self.deed, day));
        }
        c.asks.push(Ask::Save);
        on
    }
    /// Now it puts on what is left on it afterwards; from here on that is drawn by itself, also in whatever comes next.
    pub fn mark(&mut self, c: &mut Ctx) {
        if let (Some((secs, _)), false) = (DEEDS[self.deed].mark, std::mem::replace(&mut self.marked, true)) {
            if DEEDS[self.deed].name == "bath" {
                // That has come off.
                c.memory.skin = None;
            }
            *c.memory.left(self.deed) = Some((self.deed, c.now.unix + secs));
            c.asks.push(Ask::Save);
        }
    }
    /// For `Act::bare`: before that nothing of the last time is on it.
    pub fn bare(&self) -> bool {
        !self.marked
    }
}

#[cfg(test)]
mod tests {
    use super::scene::Scene;
    use super::*;
    use crate::acts::Flow;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Does what the test says, in every step, with what all deeds have in common.
    struct Bare(Both, Rc<RefCell<dyn FnMut(&mut Both, &mut Ctx)>>);
    impl Act for Bare {
        fn name(&self) -> &'static str {
            "gym"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.0.step(c, Vec2::new(1.2, 1.9), 2.5);
            self.1.borrow_mut()(&mut self.0, c);
            Flow::Stay
        }
    }
    fn plays(f: impl FnMut(&mut Both, &mut Ctx) + 'static) -> Scene {
        Scene::new(Box::new(Bare(Both::new("gym", ""), Rc::new(RefCell::new(f)))))
    }

    /// However much there was to say on the way: a word for the end is left.
    #[test]
    fn a_word_is_left_for_the_end() {
        let count = Rc::new(RefCell::new([0; 2]));
        let n = count.clone();
        let mut s = plays(move |both, c| {
            let before = both.said;
            if c.at(9.0) {
                both.ending(c);
            }
            if (c.t * 60.0).round() % 20.0 == 0.0 {
                both.say(c, "next");
            }
            n.borrow_mut()[usize::from(c.t >= 9.0)] += both.said - before;
        });
        s.go(18.0);
        assert_eq!(*count.borrow(), [3, 1]);
    }

    /// What it claims and what its belly says about that belong together, whichever line it is, and there is time between them.
    #[test]
    fn its_belly_answers_line_by_line() {
        let all = Rc::new(RefCell::new(Vec::new()));
        let log = all.clone();
        let mut claim = None;
        let mut s = plays(move |both, c| match claim {
            None => claim = both.claims(c, "no").inspect(|k| log.borrow_mut().push((c.t, *k, 'a'))),
            Some(k) => {
                if both.corrects(c, "next", k, 1.0) {
                    log.borrow_mut().push((c.t, k, 'b'));
                    claim = None;
                }
            }
        });
        s.go(20.0);
        let all = all.borrow();
        assert!(all.len() >= 8 && all.windows(2).all(|w| w[1].0 - w[0].0 >= APART - 0.01));
        assert!(all.chunks_exact(2).all(|w| w[0].1 == w[1].1 && w[0].2 == 'a' && w[1].2 == 'b'), "{all:?}");
        let first: std::collections::BTreeSet<_> = all.iter().take(8).map(|a| a.1).collect();
        assert_eq!(first.len(), 4, "all of them once before one comes again: {all:?}");
    }
}
