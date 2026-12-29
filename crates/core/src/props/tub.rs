//! A wooden tub. The right way up it stands on the ground, and the duck stands in it and washes; upside down it is a roof over its
//! head; and when its bottom has gone it is a skirt around its hips. All of them have the same staves, the same two hoops and the
//! same round brim.
//!
//! Its own axes: the middle of its foot is the origin, its mouth is up.
//!
//! (`optimize(size)`: everybody who opens the page fetches all of this, and made small it draws as fast.)
use super::line::Line;
use crate::canvas::{put, tone, Canvas, SHADE};
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig, FAR};
use crate::util::{lerp, smooth};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

/// How far from its middle its foot and its brim end, and how high it is (duck units).
#[derive(Clone, Copy)]
pub struct Cut {
    pub foot: f32,
    pub mouth: f32,
    pub high: f32,
    /// Else both its ends are open.
    pub bottom: bool,
}
/// To wash in, and to hide under.
pub const TUB: Cut = Cut { foot: 0.80, mouth: 0.95, high: 0.56, bottom: true };
/// To wear around the hips. Who wears it (or sits in the other one) lays its wings on the brim, `raise` 0.9 and `swing` 0.6: hanging down
/// they would come through the wood as soon as it turns.
pub const SKIRT: Cut = Cut { foot: 0.74, mouth: 0.98, high: 0.46, bottom: false };
/// How thick its wall is.
pub const THICK: f32 = 0.09;
/// So high the water stands in it when it is full. (From where we look, one that is a hand lower is hidden behind the brim.)
pub const WATER: f32 = 0.51;
/// And of a duck that stands in it nothing is drawn that is lower than this (`Rig::above`): a little less, for the water has to hide the
/// edge.
pub const CUT: f32 = WATER - 0.02;

/// The brim is as round as the wall is thick, the edge of the bottom a little sharper.
const BRIM: f32 = THICK * 0.5;
const EDGE: f32 = 0.035;
/// Each stave has two sides.
const STAVES: usize = 16;
/// Every stave is of another tree.
const TREES: [f32; STAVES] = [1.0, 0.95, 1.03, 0.98, 1.04, 0.96, 1.01, 0.94, 1.02, 0.97, 1.04, 0.95, 1.0, 1.03, 0.96, 1.02];
/// Where the hoops are (parts of its height); and once over one of them, from below: up, and out from the wall.
const HOOPS: [f32; 2] = [0.21, 0.70];
const HOOP: [[f32; 2]; 4] = [[-0.034, 0.0], [-0.021, 0.016], [0.021, 0.016], [0.034, 0.0]];
const WOOD: u32 = 0xD9B184;
const BAND: u32 = 0xC99B62;

/// One ring of corners: how far out and how high, which way it faces there (out, up), and how much light gets there.
struct Ring(Vec2, Vec2, f32);

impl Cut {
    /// How far out its wall is, so high.
    fn wall(&self, y: f32) -> f32 {
        lerp(self.foot, self.mouth, ((y - EDGE) / (self.high - BRIM - EDGE)).clamp(0.0, 1.0))
    }
    /// The way its wall faces: out, and a little down.
    fn lean(&self) -> Vec2 {
        vec2(self.high, self.foot - self.mouth).normalize()
    }
    /// Out and up, at a place on a hoop.
    fn hoop(&self, high: f32, [up, out]: [f32; 2]) -> Vec2 {
        let y = high * self.high + up;
        vec2(self.wall(y) + out, y)
    }
    /// The middle of the round brim (0) and that of the round edge at its foot (1); and how round they are.
    fn round(&self, end: usize) -> (Vec2, f32) {
        match (end, self.bottom) {
            (0, _) => (vec2(self.mouth - BRIM, self.high - BRIM), BRIM),
            (_, true) => (vec2(self.foot - EDGE, EDGE), EDGE),
            _ => (vec2(self.foot - BRIM, BRIM), BRIM),
        }
    }
}

pub struct Tub {
    cut: Cut,
    /// What is always seen of it; the rest of its inside; and its bottom from below.
    wood: [Mesh; 3],
    hoops: Mesh,
    seams: Mesh,
    line: RefCell<Line>,
}

impl Tub {
    #[optimize(size)]
    pub fn new(cut: Cut) -> Self {
        let bow = |end: usize, from: f32, to: f32, n: usize, open: [f32; 2]| {
            let (mid, r) = cut.round(end);
            (0..=n).map(move |i| {
                let k = i as f32 / n as f32;
                let d = Vec2::from_angle(lerp(from, to, k) * PI);
                Ring(mid + d * r, d, lerp(open[0], open[1], k))
            }).collect::<Vec<_>>()
        };
        let low = WATER.min(cut.high) - 0.06;
        let deep = |y: f32, open: f32| Ring(vec2(cut.wall(y) - THICK, y), -cut.lean(), open);
        // From its foot up the outside, over the brim, and down inside to a little below the water.
        let mut rings = bow(1, -0.5, -0.06, 2, [0.55, 0.80]);
        rings.extend(bow(0, -0.05, 1.0, 5, [1.0, 0.92]));
        rings.push(deep(low, 0.78));
        let outside = wheel(&rings, 1.7, WOOD);
        let mut rings = vec![deep(low, 0.78)];
        let mut under = Mesh::default();
        if cut.bottom {
            rings.extend([deep(0.10, 0.50), Ring(vec2(cut.foot - THICK - 0.04, 0.06), Vec2::Y, 0.50), Ring(vec2(0.0, 0.06), Vec2::Y, 0.66)]);
            under = wheel(&[Ring(Vec2::ZERO, -Vec2::Y, 0.95), Ring(vec2(cut.foot - EDGE, 0.0), -Vec2::Y, 0.95)], 1.0, WOOD);
        } else {
            rings.push(deep(BRIM, 0.62));
            rings.extend(bow(1, -1.0, -0.5, 2, [0.60, 0.55]));
        }
        let inside = wheel(&rings, 1.0, WOOD);
        let mut hoops = Mesh::default();
        for h in HOOPS {
            let ring = |[up, out]: [f32; 2], face: Vec2, open: f32| Ring(cut.hoop(h, [up, out]), face, open);
            hoops.append(&wheel(&[
                ring(HOOP[0], vec2(0.35, -1.0), 0.62), ring(HOOP[1], vec2(1.0, -0.45), 0.85), ring(HOOP[2], vec2(1.0, 0.45), 1.0), ring(HOOP[3], vec2(0.35, 1.0), 0.95),
            ], 1.0, BAND));
        }
        let line = Line::default().along(vec![[Vec3::ZERO; 2]; ONCE], hex(WOOD)).along(vec![[Vec3::ZERO; 2]; 2 * STAVES], hex(WOOD));
        Tub { cut, wood: [outside, inside, under], hoops, seams: seams(&cut), line: RefCell::new(line) }
    }

    /// `place`: from its own axes to the stage. `full`: with water in it, or the duck, one does not see down to its bottom.
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, place: &Affine3A, full: bool, cam: &Cam) {
        let paint = Paint { gloss: 1, ..Paint::GENTLE };
        let eye = place.inverse().transform_point3(cam.ahead() * -FAR);
        for (m, _) in self.wood.iter().zip(self.seen(eye, full)).filter(|(_, seen)| *seen) {
            rig.add(m, place, paint.clone(), cam);
        }
        rig.add(&self.seams, place, Paint::GENTLE, cam);
        rig.add(&self.hoops, place, paint, cam);
        let mut line = self.line.borrow_mut();
        self.ends(eye, &mut line.edge);
        line.draw(rig, place, Vec3::ONE, cam);
    }

    /// Which pieces of its wood an eye sees (in its own axes).
    fn seen(&self, eye: Vec3, full: bool) -> [bool; 3] {
        let c = &self.cut;
        // Over the near brim it sees so far down the opposite wall.
        let deep = (eye.y - c.high) / (vec2(eye.x, eye.z).length() - c.mouth).max(0.1) * 2.0 * c.mouth;
        [true, !full && deep > 0.08 || !c.bottom && eye.y < 0.0, c.bottom && eye.y < 0.0]
    }

    /// Where it ends for an eye (in its own axes): first once around all of it, then around the end that is turned to that eye. Always as
    /// many places, each with one further in.
    #[optimize(size)]
    fn ends(&self, eye: Vec3, to: &mut [[Vec3; 2]]) {
        let c = &self.cut;
        let flat = vec2(eye.x, eye.z);
        // From outside the wall is seen as far as this to both sides of where the eye is.
        let rise = (c.mouth - c.foot) / (c.high - BRIM - EDGE);
        let (ahead, half) = (flat.to_angle(), ((c.foot + rise * (eye.y - EDGE)) / flat.length().max(1e-3)).clamp(-1.0, 1.0).acos());
        // It has corners, and is a little less wide between them.
        let step = PI / STAVES as f32;
        let on = |a: f32, q: Vec2| {
            let d = Vec2::from_angle(a) * (0.5 * step).cos() / (a.rem_euclid(step) - 0.5 * step).cos();
            vec3(d.x * q.x, q.y, d.y * q.x)
        };
        // Both its ends are round: there the line runs where the wood turns away from the eye. (Out and up, from the middle of that round.)
        let turns = |a: f32, end: usize, side: f32| {
            let from = vec2(Vec2::from_angle(a).dot(flat), eye.y) - c.round(end).0;
            vec2(from.y, -from.x).normalize_or(Vec2::Y) * side
        };
        let round = |a: f32, end: usize, out: Vec2| {
            let (mid, r) = c.round(end);
            on(a, mid + out * r)
        };
        // An end that is turned to the eye ends all of it with its far half, one that is turned away with its near half.
        let open = [eye.y > c.round(0).0.y, eye.y < c.round(1).0.y];
        let half_of = |end: usize, row: &mut Vec<Vec3>| {
            let side = if (end == 0) == open[end] { 1.0 } else { -1.0 };
            let (from, to) = if open[end] { (ahead + half, ahead - half + TAU) } else { (ahead - half, ahead + half) };
            // From the wall on one side past all corners to the wall on the other, and close to those one place more.
            let first = ((from + 0.05) / step).ceil() as i32;
            let corners = (first..).map(|k| k as f32 * step).take_while(|a| *a < to - 0.05);
            let places = [from, from + 0.025].into_iter().chain(corners).chain([to - 0.025, to]).map(|a| (a, turns(a, end, side)));
            let all: Vec<(f32, Vec2)> = std::iter::once((from, c.lean())).chain(places).chain([(to, c.lean())]).collect();
            for (i, (a, out)) in all.iter().enumerate() {
                row.push(round(*a, end, *out));
                // Where it turns from up to sideways it does that all at once: then it goes round the edge there.
                if let Some((b, next)) = all.get(i + 1).filter(|n| n.1.dot(*out) < 0.9) {
                    row.push(round((a + b) * 0.5, end, (*out + *next).normalize_or(*out)));
                }
            }
        };
        // The foot from the left to the right, or the other way round if that is its far half; up over the hoops; the mouth back; and down.
        let (once, along) = to.split_at_mut(ONCE);
        let mut last = Vec3::ZERO;
        let mut row: Vec<Vec3> = Vec::with_capacity(ONCE);
        for end in [1, 0] {
            let first = row.len();
            half_of(end, &mut row);
            if open[end] == (end == 1) {
                row[first..].reverse();
            }
            let a = if end == 1 { ahead + half } else { ahead - half };
            row.extend((0..4 * HOOPS.len()).map(|k| if end == 1 { k } else { 4 * HOOPS.len() - 1 - k }).map(|k| on(a, c.hoop(HOOPS[k / 4], HOOP[k % 4]))));
        }
        let mut way = row.into_iter();
        for e in once {
            last = way.next().unwrap_or(last);
            *e = [last, Vec3::Y * 0.5 * c.high];
        }
        for (i, e) in along.iter_mut().enumerate() {
            let (end, up) = if open[0] { (0, 1.0) } else { (1, -1.0) };
            let a = i as f32 * step;
            let p = round(a, end, turns(a, end, -up));
            // (Neither is turned to it: then there is no such line.)
            *e = if open[end] { [p, p - Vec3::Y * 0.1 * up] } else { [Vec3::Y * 0.5 * c.high; 2] };
        }
    }
}
/// So many places at most has the line that goes once around: half of the corners of each end and one more, six at both their sides, and
/// twice over the hoops.
const ONCE: usize = 2 * (STAVES + 1) + 24 + 8 * HOOPS.len();

/// Turned on a wheel, one stave beside the other. `round`: how much rounder than the whole each stave is (1: no more than that).
#[optimize(size)]
fn wheel(rings: &[Ring], round: f32, colour: u32) -> Mesh {
    let mut m = Mesh::default();
    for Ring(at, out, open) in rings {
        for (k, tree) in TREES.iter().enumerate() {
            for side in [0.0, 0.5, 1.0] {
                let turn = |by: f32| Vec2::from_angle((k as f32 + 0.5 + by) / STAVES as f32 * TAU);
                let (a, n) = (turn(side - 0.5), turn((side - 0.5) * round));
                m.pos.push(vec3(a.x * at.x, at.y, a.y * at.x));
                m.nrm.push(vec3(n.x * out.x, out.y, n.y * out.x).normalize_or(Vec3::Y));
                // (Hoops go all the way round, and so does its bottom.)
                m.col.push(shaded(hex(colour) * if colour == WOOD && out.y.abs() < 0.99 { *tree } else { 1.0 }, *open));
            }
        }
    }
    let n = 3 * STAVES as u32;
    for i in 0..rings.len() as u32 - 1 {
        for k in (0..n).filter(|k| k % 3 < 2) {
            let (a, b) = (i * n + k, i * n + k + 1);
            m.idx.extend([a, a + n, b + n, a, b + n, b]);
        }
    }
    m
}

/// Dark joints between the staves, outside and as far down inside as one sees.
#[optimize(size)]
fn seams(cut: &Cut) -> Mesh {
    let mut m = Mesh::default();
    let (dark, low) = (hex(0xA87A48), WATER.min(cut.high) - 0.06);
    for k in 0..STAVES {
        let a = Vec2::from_angle(k as f32 / STAVES as f32 * TAU);
        let (out, along) = (vec3(a.x, 0.0, a.y), vec3(-a.y, 0.0, a.x));
        let rows = [(cut.foot, EDGE, 1.0), (cut.mouth, cut.high - BRIM, 1.0), (cut.mouth - THICK, cut.high - BRIM, -1.0), (cut.wall(low) - THICK, low, -1.0)];
        let first = m.pos.len() as u32;
        for (r, y, side) in rows {
            for s in [-1.0, 1.0] {
                m.pos.push(out * (r + 0.002 * side) + Vec3::Y * y + along * 0.0045 * s);
                m.nrm.push(out * side);
                m.col.push(dark);
            }
        }
        for q in [first, first + 4] {
            m.idx.extend([q, q + 2, q + 3, q, q + 3, q + 1]);
        }
    }
    m
}

/// The water in it, so high (duck units; `WATER` is full).
#[optimize(size)]
pub fn water(rig: &mut Rig, place: &Affine3A, cut: &Cut, high: f32, cam: &Cam) {
    thread_local!(static DISC: Mesh = {
        let rings = [(0.0, 0xBCDFE8u32), (0.55, 0xC3E3EA), (0.90, 0xCFE9EE), (1.0, 0xEAF6F9)];
        let mut m = Mesh::default();
        for (r, colour) in rings {
            for k in 0..32 {
                let a = Vec2::from_angle(k as f32 / 32.0 * TAU);
                m.pos.push(vec3(a.x * r, 0.0, a.y * r));
                m.nrm.push(Vec3::Y);
                m.col.push(hex(colour));
            }
        }
        for i in 0..3 {
            for k in 0..32 {
                let (a, b) = (i * 32 + k, i * 32 + (k + 1) % 32);
                m.idx.extend([a, b + 32, a + 32, a, b, b + 32]);
            }
        }
        m
    });
    let r = cut.wall(high) - THICK + 0.01;
    DISC.with(|m| rig.add(m, &(*place * Affine3A::from_scale_rotation_translation(vec3(r, 1.0, r), glam::Quat::IDENTITY, Vec3::Y * high)), Paint { gloss: 1, ..Paint::GENTLE }, cam));
}

/// What it keeps from the ground that it stands on (`Act::behind`): soft, and darker right under it. `at`: the middle of its foot, on the
/// stage; `wide`: half its width there; `much`: 1, and less the higher it is above the ground.
#[optimize(size)]
pub fn shade(c: &mut Canvas, cam: &Cam, at: Vec3, wide: f32, much: f32) {
    // (As soon as anything lies behind the duck, all of that layer is looked through for every picture. So not for something nobody sees.)
    if much < 0.01 {
        return;
    }
    let (mid, r) = (cam.at(vec3(at.x, 0.0, at.z + 0.06)), vec2(1.22, 0.25) * wide * cam.unit);
    // (Only where it is: a square around it would be five times as much.)
    let [low, high] = [-1.35, 1.35].map(|k| (mid + r * k).max(Vec2::ZERO).ceil().as_uvec2());
    let (w, x1, y1) = (c.w, c.w.min(high.x as usize), c.h.min(high.y as usize));
    let (px, warm) = (c.on([low.x as usize, low.y as usize, x1, y1]), tone(SHADE));
    for y in low.y as usize..y1 {
        for x in low.x as usize..x1 {
            let d = ((vec2(x as f32 + 0.5, y as f32 + 0.5) - mid) / r).length();
            if d < 1.35 {
                put(&mut px[y * w + x], warm * (0.36 * much * smooth(1.35, 0.55, d)));
            }
        }
    }
}

/// For the turntable of acts/show.rs: "tub", "tub:empty", "tub:lid", "tub:skirt", "tub:tumbles".
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let (tub, with) = (Tub::new(if with == "skirt" { SKIRT } else { TUB }), with.to_string());
    Box::new(move |rig, cam, t| {
        let turn = Affine3A::from_rotation_y(t * 0.8);
        match &with[..] {
            "lid" => tub.draw(rig, &(Affine3A::from_translation(Vec3::Y * 0.9) * Affine3A::from_rotation_x(PI) * turn), false, cam),
            "tumbles" => tub.draw(rig, &(Affine3A::from_translation(Vec3::Y * 1.2) * Affine3A::from_rotation_x(t * 0.8) * Affine3A::from_rotation_z(0.4) * turn * Affine3A::from_translation(Vec3::Y * -0.28)), false, cam),
            "" => {
                tub.draw(rig, &turn, true, cam);
                water(rig, &turn, &TUB, WATER, cam);
            }
            _ => tub.draw(rig, &turn, false, cam),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::TILT;
    use crate::soft::Soft;
    use glam::Quat;

    /// It alone, 100 pixels a unit. (Always on the same stage: to make one takes much longer than to draw this.)
    fn picture(draw: &dyn Fn(&mut Rig, &Cam)) -> Vec<[u8; 4]> {
        thread_local!(static STAGE: RefCell<(Rig, Raster)> = RefCell::new((Rig::new(), Raster::new(300, 300))));
        let (cam, pose, mut px) = (Cam::new(150.0, 230.0, 100.0, TILT), Pose::default(), vec![[0; 4]; 300 * 300]);
        STAGE.with_borrow_mut(|(rig, raster)| {
            rig.bend(&pose, &Soft::default(), &cam);
            draw(rig, &cam);
            rig.draw(raster, &mut px, &pose, false, cam.unit);
        });
        px
    }
    fn differ(a: &[[u8; 4]], b: &[[u8; 4]]) -> usize {
        a.iter().zip(b).filter(|(a, b)| (0..4).any(|c| a[c].abs_diff(b[c]) > 2)).count()
    }

    /// What `draw` leaves out nobody could have seen.
    #[test]
    fn only_what_nobody_sees_is_left_out() {
        for cut in [TUB, SKIRT] {
            let tub = Tub::new(cut);
            // As it is, and with all of its wood.
            let less = |place: &Affine3A, full: bool| [false, true].map(|all| picture(&|r, c| {
                tub.draw(r, place, full, c);
                if full {
                    water(r, place, &cut, WATER.min(cut.high - 0.05), c);
                }
                for m in tub.wood.iter().filter(|m| all && !m.pos.is_empty()) {
                    r.add(m, place, Paint { gloss: 1, ..Paint::GENTLE }, c);
                }
            }));
            for i in 0..24 {
                let turn = Affine3A::from_rotation_y(i as f32);
                let [as_is, all] = less(&turn, cut.bottom);
                assert!(differ(&as_is, &all) < 3, "full of water, {i}: {}", differ(&as_is, &all));
                let tumbles = Affine3A::from_translation(Vec3::Y * (1.1 + 0.8 * (i as f32 * 0.7).sin())) * Affine3A::from_rotation_x(PI + 0.6 * (i as f32 * 0.9).sin()) * Affine3A::from_rotation_z(0.3 * (i as f32 * 1.3).sin()) * turn;
                let [as_is, all] = less(&tumbles, false);
                assert!(differ(&as_is, &all) < 3, "upside down, {i}: {}", differ(&as_is, &all));
            }
        }
    }

    /// The line goes around it wherever one looks from, and never has more or fewer corners.
    #[test]
    fn its_line_is_at_its_ends() {
        for cut in [TUB, SKIRT] {
            let tub = Tub::new(cut);
            let mut line = tub.line.borrow_mut();
            for i in 0..400 {
                // From everywhere, and from straight above and below.
                let (a, up) = (i as f32 * 2.4, [1.0, -1.0].get(i).copied().unwrap_or((i as f32 * 0.37).sin()));
                let eye = (Vec2::from_angle(a) * (1.0f32 - up * up).sqrt() * FAR, up * FAR);
                let eye = vec3(eye.0.x, eye.1, eye.0.y);
                line.edge.fill([Vec3::NAN; 2]);
                tub.ends(eye, &mut line.edge);
                assert!(line.edge.iter().flatten().all(|p| p.is_finite()), "from {eye}");
                // Every place of it is on the wood, and seen along the line there the wood turns away.
                for [p, _] in line.edge.iter().filter(|e| e[0] != e[1]) {
                    let out = vec2(p.x, p.z).length();
                    let high = p.y;
                    assert!(high > -0.001 && high < cut.high + 0.001, "from {eye}: {p}");
                    assert!(out < cut.wall(high) + 0.03 && out > cut.wall(high) - THICK - 0.03, "from {eye}: {p} is not on its wall");
                }
                // No corner of the whole tub is outside of it: along each way across the line reaches as far as the wood does.
                let (look, m) = (eye.normalize(), &tub.wood[0]);
                let side = look.any_orthonormal_vector();
                for k in 0..12 {
                    let way = Quat::from_axis_angle(look, k as f32 / 12.0 * TAU) * side;
                    let far = |p: &Vec3| {
                        // As the eye sees it: what is nearer is larger.
                        let near = FAR / (FAR - (*p - Vec3::Y * 0.5 * cut.high).dot(look));
                        (*p - Vec3::Y * 0.5 * cut.high).dot(way) * near
                    };
                    let wood = m.pos.iter().chain(&tub.hoops.pos).map(far).fold(f32::MIN, f32::max);
                    let line = line.edge.iter().map(|e| far(&e[0])).fold(f32::MIN, f32::max);
                    assert!((wood - line).abs() < 0.016, "from {eye}, along {way}: the wood reaches to {wood:.3}, its line to {line:.3}");
                }
            }
        }
    }

    /// Soft: it comes out of nothing, and it is drawn nowhere else.
    #[test]
    fn its_shadow_has_no_edge() {
        let cam = Cam::new(150.0, 230.0, 100.0, TILT);
        let mut c = Canvas::new(300, 300);
        shade(&mut c, &cam, Vec3::ZERO, TUB.foot, 1.0);
        let a = |x: usize, y: usize| c.px[y * 300 + x][3] as i32;
        let most = (0..90000).map(|i| c.px[i][3]).max().unwrap_or(0);
        assert!((80..110).contains(&most), "{most}");
        for y in 1..300 {
            for x in 1..300 {
                assert!((a(x, y) - a(x - 1, y)).abs() < 5 && (a(x, y) - a(x, y - 1)).abs() < 16, "an edge at {x}, {y}");
            }
        }
        let [x0, y0, x1, y1] = c.drawn().part;
        assert!((x1 - x0) * (y1 - y0) < 16000, "{:?}", c.drawn().part);
        // Beside the picture nothing happens.
        shade(&mut c, &cam, vec3(-9.0, 0.0, 0.0), TUB.foot, 1.0);
        shade(&mut c, &cam, vec3(9.0, 0.0, 0.0), TUB.foot, 1.0);
    }
}
