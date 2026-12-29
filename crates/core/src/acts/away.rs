//! It is at the reed pond. On the desktop: the empty nest, its letter under a stone, a lamp, a plate; and an answer to
//! everything people do about it. The rules are in pond.rs.
mod call;
mod camp;
mod guest;
mod mail;
mod picture;

use super::{trip::Back, Act, Ctx, Flow, Room, Touch};
use crate::brain::Wish;
use crate::canvas::{ink, put, round_box, tone, Canvas};
use crate::lines::{lines, Say};
use crate::paper::Paper;
use crate::pet::{Ask, Means};
use crate::pond::{self, Trip, LETTERS};
use crate::pose::Pose;
use crate::rig::{Cam, Region, Rig};
use crate::synth::Sound;
use crate::text;
use crate::util::{hold, smooth, Now};
use call::Call;
use camp::{flat, roomy};
use glam::{Vec2, Vec3};
use guest::{Guest, Visit};
use mail::{Page, Sent, Sheet};
use picture::Picture;

pub use camp::{Camp, Thing};

/// What a finger is on: something of the camp, the open sheet, the duck that looks out of the reeds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hold {
    Thing(Thing),
    Sheet,
    Duck,
}
/// It does not wait longer than this (seconds) for a story to end.
const PATIENCE: f32 = 6.0;
/// So far (duck units) a finger may slip before a press on something carries the camp.
const SLIP: f32 = 0.10;

/// Words of the storyteller: a line in the air, not in a bubble.
struct Tale {
    words: &'static str,
    t: f32,
    len: f32,
    /// So much of it is left: something else comes, and it goes within these seconds.
    stays: f32,
    /// Its middle, from the spot, and half its width (duck units).
    at: Vec2,
    half: f32,
}
/// The size of its letters, and how far the cream around them reaches: from the ends of the line, and from its middle (1/96 inch).
const TALE: f32 = 14.0;
const RIM: Vec2 = Vec2::new(13.0, 14.0);
const CREAM: u32 = 0xFFF8E8;
const GOES: f32 = 0.10;

/// What is behind words that have no paper of their own: a round strip without an edge. It gets thinner over the last `soft` pixels.
fn mist(c: &mut Canvas, mid: Vec2, half: Vec2, soft: f32, a: f32) {
    let (from, to) = ((mid - half).floor().max(Vec2::ZERO), (mid + half).ceil().max(Vec2::ZERO));
    let (x0, y0, x1, y1) = (from.x as usize, from.y as usize, (to.x as usize).min(c.w), (to.y as usize).min(c.h));
    let (w, px, cream) = (c.w, c.on([x0, y0, x1, y1]), tone(CREAM));
    for y in y0..y1 {
        for x in x0..x1 {
            let out = round_box(Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - mid, half, half.y);
            put(&mut px[y * w + x], cream * (a * smooth(0.0, -soft, out)));
        }
    }
}

pub struct Away {
    camp: Camp,
    sheet: Option<Sheet>,
    /// It is put away for this one.
    next: Option<Thing>,
    call: Option<Call>,
    sent: Vec<Sent>,
    visit: Option<Visit>,
    tale: Option<Tale>,
    /// What had to make room for another one: that call, and those words.
    left: (Option<Call>, Option<Tale>),
    /// Where the finger took hold of what, and whether it carries the camp by now.
    held: Option<(Hold, Vec2, bool)>,
    /// When the next small sign of life is due; from when on somebody may come for the food (unix seconds).
    due: f64,
    hungry: f64,
    /// People have been told that somebody ate.
    told: bool,
    /// The words of the last call.
    last: &'static str,
    /// So long it has been waiting at the door.
    waits: f32,
    room: Room,
}

impl Away {
    pub fn new() -> Self {
        Self::with(Camp::new())
    }
    /// `camp`: what it has left behind (trip.rs).
    pub fn with(camp: Camp) -> Self {
        Away {
            room: roomy(camp.room()),
            camp,
            sheet: None,
            next: None,
            call: None,
            sent: Vec::new(),
            visit: None,
            tale: None,
            left: (None, None),
            held: None,
            due: 0.0,
            hungry: 0.0,
            told: false,
            last: "",
            waits: 0.0,
        }
    }

    fn tell(&mut self, words: &'static str) {
        self.hush();
        self.tale = Some(Tale { words, t: 0.0, len: 2.2 + 0.17 * words.chars().count() as f32, stays: 1.0, at: Vec2::ZERO, half: 0.0 });
    }
    fn hush(&mut self) {
        self.left.1 = self.tale.take().or(self.left.1.take());
    }

    /// People did something from the menu.
    fn answer(&mut self, w: Wish, say: Option<Say>, c: &mut Ctx) {
        // Whatever it is, it is to be seen: the sheet is put away.
        self.close();
        self.hush();
        match (w, say) {
            (Wish::Call, Some(say)) => {
                c.bubble.hush();
                let call = Call::new(say, self.last, c, &self.camp);
                self.last = call.words;
                if let Some(mut old) = self.call.replace(call) {
                    old.leaves();
                    self.left.0 = Some(old);
                }
            }
            (Wish::Write(k), _) => {
                if let Some(t) = &mut c.memory.trip {
                    t.marks &= !pond::REPLY;
                }
                // The sheet without a word flies; the others take turns.
                let flies = k as usize == LETTERS.len() - 1 || c.bags.draw("sent", 2, c.rng) == 1;
                self.sent.push(Sent::new(flies, call::side(c, &self.camp).0));
            }
            (Wish::Snack, _) => self.hungry = c.now.unix + c.rng.range(60.0, 120.0) as f64,
            (Wish::Lamp, _) => {
                let all = lines(Say::Lamp);
                self.tell(all[c.rng.below(all.len())].0);
                self.camp.leap();
                if !c.world.hush {
                    c.sound(Sound::Switch, 1.0, 0.25);
                }
            }
            _ => {}
        }
    }

    /// A click on something.
    fn click(&mut self, on: Hold, c: &mut Ctx) {
        match on {
            Hold::Duck => {
                if let Some(call) = &mut self.call {
                    call.caught();
                }
                c.sound(Sound::Ga, 1.15, 0.35);
            }
            Hold::Sheet => self.close(),
            Hold::Thing(t) => {
                self.camp.touch(t);
                match t {
                    Thing::Nest => c.sound(Sound::Rustle, 1.25, 0.25),
                    Thing::Plate => {
                        if c.memory.trip.as_ref().is_some_and(|t| t.marks & pond::BITTEN != 0) {
                            self.tell(Camp::snack_line(c.memory.trips));
                            self.told = true;
                        }
                    }
                    Thing::Lamp => self.camp.leap(),
                    // The seal on it means mail.
                    Thing::Sign => {
                        if let Some(m) = self.camp.news() {
                            self.read(m);
                        }
                    }
                    m => self.read(m),
                }
            }
        }
    }

    /// Holds a sheet up, or puts it away when it is the one people look at.
    fn read(&mut self, m: Thing) {
        let open = self.sheet.as_ref().is_some_and(|s| !s.closing && s.what == m);
        self.next = Some(m).filter(|_| !open);
        self.close();
    }
    fn close(&mut self) {
        if let Some(s) = &mut self.sheet {
            s.closing = true;
        }
    }
    /// What is written on it.
    fn page(m: Thing, trip: &Trip, trips: u32, now: Now) -> Page {
        let nth = |s: Say| {
            let all = lines(s);
            all[trips as usize % all.len()].0
        };
        match m {
            Thing::Letter => {
                // The first of them is for its first trip, and for no other.
                let all = lines(Say::Note);
                let k = if trips <= 1 || all.len() < 2 { 0 } else { 1 + (trips as usize - 2) % (all.len() - 1) };
                Page::Letter(Paper { title: None, text: all[k].0.into(), foot: Some(format!("{} 前一定回。", promise(now, trip.until))) })
            }
            Thing::Postcard => Page::Card(Picture::of(nth(Say::Postcard)), nth(Say::Postcard).into(), [now.month, now.day]),
            Thing::Aunt => Page::Aunt(nth(Say::Aunt).into()),
            _ => {
                let (sent, back) = LETTERS[trip.letter as usize % LETTERS.len()];
                Page::Letter(Paper { title: Some(format!("「{sent}」")), text: back.into(), foot: Some("嘎".into()) })
            }
        }
    }

    /// Mail that is held up, put away, and the next one.
    fn mail(&mut self, c: &mut Ctx) {
        if let Some(s) = &mut self.sheet {
            s.step(c.dt);
            if s.closing && s.shown <= 0.0 {
                self.sheet = None;
            }
        }
        if self.sheet.is_none() {
            if let (Some(m), Some(trip)) = (self.next.take(), &mut c.memory.trip) {
                if let Some(place) = self.camp.place(m) {
                    self.left.1 = self.tale.take().or(self.left.1.take());
                    let seen = match m {
                        Thing::Postcard => pond::CARD,
                        Thing::Aunt => pond::AUNT,
                        Thing::Reply => pond::REPLY,
                        _ => 0,
                    };
                    if trip.marks | seen != trip.marks {
                        trip.marks |= seen;
                        c.asks.push(Ask::Save);
                    }
                    let from = flat(place.transform_point3(Vec3::Y * 0.1));
                    self.sheet = Some(Sheet::new(m, Self::page(m, trip, c.memory.trips, c.now), from));
                    if !c.world.hush {
                        c.sound(Sound::Rustle, 1.5, 0.22);
                    }
                }
            }
        }
        let letter = self.sheet.as_ref().is_some_and(|s| !s.closing && s.what == Thing::Letter);
        self.camp.open = (self.camp.open + if letter { c.dt / 0.5 } else { -c.dt / 0.5 }).clamp(0.0, 1.0);
        self.camp.up = self.sheet.as_ref().map(|s| s.what).filter(|w| *w != Thing::Letter);
        let screen = screen(c);
        let edge = 8.0 * self.camp.inch;
        // (Pixels for 1/96 inch, for all that can be read.)
        let scale = c.area.scale.max(self.camp.inch * c.unit);
        if let Some(s) = &mut self.sheet {
            // Beside the sign, above what lies in front of the nest, and all of it on the screen.
            s.half = s.size(scale) * 0.5 / c.unit;
            let x = self.camp.beside() + 0.04 + s.half.x;
            let y = self.camp.shift.y + 0.60 + s.half.y;
            s.mid = Vec2::new(x.max(s.half.x + edge - screen.left).min(screen.right - s.half.x - edge), y.min(screen.up - s.half.y - edge));
            if c.means == Means::Touch {
                s.mid = clear(&self.camp, &screen, s.mid, s.half);
            }
        }
        if let Some(t) = &mut self.tale {
            t.half = 0.5 * text::measure(t.words, (TALE * scale).round()).x / c.unit;
            let half = t.half + RIM.x * self.camp.inch;
            // (The smaller it all is, the larger is the sign beside it.)
            t.at = self.camp.shift + Vec2::new(0.15, 1.38);
            t.at.y = t.at.y.max(self.camp.post() + RIM.y * self.camp.inch);
            t.at.x = t.at.x.max(half - screen.left).min(screen.right - half);
            if c.means == Means::Touch {
                t.at = clear(&self.camp, &screen, t.at, Vec2::new(half, RIM.y * self.camp.inch));
            }
        }
    }

    /// Somebody comes for the food when nobody looks.
    fn eat(&mut self, c: &mut Ctx) {
        let now = c.now.unix;
        let Some(trip) = &mut c.memory.trip else { return };
        if !trip.snack {
            return;
        }
        let plate = self.camp.place(Thing::Plate).map(|p| flat(p.transform_point3(Vec3::ZERO)));
        let far = c.hand.pointer.zip(plate).map_or(f32::MAX, |(p, at)| (Vec2::new(p.x - c.spot.x, c.spot.y - p.y) / c.unit).distance(at));
        if trip.marks & pond::BITTEN == 0 {
            // A clock that was set back must not keep it hungry for ever; after a new start it does not wait long.
            if self.hungry == 0.0 || self.hungry > now + 120.0 {
                self.hungry = now + 20.0;
            }
            if now >= self.hungry && far > 3.0 {
                trip.marks |= pond::BITTEN;
                c.asks.push(Ask::Save);
            }
        } else if far < 0.75 && !self.told && self.sheet.is_none() && self.call.is_none() && self.tale.is_none() {
            self.told = true;
            self.tell(Camp::snack_line(c.memory.trips));
        }
    }

    /// Now and then something small happens by itself.
    fn live(&mut self, c: &mut Ctx) {
        let now = c.now.unix;
        if self.due == 0.0 || self.due > now + 90.0 {
            self.due = now + c.rng.range(9.0, 20.0) as f64;
        }
        if self.visit.as_mut().is_some_and(|v| !v.step(c.dt)) {
            self.visit = None;
        }
        if now < self.due || self.visit.is_some() || self.call.is_some() || self.sheet.is_some() || c.world.quiet > 1800.0 {
            return;
        }
        self.due = now + c.rng.range(20.0, 60.0) as f64;
        let bug = if self.camp.dark > 0.5 { Guest::Firefly } else { Guest::Ladybird };
        let mut may = vec![Guest::Leaf, bug];
        if self.camp.has(Thing::Lamp) {
            may.push(Guest::Flame);
        }
        let who = may[c.bags.draw("guest", may.len(), c.rng)];
        if who == Guest::Flame {
            self.camp.leap();
        }
        self.visit = Some(Visit::new(who, c.rng.sign(), c.rng.unit()));
    }

    /// Fingers: a click on something, or the whole camp is carried away by it.
    fn hands(&mut self, c: &mut Ctx) {
        for t in c.touches {
            match *t {
                Touch::Pond(w, say) => self.answer(w, say, c),
                Touch::Down(at) => self.held = self.under(at, false).map(|h| (h, at, false)),
                Touch::Move(at) => {
                    let Some((_, from, carried)) = &mut self.held else { continue };
                    *carried |= at.distance(*from) > SLIP;
                    if *carried {
                        *c.walk = Vec2::new(at.x - from.x, from.y - at.y);
                    }
                }
                Touch::Up(_) => match self.held.take() {
                    Some((_, _, true)) => *c.home = c.spot,
                    Some((h, _, false)) => self.click(h, c),
                    None => {}
                },
                _ => {}
            }
        }
    }
    /// What a finger lands on; `duck`: there is a part of the duck.
    fn under(&self, at: Vec2, duck: bool) -> Option<Hold> {
        if self.sheet.as_ref().is_some_and(|s| s.holds(at)) {
            return Some(Hold::Sheet);
        }
        if duck || self.call.as_ref().is_some_and(|c| c.duck() && (at.x - c.bank()).abs() < 0.8 && at.y > 0.0) {
            return Some(Hold::Duck);
        }
        self.camp.at(at).map(Hold::Thing)
    }
}

/// How far the screen goes on to each side of the spot (duck units).
fn screen(c: &Ctx) -> Room {
    let (a, s) = (c.area, c.spot);
    Room { left: (s.x - a.x) / c.unit, right: (a.x + a.w - s.x) / c.unit, up: (s.y - a.y) / c.unit, down: (a.y + a.h - s.y) / c.unit }
}

/// On a page that is played with fingers the button for the menu floats beside the nest meanwhile (`beside` in site/page.js),
/// and whoever has read something wants to answer it: no sheet may lie there, and no words. Where its middle can be instead, as
/// near to `mid` as that goes: on the left of the button, on its right, above it or below it, wherever there is room for all of it.
fn clear(camp: &Camp, screen: &Room, mid: Vec2, half: Vec2) -> Vec2 {
    // The button has 44 pixels, however small the page draws all this. How small, nobody knows here: a pixel is this many
    // duck units at most.
    let px = (camp.inch / 0.7).max(1.0 / 75.0);
    let x = (camp.shift.x + 1.10).min(screen.right - 30.0 * px);
    let low = (camp.shift.y + 0.72).min(screen.up - 56.0 * px);
    if (mid.x - x).abs() >= 27.0 * px + half.x || mid.y - half.y >= low + 54.0 * px || mid.y + half.y <= low {
        return mid;
    }
    let places = [
        Vec2::new(mid.x.min(x - 27.0 * px - half.x), mid.y),
        Vec2::new(mid.x.max(x + 27.0 * px + half.x), mid.y),
        Vec2::new(mid.x, mid.y.max(low + 54.0 * px + half.y)),
        Vec2::new(mid.x, mid.y.min(low - half.y)),
    ];
    let fits = |p: &Vec2| p.x - half.x > -screen.left && p.x + half.x < screen.right && p.y + half.y < screen.up && p.y - half.y > -screen.down;
    places.into_iter().find(fits).unwrap_or(mid)
}

/// The hour it will be back at the latest, up to the next five minutes: "15:30".
fn promise(now: Now, until: f64) -> String {
    // Its clock moves in whole minutes: count from where this one began.
    let mins = ((until - now.unix + now.unix.rem_euclid(60.0)) / 60.0).ceil().max(0.0) as u32 + now.minutes();
    let at = now.later((mins.div_ceil(5) * 5 - now.minutes()) as f64 * 60.0);
    format!("{}:{:02}", at.hour, at.minute)
}

impl Act for Away {
    fn name(&self) -> &'static str {
        "away"
    }
    fn busy(&self) -> bool {
        true
    }
    fn firm(&self) -> bool {
        true
    }
    fn shows_duck(&self) -> bool {
        self.left.0.iter().chain(&self.call).any(|c| c.duck())
    }
    fn casts(&self) -> bool {
        false
    }
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        self.under(at, on.is_some()).is_some()
    }
    fn daylight(&self) -> f32 {
        self.camp.light()
    }
    fn room(&self) -> Room {
        self.room
    }
    fn crown(&self, p: &Pose) -> f32 {
        self.call.as_ref().map_or(2.05 + p.at.y, |c| c.crown(&self.camp))
    }
    fn voice(&self) -> f32 {
        self.call.as_ref().map_or(0.0, |c| c.voice())
    }
    fn pace(&self) -> f32 {
        let quick = self.sheet.as_ref().is_some_and(|s| s.lively()) || self.held.is_some() || !self.sent.is_empty() || self.left.0.is_some() || self.left.1.is_some() || self.call.as_ref().is_some_and(|c| c.lively());
        let soft = self.camp.lively() || self.tale.as_ref().is_some_and(|t| t.t < 0.4 || t.len - t.t < 0.7) || (self.camp.open > 0.0 && self.camp.open < 1.0);
        if quick { 60.0 } else if soft { 30.0 } else { self.visit.as_ref().map_or(4.0, |v| v.pace()) }
    }

    fn step(&mut self, c: &mut Ctx) -> Flow {
        let home = c.memory.trip.as_ref().is_none_or(|t| t.left(c.now.unix) <= 0.0);
        if home {
            // First what has begun comes to its end, and the open sheet is folded. The nest stays: that is where it
            // comes home to.
            self.close();
            self.waits += c.dt;
            let begun = self.tale.is_some() || self.call.is_some() || !self.sent.is_empty() || self.held.is_some() || self.left.0.is_some() || self.left.1.is_some();
            if c.memory.trip.is_none() || self.sheet.is_none() && (!begun || self.waits > PATIENCE) {
                *c.home = c.spot;
                return Flow::Then(Box::new(Back::with(std::mem::replace(&mut self.camp, Camp::new()))));
            }
        }
        // Nobody sees it breathe and look around: that is not worth a single picture.
        if !self.shows_duck() {
            (c.pose.life, c.pose.curious) = (0.0, 0.0);
        }
        self.camp.step(c, 0.0);
        self.hands(c);
        self.mail(c);
        self.eat(c);
        self.live(c);
        if let Some(mut call) = self.left.0.take() {
            self.left.0 = call.step(c, &mut self.camp).then_some(call);
        }
        if let Some(mut call) = self.call.take() {
            let tale = call.tale().is_some();
            let goes_on = call.step(c, &mut self.camp);
            if !tale && call.tale().is_some() {
                self.tell(call.words);
            }
            self.call = goes_on.then_some(call);
        }
        for s in &mut self.sent {
            s.t += c.dt;
            if !c.world.hush {
                if s.folds(c.dt) {
                    c.sound(Sound::Rustle, 1.6, 0.25);
                }
                if s.dips(c.dt) {
                    c.sound(Sound::Pop, 0.75, 0.16);
                }
            }
        }
        self.sent.retain(|s| !s.over());
        if let Some(t) = &mut self.tale {
            t.t += c.dt;
            self.tale = self.tale.take().filter(|t| t.t < t.len);
        }
        if let Some(t) = &mut self.left.1 {
            t.stays -= c.dt / GOES;
            self.left.1 = self.left.1.take().filter(|t| t.stays > 0.0);
        }
        self.room = roomy(self.camp.room());
        let mut grow = |r: Room| self.room = Room { left: self.room.left.max(r.left), right: self.room.right.max(r.right), up: self.room.up.max(r.up), down: self.room.down.max(r.down) };
        for call in self.left.0.iter().chain(&self.call) {
            grow(call.room(&self.camp));
        }
        if !self.sent.is_empty() {
            grow(roomy(self.camp.round(2.7, 2.2)));
        }
        if let Some(s) = &self.sheet {
            // It swings a little too far when it opens.
            let more = 26.0 * self.camp.inch;
            grow(roomy(Room { left: s.half.x - s.mid.x + more, right: s.half.x + s.mid.x + more, up: s.half.y + s.mid.y + more, down: s.half.y - s.mid.y + more }));
        }
        for t in self.left.1.iter().chain(&self.tale) {
            let half = t.half + RIM.x * self.camp.inch;
            grow(roomy(Room { left: half - t.at.x, right: half + t.at.x, up: t.at.y + RIM.y * self.camp.inch, down: 0.0 }));
        }
        Flow::Stay
    }

    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.camp.props(rig, cam);
        for c in self.left.0.iter().chain(&self.call) {
            c.props(&self.camp, rig, cam);
        }
        for s in &self.sent {
            s.props(&self.camp, rig, cam);
        }
        if let Some(v) = &self.visit {
            v.props(&self.camp, rig, cam);
        }
    }
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        self.camp.front(c, cam);
        for call in self.left.0.iter().chain(&self.call) {
            call.front(&self.camp, c, cam);
        }
        if let Some(s) = &self.sheet {
            s.draw(c, cam, self.camp.inch);
        }
        self.camp.covered(c);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        self.camp.air(c, cam);
        for call in self.left.0.iter().chain(&self.call) {
            call.air(&self.camp, c, cam);
        }
        for s in &self.sent {
            s.air(&self.camp, c, cam);
        }
        if let Some(v) = &self.visit {
            v.air(&self.camp, c, cam);
        }
        for t in self.left.1.iter().chain(&self.tale) {
            // Brown letters on a breath of cream: they can be read on a page that is full of black ones, and on any wallpaper.
            let a = hold(t.t, t.len, 0.35, 0.6) * t.stays;
            let (mid, inch) = (Vec2::new(cam.x + t.at.x * cam.unit, cam.y - t.at.y * cam.unit).round(), self.camp.inch * cam.unit);
            let size = (TALE * inch).round();
            let half = 0.5 * text::measure(t.words, size).x;
            mist(c, mid, Vec2::new(half, 0.0) + RIM * inch, 4.0 * inch, 0.95 * a);
            text::write(c, mid - Vec2::X * half, size, ink(0x5A3617, a), t.words);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_the_hour_it_promises() {
        let day = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
        for k in 0..2000 {
            // Any second of the day, and a way home of up to an hour.
            let gone = k as f64 * 43.3;
            let now = Now { unix: day.unix + gone, ..day.later((gone / 60.0).floor() * 60.0) };
            let left = (k * 7 % 3600) as f64;
            let words = promise(now, now.unix + left);
            let (h, m) = words.split_once(':').unwrap();
            let said = h.parse::<f64>().unwrap() * 60.0 + m.parse::<f64>().unwrap();
            let home = 540.0 + (gone + left) / 60.0;
            let spare = (said - home).rem_euclid(1440.0);
            assert!(m.len() == 2 && said % 5.0 == 0.0 && spare < 5.0, "it is {}:{:02}, home in {left} s, and it says {words}", now.hour, now.minute);
        }
    }

    #[test]
    fn its_first_letter_is_for_its_first_trip_only() {
        let trip = Trip::new(1.8e9, false);
        let note = |trips: u32| match Away::page(Thing::Letter, &trip, trips, Now::default()) {
            Page::Letter(p) => p.text,
            p => panic!("{p:?}"),
        };
        let all: Vec<String> = lines(Say::Note).iter().map(|l| l.0.to_string()).collect();
        assert_eq!(note(1), all[0]);
        let later: Vec<String> = (2..2 + all.len() as u32 - 1).map(note).collect();
        assert_eq!(later, all[1..]);
        assert_eq!(note(1 + all.len() as u32), all[1]);
    }

    #[test]
    fn no_two_postcards_look_the_same() {
        let mut all = Vec::new();
        for l in lines(Say::Postcard) {
            let p = Picture::of(l.0);
            assert!(!all.contains(&p), "a second card with {p:?}: {}", l.0);
            all.push(p);
        }
    }
}
