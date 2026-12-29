//! How a day at work ends. It bows, and all the strips it has put away come out again, and the last of them lies down on its face. Or it
//! leans back a little too far, and what falls last is the stamp. Or a bell rings, and it is gone before the paper is; and then it comes
//! back for its corn. Once in a long while somebody else would like something signed.
use super::*;
use crate::hud::shout;
use crate::pet::Ask;

/// Loose sheets that sail down.
struct Sheet {
    at: Vec3,
    v: Vec3,
    /// How it is turned, and where it is in its swaying (radians).
    turn: Vec3,
    sways: f32,
    /// Until then it hangs in the air as if nobody had told it.
    hangs: f32,
    /// Seconds since it has come out of wherever it was.
    t: f32,
}

#[derive(Default)]
pub struct Ends {
    /// It is not here just now.
    pub away: bool,
    /// Seconds since somebody has seen its feet where they should not be (`Work::sneaks`).
    pub caught: Option<f32>,
    sheets: Vec<Sheet>,
    left: f32,
    /// So high they fly, or whatever comes down among them.
    high: f32,
    /// So much of the note lies on its face, and how it lies there: so far off it, and turned back by so much.
    onto: f32,
    by: (Vec3, Vec2),
    /// The bell: seconds since it has rung.
    rings: Option<f32>,
    /// It gives something to them: 1 it is there, and since when they have it.
    gives: f32,
    pub taken: Option<f32>,
    /// Where the stamp was when it began: from there it hops onto the table.
    stood: Option<Thing>,
    /// It is the day for that.
    pub chief: bool,
    /// What stands on the strip of the chick.
    pub other: bool,
    /// So far that has come round the duck (`rounds`).
    pub round: f32,
}

/// What the chick wants; and what people get from their chief. Behind the words there is room for a stamp (`SIGNED`).
pub const CHICK: &str = "今天我最大      ";
pub const GIFT: &str = "准你歇会儿      ";
/// The way of the chick from behind the duck to its place beside the table (1), round the outside; and where that leads (radians, as it looks).
#[optimize(size)]
pub fn rounds(k: f32) -> (Vec3, f32) {
    const WAY: [Vec3; 3] = [vec3(0.12, 0.0, -0.85), vec3(1.55, 0.0, -0.60), vec3(1.12, 0.0, 1.10)];
    let (a, b) = (WAY[0].lerp(WAY[1], k), WAY[1].lerp(WAY[2], k));
    (a.lerp(b, k), (b.x - a.x).atan2(b.z - a.z))
}
/// No sheet flies further than that to the side.
const WIDEST: f32 = 1.55;
/// Where it lies in its hands then.
const GIVES: Vec3 = vec3(0.0, 0.70, 1.06);

impl Ends {
    /// This press is for what it holds out to them.
    #[optimize(size)]
    pub fn gives(&self, at: Vec2) -> bool {
        self.gives > 0.8 && self.taken.is_none() && ((at - seen(GIVES)) / vec2(0.68, 0.33)).abs().max_element() < 1.0
    }
    /// They have taken it: a picture of it is theirs now, to send to whomever they like.
    #[optimize(size)]
    pub fn given(&mut self, c: &mut Ctx) {
        self.taken = Some(0.0);
        c.asks.push(Ask::Copy);
        c.sound(Sound::Ding, 1.2, 0.5);
        c.fx.pop(Bit::Star, vec2(0.62, 1.02), c.rng);
        c.fx.pop(Bit::Heart, vec2(-0.55, 1.10), c.rng);
    }
    #[optimize(size)]
    pub fn packs(&mut self, left: f32) {
        self.left = self.left.min(left);
    }
    /// The strip, on its face or wherever it is.
    #[optimize(size)]
    pub fn note(&self, rig: &Rig, strip: &Thing) -> Affine3A {
        worn(rig, strip, vec3(0.0, -0.07, 0.42), self.by, self.onto)
    }
    #[optimize(size)]
    pub fn props(&self, rig: &mut Rig, cam: &Cam, size: f32) {
        let small = size * smooth(0.0, 0.25, self.left);
        for t in self.sheets.iter().map(|s| Thing::new(s.at, turned(s.turn.y, s.turn.x, s.turn.z)).sized(small * smooth(-0.02, 0.08, s.t))).filter(Thing::there) {
            desk::sheet(rig, &t.place(), cam);
        }
    }

    /// What lies on the ground, and how large its shade is.
    #[optimize(size)]
    pub fn low(&self) -> impl Iterator<Item = (Vec3, Vec2)> + '_ {
        self.sheets.iter().filter(|s| s.at.y < 0.10).map(|s| (s.at, vec2(0.27, 0.04) * self.left))
    }
    /// How far to the sides and up it goes: as far as its sheets do, and that does not change while they fly.
    #[optimize(size)]
    pub fn room(&self) -> [f32; 2] {
        if self.sheets.is_empty() { [0.0; 2] } else { [WIDEST + 0.40, self.high] }
    }
    /// So many of them at once, out of here, thrown so far to the sides and up. `hangs`: for so long they stay up there.
    #[optimize(size)]
    fn throws(&mut self, c: &mut Ctx, n: usize, from: Vec3, wide: f32, up: f32, hangs: f32) {
        (self.left, self.high) = (1.0, if hangs > 0.0 { 2.80 } else { 3.20 });
        for i in 0..n {
            let s = 2.0 * (i as f32 + 0.5) / n as f32 - 1.0;
            let r = |c: &mut Ctx, a: f32| c.rng.range(-a, a);
            let v = vec3(wide * s + r(c, 0.2), up * (1.0 - 0.35 * s * s) + r(c, 0.4), 0.5 + r(c, 0.3));
            let at = if hangs > 0.0 { from + vec3(0.95 * s, 0.75 * (1.0 - s * s) + r(c, 0.25), 0.2) } else { from + vec3(0.45 * s, 0.0, 0.0) };
            self.sheets.push(Sheet { at, v: if hangs > 0.0 { Vec3::ZERO } else { v }, turn: vec3(r(c, 0.7), r(c, 0.6), r(c, 0.9)), sways: r(c, 3.0), hangs: hangs + 0.06 * i as f32, t: 0.0 });
        }
    }
    #[optimize(size)]
    fn sails(&mut self, dt: f32) {
        for s in &mut self.sheets {
            s.t += dt;
            if s.hangs > 0.0 {
                s.hangs -= dt;
                continue;
            }
            s.sways += 4.2 * dt;
            // Thin as it is it does not fall fast, and never straight down.
            s.v.y = (s.v.y - 5.2 * dt).max(-1.05 - 0.35 * s.sways.cos());
            s.v.x *= 1.0 - 1.6 * dt;
            s.v.z *= 1.0 - 1.6 * dt;
            if s.at.y > 0.03 {
                s.at += (s.v + Vec3::X * 0.75 * s.sways.sin()) * dt;
                s.at.x = s.at.x.clamp(-WIDEST, WIDEST);
                s.turn.z += 1.4 * s.sways.cos() * dt;
                s.turn.x = lerp(s.turn.x, -1.45, 1.0 - (-dt / 0.55).exp());
            } else {
                (s.at.y, s.turn.x) = (0.02, lerp(s.turn.x, -1.52, 1.0 - (-dt / 0.06).exp()));
            }
        }
    }
}

impl Work {
    #[optimize(size)]
    pub(super) fn ends(&mut self, c: &mut Ctx, how: &'static str) {
        // Today it has become the chief. Then there is something for them, too.
        self.ends.chief = self.rank + 2 == RANKS.len() && self.both.past(c).day != crate::mood::today(c.now) && self.hands > 0;
        self.ends.other = how == "chick";
        self.ends.stood = Some(self.stamp);
        self.prints.retain(|p| p.wood);
        self.go(At::End(how), 0.14, c.pose);
    }
    #[optimize(size)]
    pub(super) fn ending(&mut self, c: &mut Ctx, how: &'static str) {
        self.set.strip = Thing::NONE;
        self.reach = Default::default();
        self.feet = [false; 2];
        // The stamp stands on the table, and goes where that goes.
        let on = self.on_table(if how == "chick" { -0.58 } else { 0.60 });
        self.thrown = Some(self.ends.stood.unwrap_or(Thing::NONE).hops(&on, part(0.0, 0.34, self.u)));
        if self.now(0.35) {
            // (What it has said about that has been read by now, and something else begins.)
            c.bubble.hush();
        }
        self.ends.sails(self.dt);
        match how {
            "flip" => self.flips(c),
            "ding" => self.rings(c),
            "chick" => self.other_one(c),
            "gift" => self.gives(c),
            _ => self.bows(c),
        }
    }
    /// Its day is over. Is there something for them?
    #[optimize(size)]
    fn closes(&mut self, c: &mut Ctx) {
        if std::mem::take(&mut self.ends.chief) {
            self.ends.sheets.clear();
            self.go(At::End("gift"), 0.15, c.pose);
        } else {
            self.over = true;
        }
    }
    /// Where a thing stands that is on the table, so far to the right there: it goes where the table goes.
    #[optimize(size)]
    fn on_table(&self, x: f32) -> Thing {
        let table = &self.set.table;
        let (_, turn, at) = (table.place() * Affine3A::from_translation(vec3(x, TOP, 0.04))).to_scale_rotation_translation();
        Thing { at, turn, size: table.size }
    }
    /// Off the table trots, the way it has come, from `from` on; and after it hops what is left of its cart of corn.
    #[optimize(size)]
    fn trots_off(&mut self, c: &mut Ctx, from: f32, fore: f32) {
        let t = self.u - from;
        let side = if self.aside < 0.0 { -1.0 } else { 1.0 };
        for (i, cob) in self.rains.iter_mut().enumerate() {
            let k = part(0.10 + 0.14 * i as f32, 0.86 + 0.14 * i as f32, t);
            let hop = (3.0 * k).fract();
            cob.0 = cob.0.lerp(vec3(1.25 * side, cob.0.y, 1.30), k) + Vec3::Y * 0.20 * bump(hop);
            cob.1 += 0.5 * bump(hop);
            cob.2 *= 1.0 - smooth(0.70, 1.0, k);
        }
        let k = ((t / 0.27).max(0.0)).min(3.0);
        let hop = k.fract();
        let far = (k.floor() + smooth(0.0, 1.0, hop)) / 3.0;
        self.set.table = Thing {
            at: vec3(1.20 * far * side, 0.11 * bump(hop), lerp(fore, fore.max(1.04), smooth(0.0, 0.2, t))),
            turn: turned(0.0, 0.0, 0.12 * [1.0, -1.0, 0.6, 0.0][k as usize] * bump(hop) * side),
            size: 1.0 - smooth(0.42, 0.80, t),
        };
        if t >= 0.80 {
            self.set.table.size = 0.0;
        }
        if t >= 1.30 {
            self.heap = None;
        }
        for i in 0..3 {
            self.sounds(c, from + 0.27 * i as f32 + 0.02, Sound::Step, 1.2 + 0.1 * i as f32, 0.40 - 0.10 * i as f32);
        }
    }
    /// Where its corn is when it has forgotten that. (If nobody has stamped any it has had one under its wing all the time.)
    #[optimize(size)]
    fn corn_left(&mut self, from: f32) {
        if self.set.corn.there() && self.fell >= 1.0 {
            return;
        }
        let (k, there) = (part(from, from + 0.40, self.u), self.set.corn.there());
        let low = Thing::new(vec3(-1.16, 0.15, 1.02), turned(0.2, 0.1, 1.42));
        if self.now(from) {
            self.flung = if there { self.set.corn } else { Thing::new(vec3(-0.70, 0.75, 0.40), turned(0.0, 0.0, 0.4)).sized(0.5) };
        }
        if k > 0.0 {
            self.set.corn = self.flung.mix(&low, k);
            self.set.corn.at.y += 0.30 * bump(k);
            self.fell = if k >= 1.0 { 1.0 } else { 0.0 };
        }
    }
    /// It gets its corn. From `from` on: it stoops for it, and into its beak it goes.
    #[optimize(size)]
    fn fetches_corn(&mut self, c: &mut Ctx, from: f32) {
        let t = self.u - from;
        if t < 0.0 {
            return;
        }
        let p = &mut *c.pose;
        let stoops = hold(t, 0.46, 0.14, 0.18);
        p.lean.x += 0.40 * stoops;
        p.lean.z += 0.16 * stoops;
        p.head += vec3(-0.30, -0.45, 0.10) * stoops;
        p.squash -= 0.10 * stoops;
        face(p, &mien::CRAVING, -0.8, -0.8, smooth(0.0, 0.1, t));
        let up = smooth(0.20, 0.50, t);
        let beak = Rig::place(p, vec3(-0.06, 0.96, 1.16));
        let bites = part(0.62, 0.80, t);
        p.beak = p.beak.max(0.8 * hold(t - 0.10, 0.70, 0.08, 0.08));
        mien::chewing((t - 0.80).max(0.0)).on(p, smooth(0.76, 0.86, t));
        self.set.corn = Thing::new(vec3(-1.16, 0.15, 1.02), turned(0.2, 0.1, 1.42)).mix(&Thing::new(beak, turned(0.1, 0.0, 1.52)).sized(1.0 - 0.75 * bites), up);
        if bites >= 1.0 {
            self.set.corn = Thing::NONE;
        }
        self.reach[1] = Reach { to: self.set.corn.at + vec3(-0.10, -0.06, 0.0), along: vec3(-0.3, -0.6, 0.6), out: vec3(-1.0, 0.0, 0.3), round: 0.0, grip: hold(t, 0.80, 0.14, 0.14) };
        if self.sounds(c, from + 0.64, Sound::Crunch, 0.95, 0.5) {
            for _ in 0..5 {
                let by = vec2(c.rng.range(-0.14, 0.14), c.rng.range(-0.05, 0.05));
                c.fx.pop(Bit::Crumb(0xFFD257), vec2(c.pose.at.x, 0.98) + by, c.rng);
            }
        }
        self.sounds(c, from + 0.84, Sound::Gulp, 1.0, 0.4);
    }

    /// It bows to its public. Out come all the strips it has put away so carefully; and the last one comes back, and lies down on its face.
    #[optimize(size)]
    fn bows(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.sits = 1.0 - smooth(0.0, 0.24, t);
        const LANDS: f32 = 1.72;
        const OFF: f32 = 2.98;
        self.corn_left(0.62);
        if self.now(0.60) {
            self.ends.throws(c, 7, vec3(0.0, 0.85, 0.75), 1.9, 1.1, 0.0);
            c.sound(Sound::Rustle, 0.9, 0.6);
            c.sound(Sound::Whoosh, 1.1, 0.3);
        }
        self.sounds(c, 0.04, Sound::DuangBelly, 1.2, 0.35);
        // Down it comes, swaying, and it does not see that.
        let falls = part(0.95, LANDS, t);
        let on = smooth(LANDS - 0.12, LANDS, t) * (1.0 - smooth(OFF, OFF + 0.20, t));
        let sways = (1.0 - falls) * (falls * 10.0).sin();
        let breath = osc(t - LANDS, 0.83);
        let still = smooth(LANDS + 0.10, LANDS + 0.20, t) * (1.0 - smooth(OFF - 0.10, OFF, t));
        let mut note = Thing::new(vec3(0.42 * sways, lerp(2.60, 1.24, falls), 1.24), turned(0.0, -0.9 * (1.0 - falls), 0.6 * sways)).sized(smooth(0.95, 1.05, t));
        // It takes it off, looks at it, and there is a place for that, too.
        let looks = Thing::new(vec3(0.10, 0.82, 1.10), turned(-0.10, -0.25, -0.06)).sized(0.92);
        let gone = Thing::new(vec3(0.72, 0.62, -0.42), turned(-1.6, 0.0, -0.4)).sized(0.25);
        note = note.mix(&looks, smooth(OFF, OFF + 0.24, t)).mix(&gone, smooth(OFF + 0.62, OFF + 0.86, t));
        self.set.strip = if (0.95..OFF + 0.86).contains(&t) { note } else { Thing::NONE };
        self.ends.onto = on;
        self.ends.by = (Vec3::Z * (0.045 * breath * still + 0.05 * (1.0 - falls)), Vec2::X * -0.10 * breath * still);
        let holds = hold(t - OFF + 0.16, 1.0, 0.14, 0.16);
        self.reach[0] = Reach { to: self.set.strip.at + vec3(0.50, 0.0, 0.0), along: vec3(-0.4, 0.5, 0.75), out: vec3(1.0, 0.1, 0.3), round: 0.0, grip: holds };
        if self.sounds(c, LANDS, Sound::SquishIn, 1.2, 0.5) {
            c.sound(Sound::Tick, 0.7, 0.3);
            c.soft.kick(Node::Head, vec3(0.0, 0.0, -1.2));
        }
        self.sounds(c, OFF + 0.02, Sound::Rustle, 1.3, 0.35);
        self.trots_off(c, OFF + 0.80, TABLE.z);
        let goes = OFF + 1.10;
        let back = goes + 0.72;
        {
            let p = &mut *c.pose;
            self.at_table(p);
            face(p, &mien::HAPPY, 0.0, 0.0, 1.0);
            let bow = hold(t - 0.34, 0.62, 0.18, 0.18);
            p.lean.x += 0.46 * bow;
            p.head.x -= 0.42 * bow;
            p.squash -= 0.06 * bow;
            mien::BLISS.on(p, bow);
            p.wing.iter_mut().for_each(|w| (w.raise, w.swing) = (w.raise + 0.45 * bow, w.swing - 0.4 * bow));
            // Nothing moves but the paper, when it breathes.
            p.life = 1.0 - still;
            mien::CALM.on(p, smooth(LANDS - 0.05, LANDS, t));
            face(p, &mien::CURIOUS, 0.2, -0.8, hold(t - OFF - 0.10, 0.50, 0.10, 0.10));
            face(p, &mien::SMUG, 0.6, 0.0, smooth(OFF + 0.55, OFF + 0.65, t));
            // It is off. (Two steps: that was the way home.) And one thing it has forgotten.
            let off = smooth(goes, goes + 0.50, t);
            let home = smooth(back + 0.05, back + 0.42, t);
            let x = lerp(lerp(0.0, 0.42, off), -0.34, home);
            p.at.x += x * (1.0 - smooth(back + 1.30, back + 1.66, t));
            p.at.y += 0.07 * (bump(part(goes, goes + 0.25, t)) + bump(part(goes + 0.25, goes + 0.50, t)) + bump(part(back + 0.05, back + 0.42, t)) + 0.7 * bump(part(back + 1.30, back + 1.66, t)));
            p.yaw += 0.95 * smooth(goes, goes + 0.16, t) * (1.0 - smooth(back - 0.05, back + 0.08, t)) - 0.55 * hold(t - back, 0.46, 0.10, 0.16);
            face(p, &mien::SURPRISED, -0.9, -0.3, hold(t - goes - 0.50, 0.42, 0.06, 0.08));
            p.head.y -= 0.35 * hold(t - goes - 0.50, 0.42, 0.10, 0.10);
        }
        for at in [goes + 0.25, goes + 0.50, back + 0.42] {
            self.sounds(c, at, Sound::Step, 1.0, 0.35);
        }
        self.sounds(c, goes + 0.52, Sound::Surprise, 1.15, 0.35);
        self.fetches_corn(c, back + 0.40);
        if self.now(back + 0.62) {
            self.both.say(c, "forgot");
        }
        if t > back + 0.6 {
            self.ends.left = 1.0 - smooth(back + 0.7, back + 1.2, t);
        }
        if t > back + 1.80 {
            self.closes(c);
        }
    }

    /// A little further back, and a little further: and over goes the duck, and the table with it. It snows paper. Silence. Then comes the
    /// stamp, and it finds a sole. And who is first on his feet again is the table: up it hops, stamp and corn hop on, and off it trots. It
    /// has work to do.
    #[optimize(size)]
    fn flips(&mut self, c: &mut Ctx) {
        let t = self.u;
        const TIPS: f32 = 0.74;
        const DOWN: f32 = 1.04;
        const HITS: f32 = 2.62;
        const RISES: f32 = 3.78;
        const LEAVES: f32 = 4.62;
        const UP: f32 = 5.70;
        self.feet = [t < UP; 2];
        self.lies = t < TIPS;
        self.sits = 1.0 - smooth(UP, UP + 0.2, t);
        let over = part(TIPS, DOWN, t).powi(2) - 0.05 * bump(part(DOWN, DOWN + 0.22, t));
        let up = smooth(UP, UP + 0.36, t);
        let down = over * (1.0 - up);
        // Its legs are in the air as well: all four of them.
        let flat = Thing::new(vec3(0.0, TOP + 0.01, 1.00), turned(0.0, PI, 0.0));
        let turns = part(RISES, RISES + 0.34, t);
        // (Now it stands before those feet.)
        const FORE: f32 = 1.34;
        self.trots_off(c, LEAVES, FORE);
        if t < LEAVES {
            self.set.table = Thing::new(TABLE, Quat::IDENTITY).mix(&flat, over.min(1.0));
            self.set.table.at.y += 0.42 * bump(part(TIPS, DOWN, t));
            if turns > 0.0 {
                let shakes = hold(t - RISES - 0.40, 0.26, 0.04, 0.14);
                self.set.table = Thing::new(vec3(0.0, 0.0, FORE), turned(0.0, 0.0, 0.05 * osc(t, 9.0) * shakes)).mix(&flat, 1.0 - turns * turns);
                self.set.table.at.y += 0.46 * bump(turns);
            }
        }
        self.corn_left(TIPS);
        if self.now(TIPS + 0.10) {
            self.ends.throws(c, 8, vec3(0.0, 0.9, 0.9), 1.4, 3.7, 0.0);
            c.sound(Sound::Rustle, 0.8, 0.6);
        }
        {
            let p = &mut *c.pose;
            self.at_table(p);
            let reels = smooth(0.36, 0.50, t) * (1.0 - smooth(DOWN - 0.05, DOWN, t));
            mien::BLISS.put(p);
            p.lean.x -= 0.16 * smooth(0.0, 0.5, t) * (1.0 - over.min(1.0));
            face(p, &mien::STARTLED, 0.0, 0.2, smooth(0.40, 0.48, t));
            p.wing.iter_mut().for_each(|w| w.raise += reels * (1.1 + 0.5 * osc(t, 7.0)) + 0.9 * down);
            p.roll += 0.03 * osc(t, 5.0) * reels;
            // On its back behind the table: two soles, and between them its beak. (So high that its tail does not look out below that.)
            let mut lies = Pose { pitch: 1.5, pivot: 0.2, at: vec2(p.at.x, 0.53), face: p.face, wing: p.wing, beak: p.beak, squash: 1.0, life: 1.0 - down, curious: 0.0, ..Pose::default() };
            for (i, f) in lies.foot.iter_mut().enumerate() {
                let m = [1.0f32, -1.0][i];
                (f.at, f.pitch, f.yaw) = (vec3(0.06 * m, 0.05, 0.10), 0.2, 0.2);
            }
            // The first thing that moves again are its toes.
            let hit = t - HITS;
            lies.foot[0].pitch += 0.45 * hold(hit, 0.34, 0.02, 0.24) + 0.16 * osc(t, 3.0) * hold(hit - 0.60, 0.95, 0.1, 0.3);
            lies.foot[1].pitch += 0.16 * osc(t, 3.0) * hold(hit - 0.75, 0.80, 0.1, 0.3);
            let calm = smooth(DOWN + 0.10, DOWN + 0.24, t);
            face(&mut lies, &mien::CALM, 0.0, 0.2, calm);
            mien::TICKLED.on(&mut lies, hold(hit, 0.40, 0.03, 0.16));
            face(&mut lies, &mien::SMUG, 0.0, 0.2, smooth(0.44, 0.60, hit));
            // There goes its table. It follows that with its eyes; and then there is nobody left but them.
            let side = if self.aside < 0.0 { -1.0 } else { 1.0 };
            face(&mut lies, &mien::SURPRISED, 0.0, -0.4, smooth(RISES, RISES + 0.10, t));
            face(&mut lies, &mien::CURIOUS, 0.9 * side * smooth(LEAVES, LEAVES + 0.6, t), -0.2, smooth(LEAVES - 0.20, LEAVES, t));
            face(&mut lies, &mien::SPEECHLESS, 0.0, 0.1, smooth(LEAVES + 0.70, LEAVES + 0.78, t));
            let shut = hold(t - 1.95, 0.14, 0.05, 0.05);
            lies.face.eye.iter_mut().for_each(|e| e.upper = lerp(e.upper, -0.2, shut));
            lies.squash += 0.07 * hold(t - DOWN, 0.20, 0.03, 0.14);
            *p = p.mix(&lies, down.clamp(0.0, 1.0));
            p.at.y += 0.42 * bump(part(UP, UP + 0.42, t));
            face(p, &mien::HAPPY, 0.0, 0.1, up);
            p.squash -= 0.10 * hold(t - UP - 0.40, 0.24, 0.04, 0.18);
        }
        // Where people see its sole now, and what falls on that.
        let sole = Vec3::from(c.skin.rig.hook(Hook::FootL).transform_point3(vec3(0.0, 0.0, -0.06)));
        let falls = part(HITS - 0.26, HITS, t);
        let off = t - HITS - 0.10;
        self.thrown = Some(if t < DOWN {
            Thing::new(self.stamp.at.lerp(vec3(0.7, 2.4, 1.1), part(TIPS + 0.05, DOWN, t)), turned(0.0, 0.3, 4.0 * part(TIPS, DOWN, t))).sized(1.0 - smooth(DOWN - 0.12, DOWN, t))
        } else if off < 0.0 {
            Thing::new(sole + vec3(0.0, 1.35 * (1.0 - falls * falls) + 0.02, 0.04), turned(0.0, 0.95, 0.0)).sized(smooth(0.0, 0.2, falls))
        } else {
            // Off it hops, and lies there; and from there onto the table, when that has got up.
            let k = part(0.0, 0.42, off);
            let there = Thing::new(sole.lerp(vec3(1.10, 0.13, 1.0), k) + Vec3::Y * 0.45 * bump(k), turned(0.0, 0.95 * (1.0 - k), -1.72 * k));
            there.hops(&self.on_table(0.52), part(RISES + 0.36, RISES + 0.68, t))
        });
        let hops = part(RISES + 0.46, RISES + 0.78, t);
        if hops > 0.0 && self.set.corn.there() {
            let on = self.on_table(-0.48);
            self.set.corn = self.set.corn.hops(&Thing { at: on.at + Vec3::Y * 0.16 * on.size, turn: on.turn * turned(0.2, 0.1, 1.42), ..on }, hops);
        }
        if self.now(HITS) {
            let askew = c.rng.range(-0.14, 0.14);
            let spot = Spot::SOLES[0];
            self.inks.push((Ink::stamp(c.skin.rig, &spot, askew), spot, 0.0));
            c.sound(Sound::Thud, 1.35, 0.6);
            c.sound(Sound::DuangFoot, 1.0, 0.5);
            c.soft.kick(Node::FootL, vec3(0.0, -1.5, 0.0));
            self.dots(c, seen(sole), 4);
        }
        self.sounds(c, 0.10, Sound::Stretch, 1.0, 0.35);
        self.sounds(c, 0.44, Sound::Surprise, 1.0, 0.45);
        if self.sounds(c, DOWN, Sound::Thud, 0.75, 1.0) {
            c.sound(Sound::DuangBelly, 0.75, 0.7);
            c.soft.bounce(-3.0);
            c.soft.kick(Node::Belly, vec3(0.0, 2.2, 0.0));
            for x in [-0.95, -0.4, 0.4, 0.95] {
                c.fx.pop(Bit::Puff, vec2(x, 0.06), c.rng);
            }
        }
        if self.now(HITS + 0.50) {
            self.both.say(c, "flip");
        }
        self.sounds(c, RISES + 0.02, Sound::Whoosh, 1.2, 0.35);
        if self.sounds(c, RISES + 0.34, Sound::Thud, 1.1, 0.6) {
            for x in [-0.70, 0.70] {
                c.fx.pop(Bit::Puff, vec2(x, -0.06), c.rng);
            }
        }
        for (at, pitch) in [(RISES + 0.68, 1.1), (RISES + 0.78, 0.8)] {
            self.sounds(c, at, Sound::Tick, pitch, 0.45);
        }
        self.sounds(c, UP, Sound::DuangBelly, 1.2, 0.5);
        self.ends.left = self.ends.left.min(1.0 - smooth(UP + 0.1, UP + 0.5, t));
        if t > UP + 0.80 {
            self.closes(c);
        }
    }

    /// A bell. It has never moved so fast: there it goes, and its paper has not noticed yet. And then it comes back.
    #[optimize(size)]
    fn rings(&mut self, c: &mut Ctx) {
        let t = self.u;
        const GOES: f32 = 0.62;
        const BACK: f32 = 1.95;
        self.sits = 1.0 - smooth(0.40, 0.60, t);
        self.ends.rings = (t < 1.5).then_some(t);
        self.corn_left(GOES);
        self.sounds(c, 0.04, Sound::Ding, 1.0, 0.9);
        self.sounds(c, 0.22, Sound::Ding, 1.0, 0.5);
        if self.sounds(c, GOES, Sound::Whoosh, 1.5, 0.9) {
            c.fx.pop(Bit::Feather, vec2(0.1, 1.5), c.rng);
            c.fx.pop(Bit::Feather, vec2(-0.25, 1.3), c.rng);
            // (Before its table: it is not to come back into them.)
            self.ends.throws(c, 7, vec3(0.0, 0.75, 0.98), 0.0, 0.0, 0.42);
        }
        // Dust, all along its way: there it went.
        for (i, x) in [0.20f32, -0.25, -0.60, -0.90].into_iter().enumerate() {
            if self.now(GOES + 0.05 * i as f32) {
                c.fx.pop(Bit::Puff, vec2(x, 0.10 + 0.05 * i as f32), c.rng);
                c.fx.pop(Bit::Puff, vec2(x - 0.12, 0.36 + 0.04 * i as f32), c.rng);
            }
        }
        const FAR: f32 = 0.24;
        self.ends.away = (GOES + FAR..BACK).contains(&t);
        // So far away it is: it gets small there, far on the left, and its way back is the same one.
        let (off, home) = (part(GOES, GOES + FAR, t), part(BACK, BACK + 0.40, t));
        let far = off * off * (1.0 - smooth(0.0, 1.0, home));
        self.trots_off(c, BACK + 0.90, TABLE.z);
        {
            let p = &mut *c.pose;
            self.at_table(p);
            face(p, &mien::CALM, 0.0, 0.0, 1.0);
            face(p, &mien::STARTLED, 0.5, 0.8, smooth(0.04, 0.10, t));
            p.tuft.y -= 0.6 * hold(t - 0.04, 0.5, 0.04, 0.1);
            // It crouches, and it leans to where it will be gone.
            let ducks = smooth(0.40, 0.54, t) * (1.0 - smooth(GOES - 0.04, GOES + 0.02, t));
            p.squash += 0.05 * hold(t - 0.04, 0.30, 0.04, 0.1) - 0.20 * ducks;
            p.yaw -= 0.9 * smooth(0.40, 0.56, t) * (1.0 - smooth(BACK - 0.1, BACK, t));
            p.lean.x += 0.10 * ducks + 0.25 * bump(off);
            p.at += vec2(-1.36, 0.30) * far;
            p.size *= 1.0 - 0.88 * smooth(0.10, 1.0, far);
            if t > 1.0 {
                // It has only forgotten something.
                p.yaw += 0.8 * bump(home);
                p.at.x += -0.34 * smooth(0.0, 1.0, home) * (1.0 - smooth(BACK + 1.50, BACK + 1.86, t));
                p.at.y += 0.10 * (bump(part(0.0, 0.5, home)) + bump(part(0.5, 1.0, home))) + 0.05 * bump(part(BACK + 1.50, BACK + 1.86, t));
                face(p, &mien::SHY, 0.0, 0.0, smooth(BACK, BACK + 0.1, t));
                face(p, &mien::SMUG, 0.0, 0.0, smooth(BACK + 1.40, BACK + 1.5, t));
            }
        }
        for at in [BACK + 0.20, BACK + 0.40] {
            if self.sounds(c, at, Sound::Step, 1.2, 0.5) {
                c.fx.pop(Bit::Puff, vec2(-0.75, 0.08), c.rng);
            }
        }
        self.fetches_corn(c, BACK + 0.45);
        if self.now(BACK + 0.72) {
            self.both.say(c, "forgot");
        }
        if t > BACK + 1.0 {
            self.ends.left = 1.0 - smooth(BACK + 1.0, BACK + 1.5, t);
        }
        if t > BACK + 2.20 {
            self.closes(c);
        }
    }

    /// Somebody else has something to be signed. It takes that, and a good look at it. Then it holds it up before its forehead, on which it
    /// has a stamp of its own by now: bang. And turns it round: there it is.
    #[optimize(size)]
    fn other_one(&mut self, c: &mut Ctx) {
        let t = self.u;
        const LIFTS: f32 = 2.36;
        const BANG: f32 = 2.98;
        const SHOWS: f32 = 3.42;
        const GIVES: f32 = 4.36;
        // Out from behind the duck it comes, and there it goes home, too.
        const COMES: f32 = 0.25;
        const GOES: f32 = GIVES + 0.16;
        let (comes, goes) = (part(COMES, COMES + 1.0, t), part(GOES, GOES + 1.0, t));
        self.ends.round = comes * (2.0 - comes) * (1.0 - goes * goes);
        let (at, way) = rounds(self.ends.round);
        let stands = Chick { at, yaw: -0.45, look: vec2(-0.6, 0.7), ..Chick::new(0) };
        let runs = |yaw: f32, from: f32| Chick { at, yaw, ..Chick::new(0) }.run(t - from, 2.2);
        let mut k = runs(way, COMES).mix(&stands, smooth(COMES + 0.80, COMES + 1.0, t));
        if t > SHOWS + 0.20 {
            k = Chick { look: Vec2::ZERO, ..stands }.mix(&Chick { at, ..Chick::new(0) }, smooth(0.0, 0.20, t - SHOWS - 0.20)).cheer(t - SHOWS - 0.20);
            k = k.mix(&runs(way + PI, GOES), smooth(GOES, GOES + 0.16, t));
        }
        k.wing = if t < 1.55 || t > GIVES { [1.7, 1.7] } else { k.wing };
        let carries = Thing::new(k.at + vec3(0.0, 1.02, 0.06), turned(0.0, -0.10, 0.05 * osc(t, 3.0))).sized(0.80);
        self.chick = (COMES..GOES + 1.0).contains(&t).then_some(k);
        self.trots_off(c, GIVES + 1.45, TABLE.z);
        self.sits = 1.0 - smooth(GIVES + 1.45, GIVES + 1.65, t);
        let bangs = hold(t - BANG + 0.16, SHOWS - BANG + 0.18, 0.15, 0.20);
        let bows = |p: &mut Pose, k: f32| {
            p.head.x -= 0.52 * k;
            p.lean.x += 0.34 * k;
        };
        // Before its belly people read it, and so does it; before its forehead it faces the duck.
        let (lifts, shows) = (smooth(LIFTS, LIFTS + 0.34, t), smooth(SHOWS, SHOWS + 0.28, t));
        let brow = {
            let p = &mut *c.pose;
            self.at_table(p);
            face(p, &mien::CALM, 0.8, -0.3, 1.0);
            face(p, &mien::SURPRISED, 0.9, -0.3, hold(t - 0.35, 0.9, 0.08, 0.2));
            // It thinks about that: from this side, from that side.
            let thinks = hold(t - 1.45, 0.95, 0.15, 0.15);
            face(p, &mien::CURIOUS, 0.2, -0.8, thinks);
            p.head += vec3(-0.12, 0.10, 0.18 * osc(t - 1.5, 0.95)) * thinks;
            face(p, &mien::KEEN, 0.0, 0.1, smooth(LIFTS, LIFTS + 0.10, t));
            // Up a little first, and down on it.
            p.head.x += 0.26 * hold(t - BANG + 0.40, 0.28, 0.16, 0.10);
            mien::SQUINT.on(p, bangs);
            face(p, &mien::SMUG, 0.1, -0.1, smooth(SHOWS + 0.06, SHOWS + 0.16, t));
            p.head.x -= 0.14 * bump(part(SHOWS + 0.45, SHOWS + 0.70, t));
            face(p, &mien::SMUG, 0.8, -0.1, smooth(GIVES, GIVES + 0.10, t));
            // And there it goes. That was its day, really.
            mien::SPEECHLESS.on(p, smooth(GIVES + 1.0, GIVES + 1.12, t));
            let mut there = *p;
            bows(p, bangs);
            // (There its forehead is when it hits that, and there the strip waits for it.)
            if t < BANG {
                there.head.x = 0.0;
                bows(&mut there, 1.0);
            } else {
                there = *p;
            }
            Rig::place(&there, vec3(0.0, 1.47, 0.62))
        };
        let jolts = hold(t - BANG, 0.10, 0.01, 0.12);
        let up = Thing::new(brow + vec3(0.0, 0.0, 0.07 + 0.05 * jolts), turned(PI, -0.30 * smooth(BANG - 0.05, BANG + 0.03, t), 0.03)).sized(0.90);
        // The chick carries it over its head; and off with it in the end, higher than ever.
        let reads = Thing::new(vec3(0.06, 0.70, 1.12), turned(0.03, LEANS, 0.03)).sized(0.92);
        let mut strip = carries.mix(&reads, smooth(1.30, 1.58, t) * (1.0 - smooth(GIVES - 0.12, GIVES + 0.14, t)));
        strip = strip.mix(&up, lifts * (1.0 - shows));
        // (As it turns round, away from people and to them again.)
        strip.at.z += 0.14 * (bump(lifts) + bump(shows));
        if self.chick.is_none() {
            strip.size = 0.0;
        }
        self.set.strip = strip;
        self.reach = grips(&strip, [hold(t - 1.42, GIVES - 1.52, 0.18, 0.16); 2]);
        if self.now(BANG) {
            self.prints.push(Print { wood: false, at: SIGNS, askew: 0.08, t: 0.0 });
            self.blows(c, seen(brow), 0.9);
            c.sound(Sound::Bonk, 1.0, 0.8);
            c.sound(Sound::DuangHead, 1.0, 0.6);
            c.soft.kick(Node::Head, vec3(0.0, 0.0, -1.6));
            for x in [-0.5, 0.5] {
                c.fx.pop(Bit::Star, seen(brow) + vec2(x, 0.25), c.rng);
            }
        }
        for (at, s, pitch) in [(0.42, Sound::Peep, 1.0), (1.50, Sound::Peep, 1.2), (SHOWS + 0.24, Sound::Peep, 1.35), (SHOWS + 0.50, Sound::Peep, 1.5)] {
            self.sounds(c, at, s, pitch, 0.45);
        }
        self.sounds(c, 1.85, Sound::Hum, 0.9, 0.4);
        self.sounds(c, LIFTS + 0.02, Sound::Rustle, 1.1, 0.35);
        self.sounds(c, SHOWS + 0.02, Sound::Rustle, 1.3, 0.40);
        if t > GIVES + 2.35 {
            self.closes(c);
        }
    }

    /// It has become the chief today, and what does it do with that? It gives people a strip of their own. It is theirs with a click.
    #[optimize(size)]
    fn gives(&mut self, c: &mut Ctx) {
        let t = self.u;
        self.sits = 0.0;
        self.thrown = Some(Thing::NONE);
        (self.set.table, self.set.corn, self.heap) = (Thing::NONE, Thing::NONE, None);
        if let Some(s) = &mut self.ends.taken {
            *s += self.dt;
        }
        let ends = self.ends.taken.map_or(6.5, |s| t - s + 1.4).min(6.5);
        self.ends.gives = smooth(0.05, 0.30, t) * (1.0 - smooth(ends - 0.25, ends, t));
        let k = self.ends.gives;
        let from = Thing::new(vec3(-0.40, 0.60, -0.50), turned(2.6, 0.0, 0.4)).sized(0.3);
        let here = 0.05 * hold(t % 2.4 - 1.2, 0.6, 0.15, 0.2);
        self.set.strip = from.mix(&Thing::new(GIVES + Vec3::Z * here, turned(0.0, -0.10, 0.02 * osc(t, 0.5))).sized(1.10), back_out(k));
        if k <= 0.0 {
            self.set.strip.size = 0.0;
        }
        (self.ends.onto, self.ends.other) = (0.0, false);
        self.reach = grips(&self.set.strip, [k; 2]);
        if self.prints.is_empty() && t < 1.0 {
            self.prints.push(Print { wood: false, at: SIGNS, askew: 0.10, t: 0.0 });
        }
        let p = &mut *c.pose;
        face(p, &mien::HAPPY, 0.0, 0.0, 1.0);
        p.beak = 0.2;
        p.head.z += 0.10 * k;
        p.lean.x += 0.06 * k;
        p.tail.x += 0.6 * osc(t, 3.0) * k;
        mien::LAUGH.on(p, if self.ends.taken.is_some() { k } else { 0.0 });
        if self.sounds(c, 0.05, Sound::Rustle, 1.1, 0.4) {
            c.sound(Sound::Proud, 1.1, 0.4);
        }
        if t > ends + 0.1 {
            self.over = true;
        }
    }

    /// The bell, as people see it.
    #[optimize(size)]
    pub(super) fn draws_bell(&self, c: &mut Canvas, cam: &Cam) {
        if let Some(t) = self.ends.rings {
            shout(c, cam.at(vec3(-0.92, 1.84, 0.3)), 0.44 * cam.unit * self.left(), t, 0.95, 1.0, "叮！");
        }
    }
}
