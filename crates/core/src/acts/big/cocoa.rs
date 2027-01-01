//! Cocoa on a cold day. It leaves something on its beak, and that suits it very well.
//! Now and then the mug does not want to leave the beak at all. But what gentleman goes out without a hat?
use super::{between, fetch, grasp, kept, shifted, sized, Set, Take, Things, FETCH};
use crate::acts::keys::{grin, k, osc, wig};
use crate::acts::{Act, Ctx, Flow};
use crate::canvas::Canvas;
use crate::look;
use crate::mien;
use crate::props::toys;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::soft::Node;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec3, Affine3A, Quat, Vec3};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use crate::synth::Sound::{self, *};

/// It blows on it, twice; dips its beak in; is warm down to its toes; finds what is on its beak; is a gentleman; licks
/// it off; puts the mug away.
const BLOW: [f32; 2] = [2.6, 3.7];
const DRINK: f32 = 5.1;
const GLAD: f32 = 7.4;
const FOUND: f32 = 9.7;
const SIR: f32 = 10.9;
const LICK: f32 = 14.2;
const AWAY: f32 = 15.2;
const END: f32 = 16.4;
/// What is heard (`Ctx::score`): it sniffs; blows; sips, and swallows; is content; a good evening to you; a giggle, and nom.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.45, Pop, 1.3, 0.40), (1.60, Sniff, 1.0, 0.70), (BLOW[0] + 0.36, Puff, 0.95, 0.80), (BLOW[1] + 0.36, Puff, 0.80, 0.90),
    (DRINK + 0.70, SquishOut, 1.55, 0.55), (DRINK + 1.20, SquishOut, 1.65, 0.55), (DRINK + 1.70, SquishOut, 1.75, 0.55), (GLAD + 0.10, Gulp, 0.9, 0.70),
    (GLAD + 0.55, Hum, 1.0, 0.85), (FOUND, Peep, 0.85, 0.70), (SIR + 1.75, Ga, 0.80, 0.50), (LICK - 0.50, Chuckle, 1.05, 0.65),
    (LICK + 0.12, Chew, 1.2, 0.90), (LICK + 0.32, Chew, 1.3, 0.70),
];
/// It holds the mug at its belly, with both wings: so that has to be a big one. (But with its ear it is less than half as
/// wide as the head.)
const LARGE: f32 = 1.8;
/// Seldom: the head comes up, and so does the mug. Meanwhile the film waits, and goes on where it finds the moustache.
/// Seconds since then: it shakes its head; pulls; plop; the mug comes down; it has a hat.
const STUCK: f32 = 7.62;
const SHAKES: f32 = 1.35;
const PULLS: f32 = 2.05;
const PLOP: f32 = 3.05;
const LANDS: f32 = 3.95;
const HAT: f32 = 4.55;
/// What is heard then: something out of a mug; it shakes; it pulls, and pulls; plop; down it comes; how nice.
const WEARS: &[(f32, Sound, f32, f32)] = &[
    (0.00, SquishIn, 1.3, 0.80), (0.92, Muffled, 1.0, 0.70), (SHAKES, Shake, 1.25, 0.70), (PULLS + 0.25, Squeak, 0.85, 0.80), (PULLS + 0.62, Squeak, 1.05, 0.90),
    (PLOP, Pop, 0.65, 0.95), (LANDS - 0.30, Whoosh, 1.2, 0.60), (LANDS, Bonk, 1.25, 0.65), (LANDS + 0.35, Hum, 1.2, 0.80),
];
/// The hat is taken off again, and is a mug.
const OFF: f32 = LICK + 0.40;

#[derive(Default)]
pub struct Cocoa {
    /// The mug will be a hat.
    hat: bool,
    take: Take,
    set: Set,
    t: f32,
    /// Seconds since the mug was stuck.
    stuck: f32,
    reach: [Reach; 2],
    /// The mug is there.
    out: bool,
    /// The steam gives way to its breath, and comes back slowly.
    blown: f32,
    /// Where its beak was drawn: up to there the steam rises.
    beak: Cell<Vec3>,
    things: Things,
}

impl Act for Cocoa {
    fn name(&self) -> &'static str {
        "cocoa"
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !self.set.ready(c, &mut self.take, 1.0, 1.35) {
            return Flow::Stay;
        }
        let (now, before, s) = self.take.roll(c);
        let hat = self.hat;
        let film = |t: f32| if !hat || t < STUCK { t } else if t < STUCK + HAT { STUCK } else { t - STUCK - HAT + FOUND - 0.35 };
        let (t, before) = (film(now), film(before));
        (self.t, self.stuck) = (t, if hat { now - STUCK } else { -9.0 });
        // Until the mug leaves the belly, and when it is there again.
        let u = self.stuck;
        let lap = smooth(0.05, -0.25, u).max(smooth(OFF + 0.15, OFF + 0.38, t));
        let at = |x: f32| t >= x && before < x;
        let p = &mut *c.pose;
        p.curious = smooth(0.4, 0.0, t).max(smooth(END - 0.4, END, t));

        self.out = fetch(p, if t < AWAY { t } else { AWAY + FETCH - t }, s);
        let grip = smooth(0.40, 0.55, t) * smooth(AWAY + 0.70, AWAY + 0.55, t) * lap;
        // One wing keeps the mug; for a while the other one lies behind its back.
        let free = hold(t - SIR, LICK - SIR - 0.45, 0.45, 0.35);

        // What have we here! It smells good, too.
        let down = smooth(0.95, 1.2, t) * smooth(DRINK + 0.1, DRINK - 0.1, t);
        let sniff = k!(t; 1.55 0, 1.95 1, 2.2 1, 2.55 0);
        let snug = hold(t - 1.7, 0.75, 0.12, 0.10);
        p.head.x -= 0.12 * down + 0.08 * sniff;
        p.face.look = [0.0, -0.9 * down];
        p.breath = sniff;
        p.squash += 0.02 * sniff;
        p.tail.x += wig(t, 5.0, 1.05, 1.8) * 0.8;
        p.face.smile = 0.6;

        // Hot! It takes a deep breath, and blows.
        let mut wind = 0.0;
        for (a, long) in BLOW.into_iter().zip([0.45, 0.75]) {
            let u = t - a;
            let (air, blow) = (smooth(0.0, 0.32, u) * smooth(0.36 + long, 0.42, u), hold(u - 0.36, long, 0.06, 0.12));
            p.breath += air;
            p.head.x += 0.16 * hold(u, 0.42, 0.25, 0.14) - 0.05 * blow;
            p.crane.z += 0.05 * blow;
            p.squash += 0.025 * air - 0.02 * blow;
            p.cheek = p.cheek.map(|x| x + 0.58 * air);
            p.beak += 0.15 * blow;
            p.face.smile -= 0.6 * (air + blow).min(1.0);
            for e in &mut p.face.eye {
                e.lower -= 0.35 * blow;
            }
            wind += blow;
        }
        let slow = if wind > self.blown { 0.05 } else { 0.22 };
        glide(&mut self.blown, wind, slow, t - before);

        // Like all ducks: the beak goes in, up to the eyes. They look at us, and then no more: too good.
        let dip = k!(t - DRINK; 0 0, 0.22 -0.28, 0.6 1, 2.15 1, 2.5 0);
        let slurp = hold(t - DRINK - 0.7, 1.45, 0.1, 0.2);
        let sips = osc(t - DRINK, 2.0) * slurp;
        p.head.x -= 0.46 * dip - 0.022 * sips;
        p.crane.y -= 0.05 * dip.max(0.0);
        p.lean.x -= 0.05 * dip;
        p.squash -= 0.03 * dip - 0.012 * sips;
        p.face.look[1] += 0.9 * hold(t - DRINK - 0.4, 0.75, 0.15, 0.1);
        p.cheek = p.cheek.map(|x| x + (0.14 + 0.10 * sips) * slurp);
        p.tail.x += 0.35 * osc(t, 2.0) * slurp;
        let bliss = smooth(DRINK + 0.98, DRINK + 1.12, t) * smooth(FOUND - 0.65, FOUND - 0.78, t);

        // The head comes up, and lets it run down. It shakes with comfort, and has no idea what is on its beak.
        let glad = hold(t - GLAD - 0.1, 1.4, 0.25, 0.5) * smooth(0.3, 0.0, u);
        let shiver = osc(t, 8.0) * hold(t - GLAD - 0.55, 0.95, 0.1, 0.45);
        p.gulp = part(GLAD + 0.05, GLAD + 0.75, now);
        p.head += vec3(0.17 * glad, 0.0, -0.030 * shiver);
        p.lean.z += 0.020 * shiver;
        p.squash += 0.035 * glad;
        p.tail.x += 0.5 * shiver;
        for w in &mut p.wing {
            w.raise += 0.03 * shiver;
        }
        p.face.blush = 0.7 + 0.8 * smooth(GLAD, GLAD + 0.8, t) * smooth(END, AWAY, t);
        p.tail.x += wig(t, 5.0, FOUND - 0.7, FOUND - 0.1) * 0.7;

        // There is something. What is that?
        let sees = hold(t - FOUND, SIR - FOUND, 0.06, 0.1);
        p.face.cross = 2.6 * sees;
        p.face.look[1] -= 0.35 * sees;
        p.head.x -= 0.05 * sees;
        p.crane.y += 0.02 * sees;
        for e in &mut p.face.eye {
            e.size += 0.05 * sees;
        }

        // Oh! It draws itself up, chin high, looks at us from the side; the brows and the moustache twitch, twice.
        // Good evening.
        let sir = hold(t - SIR, LICK - SIR - 0.45, 0.4, 0.2);
        let bow = k!(t - SIR; 1.7 0, 2.05 1, 2.3 1, 2.65 0);
        let twitch = self.twitch().abs();
        p.squash += 0.05 * sir;
        p.crane.y += 0.05 * sir;
        p.head += vec3(0.10 - 0.36 * bow, -0.32 * s * (1.0 - bow), -0.09 * s) * sir;
        p.lean += vec3(0.05 - 0.10 * bow, -0.10 * s, 0.0) * sir;
        p.face.look[0] += 0.75 * s * sir * (1.0 - bow);
        for e in &mut p.face.eye {
            e.upper -= (0.55 - 0.25 * twitch + 1.05 * bow) * sir;
        }
        (p.face.brow, p.face.worry) = (0.9 * sir, 1.1 * twitch - 0.1);
        let w = &mut p.wing[(s > 0.0) as usize];
        w.raise += 0.45 * free;
        w.swing -= 0.55 * free;

        // It cannot keep a straight face. And off it goes: nom.
        let laughs = hold(t - LICK + 0.55, 1.25, 0.1, 0.2);
        let giggle = hold(t - LICK + 0.55, 0.55, 0.08, 0.15);
        grin(p, bliss.max(snug).max(laughs));
        p.squash += 0.03 * giggle * osc(t, 5.5);
        p.face.smile = p.face.smile.max(laughs);
        p.beak += k!(t - LICK; 0 0, 0.08 0.3, 0.18 0, 0.28 0.25, 0.38 0, 0.5 0.12, 0.6 0);
        p.head.x += 0.06 * hold(t - LICK, 0.7, 0.1, 0.3);

        self.reach = [1.0, -1.0].map(|m| grasp(c, m, 0.30, 0.55 + self.toast(), if m == s { grip } else { grip * (1.0 - free) }));
        if hat {
            self.wears(c, u, t);
        }
        if at(DRINK + 0.55) {
            c.soft.bounce(-0.6);
        }
        if at(GLAD + 0.5) {
            c.soft.kick(Node::Belly, vec3(0.0, 0.4, 0.0));
        }
        if at(SIR + 0.1) {
            c.soft.bounce(0.7);
        }
        // (While the mug is stuck, the film waits; then it leaves something out.)
        if hat && (0.0..HAT + 0.1).contains(&u) {
            c.score(u - c.dt * self.take.rate, u, WEARS);
        } else {
            c.score(before, t, SCORE);
        }
        if t > END { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        let (t, s) = (self.t, self.take.side);
        let drunk = smooth(DRINK + 0.35, DRINK + 2.0, t);
        // On its belly, right under the beak; the ear lies in the wing that keeps it.
        let off = vec3(0.0, -0.33 + self.toast(), 0.46).lerp(vec3(0.0, -0.29, 0.30), self.reach[(s < 0.0) as usize].grip * smooth(0.05, -0.25, self.stuck).max(smooth(OFF + 0.15, OFF + 0.38, t)));
        let place = shifted(kept(rig, s, off), Vec3::ZERO, Quat::from_rotation_y(if s > 0.0 { -0.70 } else { PI + 0.70 }));
        if self.out {
            let place = if self.stuck > -0.3 { self.goes(rig, place) } else { place };
            let place = self.things.put(0, sized(place, LARGE));
            // (A hat has been licked out to the last drop: that is how it got stuck.)
            toys::mug(rig, &place, if self.stuck > 0.0 { 0.0 } else { 1.0 - 0.8 * drunk }, &if self.stuck > 0.0 { cam.worn() } else { *cam });
        }
        let beak = rig.hook(Hook::Beak);
        self.beak.set(beak.translation.into());
        // (It is wider than the mug: so it is not there before the beak comes out.)
        let wet = if self.hat { smooth(PLOP, PLOP + 0.08, self.stuck) } else { smooth(DRINK + 2.18, DRINK + 2.32, t) };
        let some = wet * smooth(LICK + 0.36, LICK + 0.06, t);
        if some > 0.02 {
            let place = shifted(beak, vec3(0.03 * self.twitch(), 0.022, 0.0), Quat::from_rotation_z(-0.13 * self.twitch()));
            toys::moustache(rig, &self.things.put(1, sized(place, back_out(some))), cam);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let Some(mug) = self.things.seen[0].get() else { return };
        let rim = mug.transform_point3(vec3(0.0, toys::MUG, 0.0));
        // (The lower half of the beak is a little below its tip, and one of its corners lower still when the head leans.)
        let free = (cam.at(rim).y - cam.at(self.beak.get()).y) / cam.unit - 0.13;
        let dips = hold(self.t - DRINK - 0.2, 2.4, 0.3, 0.4);
        let much = smooth(0.0, -0.3, self.stuck) * smooth(0.95, 1.5, self.t) * smooth(AWAY + 0.1, AWAY - 0.3, self.t) * (1.0 - dips) * (1.0 - 0.4 * part(DRINK, GLAD, self.t)) * self.things.size();
        let much = much * smooth(0.04, 0.12, free);
        if much > 0.02 {
            toys::steam(c, cam, rim, free, self.t, much, self.blown);
        }
    }
}

impl Cocoa {
    pub fn new(hat: bool) -> Self {
        Cocoa { hat, stuck: -9.0, ..Cocoa::default() }
    }
    /// How far it lifts the mug: low before its belly there is room for the steam; up it comes when the duck drinks, and
    /// drinks to you.
    fn toast(&self) -> f32 {
        let steams = smooth(DRINK + 0.35, DRINK - 0.15, self.t);
        0.13 * hold(self.t - DRINK - 0.25, 2.1, 0.3, 0.3) + 0.08 * hold(self.t - SIR - 1.7, 1.1, 0.3, 0.3) - 0.09 * steams
    }
    /// Its moustache goes up on one side, then on the other, and once more.
    fn twitch(&self) -> f32 {
        let u = part(SIR + 0.6, SIR + 1.4, self.t);
        (u * 2.0 * TAU).sin() * hold(u, 1.0, 0.1, 0.1)
    }

    /// The mug is stuck; it gets it off; it is a hat.
    fn wears(&mut self, c: &mut Ctx, u: f32, t: f32) {
        let s = self.take.side;
        let p = &mut *c.pose;
        // What is that? It looks along its beak. It looks at us.
        let sees = hold(u - 0.02, 0.85, 0.10, 0.10);
        mien::SURPRISED.shut().looking(0.0, -0.4).on(p, hold(u + 0.12, 1.02, 0.12, 0.08));
        p.face.cross = 2.2 * sees;
        p.head.y += 0.42 * s * hold(u - 0.02, 0.85, 0.16, 0.14);
        mien::SPEECHLESS.on(p, hold(u - 0.90, 0.50, 0.06, 0.06));
        // Off with you! It will not go.
        let shakes = hold(u - SHAKES, 0.62, 0.08, 0.14);
        let pulls = hold(u - PULLS, PLOP - PULLS + 0.06, 0.22, 0.05);
        mien::TICKLED.shut().on(p, hold(u - SHAKES, PLOP - SHAKES, 0.04, 0.04));
        p.head.y += 0.40 * shakes * osc(u - SHAKES, 4.6);
        p.lean.z += 0.05 * shakes * osc(u - SHAKES - 0.05, 4.6);
        let hard = smooth(PULLS + 0.2, PLOP, u) * pulls;
        p.lean.x += 0.13 * pulls + 0.05 * hard;
        p.head.x -= 0.10 * pulls;
        p.hips.z -= 0.05 * pulls;
        p.squash += 0.05 * hard + 0.012 * hard * osc(u, 12.0);
        for f in &mut p.foot {
            f.pitch += 0.30 * hard;
        }
        // Plop. Where has it gone?
        let back = k!(u - PLOP; 0 0, 0.09 1, 0.34 -0.25, 0.6 0);
        p.lean.x += 0.12 * back;
        p.squash += 0.05 * back;
        p.at.y += 0.10 * bump(part(PLOP, PLOP + 0.28, u));
        let flies = hold(u - PLOP, LANDS - PLOP, 0.05, 0.03);
        mien::SURPRISED.looking(0.0, 0.95).on(p, flies);
        p.head.x += 0.34 * smooth(PLOP + 0.20, PLOP + 0.55, u) * smooth(LANDS + 0.04, LANDS, u);
        for w in &mut p.wing {
            w.raise += 0.85 * hold(u - PLOP, 0.75, 0.11, 0.45);
        }
        // Tock. It looks up without moving: there it is.
        let sits = k!(u - LANDS; 0 0, 0.06 1, 0.24 -0.35, 0.42 0);
        p.squash -= 0.13 * sits;
        p.head.x -= 0.07 * sits;
        mien::TICKLED.shut().on(p, hold(u - LANDS + 0.03, 0.30, 0.03, 0.03));
        mien::SMILE.looking(0.0, 0.95).on(p, hold(u - LANDS - 0.27, HAT - LANDS + 0.10, 0.03, 0.20));
        // Good evening! And it is taken off once more, with a nod.
        p.head.x -= 0.20 * bump(part(OFF - 0.18, OFF + 0.22, t));

        let tugs = smooth(PULLS - 0.15, PULLS + 0.10, u) * smooth(PLOP + 0.10, PLOP, u);
        let greets = if self.hat { hold(t - SIR - 1.45, 1.30, 0.28, 0.28) } else { 0.0 };
        let (p, soft) = (&*c.pose, &*c.soft);
        for (wing, m) in self.reach.iter_mut().zip([1.0, -1.0]) {
            // Around the mug on both sides; later one of them goes up beside the hat: good evening!
            let on = |x: f32, y: f32, z: f32| Rig::drawn(p, soft, vec3(x * m, y, z));
            let (to, from, out, grip) = if m == s && greets > 0.0 {
                (on(0.90, 1.26, 0.15), on(0.92, 0.85, 0.12), on(1.10, 1.30, 1.2), greets)
            } else if tugs > 0.0 {
                (on(0.31, look::JAW.y, 0.74), on(0.70, 0.80, 0.50), on(0.40, look::JAW.y + 0.35, 1.70), tugs)
            } else {
                continue;
            };
            *wing = Reach { to, along: (to - from).normalize_or(Vec3::Y), out: (out - to).normalize_or(Vec3::X * m), round: 0.0, grip };
        }
        if (u - c.dt * self.take.rate..u).contains(&PLOP) {
            c.soft.kick(Node::Head, vec3(0.0, 0.2, -1.2));
            c.soft.bounce(0.8);
        }
        if (u - c.dt * self.take.rate..u).contains(&LANDS) {
            c.soft.bounce(-1.2);
        }
    }
    /// How far its hat is up. (Its wings are too short to lift it: it hops when the head goes down, and again when that comes up.)
    fn lifts(&self) -> f32 {
        let u = self.t - SIR;
        if self.hat { bump(part(1.64, 2.18, u)) + 0.5 * bump(part(2.56, 2.92, u)) } else { 0.0 }
    }
    /// Where the mug is once it is stuck; `lap`: where it was, and will be.
    fn goes(&self, rig: &Rig, lap: Affine3A) -> Affine3A {
        let (u, s) = (self.stuck, self.take.side);
        let ear = Quat::from_rotation_y(if s > 0.0 { 0.0 } else { PI });
        // Its rim is at the root of the beak.
        let (beak, crown) = (rig.hook(Hook::Beak), rig.hook(Hook::Crown));
        let slips = 0.07 * smooth(PULLS + 0.2, PLOP, u) + 0.008 * osc(u, 12.0) * hold(u - PULLS - 0.2, PLOP - PULLS - 0.2, 0.2, 0.02);
        let deep = look::JAW.z + 0.02 + toys::MUG * LARGE + slips - rig.hook_rest(Hook::Beak).z;
        let turned = |place: Affine3A, at: Vec3, lies: f32, over: f32| shifted(place, at, Quat::from_rotation_z(lies) * Quat::from_rotation_x(-over) * ear);
        let on = turned(beak, vec3(0.0, -0.01, deep), 0.0, PI * 0.5);
        if u < PLOP {
            return between(&lap, &on, smooth(-0.30, 0.04, u));
        }
        let k = part(PLOP, LANDS, u);
        let lifts = self.lifts();
        let worn = |over: f32| turned(crown, vec3(0.05 * s * lifts, toys::MUG * LARGE - 0.09 + 0.26 * lifts, 0.02), -(0.13 + 0.22 * lifts) * s, over);
        if k < 1.0 {
            // Head over heels.
            let (a, b) = (turned(beak, vec3(0.0, -0.01, deep), 0.0, lerp(PI * 0.5, 3.0 * PI, k)), worn(lerp(PI * 0.5, 3.0 * PI, k)));
            let mut place = b;
            place.translation = a.translation.lerp(b.translation, smooth(0.0, 0.8, k)) + glam::Vec3A::Y * 4.0 * 0.72 * k * (1.0 - k);
            return place;
        }
        let off = smooth(OFF, OFF + 0.36, self.t);
        let mut place = between(&worn(PI), &lap, off);
        place.translation.z += 0.55 * bump(off);
        place.translation.y += 0.10 * bump(off);
        place
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Pet;
    use crate::rig::{Part, TILT};
    use crate::util::Now;
    use glam::Vec2;
    use std::rc::Rc;

    /// Plays all of it, and looks ten times a second, from when it has come round with the mug until it turns away again.
    fn film(side: f32, look: &mut dyn FnMut(&mut Pet, f32)) {
        let now = Now { unix: 1.77e9, hour: 12, minute: 0, month: 1, day: 20, weekday: 4 };
        let mut p = Pet::new(7, now);
        p.play(Box::new(Cocoa { take: Take { side, rate: 1.0 }, stuck: -9.0, ..Cocoa::default() }), 0.0);
        for i in 1..=(AWAY * 30.0) as i32 {
            let t = i as f32 / 30.0;
            p.tick(1.0 / 30.0, now.later(t as f64));
            if t > 1.1 && i % 3 == 0 {
                look(&mut p, t);
            }
        }
    }
    /// How many pixels a thing is wide.
    fn wide(px: &[[u8; 4]], w: usize) -> usize {
        let on = |x: usize| px.iter().skip(x).step_by(w).any(|p| p[0] > 128);
        (0..w).filter(|x| on(*x)).count()
    }

    #[test]
    fn the_mug_goes_with_its_size() {
        for side in [1.0, -1.0] {
            film(side, &mut |p, t| {
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let head = wide(&p.rig.fronts(w, h, |mat, at, _| [(mat == Part::Skin as u8 && at.y > look::NECK.y) as u8 as f32; 3]), w);
                p.rig.veil(&Rc::from([0u32; 0]));
                // (All that shines about it.)
                let mug = wide(&p.rig.fronts(w, h, |_, _, paint| [paint.is_some_and(|p| p.gloss > 0) as u8 as f32; 3]), w);
                assert!(mug > 40 && mug as f32 <= 0.45 * head as f32, "the mug is {mug} pixels wide, and its head {head}, {t:.1} s");
            });
        }
    }

    #[test]
    fn the_steam_does_not_look_like_tears() {
        for side in [1.0, -1.0] {
            let mut most = 0;
            film(side, &mut |p, t| {
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let at = p.spot - p.corner();
                let mut air = Canvas::new(w, h);
                p.act.air(&mut air, &Cam::new(at.x, at.y, p.unit(), TILT));
                let face = p.rig.fronts(w, h, |mat, at, _| {
                    let eye = Vec2::new((at.x.abs() - look::EYE[0]) / 0.125, (at.y - look::EYE[1]) / 0.145).length() < 1.0;
                    let beak = [Part::BeakTop as u8, Part::BeakLow as u8].contains(&mat);
                    [(mat == Part::Skin as u8 && at.z > 0.0 && eye) as u8 as f32, beak as u8 as f32, 0.0]
                });
                let (mut eyes, mut beak, mut all) = (0, 0, 0);
                for (s, f) in air.px.iter().zip(&face) {
                    let there = (s[3] > 25) as u32;
                    all += there;
                    eyes += there * (f[0] > 128) as u32;
                    beak += there * (f[1] > 128) as u32;
                }
                assert!(eyes == 0 && beak == 0, "{t:.1} s: so many pixels of steam before its eyes: {eyes}, and before its beak: {beak}");
                // While it waits for the cocoa to get cooler there is some.
                most = most.max(all);
            });
            assert!(most > 200, "no steam: {most}");
        }
    }
}
