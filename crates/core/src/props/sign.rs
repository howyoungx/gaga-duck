//! A thick little board of wood on a short stick, with a few big words: it holds it up for people.
use super::board::{self, Board, Side, Stuff};
use crate::canvas::Canvas;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::text;
use crate::util::smooth;
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec3};

pub use super::board::THICK;

/// Its measures in duck units. Its own axes: the stick stands on their origin, the words look along +z.
pub const WIDE: f32 = 1.56;
pub const HIGH: f32 = 0.74;
/// So much of the stick is seen below the board.
pub const STICK: f32 = 0.15;

pub struct Sign {
    board: Board,
    stick: Mesh,
}

impl Sign {
    pub fn new() -> Self {
        let wood = |t: f32| shaded(hex(0xC98A4B).lerp(hex(0xA9692F), t), 0.9 - 0.45 * smooth(0.15, 0.5, t));
        let line: Vec<Vec3> = (0..=24).map(|i| vec3(0.0, i as f32 / 24.0 * (STICK + 0.48), -THICK * 0.5 - 0.02)).collect();
        let round = |t: f32| 0.054 * (1.0 - (1.0 - t.min(1.0 - t) / 0.05).max(0.0).powi(2)).max(0.12).sqrt();
        Sign { board: Board::new(vec2(WIDE, HIGH), STICK, Stuff::Wood), stick: Mesh::tube(&line, &round, 12, &wood) }
    }

    /// `place`: from its own axes to the stage. `words`: one or two lines.
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, words: &str, cam: &Cam) {
        rig.add(&self.stick, place, Paint::SATIN, cam);
        let back = |c: &mut Canvas, fine: f32| {
            let mid = vec2(c.w as f32, c.h as f32) * 0.5;
            for (l, x) in [("背", -0.34), ("面", 0.34)] {
                board::write(c, mid + vec2(x, 0.0) * fine, 0.20 * fine, l, Stuff::Wood);
            }
        };
        self.board.draw(rig, place, Side::Words(words, large(words)), Side::Drawn("back", &back), cam);
    }
}

/// As large as fits between the wings. Figures are narrow.
fn large(words: &str) -> f32 {
    let wide = words.split('\n').map(|l| text::measure(l, 1.0).x).fold(0.5, f32::max);
    let most = if words.contains('\n') { 0.32 } else if words.is_ascii() { 0.60 } else { 0.42 };
    (1.26 / wide).min(most)
}

/// For the turntable of acts/show.rs.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let sign = Sign::new();
    let words = if with.is_empty() { "去吃饭了".to_string() } else { with.replace('/', "\n") };
    Box::new(move |rig, cam, t| {
        let place = Affine3A::from_quat(Quat::from_euler(EulerRot::YXZ, t * 0.8, 0.0, 0.0));
        sign.draw(rig, &place, &words, cam);
    })
}
