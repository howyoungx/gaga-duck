//! What it looks like while it is small: a ball of fluff, then all feet.
//!
//! A grown one is as it always was: for that everything in here returns in its first line, and writes nothing.
use super::{Grow, Says, Stage, GROWN, LANKY};
use crate::acts::molt;
use crate::pet::Pet;
use crate::pose::{Pose, LIMP};
use crate::props::egg;
use crate::reach::Reach;
use crate::rig::{Cam, Hook, Rig};
use crate::synth::Cue;
use crate::util::{glide, Rng};
use glam::{vec3, Affine3A, Quat, Vec3};

/// Sheet 52 is done: new ducks (`Pet::raises`) grow up from now on, and the time machine shows how small it was.
pub const READY: bool = true;

/// How far it has come within its stage: 1 at most, and there it waits until it has changed.
fn within(g: &Grow) -> f32 {
    let (from, to) = if g.stage() == Stage::Fluff { (0, LANKY) } else { (LANKY, GROWN) };
    (g.up.saturating_sub(from) as f32 / (to - from) as f32).min(1.0)
}

/// How big it is, against a grown one.
pub fn size(g: &Grow) -> f32 {
    match g.stage() {
        Stage::Grown => 1.0,
        Stage::Fluff => 0.66 + 0.08 * within(g),
        Stage::Lanky => 0.82 + 0.12 * within(g),
    }
}

/// So large is the piece of shell on its head.
pub(crate) const CAP: f32 = 0.54;

/// What it carries about of its egg; and when something is going to happen to it next.
pub struct Look {
    /// The shell is there: 1.
    on: f32,
    /// It has slid down over its eyes: 1.
    slid: f32,
    /// It has thrown that off as it hatched, and has not been to fetch it yet.
    pub(crate) lost: bool,
    /// It is just changing (acts/molt.rs).
    changing: bool,
    /// Seconds until the next mishap.
    pub(crate) wait: f32,
}
impl Default for Look {
    fn default() -> Self {
        Look { on: 0.0, slid: 0.0, lost: false, changing: false, wait: 50.0 }
    }
}

impl Look {
    /// Of one that people see for the first time: with its shell on, if it is so small and has nothing else on its head.
    pub(crate) fn capped(g: &Grow, wear: u8) -> Self {
        Look { on: (g.stage() == Stage::Fluff && wear == 0) as u8 as f32, ..Look::default() }
    }
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        if self.on > 0.0 {
            let place = sits(rig, self.slid) * Affine3A::from_scale(Vec3::splat(CAP * self.on * (1.0 + 0.95 * self.slid)));
            egg::cap(rig, &place, &cam.worn());
        }
    }
}
/// Where the shell is on its head, `slid` down over its eyes so far.
pub(crate) fn sits(rig: &Rig, slid: f32) -> Affine3A {
    rig.hook(Hook::Crown) * Affine3A::from_rotation_translation(Quat::from_rotation_x(0.95 * slid) * Quat::from_rotation_z(0.22 * (1.0 - slid)), vec3(-0.10 * (1.0 - slid), -0.06 - 0.28 * slid, 0.30 * slid))
}

/// The shape of one that is so old. `reach`: what its wings hold.
pub(crate) fn shapes(g: &Grow, reach: &[Reach; 2], pose: &mut Pose) {
    let stage = g.stage();
    if stage == Stage::Grown {
        return;
    }
    let u = within(g);
    let fluff = stage == Stage::Fluff;
    // [round the middle, wings, feet, tail, curl]
    let by = if fluff { [1.0, -0.35, -0.10, -0.45, -0.50] } else { [0.25 - 0.25 * u, 0.18 * u - 0.18, 0.40 - 0.28 * u, -0.20 * (1.0 - u), -0.10 * (1.0 - u)] };
    let s = &mut pose.swell;
    s.young += by[0];
    for i in 0..2 {
        // (What holds something has to be long enough for it.)
        s.wing[i] += by[1] * (1.0 - reach[i].grip.clamp(0.0, 1.0));
        s.foot[i] += by[2];
    }
    s.tail += by[3];
    s.tuft += by[4];
    if fluff {
        // (So short they are, folded, that nobody would see them.)
        pose.wing.iter_mut().for_each(|w| w.raise += 0.22);
        pose.crane.y -= 0.04;
        pose.face.eye.iter_mut().for_each(|e| e.size *= 1.12);
    } else {
        // It has shot up, and it will be a while until there is anything round again. Its curl does not know yet where to go.
        let odd = 1.0 - u;
        pose.squash *= 1.0 + 0.07 * odd;
        pose.crane.y += 0.05 * odd;
        pose.tuft += LIMP * 0.75 * odd;
    }
}

/// Its shape, added to the pose at the very end.
pub(crate) fn wear(p: &mut Pet, pose: &mut Pose, dt: f32) {
    let doing = p.doing();
    let g = &mut p.memory.grow;
    let look = &mut p.looks.body;
    look.lost |= doing == "egg";
    // Whoever is called away in the middle of it has changed all the same.
    let changes = doing == molt::NAME;
    if look.changing && !changes && molt::ripe(g) {
        molt::changes(g);
    }
    look.changing = changes;
    let stage = g.stage();
    if stage == Stage::Grown {
        look.on = 0.0;
        return;
    }
    let fluff = stage == Stage::Fluff;
    shapes(g, &p.rig.reach, pose);
    if doing == "idle" {
        look.wait -= dt;
        // It does not take long to miss its shell; and what itches does not wait for minutes.
        if fluff && look.lost {
            look.wait = look.wait.min(0.8);
        } else if molt::ripe(&p.memory.grow) {
            look.wait = look.wait.min(10.0);
        }
    }
    let landed = doing == molt::CAP && p.act_t >= molt::LANDS;
    let wears = fluff && (landed || !look.lost && doing != molt::CAP) && p.dress.worn().is_none() && !crate::dress::aside(p, 0);
    let look = &mut p.looks.body;
    if landed {
        (look.lost, look.on) = (false, 1.0);
    }
    glide(&mut look.on, wears as u8 as f32, 0.05, dt);
    if !fluff || !wears && (look.on < 0.01 || doing == molt::CAP) {
        look.on = 0.0;
    }
    look.slid = if doing == molt::SLIP { molt::slides(p.act_t) } else { 0.0 };
}

/// Its voice: high; then it breaks.
pub(crate) fn voice(g: &Grow, cues: &mut [Cue], rng: &mut Rng) {
    let stage = g.stage();
    if stage == Stage::Grown {
        return;
    }
    for c in cues.iter_mut().filter(|c| c.sound.is_voice()) {
        c.pitch *= if stage == Stage::Fluff { 1.30 } else if rng.next() % 6 == 0 { 1.5 } else { 1.12 };
    }
}

/// The time machine: as small as it was (0), or half grown (1): that one they see come out of its fluff, if it has nothing else to do.
/// `Pet::present` brings back what it is. (A year from now: later.rs.)
pub(crate) fn turns(p: &mut Pet, stage: u8) {
    p.jump(1.0, false);
    let shows = stage > 0 && free(p);
    let g = &mut p.memory.grow;
    (g.young, g.stage, g.up) = (true, if shows { 0 } else { stage }, if stage > 0 { LANKY } else { 0 });
    p.looks.body = Look { wait: 7.0, ..Look::default() };
    p.soft.bounce(-1.6);
    if shows {
        p.play(Box::new(molt::Molt::from(-1.3)), 0.3);
    }
}
/// It is what it was again: grown up in one go, if it has been small there.
pub(crate) fn returns(p: &mut Pet, was: Stage) {
    if was < Stage::Grown && p.memory.grow.stage() == Stage::Grown && free(p) {
        p.play(Box::new(molt::Molt::from(1.3)), 0.2);
    }
}
fn free(p: &Pet) -> bool {
    matches!(p.doing(), "idle" | molt::NAME | molt::SLIP | molt::CAP) && !p.hidden
}

pub const SAYS: Says = &[
    ("body.small", &["我不小。是桌面太大。", "蛋壳是帽子，别乱想。", "走路会响，是地板响。", "等我长大，就不让你捏。"]),
    ("body.lanky", &["脚先到了，别的在路上。", "声音怎么劈了？不是我。", "衣服没小，是我让开了。", "这撮毛，昨天还没有。"]),
    ("body.grown", &["谁把地板调低了？", "长大了。……再捏一下。", "我一直就这么大。", "嘎。嗯？这声是我的？"]),
];
