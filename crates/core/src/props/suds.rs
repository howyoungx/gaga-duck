//! What a bath needs besides its tub (tub.rs) and its foam (foam.rs): a sponge; a tubful of water that has left the tub in one piece; and
//! rings on the water that is still in it.
use super::line::{self, Line};
use crate::light;
use crate::mesh::Mesh;
use crate::raster::hex;
use crate::rig::{Cam, Paint, Rig};
use crate::util::lerp;
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::TAU;

/// Half as wide, as high and as deep as the sponge is.
pub const SPONGE: Vec3 = Vec3::new(0.17, 0.11, 0.08);
const YELLOW: u32 = 0xFFD98A;
const PORES: u32 = 0xE3B25C;

/// Yellow, with pores. `place`: its middle, its broad side to us; `pressed`: 0 as it is, 1 flat.
#[optimize(size)]
pub fn sponge(rig: &mut Rig, place: &Affine3A, pressed: f32, cam: &Cam) {
    thread_local!(static ALL: (Mesh, Mesh, Line) = {
        let block = |p: Vec3| {
            let q = p.abs() - (SPONGE - 0.045);
            // It is not quite even, or it would be a brick.
            q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - 0.045 + 0.005 * (31.0 * p.x + 1.0).sin() * (27.0 * p.y).cos()
        };
        let body = Mesh::carve(&block, Vec3::ZERO, SPONGE, 6, 0.05, &|_, _| hex(YELLOW));
        let mut pores = Mesh::default();
        for (x, y, r) in [(-0.105, 0.040, 0.021), (-0.045, -0.030, 0.026), (0.020, 0.050, 0.019), (0.065, -0.020, 0.022), (0.115, 0.045, 0.016), (-0.115, -0.045, 0.014), (0.010, -0.070, 0.013), (0.120, -0.055, 0.013)] {
            let first = pores.pos.len() as u32;
            for k in 0..11 {
                let a = Vec2::from_angle((k as f32 - 1.0) / 10.0 * TAU) * if k == 0 { 0.0 } else { r };
                pores.pos.push(vec3(x + a.x, y + 0.8 * a.y, SPONGE.z + 0.003));
                pores.nrm.push(Vec3::Z);
                pores.col.push(hex(PORES));
            }
            pores.idx.extend((0..10).flat_map(|k| [first, first + 1 + k, first + 1 + (k + 1) % 10]));
        }
        let line = Line::around(&[&body]);
        (body, pores, line)
    });
    let flat = vec3(lerp(1.0, 1.24, pressed), lerp(1.0, 0.55, pressed), lerp(1.0, 1.12, pressed));
    let place = *place * Affine3A::from_scale(flat);
    ALL.with(|(body, pores, line)| {
        rig.add(body, &place, Paint::GENTLE, cam);
        rig.add(pores, &place, Paint::GENTLE, cam);
        line.draw(rig, &place, Vec3::ONE, cam);
    });
}

/// All the water of a tub, in the air, in one piece. It trembles like jelly.
#[derive(Clone, Copy, Debug)]
pub struct Lump {
    pub at: Vec3,
    /// Half as wide and half as high as it is.
    pub half: Vec2,
    /// Seconds: how it trembles goes by that; and how much it does (1: as usual).
    pub t: f32,
    pub wild: f32,
}

/// Where the corners of its rings are, from its middle to its edge; and the colour there.
const RINGS: [(f32, u32); 4] = [(0.45, 0xB9DDE7), (0.78, 0xC0E2EA), (0.94, 0xCFE9EE), (1.0, 0xDDF1F4)];
const ROUND: usize = 36;

#[optimize(size)]
pub fn lump(rig: &mut Rig, l: &Lump, cam: &Cam) {
    thread_local!(static DRAWN: RefCell<[Mesh; 3]> = RefCell::default());
    let (us, up) = (-cam.ahead(), (-cam.ahead()).cross(Vec3::X));
    let deep = l.half.min_element();
    // How far out it goes that way: it is round only at rest.
    let out = |a: f32| 1.0 + l.wild * (0.050 * (3.0 * a + 5.1 * l.t).sin() + 0.040 * (2.0 * a - 7.3 * l.t + 1.0).sin() + 0.018 * (5.0 * a + 9.7 * l.t).sin());
    let at = |a: f32, far: f32| {
        let q = Vec2::from_angle(a) * far * out(a) * l.half;
        l.at + Vec3::X * q.x + up * q.y + us * (1.0 - far * far).max(0.0).sqrt() * deep
    };
    let turn = |k: usize| k as f32 / ROUND as f32 * TAU;
    DRAWN.with_borrow_mut(|[body, rim, glints]| {
        for m in [&mut *body, &mut *rim, &mut *glints] {
            (m.pos.clear(), m.nrm.clear(), m.col.clear(), m.idx.clear());
        }
        (body.pos.push(l.at + us * deep), body.nrm.push(us), body.col.push(hex(RINGS[0].1)));
        for (far, colour) in RINGS {
            for k in 0..ROUND {
                let d = Vec2::from_angle(turn(k)) * far / l.half;
                body.pos.push(at(turn(k), far));
                body.nrm.push((Vec3::X * d.x + up * d.y + us * (1.0 - far * far).max(0.0).sqrt() / deep).normalize_or(us));
                body.col.push(hex(colour));
            }
        }
        let n = ROUND as u32;
        for k in 0..n {
            let l = (k + 1) % n;
            body.idx.extend([0, 1 + k, 1 + l]);
            for ring in 0..RINGS.len() as u32 - 1 {
                let (a, c) = (1 + ring * n + k, 1 + ring * n + l);
                body.idx.extend([a, a + n, c + n, a, c + n, c]);
            }
        }
        // The same brown line that runs around everything.
        let pen = light::pen(cam.unit);
        let see = |p: Vec3| {
            let [x, y, near, _] = cam.see(p);
            (vec2(x, y), near)
        };
        let mid = see(l.at);
        for k in 0..ROUND {
            let (p, near) = see(at(turn(k), 1.0));
            let way = (p - mid.0).normalize_or(Vec2::X);
            let (colour, wide) = line::ink(way, hex(0xCFE9EE));
            for by in [-0.5, pen * wide] {
                rim.pos.push(cam.place(p + way * by, near - 0.01));
                rim.nrm.push(line::LIT);
                rim.col.push(colour);
            }
            let (a, b) = (2 * k as u32, 2 * ((k as u32 + 1) % n));
            rim.idx.extend([a, a + 1, b + 1, a, b + 1, b]);
        }
        // The window glints in it: one long glint, and a small one.
        for (a, long, thick) in [(2.35, 0.42, 0.075), (1.72, 0.05, 0.055)] {
            let first = glints.pos.len() as u32;
            for i in 0..9 {
                let k = i as f32 / 8.0 * 2.0 - 1.0;
                for side in [-1.0, 1.0] {
                    let far = 0.70 + side * thick * (1.0 - k * k).max(0.0).sqrt();
                    glints.pos.push(at(a + long * k, far) + us * 0.02);
                    glints.nrm.push(line::LIT);
                    glints.col.push(Vec3::ONE);
                }
                if i > 0 {
                    let q = first + 2 * i as u32;
                    glints.idx.extend([q - 2, q, q + 1, q - 2, q + 1, q - 1]);
                }
            }
        }
        rig.add(body, &Affine3A::IDENTITY, Paint { gloss: 2, ..Paint::GENTLE }, cam);
        rig.add(rim, &Affine3A::IDENTITY, Paint::GENTLE, cam);
        rig.add(glints, &Affine3A::IDENTITY, Paint { glow: 0.5, ..Paint::GENTLE }, cam);
    });
}

/// A ring on the water, around this place, so far out: it is gone when that is 1. (`reach`: how far that is, in duck units.)
#[optimize(size)]
pub fn ring(rig: &mut Rig, at: Vec3, reach: f32, far: f32, cam: &Cam) {
    if !(0.0..1.0).contains(&far) {
        return;
    }
    thread_local!(static RING: RefCell<Mesh> = RefCell::default());
    let (r, thick) = (reach * (0.15 + 0.85 * far), 0.030 * (1.0 - far));
    RING.with_borrow_mut(|m| {
        (m.pos.clear(), m.nrm.clear(), m.col.clear(), m.idx.clear());
        for k in 0..28u32 {
            let a = Vec2::from_angle(k as f32 / 28.0 * TAU);
            for r in [r - thick, r + thick] {
                m.pos.push(at + vec3(a.x * r, 0.004, a.y * r));
                m.nrm.push(Vec3::Y);
                m.col.push(hex(0xF6FCFD));
            }
            let (a, b) = (2 * k, 2 * ((k + 1) % 28));
            m.idx.extend([a, b, b + 1, a, b + 1, a + 1]);
        }
        rig.add(m, &Affine3A::IDENTITY, Paint::GENTLE, cam);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::Pose;
    use crate::raster::Raster;
    use crate::rig::TILT;
    use crate::soft::Soft;

    fn picture(draw: &dyn Fn(&mut Rig, &Cam)) -> Vec<[u8; 4]> {
        let (w, h, cam) = (240, 240, Cam::new(120.0, 200.0, 100.0, TILT));
        let (mut rig, pose, mut px) = (Rig::new(), Pose::default(), vec![[0; 4]; w * h]);
        rig.bend(&pose, &Soft::default(), &cam);
        draw(&mut rig, &cam);
        rig.draw(&mut Raster::new(w, h), &mut px, &pose, false, cam.unit);
        px
    }
    fn there(px: &[[u8; 4]]) -> usize {
        px.iter().filter(|p| p[3] > 128).count()
    }

    /// It is a lump of water and stays one: whatever it does, as much of it is seen, and it has no hole.
    #[test]
    fn the_water_stays_in_one_piece() {
        let one = |t: f32, wild: f32| picture(&|rig, cam| lump(rig, &Lump { at: Vec3::Y * 0.9, half: vec2(0.45, 0.275), t, wild }, cam));
        let calm = there(&one(0.0, 0.0));
        for i in 0..30 {
            let px = one(i as f32 * 0.13, 1.0);
            let now = there(&px);
            assert!(now.abs_diff(calm) * 12 < calm, "{now} and {calm}");
            for row in px.chunks_exact(240) {
                let on: Vec<usize> = row.iter().enumerate().filter(|p| p.1[3] > 128).map(|p| p.0).collect();
                assert!(on.is_empty() || on[on.len() - 1] - on[0] + 1 == on.len(), "a hole");
            }
        }
    }

    /// Pressed it is flat and wide, and yellow all the time.
    #[test]
    fn a_sponge_gives_way() {
        let size = |pressed: f32| {
            let px = picture(&|rig, cam| sponge(rig, &Affine3A::from_translation(Vec3::Y * 0.9), pressed, cam));
            assert!(px.iter().filter(|p| p[3] == 255).all(|p| p[0] > p[2]));
            let on = |by: &dyn Fn(usize) -> usize| {
                let all: Vec<usize> = (0..px.len()).filter(|i| px[*i][3] > 128).map(by).collect();
                all.iter().max().unwrap() - all.iter().min().unwrap()
            };
            (on(&|i| i % 240), on(&|i| i / 240))
        };
        let (calm, flat) = (size(0.0), size(1.0));
        assert!((30..42).contains(&calm.0) && (19..30).contains(&calm.1), "{calm:?}");
        assert!(flat.0 > calm.0 + 4 && flat.1 + 6 < calm.1, "{calm:?} {flat:?}");
    }
}
