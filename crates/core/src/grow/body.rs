//! What it looks like while it is small: a ball of fluff, then all feet.
//!
//! A grown one is as it always was: for that everything in here returns in its first line, and writes nothing.
use super::{Grow, Says};
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::{Cam, Rig};
use crate::synth::Cue;
use crate::util::Rng;

/// Sheet 52 is done: new ducks (`Pet::raises`) grow up from now on, and the time machine shows how small it was.
pub const READY: bool = false;

/// How big it is, against a grown one.
pub fn size(_: &Grow) -> f32 {
    1.0
}

/// What it carries about of its egg.
#[derive(Default)]
pub struct Look {}

impl Look {
    pub fn draw(&self, _rig: &mut Rig, _cam: &Cam) {}
}

/// Its shape, added to the pose at the very end.
pub(crate) fn wear(_p: &mut Pet, _pose: &mut Pose, _dt: f32) {}

/// Its voice.
pub(crate) fn voice(_: &Grow, _cues: &mut [Cue], _rng: &mut Rng) {}

/// The time machine: as small as it was (0), or half grown (1). `Pet::present` brings back what it is.
pub(crate) fn turns(p: &mut Pet, stage: u8) {
    p.jump(1.0, false);
    let g = &mut p.memory.grow;
    (g.young, g.stage, g.up) = (true, stage, if stage > 0 { super::LANKY } else { 0 });
}

pub const SAYS: Says = &[
    ("body.small", &["我不小。是桌面太大。", "蛋壳是帽子，别乱想。", "走路会响，是地板响。", "等我长大，就不让你捏。"]),
    ("body.lanky", &["脚先到了，别的在路上。", "声音怎么劈了？不是我。", "衣服没小，是我让开了。", "这撮毛，昨天还没有。"]),
    ("body.grown", &["谁把地板调低了？", "长大了。……再捏一下。", "我一直就这么大。", "嘎。嗯？这声是我的？"]),
];
