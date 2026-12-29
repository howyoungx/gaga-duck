//! How it ends: a pea that is heavier than the barbell, a barbell that is lighter than it thought, or its belly, which will not be
//! hard. And the two that hardly ever come: a chick helps, and the stick carries it off.
use super::*;

/// The pea lands on its tuft; so long it has no idea what that means; then it sinks, and so long that takes; and so long it is flat, and
/// nothing is heard, before a hand is of use. Nobody comes: after so many seconds it has to sneeze.
const LANDS: f32 = 1.40;
const WAITS: f32 = 0.45;
const SINKS: f32 = 1.30;
const FLAT: f32 = LANDS + WAITS + SINKS;
const STILL: f32 = 1.0;
const SNEEZES: f32 = 3.9;
/// Pressed before it is flat it goes down so many times as fast.
pub(super) const HASTE: f32 = 2.4;
/// A sneeze begins so long before it bursts out.
const ATISHOO: f32 = 0.43;

/// The stick hops off its head to the back, falls down behind it, rolls off to the side, and is gone.
fn rolls_off(from: &Bar, t: f32) -> Bar {
    let falls = part(0.0, 0.40, t);
    let rolls = smooth(0.36, 1.30, t);
    let down = Bar::new(Vec3::new(0.10, 0.05, -0.62), 0.0, 0.0, 0.0);
    let mut b = from.mix(&down, falls * falls);
    b.at.z = lerp(from.at.z, down.at.z, smooth(0.0, 0.5, falls));
    b.at.y += 0.24 * bump(part(0.0, 0.7, falls));
    b.at.x += 0.9 * rolls;
    b.at.y += 0.10 * bump(part(0.40, 0.60, t));
    b.roll += 0.05 * osc(t, 3.0) * (1.0 - falls);
    b.size = 1.0 - smooth(0.75, 1.30, t);
    b
}
/// At last it slides down behind its back, and nobody has seen anything. (`t`: 0 on its head, 1 gone.)
fn slips_away(mut b: Bar, t: f32) -> Bar {
    b.at += Vec3::new(0.0, 0.30 * bump(part(0.0, 0.6, t)) - 1.45 * t * t, -0.90 * smooth(0.0, 0.5, t));
    b.size = if t < 1.0 { 1.0 - 0.5 * smooth(0.5, 1.0, t) } else { 0.0 };
    b
}
/// Just above its head, in this pose.
pub(super) fn crown(p: &Pose) -> Vec3 {
    Rig::place(p, Vec3::new(0.02, 1.76, 0.06)) + Vec3::Y * 0.08
}

impl Gym {
    pub(super) fn ends(&mut self, c: &mut Ctx, how: &'static str) {
        match how {
            "rocket" => self.flies(c),
            "flex" => self.flexes(c),
            "floats" => self.floats(c),
            _ => self.squashed(c, how == "chick"),
        }
    }

    /// It comes sailing past its eyes, light as a feather, looks for a place, and comes down.
    fn sails(&mut self, c: &mut Ctx, t: f32, lands: f32, on: Vec3) {
        let k = part(lands - 1.30, lands, t);
        let past = Vec3::new(lerp(-self.edge[1], 0.55, smooth(0.0, 0.62, k)), 1.34 + 0.10 * osc(k, 1.6), 0.95);
        let above = on + Vec3::new(0.30 * bump(part(0.55, 1.0, k)), 0.42 * (1.0 - part(0.80, 1.0, k).powi(2)), 0.0);
        let at = past.lerp(above, smooth(0.50, 0.82, k));
        // Its eyes go along, and stay up there with it.
        let sees = smooth(0.02, 0.15, k);
        mien::CURIOUS.looking((at.x * 1.1).clamp(-1.0, 1.0), ((at.y - 1.3) * 1.4).clamp(-1.0, 1.0)).on(c.pose, sees);
        c.pose.head.y += 0.28 * at.x.clamp(-1.0, 1.0) * sees;
        if t < lands {
            self.pea = (k > 0.0).then_some(at);
        } else if t - self.dt < lands {
            self.crowned = true;
            c.sound(Sound::Ding, 1.9, 0.5);
            c.soft.kick(Node::Head, Vec3::new(0.0, -0.5, 0.0));
        }
        if self.crowned {
            self.pea = Some(on);
        }
    }

    /// The first ending of all. One pea, and it is flat as a pancake.
    fn squashed(&mut self, c: &mut Ctx, chick: bool) {
        let t = self.u;
        let sinks = t - LANDS - WAITS;
        let p = &mut *c.pose;
        // It still stands there as proud as can be.
        let proud = 1.0 - smooth(LANDS, LANDS + 0.2, t);
        mien::SMUG.looking(0.0, 0.1).put(p);
        p.squash = 1.0 + 0.06 * (1.0 - smooth(0.0, 0.2, sinks));
        p.head.x += 0.14 * proud;
        p.lean.x -= 0.06 * proud;
        let b = self.over_head(1.0, c.pose);
        let on = crown(c.pose);
        if self.freed.is_none() {
            self.sails(c, t, LANDS, on);
        }
        if self.fresh && self.sinking() {
            self.presses_on(c);
        }
        let p = &mut *c.pose;
        // The tuft bends. Something is up there.
        let bent = smooth(LANDS, LANDS + 0.10, t);
        p.tuft.y -= 0.35 * bent + 0.45 * smooth(0.0, 1.2, sinks);
        mien::CURIOUS.looking(0.0, 1.0).shut().on(p, bent);
        p.face.pupil = lerp(p.face.pupil, 0.75, bent);
        if sinks > 0.0 {
            // Down it goes, step by step: it stems itself against that, twice. Its wings let go of the stick, one after the other: it has other
            // worries now.
            let [one, other] = [0.0, 0.10].map(|at| smooth(at, at + 0.20, sinks));
            p.squash = k!(sinks; 0 1.06, 0.20 0.93, 0.42 0.94, 0.64 0.80, 0.86 0.81, 1.22 0.585, 1.30 0.60);
            let stems = hold(sinks - 0.16, 0.30, 0.06, 0.10) + hold(sinks - 0.60, 0.30, 0.06, 0.10);
            mien::STARTLED.looking(0.0, 0.8).on(p, smooth(0.0, 0.15, sinks));
            p.beak = lerp(p.beak, 0.30, one);
            mien::TICKLED.on(p, stems);
            p.hips.x += 0.010 * stems * osc(t, 12.0);
            let slides = smooth(0.80, 1.25, sinks);
            for (f, m) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
                f.at += Vec3::new(0.14 * m, 0.0, 0.05) * slides;
                f.yaw += 0.45 * slides;
            }
            p.flush = 0.16 * hold(sinks - 0.1, 1.3, 0.3, 0.5);
            for (w, (m, lets)) in p.wing.iter_mut().zip([(1.0f32, one), (-1.0, other)]) {
                w.raise = lerp(w.raise, 0.45 * slides + 0.03 * m, lets);
            }
            p.curious *= 1.0 - one;
        }
        let drops = sinks - 0.25;
        if drops > 0.0 {
            self.goal[0] = 0.0;
            self.bar = rolls_off(&b, drops);
        } else {
            self.bar = b;
        }
        if self.now(LANDS + WAITS + 0.25 + 0.40) {
            c.sound(Sound::Tick, 0.75, 0.6);
        }
        for (at, pitch) in [(0.0, 0.72), (0.42, 0.62), (0.86, 0.50)] {
            if self.now(LANDS + WAITS + at + 0.01) {
                c.sound(Sound::SquishIn, pitch, 0.7);
            }
        }
        let flat = t - FLAT;
        if flat < 0.0 {
            return;
        }
        let p = &mut *c.pose;
        // Nothing is heard, and nothing moves. It looks at them. It blinks, once.
        let still = smooth(0.0, 0.12, flat);
        mien::CALM.looking(0.0, 0.0).on(p, smooth(0.10, 0.30, flat));
        p.face.pupil = lerp(p.face.pupil, 0.9, still);
        p.life *= 1.0 - still;
        let blink = hold(flat - 0.62, 0.20, 0.06, 0.08);
        p.face.eye.iter_mut().for_each(|e| e.upper = lerp(e.upper, -0.6, blink));
        if chick && self.freed.is_none() {
            self.helped(c, flat);
        } else if self.freed.is_none() {
            // Up there it is. Would somebody be so kind?
            let asks = hold(flat - 1.25, 0.65, 0.10, 0.10) + hold(flat - 2.60, 0.60, 0.10, 0.10);
            c.pose.face.look = [0.0, lerp(c.pose.face.look[1], asks, still)];
            let sneezes = flat - SNEEZES + ATISHOO;
            let gathers = smooth(0.0, 0.36, sneezes);
            mien::SQUINT.on(c.pose, gathers);
            c.pose.head.x += 0.20 * gathers;
            c.pose.beak = c.pose.beak.max(0.5 * gathers);
            if self.now(FLAT + SNEEZES - ATISHOO) {
                c.sound(Sound::Sneeze, 1.1, 0.8);
            }
            if self.fresh || self.early || c.poke.is_some() {
                self.freed = Some(0.0);
                self.press = None;
            } else if sneezes >= ATISHOO {
                self.freed = Some(0.0);
                // (Nobody has done that: the pea flies off, and it does not get it.)
                self.held = -1.0;
            }
        }
        if let Some(f) = self.freed {
            let flat = *c.pose;
            self.springs(c, f);
            if chick {
                // (The pea has been gone for a while: it does not leap, it only comes up, and that from where it is.)
                *c.pose = flat.mix(c.pose, smooth(0.70, 0.84, f));
            }
            // (That is no faster than ever, whoever has been in a hurry.)
            self.freed = Some(f + self.dt.min(c.dt));
        }
    }
    /// The pea is off, and up it goes, higher than ever. If somebody has flicked it off, it catches it as well.
    fn springs(&mut self, c: &mut Ctx, f: f32) {
        const UP: f32 = 0.62;
        const THROWN: f32 = 0.10;
        let itself = self.held < 0.0;
        let p = &mut *c.pose;
        let was = p.squash;
        let grown = smooth(-0.02, 0.05, f);
        let free = smooth(0.0, 0.10, f);
        p.squash = lerp(was, 1.0 + 0.20 * (1.0 - smooth(0.10, 0.5, f)), grown) - 0.16 * hold(f - UP + 0.02, 0.30, 0.05, 0.22);
        p.at.y = 0.36 * bump(part(0.02, UP, f));
        for foot in &mut p.foot {
            foot.at *= 1.0 - free;
            foot.yaw *= 1.0 - free;
            foot.pitch -= 0.6 * hold(f - 0.04, UP - 0.04, 0.08, 0.1);
        }
        p.tuft *= 1.0 - free;
        p.flush *= 1.0 - free;
        wings(p, 1.0 * hold(f, 0.80, 0.08, 0.35), 0.0);
        mien::HAPPY.looking(0.0, 0.8).on(p, free);
        // Its head throws the pea up: straight up, and it comes down into its beak; or away, over all the hills.
        let beak = Rig::place(p, Vec3::new(0.0, look::JAW.y + 0.16, 0.80));
        if f >= THROWN {
            self.crowned = false;
        }
        let s = (f - THROWN).max(0.0);
        if itself {
            if s > 0.0 {
                // (To the left: on the right there is the cross.)
                self.pea = Some(self.flung + Vec3::new(-2.1 * s, 2.0 * s - 3.2 * s * s, -1.2 * s)).filter(|a| a.x > -self.edge[1]);
            }
            mien::STARTLED.looking(-0.8, 0.3).on(p, hold(f, 0.80, 0.05, 0.2));
            p.head.y -= 0.35 * hold(f - 0.1, 0.8, 0.12, 0.2);
        } else {
            let k = part(THROWN, 0.66, f);
            let up = self.flung.lerp(beak, k);
            // (Before its face it comes down, and not through it.)
            let up = Vec3::new(up.x, up.y + 2.2 * k * (1.0 - k), lerp(self.flung.z, beak.z, smooth(0.10, 0.55, k)));
            if k > 0.0 {
                self.pea = (k < 1.0).then_some(up);
            }
            p.beak = lerp(p.beak, 0.95, hold(f - 0.12, 0.56, 0.1, 0.03));
            p.head.x += 0.30 * hold(f - 0.10, 0.62, 0.1, 0.08);
        }
        let passes = |at: f32| f >= at && f - self.dt < at;
        if f < self.dt * 0.5 {
            c.sound(Sound::DuangBelly, 1.25, 1.0);
            c.soft.kick(Node::Belly, Vec3::new(0.0, 2.6, 0.0));
            for x in [-0.6, 0.0, 0.6] {
                c.fx.pop(Bit::Puff, Vec2::new(x, 0.08), c.rng);
            }
        }
        if passes(0.67) && !itself {
            c.sound(Sound::Gulp, 1.1, 0.7);
            c.fx.pop(Bit::Star, Vec2::new(0.35, 1.45), c.rng);
        }
        if passes(UP) {
            c.sound(Sound::Thud, 1.0, 0.5);
            c.soft.bounce(-1.5);
        }
        // It was nothing. It was on purpose.
        let after = smooth(0.85, 1.05, f);
        mien::SMUG.looking(0.0, 0.0).on(c.pose, after);
        c.pose.gulp = if itself { c.pose.gulp } else { part(0.70, 1.5, f) * 1.05 };
        if passes(1.0) {
            self.both.say(c, "flat");
        }
        if f > 2.7 {
            self.over = true;
        }
    }
    /// Somebody small comes out from behind it, hops up there, takes the pea, thanks it kindly, and is gone. It takes the duck a
    /// moment to see what that means.
    fn helped(&mut self, c: &mut Ctx, t: f32) {
        let top = crown(c.pose) - Vec3::Y * 0.17;
        let (hid, stands, on) = (Vec3::new(0.35, 0.0, -0.75), Vec3::new(1.02, 0.0, 0.30), Vec3::new(0.30, top.y, 0.22));
        let hop = |a: Vec3, b: Vec3, k: f32, high: f32| a.lerp(b, k) + Vec3::Y * (4.0 * high * k * (1.0 - k));
        if t < 0.45 {
            return;
        }
        let k = self.chick.get_or_insert_with(|| Chick::new(1));
        let comes = smooth(0.45, 1.05, t);
        let (up, off) = (part(1.35, 1.75, t), part(3.05, 3.50, t));
        k.at = if up <= 0.0 {
            // Round its side.
            hid.lerp(stands, comes) + Vec3::X * (0.25 * bump(comes))
        } else if off <= 0.0 {
            hop(stands, on, up, 0.35)
        } else {
            hop(on, Vec3::new(-0.10, 0.0, -0.80), off, 0.30)
        };
        k.stride = hold(t - 0.45, 0.62, 0.05, 0.1);
        k.step = t * 24.0;
        k.yaw = 0.5 * (1.0 - smooth(1.0, 1.15, t)) - 1.0 * hold(t - 1.15, 1.40, 0.15, 0.15);
        k.look = Vec2::new(-0.6, 0.5) * hold(t - 1.1, 0.4, 0.1, 0.1);
        let flaps = bump(up) + bump(off);
        k.wing = [0.9 * flaps; 2];
        k.squash = 1.0 - 0.14 * (hold(t - 1.26, 0.12, 0.05, 0.05) + hold(t - 1.75, 0.20, 0.03, 0.14) + hold(t - 2.96, 0.12, 0.05, 0.05));
        // It bends down for it; and then it nods to us, its beak full.
        let pecks = hold(t - 1.98, 0.34, 0.12, 0.14);
        let nods = bump(part(2.60, 2.78, t)) + bump(part(2.80, 2.98, t));
        k.head = Vec3::new(-0.5 * pecks - 0.30 * nods, 0.0, 0.0);
        k.beak = 0.8 * hold(t - 1.92, 0.24, 0.08, 0.04) + 0.25 * (t > 2.16) as u8 as f32;
        c.pose.squash -= 0.035 * hold(t - 1.75, 1.32, 0.04, 0.10) + 0.02 * hold(t - 1.75, 0.2, 0.03, 0.12);
        c.pose.face.look = [0.5 * hold(t - 0.9, 0.9, 0.1, 0.2), 0.9 * hold(t - 1.8, 1.4, 0.1, 0.1)];
        if t > 2.16 {
            self.crowned = false;
            self.pea = Some(k.mouth()).filter(|_| off < 1.0);
        }
        if off >= 1.0 {
            self.chick = None;
        }
        for (at, sound, pitch, gain) in [(1.36, Sound::Peep, 1.1, 0.4), (1.76, Sound::DuangHead, 1.4, 0.4), (2.62, Sound::Peep, 1.25, 0.4), (3.06, Sound::Peep, 1.35, 0.35)] {
            if self.now(FLAT + at) {
                c.sound(sound, pitch, gain);
            }
        }
        // It is free by now. Any moment it will see that.
        if t > 3.50 {
            mien::CURIOUS.looking(0.0, 1.0).on(c.pose, hold(t - 4.15, 0.6, 0.1, 0.1));
        }
        if t > 4.65 {
            self.freed = Some(0.7);
            self.held = 1.0;
            c.sound(Sound::DuangBelly, 1.25, 1.0);
            c.soft.kick(Node::Belly, Vec3::new(0.0, 2.6, 0.0));
        }
    }

    /// As much strength as ever, and nothing left to lift: the stick goes up like a rocket, turns over, and comes down on its head.
    fn flies(&mut self, c: &mut Ctx) {
        let t = self.u;
        const OFF: f32 = 0.34;
        const DOWN: f32 = OFF + 0.95;
        let leaves = part(3.70, 4.05, t);
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, 0.1).put(p);
        let flies = part(OFF, OFF + 0.46, t);
        p.squash = 1.06 - 0.20 * hold(t, OFF, 0.20, 0.04) + 0.14 * hold(t - OFF, 0.42, 0.04, 0.2) - 0.12 * hold(t - OFF - 0.46, 0.24, 0.05, 0.16);
        p.at.y = 0.34 * bump(flies);
        p.foot.iter_mut().for_each(|f| f.pitch -= 0.6 * hold(t - OFF, 0.46, 0.08, 0.1));
        mien::STARTLED.on(p, smooth(OFF, OFF + 0.05, t));
        // Where is it?
        let looks = smooth(OFF + 0.30, OFF + 0.42, t);
        mien::SURPRISED.looking(0.1, 1.0).on(p, looks);
        p.head.x += 0.16 * looks * (1.0 - smooth(DOWN, DOWN + 0.1, t));
        let after = t - DOWN;
        let rocks = 0.20 * (-1.5 * after.max(0.0)).exp() * osc(after.max(0.0), 1.15);
        let on = smooth(-0.02, 0.05, after);
        p.squash -= 0.13 * hold(after, 0.36, 0.05, 0.26) + 0.0;
        p.tuft.y += 0.50 * on * (1.0 - leaves);
        p.roll += 0.35 * rocks * on;
        p.hips.x -= 0.25 * rocks * on;

        mien::SQUINT.looking(0.0, 0.6).on(p, hold(after, 0.75, 0.04, 0.2));
        mien::SMUG.looking(0.0, 0.0).on(p, smooth(1.05, 1.25, after));
        if self.now(DOWN + 1.10) {
            self.both.say(c, "done");
        }
        let p = &mut *c.pose;
        let held = self.over_head(1.0, p);
        wings(p, lerp(1.30, 0.80, on) + 0.5 * rocks * on, 0.0);
        let s = (t - OFF).max(0.0);
        let top = Rig::place(p, CROWN);
        self.bar = held;
        if t > OFF {
            self.goal[0] = on * (1.0 - smooth(0.0, 0.05, leaves));
            let k = part(0.0, 0.95, s);
            let from = 1.90;
            let up = from + 4.86 * s - 5.0 * s * s;
            let y = lerp(up, up.max(top.y), smooth(0.55, 0.60, s));
            self.bar = Bar::new(Vec3::new(p.at.x, if k < 1.0 { y } else { top.y }, top.z), 0.0, 0.0, 0.0);
            // One turn and a half.
            self.bar.roll = part(0.0, 0.95, s) * 1.5 * TAU + rocks * on;
        }
        self.bar = slips_away(self.bar, leaves);
        c.score(t - self.dt, t, &[
            (OFF - 0.02, Sound::DuangBelly, 1.6, 0.9), (OFF, Sound::Whoosh, 1.1, 0.7), (OFF + 0.46, Sound::Thud, 1.1, 0.4),
            (DOWN - 0.01, Sound::Bonk, 0.95, 0.8), (3.72, Sound::Slide, 1.2, 0.35),
        ]);
        if self.now(DOWN) {
            c.soft.kick(Node::Head, Vec3::new(0.0, -2.2, 0.0));
            c.soft.bounce(-1.8);
        }
        self.over = t > 4.35;
    }

    /// It has to show them something. That holds for three seconds, and then its belly has had enough.
    fn flexes(&mut self, c: &mut Ctx) {
        let t = self.u;
        const GIVES: f32 = 3.10;
        // Somebody looks closely: then it tries harder.
        let near = c.hand.pointer.is_some_and(|p| (p - c.spot + Vec2::Y * c.unit).length() < 120.0 * c.area.scale + 0.5 * c.unit);
        glide(&mut self.level, if near && t < GIVES { 1.0 } else { 0.0 }, 0.12, self.dt);
        let more = self.level;
        let holds = smooth(0.30, 0.75, t) * (1.0 - smooth(GIVES, GIVES + 0.07, t));
        let after = t - GIVES;
        let hard = smooth(1.2, GIVES, t) * holds;
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, 0.1).put(p);
        p.breath = holds;
        p.squash = 1.0 + (0.08 + 0.04 * more) * holds - 0.07 * hold(after, 0.30, 0.05, 0.2);
        p.lean.x -= 0.12 * holds;
        p.head.x += 0.15 * holds;
        p.flush = (0.45 + 0.25 * more) * hard;
        p.cheek = p.cheek.map(|q| q.max(0.7 * hard));
        p.hips.x += (0.004 + 0.007 * more) * hard * osc(t, 11.0);
        // One wing, then the other: which one is nicer? In the end both, and there they stay, whatever its belly does.
        let up = smooth(0.18, 0.50, t);
        let turn = k!(t; 0.45 1, 1.15 1, 1.35 -1, 2.05 -1, 2.25 0);
        for (i, w) in p.wing.iter_mut().enumerate() {
            let k = (1.0 + turn * [1.0, -1.0][i]).min(1.0);
            (w.raise, w.swing) = (lerp(0.42, 1.38 + 0.10 * more, k) * up, lerp(-0.70, 0.0, k) * up);
        }
        p.lean.z += 0.09 * turn * holds;
        p.head.z += 0.07 * turn * holds;
        p.head.y -= 0.22 * turn * holds;
        p.squash -= 0.05 * (hold(t - 1.12, 0.26, 0.08, 0.12) + hold(t - 2.02, 0.26, 0.08, 0.12));
        // Down it comes, further than it has ever been, swings twice, and stays there.
        let drops = after.max(0.0);
        p.belly = (0.45 + 0.75 * (-3.2 * drops).exp() * (TAU * 2.1 * drops).cos()).max(0.0) * smooth(0.0, 0.06, after);
        p.hips.y -= 0.05 * smooth(0.0, 0.08, after);
        // Down there something is moving. It looks at that; then at us; and keeps its wings where they are.
        mien::SURPRISED.looking(0.0, -1.0).on(p, hold(after - 0.05, 1.0, 0.06, 0.12));
        p.head.x -= 0.42 * hold(after - 0.08, 0.95, 0.12, 0.15);
        p.head.y *= 1.0 - smooth(0.0, 0.1, after);
        mien::RESIGNED.looking(0.0, 0.0).on(p, smooth(1.10, 1.25, after));
        // It brags; or it has an explanation, when it has seen that they have seen it. One of the two is enough.
        if self.now(0.05) {
            self.brags = self.both.pick(c, "gym.words", &["brags", "explains"]) == 0;
        }
        if self.now(if self.brags { 0.95 } else { GIVES + 1.32 }) {
            self.both.say(c, if self.brags { "flex" } else { "drop" });
        }
        for (at, v, pitch) in [(0.0, 3.4, 0.9), (0.42, 2.6, 0.8)] {
            if self.now(GIVES + at) {
                c.sound(Sound::DuangBelly, pitch, 0.9);
                c.soft.kick(Node::Belly, Vec3::new(0.0, -v, 1.2));
            }
        }
        let held = self.over_head(1.0, &mut Pose { squash: 1.06, ..Pose::default() });
        self.goal[0] = 0.0;
        self.bar = rolls_off(&held, t - 0.05);
        if self.now(0.45) {
            c.sound(Sound::Tick, 0.8, 0.5);
        }
        self.over = t > GIVES + if self.brags { 2.05 } else { 3.05 };
    }

    /// So light is the stick by now that it carries the duck off, by its beak. What holds it down is a pea.
    fn floats(&mut self, c: &mut Ctx) {
        let t = self.u;
        // Look, no wings: it has it in its beak. Up goes the stick; the pea lands on its head; it is down again; and it lets go.
        const HAS: f32 = 0.42;
        const UP: f32 = 1.10;
        const PEA: f32 = 3.15;
        const LOW: f32 = 5.40;
        const LETS: f32 = LOW + 1.25;
        let high = smooth(UP + 0.25, UP + 1.50, t) * (1.0 - part(PEA + 0.40, LOW, t));
        let air = smooth(0.02, 0.15, high);
        // First that draws at its beak, then at its neck, and then at all of it: it gets long and longer, and hangs there.
        let drawn = smooth(UP, UP + 0.40, t) * (1.0 - 0.8 * hold(t - PEA, LOW + 0.95 - PEA, 0.10, 0.25)) * (1.0 - smooth(LETS, LETS + 0.08, t));
        let free = t - LETS;
        self.level = drawn;
        let p = &mut *c.pose;
        mien::SMUG.looking(0.0, 0.0).put(p);
        p.at.y = high + 0.03 * osc(t, 0.7) * air;
        p.squash = 1.0 + 0.20 * drawn - 0.10 * hold(t - LOW + 0.02, 0.40, 0.06, 0.25) - 0.08 * hold(free, 0.40, 0.05, 0.3);
        p.head.x += 0.13 * drawn;
        p.crane.y += 0.05 * drawn;
        let flaps = hold(t - UP - 0.35, PEA - UP - 0.35, 0.12, 0.2);
        wings(p, 1.05 * hold(t - 0.40, 1.05, 0.15, 0.2) + (0.85 + 0.45 * osc(t, 3.0)) * flaps, 0.0);
        // First it does not see it. Then its feet look for the ground.
        mien::STARTLED.looking(0.0, -0.9).on(p, hold(t - UP - 0.12, 1.75, 0.10, 0.15));
        for (i, f) in p.foot.iter_mut().enumerate() {
            let kicks = flaps * osc(t - UP + 0.24 * i as f32, 2.1);
            f.pitch -= (0.55 - 0.75 * kicks) * air;
            f.at.z += 0.10 * kicks * air;
        }
        let on = crown(c.pose);
        if self.freed.is_none() {
            self.sails(c, t, PEA, on);
            // (Up here it comes past a good deal higher.)
            if let Some(q) = self.pea.as_mut().filter(|_| t < PEA) {
                q.y += high * (1.0 - smooth(PEA - 0.65, PEA - 0.25, t));
            }
        }
        let p = &mut *c.pose;
        let bent = smooth(PEA, PEA + 0.10, t);
        p.tuft.y -= 0.55 * bent * (1.0 - smooth(LOW + 0.3, LOW + 0.5, t));
        mien::CURIOUS.looking(0.0, 1.0).on(p, bent);
        // It goes down like a lift, and looks straight ahead, as one does in there.
        mien::RESIGNED.looking(0.0, 0.0).on(p, smooth(PEA + 0.55, PEA + 0.75, t));
        // Down here the pea has done what it had to, and rolls off.
        let off = t - LOW - 0.35;
        if off > 0.0 {
            self.freed = Some(off);
            self.crowned = false;
            let k = part(0.0, 0.45, off);
            let ground = Vec3::new(0.95, 0.075, 0.45);
            let rolls = (self.edge[0] - ground.x) * smooth(0.4, 0.9, off);
            self.pea = (off < 1.0).then(|| on.lerp(ground, k) + Vec3::new(rolls, 0.5 * k * (1.0 - k) + (ground.y - on.y) * (k * k - k), 0.0));
            mien::KEEN.looking(0.8, -0.4).on(p, hold(off, 0.55, 0.1, 0.1));
        }
        // There it goes, by itself. Nobody needs a thing like that.
        mien::SURPRISED.looking(0.0, 1.0).on(p, smooth(LETS - 0.25, LETS - 0.15, t));
        mien::SMUG.looking(0.0, 0.0).on(p, smooth(0.85, 1.0, free));
        let snaps = hold(t - 0.10, HAS - 0.10, 0.10, 0.04).max(hold(free + 0.05, 0.30, 0.05, 0.15));
        let bitten = smooth(HAS - 0.04, HAS, t) * (1.0 - smooth(-0.05, 0.0, free));
        p.beak = lerp(p.beak, 0.85, snaps);
        p.beak = lerp(p.beak, 0.20, bitten);
        // From its head it comes down before its face.
        let k = smooth(0.02, HAS - 0.04, t);
        let mut b = Bar::new(Rig::place(p, CROWN).lerp(Rig::place(p, BITTEN), k) + Vec3::Z * (0.55 * bump(k)), 0.05 * osc(t, 0.8) * air, 0.0, 0.0);
        self.goal = [1.0 - smooth(0.0, 0.05, k), if (HAS..LETS).contains(&t) { 1.0 } else { 0.0 }];
        if free > 0.0 {
            b.at += Vec3::new(0.12 * free, (0.5 + 1.1 * free) * free, 0.10 * free);
            b.roll += 0.35 * free * free;
            b.size = 1.0 - smooth(0.55, 1.05, free);
        }
        self.reach = grips(&b, p.at, 0.50);
        firmly(&mut self.reach, smooth(0.14, 0.28, t) * (1.0 - smooth(HAS, HAS + 0.14, t)));
        self.bar = b;
        c.score(t - self.dt, t, &[
            (HAS, Sound::Tick, 1.2, 0.5), (UP + 0.05, Sound::Whoosh, 0.6, 0.35), (UP + 0.50, Sound::Flap, 1.1, 0.4), (UP + 1.15, Sound::Flap, 1.2, 0.35),
            (PEA + 0.40, Sound::Slide, 0.6, 0.35), (LOW, Sound::Thud, 1.0, 0.45), (LOW + 0.80, Sound::Tick, 1.5, 0.35), (LETS, Sound::Pop, 1.2, 0.5),
            (LETS + 0.04, Sound::Whoosh, 1.4, 0.3),
        ]);
        if self.now(LETS + 0.95) {
            self.both.say(c, "done");
        }
        self.over = t > LETS + 2.45;
    }

    /// The pea is on its head, and nobody has helped it yet: then that is what a hand is for.
    pub(super) fn presses_pea(&self, at: Vec2) -> bool {
        let on = self.at == At::End("pancake") && self.crowned && self.freed.is_none();
        on && self.pea.is_some_and(|p| seen(p).distance(at) < self.wide.max(0.20) + 0.06)
    }
    /// The same, but it is not flat yet.
    pub(super) fn sinking(&self) -> bool {
        self.at == At::End("pancake") && self.crowned && self.u < FLAT
    }
    /// They cannot wait until it is flat. Pressed, it goes down all the faster, and then it is up again at once.
    pub(super) fn presses_on(&mut self, c: &mut Ctx) {
        self.early = true;
        c.soft.kick(Node::Head, Vec3::new(0.0, -1.6, 0.0));
    }
    /// So far below the top of its head the pea may be. (While it is thrown up its head comes after it as fast as it flies, and must not
    /// go through it.)
    pub(super) fn sinks(&self) -> f32 {
        let f = self.freed.filter(|_| self.at == At::End("pancake")).unwrap_or(1.0);
        9.0 * smooth(0.20, 0.45, f)
    }
    pub(super) fn space_for(&self) -> Room {
        match self.at {
            At::End("rocket") => Room { up: 3.35, ..Room::default() },
            At::End("floats") => Room { up: 3.35, ..Room::default() },
            _ => Room::default(),
        }
    }
    /// It is quick while something flies; flat, it does not even breathe.
    pub(super) fn paces(&self) -> f32 {
        let quick = match self.at {
            At::Fetch => self.u < 1.4,
            At::Lift => self.press.is_some() || self.fly.is_some() || self.land < 0.8,
            At::Slip(_) => false,
            At::Tilt => self.held > 0.0,
            At::Falls | At::Show => self.u < 0.8,
            At::Lazy => false,
            At::End("rocket") => self.u < 1.8,
            At::End(_) => self.freed.is_some_and(|f| f < 1.0),
        };
        if quick {
            60.0
        } else if self.at == At::End("pancake") && self.u > FLAT + STILL && self.freed.is_none() {
            12.0
        } else {
            crate::pace::USUAL
        }
    }
}
