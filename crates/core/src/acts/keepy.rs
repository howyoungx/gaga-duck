//! Keepy-uppy, and the duck is the ball. It has been let go in the air, or thrown up, and somebody taps it on its way down: up it
//! goes again, in another posture every time. Nobody loses anything here: missed, it bounces three times and has always known better.
//!
//! It falls more slowly than anything real, so that people get there. Near the ground it rises within its picture, over its shadow; further
//! up the picture goes along with it, so that the window stays small.
use super::{carry::{floor, ROUND}, descend::{self, Descend}, react::Held, Act, Ctx, Flow, Room, Touch};
use crate::canvas::{capsule, ink, Canvas};
use crate::face::Face;
use crate::fx::Bit;
use crate::hand::wrap;
use crate::lines::Say;
use crate::mien;
use crate::mood::Band;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::{Cam, Rig};
use crate::soft::SCALP;
use crate::synth::{Cue, Sound};
use crate::text;
use crate::util::{back_out, bump, glide, lerp, part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

pub const NAME: &str = "keepy";
/// Held for longer than this it is no tap: then it hangs from the fingers, or is pinched where it stands.
pub const HELD: f32 = 0.22;
/// Duck units a second when it leaves the finger, and how hard it is drawn down: back at the same height after 1.4 s.
const UP: f32 = 5.9;
const DOWN: f32 = 8.4;
/// How much slower the great flight is.
const MOON: f32 = 0.62;
/// Not faster than this it comes down.
const FAST: f32 = 5.2;
/// Tapped at its rim it goes so fast to the other side.
const ASIDE: f32 = 3.0;
/// So high it rises within its picture.
const LOW: f32 = 0.55;
/// Room above its feet when it is at the top of the screen.
const HEAD: f32 = 2.55;
/// How high it bounces when it has come down, and how hard it is drawn down then.
const HOPS: [f32; 3] = [0.60, 0.27, 0.09];
const HEAVY: f32 = 24.0;
/// So many taps and it has been flying by itself.
const MANY: u32 = 5;
const MIDDLE: f32 = 0.46 * SCALP.y;
/// It goes off within so many seconds, and takes on its new posture.
const TURNS: f32 = 0.17;

const BALL: usize = 0;
const STAR: usize = 1;
const LOUNGE: usize = 2;
const SWIM: usize = 3;
const TWIRL: usize = 4;
/// Thrown, or just let go: it had not expected that.
const FLAIL: usize = 5;
/// Seconds of a flight at which it has cracked another seed.
const SEEDS: [f32; 3] = [0.45, 0.80, 1.15];
const PAPER: [u32; 5] = [0xFF8A7A, 0xFFC93C, 0x7CC7F2, 0x8FD694, 0xC9A3F0];

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    /// Flat on the finger.
    Pressed,
    Flies,
    /// It has touched the ground so many times.
    Hops(usize),
    Stands,
}

pub struct Keepy {
    phase: Phase,
    t: f32,
    /// How often it was tapped.
    n: u32,
    posture: usize,
    /// What it looked like when this phase began, and what it looks like now.
    from: Pose,
    now: Pose,
    /// Above the ground (duck units), how much of that its picture shows, and where the ground is (desktop pixels).
    h: f32,
    low: f32,
    ground: Option<f32>,
    v: Vec2,
    /// Which way it turns.
    dir: f32,
    /// Where the finger is, from its middle.
    off: f32,
    /// The great flight.
    moon: bool,
    /// Somebody wants something else: down, and no more of this.
    ends: bool,
    shade: f32,
    /// The side on which its count stands.
    side: f32,
}

/// A tap on a duck that has just been let go sends it up. Not while it has its wings full, or people want something else.
pub(crate) fn may(p: &Pet) -> bool {
    (p.doing() == "drop" || p.doing() == descend::NAME && p.act_t < descend::BEAT) && p.sign.is_none() && p.guest.is_none() && p.brooding().is_none() && p.brain.menu == 0.0 && p.brain.wish.is_none()
        && !p.world.hush && !p.hidden && !p.bedtime() && p.mood.band() > Band::Sad
}

impl Keepy {
    /// It stands like this in the air, and a finger has just come onto it.
    pub fn struck(was: &Pose) -> Self {
        Self::new(Phase::Pressed, was, Vec2::ZERO)
    }
    /// Thrown up, so fast. None: it stays there, as it always did.
    pub(super) fn thrown(v: Vec2, was: &Pose, c: &Ctx) -> Option<Self> {
        let may = v.y > 6.0 && v.y > 1.2 * v.x.abs() && c.sign.is_none() && c.guest.is_none() && c.brooding.is_none() && !c.menu && !c.world.hush && !c.night && c.mood.band() > Band::Sad;
        may.then(|| Self::new(Phase::Flies, was, Vec2::new((v.x * 0.4).clamp(-3.0, 3.0), (v.y * 0.45).clamp(UP, 7.6))))
    }
    fn new(phase: Phase, was: &Pose, v: Vec2) -> Self {
        let now = Pose { roll: wrap(was.roll), ..*was };
        let h = was.at.y.max(0.0);
        let dir = if v.x.abs() > 0.3 { v.x.signum() } else { 1.0 };
        Keepy { phase, t: 0.0, n: 0, posture: FLAIL, from: now, now, h, low: h, ground: None, v, dir, off: 0.0, moon: false, ends: false, shade: 1.0, side: 1.0 }
    }
    pub fn by_name(with: &str) -> Option<Self> {
        let mut w = with.split(',').filter(|w| !w.is_empty()).map(|w| w.parse::<u32>().ok());
        let mut k = Self::new(Phase::Flies, &Pose::default(), Vec2::new(0.0, UP));
        if let Some(posture) = w.next() {
            k.posture = posture? as usize % (FLAIL + 1);
        }
        if let Some(n) = w.next() {
            k.n = n?;
        }
        Some(k)
    }

    fn turn(&mut self, phase: Phase) {
        self.now.roll = wrap(self.now.roll);
        self.now.yaw = wrap(self.now.yaw);
        (self.phase, self.t, self.from) = (phase, 0.0, self.now);
    }

    /// The finger has come off: up with it.
    #[optimize(size)]
    fn tap(&mut self, c: &mut Ctx) {
        self.n += 1;
        let n = self.n;
        let away = if self.off.abs() < 0.10 { 0.0 } else { -self.off.clamp(-0.75, 0.75) };
        self.v = Vec2::new(self.v.x * 0.25 + away * ASIDE, UP);
        self.dir = if away != 0.0 { away.signum() } else { -self.dir };
        // What comes up beside it stays on the screen.
        self.side = if c.free(self.dir) > 1.7 { self.dir } else { -self.dir };
        self.moon = n >= 20 && n % 10 == 0;
        self.posture = match n {
            _ if self.moon => LOUNGE,
            5 => TWIRL,
            10 => STAR,
            _ => loop {
                let k = c.bags.draw(NAME, FLAIL, c.rng);
                if k != self.posture {
                    break k;
                }
            },
        };
        self.turn(Phase::Flies);
        c.soft.bounce(3.4);
        c.soft.shake(Vec3::new(self.v.x * 0.4, 2.6, 0.0));
        c.sound(Sound::Flap, 1.0 + 0.02 * n.min(15) as f32, 0.35);
        let up = Vec2::new(0.0, self.low + 1.3);
        if n == 5 || n == 10 || self.moon {
            for _ in 0..if n == 5 { 6 } else { 4 } {
                c.fx.pop(Bit::Star, up, c.rng);
            }
        }
        match n {
            5 => c.sound(Sound::Proud, 1.0, 0.6),
            10 => c.sound(Sound::Ding, 1.0, 0.6),
            _ if self.moon => c.sound(Sound::Fanfare, 1.0, 0.6),
            _ if n % 4 == 3 => c.sound(Sound::Chuckle, 1.05, 0.4),
            _ => {}
        }
        if n == 10 || self.moon {
            for side in [-1.0, 1.0] {
                c.fx.paper(&PAPER, up + Vec2::X * 0.3 * side, side, c.rng);
            }
        }
    }

    /// Into the edge of the screens: flat on that side, and off again.
    fn bump(&mut self, c: &mut Ctx, to: Vec3, fast: f32) {
        let hit = (fast.abs() / 6.0).clamp(0.3, 1.0);
        let ring = Some(c.soft.slam(to * (0.3 + 0.6 * hit)));
        c.cues.push(Cue { pull: hit, ring, ..Cue::new(Sound::DuangBelly, 1.15, 0.3 + 0.4 * hit) });
    }

    /// One step through the air.
    #[optimize(size)]
    fn fly(&mut self, c: &mut Ctx) {
        let g = match self.phase {
            Phase::Hops(_) => HEAVY,
            _ if self.ends => 2.5 * DOWN,
            _ if self.moon => DOWN * MOON * MOON,
            _ => DOWN,
        };
        let dt = c.dt;
        if self.ends {
            self.v.y = self.v.y.min(0.0);
        }
        self.h += self.v.y * dt - 0.5 * g * dt * dt;
        self.v.y = (self.v.y - g * dt).max(if self.ends { -9.0 } else { -FAST });
        self.v.x *= (-0.35 * dt).exp();
        c.walk.x += self.v.x * dt;
        if c.wall.x * self.v.x < 0.0 {
            self.bump(c, Vec3::X * self.v.x.signum(), self.v.x);
            self.v.x = -self.v.x * 0.85;
            self.dir = self.v.x.signum();
        }
        if self.h > 0.0 {
            return;
        }
        // Duang, duang, duang.
        self.h = 0.0;
        let k = if let Phase::Hops(k) = self.phase { k } else { 0 };
        let soft = [1.0, 0.62, 0.34, 0.2][k];
        c.soft.bounce(-3.9 * soft);
        c.soft.shake(Vec3::new(0.0, -2.4 * soft, 0.0));
        c.sound(Sound::Thud, 0.95 + 0.1 * k as f32, 0.7 * soft);
        c.cues.push(Cue { pull: soft, ring: None, ..Cue::new(Sound::DuangBelly, 0.95 + 0.14 * k as f32, 0.75 * soft) });
        if k == 0 {
            for x in [-0.45, 0.45] {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.08), c.rng);
            }
        }
        self.v.x *= 0.5;
        if k < HOPS.len() && !self.ends {
            self.v.y = (2.0 * HEAVY * HOPS[k]).sqrt();
            self.turn(Phase::Hops(k + 1));
        } else {
            self.v = Vec2::ZERO;
            self.turn(Phase::Stands);
            self.says(c);
        }
    }

    fn says(&self, c: &mut Ctx) {
        if c.settings.talk && !c.world.hush && !self.ends && self.n > 0 {
            c.tell(if self.n >= MANY { Say::KeptUp } else { Say::KeptDown });
        }
    }

    /// The posture of this flight, `t` seconds after the tap.
    #[optimize(size)]
    fn posture(&self, c: &mut Ctx) -> Pose {
        let (t, d) = (self.t, self.dir);
        // It has its new posture before it turns, and all its turning is done a little before it is down again.
        let long = 2.0 * UP / DOWN / if self.moon { MOON } else { 1.0 };
        let u = part(0.6 * TURNS, 0.92 * long, t);
        let whirl = TAU * lerp(u, u * (2.0 - u), 0.6);
        let mut p = Pose { pivot: MIDDLE, life: 0.3, curious: 0.0, ..Pose::default() };
        let hang = |p: &mut Pose, low: f32, pitch: f32| {
            for (f, side) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
                (f.at, f.pitch, f.yaw) = (Vec3::new(0.03 * side, low, 0.03), pitch, 0.15);
            }
        };
        let pleased = smooth(0.0, 10.0, self.n as f32);
        let face: Face;
        match self.posture {
            BALL => {
                p.roll = -d * whirl * 2.0;
                p.swell.ball = 0.75 * smooth(0.0, 0.2, t) * smooth(long, 0.8 * long, t);
                p.head.x = -0.35;
                hang(&mut p, 0.10, 0.5);
                p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (0.35, 1.0));
                face = mien::TICKLED.face;
                p.beak = 0.15;
            }
            STAR => {
                // Arms and legs as far out as they go, and the tenth time once around with it.
                p.roll = if self.n == 10 { -d * whirl } else { 0.16 * (t * TAU * 1.1).sin() };
                hang(&mut p, -0.03, 0.35);
                for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
                    p.foot[i].at.x = 0.15 * side;
                    p.foot[i].yaw = 0.75;
                    p.wing[i].raise = 1.38 + 0.20 * (t * TAU * 4.0 + i as f32).sin();
                }
                p.head.x = 0.12;
                face = mien::LAUGH.face;
                p.beak = 0.85;
            }
            LOUNGE => {
                // On its back as on a sofa, one wing under its head, one foot over the other; the free wing feeds it.
                p.roll = d * (1.12 + 0.05 * (t * TAU * 0.7).sin());
                p.yaw = -0.30 * d;
                p.head.z = -0.28 * d;
                hang(&mut p, 0.02, 0.2);
                let (under, free) = if d > 0.0 { (1, 0) } else { (0, 1) };
                p.foot[free].at += Vec3::new(0.0, 0.07, 0.10);
                p.foot[free].pitch = 0.45 + 0.30 * (t * TAU * 1.6).sin();
                p.wing[under].raise = 2.45;
                let bite = SEEDS.iter().map(|s| bump(part(s - 0.20, s + 0.10, t))).sum::<f32>();
                p.wing[free].raise = 0.95 + 0.75 * bite;
                p.wing[free].swing = 0.9 * bite;
                face = mien::SMUG.face;
                p.beak = 0.05 + 0.45 * bite;
            }
            SWIM => {
                // A crawl through nothing, its cheeks full of air.
                let stroke = t * TAU * 1.7;
                p.roll = -d * (1.02 + 0.07 * stroke.sin());
                p.yaw = 0.35 * d;
                p.head = Vec3::new(0.15, 0.0, 0.34 * d);
                hang(&mut p, -0.02, -0.4);
                for i in 0..2 {
                    let a = stroke + i as f32 * PI;
                    p.wing[i].raise = 1.35 + 1.15 * a.sin();
                    p.wing[i].swing = 0.8 * a.cos();
                    p.foot[i].pitch = -0.35 + 0.55 * (2.6 * a).sin();
                    p.foot[i].at.z = 0.03 + 0.05 * (2.6 * a).sin();
                }
                p.cheek = [0.7; 2];
                face = mien::KEEN.face;
            }
            TWIRL => {
                p.yaw = d * whirl * if self.n == 5 { 3.0 } else { 2.0 };
                p.roll = -0.10 * d * bump(u);
                hang(&mut p, -0.05, -0.7);
                p.foot[0].at += Vec3::new(0.0, 0.10, 0.06);
                p.wing.iter_mut().for_each(|w| w.raise = 1.35);
                p.head.x = 0.22;
                face = mien::BLISS.face;
                p.beak = 0.10;
            }
            _ => {
                hang(&mut p, -0.05, -0.4 + 0.3 * (t * TAU * 3.0).sin());
                for i in 0..2 {
                    p.wing[i].raise = 1.3 + 0.7 * (t * TAU * 6.0 + i as f32 * 2.2).sin();
                }
                face = ROUND.looking(0.0, lerp(-0.9, 0.7, smooth(-1.2, 1.2, self.v.y))).face;
                p.beak = 0.4;
            }
        }
        p.face = face;
        p.face.blush += 0.35 * pleased;
        p.tail.x = 0.35 * (t * TAU * 3.0).sin() * pleased;
        if self.posture == LOUNGE {
            self.seeds(c, &p);
        }
        // Long as it goes up, and round again at the top.
        p.squash *= 1.0 + 0.16 * smooth(0.0, 0.07, t) * smooth(0.40, 0.10, t);
        p
    }

    /// Crack, and both halves of the shell fly off.
    fn seeds(&self, c: &mut Ctx, p: &Pose) {
        if SEEDS.iter().any(|s| self.t >= *s && self.t - c.dt < *s) {
            // (Not over its own face.)
            let at = Self::beak(p) + Vec2::new(0.10 * self.dir, self.low - 0.22);
            for rgb in [0x6B5A4C, 0xF1E6D2] {
                c.fx.pop(Bit::Crumb(rgb), at, c.rng);
            }
            c.sound(Sound::Crunch, 1.5, 0.28);
        }
    }
    fn beak(p: &Pose) -> Vec2 {
        Rig::place(p, Vec3::new(0.0, SCALP.y * 0.60, 0.70)).truncate()
    }

    /// Feet first, for the ground.
    fn lands(&self) -> Pose {
        let mut p = Pose { pivot: MIDDLE, life: 0.3, curious: 0.0, ..Pose::default() };
        for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
            p.wing[i].raise = 1.15 + 0.45 * (self.t * TAU * 7.0 + i as f32).sin();
            p.foot[i].at = Vec3::new(0.04 * side, -0.03, 0.02);
            p.foot[i].pitch = 0.1;
        }
        p.face = ROUND.looking(0.0, -0.9).face;
        p.beak = 0.3;
        p
    }

    /// Three bounces, smaller and smaller, and it is shaken through by each.
    fn hops(&self, k: usize) -> Pose {
        let left = 1.0 - k as f32 / 4.0;
        let air = (self.h / HOPS[k - 1]).min(1.0);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 } * self.dir;
        let mut p = Pose { pivot: MIDDLE, life: 0.3, curious: 0.0, ..Pose::default() };
        p.roll = 0.20 * side * left * air;
        p.head.z = -0.25 * side * left * air;
        for (i, s) in [1.0f32, -1.0].into_iter().enumerate() {
            p.wing[i].raise = 0.3 + 1.3 * left * air;
            p.foot[i].at = Vec3::new(0.03 * s, -0.04 * air, 0.02);
            p.foot[i].pitch = -0.4 * air;
        }
        // Flat as it leaves the ground, and long before it is up.
        p.squash = 1.0 - 0.24 * left * bump(part(-0.07, 0.07, self.t)) + 0.14 * left * bump(part(0.07, 0.20, self.t));
        p.face = mien::TICKLED.strong(0.5 + 0.5 * left).face;
        p.beak = 0.45 * left;
        p
    }

    /// On its feet again: as if nothing of that had been anybody else's doing.
    fn stands(&self) -> Pose {
        let t = self.t;
        let mut p = Pose { curious: 0.2, ..Pose::default() };
        let k = smooth(0.12, 0.40, t) * smooth(1.9, 1.5, t);
        let proud = self.n >= MANY;
        // It puts its feathers straight, and looks somewhere else.
        p.yaw = 0.30 * self.dir * k;
        p.head = Vec3::new(if proud { 0.26 } else { 0.06 }, 0.35 * self.dir, 0.10 * self.dir) * k;
        p.lean.z = 0.05 * (t * TAU * 2.3).sin() * (-t * 3.5).exp();
        for (i, late) in [0.0, 0.07].into_iter().enumerate() {
            let shrug = bump(part(0.20 + late, 0.62 + late, t));
            p.wing[i].raise = if proud { 0.75 * shrug } else { 0.45 * shrug } + 0.25 * k * proud as i32 as f32;
        }
        p.tail.x = 0.3 * (t * TAU * 3.2).sin() * k * proud as i32 as f32;
        p.face = mien::CALM.mix(if proud { &mien::SMUG } else { &mien::HUFFY }, k).face;
        p
    }
}

impl Act for Keepy {
    fn name(&self) -> &'static str {
        NAME
    }
    fn firm(&self) -> bool {
        self.phase != Phase::Stands && !self.ends
    }
    fn lifts(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        self.phase != Phase::Stands
    }
    fn tossed(&self) -> bool {
        self.firm() && self.h > 0.12
    }
    fn finer(&mut self, new: &dyn Fn(Vec2) -> Vec2) {
        self.ground = self.ground.map(|y| new(Vec2::new(0.0, y)).y);
    }
    fn room(&self) -> Room {
        Room { left: 1.85, right: 1.85, up: 3.15, down: 0.5 }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn crown(&self, p: &Pose) -> f32 {
        2.05 + p.at.y
    }
    fn grounded(&self) -> f32 {
        self.shade
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        self.ends |= c.menu || c.world.hush || c.hidden || c.touches.contains(&Touch::Away);
        // There has to be room above it, and a floor below.
        let ground = self.ground.unwrap_or(c.spot.y);
        let on = ground.max(c.area.y + (HEAD + 2.2) * c.unit).min(floor(c));
        if self.phase != Phase::Stands {
            self.h += (on - ground) / c.unit;
        }
        let ground = *self.ground.insert(if self.phase == Phase::Stands { ground } else { on });
        match (self.phase, c.hand.hold) {
            (Phase::Flies | Phase::Hops(_), Some(h)) if !self.ends => {
                self.turn(Phase::Pressed);
                self.off = (h.from.x - h.spot.x) / c.unit;
            }
            (Phase::Pressed, Some(h)) => {
                self.off = (h.from.x - h.spot.x) / c.unit;
                if h.time > HELD && !self.tossed() {
                    return Flow::Then(Box::new(Held::new(self.now.yaw, self.now.at.y)));
                }
            }
            (Phase::Pressed, None) if self.ends => self.turn(Phase::Flies),
            (Phase::Pressed, None) => self.tap(c),
            _ => {}
        }
        let mut p = match self.phase {
            Phase::Pressed => {
                // The moment between finger and duck: it gives way, all of it.
                let k = smooth(0.0, 0.05, self.t);
                let mut p = self.from;
                p.squash = lerp(p.squash, 0.74, k);
                for w in &mut p.wing {
                    w.raise = lerp(w.raise, 1.3, k);
                }
                p.face = self.from.face.mix(&mien::TICKLED.face, k);
                p
            }
            Phase::Flies => {
                self.fly(c);
                // (Held for a moment only it was flat; from there.)
                let p = self.posture(c);
                let p = self.from.mix(&p, smooth(0.0, TURNS, self.t));
                let near = if self.v.y < 0.0 { smooth(0.75, 0.15, self.h) } else { 0.0 };
                if near > 0.0 { Pose { roll: wrap(p.roll), ..p }.mix(&self.lands(), near) } else { p }
            }
            Phase::Hops(k) => {
                self.fly(c);
                let p = match self.phase {
                    Phase::Hops(k) => self.hops(k),
                    _ => self.hops(k),
                };
                self.from.mix(&p, smooth(0.0, 0.10, self.t))
            }
            Phase::Stands => self.from.mix(&self.stands(), smooth(0.0, 0.18, self.t)),
        };
        // The top of the screen.
        glide(&mut self.low, LOW, 0.07, c.dt);
        let mut seen = self.h.min(self.low);
        let top = c.area.y + HEAD * c.unit;
        if ground - (self.h - seen) * c.unit < top && self.h > seen {
            self.h = seen + ((ground - top) / c.unit).max(0.0);
            if self.v.y > 0.0 {
                self.bump(c, Vec3::Y, self.v.y);
                self.v.y *= -0.25;
            }
            seen = self.h.min(self.low);
        }
        p.at = Vec2::new(0.0, seen);
        glide(&mut self.shade, smooth(LOW + 0.25, LOW - 0.15, self.h), 0.03, c.dt);
        if self.phase != Phase::Stands {
            c.walk.y += (ground - (self.h - seen) * c.unit - c.spot.y) / c.unit;
        }
        self.now = p;
        *c.pose = p;
        if self.phase == Phase::Stands {
            // From now on it lives here.
            *c.home = c.spot;
            // (Too high up it does not stay: it has only just time to say what it thinks of them.)
            if let Some(d) = (self.t > 1.1 && !self.ends).then(|| Descend::from(Vec2::ZERO, c)).flatten() {
                return Flow::Then(Box::new(d));
            }
            if self.t > if self.ends { 0.35 } else { 2.0 } {
                return Flow::Done;
            }
        }
        Flow::Stay
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        if self.posture == LOUNGE && self.phase == Phase::Flies {
            // The next seed comes flying, and it hardly looks.
            let to = Self::beak(&self.now);
            for s in SEEDS {
                let k = part(s - 0.30, s, self.t);
                if k > 0.0 && k < 1.0 {
                    let mid = cam.at((to + Vec2::new(-0.75 * self.dir * (1.0 - k), 0.40 * bump(k * 0.5 + 0.5) + 0.35 * (1.0 - k))).extend(0.8));
                    let (r, way) = (0.042 * cam.unit, Vec2::from_angle(k * 9.0) * 0.045 * cam.unit);
                    c.shape(mid, 3.0 * r, ink(0xF1E6D2, 1.0), |q| capsule(q, -way, way, r * 1.25));
                    c.shape(mid, 3.0 * r, ink(0x3A322E, 1.0), |q| capsule(q, -way, way, r * 0.75));
                }
            }
        }
        if self.n == 0 || self.phase == Phase::Pressed || self.phase == Phase::Stands {
            return;
        }
        // The count: out of it with a jump, and gone before the next one.
        let great = self.n == 5 || self.n % 10 == 0;
        let t = if self.phase == Phase::Flies { self.t } else { f32::MAX };
        let long = if great { 1.25 } else { 0.95 };
        let a = smooth(long, long - 0.25, t);
        if a > 0.0 {
            let k = back_out(part(0.0, 0.22, t));
            let at = Vec2::new(self.side * lerp(0.7, 1.28, k), self.now.at.y + 1.55 + 0.22 * part(0.0, long, t));
            let size = if great { 0.58 } else { 0.40 } * cam.unit * lerp(0.4, 1.0, k);
            let words = self.n.to_string();
            let size = size.min(1.0 * cam.unit / words.len() as f32);
            text::write_rimmed(c, cam.at(at.extend(0.0)), size, ink(if great { 0xFFB92E } else { 0xFF8F5A }, a), ink(0xFFFDF8, a), &words);
        }
    }
}
