//! What it has become shows in what it does by itself: which one it is most, how much so, and what that changes.
//! It is worked out from what they have done together (`super::scores`); only the day it became that one is kept (`Grow::temper`).
use super::{line, nature, says, scores, Says};
use crate::acts::habit::Habit;
use crate::acts::Act;
use crate::lines::festival;
use crate::memory::Memory;
use crate::mood::{today, Band};
use crate::pet::{Ask, Pet};
use crate::util::Now;

/// Sheet 81 is done: people can see what it is like.
pub const READY: bool = true;

/// So much of something it has to be for that to show, for people to know it by that, and for there to be no help any more.
const DEEP: [u32; 3] = [3, 12, 30];
/// The chance of its habit when it would do a little thing, by how deep that goes; another one it has a third as often.
const OFTEN: [f32; 3] = [1.0 / 12.0, 1.0 / 7.0, 1.0 / 4.0];
/// Not again within so many seconds.
const REST: f64 = 120.0;
/// It is another one only if it is so much more of that, and once in so many days.
const MORE: u32 = 3;
const MONTH: u32 = 30;

/// What each of them (`NATURES`, without the first) does more often than others: gestures, and films (acts/big).
const LEANS: [&[&str]; 6] = [
    &["eyelook", "nod", "book", "window"], &["wingsup", "shake", "rope"], &["preen", "wagback", "snow"],
    &["smack", "dabble", "cocoa"], &["toes", "oneleg", "butterfly"], &["scratch", "weight", "bubbles"],
];
/// What it says to that, one after the other.
pub(crate) const TELLS: [&str; 6] = ["temper.read", "temper.strong", "temper.grand", "temper.eat", "temper.hop", "temper.soft"];

/// 0 nothing is to be seen of it yet, 3 there is no help.
fn deep(score: u32) -> u8 {
    DEEP.iter().filter(|d| score >= **d).count() as u8
}
/// The one that it is, and the one that it is besides: which (by its place in `scores`), and how deep that goes.
pub(crate) fn shows(m: &Memory) -> [(usize, u8); 2] {
    let all = scores(m);
    // (As long as it has not turned into another one before their eyes it is the one that it was.)
    let main = match m.grow.temper.0 as usize { 0 => nature(m), k => k };
    if main == 0 {
        return [(0, 0); 2];
    }
    let other = (0..all.len()).filter(|k| k + 1 != main).fold(0, |a, k| if a + 1 == main || all[k] > all[a] { k } else { a });
    [main - 1, other].map(|k| (k, deep(all[k])))
}

/// Is it time for its little habit? It throws its own dice for that (`gesture::small`).
pub(crate) fn habit(p: &mut Pet) -> Option<Box<dyn Act>> {
    let [(main, much), (other, less)] = shows(&p.memory);
    if !READY || much == 0 || p.mood.band() < Band::Calm || (0.0..REST).contains(&(p.now.unix - p.desk.habit)) {
        return None;
    }
    let (often, u) = (OFTEN[much as usize - 1], p.rng.unit());
    let (what, much) = if u < often { (main, much) } else if less > 0 && u < often * 4.0 / 3.0 { (other, less) } else { return None };
    p.desk.habit = p.now.unix;
    Some(Box::new(Habit::new(what, much)))
}
/// So many times as often as anybody else it does that: a gesture (acts/gesture.rs) or a little film (acts/big).
pub(crate) fn leans(m: &Memory, name: &str) -> f32 {
    if !READY {
        return 1.0;
    }
    shows(m).iter().zip([0.5, 0.2]).map(|(q, by)| if q.1 > 0 && LEANS[q.0].contains(&name) { 1.0 + by * q.1 as f32 } else { 1.0 }).product()
}
/// It would say something by itself now (`brain::next`). True: it has, and that was about what it is like.
pub(crate) fn talks(p: &mut Pet) -> bool {
    let [(main, much), (other, less)] = shows(&p.memory);
    if !READY || much == 0 || p.mood.band() < Band::Calm || festival(p.now).is_some() || !(5..23).contains(&p.now.hour) {
        return false;
    }
    // (A belly that has been empty for hours has something to say as well.)
    let often = if much == 3 { 0.5 } else { 0.34 } * if p.mood.fed(p.now) { 1.0 } else { 0.6 };
    if !p.rng.chance(often) {
        return false;
    }
    let what = if less > 0 && p.rng.chance(0.25) { other } else { main };
    says(p, TELLS[what]);
    true
}
/// It stands about, and somebody is there (`grow::due`): it has become another one, say.
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (now, day) = (nature(&p.memory), today(p.now));
    let (was, since) = (p.memory.grow.temper.0 as usize, p.memory.grow.temper.1);
    if !READY || now == 0 || now == was || was > 0 && day.abs_diff(since) < MONTH {
        return None;
    }
    if was > 0 {
        // It sleeps on it: what they have done today does not count yet.
        let all = morning(&p.memory, p.now);
        if all[now - 1] < all[was - 1] + MORE {
            return None;
        }
    }
    p.memory.grow.temper = (now as u8, day);
    p.ask(Ask::Save);
    if was == 0 {
        return None;
    }
    let words = if p.settings.talk { line("temper.turns", &mut p.bags, &mut p.rng) } else { "" };
    p.desk.habit = p.now.unix;
    Some(Box::new(Habit::turns(was - 1, now - 1, shows(&p.memory)[0].1, words)))
}
/// How it was when it got up today, as far as anybody can tell.
fn morning(m: &Memory, now: Now) -> [u32; 6] {
    let mut m = m.clone();
    for d in m.deeds.iter_mut().filter(|d| d.day == today(now)) {
        d.step = d.step.saturating_sub(1);
    }
    m.touched = m.touched.saturating_sub(m.pinched(now));
    scores(&m)
}

pub const SAYS: Says = &[
    ("temper.read", &["这本我看过，没字。", "我不是装的，是真看不懂。", "书说你该歇会儿。", "字太小，是字的问题。", "我看书很快，封面就够。", "学问太重，头有点歪。"]),
    ("temper.strong", &["别扶。我在举地球。", "门是我推开的。它没关。", "力气太大，只好站着不动。", "地板在我脚下，它服了。", "刚才没使劲，是它太轻。", "风是我扇的，不用谢。"]),
    ("temper.grand", &["不签名。……签一个。", "站这边，我这边贵。", "掌声可以攒着，一起给。", "不是我摆架子，是架子摆我。", "今天随便站站，也就这样。", "灯光呢？算了，我自己亮。"]),
    ("temper.eat", &["嘴自己动的，我没吃。", "嘴里？嘴里是舌头。", "我不饿，是肚子想聊天。", "闻一下不算。咽了才算。", "这是存粮，放脸上方便。", "空气今天有点咸。"]),
    ("temper.hop", &["不是我蹦，是地板弹。", "站着太费劲了。", "脚有自己的想法，我劝过。", "我没动，是你眨眼了。", "弹簧？没有。天生就松。", "刚才那下不算，重来。"]),
    ("temper.soft", &["我自己按的，不用谢。", "脸闲着也是闲着。", "软是谦虚，里面很硬的。", "坑我都编了号，别乱按。", "今天的脸还没拆封。", "手感是练出来的，我练的。"]),
    ("temper.turns", &["以前那个是我哥。", "我一直这样，你记错了。", "上个月是演的。", "改行了，别问。"]),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::together::find;

    fn after(deeds: &[(&str, u32)], touched: u32) -> Memory {
        let mut m = Memory { touched, ..Memory::default() };
        deeds.iter().for_each(|(name, n)| m.deeds[find(name).unwrap()].step = *n);
        m
    }
    #[test]
    fn it_is_what_they_have_made_of_it() {
        assert_eq!(shows(&after(&[("gym", 2)], 100)), [(0, 0); 2]);
        assert_eq!(leans(&after(&[("gym", 2)], 100), "shake"), 1.0);
        let m = after(&[("gym", 12), ("read", 30)], 300);
        assert_eq!(shows(&m), [(0, 3), (1, 2)]);
        assert_eq!(["book", "rope", "wag"].map(|n| leans(&m, n)), [2.5, 1.4, 1.0]);
        // It has not told anybody yet that it is another one now.
        let mut m = after(&[("gym", 12), ("read", 14)], 0);
        m.grow.temper = (2, 1);
        assert_eq!(shows(&m), [(1, 2), (0, 2)]);
        assert_eq!(shows(&after(&[], 180)), [(5, 1), (0, 0)]);
    }
    #[test]
    fn there_is_such_a_gesture_or_film() {
        let all = LEANS.iter().flat_map(|a| a.iter());
        all.for_each(|n| assert!(crate::acts::gesture::ALL.contains(n) || crate::acts::big::BAG.contains(n), "{n}"));
    }
}
