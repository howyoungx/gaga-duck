//! Letters on a canvas: a small round font of our own, so that it looks the same on every computer.
//!
//! Words are stamped: pictures of the letters, made once for every size, stand on whole pixels. Big numbers in games
//! grow and shrink all the time; they are drawn from fields of distances instead, at any size and place.
use crate::canvas::{ink, Canvas, Ink};
use crate::util::lerp;
use glam::Vec2;
use std::cell::RefCell;
use std::collections::HashMap;

mod digits;
mod fit;
mod letters;

use fit::{Field, Mask};
use letters::Letters;

/// Pixels of drawn letters that are kept. A bubble needs some ten thousand; when it gets more, all are thrown away.
const KEEP: usize = 600_000;
/// Rimmed letters smaller than this are stamped, too: only then are they crisp.
const SMALL: f32 = 25.0;

/// A letter for big words: its field, its width, and how much thicker it is drawn (all in sizes of the letter).
struct Big {
    field: Field,
    advance: f32,
    fat: f32,
}

/// The letters, and pictures of those that were drawn lately.
struct Shelf {
    letters: Letters,
    /// By letter, size, and width of the brim.
    masks: HashMap<(usize, u32, u32), Mask>,
    big: HashMap<char, Big>,
    pixels: usize,
}

thread_local! {
    static SHELF: RefCell<Shelf> = RefCell::new(Shelf { letters: Letters::unpack(), masks: HashMap::new(), big: HashMap::new(), pixels: 0 });
}

impl Shelf {
    /// A letter we do not have shows as a small square: better than a hole, and seen at once in tests.
    fn find(&self, c: char) -> usize {
        self.letters.find(c).or_else(|| self.letters.find('□')).unwrap_or(0)
    }
    /// Whole pixels, so that every letter begins on one.
    fn advance(&self, i: usize, size: f32) -> f32 {
        (self.letters.advance(i) * size).round()
    }
    fn tidy(&mut self) {
        if self.pixels > KEEP {
            self.masks.clear();
            self.big.clear();
            self.pixels = 0;
        }
    }
    fn mask(&mut self, i: usize, size: f32, brim: f32) -> &Mask {
        let key = (i, size.to_bits(), brim.to_bits());
        if !self.masks.contains_key(&key) {
            let m = if brim > 0.0 { fit::halo(self.mask(i, size, 0.0), brim) } else { fit::mask(self.letters.rings(i), size) };
            self.pixels += m.a.len() + 64;
            self.masks.insert(key, m);
        }
        &self.masks[&key]
    }
    fn stamp(&mut self, c: &mut Canvas, mut pen: Vec2, size: f32, brim: f32, colour: Ink, words: &str) {
        for l in words.chars() {
            let i = self.find(l);
            let m = self.mask(i, size, brim);
            c.stamp(pen.x as i32 + m.x, pen.y as i32 + m.y, m.w, &m.a, colour);
            pen.x += self.advance(i, size);
        }
    }
    fn big(&mut self, l: char) -> &Big {
        if !self.big.contains_key(&l) {
            let b = match digits::draw(l) {
                Some((field, advance)) => Big { field, advance, fat: 0.0 },
                None => {
                    let i = self.find(l);
                    // As fat as the digits, if there is room between its strokes.
                    let crowd = self.letters.rings(i).count() as f32;
                    Big { field: Field::of(self.letters.rings(i)), advance: self.letters.advance(i) + 0.03, fat: (0.052 - 0.004 * crowd).max(0.020) }
                }
            };
            self.pixels += b.field.pixels();
            self.big.insert(l, b);
        }
        &self.big[&l]
    }
}

/// Unpacks the letters (some twenty milliseconds), so that the first word does not have to wait for it.
pub fn warm() {
    has(' ');
}

/// Do we have this letter?
pub fn has(c: char) -> bool {
    SHELF.with_borrow(|s| s.letters.find(c).is_some())
}

/// Width and height of a line at `size` pixels.
pub fn measure(words: &str, size: f32) -> Vec2 {
    let w = SHELF.with_borrow(|s| words.chars().map(|c| s.advance(s.find(c), size)).sum());
    Vec2::new(w, size * 1.3)
}

/// How far below the middle of a line its letters stand: Chinese ones and capitals reach up to 0.74 of their size.
const FOOT: f32 = 0.37;

/// Writes one line; `at` is the left end of its middle line. Letters stand on whole pixels.
pub fn write(c: &mut Canvas, at: Vec2, size: f32, colour: Ink, words: &str) {
    let pen = Vec2::new(at.x.round(), (at.y + size * FOOT).round());
    SHELF.with_borrow_mut(|s| {
        s.tidy();
        s.stamp(c, pen, size, 0.0, colour, words);
    });
}

/// The same with thicker strokes, for what is chosen in a menu.
pub fn write_heavy(c: &mut Canvas, at: Vec2, size: f32, colour: Ink, words: &str) {
    let pen = Vec2::new(at.x.round(), (at.y + size * FOOT).round());
    SHELF.with_borrow_mut(|s| {
        s.tidy();
        s.stamp(c, pen, size, 0.52 + size * 0.014, colour, words);
    });
}

/// Width and height of words written with a rim: fatter, so also wider.
pub fn measure_rimmed(words: &str, size: f32) -> Vec2 {
    if size < SMALL {
        return measure(words, size);
    }
    let w: f32 = SHELF.with_borrow_mut(|s| words.chars().map(|l| s.big(l).advance).sum());
    Vec2::new(w * size, size * 1.1)
}

/// Written around its middle, with a rim of another colour and a soft shade: numbers in games. Any size and any place,
/// so that they can jump about.
pub fn write_rimmed(c: &mut Canvas, mid: Vec2, size: f32, colour: Ink, rim: Ink, words: &str) {
    let left = mid - Vec2::new(measure_rimmed(words, size).x * 0.5, 0.0);
    let shade = |a: f32| ink(0x4A2C14, a * rim.a);
    SHELF.with_borrow_mut(|s| {
        s.tidy();
        if size < SMALL {
            let pen = Vec2::new(left.x.round(), (left.y + size * FOOT).round());
            let brim = (size * 0.09).max(1.5);
            s.stamp(c, pen + Vec2::Y * (size * 0.05).max(1.0).round(), size, brim, shade(0.22), words);
            s.stamp(c, pen, size, brim, rim, words);
            s.stamp(c, pen, size, 0.0, colour, words);
            return;
        }
        let pen = left + Vec2::Y * size * FOOT;
        // First all rims, or one would lie on the letter before it.
        for layer in 0..2 {
            let mut pen = pen;
            for l in words.chars() {
                let b = s.big(l);
                if layer == 0 {
                    b.shine(c, pen, size, rim, shade(0.30));
                } else {
                    b.fill(c, pen, size, colour);
                }
                pen.x += b.advance * size;
            }
        }
    });
}

impl Big {
    /// The rim, and a soft shade below it.
    fn shine(&self, c: &mut Canvas, pen: Vec2, size: f32, rim: Ink, shade: Ink) {
        let edge = (self.fat + 0.075) * size;
        let (down, soft) = (0.045 * size, 0.07 * size);
        let clip = (c.w, c.h);
        self.field.each(pen + Vec2::Y * down, size, edge + soft, clip, |x, y, d| {
            let k = (1.0 - (d - edge) / soft).min(1.0);
            c.blend(x, y, shade.rgb, shade.a * k * k);
        });
        self.field.each(pen, size, edge + 0.5, clip, |x, y, d| c.blend(x, y, rim.rgb, rim.a * (edge + 0.5 - d).min(1.0)));
    }
    /// The letter: light falls on it from above.
    fn fill(&self, c: &mut Canvas, pen: Vec2, size: f32, colour: Ink) {
        let edge = self.fat * size;
        // Small ones hardly at all, or they look washed out.
        let light = lerp(0.12, 0.55, ((size - SMALL) / 35.0).clamp(0.0, 1.0));
        self.field.each(pen, size, edge + 0.5, (c.w, c.h), |x, y, d| {
            let up = ((pen.y - y as f32) / size).clamp(0.0, 0.8);
            c.blend(x, y, tint(colour.rgb, (up - 0.2) * light), colour.a * (edge + 0.5 - d).min(1.0));
        });
    }
}

/// A colour in more light, or below 0, in the shade. Browns turn golden in the light, not grey.
pub fn tint(rgb: u32, k: f32) -> u32 {
    let part = [16, 8, 0].map(|s| (rgb >> s & 255) as f32);
    let most = part[0].max(part[1]).max(part[2]).max(1.0);
    let to = |i: usize| if k > 0.0 { lerp(255.0, part[i] / most * 255.0, 0.45) } else { [107.0, 52.0, 16.0][i] };
    (0..3).fold(0, |o, i| o << 8 | (lerp(part[i], to(i), k.abs()) + 0.5) as u32)
}

// ---- where a line may end ----

/// Never at the beginning of a line: marks that close, and small words that lean on what stands before them.
pub(crate) const CLOSE: &str = "，。！？、；：）》〉」』】〕”’…—～·％℃,.!?;:)]}%♪";
const LEAN: &str = "的了着过吗吧呢啊呀啦嘛哦喔呗咯嘞哟哇么们儿子地得";
/// Never at the end: marks that open.
const OPEN: &str = "（《〈「『【〔“‘([{";
/// These want what comes behind them.
const LEAD: &str = "地得一二三四五六七八九十两不没很太最就也都还再又只把被给在是有想要会能可我你他她它这那每第几更真好多小大老别请从对跟和比向往让叫像";

/// Pairs that belong together: what a duck says most, not a dictionary. A line would rather end somewhere else.
const PAIRS: &str = "鸭子 我们 你们 他们 它们 自己 今天 明天 昨天 现在 时候 时间 一会 一下 一点 有点 一起 一个 一样 一直 一定 一只 一片 \
    什么 怎么 这么 那么 这个 那个 这里 那里 哪里 这样 没有 不用 不要 不是 还是 就是 可以 已经 知道 觉得 喜欢 高兴 开心 难过 害怕 紧张 \
    放心 担心 小心 生气 委屈 听见 听得 看见 看到 起来 下来 出来 回来 过来 进来 上来 出去 回去 过去 晚上 早上 中午 下午 早安 晚安 \
    谢谢 帮忙 休息 睡觉 吃饭 喝水 走路 散步 游泳 跳绳 绳子 被子 枕头 玉米 小虾 青豆 生菜 西瓜 小鱼 零食 肚子 翅膀 羽毛 脚丫 尾巴 \
    嘴巴 眼睛 眼皮 脑袋 屁股 姨妈 朋友 芦苇 池塘 石头 树叶 月亮 太阳 星星 窗台 屏幕 鼠标 键盘 电脑 工作 会议 周末 分钟 小时 地方 \
    东西 事情 声音 味道 样子 真的 所以 因为 但是 如果 只是 刚才 刚刚 马上 慢慢 悄悄 偷偷 认真 认识 厉害 奇怪 舒服 可爱 本来 \
    最好 纪录 橘子 胡萝 萝卜 乌龟 小鸡 大声 说话 心里 心情 脚印 力气 回应 水边 桥头 桥上 半小 点点 特别 好意 意思 会儿";

/// Breaks words into lines that are not longer than `most` (in sizes of a letter): where a reader would take a breath,
/// not inside a number, and without losing a word. `even`: lines about as long as each other, for a bubble; else full
/// lines, for a letter.
pub fn wrap(words: &str, most: f32, even: bool) -> Vec<String> {
    words.split('\n').flat_map(|p| wrap_one(p.trim(), most, even)).collect()
}

fn wrap_one(words: &str, most: f32, even: bool) -> Vec<String> {
    let l: Vec<char> = words.chars().collect();
    let n = l.len();
    if n == 0 {
        return vec![String::new()];
    }
    // Where each letter begins.
    let mut at = vec![0.0f32; n + 1];
    SHELF.with_borrow(|s| {
        for i in 0..n {
            at[i + 1] = at[i] + s.letters.advance(s.find(l[i]));
        }
    });
    // What it costs to end a line before letter i; None: never.
    let price = |i: usize| {
        if i == n {
            return Some(0.0);
        }
        let (a, b) = (l[i - 1], l[i]);
        // (A dash that comes first goes on with what somebody has broken off: it stays with the word it goes on with.)
        if CLOSE.contains(b) || LEAN.contains(b) || OPEN.contains(a) || l[..i].iter().all(|c| *c == '—') {
            None
        } else if a.is_ascii_graphic() && b.is_ascii_graphic() {
            // Only when nothing else helps: a word without end.
            Some(40.0)
        } else if CLOSE.contains(a) || a == ' ' || b == ' ' {
            Some(0.0)
        } else if a == b || PAIRS.contains(&String::from_iter([a, b])) {
            Some(6.0)
        } else if LEAD.contains(a) || a.is_ascii_graphic() {
            Some(4.0)
        } else if LEAN.contains(a) {
            Some(0.8)
        } else {
            Some(2.0)
        }
    };
    let whole = at[n];
    let fewest = (whole / most).ceil().max(1.0) as usize;
    let mut best = (f32::MAX, vec![n]);
    // A line more than needed is worth it where there is a good place to breathe.
    for lines in 1..=fewest + 1 {
        let goal = if even { whole / lines as f32 } else { most };
        let cost = |from: usize, to: usize| {
            let w = at[to] - at[from];
            let over = (w - most - 0.01).max(0.0) * 50.0;
            if even {
                over + ((w - goal) / goal).powi(2) * 6.0 + (w - 7.5).max(0.0).powi(2) * 0.15 + 0.5
            } else if to == n {
                // The last line may be short, but not one lonely letter.
                over + (3.0 - w).max(0.0) + 0.5
            } else {
                over + ((goal - w) / goal).powi(2) * 40.0 + 0.5
            }
        };
        // The cheapest way to set all letters before i in k lines, and where the last of these lines begins.
        let mut ways = vec![vec![(f32::MAX, 0); n + 1]; lines + 1];
        ways[0][0].0 = 0.0;
        for k in 1..=lines {
            for to in 1..=n {
                let Some(p) = price(to) else { continue };
                for from in 0..to {
                    let c = ways[k - 1][from].0 + p + cost(from, to);
                    if c < ways[k][to].0 {
                        ways[k][to] = (c, from);
                    }
                }
            }
        }
        if ways[lines][n].0 < best.0 {
            let mut ends = vec![n];
            for k in (2..=lines).rev() {
                ends.push(ways[k][ends[ends.len() - 1]].1);
            }
            ends.reverse();
            best = (ways[lines][n].0, ends);
        }
    }
    let mut from = 0;
    best.1.into_iter().map(|to| l[std::mem::replace(&mut from, to)..to].iter().collect::<String>().trim().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What stands in the strings of a piece of Rust, without comments and tests.
    fn spoken(src: &str) -> String {
        let src: Vec<char> = src.split("#[cfg(test)]").next().unwrap_or("").chars().collect();
        let (mut out, mut i) = (String::new(), 0);
        while i < src.len() {
            match src[i] {
                '/' if src.get(i + 1) == Some(&'/') => while i < src.len() && src[i] != '\n' { i += 1 },
                // A quote as a letter does not open a string.
                '\'' if src.get(i + 2) == Some(&'\'') => i += 2,
                '"' => {
                    i += 1;
                    while src[i] != '"' {
                        if src[i] == '\\' { i += 1 } else { out.push(src[i]) }
                        i += 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        out
    }

    #[test]
    fn there_is_a_letter_for_everything_we_say() {
        let mut dirs = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        let mut seen = 0;
        while let Some(d) = dirs.pop() {
            for f in std::fs::read_dir(d).unwrap().map(|f| f.unwrap().path()) {
                if f.is_dir() {
                    dirs.push(f);
                } else {
                    for c in spoken(&std::fs::read_to_string(&f).unwrap()).chars().filter(|c| !c.is_whitespace()) {
                        assert!(has(c), "no letter for {c} ({}): run tools/letters/make.py", f.display());
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 1000, "{seen}");
    }

    #[test]
    fn a_letter_we_do_not_have_is_a_small_square() {
        let mut c = Canvas::new(300, 80);
        for words in ["龘🦆嘎", "", "\u{0}\n", "نص"] {
            assert!(measure(words, 15.0).x.is_finite());
            write(&mut c, Vec2::new(5.0, 40.0), 15.0, ink(0, 1.0), words);
            write_rimmed(&mut c, Vec2::new(150.0, 40.0), 40.0, ink(0, 1.0), ink(0xFFFFFF, 1.0), words);
            wrap(words, 12.0, true);
        }
        assert!(!has('龘') && measure("龘", 20.0) == measure("□", 20.0));
        // Half outside of the picture, and far away from it.
        write(&mut c, Vec2::new(-20.0, 2.0), 30.0, ink(0, 1.0), "嘎嘎嘎");
        write_rimmed(&mut c, Vec2::new(299.0, 79.0), 90.0, ink(0, 1.0), ink(0, 1.0), "88");
        write_rimmed(&mut c, Vec2::new(-900.0, 999.0), 90.0, ink(0, 1.0), ink(0, 1.0), "88");
    }

    #[test]
    fn bars_stand_on_whole_pixels() {
        for size in [13.0, 14.0, 15.0, 16.0, 21.0, 23.0, 30.0] {
            let mut c = Canvas::new(40, 40);
            write(&mut c, Vec2::new(4.0, 20.0), size, ink(0, 1.0), "一");
            // Down through the middle of the only bar: full pixels, and at most one that is not.
            let grey = (0..40).filter(|y| (12..240).contains(&c.px[y * 40 + 4 + size as usize / 2][3])).count();
            assert!(grey <= 1, "{size}: {grey}");
        }
    }

    #[test]
    fn no_stroke_gets_lost_on_its_way_to_whole_pixels() {
        let l = Letters::unpack();
        let (size, pen) = (40.0, Vec2::new(20.0, 60.0));
        for (c, i) in (' '..='\u{ffff}').filter_map(|c| Some((c, l.find(c)?))) {
            let m = fit::mask(l.rings(i), size);
            let there = |x: i32, y: i32| {
                let (x, y) = (x - pen.x as i32 - m.x, y - pen.y as i32 - m.y);
                x >= 0 && y >= 0 && x < m.w as i32 && m.a.get(y as usize * m.w + x as usize).is_some_and(|a| *a > 100)
            };
            // Where the font has ink there must be some next to it. A stroke that is only moved misses it by a hair.
            let mut gone = 0;
            Field::of(l.rings(i)).each(pen, size, -0.4, (120, 120), |x, y, _| {
                gone += !(-1..=1).any(|dy| (-1..=1).any(|dx| there(x as i32 + dx, y as i32 + dy))) as i32;
            });
            assert!(gone < 14, "{c}: {gone} pixels");
        }
    }

    #[test]
    fn lines_end_where_a_reader_would_breathe() {
        assert_eq!(wrap("嘎！", 12.0, true), ["嘎！"]);
        assert_eq!(wrap("放我下来，我自己会掉。", 12.0, true), ["放我下来，", "我自己会掉。"]);
        assert_eq!(wrap("我刚跳了 38 个，你要不要也来一个？", 12.0, true), ["我刚跳了 38 个，", "你要不要也来一个？"]);
        assert_eq!(wrap("第一行\n第二行", 12.0, false), ["第一行", "第二行"]);
        let all = [
            "今天的风是橘子味的你闻到了没有呀", "它说「别走」，就真的没走！！！", "我在 12:30 吃了 2.5 个玉米（真的）。", "嗯……嗯……嗯……嗯……嗯……嗯……嗯……",
            "第一次自己出门，有点紧张。地方不远，芦苇塘第三丛。想叫我就叫，听不听得见看风。", "GAGA GAGA GAGA GAGA GAGA", "ABCDEFGHIJKLMNOPQRSTUVWXYZABCDEFGH",
        ];
        for words in all {
            for (most, even) in [(12.0, true), (9.0, true), (13.0, false), (5.0, false)] {
                let lines = wrap(words, most, even);
                let bare = |s: &str| s.replace(' ', "");
                assert_eq!(bare(&lines.concat()), bare(words), "nothing gets lost");
                for (i, l) in lines.iter().enumerate() {
                    assert!(i == 0 || !l.starts_with(|c| CLOSE.contains(c) || LEAN.contains(c)), "{lines:?}");
                    assert!(i + 1 == lines.len() || !l.ends_with(|c| OPEN.contains(c)), "{lines:?}");
                }
                assert!(lines.iter().any(|l| l.contains("12:30")) || !words.contains("12:30"), "{lines:?}");
            }
        }
    }

    /// A dash that comes first goes on with a sentence that somebody has broken off. It is never alone on a line; and words stay in one piece
    /// in the shortest lines that a bubble has, too (five letters).
    #[test]
    fn a_dash_stays_with_the_word_it_goes_on_with() {
        for words in ["——现在。", "——的手。", "——好久。", "——特别高兴。", "——它什么都不怕。", "——没好意思说。", "——一会儿。"] {
            for n in 10..=18 {
                let lines = wrap(words, n as f32 * 0.5, true);
                assert_eq!(lines.concat(), words);
                assert!(lines[0].starts_with("——") && lines[0].chars().any(|c| !"—，。".contains(c)), "{lines:?}");
                for w in ["现在", "好久", "特别", "高兴", "什么", "不怕", "好意", "意思", "会儿"] {
                    assert!(!words.contains(w) || lines.iter().any(|l| l.contains(w)), "{w} is broken: {lines:?}");
                }
            }
        }
        // In the middle of a sentence a line may end after it.
        assert_eq!(wrap("它今天——特别高兴。", 6.0, true), ["它今天——", "特别高兴。"]);
    }
}
