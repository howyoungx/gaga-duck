//! How a round ends. The first tenth of a second is always the same: the rope hangs at its shins, and all three know
//! what comes now. Then everything goes wrong, each time in another way. Times are seconds since then.
use super::around::{Depth, Side, Solid};
use super::beat::{read, tone, Note};
use super::chicks::{self, side, POST};
use super::duck::{blink, startled, Moment};
use super::rules::REST;
use super::stage::{arc, ring, smooth, G};
use super::{Rope, Way};
use crate::acts::Ctx;
use crate::hud::Raised;
use crate::face::{Eye, Face};
use crate::fx::Bit;
use crate::lines;
use crate::look;
use crate::mesh::Mesh;
use crate::mien;
use crate::pose::{Pose, Wing};
use crate::props::chick::{Chick, Eyes};
use crate::props::rope::{self, Line, Loose, N, THICK};
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{back_out, glide, lerp, part};
use glam::{Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum End {
    /// Flat on its face, flat as a pancake.
    Splat,
    /// The rope winds round it, and the chicks come along with the rope.
    Dumpling,
    /// Onto its behind; three times, for it is made of rubber.
    Butt,
    /// The rope stops. The chicks do not.
    Fly,
    /// The rope ends up on its beak.
    Moustache,
    /// So near! It beats the ground with its wings.
    Thump,
    /// A new record: thrown into the air, three times.
    Toss,
    /// A hundred.
    Hug,
}

/// Its own rope is over its head: from here on it is in front of it.
const OVER: f32 = PI - 0.25;
/// The freeze at the beginning.
const STILL: f32 = 0.08;
/// In `Dumpling` the chicks are pulled onto the duck. Bump. And bump.
const BUMP: [f32; 2] = [0.50, 0.60];
/// In `Fly` a chick sits where the board comes up.
const KNOCK: f32 = 2.15 + 0.08;
/// So far above the duck's head the board begins: the tip of its curl is before the wood, and not before the words. And so far
/// above that its middle is.
const OVER_IT: f32 = 0.25;
pub const UP: f32 = 0.62;

impl End {
    /// When the board with the count is held up. People laugh first, and read then.
    pub fn board(self) -> f32 {
        match self {
            End::Splat => 1.32,
            End::Dumpling | End::Butt => 0.95,
            End::Thump => 1.35,
            End::Moustache => 2.2,
            End::Fly | End::Toss => 2.15,
            End::Hug => 3.0,
        }
    }
    /// What it will be this time: nothing twice in a row, and the oddest one seldom.
    pub fn pick(r: &Rope, c: &mut Ctx) -> End {
        if r.best >= 10 && r.rules.n > r.best {
            return End::Toss;
        }
        if r.close_to_best() {
            return End::Thump;
        }
        loop {
            let e = match c.bags.draw("rope end", 20, c.rng) {
                0..=5 => End::Splat,
                6..=10 => End::Dumpling,
                11..=15 => End::Butt,
                16..=18 => End::Fly,
                _ => End::Moustache,
            };
            if Some(e) != r.last {
                return e;
            }
        }
    }
    pub fn by_name(name: &str) -> Option<End> {
        use End::*;
        let all = [("splat", Splat), ("dumpling", Dumpling), ("butt", Butt), ("fly", Fly), ("moustache", Moustache), ("thump", Thump), ("toss", Toss), ("hug", Hug)];
        all.iter().find(|e| e.0 == name).map(|e| e.1)
    }
}

impl Rope {
    #[optimize(size)]
    pub(super) fn end(&mut self, c: &mut Ctx, e: End, kids: &mut [Chick; 2]) {
        let t = self.t;
        self.hud.shown = 1.0;
        glide(&mut self.blur, 0.0, 0.03, c.dt);
        self.stage.dizzy = 0.0;
        glide(&mut self.body.puff, 0.25, 1.5, c.dt);
        if passes(t, c.dt, 0.0) {
            self.held = [true; 2];
            self.way = Way::Swung(self.a);
            if !matches!(e, End::Hug | End::Toss) {
                c.sound(Sound::Trip, 1.0, 0.8);
            }
        }
        match e {
            End::Splat => self.splat(c, t, kids),
            End::Dumpling => self.dumpling(c, t, kids),
            End::Butt => self.butt(c, t, kids),
            End::Fly => self.fly(c, t, kids),
            End::Moustache => self.moustache(c, t, kids),
            End::Thump => self.thump(c, t, kids),
            End::Toss => self.toss(c, t, kids),
            End::Hug => self.hug(c, t, kids),
        }
        if t >= e.board() - 0.10 && self.hud.count > 0 {
            // It is gone before the board comes: there it stands again.
            self.hud.count(0);
        }
        if t >= e.board() && self.hud.board.is_none() {
            // What it has to say stands on the board, too: over its head there is no room for a bubble as well.
            let words = lines::pick(self.verdict(), c.bags, c.rng).0;
            self.hud.board = Some((format!("{} 个！", self.rules.n), words.to_string()));
            self.hud.best = self.best.max(self.rules.n);
            c.bubble.hush();
            self.rise();
            if self.hud.gold && e != End::Hug {
                c.sound(Sound::Fanfare, 1.0, 0.8);
                self.stage.confetti(24, c.rng);
            } else {
                c.sound(Sound::Pop, 1.0, 0.5);
            }
        }
        if t >= e.board() {
            self.raise(c, e, t - e.board());
        }
    }
    /// How the board is held up, `s` seconds after it came. Who does that, and how, is one more joke in each of the ends.
    fn raise(&mut self, c: &Ctx, e: End, s: f32) {
        let t = self.t;
        let pop = |secs: f32| back_out(s / secs);
        let (p, head) = (&*c.pose, self.flat(top(c.pose)));
        // From behind the duck, in one go. How high it is while it comes: at 0 it is hidden there.
        let mut r = Raised { at: head, lean: 0.0, size: 0.55 + 0.45 * smooth(0.0, 0.10, s), hands: None };
        let mut high = head.y + OVER_IT;
        let mut up = pop(0.24);
        match e {
            // It holds it up all askew: it still sees stars. When it has shaken them off, the board is straight as well.
            End::Splat => {
                let dizzy = smooth(1.85, 1.65, t);
                r.lean = 0.16 * (t * TAU * 1.25).sin() * dizzy + 0.20 * smooth(2.42, 2.16, t) + 0.10 * (t * TAU * 3.6).sin() * smooth(1.80, 1.95, t) * smooth(2.44, 2.30, t);
            }
            // It has no wing free. The board squeezes out behind it, and wobbles whenever it struggles.
            End::Dumpling => {
                up = smooth(0.0, 0.55, s) + 0.10 * ring(s - 0.42, 3.0, 5.0);
                r.lean = p.roll + 0.9 * (p.yaw - (p.yaw / TAU).round() * TAU).clamp(-0.3, 0.3);
            }
            // It has sat on it. That is why it shoots up; and then it goes along with the whistling.
            End::Butt => {
                up = 1.0 + 0.34 * ring(s, 2.6, 5.5) - (1.0 - smooth(0.0, 0.09, s));
                let w = smooth(2.2, 2.6, t);
                r.lean = 0.10 * ring(s, 2.2, 3.5) + 0.05 * (t * TAU * 1.04).sin() * w;
                high += 0.03 * (t * TAU * 2.08).sin() * w;
            }
            // Up it comes, right under the chick that sits on its head.
            End::Fly => {
                up = pop(0.20);
                r.lean = 0.16 * ring(t - KNOCK, 3.2, 6.0);
            }
            // With pride, and with a flourish.
            End::Moustache => r.lean = -0.07 + 0.05 * (t * TWIRLS).sin() * self.twirl,
            // Slowly, trembling, like a white flag.
            End::Thump => {
                up = smooth(0.0, 0.85, s) * 0.55 + 0.45 * part(0.0, 0.85, s);
                r.lean = 0.07 * (t * TAU * 3.1).sin() * smooth(1.6, 0.7, s) + 0.06 * (t * TAU * 0.35).sin();
            }
            // The chicks hold it up between them, over its head, each by a stick, and it dances with them.
            End::Toss | End::Hug => {
                let k = &self.shot.kids;
                r.hands = Some([Vec2::ZERO; 2]);
                r.lean = 0.35 * (k[1].at.y - k[0].at.y);
                high = 2.16 + 0.35 * (k[0].at.y + k[1].at.y);
                r.at.x = 0.0;
            }
        }
        r.at.y = lerp(high - 1.45, high, up);
        self.raised = r;
    }
    /// It stands there again as if nothing had happened.
    fn stands(&mut self, c: &mut Ctx) {
        *c.pose = Pose::default();
        self.body.rise(None, c.soft, c.dt);
        let m = Moment { rope: TAU - REST as f32, ..Moment::default() };
        self.body.pose(c.pose, &m, c.dt);
    }
    /// The first moment of all falls: caught.
    fn caught(&mut self, c: &mut Ctx, kids: &mut [Chick; 2]) {
        self.body.rise(None, c.soft, c.dt);
        startled(c.pose, 1.0);
        c.pose.at.y = self.body.y;
        c.pose.pitch = -0.10;
        for i in 0..2 {
            c.pose.foot[i].pitch = 0.35;
        }
        for (who, k) in kids.iter_mut().enumerate() {
            let held = chicks::turn(who, self.a);
            *k = Chick { wing: held.wing, reach: held.reach, ..chicks::aghast(who, side(who) * POST, 1.0) };
        }
    }
    /// From now on the rope falls and lies as it likes. `speed` of its points; `held` by whom.
    pub(super) fn drop(&mut self, held: [bool; 2], speed: &dyn Fn(usize) -> Vec3) {
        self.held = held;
        let line = self.seen();
        let long: f32 = line.windows(2).map(|w| w[0].distance(w[1])).sum();
        self.loose = Some(Loose::new(line, speed, long.clamp(3.6, 5.2)));
        self.way = Way::Loose;
    }
    pub(super) fn fall_loose(&mut self, c: &Ctx, ends: [Vec3; 2]) -> Line {
        let duck = Solid::of(&self.shot.pose, c.soft);
        let Some(l) = &mut self.loose else { return self.shot.line };
        let hold = [0, 1].map(|i| self.held[i].then_some(ends[i]));
        // (What lies on the ground stays there, even if the duck comes down upon it.)
        l.step(c.dt, hold, &|p| if p.y < 1.5 * THICK { p } else { duck.clear(p) });
        l.at
    }

    // ---- flat ----

    fn splat(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const DOWN: f32 = 0.30;
        const UP: f32 = 0.80;
        const HEARD: &[Note] = &[
            (STILL, Sound::Slide, 1.0, 0.7, 0.0),
            (DOWN, Sound::Thud, 0.9, 0.9, 0.0),
            (DOWN + 0.015, Sound::DuangBelly, 0.85, 0.9, 0.0),
            (UP, Sound::DuangBelly, 1.25, 0.8, 0.0),
            (UP + 1.05, Sound::Shake, 1.2, 0.4, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            self.drop([true; 2], &|_| Vec3::ZERO);
        }
        if at(DOWN) {
            self.stage.crash(0.0, 1.3, 1.0, c.rng);
            self.held = [false; 2];
        }
        let p = &mut *c.pose;
        if t < UP {
            // Topples like a tree, wings going round in vain.
            let u = part(STILL, DOWN, t);
            let fall = u * u;
            for (i, w) in p.wing.iter_mut().enumerate() {
                let a = t * 34.0 + i as f32 * 2.2;
                *w = Wing { raise: 1.15 + 0.5 * a.sin(), swing: -0.2 + 0.6 * a.cos(), twist: 0.0 };
            }
            p.pitch = -0.10 - 1.30 * fall;
            p.at.y += 0.16 * arc(u * 0.7) + 0.50 * fall;
            p.beak = 1.0;
            // Lands, and is a pancake.
            let flat = smooth(DOWN - 0.01, DOWN + 0.025, t);
            if flat > 0.0 {
                let s = t - DOWN;
                p.pitch = lerp(p.pitch, 0.0, flat);
                p.at.y = lerp(p.at.y, 0.0, flat);
                p.squash = lerp(1.06, 0.37 + 0.09 * ring(s, 7.0, 9.0), flat);
                p.head = Vec3::ZERO;
                p.beak = 0.05;
                for i in 0..2 {
                    p.wing[i] = Wing { raise: 1.42, swing: -0.25, twist: 0.0 };
                    p.foot[i].at = Vec3::new(if i == 0 { 0.10 } else { -0.10 }, 0.0, 0.10);
                    p.foot[i].yaw = 0.9;
                    p.foot[i].pitch = 0.0;
                }
                p.face = Face { smile: -0.5, blush: 1.0, ..Face::both(if s < 0.17 { Eye::SQUEEZE } else { Eye { upper: 1.15, lower: 1.15, size: 1.12, ..Eye::OPEN } }) };
                blink(&mut p.face, s - 0.24);
                blink(&mut p.face, s - 0.38);
            }
            self.crown = lerp(2.05, 0.95, flat);
        } else {
            // Duang!
            if at(UP) {
                (self.body.tall.x, self.body.tall.v) = (-0.63, 15.0);
                c.soft.shake(Vec3::new(0.0, 3.0, 0.0));
            }
            let s = t - UP;
            self.stands(c);
            let p = &mut *c.pose;
            self.body.tall.to(0.0, 2.7, 0.10, c.dt);
            p.squash = 1.0 + self.body.tall.x;
            p.at.y = 0.42 * arc(s / 0.28) + 0.09 * arc((s - 0.28) / 0.16);
            let up = smooth(0.34, 0.0, s);
            for w in &mut p.wing {
                (w.raise, w.swing) = (lerp(w.raise, 1.5, up), lerp(w.swing, -0.35, up));
            }
            // Stars; then it shakes them off, and acts as if it had meant to.
            let dizzy = smooth(0.10, 0.25, s) * smooth(1.25, 1.05, s);
            if dizzy > 0.0 {
                p.life = 0.0;
                p.face = Face { smile: -0.1, ..Face::both(Eye::DIZZY) };
                p.beak = 0.25;
                p.head.z = 0.20 * (s * TAU * 1.25).sin() * dizzy;
                p.head.x = 0.12 * (s * TAU * 1.25).cos() * dizzy;
                p.roll = 0.05 * (s * TAU * 1.25).sin() * dizzy;
                self.stage.dizzy = dizzy;
            }
            let shake = smooth(1.05, 1.15, s) * smooth(1.60, 1.45, s);
            p.head.y = 0.38 * ((s - 1.05) * TAU * 3.6).sin() * shake;
            self.aloof(c, s - 1.6);
            self.crown = 2.05;
        }
        self.gloat(t, 0.30, kids);
    }
    /// It looks somewhere else and chews on a blade of grass: nothing has happened.
    fn aloof(&mut self, c: &mut Ctx, t: f32) {
        let k = smooth(0.0, 0.35, t);
        if k <= 0.0 {
            return;
        }
        let p = &mut *c.pose;
        p.head.y = lerp(p.head.y, 0.42 + 0.06 * (t * 0.9).sin(), k);
        p.head.x += 0.10 * k;
        p.face.look = [0.9 * k, 0.35 * k];
        p.face.smile = lerp(p.face.smile, -0.15, k);
        for e in &mut p.face.eye {
            e.upper = lerp(e.upper, 0.52, k);
        }
        p.beak = 0.06 * (t * TAU * 1.8).sin().max(0.0) * k;
        p.foot[0].pitch += 0.4 * arc((t * 1.6).fract() * 2.0) * k;
        p.curious = lerp(p.curious, 0.15, k);
        // Now and then it cannot help looking whether anybody laughs.
        let peek = smooth(0.0, 0.08, (t / 3.1).fract() - 0.62) * smooth(0.84, 0.78, (t / 3.1).fract());
        p.face.look[0] = lerp(p.face.look[0], -0.9, peek);
    }
    /// The chicks: aghast at first; from `hit` on they jump, look at each other, and roar with laughter.
    fn gloat(&self, t: f32, hit: f32, kids: &mut [Chick; 2]) {
        for (who, k) in kids.iter_mut().enumerate() {
            let x = side(who) * POST;
            let t = t - 0.08 * who as f32;
            let mut a = chicks::aghast(who, x, 1.0);
            a.at.y = 0.26 * arc((t - hit) / 0.22);
            if t > hit {
                *k = a;
            }
            // Fits of laughter that come again when they look at it.
            let fit = 0.55 + 0.45 * ((t - 1.0) * 1.7 + who as f32).sin();
            let much = smooth(hit + 0.55, hit + 0.75, t) * lerp(1.0, fit, smooth(2.2, 3.2, t));
            if much > 0.0 {
                *k = k.mix(&chicks::laugh(who, x, t, much), smooth(hit + 0.55, hit + 0.70, t));
            }
        }
    }

    // ---- wrapped up ----

    fn dumpling(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const DONE: f32 = 0.50;
        // It would like to get out. It cannot.
        const TRY: f32 = 2.0;
        const AGAIN: f32 = 2.1;
        const HEARD: &[Note] = &[
            (STILL, Sound::Slide, 1.3, 0.6, 0.0),
            (0.20, Sound::Whoosh, 1.3, 0.5, 0.0),
            (0.34, Sound::Whoosh, 1.5, 0.5, 0.0),
            (BUMP[0], Sound::Bonk, 1.0, 0.6, 0.0),
            (BUMP[0] + 0.02, Sound::DuangBelly, 1.0, 0.7, 0.0),
            (BUMP[1], Sound::Bonk, 1.2, 0.6, 0.0),
            (BUMP[1] + 0.02, Sound::DuangBelly, 1.18, 0.7, 0.0),
            (TRY, Sound::Muffled, 1.1, 0.35, 0.0),
            (TRY + AGAIN, Sound::Muffled, 1.1, 0.35, 0.0),
            (TRY + 2.0 * AGAIN, Sound::Muffled, 1.1, 0.35, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        let u = part(STILL, DONE, t);
        let wind = u * (2.0 - u) * 0.6 + u * 0.4;
        if t >= STILL {
            self.way = Way::Coil(wind);
        }
        for who in 0..2 {
            if at(BUMP[who]) {
                let m = side(who);
                self.held[who] = false;
                self.body.tall.v -= 5.0;
                c.soft.kick(Node::Belly, Vec3::new(-m * 3.4, 0.6, 0.0));
                c.soft.kick(Node::Head, Vec3::new(-m * 1.6, 0.0, 0.0));
                self.stage.crash(m * 0.95, 0.6, 0.5, c.rng);
            }
        }
        let p = &mut *c.pose;
        self.body.tall.to(0.0, 3.0, 0.16, c.dt);
        p.squash = 1.0 + self.body.tall.x + 0.05 * smooth(0.0, 0.3, u) * smooth(1.0, 0.8, u);
        p.pitch = 0.0;
        p.yaw = -2.0 * TAU * wind;
        p.at.y = 0.10 * arc(u);
        for i in 0..2 {
            // Tied to its sides.
            p.wing[i] = Wing::default();
            p.foot[i].pitch = 0.0;
            p.foot[i].at = Vec3::new(if i == 0 { -0.07 } else { 0.07 }, 0.0, 0.0);
        }
        // A weeble: it cannot fall over, but it takes its time.
        let s = t - BUMP[0];
        p.roll = -0.36 * ring(s, 0.95, 0.85);
        p.head.z = 0.35 * p.roll;
        if t > DONE {
            let who = if s < 0.45 { 0.0 } else { side(((s * 0.9) as usize) % 2) };
            glide(&mut self.glance, who, 0.045, c.dt);
            p.head.y = 0.30 * self.glance;
            p.face.look = [self.glance, -0.2];
            p.face.smile = -0.7;
            if s > 0.45 {
                p.face.eye = [Eye { upper: 0.55, ..Eye::OPEN }; 2];
                p.face.brow = 0.8;
                p.face.worry = 0.5;
                p.beak = 0.05;
            } else {
                p.face.eye = [Eye::SQUEEZE; 2];
            }
            let q = (t - TRY).rem_euclid(AGAIN);
            if t > TRY {
                let k = smooth(0.0, 0.1, q) * smooth(0.7, 0.5, q);
                p.yaw += 0.22 * (q * TAU * 4.5).sin() * k;
                p.squash += 0.05 * (q * TAU * 9.0).sin() * k;
                p.at.y += 0.12 * arc((q - 0.75) / 0.2);
                p.face.eye = [if k > 0.3 { Eye::SQUEEZE } else { p.face.eye[0] }; 2];
            }
        }
        // Dragged along by the rope, however hard they dig in their heels; then thrown back.
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let pull = part(STILL + 0.04, BUMP[who], t);
            if t < BUMP[who] {
                let x = m * lerp(POST, 0.86, pull * pull);
                let mut a = chicks::aghast(who, x, 1.0);
                a.pitch = -0.5 * smooth(0.0, 0.2, pull);
                a.wing[who] = 1.0;
                a.reach[who] = 0.75;
                a.stride = 1.0;
                a.step = t * TAU * 6.0;
                *k = k.mix(&a, smooth(0.0, 0.15, pull));
                if pull > 0.1 && c.rng.chance(c.dt * 40.0) {
                    self.stage.dust(x, 1, 0.6, c.rng);
                }
            } else {
                let s = t - BUMP[who];
                let u = s / 0.34;
                let x = m * lerp(0.86, 1.62, u.min(1.0));
                let mut a = chicks::dazed(who, Vec3::new(x, 0.42 * arc(u), 0.12), s);
                (a.roll, a.air) = (a.roll - m * 0.9 * arc(u), smooth(0.0, 0.1, a.at.y));
                // They come round, and see what they have done.
                *k = a.mix(&chicks::laugh(who, x, t, 0.75 + 0.25 * (t * 1.3 + who as f32).sin()), smooth(1.3, 1.6, s));
            }
        }
        self.crown = 2.05;
    }
    /// Round and round: from its shins up to its neck and down again. It holds the front of the rope and spins; so one
    /// half goes round its front first, and the other round its back.
    #[optimize(size)]
    fn wound(&self, rig: &Rig, cam: &Cam, u: f32) -> Line {
        const MID: usize = N / 2;
        // A rope round it is so far from its middle, more or less; and where the rope turns back it is so wide, half of it.
        const ROUND: f32 = 0.75;
        const BIGHT: f32 = 0.065;
        let p = &self.shot.pose;
        // It leans with the duck, but does not turn with it: when it struggles, it struggles inside.
        let lean = Affine3A::from_translation(Vec3::new(p.at.x, p.at.y, 0.0))
            * Affine3A::from_quat(Quat::from_euler(EulerRot::YXZ, 0.0, -p.pitch, p.roll));
        let own = lean.inverse();
        let girth = Girth::of(rig, cam, &own);
        // It may slip down; over its hips, and as wide as those it comes to the ground.
        const HIPS: f32 = 0.40;
        let down = self.solo.down;
        let slips = smooth(0.0, HIPS, down);
        let spin = 2.0 * TAU * u;
        let middle = lerp(0.12, 0.55, smooth(0.0, 0.8, u));
        // The front of the rope is where the duck's front is: it turns with it, and slips to one side in the end.
        let from = -spin - 1.35 * smooth(0.0, 1.0, u) - 1.44 * slips;
        // Both halves leave it the same way, so there is a loop.
        let halves = [true, false].map(|left| {
            let e = !left as usize;
            let high = if left { 0.92 } else { 0.22 };
            let taut = self.taut(e);
            // Pulled tight it leaves the duck where it goes straight on to the wing that holds it; let go, beside the duck.
            let tip = self.shot.kids[e].tip(e);
            let off = taut * (0.85 / tip.x.abs().max(0.9)).acos();
            let end = if left { from.clamp(-0.5 * PI - off, off - 0.5 * PI) } else { 0.5 * PI - off };
            let far = (end - from).abs() * ROUND;
            // In which direction it is, and how high, `q` of its way round the duck: 0 at the middle of the rope.
            let turn = |q: f32, apart: f32| {
                let y = (lerp(middle + if left { apart } else { -apart }, high, q * smooth(0.0, 1.0, u)) * p.squash).max(THICK.min(high));
                Vec2::new(lerp(from, end, q), y - down)
            };
            let tight = |at: Vec2| girth.at(at.x, at.y.max(HIPS.min(down)));
            let spot = |at: Vec2, out: f32| {
                let way = Vec3::new(at.x.sin(), 0.0, at.x.cos());
                let [wide, low] = lying((at.x - from).abs(), left);
                let hangs = way * (out + THICK * (1.1 + 1.7 * slips * left as u8 as f32)) + Vec3::Y * at.y.max(low * slips);
                lean.transform_point3(hangs).lerp(Vec3::new(p.at.x, low, 0.0) + way * wide, slips * smooth(0.30, 0.0, at.y - low))
            };
            let exit = turn(1.0, BIGHT);
            let exit = spot(exit, tight(exit));
            // Where nobody holds it any more, a short end sticks out. (On the ground the one on the right turns to the back.)
            let short = exit + lean.transform_vector3(Vec3::new(side(e) * 0.34, -0.16, 0.18 - 0.36 * slips * e as f32));
            let short = short.with_y(short.y.max(lerp(THICK, 0.055, slips)));
            // (A chick that is pulled onto the duck has its wing in it: the rope has not.)
            let q = own.transform_point3(tip);
            let a = q.x.atan2(q.z);
            let out = (girth.at(a, q.y) + THICK - q.x.hypot(q.z)).max(0.0);
            // (Nor does it cut across the wing of the duck, against which that chick is pressed then: it stays in front of it.)
            let tail = tip + lean.transform_vector3(Vec3::new(a.sin(), 0.0, a.cos()) * out + Vec3::Z * (0.8 * out).min(0.12));
            let tail = short.lerp(tail, taut);
            // It turns back in a round bend; from there on all its points are as far from each other. (On the ground there is room
            // for a wider one, and they are so everywhere: see `lying`.)
            let rest = exit.distance(tail);
            let bend = smooth(0.1, 0.5, u) * BIGHT;
            let step = (far + rest - BIGHT) / (MID - 2) as f32;
            let way: [(f32, f32); MID + 1] = std::array::from_fn(|k| {
                let (d, apart) = [(0.0, 0.0), (0.3 * BIGHT, 0.71 * bend)].get(k).copied().unwrap_or((BIGHT + step * k.max(2) as f32 - 2.0 * step, bend));
                (lerp(d, (far + rest) * k as f32 / MID as f32, slips), apart)
            });
            let round = way.map(|(d, apart)| turn((d / far.max(1e-6)).min(1.0), apart));
            // It is drawn tight. But it goes straight from one point to the next: between them there may be the corner of a wing.
            let mut wide = round.map(tight);
            for _ in 0..2 {
                for k in 1..=MID {
                    for q in [0.25, 0.5, 0.75] {
                        let lack = tight(round[k - 1].lerp(round[k], q)) - lerp(wide[k - 1], wide[k], q);
                        if lack > 0.0 {
                            let much = lack / (q * q + (1.0 - q) * (1.0 - q));
                            wide[k - 1] += much * (1.0 - q);
                            wide[k] += much * q;
                        }
                    }
                }
            }
            std::array::from_fn::<Vec3, { MID + 1 }, _>(|k| {
                let q = (way[k].0 - far) / rest;
                if q < 0.0 {
                    return spot(round[k], wide[k]);
                }
                // (Pulled tight it goes on straight to the chick; but past the duck, not through it.)
                let p = own.transform_point3(exit.lerp(tail, q) + Vec3::Y * (0.06 * arc(q)));
                let (a, r) = (p.x.atan2(p.z), p.x.hypot(p.z).max(1e-3));
                let out = (girth.at(a, p.y) + 1.1 * THICK - r).max(0.0) * taut;
                lean.transform_point3(p + Vec3::new(p.x, 0.0, p.z) * (out / r))
            })
        });
        std::array::from_fn(|i| halves[(i > MID) as usize][i.abs_diff(MID)])
    }
    /// Does a chick still hold that end of what is wound round the duck? 1: it does, 0: it has lost it.
    fn taut(&self, e: usize) -> f32 {
        match self.scene {
            super::Scene::End(End::Dumpling) => smooth(BUMP[e] + 0.07, BUMP[e], self.t),
            _ => 0.0,
        }
    }

    // ---- onto its behind ----

    fn butt(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        // Down; then up again, less and less.
        const HITS: [f32; 4] = [0.28, 0.614, 0.845, 0.993];
        const DOWN: f32 = HITS[0];
        const SOFT: f32 = 0.012;
        const HEARD: &[Note] = &[
            (STILL, Sound::Slide, 1.1, 0.7, 0.0),
            (DOWN, Sound::Thud, 1.0, 0.9, 0.0),
            (DOWN + SOFT, Sound::DuangBelly, 0.9, 1.0, 0.0),
            (HITS[1] + SOFT, Sound::DuangBelly, 1.06, 0.66, 0.0),
            (HITS[2] + SOFT, Sound::DuangBelly, 1.24, 0.44, 0.0),
            (HITS[3] + SOFT, Sound::DuangBelly, 1.44, 0.26, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            self.drop([true; 2], &|i| Vec3::new(0.0, 3.4, 2.0) * (PI * i as f32 / (N - 1) as f32).sin());
        }
        if let Some(i) = HITS.iter().position(|h| at(*h)) {
            let k = [1.0, 0.62, 0.38, 0.18][i];
            self.body.tall.x -= 0.18 * k;
            self.body.tall.v -= 6.5 * k;
            c.soft.kick(Node::Butt, Vec3::new(0.0, -2.6, 0.0) * k);
            c.soft.kick(Node::Belly, Vec3::new(0.0, -2.8, 1.2) * k);
            c.soft.kick(Node::CheekL, Vec3::new(0.8, -2.6, 0.0) * k);
            c.soft.kick(Node::CheekR, Vec3::new(-0.8, -2.6, 0.0) * k);
            self.stage.crash(0.0, 0.6, 0.9 * k, c.rng);
            self.held = [false; 2];
        }
        let p = &mut *c.pose;
        self.body.tall.to(0.0, 3.6, 0.22, c.dt);
        let u = part(STILL, DOWN, t);
        let sat = smooth(0.0, 0.8, u);
        let mut y = 0.62 * arc(u * 0.94 + 0.03) * (u < 1.0) as u8 as f32;
        for w in HITS.windows(2) {
            let long = w[1] - w[0];
            y += G / 8.0 * long * long * arc((t - w[0]) / long);
        }
        p.at.y = y.max(if u < 1.0 { self.body.y } else { 0.0 });
        p.squash = 1.0 + self.body.tall.x;
        // Feet up, then stretched out before it.
        let kick = smooth(0.0, 0.45, u) * smooth(HITS[1], DOWN, t);
        p.pitch = lerp(-0.10, 0.10, sat) + 0.42 * kick;
        p.hips.y = -0.06 * sat;
        p.lean.x = 0.10 * sat;
        for i in 0..2 {
            let m = if i == 0 { 1.0 } else { -1.0 };
            let flap = (t * 40.0 + i as f32).sin();
            // (Pressed flat it is not high enough for them to be up there.)
            p.foot[i].at = Vec3::new(0.10 * m, (0.10 + 0.34 * kick + 0.25 * y) * p.squash.min(1.0), 0.42) * sat;
            p.foot[i].pitch = lerp(0.35, 1.05, sat);
            p.foot[i].yaw = 0.25 * sat;
            p.wing[i] = Wing { raise: lerp(0.35, 1.5 + 0.35 * flap, smooth(HITS[2], DOWN, t) * sat), swing: -0.3 * sat, twist: 0.0 };
        }
        p.beak = 0.8 * smooth(HITS[3], DOWN, t);
        if t >= DOWN && t < HITS[3] {
            p.face = Face { smile: -0.4, blush: 1.0, ..Face::both(Eye::SQUEEZE) };
        }
        // Has anybody seen that? No? It whistles.
        let s = t - HITS[3] - 0.10;
        if s > 0.0 {
            p.life = 0.6;
            p.face = Face { smile: 0.1, blush: 1.0, ..Face::default() };
            p.beak = 0.0;
            let to = if s < 0.30 { -1.0 } else if s < 0.65 { 1.0 } else { 0.0 };
            glide(&mut self.glance, to, 0.035, c.dt);
            p.head.y = 0.55 * self.glance;
            p.face.look = [self.glance, 0.0];
            let w = s - 0.95;
            let tune = [(0.0, 0), (0.24, 4), (0.48, 7), (0.84, 5), (1.08, 2)];
            let bar = w.rem_euclid(3.6);
            if w > 0.0 {
                let k = smooth(0.0, 0.2, w);
                p.head = p.head.lerp(Vec3::new(0.20, 0.30, 0.10 * (w * TAU * 1.04).sin()), k);
                p.face.look = [lerp(p.face.look[0], 0.8, k), 0.7 * k];
                for e in &mut p.face.eye {
                    e.upper = lerp(1.0, 0.68, k);
                }
                p.foot[0].pitch += 0.22 * (w * TAU * 2.08).sin() * k;
                for (at, step) in tune {
                    c.pose.beak = c.pose.beak.max(0.30 * arc((bar - at + 0.02) / 0.26));
                    if bar >= at && bar - c.dt < at && w < 4.0 {
                        c.sound(Sound::Hum, tone(step + 7), 0.4);
                        c.fx.pop(Bit::Note, Vec2::new(0.78, 1.32), c.rng);
                    }
                }
            }
        }
        self.crown = 1.95;
        self.gloat(t, DOWN, kids);
    }

    // ---- the chicks fly ----

    fn fly(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const DOWN: [f32; 2] = [0.70, 0.92];
        const FALL: f32 = 0.42;
        const HEARD: &[Note] = &[
            (STILL, Sound::Slide, 1.5, 0.5, -0.5),
            (STILL + 0.04, Sound::Slide, 1.8, 0.5, 0.5),
            (STILL + 0.05, Sound::Peep, 1.3, 0.7, -0.5),
            (STILL + 0.05, Sound::Peep, 1.5, 0.7, 0.5),
            (DOWN[0], Sound::Thud, 1.35, 0.6, 0.6),
            (DOWN[1], Sound::Bonk, 1.1, 0.7, 0.0),
            (DOWN[1] + 0.02, Sound::DuangHead, 1.0, 0.8, 0.0),
            (DOWN[1] + 0.65, Sound::Muffled, 0.9, 0.4, 0.0),
            (DOWN[1] + 0.95, Sound::Peep, 1.189, 0.6, 0.0),
            (KNOCK, Sound::Bonk, 0.85, 0.8, 0.0),
            (KNOCK + 0.02, Sound::DuangHead, 1.2, 0.6, 0.0),
            (KNOCK + 0.05, Sound::Peep, 1.5, 0.6, 0.4),
            (KNOCK + FALL, Sound::Thud, 1.45, 0.5, 0.6),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            self.drop([false; 2], &|i| {
                // Its ends whip up; its middle drops before the toes. (Not so high that they would come straight down on what
                // lies there already: that makes corners.)
                let s = i as f32 / (N - 1) as f32 * 2.0 - 1.0;
                Vec3::new(-s, 3.0 * s.abs().powf(1.5) + 0.3, 2.2 * (1.0 - s * s))
            });
        }
        // It looks after them, from one to the other.
        self.stands(c);
        let p = &mut *c.pose;
        self.body.tall.to(0.0, 3.0, 0.20, c.dt);
        p.squash = 1.0 + self.body.tall.x;
        startled(p, smooth(DOWN[1] + 0.2, DOWN[1], t).max(smooth(0.1, 0.0, t)) * 0.8);
        p.squash = 1.0 + self.body.tall.x;
        let to = (t * 9.0).sin() * smooth(DOWN[1], 0.6, t);
        p.head.y = 0.45 * to;
        p.head.x = 0.30 * smooth(0.10, 0.25, t);
        p.face.look = [to, 1.0];
        if t > KNOCK {
            // Was that my board?
            let s = t - KNOCK;
            let k = smooth(0.0, 0.10, s);
            startled(p, k * smooth(0.95, 0.65, s));
            p.squash = 1.0 + self.body.tall.x;
            p.head.y = 0.42 * k * smooth(2.4, 1.9, s);
            p.face.look = [0.9 * smooth(2.4, 1.9, s), -0.4 * k];
            p.life = smooth(0.8, 1.2, s);
        } else if t > DOWN[1] {
            // There it sits. The duck looks up without moving its head.
            let s = t - DOWN[1];
            let k = smooth(0.30, 0.55, s);
            p.life = 0.3 * k;
            p.curious = 0.0;
            p.face = Face { look: [0.0, 1.0], smile: -0.45, blush: 0.9, brow: 0.9 * k, worry: 0.7, ..Face::both(if s < 0.18 { Eye::SQUEEZE } else { Eye { upper: 1.0 - 0.25 * k, ..Eye::OPEN } }) };
            p.head = Vec3::new(0.02, 0.0, 0.05 * (s * TAU * 0.8).sin() * smooth(0.3, 0.8, s));
            p.beak = 0.05;
            for w in &mut p.wing {
                w.raise = lerp(0.9, 0.25, k);
            }
            if at(DOWN[1] + 0.65) {
                c.fx.pop(Bit::Sweat, Vec2::new(0.6, 1.5), c.rng);
            }
        }
        if at(KNOCK) {
            self.body.tall.x -= 0.05;
            self.body.tall.v -= 4.0;
            c.soft.kick(Node::Head, Vec3::new(1.4, -1.2, 0.0));
        }
        if at(DOWN[0]) || at(KNOCK + FALL) {
            self.stage.crash(POST, 0.6, 0.55, c.rng);
        }
        if at(DOWN[1]) {
            self.body.tall.x -= 0.10;
            self.body.tall.v -= 6.0;
            c.soft.kick(Node::Head, Vec3::new(0.0, -2.0, 0.0));
        }
        // Head over heels: one to the other side, one onto the duck.
        let top = top(c.pose) - Vec3::Y * 0.05;
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let u = part(STILL, DOWN[who], t);
            let from = Vec3::new(m * POST, 0.0, 0.0);
            let to = if who == 0 { Vec3::new(-m * POST, 0.0, 0.0) } else { top };
            if t < STILL {
                continue;
            }
            if u < 1.0 {
                let mut at = from.lerp(to, u) + Vec3::Y * ([2.10, 1.50][who] * arc(u));
                at.z += [0.75, -0.55][who] * arc(u);
                *k = chicks::tumble(who, at, -m, smooth(0.0, 0.92, u), t);
            } else if who == 0 {
                let s = t - DOWN[0];
                // It comes round, and runs home behind the duck's back.
                let run = part(1.6, 2.6, s);
                let mut b = chicks::runs(who, lerp(POST, -POST, run), -1.0, s, 4.4);
                b.at.z = -0.95 * smooth(0.0, 0.25, run) * smooth(1.0, 0.75, run);
                *k = chicks::dazed(who, to, s).mix(&b, smooth(1.45, 1.65, s));
                *k = k.mix(&chicks::laugh(who, -POST, t, 0.8), smooth(2.6, 2.8, s));
            } else if t < KNOCK {
                let s = t - DOWN[1];
                let mut a = chicks::stands(who, 0.0);
                (a.at, a.yaw) = (to, 0.0);
                a.squash = 0.90 - 0.35 * (-s * 12.0).exp() + 0.14 * ring(s, 4.0, 4.0);
                a.look = Vec2::new(0.4 * (s * 1.3).sin(), -0.9);
                a.head.x = -0.20;
                a.wing = [0.8 + 0.25 * (s * 7.0).sin(), 0.8 - 0.25 * (s * 7.0).sin()];
                *k = a;
                if at(DOWN[1] + 0.95) {
                    self.lids.peep[1] = 0.0;
                }
            } else {
                // The board knocks it off, and it lands where it belongs.
                let s = t - KNOCK;
                let u = s / FALL;
                let home = Vec3::new(POST, 0.0, 0.0);
                *k = if u < 1.0 {
                    chicks::tumble(who, top.lerp(home, u) + Vec3::new(0.0, 0.30, 0.45) * arc(u), 1.0, u, t)
                } else {
                    chicks::dazed(who, home, s - FALL).mix(&chicks::laugh(who, POST, t, 0.8), smooth(1.9, 2.2, s))
                };
            }
        }
        self.crown = if t > DOWN[1] && t < KNOCK { 2.55 } else { 2.05 };
    }
    /// A chick that sits on the duck's head goes with it, wobble and all.
    pub(super) fn seat(&self, who: usize, k: &Chick, rig: &Rig) -> Chick {
        let mut k = *k;
        if who == 1 && self.cut.is_none() && self.scene == super::Scene::End(End::Fly) && self.t > 0.92 && self.t < KNOCK {
            let h = rig.hook(Hook::Crown);
            k.at = Vec3::from(h.translation) - Vec3::Y * 0.05;
            k.roll += h.matrix3.x_axis.y.clamp(-0.5, 0.5);
        }
        k
    }

    // ---- a moustache ----

    fn moustache(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const ON: f32 = 0.36;
        const HEARD: &[Note] = &[
            (STILL, Sound::Whoosh, 1.3, 0.6, 0.0),
            (ON, Sound::Bonk, 1.4, 0.35, 0.0),
            (ON + 0.66, Sound::Ga, 1.25, 0.7, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            self.held = [false; 2];
        }
        if at(ON) {
            c.soft.kick(Node::Beak, Vec3::new(0.0, -1.5, 0.0));
        }
        self.way = Way::Beak(part(STILL, ON, t));
        (self.twirl, self.flick) = (0.0, [0.0; 2]);
        self.stands(c);
        let p = &mut *c.pose;
        if t < ON {
            startled(p, 1.0);
        } else {
            // It has to have a look at this.
            let s = t - ON;
            p.life = 0.0;
            p.curious = 0.0;
            p.face = Face { look: [0.0, -1.0], smile: 0.0, ..Face::both(Eye { upper: 1.08, lower: 1.0, size: 1.10, ..Eye::OPEN }) };
            blink(&mut p.face, s - 0.26);
            blink(&mut p.face, s - 0.44);
            p.head.x = -0.08;
            p.head.z = 0.16 * smooth(0.62, 0.72, s) * smooth(1.35, 1.2, s);
            p.beak = 0.45 * arc((s - 0.66) / 0.25);
            if at(ON + 0.66) {
                c.bubble.say("嘎？");
            }
            // Not bad, in fact. It twirls one end of it; then it looks at us: well? And both ends twitch, twice.
            const PROUD: f32 = 1.35;
            const AGAIN: f32 = 3.6;
            let on = smooth(0.0, 0.30, s - PROUD);
            let q = (s - PROUD).max(0.0) % AGAIN;
            let holds = smooth(0.0, 0.28, q) * smooth(1.90, 1.66, q);
            let shows = on * smooth(1.72, 2.05, q) * smooth(AGAIN, AGAIN - 0.3, q);
            if on > 0.0 {
                let turns = on * (1.0 - shows);
                p.face.smile = lerp(0.0, 0.9, on);
                p.face.eye[1].upper = lerp(lerp(1.08, 1.0, on), 0.45, turns);
                mien::SMUG.on(p, shows);
                // (Its beak smiles below the moustache, where nobody sees it: so its eyes have to.)
                for e in &mut p.face.eye {
                    (e.upper, e.lower) = (e.upper + 0.20 * shows, e.lower - 0.22 * shows);
                }
                p.face.look = [0.2 * turns, lerp(-1.0, 0.1 * turns, on)];
                if (2.70..3.02).contains(&q) {
                    p.face.eye[1] = Eye::HAPPY;
                }
                p.life = 0.5 * on;
                p.head = p.head * (1.0 - on) + Vec3::new(0.10, -0.28, 0.10) * turns + Vec3::new(0.10, 0.04, -0.08) * shows;
                p.wing[1] = Wing { raise: (1.22 + 0.09 * (t * TWIRLS).sin()) * holds, swing: (0.62 + 0.09 * (t * TWIRLS).cos()) * holds, twist: 0.0 };
                p.lean.x = 0.05 * on;
            }
            // (Out of the first fright it comes quickly, but not with a jerk.)
            let mut was = *p;
            startled(&mut was, 1.0);
            *p = was.mix(p, smooth(0.0, 0.10, s));
            self.twirl = holds;
            let kick = |at: f32, much: f32| much * ring(s - at, 4.0, 8.0);
            let twitch = |at: f32, much: f32| if s > PROUD { much * ring(q - at, 4.0, 9.0) } else { 0.0 };
            let both = kick(0.0, -0.16) + kick(0.70, 0.07) + twitch(2.30, 0.24) + twitch(2.72, 0.24);
            self.flick = [both + twitch(1.72, 0.12), both];
        }
        self.gloat(t, 0.45, kids);
    }
    /// The rope as it hangs on something of the duck: only the rig knows where that is.
    pub(super) fn tied(&self, rig: &Rig, cam: &Cam) -> Line {
        let line = match self.way {
            Way::Beak(u) => self.whiskers(rig, u),
            Way::Coil(u) if self.game => {
                let line = self.wound(rig, cam, u);
                let begun = if self.scene == super::Scene::End(End::Dumpling) { smooth(STILL, STILL + 0.035, self.t) } else { 1.0 };
                if begun >= 1.0 {
                    return line;
                }
                rope::mix(&self.shot.line, &line, begun)
            }
            Way::Coil(u) => return self.solo.from_there(self.wound(rig, cam, u)),
            Way::Own(a) => self.own(rig, a),
            _ => self.shot.line,
        };
        self.outside(rig, cam, &line)
    }
    /// The rope as a moustache: it has flown up from its shins to its beak, so far, and hangs there.
    fn whiskers(&self, rig: &Rig, u: f32) -> Line {
        let h = rig.hook(Hook::Beak);
        // One end of it goes round with the wing that has it.
        let (sin, cos) = (self.t * TWIRLS).sin_cos();
        let round = Vec3::new(0.045 * cos, 0.045 * sin, 0.0) * self.twirl;
        let k = smooth(0.0, 1.0, u);
        std::array::from_fn(|i| {
            let (e, m) = if i < N / 2 { (0, -1.0) } else { (1, 1.0) };
            let j = i.abs_diff(N / 2);
            let [x, y, z] = WHISKER[j];
            // Below the beak the two halves cross, one before the other.
            let cross = if e == 0 && (11..18).contains(&j) { 0.075 * smooth(0.24, 0.06, x.abs()) } else { 0.0 };
            let up = self.flick[e] * (x / 0.85).powi(2);
            let own = Vec3::new(m * x, y + up, z + cross) + if e == 0 { round * (0.25 * (j as f32 - 16.0)).max(0.0) } else { Vec3::ZERO };
            // On its way up it passes the belly in front.
            self.shot.line[i].lerp(h.transform_point3(own), k) + Vec3::new(0.0, 0.42 * arc(k), 0.80 * smooth(0.0, 0.12, k) * smooth(1.0, 0.45, k))
        })
    }
    /// Not a piece of it goes through the duck.
    fn outside(&self, rig: &Rig, cam: &Cam, line: &Line) -> Line {
        let p = &self.shot.pose;
        // Most of the time it is far away from it.
        let (top, deep) = (p.at.y + 2.2, 1.0 + 1.2 * p.pitch.abs());
        if !line.iter().any(|q| q.x.abs() < 1.5 && q.y < top && q.z.abs() < deep) {
            return *line;
        }
        let side = if matches!(self.way, Way::Beak(_)) { Side::Front } else { Side::Near };
        let free = |i: usize| match self.way {
            // What the duck holds in its own wings lies in them. Over its head it just goes behind it; or, once it has come to the
            // front, past its temples, grips and all: its wings are up there.
            Way::Own(a) => {
                let high = smooth(0.90, 1.15, line[i].y - p.at.y);
                let held = smooth(0.14, 0.02, i.min(N - 1 - i) as f32 / (N - 1) as f32);
                lerp(1.0 - held, (a > OVER) as u8 as f32, high)
            }
            // What lies on the ground lies under it, and its feet go over it.
            Way::Loose | Way::Reeled(_) => smooth(1.2 * THICK, 2.5 * THICK, line[i].y),
            _ => 1.0,
        };
        let (depth, thick) = (Depth::of(rig, cam), THICK.max(2.0 / cam.unit) + 0.01);
        let line = match self.way {
            // From behind its head to the front of it there is no way but round the outside: its wings go wide up there.
            Way::Own(a) => depth.beside(line, thick, smooth(OVER - 0.75, OVER - 0.13, a) * smooth(OVER + 0.75, OVER + 0.13, a), p.at.y + 0.90),
            _ => *line,
        };
        depth.clear(&line, side, thick, &free)
    }

    // ---- so near ----

    fn thump(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const DOWN: f32 = 0.30;
        const BEATS: [f32; 3] = [0.62, 0.86, 1.10];
        const HEARD: &[Note] = &[
            (STILL, Sound::Slide, 0.9, 0.6, 0.0),
            (DOWN, Sound::Thud, 1.1, 0.7, 0.0),
            (BEATS[0], Sound::Thud, 1.3, 0.55, 0.0),
            (BEATS[0] + 0.01, Sound::DuangWing, 0.9, 0.5, 0.0),
            (BEATS[1], Sound::Thud, 1.3, 0.55, 0.0),
            (BEATS[1] + 0.01, Sound::DuangWing, 0.9, 0.5, 0.0),
            (BEATS[2], Sound::Thud, 1.3, 0.55, 0.0),
            (BEATS[2] + 0.01, Sound::DuangWing, 0.9, 0.5, 0.0),
            (BEATS[2] + 0.75, Sound::Sniff, 1.0, 0.5, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            self.drop([false; 2], &|i| Vec3::new(0.0, 0.3, 3.2) * (PI * i as f32 / (N - 1) as f32).sin());
        }
        if at(DOWN) {
            self.body.tall.v -= 4.5;
            self.stage.crash(0.0, 0.95, 0.7, c.rng);
            c.soft.kick(Node::Belly, Vec3::new(0.0, -2.4, 1.0));
        }
        self.body.tall.to(0.0, 3.4, 0.24, c.dt);
        let k = smooth(STILL, DOWN, t);
        // Up slowly, down fast.
        let raised = BEATS.iter().fold(0.0f32, |k, b| k.max(smooth(b - 0.22, b - 0.07, t) * smooth(*b, b - 0.05, t)));
        if BEATS.iter().any(|b| at(*b)) {
            self.body.tall.v -= 2.4;
            c.soft.kick(Node::CheekL, Vec3::new(0.4, -1.8, 0.0));
            c.soft.kick(Node::CheekR, Vec3::new(-0.4, -1.8, 0.0));
            self.stage.sides(1.0, 2, 0.8, c.rng);
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Drop, Vec2::new(0.35 * m, 1.05), c.rng);
            }
        }
        let beating = smooth(DOWN, DOWN + 0.10, t) * smooth(BEATS[2] + 0.35, BEATS[2] + 0.15, t);
        let p = &mut *c.pose;
        // On its behind, legs apart, bent over its misery.
        p.squash = 1.0 + self.body.tall.x;
        p.pitch = -0.10 * (1.0 - k);
        p.hips.y = -0.08 * k;
        p.lean.x = -0.34 * k * (0.45 + 0.55 * beating) + 0.16 * raised;
        p.head.x = -0.12 * k + 0.25 * raised;
        for i in 0..2 {
            let m = if i == 0 { 1.0 } else { -1.0 };
            p.foot[i].at = Vec3::new(0.16 * m, 0.09, 0.42) * k;
            p.foot[i].pitch = lerp(0.35, 1.0, k);
            p.foot[i].yaw = 0.35 * k;
            let beat = Wing { raise: lerp(0.45, 1.50, raised), swing: lerp(0.35, -0.35, raised), twist: 0.0 };
            let rest = Wing { raise: 0.30, swing: 0.40, twist: 0.0 };
            p.wing[i] = Wing { raise: lerp(rest.raise, beat.raise, beating), swing: lerp(rest.swing, beat.swing, beating), twist: 0.0 };
        }
        let s = t - BEATS[2] - 0.25;
        p.face = Face { smile: -1.0, blush: 1.0, brow: 1.0, worry: 1.0, ..Face::both(if s < 0.0 { Eye::SQUEEZE } else { Eye { upper: 0.72, tilt: 0.30, ..Eye::OPEN } }) };
        p.beak = if s < 0.0 { 0.25 + 0.55 * raised } else { 0.08 };
        if s > 0.0 {
            p.life = 0.8;
            // Sniff.
            p.head.x += 0.10 * arc((s - 0.5) / 0.25) + 0.10 * arc((s - 0.8) / 0.25);
        }
        // There, there.
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let u = part(0.42, 0.86, t);
            let x = m * lerp(POST, 1.06, u);
            let run = chicks::runs(who, x, -m, t, 2.7);
            let mut by = Chick { at: Vec3::new(x, 0.0, 0.22), yaw: -m * 0.6, ..Chick::new(who) };
            let pat = (t * TAU * 2.4 + who as f32 * 1.4).sin();
            by.wing[who] = 1.35 + 0.30 * pat * smooth(3.4, 2.6, t);
            by.reach[who] = 0.55;
            by.squash = 1.0 + 0.03 * pat * smooth(3.4, 2.6, t);
            by.look = Vec2::new(-m * 0.5, 0.5);
            by.roll = m * 0.10;
            by.head.z = m * 0.18;
            by.beak = 0.12;
            let near = run.mix(&by, smooth(0.80, 0.95, t));
            *k = k.mix(&near, smooth(0.36, 0.50, t));
        }
        self.crown = 1.85;
    }

    // ---- hooray ----

    fn toss(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        // Lifted, thrown three times, set down.
        const LIFT: f32 = 0.42;
        const HOLD: f32 = 0.62;
        const HIGH: [f32; 3] = [0.42, 0.58, 0.72];
        const LONG: f32 = 0.44;
        const UP: [f32; 4] = [LIFT, LIFT + LONG, LIFT + 2.0 * LONG, LIFT + 3.0 * LONG];
        const HEARD: &[Note] = &[
            (STILL, Sound::Surprise, 1.1, 0.6, 0.0),
            (UP[0], Sound::Whoosh, 1.0, 0.45, 0.0),
            (UP[0] + 0.02, Sound::Peep, 1.0, 0.6, 0.0),
            (UP[1], Sound::DuangBelly, 1.1, 0.6, 0.0),
            (UP[1], Sound::Whoosh, 1.15, 0.45, 0.0),
            (UP[1] + 0.02, Sound::Peep, 1.2, 0.6, 0.0),
            (UP[2], Sound::DuangBelly, 1.22, 0.6, 0.0),
            (UP[2], Sound::Whoosh, 1.30, 0.45, 0.0),
            (UP[2] + 0.02, Sound::Peep, 1.4, 0.6, 0.0),
            (UP[3], Sound::DuangBelly, 1.34, 0.6, 0.0),
            (UP[3] + 0.12, Sound::Thud, 1.2, 0.5, 0.0),
        ];
        read(c, t, HEARD);
        self.caught(c, kids);
        if at(STILL) {
            // Away with it, out of their way. Its middle comes to lie before the toes.
            let line = self.seen();
            self.drop([false; 2], &|i| {
                let aside = smooth(0.35, 0.7, (i as f32 / (N - 1) as f32 * 2.0 - 1.0).abs());
                Vec3::new(0.0, 1.2 + 0.6 * (i as f32 * 0.55).sin() * aside, lerp((0.93 - line[i].z) * 5.4, 3.0, aside))
            });
        }
        self.stands(c);
        let p = &mut *c.pose;
        self.body.tall.to(0.0, 3.4, 0.22, c.dt);
        p.squash = 1.0 + self.body.tall.x;
        startled(p, smooth(0.34, 0.24, t));
        let glad = smooth(0.24, 0.36, t);
        if glad > 0.5 {
            p.life = 0.0;
            p.face = Face { smile: 1.0, blush: 1.0, ..Face::both(Eye::HAPPY) };
        }
        let done = UP[3];
        let up = smooth(LIFT - 0.10, LIFT, t) * smooth(done + 0.12, done, t);
        let mut y = HOLD * up;
        // Which of the three it is, and how much of it is over. The last one with a turn.
        let u = (t - LIFT) / LONG;
        let i = (u.max(0.0) as usize).min(2);
        let u = u - i as f32;
        let air = arc(u);
        y += HIGH[i] * air;
        if i == 2 && u < 1.0 {
            p.yaw = TAU * smooth(0.05, 0.95, u);
        }
        if UP.iter().any(|b| at(*b)) {
            if t < done {
                self.body.tall.v += 3.0;
                self.stage.confetti(8, c.rng);
            }
            if t >= UP[1] {
                self.body.tall.v -= 5.0;
                c.soft.kick(Node::Belly, Vec3::new(0.0, -2.4, 0.8));
            }
        }
        if at(done + 0.12) {
            self.body.tall.v -= 4.0;
            self.stage.sides(0.5, 2, 0.9, c.rng);
        }
        p.at.y = y.max(self.body.y);
        let flap = (t * TAU * 7.0).sin();
        for (i, w) in p.wing.iter_mut().enumerate() {
            let m = if i == 0 { 1.0 } else { -1.0 };
            (w.raise, w.swing) = (lerp(w.raise, 1.25 + 0.40 * flap * m, glad), lerp(w.swing, -0.35, glad));
        }
        for (i, f) in p.foot.iter_mut().enumerate() {
            f.pitch += 0.6 * air * (t * TAU * 3.0 + i as f32 * PI).sin();
            f.at.z += 0.12 * air * (t * TAU * 3.0 + i as f32 * PI).cos();
        }
        p.beak = p.beak.max(0.75 * glad * (0.6 + 0.4 * flap));
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let u = part(0.12, LIFT - 0.06, t);
            let run = chicks::runs(who, m * lerp(POST, 0.50, u), -m, t, 5.0);
            // Below it, wings up: they give a little when it lands on them.
            let mut a = Chick::new(who);
            a.at = Vec3::new(m * 0.50, 0.0, 0.10);
            a.yaw = -m * 0.35;
            a.wing = [1.85; 2];
            a.look = Vec2::new(-m * 0.3, 1.0);
            a.beak = 0.7 * air;
            a.squash = lerp(0.90, 1.10, smooth(0.0, 0.5, air));
            let under = run.mix(&a, smooth(LIFT - 0.10, LIFT - 0.02, t));
            *k = k.mix(&under, smooth(0.08, 0.16, t));
            // Then to its sides, dancing.
            let out = smooth(done + 0.02, done + 0.22, t);
            *k = k.mix(&chicks::stands(who, m * 1.25).cheer(t - done), out);
        }
        if t > done + 0.3 {
            // It dances with them.
            let k = smooth(done + 0.3, done + 0.5, t);
            let u = ((t - done - 0.3) / 0.42).fract();
            p.at.y += 0.10 * arc(u) * smooth(End::Toss.board() + 0.3, End::Toss.board() + 0.7, t);
            p.squash += 0.05 * (u * TAU).cos() * k;
            p.roll = 0.09 * ((t - done - 0.3) / 0.84 * TAU).sin() * k;
        }
        self.crown = 2.05;
    }
    fn hug(&mut self, c: &mut Ctx, t: f32, kids: &mut [Chick; 2]) {
        let dt = c.dt;
        let at = |x: f32| passes(t, dt, x);
        const TOGETHER: f32 = 0.52;
        read(c, t, &[(0.0, Sound::Fanfare, 1.0, 0.8, 0.0), (0.55, Sound::DuangBelly, 1.15, 0.6, 0.0)]);
        // It goes on round behind the duck. Then up with it!
        const UP: f32 = 0.10;
        if t < UP {
            self.a = TAU + 1.25 * (t / UP);
            self.way = Way::Swung(self.a);
        }
        if at(UP) {
            self.drop([false; 2], &|i| {
                let s = i as f32 / (N - 1) as f32 * 2.0 - 1.0;
                Vec3::new(0.0, 7.2 - 0.8 * s * s, -0.5)
            });
            self.stage.confetti(24, c.rng);
        }
        if at(0.55) {
            self.stage.confetti(24, c.rng);
            c.soft.shake(Vec3::new(0.0, 1.6, 0.0));
            self.body.tall.v += 3.0;
        }
        self.stands(c);
        self.body.tall.to(0.0, 3.4, 0.22, c.dt);
        let near = smooth(TOGETHER - 0.12, TOGETHER + 0.05, t);
        let p = &mut *c.pose;
        // All three hop together, cheek to cheek.
        let u = (t / 0.40).fract();
        let board = End::Hug.board();
        let hop = arc(u) * near * lerp(0.17, 0.06, smooth(board - 0.3, board, t));
        p.at.y = p.at.y.max(hop);
        p.squash = 1.0 + self.body.tall.x + 0.05 * (u * TAU).cos() * near;
        p.life = 0.0;
        p.face = Face { smile: 1.0, blush: 1.0, ..Face::both(Eye::HAPPY) };
        p.beak = 0.45 + 0.25 * (t * TAU * 2.5).sin();
        p.roll = 0.05 * (t * TAU / 0.8).sin() * near;
        p.head.z = -0.10 * (t * TAU / 0.8).sin() * near;
        for w in &mut p.wing {
            // Round the backs of both.
            *w = Wing { raise: lerp(1.5, 1.15, near), swing: lerp(-0.35, -0.10, near), twist: 0.0 };
        }
        for (who, k) in kids.iter_mut().enumerate() {
            let m = side(who);
            let u = part(0.10, TOGETHER, t);
            let run = chicks::runs(who, m * lerp(POST, 0.92, u), -m, t, 4.0);
            // In front of its sides, so that all three faces are seen.
            let mut a = Chick { yaw: -m * 0.12, ..chicks::stands(who, m * 0.92) };
            (a.at.y, a.at.z) = (hop * 1.25, 0.42);
            a.roll = m * 0.16;
            a.head.z = m * 0.22;
            a.wing[who] = 0.9;
            a.reach[who] = 0.55;
            a.wing[1 - who] = 1.35 + 0.3 * (t * TAU * 5.0).sin();
            a.beak = 0.65;
            a.eyes = Eyes::Laughing;
            *k = run.mix(&a, near);
            *k = chicks::stands(who, m * POST).cheer(t).mix(k, smooth(0.04, 0.14, t));
        }
        if t > 0.6 && t < 2.6 && c.rng.chance(c.dt * 5.0) {
            c.fx.pop(Bit::Heart, Vec2::new(c.rng.range(-0.8, 0.8), 1.7), c.rng);
        }
        self.crown = 2.05;
    }

    /// Small things that belong to an end.
    pub(super) fn trimmings(&self, rig: &mut Rig, cam: &Cam) {
        if self.scene == super::Scene::End(End::Splat) && self.t > 0.84 {
            let h = rig.hook(Hook::Beak);
            thread_local!(static BLADE: Mesh = blade());
            BLADE.with(|b| rig.add(b, &h, Paint::SATIN, cam));
        }
    }
}

/// How far the duck reaches out, wings and all, by height and direction: what a rope drawn tight around it lies on.
struct Girth([[f32; WAYS]; BANDS]);
const WAYS: usize = 24;
const BANDS: usize = 14;
const BAND: f32 = 0.09;

impl Girth {
    /// `own`: from the stage to the axes it is measured in.
    fn of(rig: &Rig, cam: &Cam, own: &Affine3A) -> Self {
        let ways: [Vec2; WAYS] = std::array::from_fn(|k| (k as f32 * TAU / WAYS as f32).sin_cos().into());
        let mut far = [[0.2f32; WAYS]; BANDS];
        rig.spots(cam, &mut |p| {
            let p = own.transform_point3(p);
            let band = p.y / BAND;
            // It counts for the bands above and below it. (And little by little for the next one: else the rope would jump whenever the tip
            // of a wing or of a foot gets from one to the other.)
            for k in [-1.0, 0.0, 1.0, 2.0].map(|k| band.floor() + k) {
                let much = smooth(1.4, 1.0, (band - k).abs());
                if much > 0.0 && (0.0..BANDS as f32).contains(&k) {
                    for (f, w) in far[k as usize].iter_mut().zip(&ways) {
                        *f = f.max((p.x * w.x + p.z * w.y) * much);
                    }
                }
            }
        });
        Girth(far)
    }
    /// From the middle to the rope, in direction `a` at height `y`.
    fn at(&self, a: f32, y: f32) -> f32 {
        let band = (y / BAND).clamp(0.0, (BANDS - 2) as f32);
        let r = |row: &[f32; WAYS]| {
            let to = |k: usize| (a - k as f32 * TAU / WAYS as f32).cos();
            (0..WAYS).filter(|k| to(*k) > 0.3).map(|k| row[k] / to(k)).fold(f32::MAX, f32::min)
        };
        lerp(r(&self.0[band as usize]), r(&self.0[band as usize + 1]), band.fract())
    }
}

/// The rope that was wound round it, at rest around its feet: how far from the middle it lies there, and how high. `a`: how
/// far round, from the middle of the rope; both halves (`left`: the one that was wound higher) go round the same way.
fn lying(a: f32, left: bool) -> [f32; 2] {
    const BESIDE: f32 = 2.25 * THICK;
    // The lower half lies on the ground, loop beside loop, and the upper one in the grooves between them; behind the duck it
    // comes down outside.
    let over = if left { 1.5 + 1.2 * smooth(11.6, 13.4, a) } else { 1.0 + 0.6 * smooth(16.0, 17.0, a) };
    // We look at them from so low that the nearest loop hides those behind it, all but a sliver if they are as high. So of the
    // upper ones the farther one lies deeper: the first in front of the duck, the second behind it.
    let deep = 0.3 * smooth(0.8, 1.8, a) * smooth(8.1, 7.1, a);
    let up = if left { (2.0 * (1.0 - (over - 1.0).powi(2)).max(0.0).sqrt() - deep).max(0.0) } else { 1.73 * smooth(1.3, 0.0, a) };
    // Where it turns back there is room on the inside, behind its heels.
    const WIDE: f32 = 0.13;
    let turn = WIDE * (1.0 - (1.0 - a / 0.3).max(0.0).powi(2)).sqrt();
    let bend = if left { turn - WIDE } else { (0.5 * BESIDE - WIDE - turn) * smooth(1.2, 0.2, a) };
    [0.59 + BESIDE * (over + a / TAU) + bend, THICK * (1.0 + up)]
}

/// The top of its head, without the wobble.
pub(super) fn top(p: &Pose) -> Vec3 {
    thread_local!(static HIGH: f32 = (0..30).fold(2.4, |y, _| y - look::skin(Vec3::Y * y)));
    Rig::place(p, Vec3::Y * HIGH.with(|y| *y))
}

/// True in the one step in which `t` passes `at`.
#[inline(never)]
fn passes(t: f32, dt: f32, at: f32) -> bool {
    t >= at && t - dt < at
}

/// A blade of grass, from the corner of the beak.
fn blade() -> Mesh {
    let line: Vec<Vec3> = (0..10).map(|i| {
        let u = i as f32 / 9.0;
        Vec3::new(0.10 + 0.34 * u, 0.0 + 0.16 * u - 0.30 * u * u, -0.10 + 0.16 * u)
    }).collect();
    Mesh::tube(&line, &|u| 0.024 * (1.0 - u * u * 0.8), 6, &|u| hex(0x6FA84A).lerp(hex(0xA9D06B), u))
}

/// How fast it twirls the end of its moustache (radians a second).
const TWIRLS: f32 = 1.5 * TAU;
/// Half a moustache is a good deal of rope. From its middle it goes to the other side, turns back there, comes along below, and
/// goes out on its own side between the other two: so it is bushy, and nowhere does it bend sharply. In the beak's own axes, for
/// the half that ends on the right of the picture.
const WHISKER: [[f32; 3]; N / 2 + 1] = [
    // To the left,
    [0.0, 0.022, 0.045], [-0.10, 0.040, 0.022], [-0.20, 0.033, -0.035], [-0.30, 0.008, -0.105], [-0.395, -0.018, -0.165],
    [-0.48, -0.045, -0.215], [-0.55, -0.070, -0.255],
    // round,
    [-0.610, -0.098, -0.285], [-0.630, -0.148, -0.297], [-0.600, -0.195, -0.290], [-0.540, -0.208, -0.265],
    // back,
    [-0.43, -0.180, -0.20], [-0.30, -0.128, -0.125], [-0.16, -0.085, -0.045], [0.0, -0.062, 0.012],
    // out to the right, and up.
    [0.17, -0.040, -0.012], [0.33, -0.060, -0.115], [0.48, -0.108, -0.185], [0.62, -0.145, -0.255], [0.745, -0.128, -0.33],
    [0.83, -0.055, -0.395], [0.870, 0.045, -0.44], [0.870, 0.145, -0.462], [0.845, 0.240, -0.470], [0.80, 0.325, -0.470],
];
