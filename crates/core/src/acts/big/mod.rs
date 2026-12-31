//! Bigger things it does by itself every few minutes, quietly: it has days of its own.
//!
//! Every one of them is a short film without a word: one idea, one turn, 8 to 20 seconds, and once in a while another
//! ending. It is understood without the few sounds it makes (`SCORE`). What it holds hangs on the hooks of the rig, so that
//! it fits whatever the duck looks like. Cut short, the things are put away in a moment (`Act::pack`).
use super::keys::{k, osc};
use super::walk::{Legs, Walk, CALM};
use super::{gesture, rope::Rope, together, Act, Ctx, Flow};
use crate::grow::temper;
use crate::look;
use crate::mood::Band;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::reach::Reach;
use crate::rig::{Hook, Rig};
use crate::soft::Node;
use crate::util::{back_out, bump, hold, part, smooth, Now};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3, Vec3A};
use std::cell::Cell;
use std::f32::consts::TAU;

mod book;
mod bubbles;
mod butterfly;
mod cocoa;
mod fish;
mod flower;
mod fly;
mod snow;
mod window;

/// Everything it may take up by itself: its films, two of the gestures, and skipping alone.
pub const BAG: &[&str] = &["butterfly", "book", "cocoa", "bubbles", "window", "snow", "flower", "flap", "upend", "rope"];
/// Each has another ending that people hardly ever get to see: once in `SELDOM` times it goes by this name.
pub const RARE: [&str; BAG.len()] = ["hat", "owl", "tophat", "hiccups", "wink", "watched", "corn", "fly", "fish", "parcel"];
const SELDOM: usize = 20;

pub fn by_name(name: &str) -> Option<Box<dyn Act>> {
    Some(match name {
        "butterfly" | "hat" => Box::new(butterfly::Butterfly::new(name == "hat")),
        "book" | "owl" => Box::new(book::Book::new(name == "owl")),
        "cocoa" | "tophat" => Box::new(cocoa::Cocoa::new(name == "tophat")),
        "bubbles" | "hiccups" => Box::new(bubbles::Bubbles::new(name == "hiccups")),
        "window" | "wink" => Box::new(window::Window::new(name == "wink")),
        "snow" | "watched" => Box::new(snow::Snow::new(name == "watched")),
        "flower" | "corn" => Box::new(flower::Flower::new(name == "corn")),
        "fly" => Box::new(fly::Fly::default()),
        "fish" => Box::new(fish::Fish::default()),
        "rope" => Box::new(Rope::new(false)),
        "parcel" => Box::new(Rope::parcel()),
        _ => return gesture::by_name(name),
    })
}
/// All that goes by a name here.
pub fn all() -> impl Iterator<Item = &'static str> {
    BAG.iter().chain(&RARE).copied()
}

/// Does it go with the season and the hour? Butterflies want warm days, cocoa wants cold ones.
fn suits(name: &str, now: Now) -> bool {
    match name {
        "butterfly" => (3..=11).contains(&now.month) && (7..18).contains(&now.hour),
        "cocoa" | "window" => !(4..=10).contains(&now.month),
        "snow" => matches!(now.month, 12 | 1 | 2),
        _ => true,
    }
}

/// The next one out of the bag, and never the last one again. When it is low, it does only little things.
pub fn pick(p: &mut Pet) -> Option<Box<dyn Act>> {
    if p.mood.band() < Band::Calm {
        return gesture::small(p);
    }
    // Or it shows us what it has learned at school.
    if let Some(a) = super::skill::plays(p) {
        return Some(a);
    }
    // Now and then it practises what the two of them have done together.
    if p.rng.chance(PRACTISES) {
        if let Some((name, a)) = together::alone(p, p.brain.film) {
            p.brain.film = name;
            return Some(a);
        }
    }
    by_name(lot(p)?)
}
const PRACTISES: f32 = 0.25;
fn lot(p: &mut Pet) -> Option<&'static str> {
    let (now, last) = (p.now, p.brain.film);
    // (What it leans to most comes whenever it is drawn, and all the rest so much more seldom.)
    let leans = BAG.iter().map(|n| temper::leans(&p.memory, n)).collect::<Vec<_>>();
    let most = leans.iter().copied().fold(0.0, f32::max);
    let mut draw = || {
        let i = p.bags.draw("big", BAG.len(), &mut p.rng);
        (i, leans[i] >= most || p.rng.chance(leans[i] / most))
    };
    let i = (0..2 * BAG.len()).map(|_| draw()).find(|&(i, may)| may && BAG[i] != last && suits(BAG[i], now))?.0;
    p.brain.film = BAG[i];
    // A bag for each of them, too: so nobody has bad luck for months.
    let rare = p.bags.draw(RARE[i], SELDOM, &mut p.rng) == 0;
    Some(if rare { RARE[i] } else { BAG[i] })
}

/// Never twice quite the same: which side it turns to (0: not yet decided), and how fast it goes.
#[derive(Clone, Copy, Default)]
struct Take {
    side: f32,
    rate: f32,
}

impl Take {
    /// Decides in the first step. Returns the seconds of the film now and before this step, and the side.
    fn roll(&mut self, c: &mut Ctx) -> (f32, f32, f32) {
        if self.side == 0.0 {
            *self = Take { side: c.rng.sign(), rate: c.rng.range(0.95, 1.08) };
        }
        (c.t * self.rate, (c.t - c.dt).max(0.0) * self.rate, self.side)
    }
}

/// The set of a film that needs much room: it may have to go some steps for that.
#[derive(Default)]
struct Set {
    legs: Option<Box<Legs>>,
    /// So many seconds of the act have gone by on the way.
    late: f32,
}

impl Set {
    /// Before `Take::roll`, for a film that reaches so far on its side, and so far on the other one (duck units): it turns to
    /// where there is room for that. If that is not enough, it first goes to where there is, or to the middle of a screen that
    /// is too narrow for it; while people type it stands still. True as soon as it is there: the time of the film begins then.
    fn ready(&mut self, c: &mut Ctx, take: &mut Take, own: f32, other: f32) -> bool {
        let first = take.side == 0.0;
        if first {
            *take = Take { side: c.side(own, other), rate: c.rng.range(0.95, 1.08) };
        }
        let (a, u) = (c.area, c.full());
        let (left, right) = if take.side > 0.0 { (other, own) } else { (own, other) };
        let (low, high) = (a.x + left * u, a.x + a.w - right * u);
        let x = if low < high { c.spot.x.clamp(low, high) } else { 0.5 * (low + high) };
        if first && (x - c.spot.x).abs() > ALMOST * u {
            self.legs = Some(Box::default());
        }
        if let Some(legs) = &mut self.legs {
            let typing = c.world.typing;
            let s = legs.go(c, (!typing).then_some(vec2(x, c.spot.y)), CALM);
            if typing || !s.still || s.there < 0.25 {
                return false;
            }
            *c.pose = Pose::default();
            (self.legs, self.late) = (None, c.t);
        }
        c.t -= self.late;
        true
    }
    /// The film is over. If it has gone some steps for that, it goes home again.
    fn over(&self, c: &Ctx) -> Flow {
        if self.late > 0.0 { Flow::Then(Box::new(Walk::to(*c.home))) } else { Flow::Done }
    }
}
/// So much of a film may be missing at its side before the duck goes anywhere for that.
const ALMOST: f32 = 0.3;

/// What it has in hand, by number: where each thing was last seen. Cut short, they drop from there and shrink away.
#[derive(Default)]
pub(in crate::acts) struct Things {
    seen: [Cell<Option<Affine3A>>; 3],
    /// Seconds since it was cut short.
    left: Option<f32>,
}

/// So long it takes to put everything away.
const AWAY: f32 = 0.3;

impl Things {
    /// For `Act::pack`.
    pub(in crate::acts) fn pack(&mut self, dt: f32) -> bool {
        let t = self.left.unwrap_or(0.0) + dt;
        self.left = Some(t);
        t < AWAY && self.seen.iter().any(|s| s.get().is_some())
    }
    /// How much of everything is still there, 0 to 1.
    fn size(&self) -> f32 {
        self.left.map_or(1.0, |t| 1.0 - smooth(0.0, AWAY, t))
    }
    /// A new picture begins.
    pub(in crate::acts) fn clear(&self) {
        if self.left.is_none() {
            self.seen.iter().for_each(|s| s.set(None));
        }
    }
    /// Where a thing goes in this picture.
    pub(in crate::acts) fn put(&self, i: usize, place: Affine3A) -> Affine3A {
        let Some(t) = self.left else {
            self.seen[i].set(Some(place));
            return place;
        };
        let mut p = sized(self.seen[i].get().unwrap_or(place), self.size());
        p.translation.y -= 4.0 * t * t;
        p
    }
}

/// It turns its back on us, rummages, and swings round with something in its wings. `u`: seconds since it began; it takes
/// `FETCH`. The other way round it puts the thing away. True while the thing is there: it comes and goes behind the body.
pub(in crate::acts) fn fetch(p: &mut Pose, u: f32, s: f32) -> bool {
    let (go, come) = (back_out(part(0.10, 0.42, u)), back_out(part(0.68, 1.02, u)));
    // Once around, half of it at a time.
    let turn = 0.5 * go - 0.03 * hold(u, 0.24, 0.10, 0.14) + 0.5 * come;
    p.yaw += TAU * s * if turn > 0.5 { turn - 1.0 } else { turn };
    let (away, busy) = (hold(u - 0.08, 0.92, 0.2, 0.3), hold(u - 0.36, 0.34, 0.06, 0.10));
    p.at.y += 0.05 * (bump(part(0.10, 0.34, u)) + bump(part(0.68, 0.92, u)));
    p.squash += 0.04 * (k!(u; 0 0, 0.10 -1, 0.22 0.6, 0.38 -0.6, 0.50 0) + k!(u; 0.56 0, 0.68 -1, 0.80 0.7, 0.95 -0.7, 1.08 0));
    p.head += vec3(-0.12 * busy, 0.30 * s * (hold(u, 0.34, 0.12, 0.2) + hold(u - 0.60, 0.30, 0.10, 0.2)), 0.06 * busy * osc(u - 0.36, 6.0));
    p.lean.z += 0.05 * busy * osc(u - 0.36, 6.0);
    p.tail.x += 0.9 * busy * osc(u - 0.30, 6.0);
    p.curious *= 1.0 - away;
    u > 0.5
}
pub(in crate::acts) const FETCH: f32 = 1.10;

/// Sits down on its behind, the soles of its feet towards us.
pub(in crate::acts) fn sit(p: &mut Pose, k: f32) {
    p.hips.y -= 0.07 * k;
    p.squash *= 1.0 - 0.07 * k;
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at += vec3(0.13 * m, 0.03, 0.42) * k;
        f.pitch += 1.05 * k;
        f.yaw += 0.30 * k;
    }
}

/// Beside a soft part of the duck in this pose: where something flies off.
pub(in crate::acts) fn near(p: &Pose, part: Node, off: Vec3) -> Vec2 {
    Rig::place(p, look::NODES[part as usize].0 + off).truncate()
}

/// Through places at their times, without stopping at any.
fn way(t: f32, a: &[(f32, Vec3)]) -> Vec3 {
    let i = a.partition_point(|q| q.0 <= t);
    if i == 0 || i == a.len() {
        return a[i.saturating_sub(1)].1;
    }
    let ((u, p), (v, q)) = (a[i - 1], a[i]);
    let speed = |i: usize| {
        let (a, b) = (a[i.saturating_sub(1)], a[(i + 1).min(a.len() - 1)]);
        (b.1 - a.1) / (b.0 - a.0)
    };
    let (k, len) = (part(u, v, t), v - u);
    let (k2, k3) = (k * k, k * k * k);
    p * (2.0 * k3 - 3.0 * k2 + 1.0) + q * (3.0 * k2 - 2.0 * k3) + (speed(i - 1) * (k3 - 2.0 * k2 + k) + speed(i) * (k3 - k2)) * len
}

/// Between the tips of its wings: something it holds with both, turned with its chest. `off`: from there, in its own axes.
pub(in crate::acts) fn held(rig: &Rig, off: Vec3) -> Affine3A {
    let (a, b, c) = (rig.hook(Hook::WingL), rig.hook(Hook::WingR), rig.hook(Hook::Chest));
    Affine3A { matrix3: c.matrix3, translation: (a.translation + b.translation) * 0.5 + c.matrix3 * Vec3A::from(off) }
}

/// The same, but told by the wing on the side `s` alone: the other one may leave.
fn kept(rig: &Rig, s: f32, off: Vec3) -> Affine3A {
    let (tip, c) = (rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR }), rig.hook(Hook::Chest));
    let p = c.inverse().transform_point3a(tip.translation) * Vec3A::new(0.0, 1.0, 1.0);
    Affine3A { matrix3: c.matrix3, translation: c.transform_point3a(p + Vec3A::from(off)) }
}

/// The wing on the side `m` lies on that side of a thing before the belly: so far from the middle, and so high. Then the
/// thing itself is `kept` by its tip, no longer before it.
pub(in crate::acts) fn grasp(c: &Ctx, m: f32, wide: f32, high: f32, grip: f32) -> Reach {
    let on = |x: f32, y: f32, z: f32| Rig::drawn(c.pose, c.soft, vec3(x * m, y, z));
    Reach {
        to: on(wide, high, 0.68),
        along: (on(0.20, high - 0.30, 1.0) - on(0.42, high, 0.80)).normalize_or(Vec3::Z),
        out: (on(0.6, high, 1.2) - on(0.2, high, 1.0)).normalize_or(Vec3::X * m),
        round: 0.30,
        grip,
    }
}

/// Between two places, turning the short way.
pub(in crate::acts) fn between(a: &Affine3A, b: &Affine3A, t: f32) -> Affine3A {
    let ((s, q, p), (r, o, k)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_scale_rotation_translation(s.lerp(r, t), q.slerp(o, t), p.lerp(k, t))
}

/// The same place, the thing itself smaller.
pub(in crate::acts) fn sized(place: Affine3A, size: f32) -> Affine3A {
    place * Affine3A::from_scale(Vec3::splat(size.max(1e-3)))
}

/// Moved and turned in its own axes.
pub(in crate::acts) fn shifted(place: Affine3A, p: Vec3, turn: Quat) -> Affine3A {
    place * Affine3A::from_rotation_translation(turn, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::idle::Idle;
    use std::collections::BTreeSet;

    fn pet(seed: u64) -> Pet {
        let noon = Now { unix: 1_781_524_800.0, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut p = Pet::new(seed, noon);
        p.memory.born = noon.unix - 1e6;
        p.mood.set(75.0);
        p.begin();
        p
    }
    /// Plays the film `name` for so many seconds. False: it has ended by itself.
    fn run(p: &mut Pet, name: &str, secs: f32, mut each: impl FnMut(&Pet)) -> bool {
        let (film, start) = (p.doing(), p.now);
        for i in 1..=(secs * 60.0) as i32 {
            p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
            if p.doing() != film {
                return false;
            }
            each(p);
        }
        assert!(p.pose.head.is_finite(), "{name}");
        true
    }

    #[test]
    fn the_bag_goes_with_season_and_hour() {
        for month in 1..=12 {
            for hour in [2, 12, 21] {
                let mut p = pet(month as u64 * 100 + hour as u64);
                (p.now.month, p.now.hour) = (month, hour);
                let all: Vec<&str> = (0..60).map(|_| pick(&mut p).expect("nothing to do").name()).collect();
                assert!(all.windows(2).all(|w| w[0] != w[1]), "twice in a row: {all:?}");
                let mut want = BTreeSet::from(["book", "bubbles", "flower", "flap", "upend", "rope"]);
                if hour == 12 && (3..=11).contains(&month) {
                    want.insert("butterfly");
                }
                if month < 4 || month > 10 {
                    want.extend(["cocoa", "window"]);
                }
                if month == 12 || month < 3 {
                    want.insert("snow");
                }
                assert_eq!(BTreeSet::from_iter(all), want, "month {month}, {hour} h");
            }
        }
    }

    #[test]
    fn no_films_when_it_is_low() {
        let mut p = pet(3);
        p.mood.set(20.0);
        for _ in 0..40 {
            let name = pick(&mut p).map_or("", |a| a.name());
            assert!(all().all(|n| n != name), "{name}");
        }
    }

    /// Once in twenty times. Out of a hundred that is never less than two, and never more than nine.
    #[test]
    fn every_one_of_them_seldom_ends_in_another_way() {
        let (mut p, mut seen) = (pet(5), [const { Vec::new() }; BAG.len()]);
        while seen.iter().any(|s| s.len() < 300) {
            // Butterflies come in summer, snow falls in winter.
            p.now.month = 7 - p.now.month;
            let name = lot(&mut p).expect("nothing to do");
            let i = BAG.iter().zip(RARE).position(|(a, b)| name == *a || name == b).expect("a stranger");
            seen[i].push(name != BAG[i]);
        }
        for (s, name) in seen.iter().zip(BAG) {
            for w in s.windows(100) {
                let n = w.iter().filter(|r| **r).count();
                assert!((2..=9).contains(&n), "{name}: {n} of a hundred");
            }
        }
    }

    /// The films that are made here, and not a gesture or a game.
    fn films() -> impl Iterator<Item = &'static str> {
        all().filter(|n| !["flap", "upend", "rope"].contains(n))
    }
    /// How far head, body and limbs went between two steps. (The eyes may flit.)
    fn jump(a: &Pose, b: &Pose) -> f32 {
        let body = [a.head - b.head, a.lean - b.lean, a.hips - b.hips, a.crane - b.crane].map(|d| d.length()).into_iter();
        let limbs = (0..2).flat_map(|i| {
            let (v, w, f, g) = (a.wing[i], b.wing[i], a.foot[i], b.foot[i]);
            [v.raise - w.raise, 0.5 * (v.swing - w.swing), (f.at - g.at).length(), f.pitch - g.pitch].map(f32::abs)
        });
        body.chain(limbs).fold(4.0 * (a.squash - b.squash).abs(), f32::max)
    }
    /// 8 to 20 seconds, the other endings a little longer, whichever side and speed chance has chosen; and never a jump.
    #[test]
    fn every_film_runs_smoothly_and_ends() {
        for name in films() {
            for seed in 1..6 {
                let mut p = pet(seed);
                if seed == 5 {
                    // At the edge of the screen, from where it may have to go some steps first.
                    p.spot.x = 100.0;
                    p.home = p.spot;
                }
                p.play(by_name(name).expect("no such film"), 0.3);
                let mut was = (p.pose, p.spot);
                let mut smooth = |p: &Pet| {
                    // (Wings that beat, and feet caught in a rope or on their way, may.)
                    let far = jump(&was.0, &p.pose);
                    assert!(far < 0.25 || p.spot != was.1 || ["fly", "parcel"].contains(&name), "{name} jumps by {far}, {} s after noon", (p.now.unix - 1_781_524_800.0) as f32);
                    was = (p.pose, p.spot);
                };
                assert!(run(&mut p, name, 8.0, &mut smooth), "{name} is too short");
                assert!(!run(&mut p, name, 18.5, &mut smooth), "{name} is too long");
            }
        }
    }

    /// Within a second: the butterfly needs that long to get away.
    #[test]
    fn cut_short_everything_is_put_away() {
        for name in films() {
            for k in 0..16 {
                let mut p = pet(k);
                p.play(by_name(name).expect("no such film"), 0.3);
                run(&mut p, name, 1.2 + 0.9 * k as f32, |_| {});
                p.frame();
                p.play(Box::new(Idle::new(60.0)), 0.3);
                run(&mut p, name, 0.9, |_| {});
                assert!(p.rest.is_none(), "{name} still lies about after {k}");
            }
        }
    }
}
