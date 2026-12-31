//! Its corner: a wooden box beside it, with what it calls its own. Like the calendar (acts/year.rs) it is
//! no act: it belongs to the pet, and stands there as long as there is room for it.
use super::{later, owns, shop, Says, POND, SHOWN};
use crate::acts::deliver::{self, Fuss};
use crate::acts::{year, Room};
use crate::canvas::Canvas;
use crate::fx::{self, Bit};
use crate::memory::Memory;
use crate::pet::{Ask, Pet};
use crate::props::bar::{pea, seen};
use crate::props::nest::{self as prop, Stir, HIGH, JAR, PEA, SPOTS, STIRS, WIDE};
use crate::props::souvenir;
use crate::props::toys;
use crate::rig::{Cam, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::touch::Press;
use crate::util::{lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};

/// Sheet 54 is done: the shop and its corner are in the menu, and it speaks of its peas.
pub const READY: bool = true;

/// The box stands so far beside it (duck units), on a narrow screen closer, but no closer than that; a little behind its feet, and
/// turned to it.
const BESIDE: f32 = 1.35;
const CLOSE: f32 = 1.00;
const NEARER: f32 = -0.05;
const TURNED: f32 = 0.16;
const HALF: f32 = WIDE * 0.5;
/// It comes when the duck has stood there for so long; it pops up, and shrinks away, in so many seconds; and twice a minute at most.
const STANDS: f32 = 3.0;
const POPS: f32 = 0.35;
const GOES: f32 = 0.25;
const MINUTE: f32 = 60.0;
/// The jar's place among `SPOTS`; and what lies under the box, and needs none.
const JARS: usize = 3;
const BLANKET: u8 = 9;
/// Peas fly so far apart, and so long; the last one bounces off its head on the way.
const APART: f32 = 0.18;
const FLIES: f32 = 0.75;
const LAST: f32 = 1.05;
const HEAD: f32 = 0.42;
/// It says something about its things only now and then.
const SILENT: f32 = 30.0;
/// Its egg; and so far it comes nearer in a week, along the box and out of it, and how much it leans that way.
const EGG: u8 = 8;
const CREEPS: Vec2 = vec2(0.06, 0.022);
const TIPS: f32 = 0.26;

/// The box on the desktop (`Pet::nest`). While there is nothing to be seen of it, it only waits.
pub struct Nest {
    /// 1: on the right of the picture; -1: on the left.
    side: f32,
    /// Where it was put up, from the spot of the duck; and where it stands now: it does not come along when that goes.
    put: f32,
    x: f32,
    /// How far it has popped up, 0 to 1; whether it is wanted; for how long the duck has been standing.
    up: f32,
    here: bool,
    still: f32,
    /// Seconds, and when it last came.
    t: f32,
    came: [f32; 2],
    /// What stands where, and since when somebody has poked that (the last one: the jar, the blanket). How crooked it stands.
    things: [Option<u8>; SHOWN],
    pokes: [f32; 5],
    leans: [f32; SHOWN],
    fixes: Option<usize>,
    lit: bool,
    /// The windmill: how far it has turned, and how fast it does.
    wind: [f32; 2],
    mouse: Option<Vec2>,
    /// Peas in the air: seconds since each set off, and how many more each stands for.
    flies: Vec<(f32, u32)>,
    peas: u32,
    flags: u8,
    cloth: bool,
    /// This is being brought, for so many seconds (acts/deliver.rs).
    brought: Option<(u8, f32)>,
    /// The duck has this one itself just now (0: a pea). How large its ball of fluff is.
    lent: Option<u8>,
    rings: u8,
    /// How many weeks its egg has been coming nearer; and how much it leans to the duck: while somebody looks it does not.
    weeks: u32,
    tips: f32,
    spoke: f32,
    pressed: bool,
}

impl Default for Nest {
    fn default() -> Self {
        Nest {
            side: 1.0, put: BESIDE, x: BESIDE, up: 0.0, here: false, still: 0.0, t: 0.0, came: [-MINUTE; 2], things: [None; SHOWN], pokes: [9.0; 5],
            leans: [0.03, -0.04, 0.05], fixes: None, lit: true, wind: [0.0; 2], mouse: None, flies: Vec::new(), peas: 0, flags: 0, cloth: false,
            brought: None, lent: None, rings: 1, weeks: 0, tips: 0.0, spoke: -SILENT, pressed: false,
        }
    }
}

impl Nest {
    /// How much picture it needs.
    pub fn room(&self) -> Room {
        if self.up <= 0.0 {
            return Room { left: 0.0, right: 0.0, up: 0.0, down: 0.0 };
        }
        let far = self.x.abs() + HALF + 0.28;
        let (right, left) = if self.x > 0.0 { (far, 0.0) } else { (0.0, far) };
        Room { left, right, up: if self.flies.is_empty() { 1.35 } else { 2.75 }, down: 0.45 }
    }
    fn place(&self) -> Affine3A {
        // It comes up too large for a moment.
        let k = if self.here { crate::util::back_out(self.up) } else { smooth(0.0, 1.0, self.up) };
        Affine3A::from_scale_rotation_translation(Vec3::splat(k.max(1e-3)), Quat::from_rotation_y(-TURNED * self.side), vec3(self.x, 0.0, NEARER))
    }
    /// Where a thing stands, on the stage.
    fn spot(&self, i: usize) -> Vec3 {
        self.place().transform_point3(self.seat(i))
    }
    /// The same in the axes of the box.
    fn seat(&self, i: usize) -> Vec3 {
        let mut at = SPOTS[i];
        if i < SHOWN && self.things[i] == Some(EGG) {
            let n = self.weeks as f32;
            at += vec3(-self.side * CREEPS.x * n, 0.0, CREEPS.y * n);
            at.x = at.x.clamp(-0.37, 0.37);
        }
        at
    }
    fn stands(&self) -> bool {
        self.here && self.up >= 1.0
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.up <= 0.0 {
            return;
        }
        let place = self.place();
        prop::draw(rig, &place, self.flags, cam);
        if self.cloth && !self.comes(BLANKET) {
            prop::blanket(rig, &place, self.pokes[4], cam);
        }
        prop::jar(rig, &toys::at(&place, SPOTS[JARS], Quat::IDENTITY, Vec3::ONE), self.peas.div_ceil(3) - u32::from(self.lent == Some(0) && self.peas > 0), self.pokes[JARS], cam);
        for (i, no) in self.things.iter().enumerate() {
            // (What is being brought is not there yet; and some of them it takes out.)
            let has = |no: u8| self.lent == Some(no) || self.fixes == Some(i) && deliver::has(no, self.pokes[i]);
            let Some(no) = no.filter(|no| !self.comes(*no) && !has(*no)) else { continue };
            // (The breadth of a finger to one side, and back: `deliver`.)
            let by = self.brought.filter(|b| b.0 == no).map_or(0.0, |b| self.side * deliver::shoves(b.1));
            prop::thing(rig, &toys::at(&place, self.seat(i) + Vec3::X * by, Quat::from_rotation_z(if no == EGG { self.side * self.tips } else { self.leans[i] }), Vec3::ONE), no, &self.stir(i), cam);
        }
        for (i, &(t, _)) in self.flies.iter().enumerate().filter(|(_, f)| f.0 > 0.0) {
            pea(rig, cam, self.flight(t, i + 1 == self.flies.len()), PEA * smooth(0.0, 0.12, t), 9.0 * t);
        }
    }
    /// That is still on its way here.
    fn comes(&self, no: u8) -> bool {
        self.brought.is_some_and(|b| b.0 == no && b.1 < deliver::LANDS)
    }
    fn stir(&self, i: usize) -> Stir {
        Stir { t: self.pokes[i], lit: self.lit, wind: self.wind[0], duck: -self.side, rings: self.rings }
    }
    /// Where a pea is that set off from behind the duck so many seconds ago.
    fn flight(&self, t: f32, last: bool) -> Vec3 {
        let jar = self.spot(JARS) + Vec3::Y * (JAR - 0.05);
        let arc = |a: Vec3, b: Vec3, k: f32, high: f32| a.lerp(b, k) + Vec3::Y * high * 4.0 * k * (1.0 - k);
        let from = vec3(0.45 * self.side, 0.9, -0.75);
        if !last {
            return arc(from, jar, part(0.0, FLIES, t), 1.05);
        }
        let head = vec3(0.12 * self.side, 1.80, 0.18);
        if t < HEAD { arc(from, head, t / HEAD, 0.50) } else { arc(head, jar, part(HEAD, LAST, t), 0.42) }
    }
    /// All that its shade depends on.
    pub fn under(&self) -> [f32; 3] {
        [self.x, self.up, self.steams().map_or(0.0, |s| s.1)]
    }
    /// The cocoa breathes out once: where it stands, and since when.
    fn steams(&self) -> Option<(usize, f32)> {
        let i = self.things.iter().position(|k| *k == Some(2))?;
        let t = self.pokes[i];
        (self.up >= 1.0 && self.brought.is_none() && t < STIRS).then_some((i, t))
    }
    pub fn shade(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let up = self.up.clamp(0.0, 1.0);
        fx::shade(c, body, cam.at(vec3(self.x, 0.0, NEARER + 0.06)), vec2(if self.cloth { 0.76 } else { 0.66 }, 0.17) * cam.unit * up, 0.34);
        if let Some((i, t)) = self.steams() {
            let at = self.spot(i) + vec3(-0.02, 0.26, 0.05);
            toys::steam(c, cam, at, if i == 0 { 0.42 } else { 0.30 }, t, crate::util::hold(t, 1.5, 0.15, 0.7), 0.0);
        }
    }
    /// Something moves in it.
    pub fn lively(&self) -> bool {
        (self.up > 0.0 && (self.up < 1.0 || !self.here)) || self.brought.is_some() || !self.flies.is_empty()
            || self.up > 0.0 && (self.tips - self.leaning()).abs() > 0.01
            || self.up > 0.0 && (self.wind[1] > 0.05 || self.pokes.iter().any(|t| *t < STIRS))
    }

    /// Which of its things is at this place of the stage: one of `SPOTS`, 4 is the blanket. None: only wood.
    fn at(&self, q: Vec2) -> Option<usize> {
        let near = |i: usize| {
            let p = seen(self.spot(i) + Vec3::Y * 0.17);
            ((q - p) / vec2(1.0, 1.35)).length()
        };
        let best = (0..4).filter(|&i| i == JARS || self.things[i].is_some()).min_by(|&a, &b| near(a).total_cmp(&near(b))).filter(|&i| near(i) < 0.21);
        best.or((self.cloth && q.y < 0.04).then_some(4))
    }
    /// Its things as the memory has them: whatever stays, stays where it is.
    fn sorts(&mut self, m: &Memory) {
        let set = || m.grow.set.iter().copied().filter(|k| *k != BLANKET && owns(m, *k));
        for s in &mut self.things {
            *s = s.filter(|k| set().any(|q| q == *k));
        }
        for k in set() {
            if !self.things.contains(&Some(k)) {
                if let Some(i) = self.things.iter().position(Option::is_none) {
                    self.things[i] = Some(k);
                    self.pokes[i] = 9.0;
                }
            }
        }
        self.cloth = m.grow.set.contains(&BLANKET) && owns(m, BLANKET);
        self.flags = (0..3).filter(|k| m.grow.has(13 + k)).fold(0, |o, k| o | 1 << k);
    }
}

/// Does what it is doing leave room for the box?
fn fits(act: &str) -> bool {
    year::fits(act) || matches!(act, "deliver" | "fuss" | "account" | "keeps")
}
/// So much room there is on both sides of it (duck units), and where the box would stand on this side.
fn free(p: &Pet) -> [f32; 2] {
    let a = p.area();
    [p.spot.x - a.x, a.x + a.w - p.spot.x].map(|w| w / p.unit())
}
fn puts_up(p: &Pet) -> Option<(f32, f32)> {
    let far = free(p).map(|w| (w - HALF - 0.04).min(BESIDE));
    let side = match &p.year {
        Some(y) => -y.side(),
        None if far[1] >= far[0] => 1.0,
        None => -1.0,
    };
    let far = far[(side > 0.0) as usize];
    (far >= CLOSE).then_some((side, far * side))
}
/// Two chicks bring that. It stands there at once for them, or there is no room for it. Where its middle is, and where the thing goes.
pub(crate) fn expects(p: &mut Pet, no: u8) -> Option<(f32, Vec3)> {
    let up = puts_up(p);
    let mut n = p.nest.take().unwrap_or_default();
    n.sorts(&p.memory);
    let there = if n.here { Some(()) } else { up.map(|u| ((n.side, n.put, n.x), n.here, n.still) = ((u.0, u.1, u.1), true, STANDS)) };
    let o = there.map(|()| {
        n.brought = Some((no, 0.0));
        let i = n.things.iter().position(|k| *k == Some(no));
        let up = std::mem::replace(&mut n.up, 1.0);
        let to = i.map_or(vec3(n.x, 0.0, 0.20), |i| n.spot(i));
        n.up = up;
        (n.x, to)
    });
    p.nest = Some(n);
    o
}

/// Does it get a place in its corner, or has it one there? Where that is on the stage; and on which side of the duck.
pub(crate) fn slot(p: &Pet, no: u8) -> Slot {
    let g = &p.memory.grow;
    if !READY || !g.out || g.own.is_empty() || puts_up(p).is_none() && !p.nest.as_ref().is_some_and(|n| n.here) {
        return Slot::Nowhere;
    }
    let Some(n) = p.nest.as_ref().filter(|n| n.stands() && n.brought.is_none() && n.flies.is_empty()) else { return Slot::Soon };
    if no == 0 {
        return Slot::At(n.side, n.spot(JARS));
    }
    let mut g = g.clone();
    if !g.set.contains(&no) {
        sets(&mut g, no);
    }
    let i = n.things.iter().position(|k| *k == Some(no)).or_else(|| n.things.iter().position(|k| k.is_none_or(|k| !g.set.contains(&k))));
    i.map_or(Slot::Nowhere, |i| Slot::At(n.side, n.spot(i)))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Slot {
    /// The box is not up, but it will be.
    Soon,
    /// They do not want to see it, or there is no room for it.
    Nowhere,
    At(f32, Vec3),
}

/// Puts it up, goes on with it, takes it away. `went`: so far the duck has gone in this step (duck units, to the right and down).
/// `Desk::fresh` are peas that have not been seen to drop into the jar.
pub(crate) fn tend(p: &mut Pet, dt: f32, went: Vec2) {
    let g = &p.memory.grow;
    let wanted = READY && g.out && !g.own.is_empty() && p.memory.born > 0.0 && p.memory.trip.is_none();
    if !wanted && p.nest.is_none() {
        p.desk.fresh = 0;
        return;
    }
    let mut n = p.nest.take().unwrap_or_default();
    n.step(p, dt, went, wanted);
    p.nest = Some(n);
}

impl Nest {
    fn step(&mut self, p: &mut Pet, dt: f32, went: Vec2, wanted: bool) {
        self.t += dt;
        self.x -= went.x;
        let doing = p.doing();
        let stands = fits(doing);
        self.still = if stands && went.length() < 0.01 { self.still + dt } else if stands { self.still } else { 0.0 };
        // Where it stands there may be no room for it any more: other screens, a bigger duck, a calendar.
        let room = free(p)[(self.side > 0.0) as usize] > self.put.abs() + HALF && p.year.as_ref().is_none_or(|y| y.side() != self.side);
        let stay = wanted && stands && room && (self.x - self.put).abs() < 0.3;
        if self.here && !stay {
            self.here = false;
        } else if !self.here && self.up <= 0.0 && wanted && self.still > STANDS && self.t - self.came[0] > MINUTE {
            if let Some((side, x)) = puts_up(p) {
                (self.side, self.put, self.x, self.here) = (side, x, x, true);
                self.came = [self.came[1], self.t];
                self.pokes = [9.0; 5];
                p.cues.push(Cue::new(Sound::Pop, 0.9, 0.4));
            }
        }
        self.up = if self.here { (self.up + dt / POPS).min(1.0) } else { (self.up - dt / GOES).max(0.0) };
        self.sorts(&p.memory);
        self.pokes.iter_mut().for_each(|t| *t += dt);
        self.brought = self.brought.map(|b| (b.0, b.1 + dt)).filter(|_| doing == "deliver");
        self.earns(p, dt);
        self.blows(p, dt);
        self.lent = p.desk.lent.take();
        self.rings = p.memory.grow.came[1].clamp(1, later::RINGS) as u8;
        self.weeks = later::weeks(p);
        let leans = self.leaning();
        // (Caught, it is upright at once. It takes its time to lean over again.)
        crate::util::glide(&mut self.tips, leans, if leans == 0.0 { 0.03 } else { 0.5 }, dt);
        if let Some(i) = p.desk.knocks.take().and_then(|no| if no == 0 { Some(JARS) } else { self.things.iter().position(|k| *k == Some(no)) }) {
            // (A pea makes less of a stir there than a finger.)
            self.pokes[i] = if i == JARS { 0.35 } else { 0.0 };
        }
        // It puts right what they have touched, and then that stands more crooked than before.
        if let Some(i) = self.fixes.filter(|i| doing == "fuss" && self.pokes[*i] > deliver::FIXES) {
            self.fixes = None;
            let l = &mut self.leans[i];
            *l = -l.signum() * if l.abs() > 0.17 { 0.03 } else { l.abs() + 0.08 };
            p.cues.push(Cue::new(Sound::Squeak, 1.5, 0.25));
        }
        let at = p.hand.pointer.map(|q| p.desk_cam().stage(q));
        let on = matches!(p.press, Press::Scene(_)) && self.stands() && at.is_some_and(|q| (q.x - self.x).abs() < HALF + 0.3 && q.y < 1.2);
        if on && !self.pressed {
            if let Some(i) = at.and_then(|q| self.at(q)) {
                self.poked(p, i);
            }
        }
        self.pressed = on;
    }

    /// What it has earned drops into the jar.
    fn earns(&mut self, p: &mut Pet, dt: f32) {
        if self.stands() && self.flies.is_empty() && p.desk.fresh > 0 && self.still > STANDS + 0.6 && p.doing() != "deliver" {
            let n = std::mem::take(&mut p.desk.fresh);
            let few = n.min(4);
            self.flies = (0..few).map(|i| (-APART * i as f32, n / few + (i < n % few) as u32)).collect();
        }
        let air: u32 = self.flies.iter().map(|f| f.1).sum();
        self.peas = p.memory.grow.peas().saturating_sub(p.desk.fresh + air);
        let few = self.flies.len();
        for (i, f) in self.flies.iter_mut().enumerate() {
            let last = i + 1 == few;
            let was = f.0;
            f.0 += dt;
            let passes = |at: f32| was < at && f.0 >= at;
            if passes(0.0) {
                p.cues.push(Cue::new(Sound::Pop, 1.5 + 0.1 * i as f32, 0.25));
            }
            if last && passes(HEAD) {
                p.cues.push(Cue::new(Sound::Bonk, 1.5, 0.4));
                p.soft.kick(Node::Tuft, vec3(2.0 * self.side, 2.5, 0.0));
                p.soft.bounce(-0.7);
            }
            if f.1 > 0 && passes(if last { LAST } else { FLIES }) {
                f.1 = 0;
                self.pokes[JARS] = 0.35;
                p.cues.push(Cue::new(Sound::Tick, 1.9 + 0.12 * i as f32, 0.6));
            }
        }
        if self.flies.iter().all(|f| f.1 == 0) || !self.here {
            self.flies.clear();
        }
        // (A pea that has landed is in the jar, not in the air.)
        for f in self.flies.iter_mut().filter(|f| f.1 == 0) {
            f.0 = -99.0;
        }
    }

    /// So far its egg would like to lean now.
    fn leaning(&self) -> f32 {
        let Some(i) = self.things.iter().position(|k| *k == Some(EGG)).filter(|_| self.weeks > 0) else { return 0.0 };
        let at = seen(self.spot(i) + Vec3::Y * 0.17);
        let near = self.mouse.is_some_and(|q| (q * vec2(1.0, -1.0) - at).length() < 0.55);
        if near { 0.0 } else { TIPS }
    }
    /// The mouse goes by, and turns the windmill.
    fn blows(&mut self, p: &Pet, dt: f32) {
        let q = p.hand.pointer.map(|q| (q - p.spot) / p.unit());
        if self.things.contains(&Some(10)) && self.up > 0.0 {
            if let (Some(a), Some(b)) = (self.mouse, q) {
                let way = (b - a).length();
                if way < 2.0 && (b - vec2(self.x, -HIGH)).length() < 2.0 {
                    self.wind[1] = (self.wind[1] + 5.0 * way).min(26.0);
                }
            }
            self.wind[0] = (self.wind[0] + self.wind[1] * dt).rem_euclid(std::f32::consts::TAU);
            self.wind[1] = lerp(self.wind[1], 0.0, 1.0 - (-1.4 * dt).exp()) - 0.25 * dt;
        }
        self.wind[1] = self.wind[1].max(0.0);
        self.mouse = q;
    }

    /// Somebody taps on one of them. It does what it can, and the duck comes to look after it.
    fn poked(&mut self, p: &mut Pet, i: usize) {
        self.pokes[i] = 0.0;
        let no = match i {
            JARS => 0,
            4 => BLANKET,
            _ => self.things[i].unwrap_or(0),
        };
        let (sound, pitch, gain) = match no {
            0 => (Sound::Shake, 1.7, 0.7),
            1 => (Sound::Pop, 0.8, 0.5),
            2 => (Sound::Puff, 1.0, 0.5),
            3 => (Sound::Crunch, 1.5, 0.35),
            4 => (Sound::Switch, 1.2, 0.8),
            5 => (Sound::Slide, 0.8, 0.5),
            6 | BLANKET => (Sound::Rustle, 1.3, 0.7),
            7 => (Sound::Plop, 1.0, 0.7),
            10 => (Sound::Flap, 1.4, 0.4),
            11 | 16 => (Sound::Board, 1.5, 0.4),
            17 => (Sound::SquishIn, 1.3, 0.5),
            23 => (Sound::DuangCheek, 1.2, 0.6),
            _ => (Sound::Tick, 0.9, 0.6),
        };
        p.cues.push(Cue::new(sound, pitch, gain));
        let at = seen(self.spot(i.min(JARS))) + Vec2::Y * 0.25;
        match no {
            3 => (0..3).for_each(|_| p.fx.pop(Bit::Crumb(0xDDEBF7), at, &mut p.rng)),
            4 => self.lit = !self.lit,
            7 => (0..2).for_each(|_| p.fx.pop(Bit::Drop, at, &mut p.rng)),
            10 => self.wind[1] = 26.0,
            _ => {}
        }
        if p.doing() != "idle" {
            return;
        }
        let says = p.settings.talk && p.words().is_none() && self.t - self.spoke > SILENT && (matches!(no, 0 | 16..=23) || p.rng.chance(0.34));
        if says {
            self.spoke = self.t;
        }
        self.fixes = (i < SHOWN).then_some(i);
        let to = if i == 4 { vec3(self.x, 0.05, 0.2) } else { self.spot(i) + Vec3::Y * 0.14 };
        p.play(Box::new(Fuss::new(no, self.side, to, self.lit, says)), 0.15);
    }
}

/// What it has, for the menu: number, name, and whether that stands there. (Certificates hang there by themselves.)
pub fn lines(m: &Memory) -> Vec<(u8, String, bool)> {
    let all = shop::ITEMS.iter().map(|i| i.no).chain(16..POND).chain((0..souvenir::NAMES.len() as u8).map(|k| POND + k));
    all.filter(|&k| owns(m, k)).filter_map(|k| Some((k, shop::name(k)?.to_string(), m.grow.set.contains(&k)))).collect()
}
/// They have chosen to see it, or not to.
pub(crate) fn shows(p: &mut Pet) {
    p.memory.grow.out = !p.memory.grow.out;
    p.ask(Ask::Save);
}
/// They have chosen one of its things: it is put there, or taken away.
pub(crate) fn puts(p: &mut Pet, no: u8) {
    if owns(&p.memory, no) && shop::name(no).is_some() {
        sets(&mut p.memory.grow, no);
        p.ask(Ask::Save);
    }
}

/// Three things have a place there; the blanket lies under the box, and takes none of them away.
pub(crate) fn sets(g: &mut super::Grow, no: u8) {
    let cloth = no != BLANKET && g.set.contains(&BLANKET);
    if no == BLANKET && !g.set.contains(&no) {
        g.set.insert(0, no);
        return;
    }
    g.set.retain(|k| !cloth || *k != BLANKET);
    g.puts(no);
    if cloth {
        g.set.insert(0, BLANKET);
    }
}

pub const SAYS: Says = &[
    ("nest.brings", &["放那儿。再左边一点点。", "我没要，是它自己来的。", "收下了。摆哪儿归我说。", "花豆子的是你，心疼的是我。"]),
    ("nest.poke", &["别碰，刚摆好的。歪的。", "那是我的。你也能看。", "小窝不大，够我挤你。", "摆得乱，是故意的。"]),
    ("nest.counts", &["我在数数，没在吃。", "少一颗？我闭着嘴呢。", "豆子多，脑子就够用。", "罐子响，是它自己馋。"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    fn run(p: &mut Pet, secs: f32) {
        let start = p.now;
        for i in 1..=(secs * 30.0) as i32 {
            p.tick(1.0 / 30.0, start.later(i as f64 / 30.0));
            if i % 5 == 0 {
                p.frame();
            }
        }
    }

    #[test]
    fn peas_drop_into_the_jar_and_what_is_bought_is_brought() {
        let noon = Now { unix: 1_781_524_800.0, hour: 12, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut p = Pet::new(3, noon);
        p.memory.born = noon.unix - 1e6;
        p.begin();
        p.settings.roam = false;
        p.memory.grow.owes = false;
        p.memory.grow.made = 200;
        p.desk.fresh = 9;
        run(&mut p, 9.0);
        let n = p.nest.as_ref().unwrap();
        assert!(n.stands(), "{} {} {}", p.doing(), n.still, n.up);
        assert!(n.flies.is_empty() && n.peas == p.memory.grow.peas() && p.desk.fresh == 0, "{:?} {} {} {}", n.flies, n.peas, p.desk.fresh, p.doing());
        for i in shop::ITEMS.iter().filter(|i| i.price > 0) {
            let act = shop::buys(&mut p, i.no).unwrap_or_else(|| panic!("{} is not brought", i.name));
            p.play(act, 0.2);
            run(&mut p, 7.6);
            assert_ne!(p.doing(), "deliver");
        }
        // Three things stand there, and the blanket lies under them.
        let g = &p.memory.grow;
        assert!(g.set.contains(&BLANKET) && g.set.len() == SHOWN + 1 && g.peas() == 30, "{:?} {}", g.set, g.peas());
        shows(&mut p);
        run(&mut p, 1.0);
        assert!(p.nest.as_ref().unwrap().up <= 0.0);
    }
}
