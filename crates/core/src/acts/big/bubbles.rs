//! Soap bubbles. A little one bursts on its head. It blows a really big one - and that comes down on its head, too.
//!
//! Fingers and the pointer burst them in passing, so they are never in anybody's way. Then it blows another one.
//! Now and then it has swallowed some of it, and hiccups bubbles.
use super::{fetch, way, Set, Take, Things, FETCH};
use crate::acts::keys::{grin, k, osc, wig};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::face::Eye;
use crate::fx::Bit;
use crate::look;
use crate::mien;
use crate::mood::Care;
use crate::pose::Pose;
use crate::props::toys;
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use Sound::*;
use crate::util::{bump, glide, hold, part, smooth};
use glam::{vec2, vec3, Affine3A, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// Seconds of the film. A row of little ones; one sits down on its curl; bursts.
const ROW: f32 = 1.9;
const LANDS: f32 = 4.7;
const WET: f32 = 5.3;
/// A deep breath; it blows the big one; that comes loose, is above its head, sits on its neck.
const MORE: f32 = 6.2;
const BLOW: f32 = 7.0;
const LOOSE: f32 = 9.3;
const ABOVE: f32 = 11.1;
const ON: f32 = 11.9;
/// It dares to look. It walks on the moon. It laughs, and that is the end of it. It was fun.
const LOOK: f32 = 12.6;
const MOON: f32 = 13.6;
const POP: f32 = 15.9;
const FUN: f32 = 16.8;
const AWAY: f32 = 17.5;
const END: f32 = AWAY + FETCH;
/// Hic. (Seldom.) Hic! It shuts its beak tight; that does not help either.
const HICS: [f32; 3] = [19.2, 20.6, 22.2];
const TIGHT: f32 = 21.2;
const LAST: f32 = 24.2;
/// Not in the film: what it does when people have burst the big one.
const SPLASH: f32 = 30.0;

/// One step on the moon takes so long.
const HOP: f32 = 1.4;
/// How big the big one gets: its head has to fit in.
const BIG: f32 = 0.92;
/// So long a little one hangs at the ring.
const BIRTH: f32 = 0.2;
/// The ring of the wand is a little lower than the tip of the beak, or it would be before an eye.
const LOWER: f32 = -0.07;

/// What is heard (`Ctx::score`): it blows; the little one bursts on its head; the big one grows, hangs loose, bursts; it
/// lands, and laughs; and hiccups, each with a bubble.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (ROW - 0.05, Puff, 1.25, 0.60), (WET, Pop, 1.25, 0.55), (BLOW + 0.05, Puff, 0.75, 0.85), (BLOW + 0.70, Puff, 0.70, 0.70), (BLOW + 1.40, Puff, 0.65, 0.55),
    (LOOSE, Plop, 0.70, 0.95), (POP, Pop, 0.80, 0.70), (POP + 0.32, Thud, 1.1, 0.55), (FUN + 0.05, Chuckle, 1.05, 0.70),
    (HICS[0], Ga, 1.5, 0.50), (HICS[0] + 0.08, Plop, 1.4, 0.60), (HICS[1], Ga, 1.6, 0.50), (HICS[1] + 0.08, Plop, 1.6, 0.60),
    (HICS[2], Ga, 1.4, 0.65), (HICS[2] + 0.08, Plop, 1.2, 0.70),
];

struct Soap {
    at: Vec3,
    v: Vec3,
    /// Where it left the ring.
    from: Vec3,
    /// How big it is, and how big it will be.
    r: f32,
    full: f32,
    /// Below 0: it is not there yet.
    age: f32,
    life: f32,
    own: f32,
    /// How fast it is blown to the side.
    aside: f32,
    /// Seconds since it burst.
    burst: Option<f32>,
}

impl Soap {
    fn lives(&self) -> bool {
        self.burst.is_none() && self.r > 0.01
    }
    /// Is this spot in it? In stage units as they are seen (see `Cam::stage`).
    fn hit(&self, at: Vec2) -> bool {
        let q = Cam::new(0.0, 0.0, 1.0, TILT).at(self.at);
        self.lives() && at.distance(vec2(q.x, -q.y)) < self.r + 0.04
    }
}

#[derive(Default)]
pub struct Bubbles {
    /// It has swallowed some of the soap.
    hiccups: bool,
    take: Take,
    set: Set,
    /// Seconds of the film. People may send it back.
    t: f32,
    row: Vec<Soap>,
    big: Option<Soap>,
    /// The guest has burst on its head; it has lost its way before that.
    wet: bool,
    stray: bool,
    /// How often people have burst the big one, whether they have burst a little one, whether that has been thanked for.
    tries: u8,
    teased: bool,
    thanked: bool,
    /// Where the pointer was, and where somebody pressed: a finger that has gone away again does not burst anything.
    finger: Option<Vec2>,
    pressed: Option<Vec2>,
    /// Seconds for which it still looks at them.
    glance: f32,
    /// Where the middle of the wand's ring is, and where the beak points.
    ring: Vec3,
    ahead: Vec3,
    /// The big one trembles: how much, and since when.
    shiver: f32,
    /// Where it was when gravity came back.
    fell: Vec2,
    eyes: Vec2,
    head: Vec2,
    /// After a jump in time: from this pose, since so many seconds.
    from: Option<(Pose, f32)>,
    last: Option<Pose>,
    wand: bool,
    things: Things,
}

/// The one of the row that sits down on its curl.
const GUEST: usize = 2;

impl Bubbles {
    pub fn new(hiccups: bool) -> Self {
        Bubbles { hiccups, ..Bubbles::default() }
    }
    /// The film goes on at another place.
    fn jump(&mut self, to: f32) {
        self.t = to - 1e-3;
        self.from = self.last.map(|p| (p, 0.0));
    }
    /// The wand is before its beak (1), or low, out to the side (0).
    fn up(&self) -> f32 {
        if self.t > SPLASH { 0.0 } else { k!(self.t; 0.52 1, 0.72 0, 1.05 0, 1.6 1, 3.4 1, 3.9 0, 6.3 0, 6.95 1, 9.5 1, 10.0 0, 17.88 0, 18.08 1) }
    }
    /// The height of its middle when it sits on the neck; above the feet of the duck at rest.
    fn seat() -> f32 {
        look::NECK.y + (BIG * BIG - wide(look::NECK.y).powi(2)).max(0.0).sqrt()
    }
    /// The big one by itself, in the air and on the head.
    fn fly(&self, p: &Pose, s: f32) -> Vec3 {
        let top = Rig::place(p, vec3(0.0, Self::seat(), 0.0));
        let crown = Rig::place(&Pose::default(), look::NODES[Node::Tuft as usize].0).y + 0.05;
        let (over, t) = (vec3(0.0, crown + BIG + 0.02, 0.05), self.t);
        let from = self.ring + self.ahead * BIG * 0.97;
        let air = way(t, &[
            (LOOSE, from),
            (LOOSE + 0.5, from + vec3(0.16 * s, 0.22, 0.05)),
            (LOOSE + 1.15, vec3(0.72 * s, over.y - 0.18, 0.2)),
            (ABOVE, over),
            (ABOVE + 0.2, over - Vec3::Y * 0.06),
        ]);
        air.lerp(top, smooth(ABOVE + 0.05, ON, t))
    }
    /// On the moon: how high, how far to the side, how far in this step.
    fn hop(t: f32) -> (f32, f32, f32) {
        let u = (t.min(POP) - MOON) / HOP;
        if u < 0.0 {
            return (0.0, 0.0, 0.0);
        }
        let v = u.fract();
        // After that it falls, see below.
        if t > POP { (0.0, 0.0, v) } else { (0.33 * 4.0 * v * (1.0 - v), 0.13 * bump(u * 0.5), v) }
    }
    /// Somebody touches them.
    fn fingers(&mut self, c: &mut Ctx) {
        if !c.touches.is_empty() {
            self.pressed = c.hand.pointer;
        }
        let was = std::mem::replace(&mut self.finger, c.hand.pointer);
        let Some(p) = self.finger else { return };
        let (moves, taps) = (was.is_some_and(|w| w != p), !c.touches.is_empty());
        if !taps && self.pressed == Some(p) {
            return;
        }
        let at = Cam::new(c.spot.x, c.spot.y, c.unit, TILT).stage(p);
        let mut struck = None;
        for b in self.row.iter_mut().filter(|b| b.hit(at)) {
            b.burst = Some(0.0);
            struck = Some(b.full);
            self.teased = true;
        }
        if let Some(b) = self.big.as_mut().filter(|b| b.hit(at)) {
            b.burst = Some(0.0);
            struck = Some(b.r);
            let on = self.t > ABOVE + 0.4;
            self.fell = self.last.map_or(Vec2::ZERO, |p| p.at);
            self.tries += !on as u8;
            self.jump(if on { POP } else { SPLASH });
        }
        let Some(r) = struck.filter(|_| moves || taps) else { return };
        self.glance = 1.0;
        c.cues.push(Cue::new(Pop, 1.25 - 0.45 * (r / BIG).min(1.0), 0.50));
        if !std::mem::replace(&mut self.thanked, true) {
            c.mood.care(Care::Pinch, c.now);
        }
    }
    /// Every one brings a bubble with it. Where does that come from?
    fn hiccup(&mut self, c: &mut Ctx, before: f32, s: f32) {
        let t = self.t;
        let p = &mut *c.pose;
        (p.curious, p.life) = (0.0, smooth(HICS[0] - 0.1, HICS[0] - 0.5, t).max(smooth(LAST - 0.5, LAST, t)));
        p.face.smile = 0.5;
        let tight = smooth(TIGHT, TIGHT + 0.25, t) * smooth(HICS[2] + 0.02, HICS[2], t);
        for (i, a) in HICS.into_iter().enumerate() {
            let (v, last) = (t - a, i == 2);
            let up = k!(v; -0.12 0, -0.02 -0.5, 0.05 1, 0.22 0.2, 0.36 0);
            let hard = if last { 1.5 } else { 1.0 };
            p.at.y += 0.07 * hard * bump(part(-0.01, 0.22, v));
            p.squash += 0.055 * hard * up;
            p.head.x += 0.16 * hard * up.max(0.0);
            p.beak += 0.42 * hold(v, 0.24, 0.03, 0.14);
            p.wing.iter_mut().for_each(|w| w.raise += 0.26 * hard * up.max(0.0));
            let wide = hold(v, 0.85, 0.05, 0.25);
            mien::SURPRISED.shut().under(p, wide);
            if t >= a && before < a {
                c.soft.bounce(0.8 * hard);
                let one = |(i, (r, aside)): (usize, &(f32, f32))| Soap {
                    at: self.ring,
                    v: Vec3::ZERO,
                    from: self.ring,
                    r: 0.0,
                    full: *r,
                    age: -0.07 * i as f32,
                    life: 1.9,
                    own: 1.7 * i as f32 + a,
                    aside: aside * s,
                    burst: None,
                };
                // At last they fly to all sides.
                let all: &[(f32, f32)] = if last { &[(0.09, 1.5), (0.14, -1.2), (0.065, 0.5), (0.12, 2.6), (0.08, -2.7)] } else { &[(0.115, 0.0)] };
                self.row = all.iter().enumerate().map(one).collect();
                self.stray = true;
            }
        }
        // It puffs up, and trembles, and looks from one side to the other.
        let p = &mut *c.pose;
        p.cheek = p.cheek.map(|x| x + 0.75 * tight * part(TIGHT, HICS[2], t).sqrt());
        p.lean.z += 0.010 * osc(t, 11.0) * tight * part(TIGHT, HICS[2], t);
        p.crane.y -= 0.03 * tight;
        p.face.blush += 0.6 * tight;
        for e in &mut p.face.eye {
            e.lower -= 0.35 * tight;
        }
        // Where to? After it.
        let sees = self.row.iter().filter(|b| b.lives()).map(|b| b.at).next_back().filter(|_| tight == 0.0);
        let to = sees.map_or(vec2(0.8 * s * tight * osc(t - TIGHT, 1.1), 0.0), |q| vec2((q.x / 0.95).clamp(-1.0, 1.0), ((q.y - look::EYE[1]) / 0.8).clamp(-1.0, 1.0)));
        glide(&mut self.eyes.x, to.x, 0.05, c.dt);
        glide(&mut self.eyes.y, to.y, 0.05, c.dt);
        p.face.look = [self.eyes.x, self.eyes.y];
        p.head += vec3(0.16 * self.eyes.y, 0.24 * self.eyes.x, 0.0);
        // Pardon me.
        let shy = hold(t - HICS[2] - 0.95, LAST - HICS[2] - 0.95, 0.2, 0.25);
        grin(p, shy);
        p.face.smile += 0.5 * shy;
        p.face.blush += 0.7 * shy;
        p.head += vec3(-0.06, 0.0, 0.14 * s) * shy;
    }
    /// All bubbles grow, drift and burst.
    fn drift(&mut self, c: &mut Ctx, dt: f32, s: f32) {
        let (t, ring, ahead) = (self.t, self.ring, self.ahead);
        let tuft = Rig::place(c.pose, look::NODES[Node::Tuft as usize].0 + Vec3::Y * 0.04);
        for (i, b) in self.row.iter_mut().enumerate() {
            b.age += dt;
            if let Some(u) = &mut b.burst {
                *u += dt;
                continue;
            }
            if b.age < 0.0 {
                continue;
            }
            b.r = b.full * part(0.0, BIRTH, b.age).cbrt();
            if b.age < BIRTH {
                (b.at, b.v) = (ring + ahead * b.r, ahead * (1.9 + 0.5 * (b.own * 3.0).sin()) + Vec3::X * b.aside);
                b.from = b.at;
                continue;
            }
            if i == GUEST && !self.stray {
                let (seat, was) = (tuft + Vec3::Y * b.r, b.at);
                if t < LANDS {
                    let start = t - (b.age - BIRTH);
                    b.at = way(t, &[
                        (start, b.from),
                        (start + 0.45, b.from + vec3(0.36 * s, 0.24, 0.2)),
                        (start + 1.1, vec3(0.98 * s, 1.86, 0.4)),
                        (LANDS - 0.5, vec3(0.44 * s, 2.50, 0.2)),
                        (LANDS, seat),
                        (LANDS + 0.4, seat),
                    ]);
                    b.v = (b.at - was) / dt.max(1e-3);
                } else {
                    b.at = seat;
                    if t > WET {
                        b.burst = Some(0.0);
                        self.wet = true;
                    }
                }
                continue;
            }
            // It soon only drifts, slowly up.
            let mut air = vec3(0.16 * s + 0.14 * (b.age * 2.3 + b.own).sin(), 0.18 + 0.03 * b.own + 0.06 * (b.age * 3.1 + b.own).sin(), 0.0);
            // At the edge of the picture there is a breeze.
            air.x -= 6.0 * (b.at.x.abs() + b.r - 1.40).max(0.0) * b.at.x.signum();
            b.v += (air - b.v) * (1.0 - (-2.4 * dt).exp());
            b.at += b.v * dt;
            if b.age > b.life {
                b.burst = Some(0.0);
            }
        }
        if let Some(b) = &mut self.big {
            b.age += dt;
            if let Some(u) = &mut b.burst {
                *u += dt;
            }
        }
    }
}

/// How wide head and neck are at this height (half of it), at rest.
fn wide(y: f32) -> f32 {
    let mut x = 1.2;
    for _ in 0..12 {
        x -= look::bare(vec3(x, y, 0.0)).max(0.0);
    }
    x
}

/// Where the skin of the big one meets the skin of the duck when its middle is so high: how high, and how wide there.
/// None: they do not meet.
fn collar(mid: f32) -> Option<(f32, f32)> {
    let low = mid - BIG;
    (0..40).map(|i| low + 0.03 * i as f32).find_map(|y| {
        let w = (BIG * BIG - (y - mid).powi(2)).max(0.0).sqrt();
        (w >= wide(y)).then_some((y, w))
    }).filter(|c| c.0 > low + 0.02)
}

impl Act for Bubbles {
    fn name(&self) -> &'static str {
        "bubbles"
    }
    fn room(&self) -> Room {
        let room = Room { left: 2.05, right: 2.05, up: 3.1, ..Room::default() };
        match self.big.as_ref().map(|b| b.burst) {
            // Its drops fly further still.
            Some(Some(u)) if u < toys::BURST => Room { left: 3.3, right: 3.3, up: 4.6, ..room },
            Some(None) if self.t < ON + 0.5 => Room { left: 2.9, right: 2.9, up: 4.2, ..room },
            _ => room,
        }
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.row.iter().chain(&self.big).any(|b| b.hit(at))
    }
    fn pack(&mut self, dt: f32) -> bool {
        let mut some = false;
        for b in self.row.iter_mut().chain(&mut self.big) {
            let u = b.burst.map_or(0.0, |u| u + dt);
            b.burst = Some(u);
            some |= u < toys::BURST && b.r > 0.01;
        }
        self.things.pack(dt) || some
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // (The big one may float away over the edge of the screen, as bubbles do.)
        if !self.set.ready(c, &mut self.take, 1.6, 1.0) {
            return Flow::Stay;
        }
        let (_, _, s) = self.take.roll(c);
        let dt = c.dt * self.take.rate;
        self.fingers(c);
        self.glance = (self.glance - c.dt).max(0.0);
        // They have burst a little one: look at that, and now a big one!
        if self.teased && (ROW + 1.8..MORE - 0.4).contains(&self.t) && !self.wet {
            self.teased = false;
            self.stray = true;
            self.jump(MORE - 0.4);
        }
        // The big one is gone. Once more! But not a third time.
        if self.t > SPLASH + 1.2 {
            self.big = None;
            self.jump(if self.tries < 2 { MORE } else { FUN });
        }
        let before = self.t;
        self.t += dt;
        let t = self.t;
        let at = |x: f32| t >= x && before < x;
        let q = (s < 0.0) as usize;
        let splash = t >= SPLASH;

        if at(ROW) {
            let sizes = [0.070, 0.045, 0.115, 0.060, 0.095, 0.050, 0.075];
            let one = |(i, r): (usize, &f32)| Soap {
                at: self.ring,
                v: Vec3::ZERO,
                from: self.ring,
                r: 0.0,
                full: r * c.rng.range(0.9, 1.1),
                age: -0.2 * i as f32,
                life: c.rng.range(1.9, 3.0),
                own: c.rng.range(0.0, 6.0),
                aside: 0.0,
                burst: None,
            };
            self.row = sizes.iter().enumerate().map(one).collect();
        }

        let p = &mut *c.pose;
        self.wand = fetch(p, if t < AWAY || splash { t } else { AWAY + FETCH - t }, s);
        let has = smooth(0.40, 0.55, t) * if splash { 1.0 } else { smooth(END - 0.40, END - 0.55, t) };
        let up = self.up();
        let w = &mut p.wing[q];
        w.raise += (0.55 - 1.35 * up) * has;
        w.swing += (0.45 + 0.70 * up) * has;

        // It turns to the side with it.
        let row = smooth(1.15, 1.55, t) * smooth(ROW + 1.75, ROW + 1.45, t);
        let big = smooth(MORE + 0.35, BLOW - 0.1, t) * smooth(LOOSE + 0.45, LOOSE + 0.1, t);
        let aim = row + big;
        p.yaw += 0.18 * s * aim;
        p.head += vec3(0.03 * row + 0.16 * big, 0.38 * s * aim, 0.0);
        p.crane.z += 0.03 * aim;
        p.curious = smooth(0.4, 0.0, t).max(smooth(END - 0.4, END, t));

        // A row of little ones, with full cheeks.
        let blow = hold(t - ROW + 0.06, 1.60, 0.08, 0.2);
        let air = smooth(1.45, 1.80, t) * smooth(ROW + 1.6, ROW, t);
        p.breath += air;
        p.squash += 0.03 * air - 0.02 * blow;
        p.cheek = p.cheek.map(|x| x + 0.55 * air);
        p.beak += 0.13 * blow;
        p.face.smile = 0.5 - 0.5 * blow;

        // The big one: all the air there is. It gets flat, and red.
        let deep = k!(t; 6.35 0, 6.9 1, 7.0 1, 9.3 0);
        let puff = hold(t - BLOW, LOOSE - BLOW, 0.12, 0.1);
        let left = part(LOOSE, BLOW, t);
        let gasp = k!(t; 9.3 0, 9.45 1, 9.75 0.2, 10.1 0);
        let will = hold(t - MORE, 0.85, 0.12, 0.3);
        p.breath += deep;
        p.squash += 0.07 * deep - 0.13 * puff * (1.0 - left) + 0.05 * gasp;
        p.lean.x += k!(t; 6.35 0, 6.85 0.10, 7.05 -0.02, 9.3 -0.05, 9.6 0);
        p.head.x += 0.10 * k!(t; 6.4 0, 6.85 1, 7.05 0);
        p.cheek = p.cheek.map(|x| x + 0.72 * smooth(0.0, 0.5, deep) * (0.45 + 0.55 * deep) + 0.05 * puff * osc(t, 3.0));
        p.beak += 0.15 * puff + 0.35 * gasp;
        p.face.smile -= 0.5 * puff;
        p.face.blush = 0.7 + 0.9 * puff * (1.0 - left) + 0.5 * hold(t - LOOSE, 1.6, 0.0, 1.0);
        p.lean.z += 0.009 * osc(t, 12.0) * puff * smooth(0.7, 0.3, left);
        let hard = puff * smooth(1.0, 0.25, left);
        for e in &mut p.face.eye {
            e.upper -= 0.38 * hard;
            e.lower -= 0.80 * hard;
            e.size += 0.07 * gasp;
        }
        (p.face.brow, p.face.worry) = (0.72 * puff, -0.8);
        mien::KEEN.under(p, will);
        for w in &mut p.wing {
            w.raise += 0.22 * deep * smooth(BLOW, MORE, t) + 0.10 * puff * (1.0 - left);
        }

        // Where it looks: after them.
        let mut to = Vec2::ZERO;
        let see = |q: Vec3| vec2((q.x / 0.95).clamp(-1.0, 1.0), ((q.y - look::EYE[1]) / 0.8).clamp(-1.0, 1.0));
        if (ROW + 1.7..LANDS).contains(&t) {
            let all: Vec<Vec3> = self.row.iter().filter(|b| b.lives()).map(|b| b.at).collect();
            let mid = all.iter().sum::<Vec3>() / all.len().max(1) as f32;
            let guest = self.row.get(GUEST).filter(|b| b.lives()).map_or(mid, |b| b.at);
            to = if all.is_empty() { Vec2::ZERO } else { see(mid.lerp(guest, smooth(ROW + 1.8, ROW + 2.3, t))) };
        } else if (LANDS..WET).contains(&t) && self.row.get(GUEST).is_some_and(|b| b.lives()) {
            to = vec2(0.05 * s, 1.0);
        } else if (LOOSE..ABOVE + 0.25).contains(&t) {
            to = self.big.as_ref().map_or(Vec2::ZERO, |b| see(b.at));
        }
        let free = 1.0 - smooth(0.0, 0.2, self.glance);
        glide(&mut self.eyes.x, to.x, 0.03, dt);
        glide(&mut self.eyes.y, to.y, 0.03, dt);
        glide(&mut self.head.x, to.x, 0.12, dt);
        glide(&mut self.head.y, to.y, 0.12, dt);
        p.face.look = [self.eyes.x * free, self.eyes.y * free];
        p.head += vec3(0.24 * self.head.y, 0.42 * self.head.x, -0.08 * self.head.x) * free;
        p.lean += vec3(0.05 * self.head.y, 0.0, -0.03 * self.head.x) * free;
        p.curious = p.curious.max(1.0 - free);
        let wow = hold(t - ROW - 1.75, LANDS - ROW - 1.9, 0.2, 0.3) + hold(t - LOOSE - 0.5, 1.0, 0.25, 0.3);
        p.beak += 0.13 * wow;
        mien::HAPPY.shut().under(p, wow);
        p.tail.x += wig(t, 4.5, ROW + 1.9, ROW + 2.7) * 0.7;

        // One sits on its head. It must not move... Brr!
        let still = hold(t - LANDS, WET - LANDS, 0.1, 0.02);
        p.life *= 1.0 - still;
        p.crane.y += 0.02 * still;
        mien::SURPRISED.strong(0.6).shut().under(p, still);
        if self.wet {
            let u = t - WET;
            let shut = u < 0.34;
            p.squash += k!(u; 0 0, 0.07 -0.09, 0.3 0.02, 0.5 0);
            p.crane.y -= 0.04 * hold(u, 0.4, 0.05, 0.25);
            let shake = wig(u, 7.0, 0.16, 0.62);
            p.head.y += 0.20 * shake;
            p.lean.z += 0.02 * shake;
            if shut {
                p.face.eye = [Eye::SQUEEZE; 2];
            }
            if at(WET + dt) {
                c.soft.kick(Node::Tuft, vec3(0.0, -2.2, 0.0));
                c.soft.bounce(-0.5);
                for x in [-0.16, 0.0, 0.16] {
                    c.fx.pop(Bit::Sweat, super::near(p, Node::Tuft, vec3(x, 0.0, 0.1)), c.rng);
                }
            }
        }
        let p = &mut *c.pose;

        // It comes down! It makes itself small, and waits for the splash. Nothing. One eye... It is in it!
        let fear = smooth(ABOVE - 0.05, ABOVE + 0.25, t) * smooth(LOOK + 0.8, LOOK + 0.4, t);
        p.squash -= 0.07 * fear;
        p.crane.y -= 0.05 * fear;
        p.head.x -= 0.10 * fear;
        for w in &mut p.wing {
            w.raise += 0.35 * fear;
        }
        p.lean.z += 0.010 * osc(t, 10.0) * fear * smooth(LOOK, ON, t);
        p.face.smile -= 0.7 * fear;
        let peek = smooth(LOOK, LOOK + 0.12, t);
        if (ABOVE + 0.1..LOOK + 0.55).contains(&t) {
            p.face.eye[1 - q] = Eye::SQUEEZE;
            if t < LOOK {
                p.face.eye[q] = Eye::SQUEEZE;
            }
        }
        let inside = smooth(LOOK + 0.4, LOOK + 0.8, t) * smooth(POP, POP - 0.05, t);
        if t > LOOK && t < POP {
            p.face.eye[q].upper = p.face.eye[q].upper.min(peek);
            // Up; to one side, to the other. It is all around!
            let round = k!(t; 12.95 0, 13.05 0.9, 13.35 0.9, 13.5 -0.9, 13.8 -0.9, 14.0 0);
            p.face.look = [round * s, (0.8 * peek * smooth(13.05, 12.95, t)).max(0.25 * inside + 0.4 * inside * osc(t, 0.35))];
            p.head.y += 0.20 * round * s * inside;
            mien::HAPPY.strong(0.8).under(p, inside);
            p.life *= smooth(LOOK + 1.0, LOOK + 1.3, t) * 0.5;
        }

        // How light everything is in here!
        let (high, aside, v) = Self::hop(t);
        let floats = smooth(MOON - 0.1, MOON + 0.4, t) * smooth(POP + 0.22, POP, t);
        p.at += vec2(aside * s, high);
        if (MOON..POP).contains(&t) {
            self.fell = p.at;
        }
        p.squash += 0.05 * bump(v) * floats + k!(t; 13.3 0, 13.5 -0.08, 13.7 0.04, 14.0 0);
        p.lean.z -= 0.07 * s * (PI * (t - MOON) / HOP).sin() * floats;
        p.head.z += 0.10 * s * (PI * (t - MOON - 0.2) / HOP).sin() * floats;
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise += (0.80 + 0.22 * osc(t + 0.5 * i as f32, 0.6)) * floats;
        }
        for (f, m) in p.foot.iter_mut().zip([1.0, -1.0]) {
            let stride = m * s * (PI * (t - MOON) / HOP).cos() * bump(v) * floats;
            f.at.z += 0.16 * stride;
            f.pitch += (0.30 * stride - 0.35 * bump(v)) * floats;
        }
        let laugh = hold(t - POP + 0.45, 0.45, 0.12, 0.02);
        grin(p, laugh);
        p.beak += 0.45 * laugh;
        p.head.x += 0.10 * laugh;
        p.squash += 0.02 * laugh * osc(t, 6.0);

        // Pop. Down it comes.
        let u = if splash { t - SPLASH } else { t - POP };
        if u > 0.0 && (splash || t < FUN) {
            let down = (self.fell.y / 6.5).sqrt();
            p.at = vec2(self.fell.x * smooth(0.6, 0.0, u), (self.fell.y - 6.5 * u * u).max(0.0));
            p.squash += k!(u - down; 0 0, 0.07 -0.15, 0.24 0.05, 0.42 -0.01, 0.6 0) * if splash { 0.5 } else { 1.0 };
            p.beak = 0.10 * hold(u, 0.9, 0.05, 0.3);
            if u < 0.38 {
                p.face.eye = [Eye::SQUEEZE; 2];
            }
            p.head.y += 0.18 * wig(u, 7.0, 0.10, 0.45);
            p.face.smile = mien::CALM.face.smile;
            mien::SURPRISED.strong(0.8).under(p, hold(u - 0.38, 0.75, 0.05, 0.2));
        }
        // That was good.
        let glad = hold(t - FUN, AWAY - FUN + 0.35, 0.12, 0.25) * !splash as u8 as f32;
        grin(p, glad);
        p.face.smile = p.face.smile.max(glad);
        p.beak += 0.16 * glad;
        p.squash += 0.022 * osc(t, 5.5) * hold(t - FUN, 0.75, 0.1, 0.2);

        // Hic.
        if t > END && !splash {
            self.hiccup(c, before, s);
        }
        let p = &mut *c.pose;

        // After a jump in time it glides over.
        if let Some((from, u)) = &mut self.from {
            *u += c.dt;
            *p = from.mix(p, smooth(0.0, 0.28, *u));
            if *u > 0.28 {
                self.from = None;
            }
        }
        self.last = Some(*p);
        let beak = look::NODES[Node::Beak as usize].0;
        self.ring = Rig::place(p, beak + vec3(0.0, LOWER - 0.03, 0.21));
        self.ahead = (self.ring - Rig::place(p, beak + vec3(0.0, LOWER - 0.03, 0.0))).normalize_or(Vec3::Z);
        self.drift(c, dt, s);

        c.score(before, t, SCORE);
        // Each little one sounds as it comes off the ring: the smaller, the higher.
        for (i, b) in self.row.iter().enumerate().filter(|(_, b)| b.lives()) {
            if at(ROW + BIRTH + 0.2 * i as f32) {
                c.sound(Plop, (0.1 / b.full).powf(0.7), 0.55);
            }
        }
        // The big one.
        if at(BLOW) {
            self.big = Some(Soap { at: self.ring, v: Vec3::ZERO, from: self.ring, r: 0.0, full: BIG, age: 0.0, life: 0.0, own: 0.0, aside: 0.0, burst: None });
        }
        if let Some(mut b) = self.big.take() {
            if b.burst.is_none() {
                if t < LOOSE {
                    // It grows as fast as breath comes, that is slower and slower.
                    b.r = BIG * (part(BLOW, LOOSE - 0.1, t) + 0.006 * osc(t, 3.0) * puff).max(0.0).cbrt();
                    b.at = self.ring + self.ahead * b.r * 0.97;
                } else {
                    b.r = BIG;
                    b.at = self.fly(c.pose, s);
                }
                if at(POP) {
                    b.burst = Some(0.0);
                }
            }
            self.big = Some(b);
        }
        self.shiver = 0.05 * (hold(t - LOOSE, 1.6, 0.02, 1.5) * osc(t - LOOSE, 2.6) + 1.2 * hold(t - ON + 0.12, 1.3, 0.05, 1.2) * osc(t - ON + 0.12, 2.9)) + 0.012 * osc(t, 1.1);

        if at(LOOSE) {
            c.soft.bounce(1.0);
        }
        if at(POP) || at(SPLASH) {
            c.soft.bounce(-0.8);
            // Not down its face: there they would be tears.
            let head = if splash { self.big.as_ref().map_or(Vec2::ZERO, |b| b.at.truncate()) } else { super::near(c.pose, Node::Head, Vec3::ZERO) };
            for (x, y) in [(-0.92, 0.1), (-0.80, 0.5), (0.80, 0.5), (0.92, 0.1)] {
                if !splash || x * s > 0.0 {
                    c.fx.pop(Bit::Drop, head + vec2(x, y) * BIG, c.rng);
                }
            }
            for x in [-0.3, 0.3] {
                c.fx.pop(Bit::Sweat, head + vec2(x, 0.85) * BIG, c.rng);
            }
        }
        if t > if self.hiccups { LAST } else { END } && !splash { Flow::Done } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if !self.wand {
            return;
        }
        let s = self.take.side;
        let hand: Vec3 = rig.hook(if s > 0.0 { Hook::WingL } else { Hook::WingR }).translation.into();
        let beak = rig.hook(Hook::Beak);
        // Before the beak; or low, out to the side.
        let up = self.up();
        let (raise, yaw) = self.last.map_or((0.0, 0.0), |p| (p.wing[(s < 0.0) as usize].raise, p.yaw));
        let (tilt, turned) = (0.12 + 0.62 * raise, Quat::from_rotation_y(yaw));
        let low = hand + turned * vec3(0.52 * tilt.cos() * s, 0.52 * tilt.sin(), 0.18);
        let ring = low.lerp(beak.transform_point3(vec3(0.0, LOWER, 0.12)), up);
        let ahead = (turned * vec3(0.35 * s, 0.0, 1.0)).lerp(beak.matrix3 * Vec3::Z, up);
        let y = (ring - hand).normalize_or(Vec3::Y);
        let z = (ahead - y * ahead.dot(y)).normalize_or(Vec3::Z);
        let place = Affine3A::from_mat3_translation(Mat3::from_cols(y.cross(z), y, z), ring);
        toys::wand(rig, &self.things.put(0, place), cam);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        let mut paint = |b: &Soap, shiver: f32, neck: Option<(f32, f32)>| {
            let mid = cam.at(b.at);
            let u = cam.at(b.at + Vec3::X).x - mid.x;
            let half = vec2(1.0 + shiver, 1.0 - shiver) * b.r * u;
            toys::soap(c, mid, half, self.t + b.own, neck.map(|(y, w)| vec3((b.at.y - y) * u, w * u, 0.17 * w * u)));
        };
        for b in self.row.iter().filter(|b| b.lives()) {
            paint(b, 0.06 * (1.0 - part(BIRTH, 1.2, b.age)) * osc(b.age, 4.0), None);
        }
        if let Some(b) = self.big.as_ref().filter(|b| b.lives()) {
            // Its middle over the feet of the duck at rest tells where the head has got through its skin.
            let neck = if self.t > ABOVE { self.last.and_then(|p| {
                let seat = Self::seat();
                let up = b.at.y - Rig::place(&p, vec3(0.0, seat, 0.0)).y;
                collar(seat + up).map(|(y, w)| (b.at.y - (seat + up - y), w))
            }) } else { None };
            paint(b, self.shiver * smooth(0.0, 0.3, b.r), neck);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        for b in self.row.iter().chain(&self.big).filter(|b| b.r > 0.01) {
            if let Some(t) = b.burst {
                toys::burst(c, cam.at(b.at), b.r * cam.unit, cam.unit, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::rig::Part;
    use crate::util::Now;
    use std::rc::Rc;

    /// It has the wand in its wing as long as there is one: the wand comes and goes behind its back, and in between it always
    /// touches the wing, however it turns, and is never sunk in the belly.
    #[test]
    fn it_holds_the_wand_in_its_wing() {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 3, day: 12, weekday: 4 };
        let mut bad = vec![];
        for (side, wing) in [(1.0, Part::WingL), (-1.0, Part::WingR)] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Bubbles { take: Take { side, rate: 1.0 }, ..Bubbles::new(false) }), 0.0);
            // When there is a wand: how much of it is hidden, and how much there is.
            let mut hidden = vec![];
            for i in 1..=(30.0 * END) as i32 {
                let t = i as f32 / 30.0;
                p.tick(1.0 / 30.0, now.later(t as f64));
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let seen = p.rig.fronts(w, h, |mat, _, _| [(mat == Part::Skin as u8) as u8 as f32, (mat == wing as u8) as u8 as f32, 0.0]);
                p.rig.veil(&Rc::from([0u32; 0]));
                let wand: Vec<usize> = p.rig.fronts(w, h, |_, _, _| [1.0; 3]).iter().enumerate().filter(|(_, p)| p[0] > 128).map(|(i, _)| i).collect();
                if wand.is_empty() {
                    continue;
                }
                let sunk = wand.iter().filter(|i| seen[**i][0] > 128).count();
                hidden.push((sunk, wand.len()));
                // (Its back is turned to us until then, and again from there.)
                if !(0.65..17.95).contains(&t) {
                    continue;
                }
                let held = wand.iter().any(|i| (-2..=2).any(|y| (-2..=2).any(|x| seen.get((*i as i32 + y * w as i32 + x) as usize).is_some_and(|p| p[1] > 128))));
                // (On the moon the end of the stick gets behind its side.)
                if !held || sunk > 0 && t < MOON {
                    bad.push((side, t, held, sunk));
                }
            }
            for (sunk, all) in [hidden[0], hidden[hidden.len() - 1]] {
                assert_eq!(sunk, all, "the wand comes or goes in full view");
            }
        }
        assert!(bad.is_empty(), "{} pictures in which it does not hold the wand, such as {:?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
    }

    #[test]
    fn its_head_fits_in() {
        let seat = Bubbles::seat();
        let (y, w) = collar(seat).expect("it does not sit on anything");
        assert!((y - look::NECK.y).abs() < 0.05 && (w - wide(y)).abs() < 0.05, "{y} {w}");
        for i in 0..20 {
            let y = look::NECK.y + 0.1 + 0.05 * i as f32;
            let skin = (BIG * BIG - (y - seat).powi(2)).max(0.0).sqrt();
            assert!(look::bare(vec3(skin, y, 0.0)) > 0.0, "its cheek is out at {y}");
        }
        assert!(look::NODES[Node::Tuft as usize].0.y + 0.1 < seat + BIG, "the curl is out");
        // High above it they do not meet.
        assert!(collar(seat + 2.0).is_none());
    }
}
