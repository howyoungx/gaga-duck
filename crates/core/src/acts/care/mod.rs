//! Its small troubles, and people who have been away for days. No care they have taken or not has anything
//! to do with them, they cost nothing, and they are over by themselves.
use super::Act;
use crate::grow::Says;
use crate::pet::Pet;
use crate::pose::Pose;
use crate::rig::{Cam, Rig};

/// Sheet 55 is done: it may sneeze, and there is a line for that in the menu.
pub const READY: bool = false;

/// What is to be seen on it: a bubble at its nose, a web after some days.
#[derive(Default)]
pub struct Look {}

impl Look {
    pub fn draw(&self, _rig: &mut Rig, _cam: &Cam) {}
}

/// In every step. When something begins or ends (`Grow::ail`, `Grow::ail_day`) is decided here; diary and photograph follow by themselves.
pub(crate) fn tend(_p: &mut Pet, _dt: f32) {}

/// How that shows, added to the pose at the very end.
pub(crate) fn wear(_p: &mut Pet, _pose: &mut Pose, _dt: f32) {}

/// It has nothing else to do, and somebody is there (`grow::due`).
pub(crate) fn due(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}
/// People want it to take something for that.
pub(crate) fn cures(_p: &mut Pet) -> Option<Box<dyn Act>> {
    None
}

/// The first three of "care.ail" belong to the troubles 1, 2, 3.
pub const SAYS: Says = &[
    ("care.ail", &["我没事，是鼻子有事。", "呆毛在睡觉，别叫它。", "肚子在开会，没叫我。", "蔫？我这叫放松。"]),
    ("care.no", &["药你先喝，我看着。", "不喝。……拿走干嘛？", "苦的归你，勺子归我。", "张嘴是打哈欠，不算。"]),
    ("care.back", &["几天？我才眨了一下眼。", "网是蜘蛛的，我借它住。", "灰是攒的，别弄丢了。", "没等你，我在练不动。"]),
];
