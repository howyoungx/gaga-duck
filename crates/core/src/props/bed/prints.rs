//! Printed cloth and grained wood, painted by hand, that is: by formula. Colours are screen values here.
use super::slow::pause;
use crate::canvas::{capsule, star};
use crate::mesh::Texture;
use crate::util::smooth;
use glam::{Vec2, Vec3};

pub fn rgb(c: u32) -> Vec3 {
    Vec3::new((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32) / 255.0
}

/// Smooth chance, 0 to 1, one hill or dale per unit.
pub fn noise(x: f32, y: f32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (x - i, y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let at = |a: i32, b: i32| {
        let h = (i as i32 + a).wrapping_mul(374_761_393).wrapping_add((j as i32 + b).wrapping_mul(668_265_263)) as u32;
        let h = (h ^ h >> 13).wrapping_mul(1_274_126_177);
        (h >> 8 & 0xFFFF) as f32 / 65535.0
    };
    (at(0, 0) * (1.0 - u) + at(1, 0) * u) * (1.0 - v) + (at(0, 1) * (1.0 - u) + at(1, 1) * u) * v
}

/// `at` gives the colour at a place, in duck units from the top left, and how much it glows there; `size`: how much of
/// the world the picture covers.
async fn glowing(w: usize, h: usize, size: Vec2, at: impl Fn(Vec2) -> (Vec3, f32)) -> Texture {
    // So many pixels are painted in one go.
    const SOME: usize = 16_000;
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        if y * w / SOME != (y + 1) * w / SOME { pause().await }
        for x in 0..w {
            let (c, glow) = at(Vec2::new((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32) * size);
            px.push([byte(c.x), byte(c.y), byte(c.z), byte(glow)]);
        }
    }
    pause().await;
    // A little sharper than the screen can show: prints and stitches should look crisp.
    Texture::with(w, h, px, size.x * 1.25)
}
async fn paint(w: usize, h: usize, size: Vec2, at: impl Fn(Vec2) -> Vec3) -> Texture {
    glowing(w, h, size, |p| (at(p), 0.0)).await
}

pub fn plain() -> Texture {
    Texture::new(2, 2, &[255; 12], 1.0)
}

/// Threads over and under, too fine to be more than a shimmer.
fn weave(p: Vec2) -> f32 {
    0.98 + 0.04 * noise(p.x * 170.0, p.y * 170.0)
}

/// A patch of the quilt is so wide and long.
pub const PATCH: Vec2 = Vec2::new(2.5 / ACROSS as f32, 1.5 / ALONG as f32);
/// Patches across and along.
pub const ACROSS: usize = 7;
pub const ALONG: usize = 4;
/// Kinds of cloth: they lie side by side in one picture.
pub const KINDS: usize = 8;

/// The quilt: which cloth lies where, from the foot of the bed upwards. Placed by eye, not by rule: no two of a kind
/// touch, and the best ones lie where nobody covers them.
pub const PATCHES: [[u8; ACROSS]; ALONG] = [
    [2, 0, 3, 4, 5, 2, 1],
    [1, 4, 0, 2, 7, 3, 4],
    [0, 2, 5, 3, 4, 1, 0],
    [3, 1, 0, 4, 2, 5, 3],
];

/// Turned about the middle of `q`.
fn turned(q: Vec2, a: f32) -> Vec2 {
    Vec2::from_angle(-a).rotate(q)
}

/// The print of a web-footed neighbour.
fn paw(p: Vec2, s: f32) -> f32 {
    let q = p / s;
    let heel = Vec2::new(0.0, 0.70);
    let toe = |a: f32| capsule(q, heel, heel + Vec2::new(a.sin(), -a.cos()) * if a == 0.0 { 1.35 } else { 1.22 }, 0.17);
    // The web: hollow between the toes.
    let r = q - heel;
    let web = (r.length() - 0.92).max(r.x.abs() * 0.80 + r.y * 0.60);
    toe(0.0).min(toe(0.62)).min(toe(-0.62)).min(web) * s
}

/// Rows of dots, every other one shifted; none of them reaches a seam. `n`: rows and dots to each side of the middle.
fn dots(q: Vec2, step: f32, n: Vec2) -> f32 {
    let row = (q.y / step).round().clamp(-n.y, n.y);
    let odd = (row as i32).rem_euclid(2) as f32 * 0.5;
    let col = ((q.x / step - odd).round() + odd).clamp(-n.x + odd, n.x - odd);
    q.distance(Vec2::new(col, row) * step)
}

/// Threads of two colours, crossing: how much of the second one there is, 0, one half or 1.
fn gingham(p: Vec2, check: f32) -> f32 {
    let s = |v: f32| { let v = (v / (2.0 * check) + 100.0).fract(); smooth(0.24, 0.26, v) * smooth(0.76, 0.74, v) };
    0.5 * (s(p.x) + s(p.y))
}

/// The patch it sewed on by itself: how far a spot is outside of the cloth, and of its stitches. No two of those are
/// alike, and the end of the thread still hangs out.
fn own(q: Vec2) -> (f32, f32) {
    let p = turned(q - Vec2::new(0.004, -0.004), 0.17);
    let half = Vec2::new(0.092, 0.084);
    // Cut out by wing: its edges are not quite straight.
    let bow = Vec2::new(0.006 * (p.y * 31.0).cos(), 0.005 * (p.x * 27.0 + 0.6).sin());
    let d = p.abs() - half + bow;
    let cloth = d.max(Vec2::ZERO).length() + d.max_element().min(0.0) - 0.008;
    let mut thread = f32::MAX;
    // Along each side: where, how long, how askew.
    const STITCHES: [(f32, f32, f32); 4] = [(-0.066, 0.020, 0.30), (-0.022, 0.026, -0.25), (0.024, 0.019, 0.10), (0.064, 0.025, -0.45)];
    for side in 0..4 {
        let (s, c) = (side as f32 * std::f32::consts::FRAC_PI_2).sin_cos();
        let far = if side % 2 == 0 { half.y } else { half.x };
        for (k, &(at, long, skew)) in STITCHES.iter().enumerate() {
            // Not the same on every side.
            let w = 0.35 * ((side * 5 + k * 3) as f32 * 1.9).sin();
            let mid = Vec2::new(at + 0.006 * w, far);
            let d = Vec2::new(skew + w, 1.0).normalize() * long;
            let turn = |v: Vec2| Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c);
            thread = thread.min(capsule(p, turn(mid - d), turn(mid + d), 0.0058));
        }
    }
    let end = [Vec2::new(0.088, 0.104), Vec2::new(0.112, 0.118), Vec2::new(0.106, 0.142), Vec2::new(0.128, 0.150)];
    for k in end.windows(2) { thread = thread.min(capsule(p, k[0], k[1], 0.0040)) }
    (cloth, thread)
}

/// All cloths of the quilt, one patch of each, with its seams and stitches. The fourth number: printed stars drink light
/// all day, and give it back in the dark.
pub async fn patches() -> Texture {
    let n = 120;
    let size = Vec2::new(KINDS as f32 * PATCH.x, PATCH.y);
    let px = PATCH.x / n as f32;
    let cover = move |d: f32| (0.5 - d / px).clamp(0.0, 1.0);
    let (sky, deep, cream, honey, white) = (rgb(0xAAD0F2), rgb(0x86B3E2), rgb(0xFFF6E4), rgb(0xFFC04E), Vec3::ONE);
    let h = (n as f32 * PATCH.y / PATCH.x).round() as usize;
    glowing(n * KINDS, h, size, move |p| {
        let kind = (p.x / PATCH.x) as usize;
        // From the middle of the patch.
        let q = Vec2::new(p.x - (kind as f32 + 0.5) * PATCH.x, p.y - 0.5 * PATCH.y);
        let mut glow = 0.0f32;
        let dotted = |c: Vec3| c.lerp(white, cover(dots(q, 0.060, Vec2::new(2.0, 2.0)) - 0.0135) * 0.92);
        let mut col = match kind {
            0 => dotted(sky),
            1 => {
                // Scattered stars: where, how big, how turned, which colour.
                const STARS: [(f32, f32, f32, f32, usize); 8] = [
                    (-0.092, -0.104, 0.040, 0.20, 0), (0.026, -0.118, 0.026, -0.30, 1), (0.108, -0.066, 0.037, 0.50, 0), (-0.014, -0.022, 0.034, -0.12, 1),
                    (-0.118, 0.020, 0.026, 0.60, 2), (0.092, 0.046, 0.028, 0.15, 2), (-0.058, 0.104, 0.038, -0.40, 0), (0.052, 0.122, 0.030, 0.35, 1),
                ];
                let mut c = cream;
                for (x, y, s, a, k) in STARS {
                    let on = cover(star(turned(q - Vec2::new(x, y), a), s) - 0.002);
                    c = c.lerp([honey, deep, rgb(0xF79C8E)][k], on);
                    glow = glow.max(on);
                }
                c
            }
            2 => {
                // Small daisies on young green, and buds between them.
                const DAISIES: [(f32, f32, f32); 6] = [(-0.088, -0.100, 0.1), (0.040, -0.086, 0.5), (0.108, 0.008, 0.9), (-0.030, 0.014, 0.3), (-0.106, 0.086, 0.7), (0.046, 0.108, 0.2)];
                let mut c = rgb(0xB6DFBD);
                for (x, y) in [(-0.030, -0.128), (0.112, -0.086), (-0.112, -0.012), (0.034, 0.050), (-0.032, 0.090), (0.116, 0.096)] { c = c.lerp(white, cover(q.distance(Vec2::new(x, y)) - 0.0065) * 0.85) }
                for (x, y, a) in DAISIES {
                    let d = q - Vec2::new(x, y);
                    let k = ((d.y.atan2(d.x) - a) / std::f32::consts::TAU * 5.0).round() / 5.0 * std::f32::consts::TAU + a;
                    c = c.lerp(white, cover(d.distance(Vec2::from_angle(k) * 0.0185) - 0.0135)).lerp(rgb(0xFFB93A), cover(d.length() - 0.0105));
                }
                c
            }
            3 => white.lerp(rgb(0xF6A79C), 0.10 + 0.90 * gingham(q, PATCH.x / 8.0)),
            4 => {
                let a = ((q.x / 0.0595 + 100.5).fract() - 0.5).abs() * 0.0595;
                rgb(0xFFDA88).lerp(rgb(0xFFF9EA), cover(a - 0.0125) * 0.95)
            }
            5 => [(-0.074, -0.078, -0.35f32), (0.082, -0.010, 0.30), (-0.046, 0.088, 0.12)].iter().fold(cream, |c, (x, y, a)| c.lerp(rgb(0xF59A3C), cover(paw(turned(q - Vec2::new(*x, *y), *a), 0.047)) * 0.95)),
            6 => rgb(0xFFC594),
            _ => {
                let (cloth, thread) = own(q);
                // It lies on top, and throws a little shade.
                let below = own(q - Vec2::new(0.006, 0.008)).0;
                let c = dotted(sky) * (1.0 - 0.26 * smooth(0.016, -0.004, below));
                c.lerp(rgb(0xF58A7C).lerp(white, cover(dots(turned(q, 0.17), 0.042, Vec2::splat(3.0)) - 0.0075) * 0.75), cover(cloth)).lerp(rgb(0x9A5A34), cover(thread) * 0.95)
            }
        };
        col *= weave(p);
        // Seams lie deep; along each runs a row of stitches, and each stitch draws the cloth together.
        let far = PATCH * 0.5 - q.abs();
        let (edge, along, step) = if far.x < far.y { (far.x, q.y, PATCH.y / 7.0) } else { (far.y, q.x, PATCH.x / 7.0) };
        let tight = 0.5 + 0.5 * (along / step * std::f32::consts::TAU).cos();
        let long = 0.6 + 0.8 * noise(along * 23.0 + kind as f32 * 7.0, 3.0);
        col *= 1.0 - 0.16 * (1.0 - tight).powi(2) * smooth(0.080 * long, 0.022, edge) * smooth(0.0, 0.02, edge);
        col *= 1.0 - 0.34 * (-(edge / 0.012).powi(2)).exp();
        let dash = ((along / step + 100.0).fract() - 0.5).abs() * step - 0.0150;
        let run = (edge - 0.031).abs() - 0.0062;
        let stitch = cover(dash.max(run)) * smooth(0.026, 0.031, far.max_element().min(far.min_element() + 0.02));
        let thread = if matches!(kind, 0 | 2 | 6 | 7) { Vec3::new(1.0, 0.995, 0.97) } else { rgb(0xE39A62) };
        (col.lerp(thread, stitch * 0.94), glow)
    }).await
}

/// The turned-down head of the quilt, its inside: blue and white checks. `size`: across, and all the way round the fold.
/// Along its hem (v = 1) runs a band of cream with stitches.
pub async fn lining(size: Vec2) -> Texture {
    const BAND: f32 = 0.052;
    let w = 560;
    let px = size.x / w as f32;
    let check = size.x / 40.0;
    paint(w, (size.y / px).round() as usize, size, move |p| {
        let hem = size.y - p.y;
        let base = rgb(0xFFFCF5).lerp(rgb(0x7FB0E4), gingham(p, check) * 0.95);
        let band = (0.5 - (hem - BAND) / px).clamp(0.0, 1.0);
        let c = (base * (1.0 - 0.22 * smooth(0.020, 0.0, hem - BAND))).lerp(rgb(0xFFF5DF), band);
        let step = size.x / 44.0;
        let dash = ((p.x / step).fract() - 0.5).abs() * step - 0.0165;
        let run = (hem - 0.028).abs() - 0.0062;
        c.lerp(rgb(0xEE9A55), (0.5 - dash.max(run) / px).clamp(0.0, 1.0) * 0.95) * weave(p)
    }).await
}

/// Honey-coloured wood; the grain runs along u. Covers 2.8 by 1.4 duck units.
pub async fn wood() -> Texture {
    let (light, mid, dark) = (rgb(0xF6D5A6), rgb(0xECBE88), rgb(0xCB9157));
    paint(512, 256, Vec2::new(2.8, 1.4), move |p| {
        // Year rings, cut lengthwise: long lines that wander, and close up around a few hearts.
        let mut y = p.y + 0.035 * (noise(p.x * 1.6, p.y * 2.0) - 0.5) + 0.02 * (p.x * 2.1).sin();
        for (cx, cy, s) in [(0.62, 0.42, 1.0), (2.10, 1.02, 0.8), (1.55, 0.18, 0.7f32)] {
            let d = Vec2::new((p.x - cx) * 0.34, p.y - cy);
            y += 0.055 * s * (-(d.length_squared()) / (0.010 * s)).exp() * if d.y > 0.0 { 1.0 } else { -1.0 };
        }
        let g = y * 8.5 + 0.8 * noise(p.x * 0.7, y * 5.0);
        let ring = (g - g.floor()) * (1.0 - smooth(0.86, 1.0, g - g.floor()));
        let fine = noise(p.x * 5.0, p.y * 95.0);
        let c = light.lerp(mid, 0.2 + 0.5 * noise(p.x * 0.8 + 7.0, p.y * 3.0));
        c.lerp(dark, 0.40 * ring.powi(3) + 0.12 * smooth(0.45, 0.9, fine))
    }).await
}

/// Ticking: narrow stripes on cream, for the pillow (they show where it is pressed in).
pub async fn ticking() -> Texture {
    paint(288, 160, Vec2::new(1.8, 1.0), |p| {
        let a = ((p.x / 0.12).fract() - 0.5).abs() * 0.12;
        let wide = smooth(0.0190, 0.0135, a);
        let thin = smooth(0.0065, 0.0025, (a - 0.034).abs());
        rgb(0xFFFBF2).lerp(rgb(0xB4D4F0), wide * 0.72 + thin * 0.50) * weave(p)
    }).await
}

/// The mattress from above: sewn through crosswise, with a little hollow at every crossing. Covers 2 by 2.4.
pub async fn sewn() -> Texture {
    paint(200, 240, Vec2::new(2.0, 2.4), |p| {
        let (a, b) = ((p.x + p.y) / 0.34, (p.x - p.y) / 0.34);
        let near = |v: f32| (v - v.round()).abs() * 0.34;
        let line = near(a).min(near(b));
        let knot = Vec2::new(near(a), near(b)).length();
        let c = rgb(0xFBF3E4) * (1.0 - 0.09 * (-(line / 0.022).powi(2)).exp() - 0.12 * (-(knot / 0.030).powi(2)).exp());
        c.lerp(rgb(0xA9CBEA), 0.8 * smooth(0.016, 0.008, knot)) * weave(p)
    }).await
}

/// The nightcap: broad stripes around it, from the brim (v = 0) to the tip. Beside the brim it is cream.
pub async fn stripes() -> Texture {
    paint(64, 160, Vec2::new(0.8, 2.0), |p| {
        let a = (p.y / 0.235 + 0.30).fract();
        let s = if p.y < 0.10 { 1.0 } else { smooth(0.480, 0.520, a) * (1.0 - smooth(0.980, 1.0, a)) + smooth(0.020, 0.0, a) };
        rgb(0x8DB6E0).lerp(rgb(0xFFF6E6), s) * (0.96 + 0.08 * noise(p.x * 60.0, p.y * 60.0))
    }).await
}

/// A braided rug, seen from above; `half` is half its size. Covers 2 * half. `shade`: how much of the light is kept from
/// a spot (from the middle of the rug) by what stands there.
pub async fn braid(half: Vec2, shade: &dyn Fn(Vec2) -> f32) -> Texture {
    let (blush, cream, sky, sand) = (rgb(0xF7BDB0), rgb(0xFFF7E8), rgb(0xB9D8F3), rgb(0xFFEBCF));
    paint(400, (400.0 * half.y / half.x).round() as usize, half * 2.0, move |p| {
        let q = p / half - 1.0;
        const RINGS: f32 = 15.0;
        let r = (q.length() * RINGS).min(RINGS - 0.01);
        let (k, f) = (r.floor(), r.fract());
        // One plait after the other, laid round and round: in each, strands lean together like the bones of a herring.
        let n = (std::f32::consts::TAU * (k + 0.5) * 0.80).round().max(3.0);
        let a = q.y.atan2(q.x) / std::f32::consts::TAU * n;
        let s = (if f < 0.5 { a + f * 1.1 } else { a + 0.5 + (1.0 - f) * 1.1 } + 100.0).fract();
        let strand = (1.0 - (2.0 * s - 1.0).powi(4)) * (1.0 - (2.0 * f - 1.0).abs().powi(5));
        let middle = 1.0 - 0.30 * (-((f - 0.5) / 0.10).powi(2)).exp();
        let base = match k as i32 {
            13 | 14 => blush,
            12 => cream,
            10 | 11 => sky,
            9 => cream,
            _ => sand,
        };
        let fuzz = 0.97 + 0.06 * noise(p.x * 60.0, p.y * 60.0);
        let dark = shade(p - half);
        // Shade is warm: the wool itself throws light into it.
        base * ((0.76 + 0.26 * strand) * middle * fuzz) * Vec3::new(1.0 - 0.62 * dark, 1.0 - 0.74 * dark, 1.0 - 0.80 * dark)
    }).await
}
