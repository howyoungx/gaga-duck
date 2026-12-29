//! What is left of it: a ribbon on its tuft, for which it looks everywhere; the next day; and reading for itself, when nobody looks, and
//! beside people who work.
use super::ease::{back_out, face, nods, part, sized, smooth, spot, turned, within};
use super::{seat, LARGE};
use crate::acts::keys::{osc, wings};
use crate::acts::together::beside::Beside;
use crate::acts::together::mark::{Mark, Near};
use crate::acts::together::{find, tale};
use crate::acts::{Act, Ctx, Flow, Reach};
use crate::canvas::Canvas;
use crate::mien;
use crate::pose::Pose;
use crate::props::popup::{self, Book, CLOSED};
use crate::props::toys;
use crate::rig::{Cam, Hook, Part, Region, Rig};
use crate::synth::Sound::*;
use crate::util::{bump, glide, hold, lerp, Wob};
use glam::{vec2, vec3, Affine3A, Vec2, Vec3};
use std::cell::Cell;
use std::f32::consts::PI;

// ---- the ribbon ----

/// It marks the page with it. That is, it would. It hangs from its tuft down over the forehead; where the head is round it is round.
#[derive(Default)]
pub struct Ribbon {
    sway: Wob,
    was: Vec3,
    /// Seconds since it began to look for it, and until it does so the next time.
    looks: f32,
    next: f32,
    /// Somebody has pulled at it: down it sails.
    falls: Option<f32>,
    /// Where it is seen.
    mid: Cell<Vec2>,
}
const LOOKS: f32 = 3.9;
/// It lies on the ground; it is gone from there; and the duck has got over it.
const FALLS: f32 = 1.55;
const LIES: f32 = 2.30;
const OVER: f32 = 2.75;

const LINKS: usize = 9;
/// Its knot: before the stem of its curl.
pub const KNOT: Vec3 = vec3(0.012, 1.928, 0.070);
/// Half as wide as it is.
pub const HALF: f32 = 0.056;
/// A place on its head at rest: so far beside the middle, and so far (radians) from the top down to the front.
fn skin(x: f32, down: f32) -> Vec3 {
    let round = (1.0 - (x / 0.75).powi(2)).max(0.0).sqrt();
    vec3(x, 1.43 + 0.485 * down.cos() * round, 0.675 * down.sin() * round)
}
/// Along these places its long end hangs from the knot over the forehead, a little beside its middle: so long. What swings (`sway`),
/// swings at the lower end.
fn hangs(sway: f32, long: f32) -> [Vec3; LINKS] {
    std::array::from_fn(|i| {
        let u = i as f32 / (LINKS - 1) as f32;
        if i == 0 { KNOT } else { skin(0.04 + 0.075 * u + sway * 0.24 * u * u, 0.12 + 1.26 * u * long) }
    })
}
/// And its short one, on the other side.
fn stub(long: f32) -> [Vec3; 4] {
    std::array::from_fn(|i| if i == 0 { KNOT } else { skin(-0.055 * i as f32 * long, 0.12 + 0.17 * i as f32 * long) })
}
/// Where these places of its head are now, on the stage. Each goes along with the skin around it, wherever fingers have pressed or drawn
/// that: a ribbon that only followed the head would be under it there, or stand off in the air.
#[optimize(size)]
fn with_the_skin(rig: &Rig, cam: &Cam, mut rows: Vec<[Vec3; 3]>) -> Vec<[Vec3; 3]> {
    let (crown, rest) = (rig.hook(Hook::Crown), rig.hook_rest(Hook::Crown));
    let still = |p: Vec3| spot(&crown, p - rest);
    // The forehead, corner by corner: how far each of them is from where the head alone would have it.
    let skin = &rig.flesh(Part::Skin).pos;
    let near = |p: &Vec3| p.y > 1.25 && p.z > -0.12 && p.x.abs() < 0.42;
    let moved: Vec<(Vec3, Vec3)> = skin.iter().zip(rig.now(Part::Skin, cam)).filter(|(p, _)| near(p)).map(|(p, now)| (*p, now - still(*p))).collect();
    for p in rows.iter_mut().flatten() {
        let (mut by, mut all) = (Vec3::ZERO, 1e-9);
        for (q, off) in &moved {
            // (The nearest ones count, and hardly any other.)
            let k = (p.distance_squared(*q) + 4e-4).powi(-3);
            (by, all) = (by + *off * k, all + k);
        }
        *p = still(*p) + by / all;
    }
    rows
}
/// Pulled off it sails to the ground: out past the face, and down beside its feet, from side to side. Where its middle is by then, and how
/// far it leans over (radians).
#[optimize(size)]
fn sails(t: f32) -> (Vec3, f32) {
    let (out, down) = (smooth(0.0, 0.42, t), part(0.30, FALLS, t));
    let swings = osc(t - 0.42, 1.15) * smooth(0.30, 0.55, t) * smooth(FALLS, FALLS - 0.30, t);
    let y = lerp(1.72 + 0.10 * bump(part(0.0, 0.5, t)), 0.07, lerp(down, down * down, 0.4));
    (vec3(lerp(0.09, 1.02, out) - 0.10 * down + 0.13 * swings, y, lerp(0.62, 0.98, out)), 0.75 * swings + 1.45 * smooth(FALLS - 0.35, FALLS, t))
}

impl Mark for Ribbon {
    #[optimize(size)]
    fn step(&mut self, n: &mut Near) -> bool {
        // It swings when the head goes to and fro.
        let top = Rig::place(n.pose, vec3(0.0, 1.87, 0.0));
        let v = (top.x - self.was.x) / n.dt.max(1e-3);
        self.was = top;
        self.sway.step((-0.20 * v - 0.5 * n.pose.head.z).clamp(-0.6, 0.6), 2.2, 0.22, n.dt);
        if self.next <= 0.0 {
            (self.next, self.looks) = (n.rng.range(16.0, 24.0), 99.0);
        }
        self.looks += n.dt;
        self.next -= n.dt;
        // Where can it be? Not here. Not there. (Not while it has something else to do.)
        let calm = n.pose.yaw.abs() < 0.2 && n.pose.at.length() < 0.05 && n.pose.life > 0.6 && n.hold.is_none() && n.pose.beak < 0.2;
        if self.next <= 0.0 && calm && self.falls.is_none() {
            (self.next, self.looks) = (n.rng.range(26.0, 44.0), 0.0);
        } else if self.next <= 0.0 {
            self.next = 4.0;
        }
        if self.falls.is_none() && (n.pressed || n.let_go == Some(Region::Tuft)) {
            self.falls = Some(0.0);
            n.cues.push(crate::synth::Cue::new(Rustle, 1.9, 0.4));
        }
        if let Some(t) = &mut self.falls {
            *t += n.dt;
            return *t < OVER;
        }
        true
    }
    #[optimize(size)]
    fn wear(&self, pose: &mut Pose, on: f32) {
        if let Some(t) = self.falls {
            // There it goes. All the way down its eyes go with it. And then they come up, to you: it has been there all the time?
            let (at, _) = sails(t);
            let k = smooth(0.0, 0.12, t) * smooth(OVER, OVER - 0.25, t) * on;
            let you = smooth(FALLS + 0.35, FALLS + 0.50, t);
            let down = part(1.80, 0.10, at.y);
            mien::SURPRISED.on(pose, 0.8 * k);
            pose.beak = lerp(pose.beak, 0.10 + 0.12 * you, k);
            pose.face.look = [lerp(pose.face.look[0], 0.9 * (1.0 - you), k), lerp(pose.face.look[1], lerp(lerp(0.55, -0.95, down), 0.10, you), k)];
            nods(pose, lerp(0.10, -0.30, down) * (1.0 - you), 0.42 * (1.0 - you), 0.10 * you, k);
            return;
        }
        let t = self.looks;
        if t > LOOKS {
            return;
        }
        let k = hold(t, LOOKS, 0.18, 0.30) * on;
        // Left, right, between its feet. And there is something before its own forehead.
        let turn = if t < 0.85 { -1.0 } else if t < 1.7 { 1.0 } else { 0.0 } * smooth(0.0, 0.16, t % 0.85);
        let (feet, there) = (smooth(1.70, 1.85, t), smooth(2.30, 2.42, t));
        nods(pose, -0.12 - 0.12 * feet * (1.0 - there) + 0.20 * there, 0.38 * turn, 0.0, k);
        let up = lerp(lerp(-0.55, -0.95, feet), 0.95, there);
        pose.face.look = [lerp(pose.face.look[0], 0.85 * turn, k), lerp(pose.face.look[1], up, k)];
        pose.face.cross += 1.6 * there * k;
        pose.face.eye.iter_mut().for_each(|e| e.size += 0.05 * k);
        // It has known that, of course.
        let knows = hold(t - 3.02, LOOKS - 3.02, 0.12, 0.25) * on;
        pose.face.cross *= 1.0 - knows;
        face(pose, &mien::SMUG, 0.0, 0.10, knows);
        nods(pose, 0.02 - 0.10 * bump(part(3.20, 3.50, t)), 0.0, 0.08, knows);
    }
    fn over(&self, at: Vec2) -> bool {
        self.falls.is_none() && at.distance(self.mid.get()) < 0.24
    }
    fn pace(&self) -> f32 {
        if self.falls.is_some() || self.looks < LOOKS { 60.0 } else if self.sway.v.abs() > 0.05 { crate::pace::USUAL } else { 0.0 }
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, cam: &Cam, on: f32) {
        let on = on.clamp(0.0, 1.1);
        let long = on.min(1.0);
        let mut line = with_the_skin(rig, cam, popup::across(&hangs(self.sway.x, long), HALF * on));
        let mut short = with_the_skin(rig, cam, popup::across(&stub(long), 0.046 * on));
        let mut knot = on;
        if let Some(t) = self.falls {
            let ((mid, lean), k, small) = (sails(t), smooth(0.0, 0.16, t), smooth(LIES, LIES - 0.25, t));
            // Its knot has come undone; a wave runs along it.
            let way = Vec2::from_angle(lean - 0.5 * PI);
            let free: Vec<Vec3> = (0..LINKS).map(|i| {
                let u = i as f32 / (LINKS - 1) as f32 - 0.5;
                let p = (way * 0.72 * u + way.perp() * 0.045 * osc(1.4 * u - 1.6 * t.min(FALLS), 1.0)) * small;
                vec3(mid.x + p.x, (mid.y + p.y).max(0.035), mid.z + 0.02 * u)
            }).collect();
            let free = popup::across(&free, HALF * small.max(0.01));
            line.iter_mut().flatten().zip(free.iter().flatten()).for_each(|(p, to)| *p = p.lerp(*to, k));
            short.iter_mut().flatten().for_each(|p| *p = p.lerp(line[0][1], k));
            knot *= 1.0 - k;
        }
        if knot > 0.02 {
            popup::band(rig, &short, cam);
            popup::knot(rig, line[0][1], 0.062 * knot, cam);
        }
        if self.falls.is_none_or(|t| t < LIES) {
            popup::band(rig, &line, cam);
        }
        self.mid.set(cam.stage(cam.at(line[LINKS / 2 + 1][1])));
    }
}

// ---- its own book, the owl to us ----

/// The book stands before it as it does when it reads by itself: we see the owl. It sits behind it and looks over the edge.
#[derive(Default, Clone, Copy)]
struct Own {
    /// How far it is there, how far shut, and turned upside down.
    there: f32,
    shut: f32,
    over: f32,
    /// A page goes over: 0 to 1.
    page: f32,
    times: u32,
    /// The ribbon sticks out of it.
    marked: bool,
}
const HIGH: f32 = 0.36;
const SIZE: f32 = LARGE * 0.92;

impl Own {
    #[optimize(size)]
    fn book(&self) -> Book {
        let open = lerp(0.26, CLOSED, self.shut);
        let turn = turned(0.12, PI * (1.0 - 0.5 * self.shut), PI * self.over);
        let at = vec3(0.0, HIGH * lerp(0.5, 1.0, self.there) + 0.16 * bump(self.over.fract()), 1.00);
        Book { place: Book::at(at, turn, SIZE * self.there.max(0.001), open), open, times: self.times, look: Vec2::ZERO, shut: [0.0; 2] }
    }
    #[optimize(size)]
    fn draw(&self, rig: &mut Rig, gone: f32, cam: &Cam) {
        if self.there * gone < 0.02 {
            return;
        }
        let mut b = self.book();
        b.place = sized(&b.place, gone.max(0.001));
        // (Asleep its beak hangs down behind it.)
        b = b.before(rig, &[Part::FootL, Part::FootR, Part::BeakTop, Part::BeakLow], cam);
        b.draw(rig, cam);
        if self.page > 0.0 && self.page < 1.0 {
            toys::page(rig, &within(&b.place, Affine3A::from_quat(turned(0.0, PI, 0.0))), b.open, smooth(0.0, 1.0, self.page), cam);
        }
        if self.marked {
            // It comes out at the top, and hangs down over the back of it, to us.
            let line = [vec2(0.22, 0.045), vec2(0.315, 0.035), vec2(0.335, -0.030), vec2(0.300, -0.075), vec2(0.21, -0.080), vec2(0.12, -0.078)].map(|p| spot(&b.place, vec3(0.055, p.x, p.y)));
            popup::ribbon(rig, &line, 0.042 * self.there * gone, cam);
        }
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam, gone: f32) {
        if self.there > 0.02 {
            super::ends::shadow(c, body, cam, &self.book(), self.there.min(1.0) * gone);
        }
    }
    /// The wings lie on its edges.
    fn reach(&self) -> [Reach; 2] {
        let grip = smooth(0.7, 1.0, self.there) * (1.0 - self.shut);
        [1.0f32, -1.0].map(|s| Reach { to: vec3(0.57 * s, 0.50, 0.84), along: vec3(0.4 * s, 0.9, 0.2), out: vec3(0.2 * s, 0.2, 1.0), round: 0.0, grip })
    }
}
/// Eyes run along a line in small jumps, and back in a large one; its head goes along with them, but that does not jump.
fn line(t: f32) -> [f32; 2] {
    let u = (t / 1.7).fract() * 5.0;
    let eyes = if u < 4.0 { 0.75 - 0.50 * u.floor() } else { lerp(-0.75, 0.75, smooth(4.0, 4.25, u)) };
    [eyes, 0.75 - 1.50 * smooth(0.3, 3.6, u) * smooth(5.0, 4.0, u)]
}
/// Sits behind the book and reads.
#[optimize(size)]
fn reading(p: &mut Pose, t: f32, k: f32) {
    seat(p, k);
    let [eyes, head] = line(t);
    face(p, &mien::SMILE.strong(0.6), eyes, -0.95, k);
    nods(p, -0.17, 0.05 * head, 0.0, k);
    p.lean.x -= 0.04 * k;
    p.curious *= 1.0 - k;
}
fn times(c: &Ctx) -> u32 {
    find("read").map_or(0, |k| c.memory.deeds[k].times)
}

/// "Yesterday" it knows exactly. It takes out the book, and that opens where the ribbon is.
#[derive(Default)]
pub struct Next {
    own: Own,
    packs: f32,
}
impl Act for Next {
    fn name(&self) -> &'static str {
        "read.next"
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let t = c.t;
        let (comes, goes) = (part(0.08, 0.34, t), smooth(2.70, 2.92, t));
        self.own = Own { there: back_out(comes) * (1.0 - goes), shut: 1.0 - smooth(0.36, 0.56, t) + smooth(2.42, 2.62, t), times: times(c), marked: true, ..Own::default() };
        let k = smooth(0.05, 0.30, t) * smooth(2.98, 2.72, t);
        reading(c.pose, t, k);
        let p = &mut *c.pose;
        let you = hold(t - 1.05, 1.35, 0.12, 0.15);
        face(p, &mien::SMUG, 0.0, 0.10, you * k);
        nods(p, 0.24, 0.0, 0.10, you);
        p.squash += 0.03 * you - 0.05 * bump(part(0.02, 0.20, t));
        if c.at(0.70) {
            tale::tell(c, "read");
        }
        c.score(t - c.dt, t, &[(0.10, Pop, 1.2, 0.4), (0.44, Rustle, 1.5, 0.6), (2.52, Thud, 1.8, 0.4)]);
        if t > 3.0 { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.packs < 0.28 && self.own.there > 0.02
    }
    fn reach(&self) -> [Reach; 2] {
        self.own.reach()
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.own.draw(rig, 1.0 - smooth(0.0, 0.26, self.packs), cam);
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        self.own.ground(c, body, cam, 1.0 - smooth(0.0, 0.2, self.packs));
    }
}

/// When nobody looks it reads: line by line, with a finger so to say. Somebody comes near, and the book is upside down, and it has been
/// asleep all the time.
#[derive(Default)]
pub struct Alone {
    own: Own,
    /// Its own time; how much it is caught, and for how long; the last page it turned, seconds ago.
    t: f32,
    caught: f32,
    for_: f32,
    turned: f32,
    packs: f32,
}
const READS: f32 = 24.0;
/// So near a pointer is somebody (pixels at 100%).
const NEAR: f32 = 160.0;
impl Act for Alone {
    fn name(&self) -> &'static str {
        "read.alone"
    }
    fn pace(&self) -> f32 {
        if (0.02..0.98).contains(&self.caught) || self.own.page > 0.0 || self.t < 1.0 { 60.0 } else { 20.0 }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let mid = c.spot - Vec2::new(0.0, 0.9 * c.unit);
        let near = c.hand.pointer.is_some_and(|p| p.distance(mid) < NEAR * c.area.scale) && c.world.quiet < 8.0;
        // (It does not hold out for ever: then it looks whether they are gone.)
        self.for_ = if near { self.for_ + c.dt } else { 0.0 };
        let hides = near && self.for_ < 6.0 && self.t > 0.8 && self.t < READS;
        glide(&mut self.caught, if hides { 1.0 } else { 0.0 }, if hides { 0.045 } else { 0.11 }, c.dt);
        self.t += c.dt * (1.0 - self.caught) + if near && !hides { c.dt } else { 0.0 };
        self.turned += c.dt * (1.0 - self.caught);
        if self.turned > 5.4 && self.t > 2.0 && self.t < READS - 1.5 {
            self.turned = 0.0;
        }
        let (t, x) = (self.t, self.caught);
        let k = smooth(0.0, 0.4, t) * smooth(READS + 0.9, READS + 0.5, t);
        let page = if self.t > 2.0 { part(0.0, 0.6, self.turned) } else { 0.0 };
        self.own = Own {
            there: back_out(part(0.10, 0.45, t)) * smooth(READS + 0.75, READS + 0.35, t),
            shut: 1.0 - smooth(0.45, 0.75, t) + smooth(READS, READS + 0.25, t),
            over: x,
            page: if page < 1.0 { page } else { 0.0 },
            times: times(c),
            marked: false,
        };
        reading(c.pose, t, k);
        let p = &mut *c.pose;
        // Every page has something to nod at.
        let after = self.turned - 1.6;
        p.head.x -= 0.09 * (bump(part(0.0, 0.3, after)) + bump(part(0.36, 0.66, after)));
        face(p, &mien::CURIOUS, 0.1, -0.9, k * hold(self.turned - 2.6, 1.2, 0.15, 0.3) * (1.0 - x));
        // Asleep. Deeply. One lid is not quite shut.
        mien::ASLEEP.on(p, x);
        nods(p, -0.10, 0.0, 0.16, x);
        p.crane.y -= 0.03 * x;
        let peep = x * hold(self.for_ - 1.7, 0.7, 0.12, 0.15);
        if peep > 0.0 {
            let e = mien::KEEN.face.eye[0];
            let own = &mut p.face.eye[0];
            *own = own.mix(e, peep);
            p.face.look = [0.2, 0.1];
        }
        if t > READS + 1.0 || c.t > 44.0 { Flow::Done } else { Flow::Stay }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.packs < 0.28 && self.own.there > 0.02
    }
    fn reach(&self) -> [Reach; 2] {
        self.own.reach()
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.own.draw(rig, 1.0 - smooth(0.0, 0.26, self.packs), cam);
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        self.own.ground(c, body, cam, 1.0 - smooth(0.0, 0.2, self.packs));
    }
}

/// They work, and it reads: a page every eight or nine seconds. They stop, and it looks up.
#[derive(Default)]
pub struct Along {
    beside: Beside,
    own: Own,
    packs: f32,
}
const PAGE: f32 = 8.5;
impl Act for Along {
    fn name(&self) -> &'static str {
        "read.along"
    }
    fn pace(&self) -> f32 {
        let still = self.own.page == 0.0 && self.own.there >= 1.0 && (self.beside.up() < 0.02 || self.beside.up() > 0.98);
        if still { 12.0 } else { crate::pace::USUAL }
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let goes = self.beside.step(c);
        let (t, up, there) = (self.beside.t(), self.beside.up(), self.beside.there());
        let v = t % PAGE;
        let page = if t > PAGE { part(0.0, 0.9, v) } else { 0.0 };
        self.own = Own { there: smooth(0.1, 0.6, t) * there, shut: 1.0 - smooth(0.6, 1.1, t) * smooth(0.55, 0.95, there), over: 0.0, page: if page < 1.0 { page } else { 0.0 }, times: times(c), marked: false };
        reading(c.pose, 0.6 * t, there);
        let p = &mut *c.pose;
        p.face.smile += 0.2 * hold(v - 3.0, 2.0, 0.5, 0.6);
        // Are you done?
        face(p, &mien::SMILE, 0.0, 0.15, up * there);
        nods(p, 0.20, 0.0, 0.09, up * there);
        wings(p, p.wing[0].raise, p.wing[0].swing);
        if goes { Flow::Stay } else { Flow::Done }
    }
    fn pack(&mut self, dt: f32) -> bool {
        self.packs += dt;
        self.packs < 0.28 && self.own.there > 0.02
    }
    fn reach(&self) -> [Reach; 2] {
        self.own.reach()
    }
    fn props(&self, rig: &mut Rig, cam: &Cam) {
        self.own.draw(rig, 1.0 - smooth(0.0, 0.26, self.packs), cam);
    }
    fn ground(&self, c: &mut Canvas, body: &Canvas, cam: &Cam) {
        self.own.ground(c, body, cam, 1.0 - smooth(0.0, 0.2, self.packs));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rig::TILT;
    use crate::soft::Soft;

    /// It lies on the forehead: not in it, and not in the air before it. Also when it swings.
    #[test]
    fn the_ribbon_lies_on_its_forehead() {
        let (mut rig, cam) = (Rig::new(), Cam::new(400.0, 600.0, 200.0, TILT));
        rig.bend(&Pose::default(), &Soft::default(), &cam);
        for sway in [-0.35, 0.0, 0.35] {
            let mut seen = 0;
            for p in hangs(sway, 1.0)[1..].iter().chain(&stub(1.0)[1..]) {
                let at = cam.at(*p);
                // (The uppermost ones come down from the knot, and behind some of them there is nothing of its head.)
                let Some((Region::Head, skin, out)) = rig.pick(at.x, at.y) else { continue };
                let (off, most) = ((*p - skin).dot(out), if p.z < 0.3 { 0.09 } else { 0.045 });
                assert!((0.0..most).contains(&off), "{p} is {off} before {skin}, sway {sway}");
                seen += 1;
            }
            assert!(seen >= 6, "{seen}");
        }
    }
}
