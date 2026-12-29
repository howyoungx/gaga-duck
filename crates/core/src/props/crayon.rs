//! A crayon: a stick of wax in a sleeve of cream paper with two bands around it. It is worn down while people draw with it. The last one
//! they get has wax at both ends, and each is of another colour.
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{Affine3A, Quat, Vec3};
use std::cell::RefCell;

/// So long it is when it is new (duck units), and so much of that is tip: that part does not get shorter.
pub const LONG: f32 = 0.45;
const TIP: f32 = 0.125;
const SLEEVE: f32 = 0.285;
/// So much of the sleeve is left in the end.
const STUMP: f32 = 0.10;
const PAPER: u32 = 0xFFF1DC;
const SIDES: usize = 12;

/// Where it is, and how much of it.
#[derive(Clone, Copy, Debug)]
pub struct At {
    /// The place of its tip on the stage, and the way from there to its other end.
    pub tip: Vec3,
    pub up: Vec3,
    /// 1: as large as it is in the wing of a duck of the usual size. 0: there is none.
    pub size: f32,
    /// How much wax is left, 1 to 0.
    pub left: f32,
}

struct Piece {
    mesh: Mesh,
    line: Line,
}
impl Piece {
    /// Something round, turned about the y axis: its radius and its colour at these heights.
    fn turned(rows: &[(f32, f32, u32)]) -> Self {
        let line: Vec<Vec3> = rows.iter().map(|r| Vec3::Y * r.0).collect();
        let last = (rows.len() - 1) as f32;
        let row = |t: f32| rows[(t * last).round() as usize];
        let mut mesh = Mesh::tube(&line, &|t| row(t).1, SIDES, &|t| hex(row(t).2));
        // A tube looks straight to its sides; where it gets thinner it looks up or down as well.
        for (i, n) in mesh.nrm.iter_mut().enumerate().take(rows.len() * SIDES) {
            let k = i / SIDES;
            let (a, b) = (rows[k.saturating_sub(1)], rows[(k + 1).min(rows.len() - 1)]);
            *n = (*n - Vec3::Y * ((b.1 - a.1) / (b.0 - a.0).max(1e-3)).clamp(-2.0, 2.0)).normalize_or(*n);
        }
        Piece { line: Line::around(&[&mesh]), mesh }
    }
    fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.mesh, place, Paint::SATIN, cam);
        self.line.draw(rig, place, Vec3::ONE, cam);
    }
}

/// Its tip, its sleeve, its other end; and of which colours they are.
struct Kit {
    wax: [u32; 2],
    pieces: [Piece; 3],
}
thread_local!(static KIT: RefCell<Option<Kit>> = const { RefCell::new(None) });

impl Kit {
    fn make(wax: [u32; 2]) -> Self {
        let [a, b] = wax;
        let tip = Piece::turned(&[(0.008, 0.014, a), (0.035, 0.025, a), (0.088, 0.043, a), (0.100, 0.047, a), (0.135, 0.047, a)]);
        let (low, high) = (0.056, 0.054);
        let sleeve = Piece::turned(&[
            (0.0, low - 0.006, PAPER), (0.010, low, PAPER), (0.036, low, PAPER), (0.037, low, a), (0.058, low, a), (0.059, low, PAPER),
            (0.226, high, PAPER), (0.227, high, b), (0.248, high, b), (0.249, high, PAPER), (0.276, high, PAPER), (SLEEVE, high - 0.006, PAPER),
        ]);
        // With one colour its end is flat; with two of them it is a tip as well.
        let end = if a == b {
            Piece::turned(&[(-0.01, 0.045, b), (0.022, 0.045, b), (0.032, 0.038, b)])
        } else {
            Piece::turned(&[(-0.01, 0.046, b), (0.022, 0.046, b), (0.040, 0.040, b), (0.085, 0.022, b), (0.105, 0.013, b)])
        };
        Kit { wax, pieces: [tip, sleeve, end] }
    }
}

/// Puts it into the picture. `wax`: the colour of its tip, and that of its other end.
pub fn draw(rig: &mut Rig, at: &At, wax: [u32; 2], cam: &Cam) {
    if at.size <= 0.0 {
        return;
    }
    KIT.with_borrow_mut(|k| {
        let k = match k {
            Some(k) if k.wax == wax => k,
            _ => k.insert(Kit::make(wax)),
        };
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(at.size), Quat::from_rotation_arc(Vec3::Y, at.up.normalize_or(Vec3::Y)), at.tip);
        let left = STUMP + (1.0 - STUMP) * at.left.clamp(0.0, 1.0);
        k.pieces[0].draw(rig, &place, cam);
        k.pieces[1].draw(rig, &(place * Affine3A::from_translation(Vec3::Y * TIP) * Affine3A::from_scale(Vec3::new(1.0, left, 1.0))), cam);
        k.pieces[2].draw(rig, &(place * Affine3A::from_translation(Vec3::Y * (TIP + SLEEVE * left))), cam);
    });
}
