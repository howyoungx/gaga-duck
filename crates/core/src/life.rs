//! What a living thing does without meaning to: breathe, blink, look around, shift its weight.
use crate::face::{Eye, Face, Style};
use crate::look;
use crate::pose::Pose;
use crate::util::{glide, lerp, smooth, Rng};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{LN_2, TAU};

#[derive(Clone, Debug)]
pub struct Life {
    /// Seconds it has been running. (With half as many digits a sixtieth of a second more would make no difference after a
    /// few days, and the duck would stand still.)
    t: f64,
    /// Breath: where in it we are (0 to 1), how long it is, how deep; until the next sigh. Blink: since it began; until the next.
    air: f32,
    long: f32,
    deep: f32,
    sigh: f32,
    blink: f32,
    wait: f32,
    /// Where it looks by itself, and for how much longer; the head comes after the eyes.
    gaze: Vec2,
    goal: Vec2,
    hold: f32,
    head: Vec2,
    speed: Vec2,
    interest: f32,
    /// Where the pointer was when it last moved, and how long ago that is.
    seen: Vec2,
    dull: f32,
    /// How long it has been staring at the pointer; for how much longer it looks elsewhere.
    stare: f32,
    away: f32,
    /// Weight on one foot (-1 to 1), and for how long.
    lean: f32,
    side: f32,
    stand: f32,
    stance: Stance,
    /// It has nothing to do, and nobody wants anything of it: the pet says so.
    pub idle: bool,
    /// The face it showed last, and whether that is still on its way to the one it should show.
    face: Option<Face>,
    turning: bool,
}

/// Nobody who just stands about faces you like the photograph in a passport. It is turned aside by 12 to 18 degrees,
/// and after a while it shuffles round to the other side. When somebody wants something of it, its body turns to them at
/// once; its feet stay where they stand until they are lifted the next time.
#[derive(Clone, Copy, Debug)]
struct Stance {
    /// Radians, + to the right of the picture: from there to there, and how much of the way is done, in so many seconds.
    from: f32,
    to: f32,
    way: f32,
    secs: f32,
    /// The way it stands when it is left alone, for how much longer, and how long it faces us before that.
    side: f32,
    keep: f32,
    front: f32,
    /// Which way each foot points, which way it did when this turn began, and how high it is lifted (0 to 1).
    feet: [f32; 2],
    were: [f32; 2],
    high: [f32; 2],
}
impl Stance {
    fn now(&self) -> f32 {
        lerp(self.from, self.to, smooth(0.0, 1.0, self.way))
    }
    fn step(&mut self, idle: bool, dt: f32, rng: &mut Rng) {
        self.front = if idle { (self.front - dt).max(0.0) } else { 0.9 };
        self.keep -= dt;
        if self.keep < 0.0 {
            (self.side, self.keep) = (-self.side.signum() * rng.range(0.21, 0.31), logn(rng, 28.0, 0.35).clamp(14.0, 60.0));
        }
        let to = if self.front > 0.0 { 0.0 } else { self.side };
        if to != self.to {
            *self = Stance { from: self.now(), to, way: 0.0, secs: if to == 0.0 { 0.30 } else { 0.85 }, were: self.feet, ..*self };
        }
        self.way = (self.way + dt / self.secs).min(1.0);
    }
    /// Turns the duck: one foot goes first, then the other one, and its weight rests on the one that stands.
    fn wear(&mut self, p: &mut Pose, k: f32, dt: f32) {
        let turn = self.now() * k;
        p.yaw += turn;
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            let foot = &mut p.foot[i];
            let mut up = 0.0;
            if self.to != 0.0 {
                let a = if (self.to > self.from) == (i == 0) { 0.02 } else { 0.50 };
                self.feet[i] = lerp(self.were[i], self.to, smooth(a + 0.05, a + 0.42, self.way));
                up = ((self.to - self.were[i]).abs() / 0.3).min(1.0) * smooth(a, a + 0.20, self.way) * smooth(a + 0.46, a + 0.26, self.way);
            } else {
                // The act has its feet now: in the air they turn at once, on the ground nobody sees them do it.
                glide(&mut self.feet[i], 0.0, if foot.at.y > 0.005 { 0.03 } else { 0.6 }, dt);
            }
            glide(&mut self.high[i], up, 0.012, dt);
            if up == 0.0 && self.high[i] < 0.002 {
                self.high[i] = 0.0;
            }
            let (off, up) = (self.feet[i] - turn, self.high[i]);
            let ankle = look::ANKLE * Vec3::new(m, 1.0, 1.0);
            let at = Quat::from_rotation_y(off) * (ankle + foot.at) - ankle;
            foot.at = Vec3::new(at.x, foot.at.y + 0.055 * up, at.z);
            foot.yaw += off * m;
            foot.pitch += 0.20 * up;
            p.hips.x -= 0.022 * m * up;
            p.lean.z += 0.035 * m * up;
            p.head.z -= 0.025 * m * up;
        }
    }
}
impl Default for Life {
    fn default() -> Self {
        let o = Vec2::ZERO;
        Life {
            t: 0.0,
            air: 0.0,
            long: 3.5,
            deep: 1.0,
            sigh: 200.0,
            blink: 9.0,
            wait: 2.0,
            gaze: o,
            goal: o,
            hold: 1.0,
            head: o,
            speed: o,
            interest: 0.0,
            seen: o,
            dull: 0.0,
            stare: 0.0,
            away: 0.0,
            lean: 0.0,
            side: 0.3,
            stand: 9.0,
            stance: Stance { from: 0.0, to: 0.0, way: 1.0, secs: 1.0, side: -0.26, keep: 24.0, front: 0.9, feet: [0.0; 2], were: [0.0; 2], high: [0.0; 2] },
            idle: false,
            face: None,
            turning: false,
        }
    }
}
/// Times between things that living beings do: many short, few long. `m` is the middle one.
fn logn(rng: &mut Rng, m: f32, spread: f32) -> f32 {
    m * (spread * (-2.0 * (1.0 - rng.unit()).ln()).sqrt() * (TAU * rng.unit()).cos()).exp()
}
/// How far the lids are shut: 75 ms down, 45 ms shut, 140 ms up, quickly at first.
fn shut(t: f32) -> f32 {
    if t < 0.12 {
        smooth(0.0, 0.075, t)
    } else {
        ((0.26 - t) / 0.14).max(0.0).powf(2.2)
    }
}

impl Life {
    /// `pointer`: from the duck's feet, in duck units, y down. `reach`: nearer than this, it is worth a look. `rate`: breaths a minute.
    pub fn add(&mut self, p: &mut Pose, dt: f32, rng: &mut Rng, pointer: Option<Vec2>, reach: f32, rate: f32) {
        self.t += dt as f64;
        let (k, t) = (p.life, self.t);
        let sway = |often: f64| (t * often * std::f64::consts::TAU).sin() as f32;
        // In 42 %, out 48 %, a rest of 10 %. No two breaths are alike, and every few minutes there is a sigh.
        self.air += dt / self.long;
        self.sigh -= dt;
        if self.air >= 1.0 {
            self.air -= 1.0;
            let sigh = self.sigh < 0.0;
            (self.long, self.deep) =
                (60.0 / rate * rng.range(0.90, 1.10) * if sigh { 1.4 } else { 1.0 }, if sigh { 1.9 } else { rng.range(0.88, 1.12) });
            if sigh {
                self.sigh = rng.range(240.0, 420.0);
            }
        }
        let b = self.air;
        let air = self.deep * if b < 0.42 { smooth(0.0, 0.42, b) } else { (1.0 - (b - 0.42) / 0.48).max(0.0).powf(1.6) };
        p.breath += air * k;
        p.hips.y += air * 0.012 * k;
        p.head.x += (air - 0.4) * 0.030 * k;
        // Now on this foot, now on that; two slow waves that never meet keep it from standing like a doll.
        self.stand -= dt;
        if self.stand < 0.0 {
            (self.side, self.stand) = (-self.side.signum() * rng.range(0.3, 1.0), logn(rng, 12.0, 0.4));
        }
        glide(&mut self.lean, self.side, 0.25, dt);
        let s = 0.5 * sway(0.07) + 0.5 * sway(0.13);
        p.hips.x += (self.lean * 0.020 + s * 0.008) * k;
        p.lean.z -= (self.lean * 0.022 + s * 0.014) * k;
        p.head.z += (self.lean * 0.024 + s * 0.018) * k;
        p.tail.x += (sway(0.21) * 0.06 + self.lean * 0.10) * k;
        for (i, w) in p.wing.iter_mut().enumerate() {
            w.raise += (air * 0.05 + (t * 0.7 + i as f64).sin() as f32 * 0.012) * k;
        }
        self.stance.step(self.idle, dt, rng);
        self.stance.wear(p, k, dt);
        // Eyes and head follow the pointer when it is near; else they wander: mostly to us, now and then elsewhere.
        // (`curious` above 1: it cannot take its eyes off it.)
        let c = p.curious.min(1.0);
        if p.curious > 1.0 {
            (self.dull, self.stare, self.away) = (0.0, 0.0, 0.0);
        }
        let (mut near, mut to) = (0.0, Vec2::ZERO);
        self.dull += dt;
        if let Some(q) = pointer {
            let d = Vec2::new(q.x, -q.y - look::EYE[1]);
            if q.distance(self.seen) > 0.05 {
                (self.seen, self.dull) = (q, 0.0);
            }
            // One that lies still is no longer news.
            near = smooth(reach * 1.15, reach * 0.9, d.length()) * smooth(7.0, 4.0, self.dull);
            to = d / (d.length() + 1.4);
        }
        self.hold -= dt;
        let was = self.goal;
        if self.hold < 0.0 {
            if self.goal != Vec2::ZERO && rng.chance(0.75) {
                (self.goal, self.hold) = (Vec2::ZERO, logn(rng, 5.5, 0.5));
            } else {
                // Many small looks, few wide ones; more to the sides than up and down.
                let far = (-6.9 * ((1.0 - rng.unit()) * 15.0 / 15.7).ln()).clamp(3.0, 22.7) / 22.7;
                let a = rng.range(-0.5, 0.5) * rng.unit() * TAU * 0.5 + if rng.chance(0.5) { 0.0 } else { TAU * 0.5 };
                (self.goal, self.hold) = (Vec2::new(a.cos(), a.sin() * 0.7) * far, logn(rng, 1.3, 0.45));
            }
        }
        // Nobody likes to be stared at: after two seconds at most it looks at us for a moment, or to the other side.
        if self.away > 0.0 {
            self.away -= dt;
        } else if near * c > 0.5 {
            self.stare += dt;
            if self.stare > 1.9 {
                (self.stare, self.away) = (rng.range(0.0, 0.7), rng.range(0.6, 1.2));
                self.goal = if rng.chance(0.5) { Vec2::ZERO } else { Vec2::new(-to.x.signum() * rng.range(0.3, 0.8), rng.range(-0.35, 0.35)) };
                self.hold = self.away + 0.3;
            }
        } else {
            self.stare = (self.stare - dt).max(0.0);
        }
        let (want, half) = if self.away > 0.0 { (0.0, 0.03) } else { (near * c, 0.12) };
        glide(&mut self.interest, want, half, dt);
        // A look that goes far takes a blink along; now and then there are two in a row.
        (self.wait, self.blink) = (self.wait - dt, self.blink + dt);
        if (self.goal - was).length() > 0.45 && rng.chance(0.8) {
            self.wait = 0.02;
        }
        if self.wait < 0.0 {
            (self.blink, self.wait) = (0.0, if rng.chance(0.10) { rng.range(0.35, 0.55) } else { logn(rng, 4.0, 0.55).clamp(0.8, 12.0) });
        }
        // Both lids meet, where the eye looks out: one that only comes down looks cross half way. Slits do not blink.
        let lid = shut(self.blink) * k;
        for e in &mut p.face.eye {
            if e.style == Style::Plain && e.open() > 0.35 {
                *e = e.mix(e.shut(), lid);
            }
        }
        // Eyes jump; the head sets off softly, without overshooting, and is there in a quarter of a second.
        let goal = self.goal * (1.0 - self.interest) + to * self.interest;
        glide(&mut self.gaze.x, goal.x, 0.02, dt);
        glide(&mut self.gaze.y, goal.y, 0.02, dt);
        let y = 2.0 * LN_2 / 0.085;
        let (a, e) = (self.head - goal, (-y * dt).exp());
        let b = self.speed + a * y;
        (self.head, self.speed) = (goal + (a + b * dt) * e, (self.speed - b * y * dt) * e);
        // Turned aside, it still looks at us, or at the pointer: the eyes come back all of the way, the head a little.
        // Only who hangs his head looks at the floor before him.
        let aside = self.stance.now() * k;
        let us = smooth(-0.65, -0.15, p.face.look[1]);
        p.face.look[0] += self.gaze.x * c - aside * 2.1 * us * (1.0 - self.interest);
        p.face.look[1] += self.gaze.y * c;
        let m = (0.55 + 0.45 * self.interest) * c;
        p.head.y += self.head.x * 0.55 * m - aside * lerp(0.15, 1.0, self.interest);
        p.head.x += self.head.y * 0.32 * m;
    }
    /// The last touch, when act, mood and hand have all had their say: nothing in a face jumps. Lids need a moment for
    /// their way, and an eye that is to turn into a sign, or back, shuts first: it is never swapped before our eyes.
    pub fn settle(&mut self, f: &mut Face, dt: f32) {
        let goal = *f;
        let was = self.face.get_or_insert(goal);
        self.turning = false;
        for (e, to) in was.eye.iter_mut().zip(goal.eye) {
            let lids = |e: &mut Eye, to: Eye, speed: f32| {
                e.upper += (to.upper - e.upper).clamp(-speed * dt, speed * dt);
                e.lower += (to.lower - e.lower).clamp(-speed * dt, speed * dt);
            };
            if e.style == to.style {
                lids(e, to, if e.style == Style::Plain { 26.0 } else { 15.0 });
                glide(&mut e.size, to.size, 0.025, dt);
                // Spirals turn by it, and on and on.
                if e.style == Style::Plain { glide(&mut e.tilt, to.tilt, 0.025, dt) } else { e.tilt = to.tilt }
            } else {
                let line = e.line();
                lids(e, line, 24.0);
                glide(&mut e.tilt, line.tilt, 0.02, dt);
                if (e.upper - line.upper).abs() + (e.lower - line.lower).abs() < 0.05 {
                    *e = Eye { size: e.size, ..to.line() };
                }
            }
            self.turning |= e.style != to.style || (e.upper - to.upper).abs() + (e.lower - to.lower).abs() > 0.05;
        }
        let half = 0.025;
        glide(&mut was.smile, goal.smile, half, dt);
        glide(&mut was.wry, goal.wry, half, dt);
        glide(&mut was.brow, goal.brow, half, dt);
        glide(&mut was.worry, goal.worry, half, dt);
        glide(&mut was.pupil, goal.pupil, half, dt);
        glide(&mut was.tongue, goal.tongue, half, dt);
        glide(&mut was.heavy, goal.heavy, half, dt);
        glide(&mut was.purse, goal.purse, half, dt);
        glide(&mut was.blush, goal.blush, 2.0 * half, dt);
        glide(&mut was.tears, goal.tears, 2.0 * half, dt);
        // Eyes themselves do jump.
        (was.look, was.cross) = (goal.look, goal.cross);
        *f = *was;
    }
    /// It follows a pointer that moves nearby with its eyes.
    pub fn follows(&self) -> bool {
        self.interest > 0.3 && self.dull < 0.5
    }
    /// A blink is under way, or another face, or it turns round while it stands there: worth more pictures a second.
    pub fn quick(&self) -> bool {
        self.blink < 0.26 || self.turning || self.stance.way < 1.0 || self.idle && self.speed.length() > 0.2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::{Pet, Pointer};
    use crate::util::Now;
    use crate::{acts, mien};

    /// Three in the afternoon: at midnight it would be off to bed.
    fn day() -> Now {
        Now { hour: 15, ..Now::default() }
    }

    /// Left alone it does not stand to attention: it is turned aside by 12 to 18 degrees, now to this side and now to that.
    /// As soon as somebody wants something it faces us. It never jumps.
    #[test]
    fn left_alone_it_stands_at_ease() {
        let (mut l, mut rng) = (Life { idle: true, ..Life::default() }, Rng::new(5));
        let (mut was, mut sides) = (0.0, [0.0; 2]);
        let mut moment = |l: &mut Life| {
            let mut p = Pose::default();
            l.add(&mut p, 1.0 / 60.0, &mut rng, None, 1.0, 16.0);
            assert!((p.yaw - was).abs() < 0.03, "{was} {}", p.yaw);
            was = p.yaw;
            p.yaw
        };
        for n in 0..60 * 240 {
            let yaw = moment(&mut l);
            if n > 120 && l.stance.way >= 1.0 {
                assert!((12.0..18.0).contains(&yaw.abs().to_degrees()), "{}", yaw.to_degrees());
                sides[(yaw > 0.0) as usize] += 1.0 / 60.0;
            }
        }
        assert!(sides.iter().all(|s| *s > 40.0), "{sides:?}");
        l.idle = false;
        let yaw = (0..24).map(|_| moment(&mut l)).last();
        assert_eq!(yaw, Some(0.0));
    }

    /// While it stands on a foot, that one does not slide over the desktop: not when it shuffles round, not when it turns
    /// to somebody, and not when it sets off from there.
    #[test]
    fn the_foot_it_stands_on_stays_where_it_is() {
        let mut p = Pet::new(7, day());
        p.settings.talk = false;
        for (name, with, secs) in [("idle", "", 5.0), ("gesture", "nod", 1.0), ("idle", "", 4.0), ("walk", "2.4,0", 2.0), ("idle", "", 4.0), ("walk", "-2.4,0", 2.0)] {
            p.play(acts::by_name(name, with).unwrap(), 0.3);
            let mut was = None::<[Vec2; 2]>;
            for i in 0..(secs * 60.0) as usize {
                p.tick(1.0 / 60.0, day());
                p.frame();
                let feet = p.feet();
                let slip = was.map_or(0.0, |w| feet[0].distance(w[0]).min(feet[1].distance(w[1])));
                assert!(slip < 0.3, "{name} {with}, picture {i}: {slip} pixels, turned by {}", p.pose().yaw);
                was = Some(feet);
            }
            // To its goal, and round to us again.
            while p.doing() == "walk" {
                p.tick(1.0 / 60.0, day());
            }
        }
    }

    /// Mood and life have their say again every moment. When an act begins, none of that counts twice.
    #[test]
    fn an_act_begins_where_the_last_one_was() {
        let mut p = Pet::new(7, day());
        p.mood.set(20.0);
        p.play(acts::by_name("idle", "").unwrap(), 0.0);
        (0..60 * 6).for_each(|_| p.tick(1.0 / 60.0, day()));
        for next in ["preen", "yawn"] {
            let was = *p.pose();
            p.play(acts::by_name("gesture", next).unwrap(), 0.3);
            p.tick(1.0 / 60.0, day());
            let is = p.pose();
            let far = [is.yaw - was.yaw, is.head.x - was.head.x, is.head.y - was.head.y, is.squash - was.squash, is.lean.x - was.lean.x];
            assert!(far.iter().all(|d| d.abs() < 0.035), "{next}: {far:?}");
            assert!((is.face.blush - was.face.blush).abs() < 0.05 && (is.face.smile - was.face.smile).abs() < 0.1);
            (0..60 * 3).for_each(|_| p.tick(1.0 / 60.0, day()));
        }
    }

    /// Pinched while it stands at ease, it turns to whoever does that, and not first still further away.
    #[test]
    fn pinched_it_turns_to_us() {
        for at in [glam::Vec3::new(0.1, 0.45, 0.55), glam::Vec3::new(0.52, 1.08, 0.33)] {
            let mut p = Pet::new(7, day());
            p.play(acts::by_name("idle", "").unwrap(), 0.0);
            (0..60 * 4).for_each(|_| p.tick(1.0 / 60.0, day()));
            let mut was = p.pose().yaw.abs();
            assert!(was > 0.2, "{was} {}", p.doing());
            p.frame();
            let q = p.where_is(at);
            assert!(p.pointer(Pointer::Down(q)));
            for _ in 0..24 {
                p.tick(1.0 / 60.0, day());
                let is = p.pose().yaw.abs();
                assert!(is < was + 0.004, "{is} after {was}");
                was = is;
            }
            assert!(was < 0.01 && p.doing() == "held", "{was} {}", p.doing());
        }
    }

    /// An act may ask for hearts from one moment to the next: the eyes shut first, and it is all over in a sixth of a second.
    #[test]
    fn eyes_shut_before_they_turn_into_something_else() {
        for (a, b) in [(mien::CALM, mien::LOVE), (mien::DIZZY, mien::LAUGH), (mien::STARTLED, mien::TICKLED), (mien::LOVE, mien::DIZZY)] {
            for fps in [60.0, 30.0, 5.0] {
                let (mut l, mut f) = (Life::default(), a.face);
                l.settle(&mut f, 1.0 / fps);
                let mut was = f;
                for n in 0..12 {
                    f = b.face;
                    l.settle(&mut f, 1.0 / fps);
                    let e = (was.eye[0], f.eye[0]);
                    let line = e.1.line();
                    assert!(e.0.style == e.1.style || (e.1.upper - line.upper).abs() < 0.01 && (e.1.lower - line.lower).abs() < 0.01, "{:?} at once", e.1);
                    assert!((n as f32) < fps * 0.17 + 1.0 || (f.eye[0].open() - b.face.eye[0].open()).abs() < 0.01, "slow: {:?}", f.eye[0]);
                    was = f;
                }
                assert!(!l.turning, "{:?}", f);
            }
        }
    }

    /// Whatever belongs to a face gets there: nothing of it is forgotten on the way.
    #[test]
    fn a_face_arrives_as_it_was_meant() {
        for (name, m) in mien::ALL {
            let (mut l, mut f) = (Life::default(), mien::CALM.face);
            l.settle(&mut f, 1.0 / 60.0);
            for _ in 0..120 {
                f = m.face;
                l.settle(&mut f, 1.0 / 60.0);
            }
            assert_eq!(format!("{f:.2?}"), format!("{:.2?}", m.face), "{name}");
        }
    }

    /// Many people never shut their computer down. Its tail tells whether time still goes on for it.
    #[test]
    fn after_a_hundred_days_it_sways_as_on_the_first() {
        let steps = |days: f64| {
            let (mut l, mut rng) = (Life { t: days * 86400.0, ..Life::default() }, Rng::new(14));
            let mut tail = || {
                let mut p = Pose::default();
                l.add(&mut p, 1.0 / 60.0, &mut rng, None, 3.0, 17.0);
                p.tail.x
            };
            let mut last = tail();
            // As often as it stood still from one picture to the next, and the widest jump.
            (0..60 * 20).fold((0, 0.0f32), |(still, jump), _| {
                let now = tail();
                let d = (now - std::mem::replace(&mut last, now)).abs();
                (still + (d < 1e-7) as i32, jump.max(d))
            })
        };
        let ((first, wide), (late, jump)) = (steps(0.0), steps(100.0));
        assert!(late <= first + 5 && jump < wide * 1.2, "still {first} -> {late} times, jumps of {wide} -> {jump}");
    }

    /// The pointer goes round before it: how long it looks at it without a break, and how long it looks away.
    #[test]
    fn it_watches_the_pointer_but_never_stares() {
        let (mut l, mut rng) = (Life::default(), Rng::new(11));
        let (mut watched, mut longest, mut shortest, mut away, mut looks) = (0.0f32, 0.0f32, f32::MAX, 0.0f32, 0);
        for i in 0..60 * 60 {
            let t = i as f32 / 60.0;
            let q = Vec2::new(2.0 + 0.3 * (t * 2.0).sin(), -1.3 + 0.3 * (t * 2.0).cos());
            l.add(&mut Pose::default(), 1.0 / 60.0, &mut rng, Some(q), 3.0, 17.0);
            if l.interest > 0.5 {
                if away > 0.0 && looks > 0 {
                    shortest = shortest.min(away);
                }
                (watched, away) = (watched + 1.0 / 60.0, 0.0);
                longest = longest.max(watched);
            } else {
                looks += (watched > 0.0) as i32;
                (watched, away) = (0.0, away + 1.0 / 60.0);
            }
        }
        assert!((1.0..=2.0).contains(&longest), "stared for {longest} s");
        assert!(shortest > 0.5, "looked away for {shortest} s only");
        assert!(looks > 15, "looked {looks} times in a minute");
    }

    #[test]
    fn a_pointer_far_away_or_lying_still_is_no_news() {
        let (mut l, mut rng) = (Life::default(), Rng::new(12));
        let mut look = |q: Vec2, secs: i32| {
            for _ in 0..secs * 60 {
                l.add(&mut Pose::default(), 1.0 / 60.0, &mut rng, Some(q), 3.0, 17.0);
            }
            l.interest
        };
        assert!(look(Vec2::new(5.0, -1.3), 3) < 0.05);
        assert!(look(Vec2::new(2.0, -1.3), 1) > 0.8);
        assert!(look(Vec2::new(2.0, -1.3), 12) < 0.05);
    }

    #[test]
    fn who_is_devoted_does_stare() {
        let (mut l, mut rng) = (Life::default(), Rng::new(13));
        for i in 0..60 * 12 {
            l.add(&mut Pose { curious: 1.5, ..Pose::default() }, 1.0 / 60.0, &mut rng, Some(Vec2::new(2.0, -1.3)), 3.0, 17.0);
            assert!(i < 60 || l.interest > 0.95);
        }
    }
}
