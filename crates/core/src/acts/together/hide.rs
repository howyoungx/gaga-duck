//! Hide and seek, and all it hides is its face.
use super::{stub, Deed, NONE};

pub const DEED: Deed = Deed {
    name: "hide",
    menu: "捉迷藏",
    far: |p| if p.times > 0 { format!("（藏过{}回）", p.far) } else { "（它说没人找得到）".into() },
    feels: ["藏得很好，别问在哪", "不在家，你没看见"],
    says: &[
        ("hide.no", &["不玩。……我藏了。", "找不着可别急。", "我只藏一次。", "脚不想藏。"]),
        ("hide.next", &["借鼠标挡一下。", "昨天那个图标，是我。", "昨天你找得太快了。", "我今天哪儿都没藏。"]),
    ],
    ends: &["one", "two"],
    new: |with| Box::new(stub::Stub::new("hide", with)),
    ..NONE
};
