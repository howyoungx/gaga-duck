//! What a choir needs: a stick to lead it, a wooden spoon for a microphone, and a note that has grown legs.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::{ellipsoid, round_cone, smin, ssub};
use glam::{vec3, Affine3A, Quat, Vec3};

/// A solid thing with the thin line around it.
struct Thing(Mesh, Line, Paint);
impl Thing {
    fn new(m: Mesh, paint: Paint) -> Self {
        let line = Line::around(&[&m]);
        Thing(m, line, paint)
    }
    fn draw(&self, rig: &mut Rig, at: &Affine3A, cam: &Cam) {
        rig.add(&self.0, at, self.2.clone(), cam);
        self.1.draw(rig, at, Vec3::ONE, cam);
    }
}

pub struct Things {
    baton: Thing,
    spoon: Thing,
    note: Thing,
    leg: Thing,
    eyes: Mesh,
}

/// The hollow of the note is so far above the ground when it stands.
pub const LEG: f32 = 0.17;
/// Its colour: nothing else around the duck is blue.
const NOTE: u32 = 0x3F9DB5;

impl Things {
    #[optimize(size)]
    pub fn new() -> Self {
        // The stick: people hold it where its handle is (the origin), and it points up.
        let grip = |p: Vec3| round_cone(p, vec3(0.0, -0.09, 0.0), vec3(0.0, 0.07, 0.0), 0.052, 0.030);
        let mut baton = Mesh::carve(&grip, Vec3::ZERO, vec3(0.05, 0.13, 0.05), 5, 0.05, &|_, _| hex(0xC8763E));
        baton.append(&Mesh::tube(&[vec3(0.0, 0.05, 0.0), vec3(0.0, 0.33, 0.0), vec3(0.0, 0.62, 0.0)], &|k| 0.022 - 0.010 * k, 7, &|_| hex(0xFFF3DC)));
        // The spoon: its bowl is the origin, hollow to the back, and the handle hangs down.
        let bowl = |p: Vec3| {
            let r = vec3(0.125, 0.155, 0.070);
            ssub(ellipsoid(p, Vec3::ZERO, r), ellipsoid(p, vec3(0.0, 0.0, -0.055), r * vec3(0.78, 0.80, 0.80)), 0.02)
        };
        let spoon = |p: Vec3| smin(bowl(p), round_cone(p, vec3(0.0, -0.14, 0.0), vec3(0.0, -0.58, 0.0), 0.030, 0.040), 0.05);
        let spoon = Mesh::carve(&spoon, vec3(0.0, -0.10, 0.02), vec3(0.12, 0.42, 0.08), 12, 0.08, &|_, _| hex(0xD99A5B));
        // The note, its head in the middle; the stem goes up on its right, and the flag blows out from there.
        let tilt = Quat::from_rotation_z(-0.35);
        let head = |p: Vec3| ellipsoid(tilt * p, Vec3::ZERO, vec3(0.165, 0.125, 0.10));
        let colour = |_: Vec3, _: Vec3| hex(NOTE);
        let mut note = Mesh::carve(&head, Vec3::ZERO, vec3(0.16, 0.13, 0.10), 9, 0.08, &colour);
        note.append(&Mesh::tube(&[vec3(0.135, 0.03, 0.0), vec3(0.138, 0.24, 0.0), vec3(0.14, 0.46, 0.0)], &|_| 0.028, 8, &|_| hex(NOTE)));
        note.append(&Mesh::tube(&[vec3(0.14, 0.46, 0.0), vec3(0.20, 0.37, 0.0), vec3(0.285, 0.31, 0.0), vec3(0.29, 0.21, 0.0)], &|k| 0.046 - 0.028 * k, 8, &|_| hex(NOTE)));
        let orange = |_: Vec3, _: Vec3| hex(0xF49A3C);
        let mut leg = Mesh::tube(&[vec3(0.0, 0.04, 0.0), vec3(0.0, -0.05, 0.0), vec3(0.0, -LEG + 0.02, 0.0)], &|_| 0.020, 7, &|_| hex(0xF49A3C));
        leg.append(&Mesh::carve(&|p| ellipsoid(p, vec3(0.0, -LEG + 0.018, 0.035), vec3(0.052, 0.020, 0.075)), vec3(0.0, -LEG + 0.018, 0.035), vec3(0.05, 0.02, 0.07), 5, 0.03, &orange));
        let mut eyes = Mesh::default();
        for x in [-0.055, 0.050] {
            for (r, z, up, rgb) in [(0.040, 0.082, 0.0, 0xFFFFFF), (0.024, 0.112, 0.004, 0x3A2418)] {
                let at = vec3(x, 0.035 + up, z);
                eyes.append(&Mesh::carve(&|p| ellipsoid(p, at, vec3(r, r * 1.15, 0.020)), at, vec3(r, r, 0.02), 4, 0.02, &|_, _| hex(rgb)));
            }
        }
        Things {
            baton: Thing::new(baton, Paint::SATIN),
            spoon: Thing::new(spoon, Paint::SATIN),
            note: Thing::new(note, Paint::GLOSSY),
            leg: Thing::new(leg, Paint::SATIN),
            eyes,
        }
    }
    pub fn baton(&self, rig: &mut Rig, at: &Affine3A, cam: &Cam) {
        self.baton.draw(rig, at, cam);
    }
    pub fn spoon(&self, rig: &mut Rig, at: &Affine3A, cam: &Cam) {
        self.spoon.draw(rig, at, cam);
    }
    /// `at`: the middle of its head. `legs`: how far they have grown, 0 to 1, and the phase of their steps (radians).
    #[optimize(size)]
    pub fn note(&self, rig: &mut Rig, at: &Affine3A, legs: f32, step: f32, cam: &Cam) {
        self.note.draw(rig, at, cam);
        if legs > 0.03 {
            rig.add(&self.eyes, at, Paint::GLOSSY, cam);
            for (x, phase) in [(-0.065, 0.0), (0.055, std::f32::consts::PI)] {
                let swing = Quat::from_rotation_x(0.75 * (step + phase).sin());
                self.leg.draw(rig, &(*at * Affine3A::from_scale_rotation_translation(Vec3::new(1.0, legs, 1.0), swing, vec3(x, -0.085, 0.0))), cam);
            }
        }
    }
}

thread_local!(static MADE: std::rc::Rc<Things> = std::rc::Rc::new(Things::new()));
/// They are made once.
pub fn things() -> std::rc::Rc<Things> {
    MADE.with(|m| m.clone())
}
