//! What belongs to the office and is not work: how it lets people wait before it begins, the paper it shows them when it had the day off,
//! what is left on its forehead, what it finds on the day after; and how it works beside people who work themselves.
use super::super::beside::Beside;
use super::super::mark::{Mark, Near};
use super::super::tale;
use super::*;
use std::cell::RefCell;

/// The little plate at its table, and the letters on it.
pub const PLATE: Vec2 = vec2(0.46, 0.24);
pub const RANK: f32 = 0.15;
/// Where that hangs, in the axes of the table.
pub const HANGS: Vec3 = vec3(0.0, 0.205, HALF.y + 0.015);
/// The one it hangs out before it opens.
const DOOR: Vec2 = vec2(0.86, 0.38);
const DOORS: f32 = 0.24;

/// Says one of the lines of this deed for that occasion.
#[optimize(size)]
fn tell(c: &mut Ctx, occasion: &str) {
    if let Some(k) = super::super::find("work") {
        super::super::says(c, k, occasion, 0);
    }
}
#[optimize(size)]
fn middled(size: Vec2) -> Board {
    Board::new(size, -0.5 * size.y, Stuff::Paper)
}

/// The stalk of the leaf, from its middle down into a wing.
#[optimize(size)]
pub fn stem(rig: &mut Rig, from: Vec3, to: Vec3, cam: &Cam) {
    thread_local!(static MADE: Mesh = Mesh::tube(&[Vec3::ZERO, Vec3::Y * 0.5, Vec3::Y], &|_| 0.024, 7, &|_| hex(0x7FB08A)));
    let way = from - to;
    let place = Affine3A::from_scale_rotation_translation(vec3(1.0, way.length() + 0.16, 1.0), Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)), to - way.normalize_or(Vec3::Y) * 0.16);
    MADE.with(|m| rig.add(m, &place, Paint::GENTLE, cam));
}

// ---- before ----

#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// It is closed. No, it is open. It is closed.
    Closed,
    /// The table cannot get through: something is in its way.
    Jam,
    /// There has to be a meeting first.
    Meets,
}

pub struct Balks {
    way: Way,
    door: Board,
    /// What it is, on the plate at its table (as in `Work`).
    rank: (Board, usize),
    plate: Thing,
    table: Thing,
    reach: [Reach; 2],
    size: f32,
    gone: f32,
}

impl Balks {
    #[optimize(size)]
    pub fn new(way: Way) -> Self {
        Balks { way, door: middled(DOOR), rank: (middled(PLATE), 0), plate: Thing::NONE, table: Thing::NONE, reach: Default::default(), size: 1.0, gone: 0.0 }
    }
    /// It turns the plate to where it says that nobody is in. That turns back by itself. Three times; then it knows that it has lost.
    #[optimize(size)]
    fn closed(&mut self, c: &mut Ctx) {
        let t = c.t;
        // Half turns: by itself, and back with a slap.
        let own = [0.62, 1.22, 1.80];
        let slaps = [0.98, 1.56];
        let turn = |at: f32| back_out(part(at, at + 0.20, t));
        let half = own.iter().map(|a| turn(*a)).sum::<f32>() + slaps.iter().map(|a| turn(*a)).sum::<f32>();
        let there = back_out(part(0.02, 0.24, t)) * (1.0 - smooth(2.36, 2.54, t));
        self.plate = Thing::new(vec3(0.0, 0.72 + 0.012 * osc(t, 1.2), 1.04), turned(PI * half, 0.0, 0.03 * osc(t, 0.9))).sized(there);
        let hits: f32 = slaps.iter().map(|a| hold(t - a + 0.12, 0.30, 0.10, 0.12)).sum();
        self.reach[0] = Reach { to: vec3(0.46 - 0.24 * hits, 0.76, 1.06), along: vec3(-0.5, 0.5, 0.75), out: vec3(1.0, 0.1, 0.3), round: 0.0, grip: hits.max(hold(t, 0.62, 0.14, 0.14)) };
        self.reach[1] = Reach { to: vec3(-0.46, 0.76, 1.03), along: vec3(0.5, 0.5, 0.75), out: vec3(-1.0, 0.1, 0.3), round: 0.0, grip: hold(t, 0.62, 0.14, 0.14) };
        let p = &mut *c.pose;
        face(p, &mien::SMUG, 0.0, 0.1, hold(t, 0.70, 0.10, 0.08));
        for a in own {
            face(p, &mien::SURPRISED, 0.0, -0.85, hold(t - a - 0.04, 0.32, 0.05, 0.08));
        }
        face(p, &mien::HUFFY, 0.0, -0.80, hits);
        mien::MONDAY.on(p, smooth(2.04, 2.16, t));
        p.head.x -= 0.14 * hold(t - 0.62, 1.40, 0.12, 0.12);
        p.squash += 0.04 * hold(t, 0.30, 0.06, 0.12) - 0.08 * smooth(2.10, 2.34, t);
        for a in own {
            if c.at(a) {
                c.sound(Sound::Switch, 1.1, 0.45);
            }
        }
        for a in slaps {
            if c.at(a) {
                c.sound(Sound::Tick, 0.8, 0.6);
            }
        }
        if c.at(2.12) {
            c.sound(Sound::Sigh, 1.0, 0.5);
        }
    }
    /// It would come, but the table is stuck. Twice. What on? On that.
    #[optimize(size)]
    fn jam(&mut self, c: &mut Ctx) {
        let t = c.t;
        let side = if c.free(1.0) < REACHES && c.free(-1.0) >= REACHES { -1.0 } else { 1.0 };
        let i = (side < 0.0) as usize;
        self.rank.1 = super::super::find("work").map_or(0, |k| rank(c.memory.deeds[k].step));
        let hits = [0.56, 1.10];
        let runs: f32 = hits.iter().map(|h| hold(t - h + 0.24, 0.40, 0.24, 0.16)).sum();
        // And then it takes a run-up: from there it comes trotting in (`Work::comes`).
        let back = smooth(2.02, 2.36, t);
        let bumps: f32 = hits.iter().map(|h| hold(t - h, 0.22, 0.02, 0.18)).sum();
        self.table = Thing {
            at: vec3(side * (1.34 - 0.16 * runs + 0.04 * bumps - 0.05 * back), 0.05 * bumps, 1.02),
            turn: turned(0.0, 0.0, side * 0.10 * bumps),
            size: lerp(back_out(part(0.0, 0.20, t)) * 0.86, 0.34, back),
        };
        let lifts = smooth(1.90, 2.06, t);
        let sees = smooth(1.38, 1.50, t);
        let p = &mut *c.pose;
        let f = &mut p.foot[i];
        let out = smooth(0.02, 0.20, t) * (1.0 - smooth(2.14, 2.34, t));
        f.at += vec3(0.24 * side, 0.20 * hold(t - 1.90, 0.46, 0.10, 0.16), 0.52) * out;
        f.yaw += 0.35 * out;
        p.hips.x += 0.02 * osc(t, 9.0) * bumps;
        face(p, &mien::CALM, 0.0, 0.0, 1.0);
        face(p, &mien::HUFFY, 0.8 * side, -0.3, hold(t - 0.18, 1.18, 0.10, 0.10));
        p.head += vec3(0.0, 0.30 * side, 0.0) * hold(t - 0.18, 1.18, 0.14, 0.14);
        // It follows the way with its eyes: the leg of the table, then its own.
        face(p, &mien::SURPRISED, 0.5 * side, -1.0, sees * (1.0 - lifts));
        p.head += vec3(-0.26, 0.22 * side, 0.0) * sees * (1.0 - lifts);
        face(p, &mien::SHY, -0.7 * side, 0.4, lifts);
        p.squash += 0.05 * hold(t, 0.28, 0.06, 0.12);
        if c.at(0.34) {
            tell(c, "jam");
        }
        for h in hits {
            if c.at(h) {
                c.sound(Sound::Thud, 1.2, 0.5);
                c.sound(Sound::DuangFoot, 1.0, 0.35);
                c.fx.pop(Bit::Puff, vec2(0.72 * side, 0.06), c.rng);
            }
        }
        if c.at(2.10) {
            c.sound(Sound::Slide, 1.4, 0.35);
        }
    }
    /// It, and it. One of them has a point; so has the other one. A slap on the table, which is its belly: that was the meeting.
    #[optimize(size)]
    fn meets(&mut self, c: &mut Ctx) {
        let t = c.t;
        let (one, two, three) = (hold(t - 0.12, 0.66, 0.12, 0.10), hold(t - 0.78, 0.62, 0.12, 0.10), hold(t - 1.38, 0.44, 0.12, 0.10));
        let p = &mut *c.pose;
        face(p, &mien::KEEN, 0.9, 0.0, one);
        face(p, &mien::SMUG, -0.9, 0.1, two);
        face(p, &mien::KEEN, 0.9, 0.0, three);
        let nods = 0.17 * (bump(part(0.36, 0.52, t)) + bump(part(0.56, 0.72, t)) + bump(part(1.02, 1.18, t)) + bump(part(1.22, 1.38, t)) + bump(part(1.54, 1.74, t)));
        p.head += vec3(-nods, 0.62 * (one + three - two), 0.05 * (one + three - two));
        p.yaw += 0.16 * (one + three - two);
        // It talks with whichever wing is on that side.
        p.wing[0].raise += 0.55 * one + 0.4 * three;
        p.wing[0].swing += 0.4 * one;
        p.wing[1].raise += 0.55 * two;
        p.wing[1].swing += 0.4 * two;
        p.beak = p.beak.max(0.30 * (osc(t, 4.0).abs() * (one + two)).min(1.0));
        let slap = hold(t - 1.92, 0.26, 0.09, 0.12);
        self.reach = [1.0f32, -1.0].map(|m| Reach { to: vec3(0.26 * m, 0.80, 0.93), along: vec3(-0.7 * m, -0.2, 0.7), out: vec3(0.2 * m, 0.8, 0.6), round: 0.0, grip: slap });
        face(p, &mien::HAPPY, 0.0, 0.1, smooth(1.90, 2.0, t));
        p.squash -= 0.06 * hold(t - 2.0, 0.22, 0.03, 0.16);
        if c.at(0.24) {
            tell(c, "meets");
        }
        for (at, pitch) in [(0.30, 1.25), (0.92, 0.80), (1.50, 1.30)] {
            if c.at(at) {
                c.sound(Sound::Ga, pitch, 0.35);
            }
        }
        if c.at(2.01) {
            c.sound(Sound::Thud, 1.0, 0.5);
            c.sound(Sound::DuangBelly, 1.0, 0.6);
            c.soft.kick(Node::Belly, vec3(0.0, -1.2, -1.2));
        }
    }
}

impl Act for Balks {
    #[optimize(size)]
    fn name(&self) -> &'static str {
        "work.balks"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let long = match self.way {
            Way::Closed => {
                self.closed(c);
                2.60
            }
            Way::Jam => {
                self.jam(c);
                2.40
            }
            Way::Meets => {
                self.meets(c);
                2.40
            }
        };
        if c.t > long { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn wants(&self, at: Vec2, _on: Option<Region>) -> bool {
        // (Only the table that stands beside it. Whoever presses on what it holds before its belly has hold of the duck, and that tells it
        // the same: they have waited long enough.)
        self.table.size > 0.3 && ((at - seen(self.table.at + Vec3::Y * 0.25)) / vec2(0.80, 0.30)).abs().max_element() < 1.0
    }
    #[optimize(size)]
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        // The table may stand further out than anything else does.
        if self.way == Way::Jam { Room { left: 2.15, right: 2.15, up: 2.30, down: 0.40 } } else { Room { left: 1.45, right: 1.50, up: 2.30, down: 0.40 } }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.size = self.size.min(1.0 - smooth(0.0, 0.16, self.gone));
        self.gone < 0.16
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.table.there() {
            let place = self.table.sized(self.table.size * self.size).place();
            desk::table(rig, &place, cam);
            self.rank.0.draw(rig, &(place * Affine3A::from_translation(HANGS)), Side::Words(RANKS[self.rank.1], RANK), Side::Bare, cam);
        }
        if self.plate.there() {
            self.door.draw(rig, &self.plate.sized(self.plate.size * self.size).place(), Side::Words("休息中", DOORS), Side::Words("营业中", DOORS), cam);
        }
    }
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        let k = self.table.size * self.size;
        if k > 0.05 {
            shade(c, body, cam.at(vec3(self.table.at.x, 0.0, self.table.at.z)), vec2(0.92, 0.15) * k * cam.unit, 0.30 * k);
        }
    }
}

/// People want something of it for which it has a paper, and that has a stamp on it: they have put it there themselves. (Once; balk.rs.)
pub struct Excuse {
    words: String,
    board: Board,
    strip: Thing,
    reach: [Reach; 2],
    size: f32,
    gone: f32,
}

impl Excuse {
    /// 0: it need not wash; 1: it need not lift anything.
    #[optimize(size)]
    pub fn new(k: usize) -> Self {
        // (As behind `ends::GIFT`.)
        let words = format!("{}      ", DECK[LEAVE[k.min(1)]].0);
        Excuse { words, board: middled(STRIP), strip: Thing::NONE, reach: Default::default(), size: 1.0, gone: 0.0 }
    }
}

impl Act for Excuse {
    #[optimize(size)]
    fn name(&self) -> &'static str {
        "work.excuse"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        // Out from under its wing, before its belly; and closer: have they seen the stamp?
        let up = back_out(part(0.10, 0.38, t));
        let away = smooth(2.12, 2.36, t);
        let closer = hold(t - 0.95, 0.75, 0.12, 0.16);
        let from = Thing::new(vec3(-0.72, 0.62, 0.20), turned(1.8, 0.0, 0.4)).sized(0.3);
        let shows = Thing::new(vec3(0.0, 0.76 + 0.03 * closer, 1.02 + 0.10 * closer), turned(0.0, -0.10, -0.03));
        self.strip = from.mix(&shows, up).mix(&from, away);
        // (Around its belly, and not through it.)
        self.strip.at += vec3(-0.10, 0.0, 0.34) * bump(away);
        if t < 0.10 || away >= 1.0 {
            self.strip.size = 0.0;
        }
        self.reach = grips(&self.strip, [smooth(0.20, 0.40, t) * (1.0 - away); 2]);
        let p = &mut *c.pose;
        face(p, &mien::SMUG, 0.0, 0.1, hold(t, 1.75, 0.12, 0.10));
        p.head += vec3(0.12, 0.0, 0.07 * osc(t, 0.8)) * hold(t - 0.2, 1.5, 0.15, 0.15);
        p.head.x -= 0.14 * (bump(part(0.96, 1.14, t)) + bump(part(1.20, 1.38, t)));
        // One look at what it says there, and it knows how that goes on.
        mien::RESIGNED.on(p, smooth(1.80, 1.92, t));
        p.squash += 0.04 * hold(t, 0.30, 0.06, 0.12) - 0.07 * smooth(1.84, 2.04, t);
        if c.at(0.14) {
            c.sound(Sound::Rustle, 1.1, 0.5);
        }
        if c.at(0.42) {
            tell(c, "paper");
            c.sound(Sound::Ga, 1.05, 0.45);
        }
        if c.at(1.86) {
            c.sound(Sound::Sigh, 1.1, 0.4);
        }
        if t > 2.45 { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        Room { left: 1.45, right: 1.45, up: 2.30, down: 0.40 }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.size = 1.0 - smooth(0.0, 0.16, self.gone);
        self.gone < 0.16
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.strip.there() {
            let place = self.strip.sized(self.strip.size * self.size).place();
            self.board.draw(rig, &place, Side::Words(&self.words, SIGNED), Side::Bare, cam);
            print(rig, &(place * Affine3A::from_translation(Vec3::Z * FRONT)), SIGNS, 0.12, 1.0, 0xFFF6E2, cam);
        }
    }
}

// ---- afterwards ----

/// What is left on it: on its forehead it says that it is approved. It does not wash that off; whoever rubs it twice has rubbed it out.
#[derive(Default)]
pub struct Approved {
    ink: RefCell<Option<Ink>>,
    /// Seconds they have rubbed it.
    rubbed: f32,
    was: f32,
    /// How red it is in the face.
    blush: f32,
}
/// So long it takes: two strokes to and fro.
const RUBS: f32 = 0.9;

impl Mark for Approved {
    #[optimize(size)]
    fn step(&mut self, n: &mut Near) -> bool {
        self.blush = n.pose.flush;
        let rubbed = n.hold.filter(|h| matches!(h.region, Region::Head | Region::Tuft) && !h.lifted).map_or(0.0, |h| h.rubbed);
        // (It counts from nothing again whenever they take hold of it.)
        self.rubbed += (rubbed - self.was).max(0.0);
        self.was = rubbed;
        self.rubbed < RUBS
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let mut ink = self.ink.borrow_mut();
        let ink = ink.get_or_insert_with(|| Ink::stamp(rig, &Spot::FOREHEAD, 0.0));
        let left = (1.0 - 0.75 * self.rubbed / RUBS) * on.min(1.0);
        // (When it gets hot under its skin that goes red, too.)
        let pen = Pen { fresh: left, wide: ink::STAMP.wide * (1.0 + 0.10 * self.blush), ..Spot::FOREHEAD.pen() };
        ink.show(rig, cam, &pen, &|_, _| Vec2::ZERO);
    }
}

/// The day after: something is stuck under its tail. A paper. It reads that, puts it back, and says what is to be said about it.
#[derive(Default)]
pub struct Yesterday {
    board: Option<Board>,
    strip: Option<Thing>,
    reach: [Reach; 2],
    gone: f32,
}

impl Act for Yesterday {
    #[optimize(size)]
    fn name(&self) -> &'static str {
        "work.yesterday"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.board.get_or_insert_with(|| middled(STRIP));
        let t = c.t;
        let feels = hold(t - 0.05, 0.55, 0.16, 0.14);
        let up = back_out(part(0.52, 0.84, t));
        let away = smooth(2.38, 2.64, t);
        let from = Thing::new(vec3(0.62, 0.42, -0.62), turned(2.2, 0.0, -0.5)).sized(0.30);
        let reads = Thing::new(vec3(0.06, 0.78, 1.04), turned(-0.08, -0.24, 0.05)).sized(0.92);
        let mut strip = from.mix(&reads, up).mix(&from, away);
        // (Around its side, and not through it.)
        strip.at += vec3(0.24, 0.0, 0.12) * bump(away);
        if t < 0.52 || away >= 1.0 {
            strip.size = 0.0;
        }
        self.strip = Some(strip);
        self.reach = grips(&strip, [smooth(0.62, 0.84, t) * (1.0 - away), 0.0]);
        let p = &mut *c.pose;
        p.curious = 0.0;
        face(p, &mien::SURPRISED, 0.8, -0.5, feels);
        p.head += vec3(-0.05, 0.50, 0.0) * feels;
        p.wing[0].swing -= 0.9 * feels;
        p.wing[0].raise += 0.3 * feels;
        p.tail.x += 0.7 * osc(t, 4.0) * feels;
        // Every word of it.
        face(p, &mien::CURIOUS, -0.5 + 1.0 * part(0.95, 1.55, t), -0.85, hold(t - 0.80, 0.95, 0.10, 0.10));
        p.head.x -= 0.14 * hold(t - 0.80, 0.95, 0.14, 0.14);
        face(p, &mien::SMUG, 0.0, 0.05, smooth(1.72, 1.84, t));
        p.head.x -= 0.12 * bump(part(1.76, 1.98, t));
        if c.at(0.56) {
            c.sound(Sound::Rustle, 1.2, 0.4);
        }
        if c.at(1.36) {
            tale::tell(c, "work");
        }
        if t > 2.95 { Flow::Done } else { Flow::Stay }
    }
    #[optimize(size)]
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        Room { left: 1.45, right: 1.45, up: 2.30, down: 0.40 }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        let left = 1.0 - smooth(0.0, 0.25, self.gone);
        if let Some(s) = &mut self.strip {
            s.size = s.size.min(left);
        }
        self.gone < 0.25
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if let (Some(b), Some(s)) = (&self.board, self.strip.filter(Thing::there)) {
            b.draw(rig, &s.place(), Side::Words(NOTE, SIZE), Side::Bare, cam);
            print(rig, &paper(&s), vec2(0.42, -0.08), -0.10, 1.0, 0xFFF6E2, cam);
        }
    }
}

// ---- beside people who work ----

/// So much smaller everything is then: it is not to be in anybody's way.
const SMALL: f32 = 0.70;
/// From one stamp to the next (seconds).
const EVERY: f32 = 8.6;

/// They are at work, and so is it. Every now and then: a stamp. They stop, and up go its feet. They go on: it has never done anything
/// else. There is not a sound of that.
#[derive(Default)]
pub struct Busy {
    beside: Beside,
    board: Option<Board>,
    t: f32,
    there: f32,
    /// How far its feet are up, and how much of a hurry it is in to get them down.
    up: f32,
    rush: f32,
    strip: Option<Thing>,
    stamp: Option<Thing>,
    flat: f32,
    printed: bool,
    askew: f32,
    reach: [Reach; 2],
    gone: f32,
}

impl Act for Busy {
    #[optimize(size)]
    fn name(&self) -> &'static str {
        "work.along"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        self.board.get_or_insert_with(|| middled(STRIP));
        let goes = self.beside.step(c);
        let (was, t) = (self.t, self.beside.t());
        self.t = t;
        let up = self.beside.up();
        // Caught: down with them, and quick.
        if up < self.up - 0.004 && self.up > 0.5 && self.rush <= 0.0 {
            self.rush = 0.9;
        }
        self.rush = (self.rush - c.dt).max(0.0);
        self.up = up;
        let feet = if self.rush > 0.0 { up * smooth(0.55, 0.85, self.rush) } else { up };
        self.there = smooth(0.0, 0.45, t.max(up)) * self.beside.there();
        let k = self.there;
        // Where it is in its round: it reads, it lifts the stamp, tock; and the next one.
        let u = t % EVERY;
        const TOCK: f32 = 6.4;
        let lifts = hold(u - TOCK + 0.55, 0.62, 0.34, 0.08);
        let down = hold(u - TOCK + 0.06, 0.24, 0.06, 0.12);
        self.printed = u >= TOCK && u < EVERY - 0.5;
        if was % EVERY < TOCK && u >= TOCK {
            self.askew = c.rng.range(-0.14, 0.14);
            c.soft.bounce(-0.4);
        }
        let turns = smooth(EVERY - 0.55, EVERY - 0.10, u);
        let top = TOP * SMALL;
        let stands = Thing::new(vec3(0.0, top + 0.155 + 0.05 * bump(turns), 1.06), turned(2.0 * PI * turns, LEANS, 0.0)).sized(0.70 * k);
        self.strip = Some(stands);
        let rests = Thing::new(vec3(0.44, top, 1.00), turned(0.0, 0.0, 0.0));
        let above = Thing::new(vec3(0.24, top + 0.34, 1.26), turned(0.0, 0.55, 0.0));
        let on = Thing::new(paper(&stands).transform_point3(vec3(0.20, -0.02, 0.0)), turned(0.0, 1.05, 0.0));
        let s = rests.mix(&above, lifts).mix(&on, down);
        self.stamp = Some(s.sized(0.70 * k));
        self.flat = 1.0 - 0.18 * hold(u - TOCK, 0.12, 0.01, 0.09);
        let grip = (1.0 - feet) * k;
        self.reach = [
            Reach { to: s.at + s.turn * Vec3::Y * 0.22 + vec3(0.05, 0.0, -0.04), along: vec3(-0.5, 0.1, 0.9), out: vec3(0.6, 0.7, 0.2), round: 0.0, grip: grip * smooth(TOCK - 0.9, TOCK - 0.5, u) * (1.0 - smooth(TOCK + 0.5, TOCK + 0.9, u)) },
            Reach { to: stands.place().transform_point3(vec3(-0.60, 0.0, 0.0)), along: vec3(0.5, 0.3, 0.8), out: vec3(-1.0, 0.2, 0.2), round: 0.0, grip },
        ];
        let p = &mut *c.pose;
        p.curious = 0.0;
        p.hips.y -= 0.07 * k;
        p.squash *= 1.0 - 0.07 * k;
        p.lean.x -= 0.16 * feet;
        for (f, m) in p.foot.iter_mut().zip([1.0f32, -1.0]) {
            f.at += (vec3(0.10 * m, 0.02, 0.34).lerp(vec3(0.30 * m, top, 0.66), feet) + vec3(0.0, 0.10, 0.30) * bump(feet)) * k;
            f.pitch += lerp(0.85, 1.22, feet) * k;
            f.yaw += 0.22 * k;
        }
        let reads = 0.5 * osc(u, 0.31);
        face(p, &mien::KEEN, 0.7 * reads, -0.80, k);
        p.face.tongue = 0.0;
        p.head.x -= 0.10 * k * (1.0 - up);
        // Hm. Yes. That one, too.
        p.head.x -= 0.10 * (bump(part(4.3, 4.6, u)) + bump(part(4.7, 5.0, u))) * (1.0 - up);
        mien::BLISS.on(p, 0.9 * feet);
        face(p, &mien::SMUG, 0.0, 0.1, smooth(0.4, 0.9, feet) * (0.5 + 0.5 * osc(c.t, 0.12)).round());
        face(p, &mien::STARTLED, 0.0, 0.0, hold(0.9 - self.rush, 0.28, 0.04, 0.10) * (self.rush > 0.0) as u8 as f32);
        if goes { Flow::Stay } else { Flow::Done }
    }
    #[optimize(size)]
    fn reach(&self) -> [Reach; 2] {
        self.reach
    }
    #[optimize(size)]
    fn room(&self) -> Room {
        Room { left: 1.10, right: 1.10, up: 2.15, down: 0.40 }
    }
    #[optimize(size)]
    fn pace(&self) -> f32 {
        let u = self.t % EVERY;
        // It only reads, most of the time.
        if self.rush > 0.0 || self.there < 1.0 || (4.2..5.1).contains(&u) || u > 5.7 || self.up > 0.01 && self.up < 0.99 { crate::pace::USUAL } else { 10.0 }
    }
    #[optimize(size)]
    fn pack(&mut self, dt: f32) -> bool {
        self.gone += dt;
        self.there = self.there.min(1.0 - smooth(0.0, 0.25, self.gone));
        for s in [&mut self.strip, &mut self.stamp].into_iter().flatten() {
            s.size = s.size.min(0.70 * self.there);
        }
        self.gone < 0.25
    }
    #[optimize(size)]
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        if self.there < 0.04 {
            return;
        }
        desk::table(rig, &Thing::new(vec3(0.0, 0.0, 0.92), Quat::IDENTITY).sized(SMALL * self.there).place(), cam);
        if let (Some(b), Some(s)) = (&self.board, self.strip.filter(Thing::there)) {
            b.draw(rig, &s.place(), Side::Words("很忙", 0.27), Side::Bare, cam);
            if self.printed {
                print(rig, &paper(&s), vec2(0.38, -0.02), self.askew, 1.0, 0xFFF6E2, cam);
            }
        }
        if let Some(s) = self.stamp.filter(Thing::there) {
            let wide = 1.0 / self.flat.max(0.5).sqrt();
            desk::stamp(rig, &Affine3A::from_scale_rotation_translation(vec3(wide, self.flat.max(0.5), wide) * s.size, s.turn, s.at), cam);
        }
    }
    #[optimize(size)]
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        if self.there > 0.05 {
            shade(c, body, cam.at(vec3(0.0, 0.0, 0.92)), vec2(0.92, 0.15) * SMALL * self.there * cam.unit, 0.30 * self.there);
        }
    }
}
