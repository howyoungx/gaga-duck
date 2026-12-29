//! A small photograph on paper. It is made out of the picture of the duck that has just been drawn, on a ground of cream.
use crate::canvas::Canvas;
use crate::mesh::{Mesh, Texture};
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::rc::Rc;

/// The paper, in duck units; and the picture on it: so much of it is left free on both sides, above, and below.
pub const WIDE: f32 = 0.42;
pub const TALL: f32 = 0.52;
const RIM: [f32; 3] = [0.028, 0.028, 0.087];
/// Its pixels for one duck unit.
const FINE: f32 = 400.0;

pub struct Print(Rc<Texture>);

impl Print {
    /// Takes what is there around `mid` (pixels of the canvas). `smears`: above the row `low` it has moved so many pixels while it was
    /// taken.
    #[optimize(size)]
    pub fn of(c: &Canvas, mid: Vec2, half: Vec2, smears: f32, low: f32) -> Print {
        let (w, h) = ((WIDE * FINE) as usize, (TALL * FINE) as usize);
        let [side, top, foot] = RIM.map(|r| r * FINE);
        let inner = vec2(w as f32 - 2.0 * side, h as f32 - top - foot);
        // Between four pixels, or an even mean of more of them: what is left out there is cream.
        let at = |x: f32, y: f32| -> [f32; 4] {
            let (i, j) = ((x - 0.5).floor(), (y - 0.5).floor());
            let (fx, fy) = (x - 0.5 - i, y - 0.5 - j);
            let mut o = [0.0; 4];
            for (dx, dy, k) in [(0.0, 0.0, (1.0 - fx) * (1.0 - fy)), (1.0, 0.0, fx * (1.0 - fy)), (0.0, 1.0, (1.0 - fx) * fy), (1.0, 1.0, fx * fy)] {
                let (x, y) = (i + dx, j + dy);
                if x >= 0.0 && y >= 0.0 && (x as usize) < c.w && (y as usize) < c.h {
                    let p = c.px[y as usize * c.w + x as usize];
                    (0..4).for_each(|q| o[q] += k * p[q] as f32);
                }
            }
            o
        };
        let mut rgb = Vec::with_capacity(w * h * 3);
        for y in 0..h {
            for x in 0..w {
                let q = (vec2(x as f32 + 0.5 - side, y as f32 + 0.5 - top)) / inner;
                if q.cmplt(Vec2::ZERO).any() || q.cmpgt(Vec2::ONE).any() {
                    rgb.extend([0xFF, 0xFE, 0xFA]);
                    continue;
                }
                let p = mid + (q * 2.0 - 1.0) * half;
                let n = if smears > 0.0 && p.y < low { 9 } else { 1 };
                let mut o = [0.0; 4];
                for k in 0..n {
                    let by = if n > 1 { (k as f32 / 8.0 - 0.35) * smears * ((low - p.y) / half.y).min(1.0) * 1.6 } else { 0.0 };
                    let s = at(p.x + by, p.y);
                    (0..4).for_each(|i| o[i] += s[i] / n as f32);
                }
                let warm = [0xF9, 0xDA, 0xA0].map(|v| v as f32 * (1.02 - 0.08 * q.y));
                rgb.extend([0, 1, 2].map(|i| (o[i] + warm[i] * (1.0 - o[3] / 255.0)).clamp(0.0, 255.0) as u8));
            }
        }
        Print(Rc::new(Texture::new(w, h, &rgb, WIDE)))
    }
}

/// A leaf of paper around the origin, larger by `more`, so far to the front.
fn leaf(more: f32, z: f32) -> Mesh {
    let half = vec2(WIDE, TALL) * 0.5 + more;
    let pos = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y)| vec3(x * half.x, y * half.y, z)).to_vec();
    let mut m = Mesh::new(pos, vec![0, 1, 2, 0, 2, 3]);
    m.uv = vec![vec2(0.0, 1.0), vec2(1.0, 1.0), vec2(1.0, 0.0), vec2(0.0, 0.0)];
    m
}
thread_local!(static LEAVES: [Mesh; 2] = {
    let mut line = leaf(0.014, 0.0);
    line.uv.clear();
    line.col.fill(hex(0x7A4C26));
    [line, leaf(0.0, 0.012)]
});
/// Before it is developed it is white.
pub fn card(rig: &mut Rig, print: Option<&Print>, at: &Affine3A, cam: &Cam) {
    thread_local!(static WHITE: Rc<Texture> = Rc::new(Texture::new(2, 2, &[0xFF; 12], WIDE)));
    let skin = print.map_or_else(|| WHITE.with(Rc::clone), |p| p.0.clone());
    LEAVES.with(|[line, paper]| {
        rig.add(line, at, Paint::SOFT, cam);
        rig.add(paper, at, Paint::picture(skin, true), cam);
    });
    debug_assert!(at.translation.is_finite() && Vec3::from(at.translation).length() < 99.0);
}
