//! The hand on the duck: pinching, pulling, rubbing, and - pulled far enough - lifting it off the desktop. And the face
//! it makes while it is held.
use crate::acts::react::Amid;
use crate::face::{Eye, Face, Style};
use crate::mien::{self, Mien};
use crate::pose::Pose;
use crate::rig::Region;
use crate::soft::SCALP;
use crate::util::{bump, glide, lerp, part, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Fingers further than this from where they took hold (duck units) lift the whole duck off the desktop.
pub const LIFT: f32 = 0.92;
/// From this part of the way on it can tell, and so can we. It calms down only when they come back a good bit.
const WARN: [f32; 2] = [0.80, 0.70];
/// Who rubs moves about more than who pinches.
const RUB_LIFT: f32 = 1.5;
/// So many notches from rest to as far as it goes.
const NOTCHES: f32 = 7.0;
/// It answers a waving pointer at most once in so many seconds.
pub const TEASED: f64 = 8.0;
/// There is no holding its beak at most once in so many: a joke that comes with every third touch is none.
const CHAINED: f64 = 60.0;
/// Clicked, a wing or a foot goes off and does something, and the hand stays where it is and clicks again: that is meant for
/// the same spot. So for so long (seconds) the place where it was goes on being it, so far around (pixels at 100%).
const AGAIN: f32 = 1.0;
pub const AROUND: f32 = 10.0;

#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub region: Region,
    /// The spot on the duck at rest, and its outward direction there.
    pub at: Vec3,
    pub out: Vec3,
    /// Desktop pixels: where it was taken, where the fingers are now, where the duck stood when it was taken.
    pub from: Vec2,
    pub to: Vec2,
    pub spot: Vec2,
    pub time: f32,
    /// How much of that time it was rubbed.
    pub rubbed: f32,
    /// The whole duck hangs on it, until it is let go.
    pub lifted: bool,
}

/// Tells rubbing from pulling: fingers that keep turning back, or go round and round.
#[derive(Clone, Copy, Debug, Default)]
struct Stroke {
    from: Vec2,
    way: Vec2,
    /// How much they have turned lately (radians), and how long they have been still.
    turned: f32,
    still: f32,
    /// Where this stroke began, and the furthest it has got from there. And the same as `turned`, but only for whole strokes that
    /// stay around the spot: slow hands take their time from one to the next.
    back: Vec2,
    tip: Vec2,
    comes: f32,
    /// The furthest they were from where they took hold, and how much of that they have come back since: 1 half of it, or more.
    most: f32,
    home: f32,
}

impl Stroke {
    /// The fingers are here now (duck units).
    fn go(&mut self, to: Vec2) {
        let d = to - self.from;
        let l = d.length();
        // A hand that only trembles goes nowhere.
        if l < 0.035 {
            return;
        }
        if self.way != Vec2::ZERO {
            self.turned += self.way.dot(d / l).clamp(-1.0, 1.0).acos();
        }
        (self.from, self.way, self.still) = (to, d / l, 0.0);
        let (far, long) = (to.distance(self.back), self.tip.distance(self.back));
        if far >= long {
            self.tip = to;
        } else if long - far > 0.05 {
            if long > 0.12 && self.back.length().max(self.tip.length()) < 0.6 {
                self.comes += PI;
            }
            (self.back, self.tip) = (self.tip, to);
        }
        self.most = self.most.max(to.length());
        if self.most > 0.12 {
            self.home = self.home.max(smooth(0.75, 0.45, to.length() / self.most));
        }
    }
    fn tick(&mut self, dt: f32) {
        self.turned *= (-dt / 1.0).exp();
        self.comes *= (-dt / 2.2).exp();
        self.still += dt;
        if self.comes < 0.8 {
            (self.most, self.home) = (self.from.length(), 0.0);
        }
    }
    fn rubs(&self, already: bool) -> bool {
        let enough = if already { 1.6 } else { 4.5 };
        self.still < 0.35 && self.turned > enough || self.still < 0.7 && self.comes > enough
    }
    /// They have gone and come back, and may well be rubbing: 0 no, 1 yes.
    fn returns(&self) -> f32 {
        self.home * smooth(0.8, 1.6, self.comes)
    }
}

/// Pinches lately: poked again and again it sings up the scale, and in the end its feathers stand on end.
#[derive(Clone, Debug, Default)]
pub struct Streak {
    region: Option<Region>,
    /// How often this same region came in a row, each within two seconds.
    pub same: u32,
    pub last: f64,
    /// When the last dozen pinches were.
    times: Vec<f64>,
}

impl Streak {
    pub fn count(&mut self, r: Region, now: f64) {
        self.same = if self.region == Some(r) && (0.0..2.0).contains(&(now - self.last)) { self.same + 1 } else { 0 };
        (self.region, self.last) = (Some(r), now);
        self.times.retain(|t| (0.0..10.0).contains(&(now - t)));
        self.times.push(now);
    }
    /// A dozen within ten seconds. Then it begins anew.
    pub fn enough(&mut self) -> bool {
        let e = self.times.len() >= 12;
        if e {
            self.times.clear();
        }
        e
    }
}

#[derive(Clone, Debug, Default)]
pub struct Hand {
    /// Where the pointer is on the desktop, if anybody told us.
    pub pointer: Option<Vec2>,
    pub hold: Option<Hold>,
    /// It has not got hold of the duck, but of what stands around that, and pulls all of it over the desktop: so far by now (pixels).
    pub tows: Option<f32>,
    /// Rubbing just now.
    pub rubbing: bool,
    /// It was let go so close to the outer edge of the screens that it may hide there: 1 the right one, -1 the left.
    pub ledge: Option<f32>,
    /// It was let go at the upper edge, where it can hang on (acts/ceiling.rs). Since then its curl is a cord: until when (unix
    /// seconds), and whether that has put it out.
    pub roof: bool,
    pub cord: (f64, bool),
    pub streak: Streak,
    /// When it last answered a waving pointer (unix seconds), and when its beak last went on by itself.
    pub teased: f64,
    chained: f64,
    stroke: Stroke,
    /// The pointer above it without a press: where it last was, which way it went, and when it last turned back.
    hover: (Vec2, Vec2),
    turns: [f64; 4],
    /// Seconds since the program began. That may be weeks: see `Life`.
    t: f64,
    /// 0 no hand, 1 fully held: for faces that come and go softly. The same for rubbing, and for being about to fly.
    grip: f32,
    rub: f32,
    warn: f32,
    warned: bool,
    /// What it holds or has held last, and how many seconds ago that was let go.
    last: Option<Hold>,
    free: f32,
    pull: Vec2,
    /// Where the flesh last creaked, or has gone back to since.
    notch: f32,
    /// How often its beak has tried to speak through the fingers that hold it.
    said: u32,
    /// Pinched in the middle of something that goes on all the same, it answers with this much.
    pub(crate) amid: Option<Amid>,
}

impl Hand {
    pub fn busy(&self) -> bool {
        self.hold.is_some() || self.grip > 0.02 || self.amid.is_some()
    }
    /// How far the fingers are from where they took hold, duck units, y up, seen from the duck.
    pub fn drawn(&self, spot: Vec2, unit: f32) -> Vec2 {
        match &self.hold {
            Some(h) => {
                let d = ((h.to - h.from) - (spot - h.spot)) / unit;
                Vec2::new(d.x, -d.y)
            }
            None => Vec2::ZERO,
        }
    }
    pub fn take(&mut self, h: Hold, now: f64) {
        self.streak.count(h.region, now);
        self.stroke = Stroke::default();
        self.rubbing = false;
        self.warned = false;
        self.notch = 0.0;
        self.said = 0;
        self.hold = Some(h);
        self.last = Some(h);
    }
    /// The fingers open. Gives what was between them.
    pub fn open(&mut self) -> Option<Hold> {
        let h = self.hold.take()?;
        (self.last, self.free) = (Some(h), 0.0);
        self.last
    }
    /// It has gone up from under the finger: another click at that place is for what lies behind.
    pub(crate) fn flew(&mut self) {
        self.free = AGAIN;
    }
    /// What part of it they hold, or have held last.
    pub fn last_region(&self) -> Option<Region> {
        self.last.map(|h| h.region)
    }
    /// What has just been clicked, as long as another click at that place is meant for it, too: nobody has drawn or rubbed it,
    /// that would not have been a click. `px`: this screen's pixels to one at 100%.
    pub fn clicked(&self, px: f32) -> Option<Hold> {
        let still = |h: &Hold| !h.lifted && h.rubbed == 0.0 && h.to.distance(h.from) < AROUND * px;
        self.last.filter(|h| self.hold.is_none() && self.free < AGAIN && still(h))
    }
    /// Fingers that are `led` of its reach from where they took hold (0 to 1 and more): how much of that draws the flesh out, so
    /// that the pit under them goes? The first stroke of a hand that rubs could still be a pull. From then on the pit stays.
    pub(crate) fn draws(&self, led: f32) -> f32 {
        if self.rubbing { 0.0 } else { led * (1.0 - self.stroke.returns() * smooth(2.2, 1.6, led)) }
    }
    /// Its beak is held shut, for so many seconds by now. In the air it hangs on it: the act knows better.
    pub fn shut(&self) -> Option<f32> {
        self.hold.filter(|h| h.region == Region::Beak && !h.lifted).map(|h| h.time)
    }
    /// And it has just tried again to speak. The tries are counted: no step is as long as the last one, and whoever reckons back
    /// by this one from a time that does not hold it yet misses a word now and then, or says it twice.
    pub(crate) fn mumbles(&mut self) -> bool {
        let due = self.shut().map_or(0, tries);
        due > std::mem::replace(&mut self.said, due)
    }
    /// The desktop has finer or coarser pixels from now on, `k` to one of before, and what stood at a place stands at `new` of
    /// it. The hand is where it was on the screen, and the spot it has just clicked is still that spot.
    pub(crate) fn finer(&mut self, k: f32, new: impl Fn(Vec2) -> Vec2) {
        self.pointer = self.pointer.map(|p| p * k);
        for h in [&mut self.hold, &mut self.last].into_iter().flatten() {
            (h.from, h.to, h.spot) = (h.from * k, h.to * k, new(h.spot));
        }
    }
    /// Drawn out (`far`: 0 to 1) flesh creaks like a rubber band, notch after notch. True: it has come to the next one.
    /// On its way back it is silent, and so it is while a held belly only shakes with laughter.
    pub fn creaks(&mut self, far: f32) -> bool {
        let n = far * NOTCHES;
        let next = n >= self.notch + 1.0;
        self.notch = if next { n } else { self.notch.min(n + 1.0) };
        next
    }
    /// It has just been let go. Was that the third time in a row, or more, that its beak was pinched, and is it long ago that
    /// there was no holding it?
    pub fn chains(&mut self, now: f64) -> bool {
        let yes = self.streak.region == Some(Region::Beak) && self.streak.same > 1 && !(0.0..CHAINED).contains(&(now - self.chained));
        if yes {
            self.chained = now;
        }
        yes
    }
    /// Is it pulled so far that the duck comes along?
    pub fn far(&self) -> bool {
        self.hold.is_some() && self.pull.length() > LIFT * if self.rubbing { RUB_LIFT } else { 1.0 }
    }
    /// The pointer goes over it without a press, `q` from its feet (duck units, y down). True: somebody waves it about.
    pub fn waves(&mut self, q: Vec2) -> bool {
        let (from, way) = self.hover;
        let d = q - from;
        if d.length() < 0.10 {
            return false;
        }
        self.hover = (q, d.normalize());
        if q.distance(Vec2::new(0.0, -0.54 * SCALP.y)) > 1.5 || way.dot(self.hover.1) > -0.3 {
            return false;
        }
        self.turns.rotate_right(1);
        self.turns[0] = self.t;
        self.turns[3] > 0.0 && self.t - self.turns[3] < 1.0
    }

    pub fn tick(&mut self, dt: f32, spot: Vec2, unit: f32) {
        self.t += dt as f64;
        self.free += dt;
        let held = self.hold.is_some();
        glide(&mut self.grip, if held { 1.0 } else { 0.0 }, 0.030, dt);
        if held {
            self.pull = self.drawn(spot, unit);
            self.stroke.go(self.pull);
            self.stroke.tick(dt);
        }
        // In the air it swings; that is no rubbing.
        self.rubbing = self.hold.is_some_and(|h| !h.lifted) && self.stroke.rubs(self.rubbing);
        if let Some(h) = &mut self.hold {
            h.time += dt;
            h.rubbed += if self.rubbing { dt } else { 0.0 };
            self.last = Some(*h);
        }
        let k = self.pull.length() / LIFT;
        self.warned = held && !self.rubbing && k > WARN[self.warned as usize];
        glide(&mut self.rub, if self.rubbing { 1.0 } else { 0.0 }, 0.08, dt);
        glide(&mut self.warn, if self.warned { 1.0 } else { 0.0 }, 0.025, dt);
    }

    /// What a held duck looks like, on top of whatever it is doing. `asleep`: it hardly notices. `lifts`: pulled
    /// further, it would fly.
    pub fn shape(&self, pose: &mut Pose, asleep: bool, lifts: bool) {
        // The end of a quack is not quite nothing, and a duck nobody touches was always drawn with that much on its beak. Its
        // looks are settled to the pixel: it keeps it.
        pose.beak += 0.55 * bump(1.0);
        let Some(h) = self.last else { return };
        // In the air the act knows better.
        let g = if h.lifted { 0.0 } else { self.grip };
        if g < 0.01 {
            return;
        }
        if asleep {
            let to = |a: &mut f32, b: f32| *a += (b - *a) * g;
            to(&mut pose.face.blush, 1.1);
            to(&mut pose.beak, if h.region == Region::Beak { 0.0 } else { 0.06 + 0.10 * self.rub });
            to(&mut pose.face.smile, 0.5 * self.rub - 0.2);
            return;
        }
        // Fingers draw at it: nothing yet (0), or as far as it goes (1).
        let s = smooth(0.05, 0.75 * LIFT, self.pull.length());
        // Where the hand is, seen from the face.
        let (side, i) = if h.at.x < 0.0 { (-1.0, 1) } else { (1.0, 0) };
        let mut m = held(h.region, s, h.time, h.at.x);
        // Drawn in over its belly a wing hangs from its shoulder: it does not lift itself as well.
        let free = |i: usize| if h.region == [Region::WingL, Region::WingR][i] { smooth(-0.25, 0.0, self.pull.x * side) } else { 1.0 };
        match h.region {
            Region::CheekL | Region::CheekR | Region::Tuft => {}
            Region::Beak => {
                // Not a word gets out: it protests with all of its body.
                let puff = protest(h.time);
                pose.head.z += (h.time * 17.0).sin() * 0.035 * puff * g;
                for w in &mut pose.wing {
                    w.raise += (0.25 + 0.35 * puff + 0.12 * (h.time * 34.0).sin() * puff) * g;
                }
            }
            Region::Belly | Region::FootL | Region::FootR => {
                pose.lean.x += 0.012 * (h.time * TAU * 5.0).sin() * g;
                for (i, w) in pose.wing.iter_mut().enumerate() {
                    w.raise += (0.30 + 0.06 * (h.time * 27.0 + i as f32).sin()) * g;
                }
            }
            Region::Head => pose.crane.y -= 0.03 * g,
            Region::WingL | Region::WingR => {
                pose.head.y += side * 0.16 * g;
                pose.wing[i].raise += 0.35 * (1.0 + s) * g * free(i);
            }
            Region::Back | Region::Butt => pose.tail.y += 0.5 * g,
        }
        if self.warn > 0.01 && lifts {
            // Any further, and it flies: it trembles, one foot leaves the ground.
            let w = self.warn;
            let t = (self.t * std::f64::consts::TAU * 13.0).sin() as f32;
            pose.hips.x += 0.010 * t * w;
            pose.head.z += 0.012 * t * w;
            // From the front it comes up before the belly. From the side it would hang in the air there, or get lost under the
            // belly: it only stands on its toes. (The foot in the hand comes up for longer: the hand has it.)
            let up = match h.region { Region::FootL => 0, Region::FootR => 1, _ => (self.pull.x > 0.0) as usize };
            let own = if h.region == [Region::FootL, Region::FootR][up] { 0.30 } else { 0.0 };
            let front = smooth(0.55 + own, 0.20 + own, pose.yaw.abs());
            pose.foot[up].at += Vec3::new(0.0, 0.13 * front + 0.02 * (self.t * 21.0).sin() as f32, 0.22 * front) * w;
            pose.foot[up].pitch += lerp(0.20, 0.50, front) * w;
            pose.wing[0].raise += 0.55 * w * free(0);
            pose.wing[1].raise += 0.55 * w * free(1);
            m = over(m, &TAKEOFF.looking(self.pull.x.signum() * 0.5, 0.6), w);
        }
        let r = self.rub;
        if r > 0.01 {
            // Rubbed: it melts.
            m = over(m, &MELTS, r);
            pose.head.z -= self.pull.x.clamp(-0.4, 0.4) * 0.35 * r * g;
            pose.lean.z -= self.pull.x.clamp(-0.4, 0.4) * 0.12 * r * g;
            pose.squash *= 1.0 - 0.03 * r * g;
        }
        pose.face = pose.face.mix(&m.face, g);
        // The sign for an eye comes at once, or it would be late.
        for (e, to) in pose.face.eye.iter_mut().zip(m.face.eye) {
            if to.style != Style::Plain && self.hold.is_some() {
                *e = to;
            }
        }
        pose.beak = lerp(pose.beak, m.beak, g);
    }
}

/// Between two faces while the fingers go on: the eyes change over at once, half way, or they would stop shut in between.
fn over(a: Mien, b: &Mien, t: f32) -> Mien {
    let mut m = a.mix(b, t);
    m.face.eye = if t > 0.5 { b.face.eye } else { a.face.eye };
    m
}
/// Rubbed: nothing better in the world.
const MELTS: Mien = Mien { face: Face { blush: 1.5, ..mien::LAUGH.face }, beak: 0.10, ..mien::LAUGH };
/// A little further, and it flies. Oh, oh, oh!
const TAKEOFF: Mien = Mien { face: Face { smile: 0.2, blush: 1.1, ..mien::SURPRISED.face }, beak: 0.34, ..mien::SURPRISED };

/// The face of a duck that is held there: `s` tells how far it is drawn (0 to 1), `t` for how long by now, `x` how far to the
/// right it was taken. It is made of dough, and being pinched is fun: it never hurts, and it is never cross about it.
fn held(at: Region, s: f32, t: f32, x: f32) -> Mien {
    let side = if x < 0.0 { -1.0 } else { 1.0 };
    let turned = |m: Mien| if x < 0.0 { m.flip() } else { m };
    // It tickles, and it cannot stop laughing; but for a moment it did not know what was coming.
    let laughs = |m: Mien| {
        let first = part(0.16, 0.0, t);
        if first > 0.4 { mien::SURPRISED } else { Mien { beak: 0.50 + 0.12 * (t * TAU * 5.0).sin() * (1.0 - first), ..m } }
    };
    match at {
        Region::CheekL | Region::CheekR => {
            // After a while it has got used to it, and rather likes it.
            let mut m = mien::pulled(s);
            let used = smooth(1.2, 2.2, t);
            m.face.eye[1].lower -= 0.34 * used;
            m.face.look[0] *= 1.0 - 0.6 * used;
            if at == Region::CheekL { m } else { m.flip() }
        }
        Region::Belly => laughs(if s > 0.6 { mien::TICKLED } else { mien::LAUGH }),
        Region::FootL | Region::FootR => laughs(mien::TICKLED),
        // It looks at its own beak (no further in: the white of its eyes would show on the other side, and the beak is drawn up
        // to them), and its cheeks fill with all that it has to say.
        Region::Beak => {
            let puff = protest(t);
            let mut m = Mien { beak: 0.0, ..mien::SQUINT.looking(0.0, -0.3) };
            m.face.eye = [Eye { upper: 1.04, lower: 1.0 - 0.14 * puff, size: 1.06 + 0.05 * puff, ..Eye::OPEN }; 2];
            (m.face.cross, m.face.blush) = (0.3, 0.9 + 0.8 * puff);
            m
        }
        // A hand on its head: bliss. And now it grows taller!
        Region::Head => if s > 0.35 { mien::HAPPY.looking(0.0, 1.0) } else { mien::BLISS },
        // What are you doing up there? It squints at its own curl.
        Region::Tuft => {
            let mut m = Mien { beak: 0.16, ..mien::SQUINT.looking(x, 1.0) };
            (m.face.smile, m.face.blush) = (0.6, 1.1);
            m
        }
        // Is that for me? Hand in hand.
        Region::WingL | Region::WingR => if s > 0.5 { turned(mien::WINK) } else { mien::SMILE.looking(side * 0.9, -0.5) },
        // Who is that?
        Region::Back | Region::Butt => Mien { beak: 0.18, ..mien::SURPRISED.mix(&mien::SMILE, 0.4).looking(side, 0.1) },
    }
}

/// Held by the beak for so long: how full its cheeks are of what it wants to say, 0 to 1. A little over a second each time.
pub fn protest(t: f32) -> f32 {
    bump((t / PROTEST).fract()) * smooth(0.25, 0.45, t)
}
pub const PROTEST: f32 = 1.1;
/// So long it takes until it wants to say something at all. From then on it bursts out when the beak is let go.
pub const SPEAKS: f32 = 0.30;
/// How often it has tried to say something by then.
pub fn tries(t: f32) -> u32 {
    if t < SPEAKS { 0 } else { ((t - SPEAKS) / PROTEST) as u32 + 1 }
}

/// Flesh goes along with the fingers at first, then gets ever harder: it never gets longer than `reach`.
pub fn give(d: Vec2, reach: f32) -> Vec2 {
    let (l, s) = (d.length(), reach * 0.35);
    if l <= s {
        return d;
    }
    let x = (l - s) / (reach - s);
    d * ((s + (reach - s) * x / (1.0 + x)) / l)
}

/// Around the clock, -pi to pi.
pub fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    /// To and fro over its head: how many pictures it takes until that counts as waving.
    fn notices(t: f64) -> Option<usize> {
        let mut h = Hand { t, ..Hand::default() };
        (0..120).find(|i| {
            h.tick(1.0 / 60.0, Vec2::ZERO, 100.0);
            h.waves(Vec2::new(0.4 * (*i as f32 * 0.45).sin(), -1.2))
        })
    }

    #[test]
    fn after_a_hundred_days_it_still_sees_people_wave() {
        assert!(notices(1.0).is_some());
        assert_eq!(notices(100.0 * 86400.0), notices(1.0));
    }
}
