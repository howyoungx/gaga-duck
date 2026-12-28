//! The wooden bedstead, turned and sawn, every edge rounded.
use super::clay::{block, board, curve, turned};
use super::{cover, laid, light, place, quilt, tilt, Kit, Thing, FOOT, HALF, HEAD, TOP};
use crate::mesh::Texture;
use crate::rig::Cam;
use crate::util::smooth;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

/// Half the way between its posts, and how thick the boards are.
const OUT: f32 = HALF + 0.03;
const THICK: f32 = 0.16;

fn outline(half: &[(f32, f32)]) -> Vec<Vec2> {
    let mut l: Vec<Vec2> = half.iter().map(|p| Vec2::new(p.0, p.1)).collect();
    l.extend(half.iter().rev().skip(1).map(|p| Vec2::new(-p.0, p.1)));
    curve(&l, 5, false)
}

/// Head end, sides and the two posts there; and what stands in front of the quilt: the foot end.
pub fn planks(wood: &Rc<Texture>) -> (Vec<Thing>, Vec<Thing>) {
    let (mut back, mut front) = (Vec::new(), Vec::new());
    let w = OUT - 0.05;
    // Head board: three soft points, like a webbed foot.
    let h = 1.22;
    let line = outline(&[(w, 0.16), (w, 0.42), (w, 0.62), (w - 0.03, 0.75), (w - 0.13, 0.85), (w - 0.27, 0.87), (w - 0.40, 0.85), (w - 0.53, 0.92), (w - 0.65, h - 0.13), (w - 0.76, h - 0.03), (0.0, h)]);
    let zh = HEAD - 0.085;
    back.push(Thing::of(board(&line, Vec2::new(0.0, 0.66), zh, THICK, 0.068, 0.02, 9), 0xFFFFFF).wear(wood, |p, _| Vec2::new(p.x / 2.8 + 0.5, p.y / 1.4)).polished(0.22));
    // Foot board: low, one gentle wave, with a heart set into it.
    let f = TOP + 0.10;
    let line = outline(&[(w, 0.11), (w, 0.24), (w, f - 0.09), (w - 0.05, f - 0.01), (w - 0.18, f + 0.02), (w - 0.45, f + 0.05), (0.0, f + 0.10)]);
    let zf = FOOT + 0.10;
    front.push(Thing::of(board(&line, Vec2::new(0.0, 0.32), zf, THICK, 0.068, 0.02, 7), 0xFFFFFF).wear(wood, |p, _| Vec2::new(p.x / 2.8 + 0.5, p.y / 1.4 + 0.42)).polished(0.22));
    let heart: Vec<Vec2> = (0..40).map(|k| {
        let t = -(k as f32) / 40.0 * TAU;
        Vec2::new(16.0 * t.sin().powi(3), 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) * 0.0066 + Vec2::new(0.0, 0.31)
    }).collect();
    let mut heart: Vec<Vec2> = heart;
    for _ in 0..7 { heart = (0..40).map(|k| heart[k] * 0.4 + (heart[(k + 1) % 40] + heart[(k + 39) % 40]) * 0.3).collect() }
    front.push(Thing::of(board(&heart, Vec2::new(0.0, 0.32), zf + THICK * 0.5 + 0.026, 0.05, 0.016, 0.022, 4), 0xFFF1D8).polished(0.3));
    // Posts with round heads.
    let post = |top: f32, ball: f32| {
        let l = [(0.0, 0.0), (0.075, 0.0), (0.100, 0.02), (0.106, 0.06), (0.092, 0.13), (0.092, top * 0.4), (0.092, top * 0.7), (0.092, top - 0.02), (0.080, top)];
        let mut l = curve(&l.map(|p| Vec2::new(p.0, p.1)), 3, false);
        l.extend((1..=9).map(|k| {
            let a = -FRAC_PI_2 + 0.60 + (PI - 0.60) * k as f32 / 9.0;
            Vec2::new(ball * a.cos(), top + ball * 0.86 + ball * a.sin())
        }));
        l
    };
    for (z, top, ball, to) in [(zh, 0.77, 0.128, &mut back), (zf, TOP, 0.122, &mut front)] {
        for s in [1.0f32, -1.0] {
            to.push(Thing::of(turned(Vec3::new(s * OUT, 0.0, z), &post(top, ball), 24), 0xFFFFFF).wear(wood, move |p, n| Vec2::new(p.y / 2.8 + 0.2 + 0.1 * s, 0.5 + 0.10 * n.x + 0.1 * n.z)).polished(0.32));
        }
    }
    for s in [1.0f32, -1.0] {
        let m = block(Vec3::new(s * OUT, 0.235, (HEAD + FOOT) * 0.5), Vec3::new(0.055, 0.110, (FOOT - HEAD) * 0.5 + 0.02), 0.045, [1, 3, 16], 3);
        back.push(Thing::of(m, 0xFFFFFF).wear(wood, |p, _| Vec2::new(p.z / 2.8 + 0.5, p.y / 1.4 + 0.3)).polished(0.22));
    }
    let rails = back.len() - 2;
    let name = |(k, t): (usize, Thing)| t.called(if k >= rails { "rail" } else { "frame" });
    (back.into_iter().enumerate().map(name).collect(), front.into_iter().map(|t| t.called("frame")).collect())
}

impl Kit {
    /// Is wood the first thing at this place, or the floor below that: duck units from the bed's middle, to the right and up?
    /// The foot end stands before everything else; the side that is nearer to us only where no quilt hangs down over it.
    /// `pull`: how far that is off.
    pub fn wood_at(&self, at: Vec2, pull: f32) -> bool {
        let (cam, way, at) = (Cam::new(0.0, 0.0, 1.0, tilt()), place(), Vec2::new(at.x, -at.y));
        let seen = |t: light::Tri| t.map(|p| cam.at(way.transform_point3(p)) - at);
        // One of its edges crosses the upright through that place, right there or further up.
        let over = |t: &Thing| t.tris().map(seen).any(|t| (0..3).any(|i| {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            (a.x <= 0.0) != (b.x <= 0.0) && a.y - a.x * (b.y - a.y) / (b.x - a.x) <= 0.0
        }));
        if self.front.iter().any(over) { return true }
        if !self.back.iter().any(|t| t.name == "rail" && t.m.pos[0].x < 0.0 && over(t)) { return false }
        let sheet = quilt::Sheet::over(&self.hill.clone().sunk(pull).raised(&self.bare, laid(pull)), pull);
        let on = |t: [Vec2; 3]| { let s = [0, 1, 2].map(|i| t[i].perp_dot(t[(i + 1) % 3]) > 0.0); s[0] == s[1] && s[1] == s[2] };
        !cover(&sheet, smooth(0.0, 0.25, pull), true).iter().any(|t| t.tris().map(seen).any(on))
    }
}
