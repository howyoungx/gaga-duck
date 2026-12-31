//! All the words there are on a door plate and on a slip (docs/town/ has them for others). Only their numbers are kept and sent.
//!
//! The order is for ever: new ones go to the end, and none is ever taken out.
use crate::dress::THINGS;

/// Who can be at the door. The first one stands for all that are not in the list: they come in a box.
pub const SPECIES: &[&str] = &["", "duck", "cat", "dog", "rabbit", "bear", "fox", "hamster", "bird", "penguin", "frog", "robot", "ghost", "blob"];
/// What it wears: `Memory::wear` counts them from 1.
pub const WEARS: [&str; THINGS.len()] = {
    let mut all = [""; THINGS.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = THINGS[i].name;
        i += 1;
    }
    all
};
/// As `grow::Stage` has them.
pub const STAGES: [&str; 3] = ["fluff", "lanky", "grown"];
/// As `grow::nature` counts them.
pub const TEMPERS: [&str; 7] = ["contrary", "bookish", "strong", "grand", "hungry", "bouncy", "soft"];
/// What it can do when it is somebody's guest: bit k of `Card::can`. The last three it learns at school.
pub const CAN: &[&str] = &["wave", "sit", "peck", "gift", "leave", "sign", "pea", "lecture"];
/// What they did together. `Slip::did` counts them from 1.
pub const DID: &[&str] = &["mirror", "back", "corn", "foot", "peek", "inside"];
/// What a guest leaves: thing 24 + k (grow/shop.rs). `Slip::gift` counts them from 1.
pub const GIFTS: [&str; 8] = ["tape", "button", "cookie", "eraser", "clip", "stamp", "bell", "sock"];

/// Its name: one of these, and one of those, as they stand on the two wheels of its plate.
pub const FIRST: &[&str] = &[
    "嘴硬的", "没睡醒的", "路过的", "圆过头的", "据说很乖的", "欠一顿的", "正经的", "不熟的",
    "刚好在的", "没迟到的", "说一不二的", "半夜偷吃的", "只吃一口的", "真不冷的", "没在等的", "装没看见的",
    "叉着腰的", "走不快的", "踢到脚的", "没带钱的", "本来会飞的", "谁也不服的", "管得很宽的", "被风吹歪的",
    "刚洗过的", "爱凑热闹的", "不肯下班的", "还没开门的", "说走就走的", "嘴里有豆的", "假装在忙的", "脸红过的",
    "单脚站的", "打过喷嚏的", "数错数的", "偷笑的", "掉过毛的", "再来一碗的", "慢半拍的", "有点香的",
    "不归你管的", "头顶有包的", "软乎乎的", "躲在门后的", "挺大只的", "自称很凶的", "一句不听的", "晒太阳的",
];
pub const SECOND: &[&str] = &[
    "糯米", "板凳", "局长", "萝卜", "二号", "汤圆", "门卫", "半斤",
    "队长", "半块饼", "芋头", "年糕", "馒头", "教授", "花卷", "拖鞋",
    "掌柜", "枕头", "船长", "冬瓜", "茶壶", "团子", "科长", "栗子",
    "雨伞", "保安", "蘑菇", "闹钟", "班长", "南瓜", "抹布", "核桃",
    "裁判", "棉花", "临时工", "包子", "邮差", "石墩", "铃铛", "饺子",
    "门把手", "老板", "地瓜", "水桶", "替补", "毛线球", "馄饨", "豆",
];
/// What stands on the slip that a guest takes home: how it was.
pub const SLIPS: &[&str] = &[
    "玉米让了四回，谁也没吃着。", "说是路过，坐了半天。", "没吵架。没说话而已。",
    "门没锁。没别的意思。", "走的时候没回头，走得很慢。", "各坐各的，坐得有点近。",
    "它学我走路。学得不像。", "还欠一顿。我没催。", "说好只坐一会儿，天都黑了。",
    "你一声我一声，没聊什么。", "位子还热着。我没赶它。", "下回别带东西。带也行。",
];

/// Whoever has another name than there are.
pub const FAR: &str = "远方来的";
pub fn name(n: [u16; 2]) -> String {
    match (FIRST.get(n[0] as usize), SECOND.get(n[1] as usize)) {
        (Some(a), Some(b)) => format!("{a}{b}"),
        _ => FAR.into(),
    }
}
/// What the slip says; a number that is not in the list says something, too.
pub fn slip(say: u8) -> &'static str {
    SLIPS[say as usize % SLIPS.len()]
}
