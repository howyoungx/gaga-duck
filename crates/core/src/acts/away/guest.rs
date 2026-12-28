//! Small signs of life around the empty nest, once or twice in a minute: nothing that asks to be looked at.
use super::camp::{Camp, Thing};
use crate::canvas::Canvas;
use crate::props::bundle::{self, Shine, BOARD, BOARD_MID};
use crate::rig::{Cam, Rig};
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Guest {
    /// A dry leaf of a reed on the wind.
    Leaf,
    /// Rests on the sign for a while.
    Ladybird,
    /// The same after dark.
    Firefly,
    /// The flame leaps a little.
    Flame,
}

pub struct Visit {
    pub who: Guest,
    t: f32,
    /// From where it comes: 1 right, -1 left. And another number that makes this one different from the last.
    way: f32,
    odd: f32,
}

impl Visit {
    pub fn new(who: Guest, way: f32, odd: f32) -> Self {
        Visit { who, t: 0.0, way, odd }
    }
    fn len(&self) -> f32 {
        match self.who {
            Guest::Leaf => 5.2,
            Guest::Ladybird => 15.0,
            Guest::Firefly => 16.0,
            Guest::Flame => 0.8,
        }
    }
    /// Goes on; false: it is gone.
    pub fn step(&mut self, dt: f32) -> bool {
        self.t += dt;
        self.t < self.len()
    }
    /// Pictures a second it is worth.
    pub fn pace(&self) -> f32 {
        match self.who {
            Guest::Leaf | Guest::Flame => 30.0,
            Guest::Firefly => 15.0,
            // It sits still for most of the time.
            Guest::Ladybird => if self.moves() { 30.0 } else { 4.0 },
        }
    }
    fn moves(&self) -> bool {
        self.t < 1.5 || (6.0..7.6).contains(&self.t) || self.t > self.len() - 1.6
    }

    pub fn props(&self, camp: &Camp, rig: &mut Rig, cam: &Cam) {
        let t = self.t;
        let by = &Shine::NONE;
        match self.who {
            Guest::Leaf => {
                let k = t / self.len();
                // Swings to and fro as it sinks, and lies down for a moment at last.
                let swing = (t * 2.3 + self.odd * 6.0).sin();
                let at = camp.shift.extend(0.0) + Vec3::new(self.way * lerp(1.25, -1.05, k) + 0.22 * swing, lerp(1.50, 0.02, smooth(0.0, 0.92, k)) + 0.07 * (t * 4.6 + self.odd * 12.0).cos() * (1.0 - k), 0.95);
                let size = smooth(0.0, 0.10, k) * smooth(1.0, 0.94, k);
                // It tumbles, but never so far that only its edge is to be seen.
                let turn = Quat::from_rotation_z(0.65 * swing * (1.0 - k)) * Quat::from_rotation_x(lerp(0.60 * (t * 3.1).sin(), -0.9, k * k)) * Quat::from_rotation_y(0.9 * (t * 1.7 + self.odd * 6.0).sin());
                bundle::leaf(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at), cam, by);
            }
            Guest::Ladybird => {
                let Some(sign) = camp.place(Thing::Sign) else { return };
                let (come, go) = (smooth(1.4, 0.0, t), smooth(self.len() - 1.5, self.len(), t));
                let walk = lerp(-0.16, 0.10, smooth(6.0, 7.5, t)) * self.way;
                let seat = sign.transform_point3(BOARD_MID + Vec3::new(walk, BOARD.y + 0.004, 0.0));
                let air = come.max(go);
                let far = Vec3::new(self.way * if come > 0.0 { 0.9 } else { -0.7 } * air, 0.75 * air * air, 0.25 * air);
                let buzz = Vec3::new((t * 23.0).sin(), (t * 31.0).cos(), 0.0) * 0.018 * smooth(0.0, 0.2, air);
                let yaw = if self.way > 0.0 { 0.35 } else { std::f32::consts::PI - 0.35 };
                let size = 1.05 * smooth(1.0, 0.75, air);
                bundle::ladybird(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_x(0.25) * Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.05 * (t * 17.0).sin() * bump((t - 6.0) / 1.5)), seat + far + buzz), cam, by);
            }
            _ => {}
        }
    }
    pub fn air(&self, camp: &Camp, c: &mut Canvas, cam: &Cam) {
        if self.who != Guest::Firefly {
            return;
        }
        let t = self.t;
        let here = smooth(0.0, 1.5, t) * smooth(self.len(), self.len() - 1.5, t);
        let a = t * 0.42 + self.odd * 6.0;
        let at = camp.shift.extend(0.0) + Vec3::new(self.way * (0.95 * a.sin() + 0.18 * (t * 1.3).sin()), 0.92 + 0.34 * (t * 0.61 + self.odd * 9.0).sin(), 0.5 * a.cos());
        // It glows and fades, as if it was breathing.
        let glow = here * lerp(0.15, 1.0, (0.5 + 0.5 * (t * 2.1).sin()).powi(2));
        let r = 0.17 * cam.unit;
        c.wash(cam.at(at), r, |p| {
            let d = p.length() / r;
            if d < 0.15 { (0xFDFFD8, glow) } else { (0xD9F06A, glow * 0.62 * (1.0 - d).max(0.0).powi(2)) }
        });
    }
}
