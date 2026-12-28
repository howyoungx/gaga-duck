//! Mail: what comes from the pond and is stuck into the rim of the nest, and what people send there.
use super::clay::{biscuit, flat, foot, frame, moved, outline, roll, rounded, stalk, Lined, Shine};
use crate::light;
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

/// What it wrote, or its aunt.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    /// A picture of the pond on it.
    Postcard,
    /// A page out of the aunt's notebook.
    Aunt,
    /// An answer to somebody's letter.
    Reply,
}

/// Half the size of a card.
const HALF: Vec2 = Vec2::new(0.165, 0.118);
/// Paper is brighter than anything around it, even when it stands upright and gets little light.
const BRIGHT: f32 = 1.14;

/// Something flat on a card: on which of its layers, how far in front of the paper; its colour at its lowest and at its
/// highest place; its corners, one after the other around it, and how much of each is rounded off.
type Print = (usize, f32, [u32; 2], &'static [(f32, f32)], f32);

/// The pond in the evening: sky and water, the sun, a hill and gleams on the water.
const POSTCARD: [Print; 6] = [
    (0, 0.0125, [0xFFE3B0, 0xF2A48E], &[(-0.143, -0.002), (-0.143, -0.002), (0.143, -0.002), (0.143, -0.002), (0.143, 0.096), (-0.143, 0.096)], 0.020),
    (0, 0.0125, [0x7FB8BD, 0xF3D3A4], &[(-0.143, -0.096), (0.143, -0.096), (0.143, -0.002), (0.143, -0.002), (-0.143, -0.002), (-0.143, -0.002)], 0.020),
    (1, 0.0150, [0xFFF3CB; 2], &[(0.075, 0.022), (0.071, 0.037), (0.060, 0.048), (0.045, 0.052), (0.030, 0.048), (0.019, 0.037), (0.015, 0.022), (0.019, 0.007), (0.030, -0.004), (0.045, -0.008), (0.060, -0.004), (0.071, 0.007)], 0.008),
    (2, 0.0175, [0x5E8F74; 2], &[(-0.143, -0.004), (-0.143, -0.004), (0.014, -0.004), (-0.050, 0.026), (-0.100, 0.040), (-0.143, 0.026), (-0.143, 0.026)], 0.022),
    (2, 0.0175, [0xFFF3CB; 2], &[(0.013, -0.031), (0.077, -0.031), (0.077, -0.022), (0.013, -0.022)], 0.0045),
    (2, 0.0175, [0xFFF3CB; 2], &[(0.026, -0.051), (0.068, -0.051), (0.068, -0.043), (0.026, -0.043)], 0.0040),
];
/// Three lines in the neat hand of the aunt.
const NOTE: [Print; 3] = [
    (0, 0.0125, [0x7D90B4; 2], &[(-0.127, 0.0640), (0.117, 0.0640), (0.117, 0.0760), (-0.127, 0.0760)], 0.006),
    (0, 0.0125, [0x7D90B4; 2], &[(-0.127, 0.0260), (0.127, 0.0260), (0.127, 0.0380), (-0.127, 0.0380)], 0.006),
    (0, 0.0125, [0x7D90B4; 2], &[(-0.127, -0.0120), (0.032, -0.0120), (0.032, 0.0000), (-0.127, 0.0000)], 0.006),
];
/// The flap of a letter: from one side to the other runs the same line as around the card.
const FLAP: [Print; 2] = [
    (0, 0.0125, [0xCF9C68; 2], &[(0.0, 0.0100), (-0.1625, 0.0960), (-0.1625, 0.0860), (0.0, -0.0400), (0.1625, 0.0860), (0.1625, 0.0960)], 0.030),
    (1, 0.0150, [0xFFFBF0; 2], &[(0.126, 0.1165), (-0.126, 0.1165), (-0.150, 0.104), (-0.1625, 0.098), (0.0, -0.0280), (0.1625, 0.098), (0.150, 0.104)], 0.030),
];

/// A card of this colour, with this on it; and the line around it.
fn card(paper: u32, prints: &[Print]) -> (Vec<Mesh>, Line) {
    let rim = frame(HALF, 0.040, 6);
    let mut all = vec![biscuit(&rim, Vec2::ZERO, &[(0.0, 0.009), (0.92, 0.009), (1.0, 0.007)], &|_, front| hex(paper) * if front { BRIGHT } else { 0.95 })];
    for (layer, z, tones, corners, cut) in prints {
        if all.len() < layer + 2 {
            all.push(Mesh::default());
        }
        let mut m = flat(rounded(corners, *cut, 5, 1.0).iter().map(|p| p.extend(*z)).collect(), Vec3::ONE);
        let (low, top) = m.pos.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
        for (c, p) in m.col.iter_mut().zip(&m.pos) {
            *c = hex(tones[0]).lerp(hex(tones[1]), (p.y - low) / (top - low)) * BRIGHT;
        }
        all[layer + 1].append(&m);
    }
    (all, outline(&rim, Vec2::ZERO, hex(paper)))
}
/// The print of a foot on a card, `r` high, at a place and turned.
fn print(r: f32, tone: u32, at: [f32; 3], turn: f32) -> Mesh {
    moved(foot(r, hex(tone)), &Affine3A::from_rotation_translation(Quat::from_rotation_z(turn), at.into()))
}

/// A letter folded to something else.
struct Folded {
    corners: &'static [(f32, f32, f32)],
    /// Two shades of paper, and the triangles: three corners each, and which of the shades.
    papers: [(u32, f32); 2],
    faces: &'static [[u8; 4]],
    /// Lines along these edges, like the one around everything else: without them it would melt into a light desktop.
    rims: &'static [[u8; 2]],
    /// It is still a letter. A line of handwriting on the triangle abc, seen from where that runs counterclockwise; for both of
    /// its ends: how far from a to b, and from there how far to c.
    words: &'static [([u8; 3], [f32; 2], [f32; 2])],
}

/// Bow, stern, the top of the sail, its lower ends; on either side two corners of the bottom, the rim, the middle of the
/// sail.
const BOAT: Folded = Folded {
    corners: &[(0.31, 0.15, 0.0), (-0.31, 0.15, 0.0), (0.0, 0.33, 0.0), (-0.17, 0.10, 0.0), (0.17, 0.10, 0.0),
               (-0.16, 0.0, 0.035), (0.16, 0.0, 0.035), (0.0, 0.105, 0.115), (0.0, 0.08, 0.045),
               (-0.16, 0.0, -0.035), (0.16, 0.0, -0.035), (0.0, 0.105, -0.115), (0.0, 0.08, -0.045)],
    papers: [(0xFFF8E8, 1.30), (0xF8E9CC, 1.12)],
    faces: &[[1, 5, 7, 0], [5, 6, 7, 0], [6, 0, 7, 0], [3, 8, 2, 1], [8, 4, 2, 1],
             [1, 9, 11, 0], [9, 10, 11, 0], [10, 0, 11, 0], [3, 12, 2, 1], [12, 4, 2, 1]],
    rims: &[[3, 2], [4, 2], [1, 5], [5, 6], [6, 0], [0, 7], [7, 1], [1, 9], [9, 10], [10, 0], [0, 11], [11, 1]],
    words: &[([5, 6, 7], [0.10, 0.30], [0.90, 0.30]), ([10, 9, 11], [0.90, 0.30], [0.10, 0.30]),
             ([3, 8, 2], [0.20, 0.26], [0.94, 0.26]), ([12, 3, 2], [0.80, 0.26], [0.06, 0.26]),
             ([8, 4, 2], [0.06, 0.26], [0.68, 0.26]), ([4, 12, 2], [0.94, 0.26], [0.32, 0.26]),
             ([3, 8, 2], [0.20, 0.42], [0.94, 0.42]), ([12, 3, 2], [0.80, 0.42], [0.06, 0.42]),
             ([8, 4, 2], [0.06, 0.42], [0.52, 0.42]), ([4, 12, 2], [0.94, 0.42], [0.48, 0.42])],
};
/// Nose, keel; on either side the root of the wing and its tip. The lines run along the upper sides of its wings.
const PLANE: Folded = Folded {
    corners: &[(0.30, 0.0, 0.0), (-0.24, -0.085, 0.0), (-0.24, 0.030, 0.022), (-0.24, 0.075, 0.20), (-0.24, 0.030, -0.022), (-0.24, 0.075, -0.20)],
    papers: [(0xFFFAEE, 1.0), (0xEBD6B0, 1.1)],
    faces: &[[0, 2, 3, 0], [0, 1, 2, 1], [0, 4, 5, 0], [0, 1, 4, 1]],
    rims: &[[0, 1], [0, 3], [3, 2], [2, 1], [0, 2], [0, 5], [5, 4], [4, 1], [0, 4]],
    words: &[([2, 3, 0], [0.30, 0.10], [0.30, 0.62]), ([5, 4, 0], [0.70, 0.10], [0.70, 0.62]),
             ([2, 3, 0], [0.58, 0.08], [0.58, 0.40]), ([5, 4, 0], [0.42, 0.08], [0.42, 0.40])],
};

impl Folded {
    /// Paper, its edges, and what is written on it.
    fn make(&self) -> [Mesh; 3] {
        let mut made: [Mesh; 3] = Default::default();
        let [paper, rims, words] = &mut made;
        let at = |i: u8| Vec3::from(self.corners[i as usize]);
        for &[a, b, c, shade] in self.faces {
            let f = [at(a), at(b), at(c)];
            let out = (f[1] - f[0]).cross(f[2] - f[0]).normalize_or_zero();
            let (tone, bright) = self.papers[shade as usize];
            // Sharp creases, and it is seen from both sides.
            for (d, order) in [(out, [0, 1, 2]), (-out, [0, 2, 1])] {
                for k in order {
                    paper.idx.push(paper.pos.len() as u32);
                    paper.pos.push(f[k]);
                    paper.nrm.push(d);
                    paper.col.push(hex(tone) * bright);
                }
            }
        }
        for &[a, b] in self.rims {
            rims.append(&roll(&[at(a), at(b)], &|_| 0.0052, 5, &|_| hex(light::LINE[0][1])));
        }
        for &([a, b, c], from, to) in self.words {
            let (a, b, c) = (at(a), at(b), at(c));
            let out = (b - a).cross(c - a).normalize();
            let [from, to] = [from, to].map(|k| a.lerp(b, k[0]).lerp(c, k[1]) + out * 0.003);
            // Three words.
            for (s, t) in [(0.0, 0.28), (0.36, 0.52), (0.60, 1.0)] {
                words.append(&stalk(from.lerp(to, s), from.lerp(to, t), out, 0.0045, hex(0xA98C72)));
            }
        }
        made
    }
}

pub struct Post {
    cards: [(Vec<Mesh>, Line); 3],
    wax: Lined,
    /// What was pressed into the wax: the foot, and its shadow.
    seal: [Mesh; 2],
    boat: [Mesh; 3],
    plane: [Mesh; 3],
}

impl Post {
    pub fn make() -> Self {
        let mut cards = [card(0xFFFBF1, &POSTCARD), card(0xDCE7F3, &NOTE), card(0xFFF6E0, &FLAP)];
        // The aunt signs with a big foot.
        cards[1].0.push(print(0.048, 0xE79A4C, [0.095, -0.055, 0.0125], -0.20));
        cards[2].0.push(print(0.042, 0xEC7F3A, [0.0, -0.008, 0.0175], 0.15));
        // A drop of wax is never quite round; what was pressed into it lies deeper.
        let rim: Vec<Vec2> = (0..30).map(|i| {
            let a = i as f32 / 30.0 * TAU;
            Vec2::from_angle(a) * 0.076 * (1.0 + 0.030 * (a * 3.0 + 1.0).sin() + 0.022 * (a * 5.0).cos())
        }).collect();
        let red = hex(0xD2544D);
        let wax = biscuit(&rim, Vec2::ZERO, &[(0.0, 0.009), (0.62, 0.009), (0.74, 0.020), (0.84, 0.023), (0.94, 0.018), (1.0, 0.008)], &|p, _| red * lerp(0.62, 1.0, smooth(0.042, 0.058, p.length())));
        Post {
            cards,
            wax: (wax, outline(&rim, Vec2::ZERO, red)),
            // The foot stands out a little: it has a shadow.
            seal: [print(0.045, 0x863234, [0.0015, -0.003, 0.0120], 0.0), print(0.039, 0xECA195, [-0.001, 0.002, 0.0145], 0.0)],
            boat: BOAT.make(),
            plane: PLANE.make(),
        }
    }
    pub fn card(&self, which: Card, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        let (all, line) = &self.cards[which as usize];
        for m in all {
            by.add(rig, m, place, Paint::SOFT, cam);
        }
        by.line(rig, line, place, cam);
    }
    pub fn seal(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        by.lined(rig, &self.wax, place, Paint::SATIN, cam);
        self.seal.iter().for_each(|m| by.add(rig, m, place, Paint::SOFT, cam));
    }
    pub fn boat(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        self.boat.iter().for_each(|m| by.add(rig, m, place, Paint::SOFT, cam));
    }
    pub fn plane(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        self.plane.iter().for_each(|m| by.add(rig, m, place, Paint::SOFT, cam));
    }
}
