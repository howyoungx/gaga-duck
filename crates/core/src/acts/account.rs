//! It has kept accounts all the while. It takes them out, opens them, and nobody gets to see what is in them.
use super::big::{fetch, grasp, held, shifted, Things, FETCH};
use super::keys::{k, osc};
use super::{Act, Ctx, Flow};
use crate::grow;
use crate::mien;
use crate::props::toys;
use crate::reach::Reach;
use crate::rig::{Cam, Rig};
use crate::synth::Sound::{self, *};
use crate::util::{hold, smooth};
use glam::{vec3, Quat, Vec2, Vec3};

/// It is put away again, and that was it.
const AWAY: f32 = 4.3;
const END: f32 = AWAY + FETCH + 0.2;
const SCORE: &[(f32, Sound, f32, f32)] = &[(0.45, Pop, 1.3, 0.35), (1.15, Rustle, 1.6, 0.8), (3.70, Thud, 1.7, 0.4), (3.72, Chuckle, 1.1, 0.5)];

/// Says a line for this occasion. The first time with its book; when it is only that there is enough for today, without.
pub struct Account {
    says: &'static str,
    t: f32,
    out: bool,
    holds: [Reach; 2],
    things: Things,
}
impl Account {
    pub fn new(says: &'static str) -> Self {
        Account { says, t: 0.0, out: false, holds: Default::default(), things: Things::default() }
    }
    fn book(&self) -> bool {
        self.says == "grow.first"
    }
    /// How far the covers are folded back: they are towards us, and what stands in there is towards the duck.
    fn open(&self) -> f32 {
        k!(self.t; 1.00 1.40, 1.45 0.36, 3.50 0.36, 3.70 1.40)
    }
}

impl Act for Account {
    fn name(&self) -> &'static str {
        "account"
    }
    fn step(&mut self, c: &mut Ctx) -> Flow {
        (self.t, self.out) = (c.t, false);
        let t = c.t;
        if !self.book() {
            if c.at(0.3) {
                grow::tell(c, self.says);
            }
            let k = hold(t, 3.4, 0.25, 0.4);
            mien::SMUG.on(c.pose, k);
            // One, two, three; that will do.
            c.pose.head.x -= 0.06 * k * osc(t, 1.5).abs() * smooth(1.6, 1.3, t);
            c.pose.head.y += 0.16 * k * smooth(1.4, 1.7, t);
            return if t > 3.6 { Flow::Done } else { Flow::Stay };
        }
        if c.at(1.75) {
            grow::tell(c, self.says);
        }
        c.score(t - c.dt, t, SCORE);
        if c.at(3.70) {
            c.soft.bounce(-0.8);
        }
        let p = &mut *c.pose;
        self.out = fetch(p, if t < AWAY { t } else { AWAY + FETCH - t }, 1.0);
        let grip = smooth(0.40, 0.55, t) * smooth(AWAY + 0.70, AWAY + 0.55, t);
        // It reads; and as soon as somebody looks, it turns away with it.
        let reads = smooth(1.2, 1.5, t) * smooth(2.5, 2.3, t);
        let hides = smooth(2.3, 2.55, t) * smooth(AWAY, AWAY - 0.3, t);
        p.head.x -= 0.16 * reads;
        p.head.y += 0.10 * osc(t, 1.1) * reads - 0.42 * hides;
        p.yaw += 0.55 * hides;
        p.lean.z += 0.05 * hides;
        p.face.look = [0.0, -0.8 * reads];
        mien::SMUG.on(p, hides);
        self.holds = [1.0, -1.0].map(|m| grasp(c, m, 0.40, 0.62, grip));
        if t > END { Flow::Done } else { Flow::Stay }
    }
    fn reach(&self) -> [Reach; 2] {
        self.holds
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.things.pack(dt)
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.things.clear();
        if !self.out {
            return;
        }
        let open = self.open();
        let place = held(rig, vec3(0.0, 0.02, 0.10 + 0.7 * toys::BOOK.x * open.sin()));
        let place = self.things.put(0, shifted(place, Vec3::ZERO, Quat::from_rotation_x(0.25)));
        toys::book(rig, &place, [open, 0.0], Vec2::ZERO, [0.0; 2], 0, cam);
    }
}
