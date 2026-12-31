//! What happens when they meet, or nobody does: they run into each other, make room, look and have not looked, and say something about it.
use super::one::{Aside, Part, Walk};
use super::plays::{Corn, Rope, TWO};
use super::{one, words, Tang, BOX, ROPE, SEATS};
use crate::synth::{Cue, Sound};
use glam::{vec2, Vec2, Vec3};

/// Two of them do not fit into one place.
const APART: f32 = 0.95;
/// The one that is sent off may run into the next one: so many in a row, at most.
const ROW: usize = 3;
/// So many of them talk at a time; and each of them holds its tongue for so long after that, in milliseconds.
const TALK: usize = 3;
const HUSH: f64 = 9000.0;
/// So many sounds begin at a time.
const LOUD: usize = 4;
/// So long nothing has happened (seconds), and the neighbour is so near by then. At the last of these it leans on us.
const NEARER: [(f64, f32); 4] = [(7.0, 2.7), (18.0, 1.95), (29.0, 1.35), (40.0, 0.86)];

impl Tang {
    /// Words, if it is its turn. `now`: they are an answer, and do not wait.
    pub(super) fn says(&mut self, k: usize, words: &'static str, answer: bool) {
        let now = self.now;
        let Some(o) = self.ones.get(k).and_then(|o| o.as_ref()) else { return };
        if !answer && o.said.2 > 0 && now - o.said.1 < HUSH {
            return;
        }
        // Ours before all, then those that answer to something, then the near ones.
        let rank = |k: usize, must: bool| if Some(k) == self.me { 99.0 } else { self.close(k) + if must { 20.0 } else { 0.0 } };
        let is = |k: usize| rank(k, self.ones[k].as_ref().is_some_and(|o| o.must));
        let talk: Vec<usize> = (0..=BOX).filter(|i| *i != k && self.ones[*i].as_ref().is_some_and(|o| !o.words(now).is_empty())).collect();
        if talk.len() >= TALK {
            let far = talk.into_iter().min_by(|a, b| is(*a).total_cmp(&is(*b))).unwrap_or(k);
            if is(far) >= rank(k, answer) {
                return;
            }
            self.ones[far].iter_mut().for_each(|o| o.said.0 = "");
        }
        let o = self.one(k);
        let small = o.map_or(1.0, |o| {
            o.says(words, now);
            o.must = answer;
            1.0 / o.size()
        });
        self.cue(k, Sound::Ga, small, 0.4, 0.0);
    }
    /// What was to be said a little later.
    pub(super) fn talks(&mut self) {
        let now = self.now;
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.later).into_iter().partition(|l| l.0 <= now);
        self.later = wait;
        due.into_iter().filter(|l| now - l.0 < 1000.0).for_each(|(_, k, words)| self.says(k, words, true));
    }
    pub(super) fn cue(&mut self, k: usize, s: Sound, pitch: f32, gain: f32, pull: f32) {
        let (x, y) = self.ones.get(k).and_then(|o| o.as_ref()).map_or((5.0, 4.0), |o| (o.at.x, o.at.y));
        // What is far away is quiet.
        self.cues.push(Cue { pan: 0.7 * (x * 0.2 - 1.0).clamp(-1.0, 1.0), pull, ..Cue::new(s, pitch, gain * (0.45 + 0.55 * (y / 8.0).clamp(0.0, 1.0))) });
    }
    pub(super) fn cue_later(&mut self, k: usize, s: Sound, pitch: f32, gain: f32, delay: f32) {
        self.cue(k, s, pitch, gain, 0.0);
        self.cues.last_mut().into_iter().for_each(|c| c.delay = delay);
    }
    /// All sounds that begin now, or have been told to begin soon: of those that would begin together only the loudest.
    pub fn cues(&mut self) -> Vec<Cue> {
        let now = self.now;
        self.heard.retain(|t| now - t < 200.0);
        let mut all = std::mem::take(&mut self.cues);
        all.sort_by(|a, b| b.gain.total_cmp(&a.gain));
        all.retain(|c| {
            let t = now + c.delay as f64 * 1000.0;
            let room = self.heard.iter().filter(|h| (*h - t).abs() < 45.0).count() < LOUD;
            if room {
                self.heard.push(t);
            }
            room
        });
        all
    }

    /// Somebody has come: the two that are nearest have a look, and have not looked.
    pub(super) fn greeted(&mut self, k: usize, at: Vec2) {
        let now = self.now;
        let mut near: Vec<(f32, usize)> = (0..=BOX).filter(|i| *i != k).filter_map(|i| self.ones[i].as_ref().filter(|o| o.idle(now)).map(|o| (o.at.distance(at), i))).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (j, (_, i)) in near.into_iter().take(2).enumerate() {
            self.turns_to(i, at, 500.0 + 260.0 * j as f64);
        }
    }
    /// All who have nothing to do look at that, one after the other; and then nobody has.
    pub(super) fn all_look(&mut self, at: Vec2, but: usize) {
        for i in (0..=BOX).filter(|i| *i != but) {
            if self.ones[i].as_ref().is_some_and(|o| o.idle(self.now)) {
                self.turns_to(i, at, 120.0 + ((i * 7) % 5) as f64 * 90.0);
            }
        }
    }
    fn turns_to(&mut self, i: usize, at: Vec2, soon: f64) {
        let now = self.now;
        if let Some(o) = self.one(i) {
            o.aside = Some(Aside { t: now + soon, way: if at.x < o.at.x { -1.0 } else { 1.0 }, looks: true });
        }
    }

    /// Whoever runs into somebody was only passing by. (Nobody sends word of it: everybody sees the same two in one place.)
    pub(super) fn bumps(&mut self) {
        let now = self.now;
        self.bumped.retain(|b| now - b.2 < 6000.0);
        let free = |o: &one::One| matches!(o.part, Part::None) && !o.coming(now) && o.hand.is_none();
        for i in 0..SEATS {
            for k in i + 1..=BOX {
                let (Some(a), Some(b)) = (&self.ones[i], &self.ones[k]) else { continue };
                let d = b.at - a.at;
                let (walks, others) = (a.walk.goes(now), b.walk.goes(now));
                if k == BOX && self.nigh > 1 || !(walks || others) || !free(a) || !free(b) || d.length() > APART || self.bumped.iter().any(|q| (q.0, q.1) == (i, k)) {
                    continue;
                }
                // Whoever goes there to pinch has not run into anybody.
                if [(a, k), (b, i)].iter().any(|(o, other)| self.ones[*other].as_ref().is_some_and(|p| p.pulls.iter().flatten().any(|q| self.ones[q.by].as_ref().is_some_and(|b| std::ptr::eq(b, *o))))) {
                    continue;
                }
                let way = d.try_normalize().unwrap_or(Vec2::X);
                // The same words everywhere: they go by when this way began, not by when we have seen it.
                let t = ((if walks { a.walk.since } else { b.walk.since }) / 1000.0) as usize + i;
                self.bumped.push((i, k, now));
                self.bounces(i, -way, now);
                self.bounces(k, way, now);
                self.cue(i, Sound::Bonk, 1.2, 0.5, 0.0);
                self.cue_later(k, Sound::DuangBelly, 1.0, 0.45, 0.02);
                let hushed = |k: usize| self.ones[k].as_ref().is_some_and(|o| o.said.2 > 0 && now - o.said.1 < HUSH);
                // Both at once, or none of them.
                if !hushed(i) && !hushed(k) {
                    self.says(i, words::line("tang.bump", t), false);
                    self.says(k, words::line("tang.bump", t + 1), false);
                }
                self.rolls_on([i, k], if walks { (k, way) } else { (i, -way) }, now);
            }
        }
    }
    fn bounces(&mut self, k: usize, way: Vec2, t: f64) {
        let soon = t <= self.now;
        if let Some(o) = self.one(k) {
            o.hit = Some((t, way));
            if soon {
                o.soft.slam(Vec3::new(-way.x, 0.0, 0.0) * 0.9);
                o.soft.bounce(-2.0);
            }
        }
    }
    /// Like billiards: whoever was sent off that way may run into somebody else.
    fn rolls_on(&mut self, but: [usize; 2], (mut from, mut way): (usize, Vec2), now: f64) {
        let mut gone = but.to_vec();
        for n in 1..ROW {
            let Some(at) = self.ones[from].as_ref().map(|o| o.at) else { return };
            let next = (0..=BOX).filter(|i| !gone.contains(i)).filter_map(|i| {
                let o = self.ones[i].as_ref().filter(|o| matches!(o.part, Part::None) && !o.coming(now) && o.hand.is_none())?;
                let d = o.at - at;
                (d.length() < 1.45 && d.dot(way) > 0.4 * d.length()).then_some((d.length(), i, d))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, i, d)) = next else { return };
            way = d.try_normalize().unwrap_or(way);
            self.bounces(i, way, now + 120.0 * n as f64);
            self.cue_later(i, Sound::Bonk, 1.2 + 0.25 * n as f32, 0.4, 0.12 * n as f32);
            gone.push(i);
            from = i;
        }
    }
    /// Two that would stand in one place make room, whoever stands more than whoever is only passing by.
    pub(super) fn apart(&mut self, dt: f32) {
        let now = self.now;
        let mut at = [Vec2::ZERO; BOX + 1];
        let mut gives = [f32::NAN; BOX + 1];
        for (k, o) in self.ones.iter().enumerate().filter_map(|(k, o)| Some((k, o.as_ref()?))) {
            // (Those who are at it together stand as they are told.)
            if matches!(o.part, Part::None) && !o.coming(now) && o.hand.is_none() {
                (at[k], gives[k]) = (o.at, if o.walk.goes(now) { 0.15 } else { 1.0 });
            }
        }
        let was = at;
        for _ in 0..5 {
            for i in 0..BOX {
                for k in i + 1..=BOX {
                    if gives[i].is_nan() || gives[k].is_nan() {
                        continue;
                    }
                    let (d, all) = (at[k] - at[i], gives[i] + gives[k]);
                    let gap = APART - d.length();
                    if gap > 0.0 {
                        let way = d.try_normalize().unwrap_or(Vec2::from_angle(2.4 * k as f32));
                        at[i] -= way * (gap * gives[i] / all);
                        at[k] += way * (gap * gives[k] / all);
                    }
                }
            }
        }
        let keep = 1.0 - (-dt / 0.10).exp();
        for (k, o) in self.ones.iter_mut().enumerate() {
            let Some(o) = o else { continue };
            let to = if gives[k].is_nan() { Vec2::ZERO } else { at[k].clamp(vec2(0.4, 0.3), vec2(9.6, 8.0)) - was[k] };
            o.nudge += (to - o.nudge) * keep;
        }
    }

    /// Only one duck, and nothing going on: since when, in seconds, and which one.
    fn alone(&self) -> Option<(usize, f64)> {
        let mut all = self.ones[..SEATS].iter().enumerate().filter_map(|(k, o)| Some((k, o.as_ref()?)));
        let (k, o) = all.next().filter(|_| all.next().is_none())?;
        let since = self.stirred.max(o.walk.done()).max(o.act.map_or(0.0, |a| a.1)).max(o.came + 2000.0);
        (self.corn.is_none() && self.rope.is_none()).then_some((k, (self.now - since) / 1000.0))
    }
    /// Then the neighbour comes nearer, a little at a time. It has not come. It has always stood there.
    pub(super) fn visits(&mut self, all: &mut [Part; SEATS + 1]) -> Option<Vec2> {
        let (k, idle) = self.alone()?;
        let o = self.ones[k].as_ref()?;
        let near = NEARER.iter().rposition(|n| idle > n.0)?;
        let side = if o.at.x < 5.5 { 1.0 } else { -1.0 };
        let to = o.at + vec2(side * NEARER[near].1, -0.05);
        let there = self.ones[BOX].as_ref().is_some_and(|b| b.at.distance(to) < 0.05 && !b.walk.goes(self.now));
        if there && near == NEARER.len() - 1 {
            // (It has taken it two steps to get there.)
            let t = (idle - NEARER[near].0 - 1.0) as f32;
            (all[k], all[BOX]) = (Part::Rests(t, -side), Part::Rests(t, side));
            if self.nigh < near + 1 && t > 1.6 {
                self.nigh = near + 1;
                self.says(k, words::line("tang.alone", (self.now / 60_000.0) as usize), true);
            }
        } else if there && self.nigh != near {
            // We look at it. It looks at the sky.
            self.nigh = near;
            let now = self.now;
            self.look(k, now + 250.0, side, true);
            self.look(BOX, now + 250.0, side, false);
        }
        Some(to)
    }
    /// Where the neighbour goes now: it has a rope to turn, or would like that corn, or somebody is as alone as it is; else for a walk.
    pub(super) fn neighbour(&mut self, all: &mut [Part; SEATS + 1]) {
        let (now, seed) = (self.now, self.seed);
        let visit = self.visits(all);
        if visit.is_none() {
            self.nigh = 0;
        }
        let to = calls(&self.corn, &self.rope, now).or(visit).unwrap_or(one::strolls(seed, now));
        if let Some(b) = self.ones[BOX].as_mut().filter(|b| b.walk.to != to) {
            b.goes(Walk { from: b.at, to, since: now }, now);
        }
    }
}

fn calls(corn: &Option<Corn>, rope: &Option<Rope>, now: f64) -> Option<Vec2> {
    let r = rope.as_ref().filter(|r| !r.who.is_empty() && r.who.len() < TWO).map(|_| vec2(ROPE[2] + 0.4, ROPE[0]));
    r.or(corn.as_ref().filter(|c| c.boxed() && c.stage(now) < 3).map(|c| Vec2::from(c.at) - vec2(0.95, 0.0)))
}
