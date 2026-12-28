//! A leaf of lettuce with a frilly edge.
use super::clay::{chance, leaf, rim};
use super::{Made, Piece};
use crate::mesh::Texture;
use crate::props::line::Line;
use crate::raster::{encode, hex};
use crate::rig::Paint;
use crate::util::smooth;
use glam::{Vec2, Vec3};
use std::cell::OnceCell;
use std::rc::Rc;

pub const BITES: usize = 16;
const WIDE: usize = 16;
const HIGH: usize = 11;
const FOOT: f32 = -0.205;
const TIP: f32 = 0.190;
/// Frills around the whole edge; five cells of the grid are one of them.
const FRILLS: f32 = 11.0;

/// How much of it is left after so many bites, 1 to 0 of its height.
fn left(taken: usize) -> f32 {
    1.0 - taken as f32 / BITES as f32 * 0.88
}
/// The same for one of its strips: they are not all as long.
fn cut(taken: usize, u: f32) -> f32 {
    let strip = (u * WIDE as f32).round() as usize;
    if taken == 0 { 1.0 } else { left(taken) + (chance(strip, 7) - 0.5) * 0.13 * smooth(0.1, 0.35, left(taken)) }
}
/// Where the next bite is, after so many.
pub fn lip(taken: usize) -> Vec3 {
    place(0.5, left(taken))
}

/// The whole leaf: `u` across it, `v` from its foot to its tip.
fn place(u: f32, v: f32) -> Vec3 {
    // The square is blown up to a disc, then pinched at its foot: no corners anywhere.
    let (s, t) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
    let d = Vec2::new(s * (1.0 - t * t * 0.5).sqrt(), t * (1.0 - s * s * 0.5).sqrt());
    let high = d.y * 0.5 + 0.5;
    let wave = d.x.atan2(d.y) * FRILLS + 0.8;
    // The edge is longer than the leaf and has to go somewhere.
    let rim = d.length().powi(6) * smooth(0.16, 0.45, high);
    let out = d.normalize_or_zero() * (0.0125 * rim * wave.sin());
    let wide = 0.046 + 0.140 * smooth(0.10, 0.56, high);
    let hollow = 0.055 * d.x * d.x * smooth(0.1, 0.6, high) - 0.050 * smooth(0.62, 1.0, high).powi(2);
    let frill = 0.017 * d.length().powi(4) * smooth(0.16, 0.45, high) * (wave + 1.5).sin();
    Vec3::new(d.x * wide + out.x, FOOT + (TIP - FOOT) * high + out.y, hollow + frill - 0.012 * (1.0 - s.abs()) * smooth(0.0, 0.3, v))
}

pub fn make(taken: usize) -> Made {
    let at = |u: f32, v: f32| place(u, v * cut(taken, u));
    let mut mesh = leaf(WIDE, HIGH, 0.012, &at, &|_, _, front| if front { Vec3::ONE } else { Vec3::new(1.02, 1.0, 1.10) });
    let on = |k: usize| {
        let (i, j) = (k % (WIDE + 1), k / (WIDE + 1) % (HIGH + 1));
        let u = i as f32 / WIDE as f32;
        Vec2::new(u, 1.0 - j as f32 / HIGH as f32 * cut(taken, u))
    };
    mesh.uv = (0..mesh.pos.len()).map(on).collect();
    thread_local!(static PICTURE: OnceCell<Rc<Texture>> = const { OnceCell::new() });
    let skin = PICTURE.with(|p| p.get_or_init(|| Rc::new(picture())).clone());
    (vec![Piece { mesh, paint: Paint { skin: Some(skin), ..Paint::SOFT } }], Line::default().along(rim(WIDE, HIGH, &at), hex(0x9ED35F)))
}

/// The leaf spread out flat: a thick white rib, veins that branch off it, darker towards the edge.
fn picture() -> Texture {
    const N: usize = 128;
    let mut rgb = Vec::with_capacity(N * N * 3);
    for i in 0..N * N {
        let (u, v) = (((i % N) as f32 + 0.5) / N as f32, 1.0 - ((i / N) as f32 + 0.5) / N as f32);
        let s = (u * 2.0 - 1.0).abs();
        let edge = smooth(0.35, 1.0, s).max(smooth(0.60, 1.0, v)) * smooth(0.10, 0.45, v);
        let mut c = hex(0xBEE66D).lerp(hex(0x76C353), edge);
        // Five veins on each side, bent upwards; between them the leaf bulges and is lighter.
        let q = (v - 0.62 * s.powf(0.8) * (0.35 + 0.4 * v)) * 7.2 + if u > 0.5 { 0.0 } else { 0.4 };
        let near = (q - q.round()).abs();
        let thin = 0.10 * (1.0 - 0.65 * s);
        c = c.lerp(hex(0x61AE47), smooth(0.34, 0.16, near) * 0.30 * smooth(0.1, 0.3, v));
        c = c.lerp(hex(0xE4F7AC), smooth(thin + 0.05, thin * 0.4, near) * 0.80 * smooth(1.0, 0.55, s) * smooth(0.12, 0.3, v) * smooth(1.0, 0.8, v));
        c = c.lerp(hex(0xD3F08A), smooth(0.93, 1.0, s.max(v)) * 0.55 * smooth(0.2, 0.5, v));
        // The rib is thick at the foot, where the whole leaf is white.
        let rib = (0.17 - 0.13 * smooth(0.05, 0.95, v)).max(0.85 * smooth(0.26, 0.05, v));
        c = c.lerp(hex(0xEAF3C6), smooth(rib + 0.07, rib * 0.6, s) * smooth(1.0, 0.86, v));
        rgb.extend([c.x, c.y, c.z].map(|v| (encode(v) * 255.0 + 0.5) as u8));
    }
    Texture::new(N, N, &rgb, 0.36)
}
