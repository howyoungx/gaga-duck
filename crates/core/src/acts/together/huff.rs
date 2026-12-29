//! Poked in the middle of something. The spot gives as ever; then it shows them what it thinks of that, for one second it does nothing, and
//! then it goes on, as if they were not there. There are six ways to show it, and they take turns. When they do that for the third time it
//! cannot help laughing. Of all that companions like it do, people praise this most.
//!
//! It knows nothing of the scene it is laid over, and has to look right all the same: with things in its wings, with something on its head,
//! lying down. So every way only adds to the pose, and what does not go together with how it is just then is left out (`suits`).
use crate::acts::keys::{keys, osc};
use crate::acts::{Act, Ctx, Flow};
use crate::face::{Eye, Face};
use crate::mien;
use crate::pose::{Pose, LIMP};
use crate::props::food::Food;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, hold, lerp, part, smooth};
use glam::{Affine3A, Vec2, Vec3};

/// How long it shows them, and how long it laughs; and how soon after the last one a poke is one more of them.
const LOOKS: f32 = 1.0;
const LAUGHS: f32 = 1.2;
const AGAIN: f32 = 8.0;
/// Every third time.
const TICKLES: u32 = 3;
/// All together it does not stand still for longer in one round: whoever pokes it on and on gets to see how it ends, too.
const MOST: f32 = 8.0;
/// It takes so long to get back to what it does; and if they poke it in the middle of this, to get out of that.
const BACK: f32 = 0.2;
const DROPS: f32 = 0.14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// Looks at them askance, its cheeks full of air.
    Askance,
    /// The poke has thrown its curl over its eyes. It blows it back where it belongs, and is not in a hurry.
    Blows,
    /// Turns its shoulder on them, and what it has in its wings goes to the far side.
    Keeps,
    /// Shuts both eyes tight, holds its breath and makes itself small: whoever sees nobody is not seen. Then one eye has to know
    /// whether that has worked.
    Hides,
    /// One long sigh. Afterwards it is lower than before.
    Sighs,
    /// Turns its back on them, and its tail gives them a slap.
    Slaps,
}
pub const WAYS: [(&str, Way); 6] = [
    ("askance", Way::Askance), ("blows", Way::Blows), ("keeps", Way::Keeps),
    ("hides", Way::Hides), ("sighs", Way::Sighs), ("slaps", Way::Slaps),
];

/// One of them, so many seconds after it began, and the side (1: the right of the picture) on which people are.
#[derive(Clone, Copy)]
struct Now {
    way: Way,
    t: f32,
    side: f32,
}

pub struct Huff {
    now: Now,
    /// What the last poke has cut short.
    was: Option<Now>,
    /// How often they have poked it in a row; and how long it has stood still for that so far, in this round.
    n: u32,
    spent: f32,
    /// People do not like it cheeky, or it has no heart for that.
    meek: bool,
    /// For the scene to say: it sits in something, or things stand around it, and it does not turn round here.
    pub still: bool,
    /// For the studio and for tests: always this one.
    pub only: Option<Way>,
}

impl Default for Huff {
    fn default() -> Self {
        Huff { now: Now { way: Way::Askance, t: 99.0, side: 1.0 }, was: None, n: 0, spent: 0.0, meek: false, still: false, only: None }
    }
}

impl Huff {
    /// In every step.
    pub fn step(&mut self, c: &mut Ctx) {
        if self.stops() {
            self.spent += c.dt;
        }
        let before = self.now.t;
        self.now.t += c.dt;
        let Some((spot, _)) = c.poke else {
            self.heard(c, before);
            return;
        };
        self.was = Some(self.now).filter(|_| self.now.t < self.secs() + BACK && !self.laughs());
        self.n = if self.now.t < AGAIN { self.n + 1 } else { 1 };
        self.meek = c.settings.sass == 0 || c.mood.level < 20.0;
        // (On glass there is no pointer: then they are where they have poked it.)
        let there = match spot {
            Region::CheekL | Region::WingL | Region::FootL => 1.0,
            Region::CheekR | Region::WingR | Region::FootR => -1.0,
            _ => self.now.side,
        };
        let side = c.hand.pointer.map_or(there, |p| if p.x < c.spot.x { -1.0 } else { 1.0 });
        self.now = Now { way: Way::Askance, t: 0.0, side };
        if self.laughs() {
            c.sound(Sound::Chuckle, 1.1, 0.7);
        } else if let Some(way) = self.only {
            self.now.way = way;
        } else if !self.meek {
            // (All of them come out of the bag once before one comes again, and some always suit.)
            loop {
                self.now.way = WAYS[c.bags.draw("huff", WAYS.len(), c.rng)].1;
                if self.suits(c) {
                    break;
                }
            }
        }
    }
    /// Does it go together with what it holds, and with how it stands or lies there?
    fn suits(&self, c: &Ctx) -> bool {
        let p = &c.plain;
        let up = p.pitch.abs() < 0.5 && p.roll.abs() < 0.5;
        let holds = c.skin.rig.reach.each_ref().map(|r| r.grip > 0.05);
        match self.now.way {
            Way::Askance | Way::Blows | Way::Hides | Way::Sighs => true,
            Way::Keeps => holds[0] || holds[1],
            Way::Slaps => up && !holds[0] && !holds[1] && !self.still,
        }
    }
    fn laughs(&self) -> bool {
        self.n % TICKLES == 0
    }
    fn secs(&self) -> f32 {
        if self.n == 0 || self.meek && !self.laughs() { 0.0 } else if self.laughs() { LAUGHS } else { LOOKS }
    }
    /// It has stopped for that: its own time stands still.
    pub fn stops(&self) -> bool {
        self.now.t < self.secs() && self.spent < MOST
    }
    /// Nobody sees its face just now: it goes on at once.
    pub fn drops(&mut self) {
        self.now.t = self.now.t.max(LOOKS + LAUGHS);
    }
    /// How much of it there is.
    fn k(&self) -> f32 {
        let secs = self.secs();
        if secs == 0.0 { 0.0 } else { hold(self.now.t, secs + BACK, 0.10, 0.22) }
    }
    /// What it has in its wings goes so far to the right of the picture with that, to the side on which people are not: for the scene, which
    /// alone knows where that is, to be asked after `step`. If the scene does not ask, that stays there, and it only turns its shoulder on
    /// them.
    pub fn aside(&self) -> f32 {
        if self.now.way == Way::Keeps && !self.laughs() { -0.24 * self.now.side * self.k() } else { 0.0 }
    }
    /// What is heard of it, and what flies.
    fn heard(&self, c: &mut Ctx, was: f32) {
        if self.secs() != LOOKS {
            return;
        }
        let t = self.now.t;
        let beak = c.skin.rig.hook(Hook::Beak);
        let mouth = Vec3::from(beak.translation).truncate();
        let at = |x: f32| was < x && t >= x;
        match self.now.way {
            Way::Blows => {
                if at(PUFF) {
                    c.sound(Sound::Puff, 1.7, 0.45);
                }
                // Straight up its forehead, between its eyes, to where its curl grows: there it is gone.
                let up = Vec3::from(c.skin.rig.hook(Hook::Crown).translation).truncate() - mouth;
                for late in [0.0, 0.09] {
                    if at(PUFF + late) {
                        c.fx.blow(mouth + up * 0.12, up * 4.2, 0.40 - late, c.rng);
                    }
                }
                if at(PUFF + LANDS) {
                    c.soft.kick(Node::Tuft, Vec3::new(-2.5, 1.0, 0.0));
                }
            }
            Way::Sighs if at(0.30) => {
                c.sound(Sound::Sigh, 1.0, 0.7);
                // Out beside its beak, on the side where people are not, and down: its face sinks as well, and that must not get into its
                // eyes. (Lying on its side it breathes up, and not into the ground.)
                let [out, up] = [Vec3::X, Vec3::Y].map(|v| beak.transform_vector3(v).truncate());
                let out = out * if out.y * self.now.side > 0.5 { self.now.side } else { -self.now.side };
                c.fx.blow(mouth + out * 0.36 - up * 0.12, out * 1.9 - up * 0.45, 0.70, c.rng);
            }
            Way::Slaps => {
                if at(SLAP) || at(SLAP + ONCE_MORE) {
                    c.sound(Sound::Flap, 1.4, 0.5);
                    c.soft.kick(Node::Tail, Vec3::new(0.0, -3.0, 0.0));
                    c.soft.kick(Node::Butt, Vec3::new(0.0, -0.8, 0.0));
                }
            }
            _ => {}
        }
    }
    /// Last of all in a step: laid over whatever it does.
    pub fn wear(&self, p: &mut Pose) {
        // What was cut short goes back from where it was.
        if let Some(w) = self.was.filter(|_| self.now.t < DROPS) {
            w.lay(p, hold(w.t, LOOKS + BACK, 0.10, 0.22) * (1.0 - smooth(0.0, DROPS, self.now.t)));
        }
        let k = self.k();
        if k == 0.0 {
            return;
        }
        if self.laughs() {
            mien::LAUGH.on(p, k);
            p.squash += 0.035 * osc(self.now.t, 5.5) * k;
            p.wing.iter_mut().for_each(|w| w.raise += 0.20 * k);
        } else {
            self.now.lay(p, k);
        }
    }
}

/// It blows, and so much later that is at its curl. Its tail comes down, and once more so much later. Meanwhile an eye has a look, from here
/// to there.
const PUFF: f32 = 0.52;
const LANDS: f32 = 0.11;
const SLAP: f32 = 0.42;
const ONCE_MORE: f32 = 0.24;
const PEEKS: [f32; 2] = [0.46, 0.84];

impl Now {
    /// `k` of it is laid over the pose.
    fn lay(self, p: &mut Pose, k: f32) {
        let Now { way, t, side: s } = self;
        let near = (s < 0.0) as usize;
        match way {
            // Its head stays with what it does; only its eyes come over, and its cheeks swell a little.
            Way::Askance => {
                mien::HUFFY.strong(0.8).looking(s, 0.15).on(p, k);
                p.head.y += 0.22 * s * k;
                p.head.z -= 0.05 * s * k;
                p.squash -= 0.02 * k;
            }
            Way::Blows => {
                // It looks up at it, breathes in, and: pff.
                let full = smooth(0.14, PUFF - 0.06, t) * smooth(PUFF + 0.08, PUFF, t);
                let out = hold(t - PUFF, 0.22, 0.03, 0.10);
                let there = smooth(PUFF + 0.28, PUFF + 0.34, t);
                let mut m = mien::HUFFY.strong(0.75).looking(lerp(0.0, s, there), lerp(0.95, 0.10, there));
                (m.cheek, m.beak) = ([0.25 + 0.75 * full; 2], 0.16 * out);
                m.face = Face { cross: 0.8 * (1.0 - there), purse: lerp(0.5, 1.0, out.max(full)), smile: lerp(-0.4, 0.3, there), ..m.face };
                m.on(p, k);
                let lies = 1.0 - back_out(part(PUFF + LANDS, PUFF + LANDS + 0.22, t));
                p.tuft = p.tuft.lerp(LIMP, k * smooth(0.0, 0.10, t) * lies);
                p.head.x += (0.05 - 0.07 * full + 0.16 * out) * k;
                p.head.y += 0.12 * s * there * k;
                p.squash += (0.02 * full - 0.03 * out) * k;
            }
            Way::Keeps => {
                mien::HUFFY.looking(s, 0.10).on(p, k);
                // From the feet up: they stay where they are.
                p.lean += Vec3::new(0.0, -s * 0.42, s * 0.09) * k;
                p.hips.x -= s * 0.05 * k;
                p.head += Vec3::new(0.02, s * 0.62, -s * 0.06) * k;
                p.wing[near].raise += 0.18 * k;
                p.squash -= 0.03 * k;
            }
            Way::Hides => {
                // As small as it gets, and not a breath. And? They are still there. Once more!
                let peeks = smooth(PEEKS[0], PEEKS[0] + 0.07, t) * smooth(PEEKS[1], PEEKS[1] - 0.07, t);
                let mut m = mien::HUFFY.looking(s, 0.25);
                (m.face.eye, m.face.blush) = ([Eye::SQUEEZE; 2], 1.2);
                m.face.eye[near] = Eye::SQUEEZE.mix(mien::CURIOUS.face.eye[0], peeks);
                m.on(p, k);
                let shut = 1.0 - peeks;
                p.head += Vec3::new(-0.10 * shut, s * (0.05 * peeks - 0.12 * shut), 0.012 * osc(t, 12.0) * shut) * k;
                p.crane.y -= (0.11 - 0.05 * peeks) * k;
                p.squash -= (0.08 - 0.03 * peeks) * k;
                p.wing.iter_mut().for_each(|w| w.raise += 0.16 * shut * k);
            }
            Way::Sighs => {
                let sinks = smooth(0.24, 0.80, t);
                mien::MONDAY.looking(0.35 * s, 1.0).on(p, k);
                p.beak = lerp(p.beak, 0.16, bump(part(0.24, 0.86, t)) * k);
                p.squash += (0.035 * smooth(0.0, 0.22, t) - 0.135 * sinks) * k;
                p.head.x += (0.10 * smooth(0.0, 0.22, t) - 0.24 * sinks) * k;
                p.wing.iter_mut().for_each(|w| w.raise += (0.16 * smooth(0.0, 0.22, t) - 0.16 * sinks) * k);
            }
            Way::Slaps => {
                mien::HUFFY.looking(-s * 0.8, 0.35).on(p, k);
                p.yaw = lerp(p.yaw, -s * 1.42, k);
                p.head += Vec3::new(0.10, s * 0.60, 0.0) * k;
                p.at.y += 0.07 * bump(part(0.0, 0.18, t)) * k;
                // Up it goes, and down it comes: that was for them. And once more.
                let e = ONCE_MORE;
                p.tail.y = lerp(p.tail.y, keys(t, &[(0.12, 0.2), (SLAP - 0.08, 1.10), (SLAP, -0.25), (SLAP + e - 0.08, 0.95), (SLAP + e, -0.20), (SLAP + e + 0.14, 0.35)]), k);
                let hit = |at: f32| bump(part(at - 0.05, at + 0.12, t));
                p.hips.z -= 0.05 * (hit(SLAP) + hit(SLAP + e)) * k;
                p.wing[near].swing += 0.35 * k;
            }
        }
        // For this moment it neither blinks nor looks after the pointer.
        p.curious *= 1.0 - k;
        p.life *= 1.0 - 0.9 * k;
    }
}

/// For the studio and for tests: it stands there, or lies on its side, with a corn cob in its wings or with nothing, and waits for somebody
/// to poke it.
#[derive(Default)]
pub struct Shown {
    huff: Huff,
    holds: bool,
    lies: bool,
}
impl Shown {
    /// "slaps", "keeps,holds", "sighs,lies"; without a name they take turns.
    pub fn new(with: &str) -> Option<Shown> {
        let mut s = Shown::default();
        for w in with.split(',').filter(|w| !w.is_empty()) {
            match w {
                "holds" => s.holds = true,
                "lies" => s.lies = true,
                _ => s.huff.only = Some(WAYS.iter().find(|q| q.0 == w)?.1),
            }
        }
        Some(s)
    }
    fn cob(&self) -> Vec3 {
        Vec3::new(self.huff.aside(), 0.62, 0.80)
    }
}
impl Act for Shown {
    fn name(&self) -> &'static str {
        "huff"
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.huff.step(c);
        if self.lies {
            (c.pose.roll, c.pose.at) = (-1.42, Vec2::new(-0.62, 0.62));
        }
        self.huff.wear(c.pose);
        Flow::Stay
    }
    fn reach(&self) -> [Reach; 2] {
        [1.0, -1.0].map(|s| {
            let to = self.cob() + Vec3::new(0.20 * s, 0.0, -0.05);
            Reach { to, along: Vec3::new(-0.6 * s, 0.3, 0.6), out: Vec3::new(0.7 * s, 0.0, 0.7), round: 0.3, grip: self.holds as u8 as f32 }
        })
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.holds {
            let cob = Food::new(0);
            cob.draw(rig, &Affine3A::from_translation(self.cob()), cob.after(0), cam);
        }
    }
}
