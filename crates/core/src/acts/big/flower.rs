//! It waters a flower pot, and nothing grows as long as it looks. So it does not look.
//! Now and then there is something better than a flower in the bud.
use super::{between, fetch, grasp, kept, near, shifted, sized, FETCH, Set, Take, Things};
use crate::acts::keys::{k, osc, wig};
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::{ink, Canvas};
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::props::food::Food;
use crate::props::toys::{self, EARTH, SPOUT};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::cell::Cell;
use std::f32::consts::PI;

/// Seconds of the film. It puts the pot down, waters it, and turns round to put the can away.
const DOWN: f32 = 1.10;
const POUR: f32 = 1.85;
const TURN: f32 = 3.20;
/// A sprout! It looks at it and waits. It looks at us: and what was that?
const SEES: f32 = 4.30;
const WAITS: f32 = 5.20;
const SIGHS: f32 = 6.75;
const AGAIN: f32 = 7.45;
/// Aha. It shuts its eyes; it peeps; the bud opens; it may look now.
const AHA: f32 = 8.25;
const HIDES: f32 = 8.95;
const PEEPS: f32 = 10.70;
const OPENS: f32 = 11.80;
const LOOKS: f32 = 12.10;
/// Another kind of bud: it is eaten in one bite, and then the duck tries again.
const SNAP: f32 = 13.60;
const MORE: f32 = 15.60;
const LONGER: f32 = 4.90;
/// It takes the pot, has its picture taken with it, and turns round.
const TAKES: f32 = 13.85;
const AWAY: f32 = 15.10;
const END: f32 = AWAY + FETCH + 0.05;
/// What is heard (`Ctx::score`): the pot is put down; water; a sprout, and it is seen; a breath is held, and let go, and
/// again something grows; what? Aha. It creaks while nobody looks; caught; and pop.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.45, Pop, 1.3, 0.40), (DOWN + 0.52, Thud, 1.3, 0.60), (POUR + 0.52, Plop, 1.7, 0.50), (POUR + 0.68, Plop, 2.0, 0.40), (POUR + 0.84, Plop, 1.8, 0.45),
    (POUR + 1.02, Plop, 2.1, 0.35), (TURN + 0.52, Pop, 1.9, 0.40), (SEES + 0.05, Peep, 1.2, 0.60), (WAITS + 0.35, Sniff, 1.1, 0.50), (SIGHS, Sigh, 1.0, 0.65),
    (SIGHS + 0.24, Pop, 1.6, 0.45), (AGAIN, Surprise, 1.25, 0.45), (AHA + 0.10, Chuckle, 1.05, 0.60), (HIDES + 0.45, Stretch, 1.4, 0.90),
    (PEEPS + 0.04, Tick, 1.3, 0.70), (OPENS, Pop, 1.0, 0.90),
];
/// A flower: how good it smells; cheek to cheek.
const BLOOMS: &[(f32, Sound, f32, f32)] = &[(LOOKS + 0.20, Hum, 1.15, 0.80), (LOOKS + 1.05, Sniff, 1.0, 0.70), (TAKES + 0.60, Chuckle, 1.1, 0.55)];
/// Or corn: it is eaten; and nothing comes of looking away.
const SNACK: &[(f32, Sound, f32, f32)] = &[
    (LOOKS + 0.55, Hum, 0.9, 0.80), (SNAP, Crunch, 0.9, 1.0), (SNAP + 0.03, Bonk, 1.6, 0.45), (SNAP + 0.35, Chew, 1.0, 1.0), (SNAP + 0.70, Chew, 1.1, 0.9),
    (SNAP + 1.05, Chew, 1.2, 0.8), (SNAP + 1.38, Gulp, 0.9, 0.8), (SNAP + 1.62, Chuckle, 0.95, 0.65), (MORE + 1.49, Tick, 1.3, 0.70),
    (TAKES + LONGER + 0.60, Chuckle, 1.1, 0.50),
];

/// Where the pot stands, on the right; how large everything is.
const POT: Vec3 = vec3(1.16, 0.0, 0.52);
const LARGE: f32 = 1.5;

#[derive(Default)]
pub struct Flower {
    /// It is an ear of corn.
    corn: bool,
    take: Take,
    set: Set,
    t: f32,
    kind: usize,
    can: bool,
    pot: bool,
    /// Before its eyes, tips up.
    reach: [Reach; 2],
    /// Where the water comes from.
    spout: Cell<Vec3>,
    things: Things,
}

impl Flower {
    pub fn new(corn: bool) -> Self {
        Flower { corn, ..Flower::default() }
    }
    /// So much longer it takes until it takes the pot.
    fn late(&self) -> f32 {
        if self.corn { LONGER } else { 0.0 }
    }
    /// How far it has grown: only when the duck does not look.
    fn grown(&self) -> f32 {
        let t = self.t;
        let up = |from: f32, len: f32| back_out(part(from, from + len, t));
        1.25 * up(TURN + 0.50, 0.28) + 1.95 * up(SIGHS + 0.22, 0.30) + 2.70 * smooth(HIDES + 0.45, PEEPS - 0.10, t) + 1.10 * part(OPENS, OPENS + 0.12, t)
    }
    /// How far its wings are up before its eyes, 0 to 1, and how far the one on the side of the pot has come down again.
    fn hides(&self) -> (f32, f32) {
        let t = self.t;
        let once = |from: f32, to: f32| smooth(from, from + 0.28, t).min(smooth(to + 0.30, to, t));
        let more = if self.corn { once(MORE, TAKES + LONGER - 0.55) } else { 0.0 };
        (once(HIDES, LOOKS).max(more), hold(t - PEEPS, 0.62, 0.12, 0.10).max(if self.corn { hold(t - MORE - 1.45, 0.75, 0.15, 0.12) } else { 0.0 }))
    }
    /// Where the pot stands on the ground.
    fn ground(&self) -> Affine3A {
        let s = self.take.side;
        Affine3A::from_scale_rotation_translation(Vec3::splat(LARGE), Quat::from_rotation_y(-0.45 * s), POT * vec3(s, 1.0, 1.0))
    }
}

/// Turned to the pot by `k`, from there bent down over it by `low`.
fn face_it(p: &mut Pose, s: f32, k: f32, low: f32) {
    p.yaw += (0.50 + 0.20 * low) * s * k;
    p.head += vec3(-0.10 - 0.22 * low, 0.42 * s, -0.05 * s) * k;
    p.lean.x -= 0.30 * low * k;
    p.hips += vec3(0.02 * s, -0.04, -0.06) * low * k;
    p.crane += vec3(0.02 * s, -0.06, 0.08) * low * k;
}

impl Act for Flower {
    fn name(&self) -> &'static str {
        "flower"
    }
    /// The pot stands on one side.
    fn room(&self) -> Room {
        let side = |m: f32| if self.take.side == m { 1.85 } else { Room::default().left };
        Room { left: side(-1.0), right: side(1.0), ..Room::default() }
    }
    /// The pot stands on the ground: it shrinks there.
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt);
        self.things.size() > 0.0
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.take.side == 0.0 {
            self.kind = c.rng.below(toys::FLOWERS);
        }
        if !self.set.ready(c, &mut self.take, 1.65, 1.0) {
            return Flow::Stay;
        }
        let (t, before, s) = self.take.roll(c);
        self.t = t;
        let at = |x: f32| t >= x && before < x;
        let (late, corn) = (self.late(), self.corn);
        // The clock for what comes in the end.
        let e = t - late;
        let p = &mut *c.pose;
        p.curious = smooth(0.4, 0.0, t).max(smooth(END - 0.4, END, e));
        p.face.smile = 0.5;

        // Round it comes, with a pot in its wings and a can in its beak. Later the can goes back there, and then the pot.
        self.pot = fetch(p, if e < AWAY { t } else { AWAY + FETCH - e }, s) || t > 0.6 && e < AWAY;
        self.can = t > 0.5 && t < TURN + FETCH && if t < TURN { true } else { fetch(p, TURN + FETCH - t, -s) };

        // Later the wing beside it holds the pot.
        let one = smooth(TAKES + 0.15, TAKES + 0.45, e) * smooth(AWAY + 0.70, AWAY + 0.55, e);
        let w = &mut p.wing[(s < 0.0) as usize];
        w.raise -= 0.70 * one;
        w.swing += 1.15 * one;

        // Down with the pot; the can is tipped over with the whole head.
        let down = hold(t - DOWN + 0.05, 0.80, 0.25, 0.30);
        face_it(p, s, 0.8 * down, 0.0);
        p.lean.z -= 0.15 * s * down;
        p.lean.x -= 0.08 * down;
        p.squash -= 0.04 * bump(part(DOWN + 0.45, DOWN + 0.75, t));
        let waters = hold(t - POUR + 0.15, TURN - POUR, 0.25, 0.25);
        let tip = self.tip();
        face_it(p, s, waters, 0.0);
        p.head += vec3(0.10, 0.0, -0.42 * s * tip) * waters;
        p.crane.y += 0.05 * waters;
        mien::KEEN.shut().looking(0.5 * s, -0.6).under(p, waters);

        // There is something! It hops, looks at it from very near, holds its breath: not a thing.
        let sees = hold(t - SEES, WAITS - SEES + 0.2, 0.10, 0.25);
        let waits = hold(t - WAITS, SIGHS - WAITS, 0.35, 0.22);
        face_it(p, s, sees.max(waits), waits);
        p.at.y += 0.10 * bump(part(SEES + 0.10, SEES + 0.36, t));
        p.squash += 0.05 * hold(t - SEES - 0.05, 0.35, 0.06, 0.2) - 0.05 * bump(part(SEES + 0.34, SEES + 0.6, t));
        mien::SURPRISED.looking(0.7 * s, -0.7).on(p, sees * smooth(SEES + 0.75, SEES + 0.5, t));
        mien::HAPPY.looking(0.7 * s, -0.7).on(p, sees * smooth(SEES + 0.5, SEES + 0.75, t));
        p.tail.x += wig(t, 6.0, SEES + 0.35, WAITS) * 0.8;
        mien::SURPRISED.shut().looking(0.55 * s, -0.75).on(p, waits);
        let holds = smooth(WAITS + 0.3, WAITS + 0.6, t) * waits;
        p.breath += holds;
        p.cheek = [0.35 * smooth(WAITS + 0.8, SIGHS - 0.15, t) * holds; 2];
        p.life *= 1.0 - holds;
        p.lean.z += 0.006 * osc(t, 11.0) * smooth(WAITS + 0.9, SIGHS - 0.2, t) * holds;

        // It lets go of its breath, and tells us: nothing. Behind it...
        let sighs = hold(t - SIGHS, AGAIN - SIGHS, 0.18, 0.12);
        mien::RESIGNED.on(p, sighs);
        p.squash -= 0.05 * sighs;
        p.head.z += 0.08 * s * sighs;
        for w in &mut p.wing {
            w.raise += 0.38 * hold(t - SIGHS - 0.12, 0.50, 0.12, 0.25);
        }
        // What?
        let again = hold(t - AGAIN, AHA - AGAIN, 0.07, 0.25);
        face_it(p, s, again, 0.0);
        mien::STARTLED.looking(0.6 * s, -0.2 + 0.4 * osc(t - AGAIN - 0.25, 1.6)).on(p, again);
        p.lean.z += 0.10 * s * again;
        p.crane.y += 0.06 * again;
        p.at.y += 0.08 * bump(part(AGAIN + 0.03, AGAIN + 0.25, t));

        // Aha! So that is how it works. Its wings are up before its eyes; under them it cannot stand still.
        let aha = hold(t - AHA, HIDES - AHA + 0.15, 0.15, 0.2);
        mien::SMUG.looking(0.0, 0.1).on(p, aha);
        p.head.z -= 0.10 * s * aha;
        p.squash += 0.04 * bump(part(AHA, AHA + 0.3, t));
        let (blind, peep) = self.hides();
        p.head.x -= 0.30 * blind;
        p.crane.y -= 0.08 * blind;
        p.crane.z -= 0.08 * blind;
        p.yaw += 0.22 * s * blind;
        p.squash -= 0.03 * blind;
        p.tail.x += 0.7 * osc(t, 3.2) * blind * (1.0 - peep);
        p.hips.x += 0.018 * osc(t, 3.2) * blind * (1.0 - peep);
        if blind > 0.5 {
            mien::LAUGH.shut().put(p);
            // Nothing of its eyes sticks out from under the wings.
            for e in &mut p.face.eye {
                e.size -= 0.55 * smooth(0.6, 0.9, blind);
            }
            // One eye looks out over its wing: is there anything?
            let i = (s < 0.0) as usize;
            if peep > 0.3 {
                p.face.eye[i] = mien::SURPRISED.face.eye[i];
                p.face.look = [0.85 * s, 0.0];
            }
        }
        p.head.y += 0.14 * s * peep;

        if corn {
            self.eats(c, at(SNAP), at(SNAP + 1.35));
        } else {
            // Oh... It smells good, too.
            let moved = hold(t - LOOKS, TAKES - LOOKS + 0.2, 0.12, 0.25);
            let smells = hold(t - LOOKS - 0.95, 0.95, 0.25, 0.25);
            face_it(p, s, moved * 0.9, 0.0);
            mien::TOUCHED.looking(0.6 * s, 0.1).on(p, moved);
            p.crane.y += 0.05 * hold(t - LOOKS, 0.8, 0.10, 0.3);
            mien::LAUGH.shut().on(p, smells);
            p.head += vec3(0.10, 0.10 * s, 0.0) * smells;
            p.crane += vec3(0.03 * s, 0.0, 0.03) * smells;
            p.breath += smells;
            if at(LOOKS + 0.35) {
                c.fx.hearts(2, near(c.pose, Node::Head, vec3(-0.35 * s, 0.55, 0.0)), c.rng);
            }
        }

        // Come here, you. Cheek to cheek: this is us.
        let p = &mut *c.pose;
        let takes = hold(e - TAKES, AWAY - TAKES + 0.35, 0.22, 0.3);
        p.lean.z -= 0.10 * s * hold(e - TAKES, 0.45, 0.2, 0.25);
        p.yaw += 0.45 * s * hold(e - TAKES, 0.45, 0.2, 0.25);
        mien::SMILE.on(p, takes);
        let us = hold(e - TAKES - 0.45, AWAY - TAKES - 0.40, 0.25, 0.15);
        p.head.z -= 0.13 * s * us;
        mien::LAUGH.shut().on(p, hold(e - TAKES - 0.60, 0.60, 0.10, 0.10));

        if at(DOWN + 0.52) {
            c.soft.bounce(-0.7);
        }
        if at(TURN + 0.62) || at(SIGHS + 0.35) {
            // The ground has trembled a little.
            c.soft.kick(Node::Tuft, vec3(0.6 * s, 0.5, 0.0));
        }
        if at(OPENS) {
            c.soft.kick(Node::Head, vec3(-0.9 * s, 0.0, 0.0));
            let from = self.ground().transform_point3(vec3(0.0, EARTH + toys::stalk(6.5), 0.0));
            for _ in 0..3 {
                c.fx.pop(Bit::Puff, from.truncate(), c.rng);
            }
        }
        c.score(before, t, SCORE);
        c.score(before, t, if corn { SNACK } else { BLOOMS });
        let (blind, peep) = self.hides();
        self.reach = [1.0, -1.0].map(|m| {
            let low = if m == s { peep } else { 0.0 };
            let on = |x: f32, y: f32, z: f32| Rig::drawn(c.pose, c.soft, vec3(x * m, y, z));
            if t < POUR {
                // On both sides of the pot; the one beside it sets it down.
                let last = if m == s { DOWN + 0.42 } else { DOWN + 0.15 };
                let mut wing = grasp(c, m, 0.31, 0.56, smooth(0.40, 0.55, t) * smooth(last + 0.20, last, t));
                wing.to = wing.to.lerp(POT * vec3(s, 1.0, 1.0) + vec3(-0.24 * s, 0.40, 0.02), smooth(DOWN, DOWN + 0.55, t));
                return wing;
            }
            let to = on(0.25, 1.42 - 0.24 * low, 0.74);
            Reach {
                to,
                along: (to - on(0.44, 1.05 - 0.24 * low, 0.70)).normalize_or(Vec3::Y),
                out: (on(0.34, 1.2, 1.2) - on(0.30, 1.2, 0.6)).normalize_or(Vec3::Z),
                round: blind,
                grip: blind,
            }
        });
        if e > END { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let (t, s, size) = (self.t, self.take.side, self.things.size());
        if self.can {
            // It hangs in the beak, its spout to the side of the pot; it swings a little.
            let turned = if s > 0.0 { 0.0 } else { PI };
            let place = shifted(
                rig.hook(Hook::Beak),
                vec3(0.0, 0.0, -0.03),
                Quat::from_rotation_z(-s * (0.80 * self.tip() - 0.10 * osc(t, 1.4) * smooth(1.4, 1.0, t))) * Quat::from_rotation_y(turned),
            );
            let place = self.things.put(0, sized(place, LARGE * 1.05));
            self.spout.set(place.transform_point3(SPOUT));
            toys::can(rig, &place, cam);
        }
        if !self.pot {
            return;
        }
        // In its wings, or on the ground.
        let e = t - self.late();
        // (It vanishes behind the back: so it has to be in front of the belly before the duck has turned round.)
        let beside = 0.84 * s * smooth(TAKES, TAKES + 0.3, e) * smooth(AWAY + 0.26, AWAY, e);
        let off = vec3(beside, -0.34, 0.40).lerp(vec3(0.0, -0.26, 0.30), if t < POUR { self.reach[(s < 0.0) as usize].grip } else { 0.0 });
        let lap = sized(kept(rig, s, off), LARGE);
        let set = smooth(DOWN, DOWN + 0.55, t) * smooth(TAKES + 0.50, TAKES + 0.10, e);
        let mut place = between(&lap, &self.ground(), set);
        place.translation.z += 0.22 * bump(set);
        let place = sized(place, size);
        let wet = smooth(POUR + 0.55, TURN, t) * smooth(SEES + 3.0, SEES, t).max(0.35);
        toys::pot(rig, &place, wet, cam);

        // The wind of its own haste.
        let grown = self.grown();
        let shake = |from: f32, much: f32| much * osc(t - from, 3.4) * hold(t - from, 1.0, 0.02, 0.9);
        let sway = 0.012 * osc(t, 0.5) + shake(TURN + 0.6, 0.03) + shake(SIGHS + 0.4, 0.05) + shake(OPENS + 0.05, 0.06) + if self.corn { shake(SNAP, 0.10) } else { 0.0 };
        // Caught in the middle of it, it holds still just as it is; one can see how hard that is.
        let (_, peep) = self.hides();
        let caught = hold(t - PEEPS + 0.25, 1.05, 0.22, 0.15);
        let sway = sway + 0.11 * s * caught + 0.006 * osc(t, 13.0) * peep + 0.010 * osc(t, 12.0) * hold(t - OPENS + 0.35, 0.40, 0.1, 0.05);
        let foot = shifted(place, vec3(0.0, EARTH, 0.0), Quat::IDENTITY);
        let (top, fat) = toys::plant(rig, &foot, grown, sway - 0.04 * s * smooth(3.0, 6.0, grown), cam);
        let opens = part(OPENS, OPENS + 0.12, t);
        let pop = back_out(opens) + 0.12 * bump(part(OPENS + 0.10, OPENS + 0.30, t));
        if self.corn {
            if opens > 0.0 {
                let ear = Food::new(0);
                let place = shifted(top, vec3(0.0, 0.17 * pop, 0.0), Quat::from_rotation_x(-0.30));
                ear.draw(rig, &sized(place, 0.85 * pop.max(0.1)), if t < SNAP { 0.0 } else { ear.after(ear.bites()) }, cam);
            }
        } else if fat > 0.0 {
            toys::bloom(rig, &sized(top, fat * lerp(1.0, pop, opens)), self.kind, opens, cam);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        // Where the pot stands.
        let e = self.t - self.late();
        let on = smooth(DOWN + 0.35, DOWN + 0.55, self.t) * smooth(TAKES + 0.30, TAKES + 0.10, e) * self.things.size();
        if on > 0.02 {
            toys::stands(c, cam.at(POT * vec3(self.take.side, 1.0, 1.0)), 0.24 * cam.unit, on);
        }
        // Water falls from the rose of the can into the pot, in drops.
        let runs = hold(self.t - POUR - 0.42, TURN - POUR - 0.62, 0.08, 0.08) * self.things.size();
        if runs < 0.02 {
            return;
        }
        let from = self.spout.get();
        let to = self.ground().transform_point3(vec3(0.0, EARTH, 0.0));
        const FALL: f32 = 0.34;
        for i in 0..16 {
            let own = (i as f32 * 0.618).fract();
            let u = (self.t / FALL + i as f32 / 16.0).fract();
            // Each to its own spot.
            let aim = to + vec3(0.30 * (own - 0.5), 0.0, 0.16 * ((i as f32 * 0.381).fract() - 0.5));
            let q = from.lerp(aim, u) + Vec3::Y * (0.20 * u * (1.0 - u));
            let (mid, r) = (cam.at(q), 0.019 * cam.unit);
            // Longer as they get faster.
            let long = 1.0 + 1.2 * u;
            c.shape(mid, r * long + 2.0, ink(0x5FA8E8, 0.9 * runs), |d| vec2(d.x, d.y / long).length() - r);
        }
    }
}

impl Flower {
    /// How far the can is tipped over.
    fn tip(&self) -> f32 {
        k!(self.t; 1.90 0, 2.30 1, 2.85 1, 3.15 0)
    }
    /// It is corn! Then nothing is left of it. Then it has learnt how that is done.
    fn eats(&self, c: &mut Ctx, snaps: bool, swallows: bool) {
        let (t, s) = (self.t, self.take.side);
        let p = &mut *c.pose;
        let sees = hold(t - LOOKS, SNAP - LOOKS, 0.10, 0.05);
        face_it(p, s, hold(t - LOOKS, MORE - LOOKS - 0.8, 0.12, 0.3), 0.0);
        mien::SURPRISED.looking(0.7 * s, 0.2).on(p, sees);
        mien::CRAVING.looking(0.7 * s, 0.1).on(p, sees * smooth(LOOKS + 0.55, LOOKS + 0.75, t));
        p.head.z -= 0.12 * s * hold(t - LOOKS - 0.55, 0.65, 0.15, 0.15);
        // Back, and there.
        let bite = k!(t - SNAP; -0.34 0, -0.16 -0.4, 0 1, 0.12 1, 0.42 0);
        p.yaw += 0.22 * s * bite;
        p.crane += vec3(0.13 * s, 0.04, 0.06) * bite;
        p.lean.z -= 0.14 * s * bite;
        p.beak = p.beak.max(k!(t - SNAP; -0.30 0, -0.06 1, 0 0.9, 0.04 0));
        let full = hold(t - SNAP, 1.45, 0.03, 0.12);
        if t > SNAP {
            mien::chewing(t).on(p, full);
            p.cheek = [0.85 * full; 2];
            p.squash += 0.02 * osc(t, 2.1) * full;
            p.gulp = part(SNAP + 1.35, SNAP + 1.95, t);
            mien::LAUGH.shut().on(p, hold(t - SNAP - 1.40, 0.55, 0.1, 0.12));
        }
        if snaps {
            c.soft.bounce(-1.4);
            for i in 0..5 {
                c.fx.pop(Bit::Crumb(0xFFD84D), near(c.pose, Node::Beak, vec3(0.05 * (i as f32 - 2.0), 0.0, 0.1)), c.rng);
            }
        }
        if swallows {
            c.soft.kick(Node::Belly, vec3(0.0, 0.5, 0.0));
        }
    }
}
