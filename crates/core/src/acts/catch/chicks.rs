//! The two chicks at the side of the stage: they look on, and what the duck misses is theirs.
use super::duck::pan;
use super::grown;
use super::rules::{Drop, What, FLOOR};
use super::stage::{Bits, Kind};
use super::treats::Treats;
use crate::acts::Ctx;
use crate::props::chick::{Chick, Eyes, BOW, PACE, PECK};
use crate::props::food::Food;
use crate::rig::{Cam, Rig};
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, hold, lerp, smooth};
use glam::{Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Something that lies on the ground, or bounces there still.
struct Fallen {
    id: u32,
    what: What,
    at: Vec3,
    v: Vec2,
    turn: f32,
    spin: f32,
    /// How much it lies on its side by now, 0 to 1; and which way it points there.
    lies: f32,
    yaw: f32,
    eaten: f32,
    /// 1; when all is over and nobody eats it, ever less.
    size: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Doing {
    /// Behind the duck; nobody sees it.
    Hides,
    /// At its place, looking on.
    Looks,
    /// After the snack with this number; at it; and with the last bite still in its beak.
    Runs(u32),
    Eats(u32),
    Chews,
    Bows,
    Cheers,
    /// Something fell on its head.
    Reels,
    /// It is all over: to the duck's side, and there it hops for joy.
    Joins,
    Dances,
}

struct Helper {
    who: usize,
    /// Which side of the stage is its: -1 left, 1 right.
    side: f32,
    /// What is seen of it, and what was when it began to do this.
    show: Chick,
    was: Chick,
    at: Vec3,
    v: f32,
    yaw: f32,
    step: f32,
    look: Vec2,
    /// Where it belongs (x).
    post: f32,
    doing: Doing,
    t: f32,
    /// How long it takes for one bite of what it eats now; seconds since something fell on its head.
    bite: f32,
    hit: f32,
}

/// What they need to know of the stage: where there is something to see; where the duck is, for they keep out of its way;
/// how far the ground goes to each side.
pub struct Around {
    pub see: Vec2,
    pub duck: f32,
    pub half: f32,
}

pub struct Yard {
    helpers: [Helper; 2],
    food: Vec<Fallen>,
    t: f32,
    /// How near things come down, and how near they lie in the end: they bounce towards us, clear of the duck's feet.
    z: f32,
    /// From a chick's feet to its beak when it pecks: ahead of it.
    reach: f32,
    /// The game is over: nobody looks for more to eat.
    over: bool,
    /// How far the sign is held up.
    sign: f32,
}

/// How big things to eat are drawn.
pub const SIZE: f32 = 1.35;
/// Chicks run so fast.
const RUN: f32 = 4.6;
/// One bite after the other: how many, and how long each takes; less when there is more to eat.
const BITES: f32 = 3.0;
const BITE: [f32; 2] = [0.32, 0.23];
/// With the last one in its beak it comes up, and is happy for so long.
const CHEW: f32 = 0.80;
/// Where they stand: a little behind the duck; and as wide as the duck is: nearer they do not come to it. So far to each side its
/// wings reach: there they are in front of them, or a wing would lie on their faces.
const BACK: f32 = -0.30;
const CLEAR: f32 = 1.02;
const WINGS: f32 = 1.75;
/// When it sits there in the end, they are beside it. Whoever comes from the other side runs so far behind its back, and whoever
/// is still between its feet so far in front of them.
const BESIDE: Vec3 = Vec3::new(1.16, 0.0, 0.23);
const BEHIND: f32 = -0.85;
const BEFORE: f32 = 1.30;
/// How far in front of the line where they fall things come to rest: so far that whoever eats there stands before its wings.
const OUT: f32 = 0.65;
/// How tall a chick is, and how near to its middle something falls on its head. It sees stars only once in a while.
const TALL: f32 = 0.82;
const HEAD: f32 = 0.33;
const STARS: f32 = 9.0;
/// Where they hide, behind the duck.
const HOME: f32 = -0.85;
/// Half as wide as a chick is, wings and all: so far from the end of the ground it stays.
const WIDE: f32 = 0.45;
/// Nearer to each other than this neither snacks lie nor chicks work.
const HEAP: f32 = 0.42;
const ROOM: f32 = 1.2;

/// Which side of the stage it is on, as in the rope game: the first left, the second right.
fn side(who: usize) -> f32 {
    [-1.0, 1.0][who]
}

/// Puts something to eat into the picture.
pub fn draw(rig: &mut Rig, cam: &Cam, treats: &Treats, what: What, at: Vec3, turn: Quat, size: f32, eaten: f32) {
    let place = Affine3A::from_scale_rotation_translation(Vec3::splat(SIZE * size), turn, at);
    match what {
        What::Food(k) => Food::new(k as usize).draw(rig, &place, eaten, cam),
        What::Pepper if eaten < 1.0 => treats.pepper(rig, &place, cam),
        What::Gum if eaten < 1.0 => treats.gum(rig, &place, cam),
        _ => {}
    }
}

pub fn crumb(what: What) -> u32 {
    match what {
        What::Food(k) => Food::new(k as usize).crumb(),
        What::Pepper => 0xF0503A,
        What::Gum => 0xFF9CC4,
    }
}

impl Helper {
    fn new(who: usize) -> Self {
        let show = Chick::new(who);
        Helper {
            who,
            side: side(who),
            show,
            was: show,
            at: Vec3::ZERO,
            v: 0.0,
            yaw: 0.0,
            step: 0.0,
            look: Vec2::ZERO,
            post: 0.0,
            doing: Doing::Hides,
            t: 0.0,
            bite: BITE[0],
            hit: STARS,
        }
    }
    fn does(&mut self, d: Doing) {
        (self.was, self.doing, self.t) = (self.show, d, 0.0);
    }
    fn peep(&self, c: &mut Ctx, gain: f32) {
        let pitch = [1.0, 1.12][self.who] * c.rng.range(0.96, 1.05);
        c.cues.push(Cue { pan: pan(self.at.x), delay: 0.07 * self.who as f32, ..Cue::new(Sound::Peep, pitch, gain) });
    }
    /// Ready for the next snack.
    fn free(&self) -> bool {
        match self.doing {
            Doing::Looks | Doing::Cheers | Doing::Chews => true,
            Doing::Bows => self.t > 0.6,
            _ => false,
        }
    }
    /// How it is seen; None: it is behind the duck, which is at `duck`. `hurry`: so far on its way there, 0 to 1, whatever it was
    /// doing.
    fn seen(&self, duck: f32, hurry: f32) -> Option<Chick> {
        let mut k = self.show;
        if hurry > 0.0 {
            let u = smooth(0.0, 1.0, hurry);
            k.at = Vec3::new(lerp(k.at.x, duck, u), k.at.y * (1.0 - u), lerp(k.at.z, HOME, smooth(0.0, 0.6, hurry)));
            k.yaw = lerp(k.yaw, 1.05 * (duck - self.show.at.x).signum(), smooth(0.0, 0.3, hurry));
            k = k.run(hurry * 0.3, 5.0);
        }
        (self.doing != Doing::Hides && hurry < 1.0 || (k.at.x - duck).abs() > 0.30).then_some(k)
    }
}

impl Yard {
    pub fn new(z: f32) -> Self {
        let down = Chick::new(0).peck(PECK).mouth();
        Yard { helpers: [Helper::new(0), Helper::new(1)], food: Vec::new(), t: 0.0, z, reach: down.z, over: false, sign: 0.0 }
    }
    /// They come out from behind the duck, which is at `duck`, and take their places so far from the middle.
    pub fn come(&mut self, x: f32, duck: f32) {
        self.food.clear();
        self.over = false;
        for h in &mut self.helpers {
            if h.doing == Doing::Hides {
                h.at = Vec3::new(duck, 0.0, HOME);
            }
            h.side = side(h.who);
            h.post = h.side * x;
            h.does(Doing::Looks);
        }
    }
    /// They run home, behind the duck; what still lies there vanishes.
    pub fn go(&mut self) {
        self.over = true;
        for h in &mut self.helpers {
            h.post = 0.0;
            h.does(Doing::Hides);
        }
    }
    /// To the duck, one on each side, to celebrate: as soon as what they are eating is down. Whoever is further left goes to its
    /// left: they have run about, and may have changed places.
    pub fn join(&mut self) {
        self.over = true;
        let [a, b] = &mut self.helpers;
        (a.side, b.side) = if a.at.x < b.at.x { (-1.0, 1.0) } else { (1.0, -1.0) };
    }
    /// Where 喳喳 has the sign with what to do in its wing.
    pub fn holder(&self) -> Vec3 {
        self.helpers[1].show.tip(0)
    }
    /// It holds it up, so far.
    pub fn holds(&mut self, much: f32) {
        self.sign = much;
    }
    pub fn cheer(&mut self, c: &mut Ctx) {
        for h in &mut self.helpers {
            if h.doing == Doing::Looks {
                h.does(Doing::Cheers);
                h.peep(c, 0.30);
            }
        }
    }
    /// Something has come down at the time `t`, that fast.
    pub fn fall(&mut self, c: &mut Ctx, d: &Drop, t: f32, speed: f32) {
        // Up it goes twice more, and then it lies still.
        let v = Vec2::new(c.rng.sign() * c.rng.range(0.25, 0.75), (speed * 0.85).min(2.4));
        self.take(d, t, v);
        c.cues.push(Cue { pan: pan(d.at.x), ..Cue::new(Sound::SquishOut, 1.25, 0.22) });
    }
    fn take(&mut self, d: &Drop, t: f32, v: Vec2) {
        let (id, what, at) = (d.id, d.what, d.at.extend(self.z));
        self.food.push(Fallen { id, what, at, v, turn: angle(d, t), spin: v.x * -7.0, lies: 0.0, yaw: v.x * 0.25, eaten: 0.0, size: 1.0 });
    }
    /// One that got past the duck comes down on a chick. True: it bounces off, and is ours from now on.
    pub fn struck(&mut self, c: &mut Ctx, d: &Drop, t: f32) -> bool {
        let z = self.z;
        let under = |h: &&mut Helper| {
            let top = h.at.y + TALL * h.show.squash;
            h.doing != Doing::Hides && h.hit > 0.3 && (h.at.x - d.at.x).abs() < HEAD && (h.at.z - z).abs() < HEAD + 0.15 && (top - 0.35..top + 0.10).contains(&d.at.y)
        };
        let Some(h) = self.helpers.iter_mut().find(under) else { return false };
        if h.hit > STARS {
            h.does(Doing::Reels);
        }
        h.hit = 0.0;
        let off = if (d.at.x - h.at.x).abs() > 0.05 { (d.at.x - h.at.x).signum() } else { c.rng.sign() };
        c.cues.push(Cue { pan: pan(d.at.x), ..Cue::new(Sound::Bonk, 1.45, 0.45) });
        self.take(d, t, Vec2::new(off * c.rng.range(1.0, 1.4), 2.3));
        true
    }

    pub fn step(&mut self, c: &mut Ctx, bits: &mut Bits, n: &Around) {
        self.t += c.dt;
        self.drop(c.dt, n.half - 0.2);
        if !self.over {
            self.share();
        }
        for i in 0..2 {
            self.act(c, bits, i, n);
        }
        for f in self.food.iter_mut().filter(|_| self.over) {
            if self.helpers.iter().all(|h| h.doing != Doing::Eats(f.id)) {
                f.size -= c.dt / 0.18;
            }
        }
        self.food.retain(|f| f.eaten < 1.0 && f.size > 0.0);
    }

    /// What has fallen bounces, and lies still.
    fn drop(&mut self, dt: f32, half: f32) {
        for f in &mut self.food {
            f.v.y -= 13.0 * dt;
            f.at += f.v.extend(0.0) * dt;
            f.turn += f.spin * dt;
            // It tips over in its last bounce.
            f.lies = (f.lies + if f.v.y.abs() < 0.9 && f.at.y < FLOOR + 0.1 { dt / 0.20 } else { 0.0 }).min(1.0);
            if f.at.y < FLOOR && f.v.y < 0.0 {
                f.at.y = FLOOR;
                f.v = if f.v.y < -0.9 { Vec2::new(f.v.x * 0.6, f.v.y * -0.45) } else { Vec2::ZERO };
                f.spin *= 0.5;
            }
            if f.v == Vec2::ZERO {
                glide(&mut f.spin, 0.0, 0.03, dt);
            }
            glide(&mut f.at.z, self.z + OUT, 0.18, dt);
            f.at.x = f.at.x.clamp(-half, half);
        }
        // Side by side, not in each other. (Not what is being eaten: that stays under the beak.)
        for i in 1..self.food.len() {
            for k in 0..i {
                let (a, b) = self.food.split_at_mut(i);
                let (a, b) = (&mut a[k], &mut b[0]);
                let d = b.at.x - a.at.x;
                if a.v == Vec2::ZERO && b.v == Vec2::ZERO && d.abs() < HEAP {
                    let off = if d < 0.0 { -1.0 } else { 1.0 } * (HEAP - d.abs()) * (1.0 - (-dt * 5.0).exp());
                    for (f, off) in [(a, -off), (b, off)] {
                        if f.eaten == 0.0 {
                            f.at.x += off;
                            f.yaw -= off;
                        }
                    }
                }
            }
        }
    }

    /// Whoever is free and near takes the next one. Two at one heap would stand in each other: whoever is there already
    /// sees to all of it.
    fn share(&mut self) {
        for f in &self.food {
            // (Where it will be when it is there.)
            let at = |h: &Helper| match h.doing {
                Doing::Runs(id) | Doing::Eats(id) => self.food.iter().find(|f| f.id == id).map_or(h.at.x, |f| f.at.x),
                _ => h.at.x,
            };
            if self.helpers.iter().any(|h| !h.free() && (at(h) - f.at.x).abs() < ROOM) {
                continue;
            }
            let far = |h: &Helper| (h.at.x - f.at.x).abs();
            if let Some(h) = self.helpers.iter_mut().filter(|h| h.free()).min_by(|a, b| far(a).total_cmp(&far(b))) {
                h.does(Doing::Runs(f.id));
            }
        }
    }

    /// What one of them does now.
    fn act(&mut self, c: &mut Ctx, bits: &mut Bits, i: usize, n: &Around) {
        let (dt, front, duck, more) = (c.dt, self.z + OUT, n.duck, self.food.len() > 1);
        let h = &mut self.helpers[i];
        let m = h.side;
        if self.over && !matches!(h.doing, Doing::Hides | Doing::Eats(_) | Doing::Joins | Doing::Dances) {
            h.does(Doing::Joins);
        }
        h.t += dt;
        h.hit += dt;
        let prey = match h.doing {
            Doing::Runs(id) | Doing::Eats(id) => self.food.iter_mut().find(|f| f.id == id),
            _ => None,
        };
        // As far to the side as it stands on the cloth, all of it. (Nearer to us everything is further out, in the picture.)
        let rim = |z: f32| (n.half - WIDE) / grown(0.5 * TALL, z);
        let mut goal = Vec3::new(h.post, 0.0, if h.doing == Doing::Hides { HOME } else { BACK });
        if h.doing == Doing::Hides {
            goal.x = duck;
        }
        // They step aside for a duck in full flight.
        if h.doing != Doing::Hides && (h.post - duck) * m < CLEAR {
            goal.x = duck + m * CLEAR;
        }
        let mut face = 0.0;
        match (h.doing, prey) {
            (Doing::Runs(_) | Doing::Eats(_), Some(f)) => {
                // It stands behind its snack, and we see its face.
                let from = if h.at.x > f.at.x { 1.0 } else { -1.0 };
                let by = |from: f32| f.at - Vec3::new(f32::sin(-0.75 * from), 0.0, f32::cos(-0.75 * from)) * self.reach;
                let from = if by(from).x * from > rim(by(from).z) { -from } else { from };
                (goal, face) = (by(from), -0.75 * from);
                let there = (h.at.x - goal.x).abs() < 0.08 && f.v == Vec2::ZERO;
                if let (Doing::Runs(id), true) = (h.doing, there) {
                    h.does(Doing::Eats(id));
                    h.bite = BITE[more as usize];
                } else if h.doing == Doing::Eats(f.id) {
                    // Every time its beak is down a bite is gone.
                    let bites = |t: f32| (t / h.bite + 1.0 - DOWN).floor();
                    if bites(h.t) > bites(h.t - dt) {
                        f.eaten += 1.0 / BITES + 0.003;
                        bits.throw(3, Kind::Crumb(crumb(f.what)), f.at.truncate(), Vec2::new(0.0, 1.2), 0.9, c.rng);
                        let pitch = c.rng.range(1.15, 1.4);
                        c.cues.push(Cue { pan: pan(f.at.x), ..Cue::new(Sound::Nibble, pitch, 0.20) });
                        if f.eaten >= 1.0 {
                            h.does(Doing::Chews);
                        }
                    }
                }
            }
            (Doing::Runs(_) | Doing::Eats(_), None) => h.does(Doing::Looks),
            (Doing::Chews, _) => {
                (goal, face) = (h.at, h.yaw * 0.6);
                if h.t > CHEW {
                    h.does(if more { Doing::Looks } else { Doing::Bows });
                }
            }
            (Doing::Bows, _) => {
                // To us, of course.
                goal = h.at;
                if h.t - dt < 0.18 && h.t >= 0.18 {
                    h.peep(c, 0.24);
                }
                if h.t > BOW {
                    h.does(Doing::Looks);
                }
            }
            (Doing::Cheers, _) => {
                if h.t > 0.95 {
                    h.does(Doing::Looks);
                }
            }
            (Doing::Reels, _) => {
                goal = h.at;
                if h.t > 1.15 {
                    h.does(Doing::Looks);
                }
            }
            (Doing::Joins, _) => {
                goal = Vec3::new(duck + m * BESIDE.x, 0.0, BESIDE.z);
                let x = (h.at.x - duck) * m;
                if x < CLEAR - 0.05 {
                    // First it gets clear of the duck, then it runs past it.
                    if x < -CLEAR || h.at.z < 0.0 {
                        goal.z = BEHIND;
                        if x < 0.0 && h.at.z > 0.7 * BEHIND {
                            goal.x = duck - m * (CLEAR + 0.5);
                        }
                    } else {
                        goal.z = BEFORE;
                        if h.at.z < 0.8 * BEFORE {
                            goal.x = h.at.x;
                        }
                    }
                } else if (h.at.x - goal.x).abs() < 0.10 && (h.at.z - goal.z).abs() < 0.25 {
                    h.does(Doing::Dances);
                    h.peep(c, 0.30);
                }
            }
            (Doing::Dances, _) => (goal, face) = (Vec3::new(duck + m * BESIDE.x, 0.0, BESIDE.z), -0.22 * m),
            (Doing::Hides | Doing::Looks, _) => {}
        }
        let quick = 9.0;
        if h.at.z < 0.8 * HOME && (h.at.x - duck).abs() < CLEAR - 0.05 {
            // Behind its back, until it has come out from there.
            goal.z = HOME;
        } else if !matches!(h.doing, Doing::Hides | Doing::Joins | Doing::Dances) {
            // They run round the duck, on our side: not through it.
            goal.z = lerp(goal.z, goal.z.max(front - 0.2), smooth(WINGS, WINGS - 0.3, (h.at.x - duck).abs()));
        }
        if matches!(h.doing, Doing::Looks | Doing::Cheers) {
            goal.x = goal.x.clamp(-rim(h.at.z), rim(h.at.z));
        }
        let want = ((goal.x - h.at.x) * quick).clamp(-RUN, RUN);
        h.v += (want - h.v) * (1.0 - (-dt * 1.8 * quick).exp());
        h.at.x += h.v * dt;
        h.at.z += (goal.z - h.at.z) * (1.0 - (-dt * 7.0).exp());
        h.step += (h.v.abs() / PACE).min(6.5) * TAU * dt;
        glide(&mut h.yaw, if h.v.abs() > 0.4 { h.v.signum() * 1.15 } else { face }, 0.045, dt);
        let look = match h.doing {
            Doing::Looks | Doing::Cheers => (n.see - Vec2::new(h.at.x, 0.6)).normalize_or_zero(),
            _ => Vec2::ZERO,
        };
        h.look += (look - h.look) * (1.0 - (-dt * 11.0).exp());

        // What it does with all that: the moves are ready-made.
        let k = (self.t + 2.5 * i as f32) % 3.4;
        let blink = if k < 0.16 { bump(k / 0.16) } else { 0.0 };
        let base = Chick { at: h.at, yaw: h.yaw, step: h.step, look: h.look, blink, ..Chick::new(i) }.run(0.0, h.v);
        let mut now = match h.doing {
            // `peck` goes down and comes up again in this part of it; the rest is chewing.
            Doing::Eats(_) => base.peck(lerp(PECKS[0], PECKS[1], (h.t / h.bite).fract())),
            Doing::Chews => base.peck(PECK + h.t),
            Doing::Bows => base.bow(h.t),
            Doing::Cheers => {
                let up = base.hop(h.t);
                let glad = hold(h.t, 0.8, 0.08, 0.15);
                Chick { beak: 0.7 * glad, eyes: if glad > 0.3 { Eyes::Laughing } else { Eyes::Open }, ..up }
            }
            Doing::Reels => base.dizzy(h.t),
            Doing::Dances => base.cheer(h.t),
            Doing::Runs(_) => Chick { wide: 0.6, ..base },
            Doing::Hides | Doing::Looks | Doing::Joins => {
                // Looking on it shifts from one foot to the other.
                let idle = smooth(0.5, 0.1, h.v.abs());
                Chick { roll: base.roll + 0.05 * (self.t * 2.6 + 1.9 * i as f32).sin() * idle, ..base }
            }
        };
        if i == 1 {
            now.wing[0] = lerp(now.wing[0], 2.2, self.sign);
            now.reach[0] = lerp(now.reach[0], 0.7, self.sign);
        }
        if h.hit < 0.30 {
            // Ouch.
            now.squash *= 1.0 - 0.34 * hold(h.hit, 0.22, 0.03, 0.16);
            now.eyes = Eyes::Squeezed;
        }
        let was = Chick { at: now.at, yaw: now.yaw, step: now.step, blink: now.blink, ..h.was };
        h.show = was.mix(&now, smooth(0.0, 0.12, h.t));
    }

    /// Where they are; and do they celebrate beside the duck, or run there?
    #[cfg(test)]
    pub fn places(&self) -> [(Vec3, bool); 2] {
        [0, 1].map(|i| (self.helpers[i].at, matches!(self.helpers[i].doing, Doing::Joins | Doing::Dances)))
    }
    /// Where shade falls: place, half its width, how high its thing is.
    pub fn shades(&self, duck: f32, hurry: f32) -> impl Iterator<Item = (f32, f32, f32, f32)> + '_ {
        let chicks = self.helpers.iter().filter_map(move |h| h.seen(duck, hurry)).map(|k| (k.at.x, k.at.z, 0.30, k.at.y));
        chicks.chain(self.food.iter().map(|f| (f.at.x, f.at.z, lerp(0.17, 0.27, f.lies) * f.size, f.at.y - FLOOR)))
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, treats: &Treats, duck: f32, hurry: f32) {
        for k in self.helpers.iter().filter_map(|h| h.seen(duck, hurry)) {
            k.draw(rig, cam);
        }
        for f in &self.food {
            let (k, on) = (smooth(0.0, 1.0, f.lies), lying(f.what));
            let turn = tumbling(f.turn).slerp(Quat::from_rotation_y(f.yaw) * Quat::from_affine3(&on), k);
            draw(rig, cam, treats, f.what, f.at + Vec3::Y * (on.translation.y * SIZE - FLOOR) * k, turn, f.size * (1.0 - hurry), f.eaten);
        }
    }
}

/// The part of `Chick::peck` in which its beak goes down and up again; and how much of that is over when it is down.
const PECKS: [f32; 2] = [0.08, PECK + 0.30];
const DOWN: f32 = (PECK - PECKS[0]) / (PECKS[1] - PECKS[0]);

/// How a falling thing is turned at a moment. It comes down to the beak thin end first, as ducks swallow: with the tip of
/// the cob or of the melon, with the nose of the fish. The others are made that way.
pub fn turn(d: &Drop, t: f32) -> Quat {
    tumbling(angle(d, t))
}
fn tumbling(angle: f32) -> Quat {
    Quat::from_euler(EulerRot::ZYX, angle, 0.35, 0.15)
}
fn angle(d: &Drop, t: f32) -> f32 {
    let thin = match d.what {
        What::Food(0 | 4) => PI,
        What::Food(5) => 1.2,
        _ => 0.0,
    };
    let m = if d.id % 2 == 0 { 1.0 } else { -1.0 };
    thin + 0.5 * m + m * (t - d.due) * (1.2 + 0.25 * (d.id % 5) as f32)
}

/// How something lies on the grass, and how high its middle is then.
fn lying(what: What) -> Affine3A {
    let What::Food(k) = what else {
        return Affine3A::from_rotation_translation(Quat::from_rotation_x(0.35), Vec3::Y * 0.085);
    };
    // As on its plate (which is thick), but turned so that we see from here what it is: the grains, the cut of the melon.
    let to_us = [-0.75, -0.25, -0.20, -0.45, -0.20, 0.35].get(k as usize).copied().unwrap_or(0.0);
    Affine3A::from_rotation_translation(Quat::from_rotation_y(to_us), Vec3::Y * -0.036) * Food::new(k as usize).lies()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_missed_hops_twice_and_lies_still() {
        let mut y = Yard::new(0.4);
        let at = Vec3::new(1.0, FLOOR, 0.4);
        y.food.push(Fallen { id: 0, what: What::Food(0), at, v: Vec2::new(0.5, 1.9), turn: 2.0, spin: -3.5, lies: 0.0, yaw: 0.1, eaten: 0.0, size: 1.0 });
        let (mut hops, mut down) = (0, true);
        for _ in 0..60 {
            y.drop(1.0 / 60.0, 4.0);
            let on = y.food[0].at.y <= FLOOR;
            hops += (down && !on) as u32;
            down = on;
        }
        let f = &y.food[0];
        assert_eq!((hops, f.v, f.lies), (2, Vec2::ZERO, 1.0));
        assert!((0.05..0.4).contains(&(f.at.x - at.x)), "it rolled {}", f.at.x - at.x);
    }
}
