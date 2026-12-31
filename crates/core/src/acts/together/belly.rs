//! People draw a mouth on its belly. From then on that speaks, too, and it only knows the truth. The duck claims something, its belly puts
//! that right: this is the only joke here, and all else makes way for it. So everybody has to see at once who says what. When its belly
//! speaks the drawn mouth moves, the tail of the bubble points at it, its own beak is shut, and its eyes go down there. And when it
//! wants to hush it up, its wings are too short: they get as far as both sides of the mouth, and no further.
//!
//! What people draw is kept in memory and nowhere else (`Ctx::keeps`): it may be anything. After a new start there are two dots and a bow.
use super::{Deed, NONE};
use crate::acts::keys::osc;
use crate::mien;
use crate::pose::Pose;
use crate::util::smooth;

mod after;
mod balks;
mod ends;
mod face;
mod play;

pub const DEED: Deed = Deed {
    name: "belly",
    menu: "画肚皮",
    far: |p| if p.times > 0 { format!("（招了{}句）", p.far) } else { "（它说不痒）".into() },
    feels: ["肚皮借出去了，别戳", "在当画布，忍着没笑"],
    says: SAYS,
    ends: &["hush", "prone", "hiccup"],
    rare: &["asleep", "portrait"],
    low: 0.24,
    balks: &[
        ("belly.covers", || Box::new(balks::Covers::default())),
        ("belly.back", || Box::new(balks::Back::default())),
        ("belly.dot", || Box::new(balks::Dot::default())),
    ],
    seen,
    mark: Some((20.0 * 60.0, || Box::new(after::Drawn::default()))),
    next: Some(|| Box::new(after::Next)),
    alone: Some(|| Box::new(after::Alone::default())),
    new: |with| Box::new(play::Belly::new(with)),
    ..NONE
};

/// What it claims ("mouth") and what its belly knows ("truth") go line by line. So do "waited" and "did", for when nobody has come; and "big"
/// with its two halves, for when its wings are over it. The first that it says ("first") is another one if there is a ring on it, or ever so
/// much ("ring", "many"); and called away in the middle of it, it still gets out half a sentence ("cut"). While they draw it only speaks up
/// where the crayon gets into its face ("face"). And who goes on drawing while its belly speaks hears that it has had enough ("enough"), and
/// that its belly has not ("more"): any of these goes with any of those. Whoever does not stop at all hears that the crayon is gone ("gone"),
/// and, line by line, where that is ("there"). After a new start there is another face on it, whatever they had drawn, and it owns up to
/// that once ("smiled").
const SAYS: &[(&str, &[&str])] = &[
    ("belly.ready", &["我低头只看得见嘴。", "随便画，我不看。", "肚皮借你，要还的。", "画轻点，里面有玉米。", "先说好，我不怕痒。", "画吧，我看风景。"]),
    ("belly.nudge", &["差一张嘴。", "画张嘴吧。", "笔在你手边。", "就差一笔。"]),
    ("belly.face", &["不许画脸。……轻点。", "脸不借。……就一笔。", "这是脸，不是纸。……痒。", "脸上没地方了。……有。"]),
    ("belly.sniffs", &["好了？我都没感觉。", "我没看。一眼都没。", "一点都不好玩。", "我刚才可没憋笑。"]),
    ("belly.first", &["楼上说的不算。", "别听嘴的。", "上面那位，别装。", "它说反了。", "楼上在吹牛。", "别理它，听我的。"]),
    ("belly.ring", &["哦。", "哦？", "哦——", "圆嘴，只会说：哦。", "圈画得好，我说：哦。"]),
    ("belly.many", &["字太多，读不完。", "太满了，嘴在哪儿？", "这么多，我得说到天黑。", "哪一笔是我？", "等等，我先找找嘴。"]),
    ("belly.cut", &["我还没说——", "最要紧的是——", "等等，它其实——", "还差一句——", "还有，它——"]),
    ("belly.who", &["刚才谁说话？", "谁在下面？", "我没张嘴啊。", "屋里还有别人？"]),
    ("belly.me", &["我。", "楼下的。", "你的肚皮。", "一直是我。"]),
    ("belly.mouth", &["不痒。一点都不。", "我画得比你快。", "打雷我不怕。", "我一点都不想玩。", "我不喜欢摸头。", "我没有偷吃。", "我从来不困。", "我可没笑。"]),
    ("belly.truth", &["痒。", "它连我都够不着。", "它躲得最快。", "它怕你不画了。", "它自己伸过来的。", "玉米是甜的。", "它站着都能睡。", "它憋得我都抖了。"]),
    ("belly.waited", &["我刚才没在等。", "我一个人画更快。", "我没往外看。", "我本来就想自己画。"]),
    ("belly.did", &["等了。", "画了半天，画歪了。", "它看了八回。", "它脖子都等长了。"]),
    ("belly.enough", &["够了啊。", "真的够了。", "再画就满了。", "我说停。", "最后一笔。……最后一笔。"]),
    ("belly.more", &["再来一笔。", "它说停，我说别停。", "这边还空着。", "它嘴上说够。", "我还能长。"]),
    ("belly.gone", &["笔没了。", "笔下班了。", "哪有笔？没有笔。", "笔用完了，真的。"]),
    ("belly.there", &["在它背后。", "在它背后加班呢。", "有。它屁股后面。", "还有半支，它藏着。"]),
    ("belly.big", &["它最喜欢现在。", "它最喜欢你的手。", "它还想玩好久。", "它今天特别高兴。", "有你在，它什么都不怕。", "它想你，没好意思说。"]),
    ("belly.half", &["它最喜欢——", "它最喜欢你——", "它还想玩——", "它今天——", "有你在——", "它想你——"]),
    ("belly.rest", &["——现在。", "——的手。", "——好久。", "——特别高兴。", "——它什么都不怕。", "——没好意思说。"]),
    ("belly.blush", &["它脸红了。", "它在偷偷摇尾巴。", "它嘴硬，我软。", "它在笑，别回头。", "它尾巴停不下来。", "它转过去偷着乐。"]),
    ("belly.done", &["肚子的话，别全信。", "它乱说的。……大概。", "肚子又不识字。", "刚才的话，都忘掉。", "肚皮下班了，别问。", "它学我说话，别理它。"]),
    ("belly.feet", &["本来就有。", "它要走路的。", "它自己长的。", "两只脚，送你的。"]),
    ("belly.portrait", &["你。像吧。", "画的是你，真直。", "你就长这样。", "脚是我加的。"]),
    ("belly.lazy", &["多出一只眼。", "嘴歪着，也能说。", "这是我的脸？", "画歪了，挺好。"]),
    ("belly.covers", &["看不见吧。我挡着呢。", "肚皮今天不营业。", "这里没有肚皮。", "全挡住了。差不多。"]),
    ("belly.back", &["今天只有背面。", "正面送去洗了。", "背面也是我。", "正面在休息。"]),
    ("belly.dot", &["画好了。叫《点》。", "画完了，很简单。", "这是远处的我。", "一笔就成，真的。"]),
    ("belly.touched", &[
        "它喜欢得不得了。", "再捏一下。", "左边也要。", "舒服。", "它等你好久了。", "别停，它装的。", "它刚才偷偷笑了。", "它脸上不说，我说。",
        "你的手真暖和。", "它站着没动，就是要你摸。", "它在心里数着呢。", "嗯，就是这儿。", "它刚才踮脚了。", "它没躲，你看见了吧。",
    ]),
    ("belly.smiled", &["我自己笑开的。", "睡一觉，笑开了。", "想了想，还是笑着好。", "换了张脸，还是我。", "这张是我自己画的。"]),
    ("belly.sassed", &[
        "去。", "它早准备好了。", "它说着玩的。", "脚已经出门了。", "它心里已经去了。", "嘴说不，脚说好。", "它就等你哄。", "别信它，它想去。",
        "它在找台阶下。", "我替它答应了。", "它说不，是好的意思。", "它数到三就去。", "楼上又在演。",
    ]),
    ("belly.fed", &[
        "好吃。", "还要。", "它嚼得很慢，舍不得。", "收到了，还有地方。", "它明天还想吃这个。", "下来得真快。", "它刚才还说不饿。", "咕噜。",
        "再大点也装得下。", "留了一口给晚上。", "它没说，我说：香。", "饱了。……八分。", "它舔了三遍嘴。",
    ]),
    ("belly.no", &["不给画。……左边一点。", "肚皮没空。……画吧。", "怕痒的是笔。", "画就画，我不笑。"]),
    ("belly.next", &["昨天肚子说的，不算。", "昨晚它没再说话。", "肚皮洗过了，又是我的。", "今天它只管吃。"]),
];

/// People have their pointer on it in the menu: it draws its belly in, holds its breath, and both wings go down to cover it.
fn seen(p: &mut Pose, t: f32, k: f32, you: f32) {
    let there = k * smooth(0.0, 0.40, t);
    mien::HUFFY.looking(0.7 * you, 0.1).on(p, there);
    p.squash += (0.075 + 0.006 * osc(t, 7.0)) * there;
    p.head += glam::Vec3::new(0.10, 0.22 * you, 0.0) * there;
    // (That is a long way for a wing. It goes there and back at an even pace, or it would jerk: `k` straightened out.)
    let even = (0.5 - ((1.0 - 2.0 * k.clamp(0.0, 1.0)).asin() / 3.0).sin()) * smooth(0.0, 0.40, t);
    for w in &mut p.wing {
        (w.raise, w.swing) = (w.raise + 0.42 * there, w.swing + 1.25 * even);
    }
}
