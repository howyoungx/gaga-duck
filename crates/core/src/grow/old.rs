//! Old accounts: which page of its diary it brings up again, and what it says to that. Every number is true,
//! and whatever it is accused of the duck has made up. What it has told already is in `Grow::told`: when it did so last and in which way
//! (`day * 4 + way`), and the days of the last eight pages that were about.
use super::diary::dice;
use super::{line, shop, Moment, Page, Says};
use crate::acts::recall::{Recall, Way};
use crate::acts::together::DEEDS;
use crate::acts::Act;
use crate::memory::Memory;
use crate::mood::today;
use crate::pet::{Ask, Pet};
use crate::util::Rng;

/// Sheet 81 is done: now and then it settles an old account.
pub const READY: bool = true;

/// What is so many days old is not old yet; and before they know each other that long there are no accounts.
const FRESH: u32 = 3;
/// Days on which it remembers for sure.
const ROUND: [u32; 4] = [7, 30, 100, 365];

/// It stands about, and somebody is there (`grow::due`). (Asked in every step.)
pub(crate) fn due(p: &mut Pet) -> Option<Box<dyn Act>> {
    let (day, last) = (today(p.now), p.memory.grow.told[0]);
    if !READY || !p.settings.talk || last > 0 && day == last / 4 || p.memory.days(p.now.unix) <= FRESH {
        return None;
    }
    // At some time of the day, when they have been there for a while: ten minutes, or an hour.
    let u = dice(p.memory.grow.id, day * 2 + 1);
    if p.mood.seen < 0.15 + (u % 100) as f32 * 0.009 {
        return None;
    }
    let g = &p.memory.grow;
    let round = g.pages.iter().any(|q| ROUND.contains(&day.wrapping_sub(q.day)) && fits(g.told, q));
    if !round && (u / 100 % 2 == 0 || last > 0 && day.abs_diff(last / 4) < 2) {
        return None;
    }
    let (way, of) = picks(&p.memory, day, &mut p.rng)?;
    let told = &mut p.memory.grow.told;
    told[1..].rotate_right(1);
    (told[0], told[1]) = (day * 4 + way as u32, match of { Of::Page(q) => q.day, Of::Moment(m) => m.day });
    p.ask(Ask::Save);
    Some(Box::new(recalls(p, way, of)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Page(Page),
    Moment(Moment),
}
/// It has not brought that up lately, and has something to say to it.
fn fits(told: [u32; 9], q: &Page) -> bool {
    !told[1..].contains(&q.day) && occasion(q).is_some()
}
/// The three ways take turns; where there is nothing for this one it is the next.
fn picks(m: &Memory, day: u32, rng: &mut Rng) -> Option<(Way, Of)> {
    let g = &m.grow;
    let old = |d: u32| d + FRESH <= day;
    let turn = g.told[0] % 4 + 1;
    (turn..turn + 3).find_map(|k| match k % 3 {
        2 => {
            // As small as there is one.
            let mut all: Vec<_> = g.moments.iter().filter(|q| old(q.day) && !g.told[1..].contains(&q.day)).copied().collect();
            let least = all.iter().map(|q| q.stage).min()?;
            all.retain(|q| q.stage == least);
            Some((Way::Photo, Of::Moment(*rng.pick(&all))))
        }
        k => {
            let all: Vec<_> = g.pages.iter().filter(|q| old(q.day) && fits(g.told, q)).copied().collect();
            let round = all.iter().find(|q| ROUND.contains(&(day - q.day))).copied();
            // The larger the number, the longer it remembers.
            let much = |q: &Page| 4.0 + q.n.min(20) as f32;
            let mut u = rng.unit() * all.iter().map(much).sum::<f32>();
            let page = round.or_else(|| all.iter().find(|q| { u -= much(q); u < 0.0 }).or(all.last()).copied())?;
            Some((if k == 0 { Way::Passing } else { Way::Book }, Of::Page(page)))
        }
    })
}
/// The play for that, and all its words.
fn recalls(p: &mut Pet, way: Way, of: Of) -> Recall {
    let day = match of { Of::Page(q) => q.day, Of::Moment(m) => m.day };
    let nth = format!("第{}天", p.memory.days(p.now.unix).saturating_sub(today(p.now).saturating_sub(day)).max(1));
    let (words, entry, shot) = match of {
        Of::Page(q) => (line(occasion(&q).unwrap_or("old.deed"), &mut p.bags, &mut p.rng).replace('%', &q.n.to_string()), entry(&q), None),
        Of::Moment(m) => (line("old.photo", &mut p.bags, &mut p.rng).to_string(), String::new(), Some(m.into())),
    };
    Recall::new(way, words, nth, entry, shot)
}
/// For the studio: thirty-seven pinches, or a photograph of a ball of fluff.
pub(crate) fn sample(way: Way) -> Recall {
    let shot = super::card::Shot { kind: 1, day: 1, wear: 0, stage: 0 };
    let words = if way == Way::Photo { "那是我表弟。" } else { "那天捏我37下，记着呢。" };
    Recall::new(way, words.into(), "第12天".into(), "捏脸 37下".into(), (way == Way::Photo).then_some(shot))
}

/// Which lines are about such a page. None: there is nothing to be made of it.
fn occasion(q: &Page) -> Option<&'static str> {
    Some(match q.what {
        // (Where the lines tell how often, that has to be more than never.)
        1 | 2 | 30 | 31 | 70 | 91 if q.n == 0 => return None,
        1 => "old.pinch",
        2 => "old.eat",
        30 => "old.rope",
        31 => "old.snack",
        40 | 41 => "old.school",
        50 => "old.bought",
        60 => "old.ail",
        70 => "old.away",
        80 => "old.grew",
        91 => "old.days",
        100.. if DEEDS.len() > q.what as usize - 100 => "old.deed",
        _ => return None,
    })
}
/// What stands in its book.
fn entry(q: &Page) -> String {
    let n = q.n;
    match q.what {
        1 => format!("捏脸 {n}下"),
        2 => format!("吃饭 {n}顿"),
        30 => format!("跳绳 {n}下"),
        31 => format!("零食 {n}个"),
        40 => format!("上课 第{n}节"),
        41 => "考试".into(),
        50 => shop::name(n as u8).unwrap_or("新东西").into(),
        60 => "难受".into(),
        70 => format!("不在 {n}天"),
        80 => "长高".into(),
        91 => format!("满{n}天"),
        k => DEEDS.get((k as usize).wrapping_sub(100)).map_or(String::new(), |d| d.menu.into()),
    }
}

pub const SAYS: Says = &[
    ("old.pinch", &["那天捏我%下，记着呢。", "%下。脸到现在还圆。", "第%下是偷袭，不算你赢。", "捏了%下，一下没打折。"]),
    ("old.eat", &["那天%顿，你说随便吃的。", "%顿里有一顿是替你吃的。", "喂了%顿，是你先动的手。", "那天%顿，碗还没跟你算。"]),
    ("old.rope", &["那天%下，绳子还欠我一下。", "跳了%下，地板要收租的。", "%下都是我跳的，你光数。", "那天%下，你数漏了一下。"]),
    ("old.snack", &["接了%个，有一个没熟。", "那天%个零食，是你扔歪的。", "%个都接了，你没夸够。", "%个都打中我嘴，你瞄的。"]),
    ("old.school", &["那天上课，你偷看我卷子。", "黑板那笔账，算你头上。", "学费我垫的，你慢慢还。", "那天你迟到了，我帮你瞒着。"]),
    ("old.bought", &["那天花的豆子，有你一半。", "东西是你挑的，灰归你擦。", "送货那天，你只动了嘴。", "那天的盒子，你没给我钻够。"]),
    ("old.ail", &["那天难受的是我，忙的是你。", "那天我没事，是你紧张。", "照看费还没结，不急。", "那天我歪了，你也没扶正。"]),
    ("old.away", &["那%天，我一点没数。", "%天。墙是我替你看的。", "那%天的门，是我守的。", "%天没人，我和墙闹翻了。"]),
    ("old.grew", &["那天我长高，你没敬礼。", "长个儿那天，你说是鞋厚。", "那天地板低了，是你踩的。", "我一夜长大，你也没拦。"]),
    ("old.days", &["第%天那天，你忘了鼓掌。", "满%天那天，蛋糕没我的。", "那天%天整，你没起立。", "第%天，你站歪了。"]),
    ("old.deed", &["那次是我让你的。", "别装，那天你也在。", "那天谁先笑的，心里清楚。", "那天收拾的是我，你先溜的。"]),
    ("old.photo", &["那是我表弟。", "照片会缩水，不是我小。", "拍糊了，没什么好看的。", "底下？底下没有东西。"]),
    ("old.settle", &["利息，一根玉米。", "过期了也算。", "我不记仇，我记页码。", "划了。本子没划。"]),
    ("old.poked", &["行，销了。", "戳一下抵一笔，算你会。", "好好好，没这回事。", "撕了。……撕的是下一页。"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn page(day: u32, what: u16, n: u16) -> Page {
        Page { day, what, n }
    }
    #[test]
    fn it_brings_up_what_is_old_and_true_and_not_the_same_again() {
        let (mut m, mut rng) = (Memory::default(), Rng::new(3));
        assert_eq!(picks(&m, 1000, &mut rng), None);
        // Nothing to be made of these, or too fresh.
        m.grow.pages = vec![page(100, 1, 0), page(101, 90, 0), page(102, 30, 0), page(103, 999, 4), page(998, 1, 40)];
        assert_eq!(picks(&m, 1000, &mut rng), None);
        m.grow.pages.extend([page(970, 2, 3), page(980, 30, 200), page(985, 1, 37)]);
        for _ in 0..20 {
            // A month ago to the day.
            assert_eq!(picks(&m, 1000, &mut rng), Some((Way::Book, Of::Page(page(970, 2, 3)))));
        }
        m.grow.told[1] = 970;
        let got: Vec<_> = (0..200).filter_map(|_| picks(&m, 1000, &mut rng)).collect();
        assert!([980, 985].iter().all(|d| got.iter().any(|g| matches!(g.1, Of::Page(q) if q.day == *d))) && got.len() == 200, "{got:?}");
        assert!(got.iter().all(|g| matches!(g.1, Of::Page(q) if q.day >= 980 && q.day <= 985)));
        // After its book a photograph is due, the smallest there is; and where there is none the two others take turns.
        m.grow.told[0] = 999 * 4 + Way::Book as u32;
        assert_eq!(picks(&m, 1000, &mut rng).map(|q| q.0), Some(Way::Passing));
        m.grow.moments = vec![Moment { day: 900, kind: 3, wear: 0, stage: 2 }, Moment { day: 890, kind: 2, wear: 0, stage: 1 }];
        assert_eq!(picks(&m, 1000, &mut rng), Some((Way::Photo, Of::Moment(m.grow.moments[1]))));
    }
    #[test]
    fn every_page_has_an_entry_and_words() {
        for what in 0..=200 {
            for n in [0, 1, 3, 400] {
                let q = page(5, what, n);
                if let Some(o) = occasion(&q) {
                    assert!(SAYS.iter().any(|s| s.0 == o), "{o}");
                    assert!((2..=9).contains(&entry(&q).chars().count()), "{}", entry(&q));
                }
            }
        }
    }
}
