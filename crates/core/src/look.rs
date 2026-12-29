//! What GAGA looks like: every shape and every colour. The rig (rig.rs) moves it, nothing here moves.
//!
//! A fat white call duck, as if made of rice cake and whipped cream: a round head with full cheeks that sinks softly
//! into a round body, and three little flicks - the curl on its head, the tail, the tips of its wings.
//!
//! Duck units: feet stand at y = 0, the top of the head is near y = 1.9, it looks along +z.
use crate::pose::Pose;
use crate::raster::hex;
use crate::shape::*;
use crate::util::smooth_inlined as smooth;
use glam::{Quat, Vec2, Vec3};

/// Joints.
pub const NECK: Vec3 = Vec3::new(0.0, 0.82, -0.02);
pub const HIP: Vec3 = Vec3::new(0.0, 0.22, 0.0);
/// The one on the right of the picture (+x); the other is its mirror image.
pub const SHOULDER: Vec3 = Vec3::new(0.63, 0.67, 0.03);
pub const ANKLE: Vec3 = Vec3::new(0.25, 0.13, 0.0);
pub const JAW: Vec3 = Vec3::new(0.0, 1.050, 0.570);
pub const TAIL: Vec3 = Vec3::new(0.0, 0.48, -0.62);

/// Below the first height flesh belongs to the body, above the second to the head; in between it bends.
pub const NECK_BAND: [f32; 2] = [0.62, 0.94];
/// Half the width of the beak: its corners make the smile.
pub const BEAK_HALF: f32 = 0.225;

/// How a part gets its triangles: a round grid is shrunk onto the shape from outside, towards `center` (which must see
/// all of the surface). `cells` along an edge of the grid (corners: about 6 * cells^2); `relax` evens them out.
pub struct Grid {
    pub center: Vec3,
    pub stretch: Vec3,
    pub cells: usize,
    pub relax: usize,
}

const fn grid(center: Vec3, stretch: Vec3, cells: usize, relax: usize) -> Grid {
    Grid { center, stretch, cells, relax }
}

/// Skin, upper beak, lower beak, wing, (its mirror), foot, (its mirror). The curls are no grids but fingers.
pub const GRIDS: [Grid; 7] = [
    grid(Vec3::new(0.0, 0.93, 0.0), Vec3::new(1.0, 1.10, 1.0), 24, 9),
    grid(Vec3::new(0.0, 1.11, 0.64), Vec3::new(1.0, 0.45, 1.0), 11, 14),
    grid(Vec3::new(0.0, 1.02, 0.62), Vec3::new(1.0, 0.4, 1.0), 8, 14),
    grid(Vec3::new(0.70, 0.50, 0.0), Vec3::new(0.6, 1.0, 0.9), 9, 18),
    grid(Vec3::new(0.70, 0.50, 0.0), Vec3::new(0.6, 1.0, 0.9), 9, 18),
    grid(Vec3::new(0.27, 0.07, 0.06), Vec3::new(1.0, 0.5, 1.0), 10, 16),
    grid(Vec3::new(0.27, 0.07, 0.06), Vec3::new(1.0, 0.5, 1.0), 10, 16),
];
/// The tail turns up behind the back, out of sight of the center of the skin.
pub const TAIL_LIMB: Limb = Limb { root: TAIL, out: Vec3::new(0.0, 0.42, -0.26), reach: 0.26 };

/// The curl on top of the head, and the curled feather that every drake wears on his tail: a line of points for each
/// and how thick it is there, up to the tip. The first grows out of the head like a sprout: it starts with a hem that lies
/// on the skin, and has a thick root and a fine tip. The other one starts inside of the flesh.
pub const CURL: [(Vec3, f32); 13] = [
    (Vec3::new(0.000, 1.838, 0.000), 0.150),
    (Vec3::new(0.000, 1.858, 0.000), 0.112),
    (Vec3::new(0.000, 1.872, 0.000), 0.084),
    (Vec3::new(0.002, 1.886, 0.000), 0.060),
    (Vec3::new(-0.005, 1.927, 0.000), 0.050),
    (Vec3::new(-0.010, 1.973, 0.002), 0.042),
    (Vec3::new(-0.004, 2.020, 0.008), 0.038),
    (Vec3::new(0.025, 2.059, 0.016), 0.0375),
    (Vec3::new(0.073, 2.073, 0.026), 0.0350),
    (Vec3::new(0.120, 2.058, 0.036), 0.0320),
    (Vec3::new(0.148, 2.020, 0.042), 0.0280),
    (Vec3::new(0.146, 1.978, 0.044), 0.0240),
    (Vec3::new(0.118, 1.953, 0.042), 0.0205),
];
pub const DRAKE: [(Vec3, f32); 5] = [
    (Vec3::new(0.0, 0.500, -0.490), 0.225),
    (Vec3::new(0.0, 0.568, -0.650), 0.182),
    (Vec3::new(0.0, 0.636, -0.762), 0.136),
    (Vec3::new(0.0, 0.706, -0.838), 0.092),
    (Vec3::new(0.0, 0.782, -0.880), 0.053),
];

/// The hollow between back and tail, and how wide it is.
pub const HOLLOW: (Vec3, f32) = (Vec3::new(0.0, 0.72, -0.70), 0.13);

/// A curl as a shape, thinner by `less`.
fn curl(p: Vec3, line: &[(Vec3, f32)], less: f32) -> f32 {
    line.windows(2).fold(f32::MAX, |d, w| smin(d, round_cone(p, w[0].0, w[1].0, w[0].1 - less, w[1].1 - less), 0.016))
}

/// The curl on the head by itself.
pub fn tuft(p: Vec3) -> f32 {
    curl(p, &CURL[3..], 0.0)
}

/// Skin (`d` from it) and the curl on the head. Its stalk joins the skin as softly as `soft` says, the rest does not.
fn tufted(p: Vec3, d: f32, soft: f32) -> f32 {
    smin(smin(d, curl(p, &CURL[3..7], 0.0), soft), curl(p, &CURL[6..], 0.0), 0.016)
}

/// Where on the face (x, y); they are put onto the skin there.
pub const EYE: [f32; 2] = [0.338, 1.258];
pub const CHEEK: [f32; 2] = [0.500, 1.070];
/// The blush on the cheeks: half its width, half its height, how strong.
pub const BLUSH: [f32; 3] = [0.140, 0.088, 0.80];

/// Where the soft parts swing, and how far around they take the flesh along. Same order as soft::Node.
pub const NODES: [(Vec3, f32); 12] = [
    (Vec3::new(0.0, 1.42, 0.0), 0.50),   // Head
    (Vec3::new(0.0, 0.42, 0.46), 0.34),  // Belly
    (Vec3::new(0.55, 1.04, 0.32), 0.22), // CheekL
    (Vec3::new(-0.55, 1.04, 0.32), 0.22), // CheekR
    (Vec3::new(0.0, 0.40, -0.48), 0.30), // Butt
    (Vec3::new(0.0, 0.66, -0.80), 0.17), // Tail
    (Vec3::new(0.06, 2.04, 0.03), 0.10), // Tuft
    (Vec3::new(0.76, 0.44, 0.0), 0.24),  // WingL
    (Vec3::new(-0.76, 0.44, 0.0), 0.24), // WingR
    (Vec3::new(0.29, 0.05, 0.28), 0.18), // FootL
    (Vec3::new(-0.29, 0.05, 0.28), 0.18), // FootR
    (Vec3::new(0.0, 1.11, 0.84), 0.20),  // Beak
];

/// The middle of the trunk, and half its width, height and length.
pub const TRUNK: [Vec3; 2] = [Vec3::new(0.0, 0.467, -0.04), Vec3::new(0.74, 0.433, 0.60)];

/// Head and body, without the tail.
pub fn bare(p: Vec3) -> f32 {
    // From above it is an oval, but round on top: there the curl turns.
    let round = Vec3::new(p.x, p.y, p.z * (1.0 - 0.149 * smooth(1.10, 1.90, p.y)));
    let dome = ellipsoid(round, Vec3::new(0.0, 1.31, 0.0), Vec3::new(0.74, 0.56, 0.63));
    let cheek = |side: f32| ellipsoid(p, Vec3::new(side * 0.36, 1.06, 0.17), Vec3::new(0.400, 0.330, 0.375));
    // Joined so softly that the throat between them does not lie deeper than they do: from the side it is one line.
    let head = smin(dome, smin(cheek(1.0), cheek(-1.0), 0.36), 0.22);
    // Round below like a bowl.
    let low = smooth(0.50, 0.08, p.y).powi(2);
    let q = p * Vec3::new(1.0 + 0.16 * low, 1.0, 1.0 + 0.10 * low);
    let trunk = ellipsoid(q, TRUNK[0], TRUNK[1]);
    let belly = ellipsoid(q, Vec3::new(0.0, 0.435, 0.168), Vec3::new(0.54, 0.396, 0.49));
    let rump = ellipsoid(q, Vec3::new(0.0, 0.49, -0.44), Vec3::new(0.48, 0.26, 0.36));
    let body = smax(smin(smin(trunk, belly, 0.2), rump, 0.33), 0.085 - p.y, 0.24);
    smin(head, body, 0.346)
}

/// The tail rises along the first points of the drake's curl, and ends inside of the finger that is the rest of it.
pub fn skin(p: Vec3) -> f32 {
    smin(bare(p), curl(p, &DRAKE, 0.0), 0.15)
}

/// The skin and both curls, softly joined. Which way they face is read from here, so that no seam shows between them.
pub fn flesh(p: Vec3) -> f32 {
    let d = skin(p);
    if p.y > 1.7 { tufted(p, d, 0.080) } else { d }
}

/// The way the skin and the curl on the head face, and the skin around the root of the tail: as if they were joined more
/// softly still. Else the light would draw a line where one ends.
pub fn sheen(p: Vec3) -> f32 {
    let d = smin(bare(p), curl(p, &DRAKE, 0.0), 0.40);
    if p.y > 1.5 { tufted(p, d, 0.180) } else { d }
}

/// The beak lies along this line: it leaves the face, dips, and turns its tip up. Its corners rise to a smile.
fn along(p: Vec3) -> f32 {
    let s = (p.z - ROOT).max(0.0);
    1.058 - 0.12 * s + 0.36 * s * s + 1.26 * p.x * p.x
}

const ROOT: f32 = 0.54;

/// From a spot of the beak to where it is on the long one, the one that is modelled and painted: it is longer than it is
/// here, from its root on.
pub fn on_beak(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y, ROOT + (p.z - ROOT) / 0.97)
}

/// A flat cushion: an oval in the plane of x and z, its rim as round as it is thick.
fn cushion(p: Vec3, c: Vec3, rx: f32, rz: f32, r: f32) -> f32 {
    let q = Vec3::new(p.x - c.x, 0.0, p.z - c.z);
    let d = ellipsoid(q, Vec3::ZERO, Vec3::new(rx - r, 1.0, rz - r)).max(0.0);
    (d * d + (p.y - c.y).powi(2)).sqrt() - r
}

/// A flat blade with a soft lip, and a ridge that comes down onto it from the forehead.
pub fn beak_top(p: Vec3) -> f32 {
    let p = on_beak(p);
    let q = Vec3::new(p.x, p.y - along(p), p.z);
    let flare = 0.013 * smooth(0.78, 0.91, p.z);
    // Thin where it leaves the cheek: from the side its corner is round, not cut off.
    let thin = 0.024 * smooth(0.68, 0.46, p.z);
    let blade = cushion(q, Vec3::new(0.0, 0.006 + flare, 0.668), 0.230, 0.260, 0.038 + flare - thin);
    let ridge = ellipsoid(q, Vec3::new(0.0, 0.010, 0.560), Vec3::new(0.150, 0.145, 0.190));
    // Above it runs out into the blade without a crease; below, the line of the mouth stays free.
    smin(blade, smax(ridge, -q.y, 0.04), 0.10 + 0.03 * smooth(-0.01, 0.04, q.y))
}

pub fn beak_low(p: Vec3) -> f32 {
    let p = on_beak(p);
    let q = Vec3::new(p.x, p.y - along(p) - tucked(p.z), p.z);
    // (Thicker where it ends, inside the head.)
    let blade = cushion(q, Vec3::new(0.0, LOW, 0.635), BEAK_LOW.x, BEAK_LOW.y, 0.024 + 0.012 * smooth(0.60, 0.52, p.z));
    smin(blade, ellipsoid(q, Vec3::new(0.0, LOW - 0.002, 0.625), Vec3::new(0.150, 0.030, 0.185)), 0.06)
}
/// Towards the face the lower beak goes up into the corners of the mouth: seen from the side it is no board that sticks in
/// the face.
fn tucked(z: f32) -> f32 {
    0.012 * smooth(0.72, 0.49, z)
}
/// From the side the root of the beak is a bow that bends into the cheek, furthest back at the corner of the mouth: so much
/// before that bow (+ to its tip) lies a spot of the beak.
pub fn before_root(p: Vec3) -> f32 {
    let up = p.y - 1.078;
    p.z - (0.548 + if up > 0.0 { 12.0 } else { 5.0 } * up * up)
}
/// Seen from the side: the paint of the beak (see `beak_paint`) near its root. There the mouth is no more than a line, that
/// ends in a small corner. `side`: how much we see it from there; `open`: how far it is open.
pub fn beak_corner(p: Vec3, (col, much): (Vec3, f32), side: f32, open: f32, px: f32, k: &Colours) -> (Vec3, f32) {
    let (on, shut) = (before_root(p), (1.0 - 10.0 * open).max(0.0));
    if on > 0.18 {
        return (col, much);
    }
    let side = (1.7 * side).min(1.0);
    // (Where it is on the rim: the same on all that lies behind each other there.)
    let q = on_beak(Vec3::new(0.185, p.y, p.z));
    let away = q.y - (along(q) + tucked(q.z) + LOW + 0.007);
    let line = ((0.0054 - away.abs()) / px + 0.5).clamp(0.0, 1.0) * smooth(0.055, 0.120, on);
    let line = line * smooth(0.175, 0.145, on) * side * shut;
    // The hole behind it ends further back, the wider it is open.
    let end = 0.075 + 0.060 * shut;
    let hole = much * (1.0 - side * smooth(end + 0.03, end, on) * smooth(1.125, 1.100, p.y));
    if line > hole { (k.throat * 0.85, line * 0.9) } else { (col, hole) }
}
/// The lower beak lies this much lower.
const LOW: f32 = -0.042;
/// Half its width, half its length.
const BEAK_LOW: Vec2 = Vec2::new(0.192, 0.228);

/// Paint on the beak at a spot of it at rest: two nostrils on the upper half, the mouth between the halves, the tongue.
/// `px`: how wide a pixel is there. Gives a colour and how much it covers.
#[inline]
pub fn beak_paint(p: Vec3, lower: bool, pose: &Pose, px: f32, k: &Colours) -> (Vec3, f32) {
    let y = p.y - along(p) - if lower { tucked(p.z) } else { 0.0 };
    let soft = |d: f32| (d / px + 0.5).clamp(0.0, 1.0);
    let (open, f) = (pose.beak, &pose.face);
    // The deeper, the darker.
    let throat = k.throat * (0.62 + 0.38 * smooth(0.62, 0.86, p.z));
    // 0 in the middle, 1 at the corners.
    let out = (p.x / BEAK_LOW.x).powi(2);
    if lower {
        // Shut, the mouth is a slim crescent over the lip; open, all that lies behind the lip.
        let lip = LOW - 0.006 + 0.012 * out + 0.022 * smooth(0.02, 0.22, open);
        let mut dab = (throat, soft(y - lip));
        // How far along the tongue: over its back, and on down over the lip when it hangs out.
        let (x, over) = (p.x - 0.030 * f.wry, LOW + 0.022 - y);
        // A beak that is pursed has room for a small one only, far back.
        let (back, small) = (p.z - 0.700 + 0.050 * f.purse, 1.0 - 0.45 * f.purse);
        let far = if over > 0.0 { over + back.max(0.150) } else { back };
        // Blunt at its tip.
        let r = ((x / 0.118).powi(2) + if far > 0.0 { (far / (0.122 + 0.096 * f.tongue)).powi(4) } else { (far / 0.122).powi(2) }).sqrt() / small;
        // We look along it, so lengthwise a pixel takes in much more of it; and in a beak that is hardly open there would be
        // nothing of it to be seen but a row of dots.
        let steep = far.max(0.0) / (0.122 + 0.096 * f.tongue);
        let fuzz = 1.0 + 2.6 * steep * smooth(0.0, 0.004, -over);
        let meat = ((1.0 - r) * 0.118 / (px * fuzz) + 0.5).clamp(0.0, 1.0) * smooth(0.16, 0.30, open).max(smooth(0.0, 0.3, f.tongue));
        if meat > 0.0 {
            let groove = smooth(0.011, 0.003, x.abs()) * smooth(-0.10, 0.02, far) * smooth(1.0, 0.8, r) * 0.30;
            let col = k.tongue.lerp(k.throat, groove.max(0.28 * smooth(0.80, 1.0, r) * f.tongue));
            dab = (dab.0.lerp(col, meat), dab.1.max(meat));
        }
        dab
    } else if y < 0.0 {
        let rim = (out + ((p.z - 0.635) / BEAK_LOW.y).powi(2)).sqrt();
        let lip = soft(-0.023 - 0.007 * out - y) * smooth(1.12, 0.98, rim);
        (throat, lip.max(soft((0.92 - rim) * 0.2) * soft(-0.016 - y)))
    } else {
        let (u, v) = (p.x.abs() - 0.054, p.z - 0.704);
        let (u, v) = (u * 0.94 + v * 0.34, v * 0.94 - u * 0.34);
        let d = 1.0 - ((u / 0.014).powi(2) + (v / 0.028).powi(2)).sqrt();
        (k.nostril, soft(d * 0.014) * 0.9)
    }
}

/// From the duck's axes to those of the wing on the right of the picture (+x), which hangs down from the shoulder along the
/// side: its broad side is seen along x. That is turned a little to the front, so that the feathers show from there too.
fn along_wing(p: Vec3) -> Vec3 {
    // (Turned by -0.58 around z, then by 0.72 around y. Worked out here, for it is asked for every pixel of a wing.)
    let q = Quat::from_xyzw(-0.100_733_6, 0.337_564_63, -0.267_621_78, 0.896_817_4) * (p - SHOULDER);
    // It is bent like a petal: the tips flick outwards.
    Vec3::new((q.x + 0.30 * q.y * q.y) / THICK, q.y, q.z)
}
/// So much thinner than wide it is.
const THICK: f32 = 0.64;

/// How far down a wing a spot of it is, at rest: 0 at the shoulder, about 0.4 at the tip.
pub fn down_wing(p: Vec3) -> f32 {
    -along_wing(Vec3::new(p.x.abs(), p.y, p.z)).y
}

/// Its end has three shallow waves: which way each points (0 is down, + to the front), how far it reaches, how round it is.
const WAVES: [[f32; 3]; 3] = [[0.50, 0.300, 0.085], [0.14, 0.375, 0.084], [-0.20, 0.440, 0.074]];

/// A leaf with a narrow root, and one soft tip.
pub fn wing(p: Vec3) -> f32 {
    let q = along_wing(p);
    let mut d = round_cone(q, Vec3::ZERO, Vec3::new(0.0, -0.20, -0.01), 0.085, 0.135);
    for [a, long, r] in WAVES {
        let way = Vec3::new(0.0, -a.cos(), a.sin());
        d = smin(d, round_cone(q, way * 0.16, way * (long - r), 0.10, r), 0.065);
    }
    d * THICK
}

/// The lines between the feathers, drawn at a spot of that wing at rest: a colour to multiply with.
#[inline]
pub fn quills(p: Vec3, px: f32) -> Vec3 {
    let q = along_wing(p);
    let mut line = 0.0f32;
    for [[a, x, _], [b, y, _]] in [[WAVES[0], WAVES[1]], [WAVES[1], WAVES[2]]] {
        let (a, long) = ((a + b) * 0.5, x.min(y) - 0.020);
        // From the notch at the rim up towards the shoulder, ever finer.
        let (y, z) = (-q.y * a.cos() + q.z * a.sin(), q.z * a.cos() + q.y * a.sin());
        let t = ((long - y) / 0.09).clamp(0.0, 1.0);
        line = line.max((((1.0 - t) * 0.0085 - z.abs()) / px + 0.5).clamp(0.0, 1.0) * (1.0 - t * t));
    }
    // Only on its broad sides: seen edge-on a wing is one.
    Vec3::ONE.lerp(Vec3::new(0.93, 0.68, 0.46), line * 0.30 * smooth(0.02, 0.06, q.x.abs()))
}

/// From the duck's axes to those of the foot on the right of the picture (+x): from the ground under its ankle, with the
/// middle toe straight ahead.
fn along_foot(p: Vec3) -> Vec3 {
    // (Turned by -0.24 around y. Worked out here, for it is asked for every pixel of a foot.)
    Quat::from_xyzw(0.0, -0.119_712_21, 0.0, 0.992_808_64) * (p - Vec3::new(ANKLE.x, 0.0, 0.03)) / 1.08
}

/// Its three toes: which way each points (0 is ahead, + to its outer side), and how far it reaches.
const TOES: [[f32; 2]; 3] = [[-0.62, 0.282], [0.0, 0.300], [0.62, 0.282]];

/// The foot on the right of the picture (+x), with its leg: a web that comes down to the front like a fan and ends in three
/// shallow waves, one before each toe. The toes are no more than low ridges in it.
pub fn foot(p: Vec3) -> f32 {
    let q = along_foot(p);
    let (from, tip) = (0.060, 0.080);
    let (mut fan, mut toes) = (f32::MAX, f32::MAX);
    for [a, long] in TOES {
        let way = Vec3::new(a.sin(), 0.0, a.cos());
        // Seen from above.
        fan = smin(fan, round_cone(Vec3::new(q.x, 0.0, q.z), Vec3::ZERO, way * (long - tip), from, tip), 0.045);
        toes = smin(toes, round_cone(q, way * 0.03 + Vec3::Y * 0.088, way * (long - 0.040) + Vec3::Y * 0.036, 0.043, 0.035), 0.03);
    }
    // Flat below, down to the front above, its rim round.
    let (half, round) = (0.032 + 0.150 * (0.235 - q.x.hypot(q.z)).max(0.0), 0.029);
    let web = (fan + round).max(0.0).hypot(((q.y - half).abs() - half + round).max(0.0)) - round;
    let mut d = smin(web * 0.94, toes, 0.045);
    // A heel, so that it is a foot from behind as well.
    d = smin(d, ellipsoid(q, Vec3::new(0.0, 0.040, -0.075), Vec3::new(0.062, 0.042, 0.060)), 0.05);
    let leg = round_cone(p, Vec3::new(ANKLE.x, 0.09, -0.02), Vec3::new(ANKLE.x - 0.010, 0.18, -0.03), 0.050, 0.056);
    // Pressed flat by the weight on it.
    smax(smin(d * 1.08, leg, 0.07), 0.004 - p.y, 0.02)
}

/// The two furrows in the web, from the notches in its rim up towards the ankle, ever finer; on its sole as well. Painted
/// on a spot of that foot at rest: how much of `Colours::furrow` there is.
#[inline]
pub fn furrows(p: Vec3, px: f32) -> f32 {
    let q = along_foot(p);
    // Both are alike, one on either side of the middle toe: half way to the next, by an angle of 0.31.
    let (s, c) = (0.305_058_64, 0.952_333_57);
    let (x, out) = (q.x.abs(), 0.282 - 0.030);
    let t = ((out - q.z * c - x * s) / 0.18).clamp(0.0, 1.0);
    let off = (x * c - q.z * s).abs();
    (((1.0 - t) * 0.0105 - off) / px + 0.5).clamp(0.0, 1.0) * (1.0 - t * t) * 0.40
}

pub struct Colours {
    pub blush: Vec3,
    pub ink: Vec3,
    /// Inside of the open beak, and the tongue.
    pub throat: Vec3,
    pub tongue: Vec3,
    /// The light deep in its eyes, where it is brightest, and the small glint there; its eyebrows; eyes in love.
    pub amber: Vec3,
    pub honey: Vec3,
    pub spark: Vec3,
    /// The white of its eyes, seen only when it looks far aside; tears.
    pub white: Vec3,
    pub water: Vec3,
    pub brow: Vec3,
    pub heart: Vec3,
    pub nostril: Vec3,
    /// Between its toes.
    pub furrow: Vec3,
}

pub fn colours() -> Colours {
    Colours {
        blush: hex(0xFF9C98),
        ink: hex(0x2A1512),
        throat: hex(0x92302B),
        tongue: hex(0xFF938C),
        amber: hex(0x7E4122),
        honey: hex(0xC87C36),
        spark: hex(0xFFE3C8),
        white: hex(0xFFF6EA),
        water: hex(0xA6DCFF),
        brow: hex(0xC97A38),
        heart: hex(0xFF5A76),
        nostril: hex(0xA8440F),
        furrow: hex(0xC04E10),
    }
}

/// White like whipped cream, not like paper: the purest white is left to the light.
const WHITE: u32 = 0xFFFCF6;
/// Ripe apricot, for the tips of the three flicks.
const RIPE: u32 = 0xFFC993;

/// Colour of the plumage at a spot of the skin.
pub fn plumage(p: Vec3) -> Vec3 {
    let white = hex(WHITE);
    // A soft shade under its chin sets the head off from the body.
    let from = p.y - 0.80 - 0.25 * p.x * p.x;
    let chin = (-(from / if from > 0.0 { 0.075 } else { 0.13 }).powi(2)).exp() * smooth(0.10, 0.45, p.z) * 0.16;
    white.lerp(hex(0xFFDDC4), chin).lerp(hex(RIPE), 0.90 * smooth(0.20, 0.00, p.distance(DRAKE[4].0)))
}

/// Of the curl on its head, so far along: 0 at its foot, 1 at the tip, which is riper than the others.
pub fn curl_colour(along: f32) -> Vec3 {
    hex(WHITE).lerp(hex(0xFFBE84), smooth(0.12, 0.88, along))
}

pub fn wing_colour(p: Vec3, _n: Vec3) -> Vec3 {
    let p = Vec3::new(p.x.abs(), p.y, p.z);
    hex(WHITE).lerp(hex(RIPE), smooth(0.24, 0.43, along_wing(p).length()) * 0.75)
}

/// What is left of the apricot of a tip when the mood is at the bottom: a little of it goes, towards milk, never towards
/// grey. White plumage has none to lose, so it stays as it is.
pub fn faded(c: Vec3) -> Vec3 {
    // How much colour there is: none in cream, all in an apricot.
    let much = smooth(0.10, 0.55, 1.0 - c.z / c.x.max(1e-3));
    c.lerp((hex(0xFFE4BE) * c.x).max(c), 0.29 * much)
}

pub fn horn(_p: Vec3, n: Vec3) -> Vec3 {
    hex(0xFFA446).lerp(hex(0xF98A34), smooth(0.2, -0.7, n.y))
}

/// The lower half of the beak lies in the shade of the upper one.
pub fn chin(p: Vec3, n: Vec3) -> Vec3 {
    horn(p, n).lerp(hex(0xEC7426), 0.55)
}

/// A colour in a nook that sees only a part of the room (`open`, 0 to 1). Light comes through its flesh, so folds in
/// white plumage glow apricot; grey would look like dirt.
pub fn nook(c: Vec3, open: f32) -> Vec3 {
    let d = 1.0 - open;
    c * Vec3::new((-0.03 * d).exp(), (-0.38 * d).exp(), (-0.74 * d).exp())
}
