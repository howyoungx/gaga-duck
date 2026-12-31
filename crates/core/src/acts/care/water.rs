//! Its curl gets water: the first is for the ground, the second for its face, and with the third it is up again, and in flower. And its
//! belly gets a rub, until what is in there has come up.
use super::*;
use crate::acts::Touch;
use crate::rig::{Hook, Region};
use crate::util::{back_out, part};
use std::cell::Cell;

/// So long a gush takes, and in it the water runs from here to there.
const GUSH: f32 = 1.55;
const RUNS: [f32; 2] = [0.35, 0.95];
/// The can on the ground, and over its head.
fn low(side: f32) -> Vec2 {
    vec2(1.08 * side, 0.36)
}
fn high(side: f32) -> Vec2 {
    vec2(0.62 * side, 2.52)
}
const LARGE: f32 = 1.35;

/// Its spout points to the duck.
fn placed(at: Vec3, side: f32, tip: f32, size: f32) -> Affine3A {
    let way = if side > 0.0 { std::f32::consts::PI } else { 0.0 };
    turned(at, Quat::from_rotation_z(side * tip) * Quat::from_rotation_y(way), LARGE * size)
}
pub(super) fn stands(side: f32, size: f32) -> Affine3A {
    placed(near(low(side), 0.35), side, 0.0, size)
}

pub(super) struct Water {
    common: Common,
    side: f32,
    end: Option<bool>,
    t: f32,
    at: Vec2,
    hand: Option<(Vec2, Vec2, bool)>,
    to: Vec2,
    tip: f32,
    /// How often it has poured, and since when it does now.
    n: u32,
    gush: Option<f32>,
    /// One more is wanted.
    more: bool,
    /// Since when its curl is up again.
    up: Option<f32>,
    kind: usize,
    spout: Cell<Vec3>,
}

impl Water {
    pub(super) fn new(side: f32, end: &str) -> Self {
        let end = match end {
            "sneeze" => Some(true),
            "hide" => Some(false),
            _ => None,
        };
        Water { common: Common::new(), side, end, t: 0.0, at: low(side), hand: None, to: low(side), tip: 0.0, n: 0, gush: None, more: false, up: None, kind: 0, spout: Cell::new(Vec3::ZERO) }
    }
    fn over(&self, at: Vec2) -> bool {
        self.up.is_none() && at.distance(self.at - Vec2::Y * 0.18) < 0.42
    }
    fn hands(&mut self, c: &Ctx) {
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.over(p) => (self.hand, self.common.idle) = (Some((self.at - p, p, false)), 0.0),
                Touch::Move(p) => {
                    if let Some((off, from, far)) = &mut self.hand {
                        *far |= p.distance(*from) * c.unit > 6.0 * c.area.scale;
                        if *far {
                            self.to = (p + *off).clamp(vec2(-1.9, 0.36), vec2(1.9, 2.6));
                        }
                        self.common.idle = 0.0;
                    }
                }
                Touch::Up(_) => match self.hand.take() {
                    Some((_, _, false)) => self.more = true,
                    Some(_) => self.to = low(self.side),
                    None => {}
                },
                _ => {}
            }
        }
        // Held over its head it pours, once and once more.
        let held = self.hand.is_some_and(|h| h.2);
        if held && self.to.y > 1.45 && self.to.x.abs() < 1.35 {
            self.more = true;
        }
        self.more |= self.common.idle > ALONE;
    }
    /// The water that has come down on it so far, `u` seconds after the can was tipped.
    fn gets(&self, p: &mut Pose, u: f32) {
        let s = self.side;
        let wet = hold(u - RUNS[0] - 0.12, 0.75, 0.10, 0.30);
        match self.n {
            1 => {
                // It steps aside.
                let k = k!(u; 0.15 0, 0.42 1, 1.15 1, 1.5 0);
                p.at.x -= 0.52 * s * k;
                p.at.y += 0.10 * hold(u - 0.18, 0.24, 0.1, 0.12);
                p.lean.z += 0.16 * s * k;
                mien::SMUG.looking(0.8 * s, 0.4).on(p, k);
            }
            2 => {
                // Into its face.
                mien::TICKLED.on(p, wet);
                p.face.smile = lerp(p.face.smile, -0.8, wet);
                p.beak = lerp(p.beak, 0.35, wet);
                p.squash -= 0.07 * wet;
                p.head.x -= 0.12 * wet;
                p.head.y += 0.10 * osc(u, 6.0) * wet;
                p.wing.iter_mut().for_each(|w| w.raise += (0.7 + 0.2 * osc(u, 6.0)) * wet);
            }
            _ => {
                mien::RESIGNED.on(p, smooth(0.0, 0.3, u));
                p.squash -= 0.04 * wet;
            }
        }
    }
}

impl Act for Water {
    fn name(&self) -> &'static str {
        "care"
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
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.5, right: 2.5, up: 3.0, ..Room::default() }
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.common.stop.hit(at) || self.over(at)
    }
    fn cross(&self) -> Option<Vec2> {
        self.common.stop.place()
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.common.pack(dt)
    }
    /// (Its words hang above the flower.)
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y + 0.38 * self.up.map_or(0.0, |t| smooth(0.0, 0.6, t))
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.t == 0.0 {
            self.kind = c.rng.below(2);
        }
        self.t += c.dt;
        if self.common.step(c, self.side) {
            return Flow::Done;
        }
        let s = self.side;
        if let Some(was) = self.up {
            let t = was + c.dt;
            self.up = Some(t);
            glide(&mut self.at.x, low(s).x, 0.16, c.dt);
            glide(&mut self.at.y, low(s).y, 0.16, c.dt);
            glide(&mut self.tip, 0.0, 0.08, c.dt);
            return self.blooms(c, was, t);
        }
        self.hands(c);
        if self.gush.is_none() && std::mem::take(&mut self.more) {
            self.gush = Some(0.0);
            self.n += 1;
        }
        let held = self.hand.is_some_and(|h| h.2);
        let to = if self.gush.is_some_and(|u| u < 1.1) { high(s) } else if self.n > 0 && !held { vec2(0.95 * s, 1.9) } else { self.to };
        let half = if held && self.gush.is_none() { 0.035 } else { 0.09 };
        glide(&mut self.at.x, to.x, half, c.dt);
        glide(&mut self.at.y, to.y, half, c.dt);
        let show = self.common.idle;
        if self.n == 0 && self.hand.is_none() && (3.0..10.0).contains(&show) {
            let k = (show % 3.0 / 1.0 * std::f32::consts::PI).sin().max(0.0) * ((show % 3.0) < 1.0) as u8 as f32;
            self.at.y += 0.10 * k;
            self.tip = 0.35 * k;
        }
        // It looks at the can, whatever that does.
        let p = &mut *c.pose;
        p.curious = 0.0;
        let to = (self.at - vec2(0.0, 1.3)).normalize_or(Vec2::Y);
        mien::CURIOUS.looking(to.x, to.y).on(p, if self.gush.is_some() { 0.0 } else { 0.8 });
        p.head.y += 0.25 * to.x;
        if let Some(was) = self.gush {
            let u = was + c.dt;
            self.gush = (u < GUSH).then_some(u);
            self.tip = 0.85 * hold(u - 0.12, 0.85, 0.22, 0.2);
            self.gets(p, u);
            let at = |x: f32| u >= x && was < x;
            if at(RUNS[0] + 0.05) {
                for i in 0..3 {
                    c.sound(Sound::Plop, 1.2 + 0.25 * i as f32, 0.45);
                }
            }
            if at(RUNS[0] + 0.18) {
                match self.n {
                    1 => c.sound(Sound::Chuckle, 1.2, 0.5),
                    2 => {
                        c.sound(Sound::Wronged, 1.2, 0.7);
                        c.soft.kick(Node::Head, vec3(0.0, -2.0, 0.0));
                    }
                    _ => {}
                }
            }
            let runs = u > RUNS[0] + 0.2 && u < RUNS[1] + 0.15;
            if runs && c.rng.chance(0.35) {
                let (at, low) = if self.n == 1 { (vec2(c.rng.range(-0.15, 0.2), 0.12), 0.0) } else { (vec2(c.rng.range(-0.45, 0.45), 1.95), 0.0) };
                c.fx.drop(at, low, c.rng);
            }
            if self.n == 2 && at(GUSH - 0.15) {
                c.say(SAYS[1].1[1]);
            }
            if self.n >= 3 && at(0.95) {
                self.up = Some(0.0);
                self.hand = None;
                well(c);
                c.sound(Sound::DuangHead, 1.5, 0.8);
                c.soft.kick(Node::Tuft, vec3(-2.0 * s, 9.0, 0.0));
                c.soft.bounce(2.2);
            }
        } else {
            glide(&mut self.tip, 0.0, 0.08, c.dt);
        }
        Flow::Stay
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let size = self.common.size();
        let gone = self.up.map_or(1.0, |t| smooth(1.6, 1.2, t));
        if gone > 0.02 {
            let place = placed(near(self.at, 0.35), self.side, self.tip, size * gone);
            self.spout.set(place.transform_point3(toys::SPOUT));
            toys::can(rig, &place, cam);
        }
        if let Some((open, off)) = self.flower() {
            let top = rig.hook(Hook::Tuft);
            let mut place = top * Affine3A::from_scale_rotation_translation(Vec3::splat(1.25 * size.max(0.001) * smooth(0.0, 0.35, open).max(0.05)), Quat::from_rotation_x(0.75), vec3(0.0, 0.0, 0.03));
            if off > 0.0 {
                place.translation += glam::Vec3A::new(2.3 * self.side * off, 1.9 * off - 2.8 * off * off, 0.0);
                place.matrix3 = glam::Mat3A::from_rotation_z(-7.0 * self.side * off) * place.matrix3 * (1.0 - smooth(0.6, 0.95, off)).max(0.001);
            }
            toys::bloom(rig, &place, self.kind, back_out(part(0.2, 1.0, open)), cam);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let Some(u) = self.gush.filter(|_| self.up.is_none()) else { return };
        let from = self.spout.get();
        const FALL: f32 = 0.26;
        // (The first one falls past it to the ground; the others end on its head.)
        let low = if self.n == 1 { 0.05 } else { 1.80 };
        let q = |gone: f32, x: f32| cam.at(from.lerp(vec3(-0.05 * self.side + x, low, 0.55), gone) + Vec3::Y * (0.16 * gone * (1.0 - gone)));
        // From where the last of it is down to where the first of it is.
        let (last, first) = (((u - RUNS[1]) / FALL).max(0.0), ((u - RUNS[0]) / FALL).min(1.0));
        if first <= last {
            return;
        }
        for (rgb, wide, a) in [(0x4F9AE0, 0.036, 0.95), (0x8CCBFA, 0.024, 1.0), (0xF0FAFF, 0.008, 0.9)] {
            for x in [-0.13, 0.0, 0.13] {
                for i in 0..6 {
                    let [p, r] = [i, i + 1].map(|i| lerp(last, first, i as f32 / 6.0)).map(|g| q(g, x * (1.0 + 0.10 * osc(u + 2.0 * g + x, 5.0))));
                    let (mid, w) = ((p + r) * 0.5, wide * cam.unit);
                    c.shape(mid, p.distance(r) * 0.5 + w + 2.0, ink(rgb, a), |d| capsule(d, p - mid, r - mid, w));
                }
            }
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.common.stop.draw(c, cam);
    }
}
const FLOWER: f32 = 4.9;
impl Water {
    /// The flower on its head: how far that is open, and since when it flies.
    fn flower(&self) -> Option<(f32, f32)> {
        let t = self.up?;
        let open = smooth(0.35, 1.0, t);
        if self.end == Some(true) {
            let off = t - FLOWER - BURSTS;
            return (open > 0.02 && off < 0.95).then_some((open, off.max(0.0)));
        }
        let open = open * smooth(FLOWER + 1.6, FLOWER + 1.3, t);
        (open > 0.02).then_some((open, 0.0))
    }
    /// It is up, it is in flower, and it does not know.
    fn blooms(&mut self, c: &mut Ctx, was: f32, t: f32) -> Flow {
        let s = self.side;
        let at = |x: f32| t >= x && was < x;
        let sneeze = *self.end.get_or_insert_with(|| c.bags.draw("care.end", 2, c.rng) == 1);
        let p = &mut *c.pose;
        p.curious = 0.0;
        p.squash += 0.08 * hold(t, 0.35, 0.05, 0.25);
        mien::STARTLED.on(p, hold(t, 0.6, 0.05, 0.2));
        // What? Is there anything?
        let looks = hold(t - 1.0, 1.7, 0.2, 0.25);
        mien::CURIOUS.looking(k!(t; 1.0 0.9, 1.8 0.9, 2.0 -0.9, 2.7 -0.9), 0.1).on(p, looks);
        p.head.y += 0.45 * k!(t; 1.0 0, 1.2 1, 1.8 1, 2.0 -1, 2.6 -1, 2.8 0);
        mien::SMUG.on(p, hold(t - 2.8, FLOWER - 2.8, 0.2, 0.25));
        p.head.z += 0.10 * hold(t - 2.8, FLOWER - 2.8, 0.3, 0.3);
        p.tail.x += 0.8 * osc(t, 3.0) * hold(t - 2.9, 1.5, 0.1, 0.3);
        if at(0.4) {
            c.sound(Sound::Pop, 1.4, 0.5);
        }
        if at(2.9) {
            c.say(SAYS[0].1[3]);
        }
        let e = t - FLOWER;
        if sneeze {
            // Whatever that is, it tickles.
            if e > 0.0 {
                sneezes(c.pose, e, s, 0.45);
            }
            bursts(c, was - FLOWER, e, s, 1.1);
            return if e > 2.5 { Flow::Done } else { Flow::Stay };
        }
        // It looks up; and up there is nothing.
        let up = hold(e, 1.7, 0.2, 0.3);
        mien::CURIOUS.looking(0.0, 1.0).on(c.pose, up);
        c.pose.head.x += 0.30 * up;
        if at(FLOWER + 1.45) {
            c.sound(Sound::Pop, 1.7, 0.4);
            c.fx.pop(Bit::Star, vec2(0.0, 2.1), c.rng);
            c.fx.pop(Bit::Star, vec2(0.0, 2.1), c.rng);
        }
        if e > 2.2 { Flow::Done } else { Flow::Stay }
    }
}

/// Its belly, under somebody's hand.
pub(super) struct Rub {
    common: Common,
    end: Option<bool>,
    t: f32,
    hand: Option<Vec2>,
    /// So fast the hand goes round (duck units a second), and where it is.
    fast: f32,
    /// How far the lump has come up, 0 to 1; and since when it is in its face.
    done: f32,
    up: Option<f32>,
    /// How far its own wings are at it; and how it stood last.
    mine: f32,
    pose: Pose,
}
/// So many seconds of rubbing it takes.
const RUBS: f32 = 3.0;
const BURPS: f32 = 1.0;
const LONG: f32 = 1.5;
impl Rub {
    pub(super) fn new(end: &str) -> Self {
        let end = match end {
            "sneeze" => Some(true),
            "hide" => Some(false),
            _ => None,
        };
        Rub { common: Common::new(), end, t: 0.0, hand: None, fast: 0.0, done: 0.0, up: None, mine: 0.0, pose: Pose::default() }
    }
}
impl Act for Rub {
    fn name(&self) -> &'static str {
        "care"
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
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, ..Room::default() }
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.common.stop.hit(at) || self.up.is_none() && on == Some(Region::Belly)
    }
    fn cross(&self) -> Option<Vec2> {
        self.common.stop.place()
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.common.pack(dt)
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        if self.common.step(c, 1.0) {
            return Flow::Done;
        }
        if let Some(was) = self.up {
            self.up = Some(was + c.dt);
            let flow = self.burps(c, was, was + c.dt);
            *c.pose = self.pose.mix(c.pose, smooth(0.0, 0.18, was + c.dt));
            return flow;
        }
        let mut went = Vec2::ZERO;
        for t in c.touches {
            match *t {
                Touch::Down(p) => (self.hand, self.common.idle) = (Some(p), 0.0),
                Touch::Move(p) => {
                    if let Some(h) = &mut self.hand {
                        went += p - *h;
                        *h = p;
                        self.common.idle = 0.0;
                    }
                }
                Touch::Up(_) => {
                    // (A click is a little rub, too.)
                    self.hand = None;
                    self.done += 0.05;
                }
                _ => {}
            }
        }
        // Nobody? Then its own wings do it.
        let own = self.common.idle > ALONE - 4.0;
        if own {
            went = 0.9 * c.dt * vec2(osc(self.t, 1.2), osc(self.t + 0.21, 1.2));
            self.fast = 1.2;
        }
        glide(&mut self.fast, (went.length() / c.dt.max(1e-3)).min(4.0), 0.12, c.dt);
        let rubs = smooth(0.15, 0.6, self.fast);
        self.done += c.dt * if rubs > 0.1 { rubs / RUBS } else { -0.08 };
        self.done = self.done.max(0.0);
        c.soft.kick(Node::Belly, vec3(went.x, went.y, 0.0) * 5.0);
        let before = self.t - c.dt;
        if rubs > 0.3 && (self.t * 2.0).floor() != (before * 2.0).floor() {
            c.sound(Sound::Stretch, 0.8 + 0.9 * self.done, 0.8);
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        // Up it comes.
        p.gulp = lerp(0.62, 0.10, self.done) + 0.03 * osc(self.t, 1.3);
        p.head.x -= 0.20 * (1.0 - self.done);
        mien::SQUINT.looking(0.0, -0.8).on(p, 0.7 * (1.0 - rubs));
        mien::BLISS.on(p, rubs * smooth(0.75, 0.5, self.done));
        mien::STARTLED.on(p, rubs * smooth(0.6, 0.85, self.done));
        p.beak *= smooth(1.0, 0.7, self.done);
        p.lean.z += 0.10 * went.x / c.dt.max(1e-3) * 0.12;
        p.hips.x += 0.02 * osc(self.t, 1.2) * rubs;
        glide(&mut self.mine, f32::from(own), 0.08, c.dt);
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise = lerp(w.raise, -0.10 + 0.12 * osc(self.t + 0.4 * i as f32, 1.2), self.mine);
            w.swing = lerp(w.swing, 1.75 + 0.18 * osc(self.t + 0.2 + 0.4 * i as f32, 1.2), self.mine);
        }
        self.pose = *c.pose;
        if self.done >= 1.0 {
            self.up = Some(0.0);
            self.hand = None;
            c.bubble.hush_read();
        }
        Flow::Stay
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.common.stop.draw(c, cam);
    }
}
impl Rub {
    /// It is in its face now; and out.
    fn burps(&mut self, c: &mut Ctx, was: f32, t: f32) -> Flow {
        let at = |x: f32| t >= x && was < x;
        let far = *self.end.get_or_insert_with(|| c.bags.draw("care.end", 2, c.rng) == 1);
        let out = hold(t - BURPS, LONG, 0.08, 0.25);
        let holds = smooth(0.0, 0.25, t) * smooth(BURPS + 0.05, BURPS - 0.03, t);
        let p = &mut *c.pose;
        p.curious = 0.0;
        p.cheek = [1.35 * holds; 2];
        p.flush = 0.75 * holds;
        mien::STARTLED.on(p, holds);
        p.beak = 0.0;
        p.head.y += 0.05 * osc(t, 11.0) * holds;
        p.squash += 0.05 * holds;
        p.crane.y += 0.05 * holds;
        // The longest there has ever been.
        mien::TICKLED.on(p, out);
        p.beak = p.beak * (1.0 - out) + (0.95 + 0.05 * osc(t, 13.0)) * out;
        p.face.tongue = out;
        p.head.x += 0.20 * out;
        p.head.y += 0.035 * osc(t, 13.0) * out;
        p.squash += 0.03 * osc(t, 13.0) * out - 0.05 * out;
        p.wing.iter_mut().for_each(|w| w.raise += (0.55 + 0.08 * osc(t, 13.0)) * out);
        if far {
            // So long that it goes backwards on it.
            p.at.x -= 0.55 * k!(t; 1.0 0, 2.4 1, 2.9 1, 3.8 0);
            p.yaw += 0.55 * k!(t; 0.9 0, 1.05 1, 2.5 1, 3.0 0);
            let steps = hold(t - 1.05, 2.7, 0.1, 0.2);
            p.foot[0].at.y += 0.07 * steps * osc(t, 4.0).max(0.0);
            p.foot[1].at.y += 0.07 * steps * (-osc(t, 4.0)).max(0.0);
        }
        // Who was that?
        let shy = hold(t - BURPS - LONG - 0.2, 2.6, 0.2, 0.35);
        if far {
            mien::SMUG.on(p, shy);
        } else {
            mien::SHY.on(p, shy);
            let w = &mut p.wing[0];
            w.raise = lerp(w.raise, 0.35, shy);
            w.swing = lerp(w.swing, 2.2, shy);
        }
        if at(BURPS - 0.4) {
            c.sound(Sound::Stretch, 1.9, 1.0);
        }
        if at(BURPS) {
            well(c);
            c.sound(Sound::Quack, 0.52, 0.95);
            c.sound(Sound::Puff, 0.6, 0.9);
            c.soft.bounce(-2.0);
        }
        if at(BURPS + 0.42) || at(BURPS + 0.84) {
            c.sound(Sound::Ga, 0.50, 0.85);
        }
        if (0.0..LONG).contains(&(t - BURPS)) && (t * 12.0).floor() != (was * 12.0).floor() {
            let side = if far { 1.0 } else { c.rng.range(-0.9, 0.9) };
            c.fx.blow(vec2(0.25 * side, 1.02), vec2(2.6 * side, c.rng.range(-0.5, 0.6)), 0.7, c.rng);
        }
        if at(BURPS + LONG + 0.5) {
            c.say(SAYS[1].1[3]);
        }
        if t > BURPS + LONG + 3.1 { Flow::Done } else { Flow::Stay }
    }
}
