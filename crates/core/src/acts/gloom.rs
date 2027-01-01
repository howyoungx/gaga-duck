//! Down. At zero it lies there like dough, a cheek on the ground, under a small cloud (`Gloom`). A little better, it sits
//! by its puddle, or by a rope that nobody turns (`Low`). When all that is missing is a kind word for some hours, it sits
//! down for a while and sighs (`Wilt`). And somebody may sit with it (`Sit`). Slow is stronger than tears: it does not wail,
//! does not sulk, does not turn its back on anybody. Its rules stand in docs/design.md.
use super::keys::{k, osc};
use super::trip::away_with;
use super::weather::{self, shade, Sky};
use super::{gesture, Act, Ctx, Flow};
use crate::brain::{night, Wish};
use crate::canvas::Canvas;
use crate::face::Face;
use crate::fx::Bit;
use crate::lines::Say;
use crate::look;
use crate::mesh::Mesh;
use crate::mien;
use crate::mood::{Band, Care, Mood, WAIT};
use crate::pace::USUAL;
use crate::pet::{Pet, Settings};
use crate::pose::{Foot, Pose, Wing, LIMP};
use crate::props::souvenir;
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Rig, STEP, TILT};
use crate::shape::gradient;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, glide, lerp, smooth, Now, Rng};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;

/// It does not go again so soon after a trip, nor so shortly before bedtime (seconds).
const HOME: f64 = 48.0 * 3600.0;
/// A key in its first moments was for a button of the time machine, which has just brought it here (seconds; the web page
/// takes somebody to be typing for two seconds after every key).
const BUTTON: f32 = 2.5;
const EVENING: f64 = 75.0 * 60.0;
/// So long after a kindness the cloud does not come back (hours), or it would look as if that had been for nothing.
const SOOTHED: f32 = 0.25;

/// The middle of the cloud hangs so high above its head. What it says is written above the cloud, or else the tuft.
pub(super) const ABOVE: f32 = 0.64;
pub(super) const CLOUD: f32 = 0.40;
pub(super) const TUFT: f32 = 0.18;

/// Too late in the day to go: it is in bed, or will be soon.
pub fn late(s: &Settings, now: &Now) -> bool {
    night(s, now) || night(s, &now.later(EVENING))
}

// ---- what all of them share ----

/// Of a duck that looks to the side `s`: the wing or foot that is nearer to us, and the other one.
pub(super) fn sides(s: f32) -> (usize, usize) {
    if s > 0.0 { (1, 0) } else { (0, 1) }
}

/// The side people are on: the pointer's, or else the middle of the screen.
pub(super) fn people(c: &Ctx) -> f32 {
    let x = c.hand.pointer.map(|p| p.x - c.spot.x).filter(|x| x.abs() > 0.3 * c.unit).unwrap_or(c.area.x + c.area.w * 0.5 - c.spot.x);
    if x < 0.0 { -1.0 } else { 1.0 }
}

/// Which way the pointer is from its head: right and up. None: nobody knows, or too far away to matter.
fn seen(c: &Ctx) -> Option<Vec2> {
    toward(c.hand.pointer, c.spot, c.unit)
}
pub(crate) fn toward(pointer: Option<Vec2>, spot: Vec2, unit: f32) -> Option<Vec2> {
    let d = (pointer? - spot) / unit;
    let d = vec2(d.x, -d.y - 1.0);
    (d.length() < 9.0).then(|| d / (d.length() + 1.2))
}

/// Turns its eyes to a side of the picture, however its head lies.
fn eyes(p: &mut Pose, to: Vec2, much: f32) {
    let at = |x: f32, y: f32| Rig::place(p, vec3(x, look::EYE[1] + y, 0.5));
    let o = at(0.0, 0.0);
    let (right, up) = ((at(0.2, 0.0) - o).truncate().normalize_or_zero(), (at(0.0, 0.2) - o).truncate().normalize_or_zero());
    p.face.look = [to.dot(right) * much, to.dot(up) * much];
}

/// The angles of `Pose::lean` and `Pose::head` (nod, turn, tilt) as a rotation, and back.
fn turn(v: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, v.y, -v.x, v.z)
}
fn angles(q: Quat) -> Vec3 {
    let (y, x, z) = q.to_euler(EulerRot::YXZ);
    vec3(-x, y, z)
}
/// The angles of a head on a body that leans, so that it is nodded, turned and tilted by `to` as if the body stood
/// upright. A head that only counted from its body would roll over when somebody lies down.
fn upright(lean: Vec3, to: Vec3) -> Vec3 {
    angles(turn(lean).inverse() * turn(to))
}
/// Nods, turns, tilts and shifts its head by so much, in the same way.
fn stir(p: &mut Pose, head: Vec3, crane: Vec3) {
    let body = turn(p.lean);
    p.head = upright(p.lean, angles(body * turn(p.head)) + head);
    p.crane += body.inverse() * crane;
}

/// How far ahead a foot really is. (See `Rig::just`: one that is lifted is further ahead than it says.)
fn ahead(f: &Foot) -> f32 {
    f.at.z + STEP * f.at.y.max(0.0)
}

/// As much as both feet are tipped the same way: on the way from one to the other that stays as it is. But toes that stand up
/// do not get out from under the belly like that, nor back under it.
fn common(a: &Foot, b: &Foot) -> f32 {
    if a.pitch * b.pitch <= 0.0 {
        return 0.0;
    }
    let (near, far) = (ahead(a).min(ahead(b)), ahead(a).max(ahead(b)));
    let out = if a.pitch > 0.0 { smooth(0.34, 0.20, near) * smooth(0.20, 0.34, far) } else { 0.0 };
    a.pitch.abs().min(b.pitch.abs()) * a.pitch.signum() * (1.0 - out)
}

/// How a foot gets from one place to another (`k` 0 to 1). It stands on its toes behind a belly that lies there, and shows its
/// sole in front of one that sits, and straight from there to there the way leads through the belly. So it is laid flat
/// first, slides along the ground, and only then is it tipped up again.
pub(super) fn tread(a: &Foot, b: &Foot, k: f32) -> Foot {
    treads(a, b, k, 0.0)
}
/// The same, but `under`: so much room (0 to 1) there is below the belly at first, for the duck sits up on something. Then the foot comes in
/// under that while it sinks, and is there when it gets to the ground. Else it would stand far beside a belly that is still up in the air, and
/// its leg would have to be as long as that.
fn treads(a: &Foot, b: &Foot, k: f32, under: f32) -> Foot {
    let same = common(a, b);
    let (down, up) = ((a.pitch - same).abs(), (b.pitch - same).abs());
    let plain = Foot { at: a.at.lerp(b.at, k), pitch: lerp(a.pitch, b.pitch, k), yaw: lerp(a.yaw, b.yaw, k) };
    // (Steps are no more than that.)
    let far = smooth(0.45, 0.75, down.max(up));
    if far == 0.0 {
        return plain;
    }
    let all = down + up + 1.0;
    let (down, up) = (down / all, 1.0 - up / all);
    let (first, last) = (smooth(0.0, 1.3 * down.max(0.01), k), smooth(1.0 - 1.3 * (1.0 - up).max(0.01), 1.0, k));
    let slid = lerp(smooth(0.7 * down, 1.0 - 0.7 * (1.0 - up), k), smooth(0.10, 0.75, k), under);
    // The heel comes up faster than the toes go down, or they would dip into the ground.
    let heel = |k: f32| 1.0 - (1.0 - k).powi(3);
    let y = a.at.y * heel(1.0 - first) + b.at.y * heel(last);
    let at = Rig::just(vec3(lerp(a.at.x, b.at.x, slid), y, lerp(ahead(a), ahead(b), slid)));
    let pitch = same + (a.pitch - same) * (1.0 - first) + (b.pitch - same) * last;
    Foot { at: plain.at.lerp(at, far), pitch: lerp(plain.pitch, pitch, far), yaw: plain.yaw }
}

/// From one scene into the next: straight there, but for feet that have to tip over a lot.
pub fn over(a: &Pose, b: &Pose, k: f32) -> Pose {
    let under = smooth(0.08, 0.20, a.hips.y);
    Pose { foot: [0, 1].map(|i| treads(&a.foot[i], &b.foot[i], k, under)), ..a.mix(b, k) }
}

/// So thick are its feet, and so far a foot lies flat under its belly (0 to 1).
const SOLES: f32 = 0.09;
fn under(f: &Foot) -> f32 {
    let z = ahead(f);
    smooth(0.5, 0.1, f.pitch.abs()) * smooth(0.46, 0.32, z) * smooth(-0.30, -0.10, z)
}

/// From one pose to another, the head and all that hangs on it at a time of its own. Its face goes straight from where
/// it looks to where it will look, whatever the body does meanwhile.
pub(super) fn pass(a: &Pose, b: &Pose, body: f32, head: f32) -> Pose {
    let h = a.mix(b, head);
    let foot = [0, 1].map(|i| tread(&a.foot[i], &b.foot[i], body));
    // Toes that stand up in front of the belly are laid down before that comes over them, and are not lifted before it is out of
    // their way.
    let up = |p: &Pose, o: &Pose| (0..2).map(|i| p.foot[i].pitch.max(0.0) - common(&p.foot[i], &o.foot[i]).max(0.0)).fold(0.0, f32::max);
    let (first, last) = (smooth(0.45, 0.75, up(a, b)), smooth(0.45, 0.75, up(b, a)));
    let body = 1.0 - (1.0 - body.powf(1.0 + first)).powf(1.0 + last);
    let mut p = Pose { crane: h.crane, tuft: h.tuft, face: h.face, beak: h.beak, foot, ..a.mix(b, body) };
    let look = (turn(a.lean) * turn(a.head)).slerp(turn(b.lean) * turn(b.head), head);
    p.head = angles(turn(p.lean).inverse() * look);
    p
}

/// Where the middle of a sole is on the ground of the stage: to the right, and towards us.
pub(super) fn sole(p: &Pose, i: usize) -> Vec2 {
    let f = p.foot[i];
    let (x, z) = (look::ANKLE.x * [1.0, -1.0][i] + f.at.x, look::ANKLE.z + 0.08 + f.at.z);
    let (sin, cos) = p.yaw.sin_cos();
    vec2(p.at.x + x * cos + z * sin, z * cos - x * sin)
}

/// The top of its head at rest, over this place (x and z): the spot, and which way it faces.
fn roof(x: f32, z: f32) -> (Vec3, Vec3) {
    let mut p = vec3(x, 2.2, z);
    while look::bare(p) > 0.002 && p.y > look::NECK.y {
        p.y -= look::bare(p).clamp(0.002, 0.10);
    }
    (p, gradient(&look::bare, p))
}

/// May it say something now without having been asked?
fn may_speak(c: &Ctx) -> bool {
    c.settings.talk && !c.world.typing && !c.world.hush && c.world.quiet < 120.0
}

/// Spots all over its skin, but for the tail. What lies or sits must touch the ground, whatever the duck looks like.
pub(super) struct Skin(Vec<Vec3>);

impl Skin {
    pub fn feel() -> Self {
        let mut o = Vec::new();
        for (f, from, n) in [(look::bare as fn(Vec3) -> f32, look::GRIDS[0].center, 110), (look::beak_top, look::GRIDS[1].center, 18)] {
            for i in 0..n {
                // Evenly over a ball, like the seeds of a sunflower.
                let y = 1.0 - (2 * i + 1) as f32 / n as f32;
                let (sin, cos) = (i as f32 * 2.399_963).sin_cos();
                let to = vec3(cos * (1.0 - y * y).sqrt(), y, sin * (1.0 - y * y).sqrt());
                // In short steps: the shapes only know roughly how far away they are.
                let mut l = 1.9;
                while l > 0.0 && f(from + to * l) > 0.002 {
                    l -= f(from + to * l).clamp(0.002, 0.10);
                }
                o.push(from + to * l);
            }
        }
        Skin(o)
    }
    /// Lifts or lowers the pose until it rests on the ground; `k` 0: its feet carry it, nothing to do.
    pub fn rest(&self, p: &mut Pose, k: f32) {
        if k > 0.0 {
            let low = self.0.iter().map(|q| Rig::place(p, *q).y).fold(f32::MAX, f32::min);
            // As long as its feet are under it, they carry it.
            let floor = SOLES * p.foot.iter().map(under).fold(0.0, f32::max) - 0.015;
            p.hips.y += (lerp(low, floor, k).max(floor) - low) / p.squash;
        }
    }
    /// Lays its head on the ground on which it lies itself: in the picture both end at the same height.
    fn lay(&self, p: &mut Pose) {
        let throat = (look::NECK_BAND[0] + look::NECK_BAND[1]) * 0.5;
        let seen = |q: Vec3| q.y - q.z * TILT.tan();
        let low = |p: &Pose, head: bool| self.0.iter().filter(|q| (q.y > throat) == head).map(|q| seen(Rig::place(p, *q))).fold(f32::MAX, f32::min);
        // The throat comes along only in part, so once is not enough.
        for _ in 0..3 {
            let gap = (low(p, true) - low(p, false)) / p.squash;
            p.crane -= turn(p.lean).inverse() * vec3(0.0, gap, 0.0);
        }
    }
    /// How high it is.
    pub fn top(&self, p: &Pose) -> f32 {
        self.0.iter().map(|q| Rig::place(p, *q).y).fold(0.0, f32::max)
    }
    /// How far it reaches to the side `s`.
    pub fn far(&self, p: &Pose, s: f32) -> f32 {
        self.0.iter().map(|q| Rig::place(p, *q).x * s).fold(0.0, f32::max)
    }
    /// From where to where it touches the ground, or nearly so.
    pub fn base(&self, p: &Pose) -> Vec2 {
        let near = self.0.iter().map(|q| Rig::place(p, *q)).filter(|q| q.y < 0.28).fold(vec2(f32::MAX, f32::MIN), |b, q| vec2(b.x.min(q.x), b.y.max(q.x)));
        if near.x < near.y { near } else { Vec2::splat(p.at.x) }
    }
}

/// The shade under somebody who lies or sits. `base`: see `Skin::base`; none: the act has not begun, and for this one
/// picture the usual shadow does (`Act::casts`).
fn contact(c: &mut Canvas, body: &Canvas, cam: &Cam, base: Option<Vec2>, dark: f32) {
    if let Some(b) = base {
        shade(c, body, cam, b, dark);
    }
}

/// Breath and blinks of somebody who has no strength: slower than those of life.rs, which gets nothing to do here.
pub(super) struct Slow {
    air: f32,
    wait: f32,
    shut: f32,
}

impl Slow {
    pub fn new() -> Self {
        Slow { air: 0.0, wait: 3.0, shut: 9.0 }
    }
    /// So full of air it is, 0 to 1.
    fn full(&self) -> f32 {
        let b = self.air;
        if b < 0.40 { smooth(0.0, 0.40, b) } else { (1.0 - (b - 0.40) / 0.46).max(0.0).powf(1.5) }
    }
    /// A pose that it breathes in already, without that breath: for whatever goes on from there. With two of them in it at once
    /// the belly of somebody who sits would swell over its toes.
    fn spent(&self, p: &Pose) -> Pose {
        Pose { breath: p.breath - 0.9 * self.full(), squash: p.squash / (1.0 + 0.016 * self.full()), ..*p }
    }
    /// `long`: seconds for one breath.
    pub fn step(&mut self, p: &mut Pose, long: f32, dt: f32, rng: &mut Rng) {
        self.air = (self.air + dt / long).fract();
        let air = self.full();
        p.breath += 0.9 * air;
        p.squash *= 1.0 + 0.016 * air;
        (self.wait, self.shut) = (self.wait - dt, self.shut + dt);
        if self.wait < 0.0 {
            (self.shut, self.wait) = (0.0, rng.range(4.5, 9.0));
        }
        lids(p, smooth(0.0, 0.30, self.shut) * smooth(1.10, 0.45, self.shut));
    }
}

/// Shuts its eyes, softly.
fn lids(p: &mut Pose, shut: f32) {
    for e in &mut p.face.eye {
        e.upper += (-0.42 - e.upper) * shut;
        e.lower += (0.62 - e.lower) * shut;
    }
}

/// Its face when it is down. `much`: 0 only low, 1 as sad as it gets. It does not cry, that would be a reproach.
pub(super) fn blue(much: f32) -> Face {
    mien::LOW.mix(&mien::SAD, much).face
}

/// Flat on its belly like dough, the feet left behind, a cheek on the ground and its face to us. (Its wings are too
/// short to hide a beak in.)
pub(super) fn lie(skin: &Skin, s: f32) -> Pose {
    let lean = vec3(-1.4, 0.0, 0.0);
    let mut p = Pose {
        at: vec2(-0.40 * s, 0.0),
        yaw: 0.90 * s,
        squash: 0.61,
        lean,
        head: upright(lean, vec3(0.0, -0.55 * s, 0.13 * s)),
        crane: vec3(0.0, 0.20, 0.45),
        tail: vec2(0.0, -0.35),
        tuft: LIMP,
        // On the tips of its toes, soles to the back: seen from its edge a foot would be a twig. No further back: they
        // come out from under it, and do not lie beside it.
        foot: [Foot { at: vec3(0.0, 0.19, -0.90), pitch: -1.8, yaw: 0.4 }; 2],
        // Without a wish to see anything.
        face: mien::LISTLESS.face,
        life: 0.0,
        curious: 0.0,
        ..Pose::default()
    };
    skin.lay(&mut p);
    p
}

/// The same with its face to us: half way from one side to the other.
fn prone(skin: &Skin) -> Pose {
    let p = lie(skin, 1.0);
    let mut p = Pose { at: Vec2::ZERO, yaw: 0.0, head: upright(p.lean, Vec3::ZERO), ..p };
    skin.lay(&mut p);
    p
}

/// Still on its belly, the head raised to somebody who has touched it.
fn gaze(skin: &Skin, s: f32) -> Pose {
    let (near, far) = sides(s);
    let lean = vec3(-1.1, 0.0, 0.0);
    let mut p = Pose {
        at: vec2(-0.30 * s, 0.0),
        yaw: 0.85 * s,
        squash: 0.74,
        lean,
        head: upright(lean, vec3(0.15, -0.40 * s, 0.13 * s)),
        crane: vec3(0.0, -0.08, 0.20),
        tuft: LIMP * 0.6,
        face: blue(0.8),
        ..lie(skin, s)
    };
    p.wing[near] = Wing { raise: 0.8, swing: 1.2, twist: 0.0 };
    p.wing[far] = Wing { raise: 0.6, swing: 0.8, twist: 0.0 };
    p
}

/// On its bottom, sideways, its soles in front of it, looking at what is there.
pub(super) fn seat(s: f32) -> Pose {
    let lean = vec3(-0.10, 0.0, 0.0);
    Pose {
        at: vec2(-0.12 * s, 0.0),
        yaw: 0.95 * s,
        squash: 0.94,
        hips: vec3(0.0, -0.08, -0.10),
        lean,
        head: upright(lean, vec3(-0.25, -0.30 * s, 0.08 * s)),
        crane: vec3(0.0, -0.06, 0.05),
        tail: vec2(0.0, -0.2),
        tuft: LIMP,
        wing: [Wing { raise: 0.0, swing: 0.2, twist: 0.0 }; 2],
        foot: [Foot { at: vec3(0.0, 0.0, 0.36), pitch: 0.9, yaw: 0.1 }; 2],
        face: blue(1.0),
        life: 0.0,
        curious: 0.0,
        ..Pose::default()
    }
}

/// The same with its face to people, and not so heavy: there is some air left in it.
fn slump(s: f32) -> Pose {
    Pose {
        at: Vec2::ZERO,
        yaw: 0.45 * s,
        head: upright(vec3(-0.10, 0.0, 0.0), vec3(-0.27, -0.10 * s, 0.10 * s)),
        tuft: LIMP * 0.6,
        face: mien::LOW.strong(0.75).face,
        ..seat(s)
    }
}

/// Beside people: it leans to their side, its head too, as if there was a shoulder.
fn beside(s: f32) -> Pose {
    Pose {
        at: Vec2::ZERO,
        yaw: 0.20 * s,
        lean: vec3(-0.07, 0.0, -0.16 * s),
        head: vec3(-0.12, 0.0, -0.21 * s),
        crane: vec3(0.06 * s, -0.06, 0.05),
        ..seat(s)
    }
}

/// Standing, but only just.
pub(super) fn droop(s: f32) -> Pose {
    Pose {
        at: Vec2::ZERO,
        yaw: 0.45 * s,
        squash: 0.97,
        hips: Vec3::ZERO,
        lean: vec3(-0.08, 0.0, 0.0),
        head: vec3(-0.30, 0.05 * s, 0.08 * s),
        crane: vec3(0.0, -0.05, 0.04),
        foot: [Foot::default(); 2],
        ..seat(s)
    }
}

/// Up from its seat: forward over its feet first, then up. `u`: seconds since it began. Gives how far it has got, 0 to 1.
fn rise(p: &mut Pose, s: f32, u: f32) -> f32 {
    let rises = smooth(0.1, 1.1, u);
    p.lean.x -= 0.22 * bump((u - 0.42) / 0.75);
    let stand = Pose { yaw: 0.0, tuft: Vec2::ZERO, face: Face::default(), life: 1.0, curious: 1.0, head: Vec3::ZERO, crane: Vec3::ZERO, tail: Vec2::ZERO, ..droop(s) };
    *p = pass(p, &stand, rises, smooth(0.5, 1.4, u));
    p.squash += 0.05 * bump((u - 0.6) / 0.6);
    rises
}
/// So long that takes.
const RISES: f32 = 1.5;

/// A sigh: how full it is (0 to 1), and how far it sags afterwards.
fn sigh(t: f32) -> (f32, f32) {
    (k!(t; 0 0, 1.6 1, 1.9 1, 3.4 0), k!(t; 2.6 0, 3.6 1, 4.8 0))
}
const SIGH: f32 = 4.8;

fn sighs(p: &mut Pose, t: f32) {
    let (full, sag) = sigh(t);
    p.breath += 1.7 * full;
    p.squash += 0.060 * full - 0.030 * sag;
    stir(p, vec3(0.07 * full - 0.06 * sag, 0.0, 0.0), vec3(0.0, 0.035 * full - 0.015 * sag, 0.0));
    lids(p, k!(t; 1.7 0, 2.5 1, 3.7 1, 4.7 0));
}

/// All of its puddle is to be seen, and the taskbar would lie over a part of it: where there is too little room below its feet,
/// it settles a little further back than it stands. (Later it goes home again, like after a walk.)
#[derive(Default)]
struct Back {
    by: Option<f32>,
    went: f32,
}

impl Back {
    /// `k` from 0 to 1: so far it has settled. Gives whether the puddle may come: water does not slide.
    fn step(&mut self, c: &mut Ctx, k: f32) -> bool {
        let by = *self.by.get_or_insert_with(|| {
            let (up, down) = ((c.spot.y - c.area.y) / c.full(), (c.area.y + c.area.h - c.spot.y) / c.full());
            // (Its curl has to stay on the screen, too.)
            (weather::BELOW - down).min(up - 2.1).max(0.0)
        });
        c.walk.y -= (k - self.went) * by;
        self.went = k;
        by < 0.01 || k >= 1.0
    }
}

// ---- nothing left ----

/// Now and then, one at a time, it sighs, turns over, looks at the pointer, or finds a softer place for its cheek.
const SIGHS: usize = 0;
const TURNS: usize = 1;
const LOOKS: usize = 2;
const NESTLES: usize = 3;

/// Its mood is at zero: it lies there. Any kindness helps, sitting with it most of all.
pub struct Gloom {
    skin: Skin,
    slow: Slow,
    /// What it looked like when it lay down (later: when somebody touched it), and which way it looks (0: not begun).
    begin: Pose,
    side: f32,
    /// The little thing it does now, for how long already; and until the next one.
    beat: usize,
    since: f32,
    wait: f32,
    sighed: u8,
    /// How often it has said something, when it may again, and since when it speaks.
    said: u8,
    word: f32,
    words: f32,
    /// So long nobody has typed or watched a film: whoever has moved the mouse since is there, and has not just got up.
    free: f32,
    /// Seconds since somebody was kind to it.
    found: Option<f32>,
    /// Pulled so far that it comes along: a duck without strength can still be carried.
    pulled: bool,
    back: Back,
    base: Option<Vec2>,
    top: f32,
}

impl Gloom {
    pub fn new() -> Self {
        Gloom {
            skin: Skin::feel(),
            slow: Slow::new(),
            begin: Pose::default(),
            side: 0.0,
            beat: SIGHS,
            since: 99.0,
            wait: 11.0,
            sighed: 0,
            said: 0,
            word: 45.0,
            words: 9.0,
            free: 60.0,
            found: None,
            pulled: false,
            back: Back::default(),
            base: None,
            top: 0.0,
        }
    }

    /// So far it lies beside its spot, for all of it to be on the desktop: flat it reaches much further than on its feet.
    fn aside(&self, c: &Ctx, p: &Pose) -> f32 {
        // (Toes and wings are not among the spots on its skin.)
        let ends = |s: f32| (0..2).flat_map(move |i| [sole(p, i).x * s, Rig::tip(p, i).x * s]);
        let far = |s: f32| ends(s).fold(self.skin.far(p, s), f32::max) + 0.16;
        let left = far(-1.0) - (c.spot.x - c.area.x) / c.unit;
        let right = far(1.0) - (c.area.x + c.area.w - c.spot.x) / c.unit;
        left.max(0.0) - right.max(0.0)
    }

    /// How it lies, and the little things.
    fn rests(&mut self, c: &mut Ctx) -> Pose {
        let (s, t) = (self.side, c.t);
        // Knees first, then the rest; the head comes last. Somebody who lies already only finds a place for it.
        let lay = self.begin.lean.x < -0.7;
        let sat = if lay { self.begin } else { pass(&self.begin, &seat(s), smooth(0.25, 1.15, t), smooth(0.0, 0.9, t)) };
        let late = if lay { 1.2 } else { 0.0 };
        let mut p = pass(&sat, &lie(&self.skin, s), smooth(1.35, 2.5, t + late), smooth(1.6, 3.1, t + late));
        if t + late < 3.2 {
            return p;
        }
        self.since += c.dt;
        self.wait -= c.dt;
        if self.wait < 0.0 {
            self.beat = c.bags.draw("gloom", 4, c.rng);
            (self.since, self.wait) = (0.0, c.rng.range(14.0, 27.0));
        }
        let u = self.since;
        match self.beat {
            SIGHS if u < SIGH => {
                sighs(&mut p, u);
                if u >= 1.95 && u - c.dt < 1.95 {
                    self.sighed += 1;
                    // Not every one can be heard.
                    if self.sighed % 2 == 1 && c.world.quiet < 120.0 && !c.world.typing {
                        c.sound(Sound::Sigh, 0.92, 0.16);
                    }
                }
            }
            TURNS if u < 3.8 => {
                // In two pushes, and a rest between them.
                let half = smooth(0.2, 1.4, u);
                let over = smooth(2.0, 3.3, u);
                let middle = prone(&self.skin);
                p = if u < 1.8 { pass(&p, &middle, half, half) } else { pass(&middle, &lie(&self.skin, -s), over, over) };
                let push = bump(u / 1.3) + bump((u - 1.9) / 1.3);
                p.squash += 0.05 * push;
                p.lean.z += 0.07 * osc(u, 1.6) * push;
                if u + c.dt >= 3.8 {
                    self.side = -s;
                }
            }
            LOOKS if u < 4.6 => {
                let a = k!(u; 0 0, 0.7 1, 2.7 1, 4.3 0);
                stir(&mut p, vec3(0.10, 0.0, -0.06 * s) * a, vec3(0.0, 0.06 * a, 0.0));
                p.face = p.face.mix(&blue(0.8), a);
                eyes(&mut p, seen(c).unwrap_or(vec2(0.3 * s, 0.5)), 1.3 * a);
            }
            NESTLES if u < 2.8 => {
                let a = k!(u; 0 0, 0.6 1, 1.7 1, 2.8 0);
                stir(&mut p, vec3(0.0, 0.05 * s * osc(u, 1.1), 0.07 * s) * a, vec3(0.05 * s * osc(u, 1.1), -0.03, 0.0) * a);
                lids(&mut p, a);
            }
            _ => {}
        }
        p
    }

    /// Somebody has touched it: half a beat late it raises its head, looks, and a corner of its beak moves.
    fn answers(&mut self, c: &mut Ctx, u: f32) -> Pose {
        let s = self.side;
        let mut p = pass(&self.begin, &gaze(&self.skin, s), smooth(0.65, 1.7, u), smooth(0.5, 1.5, u));
        let there = smooth(0.8, 1.5, u);
        let small = k!(u; 1.9 0, 2.3 1);
        p.face.smile += 0.55 * small;
        p.beak += 0.16 * bump((u - 2.05) / 0.32);
        if let Some(to) = seen(c) {
            stir(&mut p, vec3(0.12 * to.y, 0.35 * to.x, 0.0) * there, Vec3::ZERO);
            eyes(&mut p, to, there);
        }
        if u >= 2.05 && u - c.dt < 2.05 {
            c.sound(Sound::Whisper, 0.94, 0.35);
        }
        // Then it sits up.
        pass(&p, &seat(s), smooth(3.9, 5.1, u), smooth(3.7, 4.9, u))
    }
}

impl Act for Gloom {
    fn name(&self) -> &'static str {
        "gloom"
    }
    fn firm(&self) -> bool {
        !self.pulled
    }
    fn numb(&self) -> bool {
        true
    }
    fn casts(&self) -> bool {
        self.base.is_none()
    }
    fn crown(&self, _p: &Pose) -> f32 {
        self.top
    }
    fn pace(&self) -> f32 {
        if self.found.is_some() || self.since < 5.0 { 30.0 } else { 20.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            // Lying already (somebody has only looked in): it does not turn over for that.
            let lay = c.plain.lean.x < -0.7 && c.plain.yaw.abs() > 0.5;
            (self.begin, self.side) = (c.plain, if lay { c.plain.yaw.signum() } else { people(c) });
            if c.plain.pitch > 1.0 {
                // Out of its bed, where the quilt hides how deep it lies: from the first moment on it sits.
                self.begin = seat(self.side);
                self.skin.rest(&mut self.begin, 1.0);
            }
            (self.wait, self.top) = (c.rng.range(9.0, 14.0), self.skin.top(&c.plain) + ABOVE + CLOUD);
        }
        self.pulled = c.hand.far();
        if c.mood.level > 0.0 && self.found.is_none() {
            (self.found, self.begin) = (Some(0.0), self.slow.spent(&c.plain));
        }
        // It only goes when somebody is there to see it go, has no hand on it, and could still call it home today. (Who has
        // just hidden it is there. That does not keep them waiting afterwards.)
        let types = c.world.typing && c.t > BUTTON;
        self.free = if types || c.world.hush && !c.hidden || c.hand.busy() { 0.0 } else { self.free + c.dt };
        let there = !c.hidden && c.world.quiet < 60.0 && self.free >= 60.0;
        let rested = c.memory.home <= 0.0 || c.now.unix - c.memory.home > HOME;
        // Whatever comes next begins from the pose of this step, so that is always finished first.
        let mut then: Option<Box<dyn Act>> = None;
        if self.found.is_none() && c.mood.blue > WAIT && there && rested && !late(c.settings, &c.now) {
            then = Some(Box::new(super::trip::Leave::new()));
        }
        let mut better = 0.0;
        let mut p = match &mut self.found {
            Some(u) => {
                *u += c.dt;
                if c.poke.is_some() && *u > 2.0 {
                    // Once more: it keeps looking a while longer.
                    *u = u.min(2.4);
                }
                let u = *u;
                better = smooth(0.6, 3.2, u);
                if u > 5.2 {
                    then = Some(Box::new(Low::new(true)));
                }
                self.answers(c, u)
            }
            None => self.rests(c),
        };
        // Three times at most, however long it cannot go: after that there is only the rain.
        if self.found.is_none() && self.said < 3 && c.t > self.word {
            self.word = c.t + 60.0;
            if may_speak(c) {
                (self.said, self.word, self.words) = (self.said + 1, c.t + c.rng.range(600.0, 840.0), 0.0);
                c.tell(Say::Gloom);
            }
        }
        self.words += c.dt;
        p.beak += 0.10 * bump((self.words - 0.1) / 0.3) + 0.08 * bump((self.words - 0.5) / 0.35);
        self.slow.step(&mut p, lerp(5.6, 4.6, better), c.dt, c.rng);
        let down = smooth(0.2, 1.1, c.t).max((self.begin.lean.x < -0.2) as u8 as f32);
        self.skin.rest(&mut p, down);
        let by = self.aside(c, &p) * down;
        let over = vec2(Rig::place(&p, look::NECK).x * 0.6 + by, self.skin.top(&p) + ABOVE);
        p.at.x += by;
        self.base = Some(self.skin.base(&p));
        glide(&mut self.top, over.y + CLOUD, 0.3, c.dt);
        let come = smooth(0.4, 2.4, c.t);
        self.back.step(c, smooth(0.25, 1.15, c.t));
        c.sky.want(Sky {
            cloud: lerp(1.0, 0.5, better) * come,
            over,
            rain: lerp(8.0, 2.0, better) * smooth(1.6, 3.0, c.t),
            pool: lerp(1.0, 0.75, better) * smooth(1.2, 3.0, c.t),
            pool_x: by,
        });
        c.drips();
        *c.pose = p;
        then.map_or(Flow::Stay, Flow::Then)
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        contact(c, body, cam, self.base, 0.34);
    }
}

// ---- a little better ----

/// Sad, and nobody was kind to it just now: it keeps to its puddle.
pub fn mopes(m: &Mood) -> bool {
    m.band() == Band::Sad && m.since > SOOTHED
}

/// What it does before the brain picks something else, when it is sad or low. For `brain::next`.
pub fn mope(p: &mut Pet) -> Option<Box<dyn Act>> {
    match p.mood.band() {
        Band::Sad if mopes(&p.mood) => Some(Box::new(Low::new(true))),
        Band::Low if p.doing() != "low" && p.rng.chance(0.4) => Some(Box::new(Low::new(false))),
        _ => None,
    }
}

/// Hours have gone by at once, and nobody was kind to it in them (the time machine): this is how that shows.
pub fn misses(p: &Pet) -> Option<Box<dyn Act>> {
    match p.mood.band() {
        Band::Sad => Some(Box::new(Low::new(true))),
        Band::Low if p.doing() != "low" => Some(Box::new(Low::new(false))),
        // From high up it has come down, but not so far that it would show by itself. They have asked to see it.
        Band::Calm => Some(Box::new(Wilt::new())),
        _ => None,
    }
}

/// Sad: it sits sideways by a small puddle, and does not mind the leaf on its head. Only low: it keeps a rope that
/// nobody turns. 20 to 60 seconds; then it gets up, or, if it still mopes, stays where it is: the next one goes on from
/// there.
pub struct Low {
    sad: bool,
    skin: Skin,
    slow: Slow,
    begin: Pose,
    side: f32,
    len: f32,
    beat: usize,
    since: f32,
    wait: f32,
    /// Seconds since somebody touched it; since the leaf began to fall (none: there is no leaf), and since it fell off.
    poked: f32,
    leaf: Option<f32>,
    off: f32,
    /// Since it has begun to get up.
    up: Option<f32>,
    pulled: bool,
    /// How much of the rope is there; its end is held up so far; a wave runs along it since so many seconds.
    rope: f32,
    lift: f32,
    wave: f32,
    /// How big the leaf is: it only shrinks when this is cut short.
    size: f32,
    back: Back,
    base: Option<Vec2>,
    /// How high it is when it sits.
    top: f32,
}

const TOE: usize = 0;
const PEEK: usize = 1;
const LEAF: usize = 2;
const SIGHED: usize = 3;
/// How long the leaf takes to come down; to slide off; and to vanish then.
const FALLS: f32 = 3.4;
const SLIDES: f32 = 1.1;
const GONE: f32 = 0.4;

impl Low {
    pub fn new(sad: bool) -> Self {
        let skin = Skin::feel();
        Low {
            sad,
            top: skin.top(&seat(1.0)),
            skin,
            slow: Slow::new(),
            begin: Pose::default(),
            side: 0.0,
            len: 40.0,
            beat: SIGHED,
            since: 99.0,
            wait: 4.0,
            poked: 99.0,
            leaf: None,
            off: -1.0,
            up: None,
            pulled: false,
            rope: 0.0,
            lift: 0.0,
            wave: 99.0,
            size: 0.0,
            back: Back::default(),
            base: None,
        }
    }
    /// The leaf is in the air.
    fn flies(&self) -> bool {
        self.leaf.is_some_and(|t| t < FALLS || (0.0..SLIDES + GONE).contains(&self.off))
    }
    fn sits(&self) -> Pose {
        let s = self.side;
        if self.sad {
            seat(s)
        } else {
            // It does not feel so heavy, and looks along the rope.
            Pose { yaw: 0.80 * s, lean: vec3(-0.14, 0.0, 0.0), head: vec3(-0.20, 0.10 * s, 0.07 * s), tuft: LIMP * 0.8, face: blue(0.0), ..seat(s) }
        }
    }
    fn beats(&mut self, p: &mut Pose, c: &mut Ctx) {
        self.since += c.dt;
        self.wait -= c.dt;
        if self.wait < 0.0 && self.poked > 5.0 {
            self.beat = c.bags.draw(if self.sad { "sad" } else { "low" }, if self.sad { 4 } else { 2 }, c.rng);
            (self.since, self.wait) = (0.0, c.rng.range(6.0, 11.0));
        }
        let (u, s, (near, _)) = (self.since, self.side, sides(self.side));
        let now = |at: f32| u >= at && u - c.dt < at;
        match (self.beat, self.sad) {
            (TOE, true) if u < 2.6 => {
                // A toe goes into the water, and comes back.
                let a = k!(u; 0 0, 0.7 1, 1.1 1, 1.9 0);
                p.foot[near].pitch -= 0.95 * a;
                p.foot[near].at += vec3(0.0, -0.02, 0.10) * a;
                p.head.x -= 0.05 * a;
                if now(0.72) {
                    c.sky.touch(sole(p, near).x + 0.24 * s);
                }
            }
            (TOE, false) if u < 4.2 => {
                // It gives the rope a small swing. Nobody is at the other end.
                let a = k!(u; 0 0, 0.6 1, 2.6 1, 3.6 0);
                self.lift = a;
                let flick = k!(u; 0.75 0, 0.9 -0.35, 1.05 1, 1.35 0) + 0.7 * k!(u; 1.35 0, 1.5 -0.3, 1.65 1, 1.95 0);
                p.wing[near].raise += 0.35 * a + 0.55 * flick;
                p.wing[near].swing += 0.75 * a;
                p.head.x += 0.10 * a - 0.10 * k!(u; 2.7 0, 3.4 1, 4.2 0);
                p.head.y += 0.18 * s * k!(u; 1.1 0, 1.7 1, 2.7 1, 3.4 0);
                if now(1.0) || now(1.6) {
                    self.wave = 0.0;
                }
            }
            (PEEK, _) if u < 3.4 => {
                let a = k!(u; 0 0, 0.5 1, 2.5 1, 3.2 0);
                let to = seen(c).unwrap_or(vec2(0.0, 0.3));
                p.head.x += (0.26 + 0.10 * to.y) * a;
                p.head.y += (0.55 * to.x - 0.45 * s) * a;
                p.face = p.face.mix(&blue(if self.sad { 0.8 } else { 0.0 }), a);
                eyes(p, to, a);
            }
            (LEAF, _) if self.leaf.is_none() => (self.leaf, self.size) = (Some(0.0), 1.0),
            (SIGHED, _) if u < SIGH => sighs(p, u),
            _ => {}
        }
    }
    /// Where the leaf is: it sails down to the top of the head, lies there, and slides off when it looks up or gets up.
    fn leaf(&self, rig: &Rig) -> Option<Affine3A> {
        let (t, s) = (self.leaf?, self.side);
        // On top grows the curl: the leaf lies beside it, on the side that we see, and leans against its root.
        let ((top, _), (spot, up)) = (roof(0.0, 0.0), roof(-0.25 * s, -0.06));
        let up = (up + vec3(-0.55 * s, 0.0, 0.10)).normalize();
        let flat = |up: Vec3| Quat::from_rotation_arc(Vec3::Y, up) * Quat::from_rotation_y(0.7 * s) * Quat::from_rotation_x(-1.57);
        let crown = rig.hook(Hook::Crown);
        let (on, lies) = (crown.transform_point3(spot - top + up * 0.05), Quat::from_mat3a(&crown.matrix3) * flat(up));
        if self.off >= 0.0 {
            // Down the round side of the head, then through the air, and it lies on the ground for a moment.
            let k = (self.off / SLIDES).min(1.0);
            let slides = on + crown.transform_vector3(vec3(-s, 0.0, -0.1)) * 0.62 * (k * FRAC_PI_2).sin() - Vec3::Y * 1.75 * k.powf(2.6);
            let at = slides.lerp(vec3(-0.60 * s, 0.03, 0.78), smooth(0.45, 1.0, k));
            let turn = lies.slerp(flat(vec3(0.0, 0.9, 0.4).normalize()), k) * Quat::from_rotation_x(0.7 * (k * 7.0).sin() * (1.0 - k));
            return Some(Affine3A::from_scale_rotation_translation(Vec3::splat(self.size), turn, at));
        }
        // To and fro, less and less, lying flat in the air at every turn; from behind its back, or it would go through
        // the cloud.
        let left = (1.0 - t / FALLS).max(0.0);
        let swing = (t * 2.9).sin() * 0.36 * left.sqrt() - 0.84 * s * left.powf(0.8);
        let turn = Quat::from_rotation_z(-0.9 * (t * 2.9).cos() * left) * Quat::from_rotation_y(t * 1.3) * Quat::from_rotation_x(-1.2);
        let at = on + vec3(swing, 1.15 * left, 0.12 * left);
        Some(Affine3A::from_scale_rotation_translation(Vec3::splat(smooth(0.0, 0.4, t) * self.size), turn.slerp(lies, smooth(0.35, 0.0, left)), at))
    }
}

impl Act for Low {
    fn name(&self) -> &'static str {
        "low"
    }
    fn firm(&self) -> bool {
        !self.pulled
    }
    fn numb(&self) -> bool {
        self.sad
    }
    fn casts(&self) -> bool {
        self.base.is_none()
    }
    fn crown(&self, _p: &Pose) -> f32 {
        self.top + if self.sad { ABOVE + CLOUD } else { TUFT }
    }
    fn pace(&self) -> f32 {
        if self.since < 5.0 || self.poked < 4.0 || self.up.is_some() || self.flies() { 30.0 } else { 20.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            let sits = c.plain.yaw.abs() > 0.6 && c.plain.foot[0].pitch > 0.6;
            (self.begin, self.side) = (c.plain, if sits { c.plain.yaw.signum() } else { people(c) });
            (self.len, self.wait) = (c.rng.range(20.0, 60.0), c.rng.range(3.0, 6.0));
        }
        self.pulled = c.hand.far();
        let (s, dt) = (self.side, c.dt);
        let mut p = self.sits();
        self.lift = 0.0;
        self.beats(&mut p, c);
        // Touched: half a beat late it looks up, and is a little glad.
        self.poked += dt;
        if c.poke.is_some() {
            self.poked = if self.poked < 3.0 { 1.0 } else { 0.0 };
            if self.leaf.is_some() && !self.flies() {
                self.off = self.off.max(0.0);
            }
        }
        let glad = k!(self.poked; 0.4 0, 0.95 1, 3 1, 4.2 0);
        if glad > 0.0 {
            let to = seen(c).unwrap_or(vec2(0.0, 0.4));
            let up = Pose {
                head: vec3(0.02 + 0.12 * to.y, 0.5 * to.x - 0.55 * s, -0.10 * s),
                crane: Vec3::ZERO,
                tuft: p.tuft * 0.5,
                face: mien::LOW.mix(&mien::SMILE, 0.6).face,
                ..p
            };
            p = p.mix(&up, glad);
            eyes(&mut p, to, glad);
            p.beak += 0.16 * bump((self.poked - 1.1) / 0.3);
            if !self.sad {
                // It holds the end of the rope out to them.
                self.lift = self.lift.max(glad);
                p.wing[sides(s).0].raise += 0.9 * glad;
                p.wing[sides(s).0].swing += 0.9 * glad;
            }
        }
        if self.poked >= 1.1 && self.poked - dt < 1.1 {
            c.sound(Sound::Whisper, 0.97, 0.40);
        }
        if let Some(t) = &mut self.leaf {
            *t += dt;
            if *t >= FALLS && *t - dt < FALLS {
                c.soft.kick(Node::Head, vec3(0.0, -0.25, 0.0));
                c.soft.kick(Node::Tuft, vec3(0.0, -0.8, 0.0));
            }
        }
        if self.off >= 0.0 {
            self.off += dt;
            self.size = smooth(SLIDES + GONE, SLIDES + 0.1, self.off);
        }
        self.wave += dt;
        // From how it was found, down to where it sits.
        let there = smooth(0.1, 1.2, c.t);
        p = pass(&self.begin, &p, there, smooth(0.0, 1.5, c.t));
        if !self.sad {
            self.rope = there * smooth(1.2, 0.6, self.up.unwrap_or(0.0));
        }
        // Not sad any more, it does not wait for the end. The leaf does not vanish with this act.
        let better = self.sad && c.mood.band() != Band::Sad && self.poked > 4.0;
        let mut over = false;
        if self.up.is_none() && !self.flies() && c.t > if better { 6.0 } else { self.len } {
            let stays = self.sad && mopes(c.mood);
            if !stays {
                self.up = Some(0.0);
            }
            over = stays && (self.leaf.is_none() || self.off >= 0.0);
            self.off = self.off.max(0.0);
        }
        let mut rises = 0.0;
        if let Some(u) = &mut self.up {
            *u += dt;
            rises = rise(&mut p, s, *u);
            over = *u > RISES;
        }
        self.slow.step(&mut p, 4.9, dt, c.rng);
        let down = smooth(0.1, 0.9, c.t).max((self.begin.foot[0].pitch > 0.6 || self.begin.lean.x < -0.7) as u8 as f32) * (1.0 - rises);
        self.skin.rest(&mut p, down);
        self.base = Some(self.skin.base(&p));
        if self.sad && self.up.is_none() {
            let pool = if self.back.step(c, smooth(0.1, 0.9, c.t)) { 0.40 } else { 0.0 };
            c.sky.want(Sky { cloud: 0.46 - 0.12 * glad, over: vec2(p.at.x + 0.10 * s, self.top + ABOVE), rain: 0.15, pool, pool_x: sole(&seat(s), sides(s).1).x + 0.22 * s });
        }
        *c.pose = p;
        if over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        away_with([&mut self.rope, &mut self.size], dt)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if let Some(at) = self.leaf(rig).filter(|_| self.size > 0.01) {
            // The red one of the things that lie about at the pond.
            souvenir::draw(2, rig, &at, cam);
        }
        if self.rope > 0.02 {
            let hand = rig.hook(if self.side > 0.0 { Hook::WingR } else { Hook::WingL }).translation;
            rig.add(&rope(hand.into(), self.side, self.lift, self.wave, self.rope), &Affine3A::IDENTITY, Paint::SATIN, cam);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        contact(c, body, cam, self.base, 0.32);
    }
}

/// The skipping rope as it lies there, one end by its foot or (`lift`) in its wing, the other by itself.
/// `wave`: seconds since a swing went into it. `there`: 0 to 1, it comes and goes by growing thick and thin.
fn rope(hand: Vec3, s: f32, lift: f32, wave: f32, there: f32) -> Mesh {
    const N: usize = 90;
    const THICK: f32 = 0.034;
    let rest = |q: f32| vec3(lerp(0.42, 1.50, q) * s + 0.05 * (q * 5.0).sin(), THICK, 0.52 - 0.34 * q + 0.13 * (q * 7.5 + 0.6).sin());
    let line: Vec<Vec3> = (0..N).map(|i| {
        let q = i as f32 / (N - 1) as f32;
        let mut p = rest(q);
        // What is held draws the first piece up from the ground.
        let hold = lift * (1.0 - q / 0.45).max(0.0).powi(2);
        p = p.lerp(vec3(hand.x + (p.x - hand.x) * (q / 0.45).min(1.0), hand.y, hand.z), hold);
        // The swing runs along, and is gone before it reaches the end.
        let at = 0.12 + wave * 0.85;
        p.y += 0.24 * (-((q - at) / 0.075).powi(2)).exp() * smooth(1.05, 0.25, at) * smooth(0.0, 0.15, wave);
        p
    }).collect();
    // Grips and stripes are as long as they are, however far it is pulled.
    let mut far = vec![0.0; N];
    for i in 1..N {
        far[i] = far[i - 1] + line[i].distance(line[i - 1]);
    }
    let along = |q: f32| far[(q * (N - 1) as f32).round() as usize];
    let grip = |l: f32| l.min(far[N - 1] - l) < 0.15;
    let (red, cream, wood) = (hex(crate::props::rope::RED), hex(0xFFF6E8), hex(0xE9B878));
    Mesh::tube(&line, &|q| if grip(along(q)) { 0.052 } else { THICK } * there, 7, &|q| match along(q) {
        l if grip(l) => wood,
        l if (l * 11.0).fract() < 0.30 => cream,
        _ => red,
    })
}

// ---- only listless ----

/// Nobody has had a kind word for it for some hours; else it is well. Slowly it sits down, its tuft goes soft, it heaves a
/// sigh, looks up at people and down at the floor again; and there it sits, for the better part of a minute. No cloud, no
/// rope, nothing that has to be comforted. It is not `firm`: a finger or a bite is all that is missing, and whatever comes of
/// that takes its place at once.
pub struct Wilt {
    skin: Skin,
    slow: Slow,
    /// What it looked like when it began, and which side it turns to (0: not begun).
    begin: Pose,
    side: f32,
    /// When it gets up, and since when it does.
    len: f32,
    up: Option<f32>,
    /// How often somebody had been kind to it by then (Mood::cares).
    cares: u32,
    /// It only breathes now.
    rests: bool,
    base: Option<Vec2>,
    top: f32,
}

/// What it does there, and when (seconds): the sigh; two looks at people. Then it only breathes.
const HEAVES: f32 = 2.3;
const LIFTS: [f32; 2] = [7.4, 24.0];

impl Wilt {
    pub fn new() -> Self {
        let skin = Skin::feel();
        Wilt { top: skin.top(&slump(1.0)), skin, slow: Slow::new(), begin: Pose::default(), side: 0.0, len: 45.0, up: None, cares: 0, rests: false, base: None }
    }
}

impl Act for Wilt {
    fn name(&self) -> &'static str {
        "wilt"
    }
    fn casts(&self) -> bool {
        self.base.is_none()
    }
    fn crown(&self, _p: &Pose) -> f32 {
        self.top + TUFT
    }
    fn pace(&self) -> f32 {
        if self.rests { 20.0 } else { 30.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            (self.begin, self.side, self.len, self.cares) = (c.plain, people(c), c.rng.range(40.0, 55.0), c.mood.cares);
        }
        let (s, t, dt) = (self.side, c.t, c.dt);
        let mut p = slump(s);
        self.rests = t > HEAVES + SIGH;
        if !self.rests {
            sighs(&mut p, t - HEAVES);
        }
        if c.at(HEAVES + 1.95) {
            c.sound(Sound::Sigh, 0.95, 0.16);
        }
        for at in LIFTS {
            // First its eyes, then a little of its head.
            let (a, b) = (k!(t - at; 0 0, 0.35 1, 2.3 1, 2.8 0), k!(t - at; 0.15 0, 0.8 1, 2.4 1, 3.3 0));
            if a > 0.0 || b > 0.0 {
                self.rests = false;
                let to = seen(c).unwrap_or(vec2(0.0, 0.35));
                stir(&mut p, vec3(0.16 + 0.08 * to.y, 0.35 * to.x - 0.15 * s, 0.0) * b, Vec3::ZERO);
                eyes(&mut p, to, 1.1 * a);
            }
        }
        // The head goes first.
        p = pass(&self.begin, &p, smooth(0.45, 1.6, t), smooth(0.0, 1.3, t));
        // Somebody was kind to it from afar: it does not sit there any longer for nothing.
        if self.up.is_none() && (t > self.len || c.mood.cares != self.cares) {
            self.up = Some(0.0);
        }
        let mut rises = 0.0;
        if let Some(u) = &mut self.up {
            *u += dt;
            rises = rise(&mut p, s, *u);
            self.rests = false;
        }
        self.slow.step(&mut p, 4.6, dt, c.rng);
        let down = smooth(0.45, 1.3, t).max((self.begin.foot[0].pitch > 0.6 || self.begin.lean.x < -0.7) as u8 as f32) * (1.0 - rises);
        self.skin.rest(&mut p, down);
        self.base = Some(self.skin.base(&p));
        *c.pose = p;
        if self.up.is_some_and(|u| u > RISES) { Flow::Done } else { Flow::Stay }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        contact(c, body, cam, self.base, 0.32);
    }
}

/// The same where it has to stay as people have put it: on its egg, behind the edge of the screen, with their sign in its
/// wings. There it does not sit down for that. But over whatever it does its face can say so, and its head: they hang, it heaves
/// a sigh, looks up at people and down again. Without a word, and without a sound.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Pines {
    /// How often somebody had been kind to it when that came over it (Mood::cares). None: it is over.
    cares: Option<u32>,
    /// For so long already (seconds). Below zero it still waits: what it is in the middle of comes to its end first.
    t: f32,
    /// So far its head hangs (radians).
    nod: f32,
    /// How much of all that is to be seen, 0 to 1; and does it change just now?
    much: f32,
    pub(crate) lively: bool,
}

/// It waits no longer than that, and then lasts so long.
const HELD_BACK: f32 = 12.0;
const LASTS: f32 = 45.0;
/// An act that asks for no more pictures a second than that only stands or sits there.
const STILL: f32 = 15.0;

impl Pines {
    /// `sign`: it holds one. That reaches up to its beak, which is not to vanish behind it.
    pub(crate) fn begin(&mut self, m: &Mood, sign: bool) {
        // (If it has not got over the last hours yet, it sighs once more.)
        (self.cares, self.t) = (Some(m.cares), if self.much > 0.0 { 0.0 } else { -HELD_BACK });
        self.nod = if sign { 0.05 } else { 0.20 };
    }
    /// Something else begins.
    pub(crate) fn end(&mut self) {
        self.cares = None;
    }
    /// It has come over it, or is about to: till that is over it takes up nothing else.
    pub(crate) fn on(&self) -> bool {
        self.cares.is_some()
    }
    /// Over the pose of the act. `pace`: how much that has to do just now (`Act::pace`); `to`: where people are (see `toward`).
    pub(crate) fn wear(&mut self, p: &mut Pose, m: &Mood, pace: f32, to: Option<Vec2>, dt: f32) {
        if self.cares.is_some_and(|n| n != m.cares) || self.t > LASTS {
            self.cares = None;
        }
        if self.cares.is_none() && self.much == 0.0 {
            self.lively = false;
            return;
        }
        // What it does fast, with a finger or the pointer, comes first: then this has to wait.
        let (free, on) = (pace <= USUAL, self.on());
        if on && self.t < 0.0 {
            self.t = if pace <= STILL { 0.0 } else { (self.t + dt).min(0.0) };
        } else if on && free {
            self.t += dt;
        }
        let t = self.t;
        let goal = (on && free && t >= 0.0) as u8 as f32;
        glide(&mut self.much, goal, if goal > 0.0 || t > LASTS { 0.35 } else { 0.12 }, dt);
        if (self.much - goal).abs() < 0.003 {
            self.much = goal;
        }
        if self.much == 0.0 {
            return;
        }
        let mut q = *p;
        mien::LOW.strong(0.9).mix(&mien::SAD, smooth(34.0, 4.0, m.level)).put(&mut q);
        q.tuft = q.tuft.max(LIMP * 0.6);
        q.curious = 0.0;
        q.squash *= 0.98;
        stir(&mut q, vec3(-self.nod, 0.0, 0.0), vec3(0.0, -0.1 * self.nod, 0.0));
        sighs(&mut q, t - HEAVES);
        self.lively = self.much != goal || (HEAVES..HEAVES + SIGH).contains(&t);
        for at in LIFTS {
            // First its eyes, then a little of its head.
            let (a, b) = (k!(t - at; 0 0, 0.35 1, 2.3 1, 2.8 0), k!(t - at; 0.15 0, 0.8 1, 2.4 1, 3.3 0));
            if a > 0.0 || b > 0.0 {
                self.lively = true;
                // (To the side of the pointer. But its people sit higher than that.)
                let (to, down) = (to.map_or(vec2(0.0, 0.35), |to| vec2(to.x, to.y.max(0.25))), Vec2::from(q.face.look));
                stir(&mut q, vec3(self.nod.max(0.12) + 0.08 * to.y, 0.30 * to.x, 0.0) * b, Vec3::ZERO);
                eyes(&mut q, to, 1.1);
                q.face.look = down.lerp(q.face.look.into(), a).to_array();
            }
        }
        *p = p.mix(&q, self.much);
    }
}

// ---- together ----

/// How far they had come when somebody picked it up: so many seconds, sad or not, and so often it had said something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sat {
    secs: f32,
    sad: bool,
    said: u8,
}

/// Somebody sits with it for five minutes; they may go on with their work.
pub struct Sit {
    minutes: u32,
    sad: bool,
    /// So many seconds of them were over when it was put down again (0: nobody has picked it up), and so many are over now.
    from: f32,
    sat: f32,
    skin: Skin,
    slow: Slow,
    begin: Pose,
    side: f32,
    said: u8,
    talk: f32,
    poked: f32,
    pulled: bool,
    went: f32,
    back: Back,
    base: Option<Vec2>,
    top: f32,
}

/// It moves up by so much, in two pushes.
const NEARER: f32 = 0.45;

impl Sit {
    pub fn new() -> Self {
        let skin = Skin::feel();
        Sit {
            minutes: 0,
            sad: false,
            from: 0.0,
            sat: 0.0,
            top: skin.top(&beside(1.0)),
            skin,
            slow: Slow::new(),
            begin: Pose::default(),
            side: 0.0,
            said: 0,
            talk: 18.0,
            poked: 99.0,
            pulled: false,
            went: 0.0,
            back: Back::default(),
            base: None,
        }
    }
    /// It has been picked up and put down again: for the rest of the five minutes it sits here, a few seconds at least.
    pub fn again(s: Sat) -> Self {
        let from = s.secs.min(290.0);
        Sit { minutes: (from / 60.0) as u32, sad: s.sad, from, said: s.said, talk: if s.said == 0 { 18.0 } else { 70.0 }, ..Sit::new() }
    }
}

impl Act for Sit {
    fn name(&self) -> &'static str {
        "sit"
    }
    fn firm(&self) -> bool {
        !self.pulled
    }
    fn owes(&self) -> Option<Wish> {
        (self.minutes < 5).then_some(Wish::SitOn(Sat { secs: self.sat, sad: self.sad, said: self.said }))
    }
    fn numb(&self) -> bool {
        self.sad
    }
    fn casts(&self) -> bool {
        self.base.is_none()
    }
    fn crown(&self, p: &Pose) -> f32 {
        // At the end it stands up, and there is no cloud any more.
        if self.minutes < 5 { self.top + if self.sad { ABOVE + CLOUD } else { TUFT } } else { self.skin.top(p) + TUFT }
    }
    fn pace(&self) -> f32 {
        if self.minutes > 4 || self.poked < 4.0 { 30.0 } else { 20.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            (self.begin, self.side) = (c.plain, people(c));
            if c.plain.pitch < -0.2 {
                // Head down in its pond it cannot sit down: feet and belly would each go a way of their own. It comes up first, all in
                // one (see `Pet::play`), and sits down from there.
                self.begin = Pose { face: c.plain.face, ..Pose::default() };
            }
            self.sad |= self.from == 0.0 && c.mood.level < 20.0;
            if c.bubble.reply().is_some() {
                // Whatever it has just asked: this is the answer.
                c.bubble.hush();
            }
        }
        self.pulled = c.hand.far();
        self.sat = self.from + c.t;
        let sat = self.sat;
        if self.minutes < 5 && sat > (self.minutes + 1) as f32 * 60.0 {
            self.minutes += 1;
            c.mood.care(Care::Sit, c.now);
        }
        let (s, t, dt) = (self.side, c.t, c.dt);
        // How far it has come: 0 has just sat down, 1 the five minutes are over.
        let far = (sat / 300.0).min(1.0);
        let heart = if self.sad { smooth(0.0, 1.0, far) } else { 1.0 };
        let mut p = beside(s);
        let sad = p.face;
        p.face = sad.mix(&mien::SMILE.strong(0.5).face, heart);
        p.tuft *= 1.0 - 0.8 * heart;
        p.head.x += 0.08 * heart;
        p.lean.x += 0.05 * heart;
        // Half a beat late it gets off its belly and moves up, in two pushes, bottom first. (Not if they have put it there.)
        let late = if self.sad { 0.5 } else { 0.1 };
        let near = (self.from == 0.0) as u8 as f32;
        let go = near * (smooth(late + 1.0, late + 1.5, t) * 0.5 + smooth(late + 1.8, late + 2.3, t) * 0.5);
        c.walk.x += (go - self.went) * NEARER * s;
        self.went = go;
        let push = near * (bump((t - late - 0.95) / 0.6) + bump((t - late - 1.75) / 0.6));
        p.lean.z -= 0.10 * push * s;
        p.squash += 0.05 * push;
        p.foot[0].pitch -= 0.4 * push;
        p.foot[1].pitch -= 0.4 * push;
        // Pinched: it comes closer still.
        self.poked += dt;
        if c.poke.is_some() {
            if self.poked > 2.5 {
                if self.sad { c.sound(Sound::Whisper, 0.97, 0.32) } else { c.sound(Sound::Chuckle, 1.0, 0.35) }
            }
            self.poked = if self.poked < 2.6 { 0.6 } else { 0.0 };
            if !self.sad {
                c.fx.pop(Bit::Heart, vec2(0.3 * s, self.top), c.rng);
            }
        }
        let close = k!(self.poked; 0.25 0, 0.8 1, 2.8 1, 4 0);
        p.lean.z -= 0.10 * close * s;
        p.head.z -= 0.10 * close * s;
        p.crane.x += 0.03 * close * s;
        p.face.smile += (0.5 - p.face.smile) * close;
        lids(&mut p, close);
        // If it was well before, it dozes off after a while.
        let doze = if self.sad { 0.0 } else { k!(sat; 150 0, 156 1, 312 1, 313.5 0) * smooth(3.0, 9.0, t) };
        lids(&mut p, doze);
        p.head.x -= 0.14 * doze;
        p.head.z -= 0.05 * doze * s;
        if self.sad && self.said < 3 && self.minutes < 5 {
            self.talk -= dt;
            if self.talk < 0.0 && may_speak(c) && c.bubble.words().is_none() {
                self.said += 1;
                self.talk = c.rng.range(80.0, 105.0);
                c.tell(Say::Sitting);
            }
        }
        p = pass(&self.begin, &p, smooth(late, late + 1.1, t), smooth(late - 0.1, late + 1.3, t));
        let mut stands = 0.0;
        let end = if self.sad { 300.0 } else { 314.0 };
        let over = self.minutes == 5 && sat > end + 6.4;
        if self.minutes == 5 && sat > end {
            // It looks up: no more rain. It shakes itself, and gets up.
            let u = sat - end;
            let up = k!(u; 0 0, 0.7 1, 1.7 1, 2.2 0);
            p.head.x += 0.42 * up;
            p.face = p.face.mix(&mien::SMILE.face, smooth(0.2, 0.9, u));
            p.tuft *= smooth(0.8, 0.0, u);
            stands = smooth(1.7, 2.5, u);
            let mut shake = Pose::default();
            gesture::pose("shake", &mut shake, (u - 1.9).max(0.0), s);
            // Then it looks at them. For this once what it feels is stronger than what is left of the sadness.
            let thanks = smooth(3.0, 3.4, u);
            shake.face = shake.face.mix(&mien::HAPPY.face, thanks);
            shake.head += vec3(0.04, 0.10 * s, -0.10 * s) * thanks;
            shake.life = 0.0;
            p = pass(&p, &shake, stands, smooth(1.8, 2.3, u));
            if self.sad && u >= 3.4 && u - dt < 3.4 {
                c.tell(Say::Rescued);
            }
        }
        self.slow.step(&mut p, lerp(4.9, 3.9, heart), dt, c.rng);
        self.skin.rest(&mut p, smooth(late, late + 0.8, t).max((self.begin.lean.x < -0.7) as u8 as f32) * (1.0 - stands));
        self.base = Some(self.skin.base(&p));
        if self.sad {
            // 8, 6, 4, 2 and no more drops in a second, minute by minute.
            let rain = [8.0, 6.0, 4.0, 2.0, 0.0, 0.0][self.minutes as usize];
            let there = self.back.step(c, smooth(late, late + 0.8, t));
            c.sky.want(Sky {
                cloud: lerp(1.0, 0.22, far) * smooth(302.0, 299.0, sat),
                over: vec2(p.at.x + 0.05, self.top + ABOVE),
                rain,
                pool: if there { lerp(1.0, 0.18, far) * smooth(306.0, 300.0, sat) } else { 0.0 },
                pool_x: 0.0,
            });
            c.drips();
        }
        *c.pose = p;
        if over { Flow::Done } else { Flow::Stay }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        contact(c, body, cam, self.base, 0.32);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::pet::{Pointer, World};
    use crate::raster::Raster;
    use crate::rig::{Part, Region};

    /// How long the line is along which toes go into the belly before our eyes, in the picture just made (duck units). If one
    /// is only hidden by the other, there is a step between them. (A heel may touch what it lies against.) And how much of
    /// each foot the belly does not hide, 0 to 1.
    pub fn bitten(p: &mut Pet) -> (f32, [f32; 2]) {
        let f = p.frame();
        let (w, h, corner) = (f.body.w, f.body.h, vec2(f.x as f32, f.y as f32));
        let cam = Cam::new(p.spot.x - corner.x, p.spot.y - corner.y, p.unit(), TILT);
        // For every pixel how near the surface in front is, and whether it belongs to the toes.
        let near = |part: Part| {
            let mut o = vec![(f32::MIN, false); w * h];
            let mesh = p.rig.flesh(part);
            let at: Vec<[f32; 4]> = p.rig.now(part, &cam).map(|q| cam.see(q)).collect();
            for t in mesh.idx.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| at[t[i] as usize]);
                let toes = t.iter().all(|i| mesh.pos[*i as usize].z > 0.13);
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let (lo, hi) = (|i: usize| a[i].min(b[i]).min(c[i]).ceil().max(0.0) as usize, |i: usize| a[i].max(b[i]).max(c[i]).max(0.0) as usize);
                for y in lo(1)..=hi(1).min(h - 1) {
                    for x in lo(0)..=hi(0).min(w - 1) {
                        let e = |p: [f32; 4], q: [f32; 4]| ((q[0] - p[0]) * (y as f32 - p[1]) - (x as f32 - p[0]) * (q[1] - p[1])) / area;
                        let k = [e(b, c), e(c, a), e(a, b)];
                        let z = k[0] * a[2] + k[1] * b[2] + k[2] * c[2];
                        if k.iter().all(|k| *k >= 0.0) && z > o[y * w + x].0 {
                            o[y * w + x] = (z, toes);
                        }
                    }
                }
            }
            o
        };
        let skin = near(Part::Skin);
        let mut n = 0;
        let seen = [Part::FootL, Part::FootR].map(|foot| {
            let foot = near(foot);
            let ahead = |i: usize| (foot[i].0 > -9.0 && skin[i].0 > -9.0).then(|| foot[i].0 - skin[i].0);
            for i in 0..w * (h - 1) - 1 {
                let bites = |j: usize| ahead(i).zip(ahead(j)).is_some_and(|(a, b)| a * b < 0.0 && (a - b).abs() < 0.05 && (foot[i].1 || foot[j].1));
                n += (bites(i + 1) || bites(i + w)) as usize;
            }
            let all = || foot.iter().zip(&skin).filter(|(f, _)| f.0 > -9.0);
            all().filter(|(f, s)| f.0 > s.0).count() as f32 / all().count().max(1) as f32
        });
        (n as f32 / p.unit(), seen)
    }

    /// From its feet onto its bottom, from there onto its belly, and all the way back again, and also when a finger comes down on
    /// it or draws at it: its feet are in front of the belly, under it or behind it, but on the way from here to there they do
    /// not come through it. No toe is bitten off by the belly, and none swims on it. And whoever sits there shows both soles
    /// for as long as somebody holds the belly, wherever that is drawn.
    #[test]
    fn its_feet_never_come_through_its_belly() {
        #[derive(Clone, Copy, Debug)]
        enum Then { Kind, Better, Sit, Wilt, Leave, Tap(f32), Draw(Vec2) }
        use Then::*;
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut bad = vec![];
        for (side, act, mood, secs, then, more) in [
            (1.0, "gloom", 0.0, 3.0, Kind, 6.0),
            (-1.0, "gloom", 0.0, 3.0, Sit, 2.5),
            (1.0, "gloom", 0.0, 3.0, Wilt, 2.5),
            (1.0, "gloom", 0.0, 3.0, Leave, 2.0),
            (-1.0, "low", 10.0, 2.0, Better, 1.6),
            (1.0, "wilt", 40.0, 2.0, Kind, 1.6),
            (-1.0, "walk", 60.0, 0.9, Wilt, 2.0),
            // Half down, its toes stand up already, still under the belly.
            (1.0, "big/book", 60.0, 1.35, Wilt, 1.6),
            (1.0, "low", 10.0, 0.7, Tap(0.55), 1.4),
            (-1.0, "sit", 60.0, 1.5, Tap(0.55), 1.4),
            (1.0, "wilt", 40.0, 1.7, Tap(1.45), 1.4),
            // It has just breathed in.
            (1.0, "gloom", 0.0, 1.25, Tap(1.30), 1.0),
            (-1.0, "gloom", 0.0, 1.25, Tap(0.55), 1.0),
            (1.0, "low", 10.0, 2.35, Draw(vec2(0.65, -0.1)), 0.6),
            (-1.0, "low", 10.0, 1.2, Draw(vec2(-0.45, -0.3)), 0.6),
            (1.0, "sit", 60.0, 1.85, Draw(vec2(0.45, -0.3)), 0.6),
            (-1.0, "sit", 60.0, 2.8, Draw(vec2(-0.65, -0.1)), 0.6),
        ] {
            let mut p = Pet::new(7, start);
            p.memory.born = start.unix - 1e6;
            (p.settings.size, p.settings.talk) = (2, false);
            p.begin();
            p.mood.set(mood);
            p.pointer(Pointer::Move(p.spot + vec2(3.0 * side, -1.0) * p.unit()));
            let (name, with) = act.split_once('/').unwrap_or((act, ""));
            p.play(crate::acts::by_name(name, with).expect("an act"), 0.3);
            let (mut t, mut shown) = (0.0, vec![]);
            // (Sitting, a heel leans on the belly.)
            let most = if matches!(then, Tap(_) | Draw(_)) { 0.18 } else { 0.24 };
            let mut go = |p: &mut Pet, secs: f32, seen: bool| {
                for _ in 0..(secs * 30.0) as i32 {
                    t += 1.0 / 30.0;
                    p.tick(1.0 / 30.0, start.later(t));
                    let (line, soles) = if seen { bitten(p) } else { (0.0, [1.0; 2]) };
                    if line > most {
                        bad.push((act, then, side, p.doing(), t as f32, line));
                    }
                    shown.push(soles);
                }
            };
            go(&mut p, secs, !matches!(then, Draw(_)));
            match then {
                Kind => { p.mood.care(Care::Rub, p.now); }
                Sit => p.play(Box::new(super::Sit::new()), 0.3),
                Wilt => p.play(Box::new(super::Wilt::new()), 0.3),
                Leave => p.play(Box::new(crate::acts::trip::Leave::new()), 0.3),
                Tap(high) => {
                    let at = p.spot - Vec2::Y * high * p.unit();
                    assert!(p.pointer(Pointer::Down(at)), "{act}: the finger does not meet it");
                    go(&mut p, 0.1, true);
                    p.pointer(Pointer::Up(at));
                }
                Draw(far) => {
                    // (Fingers feel for what has been drawn.)
                    p.frame();
                    let at = |k: f32| p.spot + vec2(0.05 + far.x * k, -0.6 - far.y * k) * p.unit();
                    let way = [0.0, 0.25, 0.5, 0.75, 1.0].map(at);
                    assert!(p.pointer(Pointer::Down(way[0])), "{act}: the finger does not meet it");
                    for q in way {
                        p.pointer(Pointer::Move(q));
                        go(&mut p, 0.07, true);
                    }
                    go(&mut p, 0.5, true);
                    p.pointer(Pointer::Up(way[4]));
                }
                Better => {
                    // Only in a while it gets up by itself.
                    p.mood.set(70.0);
                    while more > 0.0 && p.plain.foot[0].pitch > 0.85 {
                        go(&mut p, 0.1, false);
                    }
                }
            }
            go(&mut p, more, true);
            if matches!(then, Draw(_)) {
                // (Untouched the belly hides a quarter of the near one now and then: its heel.)
                let least = [0, 1].map(|i| shown.iter().map(|s| s[i]).fold(1.0, f32::min));
                assert!(least.iter().all(|s| *s > 0.7), "{act} {then:?}: only {least:?} of its soles are to be seen");
                assert_eq!(p.doing(), act);
            }
        }
        assert!(bad.is_empty(), "{} pictures in which it bites its toes, such as {:?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
        // Where it comes to rest it lies on the ground, and not on its feet.
        let skin = Skin::feel();
        for p in [seat(1.0), slump(1.0), beside(1.0), lie(&skin, 1.0), gaze(&skin, 1.0)] {
            assert!(p.foot.iter().all(|f| under(f) == 0.0), "{:?}", p.foot);
        }
    }

    /// While fingers are on somebody who sits there, the belly keeps off the feet, and a moment later it lies on the heels again as
    /// if nothing had been. That comes and goes little by little: from one picture to the next no foot jumps out, nor back.
    #[test]
    fn its_feet_do_not_jump_when_it_is_touched() {
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        for spot in [[Region::Head; 2], [Region::Beak; 2], [Region::WingL, Region::WingR]] {
            let mut p = Pet::new(7, start);
            p.memory.born = start.unix - 1e6;
            (p.settings.size, p.settings.talk) = (2, false);
            p.begin();
            p.mood.set(10.0);
            p.pointer(Pointer::Move(p.spot + vec2(3.0, -1.0) * p.unit()));
            p.play(Box::new(Low::new(true)), 0.3);
            for i in 1..=150 {
                p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
            }
            let mut shown = vec![bitten(&mut p).1];
            // In the middle of what there is to be seen of that.
            let cam = p.desk_cam();
            p.rig.bend(&p.pose, &p.soft, &cam);
            let some = (0..900).map(|i| p.spot + vec2((i % 30) as f32 / 15.0 - 1.0, (i / 30) as f32 / -20.0) * p.unit());
            let some: Vec<Vec2> = some.filter(|q| p.rig.pick(q.x, q.y).is_some_and(|o| spot.contains(&o.0))).collect();
            let mid = some.iter().sum::<Vec2>() / some.len() as f32;
            let at = some.into_iter().min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid))).expect("a place");
            p.frame();
            assert!(p.pointer(Pointer::Down(at)) && p.hand.hold.is_some_and(|h| spot.contains(&h.region)), "{spot:?}: {:?}", p.hand.hold);
            for i in 1..=100 {
                if i == 20 {
                    p.pointer(Pointer::Up(at));
                }
                p.tick(1.0 / 60.0, start.later(2.5 + i as f64 / 60.0));
                shown.push(bitten(&mut p).1);
            }
            let jump = shown.windows(2).map(|s| (s[1][0] - s[0][0]).abs().max((s[1][1] - s[0][1]).abs())).fold(0.0, f32::max);
            assert!(jump < 0.08, "{spot:?}: {jump} of a foot at once, {shown:.2?}");
            assert_eq!(p.doing(), "low");
        }
    }

    /// Five minutes beside it bring it from nothing to 22: still sad. But it has said thanks just now, that must last a
    /// while.
    #[test]
    fn the_cloud_does_not_come_back_at_once() {
        let mut now = Now { unix: 1.8e9, day: 1, month: 3, ..Now::default() };
        let mut m = Mood::new(now);
        let mut minutes = |m: &mut Mood, n: u32| {
            for _ in 0..n * 60 {
                now.unix += 1.0;
                m.tick(now, &Settings::default(), &World::default(), false, false);
            }
            now
        };
        m.set(0.0);
        for _ in 0..5 {
            let now = minutes(&mut m, 1);
            m.care(Care::Sit, now);
        }
        minutes(&mut m, 10);
        assert!(m.band() == Band::Sad && !mopes(&m), "{:?} at {}", m.band(), m.level);
        minutes(&mut m, 10);
        assert!(mopes(&m), "{:?} at {}", m.band(), m.level);
    }

    /// The patches in a picture that do not touch each other: the pixels of each. (A speck is none.)
    fn patches(mut on: Vec<bool>, w: usize) -> Vec<Vec<usize>> {
        let h = on.len() / w;
        let mut all = vec![];
        for i in 0..w * h {
            let (mut one, mut next) = (vec![], vec![i]);
            if !std::mem::take(&mut on[i]) {
                continue;
            }
            while let Some(i) = next.pop() {
                one.push(i);
                let (x, y) = (i % w, i / w);
                for (x, y) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                    if x < w && y < h && std::mem::take(&mut on[y * w + x]) {
                        next.push(y * w + x);
                    }
                }
            }
            if one.len() > 8 {
                all.push(one);
            }
        }
        all
    }

    /// In how many pieces it is in the picture.
    fn pieces(p: &mut Pet) -> usize {
        let f = p.frame();
        patches(f.body.px.iter().map(|p| p[3] > 60).collect(), f.body.w).len()
    }

    /// How many pixels the gap is between the greatest piece of the duck and the one that is farthest from it, whatever else there is
    /// in the picture: 0 if it is all in one.
    pub fn apart(p: &mut Pet, r: &mut Raster) -> f32 {
        let (w, h, unit) = (r.w, r.h, p.unit());
        let cam = Cam::new(w as f32 / 2.0, h as f32 * 0.7, unit, TILT);
        p.rig.bend(&p.pose, &p.soft, &cam);
        p.rig.pin(&p.pose, &p.soft);
        let mut px = vec![[0; 4]; w * h];
        p.rig.draw(r, &mut px, &p.pose, true, unit);
        let mut all = patches(px.iter().map(|p| p[3] > 60).collect(), w);
        all.sort_by_key(|one| one.len());
        let most = all.pop().unwrap_or_default();
        let at = |i: &usize| vec2((i % w) as f32, (i / w) as f32);
        let gap = |one: &Vec<usize>| one.iter().flat_map(|a| most.iter().map(move |b| at(a).distance(at(b)))).fold(f32::MAX, f32::min);
        all.iter().map(gap).fold(0.0, f32::max)
    }

    /// Head down in its pond, and somebody asks it to sit down with them: whenever that is, and however it feels, it comes up in one
    /// piece and sits down in one piece.
    #[test]
    fn it_sits_down_whole_from_its_head() {
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut r = Raster::new(420, 420);
        let mut bad = vec![];
        for (kind, name, mood) in [("gesture", "upend", 70.0), ("gesture", "upend", 15.0), ("big", "fish", 70.0)] {
            for at in [0.7, 0.9, 1.0, 1.2, 2.0, 3.5, 4.5, 4.8, 5.0, 5.3] {
                let mut p = Pet::new(7, start);
                p.memory.born = start.unix - 1e6;
                (p.settings.size, p.settings.talk) = (1, false);
                p.begin();
                p.mood.set(mood);
                p.play(crate::acts::by_name(kind, name).unwrap(), 0.0);
                let from = (at * 60.0) as i32;
                let mut most = (0.0f32, 0.0);
                for i in 1..=from + 90 {
                    p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                    if i == from {
                        p.play(Box::new(Sit::new()), 0.35);
                    } else if i > from && i % 3 == 0 {
                        let gap = apart(&mut p, &mut r);
                        if gap > most.0 {
                            most = (gap, (i - from) as f32 / 60.0);
                        }
                    }
                }
                assert_eq!(p.doing(), "sit");
                if most.0 > 3.0 {
                    bad.push((name, mood, at, most));
                }
            }
        }
        assert!(bad.is_empty(), "so many pixels apart, so many seconds later: {bad:?}");
    }

    /// For minutes it lies there, and people look at it. Its feet stay on it, whichever way it lies and whatever it does there;
    /// while it lies down, too, when somebody has touched it, and when somebody sits down with it.
    #[test]
    fn its_feet_stay_on_it_in_the_rain() {
        let mut bad = vec![];
        for (side, size, sits) in [(1.0, 2, false), (-1.0, 1, true)] {
            let start = Now { unix: 1_781_524_800.0, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
            let mut p = Pet::new(7, start);
            p.memory.born = start.unix - 1e6;
            // (A bubble that waits for an answer would be a piece, too.)
            (p.settings.size, p.settings.talk) = (size, false);
            p.begin();
            p.mood.set(0.0);
            // Whoever looks at it sits on that side.
            p.pointer(Pointer::Move(p.spot + vec2(3.0 * side, -1.0) * p.unit()));
            p.play(Box::new(Gloom::new()), 0.3);
            // In so many seconds it does all there is to do: it sighs, turns over, looks at them, and nestles down.
            for i in 1..=30 * 100 {
                p.tick(1.0 / 30.0, start.later(i as f64 / 30.0));
                if i % if i < 130 { 2 } else { 15 } == 0 && pieces(&mut p) != 1 {
                    bad.push((side, "lies", i as f32 / 30.0));
                }
            }
            assert_eq!(p.doing(), "gloom");
            let from = p.now;
            if sits {
                p.play(Box::new(Sit::new()), 0.3);
            } else {
                p.mood.care(Care::Rub, from);
            }
            for i in 1..=30 * 7 {
                p.tick(1.0 / 30.0, from.later(i as f64 / 30.0));
                if i % 3 == 0 && pieces(&mut p) != 1 {
                    bad.push((side, p.doing(), i as f32 / 30.0));
                }
            }
        }
        assert!(bad.is_empty(), "{} pictures with something loose, such as {:?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
    }

    /// The taskbar lies over what is below the lower edge: the puddle is to be seen whole, on a desk and on a phone, wherever it
    /// sits down in the rain. And when all is well again it goes back to where it stood.
    #[test]
    fn its_puddle_is_seen_whole() {
        let start = Now { unix: 1.8e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let desk = crate::pet::Area { x: 0.0, y: 0.0, w: 1280.0, h: 760.0, scale: 1.0 };
        let phone = crate::pet::Area { w: 390.0, h: 700.0, scale: 1.3, ..desk };
        for (area, x, size) in [(desk, 640.0, 1), (desk, 640.0, 2), (phone, 257.0, 1)] {
            for level in [0.0, 12.0] {
                let mut p = Pet::new(7, start);
                p.memory.born = start.unix - 1e6;
                (p.settings.size, p.settings.talk) = (size, false);
                (p.areas, p.spot) = (vec![area], vec2(x, 9999.0));
                p.begin();
                let (home, wide) = (p.spot, 2.0 * p.unit());
                p.mood.set(level);
                p.play(if level > 0.0 { Box::new(Low::new(true)) as Box<dyn Act> } else { Box::new(Gloom::new()) }, 0.3);
                let mut water = 0;
                for i in 1..=60 * 9 {
                    p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
                    if i % 6 > 0 {
                        continue;
                    }
                    let f = p.frame();
                    // (Water is blue, and its shadow is not.)
                    let row = |y: i32| f.air.px.chunks(f.air.w).nth((y - f.y).max(0) as usize).map_or(0, |r| r.iter().filter(|p| p[0].abs_diff(p[2]) > 12).count());
                    let edge = (area.y + area.h) as i32;
                    // (A drop may fly further.)
                    let below = (edge..f.y + f.air.h as i32).map(row).max().unwrap_or(0);
                    assert!(below < 8, "{} wide, size {size}, mood {level}, {} s: {below} pixels of it lie under the taskbar", area.w, i as f32 / 60.0);
                    water = (home.y as i32 - (0.2 * wide) as i32..edge).map(row).max().unwrap_or(0);
                }
                assert!(water as f32 > 0.3 * wide, "{} wide, size {size}, mood {level}: a puddle of {water} pixels", area.w);
                p.mood.set(70.0);
                p.world = World { quiet: 60.0, ..World::default() };
                for i in 1..=60 * 240 {
                    p.tick(1.0 / 60.0, start.later(9.0 + i as f64 / 60.0));
                }
                assert!((p.spot - home).length() < 0.12 * p.unit(), "{} wide, size {size}, mood {level}: it stood at {home}, and is at {}", area.w, p.spot);
            }
        }
    }

    /// It lies in the rain, or stands there. After five seconds somebody takes hold of it at a place and pulls so far (duck
    /// units, y up). `each` sees every picture of the next second, and how much later that is.
    fn lifted(rains: bool, side: f32, size: u8, grab: Vec2, pull: Vec2, mut each: impl FnMut(f32, &mut Pet)) {
        let start = Now { unix: 1.77e9, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut p = Pet::new(7, start);
        p.memory.born = start.unix - 1e6;
        (p.settings.size, p.settings.talk) = (size, false);
        p.begin();
        // (Its corner beside it is no piece of it.)
        p.memory.grow.out = false;
        p.mood.set(if rains { 0.0 } else { 70.0 });
        p.pointer(Pointer::Move(p.spot + vec2(3.0 * side, -1.0) * p.unit()));
        p.play(if rains { Box::new(Gloom::new()) as Box<dyn Act> } else { Box::new(crate::acts::idle::Idle::new(60.0)) }, 0.3);
        for i in 1..=60 * 6 {
            p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
            if i == 60 * 5 {
                // (Fingers feel for what has been drawn.)
                p.frame();
                let q = p.spot + vec2(grab.x, -grab.y) * p.unit();
                p.pointer(Pointer::Down(q));
                p.pointer(Pointer::Move(q + vec2(pull.x, -pull.y) * p.unit()));
            } else if i > 60 * 5 {
                each(i as f32 / 60.0 - 5.0, &mut p);
            }
        }
        assert_eq!(p.doing(), "carry");
    }

    /// Lifted off the desktop it kicks, whether it has lain in the rain or stood there, and whatever people hold it by. Its feet
    /// stay on it.
    #[test]
    fn its_feet_stay_on_it_when_it_is_lifted() {
        let mut bad = vec![];
        for (rains, side, size, grab, pull) in [
            (true, 1.0, 1, vec2(0.10, 0.35), vec2(0.0, 1.5)),
            (true, -1.0, 0, vec2(0.39, 0.45), vec2(-0.74, 1.24)),
            (false, 1.0, 2, vec2(0.10, 0.35), vec2(0.0, 1.5)),
            (false, -1.0, 0, vec2(-0.08, 0.48), vec2(0.5, 2.0)),
            (false, 1.0, 1, vec2(0.28, 0.06), vec2(0.0, 2.3)),
            (false, -1.0, 0, vec2(-0.28, 0.06), vec2(-0.3, 2.3)),
        ] {
            lifted(rains, side, size, grab, pull, |t, p| {
                if pieces(p) != 1 {
                    bad.push((rains, side, size, p.hand.hold.map(|h| h.region), t));
                }
            });
        }
        assert!(bad.is_empty(), "{} pictures with something loose, such as {:?}", bad.len(), bad.iter().step_by(bad.len() / 12 + 1).collect::<Vec<_>>());
    }

    /// Lifted out of the rain it comes up to where its cloud is. That clears up behind it: nothing white lies over its face.
    #[test]
    fn its_cloud_does_not_hide_its_face_when_it_is_lifted() {
        for (side, size, grab, pull) in [(1.0, 1, vec2(0.3, 0.3), vec2(0.2, 2.1)), (-1.0, 0, vec2(0.0, 0.35), vec2(0.0, 1.5)), (-1.0, 2, vec2(-0.2, 0.4), vec2(0.4, 1.8))] {
            let mut most = (0.0, 0.0);
            lifted(true, side, size, grab, pull, |t, p| {
                let u = p.unit();
                let f = p.frame();
                // (Some drops of the rain are still falling before it: they are blue.)
                let white = f.body.px.iter().zip(&f.air.px).filter(|(b, a)| b[3] == 255 && a[3] > 60 && a[2] as i32 - (a[0] as i32) < 60).count();
                let n = white as f32 / (u * u);
                most = if n > most.0 { (n, t) } else { most };
            });
            assert!(most.0 < 0.01, "on the side {side}, size {size}: {} square units of it are behind the cloud after {} s", most.0, most.1);
        }
    }
}
