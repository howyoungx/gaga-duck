//! What people can do while it sleeps. Whatever they do: it does not get up.
use super::super::keys::k;
use super::night::LIGHT;
use super::*;
use crate::face::Eye;
use crate::hand::give;
use crate::lines::{lines, Say};
use crate::mood::Care;
use crate::props::bed::quilt;
use crate::synth::Sound;
use glam::{EulerRot, Quat};

/// How far each poke wakes it, and in how many seconds a third of that is left.
const POKE: f32 = 0.22;
const CALMS: f32 = 20.0;
/// From here on: its bubble bursts, an eye opens, it turns its back to us.
const STIRS: [f32; 3] = [0.25, 0.50, 0.80];
/// Where the feet lift the quilt (bed axes): this high.
const FEET: [Vec3; 2] = [Vec3::new(quilt::FEET.x, 0.88, quilt::FEET.y), Vec3::new(-quilt::FEET.x, 0.88, quilt::FEET.y)];
/// How far it turns its head away.
const AWAY: f32 = 2.2;
/// How far a hand has to go to draw the quilt up from the foot to the chin: along this way on the stage, so many units.
const UP: Vec2 = Vec2::new(-0.64, 0.77);
const LONG: f32 = 1.03;
/// How far its near wing goes along with fingers, on the quilt; and so much of that they lift it up, or it would go into the
/// cloth.
const TUG: f32 = 0.17;
const LIFT: f32 = 0.6;
/// Its bed has been put down: so long after that it has one more thing to say, if what it has said on the way has been read by then; and
/// so much later it is not about that any more. So long it mumbles.
const STOPS: [f32; 2] = [1.0, 4.0];
const READ: f32 = 1.8;
const MUMBLES: f32 = 1.4;

#[derive(Clone, Copy, PartialEq, Debug)]
enum On {
    Lamp,
    /// The quilt that it has kicked off: where the hand took hold, and how far off it was then.
    Quilt(Vec2, f32),
    /// The quilt where nobody lies under it: pressed in here (bed axes).
    Cloth(Vec3),
    Foot(usize),
}

#[derive(Default)]
pub(super) struct Play {
    /// Pulled so far that it comes along, if it is on its feet. In bed all of that does, and it has said something about that.
    pub far: bool,
    hauled: bool,
    /// Those words have been heard on this way. And seconds since the bed was put down after that, as long as it still has to say
    /// something about it; then, seconds since it has. How firmly its eyes stay shut meanwhile (0 to 1).
    rides: bool,
    stops: Option<f32>,
    asks: Option<f32>,
    shut: f32,
    /// How near it is to waking up, 0 to 1.
    awake: f32,
    /// Seconds since: a smack of the lips, an eye opened (and which, for how long), it turned its back to us.
    smack: Option<f32>,
    eye: Option<(f32, usize, f32)>,
    back: Option<f32>,
    /// How far it has turned the back of its head to us.
    pub turned: f32,
    /// Fingers were on it in the last step.
    held: bool,
    /// Which spot of its near wing they have drawn at, and how far that is out of its place: to the right, up, towards us.
    spot_on: Vec3,
    tug: Spring,
    /// It was a wing that has been poked: its head has nothing to do with that.
    wing_poked: bool,
    on: Option<On>,
    /// How far each foot has drawn back, and seconds since it was poked.
    feet: [Spring; 2],
    poked: [f32; 2],
    /// How far the quilt is off, and how far its near wing has gone back under that.
    pub pull: f32,
    pub wing: f32,
    /// The hand has drawn it up more than half way: the rest it does itself.
    covers: bool,
    press: Spring,
    at: Vec3,
    /// How far the corner of the quilt is lifted; seconds the pointer has rested there.
    invite: f32,
    waits: f32,
    /// Where the scene was in the last step, seconds it has not been moved, and how it swings when it is. And where it fell asleep.
    pub spot: Vec2,
    pub rests: f32,
    pub from: Option<Vec2>,
    cradle: Spring,
}

impl Play {
    /// Fingers have hold of something of the bed.
    pub fn grips(&self) -> bool {
        self.on.is_some()
    }
    pub fn lively(&self) -> bool {
        self.eye.is_some() || self.stops.is_some() || self.asks.is_some() || self.smack.is_some() || self.on.is_some() || self.back.is_some_and(|t| t < 1.2 || t > 5.5) || (0.01..0.99).contains(&self.invite)
            || (0.001..0.999).contains(&self.wing) || self.poked.iter().any(|t| (0.001..3.5).contains(t)) || self.tug.x.length() > 0.002 || self.tug.v.length() > 0.02 || self.press.x.length() > 0.004 || self.press.v.length() > 0.02 || self.rests < 1.0 || self.covers
    }
}

/// A place on the bed, as it is seen from its middle: duck units, to the right and up.
fn seen(p: Vec3) -> Vec2 {
    let q = stage::seen_at(p);
    Vec2::new(q.x, -q.y)
}

impl Sleep {
    fn hit(&self, at: Vec2) -> Option<On> {
        let at = at + Vec2::new(-self.stage.off.x, self.stage.off.y);
        let near = |p: Vec3, r: f32| seen(p).distance(at) < r;
        if near(bed::bulb() + Vec3::Y * 0.06, 0.30) { return Some(On::Lamp) }
        if self.play.pull > 0.15 {
            let on = self.kit.borrow().as_ref().and_then(|k| k.quilt_at(at, self.play.pull));
            return on.map(|_| On::Quilt(at, self.play.pull));
        }
        if let Some(i) = [0, 1].into_iter().find(|i| near(FEET[*i], 0.20)) { return Some(On::Foot(i)) }
        self.kit.borrow().as_ref().and_then(|k| k.quilt_at(at, 0.0)).map(On::Cloth)
    }
    /// Is this press for the act? Fingers on the duck go to the duck, wherever it is; also through the quilt.
    pub(super) fn asked(&self, at: Vec2, on: Option<Region>) -> bool {
        if self.beat != Beat::Asleep { return on.is_none() && self.there() && self.over(at) }
        match self.hit(at) {
            Some(On::Lamp) => true,
            _ if self.wood(at) => false,
            Some(On::Cloth(_)) => on.is_none(),
            Some(On::Foot(_)) => on.is_none(),
            Some(_) => true,
            None => false,
        }
    }
    /// Is it the wood of the bed that is seen there? By that the bed can be carried, like by its rug.
    pub(super) fn wood(&self, at: Vec2) -> bool {
        let at = at + Vec2::new(-self.stage.off.x, self.stage.off.y);
        self.kit.borrow().as_ref().is_some_and(|k| k.wood_at(at, self.play.pull))
    }
    /// Is the bed there, or its rug?
    fn over(&self, at: Vec2) -> bool {
        let q = at + Vec2::new(-self.stage.off.x, self.stage.off.y);
        let (half, mid) = (bed::bits::rug_half(), bed::bits::rug_mid());
        let rug = (q - Vec2::new(mid.x, -mid.z * bed::tilt().sin())) / Vec2::new(half.x, half.y * bed::tilt().sin());
        rug.length_squared() < 1.0 || (-1.4..1.5).contains(&q.x) && (0.0..1.6).contains(&q.y) && q.y < 1.6 - 0.5 * (q.x + 0.4).max(0.0)
    }

    /// Taps in the evening and in the morning: get on with it.
    pub(super) fn taps(&mut self, c: &mut Ctx) {
        self.play.far = c.hand.far();
        if self.beat == Beat::Asleep { return }
        if c.poke.is_none() && !c.touches.iter().any(|t| matches!(t, Touch::Up(_))) { return }
        self.quick = true;
        match self.beat {
            Beat::Cap | Beat::Yawn | Beat::Go | Beat::Climb => self.enter(Beat::Hop, 0.14),
            Beat::Reach => self.enter(Beat::Tuck, 0.14),
            Beat::Nestle | Beat::Words => self.enter(Beat::Doze, 0.14),
            Beat::Stir | Beat::Stretch | Beat::Throw | Beat::Rise => self.enter(Beat::Down, 0.12),
            _ => {}
        }
    }

    pub(super) fn played(&mut self, c: &mut Ctx) {
        self.play.awake *= (-c.dt / CALMS).exp();
        for t in c.touches {
            match *t {
                Touch::Down(at) => self.press(c, at),
                Touch::Move(at) => self.draws(c, at),
                Touch::Up(_) => self.lets_go(c),
                _ => {}
            }
        }
        // It feels fingers at once, but it does not mind.
        let hold = c.hand.hold.map(|h| h.region);
        if hold.is_some() && !self.play.held {
            self.play.wing_poked = matches!(hold, Some(Region::WingL | Region::WingR));
            self.poked(c);
            if let Some(i) = [Region::FootL, Region::FootR].iter().position(|r| hold == Some(*r)) { self.play.poked[i] = 0.001 }
        }
        self.play.held = hold.is_some();
        self.hauled(c);
        self.answers(c);
        self.stops(c);
        self.tugs(c);
        self.feet(c);
        self.covers(c);
        self.invites(c);
        self.cradles(c);
    }

    fn press(&mut self, c: &mut Ctx, at: Vec2) {
        let on = self.hit(at);
        self.play.on = on;
        match on {
            Some(On::Lamp) => {
                self.night.off = !self.night.off;
                c.sound(Sound::Switch, if self.night.off { 0.9 } else { 1.05 }, 0.5);
                if !c.world.hush { c.tell(if self.night.off { Say::LampOff } else { Say::LampOn }) }
            }
            Some(On::Quilt(..)) => c.sound(Sound::Rustle, 1.1, 0.3),
            Some(On::Cloth(p)) => {
                (self.play.at, self.play.press.x) = (p, Vec3::new(0.0, -0.06, 0.0));
                c.sound(Sound::Rustle, 1.2, 0.2);
            }
            Some(On::Foot(i)) => {
                self.play.poked[i] = 0.001;
                self.poked(c);
            }
            None => {}
        }
    }
    fn draws(&mut self, c: &mut Ctx, at: Vec2) {
        let at = at + Vec2::new(-self.stage.off.x, self.stage.off.y);
        if let Some(On::Quilt(from, pull)) = self.play.on {
            // The hem goes with the hand.
            let was = self.play.pull;
            self.play.pull = (pull - (at - from).dot(UP) / LONG).clamp(0.0, 1.0);
            if (was * 7.0).floor() != (self.play.pull * 7.0).floor() { c.sound(Sound::Rustle, 1.0 + 0.3 * (1.0 - self.play.pull), 0.22) }
        }
    }
    fn lets_go(&mut self, _c: &mut Ctx) {
        if let Some(On::Quilt(..)) = self.play.on { self.play.covers = self.play.pull < 0.5 }
        self.play.on = None;
    }

    /// Somebody has poked it.
    fn poked(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        // It has just turned its back to them: only a grunt.
        let shut = p.back.is_some_and(|t| t < 6.0);
        let pitch = c.rng.range(0.92, 1.08);
        c.sound(Sound::Hum, pitch, 0.22);
        if shut { return }
        let was = p.awake;
        p.awake = (p.awake + POKE * if self.night.t < LIGHT { 1.6 } else { 0.7 }).min(1.0);
        let over = |k: usize| was < STIRS[k] && p.awake >= STIRS[k];
        let (first, eye, back) = (over(0), p.awake >= STIRS[1], over(2));
        if back {
            (p.back, p.eye) = (Some(0.0), None);
            self.puff.v.y += 1.0;
            c.sound(Sound::Rustle, 0.9, 0.35);
            if !c.world.hush { c.tell(Say::NotNow) }
        } else if eye && p.eye.is_none() {
            // The one that is nearer to the pointer.
            let right = c.hand.pointer.is_some_and(|q| q.x > c.spot.x - 0.1 * c.unit);
            p.eye = Some((0.0, !right as usize, c.rng.range(1.2, 2.0)));
        }
        if first {
            p.smack = Some(0.0);
            self.burst(c);
        }
    }
    /// They draw all of its bed along by its cheek, or by a post. Very well: but nobody has said anything about getting up.
    fn hauled(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        let tows = c.hand.tows.is_some_and(|way| way > c.unit);
        if (p.held && p.far || tows) && !p.hauled {
            p.hauled = true;
            c.sound(Sound::Hum, 0.82, 0.3);
            if !c.world.hush { c.tell(Say::Hauled) }
        }
        p.hauled &= p.held || tows;
        // (If it peeps, that is over now.)
        if let Some((t, _, long)) = p.eye.as_mut().filter(|_| p.hauled) {
            *long = long.min(*t);
            *t += 2.0 * c.dt;
        }
    }
    /// The bed stands again. It does not wake up for that, but it would like to know where this is.
    fn stops(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        let mumbled = c.bubble.words().map(|w| lines(Say::Hauled).iter().any(|l| l.0 == w));
        p.rides |= p.hauled && mumbled == Some(true);
        if !p.hauled && std::mem::take(&mut p.rides) { p.stops = Some(0.0) }
        // (Whoever takes hold of it again is not there yet; and it does not talk into anything else.)
        p.stops = p.stops.map(|t| t + c.dt).filter(|t| !p.held && *t < STOPS[1] && mumbled != Some(false));
        let free = c.settings.talk && !c.world.hush && !c.world.typing;
        if p.stops.is_some_and(|t| t > STOPS[0]) && p.rests > 0.5 && c.bubble.stood().is_none_or(|t| t > READ) {
            p.stops = None;
            if free {
                p.asks = Some(0.0);
                c.sound(Sound::Whisper, 0.90, 0.25);
                c.tell(Say::Arrived);
            }
        }
        let q = &mut *c.pose;
        if let Some(t) = &mut p.asks {
            *t += c.dt;
            q.beak = q.beak.max(0.30 * smooth(0.1, 0.2, *t) * smooth(MUMBLES, MUMBLES - 0.3, *t) * (*t * 17.0).sin().max(0.0));
        }
        // Neither does it peep: all of this is said with its eyes shut.
        glide(&mut p.shut, if p.hauled || p.stops.is_some() || p.asks.is_some() { 1.0 } else { 0.0 }, 0.05, c.dt);
        q.face.eye.iter_mut().for_each(|e| e.upper = e.upper.min(lerp(e.upper, Eye::ASLEEP.upper, p.shut)));
        p.asks = p.asks.filter(|t| *t < 3.0);
    }
    /// What it does about it.
    fn answers(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        let q = &mut *c.pose;
        for t in [&mut p.smack, &mut p.back].into_iter().flatten() { *t += c.dt }
        if let Some(t) = p.smack {
            q.beak = q.beak.max(k!(t; 0.10 0, 0.20 0.30, 0.32 0, 0.44 0.24, 0.56 0));
            if !p.wing_poked { q.head.y -= 0.15 * k!(t; 0 0, 0.30 1, 3.0 1, 4.2 0) }
            if t > 4.2 { p.smack = None }
        }
        if let Some((t, i, long)) = &mut p.eye {
            *t += c.dt;
            let k = smooth(0.0, 0.18, *t) * smooth(*long + 0.18 + 0.9, *long + 0.18, *t);
            let e = &mut q.face.eye[*i];
            e.upper = e.upper.max(Eye::ASLEEP.upper + (0.22 - Eye::ASLEEP.upper) * k);
            let to = c.hand.pointer.map_or(Vec2::ZERO, |h| ((h - c.spot) / c.unit - Vec2::new(-0.2, -0.9)) * 0.6);
            q.face.look = [to.x.clamp(-0.8, 0.8) * k, -to.y.clamp(-0.6, 0.6) * k];
            if *t > *long + 1.1 { p.eye = None }
        }
        // The back of its head, for a while.
        let goal = if p.back.is_some_and(|t| t < 9.0) { 1.0 } else { 0.0 };
        if p.back.is_some_and(|t| t > 9.0) { p.back = None }
        glide(&mut p.turned, goal, 0.16, c.dt);
        turned(q, p.turned);
        self.now.turned = p.turned;
    }

    /// Its near wing lies on the quilt.
    pub(super) fn on_quilt(&self) -> bool {
        self.now.under <= 0.0 && self.play.pull <= 0.02
    }
    /// There it goes with the fingers by itself; let go, it springs back.
    fn tugs(&mut self, c: &mut Ctx) {
        let lies = self.on_quilt();
        // The rest of it is held by the pillow and the quilt: what is nothing against its reach draws nothing after it.
        if lies { for q in c.soft.pinches.iter_mut().filter(|q| q.region == Region::WingR) { q.reach = f32::INFINITY } }
        let p = &mut self.play;
        let hold = c.hand.hold.filter(|h| lies && h.region == Region::WingR);
        let (goal, tone) = match hold {
            Some(h) => {
                p.spot_on = h.at;
                let d = give(c.hand.drawn(c.spot, c.unit), TUG);
                (d.extend(LIFT * d.length()), Tone { hz: 9.0, damp: 0.75 })
            }
            None => (Vec3::ZERO, Tone { hz: 3.2, damp: 0.26 }),
        };
        p.tug.step(goal, tone, c.dt);
        let (d, near, (sin, cos)) = (p.tug.x, p.tug.x.z.abs(), self.stage.tilt.sin_cos());
        if d.length() > 0.001 { self.now.tug = Some((p.spot_on, bed::place().inverse().transform_vector3(Vec3::new(d.x, d.y * cos + near * sin, near * cos - d.y * sin)))) }
    }

    fn feet(&mut self, c: &mut Ctx) {
        for i in 0..2 {
            let p = &mut self.play;
            if p.poked[i] > 0.0 { p.poked[i] += c.dt }
            let away = p.poked[i] > 0.0 && p.poked[i] < 2.0;
            // Drawn back at once; then it creeps out again.
            let tone = if away { Tone { hz: 3.0, damp: 0.5 } } else { Tone { hz: 0.45, damp: 0.9 } };
            p.feet[i].step(Vec3::Y * if away { 1.0 } else { 0.0 }, tone, c.dt);
            if p.poked[i] > 5.0 { p.poked[i] = 0.0 }
            self.now.feet[i] = 0.05 + self.now.feet[i] - 0.15 * p.feet[i].x.y;
        }
        // Pressed in where nobody lies.
        let p = &mut self.play;
        let goal = if matches!(p.on, Some(On::Cloth(_))) { Vec3::new(0.0, -0.12, 0.0) } else { Vec3::ZERO };
        p.press.step(goal, Tone { hz: 2.4, damp: 0.3 }, c.dt);
        self.now.dents.push((p.at, p.press.x, 0.34));
    }

    /// Kicked off, the quilt is drawn up again: by a hand, the last piece by itself.
    fn covers(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        if p.covers {
            p.pull = (p.pull - c.dt / 0.7).max(0.0);
            if p.pull <= 0.0 { p.covers = false }
        }
        if p.pull > 0.0 {
            if p.pull < 0.02 && p.on.is_none() { p.pull = 0.0 }
            self.now.pull = p.pull;
        }
        if self.night.bare && p.pull <= 0.0 {
            // Somebody has tucked it in.
            self.night.bare = false;
            self.puff.v.y += 1.2;
            c.sound(Sound::Chuckle, 0.95, 0.35);
            c.mood.care(Care::Rub, c.now);
            c.fx.hearts(3, Vec2::new(-0.2, 1.75), c.rng);
            if !c.world.hush { c.tell(Say::TuckedIn) }
        }
        if p.pull > 0.5 { self.night.bare = true }
    }

    /// The pointer rests beside the bed: it lifts the corner of the quilt for it.
    fn invites(&mut self, c: &mut Ctx) {
        let edge = seen(Vec3::new(-0.98, 0.52, 0.30));
        let near = c.hand.pointer.is_some_and(|q| {
            let q = (q - c.spot) / c.unit;
            Vec2::new(q.x, -q.y).distance(edge) < 0.34
        });
        let p = &mut self.play;
        let still = near && c.hand.hold.is_none() && p.on.is_none() && p.pull <= 0.0;
        p.waits = if still { p.waits + c.dt } else { 0.0 };
        let was = p.invite;
        p.invite = (p.invite + if p.waits > 3.0 { c.dt } else { -c.dt } / 0.4).clamp(0.0, 1.0);
        if was <= 0.0 && p.invite > 0.0 {
            c.sound(Sound::Rustle, 1.3, 0.25);
            if !c.world.hush { c.tell(Say::ComeIn) }
        }
        let k = smooth(0.0, 1.0, p.invite);
        if k > 0.0 {
            self.now.dents.push((Vec3::new(-0.92, bed::TOP + 0.02, 0.22), Vec3::new(0.30, 0.40, 0.06) * k, 0.36));
            c.pose.face.smile += 0.2 * k;
        }
    }

    /// Carried about in its bed it sleeps all the better: like in a cradle.
    fn cradles(&mut self, c: &mut Ctx) {
        let p = &mut self.play;
        let v = if p.spot == Vec2::ZERO { Vec2::ZERO } else { ((c.spot - p.spot) / c.unit / c.dt.max(0.004)).clamp_length_max(6.0) };
        p.cradle.step(Vec3::new(-0.05 * v.x, 0.03 * v.y, 0.0), Tone { hz: 1.3, damp: 0.18 }, c.dt);
        let s = p.cradle.x;
        c.pose.head.z += 0.9 * s.x;
        c.pose.hips.x += 0.3 * s.x;
        c.pose.face.smile += (2.0 * s.length()).min(0.25);
        self.puff.v.y += 0.4 * v.length() * c.dt;
    }
}

/// How far its head is turned to the far side, so that we see the back of it: about its own axis, so it stays in its
/// hollow, but it has to be lifted a little for that.
fn turned(p: &mut Pose, k: f32) {
    if k < 0.002 { return }
    let q = Quat::from_euler(EulerRot::YXZ, p.head.y, -p.head.x, p.head.z) * Quat::from_rotation_y(AWAY * k);
    let (y, x, z) = q.to_euler(EulerRot::YXZ);
    p.head = Vec3::new(-x, y, z);
    p.crane += Vec3::new(0.0, 0.0, 0.05) * (4.0 * k * (1.0 - k));
}
