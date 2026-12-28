//! A bath: whoever the foam makes of it, that is who it is.
use super::{stub, Deed, NONE};

pub const DEED: Deed = Deed {
    name: "bath",
    menu: "洗澡",
    far: |p| if p.times > 0 { format!("（变过 {} 位）", p.far) } else { "（它说昨天洗了）".into() },
    feels: ["在洗澡，先洗了水", "泡着呢，一会儿就起"],
    says: &[
        ("bath.no", &["我是水鸟。", "就洗脚。", "我自带防水。", "昨天下过雨，算洗了。"]),
        ("bath.next", &["昨天的香，我还没用完。", "不是怕水，是水怕我。", "盆今天也想我了。", "泡泡还住在我肚子里。"]),
    ],
    ends: &["one", "two"],
    new: |with| Box::new(stub::Stub::new("bath", with)),
    ..NONE
};
