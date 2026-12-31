//! Two little chicks from next door. They turn the rope, pick up what the duck drops, and fall about laughing.
use crate::mesh::{Mesh, Texture};
use crate::rig::{Cam, Paint, Rig};
use crate::util::smooth;
use glam::{Affine3A, EulerRot, Mat3, Quat, Vec2, Vec3};
use look::{look, Look};
use std::cell::RefCell;
use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;

mod look;
mod moves;
mod show;
pub use moves::{ACHOO, BOW, HOP, PACE, PECK, PECKED, SNEEZE};
pub use show::show;

pub const NAMES: [&str; 2] = ["叽叽", "喳喳"];

/// What is drawn for eyes. All but `Open` replace them by a sign, and take no notice of `blink`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Eyes {
    #[default]
    Open,
    /// Laughing: ∩ ∩
    Laughing,
    /// Squeezed shut: > <
    Squeezed,
    /// Spirals, turned so far (radians).
    Dizzy(f32),
}

/// One of them, in one moment. Lengths in duck units, angles in radians.
#[derive(Clone, Copy, Debug)]
pub struct Chick {
    /// Which of the two (the first wears a pink scarf, the second a blue one).
    pub who: usize,
    /// Under its feet, on the stage (y up, z towards us).
    pub at: Vec3,
    /// Where it faces: 0 is towards us, + to the right of the picture. Leans to the left (+), forwards (+).
    pub yaw: f32,
    pub roll: f32,
    pub pitch: f32,
    /// 1 as it is; less is pressed flat, more drawn long. The width goes with it.
    pub squash: f32,
    /// Its wings, left and right of the picture when it faces us (index 0 is on the right, +x, like all pairs):
    /// 0 hangs down, 1 straight out, 2 straight up; and forwards (+).
    pub wing: [f32; 2],
    pub reach: [f32; 2],
    /// Beak open, 0 to 1. Lids shut, 0 to 1. Eyes wide, 0 to 1.
    pub beak: f32,
    pub blink: f32,
    pub wide: f32,
    /// Where it looks: right, up; -1 to 1.
    pub look: Vec2,
    /// Feet: the phase of its walk (radians), and how big the steps are, 0 to 1.
    pub step: f32,
    pub stride: f32,
    /// Its head on its neck: nod (+ is up), turn (+ to the right of the picture), tilt (+ to the left), like `Pose::head`.
    pub head: Vec3,
    pub eyes: Eyes,
    /// The loose end of its scarf, blown to the right (+) and forwards (+).
    pub flap: Vec2,
    /// In mid-air, 0 to 1: it turns around its middle, and there is no ground under its feet that would press it flat.
    pub air: f32,
}

/// Where the parts are: from the chick at rest (wings, feet: from their joint) to the stage.
struct Joints {
    head: Affine3A,
    body: Affine3A,
    neck: Affine3A,
    wing: [Affine3A; 2],
    foot: [Affine3A; 2],
    /// The loose end of the scarf.
    end: Affine3A,
    /// Width and height of the head, times what it has at rest.
    spread: Vec2,
    /// The ground, and how high above it what is pressed onto it begins to give way.
    floor: [f32; 2],
}

fn sided(v: Vec3, i: usize) -> Vec3 {
    if i == 0 { v } else { Vec3::new(-v.x, v.y, v.z) }
}

impl Chick {
    pub fn new(who: usize) -> Self {
        Chick {
            who,
            at: Vec3::ZERO,
            yaw: 0.0,
            roll: 0.0,
            pitch: 0.0,
            squash: 1.0,
            wing: [0.0; 2],
            reach: [0.0; 2],
            beak: 0.0,
            blink: 0.0,
            wide: 0.0,
            look: Vec2::ZERO,
            step: 0.0,
            stride: 0.0,
            // The first takes everything seriously; the second is all curiosity.
            head: if who == 0 { Vec3::ZERO } else { Vec3::new(0.0, 0.0, 0.16) },
            eyes: Eyes::Open,
            flap: Vec2::ZERO,
            air: 0.0,
        }
    }

    fn joints(&self) -> Joints {
        let s = self.squash.clamp(0.3, 1.8);
        // Pressed, the little body gives way first, until the big head sits on the ground like a dumpling.
        let high = s.powf(if s < 1.0 { 0.6 } else { 0.8 });
        let low = ((look::TALL * s - (look::TALL - look::NECK.y) * high) / look::NECK.y).max(0.05);
        let scale = |h: f32| Vec3::new(1.0, 0.0, 1.0) * (1.0 / h.sqrt()).min(1.6) + Vec3::Y * h;
        let spread = scale(high).x - 1.0;
        let (sin, cos) = self.step.sin_cos();
        let walk = self.stride;
        // The weight goes over the foot on the ground, and the lean with it.
        let sway = 0.15 * walk * sin;
        let spin = Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, self.roll + sway);
        let up = (spin * Vec3::Y).y.clamp(-1.0, 1.0);
        let tilt = up.acos();
        // Whatever way up it lies or rolls, it lies on the ground, not in it.
        let deep = |(c, r): (Vec3, Vec3), k: Vec3| {
            let round = ((r.x * k.x).powi(2) * (1.0 - up * up) + (r.y * k.y * up).powi(2)).sqrt();
            round - (look::NECK.y * low + (c.y - look::NECK.y) * k.y) * up
        };
        let lift = deep(look::SKULL, scale(high)).max(deep(look::BELLY, scale(low))).max(0.0);
        // It leans on its feet, but tumbles around its middle.
        let middle = 0.42 * s * smooth(0.7, 1.5, tilt);
        let slide = spin * Vec3::Y * -middle;
        let lift = lift + (middle * (1.0 - up) - lift) * self.air;
        let bob = walk * (0.010 + 0.022 * sin.abs());
        let ground = Affine3A::from_rotation_translation(Quat::from_rotation_y(self.yaw), self.at);
        let root = Affine3A::from_rotation_translation(spin, self.at + Vec3::new(slide.x, lift + bob, slide.z));
        let neck = root * Affine3A::from_translation(Vec3::Y * (look::NECK.y * low));
        // Bent far forwards it still looks where it is going: we would see nothing but its crown.
        let up_again = 0.32 * smooth(0.40, 0.95, self.pitch.sin());
        let nod = self.head + Vec3::new(self.look.y * 0.16 + up_again, self.look.x * 0.24, -sway * 0.7);
        let turn = Quat::from_euler(EulerRot::YXZ, nod.y, -nod.x, nod.z);
        let rest = Affine3A::from_translation(-look::NECK);
        let body = root * Affine3A::from_scale(scale(low));
        // The loose end of the scarf hangs down, trails behind when it walks, and lies on the belly, not in it.
        let out = (look::knot(self.who) - look::NECK).normalize();
        let trail = Vec3::new(out.z, 0.0, -out.x) * out.x.signum() * walk * (0.45 + 0.16 * (2.0 * self.step - 1.2).sin());
        let mut hang = spin.inverse() * Vec3::NEG_Y + trail + Vec3::new(self.flap.x, 0.0, self.flap.y);
        hang += out * (0.12 + spread - hang.dot(out)).max(0.0);
        let head = neck * Affine3A::from_quat(turn) * Affine3A::from_scale(scale(high)) * rest;
        let neck = neck * Affine3A::from_quat(Quat::IDENTITY.slerp(turn, 0.4)) * Affine3A::from_scale(scale(high).lerp(scale(low), 0.5)) * rest;
        let to_body = body.inverse();
        let mut end = neck;
        for _ in 0..4 {
            let down = hang.normalize();
            let side = down.cross(out).normalize();
            end = neck * Affine3A::from_mat3_translation(Mat3::from_cols(side, -down, side.cross(-down)), look::knot(self.who));
            let deep = [0.08, 0.13, 0.19].iter().map(|y| 0.012 - look::body((to_body * end).transform_point3(Vec3::NEG_Y * *y))).fold(0.0, f32::max);
            hang += out * (deep * 7.0);
        }
        Joints {
            head,
            body,
            neck,
            wing: [0, 1].map(|i| {
                let m = if i == 0 { 1.0 } else { -1.0 };
                // Pressed flat it spreads them, and it holds them out a little to walk.
                let w = (self.wing[i] + (1.0 - s).max(0.0) * 1.4 + 0.22 * walk).min(2.0);
                // At rest they are folded back along its sides, as those of any bird; only a penguin lets them hang.
                let mut fore = self.reach[i] + 0.22 * walk * m * cos - 0.40 * smooth(0.5, 0.0, w);
                let joint = body.transform_point3(sided(look::SHOULDER, i) + Vec3::new(m * 0.050, 0.015, 0.045) * smooth(0.5, 1.7, w));
                let long = Vec3::new(1.0, 1.0 + 0.22 * smooth(0.3, 1.3, w), 1.0);
                let raised = |angle: f32, fore: f32| {
                    let along = Vec3::new(m * angle.sin(), -angle.cos(), 0.0);
                    // Raised, it shows us its broad side.
                    let q = Quat::from_axis_angle(along.cross(Vec3::Z), fore * FRAC_PI_2)
                        * Quat::from_rotation_z(m * angle)
                        * Quat::from_rotation_y(m * 1.2 * smooth(0.2, 1.1, w));
                    Affine3A::from_scale_rotation_translation(long, spin * q, joint)
                };
                // Its big head is in the way: a wing that would go into it comes to rest against the cheek.
                let mut angle = 0.20 + 1.28 * w.min(1.0) + 1.05 * (w - 1.0).max(0.0);
                for _ in 0..5 {
                    let to = head.inverse() * raised(angle, fore);
                    let deep = [Vec3::new(0.0, -0.13, 0.062), Vec3::new(0.0, -0.13, -0.062), Vec3::new(0.0, -look::WING, 0.0)].iter()
                        .map(|p| -look::head(to.transform_point3(*p))).fold(0.0, f32::max);
                    angle -= deep * 6.0;
                    fore *= 1.0 - deep * 4.0;
                }
                // And it lies on the belly, not in it.
                let mut on = raised(angle, fore);
                for _ in 0..3 {
                    let deep = [0.10, 0.15, look::WING].iter().map(|y| -look::body((to_body * on).transform_point3(Vec3::NEG_Y * *y))).fold(0.0, f32::max);
                    on.translation += (spin * Vec3::X * (m * deep)).to_vec3a();
                }
                on
            }),
            foot: [0, 1].map(|i| {
                let (sin, cos) = if i == 0 { (sin, cos) } else { (-sin, -cos) };
                let up = sin.max(0.0) * walk;
                // From under a head pressed flat they still stick out.
                let at = sided(look::ANKLE, i) * Vec3::new(1.0 + spread * 1.2, 1.0, 1.0)
                    + Vec3::new(0.0, 0.055 * up, spread.max(0.0) * 0.75 - 0.090 * cos * walk);
                let own = Affine3A::from_rotation_translation(Quat::from_rotation_x(0.7 * up * cos), at);
                // The feet stay flat on the ground while it leans; when it falls over they go along.
                let k = smooth(0.85, 1.5, tilt);
                let (_, a, p) = ground.to_scale_rotation_translation();
                let (_, b, q) = root.to_scale_rotation_translation();
                Affine3A::from_rotation_translation(a.slerp(b, k), p.lerp(q, k)) * own
            }),
            end,
            spread: Vec2::new(1.0 + spread, high),
            floor: [self.at.y - 9.0 * self.air, 0.0001 + 0.03 * smooth(0.85, 0.70, s).max(smooth(0.4, 0.7, tilt))],
        }
    }

    /// It gets from how it stands to how `to` stands, half of the way every `tau` seconds or so (its feet go with the beat of `to`).
    pub fn nears(&mut self, to: &Chick, tau: f32, dt: f32) {
        let k = 1.0 - (-dt / tau).exp();
        let f = |a: f32, b: f32| a + (b - a) * k;
        let two = |a: [f32; 2], b: [f32; 2]| [f(a[0], b[0]), f(a[1], b[1])];
        *self = Chick {
            at: self.at.lerp(to.at, k),
            yaw: f(self.yaw, to.yaw),
            roll: f(self.roll, to.roll),
            pitch: f(self.pitch, to.pitch),
            squash: f(self.squash, to.squash),
            wing: two(self.wing, to.wing),
            reach: two(self.reach, to.reach),
            beak: f(self.beak, to.beak),
            wide: f(self.wide, to.wide),
            look: self.look.lerp(to.look, k),
            stride: f(self.stride, to.stride),
            head: self.head.lerp(to.head, k),
            flap: self.flap.lerp(to.flap, k),
            air: f(self.air, to.air),
            ..*to
        };
    }

    /// The tip of a wing, on the stage: a rope's end goes here.
    pub fn tip(&self, wing: usize) -> Vec3 {
        let j = self.joints();
        above(j.floor, j.wing[wing].transform_point3(Vec3::new(0.0, -look::WING, -0.012)))
    }

    /// Between the tips of its beak, on the stage: what it picks up goes here.
    pub fn mouth(&self) -> Vec3 {
        let j = self.joints();
        above(j.floor, (j.head * look().mouth).transform_point3(Vec3::new(0.0, -0.012, 0.075)))
    }

    /// Puts it into the picture. Call it from `Act::props`.
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        let l: &Look = look();
        let j = self.joints();
        let who = self.who.min(1);
        // The face is painted on. No lamp is mirrored in it: a flash would blot out an eye.
        let flat = Paint::picture(PLAIN.with(Rc::clone), true);
        let mut put = |m: &Mesh, at: Affine3A, paint: &Paint| put(rig, cam, m, &at, j.floor, paint.clone());
        put(&l.head, j.head, &Paint::SOFT);
        put(&l.body, j.body, &Paint::SOFT);
        for i in 0..2 {
            put(&l.wing[i], j.wing[i], &Paint::SOFT);
            put(&l.foot[i], j.foot[i], &Paint::SOFT);
        }
        put(&l.scarf[who], j.neck, &Paint::SOFT);
        put(&l.end[who], j.end, &Paint::SOFT);

        // The face is not pressed as flat as the head: it has to stay a face.
        let ease = |a: f32, b: f32| Affine3A::from_scale(Vec3::new(j.spread.x.powf(-a), j.spread.y.powf(-b), 1.0 / j.spread.x));
        let mouth = j.head * l.mouth * ease(0.7, 0.6);
        let open = self.beak.clamp(0.0, 1.0);
        put(&l.beak[0], mouth * Affine3A::from_rotation_x(-0.45 * open), &Paint::SOFT);
        put(&l.beak[1], mouth * Affine3A::from_rotation_x(1.0 * open), &Paint::SOFT);
        if open > 0.02 {
            put(&l.throat, mouth * Affine3A::from_scale_rotation_translation(Vec3::new(1.0, open, 1.0), Quat::IDENTITY, Vec3::Y * (-0.012 * open)), &flat);
        }
        let shut = (self.blink.clamp(0.0, 1.0) * (look::LIDS - 1) as f32).round() as usize;
        let big = (1.0 + 0.24 * self.wide) * if who == 1 { 1.10 } else { 1.0 };
        let glance = Quat::from_euler(EulerRot::YXZ, self.look.x * 0.07, -self.look.y * 0.06, 0.0);
        let middle = Affine3A::from_translation(look::SKULL.0);
        let gaze = j.head * middle * Affine3A::from_quat(glance) * middle.inverse();
        for i in 0..2 {
            // Seen from the side, what lies on the far edge of the head would stick out of it: it goes under the skin.
            let sunk = |at: Affine3A| {
                let [o, x, y] = [Vec3::ZERO, Vec3::X, Vec3::Y].map(|p| cam.at(at.transform_point3(p * 0.1)) / (cam.unit * 0.1));
                at * Affine3A::from_translation(Vec3::NEG_Z * (0.016 * smooth(0.24, 0.02, (y - o).perp_dot(x - o))))
            };
            let at = sunk(gaze * l.eye[i] * ease(0.65, 0.55)) * Affine3A::from_scale(Vec3::new(big, big, 1.0));
            match self.eyes {
                Eyes::Open => {
                    put(&l.lids[shut][i], at, &flat);
                    let glint = (1.0 - self.blink * 1.6).max(0.0) * (1.0 - 0.2 * self.wide);
                    if glint > 0.05 {
                        let q = Affine3A::from_scale_rotation_translation(Vec3::new(glint, glint, 1.0), Quat::IDENTITY, Vec3::new(self.look.x * 0.007, self.look.y * 0.008, 0.0));
                        put(&l.glint[i], at * q, &flat);
                    }
                }
                Eyes::Laughing => put(&l.laughing[i], at, &flat),
                Eyes::Squeezed => put(&l.squeezed[i], at, &flat),
                Eyes::Dizzy(a) => put(&l.spiral[i], at * Affine3A::from_rotation_z(if i == 0 { a } else { -a }), &flat),
            }
            if who == 0 {
                let up = Affine3A::from_translation(Vec3::Y * (0.026 * self.wide - 0.006 * self.blink));
                put(&l.brow[i], sunk(j.head * l.eye[i] * ease(0.65, 0.55)) * up, &flat);
            }
        }
    }
}

thread_local!(static PLAIN: Rc<Texture> = Rc::new(Texture::new(2, 2, &[255; 12], 1.0)));

/// Ground is hard: what would sink into it is spread on it.
fn above([floor, soft]: [f32; 2], p: Vec3) -> Vec3 {
    let h = p.y - floor;
    if h >= soft { p } else { Vec3::new(p.x, floor + soft * ((h - soft) / soft).exp(), p.z) }
}

/// `Rig::add` turns the directions its corners face along with them. That is wrong for a part that is pressed flat,
/// so the part is put in its place here, and handed over as it is.
fn put(rig: &mut Rig, cam: &Cam, m: &Mesh, at: &Affine3A, floor: [f32; 2], paint: Paint) {
    thread_local!(static PLACED: RefCell<Mesh> = RefCell::new(Mesh::default()));
    PLACED.with_borrow_mut(|q| {
        let turn = Mat3::from(at.matrix3).inverse().transpose();
        q.pos.clear();
        q.pos.extend(m.pos.iter().map(|p| above(floor, at.transform_point3(*p))));
        q.nrm.clear();
        q.nrm.extend(m.nrm.iter().map(|n| turn * *n));
        q.col.clone_from(&m.col);
        q.idx.clone_from(&m.idx);
        rig.add(q, &Affine3A::IDENTITY, paint, cam);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;
    use std::f32::consts::{PI, TAU};

    fn any(r: &mut Rng, who: usize) -> Chick {
        Chick {
            at: Vec3::new(r.range(-1.0, 1.0), r.range(0.0, 0.5), 0.0),
            yaw: r.range(-PI, PI),
            roll: r.range(-0.5, 0.5),
            pitch: r.range(-0.4, 0.8),
            squash: r.range(0.35, 1.35),
            wing: [r.range(0.0, 2.0), r.range(0.0, 2.0)],
            reach: [r.range(-1.0, 1.0), r.range(-1.0, 1.0)],
            look: Vec2::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0)),
            step: r.range(0.0, TAU),
            stride: r.unit(),
            head: Vec3::new(r.range(-0.4, 0.4), r.range(-0.4, 0.4), r.range(-0.3, 0.3)),
            ..Chick::new(who)
        }
    }

    #[test]
    fn light_enough() {
        let l = look();
        let n = |m: &Mesh| m.idx.len() / 3;
        let two = |m: &[Mesh; 2]| n(&m[0]) + n(&m[1]);
        let lids = l.lids.iter().map(two).max().unwrap() + two(&l.glint);
        let eyes = [lids, two(&l.laughing), two(&l.squeezed), two(&l.spiral)].into_iter().max().unwrap();
        for who in 0..2 {
            let all = n(&l.head) + n(&l.body) + two(&l.wing) + two(&l.foot) + two(&l.beak) + n(&l.throat) + eyes + two(&l.brow) + n(&l.scarf[who]) + n(&l.end[who]);
            assert!(all <= 2100, "{} has {all} triangles", NAMES[who]);
        }
    }

    #[test]
    fn a_rope_stays_in_the_wing() {
        let mut r = Rng::new(7);
        for n in 0..4000 {
            let c = any(&mut r, n % 2);
            let j = c.joints();
            for i in 0..2 {
                let far = look().wing[i].pos.iter().copied().min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
                assert!(c.tip(i).distance(above(j.floor, j.wing[i].transform_point3(far))) < 1e-4, "{c:?}");
            }
        }
    }

    #[test]
    fn nothing_goes_through_it() {
        let mut r = Rng::new(3);
        let l = look();
        for n in 0..6000 {
            let c = any(&mut r, n % 2);
            let j = c.joints();
            let deep = |m: &Mesh, at: &Affine3A, from: f32| {
                let (head, body) = (j.head.inverse() * *at, j.body.inverse() * *at);
                let most = |f: &dyn Fn(Vec3) -> f32, to: Affine3A| m.pos.iter().filter(|p| p.y < from).map(|p| -f(to.transform_point3(*p))).fold(0.0, f32::max);
                [most(&look::head, head), most(&look::body, body)]
            };
            // An edge of a wing may lie in the plumage of the belly.
            for i in 0..2 {
                let d = deep(&l.wing[i], &j.wing[i], -0.12);
                assert!(d[0] < 0.05 && d[1] < 0.06, "wing {i}: {d:?} {c:?}");
            }
            let d = deep(&l.end[c.who], &j.end, -0.06);
            assert!(d[0] < 0.03 && d[1] < 0.03, "scarf: {d:?} {c:?}");
        }
    }

    #[test]
    fn moves_begin_and_end_at_rest() {
        type Move = fn(Chick, f32) -> Chick;
        let all: [(&str, Move, f32); 7] = [
            ("hop", |c, t| c.hop(t), HOP),
            ("bow", |c, t| c.bow(t), BOW),
            ("sneeze", |c, t| c.sneeze(t), SNEEZE),
            ("peck", |c, t| c.peck(t), PECKED),
            ("cheer", |c, t| c.cheer(t), 0.0),
            ("dizzy", |c, t| c.dizzy(t), 0.0),
            ("swing", |c, t| c.swing(c.who, t * TAU), -1.0),
        ];
        let gap = |a: &Chick, b: &Chick| [a.tip(0) - b.tip(0), a.tip(1) - b.tip(1), a.mouth() - b.mouth()].iter().fold(0.0f32, |m, d| m.max(d.length()));
        for who in 0..2 {
            let rest = Chick { yaw: 0.4, ..Chick::new(who) };
            for (name, go, len) in all {
                if len >= 0.0 {
                    assert!(gap(&go(rest, 0.0), &rest) < 0.004, "{name} begins with a jump");
                }
                if len > 0.0 {
                    let end = go(rest, len);
                    assert!(gap(&end, &rest) < 0.004 && end.eyes == rest.eyes, "{name} ends with a jump: {end:?}");
                }
                for i in 0..720 {
                    let t = i as f32 / 240.0;
                    let d = gap(&go(rest, t), &go(rest, t + 1.0 / 240.0));
                    assert!(d < 0.07, "{name} jumps by {d} at {t}");
                }
            }
        }
    }
}
