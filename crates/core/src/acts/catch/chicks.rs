//! The two chicks, one on either side: all that falls comes from them. They take it out from behind their backs and throw it up.
//! What the duck misses is theirs; one of them holds up the sign, and in the end both of them slip behind the duck again.
use super::duck::{pan, Bend};
use super::{grown, RIM};
use super::rules::{Drop, Field, What, FLOOR, RUN as FAST};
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

/// Something to eat on its way up: a chick has it in its wing, and throws it to where it turns round and begins to fall.
#[derive(Clone, Copy)]
struct Toss {
    drop: Drop,
    who: usize,
    /// How much of it has come out from behind its back, 0 to 1. Where it was let go; None: it still is in its wing.
    out: f32,
    from: Option<Vec3>,
    /// Where it turns round, and how fast it goes down then.
    to: Vec2,
    fast: f32,
}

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
    /// The wing with which it throws: how far that is raised, how far forwards; how much it stretches (and how far that has got); and how
    /// much of all this there is, 0 to 1.
    arm: Vec3,
    rise: Bend,
    throws: f32,
    /// The duck comes running right at it: so frightened it is, 0 to 1.
    fear: f32,
}

/// What they need to know: where there is something to see; where the duck is, for they keep out of its way, and how fast it runs;
/// how far the game goes to each side; and for how long nobody has been there (0: somebody is).
pub struct Around {
    pub see: Vec2,
    pub duck: f32,
    pub v: f32,
    pub half: f32,
    pub alone: f32,
}

pub struct Yard {
    helpers: [Helper; 2],
    food: Vec<Fallen>,
    t: f32,
    /// How near things come down, and how near they lie in the end: they bounce towards us, clear of the duck's feet.
    z: f32,
    /// From a chick's feet to its beak when it pecks: ahead of it.
    reach: f32,
    /// The game is over: nobody looks for more to eat. And everybody goes home, since so many seconds.
    over: bool,
    leaves: Option<f32>,
    /// What they throw, and the clock of the game: that goes on during the game only.
    tosses: Vec<Toss>,
    now: f32,
    /// How far the sign is held up, and by whom. How sleepy that one has got from waiting, 0 to 1, and since when it is wide awake
    /// again.
    sign: f32,
    bearer: usize,
    nods: f32,
    woke: f32,
}

/// How big things to eat are drawn, and how much smaller in the wing of a chick.
pub const SIZE: f32 = 1.35;
const SMALL: f32 = 0.62;
/// So long before it begins to fall something is thrown up. Before that a chick needs so long to swing its wing back, and the end of
/// that to bring it up again.
pub const RISE: f32 = 0.46;
const WIND: f32 = 0.20;
const SWING: f32 = 0.08;
/// Its wing when it lets go of it: how far that is raised, how far forwards; and how much the chick stretches.
const THROWN: Vec3 = Vec3::new(2.10, 0.20, 0.12);
pub const LEAD: f32 = RISE + WIND;
/// When all is over they take a bow, and so long after that began they are off.
const OFF: f32 = 0.78;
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
/// Half as long as the longest of them is. And what has bounced off a head goes so far to the side, all its hops together, as it would in so many
/// seconds of the first one.
const LONG: f32 = 0.32;
const HOPS: f32 = 0.82;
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

/// Which side it is on, as in the rope game: the first left, the second right.
fn side(who: usize) -> f32 {
    [-1.0, 1.0][who]
}
/// The wing on the side of the duck, with which it throws. In the other one it has the sign.
const ARM: [usize; 2] = [0, 1];
/// The sign is at most so far beside the feet of whoever holds it, also when it has just popped up.
const HELD: f32 = 0.45;

/// In its wing, on its tip: so far out that it does not hide its face.
fn held(k: &Chick) -> Vec3 {
    let tip = k.tip(ARM[k.who]);
    tip + Vec3::new(0.11 * (tip.x - k.at.x).signum(), 0.05, 0.03)
}

impl Toss {
    /// Where it is at the time `t` of the game, after it was let go: ever slower up, over the highest point, and then on as the rules
    /// say. It gets to where it comes down on its way up; and only over their heads it comes nearer to us, before the duck.
    fn at(&self, from: Vec3, t: f32, z: f32) -> Vec3 {
        let u = ((t - self.drop.born) / RISE + 1.0).clamp(0.0, 1.0);
        let (high, fast) = (self.to.y - from.y, self.fast * RISE);
        let left = (1.0 - u) * (1.0 - u);
        Vec3::new(lerp(self.to.x, from.x, left), from.y + (2.0 * high + fast) * u - (high + fast) * u * u, lerp(from.z, z, smooth(0.35, 1.0, u)))
    }
    /// How far on its way it is, 0 to 1.
    fn risen(&self, t: f32) -> f32 {
        ((t - self.drop.born) / RISE + 1.0).clamp(0.0, 1.0)
    }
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
            arm: Vec3::ZERO,
            rise: Bend::default(),
            throws: 0.0,
            fear: 0.0,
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
        Yard {
            helpers: [Helper::new(0), Helper::new(1)], food: Vec::new(), t: 0.0, z, reach: down.z, over: false, leaves: None, tosses: Vec::new(), now: 0.0, sign: 0.0, bearer: 1, nods: 0.0, woke: 9.0,
        }
    }
    /// They come out from behind the duck, which is at `duck`, and take their places so far from the middle.
    pub fn come(&mut self, x: f32, duck: f32) {
        self.food.clear();
        self.tosses.clear();
        (self.over, self.leaves) = (false, None);
        for h in &mut self.helpers {
            if h.doing == Doing::Hides {
                h.at = Vec3::new(duck, 0.0, HOME);
            }
            h.side = side(h.who);
            h.post = h.side * x;
            h.does(Doing::Looks);
        }
    }
    /// They take a bow, and run home, behind the duck. What still lies there vanishes; what they have in their wings they take along.
    pub fn go(&mut self) {
        (self.over, self.leaves) = (true, Some(0.0));
        self.tosses.retain(|q| q.from.is_none());
        for h in &mut self.helpers {
            h.post = 0.0;
            h.does(Doing::Bows);
        }
    }
    /// What comes next is thrown up by one of them: the nearer one, if it has nothing else to do. `t` is the time of the game.
    pub fn throws<'a>(&mut self, coming: impl Iterator<Item = &'a Drop>, f: &Field, t: f32) {
        self.now = t;
        self.tosses.retain(|q| q.drop.born > t);
        for d in coming {
            if self.tosses.iter().any(|q| q.drop.id == d.id) {
                continue;
            }
            let trouble = |h: &Helper| {
                let full = self.tosses.iter().any(|q| q.who == h.who && q.from.is_none());
                let busy = match h.doing {
                    Doing::Reels | Doing::Hides => 5.0,
                    Doing::Eats(_) | Doing::Runs(_) => 1.6,
                    _ => 0.0,
                };
                (h.at.x - d.x).abs() + 4.0 * full as u8 as f32 + busy + 1.5 * (self.sign > 0.0 && h.who == self.bearer) as u8 as f32
            };
            let who = (trouble(&self.helpers[0]) > trouble(&self.helpers[1])) as usize;
            self.tosses.push(Toss { drop: *d, who, out: 0.0, from: None, to: f.way(d, d.born), fast: f.fast(d) });
        }
    }
    /// All that is on its way up, or will be in `secs` seconds: where, and what.
    pub fn rising(&self, secs: f32) -> impl Iterator<Item = (Vec3, &Drop)> + '_ {
        let t = self.now + secs;
        self.tosses.iter().filter(move |q| q.drop.born > t && (q.from.is_some() || q.risen(t) > 0.0)).map(move |q| (q.at(q.from.unwrap_or(self.lets(q)), t, self.z), &q.drop))
    }
    /// All that has been let go of and is on its way up, as it is seen: where, which way round, and how large.
    pub fn thrown(&self) -> impl Iterator<Item = (What, Vec3, Quat, f32)> + '_ {
        self.tosses.iter().filter_map(|q| Some((q.drop.what, q.at(q.from?, self.now, self.z), self.whirls(q), lerp(SMALL, 1.0, q.risen(self.now)))))
    }
    /// It turns over once on its way up.
    fn whirls(&self, q: &Toss) -> Quat {
        tumbling(angle(&q.drop, self.now) + TAU * q.risen(self.now) * if q.who == 0 { -1.0 } else { 1.0 })
    }
    /// Where a chick will let go of it, with its wing all the way up.
    fn lets(&self, q: &Toss) -> Vec3 {
        let (mut k, arm) = (self.helpers[q.who].show, ARM[q.who]);
        (k.wing[arm], k.reach[arm], k.squash) = (THROWN.x, THROWN.y, 1.0 + THROWN.z);
        held(&k)
    }
    /// What the duck has its eyes on before anything falls: the next one, in a wing or on its way up.
    pub fn next(&self) -> Option<Vec3> {
        let q = self.tosses.iter().filter(|q| q.out > 0.0).min_by(|a, b| a.drop.born.total_cmp(&b.drop.born))?;
        Some(q.from.map_or(self.hand(q), |from| q.at(from, self.now, self.z)))
    }
    /// Is there still something that lies on the ground, or bounces there?
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        !self.food.is_empty()
    }
    /// Where a chick has it.
    fn hand(&self, q: &Toss) -> Vec3 {
        held(&self.helpers[q.who].show)
    }
    /// To the duck, one on each side, to celebrate: as soon as what they are eating is down. Whoever is further left goes to its
    /// left: they have run about, and may have changed places.
    pub fn join(&mut self) {
        self.over = true;
        let [a, b] = &mut self.helpers;
        (a.side, b.side) = if a.at.x < b.at.x { (-1.0, 1.0) } else { (1.0, -1.0) };
    }
    /// Where one of them has the sign with what to do in its wing, also when it hurries home with it (see `Helper::seen`); and on which
    /// side of the duck it belongs.
    pub fn holder(&self, duck: f32, hurry: f32) -> (Vec3, f32) {
        let h = &self.helpers[self.bearer];
        (h.seen(duck, hurry).unwrap_or(h.show).tip(1 - ARM[self.bearer]), h.side)
    }
    /// So far from the middle it holds it up, on that side, as soon as it stands where it belongs.
    pub fn stands(&self) -> f32 {
        self.helpers[self.bearer].post.abs() + HELD
    }
    /// It holds it up, so far, and stands still for that.
    pub fn holds(&mut self, much: f32) {
        self.sign = much;
    }
    /// Is somebody free to hold up the sign, at its place and far enough from the duck, which is at `duck`? If both are, whoever has more
    /// room there. True as well while it is up, as long as the duck does not get nearer than `near`. `stays`: the duck does not move
    /// from there; then somebody who is not that far away will do.
    pub fn bears(&mut self, duck: f32, near: f32, stays: bool) -> bool {
        let (least, near) = if stays { (1.2, near.min(1.1)) } else { (1.7, near) };
        let far = |h: &Helper| (h.at.x - duck).abs();
        let can = |h: &Helper, least: f32| far(h) > least && h.free() && (h.at.x - h.post).abs() < 0.3;
        if self.sign > 0.0 {
            return can(&self.helpers[self.bearer], near);
        }
        let [a, b] = &self.helpers;
        let [one, other] = [can(a, least), can(b, least)];
        self.bearer = if one == other { far(a) < far(b) + 0.4 } else { other } as usize;
        one || other
    }
    /// How sleepy it is that holds the sign.
    pub fn sleepy(&self) -> f32 {
        self.nods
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
    /// So far to each side something may lie, in a game that goes so far: there all of it is still on the screen. (Nearer to us everything is
    /// further out, in the picture.)
    fn verge(&self, half: f32) -> f32 {
        (half + RIM) / grown(FLOOR, self.z + OUT) - LONG
    }
    /// One that got past the duck comes down on a chick. True: it bounces off, and is ours from now on.
    pub fn struck(&mut self, c: &mut Ctx, d: &Drop, t: f32, half: f32) -> bool {
        let (z, verge) = (self.z, self.verge(half));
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
        // (Close to the edge of the screen it does not hop so far.)
        let room = (verge - off * d.at.x).max(0.0);
        self.take(d, t, Vec2::new(off * c.rng.range(1.0, 1.4).min(room / HOPS), 2.3));
        true
    }

    pub fn step(&mut self, c: &mut Ctx, bits: &mut Bits, n: &Around) {
        self.t += c.dt;
        self.drop(c.dt, self.verge(n.half));
        if !self.over {
            self.share();
        }
        self.leaves = self.leaves.map(|t| t + c.dt);
        // Nobody comes: whoever holds the sign falls asleep over that, and starts up when they are back.
        if n.alone <= 0.0 && self.nods > 0.4 && self.woke > 1.0 {
            self.woke = 0.0;
        }
        self.woke += c.dt;
        glide(&mut self.nods, smooth(3.0, 4.6, n.alone), if n.alone > 0.0 { 0.10 } else { 0.03 }, c.dt);
        for i in 0..2 {
            self.act(c, bits, i, n);
        }
        for i in 0..self.tosses.len() {
            let q = self.tosses[i];
            // (At once, when there is no time for it to come out slowly.)
            self.tosses[i].out = if q.risen(self.now) > 0.0 { 1.0 } else { (q.out + c.dt / 0.16).min(1.0) };
            if q.from.is_none() && q.risen(self.now) > 0.0 && self.leaves.is_none() {
                self.tosses[i].from = Some(self.hand(&q));
            }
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
        let bears = |h: &Helper| self.sign > 0.0 && h.who == self.bearer;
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
            if let Some(h) = self.helpers.iter_mut().filter(|h| h.free() && !bears(h)).min_by(|a, b| far(a).total_cmp(&far(b))) {
                h.does(Doing::Runs(f.id));
            }
        }
    }

    /// What one of them does now.
    fn act(&mut self, c: &mut Ctx, bits: &mut Bits, i: usize, n: &Around) {
        let (dt, front, duck, more) = (c.dt, self.z + OUT, n.duck, self.food.len() > 1);
        // How long ago it has thrown the last thing it was to throw; below zero it has it still.
        let toss = self.tosses.iter().rfind(|q| q.who == i).map(|q| (self.now - q.drop.born + RISE, q.to, q.drop.what));
        let h = &mut self.helpers[i];
        let m = h.side;
        match self.leaves {
            Some(t) if t > OFF && h.doing != Doing::Hides => h.does(Doing::Hides),
            None if self.over && !matches!(h.doing, Doing::Hides | Doing::Eats(_) | Doing::Joins | Doing::Dances) => h.does(Doing::Joins),
            _ => {}
        }
        h.t += dt;
        h.hit += dt;
        let prey = match h.doing {
            Doing::Runs(id) | Doing::Eats(id) => self.food.iter_mut().find(|f| f.id == id),
            _ => None,
        };
        // So far to the side it is still seen, all of it. (Nearer to us everything is further out, in the picture.)
        let rim = |z: f32| (n.half - WIDE) / grown(0.5 * TALL, z);
        let mut goal = Vec3::new(h.post, 0.0, if h.doing == Doing::Hides { HOME } else { BACK });
        if h.doing == Doing::Hides {
            goal.x = duck;
        }
        // They step aside for a duck in full flight.
        if !matches!(h.doing, Doing::Hides | Doing::Bows) && (h.post - duck) * m < CLEAR {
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
                    // (With the sign in its wing it does not bow: that is there to be read.)
                    let bears = self.sign > 0.0 && i == self.bearer;
                    h.does(if more || bears { Doing::Looks } else { Doing::Bows });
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
        } else if self.leaves.is_none() && !matches!(h.doing, Doing::Hides | Doing::Joins | Doing::Dances) {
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
        let look = match (h.doing, toss) {
            // Whoever throws something looks where it goes.
            (_, Some((s, to, _))) if s > -SWING => (to - Vec2::new(h.at.x, 0.6)).normalize_or_zero(),
            (Doing::Looks | Doing::Cheers, _) => (n.see - Vec2::new(h.at.x, 0.6)).normalize_or_zero(),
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
        // The duck comes running right at it, and there is no more room to step aside: it shuts its eyes, holds out its wings, and
        // leans away. So the duck has something to stop for.
        let from = (h.at.x - duck).signum();
        let runs = n.v * from > 0.5 * FAST && (h.at.x - duck).abs() < 1.9 && matches!(h.doing, Doing::Looks | Doing::Cheers | Doing::Chews);
        glide(&mut h.fear, runs as u8 as f32, if runs { 0.03 } else { 0.14 }, dt);
        if h.fear > 0.01 {
            now.roll -= 0.20 * from * h.fear;
            now.squash *= 1.0 - 0.10 * h.fear;
            now.wing = now.wing.map(|w| lerp(w, 1.15, h.fear));
            now.eyes = if h.fear > 0.5 { Eyes::Squeezed } else { now.eyes };
        }
        // It shows what it has; swings its wing back; up it goes, and there it flies.
        let (goal, on) = match toss.map(|q| q.0) {
            Some(s) if s < -WIND => (Vec3::new(1.40, 0.45, 0.0), true),
            Some(s) if s < -SWING => (Vec3::new(0.60, -0.75, -0.11), true),
            Some(s) if s < 0.07 => (THROWN, true),
            Some(s) if s < 0.26 => (Vec3::new(1.20, 0.45, 0.0), true),
            _ => (Vec3::new(0.60, 0.20, 0.0), false),
        };
        h.arm += (goal - h.arm) * (1.0 - (-dt / 0.024).exp());
        // Its wing is quicker than all of it: what it holds in the other one, a board as large as itself, goes up and down with that.
        h.rise.to(goal.z, 8.0, 0.9, dt);
        glide(&mut h.throws, on as u8 as f32, if on { 0.035 } else { 0.08 }, dt);
        let arm = ARM[i];
        now.wing[arm] = lerp(now.wing[arm], h.arm.x, h.throws);
        now.reach[arm] = lerp(now.reach[arm], h.arm.y, h.throws);
        now.squash *= 1.0 + h.rise.x * h.throws;
        if let Some((s, _, what)) = toss.filter(|q| q.0 > -WIND) {
            now.at.y += 0.09 * bump((s + 0.03) / 0.22);
            if what == What::Pepper {
                // Just wait!
                now.eyes = Eyes::Laughing;
                now.squash *= 1.0 + 0.03 * (self.t * 34.0).sin() * smooth(0.05, 0.12, s);
            }
        }
        if i == self.bearer {
            let (up, k) = (self.sign, 1 - arm);
            now.wing[k] = lerp(now.wing[k], 2.2 - 0.45 * self.nods, up);
            now.reach[k] = lerp(now.reach[k], 0.7, up);
            if self.nods > 0.01 {
                // Down goes its head, slowly, and up again with a start; and down.
                let u = (n.alone / 2.6).fract();
                let sinks = smooth(0.0, 0.80, u) * smooth(1.0, 0.90, u);
                now.blink = now.blink.max(self.nods);
                now.head.x -= (0.16 + 0.26 * sinks) * self.nods;
                now.pitch += 0.10 * sinks * self.nods;
                now.squash *= 1.0 - 0.05 * self.nods;
            }
            now.wide = now.wide.max(smooth(0.55, 0.35, self.woke));
            now.at.y += 0.18 * bump(self.woke / 0.26);
        }
        if h.hit < 0.30 {
            // Ouch.
            now.squash *= 1.0 - 0.34 * hold(h.hit, 0.22, 0.03, 0.16);
            now.eyes = Eyes::Squeezed;
        }
        // (With what its wings do as it throws, or holds the sign, it does not begin anew when it has something else to do as well.)
        let k = smooth(0.0, 0.12, h.t);
        // (Where it goes it is at once. But whoever is in the air has to come down first.)
        let was = Chick { at: Vec3::new(now.at.x, h.was.at.y, now.at.z), yaw: now.yaw, step: now.step, blink: now.blink, ..h.was };
        let mut show = was.mix(&now, k);
        for (w, much) in [(arm, h.throws), (1 - arm, if i == self.bearer { self.sign } else { 0.0 })] {
            show.wing[w] = lerp(show.wing[w], now.wing[w], much);
            show.reach[w] = lerp(show.reach[w], now.reach[w], much);
        }
        h.show = show;
    }

    /// Where they are; and do they celebrate beside the duck, or run there?
    #[cfg(test)]
    pub fn places(&self) -> [(Vec3, bool); 2] {
        [0, 1].map(|i| (self.helpers[i].at, matches!(self.helpers[i].doing, Doing::Joins | Doing::Dances)))
    }
    /// Where they are seen; None: behind the duck.
    #[cfg(test)]
    pub fn seen(&self, duck: f32) -> [Option<Vec3>; 2] {
        [0, 1].map(|i| self.helpers[i].seen(duck, 0.0).map(|k| k.at))
    }
    /// Where shade falls: place, half its width, how high its thing is.
    pub fn shades(&self, duck: f32, hurry: f32) -> impl Iterator<Item = (f32, f32, f32, f32)> + '_ {
        let chicks = self.helpers.iter().filter_map(move |h| h.seen(duck, hurry)).map(|k| (k.at.x, k.at.z, 0.30, k.at.y));
        chicks.chain(self.food.iter().map(|f| (f.at.x, f.at.z, lerp(0.17, 0.27, f.lies) * f.size, f.at.y - FLOOR)))
    }
    /// `sky`: how much there is of what is in the air.
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, treats: &Treats, duck: f32, hurry: f32, sky: f32) {
        for k in self.helpers.iter().filter_map(|h| h.seen(duck, hurry)) {
            k.draw(rig, cam);
        }
        for (what, at, turn, size) in self.thrown() {
            draw(rig, cam, treats, what, at, turn, size * sky, 0.0);
        }
        for q in self.tosses.iter().filter(|q| q.from.is_none()) {
            // In a wing it goes where the chick goes.
            if let Some(k) = self.helpers[q.who].seen(duck, hurry) {
                draw(rig, cam, treats, q.drop.what, held(&k), self.whirls(q), SMALL * smooth(0.0, 1.0, q.out), 0.0);
            }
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

/// How something lies on the ground, and how high its middle is then.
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
