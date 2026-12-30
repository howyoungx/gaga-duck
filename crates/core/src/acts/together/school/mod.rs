//! School: twelve days, three classes, and people sit beside it.
use super::{stub::Stub, Deed, NONE};
use crate::grow::Grow;

/// Sheet 53 is done: school is in the menu, and what it has learned there (acts/skill.rs).
pub const READY: bool = false;

/// Behind its name in the menu.
pub fn line(g: &Grow, today: u32) -> String {
    if g.class >= 12 {
        "（毕业了，回去玩）".into()
    } else if g.class_day == today && g.class > 0 {
        "（今天放学了）".into()
    } else if g.class == 0 {
        "（它说它教）".into()
    } else {
        let class = ["小班", "中班", "大班"][g.class as usize / 4];
        match g.class % 4 {
            3 => format!("（{class}考试）"),
            k => format!("（{class}第 {} 课）", k + 1),
        }
    }
}

/// A lesson is over: `both.done(c, 1)`, and in the same step, if `line` has not said that it has been there today, `Grow::class` goes on
/// by one and `Grow::class_day` is today. Peas, diary, photographs and certificates follow from that by themselves.
pub const DEED: Deed = Deed {
    name: "school",
    menu: "上学",
    feels: ["在上课，别传纸条", "举着翅膀，没人点它"],
    says: &[
        ("school.ready", &["上学？我去教他们。", "书包空的，脑子也轻。", "我坐第一排，离门最近。", "老师比我矮，我让着他。"]),
        ("school.slip", &["别给。……哪张是答案？", "我自己会。先借我看看。", "这题我会，翅膀不会。", "你写的字，长得像你。"]),
        ("school.next", &["昨天那题，我让着它的。", "我把三落在学校了。", "今天没作业，我问过自己。", "同桌，明天你替我去。"]),
    ],
    ends: &["home"],
    new: |with| Box::new(Stub::new("school", with)),
    ..NONE
};
