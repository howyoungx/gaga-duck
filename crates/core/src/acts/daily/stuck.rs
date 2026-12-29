//! They have rubbed its head for a good while and open their hand, and the head stays at it. It is drawn along after the hand like
//! dough, until it comes off with a pop. That was nothing: it looks away. Its tail still wags, and its eyes come back.
use super::{looks_away, pointer, wags, Beat};
use crate::acts::keys::{k, osc};
use crate::acts::react::TALL;
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::lines::Say;
use crate::mien;
use crate::pet::BESIDE;
use crate::rig::{Cam, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, glide, hold, lerp, part, smooth};
use glam::{EulerRot, Quat, Vec2, Vec3};

pub const NAME: &str = "stuck";
/// Rubbed for so many seconds, a head may stick.
pub const RUBBED: f32 = 3.0;

/// How far the head is drawn out at most (duck units).
const FAR: f32 = 0.35;
/// So far it leans after a hand that does not move at all.
const OWN: f32 = 0.20;
/// So far it reaches to that side then, and so far when it falls over. Where there is less room (on a phone, say), its feet slip away to
/// the other side: its head stays at the hand, and all of its face on the screen. Where there is much less, it does not fall over.
const REACH: [f32; 2] = [1.48, 2.06];
const LESS: f32 = 0.20;
/// How long it sticks: until it pops off; until it has leaned so far that it falls over; until it notices that there is no hand.
const HOLDS: [f32; 3] = [0.50, 0.95, 1.12];
/// As long as it sticks, its head goes where their hand goes: it looks where that is going to be after so many seconds more. If that is on
/// its other side, its head comes over there (it swings, and is not there in no time); and then it sticks for so long at least. Whoever
/// waves at it may have it follow for so long, all in all.
const AHEAD: f32 = 0.25;
const COMES: f32 = 0.035;
const STAYS: f32 = 0.42;
const MOST: f32 = 2.4;
/// As long as the hand is no further than this from where it opened it has not stirred; and so far from its middle a side begins (duck
/// units). What is so far away is no hand at all: on glass there is none any more.
const STIRS: f32 = 0.08;
const MIDDLE: f32 = 0.12;
const NOWHERE: f32 = 6.0;
/// The one that comes late: its eye opens, then the other one, and it stands there, caught.
const WAKES: f32 = 0.80;
/// How long it falls, and lies there.
const FALLS: f32 = 0.34;
const LIES: f32 = 2.2;
const GETS_UP: f32 = 0.30;

/// What comes of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// It pops off.
    Pops,
    /// It leans further and further, and falls over.
    Falls,
    /// The hand is gone, and it leans there all the same, and rubs itself at nothing.
    Late,
}
pub const WAYS: [Way; 3] = [Way::Pops, Way::Falls, Way::Late];

pub struct Stuck {
    way: Way,
    /// The spot of its skin that their hand was on, and where that faces.
    at: Vec3,
    out: Vec3,
    /// The side it is drawn to: 1 the right of the picture, -1 the left. And how far over it is to that side by now, which comes after
    /// that in two steps.
    side: f32,
    over: [f32; 2],
    /// It leans so much further than it should by now, because it has more time again, on the other side.
    tips: f32,
    /// Where their hand opened, where it was in the last step, and how fast it goes to the right of the picture. Has it stirred?
    hand: Option<[Vec2; 2]>,
    goes: f32,
    stirs: bool,
    /// When it comes off.
    off: f32,
    /// How far it is drawn out now, as it is seen (y up).
    draw: Vec2,
    yaw: f32,
    began: bool,
    /// How far its feet slip: to the right of the picture, or to the left (less than 0).
    slips: f32,
    /// How much it lies there now.
    lain: f32,
}

impl Stuck {
    /// `at` and `out`: where their fingers were on its head, on the duck at rest; `yaw`: how it stands.
    pub fn new(way: Way, at: Vec3, out: Vec3, yaw: f32) -> Self {
        let side = if at.x < 0.0 { -1.0 } else { 1.0 };
        let off = HOLDS[way as usize];
        Stuck {
            way, at, out, side, over: [side; 2], tips: 0.0, hand: None, goes: 0.0, stirs: false, off,
            draw: Vec2::ZERO, yaw, began: false, slips: 0.0, lain: 0.0,
        }
    }
    /// For the studio: rubbed on this side of its head.
    pub(super) fn seen(way: Way, side: f32) -> Self {
        Stuck::new(way, Vec3::new(0.272 * side, 1.763, 0.290), Vec3::new(0.293 * side, 0.853, 0.432), 0.0)
    }
}

impl Stuck {
    /// Its head stays at the hand: on this side of it.
    fn leans(&mut self, c: &mut Ctx, side: f32) {
        self.side = side;
        // It falls only where there is room for that.
        if self.way == Way::Falls && c.free(side) < REACH[1] - LESS {
            (self.way, self.off) = (Way::Pops, HOLDS[0]);
        }
        let other = self.at.x * side < 0.0;
        if other {
            (self.at.x, self.out.x, self.draw) = (-self.at.x, -self.out.x, Vec2::ZERO);
        }
        c.soft.grab(Region::Head, self.at, self.out);
        if let Some(q) = c.soft.held().filter(|_| other) {
            // What sticks now is the skin of that side, and no finger has pressed a dent into that.
            (q.dent, q.pull.x) = (0.0, Vec3::ZERO);
        }
    }
    /// Which way does their hand go? There its head goes, too, and not the other way.
    fn follows(&mut self, c: &mut Ctx) {
        let hand = pointer(c).filter(|p| p.length() < NOWHERE);
        let first = !std::mem::replace(&mut self.began, true);
        if first {
            // (It may have rubbed it until it was on the other side.)
            let side = hand.filter(|p| p.x.abs() > MIDDLE).map_or(self.side, |p| p.x.signum());
            self.leans(c, side);
            self.over = [side; 2];
        }
        if let Some(p) = hand {
            let [from, was] = self.hand.unwrap_or([p, p]);
            self.hand = Some([from, p]);
            glide(&mut self.goes, (p.x - was.x) / c.dt.max(1e-3), 0.03, c.dt);
            self.stirs |= p.distance(from) > STIRS;
            // (The one that comes late has noticed by then that there is no hand.)
            let ends = if self.way == Way::Late { WAKES } else { MOST - STAYS };
            if self.stirs && c.t < ends && (p.x + AHEAD * self.goes) * self.side < -MIDDLE {
                let was = self.further(c.t);
                self.leans(c, -self.side);
                self.off = self.off.max(c.t + STAYS);
                self.tips += was - self.further(c.t);
            }
        }
        // (The further it leans, the more there is of it to swing.)
        let comes = COMES * (1.0 + self.further(c.t) + self.tips);
        let [soon, over] = &mut self.over;
        glide(soon, self.side, comes, c.dt);
        glide(over, *soon, comes, c.dt);
        glide(&mut self.tips, 0.0, comes, c.dt);
        // Where it reaches to beyond the edge of the screen, its feet slip away under it.
        let reach = REACH[(self.way == Way::Falls) as usize];
        let slips = -self.side * (reach - c.free(self.side)).clamp(0.0, reach - BESIDE);
        if first { self.slips = slips } else { glide(&mut self.slips, slips, COMES, c.dt) }
    }
    /// How much further it leans, 0 to 1, until it falls over.
    fn further(&self, t: f32) -> f32 {
        if self.way == Way::Falls { smooth(0.35, self.off, t).powi(2) } else { 0.0 }
    }
    /// How far it lies down: 0 it stands, 1 it lies on its side. And seconds since it came off.
    fn down(&self, u: f32) -> f32 {
        part(0.0, FALLS, u).powi(2) * smooth(FALLS + LIES + GETS_UP, FALLS + LIES, u)
    }
}

impl Act for Stuck {
    fn name(&self) -> &'static str {
        NAME
    }
    fn room(&self) -> Room {
        TALL
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        if t < self.off {
            self.follows(c);
        }
        let off = self.off;
        let (s, o, hand) = (self.side, self.over[1], pointer(c).filter(|_| self.way != Way::Late));
        // How much it leans over there: more and more, as long as it sticks.
        let on = smooth(0.0, 0.30, t) * lerp(0.75, 1.0, smooth(0.2, HOLDS[self.way as usize], t));
        let u = t - off;
        let falls = self.way == Way::Falls;
        let p = &mut *c.pose;
        p.yaw = self.yaw * smooth(0.5, 0.0, t);
        (p.curious, p.life) = (0.0, 1.0);
        // Happy to the tip of its tail: that never stops.
        wags(p, osc(t, 4.2));
        if u < 0.0 {
            let more = self.further(t) + self.tips;
            // It rubs itself at the hand, and half a stroke more where there is none.
            let rub = if self.way == Way::Late { k!(t; 0 0, 0.30 0, 0.48 1, 0.66 -0.4, 0.78 0) } else { 0.0 };
            p.lean.z = -o * (0.13 * on + 0.10 * more);
            p.hips.x = o * 0.05 * on;
            p.at.x = self.slips * on;
            p.head = Vec3::new(0.05 * on + 0.07 * rub, o * 0.10 * on, -o * (0.30 * on + 0.10 * more + 0.10 * rub));
            p.roll = -o * 0.42 * more;
            p.pivot = 0.0;
            // The foot on the other side comes off the ground.
            for (j, up) in [(-o).max(0.0), o.max(0.0)].into_iter().enumerate() {
                p.foot[j].at.y = (0.05 * on + 0.10 * more) * up;
                p.foot[j].pitch = -0.25 * on * up;
                p.wing[j].raise = lerp(0.10 * on, 0.25 * on + 0.55 * more, up);
            }
            p.squash = 1.0 + 0.03 * on;
            mien::BLISS.put(p);
            if self.way == Way::Late && t > WAKES {
                if t > WAKES + 0.12 {
                    mien::SURPRISED.looking(s * 0.9, 0.3).put(p);
                } else {
                    p.face.eye[(s < 0.0) as usize] = mien::SURPRISED.face.eye[0];
                }
                p.tail = Vec2::ZERO;
            }
            // Drawn after the hand; and if that stays where it is, the head comes to it all the same.
            let spot = Cam::new(0.0, 0.0, 1.0, TILT).at(Rig::place(p, self.at));
            let go = hand.map_or(Vec2::ZERO, |q| q - Vec2::new(spot.x, -spot.y));
            let go = go * (1.0 - smooth(0.9, 1.6, go.length()));
            let own = Vec2::new(s * 0.94, 0.34) * (OWN * on + 0.12 * more + 0.05 * rub);
            let want = (Vec2::new(go.x * (go.x * s > 0.0) as u8 as f32, go.y.max(0.0) * 0.8) + own).clamp_length_max(FAR * smooth(0.0, 0.22, t));
            for (x, to) in [(&mut self.draw.x, want.x), (&mut self.draw.y, want.y)] {
                glide(x, to, 0.045, c.dt);
            }
            let back = Quat::from_euler(EulerRot::YXZ, p.yaw + p.head.y, 0.0, p.roll + p.lean.z + p.head.z).inverse();
            let pull = back * self.draw.extend(0.30 * self.draw.length());
            if let Some(q) = c.soft.held() {
                (q.pull.x, q.reach) = (pull - q.out * q.dent, FAR);
                // It hangs on the hand, and that does not press.
                (q.far, q.led) = (pull.length() / FAR, 1.0);
            }
            return Flow::Stay;
        }
        if c.at(off) {
            // Off it comes.
            c.soft.let_go(Vec3::ZERO);
            c.soft.kick(Node::Tuft, Vec3::new(-s * 3.0, 2.0, 0.0));
            // (Where there was no hand, nothing pops.)
            c.sound(if self.way == Way::Late { Sound::Whisper } else { Sound::Pop }, if self.way == Way::Late { 1.1 } else { 0.8 }, 0.8);
        }
        if falls {
            return self.lies(c, u);
        }
        self.over(c, u);
        if u < 2.05 { Flow::Stay } else { Flow::Done }
    }
    /// Its own shadow lies under its feet; the rest of it lies beside that.
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let mid = cam.at(Vec3::new(self.side * 0.42 + self.slips, 0.0, 0.0));
        crate::fx::shade(c, body, mid, Vec2::new(0.95, 0.155) * cam.unit, 0.24 * self.lain);
    }
}

impl Stuck {
    /// It has come off: it swings back to the other side, is startled, and then it was nothing.
    fn over(&self, c: &mut Ctx, u: f32) {
        let s = self.side;
        let p = &mut *c.pose;
        let swing = k!(u; 0 1, 0.12 -0.55, 0.26 0.22, 0.42 0);
        // (It turns away in a hop, and in that it gets back to its place.)
        p.at.x = self.slips * smooth(0.50, 0.35, u);
        p.lean.z -= s * 0.13 * swing;
        p.head.z -= s * 0.30 * swing;
        p.squash += 0.07 * bump(part(0.0, 0.22, u)) - 0.05 * bump(part(0.18, 0.42, u));
        for w in &mut p.wing {
            w.raise += 0.55 * hold(u, 0.34, 0.06, 0.24);
        }
        if u < 1.0 {
            mien::SURPRISED.looking(s * 0.7, 0.4).put(p);
        }
        looks_away(c, Beat { t: u - 0.34, side: s, says: Some(Say::Stuck), len: 1.70 });
    }
    /// It lies on its side, just as it leaned there, and is as happy as before. Then it notices.
    fn lies(&mut self, c: &mut Ctx, u: f32) -> Flow {
        let s = self.side;
        let up = FALLS + LIES;
        let down = self.down(u);
        self.lain = down;
        let p = &mut *c.pose;
        p.roll = -s * lerp(0.42, 1.42, down) * smooth(up + GETS_UP, up, u);
        // Its feet slip away under it, and it lies on its side: so high its middle is then.
        p.at = Vec2::new(self.slips * smooth(up + GETS_UP, up, u) - s * 0.62 * down, 0.62 * down + 0.22 * bump(part(up, up + GETS_UP, u)));
        p.head = Vec3::new(0.0, s * 0.10, -s * lerp(0.40, 0.05, down)) * smooth(up + GETS_UP, up, u);
        // It has leaned over that far already, on one foot, and that is where it falls from.
        let leans = if u < FALLS { 1.0 - down } else { 0.0 };
        (p.lean.z, p.hips.x, p.head.x) = (-s * 0.23 * leans, s * 0.05 * leans, 0.05 * leans);
        let kick = osc(u, 2.4) * smooth(FALLS + 0.7, FALLS + 0.9, u) * smooth(up, up - 0.3, u);
        let far = (s > 0.0) as usize;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let off = if i == far { leans } else { 0.0 };
            (f.at.y, f.pitch) = (0.15 * off, -0.35 * down - 0.25 * off + 0.25 * kick * [1.0, -1.0][i]);
        }
        p.wing[far].raise = 0.80 * (down + leans) + 0.10 * kick;
        p.wing[1 - far].raise = 0.10 * leans;
        p.squash = 1.0 + 0.03 * leans - 0.08 * bump(part(FALLS, FALLS + 0.30, u));
        if u < up + GETS_UP + 0.5 {
            mien::BLISS.put(p);
        }
        if u < FALLS {
            mien::SURPRISED.looking(s * 0.8, 0.0).on(p, smooth(0.05, 0.12, u));
        } else if u > FALLS + 1.35 && u < up + GETS_UP + 0.5 {
            // Oh. Is that where it is?
            mien::SURPRISED.looking(0.0, 0.3).on(p, smooth(FALLS + 1.35, FALLS + 1.42, u));
        }
        if c.at(self.off + FALLS) {
            c.soft.bounce(-2.4);
            c.soft.kick(Node::Belly, Vec3::new(s * 1.5, -1.5, 0.0));
            c.sound(Sound::Thud, 1.05, 0.6);
            let far = Vec2::new(s * 0.9, 0.1);
            c.fx.pop(Bit::Puff, far, c.rng);
        }
        if u > up {
            let v = u - up;
            if v > GETS_UP {
                looks_away(c, Beat { t: v - GETS_UP, side: s, says: Some(Say::Stuck), len: 1.70 });
            }
            if c.at(self.off + up) {
                c.sound(Sound::Ga, 1.15, 0.6);
            }
            if c.at(self.off + up + GETS_UP) {
                c.soft.bounce(-1.6);
                c.sound(Sound::Step, 1.0, 0.6);
            }
            if v > GETS_UP + 1.70 {
                return Flow::Done;
            }
        }
        Flow::Stay
    }
}
