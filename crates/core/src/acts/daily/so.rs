//! It is not hungry. Whatever they hold out to it leaves it cold: it looks the other way. Only its beak has heard nothing of that,
//! and stands wide open. Afterwards that was nothing special either, and not a crumb of it is left.
//!
//! This is laid over the meal (feed/mod.rs), and changes nothing about how it is fed: a press on the food gives it at any time.
use crate::acts::keys::{k, osc};
use crate::mien;
use crate::pose::Pose;
use crate::util::{hold, lerp, smooth};
use glam::Vec3;

pub const NAME: &str = "so";
/// So long it takes no notice, whatever is held before its beak (seconds since the food is there). Before that its head gives in,
/// from here to there, and then its eyes do.
pub const COOL: f32 = 1.50;
const HEAD: [f32; 2] = [0.62, 1.02];
const EYES: f32 = 1.12;
/// When it is down: so long it looks elsewhere, when it bends down, when it pecks up each crumb, and when that is over. If something waits
/// for it (its bed), there are no crumbs, and it is over as soon as after any other meal.
const BENDS: f32 = 1.15;
pub const PECKS: [f32; 3] = [1.55, 1.85, 2.15];
pub const OVER: f32 = 2.95;
pub const SOON: f32 = 1.70;

/// While food is held out to it, on the side `s` (1: the right of the picture): over the pose in which it wants that.
pub fn cool(p: &mut Pose, age: f32, s: f32) {
    let on = smooth(0.10, 0.24, age) * smooth(COOL + 0.35, COOL, age);
    if on <= 0.0 {
        return;
    }
    // Away with its head! But that is on a neck, and the neck wants to be there: it draws the head back to the food, beak first, and
    // that opens as it goes. The eyes hold out the longest.
    let (gives, eyes) = (smooth(HEAD[0], HEAD[1], age), smooth(EYES, EYES + 0.05, age));
    let side = s * lerp(-1.0, 0.62, gives);
    p.yaw += (side * 0.35 - p.yaw) * on;
    p.lean = p.lean.lerp(Vec3::new(-0.05 * gives, side * 0.12, -s * 0.13 * gives), on);
    p.head = p.head.lerp(Vec3::new(lerp(0.12, 0.02, gives), side * 0.62, s * 0.07), on);
    p.crane = p.crane.lerp(Vec3::new(s * 0.10, 0.0, 0.04) * gives, on);
    mien::HUFFY.looking(-s, 0.35).on(p, on);
    mien::HUFFY.mix(&mien::CRAVING, 0.62).looking(s, 0.05).on(p, on * eyes);
    p.beak = p.beak * (1.0 - on) + on * (0.85 + 0.04 * osc(age, 3.0)) * smooth(HEAD[0] - 0.10, HEAD[1], age);
    p.face.tongue = 0.6 * on * gives;
    p.cheek = p.cheek.map(|c| c * (1.0 - gives));
}

/// Afterwards, `t` seconds since it is down: it looks to the other side, and then it bends down for the crumbs, on the side `s`, if there
/// are any.
pub fn afterwards(p: &mut Pose, t: f32, s: f32, crumbs: bool) {
    let away = hold(t, BENDS, 0.14, 0.22);
    let on = smooth(0.0, 0.10, t);
    mien::HUFFY.mix(&mien::SMUG, 0.45).looking(-s * 0.8, 0.3).on(p, on);
    p.head += Vec3::new(0.10, -s * 0.42, 0.0) * away;
    p.lean.y -= s * 0.10 * away;
    // (So fat a belly does not fold: it leans forward from its feet and stretches its neck, see `dabble` in gesture.rs.)
    let a = if crumbs { smooth(BENDS - 0.05, BENDS + 0.30, t) * smooth(OVER - 0.28, OVER - 0.55, t) } else { 0.0 };
    let peck: f32 = PECKS.iter().map(|x| k!(t - x; -0.12 0, 0.0 1, 0.14 0)).sum();
    p.yaw = 0.62 * s * a;
    p.hips += Vec3::new(0.0, -0.05, -0.10) * a;
    p.lean.x += -0.46 * a - 0.05 * peck;
    p.crane += Vec3::new(0.0, -0.10, 0.12) * a;
    p.head.x += -0.18 * a - 0.10 * peck;
    p.tail.y = 0.9 * a;
    p.tail.x = 0.5 * osc(t, 4.0) * a;
    for w in &mut p.wing {
        w.raise += 0.22 * a;
    }
    mien::KEEN.looking(0.0, -0.8).on(p, a);
    p.beak = 0.35 * peck * a;
    // And up again. Has anybody seen that?
    let over = if crumbs { OVER } else { SOON };
    let back = smooth(over - 0.40, over - 0.32, t);
    mien::SHY.looking(s * 0.2, 0.25).on(p, back);
}
