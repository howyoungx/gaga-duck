//! Asleep: breath, a bubble at its nose, dreams, one eye that peeks, the quilt kicked off, the lamp that waits for
//! whoever is still up.
use super::super::keys::k;
use super::*;
use crate::face::Eye;
use crate::lines::Say;
use crate::soft::Node;
use crate::synth::Sound;
use std::f32::consts::{PI, TAU};

/// One breath, in seconds; and later, when it sleeps deeply.
pub(super) const BREATH: f32 = 5.0;
/// Every so many breaths it snores, very quietly.
const SNORES: f32 = 4.0;
/// It is not fast asleep yet for so long: it peeps now and then, and wakes up sooner.
pub(super) const LIGHT: f32 = 600.0;
/// How far the lamp is turned up when it has fallen asleep; while somebody works on beside it; when nobody is there any more.
const LAMP: [f32; 3] = [0.45, 0.60, 0.15];
/// It kicks its quilt off so often in a night, only while somebody is there (seconds since a key or the mouse); and
/// covers itself up again after so many seconds without.
const KICKS: u8 = 2;
const THERE: f32 = 300.0;
const COLD: f32 = 600.0;
/// People still up late hear from it so often at most, so many seconds apart, the first time so long after it has fallen
/// asleep.
const LATE: (u8, f64, f32) = (2, 5400.0, 2700.0);
/// It talks in its sleep when the pointer has rested beside it so long: so often a night, so many seconds apart.
const TALKS: (f32, u8, f32) = (7.0, 3, 900.0);

/// What it does besides breathing: how long that takes, the first time so many seconds after it has fallen asleep, then again
/// after so many. Seldom: each of these is quick, and wants many pictures.
const ROWS: (f32, f32, [f32; 2]) = (2.4, 38.0, [120.0, 240.0]);
const SMACKS: (f32, f32, [f32; 2]) = (1.4, 14.0, [180.0, 360.0]);
const SNUGS: (f32, f32, [f32; 2]) = (4.0, 64.0, [140.0, 260.0]);
const PEEPS: (f32, f32, [f32; 2]) = (1.0, 24.0, [20.0, 40.0]);
/// Its breath moves the quilt so many pixels up and down (a picture of the usual size); a new picture is due after so many of
/// them, or after this many when nobody is there.
const RISES: f32 = 5.5;
const FINE: [f32; 2] = [0.6, 1.1];

/// Without a quilt it sprawls: so far out its wings lie (bed axes, the far one first), the near one over the edge of the bed;
/// which way their feathers point there, and which way their outer side looks.
const SPRAWL: [[Vec3; 3]; 2] = [
    [Vec3::new(1.12, 0.92, -0.35), Vec3::new(0.85, 0.35, -0.40), Vec3::new(-0.20, 0.50, 0.85)],
    [Vec3::new(-1.22, 0.56, 0.02), Vec3::new(-0.95, -0.15, 0.10), Vec3::new(0.0, 0.90, 0.45)],
];

/// What is left of a bubble: two drops. Where on the hem of the quilt they land (from the bed's middle, to the right and up);
/// how high they fly before, how long that takes, how big they are.
const DROPS: [(Vec2, f32, f32, f32); 2] = [(Vec2::new(0.0, 1.09), 0.10, 0.32, 0.042), (Vec2::new(0.32, 1.165), 0.17, 0.40, 0.034)];
/// So long there are damp spots.
const DRIES: f32 = 1.4;
/// With no quilt below them there are only fine ones: so many fly off its rim, so far, and have gone in the air after so long.
const SPRAY: (usize, f32, f32) = (7, 0.15, 0.30);
/// So long it takes the bubble itself to fly apart; and the letters of its sleep to come or go.
const BURSTS: f32 = 0.07;
pub(super) const FADES: f32 = 0.16;

/// Something it does now and then.
struct Whim {
    long: f32,
    /// Seconds until it begins again, and since it has begun.
    wait: f32,
    every: [f32; 2],
    t: Option<f32>,
}

impl Whim {
    fn new((long, wait, every): (f32, f32, [f32; 2])) -> Whim {
        Whim { long, wait, every, t: None }
    }
    /// Seconds since it has begun, as long as it lasts.
    fn step(&mut self, c: &mut Ctx) -> Option<f32> {
        self.t = self.t.map(|t| t + c.dt).filter(|t| *t < self.long);
        if self.t.is_none() {
            self.wait -= c.dt;
            if self.wait <= 0.0 { (self.t, self.wait) = (Some(0.0), c.rng.range(self.every[0], self.every[1])) }
        }
        self.t
    }
}

pub(super) struct Night {
    /// Where its jump into the bed began, and where its cap was then (see evening.rs).
    pub from: Vec2,
    pub cap: Cap,
    /// How far the lamp is turned up.
    pub lamp: f32,
    /// People have switched it off.
    pub off: bool,
    /// Seconds asleep.
    pub t: f32,
    /// The quilt has been off since somebody last covered it up; for so many seconds.
    pub bare: bool,
    cold: f32,
    /// Seconds until it kicks it off, how often it still may, and seconds since it began to.
    kick: f32,
    kicks: u8,
    pub kicking: Option<f32>,
    /// It sits up with its eyes shut and draws the quilt up again.
    pub again: bool,
    /// People were still there at two or three.
    pub late: bool,
    /// What it has said to those who are up late: how often, and when.
    words: (u8, f64),
    /// Talk in its sleep: how often, seconds until it may again; how long the pointer has rested, and where.
    talks: (u8, f32),
    rests: (f32, Vec2),
    mumbles: Option<f32>,
    /// How big the bubble at its nose may be, 0 to 1; seconds until it bursts (above 0), or until there is another one. When the
    /// last one has burst, and where its middle was (from the bed's middle, to the right and up); how big it was, and whether there
    /// was a quilt below for its drops.
    pub blown: f32,
    pop: f32,
    burst: (f64, Vec2, f32, bool),
    /// So much is there of the letters that rise from its beak: awake, or put away, it has none.
    pub zs: f32,
    rows: Whim,
    smacks: Whim,
    snugs: Whim,
    peeps: Whim,
    /// Nobody has touched anything for minutes.
    alone: bool,
}

impl Night {
    /// `kicks`: it kicks its quilt off at once.
    pub fn new(kicks: bool) -> Night {
        Night {
            from: Vec2::ZERO,
            cap: Cap::None,
            lamp: LAMP[0],
            off: false,
            t: 0.0,
            bare: false,
            cold: 0.0,
            kick: 1500.0,
            kicks: KICKS,
            kicking: kicks.then_some(0.0),
            again: false,
            late: false,
            words: (0, 0.0),
            talks: (0, 60.0),
            rests: (0.0, Vec2::ZERO),
            mumbles: None,
            blown: 0.0,
            pop: -6.0,
            burst: (0.0, Vec2::ZERO, 0.0, false),
            zs: 1.0,
            rows: Whim::new(ROWS),
            smacks: Whim::new(SMACKS),
            snugs: Whim::new(SNUGS),
            peeps: Whim::new(PEEPS),
            alone: false,
        }
    }
    /// The bubble is there, and so big.
    pub fn bubble(&self) -> f32 {
        if self.blown <= 0.0 { 0.0 } else { (0.10 + 0.09 * (1.0 - breath(self.t))) * self.blown }
    }
}

/// In 38 of 100 parts of the time, held a moment, out, and rest.
pub(super) fn breath(t: f32) -> f32 {
    let k = (t / BREATH).rem_euclid(1.0);
    if k < 0.44 { smooth(0.0, 0.38, k) } else { let q = ((k - 0.44) / 0.38).min(1.0); (1.0 - q).powi(2) * (1.0 + 2.0 * q) }
}

impl Sleep {
    pub(super) fn sleep(&mut self, c: &mut Ctx) -> Option<(Beat, f32)> {
        *c.pose = bed::lying();
        self.rests();
        self.night.t += c.dt;
        self.night.alone = c.world.quiet > THERE;
        self.dream(c);
        self.bubble(c);
        self.peep(c);
        self.lamp(c);
        self.speaks(c);
        self.kicks(c);
        self.played(c);
        // The near cheek lies against the pillow: some of it is pressed out over the edge.
        if self.now.pull == 0.0 { c.soft.lies(Node::CheekR, Vec3::new(-0.6, -0.4, 0.5) * 0.28 * (1.0 - self.play.turned), c.dt) }
        self.keep(c);
        if self.night.cold > COLD {
            // Nobody has covered it up: so it does, and does not even wake up for that.
            (self.night.again, self.night.cold) = (true, 0.0);
            self.burst(c);
            return Some((Beat::Tuck, 0.55));
        }
        None
    }

    /// Slow breath, now and then a foot, a smack of the lips.
    fn dream(&mut self, c: &mut Ctx) {
        let b = breath(self.night.t);
        self.now.breath = b;
        // One breath in four can be heard: a snore begins a moment after it (see synth.rs).
        let snores = |t: f32| ((t - 0.3) / (BREATH * SNORES)).floor();
        if !c.world.hush && self.play.turned < 0.1 && snores(self.night.t) > snores(self.night.t - c.dt) { c.sound(Sound::Snore, 1.0, 0.35) }
        c.pose.breath = b;
        c.pose.head.x -= 0.022 * b;
        if let Some(t) = self.night.rows.step(c) {
            let row = smooth(0.0, 0.3, t) * smooth(ROWS.0, ROWS.0 - 0.4, t);
            for k in 0..2 { self.now.feet[k] = row * 0.16 * (t * TAU * 1.5 + k as f32 * PI).sin().max(-0.2) }
        }
        if let Some(t) = self.night.smacks.step(c) {
            let smack = smooth(0.0, 0.1, t) * smooth(SMACKS.0, SMACKS.0 - 0.2, t);
            c.pose.beak = smack * 0.42 * (t * TAU * 2.4).sin().max(0.0);
            c.pose.face.smile += 0.25 * smack;
            // Twice, as its beak shuts.
            let shuts = |t: f32| ((t - 0.18).clamp(-0.1, 0.8) * 2.4).floor();
            if !c.world.hush && shuts(t) > shuts(t - c.dt) { c.sound(Sound::Chew, 1.25, 0.22) }
        }
        // It makes itself comfortable.
        if let Some(t) = self.night.snugs.step(c) {
            let snug = smooth(0.0, 0.6, t) * smooth(SNUGS.0, SNUGS.0 - 1.2, t);
            c.pose.head.z += 0.07 * snug;
            c.pose.head.y += 0.05 * snug;
        }
    }

    /// It grows with every breath out, bursts some time, and there is another one.
    fn bubble(&mut self, c: &mut Ctx) {
        let n = &mut self.night;
        let was = n.pop;
        n.pop -= c.dt * n.pop.signum();
        if was > 0.0 && n.pop <= 0.0 { self.burst(c) } else if was < 0.0 && n.pop >= 0.0 { n.pop = c.rng.range(30.0, 90.0) }
        let n = &mut self.night;
        n.blown = if n.pop > 0.0 { (n.blown + c.dt / 3.0).min(1.0) } else { 0.0 };
    }
    /// Pop. For the next 10 to 20 seconds there is none.
    pub(super) fn burst(&mut self, c: &mut Ctx) {
        if self.night.blown > 0.3 {
            c.sound(Sound::Plop, 1.0, 0.3);
            let (at, r) = (Cam::new(0.0, 0.0, 1.0, self.stage.tilt).at(self.nose), self.night.bubble());
            // (Whoever is called throws the quilt off before they are dry, or even there.)
            let below = self.play.pull <= 0.0 && !self.called;
            self.night.burst = (self.clock, Vec2::new(at.x, 0.75 * r - at.y), r, below);
        }
        self.night.blown = 0.0;
        self.night.pop = -c.rng.range(10.0, 20.0);
    }

    /// Its drops fall onto the quilt, splash a little, and stay there: damp spots, dry in a moment. They go with the quilt when
    /// that is drawn away; and where there is none, nothing gets damp.
    pub(super) fn drops(&self, c: &mut Canvas, cam: &Cam) {
        let ((at, from, size, below), u) = (self.night.burst, cam.unit);
        let t = (self.clock - at) as f32;
        if !(0.0..DROPS[1].2 + DRIES).contains(&t) || self.play.turned > 0.3 || !self.bedded() { return }
        let px = |p: Vec2| Vec2::new(cam.x + p.x * u, cam.y - p.y * u);
        // For a moment one sees it fly apart.
        let k = t / BURSTS;
        if k < 1.0 { draw::bubble(c, px(from), size * (1.0 + 0.4 * k) * u, 1.0 - k) }
        if !below {
            let (many, far, long) = SPRAY;
            let k = (t / long).min(1.0);
            for i in 0..many {
                // (No two of them alike.)
                let (way, more) = (Vec2::from_angle((i as f32 + 0.3) / many as f32 * TAU), 0.6 + 0.8 * (i * 4 % many) as f32 / many as f32);
                bead(c, px(from + way * (size + far * more * k * (2.0 - k)) - Vec2::Y * (0.08 * k * k)), 0.030 * u * more * (1.0 - k));
            }
            return;
        }
        let there = smooth(0.12, 0.0, self.now.pull);
        for (to, high, long, r) in DROPS {
            let (r, k, wet) = (r * there, t / long, (t - long) / DRIES);
            if k < 1.0 {
                bead(c, px(from.lerp(to, k) + Vec2::Y * (high * 4.0 * k * (1.0 - k))), r * u * smooth(0.0, 0.2, k));
                continue;
            }
            if wet > 1.0 || there <= 0.0 { continue }
            let wide = 1.35 * r * u * smooth(-0.05, 0.10, wet);
            c.wash(px(to), 1.5 * wide + 1.0, |p| (0x51688C, 0.42 * smooth(1.0, 0.35, wet) * (0.5 - (p * Vec2::new(0.72, 1.25)).length() + wide).clamp(0.0, 1.0)));
            let hop = (t - long) / 0.20;
            if hop > 1.0 { continue }
            for side in [-1.0, 0.15, 1.0] { bead(c, px(to + Vec2::new(0.085 * side * hop, (0.075 - 0.03 * side * side) * 4.0 * hop * (1.0 - hop))), 0.45 * r * u * (1.0 - 0.5 * hop)) }
        }
    }

    /// Ducks do: one eye is always for the world. Only at first.
    fn peep(&mut self, c: &mut Ctx) {
        if self.night.t > LIGHT { return }
        if let Some(t) = self.night.peeps.step(c) {
            let k = peeping(t);
            let e = &mut c.pose.face.eye[1];
            e.upper = Eye::ASLEEP.upper + (0.30 - Eye::ASLEEP.upper) * k;
            c.pose.face.look = [-0.5 * k, 0.1 * k];
        }
    }

    /// Warm, isn't it? The feet row, the quilt flies to the foot of the bed, and it lies there as wide as it can.
    fn kicks(&mut self, c: &mut Ctx) {
        let n = &mut self.night;
        n.cold = if n.bare && !self.play.grips() { n.cold + c.dt } else { 0.0 };
        if !n.bare && n.kicking.is_none() && c.world.quiet < THERE && n.kicks > 0 {
            n.kick -= c.dt;
            if n.kick <= 0.0 { (n.kicking, n.kick, n.kicks) = (Some(0.0), c.rng.range(5400.0, 9000.0), n.kicks - 1) }
        }
        if let Some(t) = n.kicking {
            let was = t;
            let t = t + c.dt;
            n.kicking = (t < 1.6).then_some(t);
            let row = smooth(0.0, 0.12, t) * smooth(0.95, 0.70, t);
            for k in 0..2 { self.now.feet[k] += 0.26 * row * (t * TAU * 3.0 + k as f32 * PI).sin().max(-0.1) }
            c.pose.head.y += 0.06 * row * (t * TAU * 3.0).sin();
            c.pose.head.z += 0.05 * row * (t * TAU * 3.0 + 0.8).sin();
            self.play.pull = self.play.pull.max(k!(t; 0.62 0, 1.02 1));
            if was < 0.05 && t >= 0.05 { c.sound(Sound::Rustle, 1.15, 0.2) }
            if was < 0.62 && t >= 0.62 {
                c.sound(Sound::Rustle, 0.8, 0.35);
                self.pile.v = Vec3::new(0.0, 1.8, 0.5);
            }
            if was < 1.1 && t >= 1.1 { c.sound(Sound::Hum, 0.9, 0.2) }
        }
        // Its near wing lies on the quilt only as long as that is up. It goes back behind the edge before the quilt flies off, and
        // comes out again when that has been drawn up all the way: however slowly a hand does it, it never goes through the cloth.
        let off = self.play.pull > 0.02 || self.night.kicking.is_some_and(|t| t > 0.25);
        let wing = &mut self.play.wing;
        *wing = (*wing + if off { c.dt / 0.30 } else { -c.dt / 0.45 }).clamp(0.0, 1.0);
        self.now.under = smooth(0.0, 1.0, *wing);
        // Nothing is in its way any more.
        let k = smooth(0.35, 1.0, self.play.pull);
        if k > 0.0 {
            let (p, way) = (&mut *c.pose, bed::place());
            self.reach = SPRAWL.map(|[to, along, out]| Reach { to: way.transform_point3(to), along: way.transform_vector3(along), out: way.transform_vector3(out), round: 0.0, grip: smooth(0.34, 0.66, self.play.pull) });
            for (i, f) in p.foot.iter_mut().enumerate() {
                // Out on top of the quilt.
                f.at += Vec3::new(0.07 * (1.0 - 2.0 * i as f32), 0.10, 0.27) * k + Vec3::Z * (0.6 * self.now.feet[i] * k);
                (f.yaw, f.pitch) = (f.yaw + 0.30 * k, f.pitch + 0.25 * k);
            }
            p.face.smile += 0.15 * k;
        }
    }

    /// A word for whoever is up late; and it talks in its sleep to a pointer that rests beside it.
    fn speaks(&mut self, c: &mut Ctx) {
        let n = &mut self.night;
        n.late |= (2..5).contains(&c.now.hour) && c.world.quiet < THERE;
        let free = c.settings.talk && !c.world.hush && !c.world.typing;
        let at = c.hand.pointer.unwrap_or(Vec2::splat(f32::MAX));
        let near = at.distance(c.spot) < 1.9 * c.unit && c.hand.hold.is_none() && !self.play.grips();
        n.rests = if near && at.distance(n.rests.1) < 3.0 { (n.rests.0 + c.dt, at) } else { (0.0, at) };
        n.talks.1 -= c.dt;
        if free && n.rests.0 > TALKS.0 && n.talks.0 < TALKS.1 && n.talks.1 <= 0.0 {
            (n.talks, n.mumbles) = ((n.talks.0 + 1, TALKS.2), Some(0.0));
            c.sound(Sound::Whisper, 0.85, 0.3);
            c.tell(Say::SleepTalk);
        } else if free && self.lamp.is_some() && n.t > LATE.2 && c.world.quiet < 30.0 && n.words.0 < LATE.0 && c.now.unix - n.words.1 > LATE.1 {
            n.words = (n.words.0 + 1, c.now.unix);
            c.tell(Say::LateNight);
        }
        if let Some(t) = &mut n.mumbles {
            *t += c.dt;
            c.pose.beak = c.pose.beak.max(0.34 * smooth(0.1, 0.2, *t) * smooth(1.6, 1.3, *t) * (*t * TAU * 2.7).sin().max(0.0));
            c.pose.face.smile += 0.2 * smooth(0.0, 0.3, *t) * smooth(2.2, 1.6, *t);
            if *t > 2.2 { n.mumbles = None }
        }
    }

    /// As long as somebody works beside it, it leaves the light on.
    fn lamp(&mut self, c: &Ctx) {
        let n = &mut self.night;
        let goal = if n.off { 0.0 } else if c.world.quiet > LIGHT { LAMP[2] } else if n.t > LIGHT { LAMP[1] } else { LAMP[0] };
        if goal != n.lamp && self.lamp.is_some() {
            // By hand at once, by itself within a minute.
            self.fade = if goal == 0.0 || n.lamp == 0.0 { 0.4 } else { 60.0 / (goal - n.lamp).abs() };
            n.lamp = goal;
        }
        if let Some(l) = &mut self.lamp { *l = n.lamp }
    }

    /// Dropped somewhere, or on a screen that has changed: the bed glides back to where all of it can be seen.
    fn keep(&mut self, c: &mut Ctx) {
        let moved = c.spot.distance(self.play.spot) > 0.5;
        self.play.from.get_or_insert(c.spot);
        self.play.spot = c.spot;
        self.play.rests = if moved { 0.0 } else { self.play.rests + c.dt };
        let off = berth(c, c.spot, stage::reach().left) - c.spot;
        if self.play.rests > 0.5 && off.length() > 0.1 {
            let step = off * (1.0 - (-c.dt * 7.0).exp());
            let step = if step.length() < 1.0 { off.clamp_length_max(1.0) } else { step };
            // (From the middle of a pixel to that of another one, see `berth`.)
            let to = (c.spot + step).floor() + 0.5;
            *c.walk += (to - c.spot) / c.unit;
            self.play.spot = to;
        }
    }

    /// Most of the time there is only its breath to be seen, and that is slow.
    pub(super) fn night_pace(&self) -> f32 {
        let n = &self.night;
        let lid = n.peeps.t.is_some_and(|t| (peeping(t + 0.05) - peeping(t)).abs() > 0.01);
        if self.play.lively() || n.kicking.is_some() || n.mumbles.is_some() || lid || self.light.moves && self.fade < 5.0 || self.wide > 0.0 || self.clock - n.burst.0 < 2.0 { return 30.0 }
        let speed = (breath(n.t + 0.12) - breath(n.t)).abs() / 0.12 * RISES;
        // (With less than four pictures a second its clock would go slow: see `Pet::tick`.)
        (speed / FINE[n.alone as usize]).clamp(4.0, 8.0)
    }
}

/// A small round drop, as clear as a tear.
fn bead(c: &mut Canvas, mid: Vec2, r: f32) {
    if r < 0.3 { return }
    c.wash(mid, r + 2.0, |p| {
        if (p - Vec2::new(-0.32, -0.32) * r).length() < 0.30 * r { return (0xFFFFFF, 0.95) }
        let d = p.length() - r;
        if d < -r * 0.25 { (0x9ED8FF, 0.92) } else { (0x4FA3E8, 0.85 * (0.5 - d).clamp(0.0, 1.0)) }
    });
}

/// How far its eye is open, `t` seconds after it has begun to peep.
fn peeping(t: f32) -> f32 {
    smooth(0.0, 0.14, t) * smooth(0.95, 0.70, t)
}
