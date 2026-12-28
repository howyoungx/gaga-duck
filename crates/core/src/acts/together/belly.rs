//! Its belly gets a face, and that tells the truth.
use super::{stub, Deed, NONE};

pub const DEED: Deed = Deed {
    name: "belly",
    menu: "画肚皮",
    far: |p| if p.times > 0 { format!("（招了{}句）", p.far) } else { "（它说不痒）".into() },
    feels: ["肚皮借出去了，别戳", "在当画布，忍着没笑"],
    says: &[
        ("belly.no", &["不给画。……左边一点。", "不许画脸。……轻点。", "怕痒的是笔。", "画就画，我不笑。"]),
        ("belly.next", &["昨天肚子说的，不算。", "昨晚它没再说话。", "肚皮洗过了，又是我的。", "今天它只管吃。"]),
    ],
    ends: &["one", "two"],
    new: |with| Box::new(stub::Stub::new("belly", with)),
    ..NONE
};
