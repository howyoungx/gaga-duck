//! What stands in its diary. Not the words are kept, but the day, what has happened, and how often:
//! the words come from its number and the day, so the same page always reads the same.
use super::{shop, Page};
use crate::acts::together::DEEDS;

/// "%" is how often, "&" one less than that, "^" half way there and one on, "@" the name of the thing.
type Ways = [&'static str; 3];

const QUIET: Ways = ["没什么事。写满一行，好收工。", "今天谁也没捏我。脸很闲，我没有。", "看了会儿天花板。它先眨的眼。"];
const PINCHED: Ways = [
    "今天被捏了 % 下。第 ^ 下还行。别的都没感觉，也就记得 & 下。",
    "脸今天出差 % 次，次次都弹回来上班。",
    "有人捏我 % 下。我没躲，是脚不想动。",
];
const ATE: Ways = ["吃了 % 顿。最后一顿是替肚子吃的，它说谢谢。", "今天吃了 % 顿。碗先动的手。", "% 顿。我只是尝尝，尝得比较完整。"];
const ROPE: Ways = ["跳了 % 下。绳子累了，我陪它歇会儿。", "跳绳 % 下。地板接了 % 下，没还手。", "今天 % 下。第 % 下最高，就是没人量。"];
const SNACKS: Ways = ["天上掉吃的，接了 % 个。没接的是让给地板的。", "接住 % 个。嘴接的，跟我没关系。", "% 个零食自己跳进来。我只是张着嘴。"];
const LESSON: Ways = ["学了数数。一，二，好几。老师很满意，走得很快。", "第 % 课。我听得很认真，听的是窗外。", "上了第 % 课。黑板背过去了，我也是。"];
const EXAM: Ways = ["考试。题都会，答案不配合。还是过了。", "考完了。卷子看我的眼神，有点怕。", "今天考试。我交得最早，笔还没到。"];
const BOUGHT: Ways = ["来了个@。我没笑。是脸自己圆。", "@到了。放那儿就行，我路过看了九次。", "买了@。豆子说舍不得，我说我也是。"];
const TROUBLE: [Ways; 3] = [
    ["打了个喷嚏。是空气先惹我的。", "鼻子吹了个泡，比我想的圆。", "阿嚏。有人在念我。不许承认。"],
    ["呆毛今天请假，躺了一天。我批的。", "头上那撮没站起来。我替它站着。", "呆毛蔫了。它说是在低头想事。"],
    ["肚子一直说话，我一句没听。", "肚子咕噜了一天，像在开会。", "肚子响。我说是椅子，可我没椅子。"],
];
const AWAY: Ways = ["这几天很忙。看了墙，又看了一遍。墙没变，我也没变。", "这几天练不动，练得很好，一动没动。", "有几天没写。笔在等我，我在等……没等谁。"];
const GREW: Ways = ["地板低了。查过了，不是我。", "今天够得着更高的地方了。地方自己矮的。", "影子变长了。它偷吃，我没有。"];
const FEAST: Ways = ["今天过节。节是它的，好吃的是我的。", "外面很热闹。我也热闹，在心里，小声的。", "过节要说好话。你还行。写完了。"];
const DAYS: Ways = ["数了数，% 天了。数错了也不改。", "第 % 天。没特别记，刚好写在手边。", "% 天。我以为才一会儿。时间走路不出声。"];

fn deed(name: &str) -> Ways {
    match name {
        "gym" => ["又去举重。杠铃少了两口，不是我。", "第 % 回健身。肌肉说它在路上。", "今天很有力气，都用来说不练了。"],
        "read" => ["读了书。书读得比我慢，我等它。", "第 % 回看书。字都认识我了。", "书里有鱼。我没吃，它自己不见的。"],
        "hide" => ["躲得很好。尾巴没说好，它露了。", "捉迷藏第 % 回。我没输，是墙太小。", "你找了半天。我数着呢，故意的。"],
        "work" => ["上了班。章盖歪了，是纸没站好。", "第 % 天上班。老板是我，也没给我放假。", "今天很忙，忙着看你忙。"],
        "bath" => ["洗了澡。水变色了，那是水的问题。", "第 % 回洗澡。泡泡走了，我还香着。", "没想洗。是盆先抱住我的。"],
        "belly" => ["肚皮上多了张脸，话比我还多。", "有人在我肚子上画画。没画错，有点像你。", "第 % 回当画纸。痒的是笔，不是我。"],
        "tug" => ["拔河。我没松嘴，是绳子想跟你走。", "第 % 回拔河。让你的，每回都让。", "今天绳子长了一点，我拔的。"],
        "bike" => ["骑了车。车在骑，我负责坐着。", "第 % 回学车。你松手了，我看见了。没倒。", "路是歪的，我骑得很直。"],
        "cake" => ["打了年糕。它粘我，我也没办法。", "第 % 回打年糕。最软的那块，是我脸。", "糕打好了。少一块，是糕自己缩的。"],
        "sing" => ["唱了歌。调子跑了，我没追。", "第 % 回开口。楼下没鼓掌，手在忙。", "今天那句高音，是给你的。写错，给墙的。"],
        "pump" => ["被打了气。飘起来那会儿，看见你头顶了。", "第 % 回打气。我本来就圆，气是多余的。", "今天很轻。别人叫漏气，我叫叹气。"],
        "bowls" => ["三只碗，豆子老换地方。你老猜对，没意思。", "第 % 回猜碗。我没偷看，是碗透风。", "豆子最后在我嘴里。这局算我的。"],
        "photo" => ["拍了照。眼睛闭了，是闪光先眨的。", "第 % 回照相。照片里那只，比我乖。", "证件照。它说不像，我说那是它不熟。"],
        _ => ["去了学校。教室还在，我就回来了。", "第 % 回上学。门认得我了。", "今天坐第一排，离门最近。"],
    }
}

fn ways(p: &Page) -> Ways {
    match p.what {
        1 if p.n > 0 => PINCHED,
        2 => ATE,
        30 => ROPE,
        31 => SNACKS,
        40 => LESSON,
        41 => EXAM,
        50 => BOUGHT,
        60 => TROUBLE[(p.n.clamp(1, 3) - 1) as usize],
        70 => AWAY,
        80 => GREW,
        90 => FEAST,
        91 => DAYS,
        100.. => deed(DEEDS.get(p.what as usize - 100).map_or("", |d| d.name)),
        // What a later version has written, too.
        _ => QUIET,
    }
}

/// Looks like chance, and is always the same.
pub(crate) fn dice(id: u64, day: u32) -> usize {
    let h = (id ^ day as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (h >> 40) as usize
}

/// What it has written on that day. `id`: `Grow::id`.
pub fn text(page: &Page, id: u64) -> String {
    let n = page.n as u32;
    let thing = shop::name(page.n as u8).filter(|_| page.what == 50).unwrap_or("新东西");
    ways(page)[dice(id, page.day) % 3].replace('%', &n.to_string()).replace('&', &n.saturating_sub(1).to_string()).replace('^', &(n / 2 + 1).to_string()).replace('@', thing)
}

/// Half a sentence that it would rather not have written: its wing lies on it.
pub const PRAISE: [&str; 8] = ["其实挺高兴的。", "手很暖和。", "明天还来就好了。", "我数着日子呢。", "有你在，挺好。", "偷偷笑了三次。", "最喜欢这一天。", "舍不得写完。"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_reads_the_same_every_time_and_is_short() {
        let all = [1, 2, 30, 31, 40, 41, 50, 60, 70, 80, 90, 91, 999].into_iter().chain((0..DEEDS.len() as u16).map(|k| 100 + k));
        for what in all {
            for (day, n) in (20_800..20_830).zip([0, 1, 3, 17, 365].into_iter().cycle()) {
                let p = Page { day, what, n };
                let words = text(&p, 77);
                assert_eq!(words, text(&p, 77));
                assert!((4..=40).contains(&words.chars().count()) && !words.contains(['%', '&', '^', '@']), "{what}: {words}");
            }
        }
    }
}
