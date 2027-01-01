//! Goes away to the reed pond for a while, and comes back. The rules are in pond.rs; what is on the desktop meanwhile
//! in away.rs. Its rules stand in docs/design.md.
use super::gloom::{droop, pass, people, sides, Skin, ABOVE, CLOUD, TUFT};
use super::keys::{grin, k, osc};
use super::walk::{self, Gait, Legs, Stride, Walk};
use super::weather::{shade, Sky};
use super::away::{Away, Camp, Thing};
use super::{gesture, react::TALL, sleep::Sleep, Act, Ctx, Flow, Room, Touch};
use crate::brain::Wish;
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::lines::{self, Say};
use crate::look;
use crate::memory::Memory;
use crate::mien;
use crate::mood::today;
use crate::pet::{Area, Ask, Pet};
use crate::pond::Trip;
use crate::pose::{Foot, Pose, Wing};
use crate::props::{bundle, souvenir};
use crate::rig::{Cam, Hook, Rig, TILT};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, smooth, Now};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::PI;

/// Where it puts its letter down, from its spot, if it goes to the right: there it lies until the nest pushes it aside
/// (away/camp.rs).
pub const LETTER: Vec3 = Vec3::new(0.30, 0.0, 0.64);
/// Where it puts down what it has brought, if it does that to the right.
const GIFT: Vec3 = Vec3::new(0.36, 0.13, 0.60);
/// Bowing it is turned so far to the side: straight from the front it would only be a ball. Then its beak reaches so far.
const ASIDE: f32 = 0.62;
const BOWS: f32 = 1.20;

// ---- the way to the reeds, and back ----

/// How far it goes at most, and the least that is worth going (duck units). The reeds keep so far off the edge: standing
/// between them it is still all to be seen.
const MOST: f32 = 2.7;
const LEAST: f32 = 1.7;
const EDGE: f32 = 1.0;

/// To which side (+ is right), and how far: to the nearer edge of the screen, or the other way if there is no room.
fn way(spot: Vec2, area: &Area, unit: f32) -> f32 {
    let most = (480.0 * area.scale / unit).min(MOST);
    let free = |s: f32| (if s > 0.0 { area.x + area.w - spot.x } else { spot.x - area.x }) / unit - EDGE;
    let near = if free(1.0) < free(-1.0) { 1.0 } else { -1.0 };
    let s = if free(near) >= LEAST || free(near) >= free(-near) { near } else { -near };
    s * free(s).clamp(1.3, most.max(1.3))
}

/// Its place and the reeds, as the stage sees them: the duck walks over the desktop, everything else stays where it is.
#[derive(Clone, Copy, Default)]
struct Scene {
    home: f32,
    reeds: f32,
    /// How much picture is needed beside the two, chosen so that the windows stand still while it walks.
    left: f32,
    right: f32,
}

impl Scene {
    /// `home`, `reeds`: where they are from the spot on which it will stand in this step (`x`, pixels); `nest`: where
    /// that is from its place.
    fn new(home: f32, reeds: f32, nest: f32, x: f32, unit: f32) -> Self {
        // Parted, the reeds need more room than the duck; and a lot stands around its nest.
        let (lo, hi) = ((home + nest.min(0.0) - 1.80).min(reeds - 2.42), (home + nest.max(0.0) + 2.15).max(reeds + 2.42));
        // The edges of the windows go through the middle of a pixel: rounding never makes them tremble.
        let half = |px: f32| (px.floor() + 0.5 - px) / unit;
        let lo = lo + half(x + lo * unit);
        let wide = (hi - lo) + half((hi - lo) * unit);
        Scene { home, reeds, left: home.min(reeds) - lo, right: lo + wide - home.max(reeds) }
    }
    /// The duck has gone so far: all the rest is left behind.
    fn shift(&mut self, dx: f32) {
        self.home -= dx;
        self.reeds -= dx;
    }
    fn room(&self) -> Room {
        if self.left == 0.0 {
            // Drawn once before the first step: there is only the duck.
            return Room::default();
        }
        let (lo, hi) = (self.home.min(self.reeds), self.home.max(self.reeds));
        Room { left: self.left - lo, right: hi + self.right, up: 3.7, down: 0.75 }
    }
}

/// The reeds: how far they have come up, how they sway, how far they are parted.
#[derive(Clone, Copy, Default)]
pub(super) struct Reeds {
    pub(super) up: f32,
    pub(super) sway: f32,
    pub(super) open: f32,
}

impl Reeds {
    pub(super) fn draw(&self, rig: &mut Rig, x: f32, cam: &Cam) {
        if self.up > 0.01 {
            bundle::stand(rig, Vec3::ZERO, self.up, self.sway, self.open, &cam.before(x));
        }
    }
}

/// Dying away: `n` swings to and fro, the first one the widest.
pub(super) fn sways(t: f32, n: f32, long: f32) -> f32 {
    if t < 0.0 || t > n * long { 0.0 } else { (t / long * 2.0 * PI).sin() * (1.0 - t / (n * long)).powf(0.8) }
}

/// On its way to a place so far to the right (None: it stops), with wet feet. How far it went in this step, too.
fn stride(legs: &mut Legs, c: &mut Ctx, to: Option<f32>, gait: Gait, wet: f32) -> (f32, Stride) {
    let before = c.walk.x;
    let s = legs.go(c, to.map(|x| c.spot + vec2(x * c.unit, 0.0)), gait);
    if let Some(q) = s.print {
        let at = (q.at - c.spot) / c.unit;
        // Its feet are turned half to us, and seen from the side one comes down close behind the other. Its prints point along
        // its way, and are as far apart as its steps: one on this side, one on that.
        let (side, way) = (smooth(0.30, 0.75, q.yaw.abs()), q.yaw.signum());
        let near = if (q.foot == 1) == (way > 0.0) { 1.0 } else { -1.0 };
        c.sky.print(vec2(at.x + 0.088 * way * near * side, -at.y - 0.02 * near * side), lerp(q.yaw, way * (0.5 * PI - 0.18 * near), side), wet);
        if !(c.night || c.world.hush) {
            // The wetter, the higher.
            c.sound(Sound::Step, 0.85 + 0.2 * wet + 0.08 * q.foot as f32, 0.55);
        }
    }
    (c.walk.x - before, s)
}

/// Deep in the picture: it stands so far behind the spot. (Its own axes: it is turned.)
pub(super) fn deeper(p: &mut Pose, z: f32) {
    let (sin, cos) = p.yaw.sin_cos();
    let d = vec3(-z * sin, 0.0, z * cos);
    p.hips += d;
    p.foot[0].at += d;
    p.foot[1].at += d;
}

/// So far behind its place it would look so much smaller, and stand so much higher up in the picture.
fn distant(z: f32) -> Vec2 {
    let q = Cam::new(0.0, 0.0, 1.0, TILT).at(vec3(1.0, 0.0, -z));
    vec2(q.x, -q.y)
}

/// Cut short behind the reeds it only looks as if it were there from now on, and comes straight nearer: turning round for what they
/// want of it, it would swing out beside them, as if it stood at the end of a long pole.
pub(crate) fn nears(p: &mut Pose) {
    let far = p.yaw.sin() * p.hips.x - p.yaw.cos() * p.hips.z;
    if far > 0.5 {
        let q = distant(far);
        deeper(p, far);
        p.size *= q.x;
        p.at = p.at * q.x + Vec2::Y * q.y;
    }
}

/// Behind the reeds the bank goes down: with `k` 1 the thin tops of the stalks have nothing left to hide.
pub(super) fn sink(p: &mut Pose, k: f32) {
    p.at.y -= 0.28 * k;
    p.squash *= 1.0 - 0.30 * k;
}

/// Its beak goes down to the ground before its feet. So fat a belly does not fold: it leans forward from its feet and
/// stretches its neck.
pub(super) fn bows(p: &mut Pose, much: f32) {
    p.hips += vec3(0.0, -0.05, -0.10) * much;
    p.crane = p.crane.lerp(vec3(0.0, -0.10, 0.12), much);
    p.lean.x = lerp(p.lean.x, -0.46, much);
    p.head.x = lerp(p.head.x, -0.20, much);
}

/// Small steps on the spot, for ways into the picture.
pub(super) fn paddle(p: &mut Pose, t: f32, much: f32) {
    let a = t * 2.1 * PI;
    for i in 0..2 {
        let q = if i == 0 { a.sin() } else { -a.sin() };
        p.foot[i].at.y += 0.10 * q.max(0.0) * much;
        p.foot[i].pitch -= 0.35 * q.max(0.0) * much;
    }
    p.lean.z += 0.13 * a.sin() * much;
    p.head.z -= 0.09 * (a - 0.5).sin() * much;
    p.hips.x += 0.05 * a.sin() * much;
    p.tail.x -= 0.4 * (a - 0.6).sin() * much;
}

/// For `Act::pack`: these shrink to nothing in a moment. Is anything left of them?
pub(super) fn away_with<const N: usize>(sizes: [&mut f32; N], dt: f32) -> bool {
    sizes.into_iter().fold(false, |left, s| {
        *s = (*s - dt / 0.3).max(0.0);
        left | (*s > 0.0)
    })
}

/// On a telephone hardly more than the duck itself goes onto the screen from side to side: there a scene first looks where
/// there is room for its face. (300 are usual, in 1/96 inch, and up to 540 on a short one, which shows a smaller duck. The
/// screens of computers are much wider.)
fn narrow(c: &Ctx) -> bool {
    c.area.w < 540.0 * c.area.scale
}

/// Over. If it is not where it lives, it walks there.
fn settles(c: &Ctx) -> Flow {
    if c.home.distance(c.spot) > 0.3 * c.unit { Flow::Then(Box::new(Walk::to(*c.home))) } else { Flow::Done }
}

// ---- it goes ----

/// Seconds: it says it; packs; has a last word about that; writes; walks.
const SAYS: f32 = 1.75;
const PACKS: f32 = 3.95;
const ADDS: f32 = 5.60;
const WRITES: f32 = 5.95;
const GOES: f32 = 7.75;
/// From here on it gets smaller and smaller behind the closing stalks, as if it went far away, down to so much of its size.
const FAR: f32 = 1.50;
const SMALL: f32 = 0.20;
/// So far from its middle it reaches while it turns round to go in.
const AROUND: f32 = 1.13;
/// So long after it has stepped between the reeds nothing of it is seen any more: then it has gone, and not before.
const SHUT: f32 = 2.12;
const SAD: Gait = Gait { hz: 2.2, step: 0.32, roll: 0.13, wing: 0.0, head: 0.0, ..walk::LOW };

#[derive(Clone, Copy, PartialEq, Debug)]
enum Leg {
    /// Gets up, says it, packs, writes.
    Packs,
    /// Most of the way, then it looks round and nods; the rest of the way.
    Out,
    On,
    /// Into the reeds.
    In,
    /// Somebody was kind: it stays.
    Stays,
}

/// Less than twenty seconds. One touch, or one press on the button, and it stays.
pub struct Leave {
    scene: Scene,
    side: f32,
    far: f32,
    leg: Leg,
    /// Seconds since this leg began, and what it looked like then.
    clock: f32,
    begin: Pose,
    legs: Legs,
    went: f32,
    nodded: bool,
    reeds: Reeds,
    /// How deep among the reeds it was when they kept it; and how much it stands still there, in somebody's hand.
    deep: f32,
    halts: f32,
    /// How large it is seen, so far away.
    size: f32,
    /// How much of the bundle, the straw and the letter is there; how the bundle swings on its shoulder; the letter is
    /// still open; it is on its back (0) or on the ground (1).
    has: f32,
    swing: f32,
    straw: f32,
    letter: f32,
    open: f32,
    down: f32,
    cloud: f32,
    /// What it leaves behind, and how far to the right of its place the nest is.
    camp: Camp,
    nest: f32,
    /// How high it is, standing there with its head hanging.
    top: f32,
}

impl Leave {
    pub fn new() -> Self {
        Leave {
            scene: Scene::default(),
            side: 0.0,
            far: 0.0,
            leg: Leg::Packs,
            clock: 0.0,
            begin: Pose::default(),
            legs: Legs::new(),
            went: 0.0,
            nodded: false,
            reeds: Reeds::default(),
            deep: 0.0,
            halts: 0.0,
            size: 1.0,
            has: 0.0,
            swing: 0.0,
            straw: 0.0,
            letter: 0.0,
            open: 1.0,
            down: 0.0,
            cloud: 1.0,
            camp: Camp::new(),
            nest: 0.0,
            top: Skin::feel().top(&droop(1.0)),
        }
    }

    fn turn(&mut self, to: Leg, c: &Ctx) {
        (self.leg, self.clock, self.begin) = (to, 0.0, c.plain);
    }

    /// The reeds have closed behind it. Until then it is there to be touched, and one touch keeps it; from here on nothing
    /// calls it back, and nothing of it is left under the pointer.
    fn gone(&self) -> bool {
        self.leg == Leg::In && self.clock >= SHUT
    }
    /// How far behind its place it is, going in among the reeds, and coming out again when they have kept it.
    fn depth(&self) -> f32 {
        match self.leg {
            Leg::In => 2.9 * smooth(0.45, 2.0, self.clock).powf(1.2),
            Leg::Stays => self.deep * smooth(1.0, 0.15, self.clock),
            _ => 0.0,
        }
    }
    /// It only looks as if it were there, and the reeds come as far before it (see `stalks`). It never leaves its place: they may
    /// want something else of it at any moment, and turning round for that it would swing out beside the reeds, as if it stood
    /// at the end of a long pole.
    fn recede(&self, p: &mut Pose) {
        let q = distant(self.depth());
        p.size *= q.x;
        p.at = p.at * q.x + Vec2::Y * q.y;
    }
    fn stalks(&self, rig: &mut Rig, cam: &Cam) {
        let mut cam = *cam;
        cam.near += self.depth();
        self.reeds.draw(rig, self.scene.reeds, &cam);
    }

    /// Up on its feet, a tired shake, a word; bundle, straw, letter.
    fn packs(&mut self, c: &mut Ctx) -> Pose {
        let (s, t) = (self.side, self.clock);
        let (near, far) = sides(s);
        // It pushes itself up, sinks back a little, and makes it at the second go.
        let rise = k!(t; 0 0, 0.5 0.55, 0.72 0.45, 1.25 1);
        let mut p = pass(&self.begin, &droop(s * 0.6), rise, k!(t; 0.1 0, 0.6 0.4, 0.8 0.35, 1.45 1));
        p.lean.x -= 0.25 * bump((t - 0.55) / 0.6);
        // Not much of a shake.
        let mut wet = Pose::default();
        gesture::pose("shake", &mut wet, (t - 0.95).max(0.0) * 1.35, s);
        let weak = 0.42 * smooth(0.95, 1.1, t) * smooth(2.2, 1.9, t);
        p.head += wet.head * weak;
        p.lean.y += wet.lean.y * weak;
        p.tail.x += wet.tail.x * weak;
        for i in 0..2 {
            p.wing[i].raise += wet.wing[i].raise * weak;
        }
        // It looks at them while it speaks.
        let up = k!(t; 1.5 0, 2.1 1, 3.7 1, 4.1 0);
        p.head.x += 0.24 * up;
        p.head.y -= 0.18 * s * up;
        p.head.z += 0.07 * s * up;
        p.yaw *= 1.0 - 0.6 * up;
        p.face = mien::SAD.mix(&mien::LOW.looking(0.0, 0.25), up).face;
        p.beak = 0.22 * (bump((t - SAYS - 0.05) / 0.28) + 0.8 * bump((t - SAYS - 0.42) / 0.26) + 0.9 * bump((t - SAYS - 0.80) / 0.34));
        let last = t - c.dt;
        let now = |at: f32| t >= at && last < at;
        if now(SAYS) {
            c.tell(Say::Leaving);
        }
        // Not the first time: then there is enough to take in. The button stays, and stays where it is.
        let adds = c.memory.trips > 0 && c.settings.talk;
        if let Some(reply) = c.bubble.reply().filter(|_| adds && now(ADDS)).map(str::to_string) {
            c.bubble.say_and_hear(lines::pick(Say::Packing, c.bags, c.rng).0, &reply, Some(Wish::Stay));
        }
        // The bundle comes from behind its back and swings up onto its shoulder.
        let u = t - PACKS;
        let reach = k!(u; 0 0, 0.35 1, 0.6 1, 1 0);
        p.yaw += 0.35 * s * smooth(0.0, 0.5, u);
        p.head.y += 0.35 * s * -reach;
        p.head.x -= 0.10 * reach;
        p.lean.x += 0.10 * reach;
        self.has = smooth(0.05, 0.25, u);
        self.swing = k!(u; 0.25 -1.5, 0.75 0.22, 0.95 -0.08, 1.12 0);
        // Cloth, and something heavy in it; a straw; paper; its beak on the stone, twice.
        c.score(last, t, &[
            (PACKS + 0.15, Sound::Rustle, 0.85, 0.50), (PACKS + 0.75, Sound::Thud, 1.25, 0.40), (PACKS + 1.35, Sound::Rustle, 1.8, 0.30),
            (WRITES + 0.35, Sound::Rustle, 1.6, 0.45), (WRITES + 1.12, Sound::Tick, 0.85, 0.40), (WRITES + 1.38, Sound::Tick, 0.90, 0.40),
        ]);
        if now(PACKS + 0.75) {
            c.soft.bounce(-1.1);
            c.soft.kick(Node::Butt, vec3(0.0, -0.6, 0.0));
        }
        let hold = smooth(0.2, 0.7, u);
        p.wing[near] = Wing { raise: lerp(p.wing[near].raise, 0.55 + 0.4 * reach, hold), swing: lerp(p.wing[near].swing, 0.95 - 1.6 * reach, hold), twist: 0.0 };
        // Down with its beak, and up with a straw in it.
        let dip = k!(u; 0.95 0, 1.25 1, 1.4 1, 1.75 0);
        self.straw = smooth(1.3, 1.45, u);
        // Then the letter: put down, closed, and a stone on it. It pats the stone twice.
        let v = t - WRITES;
        let bow = k!(v; 0 0, 0.45 1, 1.15 1, 1.6 0);
        self.letter = back_out((v - 0.35) / 0.35);
        self.open = smooth(1.15, 0.45, v);
        let pat = bump((v - 1.12) / 0.2) + bump((v - 1.38) / 0.2);
        p.yaw = lerp(p.yaw, ASIDE * s, bow);
        bows(&mut p, dip + bow);
        p.head.x -= 0.10 * pat;
        p.wing[far].raise += 0.35 * bow;
        p.wing[far].swing += 0.9 * bow + 0.25 * pat;
        p.face.eye.iter_mut().for_each(|e| e.upper -= 0.16 * (dip + bow));
        p.beak += 0.10 * bump((u - 1.28) / 0.2);
        if adds {
            // With a straw in its beak it only mumbles.
            p.beak += 0.10 * (bump((t - ADDS - 0.05) / 0.26) + bump((t - ADDS - 0.36) / 0.30));
        }
        p
    }

    /// What it looks like under its bundle, whatever its legs do.
    fn burden(&self, p: &mut Pose, better: f32) {
        let s = self.side;
        let (near, _) = sides(s);
        p.head.x -= lerp(0.24, 0.06, better);
        p.lean.x -= 0.05;
        p.tail = vec2(p.tail.x * 0.35, -0.2);
        p.tuft = droop(s).tuft * lerp(1.0, 0.75, better);
        p.face = mien::SAD.mix(&mien::LOW.strong(0.6), better).face;
        p.wing[near] = Wing { raise: 0.55, swing: 0.95, twist: 0.0 };
        (p.life, p.curious) = (0.0, 0.0);
    }

    /// The bundle comes off its shoulder, and everything is put away again.
    fn stays(&mut self, c: &mut Ctx) -> Pose {
        let (s, t) = (self.side, self.clock);
        let mut goal = droop(s * 0.3);
        goal.head = vec3(-0.02, -0.08 * s, 0.10 * s);
        goal.face = mien::LOW.mix(&mien::SMILE, 0.55).face;
        goal.tuft *= 0.6;
        // Half a beat late it turns round to them; if it was among the reeds already, they part for it once more.
        let mut p = pass(&self.begin, &goal, smooth(0.45, 1.05, t), smooth(0.35, 0.90, t));
        p.size = lerp(1.0, self.begin.size, smooth(0.7, 0.0, t));
        let far = self.deep.min(1.0);
        paddle(&mut p, t, far * hold(t - 0.15, 0.90, 0.15, 0.25));
        self.recede(&mut p);
        if far > 0.3 {
            c.score(t - c.dt, t, &[(0.10, Sound::Rustle, 0.90, 0.45)]);
        }
        p.lean.z += 0.12 * s * bump((t - 1.2) / 0.8);
        p.beak += 0.2 * (bump((t - 1.95) / 0.28) + 0.8 * bump((t - 2.3) / 0.3));
        self.down = smooth(1.15, 1.75, t);
        if t >= 1.75 && t - c.dt < 1.75 && self.has > 0.3 {
            c.soft.bounce(0.5);
            c.sound(Sound::Thud, 1.2, 0.40);
        }
        if t >= 1.9 && t - c.dt < 1.9 {
            c.tell(Say::Stay);
        }
        self.straw = self.straw.min(smooth(1.0, 0.8, t));
        self.letter = self.letter.min(smooth(1.3, 0.8, t));
        self.has = self.has.min(smooth(3.9, 3.4, t));
        self.reeds.up = self.reeds.up.min(smooth(0.9, 0.3, t - 0.4 * far));
        self.reeds.open = (self.reeds.open + 4.0 * far * c.dt).min(1.0) * smooth(0.8, 0.2, t - 0.4 * far);
        self.reeds.sway = 0.0;
        p
    }
}

impl Act for Leave {
    fn name(&self) -> &'static str {
        "leave"
    }
    fn bare(&self) -> bool {
        true
    }
    fn strays(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    /// It cannot be carried off with its bundle on its back: one touch is enough, it stays anyway.
    fn firm(&self) -> bool {
        true
    }
    fn movable(&self) -> bool {
        false
    }
    fn shows_duck(&self) -> bool {
        !self.gone()
    }
    /// Among the reeds the usual shadow would lie in the wrong place: it is not as deep in the picture as the duck.
    fn casts(&self) -> bool {
        self.leg != Leg::In && self.depth() < 0.02
    }
    fn room(&self) -> Room {
        self.scene.room()
    }
    fn crown(&self, _p: &Pose) -> f32 {
        self.top + lerp(TUFT, ABOVE + CLOUD, smooth(0.05, 0.3, self.cloud))
    }
    fn pack(&mut self, dt: f32) -> bool {
        away_with([&mut self.has, &mut self.straw, &mut self.letter, &mut self.reeds.up], dt) | self.camp.pack(dt)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            if c.mood.level > 0.0 {
                *c.pose = c.plain;
                return Flow::Done;
            }
            self.far = way(c.spot, &c.area, c.full());
            self.side = self.far.signum();
            self.nest = Camp::fit(c.spot, c.area, c.full()).x;
            self.camp.letter.x *= self.side;
            self.scene = Scene::new(0.0, self.far, self.nest, c.spot.x, c.unit);
            self.begin = c.plain;
        }
        // They have touched what they saw a moment ago: that counts before it takes its last step.
        if self.leg != Leg::Stays && !self.gone() && (c.touches.contains(&Touch::Stay) || c.mood.level > 0.0) {
            c.bubble.hush();
            self.deep = self.depth();
            self.turn(Leg::Stays, c);
            // (What it looks like without that: from here on it comes nearer.)
            let q = distant(self.deep);
            self.begin.size /= q.x;
            self.begin.at = (self.begin.at - Vec2::Y * q.y) / q.x;
        }
        // Fingers have hold of it: it stops, also between the reeds, and waits for what they want.
        let held = c.hand.busy();
        let dt = if held && self.leg == Leg::In { 0.0 } else { c.dt };
        self.clock += dt;
        if self.gone() && c.memory.trip.is_none() {
            // What people want of it now is to reach it at the pond.
            c.memory.trip = Some(Trip::new(c.now.unix, c.memory.trips == 0));
            c.memory.trips += 1;
            c.mood.snub = c.mood.snub.saturating_add(1);
            c.asks.push(Ask::Save);
        }
        // Seconds since it stands there and looks round.
        let mut halt = 0.0;
        let mut p = match self.leg {
            Leg::Packs => {
                let p = self.packs(c);
                if self.clock > GOES {
                    self.turn(Leg::Out, c);
                }
                p
            }
            Leg::Out | Leg::On => {
                let out = self.leg == Leg::Out;
                let to = if out { self.scene.home + self.far * 0.68 } else { self.scene.reeds };
                self.legs.turned = if out { 0.0 } else { self.side };
                let (dx, got) = stride(&mut self.legs, c, (!held).then_some(to), SAD, lerp(1.0, 0.45, self.went / self.far.abs()));
                self.went += dx.abs();
                self.scene.shift(dx);
                let mut p = *c.pose;
                if got.there > 0.0 && !held {
                    // It says no more now.
                    c.bubble.hush();
                    halt = got.there;
                }
                self.burden(&mut p, if out { smooth(0.15, 0.6, halt) } else { smooth(0.4, 0.0, self.clock) });
                self.legs.rise(&mut p);
                if out {
                    // It looks back once, and nods: do not worry.
                    p.head.x -= 0.34 * k!(halt; 0.72 0, 0.92 1, 1.02 0.85, 1.3 0);
                    if halt > 0.72 && !self.nodded {
                        self.nodded = true;
                        c.sound(Sound::Whisper, 0.95, 0.35);
                    }
                }
                p = pass(&self.begin, &p, smooth(0.0, 0.40, self.clock), smooth(0.0, 0.32, self.clock));
                if out && halt > 1.4 {
                    self.turn(Leg::On, c);
                } else if !out && halt > 0.30 {
                    self.turn(Leg::In, c);
                }
                p
            }
            Leg::In => {
                let t = self.clock;
                // Away from us, bowed, between the stalks, and deeper in until nothing of it is seen.
                let mut goal = Pose { yaw: 2.62 * self.side, squash: 0.95, ..droop(self.side) };
                self.burden(&mut goal, 0.0);
                goal.lean.x -= 0.10;
                let mut p = pass(&self.begin, &goal, smooth(0.0, 0.55, t), smooth(0.0, 0.40, t));
                // Turning round it reaches further than on its way there, and the edge of the screen may be close behind the reeds.
                p.at.x -= self.side * (AROUND - c.free(self.side)).clamp(0.0, AROUND - EDGE) * smooth(0.0, 0.3, t);
                glide(&mut self.halts, held as u8 as f32, 0.05, c.dt);
                paddle(&mut p, t, smooth(0.05, 0.3, t) * (1.0 - self.halts));
                p.size = lerp(1.0, SMALL, ((t - FAR) / (SHUT - FAR)).clamp(0.0, 1.0).powf(1.3));
                sink(&mut p, smooth(1.0, 1.9, t));
                // (Less so the smaller it gets: between the feet of the stalks one sees through.)
                p.at.y += 0.07 * (1.0 - p.size);
                self.recede(&mut p);
                self.reeds.open = k!(t; 0.1 0, 0.6 1, 1.15 0.9, 1.75 0);
                self.reeds.sway = 0.30 * self.side * sways(t - 1.45, 3.0, 0.62) + 0.05 * osc(t, 2.0) * smooth(1.6, 0.9, t);
                // The reeds are its door: they part, and close behind it.
                c.score(t - dt, t, &[(0.20, Sound::Rustle, 0.90, 0.50), (1.40, Sound::Rustle, 0.70, 0.55)]);
                self.reeds.up = self.reeds.up.min(smooth(4.0, 3.5, t));
                if t > 4.05 {
                    // Its place is where the letter lies.
                    let home = self.scene.home;
                    self.scene.shift(home);
                    c.walk.x += home;
                    *c.home = c.spot + *c.walk * c.unit;
                    c.asks.push(Ask::Save);
                    // Now there is a sign, too.
                    self.camp.step(c, 0.0);
                    (self.has, self.straw, self.letter) = (0.0, 0.0, 0.0);
                    return Flow::Then(Box::new(Away::with(std::mem::replace(&mut self.camp, Camp::new()))));
                }
                p
            }
            Leg::Stays => self.stays(c),
        };
        let walks = matches!(self.leg, Leg::Out | Leg::On);
        // The reeds are there before it looks round.
        if walks && self.went > 0.35 * self.far.abs() {
            glide(&mut self.reeds.up, 1.0, 0.13, c.dt);
            self.reeds.sway = 0.10 * sways(self.reeds.up * 1.2, 1.0, 1.2) + 0.03 * osc(c.t, 0.4);
        }
        // Its nest is left behind as soon as there is room for it, and pushes the letter aside.
        if self.camp.begun() || walks && (self.scene.home + self.nest).abs() > 1.45 {
            self.camp.step(c, self.scene.home);
        }
        if self.leg == Leg::Stays {
            self.camp.pack(0.0);
        }
        p.life = 0.0;
        p.curious = 0.0;
        self.size = p.size;
        *c.pose = p;
        // The rain stops when it gets up, and the puddle dries: its letter must not lie in the water. The cloud comes
        // along for a while, thinner and thinner.
        let cloud = match self.leg {
            Leg::Packs => lerp(1.0, 0.55, smooth(0.2, 4.0, self.clock)),
            Leg::Out => lerp(0.55, 0.34, smooth(0.0, 0.8, halt)),
            Leg::On => 0.30,
            Leg::In => 0.0,
            Leg::Stays => 0.42,
        };
        self.cloud = cloud;
        let pool = if self.leg == Leg::Packs { smooth(WRITES - 1.0, 0.3, self.clock) } else { 0.0 };
        c.sky.want(Sky { cloud, over: vec2(0.05, self.top + ABOVE), rain: 0.0, pool, pool_x: self.scene.home });
        if self.leg == Leg::Stays && self.clock > 4.1 { Flow::Then(Box::new(super::gloom::Low::new(true))) } else { Flow::Stay }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if !self.casts() {
            let near = if self.leg == Leg::In { smooth(1.0, 0.2, self.clock) } else { smooth(0.55, 0.0, self.depth()) };
            shade(c, body, cam, vec2(-1.0, 1.0) * look::SHOULDER.x, 0.34 * near);
        }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.stalks(rig, cam);
        self.camp.props(rig, cam);
        if self.letter > 0.01 && !self.camp.begun() {
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(self.letter), Quat::IDENTITY, self.camp.letter);
            bundle::letter(rig, &place, self.open, &cam.before(self.scene.home));
        }
        if self.gone() {
            return;
        }
        if self.has > 0.01 {
            // On the shoulder that is nearer to us; it comes there from behind its back. It hangs half a unit down.
            let m = -self.side;
            let shoulder = look::SHOULDER * vec3(m, 1.0, 1.0);
            let (back, on) = (vec3(m * 0.05, shoulder.y + 0.15, -0.70), shoulder + vec3(m * 0.12, 0.06, 0.0));
            let on = rig.beside(back.lerp(on, smooth(-1.5, -0.1, self.swing)));
            let lies = vec3(m * (look::SHOULDER.x + 0.32), 0.50, 0.10);
            let at = Vec3::from(on.translation).lerp(lies, self.down) + Vec3::Y * 0.25 * bump(self.down);
            // (As much smaller as it is itself.)
            let turn = Quat::from_mat3a(&(on.matrix3 * (1.0 / self.size.max(0.001)))) * Quat::from_rotation_x(self.swing);
            bundle::bundle(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(self.has * self.size), turn, at), cam);
        }
        if self.straw > 0.01 {
            let held = rig.hook(Hook::Beak) * Affine3A::from_scale(Vec3::splat(self.straw));
            bundle::straw(rig, &held, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.camp.begun() {
            self.camp.front(c, cam);
            self.camp.covered(c);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.camp.air(c, cam);
    }
}

// ---- it comes back ----

/// Out of the reeds, home into its nest, and a small thing put down. At night, or when nobody is there, it only comes
/// home; what it has brought waits in the memory (`Memory::gift`) until somebody can be given it (`Give`).
pub struct Back {
    scene: Scene,
    /// All it has left behind stands there until it comes past; and where the nest is, from its place (right, up).
    camp: Camp,
    nest: Vec2,
    side: f32,
    /// 0 the reeds move; 1 it peeps out and waits; 2 comes out; 3 walks home; 4 hops into the nest.
    leg: u8,
    clock: f32,
    begin: Pose,
    legs: Legs,
    /// The way it walks, and how much of that lies behind it; then the way it hops, up counts up.
    far: f32,
    went: f32,
    hop: Vec2,
    reeds: Reeds,
    /// How far they leaned when this leg began: they swing on from there.
    leaned: f32,
    /// Cut short, it was so far behind them: they still come as far before it (see `nears`).
    deep: f32,
    seen: bool,
    /// Not a sound: it is night, or nobody is there.
    quiet: bool,
}

impl Back {
    pub fn new() -> Self {
        Self::with(Camp::new())
    }
    /// `camp`: what stands there (away.rs).
    pub fn with(camp: Camp) -> Self {
        Back {
            scene: Scene::default(),
            camp,
            nest: Vec2::ZERO,
            side: 0.0,
            leg: 0,
            clock: 0.0,
            begin: Pose::default(),
            legs: Legs::new(),
            far: 0.0,
            went: 0.0,
            hop: Vec2::ZERO,
            reeds: Reeds::default(),
            leaned: 0.0,
            deep: 0.0,
            seen: false,
            quiet: false,
        }
    }
    /// How far behind its place it stands, coming out of the reeds.
    fn depth(&self) -> f32 {
        match self.leg {
            0 => 2.5,
            1 => lerp(2.5, PEEPS, smooth(0.0, 0.8, self.clock)),
            2 => lerp(PEEPS, 0.0, smooth(0.1, 0.85, self.clock)),
            _ => 0.0,
        }
    }
    fn turn(&mut self, to: u8, c: &Ctx) {
        (self.leg, self.clock, self.begin, self.leaned) = (to, 0.0, c.plain, self.reeds.sway);
    }
}

/// From here on it is there, behind the reeds that have come up.
const COMES: f32 = 1.0;
/// While it peeps out: how far behind the front stalks it stands, and how far they are parted.
const PEEPS: f32 = 0.70;
const GAP: f32 = 0.20;
const HOMEWARDS: Gait = Gait { hz: 2.4, step: 0.31, roll: 0.17, wing: 0.10, ..walk::CALM };
/// It takes off so far from the middle of the nest, before its rim.
const RIM: f32 = 1.05;

/// Over the rim and down into the straw, then it shuffles until it sits well, and looks up: home. `s`: the side it comes
/// to. How far it has flown (0 to 1), too.
pub(crate) fn nests(s: f32, t: f32) -> (Pose, f32) {
    let go = ((t - 0.22) / 0.36).clamp(0.0, 1.0);
    let (up, sits) = (4.0 * go * (1.0 - go), smooth(0.4, 1.0, go));
    let cosy = k!(t; 0.85 0, 1.0 1, 1.65 1, 1.95 0);
    let shuffle = osc(t, 3.0) * cosy;
    let mut p = Pose {
        at: vec2(0.0, 0.60 * up - 0.10 * sits),
        yaw: 0.98 * s * smooth(0.75, 0.40, t),
        squash: k!(t; 0 1, 0.2 0.82, 0.3 1.08, 0.5 1.05, 0.66 0.80, 0.84 1.03, 1.0 0.96),
        lean: vec3(k!(t; 0 0, 0.2 -0.24, 0.36 -0.10, 0.56 0.06, 0.7 -0.10, 0.95 0), 0.0, 0.11 * shuffle),
        head: vec3(k!(t; 0 0, 0.2 0.16, 0.5 0, 0.66 -0.14, 0.9 0.02), 0.0, -0.13 * shuffle),
        tail: vec2(0.6 * osc(t, 6.0) * smooth(0.7, 0.9, t), 0.2 * sits),
        wing: [Wing { raise: 0.95 * k!(t; 0.16 0, 0.32 1, 0.52 0.8, 0.80 0.1, 1.0 0.12), swing: -0.3 * up, twist: 0.0 }; 2],
        // It draws them in under its belly: they disappear in the straw.
        foot: [Foot { at: vec3(0.0, 0.05 * sits, -0.10 * up - 0.46 * sits), pitch: -0.9 * up, yaw: 0.0 }; 2],
        face: mien::SMILE.face,
        life: smooth(1.9, 2.2, t),
        curious: smooth(1.9, 2.2, t),
        ..Pose::default()
    };
    grin(&mut p, cosy);
    // It sits in the middle of the ring, a little further back than the ground it came along.
    deeper(&mut p, -0.16 * sits);
    (p, go)
}

impl Act for Back {
    fn name(&self) -> &'static str {
        "back"
    }
    fn bare(&self) -> bool {
        true
    }
    fn strays(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn movable(&self) -> bool {
        false
    }
    fn shows_duck(&self) -> bool {
        self.seen
    }
    fn casts(&self) -> bool {
        self.seen && self.leg > 1
    }
    fn pack(&mut self, dt: f32) -> bool {
        // (The first question comes while the last picture still stands.)
        if dt > 0.0 {
            self.deep = self.depth();
        }
        away_with([&mut self.reeds.up], dt) | self.camp.pack(dt)
    }
    fn daylight(&self) -> f32 {
        self.camp.light()
    }
    fn room(&self) -> Room {
        // For one picture there is only the camp: then the scene is large enough for both.
        if self.side == 0.0 { Room::default().with(self.camp.room()) } else { self.scene.room() }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let first = self.side == 0.0;
        if first {
            c.memory.home = c.now.unix;
            c.mood.home(c.now);
            // Something may still have waited to be given: that is not lost, but put with the others.
            let waited = c.memory.gift.take();
            c.memory.souvenirs.extend(waited);
            c.memory.gift = Some(find(c));
            c.asks.push(Ask::Save);
            // It comes from where it went: the reeds stand on the same side of its place. Has nobody seen it go, it may still
            // have to become smaller for this screen: the way is as long as it will be then.
            let full = c.full();
            let far = way(*c.home, &c.area, full);
            self.side = far.signum();
            *c.walk = (*c.home - c.spot) / c.unit + vec2(far * (full / c.unit), 0.0);
            self.nest = Camp::fit(*c.home, c.area, full) + vec2(0.04, 0.0);
            self.scene = Scene::new(-far, 0.0, self.nest.x, c.spot.x + c.walk.x * c.unit, full);
            self.quiet = c.night || c.world.quiet > 300.0 || c.world.hush;
        }
        self.clock += c.dt;
        let (s, t) = (self.side, self.clock);
        // The reeds come up; a beak looks out of them; they part; two wing beats over the rim of the nest.
        let heard: &[(f32, Sound, f32, f32)] = match self.leg {
            _ if self.quiet => &[],
            0 => &[(0.15, Sound::Rustle, 0.75, 0.40)],
            1 => &[(0.55, Sound::Rustle, 1.3, 0.35)],
            2 => &[(0.10, Sound::Rustle, 0.90, 0.50)],
            3 => &[],
            _ => &[(0.22, Sound::Flap, 1.1, 0.35)],
        };
        c.score(t - c.dt, t, heard);
        let hidden = Pose { squash: 0.86, lean: vec3(-0.2, 0.0, 0.0), head: vec3(0.1, 0.0, 0.0), life: 0.4, curious: 0.0, ..Pose::default() };
        let peep = Pose { squash: 0.88, lean: vec3(-0.34, 0.0, 0.0), head: vec3(0.30, 0.0, 0.12 * s), crane: vec3(0.0, 0.02, 0.16), life: 0.8, curious: 0.7, ..Pose::default() };
        let near = c.hand.pointer.is_some_and(|q| q.distance(c.spot - vec2(0.0, c.unit)) < 2.6 * c.unit);
        let leans = self.leaned * smooth(0.40, 0.0, t);
        let mut over = false;
        let p = match self.leg {
            0 => {
                self.reeds.up = back_out(t / 0.7);
                self.reeds.sway = 0.24 * s * sways(t - 0.65, 2.0, 0.68);
                // From far away behind them, as it went.
                self.seen = t > COMES;
                let size = lerp(SMALL, 1.0, smooth(COMES, 1.75, t));
                let mut p = Pose { size, ..hidden };
                // (However small it is, it is so far behind them.)
                deeper(&mut p, -self.depth() / size);
                sink(&mut p, size);
                if t > 1.75 {
                    self.turn(1, c);
                }
                p
            }
            1 => {
                // Only the beak and the eyes; it waits until somebody comes nearer.
                let mut p = pass(&hidden, &peep, smooth(0.1, 0.8, t), smooth(0.35, 0.95, t));
                deeper(&mut p, -self.depth());
                sink(&mut p, smooth(0.7, 0.0, t));
                paddle(&mut p, t, smooth(0.85, 0.6, t) * 0.7);
                self.reeds.open = GAP * smooth(0.45, 0.95, t);
                self.reeds.sway = leans + 0.03 * osc(t, 0.5);
                if t > if self.quiet { 1.7 } else if near { 2.1 } else { 8.9 } {
                    self.turn(2, c);
                    if !self.quiet {
                        c.sound(Sound::Return, 1.0, 0.75);
                    }
                }
                p
            }
            2 => {
                // Parted, the reeds reach as far as its sign.
                self.camp.clear(0.0, 1.5);
                let mut p = pass(&self.begin, &Pose::default(), smooth(0.0, 0.5, t), smooth(0.0, 0.5, t));
                (p.hips, p.foot) = (Vec3::ZERO, Pose::default().foot);
                p.lean.x -= 0.12 * bump(t / 0.9);
                deeper(&mut p, -self.depth());
                paddle(&mut p, t, smooth(0.0, 0.2, t) * smooth(0.95, 0.75, t));
                self.reeds.open = lerp(GAP, 1.0, smooth(0.0, 0.35, t)) * smooth(1.25, 0.6, t);
                self.reeds.sway = leans + 0.14 * -s * sways(t - 0.6, 1.0, 0.8);
                if t > 0.95 {
                    self.turn(3, c);
                    let to = self.scene.home + self.nest.x;
                    self.far = (to.abs() - RIM).max(0.0);
                    self.legs.turned = to.signum();
                }
                p
            }
            3 => {
                let far = self.went / self.far.max(0.1);
                let to = (self.far - self.went) * self.legs.turned;
                let (dx, got) = stride(&mut self.legs, c, Some(to), HOMEWARDS, lerp(1.0, 0.40, far));
                self.scene.shift(dx);
                self.went += dx.abs();
                self.reeds.open = (self.reeds.open - 3.0 * c.dt).max(0.0);
                self.reeds.sway = leans + 0.10 * -s * sways(t, 2.0, 0.7);
                self.reeds.up = self.reeds.up.min(smooth(0.95, 0.60, far));
                self.camp.clear(0.0, 0.80);
                mien::SMILE.on(c.pose, 0.7 * smooth(0.0, 0.2, t));
                if got.there > 0.20 {
                    self.turn(4, c);
                    self.hop = vec2(self.scene.home, 0.0) + self.nest;
                    self.went = 0.0;
                }
                *c.pose
            }
            _ => {
                let (p, go) = nests(self.hop.x.signum(), t);
                let by = self.hop * (go - std::mem::replace(&mut self.went, go));
                self.scene.shift(by.x);
                *c.walk += vec2(by.x, -by.y);
                self.reeds.up = self.reeds.up.min(smooth(0.3, 0.0, t));
                self.camp.full = smooth(0.55, 0.72, t);
                if t >= 0.58 && t - c.dt < 0.58 {
                    // It is home: all that stands around the nest is put away. The nest only when it gets up again.
                    self.camp.touch(Thing::Nest);
                    self.camp.clear(0.0, 9.0);
                    c.soft.bounce(-1.4);
                    c.soft.kick(Node::Belly, vec3(0.0, -0.9, 0.0));
                    if !self.quiet {
                        c.sound(Sound::Rustle, 1.1, 0.50);
                    }
                }
                over = t > 2.25;
                pass(&self.begin, &p, smooth(0.0, 0.12, t), smooth(0.0, 0.12, t))
            }
        };
        *c.pose = p;
        // (Its nest stands still while everything becomes smaller.)
        let still = if self.leg == 0 { c.full() / c.unit } else { 1.0 };
        self.camp.step(c, self.scene.home * still);
        if first {
            // The reeds have come up where something stands, if the screen is small.
            self.camp.clear(0.0, 1.1);
            c.memory.trip = None;
        }
        if !over {
            return Flow::Stay;
        }
        // Straight to bed; or it stays by itself for a while, and gives it to them later (brain::urge).
        if c.night {
            Flow::Then(Box::new(Sleep::new(if c.world.quiet < 120.0 { "" } else { "asleep" })))
        } else if self.quiet || c.world.typing {
            settles(c)
        } else {
            Flow::Then(Box::new(Give::new()))
        }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let mut before = *cam;
        before.near += self.deep;
        self.reeds.draw(rig, self.scene.reeds, &before);
        self.camp.props(rig, cam);
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        if self.camp.begun() {
            self.camp.front(c, cam);
            self.camp.covered(c);
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.camp.air(c, cam);
    }
}

/// What it brings: first what it has not brought yet.
fn find(c: &mut Ctx) -> u8 {
    let has = &c.memory.souvenirs;
    let all = 0..souvenir::NAMES.len() as u8;
    let mut may: Vec<u8> = all.clone().filter(|v| !has.contains(v)).collect();
    if may.is_empty() {
        may = all.filter(|v| has.last() != Some(v)).collect();
    }
    *c.rng.pick(&may)
}

/// What has it done last: come home from the pond, or found something by itself? What it has for them is from there.
fn from_pond(m: &Memory, now: Now) -> bool {
    m.home > 0.0 && today(now.later(m.home - now.unix)) >= m.found
}

/// It is on its way home, or has come home and not told them yet: with that it greets them.
pub fn greets(p: &Pet) -> bool {
    p.doing() == "back" || (p.doing() == "give" || p.memory.gift.is_some()) && from_pond(&p.memory, p.now)
}

/// It gives them what it has brought from the pond, or has found by itself (`Memory::gift`).
pub struct Give {
    kind: Option<u8>,
    /// It puts it down on this side: to the right, or to the left if there is not enough room for its head.
    side: f32,
    /// From the pond: then the first thing it says is that it is back.
    pond: bool,
    begin: Pose,
    /// How much of it is there; how far it has been put down.
    there: f32,
    down: f32,
    /// When its first words have been read: these, or its greeting.
    read: f32,
    pulled: bool,
}

impl Give {
    pub fn new() -> Self {
        Give { kind: None, side: 1.0, pond: false, begin: Pose::default(), there: 0.0, down: 0.0, read: 6.0, pulled: false }
    }
}

impl Act for Give {
    fn name(&self) -> &'static str {
        "give"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        !self.pulled
    }
    fn room(&self) -> Room {
        TALL
    }
    fn pack(&mut self, dt: f32) -> bool {
        away_with([&mut self.there], dt)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let kind = match self.kind {
            Some(k) => k,
            None => {
                let k = c.memory.gift.unwrap_or_else(|| find(c));
                (self.kind, self.begin) = (Some(k), c.plain);
                c.memory.gift = Some(k);
                if narrow(c) && c.free(1.0) < BOWS.min(c.free(-1.0)) {
                    self.side = -1.0;
                }
                self.pond = from_pond(c.memory, c.now);
                k
            }
        };
        self.pulled = c.hand.far();
        let t = c.t;
        // From under its wing into the beak, and down before their feet.
        let wing = k!(t; 0.2 0, 0.6 1, 1.1 1, 1.5 0);
        let bow = k!(t; 1.35 0, 1.85 1, 2.05 1, 2.5 0);
        // It looks at the present as it begins to speak of it.
        let look = k!(t - if self.pond { self.read } else { 2.55 }; 0.05 0, 0.35 1, 0.95 1, 1.35 0);
        self.there = back_out((t - 0.85) / 0.25);
        self.down = smooth(1.85, 1.98, t);
        let mut p = Pose { face: mien::SMILE.face, ..Pose::default() };
        let s = self.side;
        p.yaw = s * lerp(0.22 * wing, ASIDE, bow);
        p.wing[(s < 0.0) as usize] = Wing { raise: 0.95 * wing, swing: 0.35 * wing, twist: 0.0 };
        p.head = vec3(-0.30 * wing - 0.26 * look, 0.72 * s * wing, s * (-0.14 * wing + 0.10 * k!(t; 3.8 0, 4.2 1, 5.6 1, 6.0 0)));
        p.lean.x = -0.05 * look;
        bows(&mut p, bow);
        p.beak = 0.14 * smooth(0.8, 0.9, t) * smooth(2.02, 1.92, t) + 0.22 * bump((t - 1.92) / 0.22);
        p.tail.x = 0.7 * osc(t, 5.5) * (hold(t - 2.4, 0.9, 0.15, 0.5) + hold(t - self.read, 1.2, 0.15, 0.6));
        p.curious = 1.0 - wing.max(bow).max(look);
        if c.at(1.95) {
            let given = c.memory.gift.take();
            c.memory.souvenirs.extend(given);
            c.asks.push(Ask::Save);
            c.sound(Sound::Tick, 0.9, 0.25);
            c.soft.bounce(0.5);
        }
        if c.at(2.55) && !c.world.hush {
            c.tell(if self.pond { Say::Back } else { Say::Found });
            self.read = 2.55 + 2.2 + 0.16 * c.bubble.words().map_or(0, |w| w.chars().count()) as f32;
            // (They may want to answer its greeting.)
            self.read += if self.pond { 3.0 } else { 0.0 };
        }
        if self.pond && t > 2.55 && !c.world.hush && c.bubble.words().is_none() {
            // They have read it, or answered: it goes on.
            self.read = self.read.min(t + 0.3);
        }
        // The words that belong to the present.
        let (words, reply) = lines::nth(Say::Gift, kind as usize);
        if c.at(self.read) && !c.world.hush {
            if self.pond {
                if reply.is_empty() { c.say(words) } else { c.bubble.say_and_hear(words, reply, None) }
            }
            c.sound(Sound::Chuckle, 1.0, 0.4);
        }
        // Then it is put with the others: the menu shows them.
        let end = self.read + if self.pond { 2.2 + 0.16 * words.chars().count() as f32 } else { 1.2 };
        if c.at(end) {
            for _ in 0..3 {
                c.fx.pop(Bit::Star, vec2(GIFT.x * s, GIFT.y + 0.1), c.rng);
            }
        }
        self.there *= smooth(end + 0.15, end - 0.05, t);
        let come = smooth(0.0, 0.35, t);
        *c.pose = pass(&self.begin, &p, come, come);
        if t > end + 0.5 { settles(c) } else { Flow::Stay }
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let Some(kind) = self.kind else { return };
        if self.there > 0.01 {
            let held = rig.hook(Hook::Beak);
            let at = Vec3::from(held.translation).lerp(GIFT * vec3(self.side, 1.0, 1.0), self.down);
            let turn = Quat::from_mat3a(&held.matrix3).slerp(Quat::from_rotation_x(0.35), self.down);
            souvenir::draw(kind as usize, rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(self.there), turn, at), cam);
        }
    }
}

// ---- friends again ----

/// It runs up to the pointer and leans its head against it.
pub struct MadeUp {
    side: f32,
    begin: Pose,
    /// Where it runs to (pixels).
    run: Option<Vec2>,
    legs: Legs,
    /// Seconds since it leans there.
    clock: f32,
    hearts: f32,
    pulled: bool,
    /// Leaning over, its cheek is so far to the side; and it is so high.
    cheek: f32,
    top: f32,
    /// So much further than that its neck stretches, to the pointer.
    more: f32,
}

/// It does not run further from its place than this (1/96 inch).
const NEAR: f32 = 240.0;
/// Rubbing its cheek it needs so much more room beside it than that is wide; and so much on the side to which it runs: its
/// head goes before it (duck units).
const RUBS: f32 = 0.07;
const AHEAD: f32 = 1.10;

/// It leans over to the side `s` with all its weight.
fn snug(s: f32) -> Pose {
    Pose {
        yaw: 0.16 * s,
        lean: vec3(0.0, 0.0, -0.19 * s),
        head: vec3(0.05, 0.02 * s, -0.30 * s),
        crane: vec3(0.10 * s, 0.0, 0.03),
        tail: vec2(0.0, 0.4),
        curious: 0.0,
        ..Pose::default()
    }
}

impl MadeUp {
    pub fn new() -> Self {
        let (skin, p) = (Skin::feel(), snug(1.0));
        MadeUp { side: 0.0, begin: Pose::default(), run: None, legs: Legs::new(), clock: 0.0, hearts: 0.35, pulled: false, cheek: skin.far(&p, 1.0), top: skin.top(&p), more: 0.0 }
    }

    /// How much further its neck stretches to a pointer at `q`, or draws back: on a telephone not over the edge.
    fn stretch(&self, c: &Ctx, q: Vec2) -> f32 {
        let room = if narrow(c) { c.free(self.side) - self.cheek - RUBS } else { f32::MAX };
        ((q.x - c.spot.x) / c.unit * self.side - self.cheek).min(room).clamp(-0.12, 0.16)
    }
    /// The place next to `x` where all of its face is on the screen of a telephone: leaning over to its side, and on its way
    /// there.
    fn holds(&self, c: &Ctx, x: f32) -> f32 {
        let edge = |side: f32, need: f32| c.area.x + if side > 0.0 { c.area.w } else { 0.0 } - side * need * c.full();
        let s = self.side;
        // On the other side it needs no more than it has, if it does not run that way.
        let (runs, leans) = (edge(-s, AHEAD.min(c.free(-s))), edge(s, self.cheek + RUBS));
        // If there is not room for both, its cheek comes first.
        if s > 0.0 { x.max(runs).min(leans) } else { x.min(runs).max(leans) }
    }
}

impl Act for MadeUp {
    fn name(&self) -> &'static str {
        "madeup"
    }
    fn bare(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        !self.pulled
    }
    fn room(&self) -> Room {
        TALL
    }
    fn pace(&self) -> f32 {
        60.0
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // A finger that has been lifted off the glass is nowhere, like a mouse that has left the page.
        let there = c.hand.pointer.filter(|q| c.areas.iter().any(|a| a.off(*q) < c.unit));
        if self.side == 0.0 {
            (self.side, self.begin) = (people(c), c.plain);
            let near = NEAR * c.area.scale;
            let mut to = c.hand.pointer.map(|q| (q.x - self.side * self.cheek * c.unit).clamp(c.home.x - near, c.home.x + near));
            // Somewhere right beside it is as good as there.
            let mut least = 0.2;
            if narrow(c) {
                if there.is_none() {
                    // It leans over where it stands, to the side with more room.
                    (self.side, to) = (if c.free(1.0) > c.free(-1.0) { 1.0 } else { -1.0 }, None);
                }
                to = Some(self.holds(c, to.unwrap_or(c.spot.x)));
                if (self.holds(c, c.spot.x) - c.spot.x).abs() > 0.5 {
                    least = 0.0;
                }
            } else if let Some(q) = c.hand.pointer {
                self.more = self.stretch(c, q);
            }
            self.run = to.map(|x| vec2(x, c.spot.y)).filter(|to| to.distance(c.spot) > least * c.unit);
        }
        self.pulled = c.hand.far();
        if self.run.is_some() {
            let s = self.legs.go(c, self.run, walk::RUN);
            mien::HAPPY.put(c.pose);
            if s.there > 0.0 {
                (self.run, self.begin) = (None, c.plain);
            }
            return Flow::Stay;
        }
        self.clock += c.dt;
        let (t, s) = (self.clock, self.side);
        let on = k!(t; 0 0, 0.35 1, 3.8 1, 4.35 0);
        // As far over to the pointer as its neck goes. When that leaves the screen its head stays where it is.
        if let Some(q) = there {
            self.more = self.stretch(c, q);
        }
        let more = self.more;
        let rub = osc(t, 0.95) * on;
        let mut p = Pose::default().mix(&snug(s), on);
        p.head += vec3(0.03, 0.0, -0.06 * s) * rub;
        p.crane += vec3(more * s * on, 0.02 * rub, 0.0);
        p.tail.x = 0.5 * osc(t, 4.0) * on;
        p.wing.iter_mut().for_each(|w| w.raise += 0.22 * on);
        // With all of its face, but its beak stays shut.
        p.face = p.face.mix(&mien::LAUGH.face, on);
        if t >= 0.25 && t - c.dt < 0.25 {
            c.soft.kick(if s > 0.0 { Node::CheekL } else { Node::CheekR }, vec3(-1.6 * s, 0.2, 0.0));
            c.sound(Sound::Chuckle, 1.0, 0.5);
        }
        // Words come when most of the hearts have flown away, or they would cover them; it still leans there then.
        if t >= 2.4 && t - c.dt < 2.4 {
            c.tell(Say::MadeUp);
        }
        self.hearts -= c.dt;
        if self.hearts < 0.0 && t < 1.2 {
            self.hearts = 0.22;
            let at = vec2((0.45 + c.rng.range(-0.28, 0.28)) * s, self.top - 0.05);
            c.fx.pop(Bit::Heart, at, c.rng);
        }
        if c.poke.is_some() {
            c.fx.pop(Bit::Heart, vec2(0.4 * s, self.top), c.rng);
        }
        *c.pose = pass(&self.begin, &p, smooth(0.0, 0.25, t), smooth(0.0, 0.2, t));
        if t < 4.8 {
            return Flow::Stay;
        }
        settles(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::Part;

    const NOON: Now = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
    /// Telephones: how wide, how much bigger everything is there than on a desktop, its size; and where it stands, between
    /// the left edge (0) and the right one (1). On a short one everything is smaller.
    fn phones(places: &[f32]) -> impl Iterator<Item = (f32, f32, u8, f32)> + '_ {
        let tall = [(360.0, 1.2, 1), (390.0, 1.3, 0), (390.0, 1.3, 1), (390.0, 1.3, 2), (430.0, 1.4, 1)];
        let short = [(360.0, 0.8, 1), (360.0, 0.8, 2), (375.0, 0.86, 1), (430.0, 0.8, 1)];
        let all = tall.into_iter().chain(short);
        all.flat_map(move |(wide, scale, size)| places.iter().map(move |x| (wide, scale, size, *x)))
    }
    /// The finger is off the glass.
    const NOWHERE: Vec2 = Vec2::splat(-1e5);

    struct Life {
        p: Pet,
        secs: f64,
    }

    impl Life {
        /// Between the left edge of the screen (0) and the right one (1), as near as it can stand there.
        fn at(wide: f32, scale: f32, size: u8, across: f32) -> Self {
            let mut p = Pet::new(3, NOON);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: wide, h: 800.0, scale }];
            (p.settings.size, p.settings.talk) = (size, false);
            p.mood.set(60.0);
            p.come_home();
            let unit = p.unit();
            p.home = vec2(lerp(unit, wide - unit, across), 780.0);
            p.spot = p.home;
            p.come_home();
            let mut l = Life { p, secs: 0.0 };
            l.run(30);
            l
        }
        fn run(&mut self, ticks: usize) {
            for _ in 0..ticks {
                self.secs += 1.0 / 60.0;
                self.p.tick(1.0 / 60.0, NOON.later(self.secs));
            }
        }
        /// Plays it to the end. From where to where its face was seen on the desktop, with beak and curl.
        fn face(&mut self, act: Box<dyn Act>, mut also: impl FnMut(&mut Pet, f32)) -> Vec2 {
            self.p.play(act, 0.2);
            let (name, from) = (self.p.doing(), self.secs);
            let mut seen = vec2(f32::MAX, f32::MIN);
            while self.p.doing() == name {
                also(&mut self.p, (self.secs - from) as f32);
                self.run(3);
                let cam = self.p.desk_cam();
                self.p.rig.bend(&self.p.pose, &self.p.soft, &cam);
                for part in [Part::Skin, Part::BeakTop, Part::BeakLow, Part::Tuft] {
                    let spots = self.p.rig.flesh(part).pos.iter().zip(self.p.rig.now(part, &cam));
                    for x in spots.filter(|(rest, _)| rest.y > look::NECK_BAND[1]).map(|(_, now)| cam.at(now).x) {
                        seen = vec2(seen.x.min(x), seen.y.max(x));
                    }
                }
            }
            seen
        }
    }

    /// Friends again it runs up to the pointer and leans its head against it. On a telephone there may be no room for that,
    /// and nobody's finger either: all of its face stays on the screen from the first moment to the last.
    #[test]
    fn its_whole_face_stays_on_the_screen_when_it_leans() {
        let mut bad = vec![];
        for (wide, scale, size, across) in phones(&[0.0, 0.5, 1.0]) {
            // Where the pointer is: nowhere from the start, or soon; on this side of it or on that one; at an edge.
            for (from, to) in [(NOWHERE, NOWHERE), (vec2(-0.5, -1.0), NOWHERE), (vec2(0.5, -1.0), NOWHERE), (vec2(-0.5, -1.0), vec2(-0.5, -1.0)), (vec2(0.5, -1.0), vec2(0.5, -1.0)), (vec2(-9.0, -1.0), vec2(9.0, -1.0))] {
                let mut l = Life::at(wide, scale, size, across);
                let (spot, unit) = (l.p.spot, l.p.unit());
                let place = |d: Vec2| if d == NOWHERE { d } else { (spot + d * unit).clamp(vec2(2.0, 0.0), vec2(wide - 2.0, 800.0)) };
                l.p.hand.pointer = Some(place(from));
                let seen = l.face(Box::new(MadeUp::new()), |p, t| p.hand.pointer = Some(place(if t < 1.0 { from } else { to })));
                if seen.x < 0.0 || seen.y > wide {
                    bad.push(format!("{wide} wide, scale {scale}, size {size}, standing at {across}, the pointer {from} and then {to}: {:.0} and {:.0} pixels are missing", -seen.x, seen.y - wide));
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// When it puts down what it has brought its head is on the screen, wherever its nest was.
    #[test]
    fn its_whole_face_stays_on_the_screen_when_it_bows() {
        let mut bad = vec![];
        for (wide, scale, size, across) in phones(&[0.0, 0.3, 0.5, 0.7, 1.0]) {
            let mut l = Life::at(wide, scale, size, across);
            let seen = l.face(Box::new(Give::new()), |_, _| ());
            if seen.x < 0.0 || seen.y > wide {
                bad.push(format!("{wide} wide, scale {scale}, size {size}, standing at {across}: {:.0} and {:.0} pixels are missing", -seen.x, seen.y - wide));
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Home from the pond it greets them. They answer, and it goes on with what it has brought, without standing there and
    /// saying nothing for as long as they might have thought about it.
    #[test]
    fn answered_it_goes_on_at_once() {
        for seed in 0..12 {
            let mut p = Pet::new(seed, NOON);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
            (p.spot, p.home) = (vec2(960.0, 1000.0), vec2(960.0, 1000.0));
            p.come_home();
            (p.memory.gift, p.memory.home) = (Some(2), NOON.unix - 10.0);
            p.play(Box::new(Give::new()), 0.3);
            let mut l = Life { p, secs: 0.0 };
            let says = |l: &mut Life, s: Say, most: usize| {
                (0..most).find(|_| {
                    l.run(1);
                    l.p.words().is_some_and(|w| lines::lines(s).iter().any(|l| l.0 == w))
                })
            };
            assert!(says(&mut l, Say::Back, 300).is_some(), "it does not greet them");
            l.run(60);
            // (As soon as it is answered the bubble closes.)
            l.p.bubble.hush();
            assert!(says(&mut l, Say::Gift, 60).is_some(), "it stands there and says nothing");
        }
    }

    /// It goes, on a wide screen, and stood at `x`.
    fn goes(x: f32, size: u8, act: Box<dyn Act>) -> Life {
        let mut p = Pet::new(1, NOON);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 }];
        (p.settings.size, p.spot, p.home) = (size, vec2(x, 1000.0), vec2(x, 1000.0));
        p.come_home();
        p.mood.set(0.0);
        p.play(act, 0.3);
        Life { p, secs: 0.0 }
    }
    /// After so many steps it has gone.
    fn lasts(x: f32, size: u8) -> usize {
        let mut l = goes(x, size, Box::new(Leave::new()));
        let mut steps = 0;
        while l.p.gone().is_none() {
            l.run(1);
            steps += 1;
        }
        steps
    }

    /// As long as it is seen they may choose something else for it from the menu. Then it turns round where it is, between the
    /// reeds, and is as large as ever: it does not shoot out beside them.
    #[test]
    fn called_out_of_the_reeds_it_stays_where_it_is() {
        let mut bad = vec![];
        for (x, size) in [(150.0, 1), (960.0, 0), (1750.0, 2)] {
            let steps = lasts(x, size);
            for wish in [Wish::Eat(0), Wish::Sit, Wish::Sign(0), Wish::Quiet(0), Wish::Show] {
                // So many steps before it is gone; or they have touched it first, and it is on its way out again.
                for (before, touched) in [(100, false), (60, false), (30, false), (15, false), (5, false), (2, false), (5, true)] {
                    let mut l = goes(x, size, Box::new(Leave::new()));
                    l.run(steps - before);
                    if touched {
                        l.p.wish(Wish::Stay);
                        l.run(18);
                    }
                    assert!(l.p.gone().is_none() && l.p.doing() == "leave");
                    l.p.wish(wish);
                    let mut far = 0.0f32;
                    for _ in 0..30 {
                        l.run(1);
                        let cam = l.p.desk_cam();
                        l.p.rig.bend(&l.p.pose, &l.p.soft, &cam);
                        let skin = l.p.rig.now(Part::Skin, &cam).map(|v| (cam.at(v).x - l.p.spot.x) / l.p.unit());
                        let (lo, hi) = skin.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
                        far = far.max((lo + hi).abs() * 0.5);
                    }
                    if far > 0.35 {
                        bad.push(format!("at {x}, size {size}, {wish:?} {before} steps before it has gone, touched {touched}: it is {far:.2} beside its place"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Its double: does all that it does, but neither it nor what it carries is drawn. So one sees what is seen of it.
    struct Unseen(Leave);
    impl Act for Unseen {
        fn name(&self) -> &'static str {
            self.0.name()
        }
        fn strays(&self) -> bool {
            self.0.strays()
        }
        fn busy(&self) -> bool {
            self.0.busy()
        }
        fn firm(&self) -> bool {
            self.0.firm()
        }
        fn movable(&self) -> bool {
            self.0.movable()
        }
        fn shows_duck(&self) -> bool {
            false
        }
        fn room(&self) -> Room {
            self.0.room()
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.0.step(c)
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.0.stalks(rig, cam);
            self.0.camp.props(rig, cam);
        }
        fn front(&self, c: &mut Canvas, cam: &Cam) {
            self.0.front(c, cam);
        }
    }

    #[test]
    fn it_goes_out_of_sight_bit_by_bit() {
        for (x, size) in [150.0, 960.0, 1750.0].into_iter().flat_map(|x| (0..3).map(move |size| (x, size))) {
            // The last half second before it has gone: what is seen of it and of its bundle, in pixels.
            let mut two = [goes(x, size, Box::new(Leave::new())), goes(x, size, Box::new(Unseen(Leave::new())))];
            let steps = lasts(x, size);
            two.iter_mut().for_each(|l| l.run(steps - 31));
            let seen: Vec<usize> = (0..30).map(|_| {
                let [a, b] = two.each_mut().map(|l| {
                    l.run(1);
                    assert!(l.p.gone().is_none());
                    let f = l.p.frame();
                    (f.x, f.y, f.body.w, f.body.px.clone())
                });
                assert_eq!((a.0, a.1, a.2), (b.0, b.1, b.2));
                a.3.iter().zip(&b.3).filter(|(p, q)| p.iter().zip(*q).any(|(p, q)| p.abs_diff(*q) > 24)).count()
            }).collect();
            let least = 0.012 * two[0].p.unit().powi(2);
            assert!(seen[29] <= 15, "at {x}, size {size}: it is still seen when it has gone: {seen:?}");
            assert!(seen.windows(2).all(|w| (w[0] as f32 - w[1] as f32) < least), "at {x}, size {size}: a piece of it is gone at once: {seen:?}");
        }
    }
}
