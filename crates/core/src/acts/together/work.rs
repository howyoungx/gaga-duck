//! At work: people stamp what it wants, and what they stamp comes true.
use super::{stub, Deed, NONE};

pub const DEED: Deed = Deed {
    name: "work",
    menu: "上班",
    far: |p| if p.times > 0 { format!("（批了 {} 张）", p.far) } else { "（它说请过假了）".into() },
    feels: ["在上班，主要是坐着", "在批假，批自己的"],
    says: &[
        ("work.no", &["今天请假。……先坐会儿。", "我没上班。", "先盖一张看看。", "脚来了，我没来。"]),
        ("work.next", &["昨天的假，还剩一半。", "昨天那些，都办完了。", "章还在，我就还在。", "今天先不坐班，站着。"]),
    ],
    ends: &["one", "two"],
    new: |with| Box::new(stub::Stub::new("work", with)),
    ..NONE
};
