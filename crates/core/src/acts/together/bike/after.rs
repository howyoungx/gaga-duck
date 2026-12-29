//! What is left of it: a plaster on its cheek. Nothing hurts. And what it does with the cart instead of getting on.
use super::super::mark::Mark;
use super::cart::{Cart, Wood, SEAT};
use super::sit;
use crate::acts::{Act, Ctx, Flow, Room};
use crate::canvas::Canvas;
use crate::mesh::Mesh;
use crate::mien;
use crate::props::line::Line;
use crate::props::{desk, tub};
use crate::raster::hex;
use crate::rig::{Cam, Dot, Paint, Part, Rig};
use crate::synth::Sound;
use crate::util::{bump, hold, part, smooth};
use glam::{vec3, Affine3A, Vec3};
use std::cell::{Cell, OnceCell};
use std::f32::consts::PI;

/// Where on its cheek the plaster is (at rest), and how it lies there.
pub const CHEEK: Vec3 = vec3(-0.42, 1.03, 0.50);
const LEANS: f32 = -0.45;
const LONG: usize = 9;
const WIDE: usize = 5;

#[derive(Default)]
pub struct Plaster {
    dots: OnceCell<Vec<Dot>>,
}
impl Mark for Plaster {
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let half = |i: usize, j: usize| {
            let (x, y) = (i as f32 / (LONG - 1) as f32 * 2.0 - 1.0, j as f32 / (WIDE - 1) as f32 * 2.0 - 1.0);
            // (Its ends are round.)
            (0.150 * x, 0.056 * y * (1.0 - 0.75 * ((x.abs() - 0.72).max(0.0) / 0.28).powi(2)))
        };
        let dots = self.dots.get_or_init(|| {
            let here = rig.around(Part::Skin, CHEEK, 0.45);
            let (sin, cos) = LEANS.sin_cos();
            (0..LONG * WIDE).map(|k| {
                let (x, y) = half(k / WIDE, k % WIDE);
                let (a, b) = (x * cos - y * sin, x * sin + y * cos);
                // (The cheek goes away from us to its side.)
                rig.near_in(&here, CHEEK + vec3(a * 0.85, b, a * 0.5))
            }).collect()
        });
        let grown = on.clamp(0.0, 1.0);
        let stands: Vec<_> = dots.iter().map(|d| rig.stands(d, cam)).collect();
        let mid = stands[LONG / 2 * WIDE + WIDE / 2].0;
        let mut m = Mesh::default();
        let (tan, pad) = (hex(0xF0B98C), hex(0xFFE3C6));
        for (k, (at, out)) in stands.iter().enumerate() {
            let x = (k / WIDE) as f32 - (LONG / 2) as f32;
            desk::corner(&mut m, mid.lerp(*at, grown) + *out * 0.014, *out, if x.abs() < 1.5 && (1..WIDE - 1).contains(&(k % WIDE)) { pad } else { tan });
        }
        desk::skin(&mut m, 0, WIDE, false, false);
        // Once around it.
        let rim = (0..LONG).map(|i| i * WIDE).chain((1..WIDE).map(|j| (LONG - 1) * WIDE + j)).chain((0..LONG - 1).rev().map(|i| i * WIDE + WIDE - 1)).chain((1..WIDE - 1).rev());
        let centre = m.pos[LONG / 2 * WIDE + WIDE / 2];
        let edge: Vec<_> = rim.map(|k| [m.pos[k], m.pos[k].lerp(centre, 0.3)]).collect();
        // Seen from its other side nothing of that is there.
        if (stands[LONG / 2 * WIDE + WIDE / 2].1).dot(cam.ahead()) < -0.05 {
            rig.stick(m, Paint::GENTLE, cam);
            Line::default().along(edge, tan).draw(rig, &Affine3A::IDENTITY, Vec3::ONE, cam);
        }
    }
}

thread_local! {
    /// It has let people wait with the cart: when, and which way that is turned. The ride goes on with the same one.
    static LEFT: Cell<Option<(f64, f32)>> = const { Cell::new(None) };
}
pub fn left(c: &Ctx) -> Option<f32> {
    LEFT.take().filter(|l| (0.0..1.5).contains(&(c.now.unix - l.0))).map(|l| l.1)
}

/// It lets them wait: it kicks a tyre, as those do who know about that; or it gets on the wrong way round.
pub struct Waits {
    back: bool,
    dir: f32,
    wood: Wood,
    cart: Cart,
    gone: Option<f32>,
    over: bool,
}
pub fn waits(back: bool) -> Box<dyn Act> {
    Box::new(Waits { back, dir: 0.0, wood: Wood::new(), cart: Cart { size: 0.0, ..Cart::new(1.0) }, gone: None, over: false })
}
impl Act for Waits {
    fn name(&self) -> &'static str {
        "bike"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        if self.dir == 0.0 {
            self.dir = c.side(2.0, 1.5);
        }
        let (t, d) = (c.t, self.dir);
        self.cart = if t < 0.60 { Cart::comes(d, part(0.0, 0.60, t)) } else { Cart::new(d) };
        let says = |c: &mut Ctx, what: &'static str| super::super::says(c, super::super::find("bike").unwrap_or(0), what, 0);
        c.pose.curious *= 0.3;
        c.score(t - c.dt, t, &[(0.02, Sound::Slide, 1.1, 0.5), (0.58, Sound::Tick, 0.8, 0.5)]);
        if self.back {
            let (up, down) = (part(0.70, 1.10, t), part(2.30, 2.62, t));
            let on = up > 0.0 && down < 1.0;
            let k = up * (1.0 - down);
            self.cart.at.z *= 1.0 - smooth(0.2, 0.75, up) * (1.0 - smooth(0.25, 0.8, down));
            c.score(t - c.dt, t, &[(0.70, Sound::Whoosh, 1.2, 0.4), (1.10, Sound::Thud, 1.1, 0.5), (1.12, Sound::DuangBelly, 1.1, 0.4), (2.30, Sound::Whoosh, 1.3, 0.3), (2.62, Sound::Step, 1.0, 0.5)]);
            if c.at(1.10) {
                c.soft.bounce(-2.2);
            }
            if c.at(1.30) {
                says(c, "back");
            }
            let p = &mut *c.pose;
            p.squash *= 1.0 - 0.13 * hold(t, 0.72, 0.15, 0.05);
            if on {
                // It has its back to where that goes.
                p.yaw = (PI * 0.5 + super::cart::turn(-d)) * smooth(0.0, 0.8, up) * (1.0 - smooth(0.3, 1.0, down));
                p.at.y = SEAT * smooth(0.0, 0.5, k) + 0.75 * bump(up) * (up < 1.0) as u8 as f32 + 0.6 * bump(down);
                sit(p, smooth(0.6, 1.0, up) * (1.0 - smooth(0.0, 0.4, down)));
                p.head.y -= 0.35 * -d * smooth(0.5, 1.0, up);
            }
            mien::SMUG.looking(0.0, 0.05).on(p, smooth(0.6, 0.8, t));
            if (1.75..2.30).contains(&t) {
                // Where is that bar? Nobody has seen that.
                mien::SMUG.looking(0.9 * d, 0.0).on(p, 1.0);
            }
        } else {
            let kick = kicks(t);
            let hurts = hold(t - 1.32, 1.05, 0.05, 0.2);
            self.cart.at.x += 0.03 * crate::acts::keys::osc(t, 9.0) * hold(t - 1.26, 0.35, 0.02, 0.3);
            self.cart.tip = 0.05 * hold(t - 1.26, 0.3, 0.03, 0.2);
            c.score(t - c.dt, t, &[(1.26, Sound::Bonk, 1.2, 0.8), (1.34, Sound::Squeak, 1.5, 0.4)]);
            if c.at(1.26) {
                c.soft.bounce(1.6);
                c.fx.pop(crate::fx::Bit::Star, glam::vec2(0.35 * d, 0.6), c.rng);
            }
            if c.at(1.62) {
                says(c, "tyre");
            }
            let i = (d < 0.0) as usize;
            let p = &mut *c.pose;
            mien::KEEN.looking(0.3 * d, -0.8).on(p, smooth(0.5, 0.65, t));
            p.head.x -= 0.22 * hold(t - 0.55, 0.75, 0.1, 0.05);
            p.foot[i].at += vec3(0.06 * d, 0.26 * kick.max(0.0) + 0.30 * hurts, -0.55 * kick.min(0.0).abs() - 0.25 * kick.max(0.0) - 0.6 * hurts);
            p.foot[i].pitch += 0.5 * kick + 0.7 * hurts;
            p.roll += 0.07 * d * (kick.abs() + hurts).min(1.0);
            // Its eyes water; its face stays as it is.
            mien::TICKLED.shut().on(p, hold(t - 1.28, 0.22, 0.03, 0.05));
            mien::STARTLED.on(p, hold(t - 1.50, 0.12, 0.03, 0.05));
            mien::RESIGNED.looking(0.0, 0.1).on(p, smooth(1.60, 1.70, t));
            p.at.y += 0.05 * crate::acts::keys::osc(t, 3.0).abs() * hurts;
        }
        self.over = t > if self.back { 2.70 } else { 2.60 };
        if self.over {
            LEFT.set(Some((c.now.unix, d)));
            return Flow::Done;
        }
        Flow::Stay
    }
    fn pack(&mut self, dt: f32) -> bool {
        if self.over {
            self.cart.size = 0.0;
            return false;
        }
        let g = self.gone.get_or_insert(0.0);
        *g += dt;
        self.cart.size = self.cart.size.min(1.0 - smooth(0.0, 0.25, *g));
        *g < 0.25
    }
    fn room(&self) -> Room {
        Room { left: 2.0, right: 2.0, up: 3.2, down: 0.65 }
    }
    fn behind(&self, c: &mut Canvas, cam: &Cam) {
        tub::shade(c, cam, self.cart.at, 0.62 * self.cart.size, 0.75 * self.cart.size);
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.wood.draw(&self.cart, rig, cam);
    }
    fn pace(&self) -> f32 {
        60.0
    }
}
/// Back, and there it goes.
fn kicks(t: f32) -> f32 {
    crate::acts::keys::k!(t; 0.75 0, 1.05 -1, 1.15 -1, 1.26 1, 1.34 0)
}
