//! What stood on a strip comes true, at once: that is the whole joke of this office. Something falls from the sky, a foot goes on holiday, a
//! plate turns round. What it asks for gets lazier and lazier, and what it has got it keeps. And what it does when nobody stamps anything:
//! that comes true as well.
use super::*;
use crate::acts::weather::Sky;
use crate::props::toys;

/// What becomes of a strip once it is stamped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Does {
    /// Sweet corn falls from the sky. Or two of them, and one goes off.
    Corn,
    Two,
    /// One foot goes on holiday, and the other one.
    Left,
    Right,
    /// It lies back, with a leaf on its face; or it nods off on its table.
    Lies,
    Naps,
    Rain,
    Cloud,
    /// It is the chief now.
    Chief,
    /// So is its tuft: it stands up; or (true) it tells the duck what to do.
    Tuft(bool),
    /// Whoever stares into the air gets something for that.
    Bonus,
    /// It shows its back until it is stamped; it stands on its head.
    Later,
    Upside,
    /// It need not wash (0), or not lift anything (1), for a few days: balk.rs remembers that.
    Leave(usize),
    /// Nothing that anybody could see. It is put away with all the more care.
    Keeps,
    /// A whole cart of sweet corn.
    Cart,
}

impl Does {
    /// It may be over after so many seconds, for those who press on; and else after so many.
    #[optimize(size)]
    fn secs(self) -> (f32, f32) {
        match self {
            Does::Corn => (1.35, 2.75),
            Does::Two => (1.7, 3.0),
            Does::Left => (0.95, 1.75),
            Does::Right => (0.95, 1.95),
            Does::Lies => (1.7, 5.05),
            Does::Naps => (1.5, 3.35),
            Does::Rain => (1.8, 3.4),
            Does::Cloud => (1.5, 2.7),
            Does::Chief => (1.2, 2.4),
            Does::Tuft(manages) => (1.0, if manages { 2.7 } else { 2.15 }),
            Does::Bonus => (1.8, 2.9),
            Does::Later => (1.4, 2.5),
            Does::Upside | Does::Keeps | Does::Leave(_) => (0.8, 1.75),
            Does::Cart => (1.5, 3.1),
        }
    }
    /// From when to when something of it is on its way (`Work::flies`).
    #[optimize(size)]
    pub(super) fn flights(self) -> &'static [(f32, f32)] {
        match self {
            Does::Corn => &[(0.50, 1.12)],
            Does::Two => &[(0.50, 1.12), (1.30, 2.62)],
            Does::Left | Does::Right => &[(0.50, 0.95)],
            Does::Lies => &[(0.50, 1.28), (3.40, 3.60), (4.50, 4.82)],
            Does::Rain => &[(0.95, 1.25), (2.85, 3.12)],
            Does::Chief => &[(0.50, 0.84)],
            Does::Bonus => &[(1.36, 2.02)],
            Does::Cart => &[(0.50, 2.70)],
            _ => &[],
        }
    }
}

/// How a strip stands there while it waits.
#[optimize(size)]
pub(super) fn stands(does: Does) -> Thing {
    match does {
        Does::Later => Thing::new(HOLD, turned(PI, -LEANS, 0.0)),
        Does::Upside => Thing::new(HOLD, turned(0.0, LEANS, PI)),
        _ => held(),
    }
}
/// A cart of corn: when each comes down, how far to the right of its middle, and to which side it hops off.
const DROPS: [(f32, f32, f32); 5] = [(0.50, 0.05, -1.0), (0.78, -0.16, 1.0), (1.02, 0.20, -1.0), (1.22, -0.04, 1.0), (1.40, 0.12, 1.0)];
/// Nobody stamps anything: then it does. So many seconds after it has begun each strip gets its stamp; so long that is to be seen on it; and so
/// long after the last one it falls asleep, and finds the stamp with its forehead.
const TOCKS: [f32; 3] = [1.04, 2.28, 3.30];
const SEEN: f32 = 0.30;
const SLEEPS: f32 = 2.63;
const BANG: f32 = 4.95;
/// It has gone under its wing: the left one (1), or the right one (-1).
#[optimize(size)]
fn tucked(m: f32) -> Thing {
    Thing::new(vec3(0.70 * m, 0.70, 0.22), turned(-1.7 * m, 0.0, -0.4 * m)).sized(0.28)
}

impl Work {
    /// Where its corn is while nobody has it: on the table; and when a foot comes up there, on the ground. That is where it stays.
    #[optimize(size)]
    pub(super) fn corn_rests(&mut self) {
        if !self.set.corn.there() {
            return;
        }
        if self.feet[1] && self.foot[1] > 0.35 || self.fell > 0.0 {
            self.fell = (self.fell + self.dt / 0.42).min(1.0);
        }
        let k = self.fell;
        let up = Thing::new(vec3(-0.66, TOP + 0.20, 0.84), turned(0.25, 0.0, -0.08));
        let low = Thing::new(vec3(-1.16, 0.15, 1.02), turned(0.2, 0.1, 1.42));
        self.set.corn = Thing { at: up.at.lerp(low.at, k) + Vec3::Y * 0.30 * bump(k), turn: up.turn.slerp(low.turn, k), size: 1.0 };
        self.set.corn.at.y -= 0.42 * smooth(0.0, 1.0, k) * (1.0 - k);
    }

    #[optimize(size)]
    pub(super) fn truths(&mut self, c: &mut Ctx, does: Does) {
        let t = self.u;
        let (soon, long) = does.secs();
        // First people see the print on it. Then it goes under its wing.
        let missed = self.snatched.is_some();
        let stays = if does == Does::Later { 1.35 } else if missed { 0.12 } else { 0.46 };
        let mut from = if missed { aloft() } else { stands(does) };
        if does == Does::Later {
            let round = smooth(0.42, 0.68, t);
            from.turn = turned(PI * (1.0 - round), lerp(-LEANS, LEANS, round), 0.0);
        }
        let k = smooth(stays, stays + 0.24, t);
        // (One that it has pulled away goes under the wing that holds it.)
        let (m, one) = if missed { (-1.0, 1) } else { (1.0, 0) };
        self.set.strip = from.mix(&tucked(m), k);
        self.set.strip.at += vec3(0.05 * m, 0.10, 0.14) * bump(k);
        if k >= 1.0 {
            self.set.strip.size = 0.0;
        }
        self.reach = grips(&self.set.strip, if missed { [0.0, 1.0] } else { self.holds() });
        self.reach[one].grip = lerp(self.reach[one].grip, 1.0, smooth(0.0, 0.15, k)) * (1.0 - smooth(0.7, 1.0, k));
        self.reach[1 - one].grip *= 1.0 - smooth(0.0, 0.3, k);
        self.sounds(c, stays + 0.02, Sound::Whoosh, 1.5, 0.3);
        let lazy = (0.5 * (self.foot[0] + self.foot[1])).min(1.0);
        self.woken += self.dt;
        let woken = self.woken;
        {
            // It reads what it says there, and nods: approved.
            let p = &mut *c.pose;
            self.at_table(p);
            face(p, &mien::CALM, 0.0, 0.0, 1.0);
            face(p, &mien::SMUG, 0.0, 0.05, 0.35 + 0.4 * lazy);
            let reads = hold(t, stays + 0.10, 0.03, 0.14);
            face(p, &mien::SMUG, 0.0, -0.80, reads);
            p.head.x -= 0.06 * reads + 0.09 * bump(part(0.16, 0.42, t));
            p.wing[0].raise += 0.45 * hold(t - stays - 0.10, 0.34, 0.08, 0.16);
            if woken < 1.2 {
                // Yes, yes, of course. It has been awake all the time.
                face(p, &mien::STARTLED, 0.0, 0.0, hold(woken, 0.22, 0.02, 0.08));
                p.head.x += 0.26 * osc(woken, 4.6) * hold(woken - 0.18, 0.80, 0.06, 0.2);
            }
        }
        match does {
            Does::Corn | Does::Two => self.corn(c, does == Does::Two),
            Does::Left => self.foot_off(c, 0),
            Does::Right => self.foot_off(c, 1),
            Does::Lies => self.lies_back(c),
            Does::Naps => self.nods_off(c),
            Does::Rain => self.rain(c),
            Does::Cloud => self.cloud(c),
            Does::Chief => self.chief(c),
            Does::Tuft(nods) => self.tuft(c, nods),
            Does::Bonus => self.bonus(c),
            Does::Cart => self.cart(c),
            Does::Later | Does::Upside | Does::Keeps | Does::Leave(_) => self.keeps(c, stays, does),
        }
        if t > long || self.hurry && t > soon {
            self.lies = false;
            self.n += 1;
            // Its feet do not wait to be asked.
            if self.n >= 2 && self.set.table.there() && !self.both.tired() {
                self.feet = [true, self.n >= 3];
            }
            self.turn(c);
        }
    }

    /// From the sky onto its head, from there onto the table; and then it has a bite. `two`: the next one is too much for itself.
    #[optimize(size)]
    fn corn(&mut self, c: &mut Ctx, two: bool) {
        let t = self.u;
        let head = 2.02;
        let (falls, on) = (part(0.50, 0.72, t), part(0.72, 1.10, t));
        let rests = Thing::new(vec3(-0.66, TOP + 0.20, 0.84), turned(0.25, 0.0, -0.08));
        (self.fell, self.set.corn) = (0.0, Thing::NONE);
        if self.now(0.50) {
            self.bites = 0;
        }
        if t >= 0.50 {
            let mut at = vec3(0.10, lerp(2.55, head, falls * falls), 0.12);
            let spin = 5.0 * (t - 0.5);
            at = at.lerp(rests.at, on) + Vec3::Y * 0.42 * bump(on);
            self.set.corn = Thing { at, turn: turned(0.25 * on, 0.0, -0.08 - (1.0 - on) * spin.sin()), size: smooth(0.50, 0.56, t) };
        }
        if self.sounds(c, 0.72, Sound::Bonk, 1.1, 0.6) {
            c.soft.kick(Node::Head, vec3(0.0, -1.8, 0.0));
            c.fx.pop(Bit::Star, vec2(0.30, 1.98), c.rng);
        }
        if self.sounds(c, 1.10, Sound::Tick, 0.8, 0.5) {
            self.shakes.v -= 0.5;
        }
        // Up to its beak with it, a bite, and back.
        let eats = !two;
        let up = if eats { smooth(1.32, 1.54, t) * (1.0 - smooth(2.22, 2.44, t)) } else { 0.0 };
        let bites = [1.66, 1.98];
        if t > 1.10 {
            let beak = Rig::place(c.pose, vec3(-0.10, 0.98, 1.18));
            let nibbles = bites.iter().map(|b| bump(part(b - 0.10, b + 0.08, t))).sum::<f32>();
            self.set.corn = rests.mix(&Thing::new(beak + vec3(-0.12, 0.02, 0.02 - 0.05 * nibbles), turned(0.2, 0.0, 1.15)), up);
            let holds = Reach { to: self.set.corn.at + vec3(-0.12, -0.10, 0.02), along: vec3(0.6, 0.6, 0.5), out: vec3(-1.0, 0.0, 0.3), round: 0.0, grip: 1.0 };
            self.reach[1] = Reach { grip: if eats { smooth(1.18, 1.34, t) * (1.0 - smooth(2.42, 2.58, t)) } else { 0.0 }, ..holds };
        }
        for at in bites {
            if eats && self.now(at) {
                self.bites = (self.bites + 1).min(3);
                c.sound(Sound::Crunch, 1.0, 0.5);
                for _ in 0..4 {
                    let by = vec2(c.rng.range(-0.16, 0.06), c.rng.range(-0.04, 0.06));
                    c.fx.pop(Bit::Crumb(0xFFD257), vec2(-0.10, 0.98) + by, c.rng);
                }
            }
        }
        let p = &mut *c.pose;
        let hit = t - 0.72;
        face(p, &mien::SURPRISED, 0.0, 1.0, hold(hit + 0.10, 0.30, 0.04, 0.10));
        p.squash -= 0.10 * hold(hit, 0.16, 0.05, 0.10);
        face(p, &mien::CRAVING, -0.9, -0.55, hold(t - 0.98, if eats { 0.62 } else { 0.40 }, 0.08, 0.08));
        p.head += vec3(-0.06, -0.34, 0.0) * hold(t - 0.98, 0.60, 0.12, 0.12);
        if eats {
            p.beak = p.beak.max(0.7 * hold(t - 1.50, 0.62, 0.08, 0.05));
            mien::chewing((t - 2.02).max(0.0)).on(p, smooth(2.02, 2.10, t));
            p.head.x += 0.04 * osc(t, 3.0) * smooth(2.02, 2.10, t);
            return;
        }
        // The second one. It looks up in time to see it.
        let bang = t - 1.52;
        face(p, &mien::STARTLED, 0.0, 1.0, hold(t - 1.38, 0.90, 0.05, 0.12));
        p.head.x += 0.10 * hold(t - 1.38, 0.90, 0.1, 0.1);
        p.squash -= 0.10 * hold(bang, 0.16, 0.05, 0.10);
        let sits = Rig::place(p, vec3(-0.05, 1.98, 0.10));
        let beak = Rig::place(p, vec3(0.0, 1.00, 1.05));
        if bang < 0.0 && t > 1.30 {
            let k = part(1.30, 1.52, t);
            self.rains.push((vec3(-0.05, lerp(2.55, sits.y, k * k), 0.10), 4.0 * k, smooth(0.0, 0.4, k)));
        }
        if bang >= 0.0 && t < 2.62 {
            // It wears that for a moment. Then it tosses its head.
            let (grows, hops) = (back_out(part(0.0, 0.14, bang)), part(2.24, 2.60, t));
            let at = sits.lerp(beak, hops) + Vec3::Y * 0.42 * bump(hops) + Vec3::Z * 0.45 * bump(hops);
            self.pops = Some((at, 1.15 * grows * (1.0 - 0.6 * smooth(0.85, 1.0, hops))));
        }
        let tosses = hold(t - 2.16, 0.50, 0.10, 0.08);
        p.head.x += 0.30 * hold(t - 2.24, 0.34, 0.08, 0.08) - 0.16 * hold(t - 2.12, 0.14, 0.06, 0.06);
        face(p, &mien::HAPPY, 0.0, 0.8, tosses);
        p.beak = p.beak.max(0.95 * tosses);
        mien::BLISS.on(p, smooth(2.64, 2.72, t));
        p.cheek = p.cheek.map(|k| k.max(0.9 * smooth(2.60, 2.66, t)));
        if self.sounds(c, 1.52, Sound::Pop, 0.9, 0.9) {
            c.sound(Sound::Kernel, 1.0, 0.5);
            c.soft.kick(Node::Head, vec3(0.0, -2.0, 0.0));
            for x in [-0.30, 0.0, 0.30] {
                c.fx.pop(Bit::Puff, vec2(x, 2.05), c.rng);
                c.fx.pop(Bit::Crumb(0xFFF3D2), vec2(x, 2.10), c.rng);
            }
        }
        self.sounds(c, 2.62, Sound::Gulp, 1.1, 0.5);
    }

    /// Up with it, onto the table. That one is on holiday now, and it wiggles its toes at people.
    #[optimize(size)]
    fn foot_off(&mut self, c: &mut Ctx, i: usize) {
        let t = self.u;
        let m = [1.0f32, -1.0][i];
        if self.now(0.50) {
            self.feet[i] = true;
            c.sound(Sound::Whoosh, 1.3, 0.35);
        }
        if self.sounds(c, 0.68, Sound::Thud, 1.2, 0.5) {
            self.shakes.v -= 0.9;
            self.blow = 0.0;
            c.soft.bounce(-0.7);
            for x in [-0.12, 0.12] {
                c.fx.pop(Bit::Puff, vec2(0.68 * m + x, 0.42), c.rng);
            }
        }
        let p = &mut *c.pose;
        p.foot[i].pitch += 0.17 * osc(t, 3.6) * hold(t - 0.82, 0.70, 0.08, 0.2);
        p.foot[i].yaw += 0.10 * osc(t, 1.8) * hold(t - 0.82, 0.70, 0.08, 0.2);
        // It looks at it: well earned. And at people: is anything?
        face(p, &mien::HAPPY, 0.8 * m, -0.7, hold(t - 0.62, 0.56, 0.08, 0.10));
        p.head += vec3(-0.06, 0.28 * m, 0.06 * m) * hold(t - 0.62, 0.60, 0.12, 0.14);
        face(p, &mien::SMUG, 0.0, 0.05, smooth(1.22, 1.34, t));
        p.roll += 0.04 * m * hold(t - 0.50, 0.70, 0.08, 0.2);
        if i == 1 && self.set.corn.there() && self.now(1.12) {
            c.sound(Sound::Tick, 0.7, 0.5);
            c.fx.pop(Bit::Puff, vec2(-1.15, 0.06), c.rng);
        }
    }

    /// Back it leans. A leaf comes sailing down and lies on its face; for three seconds nobody is at home. Then one eye looks out from
    /// under it.
    #[optimize(size)]
    fn lies_back(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.lies = (0.50..4.62).contains(&t);
        let sails = part(0.50, 1.22, t);
        let peeps = smooth(3.42, 3.58, t);
        let goes = part(4.52, 4.80, t);
        let on = smooth(1.10, 1.26, t) * (1.0 - smooth(0.0, 0.35, goes));
        let breath = osc(t - 1.3, 0.42);
        if t > 0.50 && goes < 1.0 {
            let sways = (1.0 - sails) * (sails * 9.0).sin();
            let at = vec3(0.34 * sways, lerp(2.60, 1.24, sails), 1.12) + vec3(-1.05, 0.35, 0.10) * goes;
            self.set.leaf = Thing::new(at, turned(0.0, -0.9 * (1.0 - sails), 0.5 * sways + 2.0 * goes)).sized(smooth(0.50, 0.60, t) * (1.0 - smooth(0.4, 1.0, goes)));
            self.set.worn = on;
            // (Up on one side: there an eye is.)
            self.lift = (vec3(-0.18, 0.40, 0.08) * peeps + Vec3::Z * 0.035 * breath * on * (1.0 - peeps), vec2(-0.40 * peeps, lerp(-0.62, 0.20, peeps)));
        }
        if peeps > 0.0 {
            self.reach[1] = Reach { to: vec3(-0.60, 1.10 + 0.26 * peeps, 0.86), along: vec3(0.3, 0.9, 0.3), out: vec3(-0.6, 0.1, 0.7), round: 0.0, grip: peeps * (1.0 - goes) };
        }
        let p = &mut *c.pose;
        let sleeps = smooth(0.95, 1.20, t) * (1.0 - smooth(4.50, 4.62, t));
        mien::BLISS.on(p, smooth(0.52, 0.66, t) * (1.0 - smooth(4.50, 4.62, t)));
        mien::ASLEEP.on(p, sleeps);
        p.breath = 0.5 + 0.5 * breath * sleeps;
        p.foot[0].pitch += 0.05 * breath * sleeps;
        p.foot[1].pitch -= 0.05 * breath * sleeps;
        // One eye, and that looks at them.
        let one = peeps * (1.0 - smooth(4.50, 4.62, t));
        face(p, &mien::KEEN, 0.0, -0.25, one);
        p.face.eye[1] = p.face.eye[1].mix(mien::ASLEEP.face.eye[1], one);
        p.squash += 0.06 * hold(t - 4.60, 0.30, 0.06, 0.16);
        for at in [1.55, 2.35, 3.05] {
            if self.now(at) {
                c.fx.pop(Bit::Zed, ZEDS + Vec2::Y * 0.12, c.rng);
            }
        }
        self.sounds(c, 0.56, Sound::DuangBelly, 0.8, 0.35);
        self.sounds(c, 1.70, Sound::Snore, 1.1, 0.4);
        if self.now(3.56) {
            self.both.say(c, "rest");
        }
    }

    /// Its cheek on the table, and gone.
    #[optimize(size)]
    fn nods_off(&mut self, c: &mut Ctx) {
        let t = self.u;
        if self.now(0.30) {
            self.feet = [false; 2];
        }
        let wakes = t - 2.72;
        let on = smooth(0.52, 0.92, t) * (1.0 - smooth(0.0, 0.08, wakes));
        let breath = osc(t - 0.9, 0.45);
        let wings = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.36 * m, TOP + 0.13, 0.98), along: vec3(-0.8 * m, -0.1, 0.5), out: vec3(0.0, 1.0, 0.2), round: 0.0, grip: on });
        self.reach = mix(&self.reach, &wings, on);
        let p = &mut *c.pose;
        p.squash *= lerp(1.0, 0.79 + 0.015 * breath, on);
        p.head += vec3(-0.30, 0.0, 0.06) * on;
        mien::SLEEPY.on(p, hold(t - 0.42, 0.50, 0.10, 0.10));
        mien::ASLEEP.on(p, on);
        // It has only shut its eyes to think.
        face(p, &mien::STARTLED, 0.0, 0.0, hold(wakes, 0.26, 0.03, 0.10));
        face(p, &mien::KEEN, 0.0, 0.05, smooth(0.24, 0.34, wakes));
        p.squash += 0.07 * hold(wakes, 0.26, 0.04, 0.16);
        for at in [1.10, 1.70, 2.30] {
            if self.now(at) {
                c.fx.pop(Bit::Zed, ZEDS - Vec2::Y * 0.16, c.rng);
            }
        }
        self.sounds(c, 0.84, Sound::SquishIn, 0.9, 0.35);
        self.sounds(c, 1.30, Sound::Snore, 1.2, 0.35);
        self.sounds(c, 2.74, Sound::Ga, 1.2, 0.35);
    }

    /// It rains. That settles it: nobody works in the rain. (It has a leaf for that, too.)
    #[optimize(size)]
    fn rain(&mut self, c: &mut Ctx) {
        let t = self.u;
        let on = hold(t - 0.45, 2.55, 0.30, 0.30);
        if on > 0.0 {
            c.sky.want(Sky { cloud: on, over: vec2(0.02, 2.95), rain: 0.0, pool: 0.0, pool_x: 0.0 });
        }
        // It rains on the leaf, and what has fallen on that runs off its brim: nothing of it goes over its face.
        let (t0, dt) = (t - self.dt, 0.075);
        if (0.70..2.05).contains(&t) && (t / dt) as i32 != (t0 / dt) as i32 {
            c.fx.drop(vec2(c.rng.range(-0.30, 0.34), 2.68), 2.13, c.rng);
        }
        if (1.36..2.90).contains(&t) && (t / dt * 0.7) as i32 != (t0 / dt * 0.7) as i32 {
            let side = if (t / dt * 0.7) as i32 % 2 == 0 { 0.76 } else { -0.72 };
            c.fx.drop(vec2(side, 1.98), 0.03, c.rng);
        }
        let up = smooth(1.00, 1.22, t) * (1.0 - smooth(2.85, 3.10, t));
        let from = Thing::new(vec3(0.85, 0.75, -0.25), turned(0.6, -0.4, -1.2)).sized(0.2);
        self.set.leaf = from.mix(&Thing::new(vec3(0.02, 2.00 + 0.02 * osc(t, 1.2), -0.02), turned(0.0, -0.92, 0.08)).sized(1.32), up);
        if up <= 0.0 {
            self.set.leaf.size = 0.0;
        }
        self.reach[0] = Reach { to: vec3(0.72, 1.08, 0.44), along: vec3(0.4, 0.8, 0.2), out: vec3(0.4, 0.0, 1.0), round: 0.0, grip: up };
        let p = &mut *c.pose;
        face(p, &mien::SURPRISED, 0.1, 1.0, hold(t - 0.66, 0.42, 0.08, 0.08));
        p.head.x += 0.12 * hold(t - 0.66, 0.50, 0.1, 0.1);
        face(p, &mien::HAPPY, 0.0, 0.1, up);
        p.head.z += 0.07 * osc(t, 0.9) * up;
        p.tail.x += 0.5 * osc(t, 3.0) * up;
        for (i, at) in [1.30, 1.50, 1.68, 1.98, 2.26, 2.60].into_iter().enumerate() {
            self.sounds(c, at, Sound::Plop, 1.2 + 0.12 * (i % 3) as f32, 0.22);
        }
    }

    /// The clouds are its now. This one may go over there.
    #[optimize(size)]
    fn cloud(&mut self, c: &mut Ctx) {
        let t = self.u;
        let on = hold(t - 0.45, 2.10, 0.25, 0.30);
        let points = smooth(1.05, 1.25, t) * (1.0 - smooth(2.15, 2.4, t));
        if on > 0.0 {
            c.sky.want(Sky { cloud: 0.44 * on, over: vec2(lerp(-0.62, 0.62, smooth(1.20, 1.90, t)), 2.42), rain: 0.0, pool: 0.0, pool_x: 0.0 });
        }
        let p = &mut *c.pose;
        let follows = lerp(-0.7, 0.8, smooth(1.20, 1.90, t));
        face(p, &mien::SMUG, follows, 1.0, hold(t - 0.60, 1.75, 0.10, 0.12));
        p.head += vec3(0.14, 0.25 * follows, 0.0) * hold(t - 0.60, 1.75, 0.15, 0.15);
        p.wing[0].raise += 1.55 * points;
        self.sounds(c, 1.10, Sound::Whoosh, 1.1, 0.25);
        self.sounds(c, 2.10, Sound::Ding, 1.2, 0.25);
    }

    /// Clack: and there it sits, a little larger than before.
    #[optimize(size)]
    fn chief(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.set.chief = back_out(part(0.50, 0.82, t));
        self.chief = t > 0.82;
        let grows = smooth(0.66, 0.96, t);
        let ends = 1.0 - 0.6 * smooth(1.95, 2.3, t);
        let p = &mut *c.pose;
        face(p, &mien::CURIOUS, 0.0, -1.0, hold(t - 0.44, 0.40, 0.08, 0.08));
        face(p, &mien::SMUG.strong(1.1), 0.0, 0.0, grows);
        p.breath = grows * ends;
        p.squash += 0.09 * grows * ends;
        p.size *= 1.0 + 0.04 * grows * ends;
        p.head.x += 0.20 * grows * ends;
        p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.30 * grows * ends, w.swing - 0.5 * grows * ends));
        p.tail.x += 0.6 * osc(t, 3.0) * grows;
        self.sounds(c, 0.52, Sound::Switch, 1.0, 0.5);
        if self.sounds(c, 0.86, Sound::Proud, 0.9, 0.6) {
            for x in [-0.95, 0.95] {
                c.fx.pop(Bit::Star, vec2(x, 1.30), c.rng);
            }
        }
    }

    /// One step up: there it stands, twice as tall as before. Or it runs things now: what it does whoever is under it has to do, too.
    #[optimize(size)]
    fn tuft(&mut self, c: &mut Ctx, manages: bool) {
        let t = self.u;
        // Each thing that it is told it does a moment later.
        let (points, grows) = (|t: f32| hold(t - 0.86, 0.46, 0.10, 0.10), |t: f32| hold(t - 1.44, 0.44, 0.09, 0.10));
        let up = if manages { 0.8 * grows(t) } else { back_out(part(0.50, 0.68, t)) * (1.0 - smooth(1.80, 2.05, t)) };
        c.soft.lies(Node::Tuft, Vec3::Y * 0.28 * up, c.dt);
        let p = &mut *c.pose;
        face(p, &mien::SURPRISED, 0.0, 1.0, hold(t - 0.52, 0.42, 0.05, 0.10));
        if manages {
            // That way. Straight. Understood?
            let (looks, sits) = (points(t - 0.14), grows(t - 0.14));
            p.tuft += vec2(points(t), 0.9 * bump(part(1.96, 2.18, t)));
            face(p, &mien::KEEN, 0.95 * looks, 0.1, smooth(0.94, 1.04, t));
            p.head.y += 0.42 * looks;
            p.squash += 0.09 * sits;
            p.head.x += 0.14 * sits - 0.26 * bump(part(2.10, 2.36, t));
            face(p, &mien::SMUG, 0.0, 0.7, smooth(2.32, 2.42, t));
        } else {
            // It can hardly see it from down there.
            face(p, &mien::SMUG, 0.0, 0.9, smooth(0.94, 1.06, t));
            p.head.x += 0.10 * up;
            p.squash += 0.05 * up;
        }
        if self.sounds(c, 0.54, Sound::Ding, 1.25, 0.4) {
            c.fx.pop(Bit::Star, vec2(0.34, 2.02), c.rng);
            c.fx.pop(Bit::Star, vec2(-0.16, 2.06), c.rng);
        }
    }

    /// It stares into the air for a good second. That pays.
    #[optimize(size)]
    fn bonus(&mut self, c: &mut Ctx) {
        let t = self.u;
        let falls = part(1.36, 1.60, t);
        let hops = part(1.60, 2.02, t);
        {
            let p = &mut *c.pose;
            mien::SPEECHLESS.on(p, smooth(0.50, 0.62, t) * (1.0 - smooth(1.58, 1.62, t)));
            face(p, &mien::SURPRISED, 0.0, 1.0, hold(t - 1.60, 0.22, 0.03, 0.08));
            p.squash -= 0.06 * hold(t - 1.60, 0.14, 0.02, 0.1);
            p.beak = p.beak.max(0.9 * hold(t - 1.76, 0.30, 0.08, 0.04));
            p.head.x += 0.16 * hold(t - 1.70, 0.34, 0.08, 0.08);
            face(p, &mien::HAPPY, 0.0, 0.1, smooth(2.06, 2.16, t));
            p.tail.x += 0.6 * osc(t, 3.5) * smooth(2.06, 2.16, t);
        }
        let head = Rig::place(c.pose, vec3(-0.04, 1.96, 0.12));
        let beak = Rig::place(c.pose, vec3(0.0, 1.00, 1.05));
        self.grain = (t > 1.36 && t < 2.02).then(|| {
            let at = if hops > 0.0 { head.lerp(beak, hops) + vec3(0.0, 0.40, 0.40) * bump(hops) } else { vec3(head.x, lerp(2.50, head.y, falls * falls), head.z) };
            Thing::new(at, turned(0.0, 0.0, 7.0 * (t - 1.36))).sized(smooth(1.36, 1.42, t) * (1.0 - 0.5 * smooth(0.85, 1.0, hops)))
        });
        if self.sounds(c, 1.60, Sound::Tick, 1.1, 0.5) {
            c.soft.kick(Node::Head, vec3(0.0, -1.0, 0.0));
        }
        if self.sounds(c, 2.02, Sound::Gulp, 1.3, 0.45) {
            c.sound(Sound::Ding, 1.4, 0.25);
        }
    }

    /// Under its wing with it, and a pat. Those that get it off for a day get two, and a wink.
    #[optimize(size)]
    fn keeps(&mut self, c: &mut Ctx, stays: f32, does: Does) {
        let t = self.u - stays;
        let pats = [0.34, 0.60, 0.86];
        let n = if matches!(does, Does::Leave(_)) { 3 } else { 2 };
        let k: f32 = pats[..n].iter().map(|at| bump(part(*at, at + 0.22, t))).sum();
        let p = &mut *c.pose;
        // Nobody has seen where?
        face(p, &mien::KEEN, 0.8, -0.45, hold(t - 0.12, 0.62, 0.10, 0.10));
        p.head += vec3(-0.06, 0.30, 0.0) * hold(t - 0.12, 0.62, 0.12, 0.14);
        p.wing[0].raise += 0.30 * k;
        p.lean.z -= 0.03 * k;
        let ends = smooth(0.78, 0.90, t);
        if n == 3 { mien::WINK.on(p, ends) } else { face(p, &mien::SMUG, -0.2, 0.05, ends) }
        for at in &pats[..n] {
            if self.sounds(c, stays + at + 0.18, Sound::SquishIn, 1.3, 0.22) {
                c.soft.kick(Node::WingL, vec3(-0.8, 0.0, 0.0));
            }
        }
    }

    /// Not one: a cart of them. They hop off its head to both sides, and there they lie until it goes home (`trots_off`); two roll away.
    #[optimize(size)]
    fn cart(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.heap.get_or_insert(0.0);
        let mut hits = 0.0;
        for (i, (at, _, side)) in DROPS.into_iter().enumerate() {
            hits += hold(t - at - 0.20, 0.16, 0.05, 0.10);
            if self.sounds(c, at + 0.20, Sound::Bonk, 1.0 + 0.10 * (at * 5.0), 0.45) {
                c.soft.kick(Node::Head, vec3(0.6 * side, -1.6, 0.0));
            }
            if self.sounds(c, at + 0.80, Sound::Tick, 0.65 + 0.05 * i as f32, 0.35) {
                c.fx.pop(Bit::Puff, vec2(1.12 * side, 0.05), c.rng);
            }
        }
        // It has never been so happy to be hit.
        let p = &mut *c.pose;
        face(p, &mien::STARTLED, 0.0, 1.0, hold(t - 0.55, 0.35, 0.05, 0.12));
        mien::TICKLED.on(p, smooth(0.90, 1.0, t) * (1.0 - smooth(1.75, 1.9, t)));
        mien::LAUGH.on(p, smooth(1.80, 1.95, t));
        p.squash -= 0.11 * hits;
        p.squash += 0.03 * osc(t, 4.0) * smooth(1.85, 2.0, t);
        p.wing.iter_mut().for_each(|w| w.raise += 0.8 * smooth(1.85, 2.0, t) * (1.0 - smooth(2.7, 3.0, t)));
        self.sounds(c, 1.95, Sound::Chuckle, 1.1, 0.5);
    }
    /// Where all of that is, so long after it has begun to come down.
    #[optimize(size)]
    pub(super) fn heaps(&mut self) {
        let Some(t) = &mut self.heap else { return };
        *t += self.dt;
        for (i, (at, x, side)) in DROPS.into_iter().enumerate() {
            let s = *t - at;
            if s < 0.0 {
                continue;
            }
            // Onto its head; off that, to the side; once more up from the ground; and there it lies, or rolls away.
            let (falls, off, again) = (part(0.0, 0.20, s), part(0.20, 0.80, s), part(0.80, 1.10, s));
            let rests = [vec3(-1.24, 0.12, 0.64), vec3(1.10, 0.12, 0.50), vec3(-0.98, 0.12, 0.44), vec3(1.26, 0.12, 0.72), vec3(1.36, 0.12, 0.60)][i];
            let y = lerp(2.55, 2.02, falls * falls) - 1.90 * off * off + 0.40 * bump(off) + 0.14 * bump(again);
            let mid = vec3(x, 0.0, 0.14).lerp(rests.with_y(0.0), 0.86 * off + 0.14 * again);
            let rolls = if i > 2 { smooth(1.0, 1.45, s) } else { 0.0 };
            let turn = lerp(side * 5.0 * s.min(1.10), side * 1.45, smooth(0.60, 1.10, s)) - 2.0 * side * rolls;
            self.rains.push((mid.with_y(y) + Vec3::X * 0.20 * rolls, turn, smooth(-0.02, 0.08, s) * (1.0 - rolls)));
        }
    }

    // ---- nobody has a hand to spare ----

    /// So many strips it stamps by itself: all that were left when it began, but no more than three.
    #[optimize(size)]
    fn alone_left(&self) -> usize {
        self.round.len().saturating_sub(self.alone_from).clamp(1, TOCKS.len())
    }
    /// So many of them it has stamped by now.
    #[optimize(size)]
    pub(super) fn alone_done(&self) -> usize {
        TOCKS[..self.alone_left()].partition_point(|at| self.u >= *at)
    }
    /// Until then it is awake, and gives the stamp back to whoever comes.
    #[optimize(size)]
    pub(super) fn awake(&self) -> f32 {
        TOCKS[self.alone_left() - 1] + SLEEPS - 0.35
    }
    /// It takes the stamp into its beak. Tock; tock, tock: strips, quicker and quicker, the table, its own foot. That was a lot of work; and
    /// there it is asleep, and its head sinks down, right onto the stamp.
    #[optimize(size)]
    pub(super) fn alone(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.sounds(c, 0.01, Sound::Sigh, 1.0, 0.4);
        // One strip after the other; there is always one more. (How many there are was settled when it began.)
        let strips = &TOCKS[..self.alone_left()];
        let done = strips[strips.len() - 1];
        let (table, foot, sleeps_at, bang) = (done + 0.54, done + 1.28, done + SLEEPS, done + BANG);
        let k = strips.partition_point(|at| t > at + SEEN);
        if self.n != self.alone_from + k {
            self.n = self.alone_from + k;
            self.prints.retain(|p| p.wood);
            c.sound(Sound::Rustle, 1.2, 0.3);
        }
        self.set.strip = if k < strips.len() {
            // It stands there to be read. Then it lies down, and that is that; and people see that, too.
            let up = if k == 0 { 1.0 } else { part(0.0, 0.20, t - strips[k - 1] - SEEN) };
            let from = Thing::new(vec3(-0.72, 0.66, 0.30), turned(1.9, 0.0, 0.5)).sized(0.30);
            let (lies, goes) = (smooth(strips[k] - 0.22, strips[k] - 0.08, t), smooth(strips[k] + 0.14, strips[k] + SEEN, t));
            Thing { size: lerp(0.3, 1.0, smooth(0.0, 0.7, up)), ..from.mix(&held(), back_out(up)) }.mix(&flat(), lies).mix(&tucked(1.0), goes)
        } else {
            Thing::NONE
        };
        let sleeps = smooth(sleeps_at, sleeps_at + 0.45, t) * (1.0 - smooth(bang + 0.02, bang + 0.10, t));
        // It lets go of the stamp only for its head to find it.
        self.beaked = smooth(0.10, 0.42, t) * (1.0 - smooth(sleeps_at - 0.10, sleeps_at + 0.20, t));
        self.thrown = (t > sleeps_at - 0.10).then(|| Thing::new(vec3(0.0, TOP + 0.02 + desk::TALL, 1.08), turned(0.0, PI - 0.15, 0.0)));
        self.stuck = smooth(bang - 0.16, bang - 0.02, t);
        self.reach = grips(&self.set.strip, self.holds());
        if self.now(table + 0.10) {
            self.feet[0] = true;
        }
        if self.now(sleeps_at - 0.35) {
            self.feet = [false; 2];
        }
        let nods: f32 = strips.iter().chain(&[table, foot]).map(|at| hold(t - at + 0.16, 0.30, 0.13, 0.10)).sum();
        let turns = hold(t - foot + 0.30, 0.52, 0.18, 0.14);
        let breath = osc(t, 0.5);
        let sinks = hold(t - bang + 0.28, 0.34, 0.26, 0.05);
        {
            let p = &mut *c.pose;
            self.at_table(p);
            mien::RESIGNED.put(p);
            face(p, &mien::KEEN, 0.0, -0.8, smooth(0.30, 0.45, t) * (1.0 - smooth(foot + 0.20, foot + 0.30, t)));
            p.head.x += 0.16 * smooth(0.35, 0.60, t) * (1.0 - smooth(sleeps_at, sleeps_at + 0.4, t));
            p.head.x -= 0.62 * nods;
            p.lean.x += 0.20 * nods;
            p.head.y += 0.62 * turns;
            p.lean.z -= 0.12 * turns;
            p.beak = lerp(p.beak, 0.10, self.beaked);
            // It looks at them, very pleased; and all at once that was too much.
            face(p, &mien::SMUG, 0.0, 0.05, hold(t - foot - 0.22, 0.95, 0.10, 0.10));
            mien::YAWN.on(p, hold(t - sleeps_at + 0.33, 0.50, 0.14, 0.14));
            p.squash *= lerp(1.0, 0.80 + 0.015 * breath, sleeps);
            p.head.x -= 0.26 * sleeps;
            mien::ASLEEP.on(p, sleeps);
            // Up a little first, and down.
            p.head.x += 0.24 * hold(t - bang + 0.62, 0.40, 0.26, 0.10) - 0.35 * sinks;
            p.squash *= 1.0 - 0.10 * sinks;
        }
        if sleeps > 0.0 {
            self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.44 * m, TOP + 0.13, 0.94), along: vec3(-0.6 * m, -0.1, 0.7), out: vec3(0.0, 1.0, 0.2), round: 0.0, grip: sleeps });
        }
        let (paper, wood) = (strips.iter().any(|at| self.now(*at)), self.now(table));
        if paper || wood || self.now(foot) {
            let askew = c.rng.range(-0.14, 0.14);
            c.sound(Sound::Thud, 1.35, 0.45);
            c.sound(Sound::Bonk, 0.85, 0.3);
            if paper || wood {
                self.prints.push(Print { wood, at: if wood { vec2(0.02, -0.06) } else { vec2(0.05, 0.0) }, askew, t: 0.0 });
                self.blows(c, vec2(0.05, if wood { 0.40 } else { 0.62 }), 0.8);
                self.done += paper as u32;
            } else {
                let spot = Spot::SOLES[0];
                self.inks.push((Ink::stamp(c.skin.rig, &spot, askew), spot, 0.0));
                c.soft.kick(Node::FootL, vec3(0.0, 0.0, -1.5));
                self.dots(c, vec2(0.68, 0.62), 3);
            }
        }
        if self.now(foot + 0.30) {
            self.both.say(c, "solo");
        }
        for at in [0.50, 1.05, 1.60] {
            if self.now(sleeps_at + at) {
                c.fx.pop(Bit::Zed, ZEDS - Vec2::Y * 0.16, c.rng);
            }
        }
        self.sounds(c, sleeps_at + 0.70, Sound::Snore, 1.1, 0.35);
        if t >= bang {
            (self.thrown, self.beaked, self.stuck) = (None, 0.0, 1.0);
            self.approve(c);
        }
    }

    /// The grain, wherever it is.
    #[optimize(size)]
    pub(super) fn draws_grain(&self, rig: &mut Rig, cam: &Cam) {
        if let Some(g) = &self.grain {
            toys::kernel(rig, &g.place(), cam);
        }
    }
}
