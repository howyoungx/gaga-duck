//! Meeting and parting: out of the egg, hello, goodbye.
use super::keys::{gaze, osc, wave};
use super::{Act, Ctx, Flow, Room, Touch};
use crate::look;
use crate::mien::Mien;
use crate::pose::Pose;
use crate::soft::Node;
use crate::util::{hold, smooth};
use glam::Vec2;

mod bye;
mod feast;
mod hatch;
mod hello;
pub use bye::Bye;
pub use feast::Feast;
pub use hatch::Egg;
pub use hello::Hello;

/// The top of the curl on its head, at rest: words hang above it.
const TOP: f32 = look::NODES[Node::Tuft as usize].0.y;
/// So far to the side is nothing of its face: things that fly about begin there.
const BESIDE: f32 = look::SHOULDER.x + 0.35;

/// Which way the pointer is from its head: right and up, near 1 when it is far away. None: nobody has told us.
fn toward(c: &Ctx) -> Option<Vec2> {
    let d = (c.hand.pointer? - c.spot) / c.unit;
    let d = Vec2::new(d.x, -d.y - 1.25);
    Some(d / (d.length() + 1.4))
}

/// Faces one after the other: when each of them comes, and how long that takes.
fn wear(p: &mut Pose, t: f32, first: Mien, then: &[(f32, f32, Mien)]) {
    first.put(p);
    for &(at, takes, m) in then {
        m.on(p, smooth(at, at + takes, t));
    }
}

/// Shakes itself for `len` seconds: the head first, the rest of it a moment later.
fn shake(p: &mut Pose, t: f32, len: f32) {
    let w = |late: f32| osc(t - late, 6.0) * hold(t - late, len, 0.12, 0.25);
    p.head.y += 0.55 * w(0.0);
    p.head.z += 0.16 * w(0.03);
    p.lean.y += 0.24 * w(0.035);
    p.wing[0].raise += 0.24 * w(0.05);
    p.wing[1].raise -= 0.24 * w(0.05);
    p.tail.x += w(0.06);
}

/// Nobody types, nothing fills the screen, and people like to hear from it.
fn may_talk(c: &Ctx) -> bool {
    c.settings.talk && !c.world.typing && !c.world.hush
}
