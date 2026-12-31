//! The pond that friends share on a page of its own (site/tang.html): up to twenty ducks, and somebody in a box who is always there.
//!
//! What everybody sees is made here, from numbers alone: those the server sends (msg.rs, docs/town/池塘.md) go in at `hear`, those for it
//! come out at `tells`. In between nobody sends anything, for the rest can be worked out: where somebody is on its way, when the rope comes
//! round, who gets the corn (plays.rs). What people do here is seen here at once, and the server's word for it only puts it right.
//!
//! The page (crates/web/src/tang.rs) has a small canvas for each of them and moves that about sixty times a second; what is on it is drawn
//! here, one at a time, whoever has waited longest for its pace, and as many as there is time for (`draw`).
use crate::canvas::Canvas;
use crate::memory::Memory;
use crate::pet::Pet;
use crate::raster::Raster;
use crate::rig::Rig;
use crate::synth::{Cue, Sound};
use crate::town::card::{self, Card};
use crate::util::{Now, Rng};
use glam::{vec2, Vec2};
use one::{Aside, One, Part, Pull, Walk};
use plays::{Corn, Rope};
use std::collections::VecDeque;

mod cob;
mod meet;
pub mod msg;
pub mod one;
mod pinch;
pub mod plays;
mod tumble;
pub mod words;

pub const SEATS: usize = 20;
/// Places in the list of what is to be seen: the ducks, the neighbour in its box, the corn.
pub const BOX: usize = SEATS;
pub const CORN: usize = SEATS + 1;
pub const ALL: usize = SEATS + 2;
/// So many triangles along an edge, against our own duck: nobody sees a difference at this size (Rig::of).
const FINE: f32 = 0.6;
/// Where the rope is turned: how far from the far side, and between where and where.
pub const ROPE: [f32; 3] = [4.6, 1.5, 8.5];

/// What people see there of one of `ALL`: is it there (0 to 1), where its feet are on the page, how high it is above that, its size there;
/// what it says (another number for other words; 0: nothing), whether somebody has it by a cheek (bits), what it is (1 duck, 2 box, 3 corn).
pub type Seen = [f32; 9];

/// How the page looks at the pond, in its own pixels: where its far left corner is, a duck unit across, a duck unit towards us.
#[derive(Clone, Copy)]
pub struct View {
    pub left: f32,
    pub top: f32,
    pub unit: f32,
    pub deep: f32,
}

/// What people have under their finger.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Under {
    Ground(Vec2),
    /// Which one, and which cheek is nearer: 0 on the right of the picture, 1 on the left.
    One(usize, usize),
    Corn,
    Rope,
}

struct Hold {
    who: usize,
    side: usize,
    from: Vec2,
    told: Vec2,
    when: f64,
}

pub struct Tang {
    rig: Rig,
    raster: Raster,
    sheet: Canvas,
    rng: Rng,
    /// Who is there, by their number; the last one is the neighbour.
    pub ones: [Option<One>; SEATS + 1],
    me: Option<usize>,
    /// What our own looks like: that is sent first of all.
    pub card: Card,
    pub view: View,
    /// Pixels of a picture to one of the page.
    fine: f32,
    now: f64,
    seed: u32,
    /// The corn; how many bites have been heard; where its middle was, as they pulled at it; and its picture.
    pub corn: Option<Corn>,
    bites: u32,
    held: Vec2,
    pic: cob::Cob,
    /// The rope; and who goes down when, since somebody has caught it (tumble.rs).
    pub rope: Option<Rope>,
    falls: Vec<(usize, f32, f32, bool)>,
    /// When our own leapt last; the rounds it has got over; the last thing that was heard of the rope.
    leapt: f64,
    round: i32,
    hold: Option<Hold>,
    pressed: Option<Vec2>,
    bumped: Vec<(usize, usize, f64)>,
    out: VecDeque<Vec<i32>>,
    cues: Vec<Cue>,
    /// When the last sounds began; and what somebody will say soon.
    heard: Vec<f64>,
    later: Vec<(f64, usize, &'static str)>,
    /// People have done something last at that time; and how near the neighbour has come since then (meet.rs).
    stirred: f64,
    nigh: usize,
    /// Our own has come out of the reeds. It does that only once.
    been: bool,
    /// Which of them are drawn here (`shares`).
    share: [usize; 2],
}

impl Tang {
    /// `kept`: what the duck on people's own page remembers (empty: there is none, and one is made up).
    pub fn new(kept: &str, dice: u64, clock: Now) -> Self {
        crate::props::dress::room(crate::dress::THINGS.len());
        let mut rng = Rng::new(dice);
        let mut home = Pet::with(Rig::of(FINE), dice, clock);
        home.load(kept);
        let card = own(&home.memory, &mut rng);
        Tang {
            rig: home.rig, raster: Raster::new(8, 8), sheet: Canvas::default(), rng, ones: std::array::from_fn(|_| None), me: None, card,
            view: View { left: 0.0, top: 0.0, unit: 60.0, deep: 40.0 }, fine: 1.0, now: 0.0, seed: 0, corn: None, bites: 0, held: Vec2::ZERO,
            pic: Default::default(), rope: None, falls: Vec::new(), leapt: 0.0, round: 0,
            hold: None, pressed: None, bumped: Vec::new(), out: VecDeque::new(), cues: Vec::new(), heard: Vec::new(), later: Vec::new(), stirred: 0.0,
            nigh: 0, been: false, share: [0; 2],
        }
    }
    pub fn me(&self) -> Option<usize> {
        self.me
    }
    /// Whom people have hold of.
    pub fn held(&self) -> Option<usize> {
        self.hold.as_ref().map(|h| h.who)
    }
    pub fn looks(&mut self, view: View, fine: f32) {
        if fine * view.unit != self.fine * self.view.unit {
            self.ones.iter_mut().flatten().for_each(|o| o.since = 9.0);
            self.pic.shown = None;
        }
        (self.view, self.fine) = (view, fine);
    }

    // ---- the server ----

    /// The next thing it is to be told.
    pub fn tells(&mut self) -> Option<Vec<i32>> {
        self.out.pop_front()
    }
    /// The way to it is open (again): who comes. `pass`: made up by the page, and the same when the line was only cut.
    pub fn greets(&mut self, pass: i32) {
        self.out.clear();
        let mut m = vec![msg::HELLO, msg::V];
        m.extend(msg::look(&self.card));
        m.push(pass);
        self.out.push_back(m);
    }
    /// One message of its. What is not as it should be is not there.
    pub fn hear(&mut self, m: &[f64]) {
        let _ = self.hears(m);
    }
    fn hears(&mut self, m: &[f64]) -> Option<()> {
        let kind = *m.first()?;
        let n = |i: usize| m.get(i).copied();
        let who = |i: usize| msg::whole(n(i)?, 0, BOX as i32).map(|k| k as usize);
        let spot = |i: usize| Some(vec2(msg::whole(n(i)?, 0, msg::WIDE)? as f32, msg::whole(n(i + 1)?, 0, msg::DEEP)? as f32) * 0.01);
        let now = self.now;
        // The program that people touch knows what its own fingers do before anybody; those that only draw beside it have to be told.
        let touched = self.share[0] == 0;
        if (msg::WALK..=msg::TRIP).contains(&(kind as i32)) {
            self.stirred = now;
        }
        match kind as i32 {
            msg::HELLO => {
                self.ones = std::array::from_fn(|_| None);
                (self.corn, self.rope, self.hold) = (None, None, None);
                self.later.clear();
                self.me = Some(who(2)?);
                self.seed = n(4)? as u32;
                let box_ = Card { species: 0, name: [2, 1], ..self.card };
                self.ones[BOX] = Some(One::new(box_, one::strolls(self.seed, now)));
            }
            msg::HERE => {
                let (k, card, at) = (who(1)?, msg::card(m.get(2..8)?)?, spot(8)?);
                let new = msg::whole(n(10)?, 0, 1)? == 1 && k < SEATS;
                let mut o = One::new(card, at);
                // (Our own: when it comes for the first time, and not when only the line was cut.)
                if Some(k) != self.me && new || Some(k) == self.me && !std::mem::replace(&mut self.been, true) {
                    o.comes(now);
                    self.later.push((now + one::COMES as f64 * 1000.0 + 180.0, k, words::line("tang.comes", at.x as usize * 7 + at.y as usize + k)));
                    self.greeted(k, vec2(0.0, at.y));
                }
                *self.ones.get_mut(k)? = Some(o);
                self.stirred = now;
            }
            msg::GONE => {
                let k = who(1)?;
                self.stirred = now;
                if k < SEATS {
                    self.ones[k] = None;
                }
            }
            msg::WALK => {
                let w = Walk { from: spot(2)?, to: spot(4)?, since: n(6)? };
                self.one(who(1)?)?.goes(w, now);
            }
            msg::ACT => {
                let k = msg::whole(n(2)?, 0, 15)? as u8;
                let (w, t) = (who(1)?, n(3)?);
                // (What our own does it has begun already.)
                if Some(w) == self.me && self.one(w)?.act.is_some_and(|a| a.0 == k && (t - a.1).abs() < 1500.0) {
                    return None;
                }
                self.acts(w, k, t);
            }
            msg::SAY => {
                let (k, i) = (who(1)?, msg::whole(n(2)?, 0, 63)? as usize);
                let (said, when, _) = self.one(k)?.said;
                if Some(k) != self.me || said != words::line("tang.say", i) || now - when > 1500.0 {
                    self.says(k, words::line("tang.say", i), true);
                }
            }
            msg::PULL => {
                let (k, by, side) = (who(1)?, who(2)?, msg::whole(n(3)?, 0, 1)? as usize);
                let d = vec2(msg::whole(n(4)?, -msg::FAR, msg::FAR)? as f32, msg::whole(n(5)?, -msg::FAR, msg::FAR)? as f32) * 0.01;
                if Some(by) == self.me && touched {
                    return None;
                }
                let o = self.one(k)?;
                let new = o.pulls[side].is_none();
                o.pulls[side] = Some(Pull { by, d, t: now });
                if new {
                    self.cue(k, Sound::SquishIn, 1.0, 0.4, 0.0);
                }
            }
            msg::DROP => {
                let (k, by, side) = (who(1)?, who(2)?, msg::whole(n(3)?, 0, 1)? as usize);
                if Some(by) != self.me || !touched {
                    self.lets_go(k, side);
                }
            }
            msg::CORN => {
                let at = spot(3)?;
                self.corn = Some(Corn::new(msg::whole(n(1)?, 0, i32::MAX)?, [at.x, at.y], n(5)? as u32, n(6)?));
                (self.bites, self.pic.shown, self.held) = (0, None, at);
                let k = who(2)?;
                self.cue(k, Sound::Plop, 1.0, 0.5, 0.0);
                self.all_look(at, k);
            }
            msg::GRAB => {
                let (k, t) = (who(2)?, n(3)?);
                let c = self.corn.as_mut().filter(|c| c.n as f64 == m[1])?;
                if !c.who.contains(&k) {
                    if c.who.is_empty() {
                        c.first = t;
                    }
                    c.who.push(k);
                }
            }
            msg::ROPE => {
                let all: Option<Vec<usize>> = (3..m.len()).map(who).collect();
                self.rope = Some(Rope { n: msg::whole(n(1)?, 0, i32::MAX)?, from: n(2)?, who: all?, over: None });
                (self.round, self.leapt) = (0, 0.0);
            }
            msg::TRIP => {
                let (k, beat) = (who(2)?, msg::whole(n(3)?, 0, plays::ROUNDS)?);
                let r = self.rope.as_mut().filter(|r| r.n as f64 == m[1])?;
                if r.over.is_some() {
                    return None;
                }
                // (As the server says; a clock that is wrong must not lose us the fall.)
                let t = n(4)?.clamp(now - 400.0, now + 100.0);
                r.over = Some((k, beat, t));
                self.trips(k, beat, t);
            }
            _ => {}
        }
        Some(())
    }
    fn one(&mut self, k: usize) -> Option<&mut One> {
        self.ones.get_mut(k)?.as_mut()
    }
    /// It does that, and that is to be heard.
    fn acts(&mut self, k: usize, act: u8, t: f64) {
        let Some(o) = self.one(k) else { return };
        o.act = Some((act, t));
        let heard: &[(Sound, f32, f32)] = match act as usize % one::ACTS.len() {
            0 => &[(Sound::Rustle, 1.3, 0.1)],
            1 => &[(Sound::Puff, 0.0, 0.15), (Sound::Snore, 0.8, 1.0), (Sound::Surprise, 0.5, 3.15)],
            2 => &[(Sound::Flap, 0.5, 0.12), (Sound::Thud, 0.9, 0.62), (Sound::DuangBelly, 0.5, 0.66)],
            3 => &[(Sound::Shake, 0.6, 0.2), (Sound::Slide, 0.7, 1.75)],
            4 => &[(Sound::Puff, 0.6, 0.1)],
            5 => &[(Sound::Bonk, 0.7, 0.95), (Sound::Flap, 0.5, 1.3), (Sound::Pop, 0.6, 2.3)],
            6 => &[(Sound::Whoosh, 0.8, 0.1), (Sound::Whoosh, 0.6, 0.5), (Sound::Step, 0.6, 1.82)],
            _ => &[(Sound::Flap, 0.7, 0.1), (Sound::Flap, 0.7, 0.5), (Sound::Flap, 0.7, 0.9), (Sound::Thud, 0.8, 1.4), (Sound::Sigh, 0.5, 1.6)],
        };
        if (t - self.now).abs() < 1500.0 {
            heard.iter().filter(|h| h.1 > 0.0).for_each(|h| self.cue_later(k, h.0, 1.0, h.1 * 0.7, h.2));
        }
    }

    // ---- time ----

    /// So late it is at the server (milliseconds), and so many seconds have gone by.
    pub fn tick(&mut self, now: f64, dt: f32) {
        self.now = now;
        let dt = dt.clamp(0.0, 0.1);
        let mut all = [Part::None; SEATS + 1];
        self.neighbour(&mut all);
        self.corns(&mut all);
        self.ropes(&mut all);
        for (o, part) in self.ones.iter_mut().zip(all) {
            if let Some(o) = o {
                o.part = part;
            }
        }
        self.hands();
        for o in self.ones.iter_mut().flatten() {
            o.step(now, dt, &mut self.rng);
        }
        self.holds_cob(dt);
        self.bumps();
        self.apart(dt);
        self.talks();
        self.holds();
    }

    // ---- people ----

    fn spot(&self, p: Vec2) -> Vec2 {
        let v = &self.view;
        vec2((p.x - v.left) / v.unit, (p.y - v.top) / v.deep)
    }
    fn page(&self, at: Vec2) -> Vec2 {
        let v = &self.view;
        vec2(v.left + at.x * v.unit, v.top + at.y * v.deep)
    }
    /// What is there on the page; what stands nearest to us first.
    pub fn under(&self, p: Vec2) -> Under {
        let u = self.view.unit;
        let mut near: Option<(f32, usize, usize)> = None;
        for (k, o) in self.ones.iter().enumerate().filter_map(|(k, o)| Some((k, o.as_ref()?))) {
            let feet = self.page(o.place()) - vec2(0.0, o.up * u);
            let d = (p - feet) / (u * o.size());
            if d.x.abs() < 0.95 && d.y < 0.1 && d.y > -1.95 && near.is_none_or(|n| o.place().y > n.0) {
                near = Some((o.place().y, k, (d.x < 0.0) as usize));
            }
        }
        let corn = self.corn.as_ref().filter(|c| c.stage(self.now) < 2 && self.page(Vec2::from(c.at)).distance(p + vec2(0.0, 0.2 * u)) < 0.55 * u);
        let line = self.page(vec2(0.0, ROPE[0])).y;
        // (A rope that waits for others; ours is not at it yet.)
        let waits = self.rope.as_ref().is_some_and(|r| r.over.is_none() && self.now < r.from && self.me.is_some_and(|m| r.role(m) == 0));
        match near {
            _ if corn.is_some() => Under::Corn,
            Some((_, k, side)) => Under::One(k, side),
            None if waits && (p.y - line).abs() < 0.3 * u && (ROPE[1]..ROPE[2]).contains(&self.spot(p).x) => Under::Rope,
            None => Under::Ground(self.spot(p)),
        }
    }
    /// A finger, or a mouse: 0 moves, 1 comes down, 2 goes up, 3 is lost. Gives what was under it as it came down, or is now.
    pub fn pointer(&mut self, kind: u32, p: Vec2) -> Under {
        let under = self.under(p);
        if kind > 0 {
            self.stirred = self.now;
        }
        match kind {
            1 if self.leaps() => {}
            1 => match under {
                Under::One(who, side) => {
                    let now = self.now;
                    let by = self.me.unwrap_or(BOX);
                    if self.one(who).is_some_and(|o| o.pulls[side].is_none()) {
                        self.hold = Some(Hold { who, side, from: p, told: Vec2::ZERO, when: now });
                        if let Some(o) = self.one(who) {
                            o.pulls[side] = Some(Pull { by, d: Vec2::ZERO, t: now });
                        }
                        self.cue(who, Sound::SquishIn, 1.0, 0.5, 0.0);
                        self.out.push_back(vec![msg::PULL, who as i32, side as i32, 0, 0]);
                        self.comes_near(who, side);
                    }
                }
                Under::Corn => {
                    let n = self.corn.as_ref().map_or(0, |c| c.n);
                    self.out.push_back(vec![msg::GRAB, n]);
                }
                Under::Rope => self.out.push_back(vec![msg::ROPE, 1]),
                Under::Ground(_) => self.pressed = Some(p),
            },
            0 => {
                let unit = self.view.unit;
                if let Some(h) = &self.hold {
                    let d = ((p - h.from) * vec2(1.0, -1.0) / unit).clamp_length_max(msg::FAR as f32 * 0.01);
                    let (who, side, now) = (h.who, h.side, self.now);
                    if let Some(q) = self.one(who).and_then(|o| o.pulls[side].as_mut()) {
                        (q.d, q.t) = (d, now);
                    }
                }
            }
            _ => {
                if let Some(h) = self.hold.take() {
                    self.out.push_back(vec![msg::DROP, h.who as i32, h.side as i32]);
                    self.lets_go(h.who, h.side);
                }
                if let Some(from) = self.pressed.take().filter(|f| kind == 2 && f.distance(p) < 14.0) {
                    let to = self.spot(from);
                    self.walks(to);
                }
            }
        }
        under
    }
    /// Fingers that have hold of somebody: how far they are by now is told seven times a second at most, and only if that has changed.
    fn holds(&mut self) {
        let now = self.now;
        let Some(h) = &mut self.hold else { return };
        let Some(q) = self.ones[h.who].as_mut().and_then(|o| o.pulls[h.side].as_mut()) else { return self.hold = None };
        q.t = now;
        if now - h.when > 140.0 && (q.d.distance(h.told) > 0.03 || now - h.when > 1500.0) {
            (h.told, h.when) = (q.d, now);
            let [x, y] = (q.d * 100.0).round().to_array();
            self.out.push_back(vec![msg::PULL, h.who as i32, h.side as i32, x as i32, y as i32]);
        }
    }
    /// Our own goes there; people see it set out at once.
    pub fn walks(&mut self, to: Vec2) {
        let to = to.clamp(vec2(0.5, 0.6), vec2(msg::WIDE as f32 * 0.01 - 0.5, msg::DEEP as f32 * 0.01));
        let now = self.now;
        let Some(o) = self.me.and_then(|m| self.one(m)) else { return };
        let from = o.at;
        o.goes(Walk { from, to, since: now }, now);
        let [x, y] = (to * 100.0).round().to_array();
        self.out.push_back(vec![msg::WALK, x as i32, y as i32]);
    }
    /// While the rope is up, a press anywhere is a leap. False: our own is not in it.
    pub fn leaps(&mut self) -> bool {
        let Some(r) = self.rope.as_ref().filter(|r| r.over.is_none() && self.me.is_some_and(|m| r.role(m) == 3)) else { return false };
        if self.now < r.from - 3000.0 {
            return false;
        }
        if self.now - self.leapt > plays::LEAP {
            self.leapt = self.now;
            self.cues.push(Cue::new(Sound::Flap, 1.2, 0.3));
        }
        true
    }
    /// The buttons: 3 an act, 4 something to say, 7 a corn, 9 the rope (1 come, 0 go). The numbers are those of msg.rs.
    pub fn does(&mut self, what: i32, k: i32) {
        match what {
            msg::ACT | msg::SAY | msg::ROPE => self.out.push_back(vec![what, k]),
            msg::CORN => self.out.push_back(vec![what]),
            _ => return,
        }
        // Seen at once; the word of the server is the same once more.
        self.stirred = self.now;
        match (what, self.me) {
            (msg::ACT, Some(m)) => self.acts(m, k.clamp(0, 15) as u8, self.now),
            (msg::SAY, Some(m)) => self.says(m, words::line("tang.say", k.clamp(0, 63) as usize), true),
            _ => {}
        }
    }

    // ---- what is to be seen and heard ----

    pub fn words(&self, k: usize) -> &'static str {
        self.ones.get(k).and_then(|o| o.as_ref()).map_or("", |o| o.words(self.now))
    }
    pub fn name(&self, k: usize) -> String {
        self.ones.get(k).and_then(|o| o.as_ref()).map_or(String::new(), |o| super::words::name(o.card.name))
    }
    pub fn seen(&self) -> [Seen; ALL] {
        std::array::from_fn(|k| {
            if k == CORN {
                let Some((at, up, _)) = self.cob() else { return [0.0; 9] };
                let p = self.page(at);
                return [1.0, p.x, p.y, up * self.view.unit, 1.0, 0.0, 0.0, 3.0, at.y + 0.06];
            }
            let Some(o) = &self.ones[k] else { return [0.0; 9] };
            let p = self.page(o.place());
            // (Those at the rope are all as near as that: it goes before all of them, or behind.)
            let near = if matches!(o.part, Part::Leaps(..) | Part::Turns(..) | Part::Fell(..)) { ROPE[0] } else { o.place().y };
            let held = (0..2).filter(|i| o.pulls[*i].is_some()).fold(0, |a, i| a | 1 << i);
            [1.0, p.x, p.y, o.up * self.view.unit, o.size(), if o.words(self.now).is_empty() { 0.0 } else { o.said.2 as f32 }, held as f32, if o.duck() { 1.0 } else { 2.0 }, near]
        })
    }
    /// 0 nothing goes on with the rope, 1 it waits for others, 2 it turns, 3 somebody has tripped. And the times round so far; the seconds
    /// until it begins, or until it comes round again; whether our own is at it (0 no, 1 turns it, 2 leaps); how many are.
    pub fn roped(&self) -> [f32; 5] {
        let Some(r) = &self.rope else { return [0.0; 5] };
        let role = self.me.map_or(0, |m| [0.0, 1.0, 1.0, 2.0][r.role(m) as usize] as i32);
        let (k, stage) = match r.over {
            Some((_, k, _)) => (k, 3.0),
            _ if r.turning(self.now) => (r.round(self.now).0, 2.0),
            _ => (0, 1.0),
        };
        let next = if stage == 2.0 { r.beat(k + 1) } else { r.from };
        [stage, k as f32, ((next - self.now) / 1000.0).max(0.0) as f32, role as f32, r.who.len() as f32]
    }

    /// Many hands: the program that people touch (`part` 0) draws our own, whoever people have hold of, and the corn; `of` others beside it, which
    /// hear and tick the same, share the rest (`part` from 1). `of` 0: there are none, and this one draws them all.
    pub fn shares(&mut self, part: usize, of: usize) {
        self.share = [part, of];
    }
    fn mine(&self, k: usize) -> bool {
        let first = Some(k) == self.me || self.hold.as_ref().is_some_and(|h| h.who == k);
        match self.share {
            [_, 0] => true,
            [0, _] => first,
            [part, of] => !first && k % of == part - 1,
        }
    }
    /// The next picture that is worth it: whose, and how large; None: there is nothing new to be seen. Whoever is asked to wait longest
    /// against its own pace comes first, and our own before all others.
    pub fn draw(&mut self) -> Option<(usize, &Canvas)> {
        let mut next: Option<(f32, usize)> = None;
        for (k, o) in self.ones.iter().enumerate().filter_map(|(k, o)| Some((k, o.as_ref()?))).filter(|q| self.mine(q.0)) {
            let first = Some(k) == self.me || self.hold.as_ref().is_some_and(|h| h.who == k);
            let due = o.since * if first && o.pace > 20.0 { 60.0 } else { o.pace };
            if due >= 0.95 && next.is_none_or(|n| due * if first { 30.0 } else { 1.0 } > n.0) {
                next = Some((due * if first { 30.0 } else { 1.0 }, k));
            }
        }
        let unit = self.view.unit * self.fine;
        if self.share[0] == 0 && self.draws_cob(unit) {
            return Some((CORN, &self.sheet));
        }
        let (_, k) = next?;
        let o = self.ones[k].as_mut()?;
        o.since = 0.0;
        o.draw(&mut self.rig, &mut self.raster, &mut self.sheet, unit);
        Some((k, &self.sheet))
    }
}

/// The duck from people's own page, as its door plate shows it; whoever has none gets a name for today.
fn own(m: &Memory, rng: &mut Rng) -> Card {
    let made = [rng.below(super::words::FIRST.len()) as u16, rng.below(super::words::SECOND.len()) as u16];
    card::mine(m, 0).unwrap_or(Card {
        species: 1, name: made, wear: m.wear, stage: m.grow.stage(), temper: crate::grow::nature(m) as u8, can: 0, door: 0, visit: 0,
    })
}

#[cfg(test)]
mod films;
#[cfg(test)]
mod tests;
