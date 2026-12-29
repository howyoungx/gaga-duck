//! People: what they press, and what becomes of the game while they are elsewhere: in the menu, in another window, in
//! the kitchen. A game that waits still keeps three of them standing on the desktop, and a duck out of its bed; so it never
//! waits for ever.
use super::rules::{St, REST};
use super::stage::{self, smooth};
use crate::util::lerp;
use super::{End, Rope, Scene};
use crate::acts::{Ctx, Touch, BREATH, LOST};
use crate::lines::Say;
use crate::pet::{Ask, Means};
use glam::Vec2;
use std::f32::consts::TAU;

/// The pointer may be away for so long; then the game waits; then it is over. Nobody sees where the game ends: so a hand that has
/// slipped out only just may take its time, and one that is `FAR` out has gone somewhere else.
const SLIP: [f32; 2] = [0.9, 0.3];
const FAR: f32 = 1.2;
/// So long after the best moment to jump (milliseconds) nobody does any more.
const LATE: f64 = 50.0;
const GONE: f32 = 8.0;
/// The rope waits for the next press. For so long a press between them is a jump; then whatever lies behind has it.
pub const READY: f32 = 10.0;
/// And below its feet fingers find it for so long.
pub const ASKED: f32 = 6.0;
/// A hand that has pressed rests there as long as it has not moved further than this (duck units), or, where the duck is small, than so
/// many pixels at a scale of 100 %; but no longer than so, or, if it is a finger, of which nobody knows, than so (seconds).
const HAND: f32 = 0.28;
const PALM: f32 = 28.0;
const RESTS: [f32; 2] = [READY, 2.0];
/// Nobody has touched the computer for so long: the pointer lies where it lay, but people have left.
const EMPTY: f32 = 60.0;
/// They are there, and have forgotten the game.
const FORGOTTEN: f32 = 180.0;
/// Whoever has jumped so often knows what to do: the sign is only held up for a glance, and for more of one after a trip.
const KNOWS: u32 = 60;
const GLANCE: [f32; 2] = [0.6, 1.6];
/// Nobody has done anything for so long: the sign hops, so that it is seen. And again after as long.
const HOPS: f32 = 10.0;

/// What is known of whoever plays. Seconds, but for `mute`.
#[derive(Default)]
pub struct People {
    /// Until this moment of the game's clock presses are swallowed: the hand is still in the swing of it.
    pub mute: f64,
    /// The keyboard is ours. It was when the menu was opened, and will be again.
    pub keys: bool,
    lent: bool,
    /// They jump with the space bar, and nobody had to lend it: on a page. Then the pointer may be anywhere, too.
    pub bar: bool,
    /// The pointer has been away for so long, and is so far off now (duck units); it was here at least once.
    away: f32,
    off: f32,
    seen: bool,
    /// Where they have pressed last, and how long ago: as long as the hand is still there. And how far from there it still is (duck
    /// units).
    pub rests: Option<(Vec2, f32)>,
    pub palm: f32,
    menu: bool,
    /// Nobody has seen the game for so long. 0: they do.
    lost: f32,
    /// The rope was stopped while it went round; and that because the pointer had left, not for anything else.
    pub held: bool,
    slipped: bool,
    /// It has waited so long; so long somebody has been typing something else meanwhile.
    still: f32,
    typing: f32,
    /// The menu is closed again: three, two, one. Below zero it still takes a breath.
    pub count: Option<f32>,
    /// It skips for the air: so many jumps are left, and so long since the last.
    pub air: Option<(u32, f32)>,
    /// Sent away with the cross: no more rounds.
    closed: bool,
}

impl People {
    /// Nothing moves but its breath: no need for sixty pictures a second.
    pub fn calm(&self) -> bool {
        self.still > 2.0 && self.idles()
    }
    /// With the space bar, not with a tap: that is what everything written there speaks of.
    pub fn with_keys(&self) -> bool {
        self.keys || self.bar
    }
    /// The pointer is here, or will be back in a moment.
    pub fn there(&self) -> bool {
        self.away <= lerp(SLIP[0], SLIP[1], (self.off / FAR).min(1.0))
    }
    /// Nobody counts, and it does not skip for the air.
    pub fn idles(&self) -> bool {
        self.count.is_none() && self.air.is_none()
    }
    /// How long it has been waiting for the next press.
    pub fn waited(&self) -> f32 {
        if self.idles() { self.still } else { 0.0 }
    }
}

impl Rope {
    pub(super) fn input(&mut self, c: &mut Ctx) {
        if self.scene == Scene::No {
            self.coax(c);
        }
        let touches = c.touches;
        let lost = self.people.lost;
        for q in touches {
            match *q {
                Touch::Down(at) if self.staged() && self.hud.closes(at) => {
                    (self.people.closed, self.people.rests) = (true, Some((at, 0.0)));
                    if self.scene != Scene::Leave {
                        self.finish(c);
                    }
                }
                Touch::Down(at) if self.staged() && self.hud.keyed(at) => {
                    self.lend(c, !self.people.keys);
                    self.people.still = 0.0;
                }
                Touch::Key => {
                    self.hud.tap();
                    self.people.bar = c.means != Means::Desk;
                    self.press(c);
                }
                Touch::Down(at) => {
                    (self.people.bar, self.people.rests) = (false, Some((at, 0.0)));
                    self.press(c);
                }
                Touch::Gap(secs) => self.miss(c, secs),
                Touch::Away if self.staged() => {
                    let keys = self.people.keys;
                    self.lend(c, false);
                    if self.hold_on() && !c.world.hush {
                        c.tell(Say::RopeWait);
                    }
                    (self.people.menu, self.people.count, self.people.slipped) = (true, None, false);
                    self.people.lent |= keys;
                    self.pay(c);
                }
                Touch::Back => self.back(c),
                _ => {}
            }
        }
        if self.people.lost == lost {
            self.people.lost = 0.0;
        }
        // The pointer has gone somewhere else. The keyboard needs no pointer.
        let to = c.hand.pointer.map(|p| (p - c.spot) / c.unit * Vec2::new(1.0, -1.0));
        // (Whoever is not there does not jump: nobody trips over that. As soon as it is time for it they have gone, however little
        // time they had for that.)
        let must = self.rules.st() == St::Run && self.rules.hop().is_none() && self.now > self.ideal() + LATE;
        let palm = self.hud.palm(HAND.max(PALM * c.area.scale / c.unit));
        let below = if self.hud.fingers { self.hud.below } else { 0.0 };
        let p = &mut self.people;
        let fingers = c.means == Means::Touch;
        p.palm = palm;
        p.rests = p.rests.map(|(at, t)| (at, t + c.dt)).filter(|(at, t)| *t < RESTS[fingers as usize] && (fingers || to.is_some_and(|to| to.distance(*at) < palm)));
        let was = p.there();
        match to {
            _ if c.world.hush => (p.away, p.off) = (p.away + c.dt, FAR),
            Some(to) if !p.keys && !p.bar && matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_) | Scene::Leave) => {
                // (Whoever has just pressed is there, wherever that was: the board reaches higher up than all the rest.)
                let pressed = p.rests.is_some_and(|(at, _)| to.distance(at) < palm);
                p.off = if pressed { 0.0 } else { stage::beyond(to, below) };
                p.away = if p.off == 0.0 { 0.0 } else { (p.away + c.dt).max(if must { SLIP[0] + c.dt } else { 0.0 }) };
                p.seen |= p.off == 0.0;
            }
            _ => p.away = 0.0,
        }
        if !p.there() {
            self.people.slipped |= self.hold_on();
            if self.people.slipped {
                self.people.count = None;
            }
        } else if !was && self.people.slipped && self.waits() {
            // Here it is again: on it goes, after a three, two, one. (Whoever presses need not wait for that.)
            self.people.count = Some(-BREATH);
        }
        self.wait(c);
    }
    /// It would rather not. Two rubs or pinches change its mind.
    fn coax(&mut self, c: &mut Ctx) {
        if self.pokes < 2 && (c.poke.is_some() || c.hand.hold.is_some_and(|h| h.rubbed > 1.2)) {
            self.pokes += if c.poke.is_some() { 1 } else { 2 };
            if self.pokes >= 2 {
                c.tell(Say::RopeYes);
                self.t = 0.0;
            }
        }
    }
    /// The game waits. The count stays. True: until now it went on.
    fn hold_on(&mut self) -> bool {
        let runs = self.scene == Scene::Play && self.rules.st() == St::Run && self.people.air.is_none();
        if runs {
            self.rules.pause();
            self.people.held = true;
        }
        runs
    }
    /// It was stopped, and will go on from there.
    fn waits(&self) -> bool {
        self.people.held && self.scene == Scene::Play && self.rules.st() == St::Ready
    }
    /// More than a second without a picture: they were elsewhere. It does not go on behind their backs, and when they see it
    /// again it counts to three first, as it does after the menu. (The keyboard is not taken back: other windows may be there
    /// now.)
    fn miss(&mut self, c: &mut Ctx, secs: f32) {
        self.lend(c, false);
        self.hold_on();
        let waits = self.waits();
        let p = &mut self.people;
        (p.menu, p.lent, p.lost, p.slipped) = (false, false, p.lost + secs, false);
        if waits {
            p.count = Some(-BREATH);
        }
    }
    /// The menu is closed: on it goes, after a three, two, one.
    fn back(&mut self, c: &mut Ctx) {
        if std::mem::take(&mut self.people.menu) && self.waits() {
            self.people.count = Some(-BREATH);
            // The press that has closed the menu was not meant for the rope.
            self.people.mute = self.now + BREATH as f64 * 1000.0;
            c.bubble.hush();
        } else {
            self.people.lent = false;
        }
    }
    fn press(&mut self, c: &mut Ctx) {
        if self.people.menu {
            // Nobody has told us that the menu was closed, or it was another window. Then the keyboard is not ours.
            self.people.lent = false;
            self.back(c);
        }
        if self.now < self.people.mute {
            return;
        }
        // Somewhere between the last picture and this one; so that it is off the ground in this one.
        let at = self.now - c.dt.min(0.1) as f64 * 500.0;
        match self.scene {
            Scene::Enter => self.go(Scene::Play, 0.1),
            // It is not alone after all: those jumps were none.
            Scene::Play if self.people.air.is_some() => {
                self.round(c);
                self.go(Scene::Play, 0.14);
            }
            Scene::Play => {}
            Scene::End(e) => {
                if e == End::Hug && self.t < e.board() {
                    self.rules.overtime();
                    self.loose = None;
                    self.a = TAU - REST as f32;
                    self.tell_all("加时！", 1.5);
                } else {
                    self.round(c);
                }
                self.go(Scene::Play, 0.14);
            }
            Scene::Leave if self.t < 0.45 && !self.people.closed => {
                self.round(c);
                self.go(Scene::Play, 0.14);
            }
            _ => return,
        }
        self.rules.press(at);
        if self.rules.st() != St::Ready {
            (self.people.still, self.people.typing, self.people.count, self.people.slipped) = (0.0, 0.0, None, false);
        }
        // (Else it has only just stopped, and that press was still meant for the jump before: if the hand is back with it, it counts.)
    }
    /// The keyboard: ours, or given back.
    pub(super) fn lend(&mut self, c: &mut Ctx, on: bool) {
        if self.people.keys != on {
            self.people.keys = on;
            c.asks.push(Ask::Keys(on));
        }
    }

    // ---- while it waits ----

    fn wait(&mut self, c: &mut Ctx) {
        self.skip_for_the_air(c);
        let p = &mut self.people;
        if self.scene != Scene::Play || self.rules.st() != St::Ready || p.air.is_some() {
            p.still = 0.0;
            return;
        }
        p.still += c.dt;
        p.typing += if c.world.typing && !p.keys { c.dt } else { 0.0 };
        if self.rounds == 1 && self.rules.n == 0 && !p.held && c.memory.jumps >= KNOWS && (0.8..0.8 + c.dt).contains(&p.still) {
            // What to do they know, and the sign is away: now the duck has something to say.
            c.tell(Say::RopeReady);
            c.bubble.or_not();
        }
        let p = &mut self.people;
        let Some(was) = p.count else { return };
        let t = was + c.dt;
        if t >= 0.0 && std::mem::take(&mut p.lent) {
            // Only now: whatever was chosen in the menu may have ended the game meanwhile, and nobody would give it back.
            p.away = 0.0;
            self.lend(c, true);
        }
        let p = &mut self.people;
        let back = p.there();
        if back && was < 0.0 {
            // What it has said about waiting may hang just where the numbers come: they come after it is gone.
            c.bubble.hush();
        }
        if !back {
            // Not before the pointer is back; and then there is still time for the sign to go.
            p.count = Some(-BREATH);
            return;
        }
        if was < 0.0 && c.bubble.words().is_some() {
            p.count = Some(t.min(-1e-3));
            return;
        }
        p.count = Some(t);
        let beat = self.count_beat();
        if let Some(word) = c.count_in(was, t, beat) {
            self.hud.call(word, beat);
        }
        if t >= 3.0 * beat {
            // The jump that starts the rope is a present; so it may as well make it itself. The next one is for people.
            (self.people.count, self.people.still, self.people.slipped) = (None, 0.0, false);
            self.rules.press(self.now);
        }
    }
    /// The three, two, one come at the pace of the rope, but so that they can be read.
    fn count_beat(&self) -> f32 {
        (self.rules.speed() as f32 / 1000.0).clamp(0.50, 0.72)
    }
    /// Which of them it is, 0 to 2, and how much of it is over, 0 to 1.
    pub(super) fn counted(&self) -> Option<(f32, f32)> {
        let u = self.people.count.filter(|t| *t >= 0.0)? / self.count_beat();
        Some((u.floor().min(2.0), u.fract()))
    }
    /// Has everybody left?
    pub(super) fn deserted(&self, c: &Ctx) -> bool {
        let p = &self.people;
        let long = if p.menu || !p.seen || p.count.is_some() { 4.0 * GONE } else { GONE };
        let left = if p.lost > 0.0 { p.lost > LOST } else { p.away > long || c.world.quiet > EMPTY || p.typing > GONE || p.still > FORGOTTEN };
        self.rules.st() != St::Run && p.air.is_none() && left
    }
    /// What stands on the sign while it waits for them: what to do next; to those who know, only in passing; or, when they have gone in
    /// the middle of it, that. At the end of a round it is stuck to the board, when what stands there has been read.
    pub(super) fn prompt(&mut self, c: &Ctx) -> Option<&'static str> {
        let p = &self.people;
        let [first, trip, on, again] = if p.with_keys() {
            ["按空格，跳一下", "没事没事，再按空格", "按空格，接着跳", "按空格再来"]
        } else {
            ["点一下，跳一下", "没事没事，再点一下", "点一下，接着跳", "点一下再来"]
        };
        if (p.still / HOPS).floor() > ((p.still - c.dt).max(0.0) / HOPS).floor() {
            self.hud.nudge();
        }
        let p = &self.people;
        let tripped = self.rest.is_some_and(|r| r.2);
        let glance = c.memory.jumps >= KNOWS && (GLANCE[tripped as usize]..HOPS).contains(&p.still);
        let begun = p.held && self.rules.n > 0;
        match self.scene {
            Scene::End(e) => (self.t > e.board() + 1.2).then_some(again),
            Scene::Enter => Some(first),
            Scene::Play if self.rules.st() != St::Ready || p.air.is_some() => None,
            // They are back, and it is about to count: the sign goes. (Who has slept over it has to put it straight first.)
            Scene::Play if p.there() && p.count.is_some_and(|t| t > -0.20 || self.hud.signs() < 0.5) => None,
            // With the menu open the duck says something itself.
            Scene::Play if begun && p.menu && c.bubble.words().is_some() => None,
            Scene::Play if begun && (p.menu || p.count.is_some() || !p.there()) => Some("等你回来"),
            Scene::Play if !glance => Some(if tripped { trip } else if begun { on } else { first }),
            _ => None,
        }
    }
    /// It had been looking forward to it: twice for the air, then. Somebody may be watching who has no hand free.
    pub(super) fn give_up(&mut self, c: &mut Ctx) {
        let fresh = self.rules.n == 0 && self.people.away == 0.0 && c.world.quiet > EMPTY && !c.world.hush;
        if fresh { self.people.air = Some((2, 0.0)) } else { self.finish(c) }
    }
    fn skip_for_the_air(&mut self, c: &mut Ctx) {
        let Some((left, t)) = &mut self.people.air else { return };
        *t += c.dt;
        let (left, t) = (*left, *t);
        match self.rules.st() {
            // It looks to one side, and to the other.
            St::Ready if left == 2 && t > 1.5 => self.rules.press(self.now),
            St::Ready if left == 0 && t > 1.1 => {
                (self.people.air, self.rules.n) = (None, 0);
                if c.world.quiet > EMPTY {
                    self.finish(c);
                } else {
                    // Somebody is back.
                    self.round(c);
                    c.tell(Say::RopeReady);
                    c.bubble.or_not();
                }
            }
            St::Run if self.rules.hop().is_none() && self.now >= self.ideal() => self.rules.press(self.now),
            _ => {}
        }
    }
    /// One of those jumps is done.
    pub(super) fn for_the_air(&mut self) -> bool {
        let Some((left, t)) = &mut self.people.air else { return false };
        *left = left.saturating_sub(1);
        if *left == 0 {
            *t = 0.0;
            self.rules.pause();
        }
        true
    }
    /// Where it looks for people, -1 left to 1 right, and how much it does.
    pub(super) fn looks_for_people(&self) -> Option<(f32, f32)> {
        let (left, t) = self.people.air?;
        let step = |from: f32, to: f32| smooth(from, from + 0.12, t) * smooth(to + 0.12, to, t);
        match left {
            2 => Some((step(0.10, 0.62) - step(0.72, 1.20), smooth(0.0, 0.1, t) * smooth(1.45, 1.3, t))),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::{Act, Flow};
    use crate::pet::{Pet, Pointer};
    use crate::util::Now;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The game, and the words that have popped up there.
    struct Heard(Rope, Rc<RefCell<Vec<&'static str>>>);
    impl Act for Heard {
        fn name(&self) -> &'static str {
            "rope"
        }
        fn busy(&self) -> bool {
            true
        }
        fn wants(&self, at: Vec2, on: Option<crate::rig::Region>) -> bool {
            self.0.wants(at, on)
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            let flow = self.0.step(c);
            let word = self.0.stage.word();
            let mut all = self.1.borrow_mut();
            if !word.is_empty() && all.last() != Some(&word) {
                all.push(word);
            }
            flow
        }
    }

    /// Whoever skips for the first time is told when: in the words of what is under their hand.
    #[test]
    fn it_calls_for_what_they_press() {
        let start = Now { unix: 1.8e9, hour: 15, minute: 0, month: 6, day: 15, weekday: 1 };
        for (means, keys, word) in [(Means::Desk, false, "点！"), (Means::Page, false, "点！"), (Means::Touch, false, "点！"), (Means::Page, true, "按！"), (Means::Keys, true, "按！")] {
            let mut p = Pet::new(1, start);
            (p.memory.born, p.means) = (1.7e9, means);
            p.begin();
            let heard = Rc::new(RefCell::new(vec![]));
            p.play(Box::new(Heard(Rope::new(true), heard.clone())), 0.0);
            for i in 1..60 * 5 {
                p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                // The first one sets the rope going.
                if i == 100 {
                    let at = p.spot + Vec2::new(0.4, -0.5) * p.unit();
                    p.pointer(if keys { Pointer::Key } else { Pointer::Down(at) });
                    p.pointer(Pointer::Up(at));
                }
            }
            assert_eq!(*heard.borrow(), [word], "{means:?}, {keys}");
        }
    }
}
