//! Fresh out of the egg it takes the pointer for its mother, and goes where she goes, on legs that are much too short: for
//! half a minute, then they are tired. The hatching begins this (`Flow::Then(Box::new(Follow::new()))`), nothing else does.
use super::gesture::pose;
use super::gloom::tread;
use super::keys::{k, osc};
use super::walk::{within, Gait, Legs, RUN};
use super::{Act, Ctx, Flow};
use crate::face::Eye;
use crate::look::{EYE, NODES};
use crate::pose::{Foot, Pose};
use crate::soft::Node;
use crate::util::{glide, hold, part, smooth};
use glam::{Vec2, Vec3};
use std::collections::VecDeque;

/// Many short steps.
const PATTER: Gait =
    Gait { hz: 3.6, step: 0.23, air: 0.17, lift: 0.08, roll: 0.16, bob: 0.04, surge: 0.10, lean: 0.06, head: 0.10, wing: 0.16, back: 0.1, flap: 0.14 };

/// How wide it is, in duck units. The distances from here to the pointer are widths of it.
const WIDE: f32 = 2.0 * NODES[Node::WingL as usize].0.x;
/// Further away than this, and for so many seconds: it sets off. So near it is content: beside her, not under her.
const FAR: f32 = 2.2;
const WAIT: f32 = 0.35;
const NEAR: f32 = 1.2;
/// From here on it has to run, and until it is so near.
const LOST: f32 = 3.2;
const FOUND: f32 = 1.7;
/// It goes where she was so many seconds ago.
const LATE: f32 = 0.4;
/// Nobody can keep up with that (pixels a second, on a screen of plain scale): it stands and watches.
const QUICK: f32 = 900.0;
/// Seconds: it sits down with a plop; it gets up again; it is over.
const PLOP: f32 = 0.42;
const UP: f32 = 4.2;
const OVER: f32 = 4.9;
/// How long it takes to nearly fall over.
const TRIP: f32 = 0.8;

pub struct Follow {
    legs: Legs,
    /// Seconds it has gone with her, and how many its legs will carry it.
    t: f32,
    strong: f32,
    /// Where she was lately: when, and the place.
    trail: VecDeque<(f32, Vec2)>,
    /// Seconds: she has been nowhere; she has been too far away; until it believes that she goes slowly enough; people
    /// have no time for it.
    alone: f32,
    far: f32,
    quick: f32,
    busy: f32,
    goes: bool,
    runs: bool,
    /// So much further it runs until it stumbles (seconds), how often it has, and since when it does.
    next: f32,
    trips: u32,
    trip: f32,
    /// Since when it is with her again, and how far it had to go for that (duck units).
    glad: f32,
    way: f32,
    /// Which side of the picture she is on: 0 above it.
    side: f32,
    gaze: Vec2,
    /// Sitting: since when, and what it looked like before.
    sits: Option<(f32, Pose)>,
}

impl Default for Follow {
    fn default() -> Self {
        Follow::new()
    }
}

impl Follow {
    pub fn new() -> Self {
        Follow {
            legs: Legs::new(),
            t: 0.0,
            strong: 0.0,
            trail: VecDeque::new(),
            alone: 0.0,
            far: 0.0,
            quick: 0.0,
            busy: 0.0,
            goes: false,
            runs: false,
            next: 0.9,
            trips: 0,
            trip: TRIP,
            glad: 9.0,
            way: 0.0,
            side: 0.0,
            gaze: Vec2::ZERO,
            sits: None,
        }
    }

    /// Where she was `ago` seconds ago (and when that was exactly).
    fn was(&self, ago: f32) -> Option<(f32, Vec2)> {
        self.trail.iter().rev().find(|q| q.0 <= self.t - ago).or(self.trail.front()).copied()
    }

    /// Where it wants to go now.
    fn wants(&mut self, c: &Ctx) -> Option<Vec2> {
        let wide = WIDE * c.unit;
        let q = c.hand.pointer?;
        self.trail.push_back((self.t, q));
        while self.trail.get(1).is_some_and(|q| q.0 <= self.t - LATE) {
            self.trail.pop_front();
        }
        let (since, from) = self.was(0.08)?;
        let speed = q.distance(from) / (self.t - since).max(0.02);
        self.quick = if speed > QUICK * c.area.scale { 0.3 } else { self.quick - c.dt };

        let away = (q.x - c.spot.x) / wide;
        if away.abs() > 0.5 {
            self.side = away.signum();
        } else if away.abs() < 0.3 {
            // Whoever is right above it is on no side.
            self.side = 0.0;
        }
        self.far = if away.abs() > FAR { self.far + c.dt } else { 0.0 };
        let (_, then) = self.was(LATE)?;
        let late = (then.x - c.spot.x) / wide;
        if self.goes && late.abs().max(away.abs()) < NEAR + 0.04 {
            (self.goes, self.runs) = (false, false);
            if self.way > 1.0 {
                self.glad = 0.0;
            }
        } else if !self.goes && self.far > WAIT {
            (self.goes, self.way) = (true, 0.0);
        }
        self.runs = self.goes && away.abs() > if self.runs { FOUND } else { LOST };
        if !self.goes || self.quick > 0.0 || self.busy > 0.0 || self.t > self.strong {
            return None;
        }
        let x = then.x - late.signum() * NEAR.min(late.abs()) * wide;
        // So high that they see eye to eye; but the way must stay nearly level.
        let steep = 0.1 * (x - c.spot.x).abs();
        let y = c.spot.y + (q.y + EYE[1] * c.unit - c.spot.y).clamp(-steep, steep);
        Some(within(c, Vec2::new(x, y)))
    }

    /// Its eyes never leave her; the head comes along.
    fn look(&mut self, c: &mut Ctx) {
        let to = c.hand.pointer.map_or(Vec2::ZERO, |q| Vec2::new(q.x - c.spot.x, c.spot.y - q.y) / c.unit - Vec2::Y * EYE[1]);
        let to = to / (to.length() + 0.9);
        glide(&mut self.gaze.x, to.x, 0.04, c.dt);
        glide(&mut self.gaze.y, to.y, 0.04, c.dt);
        let p = &mut *c.pose;
        // The body is turned to her already, more or less.
        p.head.y += (0.8 * self.gaze.x - 0.7 * p.yaw).clamp(-0.4, 0.4);
        p.head.x += 0.34 * self.gaze.y;
        p.face.look = [0.9 * self.gaze.x, 0.9 * self.gaze.y];
        p.curious = 0.0;
    }

    /// It goes, it runs, it nearly falls, it is glad to be with her. True: it stands still.
    fn walk(&mut self, c: &mut Ctx) -> bool {
        let to = self.wants(c);
        // Towards the end its feet get heavy.
        let weak = smooth(self.strong - 7.0, self.strong, self.t);
        let g = if self.runs { RUN } else { PATTER };
        let g = Gait { hz: g.hz * (1.0 - 0.28 * weak), head: g.head - 0.16 * weak, lift: g.lift * (1.0 - 0.3 * weak), ..g };
        self.legs.turned = 0.62 * self.side;
        let from = *c.walk;
        let still = self.legs.go(c, to, g).still;
        self.way += (*c.walk - from).length();
        self.look(c);

        self.next -= if self.runs && to.is_some() { c.dt } else { 0.0 };
        if self.next < 0.0 && self.trips < 2 {
            (self.trips, self.trip, self.next) = (self.trips + 1, 0.0, c.rng.range(2.5, 4.0));
            c.soft.bounce(-1.4);
            c.soft.shake(Vec3::new(1.4 * self.side, -0.6, 0.0));
        }
        self.trip += c.dt;
        self.glad += c.dt;
        let (s, side) = (self.trip, c.pose.yaw.signum());
        let p = &mut *c.pose;
        if s < TRIP {
            // Its toes catch on something: it dives, rows with its wings, and is on its feet again.
            let (dive, row) = (k!(s; 0 0, 0.10 1, 0.26 0.75, 0.42 -0.25, 0.8 0), hold(s, 0.62, 0.08, 0.2));
            p.lean.x -= 0.44 * dive;
            p.lean.z -= 0.16 * dive * side;
            p.head.x += 0.34 * dive;
            p.at.y += 0.09 * k!(s; 0.02 0, 0.15 1, 0.30 0);
            for (i, z) in [1.0, -1.0].into_iter().enumerate() {
                p.wing[i].raise += row * (1.15 + 0.45 * osc(s, 5.5) * z);
                p.wing[i].swing += row * (0.5 + 0.7 * osc(s + 0.05, 5.5) * z);
            }
            for e in &mut p.face.eye {
                (e.upper, e.lower, e.size) = (1.0 + 0.10 * row, 1.0 + 0.06 * row, 1.0 + 0.10 * row);
            }
            (p.beak, p.face.brow, p.face.worry) = (p.beak.max(0.42 * row), 0.8 * row, 0.8 * row);
            self.legs.rise(p);
        } else if self.glad < 1.0 {
            // There she is!
            let mut w = Pose::default();
            pose("wag", &mut w, self.glad - 0.12, 1.0);
            p.tail += w.tail;
            p.hips.x += w.hips.x;
            p.lean += w.lean;
            let z = hold(self.glad, 0.9, 0.1, 0.2);
            if z > 0.5 {
                p.face.eye = [Eye::HAPPY; 2];
            }
            (p.face.smile, p.face.blush) = (p.face.smile + 0.75 * z, p.face.blush + 0.5 * z);
        }
        if self.quick > 0.0 {
            // Whoa, is she fast.
            for e in &mut p.face.eye {
                (e.upper, e.lower, e.size) = (1.06, 1.04, 1.05);
            }
        }
        p.beak = p.beak.max(0.16 * weak * (0.6 + 0.4 * osc(self.t, 2.6)));
        still && self.trip > TRIP
    }

    /// Down on its bottom, both feet in the air. It pants, and looks up at us: that was a long way.
    fn sit(&mut self, c: &mut Ctx, t: f32, was: &Pose) {
        let at = |x: f32| t >= x && t - c.dt < x;
        if at(PLOP) {
            c.soft.bounce(-3.0);
            c.soft.kick(Node::Belly, Vec3::new(0.0, -2.2, 0.8));
            c.soft.kick(Node::Head, Vec3::new(0.0, -1.0, 0.0));
        }
        if at(UP + 0.34) {
            c.soft.bounce(-1.6);
        }
        // Down with a hop, and up with one: while it is off the ground its feet go out in front, or back under it.
        let down = k!(t; 0 0, 0.16 -0.22, 0.42 1, 4.18 1, 4.34 -0.15, 4.54 0);
        let feet = part(0.12, PLOP + 0.08, t) * part(UP + 0.28, UP - 0.16, t);
        let pants = smooth(0.9, 1.4, t) * smooth(UP - 0.3, UP - 0.9, t);
        let puff = osc(t, 2.4);
        let p = &mut *c.pose;
        p.yaw = was.yaw + (0.35 * self.side - was.yaw) * smooth(0.05, 0.45, t);
        p.squash = 1.0 - 0.07 * down.max(0.0) + 0.05 * (-down).max(0.0) + 0.018 * puff * pants;
        p.lean.x = 0.13 * down.max(0.0) - 0.10 * k!(t; 4.2 0, 4.35 1, 4.6 0);
        // As deep as its bottom is above the ground, and a little more: it is soft.
        p.hips.y = -(self.legs.belly(p) + 0.04) * down;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let pitch = 1.05 + 0.10 * osc(t + 0.4 * i as f32, 0.9);
            *f = tread(&Foot::default(), &Foot { at: Vec3::new([0.10, -0.10][i], 0.02, 0.46), pitch, yaw: 0.30 }, feet);
        }
        for w in &mut p.wing {
            w.raise = 0.9 * k!(t; 0.16 0, 0.38 1, 0.7 0.25) * smooth(UP + 0.4, UP, t);
        }
        p.breath = 0.5 * pants * (1.0 + puff);
        p.beak = 0.34 * pants * (0.75 + 0.25 * puff) + 0.25 * k!(t; 0.36 0, 0.46 1, 0.8 0);
        p.face.smile = 0.3 + 0.5 * smooth(0.6, 1.4, t);
        p.face.blush = 0.8 + 0.6 * pants;
        // Both eyes shut when it hits the ground.
        if (PLOP - 0.03..PLOP + 0.22).contains(&t) {
            p.face.eye = [Eye::SQUEEZE; 2];
        }
        self.look(c);
        c.pose.head.x += 0.16 * smooth(0.7, 1.2, t) * smooth(UP, UP - 0.4, t) + 0.03 * puff * pants;
        *c.pose = was.mix(c.pose, smooth(0.0, 0.16, t));
    }
}

impl Act for Follow {
    fn name(&self) -> &'static str {
        "follow"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.strong == 0.0 {
            self.strong = c.rng.range(20.0, 30.0);
        }
        self.t += c.dt;
        // Wherever she leads it, that is home from now on.
        *c.home = c.spot;
        if let Some((t, was)) = self.sits {
            self.sits = Some((t + c.dt, was));
            self.sit(c, t + c.dt, &was);
            return if t > OVER { Flow::Done } else { Flow::Stay };
        }
        self.alone = if c.hand.pointer.is_none() { self.alone + c.dt } else { 0.0 };
        self.busy = if c.world.typing || c.world.hush { self.busy + c.dt } else { 0.0 };
        let still = self.walk(c);
        // Nobody there to go after.
        if self.alone > 4.0 || self.busy > 6.0 {
            return Flow::Done;
        }
        if self.t > self.strong && still {
            self.sits = Some((0.0, *c.pose));
        }
        Flow::Stay
    }
}

#[cfg(test)]
mod tests {
    use super::super::gloom::tests::bitten;
    use super::*;
    use crate::pet::{Pet, Pointer};
    use crate::util::Now;

    /// When its legs are tired it sits down, and after a while it gets up again. Both times its feet go round its belly: no toe
    /// is bitten off by it.
    #[test]
    fn its_feet_go_round_its_belly() {
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        for side in [1.0, -1.0] {
            let mut p = Pet::new(7, start);
            p.memory.born = start.unix - 1e6;
            (p.settings.size, p.settings.talk) = (2, false);
            p.begin();
            p.pointer(Pointer::Move(p.spot + Vec2::new(1.5 * side, -1.0) * p.unit()));
            p.play(Box::new(Follow { strong: 0.3, ..Follow::new() }), 0.3);
            let (mut bad, mut sat, mut t) = (vec![], None, 0.0);
            while p.doing() == "follow" {
                t += 1.0 / 30.0;
                assert!(t < 9.0, "it does not get up");
                p.tick(1.0 / 30.0, start.later(t));
                if p.plain.foot[0].pitch > 0.9 {
                    sat.get_or_insert(t);
                }
                // (In between it only sits there.)
                if sat.is_some_and(|s| t > s + 0.4 && t < s + 3.4) {
                    continue;
                }
                let line = bitten(&mut p).0;
                if line > 0.18 {
                    bad.push((t as f32, line));
                }
            }
            assert!(sat.is_some(), "it does not sit down");
            assert!(bad.is_empty(), "on the side {side} it bites its toes: {bad:?}");
        }
    }
}
