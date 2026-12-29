//! The morning: it wakes up, stretches, throws the quilt off, sits there for a moment, jumps down, says good morning, and
//! the bed is put away. Eight seconds; whoever taps on it has it standing there at once. Woken before its hour it takes a
//! shorter and sleepier way.
use super::super::gesture::pose;
use super::super::keys::{k, osc};
use super::super::meet::Feast;
use super::evening::{draws_in, flat, folding, sitting};
use super::*;
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::lines::Say;
use crate::mood::today;
use crate::pose::Wing;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, lerp, part};
use glam::{vec3, Quat};

/// Cut short, the bed is gone after so many seconds.
pub(super) const PACK: f32 = 0.34;
/// Putting it away at leisure.
const FOLDS: f32 = 0.62;
/// Down from the bed: crouches, flies, so high.
const CROUCH: f32 = 0.18;
const FLY: f32 = 0.36;
const JUMP: f32 = 0.34;
/// So far the quilt slips down while it stretches; there its wings reach out to (bed axes), the far one first.
const SLIPS: f32 = 0.42;
const OUT: [Vec3; 2] = [vec3(0.88, 1.92, -0.58), vec3(-1.26, 0.87, -0.20)];
/// Where they lie on the turned-down head of the quilt (bed axes) while that is up at the chin, and when it is at the foot of
/// the bed; half way there it is higher by `HUMP`. Each lies at its own side, as far as a short wing gets, and goes there in a
/// bow (see `Reach::round`): straight on it would go through the fold.
const HEM: [[Vec3; 2]; 2] = [[vec3(0.62, 1.28, 0.30), vec3(0.62, 1.20, 0.80)], [vec3(-0.67, 1.23, 0.45), vec3(-0.63, 1.11, 0.89)]];
const HUMP: Vec3 = vec3(0.0, 0.09, 0.06);
const BOW: f32 = 0.4;
/// The cap flies onto the post at the head of the bed (bed axes: the top of its crown). There nothing stretches it: it is so
/// much smaller.
const POST: Vec3 = vec3(-0.95, 1.30, -1.24);
const LIMP: f32 = 0.62;

impl Sleep {
    /// One eye, then both.
    pub(super) fn stir(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        *c.pose = bed::lying();
        self.rests();
        // A quilt that it has kicked off stays where it lies.
        self.now.pull = self.play.pull;
        // (In the very first picture: only while it is asleep there is one, and between the two it would be gone for a moment.)
        if self.at(0.0) { self.burst(c) }
        // Whoever wakes it in the middle of the night wants to see something.
        if self.lamp.is_some() { (self.lamp, self.fade) = (Some(1.0), 0.5) }
        let p = &mut *c.pose;
        // Half shut lids are straight and look cross: the sleepier, the further their outer ends hang.
        let (one, two, long, hang) = if self.groggy {
            (k!(t; 0.10 -0.74, 0.35 0.48, 0.75 0.40, 0.90 -0.6, 1.05 -0.6, 1.25 0.55), k!(t; 1.05 -0.74, 1.35 0.36), 1.5, 0.34)
        } else {
            (k!(t; 0.15 -0.74, 0.32 0.55, 0.62 0.50, 0.76 -0.74, 0.92 -0.74, 1.08 0.80), k!(t; 0.92 -0.74, 1.10 0.80), 1.35, 0.16)
        };
        p.face = Face { smile: 0.5, blush: 1.0, look: [-0.25, 0.1], ..Face::default() };
        // The left one in the picture lies nearer to us.
        (p.face.eye[1].upper, p.face.eye[0].upper) = (one, two);
        for e in &mut p.face.eye { e.tilt = hang * smooth(-0.7, 0.0, e.upper) }
        p.head.x += 0.10 * smooth(0.9, 1.2, t);
        p.breath = 0.5 * bump(part(0.0, 1.2, t));
        if self.called {
            // Food? Rope? Up at once.
            for e in &mut p.face.eye { (e.upper, e.size) = (k!(t; 0.06 -0.74, 0.16 1.0), 1.0 + 0.10 * k!(t; 0.10 0, 0.22 1, 0.45 0.2)) }
            p.head.x += 0.14 * k!(t; 0.06 0, 0.20 1, 0.40 0.4);
            self.now.under = smooth(0.05, 0.30, t);
            return (t > 0.40).then_some((Beat::Down, 0.12));
        }
        // Its wing goes under the quilt, and comes out again stretched. Woken too early it stays where it lies.
        if !self.groggy { self.now.under = smooth(long - 0.35, long - 0.02, t) }
        if self.at(0.30) && self.groggy {
            c.sound(Sound::Muffled, 0.85, 0.5);
            if !c.world.hush { c.tell(Say::WakeUp) }
        }
        (t > long).then_some((if self.groggy { Beat::Throw } else { Beat::Stretch }, 0.12))
    }

    /// Out with both wings, and with a foot: as long as it can.
    pub(super) fn stretch(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let a = k!(t; 0 0, 0.55 1, 1.25 1.06, 1.60 0);
        let b = k!(t; 0.12 0, 0.75 1, 1.25 1.05, 1.65 0);
        let shake = 0.02 * smooth(0.6, 0.8, t) * smooth(1.35, 1.2, t) * osc(t, 11.0);
        *c.pose = bed::lying();
        let p = &mut *c.pose;
        p.squash = 1.0 + 0.05 * a;
        // From there they come straight down onto the edge of the quilt.
        let pull = (SLIPS * smooth(0.0, 0.6, t)).max(0.01).max(self.pulled);
        let falls = [smooth(1.32, 1.68, t), smooth(1.26, 1.62, t)];
        for (i, k) in [b, a].into_iter().enumerate() {
            let from = Rig::place(p, look::SHOULDER * vec3(1.0 - 2.0 * i as f32, 1.0, 1.0));
            let to = bed::place().transform_point3(OUT[i]) + Vec3::Y * (shake * 2.0);
            let out = Reach { to: from.lerp(to, 0.5 + 0.5 * k.max(falls[i])), along: (to - from).normalize(), out: vec3(0.0, 0.35, 1.0), round: 0.0, grip: smooth(0.0, 0.5, k) };
            self.reach[i] = if falls[i] > 0.0 { over(&out, &holds(i, pull), falls[i]) } else { out };
        }
        p.head += vec3(0.16 * a, -0.10 * a, 0.10 * b + shake);
        p.breath = a;
        p.beak = k!(t; 0.25 0, 0.60 0.75, 1.15 0.85, 1.35 0, 1.50 0.18, 1.62 0);
        p.face = Face { smile: 0.7, blush: 1.0, ..Face::both(Eye::HAPPY) };
        for e in &mut p.face.eye { e.lower = lerp(1.0, -0.74, smooth(0.1, 0.35, t) * smooth(1.70, 1.50, t)) }
        self.rests();
        self.now.feet = [0.03 * b, 0.20 * a + shake];
        self.now.free = true;
        self.now.pull = pull;
        if self.at(0.30) { c.sound(Sound::Yawn, 1.25, 0.6) }
        (t > 1.72).then_some((Beat::Throw, 0.15))
    }

    /// Off with the quilt.
    pub(super) fn throw(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let gather = k!(t; 0 0, 0.16 1, 0.24 1, 0.32 0);
        let go = k!(t; 0.20 0, 0.36 1, 0.55 0);
        *c.pose = bed::lying();
        let p = &mut *c.pose;
        p.squash = 1.0 - 0.06 * gather + 0.05 * go;
        p.wing = [0, 1].map(|i| Wing { raise: 0.4 + 0.9 * go, swing: 0.3 + 1.5 * go - 0.03 * i as f32, twist: 0.0 });
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.at += vec3(0.0, 0.16, 0.20) * (go - 0.4 * gather);
            f.pitch = 0.5 * go * (1.0 - 0.3 * i as f32);
        }
        p.head.x += 0.12 * gather;
        p.face = Face { smile: 0.7, blush: 1.0, ..Face::default() };
        if self.groggy { for e in &mut p.face.eye { (e.upper, e.tilt) = (0.46, 0.34) } } else if gather > 0.3 { p.face.eye = [Eye::SQUEEZE; 2] }
        self.rests();
        // Drawn up a little first, then away with it. The wings go with its edge.
        let pull = (lerp(self.pulled, bed::LOOSE, smooth(0.20, 0.54, t)) - 0.05 * gather).max(0.01);
        // (If it has not stretched, the near one still lies there, and the far one comes out from under it.)
        (self.now.pull, self.now.free) = (pull, !self.groggy);
        for i in 0..2 { self.reach[i] = holds(i, pull) }
        if self.at(0.21) { c.sound(Sound::Rustle, 0.85, 0.7) }
        if self.at(0.36) { self.pile.v = vec3(0.0, 2.6, 0.8) }
        (t > 0.58).then_some((Beat::Rise, 0.22))
    }

    /// Sits there, its curl on end, and does not know yet where it is.
    pub(super) fn rise(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let long = if self.groggy { 1.55 } else { 1.15 };
        let mut p = sitting();
        let nod = if self.groggy { k!(t; 0.35 0, 0.85 1, 0.93 -0.15, 1.10 0) } else { 0.0 };
        p.pitch -= 0.12 * bump(part(0.05, 0.40, t));
        p.head += vec3(0.16 - 0.42 * nod, 0.04, 0.10 * smooth(0.2, 0.5, t) + 0.06 * nod);
        flat(&mut p, k!(t; 0 1.04, 0.20 0.95, 0.36 1.02, 0.5 1));
        p.face = Face { smile: 0.05, blush: 0.9, look: [0.0, 0.08], ..Face::default() };
        let lid = if self.groggy { k!(t; 0 0.46, 0.40 0.40, 0.80 -0.72, 0.92 1.0, 1.3 0.70) } else { 1.0 };
        let blinks = if self.groggy { 0.0 } else { k!(t; 0.60 0, 0.68 1, 0.74 1, 0.84 0) };
        for e in &mut p.face.eye {
            (e.upper, e.tilt) = (lid, 0.34 * smooth(-0.7, 0.0, lid) * smooth(1.0, 0.6, lid));
            *e = e.mix(e.shut(), blinks);
        }
        p.beak = 0.06;
        *c.pose = p;
        (self.now.pull, self.now.legs) = (bed::LOOSE, 1.0);
        self.stage.body = 1.0;
        self.stage.head = 1.0 - smooth(0.0, 0.9, t);
        self.drops_cap();
        if self.at(0.10) {
            c.soft.kick(Node::Tuft, vec3(0.8, 2.6, 0.4));
            c.soft.bounce(0.8);
        }
        (t > long).then_some((Beat::Down, 0.10))
    }
    /// The cap springs off its head, and lands on the bedpost.
    fn drops_cap(&mut self) {
        let t = *self.capless.get_or_insert(0.0);
        // Straight up at first: the curl has to come out of it.
        let head = self.stage.home() * bed::sleeper::affine(&self.last, self.crown.y) * Affine3A::from_translation(self.crown + Vec3::Y * (0.44 * smooth(0.0, 0.15, t)));
        let (size, turn, at) = head.to_scale_rotation_translation();
        let k = smooth(0.08, 0.46, t);
        let lands = 0.22 * k!(t; 0.40 0, 0.50 1, 0.62 -0.4, 0.74 0);
        let hangs = Quat::from_rotation_y(0.9) * Quat::from_rotation_x(0.12);
        let size = size.lerp(vec3(1.0 + 0.5 * lands, 1.0 - lands, 1.0 + 0.5 * lands) * LIMP, k);
        self.stage.cap = Cap::Bed(Affine3A::from_scale_rotation_translation(size, turn.slerp(hangs, k), at.lerp(POST, k) + Vec3::Y * (0.40 * bump(k) - 0.25 * lands)));
    }

    /// Down onto the floor, with both feet.
    pub(super) fn down(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let k = part(CROUCH, CROUCH + FLY, t);
        let to = -stage::seen_at(BESIDE);
        let off = to * k;
        *c.walk += self.stage.off - off;
        self.stage.off = off;
        let mut sit = sitting();
        flat(&mut sit, 1.0 - 0.14 * k!(t; 0 0, 0.14 1, 0.22 0));
        let up = smooth(0.12, 0.24, t);
        for w in &mut sit.wing { (w.raise, w.swing) = (lerp(w.raise, 1.3, up), lerp(w.swing, 0.2, up)) }
        let mut stand = Pose { yaw: 0.12, curious: 0.0, ..Pose::default() };
        let after = t - CROUCH - FLY;
        // (The springs press it flat as well.)
        stand.squash = if after > 0.0 { k!(after; 0 1.0, 0.07 0.90, 0.19 1.06, 0.32 0.98, 0.44 1) } else { 1.06 };
        // It comes down right beside the bed: the wing on that side is down first, or it would go into the quilt.
        for (w, high) in stand.wing.iter_mut().zip([0.3, 1.5]) { w.raise = high * k!(after; 0 1, 0.22 0.4, 0.42 0) }
        stand.face.smile = 0.7;
        *c.pose = sit.mix(&stand, smooth(0.0, 0.92, k));
        c.pose.at.y += JUMP * 4.0 * k * (1.0 - k);
        // Under the quilt it draws its feet in, and they are out again as soon as there is nothing below them any more. (Until
        // then they are not drawn: the toes would look out of its belly.)
        let draws = smooth(0.02, CROUCH - 0.02, t);
        draws_in(c.pose, draws * smooth(0.60, 0.25, k));
        if k < 0.45 { self.now.legs = (1.0 - draws).max(0.001) }
        // Whoever is in a hurry has not had time to throw it off: it flies down faster than the belly comes up.
        self.now.pull = lerp(self.pulled, bed::LOOSE, smooth(-0.03, 0.10, t));
        self.stage.body = 1.0 - smooth(0.0, 0.35, k);
        self.stage.head = 0.0;
        self.drops_cap();
        // The slippers hop as it lands beside them.
        let hop = 0.10 * bump(part(0.0, 0.22, after));
        self.stage.slippers = Some([0.0f32, 1.0].map(|i| Affine3A::from_translation(Vec3::Y * hop * (1.0 - 0.3 * i))));
        // (Unless they are still falling themselves.)
        if self.slip.is_some_and(|t| t < 0.8) { self.falls() }
        if self.at(CROUCH) {
            self.mattress.v.y += 1.6;
            self.pile.v.y += 0.8;
            c.sound(Sound::Flap, 1.05, 0.5);
        }
        if self.at(CROUCH + FLY) {
            c.soft.bounce(-0.6);
            c.soft.kick(Node::Belly, vec3(0.0, -1.6, 0.0));
            c.sound(Sound::Step, 0.8, 0.65);
        }
        // Who is called for leaves the bed as it is: it goes by itself.
        let next = if self.called { Beat::Gone } else if self.quick { Beat::Fold } else { Beat::Morning };
        (after > if self.called { 0.24 } else { 0.46 }).then_some((next, 0.12))
    }

    /// "I have folded my quilt!" It has not.
    pub(super) fn morning(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        let show = if self.groggy { 0.0 } else { k!(t; 0.16 0, 0.36 1, 1.05 1, 1.28 0) };
        let sleepy = self.groggy;
        self.stands(c, 0.0, |p| {
            // Ta-da! The wing at the bed goes up high, or the bed would hide it.
            let flap = 0.22 * show * osc(t, 4.5);
            p.wing = [Wing { raise: 2.05 * show + flap, swing: 0.0, twist: 0.0 }, Wing { raise: 1.45 * show + flap, swing: 0.0, twist: 0.0 }];
            p.lean = vec3(0.0, 0.0, -0.09 * show);
            p.head = vec3(0.08 * show, 0.26 * show, 0.12 * show);
            p.squash = 1.0 + 0.05 * show;
            p.face = Face { smile: 0.95, blush: 1.0, look: [0.4 * show, 0.0], ..Face::default() };
            p.beak = 0.35 * crate::synth::mouth(Sound::Ga, (t - 0.15).max(0.0)) + 0.16 * show * osc(t, 4.0).max(0.0);
            if sleepy {
                pose("yawn", p, t + 0.1, 1.0);
            } else if show > 0.6 {
                p.face.eye = [Eye::HAPPY; 2];
            }
        });
        self.now.pull = bed::LOOSE;
        self.drops_cap();
        if self.at(0.12) {
            // On a day to remember the hello that follows has more to say than good morning (brain.rs).
            let greets = !self.groggy && Feast::today(c.now, c.memory).is_none();
            if greets { c.memory.greeted = today(c.now) }
            if !c.world.hush {
                c.sound(if self.groggy { Sound::Yawn } else { Sound::Ga }, 1.05, 0.7);
                let bed = c.spot + self.stage.off * c.unit;
                let elsewhere = self.play.from.is_some_and(|from| from.distance(bed) > c.unit);
                if greets { c.tell(if elsewhere { Say::Elsewhere } else if self.night.late { Say::MorningAfter } else { Say::GoodMorning }) }
            }
        }
        (t > if self.groggy { 1.75 } else { 1.50 }).then_some((Beat::Fold, 0.12))
    }

    /// Puff.
    pub(super) fn fold(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        let t = self.t;
        self.stage.loose = Some(folding(part(0.0, FOLDS, t), 0.12));
        self.stage.slippers = Some([Affine3A::from_scale(Vec3::splat((1.0 - part(0.05, 0.30, t)).max(0.001))); 2]);
        // The cap goes with its post.
        self.drops_cap();
        if let (Cap::Bed(a), Some(l)) = (self.stage.cap, &self.stage.loose) { self.stage.cap = Cap::Bed(l[stage::Piece::Frame as usize] * a) }
        self.now.pull = bed::LOOSE;
        self.stage.body = 0.0;
        // The lamp goes, and its light with it.
        if self.lamp.take().is_some() { self.fade = FOLDS }
        glide(&mut self.stage.tilt, if t > 0.35 { TILT } else { bed::tilt() }, 0.10, c.dt);
        let hop = bump(part(0.16, 0.40, t));
        self.stands(c, 0.3 * smooth(0.0, 0.1, t), |p| {
            p.head = vec3(0.02, 0.18 * hop, 0.05);
            p.squash = 1.0 - 0.05 * hop;
            p.face.smile = 0.8;
            p.face.look = [0.5, -0.1];
        });
        if self.at(0.14) { c.sound(Sound::Puff, 1.0, 0.85) }
        if self.at(0.22) {
            for (x, y) in [(-0.9, 0.2), (-0.3, 0.5), (0.4, 0.3), (0.9, 0.1), (0.1, 0.1)] { c.fx.pop(Bit::Puff, Vec2::new(x + self.stage.off.x, y - self.stage.off.y), c.rng) }
        }
        self.folded = t > FOLDS + 0.26;
        self.folded.then_some((Beat::Gone, 0.0))
    }

    /// Cut short `t` seconds ago: everything shrinks to nothing. The cap hops off its head for that, or it would be too
    /// small for it.
    pub(super) fn away(&self, t: f32) -> Stage {
        let k = (t / PACK).clamp(0.0, 1.0);
        let small = Affine3A::from_scale(Vec3::splat((1.0 - k * k).max(0.001)));
        let off = Affine3A::from_translation(Vec3::Y * (0.55 * k * (2.0 - k)));
        // Each piece goes from where it is: the bed may still be up in the air. (There is no time for ducking: in one picture it would
        // be a tenth flatter.)
        let (from, fold) = (self.stage.loose.unwrap_or([Affine3A::IDENTITY; stage::PIECES.len()]), folding(0.18 + 0.82 * k, 0.0));
        let post = from[stage::Piece::Frame as usize];
        Stage {
            loose: Some(std::array::from_fn(|i| from[i] * fold[i])),
            slippers: self.stage.slippers.map(|s| s.map(|a| a * small)),
            cap: match self.stage.cap {
                Cap::On(a) => Cap::On(off * a * small),
                Cap::Near(a) => Cap::Near(a * small),
                Cap::Bed(a) => Cap::Bed(post * fold[stage::Piece::Frame as usize] * post.inverse() * a),
                Cap::None => Cap::None,
            },
            body: self.stage.body * (1.0 - k),
            ..self.stage.clone()
        }
    }
}

/// A wing on the upper edge of the quilt, that is `pull` of the way down to the foot of the bed.
fn holds(i: usize, pull: f32) -> Reach {
    let (m, way, pull) = (1.0 - 2.0 * i as f32, bed::place(), pull.min(1.0));
    let at = HEM[i][0].lerp(HEM[i][1], pull) + HUMP * (4.0 * pull * (1.0 - pull));
    let turn = |v: Vec3| way.transform_vector3(v * vec3(m, 1.0, 1.0)).normalize();
    Reach { to: way.transform_point3(at), along: turn(vec3(-0.25, -0.35, 0.90)), out: turn(vec3(0.40, 0.75, 0.45)), round: BOW, grip: 1.0 }
}
/// On its way from one place to another.
fn over(a: &Reach, b: &Reach, k: f32) -> Reach {
    let turn = |a: Vec3, b: Vec3| a.lerp(b, k).normalize_or(b);
    Reach { to: a.to.lerp(b.to, k), along: turn(a.along, b.along), out: turn(a.out, b.out), round: lerp(a.round, b.round, k), grip: lerp(a.grip, b.grip, smooth(0.0, 0.3, k)) }
}
