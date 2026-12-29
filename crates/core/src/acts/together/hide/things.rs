//! What there is to hide in, and how it gets in: a cloud that is there for a moment whenever it turns into something else, the crate that
//! it wears, the flower pot; and which way its wings go to cover its eyes.
use crate::acts::keys::osc;
use crate::acts::Ctx;
use crate::canvas::{self, circle, ink, melt, tone, Canvas, Coat, MILK, SHADE};
use crate::mesh::Mesh;
use crate::props::crate_box::{self, CrateBox, Peep};
use crate::props::line::Line;
use crate::pet::Means;
use crate::props::{toys, tub};
use crate::pose::Pose;
use crate::raster::hex;
use crate::reach::Reach;
use crate::rig::{Cam, Rig};
use super::{part, smooth};
use crate::util::{back_out, bump, glide, lerp, Wob};
use glam::{vec2, vec3, Affine3A, EulerRot, Quat, Vec2, Vec3};
use std::cell::{Cell, OnceCell};

/// A puff of smoke, and it is something else. `at`: its middle on the stage, `r`: how far it goes, `t`: seconds since then.
#[derive(Clone, Copy)]
pub struct Cloud {
    pub at: Vec2,
    pub r: f32,
    pub t: f32,
}
/// So long it is there; and in this moment nobody can see through it.
pub const CLOUD: f32 = 0.50;
pub const THICK: f32 = 0.10;
/// Cut short there is only a third of a second for that: it goes by so much faster, and is thick after so long.
const HASTE: f32 = 1.7;
const HIDES: f32 = 0.06;

impl Cloud {
    #[optimize(size)]
    pub fn draw(&self, c: &mut Canvas, cam: &Cam) {
        let (u, k) = (cam.unit, self.t / CLOUD);
        if !(0.0..1.0).contains(&k) {
            return;
        }
        let mid = cam.at(vec3(self.at.x, self.at.y, 0.9));
        // Out it goes at once, as one piece; and then every ball of it drifts off a little and is gone.
        let big = smooth(-0.06, 0.15, k) * (1.0 - part(0.22, 0.92, k)).powf(0.8);
        let out = lerp(0.52, 0.62, smooth(0.0, 0.2, k)) + 0.34 * smooth(0.20, 0.9, k);
        let r = self.r * u;
        let balls: [(Vec2, f32); 9] = std::array::from_fn(|i| {
            if i == 0 {
                return (Vec2::ZERO, r * 0.70 * big * smooth(0.62, 0.25, k));
            }
            // (No two of them alike, and more of them above than below.)
            let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4 + 0.2 * (i as f32 * 1.7).sin());
            (way * vec2(1.0, 0.92) * r * out, r * (0.40 + 0.07 * (i as f32 * 2.3 + 0.8).sin()) * big)
        });
        let coat = Coat { top: MILK, low: 0xF1DDC2, rim: ink(0xB98A5C, 0.60), wide: 0.012 * u, soft: 0.05 * u, shade: 0.16 };
        paints(c, mid, r * 1.32, &coat, smooth(1.0, 0.7, k), |p| {
            balls.iter().fold(f32::MAX, |d, b| if b.1 > 0.5 { melt(d, circle(p - b.0, b.1), 0.10 * u) } else { d })
        });
    }
}
/// `Canvas::thing` for something large and plain: from every pixel it goes on at once by as much as it is away from the edge.
/// (By itself: this has to be quick, and what calls it is built for size.)
#[inline(never)]
fn paints(c: &mut Canvas, mid: Vec2, reach: f32, coat: &Coat, a: f32, dist: impl Fn(Vec2) -> f32) {
    let (top, low, rim, warm) = (tone(coat.top), tone(coat.low), tone(coat.rim.rgb), tone(SHADE));
    let more = coat.wide + coat.soft + 1.0;
    let from = (mid - reach - more).floor().max(Vec2::ZERO);
    let to = (mid + reach + more).ceil().max(Vec2::ZERO).min(vec2(c.w as f32, c.h as f32));
    if from.x >= to.x || from.y >= to.y {
        return;
    }
    let ([x0, y0, x1, y1], w) = ([from.x, from.y, to.x, to.y].map(|v| v as usize), c.w);
    let px = c.on([x0, y0, x1, y1]);
    for y in y0..y1 {
        let py = y as f32 + 0.5 - mid.y;
        let colour = low.lerp(top, (0.5 - py / (1.7 * reach)).clamp(0.0, 1.0));
        let dark = coat.shade * a * (0.75 + 0.35 * py / (reach + more)).clamp(0.3, 1.0);
        let row = &mut px[y * w..][..x1];
        let mut x = x0;
        while x < x1 {
            let d = dist(vec2(x as f32 + 0.5 - mid.x, py));
            let out = d - coat.wide;
            // So many pixels from here on are like this one: none of it, or nothing but its colour.
            let same = ((if d < 0.0 { -d - 0.5 } else { out - coat.soft }).max(0.0) as usize).max(1).min(x1 - x);
            if out < coat.soft {
                let (body, line) = ((0.5 - d).clamp(0.0, 1.0), (0.5 - out).clamp(0.0, 1.0) * coat.rim.a);
                let k = 1.0 - out.max(0.0) / coat.soft;
                let under = warm * (dark * k * k * (1.0 - line)) + rim * (line * a);
                let all = colour * (body * a) + under * (1.0 - body);
                let run = &mut row[x..x + same];
                if all.w >= 255.0 {
                    // Nothing shines through: what was there need not be read.
                    run.fill((all + 0.5).to_array().map(|v| v as u8));
                } else {
                    run.iter_mut().for_each(|p| canvas::put(p, all));
                }
            }
            x += same;
        }
    }
}

/// The crate: the middle of its open end on the stage, and how it lies there.
#[derive(Clone, Copy)]
pub struct Crate {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// 0: there is none.
    pub size: f32,
    /// Its flaps, and how they are late.
    pub open: f32,
    pub peep: Peep,
    /// The eyes of whoever lies in it, when its open end is turned to us (0: on the right of the picture).
    pub eyes: [Peep; 2],
    /// It has the duck in it: of that one sees only what sticks out at either end; below, only what does so by that much.
    pub worn: bool,
    pub swallows: f32,
}
impl Default for Crate {
    fn default() -> Self {
        Crate { at: Vec3::ZERO, yaw: 0.0, pitch: 0.0, roll: 0.0, size: 0.0, open: 0.14, peep: Peep::default(), eyes: [Peep::default(); 2], worn: false, swallows: 0.0 }
    }
}
/// So high above the ground its open end is when it wears it: its feet are to be seen. And so large the duck is in there.
pub const HEM: f32 = 0.15;
pub const FITS: f32 = 0.80;
/// Seconds from nowhere over its head down to the ground.
pub const DOWN: f32 = 0.50;

/// Round to the side first, then over to the front, then to the left.
#[inline(never)]
fn turned(yaw: f32, pitch: f32, roll: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll)
}

impl Crate {
    #[inline(never)]
    #[optimize(size)]
    pub fn place(&self) -> Affine3A {
        let turn = turned(self.yaw, self.pitch, self.roll);
        Affine3A::from_scale_rotation_translation(Vec3::splat(self.size.max(1e-3)), turn, self.at)
    }
    /// Turned to the side (+ to the left) or to the back (-) around a place on its lower edge.
    pub fn tipped(mut self, roll: f32, pitch: f32, around: Vec3) -> Crate {
        let turn = turned(0.0, pitch, roll);
        self.at = self.at + around - turn * around;
        (self.roll, self.pitch) = (self.roll + roll, self.pitch + pitch);
        self
    }
}

/// The flower pot: where it stands, how large it is, and how it rocks.
#[derive(Clone, Copy, Default)]
pub struct Pot {
    pub x: f32,
    pub size: f32,
    pub rocks: Wob,
}
/// How large it is, and how high its rim and the earth in it are then.
const LARGE: f32 = 1.75;
const RIM: f32 = 0.276;
const EARTH: f32 = 0.235;

impl Pot {
    #[inline(never)]
    #[optimize(size)]
    fn place(&self) -> Affine3A {
        // It rocks on the edge of its foot.
        let (a, foot) = (self.rocks.x, 0.108 * LARGE * self.size);
        let turn = Quat::from_rotation_z(a);
        let edge = vec3(-a.signum() * foot, 0.0, 0.0);
        Affine3A::from_scale_rotation_translation(Vec3::splat(LARGE * self.size), turn, vec3(self.x, 0.0, 0.0) + edge - turn * edge)
    }
    /// What grows in it goes along when it rocks: so far to the side, and so far over.
    pub fn sways(&self) -> (f32, f32) {
        (self.place().transform_point3(Vec3::Y * EARTH).x - self.x, self.rocks.x)
    }
    /// Is this place of the stage on it?
    pub fn holds(&self, at: Vec2) -> bool {
        self.size > 0.5 && (at.x - self.x).abs() < 0.38 && (-0.10..RIM * LARGE + 0.10).contains(&at.y)
    }
}

/// All of it as one solid piece: around that runs its line.
#[optimize(size)]
fn clay() -> Mesh {
    const N: u32 = 20;
    let rings = [(0.0, 0.0, -9.0), (0.108, 0.0, -0.7), (0.122, 0.014, -0.1), (0.152, 0.186, -0.1), (0.186, 0.200, -0.3), (0.188, 0.262, 0.1), (0.170, 0.276, 0.9), (0.0, 0.276, 9.0)];
    let mut m = Mesh::default();
    for (k, (r, y, up)) in (0..).zip(rings) {
        for i in 0..N {
            let d = Vec2::from_angle(i as f32 / N as f32 * std::f32::consts::TAU);
            crate_box::corner(&mut m, vec3(d.x * r, y, d.y * r), vec3(d.x, up, d.y), hex(0xEE9F74));
            if k > 0 {
                let (a, b) = ((k - 1) * N + i, (k - 1) * N + (i + 1) % N);
                crate_box::piece(&mut m, [a, a + N, b + N, b]);
            }
        }
    }
    m
}

/// Everything that stands around it.
#[derive(Default)]
pub struct Things {
    clouds: Vec<Cloud>,
    pub crate_: Crate,
    pub pot: Pot,
    crates: OnceCell<CrateBox>,
    /// The duck is planted in the pot: what of it is lower than that is not to be seen.
    pub planted: bool,
    /// How its flaps swing.
    flaps: Wob,
    was: Vec3,
    /// Seconds since it was cut short.
    gone: Option<f32>,
    /// The cloud that the duck comes out of then; and where the middle of the duck was in the last picture.
    around: Option<Cloud>,
    mid: Cell<Vec2>,
}

impl Things {
    /// It turns into something else, here.
    pub fn puffs(&mut self, at: Vec2, r: f32) {
        self.clouds.push(Cloud { at, r, t: 0.0 });
    }
    #[optimize(size)]
    pub fn step(&mut self, dt: f32) {
        self.clouds.iter_mut().chain(&mut self.around).for_each(|q| q.t += dt);
        self.clouds.retain(|q| q.t < CLOUD);
        self.around = self.around.filter(|q| q.t < CLOUD);
        self.pot.rocks.step(0.0, 2.4, 0.13, dt);
        // Thrown up they stay behind for a moment.
        let up = if dt > 0.0 { ((self.crate_.at.y - self.was.y) / dt).clamp(-6.0, 6.0) } else { 0.0 };
        self.was = self.crate_.at;
        self.flaps.step((self.crate_.open - 0.10 * up).clamp(0.0, 0.8), 5.0, 0.28, dt);
    }
    /// The crate comes out of nowhere over its head, stands there for a moment, and falls. `t`: seconds since then.
    #[optimize(size)]
    pub fn falls(&mut self, p: &mut Pose, t: f32) {
        if t < 0.0 {
            return;
        }
        let f = part(0.26, DOWN, t).powi(2);
        let on = smooth(0.02, 0.50, f);
        // It feels that something is up there.
        p.squash -= 0.05 * smooth(0.10, 0.26, t) * (1.0 - on) + 0.20 * bump(part(DOWN - 0.02, DOWN + 0.24, t));
        p.size *= lerp(1.0, FITS, on);
        self.crate_.size = back_out(part(0.0, 0.20, t)) * lerp(0.70, 1.0, smooth(0.0, 0.16, f));
        self.crate_.worn = f > 0.0;
        self.crate_.at = vec3(p.at.x, lerp(1.86 + 0.04 * bump(part(0.14, 0.28, t)), HEM, f) - 0.05 * bump(part(DOWN, DOWN + 0.16, t)), 0.0);
        (self.crate_.yaw, self.crate_.pitch, self.crate_.roll) = (0.0, 0.0, 0.10 * (1.0 - f));
    }
    /// The crate is still above its head, or on its way down. (And not lying on its back.)
    pub fn hangs(&self) -> bool {
        self.crate_.size > 0.0 && self.crate_.at.y > 0.3 && self.crate_.pitch == 0.0
    }
    /// What comes from its size when all of it shrinks away.
    pub fn left(&self) -> f32 {
        self.gone.map_or(1.0, |t| 1.0 - smooth(0.0, 0.26, t))
    }
    #[optimize(size)]
    pub fn pack(&mut self, dt: f32) -> bool {
        if self.gone.is_none() && (self.planted || self.crate_.worn) {
            // Out of the earth or out of the crate it comes in a cloud. (That stays around it wherever it goes: somebody may have lifted it.
            // And whatever cloud there is already goes by behind that, or what it hides would stand there bare until this one is large.)
            self.around = Some(Cloud { at: Vec2::ZERO, r: 1.22, t: 0.0 });
        }
        let t = self.gone.get_or_insert(0.0);
        *t += dt;
        // (Until one cannot see through that, it stands there with the crate on its head.)
        if *t > HIDES && std::mem::take(&mut self.crate_.worn) {
            self.crate_.size = 0.0;
        }
        self.step(dt * HASTE);
        self.left() > 0.0 && (self.crate_.size > 0.0 || self.pot.size > 0.0) || !self.clouds.is_empty() || self.around.is_some()
    }
    /// Out of the pot: as soon as one cannot see through that cloud, it stands on the ground. (It would come up out of that, else, long
    /// after the cloud is gone.)
    pub fn comes(&self, from: &mut Pose) {
        if self.planted && self.gone.is_some_and(|t| t > HIDES) {
            from.at.y = from.at.y.max(0.0);
        }
    }
    /// The crate is made before it comes, while they look at something else: first it is put together, and then its front is painted.
    /// (Each of that takes as long as a picture or two, and it is to fall as smoothly as everything else.)
    #[optimize(size)]
    pub fn warms(&self, cam: &Cam) {
        match self.crates.get() {
            Some(b) => b.warms(cam),
            None => _ = self.crates.set(CrateBox::default()),
        }
    }
    pub fn moves(&self) -> bool {
        !self.clouds.is_empty() || self.flaps.v.abs() > 0.4 || self.pot.rocks.v.abs() > 0.3
    }

    #[optimize(size)]
    pub fn props(&self, rig: &mut Rig, cam: &Cam) {
        let left = self.left();
        // (Planted it has its middle below the ground. The cloud stands above that, or it would lie over the taskbar.)
        let mid = rig.beside(vec3(0.0, 0.95, 0.0)).translation;
        self.mid.set(vec2(mid.x, mid.y.max(0.80)));
        // (As soon as one cannot see through its cloud all of it is there. The cloud is larger than the duck.)
        if self.planted && self.gone.is_none_or(|t| t <= HIDES) {
            // Above the rim, all of it; and what is above the earth, only inside of the pot. (Which may be rocking just then.)
            let own = self.pot.place().inverse();
            rig.only(cam, Box::new(move |p| {
                let p = own.transform_point3(p);
                (p.y - RIM).max((p.y - EARTH).min(0.16 - vec2(p.x, p.z).length())) * LARGE
            }));
        }
        let b = Crate { size: self.crate_.size * left, ..self.crate_ };
        if b.size > 0.01 {
            let place = b.place();
            let cam = &if b.worn { cam.worn() } else { *cam };
            if b.worn {
                let own = place.inverse();
                let (swallows, size) = (b.swallows, b.size);
                rig.only(cam, Box::new(move |p| {
                    let y = own.transform_point3(p).y;
                    (-y - swallows).max(y - crate_box::HIGH + 0.02) * size
                }));
            }
            let all = self.crates.get_or_init(CrateBox::default);
            let swing = self.flaps.x.clamp(-0.02, 1.2);
            all.draw(rig, &place, [swing, swing * 0.86], b.peep, cam);
            if b.eyes[0].there > 0.01 {
                all.eyes(rig, &place, vec2(0.0, 0.30), 0.42, b.eyes, cam);
            }
        }
        if self.pot.size * left > 0.01 {
            let place = Pot { size: self.pot.size * left, ..self.pot }.place();
            thread_local!(static AROUND: Line = Line::around(&[&clay()]));
            toys::pot(rig, &place, 0.0, cam);
            AROUND.with(|l| l.draw(rig, &place, Vec3::ONE, cam));
        }
    }
    /// What they keep from the ground: under the crate, which the duck does not stand in the light of either.
    pub fn behind(&self, c: &mut Canvas, cam: &Cam) {
        let b = &self.crate_;
        let much = b.size * self.left() * smooth(1.3, 0.2, b.at.y);
        if much > 0.02 {
            tub::shade(c, cam, vec3(b.at.x, 0.0, 0.0), crate_box::WIDE * 0.86, 0.62 * much);
        }
    }
    #[optimize(size)]
    pub fn air(&self, c: &mut Canvas, cam: &Cam) {
        let size = self.pot.size * self.left();
        if size > 0.02 {
            toys::stands(c, cam.at(vec3(self.pot.x, 0.0, 0.02)), 0.25 * LARGE * size * cam.unit, 0.9);
        }
        self.clouds.iter().for_each(|q| q.draw(c, cam));
        if let Some(q) = self.around {
            Cloud { at: self.mid.get(), ..q }.draw(c, &cam.worn());
        }
    }
}

/// Where that spot of its skin will be on the stage. (When it feels low it hangs its head, and that comes on top of whatever an act does
/// with it: a wing that is to be before an eye has to know.)
#[inline(never)]
#[optimize(size)]
pub fn spot(c: &Ctx, at: Vec3) -> Vec3 {
    let mut p = *c.pose;
    c.mood.wear(&mut p);
    Rig::drawn(&p, c.soft, at)
}
/// Its wings before its eyes, tips up: what it does not see is not there. `k`: how far they are up; `low`: how far each of them has come
/// down again, for an eye that wants to know. When it stands with its side to us, the wing on that side lies on its temple: from there
/// nobody else sees that eye.
#[optimize(size)]
pub fn blind(c: &Ctx, k: f32, low: [f32; 2]) -> [Reach; 2] {
    [1.0f32, -1.0].into_iter().zip(low).map(|(m, low)| {
        let on = |x: f32, y: f32, z: f32| spot(c, vec3(x * m, y, z));
        let near = (-c.pose.yaw.sin() * m).max(0.0);
        let to = on(0.25 + 0.22 * near, 1.42 - 0.24 * low, 0.74 - 0.08 * near);
        Reach {
            to,
            along: (to - on(0.44 + 0.30 * near, 1.05 - 0.24 * low, 0.70 - 0.08 * near)).normalize_or(Vec3::Y),
            out: (on(0.34, 1.2, 1.2) - on(0.30, 1.2, 0.6)).normalize_or(Vec3::Z),
            round: k,
            grip: k,
        }
    }).collect::<Vec<_>>().try_into().unwrap_or_default()
}
/// The wing of that side with its tip there, coming from there; its back looks that way.
#[inline(never)]
#[optimize(size)]
fn one(c: &Ctx, k: f32, side: f32, [to, from, out]: [Vec3; 3]) -> [Reach; 2] {
    let mut both = [Reach::default(); 2];
    let [to, from] = [to, from].map(|p| spot(c, p * vec3(side, 1.0, 1.0)));
    both[(side < 0.0) as usize] = Reach { to, along: (to - from).normalize_or(Vec3::Y), out, round: k, grip: k };
    both
}
/// One wing before its beak: hush. `side`: which one.
pub fn hush(c: &Ctx, k: f32, side: f32) -> [Reach; 2] {
    one(c, k, side, [vec3(0.03, 1.16, 1.02), vec3(0.40, 0.80, 0.84), Vec3::Z])
}
/// A wing over its brow, like somebody who looks far out to sea.
pub fn visor(c: &Ctx, k: f32, side: f32) -> [Reach; 2] {
    one(c, k, side, [vec3(0.24, 1.52, 0.72), vec3(0.66, 1.26, 0.50), vec3(0.0, 0.8, 0.6)])
}
#[optimize(size)]
pub fn mix(a: &[Reach; 2], b: &[Reach; 2], t: f32) -> [Reach; 2] {
    std::array::from_fn(|i| {
        let (a, b) = (&a[i], &b[i]);
        // (A wing that does nothing yet comes from nowhere in particular.)
        let a = if a.grip > 0.0 { *a } else { Reach { grip: 0.0, ..*b } };
        let b = if b.grip > 0.0 { *b } else { Reach { grip: 0.0, ..a } };
        let f = |a: f32, b: f32| a + (b - a) * t;
        Reach { to: a.to.lerp(b.to, t), along: a.along.lerp(b.along, t), out: a.out.lerp(b.out, t), round: f(a.round, b.round), grip: f(a.grip, b.grip) }
    })
}

/// Their hand, as far as it is of any use to look for it.
#[derive(Default)]
pub struct Hand {
    /// Where it is on the stage, if it is anywhere.
    pub at: Option<Vec2>,
    /// Seconds since it has moved, and how lively it is: 0 to 1.
    pub still: f32,
    pub lively: f32,
    /// Where it was when it moved last.
    was: Vec2,
    held: bool,
    /// Where a finger was on the desktop when it was lifted, and how many seconds ago.
    tip: Option<(Vec2, f32)>,
    /// They have pressed the duck in this very step, or a thing that stands for it.
    pub hit: bool,
    /// They have been near it by now, or have pressed it, since they were asked to find it.
    pub came: bool,
}

/// A finger leaves no pointer behind. For so many seconds it is still there all the same: nobody holds it on one place for long.
const STAYS: f32 = 3.2;

impl Hand {
    /// In every step, before anything else gets to know of a poke. `takes`: a press on the duck means that they have found it, and it does
    /// not take that amiss.
    #[optimize(size)]
    pub fn step(&mut self, c: &mut Ctx, takes: bool) {
        let to = |p: Vec2| vec2(p.x - c.spot.x, c.spot.y - p.y) / c.unit;
        let hold = c.hand.hold.is_some();
        let poke = if takes { c.poke.take().is_some() } else { c.poke.is_some() };
        self.hit = (hold || poke) && !self.held;
        self.held = hold;
        // (Lifted off the glass it is somewhere far away.)
        let mut there = c.hand.pointer.filter(|p| to(*p).length() < 90.0);
        if c.means == Means::Touch {
            self.tip = there.map(|p| (p, 0.0)).or(self.tip.map(|(p, t)| (p, t + c.dt)).filter(|q| q.1 < STAYS));
            there = self.tip.map(|q| q.0);
        }
        self.at = there.map(to);
        self.still += c.dt;
        glide(&mut self.lively, 0.0, 0.18, c.dt);
        if let Some(p) = self.at {
            if p.distance(self.was) > 0.05 {
                self.lively = (self.lively + p.distance(self.was) * 1.2).min(1.0);
                (self.was, self.still) = (p, 0.0);
            }
        }
        self.came |= self.hit || self.at.is_some_and(|p| self.still < 0.1 && p.distance(vec2(0.0, 0.8)) < 1.7);
    }
    /// They hold the duck between their fingers.
    pub fn held(&self) -> bool {
        self.held
    }
    /// That tap is over and done with: nobody is there until the next one.
    pub fn forgets(&mut self) {
        self.tip = None;
    }
    /// They have tapped it, and on glass that means: here I stay.
    pub fn rests(&mut self) {
        self.still = self.still.max(1.05);
    }
    /// How near it is to a duck of this size: 1 on it, 0 further off than `far`.
    pub fn near(&self, x: f32, size: f32, far: f32) -> f32 {
        self.at.map_or(0.0, |p| {
            let q = (p - vec2(x, 0.86 * size)) / (vec2(0.84, 0.98) * size);
            let out = (q.length() - 1.0).max(0.0) * 0.9 * size;
            1.0 - smooth(0.0, far, out)
        })
    }
    pub fn on(&self, x: f32, size: f32) -> bool {
        self.near(x, size, 0.12) > 0.5
    }
}

/// It holds back a laugh: its belly shakes three times a second, the more the nearer they are.
pub fn giggles(p: &mut Pose, t: f32, k: f32) {
    let shake = osc(t, 3.2) * k;
    p.squash += 0.040 * shake;
    p.hips.y += 0.020 * shake.abs();
    p.head.z += 0.030 * osc(t, 1.6) * k;
    p.cheek = p.cheek.map(|q| q.max(0.35 + 0.60 * k));
}
