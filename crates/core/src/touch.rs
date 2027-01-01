//! Fingers on GAGA: what a press takes hold of, what a pull does, what letting go sets off.
use crate::acts::{carry::Carry, ceiling, daily, descend, edge, keepy, react::{Amid, Held, React, Tease}, Touch};
use crate::fx::Bit;
use crate::hand::{give, protest, Hold, AROUND, TEASED};
use crate::look;
use crate::memory::Memory;
use crate::mood::{Band, Care};
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::Region;
use crate::shape::gradient;
use crate::soft::{flesh, hub, room, SCALP};
use crate::synth::{band, climb, Cue, Sound};
use glam::{Quat, Vec2, Vec3, Vec3A};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Move(Vec2),
    Down(Vec2),
    Up(Vec2),
    /// The left button is gone without a proper Up (another window took it).
    Lost,
    /// The wheel was turned with the pointer here: so many notches, more than zero is up (away from the hand). It is ours only where
    /// something can be turned with it (`Act::rolls`); all else scrolls what lies behind.
    Wheel(Vec2, f32),
    /// The space bar.
    Key,
    /// The keyboard went to another program, or nobody can see the duck any more: a game waits.
    Away,
}

/// In the air fingers get under its belly as well, where else the ground is. Hanging by that it would be drawn off its feet: so they
/// close on it a little further up, in front, as high as this (duck units).
const UNDER: f32 = 0.25;

/// So far behind the hand (duck units) its bed comes along when that is drawn by the flesh of whoever sleeps in it.
const TRAILS: f32 = 0.45;

/// What the pointer should look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Arrow,
    /// An open hand: something to take hold of.
    Open,
    /// Fingers closed on it.
    Closed,
}

/// Who has the pressed button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Press {
    None,
    Duck,
    Act,
    /// The whole scene is carried: from where the pointer was to where the spot is.
    Scene(Vec2),
}

impl Pet {
    /// The flesh sticks to the fingers that hold it; pulled far enough, the whole duck comes along (then: true). Runs
    /// after the springs have moved, so that nothing slips.
    pub(crate) fn fingers(&mut self, pose: &Pose, dt: f32) -> bool {
        self.soft.curl = self.rig.curl;
        let Some(h) = self.hand.hold.or_else(|| self.act.bites()) else {
            // (Its head may stick to a hand that has let go. What cuts in there does not take that along.)
            if !matches!(self.act.name(), daily::STUCK | "keeps") {
                self.soft.let_go(Vec3::ZERO);
            }
            return false;
        };
        if pose.size < 0.05 {
            // It has shrunk to nothing between them: goodbye.
            self.release();
            return false;
        }
        let (mut cam, unit) = (self.desk_cam(), self.unit());
        let (part, mut way, swing) = self.rig.way(pose, &self.soft, h.at, Some(h.region));
        let Some(p) = self.soft.held() else { return false };
        let (before, dent, hangs) = (p.pull.x, p.out * p.dent, p.hangs.take());
        // Where the spot would be without the fingers, and how far they are from there. (Without eyes and beak too: it is
        // the fingers that have drawn those along.)
        p.pull.x = Vec3::ZERO;
        let mut rest = way.transform_point3(h.at + swing + self.soft.on(part).bare().give(h.at));
        if self.act.lays(h.region) {
            let there = cam.place(h.from + self.spot - h.spot, cam.see(rest)[2]);
            (way.translation, rest) = (way.translation + Vec3A::from(there - rest), there);
        }
        let seen = cam.see(rest);
        let mut spot = Vec2::new(seen[0], seen[1]);
        if let Some(off) = hangs {
            // The act could not know what the springs would do in this step. It is the duck that has to make up for it.
            let place = h.to + Vec2::new(off.x, -off.y) * unit;
            self.spot += place - spot;
            (spot, cam) = (place, self.desk_cam());
        }
        let go = (h.to - spot) / unit;
        let along = way.inverse().transform_vector3(cam.place(h.to, seen[2]) - cam.place(spot, seen[2]));
        let to = along.normalize_or(h.out);
        let reach = room(h.region, h.at, h.out, to) * self.soft.feel.reach(h.region) * self.act.leaves(h.region, to);
        // All of its weight draws it out further than fingers alone.
        let reach = if hangs.is_some() { reach.max(0.6 * flesh(h.region).reach) } else { reach };
        let mut go = give(go, reach);
        if hangs.is_none() {
            // Its picture ends somewhere: a wing that is out already, with a sign in it, is not drawn beyond that.
            let (r, x) = (self.room(), (spot.x - self.spot.x) / unit);
            go.x = go.x.clamp((0.45 - r.left - x).min(0.0), (r.right - 0.45 - x).max(0.0));
        }
        // (A wing that holds a sign slides over that, see `sign::Held::fingers`.)
        let loose = self.sign.as_ref().filter(|_| !h.lifted).map_or(1.0, |s| s.loose(h.region, self.hand.drawn(self.spot, unit), &self.rig));
        let (to, far, led) = (spot + go * loose * unit, go.length() / reach, self.hand.drawn(self.spot, unit).length() / reach);
        // What is drawn out also comes a little towards us; and it slides over the duck, not into it.
        let hub = way.transform_point3(hub(h.region));
        let (mid, round) = (cam.at(hub), rest.distance(hub));
        let high = |p: Vec2| (round * round - p.distance_squared(mid) / (unit * unit)).max(0.0).sqrt();
        // (A wing or a foot turns about its joint, with its broad side to us, and is drawn in front of the body: see `Rig::across`.)
        let over = if self.soft.limb() { 0.0 } else { (high(to) - high(spot)).max(0.0) };
        let near = seen[2] + (0.25 * (before + dent).length()).hypot(over);
        // (The curl stands on top of it all: it is bent to the side, and not towards us, or its stalk would not be seen.)
        let curl = (h.region == Region::Tuft).then(|| Quat::from_rotation_y(self.rig.curl) * Vec3::Z);
        let near = if curl.is_some() { seen[2] } else { near };
        let want = way.inverse().transform_point3(cam.place(to, near)) - h.at - swing - dent;
        // Eyes and beak have a will of their own: a few steps until the spot is where the fingers are.
        let mut draw = before;
        for _ in 0..3 {
            if let Some(p) = self.soft.held() {
                p.pull.x = draw;
            }
            draw = (draw + want - self.soft.on(part).give(h.at)).clamp_length_max(1.3 * reach);
            if let Some(us) = curl.filter(|_| !h.lifted) {
                // It does not bend that far: the fingers slip, or all of that would come out when it is let go.
                draw = want + (draw - want).clamp_length_max(0.12);
                draw -= us * (draw + dent).dot(us);
            }
        }
        let Some(p) = self.soft.held() else { return false };
        // (Rubbing fingers press all the time, also where they turn back.)
        (p.pull.x, p.reach, p.far, p.led) = (draw, reach, far, self.hand.draws(led));
        if dt > 1e-4 {
            // How fast the fingers go, over the last moments.
            let v = ((p.pull.x - before) / dt).clamp_length_max(20.0);
            p.pull.v += (v - p.pull.v) * (1.0 - (-dt / 0.030).exp());
        }
        // Rubbed, the flesh goes round under the fingers.
        let turn = if self.hand.rubbing { -0.9 * draw.x } else { 0.0 };
        p.twist += (turn.clamp(-0.3, 0.3) - p.twist) * (1.0 - (-dt / 0.05).exp());
        // A beak is made of horn: that does not get tired.
        p.dough = !h.lifted && (h.rubbed > 0.5 || h.time > 1.2 && far < 0.15 && h.region != Region::Beak);
        if self.hand.rubbing {
            self.purr(h.rubbed, dt);
        } else if !h.lifted && self.hand.creaks(far) {
            self.cues.push(Cue { pull: far, ..Cue::new(Sound::Stretch, band(h.region) * climb(h.region, self.hand.streak.same), 0.7) });
        }
        if hangs.is_some() && self.hand.hold.is_none() {
            // It is its own beak that holds on, to something very small: right there it is, and nowhere beside it.
            let seen = self.desk_cam().see(way.transform_point3(h.at + swing + self.soft.on(part).give(h.at)));
            self.spot += h.to - Vec2::new(seen[0], seen[1]);
        }
        // (A tap is short. Whoever holds on to it in the air has caught it.)
        let caught = h.time > keepy::HELD && self.act.tossed() && self.act.firm();
        let far = !h.lifted && (self.hand.far() || caught);
        let flies = far && (self.act.lifts() || !self.act.firm());
        match self.press {
            _ if flies => self.lift(self.plain.yaw),
            // It does not get up for that: so they carry all that it lies in, by its flesh.
            Press::Duck if far && self.act.hauls() => self.press = Press::Scene(self.spot - h.to),
            // (Up again, it is only a duck that they hold.)
            Press::Scene(_) if !self.act.hauls() => self.press = Press::Duck,
            _ => {}
        }
        flies
    }

    /// Whatever it does, a beak that is held shut tries to speak; and what fingers have pinched in the middle of something that
    /// goes on answers (see `Amid`). Asleep it has answers of its own.
    pub(crate) fn amid(&mut self, pose: &mut Pose, dt: f32) {
        if !self.act.asleep() {
            if let Some(t) = self.hand.shut() {
                self.soft.puff = self.soft.puff.max(protest(t));
            }
            if self.hand.mumbles() {
                let pitch = self.rng.range(0.92, 1.10);
                self.cues.push(Cue::new(Sound::Muffled, pitch, 0.6));
            }
        }
        if self.hand.amid.as_mut().is_some_and(|a| !a.step(dt, pose, &self.soft, &mut self.cues, &mut self.fx, &mut self.rng)) {
            self.hand.amid = None;
        }
    }

    /// The desktop has finer or coarser pixels from now on, `k` to one of before; what stood at a place stands at `new` of it.
    pub fn finer(&mut self, k: f32, new: impl Fn(Vec2) -> Vec2) {
        self.hand.finer(k, &new);
        if let Press::Scene(d) = &mut self.press {
            *d *= k;
        }
        self.act.finer(&new);
        (self.spot, self.stood, self.home) = (new(self.spot), new(self.stood), new(self.home));
    }

    /// Off the desktop with it.
    fn lift(&mut self, yaw: f32) {
        let Some(h) = &mut self.hand.hold else { return };
        h.lifted = true;
        self.memory.knows |= Memory::LIFTED;
        // Where they put it down now, that counts.
        self.memory.edge = 0;
        let h = *h;
        if let Some(p) = self.soft.held() {
            p.lifted = true;
        }
        self.cues.push(Cue::new(Sound::Pop, 1.0, 0.8));
        self.brain.owes = self.act.owes().or(self.brain.owes);
        self.play(Box::new(Carry::new(h, yaw)), 0.12);
    }

    /// Rubbed: hearts, contented mumbling, and it does it good.
    fn purr(&mut self, t: f32, dt: f32) {
        let every = |s: f32| (t / s).floor() > ((t - dt) / s).floor();
        if every(0.42) {
            let side = self.rng.range(-0.55, 0.55);
            self.fx.pop(Bit::Heart, Vec2::new(side, SCALP.y - 0.1 - side.abs() * 0.5), &mut self.rng);
        }
        if every(0.62) {
            let pitch = self.rng.range(0.94, 1.06);
            self.cues.push(Cue::new(Sound::Chuckle, pitch, 0.45));
        }
        if every(1.5) {
            self.mood.care(Care::Rub, self.now);
        }
    }

    /// Something happens with the mouse or a finger. Places are desktop pixels.
    /// Returns true if it was meant for us.
    pub fn pointer(&mut self, e: Pointer) -> bool {
        let ours = self.touch(e);
        if ours && !matches!(e, Pointer::Move(_) | Pointer::Away) {
            self.alone = 0.0;
        }
        ours
    }
    fn touch(&mut self, e: Pointer) -> bool {
        if let Pointer::Move(p) | Pointer::Down(p) | Pointer::Up(p) | Pointer::Wheel(p, _) = e {
            if !p.is_finite() {
                return false;
            }
            // In case the end of the last press never came: fingers must not stick. They came off where they were seen last, not here.
            if let Pointer::Down(_) = e {
                self.loses();
            }
            self.hand.pointer = Some(p);
        }
        match e {
            Pointer::Move(p) => {
                match self.press {
                    Press::None => {
                        if self.hand.waves((p - self.spot) / self.unit()) {
                            self.tease();
                        }
                        return false;
                    }
                    Press::Duck => {
                        if let Some(h) = &mut self.hand.hold {
                            h.to = p;
                        }
                        self.slides();
                    }
                    Press::Act => self.touches.push(Touch::Move(self.on_stage(p))),
                    Press::Scene(mut d) => {
                        let unit = self.unit();
                        if let Some(h) = &mut self.hand.hold {
                            // Drawn by its flesh the scene is a good way behind the hand. It catches up with that while they go on.
                            let (way, out) = (h.to.distance(p) / unit, h.spot - h.from - d);
                            d += out * (1.0 - TRAILS * unit / out.length().max(1.0)).max(0.0) * (1.0 - (-2.5 * way).exp());
                            (h.to, self.press) = (p, Press::Scene(d));
                        }
                        // (By whole pixels: then all that lies still in it is the same picture, and need not be drawn anew.)
                        let to = (p + d).round();
                        if let Some(way) = &mut self.hand.tows {
                            *way += to.distance(self.spot);
                        }
                        (self.spot, self.home) = (to, to);
                        if self.act.bedded() {
                            self.memory.knows |= Memory::BERTH;
                        }
                    }
                }
                true
            }
            Pointer::Down(p) => {
                let corner = self.corner();
                if self.bubble.answered(p - corner) {
                    self.mood.care(Care::Answer, self.now);
                    if let Some(w) = self.bubble.then() {
                        self.wish(w);
                    }
                    return true;
                }
                let on = if self.act.shows_duck() { self.grasp(p) } else { None };
                let at = self.on_stage(p);
                let again = self.pad.holds(p);
                if self.act.wants(at, on.map(|o| o.0)) || again && self.act.pads() {
                    self.press = Press::Act;
                    self.touches.push(Touch::Down(at));
                    self.pads(p);
                } else if crate::acts::care::press(self, at) {
                    // What makes it well stands at its feet.
                } else if again || self.act.shows_duck() && self.worn.iter_mut().flatten().any(|w| w.press(at)) {
                    // One click too many for something that is just over; or it is for what it wears.
                } else if let Some((region, at, out)) = on {
                    self.take(Hold { region, at, out, from: p, to: p, spot: self.spot, time: 0.0, rubbed: 0.0, lifted: false });
                } else if self.plucks(p) {
                    // The brim of its hat, say.
                } else if self.act.movable() && self.solid(p) {
                    // (A stage that is just being rolled up does not take the duck along.)
                    if !self.rolls_up() {
                        (self.press, self.hand.tows) = (Press::Scene(self.spot - p), Some(0.0));
                    }
                } else {
                    return false;
                }
                true
            }
            Pointer::Up(p) => {
                if let Some(h) = &mut self.hand.hold {
                    h.to = p;
                }
                self.release()
            }
            Pointer::Lost => self.loses(),
            Pointer::Wheel(p, by) => {
                let at = self.on_stage(p);
                let ours = by.is_finite() && self.act.rolls(at);
                if ours {
                    self.touches.push(Touch::Roll(at, by));
                }
                ours
            }
            Pointer::Key => {
                self.touches.push(Touch::Key);
                true
            }
            Pointer::Away => {
                self.touches.push(Touch::Away);
                true
            }
        }
    }

    /// Fingers that have hold of the duck slide on, and what it does just now has been waiting for that (`Act::slides`): from where they came
    /// down all of it is for that. The flesh between them comes back by itself, without a duang.
    fn slides(&mut self) {
        let Some(h) = self.hand.hold.filter(|h| !h.lifted) else { return };
        let (from, to) = (self.on_stage(h.from), self.on_stage(h.to));
        if self.act.slides(h.region, from, to) {
            self.hand.open();
            if let Some(p) = self.soft.held() {
                p.dough = true;
            }
            self.soft.let_go(Vec3::ZERO);
            self.press = Press::Act;
            self.touches.extend([Touch::Down(from), Touch::Move(to)]);
        }
    }

    /// What fingers close on at a place of the desktop. Beak, wings, feet and curl are small and hard to hit: up to six
    /// pixels beside one of them it is still that one, and nine above a foot, which is flat besides. Off the duck only where
    /// its picture holds clicks (`Rig::rim`). Clicked again at the same place it is the same spot, wherever that is by now.
    fn grasp(&self, p: Vec2) -> Option<(Region, Vec3, Vec3)> {
        let (at, px) = (p - self.corner(), self.area().scale);
        // Here, and on rings around, the nearest first.
        const RING: usize = 12;
        let around = |far: [f32; 4]| self.rig.picks(std::array::from_fn::<_, { 1 + 4 * RING }, _>(|i| match i.checked_sub(1) {
            Some(i) => at + Vec2::from_angle(i as f32 * TAU / RING as f32) * far[i / RING] * px,
            None => at,
        }));
        let near = around([2.0, 4.0, 6.0, 9.0]);
        let small = |i, r| match r {
            Region::FootL | Region::FootR => true,
            Region::Beak | Region::WingL | Region::WingR | Region::Tuft => i <= 3 * RING,
            _ => false,
        };
        let hidden = |of| self.act.hides(self.on_stage(p), of);
        if let Some(h) = self.hand.clicked(px) {
            // Something small that has come there meanwhile is meant itself. And so is whatever else is there now, if the hand has
            // gone to it.
            let far = h.to.distance(p) / px;
            let goes = near[0].is_some_and(|o| o.0 == h.region || small(0, o.0) || far > 3.0);
            if far <= AROUND + 1.0 && !goes && !hidden(Some(h.region)) {
                return Some((h.region, h.at, h.out));
            }
        }
        if near[0].is_none() && !self.solid(p) || hidden(near[0].map(|o| o.0)) {
            return None;
        }
        let found = near.iter().enumerate().find_map(|(i, o)| o.filter(|o| small(i, o.0))).or_else(|| near.iter().flatten().next().copied());
        // A rim goes straight across a hollow, like that of the curl: what holds a click has to answer it.
        found.or_else(|| around([6.0, 12.0, 18.0, 24.0]).into_iter().flatten().next()).or_else(|| self.behind(at))
    }

    /// The corners of its sign stick out: there fingers close on what is behind the board nearby.
    fn behind(&self, at: Vec2) -> Option<(Region, Vec3, Vec3)> {
        let mid = self.desk_cam().at(self.sign.as_ref()?.middle()) - self.corner();
        (1..=12).map(|i| at.lerp(mid, i as f32 / 12.0)).find_map(|q| self.rig.pick(q.x, q.y))
    }

    /// They have just pressed something at this place, or let go of it, that does not keep still.
    fn pads(&mut self, p: Vec2) {
        if self.act.pads() {
            self.pad.press(p, self.area().scale);
        }
    }

    /// Fingers close on the duck.
    fn take(&mut self, mut h: Hold) {
        self.press = Press::Duck;
        // It has taken off: it stays up there as long as they hold it. (Out of a little hop it just comes down.)
        let up = if self.act.firm() || self.plain.at.y < 0.2 { 0.0 } else { self.plain.at.y };
        if up > 0.0 && h.region == Region::Belly && h.at.y < UNDER {
            h.at = Vec3::new(h.at.x, UNDER, 1.0);
            (0..40).for_each(|_| h.at.z -= 0.8 * look::skin(h.at));
            h.out = gradient(&look::skin, h.at);
        }
        if self.soft.puffed() {
            // Like a balloon with a needle in it.
            self.cues.push(Cue::new(Sound::Puff, 0.9, 0.9));
            for x in [-0.75, 0.75] {
                self.fx.pop(Bit::Puff, Vec2::new(x, look::JAW.y + 0.10), &mut self.rng);
            }
        }
        self.soft.grab(h.region, h.at, h.out);
        self.hand.take(h, self.now.unix);
        // The same spot again and again: its sounds go up the scale.
        self.cues.push(Cue::new(Sound::SquishIn, band(h.region) * climb(h.region, self.hand.streak.same), 0.5));
        if self.act.tossed() && keepy::may(self) {
            // Up with it again, as soon as the finger comes off.
            self.hand.amid = None;
            self.play(Box::new(keepy::Keepy::struck(&self.plain)), 0.05);
        } else if self.doing() == "drop" && self.pose.at.y > 0.03 {
            // Caught in the air: it goes on hanging there.
            for lifted in [self.hand.hold.as_mut().map(|h| &mut h.lifted), self.soft.held().map(|p| &mut p.lifted)].into_iter().flatten() {
                *lifted = true;
            }
        } else if !self.act.firm() {
            self.hand.amid = None;
            self.play(Box::new(Held::new(self.plain.yaw, up)), 0.10);
        }
    }

    /// Somebody waves the pointer about in front of it: it reaches for it, or takes fright. (Up and down in its menu they only look for
    /// a line.)
    fn tease(&mut self) {
        let t = self.now.unix;
        if self.doing() == "idle" && self.brain.menu == 0.0 && !self.world.hush && !(0.0..TEASED).contains(&(t - self.hand.teased)) {
            self.hand.teased = t;
            let u = self.rng.unit();
            self.play(Box::new(Tease::new(u)), 0.10);
        }
    }

    /// Is something drawn at this place of the desktop that a click lands on?
    pub fn solid(&self, p: Vec2) -> bool {
        let q = p - self.corner();
        q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < self.body.w && (q.y as usize) < self.body.h
            && self.body.px[q.y as usize * self.body.w + q.x as usize][3] > 0
    }

    fn on_stage(&self, p: Vec2) -> Vec2 {
        self.desk_cam().stage(p)
    }

    /// Would a press at this place do anything (see `touch`)? A scene that stays where it is has reeds, letters and a nest of
    /// which nobody can take hold.
    fn takes(&self, p: Vec2) -> bool {
        self.act.movable()
            || self.act.wants(self.on_stage(p), None)
            || self.pad.holds(p)
            || self.on_dress(p)
            || self.looks.care.over(self.on_stage(p))
            || self.worn.iter().flatten().any(|w| w.over(self.on_stage(p)))
            || self.bubble.reply().is_some() && self.bubble.shows(p - self.corner())
            || self.act.shows_duck() && self.grasp(p).is_some()
    }

    /// There is something of its scene, but nothing anybody could take hold of (`takes` says no everywhere): it has gone, and
    /// the reeds that have closed behind it sink; or they come up, and it is not there yet. Whoever clicks there means what
    /// lies behind.
    pub fn bare(&self) -> bool {
        self.press == Press::None && !self.act.shows_duck() && !self.act.movable() && self.bubble.reply().is_none()
    }

    /// Fingers have hold of the duck itself, and not of something of its act.
    pub fn pinched(&self) -> bool {
        self.press == Press::Duck
    }

    pub fn cursor(&self) -> Cursor {
        if self.press != Press::None {
            Cursor::Closed
        } else if self.act.bites().is_some() {
            // (That arrow is what it has in its beak.)
            Cursor::Arrow
        } else if self.hand.pointer.is_some_and(|p| self.solid(p) && self.takes(p)) {
            Cursor::Open
        } else {
            Cursor::Arrow
        }
    }

    /// Whatever is pressed is let go, and nobody knows where.
    fn loses(&mut self) -> bool {
        if self.press == Press::Act {
            self.touches.push(Touch::Lost);
        }
        self.release()
    }
    fn release(&mut self) -> bool {
        self.hand.tows = None;
        match std::mem::replace(&mut self.press, Press::None) {
            Press::None => return false,
            Press::Act => {
                let at = self.hand.pointer.map_or(Vec2::ZERO, |p| self.on_stage(p));
                self.touches.push(Touch::Up(at));
                if let Some(p) = self.hand.pointer {
                    self.pads(p);
                }
                return true;
            }
            Press::Scene(_) => self.come_home(),
            Press::Duck => {}
        }
        let Some(h) = self.hand.open() else { return true };
        self.hand.ledge = edge::put(self, &h);
        self.hand.roof = self.hand.ledge.is_none() && ceiling::put(self, &h);
        let cord = h.region == Region::Tuft && !h.lifted && h.to.distance(h.from) > ceiling::CLICK * self.unit();
        if cord && self.act.name() == ceiling::NAME {
            self.hand.cord = (self.now.unix + ceiling::LASTS, false);
        }
        let (v, drawn, dough) = self.soft.held().map_or((Vec3::ZERO, Vec3::ZERO, false), |p| (p.pull.v, p.pull.x, p.dough));
        let force = self.soft.let_go((v * 0.6).clamp_length_max(10.0));
        self.memory.pinch(self.now);
        let taps = matches!(self.act.name(), keepy::NAME | descend::NAME);
        if taps {
            self.hand.flew();
        } else {
            self.brain.daily.pinch(self.now.unix, h.to);
        }
        self.mood.care(Care::Pinch, self.now);
        if dough {
            // It fills up again slowly, without a sound but its breath.
            self.cues.push(Cue::new(Sound::SquishOut, 0.95, 0.35));
        } else {
            let up = climb(h.region, self.hand.streak.same);
            self.cues.push(Cue { pull: force, ring: self.soft.ring(), ..Cue::new(Sound::duang(h.region), up, 0.45 + 0.55 * force) });
            // The wave runs on through the rest of the body: drawn to the side it springs back tall and thin, drawn up it
            // springs back short and fat; and so it does after a poke.
            let way = drawn.normalize_or_zero();
            let tall = 2.5 * (1.0 - way.y.abs()) - 2.4 * way.y;
            self.soft.bounce(-0.8 * (1.0 - force) + tall * force);
            self.soft.shake(-drawn * 3.0);
        }
        if h.region == Region::Beak {
            self.throat.asked();
        }
        if h.lifted || !self.act.shows_duck() {
        } else if self.act.firm() {
            // It goes on with it. (On its way to bed, and out of it, a pinch makes it hop, and that is what its wings are for
            // then; and when it folds itself up it is gone before they have beaten.)
            let wing = matches!(h.region, Region::WingL | Region::WingR);
            if !taps && !self.act.asleep() && !(wing && matches!(self.act.name(), "sleep" | "bye")) {
                let quiet = self.act.numb() || self.mood.band() <= Band::Sad;
                self.hand.amid = Amid::new(h, quiet, self.act.mute(), self.pose.wing, &mut self.cues);
            }
            self.poke = Some((h.region, force));
        } else if cord && h.rubbed < 0.5 && self.now.unix < self.hand.cord.0 {
            // It has been a lamp a moment ago.
            let lit = self.hand.cord.1;
            self.hand.cord.1 = !lit;
            self.play(Box::new(ceiling::Off::new(lit)), 0.08);
        } else if let Some(a) = daily::let_go(self, &h) {
            self.play(a, 0.08);
        } else {
            let (yaw, bags, rng) = (self.plain.yaw, &mut self.bags, &mut self.rng);
            let a = if self.hand.streak.enough() {
                React::puffed(yaw)
            } else if h.rubbed > 0.5 {
                React::melted(h.region, yaw, bags, rng)
            } else {
                let band = self.mood.band();
                let chain = band > Band::Sad && self.hand.chains(self.now.unix);
                React::to(h, force, yaw, chain, band, bags, rng)
            };
            self.play(Box::new(a), 0.08);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet::Area;
    use crate::rig::folds::Folds;
    use crate::util::{smooth, Now};

    /// Wherever it is taken, also where a wing lies on its body: as soon as it hangs there, the spot is between the fingers.
    #[test]
    fn what_fingers_hold_stays_between_them() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut p = Pet::new(3, noon);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(800.0, 600.0);
        p.settings.talk = false;
        p.come_home();
        let mut t = 0.0;
        let mut run = |p: &mut Pet, n: usize| {
            for _ in 0..n {
                t += 1.0 / 60.0;
                p.tick(1.0 / 60.0, noon.later(t));
            }
        };
        run(&mut p, 60);
        p.frame();
        let grid = (0..34 * 30).map(|i| Vec2::new((i % 30) as f32 * 7.0 - 101.5, -((i / 30) as f32) * 7.0));
        let mut all: Vec<(Region, Vec2)> = grid.filter_map(|d| p.grasp(p.spot + d).map(|o| (o.0, d))).collect();
        all.sort_by_key(|o| o.0 as usize);
        let mut far = vec![];
        for same in all.chunk_by(|a, b| a.0 == b.0) {
            // Some of each, from one side to the other.
            let n = if matches!(same[0].0, Region::WingL | Region::WingR) { 14 } else { 3 };
            for (_, d) in same.iter().step_by((same.len() / n).max(1)) {
                p.frame();
                let from = p.spot + *d;
                if !p.pointer(Pointer::Down(from)) {
                    continue;
                }
                for i in 1..=12 {
                    p.pointer(Pointer::Move(from - Vec2::Y * (14.0 * i as f32)));
                    run(&mut p, 1);
                }
                for _ in 0..3 {
                    run(&mut p, 40);
                    let h = p.hand.hold.expect("it is held");
                    assert!(h.lifted, "{:?} at {d} stays down", h.region);
                    let (part, way, swing) = p.rig.way(&p.pose, &p.soft, h.at, Some(h.region));
                    let at = p.desk_cam().at(way.transform_point3(h.at + swing + p.soft.on(part).give(h.at)));
                    if at.distance(h.to) > 3.0 {
                        far.push(format!("{:?} at {d}: {:.1}", h.region, at.distance(h.to)));
                    }
                }
                p.pointer(Pointer::Up(from - Vec2::Y * 168.0));
                // (Back to the middle of the screen: lifted again and again, it would hang by its feet from the upper edge, acts/ceiling.rs.)
                p.spot = Vec2::new(800.0, 600.0);
                p.come_home();
                run(&mut p, 200);
            }
        }
        assert!(far.is_empty(), "pixels between the spot and the hand: {far:#?}");
    }

    /// It stands there and does nothing at all.
    struct Stand(f32);
    impl crate::acts::Act for Stand {
        fn name(&self) -> &'static str {
            "stand"
        }
        fn step(&mut self, c: &mut crate::acts::Ctx) -> crate::acts::Flow {
            (c.pose.life, c.pose.curious, c.pose.yaw) = (0.0, 0.0, self.0);
            crate::acts::Flow::Stay
        }
    }

    /// It writes down what a hand does to it.
    struct Slate(std::rc::Rc<std::cell::RefCell<Vec<Touch>>>);
    impl crate::acts::Act for Slate {
        fn name(&self) -> &'static str {
            "slate"
        }
        fn step(&mut self, c: &mut crate::acts::Ctx) -> crate::acts::Flow {
            self.0.borrow_mut().extend_from_slice(c.touches);
            crate::acts::Flow::Stay
        }
        fn wants(&self, _at: Vec2, _on: Option<Region>) -> bool {
            true
        }
    }

    /// Nobody has seen the hand let go, and now it presses somewhere else (or a key does that for it): it came off where it was last, and
    /// has not dragged what it held over to there. (And it says that nobody has seen that.)
    #[test]
    fn a_hand_lets_go_where_it_was_last() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut p = Pet::new(3, noon);
        p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
        p.spot = Vec2::new(800.0, 700.0);
        let seen = std::rc::Rc::default();
        p.play(Box::new(Slate(std::rc::Rc::clone(&seen))), 0.0);
        p.tick(1.0 / 60.0, noon);
        let [from, to, cross] = [Vec2::new(780.0, 660.0), Vec2::new(810.0, 650.0), Vec2::new(950.0, 400.0)];
        for e in [Pointer::Down(from), Pointer::Move(to), Pointer::Down(cross), Pointer::Up(cross)] {
            assert!(p.pointer(e), "{e:?}");
        }
        let at = [from, to, cross].map(|q| p.on_stage(q));
        p.tick(1.0 / 60.0, noon.later(1.0 / 60.0));
        let [from, to, cross] = at;
        assert_eq!(seen.borrow()[..], [Touch::Down(from), Touch::Move(to), Touch::Lost, Touch::Up(to), Touch::Down(cross), Touch::Up(cross)]);
    }

    /// Carried, it runs in the air with whole feet: they never look out of its belly with their toes only.
    #[test]
    fn it_kicks_with_whole_feet() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut bad = vec![];
        for (name, x, y) in [("cheek", 44.0, -118.0), ("other cheek", -44.0, -118.0), ("belly", 0.0, -45.0), ("head", 0.0, -170.0)] {
            let mut p = Pet::new(3, noon);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(800.0, 700.0);
            p.settings.talk = false;
            p.come_home();
            let at = p.spot + Vec2::new(x, y);
            p.frame();
            assert!(p.pointer(Pointer::Down(at)), "{name}");
            for i in 0..200 {
                let t = i as f32 / 60.0;
                // Up, and then it hangs there and is swung to and fro a little.
                let to = at + Vec2::new(60.0 * (t * 3.0).sin(), -250.0 * smooth(0.0, 0.5, t));
                p.pointer(Pointer::Move(to));
                p.tick(1.0 / 60.0, noon.later(t as f64));
                if t > 0.7 && p.hand.hold.is_some_and(|h| h.lifted) {
                    let cam = p.desk_cam();
                    p.rig.bend(&p.pose, &p.soft, &cam);
                    let feet = p.rig.folds(&cam).feet;
                    if feet[0].min(feet[1]) < 0.60 {
                        bad.push(format!("by its {name}, after {t:.2} s: {feet:?}"));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} times: {bad:#?}", bad.len());
    }

    /// Drawn out like rice cake, any way, whatever it is made of and however it feels: its skin nowhere folds hard or lies
    /// over itself, and its feet can be seen. The same while it swings back.
    #[test]
    fn however_it_is_drawn_it_stays_round() {
        let noon = Now { unix: 1_800_284_400.0, hour: 15, minute: 0, month: 1, day: 18, weekday: 1 };
        let mut bad = vec![];
        for (stuff, mood, yaw) in [(0, 5.0, 0.0), (0, 95.0, 0.0), (1, 5.0, 0.0), (1, 95.0, 0.0), (1, 70.0, 0.6), (1, 70.0, -0.6), (2, 5.0, 0.0), (2, 95.0, 0.0)] {
            let mut p = Pet::new(3, noon);
            p.areas = vec![Area { x: 0.0, y: 0.0, w: 1600.0, h: 900.0, scale: 1.0 }];
            p.spot = Vec2::new(800.0, 600.0);
            p.settings.talk = false;
            p.come_home();
            p.feel(stuff);
            p.mood.set(mood);
            let mut t = 0.0;
            let mut run = |p: &mut Pet, n: usize| {
                for _ in 0..n {
                    t += 1.0 / 60.0;
                    p.tick(1.0 / 60.0, noon.later(t));
                }
            };
            let see = |p: &mut Pet| {
                let cam = p.desk_cam();
                p.rig.bend(&p.pose, &p.soft, &cam);
                p.rig.folds(&cam)
            };
            p.play(Box::new(Stand(yaw)), 0.0);
            run(&mut p, 60);
            let rest = see(&mut p).over;
            p.frame();
            // From the front, one side is like the other.
            let grid = (0..34 * 30).map(|i| Vec2::new((i % 30) as f32 * 7.0 - 101.5, -((i / 30) as f32) * 7.0));
            let mut all: Vec<(Region, Vec2)> = grid.filter_map(|d| p.grasp(p.spot + d).map(|o| (o.0, d))).collect();
            all.retain(|o| yaw != 0.0 || !matches!(o.0, Region::CheekR | Region::WingR | Region::FootR));
            all.sort_by_key(|o| o.0 as usize);
            for same in all.chunk_by(|a, b| a.0 == b.0) {
                let part = same[0].0;
                for k in 0..8 {
                    let way = Vec2::from_angle(k as f32 * TAU / 8.0);
                    let from = p.spot + same[same.len() * (1 + k % 3 * 2) / 6].1;
                    p.play(Box::new(Stand(yaw)), 0.0);
                    p.soft = crate::soft::Soft::default();
                    run(&mut p, 12);
                    p.frame();
                    if !p.pointer(Pointer::Down(from)) {
                        continue;
                    }
                    let mut look = |p: &Pet, all: &[Folds], when: &str| {
                        let mean = |of: fn(&Folds) -> f32| all.iter().map(of).sum::<f32>() / all.len() as f32;
                        let (f, edge) = (&all[0], mean(|f| f.edge));
                        // Sad, it has its chin on its chest; turned, its round belly lies over more of what is behind it. A
                        // foot by itself may swing under its belly, and turned, one may stand before the other.
                        let (chin, over) = if mood < 10.0 { (0.0, 660) } else { (mean(|f| f.chin), if yaw == 0.0 { 320 } else { 520 }) };
                        let feet = if matches!(part, Region::FootL | Region::FootR) && (yaw != 0.0 || p.hand.hold.is_none()) { 1.0 } else { f.feet[0].min(f.feet[1]) };
                        if f.over > rest + over || edge.max(chin) > 65.0 || feet < 0.1 {
                            bad.push(format!("made of {stuff}, mood {mood}, turned by {yaw}, {part:?} drawn {way:.1}, {when}: {edge:.1}, {f:?}"));
                        }
                    };
                    for i in 1..=12 {
                        p.pointer(Pointer::Move(from + way * (7.5 * i as f32)));
                        run(&mut p, 2);
                        if i == 5 {
                            let now = see(&mut p);
                            look(&p, &[now], "a little");
                        }
                    }
                    run(&mut p, 24);
                    // About to be picked up it shivers, and that moves every fold to and fro: one whole shiver.
                    let all: Vec<_> = (0..5).map(|_| {
                        run(&mut p, 1);
                        see(&mut p)
                    }).collect();
                    look(&p, &all, "all the way");
                    p.pointer(Pointer::Up(from + way * 90.0));
                    p.play(Box::new(Stand(yaw)), 0.0);
                    for _ in 0..6 {
                        run(&mut p, 3);
                        let now = see(&mut p);
                        look(&p, &[now], "let go");
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} of them: {bad:#?}", bad.len());
    }
}
