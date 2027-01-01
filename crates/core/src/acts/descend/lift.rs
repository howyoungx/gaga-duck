//! By lift. It presses a button that is not there, and there is a lift: it gets in, turns round, looks at the number, taps its foot, and
//! hums what lifts hum. Half way down the door opens for somebody who does not get in. At the bottom it walks out like a gentleman, and
//! the door shuts on its behind.
//!
//! The lift stands where it stands, and the duck walks: `cab` is how far that is from its feet.
use super::{thud, Air, Says, Way};
use crate::acts::keys::{k, osc};
use crate::acts::{Ctx, Room};
use crate::fx::Bit;
use crate::mien;
use crate::pose::Pose;
use crate::props::food::Food;
use crate::props::lift::{self, Look, BARS, DEEP, HIGH};
use crate::reach::Reach;
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};

const SAYS: Says = [
    ("descend.lift.go", &["一楼，谢谢。", "我叫的。很合理。", "满员了，你走楼梯。", "别说话，坐电梯呢。", "看数字，别看我。", "这首歌，是我写的。"]),
    ("descend.lift.mid", &["……不上？那关了。", "谁按的？站出来。", "满了，等下一趟。", "先下后上，懂吗。", "不上别乱按。"]),
    ("descend.lift.down", &["我没卡住。它舍不得我。", "这门，不懂礼貌。", "屁股是故意慢半拍。", "差评。门太热情。", "到了。别问屁股。", "投诉！算了，走吧。"]),
];

/// It presses, the lift comes, opens, it walks there and in, turns round, and off they go.
const PRESS: f32 = 0.24;
const OPENS: f32 = 0.50;
const WALKS: [f32; 2] = [0.62, 1.14];
const TURNS: [f32; 2] = [1.06, 1.34];
const GOES: f32 = 1.42;
/// So far beside it the lift stands, and so far behind it: nobody gets in through the wall.
const BESIDE: f32 = 1.45;
const BEHIND: f32 = 1.35;
/// The stop on the way.
const HALF: f32 = 0.52;
const STOPS: f32 = 1.14;
/// It is poked: it falls for so long, and hangs for so long.
const FALLS: f32 = 0.27;
const HANGS: f32 = 1.05;
/// At the bottom: the door opens, it walks out, the door shuts on it, it pulls twice, is free, and the lift is gone.
const OUT: [f32; 2] = [0.36, 0.84];
const BITES: f32 = 0.82;
const PULLS: [f32; 2] = [1.10, 1.44];
const FREE: f32 = 1.76;
const GONE: f32 = 2.02;
const OVER: f32 = 2.95;
/// So far from the middle of the lift its behind is right between the doors; and that way it goes then (from the front, radians).
const STUCK: f32 = 1.42;
const AWAY: f32 = 0.98;

/// What it hums, in half tones; 99: it breathes. It has made that up by itself.
const TUNE: [i8; 16] = [0, 99, 4, 7, 99, 9, 7, 4, 99, 5, 2, 99, 7, -1, 0, 99];
const NOTE: f32 = 0.165;

#[derive(Clone, Copy, PartialEq, Default)]
enum Turn {
    #[default]
    Calls,
    Rides,
    Stops,
}

#[derive(Default)]
pub struct Lift {
    turn: Turn,
    /// Seconds in this turn; since it was poked; and since the bell has rung.
    t: f32,
    jolt: Option<f32>,
    bell: f32,
    /// Seconds of its song.
    song: f32,
    stopped: bool,
    /// How far the lift is to its right, and behind it; how far that is turned to the right, and tipped over; its size.
    cab: Vec2,
    turned: f32,
    tipped: f32,
    size: f32,
    side: f32,
    /// How far it has to walk there.
    far: f32,
    shut: f32,
    lit: f32,
    bars: u8,
    floor: u8,
    /// Who stands outside there (the number of a food; 2: nobody), and how much of that is there.
    guest: usize,
    there: f32,
}

/// Both wings so far up, and to the front; as much as `k` says.
#[inline(never)]
#[optimize(size)]
fn wings(p: &mut Pose, raise: f32, swing: f32, k: f32) {
    for w in &mut p.wing {
        (w.raise, w.swing, w.twist) = (lerp(w.raise, raise, k), lerp(w.swing, swing, k), w.twist * (1.0 - k));
    }
}

impl Lift {
    #[optimize(size)]
    fn goes(&mut self, turn: Turn, a: &mut Air) {
        (self.turn, self.t) = (turn, 0.0);
        a.blend(0.12);
    }
    #[optimize(size)]
    fn rings(&mut self, c: &mut Ctx) {
        self.bell = 0.0;
        c.sound(Sound::Ding, 1.25, 0.6);
    }
    #[inline(never)]
    #[optimize(size)]
    /// One foot before the other. `k`: how much.
    fn steps(c: &mut Ctx, t: f32, k: f32) {
        let pace = 4.2;
        if k > 0.5 && (t * 2.0 * pace).floor() > ((t - c.dt) * 2.0 * pace).floor() {
            c.sound(Sound::Step, 1.1, 0.4);
        }
        let p = &mut *c.pose;
        for (i, f) in p.foot.iter_mut().enumerate() {
            let s = osc(t + i as f32 * 0.5 / pace, pace);
            f.at += vec3(0.0, 0.10 * s.max(0.0), 0.10 * osc(t + (i as f32 * 0.5 - 0.25) / pace, pace)) * k;
            f.pitch += 0.35 * s * k;
        }
        p.roll += 0.07 * osc(t, pace) * k;
        p.squash += 0.03 * osc(t, 2.0 * pace) * k;
    }
    #[inline(never)]
    #[optimize(size)]
    /// Everybody's face in a lift.
    fn waits(&self, p: &mut Pose) {
        // (Now and then it looks whether anybody looks.)
        let aside = self.side * hold((self.song % 1.5) - 0.70, 0.34, 0.06, 0.06);
        mien::SPEECHLESS.mix(&mien::RESIGNED, 0.35).looking(0.9 * aside, lerp(1.0, 0.0, aside.abs())).put(p);
        p.face.eye.iter_mut().for_each(|e| e.upper = lerp(0.62, 0.30, aside.abs()));
        p.head.x = 0.16;
        p.face.purse = 0.5;
        // Its wings are before its belly: so nobody has to know where else to put them.
        wings(p, 0.24, 0.9, 1.0);
    }
}

impl Way for Lift {
    #[optimize(size)]
    fn room(&self) -> Room {
        // (Wider on the side where it stands beside the duck.)
        let [left, right] = [-1.0, 1.0].map(|s| if self.side == s { 2.75 } else { 1.72 });
        Room { left, right, up: HIGH + 0.55, down: 0.5 }
    }
    fn crown(&self) -> f32 {
        if self.size > 0.2 { HIGH } else { 2.05 }
    }
    #[optimize(size)]
    fn begin(&mut self, c: &mut Ctx, a: &mut Air) {
        self.side = a.side;
        self.far = a.free[(a.side > 0.0) as usize].min(BESIDE);
        self.cab = vec2(self.far * a.side, BEHIND);
        (self.shut, self.lit, self.bars, self.floor, self.bell) = (1.0, 1.0, BARS[9], 9, 9.0);
        self.guest = c.bags.draw("descend.lift.guest", 3, c.rng);
    }

    #[optimize(size)]
    fn steer(&mut self, c: &mut Ctx, a: &mut Air) {
        let (dt, was) = (c.dt, self.t);
        self.t += dt;
        self.bell += dt;
        let t = self.t;
        let at = |x: f32| t >= x && was < x;
        a.v.x = 0.0;
        match self.turn {
            Turn::Calls => {
                glide(&mut a.v.y, 0.0, 0.05, dt);
                if at(PRESS) {
                    c.sound(Sound::Switch, 1.2, 0.6);
                    c.fx.pop(Bit::Star, vec2(1.15 * self.side, a.up() + 1.2), c.rng);
                    self.rings(c);
                }
                if at(PRESS + 0.06) {
                    c.sound(Sound::Pop, 0.9, 0.5);
                }
                if at(OPENS) || at(TURNS[1] - 0.12) {
                    c.sound(Sound::Slide, 1.3, 0.35);
                }
                self.size = back_out(part(PRESS + 0.06, OPENS, t));
                self.shut = smooth(OPENS + 0.20, OPENS, t) + back_out(part(TURNS[1] - 0.12, GOES + 0.02, t));
                let way = |t: f32| smooth(WALKS[0], WALKS[1], t);
                a.v.x = (way(t) - way(was)) * self.far * a.side / dt.max(1e-4);
                self.cab.y = BEHIND * smooth(WALKS[1] + 0.03, lerp(WALKS[0], WALKS[1], 0.45), t);
                if t >= GOES {
                    c.soft.bounce(2.6);
                    c.sound(Sound::Stretch, 0.8, 0.8);
                    self.goes(Turn::Rides, a);
                    a.tells(c, &SAYS, 0);
                }
            }
            Turn::Rides => {
                glide(&mut self.cab.x, 0.0, 0.05, dt);
                (self.cab.y, self.shut, self.size) = (0.0, 1.0, 1.0);
                let mid = if self.stopped { 0.0 } else { a.high * (1.0 - HALF) };
                let cruise = a.high * 0.5 / (a.high / 5.5).clamp(0.85, 1.15) * if a.low { 0.8 } else { 1.0 };
                if let Some(j) = self.jolt {
                    let now = j + dt;
                    self.jolt = (now < HANGS).then_some(now);
                    // Two floors, as long as there are two.
                    let deep = (a.high * 0.25).min(a.h - 0.3).max(0.0);
                    if j < FALLS {
                        a.v.y = a.v.y.min(-deep.min(1.9) / (FALLS - j).max(0.05)).max(-7.5);
                    } else {
                        a.v.y = 0.0;
                    }
                    if j < FALLS && now >= FALLS {
                        a.v.y = 0.0;
                        c.sound(Sound::Bonk, 0.7, 0.9);
                        c.sound(Sound::Thud, 0.9, 0.7);
                        c.sound(Sound::DuangBelly, 0.95, 0.7);
                        c.soft.bounce(-3.0);
                    }
                    if (now * 14.0).floor() > (j * 14.0).floor() {
                        // (Any number, and some that are none.)
                        self.bars = (c.rng.next() % 128) as u8;
                        self.lit = c.rng.range(0.0, 0.9);
                        c.sound(Sound::Tick, 1.3 + 0.5 * self.lit, 0.25);
                    }
                    if self.jolt.is_none() {
                        a.blend(0.16);
                        self.rings(c);
                    }
                } else {
                    self.lit = 1.0;
                    let v = -cruise.min(7.0 * (a.h - mid) + 0.35);
                    if v > -cruise { a.v.y = a.v.y.max(v) }
                    glide(&mut a.v.y, v, 0.07, dt);
                    self.floor = (1.0 + (a.h / a.high * 8.0 - 0.1).ceil()).clamp(1.0, 9.0) as u8;
                    let bars = BARS[self.floor as usize];
                    if bars != self.bars {
                        self.bars = bars;
                        c.sound(Sound::Tick, 0.9, 0.3);
                    }
                    // La, la.
                    let n = (self.song / NOTE) as usize;
                    self.song += dt;
                    let note = TUNE[n % TUNE.len()];
                    if n < (self.song / NOTE) as usize && note < 99 && !a.low {
                        c.cues.push(Cue::sung(Sound::Muffled, 1.2 * (note as f32 / 12.0).exp2(), 0.55));
                        if n % 4 == 2 {
                            c.fx.pop(Bit::Note, vec2(-1.25 * self.side, a.up() + 1.5), c.rng);
                        }
                    }
                    if a.h <= mid && !self.stopped {
                        self.stopped = true;
                        a.v.y = 0.0;
                        c.soft.bounce(-3.2);
                        self.rings(c);
                        self.goes(Turn::Stops, a);
                    }
                }
            }
            Turn::Stops => {
                a.v.y = 0.0;
                self.shut = smooth(0.28, 0.12, t) + back_out(part(0.88, 1.06, t));
                self.there = if self.guest < 2 { back_out(part(0.26, 0.42, t)) * smooth(0.92, 0.80, t) } else { 0.0 };
                if at(0.12) || at(0.88) {
                    c.sound(Sound::Slide, 1.3, 0.35);
                }
                if at(0.28) && self.guest < 2 {
                    c.sound(Sound::Squeak, 1.4, 0.35);
                }
                if at(0.40) {
                    a.tells(c, &SAYS, 1);
                }
                if t >= STOPS {
                    c.soft.bounce(2.6);
                    c.sound(Sound::Stretch, 0.8, 0.8);
                    self.goes(Turn::Rides, a);
                }
            }
        }
    }

    #[optimize(size)]
    fn pose(&mut self, c: &mut Ctx, a: &mut Air) {
        let (t, side) = (self.t, self.side);
        self.cab.x -= a.v.x * c.dt;
        (c.pose.life, c.pose.curious) = (0.25, 0.0);
        match self.turn {
            Turn::Calls => {
                let (walks, turns) = (hold(t - WALKS[0], WALKS[1] - WALKS[0], 0.08, 0.08), smooth(TURNS[0], TURNS[1], t));
                Self::steps(c, t, walks);
                let p = &mut *c.pose;
                // It looks for the button, presses, and waits, without a doubt.
                let press = bump(part(PRESS - 0.10, PRESS + 0.10, t));
                p.yaw = side * (0.35 * smooth(0.0, 0.12, t) + 1.15 * smooth(WALKS[0] - 0.08, WALKS[0] + 0.08, t) + 1.05 * smooth(0.90, 1.06, t)) * (1.0 - turns);
                p.lean.z = -0.07 * side * press;
                p.squash += 0.05 * bump(part(PRESS + 0.06, OPENS, t)) - 0.04 * press;
                p.foot.iter_mut().for_each(|f| f.pitch -= 0.35 * smooth(WALKS[0], WALKS[0] - 0.12, t));
                mien::CALM.looking(0.8 * side * smooth(WALKS[0], WALKS[0] - 0.1, t), -0.1).put(p);
                p.face.eye.iter_mut().for_each(|e| e.upper = 0.55);
                p.tail.x = 0.25 * osc(t, 4.2) * walks;
                let mut still = *p;
                self.waits(&mut still);
                (still.yaw, still.squash) = (p.yaw, p.squash);
                *p = p.mix(&still, turns);
            }
            Turn::Rides => {
                let p = &mut *c.pose;
                self.waits(p);
                // As the floor goes from under it it gets long; as that comes back it gets flat.
                p.squash = 1.0 + k!(t; 0 0.02, 0.12 0.13, 0.34 0.02, 0.5 0.04) - 0.04 * smooth(-1.5, -0.5, a.v.y) * smooth(0.4, 0.5, t);
                p.crane.y = k!(t; 0 0, 0.14 0.05, 0.4 0);
                p.foot.iter_mut().for_each(|f| f.at.y = k!(t; 0 0, 0.12 0.07, 0.30 0));
                // Its foot has the time.
                let tap = osc(self.song, 0.5 / NOTE).max(0.0);
                let i = (side < 0.0) as usize;
                p.foot[i].pitch = 0.75 * tap;
                p.foot[i].yaw = 0.25;
                p.head.z = 0.025 * osc(self.song, 0.25 / NOTE);
                if let Some(j) = self.jolt {
                    // Only its eyes are left over the edge of the door, and it holds on to that.
                    let (drops, clings) = (smooth(0.0, 0.05, j) * smooth(FALLS + 0.03, FALLS, j), smooth(FALLS, FALLS + 0.05, j));
                    mien::STARTLED.looking(0.5 * osc(j, 3.0) * clings, lerp(1.0, 0.4, clings)).put(p);
                    p.squash = 1.0 + 0.17 * drops - 0.20 * clings + 0.10 * clings * bump(part(FALLS + 0.05, FALLS + 0.22, j));
                    p.hips.z = -0.10 * clings;
                    // (The doors give a little.)
                    self.cab.y = -0.14 * clings * smooth(HANGS, HANGS - 0.15, j);
                    p.lean.x = 0.10 * clings;
                    p.head.x = 0.05;
                    p.head.y = 0.35 * osc(j - FALLS, 2.6) * clings;
                    p.at.x = 0.02 * osc(j, 15.0) * smooth(HANGS, FALLS, j);
                    p.foot.iter_mut().for_each(|f| (f.at.y, f.pitch) = (0.16 * drops, -0.5 * drops));
                    wings(p, lerp(0.45, 0.2, clings), 0.3, 1.0);
                }
            }
            Turn::Stops => {
                let p = &mut *c.pose;
                self.waits(p);
                p.squash = k!(t; 0 0.90, 0.07 0.84, 0.20 1.06, 0.32 0.98, 0.42 1.0);
                let sees = hold(t - 0.26, 0.62, 0.08, 0.10);
                if self.guest < 2 {
                    // It makes itself thin, and stands aside: there is no room, as you see.
                    mien::SPEECHLESS.looking(0.95 * side, -0.15).on(p, sees);
                    p.face.eye.iter_mut().for_each(|e| e.upper = 0.62);
                    wings(p, 0.0, 0.9, sees);
                    p.at.x = -0.13 * side * smooth(0.36, 0.48, t) * smooth(0.98, 0.84, t);
                    p.squash += 0.07 * sees;
                    p.head.y = 0.45 * side * sees;
                    p.head.z = 0.10 * side * sees;
                    p.head.x -= 0.14 * sees;
                } else {
                    // Nobody? It looks to both sides.
                    let looks = hold(t - 0.28, 0.28, 0.07, 0.07) - hold(t - 0.56, 0.28, 0.07, 0.07);
                    mien::SPEECHLESS.looking(side * looks, 0.0).on(p, sees);
                    p.face.eye.iter_mut().for_each(|e| e.upper = 0.62);
                    p.head.y = 0.75 * side * looks;
                    p.lean.x = 0.16 * sees;
                    p.crane.z = 0.10 * sees;
                    p.head.x -= 0.10 * sees;
                }
            }
        }
    }

    #[optimize(size)]
    fn poked(&mut self, c: &mut Ctx, a: &mut Air, _on: Option<Region>) {
        if self.turn == Turn::Rides && self.jolt.is_none() && self.t > 0.1 && a.h > 0.5 {
            self.jolt = Some(0.0);
            a.blend(0.06);
            c.sound(Sound::Surprise, 1.2, 0.6);
            c.sound(Sound::Switch, 0.7, 0.8);
        } else {
            c.soft.bounce(2.0);
            c.sound(Sound::Squeak, 1.1, 0.3);
        }
    }

    #[optimize(size)]
    fn landed(&mut self, c: &mut Ctx, a: &mut Air) {
        thud(c, 0.7);
        a.v = Vec2::ZERO;
        (self.cab, self.bars, self.lit, self.jolt) = (Vec2::ZERO, BARS[1], 1.0, None);
        self.rings(c);
    }

    #[optimize(size)]
    fn ends(&mut self, c: &mut Ctx, a: &mut Air) -> bool {
        let (t, was, out) = (a.t, a.t - c.dt, -self.side);
        let at = |x: f32| t >= x && was < x;
        self.cab.x -= a.v.x * c.dt;
        self.bell += c.dt;
        // How far it has come out of there. It is stuck like rubber.
        let pull = |t: f32| PULLS.map(|p| bump(part(p, p + 0.26, t))).iter().sum::<f32>();
        let far = |t: f32| STUCK * smooth(OUT[0], OUT[1], t) + 0.10 * pull(t) + 0.62 * part(FREE, FREE + 0.20, t) * (2.0 - part(FREE, FREE + 0.20, t));
        let (sin, cos) = (AWAY * out).sin_cos();
        a.v.x = sin * (far(t) - far(was)) / c.dt.max(1e-4);
        let pulls = pull(t);
        self.turned = AWAY * out * smooth(0.14, 0.40, t);
        self.tipped = -out * (0.05 * pulls + 0.09 * k!(t - FREE; 0 0, 0.10 -1, 0.24 0.4, 0.34 0));
        self.cab.y = cos * far(t);
        // The doors: open; on its behind, and they give a little as it pulls; and they clap.
        let free = smooth(FREE, FREE + 0.05, t);
        self.shut = smooth(0.24, 0.06, t) + lerp(0.60 - 0.08 * pulls, 1.0, free) * smooth(BITES, BITES + 0.06, t);
        self.size = k!(t - GONE; 0 1, 0.10 1.07, 0.30 0);
        if at(0.06) {
            c.sound(Sound::Slide, 1.3, 0.35);
        }
        if at(BITES + 0.04) {
            c.sound(Sound::SquishIn, 1.0, 0.9);
            c.sound(Sound::Surprise, 1.3, 0.5);
            c.soft.kick(Node::Butt, vec3(0.0, 2.0, 0.0));
            c.soft.bounce(2.2);
        }
        for (i, p) in PULLS.into_iter().enumerate() {
            if at(p) {
                c.cues.push(Cue { pull: 0.5 + 0.4 * i as f32, ..Cue::new(Sound::Stretch, 1.0 + 0.2 * i as f32, 1.0) });
                c.sound(Sound::Squeak, 0.9 + 0.2 * i as f32, 0.4);
            }
            if at(p + 0.24) {
                c.soft.bounce(-2.2);
                c.sound(Sound::DuangTail, 1.0, 0.5);
            }
        }
        if at(FREE) {
            // Plop. Duang, duang.
            c.sound(Sound::Plop, 1.0, 1.0);
            c.cues.push(Cue { pull: 1.0, delay: 0.05, ..Cue::new(Sound::DuangTail, 0.9, 0.9) });
            c.soft.bounce(3.4);
            c.soft.kick(Node::Butt, vec3(3.5 * out, 2.5, 0.0));
            c.soft.kick(Node::Tail, vec3(4.0 * out, 2.0, 0.0));
            c.fx.pop(Bit::Puff, vec2(0.5 * self.side, 0.5), c.rng);
        }
        if at(FREE + 0.20) {
            thud(c, 0.7);
        }
        if at(GONE + 0.18) {
            c.sound(Sound::Pop, 1.5, 0.6);
            a.tells(c, &SAYS, 2);
        }

        let (walks, stuck) = (hold(t - OUT[0], OUT[1] - OUT[0], 0.08, 0.06), smooth(BITES, BITES + 0.06, t) * (1.0 - free));
        // (At last its feet run, and get nowhere.)
        let runs = pulls * stuck;
        (c.pose.life, c.pose.curious) = (0.25, 0.0);
        self.waits(c.pose);
        Self::steps(c, t, walks.max(0.9 * runs));
        let p = &mut *c.pose;
        p.squash += k!(t; 0 -0.12, 0.10 0.07, 0.24 -0.02, 0.36 0);
        let back = smooth(GONE + 0.10, GONE + 0.34, t);
        p.yaw = AWAY * 1.1 * out * smooth(0.18, 0.42, t) * (1.0 - back) - 0.25 * out * back;
        // Out it goes, its beak in the air.
        mien::SMUG.looking(0.0, 0.1).on(p, smooth(0.20, 0.34, t));
        p.tail.x = 0.2 * osc(t, 4.2) * walks;
        // What holds it there?
        mien::STARTLED.looking(0.0, 0.0).on(p, stuck);
        p.head.y = 0.0;
        let looks = stuck * hold(t - BITES - 0.08, 0.20, 0.06, 0.06);
        p.head.y -= 0.8 * out * looks;
        mien::TICKLED.on(p, runs);
        p.lean.x += 0.10 * stuck + 0.24 * runs;
        p.squash += 0.10 * bump(part(BITES, BITES + 0.16, t)) - 0.07 * stuck + 0.15 * runs;
        p.head.x -= 0.15 * runs;
        wings(p, 1.0 + 0.3 * runs, 0.1, stuck);
        // Off it goes, and what was stuck swings after it. It is a little thicker than it was.
        let hop = bump(part(FREE, FREE + 0.20, t));
        p.at.y = 0.20 * hop;
        mien::TICKLED.on(p, free * smooth(GONE + 0.14, GONE, t));
        wings(p, 1.3, 0.1, hop);
        p.swell.tail = 0.45 * smooth(BITES, FREE, t) * (1.0 - back_out(part(FREE + 0.10, GONE + 0.45, t)));
        p.tail.x += 0.6 * osc(t - FREE, 5.0) * free * smooth(GONE + 0.45, FREE, t);
        // Nothing has happened.
        mien::SMUG.looking(0.8 * out, 0.1).on(p, back);
        p.head.y += 0.30 * out * back * smooth(OVER, OVER - 0.3, t);
        wings(p, 0.1, 0.0, back);
        t > OVER
    }

    #[optimize(size)]
    fn reach(&self, a: &Air) -> [Reach; 2] {
        let mut both = [Reach::default(); 2];
        let (i, up) = ((self.side < 0.0) as usize, Vec3::Y * a.up());
        if a.falls == 0 && self.turn == Turn::Calls {
            let press = bump(part(PRESS - 0.08, PRESS + 0.08, self.t));
            let to = vec3((0.92 + 0.10 * press) * self.side, 1.02, 0.50) + up;
            both[i] = Reach { to, along: vec3(self.side, 0.35, 0.3), out: Vec3::Z, round: 0.0, grip: smooth(0.02, 0.14, self.t) * smooth(0.50, 0.36, self.t) };
        }
        both
    }
    fn holds(&self, at: Vec2, a: &Air) -> bool {
        a.falls == 0 && self.size > 0.5 && (at.x - self.cab.x).abs() < 1.1 && (-0.1..HIGH).contains(&at.y)
    }

    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam, a: &Air) {
        let here = smooth(0.0, 1.0, a.here());
        let size = self.size * here;
        if size < 0.02 {
            return;
        }
        // (It comes as a slit, and goes as one.)
        let wide = size * smooth(0.0, 0.9, size);
        let y = a.up();
        let place = Affine3A::from_scale_rotation_translation(vec3(wide, size, size), Quat::from_rotation_z(self.tipped) * Quat::from_rotation_y(self.turned), vec3(self.cab.x, y + 0.05 * (1.0 - size), -self.cab.y));
        let rung = 0.07 * osc(self.bell, 4.0).abs() * (-5.0 * self.bell).exp();
        lift::lift(rig, &place, &Look { shut: [self.shut.clamp(0.0, 1.08); 2], lit: self.lit, bars: self.bars, bell: rung }, cam);
        if let (Some(j), 0) = (self.jolt, a.falls) {
            // (Its wings are too short for that: what one sees of them lies on the door by itself.)
            let k = back_out(part(FALLS, FALLS + 0.12, j)) * smooth(HANGS, HANGS - 0.10, j);
            lift::tips(rig, &place, k, 0.02 * osc(j, 13.0), cam);
        }
        let there = self.there * here;
        if there > 0.02 && self.turn == Turn::Stops {
            // It looks round the corner, and thinks better of it.
            let (t, s) = (self.t, self.side);
            let x = lerp(1.30, 0.74, smooth(0.30, 0.44, t) * smooth(0.92, 0.78, t));
            let lean = 0.35 * s * smooth(0.34, 0.46, t) + 0.10 * osc(t, 5.0);
            let hop = 0.10 * bump(part(0.30, 0.44, t));
            let at = vec3(x * s, y + 0.55 + hop, DEEP + 0.32);
            // (A shrimp looks to the left by itself.)
            let turn = Quat::from_rotation_z(lean) * Quat::from_rotation_y(if self.guest == 1 && s < 0.0 { 2.7 } else { 0.0 });
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(1.9 * there), turn, at);
            Food::new(self.guest).draw(rig, &place, 0.0, cam);
            // (A shrimp has eyes of its own.)
            if self.guest == 0 {
                lift::eyes(rig, &place, vec2(0.0, 0.06), -s, cam);
            }
        }
    }
}
