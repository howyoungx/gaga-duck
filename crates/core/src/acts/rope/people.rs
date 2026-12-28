//! People: what they press, and what becomes of the game while they are elsewhere: in the menu, in another window, in
//! the kitchen. A game that waits is still a cloth in the middle of the desktop, and a duck that does not go to bed; so
//! it never waits for ever.
use super::rules::{St, REST};
use super::stage::{self, smooth};
use super::{End, Rope, Scene};
use crate::acts::{Ctx, Touch, BREATH, LOST};
use crate::lines::Say;
use crate::pet::{Ask, Means};
use glam::Vec2;
use std::f32::consts::TAU;

/// The pointer may leave the stage for so long; then the game waits; then it is over.
const SLIP: f32 = 0.25;
const GONE: f32 = 8.0;
/// Nobody has touched the computer for so long: the pointer lies where it lay, but people have left.
const EMPTY: f32 = 60.0;
/// They are there, and have forgotten the game.
const FORGOTTEN: f32 = 180.0;
/// Whoever has jumped so often knows what to do: what stands on the ground is told at a glance, and at more of one after a trip.
const KNOWS: u32 = 60;
const GLANCE: [f32; 2] = [0.6, 1.6];
/// Nobody has done anything for so long: what stands there hops, so that it is seen. And again after as long.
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
    /// The pointer has been off the stage for so long; it was on it at least once.
    away: f32,
    seen: bool,
    menu: bool,
    /// Nobody has seen the stage for so long. 0: they do.
    lost: f32,
    /// The rope was stopped while it went round.
    pub held: bool,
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
        self.still > 2.0 && self.count.is_none() && self.air.is_none()
    }
    /// With the space bar, not with a tap: that is what everything written there speaks of.
    pub fn with_keys(&self) -> bool {
        self.keys || self.bar
    }
    /// How long it has been waiting for the next press.
    pub fn waited(&self) -> f32 {
        if self.count.is_some() || self.air.is_some() { 0.0 } else { self.still }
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
                    self.people.closed = true;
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
                Touch::Down(_) => {
                    self.people.bar = false;
                    self.press(c);
                }
                Touch::Gap(secs) => self.miss(c, secs),
                Touch::Away if self.staged() => {
                    let keys = self.people.keys;
                    self.lend(c, false);
                    self.hold_on(c, true);
                    (self.people.menu, self.people.count) = (true, None);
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
        let p = &mut self.people;
        match to {
            _ if c.world.hush => p.away += c.dt,
            Some(to) if !p.keys && !p.bar && matches!(self.scene, Scene::Enter | Scene::Play | Scene::End(_) | Scene::Leave) => {
                let on = stage::holds(to);
                p.away = if on { 0.0 } else { p.away + c.dt };
                p.seen |= on;
            }
            _ => p.away = 0.0,
        }
        if p.away > SLIP {
            self.hold_on(c, true);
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
    /// The game waits. The count stays. `says`: and it says so.
    fn hold_on(&mut self, c: &mut Ctx, says: bool) {
        if self.scene == Scene::Play && self.rules.st() == St::Run && self.people.air.is_none() {
            self.rules.pause();
            self.people.held = true;
            if says && !c.world.hush {
                c.tell(Say::RopeWait);
            }
        }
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
        self.hold_on(c, false);
        let waits = self.waits();
        let p = &mut self.people;
        (p.menu, p.lent, p.lost) = (false, false, p.lost + secs);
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
        (self.people.still, self.people.typing, self.people.count) = (0.0, 0.0, None);
        self.rules.press(at);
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
        let Some(was) = p.count else { return };
        let t = was + c.dt;
        if t >= 0.0 && std::mem::take(&mut p.lent) {
            // Only now: whatever was chosen in the menu may have ended the game meanwhile, and nobody would give it back.
            p.away = 0.0;
            self.lend(c, true);
        }
        let p = &mut self.people;
        let back = p.away <= SLIP;
        if back && was < 0.0 {
            // What it has said about waiting may hang just where the numbers come: they come after it is gone.
            c.bubble.hush();
        }
        // Not before the pointer is back.
        if !back || was < 0.0 && c.bubble.words().is_some() {
            p.count = Some(t.min(-1e-3));
            return;
        }
        p.count = Some(t);
        let beat = self.count_beat();
        if let Some(word) = c.count_in(was, t, beat) {
            self.stage.shout(word, beat);
        }
        if t >= 3.0 * beat {
            // The jump that starts the rope is a present; so it may as well make it itself. The next one is for people.
            (self.people.count, self.people.still) = (None, 0.0);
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
    /// What stands on the ground while it waits for them: what to do next. To those who know, only in passing.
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
        // (It counts, but for the pointer, which is not back yet.)
        let counts = p.count.is_some() && p.away <= SLIP;
        match self.scene {
            Scene::End(_) => (self.t > 1.3).then_some(again),
            Scene::Enter if self.t > 0.35 => Some(first),
            Scene::Play if self.rules.st() == St::Ready && !glance && p.air.is_none() && !counts => {
                Some(if tripped { trip } else if p.held { on } else { first })
            }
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
