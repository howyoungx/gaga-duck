//! Who comes in a box, and the door that all of them come through. The box is that of crate_box.rs, with two
//! feet under it; what stands out of its roof tells who is in there: ears, feelers, eyes.
use super::crate_box::{plate, CrateBox, Peep, Words, DEEP, HIGH, HOLE, WIDE};
use super::food::clay::{egg, moved};
use super::line::Line;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{vec3, Affine3A, EulerRot, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI};

/// It is a little smaller than the one that a duck hides in, and stands so high on its legs.
const SMALL: f32 = 0.86;
const LEGS: f32 = 0.20;

/// The box in one moment. Lengths in duck units, angles in radians.
#[derive(Clone, Copy, Debug)]
pub struct Carton {
    /// Under its feet.
    pub at: Vec3,
    pub size: f32,
    pub yaw: f32,
    /// It leans to the left (+), and to the front (+).
    pub roll: f32,
    pub pitch: f32,
    pub squash: f32,
    pub feet: [Vec3; 2],
    /// So far its lids stand open, the right one first.
    pub flaps: [f32; 2],
    /// Its eyes, in the hole.
    pub eyes: [Peep; 2],
    /// Somebody looks out at the top; the box that is in the box; and what is in that. 0 to 1.
    pub head: f32,
    pub inner: f32,
    pub least: f32,
}

impl Default for Carton {
    fn default() -> Self {
        Carton { at: Vec3::ZERO, size: 1.0, yaw: 0.0, roll: 0.0, pitch: 0.0, squash: 1.0, feet: [Vec3::ZERO; 2], flaps: [0.12; 2], eyes: [Peep::default(); 2], head: 0.0, inner: 0.0, least: 0.0 }
    }
}

/// What it is made of: its feet have the colour of whoever is in there.
pub struct Parcel {
    body: CrateBox,
    foot: [Mesh; 2],
    toes: [Line; 2],
    ear: Option<[(Mesh, Line); 2]>,
    head: (Mesh, Line),
}

/// By town/words.rs, `SPECIES`: the colour of its feet, and of what stands out of the roof.
const COLOURS: [[u32; 2]; 14] = [
    [0xE79A46, 0], [0xF29A3B, 0], [0x6E6872, 0x6E6872], [0xB9814F, 0xB9814F], [0xF3E4DC, 0xF3E4DC], [0x82583D, 0x82583D], [0xDE7A3A, 0xDE7A3A],
    [0xE9BE86, 0xE9BE86], [0xF0A33A, 0x7FB4DC], [0xF5A623, 0x3E4756], [0x7DBB5B, 0x7DBB5B], [0x96A6B5, 0x96A6B5], [0xEDEFFA, 0xEDEFFA], [0x9AD6DC, 0x9AD6DC],
];

/// The one on the right, its root at the origin.
#[optimize(size)]
fn ear(species: u8, rgb: u32) -> Option<Mesh> {
    let (c, pink) = (hex(rgb), hex(0xF0A9A0));
    let fur = |p: Vec3| if p.z > 0.045 { pink } else { c };
    let lies = |m: Mesh, roll: f32| moved(m, Vec3::ZERO, Quat::from_rotation_z(roll));
    Some(match species {
        // Cat, fox: pointed.
        2 | 6 => {
            let high = if species == 6 { 0.44 } else { 0.36 };
            lies(Mesh::tube(&[vec3(0.0, -0.05, 0.0), vec3(0.0, high * 0.5, 0.0), vec3(0.0, high, 0.0)], &|t| 0.17 * (1.0 - t).max(0.10), 10, &|t| if species == 6 && t > 0.75 { hex(0x4A3228) } else { c }), -0.18)
        }
        // Dog: they hang over the edge.
        3 => lies(egg(vec3(0.12, 0.02, 0.05), vec3(0.11, 0.23, 0.07), 5, &|_| c), 0.75),
        4 => lies(egg(vec3(0.0, 0.33, 0.0), vec3(0.105, 0.38, 0.06), 5, &fur), -0.10),
        5 | 7 => egg(vec3(0.0, 0.10, 0.0), vec3(0.16, 0.16, 0.07), 5, &fur),
        // Bird, penguin, ghost, blob: only the top of it.
        8 | 9 => lies(Mesh::tube(&[vec3(-0.30, -0.04, 0.0), vec3(-0.24, 0.16, 0.0), vec3(-0.10, 0.26, 0.0)], &|t| 0.06 * (1.0 - 0.7 * t), 8, &|_| c), 0.0),
        // Frog: that is where its eyes are.
        10 => {
            let mut m = egg(vec3(0.0, 0.12, 0.0), vec3(0.17, 0.18, 0.15), 5, &|_| c);
            m.append(&egg(vec3(0.0, 0.15, 0.09), vec3(0.11, 0.11, 0.08), 4, &|_| hex(0xFFFBF0)));
            m.append(&egg(vec3(-0.02, 0.15, 0.15), vec3(0.055, 0.065, 0.035), 4, &|_| hex(0x2B1A14)));
            m
        }
        // Robot: feelers with a light on them.
        11 => {
            let mut m = Mesh::tube(&[vec3(0.0, -0.05, 0.0), vec3(0.02, 0.16, 0.0), vec3(0.08, 0.32, 0.0)], &|_| 0.022, 8, &|_| c);
            m.append(&egg(vec3(0.085, 0.36, 0.0), Vec3::splat(0.07), 4, &|_| hex(0xF0705C)));
            m
        }
        12 | 13 => egg(vec3(-0.12, 0.02, 0.0), vec3(0.30, 0.20, 0.24), 5, &|_| c),
        _ => return None,
    })
}

impl Parcel {
    /// `tone`: other feet than its kind has (0: none).
    #[optimize(size)]
    pub fn new(species: u8, words: Words, tone: u32) -> Self {
        let [feet, out] = COLOURS.get(species as usize).copied().unwrap_or(COLOURS[0]);
        let c = hex(if tone > 0 { tone } else { feet });
        let one = |m: f32| {
            let mut o = egg(vec3(0.0, 0.035, 0.02), vec3(0.13, 0.05, 0.13), 4, &|_| c);
            for a in [-0.55f32, 0.0, 0.55] {
                o.append(&moved(egg(vec3(0.0, 0.032, 0.15), vec3(0.055, 0.042, 0.10), 4, &|_| c), Vec3::ZERO, Quat::from_rotation_y(a + 0.12 * m)));
            }
            o.append(&Mesh::tube(&[vec3(0.0, 0.05, -0.02), vec3(0.0, LEGS + 0.06, -0.02)], &|_| 0.046, 8, &|_| c * 0.94));
            o
        };
        let foot = [1.0, -1.0].map(one);
        let ear = ear(species, out).map(|m| {
            [m.mirrored(), m].map(|m| {
                let l = Line::around(&[&m]);
                (m, l)
            })
        });
        let fuzz = egg(Vec3::ZERO, vec3(0.38, 0.30, 0.25), 6, &|p| hex(0x5A463C) * (0.86 + 0.5 * p.y.max(0.0)));
        let head = Line::around(&[&fuzz]);
        Parcel { body: CrateBox::saying(words), toes: [0, 1].map(|i| Line::around(&[&foot[i]])), foot, ear, head: (fuzz, head) }
    }
    /// What is written on it is painted before anybody sees it.
    pub fn warms(&self, cam: &Cam) {
        self.body.warms(cam);
    }

    #[optimize(size)]
    fn one(&self, rig: &mut Rig, ground: &Affine3A, s: &Carton, deep: u32, cam: &Cam) {
        for (i, m) in [1.0, -1.0].into_iter().enumerate() {
            let at = *ground * Affine3A::from_translation(vec3(0.30 * m, 0.0, 0.14) + s.feet[i]);
            rig.add(&self.foot[i], &at, Paint::SATIN, cam);
            self.toes[i].draw(rig, &at, Vec3::ONE, cam);
        }
        let wide = 1.0 / s.squash.sqrt();
        let turn = Quat::from_euler(EulerRot::ZXY, s.roll, s.pitch, 0.0);
        let place = *ground * Affine3A::from_scale_rotation_translation(vec3(wide, s.squash, wide) * SMALL, turn, Vec3::Y * LEGS);
        self.body.draw(rig, &place, s.flaps, Peep::default(), cam);
        // It has eyes in the dark.
        let to = |at: Vec3, k: f32| place * Affine3A::from_scale_rotation_translation(Vec3::splat(k), Quat::from_rotation_x(-FRAC_PI_2), at);
        if s.head < 0.05 && s.eyes[0].there > 0.0 {
            self.body.eyes(rig, &to(vec3(HOLE.x, HOLE.y, DEEP + 0.004), 0.60), Default::default(), 0.0, s.eyes, cam);
        }
        if s.head > 0.01 {
            let up = HIGH - 0.34 + 0.46 * s.head;
            rig.add(&self.head.0, &(place * Affine3A::from_translation(Vec3::Y * up)), Paint::SOFT, cam);
            self.head.1.draw(rig, &(place * Affine3A::from_translation(Vec3::Y * up)), Vec3::ONE, cam);
            self.body.eyes(rig, &to(vec3(0.0, up + 0.07, 0.262), 0.78), Default::default(), 0.0, s.eyes, cam);
        }
        if let Some(ears) = &self.ear {
            for ((side, open), (m, l)) in [1.0, -1.0].into_iter().zip(s.flaps).zip(ears.iter().rev()) {
                // (They go along with the lids.)
                let round = Quat::from_rotation_y(if side > 0.0 { 0.0 } else { PI });
                let lid = Affine3A::from_rotation_translation(round * Quat::from_rotation_z(-open), vec3(side * WIDE, HIGH, 0.0));
                let at = place * lid * Affine3A::from_rotation_translation(round, vec3(-0.34, 0.03, 0.30 * side));
                rig.add(m, &at, Paint::SOFT, cam);
                l.draw(rig, &at, Vec3::ONE, cam);
            }
        }
        // The box in the box, and the one in that.
        let up = [s.inner, s.least][deep.min(1) as usize];
        if deep < 2 && up > 0.01 {
            let at = place * Affine3A::from_scale_rotation_translation(Vec3::splat(0.60), Quat::from_rotation_y(0.18), vec3(0.0, HIGH - 0.84 + 0.86 * up, 0.0));
            let lids = if deep == 0 { [0.12 + 9.5 * s.least.min(0.2); 2] } else { [0.12; 2] };
            let small = Carton { flaps: lids, squash: 1.0, roll: 0.0, pitch: 0.0, feet: [Vec3::ZERO; 2], head: 0.0, ..*s };
            self.one(rig, &at, &small, deep + 1, cam);
        }
    }
    pub fn draw(&self, rig: &mut Rig, s: &Carton, cam: &Cam) {
        if s.size > 0.02 {
            let ground = Affine3A::from_scale_rotation_translation(Vec3::splat(s.size), Quat::from_rotation_y(s.yaw), s.at);
            self.one(rig, &ground, s, 0, cam);
        }
    }
}

/// Half as wide as the way through it is, and how high that is.
pub const WAY: f32 = 0.60;
pub const DOOR: f32 = 1.94;

/// A door that stands there by itself. Who comes in is a little wider than that.
pub struct Door {
    posts: [Mesh; 3],
    leaf: [Mesh; 3],
    knob: Mesh,
    lines: [Line; 4],
}

impl Default for Door {
    #[optimize(size)]
    fn default() -> Self {
        let (w, h, wood) = (WAY, DOOR, hex(0xB9794A));
        let posts = [(vec3(w, 0.0, -0.07), vec3(w + 0.12, h + 0.12, 0.07)), (vec3(-w - 0.12, 0.0, -0.07), vec3(-w, h + 0.12, 0.07)), (vec3(-w - 0.17, h, -0.09), vec3(w + 0.17, h + 0.14, 0.10))].map(|(a, b)| plate(a, b, wood));
        // The leaf, its hinge at the origin.
        let leaf = plate(vec3(-2.0 * w, 0.02, -0.035), vec3(0.0, h, 0.035), hex(0x86B7A8));
        let panel = |a: f32, b: f32| plate(vec3(-2.0 * w + 0.17, a, 0.02), vec3(-0.17, b, 0.05), hex(0xA3CDBE));
        let ([low, _], [high, _]) = (panel(0.20, 0.82), panel(1.02, 1.74));
        let lines = [Line::around(&[&posts[0][1]]), Line::around(&[&posts[1][1]]), Line::around(&[&posts[2][1]]), Line::around(&[&leaf[1]])];
        let [[a, _], [b, _], [c, _]] = posts;
        let [leaf, _] = leaf;
        Door { posts: [a, b, c], leaf: [leaf, low, high], knob: egg(vec3(-2.0 * w + 0.12, 0.90, 0.09), Vec3::splat(0.055), 4, &|_| hex(0xF2C14E)), lines }
    }
}

impl Door {
    /// `place`: from the middle of its sill to the stage. `open`: so far its leaf has swung away from us (radians).
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, open: f32, cam: &Cam) {
        for (m, l) in self.posts.iter().zip(&self.lines) {
            rig.add(m, place, Paint::GENTLE, cam);
            l.draw(rig, place, Vec3::ONE, cam);
        }
        let at = *place * Affine3A::from_rotation_translation(Quat::from_rotation_y(-open), Vec3::X * WAY);
        self.leaf.iter().for_each(|m| rig.add(m, &at, Paint::GENTLE, cam));
        rig.add(&self.knob, &at, Paint::GLOSSY, cam);
        self.lines[3].draw(rig, &at, Vec3::ONE, cam);
    }
}
