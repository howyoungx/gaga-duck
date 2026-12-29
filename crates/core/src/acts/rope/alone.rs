//! Nobody looks: it takes its own short rope and practises. No chicks, no sound; and if somebody touches it, it was
//! only standing about. Once in a while it makes a parcel of itself; that cannot be done without a sound.
use super::duck::{startled, Moment};
use super::rules::{lead, Ev, Rules, St, REST};
use super::stage::{arc, ring, smooth, H};
use super::{Rope, Taken, Way, ANKLES};
use crate::acts::{Ctx, Flow};
use crate::fx::Bit;
use crate::mien;
use crate::pose::{Pose, Wing};
use crate::props::rope::{self, swing, Line, Swing, N, THICK};
use crate::rig::{Hook, Rig};
use crate::soft::Node;
use crate::synth::Sound::{self, *};
use crate::util::{hold, lerp, part};
use glam::{Vec2, Vec3, Vec3Swizzles};
use std::cell::Cell;
use std::f32::consts::{PI, TAU};

/// A short rope: it goes just over its head, if the wings help.
const SWING: Swing = Swing { high: 2.42, deep: 0.98, ahead: 0.25 };

/// When something else begins, what it swings in front of its face goes over its head so fast (radians a second), and is behind its
/// back so much time after that; and what lies in loops round its feet is drawn away within so much.
const OVER: f32 = 18.0;
const HIDES: f32 = 0.24;
const DRAWN: f32 = 0.22;

/// What it is up to.
#[derive(Clone, Copy, PartialEq, Default)]
enum Up {
    /// Is anybody there?
    #[default]
    Look,
    Jump,
    /// All wrapped up.
    Parcel,
    /// Over; the rope goes behind its back.
    Hide,
    /// Somebody has seen it.
    Caught,
}

/// So long it looks whether anybody is there.
const LOOKS: f32 = 2.1;
/// Seconds as a parcel: it is one. It tries to get out, and tries again. It makes itself thin; the rope lies there.
const DONE: f32 = 0.55;
const TRIES: [f32; 2] = [1.75, 2.75];
const THIN: f32 = 3.75;
const DROPS: f32 = 4.10;
const FREE: f32 = 6.1;
/// What is heard of it (`Ctx::score`): it trips; round it goes, twice; tight; it struggles, and struggles; a deep breath; the
/// rope slides down, lies there, and it breathes again.
const SCORE: &[(f32, Sound, f32, f32)] = &[
    (0.00, Trip, 1.1, 0.75), (0.05, Whoosh, 0.90, 1.0), (0.27, Whoosh, 1.1, 1.0), (DONE, SquishIn, 0.90, 1.0), (DONE, DuangBelly, 1.2, 0.55),
    (TRIES[0] + 0.02, Squeak, 0.80, 0.70), (TRIES[0] + 0.24, Squeak, 0.95, 0.70), (TRIES[0] + 0.46, Squeak, 0.85, 0.70), (TRIES[1] + 0.02, Squeak, 1.00, 0.80),
    (TRIES[1] + 0.24, Squeak, 1.15, 0.80), (TRIES[1] + 0.46, Squeak, 1.05, 0.80), (THIN, Sniff, 0.85, 0.90), (DROPS, Slide, 0.90, 0.60),
    (DROPS + 0.40, Rustle, 0.80, 0.90), (DROPS + 0.42, Thud, 1.35, 0.50), (THIN + 0.75, Puff, 0.90, 0.80),
];

pub struct Solo {
    up: Up,
    t: f32,
    /// Today it ends as a parcel.
    pub parcel: bool,
    /// So many jumps today; at this one it trips (0: at none).
    goal: u32,
    trips: u32,
    tripped: Option<f32>,
    next: f64,
    /// How it stood there and looked round: its first jump goes on from that.
    stood: Pose,
    /// How far round the rope is (radians), and how far it was when that began.
    a: f32,
    from: f32,
    /// Where the rope is in the picture: only known once the wings are bent.
    pub line: Cell<Line>,
    /// Where it was when something else began.
    was: Option<Line>,
    /// What is wound round it has slipped down so far.
    pub down: f32,
    /// Something quite different has begun: so much of it is still to be seen.
    left: f32,
}

impl Default for Solo {
    fn default() -> Self {
        Solo {
            up: Up::Look,
            t: 0.0,
            parcel: false,
            goal: 0,
            trips: 0,
            tripped: None,
            next: 0.0,
            stood: Pose::default(),
            a: TAU - REST as f32,
            from: TAU - REST as f32,
            line: Cell::new([Vec3::ZERO; N]),
            was: None,
            down: 0.0,
            left: 1.0,
        }
    }
}

impl Solo {
    pub fn busy(&self) -> bool {
        self.up != Up::Look || self.t > 0.0
    }
    fn go(&mut self, up: Up) {
        // (Nobody has seen it yet if all of it is in one spot.)
        self.was = Some(self.line.get()).filter(|l| (self.up == Up::Parcel || up == Up::Parcel) && l[0] != l[1]);
        (self.up, self.t, self.down, self.from) = (up, 0.0, 0.0, self.a);
    }
    /// The rope takes a moment to come here from where it was.
    pub fn from_there(&self, to: Line) -> Line {
        let line = match &self.was {
            Some(was) if self.up == Up::Hide => unwound(was, &to, self.t),
            Some(was) => rope::mix(was, &to, smooth(0.0, 0.20, self.t)),
            None => to,
        };
        self.line.set(line);
        line
    }
    /// It hangs or lies in loops round the duck.
    fn loops(&self) -> bool {
        self.up == Up::Parcel || self.was.is_some() && self.t < 0.40
    }
    /// How clear a shadow it throws. (In loops none: it would be a dark smudge.)
    pub fn shade(&self) -> f32 {
        if self.loops() { 0.0 } else { smooth(0.85, 1.0, self.out()) }
    }
    /// How far the rope has come out from behind its back, 0 to 1.
    pub fn out(&self) -> f32 {
        let out = match self.up {
            Up::Look => smooth(1.35, 1.75, self.t),
            Up::Jump | Up::Parcel => 1.0,
            Up::Hide => smooth(0.95, 0.60, self.t),
            Up::Caught => smooth(0.22, 0.05, self.t),
        };
        out.min(self.left.max(0.0))
    }
}

impl Rope {
    pub(super) fn practise(&mut self, c: &mut Ctx) -> Option<Flow> {
        if self.solo.goal == 0 {
            self.solo.goal = 4 + c.rng.below(5) as u32;
            if c.rng.chance(0.35) || self.solo.parcel {
                self.solo.trips = 2 + c.rng.below(self.solo.goal as usize - 2) as u32;
            }
            self.rules = Rules::new(1, Some(0.0));
        }
        self.solo.t += c.dt;
        if c.hand.hold.is_some() && self.solo.up != Up::Caught {
            self.solo.go(Up::Caught);
        }
        let t = self.solo.t;
        match self.solo.up {
            Up::Look if t > LOOKS => {
                self.solo.go(Up::Jump);
                self.solo.next = self.now + 260.0;
            }
            Up::Jump => {
                // It knows the beat by heart.
                if self.solo.tripped.is_none() && self.now >= self.solo.next {
                    self.rules.press(self.now);
                    self.solo.next = f64::MAX;
                }
                self.rules.advance(self.now);
                for e in std::mem::take(&mut self.rules.ev) {
                    match e {
                        Ev::Hop => self.body.leave(c.soft),
                        Ev::Clear(n, ..) => {
                            let late = n + 1 == self.solo.trips;
                            self.solo.next = if n >= self.solo.goal || late { f64::MAX } else { self.rules.pass_t - lead(self.rules.base) };
                            if n >= self.solo.goal {
                                self.rules.pause();
                                self.solo.go(Up::Hide);
                            }
                        }
                        Ev::Stumble | Ev::Fail => self.solo.tripped = Some(t),
                        _ => {}
                    }
                }
                if self.solo.tripped.is_some() && self.solo.parcel {
                    self.solo.go(Up::Parcel);
                } else if self.solo.tripped.is_some_and(|s| t - s > 1.9) {
                    self.solo.go(Up::Hide);
                }
            }
            Up::Parcel if t > FREE => self.solo.go(Up::Hide),
            Up::Hide if t > 1.5 => return Some(Flow::Done),
            Up::Caught if c.hand.hold.is_none() && t > 1.2 => return Some(Flow::Done),
            _ => {}
        }
        None
    }

    pub(super) fn skip(&mut self, c: &mut Ctx) {
        let t = self.solo.t;
        let lies = TAU - REST as f32;
        let run = self.rules.st() == St::Run;
        let out = self.solo.out();
        let a = match self.solo.tripped {
            // (While it stands there the rope goes no further than its ankles. If it still jumps, it goes on from there.)
            _ if self.solo.up == Up::Jump && run => {
                self.off *= (-c.dt * 28.0).exp();
                let a = self.rules.angle(self.now) as f32 + self.off;
                let stays = self.rules.hop().is_none() && a > ANKLES;
                self.off += if stays { ANKLES - a } else { 0.0 };
                if stays { ANKLES } else { a }
            }
            Some(s) if self.solo.up == Up::Jump => {
                let s = t - s;
                lies + (ANKLES - lies) * smooth(0.30, 0.0, s) - 0.16 * ring(s - 0.12, 2.0, 3.0)
            }
            // Out from behind its back, and there again, it goes over the head: there is no way through the belly.
            // (By the first jump it hangs still; and after the last one it swings back there from where it is.)
            _ => {
                let gap = (self.solo.from - lies + PI).rem_euclid(TAU) - PI;
                lerp(0.5 * PI, lies + 0.05 * (t * 5.0).sin() * smooth(LOOKS, LOOKS - 0.3, t) + gap * smooth(0.25, 0.0, t), out)
            }
        };
        self.solo.a = a;
        let hop = self.rules.hop();
        let air = hop.map(|_| self.rules.height(self.now) as f32 * H * 0.8);
        self.body.rise(air, c.soft, c.dt);
        let ideal = self.ideal();
        let tense = if run && hop.is_none() { smooth(0.0, 140.0, (self.now - ideal + 160.0) as f32) } else { 0.0 };
        self.body.pose(c.pose, &Moment { flutter: false, rope: a, on: run, tense }, c.dt);
        let p = &mut *c.pose;
        // Wings out, and round with the rope: up when it is over its head, or it would be too short.
        let (sin, cos) = (a + 0.35).sin_cos();
        for w in &mut p.wing {
            w.raise = lerp(w.raise, 1.42 - 0.50 * cos, out);
            w.swing = lerp(w.swing, -0.35 * sin, out);
        }
        match self.solo.up {
            Up::Look => {
                // Left. Right. Nobody.
                let to = -ring_step(t, 0.25, 0.80) + ring_step(t, 0.85, 1.35);
                p.head.y = 0.75 * to;
                p.face.look = [to, 0.0];
                p.lean.x = -0.05 * smooth(0.2, 0.4, t);
                p.curious = 0.0;
                p.life = 0.7;
                p.face.smile = lerp(0.1, 0.8, smooth(1.3, 1.5, t));
                p.head.x -= 0.18 * arc((t - 1.35) / 0.4);
                self.solo.stood = *p;
            }
            Up::Jump => {
                *p = self.solo.stood.mix(p, smooth(0.0, 0.15, t));
                if let Some(s) = self.solo.tripped {
                    let s = t - s;
                    let k = smooth(0.0, 0.06, s) * smooth(0.75, 0.5, s);
                    if k > 0.0 {
                        // Its wings are up for the rope: from there they fly out, and there they go again.
                        let calm = *p;
                        startled(p, 0.8);
                        *p = calm.mix(p, k);
                        p.pitch = -0.30 * ring(s, 1.2, 2.0);
                    }
                    // Did anybody see that?
                    let to = -ring_step(s, 0.65, 1.10) + ring_step(s, 1.12, 1.55);
                    p.head.y = 0.75 * to;
                    p.face.look[0] = to;
                    p.life = 0.5;
                    p.face.blush = 1.0;
                }
            }
            Up::Parcel => return self.wrapped(c, t),
            Up::Hide => {
                p.head.y = 0.5 * arc((t - 0.9) / 0.5);
                p.face.smile = 0.9;
                p.life = 1.0;
            }
            Up::Caught => {
                // Rope? What rope?
                let k = smooth(0.0, 0.08, t) * smooth(1.2, 0.8, t);
                p.face.blush = 1.0;
                p.wing[0].swing = -0.9 * k;
                p.wing[1].swing = -0.9 * k;
                p.curious = 0.2;
            }
        }
        self.way = if out > 0.02 { Way::Own(a) } else { Way::None };
        self.look.gold = 0.0;
    }

    /// It turns round twice, and its rope with it.
    fn wrapped(&mut self, c: &mut Ctx, t: f32) {
        c.score(t - c.dt, t, SCORE);
        let at = |x: f32| t >= x && t - c.dt < x;
        let u = part(0.0, DONE, t);
        let wind = u * (2.0 - u) * 0.6 + u * 0.4;
        self.way = Way::Coil(wind);
        self.held = [false; 2];
        // Down round its ankles.
        self.solo.down = 7.0 * (t - DROPS).max(0.0).powi(2);
        if at(DONE) {
            self.body.tall.v -= 3.0;
            c.soft.kick(Node::Belly, Vec3::new(2.6, 0.6, 0.0));
            c.soft.kick(Node::Head, Vec3::new(1.2, 0.0, 0.0));
        }
        self.body.tall.to(0.0, 3.0, 0.16, c.dt);
        let p = &mut *c.pose;
        // It holds its breath: then the rope is too wide for it.
        let thin = hold(t - THIN, 0.95, 0.22, 0.30);
        p.squash = 1.0 + self.body.tall.x + 0.13 * thin;
        p.pitch = 0.0;
        p.yaw = -2.0 * TAU * wind;
        p.at.y = p.at.y.max(0.10 * arc(u));
        // Its wings are tied to its sides.
        let tied = hold(t, DROPS + 0.45, 0.14, 0.30);
        for w in &mut p.wing {
            *w = Wing { raise: lerp(w.raise, 0.0, tied), swing: lerp(w.swing, 0.0, tied), ..*w };
        }
        // A weeble: it cannot fall over, but it takes its time.
        let s = t - DONE;
        p.roll = -0.26 * ring(s, 0.95, 1.1);
        p.head.z = 0.35 * p.roll;
        (p.life, p.curious) = (0.4, 0.0);
        mien::DIZZY.on(p, hold(t - 0.10, DONE + 0.10, 0.08, 0.12));
        mien::SPEECHLESS.on(p, hold(s - 0.25, TRIES[0] - DONE - 0.35, 0.05, 0.12));
        for from in TRIES {
            let s = t - from;
            let k = hold(s, 0.62, 0.08, 0.12);
            mien::TICKLED.shut().on(p, k);
            p.yaw += 0.22 * (s * TAU * 4.5).sin() * k;
            p.squash += 0.04 * (s * TAU * 9.0).sin() * k;
            p.at.y += 0.10 * arc((s - 0.70) / 0.2);
            if at(from + 0.35) {
                c.fx.pop(Bit::Sweat, Vec2::new(0.55, 1.75), c.rng);
            }
        }
        mien::HUFFY.shut().on(p, thin);
        // Down it goes. It looks at it. And did anybody see that?
        let down = hold(t - DROPS - 0.25, 0.75, 0.12, 0.12);
        p.head.x -= 0.30 * down;
        p.face.look[1] -= 0.8 * down;
        let to = ring_step(t, FREE - 1.05, FREE - 0.64) - ring_step(t, FREE - 0.50, FREE - 0.10);
        p.head.y = 0.75 * to;
        p.face.look[0] += to;
        p.face.blush = p.face.blush.max(smooth(DROPS, DROPS + 0.4, t));
    }

    /// Something quite different has begun. What it swings goes over its head and behind its back. What is wound round it falls to
    /// its feet first, and is drawn away from there.
    pub(super) fn put_away(&mut self, dt: f32) -> bool {
        self.t += dt;
        if self.slips.is_none() && self.taken.is_none() {
            match self.way {
                Way::Coil(wound) => self.slips = Some((wound, self.solo.down.min(1.0).sqrt())),
                Way::Own(_) if self.solo.loops() => self.taken = Some(Taken { from: self.seen(), since: self.t, len: DRAWN, shade: 0.0 }),
                Way::Own(a) if a > PI => {
                    self.way = Way::Own((a - OVER * dt).max(PI));
                    return true;
                }
                Way::Own(a) => {
                    let was = self.solo.left;
                    self.solo.left = (was - dt / HIDES).max(0.0);
                    self.way = Way::Own(lerp(0.5 * PI, a, self.solo.left / was));
                    return self.solo.out() > 0.0;
                }
                _ => return false,
            }
        }
        if self.solo.up == Up::Parcel {
            // (It may not have been all round it yet.)
            self.solo.t += dt;
        }
        self.comes_off(dt);
        let Some(lay) = self.taken else { return true };
        let u = (self.t - lay.since) / DRAWN;
        (self.way, self.shot.line) = (Way::Reeled(u), drawn_away(&lay.from, u));
        u < 1.0
    }

    /// From wing to wing.
    pub(super) fn own(&self, rig: &Rig, a: f32) -> Line {
        let ends = [Hook::WingR, Hook::WingL].map(|h| Vec3::from(rig.hook(h).translation));
        let out = self.solo.out();
        // In front it keeps clear of the belly, which is widest where the rope hangs.
        let full = swing(ends, a, Swing { deep: SWING.deep + 0.14 * smooth(0.0, 0.5, -a.sin()), ..SWING });
        // Behind its back it is wound up.
        let line = std::array::from_fn(|i| {
            let s = i as f32 / (N - 1) as f32;
            let back = Vec3::new(lerp(-0.25, 0.25, s) + 0.10 * (s * TAU * 3.0).sin(), 0.55 + 0.10 * (s * TAU * 3.0).cos() + self.shot.pose.at.y, -0.62);
            back.lerp(full[i], smooth(0.0, 0.35, out))
        });
        self.solo.from_there(line)
    }
}

/// The rope lies in loops round its feet (`was`), and a wing has drawn at each end of it for `t` seconds. The place in its middle
/// where it turns back runs round and round with it, until all that is left lies before its toes. There it belongs (`to`).
fn unwound(was: &Line, to: &Line, t: f32) -> Line {
    const MID: usize = N / 2;
    // How far round either half goes, from the middle to each of its points. The first one goes less far.
    let round = [-1, 1].map(|m| {
        let at = |k: usize| was[MID.wrapping_add_signed(m * k as isize)].xz();
        let mut all = [0.0; MID + 1];
        for k in 1..=MID {
            all[k] = all[k - 1] + at(k - 1).angle_to(at(k)).abs();
        }
        all
    });
    let turned = (round[0][MID] - 0.15) * smooth(0.04, 0.34, t);
    // So much of each half is left, counted in points.
    let [first, second] = round.map(|all| {
        let k = all.partition_point(|a| *a <= turned).clamp(1, MID);
        (MID - k) as f32 + (all[k] - turned) / (all[k] - all[k - 1]).max(1e-6)
    });
    let all = (N - 1) as f32;
    let up = smooth(0.0, 0.12, t);
    let line = std::array::from_fn(|i| {
        let x = i as f32 / all * (first + second);
        let (at, hand) = if x < first { (x, to[0]) } else { (all - (first + second - x), to[N - 1]) };
        rope::along(was, at / all)[0].lerp(hand, smooth(2.0, 0.0, at.min(all - at)) * up)
    });
    rope::mix(&line, to, smooth(0.24, 0.40, t))
}

/// The rope lies in loops round its feet (`from`), and is drawn away behind it, so far: both ends run in the way they lay, to a
/// place behind its heels.
fn drawn_away(from: &Line, u: f32) -> Line {
    // As far back as it lies anywhere, and near its middle.
    let far = |i: &usize| from[*i].z + from[*i].x.abs() + 0.01 * i.abs_diff(N / 2) as f32;
    let to = (0..N).min_by(|a, b| far(a).total_cmp(&far(b))).unwrap() as f32;
    let left = smooth(1.0, 0.0, u);
    // (The last of it does not look out beside them.)
    let heels = Vec3::new(0.0, THICK, -0.40);
    std::array::from_fn(|i| rope::along(from, lerp(to, i as f32, left) / (N - 1) as f32)[0].lerp(heels, smooth(0.5, 0.9, u)))
}

/// 1 between `from` and `to`, with soft edges.
fn ring_step(t: f32, from: f32, to: f32) -> f32 {
    smooth(from, from + 0.10, t) * smooth(to + 0.10, to, t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::Act;
    use crate::pet::Pet;
    use crate::props::rope::spine;
    use crate::rig::Cam;
    use crate::util::Now;
    use std::rc::Rc;

    /// It makes a parcel of itself, and we look at the rope.
    struct Seen(Rope, Rc<Cell<(f32, Line)>>);
    impl Act for Seen {
        fn name(&self) -> &'static str {
            "big"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            self.0.step(c)
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.0.props(rig, cam);
            let solo = &self.0.solo;
            self.1.set((if solo.up == Up::Parcel { solo.t } else { 0.0 }, solo.line.get()));
        }
    }

    /// How far two pieces of it are from each other, between their middles.
    fn apart(a: [Vec3; 2], b: [Vec3; 2]) -> f32 {
        let to = |p: Vec3, [a, b]: [Vec3; 2]| p.distance(a + (b - a) * ((p - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0));
        (0..=6).map(|i| to(a[0].lerp(a[1], i as f32 / 6.0), b)).fold(f32::MAX, f32::min)
    }

    /// Slipped down, it lies round its feet: on the ground, loop beside loop, and no piece of it goes through another one.
    #[test]
    fn the_rope_lies_flat_around_its_feet() {
        let start = Now { unix: 1.8e9, hour: 15, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut p = Pet::new(1, start);
        p.memory.born = 1.7e9;
        p.begin();
        let seen = Rc::new(Cell::new((0.0, [Vec3::ZERO; N])));
        p.play(Box::new(Seen(Rope::parcel(), seen.clone())), 0.0);
        let mut looked = 0;
        for i in 1..60 * 25 {
            p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
            if i % 6 != 0 {
                continue;
            }
            p.frame();
            let (t, line) = seen.get();
            if !(DROPS + 0.55..FREE).contains(&t) {
                continue;
            }
            looked += 1;
            let all = spine(&line);
            let far: Vec<f32> = all.iter().scan((0.0, all[0]), |(s, was), p| {
                *s += p.distance(*was);
                *was = *p;
                Some(*s)
            }).collect();
            let [low, high] = [f32::min, f32::max].map(|f| all.iter().map(|p| p.y).reduce(f).unwrap());
            assert!(low > 0.8 * THICK && high < 4.0 * THICK, "after {t} s it lies between {low} and {high}");
            for i in 1..all.len() {
                for j in i + 1..all.len() {
                    // (Where it turns back, two pieces are close to each other because they belong together.)
                    let gap = apart([all[i - 1], all[i]], [all[j - 1], all[j]]);
                    assert!(far[j - 1] - far[i] < 0.9 || gap > 1.7 * THICK, "after {t} s it goes through itself at {}: {gap}", all[i]);
                }
            }
        }
        assert!(looked > 10);
    }

    /// A picture of the loops at its feet, twice as large as most people have it: how far along the rope the piece is that one sees
    /// in each pixel (below 0: none), and how long all of it is.
    fn loops(cam: &Cam) -> (Vec<f32>, f32) {
        let start = Now { unix: 1.8e9, hour: 15, minute: 0, month: 6, day: 15, weekday: 1 };
        let mut p = Pet::new(1, start);
        p.memory.born = 1.7e9;
        p.begin();
        let seen = Rc::new(Cell::new((0.0, [Vec3::ZERO; N])));
        p.play(Box::new(Seen(Rope::parcel(), seen.clone())), 0.0);
        let mut i = 0;
        while seen.get().0 < DROPS + 0.8 {
            i += 1;
            assert!(i < 60 * 25, "it never lay there");
            p.tick(1.0 / 60.0, start.later(i as f64 / 60.0));
            p.frame();
        }
        let line = seen.get().1;
        let mut near = vec![(f32::MIN, f32::MIN); WIDE * HIGH];
        let (mut far, mut was) = (0.0, line[0]);
        for k in 0..=12_000 {
            let q = rope::along(&line, k as f32 / 12_000.0)[0];
            far += q.distance(was);
            was = q;
            let (at, r) = (cam.at(q), THICK * UNIT);
            for y in (at.y - r) as i32..=(at.y + r) as i32 {
                for x in (at.x - r) as i32..=(at.x + r) as i32 {
                    let d = r * r - (Vec2::new(x as f32, y as f32) + 0.5 - at).length_squared();
                    if d > 0.0 && (0..WIDE as i32).contains(&x) && (0..HIGH as i32).contains(&y) {
                        let spot = &mut near[y as usize * WIDE + x as usize];
                        let z = (q.z + q.y * crate::rig::TILT) * UNIT + d.sqrt();
                        if z > spot.0 {
                            *spot = (z, far);
                        }
                    }
                }
            }
        }
        (near.iter().map(|n| n.1).collect(), far)
    }
    const UNIT: f32 = 200.0;
    const WIDE: usize = 440;
    const HIGH: usize = 100;
    fn above() -> Cam {
        Cam::new(0.5 * WIDE as f32, 0.7 * HIGH as f32, UNIT, crate::rig::TILT)
    }

    /// At their right end they bend back round behind it: what one sees of them there gets lower and lower from its belly outwards,
    /// and does not end in a knob that points up.
    #[test]
    fn its_loops_bend_back_round() {
        let (near, all) = loops(&above());
        // (The other half ends there, on the ground before them.)
        let top = |x: usize| (0..HIGH).find(|y| (0.0..0.5 * all).contains(&near[y * WIDE + x]));
        let tops: Vec<usize> = (WIDE / 2 + (0.45 * UNIT) as usize..WIDE).map_while(top).collect();
        let up = tops.iter().scan(0, |low: &mut usize, y| {
            *low = *y.max(low);
            Some(*low - y)
        });
        assert!(tops.len() > 60 && up.max() == Some(0), "they go down and up again: {tops:?}");
    }

    /// Seen from where we stand its loops hide each other, or they show: of none is there but a sliver, one or two pixels high.
    #[test]
    fn no_loop_looks_out_from_behind_another_as_a_sliver() {
        let (near, _) = loops(&above());
        // (In the middle are the duck's belly and its feet.)
        let mut slivers = 0;
        for x in (0..WIDE).filter(|x| (*x as f32 - 0.5 * WIDE as f32).abs() > 0.36 * UNIT) {
            let mut runs: Vec<(f32, usize)> = vec![];
            for y in 0..HIGH {
                let s = near[y * WIDE + x];
                match runs.last_mut() {
                    Some(r) if (r.0 - s).abs() < 0.3 => *r = (s, r.1 + 1),
                    _ => runs.push((s, 1)),
                }
            }
            slivers += runs.windows(3).filter(|r| r[1].1 <= 2 && r.iter().all(|r| r.0 >= 0.0)).count();
        }
        println!("{slivers} columns of pixels with a sliver");
        // (Where two loops cross on the picture what is seen between them ends in a point.)
        assert!(slivers <= 75, "in {slivers} columns of pixels a sliver of a loop looks out from behind another one");
    }
}
