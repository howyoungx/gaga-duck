//! Its empty nest: a ring of plump straws, a dent where it sat, one of its feathers left behind.
use super::clay::{curve, feather, roll, shade, turned, Shine};
use crate::look::wing_colour;
use crate::mesh::{Mesh, Texture};
use crate::props::line::Line;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::{bump, lerp, smooth, Rng};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::TAU;
use std::rc::Rc;

/// The middle of the straw ring: half its width and depth; how high it lies.
const RING: Vec3 = Vec3::new(0.54, 0.175, 0.45);
/// How thick the ring is without the loose straw.
const CORE: f32 = 0.148;
/// The picture of the weave goes around the ring so many times, and once around the straw.
const TIMES: u32 = 3;
/// What it covers of the ring (duck units), and its size.
const CLOTH: Vec2 = Vec2::new(1.10, 0.90);
const PIXELS: [usize; 2] = [256, 192];
/// The straws of the weave, and the colour of all of them seen from afar.
const TONES: [u32; 6] = [0xF7DB9C, 0xEBBF6C, 0xDDA850, 0xF1CD82, 0xD19A44, 0xFBE6B2];
const STRAW: u32 = 0xDFB067;

/// A spot on the ring: `a` around it (0 is right, a quarter turn is in front), `b` around the straw (0 is outside,
/// a quarter turn is on top), `far` from the ring's middle line.
fn on_ring(a: f32, b: f32, far: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    // Lower in front, so that we can look in; and nothing straw is ever quite even.
    let rise = -0.070 * s + 0.014 * (a * 3.0 + 0.8).sin();
    let fat = far * (1.0 - 0.12 * s + 0.05 * (a * 2.0 + 2.1).sin() + 0.010 * (a * 7.0 + b * 2.0).sin());
    let out = Vec2::new(c * RING.z, s * RING.x).normalize();
    let r = fat * b.cos();
    Vec3::new(RING.x * c + out.x * r, (RING.y + rise + fat * 0.98 * b.sin()).max(0.0), RING.z * s + out.y * r)
}
/// Where its skin looks there.
fn out_of(a: f32, b: f32) -> Vec3 {
    (on_ring(a, b, CORE) - on_ring(a, b, CORE * 0.5)).normalize_or(Vec3::Y)
}

/// How far a place is from the nest as a whole (and the ground it lies on): for the shade in the hollow.
fn whole(p: Vec3) -> f32 {
    let q = Vec2::new(Vec2::new(p.x, p.z * RING.x / RING.z).length() - RING.x, p.y - RING.y + 0.070 * p.z / RING.z);
    let bed = Vec2::new(p.x, p.z) / BED;
    (q.length() - CORE).min(p.y - if bed.length() < 1.0 { dent(bed) } else { -0.03 })
}

pub struct Nest {
    ring: Mesh,
    bed: Mesh,
    weave: Rc<Texture>,
    loose: Mesh,
    feather: [Mesh; 2],
    lines: [Line; 2],
}

impl Nest {
    pub fn make() -> Self {
        let mut r = Rng::new(23);
        let weave = Rc::new(weave(&mut r));
        // Some stick out: nobody combed it. But none where it would go through a wing when it sits there.
        let mut loose = Mesh::default();
        for (a, b, long, slope, lift) in [(-0.80, 0.9, 0.60, 0.5, 0.10), (0.70, 0.7, 0.62, -0.5, 0.05), (1.75, 0.9, 0.70, -0.4, 0.04), (2.75, 0.6, 0.60, 0.6, 0.07), (3.75, 1.2, 0.56, 0.4, 0.095), (4.60, 1.5, 0.50, 0.4, 0.06), (5.30, 1.2, 0.60, 0.3, 0.085)] {
            let mut m = straw(a, b, long, slope, lift, hex(0xF3D28A));
            shade(&mut m, &whole, 0.13);
            loose.append(&m);
        }
        let ring = ring(18 * TIMES, 13);
        // What the line lies beside: the ring has its colours from the picture.
        let mut rim = ring.clone();
        rim.col.iter_mut().for_each(|c| *c *= hex(STRAW));
        let line = Line::around(&[&rim, &loose]);
        loose.append(&hay(&mut r));
        let (feather, quill) = own();
        Nest { ring, bed: bed(), weave, loose, feather, lines: [line, quill] }
    }

    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam, by: &Shine) {
        for m in [&self.ring, &self.bed] {
            by.add(rig, m, place, Paint::picture(self.weave.clone(), false), cam);
        }
        for m in [&self.loose, &self.feather[0], &self.feather[1]] {
            by.add(rig, m, place, Paint::SOFT, cam);
        }
        for l in &self.lines {
            by.line(rig, l, place, cam);
        }
    }
}

/// A piece of the weave: straw over straw, nearly all along the ring, plump and round at both ends as if each had been
/// rolled between two fingers. Its left end goes on at its right, its lower end at its upper.
fn weave(r: &mut Rng) -> Texture {
    // Straw is darker where it is in the shade, but it is warmer there, too.
    let dim = |c: Vec3, k: f32| c * Vec3::ONE.lerp(Vec3::new(0.62, 0.44, 0.25), k);
    let [w, h] = PIXELS;
    let one = CLOTH / Vec2::new(w as f32, h as f32);
    let mut px = vec![hex(0x9C6828); w * h];
    for i in 0..200 {
        // A few bind the others together.
        let across = i % 14 == 13;
        // Spread evenly, and yet without any order.
        let mid = Vec2::new((i as f32 * 0.7549).fract(), (i as f32 * 0.5698).fract()) * CLOTH + Vec2::new(0.0, r.range(-0.015, 0.015));
        let (long, half) = (r.range(0.18, 0.36) * if across { 0.42 } else { 1.0 }, r.range(0.0120, 0.0180));
        let slope = if across { r.range(0.55, 0.80) } else { r.range(-0.11, 0.15) };
        let bend = r.range(-0.22, 0.22);
        let tone = hex(TONES[(i * 5 + i / 7) % TONES.len()]) * r.range(0.94, 1.0);
        let reach = Vec2::new(long, long * slope.abs() + bend.abs() * long * long + 0.08);
        let (from, to) = (((mid - reach) / one).floor(), ((mid + reach) / one).ceil());
        for y in from.y as i32..=to.y as i32 {
            for x in from.x as i32..=to.x as i32 {
                let q = (Vec2::new(x as f32, y as f32) + 0.5) * one - mid;
                // Beside its middle line, and beyond the end of that.
                let off = q.y - slope * q.x - bend * (q.x * q.x - 0.3 * long * long);
                let far = (q.x.abs() - long + half).max(0.0);
                let p = &mut px[y.rem_euclid(h as i32) as usize * w + x.rem_euclid(w as i32) as usize];
                // Its soft shadow on those below, then the straw itself: round, with the light from above.
                *p = dim(*p, 0.55 * smooth(half + 0.015, half - 0.003, far.hypot(off + 0.005)));
                let from_mid = far.hypot(off);
                let k = (from_mid / half).min(1.0);
                *p = p.lerp(dim(tone * 1.03, 0.46 * k * k * k - 0.14 * off / half), (0.5 + (half - from_mid) / one.y).clamp(0.0, 1.0));
            }
        }
    }
    let rgb: Vec<u8> = px.iter().flat_map(|c| c.to_array().map(|v| (crate::raster::encode(v.min(1.0)) * 255.0 + 0.5) as u8)).collect();
    Texture::new(w, h, &rgb, CLOTH.x)
}

/// `n` steps around, `sides` around the straw.
fn ring(n: u32, sides: u32) -> Mesh {
    let mut m = Mesh::default();
    let each = n / TIMES;
    for i in 0..n {
        // Where the picture begins anew, the last corners cannot be shared.
        if i % each == 0 {
            for k in 0..=sides {
                corner(&mut m, i as f32 / n as f32, 0.0, k as f32 / sides as f32);
            }
        }
        for k in 0..=sides {
            corner(&mut m, (i + 1) as f32 / n as f32, (i % each + 1) as f32 / each as f32, k as f32 / sides as f32);
        }
        let o = m.pos.len() as u32 - 2 * (sides + 1);
        for k in 0..sides {
            let (a, b) = (o + k, o + k + sides + 1);
            m.idx.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
    }
    shade(&mut m, &whole, 0.22);
    for c in &mut m.col {
        *c *= Vec3::new(1.0, 0.76, 0.48).lerp(Vec3::ONE, c.x);
    }
    m
}
/// Its seam is behind, the one of the straw below.
fn corner(m: &mut Mesh, around: f32, u: f32, v: f32) {
    let (a, b) = ((around - 0.25) * TAU, (v - 0.25) * TAU);
    m.pos.push(on_ring(a, b, CORE));
    m.nrm.push(out_of(a, b));
    m.col.push(Vec3::ONE);
    m.uv.push(Vec2::new(u, v));
}

/// How high the hay lies in the middle, pressed down where it sat; `q` from its middle to its rim.
fn dent(q: Vec2) -> f32 {
    0.045 + 0.10 * q.length_squared()
}
const BED: Vec2 = Vec2::new(0.45, 0.37);
fn bed() -> Mesh {
    let mut m = turned(&[(1.0, 0.0), (0.72, 0.0), (0.4, 0.0), (0.0, 0.0)], 28, &|p| Vec3::new(0.80, 0.68, 0.51) * lerp(1.0, 0.52, smooth(0.40, 1.0, p.length())));
    for p in &mut m.pos {
        let q = Vec2::new(p.x, p.z);
        m.uv.push(Vec2::new(0.5 + 0.40 * q.x, 0.5 + 0.40 * q.y));
        *p = Vec3::new(p.x * BED.x, dent(q), p.z * BED.y);
    }
    m.nrm.fill(Vec3::Y);
    m
}
/// A few loose straws in there, criss-cross, the later ones on top. Nobody sees them from below.
fn hay(r: &mut Rng) -> Mesh {
    let mut m = Mesh::default();
    for i in 0..13 {
        let (s, c) = (i as f32 * 1.1 + r.range(-0.3, 0.3)).sin_cos();
        let far = ((i as f32 + 0.5) / 13.0).sqrt() * 0.72;
        let (z, x) = (i as f32 * 2.4).sin_cos();
        let at = Vec2::new(x, z) * far;
        let mid = Vec3::new(at.x * BED.x, dent(at) + 0.012 + 0.0025 * i as f32, at.y * BED.y);
        let way = Vec3::new(c, r.range(-0.06, 0.06), s) * r.range(0.075, 0.115);
        let tone = hex(TONES[i * 5 % TONES.len()]) * lerp(0.92, 0.72, far);
        m.append(&roll(&[mid - way, mid + way], &|_| 0.0110, 6, &|_| tone));
    }
    m.idx = m.idx.chunks_exact(3).filter(|t| t.iter().any(|i| m.nrm[*i as usize].y > -0.1)).flatten().copied().collect();
    m
}

/// One of its own, still curled, coloured like its wings; it stands in the straw at the edge of the hollow.
fn own() -> ([Mesh; 2], Line) {
    let on = Affine3A::from_rotation_translation(Quat::from_rotation_y(-0.15), Vec3::new(0.13, 0.11, -0.13));
    let way = |t: f32| on.transform_point3(Vec3::new(0.10 * t + 0.13 * t * t, 0.40 * t - 0.13 * t * t, 0.06 * bump(t)));
    feather(&way, on.transform_vector3(Vec3::new(0.1, 0.15, 1.0)), &|t| 0.092 * bump((0.10 + 0.84 * t).powf(0.80)).powf(0.7), &|t| wing_colour(Vec3::Y * lerp(0.76, 0.35, t), Vec3::Z) * 1.10)
}

/// A loose straw on the ring. It lies `long` around it, `slope` across the others; its thinner end sticks out by `lift`.
fn straw(a: f32, b: f32, long: f32, slope: f32, lift: f32, tone: Vec3) -> Mesh {
    let line = curve(8, &|t| on_ring(a + long * (t - 0.5), b + slope * (t - 0.5), CORE + 0.004 + lift * t.powi(3) - 0.030 * smooth(0.30, 0.0, t)));
    roll(&line, &|t| lerp(0.0125, 0.0080, t), 6, &|_| tone)
}

#[cfg(test)]
mod tests {
    use crate::acts::by_name;
    use crate::pet::{Area, Pet};
    use crate::util::Now;
    use glam::Vec2;

    #[test]
    fn no_straw_goes_through_its_wings() {
        let now = Now { unix: 1_800_234_000.0, hour: 9, minute: 0, month: 1, day: 18, weekday: 1 };
        for scale in [1.0, 2.0] {
            let mut p = Pet::new(7, now);
            (p.areas, p.spot) = (vec![Area { x: 0.0, y: 0.0, w: 1920.0 * scale, h: 1040.0 * scale, scale }], Vec2::new(960.0, 700.0) * scale);
            (p.home, p.settings.talk) = (p.spot, false);
            p.mood.level = 50.0;
            p.play(by_name("back", "").unwrap(), 0.0);
            // It has hopped into its nest, shuffles until it sits well, and looks up.
            for n in 0..1050 {
                p.tick(1.0 / 60.0, now);
                if n < 954 || n % 6 > 0 {
                    continue;
                }
                let body = p.frame().body.clone();
                let (cam, corner) = (p.desk_cam(), p.corner());
                let [top, low] = [0.80, 0.10].map(|y| (cam.y - corner.y - y * cam.unit) as usize);
                // Its wings are cream. What is darker there, and has only cream around it, goes through them. (Between the straws
                // of the nest it is dark, too; but straw is yellow.)
                let dark = |i: usize| body.px[i][3] > 200 && body.px[i][2] < 135;
                let straw = |i: usize| { let [r, g, b, _] = body.px[i].map(i32::from); g - b > r - g + 15 };
                let mut left: Vec<bool> = (0..body.px.len()).map(|i| (top..low).contains(&(i / body.w)) && dark(i)).collect();
                for i in 0..left.len() {
                    if !std::mem::take(&mut left[i]) {
                        continue;
                    }
                    let (mut todo, mut all, mut around, mut other) = (vec![i], 0, 0, 0);
                    while let Some(i) = todo.pop() {
                        all += 1;
                        for k in [i - 1, i + 1, i - body.w, i + body.w, i - body.w - 1, i - body.w + 1, i + body.w - 1, i + body.w + 1] {
                            if std::mem::take(&mut left[k]) {
                                todo.push(k);
                            } else if !dark(k) || !(top..low).contains(&(k / body.w)) {
                                around += 1;
                                other += (body.px[k][3] < 255 || dark(k) || straw(k)) as i32;
                            }
                        }
                    }
                    let x = ((i % body.w) as f32 + corner.x - cam.x) / cam.unit;
                    assert!(all < 3 || other * 5 > around, "{scale}, after {:.1} s: a dark spot of {all} pixels at {x:.2}, {:.2} up", n as f32 / 60.0, (cam.y - corner.y - (i / body.w) as f32) / cam.unit);
                }
            }
        }
    }
}
