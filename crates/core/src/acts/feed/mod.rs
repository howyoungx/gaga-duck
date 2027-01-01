//! A meal. The food hangs from the pointer; the duck stretches for it, snaps, and eats it as only this food is eaten
//! (eat.rs). Nobody has to keep a button pressed, or do anything at all: after a while it comes and gets it.
use super::keys::{grin, k, osc, wig, wings};
use super::daily::so;
use super::{Act, Ctx, Flow, Room, Touch};
use crate::bubble::{keep_clear, Rect};
use crate::canvas::{self, ink, Canvas};
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::lines::Say;
use crate::look;
use crate::mood::Care;
use crate::pet::Ask;
use crate::pose::Pose;
use crate::props::food::{self, Food, Loose};
use crate::rig::{Cam, Hook, Region, Rig, TILT};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::TAU;

mod eat;

/// How large food is shown, and how near to us people hold it: before its beak.
const SIZE: [f32; food::NAMES.len()] = [1.35, 1.35, 1.35, 1.62, 1.35, 1.35];
const NEAR: f32 = 1.0;
/// So much nearer to us than any skin behind it: half as thick as food is.
const CLEAR: f32 = 0.20;
/// Where the pointer can take it: half the width, the lowest, the highest. Further out it waits at the edge.
const WIDE: f32 = 2.1;
const LOW: f32 = -0.25;
const HIGH: f32 = 2.55;
/// Without a pointer near it waits so far from the duck, in the free air beside its wing.
const ASIDE: f32 = look::NODES[Node::WingL as usize].0.x + 0.62;
/// So long the food may be near it, or away from it, until it helps itself (seconds).
const NEAR_FOR: f32 = 3.0;
const AWAY_FOR: f32 = 6.0;
/// Snapping: it draws back first, and by then it must hit (seconds).
const HIT: f32 = 0.21;
/// So near to its beak the food must be for it to snap; so much further away by the time it hits, and it is lost.
const REACH: f32 = 0.55;
const LOST: f32 = 0.28;
/// When it comes and gets the food, it stops with it so far in front of its beak: its eyes stay free.
const BESIDE: f32 = 0.20;
/// Pinched with its mouth full, it stops and glares for so long, at most once in so many seconds of its meal.
const GLARE: f32 = 1.1;
const AGAIN: f32 = 0.7;
/// Waved about so far (duck units), the food makes it say something. Half the time it does so anyhow, so many seconds before it
/// would come and get it.
const WAVED: f32 = 4.0;
const EARLY: f32 = 1.0;
/// So long stands what it has said, whoever feeds it meanwhile: the last letter is there after less than a second, one more is for
/// reading, and the rest is the bubble's way out (seconds).
const READ: f32 = 2.15;
/// Three meals within so many seconds give it the hiccups, but only once in so long.
const HASTY: f64 = 120.0;
const HUSH: f64 = 600.0;
/// When they come, and how big they are. In between it holds its breath; that does not help.
const HICS: [(f32, f32); 4] = [(0.45, 0.8), (1.20, 1.0), (1.92, 1.6), (3.45, 0.7)];
/// Drops of water.
const SPLASH: u32 = 0x9FDCFF;
/// Cut short, it puts everything away in so long. Crumbs and bubbles are gone after so long anyway.
const PACK: f32 = 0.25;
const CRUMB: f32 = 1.4;
const BUBBLE: f32 = 1.5;
/// So far to the side each food reaches while it hangs there.
const BROAD: [f32; food::NAMES.len()] = [0.31, 0.39, 0.39, 0.47, 0.39, 0.33];
/// Where people hold each food (in its own axes), and how it hangs there (radians, + to the left of the picture).
const GRIP: [(Vec2, f32); food::NAMES.len()] = [
    (vec2(0.0, 0.08), 0.35),
    (vec2(0.02, 0.10), 0.0),
    (vec2(0.0, -0.03), 0.10),
    (vec2(0.0, -0.10), 2.75),
    (vec2(0.0, 0.05), -0.12),
    (vec2(0.0, 0.04), 0.12),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Scene {
    /// It sees the food, and wants it.
    Want,
    /// The beak shoots out; `true`: people have let go of the food, it cannot miss.
    Snap(bool),
    /// Nothing there! It glares.
    Miss,
    /// It goes and gets it.
    Come,
    Eat,
    After,
    /// It has eaten too fast.
    Hics,
    /// Back to where it stood, if the food had made it walk.
    Home,
    /// No room for more: it pushes the food back to people.
    Full,
}

/// What is in the picture besides the duck.
#[derive(Clone, Copy)]
enum What {
    /// The food, so far eaten.
    Food(f32),
    Loose(Loose),
}
struct Thing {
    what: What,
    /// `place` leads to the stage, or to this spot of the duck.
    on: Option<Hook>,
    place: Affine3A,
}
/// A crumb or a splash. It hops once when it hits the ground, and is gone soon after.
struct Crumb {
    at: Vec2,
    v: Vec2,
    size: f32,
    rgb: u32,
    t: f32,
}

pub struct Feed {
    /// Which food: see props/food/.
    pub food: u8,
    what: Food,
    favourite: bool,
    /// It is not hungry, and plays it cool (acts/daily/so.rs). Afterwards it tidies up, if nothing waits for it.
    cool: bool,
    tidies: bool,
    /// How briskly it goes about it: 1, or less without any heart left. Then a single bite is all it can manage.
    brisk: f32,
    scene: Scene,
    /// Seconds in this scene (it stands still while somebody holds its cheeks), and since the act began.
    t: f32,
    age: f32,
    /// How it stood when the scene began, and in the last step; and how its mood lets it hang its head besides.
    from: Pose,
    last: Pose,
    worn: Pose,
    /// Where the fingers hold the food: on the desktop, and on the stage as seen from here.
    grip: Vec2,
    at: Vec2,
    held: bool,
    /// For so long already it hangs from the pointer.
    taken: f32,
    /// How far people have waved it about; whether it speaks without that, too; when it did (seconds since the act began), and
    /// where the food was then.
    waved: f32,
    chatty: bool,
    said: f32,
    hung: Vec3,
    /// So far has it pushed the food away.
    push: Vec2,
    /// How it swings there: angle, speed, and how fast the fingers went.
    swing: f32,
    spin: f32,
    speed: f32,
    /// Head turned, head up, how eager: they follow the food softly.
    turn: f32,
    up: f32,
    eager: f32,
    /// Seconds the food has been near; seconds it has been in reach; until when it waits; how far it was at the snap.
    near: f32,
    ready: f32,
    limit: f32,
    gap: f32,
    /// Where the food was when it was bitten, where the beak was, and how long it takes to where it is eaten.
    came: (Affine3A, Vec3, f32),
    /// The side of the desktop with more room, 1 is right; where it stood when it all began, and where people had put it.
    side: f32,
    start: Vec2,
    home: Vec2,
    walked: f32,
    /// It has got to the food, and how much of its waddle is still to be seen then: 1, going to 0.
    there: bool,
    gait: f32,
    /// Its cheeks were pinched with food in them: seconds it still glares, and when in its meal that was.
    glare: f32,
    glared: f32,
    /// It has swallowed: how many points that was worth, and whether hiccups come of it.
    points: Option<f32>,
    hics: bool,
    /// Of a burp: where, how large, for how long.
    bubbles: Vec<(Vec2, f32, f32)>,
    crumbs: Vec<Crumb>,
    show: Vec<Thing>,
    /// Seconds until everything is put away, once it has been cut short.
    left: f32,
    /// The tip of its beak and the top of its head at rest: the rig knows them.
    beak: Cell<Vec3>,
    crown: Cell<Vec3>,
    /// How high that is now.
    top: f32,
}

impl Feed {
    pub fn new(food: u8) -> Self {
        Feed {
            food,
            what: Food::new(food as usize),
            favourite: false,
            cool: false,
            tidies: false,
            brisk: 1.0,
            scene: Scene::Want,
            t: 0.0,
            age: 0.0,
            from: Pose::default(),
            last: Pose::default(),
            worn: Pose::default(),
            grip: Vec2::ZERO,
            at: Vec2::ZERO,
            held: false,
            taken: 0.0,
            waved: 0.0,
            chatty: false,
            said: f32::NEG_INFINITY,
            hung: Vec3::ZERO,
            push: Vec2::ZERO,
            swing: 0.0,
            spin: 0.0,
            speed: 0.0,
            turn: 0.0,
            up: 0.0,
            eager: 0.0,
            near: 0.0,
            ready: 0.0,
            limit: AWAY_FOR,
            gap: 0.0,
            came: (Affine3A::IDENTITY, Vec3::ZERO, 0.0),
            side: 1.0,
            start: Vec2::ZERO,
            home: Vec2::ZERO,
            walked: 0.0,
            there: false,
            gait: 0.0,
            glare: 0.0,
            glared: -AGAIN,
            points: None,
            hics: false,
            bubbles: Vec::new(),
            crumbs: Vec::new(),
            show: Vec::new(),
            left: PACK,
            beak: Cell::new(look::NODES[Node::Beak as usize].0),
            crown: Cell::new(look::NODES[Node::Head as usize].0),
            top: 0.0,
        }
    }
    /// It is not hungry, and lets them know (acts/daily/so.rs).
    pub fn cool(self, cool: bool) -> Self {
        Feed { cool, ..self }
    }
    fn kind(&self) -> usize {
        self.food as usize % food::NAMES.len()
    }
    fn size(&self) -> f32 {
        SIZE[self.kind()]
    }
    fn weary(&self) -> bool {
        self.brisk < 1.0
    }
    fn go(&mut self, s: Scene) {
        (self.scene, self.t, self.from) = (s, 0.0, self.last);
    }
    /// Where a spot of its head is in a pose, and the tip of its beak.
    fn spot(&self, p: &Pose, rest: Vec3) -> Vec3 {
        let w = &self.worn;
        Rig::place(&Pose { head: p.head + w.head, lean: p.lean + w.lean, squash: p.squash * w.squash, ..*p }, rest)
    }
    fn tip(&self, p: &Pose) -> Vec3 {
        self.spot(p, self.beak.get())
    }

    /// The food hangs from the pointer. Without one near, it waits in the air before its beak. `free`: people have let
    /// go of it, it stays where it is on the desktop.
    fn hang(&mut self, c: &Ctx, free: bool) {
        let here = |p: Vec2| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit;
        let there = |q: Vec2| c.spot + vec2(q.x, -q.y) * c.unit;
        let first = self.age == 0.0;
        if !free {
            let to = c.hand.pointer.map(here).and_then(|q| {
                let on = on_stage(q);
                (q.distance(on) < if self.held { 1.2 } else { 0.8 }).then_some(on)
            });
            self.held = to.is_some();
            self.taken = if self.held { self.taken + c.dt } else { 0.0 };
            // (Nearer, where there is not so much room: all of it is to be seen. The duck may still be shrinking for that.)
            let aside = ASIDE.min(c.free(self.side) - BROAD[self.kind()]) * self.side * (c.full() / c.unit);
            let to = there(to.unwrap_or(vec2(aside, self.tip(&Pose::default()).y + 0.02 + 0.04 * osc(self.age, 0.7))));
            if first {
                self.grip = to;
            }
            // (It flies to the pointer that takes it, and then it does not let go of that.)
            let half = if self.held { lerp(0.045, 0.012, smooth(0.0, 0.25, self.taken)) } else { 0.10 };
            glide(&mut self.grip.x, to.x, half, c.dt);
            glide(&mut self.grip.y, to.y, half, c.dt);
        }
        let was = self.at;
        self.at = on_stage(here(self.grip));
        // A pendulum: it lags behind the fingers and swings on.
        let speed = if first || c.dt <= 0.0 { 0.0 } else { ((self.at.x - was.x) / c.dt).clamp(-9.0, 9.0) };
        if self.held && !first {
            self.waved += self.at.distance(was);
        }
        self.spin -= (speed - self.speed) * 1.3;
        self.speed = speed;
        let (n, w) = ((c.dt * 240.0).ceil().max(1.0), TAU * 1.7);
        for _ in 0..n as i32 {
            self.spin += (-self.swing * w * w - self.spin * 2.0 * 0.15 * w) * c.dt / n;
            self.swing += self.spin * c.dt / n;
        }
        self.swing = self.swing.clamp(-1.1, 1.1);
    }
    /// From the axes of the hanging food to the stage.
    fn hanging(&self) -> Affine3A {
        let (grip, tilt) = GRIP[self.kind()];
        let turn = Quat::from_rotation_z(tilt + self.swing) * Quat::from_rotation_y(0.35 * osc(self.age, 0.35) + self.swing * 0.5);
        let size = self.size() * back_out(self.age / 0.28).max(0.01);
        Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, deep(on_stage(self.at + self.push), NEAR)) * Affine3A::from_translation(-grip.extend(0.0))
    }
    fn hangs(&mut self) {
        let place = self.hanging();
        self.show.push(Thing { what: What::Food(0.0), on: None, place });
    }

    /// Eyes, head and body go after the food; the nearer it is, the wider the beak. Returns where the food is.
    fn want(&mut self, p: &mut Pose, dt: f32) -> Vec3 {
        let food = Vec3::from(self.hanging().translation);
        // Where it hangs its head, what is before its beak is lower, too.
        let low = self.tip(&Pose::default()) - self.beak.get();
        let d = food - look::NODES[Node::Head as usize].0 - low;
        let (keen, half) = (self.brisk * if self.favourite { 1.15 } else { 1.0 }, 0.07 / self.brisk);
        glide(&mut self.turn, d.x.atan2(d.z.max(0.4)), half, dt);
        glide(&mut self.up, d.y.atan2(vec2(d.x, d.z).length()), half, dt);
        let far = food.truncate().distance(self.beak.get().truncate());
        glide(&mut self.eager, smooth(2.3, 0.75, far) * keen, 0.12, dt);
        let (turn, up, eager) = (self.turn, self.up, self.eager);
        let high = eager * smooth(0.10, 0.45, up);
        p.yaw = turn * 0.34;
        p.lean = vec3(-0.12 * eager + 0.45 * up.min(0.0) + 0.10 * high, turn * 0.16, 0.0);
        p.head = vec3((up * 0.62).clamp(-0.55, 0.55), turn * 0.40, 0.06 * osc(self.age, 1.1) * eager);
        let to = Quat::from_rotation_y(-(p.yaw + p.lean.y)) * d.normalize_or(Vec3::Z);
        p.crane = to * (0.17 * eager);
        p.hips = vec3(to.x, 0.0, to.z) * (0.06 * eager);
        // On the tips of its toes, wings whirring.
        p.at.y = 0.10 * high + 0.012 * high * osc(self.age, 9.0);
        for i in 0..2 {
            p.foot[i].pitch = -0.38 * high;
            p.wing[i].raise = 0.30 * eager + (0.55 + 0.45 * osc(self.age + i as f32 * 0.02, 9.0)) * high;
        }
        p.tail = vec2(0.5 * osc(self.age, 4.5) * eager, 0.2 * eager);
        p.squash = 1.0 + 0.05 * eager;
        p.beak = 0.9 * self.brisk * smooth(1.05, 0.35, self.tip(p).distance(food));
        p.face.look = [(turn * 0.75).clamp(-1.0, 1.0), (up * 1.1).clamp(-1.0, 1.0)];
        for e in &mut p.face.eye {
            (e.size, e.upper) = (1.0 + 0.07 * eager, 1.0 + 0.05 * eager);
        }
        p.face.smile = 0.3 + 0.4 * eager;
        food
    }
    /// Stretches, and hops if it must, until the tip of its beak is there (`k` 1).
    fn stretch(&self, p: &mut Pose, to: Vec3, k: f32) {
        let turn = Quat::from_rotation_y(p.yaw + p.lean.y);
        let way = to - self.tip(p);
        let neck = (turn.inverse() * way).clamp_length_max(0.30);
        p.crane += neck * k;
        let hop = (way - turn * neck).truncate() * k;
        p.at += hop.clamp(vec2(-0.5, -p.at.y), vec2(0.5, 0.9));
    }
    /// It is not looking at the food at all. Says so once.
    fn denies(&mut self, c: &mut Ctx) {
        if self.waved >= 0.0 && !self.weary() && c.bubble.words().is_none() {
            (self.waved, self.said, self.hung) = (f32::NEG_INFINITY, self.age, self.hanging().translation.into());
            c.tell(Say::Smells);
        }
    }
    /// It has it between its beak, and comes back with it. `secs`: the way there.
    fn bite(&mut self, c: &mut Ctx, secs: f32) {
        // The pod has to come down to the ground. A weary duck leaves the food where it is.
        let secs = if self.weary() { 0.0 } else if self.kind() == eat::PEAS { secs.max(0.34) } else { secs };
        self.came = (self.hanging(), self.tip(&self.last), secs);
        self.go(Scene::Eat);
        // Not with its mouth full; but what it has only just said can still be read.
        c.bubble.wait(self.said + READ - self.age);
        c.bubble.hush();
        c.soft.bounce(-1.0);
        c.sound(Sound::Crunch, 1.1, 0.55);
        self.spill(c, 3);
    }
    /// Crumbs fly out of its beak to both sides.
    fn spill(&mut self, c: &mut Ctx, n: usize) {
        let rgb = self.what.crumb();
        self.splash(c, self.tip(&self.last).truncate(), rgb, n);
    }
    fn splash(&mut self, c: &mut Ctx, at: Vec2, rgb: u32, n: usize) {
        for _ in 0..n {
            let s = c.rng.sign();
            self.crumbs.push(Crumb {
                at: at + vec2(s * look::BEAK_HALF * c.rng.range(0.45, 0.90), c.rng.range(-0.10, 0.0)),
                v: vec2(s * c.rng.range(0.4, 1.4), c.rng.range(0.4, 1.6)),
                size: c.rng.range(0.022, 0.040),
                rgb,
                t: 0.0,
            });
        }
    }
    /// Crumbs fall, bubbles rise.
    fn fly(&mut self, dt: f32) {
        for q in &mut self.crumbs {
            q.t += dt;
            q.v.y -= 7.5 * dt;
            q.at += q.v * dt;
            if q.at.y < 0.02 && q.v.y < 0.0 {
                (q.at.y, q.v) = (0.02, vec2(0.45 * q.v.x, -0.3 * q.v.y));
            }
            q.at.x = q.at.x.clamp(-WIDE, WIDE);
        }
        self.crumbs.retain(|q| q.t < CRUMB);
        for b in &mut self.bubbles {
            b.2 += dt;
        }
        self.bubbles.retain(|b| b.2 < BUBBLE);
    }

    /// It is down: now it counts.
    fn swallowed(&mut self, c: &mut Ctx) {
        self.points = Some(c.mood.care(Care::Food(self.favourite), c.now));
        c.memory.meals += 1;
        c.asks.push(Ask::Save);
        let hasty = c.mood.meals.iter().filter(|&&m| (0.0..HASTY).contains(&(c.now.unix - m))).count() >= 3;
        self.hics = hasty && c.now.unix >= c.mood.hics;
    }
    /// It is happy. True: that was all.
    fn after(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) -> bool {
        let t = self.t;
        let on = |x: f32| t >= x && t - dt < x;
        // Hearts rise on both sides of its head: above it there may be a bubble.
        let hearts = (self.points.unwrap_or(0.0) / 5.0).ceil() as usize;
        for i in 0..hearts {
            if on(0.18 + 0.16 * i as f32) {
                let (s, out) = ([1.0, -1.0][i % 2], look::CHEEK);
                let at = vec2(s * (out[0] + [0.42, 0.62, 0.36][i / 2 % 3]), out[1] + [0.10, 0.34, 0.52][i / 2 % 3] + 0.10 * s);
                c.fx.pop(Bit::Heart, at, c.rng);
            }
        }
        p.face = Face { smile: 1.0, blush: 1.1, ..Face::default() };
        if self.weary() {
            // A little better already. It looks up at people.
            let warm = smooth(0.2, 1.0, t);
            p.head = vec3(0.09, 0.0, 0.13 * self.side) * warm;
            p.face.look = [0.0, 0.4 * warm];
            if self.favourite {
                p.face.eye = [Eye::HEART; 2];
            }
            if on(0.7) {
                c.tell(if self.favourite { Say::Favourite } else { Say::Rescued });
            }
            t > 2.4
        } else if self.favourite {
            // Up into the air, and once around.
            let (u, spin) = (k!(t; 0.08 0, 0.22 -0.16, 0.42 1, 0.62 1, 0.86 0), smooth(0.24, 0.88, t));
            p.at.y = 0.48 * u.max(0.0);
            p.squash = 1.0 + 0.10 * u + 0.05 * hold(t - 0.86, 0.3, 0.04, 0.2) * -1.0;
            p.yaw = TAU * spin * self.side;
            wings(p, 0.35 + 1.5 * u.max(0.0) + 0.35 * osc(t, 7.0) * hold(t - 0.2, 0.8, 0.1, 0.2), 0.0);
            p.face.eye = [Eye::HEART; 2];
            p.beak = 0.55 * hold(t, 2.3, 0.1, 0.4);
            if on(0.22) {
                c.sound(Sound::Quack, 1.25, 0.8);
                c.soft.bounce(2.0);
            }
            if on(0.86) {
                c.soft.bounce(-2.6);
                c.sound(Sound::Thud, 1.2, 0.45);
                c.tell(Say::Favourite);
            }
            p.tail.x = wig(t, 6.0, 0.9, 1.8);
            t > 2.4
        } else if self.cool {
            if t <= dt {
                self.tidies = !c.night;
            }
            so::afterwards(p, t, self.side, self.tidies);
            if on(0.12) {
                c.tell(Say::So);
            }
            if t <= dt && self.tidies {
                // What has fallen down lies there until it pecks it up.
                let rgb = self.what.crumb();
                for (i, x) in so::PECKS.iter().enumerate() {
                    let at = vec2(self.side * (0.30 + 0.16 * i as f32), 0.03);
                    self.crumbs.push(Crumb { at, v: Vec2::ZERO, size: 0.030, rgb, t: CRUMB - 0.18 - x });
                }
            }
            for x in so::PECKS {
                if on(x) && self.tidies {
                    c.sound(Sound::Chew, 1.3, 0.5);
                }
            }
            // Hiccups do not wait until it has tidied up, nor does its bed.
            t > if self.hics { 0.75 } else if self.tidies && !c.night { so::OVER } else { so::SOON }
        } else {
            // Pats its full belly from both sides, three times.
            const PATS: (f32, f32) = (0.30, 0.36);
            let pat = hold(t, 1.5, 0.18, 0.3);
            let out = 0.5 - 0.5 * ((t - PATS.0) / PATS.1 * TAU).cos();
            wings(p, (0.06 + 0.90 * out) * pat, 0.55 * pat);
            p.lean.x = 0.07 * pat;
            p.head = vec3(-0.07 * pat, 0.0, 0.11 * pat * self.side);
            grin(p, hold(t, 1.7, 0.12, 0.3));
            for i in 0..3 {
                if on(PATS.0 + PATS.1 * i as f32) {
                    c.soft.kick(Node::Belly, vec3(0.0, 0.9, 1.9));
                    c.sound(Sound::DuangBelly, 1.25 + 0.08 * i as f32, 0.22);
                }
            }
            if on(0.30) {
                c.sound(Sound::Chuckle, 1.0, 0.5);
                if !self.hics && c.rng.chance(0.4) {
                    c.tell(Say::Yummy);
                }
            }
            // Hiccups do not wait until it has finished.
            t > if self.hics { 0.75 } else { 1.7 }
        }
    }
    /// Hic! Who was that? It holds its breath, and the biggest one gets out. Well, that was me. And hic.
    fn hiccups(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) -> bool {
        let t = self.t;
        let who = k!(t; 0.62 0, 0.70 1, 0.86 1, 0.94 -1, 1.12 -1, 1.20 0);
        let (holds, shy) = (hold(t - 1.46, 0.48, 0.12, 0.03), hold(t - 2.45, 1.45, 0.15, 0.25));
        p.face = Face { smile: 0.5 - 0.4 * holds, blush: 0.9 + 0.5 * holds.max(shy), look: [who, 0.0], ..Face::default() };
        if holds > 0.5 {
            p.face.eye = [Eye::SQUEEZE; 2];
        }
        p.head = vec3(-0.06 * holds - 0.05 * shy, 0.30 * who, 0.12 * shy * self.side);
        p.breath = 1.4 * holds;
        p.cheek = [0.8 * holds; 2];
        grin(p, shy);
        for (at, big) in HICS {
            hiccup(c, p, t - at, big, dt);
        }
        if t >= 0.55 && t - dt < 0.55 {
            c.mood.hics = c.now.unix + HUSH;
            c.tell(Say::Hiccup);
        }
        let biggest = HICS[2].0 + 0.08;
        if t >= biggest && t - dt < biggest {
            self.spill(c, 6);
        }
        t > 4.1
    }
    /// Walks back to where it stood. True: it is there. If people have put it somewhere else meanwhile, it stays there. (Where it
    /// lives may have moved a little, for a page has another size now and then: it goes to where that is now.)
    fn homewards(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) -> bool {
        let lives = self.start == self.home;
        let way = (if lives { *c.home } else { self.start } - c.spot) / c.unit;
        let far = way.length();
        // (A little short of the place where it lives. Of any other it is not: the next meal begins there, and that would add up.)
        let short = if lives { 0.05 } else { 0.005 };
        if far < short || self.t > 4.0 || !lives && *c.home != self.home {
            return true;
        }
        let go = smooth(0.0, 0.25, self.t) * smooth(0.0, 0.3, far);
        *c.walk += way / far * (1.5 * go.max(0.1) * dt).min(far);
        self.walked += dt;
        eat::waddle(p, self.walked, 1.5, way.x.signum(), go);
        false
    }

    /// "Thank you, really": shakes its head, pushes the food back to people, bows.
    fn full(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) -> bool {
        let t = self.t;
        let on = |x: f32| t >= x && t - dt < x;
        self.want(p, dt);
        self.eager *= 1.0 - smooth(0.4, 0.8, t);
        let s = if self.at.x >= 0.0 { 1.0 } else { -1.0 };
        let i = (s < 0.0) as usize;
        p.beak = 0.0;
        // The wing pushes twice, and the food gives way.
        let push = k!(t; 1.7 0, 1.95 1, 2.1 0.45, 2.35 1, 2.6 0);
        (p.wing[i].raise, p.wing[i].swing) = (0.25 + 1.25 * push, 0.5 * push);
        p.wing[1 - i].raise = 0.12;
        p.lean.z = -0.10 * push * s;
        p.yaw *= 1.0 - 0.7 * smooth(1.6, 1.8, t);
        let bow = hold(t - 3.0, 0.9, 0.2, 0.3);
        p.lean.x = -0.30 * bow;
        p.head.x -= 0.18 * bow;
        p.face = Face { smile: 0.7, blush: 0.9, look: p.face.look, ..Face::default() };
        let no = hold(t - 0.7, 1.0, 0.1, 0.2);
        p.head.y = p.head.y * (1.0 - 0.6 * no) + 0.34 * osc(t - 0.7, 2.6) * no;
        grin(p, hold(t - 0.65, 1.1, 0.12, 0.2).max(bow));
        if on(0.55) {
            c.tell(Say::Full);
            c.sound(Sound::Chuckle, 0.9, 0.5);
        }
        if on(1.95) || on(2.35) {
            self.spin += 4.0 * s;
            c.soft.bounce(-0.6);
            c.sound(Sound::Squeak, 1.1, 0.3);
        }
        self.push = vec2(0.34 * s, 0.10) * (0.5 * smooth(1.8, 2.0, t) + 0.5 * smooth(2.2, 2.4, t));
        if on(2.9) {
            c.sound(Sound::Pop, 0.9, 0.5);
            (0..3).for_each(|_| c.fx.pop(Bit::Puff, on_stage(self.at + self.push), c.rng));
        }
        if t < 2.9 {
            self.hangs();
        }
        t > 3.9
    }
}

/// A hiccup, `u` seconds after it began: a jolt goes through all of it, and the tuft hops.
fn hiccup(c: &mut Ctx, p: &mut Pose, u: f32, big: f32, dt: f32) {
    let h = k!(u; 0 0, 0.05 -0.3, 0.12 1, 0.34 0) * big;
    p.crane.y += 0.09 * h;
    p.head.x += 0.12 * h;
    p.squash += 0.06 * h;
    p.at.y += 0.07 * h.max(0.0);
    p.beak = p.beak.max(0.45 * h);
    p.wing.iter_mut().for_each(|w| w.raise += 0.5 * h.max(0.0));
    if (0.04..0.50).contains(&u) {
        p.face.eye = [Eye { upper: 1.08, lower: 1.05, size: 1.10, ..Eye::OPEN }; 2];
    }
    if u >= 0.05 && u - dt < 0.05 {
        // The burp of the fish, only shorter and higher.
        c.sound(Sound::Ga, 0.70 + 0.20 * big, 0.7);
        c.soft.bounce(1.3 * big);
        c.soft.kick(Node::Belly, vec3(0.0, 0.7, 0.5) * big);
        c.soft.kick(Node::Tuft, vec3(0.4, 2.4, 0.0) * big);
    }
}

/// As far as the food can go.
fn on_stage(p: Vec2) -> Vec2 {
    p.clamp(vec2(-WIDE, LOW), vec2(WIDE, HIGH))
}

/// The place on the stage, so near to us, that is seen at a spot of the picture.
fn deep(at: Vec2, near: f32) -> Vec3 {
    let cam = Cam::new(0.0, 0.0, 1.0, TILT);
    let mut p = at.extend(near);
    for _ in 0..4 {
        let q = cam.at(p);
        p += vec3(at.x - q.x, at.y + q.y, 0.0);
    }
    p
}

/// Food that is held out to it is before its head, not in it, whatever that does and wherever fingers draw it. So much nearer to
/// us along the line on which it is seen, and as much smaller, it looks the same.
fn before(place: Affine3A, rig: &Rig, cam: &Cam) -> Affine3A {
    let [x, y, near, _] = cam.see(place.translation.into());
    let (mid, far) = (vec2(x, y), 0.22 * place.matrix3.x_axis.length() * cam.unit);
    let mut skin = f32::MIN;
    rig.spots(cam, &mut |p| {
        let q = cam.see(p);
        if mid.distance(vec2(q[0], q[1])) < far {
            skin = skin.max(q[2]);
        }
    });
    if skin + CLEAR <= near {
        return place;
    }
    let to = cam.place(mid, skin + CLEAR);
    let pixel = |near: f32| cam.place(vec2(cam.x + 1.0, cam.y), near).x;
    Affine3A { matrix3: place.matrix3 * (pixel(skin + CLEAR) / pixel(near)), translation: to.into() }
}

fn between(a: &Affine3A, b: &Affine3A, t: f32) -> Affine3A {
    let ((s, r, p), (z, q, o)) = (a.to_scale_rotation_translation(), b.to_scale_rotation_translation());
    Affine3A::from_scale_rotation_translation(s.lerp(z, t), r.slerp(q, t), p.lerp(o, t))
}

impl Act for Feed {
    fn name(&self) -> &'static str {
        "feed"
    }
    fn firm(&self) -> bool {
        true
    }
    fn busy(&self) -> bool {
        true
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        Room { left: 2.7, right: 2.7, up: 4.0, down: 0.9 }
    }
    fn mute(&self) -> bool {
        matches!(self.scene, Scene::Snap(_) | Scene::Eat)
    }
    /// A press on the food gives it to the duck.
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        matches!(self.scene, Scene::Want | Scene::Miss | Scene::Snap(_)) && at.distance(self.at) < 0.42
    }
    /// A hiccup makes it longer: the bubble goes up with it, over the tuft.
    fn crown(&self, p: &Pose) -> f32 {
        (self.top + 0.15).max(2.05 + p.at.y)
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.age == 0.0 {
            // One meal after the other: each of them ends where the first one began, however far beside that it still stands. (Back
            // from a trip it stands a little higher, where its nest was. If a game has taken it further up or down, it goes home by
            // itself afterwards.)
            let off = (c.spot - *c.home) / c.unit;
            let near = off.x.abs() < ASIDE && off.y.abs() < 0.3;
            (self.start, self.home) = (if near { *c.home } else { c.spot }, *c.home);
            self.favourite = c.memory.born > 0.0 && food::favourite(c.memory.born) == self.kind();
            self.side = if c.area.x + c.area.w - c.spot.x > c.spot.x - c.area.x { 1.0 } else { -1.0 };
            self.brisk = if c.mood.weak() { 0.4 } else { 1.0 };
            self.chatty = c.rng.chance(0.5);
            if c.mood.full(c.now) {
                self.scene = Scene::Full;
            }
            // (Nobody is cool about the thing he likes best, or without any heart left.)
            self.cool &= !self.favourite && !self.weary();
            c.sound(Sound::Pop, 1.15, 0.7);
        }
        // Somebody pinches its full cheeks: out comes a little of it, and time stands still while it glares.
        let mouth = |r: Region| matches!(r, Region::CheekL | Region::CheekR | Region::Beak | Region::Head);
        let full = self.scene == Scene::Eat && self.points.is_none() && !self.weary();
        if full && self.glare == 0.0 && self.t >= self.glared + AGAIN && c.hand.hold.is_some_and(|h| mouth(h.region)) {
            (self.glare, self.glared) = (GLARE, self.t);
            c.sound(Sound::Puff, 1.0, 0.8);
            self.spill(c, 7);
        }
        self.glare = (self.glare - c.dt).max(0.0);
        let mut dt = if self.glare > 0.0 { 0.0 } else { c.dt };
        // A shrimp goes up to where the words are: ducked and ready to throw, it waits until those begin to go.
        if self.scene == Scene::Eat && self.kind() == eat::SHRIMP && self.t <= eat::DUCKED && self.age < self.said + READ - 0.22 {
            dt = dt.min(eat::DUCKED - self.t);
        }
        self.t += dt;
        self.show.clear();
        let mut p = Pose { curious: 0.0, life: if self.weary() { 1.0 } else { 0.6 }, ..Pose::default() };
        self.worn = Pose { life: p.life, ..Pose::default() };
        c.mood.wear(&mut self.worn);
        // From how it was when the scene began it glides to what that wants, between these moments of it.
        let (mut since, mut blend) = (0.0, 0.16);
        let mut over = false;
        let given = c.touches.iter().any(|t| matches!(t, Touch::Down(_)));
        match self.scene {
            Scene::Want | Scene::Miss | Scene::Snap(_) if given && !self.weary() => {
                let far = self.at.distance(self.tip(&self.last).truncate());
                self.hang(c, true);
                self.want(&mut p, dt);
                self.hangs();
                self.bite(c, 0.14 + 0.12 * far);
            }
            Scene::Want => {
                self.hang(c, false);
                let food = self.want(&mut p, dt);
                let gap = self.tip(&p).distance(food);
                let offered = gap < REACH && self.held;
                self.near = if gap < 1.6 { self.near + dt } else { 0.0 };
                self.ready = if offered { self.ready + dt } else { 0.0 };
                let soon = self.near > NEAR_FOR - EARLY || self.age > self.limit - EARLY;
                if !offered && (self.waved > WAVED && self.age > 1.5 || self.chatty && soon) {
                    self.denies(c);
                }
                if self.cool {
                    so::cool(&mut p, self.age, if food.x < 0.0 { -1.0 } else { 1.0 });
                }
                if self.ready * self.brisk > 0.10 && self.age * self.brisk > if self.cool && !c.night { so::COOL } else { 0.35 } {
                    self.gap = gap;
                    self.go(Scene::Snap(false));
                } else if given || (self.near > NEAR_FOR || self.age > self.limit) && self.age > self.said + READ - 0.7 {
                    // (Until people have read what it says; from here to the bite it is half a second at least.)
                    self.go(Scene::Come);
                }
                self.hangs();
            }
            Scene::Come => {
                self.hang(c, true);
                let food = self.want(&mut p, dt);
                self.hangs();
                blend = 0.25;
                let s = food.x.signum();
                let v = 1.5 * self.brisk;
                // (Once there it is there, and does not ask again how far that is: it turns to us, and its beak draws back a little.)
                self.there |= (food.x - self.tip(&p).x) * s <= BESIDE || self.t * self.brisk >= 1.9;
                if self.there {
                    // The step in which it gets there does not end in the air: the feet come down.
                    self.gait = (self.gait - dt / 0.14).max(0.0);
                } else {
                    self.gait = 1.0;
                    *c.walk += vec2(s * v * smooth(0.0, 0.2, self.t) * dt, 0.0);
                    self.walked += dt;
                }
                if self.gait > 0.0 {
                    let (head, crane) = (p.head, p.crane);
                    eat::waddle(&mut p, self.walked, v, s, 0.7 * smooth(0.0, 1.0, self.gait));
                    (p.head.x, p.crane) = (head.x, crane);
                }
                // It snaps while they still do.
                if self.there && self.t > 0.3 {
                    self.go(Scene::Snap(true));
                }
            }
            Scene::Snap(sure) => {
                self.hang(c, sure);
                let food = self.want(&mut p, dt);
                let (u, gap) = (self.t * self.brisk, self.tip(&p).distance(food));
                self.stretch(&mut p, food, k!(u; 0 0, 0.11 -0.30, 0.21 1));
                p.beak = k!(u; 0 0.5, 0.11 0.75, 0.21 1) * self.brisk;
                p.squash -= 0.07 * k!(u; 0 0, 0.11 1, 0.21 -0.6);
                blend = 0.06;
                self.hangs();
                if u > HIT {
                    if sure || gap < self.gap + LOST {
                        self.last = p;
                        self.bite(c, 0.24);
                    } else {
                        self.go(Scene::Miss);
                        self.limit = (self.limit + 2.0).min(14.0);
                        c.sound(Sound::Tick, 0.7, 0.6);
                        c.soft.kick(Node::Beak, vec3(0.0, 0.6, 0.8));
                    }
                }
            }
            Scene::Miss => {
                self.hang(c, false);
                self.hangs();
                if self.t < 0.22 {
                    // Snapped at nothing. It needs a moment to believe it.
                    p = self.from;
                    p.beak = 0.0;
                    p.face.eye = [Eye { upper: 1.08, lower: 1.05, size: 1.1, ..Eye::OPEN }; 2];
                } else {
                    if self.weary() {
                        p.head.x = -0.22;
                    } else {
                        glare(&mut p, 1.0);
                    }
                    (since, blend) = (0.22, 0.42);
                }
                if self.t > 1.05 {
                    (self.near, self.ready) = (0.0, 0.0);
                    self.go(Scene::Want);
                }
            }
            Scene::Eat => {
                let (gulp, len) = self.times();
                self.eat(c, &mut p, dt);
                self.gulp(c, &mut p, self.t - gulp, dt);
                if self.glare > 0.0 {
                    glare(&mut p, smooth(0.0, 0.2, self.glare) * smooth(GLARE, GLARE - 0.12, self.glare));
                }
                if self.t > len {
                    self.go(Scene::After);
                }
            }
            Scene::After => {
                blend = 0.22;
                if self.after(c, &mut p, dt) {
                    self.go(if self.hics { Scene::Hics } else { Scene::Home });
                }
            }
            Scene::Hics => {
                if self.hiccups(c, &mut p, dt) {
                    self.go(Scene::Home);
                }
            }
            Scene::Home => over = self.homewards(c, &mut p, dt),
            Scene::Full => {
                self.hang(c, false);
                over = self.full(c, &mut p, dt);
            }
        }
        self.fly(c.dt);
        self.last = self.from.mix(&p, smooth(since, blend, self.t));
        self.top = self.spot(&self.last, self.crown.get()).y * (1.0 + c.soft.squash);
        *c.pose = self.last;
        self.age += c.dt.max(1e-6);
        if over { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        if dt == 0.0 {
            self.crumbs.iter_mut().for_each(|q| q.t = q.t.max(CRUMB - PACK));
            self.bubbles.iter_mut().for_each(|b| b.2 = b.2.max(BUBBLE - PACK));
        }
        self.fly(dt);
        self.left -= dt;
        self.left > 0.0 && !(self.show.is_empty() && self.crumbs.is_empty() && self.bubbles.is_empty())
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.beak.set(rig.rest(Hook::Beak));
        self.crown.set(rig.rest(Hook::Crown));
        let size = Affine3A::from_scale(Vec3::splat(smooth(0.0, PACK, self.left).max(0.01)));
        for q in &self.show {
            let place = q.on.map_or(q.place, |h| rig.hook(h) * q.place);
            let cam = &if q.on == Some(Hook::Crown) { cam.worn() } else { *cam };
            match q.what {
                What::Food(eaten) => {
                    let (mut from, beak, secs) = self.came;
                    from.translation += rig.hook(Hook::Beak).translation - glam::Vec3A::from(beak);
                    let place = if self.scene == Scene::Eat && self.t < secs {
                        between(&before(from, rig, cam), &place, smooth(0.0, secs, self.t))
                    } else if q.on.is_none() && (self.scene != Scene::Eat || self.weary()) {
                        // (Without any heart left it nibbles at what goes on hanging there.)
                        before(place, rig, cam)
                    } else {
                        place
                    };
                    self.what.draw(rig, &(place * size), eaten, cam);
                }
                What::Loose(l) => food::loose(l, rig, &(place * size), cam),
            }
        }
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        // What it says does not hide the food. (It stays where there was room when it began: nobody could read words that give way
        // to every move of the fingers.)
        if self.age < self.said + 4.0 && !matches!(self.scene, Scene::After | Scene::Hics | Scene::Home) {
            keep_clear(Rect::around(cam.at(self.hung), Vec2::splat(0.24 * self.size() * cam.unit)));
        }
        for q in &self.crumbs {
            let (mid, r, a) = (cam.at(q.at.extend(0.9)), q.size * cam.unit, smooth(CRUMB, CRUMB - 0.3, q.t));
            c.shape(mid, r + 1.0, ink(q.rgb, a), |p| canvas::circle(p, r));
            c.shape(mid - Vec2::splat(0.3 * r), 0.4 * r + 1.0, ink(0xFFFFFF, 0.55 * a), |p| canvas::circle(p, 0.32 * r));
        }
        // The bubbles of a burp: clear in the middle, white at the rim, one glint.
        for &(at, size, t) in &self.bubbles {
            let up = at + vec2(at.x * 0.5 * t + 0.06 * (t * 5.0 + size * 90.0).sin(), 0.62 * t);
            let burst = smooth(BUBBLE - 0.08, BUBBLE, t);
            let (r, a) = (size * cam.unit * smooth(0.0, 0.25, t) * (1.0 + 0.25 * burst), 1.0 - burst);
            c.wash(cam.at(up.extend(0.9)), r + 1.0, |p| {
                let q = p / r.max(0.5);
                let d = q.length();
                let n = (1.0 - d * d).max(0.0).sqrt();
                let glint = smooth(0.24, 0.14, q.distance(vec2(-0.35, -0.42))) * 0.9;
                let rim = 0.20 + 0.75 * (1.0 - n).powf(1.6);
                let on = (r - p.length() + 0.5).clamp(0.0, 1.0) * a;
                if glint > rim { (0xFFFFFF, glint * on) } else { (if d > 0.86 { 0xF2FCFF } else { 0x8FD3FF }, rim * on) }
            });
        }
    }
}

/// Looks at whoever did that.
fn glare(p: &mut Pose, k: f32) {
    p.head = p.head.lerp(vec3(-0.06, 0.0, 0.10), k);
    p.yaw *= 1.0 - k;
    p.lean = p.lean.lerp(Vec3::ZERO, k);
    p.beak *= 1.0 - k;
    let e = Eye { upper: 0.60, lower: 0.95, tilt: -0.12, ..Eye::OPEN };
    p.face = p.face.mix(&Face { brow: 1.0, worry: -1.0, smile: -0.5, blush: 0.9, ..Face::both(e) }, k);
    for w in &mut p.wing {
        w.raise += (0.35 - w.raise) * k;
    }
}

impl Feed {
    /// Swallowing: `u` seconds since. A lump goes down its neck, and the belly takes it: duang.
    fn gulp(&mut self, c: &mut Ctx, p: &mut Pose, u: f32, dt: f32) {
        if !(-0.2..1.4).contains(&u) {
            return;
        }
        let big: f32 = if self.weary() { 0.8 } else if self.kind() == eat::FISH { 1.7 } else { 1.0 };
        let long = 0.42 * big;
        // From the front nobody would see the lump: it turns aside for it.
        if let Some(aside) = eat::ASIDE[self.kind()].filter(|_| !self.weary()) {
            p.yaw += (aside * self.side - p.yaw) * hold(u + 0.18, long + 0.34, 0.18, 0.20);
        }
        p.breath += 1.8 * big * k!(u - long; -0.10 0, 0.05 1, 0.45 0);
        p.head.x += k!(u; -0.2 0, -0.03 -0.16, 0.12 0.12, 0.45 0);
        p.crane.y += k!(u; -0.2 0, -0.03 -0.03, 0.14 0.05, 0.45 0);
        p.beak *= 1.0 - hold(u + 0.15, 0.5, 0.1, 0.1);
        if u >= 0.0 && u - dt < 0.0 {
            c.sound(Sound::Gulp, 1.0 / big.sqrt(), 0.8);
            self.swallowed(c);
        }
        p.gulp = part(0.0, long, u);
        if u >= long && u - dt < long {
            c.soft.kick(Node::Belly, vec3(0.0, -1.2, 1.6) * big);
            c.soft.bounce(-1.7 * big);
            c.sound(Sound::DuangBelly, 1.1 / big.sqrt(), 0.4);
        }
        p.squash += 0.04 * bump(u / long);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Area, Pet, Pointer};
    use crate::raster::Raster;
    use crate::util::Now;
    use std::rc::Rc;

    /// A meal that tells us when its food is not in the beak yet.
    struct Spied(Feed, Rc<Cell<bool>>);
    impl Act for Spied {
        fn name(&self) -> &'static str {
            self.0.name()
        }
        fn firm(&self) -> bool {
            self.0.firm()
        }
        fn room(&self) -> Room {
            self.0.room()
        }
        fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
            self.0.wants(at, on)
        }
        fn step(&mut self, c: &mut Ctx) -> Flow {
            let flow = self.0.step(c);
            let f = &self.0;
            self.1.set(!f.show.is_empty() && if f.scene == Scene::Eat { f.t < f.came.2 } else { f.scene != Scene::After });
            flow
        }
        fn props(&self, rig: &mut Rig, cam: &Cam) {
            self.0.props(rig, cam);
        }
    }

    /// How many pixels of food there are, and how many of them the duck hides. (Not with its beak: that closes around it.)
    fn hidden(p: &mut Pet, r: &mut Raster) -> [usize; 2] {
        let (w, h, unit) = (r.w, r.h, p.unit());
        let cam = Cam::new(w as f32 / 2.0, h as f32 - 60.0, unit, TILT);
        p.rig.bend(&p.pose, &p.soft, &cam);
        p.rig.pin(&p.pose, &p.soft);
        p.act.props(&mut p.rig, &cam);
        let [food, all] = [false, true].map(|duck| {
            let mut px = vec![[0; 4]; w * h];
            p.rig.draw(r, &mut px, &p.pose, duck, unit);
            px
        });
        let there: Vec<usize> = (0..w * h).filter(|&i| food[i][3] > 200).collect();
        let gone = there.iter().filter(|&&i| (0..3).any(|k| food[i][k].abs_diff(all[i][k]) > 24)).filter(|&&i| {
            !matches!(p.rig.pick((i % w) as f32 + 0.5, (i / w) as f32 + 0.5), Some((Region::Beak, ..)))
        });
        [there.len(), gone.count()]
    }

    /// From there towards the middle of the duck until skin is met.
    fn onto(mut p: Vec3, to: Vec3) -> Vec3 {
        let way = (to - p).normalize();
        for _ in 0..200 {
            p += way * look::skin(p) * 0.8;
        }
        p
    }

    /// Whatever fingers do to it while food is held out to it: they come with the food, or before it is there, press its beak,
    /// its brow, a cheek, its belly, and draw at it. All of the food stays before it, until its beak has it.
    #[test]
    fn food_is_held_before_its_head_and_not_in_it() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut r = Raster::new(560, 420);
        let mut bad = vec![];
        let mut worst = [0.0f32; 4];
        for food in 0..food::NAMES.len() {
            let spots = [
                ("beak", onto(vec3(0.05, look::JAW.y + 0.05, 2.0), look::JAW), vec2(20.0, 25.0)),
                ("brow", onto(vec3(0.05, look::EYE[1] + 0.32, 2.0), vec3(0.0, look::NECK.y + 0.4, 0.0)), vec2(15.0, -40.0)),
                ("cheek", onto(vec3(1.4, look::CHEEK[1], 1.0), vec3(0.15, look::CHEEK[1], 0.1)), vec2(45.0, 0.0)),
                ("belly", onto(vec3(0.1, look::HIP.y + 0.24, 2.0), vec3(0.0, look::HIP.y + 0.24, 0.0)), vec2(0.0, 45.0)),
            ];
            for (k, (name, spot, way)) in spots.into_iter().enumerate() {
                for from in [0.10, 0.45, 0.90] {
                    let mut p = Pet::new(3, noon);
                    p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
                    p.spot = vec2(800.0, 700.0);
                    p.settings.talk = false;
                    p.come_home();
                    let out = Rc::new(Cell::new(false));
                    p.play(Box::new(Spied(Feed::new(food as u8), out.clone())), 0.2);
                    let mut at = Vec2::ZERO;
                    for n in 1..=((from + 1.6) * 60.0) as usize {
                        let t = n as f32 / 60.0;
                        let now = |x: f32| t >= x && t - 1.0 / 60.0 < x;
                        if now(from) {
                            at = p.where_is(spot);
                            p.pointer(Pointer::Move(at));
                        }
                        if now(from + 0.07) {
                            p.pointer(Pointer::Down(at));
                        }
                        if t > from + 0.4 {
                            p.pointer(Pointer::Move(at + way * smooth(0.0, 0.2, t - from - 0.4)));
                        }
                        if now(from + 1.2) {
                            p.pointer(Pointer::Up(at + way));
                        }
                        p.tick(1.0 / 60.0, noon.later(t as f64));
                        if t >= from && n % 4 == 0 && out.get() {
                            let [all, gone] = hidden(&mut p, &mut r);
                            let much = gone as f32 / all.max(1) as f32;
                            worst[k] = worst[k].max(much);
                            if much > 0.04 {
                                bad.push(format!("{}, its {name} pressed after {from} s: {:.0} % of it is hidden at {t:.2} s", food::NAMES[food], much * 100.0));
                            }
                        }
                    }
                }
            }
        }
        println!("hidden at worst, by what is pressed: {worst:?}");
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }
}
