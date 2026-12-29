//! Its bed: frame, mattress, quilt, pillow, nightcap, lamp. Everything is shaped and printed by formula, once, when it
//! is first needed, or little by little while it is awaited (slow.rs); what stands still is then kept as two pictures, one
//! behind and one in front of the sleeper.
pub mod bits;
pub mod clay;
pub mod field;
pub mod frame;
pub mod light;
pub mod linen;
pub mod prints;
pub mod quilt;
pub mod sleeper;
pub mod slow;
pub mod stage;
pub mod still;
#[cfg(test)]
mod tests;

use crate::canvas::Canvas;
use crate::light::{Ball, Recipe, GLOSSY, SATIN, SOFT};
use crate::look;
use crate::mesh::{normals, Mesh, Texture};
use crate::raster::hex;
use crate::rig::{Cam, Hook, Paint, Part, Rig};
use crate::util::smooth;
use field::Field;
use glam::{Affine3A, Mat3, Vec2, Vec3};
use light::{colours, look_around, Glow, Studio};
use sleeper::{affine, draped, rough, seen, tugged, Out};
use slow::{now, pause, Slow};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;
use still::{alike, at_home, spot, Photo, Slide};

pub use sleeper::lying;

// The photographs that had to be taken when they were already needed, each with the size of the duck.
#[cfg(test)]
thread_local! { static LATE: RefCell<Vec<f32>> = const { RefCell::new(vec![]) } }

/// How the bed stands to us, and how far we look down on it.
pub fn yaw() -> f32 { 0.52 }
pub fn tilt() -> f32 { 0.50 }
/// Top of the mattress above the floor; half its width; its foot and its head.
pub const TOP: f32 = 0.43;
pub const HALF: f32 = 0.95;
pub const FOOT: f32 = 1.00;
pub const HEAD: f32 = -1.20;

/// From the bed's axes to the stage.
pub fn place() -> Affine3A {
    Affine3A::from_rotation_y(yaw())
}

/// How far the picture of the bed goes from its spot, in duck units: left, right, up, down. The glow of the lamp ends
/// just inside of it.
pub fn room() -> [f32; 4] {
    [2.2, 1.8, 2.1, 0.9]
}

/// Something on or around the bed.
#[derive(Clone)]
pub struct Thing {
    /// In the bed's axes; its colours are what the light makes of `dye`.
    pub m: Mesh,
    pub dye: Vec<Vec3>,
    pub tex: Option<Rc<Texture>>,
    /// Nap that catches the light at the edges; polish.
    pub fuzz: f32,
    pub shine: f32,
    /// The lamp's own shade: light comes through it.
    pub lamp: bool,
    /// Stands in the way of light.
    pub solid: bool,
    /// Part of the duck: painted as that.
    pub flesh: bool,
    /// To be looked at by itself (see `show`).
    pub name: &'static str,
    /// How much of the sky, the window and the lamp each corner sees.
    pub sees: Vec<[f32; 3]>,
    /// Its colours in each light of the room, of what moves only: there are those of the two that it is between.
    tone: [Vec<Vec3>; LITS],
}

impl Thing {
    pub fn new(m: Mesh, dye: Vec<Vec3>) -> Thing {
        let sees = vec![[1.0; 3]; m.pos.len()];
        Thing { m, dye, tex: None, fuzz: 0.0, shine: 0.0, lamp: false, solid: true, flesh: false, name: "", sees, tone: Default::default() }
    }
    pub fn of(m: Mesh, c: u32) -> Thing {
        let dye = vec![hex(c); m.pos.len()];
        Thing::new(m, dye)
    }
    /// Too thin, too small or too low to keep light from anything.
    fn slight(mut self) -> Thing {
        self.solid = false;
        self
    }
    pub fn cloth(mut self, fuzz: f32) -> Thing {
        self.fuzz = fuzz;
        self
    }
    /// Some of its triangles, and the corners they need.
    fn only(&self, idx: Vec<u32>) -> Thing {
        let mut new = vec![u32::MAX; self.m.pos.len()];
        let mut t = Thing { m: Mesh::default(), dye: vec![], sees: vec![], tone: Default::default(), ..self.clone() };
        for i in idx {
            let i = i as usize;
            if new[i] == u32::MAX {
                new[i] = t.m.pos.len() as u32;
                t.m.pos.push(self.m.pos[i]);
                t.m.nrm.push(self.m.nrm[i]);
                if let Some(uv) = self.m.uv.get(i) { t.m.uv.push(*uv) }
                t.dye.push(self.dye[i]);
                t.sees.push(self.sees[i]);
            }
            t.m.idx.push(new[i]);
        }
        t
    }
    fn tris(&self) -> impl Iterator<Item = light::Tri> + '_ {
        self.m.idx.chunks_exact(3).map(|k| [0, 1, 2].map(|i| self.m.pos[k[i] as usize]))
    }
    fn called(mut self, name: &'static str) -> Thing {
        self.name = name;
        self
    }
    fn wear(mut self, t: &Rc<Texture>, uv: impl Fn(Vec3, Vec3) -> Vec2) -> Thing {
        self.m.uv = self.m.pos.iter().zip(&self.m.nrm).map(|(p, n)| uv(*p, *n)).collect();
        self.tex = Some(t.clone());
        self
    }
    fn polished(mut self, k: f32) -> Thing {
        self.shine = k;
        self
    }
    fn moved(mut self, a: &Affine3A) -> Thing {
        for p in &mut self.m.pos { *p = a.transform_point3(*p) }
        for n in &mut self.m.nrm { *n = a.transform_vector3(*n).normalize_or(Vec3::Y) }
        self
    }
}

/// What moves in this moment.
#[derive(Clone, Default)]
pub struct Moment {
    /// Air in the belly, 0 to 1.
    pub breath: f32,
    /// How far each foot pushes the quilt up, on top of where it lies.
    pub feet: [f32; 2],
    /// How far the quilt is still from being drawn up: 0 at the chest, 1 folded over the feet, `LOOSE` at the foot.
    pub pull: f32,
    /// How firmly the duck has the upper edge of the quilt in its beak, 0 to 1.
    pub bite: f32,
    /// How far its feet are stretched out under the quilt while it sits there: that lies over them, and nobody sees them. 0:
    /// they are out.
    pub legs: f32,
    /// How much of the near wing is still under it.
    pub under: f32,
    /// Fingers draw at that wing where it lies: the spot they hold (the duck's axes at rest), and how far that goes (bed axes).
    pub tug: Option<(Vec3, Vec3)>,
    /// Both wings are out and move by themselves: none of them lies on it.
    pub free: bool,
    /// How far it has turned the back of its head to us.
    pub turned: f32,
    /// Pressed in or drawn along: where (bed axes), which way and how far, how wide around.
    pub dents: Vec<(Vec3, Vec3, f32)>,
    /// The same for the mattress.
    pub sink: Vec<(Vec3, Vec3, f32)>,
    /// Fingers are on the duck: so far the flesh under a place of the quilt goes with them (bed axes), and the quilt with
    /// the flesh. None: nobody touches it.
    pub flesh: Option<Rc<dyn Fn(Vec3) -> Vec3>>,
    /// The same for the cap on its head: in its own axes, as those of the hook it sits on.
    pub skull: Option<Rc<dyn Fn(Vec3) -> Vec3>>,
    /// Fingers are on the duck: where a spot of it (at rest, see look.rs) would lie without them (bed axes).
    pub lies: Option<Rc<dyn Fn(Vec3) -> Vec3>>,
    /// They have let it go, and it swings.
    pub loose: bool,
}

impl Moment {
    /// How far breath and feet lift a place of the quilt.
    fn ease(p: Vec3) -> [f32; 3] {
        let foot = |x: f32| (-((p.x - x) / 0.20).powi(2) - ((p.z - quilt::FEET.y) / 0.19).powi(2)).exp();
        [0.055 * (-(p.x / 0.66).powi(2) - ((p.z - 0.24) / 0.52).powi(2)).exp(), foot(quilt::FEET.x), foot(-quilt::FEET.x)].map(|w| w * hold(p))
    }
    /// Moves the corners of the quilt from where they lie at rest. `ease`: of each corner, if it is known already.
    fn give(&self, pos: &mut [Vec3], ease: Option<&[[f32; 3]]>) {
        let dents: Vec<_> = self.dents.iter().filter(|d| d.1.length_squared() > 1e-6).collect();
        // On its way up it is laid over the flesh as that is drawn already (see `Kit::sheet`).
        let own = 1.0 - laid(self.pull);
        for (i, p) in pos.iter_mut().enumerate() {
            let w = ease.map_or_else(|| Self::ease(*p), |e| e[i]);
            let mut d = Vec3::Y * (self.breath * w[0] + self.feet[0] * w[1] + self.feet[1] * w[2]);
            if !dents.is_empty() { d += Self::dent(&dents, *p) * hold(*p) }
            if let Some(flesh) = &self.flesh {
                // Its lower end is tucked in, so it does not go far that way; and there is a mattress under it.
                let go = flesh(*p) * (hold(*p) * own);
                d += Vec3::new(go.x, go.y.max(-0.6 * (p.y - TOP).max(0.0)), go.z.min(go.z * 0.35));
            }
            *p += d;
        }
    }
    /// Does its chest come out from under the hem of the quilt? Fingers draw it up there; or they have let it go, and the hem sinks
    /// with it from its chin. (Drawn the other way it goes further below the hem, and must not shine through.)
    fn bares(&self) -> bool {
        self.flesh.as_ref().is_some_and(|f| self.loose || [-0.4, 0.0, 0.4].iter().any(|x| f(Vec3::new(*x, TOP + 0.6, 0.06)).z < -0.002))
    }
    /// The mattress under somebody's weight.
    fn soft(&self, pos: &mut [Vec3]) {
        let dents: Vec<_> = self.sink.iter().collect();
        for p in pos { *p += Self::dent(&dents, *p) * smooth(TOP - 0.28, TOP - 0.08, p.y) }
    }
    fn dent(dents: &[&(Vec3, Vec3, f32)], p: Vec3) -> Vec3 {
        let mut d = Vec3::ZERO;
        for (at, by, wide) in dents {
            let r = (p - *at).length() / *wide;
            // What is pressed in here swells up around it.
            d += *by * ((-r * r).exp() - 0.22 * (-(r - 1.7).powi(2) * 2.0).exp());
        }
        d
    }
}

/// Cloth over a body, stretched from its highest spots like a tent.
fn tent(body: &[light::Tri]) -> quilt::Hill {
    // (The smoothing cuts a little off the top.)
    let bare = quilt::Hill::of(body, TOP);
    bare.clone().cover(0.9).tuck().raised(&bare, 1.0)
}

/// How much of the quilt lies over the body as it is just now, and not as it is asleep: `pull` as in `Moment`.
fn laid(pull: f32) -> f32 {
    smooth(0.0, 0.30, pull)
}

/// Folded at the foot of the bed the quilt is so far down (see `Moment::pull`): whoever sits in the bed has room before it.
pub const LOOSE: f32 = 1.2;

/// Under the rim of the upper half of its beak, just before the lower one: there it holds the quilt. `x`: so far to the side
/// of the tip (see `Hook::Beak`).
fn mouth(x: f32) -> Vec3 {
    Vec3::new(x, -0.056 + 1.1 * x * x, -0.041 - 2.4 * x * x)
}

/// The rim of the upper half of its beak as we see it: from left to right, each place to the right, up, and towards us.
/// While it has the quilt in its beak, that lies under it: whatever of it is before the rim is pressed down below that.
struct Rim([Vec3; 9]);

impl Rim {
    /// `home`: from the stage to the bed's axes.
    fn of(rig: &Rig, home: impl Fn(Vec3) -> Vec3) -> Rim {
        let beak = rig.hook(Hook::Beak);
        Rim(std::array::from_fn(|k| {
            let x = 0.06 * k as f32 - 0.24;
            Self::seen(home(beak.transform_point3(Vec3::new(x, 1.1 * x * x - 0.028, -2.6 * x * x))))
        }))
    }
    /// A place of the bed as the camera sees it: right, up, near.
    fn seen(p: Vec3) -> Vec3 {
        turn(yaw(), tilt()) * p
    }
    fn press(&self, pos: &mut [Vec3]) {
        const SOFT: f32 = 0.05;
        for p in pos {
            let q = Self::seen(*p);
            let k = self.0.iter().rposition(|r| r.x <= q.x).unwrap_or(0).min(self.0.len() - 2);
            let (a, b) = (self.0[k], self.0[k + 1]);
            let t = (q.x - a.x) / (b.x - a.x).max(1e-3);
            let rim = a.lerp(b, t.clamp(0.0, 1.0));
            // Beside the beak it rises again.
            let beside = (q.x - rim.x).abs();
            let over = q.y - rim.y - beside * 1.6 + SOFT;
            if over > 0.0 { p.y -= (over - SOFT * (1.0 - (-over / SOFT).exp())) * smooth(-0.06, 0.0, q.z - rim.z) / tilt().cos() }
        }
    }
}

/// The lower end of the quilt is tucked in: there it holds.
fn hold(p: Vec3) -> f32 {
    smooth(FOOT, FOOT - 0.30, p.z)
}

/// What lies in the bed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    Asleep,
    /// Made: the quilt is drawn up over nobody.
    Made,
    /// Turned down, ready to get in.
    Empty,
}

/// The light in the room: the sun, the bedside lamp, or what comes in through the window at night.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Lit {
    Day = 0,
    Lamp,
    Moon,
}
const LITS: usize = 3;

impl Lit {
    fn glow(self) -> Glow {
        match self { Lit::Day => by_day(), Lit::Lamp => by_lamp(), Lit::Moon => by_moon() }
    }
}

/// Something there is for each light of the room, and mixed for all that lies between two of them. It is made when it is
/// needed, or a little before; and while the light stays as it is, only what is needed is kept.
struct Both<T> {
    lits: [Option<T>; LITS],
    mixed: Option<(f32, T)>,
    /// Pictures since the light last changed.
    calm: u32,
}

impl<T> Default for Both<T> {
    fn default() -> Self {
        Both { lits: [const { None }; LITS], mixed: None, calm: 0 }
    }
}

impl<T> Both<T> {
    /// `k` of the way from the first of the two lights to the second.
    fn at(&mut self, ends: [Lit; 2], k: f32, make: impl Fn(Lit) -> T, mix: impl Fn(&T, &T, f32) -> T) -> &T {
        let pure = k <= 0.0 || k >= 1.0;
        let end = ends[(k > 0.5) as usize];
        if pure {
            self.lits[end as usize].get_or_insert_with(|| make(end));
        } else if self.mixed.as_ref().is_none_or(|m| m.0 != k) {
            for l in ends { self.lits[l as usize].get_or_insert_with(|| make(l)); }
            if let [Some(a), Some(b)] = ends.map(|l| &self.lits[l as usize]) { self.mixed = Some((k, mix(a, b, k))) }
            self.calm = 0;
        }
        self.calm += 1;
        if self.calm == 90 {
            if pure { self.mixed = None; self.keep(&[end]) } else { self.keep(&[]) }
        }
        if pure { self.lits[end as usize].as_ref().unwrap() } else { &self.mixed.as_ref().unwrap().1 }
    }
    fn keep(&mut self, lits: &[Lit]) {
        for l in [Lit::Day, Lit::Lamp, Lit::Moon] { if !lits.contains(&l) { self.lits[l as usize] = None } }
    }
    /// From now on the light is between these two. What there is for one of them already stays.
    fn turn(&mut self, ends: [Lit; 2]) {
        (self.mixed, self.calm) = (None, 0);
        self.keep(&ends);
    }
    /// It will be needed soon in this light, and is not thrown away before. False: it is there already.
    fn ahead(&mut self, l: Lit, make: impl Fn(Lit) -> T) -> bool {
        let new = self.lits[l as usize].is_none();
        if new { (self.lits[l as usize], self.calm) = (Some(make(l)), 90) }
        new
    }
}

/// What stands still, as it was photographed for a place and a size.
struct Shot {
    /// Pixels per duck unit, how far the camera looks down, and where in its pixel the spot is.
    key: [f32; 4],
    /// The camera itself: the other light is photographed with the very same one, or the two do not fit together.
    cam: Cam,
    /// Behind the sleeper, and in front of it.
    still: Both<[Slide; 2]>,
    /// Shadow on the floor, and the lamp's halo: clicks go through.
    shadow: Slide,
    halo: Slide,
}

/// A photograph that is taken before anybody needs it: in which light, of what (see `Kit::photo`), and with which camera. First
/// there are only the colours of all that will be on it.
struct Early {
    what: (Lit, bool, bool),
    cam: Cam,
    dyes: Vec<Vec3>,
    photo: Option<Slide>,
}

/// All of it, made once.
pub struct Kit {
    /// What stands still, behind the sleeper and in front of it: to be photographed.
    back: Vec<Thing>,
    front: Vec<Thing>,
    /// Pillow and its frill; the quilt, its binding, its turned-down head.
    soft: Vec<Thing>,
    /// The near wing as it lies on the quilt.
    wing: Option<Thing>,
    /// In the axes of the hook on its head, and where it is when it sleeps.
    cap: Vec<(Mesh, Thing)>,
    /// What the quilt lies over once it is still; and the body it lies over when it has been drawn down.
    hill: quilt::Hill,
    bare: quilt::Hill,
    white: Rc<Texture>,
    /// The room as it is between two lights, and how far on the way to the second one: how bright the lamp burns, say.
    ends: [Lit; 2],
    glow: f32,
    balls: RefCell<Both<Rc<[Ball; 3]>>>,
    /// What each corner of the duck sees (see `Thing::sees`), and how much of the light is kept from it, in the order of
    /// `Part`. `near`: the corners of the wing on the quilt.
    sees: Vec<[f32; 3]>,
    shade: Vec<f32>,
    near: std::ops::Range<usize>,
    /// What of the duck is drawn (see `Out`), and the same with its chest: each list is made when it is first needed.
    seen: [[OnceCell<Rc<[u32]>>; 2]; 6],
    /// The pillow just around the head: only there it can hide any of it. The rest is on the still picture.
    rest: Vec<Thing>,
    /// The foot half of its near side: a corner of the quilt hangs down behind that. (Nothing that moves is ever behind the other half while
    /// somebody sleeps in it.) The photograph shows it, in whatever light: so it is no more than a hole.
    side: Option<Mesh>,
    /// For each corner of that, and of the whole pillow: the corner of the head beside it, and how far it goes with that, 0 to 1.
    beside: [OnceCell<Vec<(u32, f32)>>; 2],
    /// The patchwork with fewer corners, for the usual size.
    small: Option<Thing>,
    /// How breath and feet move the corners of the quilt (`soft[QUILT..]`), of `small`, and of the wing.
    ease: Vec<Vec<[f32; 3]>>,
    shot: RefCell<Option<Shot>>,
    early: RefCell<Vec<Early>>,
    work: RefCell<Mesh>,
    /// What is only needed while somebody gets in and out.
    extra: OnceCell<stage::Extra>,
    /// There is all that is needed for whoever lies in it (see `Kit::lies`); and the print of the rug, as long as that is being made.
    whole: bool,
    print: Option<Slow<Rc<Texture>>>,
}
/// So many steps it takes to make one for a sleeper (see `Kit::slowly`), and what is needed right after that (see `Kit::more`).
pub const STEPS: usize = 109;
pub const MORE: usize = 28;
/// Where the quilt begins in `Kit::soft`.
const QUILT: usize = 2;
/// How far the lamp's glow reaches into the air, in duck units: less than there is of the picture beside it (see `room`).
const HALO: f32 = 0.62;

/// The duck at rest: its pieces in the order of `Part`, the top of its head, and where its near wing ends. While its bed is being
/// made it goes on moving, and every picture bends it anew.
struct Duck {
    flesh: Vec<Mesh>,
    crown: Vec3,
    tip: Vec3,
}

impl Duck {
    fn of(rig: &Rig) -> Duck {
        let all = [Part::Skin, Part::BeakTop, Part::BeakLow, Part::WingL, Part::WingR, Part::FootL, Part::FootR, Part::Tuft];
        Duck { flesh: all.map(|p| rig.flesh(p).clone()).into(), crown: rig.hook_rest(Hook::Crown), tip: rig.hook_rest(Hook::WingR) }
    }
    fn flesh(&self, part: Part) -> &Mesh {
        &self.flesh[part as usize]
    }
}

impl Kit {
    /// `night`: the lamp burns; else it is daylight.
    pub fn new(rig: &Rig, night: bool, scene: Scene) -> Kit {
        now(Self::made(Duck::of(rig), lights_at(night), 1.0, scene, true))
    }
    /// For somebody who is still on the way to bed: it takes `STEPS` steps, and each is short enough for a picture. The light is
    /// so far on its way from one to another (see `between`).
    pub fn slowly(rig: &Rig, ends: [Lit; 2], k: f32) -> Slow<Kit> {
        Slow::new(Self::made(Duck::of(rig), ends, step(k), Scene::Asleep, false))
    }
    async fn made(duck: Duck, ends: [Lit; 2], glow: f32, scene: Scene, whole: bool) -> Kit {
        let wood = Rc::new(prints::wood().await);
        let ticking = Rc::new(prints::ticking().await);
        let stripes = Rc::new(prints::stripes().await);
        let pose = lying();
        let back = place().inverse();
        let head = back * affine(&pose, look::EYE[1]);
        let inv = head.inverse();
        let asleep = scene == Scene::Asleep;
        // Without a head in it the down has risen again: only a shallow hollow is left.
        let spare = if asleep { 0.0 } else { 0.13 };
        let skull = move |p: Vec3| look::skin(inv.transform_point3(p)) + spare;
        let (mut behind, front) = frame::planks(&wood);
        behind.extend(linen::mattress().await.into_iter().map(|t| t.called("mattress")));
        behind.extend(bits::slippers().into_iter().map(|t| t.called("slippers")));
        behind.extend(bits::stool().into_iter().map(|t| t.called("stool")));
        behind.extend(bits::lamp().into_iter().map(|t| t.called("lamp")));
        let mut rug = bits::rug().called("rug").slight();
        if whole { rug.tex = Some(bits::plaits(ground(&behind.iter().chain(&front).collect::<Vec<_>>())).await) }
        behind.push(rug);
        let mut soft: Vec<Thing> = linen::pillow(&skull, &ticking).into_iter().map(|t| t.called("pillow")).collect();
        let body = if asleep { rough(&pose, false).await } else { vec![] };
        let hill = if asleep { quilt::Hill::of(&body, TOP + 0.01).cover(0.7).feet() } else { quilt::Hill::flat(quilt::LOW) }.tuck();
        let pull = match scene { Scene::Asleep => 0.0, Scene::Made => -0.42, Scene::Empty => 0.62 };
        let sheet = quilt::Sheet::over(&hill.clone().sunk(pull), pull);
        let prints = [Rc::new(prints::patches().await), Rc::new(prints::lining(quilt::lining()).await)];
        soft.extend(cover(&sheet, if scene == Scene::Empty { 1.0 } else { 0.0 }, asleep).into_iter().enumerate().map(|(k, mut t)| {
            if k != 1 { t.tex = Some(prints[k / 2].clone()) }
            t.solid = k == 2;
            t.called("quilt")
        }));
        let (mut cap, mut skin) = (vec![], Thing::new(Mesh::default(), vec![]));
        let mut wing = asleep.then(|| draped(duck.flesh(Part::WingR), duck.tip, &sheet, 0.0));
        if asleep {
            // The top of the head, where the rig fastens a cap.
            let mut top = 2.6;
            while look::skin(Vec3::new(0.0, top, 0.0)) > 0.001 { top -= look::skin(Vec3::new(0.0, top, 0.0)).max(0.0005) }
            cap = linen::cap(&look::skin, top, &head, &stripes).into_iter().map(|t| {
                let m = Mesh { pos: t.m.pos.iter().map(|p| *p - duck.crown).collect(), ..t.m.clone() };
                (m, t.moved(&head).called("cap"))
            }).collect();
            // The duck itself: what keeps the light from it.
            for part in [Part::Skin, Part::BeakTop, Part::BeakLow] {
                let f = duck.flesh(part);
                let pos: Vec<Vec3> = f.pos.iter().map(|p| back.transform_point3(Rig::place(&pose, *p))).collect();
                skin.m.append(&Mesh { nrm: normals(&pos, &f.idx), col: vec![], pos, uv: vec![], idx: f.idx.clone() });
            }
        }
        skin.solid = false;
        // What stands in the way of the light besides the things themselves: the duck, and the quilt with fewer corners.
        let mut others = if asleep { rough(&pose, true).await } else { vec![] };
        others.extend(soft[QUILT].only(quilt::fewer()).tris());
        let mut kit = Kit {
            back: behind,
            front,
            soft,
            wing: None,
            cap,
            hill,
            bare: tent(&body),
            white: Rc::new(prints::plain()),
            ends,
            glow,
            balls: RefCell::default(),
            sees: vec![],
            shade: vec![],
            near: 0..0,
            seen: Default::default(),
            rest: vec![],
            side: None,
            beside: Default::default(),
            small: None,
            ease: vec![],
            shot: RefCell::default(),
            early: RefCell::default(),
            work: RefCell::default(),
            extra: OnceCell::new(),
            whole,
            print: None,
        };
        look_around(&mut kit.back.iter_mut().chain(&mut kit.soft).chain(&mut kit.front).chain(kit.cap.iter_mut().map(|c| &mut c.1)).chain(&mut wing).chain([&mut skin]).collect::<Vec<_>>(), &others, window(), by_lamp().bulb).await;
        pause().await;
        // The far wing lies under the quilt, and so do its feet. Its curl is in the cap: it grows out of the skin, and is as dark
        // there as that is.
        let [far, foot, own] = [Part::WingL, Part::FootL, Part::Skin].map(|p| duck.flesh(p).pos.len());
        let curl: Vec<[f32; 3]> = if asleep {
            let crown: Vec<_> = duck.flesh(Part::Skin).pos.iter().zip(&skin.sees[..own]).filter(|(p, _)| p.y > look::EYE[1] + 0.3).collect();
            duck.flesh(Part::Tuft).pos.iter().map(|q| {
                let near = crown.iter().min_by(|a, b| a.0.distance_squared(*q).total_cmp(&b.0.distance_squared(*q)));
                near.map_or([1.0; 3], |(_, s)| s.map(|v| v + (1.0 - v) * smooth(0.0, 0.20, look::skin(*q))))
            }).collect()
        } else { vec![] };
        kit.sees = skin.sees;
        kit.sees.resize(kit.sees.len() + far, [1.0; 3]);
        kit.near.start = kit.sees.len();
        kit.sees.extend(wing.iter().flat_map(|w| &w.sees));
        kit.near.end = kit.sees.len();
        kit.sees.resize(kit.sees.len() + 2 * foot, [1.0; 3]);
        kit.sees.extend(curl);
        // The middle of the head board shows only while nobody lies in front of it.
        for s in kit.back.iter_mut().filter(|t| t.name == "frame").flat_map(|t| t.m.pos.iter().zip(&mut t.sees)) {
            let k = 0.8 * smooth(0.62, 0.34, s.0.x.abs());
            *s.1 = s.1.map(|v| v + (1.0 - v) * k);
        }
        if let Some(w) = &wing {
            touch(&mut kit.soft, w, |p| {
                // Only the head: the rest of the shape lies elsewhere.
                let q = inv.transform_point3(p);
                look::skin(q) + 0.5 * smooth(look::NECK.y + 0.20, look::NECK.y, q.y)
            });
            // The pillow's upper side only: around the head, and where the tip of the cap lies on it.
            let t = &kit.soft[0];
            let (upper, tip) = (t.m.pos.len() as u32 / 2, kit.cap.last().map_or(Vec3::ZERO, |c| c.1.m.pos.iter().sum::<Vec3>() / c.1.m.pos.len() as f32));
            let near: Vec<bool> = t.m.pos.iter().map(|p| (-0.06..0.12).contains(&skull(*p)) || p.distance(tip) < 0.24).collect();
            kit.rest = vec![t.only(t.m.idx.chunks_exact(3).filter(|k| k[0] < upper && k.iter().any(|i| near[*i as usize])).flatten().copied().collect())];
            kit.side = kit.back.iter().find(|t| t.name == "rail" && t.m.pos[0].x < 0.0).map(|t| {
                blank(&t.only(t.m.idx.chunks_exact(3).filter(|k| k.iter().all(|i| t.m.pos[*i as usize].z > 0.0)).flatten().copied().collect()).m)
            });
            kit.small = Some(kit.soft[QUILT].only(quilt::fewer()));
            kit.ease = kit.soft[QUILT..].iter().chain(&kit.small).chain(&wing).map(|t| t.m.pos.iter().map(|p| Moment::ease(*p)).collect()).collect();
        }
        kit.wing = wing;
        for t in kit.back.iter_mut().chain(&mut kit.front) { t.m.col = vec![] }
        pause().await;
        kit.dip_in_light();
        kit
    }
    /// One thing by itself: nothing around it keeps the light away.
    fn alone(mut self, only: &str) -> Kit {
        // Cap and quilt are open below: there their lining shows.
        let lining = |t: &Thing| {
            let mut m = t.m.clone();
            for (p, n) in m.pos.iter_mut().zip(&mut m.nrm) {
                *p -= *n * 0.02;
                *n = -*n;
            }
            for k in m.idx.chunks_exact_mut(3) { k.swap(0, 1) }
            Thing::of(m, 0xF3E8D2).cloth(0.4).called(t.name)
        };
        if let Some(t) = self.cap.first().map(|c| lining(&c.1)) { self.cap.push((t.m.clone(), t)) }
        self.soft.push(lining(&self.soft[QUILT]));
        let mut all: Vec<&mut Thing> = self.back.iter_mut().chain(&mut self.soft).chain(&mut self.front).chain(self.cap.iter_mut().map(|c| &mut c.1)).filter(|t| t.name == only).collect();
        now(look_around(&mut all, &[], window(), by_lamp().bulb));
        self
    }
    /// Lamplight, or daylight.
    pub fn switch(&mut self, night: bool) {
        self.between(lights_at(night), self.glow);
    }
    /// The light goes from one to another, `k` of the way: as it does when it grows light outside, or when the lamp goes on.
    pub fn between(&mut self, ends: [Lit; 2], k: f32) {
        if ends != self.ends {
            self.ends = ends;
            // What there is for one of them already is used again: as something new, so that everything is drawn anew.
            let extra = self.extra.get();
            for b in [Some(&self.balls), extra.map(|e| &e.right)].into_iter().flatten() {
                let mut b = b.borrow_mut();
                b.turn(ends);
                for b in b.lits.iter_mut().flatten() { *b = Rc::new((**b).clone()) }
            }
            for (set, s) in [(false, Some(&self.shot)), (true, extra.map(|e| &e.shot))] {
                let Some(s) = s.and_then(|s| s.take()) else { continue };
                for (l, two) in [Lit::Day, Lit::Lamp, Lit::Moon].into_iter().zip(s.still.lits).filter(|s| ends.contains(&s.0)) {
                    let two = two.into_iter().flatten().zip([false, true]);
                    self.early.get_mut().extend(two.map(|(photo, front)| Early { what: (l, set, front), cam: s.cam, dyes: vec![], photo: Some(photo) }));
                }
            }
            self.glow = step(k);
            self.dip_in_light();
        }
        self.glow(k);
    }
    /// Soon it will be as light as that for whoever lies here: what the pictures need for it is made before they do, one thing each
    /// time this is called.
    pub fn awaits(&mut self, l: Lit) {
        let photo = self.shot.borrow().as_ref().is_some_and(|s| s.still.lits[l as usize].is_none() && self.early(&s.cam, l, false));
        if !photo && !self.balls.get_mut().ahead(l, |l| Rc::new(balls_of(l, 1.0))) { self.tones(l); }
    }
    /// The same for what will stand still around whoever is about to lie down: `cam` is the camera that will look at it.
    pub fn poses(&mut self, cam: &Cam) {
        if !self.lies_soon() { self.early(cam, self.ends[(self.level() > 0.5) as usize], false); }
    }
    /// How bright the lamp burns: 0 the room is dark, 1 as bright as it gets. By day it makes no difference. Any value may
    /// be asked for in every picture: only the difference of two finished lights is mixed.
    pub fn glow(&mut self, k: f32) {
        let k = step(k);
        if k != self.glow {
            self.glow = k;
            self.mix();
        }
    }
    /// How far the light is from the first one of `lights` to the second.
    fn level(&self) -> f32 {
        if self.ends[0] != self.ends[1] { self.glow } else { 0.0 }
    }
    /// How bright the lamp burns.
    fn burns(&self) -> f32 {
        if self.ends[1] == Lit::Lamp { self.level() } else { 0.0 }
    }
    fn lights(&self) -> [Glow; 2] {
        self.ends.map(Lit::glow)
    }
    /// Finds the colours of everything that moves, in both lights.
    fn dip_in_light(&mut self) {
        for l in [Lit::Day, Lit::Lamp, Lit::Moon] {
            if self.ends.contains(&l) { self.tones(l); } else { for t in self.moving() { t.tone[l as usize] = vec![] } }
        }
        self.mix();
    }
    fn moving(&mut self) -> impl Iterator<Item = &mut Thing> {
        // (Whoever gets in and out sees pillow and quilt in another shape every time: see `perform`.)
        self.soft.iter_mut().chain(&mut self.rest).chain(&mut self.small).filter(|_| self.whole).chain(self.cap.iter_mut().map(|c| &mut c.1))
    }
    /// Somebody lies in it, and everything is there that `draw` and `still` need for that. (Whoever is only on the way to bed gets
    /// it without the shade of the slippers on the rug, and without the light on a quilt that lies there quietly.)
    pub fn lies(&mut self) {
        while self.lies_soon() {}
    }
    /// One thing of that. False: it is all there.
    fn lies_soon(&mut self) -> bool {
        if let Some(k) = self.back.iter().position(|t| t.name == "rug" && t.tex.is_none()) {
            let shade = || ground(&self.back.iter().filter(|t| t.name != "rug").chain(&self.front).collect::<Vec<_>>());
            let print = self.print.get_or_insert_with(|| Slow::new(bits::plaits(shade())));
            if let Some(t) = print.go() { (self.back[k].tex, self.print) = (Some(t), None) }
            return true;
        }
        let new = !self.whole;
        if new {
            self.whole = true;
            self.dip_in_light();
        }
        new
    }
    /// The same in one of them. False: they are there already.
    fn tones(&mut self, l: Lit) -> bool {
        let (g, turn, mut new) = (l.glow(), turn(yaw(), tilt()), false);
        for t in self.moving().filter(|t| t.tone[l as usize].is_empty()) { (t.tone[l as usize], new) = (colours(t, &turn, &g).collect(), true) }
        new
    }
    /// Turns the lamp up as far as it burns.
    fn mix(&mut self) {
        let (k, [a, b]) = (self.level(), self.ends.map(|l| l as usize));
        for t in self.moving() {
            if k == 0.0 { t.m.col.clone_from(&t.tone[a]) } else { t.m.col.clear(); t.m.col.extend(t.tone[a].iter().zip(&t.tone[b]).map(|(a, b)| a.lerp(*b, k))) }
        }
        // (Only the one in its own axes is drawn.)
        for (m, t) in &mut self.cap { m.col = std::mem::take(&mut t.m.col) }
        let from = self.ends.map(|l| if l == Lit::Lamp { 2 } else { 1 });
        let dim = |s: &[f32; 3]| { let d = from.map(|i| dim(s, i)); d[0] + (d[1] - d[0]) * k };
        self.shade = self.sees.iter().map(dim).collect();
    }
    /// What the light of this moment makes of a thing that has just been shaped.
    fn lit(&self, t: &Thing) -> Vec<Vec3> {
        self.lit_by(t, Vec3::ZERO)
    }
    /// The same with the lamp so far away from its place.
    fn lit_by(&self, t: &Thing, off: Vec3) -> Vec<Vec3> {
        let (g, turn, k) = (self.lights().map(|g| Glow { bulb: g.bulb + off, ..g }), turn(yaw(), tilt()), self.level());
        if k == 0.0 { return colours(t, &turn, &g[0]).collect() }
        if k == 1.0 { return colours(t, &turn, &g[1]).collect() }
        colours(t, &turn, &g[0]).zip(colours(t, &turn, &g[1])).map(|(a, b)| a.lerp(b, k)).collect()
    }
    /// The same for a thing that keeps its shape: `dyes` are its colours in each light, as far as they are known.
    fn lit_as(&self, t: &Thing, dyes: &mut [Vec<Vec3>; LITS]) -> Vec<Vec3> {
        let (k, [a, b]) = (self.level(), self.ends);
        for (l, needed) in [(a, k < 1.0), (b, k > 0.0)] { if needed && dyes[l as usize].is_empty() { dyes[l as usize] = dyed(t, l) } }
        let [a, b] = [a, b].map(|l| &dyes[l as usize]);
        if k == 0.0 { a.clone() } else if k == 1.0 { b.clone() } else { a.iter().zip(b).map(|(a, b)| a.lerp(*b, k)).collect() }
    }
    /// The light as it falls on the duck in bed.
    fn ball(&self) -> Rc<[Ball; 3]> {
        self.ball_from(&self.balls, 1.0)
    }
    /// The same for one the lamp is beside, to its left (1) or to its right (-1).
    fn ball_from(&self, balls: &RefCell<Both<Rc<[Ball; 3]>>>, side: f32) -> Rc<[Ball; 3]> {
        balls.borrow_mut().at(self.ends, self.level(), |l| Rc::new(balls_of(l, side)), between).clone()
    }
    /// The things that move, into the picture with the duck.
    pub fn draw(&self, rig: &mut Rig, cam: &Cam, now: &Moment) {
        let bare = smooth(0.0, 0.4, now.pull);
        let ball = &self.ball();
        let hidden = now.under > 0.99;
        // The wing on the quilt goes with it a little way; then the quilt slips away from under it.
        let slips = smooth(0.06, 0.40, now.pull);
        if bare > 0.0 || now.under > 0.0 || now.turned > 0.0 {
            // Without a quilt over it more light falls on the duck, and what lay in the pillow comes to the light when it turns
            // its head; and the wing is bright from the first moment on.
            let (skin, wing) = (1.0 - (0.75 * bare).max(0.9 * now.turned), if hidden { 0.0 } else { (1.0 - smooth(0.0, 0.35, now.under)) * (1.0 - slips) });
            rig.relight(ball, &self.shade.iter().enumerate().map(|(i, s)| s * if self.near.contains(&i) { wing } else { skin }).collect::<Vec<_>>());
        } else {
            rig.relight(ball, &self.shade);
        }
        let out = if now.pull > 0.30 {
            Out::All
        } else if now.turned > 0.97 {
            Out::Back
        } else if now.turned > 0.02 {
            Out::Round
        } else if now.free {
            Out::Arms
        } else if hidden {
            Out::Head
        } else {
            Out::Wing
        };
        let chest = now.bares();
        let some = self.seen[out as usize][chest as usize].get_or_init(|| seen(rig, out, chest));
        rig.veil(some);
        let at = place();
        // What the wing will keep from the light when it lies there, as long as it does not.
        let off = if now.free { 1.0 } else { now.under };
        let wing = self.wing.as_ref().map_or(Vec3::ZERO, |w| w.m.pos.iter().sum::<Vec3>() / w.m.pos.len() as f32);
        let lift = |t: &Thing| -> Vec<[f32; 3]> {
            t.sees.iter().zip(&t.m.pos).map(|(s, p)| {
                let k = (0.7 * bare).max(0.8 * off * (-(*p - wing).length_squared() / 0.10).exp());
                s.map(|v| v + (1.0 - v) * k)
            }).collect()
        };
        // On its way up the quilt is another one in every picture; and what lies bare hides and is hidden.
        let moving = now.pull > 0.0 || hidden;
        if moving {
            for t in &self.soft[..QUILT] {
                let mut b = Thing { sees: lift(t), ..t.clone() };
                b.m.col = self.lit(&b);
                rig.add(&b.m, &at, self.paint(t), cam);
            }
            for t in self.back.iter().filter(|t| t.name == "mattress") {
                let mut b = Thing { sees: lift(t), ..t.clone() };
                b.m.col = self.lit(&b);
                now.soft(&mut b.m.pos);
                rig.add(&b.m, &at, self.paint(t), cam);
            }
            // (Its sides stay in the shade, as they are on the photograph.)
            for t in self.back.iter().filter(|t| t.name == "rail") { rig.add(&blank(&t.m), &at, Paint::HOLE, cam) }
            self.lamp(rig, cam);
            let sheet = self.sheet(rig, cam, now, 1.0, |p| at.inverse().transform_point3(p));
            let rim = (now.bite > 0.0).then(|| Rim::of(rig, |p| at.inverse().transform_point3(p)));
            for (mut t, old) in cover(&sheet, smooth(0.0, 0.25, now.pull), true).into_iter().zip(&self.soft[QUILT..]) {
                t.sees = lift(old);
                t.m.col = self.lit(&t);
                now.give(&mut t.m.pos, None);
                if let Some(r) = &rim { r.press(&mut t.m.pos) }
                rig.add(&t.m, &at, self.paint(old), cam);
            }
            if !hidden && slips < 1.0 && !now.free {
                let (mut w, back) = (draped(rig.flesh(Part::WingR), rig.hook_rest(Hook::WingR), &sheet, now.under).m, at.inverse());
                now.give(&mut w.pos, None);
                for (p, own) in w.pos.iter_mut().zip(rig.now(Part::WingR, cam)) { *p = p.lerp(back.transform_point3(own), slips) }
                w.nrm = normals(&w.pos, &w.idx);
                if let Some((spot, by)) = now.tug { tugged(rig, &mut w, spot, by * (1.0 - slips)) }
                rig.lay(Part::WingR, &w, &at, cam);
            }
        } else {
            for t in &self.rest {
                let home = place().inverse();
                let aside = now.lies.as_deref().map(|lies| Mesh { pos: self.aside(rig, cam, &t.m, false, lies, &home, home.transform_vector3(cam.ahead())), ..t.m.clone() });
                rig.add(aside.as_ref().unwrap_or(&t.m), &at, self.paint(t), cam);
            }
            if let Some(m) = &self.side { rig.add(m, &at, Paint::HOLE, cam) }
            let mut w = self.work.borrow_mut();
            let few = self.small.as_ref().filter(|_| cam.unit < 135.0);
            for (k, t) in self.soft[QUILT..].iter().enumerate() {
                let (t, ease) = match few { Some(f) if k == 0 => (f, self.ease.get(3)), _ => (t, self.ease.get(k)) };
                w.clone_from(&t.m);
                if off > 0.0 { w.col = self.lit(&Thing { sees: lift(t), ..t.clone() }) }
                now.give(&mut w.pos, ease.map(|e| &e[..]));
                rig.add(&w, &at, self.paint(t), cam);
            }
            if let Some(t) = &self.wing {
                let new = (now.under > 0.0).then(|| draped(rig.flesh(Part::WingR), rig.hook_rest(Hook::WingR), &quilt::Sheet::over(&self.hill, 0.0), now.under));
                w.clone_from(&new.as_ref().unwrap_or(t).m);
                now.give(&mut w.pos, self.ease.last().map(|e| &e[..]));
                if let Some((spot, by)) = now.tug { tugged(rig, &mut w, spot, by) }
                rig.lay(Part::WingR, &w, &at, cam);
            }
        }
        self.wear(rig, None, &rig.snug(Hook::Crown), now.skull.as_deref(), cam, 0.8 * now.turned, Vec3::ZERO, |p| at.inverse().transform_point3(p));
    }
    /// Stool and lamp stand before its near side, and before what is drawn anew on it: there the photograph they are on has to be seen. (A
    /// little further away from us than they are: whoever gets in and out, or hangs its cap out of the bed, is before them.)
    fn lamp(&self, rig: &mut Rig, cam: &Cam) {
        let mut cam = *cam;
        cam.near -= 0.25;
        for t in self.back.iter().filter(|t| matches!(t.name, "stool" | "lamp")) { rig.add(&blank(&t.m), &place(), Paint::HOLE, &cam) }
    }
    /// The pillow while fingers draw at its head, or have just let it go: however that swings, the pillow stays behind it.
    /// `m`: all of it, or (not `whole`) the piece just around the head. `lies`: see `Moment`. `home`: from the stage to the bed's
    /// axes. `back`: away from us, in those, and as long as there is a head on it, 0 to 1.
    fn aside(&self, rig: &Rig, cam: &Cam, m: &Mesh, whole: bool, lies: &dyn Fn(Vec3) -> Vec3, home: &Affine3A, back: Vec3) -> Vec<Vec3> {
        let skin = rig.flesh(Part::Skin);
        let beside = self.beside[whole as usize].get_or_init(|| {
            let (pose, bed) = (lying(), place().inverse());
            let at = |p: Vec3| bed.transform_point3(Rig::place(&pose, p));
            let body: Vec<(u32, Vec3)> = (0..).zip(&skin.pos).map(|(i, p)| (i, at(*p))).collect();
            let mid = at(Vec3::Y * look::EYE[1]);
            m.pos.iter().map(|p| {
                // (The far corners need no search.)
                let near = body.iter().filter(|_| p.distance(mid) < 1.6).map(|h| (h.0, h.1.distance_squared(*p))).min_by(|a, b| a.1.total_cmp(&b.1));
                near.map_or((0, 0.0), |(i, d)| (i, smooth(0.30, 0.12, d.sqrt())))
            }).collect()
        });
        let is: Vec<Vec3> = rig.now(Part::Skin, cam).collect();
        m.pos.iter().zip(beside).map(|(p, (i, near))| {
            if *near <= 0.0 { return *p }
            let moved = home.transform_point3(is[*i as usize]).distance(lies(skin.pos[*i as usize]));
            *p + back * (near * moved.min(0.3))
        }).collect()
    }
    /// Its cap, wherever it is, and its `lining`, if that can be seen: `to` from the cap's axes to the stage of the camera,
    /// `home` from there to the bed's axes.
    /// Its light was found for a head on the pillow, looking at us. `clear`: how far that does not hold any more; `lamp`: how
    /// far the lamp is from its place then. `drawn`: how far the flesh under a spot of it is drawn out of its place (see
    /// `Moment::skull`): wool goes along with that.
    #[allow(clippy::too_many_arguments)]
    fn wear(&self, rig: &mut Rig, lining: Option<&Thing>, to: &Affine3A, drawn: Option<&dyn Fn(Vec3) -> Vec3>, cam: &Cam, clear: f32, lamp: Vec3, home: impl Fn(Vec3) -> Vec3) {
        let back = place().inverse();
        for (m, t) in self.cap.iter().map(|c| (&c.0, &c.1)).chain(lining.map(|t| (&t.m, t))) {
            let bent = drawn.map(|d| Mesh { pos: m.pos.iter().map(|p| *p + d(*p)).collect(), ..m.clone() });
            let m = bent.as_ref().unwrap_or(m);
            // (The lining is lit anew every time.)
            if clear <= 0.0 && !m.col.is_empty() {
                rig.add(m, to, self.paint(t), cam);
                continue;
            }
            let mut b = t.clone();
            for v in b.sees.iter_mut().flatten() { *v += (1.0 - *v) * clear }
            b.m.pos = m.pos.iter().map(|p| home(to.transform_point3(*p))).collect();
            b.m.nrm = m.nrm.iter().map(|n| back.transform_vector3(to.transform_vector3(*n)).normalize_or(Vec3::Y)).collect();
            let col = self.lit_by(&b, lamp);
            rig.add(&Mesh { col, ..m.clone() }, to, self.paint(t), cam);
        }
    }
    /// The quilt on its way up or down. It lies over the body as that is bent just now, wherever it is on its way to: so
    /// nothing of it comes through. `body`: how much of one there is in the bed; `home`: from the stage to the bed's axes.
    fn sheet(&self, rig: &Rig, cam: &Cam, now: &Moment, body: f32, home: impl Fn(Vec3) -> Vec3) -> quilt::Sheet {
        let pull = now.pull;
        let part = |part: Part| -> Vec<light::Tri> {
            let (m, at) = (rig.flesh(part), rig.now(part, cam).map(&home).collect::<Vec<_>>());
            m.idx.chunks_exact(3).filter(|k| part != Part::Skin || k.iter().all(|i| m.pos[*i as usize].y < look::NECK.y + 0.02)).map(|k| [0, 1, 2].map(|i| at[k[i] as usize])).collect()
        };
        let mut hill = quilt::Hill::flat(quilt::LOW).tuck();
        if body > 0.0 {
            let mut trunk = part(Part::Skin);
            // Its wings lie at its sides.
            if now.under > 0.0 { trunk.extend([part(Part::WingL), part(Part::WingR)].concat()) }
            hill = hill.raised(&self.hill.clone().sunk(pull).raised(&tent(&trunk), laid(pull)), body);
        }
        hill = hill.raised(&quilt::Hill::flat(quilt::LOW).toes().tuck(), now.legs);
        let sheet = quilt::Sheet::over(&hill, pull);
        if now.bite <= 0.0 { return sheet }
        // The edge is where the beak is, whatever else draws at the cloth afterwards.
        let beak = rig.hook(Hook::Beak);
        sheet.drawn(|x| {
            let to = home(beak.transform_point3(mouth(x)));
            (0..4).fold(to, |p, _| {
                let mut q = [p];
                now.give(&mut q, None);
                p + to - q[0]
            })
        }, now.bite)
    }
    /// All of it or one thing, on a turntable: as many turns as you like, the light stays where it is.
    fn exhibit(&mut self, rig: &mut Rig, cam: &Cam, yaw: f32, only: &str) {
        let turn = turn(yaw, dip(cam));
        let g = self.lights()[1].clone();
        let mut at = Affine3A::from_rotation_y(yaw);
        let all = || self.back.iter().chain(&self.soft).chain(&self.front).chain(self.cap.iter().map(|c| &c.1)).chain(&self.wing).filter(|t| only.is_empty() || t.name == only);
        if !only.is_empty() {
            let (lo, hi) = all().flat_map(|t| &t.m.pos).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
            // It stands on the floor.
            at *= Affine3A::from_translation(-Vec3::new((lo.x + hi.x) * 0.5, lo.y, (lo.z + hi.z) * 0.5));
        }
        rig.relight(&Rc::new(balls_of(self.ends[1], 1.0)), &[]);
        for t in all() {
            let col = if t.flesh { t.dye.iter().zip(&t.sees).map(|(d, s)| *d * (Vec3::ONE - Vec3::new(0.72, 0.92, 1.0) * dim(s, 1 + (self.ends[1] == Lit::Lamp) as usize))).collect() } else { colours(t, &turn, &g).collect() };
            rig.add(&Mesh { col, ..t.m.clone() }, &at, self.paint(t), cam);
        }
    }
    /// What stands still, behind the sleeper (or in front of it).
    pub fn still(&self, c: &mut Canvas, cam: &Cam, front: bool) {
        self.shown(&self.shot, false, c, cam, front);
    }
    /// Nobody gets in or out for a long time now: what is only needed for that can go.
    pub fn settle(&mut self) {
        self.extra.take();
        self.early.get_mut().clear();
    }
    /// It is put away, and gone in a moment: nothing of it stands still any more, so its photographs can go before it does.
    pub fn goes(&mut self) {
        self.shot.take();
        self.early.get_mut().clear();
        if let Some(e) = self.extra.get() { (e.shot.take(), e.dyes.take()); }
    }
    /// Shadow and halo.
    pub fn haze(&self, c: &mut Canvas, cam: &Cam) {
        self.shoot(&self.shot, false, cam);
        if let Some(s) = &*self.shot.borrow() {
            s.shadow.onto(c, spot(cam), 1.0);
            s.halo.onto(c, spot(cam), self.burns());
        }
    }
    /// `set`: without all that moves while somebody gets in and out (see stage.rs).
    fn shown(&self, shot: &RefCell<Option<Shot>>, set: bool, c: &mut Canvas, cam: &Cam, front: bool) {
        self.shoot(shot, set, cam);
        if let Some(s) = &mut *shot.borrow_mut() {
            let own = s.cam;
            s.still.at(self.ends, self.level(), |l| self.photos(&own, l, set).map(|p| Slide::of(&p)), |a, b, k| std::array::from_fn(|i| a[i].mix(&b[i], k)))[front as usize].onto(c, spot(cam), 1.0);
        }
    }
    fn photos(&self, cam: &Cam, l: Lit, set: bool) -> [Photo; 2] {
        [false, true].map(|front| self.photo(cam, l, set, front))
    }
    fn photo(&self, cam: &Cam, l: Lit, set: bool, front: bool) -> Photo {
        let early = self.is_early(cam, (l, set, front));
        if let Some(Early { photo: Some(p), .. }) = &early { return p.photo() }
        #[cfg(test)]
        LATE.with_borrow_mut(|n| n.push(cam.unit));
        let (things, g, turn) = (self.things(set, front), l.glow(), turn(yaw(), tilt()));
        match early {
            Some(e) => Photo::of(&things, &place(), e.dyes, cam),
            None => Photo::of(&things, &place(), things.iter().flat_map(|t| colours(t, &turn, &g)), cam),
        }
    }
    /// Takes that one out of those that were taken early, if it is there and was taken with this camera.
    fn is_early(&self, cam: &Cam, what: (Lit, bool, bool)) -> Option<Early> {
        let mut early = self.early.borrow_mut();
        let k = early.iter().position(|e| e.what == what)?;
        Some(early.swap_remove(k)).filter(|e| alike(&e.cam, cam))
    }
    /// All that is on one of the two photographs.
    fn things(&self, set: bool, front: bool) -> Vec<&Thing> {
        let pillow = if self.rest.is_empty() || set { &[][..] } else { &self.soft[..QUILT] };
        // (As long as the slippers are not there, no shade of theirs is on the rug either.)
        let extra = self.extra.get().filter(|_| set);
        let back = self.back.iter().filter(|t| extra.is_none() || !stage::moves(t) && t.name != "rug").chain(extra.map(|e| &e.rug));
        if front { self.front.iter().collect() } else { back.chain(pillow).collect() }
    }
    /// Goes on with these two photographs for later, one step of four. False: there are both.
    fn early(&self, cam: &Cam, l: Lit, set: bool) -> bool {
        let there = |front: &bool| self.early.borrow().iter().any(|e| e.what == (l, set, *front) && e.photo.is_some() && alike(&e.cam, cam));
        let Some(front) = [false, true].into_iter().find(|f| !there(f)) else { return false };
        let (what, things, g, turn) = ((l, set, front), self.things(set, front), l.glow(), turn(yaw(), tilt()));
        let new = match self.is_early(cam, what) {
            Some(e) => Early { photo: Some(Slide::of(&Photo::of(&things, &place(), e.dyes, cam))), dyes: vec![], ..e },
            None => Early { what, cam: *cam, dyes: things.iter().flat_map(|t| colours(t, &turn, &g)).collect(), photo: None },
        };
        self.early.borrow_mut().push(new);
        true
    }
    fn shoot(&self, shot: &RefCell<Option<Shot>>, set: bool, cam: &Cam) {
        let key = [cam.unit, dip(cam), cam.x - cam.x.floor(), cam.y - cam.y.floor()];
        let mut shot = shot.borrow_mut();
        if shot.as_ref().is_some_and(|s| s.key.iter().zip(&key).all(|(a, b)| (a - b).abs() < 0.02)) { return }
        let l = self.ends[(self.level() > 0.5) as usize];
        let photos = self.photos(cam, l, set);
        let own = at_home(cam);
        let bare = |p: &Photo, x: usize, y: usize| { let (x, y) = (x as i32 + p.at[0], y as i32 + p.at[1]); 1.0 - photos[0].hides(x, y).max(photos[1].hides(x, y)) };
        // The rug keeps the light from the floor: a soft border all around, wider below.
        let half = bits::rug_half() * Vec2::new(1.0, dip(cam).sin()) * cam.unit;
        let mid = own.at(bits::rug_mid()) + Vec2::new(0.0, 0.035 * cam.unit);
        let reach = half * (1.0 + 0.09 * cam.unit / half.y);
        let mut shadow = Photo::around(mid, reach);
        let from = mid - Vec2::new(shadow.at[0] as f32, shadow.at[1] as f32);
        shadow.c.wash(from, reach.x, |p| {
            let d = ((p / half).length() - 1.0) * half.y / cam.unit;
            (0x2A2030, 0.25 * smooth(0.085, -0.03, d).powf(1.6))
        });
        for i in 0..shadow.c.px.len() {
            let k = bare(&shadow, i % shadow.c.w, i / shadow.c.w);
            shadow.c.px[i] = shadow.c.px[i].map(|v| (v as f32 * k) as u8);
        }
        // Mostly in the air: what stands there is lit already.
        let (mid, r) = (own.at(place().transform_point3(bulb())), HALO * cam.unit);
        let mut halo = Photo::around(mid, Vec2::splat(r));
        let from = mid - Vec2::new(halo.at[0] as f32, halo.at[1] as f32);
        let on_things: Vec<f32> = (0..halo.c.px.len()).map(|i| 0.06 + 0.94 * bare(&halo, i % halo.c.w, i / halo.c.w)).collect();
        let w = halo.c.w;
        halo.c.wash(from, r, |p| {
            let d = (p.length() / r).min(1.0);
            let k = (from.y + p.y) as usize * w + (from.x + p.x) as usize;
            (0xFFDFA6, on_things[k] * 0.66 * (1.0 - d * d).powi(2) * (1.0 - 0.45 * d))
        });
        let mut still = Both::default();
        still.lits[l as usize] = Some(photos.map(|p| Slide::of(&p)));
        *shot = Some(Shot { key, cam: *cam, still, shadow: Slide::of(&shadow), halo: Slide::of(&halo) });
    }
    fn paint(&self, t: &Thing) -> Paint {
        if t.flesh { return Paint::SOFT }
        Paint::picture(t.tex.clone().unwrap_or_else(|| self.white.clone()), true)
    }
    /// Memory it keeps, for the corners, the pictures of cloth and wood, and the photographs.
    pub fn bytes(&self) -> usize {
        let all = || self.back.iter().chain(&self.soft).chain(&self.front).chain(&self.rest).chain(&self.small).chain(&self.wing).chain(self.cap.iter().map(|c| &c.1));
        let mut seen: Vec<*const Texture> = vec![];
        let cloth: usize = all().filter_map(|t| t.tex.as_ref()).filter(|t| !seen.contains(&Rc::as_ptr(t)) && { seen.push(Rc::as_ptr(t)); true }).map(|t| t.bytes()).sum();
        let mesh = |m: &Mesh| (m.pos.capacity() + m.nrm.capacity() + m.col.capacity()) * 12 + m.uv.capacity() * 8 + m.idx.capacity() * 4;
        let corners: usize = all().map(|t| mesh(&t.m) + (t.dye.capacity() + t.sees.capacity() + t.tone.iter().map(|c| c.capacity()).sum::<usize>()) * 12).sum::<usize>() + self.cap.iter().map(|c| &c.0).chain(&self.side).map(mesh).sum::<usize>();
        let shot: usize = [Some(&self.shot), self.extra.get().map(|e| &e.shot)].into_iter().flatten().map(|s| s.borrow().as_ref().map_or(0, |s| s.still.lits.iter().flatten().chain(s.still.mixed.iter().map(|m| &m.1)).flatten().chain([&s.shadow, &s.halo]).map(|s| s.bytes()).sum())).sum();
        let b = self.balls.borrow();
        let balls = (b.lits.iter().flatten().count() + b.mixed.iter().count()) * 3 * std::mem::size_of::<[[i16; 4]; 128 * 129]>();
        cloth + corners + shot + balls
    }
    pub fn triangles(&self) -> usize {
        self.back.iter().chain(&self.soft).chain(&self.front).chain(&self.wing).chain(self.cap.iter().map(|c| &c.1)).map(|t| t.m.idx.len() / 3).sum()
    }
}

/// How much of the light things keep from the floor just where they stand. The pictures of `look_around` are too coarse
/// for that, and without it everything hovers. Takes a spot of the stage (x and z).
fn ground(things: &[&Thing]) -> impl Fn(Vec2) -> f32 {
    let field = |high: f32| {
        let mut f = Field::new(Vec2::new(-1.95, -1.65), Vec2::new(1.55, 1.75), 0.025, 0.0);
        f.stamp(things.iter().flat_map(|t| t.tris()).filter(|t| t.iter().all(|p| p.y < high)), |v, _| *v = 1.0);
        f
    };
    // Tight around what touches the floor; wide and faint under all that is low.
    let (tight, wide) = (field(0.085).blur(1, 2), field(0.40).blur(4, 2));
    let back = place().inverse();
    move |p: Vec2| {
        // Window and lamp are at the left: the shade lies a little to the right.
        let q = back.transform_point3(Vec3::new(p.x - 0.022, 0.0, p.y - 0.004));
        let r = back.transform_point3(Vec3::new(p.x - 0.050, 0.0, p.y));
        1.0 - (1.0 - 0.72 * tight.at(q.x, q.z)) * (1.0 - 0.55 * wide.at(r.x, r.z))
    }
}

/// The same between cloth and what lies on it: the wing on the quilt, the head in the pillow and behind the quilt's edge.
/// `head`: how far a spot is from it.
fn touch(soft: &mut [Thing], wing: &Thing, head: impl Fn(Vec3) -> f32) {
    let mut under = Field::new(Vec2::new(-1.10, -0.40), Vec2::new(0.20, 0.90), 0.02, 0.0);
    under.stamp(wing.tris(), |v, _| *v = 1.0);
    let under = under.blur(1, 3);
    for (k, t) in soft.iter_mut().enumerate() {
        for (p, s) in t.m.pos.iter().zip(&mut t.sees) {
            let near = (-(head(*p).max(0.0) / 0.055)).exp();
            let wing = if k >= QUILT { under.at(p.x - 0.026, p.z - 0.022) } else { 0.0 };
            *s = [s[0] * (1.0 - 0.60 * near) * (1.0 - 0.62 * wing), s[1] * (1.0 - 0.45 * near) * (1.0 - 0.85 * wing), s[2] * (1.0 - 0.45 * near) * (1.0 - 0.85 * wing)];
        }
    }
}

/// A shape that is only a hole for the photograph: it needs no colours.
fn blank(m: &Mesh) -> Mesh {
    Mesh { col: vec![Vec3::ZERO; m.pos.len()], uv: vec![], ..m.clone() }
}

/// The colours of a thing in one light of the room.
fn dyed(t: &Thing, l: Lit) -> Vec<Vec3> {
    colours(t, &turn(yaw(), tilt()), &l.glow()).collect()
}

/// How far a camera looks down.
fn dip(cam: &Cam) -> f32 {
    ((cam.at(Vec3::Z * 0.01).y - cam.at(Vec3::ZERO).y) / (0.01 * cam.unit)).clamp(0.0, 1.0).asin()
}

fn turn(yaw: f32, tilt: f32) -> Mat3 {
    Mat3::from_rotation_x(tilt) * Mat3::from_rotation_y(yaw)
}

/// How much of the light is kept from flesh that sees so much of the sky, and of the window (`from` 1) or the lamp (2).
fn dim(sees: &[f32; 3], from: usize) -> f32 {
    ((1.0 - 0.45 * sees[0] - 0.55 * sees[from]) * 0.62).clamp(0.0, 0.8)
}

/// The quilt: patchwork, binding, and the turned-down head. `calm`: how far its folds are smoothed out. `wing`: a wing
/// lies on it.
fn cover(sheet: &quilt::Sheet, calm: f32, wing: bool) -> [Thing; 3] {
    [quilt::top(sheet, calm), quilt::binding(sheet), quilt::cuff(sheet, &|x, far| if wing { sleeper::press(x, far) * (1.0 - calm) } else { 0.0 })]
}

pub fn bulb() -> Vec3 {
    bits::stand() + Vec3::Y * bits::BULB
}

/// Where the daylight comes from, in the bed's axes.
fn window() -> Vec3 {
    turn(yaw(), tilt()).transpose() * Studio::day().lamps[0].dir
}

pub fn by_day() -> Glow {
    Glow { studio: Studio::day(), bulb: bulb(), warm: Vec3::ZERO, far: 1.0, vivid: 1.0 }
}

/// Night, and the lamp is lit.
pub fn by_lamp() -> Glow {
    let mut studio = Studio::day();
    studio.lamps[0].col = Vec3::new(0.30, 0.255, 0.215);
    studio.lamps[1].col = Vec3::new(0.26, 0.235, 0.235);
    studio.sky = Vec3::new(0.30, 0.275, 0.30);
    studio.ground = Vec3::new(0.30, 0.225, 0.185);
    Glow { studio, bulb: bulb() + Vec3::new(0.10, 0.42, 0.45), warm: Vec3::new(1.62, 1.36, 1.06), far: 1.9, vivid: 1.25 }
}

/// Night, and the lamp is off: a little light comes through the window.
pub fn by_moon() -> Glow {
    let mut studio = Studio::day();
    studio.lamps[0].col = Vec3::new(0.200, 0.205, 0.300);
    studio.lamps[1].col = Vec3::new(0.050, 0.050, 0.080);
    studio.sky = Vec3::new(0.150, 0.150, 0.215);
    studio.ground = Vec3::new(0.105, 0.090, 0.130);
    Glow { studio, ..by_day() }
}

/// By day there is no lamp.
fn lights_at(night: bool) -> [Lit; 2] {
    if night { [Lit::Moon, Lit::Lamp] } else { [Lit::Day; 2] }
}

/// Finer steps than these nobody can see.
fn step(k: f32) -> f32 {
    (k.clamp(0.0, 1.0) * 128.0).round() / 128.0
}

/// `k` of the way from one light on the duck to another.
fn between(a: &Rc<[Ball; 3]>, b: &Rc<[Ball; 3]>, k: f32) -> Rc<[Ball; 3]> {
    Rc::new(std::array::from_fn(|i| a[i].mix(&b[i], k)))
}

/// Daylight as it falls on the duck, wherever that is.
pub fn daylight() -> Rc<[Ball; 3]> {
    Rc::new(balls_of(Lit::Day, 1.0))
}

/// The same light as it falls on the duck: soft, satin, glossy. `side`: the lamp is to its left (1) or to its right (-1).
fn balls_of(lit: Lit, side: f32) -> [Ball; 3] {
    // The bedside lamp stands at its cheek. White plumage stays cream there: gold is only the rim beside the lamp, and the dark
    // of the room a soft mauve. (Apricot all over, on a white window it would look plucked.) Without the lamp it is a pale
    // lilac, and still the brightest thing in the room.
    let (soft, satin, from, table) = match lit {
        Lit::Day => return [SOFT, SATIN, GLOSSY].map(|r| Ball::paint(&r)),
        Lit::Lamp => (
            Recipe { steps: [0xA99294, 0xBFA9A2, 0xD7C3B3, 0xEBDBC8, 0xFAEFDC, 0xFFF9EA, 0xFFFDF5], bounce: (0xE2C4A8, 0.45), edge: (0xFBD39A, 0x9C8084, 0.43), shine: SOFT.shine },
            Recipe { steps: [0x8E7078, 0xA88A84, 0xC6A590, 0xE0C2A2, 0xF4DDBC, 0xFFEDD0, 0xFFF4E0], bounce: (0xC79A80, 0.40), edge: (0xE0B088, 0x7E6068, 0.30), shine: (0.18, SATIN.shine.1) },
            Vec3::new(-0.66 * side, 0.36, 0.66), Vec3::new(0.35 * side, -0.80, 0.49),
        ),
        Lit::Moon => (
            Recipe { steps: [0x524C70, 0x645D85, 0x7A739C, 0x928BB3, 0xA9A3C8, 0xBCB7D9, 0xC9C5E3], bounce: (0x7C7298, 0.40), edge: (0x8C84AE, 0x4E486C, 0.41), shine: SOFT.shine },
            Recipe { steps: [0x4C4668, 0x5D567B, 0x716A92, 0x8982A9, 0xA19BC0, 0xB6B1D3, 0xC4C0DE], bounce: (0x74698E, 0.36), edge: (0x837BA4, 0x484264, 0.30), shine: (0.12, SATIN.shine.1) },
            Vec3::new(-0.46, 0.66, 0.594), Vec3::new(0.30, -0.82, 0.487),
        ),
    };
    let glossy = Recipe { steps: soft.steps, bounce: soft.bounce, edge: soft.edge, shine: (0.60, GLOSSY.shine.1) };
    [soft, satin, glossy].map(|r| Ball::lit(&r, from, table))
}

/// Puts it on the turntable of acts/show.rs: called for every frame, with the seconds since it began.
/// "": the bed made; "empty": the quilt folded at its foot; "asleep": with cap and wing, but no duck; else one thing:
/// "frame", "mattress", "pillow", "quilt", "cap", "lamp", "stool", "slippers", "rug". "+night": by lamplight.
pub fn show(with: &str) -> Box<dyn Fn(&mut Rig, &Cam, f32)> {
    let night = with.ends_with("+night");
    let with = with.trim_end_matches("+night").to_string();
    let (scene, only) = match &with[..] {
        "" => (Scene::Made, String::new()),
        "empty" => (Scene::Empty, String::new()),
        "asleep" => (Scene::Asleep, String::new()),
        "cap" => (Scene::Asleep, with),
        _ => (Scene::Made, with),
    };
    let kit: RefCell<Option<Kit>> = RefCell::default();
    Box::new(move |rig, cam, t| {
        let make = || { let k = Kit::new(rig, night, scene); if only.is_empty() { k } else { k.alone(&only) } };
        kit.borrow_mut().get_or_insert_with(make).exhibit(rig, cam, t * 0.8 + yaw(), &only);
    })
}
