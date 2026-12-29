//! What is left on it for a while when they have done something together: people see that something has happened, and that it was the
//! two of them. It is small, it comes off by itself, and nothing has to be done about it.
use super::DEEDS;
use crate::acts::Keeps;
use crate::fx::Fx;
use crate::hand::Hold;
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Soft;
use crate::synth::Cue;
use crate::util::{back_out, smooth, Bags, Rng};
use glam::Vec2;

/// One such thing, or more than one: something it wears, how it holds itself, how it feels between fingers.
pub trait Mark {
    /// In every step as long as it is worn: what swings on it, and what becomes of it when fingers get at it. False: it has come off,
    /// people have seen to that (wiped it away, burst it).
    fn step(&mut self, _n: &mut Near) -> bool {
        true
    }
    /// It hangs on a hook of the duck or on its skin (props/headband.rs shows how), so that it goes wherever that goes. `on`: 0 there
    /// is none, 1 it sits; on the way there it goes a little beyond.
    fn draw(&self, _rig: &mut Rig, _cam: &Cam, _on: f32) {}
    /// Laid over whatever posture it is in, whatever it does: wings that stand off, say. `on`: 0 nothing of it, 1 all; over the last
    /// minutes it slowly goes down.
    fn wear(&self, _pose: &mut Pose, _on: f32) {}
    /// -1: as soft as sticky rice, just out of the bath; 1: as firm as rubber, it has trained. That goes slowly, too.
    fn firm(&self) -> f32 {
        0.0
    }
    /// Is a press at this place of the stage meant for the thing itself, and not for the duck under it? Then it gets that
    /// (`Near::pressed`).
    fn over(&self, _at: Vec2) -> bool {
        false
    }
    /// It has something to add as soon as the beak has done: what the duck has for people, a present, say, waits for that.
    fn waits(&self) -> bool {
        false
    }
    /// Pictures a second it needs while the duck keeps still. (While that moves it is drawn along with it.)
    fn pace(&self) -> f32 {
        0.0
    }
}

/// What happens to the duck that wears it.
pub struct Near<'a> {
    pub dt: f32,
    /// 1, and over the last five minutes slowly down to 0.
    pub left: f32,
    /// Which day of it this is (`Past::step`): what is left may be another thing after a while.
    pub step: u32,
    pub pose: &'a Pose,
    /// Their pointer, without a press, on the stage; and how much room there is on the right and on the left of it (duck units).
    pub pointer: Option<Vec2>,
    pub free: [f32; 2],
    /// Fingers hold it, here: `hold.rubbed` is for how long they have rubbed that spot by now.
    pub hold: Option<Hold>,
    /// They have just closed on it, and just let go of it. (For a quick click both come at once.)
    pub taken: Option<Region>,
    pub let_go: Option<Region>,
    /// They have just pressed the thing itself.
    pub pressed: bool,
    /// Seconds since what its beak has said could be read, and since it was busy with a meal, a pinch or a present, for then it may have
    /// more to say: whoever has something to add does not talk over it.
    pub silent: f32,
    /// It has just had something to eat, and is done with that; it has just talked back (balk.rs).
    pub fed: bool,
    pub sassed: bool,
    /// What is said now is heard: people want it to talk, and what it does just now leaves room for that (`Act::mute`). Else nothing that
    /// speaks may move.
    pub heard: bool,
    /// Whatever has left it on it may have been broken off just now: here there is still time for half a sentence. Where it only stands
    /// there, that is, is carried, or goes on to something else they do together: not on its way to bed, not in a goodbye, not with a meal
    /// before it or on the stage of a game; and not when something else has only just been said.
    pub hurries: bool,
    /// Put it here, and its belly says it, on that side of it (`Ctx::mutter`). (Not where people do not want to hear anything.)
    pub mutters: Option<(&'static str, f32)>,
    /// That is such a half one: all of it is there at once, and it goes as soon as it can have been read.
    pub brief: bool,
    pub bags: &'a mut Bags,
    pub soft: &'a mut Soft,
    pub fx: &'a mut Fx,
    pub cues: &'a mut Vec<Cue>,
    pub rng: &'a mut Rng,
    /// What the deed has left for it (`Ctx::keeps`). None after a new start: nothing of that is ever written down.
    pub keeps: &'a mut Keeps,
}

/// Seconds to put it on, and to take it off; and how long before its time is over its posture and its flesh begin to forget it.
const ON: f32 = 0.30;
const OFF: f32 = 0.20;
const FADES: f64 = 300.0;
/// So long a sentence stands there before the next one takes its place, whoever says the one or the other.
const READ: f32 = 2.2;
const BRIEF: f32 = 1.5;
/// What this deed leaves on it is painted on its skin. That is in nobody's way, whatever it does next: it goes along to bed, and into a
/// game. (The deed itself begins with a clean skin.) But it says nothing there: it is not about that.
const PAINTED: &str = "belly";
/// Turned so far away from people (radians) it shows them no belly any more.
const TURNED: f32 = 0.8;

/// There is no room for that on it now.
fn barred(p: &Pet, deed: usize) -> bool {
    p.act.bare() && (p.act.name() == PAINTED || DEEDS.get(deed).is_none_or(|d| d.name != PAINTED))
}

pub struct Worn {
    deed: usize,
    on: f32,
    left: f32,
    what: Box<dyn Mark>,
    /// Fingers were on the duck a moment ago; how often that has been let go by then (`Memory::touched`); and the thing was pressed.
    held: bool,
    count: u32,
    pressed: bool,
    silent: f32,
    /// When it had its last meal; and it talks back now.
    ate: f64,
    sasses: bool,
}

impl Worn {
    fn new(deed: usize, what: Box<dyn Mark>, p: &Pet) -> Self {
        Worn { deed, on: 0.0, left: 1.0, what, held: false, count: p.memory.touched, pressed: false, silent: 0.0, ate: ate(p), sasses: sasses(p) }
    }
    pub fn deed(&self) -> usize {
        self.deed
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.on > 0.0 {
            self.what.draw(rig, cam, back_out(self.on));
        }
    }
    pub fn wear(&self, pose: &mut Pose) {
        self.what.wear(pose, smooth(0.0, 1.0, self.on) * self.left);
    }
    pub fn firm(&self) -> f32 {
        self.what.firm() * self.on * self.left
    }
    pub fn waits(&self) -> bool {
        self.what.waits()
    }
    pub fn pace(&self) -> f32 {
        if self.on < 1.0 { crate::pace::USUAL } else { self.what.pace() }
    }
    /// Somebody presses here (on the stage). True: that was for the thing.
    pub fn press(&mut self, at: Vec2) -> bool {
        let yes = self.on >= 1.0 && self.what.over(at);
        self.pressed |= yes;
        yes
    }
    /// The same question, and nothing happens.
    pub fn over(&self, at: Vec2) -> bool {
        self.on >= 1.0 && self.what.over(at)
    }
}

fn ate(p: &Pet) -> f64 {
    p.mood.meals.last().copied().unwrap_or_default()
}
fn sasses(p: &Pet) -> bool {
    p.pout.is_some() || p.act.name() == super::BALK
}

/// Puts it on, goes on with it, takes it off: in bed, when something else is in its place (`Act::bare`), and when its time is over.
pub fn tend(p: &mut Pet, dt: f32) {
    let now = p.now.unix;
    if p.memory.mark.is_some_and(|m| m.1 <= now) {
        p.memory.mark = None;
    }
    // (What its belly was just saying hangs beside a mouth that nobody sees now. In the deed itself it also speaks over its back.)
    if p.pose.yaw.abs() > TURNED && p.act.name() != PAINTED {
        p.bubble.turned_away();
    }
    let wants = p.memory.mark.map(|m| m.0).filter(|k| p.act.shows_duck() && !p.act.asleep() && !barred(p, *k));
    if p.worn.is_none() {
        p.worn = wants.and_then(|k| Some(Worn::new(k, (DEEDS.get(k)?.mark?.1)(), p)));
    }
    let (meal, sass, talks) = (ate(p), sasses(p), p.bubble.stood().is_some_and(|t| t < READ));
    let (area, unit) = (p.area(), p.unit());
    let pointer = p.hand.pointer.map(|q| Vec2::new(q.x - p.spot.x, p.spot.y - q.y) / unit);
    let free = [area.x + area.w - p.spot.x, p.spot.x - area.x].map(|far| far / unit);
    let Some(w) = &mut p.worn else { return };
    let stays = wants == Some(w.deed);
    w.on += if stays { dt / ON } else { -dt / OFF };
    if w.on <= 0.0 {
        p.worn = None;
        return;
    }
    w.on = w.on.min(1.0);
    if let Some((_, until)) = p.memory.mark.filter(|_| stays) {
        w.left = ((until - now) / FADES).clamp(0.0, 1.0) as f32;
    }
    let hold = p.hand.hold;
    let let_go = (p.memory.touched != w.count).then(|| p.hand.last_region()).flatten();
    let taken = hold.filter(|_| !w.held).map(|h| h.region).or(let_go.filter(|_| !w.held));
    (w.held, w.count) = (hold.is_some(), p.memory.touched);
    let pressed = std::mem::take(&mut w.pressed);
    let eats = p.act.name() == "feed";
    w.silent = if talks || eats || matches!(p.act.name(), "react" | "give") { 0.0 } else { w.silent + dt };
    let (fed, sassed) = (!eats && std::mem::replace(&mut w.ate, meal) < meal, !std::mem::replace(&mut w.sasses, sass) && sass);
    let (left, silent, pose, heard) = (w.left, w.silent, &p.pose, stays && p.settings.talk && !p.act.mute() && !p.act.bare());
    let time = matches!(p.act.name(), "idle" | "carry") || super::find(p.act.name()).is_some();
    let hurries = stays && p.settings.talk && time && p.bubble.stood().is_none_or(|t| t > BRIEF);
    let step = p.memory.deeds.get(w.deed).map_or(0, |d| d.step);
    let mut near = Near {
        dt, left, step, pose, pointer, free, hold, taken, let_go, pressed, silent, fed, sassed, heard, hurries, mutters: None, brief: false,
        soft: &mut p.soft, fx: &mut p.fx, cues: &mut p.cues, rng: &mut p.rng, bags: &mut p.bags, keeps: &mut p.keeps,
    };
    let (on, mutters, brief) = (w.what.step(&mut near), near.mutters, near.brief);
    if !on && stays {
        p.memory.mark = None;
        p.ask(Ask::Save);
    }
    if let Some((words, side)) = mutters.filter(|_| heard || brief && hurries) {
        p.mutter(words, side);
        if brief {
            p.bubble.at_once();
            p.bubble.wait(BRIEF);
            p.bubble.hush();
        } else {
            p.bubble.wait(READ);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::scene::Scene;
    use super::*;
    use crate::acts::idle::Idle;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// Its wings stand off, it is firm, and there is a bubble beside its head that bursts when it is pressed.
    #[derive(Default)]
    struct Trained(Rc<RefCell<Vec<String>>>);
    const BUBBLE: Vec2 = Vec2::new(1.4, 2.2);
    impl Mark for Trained {
        fn step(&mut self, n: &mut Near) -> bool {
            let mut log = self.0.borrow_mut();
            log.extend(n.taken.map(|r| format!("taken {r:?}")));
            log.extend(n.let_go.map(|r| format!("let go {r:?}")));
            log.extend(n.pressed.then(|| "burst".to_string()));
            !n.pressed
        }
        fn wear(&self, pose: &mut Pose, on: f32) {
            pose.wing.iter_mut().for_each(|w| w.raise += 0.5 * on);
        }
        fn firm(&self) -> f32 {
            1.0
        }
        fn over(&self, at: Vec2) -> bool {
            at.distance(BUBBLE) < 0.2
        }
    }
    fn wears(secs: f64) -> (Scene, Rc<RefCell<Vec<String>>>) {
        let mut s = Scene::new(Box::new(Idle::new(9e9)));
        s.go(1.0);
        let what = Trained::default();
        let log = what.0.clone();
        s.p.memory.mark = Some((0, s.p.now.unix + secs));
        s.p.worn = Some(Worn::new(0, Box::new(what), &s.p));
        (s, log)
    }

    /// What it has done shows in how it holds itself, whatever it does next; it comes and goes without a jerk, and leaves nothing.
    #[test]
    fn it_shows_in_its_posture() {
        let (mut s, _) = wears(1200.0);
        let mut plain = Scene::new(Box::new(Idle::new(9e9)));
        plain.go(1.0);
        let lift = |s: &Scene, plain: &Scene| s.p.pose().wing[0].raise - plain.p.pose().wing[0].raise;
        let mut was = lift(&s, &plain);
        assert_eq!(was, 0.0);
        let firm = |s: &Scene| s.p.worn.as_ref().map_or(0.0, |w| w.firm());
        for i in 0..240 {
            // Half of its last five minutes are gone; and then they are over.
            match i {
                120 => s.p.memory.mark.as_mut().unwrap().1 = s.p.now.unix + 150.0,
                180 => s.p.memory.mark.as_mut().unwrap().1 = s.p.now.unix,
                _ => {}
            }
            s.go(1.0 / 60.0);
            plain.go(1.0 / 60.0);
            let now = lift(&s, &plain);
            assert!((now - was).abs() < 0.08 || matches!(i, 120 | 121), "a jerk of {} at {i}", now - was);
            was = now;
            match i {
                100 => assert!((now - 0.5).abs() < 0.02 && firm(&s) == 1.0, "{now}"),
                170 => assert!((now - 0.25).abs() < 0.03 && (firm(&s) - 0.5).abs() < 0.02, "{now}"),
                _ => assert!(now < 0.6),
            }
        }
        assert!(s.p.worn.is_none() && was.abs() < 0.02, "{was} is left");
    }

    /// Its belly wears a face, and that has something to add: to a meal, to a no. It waits until the beak has said its own, and says
    /// nothing to those who want no talk.
    #[test]
    fn it_can_add_a_word() {
        #[derive(Default)]
        struct Tells(Option<&'static str>);
        impl Mark for Tells {
            fn step(&mut self, n: &mut Near) -> bool {
                self.0 = if n.fed { Some("好吃。") } else if n.sassed { Some("去。") } else { self.0 };
                n.mutters = if n.silent > 0.6 { self.0.take().map(|w| (w, 1.0)) } else { None };
                true
            }
        }
        for talk in [true, false] {
            let mut s = Scene::new(Box::new(Idle::new(9e9)));
            s.go(1.0);
            // (While people type, nothing else comes up.)
            (s.p.settings.talk, s.p.world.typing) = (talk, true);
            s.p.memory.mark = Some((0, s.p.now.unix + 1200.0));
            s.p.worn = Some(Worn::new(0, Box::new(Tells::default()), &s.p));
            for (words, adds) in [("好吃得很。", "好吃。"), ("不去。", "去。")] {
                s.go(9.0);
                assert_eq!(s.p.words(), None);
                s.p.bubble.say(words);
                match adds {
                    "好吃。" => _ = s.p.mood.care(crate::mood::Care::Food(false), s.p.now),
                    _ => s.p.pout = Some(super::super::balk::Pout::new(Some(0), "idle")),
                }
                let (mut said, mut t) = (vec![words.to_string()], 0.0);
                while t < 8.0 {
                    s.go(1.0 / 60.0);
                    t += 1.0 / 60.0;
                    let now = s.p.words().unwrap_or("").to_string();
                    if said.last() != Some(&now) { said.push(now) }
                }
                let all: &[&str] = if talk { &[words, "", adds, ""] } else { &[words, ""] };
                assert_eq!(said, all);
            }
        }
    }

    /// It knows of every pinch, however short; pressed itself it comes off, and nobody has pinched the duck.
    #[test]
    fn fingers_get_at_it() {
        let (mut s, log) = wears(1200.0);
        s.go(1.0);
        let news = || log.borrow_mut().drain(..).collect::<Vec<_>>();
        let belly = Vec2::new(0.0, 0.7);
        assert!(s.down(belly));
        s.go(0.1);
        assert_eq!(news(), ["taken Belly"]);
        s.up(belly);
        s.go(0.1);
        assert_eq!(news(), ["let go Belly"]);
        s.go(3.0);
        assert!(s.down(belly));
        s.up(belly);
        s.go(0.1);
        assert_eq!(news(), ["taken Belly", "let go Belly"]);
        s.go(3.0);
        assert!(s.down(BUBBLE));
        s.up(BUBBLE);
        s.go(0.1);
        assert_eq!(news(), ["burst"]);
        assert!(s.p.memory.mark.is_none());
        s.go(0.5);
        assert!(s.p.worn.is_none() && !s.down(BUBBLE));
    }
}
