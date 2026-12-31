//! What becomes of it in the days they spend together: it grows up, it learns, it earns peas for its corner, and all of that stays.
//! (How it is kept on disk: save.rs.)
//!
//! Nothing here ever goes down, and nothing asks for anything. No deed knows of this: `tend` looks at the memory in every step, and
//! whatever has become more there since the last one is put down. What there is to see of it stands in files of its own, one for each
//! part, and every part has a `READY`: as long as that is false nobody gets to see it, neither in the menu nor on the duck.
//!
//! | part | its files | its switch |
//! |---|---|---|
//! | how it looks while it is small, and how it changes | grow/body.rs, acts/molt.rs | `body::READY` |
//! | school, and what it learns there | acts/together/school/, acts/skill.rs | `school::READY` |
//! | peas, the shop, its corner | grow/shop.rs, grow/nest.rs, props/nest.rs, acts/deliver.rs | `nest::READY` |
//! | small troubles, and people who have been away | acts/care/ | `care::READY` |
//! | diary, album, card | grow/diary.rs, grow/card.rs, acts/notebook.rs | `notebook::READY` |
//! | what it is like, and shows | grow/temper.rs, acts/habit.rs | `temper::READY` |
//! | old accounts | grow/old.rs, acts/recall.rs | `old::READY` |
//! | what comes once it is grown | grow/later.rs, acts/keeps.rs, props/later.rs | `later::READY` |
//!
//! Of other pets and other programs nothing in here knows: that is town/.
use crate::acts::together::{school, DEEDS};
use crate::acts::{account, care, deliver, meet::Feast, molt, notebook, plate, post, skill, visit, Act, Ctx};
use crate::canvas::Canvas;
use crate::memory::{Memory, DEEDS as SLOTS};
use crate::menu::id;
use crate::mood::today;
use crate::pet::{Ask, Pet};
use crate::util::{Bags, Rng};
use glam::Vec2;

pub mod body;
pub mod card;
pub mod diary;
pub mod later;
pub mod nest;
pub mod old;
pub mod shop;
pub mod temper;

/// `Default` is a grown one, that has nothing yet: it looks as it always has.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grow {
    /// 1 to 2^50 - 1 (`code`); 0: it has none yet.
    pub id: u64,
    /// It is being brought up from its egg. The moment it is grown this is false, and never true again.
    pub young: bool,
    /// Three things a day make it grow by one each.
    pub up: u32,
    /// The stage that people have seen it reach: 0 fluff, 1 lanky, 2 grown. (Not looked at unless it is `young`.)
    pub stage: u8,
    /// The day (mood::today) to which `got`, `did` and `today` belong.
    pub day: u32,
    /// What has made it grow today: 1 somebody was there for it, 2 a meal, 4 they have done something together.
    pub got: u8,
    /// What has brought peas today: bit k is DEEDS[k], 30 the rope, 31 snacks.
    pub did: u32,
    /// Days on which somebody was there for it.
    pub days: u32,
    /// Peas it has earned, and spent; and how many of them today, `PEAS` at most.
    pub made: u32,
    pub spent: u32,
    pub today: u8,
    /// What it has: numbers of things (shop.rs), 64 at most. What it brought back from the pond is in `Memory::souvenirs` (see `owns`).
    pub own: Vec<u8>,
    /// What of that stands in its corner, `SHOWN` at most, the first one first.
    pub set: Vec<u8>,
    /// Its corner is to be seen.
    pub out: bool,
    /// Steps at school, 0 to 12: by 4 which class, the rest of that which lesson, 3 the exam. 12: it is through with it.
    pub class: u8,
    /// The day of its last lesson.
    pub class_day: u32,
    /// What it has (1 it sneezes, 2 its curl hangs, 3 its belly rumbles), and when that is over by itself (unix seconds).
    pub ail: Option<(u8, f64)>,
    /// The day it had something last.
    pub ail_day: u32,
    /// A page a day.
    pub pages: Vec<Page>,
    /// Photographs: the first of every kind.
    pub moments: Vec<Moment>,
    /// It has known these people since before it kept accounts, and has not told them yet that it does.
    pub owes: bool,
    /// What it has become (`nature`), and the day on which that was seen first (temper.rs).
    pub temper: (u8, u32),
    /// The day on which it last brought up an old account (times 4, and in which way), and the days of the last eight pages that were about (old.rs).
    pub told: [u32; 9],
    /// When things came last that come when it is grown (later.rs).
    pub late: [u32; 3],
    /// The day on which one of them came last; and so many times it has added to its ball of fluff.
    pub came: [u32; 2],
    /// Lines of the file that begin with "x.", and that we do not know: a later version has written them, and gets them back as they are.
    pub spare: Vec<String>,
}
/// On this day this has happened, and so many times (`rank` knows what there is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub day: u32,
    pub what: u16,
    pub n: u16,
}
/// 1 hatched, 2 lanky, 3 grown, 4 5 6 through with a class, 7 first record with the rope, 8 first time home from the pond, 9 10 11 12
/// seven, thirty, a hundred days, a year, 13 first thing for its corner, 14 first sneeze, 100 + k the first time of DEEDS[k].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub day: u32,
    pub kind: u16,
    /// What it wore (`Memory::wear`), and how old it was (`Stage`).
    pub wear: u8,
    pub stage: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Fluff,
    Lanky,
    Grown,
}
/// Having grown so much it is lanky; and grown up.
pub const LANKY: u32 = 6;
pub const GROWN: u32 = 21;
/// So many peas a day at most.
pub const PEAS: u8 = 12;
/// So many things stand in its corner at most, besides its jar.
pub const SHOWN: usize = 3;
/// The numbers of what it brings back from the pond begin here, in the order of souvenir::NAMES.
pub const POND: u8 = 32;
/// Longest lists.
pub(crate) const OWNS: usize = 64;
pub(crate) const PAGES: usize = 400;
pub(crate) const MOMENTS: usize = 200;
pub(crate) const SPARE: (usize, usize) = (64, 200);

/// What on a day matters most: only that stands on its page.
fn rank(what: u16) -> u8 {
    match what {
        // 1 pinched n times (0: nothing much), 2 n meals.
        1 => 1,
        2 => 2,
        // 30 n jumps, 31 n snacks, 100 + k DEEDS[k] for the n-th time.
        30 | 31 | 100.. => 3,
        // 50 thing n, 60 trouble n.
        50 | 60 => 4,
        // 40 lesson n is over (1 to 9), 70 people were away for n days.
        40 | 70 => 5,
        // 41 exam n is over (1 to 3), 90 a festival.
        41 | 90 => 6,
        // 91 n days together.
        91 => 7,
        // 80 it has reached stage n.
        80 => 8,
        _ => 0,
    }
}

impl Grow {
    pub fn stage(&self) -> Stage {
        match self.stage {
            _ if !self.young => Stage::Grown,
            0 => Stage::Fluff,
            1 => Stage::Lanky,
            _ => Stage::Grown,
        }
    }
    /// What of it is written as lines that begin with "x.": so versions that do not know them keep them. The name of each, and its numbers.
    pub(crate) fn rows(&self) -> Vec<(&'static str, Vec<u32>)> {
        let mut o = vec![("x.temper", vec![self.temper.0 as u32, self.temper.1]), ("x.old", self.told.to_vec()), ("x.late", self.late.to_vec()), ("x.came", self.came.to_vec())];
        o.retain(|q| q.1.iter().any(|n| *n > 0));
        o
    }
    /// Such a line has been read. False: it is none of these. (With one number wrong in it, it is as good as none.)
    pub(crate) fn takes(&mut self, name: &str, n: &[u32]) -> bool {
        let days = n.iter().all(|n| *n <= 1_000_000);
        match (name, n) {
            ("x.temper", &[what, day]) if days && (what as usize) < NATURES.len() => self.temper = (what as u8, day),
            ("x.old", all) if days => self.told = all.try_into().unwrap_or(self.told),
            ("x.late", all) if days => self.late = all.try_into().unwrap_or(self.late),
            ("x.came", &[day, rings]) if days && rings <= later::RINGS => self.came = [day, rings],
            ("x.temper" | "x.old" | "x.late" | "x.came", _) => {}
            _ => return false,
        }
        true
    }
    pub fn peas(&self) -> u32 {
        self.made.saturating_sub(self.spent)
    }
    pub fn has(&self, item: u8) -> bool {
        self.own.contains(&item)
    }
    pub fn gain(&mut self, item: u8) {
        if !self.has(item) && self.own.len() < OWNS {
            self.own.push(item);
        }
    }
    /// Puts it into its corner: if that is full, the one that has been there longest makes way. Or takes it away again.
    pub fn puts(&mut self, item: u8) {
        if let Some(i) = self.set.iter().position(|&k| k == item) {
            self.set.remove(i);
            return;
        }
        if self.set.len() >= SHOWN {
            self.set.remove(0);
        }
        self.set.push(item);
    }
    /// On its page for this day, unless something more important stands there.
    pub fn note(&mut self, day: u32, what: u16, n: u16) {
        let page = Page { day, what, n: n.min(9999) };
        let i = self.pages.partition_point(|q| q.day < day);
        match self.pages.get_mut(i).filter(|q| q.day == day) {
            Some(q) if rank(what) >= rank(q.what) => *q = page,
            Some(_) => {}
            None => {
                self.pages.insert(i, page);
                if self.pages.len() > PAGES {
                    self.pages.remove(0);
                }
            }
        }
    }
    pub fn moment(&mut self, day: u32, kind: u16, wear: u8) {
        if self.moments.len() < MOMENTS && self.moments.iter().all(|q| q.kind != kind) {
            self.moments.push(Moment { day, kind, wear, stage: self.stage() as u8 });
        }
    }
    /// For a file from before there was any of this: whoever is out of its egg is grown, and what they have done together counts.
    pub fn of_old(m: &Memory) -> Grow {
        if m.born <= 0.0 {
            return Grow::default();
        }
        let steps = m.deeds.iter().map(|p| p.step);
        let mut g = Grow { days: steps.clone().max().unwrap_or(0).max(1), out: true, own: vec![0], owes: true, ..Grow::default() };
        g.made = steps.fold(0, u32::saturating_add).saturating_mul(2).min(30);
        for &k in &m.souvenirs {
            if g.set.len() < SHOWN && !g.set.contains(&(POND + k)) && (k as usize) < crate::props::souvenir::NAMES.len() {
                g.set.push(POND + k);
            }
        }
        // (`hatched` knows the hour here, and puts that right.)
        g.moment((m.born / 86_400.0) as u32, 1, 0);
        g
    }
}
/// It has that, from wherever.
pub fn owns(m: &Memory, item: u8) -> bool {
    m.grow.has(item) || item >= POND && m.souvenirs.contains(&(item - POND))
}

/// What a deed does for it: which of `traits`, and how many peas it brings.
fn worth(deed: &str) -> (usize, u32) {
    match deed {
        "read" | "bowls" | "school" => (0, 2),
        "work" => (0, 4),
        "gym" | "tug" | "bike" | "cake" | "pump" => (1, 2),
        _ => (2, 2),
    }
}
/// How clever, how strong and how grand it is, 0 to 99: that comes from what they have done together, one step a day.
pub fn traits(m: &Memory) -> [u32; 3] {
    let mut all = [0u32; 3];
    for (d, p) in DEEDS.iter().zip(&m.deeds) {
        let to = &mut all[worth(d.name).0];
        *to = to.saturating_add(p.step).min(99);
    }
    all
}
/// What it has become, by what they do most.
pub const NATURES: [&str; 7] = ["没想好的", "爱读书的", "有力气的", "有派头的", "爱吃的", "爱蹦的", "好捏的"];
pub(crate) fn scores(m: &Memory) -> [u32; 6] {
    let [clever, strong, grand] = traits(m);
    [clever, strong, grand, m.meals / 10, m.jumps / 150, m.touched / 60]
}
pub fn nature(m: &Memory) -> usize {
    let all = scores(m);
    let most = all.into_iter().max().unwrap_or(0);
    if most < 3 { 0 } else { 1 + all.iter().position(|&n| n == most).unwrap_or(0) }
}
/// Its number, as people read it: "K7Q2M-9XWTB". It is a name and no secret.
pub fn code(id: u64) -> String {
    const LETTERS: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
    let mut o = String::new();
    for i in (0..10).rev() {
        o.push(LETTERS[(id >> (5 * i) & 31) as usize] as char);
        if i == 5 {
            o.push('-');
        }
    }
    o
}

/// What the parts leave on the table for each other. None of it is kept.
#[derive(Default)]
pub struct Desk {
    /// Peas it has earned that have not been seen to drop into the jar yet.
    pub fresh: u32,
    /// So many snacks it has caught in the game that goes on.
    pub caught: u32,
    /// An act would like this photograph: `card::develops` draws it, and puts it into `print` before the next step.
    pub wants: Option<card::Shot>,
    pub print: Option<(card::Shot, Canvas)>,
    /// People have asked for its card: the next `Pet::portrait` is that.
    pub card: bool,
    /// They have been away for days, or it is to look as if (acts/care/back.rs).
    pub webs: bool,
    /// When it had one of its habits last (temper.rs; unix seconds).
    pub habit: f64,
    /// The time machine has gone a year ahead (later.rs): what it has there, and what stands in its corner, is not real.
    pub ahead: bool,
    /// It has taken this out of its corner for now (0: one of its peas); an act says so in every step.
    pub lent: Option<u8>,
    /// This one there gets a knock.
    pub knocks: Option<u8>,
    /// So many seconds until it is up to something again while nobody is there (later.rs).
    pub rests: f32,
}

/// What is on it that is no part of any act: a shell on its head, a web.
#[derive(Default)]
pub struct Looks {
    pub body: body::Look,
    pub care: care::Look,
}

/// How things stood in the last step.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct Seen {
    /// Something was looked at. (After a start and after the time machine nothing is new.)
    pub on: bool,
    egg: bool,
    cares: u32,
    meals: u32,
    touched: u32,
    jumps: u32,
    game: f64,
    record: u32,
    home: f64,
    times: [u32; SLOTS],
    own: usize,
    class: u8,
    ail: u8,
    stage: Option<Stage>,
    /// Jumps before the game that goes on; meals today, and which day that is.
    before: u32,
    ate: (u32, u32),
    /// It has all the peas there are in a day, and has not said so yet.
    full: bool,
}
impl Seen {
    fn now(p: &Pet) -> Seen {
        let (m, was) = (&p.memory, &p.seen);
        Seen {
            on: true,
            egg: m.born <= 0.0,
            cares: p.mood.cares,
            meals: m.meals,
            touched: m.touched,
            jumps: m.jumps,
            game: p.mood.games.last().copied().unwrap_or(0.0),
            record: m.rope_best,
            home: m.home,
            times: std::array::from_fn(|i| m.deeds[i].times),
            own: m.grow.own.len(),
            class: m.grow.class,
            ail: m.grow.ail.map_or(0, |a| a.0),
            stage: Some(m.grow.stage()),
            before: if p.doing() == "rope" { was.before } else { m.jumps },
            ..*was
        }
    }
}

/// It is out of its egg: from now on it has a name, and what it calls its own.
fn hatched(p: &mut Pet) {
    let (born, now) = (p.memory.born, p.now);
    let day = today(now.later(born - now.unix));
    // (Of its own dice, or every afternoon would be another one because of that.)
    let mut dice = p.rng.clone();
    let id = (dice.next() as u64) << 32 | dice.next() as u64;
    let g = &mut p.memory.grow;
    g.id = ((id ^ born.to_bits().wrapping_mul(0x9E37_79B9_7F4A_7C15)) & ((1 << 50) - 1)).max(1);
    if g.own.is_empty() {
        (g.own, g.out) = (vec![0], true);
    }
    g.moment(day, 1, 0);
    g.moments.iter_mut().filter(|q| q.kind == 1).for_each(|q| q.day = day);
}
/// The program has started (`Pet::begin`).
pub(crate) fn begins(p: &mut Pet) {
    p.seen.on = false;
    if p.memory.born > 0.0 {
        if p.memory.grow.id == 0 {
            hatched(p);
        }
    } else if p.raises && body::READY {
        let g = &mut p.memory.grow;
        (g.young, g.stage, g.own, g.out) = (true, 0, vec![0], true);
    }
}

/// So many peas for it, as far as there are any left today.
pub fn pays(p: &mut Pet, n: u32) {
    let g = &mut p.memory.grow;
    let n = n.min(PEAS.saturating_sub(g.today) as u32);
    g.made = g.made.saturating_add(n);
    g.today += n as u8;
    p.seen.full |= n > 0 && g.today == PEAS;
    p.desk.fresh += n;
}
/// Today it has had this, too: the first time that lets it grow.
fn grows(p: &mut Pet, bit: u8) {
    let g = &mut p.memory.grow;
    if g.got & bit == 0 {
        g.got |= bit;
        if g.young {
            g.up += 1;
            p.soft.bounce(-0.8);
        }
    }
}
/// For the first time today it has done this: `bit` of `Grow::did`.
fn earns(p: &mut Pet, bit: usize, peas: u32) {
    if p.memory.grow.did >> bit & 1 == 0 {
        p.memory.grow.did |= 1 << bit;
        pays(p, peas);
    }
}

/// In every step: what has become more since the last one is put down; and the parts do theirs.
pub(crate) fn tend(p: &mut Pet, dt: f32, went: Vec2) {
    let now = Seen::now(p);
    let was = std::mem::replace(&mut p.seen, now);
    if was != now && !now.egg && p.skew == 0.0 {
        if was.on && was.egg {
            hatched(p);
            p.ask(Ask::Save);
        } else if was.on && books(p, &was, &now) {
            p.ask(Ask::Save);
        }
    }
    later::tend(p, dt);
    nest::tend(p, dt, went);
    care::tend(p, dt);
    card::develops(p);
}
/// True: that is worth being written down at once.
#[optimize(size)]
fn books(p: &mut Pet, was: &Seen, now: &Seen) -> bool {
    let (t, wear, few) = (p.now, p.memory.wear, |n: u32| n.min(9999) as u16);
    let day = today(t);
    let last = std::mem::replace(&mut p.memory.grow.day, day);
    if last != day {
        let g = &mut p.memory.grow;
        (g.got, g.did, g.today) = (0, 0, 0);
    }
    let before = p.memory.grow.clone();
    if now.cares != was.cares {
        if p.memory.grow.got & 1 == 0 {
            grows(p, 1);
            pays(p, 1);
            p.memory.grow.days += 1;
            let days = p.memory.days(t.unix);
            let feast = Feast::today(t, &p.memory).is_some() || crate::lines::festival(t).is_some();
            let g = &mut p.memory.grow;
            if last > 0 && day >= last + 3 {
                g.note(day, 70, few(day - last));
            }
            if feast {
                g.note(day, 90, 0);
            }
            // (Whoever was not there on that day hears of it one or two days later; of days long gone there is no photograph.)
            for (i, n) in [7, 30, 100, 365].into_iter().enumerate() {
                let kind = 9 + i as u16;
                if (n..n + 3).contains(&days) && g.moments.iter().all(|q| q.kind != kind) {
                    g.moment(day, kind, wear);
                    g.note(day, 91, few(n));
                }
            }
        }
        let n = few(p.memory.pinched(t));
        p.memory.grow.note(day, 1, n);
    }
    if now.meals > was.meals {
        grows(p, 2);
        let n = if was.ate.0 == day { was.ate.1 } else { p.memory.grow.pages.last().filter(|q| q.day == day && q.what == 2).map_or(0, |q| q.n as u32) } + now.meals - was.meals;
        p.seen.ate = (day, n);
        p.memory.grow.note(day, 2, few(n));
    }
    // A step at school is worth more than anything else; one that leads nowhere is a deed like others.
    let on = now.class > was.class;
    if on {
        let (class, lesson) = (was.class / 4, was.class % 4);
        let exam = lesson == 3;
        pays(p, if exam { 8 } else { 3 });
        let g = &mut p.memory.grow;
        if exam {
            g.note(day, 41, class as u16 + 1);
            g.moment(day, 4 + class as u16, wear);
            g.gain(13 + class);
        } else {
            g.note(day, 40, (3 * class + lesson) as u16 + 1);
        }
    }
    for (k, d) in DEEDS.iter().enumerate().filter(|(k, _)| now.times[*k] > was.times[*k]) {
        grows(p, 4);
        if on && d.name == "school" {
            p.memory.grow.did |= 1 << k;
        } else {
            earns(p, k, worth(d.name).1);
        }
        let g = &mut p.memory.grow;
        g.note(day, 100 + k as u16, few(now.times[k]));
        if was.times[k] == 0 {
            g.moment(day, 100 + k as u16, wear);
        }
    }
    if now.game != was.game {
        if let Some((bit, n)) = match p.doing() {
            "rope" => Some((30, now.jumps - was.before.min(now.jumps))),
            "catch" => Some((31, p.desk.caught)),
            _ => None,
        } {
            grows(p, 4);
            earns(p, bit, 1);
            p.memory.grow.note(day, bit as u16, few(n));
        }
    }
    let g = &mut p.memory.grow;
    if now.record > was.record && was.record > 0 {
        g.moment(day, 7, wear);
    }
    if now.home > was.home && now.home > 0.0 {
        g.moment(day, 8, wear);
    }
    for item in g.own.iter().skip(was.own).copied().filter(|k| (1..12).contains(k)).collect::<Vec<_>>() {
        g.note(day, 50, item as u16);
        g.moment(day, 13, wear);
    }
    if now.ail > 0 && was.ail == 0 {
        g.note(day, 60, now.ail as u16);
        if now.ail == 1 {
            g.moment(day, 14, wear);
        }
    }
    if now.stage > was.stage && was.stage.is_some() {
        let n = now.stage.map_or(0, |s| s as u16);
        g.note(day, 80, n);
        g.moment(day, 1 + n, wear);
        // The last of its shell.
        g.gain(12);
    }
    // (How often it was pinched today is written down with everything else.)
    let same = |a: &Page, b: &Page| (a.day, a.what) == (b.day, b.what);
    let quiet = before.pages.len() == g.pages.len() && before.pages.iter().zip(&g.pages).all(|(a, b)| same(a, b));
    !quiet || before != Grow { pages: before.pages.clone(), ..g.clone() }
}

/// It stands about, somebody is there, and there is nothing else (`brain::urge`): is there anything to be seen of all this?
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    if let Some(a) = molt::due(p).or_else(|| care::due(p)).or_else(|| deliver::due(p)) {
        return Some(a);
    }
    if nest::READY && p.settings.talk {
        if std::mem::take(&mut p.memory.grow.owes) {
            p.ask(Ask::Save);
            return Some(Box::new(account::Account::new("grow.first")));
        }
        if std::mem::take(&mut p.seen.full) {
            return Some(Box::new(account::Account::new("grow.count")));
        }
    }
    temper::due(p).or_else(|| later::due(p)).or_else(|| old::due(p))
}

/// Is what this line of the menu stands for there already?
pub fn ready(line: u32) -> bool {
    match line {
        id::BOOK | id::ALBUM | id::CARD => notebook::READY,
        id::CURE => care::READY,
        id::SHOW_OFF => school::READY,
        id::SMALL..=id::HALF => body::READY,
        id::AHEAD => later::READY,
        id::NEST | id::BUY..id::TOWN => nest::READY,
        _ => false,
    }
}
/// They have chosen a line that needs it (`Wish::Grow`).
pub(crate) fn grant(p: &mut Pet, line: u32) -> Option<Box<dyn Act>> {
    match line {
        _ if !ready(line) => None,
        id::BOOK | id::ALBUM => notebook::opens(p, line == id::ALBUM),
        id::CURE => care::cures(p),
        id::SHOW_OFF => skill::shows(p),
        id::BUY..id::PUT => shop::buys(p, (line - id::BUY) as u8),
        _ => None,
    }
}

/// What it says by occasion: the names begin with that of the part, and there are four lines at least for each (lines.rs has the rules,
/// and tests them here, too).
pub type Says = &'static [(&'static str, &'static [&'static str])];
const SAYS: Says = &[
    ("grow.first", &["以前的活，也该结账了。", "这抽屉一直在，你没问。", "我攒的。不是给你看的。", "别翻。……翻吧，很乱。"]),
    ("grow.count", &["今天的份，我自己记了。", "豆子我数过，反正够。", "记账的是我，赖账的也是。", "够了，再多我背不动。"]),
];
pub const ALL_SAYS: &[Says] = &[
    crate::town::tang::words::SAYS, SAYS, body::SAYS, skill::SAYS, nest::SAYS, care::SAYS, notebook::SAYS, temper::SAYS, old::SAYS, later::SAYS, plate::SAYS, visit::SAYS, post::SAYS,
    #[cfg(not(target_arch = "wasm32"))]
    crate::acts::claw::SAYS,
];

/// One of its lines for the occasion (a `%` in it stands for a number, and whoever says it puts that there); all come once before one comes again.
pub fn line(occasion: &str, bags: &mut Bags, rng: &mut Rng) -> &'static str {
    let Some((name, all)) = ALL_SAYS.iter().flat_map(|s| s.iter()).find(|s| s.0 == occasion) else {
        debug_assert!(false, "{occasion}");
        return "";
    };
    all[bags.draw(name, all.len(), rng)]
}
/// Says one of them.
pub fn tell(c: &mut Ctx, occasion: &str) {
    let words = line(occasion, c.bags, c.rng);
    c.say(words);
}
/// The same where there is no act.
pub(crate) fn says(p: &mut Pet, occasion: &str) {
    let words = line(occasion, &mut p.bags, &mut p.rng);
    p.bubble.say(words);
}
