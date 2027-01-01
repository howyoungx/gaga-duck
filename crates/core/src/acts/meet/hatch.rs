//! Out of the egg: once in its life, and the first thing people see of it.
//!
//! The egg goes by its own clock, which stands still while nobody can see it. It comes out by itself; every press takes
//! it a good step further, and the third one opens it. Then follows a scene (seconds since the shell gave way), and then
//! it goes after the pointer. From the first moment to the end of its first words it takes less than twelve seconds.
//! Whoever goes on pressing, or wants something of it, sees the scene in a hurry; and it can be lifted out of its shell.
use super::{gaze, shake, toward, wear, Act, Ctx, Flow, Room, Touch, BESIDE, TOP};
use crate::acts::follow::Follow;
use crate::acts::keys::{k, osc, wig, wings, UP};
use crate::canvas::Canvas;
use crate::face::EYE_H;
use crate::fx::Bit;
use crate::lines::Say;
use crate::look;
use crate::mien;
use crate::pet::Ask;
use crate::pose::Pose;
use crate::props::egg::{self, HIGH, RIM, THICK, WAIST, WIDE};
use crate::rig::{Cam, Hook, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, bump, glide, hold, lerp, part, smooth, Rng, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::TAU;

/// It falls gently.
const G: f32 = 9.0;
/// It stands on the ground; by itself: the first line, the crack all round, a peep out, the last pecks, out. (Seconds; a
/// press goes on from there.)
const STANDS: f32 = 1.2;
const LINE: f32 = 1.80;
const RING: f32 = 2.62;
const PEEKS: f32 = 2.90;
const PECKS: f32 = 4.18;
const OUT: f32 = 4.72;
/// What goes on inside: when, a push to the side, a push up, how loud a peep.
const STIR: &[(f32, f32, f32, f32)] = &[
    (1.24, 1.9, 0.0, 0.0),
    (1.60, -2.6, 0.0, 0.0),
    (4.14, 1.3, 0.62, 0.0),
    (4.30, -1.5, 0.78, 0.8),
    (4.49, 1.4, 1.00, 0.0),
];
/// Scene: the shell gives way; the lid is back, on its head; it sees who is there; off with the lid; all dry; the first
/// step of its life; it stands, and speaks; the scene is over.
const BURST: f32 = 0.24;
const HAT: f32 = 1.02;
const SEES: f32 = 2.20;
const OFF: f32 = 3.62;
const DRY: f32 = 4.46;
const STEP: f32 = 4.98;
const SAYS: f32 = 6.42;
const END: f32 = 7.6;
/// In a hurry it goes so many times as fast. A press on the newborn takes it on to the next one of these.
const RUSH: f32 = 3.0;
const BEATS: [f32; 3] = [SEES, OFF, DRY];
/// Lifted out of its shell: that is gone in so many seconds.
const PACKS: f32 = 0.3;
/// The picture of the scene goes so far to both sides.
const SIDE: f32 = 2.9;
/// Its first step takes it so far to one side, with a wing stretched out.
const REACH: f32 = 2.1;
/// How deep the newborn sits in the lower half.
const SEAT: f32 = 0.20;
/// So far above the middle of its eyes the lid ends in front, when it sits straight (duck units of its own size).
const BRIM: f32 = 0.72 * EYE_H;

/// How small the newborn has to be to fit its shell, and where the top of its head is (at rest): from the shapes of
/// look.rs, whatever they are.
#[derive(Clone, Copy)]
struct Fit {
    size: f32,
    crown: f32,
    /// How far in front the eyes are.
    face: f32,
}

impl Fit {
    fn new() -> Self {
        let from = |start: Vec3, way: Vec3| {
            let mut d = 0.0;
            for _ in 0..60 {
                d += look::skin(start - way * d).max(0.0);
            }
            (start - way * d).dot(way)
        };
        let wide = |y: f32| (0..9).map(|i| Vec3::new((i as f32 * 0.35).cos(), 0.0, (i as f32 * 0.35).sin())).map(|w| from(w * 1.6 + Vec3::Y * y, w)).fold(0.0, f32::max);
        let head = [0.0, 0.1, 0.2].map(|d| wide(look::EYE[1] + d)).into_iter().fold(0.0, f32::max);
        let body = [0.3, 0.45, 0.6].map(wide).into_iter().fold(0.0, f32::max);
        let face = from(vec3(look::EYE[0], look::EYE[1], 1.6), Vec3::Z);
        Fit { size: (0.565 / head).min(0.575 / body).min(1.0), crown: from(Vec3::Y * 3.0, Vec3::Y), face }
    }
}

pub struct Egg {
    fit: Fit,
    /// Seconds it has stood there for somebody to see; since the shell gave way.
    t: f32,
    out: Option<f32>,
    /// 0 whole, 1 a line, 2 a crack all round. Presses that wait for their turn; seconds since the last crack.
    stage: u8,
    due: u8,
    since: f32,
    cracks: f32,
    /// Height above the ground and how fast it rises; squashed; leaning to the left of the picture, and to us.
    y: f32,
    vy: f32,
    flat: Wob,
    roll: Wob,
    nod: Wob,
    /// Pressed: where (desktop pixels from the spot), and whether it has been carried since.
    held: Option<(Vec2, bool)>,
    /// The lid stands open a little: it peeps out.
    peek: f32,
    /// The side the pointer is on.
    side: f32,
    /// How crooked the lid sits on its head, and where it was drawn last.
    tilt: Wob,
    hat: Cell<Option<Affine3A>>,
    chips: Vec<Chip>,
    shards: Vec<Shard>,
    startled: f32,
    /// The scene runs until then. Pulled up by the fingers, it comes along; seconds since then.
    rush: f32,
    gives: bool,
    packed: f32,
    /// The eye that can be seen, on the stage, and how bright it flashes.
    spark: (Vec3, f32),
}

impl Egg {
    pub fn new() -> Self {
        Egg {
            fit: Fit::new(),
            t: 0.0,
            out: None,
            stage: 0,
            due: 0,
            since: 9.0,
            cracks: 0.0,
            y: 1.2,
            vy: 0.0,
            flat: Wob::default(),
            roll: Wob { x: -0.06, v: 0.0 },
            nod: Wob::default(),
            held: None,
            peek: 0.0,
            side: 1.0,
            tilt: Wob::default(),
            hat: Cell::new(None),
            chips: Vec::new(),
            shards: Vec::new(),
            startled: 0.0,
            rush: 0.0,
            gives: false,
            packed: 0.0,
            spark: (Vec3::ZERO, 0.0),
        }
    }

    /// In the shell, and nothing of it can be seen but through a gap.
    fn shut(&self) -> bool {
        self.out.is_none_or(|o| o < BURST)
    }

    /// How tall its shell is just now, pressed flat or drawn out. 1: as it stands there.
    fn tall(&self) -> f32 {
        (1.0 + self.flat.x).clamp(0.6, 1.4)
    }

    /// From the egg's own axes to the stage: it rolls on its round bottom.
    fn place(&self) -> Affine3A {
        let s = self.tall();
        let up = Vec3::Y * WAIST;
        Affine3A::from_translation(vec3(-WAIST * self.roll.x, self.y, WAIST * self.nod.x))
            * Affine3A::from_scale(vec3(1.0 / s.sqrt(), s, 1.0 / s.sqrt()) * back_out(self.t / 0.24) * self.rests())
            * Affine3A::from_translation(up)
            * Affine3A::from_quat(Quat::from_rotation_z(self.roll.x) * Quat::from_rotation_x(self.nod.x))
            * Affine3A::from_translation(-up)
    }

    /// The crack goes on.
    fn crack(&mut self, c: &mut Ctx) {
        self.stage += 1;
        self.since = 0.0;
        self.flat.v -= [2.4, 3.2, 3.8, 1.5][self.stage.min(3) as usize];
        self.t = self.t.max([0.0, LINE, RING, PECKS][self.stage.min(3) as usize]);
        let n = self.stage as f32;
        c.sound(Sound::Crack, 1.30 - 0.12 * n, 0.55 + 0.15 * n);
        for _ in 0..self.stage + 1 {
            let x = c.rng.range(-0.4, 0.5);
            self.chips.push(Chip::new(vec3(x, self.y + RIM, 0.5), vec3(x * 1.6, c.rng.range(1.0, 2.0), 1.2), 0.7, c.rng));
        }
        if self.stage == 3 {
            self.out = Some(0.0);
        }
    }

    /// Fingers on the egg: a short press cracks it, a pull carries it.
    fn hand(&mut self, c: &mut Ctx) {
        for t in c.touches {
            match *t {
                Touch::Down(at) => self.held = Some((vec2(at.x, -at.y) * c.unit, false)),
                Touch::Up(at) => match self.held.take() {
                    Some((_, true)) => *c.home = c.spot,
                    Some(_) => {
                        self.due += 1;
                        self.roll.v += at.x.signum() * 1.2;
                    }
                    None => {}
                },
                _ => {}
            }
        }
        if let (Some((from, carried)), Some(p)) = (&mut self.held, c.hand.pointer) {
            let d = (p - *from - c.spot) / c.unit;
            *carried |= d.length() > 0.10;
            if *carried {
                *c.walk += d;
                // It hangs back behind the fingers.
                self.roll.v += (d.x * 3.0).clamp(-0.8, 0.8);
            }
        }
    }

    /// Falls, bounces twice, rocks until it stands. (Out of the last knock it lands while the shell gives way.)
    fn fall(&mut self, c: &mut Ctx, dt: f32) {
        self.vy -= G * dt;
        self.y += self.vy * dt;
        if self.y < 0.0 {
            self.y = 0.0;
            if self.vy < -0.7 {
                let v = -self.vy;
                self.flat.v -= v * 0.75;
                self.roll.v += if v > 3.0 { 2.1 } else { -1.5 } * v / 4.0;
                self.nod.v += 0.8;
                c.sound(Sound::Thud, 1.25, (v * 0.09).min(0.5));
                self.vy = v * 0.42;
            } else {
                self.vy = 0.0;
            }
        }
    }

    /// While it is an egg.
    fn wait(&mut self, c: &mut Ctx, dt: f32) {
        let before = self.t;
        // Its clock stands still while nobody is there to see it, and while it is carried about.
        if self.t < STANDS || c.world.quiet < 90.0 && !matches!(self.held, Some((_, true))) {
            self.t += dt;
        }
        let t = self.t;
        let now = |at: f32| t >= at && before < at;
        self.fall(c, dt);
        let down = self.y == 0.0 && t > STANDS;
        for &(at, push, up, peep) in STIR {
            // (As good as down: the last small bounce of the knock before is still under way.)
            if now(at) && self.y < 0.03 && t > STANDS {
                self.roll.v += push;
                self.nod.v += push.abs() * 0.4;
                if up > 0.0 {
                    self.vy = up;
                    self.flat.v += up;
                    c.sound(Sound::Crack, 1.5, 0.30 + 0.12 * up);
                    self.chips.push(Chip::new(vec3(c.rng.range(-0.3, 0.3), RIM, 0.5), vec3(0.4 * push, 1.4, 1.0), 0.6, c.rng));
                }
                if peep > 0.0 {
                    self.peep(c, peep);
                }
            }
        }
        self.since += dt;
        if self.since >= 0.42 && self.since - dt < 0.42 && self.stage > 0 {
            // An answer from inside.
            self.roll.v += c.rng.sign() * 2.4;
            self.flat.v += 1.2;
            self.peep(c, 0.55 + 0.15 * self.stage as f32);
        }
        // Every press is answered, but not faster than eyes can follow.
        if self.due > 0 && down && self.since > 0.28 {
            self.due -= 1;
            self.crack(c);
        } else if self.stage == 0 && t >= LINE || self.stage == 1 && t >= RING {
            self.crack(c);
        } else if t >= OUT && c.world.typing {
            // They have their hands full. It looks out again, and tries again, until they look up.
            self.t = PEEKS;
        } else if t >= OUT {
            self.stage = 2;
            self.crack(c);
        }
        self.peek = if self.stage == 2 && self.out.is_none() { k!(t; 2.92 0, 3.1 0.8, 3.2 1, 3.98 1, 4.1 0) } else { 0.0 };
        if now(4.1) && self.stage == 2 {
            self.flat.v -= 1.6;
            c.sound(Sound::Bonk, 1.4, 0.2);
        }
        let goal = if self.out.is_some() { 1.0 } else { [0.0, 0.32, 0.86, 1.0][self.stage.min(3) as usize] + 0.14 * smooth(PECKS, OUT, t) };
        // (A crack does not heal.)
        let goal = goal.max(self.cracks);
        glide(&mut self.cracks, goal, 0.05, dt);
    }

    /// Through the shell.
    fn peep(&mut self, c: &mut Ctx, gain: f32) {
        c.sound(Sound::Peep, 0.82, gain);
    }

    /// What can be seen of it through the gap: so small that its eyes are where the gap is. It is pressed flat along with its
    /// shell, or the tip of its curl would come out through the top.
    fn peeping(&self, p: &mut Pose) {
        let (t, s, low) = (self.t, self.tall(), 0.10);
        p.at = vec2(-WAIST * self.roll.x, low * s);
        p.size = (RIM + 0.075 - low) / look::EYE[1];
        p.squash = s;
        tuck(p, 1.0);
        // Its wings lie close to it, or their tips would look out on both sides.
        wings(p, -0.22, 0.0);
        mien::ASLEEP.on(p, k!(t; 3.06 1, 3.14 0, 3.30 0, 3.35 1, 3.41 0));
        gaze(p, vec2(k!(t; 3.46 0, 3.5 -0.9, 3.7 -0.9, 3.75 0.9, 3.95 0.9, 3.99 0), 0.1), vec2(k!(t; 3.46 0, 3.58 -0.4, 3.76 0.4, 3.99 0), 0.0));
        (p.life, p.curious) = (0.0, 0.0);
    }

    /// The scene, `o` seconds after the shell gave way.
    fn scene(&mut self, c: &mut Ctx, o: f32, dt: f32) {
        let now = |at: f32| o >= at && o - dt < at;
        let away = -self.side;
        if now(BURST) {
            self.burst(c);
        }
        // Everything about the lid.
        if now(HAT) {
            self.tilt = Wob { x: 0.0, v: 3.0 };
            c.sound(Sound::Bonk, 1.1, 0.35);
            c.soft.bounce(-1.2);
        }
        if now(OFF) {
            self.throw(away);
            c.sound(Sound::Flap, 1.2, 0.4);
            c.soft.kick(Node::Tuft, vec3(away * 2.0, 1.0, 0.0));
        }
        if now(DRY) {
            self.fall_apart();
            c.sound(Sound::Pop, 0.8, 0.5);
            c.sound(Sound::Crack, 0.9, 0.8);
            c.soft.shake(vec3(0.0, 1.6, 0.8));
            for i in 0..8 {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                self.chips.push(Chip::new(vec3(0.5 * s, 0.45, 0.4), vec3(s * c.rng.range(0.8, 1.8), c.rng.range(1.0, 2.6), 0.6), 0.9, c.rng));
            }
        }
        if now(SEES) {
            c.sound(Sound::Ding, 1.2, 0.35);
        }
        if now(SEES + 0.26) {
            c.sound(Sound::Peep, 1.12, 1.0);
        }
        if now(SEES + 0.42) {
            // Not where the button of the answer hangs.
            c.fx.pop(Bit::Heart, vec2(-BESIDE * 0.85, SEAT + look::EYE[1] * self.fit.size), c.rng);
        }
        if now(OFF + 0.18) {
            c.sound(Sound::Shake, 1.1, 0.5);
        }
        if now(STEP + 0.50) || now(STEP + 0.78) {
            c.sound(Sound::Flap, 1.1, 0.4);
        }
        if now(STEP + 1.12) {
            c.sound(Sound::Thud, 1.2, 0.25);
            c.soft.bounce(-1.6);
        }
        if now(SAYS) {
            c.sound(Sound::Peep, 1.0, 1.0);
            self.speak(c);
        }
        self.tilt.step(k!(o; 2.36 0.46, 2.7 0.56, 3.05 0.56, 3.3 0.48), 2.6, 0.16, dt);
        if o < BURST {
            self.side = toward(c).map_or(1.0, |d| if d.x < 0.0 { -1.0 } else { 1.0 });
            // Where there is no room for a step (on a phone, say) half its face would be off the screen: then the other way.
            if c.free(self.side) < REACH && c.free(-self.side) > c.free(self.side) {
                self.side = -self.side;
            }
        }
        self.act(c, o);
        // Drops fly off its head, to both sides of where we see it, however it is turned just now.
        if (0..4).any(|i| now(OFF + 0.22 + i as f32 * 0.13)) {
            for s in [-1.0, 1.0] {
                let (out, up) = (c.rng.range(1.5, 1.9), lerp(look::EYE[1], self.fit.crown, c.rng.unit()));
                c.fx.pop(Bit::Drop, c.pose.at + vec2(s * out * look::SHOULDER.x, up) * c.pose.size, c.rng);
            }
        }
    }

    /// Its first words.
    fn speak(&self, c: &mut Ctx) {
        if c.settings.talk {
            c.tell(Say::Born);
        }
    }

    fn burst(&mut self, c: &mut Ctx) {
        c.memory.born = c.now.unix;
        c.asks.push(Ask::Save);
        c.sound(Sound::Crack, 0.95, 1.0);
        c.sound(Sound::Pop, 0.95, 0.8);
        // The push under it, and its first loud word in the open.
        c.sound(Sound::Thud, 1.3, 0.5);
        c.sound(Sound::Peep, 1.25, 1.0);
        for i in 0..14 {
            let a = (i as f32 + c.rng.range(-0.3, 0.3)) / 14.0 * TAU;
            let up = c.rng.range(1.8, 3.8);
            self.chips.push(Chip::new(vec3(a.sin() * 0.5, RIM, a.cos() * 0.5), vec3(a.sin() * c.rng.range(1.0, 1.9), up, a.cos()), 1.0, c.rng));
        }
        for x in [-1.0, 1.0] {
            for y in [1.0, 1.5] {
                c.fx.pop(Bit::Star, vec2(x * BESIDE * 0.9, y), c.rng);
            }
        }
        self.flat.v += 3.0;
        self.roll.v += 1.4;
    }

    /// Pose of the duck in the scene.
    fn act(&mut self, c: &mut Ctx, o: f32) {
        let to = toward(c).unwrap_or(Vec2::ZERO);
        let (side, p) = (self.side, &mut *c.pose);
        let grown = back_out(part(DRY, DRY + 0.36, o));
        let deep = 1.0 - smooth(DRY, DRY + 0.12, o);
        let j = part(BURST, BURST + 0.58, o);
        p.size = lerp(self.fit.size, 1.0, grown);
        p.at = vec2(-WAIST * self.roll.x * deep, SEAT * deep + 0.40 * 4.0 * j * (1.0 - j));
        (p.pivot, p.roll) = (WAIST - SEAT, self.roll.x * deep);
        tuck(p, deep);
        p.squash = k!(o; 0.24 0.8, 0.34 1.15, 0.52 1.04, 0.74 1.08, 0.84 0.78, 0.94 1.04, 1.0 1, 1.08 0.86, 1.22 1.04, 1.34 1,
            2.2 1, 2.32 1.07, 2.62 1.05, 2.86 1, 3.36 1, 3.56 0.90, 3.68 1.05, 3.8 0.95, 4.3 0.98, 4.44 0.86, 4.6 1.08, 4.76 0.94, 4.9 1.02, 5 1);
        // Squeezed through; asleep in the light, with one eye under the rim; the other one opens half way, once more,
        // looks for something, and finds you. What is that on its head? Away with it. Oh, legs! The first step, its heart
        // stands still, and nothing has happened.
        let hid = (side < 0.0) as usize;
        let [dazed, looks] = [mien::SLEEPY, mien::CURIOUS].map(|m| if hid == 0 { m.flip() } else { m });
        wear(p, o, mien::TICKLED, &[
            (HAT, 0.08, mien::ASLEEP), (1.28, 0.12, dazed), (1.54, 0.06, mien::ASLEEP), (1.66, 0.08, looks),
            (SEES, 0.10, mien::SURPRISED), (SEES + 0.22, 0.14, mien::HAPPY), (3.04, 0.10, looks), (3.38, 0.08, mien::TICKLED),
            (DRY - 0.02, 0.10, mien::SURPRISED), (STEP - 0.12, 0.10, looks), (STEP + 0.40, 0.10, mien::STARTLED),
            (STEP + 1.10, 0.16, mien::SMILE), (SAYS - 0.02, 0.10, mien::HAPPY), (SAYS + 0.50, 0.20, mien::SMILE),
        ]);
        if o < OFF {
            // No bigger than the lid that hides it.
            p.face.eye[hid].size *= 0.9;
        }
        // Its eyes jump, the head comes after. First they see nothing, then the pointer.
        let blind = vec2(k!(o; 1.4 0, 1.46 -0.6, 1.62 -0.6, 1.72 0.5, 1.86 0.5), -0.1);
        let (e, h) = (smooth(1.92, 1.98, o), smooth(1.96, 2.3, o));
        let (up, nod) = (k!(o; 3.06 0, 3.12 1, 3.38 1, 3.42 0), k!(o; 3.08 0, 3.24 1, 3.38 1, 3.5 0));
        let down = k!(o; 4.8 0, 4.88 1, 5.1 1, 5.24 0);
        gaze(p, blind.lerp(to, e).lerp(vec2(0.0, 1.0), up).lerp(vec2(0.0, -0.8), down), (blind * 0.4).lerp(to, h).lerp(vec2(0.0, 0.3), nod));
        p.crane.y = 0.06 * k!(o; 2.18 0, 2.3 1, 2.62 1, 2.9 0) - k!(o; 1.0 0, 1.08 0.07, 1.36 0) + 0.05 * k!(o; 4.5 0, 4.6 1, 4.75 0);
        p.head.x += k!(o; 0.24 0.3, 0.7 0.1, 0.84 -0.2, 0.94 0, 1.02 0.04, 1.1 -0.24, 1.36 -0.08, 1.56 -0.22, 1.68 0.04, 1.8 0) - 0.34 * down;
        p.head.z += 0.26 * side * k!(o; 2.38 0, 2.66 1, 3.02 1, 3.14 0);
        // It leans nearer to see better, and back.
        p.crane += vec3(to.x * 0.10, 0.0, 0.08) * k!(o; 1.86 0, 2.12 1, 2.18 1, 2.32 -0.4, 2.6 0);
        // Wings that beat in the air, then lie over the rim; paddling when it is glad.
        let glee = osc(o, 6.0) * (hold(o - 2.46, 0.62, 0.1, 0.2) + 1.6 * hold(o - 0.26, 0.56, 0.1, 0.1));
        wings(p, k!(o; 0.24 1.3, 0.6 1.2, 0.86 0.85, 1.0 0.72, 3.36 0.72, 3.56 0.9, 4.42 0.7, 4.6 1.1, 4.96 0.35, 5.2 0.25) + 0.22 * glee, 0.35 * (1.0 - smooth(4.4, 4.7, o)));
        // Off with the lid; then the wet shake: head first, the rest a moment later.
        let hat = |late: f32| osc(o - 3.50 - late, 4.6) * hold(o - 3.50, 0.34, 0.04, 0.12) * side;
        let wind = k!(o; 3.34 0, 3.48 1, 3.54 0) * side;
        p.head.y += 0.45 * wind - 0.75 * hat(0.0);
        p.head.z += 0.22 * hat(0.04);
        p.lean.y = 0.15 * wind - 0.2 * hat(0.05);
        p.tail.x = wig(o, 6.0, 6.3, 7.1);
        shake(p, o - OFF - 0.16, 0.60);
        p.breath = k!(o; 4.24 0, 4.44 1, 4.6 0.2, 5 0);
        // On its own legs: they hold, more or less.
        let sway = osc(o - 4.7, 1.7) * hold(o - 4.7, 0.6, 0.1, 0.25);
        p.lean.z += 0.14 * sway;
        p.hips.x += -0.05 * sway;
        p.head.z -= 0.12 * sway;
        self.stumble(c, o);
        let p = &mut *c.pose;
        let eye = Rig::place(p, vec3(-side * look::EYE[0], look::EYE[1], self.fit.face));
        self.spark = (eye, hold(o - SEES - 0.02, 0.42, 0.08, 0.26));
        (p.life, p.curious) = (0.4 * smooth(SAYS, END, o), 0.0);
        if self.startled > 0.0 {
            mien::LAUGH.put(p);
        }
    }

    /// The first step of its life.
    fn stumble(&mut self, c: &mut Ctx, o: f32) {
        let (s, u, dt) = (self.side, o - STEP, c.dt);
        let (lead, other) = if s > 0.0 { (0, 1) } else { (1, 0) };
        let p = &mut *c.pose;
        // To the side it goes; then it turns to us, for it has something to say.
        p.yaw = 0.72 * s * k!(u; 0 0, 0.22 1, 1.16 1, 1.42 0);
        // Up with the foot, high as it can; down, and further ahead, to catch the rest of the duck. The other one trails
        // behind on its toes. (Lifted, a foot comes to the front, see `tuck`.)
        let lift = k!(u; 0.06 0, 0.28 1, 0.44 0);
        p.foot[lead].at = vec3(0.0, 0.20 * lift, k!(u; 0.12 0, 0.42 0.20, 0.62 0.44, 1.02 0.44, 1.24 0));
        p.foot[lead].pitch = 0.55 * lift;
        p.lean.z += 0.16 * s * lift;
        let trails = k!(u; 0.44 0, 0.60 1, 0.86 0.9, 1.04 0);
        p.foot[other].at = vec3(0.0, 0.17, -0.30 - 3.6 * 0.17) * trails;
        p.foot[other].pitch = -0.9 * trails;
        // Over it goes, wings like a windmill, hop, hop, and stands.
        let tip = k!(u; 0.40 0, 0.62 -1, 0.78 -0.72, 0.96 -1, 1.16 0.35, 1.26 0.28, 1.46 0);
        // (Its feet stay on the ground: only what is above them leans, and gets ahead.)
        (p.pivot, p.pitch) = (if o > DRY + 0.45 { 0.0 } else { p.pivot }, 0.06 * tip);
        p.lean.x += 0.48 * tip;
        p.hips += vec3(0.0, 0.15, 0.20) * -tip.min(0.0);
        p.head.x += -0.30 * tip * smooth(0.42, 0.62, u);
        let mill = hold(u - 0.44, 0.78, 0.08, 0.12);
        for i in 0..2 {
            let a = (u - 0.44) * 5.0 * TAU + [0.0, 2.4][i];
            p.wing[i].raise += mill * (UP + 0.5 * a.cos());
            p.wing[i].swing += mill * (0.5 * a.sin() - 0.55);
        }
        p.at.y += 0.10 * (bump(part(0.68, 0.86, u)) + 0.8 * bump(part(0.92, 1.10, u)));
        p.squash *= k!(u; 0.32 1, 0.42 0.95, 0.60 1.04, 1.10 1.03, 1.18 0.86, 1.32 1.02, 1.46 1);
        // It really gets on.
        let went = |u: f32| 0.24 * smooth(0.22, 0.44, u) + 0.30 * smooth(0.54, 1.14, u);
        let d = s * (went(u) - went(u - dt));
        c.walk.x += d;
        for q in &mut self.shards {
            q.at.x -= d;
        }
        for q in &mut self.chips {
            q.at.x -= d;
        }
    }

    /// The lid flies off to where the pointer is not.
    fn throw(&mut self, away: f32) {
        let at = self.hat.take().unwrap_or(Affine3A::from_translation(vec3(0.0, 1.4, 0.0)));
        let mut lid = Shard::new(None, at, vec2(away * 2.3, 2.9), -away * 5.0, 2.2);
        // (It may be up in the air already.)
        lid.v.y = lid.v.y.min((2.0 * G * (3.2 - lid.at.y).max(0.0)).sqrt());
        self.shards.push(lid);
    }

    /// The lower half gives way: its two pieces leap aside and roll out of the way. The one that lies where the duck is
    /// going to walk is the first to be gone.
    fn fall_apart(&mut self) {
        let at = self.place();
        for (i, s) in [(0, 1.0), (1, -1.0)] {
            let goes = if s == self.side { 0.75 } else { 1.05 };
            self.shards.push(Shard::new(Some(i), at, vec2(s * 2.8, 1.6), -s * 4.0, goes));
        }
    }

    /// The lid where it sits on the head: its rim just above one eye, deep over the other.
    fn on_head(&self, rig: &Rig) -> Affine3A {
        let h = rig.hook(Hook::Crown);
        let s = self.fit.size;
        let axes = Affine3A { matrix3: h.matrix3 * (1.0 / s), translation: h.translation };
        let down = (self.fit.crown - look::EYE[1]) * s;
        axes * Affine3A::from_translation(vec3(0.0, -down, 0.0)) * Affine3A::from_rotation_z(-self.side * self.tilt.x) * Affine3A::from_translation(vec3(0.0, BRIM * s, 0.0))
    }

    /// How big the shell still is when it is over before its time.
    fn rests(&self) -> f32 {
        1.0 - smooth(0.0, PACKS, self.packed)
    }
}

/// Its feet drawn up into the belly, where the shell gets narrow. (Lifted, a foot comes to the front by 3.6 times as
/// much, see rig.rs; here that would be through the shell.)
fn tuck(p: &mut Pose, much: f32) {
    let up = 2.0 * look::ANKLE.y;
    for (f, s) in p.foot.iter_mut().zip([1.0, -1.0]) {
        f.at = vec3(-0.5 * look::ANKLE.x * s, up, -0.24 - 3.6 * up) * much;
    }
}

impl Act for Egg {
    fn name(&self) -> &'static str {
        "egg"
    }
    /// A pinch does not end it, but whoever pulls at the newborn takes it along.
    fn firm(&self) -> bool {
        !self.gives
    }
    /// Bedtime can wait for this.
    fn busy(&self) -> bool {
        true
    }
    fn shows_duck(&self) -> bool {
        !self.shut() || self.peek > 0.0
    }
    /// The usual shade once it stands on its own feet.
    fn casts(&self) -> bool {
        self.out.is_some_and(|o| o >= DRY)
    }
    fn pace(&self) -> f32 {
        60.0
    }
    fn room(&self) -> Room {
        match self.out {
            None => Room { left: 1.75, right: 1.75, up: if self.t < STANDS { 3.1 } else { 2.75 }, down: 0.45 },
            Some(o) => {
                let lid = self.shards.iter().any(|q| q.half.is_none() && !q.landed);
                Room { left: SIDE, right: SIDE, up: if o < HAT || lid { 4.2 } else { 3.1 }, down: 0.6 }
            }
        }
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        let shell = self.shut() || on.is_none() && at.y < RIM && self.out.is_some_and(|o| o < DRY);
        shell && egg::holds(at - vec2(0.0, self.y))
    }
    /// Its shell bursts, and what is left of that shrinks away.
    fn pack(&mut self, dt: f32) -> bool {
        if let Some(o) = self.out.replace(DRY).filter(|o| *o < DRY) {
            if o < OFF {
                self.throw(-self.side);
            }
            self.fall_apart();
        }
        self.packed += dt;
        self.spark.1 = 0.0;
        self.chips.retain_mut(|q| q.step(dt));
        self.shards.iter_mut().for_each(|q| q.step(dt));
        !(self.shards.is_empty() && self.chips.is_empty()) && self.packed < PACKS
    }
    /// What it says hangs above the lid, as long as it wears it.
    fn crown(&self, p: &Pose) -> f32 {
        let tall = p.size * p.squash;
        let lid = self.out.is_some_and(|o| o < OFF);
        p.at.y + 0.05 + if lid { (look::EYE[1] + BRIM) * tall + HIGH - RIM } else { TOP * tall }
    }

    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        // Nobody could see it: time stands still. This happens only once.
        if c.hidden || c.world.hush {
            c.dt = 0.0;
        }
        let dt = c.dt;
        self.startled = (self.startled - dt).max(0.0);
        if c.poke.is_some() {
            self.startled = 0.5;
            c.sound(Sound::Peep, 1.2, 0.9);
        }
        self.hand(c);
        let pressed = if matches!(self.held, Some((_, false))) { -0.13 } else { 0.0 };
        let anticipates = self.out.map_or(0.0, |o| if o < BURST { -0.16 } else { 0.0 });
        self.flat.step(pressed + anticipates, 3.4, 0.17, dt);
        let tremble = self.out.map_or(0.0, |o| if o < BURST { osc(o, 16.0) * 0.05 } else { 0.0 });
        self.roll.step(tremble, 1.5, 0.11, dt);
        self.nod.step(0.0, 1.7, 0.13, dt);
        self.chips.retain_mut(|q| q.step(dt));
        let Some(mut o) = self.out else {
            self.wait(c, dt);
            c.pose.at = vec2(-WAIST * self.roll.x, self.y);
            if self.peek > 0.0 {
                self.peeping(c.pose);
            }
            return Flow::Stay;
        };
        self.fall(c, dt);
        // Who goes on pressing cannot wait; nor can who wants something of it by now.
        for _ in 0..std::mem::take(&mut self.due) + c.poke.is_some() as u8 {
            self.rush = BEATS.into_iter().find(|b| *b > o.max(self.rush)).unwrap_or(self.rush);
        }
        if c.touches.contains(&Touch::Out) {
            self.rush = END;
        }
        if (HAT..self.rush).contains(&o) {
            c.dt *= RUSH;
        }
        // (In a hurry the pieces of its shell are out of the way sooner as well.)
        self.shards.retain_mut(|q| {
            q.step(c.dt);
            q.left() > 0.0
        });
        o += c.dt;
        if c.hand.hold.is_some() && self.out.is_some_and(|o| o < STEP) {
            // Not a step while somebody holds it.
            o = o.min(STEP - 0.01);
        }
        self.out = Some(o);
        self.scene(c, o, c.dt);
        let pulls = c.hand.far();
        if pulls && !self.gives && o < SAYS {
            self.speak(c);
        }
        self.gives = pulls;
        // It has seen who is there, and keeps to them.
        if o < END { Flow::Stay } else { Flow::Then(Box::new(Follow::new())) }
    }

    fn props(&self, rig: &mut Rig, cam: &Cam) {
        for q in &self.shards {
            q.draw(self.rests(), rig, cam);
        }
        for q in &self.chips {
            q.draw(self.rests(), rig, cam);
        }
        let place = self.place();
        match self.out {
            Some(o) if o >= BURST => {
                if o < DRY {
                    egg::cup(rig, &place, cam);
                }
                if o < OFF {
                    let on = self.on_head(rig);
                    let u = part(BURST, HAT, o);
                    let mut at = on;
                    if u < 1.0 {
                        // The head pushes it up; it flies on like a coin that is tossed, once round, and comes down again.
                        let from = place.transform_point3(Vec3::Y * RIM);
                        let to = Vec3::from(on.translation);
                        let mut mid = from.lerp(to, u) + vec3(0.9 * self.side, 7.4, 0.0) * (u * (1.0 - u));
                        mid.y = mid.y.max(to.y + 0.04 * (1.0 - u));
                        let over = Quat::from_rotation_z(-self.side * TAU * smooth(0.08, 1.0, u)) * Quat::from_rotation_x(-0.5 * bump(u));
                        at = Affine3A::from_rotation_translation(Quat::from_mat3a(&on.matrix3).slerp(Quat::IDENTITY, 1.0 - u) * over, mid);
                    }
                    self.hat.set(Some(at));
                    egg::cap(rig, &(at * Affine3A::from_scale(Vec3::splat(self.rests()))), &cam.worn());
                }
            }
            _ if self.peek > 0.0 => {
                // The lid turns on the back of its rim.
                let back = vec3(0.0, RIM, -(WIDE - THICK));
                let lid = Affine3A::from_translation(back) * Affine3A::from_rotation_x(-0.17 * self.peek) * Affine3A::from_translation(-back);
                egg::ajar(rig, &place, &lid, self.cracks, cam);
            }
            _ => egg::whole(rig, &place, self.cracks, cam),
        }
    }

    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        for q in &self.shards {
            shade(c, cam, vec3(q.at.x, q.at.y - 0.3, q.z), 0.42 * q.left(), self.rests());
        }
        if !self.casts() {
            shade(c, cam, vec3(-WAIST * self.roll.x, self.y, 0.05), 0.62, self.rests());
        }
        // A flash of warm light out of the shell.
        if let Some(o) = self.out {
            let a = bump(part(BURST - 0.05, BURST + 0.30, o));
            if a > 0.0 {
                let (mid, r) = (cam.at(vec3(0.0, 1.0, 0.0)), 1.5 * cam.unit);
                c.wash(mid, r, |p| (0xFFF0B8, 0.75 * a * (1.0 - p.length() / r).max(0.0).powi(2)));
            }
        }
    }

    fn air(&self, c: &mut Canvas, cam: &Cam) {
        // Its eye lights up.
        let (at, a) = self.spark;
        if a > 0.0 {
            let r = cam.unit * 0.30 * a;
            c.wash(cam.at(at + vec3(-0.13 * self.side, 0.08, 0.1)), r, |p| {
                let q = p.abs() / r;
                (0xFFFFFF, (1.0 - q.x.sqrt() - q.y.sqrt()) * 6.0)
            });
        }
    }
}

/// A splinter of shell that flies.
struct Chip {
    kind: usize,
    at: Vec3,
    v: Vec3,
    turn: Quat,
    spin: Vec3,
    size: f32,
    t: f32,
}

impl Chip {
    fn new(at: Vec3, v: Vec3, size: f32, rng: &mut Rng) -> Self {
        let mut r = |a: f32| rng.range(-a, a);
        Chip { kind: (r(1.0) * 50.0).abs() as usize % egg::CHIPS, at, v, turn: Quat::from_rotation_x(r(3.0)), spin: vec3(r(9.0), r(9.0), r(9.0)), size: size * (1.0 + r(0.3)), t: 0.0 }
    }
    fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.v.y -= G * dt;
        self.at += self.v * dt;
        if self.at.y < 0.02 {
            self.at.y = 0.02;
            self.v *= vec3(0.5, -0.3, 0.5);
            self.spin *= 0.4;
        }
        self.turn = Quat::from_scaled_axis(self.spin * dt) * self.turn;
        self.t < 1.2
    }
    fn draw(&self, size: f32, rig: &mut Rig, cam: &Cam) {
        let s = size * self.size * smooth(1.2, 0.9, self.t);
        egg::chip(self.kind, rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(s), self.turn, self.at), cam);
    }
}

/// A big piece that was thrown: flies, lands on its edge, rocks, lies still, and shrinks away.
struct Shard {
    /// Which half of the lower part; None: the lid.
    half: Option<usize>,
    /// From the piece's own axes to its middle, turned as it was when it was thrown.
    pre: Affine3A,
    /// Its outline from the middle, seen from the front.
    hull: Vec<Vec2>,
    /// Its middle may go so far to a side, and all of it is still in the picture; and so near it may roll back.
    far: f32,
    near: f32,
    landed: bool,
    at: Vec2,
    v: Vec2,
    a: f32,
    w: f32,
    z: f32,
    t: f32,
    /// When it begins to shrink.
    goes: f32,
}

impl Shard {
    fn new(half: Option<usize>, place: Affine3A, v: Vec2, w: f32, goes: f32) -> Self {
        let all = egg::hull(half);
        let mid = all.iter().sum::<Vec3>() / all.len() as f32;
        let at = place.transform_point3(mid);
        let pre = Affine3A::from_translation(-at) * place;
        let hull: Vec<Vec2> = all.iter().map(|p| pre.transform_point3(*p).truncate()).collect();
        // (What is nearer to us looks bigger.)
        let far = SIDE - 0.12 - hull.iter().map(|p| p.length()).fold(0.0, f32::max);
        let near = if half.is_none() { 1.7 } else { 0.0 };
        Shard { half, pre, hull, far, near, landed: false, at: at.truncate(), v, a: 0.0, w, z: at.z, t: 0.0, goes }
    }
    /// How much of it is left.
    fn left(&self) -> f32 {
        smooth(self.goes + 0.30, self.goes, self.t)
    }
    fn step(&mut self, dt: f32) {
        self.t += dt;
        if self.half.is_none() {
            // The lid lands further back, where the lower half does not fall on it.
            glide(&mut self.z, -0.95, 0.25, dt);
        }
        // How hard it is to turn.
        const I: f32 = 0.14;
        let n = (dt * 240.0).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.v.y -= G * h;
            let (x, out) = (self.at.x.abs(), self.at.x * self.v.x > 0.0);
            if out || self.landed {
                // It stops softly, before it has gone further than that.
                let left = if out { self.far - x } else { x - self.near };
                let most = 14.0 * left.max(0.0);
                self.v.x = self.v.x.clamp(-most, most);
            }
            self.at += self.v * h;
            self.a += self.w * h;
            let r = Vec2::from_angle(self.a);
            let low = self.hull.iter().map(|p| r.rotate(*p)).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap_or(Vec2::ZERO);
            let deep = self.at.y + low.y;
            if deep >= 0.0 {
                continue;
            }
            self.at.y -= deep;
            self.landed = true;
            let v = self.v + vec2(-low.y, low.x) * self.w;
            if v.y < 0.0 {
                let give = if v.y < -0.5 { 1.42 } else { 1.0 };
                let up = -v.y * give / (1.0 + low.x * low.x / I);
                let along = (-v.x / (1.0 + low.y * low.y / I)).clamp(-0.45 * up, 0.45 * up);
                self.v += vec2(along, up);
                self.w += (low.x * up - low.y * along) / I;
            }
            self.w *= 1.0 - 1.6 * h;
            self.v.x *= 1.0 - 1.2 * h;
        }
    }
    fn draw(&self, size: f32, rig: &mut Rig, cam: &Cam) {
        // (It shrinks to the spot where it lies on the ground.)
        let left = self.left();
        let at = Affine3A::from_scale_rotation_translation(Vec3::splat(size * left), Quat::from_rotation_z(self.a), vec3(self.at.x, self.at.y * left, self.z)) * self.pre;
        match self.half {
            None => egg::cap(rig, &at, cam),
            Some(i) => egg::half(i, rig, &at, cam),
        }
    }
}

/// The shade under a piece of shell that is `at.y` above the ground, as fx.rs makes it for the duck.
fn shade(c: &mut Canvas, cam: &Cam, at: Vec3, wide: f32, left: f32) {
    let k = 1.0 / (1.0 + at.y.max(0.0) * 1.6);
    let r = vec2(wide, 0.21 * wide) * cam.unit * (0.75 + 0.25 * k);
    c.wash(cam.at(at.with_y(0.0)), r.x * 1.3, |p| (0x3A2A1E, (-(p / r).length_squared() * 2.2).exp() * 0.30 * k * left));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, Pointer};
    use crate::rig::{Part, TILT};
    use crate::util::Now;

    /// When the shell has come apart its pieces roll out of the way: none lies before the feet of the duck while it goes.
    /// There they shrink away: we look through none of them, and each takes its shadow along.
    #[test]
    fn the_shell_goes_cleanly() {
        let now = Now { unix: 1.8e9, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        for side in [1.0, -1.0] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Egg::new()), 0.0);
            let (mut i, mut t) = (0, 0.0);
            loop {
                i += 1;
                p.pointer(Pointer::Move(p.spot + vec2(side * 3.0, -1.0) * p.unit()));
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                if p.doing() != "egg" {
                    break;
                }
                // (From now on it stands on its own feet.)
                if !p.act.casts() {
                    continue;
                }
                t += 1.0 / 60.0;
                if i % 3 > 0 {
                    continue;
                }
                let f = p.frame();
                let (w, h) = (f.body.w, f.body.h);
                let on = |p: &[u8; 4]| p[0] > 128;
                let shell = p.rig.fronts(w, h, |_, _, paint| [paint.is_some() as u8 as f32; 3]);
                p.rig.strip();
                let feet = p.rig.fronts(w, h, |mat, _, _| [[Part::FootL as u8, Part::FootR as u8].contains(&mat) as u8 as f32; 3]);
                let hidden = shell.iter().zip(&feet).filter(|(s, f)| on(s) && on(f)).count();
                // Everything flat: shadows are dark, and shells are not.
                let (mut flat, at) = (Canvas::new(w, h), p.spot - p.corner());
                let cam = Cam::new(at.x, at.y, p.unit(), TILT);
                p.act.behind(&mut flat, &cam);
                p.act.front(&mut flat, &cam);
                let glass = flat.px.iter().filter(|p| p[3] > 12 && p[1] as u32 * 2 > p[3] as u32).count();
                let column = |px: &[[u8; 4]], x: usize, there: &dyn Fn(&[u8; 4]) -> bool| px.iter().skip(x).step_by(w).any(there);
                let shells: Vec<bool> = (0..w).map(|x| column(&shell, x, &on)).collect();
                let lost = (0..w).filter(|x| column(&flat.px, *x, &|p| p[3] > 25) && !shells[x.saturating_sub(20)..(x + 21).min(w)].contains(&true)).count();
                assert!(hidden == 0 || t < 0.1, "side {side}, {t:.2} s after it came apart: {hidden} pixels of its feet are behind the shell");
                assert!(glass == 0, "side {side}, {t:.2} s: we look through {glass} pixels of the shell");
                assert!(lost == 0, "side {side}, {t:.2} s: a shadow without a shell, {lost} pixels wide");
            }
        }
    }

    /// Somebody presses it while it peeps out: its shell goes flat, and so does it in there. Nothing of it is to be seen but through
    /// the gap.
    #[test]
    fn it_stays_in_its_shell_when_that_is_pressed() {
        let now = Now { unix: 1.8e9, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let (mut seen, mut bad) = (0, vec![]);
        for press in (186..=240).step_by(6) {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Egg::new()), 0.0);
            // (The finger is gone after a tenth of a second; then the shell shuts, and gives way.)
            for i in 1..=press + 12 {
                let at = p.spot - Vec2::Y * 0.6 * p.unit();
                if i == press {
                    p.pointer(Pointer::Move(at));
                    p.pointer(Pointer::Down(at));
                } else if i == press + 6 {
                    p.pointer(Pointer::Up(at));
                }
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                if i < press || !p.act.shows_duck() {
                    continue;
                }
                seen += 1;
                let (w, h) = { let f = p.frame(); (f.body.w, f.body.h) };
                let who = p.rig.fronts(w, h, |_, _, paint| [if paint.is_some() { 0.5 } else { 1.0 }; 3]);
                // In every column the first thing from above is shell, and so is the last one.
                let bare = |x: &usize| { let mut c = who.iter().skip(*x).step_by(w).filter(|c| c[0] > 100); [c.next(), c.last()].into_iter().flatten().any(|c| c[0] > 200) };
                let out = (0..w).filter(bare).count();
                if out > 0 {
                    bad.push(format!("pressed after {:.2} s, {} pictures later it looks out of its shell in {out} columns", press as f32 / 60.0, i - press));
                }
            }
        }
        assert!(seen >= 60 && bad.is_empty(), "of {seen} pictures: {bad:#?}");
    }

    /// The first step of its life: the foot that it kicks up hangs on its belly by its leg, in every picture.
    #[test]
    fn its_first_step_is_taken_by_feet_on_legs() {
        let now = Now { unix: 1.8e9, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let (mut seen, mut bad) = (0, vec![]);
        for side in [1.0, -1.0] {
            let mut p = Pet::new(7, now);
            p.play(Box::new(Egg::new()), 0.0);
            for i in 1.. {
                p.pointer(Pointer::Move(p.spot + vec2(side * 3.0, -1.0) * p.unit()));
                p.tick(1.0 / 60.0, now.later(i as f64 / 60.0));
                if p.doing() != "egg" {
                    break;
                }
                if !p.act.casts() || p.pose().foot.iter().all(|f| f.at.y < 0.01) {
                    continue;
                }
                let (w, h) = { let f = p.frame(); (f.body.w, f.body.h) };
                p.rig.strip();
                seen += 1;
                if let Some(foot) = (0..2).find(|f| !p.rig.hangs(w, h, *f)) {
                    bad.push(format!("foot {foot} floats {:.2} s after it began, on its way to side {side}", i as f32 / 60.0));
                }
            }
        }
        assert!(seen > 100 && bad.is_empty(), "in {} of {seen} pictures: {bad:#?}", bad.len());
    }
}
