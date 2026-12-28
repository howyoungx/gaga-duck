//! A slice of water melon.
use super::clay::slab;
use super::{Made, Piece};
use crate::mesh::Texture;
use crate::props::line::Line;
use crate::raster::{encode, hex};
use crate::rig::Paint;
use crate::util::smooth;
use glam::{Vec2, Vec3};
use std::cell::OnceCell;
use std::rc::Rc;

pub const BITES: usize = 10;
/// Its point is up; from there to the outside of the rind, and half the angle there.
const POINT: Vec2 = Vec2::new(0.0, 0.185);
const REACH: f32 = 0.36;
const HALF: f32 = 0.62;
const THICK: f32 = 0.055;
const TIP: f32 = 0.034;
/// As red as it can be without being brighter than the beak that eats it.
const FLESH: u32 = 0xED6165;
/// So wide is what its picture shows.
const SPAN: f32 = 0.46;
/// Bites, one row after another: how far from the point, the angle, how big.
const TEETH: [[f32; 3]; BITES] = [
    [0.060, 0.0, 0.058],
    [0.135, -0.32, 0.062],
    [0.135, 0.32, 0.062],
    [0.207, -0.46, 0.064],
    [0.207, 0.0, 0.064],
    [0.207, 0.46, 0.064],
    [0.262, -0.53, 0.047],
    [0.262, -0.18, 0.047],
    [0.262, 0.18, 0.047],
    [0.262, 0.53, 0.047],
];
/// Pips: how far from the point, and the angle.
const PIPS: [[f32; 2]; 6] = [[0.128, 0.02], [0.192, -0.27], [0.196, 0.29], [0.256, -0.45], [0.250, 0.0], [0.254, 0.46]];

fn spot(r: f32, a: f32) -> Vec2 {
    POINT + Vec2::new(a.sin(), -a.cos()) * r
}
/// Where it begins, seen from the point at an angle, after so many bites.
fn edge(taken: usize, a: f32) -> f32 {
    // A round tip that both sides run into.
    let far = TIP / HALF.sin();
    let whole = far * a.cos() - (TIP * TIP - (far * a.sin()).powi(2)).max(0.0).sqrt();
    TEETH[..taken].iter().fold(whole, |far, [r, b, size]| {
        let d = a - b;
        let q = size * size - (r * d.sin()).powi(2);
        if q > 0.0 && d.cos() > 0.0 { far.max(r * d.cos() + q.sqrt()) } else { far }
    })
}
/// Where the next bite is, after so many.
pub fn lip(taken: usize) -> Vec3 {
    let [r, a, _] = TEETH[taken.min(BITES - 1)];
    spot(if taken < BITES { edge(taken, a) } else { r + 0.05 }, a).extend(0.0)
}

pub fn make(taken: usize) -> Made {
    let at = |u: f32, v: f32| {
        let a = (u * 2.0 - 1.0) * HALF;
        spot(REACH + (edge(taken, a) - REACH) * v.powf(1.7), a)
    };
    let mesh = slab(20, 5, &at, THICK, 0.022, SPAN);
    thread_local!(static PICTURE: OnceCell<Rc<Texture>> = const { OnceCell::new() });
    let skin = PICTURE.with(|p| p.get_or_init(|| Rc::new(picture())).clone());
    // What the line lies beside: flesh, or rind.
    let mut rim = mesh.clone();
    for (c, p) in rim.col.iter_mut().zip(&mesh.pos) {
        *c = if p.truncate().distance(POINT) < 0.31 { hex(FLESH) } else { hex(0x2E9A48) };
    }
    (vec![Piece { mesh, paint: Paint { skin: Some(skin), ..Paint::GLOSSY } }], Line::around(&[&rim]))
}

fn picture() -> Texture {
    const N: usize = 192;
    let mut rgb = Vec::with_capacity(N * N * 3);
    for i in 0..N * N {
        let p = Vec2::new(((i % N) as f32 + 0.5) / N as f32 - 0.5, 0.5 - ((i / N) as f32 + 0.5) / N as f32) * SPAN;
        let d = p - POINT;
        let (r, a) = (d.length(), d.x.atan2(-d.y));
        let px = SPAN / N as f32;
        let over = |c: Vec3, rgb: u32, k: f32| c.lerp(hex(rgb), k);
        let mut c = hex(FLESH).lerp(hex(0xEF7E81), smooth(0.20, 0.30, r));
        c = over(c, 0xFFD9CC, smooth(0.292, 0.302, r));
        c = over(c, 0xEAF6C4, smooth(0.302, 0.312, r));
        c = over(c, 0x8FD35C, smooth(0.316, 0.322, r));
        // Dark stripes run over the rind.
        let wave = (a * 26.0 + (r * 150.0).sin() * 0.5).sin();
        let dark = smooth(-0.1, 0.5, wave) * 0.85 + 0.15;
        c = over(c, 0x2E9A48, smooth(0.326, 0.336, r) * dark);
        for [pr, pa] in PIPS {
            // A drop with its tip towards the point.
            let q = p - spot(pr, pa);
            let (sin, cos) = pa.sin_cos();
            let (x, y) = (q.x * cos + q.y * sin, -q.x * sin + q.y * cos);
            let wide = 0.0125 * (1.0 - 0.55 * smooth(-0.004, 0.021, y));
            let k = ((x / wide).powi(2) + (y / 0.019).powi(2)).sqrt();
            let ink = smooth(1.0 + px / 0.0125, 1.0 - px / 0.0125, k);
            c = over(c, 0x2A1512, ink);
            let glint = Vec2::new(x + 0.004, y - 0.002).length();
            c = over(c, 0xB98F86, smooth(0.0055, 0.002, glint) * ink);
        }
        rgb.extend([c.x, c.y, c.z].map(|v| (encode(v) * 255.0 + 0.5) as u8));
    }
    Texture::new(N, N, &rgb, SPAN)
}
