//! How they go down, and get up again as if nothing had been: over the rope, one after the other; with the corn, or without; and whoever has
//! run into somebody, or has held on to a cheek for too long. And the rope itself, for it is to blame.
use super::one::Part;
use super::plays::{Rope, LEAP, ROUNDS, TWO};
use super::{msg, words, Aside, Tang, BOX, ROPE, SEATS};
use crate::acts::keys::{k, osc};
use crate::acts::visit::guest::{face, sits, whistles};
use crate::mien;
use crate::pose::Pose;
use crate::rig::Rig;
use crate::synth::{Cue, Sound};
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// The next one goes down so many seconds later; all of them lie there until then, and get up together within so many.
const NEXT: f32 = 0.09;
const RISE: f32 = 1.95;
const UP: f32 = 0.40;
/// It sits on its bottom, and is up again.
pub const SAT: f32 = 1.75;
/// So long a kernel sticks to a beak.
pub const STUCK: f32 = 2.1;

#[derive(Clone, Copy)]
pub struct Fall {
    /// Seconds since the rope was caught, and how many after that this one goes.
    pub t: f32,
    pub at: f32,
    /// To the right (1), to the left (-1), or straight back (0).
    pub way: f32,
    /// It had the rope in its wing, and that takes it along.
    pub swept: bool,
}

/// On its back, its feet in the air, `f` of the way; its head lies that way.
fn lies(p: &mut Pose, f: f32, way: f32) {
    p.yaw = lerp(p.yaw, -1.05 * way, f.clamp(0.0, 1.0));
    (p.pivot, p.pitch) = (0.9, 1.60 * f);
    p.at.y -= 0.12 * f.clamp(0.0, 1.0);
}
/// They have nothing to stand on, and find that out one after the other.
fn paddles(p: &mut Pose, t: f32, k: f32) {
    for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.pitch += 0.55 * osc(t, 2.1) * m * k;
        f.yaw += 0.25 * k;
    }
}

#[optimize(size)]
pub fn falls(p: &mut Pose, f: &Fall, duck: bool) -> Vec2 {
    let u = f.t - f.at;
    let up = smooth(RISE, RISE + UP, f.t);
    let k = if u < 0.35 { part(0.0, 0.35, u).powi(2) * 1.08 } else { k!(u; 0.35 1.08, 0.46 0.95, 0.58 1.02, 0.7 1) } * (1.0 - up);
    let mut off = Vec2::ZERO;
    if f.swept {
        let s = smooth(-0.42, 0.10, u);
        off.x = f.way * 0.95 * s * (1.0 - up);
        p.yaw += TAU * f.way * s;
    }
    face(p, &mien::STARTLED, 0.0, 0.3, 1.0 - smooth(0.35, 0.5, u));
    p.wing.iter_mut().for_each(|w| w.raise += 1.5 * smooth(-0.12, 0.05, u) * smooth(0.75, 0.42, u) + 0.75 * smooth(0.4, 0.7, u) * (1.0 - up));
    if duck {
        lies(p, k, f.way);
    } else {
        p.lean.z -= 1.45 * k * if f.way == 0.0 { 1.0 } else { f.way };
        p.at.y += 0.45 * k.min(1.0);
    }
    p.squash *= 1.0 - 0.16 * bump(part(0.33, 0.55, u)) + 0.10 * bump(part(RISE, RISE + UP, f.t));
    // Whoever has caught the rope looks at it; the others at the sky; none of them at another.
    let lain = smooth(0.42, 0.55, u) * smooth(RISE + 0.05, RISE - 0.05, f.t);
    mien::dizzy(u).on(p, lain * smooth(1.15, 1.05, u));
    face(p, &mien::MONDAY, 0.4 * f.way, 0.8, lain * smooth(1.05, 1.15, u));
    paddles(p, u, lain);
    if f.t > RISE {
        whistles(p, f.t, if f.way == 0.0 { 1.0 } else { f.way }, up);
    }
    off
}

/// Belly against belly. Then both of them have always stood there. `way`: where that has sent it.
#[optimize(size)]
pub fn hit(p: &mut Pose, t: f32, way: f32, k: f32) {
    let (jolt, not) = (hold(t, 0.55, 0.05, 0.3), hold(t - 1.15, 1.3, 0.10, 0.3));
    p.squash *= 1.0 - 0.18 * bump(part(0.0, 0.16, t)) + 0.08 * bump(part(0.14, 0.4, t));
    p.lean.z -= 0.30 * way * bump(part(0.03, 0.5, t));
    p.wing.iter_mut().for_each(|w| w.raise += 1.15 * jolt);
    p.yaw += way * (-0.55 * hold(t, 1.2, 0.05, 0.12) + 0.95 * not) * k;
    p.head.y += 0.35 * way * not;
    p.head.x += 0.16 * not;
    face(p, &mien::SURPRISED, -way, 0.0, jolt);
    face(p, &mien::HUFFY, way * if not > 0.0 { 1.0 } else { -1.0 }, 0.3 * not, hold(t - 0.45, 2.0, 0.10, 0.3));
}

/// The cheek has slipped out of its wing. Gives how far back it goes (`way`: there).
#[optimize(size)]
pub fn sat(p: &mut Pose, t: f32, way: f32) -> f32 {
    let k = hold(t, 1.62, 0.15, 0.28);
    p.yaw = lerp(p.yaw, -0.62 * way, k);
    sits(p, k);
    let tips = k!(t; 0 0, 0.14 0.55, 0.32 0.90, 0.54 -0.12, 0.7 0.05, 0.85 0);
    (p.pivot, p.pitch) = (0.25, tips);
    p.at.y += 0.12 * bump(part(0.0, 0.2, t)) - 0.05 * k + 0.42 * tips.max(0.0);
    p.squash *= 1.0 - 0.17 * bump(part(0.18, 0.42, t));
    p.wing.iter_mut().for_each(|w| w.raise += 1.5 * hold(t, 0.62, 0.06, 0.2));
    face(p, &mien::STARTLED, -way, 0.0, hold(t, 0.85, 0.05, 0.12));
    if t > 0.75 {
        whistles(p, t, way, hold(t - 0.78, 0.95, 0.12, 0.2));
    }
    0.62 * k!(t; 0 0, 0.24 1, 1.2 1, 1.7 0)
}

/// All of it, and its own weight as well: over it goes, and eats where it lies. `way`: there; 0: it has never pulled, it has been thrown at it.
#[optimize(size)]
pub fn eats(p: &mut Pose, t: f32, way: f32) -> Vec2 {
    let chews = smooth(0.35, 0.5, t) * smooth(2.5, 2.3, t);
    let mut off = Vec2::ZERO;
    face(p, &mien::STARTLED, 0.0, 0.4, hold(t, 0.45, 0.03, 0.1));
    if way != 0.0 {
        let roll = k!(t; 0 0, 0.34 1.45, 0.52 0.82, 0.70 1.06, 0.84 1, 2.0 1, 2.45 0);
        lies(p, roll, way);
        p.at.y += 0.20 * bump(part(0.0, 0.34, t));
        paddles(p, t, chews * 0.7);
        off.x = way * 0.60 * k!(t; 0 0, 0.4 1, 1.95 1, 2.5 0);
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.5 * roll.max(0.0), w.swing + 0.9 * chews));
    }
    mien::chewing(1.4 * t).on(p, chews);
    p.beak = lerp(p.beak, 0.42 * (0.5 + 0.5 * osc(t, 2.9)), chews);
    p.head.x += 0.06 * osc(t, 2.9) * chews;
    p.squash *= 1.0 + 0.02 * osc(t, 2.9) * chews;
    face(p, &mien::SMUG, way, 0.2, smooth(2.35, 2.5, t) * smooth(3.4, 3.1, t));
    off
}
/// What it had hold of has left one kernel on its beak. `way`: back there; 0: it did not even get to pull.
#[optimize(size)]
pub fn sulks(p: &mut Pose, t: f32, way: f32) -> Vec2 {
    let side = if way == 0.0 { 1.0 } else { way };
    let not = hold(t - 1.35, 1.7, 0.15, 0.4);
    let back = if way == 0.0 { 0.0 } else { k!(t; 0 0, 0.18 1, 0.5 0.8, 1.2 0.8, 2.4 0) };
    p.yaw = -side * 0.75 * smooth(1.35, 1.1, t) + 0.55 * side * not;
    p.lean.x += 0.35 * bump(part(0.0, 0.45, t)) * back;
    p.wing.iter_mut().for_each(|w| w.raise += 1.4 * hold(t, 0.5, 0.05, 0.25) * back.min(1.0));
    p.foot[0].at += Rig::just(vec3(0.0, 0.14, 0.1)) * bump(part(0.05, 0.4, t)) * back;
    face(p, &mien::STARTLED, 0.0, 0.0, hold(t, 0.45, 0.03, 0.1));
    // There is something on its beak. It is not that it wants it.
    if way != 0.0 {
        face(p, &mien::SQUINT, 0.0, -0.4, hold(t - 0.4, 1.0, 0.1, 0.12));
    }
    face(p, &mien::HUFFY, side, 0.3, not);
    p.head.x += 0.14 * not;
    vec2(way * 0.42 * back, 0.0)
}

/// Where the wing on that side (0: right) has the end of the rope, seen from its feet.
pub fn grip(i: usize, u: f32) -> Vec3 {
    let (s, c) = (u * TAU).sin_cos();
    vec3([0.98, -0.98][i], 0.84 - 0.17 * c, 0.15 + 0.15 * s)
}

impl Tang {
    /// Somebody has caught the rope (`beat` 0: it has only walked off), and the others go down from there to both sides like dominoes. Who, how
    /// many seconds after that, which way, and whether the rope takes it along: from what the server has said, so all see the same.
    pub fn dominoes(&self, r: &Rope, who: usize, beat: i32) -> Vec<(usize, f32, f32, bool)> {
        let last = (r.who.len() < TWO).then_some(BOX);
        let place = |w: usize| self.ones[w].as_ref().map(|o| if w == BOX { ROPE[2] } else { o.walk.to.x });
        let mut all: Vec<(f32, usize)> = r.who.iter().copied().chain(last).filter(|w| *w != who || beat > 0).filter_map(|w| Some((place(w)?, w))).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let from = place(who).filter(|_| beat > 0).unwrap_or(5.0);
        let first = all.iter().position(|a| a.1 == who).unwrap_or(all.partition_point(|a| a.0 < from));
        let most = first.max(all.len().saturating_sub(first)) as f32;
        let next = NEXT.min(0.9 / most.max(1.0));
        let n = all.len();
        all.into_iter().enumerate().map(|(i, (x, w))| {
            let way = if w == who { 0.0 } else if i < first { -1.0 } else { 1.0 };
            let turns = w == BOX || matches!(r.role(w), 1 | 2);
            // (The two at the ends hold on to it for longer than is good for them.)
            if turns && w != who { (w, (first.max(n - first) as f32 * next + 0.18).min(1.15), if x < 5.0 { 1.0 } else { -1.0 }, true) } else { (w, i.abs_diff(first) as f32 * next, way, false) }
        }).collect()
    }
    pub(super) fn trips(&mut self, who: usize, beat: i32, t: f64) {
        let Some(r) = &self.rope else { return };
        self.falls = self.dominoes(r, who, beat);
        self.cue(who, Sound::Trip, 1.0, 0.9, 0.0);
        for (i, (w, at, _, _)) in self.falls.clone().into_iter().enumerate() {
            self.cue_later(w, Sound::Thud, 1.12 - 0.05 * (i % 5) as f32, 0.75, at + 0.33);
        }
        if beat > 0 {
            self.later.push((t + 620.0, who, words::line("tang.trips", (beat + who as i32) as usize)));
        }
        // Up again, and nobody has seen anything.
        for (i, (w, ..)) in self.falls.clone().into_iter().enumerate() {
            self.look(w, t + 1000.0 * (RISE + UP) as f64, [1.0, -1.0][i % 2], false);
        }
    }

    /// What the rope has everybody do now.
    pub(super) fn ropes(&mut self, all: &mut [Part; SEATS + 1]) {
        let now = self.now;
        let Some(r) = &self.rope else { return };
        let (k, u) = r.round(now);
        let turning = r.turning(now);
        let turn = if turning { u } else { 0.0 };
        if let Some((_, _, t)) = r.over {
            for &(w, at, way, swept) in &self.falls {
                all[w] = Part::Fell(Fall { t: ((now - t) / 1000.0) as f32, at, way, swept });
            }
        } else {
            let hard = (k as f32 / 34.0).min(1.0);
            // (It is said to be over only when somebody has been able to wait for it; `gap` is that from the last time to the next.)
            let gap = Rope::gap(k + 1);
            for &w in &r.who {
                all[w] = match r.role(w) {
                    i @ 1..=2 => Part::Turns(i as usize % 2, turn),
                    // Our own leaps when people say so, and all others in time: whoever does not, of that we hear.
                    _ if Some(w) == self.me => Part::Leaps(((now - self.leapt) / LEAP).min(1.0) as f32, hard),
                    _ if turning => {
                        let early = (1.0 - u) as f64 * gap - LEAP * 0.5;
                        let late = u as f64 * gap + LEAP * 0.5;
                        Part::Leaps(if early <= 0.0 { (-early / LEAP) as f32 } else if k > 0 && late < LEAP { (late / LEAP) as f32 } else if early < 130.0 { -(early / 130.0) as f32 } else { 1.0 }, hard)
                    }
                    _ => Part::None,
                };
            }
            if r.who.len() < TWO && !r.who.is_empty() {
                all[BOX] = Part::Turns(1, turn);
            }
        }
        // It has just come round.
        if turning && k > self.round {
            self.round = k;
            let mine = self.me.filter(|m| r.role(*m) == 3);
            let trips = mine.is_some() && !Rope::clears(self.leapt, r.beat(k));
            let (n, first) = (r.n, r.who.first().copied());
            self.cues.push(Cue::new(Sound::Tick, 1.0 + 0.022 * k as f32, 0.5));
            if trips {
                self.out.push_back(vec![msg::TRIP, n, k]);
            }
            if k == ROUNDS - 1 {
                first.into_iter().for_each(|w| self.says(w, words::line("tang.snaps", n as usize), false));
            }
        }
        if self.rope.as_ref().is_some_and(|r| r.who.is_empty() || r.over.is_some_and(|o| now - o.2 > 2400.0) || now > r.beat(ROUNDS) + 1500.0) {
            self.rope = None;
        }
    }

    /// The rope as people see it: the places it goes through on the page, and whether it is in front of who leaps there.
    pub fn line(&self) -> Option<(bool, [Vec2; 25])> {
        let r = self.rope.as_ref().filter(|r| !r.who.is_empty())?;
        let (_, u) = r.round(self.now);
        let turning = r.turning(self.now);
        let u = if turning { u } else { 0.0 };
        let (s, c) = (u * TAU).sin_cos();
        let v = &self.view;
        // Its ends: in a wing, or in what the box has for one, or tied to something over there that nobody has ever seen.
        let many = r.who.len() >= TWO;
        let end = |side: usize| -> [f32; 3] {
            let (who, wing) = if !many { (if side == 0 { SEATS + 1 } else { BOX }, 1 - side) } else { (r.who[side], side) };
            let wing = if many { wing } else { 1 };
            match self.ones.get(who).and_then(|o| o.as_ref()) {
                Some(o) => {
                    let g = grip(wing, u) * o.size() * if o.duck() { 1.0 } else { 0.78 };
                    let low = if let Part::Fell(f) = o.part { smooth(f.at - 0.1, f.at + 0.3, f.t) } else { 0.0 };
                    [o.place().x + g.x, o.place().y, lerp(g.y, 0.12, low)]
                }
                None => [-v.left / v.unit - 0.4, ROPE[0], 0.95],
            }
        };
        let [a, b] = [end(0), end(1)];
        let flat = r.over.map_or(0.0, |o| smooth(0.0, 0.32, ((self.now - o.2) / 1000.0) as f32));
        let top = 0.03 + 2.45 * (0.5 - 0.5 * c);
        Some((s > 0.0 || flat > 0.0, std::array::from_fn(|i| {
            // (Closer together where it bends most, at its ends.)
            let k = 0.5 - 0.5 * (i as f32 / 24.0 * PI).cos();
            let bow = (k * PI).sin().max(0.0).powf(0.55);
            let [x, y, high] = [0, 1, 2].map(|j| lerp(a[j], b[j], k));
            let high = lerp(high, top, bow);
            let at = self.page(vec2(x + 0.16 * (k * 19.0).sin() * bow * flat, lerp(y, ROPE[0], bow)));
            // (Down, it lies where it has fallen, in all its folds.)
            at - vec2(0.0, lerp(high, 0.03 + 0.10 * (k * 16.0).sin() * bow, flat) * v.unit) + vec2(0.0, 0.25 * s * bow * v.unit * (1.0 - flat))
        })))
    }
    /// It looks over there, or away from there, from that time on.
    pub(super) fn look(&mut self, k: usize, t: f64, way: f32, looks: bool) {
        if let Some(o) = self.one(k) {
            o.aside = Some(Aside { t, way, looks });
        }
    }
}
