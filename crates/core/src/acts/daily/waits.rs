//! They have been away for a long time. It sits there and looks the way they went. As soon as somebody stirs it looks elsewhere; its
//! tail is glad all the same, until it notices, and holds it down with a wing. The tip gets out once more, and is put back.
use super::{tells, CAUGHT};
use crate::acts::keys::osc;
use crate::acts::{Act, Ctx, Flow};
use crate::lines::Say;
use crate::mien;
use crate::pose::Pose;
use crate::soft::Node;
use crate::util::{bump, hold, lerp, part, smooth};
use glam::{Vec2, Vec3};

pub const NAME: &str = "waits";
/// Away for so many seconds, they are worth waiting for.
pub const LONG: f32 = 1800.0;
/// Sits down; looks elsewhere; its tail wags until then; holds it down; the tip slips out, for so long; its eyes come back; is over.
const SITS: f32 = 0.9;
const TURNS: f32 = 0.18;
const WAGS: f32 = 1.05;
const HOLDS: f32 = 1.35;
const SLIPS: f32 = 1.95;
const OUT: f32 = 0.55;
const BACK: f32 = 2.90;
const OVER: f32 = 4.0;
/// It sits there with its side to us. Afterwards it turns so far to the other side that its whole tail is seen; and back a little when its
/// wing is to cover that.
const YAW: f32 = 1.28;
const ASIDE: f32 = 1.80;

pub struct Waits {
    /// The way they went: 1 the right of the picture, -1 the left.
    side: f32,
    sat: f32,
    /// Seconds since they are back.
    back: Option<f32>,
    /// Somebody has pressed it as it sat there, and lets go now.
    caught: bool,
}

impl Waits {
    /// `sat`: it sits there already.
    pub fn new(side: f32, sat: bool) -> Self {
        Waits { side, sat: if sat { 1.0 } else { 0.0 }, back: None, caught: false }
    }
    /// They have pressed it, and let go now: there it had looked, as it stood there.
    pub fn caught(yaw: f32) -> Self {
        Waits { back: Some(0.0), caught: true, ..Waits::new(yaw.signum(), true) }
    }
}

impl Act for Waits {
    fn name(&self) -> &'static str {
        if self.caught { CAUGHT } else { NAME }
    }
    fn pace(&self) -> f32 {
        if self.back.is_some() { 60.0 } else if self.sat < 1.0 { 30.0 } else { 10.0 }
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let s = self.side;
        if self.back.is_none() {
            self.sat = (self.sat + c.dt / SITS).min(1.0);
            // (It does not stir while they type; and for the first moment it has not settled yet.)
            if c.world.quiet < 1.0 && !c.world.typing && c.t > SITS {
                self.back = Some(0.0);
            }
        }
        let p = &mut *c.pose;
        let Some(u) = &mut self.back else {
            sits(p, self.sat);
            p.yaw = s * YAW * self.sat;
            // Its whole head goes out there, and now and then it heaves a sigh.
            let sigh = bump(part(17.0, 19.4, c.t % 23.0));
            p.head = Vec3::new(0.06 + 0.05 * sigh, -s * 0.30, -s * 0.05) * self.sat;
            p.squash -= 0.025 * sigh;
            p.breath += 0.9 * sigh;
            mien::LOW.mix(&mien::CALM, 0.55).looking(s * 0.8, 0.25).on(p, self.sat);
            p.curious = 0.0;
            return Flow::Stay;
        };
        let was = *u;
        *u += c.dt;
        let u = *u;
        let at = |x: f32| was < x && u >= x;
        // Round to the other side, in one hop.
        let turn = smooth(0.0, TURNS, u);
        let away = smooth(OVER, OVER - 0.26, u);
        sits(p, lerp(1.0, 0.6, turn) * away);
        // It is a while until it remembers its tail: then a wing lies down on that. There. And it gets out once more.
        let out = hold(u - SLIPS, OUT, 0.06, 0.10);
        let on = smooth(WAGS, HOLDS, u) * away;
        let holds = on * (1.0 - out);
        p.yaw = lerp(s * YAW, -s * lerp(ASIDE, YAW, holds), turn) * away;
        p.at.y = 0.10 * bump(part(0.0, TURNS + 0.06, u)) + 0.06 * bump(part(OVER - 0.26, OVER, u));
        p.curious = 0.0;
        // Whistles, and looks at nothing in particular. Behind it, its tail: from the ground to its back and down again, and all of its
        // other end goes along with that.
        let glad = smooth(TURNS, TURNS + 0.05, u) * smooth(HOLDS, HOLDS - 0.10, u);
        let w = osc(u - TURNS, 4.2) * glad + osc(u - SLIPS, 5.5) * out;
        p.tail = Vec2::new(-1.3 * s * w, 0.45 * turn - 0.80 * w) * away;
        p.lean.y += 0.13 * w;
        p.hips.x += 0.035 * w;
        p.head = Vec3::new(0.16, s * 0.95, s * 0.06) * turn * away;
        let mut whistles = mien::CALM.looking(-s * 0.9, 0.75);
        (whistles.beak, whistles.face.purse, whistles.face.smile) = (0.14, 0.9, 0.1);
        whistles.on(p, away);
        // The wing, and a look over its shoulder at what that does.
        let i = (s < 0.0) as usize;
        let presses = bump(part(HOLDS - 0.08, HOLDS + 0.16, u)) + 1.5 * bump(part(SLIPS + OUT - 0.08, SLIPS + OUT + 0.18, u));
        p.wing[i].swing = -1.25 * holds;
        p.wing[i].raise = 0.42 * on - 0.10 * presses;
        p.tail.x = lerp(p.tail.x, -s * 0.5, holds);
        p.tail.y = lerp(p.tail.y, -0.10, holds);
        p.squash -= 0.04 * presses;
        p.lean.y += s * 0.22 * holds;
        p.head.y += s * (-0.33 * holds + 0.30 * bump(part(WAGS - 0.05, WAGS + 0.55, u)) + 0.20 * out);
        mien::HUFFY.looking(-s * 0.7, 0.4).on(p, on * 0.9);
        mien::SURPRISED.looking(s * 0.8, -0.1).on(p, hold(u - SLIPS - 0.06, OUT, 0.05, 0.06));
        let back = smooth(BACK, BACK + 0.05, u) * away;
        mien::HUFFY.mix(&mien::SHY.looking(0.0, 0.0), 0.62).looking(s, 0.12).on(p, back);
        if at(HOLDS) || at(SLIPS + OUT) {
            c.soft.kick(Node::Butt, Vec3::new(0.0, -0.8, 0.0));
        }
        if at(HOLDS) && c.settings.talk {
            tells(c, Say::Waits);
        }
        if u < OVER { Flow::Stay } else { Flow::Done }
    }
}

/// It has sat down, `a` from 0 to 1.
fn sits(p: &mut Pose, a: f32) {
    p.hips.y = -0.05 * a;
    p.squash = 1.0 - 0.10 * a;
    for f in &mut p.foot {
        f.at.z = -0.17 * a;
    }
    for w in &mut p.wing {
        w.raise = 0.10 * a;
    }
}
