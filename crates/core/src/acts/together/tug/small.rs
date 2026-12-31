//! While it is small there is no war: whoever pulls at the rope pulls all of it along. It lies down on its belly, keeps the rope in its beak,
//! and goes where that goes. The floor is clean afterwards, and that is what it had in mind.
use super::cord::{Cord, LONG, RING};
use super::{face, sits, Both, CROSS};
use crate::acts::keys::osc;
use crate::acts::together::nudge::{Nudge, Wait};
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::{capsule, ink, Canvas};
use crate::fx::Bit;
use crate::mien;
use crate::pace::QUICK;
use crate::pose::Pose;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::synth::Sound;
use crate::util::{bump, glide, lerp, part, smooth};
use glam::{vec2, vec3, Vec2};

/// From the middle of it, when it lies there, to the ring in somebody's hand.
const REACH: f32 = LONG + 0.92;
/// It goes so far to either side at most (duck units): there the picture ends.
const ROOM: f32 = 1.45;
/// What it has wiped shines for so long; and there are so many of these at most.
const SHINES: f32 = 1.2;
const LANES: usize = 3;
/// A hand that rests for so long: the floor is done.
const RESTS: f32 = 0.55;
/// So far it has to have been over the floor before that was a day's work.
const ENOUGH: f32 = 1.2;
const MOST: f32 = 24.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum At {
    Takes,
    /// It stands there, the rope in its beak. (True: it has just been wiping, and says so.)
    Stands(bool),
    Mops,
    /// Nobody pulls. It is a mop that goes by itself.
    Alone,
    /// The rope is gone, and it comes home as a ball.
    Rolls,
}

/// A clean place: from there to there, seconds ago.
#[derive(Clone, Copy)]
struct Lane {
    a: f32,
    b: f32,
    t: f32,
}

pub struct Small {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    begun: bool,
    side: f32,
    room: f32,
    cord: Cord,
    /// The hand, and how far beside the ring it has taken hold; for how long; where it began; how long it has not moved.
    hand: Option<(Vec2, Vec2)>,
    since: f32,
    from: Vec2,
    rests: f32,
    /// A click is a pull, too: seconds that are left of it.
    tap: f32,
    x: f32,
    /// It lies: 1. How fast it goes, and how far it has been.
    lies: f32,
    speed: f32,
    far: f32,
    noise: f32,
    lanes: Vec<Lane>,
    wait: Wait,
    told: bool,
    start: f32,
    old: Option<Pose>,
    packs: f32,
}

/// Down on its belly, its head that way, as long as it gets.
fn prone(p: &mut Pose, side: f32, k: f32) {
    p.pivot = 0.75;
    p.yaw += 1.18 * side * k;
    p.pitch -= 1.68 * k;
    p.squash += 0.16 * k;
    // (On the ground, and not in it.)
    let root = Rig::root(p, 0.0);
    let low = [(vec3(0.0, 0.66, 0.0), 0.60f32), (vec3(0.0, 1.30, 0.0), 0.55)].iter().map(|(q, r)| root.transform_point3(*q).y - r).fold(f32::MAX, f32::min);
    p.at.y -= low * smooth(0.0, 1.0, k);
    // Its chin is on the floor, and it looks where it is going; and at us.
    p.head.x += 0.95 * k;
    p.head.y -= 0.42 * side * k;
    p.crane += vec3(0.0, 0.06, 0.02) * k;
    p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 1.0 * k, w.swing - 0.5 * k));
    p.foot.iter_mut().for_each(|f| f.pitch -= 0.9 * k);
}

impl Small {
    pub fn new(with: &str) -> Self {
        Small {
            both: Both::new("tug", with), at: At::Takes, u: 0.0, dt: 0.0, t: 0.0, begun: false, side: 1.0, room: ROOM, cord: Cord::default(), hand: None, since: 0.0, from: Vec2::ZERO,
            rests: 0.0, tap: 0.0, x: 0.0, lies: 0.0, speed: 0.0, far: 0.0, noise: 0.0, lanes: Vec::new(), wait: Wait::default(), told: false, start: 0.0, old: None, packs: 0.0,
        }
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn go(&mut self, at: At, pose: &Pose) {
        (self.at, self.u, self.start) = (at, 0.0, self.x);
        self.old = Some(*pose);
    }
    fn takes_part(&self) -> bool {
        matches!(self.at, At::Takes | At::Stands(_) | At::Mops | At::Alone) && self.cord.size > 0.5
    }
    #[optimize(size)]
    fn touches(&mut self, c: &mut Ctx) {
        self.since += self.dt;
        self.rests += self.dt;
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.wants(p, None) && !self.both.wants(p) => {
                    self.hand = Some((p, self.cord.ring.truncate() - p));
                    (self.since, self.from, self.rests) = (0.0, p, 0.0);
                    c.sound(Sound::Tick, 0.9, 0.35);
                }
                Touch::Move(p) => {
                    if let Some(h) = &mut self.hand {
                        if h.0.distance(p) > 0.012 {
                            self.rests = 0.0;
                        }
                        h.0 = p;
                    }
                }
                Touch::Up(p) => {
                    if self.hand.take().is_some() && self.since < 0.30 && p.distance(self.from) < 0.15 {
                        self.tap = 0.50;
                    }
                }
                Touch::Lost => self.hand = None,
                _ => {}
            }
        }
        if let Some(h) = &mut self.hand {
            h.1 *= 1.0 - (6.0 * self.dt).min(1.0);
        }
        self.tap = (self.tap - self.dt).max(0.0);
    }
    /// It lies there and goes along: as far as the ring goes, so far does it.
    #[optimize(size)]
    fn mops(&mut self, c: &mut Ctx, goal: f32) {
        let was = self.x;
        // (At the edge of the screen there is no floor any more. Pulled the other way there, it turns round.)
        if goal.abs() > self.room + 0.5 && goal * self.side < 0.0 {
            self.side = -self.side;
            c.sound(Sound::Squeak, 1.4, 0.4);
        }
        let to = goal.clamp(-self.room, self.room);
        // (Off with it at once, but not in one picture.)
        self.x += (to - self.x).clamp(-7.0 * self.dt, 7.0 * self.dt) * smooth(0.0, 0.16, self.lies);
        let by = self.x - was;
        self.far += by.abs();
        self.speed += (by / self.dt.max(1e-3) - self.speed) * (1.0 - (-self.dt * 14.0).exp());
        self.noise += by.abs();
        if self.noise > 0.42 {
            self.noise = 0.0;
            c.sound(Sound::Slide, 1.25 + 0.15 * self.speed.abs().min(2.0), 0.4);
        }
        // One lane as long as it goes that way.
        let (tail, way) = (self.x - 0.45 * self.speed.signum(), self.speed.signum());
        if by.abs() > 1e-4 {
            match self.lanes.last_mut().filter(|l| (l.b - l.a) * way >= -0.02 && l.t < 0.25) {
                Some(l) => (l.b, l.t) = (tail, 0.0),
                None => {
                    self.lanes.push(Lane { a: tail, b: tail, t: 0.0 });
                    if self.lanes.len() > LANES {
                        self.lanes.remove(0);
                    }
                }
            }
        }
        self.pose_of_a_mop(c.pose);
    }
    #[optimize(size)]
    fn pose_of_a_mop(&self, p: &mut Pose) {
        prone(p, self.side, self.lies);
        let (k, fast) = (self.lies, (self.speed.abs() * 0.45).min(1.0));
        // It is dragged: what is behind comes later, and shakes.
        p.lean.z += 0.10 * osc(self.t, 2.2) * k * (0.3 + fast);
        p.tail.x += 0.9 * osc(self.t, 3.0) * k;
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.yaw += 0.35 * osc(self.t + 0.13 * i as f32, 3.0) * k * fast;
            f.pitch += 0.3 * osc(self.t + 0.2 * i as f32, 4.0) * k * fast;
        }
        // Whoever wipes floors has his dignity.
        face(p, &mien::RESIGNED, -0.35 * self.side, 0.1, k);
        face(p, &mien::SMUG, -0.5 * self.side, 0.1, k * smooth(0.9, 0.3, fast) * smooth(0.5, 0.9, self.u));
        p.beak = 0.10;
        (p.curious, p.life) = (0.0, 0.5);
    }
    #[optimize(size)]
    fn stands(&mut self, c: &mut Ctx, worked: bool) {
        let (u, s) = (self.u, self.side);
        self.speed = 0.0;
        if worked {
            c.score(u - self.dt, u, &[(0.42, Sound::DuangBelly, 1.3, 0.35), (0.62, Sound::DuangBelly, 1.4, 0.35)]);
            if self.now(0.50) {
                self.told = true;
                self.both.say(c, "small");
            }
        }
        let pats = if worked { smooth(0.25, 0.40, u) * smooth(1.05, 0.85, u) } else { 0.0 };
        let p = &mut *c.pose;
        p.yaw += 0.42 * s;
        p.head.y += 0.15 * s;
        // Pat, pat: a little dust, that is all.
        let beat = osc(u - 0.32, 5.0).max(0.0) * pats;
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.35 * pats, w.swing + (0.75 + 0.35 * beat) * pats));
        p.head.x -= 0.30 * pats;
        p.squash -= 0.03 * beat;
        if !worked {
            p.hips.y += 0.03 * bump((u * 1.4).fract());
        }
        p.head.z += 0.07 * s * osc(u, 0.7) * (1.0 - pats);
        p.tail.x += 0.5 * osc(u, 2.6);
        face(p, &mien::KEEN, 0.7 * s, 0.0, 1.0);
        face(p, &mien::SMUG, -0.3 * s, 0.2, if worked { smooth(0.4, 0.6, u) * smooth(2.4, 2.1, u) } else { 0.0 });
        p.beak = 0.10;
        p.curious = 0.0;
    }
    /// Snap goes the rope, and what was at the end of it is a ball.
    #[optimize(size)]
    fn rolls(&mut self, c: &mut Ctx) -> bool {
        const HOPS: [f32; 3] = [0.12, 0.66, 1.04];
        const SITS: f32 = 1.30;
        let (u, s) = (self.u, self.side);
        c.score(u - self.dt, u, &[
            (0.02, Sound::Whoosh, 1.6, 0.5), (0.12, Sound::Pop, 1.1, 0.5), (HOPS[1], Sound::DuangBelly, 1.1, 0.7), (HOPS[2], Sound::DuangBelly, 1.35, 0.5), (SITS, Sound::Thud, 1.6, 0.4),
            (SITS + 0.35, Sound::Fanfare, 1.25, 0.5),
        ]);
        self.cord.size = 1.0 - smooth(0.0, 0.16, u);
        let k = part(0.05, SITS, u);
        self.x = self.start * (1.0 - smooth(0.0, 1.0, k));
        let ball = smooth(0.02, 0.14, u) * smooth(SITS + 0.10, SITS - 0.10, u);
        let hops = 0.75 * bump(part(HOPS[0], HOPS[1], u)) + 0.34 * bump(part(HOPS[1], HOPS[2], u)) + 0.12 * bump(part(HOPS[2], SITS, u));
        for at in [HOPS[1], HOPS[2]] {
            if self.now(at) {
                c.soft.bounce(-2.2);
                c.fx.pop(Bit::Puff, vec2(self.x, 0.05), c.rng);
            }
        }
        if self.now(SITS + 0.30) {
            self.both.mark(c);
            self.both.earn(c, 20.0);
            self.both.done(c, 1);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Star, vec2(0.6 * m, 1.8), c.rng);
            }
        }
        if self.now(SITS + 0.65) {
            self.both.closes = true;
            self.both.say(c, if self.told { "champ" } else { "small" });
        }
        let p = &mut *c.pose;
        p.swell.ball = ball;
        p.size *= 1.0 - 0.18 * ball;
        p.pivot = 0.80;
        // (Once round for every hop, and the last one lands it on its behind.)
        p.roll += (s * std::f32::consts::TAU * 2.0 * smooth(0.0, 1.0, part(HOPS[0], SITS, u))) * if ball > 0.0 { 1.0 } else { 0.0 };
        p.at.y += hops - 0.10 * ball;
        p.squash -= [HOPS[1], HOPS[2]].iter().map(|a| 0.24 * bump(part(a - 0.05, a + 0.13, u))).sum::<f32>();
        for (i, m) in [(0, 1.0), (1, -1.0)] {
            p.foot[i].at += vec3(-0.06 * m, 0.10, 0.10) * ball;
            p.swell.foot[i] -= 0.6 * ball;
        }
        face(p, &mien::TICKLED, 0.0, 0.0, ball);
        // There it sits. It has won, whatever that was.
        let sat = smooth(SITS - 0.12, SITS, u);
        sits(p, sat * smooth(3.55, 3.25, u));
        face(p, &mien::SMUG, 0.25 * s, 0.25, smooth(SITS, SITS + 0.15, u));
        let k = smooth(SITS + 0.2, SITS + 0.4, u);
        p.head.x += 0.16 * k;
        p.lean.x += 0.06 * k;
        p.wing.iter_mut().for_each(|w| w.raise += (0.45 + 0.12 * osc(u, 1.4)) * k);
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.pitch += 0.20 * osc(u + 0.25 * i as f32, 1.6) * k;
        }
        p.curious = 0.0;
        u > 3.6
    }
}

impl Act for Small {
    fn name(&self) -> &'static str {
        "tug"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn pads(&self) -> bool {
        true
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    fn pace(&self) -> f32 {
        QUICK
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !std::mem::replace(&mut self.begun, true) {
            self.side = c.side(1.75, 0.95);
            // (As much floor as there is on both sides.)
            self.room = (c.free(1.0).min(c.free(-1.0)) - 1.15).clamp(0.30, ROOM);
        }
        let s = if self.at == At::Rolls || c.free(-self.side) < 1.4 { 1.0 } else { -self.side };
        let stop = self.both.step(c, vec2(CROSS.x.min((c.free(s) - 0.25).max(0.9)) * s, CROSS.y), 2.5);
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        self.touches(c);
        let beak = c.skin.rig.hook(Hook::Beak).transform_point3(vec3(0.0, 0.0, -0.05));
        self.cord.duck = if self.lies > 0.4 { 9.0 } else { self.x };
        // Where the ring wants to be, and where all of it lies then.
        let pulled = match self.hand {
            Some((p, off)) => Some(p + off),
            None if self.tap > 0.0 => Some(vec2(self.x + self.side * (REACH + 0.10 + 0.55 * smooth(0.5, 0.2, self.tap)), 0.45)),
            None => None,
        };
        let ring = pulled.map(|to| {
            let off = to - beak.truncate();
            let mut p = beak.truncate() + off.clamp_length_max(LONG + 0.06);
            p.y = p.y.max(RING);
            let z = lerp(self.cord.ring.z, 0.95, (10.0 * self.dt).min(1.0));
            self.cord.ring.lerp(p.extend(z), smooth(0.0, 0.14, self.since.max(0.5 - self.tap)).max(0.25))
        });
        self.cord.step(self.dt, beak, ring);
        glide(&mut self.cord.taut, if ring.is_some() && self.at == At::Mops { 0.9 } else { 0.0 }, 0.05, self.dt);
        self.lanes.iter_mut().for_each(|l| l.t += self.dt);
        self.lanes.retain(|l| l.t < SHINES);
        let mut over = false;
        let mops = matches!(self.at, At::Mops) || self.at == At::Alone && self.u < 2.75;
        glide(&mut self.lies, mops as u8 as f32, 0.045, self.dt);
        match self.at {
            At::Takes => {
                let u = self.u;
                self.cord.size = smooth(0.12, 0.40, u);
                self.stands(c, false);
                c.pose.head.x += 0.30 * bump(part(0.05, 0.45, u));
                if self.now(0.20) {
                    c.sound(Sound::Whoosh, 1.5, 0.5);
                    self.cord.v = vec3(2.4 * self.side, 1.5, 0.0);
                }
                if self.now(0.50) {
                    self.both.say(c, "ready");
                }
                if u > 0.9 || self.hand.is_some() {
                    self.cord.size = 1.0;
                    self.wait = Wait::new(self.both.past(c).times > 0);
                    self.go(At::Stands(false), c.pose);
                }
            }
            At::Stands(worked) => {
                self.stands(c, worked);
                // As soon as the rope is as long as it is, there is nothing it could do about it.
                let far = pulled.map_or(0.0, |p| p.distance(beak.truncate()));
                if pulled.is_some() && far > LONG * 0.96 && (self.rests < 0.1 || self.tap > 0.0) && self.u > 0.15 {
                    let way = pulled.map_or(0.0, |p| p.x - self.x);
                    if way.abs() > 0.5 {
                        self.side = way.signum();
                    }
                    c.bubble.hush_read();
                    c.sound(Sound::Thud, 1.5, 0.5);
                    c.sound(Sound::Muffled, 1.3, 0.5);
                    c.fx.pop(Bit::Puff, vec2(self.x, 0.05), c.rng);
                    self.go(At::Mops, c.pose);
                } else if pulled.is_none() && worked && self.u > 0.9 && self.far > ENOUGH || self.t > MOST {
                    c.bubble.hush_read();
                    self.go(At::Rolls, c.pose);
                }
                match self.wait.step(self.dt, pulled.is_some()) {
                    Some(Nudge::Shows) => {
                        self.cord.v += vec3(2.3 * self.side, 1.8, 0.0);
                        c.sound(Sound::Muffled, 1.25, 0.5);
                    }
                    Some(Nudge::Says) => self.both.say(c, "nudge"),
                    Some(Nudge::Alone) => self.go(At::Alone, c.pose),
                    None => {}
                }
            }
            At::Mops => {
                let goal = pulled.map_or(self.x, |p| p.x - self.side * REACH);
                self.mops(c, goal);
                if pulled.is_none() && self.u > 0.35 {
                    // They have let go of it: that was the floor.
                    self.both.earn(c, 8.0);
                    self.wait = Wait::new(true);
                    let at = if self.far > ENOUGH && self.told { At::Rolls } else { At::Stands(true) };
                    self.go(at, c.pose);
                } else if self.rests > RESTS && self.tap == 0.0 && self.u > 0.7 || self.t > MOST {
                    self.both.earn(c, 8.0);
                    self.go(At::Stands(true), c.pose);
                }
            }
            At::Alone => {
                // There, and back again; its feet row.
                let u = self.u;
                let goal = self.start + self.side * (self.room.min(1.0) - self.start * self.side) * smooth(0.3, 1.2, u) - self.side * 2.0 * self.room.min(1.0) * smooth(1.5, 2.6, u);
                self.mops(c, goal);
                for (i, f) in c.pose.foot.iter_mut().enumerate() {
                    f.at.y += 0.12 * osc(u + 0.17 * i as f32, 3.0) * self.lies;
                }
                if pulled.is_some() {
                    self.go(At::Mops, c.pose);
                } else if u > 2.75 {
                    self.far = self.far.max(ENOUGH + 0.1);
                    self.go(At::Stands(true), c.pose);
                }
            }
            At::Rolls => over = self.rolls(c),
        }
        c.pose.at.x += self.x;
        if let Some(old) = &self.old {
            let k = smooth(0.0, if self.at == At::Rolls { 0.06 } else { 0.16 }, self.u);
            if k < 1.0 {
                *c.pose = old.mix(c.pose, k);
            } else {
                self.old = None;
            }
        }
        self.both.wear(c.pose);
        if over {
            c.bubble.hush_read();
        }
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        let cross = self.both.packs(dt);
        cross || self.packs < 0.28 && (self.cord.size > 0.0 || !self.lanes.is_empty())
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        let [ring, rope] = self.cord.near(at);
        self.both.wants(at) || self.takes_part() && (ring < 0.32 || rope < 0.10)
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn room(&self) -> Room {
        let far = self.room + 1.75;
        Room { left: far, right: far, up: 2.85, down: 0.45 }
    }
    fn crown(&self, _p: &Pose) -> f32 {
        lerp(2.05, 1.60, self.lies)
    }
    fn voice(&self) -> f32 {
        self.x
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.cord.draw(rig, cam, 1.0 - smooth(0.0, 0.26, self.packs));
    }
    /// So clean that it shines.
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, _body: &Canvas, cam: &Cam) {
        let u = cam.unit;
        for l in &self.lanes {
            let k = smooth(SHINES, 0.35, l.t) * (1.0 - self.packs / 0.28).max(0.0) * smooth(0.05, 0.4, (l.b - l.a).abs());
            let [a, b] = [l.a, l.b].map(|x| cam.at(vec3(x, 0.0, 0.25)));
            let mid = (a + b) * 0.5;
            let flat = vec2(1.0, 2.2);
            let bar = |p: Vec2, by: Vec2, r: f32, cut: f32| capsule((p - by * u) * flat, (a - mid) * cut, (b - mid) * cut, r * u);
            let reach = 0.5 * (b - a).length() + 0.3 * u;
            c.shape(mid, reach, ink(0xBFE6F5, 0.55 * k), |p| bar(p, Vec2::ZERO, 0.16, 1.0));
            c.shape(mid, reach, ink(0xFFFFFF, 0.90 * k), |p| bar(p, vec2(0.0, -0.025), 0.05, 0.80));
            // And a glint where it has begun.
            let r = 0.17 * u * bump(part(0.05, 0.75, l.t + 0.05)) * k;
            c.shape(a + vec2(0.0, -0.10 * u), r + 2.0, ink(0xFFFFFF, 0.95), |p| {
                let q = p.abs();
                (q.x + q.y + 3.0 * (q.x * q.y).sqrt() - r) * 0.5
            });
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.packs == 0.0 && self.takes_part() {
            self.cord.pad(c, cam);
        }
        self.both.front(c, cam);
    }
}
