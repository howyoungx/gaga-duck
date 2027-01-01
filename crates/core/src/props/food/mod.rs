//! Good things to eat. No bread: that is bad for ducks.
//!
//! All of them are made by hand from few triangles (clay.rs), one file for each. Every bite taken is a mesh of its own,
//! made when it is first seen and then kept.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{Affine3A, EulerRot, Quat, Vec3};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub(in crate::props) mod clay;
mod corn;
mod fish;
mod lettuce;
mod melon;
mod peas;
mod shrimp;

/// As the menu calls them; the place in the list is the number of the food.
pub const NAMES: [&str; 6] = ["甜玉米", "小虾", "青豆", "生菜", "西瓜", "小鱼"];

/// One surface of a food, and how it shines.
struct Piece {
    mesh: Mesh,
    paint: Paint,
}

/// All of its surfaces, and the line around them.
type Made = (Vec<Piece>, Line);

/// How a food is made. After `bites` of them only that is left which nobody eats.
struct Recipe {
    bites: usize,
    /// What is left after so many bites, and where the next one goes.
    make: fn(usize) -> Made,
    lip: fn(usize) -> Vec3,
    crumb: u32,
}

const RECIPES: [Recipe; NAMES.len()] = [
    Recipe { bites: corn::BITES, make: corn::make, lip: corn::lip, crumb: 0xFFD84D },
    Recipe { bites: shrimp::BITES, make: shrimp::make, lip: shrimp::lip, crumb: 0xF6AA93 },
    Recipe { bites: peas::BITES, make: peas::make, lip: peas::lip, crumb: 0x8FD14F },
    Recipe { bites: lettuce::BITES, make: lettuce::make, lip: lettuce::lip, crumb: 0xA8DC5A },
    Recipe { bites: melon::BITES, make: melon::make, lip: melon::lip, crumb: 0xEE6F72 },
    Recipe { bites: fish::BITES, make: fish::make, lip: fish::lip, crumb: 0xA9D8EE },
];

/// How each of them lies on a plate: turned, leaning back, rolled over; and how high its middle is then.
const LIES: [([f32; 3], f32); NAMES.len()] = [
    ([0.30, -0.30, -1.25], 0.175),
    ([0.35, -0.70, 0.0], 0.184),
    ([0.25, -0.50, 0.0], 0.155),
    ([0.35, -0.90, -0.35], 0.155),
    ([0.35, -0.60, -0.25], 0.199),
    ([-0.25, -0.70, 0.10], 0.136),
];

/// Finished pieces, by food and bites taken.
type Shelf = HashMap<(usize, usize), Rc<Made>>;
thread_local!(static SHELF: RefCell<Shelf> = RefCell::default());

/// One piece of food; its meshes are made once.
pub struct Food {
    pub kind: usize,
}

impl Food {
    pub fn new(kind: usize) -> Self {
        Food { kind }
    }
    fn recipe(&self) -> &'static Recipe {
        &RECIPES[self.kind % RECIPES.len()]
    }
    fn taken(&self, eaten: f32) -> usize {
        let n = self.recipe().bites;
        ((eaten.max(0.0) * (n + 1) as f32) as usize).min(n)
    }
    /// `place`: from its own axes (origin in its middle, y up, z towards us, about 0.35 long) to the stage.
    /// `eaten`: 0 is whole, 1 is gone; in between it shows bites.
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, eaten: f32, cam: &Cam) {
        if eaten >= 1.0 {
            return;
        }
        let key = (self.kind % RECIPES.len(), self.taken(eaten));
        let pieces = SHELF.with(|s| s.borrow_mut().entry(key).or_insert_with(|| Rc::new((self.recipe().make)(key.1))).clone());
        for p in &pieces.0 {
            rig.add(&p.mesh, place, p.paint.clone(), cam);
        }
        pieces.1.draw(rig, place, Vec3::ONE, cam);
    }
    /// The colour of its crumbs (0xRRGGBB).
    pub fn crumb(&self) -> u32 {
        self.recipe().crumb
    }
    /// How many bites there are until only that is left which nobody eats, and the `eaten` after so many of them.
    pub fn bites(&self) -> usize {
        self.recipe().bites
    }
    pub fn after(&self, bites: usize) -> f32 {
        (bites as f32 + 0.5) / (self.bites() + 1) as f32
    }
    /// How it lies on a plate (props/bundle.rs): from its own axes to those of the plate.
    pub fn lies(&self) -> Affine3A {
        let ([turn, back, roll], high) = LIES[self.kind % LIES.len()];
        Affine3A::from_rotation_translation(Quat::from_euler(EulerRot::YXZ, turn, back, roll), Vec3::Y * high)
    }
    /// Where the next bite goes, in its own axes.
    pub fn lip(&self, eaten: f32) -> Vec3 {
        (self.recipe().lip)(self.taken(eaten))
    }
}

/// What comes out of food: a loose pea, a grain of corn (both two units wide), a pip of a melon, a drop of its juice (one unit wide; it sticks to what is
/// behind it, seen from +z).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loose { Pea, Pip, Juice, Grain }

pub fn loose(what: Loose, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: [OnceCell<Rc<Mesh>>; 4] = const { [const { OnceCell::new() }; 4] });
    let mesh = MADE.with(|m| m[what as usize].get_or_init(|| Rc::new(match what {
        Loose::Pea => peas::pea(Vec3::ZERO, 1.0),
        Loose::Pip => clay::egg(Vec3::ZERO, Vec3::new(0.013, 0.021, 0.008), 4, &|_| hex(0x2A1512)),
        Loose::Juice => clay::egg(Vec3::ZERO, Vec3::new(0.5, 0.5, 0.28), 4, &|_| hex(0xEF7977)),
        // (Broad at the top, and pale where it sat on the cob.)
        Loose::Grain => clay::egg(Vec3::ZERO, Vec3::new(0.85, 1.0, 0.6), 6, &|p| clay::blend(0xFFF1B8, 0xFFC93C, 0.5 + p.y)),
    })).clone());
    rig.add(&mesh, place, Paint::GLOSSY, cam);
}

/// Every duck is born with a food it likes best. It is written down nowhere: people find out.
pub fn favourite(born: f64) -> usize {
    let x = (born as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    ((x ^ (x >> 29)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 40) as usize % NAMES.len()
}

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// `with`: nothing for all of them, or the number of one.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let one = with.parse::<usize>().ok();
    let put = |rig: &mut Rig, cam: &Cam, kind: usize, at: Vec3, size: f32, turn: f32, eaten: f32| {
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(turn), at);
        Food::new(kind).draw(rig, &place, eaten, cam);
    };
    Box::new(move |rig, cam, t| {
        let swing = (t * 0.9).sin() * 0.7;
        if let Some(kind) = one {
            // Large, from both sides; small, as on the desktop; and bite by bite.
            put(rig, cam, kind, Vec3::new(-1.45, 2.15, 0.0), 5.0, swing, 0.0);
            put(rig, cam, kind, Vec3::new(1.05, 2.15, 0.0), 5.0, t * 1.4 + 2.6, 0.0);
            put(rig, cam, kind, Vec3::new(2.70, 3.0, 0.0), 1.0, swing, 0.0);
            for k in 0..7 {
                put(rig, cam, kind, Vec3::new(k as f32 * 0.86 - 2.58, 0.35, 0.0), 1.9, swing * 0.5, k as f32 / 7.0 + 0.001);
                put(rig, cam, kind, Vec3::new(k as f32 * 0.86 - 2.58, -0.55, 0.0), 1.0, swing * 0.5, k as f32 / 7.0 + 0.001);
            }
            return;
        }
        for kind in 0..NAMES.len() {
            let x = kind as f32 * 0.98 - 2.45;
            put(rig, cam, kind, Vec3::new(x, 2.9, 0.0), 1.6, t * 1.2 + kind as f32 * 0.2, 0.0);
            for (row, eaten) in [0.0, 0.30, 0.55, 0.80].into_iter().enumerate() {
                put(rig, cam, kind, Vec3::new(x, 2.18 - row as f32 * 0.76, 0.0), 1.55, swing * 0.4, eaten);
            }
            put(rig, cam, kind, Vec3::new(x, -0.75, 0.0), 1.0, 0.0, 0.0);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bite_is_a_small_whole_mesh() {
        for (r, name) in RECIPES.iter().zip(NAMES) {
            let mut full = 0;
            for taken in 0..=r.bites {
                let (pieces, _) = (r.make)(taken);
                let n: usize = pieces.iter().map(|p| p.mesh.idx.len() / 3).sum();
                assert!(n <= 900, "{name} has {n} triangles after {taken} bites");
                full = full.max(n);
                for p in &pieces {
                    let m = &p.mesh;
                    assert!(m.nrm.len() == m.pos.len() && m.col.len() == m.pos.len());
                    assert!(m.pos.iter().chain(&m.nrm).chain(&m.col).all(|v| v.is_finite()), "{name} after {taken}");
                    assert!(m.pos.iter().all(|v| v.abs().max_element() < 0.27), "{name} is too large after {taken}");
                    // Seen from outside, not from within; small folds do not matter.
                    let (mut all, mut wrong) = (0.0, 0.0);
                    for t in m.idx.chunks(3) {
                        let [a, b, c] = [0, 1, 2].map(|i| t[i] as usize);
                        let face = (m.pos[b] - m.pos[a]).cross(m.pos[c] - m.pos[a]);
                        all += face.length();
                        if face.dot((m.nrm[a] + m.nrm[b] + m.nrm[c]).normalize_or_zero()) < -0.2 * face.length() {
                            wrong += face.length();
                        }
                    }
                    assert!(wrong < 0.03 * all, "{name} after {taken}: {wrong} of {all} are inside out");
                }
            }
            println!("{name}: at most {full} triangles, {} bites", r.bites);
        }
    }

    #[test]
    fn they_lie_on_the_plate_and_not_in_it() {
        // How high the plate is, so far from its middle.
        const PLATE: [(f32, f32); 6] = [(0.0, 0.032), (0.20, 0.036), (0.262, 0.046), (0.296, 0.076), (0.312, 0.084), (0.344, 0.096)];
        let plate = |r: f32| PLATE.windows(2).find(|w| r < w[1].0).map_or(f32::MIN, |w| w[0].1 + (w[1].1 - w[0].1) * (r - w[0].0) / (w[1].0 - w[0].0));
        for (kind, (r, name)) in RECIPES.iter().zip(NAMES).enumerate() {
            let on = Food::new(kind).lies();
            for taken in [0, r.bites / 3, r.bites / 2] {
                // The deepest of its corners.
                let corners = (r.make)(taken).0.into_iter().flat_map(|p| p.mesh.pos).map(|p| on.transform_point3(p));
                let air = corners.map(|p| p.y - plate(p.x.hypot(p.z))).fold(f32::MAX, f32::min);
                println!("{name} after {taken}: {air:.3} above the plate");
                // A leaf of the corn hangs over the rim.
                assert!((if kind == 0 { -0.06 } else { -0.01 }..0.03).contains(&air), "{name} after {taken}: {air}");
            }
        }
    }

    #[test]
    fn all_foods_are_somebodys_favourite() {
        let mut n = [0; NAMES.len()];
        for i in 0..6000 {
            n[favourite(1.79e9 + i as f64 * 37.0 + 0.25)] += 1;
        }
        assert!(n.iter().all(|&k| (800..1200).contains(&k)), "{n:?}");
        assert_eq!(favourite(1.7e9), favourite(1.7e9));
    }
}
