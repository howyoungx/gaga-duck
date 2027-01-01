//! Holds up a wooden sign for people: takes it out from behind its back, stands there with it as long as they are away,
//! tells how it was when they are back, and poses with it for a picture.
//!
//! The sign belongs to no act. `Held` keeps it in its wings whatever the act writes into the pose: so it stays there when
//! it is pinched, carried about and set down. As soon as an act wants the wings for something else, it is gone.
use super::keys::{doze, grin, k, keys, osc, wig, wings};
use super::year::PAPER;
use super::{Act, Ctx, Flow, Room};
use crate::bubble::Rect;
use crate::canvas::{capsule, ink, Canvas};
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::look;
use crate::lines::{new_year, Say};
use crate::memory::Memory;
use crate::mien;
use crate::pet::Pet;
use crate::pose::{Pose, Stand};
use crate::props::sign::{Sign, HIGH, STICK, THICK, WIDE};
use crate::props::{souvenir, toys};
use crate::reach::Reach;
use crate::rig::{Cam, Part, Region, Rig, STEP};
use crate::shape::gradient;
use crate::soft::{Node, Soft};
use crate::synth::{Cue, Sound};
use crate::util::{glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// What it can hold up. A line break is one on the board, too.
pub const TEXTS: [&str; 18] = [
    "去吃饭了", "去开会了", "马上回来", "在忙\n先别叫", "摸鱼中", "下班了", "收到", "谢谢你", "辛苦了", "我错了", "你可以的", "生日快乐", "抱抱", "嘎", "新年好",
    "10", "9.9", "0.5",
];
/// The first so many say that people are not there. Those it holds up until they are back.
pub const LEAVING: usize = 6;
/// The first so many are for people to choose. The others are marks it gives itself.
pub const CHOICES: usize = 15;
/// This one only lies there around both new years (see `lines::new_year`), and paper flies when it is put up.
pub const NEW_YEAR: usize = 14;

/// In these acts, besides its own, the sign stays in its wings.
const KEEP: [&str; 6] = ["snap", "idle", "held", "react", "carry", "drop"];
/// Nobody was there for so long (seconds): then it puts the sign away by itself and tells how it was. After a shorter while it only asks
/// whether it may.
const GONE: f32 = 600.0;
const BRIEF: f32 = 180.0;
/// Where the stick stands on the duck's own ground (its point a little in it), and how far the board leans back against the
/// belly.
const SPOT: Vec3 = vec3(0.0, -0.01, 0.73);
const BACK: f32 = 0.10;
/// So far from there it holds up its marks: over its head.
const MARK: Vec3 = vec3(0.0, 1.72, -0.62);
/// Held up out of the way of what is drawn on its belly (`Lift`), it is so much higher, and before its beak; and the wings, which are no longer than
/// that, have it by its lower corners.
const LIFT: Vec3 = vec3(0.0, 0.59, 0.04);
const LOW: f32 = 0.20;
/// So long it takes to get it up there, down in its knees first; and then to let it down (seconds).
const RISES: f32 = 0.52;
const FALLS: f32 = 0.24;
/// What it may take out by mistake: how big that is held up, how high its origin is then, where the wings take hold of it
/// (to the side, and up), and how high up it ends. A paper parasol, a pine cone, a mug of cocoa.
const WRONG: [(f32, f32, Vec2, f32); 3] = [(2.2, 0.72, vec2(0.13, 0.40), 0.93), (1.9, 0.38, vec2(0.25, 0.40), 0.75), (1.4, 0.18, vec2(0.28, 0.38), 0.68)];
/// How fast it rings on its soft wings: aside, up and down, leaning.
const WOBBLE: Vec3 = vec3(3.6 * TAU, 4.2 * TAU, 2.9 * TAU);
/// The tip of the beak, above and below.
const BEAK: [Vec3; 2] = [vec3(0.0, 1.16, 0.92), vec3(0.0, 1.03, 0.88)];
/// Where the belly may come to the board: aside, and up.
const FRONT: [f32; 5] = [-0.34, -0.17, 0.0, 0.17, 0.34];
const RISE: [f32; 6] = [0.22, 0.36, 0.50, 0.64, 0.78, 0.92];

/// What it holds up, and for whom.
#[derive(Clone, Copy, Default)]
struct Duty {
    /// Its place in TEXTS.
    text: usize,
    /// Seconds it has been held up; how long that was when people came back; the longest time nobody was there.
    long: f64,
    until: f64,
    absent: f32,
    /// It has asked people who came back whether it may put it down.
    asked: bool,
}

/// The face that is drawn on its belly has something to say (together/belly/after.rs), and the board is right before that: it holds that up until the
/// other one has done, and looks elsewhere. It has nothing to do with this.
#[derive(Default)]
struct Lift {
    /// In this step it is asked for: on that side of its belly (1: the right of the picture, -1: the left) the words are.
    asks: Option<f32>,
    /// It goes up, or is there; else it goes down. For so long already (seconds), and so far up it was before that.
    up: bool,
    t: f32,
    from: f32,
    /// So far up it is: 1 is there. And so much it looks away, and to which side.
    at: f32,
    away: f32,
    way: f32,
}

/// The sign in its wings.
pub struct Held {
    duty: Duty,
    prop: Sign,
    /// What it has taken out by mistake, instead of the sign: its place in WRONG.
    slip: Option<usize>,
    /// Where it is now: from its own axes to the stage; and how big.
    place: Affine3A,
    size: f32,
    /// It hangs on soft wings: shifted aside and up, and leaning (duck units, radians), and how fast that changes.
    off: Vec3,
    speed: Vec3,
    /// Where it was on the desktop, and how fast it went (duck units, y up).
    last: Option<(Vec2, Vec2)>,
    /// It was tossed over the duck's head so many seconds ago, and is still in the air.
    flies: Option<f32>,
    /// Which way fingers have drawn each wing; and how far they lead it over the wood: inwards, and up.
    drawn: [Vec3; 2],
    led: [Vec2; 2],
    /// It is being put away, and does not come back whatever cuts in. How the act had it before that.
    leaves: bool,
    was: Stand,
    /// Something else has begun: on its way out, 0 to 1.
    out: f32,
    lift: Lift,
    /// The front of its belly at rest, at FRONT and RISE, and which way is out there.
    belly: [(Vec3, Vec3); FRONT.len() * RISE.len()],
}

impl Held {
    pub fn new(text: usize) -> Self {
        Held {
            duty: Duty { text, ..Duty::default() },
            prop: Sign::new(),
            slip: None,
            place: Affine3A::IDENTITY,
            size: 0.0,
            off: Vec3::ZERO,
            speed: Vec3::ZERO,
            last: None,
            flies: None,
            drawn: [Vec3::ZERO; 2],
            led: [Vec2::ZERO; 2],
            leaves: false,
            was: Stand::default(),
            out: 0.0,
            lift: Lift::default(),
            belly: std::array::from_fn(|i| {
                let mut at = vec3(FRONT[i % FRONT.len()], RISE[i / FRONT.len()], 1.0);
                (0..12).for_each(|_| at.z -= look::skin(at));
                (at, gradient(&look::skin, at))
            }),
        }
    }
    /// What is written on it: its place in TEXTS.
    pub fn text(&self) -> usize {
        self.duty.text
    }
    /// It is not about to vanish.
    pub fn stays(&self) -> bool {
        self.out == 0.0 && !self.leaves
    }
    /// So many seconds have gone by on the wall; for the last `quiet` nobody has touched the computer.
    pub fn wait(&mut self, gap: f64, quiet: f32) {
        let d = &mut self.duty;
        d.long += gap.clamp(0.0, 1e7);
        // The computer may have slept.
        let quiet = if gap > 300.0 { quiet.max(gap as f32) } else { quiet };
        if quiet >= 5.0 {
            (d.absent, d.until) = (d.absent.max(quiet), d.long);
        }
    }
    /// It stood in for people who were away for a good while. For so many seconds, if they are back now.
    pub fn stood_in(&self, quiet: f32) -> Option<f64> {
        let d = &self.duty;
        (d.text < LEAVING && d.absent > GONE && quiet < 5.0 && self.stays()).then_some(d.until)
    }
    /// It says that people are not there, and for a while now that has been true.
    pub fn stands_in(&self) -> bool {
        self.duty.text < LEAVING && self.duty.absent >= BRIEF && self.stays()
    }
    /// And it has a word for them about that: how that was, or whether it may go. That comes as soon as they are back, and by itself.
    pub fn owes(&self) -> bool {
        self.stands_in() && (self.duty.absent > GONE || !self.duty.asked)
    }
    /// What is drawn on its belly wants to be seen, in this step: see `Lift`.
    pub(crate) fn clears(&mut self, side: Option<f32>) {
        self.lift.asks = side;
    }
    /// All of that is to be seen.
    pub(crate) fn clear(&self) -> bool {
        self.lift.up && self.lift.t >= RISES
    }
    /// After the act has written its pose, and before its flesh follows that: up with the board, or down again. `sky`: how far it is from the
    /// ground under its feet to the upper edge of the screen (duck units).
    #[optimize(size)]
    pub(crate) fn wear(&mut self, p: &mut Pose, soft: &mut Soft, cues: &mut Vec<Cue>, sky: f32, dt: f32) {
        let l = &mut self.lift;
        let asks = l.asks.take();
        if asks.is_some() != l.up {
            (l.up, l.t, l.from) = (asks.is_some(), 0.0, l.at);
        }
        if !l.up && l.at == 0.0 && l.away < 0.002 {
            l.away = 0.0;
            return;
        }
        let was = l.t;
        l.t += dt;
        let at = |t: f32| was <= t && l.t > t;
        if l.up {
            l.at = l.from + (1.0 - l.from) * k!(l.t; 0 0, 0.15 -0.05, 0.36 1.06, 0.52 1);
            if at(0.0) {
                soft.bounce(-1.4);
            }
            if at(0.15) {
                soft.bounce(1.6);
                cues.push(Cue::new(Sound::Whoosh, 1.25, 0.25));
            }
        } else {
            l.at = l.from * (1.0 - part(0.0, FALLS, l.t).powi(2));
            if at(FALLS) {
                soft.bounce(-1.8 * l.from);
                self.speed += vec3(0.0, 1.3, 1.4 * l.way) * l.from;
                cues.push(Cue::new(Sound::Board, 1.1, 0.35 * l.from));
            }
        }
        glide(&mut l.away, (l.up && l.t > 0.10) as u8 as f32, 0.06, dt);
        let way = asks.map_or(l.way, |side| -side);
        glide(&mut l.way, way, 0.06, dt);
        // As tall as it gets, whatever its mood, it just looks over the edge. (With no sky above its head it stays behind the board.)
        let (tall, a) = (smooth(0.5, 1.0, l.at) * smooth(2.1, 2.4, sky), l.away);
        p.crane = p.crane.lerp(vec3(0.0, 0.15, -0.14), tall);
        p.squash = lerp(p.squash, 1.08, tall);
        p.head = p.head.lerp(vec3(0.12, 0.30 * l.way, 0.05 * l.way), a);
        mien::SMUG.looking(0.85 * l.way, 0.45).on(p, a);
    }
    /// The middle of its board, on the stage.
    pub fn middle(&self) -> Vec3 {
        self.place.transform_point3(Vec3::Y * (STICK + HIGH * 0.5))
    }
    /// Where its words are in the picture, once they can be read: bubble and hearts keep clear of them.
    pub fn board(&self, cam: &Cam) -> Option<Rect> {
        (self.slip.is_none() && self.size > 0.6).then(|| {
            let corner = |x: f32, y: f32| cam.at(self.place.transform_point3(vec3(x * WIDE, STICK + y * HIGH, 0.0)));
            let all = [corner(-0.5, 0.0), corner(0.5, 0.0), corner(-0.5, 1.0), corner(0.5, 1.0)];
            Rect { lo: all.into_iter().fold(Vec2::MAX, Vec2::min), hi: all.into_iter().fold(Vec2::MIN, Vec2::max) }
        })
    }
    /// Pictures a second that its swinging is worth. `unit`: pixels for a duck unit.
    pub fn pace(&self, unit: f32) -> f32 {
        let fast = self.speed.length();
        // The last trembling is too small to be seen. Before that, each swing to and fro takes a few pictures at least.
        let far = self.off.length().max(fast / WOBBLE.min_element());
        let l = &self.lift;
        let lifts = if l.up { l.t < RISES } else { l.at > 0.0 || l.away > 0.0 };
        match (self.out > 0.0 || self.flies.is_some() || lifts, far * unit < 0.3) {
            (true, _) => 60.0,
            (_, true) => 0.0,
            _ => crate::pace::of(fast * unit).max(20.0),
        }
    }

    /// After the act has written its pose: puts the board in front of the belly, and the wings on its edges. `act`: its
    /// name; `spot`: where the duck stands on the desktop (duck units). False: it is gone.
    #[optimize(size)]
    pub fn hold(&mut self, p: &mut Pose, act: &str, rig: &mut Rig, soft: &Soft, spot: Vec2, dt: f32) -> bool {
        let own = act == "sign";
        if self.out > 0.0 || !own && (self.leaves || self.duty.text >= CHOICES || !KEEP.contains(&act)) {
            self.out += dt / 0.28;
            if self.out >= 1.0 {
                return false;
            }
        }
        if own || !self.leaves {
            self.was = p.stand;
        }
        let mut s = self.was;
        if self.out > 0.0 {
            // Cut short when it is half put away, it goes the rest of that way.
            let (side, way) = if self.leaves { (s.turn.y.signum(), (s.turn.y / PI).abs().min(1.0)) } else { (1.0, 0.0) };
            let (from, to) = (behind(way, side), behind(way + (1.0 - way) * smooth(0.0, 1.0, self.out), side));
            (s.at, s.turn.y, s.size) = (s.at + to.0 - from.0, s.turn.y + to.1 - from.1, s.size * (1.0 - 0.8 * self.out));
            s.grip = s.grip.map(|g| g * smooth(0.7, 0.2, self.out));
        }
        // Cut short while the board goes round, it is still held out as far as that needs. One that was still behind its back
        // comes out before its belly, and is taken hold of when it is there.
        if !own && self.out == 0.0 {
            if s.at.x.abs() < 0.05 {
                s.at.z = s.at.z.max(spin(s.turn.y).at.z * smooth(0.5, 0.9, s.size));
            }
            s.grip = s.grip.map(|g| g * smooth(0.6, 1.0, s.size));
        }
        // What is in the air flies on, whatever cuts in. It is caught by its lower corners.
        self.flies = self.flies.map(|t| t + dt).filter(|t| *t < FLIGHT);
        if let Some(t) = self.flies {
            let (at, over, size) = tossed(t, self.slip.is_none(), s.turn.y);
            (s.at, s.turn.x, s.size) = (s.at + at, s.turn.x + over, s.size * size);
            s.grip = s.grip.map(|g| g * smooth(FLIGHT - 0.12, FLIGHT - 0.03, t));
            s.hand.iter_mut().for_each(|h| h.y -= 0.24 * smooth(FLIGHT, FLIGHT - 0.12, t));
        }
        self.size = s.size;
        s.at += LIFT * self.lift.at;
        s.hand.iter_mut().for_each(|h| h.y -= LOW * smooth(0.0, 0.6, self.lift.at));
        // A foot that is lifted stays behind the board.
        let over = smooth(0.5, 0.9, s.size) * smooth(0.6, 0.3, s.at.y);
        for f in &mut p.foot {
            f.at.z -= (f.at.z + f.at.y.max(0.0) * STEP - SPOT.z + 0.50).max(0.0) * over;
        }
        // On the desktop it stands on the ground; in the air it hangs in front of the trunk, whichever way that bends.
        let root = Rig::root(p, soft.air());
        self.swing(root.transform_point3(SPOT + Vec3::Y * 0.5).truncate() + spot * vec2(1.0, -1.0), dt);
        // Pulled flesh takes along what leans on it; the belly swells and pushes; and the beak must have room.
        let skin = soft.on(Part::Skin);
        let (l, r) = (skin.give(vec3(0.5, 0.5, 0.6)), skin.give(vec3(-0.5, 0.5, 0.6)));
        let belly = soft.nodes[Node::Belly as usize].x;
        let push = vec3(p.hips.x * 0.6, 0.0, p.breath * 0.012) * s.grip[0].max(s.grip[1]);
        let at = SPOT + s.at + (l + r) * 0.5 + vec3(belly.x, belly.y, 0.0) * 0.6 + self.off.truncate().extend(0.0) + push;
        let turn = Quat::from_euler(EulerRot::YXZ, s.turn.y, -BACK - s.turn.x, s.turn.z + self.off.z + (l.y - r.y) * 0.9 + p.lean.z * 0.4);
        // Put away it is as small as nothing, but the wings may still be busy there.
        let mut from = root * Affine3A::from_scale_rotation_translation(Vec3::splat(if s.size < 0.05 { 1.0 } else { s.size }), turn, at);
        // A belly that swells pushes the whole board away, as soon as it has come through half of the wood. (Not one that is
        // still behind its back, or on edge.)
        let (inner, face) = (from.inverse(), (turn * Vec3::Z).z);
        let before = smooth(-0.45, -0.15, s.at.z) * smooth(0.25, 0.6, face.abs());
        if before > 0.0 {
            let near = rig.front(p, soft, &self.belly).map(|b| inner.transform_point3(b));
            let on = near.filter(|b| b.x.abs() < WIDE * 0.5 && b.y > STICK && b.y < STICK + HIGH);
            from = from * Affine3A::from_translation(Vec3::Z * (on.map(|b| b.z * face.signum()).fold(0.0, f32::max) * before * face.signum()));
        }
        // A beak that dips behind the board pushes its upper edge away: it tips about its foot. (Not while it turns over
        // in the air.)
        let side = if s.turn.y.cos() < 0.0 { -1.0 } else { 1.0 };
        let (inner, top) = (from.inverse(), self.slip.map_or(STICK + HIGH, |k| WRONG[k].3));
        let horn = soft.on(Part::BeakTop);
        let beak = BEAK.map(|b| inner.transform_point3(Rig::drawn(p, soft, b + horn.give(b)))).map(|b| (b.z * side + THICK * 0.5 + 0.02).max(0.0) / b.y.max(0.5) * smooth(top + 0.10, top - 0.02, b.y));
        let tips = beak[0].max(beak[1]).min(0.50) * smooth(0.5, 0.9, s.size) * smooth(0.9, 0.4, s.turn.x);
        from = from * Affine3A::from_rotation_x(side * tips);
        self.place = from;
        // Turned round, its other edge comes into the same wing; seen from the side nobody can hold it.
        let clear = smooth(0.25, 0.6, s.turn.y.cos().abs());
        let (wide, up, thick) = match self.slip {
            Some(k) => (WRONG[k].2.x, WRONG[k].2.y, 0.04),
            None => (WIDE * 0.5 - 0.05, STICK + HIGH * 0.42, THICK * 0.5 + 0.05),
        };
        // When it has tipped that far, the wings do not get round its edges any more: they hold it from behind.
        let thick = if self.slip.is_none() { thick * (1.0 - 2.0 * smooth(0.05, 0.25, tips)) } else { thick };
        for (i, m) in [side, -side].into_iter().enumerate() {
            let hand = s.hand[i] + self.led[i];
            let to = vec3(m * (wide - hand.x), up + hand.y, side * thick);
            // On the board the feathers point inwards; off it, away from the shoulder. Far in on the board the wing has
            // come round its edge, and stands off it a little.
            let off = smooth(0.0, 0.25, (to.x.abs() - wide - 0.11).max(to.y - STICK - HIGH));
            let round = hand.x.max(0.0) * if s.size > 0.5 { 1.0 } else { 0.3 };
            let along = vec3(-m, 1.0, (-0.05 - 0.6 * round) * side).lerp((to - vec3(m * 0.62, 0.62, 0.0)).normalize_or_zero(), off);
            rig.reach[i] = Reach {
                to: from.transform_point3(to),
                along: from.transform_vector3(along).normalize_or(Vec3::Y),
                out: from.transform_vector3(Vec3::Z * side).normalize(),
                round: 1.8 * round,
                grip: s.grip[i].clamp(0.0, 1.0) * clear,
            };
        }
        true
    }

    /// How much of a pull at some part of it draws that along, 0 to 1. A wing on the board only slides over the wood, unless it
    /// is drawn off: see `fingers`.
    pub fn loose(&self, r: Region, pull: Vec2, rig: &Rig) -> f32 {
        match r {
            Region::WingL => 1.0 - rig.reach[0].grip * smooth(0.15, 0.0, pull.x),
            Region::WingR => 1.0 - rig.reach[1].grip * smooth(0.15, 0.0, -pull.x),
            _ => 1.0,
        }
    }

    /// What fingers do to the wings that hold it, before `hold`. Drawn in or up a wing slides over the wood, as far as it is long
    /// enough to come round the edge. Drawn off the board and let go it claps back onto that, and swings no further: it would go
    /// behind it, or through it. `pull`: how far they are from where they took hold (duck units, y up).
    pub fn fingers(&mut self, soft: &mut Soft, pull: Vec2, rig: &Rig, dt: f32) {
        for (i, (r, m)) in [(Region::WingL, 1.0), (Region::WingR, -1.0)].into_iter().enumerate() {
            let held = soft.pinches.iter().any(|p| p.held && !p.lifted && p.region == r);
            // (Smaller things it holds in the middle: there is nowhere to slide.)
            let on = if held && self.slip.is_none() { 1.0 - self.loose(r, pull, rig) } else { 0.0 };
            let goal = vec2(-pull.x * m, pull.y).clamp(Vec2::ZERO, vec2(0.12, 0.17)) * on;
            glide(&mut self.led[i].x, goal.x, 0.04, dt);
            glide(&mut self.led[i].y, goal.y, 0.04, dt);
            let way = &mut self.drawn[i];
            for p in soft.pinches.iter_mut().filter(|p| p.region == r) {
                if p.held {
                    *way = p.pull.x.normalize_or_zero();
                    continue;
                }
                let (x, v) = (p.pull.x.dot(*way), p.pull.v.dot(*way));
                if x < 0.0 && rig.reach[i].grip > 0.5 {
                    p.pull.x -= *way * x;
                    p.pull.v -= *way * (1.35 * v.min(0.0));
                }
            }
        }
    }

    /// `at`: where it is on the desktop now. When that changes its speed, the board stays behind a little, and rings.
    fn swing(&mut self, at: Vec2, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let mut speed = Vec2::ZERO;
        if let Some((p, v)) = self.last.filter(|l| l.0.distance(at) < 1.2) {
            speed = (at - p) / dt;
            let shove = (speed - v).clamp_length_max(14.0);
            self.speed -= vec3(shove.x * 0.30, shove.y * 0.35, shove.x * -0.55);
        }
        self.last = Some((at, speed));
        let n = (dt * 240.0).ceil();
        let h = dt / n;
        for _ in 0..n as i32 {
            self.speed += (-self.off * WOBBLE * WOBBLE - self.speed * WOBBLE * 0.34) * h;
            self.off += self.speed * h;
        }
        self.off = self.off.clamp(vec3(-0.14, -0.12, -0.42), vec3(0.14, 0.14, 0.42));
    }

    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.size < 0.05 {
            return;
        }
        let Some(k) = self.slip else { return self.prop.draw(rig, &self.place, TEXTS[self.duty.text], cam) };
        let place = self.place * Affine3A::from_scale_rotation_translation(Vec3::splat(WRONG[k].0), Quat::IDENTITY, Vec3::Y * WRONG[k].1);
        match k {
            0 => toys::umbrella(rig, &place, cam),
            1 => souvenir::draw(6, rig, &place, cam),
            _ => toys::mug(rig, &place, 1.0, cam),
        }
    }
}

/// On the way behind its back, `t` 0 to 1: how far the thing is from its place in front of the belly, and turned. It
/// goes round on that side with its face to the outside.
fn behind(t: f32, side: f32) -> (Vec3, f32) {
    let a = PI * t;
    (vec3(a.sin() * side * 1.12, 0.16 * a.sin(), 0.85 * a.cos() - 0.85), a * side)
}

/// `t` seconds after it was tossed from behind its back over its head: how far the thing is from its place in front of the
/// belly, how far it is still turned over, and how big it is. A board turns over in the air, about its middle (`turn`: the
/// way its face looks).
fn tossed(t: f32, board: bool, turn: f32) -> (Vec3, f32, f32) {
    let (u, size) = (t / FLIGHT, k!(t; 0 0.35, 0.26 1));
    let (flip, mid) = (if board { PI * smooth(0.70, 0.05, u) } else { 0.0 }, (STICK + HIGH * 0.5) * size);
    let far = k!(u; 0 -1.70, 0.20 -1.45, 0.75 0.16, 1 0);
    (vec3(0.0, 0.35 * (1.0 - u) + 6.2 * u * (1.0 - u) + mid * (1.0 - flip.cos()), far + mid * flip.sin() * turn.cos()), flip, size)
}

/// The board turned about its stick, and held out as far as it needs to get past the belly.
fn spin(a: f32) -> Stand {
    Stand { at: Vec3::Z * (0.62 * a.sin().abs()), turn: Vec3::Y * a, ..Stand::default() }
}

/// The face that goes with the words.
fn mien(text: usize, p: &mut Pose) {
    let wide = Eye { upper: 1.05, lower: 1.04, size: 1.05, ..Eye::OPEN };
    let glad = Face { smile: 1.0, blush: 1.2, ..Face::both(Eye::HAPPY) };
    let keen = Face { smile: 0.8, blush: 1.0, ..Face::both(wide) };
    match TEXTS[text] {
        "去开会了" => p.face = Face { smile: 0.0, ..Face::default() },
        "马上回来" => (p.face, p.head.z) = (keen, 0.12),
        "在忙\n先别叫" => p.face = Face { smile: -0.35, brow: 0.8, worry: -0.5, blush: 1.0, ..Face::default() },
        "摸鱼中" => {
            p.face = Face { look: [0.9, 0.2], smile: 0.9, ..Face::both(Eye { lower: 0.55, ..Eye::OPEN }) };
            p.head.y = 0.18;
        }
        "下班了" | "生日快乐" | "新年好" => (p.face, p.beak, p.head.z) = (glad, 0.45, if text < LEAVING { 0.06 } else { -0.10 }),
        "谢谢你" => (p.face, p.head.x) = (Face { blush: 1.5, ..glad }, -0.14),
        "辛苦了" => (p.face, p.head.z) = (Face { smile: 0.6, blush: 1.0, ..Face::both(Eye { lower: 0.80, ..Eye::OPEN }) }, 0.12),
        "我错了" => (p.face, p.head.x) = (Face { blush: 0.9, ..mien::SAD.face }, -0.10),
        "你可以的" => (p.face, p.beak) = (Face { brow: 0.7, worry: -0.35, smile: 1.0, ..keen }, 0.30),
        "抱抱" => (p.face, p.head.z) = (Face { look: [0.0, 0.5], smile: 0.5, blush: 1.6, ..Face::both(Eye { size: 1.10, ..wide }) }, 0.14),
        "嘎" => (p.face, p.beak) = (Face { smile: 0.4, ..Face::both(Eye { size: 1.08, ..wide }) }, 0.95),
        "10" => (p.face, p.beak, p.head.x) = (glad, 0.5, 0.10),
        "9.9" => {
            // Where has the rest gone?
            p.face = Face { look: [0.0, 1.0], smile: -0.2, brow: 0.8, worry: 0.5, blush: 0.9, ..Face::both(wide) };
            (p.head.x, p.head.z) = (0.14, 0.10);
        }
        "0.5" => {
            p.face = Face { look: [0.7, -0.1], smile: -0.6, blush: 1.7, ..Face::both(Eye { upper: 0.45, ..Eye::OPEN }) };
            (p.head.x, p.squash) = (-0.08, 0.95);
        }
        _ => (p.face, p.beak) = (keen, 0.20),
    }
}

/// It stands with the sign as well as it can: for the picture.
pub fn posed(text: usize) -> Pose {
    let mut p = Pose { life: 0.0, ..Pose::default() };
    mien(text, &mut p);
    p
}

/// A piece of what it does with the sign.
#[derive(Clone, Copy, PartialEq)]
enum Scene {
    /// Out from behind its back: the sign, or one of WRONG.
    Take(Option<usize>),
    /// So long it is proud of what it has put down.
    Proud(f32),
    /// It sees what it has put down.
    Oops,
    /// The board goes round once; then this stands on it.
    Turn(usize),
    /// Until here its back was to the front; now it is put right.
    Right,
    Stow,
    /// Claps the dust off its wings.
    Dust,
    /// Holds one of its marks up over its head, for a moment.
    Score(usize),
    /// People are back.
    Notice,
    /// It has stood in for them for so many minutes.
    Tell(u32),
}

/// It sees that it holds the wrong thing: away with that, and out with the sign.
const WRONG_ONE: [Scene; 4] = [Scene::Oops, Scene::Stow, Scene::Take(None), Scene::Proud(1.45)];

/// When the thing comes out from behind its back, and when it lands in front of it: so long it flies.
const OUT: f32 = 0.80;
const BANG: f32 = 1.36;
const FLIGHT: f32 = BANG - OUT;

impl Scene {
    fn len(self) -> f32 {
        match self {
            Scene::Take(_) => BANG,
            Scene::Proud(t) => t,
            Scene::Oops => 0.90,
            Scene::Turn(_) => 0.50,
            Scene::Right => 0.38,
            Scene::Stow => 0.70,
            Scene::Dust => 0.90,
            Scene::Score(_) => 1.15,
            Scene::Notice => 0.70,
            Scene::Tell(_) => 1.50,
        }
    }

    /// The pose at `t` seconds; `s`: the side it turns to.
    fn pose(self, p: &mut Pose, t: f32, s: f32) {
        (p.life, p.curious) = (0.4, 0.0);
        match self {
            Scene::Take(_) => {
                // Turns half away, rummages behind its back with one wing, tosses the thing over its head, and catches it in
                // front of its belly.
                let (turn, dig) = (k!(t; 0.04 0, 0.28 1, 0.74 1, 0.98 0), hold(t - 0.26, 0.52, 0.08, 0.08));
                let (near, dig) = ((s > 0.0) as usize, osc(t, 6.5) * dig);
                p.yaw = 0.45 * s * turn;
                p.lean = vec3(-0.08 * turn, 0.08 * dig, 0.05 * s * dig);
                p.head = vec3(-0.10 * turn + k!(t; 0.76 0, 0.96 0.22, 1.20 0.16, 1.36 0), -0.58 * s * turn, 0.14 * s * turn);
                p.face.look = [-0.9 * s * turn, -0.35 * turn + k!(t; 0.76 0, 0.90 0.9, 1.20 0.9, 1.36 0)];
                p.tail = vec2(0.8 * dig, 0.4 * turn);
                let up = k!(t; 0.76 0, 0.90 1.12, 1.02 1, 1.24 1, 1.36 0);
                wings(p, 1.25 * up, 0.3 * up);
                // It ducks while the thing goes over its head.
                p.squash = k!(t; 0 1, 0.12 0.92, 0.32 0.98, 0.74 0.90, 0.92 1.05, 1.08 0.96, 1.24 1.06, 1.36 0.88);
                if t > 0.86 {
                    (p.face.smile, p.beak) = (1.0, 0.4);
                }
                if t < OUT {
                    // Nothing to be seen yet: only that wing feels about for it. (In the air it goes its own way.)
                    let q = &mut p.stand;
                    ((q.at, q.turn.y), q.size) = (behind(1.0, -s), 0.0);
                    q.hand[near] = vec2(0.36 + 0.10 * dig, 0.06 + 0.10 * osc(t + 0.04, 6.5) * hold(t - 0.26, 0.52, 0.08, 0.08));
                    (q.grip[near], q.grip[1 - near]) = (k!(t; 0.04 0, 0.26 1, 0.72 1, 0.80 0), 0.0);
                }
            }
            Scene::Proud(len) => {
                // The bang has shaken it as well.
                let a = hold(t - 0.40, len - 0.40, 0.18, 0.25);
                if t < 0.16 {
                    p.face.eye = [Eye::SQUEEZE; 2];
                } else if t < 0.40 {
                    p.face.eye = [Eye { upper: 1.08, lower: 1.05, size: 1.08, ..Eye::OPEN }; 2];
                }
                grin(p, a);
                p.head.x = 0.10 * a;
                p.squash = k!(t; 0 0.88, 0.18 1.04, 0.38 1) + 0.04 * a;
                (p.face.smile, p.face.blush) = (0.3 + 0.7 * a, 0.7 + 0.5 * a);
                let wag = wig(t, 6.0, 0.42, len) * a;
                (p.tail.x, p.hips.x) = (wag * 0.9, wag * 0.03);
            }
            Scene::Oops => {
                let down = k!(t; 0 0, 0.22 1, 0.42 1, 0.56 0);
                p.head.x = -0.20 * down;
                p.crane.y = -0.02 * down;
                p.face = Face { look: [0.0, -down], smile: 0.3 - 0.5 * smooth(0.3, 0.5, t), blush: 0.7 + 0.8 * smooth(0.4, 0.7, t), ..Face::default() };
                if t > 0.44 {
                    p.face.eye = [Eye { upper: 1.10, lower: 1.08, size: 1.12, ..Eye::OPEN }; 2];
                }
            }
            Scene::Turn(_) | Scene::Right => {
                let whole = self != Scene::Right;
                let (len, way) = (self.len(), smooth(0.04, self.len(), t));
                p.stand = spin(if whole { -TAU * way } else { -PI * (1.0 - way) });
                p.stand.at.y = 0.14 * hold(t, len, 0.14, 0.12);
                wings(p, 0.9 * hold(t, len, 0.1, 0.1), 0.9);
                // (It comes down on the ground with a bang, and the bang presses the duck flat: `Proud` goes on from there.)
                p.squash = keys(t, &[(0.0, 1.0), (0.10, 0.95), (len - 0.20, 1.05), (len, 0.88)]);
                p.face.smile = 0.6;
            }
            Scene::Stow => {
                (p.stand.at, p.stand.turn.y) = behind(smooth(0.14, 0.56, t), s);
                p.stand.at.y += 0.10 * k!(t; 0 0, 0.14 1, 0.4 0);
                p.stand.size = k!(t; 0.34 1, 0.58 0.3, 0.66 0);
                // The wing on that side takes it round, the other one lets go at once.
                let i = (s < 0.0) as usize;
                (p.stand.grip[i], p.stand.grip[1 - i]) = (smooth(0.38, 0.26, t), smooth(0.22, 0.10, t));
                // It opens first: straight back would be through the belly.
                p.stand.hand[1 - i].x = -0.35 * smooth(0.0, 0.12, t);
                let a = hold(t - 0.12, 0.58, 0.14, 0.24);
                (p.wing[i].raise, p.wing[i].swing) = (0.30 * a, -1.2 * a);
                p.yaw = -0.35 * s * a;
                p.head.y = 0.45 * s * a;
                p.squash = k!(t; 0 1, 0.12 0.95, 0.32 1.04, 0.56 0.97, 0.70 1);
            }
            Scene::Dust => {
                // One wing pats its flank, then the other one, and the first once more.
                let a = hold(t, 0.90, 0.12, 0.16);
                p.stand.size = 0.0;
                p.stand.grip = [0.0; 2];
                for (w, m) in p.wing.iter_mut().zip([s, -s]) {
                    w.raise = 0.32 * (1.0 - m * (TAU * (t - 0.18) / 0.34).cos()) * a;
                    w.swing = 0.5 * a;
                }
                p.lean.z = 0.03 * s * (TAU * (t - 0.18) / 0.34).cos() * a;
                p.head.x = -0.10 * a;
                p.face.smile = 0.6;
                (p.life, p.curious) = (1.0, 1.0);
            }
            Scene::Score(mark) => {
                let up = k!(t; 0 0, 0.20 1.06, 0.30 1, 0.95 1, 1.15 0);
                mien(mark, p);
                p.squash *= k!(t; 0 0.92, 0.20 1.05, 0.34 1, 0.95 1, 1.08 0.96, 1.15 1);
                p.tail.x = if TEXTS[mark] == "10" { wig(t, 6.0, 0.3, 1.0) * 0.8 } else { 0.0 };
                // It stands on its head, and leans as that does. Its wings are too short to help: up they go.
                let lean = p.head * up;
                let low = TEXTS[mark] == "0.5";
                wings(p, if low { 0.25 * up } else { (1.20 + 0.10 * osc(t, 3.0)) * up }, 0.2 * up);
                let q = &mut p.stand;
                q.at = vec3(0.0, 0.35, -1.70).lerp(MARK, up) - vec3(lean.z, 0.0, lean.x);
                q.turn = vec3(lean.x, 0.0, lean.z + 0.05 * s + if low { 0.10 * s * up } else { 0.0 });
                q.size = k!(t; 0 0.3, 0.14 1, 1.02 1, 1.15 0.2);
                q.grip = [0.0; 2];
            }
            Scene::Notice => {
                let a = k!(t; 0 0, 0.16 1, 0.5 1, 0.7 0);
                (p.crane.y, p.squash) = (0.07 * a, 1.0 + 0.06 * a);
                p.face = Face { smile: 0.8, blush: 1.0, ..Face::both(Eye { upper: 1.0 + 0.08 * a, lower: 1.0 + 0.05 * a, size: 1.0 + 0.07 * a, ..Eye::OPEN }) };
                p.beak = 0.25 * a;
                p.curious = 1.0;
            }
            Scene::Tell(_) => {
                // Shakes out its tired wings.
                p.stand.size = 0.0;
                p.stand.grip = [0.0; 2];
                let a = hold(t, 1.5, 0.15, 0.4);
                for q in 0..2 {
                    p.wing[q].raise = (0.30 + 0.22 * osc(t + q as f32 * 0.09, 5.0)) * hold(t - 0.1, 0.9, 0.12, 0.3);
                }
                p.head.z = 0.08 * s * a;
                (p.face.smile, p.face.blush) = (0.25 + 0.6 * a, 0.7 + 0.5 * a);
                p.tail.x = wig(t, 5.0, 0.2, 1.4) * 0.7;
                (p.life, p.curious) = (1.0, 1.0);
            }
        }
    }
}

/// Something it does with the sign, scene by scene.
pub struct Play {
    text: usize,
    script: Vec<Scene>,
    /// What comes when all is played, if anything is waiting for its wings.
    then: Option<Box<dyn Act>>,
    side: f32,
    /// Within the scene.
    t: f32,
    /// People have asked for it: only then it makes noises.
    loud: bool,
    /// How lively it is, and how much it looks at whoever is there (`Pose::life`, `Pose::curious`): every scene has its own of both.
    heeds: Option<[f32; 2]>,
}
/// In so many seconds it turns its head to them when a scene begins in which it looks at them, or away again.
const TURNS: f32 = 0.10;

impl Play {
    fn new(text: usize, script: Vec<Scene>, loud: bool) -> Self {
        // It begins a moment later: so what is to happen at second 0 is still to come.
        Play { text, script, then: None, side: 0.0, t: -0.001, loud, heeds: None }
    }
    /// Takes out a sign, or turns the one it holds. Now and then something goes wrong first, but not when it has just
    /// put one away.
    pub fn fetch(p: &mut Pet, text: usize) -> Self {
        let text = text.min(CHOICES - 1);
        let holds = p.holds();
        let luck = if holds || p.now.unix < p.brain.no_slip { 0 } else { p.bags.draw("slip", 12, &mut p.rng) };
        p.brain.no_slip = p.now.unix + 600.0;
        Play::take(text, holds, luck)
    }
    /// It has nothing to say about the sign that it takes out.
    pub fn mute(mut self, mute: bool) -> Self {
        if let Some(Scene::Proud(len)) = self.script.last_mut().filter(|_| mute) {
            *len = 0.80;
        }
        self
    }
    /// `luck`: with 4 to 7 something goes wrong first.
    fn take(text: usize, holds: bool, luck: usize) -> Self {
        let (proud, short) = (Scene::Proud(1.45), Scene::Proud(0.80));
        let script = match luck {
            _ if holds => vec![Scene::Turn(text), Scene::Proud(1.0)],
            4..=6 => [&[Scene::Take(Some(luck - 4)), short], &WRONG_ONE[..]].concat(),
            7 => vec![Scene::Take(None), short, Scene::Oops, Scene::Right, proud],
            _ => vec![Scene::Take(None), proud],
        };
        Play::new(text, script, true)
    }
    /// Puts the sign away. `then`: what its wings are needed for.
    pub fn stow(then: Option<Box<dyn Act>>, loud: bool) -> Self {
        let script = if then.is_some() { vec![Scene::Stow] } else { vec![Scene::Stow, Scene::Dust] };
        Play { then, ..Play::new(0, script, loud) }
    }
    /// Takes the one for the new year out again, by itself: its wings were needed for something else. Nothing goes wrong then. `mute`: it
    /// has nothing to add to that.
    pub fn again(mute: bool) -> Self {
        Play::new(NEW_YEAR, vec![Scene::Take(None), Scene::Proud(if mute { 0.80 } else { 1.45 })], false)
    }
    /// Puts it away and tells how it was, after so many seconds.
    pub fn report(secs: f64) -> Self {
        Play::new(0, vec![Scene::Notice, Scene::Stow, Scene::Tell((secs / 60.0).round().max(1.0) as u32)], false)
    }

    /// Whatever happens between two moments of a scene.
    fn cue(&mut self, scene: Scene, t: f32, before: f32, c: &mut Ctx) {
        let at = |a: f32| t >= a && before < a;
        let sound = |c: &mut Ctx, s: Sound, pitch: f32, gain: f32| if self.loud { c.sound(s, pitch, gain) };
        match scene {
            Scene::Take(what) => {
                if at(0.0) {
                    // Up there comes the sign.
                    c.bubble.hush();
                }
                // (If it is just putting one away, that has to be out of sight first.)
                let old = c.sign.as_ref().is_some_and(|h| !h.stays());
                if at(0.0) && !old || at(0.36) {
                    if old {
                        *c.sign = None;
                    }
                    c.sign.get_or_insert_with(|| Held::new(self.text)).slip = what;
                }
                if let (true, Some(h)) = (at(OUT), c.sign.as_mut()) {
                    h.flies = Some(t - OUT - c.dt);
                }
                for (when, s, pitch) in [(0.30, Sound::Rustle, 1.0), (0.56, Sound::Rustle, 1.2), (0.86, Sound::Whoosh, 1.2)] {
                    if at(when) {
                        sound(c, s, pitch, 0.6);
                    }
                }
                if at(BANG) {
                    let v = if what.is_some() { 0.35 } else { 1.0 };
                    sound(c, Sound::Thud, 1.05, 0.9 * v);
                    sound(c, Sound::Board, 0.9, v);
                    self.bang(c, v);
                }
            }
            Scene::Proud(len) => {
                if at(0.45) {
                    sound(c, Sound::Proud, 1.0, 0.6);
                }
                // The last of it: now the sign stands as it should. (Whoever does not want to hear from it is told when he has asked for it.)
                if at(0.85) && len > 0.9 && self.script.len() == 1 && (self.loud || c.settings.talk) {
                    c.tell(match self.text {
                        0..LEAVING => Say::SignUp,
                        NEW_YEAR if new_year(c.now).is_some_and(|y| y.0 == Say::Spring) => Say::SignSpring,
                        NEW_YEAR => Say::SignYear,
                        _ => Say::SignPose,
                    });
                }
            }
            Scene::Oops => {
                if at(0.46) {
                    sound(c, Sound::Surprise, 1.15, 0.4);
                    for x in [-0.55, 0.55] {
                        c.fx.pop(Bit::Sweat, vec2(x, 1.75), c.rng);
                    }
                }
            }
            Scene::Turn(_) | Scene::Right => {
                if at(0.04) {
                    sound(c, Sound::Whoosh, 1.35, 0.5);
                }
                if let (Scene::Turn(text), Some(h), true) = (scene, c.sign.as_mut(), at(0.27)) {
                    // Nobody sees it: just now we look at its back.
                    h.duty = Duty { text, ..Duty::default() };
                }
                if at(scene.len()) {
                    sound(c, Sound::Thud, 1.2, 0.5);
                    self.bang(c, 0.45);
                }
            }
            Scene::Stow => {
                // The next one may be on its way already.
                let last = !self.script.iter().any(|s| matches!(s, Scene::Take(_)));
                if let (true, Some(h)) = (at(0.0) && last, c.sign.as_mut()) {
                    h.leaves = true;
                }
                if at(0.14) {
                    c.bubble.hush();
                    sound(c, Sound::Whoosh, 0.9, 0.4);
                }
                if at(0.52) {
                    sound(c, Sound::Rustle, 0.95, 0.5);
                }
                // (Its wings are not free before they are clean.)
                if at(0.68) && last && !self.script.contains(&Scene::Dust) {
                    *c.sign = None;
                }
            }
            Scene::Dust => {
                for when in [0.18, 0.35, 0.52] {
                    if at(when) {
                        sound(c, Sound::Tick, 0.8, 0.25);
                    }
                }
                if at(0.88) {
                    *c.sign = None;
                }
            }
            Scene::Score(mark) => {
                if at(0.0) {
                    *c.sign = Some(Held::new(mark));
                    sound(c, Sound::Whoosh, 1.35, 0.4);
                }
                if at(0.24) {
                    match TEXTS[mark] {
                        "0.5" => sound(c, Sound::Bonk, 0.8, 0.35),
                        t => sound(c, Sound::Ding, if t == "10" { 1.2 } else { 1.0 }, 0.4),
                    }
                }
                if at(1.12) {
                    *c.sign = None;
                }
            }
            Scene::Notice => {}
            Scene::Tell(minutes) => {
                if at(0.15) {
                    crate::lines::tell_held(minutes, c.bubble, c.bags, c.rng);
                }
            }
        }
    }
    /// Something has landed on the ground in front of it.
    fn bang(&self, c: &mut Ctx, v: f32) {
        c.soft.bounce(-3.0 * v);
        c.soft.shake(vec3(0.0, -1.6 * v, 0.0));
        for x in [-0.75, -0.55, -0.3, 0.3, 0.55, 0.75] {
            c.fx.pop(Bit::Puff, vec2(x, 0.04), c.rng);
        }
        if let Some(h) = c.sign {
            h.speed += vec3(0.0, 1.6, self.side * 2.2) * v;
            if h.duty.text == NEW_YEAR && h.slip.is_none() {
                c.memory.knows |= Memory::WISHED;
                // Up beside the board, past its upper corners, a handful on each side, and a few more: none of it before the face. Some of
                // it lies there beside the feet as long as the board is up (acts/year.rs sweeps).
                c.fx.ground(Vec2::ZERO, true);
                for (side, few) in [(-1.0, 0), (1.0, 0), (-1.0, 4), (1.0, 4)] {
                    c.fx.paper(&PAPER[few..], vec2(side * (0.98 - 0.05 * few as f32), 0.80), side, c.rng);
                    // (None of it beyond the edge of the screen.)
                    let free = if side < 0.0 { c.spot.x - c.area.x } else { c.area.x + c.area.w - c.spot.x } / c.unit;
                    let (near, far) = (0.86, (free - 0.15).min(1.36));
                    if few == 0 && far > near + 0.25 {
                        c.fx.litter(4, near, far, c.rng);
                    }
                }
            }
        }
    }
}

impl Act for Play {
    fn name(&self) -> &'static str {
        "sign"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn busy(&self) -> bool {
        true
    }
    fn room(&self) -> Room {
        // (Paper flies farther to the side than anything else.)
        let side = if self.text == NEW_YEAR { 2.3 } else { 1.9 };
        Room { left: side, right: side, up: 3.1, down: 0.7 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.side == 0.0 {
            self.side = c.rng.sign();
        }
        self.t += c.dt;
        let mut before = self.t - c.dt;
        while let Some(&scene) = self.script.first() {
            let (len, t) = (scene.len(), self.t.min(scene.len()));
            *c.pose = Pose::default();
            scene.pose(c.pose, t, self.side);
            if scene != Scene::Right && self.script.contains(&Scene::Right) {
                c.pose.stand.turn.y = -PI;
            }
            self.cue(scene, t, before, c);
            if self.t < len {
                // (Not in one picture.)
                let to = [c.pose.life, c.pose.curious];
                let now = self.heeds.get_or_insert(to);
                now.iter_mut().zip(to).for_each(|(a, b)| *a += (b - *a).clamp(-c.dt / TURNS, c.dt / TURNS));
                (c.pose.life, c.pose.curious) = (now[0], smooth(0.0, 1.0, now[1]));
                return Flow::Stay;
            }
            self.script.remove(0);
            self.t -= len;
            before = -1.0;
        }
        self.then.take().map_or(Flow::Done, Flow::Then)
    }
}

/// For the act that lets it down on its feet, when that is over: now and then (one time in four, never twice in a row) it
/// gives itself a mark for the landing and holds it up, for little more than a second. `stood`: it did not tumble.
/// `Flow::Then` with what this returns; a finger ends it like everything else.
pub fn score(c: &mut Ctx, stood: bool) -> Option<Box<dyn Act>> {
    // Right below the edge of the screen nobody could read it.
    let room = c.spot.y - (MARK.y + STICK + HIGH) * c.unit > c.area.y;
    if !room || c.sign.is_some() || c.brooding.is_some() || c.world.hush || c.bubble.words().is_some() || c.bags.draw("score", 4, c.rng) > 0 {
        return None;
    }
    let mark = CHOICES + if !stood { 2 } else { (c.bags.draw("mark", 4, c.rng) == 0) as usize };
    Some(Box::new(Play::new(mark, vec![Scene::Score(mark)], true)))
}

/// Its wings are needed for something else: first it puts the sign away. There is no time for that when it is told to go,
/// or gone already. `loud`: people have asked for it.
pub fn free(p: &Pet, a: Box<dyn Act>, loud: bool) -> Box<dyn Act> {
    if p.holds() && !p.hidden && !KEEP.contains(&a.name()) && !matches!(a.name(), "sign" | "bye" | "away") { Box::new(Play::stow(Some(a), loud)) } else { a }
}

/// "2" fetches the third of the texts; "2:4" to "2:7" with something going wrong first. "hold:2" stands there with it,
/// "hold:2:peep" does one of the small things. "turn:2" and "stow" and "report": after the first of them. "snap".
/// "score:0" to "score:2": a mark for a landing.
pub fn by_name(with: &str) -> Option<Box<dyn Act>> {
    let (a, b) = with.split_once(':').unwrap_or((with, ""));
    let after = |rest: Play| {
        let first = vec![Scene::Take(None), Scene::Proud(0.8)];
        Box::new(Play { script: [first, rest.script].concat(), loud: true, ..rest })
    };
    Some(match (a, b) {
        ("turn", _) => after(Play::take(b.parse().unwrap_or(1), true, 0)),
        ("stow", _) => after(Play::stow(None, true)),
        ("report", _) => after(Play::report(47.0 * 60.0)),
        ("snap", _) => Box::new(Snap::new(Say::Copied)),
        ("score", _) => {
            let mark = CHOICES + b.parse().unwrap_or(0usize).min(2);
            Box::new(Play::new(mark, vec![Scene::Score(mark)], true))
        }
        ("hold", _) => {
            let (text, what) = b.split_once(':').unwrap_or((b, ""));
            Box::new(Hold::doing(what, text.parse().unwrap_or(0)))
        }
        _ => Box::new(Play::take(a.parse().unwrap_or(0), false, b.parse().unwrap_or(0))),
    })
}

/// The small things it does while it stands there. The pose at `t` seconds, begun on side `s`. Returns its length.
fn little(name: &str, p: &mut Pose, t: f32, s: f32) -> f32 {
    let (i, j) = if s > 0.0 { (0, 1) } else { (1, 0) };
    if name == "read" {
        p.stand = spin(s * k!(t; 0.25 0, 0.65 3.14159, 2.90 3.14159, 3.30 6.28319));
    }
    let q = &mut p.stand;
    match name {
        "arms" => {
            // one wing is tired: it shakes it out, and the board sinks on that side; then the other one
            for (w, from) in [(i, 0.0), (j, 1.7)] {
                let (u, m) = (t - from, [1.0, -1.0][w]);
                let a = k!(u; 0.1 0, 0.35 1, 1.35 1, 1.65 0);
                let shake = osc(u, 5.0) * hold(u - 0.35, 0.95, 0.1, 0.2);
                q.grip[w] = 1.0 - a;
                (p.wing[w].raise, p.wing[w].swing) = ((0.80 + 0.28 * shake) * a, 0.35 * a);
                q.turn.z -= 0.075 * a * m;
                p.head.y += 0.42 * a * m;
                p.head.x -= 0.06 * a;
                p.lean.z += 0.04 * a * m;
            }
            p.curious = 0.0;
            3.5
        }
        "peep" => {
            // hides behind the board, and looks over its upper edge, left and right
            // (it ducks: its wings do not hold the board up that high)
            let (up, low) = (k!(t; 0 0, 0.30 1, 1.05 1, 1.40 0.34, 3.4 0.34, 3.7 0), hold(t, 3.7, 0.30, 0.30));
            q.at = vec3(0.0, 0.40 * up, 0.08 * low);
            q.hand = [vec2(0.0, -0.10 * up); 2];
            let g = k!(t; 1.6 0, 1.8 -1, 2.3 -1, 2.55 1, 3.05 1, 3.3 0) * s;
            // the beak must get behind the board
            p.squash = 1.0 - 0.12 * low;
            p.crane = vec3(0.0, -0.12, -0.15) * low;
            p.head = vec3(-0.04 * up, 0.30 * g, 0.05 * g);
            p.face = Face { look: [0.9 * g, 0.3], ..Face::both(Eye { upper: 1.06, lower: 1.04, size: 1.06, ..Eye::OPEN }) };
            p.curious = 0.0;
            4.0
        }
        "slip" => {
            // the board tilts, and it has not noticed; then it leans its head to match, and puts it straight
            let a = k!(t; 0.2 0, 1.8 1, 2.7 1, 2.86 -0.25, 3.05 0) * s;
            (q.turn.z, q.at.x) = (0.19 * a, -0.03 * a);
            let see = k!(t; 1.9 0, 2.2 1, 2.7 1, 2.95 0);
            p.head = vec3(0.10 * k!(t; 0.3 0, 0.7 1, 1.6 1, 1.9 0) - 0.10 * see, -0.35 * s * k!(t; 0.3 0, 0.7 1, 1.6 1, 1.9 0), 0.24 * s * see);
            p.squash = k!(t; 2.66 1, 2.78 1.05, 2.95 0.97, 3.15 1);
            p.face.smile = 0.25 - 0.35 * see + 0.5 * k!(t; 2.9 0, 3.1 1, 3.5 1, 3.8 0);
            for e in &mut p.face.eye {
                e.size = 1.0 + 0.07 * see;
            }
            p.curious = 0.0;
            3.8
        }
        "read" => {
            // what does it say, by the way? It turns the board round, reads it twice, and nods
            let sweep = k!(t; 0.95 -1, 1.45 1, 1.60 -1, 2.10 1, 2.25 0) * hold(t - 0.8, 1.6, 0.15, 0.2);
            let down = hold(t - 0.55, 2.35, 0.25, 0.25);
            q.at.y = 0.07 * (hold(t - 0.25, 0.40, 0.12, 0.12) + hold(t - 2.90, 0.40, 0.12, 0.12));
            p.head = vec3(-0.30 * down - 0.12 * hold(t - 2.35, 0.34, 0.14, 0.18), 0.20 * sweep, 0.0);
            p.face.look = [0.9 * sweep, -0.8 * down];
            p.face.smile = 0.25 + 0.5 * k!(t; 2.3 0, 2.6 1, 3.6 1, 3.9 0);
            p.curious = 1.0 - down;
            4.0
        }
        "wipe" => {
            // rubs a spot off the board, looks at it, and is content
            let a = hold(t - 0.1, 1.9, 0.3, 0.3);
            q.hand[i] = vec2(0.10 + 0.05 * osc(t, 4.8), 0.17 + 0.10 * osc(t, 2.4)) * a;
            q.turn.z = 0.012 * osc(t, 2.4) * a;
            let m = [1.0, -1.0][i];
            p.head = vec3(-0.10 * a, 0.22 * m * a, 0.10 * osc(t, 2.4) * a * 0.3);
            p.face.look = [0.3 * m * a, -0.7 * a];
            grin(p, k!(t; 2.1 0, 2.3 1, 2.9 1, 3.2 0));
            p.face.smile = 0.25 + 0.6 * k!(t; 2.0 0, 2.3 1, 2.9 1, 3.2 0);
            p.curious = 1.0 - a;
            3.3
        }
        _ => {
            // woken: a start, a look to both sides, and it has never closed an eye
            let (up, g) = (k!(t; 0 0, 0.07 1, 0.30 0), k!(t; 0.30 0, 0.42 -1, 0.70 -1, 0.84 1, 1.12 1, 1.30 0) * s);
            q.at.y = 0.10 * up;
            q.turn.z = 0.10 * s * up;
            p.squash = 1.0 + 0.09 * up;
            p.crane.y = 0.05 * up;
            p.head.y = 0.50 * g;
            let a = k!(t; 0 0, 0.06 1, 1.1 1, 1.4 0);
            p.face = Face { smile: 0.25 - 0.3 * a, ..Face::both(Eye { upper: 1.0 + 0.09 * a, lower: 1.0 + 0.06 * a, size: 1.0 + 0.09 * a, ..Eye::OPEN }) };
            p.curious = 0.0;
            1.6
        }
    }
}
const LITTLE: [&str; 5] = ["arms", "peep", "slip", "read", "wipe"];

/// Stands there with the sign.
pub struct Hold {
    /// The small thing it does now ("": none), on which side, and for how long already; then it rests for a while.
    what: &'static str,
    side: f32,
    t: f32,
    rest: f32,
    /// Does it doze, its chin on the board, and how deep, 0 to 1? Seconds until it wakes up, or nods off again.
    dozes: bool,
    doze: f32,
    left: f32,
    /// A sign that is not there yet.
    text: Option<usize>,
    /// What it has to say to whoever is back.
    says: Option<Say>,
}

impl Hold {
    pub fn new() -> Self {
        Hold { what: "", side: 1.0, t: 0.0, rest: 14.0, dozes: false, doze: 0.0, left: 20.0, text: None, says: None }
    }
    /// They are back, or their film is over: it has a start, sees who is there, and says this.
    pub fn back(says: Option<Say>) -> Self {
        Hold { what: "start", says, ..Hold::new() }
    }
    /// To look at: with a sign from nowhere, it begins with one of the small things.
    fn doing(what: &str, text: usize) -> Self {
        let h = Hold { text: Some(text.min(TEXTS.len() - 1)), ..Hold::new() };
        match LITTLE.iter().chain(&["start"]).find(|n| **n == what) {
            Some(what) => Hold { what, ..h },
            None if what == "doze" => Hold { dozes: true, left: f32::INFINITY, ..h },
            None => h,
        }
    }
}

impl Act for Hold {
    fn name(&self) -> &'static str {
        "sign"
    }
    /// Pressed on its head while the board hangs askew, a corner of that goes down before its feet.
    fn room(&self) -> Room {
        Room { down: 0.6, ..Room::default() }
    }
    fn pace(&self) -> f32 {
        match self.what {
            // Its breath is slow, and nobody is there to see it.
            "" if self.doze > 0.9 => 6.0,
            "" => 12.0,
            _ => 30.0,
        }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if let Some(text) = self.text.take() {
            *c.sign = Some(Held::new(text));
        }
        let Some(h) = c.sign.as_mut().filter(|h| h.stays()) else { return Flow::Done };
        if h.slip.is_some() {
            // Pinched with the wrong thing in its wings, before it had noticed.
            return Flow::Then(Box::new(Play::new(h.duty.text, WRONG_ONE.to_vec(), true)));
        }
        let (w, d) = (c.world, &mut h.duty);
        let ask = d.text < LEAVING && !d.asked && (BRIEF..=GONE).contains(&d.absent) && w.quiet < 2.0 && !w.typing && !w.hush && c.brooding.is_none();
        d.asked |= ask;
        let text = d.text;
        if ask {
            c.tell(Say::SignBack);
        }
        if let Some(s) = self.says.filter(|_| c.at(1.3)) {
            c.tell(s);
        }
        // Its face says what the board says, for a while.
        let fresh = if text < LEAVING { smooth(11.0, 8.0, c.t) } else { smooth(60.0, 57.0, c.t) };
        *c.pose = Pose { curious: 1.0 - 0.5 * fresh, ..Pose::default() }.mix(&Pose { life: 1.0, ..posed(text) }, fresh);
        // Nobody is there: it nods off, wakes up, and nods off again.
        self.left -= c.dt;
        let found = self.dozes && w.quiet < 2.0 && self.left.is_finite();
        if found || self.left < 0.0 && (self.dozes || w.quiet > 240.0) {
            if self.dozes {
                (self.what, self.t, self.side) = ("start", 0.0, c.rng.sign());
            }
            self.dozes = !self.dozes;
            self.left = if self.dozes { c.rng.range(60.0, 150.0) } else { c.rng.range(40.0, 90.0) };
        }
        glide(&mut self.doze, self.dozes as u8 as f32, if self.dozes { 0.7 } else { 0.03 }, c.dt);
        let z = self.doze;
        if z > 0.01 {
            let nod = 0.5 + 0.5 * osc(c.t, 0.09);
            c.pose.head += vec3(-0.26 - 0.05 * nod, 0.0, 0.05) * z;
            c.pose.crane += vec3(0.0, -0.05, 0.03) * z;
            c.pose.stand.turn.z += 0.045 * z;
            c.pose.curious = 1.0 - z;
            c.pose.face = c.pose.face.mix(&Face { smile: 0.35, ..Face::default() }, z);
            doze(c.pose, smooth(0.0, 0.7, z));
            for e in &mut c.pose.face.eye {
                let shut = smooth(0.7, 0.95, z);
                (e.upper, e.lower) = (e.upper + (-0.74 - e.upper) * shut, e.lower + (1.0 - e.lower) * shut);
            }
            return Flow::Stay;
        }
        // While people type it stands still; when they are away it moves less.
        if self.what.is_empty() {
            self.rest -= if w.typing || w.hush || c.pines { 0.0 } else { c.dt };
            if self.rest < 0.0 {
                (self.what, self.t, self.side) = (LITTLE[c.bags.draw("sign", LITTLE.len(), c.rng)], 0.0, c.rng.sign());
            }
        } else {
            self.t += c.dt;
            let mut p = Pose::default();
            if self.t < little(self.what, &mut p, self.t, self.side) {
                *c.pose = p;
            } else {
                (self.what, self.rest) = ("", if w.quiet < 120.0 { c.rng.range(22.0, 50.0) } else { c.rng.range(60.0, 140.0) });
            }
        }
        Flow::Stay
    }
}

/// It has had its picture taken: a flash, and a word about it.
pub struct Snap {
    say: Say,
    t: f32,
}

impl Snap {
    pub fn new(say: Say) -> Self {
        Snap { say, t: 0.0 }
    }
}

impl Act for Snap {
    fn name(&self) -> &'static str {
        "snap"
    }
    fn pace(&self) -> f32 {
        60.0
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.t = c.t;
        *c.pose = match c.sign {
            Some(h) => posed(h.text()),
            None => {
                let mut p = Pose { life: 0.0, ..Pose::default() };
                wings(&mut p, 0.75, 0.15);
                p.head = vec3(0.06, 0.0, 0.10);
                p.face = Face { smile: 1.0, blush: 1.0, ..Face::default() };
                p
            }
        };
        if c.at(0.02) {
            // Whatever it has asked, this is the answer.
            c.bubble.hush();
            c.sound(Sound::Switch, 1.25, 0.7);
        }
        if c.at(0.55) {
            c.tell(self.say);
        }
        if c.t > 1.7 { Flow::Done } else { Flow::Stay }
    }
    fn room(&self) -> Room {
        Room { down: 0.75, ..Room::default() }
    }
    /// The corners of a view-finder close in on it, and a soft light goes off.
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        let (a, near) = (hold(self.t, 0.85, 0.04, 0.35), 1.18 - 0.18 * smooth(0.0, 0.16, self.t));
        let (mid, half) = (cam.at(vec3(0.0, 1.0, 0.4)), vec2(1.18, 1.28) * near * cam.unit);
        let flash = smooth(0.26, 0.04, self.t) * smooth(0.0, 0.03, self.t);
        c.wash(mid, 1.7 * cam.unit, |p| (0xFFFFFF, 0.75 * flash * smooth(1.6, 0.5, p.length() / cam.unit)));
        let (w, long) = (0.022 * cam.unit, 0.26 * cam.unit);
        for (rgb, more) in [(0x4A2C14, 0.014 * cam.unit), (0xFFFFFF, 0.0)] {
            for m in [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(-1.0, -1.0)] {
                c.shape(mid + half * m, long + w * 3.0, ink(rgb, a * if more > 0.0 { 0.35 } else { 1.0 }), |p| {
                    let q = p * -m;
                    capsule(q, Vec2::ZERO, vec2(long, 0.0), w).min(capsule(q, Vec2::ZERO, vec2(0.0, long), w)) - more
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::together::DEEDS;
    use crate::{bubble, fx::Fx};
    use crate::menu::id;
    use crate::pet::{Area, Pointer};
    use crate::portrait::Copied;
    use crate::rig::TILT;
    use crate::util::Now;

    fn duck() -> (Pet, Now) {
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, now);
        p.memory.born = 1.7e9;
        p.begin();
        (p, now)
    }

    #[test]
    fn the_words_fit_the_board() {
        for (i, t) in TEXTS.iter().enumerate() {
            let lines: Vec<&str> = t.split('\n').collect();
            assert!(lines.len() <= 2 && lines.iter().all(|l| (1..=4).contains(&l.chars().count())), "{t:?}");
            assert_eq!(t.is_ascii(), i >= CHOICES, "{t:?}");
        }
        // The order is that of the menu, and of those who say that people are not there.
        assert_eq!((TEXTS[LEAVING - 1], TEXTS[LEAVING]), ("下班了", "收到"));
    }

    /// Whatever goes wrong first, in the end the right sign is up, with its face to the front.
    #[test]
    fn mishaps_end_well() {
        let (mut p, now) = duck();
        let mut things = Vec::new();
        for luck in 0..8 {
            p.play(Box::new(Play::take(3, false, luck)), 0.0);
            for _ in 0..60 * 9 {
                p.tick(1.0 / 60.0, now);
                things.extend(p.sign.as_ref().and_then(|h| h.slip));
            }
            let h = p.sign.as_ref().expect("a sign");
            assert!(h.slip.is_none() && h.text() == 3 && p.doing() == "sign" && p.pose.stand.turn.y.abs() < 1e-3, "{luck}: it does {}", p.doing());
            p.sign = None;
        }
        things.dedup();
        assert_eq!(things, [0, 1, 2]);
    }

    /// It looks up from what it reads out, and back again: that takes some pictures, and not one.
    #[test]
    fn its_head_does_not_flip_from_side_to_side() {
        let (mut p, now) = duck();
        for seed in 0..10 {
            p.rng = crate::util::Rng::new(seed);
            p.sign = None;
            p.play(crate::acts::by_name("sign", "report").unwrap(), 0.3);
            let mut at = vec![];
            for _ in 0..60 * 7 {
                p.tick(1.0 / 60.0, now);
                at.push(p.where_is(vec3(0.0, 1.45, 0.62)));
            }
            let far: Vec<f32> = at.windows(2).map(|w| w[0].distance(w[1])).collect();
            for (k, f) in far.windows(3).enumerate() {
                assert!(f[1] < 7.0 || f[1] < 3.0 * f[0].max(f[2]), "seed {seed}, after {:.2} s: its head goes {:.1} pixels in one picture, after {:.1} and before {:.1}", k as f32 / 60.0, f[1], f[0], f[2]);
            }
        }
    }

    /// Pinched while it proudly holds up the wrong thing, it still finds out.
    #[test]
    fn a_pinch_does_not_make_it_a_sign() {
        let (mut p, now) = duck();
        let run = |p: &mut Pet, secs: f32| (0..(secs * 60.0) as usize).for_each(|_| p.tick(1.0 / 60.0, now));
        p.play(Box::new(Play::take(3, false, 6)), 0.0);
        run(&mut p, 1.6);
        p.frame();
        let q = p.spot - Vec2::new(0.0, 1.5 * p.unit());
        assert!(p.pointer(Pointer::Down(q)));
        run(&mut p, 0.1);
        p.pointer(Pointer::Up(q));
        run(&mut p, 1.0);
        assert!(p.sign.as_ref().is_some_and(|h| h.slip == Some(2)));
        run(&mut p, 8.0);
        let h = p.sign.as_ref().expect("a sign");
        assert!(h.slip.is_none() && h.text() == 3 && p.doing() == "sign");
    }

    /// Held low or high, wherever on the screen it stands: neither its bubble nor a heart covers what is written there.
    #[test]
    fn nothing_covers_its_words() {
        let (mut p, now) = duck();
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        let all = [Say::Chat, Say::Happy, Say::AskAutostart, Say::Hungry, Say::Lonely];
        let spots = [vec2(800.0, 600.0), vec2(800.0, 190.0), vec2(1500.0, 190.0), vec2(100.0, 400.0)];
        for ((what, spot), say) in ["hold:0", "score:0"].into_iter().flat_map(|w| spots.map(|s| (w, s))).flat_map(|w| all.map(|s| (w, s))) {
            (p.spot, p.home) = (spot, spot);
            p.play(by_name(what).expect("an act"), 0.0);
            (0..20).for_each(|_| p.tick(1.0 / 60.0, now));
            p.frame();
            p.say(say);
            // (Nobody pets it while it holds up a mark: that would end it.)
            p.fx = Fx::default();
            if p.holds() {
                p.fx.hearts(4, vec2(0.0, 1.9), &mut p.rng);
            }
            // A mark goes down soon after.
            for _ in 0..35 {
                p.tick(1.0 / 60.0, now);
                let from = p.corner();
                let board = p.sign.as_ref().and_then(|s| s.board(&Cam::new(p.spot.x - from.x, p.spot.y - from.y, p.unit(), TILT)));
                // (They may touch its rim, which has no letters.)
                let Some((lo, hi)) = board.map(|b| ((b.lo + 14.0).max(Vec2::ZERO), b.hi - 14.0)) else { continue };
                let air = p.frame().air;
                let on = |x: usize, y: usize| air.px.get(y * air.w + x).is_some_and(|c| c[3] > 40);
                let covered = (lo.y as usize..hi.y as usize).any(|y| (lo.x as usize..hi.x as usize).any(|x| on(x, y)));
                // Words that can be answered are elsewhere: where clicks land.
                let said = bubble::around(air).bubble;
                assert!(!covered && said.is_none_or(|b| b.lo.cmpge(hi).any() || b.hi.cmple(lo).any()), "{what} at {spot}, {say:?}: {said:?} on {lo} to {hi}");
            }
        }
    }

    /// Tapped where the board is, or drawn by the wing that holds it, it shakes with laughter behind the wood: its white
    /// belly never comes through the words.
    #[test]
    fn its_belly_stays_behind_its_words() {
        let mut worst = (0, 0.0, 0);
        for (seed, at, pull) in (1..=6).flat_map(|n| [(n, vec2(0.0, 0.5), Vec2::ZERO), (n, vec2(0.25, 0.45), vec2(0.3, 0.1)), (n, vec2(0.80, 0.6), Vec2::ZERO)]) {
            let (_, now) = duck();
            let mut p = Pet::new(seed, now);
            p.memory.born = 1.7e9;
            p.begin();
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            (p.spot, p.home) = (vec2(800.0, 600.0), vec2(800.0, 600.0));
            p.play(by_name("hold:0").expect("an act"), 0.0);
            (0..60).for_each(|_| p.tick(1.0 / 60.0, now));
            p.frame();
            let q = p.spot + at * vec2(1.0, -1.0) * p.unit();
            assert!(p.pointer(Pointer::Down(q)));
            for i in 0..90 {
                match i {
                    3 => _ = p.pointer(Pointer::Move(q + pull * p.unit())),
                    12 => _ = p.pointer(Pointer::Up(q + pull * p.unit())),
                    _ => {}
                }
                p.tick(1.0 / 60.0, now);
                let from = p.corner();
                let board = p.sign.as_ref().and_then(|s| s.board(&Cam::new(p.spot.x - from.x, p.spot.y - from.y, p.unit(), TILT)));
                let Some((lo, hi)) = board.map(|b| ((b.lo + 16.0).max(Vec2::ZERO), b.hi - 16.0)) else { continue };
                let body = p.frame().body;
                // Its down is nearly as light as paper; the wood and the rims of the letters are not.
                let white = |x: usize, y: usize| body.px.get(y * body.w + x).is_some_and(|c| c[0] > 235 && c[1] > 228 && c[2] > 205);
                let n = (lo.y as usize..hi.y as usize).map(|y| (lo.x as usize..hi.x as usize).filter(|&x| white(x, y)).count()).sum::<usize>();
                if n > worst.0 {
                    worst = (n, i as f32 / 60.0, seed);
                }
            }
        }
        assert!(worst.0 == 0, "{} white pixels on the board {} s after the touch (seed {})", worst.0, worst.1, worst.2);
    }

    /// It does `with`, and a finger is on it: at these moments there (seconds; duck units from where it stands), and after
    /// the last of them it lets go. `each` sees every picture for so many seconds.
    fn touched(with: &str, seed: u64, way: &[(f32, f32, f32)], secs: f32, mut each: impl FnMut(f32, &Pet)) {
        let (_, now) = duck();
        let mut p = Pet::new(seed, now);
        p.memory.born = 1.7e9;
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.begin();
        p.play(by_name(with).expect("an act"), 0.0);
        let (from, unit, first, last) = (p.spot, p.unit(), way[0].0, way[way.len() - 1].0);
        let at = |t: f32| {
            let i = way.partition_point(|w| w.0 <= t).clamp(1, way.len() - 1);
            let (a, b) = (way[i - 1], way[i]);
            from + vec2(a.1, -a.2).lerp(vec2(b.1, -b.2), ((t - a.0) / (b.0 - a.0)).clamp(0.0, 1.0)) * unit
        };
        let mut down = false;
        for f in 0..(secs * 60.0) as i32 {
            let t = f as f32 / 60.0;
            if down && t < last {
                p.pointer(Pointer::Move(at(t)));
            } else if down {
                p.pointer(Pointer::Up(at(last)));
                down = false;
            } else if t >= first && t < last {
                p.frame();
                assert!(p.pointer(Pointer::Down(at(t))), "{with}: nothing to take hold of at {t:.2} s");
                down = true;
            }
            p.tick(1.0 / 60.0, now.later(f as f64 / 60.0));
            each(t, &p);
        }
    }

    /// How far its flesh, its beak or its feet stand out before the board that it has before itself, where that goes right
    /// through them (duck units). The beak may lie on the upper edge, though; and seen from the side it covers nothing.
    fn pierced(p: &Pet, rig: &mut Rig) -> f32 {
        let Some(h) = p.sign.as_ref().filter(|h| h.size > 0.5 && h.slip.is_none() && h.middle().z > 0.0) else { return 0.0 };
        let cam = Cam::new(0.0, 0.0, 100.0, TILT);
        rig.reach = p.rig.reach;
        rig.bend(p.pose(), &p.soft, &cam);
        let (inner, to_us) = (h.place.inverse(), h.place.transform_vector3(Vec3::Z).normalize().z);
        if to_us.abs() < 0.3 { return 0.0 }
        let (mut back, mut front) = (0.0f32, 0.0f32);
        for (part, edge) in [(Part::Skin, 0.01), (Part::BeakTop, 0.22), (Part::BeakLow, 0.22), (Part::FootL, 0.01), (Part::FootR, 0.01)] {
            for q in rig.now(part, &cam).map(|q| inner.transform_point3(q)) {
                if q.x.abs() < WIDE * 0.5 - 0.03 && q.y > STICK + 0.02 && q.y < STICK + HIGH - edge {
                    (back, front) = (back.min(q.z * to_us.signum()), front.max(q.z * to_us.signum()));
                }
            }
        }
        if back < -THICK * 0.5 { (front - THICK * 0.5).max(0.0) } else { 0.0 }
    }

    /// Tapped, pushed in, pressed down, drawn up or carried off by whatever part of it: what it holds before its belly stays
    /// there, and nothing of it comes through the wood, not when it has landed again either.
    #[test]
    fn nothing_comes_through_its_board() {
        let (mut rig, mut torn) = (Rig::new(), Vec::new());
        for (part, x, y) in [("board", 0.0, 0.5), ("belly", 0.45, 0.72), ("wing", 0.88, 0.62), ("foot", 0.35, 0.03)] {
            for (how, way) in [
                ("tapped", vec![(1.0, x, y), (1.1, x, y)]),
                ("pushed", vec![(1.0, x, y), (1.3, x * 0.5, y * 0.9), (1.95, x * 0.5, y * 0.9)]),
                ("pressed down", vec![(1.0, x, y), (1.3, x, y - 0.3), (1.95, x, y - 0.3)]),
                ("drawn up", vec![(1.0, x, y), (1.3, x * 0.5, y + 0.5), (1.95, x * 0.5, y + 0.5)]),
                ("carried off", vec![(1.0, x, y), (1.4, x + 1.2, y + 1.2), (2.0, x - 1.4, y + 1.6), (2.5, x + 0.9, y + 0.8), (3.0, x, y + 1.5)]),
            ] {
                // (With seed 13 a tap on its wing makes it turn its back on us, jump round and land.)
                for seed in if how == "tapped" { vec![2, 13] } else { vec![2] } {
                    let (mut n, mut most) = (0, (0.0, 0.0));
                    touched("hold:0", seed, &way, 4.0, |t, p| {
                        if t < 1.0 { return }
                        let out = pierced(p, &mut rig);
                        n += (out > 0.0) as u32;
                        most = if out > most.0 { (out, t) } else { most };
                    });
                    if n > 0 { torn.push(format!("{part} {how}, seed {seed}: {n} pictures, most at {:.2} s: {:.2}", most.1, most.0)) }
                }
            }
        }
        assert!(torn.is_empty(), "{torn:#?}");
    }

    /// It holds up this board, and there is a face on its belly that has not owned up yet that it was not drawn by people. Somebody taps the duck.
    fn tapped(text: usize, size: u8, seed: u64) -> (Pet, Now) {
        let (_, now) = duck();
        let mut p = Pet::new(seed, now);
        (p.memory.born, p.settings.size) = (1.7e9, size);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.begin();
        p.memory.skin = Some((DEEDS.iter().position(|d| d.name == "belly").unwrap(), now.unix + 1200.5));
        p.play(by_name(&format!("hold:{text}")).expect("an act"), 0.0);
        (0..60).for_each(|_| p.tick(1.0 / 60.0, now));
        tap(&mut p, vec2(0.0, 1.5), now);
        (p, now)
    }
    fn tap(p: &mut Pet, at: Vec2, now: Now) {
        p.frame();
        let q = p.spot + at * vec2(1.0, -1.0) * p.unit();
        assert!(p.pointer(Pointer::Down(q)), "nothing to take hold of");
        (0..6).for_each(|_| p.tick(1.0 / 60.0, now));
        p.pointer(Pointer::Up(q));
    }
    /// It is what is drawn on its belly that says this.
    fn from_its_belly(words: Option<&str>) -> bool {
        words.is_some_and(|w| DEEDS.iter().filter(|d| d.name == "belly").flat_map(|d| d.says).any(|s| s.1.contains(&w)))
    }

    /// What is drawn on its belly has something to say to whoever has tapped it, and the board is right before that. As long as those words are there people see
    /// its eyes and its mouth; the duck looks over the edge, elsewhere; and then the board is back where it was, the same as ever.
    #[test]
    fn it_lets_its_belly_have_a_word() {
        let mut rig = Rig::new();
        for (text, size, seed) in [(NEW_YEAR, 0, 1), (3, 1, 2), (13, 2, 3), (0, 1, 4), (NEW_YEAR, 2, 5)] {
            let (mut p, now) = tapped(text, size, seed);
            let (mut read, mut out, mut torn) = (0, 0, 0.0f32);
            for i in 0..60 * 9 {
                p.tick(1.0 / 60.0, now);
                let (cam, words) = (p.desk_cam(), p.words().map(str::to_string));
                torn = torn.max(pierced(&p, &mut rig));
                let s = p.sign.as_ref().expect("a sign");
                let board = s.board(&cam).expect("a board");
                if !from_its_belly(words.as_deref()) {
                    out += (read > 0) as u32;
                    assert!(p.memory.skin.unwrap().1.fract() > 0.0 || read > 0, "it has owned up to it, and nobody has seen that");
                    assert!(out < 40 || (s.middle().truncate() - vec2(0.0, SPOT.y + STICK + HIGH * 0.5)).length() < 0.03, "{text}: at {i} the board is still up");
                    continue;
                }
                read += 1;
                let on = |x: f32, y: f32| p.where_is((0..12).fold(vec3(x, y, 1.0), |q, _| q - Vec3::Z * look::skin(q)));
                for (x, y) in [(-0.20, 0.59), (0.20, 0.59), (-0.20, 0.40), (0.20, 0.40), (0.0, 0.32)] {
                    assert!(on(x, y).y - 0.055 * p.unit() > board.hi.y, "{text}, size {size}: at {i} the board covers what is at {x}, {y}");
                }
                let eyes = [-1.0, 1.0].map(|m| p.where_is(vec3(look::EYE[0] * m, look::EYE[1], 0.62)));
                assert!(read < 12 || eyes.iter().all(|e| e.y < board.lo.y), "{text}, size {size}: at {i} it does not see over the board");
            }
            assert!(read > 90, "{text}, size {size}: it has spoken for {read} pictures");
            assert!(torn < 0.01, "{text}, size {size}: something comes through the board, by {torn}");
        }
    }

    /// Whatever cuts in while the board goes up for that, or is up, or comes down again: nothing jumps, and it does not stay up there.
    #[test]
    fn the_board_does_not_stay_up() {
        // A finger closes on it there (duck units from where it stands), goes so far up, and lets go after so many pictures.
        fn finger(p: &mut Pet, i: usize, at: Vec2, up: f32, last: usize) {
            let q = vec2(800.0, 600.0) + vec2(at.x, -at.y - (i as f32 * 0.12).min(up)) * p.unit();
            if i == 0 {
                p.frame();
                p.pointer(Pointer::Down(q));
            } else if i < last {
                p.pointer(Pointer::Move(q));
            } else if i == last {
                p.pointer(Pointer::Up(q));
            }
        }
        let cuts: [(&str, fn(&mut Pet, usize)); 10] = [
            ("tapped", |p, i| finger(p, i, vec2(0.1, 1.5), 0.0, 6)),
            ("held", |p, i| finger(p, i, vec2(0.0, 0.5), 0.0, 50)),
            ("lifted", |p, i| finger(p, i, vec2(0.4, 1.5), 2.0, 60)),
            ("put away", |p, i| if i == 0 { p.command(id::SIGN_DOWN) }),
            ("another one", |p, i| if i == 0 { p.command(id::SIGN + 3) }),
            ("its picture", |p, i| if i == 0 { p.copied(Copied::Clipboard) }),
            ("fed", |p, i| if i == 0 { p.command(id::EAT) }),
            ("a book", |p, i| if i == 0 { p.command(id::DO + 1) }),
            ("no more talk", |p, _| p.settings.talk = false),
            ("hidden", |p, i| match i { 0 => p.command(id::HIDE), 90 => p.command(id::SHOW), _ => {} }),
        ];
        let mut bad = Vec::new();
        for ((c, (what, cut)), k) in cuts.into_iter().enumerate().flat_map(|c| (0..10).map(move |k| (c, k))) {
            let (mut p, now) = tapped(NEW_YEAR, 1, 7);
            (p.spot, p.home) = (vec2(800.0, 600.0), vec2(800.0, 600.0));
            // (It goes up two seconds and a half after the tap, and has come down after seven.)
            let (first, mut at) = (132 + 30 * k + 7 * (c % 4), vec![]);
            let mut step = |p: &mut Pet, i: usize| {
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                // (In the picture, in duck units.)
                at.push(p.sign.as_ref().filter(|s| s.size > 0.9).map(|s| p.desk_cam().at(s.middle()) / p.unit()));
            };
            (0..first).for_each(|i| step(&mut p, i));
            for i in 0..60 * 11 {
                cut(&mut p, i);
                step(&mut p, first + i);
            }
            let when = first as f32 / 60.0;
            let far: Vec<Option<f32>> = at.windows(2).map(|w| w[0].zip(w[1]).map(|(a, b)| a.distance(b))).collect();
            for (i, f) in far.windows(3).enumerate() {
                let &[Some(a), Some(b), Some(c)] = f else { continue };
                if b > 0.09 && b > 2.5 * a.max(c) {
                    bad.push(format!("{what} after {when:.2} s: the board jumps by {b:.2}, {:.2} s later", (i + 1) as f32 / 60.0 - when));
                }
            }
            if p.sign.as_ref().is_some_and(|s| s.lift.up || s.lift.at != 0.0 || s.lift.away != 0.0) {
                bad.push(format!("{what} after {when:.2} s: the board stays up"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// What is in the air flies on over its head when a finger cuts in, whichever way its face looks; and a board that is
    /// going round goes on round before its belly. Neither takes the short way, through the duck.
    #[test]
    fn a_pinch_does_not_send_the_board_through_it() {
        let (mut rig, mut torn) = (Rig::new(), Vec::new());
        for (with, from, n) in [("0", 0.80, 11), ("0:7", 0.80, 11), ("turn:1", 2.25, 9)] {
            for at in (0..n).map(|i| from + i as f32 * 0.05) {
                let (mut n, mut most) = (0, (0.0, 0.0));
                touched(with, 1, &[(at, 0.5, 1.08), (at + 0.1, 0.5, 1.08)], at + 0.6, |t, p| {
                    // (A hair's breadth is nothing on a board that goes round.)
                    let out = pierced(p, &mut rig);
                    n += (out > 0.02) as u32;
                    most = if out > most.0 { (out, t) } else { most };
                });
                if n > 0 { torn.push(format!("{with} pinched at {at:.2} s: {n} pictures, most at {:.2} s: {:.2}", most.1, most.0)) }
            }
        }
        assert!(torn.is_empty(), "{torn:#?}");
    }

    /// A wing that is drawn off the board claps back onto its edge when it is let go, and one that is drawn in slides over the
    /// wood: whichever way, we see it all the time, and it does not slip behind the board.
    #[test]
    fn a_wing_in_fingers_does_not_vanish_behind_the_board() {
        const W: usize = 420;
        let (cam, mut rig, mut lost) = (Cam::new(210.0, 380.0, 134.0, TILT), Rig::new(), Vec::new());
        for (part, m) in [(Part::WingL, 1.0), (Part::WingR, -1.0)] {
            for (way, x, y) in [("off", 1.28, 0.67), ("in", 0.3, 0.55), ("in and down", 0.55, 0.25), ("in and up", 0.55, 0.95), ("up", 0.88, 1.1), ("down", 0.88, 0.1)] {
                let (mut usual, mut least) = (0, (usize::MAX, 0.0));
                touched("hold:0", 1, &[(1.0, 0.88 * m, 0.62), (1.3, x * m, y), (1.9, x * m, y)], 2.8, |t, p| {
                    if t < 0.95 { return }
                    rig.reach = p.rig.reach;
                    rig.bend(p.pose(), &p.soft, &cam);
                    p.sign.as_ref().expect("a sign").draw(&mut rig, &cam);
                    let seen = rig.fronts(W, W, |who, _, _| [(who == part as u8) as u8 as f32, 0.0, 0.0]).iter().filter(|c| c[0] > 127).count();
                    if t < 1.0 {
                        usual = seen;
                    } else if seen < least.0 {
                        least = (seen, t);
                    }
                });
                assert!(usual > 300, "{usual} pixels");
                if least.0 * 3 <= usual { lost.push(format!("{part:?} drawn {way}: {} of {usual} pixels are to be seen at {:.2} s", least.0, least.1)) }
            }
        }
        assert!(lost.is_empty(), "{lost:#?}");
    }

    /// Comes down, and would like a mark for that.
    struct Lands {
        stood: bool,
    }
    impl Act for Lands {
        fn name(&self) -> &'static str {
            "drop"
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            score(c, self.stood).map_or(Flow::Done, Flow::Then)
        }
    }

    /// One landing in four gets a mark, never two in a row; it is over soon, and a pinch ends it at once.
    #[test]
    fn it_marks_its_landings_now_and_then() {
        let (mut p, now) = duck();
        p.settings.talk = false;
        let mut seen = [0; 3];
        let mut last = false;
        for i in 0..400 {
            let stood = i % 5 != 0;
            p.play(Box::new(Lands { stood }), 0.0);
            p.tick(1.0 / 60.0, now);
            let marked = p.doing() == "sign";
            assert!(!(marked && last), "twice in a row");
            last = marked;
            if marked {
                p.tick(1.0 / 60.0, now);
                let mark = p.sign.as_ref().expect("a mark").text() - CHOICES;
                assert_eq!(mark == 2, !stood);
                seen[mark] += 1;
                if i % 2 == 0 {
                    let (q, touched) = (p.spot - Vec2::new(0.0, 0.8 * p.unit()), p.memory.touched);
                    p.frame();
                    assert!(p.pointer(Pointer::Down(q)), "nothing to take hold of");
                    p.tick(1.0 / 60.0, now);
                    p.pointer(Pointer::Up(q));
                    p.tick(1.0 / 60.0, now);
                    assert_eq!((p.doing(), p.memory.touched), ("react", touched + 1), "a finger has to wait");
                    for _ in 0..20 {
                        p.tick(1.0 / 60.0, now);
                    }
                } else {
                    for _ in 0..71 {
                        p.tick(1.0 / 60.0, now);
                    }
                }
                assert!(p.sign.is_none(), "the mark is still there");
            }
        }
        assert_eq!(seen.iter().sum::<i32>(), 100);
        assert!(seen[0] > 2 * seen[1] && seen[1] > 5 && seen[2] > 5, "{seen:?}");
    }

    /// With a sign for people in its wings there is no room for marks.
    #[test]
    fn marks_do_not_take_the_place_of_a_sign() {
        let (mut p, now) = duck();
        for _ in 0..20 {
            p.sign = Some(Held::new(2));
            p.play(Box::new(Lands { stood: true }), 0.0);
            for _ in 0..10 {
                p.tick(1.0 / 60.0, now);
            }
            assert_eq!(p.sign.as_ref().map(|h| h.text()), Some(2));
        }
    }
}
