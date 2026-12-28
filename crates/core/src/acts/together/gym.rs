//! Gym.
use super::{stub, Deed, NONE};

pub const DEED: Deed = Deed {
    name: "gym",
    menu: "健身",
    far: |p| if p.times > 0 { format!("（共 {} 下）", p.far) } else { "（它说88个）".into() },
    first: true,
    feels: ["在练劲，劲说它在路上", "正健身，圆的也算结实"],
    says: &[
        ("gym.no", &["不练。……杠铃先动的。", "先说好，就三个。", "太轻，不想举。", "脚下班了。"]),
        ("gym.next", &["昨天练的，翅膀还记着。", "不酸，是它想歇会儿。", "劲还没到，先到了一点。", "我今天站着都像在练。", "翅膀请了半天假。"]),
    ],
    ends: &["one", "two"],
    rare: &["three"],
    balks: &[("gym.warm", || Box::new(stub::Own))],
    mark: Some((1200.0, || Box::new(stub::Stripe))),
    alone: Some(|| Box::new(stub::Along::new(true))),
    along: Some(|| Box::new(stub::Along::new(false))),
    new: |with| Box::new(stub::Stub::new("gym", with)),
    ..NONE
};
