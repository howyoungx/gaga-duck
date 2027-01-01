//! Its menu is open, and it reads along. What people have their pointer on is to be seen on it: at something to eat it grows, at a game
//! it cannot stand still, and at something that looks like work it gets smaller and smaller. At what they need (to hide it, to quit, to
//! call it, its bed, quiet company, the settings) there is nothing to be seen at all: nobody is to think twice about that because of a
//! face.
//!
//! When the menu closes and nothing was chosen, it has of course not looked.
use crate::acts::keys::{osc, wings};
use crate::acts::sign;
use crate::acts::together::DEEDS;
use crate::lines::Say;
use crate::menu::id;
use crate::mien;
use crate::pet::Pet;
use crate::pose::{Pose, LIMP};
use crate::props::food;
use crate::touch::Press;
use crate::util::{back_out, hold, part, smooth};
use glam::Vec2;

/// So long it takes to take to a line, and to leave it (seconds).
const TURN: f32 = 0.15;
/// It must have read for so long, if it is to say afterwards that it has not.
const READ: f32 = 0.4;
/// So long it looks at the sky then.
const SKY: f32 = 1.2;
/// Sadder than that it has no eyes for a menu.
const LEVEL: f32 = 20.0;

/// What it has found there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sight {
    /// Something to eat. True: what it likes best.
    Food(bool),
    /// The same, after so many meals that not a grain would go in.
    Full,
    Game,
    /// Which of the things to do together.
    Deed(usize),
    Sign,
    /// Up there. It has not looked at any menu.
    Sky,
}

struct Look {
    at: Sight,
    /// Seconds since it has begun, and how much there is of it, 0 to 1.
    t: f32,
    k: f32,
}

#[derive(Default)]
pub struct Reads {
    /// The line that is marked in the menu, if that is one for it; and for how long.
    line: u32,
    now: Option<Sight>,
    since: f32,
    looks: Vec<Look>,
    /// Seconds it has read in this menu. That was closed just now. Something was chosen in it.
    read: f32,
    shut: bool,
    chosen: bool,
}

impl Reads {
    /// The menu is open now. (What was chosen without one, with a button of a page, has nothing to do with this one.)
    pub(crate) fn begin(&mut self) {
        (self.line, self.now, self.shut, self.chosen) = (0, None, false, false);
    }
    pub(crate) fn end(&mut self) {
        (self.line, self.now, self.shut) = (0, None, true);
    }
    /// Something of it is to be seen.
    pub(crate) fn lively(&self) -> bool {
        !self.looks.is_empty()
    }
}

impl Pet {
    /// The menu is open, and this line of it is marked: its number, or that of the first line behind it, if it opens more of them. 0: none.
    pub fn over(&mut self, line: u32) {
        if self.reads.line != line {
            (self.reads.now, self.reads.line, self.reads.since) = (self.sees(line), line, 0.0);
        }
    }
    /// Something was chosen in it, whatever comes of that: maybe before it is closed, maybe afterwards. (`command` says so by itself.)
    pub fn chose(&mut self) {
        self.reads.chosen = true;
    }
    fn sees(&self, line: u32) -> Option<Sight> {
        let nth = |base: u32, n: usize| (base..base + n as u32).contains(&line).then(|| (line - base) as usize);
        if let Some(k) = nth(id::EAT, food::NAMES.len()) {
            let born = self.memory.born;
            return Some(if self.mood.full(self.now) { Sight::Full } else { Sight::Food(born > 0.0 && food::favourite(born) == k) });
        }
        // Whoever does not want it to talk back does not want it to look for a way out, either.
        let meek = self.settings.sass == 0;
        nth(id::DO, DEEDS.len()).map(|k| if meek { Sight::Game } else { Sight::Deed(k) })
            .or(matches!(line, id::ANY | id::ROPE | id::CATCH).then_some(Sight::Game))
            .or(nth(id::SIGN, sign::CHOICES).map(|_| Sight::Sign))
    }
}

/// Lays that over what it does, in every step.
pub(crate) fn wear(p: &mut Pet, pose: &mut Pose, dt: f32) {
    let free = p.act.name() == "idle" && p.press == Press::None && p.mood.level >= LEVEL && !p.hidden && !p.holds();
    let r = &mut p.reads;
    let now = r.now.filter(|_| free && p.brain.menu > 0.0);
    let mut starts = now;
    if std::mem::take(&mut r.shut) {
        let read = std::mem::take(&mut r.read);
        if !std::mem::take(&mut r.chosen) && read >= READ && free {
            starts = Some(Sight::Sky);
        }
    }
    if starts.is_some() && starts != r.looks.last().map(|l| l.at) {
        r.looks.extend(starts.map(|at| Look { at, t: 0.0, k: 0.0 }));
    }
    if starts == Some(Sight::Sky) && p.settings.talk && !p.world.typing && p.bags.open("reads", 0, 4, &mut p.rng) == 0 {
        p.say(Say::Passed);
    }
    let r = &mut p.reads;
    r.since += dt;
    r.read += if now.is_some() { dt } else { 0.0 };
    let last = r.looks.len().wrapping_sub(1);
    for (i, l) in r.looks.iter_mut().enumerate() {
        let stays = i == last && if l.at == Sight::Sky { free && l.t < SKY } else { now == Some(l.at) };
        l.t += dt;
        l.k = (l.k + if stays { dt } else { -dt } / TURN).clamp(0.0, 1.0);
    }
    r.looks.retain(|l| l.k > 0.0);
    // On which side of it the menu is.
    let you = p.hand.pointer.map_or(1.0, |q| if q.x < p.spot.x { -1.0 } else { 1.0 });
    for l in &p.reads.looks {
        let (t, k) = (l.t, smooth(0.0, 1.0, l.k));
        // It cannot take its eyes off that; and from line to line its head goes down a little.
        let mut reads = 1.0;
        match l.at {
            Sight::Food(best) => craves(pose, t, k, best),
            Sight::Full => full(pose, t, k),
            Sight::Game => eager(pose, t, k),
            Sight::Sign => straight(pose, t, k),
            Sight::Deed(n) => {
                (DEEDS[n].seen)(pose, t, k, you);
                reads = 0.0;
            }
            Sight::Sky => {
                sky(pose, t, k, you);
                reads = 0.0;
            }
        }
        pose.curious += (1.5 * reads - pose.curious) * k;
        pose.head.x -= 0.07 * hold(p.reads.since, 0.22, 0.05, 0.14) * reads * k;
    }
}

/// Something to eat: it gets longer and longer, and its tail says how much it would like this.
fn craves(p: &mut Pose, t: f32, k: f32, best: bool) {
    let much = if best { 1.0 } else { 0.6 };
    let up = back_out(part(0.0, 0.32, t)) * k;
    mien::CRAVING.looking(0.0, 0.0).strong(0.75 + 0.35 * much).on(p, k);
    p.squash += (0.05 + 0.04 * much) * up;
    p.crane.y += 0.045 * up;
    p.tail += Vec2::new((0.3 + 0.7 * much) * osc(t, if best { 5.0 } else { 3.2 }), 0.35 * much) * k;
    // It has to swallow.
    let u = t % 1.9;
    p.head.x -= 0.10 * hold(u - 0.95, 0.36, 0.10, 0.18) * k;
    if best {
        p.wing.iter_mut().for_each(|w| w.raise += 0.42 * osc(t, 2.5).abs() * k);
    }
}
/// No, really: it blows up its cheeks and shakes its head.
fn full(p: &mut Pose, t: f32, k: f32) {
    mien::RESIGNED.on(p, k);
    p.cheek = p.cheek.map(|c| c + 0.7 * smooth(0.05, 0.4, t) * k);
    p.head.y += 0.20 * osc(t - 0.15, 1.9) * hold(t - 0.15, 1.05, 0.10, 0.35) * k;
    p.lean.x -= 0.03 * k;
}
/// A game: it goes up and down on its feet.
fn eager(p: &mut Pose, t: f32, k: f32) {
    let up = osc(t, 1.35).abs();
    mien::HAPPY.on(p, k);
    p.squash += (0.075 * up - 0.03) * k;
    p.at.y += 0.05 * up * up * k;
    p.wing.iter_mut().for_each(|w| w.raise += (0.25 + 0.35 * up) * k);
    p.tail += Vec2::new(0.5 * osc(t, 2.7), 0.2) * k;
}
/// The sign: somebody will want to have a straight duck behind that.
fn straight(p: &mut Pose, t: f32, k: f32) {
    let up = back_out(part(0.0, 0.30, t)) * k;
    mien::SMILE.on(p, k);
    p.squash += 0.06 * up;
    p.lean.x += 0.07 * up;
    p.head.x += 0.05 * up;
    p.wing.iter_mut().for_each(|w| w.swing -= 0.25 * up);
}
/// Something that looks like work: it is not here. Smaller and smaller it gets, and looks somewhere else; only now and then an eye
/// comes round: is that arrow still there? (What `Deed::seen` is, if a deed has nothing of its own.)
pub(crate) fn shrinks(p: &mut Pose, t: f32, k: f32, you: f32) {
    let down = smooth(0.0, 0.9, t) * k;
    let asks = hold(t % 2.4 - 1.35, 0.5, 0.10, 0.10) * k;
    mien::SPEECHLESS.looking(-0.95 * you, 0.35).on(p, k * (1.0 - asks));
    mien::KEEN.looking(0.9 * you, 0.1).shut().on(p, asks);
    p.squash -= 0.15 * down;
    p.crane.y -= 0.05 * down;
    p.head.y -= 0.40 * you * smooth(0.05, 0.40, t) * (k - 0.55 * asks);
    p.head.z += 0.06 * you * down;
    p.tuft += LIMP * 0.55 * down;
    // Whoever has no wings cannot lift anything.
    p.wing.iter_mut().for_each(|w| w.swing -= 0.75 * down);
    p.curious *= 1.0 - k;
}
/// It was somewhere else with its thoughts all the time.
fn sky(p: &mut Pose, t: f32, k: f32, you: f32) {
    let sways = osc(t - 0.2, 0.9) * k;
    mien::CURIOUS.looking(-0.5 * you, 1.0).on(p, k);
    p.head.x += 0.34 * k;
    p.head.y -= 0.38 * you * k;
    p.hips.x += 0.04 * sways;
    p.roll += 0.04 * sways;
    let (raise, swing) = (p.wing[0].raise, p.wing[0].swing);
    wings(p, raise + (0.22 - raise) * k, swing + (-0.75 - swing) * k);
    p.curious *= 1.0 - k;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::idle::Idle;
    use crate::acts::rope::Rope;
    use crate::touch::Pointer;
    use crate::util::Now;

    const DT: f32 = 1.0 / 60.0;

    /// It stands there, people have opened its menu, and their pointer is in that.
    fn duck() -> Pet {
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(7, now);
        p.memory.born = now.unix - 40.0 * 86_400.0;
        p.memory.knows = u8::MAX;
        p.mood.level = 70.0;
        p.play(Box::new(Idle::new(9e9)), 0.0);
        run(&mut p, 0.5);
        p.pointer(Pointer::Move(p.spot + Vec2::new(150.0, -90.0)));
        p.menu();
        p
    }
    fn run(p: &mut Pet, secs: f32) {
        for _ in 0..(secs / DT).round() as usize {
            p.tick(DT, p.now.later(DT as f64));
        }
    }
    /// So much is to be seen of it on a duck that just stands there: how tall it is, where its head and its wings are, its beak, its
    /// cheeks, its eyes.
    fn seen(p: &mut Pet) -> [f32; 11] {
        let mut o = Pose { curious: 1.0, ..Pose::default() };
        wear(p, &mut o, DT);
        let f = &o.face;
        [o.squash - 1.0, o.at.y, o.head.x, o.head.y, o.head.z, o.crane.y, o.wing[0].raise, o.wing[0].swing, o.beak, o.cheek[0], f.eye[0].upper - Pose::default().face.eye[0].upper]
    }
    fn most(a: &[f32]) -> f32 {
        a.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    fn after(p: &mut Pet, secs: f32) -> f32 {
        (0..(secs / DT).round() as usize).fold(0.0, |_, _| most(&seen(p)))
    }
    /// All that is for it.
    fn lines() -> Vec<u32> {
        let foods = (0..food::NAMES.len() as u32).map(|k| id::EAT + k);
        foods.chain([id::ROPE, id::CATCH, id::SIGN]).chain((0..DEEDS.len() as u32).map(|k| id::DO + k)).collect()
    }

    #[test]
    fn what_they_point_at_is_seen_on_it_and_then_it_stands_as_before() {
        for line in lines() {
            let mut p = duck();
            assert_eq!(after(&mut p, 0.5), 0.0);
            p.over(line);
            assert!(after(&mut p, 0.25) > 0.05, "nothing to be seen soon at line {line}");
            assert!((0..90).map(|_| most(&seen(&mut p))).fold(0.0, f32::max) > 0.15, "not much to be seen at line {line}");
            p.over(0);
            assert_eq!(after(&mut p, 2.0 * TURN), 0.0, "line {line} leaves something behind");
        }
        // At something to eat it grows, at something to do it shrinks.
        for (line, taller) in [(id::EAT, true), (id::DO, false)] {
            let mut p = duck();
            p.over(line);
            after(&mut p, 1.0);
            let by = seen(&mut p)[0];
            assert!(if taller { by > 0.04 } else { by < -0.10 }, "{by} at line {line}");
        }
    }

    #[test]
    fn what_people_need_leaves_it_cold() {
        use id::*;
        let mut p = duck();
        let all = [HIDE, QUIT, HELP, SHOW, CALL, BED, UP, ROAM, AUTOSTART, TALK, SIT, SNACK, LAMP, WRITE, SIZE, LOUD, CLINGY, SASS, QUIET, QUIET + 1, ENOUGH, SIGN_DOWN, COPY, BEDS, WAKES, HOURS, DAYS, EVENING, MORNING, NOW, RETURN, EVE, 0xE000];
        for line in all {
            p.over(line);
            assert_eq!(after(&mut p, 0.5), 0.0, "line {line}");
        }
        // And it has nothing to say about that afterwards.
        p.menu_closed();
        assert_eq!(after(&mut p, 1.0), 0.0);
    }

    #[test]
    fn it_reads_only_when_it_has_nothing_else_to_do() {
        let cases: [(&str, fn(&mut Pet)); 6] = [
            ("sad", |p| p.mood.level = 15.0),
            ("in a game", |p| p.play(Box::new(Rope::new(true)), 0.0)),
            ("hidden", |p| p.hidden = true),
            ("asleep", |p| p.play(Box::new(crate::acts::sleep::Sleep::new("asleep")), 0.0)),
            ("behind a sign", |p| p.command(id::SIGN)),
            ("with its menu shut", |p| p.menu_closed()),
        ];
        for (what, makes) in cases {
            let mut p = duck();
            makes(&mut p);
            if what == "behind a sign" {
                run(&mut p, 2.0);
                p.menu();
            }
            p.over(id::DO);
            assert_eq!(after(&mut p, 0.6), 0.0, "{what}");
        }
        // In somebody's hand.
        let mut p = duck();
        p.menu_closed();
        run(&mut p, 1.0);
        p.frame();
        p.pointer(Pointer::Down(p.spot - Vec2::Y * 60.0));
        p.menu();
        p.over(id::DO);
        assert_eq!(after(&mut p, 0.6), 0.0);
        // Those who do not want it to talk back see it look forward to everything.
        let mut p = duck();
        p.settings.sass = 0;
        p.over(id::DO);
        after(&mut p, 0.4);
        assert!((0..60).all(|_| seen(&mut p)[0] > -0.04));
    }

    #[test]
    fn a_pointer_that_looks_for_a_line_is_not_there_to_tease_it() {
        // Up and down before its face, first in its menu and then without one.
        let teased = |menu: bool| {
            let mut p = duck();
            if !menu {
                p.menu_closed();
            }
            (0..240).any(|i| {
                p.pointer(Pointer::Move(p.spot + Vec2::new(0.9, if i / 8 % 2 == 0 { -0.8 } else { -1.4 }) * p.unit()));
                run(&mut p, DT);
                p.doing() == "tease"
            })
        };
        assert!(teased(false) && !teased(true));
    }

    #[test]
    fn afterwards_it_has_not_looked() {
        // How far its head goes up, and whether it speaks: read for so long, and then this happens.
        let up = |secs: f32, then: fn(&mut Pet)| {
            let mut p = duck();
            p.over(id::EAT);
            after(&mut p, secs);
            then(&mut p);
            let up = (0..40).map(|_| seen(&mut p)[2]).fold(0.0, f32::max);
            let says = p.words().is_some();
            assert_eq!(after(&mut p, 2.0 * SKY), 0.0);
            (up, says)
        };
        let (high, says) = up(1.0, |p| p.menu_closed());
        assert!(high > 0.25 && says, "{high}, {says}");
        // It has only been passed by; something was chosen, as the page and as Windows tell it.
        assert!(up(0.2, |p| p.menu_closed()).0 < 0.10);
        let both: [fn(&mut Pet); 2] = [
            |p| {
                p.command(id::SIZE + 1);
                p.menu_closed();
            },
            |p| {
                p.menu_closed();
                p.command(id::SIZE + 1);
            },
        ];
        for then in both {
            let (high, says) = up(1.0, then);
            assert!(high < 0.10 && !says, "{high}, {says}");
        }
        // A button of the page that they have pressed before they opened it is no choice in it.
        let mut p = duck();
        p.menu_closed();
        after(&mut p, 1.0);
        p.command(id::SIZE + 1);
        p.menu();
        p.over(id::EAT);
        after(&mut p, 1.0);
        p.menu_closed();
        assert!((0..40).any(|_| seen(&mut p)[2] > 0.25));
        // It does not say so every time.
        let mut p = duck();
        let said = (0..40).filter(|_| {
            p.menu();
            p.over(id::EAT);
            after(&mut p, 1.0);
            p.menu_closed();
            // (Nobody turns its clock here: what it said the last time would hang there for ever.)
            p.bubble = Default::default();
            after(&mut p, 2.0);
            p.words().is_some()
        }).count();
        assert_eq!(said, 10);
    }

    /// Somebody runs through all of it.
    #[test]
    fn it_follows_without_a_jerk() {
        for every in [3, 7, 20] {
            let mut p = duck();
            let all = lines();
            let mut was = seen(&mut p);
            for i in 0..40 * every {
                if i % every == 0 {
                    p.over(all[(i / every * 5) % all.len()]);
                }
                if i == 37 * every {
                    p.menu_closed();
                }
                let is = seen(&mut p);
                // (Its wings are quicker than its head; its beak and its lids are as quick as in a blink.)
                let leap = |of: std::ops::Range<usize>| of.map(|k| (is[k] - was[k]).abs()).fold(0.0, f32::max);
                assert!(leap(0..6) < 0.09 && leap(6..8) < 0.16, "{} between two pictures, picture {i}, a new line every {every} (line {}): {was:?} {is:?}", leap(0..8), all[(i / every * 5) % all.len()]);
                was = is;
            }
        }
    }
}
