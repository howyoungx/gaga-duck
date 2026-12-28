//! What the two chicks look like: every shape and every colour, at rest. Duck units: feet stand at y = 0, they look
//! along +z. All of it is made once, when the first chick is drawn; the two share everything but their scarves.
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::shaded;
use crate::shape::{ellipsoid, gradient, occlusion, smin, sphere};
use crate::util::{lerp, smooth};
use glam::{Affine3A, Mat3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// From the ground to the top of the head.
pub const TALL: f32 = 0.82;
/// Joints. Of pairs the one on the right of the picture (+x); the other is its mirror image.
pub const NECK: Vec3 = Vec3::new(0.0, 0.318, 0.0);
pub const SHOULDER: Vec3 = Vec3::new(0.185, 0.285, 0.0);
pub const ANKLE: Vec3 = Vec3::new(0.085, 0.030, 0.015);
/// Shoulder to wing tip.
pub const WING: f32 = 0.20;
/// Middles and radii of head and body, for keeping them out of the ground.
pub const SKULL: (Vec3, Vec3) = (Vec3::new(0.0, 0.565, 0.0), Vec3::new(0.272, 0.255, 0.254));
pub const BELLY: (Vec3, Vec3) = (Vec3::new(0.0, 0.215, 0.0), Vec3::new(0.212, 0.190, 0.195));

/// Where on the face (x, y): they are put onto the skin there.
const EYE: [f32; 2] = [0.134, 0.512];
const BLUSH: [f32; 2] = [0.196, 0.442];
const BEAK: f32 = 0.468;
/// Half the width and height of an open eye, and half the thickness of a line.
const IRIS: Vec2 = Vec2::new(0.049, 0.061);
const STROKE: f32 = 0.011;
/// Steps of the lids from open to shut.
pub const LIDS: usize = 8;

/// Bald, and widest at the cheeks, like a dumpling.
pub fn head(p: Vec3) -> f32 {
    smin(ellipsoid(p, SKULL.0, SKULL.1), ellipsoid(p, Vec3::new(0.0, 0.480, 0.030), Vec3::new(0.284, 0.175, 0.210)), 0.14)
}

pub fn body(p: Vec3) -> f32 {
    smin(ellipsoid(p, BELLY.0, BELLY.1), sphere(p, Vec3::new(0.0, 0.170, 0.045), 0.155), 0.10)
}

fn scarf(p: Vec3) -> f32 {
    Vec2::new(Vec2::new(p.x, p.z).length() - 0.172, p.y - NECK.y).length() - 0.045
}

/// What throws shade on the rest. Limbs do not: they move away and would leave a stain behind.
fn whole(p: Vec3) -> f32 {
    head(p).min(body(p)).min(scarf(p))
}

/// (Yellow all over: a round bird with a pale belly and a scarf is somebody else.)
fn plumage(_p: Vec3, n: Vec3) -> Vec3 {
    // Yellow turns to olive in the shade; so it goes towards orange before it gets there.
    hex(0xFFD646).lerp(hex(0xFFB232) * 1.15, smooth(0.35, -0.75, n.y))
}

fn horn(_p: Vec3, n: Vec3) -> Vec3 {
    hex(0xFF9A2E).lerp(hex(0xF57F1E), smooth(0.2, -0.8, n.y))
}

/// Colours a mesh, darker where the whole chick takes the light away.
fn paint(m: &mut Mesh, colour: &dyn Fn(Vec3, Vec3) -> Vec3) {
    for i in 0..m.pos.len() {
        let (p, n) = (m.pos[i], m.nrm[i]);
        m.col[i] = shaded(colour(p, n), occlusion(&whole, p + n * 0.004, n, 0.15).max(0.35));
    }
}

/// Corners in each ring of a round part.
const ROUND: usize = 20;

/// A round part, wrapped from its top down (`up` -1) or from its bottom up (1), as far as it can be seen: the scarf
/// hides the rest. `rings`: how far each is from the pole it begins at, in degrees. Many rings and few corners in each:
/// people see it from the side, there the rings make the outline.
fn turned(f: &dyn Fn(Vec3) -> f32, middle: Vec3, up: f32, rings: &[f32]) -> Mesh {
    let hit = |d: Vec3| {
        let mut t = 0.6;
        for _ in 0..40 {
            t -= f(middle + d * t);
        }
        middle + d * t
    };
    let rings: Vec<Vec<Vec3>> = rings.iter().map(|a| {
        let (s, c) = a.to_radians().sin_cos();
        (0..ROUND).map(|i| {
            let (z, x) = (i as f32 / ROUND as f32 * TAU).sin_cos();
            hit(Vec3::new(s * x, -up * c, -up * s * z))
        }).collect()
    }).collect();
    let mut m = loft(&rings, true, [Some(hit(Vec3::Y * -up)), None]);
    for (n, p) in m.nrm.iter_mut().zip(&m.pos) {
        *n = gradient(f, *p);
    }
    paint(&mut m, &plumage);
    m
}

/// Skin over a row of rings, each with as many points, right-handed around the way they go. `round`: the last point
/// of a ring is joined to the first. The ends may be drawn together to a point.
fn loft(rings: &[Vec<Vec3>], round: bool, ends: [Option<Vec3>; 2]) -> Mesh {
    let k = rings[0].len() as u32;
    let sides = if round { k } else { k - 1 };
    let mut pos = rings.concat();
    let mut idx = Vec::new();
    for r in 0..rings.len() as u32 - 1 {
        for i in 0..sides {
            let (a, b) = (r * k + i, r * k + (i + 1) % k);
            // Two rings in one place make a sharp edge, and no triangles.
            if pos[a as usize] != pos[(a + k) as usize] || pos[b as usize] != pos[(b + k) as usize] {
                idx.extend([a, b, b + k, a, b + k, a + k]);
            }
        }
    }
    for (e, p) in ends.iter().enumerate() {
        if let Some(p) = p {
            let (c, base) = (pos.len() as u32, if e == 0 { 0 } else { (rings.len() as u32 - 1) * k });
            pos.push(*p);
            for i in 0..sides {
                let (a, b) = (base + i, base + (i + 1) % k);
                idx.extend(if e == 0 { [b, a, c] } else { [a, b, c] });
            }
        }
    }
    Mesh::new(pos, idx)
}

fn pair(right: Mesh) -> [Mesh; 2] {
    let left = right.mirrored();
    [right, left]
}

// ---- the face: flat pieces laid onto the head ----

/// A place on the face: from the axes of a piece (right, up, off the skin) to the head at rest.
fn seat(x: f32, y: f32) -> Affine3A {
    let mut c = Vec3::new(x, y, 0.5);
    for _ in 0..40 {
        c.z -= head(c);
    }
    let n = gradient(&head, c);
    let t = Vec3::Y.cross(n).normalize();
    Affine3A::from_mat3_translation(Mat3::from_cols(t, n.cross(t), n), c)
}

/// Flat corners and triangles, before they are laid on.
type Flat = (Vec<Vec2>, Vec<u32>);

/// Lays a flat piece onto the skin, a hair (`off`) above it, in the axes of its seat.
fn stick(seat: &Affine3A, flat: Flat, off: f32, colour: Vec3) -> Mesh {
    let pos: Vec<Vec3> = flat.0.iter().map(|q| {
        let mut p = q.extend(0.05);
        for _ in 0..20 {
            p.z -= head(seat.transform_point3(p));
        }
        p + Vec3::Z * off
    }).collect();
    let n = pos.len();
    // All corners face the same way, a little down: no lamp is ever mirrored in it. The glints are painted.
    Mesh { pos, nrm: vec![Vec3::new(0.0, -0.3, 0.95); n], col: vec![colour; n], uv: Vec::new(), idx: flat.1 }
}

fn disc(c: Vec2, r: Vec2, n: u32) -> Flat {
    let at = |i: u32| c + r * Vec2::from_angle(i as f32 / n as f32 * TAU);
    ((0..n).map(at).collect(), (1..n - 1).flat_map(|i| [0, i, i + 1]).collect())
}

/// A brush stroke through points; its ends are round enough.
fn stroke(line: &[Vec2], r: f32) -> Flat {
    let n = line.len();
    let (mut uv, mut idx) = (Vec::new(), Vec::new());
    for i in 0..n {
        let (a, b) = (line[i] - line[i.saturating_sub(1)], line[(i + 1).min(n - 1)] - line[i]);
        let (a, b) = (a.normalize_or(b.normalize_or(Vec2::X)), b.normalize_or(a.normalize_or(Vec2::X)));
        let d = (a + b).normalize_or(a);
        let side = d.perp() * (r / d.dot(a).max(0.55));
        uv.extend([line[i] + side, line[i] - side]);
        let k = i as u32 * 2;
        if i + 1 < n {
            idx.extend([k + 1, k + 3, k + 2, k + 1, k + 2, k]);
        }
    }
    let (a, b) = ((line[0] - line[1]).normalize() * r, (line[n - 1] - line[n - 2]).normalize() * r);
    let k = uv.len() as u32;
    uv.extend([line[0] + a, line[n - 1] + b]);
    idx.extend([k, 1, 0, k - 1, k + 1, k - 2]);
    (uv, idx)
}

/// An open eye, its upper lid coming down: `shut` 1 is a sleeping line. Halfway the outer end of the lid is lower: that
/// is sleepy, a level lid is annoyed. `side`: 1 for the eye on the right of the picture, -1 for the other.
fn eye(seat: &Affine3A, side: f32, shut: f32) -> Mesh {
    const N: usize = 8;
    let (ink, ember) = (hex(0x2B1B17), hex(0x7E4826));
    let rows = [(1.0, 0.0), (0.05, 0.0), (-0.62, 1.0), (-1.0, 0.25)];
    let (up, low) = (lerp(1.0, -0.62, shut), lerp(1.0, 0.86, shut));
    let (mut uv, mut col, mut idx) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..=N {
        let x = -(i as f32 / N as f32 * PI).cos();
        let arc = (1.0 - x * x).max(0.0).sqrt();
        let (a, b) = ((up - side * x * 0.42 * (shut * PI).sin()) * IRIS.y * arc, -low * IRIS.y * arc);
        let half = ((a - b) * 0.5).max(STROKE * arc.sqrt());
        for (r, (v, glow)) in rows.into_iter().enumerate() {
            uv.push(Vec2::new(x * IRIS.x, (a + b) * 0.5 + half * v));
            col.push(ink.lerp(ember, glow * arc * (1.0 - shut)));
            if i < N && r < 3 {
                let k = (i * 4 + r) as u32;
                if i > 0 {
                    idx.extend([k, k + 1, k + 5]);
                }
                if i + 1 < N {
                    idx.extend([k, k + 5, k + 4]);
                }
            }
        }
    }
    let mut m = stick(seat, (uv, idx), 0.004, ink);
    m.col = col;
    m
}

/// `side`: 1 for the eye on the right of the picture, -1 for the other.
fn squeezed(side: f32) -> Flat {
    let (w, h) = (IRIS.x * 0.85, IRIS.y * 0.62);
    stroke(&[Vec2::new(side * w, h), Vec2::new(-side * w, 0.0), Vec2::new(side * w, -h)], STROKE)
}

/// An eyebrow like a coffee bean, its inner end a little lower: it means to do this well.
fn bean(side: f32) -> Flat {
    let (rim, idx) = disc(Vec2::ZERO, Vec2::new(0.024, 0.0105), 8);
    (rim.into_iter().map(|q| Vec2::from_angle(side * 0.24).rotate(q) + Vec2::new(-side * 0.008, 0.088)).collect(), idx)
}

fn laughing() -> Flat {
    let line: Vec<Vec2> = (0..=6).map(|i| {
        let x = i as f32 / 3.0 - 1.0;
        Vec2::new(x * IRIS.x * 1.08, IRIS.y * (0.62 * (1.0 - x * x) - 0.30))
    }).collect();
    stroke(&line, STROKE)
}

fn spiral(side: f32) -> Flat {
    const N: usize = 20;
    let line: Vec<Vec2> = (0..=N).map(|i| {
        let k = i as f32 / N as f32;
        Vec2::from_angle(side * k * 1.75 * TAU) * (0.003 + 0.061 * k)
    }).collect();
    stroke(&line, 0.0085)
}

/// The blush is part of the head: its rim has the colour of the skin around it.
fn blush(side: f32) -> Mesh {
    const N: u32 = 10;
    let s = seat(BLUSH[0] * side, BLUSH[1]);
    let (mut uv, mut idx) = (disc(Vec2::ZERO, Vec2::new(0.066, 0.046), N).0, Vec::new());
    uv.push(Vec2::ZERO);
    for i in 0..N {
        idx.extend([i, (i + 1) % N, N]);
    }
    let mut m = stick(&s, (uv, idx), 0.0025, Vec3::ONE);
    for i in 0..m.pos.len() {
        m.pos[i] = s.transform_point3(m.pos[i]);
        m.nrm[i] = gradient(&head, m.pos[i]);
    }
    paint(&mut m, &plumage);
    let c = &mut m.col[N as usize];
    *c = c.lerp(hex(0xFF6B5C), 0.85);
    m
}

// ---- limbs ----

/// A stub of a tail, on the body.
fn stub() -> Mesh {
    let ring = |y: f32, z: f32, r: f32| -> Vec<Vec3> {
        (0..10).map(|i| {
            let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
            Vec3::new(s * r, y + c * r * 0.8, z + c * r * 0.5)
        }).collect()
    };
    let mut m = loft(&[ring(0.140, -0.150, 0.070), ring(0.180, -0.206, 0.050), ring(0.208, -0.234, 0.028)], true, [None, Some(Vec3::new(0.0, 0.226, -0.246))]);
    paint(&mut m, &plumage);
    m
}

/// In its own axes: the shoulder is the origin, it hangs down (-y), its broad side faces outwards (x).
fn wing() -> Mesh {
    let ring = |[t, thick, broad, back]: [f32; 4]| -> Vec<Vec3> {
        (0..10).map(|i| {
            let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
            Vec3::new(c * thick, -t * WING, s * broad - back)
        }).collect()
    };
    let rings = [
        [0.02, 0.022, 0.034, 0.0], [0.15, 0.031, 0.051, 0.0], [0.30, 0.036, 0.062, 0.0], [0.48, 0.037, 0.067, 0.002],
        [0.66, 0.035, 0.066, 0.004], [0.80, 0.030, 0.057, 0.007], [0.91, 0.022, 0.042, 0.010], [0.975, 0.012, 0.023, 0.011],
    ].map(ring);
    let mut m = loft(&rings, true, [None, Some(Vec3::new(0.0, -WING, -0.012))]);
    for i in 0..m.pos.len() {
        m.col[i] = hex(0xFFD040).lerp(hex(0xFFB62E), smooth(0.3, 1.0, -m.pos[i].y / WING));
    }
    m
}

/// Three round toes, in the axes of the ankle; the sole is at y = -ANKLE.y.
fn foot() -> Mesh {
    // (degrees from the front, length, height): two corners to a toe, and a dent between two toes.
    let rim = [(-52.0, 0.074, 0.018), (-37.0, 0.100, 0.030), (-23.0, 0.076, 0.012), (-8.5, 0.112, 0.032), (8.5, 0.112, 0.032), (23.0, 0.076, 0.012),
               (37.0, 0.100, 0.030), (52.0, 0.074, 0.018), (105.0, 0.046, 0.024), (150.0, 0.046, 0.026), (210.0, 0.046, 0.026), (255.0, 0.046, 0.024f32)];
    let ring = |grow: f32, high: f32| -> Vec<Vec3> {
        rim.iter().map(|&(a, r, y)| {
            let (s, c) = (a + 14.0f32).to_radians().sin_cos();
            Vec3::new(s * r * grow, 0.003 + y * high - ANKLE.y, c * r * grow + 0.012)
        }).collect()
    };
    let mut m = loft(&[ring(0.97, 0.0), ring(0.80, 1.0)], true, [Some(Vec3::new(0.0, -ANKLE.y, 0.02)), Some(Vec3::new(0.0, 0.020, 0.010))]);
    for i in 0..m.pos.len() {
        m.col[i] = horn(m.pos[i], m.nrm[i]).lerp(hex(0xE86A14), if i < 24 && matches!(i % 12, 2 | 5) { 0.6 } else { 0.0 });
    }
    m
}

/// Upper and lower half, in the axes of its seat.
fn beak() -> [Mesh; 2] {
    let (throat, tongue) = (hex(0x9A2E2E), hex(0xF0605C));
    let up = |w: f32, h: f32, z: f32, y: f32| -> Vec<Vec3> {
        let mut r: Vec<Vec3> = (0..=6).map(|i| {
            let x = (i as f32 / 6.0 * PI).cos();
            Vec3::new(x * w, y + h * (1.0 - x.abs().powf(1.5)), z)
        }).collect();
        r.push(Vec3::new(0.0, y + h * 0.15, z));
        r
    };
    let low = |w: f32, h: f32, z: f32, y: f32| -> Vec<Vec3> {
        let mut r: Vec<Vec3> = (0..=4).map(|i| {
            let x = -(i as f32 / 4.0 * PI).cos();
            Vec3::new(x * w, y - h * (1.0 - x.abs().powf(1.5)), z)
        }).collect();
        r.push(Vec3::new(0.0, y - h * 0.10, z));
        r
    };
    let mut a = loft(&[up(0.070, 0.050, -0.02, 0.0), up(0.054, 0.041, 0.042, -0.004)], true, [None, Some(Vec3::new(0.0, -0.012, 0.090))]);
    let mut b = loft(&[low(0.056, 0.038, -0.02, 0.0), low(0.041, 0.028, 0.036, -0.004)], true, [None, Some(Vec3::new(0.0, -0.012, 0.064))]);
    for i in 0..a.pos.len() {
        a.col[i] = if i % 8 == 7 { throat } else { horn(a.pos[i], a.nrm[i]) };
    }
    for i in 0..b.pos.len() {
        b.col[i] = hex(0xF98A22);
        if i % 6 == 5 {
            // Not a mirror: what shines in there looks like teeth.
            (b.col[i], b.nrm[i]) = (tongue, Vec3::new(0.0, -0.3, 0.95));
        }
    }
    [a, b]
}

// ---- the scarf ----

/// (Not red: a round bird in a red scarf is somebody else.)
const WOOL: [(u32, u32); 2] = [(0xF5819A, 0xFFF3DC), (0x4F8EDB, 0xFFF3DC)];
/// Where its loose end hangs: around the neck from the front, + to the right of the picture. It is tied behind, so that
/// nothing hangs in front of the belly.
const KNOT: [f32; 2] = [2.60, -2.60];

/// Once around the neck, and the knot.
fn ring(who: usize) -> Mesh {
    const N: usize = 30;
    let rings: Vec<Vec<Vec3>> = (0..=N).map(|i| {
        let (s, c) = (KNOT[who] + i as f32 / N as f32 * TAU).sin_cos();
        // Looser in front.
        [(0.150, 0.048), (0.196, 0.044), (0.224, 0.025), (0.236, -0.003), (0.230, -0.033), (0.208, -0.055), (0.150, -0.064)].iter()
            .map(|&(r, h)| Vec3::new(s * r, NECK.y - 0.004 - 0.010 * c + h, c * r + 0.006)).collect()
    }).collect();
    let mut m = loft(&rings, false, [None, None]);
    let at = knot(who);
    let blob = |y: f32, r: f32| -> Vec<Vec3> {
        (0..10).map(|i| {
            let (s, c) = (i as f32 / 10.0 * TAU).sin_cos();
            at + Vec3::new(c * r, -y, s * r * 0.75)
        }).collect()
    };
    m.append(&loft(&[blob(-0.036, 0.030), blob(-0.010, 0.047), blob(0.018, 0.045), blob(0.038, 0.026)], true, [Some(at + Vec3::Y * 0.050), Some(at - Vec3::Y * 0.049)]));
    let c = hex(WOOL[who].0);
    paint(&mut m, &|_, _| c);
    m
}

/// The loose end, in the axes of the knot: it hangs down (-y), its broad side faces us. It is so short that a wing hides
/// it from whoever looks at the chick from the front.
fn end(who: usize) -> Mesh {
    let row = |y: f32, w: f32| vec![Vec3::new(w, -y, 0.0), Vec3::new(0.0, -y, 0.015), Vec3::new(-w, -y, 0.0), Vec3::new(0.0, -y, -0.012)];
    let rows = [row(0.010, 0.026), row(0.066, 0.042), row(0.095, 0.046), row(0.095, 0.046), row(0.118, 0.048), row(0.118, 0.048), row(0.141, 0.050)];
    let mut m = loft(&rows, true, [None, None]);
    let (wool, stripe) = (hex(WOOL[who].0), hex(WOOL[who].1));
    for i in 0..m.pos.len() {
        m.col[i] = if (12..20).contains(&i) { stripe } else { wool };
    }
    // The fringe.
    for x in [-0.034, 0.0, 0.034] {
        let k = m.pos.len() as u32;
        for (dx, y) in [(-0.0165, 0.141), (0.0165, 0.141), (0.009, 0.166), (-0.009, 0.166)] {
            m.pos.push(Vec3::new(x + dx, -y, 0.002));
            m.nrm.push(Vec3::Z);
            m.col.push(stripe);
        }
        m.idx.extend([k, k + 3, k + 2, k, k + 2, k + 1, k, k + 2, k + 3, k, k + 1, k + 2]);
    }
    m
}

/// Where the scarf is tied: the end swings from here.
pub fn knot(who: usize) -> Vec3 {
    let (s, c) = KNOT[who].sin_cos();
    Vec3::new(s * 0.224, NECK.y - 0.016, c * 0.224 + 0.006)
}

/// All meshes, and the places they sit in.
pub struct Look {
    pub head: Mesh,
    pub body: Mesh,
    pub wing: [Mesh; 2],
    pub foot: [Mesh; 2],
    pub beak: [Mesh; 2],
    pub throat: Mesh,
    pub eye: [Affine3A; 2],
    pub mouth: Affine3A,
    /// From open to shut.
    pub lids: Vec<[Mesh; 2]>,
    pub glint: [Mesh; 2],
    pub laughing: [Mesh; 2],
    pub squeezed: [Mesh; 2],
    pub spiral: [Mesh; 2],
    pub brow: [Mesh; 2],
    pub scarf: [Mesh; 2],
    pub end: [Mesh; 2],
}

pub fn look() -> &'static Look {
    static LOOK: OnceLock<Look> = OnceLock::new();
    LOOK.get_or_init(|| {
        let mut top = turned(&head, Vec3::new(0.0, 0.54, 0.0), -1.0, &std::array::from_fn::<f32, 16, _>(|i| 9.0 * (i + 1) as f32));
        top.append(&blush(1.0));
        top.append(&blush(-1.0));
        let eyes = [1.0, -1.0].map(|s| seat(EYE[0] * s, EYE[1]));
        let both = |f: &dyn Fn(f32) -> Flat, off: f32, c: u32| [0, 1].map(|i| stick(&eyes[i], f(1.0 - 2.0 * i as f32), off, hex(c)));
        let mouth = seat(0.0, BEAK);
        let mut low = turned(&body, Vec3::new(0.0, 0.20, 0.0), 1.0, &[12.0, 24.0, 35.0, 46.0, 57.0, 68.0, 80.0, 94.0, 112.0]);
        low.append(&stub());
        Look {
            head: top,
            body: low,
            wing: pair(wing()),
            foot: pair(foot()),
            beak: beak(),
            throat: stick(&mouth, disc(Vec2::ZERO, Vec2::new(0.056, 0.052), 8), 0.005, hex(0x7E1F22)),
            eye: eyes,
            mouth,
            lids: (0..LIDS).map(|k| [0, 1].map(|i| eye(&eyes[i], 1.0 - 2.0 * i as f32, k as f32 / (LIDS - 1) as f32))).collect(),
            glint: both(&|_| {
                let (mut a, b) = (disc(IRIS * Vec2::new(-0.28, 0.38), Vec2::splat(IRIS.x * 0.40), 10), disc(IRIS * Vec2::new(0.34, -0.36), Vec2::splat(IRIS.x * 0.20), 6));
                a.1.extend(b.1.iter().map(|i| i + 10));
                a.0.extend(b.0);
                a
            }, 0.0075, 0xFFFFFF),
            laughing: both(&|_| laughing(), 0.005, 0x2B1B17),
            squeezed: both(&squeezed, 0.005, 0x2B1B17),
            spiral: both(&spiral, 0.006, 0x2B1B17),
            brow: both(&bean, 0.004, 0xB8742E),
            scarf: [ring(0), ring(1)],
            end: [end(0), end(1)],
        }
    })
}
