//! What it pounds: a low tub, a lump of dough that gives way wherever somebody sits on it, the threads that this draws, three small cakes on
//! a leaf, and a red dot.
use crate::mesh::Mesh;
use crate::props::desk::{corner, skin};
use crate::props::line::Line;
use crate::props::tub::{Cut, Tub};
use crate::raster::hex;
use crate::rig::{shaded, Cam, Paint, Rig};
use crate::util::{bump, lerp, smooth};
use glam::{vec3, Affine3A, Quat, Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Lower than the one that it washes in: people have to see what is in it.
pub const MORTAR: Cut = Cut { foot: 0.72, mouth: 0.95, high: 0.38, bottom: true };
/// So high above the ground the middle of the dough lies in it.
pub const BED: f32 = 0.33;
const WHITE: u32 = 0xFFFDF9;
const SHADE: u32 = 0xE9DFE3;

/// How the dough is just now (duck units).
#[derive(Clone, Copy, Debug)]
pub struct Dough {
    /// Its middle, and how far it is turned over (radians).
    pub at: Vec3,
    pub flip: f32,
    /// Half as wide and half as high as it is.
    pub wide: f32,
    pub high: f32,
    /// How deep the pit in its middle is (below 0: it is drawn up there); how much it wells up around that.
    pub dent: f32,
    pub ring: f32,
    /// Leaning to this side: it is jelly.
    pub sway: f32,
    pub size: f32,
}
impl Dough {
    pub const HERE: Dough = Dough { at: Vec3::new(0.0, BED, 0.0), flip: 0.0, wide: 0.80, high: 0.22, dent: 0.10, ring: 0.0, sway: 0.0, size: 1.0 };
    /// How high its upper side is there, so far from the middle.
    fn top(&self, r: f32) -> f32 {
        let k = r / self.wide;
        let edge = (1.0 - k.powi(4)).max(0.0).sqrt();
        self.high * edge - self.dent * (-(r / 0.36).powi(2)).exp() + self.ring * bump(((k - 0.45) / 0.55).clamp(0.0, 1.0))
    }
    #[optimize(size)]
    pub fn draw(&self, rig: &mut Rig, cam: &Cam) {
        const ROWS: usize = 11;
        const N: usize = 36;
        thread_local!(static MADE: RefCell<Mesh> = RefCell::default());
        if self.size < 0.02 {
            return;
        }
        MADE.with_borrow_mut(|m| {
            let (white, shade) = (hex(WHITE), hex(SHADE));
            m.pos.clear();
            m.nrm.clear();
            m.col.clear();
            // Its upper side from the middle out, and its lower side back.
            for i in 0..=2 * ROWS {
                let up = i <= ROWS;
                let r = self.wide * (if up { i } else { 2 * ROWS - i } as f32 / ROWS as f32 * FRAC_PI_2).sin().max(0.002);
                let y = if up { self.top(r) } else { -self.high.min(0.22) * (1.0 - (r / self.wide).powi(4)).max(0.0).sqrt() };
                for k in 0..N {
                    let a = k as f32 / N as f32 * TAU;
                    // (Nobody has rolled it round.)
                    let out = r * (1.0 + 0.025 * (3.0 * a + 0.6).sin() + 0.015 * (5.0 * a).cos());
                    let d = Vec2::from_angle(a) * out;
                    let pit = self.dent.max(0.0) * 3.0 * (-(r / 0.30).powi(2)).exp();
                    corner(m, vec3(d.x + self.sway * (y + self.high), y, d.y), Vec3::Y, shaded(white.lerp(shade, pit.min(0.55)), if up { 1.0 } else { 0.86 }));
                }
            }
            if m.idx.is_empty() {
                skin(m, 0, N, true, true);
            }
            m.refresh();
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(self.size), Quat::from_rotation_x(self.flip), self.at);
            rig.add(m, &place, Paint::SOFT, cam);
            Line::around(&[m]).draw(rig, &place, Vec3::ONE, cam);
        });
    }
}

/// The tub, and the dough in it.
pub struct Set {
    tub: Tub,
}
impl Set {
    pub fn new() -> Self {
        Set { tub: Tub::new(MORTAR) }
    }
    pub fn draw(&self, rig: &mut Rig, at: Vec3, turn: f32, size: f32, cam: &Cam) {
        if size > 0.02 {
            self.tub.draw(rig, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(turn), at), true, cam);
        }
    }
}

/// A thread of dough from here to there. The longer, the thinner in its middle.
#[optimize(size)]
pub fn thread(rig: &mut Rig, from: Vec3, to: Vec3, thick: f32, cam: &Cam) {
    const N: usize = 9;
    let long = from.distance(to);
    let line: [Vec3; N] = std::array::from_fn(|i| {
        let k = i as f32 / (N - 1) as f32;
        from.lerp(to, k) - Vec3::Y * 0.06 * bump(k) * smooth(0.2, 0.6, long)
    });
    let least = (1.0 - 1.1 * long).clamp(0.36, 1.0);
    let m = Mesh::tube(&line, &|t| thick * lerp(1.0, least, (t * PI).sin().sqrt()), 8, &|_| hex(WHITE));
    rig.add(&m, &Affine3A::IDENTITY, Paint::GENTLE, cam);
    Line::around(&[&m]).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
}

/// Half as wide and half as high as one of the small cakes is.
pub const CAKE: Vec2 = Vec2::new(0.235, 0.135);
/// One of them: its middle, and how flat it is (1: as it is).
#[optimize(size)]
pub fn cake(rig: &mut Rig, at: Vec3, flat: f32, cam: &Cam) {
    if flat < 0.02 {
        return;
    }
    Dough { at, wide: CAKE.x / flat.sqrt(), high: CAKE.y * flat, dent: 0.0, ..Dough::HERE }.draw(rig, cam);
}
/// The red dot, lying on something that faces that way.
#[optimize(size)]
pub fn dot(rig: &mut Rig, at: Vec3, out: Vec3, size: f32, cam: &Cam) {
    thread_local!(static MADE: Mesh = Mesh::carve(
        &|p| crate::shape::ellipsoid(p, Vec3::ZERO, vec3(0.075, 0.022, 0.075)), Vec3::ZERO, vec3(1.0, 0.4, 1.0), 6, 0.02, &|_, _| hex(0xE2574C)));
    if size > 0.02 {
        MADE.with(|m| rig.add(m, &Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_arc(Vec3::Y, out), at), Paint::SATIN, cam));
    }
}
/// This lump looks like somebody: a curl, two eyes, a beak.
#[optimize(size)]
pub fn likeness(rig: &mut Rig, at: Vec3, turn: f32, size: f32, cam: &Cam) {
    thread_local!(static MADE: [Mesh; 2] = {
        let curl: Vec<Vec3> = crate::look::CURL.iter().map(|q| q.0 - Vec3::Y * 1.86).collect();
        let mut white = Mesh::tube(&curl, &|t| lerp(0.075, 0.032, t), 8, &|_| hex(WHITE));
        let eye = |x: f32, r: Vec3, c: u32| Mesh::carve(&|p| crate::shape::ellipsoid(p, Vec3::ZERO, r), Vec3::ZERO, Vec3::ONE * r.max_element(), 5, 0.02, &|_, _| hex(c)).moved(vec3(x, -0.10, 0.62));
        white.append(&eye(0.0, vec3(0.12, 0.045, 0.10), WHITE).moved(vec3(0.0, -0.07, 0.05)));
        let mut dark = eye(-0.22, vec3(0.035, 0.050, 0.03), 0x5A4038);
        dark.append(&eye(0.22, vec3(0.035, 0.050, 0.03), 0x5A4038));
        [white, dark]
    });
    MADE.with(|m| {
        let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size.max(0.01)), Quat::from_rotation_y(turn), at);
        rig.add(&m[0], &place, Paint::SOFT, cam);
        Line::around(&[&m[0]]).draw(rig, &place, Vec3::ONE, cam);
        rig.add(&m[1], &place, Paint::SATIN, cam);
    });
}
trait Moved {
    fn moved(self, by: Vec3) -> Self;
}
impl Moved for Mesh {
    fn moved(mut self, by: Vec3) -> Self {
        self.pos.iter_mut().for_each(|p| *p += by);
        self
    }
}
