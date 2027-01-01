//! Six foods, six ways to eat them. Each is a small play with a clock of its own: `t` seconds since the bite.
use super::{Feed, Thing, What, SPLASH};
use crate::acts::keys::{grin, k, osc, wig, wings};
use crate::acts::Ctx;
use crate::fx::Bit;
use crate::look;
use crate::pose::Pose;
use crate::props::food::Loose;
use crate::rig::Hook;
use crate::shape::gradient;
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{vec2, vec3, Affine3A, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// When each of them is swallowed, and when its play is over (seconds).
pub(super) const TIMES: [(f32, f32); 6] = [(3.30, 3.85), (2.20, 2.75), (3.55, 4.55), (2.85, 3.40), (2.15, 4.05), (1.55, 4.35)];
pub(super) const SHRIMP: usize = 1;
pub(super) const PEAS: usize = 2;
pub(super) const FISH: usize = 5;
/// How far it turns aside when it swallows; not with the pea, for then it is on its way back, nor with a melon on its head.
pub(super) const ASIDE: [Option<f32>; 6] = [Some(1.15), Some(1.05), None, Some(1.15), None, Some(1.25)];

/// By then the shrimp is in its beak, and it has ducked to throw it.
pub(super) const DUCKED: f32 = 0.48;

const BEAK: Option<Hook> = Some(Hook::Beak);

impl Feed {
    /// When it swallows this one, and when its play is over.
    pub(super) fn times(&self) -> (f32, f32) {
        if self.weary() { (2.80, 3.30) } else { TIMES[self.kind()] }
    }
    #[optimize(size)]
    pub(super) fn eat(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        match self.kind() {
            _ if self.weary() => self.little(c, p, dt),
            0 => self.corn(c, p, dt),
            SHRIMP => self.shrimp(c, p, dt),
            PEAS => self.peas(c, p, dt),
            3 => self.lettuce(c, p, dt),
            4 => self.melon(c, p, dt),
            _ => self.fish(c, p, dt),
        }
    }
    /// True in the one step in which this act's clock passes `x`.
    fn on(&self, x: f32, dt: f32) -> bool {
        self.t >= x && self.t - dt < x
    }
    /// Shows the food on the stage, or fastened to a spot of the duck.
    fn food(&mut self, eaten: f32, on: Option<Hook>, place: Affine3A) {
        self.show.push(Thing { what: What::Food(eaten), on, place });
    }
    fn loose(&mut self, what: Loose, on: Option<Hook>, place: Affine3A) {
        self.show.push(Thing { what: What::Loose(what), on, place });
    }
    /// Its next bite is here, seen from the tip of the beak; the rest is turned like this.
    fn bitten(&self, turn: Quat, eaten: f32, at: Vec3) -> Affine3A {
        let m = Affine3A::from_scale_rotation_translation(Vec3::splat(self.size()), turn, Vec3::ZERO);
        Affine3A::from_translation(at - m.transform_point3(self.what.lip(eaten))) * m
    }

    /// No heart left: one small bite out of people's hands, and it takes its time over that. They may keep the rest.
    fn little(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        let t = self.t;
        self.hang(c, !self.held);
        let left = smooth(3.2, 2.9, t);
        if left > 0.0 {
            let eaten = self.what.after((self.what.bites() / 5).max(1));
            self.food(eaten, None, self.hanging() * Affine3A::from_scale(Vec3::splat(left.max(0.01))));
        }
        // It looks at nothing while it chews.
        let down = hold(t, 2.7, 0.6, 0.4);
        p.head.x = -0.17 * down;
        p.face.look = [0.0, -0.55 * down];
        p.cheek = [0.35 * hold(t - 0.2, 2.6, 0.3, 0.2); 2];
        self.chew(c, p, 0.55, 2.55, dt);
    }

    /// Like a typewriter: along the line from left to right, ding, back again and on to the next one, ever faster.
    fn corn(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        /// Where the lines begin, and how long a bite takes: the pace of Sound::Nibble at that pitch.
        const LINES: [(f32, f32); 3] = [(0.34, 1.0), (1.20, 1.15), (1.96, 1.35)];
        const PACE: f32 = 0.092;
        let t = self.t;
        let (mut bites, mut along) = (0, 0.0);
        for (i, (from, pitch)) in LINES.into_iter().enumerate() {
            let q = (t - from) / (PACE / pitch);
            if self.on(from, dt) {
                c.sound(Sound::Nibble, pitch, 0.7);
            }
            if q >= 0.0 {
                bites = i * 6 + (q as usize + 1).min(6);
                // The carriage moves in steps, after every bite.
                along = (q.floor().min(5.0) + if q < 5.0 { smooth(0.35, 0.95, q.fract()) } else { 0.0 }).min(5.0);
                if q < 6.0 {
                    let hit = 1.0 - (q.fract() * 2.4).min(1.0);
                    p.head.x -= 0.13 * hit;
                    p.crane.y -= 0.035 * hit;
                    if (q - dt / (PACE / pitch)).floor() < q.floor() {
                        self.spill(c, 1);
                        c.soft.kick([Node::CheekL, Node::CheekR][q as usize % 2], vec3([0.8, -0.8][q as usize % 2], 0.2, 0.5));
                    }
                }
            }
            // Back to the start of the next line, with a turn of the roller.
            let end = from + 6.0 * PACE / pitch;
            if let Some((next, _)) = LINES.get(i + 1) {
                if self.on(end + 0.03, dt) {
                    c.sound(Sound::Ding, 1.7, 0.35);
                    c.soft.bounce(0.5);
                }
                let back = smooth(end + 0.05, next - 0.04, t);
                if t > end && t < *next {
                    along = 5.0 * (1.0 - back);
                    p.wing[1].swing -= 0.9 * bump(part(end, *next, t));
                    p.head.x += 0.10 * bump(part(end, *next, t));
                }
            }
        }
        let roll = (0..2).map(|i| smooth(LINES[i].0 + 6.0 * PACE / LINES[i].1 + 0.05, LINES[i + 1].0 - 0.04, t)).sum::<f32>();
        let over = 2.55;
        let work = smooth(over + 0.1, over - 0.05, t);
        let mut still = Pose::default();
        still.lean.x = -0.10 * work;
        still.head.x = -0.20 * work;
        still.head.y = lerp(-0.16, 0.16, along / 5.0) * work;
        p.lean += still.lean;
        p.head += still.head;
        for w in &mut p.wing {
            (w.raise, w.swing) = (0.55 * work, w.swing + 1.90 * work);
        }
        p.face.look = [lerp(-0.9, 0.9, along / 5.0) * work, -0.5 * work];
        // Tip to the left, the row that is eaten up and towards us, so that everybody sees it go.
        let turn = Quat::from_rotation_z(FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2 - 0.62 - roll * TAU / 3.0);
        let (first, last) = (self.what.lip(self.what.after(0)).y, self.what.lip(self.what.after(5)).y);
        let (size, y) = (self.size(), lerp(first, last, along / 5.0));
        let thick = 0.105 * size;
        let at = self.tip(&still) + vec3(size * y, -0.055 - thick * 0.81, 0.02 - thick * 0.58);
        let mut place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
        // The bare cob goes over its shoulder.
        let u = t - over;
        let fly = vec3(-3.4 * u * (1.0 - 0.6 * u) * self.side, 2.9 * u - 4.4 * u * u, -9.0 * (u - 0.25).max(0.0) * u);
        if u > 0.0 {
            place = Affine3A::from_translation(fly) * Affine3A::from_translation(at) * Affine3A::from_rotation_z(9.0 * u * self.side) * Affine3A::from_translation(-at) * place;
            p.wing[(self.side > 0.0) as usize].raise = 1.7 * hold(u + 0.08, 0.45, 0.1, 0.3);
        }
        if u < 0.5 {
            self.food(self.what.after(bites.min(18)), None, place);
        } else if self.on(over + 0.5, dt) {
            c.fx.pop(Bit::Puff, (at + fly).truncate(), c.rng);
        }
        p.cheek = [0.45 * smooth(0.4, 2.2, t) * smooth(3.35, 3.20, t); 2];
        self.chew(c, p, 2.62, 3.15, dt);
    }

    /// Up in the air with it! Runs under it, looks up, catches it, and pulls in the tail.
    fn shrimp(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        const TOSS: f32 = 0.55;
        const CATCH: f32 = 1.50;
        const TURN: f32 = 0.42;
        let (t, s, size) = (self.t, self.side, self.size());
        let far = 0.24 * s;
        // Dips, throws, looks after it with an open beak.
        let dip = k!(t; 0.1 0, 0.40 1, 0.50 1, 0.58 0);
        let up = k!(t; 0.50 0, 0.72 1, 1.95 1, 2.15 0);
        let looks = |p: &mut Pose, up: f32| {
            p.head.x += 0.36 * up;
            p.lean.x += 0.10 * up;
            p.yaw = TURN * s * up;
        };
        looks(p, up);
        p.head.x -= 0.34 * dip;
        p.lean.x -= 0.14 * dip;
        p.crane.y += -0.05 * dip + 0.06 * hold(t - TOSS, 0.3, 0.05, 0.2);
        p.squash = 1.0 - 0.09 * dip + 0.06 * hold(t - TOSS, 0.35, 0.06, 0.25);
        let run = smooth(0.62, 1.40, t);
        p.at.x = far * run * smooth(2.7, 2.35, t) - 0.16 * s * bump(part(0.6, 1.1, t));
        let step = hold(t - 0.65, 0.85, 0.1, 0.12);
        for i in 0..2 {
            let u = (osc(t + 0.09 * i as f32, 5.5)).max(0.0) * step;
            p.foot[i].at.y = 0.07 * u;
            p.lean.z += 0.05 * osc(t + 0.09, 5.5) * step * 0.5;
        }
        wings(p, 0.95 * hold(t - 0.60, 1.1, 0.15, 0.3) + 0.15 * osc(t, 7.0) * step, 0.0);
        p.beak = 0.95 * hold(t - 0.66, CATCH - 0.62, 0.15, 0.03);
        p.face.look = [0.0, 0.9 * up];
        for e in &mut p.face.eye {
            e.size = 1.0 + 0.09 * hold(t - 0.6, 1.0, 0.1, 0.2);
        }
        if self.on(TOSS, dt) {
            c.sound(Sound::Whoosh, 1.35, 0.5);
            c.soft.bounce(1.4);
        }
        if self.on(CATCH, dt) {
            c.sound(Sound::Crunch, 0.95, 0.8);
            c.soft.bounce(-2.0);
            c.soft.kick(Node::Beak, vec3(0.0, -0.6, 0.0));
            self.spill(c, 4);
        }
        if t < TOSS {
            self.food(0.0, None, Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(0.25 * dip), self.tip(&self.last) + vec3(0.12, -0.10, 0.03)));
        } else if t < CATCH {
            let u = part(TOSS, CATCH, t);
            let mut there = Pose::default();
            looks(&mut there, 1.0);
            let (from, to) = (self.tip(&Pose::default()), self.tip(&there) + vec3(far, 0.10, 0.0));
            let at = from.lerp(to, u) + Vec3::Y * (1.10 * 4.0 * u * (1.0 - u));
            self.food(0.0, None, Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_z(-s * TAU * 2.0 * u), at));
        } else if t < 2.05 {
            // Only the tail looks out at the side, curled up, and wags as it goes in.
            let q = smooth(1.66, 2.05, t);
            let eaten = self.what.after((3.0 + 5.5 * q) as usize);
            let tail = Quat::from_rotation_y(if s > 0.0 { PI } else { 0.0 }) * Quat::from_rotation_z(-FRAC_PI_2 + 0.22 * osc(t, 8.0));
            self.food(eaten, BEAK, self.bitten(tail, eaten, vec3(0.6 * look::BEAK_HALF * s, 0.0, -0.12)));
        }
        if self.on(1.68, dt) {
            c.sound(Sound::Chew, 1.4, 0.5);
        }
        p.cheek = [0.65 * hold(t - CATCH, 0.75, 0.05, 0.15); 2];
    }

    /// One, two, and the third rolls away.
    fn peas(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        const PECKS: [f32; 3] = [0.62, 1.00, 1.40];
        const POUNCE: f32 = 2.72;
        let (t, s) = (self.t, self.side);
        // As far as there is room for a duck that runs after it.
        let way = (c.free(s) - 1.55).clamp(0.3, 1.05) * s;
        // Down to the ground, turned a little to the side.
        let mut low = Pose { yaw: 0.62 * s, ..Pose::default() };
        low.head.x = -0.55;
        low.lean.x = self.bow(&low, 0.13);
        let ground = self.tip(&low);
        let down = |x: f32| k!(t - x; -0.20 0, -0.02 1, 0.05 1, 0.24 0);
        let peck = down(PECKS[0]).max(down(PECKS[1])).max(down(PECKS[2])).max(down(POUNCE));
        let chase = smooth(1.95, 2.62, t) * smooth(TIMES[2].1 - 0.02, TIMES[2].1 - 0.72, t);
        let turned = hold(t, 4.1, 0.25, 0.5);
        p.yaw = 0.62 * s * turned + 0.3 * s * hold(t - 1.85, 0.8, 0.15, 0.2) - 1.6 * s * hold(t - 3.75, 0.75, 0.15, 0.15);
        p.lean.x = low.lean.x * (0.30 * turned * smooth(3.0, 2.8, t) + 0.70 * peck);
        p.head.x = low.head.x * (0.35 * turned * smooth(3.0, 2.8, t) + 0.65 * peck);
        p.beak = 0.45 * peck;
        p.at.x = way * chase;
        let moving = hold(t - 1.92, 0.72, 0.1, 0.12).max(hold(t - 3.82, 0.72, 0.1, 0.1));
        if moving > 0.0 {
            let (yaw, lean, head) = (p.yaw, p.lean.x, p.head.x);
            waddle(p, t, 1.6, 0.0, moving);
            (p.yaw, p.lean.x, p.head.x) = (yaw, lean, head);
            wings(p, 0.55 * moving, -0.3 * moving);
        }
        let out = smooth(0.30, 0.70, peck);
        for w in &mut p.wing {
            (w.raise, w.swing) = (lerp(w.raise, 0.35, out), lerp(w.swing, -0.4, out));
        }
        p.tail = vec2(0.0, 0.6 * peck) + vec2(wig(t, 5.0, 0.2, 1.4), 0.0);
        // The pod lies on the ground and gets emptier.
        let eaten = PECKS.iter().filter(|x| t >= **x).count();
        let lies = Affine3A::from_scale_rotation_translation(Vec3::splat(self.size()), Quat::from_rotation_y(0.25 * s) * Quat::from_rotation_x(-0.5), vec3(ground.x, 0.135, ground.z + 0.03));
        let gone = smooth(3.5, 3.3, t);
        if gone > 0.0 {
            self.food(self.what.after(eaten), None, lies * Affine3A::from_scale(Vec3::splat(gone.max(0.01))));
        }
        if self.on(3.5, dt) {
            c.fx.pop(Bit::Puff, vec2(ground.x, 0.12), c.rng);
        }
        for (i, x) in PECKS.into_iter().enumerate() {
            if self.on(x, dt) {
                c.sound(if i < 2 { Sound::Crunch } else { Sound::Pop }, 1.45 + 0.1 * i as f32, 0.55);
                c.soft.bounce(-0.8);
                if i < 2 {
                    self.spill(c, 2);
                }
            }
        }
        // It squirts out of the beak, hops twice and rolls.
        let start = vec3(ground.x + 0.12 * s, 0.10, ground.z);
        let end = vec3(ground.x + way, 0.085, ground.z);
        if t >= PECKS[2] && t < POUNCE {
            let u = part(PECKS[2], 2.45, t);
            let e = 1.0 - (1.0 - u).powi(3);
            let hop = 0.34 * bump(part(0.0, 0.26, u)) + 0.12 * bump(part(0.26, 0.46, u));
            let roll = Quat::from_rotation_z(-s * (way.abs() * e) / 0.085);
            self.loose(Loose::Pea, None, Affine3A::from_scale_rotation_translation(Vec3::splat(self.size()), roll, start.lerp(end, e) + Vec3::Y * hop));
            if self.on(PECKS[2] + 0.27, dt) || self.on(PECKS[2] + 0.48, dt) {
                c.sound(Sound::Tick, 1.5, 0.35);
            }
        }
        // Where did it go?
        let huh = hold(t - 1.5, 0.45, 0.06, 0.12);
        for e in &mut p.face.eye {
            (e.size, e.upper) = (1.0 + 0.13 * huh, 1.0 + 0.07 * huh);
        }
        p.crane.y += 0.08 * huh;
        p.face.look = [0.8 * s * smooth(1.4, 1.6, t) * smooth(3.0, 2.8, t), -0.7 * turned * smooth(3.0, 2.8, t)];
        if self.on(1.55, dt) {
            c.sound(Sound::Surprise, 1.3, 0.35);
        }
        if self.on(POUNCE, dt) {
            c.sound(Sound::Crunch, 1.3, 0.7);
            c.soft.bounce(-1.8);
        }
        // Holds it up for everybody to see, then down it goes.
        let proud = hold(t - POUNCE - 0.16, 0.66, 0.12, 0.12);
        p.head.x += 0.16 * proud;
        p.yaw *= 1.0 - 0.8 * proud;
        grin(p, proud);
        if t >= POUNCE && t < 3.46 {
            let back = smooth(3.36, 3.46, t);
            self.loose(Loose::Pea, BEAK, Affine3A::from_scale_rotation_translation(Vec3::splat(self.size() * (1.0 - 0.4 * back)), Quat::IDENTITY, vec3(0.0, -0.045, 0.02 - 0.15 * back)));
            p.beak = p.beak.max(0.30 + 0.5 * bump(part(3.30, 3.50, t)));
        }
        self.chew(c, p, 0.72, 0.88, dt);
        self.chew(c, p, 1.10, 1.26, dt);
    }

    /// A shredder: in it goes in one go. Then it jams, and gets a smack.
    fn lettuce(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        let t = self.t;
        let eaten = k!(t; 0.34 0, 0.42 0.03, 1.22 0.62, 1.86 0.62, 2.12 1);
        let runs = hold(t - 0.34, 0.90, 0.05, 0.05).max(hold(t - 1.86, 0.28, 0.03, 0.05));
        let jam = hold(t - 1.26, 0.60, 0.06, 0.04);
        let z = osc(t, 16.0);
        p.head = vec3(0.10 - 0.06 * runs, 0.022 * z * (runs + 1.6 * jam), 0.012 * osc(t, 13.0) * runs);
        p.lean.x = -0.04 * runs;
        p.beak = 0.16 + 0.10 * z.max(0.0) * runs;
        p.squash = 1.0 + 0.015 * z * runs - 0.05 * jam;
        p.breath = 0.5 * runs;
        wings(p, 0.30 * runs + 0.10 * jam, -0.2);
        p.tail.x = 0.35 * osc(t, 12.0) * runs;
        if eaten < 1.0 {
            let turn = Quat::from_rotation_x(-0.22) * Quat::from_rotation_z(0.07 * osc(t, 11.0) * runs + 0.10 * osc(t, 1.4));
            let stage = eaten * 0.98;
            let place = self.bitten(turn, stage, vec3(0.0, 0.0, -0.04));
            self.food(stage, BEAK, place);
        }
        for i in 0..3 {
            if self.on(0.36 + 0.29 * i as f32, dt) {
                c.sound(Sound::Nibble, 1.65 + 0.08 * i as f32, 0.6);
            }
        }
        // Shreds fly to both sides.
        let beat = |x: f32| (x * 22.0) as i32;
        if runs > 0.5 && dt > 0.0 && beat(t) != beat(t - dt) {
            self.spill(c, 1);
            let i = beat(t) as usize % 2;
            c.soft.kick([Node::CheekL, Node::CheekR][i], vec3([0.7, -0.7][i], 0.1, 0.4));
        }
        if jam > 0.0 {
            let look = k!(t; 1.28 0, 1.36 1, 1.46 1, 1.54 -1, 1.64 -1, 1.70 0);
            p.face.look = [look, 0.0];
            for e in &mut p.face.eye {
                (e.size, e.upper) = (1.0 + 0.12 * jam, 1.0 + 0.06 * jam);
            }
        }
        if self.on(1.26, dt) {
            c.sound(Sound::Muffled, 1.2, 0.6);
        }
        // Its own wing sets it right.
        let i = (self.side < 0.0) as usize;
        let smack = k!(t; 1.55 0, 1.76 1.25, 1.84 0.75, 2.05 0);
        p.wing[i].raise += 2.1 * smack;
        p.head.z += 0.16 * self.side * k!(t; 1.80 0, 1.86 1, 2.05 0);
        if self.on(1.84, dt) {
            c.sound(Sound::Bonk, 1.25, 0.6);
            c.sound(Sound::Nibble, 2.0, 0.6);
            c.soft.shake(vec3(-1.6 * self.side, -0.8, 0.0));
            c.soft.bounce(-1.6);
        }
        if self.on(2.16, dt) {
            c.sound(Sound::Ding, 1.4, 0.35);
        }
        p.cheek = [0.80 * smooth(0.4, 1.2, t) * smooth(2.95, 2.75, t); 2];
        self.chew(c, p, 2.22, 2.72, dt);
        grin(p, hold(t - 2.15, 0.7, 0.1, 0.15));
    }

    /// Dives into it, comes up with juice all over its face, puts on what is left as a hat, and spits out the pips.
    fn melon(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        const SPITS: [f32; 3] = [2.62, 2.94, 3.26];
        const END: f32 = 1.92;
        /// The hat is on; and flies off again.
        const HAT: f32 = 2.34;
        const OFF: f32 = 3.60;
        let (t, size) = (self.t, self.size());
        let deep = hold(t - 0.12, END - 0.10, 0.18, 0.14);
        let bites = part(0.30, END - 0.05, t) * 10.0;
        let (taken, now) = (bites as usize, bites.fract());
        // To and fro along the edge, like somebody who plays the mouth organ: over to the next bite, and snap.
        let lip = |n: usize| self.what.lip(self.what.after(n.min(9)));
        let q = lip(taken.max(1) - 1).lerp(lip(taken), smooth(0.0, 0.6, now)) * size;
        let snap = smooth(0.0, 0.5, now) * smooth(1.0, 0.75, now) * deep;
        p.crane = vec3(0.6 * q.x, -0.02, 0.02) * deep;
        p.head = vec3(-0.10 - 0.10 * deep, 0.5 * q.x * deep, -0.9 * q.x * deep);
        p.lean = vec3(-0.12, 0.3 * q.x, 0.0) * deep;
        let tip = self.tip(p);
        p.head.x += 0.10 * snap;
        p.beak = 0.40 * snap;
        // The wings hold it by the rind, and throw that up when it is all there is.
        let (held, up) = (smooth(END + 0.14, END, t) * smooth(0.0, 0.2, t), part(END + 0.04, HAT, t));
        wings(p, 0.55 * held + 1.5 * bump(up), 1.90 * held);
        let eaten = self.what.after(taken);
        // The upper beak lies over the edge.
        let turn = Quat::from_rotation_x(0.10) * Quat::from_rotation_z(0.06 * osc(t, 3.8) * deep);
        let at = tip + vec3(0.0, 0.05, -0.065) - turn * q;
        // Upside down it fits its head, a little askew.
        let wobble = 0.05 * osc(t - HAT, 3.2) * smooth(HAT + 0.5, HAT, t);
        let hat = Affine3A::from_scale_rotation_translation(Vec3::splat(1.2 * size), Quat::from_rotation_z(PI - 0.14 * self.side + wobble), vec3(0.02 * self.side, -0.15, 0.07));
        let crown = Affine3A::from_translation(self.spot(&self.last, self.crown.get()));
        let u = t - OFF;
        let fly = vec3(2.6 * u * self.side, 2.2 * u - 5.0 * u * u, 0.4 * u);
        if t < HAT {
            let there = crown * hat;
            let mut place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
            place = super::between(&place, &there, up);
            place.translation += glam::vec3a(0.0, 0.55, 0.35) * (4.0 * up * (1.0 - up));
            self.food(eaten, None, place);
        } else if u < 0.0 {
            self.food(eaten, Some(Hook::Crown), hat);
        } else if u < 0.42 {
            self.food(eaten, None, Affine3A::from_translation(fly) * crown * hat * Affine3A::from_rotation_z(-6.0 * u * self.side));
        } else if self.on(OFF + 0.42, dt) {
            c.fx.pop(Bit::Puff, (Vec3::from(crown.translation) + fly).truncate(), c.rng);
        }
        if self.on(HAT, dt) {
            c.sound(Sound::Tick, 0.9, 0.5);
            c.soft.bounce(-0.8);
        }
        p.face.look[1] = 0.9 * hold(t - HAT + 0.05, 0.28, 0.05, 0.08);
        for i in 0..3 {
            if self.on(0.32 + 0.50 * i as f32, dt) {
                c.sound(Sound::Nibble, 0.92, 0.7);
            }
        }
        if taken > 0 && taken < 10 && dt > 0.0 && part(0.30, END - 0.05, t - dt) * 10.0 < taken as f32 {
            self.spill(c, 2);
            c.soft.bounce(-0.4);
        }
        // What a face.
        let messy = smooth(1.0, 1.6, t) * smooth(3.84, 3.70, t);
        if messy > 0.0 {
            // Drops of juice round both corners of the beak, and a pip that got stuck on a cheek.
            let (beak, [x, y]) = (self.beak.get(), look::CHEEK);
            let stick = |x: f32, y: f32, size: f32| {
                let (on, out) = skin(x, y);
                Affine3A::from_scale_rotation_translation(Vec3::splat(size * messy.max(0.05)), Quat::from_rotation_arc(Vec3::Z, out), on - beak)
            };
            let drops = [(0.03, -0.05, 0.12), (0.12, 0.01, 0.07), (0.10, -0.11, 0.05), (-0.04, -0.07, 0.09), (-0.11, -0.01, 0.10), (-0.13, -0.12, 0.06)];
            let places = drops.map(|(dx, dy, size)| stick(look::BEAK_HALF.copysign(dx) + dx, beak.y + dy, size));
            let pip = stick(-x + 0.03, y - 0.07, 2.6);
            for place in places {
                self.loose(Loose::Juice, BEAK, place);
            }
            self.loose(Loose::Pip, BEAK, pip);
        }
        let after = smooth(END + 0.05, END + 0.25, t);
        p.head.x += 0.18 * after;
        let blink = hold(t - END - 0.12, 0.45, 0.05, 0.1);
        for e in &mut p.face.eye {
            (e.size, e.upper) = (1.0 + 0.10 * after, 1.0 - 1.0 * blink * (osc(t, 4.5).max(0.0)));
        }
        // Ptoo, ptoo, ptoo.
        for (i, x) in SPITS.into_iter().enumerate() {
            let dir = [1.0, -1.0, 0.25][i];
            let fill = hold(t - x + 0.17, 0.19, 0.08, 0.03);
            let shot = k!(t - x; 0 0, 0.03 1, 0.20 0);
            p.head.y += 0.42 * dir * hold(t - x + 0.17, 0.42, 0.1, 0.14);
            p.head.x += -0.10 * fill + 0.14 * shot;
            p.crane.z += -0.07 * shot;
            p.beak = p.beak.max(0.42 * shot);
            p.cheek = [p.cheek[0].max(0.80 * fill); 2];
            if self.on(x, dt) {
                c.sound(Sound::Puff, 1.35 + 0.12 * i as f32, 0.7);
                c.soft.kick(Node::Head, vec3(-0.8 * dir, 0.3, -0.9));
            }
            let u = t - x;
            if (0.0..0.62).contains(&u) {
                let from = tip + vec3(0.12 * dir, 0.05, 0.04);
                let fly = vec3(1.9 * dir * u, 1.5 * u - 5.2 * u * u, 0.6 * u);
                self.loose(Loose::Pip, None, Affine3A::from_scale_rotation_translation(Vec3::splat(3.4), Quat::from_rotation_z(14.0 * u), from + fly));
            }
        }
        // Shakes it off.
        let shake = wig(t, 7.0, 3.52, 4.0);
        p.head.y += 0.45 * shake;
        p.head.z += 0.10 * shake;
        if self.on(3.66, dt) || self.on(3.76, dt) {
            self.spill(c, 3);
            c.sound(Sound::Shake, 1.2, 0.35);
        }
    }

    /// Head back, and down in three gulps, tail last. It swims about in there for a while.
    fn fish(&mut self, c: &mut Ctx, p: &mut Pose, dt: f32) {
        const BURP: f32 = 3.38;
        let t = self.t;
        let back = k!(t; 0.05 0, 0.34 1, 1.45 1, 1.62 0);
        let jerk = |x: f32| k!(t - x; -0.12 0, 0 1, 0.18 0);
        let jerks = jerk(0.62) + jerk(0.92) + jerk(1.24);
        p.yaw = 0.50 * self.side * back;
        p.head.x = 0.30 * back + 0.09 * jerks;
        p.lean.x = 0.10 * back;
        p.crane.y = 0.07 * back + 0.07 * jerks;
        p.squash = 1.0 + 0.05 * back - 0.05 * jerks;
        p.beak = 0.95 * hold(t - 0.02, 1.30, 0.2, 0.10) * (1.0 - 0.45 * jerks);
        wings(p, 0.55 * back + 0.5 * jerks, -0.3 * back);
        p.face.look = [0.0, 0.7 * back];
        let eaten = 0.42 * smooth(0.54, 0.64, t) + 0.30 * smooth(0.84, 0.94, t) + 0.30 * smooth(1.16, 1.28, t);
        if eaten < 1.0 {
            let flap = 0.30 * osc(t, 6.5) * smooth(0.2, 0.4, t);
            let turn = Quat::from_rotation_y(-0.5 * self.side) * Quat::from_rotation_x(0.85) * Quat::from_rotation_z(FRAC_PI_2 + flap);
            // Down behind the lower beak, which opens much further than the upper one.
            let jaw = (self.beak.get().z - look::JAW.z) * p.beak;
            let place = self.bitten(turn, eaten, vec3(0.0, -0.47 * jaw, -0.36 * jaw - 0.04));
            self.food(eaten, BEAK, place);
        }
        for x in [0.62, 0.92, 1.24] {
            if self.on(x, dt) {
                c.sound(Sound::Chew, 0.8 + 0.25 * (x - 0.62), 0.6);
                c.soft.bounce(-0.7);
                self.splash(c, self.tip(&self.last).truncate(), SPLASH, 3);
            }
        }
        // Something swims in its belly, and takes it along: to the right, to the left, to the right.
        let swims = hold(t - 2.42, 0.86, 0.08, 0.1);
        let x = osc(t - 2.42, 1.75) * swims;
        p.hips.x += 0.11 * x;
        p.lean.z += 0.17 * x;
        p.head.z -= 0.10 * x;
        c.soft.kick(Node::Belly, vec3(30.0 * x, 0.0, 8.0 * swims) * dt);
        for (i, at) in [2.54, 2.83, 3.12].into_iter().enumerate() {
            if self.on(at, dt) {
                c.sound(Sound::DuangBelly, 1.4 + 0.12 * i as f32, 0.22);
            }
        }
        p.head.x -= 0.26 * swims;
        p.face.look[1] -= 0.9 * swims;
        for e in &mut p.face.eye {
            e.size = 1.0 + 0.10 * swims;
        }
        // Oh. It turns aside for that, so the bubbles rise beside its head and not before its eyes.
        let (full, out) = (hold(t - BURP + 0.22, 0.24, 0.12, 0.03), k!(t - BURP; 0 0, 0.05 1, 0.28 0.8, 0.42 0));
        let aside = hold(t - BURP + 0.24, 0.80, 0.16, 0.24) * self.side;
        p.yaw += 0.40 * aside;
        p.head.y += 0.42 * aside;
        p.breath = full;
        p.cheek = [0.90 * smooth(0.55, 1.25, t) * smooth(1.62, 1.50, t) + 0.60 * full; 2];
        p.squash += 0.05 * full - 0.05 * out;
        p.head.x += 0.10 * full + 0.16 * out;
        p.beak = p.beak.max(0.75 * out);
        if self.on(BURP, dt) {
            c.sound(Sound::Ga, 0.55, 0.8);
            c.soft.shake(vec3(0.0, 1.2, 0.8));
            let from = self.tip(&self.last).truncate();
            for i in 0..5 {
                let r = [0.105, 0.065, 0.130, 0.055, 0.085][i];
                self.bubbles.push((from + vec2([0.05, 0.22, -0.02, 0.12, 0.34][i] * self.side, [0.02, 0.04, 0.06, 0.10, 0.12][i]), r, -0.09 * i as f32));
            }
        }
        // Excuse me.
        let shy = smooth(BURP + 0.38, BURP + 0.52, t);
        p.face.blush += 0.7 * shy;
        p.face.look[0] += 0.8 * self.side * shy;
        p.head.y += -0.22 * self.side * shy;
        p.head.z += 0.10 * self.side * shy;
        let i = (self.side > 0.0) as usize;
        p.wing[i].raise += 1.75 * shy;
        p.wing[i].swing += 0.55 * shy;
        for e in &mut p.face.eye {
            e.upper -= 0.25 * shy;
        }
    }

    /// Grinds with full cheeks, first this side, then that.
    fn chew(&self, c: &mut Ctx, p: &mut Pose, a: f32, b: f32, dt: f32) {
        let pace = 0.16 / self.brisk;
        let u = self.t - a;
        if u < 0.0 || self.t > b {
            return;
        }
        let q = (u / pace) as usize;
        if dt > 0.0 && (u - dt < 0.0 || ((u - dt) / pace) as usize != q) {
            let s = [1.0, -1.0][q % 2];
            c.soft.kick([Node::CheekL, Node::CheekR][q % 2], vec3(1.5 * s, 0.4, 0.9));
            if q % 2 == 0 {
                c.sound(Sound::Chew, 1.0 + 0.06 * q as f32, 0.55);
            }
        }
        let w = osc(u, 0.5 / pace);
        let full = 0.28 * hold(u, b - a, 0.06, 0.08);
        p.cheek = [p.cheek[0] + full * (1.0 + w), p.cheek[1] + full * (1.0 - w)];
        p.beak = p.beak.max(0.10 * w.abs());
        p.head.z += 0.035 * w;
        p.head.x += 0.03 * (u / pace * PI).cos();
    }
    /// How far it must lean for the tip of its beak to be so high above the ground.
    fn bow(&self, p: &Pose, high: f32) -> f32 {
        let (mut a, mut b) = (-1.15f32, 0.0f32);
        for _ in 0..10 {
            let m = 0.5 * (a + b);
            let q = Pose { lean: vec3(m, p.lean.y, p.lean.z), ..*p };
            if self.tip(&q).y > high { b = m } else { a = m }
        }
        a
    }
}

/// The spot of its face at this place, seen from the front, and which way it looks.
fn skin(x: f32, y: f32) -> (Vec3, Vec3) {
    let mut p = vec3(x, y, 1.6);
    for _ in 0..40 {
        p.z -= look::skin(p).max(0.0) * 0.9;
    }
    (p, gradient(&look::skin, p))
}

/// Walks on the spot. `t`: seconds it has walked; `v`: how fast the ground goes by, duck units a second; `to`: 1 to the
/// right of the picture, -1 to the left, 0 leaves it turned as it is; `much`: 0 to 1.
pub(super) fn waddle(p: &mut Pose, t: f32, v: f32, to: f32, much: f32) {
    const HZ: f32 = 4.2;
    let long = 0.6 * v * 2.0 / HZ;
    for i in 0..2 {
        let u = (t * HZ * 0.5 + 0.5 * i as f32).fract();
        let q = part(0.6, 1.0, u);
        let z = if u < 0.6 { 0.5 - u / 0.6 } else { smooth(0.0, 1.0, q) - 0.5 };
        p.foot[i].at += vec3(0.0, 0.10 * bump(q), long * z) * much;
        p.foot[i].pitch -= 0.35 * bump(q) * much;
    }
    let w = osc(t, HZ * 0.5);
    p.hips.x += 0.05 * w * much;
    p.lean.z -= 0.15 * w * much;
    p.head.z += 0.11 * w * much;
    p.tail.x += 0.4 * w * much;
    p.at.y += 0.02 * (1.0 - w * w) * much;
    if to != 0.0 {
        p.yaw += (0.95 * to - p.yaw) * much;
        p.head.y *= 1.0 - 0.6 * much;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_food_has_its_time() {
        assert_eq!(TIMES.len(), crate::props::food::NAMES.len());
        for (gulp, len) in TIMES {
            assert!(gulp + 0.4 < len && (2.5..5.0).contains(&len));
        }
    }
}
