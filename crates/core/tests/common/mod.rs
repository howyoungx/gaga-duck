//! What the attack tests share: a duck whose days can be told quickly, and that can start its life all over again
//! (to make a new one takes half a second).
#![allow(dead_code)]
use gaga_core::acts;
use gaga_core::acts::together::DEEDS;
use gaga_core::brain::Brain;
use gaga_core::dress::THINGS;
use gaga_core::glam::Vec2;
use gaga_core::grow::{PEAS, SHOWN};
use gaga_core::memory::Memory;
use gaga_core::menu::{id, Item};
use gaga_core::mood::{today, Mood};
use gaga_core::pet::{Area, Ask, Pet, Pointer, Settings, World};
use gaga_core::pond::LETTERS;
use gaga_core::util::{Now, Rng};

pub const HOUR: f64 = 3600.0;
/// It has set out for its bed: so many seconds later it is asleep.
pub const BED: f64 = 25.0;
pub const DESK: Area = Area { x: 0.0, y: 0.0, w: 1920.0, h: 1040.0, scale: 1.0 };

/// People can wish for that: it is in the menu. (What they can do together is not, as long as nothing of it is ready.)
pub fn offered(wish: u32) -> bool {
    wish != id::DO || !DEEDS.is_empty()
}

/// Monday, 18 January 2027, nine o'clock, in China.
pub fn monday() -> Now {
    Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 }
}
/// So many days after that Monday, at this time.
pub fn at(day: i64, hour: i64, minute: i64) -> Now {
    monday().later(((day * 1440 + hour * 60 + minute) - 540) as f64 * 60.0)
}
pub fn clock(unix: f64) -> Now {
    let m = monday();
    Now { unix, ..m.later(((unix - m.unix) / 60.0).floor() * 60.0) }
}
/// Somebody is at the computer, and last moved the mouse so many seconds ago.
pub fn there(quiet: f32) -> World {
    World { quiet, typing: false, hush: false }
}

/// So long it takes until the last letter of that is there: they hop in one after the other, with a little breath after every mark (see
/// bubble.rs).
pub fn written(words: &str) -> f64 {
    let beats = |l: char| if "，。！？；：…～".contains(l) { 3.0 } else { 1.0 };
    let all: f64 = words.chars().map(beats).sum();
    0.30 + (all - words.chars().last().map_or(0.0, beats)) * (0.62 / all).min(0.045)
}

pub struct Life {
    pub p: Pet,
    pub now: Now,
    /// So many seconds the clock on the wall is ahead of `now`: other zones, summer time.
    pub wall: f64,
    /// Acts it began, what it said, what it wanted from the program around it, and how many sounds it made.
    pub did: Vec<(f64, &'static str)>,
    pub said: Vec<(f64, String)>,
    pub asked: Vec<Ask>,
    pub cues: usize,
    words: Option<String>,
}

impl Life {
    pub fn new(now: Now) -> Self {
        let mut l = Life { p: Pet::new(7, now), now, wall: 0.0, did: vec![], said: vec![], asked: vec![], cues: 0, words: None };
        l.again(now, None);
        l
    }
    /// The program starts, as if it had never run before; with what was kept, if anything was.
    pub fn again(&mut self, now: Now, kept: Option<&str>) {
        let p = &mut self.p;
        p.pointer(Pointer::Lost);
        p.present();
        p.now = now;
        (p.settings, p.mood, p.memory, p.brain) = (Settings::default(), Mood::new(now), Memory::default(), Brain::default());
        (p.areas, p.spot, p.hidden, p.world, p.rng) = (vec![DESK], Vec2::new(1200.0, 900.0), false, there(1.0), Rng::new(7));
        p.home = p.spot;
        p.play(acts::by_name("idle", "").unwrap(), 0.0);
        p.memory.born = monday().unix - 1e6;
        if let Some(k) = kept {
            p.load(k);
        }
        p.begin();
        if kept.is_none() {
            // (Its corner is a picture of its own: these tests are about the duck. tests/grow.rs looks at that.)
            p.memory.grow.out = false;
        }
        p.asks();
        p.cues();
        self.now = now;
        self.wall = 0.0;
        self.forget();
    }
    /// From here on the logs count.
    pub fn forget(&mut self) {
        (self.did, self.said, self.asked, self.cues) = (vec![], vec![], vec![], 0);
        self.words = self.p.words().map(str::to_string);
    }
    /// The program ends, and starts again so many seconds later.
    pub fn restart(&mut self, secs: f64) {
        let kept = self.p.save();
        let (areas, world) = (self.p.areas.clone(), self.p.world);
        self.again(clock(self.now.unix + secs), Some(&kept));
        (self.p.areas, self.p.world) = (areas, world);
        self.p.come_home();
    }
    pub fn step(&mut self, dt: f64) {
        self.now = clock(self.now.unix + dt);
        let wall = if self.wall == 0.0 { self.now } else { Now { unix: self.now.unix, ..self.now.later(self.wall) } };
        self.p.tick(dt.min(0.25) as f32, wall);
        self.cues += self.p.cues().len();
        let a = self.p.asks();
        self.asked.extend(a);
        let d = self.p.doing();
        if self.did.last().is_none_or(|l| l.1 != d) {
            self.did.push((self.now.unix, d));
        }
        if self.p.words() != self.words.as_deref() {
            self.words = self.p.words().map(str::to_string);
            self.said.extend(self.words.clone().map(|w| (self.now.unix, w)));
        }
    }
    /// So many seconds.
    pub fn go(&mut self, secs: f64) {
        for _ in 0..(secs * 4.0).round() as usize {
            self.step(0.25);
        }
    }
    /// So many seconds, in long steps: the clock runs quicker than its body.
    pub fn quick(&mut self, secs: f64, step: f64) {
        for _ in 0..(secs / step).round() as usize {
            self.step(step);
        }
    }
    pub fn level(&self) -> f32 {
        self.p.mood.level
    }
    pub fn did(&self, what: &str) -> bool {
        self.did.iter().any(|d| d.1 == what)
    }
    /// It has gone to the pond, just now.
    pub fn leaves(&mut self) {
        self.p.mood.set(0.0);
        for _ in 0..4000 {
            if self.p.gone().is_some() && self.p.doing() == "away" {
                return;
            }
            self.step(1.0);
        }
        panic!("it does not go: {:?}", self.did);
    }
    /// The pointer on its belly.
    pub fn belly(&mut self) -> Vec2 {
        self.p.frame();
        self.p.spot - Vec2::new(0.0, 0.8 * self.p.unit())
    }
}

/// A finger on it there; or on its head, when something lies on its belly that is left over from what they did and answers for
/// itself. Returns where it has hold of the duck.
pub fn takes_hold(l: &mut Life, q: Vec2) -> Vec2 {
    let unit = l.p.unit();
    for q in [q, q - Vec2::new(0.0, 0.5 * unit), q - Vec2::new(0.3 * unit, 0.4 * unit)] {
        assert!(l.p.pointer(Pointer::Down(q)), "nothing to take hold of, it does {}", l.p.doing());
        if l.p.pinched() {
            return q;
        }
        l.p.pointer(Pointer::Up(q));
    }
    panic!("everything but the duck answers, it does {}", l.p.doing());
}

/// The pixel in the middle of what can be pressed of it.
pub fn target(p: &mut Pet, a: Area) -> Vec2 {
    let f = p.frame();
    let all: Vec<Vec2> = (0..f.body.w * f.body.h).filter(|i| f.body.px[*i][3] > 200).map(|i| Vec2::new((f.x + (i % f.body.w) as i32) as f32, (f.y + (i / f.body.w) as i32) as f32)).filter(|q| a.holds(*q)).collect();
    all[all.len() / 2]
}

/// Numbers and words of all that can be chosen.
pub fn choices(items: &[Item]) -> Vec<(u32, String)> {
    items.iter().flat_map(|i| match i {
        Item::Do { id, text, on: true, .. } => vec![(*id, text.clone())],
        Item::Sub { items, .. } => choices(items),
        _ => vec![],
    }).collect()
}

/// Every number it would write now is one that can be.
pub fn sane(l: &Life, what: &str) {
    let text = l.p.save();
    let (now, today) = (l.p.now.unix, today(l.p.now) as f64);
    // (Lines of a later version are given back as they are.)
    for line in text.lines().skip(1).filter(|l| !l.starts_with("x.")) {
        let (k, v) = line.split_once(' ').unwrap_or_else(|| panic!("{what}: wrote {line:?}"));
        let n: f64 = v.parse().unwrap_or_else(|_| panic!("{what}: wrote {line:?}"));
        let (low, high) = match k {
            "size" | "clingy" | "sass" => (0.0, 2.0),
            "sound" | "roam" | "talk" | "autostart" | "kind" | "trip.snack" | "trip.lamp" | "volume" => (0.0, 1.0),
            "bed" | "wake" => (0.0, 1439.0),
            "x" => (0.0, 1920.0),
            "y" => (0.0, 1040.0),
            "mood" => (0.0, 100.0),
            "last" => (now, now),
            "day" => (today, today),
            "record" | "greeted" | "torn" | "hellos" | "today" | "found" => (0.0, 1e6 + 10.0),
            // No longer than until it goes to bed.
            "quiet" => (0.0, now + 24.0 * HOUR),
            "seen" | "since" => (0.0, 24.1),
            "blue" => (0.0, 1e5),
            "mend" => (-1.0, 63.0),
            "edge" => (-1.0, 1.0),
            "moody" => (0.0, now + 24.0 * HOUR),
            "born" => (0.0, 1e10),
            "home" | "trip.called" | "trip" => (0.0, now),
            "meal" | "game" | "small" => (1.0, now),
            // All that ten minutes of small kindnesses are worth.
            "small.worth" => (0.0, 15.0),
            "trip.until" | "trip.answer" => (0.0, now + HOUR),
            "trip.total" => (1.0, HOUR),
            "trip.letter" => (0.0, LETTERS.len() as f64 - 1.0),
            "trip.marks" => (0.0, 15.0),
            "cold" | "snub" | "trip.calls" | "trip.missed" | "trip.letters" | "souvenir" | "gift" | "knows" | "wilted" => (0.0, 255.0),
            // Nobody skips so long.
            "rope" | "catch" => (0.0, 100_000.0),
            "lag" => (0.0, 200.0),
            "meals" | "touched" | "jumps" | "trips" | "pinches" => (0.0, 1e9 + 10.0),
            "balk.asked" | "balk.waits" => (0.0, 1e9 + 10.0),
            "balk.times" | "rare" => (0.0, 255.0),
            "balk.day" => (0.0, 1e6 + 10.0),
            "balk.last" | "balk.told" | "leave.bath" | "leave.gym" => (0.0, now),
            "balk.balked" | "balk.cut" => (0.0, 1.0),
            // No longer than a few days it leaves it at words.
            "balk.meek" => (0.0, now + 4.0 * 24.0 * HOUR),
            "wear" => (1.0, THINGS.len() as f64),
            "claw" | "grow" => (1.0, 1.0),
            "grow.id" => (1.0, ((1u64 << 50) - 1) as f64),
            "grow.young" | "grow.owes" | "nest" => (0.0, 1.0),
            "grow.stage" => (0.0, 2.0),
            "grow.got" => (0.0, 7.0),
            "grow.did" => (0.0, u32::MAX as f64),
            // (Days it has grown by; and days as `today` counts them.)
            "grow.up" | "grow.days" | "grow.day" | "class.day" | "ail.day" => (0.0, 1e6 + 10.0),
            "pea.made" | "pea.spent" => (0.0, 1e9 + 100.0),
            "pea.today" => (0.0, PEAS as f64),
            "own" | "set" => (0.0, 63.0),
            "class" => (0.0, 12.0),
            "ail" => (1.0, 3.0),
            // It is over by itself, soon.
            "ail.until" => (0.0, now + 24.0 * HOUR),
            // A day, and what was on it (grow/mod.rs, `Page` and `Moment`).
            "page" | "moment" => (1.0, 1e13),
            _ if k.starts_with("did.") => (1.0, 1e9 + 10.0),
            _ if k.starts_with("step.") => (0.0, 1e9 + 10.0),
            _ if k.starts_with("on.") || k.starts_with("tale.") => (0.0, 1e6 + 10.0),
            _ if k.starts_with("far.") => (0.0, 1e10),
            _ if k.starts_with("last.") => (0.0, now),
            _ if k.starts_with("mark.") => (now, now + 86_400.0),
            _ => panic!("{what}: a new line {line:?}, which numbers are right for it?"),
        };
        assert!((low..=high).contains(&n), "{what}: wrote {line:?}, and it should be from {low} to {high}");
    }
    let g = &l.p.memory.grow;
    assert!(g.set.len() <= SHOWN + 1 && g.own.len() <= 64 && g.pages.len() <= 400 && g.moments.len() <= 200, "{what}: {g:?}");
    assert!(g.pages.windows(2).all(|q| q[0].day < q[1].day), "{what}: not one page a day, one after the other: {:?}", g.pages);
    // It sleeps at night, not all day, and it does sleep.
    let s = &l.p.settings;
    let night = (s.wake + 1440 - s.bed) % 1440;
    assert!((300..=810).contains(&night), "{what}: {night} minutes of sleep every night");
    assert!(l.p.how().chars().count() < 30, "{what}: {}", l.p.how());
}
