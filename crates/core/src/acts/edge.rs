//! Slips behind the edge of the screen and peeps out: one eye, half a beak, and the tip of the wing it holds on with.
//!
//! Come near with the pointer, and it stares back, looks past you as if nothing was the matter, and hides; but it is not
//! good at it. First its hand stays out, then it hides its head and shows its tail, and in the end it only shuts its eyes,
//! cannot hold back its laughter, and jumps out by itself. Click on what is to be seen of it, and it pops back onto the
//! screen: whoever goes for its face finds it still there. Until then it remembers where it hides (`Memory::edge`), and
//! goes back there whatever comes between.
use super::gesture::pose;
use super::keys::{grin, k, osc, wig};
use super::walk::{Legs, RUN};
use super::{Act, Ctx, Flow, Room, Touch};
use crate::canvas::{Canvas, Px};
use crate::face::Eye;
use crate::hand::{Hold, LIFT};
use crate::lines::Say;
use crate::mien;
use crate::look::{self, EYE, NODES};
use crate::mien::SURPRISED;
use crate::pet::{Area, Ask, Pet, BESIDE};
use crate::pose::{Pose, Wing};
use crate::rig::{Cam, Region, Rig};
use crate::soft::Node;
use crate::synth::Sound;
use crate::util::{glide, lerp, part, smooth};
use glam::{Vec2, Vec3};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

/// All it needs to stand there somehow. Meant for the right edge; at the left one it is mirrored. Behind every joint is
/// a spring, some slower than others: so nothing ever jumps, and head and wings come after the body.
macro_rules! joints {
    ($($(#[$doc:meta])* $f:ident $pace:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug)]
        struct Stance { $($(#[$doc])* $f: f32),* }
        const STRAIGHT: Stance = Stance { $($f: 0.0),* };
        impl Stance {
            /// One moment nearer to `to`; `v` is how fast each joint goes, `hz` how fast it may.
            fn spring(&mut self, v: &mut Stance, to: &Stance, hz: f32, damp: f32, dt: f32) {
                let n = (dt * 150.0).ceil().max(1.0);
                for _ in 0..n as usize {
                    $(
                        let w = TAU * hz * $pace;
                        v.$f += ((to.$f - self.$f) * w * w - v.$f * 2.0 * damp * w) * (dt / n);
                        self.$f += v.$f * (dt / n);
                    )*
                }
            }
            fn mix(&self, o: &Stance, t: f32) -> Stance {
                Stance { $($f: lerp(self.$f, o.$f, t)),* }
            }
        }
    };
}
joints! {
    /// How far its feet are behind the edge (duck units; below 0: still on the screen).
    out 1.0,
    /// Turned away from the screen.
    yaw 1.0,
    /// Drawn to the screen: body, then head (radians), then the head off its neck (duck units).
    lean 0.95,
    tilt 0.80,
    neck 0.85,
    /// The head turned to the screen, and up.
    turn 0.85,
    nod 0.85,
    /// The wing at the edge: raised, to the front. And the other one.
    near 1.15,
    near_on 1.15,
    far 1.05,
    /// Taller than usual.
    tall 1.0,
}

/// What has to be to be seen of it, and how far inside the edge that is (duck units): so it stands right whatever the
/// duck looks like. Its eye, the tip of its wing, the middle of its bottom.
#[derive(Clone, Copy)]
enum Mark {
    Eye(f32),
    Hand(f32),
    Rump(f32),
}

/// Oh, there is an edge. And nobody looks ...
const NOTICE: Stance = Stance { lean: -0.06, tilt: -0.06, turn: -0.55, near: 0.2, far: 0.2, tall: 0.05, ..STRAIGHT };
const GRIN: Stance = Stance { lean: 0.16, tilt: 0.12, turn: -0.1, near: 0.45, near_on: 0.2, far: 0.45, tall: -0.12, ..STRAIGHT };
/// Its feet are gone already, head and wings come after.
const WHOOSH: (Mark, Stance) = (Mark::Eye(0.30), Stance { lean: 0.50, tilt: 0.12, neck: 0.10, turn: 0.10, near: 2.0, far: 1.4, tall: 0.04, ..STRAIGHT });
/// One eye, half a beak, a wing tip at the edge. It leans, but holds its head level: that looks innocent.
const PEEP: (Mark, Stance) = (Mark::Eye(0.32), Stance { lean: 0.58, tilt: -0.36, neck: 0.12, turn: 0.30, near: 2.1, near_on: 0.1, far: 0.1, ..STRAIGHT });
/// What is going on there? Both eyes.
const WIDE: (Mark, Stance) = (Mark::Eye(0.64), Stance { lean: 0.58, tilt: -0.30, neck: 0.16, turn: 0.05, near: 2.1, near_on: 0.2, far: 0.2, tall: 0.02, ..STRAIGHT });
/// Gone! But for its hand.
const HAND: (Mark, Stance) = (Mark::Hand(0.40), Stance { lean: 0.62, tilt: -1.05, neck: -0.22, turn: -1.2, near: 2.2, near_on: 0.1, far: 0.1, ..STRAIGHT });
/// Is it safe yet? Half an eye, no more.
const SPY: (Mark, Stance) = (Mark::Eye(0.04), Stance { lean: 0.60, tilt: -0.85, neck: -0.13, turn: 0.35, near: 2.2, near_on: 0.1, far: 0.1, ..STRAIGHT });
/// Hides its head and shows its tail.
const TAIL: (Mark, Stance) = (Mark::Rump(0.38), Stance { yaw: 2.05, lean: -0.70, tilt: -0.10, near: 0.1, far: 0.1, ..STRAIGHT });
/// It does not see us, so we do not see it.
const SHUT: (Mark, Stance) = (Mark::Eye(0.32), Stance { lean: 0.56, tilt: -0.40, neck: 0.08, turn: 0.22, nod: -0.14, near: 2.2, near_on: 0.3, far: 0.3, tall: -0.06, ..STRAIGHT });

/// So near to an edge it hides (duck units): a little further than `Pet::keep` lets it come.
const NEAR: f32 = BESIDE + 0.12;
/// So far from the edge it stands when it has come out: far enough not to be at the edge any more.
const LAND: f32 = NEAR + 0.18;
/// Carried there: its middle is so near to the edge that this cuts off some of it, or the fingers are; on a screen wider than
/// that it is enough to have gone so far towards it (duck units).
const CUT: f32 = 0.45;
const BRIM: f32 = 0.15;
const NARROW: f32 = 5.0;
const MEANT: f32 = 0.6;
/// Seconds: it has seen the edge, it grins at us, whoosh, it is gone, it peeps out.
const SLIP: [f32; 4] = [0.32, 0.60, 0.86, 1.50];
/// Seconds: it ducks before it jumps out, and is in the air.
const DUCK: f32 = 0.13;
const FLY: f32 = 0.40;
/// Seconds: it stares back, and hides so long after somebody has come. As long as they are still coming it waits, up to
/// the second number; once they are there, so much is left at least. So the first click finds its face.
const STARE: f32 = 1.4;
const LONGEST: f32 = 3.0;
const LEFT: f32 = 0.8;
/// And for so long after that, a click where there was something of it a moment ago still counts: people look what it does,
/// and then they click.
const LATE: f32 = 1.2;
/// At least so long after they have got there.
const STAYS: f32 = 0.6;

/// The edge on that side of its screen, in pixels, if there is no other screen behind it.
fn outer(areas: &[Area], a: &Area, spot: Vec2, unit: f32, side: f32) -> Option<f32> {
    let edge = if side > 0.0 { a.x + a.w } else { a.x };
    let (near, far) = (edge + side, edge + side * 2.5 * unit);
    let (left, right) = (near.min(far), near.max(far));
    let (top, low) = (spot.y - 2.2 * unit, spot.y + 0.3 * unit);
    let taken = areas.iter().any(|b| b.x < right && b.x + b.w > left && b.y < low && b.y + b.h > top);
    (!taken).then_some(edge)
}

/// Has it been put so close to an outer edge of the screens that it may hide there? 1: behind the right one, -1: the left.
pub fn near(p: &Pet) -> Option<f32> {
    let behind = |side: f32| outer(&p.areas, &p.area(), p.spot, p.unit(), side).map(|edge| side * (p.spot.x - edge) / p.unit());
    let q = [1.0f32, -1.0].map(|side| (side, behind(side).unwrap_or(f32::MIN)));
    let q = if q[0].1 >= q[1].1 { q[0] } else { q[1] };
    (q.1 > -NEAR).then_some(q.0)
}

/// The same for one these fingers let go there: they must have carried it to that edge. On a wide screen it is enough to bring
/// it near. A narrow one is near an edge everywhere, and a thumb that lifts it goes aside as well: there it has to be at the
/// edge, or the fingers. (Where it was hiding it hides again.)
pub fn put(p: &Pet, h: &Hold) -> Option<f32> {
    near(p).filter(|side| {
        let (a, u) = (p.area(), p.unit());
        let inside = |x: f32| side * (if *side > 0.0 { a.x + a.w } else { a.x } - x) / u;
        let (stood, went) = (inside(h.spot.x), side * (h.to.x - h.from.x) / u);
        let there = stood - went < CUT || inside(h.to.x) < BRIM;
        stood < BESIDE - 0.05 || went > 0.15 && there || went > MEANT && a.w > NARROW * u
    })
}

/// Back to where people have hidden it, if it has come out only for a while, and if there still is an edge.
pub fn back(p: &Pet) -> Option<Box<dyn Act>> {
    let side = p.memory.edge as f32;
    let edge = if side != 0.0 { outer(&p.areas, &p.area(), p.spot, p.unit(), side) } else { None };
    edge.map(|_| Box::new(Edge::new(side)) as Box<dyn Act>)
}

/// Since it came out people have carried it off, bed and all: it does not run back to that edge. (The screens may change
/// as they like.)
pub fn left(p: &Pet) -> bool {
    let (side, a) = (p.memory.edge as f32, p.near(p.home));
    let edge = if side > 0.0 { a.x + a.w } else { a.x };
    side * (edge - p.home.x) > 2.0 * p.unit()
}

/// It hides behind the edge on this side from now on (0: no longer), also after a night or another start.
fn keep(c: &mut Ctx, side: f32) {
    if c.memory.edge != side as i8 {
        c.memory.edge = side as i8;
        c.asks.push(Ask::Save);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// Runs to the edge, if it is not there yet.
    Comes,
    Slips,
    Peeps,
    /// Somebody comes: it does not stir and hopes that nobody has seen it.
    Stares,
    /// They have: it hides, for the first, second, third time.
    Hides(u32),
    Laughs,
    /// Out it comes. From where?
    Leaps(f32),
    Stands,
}

/// What was to be seen of it before it hid or drew back: from where to where in every row of the picture, seen from the edge
/// of the screen; and where the first row was, seen from its feet (pixels).
#[derive(Default)]
struct Outline {
    rows: Vec<[f32; 2]>,
    top: f32,
}

impl Outline {
    /// `more`: what it has kept before that is still there as well.
    fn keep(&mut self, c: &Canvas, edge: f32, feet: f32, more: bool) {
        let was = std::mem::replace(self, Outline { rows: Vec::new(), top: -feet });
        self.rows.extend(c.px.chunks_exact(c.w.max(1)).enumerate().map(|(i, row)| {
            let there = |p: &Px| p[3] > 0;
            let now = row.iter().position(there).map(|a| [a, row.iter().rposition(there).unwrap_or(a) + 1].map(|x| x as f32 - edge));
            let old = if more { usize::try_from((i as f32 + self.top - was.top).round() as i32).ok().and_then(|i| was.rows.get(i)) } else { None };
            match (now, old.filter(|r| r[1] > r[0])) {
                (Some(a), Some(b)) => [a[0].min(b[0]), a[1].max(b[1])],
                (Some(a), None) => a,
                (None, Some(b)) => *b,
                (None, None) => [0.0; 2],
            }
        }));
    }
    fn holds(&self, at: Vec2) -> bool {
        let i = (at.y - self.top).floor();
        i >= 0.0 && self.rows.get(i as usize).is_some_and(|r| (r[0]..r[1]).contains(&at.x))
    }
    /// There is nothing to be seen there any more, but still something to click on.
    fn paint(&self, c: &mut Canvas, edge: f32, feet: f32) {
        let (w, h, down) = (c.w, c.h, (feet + self.top).round() as i32);
        let at = |x: f32| ((x + edge).round().max(0.0) as usize).min(w);
        let rows = || self.rows.iter().enumerate().filter_map(|(i, r)| {
            let y = usize::try_from(i as i32 + down).ok().filter(|y| *y < h && r[1] > r[0])?;
            Some((y, at(r[0]), at(r[1])))
        });
        let part = rows().fold([w, h, 0, 0], |b, (y, x0, x1)| [b[0].min(x0), b[1].min(y), b[2].max(x1), b[3].max(y + 1)]);
        if part[2] > part[0] {
            let px = c.on(part);
            rows().for_each(|(y, x0, x1)| px[y * w + x0..y * w + x1].iter_mut().filter(|p| p[3] == 0).for_each(|p| *p = [0, 0, 0, 1]));
        }
    }
}

pub struct Edge {
    /// 1: the right edge, -1: the left.
    side: f32,
    phase: Phase,
    /// Seconds in this phase.
    t: f32,
    s: Stance,
    v: Stance,
    legs: Legs,
    /// The last it did while it ran: that does not become slipping at once.
    ran: Option<Pose>,
    /// Where it was when it saw the edge (as `Stance::out`).
    start: f32,
    /// Where it has left the duck, and where the edge was. If they are somewhere else now, the screens have changed.
    spot: Option<(Vec2, f32)>,
    /// Where the edge is, seen from its feet (pixels), and how many pixels a duck unit has.
    cut: f32,
    unit: f32,
    /// How often it has hidden lately, and for how long nobody has come near.
    frights: u32,
    calm: f32,
    /// How it stood when somebody came, for how long it has been staring, and whether they only pass by: a pointer that
    /// has kept to the edge of the screen for a while is busy with a scroll bar.
    still: Stance,
    stares: f32,
    passes: bool,
    beside: f32,
    /// So long yet a click finds it where it was.
    late: f32,
    outline: RefCell<Outline>,
    /// The pointer: where it was, how far from what is to be seen of the duck, how fast it comes near (duck units), for how
    /// long it has been still, and whether it has been away since the duck came here.
    pointer: Option<Vec2>,
    away: f32,
    comes: f32,
    rest: f32,
    left: bool,
    /// Its eye next to the screen, on the duck at rest; and where it looks.
    eye: Vec3,
    look: Vec2,
    /// So long until it does something to pass the time (below 0: it is at it), and what.
    wait: f32,
    taps: bool,
    /// So long until it says something (never more than once); and for how long it has been speaking.
    quiet: f32,
    talks: f32,
    /// Drawn at so hard that it may be lifted.
    loose: bool,
    drowsy: f32,
    /// It was clicked out, it has not come by itself.
    asked: bool,
}

impl Edge {
    pub fn new(side: f32) -> Self {
        let side = if side < 0.0 { -1.0 } else { 1.0 };
        // The eyes lie on the skin: from the front onto it.
        let mut eye = Vec3::new(-side * EYE[0], EYE[1], 1.2);
        for _ in 0..24 {
            eye.z -= look::skin(eye);
        }
        Edge {
            side,
            phase: Phase::Comes,
            t: 0.0,
            s: STRAIGHT,
            v: STRAIGHT,
            legs: Legs::new(),
            ran: None,
            start: 0.0,
            spot: None,
            cut: side * f32::MAX,
            unit: 1.0,
            frights: 0,
            calm: 0.0,
            still: STRAIGHT,
            stares: 0.0,
            passes: false,
            beside: 0.0,
            late: 0.0,
            outline: RefCell::default(),
            pointer: None,
            away: 9.0,
            comes: 0.0,
            rest: 99.0,
            left: false,
            eye,
            look: Vec2::ZERO,
            wait: 5.0,
            taps: false,
            quiet: f32::MAX,
            talks: 9.0,
            loose: false,
            drowsy: 0.0,
            asked: false,
        }
    }

    fn go(&mut self, p: Phase) {
        (self.phase, self.t) = (p, 0.0);
    }

    /// Where the pointer is and what it is up to. True: it comes at the duck.
    fn watch(&mut self, c: &Ctx, edge: f32) -> bool {
        let Some(q) = c.hand.pointer else { return false };
        let seen = Vec2::new(edge - self.side * 0.25 * c.unit, c.spot.y - 0.85 * EYE[1] * c.unit);
        let away = q.distance(seen) / c.unit;
        let moved = self.pointer.is_some_and(|p| p.distance(q) > 1.0);
        self.rest = if moved { 0.0 } else { self.rest + c.dt };
        if self.pointer.is_some() && c.dt > 1e-4 {
            glide(&mut self.comes, (self.away - away) / c.dt, 0.05, c.dt);
        }
        (self.pointer, self.away) = (Some(q), away);
        self.left |= away > 1.9;
        self.beside = if self.side * (edge - q.x) > 0.5 * c.unit { 0.0 } else { self.beside + c.dt };
        // Whoever wants to answer what it has said may come.
        self.left && c.bubble.reply().is_none() && self.rest < 0.2 && away < 1.45 && (self.comes > 0.8 || away < 0.8)
    }

    /// From the stance to the whole duck. Leaning is meant in the plane of the picture, however it is turned.
    fn stand(&self, a: &Stance, p: &mut Pose) {
        let s = self.side;
        let (sin, cos) = (s * a.yaw).sin_cos();
        p.yaw = s * a.yaw;
        p.squash = 1.0 + a.tall;
        p.lean = Vec3::new(s * a.lean * sin, 0.0, s * a.lean * cos);
        p.head = Vec3::new(a.nod + s * a.tilt * sin, -s * a.turn, s * a.tilt * cos);
        p.crane = Vec3::new(cos, 0.0, sin) * (-s * a.neck);
        let near = self.near();
        p.wing[near] = Wing { raise: a.near, swing: a.near_on, twist: 0.0 };
        p.wing[1 - near] = Wing { raise: a.far, swing: 0.0, twist: 0.0 };
    }
    /// Which wing is the one at the edge.
    fn near(&self) -> usize {
        (self.side > 0.0) as usize
    }

    /// The stance, with its feet where the spot that has to be seen lies right.
    fn seat(&self, (mark, s): (Mark, Stance)) -> Stance {
        let mut p = Pose::default();
        self.stand(&s, &mut p);
        let (at, inside) = match mark {
            Mark::Eye(d) => (Rig::place(&p, self.eye), d),
            Mark::Hand(d) => (Rig::tip(&p, self.near()), d),
            Mark::Rump(d) => (Rig::place(&p, NODES[Node::Butt as usize].0), d),
        };
        Stance { out: -inside - self.side * at.x, ..s }
    }

    /// What it wants to look like now, how fast it gets there (hertz) and how much it is damped on the way.
    fn aim(&mut self, c: &mut Ctx, comes: bool, held: bool) -> (Stance, f32, f32) {
        let t = self.t;
        match self.phase {
            Phase::Comes => (STRAIGHT, 2.0, 0.9),
            Phase::Slips => {
                if t > SLIP[3] {
                    self.wait = c.rng.range(4.0, 7.0);
                    self.quiet = if c.rng.chance(0.6) { c.rng.range(2.0, 14.0) } else { f32::MAX };
                    self.go(Phase::Peeps);
                }
                let here = |s: Stance| Stance { out: self.start, ..s };
                match SLIP.iter().filter(|q| t >= **q).count() {
                    0 => (here(NOTICE), 2.4, 0.8),
                    1 => (here(GRIN), 2.6, 0.75),
                    2 => (self.seat(WHOOSH), 2.5, 0.75),
                    _ => (self.seat(HAND), 2.5, 0.75),
                }
            }
            Phase::Peeps => {
                if comes && t > 0.7 && !held {
                    (self.still, self.stares, self.passes) = (self.s, 0.0, self.beside > 0.8);
                    self.go(Phase::Stares);
                    return (self.still, 3.2, 0.72);
                }
                self.pass(c, held);
                if self.wait > 0.0 || self.taps {
                    let mut to = self.seat(PEEP);
                    if t < 0.45 {
                        // The head comes first, then the feet: so there is never too little of it to be seen.
                        to.out = to.out.min(self.seat(HAND).out);
                    }
                    (to, 1.6, 0.85)
                } else {
                    (self.seat(WIDE), 0.85, 0.9)
                }
            }
            Phase::Stares => {
                self.stares += c.dt;
                if self.comes > 0.3 && self.stares < LONGEST - LEFT {
                    self.t = t.min(STARE - LEFT);
                    // (It has drawn back while they were under way: that does not count before they are there.)
                    self.late = if self.late > 0.0 { self.late.max(STAYS) } else { 0.0 };
                }
                if held {
                    // Whatever they do with it, it does not hide from their fingers.
                } else if self.away > 1.9 {
                    // Gone again. Phew!
                    self.wait = c.rng.range(3.0, 6.0);
                    self.go(Phase::Peeps);
                    self.t = 1.0;
                } else if self.t > STARE {
                    // Whoever only passes by does not play with it: that does not make it laugh in the end.
                    self.frights += !self.passes as u32;
                    self.calm = 0.0;
                    c.bubble.hush();
                    // (Who is busy with a scroll bar means that.)
                    self.late = if self.passes { 0.0 } else { LATE };
                    self.go(Phase::Hides(if self.passes { 1 } else { self.frights }));
                }
                // It starts, and stands there as if nailed to the ground: whoever aims at it already does not miss it.
                (Stance { tall: self.still.tall + 0.03 * smooth(0.30, 0.0, t), ..self.still }, 3.2, 0.72)
            }
            Phase::Hides(n) => {
                let near = self.away < 2.0;
                if n >= 3 && t > 1.75 {
                    self.go(Phase::Laughs);
                } else if n < 3 && (t > 3.0 || t > 1.8 && !near) && !held {
                    self.wait = c.rng.range(3.0, 6.0);
                    self.go(Phase::Peeps);
                }
                match n {
                    1 if (1.3..1.8).contains(&t) => (self.seat(SPY), 2.2, 0.85),
                    1 => (self.seat(HAND), 3.2, 0.72),
                    2 => (self.seat(TAIL), 2.2, 0.75),
                    _ => (self.seat(SHUT), 3.0, 0.75),
                }
            }
            Phase::Laughs => {
                if t > 0.95 && !held {
                    // (It does not forget its place for that: once nobody is near any more it slips back there.)
                    self.go(Phase::Leaps(self.s.out));
                }
                (self.seat(PEEP).mix(&self.seat(WIDE), smooth(0.1, 0.7, t)), 2.2, 0.7)
            }
            Phase::Leaps(from) if t < DUCK => (Stance { out: from, lean: 0.42, near: 0.2, far: 0.2, tall: -0.20, ..STRAIGHT }, 4.0, 0.8),
            Phase::Leaps(from) => {
                let q = part(DUCK, DUCK + FLY, t);
                (self.s.out, self.v.out) = (lerp(from, -LAND, q), 0.0);
                if q >= 1.0 {
                    c.soft.bounce(-2.6);
                    c.soft.shake(Vec3::new(-self.side * 0.8, -1.2, 0.0));
                    self.go(Phase::Stands);
                }
                (Stance { out: self.s.out, near: 1.3, far: 1.3, tall: 0.05, ..STRAIGHT }, 3.0, 0.8)
            }
            Phase::Stands => {
                if self.asked && t >= 0.35 && t - c.dt < 0.35 && c.settings.talk && !c.world.hush {
                    c.tell(Say::PeekFound);
                }
                // Ta-da!
                let up = if !self.asked && t < 0.75 { Stance { near: 1.7, far: 1.7, tall: 0.05, ..STRAIGHT } } else { STRAIGHT };
                (Stance { out: -LAND, ..up }, 2.6, 0.8)
            }
        }
    }

    /// While it peeps: now and then it leans out for a better look, or drums on the edge; and it says something, once.
    fn pass(&mut self, c: &mut Ctx, held: bool) {
        let w = c.world;
        let free = !held && !w.typing && self.away > 1.8 && self.drowsy < 0.1 && c.bubble.words().is_none() && !c.pines;
        if free || self.wait < 0.0 {
            self.wait -= c.dt;
        }
        if self.wait < if self.taps { -1.2 } else { -2.5 } {
            // (People go for the face that has just looked out at them, and it draws back under their hand.)
            self.late = if self.taps || self.beside > 0.8 { 0.0 } else { LATE };
            // The longer nothing happens, the rarer it does.
            self.wait = c.rng.range(6.0, 13.0) * (1.0 + (self.t / 90.0).min(3.0));
            self.taps = c.rng.chance(0.4);
        }
        if free && self.wait > 0.0 && w.quiet < 60.0 && !w.hush && c.settings.talk {
            self.quiet -= c.dt;
            if self.quiet < 0.0 {
                (self.quiet, self.talks) = (f32::MAX, 0.0);
                c.tell(Say::Peek);
            }
        }
    }

    /// Eyes, beak, wiggles: what goes with each phase. Gives how much its eyes are on the pointer, and where they are else.
    fn act(&mut self, c: &mut Ctx) -> (f32, Vec2) {
        let (t, side, dt, near) = (self.t, self.side, c.dt, self.near());
        let at = |x: f32| t >= x && t - dt < x;
        let tired = self.phase == Phase::Peeps && c.world.quiet > 240.0 && c.hand.hold.is_none();
        glide(&mut self.drowsy, tired as u8 as f32, if tired { 1.5 } else { 0.08 }, dt);
        self.talks += dt;
        let p = &mut *c.pose;
        match self.phase {
            Phase::Comes => (0.0, Vec2::ZERO),
            Phase::Slips => {
                // Its eyes are at the edge before its head is.
                let seen = smooth(0.0, 0.06, t) * smooth(SLIP[0] + 0.05, SLIP[0], t) + smooth(SLIP[1] - 0.04, SLIP[1], t) * smooth(SLIP[2], SLIP[1], t);
                p.face.smile = smooth(0.15, 0.40, t);
                if (SLIP[0]..SLIP[1]).contains(&t) {
                    grin(p, 0.55 * smooth(SLIP[0], SLIP[0] + 0.08, t));
                }
                (smooth(SLIP[3] - 0.2, SLIP[3], t), Vec2::new(side * 0.9 * seen, 0.0))
            }
            Phase::Peeps => {
                // It holds its breath until it knows that nobody has seen it.
                p.face.smile = 0.35 + 0.35 * smooth(0.6, 1.5, t);
                p.hips.x += side * 0.012 * osc(t, 0.23);
                p.beak = 0.32 * osc(self.talks, 3.4).abs() * smooth(1.4, 1.1, self.talks);
                let w = -self.wait;
                let mut glance = Vec2::ZERO;
                if self.taps {
                    p.wing[near].raise += 0.30 * wig(w, 5.0, 0.0, 1.1).max(0.0);
                } else {
                    glance = Vec2::new(-side * k!(w; 0.8 0, 0.95 0.8, 1.45 0.8, 1.6 -0.5, 2.2 -0.5, 2.35 0), 0.25 * k!(w; 1.45 0, 1.6 1, 2.2 1, 2.35 0));
                }
                let z = self.drowsy;
                if z > 0.01 {
                    // It dozes at its post: its head sinks, and starts up again.
                    let q = (t * 0.16).fract();
                    let sunk = (q * 1.25).min(1.0) * smooth(1.0, 0.94, q);
                    let nods = mien::drowsy(0.45 + 0.50 * sunk);
                    // The eye that is seen here is the one that fights longest.
                    (if side > 0.0 { nods.flip() } else { nods }).on(p, z);
                    p.head.x -= 0.22 * z * sunk;
                }
                (1.0 - z, glance)
            }
            Phase::Stares => {
                // Seen! Its eyes as wide as they go. Then it looks past us, up into the air: nobody here but a wall.
                let cool = smooth(STARE - LEFT + 0.05, STARE - LEFT + 0.25, t);
                SURPRISED.on(p, smooth(0.0, 0.07, t) * (1.0 - cool));
                p.face.look = [0.0; 2];
                p.beak = lerp(p.beak, 0.16, cool);
                (1.0 - cool, Vec2::new(side * 0.45, 0.80) * cool)
            }
            Phase::Hides(1) => {
                p.face.smile = 0.6;
                (smooth(1.2, 1.35, t) * smooth(1.9, 1.8, t), Vec2::ZERO)
            }
            Phase::Hides(2) => {
                // What a good place this is! Its tail wags all by itself.
                let w = wig(t, 5.5, 0.35, 1.25) + wig(t, 5.5, 1.6, 2.7);
                p.tail += Vec2::new(0.5, 0.45) * w;
                p.lean.y += 0.12 * w;
                p.hips.y += 0.014 * w.abs();
                (0.0, Vec2::ZERO)
            }
            Phase::Hides(_) => {
                // It trembles, more and more.
                let z = smooth(0.25, 1.7, t);
                let q = osc(t, 13.0) * z;
                p.hips.x += 0.010 * q;
                p.head.z += 0.022 * q;
                p.face.eye = [Eye::SQUEEZE; 2];
                (p.face.smile, p.face.blush) = (lerp(0.1, 1.0, z), 0.8 + 0.8 * z);
                p.beak = 0.05 * z * (1.0 + osc(t, 9.0));
                (0.0, Vec2::ZERO)
            }
            Phase::Laughs => {
                let q = osc(t, 6.0) * smooth(0.0, 0.1, t);
                p.face.eye = [Eye::HAPPY; 2];
                (p.face.smile, p.face.blush) = (1.0, 1.5);
                p.beak = 0.45 + 0.25 * q;
                p.hips.y += 0.02 * q;
                p.head.x += 0.10 + 0.05 * q;
                p.squash += 0.02 * q;
                (0.0, Vec2::ZERO)
            }
            Phase::Leaps(_) => {
                let q = part(DUCK, DUCK + FLY, t);
                p.at.y = 0.60 * 4.0 * q * (1.0 - q);
                p.yaw -= side * 0.35 * (q * PI).sin();
                for f in &mut p.foot {
                    f.pitch = -0.6 * smooth(0.0, 0.3, q) + 0.8 * smooth(0.6, 1.0, q);
                }
                for w in &mut p.wing {
                    w.raise += 0.45 * osc(t, 8.0) * smooth(0.0, 0.2, q);
                }
                p.face.eye = [Eye::HAPPY; 2];
                (p.face.smile, p.face.blush) = (1.0, 1.2);
                p.beak = 0.35 * smooth(0.0, 0.2, q);
                if at(DUCK) {
                    c.soft.bounce(1.4);
                    c.soft.kick(Node::Belly, Vec3::Y);
                }
                (0.0, Vec2::ZERO)
            }
            Phase::Stands => {
                let glad = smooth(0.85, 0.6, t);
                if t > 0.9 {
                    let mut w = Pose::default();
                    pose("wag", &mut w, t - 0.9, 1.0);
                    (p.tail, p.hips.x, p.lean) = (w.tail, w.hips.x, p.lean + w.lean);
                }
                if glad > 0.5 {
                    p.face.eye = [Eye::HAPPY; 2];
                }
                (p.face.smile, p.face.blush) = (lerp(0.4, 1.0, glad), lerp(0.8, 1.2, glad));
                p.beak = 0.3 * k!(t; 0 1, 0.3 1, 0.6 0);
                (1.0 - glad, Vec2::ZERO)
            }
        }
    }

    /// Its eyes are on the pointer, as long as that moves; else they are where `glance` says. The head comes along a little.
    fn gaze(&mut self, c: &mut Ctx, spot: Vec2, much: f32, glance: Vec2) {
        let p = &mut *c.pose;
        // Whatever lies still is not worth staring at for ever.
        let much = if c.hand.pointer.is_some() { much * smooth(9.0, 6.0, self.rest) } else { 0.0 };
        let eye = Rig::place(p, self.eye).truncate();
        let to = c.hand.pointer.map_or(Vec2::ZERO, |q| Vec2::new(q.x - spot.x, spot.y - q.y) / c.unit - eye);
        // The eyes sit in a head that is tilted.
        let to = Vec2::from_angle(-self.side * (self.s.lean + self.s.tilt)).rotate(to / (to.length() + 0.7));
        let to = glance.lerp(to, much);
        glide(&mut self.look.x, to.x, 0.025, c.dt);
        glide(&mut self.look.y, to.y, 0.025, c.dt);
        p.face.look = self.look.to_array();
        p.head.y += 0.20 * self.look.x;
        p.head.x += 0.14 * self.look.y;
        p.curious = 0.0;
    }
}

impl Act for Edge {
    fn name(&self) -> &'static str {
        "edge"
    }
    fn strays(&self) -> bool {
        !matches!(self.phase, Phase::Comes | Phase::Stands)
    }
    fn finer(&mut self, new: &dyn Fn(Vec2) -> Vec2) {
        self.spot = self.spot.map(|(spot, edge)| (new(spot), new(Vec2::new(edge, spot.y)).x));
    }
    /// A pinch only gets it out; but pulled hard enough, it can be lifted off.
    fn firm(&self) -> bool {
        self.strays() && !self.loose
    }
    fn movable(&self) -> bool {
        false
    }
    fn room(&self) -> Room {
        // On the side of the screen there has to be room for what it says.
        let (screen, other) = (3.2, if matches!(self.phase, Phase::Slips | Phase::Peeps | Phase::Stares | Phase::Hides(_)) { 1.2 } else { 1.75 });
        let (left, right) = if self.side > 0.0 { (screen, other) } else { (other, screen) };
        Room { left, right, up: 3.1, ..Room::default() }
    }
    fn pace(&self) -> f32 {
        match self.phase {
            Phase::Peeps if self.t > 2.0 && self.wait > 0.0 && self.rest > 1.0 && self.talks > 1.5 => 15.0,
            Phase::Peeps | Phase::Comes => 30.0,
            _ => 60.0,
        }
    }
    fn crown(&self, p: &Pose) -> f32 {
        // The curl on its head is on top of everything.
        Rig::place(p, NODES[Node::Tuft as usize].0).y + 0.06
    }
    #[optimize(size)]
    fn step(&mut self, c: &mut Ctx) -> Flow {
        let (u, side) = (c.unit, self.side);
        let Some(edge) = outer(c.areas, &c.area, c.spot, u, side) else { return Flow::Done };
        if self.spot.is_some_and(|(s, e)| s.distance(c.spot) > 0.5 * u || (e - edge).abs() > 1.0) {
            return Flow::Done;
        }
        self.t += c.dt;
        let comes = self.watch(c, edge);
        self.calm += c.dt;
        if self.calm > 25.0 {
            self.frights = 0;
        }

        if self.phase == Phase::Comes {
            let out = side * (c.spot.x - edge) / u;
            if out > -NEAR {
                (self.start, self.s.out, self.s.yaw) = (out, out, self.ran.map_or(0.0, |p| p.yaw * side));
                self.go(Phase::Slips);
                keep(c, side);
                if out > -0.4 {
                    // It is half off the screen already.
                    self.t = SLIP[1] - 0.1;
                }
            } else {
                self.legs.go(c, Some(Vec2::new(edge - side * 0.85 * u, c.spot.y)), RUN);
                self.ran = Some(*c.pose);
                let spot = c.spot + *c.walk * u;
                (self.spot, self.cut) = (Some((spot, edge)), edge - spot.x);
                return Flow::Stay;
            }
        }

        // Whatever ends this: it lives on the screen, there where it stands when it has come out.
        *c.home = Vec2::new(edge - side * LAND * u, c.spot.y.min(c.area.y + c.area.h - 0.1 * u));

        // Pressed: it holds still. Pulled, it comes along a little; let go, it jumps out.
        let (held, pull) = (c.hand.hold.is_some(), c.hand.drawn(c.spot, u));
        self.loose = held && pull.length() > LIFT;
        let out = c.touches.contains(&Touch::Out) && !matches!(self.phase, Phase::Leaps(_) | Phase::Stands);
        self.late -= c.dt;
        let found = c.poke.is_some() || matches!(self.phase, Phase::Hides(_) | Phase::Peeps | Phase::Stares) && c.touches.iter().any(|t| matches!(t, Touch::Down(_)));
        if found {
            self.asked = true;
            keep(c, 0.0);
            c.sound(Sound::Pop, 1.0, 0.6);
        }
        if found || out {
            c.bubble.hush();
            self.go(Phase::Leaps(self.s.out));
        }
        if held {
            self.t = self.t.min(1.0);
        }
        if self.phase == Phase::Slips && self.t >= SLIP[1] && self.t - c.dt < SLIP[1] {
            c.bubble.hush();
        }

        let (mut to, hz, damp) = self.aim(c, comes, held);
        if held {
            let pull = (-pull.x * side).clamp(-0.5, 1.0);
            to.out -= 0.18 * pull;
            to.lean += 0.12 * pull;
        }
        self.s.spring(&mut self.v, &to, hz, damp, c.dt);

        self.stand(&self.s, c.pose);
        let spot = Vec2::new(edge + side * self.s.out * u, c.spot.y);
        let (much, glance) = self.act(c);
        self.gaze(c, spot, much, glance);
        if let Some(ran) = self.ran.filter(|_| self.phase == Phase::Slips && self.t < 0.2) {
            *c.pose = ran.mix(c.pose, smooth(0.0, 0.2, self.t));
        }
        c.walk.x = (spot.x - c.spot.x) / u;
        (self.cut, self.unit) = (edge - spot.x, u);
        self.spot = Some((spot, edge));
        if self.phase == Phase::Stands && self.t > 1.75 { Flow::Done } else { Flow::Stay }
    }
    /// It has just ducked away from under a click, or drawn back.
    fn wants(&self, at: Vec2, on: Option<Region>) -> bool {
        on.is_none() && self.late > 0.0 && self.outline.borrow().holds(Vec2::new(at.x * self.unit - self.cut, -at.y * self.unit))
    }
    /// What is behind the edge is not seen, not even where another program has its bar.
    fn front(&self, c: &mut Canvas, cam: &Cam) {
        let edge = cam.x + self.cut;
        let (stares, late) = (self.phase == Phase::Stares, self.late > 0.0);
        if stares || self.phase == Phase::Peeps && self.wait <= 0.0 && !self.taps {
            self.outline.borrow_mut().keep(c, edge, cam.y, stares && late);
        }
        if late {
            self.outline.borrow().paint(c, edge, cam.y);
        }
        wipe(c, edge, self.side);
    }
    fn air(&self, c: &mut Canvas, cam: &Cam) {
        wipe(c, cam.x + self.cut, self.side);
    }
}

/// Nothing on that side of `x`.
fn wipe(c: &mut Canvas, x: f32, side: f32) {
    let x = x.round().clamp(0.0, c.w as f32) as usize;
    if c.w > 0 {
        for row in c.px.chunks_exact_mut(c.w) {
            if side > 0.0 { &mut row[x..] } else { &mut row[..x] }.fill([0; 4]);
        }
    }
}
