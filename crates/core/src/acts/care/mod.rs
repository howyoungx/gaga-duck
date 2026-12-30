//! Its small troubles, and people who have been away for days. No care they have taken or not has anything
//! to do with them, they cost nothing, and they are over by themselves.
//!
//! What it has is `Grow::ail`; this file decides when that begins and shows it (`Look`), whatever the duck does meanwhile. What makes it
//! well is an act: spoon.rs for its nose, water.rs for its curl and its belly. As soon as that sets `Grow::ail` to None, it is gone here.
use super::keys::{k, osc};
use super::{gesture, year, Act, Ctx, Flow, Room};
use crate::canvas::{capsule, ink, Canvas};
use crate::fx::Bit;
use crate::grow::{self, Says};
use crate::look;
use crate::menu::id;
use crate::mien;
use crate::mood::{today, Care};
use crate::pet::{Ask, Pet};
use crate::pose::Pose;
use crate::props::toys;
use crate::rig::{Cam, Rig};
use crate::soft::{Node, Soft};
use crate::synth::{Cue, Sound};
use crate::util::{glide, hold, lerp, smooth};
use crate::brain::Wish;
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};

mod back;
mod spoon;
mod water;

/// Sheet 55 is done: it may sneeze, and there is a line for that in the menu.
pub const READY: bool = true;

/// What it has.
const NOSE: u8 = 1;
const CURL: u8 = 2;
const BELLY: u8 = 3;

/// It is over by itself after so many seconds.
const LASTS: f64 = 3.0 * 3600.0;
/// Days from one to the next, and days before the first.
const APART: u32 = 6;
const NEW: f64 = 3.0 * 86_400.0;
/// So long somebody has been there with it before anything comes over it.
const SETTLES: f32 = 90.0;
/// A rumble goes through its belly every so many seconds, and takes so long.
const RUMBLES: f32 = 20.0;
const RUMBLE: f32 = 1.9;

/// What is to be seen on it: a bubble at its nose, a web after some days.
#[derive(Default)]
pub struct Look {
    /// What it has, and how much of that is to be seen: when it stands about all, in a game nothing.
    kind: u8,
    much: f32,
    /// Its own clock; how long somebody has been there; seconds until the next sneeze.
    t: f32,
    there: f32,
    next: f32,
    /// The bubble: how large it is, and where and since when it has burst.
    r: f32,
    burst: Option<(Vec2, f32, f32)>,
    /// What makes it well stands at its feet: how much of it, on which side.
    thing: f32,
    side: f32,
    /// When it has eaten in the last two hours, and how many meals there had been by then.
    meals: Vec<f64>,
    ate: u32,
    web: Option<back::Web>,
    looked: bool,
}

impl Look {
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.thing > 0.02 {
            match self.kind {
                NOSE => spoon::draw(rig, &spoon::lies(self.side, self.thing), 1.0, cam),
                CURL => toys::can(rig, &water::stands(self.side, self.thing), cam),
                _ => {}
            }
        }
        if let Some(w) = &self.web {
            w.draw(rig, cam);
        }
    }
    /// Flat things before it.
    pub fn air(&self, c: &mut Canvas, rig: &Rig, pose: &Pose, soft: &Soft, cam: &Cam) {
        let u = cam.unit;
        if self.r > 0.01 {
            let r = self.r * pose.size;
            let nose = cam.at(nose(pose, soft));
            super::sleep::draw::bubble(c, nose + vec2(0.55, -0.80) * r * u, r * u, 1.0);
            if r > 0.15 {
                glint(c, nose + vec2(0.60, -0.72) * r * u, r * u, smooth(0.15, 0.19, r));
            }
        }
        if let Some((at, r, t)) = self.burst {
            toys::burst(c, vec2(cam.x + at.x * u, cam.y - at.y * u), r * u, u, t);
        }
        if let Some(w) = &self.web {
            w.air(c, rig, pose, soft, cam);
        }
    }
    /// What stands at its feet is there.
    pub(crate) fn over(&self, at: Vec2) -> bool {
        self.thing > 0.6 && matches!(self.kind, NOSE | CURL) && at.distance(vec2(self.side * 1.02, 0.12)) < 0.40
    }
    pub(crate) fn lively(&self) -> bool {
        self.burst.is_some() || self.r > 0.01 || self.much > 0.0 && self.much < 1.0 || self.thing > 0.0 && self.thing < 1.0 || self.web.is_some()
    }
}

/// Where a bubble hangs at its beak.
fn nose(pose: &Pose, soft: &Soft) -> Vec3 {
    Rig::drawn(pose, soft, vec3(0.05, look::JAW.y + 0.16, look::JAW.z + 0.14))
}
/// The pointer of whoever sits there, small and round in the bubble.
fn glint(c: &mut Canvas, mid: Vec2, r: f32, a: f32) {
    let s = 0.34 * r;
    let line = |c: &mut Canvas, rgb: u32, w: f32| {
        for (p, q) in [(vec2(-0.5, -0.9), vec2(-0.5, 0.7)), (vec2(-0.5, -0.9), vec2(0.6, 0.15)), (vec2(-0.5, 0.7), vec2(-0.12, 0.32)), (vec2(-0.12, 0.32), vec2(0.6, 0.15)), (vec2(-0.1, 0.2), vec2(0.22, 0.85))] {
            c.shape(mid, r, ink(rgb, a), |d| capsule(d, p * s, q * s, w * s));
        }
    };
    line(c, 0x4A5A80, 0.24);
    line(c, 0xFFFFFF, 0.13);
}

/// Nothing keeps it from showing what it has.
fn free(p: &Pet) -> bool {
    let does = p.doing();
    let fits = year::fits(does) || matches!(does, "care" | "ails" | "walk" | "stroll");
    fits && p.skew == 0.0 && !p.hidden && !p.asleep() && p.gone().is_none() && p.brooding().is_none() && !p.holds()
}

/// In every step. When something begins or ends (`Grow::ail`, `Grow::ail_day`) is decided here; diary and photograph follow by themselves.
pub(crate) fn tend(p: &mut Pet, dt: f32) {
    if !READY || p.skew != 0.0 {
        return;
    }
    let (now, meals, here) = (p.now.unix, p.memory.meals, p.world.quiet < 5.0);
    let l = &mut p.looks.care;
    l.there = if p.world.quiet > 600.0 { 0.0 } else if here { l.there + dt } else { l.there };
    if meals > l.ate && l.ate > 0 {
        l.meals.push(now);
    }
    l.ate = meals.max(1);
    l.meals.retain(|t| (0.0..7200.0).contains(&(now - t)));
    if let Some((_, until)) = p.memory.grow.ail {
        // (A clock that was set back does not keep it that way.)
        if now >= until || p.asleep() {
            p.memory.grow.ail = None;
            p.ask(Ask::Save);
        } else if until > now + LASTS {
            p.memory.grow.ail = p.memory.grow.ail.map(|a| (a.0, now + LASTS));
        }
    }
    back::tend(p, dt);
}

/// What it gets today, if today is such a day: that is the same however often it is asked.
fn rolls(p: &Pet) -> Option<u8> {
    let (g, now) = (&p.memory.grow, p.now);
    let day = today(now);
    if g.ail.is_some() || p.memory.born <= 0.0 || now.unix - p.memory.born < NEW || g.ail_day > 0 && day < g.ail_day.saturating_add(APART) {
        return None;
    }
    let mut h = (g.id ^ (day as u64) << 20).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h = (h ^ h >> 31).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    if h % 10 >= 2 {
        return None;
    }
    Some(if p.looks.care.meals.len() >= 5 { BELLY } else { 1 + (h >> 20) as u8 % 3 })
}

/// How that shows, added to the pose at the very end.
pub(crate) fn wear(p: &mut Pet, pose: &mut Pose, dt: f32) {
    let mut l = std::mem::take(&mut p.looks.care);
    let (ail, free, does) = (p.memory.grow.ail.map_or(0, |a| a.0), READY && free(p), p.doing());
    if ail == 0 && l.kind == 0 && l.web.is_none() && l.burst.is_none() {
        p.looks.care = l;
        return;
    }
    l.t += dt;
    if ail > 0 && ail != l.kind {
        (l.kind, l.much, l.next, l.side) = (ail, 0.0, p.rng.range(25.0, 45.0), side(p));
    }
    let on = ail > 0 && free;
    glide(&mut l.much, on as u8 as f32, if does == "care" && ail == 0 { 0.03 } else { 0.09 }, dt);
    if (l.much - on as u8 as f32).abs() < 0.004 {
        l.much = on as u8 as f32;
    }
    let there = on && !matches!(does, "care" | "walk" | "stroll" | "held");
    if does == "care" {
        l.thing = 0.0;
    }
    glide(&mut l.thing, there as u8 as f32, 0.09, dt);
    if (l.thing - there as u8 as f32).abs() < 0.004 {
        l.thing = there as u8 as f32;
    }
    if l.thing == 0.0 && l.much == 0.0 {
        l.side = side(p);
    }
    let m = l.much;
    // Its nose.
    let was = l.r;
    let mut r = 0.0;
    if l.kind == NOSE {
        pose.flush = pose.flush.max(0.15 * m);
        pose.face.blush = lerp(pose.face.blush, pose.face.blush.max(1.45), m);
        r = m * (0.085 + 0.025 * osc(l.t, 0.27));
        if does == "ails" {
            r = m * Fit::bubble(p.act_t).unwrap_or(0.0);
        } else if l.next > 24.0 && on {
            r *= smooth(45.0, 43.0, l.next);
        }
    }
    l.r = r;
    if was > 0.05 && r < 0.3 * was && l.burst.is_none() {
        let at = nose(&p.pose, &p.soft);
        l.burst = Some((vec2(at.x + 0.55 * was, at.y + 0.80 * was), was, 0.0));
        p.cues.push(Cue::new(Sound::Pop, 1.5 - was, 0.5));
    }
    l.burst = l.burst.map(|(a, b, t)| (a, b, t + dt)).filter(|b| b.2 < 0.45);
    // Its curl: over one of its eyes; on its way the wing holds it up.
    if l.kind == CURL {
        pose.tuft = pose.tuft.lerp(HANGS + vec2(0.0, 0.04 * osc(l.t, 0.4)), m);
        pose.swell.tuft = pose.swell.tuft.max(1.35 * m);
        if matches!(does, "walk" | "stroll") {
            // (That one which we see.)
            let w = &mut pose.wing[(pose.yaw > 0.0) as usize];
            w.raise = lerp(w.raise, 1.90 + 0.05 * osc(l.t, 2.0), m);
            w.swing = lerp(w.swing, 0.5, m);
            pose.head.z -= 0.10 * m;
        }
    }
    // Its belly.
    if l.kind == BELLY {
        pose.belly = pose.belly.max(0.45 * m);
        let u = l.t.rem_euclid(RUMBLES) - 3.0;
        if does != "care" && does != "ails" && on && (0.0..RUMBLE).contains(&u) {
            rumbles(pose, u, m);
            if u < dt {
                p.cues.push(Cue::new(Sound::DuangBelly, 0.55, 0.22));
                p.soft.kick(Node::Belly, vec3(0.0, -0.8, 0.8));
            }
        }
    }
    if ail == 0 && l.much == 0.0 && l.thing == 0.0 {
        l.kind = 0;
    }
    l.next -= if does == "idle" { dt } else { 0.0 };
    back::wear(p, &mut l, pose, free, dt);
    p.looks.care = l;
}
/// So its curl hangs.
const HANGS: Vec2 = vec2(1.0, 1.2);

/// A lump rolls through it, and it looks what that is.
fn rumbles(pose: &mut Pose, u: f32, m: f32) {
    pose.gulp = 0.12 + 0.80 * u / RUMBLE;
    let k = m * hold(u, RUMBLE, 0.25, 0.3);
    pose.head.x -= 0.34 * k;
    pose.face.look = [lerp(pose.face.look[0], 0.0, k), lerp(pose.face.look[1], -1.0, k)];
    pose.squash += 0.02 * osc(u, 5.0) * k;
    pose.lean.z += 0.03 * osc(u, 2.5) * k;
    pose.curious *= 1.0 - k;
}

/// Where there is room for what makes it well.
fn side(p: &Pet) -> f32 {
    let a = p.area();
    match &p.year {
        Some(y) => -y.side(),
        None if p.spot.x > a.x + 0.72 * a.w => -1.0,
        None => 1.0,
    }
}

/// People press what stands at its feet.
pub(crate) fn press(p: &mut Pet, at: Vec2) -> bool {
    let ours = READY && p.looks.care.over(at) && p.memory.grow.ail.is_some();
    if ours {
        p.wish(Wish::Grow(id::CURE));
    }
    ours
}

/// It has nothing else to do, and somebody is there (`grow::due`).
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    if !READY {
        return None;
    }
    if let Some((kind, _)) = p.memory.grow.ail {
        let l = &mut p.looks.care;
        if kind == NOSE && l.kind == NOSE && l.next <= 0.0 {
            l.next = p.rng.range(25.0, 45.0);
            return Some(Box::new(Fit { kind, first: false, side: 0.0 }));
        }
        return None;
    }
    if p.looks.care.there < SETTLES || p.looks.care.web.is_some() {
        return None;
    }
    let kind = rolls(p)?;
    let (day, until) = (today(p.now), p.now.unix + LASTS);
    let g = &mut p.memory.grow;
    (g.ail, g.ail_day) = (Some((kind, until)), day);
    Some(Box::new(Fit { kind, first: true, side: 0.0 }))
}
/// People want it to take something for that.
pub(crate) fn cures(p: &mut Pet) -> Option<Box<dyn Act>> {
    let kind = p.memory.grow.ail?.0;
    let l = &p.looks.care;
    cure(kind, if l.side == 0.0 { side(p) } else { l.side }, "")
}
fn cure(kind: u8, side: f32, end: &str) -> Option<Box<dyn Act>> {
    Some(match kind {
        NOSE => Box::new(spoon::Spoon::new(side, end)),
        CURL => Box::new(water::Water::new(side, end)),
        BELLY => Box::new(water::Rub::new(end)),
        _ => return None,
    })
}
/// For the studio: "come1", "come2", "come3" how it begins, "1", "2", "3" what is done about it ("1,sneeze": how that ends), "back" the web.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    if with == "back" {
        return Some(Box::new(back::Returns));
    }
    if let Some(n) = with.strip_prefix("come") {
        return Some(Box::new(Fit { kind: n.parse().ok()?, first: true, side: 0.0 }));
    }
    let (n, end) = with.split_once(',').unwrap_or((with, ""));
    cure(n.parse().ok()?, 1.0, end)
}

/// It is well again.
fn well(c: &mut Ctx) {
    if c.memory.grow.ail.take().is_some() {
        c.mood.care(Care::Play(6.0), c.now);
        // (That was no game: it does not make it tired of them.)
        c.mood.games.pop();
        c.asks.push(Ask::Save);
    }
}

/// A sneeze that blows it back (`hard` duck units, away from `side`), from where it comes trotting home. It bursts out `BURSTS` after its
/// beginning.
fn sneezes(p: &mut Pose, u: f32, side: f32, hard: f32) {
    if u <= 0.0 {
        return;
    }
    gesture::pose("sneeze", p, u, side);
    p.yaw += 0.55 * side * k!(u; 0.2 0, 0.7 1, 1.5 1, 2.1 0);
    p.at.x -= side * hard * k!(u; 0.87 0, 1.02 1, 1.5 1, 2.3 0);
    p.at.y += hard * 0.5 * k!(u; 0.87 0, 0.96 1, 1.04 0);
    p.lean.z += side * hard * 0.5 * k!(u; 0.86 0, 0.95 1, 1.3 0);
    let steps = hold(u - 1.5, 0.8, 0.1, 0.15);
    p.foot[0].at.y += 0.07 * steps * osc(u, 3.5).max(0.0);
    p.foot[1].at.y += 0.07 * steps * (-osc(u, 3.5)).max(0.0);
    p.lean.z += 0.05 * steps * osc(u, 3.5);
}
const BURSTS: f32 = 0.88;
/// What is heard and seen of it; it was at `was`, and is at `u`.
fn bursts(c: &mut Ctx, was: f32, u: f32, side: f32, pitch: f32) {
    c.score(was, u, &[(BURSTS - 0.43, Sound::Sneeze, pitch, 0.95)]);
    if was < BURSTS && u >= BURSTS {
        for y in [0.95, 1.05, 1.0] {
            c.fx.blow(vec2(0.45 * side, y), vec2(3.2 * side, y - 1.0), 0.7, c.rng);
        }
        for _ in 0..4 {
            c.fx.pop(Bit::Drop, vec2(0.5 * side, 1.05), c.rng);
        }
        c.soft.kick(Node::Tuft, vec3(-1.5 * side, 1.5, 0.0));
        c.soft.kick(Node::Head, vec3(-1.0 * side, 0.0, 0.0));
    }
}

/// It comes over it; and later, now and then, one more sneeze.
struct Fit {
    kind: u8,
    first: bool,
    side: f32,
}
/// The bubble is as large as can be so long after its beginning, and then it sneezes.
const FULL: f32 = 2.5;
impl Fit {
    /// How large the bubble at its nose is.
    fn bubble(t: f32) -> Option<f32> {
        let r = 0.07 * smooth(0.2, 0.8, t) + 0.17 * smooth(0.7, FULL, t) + 0.008 * osc(t, 1.6) * smooth(0.6, 1.0, t);
        let after = 0.085 * smooth(FULL + 2.6, FULL + 3.4, t);
        Some(if t < FULL { r } else { after })
    }
}
impl Act for Fit {
    fn name(&self) -> &'static str {
        "ails"
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, ..Room::default() }
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
            // (The studio asks for it by its name.)
            if self.first && c.memory.grow.ail.is_none() {
                (c.memory.grow.ail, c.memory.grow.ail_day) = (Some((self.kind, c.now.unix + LASTS)), today(c.now));
            }
        }
        let (t, was, s) = (c.t, c.t - c.dt, self.side);
        let says = self.first && c.settings.talk;
        let line = |k: usize| SAYS[0].1[k];
        match self.kind {
            NOSE => {
                // It is miles away. Something grows at its nose; it squints at that.
                let u = t - FULL + 0.55;
                c.pose.curious = 0.0;
                let sees = smooth(1.0, 1.5, t) * smooth(FULL + 0.1, FULL - 0.1, t);
                mien::SPEECHLESS.on(c.pose, smooth(0.0, 0.5, t) * (1.0 - sees) * (t < FULL) as u8 as f32);
                mien::SQUINT.on(c.pose, sees);
                sneezes(c.pose, u, s, if self.first { 0.30 } else { 0.15 });
                bursts(c, was - FULL + 0.55, u, s, 1.0);
                let after = hold(t - FULL - 2.0, 1.6, 0.2, 0.3);
                mien::SPEECHLESS.on(c.pose, 0.8 * after);
                if says && c.at(FULL + 2.0) {
                    c.say(line(0));
                }
                if t > FULL + if self.first { 3.9 } else { 2.0 } { Flow::Done } else { Flow::Stay }
            }
            CURL => {
                // Down it comes. It blows it up, twice; down it comes.
                let blow = |at: f32| hold(t - at, 0.35, 0.08, 0.15);
                let b = blow(1.5).max(blow(2.6));
                let p = &mut *c.pose;
                p.curious = 0.0;
                mien::SQUINT.looking(0.45, 0.9).on(p, hold(t - 0.4, 3.0, 0.15, 0.3));
                p.beak = 0.30 * b;
                p.cheek = [0.8 * (hold(t - 1.15, 0.38, 0.2, 0.08) + hold(t - 2.25, 0.38, 0.2, 0.08)); 2];
                p.head.x += 0.16 * b;
                p.tuft -= vec2(0.4, 0.9) * b;
                mien::RESIGNED.on(p, hold(t - 3.3, 2.0, 0.2, 0.3));
                for at in [1.5, 2.6] {
                    if c.at(at) {
                        c.sound(Sound::Puff, 1.3, 0.6);
                        c.soft.kick(Node::Tuft, vec3(-1.0, 3.0, -1.0));
                        c.fx.blow(vec2(0.10, 1.25), vec2(0.3, 2.2), 0.5, c.rng);
                    }
                }
                if c.at(0.3) {
                    c.sound(Sound::Slide, 1.4, 0.4);
                }
                if says && c.at(3.4) {
                    c.say(line(1));
                }
                if t > 5.4 { Flow::Done } else { Flow::Stay }
            }
            _ => {
                let u = t - 0.5;
                c.pose.curious = 0.0;
                if (0.0..RUMBLE).contains(&u) {
                    rumbles(c.pose, u, 1.0);
                }
                let v = t - 2.8;
                if (0.0..RUMBLE).contains(&v) {
                    rumbles(c.pose, v, 1.0);
                }
                for at in [0.5, 2.8] {
                    if c.at(at) {
                        c.sound(Sound::DuangBelly, 0.5, 0.6);
                        c.soft.kick(Node::Belly, vec3(0.0, -1.5, 1.5));
                    }
                }
                mien::SPEECHLESS.on(c.pose, hold(t - 4.7, 1.6, 0.2, 0.3));
                if says && c.at(4.7) {
                    c.say(line(2));
                }
                if t > 6.6 { Flow::Done } else { Flow::Stay }
            }
        }
    }
}

/// The first three of "care.ail" belong to the troubles 1, 2, 3.
pub const SAYS: Says = &[
    ("care.ail", &["我没事，是鼻子有事。", "呆毛在睡觉，别叫它。", "肚子在开会，没叫我。", "蔫？我这叫放松。"]),
    ("care.no", &["药你先喝，我看着。", "不喝。……拿走干嘛？", "苦的归你，勺子归我。", "张嘴是打哈欠，不算。"]),
    ("care.back", &["几天？我才眨了一下眼。", "网是蜘蛛的，我借它住。", "灰是攒的，别弄丢了。", "没等你，我在练不动。"]),
];

/// What is seen at this place of the stage, but so much nearer to us than the duck stands.
fn near(at: Vec2, z: f32) -> Vec3 {
    let k = 1.0 - z / 11.0;
    vec3(at.x * k, at.y * k + 0.1 * z, z)
}
fn turned(at: Vec3, turn: Quat, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(0.001)), turn, at)
}

/// What the three acts have in common: the cross, how long nobody has done anything, and what is still there once they are cut short.
struct Common {
    stop: super::together::stop::Stop,
    /// Seconds without a hand; at 12 it does it alone.
    idle: f32,
    left: Option<f32>,
}
const ALONE: f32 = 12.0;
impl Common {
    fn new() -> Self {
        Common { stop: Default::default(), idle: 0.0, left: None }
    }
    /// True: they have pressed the cross.
    fn step(&mut self, c: &mut Ctx, side: f32) -> bool {
        let top = (c.spot.y - c.area.y) / c.unit - 0.20;
        self.stop.step(c, vec2(-1.12 * side, 1.80f32.min(top)), 1.1);
        self.idle += c.dt;
        c.touches.iter().any(|t| matches!(t, super::Touch::Down(p) if self.stop.hit(*p)))
    }
    fn pack(&mut self, dt: f32) -> bool {
        let t = self.left.unwrap_or(0.0) + dt;
        self.left = Some(t);
        self.stop.packs(dt);
        t < 0.33
    }
    fn size(&self) -> f32 {
        self.left.map_or(1.0, |t| 1.0 - smooth(0.0, 0.33, t))
    }
}
/// It will not. (The third of these lines is for afterwards, the fourth for its belly.)
fn refuses(c: &mut Ctx) {
    let k = c.bags.draw("care.no", 3, c.rng);
    c.say(SAYS[1].1[[0, 1, 3][k]]);
}
