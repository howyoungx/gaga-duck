//! Once it is grown the days go on: what still comes then, years later, too. Nobody hears of any of it
//! before it is there, and whatever has been missed comes on another day.
//!
//! When what has been is in `Grow::late`: the year it last tried its shell on, the day it last looked at a pea, the day its egg came. And in
//! `Grow::came`: the day on which a thing came last (one on a day), and how often it has added to its ball of fluff.
use super::nest::{self, Slot};
use super::{nature, temper, Grow, Says, Stage, NATURES};
use crate::acts::keeps::{Keeps, What};
use crate::acts::Act;
use crate::memory::Memory;
use crate::mood::{today, Band};
use crate::pet::Pet;
use crate::util::Now;

/// Sheet 83 is done: all that comes by itself, and the time machine goes a year ahead.
pub const READY: bool = true;

/// Things 16 to 23, as the menu calls them. (The last six it makes itself: one for each of `super::NATURES`.)
pub const NAMES: [&str; 8] = ["纸板的你", "毛团", "没字的书", "牙签杠铃", "倒着的奖杯", "玉米小像", "半根弹簧", "面团脸"];
pub const YOU: u8 = 16;
pub const FLUFF: u8 = 17;
/// Its shell, that it has had since it has grown; its egg.
pub const SHELL: u8 = 12;
pub const EGG: u8 = 8;
/// So many days together until the cardboard comes; the fluff, once it is grown; and then once more, and so often in all.
const BOX: u32 = 20;
const SHEDS: u32 = 9;
const AGAIN: u32 = 30;
pub const RINGS: u32 = 12;
/// People have been away for so long; so long it is up to something then, at most, and so long it rests from that (seconds).
const AWAY: f32 = 300.0;
pub(crate) const LONG: f32 = 900.0;
const RESTS: f32 = 600.0;
const DAYS: f64 = 366.0;

/// So many years old it is today, if this is the day on which it hatched.
fn years(m: &Memory, now: Now) -> Option<u32> {
    let born = now.later(m.born - now.unix);
    // (Whoever is born on the 29th of February does not wait four years.)
    let day = |n: Now| if (n.month, n.day) == (2, 29) { (2, 28) } else { (n.month, n.day) };
    let n = ((now.date() as f64 - born.date() as f64) / 365.2425).round() as u32;
    (m.born > 0.0 && now.hour >= 5 && day(born) == day(now) && n > 0).then_some(n)
}
/// The number of that year: it has been in it, or not.
fn year(m: &Memory, n: u32) -> u32 {
    1970 + (m.born / 31_556_952.0) as u32 + n
}
/// It has added to its fluff by now so often: once when it had been grown for nine days, and once in thirty since then.
fn rings(g: &Grow) -> u32 {
    // (It had seen so many days of that by then, if we have seen it grow.)
    let grown = if g.moments.iter().any(|q| q.kind == 3) { 21 } else { 0 };
    g.days.checked_sub(grown + SHEDS).map_or(0, |d| (1 + d / AGAIN).min(RINGS))
}
/// What it would make now: there is no help any more, that is how it is (temper.rs).
fn makes(m: &Memory) -> Option<u8> {
    let (main, deep) = temper::shows(m)[0];
    Some(made(main + 1)).filter(|no| deep == 3 && !m.grow.has(*no))
}
/// (Of one that has not made up its mind there is nothing but a face.)
fn made(nature: usize) -> u8 {
    17 + if nature == 0 { NATURES.len() - 1 } else { nature } as u8
}
/// So many weeks its egg has been coming nearer. (In the time machine that has not moved.)
pub(crate) fn weeks(p: &Pet) -> u32 {
    let came = p.memory.grow.late[2];
    if came == 0 || p.skew != 0.0 { 0 } else { (today(p.now).saturating_sub(came) / 7).min(5) }
}
fn free(p: &Pet) -> bool {
    READY && p.skew == 0.0 && p.memory.born > 0.0 && p.memory.grow.stage() == Stage::Grown && p.sign.is_none()
}
/// It has it now. If its corner is full, the oldest one there makes way.
pub(crate) fn gets(g: &mut Grow, no: u8, day: u32) {
    g.gain(no);
    g.came[0] = day;
    if !g.set.contains(&no) {
        nest::sets(g, no);
    }
}

/// It stands about, and somebody is there (`grow::due`).
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    if !free(p) {
        return None;
    }
    let (m, day) = (&p.memory, today(p.now));
    let g = &m.grow;
    let what = if let Some(n) = years(m, p.now).filter(|n| year(m, *n) > g.late[0]) {
        What::Shell(n, year(m, n))
    } else if weeks(p) >= 5 && matches!(nest::slot(p, EGG), Slot::At(..)) && g.set.contains(&EGG) {
        What::Egg
    } else if g.came[0] >= day {
        return None;
    } else if rings(g) > g.came[1] {
        // (The first one is the first one, however late; of what it has missed later on it makes one.)
        What::Fluff(if g.came[1] == 0 { 1 } else { rings(g) })
    } else {
        What::Made(makes(m)?)
    };
    act(p, what, true)
}
/// None: its corner is not up yet, and it waits for that.
fn act(p: &mut Pet, what: What, real: bool) -> Option<Box<dyn Act>> {
    // (Its shell it takes from there only if it stands there.)
    if matches!(what, What::Shell(..)) && !p.memory.grow.set.contains(&SHELL) {
        return Some(Box::new(Keeps::new(what, None, real)));
    }
    match nest::slot(p, what.thing()) {
        Slot::Soon if real => None,
        Slot::At(side, at) => Some(Box::new(Keeps::new(what, Some((side, at)), real))),
        _ => Some(Box::new(Keeps::new(what, None, real))),
    }
}
/// In every step, before its corner is looked after: when they have been away for a while, it is up to something.
pub(crate) fn tend(p: &mut Pet, dt: f32) {
    let day = today(p.now);
    let egg = p.memory.grow.has(EGG) && p.skew == 0.0;
    if egg && p.memory.grow.late[2] == 0 {
        p.memory.grow.late[2] = day;
    }
    p.desk.rests = (p.desk.rests - dt).max(0.0);
    let w = p.world;
    if w.quiet < AWAY || p.desk.rests > 0.0 || p.doing() != "idle" || w.hush || p.hidden || p.held() || !free(p) || p.bedtime() || p.brooding().is_some() || p.gone().is_some() || p.mood.band() < Band::Calm {
        return;
    }
    let g = &p.memory.grow;
    let (first, plays) = (!g.has(YOU) && g.days >= BOX && g.came[0] < day, g.has(YOU));
    let peas = g.peas() > 0 && day >= g.late[1] + 3 && matches!(nest::slot(p, 0), Slot::At(..));
    let what = if first {
        What::You(false)
    } else if peas && (!plays || p.rng.chance(0.5)) {
        What::Peas
    } else if plays {
        What::You(true)
    } else {
        return;
    };
    if let Some(a) = act(p, what, true) {
        p.desk.rests = LONG + RESTS;
        p.play(a, 0.4);
    }
}
/// The time machine: a year from now. What it has and what stands in its corner is not real there: `Pet::present` gives it back what it had.
pub(crate) fn ahead(p: &mut Pet) {
    // (What they have bought at another hour before that, they have bought.)
    let real = p.real();
    if let Some(b) = &mut p.before {
        b.memory = real;
    }
    p.desk.ahead = true;
    p.jump(DAYS * 86_400.0, false);
    let own = made(nature(&p.memory));
    let day = today(p.now);
    let g = &mut p.memory.grow;
    (g.young, g.days, g.out, g.set) = (false, g.days.max(300), true, vec![]);
    [YOU, own, FLUFF].into_iter().for_each(|no| gets(g, no, day));
    g.came[1] = RINGS;
    if p.hidden || p.asleep() || p.holds() {
        return;
    }
    p.soft.bounce(-1.2);
    let years = 1 + ((p.now.unix - DAYS * 86_400.0 - p.memory.born).max(0.0) / 31_556_952.0) as u32;
    if let Some(a) = act(p, What::Shell(years, 0), false) {
        p.grounded(a);
    }
}

pub const SAYS: Says = &[
    ("later.you", &["在修东西。", "他比你准时。", "这是工具，不是你。", "他捏得比较轻。", "你俩，他话少。"]),
    ("later.fluff", &["我弟。随我，圆。", "他说你好。他说的。", "他不爱说话。随我。", "别捏他，捏我。"]),
    ("later.made", &["本来就在那儿。", "捡的。胶水没干。", "做工不错，不知是谁。", "不卖。也没人买。"]),
    ("later.shell", &["壳缩水了。", "当年住得下我。", "我没长，是它没长。", "试一下而已。"]),
    ("later.egg", &["它自己滚来的。", "我没抱，是它冷。", "别看它，它害羞。", "顺手盖一下。"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Now;

    /// What is to be seen there in a year is not real; what they have bought at another hour before that is.
    #[test]
    fn a_year_ahead_gives_nothing_away() {
        let now = Now { unix: 1.8e9, hour: 15, month: 1, day: 15, weekday: 5, ..Now::default() };
        let mut p = Pet::new(1, now);
        p.load("gaga 1\nborn 1790000000\ngrow 1\ngrow.id 5\nown 0\nown 5\nset 5\nnest 0\npea.made 80\n");
        p.begin();
        p.jump(3600.0, false);
        p.memory.grow.gain(3);
        p.memory.grow.spent = 40;
        ahead(&mut p);
        let g = &p.memory.grow;
        assert!(g.has(16) && g.has(17) && g.set.len() == 3 && g.out && p.doing() == "keeps", "{:?} {}", g.set, p.doing());
        let mut q = Pet::new(2, now);
        q.load(&p.save());
        p.present();
        for g in [&p.memory.grow, &q.memory.grow] {
            assert_eq!((&g.own[..], &g.set[..], g.out, g.spent), (&[0, 5, 3][..], &[5][..], false, 40));
        }
        assert!(!p.desk.ahead && p.now.unix == now.unix);
    }
}
