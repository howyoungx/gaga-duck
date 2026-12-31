//! While it is small it needs no crate to hide in: it has half an eggshell on its head. Down with that, and there is nothing on the desktop but
//! an empty shell, with two feet under it. As soon as nobody looks it goes for a walk; when somebody does, it is a shell that has always
//! been there, one foot in the air.
use super::things::{blind, giggles, mix, Hand};
use super::{covers, face, part, smooth, strides, Both, CROSS};
use crate::acts::keys::{osc, wings};
use crate::acts::{Act, Ctx, Flow, Reach, Room, Touch};
use crate::canvas::Canvas;
use crate::fx::Bit;
use crate::grow::body::{sits, CAP};
use crate::mien;
use crate::pace::QUICK;
use crate::pet::Means;
use crate::pose::Pose;
use crate::props::{egg, tub};
use crate::rig::{Cam, Region, Rig};
use crate::synth::{Cue, Sound};
use crate::util::{back_out, bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};

/// So large the shell is once all of it is in there, so high above the ground its edge is, and so large is what is in there.
const BIG: f32 = 1.42;
const HEM: f32 = 0.27;
const FITS: f32 = 0.70;
/// One walk: so far (duck units), in so many steps and seconds.
const WAY: f32 = 0.90;
const STEPS: usize = 3;
const SECS: f32 = 0.60;
/// Further off than this nobody looks at it; nor does anybody whose hand has not moved for so long.
const FAR: f32 = 1.6;
const DOZES: f32 = 2.2;
/// On glass it goes for a walk every so often.
const EVERY: f32 = 2.5;
/// So long nobody has done anything: is anybody still looking for it?
const LONELY: f32 = 12.0;
/// It does not leave them for good: so far from where it has begun it turns round.
const ROAMS: f32 = 1.9;
/// So close to the edge of the screen it goes at most.
const EDGE: f32 = 1.05;

#[derive(Clone, Copy, PartialEq)]
enum At {
    /// It looks round, takes hold of the shell, and pulls that down over all of it.
    Dons,
    Shell,
    /// It lifts the shell a little. (True: nobody has knocked.)
    Peeps(bool),
    /// No shell any more. But it has its wings before its eyes.
    Bare,
}

pub struct Small {
    both: Both,
    at: At,
    u: f32,
    dt: f32,
    t: f32,
    hand: Hand,
    /// The shell: 0 it sits on its head, 1 it stands over it; how far it is tipped back; how it rocks.
    on: f32,
    open: f32,
    rocks: Wob,
    /// The walk it is on: which way, how far of it is done (0 to 1); and seconds since the last one was over.
    way: f32,
    gone: f32,
    rests: f32,
    from: f32,
    /// Their pointer on the desktop, how fast it comes this way, and for how long it still counts as looking.
    was: Option<Vec2>,
    comes: f32,
    looks: f32,
    idle: f32,
    /// It stands stock still: 1. And how often it had to.
    still: f32,
    froze: bool,
    stops: u32,
    walks: u32,
    knocks: u32,
    old: Option<(Pose, [Reach; 2])>,
    reach: [Reach; 2],
    /// The shell comes out of nowhere: it has something else on its head on other days.
    bare: bool,
    packs: f32,
}

impl Small {
    pub fn new(with: &str) -> Self {
        Small {
            both: Both::new("hide", with), at: At::Dons, u: 0.0, dt: 0.0, t: 0.0, hand: Hand::default(), on: 0.0, open: 0.0, rocks: Wob::default(),
            way: 0.0, gone: 0.0, rests: 0.0, from: 0.0, was: None, comes: 0.0, looks: 0.0, idle: 0.0, still: 0.0, froze: false, stops: 0, walks: 0, knocks: 0,
            old: None, reach: Default::default(), bare: false, packs: 0.0,
        }
    }
    fn now(&self, at: f32) -> bool {
        self.u >= at && self.u - self.dt < at
    }
    fn go(&mut self, at: At, pose: &Pose) {
        (self.at, self.u, self.old) = (at, 0.0, Some((*pose, self.reach)));
    }
    /// Does somebody look? Whoever comes closer does, and whoever is close and stirs; on glass everybody who has just put a finger there.
    #[optimize(size)]
    fn watched(&mut self, c: &Ctx) -> bool {
        self.idle += c.dt;
        let now = c.hand.pointer;
        if let (Some(a), Some(b)) = (now, self.was) {
            let (by, to) = ((a - b) / c.unit, (c.spot - Vec2::Y * 0.6 * c.unit - a).normalize_or_zero());
            if by.length() > 0.01 {
                self.idle = 0.0;
            }
            self.comes += (by.dot(to) / c.dt.max(1e-3) - self.comes) * (1.0 - (-c.dt * 18.0).exp());
        } else if now.is_some() || c.hand.hold.is_some() {
            (self.idle, self.comes) = (0.0, 0.0);
        }
        self.was = now;
        self.looks = (self.looks - c.dt).max(0.0);
        let sees = if c.means == Means::Touch {
            self.hand.at.is_some()
        } else {
            let far = self.hand.at.map_or(99.0, |p| p.distance(vec2(0.0, 0.6)));
            self.idle < DOZES && (far < FAR && self.comes > -0.6 || far < 5.0 && self.comes > 1.2)
        };
        if sees {
            self.looks = 0.22;
        }
        self.looks > 0.0
    }

    #[optimize(size)]
    fn dons(&mut self, c: &mut Ctx) {
        const TAKES: f32 = 0.62;
        const PULLS: f32 = 1.02;
        const LANDS: f32 = 1.34;
        let t = self.u;
        c.score(t - self.dt, t, &[(0.10, Sound::Whisper, 1.4, 0.4), (TAKES + 0.06, Sound::Tick, 1.3, 0.4), (PULLS - 0.04, Sound::Stretch, 1.5, 0.35), (PULLS + 0.08, Sound::Whoosh, 1.2, 0.5), (LANDS, Sound::Bonk, 1.1, 0.7)]);
        let lifts = smooth(PULLS - 0.16, PULLS + 0.06, t);
        self.on = 0.45 * lifts + 0.55 * part(PULLS + 0.06, LANDS, t).powi(2);
        if self.now(LANDS) {
            c.soft.bounce(-1.6);
            self.rocks.v = 2.6;
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Puff, vec2(0.95 * m, 0.05), c.rng);
            }
        }
        let holds = smooth(TAKES - 0.14, TAKES + 0.04, t) * smooth(LANDS, LANDS - 0.10, t);
        let p = &mut *c.pose;
        // Left, right: nobody. A good place it is, too: right here.
        let turn = hold(t, 0.30, 0.08, 0.08) - hold(t - 0.30, 0.30, 0.08, 0.08);
        mien::CURIOUS.looking(1.3 * turn, 0.1).put(p);
        p.head.y += 0.45 * turn;
        face(p, &mien::SMUG, 0.0, 0.2, smooth(TAKES - 0.05, TAKES + 0.08, t));
        // Up on its tips, and in it goes.
        p.squash += 0.08 * lifts * smooth(LANDS - 0.1, PULLS, t) - 0.10 * hold(t - TAKES, 0.26, 0.10, 0.10);
        p.at.y += 0.06 * lifts * (1.0 - self.on);
        p.size = lerp(1.0, FITS, smooth(PULLS, LANDS, t));
        p.swell.foot = [0.55 * smooth(PULLS, LANDS, t); 2];
        wings(p, 1.3 * holds, 0.3 * holds);
        let hat = self.place(c.skin.rig);
        self.reach = [1.0f32, -1.0].map(|m| {
            let to = hat.transform_point3(vec3(0.58 * m, 0.02, 0.16));
            Reach { to, along: vec3(0.25 * m, 1.0, 0.1).normalize(), out: vec3(m, 0.1, 0.5), round: 0.0, grip: holds }
        });
        if t > LANDS + 0.45 {
            (self.rests, self.reach) = (0.3, Default::default());
            self.go(At::Shell, c.pose);
        }
    }
    /// How it is in there: small, and only its feet are to be seen.
    fn inside(p: &mut Pose) {
        p.size = FITS;
        p.swell.foot = [0.55; 2];
        p.life = 0.0;
        p.curious = 0.0;
    }
    /// It sets out again, away from them if there is room for that.
    #[optimize(size)]
    fn sets_out(&mut self, c: &mut Ctx) {
        let away = match self.hand.at {
            Some(p) if p.x.abs() < 6.0 => -p.x.signum(),
            _ if self.way != 0.0 => self.way.signum(),
            _ => c.rng.sign(),
        };
        let far = (c.spot.x - self.from) / c.unit;
        let room = |s: f32| (c.free(s) - EDGE).min(ROAMS - far * s).clamp(0.0, WAY);
        let s = if room(away) > 0.5 || room(away) >= room(-away) { away } else { -away };
        (self.way, self.gone) = (s * room(s), 1e-4);
        self.walks += 1;
    }
    #[optimize(size)]
    fn shell(&mut self, c: &mut Ctx) {
        let (dt, sees) = (self.dt, self.watched(c));
        let glass = c.means == Means::Touch;
        let walking = self.gone > 0.0;
        if sees && walking && !self.froze && self.still < 0.3 {
            // Caught. No. It is a shell.
            self.froze = true;
            self.stops += 1;
            self.rocks.v += 1.1 * self.way.signum();
            c.sound(Sound::Squeak, 1.7, 0.25);
        } else if !sees {
            self.froze = false;
        }
        glide(&mut self.still, (sees && walking) as u8 as f32, 0.02, dt);
        self.rests = if walking { 0.0 } else { self.rests + dt };
        if !walking && !sees && self.rests > if glass { EVERY } else { 0.40 } {
            self.sets_out(c);
        }
        let before = self.gone;
        if walking && !sees {
            self.gone += dt / SECS * (1.0 - self.still);
        }
        let n = STEPS as f32 + 1.0;
        let place = |q: f32| part(0.5, STEPS as f32 + 0.5, q.min(1.0) * n);
        let p = &mut *c.pose;
        Self::inside(p);
        if self.gone > 0.0 {
            p.yaw = 0.30 * self.way.signum() * hold(self.gone, 1.0, 0.12, 0.12);
            strides(p, self.gone, STEPS, self.way);
            c.walk.x += self.way * (place(self.gone) - place(before));
            let k = (self.gone * n) as usize;
            if k > (before * n) as usize && before > 0.0 {
                c.cues.push(Cue::new(Sound::Step, 1.5 + 0.12 * (k % 2) as f32, 0.45));
                self.rocks.v += 0.9 * if k % 2 == 0 { 1.0 } else { -1.0 };
            }
            // The foot that was just on its way stays up there. It is not that easy.
            let foot = (k + usize::from(self.way < 0.0)) % 2;
            let f = &mut p.foot[foot];
            let tires = (self.t * 0.62).fract();
            let up = 0.22 - 0.10 * smooth(0.0, 0.85, tires) * smooth(1.0, 0.92, tires);
            f.at.y = lerp(f.at.y, up, self.still);
            f.pitch = lerp(f.pitch, 0.50 + 0.10 * osc(self.t, 13.0), self.still);
            f.at.x = lerp(f.at.x, [0.24, -0.24][foot], self.still);
            f.at.z += 0.95 * self.still;
            f.at.x += 0.022 * osc(self.t, 11.0) * self.still;
        }
        if self.gone >= 1.0 {
            (self.gone, self.rests) = (0.0, 0.0);
        }
        if self.still > 0.5 && (self.t * 0.55).fract() < dt * 0.55 {
            c.fx.pop(Bit::Sweat, vec2(0.75 * c.rng.sign(), 1.15), c.rng);
        }
        if self.hand.hit {
            self.knocks += 1;
            if self.knocks > 1 || self.both.tired() {
                return self.bares(c, true);
            }
            self.both.earn(c, 3.0);
            c.sound(Sound::Bonk, 1.5, 0.5);
            self.rocks.v += 3.0;
            return self.go(At::Peeps(false), c.pose);
        }
        // Nobody has found it. That is not the fault of the shell.
        let long = self.t > if self.both.tired() { 14.0 } else { 34.0 } && !sees;
        if long || self.knocks > 0 && self.u > 9.0 {
            self.bares(c, false);
        } else if self.idle > LONELY && self.gone == 0.0 && self.knocks == 0 {
            self.idle = 0.0;
            self.knocks = 1;
            self.go(At::Peeps(true), c.pose);
        }
    }
    #[optimize(size)]
    fn peeps(&mut self, c: &mut Ctx, alone: bool) {
        const LONG: f32 = 2.35;
        let t = self.u;
        self.gone = 0.0;
        if self.now(0.20) {
            c.sound(Sound::Stretch, 1.6, 0.3);
        }
        if self.now(0.50) {
            self.both.recite(c, if alone { "shell" } else { "small" });
        }
        if self.now(LONG + 0.06) {
            c.bubble.hush_read();
            c.sound(Sound::Bonk, 1.3, 0.55);
            c.soft.bounce(-0.8);
            self.rocks.v += 1.6;
        }
        self.open = smooth(0.12, 0.42, t) * smooth(LONG + 0.06, LONG - 0.08, t);
        let looks = self.hand.at.map_or(0.0, |p| (p.x * 0.7).clamp(-1.0, 1.0));
        let p = &mut *c.pose;
        Self::inside(p);
        let k = self.open;
        // Down there where the light comes in, both of its eyes.
        p.squash -= 0.16 * k;
        p.lean.x -= 0.16 * k;
        p.head.x += 0.10 * k;
        p.hips.z += 0.12 * k;
        mien::CURIOUS.looking(looks, 0.35).put(p);
        let side = hold(t - 1.35, 0.55, 0.06, 0.08);
        face(p, &mien::SMUG, -0.9 * looks.signum(), 0.1, side);
        p.life = 0.5 * k;
        // (Whoever knocks twice quickly means it.)
        if self.hand.hit && t > 0.30 {
            self.knocks += 1;
            return self.bares(c, true);
        }
        if t > LONG + 0.25 {
            (self.open, self.rests) = (0.0, 0.0);
            self.go(At::Shell, c.pose);
        }
    }
    fn bares(&mut self, c: &mut Ctx, found: bool) {
        self.both.earn(c, if found { 6.0 } else { 3.0 });
        c.bubble.hush();
        (self.gone, self.still) = (0.0, 0.0);
        self.go(At::Bare, c.pose);
    }
    /// Up goes the shell, and turns over once. Whoever has his wings before his eyes is not there all the same.
    #[optimize(size)]
    fn bared(&mut self, c: &mut Ctx) -> bool {
        const LANDS: f32 = 0.80;
        const PEEKS: f32 = 2.15;
        const JUMPS: f32 = 2.95;
        let t = self.u;
        glide(&mut self.open, 0.0, 0.03, self.dt);
        c.score(t - self.dt, t, &[
            (0.04, Sound::Pop, 0.9, 0.8), (0.10, Sound::Whoosh, 1.4, 0.4), (LANDS, Sound::Bonk, 1.4, 0.5), (1.45, Sound::Muffled, 1.2, 0.3), (PEEKS, Sound::Surprise, 1.25, 0.4),
            (JUMPS, Sound::Ga, 1.1, 0.9), (JUMPS + 0.36, Sound::DuangBelly, 1.2, 0.45), (JUMPS + 0.55, Sound::Chuckle, 1.2, 0.5),
        ]);
        self.on = 1.0 - smooth(0.0, 0.42, t) * 0.55 - 0.45 * part(0.42, LANDS, t).powi(2);
        if self.now(0.04) {
            c.soft.bounce(1.6);
        }
        if self.now(LANDS) {
            c.soft.bounce(-1.0);
            self.both.say(c, "face");
        }
        if self.now(JUMPS) {
            self.both.earn(c, 9.0 + (3 * self.stops).min(6) as f32);
            self.both.done(c, self.walks.clamp(1, 9));
            for m in [-1.0, 1.0] {
                c.fx.pop(Bit::Star, vec2(0.55 * m, 1.9), c.rng);
            }
        }
        let hides = smooth(0.0, 0.10, t) * smooth(JUMPS + 0.10, JUMPS - 0.06, t);
        let low = smooth(PEEKS - 0.10, PEEKS + 0.06, t);
        let look = self.hand.at.map_or(Vec2::ZERO, |p| ((p - vec2(0.0, 1.35)) * 0.9).clamp_length_max(1.0));
        let which = usize::from(look.x < 0.0);
        let p = &mut *c.pose;
        p.size = lerp(FITS, 1.0, back_out(part(0.02, 0.30, t)));
        p.swell.foot = [0.55 * part(0.3, 0.02, t); 2];
        p.squash += 0.10 * bump(part(0.0, 0.34, t));
        covers(p, hides * (1.0 - 0.5 * low));
        giggles(p, t, 0.8 * hides * smooth(LANDS + 0.2, LANDS + 0.6, t) * (1.0 - low));
        // One eye wants to know.
        let e = &mut p.face.eye[which];
        *e = e.mix(mien::STARTLED.face.eye[which], low * hides);
        p.face.look = [look.x * low, look.y * low];
        p.life = 1.0 - 0.8 * hides;
        // All right, all right.
        let v = t - JUMPS;
        let k = hold(v, 1.15, 0.07, 0.24);
        face(p, &mien::HAPPY, 0.0, 0.0, smooth(-0.04, 0.06, v));
        p.at.y += 0.26 * bump(part(0.02, 0.36, v));
        p.squash += 0.09 * bump(part(0.02, 0.36, v)) - 0.11 * bump(part(0.33, 0.54, v));
        p.head.x += 0.12 * k;
        p.wing.iter_mut().for_each(|w| w.raise += (1.3 + 0.28 * osc(v, 4.5)) * k);
        p.tail.x += 0.8 * osc(v, 4.0) * k;
        face(p, &mien::SMUG, 0.3, 0.2, smooth(1.05, 1.2, v));
        let mut wing = [0.0; 2];
        wing[which] = low;
        self.reach = blind(c, hides, wing);
        v > 1.75
    }

    /// Where the shell is.
    #[optimize(size)]
    fn place(&self, rig: &Rig) -> Affine3A {
        let hat = sits(rig, 0.0);
        let (up, down) = (smooth(0.0, 0.45, self.on), part(0.45, 1.0, self.on));
        let a = Quat::from_mat3a(&hat.matrix3);
        let head = Vec3::from(hat.translation);
        // (Over it: hinged at the back when it is lifted a little.)
        let r = egg::WIDE * BIG;
        let tip = Quat::from_rotation_x(-0.44 * self.open) * Quat::from_rotation_z(self.rocks.x * 0.16);
        let over = vec3(0.0, HEM + 0.05 * self.open, -r * 0.8) + tip * vec3(0.0, 0.0, r * 0.8);
        let high = head + Vec3::Y * 0.30;
        let spins = if self.at == At::Bare { std::f32::consts::TAU * (1.0 - self.on) } else { 0.0 };
        let at = if self.on <= 0.45 { head.lerp(high, up) } else { high.lerp(over, down) } + Vec3::Y * if self.at == At::Bare { 0.75 * bump(1.0 - self.on) } else { 0.0 };
        let size = lerp(CAP, BIG, up) * if self.bare { smooth(0.0, 0.3, self.t) } else { 1.0 };
        Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(1e-3)), a.slerp(tip, self.on.min(1.0)) * Quat::from_rotation_x(-spins), at)
    }
}

impl Act for Small {
    fn name(&self) -> &'static str {
        "hide"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn lifts(&self) -> bool {
        true
    }
    fn bare(&self) -> bool {
        self.both.bare()
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.t == 0.0 {
            (self.bare, self.from) = (c.memory.wear != 0, c.spot.x);
        }
        self.hand.step(c, self.at != At::Dons);
        self.hand.hit |= c.touches.iter().any(|t| matches!(t, Touch::Down(p) if !self.both.wants(*p)));
        if self.hand.hit {
            self.idle = 0.0;
        }
        let s = if c.free(1.0) > 1.2 { 1.0 } else { -1.0 };
        let stop = self.both.step(c, vec2(CROSS.x.min((c.free(s) - 0.25).max(1.0)) * s, CROSS.y - 0.25), 2.5);
        self.dt = self.both.dt(c);
        self.u += self.dt;
        self.t += self.dt;
        c.pose.curious = 0.0;
        self.both.stays(c, [EDGE - 0.05; 2]);
        self.rocks.step(0.0, 3.2, 0.22, self.dt);
        let mut over = false;
        match self.at {
            At::Dons => self.dons(c),
            At::Shell => self.shell(c),
            At::Peeps(alone) => self.peeps(c, alone),
            At::Bare => over = self.bared(c),
        }
        if let Some((pose, reach)) = &self.old {
            let k = smooth(0.0, 0.10, self.u);
            if k < 1.0 {
                *c.pose = pose.mix(c.pose, k);
                self.reach = mix(reach, &self.reach, k);
            } else {
                self.old = None;
            }
        }
        self.both.wear(c.pose);
        if over {
            c.bubble.hush_read();
            self.both.mark(c);
        }
        if stop || over { Flow::Done } else { Flow::Stay }
    }
    /// It is on its head again within a third of a second, wherever it was; and from there on it belongs to that (grow/body.rs).
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        let cross = self.both.packs(dt);
        (self.at, self.open) = (At::Dons, 0.0);
        self.on = (self.on - dt / 0.24).max(0.0);
        cross || self.packs < 0.34
    }
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        self.both.wants(at) || self.on > 0.9 && self.packs == 0.0 && (at - vec2(0.0, 0.62)).abs().cmplt(vec2(0.95, 0.72)).all()
    }
    fn cross(&self) -> Option<Vec2> {
        self.both.cross()
    }
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    fn room(&self) -> Room {
        Room { up: 3.1, ..Room::default() }
    }
    fn crown(&self, p: &Pose) -> f32 {
        lerp(2.15 + p.at.y, 1.45 + 0.35 * self.open, self.on)
    }
    fn casts(&self) -> bool {
        self.on < 0.5
    }
    fn pace(&self) -> f32 {
        QUICK
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        let mut place = self.place(rig);
        if self.bare {
            place *= Affine3A::from_scale(Vec3::splat((1.0 - self.packs / 0.3).max(1e-3)));
        }
        let cam = cam.worn();
        if self.on > 0.05 {
            // (Out of it: from below, as fast as the shell goes up.)
            let (own, high) = (place.inverse(), place.translation.y);
            if self.at != At::Bare {
                rig.only(&cam, Box::new(move |p| (0.03 - own.transform_point3(p).y) * BIG));
            } else if self.u < 0.42 {
                rig.only(&cam, Box::new(move |p| high + 0.03 - p.y));
            }
        }
        egg::cap(rig, &place, &cam);
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let much = smooth(0.8, 1.0, self.on);
        if much > 0.02 {
            tub::shade(c, cam, Vec3::ZERO, egg::WIDE * BIG * 0.80, 0.55 * much);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.both.front(c, cam);
    }
}
