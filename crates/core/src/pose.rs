//! Everything that can be moved on the duck. An act fills this in for every moment; the rig bends the shapes.
use crate::face::Face;
use glam::{Vec2, Vec3};

/// The tuft lies down (`Pose::tuft`). It is a curl, and has only one side to fall to.
pub const LIMP: Vec2 = Vec2::new(0.80, 0.30);

/// Lengths are in duck units: the duck is about 1.9 high, its feet stand at y = 0, it looks along +z (at us).
/// Left and right are as we see them: index 0 is on the right side of the picture (+x), index 1 on the left.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    /// Where the feet are, from the spot on the desktop it stands on: sideways, and up.
    pub at: Vec2,
    /// The whole duck: turned around (0 looks at us, +1.57 looks to the right of the picture), nodding, leaning.
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Height above the feet around which it nods and leans.
    pub pivot: f32,
    /// 1 as it is; 0.8 pressed flat and wide; 1.2 drawn long and thin. Keeps its volume.
    pub squash: f32,
    /// The whole duck smaller or bigger, from its feet: 1 as it is, 0 gone.
    pub size: f32,
    /// Body above the feet: shifted, and leaning (nod, turn, lean).
    pub hips: Vec3,
    pub lean: Vec3,
    /// Air in the belly, 0 to 1. The idle life fills it in.
    pub breath: f32,
    /// Head: nod (+ is up), turn (+ to the right of the picture), tilt (+ leans to the left of the picture).
    pub head: Vec3,
    /// Head moved off its neck.
    pub crane: Vec3,
    pub wing: [Wing; 2],
    pub foot: [Foot; 2],
    /// How much a foot stands on something that is up there with it, 0 to 1: it stays where it is, and its leg reaches down to it.
    pub planted: [f32; 2],
    /// 0 shut, 1 wide open.
    pub beak: f32,
    /// A mouthful blows the cheeks up: 0 as they are, 1 a good bite.
    pub cheek: [f32; 2],
    /// A swallowed bite slides down under the skin: from the throat (0) to the belly (1). Beyond: nothing to be seen.
    pub gulp: f32,
    /// How round it has eaten itself: 0 as it is, 1 it can hardly walk.
    pub belly: f32,
    /// Tail: sideways wag, and up.
    pub tail: Vec2,
    /// The tuft on its head, tipped over to its side (+ as x) and to the front, in radians: 0 stands, about 1 lies down.
    pub tuft: Vec2,
    pub face: Face,
    /// The sign in front of it, if it holds one (acts/sign.rs).
    pub stand: Stand,
    /// Something hot: red rises from the neck (0) to the top of the head (1).
    pub flush: f32,
    /// Air that is somewhere else than in its belly (acts/together/pump).
    pub swell: Swell,
    /// How much the idle life (blinking, breathing, looking at the pointer) may add, 0 to 1.
    pub life: f32,
    /// How much the head and eyes may follow the pointer, 0 to 1.
    pub curious: f32,
}

/// So much larger than they are its parts are blown up: 0 as they are, 1 twice as large.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swell {
    pub foot: [f32; 2],
    pub wing: [f32; 2],
    pub tail: f32,
    pub tuft: f32,
    /// All of it round as a ball: 1.
    pub ball: f32,
    /// As small round the middle as it was when it had just hatched: 1. Its head is not, so that looks the larger (grow/body.rs).
    pub young: f32,
}

impl Swell {
    fn mix(&self, o: &Swell, t: f32) -> Swell {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let two = |a: [f32; 2], b: [f32; 2]| [f(a[0], b[0]), f(a[1], b[1])];
        Swell { foot: two(self.foot, o.foot), wing: two(self.wing, o.wing), tail: f(self.tail, o.tail), tuft: f(self.tuft, o.tuft), ball: f(self.ball, o.ball), young: f(self.young, o.young) }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Wing {
    /// Away from the body: 0 rests, 1.5 is level, 2.6 is up.
    pub raise: f32,
    /// To the front (+) or back.
    pub swing: f32,
    /// Around its own length.
    pub twist: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    pub at: Vec3,
    /// Toes up.
    pub pitch: f32,
    /// Toes outwards.
    pub yaw: f32,
}

/// Where its sign is: how far from the place on the ground where it stands upright in front of the belly.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub at: Vec3,
    /// Its top nods to us (-) or to the duck (+); its face turns to the right of the picture (+); it leans to the left (+).
    pub turn: Vec3,
    /// 1 as it is; things that come out of nowhere are small at first.
    pub size: f32,
    /// How much each wing holds it: 1 lies on its edge, 0 does what `wing` says.
    pub grip: [f32; 2],
    /// Where on the board each wing lies: so far in from its place on the edge, and up.
    pub hand: [Vec2; 2],
}

impl Default for Stand {
    fn default() -> Self {
        Stand { at: Vec3::ZERO, turn: Vec3::ZERO, size: 1.0, grip: [1.0; 2], hand: [Vec2::ZERO; 2] }
    }
}

impl Stand {
    fn mix(&self, o: &Stand, t: f32) -> Stand {
        // What is not there yet comes from nowhere in particular.
        let a = if self.size > 0.0 { *self } else { Stand { size: 0.0, grip: self.grip, ..*o } };
        let f = |a: f32, b: f32| a + (b - a) * t;
        Stand {
            at: a.at.lerp(o.at, t),
            turn: a.turn.lerp(o.turn, t),
            size: f(a.size, o.size),
            grip: [f(a.grip[0], o.grip[0]), f(a.grip[1], o.grip[1])],
            hand: [a.hand[0].lerp(o.hand[0], t), a.hand[1].lerp(o.hand[1], t)],
        }
    }
}

impl Default for Pose {
    fn default() -> Self {
        Pose {
            at: Vec2::ZERO,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            pivot: 0.0,
            squash: 1.0,
            size: 1.0,
            hips: Vec3::ZERO,
            lean: Vec3::ZERO,
            breath: 0.0,
            head: Vec3::ZERO,
            crane: Vec3::ZERO,
            wing: [Wing::default(); 2],
            foot: [Foot::default(); 2],
            planted: [0.0; 2],
            beak: 0.0,
            cheek: [0.0; 2],
            gulp: 1.0,
            belly: 0.0,
            tail: Vec2::ZERO,
            tuft: Vec2::ZERO,
            face: Face::default(),
            stand: Stand::default(),
            flush: 0.0,
            swell: Swell::default(),
            life: 1.0,
            curious: 1.0,
        }
    }
}

impl Pose {
    /// Between two poses: `t` 0 is this one, 1 the other. Turning goes the short way round.
    pub fn mix(&self, o: &Pose, t: f32) -> Pose {
        let f = |a: f32, b: f32| a + (b - a) * t;
        let wing = |a: Wing, b: Wing| Wing { raise: f(a.raise, b.raise), swing: f(a.swing, b.swing), twist: f(a.twist, b.twist) };
        let foot = |a: Foot, b: Foot| Foot { at: a.at.lerp(b.at, t), pitch: f(a.pitch, b.pitch), yaw: f(a.yaw, b.yaw) };
        let tau = std::f32::consts::TAU;
        let turn = (o.yaw - self.yaw + tau * 1.5).rem_euclid(tau) - tau * 0.5;
        Pose {
            at: self.at.lerp(o.at, t),
            yaw: self.yaw + turn * t,
            pitch: f(self.pitch, o.pitch),
            roll: f(self.roll, o.roll),
            pivot: f(self.pivot, o.pivot),
            squash: f(self.squash, o.squash),
            size: f(self.size, o.size),
            hips: self.hips.lerp(o.hips, t),
            lean: self.lean.lerp(o.lean, t),
            breath: f(self.breath, o.breath),
            head: self.head.lerp(o.head, t),
            crane: self.crane.lerp(o.crane, t),
            wing: [wing(self.wing[0], o.wing[0]), wing(self.wing[1], o.wing[1])],
            foot: [foot(self.foot[0], o.foot[0]), foot(self.foot[1], o.foot[1])],
            planted: [f(self.planted[0], o.planted[0]), f(self.planted[1], o.planted[1])],
            beak: f(self.beak, o.beak),
            cheek: [f(self.cheek[0], o.cheek[0]), f(self.cheek[1], o.cheek[1])],
            gulp: o.gulp,
            belly: f(self.belly, o.belly),
            tail: self.tail.lerp(o.tail, t),
            tuft: self.tuft.lerp(o.tuft, t),
            face: self.face.mix(&o.face, t),
            stand: self.stand.mix(&o.stand, t),
            flush: f(self.flush, o.flush),
            swell: self.swell.mix(&o.swell, t),
            life: f(self.life, o.life),
            curious: f(self.curious, o.curious),
        }
    }
}
