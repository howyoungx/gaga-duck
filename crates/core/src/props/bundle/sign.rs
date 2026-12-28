//! A small wooden sign on a post, grass around its foot.
use super::clay::{biscuit, blade, edge, frame, moved, pieces, roll, rows, shade, Shine};
use crate::mesh::Mesh;
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::shape::ellipsoid;
use crate::util::{bump, lerp, smooth};
use glam::{Affine3A, Vec2, Vec3};

/// The board: its middle, and half its size.
pub const MID: Vec3 = Vec3::new(0.0, 0.655, 0.055);
pub const HALF: Vec2 = Vec2::new(0.40, 0.175);
/// The upper end of its post.
pub const TOP: f32 = 0.94;

pub struct Sign {
    post: Mesh,
    board: Mesh,
    grain: Mesh,
    nails: Mesh,
    grass: Mesh,
    line: Line,
}

/// The grass: where a blade stands, how high it is, how far it leans.
const GRASS: [[f32; 3]; 4] = [[-0.07, 0.17, -0.10], [-0.03, 0.12, -0.02], [0.05, 0.20, 0.07], [0.09, 0.11, 0.12]];

impl Sign {
    pub fn make() -> Self {
        // Cut by hand: no side is quite straight.
        let mut rim = frame(HALF, 0.078, 6);
        for p in &mut rim {
            *p += Vec2::new(0.010 * (p.y * 19.0).sin(), 0.009 * (p.x * 9.0 + 0.7).sin());
        }
        let wood = |p: Vec2, front: bool| {
            let c = hex(0xFBDDA6).lerp(hex(0xF0C482), 0.5 + 0.5 * (p.y * 34.0 + (p.x * 4.0).sin() * 1.6).sin());
            let rim = smooth(0.70, 1.0, (p.x / HALF.x).abs().max((p.y / HALF.y).abs()));
            c * if front { lerp(1.0, 0.86, rim) } else { 0.6 }
        };
        let board = moved(biscuit(&rim, Vec2::ZERO, &[(0.0, 0.030), (0.4, 0.030), (0.75, 0.030), (0.94, 0.028), (1.0, 0.020)], &wood), &Affine3A::from_translation(MID));
        // Grooves that are soft at both ends.
        let grain = pieces(4, &|i| {
            let (from, to, y, bow) = [(-0.33, -0.12, 0.137, 0.008), (0.02, 0.31, 0.143, -0.007), (-0.30, 0.02, -0.143, -0.006), (0.12, 0.34, -0.136, 0.008)][i];
            let way = |t: f32| MID + Vec3::new(lerp(from, to, t), y + bow * bump(t), 0.0305);
            blade(&rows(2, 3, [0.25, 0.25], &|_| 0.0055), &way, &|_| Vec3::Z, 0.002, &|_, _| hex(0xC49A62))
        });
        let line = [(0.0, 0.035), (0.004, 0.3), (-0.004, 0.6), (0.0, 0.885)].map(|(x, y)| Vec3::new(x, y, 0.0));
        let mut post = roll(&line, &|_| 0.044, 12, &|_| hex(0xD59B5C));
        shade(&mut post, &|p| p.y.min((p.z - 0.02).max(0.45 - p.y)), 0.2);
        let mut line = Line::around(&[&post, &board]);
        let grass = pieces(GRASS.len(), &|i| {
            let (way, rows) = blade_of(i);
            blade(&rows, &way, &|_| ASIDE, 0.008, &|t, _| hex(0x86A95E).lerp(hex(0xBFD07E), t) * lerp(0.7, 1.0, t))
        });
        for i in 0..GRASS.len() {
            let (way, rows) = blade_of(i);
            line = line.along(edge(&rows, &way, &|_| ASIDE), hex(0xA4BE6F));
        }
        let nail = Mesh::carve(&|p| ellipsoid(p, Vec3::ZERO, Vec3::new(0.017, 0.017, 0.010)), Vec3::ZERO, Vec3::ONE, 2, 0.1, &|_, _| hex(0x9A6B3E));
        let nails = pieces(2, &|i| moved(nail.clone(), &Affine3A::from_translation(MID + Vec3::new((i as f32 * 2.0 - 1.0) * (HALF.x - 0.045), 0.0, 0.031))));
        Sign { post, board, grain, nails, grass, line }
    }
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        by.add(rig, &self.post, place, Paint::SOFT, cam);
        by.add(rig, &self.board, place, Paint::SOFT, cam);
        by.add(rig, &self.grain, place, Paint::SOFT, cam);
        by.add(rig, &self.nails, place, Paint::SATIN, cam);
        by.add(rig, &self.grass, place, Paint::SOFT, cam);
        by.line(rig, &self.line, place, cam);
    }
}

/// Where the broad side of the grass looks.
const ASIDE: Vec3 = Vec3::new(0.2, 0.0, 1.0);

/// Where one of the blades goes, and how wide it is on its way.
fn blade_of(i: usize) -> (impl Fn(f32) -> Vec3, Vec<(f32, f32)>) {
    let [x, high, lean] = GRASS[i];
    (move |t: f32| Vec3::new(x + lean * t * t, high * t, 0.055), rows(4, 3, [0.05, 0.07], &|t| lerp(0.023, 0.009, t)))
}
