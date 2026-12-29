//! The evening: the bed falls down, the lamp goes on, cap, yawn, one try that fails and one that does not, the quilt, a
//! last word, and its eyes fall shut. 17 seconds; 4 if somebody taps on it.
use super::super::gesture::pose;
use super::super::keys::{k, osc};
use super::super::walk::{Gait, HAPPY, RUN};
use super::*;
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::light::Ball;
use crate::lines::Say;
use crate::props::bed::slow::Slow;
use crate::pose::{Foot, Wing};
use crate::soft::Node;
use crate::synth::{mouth, Sound};
use crate::util::{back_out, bump, lerp, part};
use glam::{vec3, Quat};
use std::f32::consts::{PI, TAU};

/// How it walks to its bed: gladly.
const EAGER: Gait = Gait { hz: 3.4, step: 0.38, ..HAPPY };
/// The further away that is (duck units), the more it hurries.
fn eager(way: f32) -> Gait {
    let more = 1.0 + 0.16 * smooth(1.0, 3.0, way);
    Gait { hz: EAGER.hz * more, step: EAGER.step * more, ..EAGER }
}
/// About so many duck units a second that makes.
const PACE: f32 = 1.0;
/// Turned to the bed, its back half to us.
const TO_BED: f32 = 2.09;
/// The bed falls from so high: it comes out of nothing up there so long after it was let go, hits the ground after so long, hops a
/// little, and after so long it stands.
const HIGH: f32 = 1.35;
pub(super) const COMES: f32 = 0.16;
const LANDS: f32 = 0.46;
pub(super) const STANDS: f32 = 1.12;
/// On a narrow screen the duck stands right before it: there the bed comes down behind its back, from so far behind, and is at
/// its place only when it is down. Straight from above one of its posts would go through between us and the duck's face.
const BEHIND: f32 = 1.3;
/// Where its belly gets stuck (bed axes), and how high its feet hang then.
const EDGE: Vec3 = Vec3::new(-1.38, 0.0, 0.42);
const HANGS: f32 = 0.30;
/// The jump: how long it crouches, how long it flies, how high.
const CROUCH: f32 = 0.25;
const FLY: f32 = 0.36;
const JUMP: f32 = 0.42;
/// How high the cap is tossed; how far it comes down over its eyes, and how much wider it has to be there.
const FLIES: f32 = 0.62;
const DEEP: f32 = 0.37;
const WIDER: f32 = 0.24;
/// The middle of the cap's brim, from the top of the head.
const BRIM: Vec3 = Vec3::new(0.0, -0.34, -0.03);

/// How far it comes up from its back to sit in bed; and so much nearer to the pillow it sits than it lies: there is room
/// for the quilt before its belly.
const LEANS: f32 = 0.86;
const BACK: f32 = 0.18;
/// Its wings then rest beside it on the mattress; when it bends forward it rows with them (straight ahead they would hide beside
/// the belly). The near one shows us its broad side: seen from its edge it would be no wing, but a thin bun.
const REST: [Wing; 2] = [Wing { raise: 0.40, swing: 1.2, twist: 0.0 }, Wing { raise: 0.40, swing: 0.25, twist: -0.7 }];
const ROWS: [Wing; 2] = [Wing { raise: 1.60, swing: 0.25, twist: 0.0 }, Wing { raise: 1.60, swing: -0.3, twist: -1.0 }];
/// Its feet are stretched out, where the quilt lies over them; or drawn up into the feathers of its belly.
const OUT: Foot = Foot { at: Vec3::new(0.0, 0.056, 0.118), pitch: 0.25, yaw: 0.12 };
const IN: Foot = Foot { at: Vec3::new(-0.04, 0.26, -0.98), pitch: 0.0, yaw: 0.0 };

/// So far on their way into its feathers.
pub(super) fn draws_in(p: &mut Pose, k: f32) {
    for f in &mut p.foot { *f = Foot { at: f.at.lerp(IN.at, k), pitch: lerp(f.pitch, IN.pitch, k), yaw: lerp(f.yaw, IN.yaw, k) } }
}
/// On its way from its back (0) to sitting (1), its head and all else still as it lies.
fn risen(up: f32) -> Pose {
    let mut p = bed::lying();
    p.pitch -= LEANS * up;
    p.hips += (Vec3::new(0.0, -0.06, 0.02) + Vec3::new(0.0, p.pitch.sin(), -p.pitch.cos()) * BACK) * up;
    for f in &mut p.foot { (f.at, f.pitch, f.yaw) = (f.at.lerp(OUT.at, up), OUT.pitch * up, OUT.yaw) }
    p
}
/// Sits in bed, leaning on the pillow. Looks at us.
pub(super) fn sitting() -> Pose {
    let mut p = risen(1.0);
    p.head = Vec3::new(-0.42, p.head.y * 0.8, 0.0);
    p.crane = Vec3::new(0.0, 0.02, 0.10);
    p.wing = REST;
    p.face = Face { smile: 0.6, blush: 1.0, ..Face::default() };
    p
}
/// Sits there pressed flat like this. Its shoulders come down with that, and the mattress does not: its near wing gives way, up
/// and a little forward. (Further, and we would see it from its edge.)
pub(super) fn flat(p: &mut Pose, squash: f32) {
    let k = (1.0 - squash).max(0.0);
    p.squash = squash;
    p.wing[1].raise += 7.0 * k;
    p.wing[1].swing += 1.5 * k;
}

/// How the pieces of the bed stand `t` seconds after it was let go: each with its own weight; the soft things come last and
/// hop highest. The rug is blown out from under it as it lands, and not before: the bed's shade is printed on it. `behind`:
/// from so far behind its place it comes.
pub(super) fn falling(t: f32, behind: f32) -> [Affine3A; stage::PIECES.len()] {
    use stage::Piece::*;
    // It comes forward in one piece, and late.
    let left = 1.0 - part(COMES, LANDS, t).powi(2);
    let back = bed::place().inverse().transform_vector3(Vec3::NEG_Z * behind * left.cbrt());
    stage::PIECES.map(|piece| {
        let (late, hop, long, wobble) = match piece {
            Rug => {
                // It hardly swings out: the rug may lie right at the edge of the screen.
                let k = back_out(part(LANDS, LANDS + 0.20, t)).clamp(0.001, 1.03);
                return Affine3A::from_scale(vec3(k, 1.0, k));
            }
            Frame => (0.0, 0.10, 0.22, 0.0),
            Mattress => (0.01, 0.13, 0.25, 0.0),
            Pillow => (0.03, 0.26, 0.34, 0.10),
            Quilt => (0.02, 0.18, 0.30, 0.0),
            Lamp => (0.05, 0.13, 0.24, 0.13),
        };
        let u = t - COMES;
        let fall = LANDS - COMES + late;
        // It comes out of nothing up there.
        let grow = back_out(part(0.0, 0.18, u)).max(0.001);
        let k = part(0.0, fall, u);
        let after = u - fall;
        let mut y = HIGH * (1.0 - k * k);
        let mut flat = 1.0;
        if after > 0.0 {
            // Pressed flat, up again, a second, smaller hop, and it stands.
            y = hop * bump(part(0.07, 0.07 + long, after)).max(0.0) + hop * 0.22 * bump(part(0.09 + long, 0.09 + long * 1.55, after));
            flat = 1.0 - 0.13 * (-after * 7.0).exp() * (after * TAU * 3.4).cos();
        }
        let lean = if after > 0.0 { wobble * (-after * 3.2).exp() * (after * TAU * 2.1).sin() } else { 0.0 };
        let foot = if piece == Lamp { bed::bits::stand() } else { Vec3::ZERO };
        // Higher and lower, but never wider than it is: it may stand right at the edge of the screen.
        let wide = (grow / flat.sqrt()).min(1.0);
        Affine3A::from_translation(foot + Vec3::Y * y + back)
            * Affine3A::from_rotation_z(lean)
            * Affine3A::from_scale(vec3(wide, flat * grow, wide))
            * Affine3A::from_translation(-foot)
    })
}

/// Slippers fall down beside the bed, one after the other, `t` seconds after it has jumped in.
fn slippers(t: f32) -> Option<[Affine3A; 2]> {
    (t > 0.0).then(|| [0, 1].map(|i| {
        let u = t - 0.13 * i as f32;
        let k = part(0.0, 0.30, u);
        let after = u - 0.30;
        let y = if after < 0.0 { 1.1 * (1.0 - k * k) } else { 0.09 * bump(part(0.0, 0.18, after)) };
        let foot = [vec3(-1.36, 0.03, 0.36), vec3(-1.30, 0.03, 0.70)][i];
        let tip = (1.0 - k) * [1.6, -1.9][i];
        Affine3A::from_translation(foot + Vec3::Y * y) * Affine3A::from_rotation_z(tip) * Affine3A::from_scale(Vec3::splat(smooth(-0.02, 0.10, u).max(0.001))) * Affine3A::from_translation(-foot)
    }))
}

/// The bed while it is on its way there: the light around it, what is still being made of it, how many steps that takes from now
/// on, and how many of the things that come after it are there already (see `Kit::slowly` and `Kit::more`).
pub(super) struct Making {
    day: Option<Rc<[Ball; 3]>>,
    pub(super) work: Option<Slow<Kit>>,
    steps: usize,
    more: usize,
}

impl Sleep {
    /// A bed takes much longer to make than a picture may last. So while it walks to its place a little of that is done in every
    /// picture, and all of it before anything of the bed can be seen; where there is no way to walk, that is only a moment, and more
    /// has to be done at a time. False: there is nothing left to do, or it cannot wait any longer.
    pub(super) fn makes(&self, rig: &mut Rig) -> bool {
        // Seconds until it is seen.
        let left = match self.beat {
            Beat::Come if self.ready => (self.stage.off + self.stand).length() / PACE + COMES,
            Beat::Fall if self.packing.is_none() => COMES - self.t,
            _ => return false,
        };
        let mut making = self.making.borrow_mut();
        if self.beat == Beat::Fall && (left <= 0.0 || making.as_ref().is_none_or(|m| m.steps == 0)) { return false }
        // The light takes as long as so many steps.
        const DAY: usize = 3;
        let m = making.get_or_insert_with(|| Making { day: None, work: Some(Kit::slowly(rig, self.light.ends, self.light.k)), steps: bed::STEPS + DAY + bed::MORE, more: 0 });
        // (From the moment on in which it is let go everything is seen in its light.)
        if self.beat == Beat::Fall { rig.relight(m.day.get_or_insert_with(bed::daylight), &[]) }
        let mut due = (m.steps as f32 * (self.dt / left).min(1.0)).ceil() as usize;
        while due > 0 {
            let done = if let Some(work) = &mut m.work {
                if let Some(k) = work.go() { (*self.kit.borrow_mut(), m.work) = (Some(k), None) }
                Some(1)
            } else if let Some(day) = &m.day {
                m.more += 1;
                self.kit.borrow().as_ref().and_then(|k| k.more(rig, self.full, day, self.dusk, -self.stand, m.more - 1))
            } else {
                m.day = Some(bed::daylight());
                Some(DAY)
            };
            // (Never 0 before the last one: there may be a few more than was thought.)
            m.steps = done.map_or(0, |n| m.steps.saturating_sub(n).max(1));
            due = done.map_or(0, |n| due.saturating_sub(n));
        }
        true
    }
    /// Stands on the floor, turned that way (see `Legs::turned`); its feet stay where they are, or take small steps to turn.
    /// What it does besides goes on top: `act` begins from an upright duck.
    pub(super) fn stands(&mut self, c: &mut Ctx, turned: f32, act: impl FnOnce(&mut Pose)) {
        self.legs.turned = turned;
        let before = *c.walk;
        self.legs.go(c, None, HAPPY);
        self.stage.off -= *c.walk - before;
        let legs = *c.pose;
        let p = &mut *c.pose;
        *p = Pose { curious: 0.3, ..Pose::default() };
        act(p);
        p.yaw += legs.yaw;
        for (a, b) in p.foot.iter_mut().zip(&legs.foot) {
            a.at += b.at;
            a.pitch += b.pitch;
            a.yaw += b.yaw;
        }
        p.hips += legs.hips;
        p.lean += legs.lean;
        p.head += legs.head;
        p.crane += legs.crane;
        p.tail += legs.tail;
        p.at += legs.at;
        for (a, b) in p.wing.iter_mut().zip(&legs.wing) { a.raise += b.raise * 0.5 }
    }
    /// Walks to a place that is seen so far from the bed's middle. True: it is there.
    fn walks(&mut self, c: &mut Ctx, to: Vec2, turned: f32) -> bool {
        let to = c.spot + (self.stage.off + to) * c.unit;
        self.legs.turned = turned;
        let before = *c.walk;
        let gait = if self.quick { RUN } else { eager(if self.beat == Beat::Come { self.way } else { 0.0 }) };
        let s = self.legs.go(c, Some(to), gait);
        self.stage.off -= *c.walk - before;
        s.left < 0.02 && s.there > 0.04 || self.t > 14.0
    }

    pub(super) fn come(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let there = self.walks(c, self.stand, 0.5);
        // (In the picture of this step it is let go already.)
        if there { (self.fell, self.stage.loose) = (Some(0.0), Some(falling(0.0, self.behind()))) }
        there.then_some((Beat::Fall, 0.15))
    }
    /// From how far behind its place the bed comes down.
    pub(super) fn behind(&self) -> f32 {
        if self.stand == STAND { 0.0 } else { BEHIND }
    }

    /// It looks up, and there it comes.
    pub(super) fn fall(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        // What is still to be made of it is made in the first moments (see `makes`): nothing falls yet, but its eyes go up already.
        let up = k!(t; 0 0, 0.14 1, 0.24 1, 0.50 -0.5, 0.95 0.1);
        let hop = bump(part(LANDS, LANDS + 0.24, t));
        self.stands(c, 0.5, |p| {
            p.head = vec3(0.26 * up, 0.12, -0.06 * up);
            p.face.look = [0.55, 0.8 * up];
            p.squash = k!(t; 0.2 1, 0.42 0.93, 0.50 1.08, 0.70 1.0, 0.76 0.90, 0.90 1.03, 1.05 1);
            p.at.y = 0.15 * hop;
            super::super::keys::wings(p, 0.12 * up.max(0.0) + 1.1 * hop, -0.2 * hop);
            p.beak = 0.45 * hop + 0.12 * up.max(0.0);
            for e in &mut p.face.eye { e.size = 1.0 + 0.10 * hop }
            p.face.smile = 0.3 + 0.5 * smooth(0.8, 1.0, t);
        });
        if self.at(LANDS) {
            // The two small hops are in it.
            c.sound(Sound::Bed, 1.0, 1.0);
            for p in [vec3(-1.1, 0.0, 0.9), vec3(0.9, 0.0, 1.2), vec3(1.2, 0.0, -0.6), vec3(-1.0, 0.0, -1.2), vec3(-0.2, 0.0, 1.5)] {
                let q = stage::seen_at(p) + self.stage.off;
                c.fx.pop(Bit::Puff, Vec2::new(q.x, 0.06 - q.y), c.rng);
            }
        }
        let (click, over) = if self.quick { (0.50, 0.66) } else { (0.86, 1.05) };
        if t > click && self.lamp.is_none() && self.dark(c) { self.light(c) }
        (t > over).then_some((if self.quick { Beat::Hop } else { Beat::Cap }, 0.15))
    }
    /// The lamp clicks on.
    fn light(&mut self, c: &mut Ctx) {
        // The lamp burns at once; it is the daylight that goes.
        (self.lamp, self.fade) = (Some(1.0), 0.6);
        c.sound(Sound::Switch, 1.0, 0.7);
    }

    /// The cap from behind its back, tossed up, and down onto its head: too far, it cannot see any more. Up with it.
    pub(super) fn cap(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        const TOSS: f32 = 0.44;
        const ON: f32 = 0.78;
        const PUSH: f32 = 1.06;
        let t = self.t;
        let back = k!(t; 0 0, 0.15 1, 0.28 1, 0.42 0);
        let sees = k!(t; 0.40 0, 0.52 1, 0.68 1, 0.78 0.2, 0.84 0);
        let blind = smooth(ON, ON + 0.05, t) * smooth(PUSH + 0.18, PUSH + 0.08, t);
        self.stands(c, 0.0, |p| {
            // Its wings are widest to be seen a little above level; higher up they hide beside the head.
            p.wing[0] = Wing { raise: 0.45 * back + k!(t; 0.28 0, 0.38 0.5, 0.48 1.95, 0.64 1.5, 0.78 1.2, 0.86 0.7, 1.00 0.6, 1.08 1.7, 1.22 2.25, 1.32 1.9, 1.50 0), swing: -1.5 * back, twist: 0.0 };
            p.wing[1] = Wing { raise: k!(t; 0.10 0, 0.18 0.25, 0.40 0.2, 0.54 0.7, 0.78 0.9, 0.86 0.6, 1.03 0.55, 1.11 1.7, 1.25 2.25, 1.35 1.85, 1.50 0), swing: 0.0, twist: 0.0 };
            p.lean = vec3(0.0, -0.22 * back, 0.07 * back);
            p.head = vec3(-0.10 * back + 0.17 * sees - 0.05 * blind + 0.08 * k!(t; 1.08 0, 1.22 1, 1.42 0), 0.30 * back + 0.30 * blind * osc(t - ON, 2.8), 0.10 * back);
            p.face.look = [0.7 * back, -0.3 * back + 0.9 * sees];
            p.squash = k!(t; 0.30 1, 0.38 0.94, 0.50 1.05, 0.62 1.0, 0.77 1.02, 0.84 0.87, 0.95 1.04, 1.05 0.97, 1.22 1.05, 1.36 0.98, 1.48 1);
            p.beak = 0.14 * sees + 0.16 * blind;
            for e in &mut p.face.eye { e.size = 1.0 + 0.08 * k!(t; 1.14 0, 1.22 1, 1.5 0) }
            p.face.smile = 0.3 + 0.55 * smooth(1.22, 1.40, t);
            p.curious = 0.0;
        });
        if self.at(0.24) { c.sound(Sound::Rustle, 1.1, 0.35) }
        if self.at(TOSS) { c.sound(Sound::Flap, 1.3, 0.3) }
        if self.at(ON) {
            c.sound(Sound::Puff, 0.8, 0.45);
            c.soft.kick(Node::Head, vec3(0.0, -1.6, 0.0));
            c.soft.kick(Node::Tuft, vec3(0.0, -3.0, 0.0));
        }
        if self.at(PUSH) { c.sound(Sound::Rustle, 1.35, 0.4) }
        let p = &*c.pose;
        self.stage.cap = if t < 0.20 {
            Cap::None
        } else if t < ON {
            let hand = Rig::tip(p, 0) + vec3(0.02, 0.06, 0.04);
            if t <= TOSS { self.toss = hand }
            // Through the air as everything that is thrown.
            let k = part(TOSS, ON, t);
            let on = Rig::place(p, self.crown + BRIM) - Vec3::Y * 0.16;
            let at = if k > 0.0 { self.toss.lerp(on, k) + Vec3::Y * (FLIES * 4.0 * k * (1.0 - k)) } else { hand };
            let turn = Quat::from_rotation_z(lerp(-2.0, 0.0, smooth(0.0, 0.85, k)) + 0.5 * k!(t; 0.20 -1, 0.40 0));
            // (The head goes into it: it is already as wide then as it will be when it sits there.)
            Cap::Near(cap_at(at, turn, lerp(0.30, 1.0, smooth(0.20, 0.42, t)) * (1.0 + 0.86 * WIDER * smooth(0.80, 1.0, k))))
        } else {
            // It slides down until it rests on the beak: any deeper at once, that would come through the wool, for its head is
            // squashed then. On its own way up it goes a little too far.
            deep(k!(t; 0.78 0.86, 0.88 0.92, 1.00 1, 1.06 1, 1.20 -0.10, 1.32 0.03, 1.42 0))
        };
        (t > 1.50).then_some((Beat::Yawn, 0.12))
    }

    pub(super) fn yawn(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        self.stands(c, 0.0, |p| {
            pose("yawn", p, t, 1.0);
            p.curious = 0.0;
        });
        if self.at(0.05) { c.sound(Sound::Yawn, 1.0, 0.9) }
        if self.at(1.0) { self.tear = Some(0.0) }
        (t > 1.80).then_some((Beat::Go, 0.10))
    }

    pub(super) fn go(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        self.walks(c, stage::seen_at(BESIDE), 1.0).then_some((Beat::Climb, 0.16))
    }

    /// The first try: its belly gets stuck on the edge.
    pub(super) fn climb(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        const DOWN: f32 = 1.36;
        let t = self.t;
        let hang = k!(t; 0.32 0, 0.50 1, 1.14 0.92, 1.36 0);
        let kick = smooth(0.50, 0.60, t) * smooth(1.18, 1.06, t);
        let on = k!(t; 0.30 0, 0.52 1, 1.10 1.0, 1.36 0.12);
        // It works itself up a little with every kick, and slides back.
        let creep = 0.05 * kick * osc(t, 4.4).max(0.0);
        self.go_to(c, BESIDE.lerp(EDGE, on + creep));
        let p = &mut *c.pose;
        *p = Pose { yaw: TO_BED, curious: 0.0, life: 0.2, ..Pose::default() };
        p.pivot = 0.42;
        p.at.y = 0.06 * bump(part(0.0, 0.16, t)) + HANGS * hang + 0.03 * kick * osc(t, 4.4);
        p.pitch = -0.58 * hang + 0.07 * kick * osc(t, 2.2);
        p.roll = 0.07 * kick * osc(t, 2.2);
        p.squash = k!(t; 0 1, 0.16 0.97, 0.28 0.84, 0.40 1.10, 0.52 0.93, 0.66 1, 1.30 1.04, 1.43 0.84, 1.56 1.05, 1.70 1);
        for (i, f) in p.foot.iter_mut().enumerate() {
            let s = osc(t + i as f32 * 0.5 / 4.4, 4.4);
            f.at = vec3(0.0, 0.10 * kick * s.max(-0.3), -0.10 * hang - 0.16 * kick * s);
            f.pitch = -0.55 * hang - 0.45 * kick * s;
        }
        let row = osc(t, 2.2);
        p.wing = [0, 1].map(|i| {
            let m = 1.0 - 2.0 * i as f32;
            Wing { raise: 0.25 + 0.75 * hang + 0.35 * kick * row * m, swing: 0.9 * hang + 0.5 * kick * row * m - 0.6 * k!(t; 0 0, 0.24 1, 0.4 0), twist: 0.0 }
        });
        p.tail = Vec2::new(0.8 * kick * osc(t, 4.4), 0.5 * hang);
        p.head = vec3(-0.25 * k!(t; 0 0, 0.24 1, 0.4 0) + 0.30 * hang, 0.0, 0.10 * kick * row);
        // Did anybody see that?
        let look = k!(t; 1.50 0, 1.66 1, 2.02 1, 2.15 0.5);
        p.head += vec3(0.02, -1.22, 0.10) * look;
        p.face = Face { smile: lerp(0.0, 0.5, look), blush: lerp(0.7, 1.0, look), look: [-0.5 * look, 0.1 * look], ..Face::default() };
        if t < 1.3 { p.face.eye = [Eye::SQUEEZE; 2] }
        if self.at(0.50) {
            self.mattress.v.y -= 1.0;
            c.soft.kick(Node::Belly, vec3(0.0, 1.6, 0.0));
            c.sound(Sound::DuangBelly, 1.25, 0.55);
        }
        if self.at(0.56) { c.sound(Sound::Flap, 1.15, 0.4) }
        if self.at(1.14) { c.sound(Sound::Slide, 1.2, 0.4) }
        if self.at(DOWN) {
            c.soft.bounce(-1.2);
            c.soft.kick(Node::Butt, vec3(0.0, -1.5, 0.0));
            c.sound(Sound::Step, 0.8, 0.5);
        }
        // Its weight on the edge.
        self.now.sink.push((vec3(-0.92, bed::TOP, EDGE.z), Vec3::Y * (-0.13 * hang) + self.mattress.x * 0.5, 0.42));
        (t > 2.08).then_some((Beat::Hop, 0.10))
    }

    /// Down, up, a turn in the air, and with its bottom first.
    pub(super) fn hop(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        if t <= self.dt { (self.night.from, self.night.cap) = (self.stage.off, self.stage.cap) }
        let from = self.night.from;
        // The short version jumps from where it stands: right over the lamp.
        let far = (from.length() - stage::seen_at(BESIDE).length()).max(0.0);
        let (fly, jump) = (FLY + 0.16 * far, JUMP + 0.30 * far);
        let k = part(CROUCH, CROUCH + fly, t);
        let off = from * (1.0 - k);
        *c.walk += self.stage.off - off;
        self.stage.off = if k >= 1.0 { Vec2::ZERO } else { off };
        let mut stand = Pose { yaw: TO_BED, curious: 0.0, life: 0.2, ..Pose::default() };
        let down = k!(t; 0 0, 0.17 1, 0.25 0.9, 0.30 -0.4, 0.42 0);
        stand.squash = 1.0 - 0.22 * down;
        stand.head.x = -0.22 * down;
        let up = smooth(CROUCH, CROUCH + 0.11, t);
        // It flaps on the way, for all that helps.
        let flap = 0.45 * osc(t - CROUCH, 7.0) * smooth(0.0, 0.15, k) * smooth(1.0, 0.8, k);
        for w in &mut stand.wing { (w.raise, w.swing) = (0.30 * down.max(0.0) + 0.95 * up + flap, -0.9 * down.max(0.0)) }
        for f in &mut stand.foot { f.pitch = -0.5 * up }
        let mut sit = sitting();
        sit.face = Face { smile: 0.9, blush: 1.0, ..Face::both(Eye::HAPPY) };
        // It comes down flat, and springs.
        let after = t - CROUCH - fly;
        if after > 0.0 {
            sit.squash = k!(after; 0 1.0, 0.07 0.80, 0.20 1.09, 0.33 0.96, 0.46 1.0);
            sit.at.y += 0.09 * bump(part(0.10, 0.30, after));
        }
        // Its wings are up until it sits, and out to its sides: forwards they would go through its cheeks.
        let high = k!(after; 0 1, 0.10 0.6, 0.26 0.8, 0.45 0);
        for w in &mut sit.wing { (w.raise, w.swing) = (w.raise + 0.55 * high + flap, w.swing * (1.0 - high).powi(2)) }
        *c.pose = stand.mix(&sit, smooth(0.02, 0.96, k));
        c.pose.at.y += jump * 4.0 * k * (1.0 - k);
        // It draws its feet in for the landing, and stretches them out under the quilt: that hops up with the mattress, and comes
        // down on its lap. (As soon as they are in they are not drawn: the toes would look out of its belly.)
        draws_in(c.pose, smooth(0.15, 0.60, k) * smooth(0.10, 0.0, after));
        if k > 0.47 { self.now.legs = smooth(0.0, 0.10, after).max(0.001) }
        if after > 0.0 { self.now.pull = lerp(bed::LOOSE, 1.0, smooth(0.02, 0.28, after)) }
        self.stage.body = smooth(0.8, 1.0, k);
        self.stage.head = 0.5 * smooth(0.0, 0.3, after);
        self.stage.cap = match self.night.cap {
            // The short version has had no time for the cap: it falls down on its head as it jumps.
            Cap::None if k < 1.0 => {
                let at = Rig::place(c.pose, self.crown + BRIM) + Vec3::Y * (0.9 * (1.0 - k * k));
                Cap::Near(cap_at(at, Quat::from_rotation_z(-0.7 * (1.0 - k)) * Quat::from_rotation_y(c.pose.yaw * k), smooth(0.0, 0.2, t)))
            }
            // It was just about to put it on: from its wing, or from up in the air, the cap goes over its head and down onto it
            // while it crouches.
            Cap::Near(a) if t < CROUCH => Cap::Near(caught(a, &(bed::sleeper::affine(c.pose, self.crown.y) * Affine3A::from_translation(self.crown)), t / CROUCH)),
            // It is down over its eyes: up with it.
            Cap::On(a) => deep(-a.translation.y / DEEP * smooth(CROUCH, 0.0, t)),
            _ => deep(0.0),
        };
        if self.at(CROUCH) { c.sound(Sound::Flap, 1.0, 0.45) }
        if self.at(CROUCH + fly) {
            c.sound(Sound::DuangBelly, 0.9, 1.0);
            c.sound(Sound::Rustle, 0.8, 0.5);
            c.soft.bounce(-2.0);
            c.soft.kick(Node::Belly, vec3(0.0, -2.2, 0.6));
            self.mattress.v.y -= 2.6;
            self.pile.v.y += 2.2;
            self.slip = Some(0.0);
        }
        for (at, pitch) in [(0.30, 1.0), (0.43, 1.15)] { if self.at(CROUCH + fly + at) { c.sound(Sound::Step, pitch, 0.4) } }
        self.falls();
        (after > if self.quick { 0.36 } else { 0.50 }).then_some((if self.quick { Beat::Tuck } else { Beat::Reach }, 0.18))
    }
    /// The slippers, as far as they have got.
    pub(super) fn falls(&mut self) {
        if let Some(t) = self.slip { self.stage.slippers = slippers(t) }
    }

    /// Its wings are too short.
    pub(super) fn reach(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let far = k!(t; 0 0, 0.20 1, 0.52 1, 0.68 0);
        let flap = far * osc(t - 0.2, 5.5) * smooth(0.18, 0.24, t) * smooth(0.60, 0.50, t);
        let look = smooth(0.62, 0.74, t);
        let mut p = sitting();
        p.pitch -= 0.16 * far;
        p.crane += vec3(0.0, 0.0, 0.05) * far;
        p.head += vec3(0.06 * far + 0.42 * look, 0.10 * look, 0.10 * look);
        for (i, (w, to)) in p.wing.iter_mut().zip(ROWS).enumerate() { *w = Wing { raise: lerp(w.raise, to.raise, far) + 0.42 * flap * (1.0 - 2.0 * i as f32), swing: lerp(w.swing, to.swing, far) + 0.3 * flap, twist: lerp(w.twist, to.twist, far) } }
        p.face = Face { smile: lerp(0.1, -0.25, look), blush: 1.0, look: [0.3 * look, 0.35 * look - 0.6 * far], brow: 0.8 * look, worry: 0.7 * look, ..Face::default() };
        if far > 0.5 { for e in &mut p.face.eye { (e.upper, e.lower) = (0.55, 0.62) } }
        p.beak = 0.10 * far;
        *c.pose = p;
        if self.at(0.22) { c.sound(Sound::Muffled, 1.15, 0.45) }
        (self.now.legs, self.now.pull) = (1.0, 1.0);
        self.stage.head = 1.0 - 0.5 * far;
        self.falls();
        (t > 1.02).then_some((Beat::Tuck, 0.16))
    }

    /// The hem in its beak, it lets itself fall back; twice, for the first time it comes only to the belly. In a hurry, or
    /// when it does not even wake up for it, once is enough.
    pub(super) fn tuck(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let (t, sleeps) = (self.t, self.night.again);
        let once = self.once;
        let lie = bed::lying();
        // When it is down and lets go, and when it is over.
        let (down, over) = if once { (1.05, 1.50) } else { (2.62, 3.10) };
        // How far it sits up; how far it bows to the edge of the quilt, and has that in its beak; and how far down this would lie
        // by itself. What the beak lifts of it hangs down from there like a tent.
        let from = self.pulled.min(1.0);
        let (up, bow, grip, beak, pull) = if once {
            let up = 1.0 - ease(part(0.42, down, t));
            (up, k!(t; 0.04 0, 0.30 1, 0.44 1, 0.74 0), k!(t; 0.30 0, 0.38 1, 1.05 1, 1.21 0),
                k!(t; 0 0, 0.14 0.75, 0.28 0.75, 0.38 0.10, 1.05 0.10, 1.13 0.25, 1.26 0), from * up)
        } else {
            let up = if t < 1.4 { 1.0 - 0.5 * ease(part(0.42, 1.0, t)) } else if t < 2.06 { k!(t; 1.56 0.50, 1.84 0.75) } else { 0.75 * (1.0 - ease(part(2.06, down, t))) };
            (up, k!(t; 0.04 0, 0.30 1, 0.44 1, 0.74 0, 1.56 0, 1.84 1, 2.08 1, 2.34 0), k!(t; 0.30 0, 0.38 1, 0.98 1, 1.12 0, 1.84 0, 1.92 1, 2.62 1, 2.80 0),
                k!(t; 0 0, 0.14 0.75, 0.28 0.75, 0.38 0.10, 0.96 0.10, 1.02 0.30, 1.14 0, 1.62 0, 1.74 0.75, 1.82 0.75, 1.92 0.10, 2.62 0.10, 2.72 0.25, 2.86 0),
                lerp(from, 0.82, ease(part(0.44, 1.02, t))) * (1.0 - ease(part(2.06, down + 0.04, t))))
        };
        let fall = 1.0 - up;
        let rock = if t > down { 0.05 * (-(t - down) * 5.0).exp() * ((t - down) * 15.0).sin() } else if once { 0.0 } else { 0.03 * bump(part(0.98, 1.2, t)) };
        let mut p = risen(up);
        p.pitch -= rock + 0.05 * bow * smooth(0.75, 1.0, up);
        p.hips += Vec3::new(0.0, -0.07, -0.08) * (4.0 * fall * up);
        let far = smooth(0.75, 1.0, up);
        p.head = Vec3::new(-0.42 - lerp(0.20, 0.25, far) * bow, lie.head.y * 0.8, 0.0).lerp(lie.head, smooth(0.5, 1.0, fall));
        p.crane = (Vec3::new(0.0, 0.02, 0.10) + Vec3::new(0.0, 0.0, -0.08).lerp(Vec3::new(0.0, 0.0, 0.05), far) * bow).lerp(lie.crane, smooth(0.5, 1.0, fall));
        // As the quilt comes up it draws the near one in to its side, like the other: that would look out below the edge.
        let ([other, near], under) = (REST, smooth(0.42, 0.75, t));
        p.wing = [other, Wing { swing: lerp(near.swing, other.swing, under), twist: near.twist * (1.0 - under), ..near }].map(|w| Wing { raise: w.raise * up, swing: w.swing * up, twist: w.twist * up });
        p.beak = beak;
        // The first time it is pleased with itself, opens its eyes, and there is only half of a quilt.
        let stare = if once { 0.0 } else { k!(t; 1.06 0, 1.16 1, 1.50 1, 1.62 0) };
        p.head += vec3(-0.12, -0.10, 0.0) * stare;
        let tugs = if once { t > 0.44 } else { t > 1.86 };
        p.face = if sleeps {
            Face { smile: 0.5, blush: 1.0, ..Face::both(Eye::ASLEEP) }
        } else if t > down {
            Face { smile: 0.85, blush: 1.0, ..Face::both(Eye::HAPPY) }
        } else if tugs {
            // With all its might.
            Face { smile: 0.1, blush: 1.0, ..Face::both(Eye::SQUEEZE) }
        } else if t < 0.40 || once {
            Face { look: [0.2, -0.7], smile: 0.4, blush: 1.0, ..Face::default() }
        } else if t < 1.08 {
            Face { smile: 0.8, blush: 1.0, ..Face::both(Eye::HAPPY) }
        } else {
            let mut f = Face { look: [0.15, -0.75], smile: -0.2, blush: 0.9, ..Face::default() };
            for e in &mut f.eye { e.size = 1.0 + 0.10 * stare }
            f
        };
        *c.pose = p;
        self.now.pull = if pull < 0.004 { 0.0 } else { pull };
        self.now.under = 1.0 - smooth(down + 0.18, over + 0.02, t);
        (self.now.bite, self.now.legs) = (grip, smooth(0.0, 0.30, pull));
        (self.stage.body, self.stage.head) = (1.0, 1.0);
        self.stage.cap = deep(0.0);
        self.falls();
        for (at, pitch) in if once { [(0.44, 0.9), (9.0, 1.0)] } else { [(0.44, 1.0), (2.06, 0.85)] } { if self.at(at) { c.sound(Sound::Rustle, pitch, 0.65) } }
        if self.at(1.0) && !once { self.puff.v.y += 0.7 }
        if self.at(down) {
            self.puff.v.y += 1.5;
            self.mattress.v.y -= 0.8;
            c.soft.bounce(-0.8);
            c.sound(Sound::Thud, 1.3, 0.3);
        }
        if t <= over { return None }
        if sleeps {
            (self.night.again, self.night.bare, self.play.pull, self.play.wing) = (false, false, 0.0, 0.0);
            return Some((Beat::Asleep, 0.5));
        }
        Some((if self.quick { Beat::Doze } else { Beat::Nestle }, 0.15))
    }

    /// Wiggles until it lies well.
    pub(super) fn nestle(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let w = smooth(0.0, 0.10, t) * smooth(0.95, 0.62, t);
        let s = osc(t, 2.4) * w;
        *c.pose = bed::lying();
        let p = &mut *c.pose;
        p.hips.x += 0.055 * s;
        p.lean.y = 0.10 * s;
        p.head.z += 0.09 * osc(t - 0.08, 2.4) * w;
        p.head.y += 0.07 * osc(t - 0.08, 2.4) * w;
        p.face = Face { smile: 0.9, blush: 1.0, ..Face::both(Eye::HAPPY) };
        for i in 0..2 { self.now.feet[i] = 0.12 * w * osc(t + i as f32 / 4.8, 2.4).max(0.0) }
        self.rests();
        for at in [0.08, 0.50] { if self.at(at) { c.sound(Sound::Rustle, 1.25, 0.35) } }
        if self.at(0.10) { self.puff.v.y += 0.8 }
        (t > 0.95).then_some((Beat::Words, 0.20))
    }

    /// The last word of the day.
    pub(super) fn words(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        *c.pose = bed::lying();
        let p = &mut *c.pose;
        let talk = part(0.15, 0.25, t) * part(1.25, 1.15, t);
        p.face = Face { smile: 0.7, blush: 1.0, look: [-0.1, 0.05], ..Face::default() };
        for e in &mut p.face.eye { (e.upper, e.lower, e.tilt) = (0.60, 0.95, 0.22) }
        p.beak = 0.45 * mouth(Sound::Whisper, (t - 0.2).max(0.0)) * talk + 0.30 * talk * osc(t, 3.6).max(0.0);
        p.head += vec3(0.05, 0.0, 0.05 * osc(t, 0.8)) * talk;
        self.rests();
        if self.at(0.15) && !c.world.hush {
            c.sound(Sound::Whisper, 1.0, 0.6);
            // One evening in three it reads from its diary.
            match c.bags.draw("goodnight", 3, c.rng) {
                _ if !self.dark(c) => c.tell(Say::Nap),
                0 => crate::lines::tell_diary(c.memory.pinched(c.now), c.bubble, c.bags, c.rng),
                _ => c.tell(Say::GoodNight),
            }
        }
        (t > 1.55).then_some((Beat::Doze, 0.20))
    }

    /// Its eyes fall shut: twice, and the second time they stay so.
    pub(super) fn doze(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = if self.quick { self.t + 0.24 } else { self.t };
        *c.pose = bed::lying();
        let p = &mut *c.pose;
        let lid = k!(t; 0 0.60, 0.16 -0.70, 0.41 -0.70, 0.60 0.38, 0.72 0.35, 0.98 -0.74);
        p.face = Face { smile: 0.75, blush: 1.0, ..Face::both(Eye { upper: lid, tilt: 0.24 * smooth(-0.7, 0.0, lid), ..Eye::OPEN }) };
        // The first time its head sinks, it catches itself.
        let nod = k!(t; 0 0, 0.36 1, 0.54 0.25, 1.12 1);
        p.head += vec3(-0.05 * nod, 0.0, -0.05 * nod + 0.03);
        p.crane.y -= 0.02 * nod;
        self.rests();
        if self.at(0.02) && self.lamp.is_some() { (self.lamp, self.fade) = (Some(0.45), 1.6) }
        if self.at(0.05) && !c.world.hush { c.sound(Sound::Lullaby, 0.9, 0.12) }
        (t > 1.38).then_some((Beat::Asleep, 0.30))
    }
    /// The quilt is up, its head on the pillow.
    pub(super) fn rests(&mut self) {
        (self.stage.body, self.stage.head) = (1.0, 1.0);
        self.stage.cap = deep(0.0);
        self.falls();
    }
}

fn ease(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// The cap on its head, pulled down over its eyes (1) or as it should be (0).
fn deep(k: f32) -> Cap {
    let wide = 1.0 + WIDER * k.max(0.0);
    Cap::On(Affine3A::from_scale_rotation_translation(vec3(wide, 1.0 + 0.04 * k, wide), Quat::from_rotation_x(0.10 * k), vec3(0.0, -DEEP * k, 0.02 * k)))
}
/// The cap somewhere on the stage: the middle of its brim, how it is turned, how big.
fn cap_at(at: Vec3, turn: Quat, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(0.001)), turn, at) * Affine3A::from_translation(-BRIM)
}

/// On its way from one place to another, `k` of it: up in a bow, and there straight down.
fn caught(from: Affine3A, to: &Affine3A, k: f32) -> Affine3A {
    let brim = Affine3A::from_translation(BRIM);
    let [(size, turn, at), (wide, goal, down)] = [from * brim, *to * brim].map(|a| a.to_scale_rotation_translation());
    let over = down + goal * Vec3::Y * (0.5 + 0.5 * at.distance(down));
    let at = at.lerp(over, k).lerp(over.lerp(down, k), k);
    Affine3A::from_scale_rotation_translation(size.lerp(wide, k), turn.slerp(goal, smooth(0.0, 0.7, k)), at) * brim.inverse()
}

/// `t` from 0 to 1: how far away each piece of the bed has been put. The rug is drawn in under it before it goes: the bed's
/// shade is printed on that. `ducks`: by so much of its height each of them ducks before it goes.
pub(super) fn folding(t: f32, ducks: f32) -> [Affine3A; stage::PIECES.len()] {
    use stage::Piece::*;
    stage::PIECES.map(|piece| {
        let (late, long) = match piece { Rug => (0.0, 0.46), Frame => (0.12, 0.70), Mattress => (0.08, 0.70), Lamp => (0.05, 0.70), _ => (0.0, 0.70) };
        let u = part(late, late + long, t);
        // It ducks first. (It does not get any wider: it may stand right at the edge of the screen.)
        let k = 1.0 - part(0.25, 1.0, u).powi(2);
        let flat = if u < 0.25 { 1.0 - ducks * (u / 0.25 * PI).sin() } else { 1.0 };
        let to = vec3(0.0, if piece == Rug { 0.0 } else { 0.45 }, 0.0);
        let k = k.max(0.001);
        Affine3A::from_translation(to * (1.0 - k)) * Affine3A::from_scale(vec3(k, k * flat, k))
    })
}
