//! What it works at: a small table on four short legs, a stamp, and the leaf of a water lily, which is good for a lot of things while one
//! is at work. (Its strips of paper are boards: board.rs.)
use super::line::Line;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::shape::smin;
use crate::util::lerp;
use glam::{vec2, vec3, Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Half as wide and half as deep as the table is, and how high its top lies. Its own axes: on the ground, in the middle.
pub const HALF: Vec2 = vec2(0.80, 0.30);
pub const TOP: f32 = 0.40;
const THICK: f32 = 0.10;
/// How high the stamp is, and half as wide as what it prints with. Its own axes: in the middle of that, its handle up.
pub const TALL: f32 = 0.45;
pub const FOOT: f32 = 0.135;
/// From the middle of the leaf to its rim. Its own axes: in its middle; its upper side looks along +z, and it is cut in at the bottom.
pub const LEAF: f32 = 0.50;
/// Half as large as a loose sheet is.
const SHEET: Vec2 = vec2(0.31, 0.125);
/// What one sees on it from afar: three letters, and the print of a stamp (a frame, and something in it). Where, half as large, colour.
const MARKS: [(Vec2, Vec2, u32); 6] = [
    (vec2(-0.205, 0.0), vec2(0.034, 0.042), 0x8A6A52), (vec2(-0.105, 0.0), vec2(0.034, 0.042), 0x8A6A52), (vec2(-0.005, 0.0), vec2(0.034, 0.042), 0x8A6A52),
    (vec2(0.165, 0.0), vec2(0.068, 0.068), PAD), (vec2(0.165, 0.0), vec2(0.052, 0.052), PAPER), (vec2(0.165, 0.0), vec2(0.026, 0.030), PAD),
];

const WOOD: u32 = 0xD9B184;
const LEGS: u32 = 0xC99B62;
const HANDLE: u32 = 0xC98A4B;
const PAD: u32 = 0xE06A5E;
const GREEN: u32 = 0x9CC7A8;
const VEIN: u32 = 0xC6E0C9;
const UNDER: u32 = 0x84B294;
const PAPER: u32 = 0xFFF6E2;

/// A thing that is made once, and the line around it.
struct Made(Mesh, Line, Paint);
impl Made {
    #[optimize(size)]
    fn new(m: Mesh, paint: Paint) -> Self {
        let line = Line::around(&[&m]);
        Made(m, line, paint)
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, place: &Affine3A, cam: &Cam) {
        rig.add(&self.0, place, self.2.clone(), cam);
        self.1.draw(rig, place, Vec3::ONE, cam);
    }
}
const WOODEN: Paint = Paint { gloss: 1, ..Paint::GENTLE };

/// One corner more: where, facing where, and its colour.
#[inline(never)]
#[optimize(size)]
pub fn corner(m: &mut Mesh, at: Vec3, out: Vec3, colour: Vec3) {
    m.pos.push(at);
    m.nrm.push(out);
    m.col.push(colour);
}
/// Skin between all corners from `first` on: they come in rows of `wide`, each beside the one before. `round`: the last of a row is next to
/// its first one. `back`: it is seen from the other side.
#[inline(never)]
#[optimize(size)]
pub fn skin(m: &mut Mesh, first: usize, wide: usize, round: bool, back: bool) {
    for a in (first..m.pos.len() - wide).step_by(wide) {
        for i in 0..wide - usize::from(!round) {
            let j = (i + 1) % wide;
            let [p, q, r, s] = [a + i, a + wide + i, a + wide + j, a + j].map(|k| k as u32);
            m.idx.extend(if back { [p, s, r, p, r, q] } else { [p, q, r, p, r, s] });
        }
    }
}

/// A plate with round corners and a round brim.
#[optimize(size)]
fn plate(half: Vec2, round: f32) -> Mesh {
    const ARC: usize = 5;
    let r = THICK * 0.5;
    // From the middle of its upper side over the brim to the middle of its lower side: how far in, how high, and how far it faces out.
    let brim = (0..=6).map(|i| {
        let (out, up) = (i as f32 / 6.0 * PI).sin_cos();
        (r * (1.0 - out), TOP - r + r * up, vec2(out, up))
    });
    let rings = [(half.y, TOP, Vec2::Y)].into_iter().chain(brim).chain([(half.y, TOP - THICK, -Vec2::Y)]);
    let mut m = Mesh::default();
    const N: usize = 4 * (ARC + 1);
    for (inset, y, face) in rings {
        let mid = half - round.max(inset);
        for i in 0..N {
            let d = Vec2::from_angle(((i / (ARC + 1)) as f32 + (i % (ARC + 1)) as f32 / ARC as f32) * FRAC_PI_2);
            let side = [vec2(1.0, 1.0), vec2(-1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, -1.0)][i / (ARC + 1)];
            let p = mid * side + d * (round - inset).max(0.0);
            // (Little light gets under it.)
            let colour = shaded(hex(WOOD), if face.y < -0.5 { 0.55 } else { 1.0 });
            corner(&mut m, vec3(p.x, y, p.y), vec3(d.x * face.x, face.y, d.y * face.x).normalize_or(Vec3::Y), colour);
        }
    }
    skin(&mut m, 0, N, true, true);
    m
}

/// A shape turned on a lathe: how high, how far out, and its colour there.
#[optimize(size)]
fn turned(rows: &[(f32, f32, u32)], sides: usize) -> Mesh {
    let line: Vec<Vec3> = rows.iter().map(|r| Vec3::Y * r.0).collect();
    let at = |t: f32| rows[(t * (rows.len() - 1) as f32).round() as usize];
    let mut m = Mesh::tube(&line, &|t| at(t).1, sides, &|t| hex(at(t).2));
    m.refresh();
    m
}

/// The table. `place`: from its own axes to the stage.
#[optimize(size)]
pub fn table(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: Made = {
        let mut m = plate(HALF, 0.11);
        for (x, z) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let leg = [vec3(0.655 * x, TOP - 0.07, 0.185 * z), vec3(0.670 * x, 0.18, 0.200 * z), vec3(0.690 * x, 0.035, 0.215 * z)];
            m.append(&Mesh::tube(&leg, &|t| lerp(0.055, 0.044, t), 8, &|t| shaded(hex(LEGS), lerp(0.72, 1.0, t))));
        }
        Made::new(m, WOODEN)
    });
    MADE.with(|m| m.draw(rig, place, cam));
}

/// The stamp.
#[optimize(size)]
pub fn stamp(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: Made = Made::new(turned(&[
        (0.000, 0.001, PAD), (0.001, 0.124, PAD), (0.012, FOOT, PAD), (0.072, FOOT, PAD), (0.090, 0.112, PAD), (0.092, 0.060, HANDLE), (0.150, 0.043, HANDLE), (0.250, 0.040, HANDLE),
        (0.292, 0.050, HANDLE), (0.314, 0.069, HANDLE), (0.342, 0.083, HANDLE), (0.374, 0.087, HANDLE), (0.406, 0.077, HANDLE), (0.432, 0.052, HANDLE), (0.446, 0.001, HANDLE),
    ], 16), Paint::SATIN));
    MADE.with(|m| m.draw(rig, place, cam));
}

/// The leaf: before its face, over its head, wherever it is needed.
#[optimize(size)]
pub fn leaf(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: Made = {
        const SPOKES: u32 = 32;
        // Half as wide as its cut (radians), and how thick it is.
        const CUT: f32 = 0.17;
        const DEEP: f32 = 0.028;
        let (green, vein, under) = (hex(GREEN), hex(VEIN), hex(UNDER));
        let mut m = Mesh::default();
        for (side, rows) in [(1.0f32, [0.0f32, 0.45, 0.86, 1.0]), (-1.0, [1.0, 0.86, 0.45, 0.0])] {
            let first = m.pos.len();
            for r in rows {
                for i in 0..=SPOKES {
                    let a = lerp(CUT, TAU - CUT, i as f32 / SPOKES as f32);
                    let far = LEAF * r * (1.0 + 0.018 * (a * 5.0).cos() * r);
                    // A shallow bowl; and round where it is cut.
                    let d = Vec2::from_angle(a - FRAC_PI_2);
                    let colour = match () {
                        _ if side < 0.0 => under,
                        _ if r > 0.95 => green.lerp(under, 0.5),
                        _ if i % 4 == 0 => green.lerp(vein, 0.75),
                        _ => green,
                    };
                    corner(&mut m, (d * far).extend(0.07 * r * r + if side < 0.0 { -DEEP } else { 0.0 }), (d * -0.25 * r).extend(1.0).normalize() * side, colour);
                }
            }
            skin(&mut m, first, SPOKES as usize + 1, false, false);
        }
        // Its line runs along its rim and in to the middle.
        let on = |i: u32, r: f32| {
            let a = lerp(CUT, TAU - CUT, i as f32 / SPOKES as f32);
            (Vec2::from_angle(a - FRAC_PI_2) * LEAF * r * (1.0 + 0.018 * (a * 5.0).cos() * r)).extend(0.07 * r * r)
        };
        let edge = [[on(0, 0.06), on(0, 0.4)]].into_iter().chain((0..=SPOKES).map(|i| [on(i, 1.0), on(i, 0.8)]));
        let line = Line::default().along(edge.collect::<Vec<_>>(), hex(GREEN));
        Made(m, line, Paint::SOFT)
    });
    MADE.with(|m| m.draw(rig, place, cam));
}

/// Sweet corn that has gone off all at once.
#[optimize(size)]
pub fn popcorn(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    const PUFFS: [(Vec3, f32); 6] = [
        (vec3(0.0, 0.0, 0.0), 0.13), (vec3(0.12, 0.05, 0.04), 0.10), (vec3(-0.12, 0.03, 0.05), 0.105), (vec3(0.03, 0.13, 0.0), 0.10), (vec3(-0.03, -0.06, 0.11), 0.085), (vec3(0.07, -0.08, 0.05), 0.08),
    ];
    thread_local!(static MADE: Made = Made::new(Mesh::carve(
        &|p| PUFFS.iter().map(|(at, r)| (p - *at).length() - r).fold(9.0, |a, b| smin(a, b, 0.025)),
        Vec3::ZERO, Vec3::ONE, 9, 0.07, &|p, _| hex(0xFFF3D2).lerp(hex(0xF6CF6A), (1.0 - 5.5 * p.length()).clamp(0.0, 1.0) + if p.y < -0.07 { 0.5 } else { 0.0 })), Paint::SOFT));
    MADE.with(|m| m.draw(rig, place, cam));
}

/// A loose sheet, one of those that have been stamped: thin, and a little bent. It looks along +z.
#[optimize(size)]
pub fn sheet(rig: &mut Rig, place: &Affine3A, cam: &Cam) {
    thread_local!(static MADE: Made = {
        // (Its corners are round.)
        const COLS: [(f32, f32); 7] = [(-1.0, 0.62), (-0.90, 1.0), (-0.40, 1.0), (0.0, 1.0), (0.40, 1.0), (0.90, 1.0), (1.0, 0.62)];
        let bent = |x: f32| 0.045 * (x / SHEET.x).powi(2) + 0.02 * x / SHEET.x;
        let at = |i: usize, y: f32| (vec2(COLS[i].0, COLS[i].1 * y) * SHEET).extend(bent(COLS[i].0 * SHEET.x));
        let mut m = Mesh::default();
        for side in [1.0f32, -1.0] {
            let first = m.pos.len();
            for i in 0..2 * COLS.len() {
                let p = at(i / 2, (i % 2) as f32 * 2.0 - 1.0) - Vec3::Z * if side < 0.0 { 0.006 } else { 0.0 };
                corner(&mut m, p, vec3(-0.30 * COLS[i / 2].0, 0.0, 1.0).normalize() * side, shaded(hex(PAPER), if side < 0.0 { 0.9 } else { 1.0 }));
            }
            skin(&mut m, first, 2, false, side < 0.0);
        }
        for (k, (mid, half, colour)) in MARKS.into_iter().enumerate() {
            let first = m.pos.len();
            for i in 0..4 {
                let p = mid + half * vec2((i / 2) as f32 * 2.0 - 1.0, (i % 2) as f32 * 2.0 - 1.0);
                corner(&mut m, p.extend(bent(p.x) + 0.004 + 0.003 * k.saturating_sub(3) as f32), Vec3::Z, hex(colour));
            }
            skin(&mut m, first, 2, false, false);
        }
        let around = (0..COLS.len()).map(|i| (i, -1.0)).chain((0..COLS.len()).rev().map(|i| (i, 1.0)));
        let line = Line::default().along(around.map(|(i, y)| [at(i, y), at(i, 0.0)]).collect::<Vec<_>>(), hex(PAPER));
        Made(m, line, Paint::SOFT)
    });
    MADE.with(|m| m.draw(rig, place, cam));
}

/// For the turntable of acts/show.rs: "desk", "desk:stamp", "desk:leaf", "desk:popcorn", "desk:sheet".
#[optimize(size)]
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let with = with.to_string();
    Box::new(move |rig, cam, t| {
        let turn = Quat::from_rotation_y(t * 0.8);
        let up = |y: f32, size: f32| Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, Vec3::Y * y);
        match &with[..] {
            "stamp" => stamp(rig, &up(0.6, 2.0), cam),
            "leaf" => leaf(rig, &up(1.0, 1.6), cam),
            "popcorn" => popcorn(rig, &up(1.0, 3.0), cam),
            "sheet" => sheet(rig, &up(1.0, 2.0), cam),
            _ => table(rig, &up(0.4, 1.0), cam),
        }
    })
}
