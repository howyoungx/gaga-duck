//! What belongs to the gym and is not the gym: what it does with the thing instead of lifting it, how it stands there for a while
//! afterwards, what it says the next day, and what it does when it thinks that nobody looks.
use super::super::mark::{Mark, Near};
use super::super::tale;
use super::*;

/// Its own ways to let people wait. The stick is always behind it when they are over: from there it takes it.
#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// Those are ears.
    Ears,
    /// It has just fallen asleep, and must not be woken.
    Nap,
    /// What barbell?
    Behind,
}

pub struct Balks {
    way: Way,
    plate: Plate,
    begun: bool,
    bar: Bar,
    /// The ears: where they are, and how they lean.
    ears: Option<[(Vec3, f32); 2]>,
    /// The blanket: where, and how much of it is there.
    cover: Option<(Vec3, f32)>,
    reach: [Reach; 2],
    sways: f32,
    /// It edges away from their hand.
    shy: f32,
    /// What sleeps lies on this side of it (1: the right one), where there is room for it.
    side: f32,
    size: f32,
    gone: f32,
}

/// Behind its back, both ends to be seen; and where nothing is seen of it.
const BACK: Bar = Bar::new(Vec3::new(0.0, 0.62, -0.60), 0.0, 0.0, 0.0);
pub(super) const HIDDEN: Bar = Bar { size: 0.55, ..Bar::new(Vec3::new(-0.05, 0.62, -0.60), 0.55, 0.0, 0.0) };

impl Balks {
    pub fn new(way: Way) -> Self {
        Balks { way, plate: Plate::of(0), begun: false, bar: Bar { size: 0.0, ..BACK }, ears: None, cover: None, reach: Default::default(), sways: 0.0, shy: 0.0, side: 1.0, size: 1.0, gone: 0.0 }
    }

    fn ears(&mut self, c: &mut Ctx) {
        let t = c.t;
        let up = back_out(part(0.02, 0.30, t));
        // One slips. It sees that. Then there is no use in it any more.
        let slips = smooth(1.40, 1.62, t);
        let falls = part(1.98, 2.28, t);
        let p = &mut *c.pose;
        mien::SMUG.looking(-1.0, 0.2).on(p, hold(t, 1.85, 0.12, 0.08));
        p.head += Vec3::new(0.03, 0.0, 0.05 * osc(t, 0.8) * hold(t - 0.4, 1.0, 0.2, 0.2));
        p.squash += 0.05 * hold(t, 0.30, 0.08, 0.12) - 0.06 * smooth(1.85, 1.95, t);
        mien::STARTLED.looking(-1.0, 0.9).on(p, hold(t - 1.62, 0.36, 0.05, 0.10));
        mien::SPEECHLESS.on(p, smooth(1.98, 2.08, t));
        // It waggles them.
        let wag = 0.16 * osc(t, 3.0) * hold(t - 0.75, 0.55, 0.08, 0.15);
        self.ears = Some([1.0f32, -1.0].map(|m| {
            let slid = if m < 0.0 { slips } else { 0.0 };
            let at = Vec3::new(0.50 * m, lerp(1.05, 1.93, up) - 0.34 * slid - 1.5 * falls * falls, -0.06 - 0.5 * smooth(0.0, 0.3, falls));
            (at + Vec3::new(p.at.x - 0.12 * slid, p.at.y, 0.0), -0.34 * m + wag * m + 0.75 * slid)
        }));
        self.bar = Bar { size: 0.0, ..BACK };
        self.reach = [1.0f32, -1.0].map(|m| Reach {
            to: Vec3::new(0.70 * m, 1.24, 0.08), along: Vec3::new(0.1 * m, 0.95, 0.0), out: Vec3::new(0.5 * m, 0.2, 0.6), round: 0.0,
            grip: smooth(0.0, 0.2, t) * (1.0 - smooth(1.95, 2.1, t)),
        });
        self.size = 1.0 - smooth(2.20, 2.36, t);
        if c.at(0.30) {
            tell(c, "ears");
            c.sound(Sound::Ga, 1.1, 0.5);
        }
        if c.at(1.42) {
            c.sound(Sound::Slide, 1.5, 0.4);
        }
        if c.at(2.26) {
            c.sound(Sound::Thud, 1.0, 0.5);
        }
    }

    fn nap(&mut self, c: &mut Ctx) {
        let (t, s) = (c.t, self.side);
        // It lies there behind it, tucked up to its chin, and snores. And then it turns over in its sleep.
        let rolls = smooth(1.45, 1.78, t);
        let low = self.plate.low - 0.08;
        let there = Bar { size: smooth(0.0, 0.16, t), ..Bar::new(Vec3::new(s * lerp(0.24, -0.04, rolls), low, lerp(-0.42, -0.36, rolls)), 0.0, 0.0, 0.0) };
        self.bar = there.mix(&HIDDEN, smooth(2.30, 2.52, t));
        self.sways = s * FRAC_PI_2 * (1.0 - smooth(2.30, 2.45, t));
        let breath = 0.025 * osc(t, 0.8) * (1.0 - rolls);
        self.cover = Some((Vec3::new(s * lerp(0.88, 0.74, rolls), low + 0.09 + breath - 0.13 * rolls, -0.36), smooth(0.05, 0.2, t) * (1.0 - smooth(1.75, 2.0, t))));
        for (k, at) in [0.35, 1.0].into_iter().enumerate() {
            if c.at(at) {
                c.fx.pop(Bit::Zed, Vec2::new(1.25 * s, 0.55 + 0.05 * k as f32), c.rng);
            }
        }
        let p = &mut *c.pose;
        // Hush: its wing is at its beak.
        let hush = hold(t - 0.10, 1.45, 0.18, 0.15);
        mien::SMUG.looking(0.5 * s, 0.0).on(p, hush);
        p.face.purse = p.face.purse.max(0.8 * hush);
        p.squash -= 0.05 * hush;
        p.head += Vec3::new(-0.20, -0.34 * s, 0.10 * s) * hush;
        let wing = Reach { to: Vec3::new(-0.34 * s, 0.85, 0.86), along: Vec3::new(0.35 * s, 0.9, 0.1), out: Vec3::new(-0.4 * s, 0.1, 0.9), round: 0.0, grip: hush };
        self.reach = if s > 0.0 { [Reach::default(), wing] } else { [wing, Reach::default()] };
        // Something has run into its heels. It looks at that, then at us.
        let hit = t - 1.76;
        p.at.y += 0.09 * bump(part(0.0, 0.24, hit));
        p.hips.x -= 0.05 * s * hold(hit, 0.3, 0.04, 0.2);
        mien::STARTLED.looking(0.6 * s, -1.0).on(p, hold(hit, 0.46, 0.04, 0.08));
        p.head += Vec3::new(-0.16, 0.36 * s, 0.0) * hold(hit, 0.50, 0.08, 0.1);
        mien::SPEECHLESS.on(p, smooth(0.46, 0.56, hit));
        if c.at(0.30) {
            tell(c, "nap");
            c.sound(Sound::Whisper, 1.0, 0.4);
        }
        if c.at(1.76) {
            c.sound(Sound::Bonk, 1.2, 0.7);
            c.soft.kick(Node::Belly, Vec3::new(-0.8 * s, 0.6, 0.0));
        }
    }

    fn behind(&mut self, c: &mut Ctx) {
        let t = c.t;
        let p = &mut *c.pose;
        // Always between them and it.
        let hand = c.hand.pointer.map_or(0.0, |q| ((q.x - c.spot.x) / c.unit).clamp(-1.0, 1.0));
        glide(&mut self.shy, -0.16 * hand + 0.05 * osc(t, 0.7), 0.10, c.dt);
        let innocent = hold(t, 1.62, 0.18, 0.06);
        p.hips.x += self.shy * innocent;
        p.squash += 0.04 * innocent;
        mien::CURIOUS.looking(0.35, 1.0).on(p, innocent);
        p.face.purse = p.face.purse.max(0.9 * innocent);
        p.head += Vec3::new(0.20, 0.16, 0.08 * osc(t, 0.7)) * innocent;
        wings(p, 0.26, -0.80);
        // And then its tail wags, out of sheer innocence, and hits it.
        let hit = t - 1.62;
        p.tail.x += 0.9 * osc(t, 3.0) * hold(t - 0.9, 0.80, 0.2, 0.05);
        self.sways = 0.30 * (-3.0 * hit.max(0.0)).exp() * osc(hit.max(0.0), 3.0);
        mien::STARTLED.looking(0.0, 0.0).on(p, hold(hit, 0.40, 0.03, 0.06));
        mien::SPEECHLESS.on(p, smooth(0.40, 0.48, hit));
        self.bar = Bar { size: smooth(0.0, 0.14, t), ..BACK }.mix(&HIDDEN, smooth(2.12, 2.36, t));
        self.bar.at += Vec3::new(p.hips.x * 0.4, p.at.y, 0.0);
        self.bar.roll += 0.4 * self.sways;
        if c.at(0.30) {
            tell(c, "behind");
            c.sound(Sound::Ga, 1.0, 0.45);
        }
        if c.at(1.62) {
            c.sound(Sound::Tick, 0.8, 0.8);
        }
    }
}

/// Says one of the lines of the gym for that occasion.
fn tell(c: &mut Ctx, occasion: &str) {
    if let Some(k) = super::super::find("gym") {
        super::super::says(c, k, occasion, 0);
    }
}

impl Act for Balks {
    fn name(&self) -> &'static str {
        "gym.balks"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !std::mem::replace(&mut self.begun, true) {
            self.plate = Plate::of(super::super::find("gym").map_or(0, |k| c.memory.deeds[k].step));
            if c.free(1.0) < 1.5f32.min(c.free(-1.0)) {
                self.side = -1.0;
            }
        }
        match self.way {
            Way::Ears => self.ears(c),
            Way::Nap => self.nap(c),
            Way::Behind => self.behind(c),
        }
        if c.t > [2.40, 2.55, 2.40][self.way as usize] { Flow::Done } else { Flow::Stay }
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        // Whoever takes hold of the thing itself does not care what it is called.
        let ear = |e: &(Vec3, f32)| seen(e.0).distance(at) < 0.30;
        self.ears.iter().flatten().any(ear) || self.bar.size > 0.5 && [1.0, -1.0].iter().any(|s| seen(self.bar.spot(*s)).distance(at) < 0.32)
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.size = self.size.min(1.0 - smooth(0.0, 0.16, self.gone));
        self.gone < 0.16
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let mut b = self.bar;
        b.size *= self.size;
        b.draw(rig, cam);
        match &self.ears {
            Some(ears) => ears.iter().zip([1.0, -1.0]).for_each(|((at, lean), end)| self.plate.put(rig, cam, *at, self.size, *lean, end)),
            None => [1.0, -1.0].into_iter().for_each(|end| self.plate.draw(rig, cam, &b, end, 0, self.sways)),
        }
        if let Some((at, size)) = self.cover {
            bar::blanket(rig, cam, at, 1.2 * size * self.size);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.ears.is_none() {
            bar::shadow(c, body, cam, &Bar { size: self.bar.size * self.size, ..self.bar }, [0; 2]);
        }
    }
}

/// What is left on it: its wings stand off, as those of all who come from there. Press one down, and it springs up again. Only when both
/// have been pressed it lets go.
#[derive(Default)]
pub struct Pumped {
    /// How far fingers have pressed each of them down, and how they swing.
    down: [Wob; 2],
    held: Option<usize>,
    tamed: [bool; 2],
    /// Seconds since both are.
    off: f32,
}
/// So far they stand off.
const OFF: f32 = 0.34;

impl Mark for Pumped {
    fn step(&mut self, n: &mut Near) -> bool {
        let wing = |r: Region| match r {
            Region::WingL => Some(0),
            Region::WingR => Some(1),
            _ => None,
        };
        self.held = n.hold.and_then(|h| wing(h.region));
        if let Some(i) = n.let_go.and_then(wing) {
            self.tamed[i] = true;
            // Up again, with a swing.
            self.down[i].v -= 6.0;
        }
        let done = self.tamed == [true; 2] && self.held.is_none();
        self.off += if done { n.dt } else { 0.0 };
        for (i, d) in self.down.iter_mut().enumerate() {
            let goal = if self.held == Some(i) { 1.0 } else { smooth(0.8, 1.5, self.off) };
            let (hz, damp) = if self.held == Some(i) { (6.0, 0.9) } else { (3.2, 0.24) };
            wobbles(d, goal, hz, damp, n.dt);
        }
        self.off < 1.7
    }
    fn wear(&self, p: &mut Pose, on: f32) {
        for (w, d) in p.wing.iter_mut().zip(&self.down) {
            w.raise += OFF * on * (1.0 - d.x);
        }
    }
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        // It did not eat anything. That is not a crumb.
        thread_local!(static CRUMB: crate::mesh::Mesh = crate::mesh::Mesh::carve(
            &|p| p.length() - 0.020, Vec3::ZERO, Vec3::ONE, 3, 0.02, &|_, _| crate::raster::hex(0xFFD84D)));
        CRUMB.with(|m| {
            for (at, size) in [(Vec3::new(0.15, -0.035, -0.10), 1.0), (Vec3::new(0.185, -0.005, -0.13), 0.7)] {
                let place = rig.hook(Hook::Beak) * glam::Affine3A::from_scale_rotation_translation(Vec3::splat((size * on).max(1e-3)), glam::Quat::IDENTITY, at);
                rig.add(m, &place, crate::rig::Paint::SOFT, cam);
            }
        });
    }
    fn firm(&self) -> f32 {
        1.0
    }
    fn pace(&self) -> f32 {
        if self.down.iter().any(|d| d.v.abs() > 0.05) { crate::pace::USUAL } else { 0.0 }
    }
}

/// The next day: it wants to say hello, and its wing does not come along. The other one is to help, and then there are two.
#[derive(Default)]
pub struct Sore;

impl Act for Sore {
    fn name(&self) -> &'static str {
        "gym.sore"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        if c.at(0.80) {
            tale::tell(c, "gym");
        }
        let p = &mut *c.pose;
        // Up it goes, and no further.
        let first = smooth(0.08, 0.40, t);
        let other = smooth(1.15, 1.50, t);
        let shakes = |from: f32| 0.05 * osc(t, 9.0) * hold(t - from, 0.62, 0.06, 0.1);
        p.wing[0].raise += 0.62 * first + shakes(0.42);
        p.wing[1].raise += 0.62 * other + shakes(1.52);
        p.wing[1].swing += 0.8 * bump(part(1.05, 1.5, t));
        mien::HAPPY.on(p, hold(t, 0.50, 0.12, 0.08));
        mien::TICKLED.on(p, hold(t - 0.42, 0.62, 0.08, 0.1));
        mien::CURIOUS.looking(0.9, 0.1).on(p, hold(t - 1.02, 0.50, 0.08, 0.08));
        p.head.y += 0.30 * hold(t - 1.02, 0.55, 0.12, 0.12) - 0.32 * hold(t - 1.62, 0.45, 0.10, 0.12);
        mien::TICKLED.on(p, hold(t - 1.50, 0.25, 0.06, 0.06));
        mien::SURPRISED.looking(-0.9, 0.1).on(p, hold(t - 1.68, 0.42, 0.06, 0.08));
        // There it stands like a coat hanger.
        mien::SPEECHLESS.on(p, smooth(2.06, 2.16, t));
        p.squash += 0.04 * first - 0.03 * smooth(2.06, 2.2, t);
        p.curious = 0.0;
        if c.at(0.42) {
            c.sound(Sound::Squeak, 0.8, 0.3);
        }
        if c.at(1.52) {
            c.sound(Sound::Squeak, 0.7, 0.3);
        }
        if t > 3.0 { Flow::Done } else { Flow::Stay }
    }
}

/// When nobody looks it does it properly. Somebody does: then it was nothing.
#[derive(Default)]
pub struct Secret {
    /// One pea, with all its strength; or the stick.
    pea: bool,
    begun: bool,
    t: f32,
    plate: Option<Plate>,
    bar: Option<Bar>,
    at: Option<Vec3>,
    reach: [Reach; 2],
    /// Seconds since it has been seen; and whether it loses its head this time.
    seen: Option<f32>,
    panics: bool,
    was: Option<Vec2>,
    gone: f32,
}
/// It goes on for so long, and so long it has nothing to hide.
const LONG: f32 = 11.5;
const CAUGHT: f32 = 3.4;
/// So near somebody has come (pixels at 100%).
const COMES: f32 = 160.0;

impl Secret {
    /// Somebody has come near it with the pointer. (One that has been lying there all the while does not look.)
    fn found(&mut self, c: &Ctx) -> bool {
        let at = c.hand.pointer;
        let moved = match (at, self.was) {
            (Some(a), Some(b)) => a.distance(b) > 1.5,
            (Some(_), None) => self.t > 0.1,
            _ => false,
        };
        self.was = at;
        let near = |p: Vec2| {
            let d = (p - c.spot + Vec2::new(0.0, 0.95 * c.unit)).abs() - Vec2::new(0.70, 0.95) * c.unit;
            d.max(Vec2::ZERO).length() < COMES * c.area.scale
        };
        moved && at.is_some_and(near)
    }
}

impl Act for Secret {
    fn name(&self) -> &'static str {
        "gym.alone"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if !std::mem::replace(&mut self.begun, true) {
            // (Close to the edge of the screen there is no room for the stick.)
            self.pea = c.bags.draw("gym.alone", 2, c.rng) == 0 || c.free(1.0).min(c.free(-1.0)) < 1.25;
            self.panics = c.bags.draw("gym.panics", 3, c.rng) == 0;
            self.plate = Some(Plate::of(super::super::find("gym").map_or(0, |k| c.memory.deeds[k].step)));
        }
        self.t += c.dt;
        if self.found(c) && self.seen.is_none() {
            self.seen = Some(0.0);
        }
        let t = self.t;
        let p = &mut *c.pose;
        // Three times down and up. That is hard work, whatever it weighs.
        const FIRST: f32 = 1.0;
        const EACH: f32 = 3.0;
        let k = ((t - FIRST) / EACH).clamp(0.0, 2.999);
        let u = (k - k.floor()) * EACH;
        let l = Heft::Heavy.lift(u);
        let lowers = part(2.45, 2.80, u);
        let up = if t < FIRST { 0.0 } else { l.up * (1.0 - lowers * lowers) };
        // First its wings go behind its back, and it looks over there; then out it comes, round its side. And in the end the same way back.
        let back = hold(t, 0.62, 0.14, 0.20) + hold(t - LONG + 1.10, 1.10, 0.35, 0.15);
        let round_it = smooth(0.22, 0.86, t) * (1.0 - smooth(LONG - 1.25, LONG - 0.55, t));
        let on = smooth(0.55, 0.95, t) * (1.0 - smooth(LONG - 1.30, LONG - 0.95, t));
        wings(p, 0.30 * back, -0.95 * back);
        p.head += Vec3::new(0.02, 0.45, -0.05) * back;
        p.hips.x -= 0.05 * back;
        p.squash *= lerp(1.0, l.squash, on);
        let works = if t < FIRST { 0.0 } else { hold(u - 0.30, 1.85, 0.2, 0.2) } * on;
        mien::KEEN.looking(0.9, -0.3).on(p, back);
        mien::KEEN.looking(0.0, if self.pea { -0.5 } else { 0.1 }).on(p, on);
        mien::TICKLED.on(p, works);
        p.flush = 0.45 * works;
        p.cheek = p.cheek.map(|q| q.max(0.7 * works));
        p.hips.x += 0.5 * l.shake * on;
        mien::SMUG.looking(-0.4, 0.2).on(p, hold(u - 2.1, 0.7, 0.1, 0.1) * on * (t > FIRST) as u8 as f32);
        p.curious = 0.0;
        let size = smooth(0.0, 0.10, t) * (1.0 - smooth(LONG - 0.28, LONG - 0.1, t));
        if self.pea {
            let at = Vec3::new(l.shake, lerp(0.50, 0.88, up), 0.82);
            // (One wing brings it, the other one comes to help.)
            let side = HIDDEN.at.lerp(Vec3::new(0.98, 0.60, 0.15), smooth(0.0, 0.5, round_it));
            let at = side.lerp(at, smooth(0.45, 1.0, round_it)) + Vec3::Z * (0.30 * bump(part(0.45, 1.0, round_it)));
            self.at = Some(at);
            let brings = on.max(smooth(0.40, 0.60, round_it));
            self.reach = [(1.0f32, brings), (-1.0, on)].map(|(m, grip)| Reach {
                to: at + Vec3::new(0.11 * m, -0.03, -0.03), along: Vec3::new(-0.85 * m, 0.40, 0.2), out: Vec3::new(0.5 * m, 0.1, 0.8), round: 0.0, grip,
            });
        } else {
            let mut b = held(1.0 - up);
            b.at += Vec3::new(l.shake, p.at.y, 0.0);
            b.at.z += clears(c.skin.rig, c.soft, &worn(c.mood, p), &b);
            b = round(&HIDDEN, round_it, &b);
            b.size *= size;
            self.reach = grips(&b, p.at, 0.50);
            firmly(&mut self.reach, on);
            self.bar = Some(b);
        }
        if let Some(s) = &mut self.seen {
            *s += c.dt;
            let s = *s;
            // In no time it is behind its back. (Both ends stand out there; that does not cross its mind.)
            let hides = smooth(0.0, 0.15, s);
            let ends = smooth(CAUGHT - 0.35, CAUGHT - 0.05, s);
            let still = Pose { face: p.face, ..Pose::default() };
            *p = p.mix(&still, hides);
            p.curious = 0.0;
            wings(p, 0.26 * hides, -0.80 * hides);
            self.reach.iter_mut().for_each(|r| r.grip *= 1.0 - hides);
            if self.pea {
                // There is no pea. There never was one. (It has it in its cheek; and when it thinks that they have not noticed: gulp.)
                self.at = self.at.map(|a| a.lerp(Rig::place(p, Vec3::new(0.0, 1.02, 0.80)), hides)).filter(|_| hides < 1.0);
                p.beak = 0.7 * hold(s, 0.15, 0.05, 0.03);
                p.cheek[1] = 1.1 * smooth(0.12, 0.22, s) * (1.0 - smooth(2.25, 2.40, s));
                p.gulp = part(2.30, 3.05, s) * 1.05;
            } else {
                self.bar = self.bar.map(|b| round(&BACK, 1.0 - hides, &b)).map(|b| Bar { size: 1.0 - ends, ..b });
            }
            p.squash += 0.07 * hold(s, 0.30, 0.04, 0.2);
            if self.panics {
                mien::STARTLED.looking(0.0, 0.0).on(p, hides);
                p.flush = 0.9 * smooth(0.1, 0.9, s) * (1.0 - ends);
                p.hips.x += 0.012 * osc(s, 9.0) * hold(s, 2.6, 0.1, 0.4);
                for at in [0.25, 0.70, 1.20] {
                    if s >= at && s - c.dt < at {
                        c.fx.pop(Bit::Sweat, Vec2::new(if at == 0.70 { -0.60 } else { 0.60 }, 1.62), c.rng);
                    }
                }
            } else {
                // A duck may look at the sky, may it not.
                mien::CURIOUS.looking(0.5, 1.0).on(p, hides);
                p.face.purse = 0.9;
                p.head += Vec3::new(0.20, 0.20, 0.07 * osc(s, 0.8)) * hides * (1.0 - ends);
                let peeps = hold(s - 1.55, 0.55, 0.08, 0.08);
                mien::KEEN.looking(0.0, 0.0).on(p, peeps);
            }
            if s > CAUGHT {
                return Flow::Done;
            }
        }
        if t > LONG { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let left = 1.0 - smooth(0.0, 0.20, self.gone);
        if let Some(b) = &mut self.bar {
            b.size = b.size.min(left);
        }
        self.at = self.at.filter(|_| left > 0.0);
        left > 0.0
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if let (Some(b), Some(plate)) = (&self.bar, &self.plate) {
            b.draw(rig, cam);
            [1.0, -1.0].into_iter().for_each(|end| plate.draw(rig, cam, b, end, 0, 0.0));
        }
        if let Some(at) = self.at {
            bar::pea(rig, cam, at, smooth(0.0, 0.25, self.t) * (1.0 - smooth(LONG - 0.4, LONG - 0.1, self.t)) * (1.0 - smooth(0.0, 0.20, self.gone)), 0.0);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if let Some(b) = &self.bar {
            bar::shadow(c, body, cam, b, [0; 2]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{find, scene::Scene};
    use super::super::{held, round};
    use super::{BACK, HIDDEN};
    use crate::acts::by_name;
    use crate::look;
    use crate::rig::Region;
    use glam::Vec2;

    /// Taken out, and put back, the stick goes round the duck: nowhere is it inside of it where people would see that.
    #[test]
    fn it_goes_round_the_duck_and_not_through_it() {
        for behind in [HIDDEN, BACK] {
            for (k, s) in (0..=60).flat_map(|k| (-20..=20).map(move |s| (k as f32 / 60.0, s as f32 / 20.0))) {
                let at = round(&behind, k, &held(0.0)).spot(s);
                assert!(at.z < 0.15 || look::skin(at) > -0.03, "at {k} of the way {s} of it is {} deep in there, at {at}", -look::skin(at));
            }
        }
    }

    /// Afterwards its wings stand off for a while. Pressed down, one comes up again; once both have been, it gives in.
    #[test]
    fn its_wings_stand_off_until_both_have_been_pressed() {
        let mut s = Scene::new(by_name("idle", "").unwrap());
        let (gym, now) = (find("gym"), 1.8e9);
        s.p.memory.mark = gym.map(|k| (k, now + 600.0));
        s.go(1.0);
        let off = |s: &Scene, i: usize| s.p.pose().wing[i].raise;
        let raised = [off(&s, 0), off(&s, 1)];
        assert!(s.p.wears() == gym && raised.iter().all(|r| *r > 0.25), "{raised:?}");
        for (i, wing) in [Region::WingL, Region::WingR].into_iter().enumerate() {
            s.p.frame();
            let corner = s.p.corner();
            let on = (0..200).map(|k| Vec2::new(0.50 + 0.02 * (k % 20) as f32, 0.30 + 0.06 * (k / 20) as f32) * Vec2::new([1.0, -1.0][i], 1.0)).find(|at| {
                let q = s.at(*at) - corner;
                s.p.rig.pick(q.x, q.y).is_some_and(|hit| hit.0 == wing)
            }).expect("a wing that can be pressed");
            assert!(s.down(on));
            s.go(0.5);
            s.up(on);
            s.go(0.3);
            assert!(s.p.wears() == gym && (i == 1 || off(&s, i) > 0.2), "wing {i}: {}", off(&s, i));
        }
        s.go(2.5);
        assert!(s.p.wears().is_none() && off(&s, 0) < 0.1, "it does not give in");
    }
}
