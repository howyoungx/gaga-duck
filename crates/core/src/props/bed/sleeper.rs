//! The duck in its bed: how it lies there, what of it looks out, and its near wing on the quilt.
//!
//! Quilt, pillow and nightcap fit themselves to the shapes of look.rs. Only the numbers up here were found by eye. After a
//! change of the duck: `studio bed zoom=2.5 with="asleep night"`, and look at, in this order:
//! 1. The face. `HEAD` turns it, `CRANE` shifts it on the neck: both eyes and all of the beak are seen, the far cheek
//!    is a little higher, the near one sinks into the pillow, and the chin rests just above the turned-down head of the quilt.
//! 2. The body. `HIPS` (z) sinks it into the mattress until its belly is about as high as its chin.
//! 3. The wing. `ROOT` and `TIP` say where on the quilt it begins and ends: the shoulder hides between cheek and quilt,
//!    the feathers hang over the hem. `SIZE` and `FLAT` until it looks like the one it has while standing.
use super::light::Tri;
use super::slow::pause;
use super::{place, quilt, yaw, Thing, TOP};
use crate::face::{Eye, Face};
use crate::look;
use crate::mesh::{normals, Mesh};
use crate::pose::{Foot, Pose, Wing};
use crate::rig::{Hook, Part, Rig};
use crate::shape::wrap;
use crate::util::smooth;
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

/// The sleeper's long axis above the floor, and the height on the duck that lies over the bed's middle.
const AXIS: f32 = TOP + 0.30;
const PIVOT: f32 = 0.765;
/// Nod (+ up), turn (+ to our right), tilt; and how the head sits on the neck, in the duck's axes: sideways, up, forward.
const HEAD: Vec3 = Vec3::new(-0.80, -0.50, -0.10);
const CRANE: Vec3 = Vec3::new(0.05, 0.36, 0.24);
/// The trunk in the duck's axes: z towards its back is down into the mattress.
const HIPS: Vec3 = Vec3::new(0.0, -0.08, -0.18);
/// The wing on the quilt: where its shoulder and its tip lie (across the cloth; from the fold down towards the feet).
const ROOT: Vec2 = Vec2::new(-0.62, 0.08);
const TIP: Vec2 = Vec2::new(-0.38, 0.46);
/// Before it is out it goes round the fold and hangs down behind that: so far from the fold, and above the sheet.
const BEHIND: [(f32, f32); 7] = [(0.03, 0.155), (-0.02, 0.125), (-0.055, 0.085), (-0.065, 0.03), (-0.06, -0.10), (-0.05, -0.35), (-0.05, -0.80)];
/// Its size against the one it stands with; how much of its thickness is left; how far it lies above the cloth.
const SIZE: f32 = 1.28;
const FLAT: f32 = 0.55;
const LIFT: f32 = 0.045;

/// Asleep on its back, propped up on the pillow, the face turned to us. Its body lies deep in the mattress and longer
/// than it is: the quilt hides that, and the face shows better.
pub fn lying() -> Pose {
    let mut p = Pose { yaw: yaw(), pitch: FRAC_PI_2, pivot: PIVOT, at: Vec2::new(0.0, AXIS - PIVOT), hips: HIPS, head: HEAD, crane: CRANE, life: 0.0, curious: 0.0, ..Pose::default() };
    for (i, f) in p.foot.iter_mut().enumerate() {
        *f = Foot { at: Vec3::new(0.05 * (1.0 - 2.0 * i as f32), -0.02, -0.22), yaw: 0.25, pitch: 0.0 };
    }
    p.wing = [Wing { raise: 0.1, swing: -0.2, twist: 0.0 }, Wing { raise: 0.55, swing: 0.9, twist: 0.0 }];
    p.face = Face { smile: 0.75, blush: 1.0, ..Face::both(Eye::ASLEEP) };
    p
}

/// The duck in a pose, coarsely, in the bed's axes: for shade (`head`: all of it), and for what lies on its body.
pub async fn rough(pose: &Pose, head: bool) -> Vec<Tri> {
    let back = place().inverse();
    let mut o = Vec::new();
    let mut add = |f: &dyn Fn(Vec3) -> f32, g: &look::Grid, n: usize, to: &dyn Fn(Vec3) -> Vec3| {
        let m = wrap(f, g.center, g.stretch, n, 1);
        let p: Vec<Vec3> = m.pos.iter().map(|p| back.transform_point3(to(*p))).collect();
        let low = look::NECK.y + 0.02;
        o.extend(m.idx.chunks_exact(3).filter(|k| head || k.iter().all(|i| m.pos[*i as usize].y < low)).map(|k| [p[k[0] as usize], p[k[1] as usize], p[k[2] as usize]]));
    };
    add(&look::skin, &look::GRIDS[0], if head { 13 } else { 18 }, &|p| Rig::place(pose, p));
    for i in 0..2 {
        pause().await;
        let m = 1.0 - 2.0 * i as f32;
        let flip = Vec3::new(m, 1.0, 1.0);
        if head && i == 0 {
            let w = pose.wing[i];
            let turn = Quat::from_euler(EulerRot::ZXY, w.raise * m, -w.swing, w.twist * m);
            // Low enough to go with the body, whatever the neck does.
            let low = Vec3::Y * 0.3;
            let down = Rig::place(pose, look::SHOULDER * flip - low) - Rig::place(pose, look::SHOULDER * flip - low * 2.0);
            add(&look::wing, &look::GRIDS[3], 5, &|p| Rig::place(pose, look::SHOULDER * flip + turn * (p * flip - look::SHOULDER * flip) - low) + down);
        }
        let f = pose.foot[i];
        let turn = Quat::from_euler(EulerRot::YXZ, f.yaw * m, -f.pitch, 0.0);
        let still = Pose { hips: Vec3::ZERO, ..*pose };
        add(&look::foot, &look::GRIDS[5], 6, &|p| Rig::place(&still, look::ANKLE * flip + f.at + turn * (p * flip - look::ANKLE * flip)));
    }
    o
}

/// How much of the duck there is to be seen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Out {
    /// Its head.
    Head,
    /// And the near wing, on the quilt.
    Wing,
    /// And both its wings: they are out.
    Arms,
    /// Its head from all around: it turns away.
    Round,
    /// The back of its head. Its beak is on the other side then, and would come through the folds of its neck.
    Back,
    /// All of it: the quilt is not up. (But not its feet: as we look at it, they would be at its chin.)
    All,
}

/// The triangles of the duck that are drawn in bed. What lies under the quilt, in the mattress or in the cap is not: it
/// can never come through. `chest`: somebody pulls at it, and that may come out from under the hem.
pub fn seen(rig: &Rig, out: Out, chest: bool) -> Rc<[u32]> {
    let (mut o, mut base) = (Vec::new(), 0);
    let bare = out == Out::All;
    let round = bare || matches!(out, Out::Round | Out::Back);
    // Pulled at, a little more of it may show, at the brim of its cap and at the hem; there also when it turns its head.
    let more = |so: bool| so as u8 as f32;
    let (cap, low) = (rig.hook_rest(Hook::Crown).y - 0.22 + 0.07 * more(chest), look::NECK.y - 0.02 - 0.26 * more(round || chest));
    for part in [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR, Part::Tuft] {
        let m = rig.flesh(part);
        for (k, t) in m.idx.chunks_exact(3).enumerate() {
            let p = (m.pos[t[0] as usize] + m.pos[t[1] as usize] + m.pos[t[2] as usize]) / 3.0;
            let show = match part {
                Part::Skin => (p.z > -0.40 || round && p.y > look::NECK.y) && (bare || p.y > low) && p.y < cap,
                Part::BeakTop | Part::BeakLow => out != Out::Back,
                Part::WingL => bare || out == Out::Arms,
                Part::WingR => out != Out::Head,
                Part::FootL | Part::FootR | Part::Tuft => false,
            };
            if show { o.push(base + k as u32) }
        }
        base += m.idx.len() as u32 / 3;
    }
    o.into()
}

/// From the duck's axes at rest to the stage, for what goes with the flesh around the height `y`.
pub fn affine(pose: &Pose, y: f32) -> Affine3A {
    let o = Vec3::new(0.0, y, 0.0);
    let at = |p: Vec3| Rig::place(pose, p);
    let c = at(o);
    let e = 0.1;
    let m = Mat3::from_cols((at(o + Vec3::X * e) - c) / e, (at(o + Vec3::Y * e) - c) / e, (at(o + Vec3::Z * e) - c) / e);
    Affine3A::from_mat3_translation(m, c - m * o)
}

/// How deep the wing sinks into the quilt it lies on, at a place across the cloth and so far from the fold.
pub fn press(x: f32, far: f32) -> f32 {
    let t = ((far - ROOT.y) / (TIP.y - ROOT.y)).clamp(0.0, 1.0);
    let mid = ROOT.x + (TIP.x - ROOT.x) * t;
    0.034 * (-((x - mid) / 0.17).powi(2)).exp() * crate::util::smooth(-0.12, 0.08, far) * crate::util::smooth(TIP.y + 0.16, TIP.y, far)
}

/// The near wing, laid over the turned-down head of the quilt; `under`: how much of it is not out yet. `m`: that wing at
/// rest, and `tip`: where it ends then.
pub fn draped(m: &Mesh, tip: Vec3, sheet: &quilt::Sheet, under: f32) -> Thing {
    let root = look::SHOULDER * Vec3::new(-1.0, 1.0, 1.0);
    // Its own axes: out of its broad side, along to the tip, and across, towards its rear edge.
    let face = m.nrm.iter().filter(|n| n.x < -0.5).sum::<Vec3>().normalize();
    let tip = tip - root;
    let along = (tip - face * tip.dot(face)).normalize();
    let across = along.cross(face);
    // The line it lies on, over the fold and down onto the patchwork. A wing is stiffer than cloth: bumps are evened out.
    const N: usize = 20;
    let mut line: Vec<(Vec3, Vec3)> = (0..=N).map(|k| {
        let p = ROOT.lerp(TIP, k as f32 / N as f32 * 1.35);
        sheet.over_cuff(p.x, p.y)
    }).collect();
    for _ in 0..12 {
        let l = line.clone();
        for k in 1..N { line[k] = ((l[k - 1].0 + l[k].0 * 2.0 + l[k + 1].0) * 0.25, l[k - 1].1 + l[k].1 * 2.0 + l[k + 1].1) }
    }
    let mut way = vec![0.0f32];
    for k in 0..N { way.push(way[k] + line[k].0.distance(line[k + 1].0)) }
    let on = |s: f32| {
        let k = way.iter().rposition(|w| *w <= s).unwrap_or(0).min(N - 1);
        let t = (s - way[k]) / (way[k + 1] - way[k]);
        // Between two places the direction changes evenly; before the first and after the last it stays.
        let d = |k: usize| (line[(k + 1).min(N)].0 - line[k.saturating_sub(1)].0).normalize();
        let u = t.clamp(0.0, 1.0);
        let dir = d(k).lerp(d(k + 1), u).normalize();
        let out = line[k].1.lerp(line[k + 1].1, u);
        (line[k].0.lerp(line[k + 1].0, u) + dir * (s - way[k] - (way[k + 1] - way[k]) * u), dir, (out - dir * dir.dot(out)).normalize())
    };
    // Behind the fold, from there backwards.
    let mut rear = vec![line[0].0];
    rear.extend(BEHIND.iter().map(|(far, high)| { let (p, out) = sheet.on(ROOT.x + (far - ROOT.y) * 0.4, *far); p + out * *high }));
    let side = line[0].1.cross(line[1].0 - line[0].0).normalize();
    let bent = |s: f32| {
        let (mut k, mut left) = (0, -s);
        while k + 2 < rear.len() && left > rear[k].distance(rear[k + 1]) { left -= rear[k].distance(rear[k + 1]); k += 1 }
        let d = |k: usize| (rear[k.saturating_sub(1)] - rear[(k + 1).min(rear.len() - 1)]).normalize();
        let long = rear[k].distance(rear[k + 1]);
        let dir = d(k).lerp(d(k + 1), (left / long).min(1.0)).normalize();
        (rear[k] + (rear[k + 1] - rear[k]) * (left / long), dir, dir.cross(side).normalize())
    };
    let (back, bends) = (under * (tip.dot(along) * SIZE + 0.24), smooth(0.0, 0.25, under));
    let pos: Vec<Vec3> = m.pos.iter().map(|p| {
        let q = *p - root;
        let s = q.dot(along) * SIZE - back;
        let (mut b, mut d, mut up) = on(s);
        if bends > 0.0 && s < 0.0 {
            let o = bent(s);
            (b, d, up) = (b.lerp(o.0, bends), d.lerp(o.1, bends).normalize(), up.lerp(o.2, bends).normalize());
        }
        b + d.cross(up) * (q.dot(across) * SIZE) + up * (q.dot(face) * SIZE * FLAT + LIFT)
    }).collect();
    let nrm = normals(&pos, &m.idx);
    let dye = m.pos.iter().zip(&m.nrm).map(|(p, n)| look::wing_colour(*p, *n)).collect();
    let mut t = Thing::new(Mesh { col: vec![], uv: vec![], pos, nrm, idx: m.idx.clone() }, dye);
    t.flesh = true;
    t.called("wing")
}

/// Fingers draw at the near wing where it lies: the spot they hold goes `by`, its tip further, and its shoulder stays.
pub fn tugged(rig: &Rig, wing: &mut Mesh, spot: Vec3, by: Vec3) {
    let root = look::SHOULDER * Vec3::new(-1.0, 1.0, 1.0);
    let tip = rig.hook_rest(Hook::WingR) - root;
    let far = |p: Vec3| ((p - root).dot(tip) / tip.length_squared()).max(0.0);
    // (Near its shoulder it is stiff.)
    let by = by / far(spot).max(0.6);
    for (p, rest) in wing.pos.iter_mut().zip(&rig.flesh(Part::WingR).pos) { *p += by * far(*rest) }
    wing.nrm = normals(&wing.pos, &wing.idx);
}
