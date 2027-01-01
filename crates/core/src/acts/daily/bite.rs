//! Their pointer dawdles before its beak, and that looks like something to eat. It squints at it, its bottom wriggles twice, and it bites:
//! from then on all of it hangs on the arrow like a fish on a hook (carry.rs does the swinging) and gets longer and longer. Swung hard it flies
//! off; left alone it lets go by itself, chews, and does not like it; a click is enough, too. Now and then its teeth close on nothing.
//! It never moves the pointer, and when people have something else to do it lets go at once.
use super::{calm, dizzy, looks_away, met, pointer, Beat};
use crate::acts::carry::Carry;
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow, Room, Touch};
use crate::face::Eye;
use crate::fx::Bit;
use crate::hand::Hold;
use crate::mien;
use crate::pet::{Means, Pet};
use crate::pose::Pose;
use crate::rig::{Cam, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{bump, glide, hold, lerp, part, smooth};
use glam::{vec2, Vec2, Vec3};

pub const NAME: &str = "bite";

/// The tip of its beak, on the duck at rest: that is what it bites with.
const TIP: Vec3 = Vec3::new(0.0, 1.085, 0.80);
/// The pointer has to be so near to that (duck units), no faster than so many of them a second, for so long (seconds).
const NEAR: f32 = 0.40;
const SLOW: f32 = 3.0;
const DAWDLES: f64 = 1.5;
/// Whoever has just pressed it, or had its menu open, is busy with that (seconds).
const AFTER: f32 = 4.0;
/// So long from one to the next, and after the third within an hour (seconds).
const AGAIN: f64 = 200.0;
const ENOUGH: f64 = 1200.0;
const HOUR: f64 = 3600.0;
/// One in so many goes wrong; the very first one does not.
const MISSES: usize = 4;

/// It makes up its mind for so long, then it is there within a moment. So far away it goes after it, and no further.
const AIMS: f32 = 1.15;
const SNAP: f32 = 0.17;
const REACH: f32 = 0.95;
/// It hangs there for so long at most; and so long if the arrow does not stir (seconds).
const MOST: f32 = 8.0;
const BORED: f32 = 4.6;
/// Swung faster than this (duck units a second) its teeth slip, and hold again when it is calmer: how fast that goes.
const WILD: f32 = 5.5;
const SLIPS: f32 = 0.26;

type Lines = [&'static str; 6];
const SPAT: Lines = ["呸。铁的。", "嚼不动。差评。", "没馅儿。还给你。", "没熟。拿回去重做。", "一股桌面味儿。呸。", "就尝一口。不好吃。"];
const THROWN: Lines = ["我自己跳下来的。", "没甩掉我，是我到站了。", "刚才那个叫轻功。", "再来？我先走了。", "稳得很。地在晃。", "你别得意，我下班了。"];
const CLICKED: Lines = ["行行行，还你。", "嘴滑了，不算松口。", "点我干嘛，我又没咬。", "我先松的，你后点的。", "借我叼会儿怎么了。", "小气。一口都不给。"];
const MISSED: Lines = ["在磨牙。别多想。", "没咬你，咬的是空气。", "空气有点硬。", "故意的。让它一招。", "牙还在。数过了。", "它躲了。不讲武德。"];

/// Where the pointer was, when that was, and since when it dawdles there; when the last ones were.
#[derive(Clone, Copy, Debug)]
pub struct Tally {
    at: Vec2,
    when: f64,
    since: f64,
    shown: [f64; 3],
}
impl Default for Tally {
    fn default() -> Self {
        Tally { at: Vec2::ZERO, when: f64::MIN, since: f64::MAX, shown: [f64::MIN; 3] }
    }
}

/// In every tick in which nothing else is due: does something dawdle before its beak?
pub fn urge(p: &mut Pet) -> Option<Box<dyn Act>> {
    let now = p.now.unix;
    let at = p.hand.pointer.filter(|_| p.means != Means::Touch)?;
    let (u, beak) = (p.unit(), p.desk_cam().at(Rig::drawn(&p.pose, &p.soft, TIP)));
    let quiet = p.doing() == "idle" && p.alone > AFTER && p.world.quiet < 3.0 && !p.hand.busy() && p.brain.menu == 0.0 && p.words().is_none() && met(p, 40.0) && calm(p);
    if p.doing() == NAME {
        // (And it does not take what is left there for a staring match.)
        p.brain.daily.stares.spend();
    }
    let quiet = quiet && !dizzy::winding(&p.brain.daily.turns, now);
    let t = &mut p.brain.daily.bites;
    let secs = now - t.when;
    let slow = (1e-4..0.3).contains(&secs) && t.at.distance(at) < SLOW * u * secs.max(0.016) as f32;
    (t.at, t.when) = (at, now);
    if !quiet || !slow || at.distance(beak) > NEAR * u {
        t.since = now;
        return None;
    }
    let rests = (0.0..AGAIN).contains(&(now - t.shown[0])) || (0.0..HOUR).contains(&(now - t.shown[2])) && now - t.shown[0] < ENOUGH;
    if now - t.since < DAWDLES || rests {
        return None;
    }
    t.shown = [now, t.shown[0], t.shown[1]];
    let misses = p.bags.open("bite", 1, MISSES, &mut p.rng) == 0;
    Some(Box::new(Bite::new(misses)))
}

/// How it has come off.
#[derive(Clone, Copy, PartialEq, Debug)]
enum End {
    Spits,
    Thrown,
    Clicked,
    Misses,
    /// People have something else to do: not a word.
    Quiet,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Leg {
    Aims,
    Snaps,
    Hangs,
    Falls(End),
    Ends(End),
}

pub struct Bite {
    misses: bool,
    leg: Leg,
    /// Seconds in this leg.
    t: f32,
    carry: Carry,
    /// The arrow, as long as it hangs on that.
    hook: Option<Hold>,
    /// So far above the ground it has leapt.
    up: f32,
    /// How long the arrow has not stirred, how firmly its teeth still hold (1 to 0), and when the flesh has last creaked.
    still: f32,
    teeth: f32,
    creaks: f32,
    /// How fast the arrow goes (duck units a second).
    fast: f32,
    look: Vec2,
    from: Pose,
}

fn hook(to: Vec2, c: &Ctx) -> Hold {
    Hold { region: Region::Beak, at: TIP, out: Vec3::Z, from: to, to, spot: c.spot, time: 0.0, rubbed: 0.0, lifted: true }
}
/// The pointer on the desktop, if there is one.
fn arrow(c: &Ctx) -> Option<Vec2> {
    c.hand.pointer.filter(|p| c.on_screen(*p))
}

impl Bite {
    pub fn new(misses: bool) -> Self {
        let h = Hold { region: Region::Beak, at: TIP, out: Vec3::Z, from: Vec2::ZERO, to: Vec2::ZERO, spot: Vec2::ZERO, time: 0.0, rubbed: 0.0, lifted: true };
        Bite { misses, leg: Leg::Aims, t: 0.0, carry: Carry::bitten(h, 0.0, 1.0), hook: None, up: 0.0, still: 0.0, teeth: 1.0, creaks: 0.0, fast: 0.0, look: Vec2::ZERO, from: Pose::default() }
    }
    fn turn(&mut self, leg: Leg, c: &Ctx) {
        (self.leg, self.t, self.from) = (leg, 0.0, c.was);
    }
    /// It squints at the thing, wherever that is.
    fn squints(&mut self, c: &mut Ctx, wide: f32) {
        let to = pointer(c).map_or(Vec2::ZERO, |q| q - vec2(0.0, 1.10));
        let to = to / (to.length() + 0.35);
        glide(&mut self.look.x, to.x, 0.05, c.dt);
        glide(&mut self.look.y, to.y, 0.05, c.dt);
        let p = &mut *c.pose;
        mien::SQUINT.looking(0.55 * self.look.x, 0.8 * self.look.y - 0.1).put(p);
        p.face.cross = 2.6;
        p.face.eye = [Eye { upper: lerp(1.0, 1.18, wide), lower: lerp(0.9, 1.10, wide), size: lerp(1.0, 1.12, wide), ..Eye::OPEN }; 2];
        p.face.pupil = lerp(1.0, 1.25, wide);
        p.head.y += 0.30 * self.look.x;
        p.head.x += 0.22 * self.look.y;
        (p.curious, p.life) = (0.0, 0.0);
    }

    /// Lower and lower, like a cat before a mouse. Its bottom goes left and right, and once more.
    fn aims(&mut self, c: &mut Ctx) {
        let t = self.t;
        self.squints(c, smooth(0.0, 0.3, t));
        let low = smooth(0.30, 0.60, t);
        let shakes = osc(t - 0.52, 3.6) * hold(t - 0.52, 0.56, 0.05, 0.05);
        let p = &mut *c.pose;
        p.squash = 1.0 - 0.075 * low - 0.05 * smooth(AIMS - 0.12, AIMS, t);
        p.lean.x = -0.10 * low;
        p.head.x += 0.10 * low;
        p.hips.x = 0.075 * shakes;
        p.lean.y = 0.20 * shakes;
        p.lean.z = 0.07 * shakes;
        p.head.y -= 0.16 * shakes;
        p.head.z -= 0.06 * shakes;
        p.tail = vec2(-0.9 * shakes, 0.55 * low);
        for (w, s) in p.wing.iter_mut().zip([1.0, -1.0]) {
            (w.raise, w.swing) = (0.22 * low + 0.10 * shakes * s, -0.3 * low);
        }
        p.beak = 0.10 + 0.10 * low;
        c.score(t - c.dt, t, &[(0.05, Sound::Squeak, 0.9, 0.25), (0.54, Sound::Rustle, 1.3, 0.4), (0.82, Sound::Rustle, 1.45, 0.45)]);
    }

    /// Ahm.
    fn snaps(&mut self, c: &mut Ctx, to: Vec2) {
        let u = part(0.0, SNAP, self.t);
        self.squints(c, 1.0);
        let p = &mut *c.pose;
        p.squash = lerp(0.88, 1.13, smooth(0.0, 0.5, u));
        p.lean.x = lerp(-0.10, 0.02, u);
        p.head.x += lerp(0.10, 0.22, u);
        p.beak = bump(part(0.0, 1.0, u * 0.94 + 0.03)).powf(0.6);
        for (i, w) in p.wing.iter_mut().enumerate() {
            (w.raise, w.swing) = (1.1 * u, [-0.5, -0.3][i]);
        }
        for f in &mut p.foot {
            f.pitch = -0.5 * u;
        }
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.05, self.t));
        c.pose.at.y = self.up;
        // What is left of the way, and how much of that now.
        let beak = Cam::new(0.0, 0.0, 1.0, TILT).at(Rig::drawn(c.pose, c.soft, TIP));
        let need = ((to - c.spot) / c.unit - beak).clamp_length_max(REACH);
        let was = part(0.0, SNAP, self.t - c.dt);
        let (e, f) = (u * u, was * was);
        let k = if u >= 1.0 { 1.0 } else { (e - f) / (1.0 - f).max(1e-3) };
        // (It leaps up to it, and comes down to it on its feet.)
        let hop = (-need.y * k).max(-self.up);
        self.up += hop;
        c.pose.at.y = self.up;
        *c.walk += vec2(need.x, need.y + hop / k.max(1e-3)) * k;
        if self.t - c.dt <= 0.0 {
            c.sound(Sound::Ga, 0.72, 0.75);
        }
    }

    /// It has it. Or so it thinks.
    fn shuts(&mut self, c: &mut Ctx, to: Option<Vec2>) {
        c.soft.bounce(1.8);
        let near = |to: Vec2| {
            let beak = Cam::new(c.spot.x, c.spot.y, c.unit, TILT).at(Rig::drawn(&c.was, c.soft, TIP));
            beak.distance(to) < 0.45 * c.unit
        };
        match to.filter(|to| !self.misses && near(*to)) {
            Some(to) => {
                let h = hook(to, c);
                self.carry = Carry::bitten(h, self.up, if to.x < c.spot.x { -1.0 } else { 1.0 });
                self.hook = Some(h);
                c.soft.grab(h.region, h.at, h.out);
                if let Some(p) = c.soft.held() {
                    (p.lifted, p.dent) = (true, 0.0);
                }
                c.soft.shake(Vec3::new(0.0, 2.0, 0.0));
                c.sound(Sound::SquishIn, 1.15, 0.8);
                c.sound(Sound::Tick, 0.8, 0.5);
                self.turn(Leg::Hangs, c);
            }
            None => {
                // Teeth on teeth.
                c.sound(Sound::Tick, 0.6, 1.0);
                c.sound(Sound::Bonk, 1.7, 0.35);
                c.cues.push(Cue { delay: 0.09, ..Cue::new(Sound::Quack, 1.25, 0.7) });
                c.soft.kick(Node::Beak, Vec3::new(0.0, 2.5, 1.5));
                let at = vec2(0.0, 1.35 + self.up);
                (0..3).for_each(|_| c.fx.pop(Bit::Star, at, c.rng));
                self.turn(Leg::Ends(End::Misses), c);
            }
        }
    }

    fn lets_go(&mut self, end: End, c: &mut Ctx) {
        self.hook = None;
        self.turn(Leg::Falls(end), c);
        c.sound(Sound::Pop, if end == End::Thrown { 0.8 } else { 1.1 }, 0.8);
        c.cues.push(Cue { pull: 0.8, ..Cue::new(Sound::DuangHead, 1.0, 0.7) });
        if end == End::Thrown {
            c.sound(Sound::Whoosh, 1.1, 0.6);
            c.cues.push(Cue { delay: 0.16, ..Cue::new(Sound::Gagaga, 1.15, 0.7) });
        }
    }

    /// On the hook: what its act in the air does not know about.
    fn hangs(&mut self, c: &mut Ctx) {
        let Some(mut h) = self.hook else { return };
        let to = arrow(c);
        let down = c.touches.iter().any(|t| matches!(t, Touch::Down(_)));
        let other = c.world.typing || c.world.hush || c.menu || c.hidden;
        let went = to.map_or(0.0, |to| to.distance(h.to) / c.unit);
        glide(&mut self.fast, went / c.dt, 0.04, c.dt);
        let fast = self.fast;
        self.teeth = (self.teeth - ((fast - WILD).max(0.0).min(6.0) * SLIPS - 0.3) * c.dt).min(1.0);
        let end = match () {
            _ if other || to.is_none() => Some(End::Quiet),
            _ if down => Some(End::Clicked),
            _ if self.teeth < 0.0 && self.t > 0.5 => Some(End::Thrown),
            _ if self.still > BORED || self.t > MOST => Some(End::Spits),
            _ => None,
        };
        let to = to.unwrap_or(h.to);
        if let Some(end) = end {
            self.lets_go(end, c);
            self.carry.go(c, None);
            return;
        }
        // (A hand that only trembles does not stir it.)
        self.still = if went > 0.6 * c.dt { (self.still - 2.5 * went).max(0.0) } else { self.still + c.dt };
        h.to = to;
        self.hook = Some(h);
        let long = smooth(0.5, BORED, self.still).max(0.35 * smooth(8.0, 20.0, fast));
        glide(&mut self.carry.long, long, 0.09, c.dt);
        glide(&mut self.carry.wild, smooth(1.5, 7.0, fast), 0.06, c.dt);
        // Like a rubber band: notch after notch.
        if self.carry.long > self.creaks + 0.13 {
            self.creaks = self.carry.long;
            c.cues.push(Cue { pull: self.creaks, ..Cue::new(Sound::Stretch, 1.0 + 0.3 * self.creaks, 0.9) });
        }
        self.creaks = self.creaks.min(self.carry.long + 0.13);
        self.carry.go(c, self.hook);
        let (t, long, wild) = (self.t, self.carry.long, self.carry.wild);
        let last = smooth(BORED - 0.9, BORED, self.still).max(smooth(MOST - 0.9, MOST, t));
        let p = &mut *c.pose;
        // First proud of its catch; then it finds out who has caught whom.
        let proud = smooth(0.15, 0.3, t) * smooth(1.5, 1.2, t) * (1.0 - wild);
        let squint = Eye { upper: 1.16, lower: 1.08, size: 1.14, ..Eye::OPEN };
        p.face.eye = [squint; 2];
        (p.face.look, p.face.cross, p.face.pupil) = ([0.0, 0.55], 2.4, 0.85);
        (p.face.brow, p.face.worry) = (0.7 * long, 0.8);
        mien::SMUG.looking(0.0, 0.1).shut().on(p, proud);
        // (Half asleep up there: that can take a while.)
        mien::RESIGNED.looking(0.3, 0.0).shut().on(p, smooth(0.45, 0.70, long) * (1.0 - wild) * (1.0 - last));
        if wild > 0.5 {
            p.face.eye = [Eye::SQUEEZE; 2];
        }
        p.face.blush = 0.9 + 0.6 * long;
        p.beak = 0.05;
        p.hips.x += 0.012 * osc(t, 11.0) * last;
        p.head.z += 0.05 * osc(t, 11.0) * last;
        p.tail = vec2(0.8 * osc(t, 4.5) * wild, 0.3);
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.10, t));
    }

    /// It is on its feet again.
    fn ends(&mut self, c: &mut Ctx, end: End) -> Flow {
        let (t, was) = (self.t, self.t - c.dt);
        let at = |x: f32| t >= x && was < x;
        let tells = |c: &mut Ctx, name: &'static str, all: &Lines| {
            if c.settings.talk {
                let i = c.bags.open(name, 0, all.len(), c.rng);
                c.say(all[i]);
            }
        };
        let side = pointer(c).map_or(1.0, |q| if q.x < 0.0 { -1.0 } else { 1.0 });
        // (The side it turns away from stays the same.)
        if at(0.0) || t <= c.dt {
            self.look.x = side;
        }
        let side = self.look.x;
        let long = match end {
            End::Spits => {
                self.spits(c, side);
                if at(1.42) { tells(c, "bite.spat", &SPAT) }
                3.5
            }
            End::Misses => {
                // It rings in its beak. Then it looks for what it must have there.
                glide(&mut self.up, 0.0, 0.05, c.dt);
                let p = &mut *c.pose;
                p.at.y = self.up;
                p.squash = 1.0 - 0.10 * bump(part(0.02, 0.24, t)) + 0.04 * bump(part(0.24, 0.46, t));
                let rings = smooth(0.50, 0.05, t);
                p.head.z = 0.09 * osc(t, 17.0) * rings;
                p.head.x = 0.16 * rings;
                p.wing.iter_mut().for_each(|w| w.raise = 0.9 * hold(t, 0.50, 0.03, 0.25));
                mien::SQUINT.looking(0.0, -0.5).put(p);
                (p.face.cross, p.beak) = (2.6, 0.0);
                if t < 0.42 {
                    p.face.eye = [Eye::SQUEEZE; 2];
                } else {
                    // Nothing. Nor there.
                    p.beak = 0.28 * hold(t - 0.55, 0.50, 0.08, 0.10);
                    p.head.x -= 0.12 * hold(t - 0.50, 0.60, 0.10, 0.12);
                }
                if at(1.30) { tells(c, "bite.missed", &MISSED) }
                looks_away(c, Beat { t: t - 1.20, len: 1.80, side, says: None });
                3.2
            }
            _ => {
                // Did anything happen?
                mien::SURPRISED.shut().on(c.pose, smooth(0.25, 0.15, t));
                if at(0.24) {
                    let (name, all) = if end == End::Thrown { ("bite.thrown", &THROWN) } else { ("bite.clicked", &CLICKED) };
                    tells(c, name, all);
                }
                looks_away(c, Beat { t: t - 0.16, len: 1.90, side, says: None });
                2.3
            }
        };
        *c.pose = self.from.mix(c.pose, smooth(0.0, 0.12, t));
        if t > long { Flow::Done } else { Flow::Stay }
    }

    /// It chews and chews. Then it knows.
    fn spits(&mut self, c: &mut Ctx, side: f32) {
        let t = self.t;
        c.score(t - c.dt, t, &[(0.10, Sound::Chew, 0.9, 0.6), (0.55, Sound::Chew, 0.85, 0.6), (1.02, Sound::Crunch, 0.7, 0.5), (1.40, Sound::Puff, 1.3, 0.8), (1.42, Sound::Ga, 0.8, 0.6)]);
        let (bad, out) = (smooth(0.98, 1.08, t), bump(part(1.34, 1.62, t)));
        if t >= 1.42 && t - c.dt < 1.42 {
            let at = vec2(side * -0.28, 1.05);
            (0..5).for_each(|_| c.fx.pop(Bit::Crumb(0x9aa3ad), at, c.rng));
            c.soft.kick(Node::Beak, Vec3::new(0.0, -1.0, 3.0));
            c.soft.bounce(-1.2);
        }
        let p = &mut *c.pose;
        mien::chewing(1.2 * t).put(p);
        p.head.z = 0.05 * osc(t, 1.1) * (1.0 - bad);
        p.squash = 1.0 - 0.03 * bump(part(0.0, 0.25, t)) + 0.05 * bump(part(1.10, 1.38, t)) - 0.07 * out;
        // From the tongue down to the feet.
        let m = mien::Mien { beak: 0.30, ..mien::MONDAY.looking(-side * 0.4, -0.2) };
        m.on(p, bad);
        p.face.tongue = bad * smooth(2.5, 2.2, t);
        p.face.brow = 0.8 * bad;
        p.head.z += 0.07 * osc(t, 7.0) * hold(t - 1.0, 0.36, 0.05, 0.06);
        p.cheek = p.cheek.map(|x| x * (1.0 - bad) + 0.8 * hold(t - 1.10, 0.30, 0.12, 0.04));
        p.head.y = -side * 0.50 * smooth(1.10, 1.34, t) * smooth(2.9, 2.6, t);
        p.head.x = -0.22 * out;
        p.lean.x = 0.07 * smooth(1.1, 1.34, t) * smooth(1.44, 1.40, t) - 0.10 * out;
        p.beak = p.beak.max(0.95 * out) * smooth(2.9, 2.6, t);
        // And what is it still doing there? It gets a look for that.
        mien::HUFFY.looking(side * 0.9, 0.1).on(p, smooth(2.35, 2.5, t) * smooth(3.5, 3.3, t));
        p.curious = 0.0;
    }
}

impl Act for Bite {
    fn name(&self) -> &'static str {
        NAME
    }
    fn room(&self) -> Room {
        self.carry.room()
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn bites(&self) -> Option<Hold> {
        self.hook
    }
    fn strays(&self) -> bool {
        self.hook.is_some()
    }
    fn mute(&self) -> bool {
        self.hook.is_some()
    }
    /// A click lets it off: that is no pinch.
    fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
        self.hook.is_some()
    }
    fn crown(&self, p: &Pose) -> f32 {
        if self.hook.is_some() { self.carry.crown(p) } else { 2.05 + p.at.y }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t += c.dt;
        let other = c.world.typing || c.world.hush || c.menu || c.means == Means::Touch;
        match self.leg {
            Leg::Aims => {
                let near = arrow(c).filter(|q| {
                    let beak = c.spot + Cam::new(0.0, 0.0, c.unit, TILT).at(Rig::drawn(&c.was, c.soft, TIP));
                    q.distance(beak) < 0.85 * c.unit
                });
                if other || near.is_none() && self.t > 0.2 {
                    return Flow::Done;
                }
                self.aims(c);
                if self.t >= AIMS {
                    self.turn(Leg::Snaps, c);
                }
            }
            Leg::Snaps => {
                let to = arrow(c);
                if self.t > SNAP {
                    self.shuts(c, to);
                    *c.pose = self.from;
                    return Flow::Stay;
                }
                // Right beside it, if it has to be so.
                let to = to.map_or(c.spot - vec2(0.0, 1.1 * c.unit), |q| if self.misses { q + vec2(if q.x < c.spot.x { 0.26 } else { -0.26 }, 0.04) * c.unit } else { q });
                self.snaps(c, to);
            }
            Leg::Hangs => self.hangs(c),
            Leg::Falls(end) => {
                let (there, stood) = (self.carry.stands(), matches!(self.carry.go(c, None), Flow::Done));
                if end == End::Thrown && self.carry.stands() && !there {
                    c.soft.bounce(-1.5);
                    c.sound(Sound::DuangBelly, 0.8, 0.8);
                }
                if stood {
                    // (Further than it walks home from there: then it lives here now.)
                    if c.home.distance(c.spot) > 5.5 * c.unit {
                        *c.home = c.spot;
                    }
                    if other || end == End::Quiet {
                        return Flow::Done;
                    }
                    self.turn(Leg::Ends(end), c);
                }
            }
            Leg::Ends(end) => {
                if other {
                    return Flow::Done;
                }
                return self.ends(c, end);
            }
        }
        Flow::Stay
    }
}
