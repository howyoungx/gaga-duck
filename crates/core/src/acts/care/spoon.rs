//! Its medicine. Held out to it, it looks the other way, every time. Taken away, it comes after it, further and further, and has it.
use super::*;
use crate::acts::Touch;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Hook, Paint, Region};
use crate::shape::ellipsoid;
use crate::util::part;
use std::rc::Rc;

/// So near to its beak it will have nothing of it; and so far off it is sorry.
const NEAR: f32 = 0.62;
const FAR: f32 = 0.74;
/// Where its beak is, and where the spoon is held out to it: so far to the side, and so far before it.
const BEAK: Vec2 = vec2(0.0, 1.06);
const HELD: f32 = 0.42;
const Z: f32 = 1.05;
/// It stretches after the spoon for so long before it jumps.
const LURES: f32 = 1.5;

// What happens once it has it, in seconds after the snap.
const GULP: f32 = 0.75;
const BITTER: f32 = 1.55;
const SMACKS: f32 = 3.2;
const MORE: f32 = 4.0;
const END: f32 = 5.9;
const HIDES: f32 = 7.9;
const FLIES: f32 = 9.0;

/// The spoon: its bowl is around the origin, its handle goes off to the right and down. `full`: so much is in it.
pub(super) fn draw(rig: &mut Rig, place: &Affine3A, full: f32, cam: &Cam) {
    thread_local!(static PARTS: [Rc<Mesh>; 3] = {
        let bowl = |p: Vec3| ellipsoid(p, Vec3::ZERO, vec3(0.165, 0.105, 0.130)).max(p.y - 0.012);
        let bowl = Mesh::carve(&bowl, vec3(0.0, -0.03, 0.0), vec3(1.2, 0.8, 1.0), 10, 0.25, &|_, _| hex(0xF3F6FA));
        let goo = Mesh::carve(&|p| ellipsoid(p, vec3(0.0, 0.010, 0.0), vec3(0.142, 0.046, 0.108)), vec3(0.0, 0.010, 0.0), vec3(1.2, 0.4, 1.0), 8, 0.2, &|_, _| hex(0x57C48B));
        let line: Vec<Vec3> = (0..=14).map(|i| i as f32 / 14.0).map(|t| vec3(0.13 + 0.50 * t, -0.010 + 0.05 * (t * 3.1).sin() - 0.03 * t, 0.0)).collect();
        let stem = Mesh::tube(&line, &|t| (0.024 + 0.022 * smooth(0.55, 0.85, t)) * (1.0 - part(0.86, 1.0, t).powi(3)).max(0.02).sqrt(), 9, &|t| hex(0xF3F6FA).lerp(hex(0xF08FA0), smooth(0.48, 0.50, t)));
        [bowl, goo, stem].map(Rc::new)
    });
    let [bowl, goo, stem] = PARTS.with(Clone::clone);
    rig.add(&bowl, place, Paint::GLOSSY, cam);
    rig.add(&stem, place, Paint::GLOSSY, cam);
    if full > 0.02 {
        rig.add(&goo, &(*place * Affine3A::from_scale(vec3(1.0, full.max(0.1), 1.0))), Paint::GLOSSY, cam);
    }
}
/// It lies at its feet, on this side.
pub(super) fn lies(side: f32, size: f32) -> Affine3A {
    placed(near(rest(side), 0.55), side, size)
}
fn rest(side: f32) -> Vec2 {
    vec2(0.93 * side, 0.12)
}
/// In front of us, its handle away from the duck, and one sees what is in it.
fn placed(at: Vec3, side: f32, size: f32) -> Affine3A {
    let way = if side < 0.0 { std::f32::consts::PI } else { 0.0 };
    turned(at, Quat::from_rotation_x(0.55) * Quat::from_rotation_y(way) * Quat::from_rotation_z(-0.12), 1.25 * size)
}

pub(super) struct Spoon {
    common: Common,
    side: f32,
    /// Where the spoon is, and where it is on its way to.
    at: Vec2,
    to: Vec2,
    /// It is in somebody's hand: how far from the middle of it, where they took it, and whether they have moved it since.
    hand: Option<(Vec2, Vec2, bool)>,
    /// It has been let go of so long ago.
    lies: f32,
    /// It is near its beak; how often it has been; how much it looks the other way, and to which side.
    near: bool,
    noes: u32,
    no: f32,
    from: f32,
    /// It has been taken away for so long.
    away: f32,
    /// Seconds since it has it.
    has: Option<f32>,
    /// It fell for it by itself.
    alone: bool,
    snapped: Vec2,
    sneeze: Option<bool>,
    t: f32,
}

impl Spoon {
    pub(super) fn new(side: f32, end: &str) -> Self {
        let sneeze = match end {
            "sneeze" => Some(true),
            "hide" => Some(false),
            _ => None,
        };
        Spoon { common: Common::new(), side, at: rest(side), to: rest(side), hand: None, lies: 0.0, near: false, noes: 0, no: 0.0, from: side, away: 0.0, has: None, alone: false, snapped: Vec2::ZERO, sneeze, t: 0.0 }
    }
    fn over(&self, at: Vec2) -> bool {
        let out = at - self.at;
        let d = vec2((out.x * self.side - 0.28).abs() - 0.42, out.y.abs() - 0.10).max(Vec2::ZERO).length();
        self.has.is_none() && d < 0.17
    }
    /// What their hands do with it.
    fn hands(&mut self, c: &mut Ctx) {
        for t in c.touches {
            match *t {
                Touch::Down(p) if self.over(p) => (self.hand, self.common.idle) = (Some((self.at - p, p, false)), 0.0),
                Touch::Move(p) => {
                    if let Some((off, from, far)) = &mut self.hand {
                        *far |= p.distance(*from) * c.unit > 6.0 * c.area.scale;
                        if *far {
                            self.to = p + *off;
                        }
                        self.common.idle = 0.0;
                    }
                }
                Touch::Up(_) => {
                    if let Some((_, _, false)) = self.hand.take() {
                        // A click: there it goes; and another one: back again.
                        self.to = if self.to.distance(BEAK) < FAR { vec2(1.25 * self.side, 0.55) } else { BEAK + vec2(HELD * self.side, -0.02) };
                    }
                    self.lies = 0.0;
                }
                _ => {}
            }
        }
        self.to = self.to.clamp(vec2(-1.95, 0.12), vec2(1.95, 2.35));
        if self.hand.is_none() {
            self.lies += c.dt;
            // Nobody holds it any more: it sinks.
            if self.lies > 3.0 {
                self.to = rest(self.side);
            }
        }
        let half = if self.hand.is_some_and(|h| h.2) { 0.035 } else { 0.11 };
        glide(&mut self.at.x, self.to.x, half, c.dt);
        glide(&mut self.at.y, self.to.y, half, c.dt);
        // It lies there and makes half a move by itself: so that is how it is done.
        let show = self.common.idle;
        if self.hand.is_none() && self.noes == 0 && (3.0..10.0).contains(&show) {
            let k = bumps((show % 3.0) / 1.1);
            self.at = self.at.lerp(BEAK + vec2(1.0 * self.side, -0.15), 0.16 * k);
        }
        // (Its handle always points away from the duck.)
        if self.at.x.signum() != self.side && self.at.x.abs() > 0.30 {
            self.side = self.at.x.signum();
        }
    }
    /// Before it has it.
    fn waits(&mut self, c: &mut Ctx) {
        self.hands(c);
        let d = self.at.distance(BEAK);
        if !self.near && d < NEAR {
            (self.near, self.away) = (true, 0.0);
            self.noes += 1;
            if self.at.x.abs() > 0.1 {
                self.from = self.at.x.signum();
            }
            c.soft.kick(Node::Head, vec3(-1.4 * self.from, 0.0, 0.0));
            if self.noes % 2 == 1 {
                refuses(c);
            } else {
                c.bubble.hush_read();
                c.sound(Sound::Muffled, 1.1, 0.6);
            }
        } else if self.near && d > FAR {
            self.near = false;
        }
        if self.near && self.at.x.abs() > 0.2 && self.at.x.signum() != self.from {
            // From the other side, then. No.
            self.from = self.at.x.signum();
            c.sound(Sound::Shake, 1.3, 0.4);
        }
        glide(&mut self.no, self.near as u8 as f32, 0.07, c.dt);
        let alone = self.common.idle > ALONE;
        if !self.near && (self.noes > 0 || alone) {
            self.away += c.dt;
        }
        self.alone |= alone;
        if self.away > 0.3 + LURES {
            (self.has, self.snapped) = (Some(0.0), self.at);
            self.hand = None;
            self.from = self.at.x.signum();
            c.bubble.hush_read();
            c.sound(Sound::Ga, 1.35, 0.7);
        }
        // How it looks.
        let (p, s, n) = (&mut *c.pose, self.from, self.no);
        p.curious = 0.4 * (1.0 - n);
        mien::HUFFY.shut().on(p, n);
        p.cheek = [0.5 * n; 2];
        p.beak *= 1.0 - n;
        p.head += vec3(0.16, -0.95 * s, 0.05 * s) * n;
        p.yaw -= 0.28 * s * n;
        p.lean.z += 0.10 * s * n;
        p.crane.x -= 0.05 * s * n;
        p.head.y += 0.03 * osc(self.t, 6.0) * n * smooth(0.5, 0.0, (self.common.idle * 0.7) % 1.0);
        if self.noes >= 3 {
            // And a wing before it.
            let w = &mut p.wing[(s < 0.0) as usize];
            w.raise = lerp(w.raise, 1.30 + 0.06 * osc(self.t, 3.0), n);
            w.swing = lerp(w.swing, 1.15, n);
        }
        // Gone? It looks after it, out of the corner of its eye; then its neck gets longer and longer.
        let u = self.away - 0.3;
        if !self.near && u > 0.0 && self.has.is_none() {
            let to = (self.at - BEAK).normalize_or(Vec2::X);
            let (peeks, longs) = (smooth(0.0, 0.25, u), smooth(0.35, LURES, u));
            if self.alone && self.noes == 0 {
                // (First it makes sure that nobody looks.)
                p.head.y -= 0.7 * self.side * hold(u, 0.6, 0.1, 0.1);
            }
            mien::KEEN.on(p, peeks * (1.0 - longs));
            mien::CRAVING.on(p, longs);
            p.face.look = [to.x * 1.1, to.y * 0.8];
            stretches(p, to, 0.8 * longs);
            p.head.z += 0.02 * osc(self.t, 9.0) * longs;
            p.wing.iter_mut().for_each(|w| w.raise += 0.35 * longs);
            p.tail.x += 0.8 * osc(self.t, 4.0) * longs;
        }
    }
    /// It has it.
    fn eats(&mut self, c: &mut Ctx, was: f32, t: f32) -> bool {
        let s = self.from;
        let at = |x: f32| t >= x && was < x;
        if at(0.0) || was == 0.0 && t > 0.0 && t <= c.dt * 1.01 {
            c.soft.bounce(1.2);
        }
        if at(0.16) {
            c.sound(Sound::Crunch, 0.8, 0.8);
            c.soft.kick(Node::Head, vec3(1.5 * s, -1.0, 0.0));
        }
        if at(GULP) {
            c.sound(Sound::Gulp, 0.95, 0.9);
        }
        if at(GULP + 0.35) {
            well(c);
        }
        if at(BITTER + 0.2) {
            c.sound(Sound::Shake, 1.2, 0.7);
            c.sound(Sound::Wronged, 1.25, 0.5);
        }
        if at(SMACKS) {
            c.sound(Sound::Nibble, 0.9, 0.6);
        }
        if at(MORE + 0.35) {
            c.sound(Sound::Ga, 1.3, 0.7);
            c.say(SAYS[1].1[2]);
        }
        let sneeze = *self.sneeze.get_or_insert_with(|| c.bags.draw("care.end", 2, c.rng) == 1);
        let p = &mut *c.pose;
        p.curious = 0.0;
        // Out it shoots, with all it has.
        let out = k!(t; 0.0 0.8, 0.14 1.25, 0.26 1.25, 0.62 0);
        stretches(p, (self.snapped - BEAK).normalize_or(Vec2::X), out);
        p.beak = k!(t; 0.0 0.3, 0.10 1, 0.17 0.2, 1.0 0.16, 1.1 0.16);
        mien::SQUINT.on(p, hold(t - 0.3, 0.6, 0.1, 0.1));
        p.beak = p.beak.max(0.14);
        // Down with it.
        let g = part(GULP, GULP + 0.8, t);
        if g > 0.0 && g < 1.0 {
            p.gulp = g;
        }
        p.head.x += 0.22 * hold(t - GULP + 0.2, 0.7, 0.15, 0.2);
        // From below to the top it comes up in it, and down again.
        let b = hold(t - BITTER, SMACKS - BITTER, 0.25, 0.3);
        p.flush = k!(t; 1.55 0, 2.35 1, 2.75 1, 3.2 0);
        mien::STARTLED.on(p, hold(t - BITTER, 0.55, 0.1, 0.1));
        mien::TICKLED.on(p, hold(t - BITTER - 0.5, 1.15, 0.1, 0.2));
        p.face.smile = lerp(p.face.smile, -0.9, b);
        p.beak = lerp(p.beak, 0.16, b);
        let shiver = hold(t - BITTER - 0.35, 1.2, 0.1, 0.4);
        p.lean.z += 0.045 * osc(t, 9.0) * shiver;
        p.head.y += 0.10 * osc(t, 9.0) * shiver;
        p.squash += 0.05 * b;
        p.crane.y += 0.05 * b;
        p.wing.iter_mut().enumerate().for_each(|(i, w)| w.raise += (0.55 + 0.14 * osc(t + 0.05 * i as f32, 9.0)) * shiver);
        // Hm. Not so bad.
        let hm = hold(t - SMACKS, 0.95, 0.15, 0.2);
        mien::CURIOUS.on(p, hm);
        p.beak = lerp(p.beak, 0.16 + 0.14 * osc(t, 4.5).max(0.0), hm);
        // Another one.
        let more = hold(t - MORE, END - MORE, 0.25, 0.25);
        mien::CRAVING.on(p, more);
        p.beak = p.beak.max(0.16 * more);
        p.head.z -= 0.14 * s * more;
        p.lean.x += 0.08 * more;
        let w = &mut p.wing[(s > 0.0) as usize];
        w.raise += (0.85 + 0.10 * osc(t, 2.4)) * more;
        w.swing += 1.05 * more;
        let e = t - END;
        if sneeze {
            // Its own medicine: that was the last one.
            let u = e + 0.05;
            if e > 0.0 {
                sneezes(p, u, s, 0.62);
            }
            bursts(c, was - END + 0.05, u, s, 0.85);
            if at(END + BURSTS - 0.05) {
                c.soft.bounce(2.0);
                c.sound(Sound::Whoosh, 1.2, 0.7);
            }
            if at(END + 2.35) {
                c.sound(Sound::Proud, 1.1, 0.6);
            }
            mien::SMUG.on(c.pose, hold(e - 2.25, 1.1, 0.2, 0.2));
            return t > FLIES + 0.3;
        }
        // It is a treasure, and nobody has seen it.
        let hides = hold(e, HIDES - END + 0.2, 0.25, 0.3);
        mien::SMUG.looking(-0.7 * s, 0.1).on(p, hides * smooth(0.5, 0.7, e));
        p.yaw -= 0.50 * s * hides;
        p.head.y += 0.40 * s * hides;
        let w = &mut p.wing[(s < 0.0) as usize];
        w.raise += 0.5 * hides;
        w.swing -= 0.9 * hides;
        p.tail.x += 0.9 * osc(t, 4.0) * smooth(0.7, 1.0, e) * hides;
        if at(END + 0.15) {
            c.sound(Sound::Whoosh, 1.5, 0.35);
        }
        if at(END + 0.85) {
            c.sound(Sound::Chuckle, 1.1, 0.6);
        }
        t > HIDES + 0.4
    }
}
fn bumps(x: f32) -> f32 {
    if x < 1.0 { (x * std::f32::consts::PI).sin().powi(2) } else { 0.0 }
}
/// All of it leans over that way, and its neck even further.
fn stretches(p: &mut Pose, to: Vec2, k: f32) {
    let down = (-to.y).max(0.0);
    p.at.x += 0.16 * to.x * k;
    p.lean.z -= 0.24 * to.x * k;
    p.lean.x -= 0.22 * down * k;
    p.crane += vec3(0.20 * to.x, 0.12 * to.y, 0.10) * k;
    p.head += vec3(0.25 * to.y, 0.45 * to.x, -0.16 * to.x) * k;
    p.squash += 0.06 * k;
    p.foot[(to.x > 0.0) as usize].at.y += 0.05 * k;
}

impl Act for Spoon {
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
        Room { left: 2.6, right: 2.6, ..Room::default() }
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.common.stop.hit(at) || self.over(at)
    }
    fn cross(&self) -> Option<Vec2> {
        self.common.stop.place()
    }
    fn mute(&self) -> bool {
        self.has.is_some_and(|t| t < MORE)
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        if self.common.step(c, self.side) {
            return Flow::Done;
        }
        if let Some(was) = self.has {
            self.has = Some(was + c.dt);
            return if self.eats(c, was, was + c.dt) { Flow::Done } else { Flow::Stay };
        }
        self.waits(c);
        Flow::Stay
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.common.pack(dt)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let size = self.common.size();
        let Some(t) = self.has else {
            // (It leans over a little when it is held out.)
            let z = lerp(0.55, Z, smooth(0.2, 0.7, self.at.y));
            return draw(rig, &placed(near(self.at, z), self.side, size), 1.0, cam);
        };
        // From where it was into its beak.
        let s = self.from;
        let free = placed(near(self.snapped, Z), s, size);
        let hook = rig.hook(Hook::Beak);
        let out = Quat::from_rotation_y(if s < 0.0 { std::f32::consts::PI } else { 0.0 } - 0.85 * s) * Quat::from_rotation_z(0.10 + 0.05 * osc(t, 2.0) * smooth(1.2, 0.3, t));
        let held = hook * Affine3A::from_scale_rotation_translation(Vec3::splat(1.25 * size.max(0.001)), out, vec3(0.05 * s, -0.015, 0.02));
        let k = smooth(0.08, 0.17, t);
        let mut place = Affine3A { matrix3: glam::Mat3A::from_quat(quat(&free).slerp(quat(&held), k)) * (1.25 * size), translation: free.translation.lerp(held.translation, k) };
        let e = t - END;
        if self.sneeze == Some(true) {
            let u = e - BURSTS + 0.05;
            if u > 0.0 {
                // Off it goes.
                let far = vec3(2.6 * s * u, 1.7 * u - 2.6 * u * u, 0.3 * u);
                place.translation += glam::Vec3A::from(far);
                place.matrix3 = glam::Mat3A::from_rotation_z(-9.0 * s * u) * place.matrix3 * (1.0 - smooth(0.45, 0.75, u)).max(0.001);
                if u > 0.75 {
                    return;
                }
            }
        } else if e > 0.0 {
            // Round it goes, behind its back.
            let k = smooth(0.0, 0.6, e);
            let to = vec3(0.15 * s, 0.62, -0.95);
            let by = vec3(1.0 * s, 0.75, 0.35);
            let from = Vec3::from(place.translation);
            place.translation = from.lerp(by, k).lerp(by.lerp(to, k), k).into();
            place.matrix3 = place.matrix3 * (1.0 - 0.45 * smooth(0.4, 1.0, k)).max(0.001);
            if e > HIDES - END {
                return;
            }
        }
        draw(rig, &place, smooth(GULP + 0.1, GULP - 0.2, t), cam);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        // What comes up in it, in bubbles.
        let Some(t) = self.has else { return };
        for i in 0..12 {
            let own = (i as f32 * 0.618).fract();
            let u = (t - BITTER - 0.95 * own) / 0.9;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let m = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = vec3(m * (0.62 + 0.22 * ((i as f32 * 0.37).fract()) + 0.04 * osc(t + own, 1.5)), 0.45 + 1.55 * u, 0.6);
            let r = (0.035 + 0.045 * own) * smooth(0.0, 0.2, u) * cam.unit;
            crate::acts::sleep::draw::bubble(c, cam.at(at), r, smooth(1.0, 0.8, u) * self.common.size());
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.common.stop.draw(c, cam);
    }
}
fn quat(a: &Affine3A) -> Quat {
    a.to_scale_rotation_translation().1
}
