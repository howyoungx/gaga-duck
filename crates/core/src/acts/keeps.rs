//! What still comes once it is grown, to look at (when: grow/later.rs): six short films. It does all of that
//! in secret, is caught at it, and says that this has always been there.
use super::keys::{gaze, k, osc, wig, wings};
use super::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::fx::{self, Bit};
use crate::grow::{self, later};
use crate::mien;
use crate::mood::{today, Band};
use crate::pet::Ask;
use crate::pose::Pose;
use crate::props::bar;
use crate::props::later::{arrow, fluff, wide, Fluff, TIP};
use crate::props::nest::{thing, Stir, PEA};
use crate::props::{egg, toys};
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound::*;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// It is alone, and has people cut out of cardboard: they pinch it; later on they play rock, paper, scissors, and it wins.
    You(bool),
    /// Alone again: it holds a pea to its beak.
    Peas,
    /// Its ball of fluff, added to so many times.
    Fluff(u32),
    /// It has made this, behind its own back.
    Made(u8),
    /// So many years old: it tries on what it came out of. And which year that is.
    Shell(u32, u32),
    Egg,
}
impl What {
    pub fn thing(self) -> u8 {
        match self {
            What::You(_) => later::YOU,
            What::Peas => 0,
            What::Fluff(_) => later::FLUFF,
            What::Made(no) => no,
            What::Shell(..) => later::SHELL,
            What::Egg => later::EGG,
        }
    }
}

pub struct Keeps {
    what: What,
    /// On which side its corner is, and where in it this has its place. None: it puts that away behind its back.
    side: f32,
    slot: Option<Vec3>,
    /// The time machine shows it: then nothing of it is kept.
    real: bool,
    t: f32,
    /// Somebody has come back: when, and how far it had come. (For the studio: at this second somebody does.)
    caught: Option<f32>,
    comes: f32,
    reach: [Reach; 2],
    /// How large its things are still, cut short.
    left: f32,
    /// It has let go of it: from here on that stands in its corner.
    done: bool,
    /// How much its cheek is drawn out.
    pull: f32,
}

/// Before its belly, where both its wings get to; and before its feet.
const HERE: Vec3 = vec3(0.0, 0.56, 1.02);
/// The cheek that the arrow pinches.
const CHEEK: Vec3 = vec3(0.57, 1.12, 0.46);
/// So far it draws that out; and so large is the arrow then.
const PULLS: Vec3 = vec3(0.25, 0.05, 0.04);
const CUT: f32 = 1.22;
/// The little loop of its secret: pinching, playing, sniffing.
const LOOP: [f32; 3] = [4.4, 5.6, 4.6];
/// Behind its back, and gone.
const BACK: Vec3 = vec3(0.0, 0.55, -0.62);

impl Keeps {
    pub(crate) fn new(what: What, slot: Option<(f32, Vec3)>, real: bool) -> Self {
        Keeps { what, side: slot.map_or(1.0, |s| s.0), slot: slot.map(|s| s.1), real, t: 0.0, caught: None, comes: f32::MAX, reach: Default::default(), left: 1.0, done: false, pull: 0.0 }
    }
    /// A thing on its way into the corner, or behind its back: from there, `u` of the way; and how large it is, `k` before and as it is there after.
    fn away(&self, from: Vec3, u: f32, k: f32) -> (Vec3, f32) {
        let to = self.slot.unwrap_or(BACK);
        (from.lerp(to, smooth(0.0, 1.0, u)) + Vec3::Y * 0.55 * bump(u), lerp(k, if self.slot.is_some() { 1.0 } else { 0.05 }, smooth(0.2, 1.0, u)))
    }
    fn lends(&self, c: &mut Ctx) {
        // (What has no place there, it has not taken from there.)
        c.desk.lent = Some(self.what.thing()).filter(|_| self.slot.is_some());
    }
    /// That is its own now.
    fn gets(&mut self, c: &mut Ctx) {
        self.done = true;
        if self.real {
            later::gets(&mut c.memory.grow, self.what.thing(), today(c.now));
            c.asks.push(Ask::Save);
        }
        c.sound(Thud, 1.9, 0.4);
    }
    fn holds(&mut self, at: Vec3, wide: f32, grip: f32) {
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: at + vec3(wide * m, 0.0, 0.02), along: vec3(-0.35 * m, 0.1, 0.8), out: vec3(0.9 * m, 0.1, 0.4), round: 0.12, grip });
    }
    fn tells(&self, c: &mut Ctx, occasion: &'static str, first: bool) {
        if c.settings.talk && !c.world.typing {
            if first {
                c.say(later::SAYS.iter().find(|s| s.0 == occasion).map_or("", |s| s.1[0]));
            } else {
                grow::tell(c, occasion);
            }
        }
    }

    /// While nobody is there it goes on for ever; it takes note of whoever comes. None: enough of that. Else the seconds since it was caught,
    /// below 0: it was not.
    fn secret(&mut self, c: &mut Ctx) -> Option<f32> {
        if self.caught.is_none() {
            if self.t > self.comes || self.comes == f32::MAX && c.world.quiet < 2.0 {
                self.caught = Some(self.t);
                c.sound(Surprise, 1.15, 0.6);
                c.soft.bounce(1.1);
                c.soft.kick(Node::Tuft, vec3(0.0, 2.5, 0.0));
            } else if self.t > later::LONG || c.night || c.world.hush || c.mood.band() < Band::Calm {
                return None;
            }
        }
        Some(self.caught.map_or(-1.0, |at| self.t - at))
    }

    // ---- people, cut out of cardboard ----

    #[optimize(size)]
    fn you(&mut self, c: &mut Ctx, plays: bool) -> bool {
        let Some(v) = self.secret(c) else { return true };
        if plays && !self.done {
            self.lends(c);
        }
        let s = self.side;
        // Where it was when it was caught, there it stays for a moment.
        let u = self.u();
        let on = smooth(0.42, 0.30, v);
        let p = &mut *c.pose;
        p.curious = 0.0;
        if plays {
            self.plays(p, u, on);
        } else {
            self.pinched(p, u, on);
            // Its flesh hangs on the arrow, as on a finger. (If there is no finger there.)
            let pulls = self.pull > 0.02 && v < 0.34;
            if c.hand.hold.is_none() {
                if pulls && c.soft.held().is_none() {
                    c.soft.grab(Region::CheekL, vec3(0.585, 1.10, 0.30), vec3(0.86, 0.0, 0.51));
                } else if !pulls && c.soft.held().is_some() {
                    c.soft.let_go(Vec3::ZERO);
                }
                if let Some(q) = c.soft.held() {
                    (q.pull.x, q.reach) = (PULLS * self.pull - q.out * q.dent, 0.5);
                    (q.far, q.led) = (0.6 * self.pull, 1.0);
                }
            }
        }
        if v < 0.0 {
            return false;
        }
        c.score(v - c.dt, v, &[(0.40, Whoosh, 1.5, 0.5), (0.52, Bonk, 1.5, 0.3), (1.15, Hum, 1.4, 0.45), (2.05, Hum, 1.6, 0.45), (3.55, Sigh, 1.1, 0.5), (4.75, Whoosh, 1.4, 0.3), (5.9, Chuckle, 1.1, 0.4)]);
        for at in [1.2, 1.7, 2.2] {
            if v >= at && v - c.dt < at {
                c.fx.pop(Bit::Note, vec2(-0.85, 1.35), c.rng);
            }
        }
        if v >= 1.05 && v - c.dt < 1.05 {
            self.tells(c, "later.you", !c.memory.grow.has(later::YOU));
        }
        if v >= 5.45 && !self.done {
            self.gets(c);
        }
        let p = &mut *c.pose;
        // Oh. You.
        let stares = smooth(0.0, 0.05, v) * smooth(0.50, 0.38, v);
        mien::STARTLED.looking(0.0, 0.0).on(p, stares);
        p.squash += 0.05 * stares;
        // Both wings on its back, and a very interesting ceiling.
        let hides = smooth(0.34, 0.50, v) * smooth(3.75, 3.50, v);
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (lerp(w.raise, 0.35, hides), lerp(w.swing, -1.0, hides)));
        let glance = hold(v - 2.30, 0.55, 0.06, 0.08);
        let mut whistles = mien::CALM.looking(-0.75 + 0.75 * glance, 0.9 * (1.0 - glance));
        (whistles.beak, whistles.face.purse, whistles.face.smile) = (0.16, 0.9, 0.1);
        whistles.on(p, hides);
        p.head += vec3(0.24 * (1.0 - glance), -0.40, 0.10 + 0.04 * osc(v, 1.1)) * hides;
        p.lean.z += 0.05 * osc(v, 0.55) * hides;
        p.hips.x += 0.03 * osc(v, 1.1) * hides;
        // Three seconds. They do not go away. All right.
        let gives = smooth(3.45, 3.70, v) * smooth(4.95, 4.70, v);
        mien::RESIGNED.on(p, gives);
        p.head.x -= 0.12 * gives;
        p.squash -= 0.04 * bump(part(3.5, 4.0, v));
        let shows = smooth(3.70, 3.95, v) * smooth(4.95, 4.75, v);
        p.wing[0].raise += 1.0 * shows;
        p.wing[0].swing += 0.7 * shows;
        let smug = smooth(5.4, 5.7, v);
        mien::SMUG.looking(0.8 * s, -0.2).on(p, smug);
        p.tail.x += wig(v, 6.0, 5.6, 6.4);
        self.reach[0] = Reach { to: self.arrow().transform_point3(vec3(0.02, 0.16, 0.0)), along: vec3(0.6, 0.6, 0.4), out: vec3(0.3, 0.0, 1.0), round: 0.1, grip: if v < 0.45 && !plays { 1.0 } else { shows } };
        v > 6.6
    }
    /// How far it is in the loop of its secret; caught, it stands still there.
    fn u(&self) -> f32 {
        let i = match self.what {
            What::You(plays) => plays as usize,
            _ => 2,
        };
        self.caught.unwrap_or(self.t) % LOOP[i]
    }
    /// It pinches its own cheek with the arrow, and thinks about how that was.
    fn pinched(&mut self, p: &mut Pose, u: f32, on: f32) {
        let tugs = k!(u; 0.75 0, 1.05 0.7, 1.20 0.55, 1.50 1, 1.65 0.85, 1.95 1.25, 2.02 0);
        self.pull = tugs;
        let on = on * smooth(0.0, 0.3, self.t);
        mien::PINCHED.on(p, on * smooth(0.65, 0.85, u) * smooth(2.10, 2.00, u));
        p.lean.z -= 0.07 * tugs * on;
        p.head.z -= 0.10 * tugs * on;
        // Not bad. Yes. Yes, that is how they do it.
        let thinks = smooth(2.15, 2.40, u) * smooth(4.3, 4.0, u) * on;
        mien::SQUINT.looking(0.75, -0.1).on(p, 0.4 * thinks);
        mien::SMUG.looking(0.85, 0.1).on(p, thinks);
        p.head.x -= 0.20 * (bump(part(2.7, 3.0, u)) + bump(part(3.15, 3.45, u))) * on;
        p.head.y += 0.14 * thinks;
        gaze(p, vec2(0.85, 0.0) * on, Vec2::ZERO);
        self.reach[0] = Reach { to: self.arrow().transform_point3(vec3(0.02, 0.16, 0.0)), along: vec3(-0.2, 0.8, 0.5), out: vec3(0.8, 0.0, 0.6), round: 0.15, grip: on };
    }
    /// Rock, paper, scissors with somebody who never moves.
    fn plays(&self, p: &mut Pose, u: f32, on: f32) {
        let (s, near) = (-self.side, usize::from(self.side > 0.0));
        let on = on * smooth(0.0, 0.4, self.t);
        let turns = smooth(0.0, 0.3, u) * smooth(5.5, 5.2, u) * on;
        p.yaw += 0.55 * s * turns;
        gaze(p, vec2(0.8 * s, -0.1) * turns, vec2(0.2 * s, 0.0) * turns);
        // One, two, three!
        let beats = bump(part(0.45, 0.80, u)) + bump(part(0.85, 1.20, u)) + bump(part(1.25, 1.55, u));
        let throws = back_out((u - 1.55) / 0.15) * smooth(2.75, 2.55, u);
        mien::KEEN.looking(0.8 * s, 0.0).on(p, smooth(0.3, 0.5, u) * smooth(2.3, 2.1, u) * on);
        p.wing[near].raise += (0.9 * beats + 1.15 * throws) * on;
        p.wing[near].swing += (0.4 * beats + 0.9 * throws) * on;
        p.squash -= 0.05 * beats * on;
        p.lean.z -= 0.12 * s * throws * on;
        // It bends down to see what the other one has. An arrow. Ha!
        let looks = hold(u - 1.95, 0.70, 0.15, 0.12) * on;
        p.lean.x -= 0.18 * looks;
        p.head.z += 0.18 * s * looks;
        let wins = smooth(2.65, 2.75, u) * smooth(4.25, 3.95, u) * on;
        mien::LAUGH.on(p, wins);
        p.wing.iter_mut().for_each(|w| w.raise += 1.1 * wins);
        p.at.y += 0.16 * (bump(part(2.75, 3.05, u)) + bump(part(3.12, 3.42, u)) + bump(part(3.50, 3.80, u))) * on;
        // No hard feelings.
        let pats = smooth(4.25, 4.45, u) * smooth(5.45, 5.25, u) * on;
        mien::SMUG.looking(0.8 * s, 0.0).on(p, pats);
        p.wing[near].raise += (0.95 + 0.25 * osc(u, 2.4)) * pats;
        p.wing[near].swing += 0.5 * pats;
    }
    /// Where the cardboard is. (Its own axes: at the lower end of its stick.)
    fn arrow(&self) -> Affine3A {
        let v = self.caught.map_or(-1.0, |at| self.t - at);
        let u = self.u();
        let put = |at: Vec3, turn: f32, k: f32| Affine3A::from_scale_rotation_translation(Vec3::splat(k.max(1e-3)), Quat::from_rotation_z(turn), at);
        // By its tip, turned so far.
        let tip = |at: Vec3, turn: f32| (at - Quat::from_rotation_z(turn) * TIP * CUT, turn);
        let from = if self.what == What::You(true) {
            let x = -self.side;
            let pats = (osc(u, 2.4) * 0.10) * smooth(4.25, 4.45, u) * smooth(5.45, 5.25, u);
            (vec3(1.12 * x, 0.0, 0.22), 0.05 * x + pats)
        } else {
            let there = smooth(0.25, 0.65, u) * smooth(3.0, 2.2, u);
            let nods = 0.05 * osc(u, 1.2) * (1.0 - there);
            let at = CHEEK + PULLS * self.pull + vec3(0.20, 0.06, 0.10) * (1.0 - there);
            tip(at, 0.22 + nods - 0.10 * self.pull)
        };
        // Upside down on its back: the stick looks out over its head.
        let hid = tip(vec3(0.10, 1.32, -0.62), 2.93 + 0.07 * osc(v, 1.1));
        let shown = (vec3(0.80, 0.72, 0.62), -0.12);
        let mix = |a: (Vec3, f32), b: (Vec3, f32), k: f32| (a.0.lerp(b.0, k), lerp(a.1, b.1, k));
        // (Round its side, not through it.)
        let round = |k: f32| vec3(0.55, 0.25, 0.0) * bump(k);
        let (a, b) = (smooth(0.36, 0.54, v), smooth(3.60, 3.92, v));
        let mut o = mix(from, hid, a);
        o.0 += round(a);
        o = mix(o, shown, b);
        o.0 += round(b);
        let u = part(4.80, 5.45, v);
        let (at, k) = if u > 0.0 { self.away(o.0, u, CUT / 0.40) } else { (o.0, CUT / 0.40) };
        put(at, o.1 * (1.0 - u) + TAU * smooth(0.0, 1.0, u) * -self.side * f32::from(u > 0.0 && u < 1.0), 0.40 * k * smooth(0.0, 0.25, self.t))
    }

    // ---- a pea ----

    #[optimize(size)]
    fn peas(&mut self, c: &mut Ctx) -> bool {
        let Some(v) = self.secret(c) else { return true };
        let (t, s, near) = (self.t, self.side, usize::from(self.side < 0.0));
        let back = v > 2.35;
        if t > TAKES && !back {
            self.lends(c);
        }
        if v >= 0.0 {
            c.score(v - c.dt, v, &[(2.35, Tick, 1.9, 0.7), (2.9, Ga, 1.1, 0.4)]);
            if back && !self.done {
                self.done = true;
                c.desk.knocks = Some(0);
                if self.real {
                    c.memory.grow.late[1] = today(c.now);
                    c.asks.push(Ask::Save);
                }
            }
            if v >= 2.75 && v - c.dt < 2.75 {
                self.tells(c, "nest.counts", true);
            }
        }
        let u = self.u();
        let p = &mut *c.pose;
        p.curious = 0.0;
        // Nobody there? Nobody there.
        let about = hold(t, 1.45, 0.15, 0.2);
        let looks = k!(t; 0.1 0, 0.35 1, 0.65 1, 0.90 -1, 1.2 -1, 1.5 0);
        mien::CURIOUS.looking(looks, 0.0).on(p, about);
        p.head.y += 0.5 * looks;
        let takes = hold(t - 1.35, 1.0, 0.25, 0.3);
        p.yaw += 0.5 * s * takes;
        p.at.x += 0.12 * s * takes;
        p.wing[near].raise += 1.25 * takes;
        p.wing[near].swing += 0.4 * takes;
        mien::KEEN.looking(0.9 * s, -0.1).on(p, takes);
        // There it is, at the tip of its beak. Only smelling. Only holding it there. Its beak opens a little; no.
        let has = smooth(TAKES + 0.45, TAKES + 0.75, t);
        let opens = hold(u - 1.6, 1.0, 0.45, 0.10);
        let asleep = has * if v < 0.0 { 1.0 } else { smooth(0.9, 0.5, v) };
        mien::BLISS.on(p, has * smooth(2.6, 2.3, v));
        p.head.x += (0.18 + 0.05 * osc(t, 0.5)) * has * smooth(2.6, 2.3, v);
        p.head.y += 0.10 * osc(t, 0.25) * asleep;
        p.beak = lerp(p.beak, 0.12 + 0.55 * opens, has * smooth(2.4, 2.1, v));
        p.head.y += 0.22 * osc(u, 3.0) * hold(u - 2.65, 0.7, 0.08, 0.2) * asleep;
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise += (0.45 + 0.05 * osc(t + i as f32, 0.5)) * asleep;
            w.swing += 0.6 * asleep;
        }
        if v < 0.0 {
            return false;
        }
        // One eye, and only that. (The one on the side of the jar stays shut: that one has seen nothing.)
        let peeks = smooth(0.25, 0.32, v) * smooth(2.7, 2.5, v);
        if peeks > 0.0 {
            let e = &mut p.face.eye[1 - near];
            *e = crate::face::Eye { upper: 0.1 + 0.75 * peeks, lower: 0.8, ..crate::face::Eye::OPEN };
            p.face.look = [k!(v; 0.3 0, 1.0 0, 1.2 0.7, 1.9 0.7, 2.1 0) * s, 0.0];
        }
        let returns = hold(v - 0.95, 1.7, 0.3, 0.3);
        p.yaw += 0.42 * s * returns;
        p.wing[near].raise += 1.15 * returns;
        p.wing[near].swing += 0.4 * returns;
        // One, two, three. All there.
        let counts = smooth(2.6, 2.8, v) * smooth(4.9, 4.6, v);
        mien::SMUG.looking(0.7 * s, 0.1).on(p, counts);
        p.head.x -= 0.16 * (bump(part(3.0, 3.25, v)) + bump(part(3.4, 3.65, v)) + bump(part(3.8, 4.05, v))) * counts;
        p.head.y += 0.25 * s * counts;
        v > 5.0
    }
    fn pea(&self, rig: &Rig) -> Option<(Vec3, f32)> {
        let v = self.caught.map_or(-1.0, |at| self.t - at);
        let jar = self.slot? + Vec3::Y * 0.26;
        let beak = rig.hook(Hook::Beak).transform_point3(vec3(0.0, 0.02, 0.07));
        let way = |u: f32, high: f32| (jar.lerp(beak, smooth(0.0, 1.0, u)) + Vec3::Y * high * bump(u), lerp(PEA, 0.95, u));
        let u = if v < 0.0 { part(TAKES, TAKES + 0.55, self.t) } else { 1.0 - part(1.0, 2.35, v) };
        (self.t > TAKES && v < 2.35).then(|| way(u, if v < 0.0 { 0.45 } else { 0.20 }))
    }

    // ---- its little brother ----

    /// When the fluff is a ball, it gets its eyes, it is shown to them, it goes to its corner.
    #[optimize(size)]
    fn fluffs(&mut self, c: &mut Ctx, rings: u32) -> bool {
        let (t, w, s) = (self.t, self.w(), self.side);
        let first = rings == 1;
        if !first && !self.done {
            self.lends(c);
        }
        let shakes: f32 = SHAKES.iter().map(|a| hold(t - a, 0.30, 0.10, 0.14)).sum();
        for (i, at) in SHAKES.into_iter().enumerate() {
            if c.at(at) {
                c.sound(Shake, 1.2 + 0.1 * i as f32, 0.55);
                for x in [-0.9, -0.5, 0.95] {
                    c.fx.pop(Bit::Feather, vec2(x, 0.8 + 0.3 * i as f32), c.rng);
                }
            }
        }
        c.score(t - c.dt, t, &[(1.62, Plop, 1.6, 0.5), (1.66, SquishIn, 1.4, 0.4)]);
        c.score(w - c.dt, w, &[(4.55, Ga, 1.2, 0.5), (6.15, Whoosh, 1.4, 0.3)]);
        if first {
            c.score(t - c.dt, t, &[(2.1, SquishOut, 1.3, 0.3), (2.4, SquishIn, 1.5, 0.3), (EYES[0], Pop, 1.6, 0.5), (EYES[1], Pop, 1.3, 0.5), (4.1, Squeak, 1.5, 0.3)]);
        }
        if w >= 4.75 && w - c.dt < 4.75 {
            self.tells(c, "later.fluff", rings == 1);
        }
        if w >= 6.8 && !self.done {
            if self.real {
                c.memory.grow.came[1] = rings;
            }
            self.gets(c);
        }
        let ball = self.ball();
        let p = &mut *c.pose;
        p.curious = 0.0;
        mien::TICKLED.on(p, shakes);
        p.head.y += 0.36 * osc(t, 6.0) * shakes;
        p.lean.y += 0.18 * osc(t - 0.03, 6.0) * shakes;
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            p.wing[i].raise += (0.5 + 0.3 * m * osc(t, 7.0)) * shakes;
        }
        p.tail.x += osc(t, 6.0) * shakes;
        // Has anybody seen that? It rolls it in its wings all the while.
        let holds = smooth(1.45, 1.65, t) * smooth(6.45, 6.20, w);
        let kneads = if first { hold(t - 1.9, 1.0, 0.1, 0.2) } else { 0.0 };
        mien::CURIOUS.looking(k!(t; 1.70 0, 1.85 1, 2.15 1, 2.35 -1, 2.7 -1, 2.85 0), 0.1).on(p, kneads);
        p.head.y += 0.35 * k!(t; 1.70 0, 1.85 1, 2.15 1, 2.35 -1, 2.7 -1, 2.85 0) * kneads;
        let sees = holds * (1.0 - kneads) * smooth(4.45, 4.25, w);
        mien::KEEN.looking(0.0, -0.95).on(p, sees);
        p.head.x -= 0.22 * sees;
        p.lean.x -= 0.05 * sees;
        // No. That eye a little lower. Now it is right.
        let tilts = hold(w - 3.55, 0.95, 0.15, 0.2);
        p.head.z += 0.22 * tilts;
        // May I introduce: cheek to cheek.
        let shows = smooth(4.35, 4.60, w) * smooth(6.25, 6.05, w);
        mien::SMUG.looking(0.15, 0.1).on(p, shows);
        p.head.z -= 0.14 * shows;
        p.head.y += 0.10 * shows;
        // (It speaks for it: from the corner of its beak, and looks elsewhere.)
        let speaks = hold(w - 4.75, 1.0, 0.1, 0.2);
        p.face.look[0] -= 0.9 * speaks;
        p.face.wry += 0.7 * speaks;
        p.beak = p.beak.max(0.28 * speaks * osc(w, 3.4).abs());
        let after = smooth(6.4, 6.7, w);
        mien::SMUG.looking(0.8 * s, -0.2).on(p, after);
        p.yaw += 0.35 * s * after * smooth(7.6, 7.3, w);
        p.tail.x += wig(w, 6.0, 6.8, 7.5);
        let r = wide(rings as f32) * SCENE;
        let nudge = vec3(0.10, 0.05, 0.0) * hold(w - 3.75, 0.5, 0.12, 0.12);
        self.holds(ball + Vec3::Y * r, 0.86 * r, holds);
        self.reach[0].to += vec3(0.0, 0.05, 0.0) * osc(t, 2.6) * kneads;
        self.reach[1].to += vec3(0.0, -0.05, 0.0) * osc(t, 2.6) * kneads + nudge + Vec3::Z * r * 0.6 * hold(w - 3.75, 0.5, 0.12, 0.12);
        w > 7.7
    }
    /// The same time in the film of the first one: later on it does not have to look for its eyes any more.
    fn w(&self) -> f32 {
        if self.what == What::Fluff(1) || self.t < 2.0 { self.t } else { self.t + 1.55 }
    }
    /// Where the ball lies.
    fn ball(&self) -> Vec3 {
        let (t, w) = (self.t, self.w());
        let falls = part(1.05, 1.60, t);
        // (However large it is, it does not hide its beak.)
        let What::Fluff(rings) = self.what else { return HERE };
        let here = HERE.with_y(0.68 - wide(rings as f32) * SCENE);
        let from = if rings == 1 { vec3(0.30, 1.75, 0.55) } else { here };
        let at = from.lerp(here, falls) + Vec3::Y * 0.12 * bump(falls);
        let shown = smooth(4.30, 4.60, w);
        at.lerp(vec3(0.64, 0.98 - wide(rings as f32) * SCENE, 0.86), shown) + Vec3::Y * 0.02 * osc(w, 1.2) * shown
    }
    fn draws_fluff(&self, rig: &mut Rig, rings: u32, cam: &Cam) {
        let (t, w) = (self.t, self.w());
        if self.done {
            return;
        }
        let grows = back_out((t - 1.60) / 0.30);
        let (mut f, mut k) = (Fluff { rings: rings as f32, eyes: [1.0; 2], askew: 1.0, squash: 1.0 }, SCENE);
        if rings == 1 {
            f.eyes = EYES.map(|at| back_out((t - at) / 0.18));
            f.askew = smooth(3.80, 4.10, t);
            // A wisp at first, and rolled and rolled.
            k *= k!(t; 1.0 0.55, 1.6 0.7, 2.9 1);
            f.squash = 1.0 + 0.22 * osc(t, 2.6) * hold(t - 1.6, 1.3, 0.1, 0.3) - 0.3 * bump(part(1.6, 1.85, t));
        } else {
            f.rings = rings as f32 - 1.0 + grows;
            f.squash = 1.0 - 0.35 * bump(part(1.58, 1.90, t));
            // Out of its corner it comes by itself, while it is being shaken upon.
            let u = 1.0 - part(0.0, 0.7, t);
            if u > 0.0 {
                let (at, k) = self.away(self.ball(), u, SCENE);
                return fluff(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(k * self.left), Quat::IDENTITY, at), &f, cam);
            }
        }
        if t < 1.05 && rings == 1 {
            return;
        }
        let u = part(6.15, 6.80, w);
        let (at, size) = if u > 0.0 { self.away(self.ball(), u, k) } else { (self.ball(), k) };
        let turn = Quat::from_rotation_z(-self.side * TAU * smooth(0.0, 1.0, u) - 0.14 * smooth(4.3, 4.6, w) * (1.0 - u));
        fluff(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size * self.left), turn, at), &f, cam);
    }

    // ---- what it has made ----

    #[optimize(size)]
    fn makes(&mut self, c: &mut Ctx, no: u8) -> bool {
        let (t, s, near) = (self.t, self.side, usize::from(self.side < 0.0));
        for (i, at) in BLOWS.into_iter().enumerate() {
            if c.at(at) {
                c.sound([Bonk, Tick, Bonk, Crunch, Tick, Bonk, Squeak][i], [1.5, 1.2, 1.7, 1.1, 1.5, 1.3, 1.2][i], 0.55);
                c.soft.bounce(-0.8);
                for x in [-0.5, 0.0, 0.5] {
                    c.fx.pop(Bit::Crumb([0xE9C48B, 0xC98F58][i % 2]), vec2(x + 0.1 * s, 1.15), c.rng);
                }
            }
        }
        c.score(t - c.dt, t, &[(0.15, Hum, 1.2, 0.3), (4.62, Ga, 1.2, 0.5), (5.35, Slide, 1.6, 0.35), (6.55, Hum, 1.5, 0.45), (7.4, Hum, 1.7, 0.45), (8.95, Tick, 1.3, 0.5)]);
        if t >= 6.0 && !self.done {
            self.gets(c);
        }
        for at in [6.6, 7.1, 8.3] {
            if c.at(at) {
                c.fx.pop(Bit::Note, vec2(-1.05 * s, 1.35), c.rng);
            }
        }
        if c.at(6.75) {
            let first = c.memory.grow.own.iter().filter(|k| (18..24).contains(*k)).count() < 2;
            self.tells(c, "later.made", first);
        }
        if c.at(FALLS) {
            // The glue is not dry yet.
            c.desk.knocks = Some(no).filter(|_| self.slot.is_some());
            if self.slot.is_some() {
                c.sound(Bonk, 1.8, 0.4);
            }
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        let turned = smooth(0.10, 0.50, t) * smooth(4.40, 4.02, t);
        p.yaw += 0.94 * PI * s * turned;
        // Over its shoulder: nothing to see here.
        let checks = hold(t - 2.15, 0.65, 0.12, 0.12);
        p.head.y -= 0.75 * s * checks;
        mien::SQUINT.looking(-0.9 * s, 0.1).on(p, checks);
        let works = turned * (1.0 - checks);
        let hits: f32 = BLOWS.iter().map(|a| bump(part(a - 0.16, a + 0.16, t))).sum();
        for (i, w) in p.wing.iter_mut().enumerate() {
            let up: f32 = BLOWS.iter().enumerate().filter(|(k, _)| k % 2 == i).map(|(_, a)| k(t - a)).sum();
            w.raise += (0.5 + 1.4 * up) * works;
            w.swing += 0.8 * works;
        }
        p.lean.x -= (0.10 + 0.08 * hits) * works;
        p.tail.x += 0.7 * osc(t, 3.0) * works;
        // Done. It looks at it, blows the dust off; and pushes it over there as if it was in its way.
        let shows = smooth(4.30, 4.55, t) * smooth(5.40, 5.15, t);
        mien::TOUCHED.looking(0.0, -0.7).on(p, shows);
        p.head.x -= 0.16 * shows;
        self.holds(HERE + vec3(0.0, 0.04, 0.0), 0.24, smooth(4.2, 4.4, t) * smooth(5.45, 5.30, t));
        let push = hold(t - 5.35, 0.65, 0.15, 0.25);
        p.wing[near].raise += 1.2 * push;
        p.wing[near].swing += 0.5 * push;
        p.lean.z -= 0.10 * s * push;
        // Two steps away from it, and it whistles.
        let gone = smooth(6.05, 6.45, t) * smooth(9.9, 9.6, t);
        p.at.x -= 0.22 * s * gone;
        p.at.y += 0.05 * (bump(part(6.05, 6.25, t)) + bump(part(6.25, 6.45, t)));
        let glance = hold(t - FALLS - 0.12, 0.55, 0.05, 0.08);
        let mut whistles = mien::CALM.looking(-0.85 * s + 1.7 * s * glance, 0.85 - 1.4 * glance);
        (whistles.beak, whistles.face.purse, whistles.face.smile) = (0.16 * (1.0 - glance), 0.9 * (1.0 - glance), 0.1);
        whistles.on(p, gone);
        p.head += vec3(0.18, -0.45 * s, 0.05 * osc(t, 1.1)) * gone * (1.0 - 0.6 * glance);
        p.wing.iter_mut().for_each(|w| w.swing -= 0.9 * gone * (1.0 - glance));
        // Without looking, with one wing: that belongs there.
        let mends = hold(t - FALLS - 1.42, 0.65, 0.18, 0.2);
        p.wing[near].raise += 1.35 * mends;
        p.wing[near].swing += 1.4 * mends;
        p.lean.z -= 0.09 * s * mends;
        t > 10.0
    }

    // ---- its shell ----

    #[optimize(size)]
    fn shell(&mut self, c: &mut Ctx, n: u32, year: u32) -> bool {
        let t = self.t;
        if t < 8.1 {
            self.lends(c);
        }
        c.score(t - c.dt, t, &[
            (0.30, Slide, 1.4, 0.35), (0.95, Tick, 1.0, 0.5), (1.15, Proud, 1.2, 0.5), (1.95, SquishIn, 1.2, 0.5), (2.20, Squeak, 1.2, 0.35), (2.45, Squeak, 1.4, 0.35), (2.80, Pop, 1.2, 0.5), (3.25, SquishIn, 1.1, 0.5),
            (3.50, Squeak, 1.5, 0.35), (3.85, Pop, 1.0, 0.5), (4.75, Whoosh, 1.4, 0.35), (5.32, Tick, 1.5, 0.6), (8.0, Tick, 1.2, 0.3),
        ]);
        if c.at(5.32) {
            c.soft.kick(Node::Tuft, vec3(0.0, -2.5, 0.5));
            if self.real {
                c.memory.grow.late[0] = c.memory.grow.late[0].max(year);
                c.asks.push(Ask::Save);
            }
        }
        if c.at(6.35) {
            self.tells(c, "later.shell", n == 1);
        }
        let p = &mut *c.pose;
        p.curious = 0.0;
        let brings = hold(t, 1.0, 0.2, 0.25);
        mien::KEEN.looking(0.0, -0.8).on(p, brings);
        p.head.x -= 0.2 * smooth(0.4, 0.9, t) * smooth(1.3, 1.1, t);
        // That is where it came from! In it goes.
        mien::HAPPY.on(p, hold(t - 1.05, 0.75, 0.12, 0.2));
        p.wing.iter_mut().for_each(|w| w.raise += 0.7 * hold(t - 1.05, 0.6, 0.12, 0.2));
        let stand = self.cup();
        for (i, from) in [(0usize, 1.65f32), (1, 2.95)] {
            let m = [1.0, -1.0][i];
            let u = t - from;
            let lifts = smooth(0.0, 0.25, u) * smooth(1.25, 1.02, u);
            let inside = smooth(0.18, 0.34, u) * smooth(1.05, 0.95, u);
            // Full. (It presses twice. Full.)
            let press = bump(part(0.45, 0.70, u)) + bump(part(0.70, 0.95, u));
            p.foot[i].at += vec3(stand.x - 0.27 * m, 0.42 - 0.17 * inside - 0.04 * press, stand.z - 0.30) * lifts;
            p.foot[i].pitch += 0.75 * lifts;
            p.lean.z += 0.10 * m * lifts;
            p.lean.x -= 0.10 * press * lifts;
            p.squash -= 0.05 * press;
            for (j, w) in p.wing.iter_mut().enumerate() {
                w.raise += (0.55 + 0.25 * osc(u + 0.2 * j as f32, 3.0)) * lifts;
            }
            mien::TICKLED.on(p, press * lifts);
            mien::KEEN.looking(0.0, -1.0).on(p, lifts * (1.0 - press.min(1.0)));
        }
        // It looks at the shell. It looks at you. It looks at the shell.
        let thinks = smooth(4.15, 4.30, t) * smooth(4.95, 4.75, t);
        mien::SPEECHLESS.looking(0.0, k!(t; 4.2 -1, 4.42 -1, 4.5 0, 4.62 0)).on(p, thinks);
        p.head.x -= 0.18 * k!(t; 4.15 0, 4.3 1, 4.42 1, 4.5 0);
        let picks = hold(t - 4.65, 0.75, 0.15, 0.15);
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 1.6 * picks * smooth(4.7, 5.2, t), w.swing + 0.8 * picks));
        // It fits.
        let wears = smooth(5.30, 5.45, t) * smooth(7.55, 7.30, t);
        if n == 1 {
            mien::SMUG.looking(0.0, k!(t; 5.4 1, 5.8 1, 6.0 0)).on(p, wears);
            p.head.x += 0.10 * wears;
            p.squash += 0.03 * wears;
            p.head.y += 0.22 * osc(t - 6.2, 0.5) * wears * smooth(6.2, 6.5, t);
        } else {
            // On one of its toes, that is. It holds that up for everybody to see.
            let up = smooth(4.95, 5.25, t) * smooth(7.55, 7.35, t);
            p.foot[0].at += vec3(0.06, 0.26, 0.24) * up;
            p.foot[0].pitch += (0.70 + 0.10 * osc(t, 1.6) * wears) * up;
            p.lean.z += 0.09 * up;
            mien::SMUG.looking(0.4, -0.7 + 0.8 * smooth(5.9, 6.2, t)).on(p, wears);
            p.head.x -= 0.14 * up * smooth(6.2, 5.9, t);
        }
        let hides = smooth(7.40, 7.60, t) * smooth(8.6, 8.3, t);
        p.wing.iter_mut().for_each(|w| w.swing -= 0.8 * hides);
        mien::CALM.looking(-0.7, 0.6).on(p, hides);
        t > 8.7
    }
    /// Where the shell stands on the ground: it comes out from behind the duck, around its side.
    fn cup(&self) -> Vec3 {
        let u = part(0.10, 0.90, self.t);
        let side = self.side;
        let from = self.slot.unwrap_or(vec3(0.35 * side, 0.2, -0.75));
        from.lerp(vec3(0.0, 0.0, 0.92), smooth(0.0, 1.0, u)) + vec3(0.75 * side, 0.18, 0.0) * bump(u)
    }
    fn draws_shell(&self, rig: &mut Rig, n: u32, cam: &Cam) {
        let t = self.t;
        let size = SHELL * smooth(0.0, 0.3, t).max(1e-3) * self.left;
        let put = |at: Vec3, turn: Quat, k: f32| Affine3A::from_scale_rotation_translation(Vec3::splat(k.max(1e-3)), turn, at);
        if t < 4.70 {
            // It gives a little when somebody treads on it.
            let shakes: f32 = [2.10, 2.35, 3.40, 3.65].iter().map(|a| bump(part(*a, a + 0.25, t))).sum();
            let turn = Quat::from_rotation_z(0.10 * osc(t, 4.5) * shakes);
            return egg::cup(rig, &put(self.cup(), turn, size), cam);
        }
        // Upside down on the tip of its curl; in other years on a toe.
        let (hook, rise, k) = if n == 1 { (Hook::Tuft, 0.03, 0.60) } else { (Hook::FootL, 0.0, 0.42) };
        let on = rig.hook(hook);
        let mut to = Vec3::from(on.translation) + Vec3::Y * rise;
        let mut lies = Quat::from_rotation_z(0.18);
        if n > 1 {
            to = on.transform_point3(vec3(0.02, 0.10, 0.34));
            lies = Quat::from_mat3a(&on.matrix3) * Quat::from_rotation_x(1.05);
        }
        let u = part(4.70, 5.32, t);
        let v = part(7.40, 8.05, t);
        let k = size * lerp(1.0, k, smooth(0.2, 1.0, u));
        let from = self.cup() + Vec3::Y * egg::RIM * 0.5 * size;
        // (By the middle of it: it turns over on its way.)
        let mid = |rim: Vec3, turn: Quat| rim - turn * Vec3::Y * egg::RIM * 0.62 * k;
        let turn = Quat::from_rotation_x(-PI * smooth(0.0, 1.0, u)).slerp(lies * Quat::from_rotation_x(-PI), smooth(0.6, 1.0, u));
        let at = from.lerp(to, smooth(0.0, 1.0, u)) + vec3(0.0, 0.5, 0.35) * bump(u);
        if v > 0.0 {
            let (at, small) = self.away(at, v, 1.0);
            let small = if self.slot.is_some() { lerp(k, 0.20, v) } else { k * small };
            return egg::cup(rig, &put(at, turn, small), cam);
        }
        egg::cup(rig, &put(mid(at, turn), turn, k), cam);
    }

    // ---- its egg ----

    #[optimize(size)]
    fn egg(&mut self, c: &mut Ctx) -> bool {
        let (t, s, near) = (self.t, self.side, usize::from(self.side < 0.0));
        if t < 6.4 {
            self.lends(c);
        } else if !self.done {
            self.done = true;
            c.sound(Thud, 1.9, 0.4);
            if self.real {
                c.memory.grow.late[2] = today(c.now);
                c.asks.push(Ask::Save);
            }
        }
        c.score(t - c.dt, t, &[(0.10, Snore, 1.2, 0.3), (1.35, Slide, 1.5, 0.25), (1.95, Tick, 1.2, 0.4), (2.42, Surprise, 1.0, 0.5), (4.0, Rustle, 1.2, 0.3), (5.75, Whoosh, 1.3, 0.3)]);
        if c.at(1.95) {
            c.soft.kick(Node::Belly, vec3(-0.8 * s, 0.0, 0.0));
        }
        if c.at(3.95) {
            self.tells(c, "later.egg", true);
        }
        let to = self.rolls().0;
        let p = &mut *c.pose;
        p.curious = 0.0;
        let dozes = smooth(0.0, 0.35, t) * smooth(2.25, 2.10, t);
        mien::ASLEEP.on(p, dozes);
        p.head.x -= (0.24 + 0.03 * osc(t, 0.4)) * dozes;
        p.squash -= 0.04 * dozes;
        // Something is at its foot.
        let sees = smooth(2.15, 2.30, t) * smooth(2.95, 2.80, t);
        mien::STARTLED.looking(0.7 * s, -1.0).on(p, sees * smooth(2.40, 2.45, t));
        p.head.x -= 0.30 * sees;
        p.head.y += 0.35 * s * sees;
        // You. And that. And you.
        let looks = smooth(2.85, 3.0, t) * smooth(3.45, 3.35, t);
        mien::SPEECHLESS.looking(0.0, 0.0).on(p, looks);
        // Slowly, a wing over it. By half: it is not as if it cared.
        let covers = smooth(3.40, 3.95, t) * smooth(5.80, 5.65, t);
        mien::SHY.looking(-0.8 * s, 0.4).on(p, covers);
        p.lean.z -= 0.14 * s * covers;
        p.lean.x -= 0.06 * covers;
        p.head.y -= 0.25 * s * covers;
        p.wing[near].raise += 0.5 * covers;
        self.reach[near] = Reach { to: to + vec3(0.02 * s, 0.33, 0.10), along: vec3(0.35 * s, -0.75, 0.45), out: vec3(0.4 * s, 0.5, 0.7), round: 0.1, grip: covers };
        let pats = hold(t - 5.70, 0.8, 0.15, 0.25);
        p.wing[near].raise += 1.2 * pats;
        p.yaw += 0.45 * s * pats;
        let after = smooth(6.4, 6.6, t);
        mien::SMUG.looking(-0.7 * s, 0.4).on(p, after);
        p.tail.x += wig(t, 6.0, 6.5, 7.1);
        t > 7.3
    }
    /// Where the egg is, how far it has rolled, how large it is.
    fn rolls(&self) -> (Vec3, f32, f32) {
        let (t, s) = (self.t, self.side);
        let slot = self.slot.unwrap_or(vec3(1.2 * s, 0.0, 0.1));
        let foot = vec3(0.64 * s, 0.0, 0.52);
        if t > 5.7 {
            let (at, k) = self.away(foot, part(5.75, 6.4, t), 1.0);
            return (at, 0.0, k);
        }
        // Over the edge, a hop, and rolling on to its foot: there it lies down against it.
        let down = part(0.45, 1.0, t);
        let on = smooth(0.95, 1.95, t);
        let edge = vec3(slot.x - 0.10 * s, 0.0, 0.50);
        let mut at = slot.lerp(edge, smooth(0.0, 1.0, down)).lerp(foot, on);
        at.y = slot.y * (1.0 - down * down) + 0.07 * bump(part(1.0, 1.25, t));
        (at, down + on, 1.0)
    }
}

/// So a wing goes up and comes down on what it hits.
fn k(t: f32) -> f32 {
    smooth(-0.34, -0.12, t) * smooth(0.02, -0.06, t)
}
const TAKES: f32 = 1.75;
const SHAKES: [f32; 3] = [0.15, 0.55, 0.92];
const EYES: [f32; 2] = [2.95, 3.35];
/// The ball is larger in its wings than in its corner; and the shell is as large as this.
const SCENE: f32 = 2.1;
const SHELL: f32 = 0.42;
const BLOWS: [f32; 7] = [0.75, 1.10, 1.40, 1.85, 3.05, 3.35, 3.75];
/// The piece that does not hold drops.
const FALLS: f32 = 7.55;

impl Act for Keeps {
    fn name(&self) -> &'static str {
        "keeps"
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        // (While nobody is there, a few will do.)
        if self.caught.is_none() && matches!(self.what, What::You(_) | What::Peas) && self.comes == f32::MAX { 12.0 } else { crate::pace::QUICK }
    }
    fn room(&self) -> Room {
        let far = self.slot.map_or(0.0, |s| s.x.abs()) + 0.35;
        Room { left: far.max(1.75), right: far.max(1.75), up: 3.0, down: 0.5 }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        self.reach = Default::default();
        wings(c.pose, 0.10, 0.0);
        let over = match self.what {
            What::You(plays) => self.you(c, plays),
            What::Peas => self.peas(c),
            What::Fluff(rings) => self.fluffs(c, rings),
            What::Made(no) => self.makes(c, no),
            What::Shell(n, year) => self.shell(c, n, year),
            What::Egg => self.egg(c),
        };
        if over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        glide(&mut self.left, 0.0, 0.05, dt);
        self.left > 0.03
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let small = Affine3A::from_scale(Vec3::splat(self.left));
        match self.what {
            What::You(plays) if !self.done => arrow(rig, &(self.arrow() * small), plays, cam),
            What::Peas => {
                if let Some((at, size)) = self.pea(rig) {
                    bar::pea(rig, cam, at, size * self.left, 2.0 * self.t);
                }
            }
            What::Fluff(rings) => self.draws_fluff(rig, rings, cam),
            What::Made(no) if !self.done && self.t > 4.0 => {
                let u = part(5.35, 6.0, self.t);
                let from = HERE + vec3(0.0, -0.14 + 0.03 * bump(part(4.3, 4.7, self.t)), 0.0);
                let (at, k) = if u > 0.0 { self.away(from, u, 1.35) } else { (from, 1.35 * smooth(4.0, 4.25, self.t)) };
                thing(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(k * self.left), Quat::IDENTITY, at), no, &Stir { t: 9.0, lit: true, wind: 0.0, duck: 0.0, rings: 1 }, cam);
            }
            What::Shell(n, _) if self.t < 8.05 => self.draws_shell(rig, n, cam),
            What::Egg if !self.done => {
                let (at, rolled, k) = self.rolls();
                let lies = self.side * (-TAU * 0.5 * rolled.min(2.0) * f32::from(rolled < 2.0) + 0.30 * smooth(1.9, 2.0, rolled));
                let k = 0.56 * k * self.left;
                // (It rolls around its middle, not around its foot.)
                let turn = Quat::from_rotation_z(lies);
                let mid = Vec3::Y * toys::EGG * 0.5 * k;
                toys::duck_egg(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(k), turn, at + mid - turn * mid), 0, None, cam);
            }
            _ => {}
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let mut shade = |at: Vec3, wide: f32| fx::shade(c, body, cam.at(at.with_y(0.0)), vec2(wide, 0.24 * wide) * cam.unit * smooth(0.5, 0.0, at.y), 0.28 * self.left * smooth(0.05, 0.3, self.t));
        match self.what {
            What::You(true) if self.caught.is_none() => shade(vec3(self.arrow().translation.x, 0.0, 0.22), 0.20),
            What::Shell(..) if self.t < 4.7 => shade(self.cup(), 0.27),
            What::Egg if !self.done => shade(self.rolls().0, 0.14),
            _ => {}
        }
    }
}

/// For the studio: "you", "play", "peas", "fluff", "fluff:7", "made:19", "shell", "shell:2", "egg"; its corner stands where it always does, on
/// the right of it.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (what, n) = with.split_once(':').map_or((with, 0), |(a, b)| (a, b.parse().unwrap_or(0)));
    let (what, spot) = match what {
        "you" => (What::You(false), 0),
        "play" => (What::You(true), 0),
        "peas" => (What::Peas, 3),
        "fluff" => (What::Fluff(n.max(1)), 0),
        "made" => (What::Made(if (18..24).contains(&n) { n as u8 } else { 18 }), 0),
        "shell" => (What::Shell(n.max(1), 0), 0),
        "egg" => (What::Egg, 1),
        _ => return None,
    };
    let at = crate::props::nest::SPOTS[spot] + vec3(1.35, 0.0, 0.0);
    let mut o = Keeps::new(what, Some((1.0, at)).filter(|_| spot > 0), false);
    o.comes = if what == What::You(true) { 5.7 } else { 5.5 };
    Some(Box::new(o))
}
