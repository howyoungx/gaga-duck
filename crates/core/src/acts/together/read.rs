//! Reading.
use super::{stub, Deed, NONE};
use crate::mien;
use crate::pose::Pose;
use crate::util::{hold, smooth};

pub const DEED: Deed = Deed {
    name: "read",
    menu: "读书",
    far: |p| if p.times > 0 { format!("（第 {} 页）", p.far) } else { "（它说看完了）".into() },
    first: true,
    feels: ["在看书，书也在看我", "正读书，字都坐好了"],
    says: &[
        ("read.no", &["不看，字太小。", "我看图，字看我。", "不识字。……我认识图。", "书还没睡醒。"]),
        ("read.next", &["昨天那页，我记得是白的。", "书说它也想我了。", "我念到哪，书就到哪。", "昨天读到哪了，问书吧。", "我今天很立体。", "昨天那本，结局是我赢。"]),
    ],
    ends: &["one", "two"],
    seen: yawns,
    new: |with| Box::new(stub::Stub::new("read", with)),
    ..NONE
};

/// The word alone makes it yawn.
fn yawns(p: &mut Pose, t: f32, k: f32, _: f32) {
    let (wide, tired) = (hold(t - 0.12, 1.25, 0.35, 0.30) * k, smooth(1.0, 1.6, t) * k);
    mien::SLEEPY.on(p, tired);
    mien::YAWN.on(p, wide);
    p.head.x += 0.26 * wide - 0.14 * tired;
    p.squash += 0.06 * wide - 0.06 * tired;
    p.curious *= 1.0 - k;
}
